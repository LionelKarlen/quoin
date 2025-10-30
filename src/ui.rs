use egui::{CentralPanel, TextEdit};

struct QuoinUI {
    search_pattern: String,
    options: Vec<String>,
}

impl QuoinUI {
    fn new(_cc: &eframe::CreationContext<'_>, options: Vec<String>) -> Self {
        Self {
            search_pattern: "".to_string(),
            options: options,
        }
    }
}

impl eframe::App for QuoinUI {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        CentralPanel::default().show(ctx, |ui| {
            let textinput = ui.add_sized(
                [ui.available_width(), 20.0],
                TextEdit::singleline(&mut self.search_pattern).frame(false),
            );
            ui.separator();
            textinput.request_focus();
        });
    }
}

pub fn show_ui(options: Vec<String>) {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([300.0, 100.0])
            .with_position(egui::Pos2::default())
            .with_decorations(false)
            .with_window_level(egui::WindowLevel::AlwaysOnTop),
        centered: true,
        ..Default::default()
    };

    let _ = eframe::run_native(
        "Quoin",
        native_options,
        Box::new(|cc| Ok(Box::new(QuoinUI::new(cc, options)))),
    );
}
