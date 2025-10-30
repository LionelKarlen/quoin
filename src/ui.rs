use crossbeam_channel::Sender;
use egui::{CentralPanel, TextEdit};

struct QuoinUI {
    search_pattern: String,
    options: Vec<String>,
    sender: Sender<String>,
    return_value: String,
}

impl QuoinUI {
    fn new(
        _cc: &eframe::CreationContext<'_>,
        options: Vec<String>,
        sender: Sender<String>,
    ) -> Self {
        Self {
            search_pattern: "".to_string(),
            options: options,
            sender: sender,
            return_value: "".to_string(),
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

            if !self.search_pattern.is_empty() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                let _ = self.sender.send(self.return_value.clone());
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }

            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }

            let mut filtered_options = self
                .options
                .iter()
                .filter(|u| u.starts_with(&self.search_pattern))
                .peekable();

            self.return_value = match filtered_options.peek() {
                Some(s) => s.to_string(),
                None => "".to_string(),
            };

            if self.search_pattern.len() > 0 {
                filtered_options.for_each(|u| {
                    ui.heading(u);
                });
            }
        });
    }
}

pub fn show_ui(options: Vec<String>, sender: Sender<String>) {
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
        Box::new(|cc| Ok(Box::new(QuoinUI::new(cc, options, sender)))),
    );
}
