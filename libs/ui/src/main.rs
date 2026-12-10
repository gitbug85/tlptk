use eframe::egui;
use image::error::ParameterErrorKind::DimensionMismatch;
use pdf::save_pdf;
use rfd::FileDialog;
use std::fmt;
use std::fs;
use std::os::unix::process::ExitStatusExt;
use std::path::PathBuf;
use std::process::ExitStatus;
use std::process::Output;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use svg::gen_svg;

#[tokio::main]
async fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions::default();

    eframe::run_native(
        "tlptk",
        options,
        Box::new(|cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);

            Ok(Box::new(MyApp::default()))
        }),
    )
}

struct MyApp {
    content: String,
    pdf_path: PathBuf,
    writing_sitelen_pona: bool,
    selected: Dimensions,
    path: PathBuf,
    render_output: Output,
    render_texture: Option<egui::TextureHandle>,
    should_update: Arc<AtomicBool>,
    svg_bytes: Vec<u8>,
    svg_version: u64,
    result: String,
}

impl Default for MyApp {
    fn default() -> Self {
        Self {
            content: String::default(),
            pdf_path: PathBuf::default(),
            writing_sitelen_pona: false,
            selected: Dimensions::default(),
            path: PathBuf::default(),
            render_output: Output {
                status: ExitStatus::from_raw(0),
                stdout: Vec::new(),
                stderr: Vec::new(),
            },
            render_texture: None,
            should_update: Arc::new(AtomicBool::new(false)),
            svg_bytes: Vec::new(),
            svg_version: 0,
            result: String::from(""),
        }
    }
}

#[derive(PartialEq, Debug, Clone, Copy, Default)]
enum Dimensions {
    lili,
    #[default]
    meso,
    suli,
}

impl fmt::Display for Dimensions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Dimensions::lili => write!(f, "lili"),
            Dimensions::meso => write!(f, "meso"),
            Dimensions::suli => write!(f, "suli"),
        }
    }
}

impl Dimensions {
    fn xIn(&self) -> f64 {
        match self {
            Dimensions::lili => 3.5,
            Dimensions::meso => 6.0,
            Dimensions::suli => 8.5,
        }
    }

    fn yIn(&self) -> f64 {
        match self {
            Dimensions::lili => 5.5,
            Dimensions::meso => 9.0,
            Dimensions::suli => 11.0,
        }
    }
}

impl MyApp {
    fn update_result(&mut self) {
        self.result = gen_svg(&self.content, self.selected.xIn(), self.selected.yIn());
    }
}

impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut should_update = false;

            ui.horizontal(|ui| {
                if ui.button("o awen e pali").clicked() {
                    fs::write(self.path.clone(), self.content.clone())
                        .expect("Could not write content.");

                    let path = self.path.clone();
                    let result = self.result.clone();
                    let size = self.selected;
                    let should_update_clone = Arc::clone(&self.should_update);
                    tokio::spawn(async move {
                        let width;
                        let height;
                        if size == Dimensions::lili {
                            width = 107.95;
                            height = 174.498;
                        } else if size == Dimensions::meso {
                            width = 152.4;
                            height = 228.6;
                        } else {
                            width = 215.9;
                            height = 279.4;
                        }
                        save_pdf(result, path, width * 6.0, height * 6.0).await;

                        should_update_clone.store(true, Ordering::Release);
                    });
                }

                ui.heading("suli pi PDF:");
                let dimension_response = egui::ComboBox::from_label("")
                    .selected_text(format!("{:?}", self.selected))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.selected, Dimensions::lili, "lili");
                        ui.selectable_value(&mut self.selected, Dimensions::meso, "meso");
                        ui.selectable_value(&mut self.selected, Dimensions::suli, "suli");
                    });

                if dimension_response.response.changed() {
                    should_update = true;
                }

                if ui.button("nasin lon pi ilo sona: ").clicked() {
                    if let Some(path) = rfd::FileDialog::new().pick_file() {
                        self.path = path.clone();
                        self.pdf_path = path;
                        self.pdf_path.set_extension("pdf");
                        self.content =
                            fs::read_to_string(self.path.clone()).expect("Could not read file.");
                        should_update = true;
                    }
                }

                ui.label(self.path.display().to_string());
            });

            ui.separator();

            ui.horizontal(|ui| {
                let column_width = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0;

                ui.allocate_ui_with_layout(
                    egui::vec2(column_width, 1000.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.label("sitelen pi pana open:");

                        egui::ScrollArea::vertical().show(ui, |ui| {
                            should_update |= ui
                                .add(
                                    egui::TextEdit::multiline(&mut self.content)
                                        .desired_width(column_width)
                                        .desired_rows(10)
                                        .min_size(egui::vec2(column_width, 1000.0)),
                                )
                                .changed();
                        });

                        if should_update {
                            self.update_result();

                            if self.result.trim_start().starts_with("<svg") {
                                self.svg_bytes = self.result.as_bytes().to_vec();
                                self.svg_version += 1;
                            }
                        }
                    },
                );

                ui.separator();

                ui.allocate_ui_with_layout(
                    egui::vec2(column_width, ui.available_height()),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.heading("pana weka:");

                        let uri = format!("bytes://python_output_{}.svg", self.svg_version);

                        ui.add(
                            egui::Image::from_bytes(uri, self.svg_bytes.clone())
                                .fit_to_exact_size(egui::vec2(column_width, column_width)),
                        );
                    },
                );
            });
        });
    }
}
