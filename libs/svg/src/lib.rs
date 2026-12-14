use std::env;
use std::fmt::format;
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};

mod load_glyph;
use load_glyph::load_glyph;
mod lex;
use lex::lex;

use quick_xml::{Reader, Writer, events::Event};
use std::io::Write;
use quick_xml::events::{BytesDecl, BytesEnd, BytesStart, BytesText};

fn append_svg_contents<W: Write>(
    writer: &mut Writer<W>,
    svg: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut reader = Reader::from_str(svg);
    reader.config_mut().trim_text(false);

    let mut depth = 0;

    loop {
        let event = reader.read_event()?;

        match event {
            Event::Start(_) if depth == 0 => {
                // Skip the outer <svg> element.
                depth = 1;
            }

            Event::End(_) if depth == 1 => {
                // Skip the outer </svg> element.
                depth = 0;
            }

            Event::Start(_) => {
                depth += 1;
                writer.write_event(event.into_owned())?;
            }

            Event::End(_) => {
                depth -= 1;
                writer.write_event(event.into_owned())?;
            }

            Event::Empty(_) if depth > 0 => {
                writer.write_event(event.into_owned())?;
            }

            Event::Eof => break,

            _ if depth > 0 => {
                writer.write_event(event.into_owned())?;
            }

            _ => {}
        }
    }

    Ok(())
}

fn debug_print_path(label: &str, p: &Path) {
    println!("{}: {}", label, p.clone().to_str().expect(""));
}

pub fn gen_svg(content: &str, width: f64, height: f64) -> String {
    let lexemes: Vec<String> = lex(content);

    let mut writer = Writer::new_with_indent(Vec::new(), b' ', 2);

    // Width and height in inches
    let width_in_inches = width.to_string() + "in";
    let height_in_inches = height.to_string() + "in";
    let glyph_size = 1.0 / 3.0;
    let mut x = glyph_size;
    let mut y = glyph_size;

    let mut error_message = String::from("");
    let exe_path_buf = env::current_exe().expect("");
    let exe_path = exe_path_buf.as_path();
    // debug_print_path("Executable Path", &exe_path);

    let mut project_dir = exe_path
        .parent()
        .expect("")
        .parent()
        .expect("");

    // debug_print_path("Project Directory", &project_dir);

    if cfg!(debug_assertions) {
        project_dir = project_dir.parent().expect("");
        // debug_print_path("Project Directory After Realizing It's In Debug Mode", &project_dir);
    }
    
    let sitelen_wan_dir = project_dir.join("sitelen_wan");

    writer
        .create_element("svg")
        .with_attributes([
            ("xmlns", "http://www.w3.org/2000/svg"),
            (
                "viewBox",
                &format!("0 0 {} {}", width * 100.0, height * 100.0),
            ),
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

            for lexeme in lexemes {
                if lexeme == "\n" {
                    x = glyph_size-15.0;
                    y += glyph_size*100.0;
                }

                // Special behavior that overlays glyphs with & between them
                if lexeme.contains('&') {
                    let inner_lexemes: Vec<&str> = lexeme.split('&').collect();

                    if inner_lexemes.len() != 2 {
                        continue;
                    }      

                    let first = inner_lexemes[0];
                    let second = inner_lexemes[1];

                    let lexeme_path = sitelen_wan_dir
                        .join("plain_svgs")
                        .join(first)
                        .with_added_extension("svg");
                    let glyph = load_glyph(lexeme_path, glyph_size, glyph_size);
                    let translate: &str = &format!("translate({}, {})", x, y);
                    writer
                        .create_element("g")
                        .with_attributes([("transform", translate)])
                        .write_inner_content(|writer| {
                            writer.get_mut().write_all(glyph.as_bytes())?;

                            Ok(())
                        })?;

                    let lexeme_path2 = sitelen_wan_dir
                        .join("plain_svgs")
                        .join(second)
                        .with_added_extension("svg");
                    let glyph2 = load_glyph(lexeme_path2, glyph_size, glyph_size);
                    let translate2: &str = &format!("translate({}, {})", x, y);
                    writer
                        .create_element("g")
                        .with_attributes([("transform", translate2)])
                        .write_inner_content(|writer| {
                            writer.get_mut().write_all(glyph2.as_bytes())?;

                            Ok(())
                        })?;
                    x += glyph_size*50.0;
                    continue;
                }

                let lexeme_path = sitelen_wan_dir
                    .join("plain_svgs")
                    .join(lexeme)
                    .with_added_extension("svg");
                let glyph = load_glyph(lexeme_path, glyph_size, glyph_size);
                let translate: &str = &format!("translate({}, {})", x, y);
                writer
                    .create_element("g")
                    .with_attributes([("transform", translate)])
                    .write_inner_content(|writer| {
                        writer.get_mut().write_all(glyph.as_bytes())?;

                        Ok(())
                    })?;
                x += glyph_size*50.0;
            }

            Ok(())
        })
        .expect("");

    let xml = String::from_utf8(writer.clone().into_inner()).expect("");

    std::fs::write("output.svg", xml).expect("");

    if error_message != "" {
        return error_message;
    } else {
        return String::from_utf8(writer.into_inner()).expect("Could not use from_utf8");
    }
}
