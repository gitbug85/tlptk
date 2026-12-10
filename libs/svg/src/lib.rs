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

pub fn gen_svg(content: &str, width: f64, height: f64) -> String {
    let lexemes: Vec<String> = lex(content);

    let mut writer = Writer::new_with_indent(Vec::new(), b' ', 2);

    // Width and height in inches
    let width_in_inches = width.to_string() + "in";
    let height_in_inches = height.to_string() + "in";
    let viewbox_x = width * 100.0;
    let viewbox_y = height * 100.0;
    let glyph_size = 1.0 / 6.0;
    let mut x = 0.0;
    let mut y = 0.0;

    let mut error_message = String::from("");
    let current_path = env::current_exe().expect("Could not find executable path");
    let sitelen_wan_dir = current_path
        .parent()
        .expect("")
        .parent()
        .expect("")
        .join("sitelen_wan");

    writer
        .create_element("svg")
        .with_attributes([
            ("xmlns", "http://www.w3.org/2000/svg"),
            ("viewBox", &format!("0 0 {} {}", viewbox_x, viewbox_y)),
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
                let lexeme_path = sitelen_wan_dir
                    .join("plain_svgs")
                    .join(lexeme)
                    .with_added_extension("svg");

                let glyph = load_glyph(lexeme_path, glyph_size, glyph_size);

                writer
                    .create_element("g")
                    .with_attributes([("transform", "translate(10, 10) scale(1)")])
                    .write_inner_content(|writer| {
                        append_svg_contents(writer, &glyph)
                            .map_err(|e| std::io::Error::other(e.to_string()))?;

                        Ok(())
                    })?;
            }

            Ok(())
        })
        .expect("");

    if error_message != "" {
        return error_message;
    } else {
        return String::from_utf8(writer.into_inner()).expect("Could not use from_utf8");
    }
}
