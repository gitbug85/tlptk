use quick_xml::events::{BytesDecl, BytesEnd, BytesStart, BytesText, Event};
use quick_xml::{Error, Writer};
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};

mod load_glyph;
use load_glyph::load_glyph;
mod lex;
use lex::lex;

// Width and height in inches
pub fn gen_svg(content: &str, width: i32, height: i32) -> Option<String> {
    let lexemes: Vec<String> = lex(content);

    let mut writer = Writer::new_with_indent(Vec::new(), b' ', 2);

    writer
        .create_element("svg")
        .with_attributes([
            ("xmlns", "http://www.w3.org/2000/svg"),
            ("viewBox", "0 0 200 100"),
            ("width", "200"),
            ("height", "100"),
        ])
        .write_inner_content(|writer| {
            writer
                .create_element("rect")
                .with_attributes([
                    ("x", "0"),
                    ("y", "0"),
                    ("width", "200"),
                    ("height", "100"),
                    ("fill", "#f0f4f8"),
                ])
                .write_empty()?;

            writer
                .create_element("circle")
                .with_attributes([("cx", "50"), ("cy", "50"), ("r", "30"), ("fill", "#3b82f6")])
                .write_empty()?;

            writer
                .create_element("text")
                .with_attributes([
                    ("x", "100"),
                    ("y", "55"),
                    ("font-family", "sans-serif"),
                    ("font-size", "16"),
                    ("fill", "#1e293b"),
                ])
                .write_text_content(BytesText::new("Rust & SVG"))?;

            Ok(())
        })
        .ok()?;

    String::from_utf8(writer.into_inner()).ok()
}

//

// fn draw(
//     content: &str,
//     writer: &mut Writer<Cursor<Vec<u8>>>,
//     args: &Args,
// ) -> Result<(), Box<dyn Error>> {
//     let mut x = 0;
//     let mut y = 0;
//     let w = args.w;
//
//     let fragments =
//
//     let mut overlay_next = false;
//
//     let mut prev_x: Option<i32> = None;
//     let mut prev_y: Option<i32> = None;
//
//     for frag in fragments {
//         if frag.is_empty() {
//             continue;
//         }
//
//         if frag == "\n" {
//             x = 0;
//             y += w;
//             prev_x = None;
//             prev_y = None;
//             continue;
//         }
//
//         if ["\r", "\t", "\u{000B}", "\u{000C}"].contains(&frag.as_str()) {
//             if frag == "\t" {
//                 x += 4 * w;
//             }
//             continue;
//         }
//
//         if frag == "&" {
//             overlay_next = true;
//             continue;
//         }
//
//         // Overlay this glyph on the previous glyph.
//         if let (Some(px), Some(py)) = (prev_x, prev_y) {
//             if overlay_next {
//                 let glyph_path = PathBuf::from(GLYPH_DIR).join(format!("{}.svg", frag));
//
//                 let glyph = load_glyph(&glyph_path, px, py, w)?;
//
//                 writer
//                     .get_mut()
//                     .get_mut()
//                     .extend_from_slice(glyph.as_bytes());
//
//                 overlay_next = false;
//                 continue;
//             }
//         }
//
//         let glyph_path = PathBuf::from(GLYPH_DIR).join(format!("{}.svg", frag));
//
//         let glyph = load_glyph(&glyph_path, x, y, w)?;
//
//         writer
//             .get_mut()
//             .get_mut()
//             .extend_from_slice(glyph.as_bytes());
//
//         prev_x = Some(x);
//         prev_y = Some(y);
//
//         x += w + GLYPH_SPACING;
//         overlay_next = false;
//     }
//
//     Ok(())
// }
//
// fn interpret(args: &Args) -> Result<String, Box<dyn Error>> {
//     if args.n.is_none() && args.o.is_none() {
//         return Err("Must provide either path or input text using -n or -o respectively".into());
//     }
//
//     if args.w <= 0 || args.p <= 0 || args.s <= 0 {
//         return Err("-w, -p, and -s must be positive integers".into());
//     }
//
//     // Read input.
//     let content = if let Some(ref input) = args.o {
//         input.clone()
//     } else {
//         let path = args.n.as_ref().unwrap();
//         fs::read_to_string(path)?
//     };
//
//     // Create SVG document.
//     let mut writer = Writer::new(Cursor::new(Vec::new()));
//
//     writer.write_event(Event::Decl(BytesDecl::new("1.0", Some("UTF-8"), None)))?;
//
//     let mut svg = BytesStart::new("svg");
//
//     let width = args.p.to_string();
//     let height = args.s.to_string();
//     let view_box = format!("0 0 {} {}", args.p, args.s);
//
//     svg.push_attribute(("version", "1.1"));
//     svg.push_attribute(("width", width.as_str()));
//     svg.push_attribute(("height", height.as_str()));
//     svg.push_attribute(("viewBox", view_box.as_str()));
//
//     writer.write_event(Event::Start(svg))?;
//
//     // Background rectangle.
//     let mut rect = BytesStart::new("rect");
//
//     rect.push_attribute(("x", "0"));
//     rect.push_attribute(("y", "0"));
//     rect.push_attribute(("width", "100%"));
//     rect.push_attribute(("height", "100%"));
//     rect.push_attribute(("fill", "#FFFFFF"));
//
//     writer.write_event(Event::Empty(rect))?;
//
//     // Draw glyphs.
//     draw(&content, &mut writer, args)?;
//
//     // Close SVG.
//     writer.write_event(Event::End(BytesEnd::new("svg")))?;
//
//     let svg_bytes = writer.into_inner().into_inner();
//
//     let svg_string = String::from_utf8(svg_bytes)?;
//
//     // Determine output path.
//     let output_path = if let Some(ref input) = args.n {
//         let input_path = Path::new(input);
//
//         let stem = input_path.file_stem().unwrap_or_default().to_string_lossy();
//
//         let filename = format!("{}.svg", stem);
//
//         input_path.parent().unwrap_or(Path::new(".")).join(filename)
//     } else {
//         PathBuf::from("./test/output.svg")
//     };
//
//     // Write SVG file.
//     fs::write(&output_path, &svg_string)?;
//
//     println!("SVG written to {}", output_path.display());
//
//     Ok(svg_string)
// }
