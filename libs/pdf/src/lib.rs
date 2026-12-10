use printpdf::*;
use std::{fs, path::PathBuf};

// This function will save PDFs by interpreting lexemes and saving at the designated path
pub async fn save_pdf(svg: String, path: PathBuf, width: f32, height: f32) {
    let current_exe = std::env::current_exe().expect("Failed to find pdf executable.");

    let parent = current_exe
        .parent()
        .ok_or("Could not get executable parent directory")
        .expect("Failed to find parent of pdf executable.");

    let mut doc = PdfDocument::new("tlptk generated pdf");

    let mut x_pos = 0.0;
    let mut y_pos = (height * 25.4) - 100.0;
    let mut ops = vec![];

    let svg_object = Svg::parse(&svg, &mut Vec::new()).unwrap();
    let svg_id = doc.add_xobject(&svg_object);
    let op = Op::UseXobject {
        id: svg_id,
        transform: XObjectTransform {
            translate_x: Some(Pt(x_pos)),
            translate_y: Some(Pt(y_pos)),
            scale_x: Some(0.5),
            scale_y: Some(0.5),
            ..Default::default()
        },
    };

    ops.push(op);

    let page = PdfPage::new(Mm(width * 25.4), Mm(height * 25.4), ops);

    let mut warnings = Vec::new();
    let new_path = path.with_extension("pdf");
    let pdf_bytes = doc
        .with_pages(vec![page])
        .save(&PdfSaveOptions::default(), &mut warnings);
    fs::write(new_path, pdf_bytes).unwrap();
}
