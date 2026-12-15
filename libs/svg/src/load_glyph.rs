use quick_xml::Writer;
use quick_xml::events::{BytesStart, Event};
use quick_xml::reader::Reader;
use std::error::Error;
use std::fs;
use std::io::Cursor;
use std::path::PathBuf;

fn resize_svg(
    svg_input: &str,
    new_width: &str,
    new_height: &str,
) -> Result<String, Box<dyn std::error::Error>> {
    let mut reader = Reader::from_str(svg_input);
    let mut writer = Writer::new(Cursor::new(Vec::new()));

    loop {
        match reader.read_event()? {
            Event::Start(e) if e.name().as_ref() == b"svg" => {
                let mut new_svg = BytesStart::new("svg");

                for attr in e.attributes() {
                    let attr = attr?;
                    if attr.key.as_ref() != b"width" && attr.key.as_ref() != b"height" {
                        new_svg.push_attribute(attr);
                    }
                }

                new_svg.push_attribute(("width", new_width));
                new_svg.push_attribute(("height", new_height));

                writer.write_event(Event::Start(new_svg))?;
            }
            Event::Empty(e) if e.name().as_ref() == b"svg" => {
                let mut new_svg = BytesStart::new("svg");

                for attr in e.attributes() {
                    let attr = attr?;
                    if attr.key.as_ref() != b"width" && attr.key.as_ref() != b"height" {
                        new_svg.push_attribute(attr);
                    }
                }

                new_svg.push_attribute(("width", new_width));
                new_svg.push_attribute(("height", new_height));

                writer.write_event(Event::Empty(new_svg))?;
            }
            Event::Eof => break,
            event => writer.write_event(event)?,
        }
    }

    let result = writer.into_inner().into_inner();
    Ok(String::from_utf8(result)?)
}

// Gets an svg, scales it, and returns it
pub fn load_glyph(path: PathBuf, width: f64, height: f64) -> String {
    let mut error_message = String::from("");
    println!("{}", path.display());
    let full_contents = fs::read_to_string(&path).unwrap_or_else(|err| {
        error_message += &err.to_string();
        return String::from("");
    });
    if full_contents == "" {
        return error_message;
    }
    let svg = full_contents.split_once('\n').map_or("", |(_, rest)| rest);
    let width_str = format!("{}", width);
    let height_str = format!("{}", height);

    return resize_svg(svg, &width_str, &height_str).expect("Could not resize svg");
}
