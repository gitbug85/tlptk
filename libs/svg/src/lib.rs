use quick_xml::Writer;
use ttf_parser::{Face, GlyphId, OutlineBuilder};

mod lex;
use lex::lex;

// The font is embedded so the preview and the PDF never depend on an
// installed font, and both draw the exact same outlines.
// Regenerate it with make_font.py.
static FONT_DATA: &[u8] = include_bytes!("../../../packed-tlptk.ttf");

// Fraction of the font size between the top of a line and its baseline.
// Matches the 800/200 ascent/descent that make_font.py designs for.
const ASCENT: f64 = 0.8;

// Converts one glyph outline into SVG path data at its position on the page
struct PathBuilder {
    d: String,
    x: f64,
    baseline: f64,
    scale: f64,
}

impl PathBuilder {
    fn px(&self, x: f32) -> f64 {
        self.x + x as f64 * self.scale
    }

    // Font units go up, SVG goes down
    fn py(&self, y: f32) -> f64 {
        self.baseline - y as f64 * self.scale
    }
}

impl OutlineBuilder for PathBuilder {
    fn move_to(&mut self, x: f32, y: f32) {
        self.d.push_str(&format!("M{:.2} {:.2} ", self.px(x), self.py(y)));
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.d.push_str(&format!("L{:.2} {:.2} ", self.px(x), self.py(y)));
    }

    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        self.d.push_str(&format!(
            "Q{:.2} {:.2} {:.2} {:.2} ",
            self.px(x1),
            self.py(y1),
            self.px(x),
            self.py(y)
        ));
    }

    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        self.d.push_str(&format!(
            "C{:.2} {:.2} {:.2} {:.2} {:.2} {:.2} ",
            self.px(x1),
            self.py(y1),
            self.px(x2),
            self.py(y2),
            self.px(x),
            self.py(y)
        ));
    }

    fn close(&mut self) {
        self.d.push_str("Z ");
    }
}

// Characters missing from the font show up as the font's .notdef box
fn glyph_id(face: &Face, c: char) -> GlyphId {
    face.glyph_index(c).unwrap_or(GlyphId(0))
}

fn text_width(face: &Face, scale: f64, text: &str) -> f64 {
    text.chars()
        .map(|c| face.glyph_hor_advance(glyph_id(face, c)).unwrap_or(0) as f64 * scale)
        .sum()
}

// Glyphs drawn on top of each other (the `a&b` lexemes) take the widest
struct Piece {
    layers: Vec<String>,
}

impl Piece {
    fn width(&self, face: &Face, scale: f64) -> f64 {
        self.layers
            .iter()
            .map(|layer| text_width(face, scale, layer))
            .fold(0.0, f64::max)
    }
}

enum Unit {
    Newline,
    Space(f64),
    // Never broken across lines
    Word(Vec<Piece>),
}

fn to_units(lexemes: Vec<String>, face: &Face, scale: f64, font_size: f64) -> Vec<Unit> {
    let space = text_width(face, scale, " ");
    let mut units = Vec::new();

    for lexeme in lexemes {
        match lexeme.as_str() {
            "\n" => units.push(Unit::Newline),
            // sitelen wan pi sitelen weka: an empty glyph slot
            "_" | "\t" => units.push(Unit::Space(font_size)),
            _ if lexeme.contains('&') => {
                let layers = lexeme.split('&').map(String::from).collect();
                units.push(Unit::Word(vec![Piece { layers }]));
            }
            // Latin text in quotes arrives as one lexeme, so it can wrap at its spaces
            _ => {
                for (line_index, line) in lexeme.split('\n').enumerate() {
                    if line_index > 0 {
                        units.push(Unit::Newline);
                    }
                    for (i, part) in line.split(' ').enumerate() {
                        if i > 0 {
                            units.push(Unit::Space(space));
                        }
                        if !part.is_empty() {
                            units.push(Unit::Word(vec![Piece {
                                layers: vec![part.to_string()],
                            }]));
                        }
                    }
                }
            }
        }
    }

    units
}

// Places the units, wrapping at the right margin, and returns the path data
// of every glyph on the page.
fn layout(
    units: Vec<Unit>,
    face: &Face,
    scale: f64,
    font_size: f64,
    page_width: f64,
    margin: f64,
    line_height: f64,
) -> Vec<String> {
    let right_edge = page_width - margin;
    let mut paths = Vec::new();
    let mut x = margin;
    let mut y = margin;
    let mut wrapped = false;

    for unit in units {
        match unit {
            Unit::Newline => {
                x = margin;
                y += line_height;
                wrapped = false;
            }
            Unit::Space(width) => {
                // A space that lands at the start of a wrapped line is dropped
                if !wrapped {
                    x += width;
                }
            }
            Unit::Word(pieces) => {
                let word_width: f64 = pieces.iter().map(|p| p.width(face, scale)).sum();

                if x + word_width > right_edge && x > margin {
                    x = margin;
                    y += line_height;
                }
                wrapped = false;

                for piece in pieces {
                    for layer in &piece.layers {
                        let mut layer_x = x;
                        for c in layer.chars() {
                            let id = glyph_id(face, c);
                            let mut builder = PathBuilder {
                                d: String::new(),
                                x: layer_x,
                                baseline: y + ASCENT * font_size,
                                scale,
                            };
                            if face.outline_glyph(id, &mut builder).is_some() {
                                paths.push(builder.d.trim_end().to_string());
                            }
                            layer_x += face.glyph_hor_advance(id).unwrap_or(0) as f64 * scale;
                        }
                    }
                    x += piece.width(face, scale);
                }
            }
        }
    }

    paths
}

pub fn gen_svg(content: &str, width: f64, height: f64) -> String {
    let face = match Face::parse(FONT_DATA, 0) {
        Ok(face) => face,
        Err(err) => return format!("Could not load the font: {}", err),
    };

    let lexemes: Vec<String> = lex(content);

    let mut writer = Writer::new_with_indent(Vec::new(), b' ', 2);

    // Width and height in inches
    let width_in_inches = width.to_string() + "in";
    let height_in_inches = height.to_string() + "in";

    // Layout is in viewBox units (100 per inch). Don't add "in" or other
    // physical units: the preview and the PDF converter use different DPIs.
    let page_width = width * 100.0;
    let font_size = 100.0 / 6.0;
    let line_height = font_size * 1.2;
    let margin = 100.0 / 6.0;
    let scale = font_size / face.units_per_em() as f64;

    let units = to_units(lexemes, &face, scale, font_size);
    let paths = layout(
        units,
        &face,
        scale,
        font_size,
        page_width,
        margin,
        line_height,
    );

    writer
        .create_element("svg")
        .with_attributes([
            ("xmlns", "http://www.w3.org/2000/svg"),
            ("viewBox", &format!("0 0 {} {}", page_width, height * 100.0)[..]),
            ("width", &width_in_inches),
            ("height", &height_in_inches),
        ])
        .write_inner_content(|writer| {
            writer
                .create_element("rect")
                .with_attributes([
                    ("x", "0"),
                    ("y", "0"),
                    ("width", "100%"),
                    ("height", "100%"),
                    ("fill", "#ffffff"),
                ])
                .write_empty()?;

            for d in &paths {
                writer
                    .create_element("path")
                    .with_attributes([("d", d.as_str()), ("fill", "#000000")])
                    .write_empty()?;
            }

            Ok(())
        })
        .expect("Could not write svg");

    String::from_utf8(writer.into_inner()).expect("Could not use from_utf8")
}
