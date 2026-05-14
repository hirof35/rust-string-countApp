use eframe::egui;
use chrono::Local;
use rfd::FileDialog;
use std::fs;

struct CharCounterApp {
    content: String,
    search_target: String,
    dark_mode: bool,
    stay_on_top: bool,
}

impl Default for CharCounterApp {
    fn default() -> Self {
        Self {
            content: String::new(),
            search_target: String::new(),
            dark_mode: false,
            stay_on_top: false,
        }
    }
}

impl eframe::App for CharCounterApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // テーマの適用
        if self.dark_mode {
            ctx.set_visuals(egui::Visuals::dark());
        } else {
            ctx.set_visuals(egui::Visuals::light());
        }

        // 最前面の設定（最新のViewportCommand形式）
        let level = if self.stay_on_top {
            egui::WindowLevel::AlwaysOnTop
        } else {
            egui::WindowLevel::Normal
        };
        ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(level));

        egui::CentralPanel::default().show(ctx, |ui| {
            // --- トップバー ---
            ui.horizontal(|ui| {
                let theme_btn_text = if self.dark_mode { "☀️ Light" } else { "🌙 Dark" };
                if ui.button(theme_btn_text).clicked() {
                    self.dark_mode = !self.dark_mode;
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let top_text = if self.stay_on_top { "front: ON" } else { "front: OFF" };
                    if ui.selectable_label(self.stay_on_top, top_text).clicked() {
                        self.stay_on_top = !self.stay_on_top;
                    }
                });
            });

            ui.separator();

            // --- テキストエリア ---
            ui.heading("StringCounter Pro");
            egui::ScrollArea::vertical()
                .min_scrolled_height(200.0)
                .show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::multiline(&mut self.content)
                            .hint_text("Please enter your text here...")
                            .desired_width(f32::INFINITY)
                    );
                });

            ui.add_space(10.0);

            // --- コントロールエリア ---
            ui.horizontal(|ui| {
                ui.label("search:");
                ui.text_edit_singleline(&mut self.search_target);

                if ui.button("save").clicked() {
                    self.save_to_file();
                }

                // 色付きボタンの正しい実装
                let delete_btn = egui::Button::new("All_Delite")
                    .fill(egui::Color32::from_rgb(200, 0, 0));
                
                if ui.add(delete_btn).clicked() {
                    self.content.clear();
                }
            });

            ui.add_space(10.0);

            // --- カウント結果 ---
            ui.group(|ui| {
                ui.label("【result】");
                ui.horizontal(|ui| {
                    let total_chars = self.content.chars().count();
                    let no_space_chars = self.content
                        .chars()
                        .filter(|c| !c.is_whitespace() && *c != '　')
                        .count();
                    
                    ui.label(format!("Total number of characters: {}", total_chars));
                    ui.separator();
                    ui.label(format!("blank blank: {}", no_space_chars));
                });

                if !self.search_target.is_empty() {
                    let count = self.content.matches(&self.search_target).count();
                    ui.colored_label(
                        egui::Color32::from_rgb(33, 150, 243),
                        format!("「{}」number of occurrences of: {}", self.search_target, count)
                    );
                }
            });
        });
    }
}

impl CharCounterApp {
    fn save_to_file(&self) {
        let now = Local::now();
        let default_name = format!("log_{}.txt", now.format("%m%d_%H%M"));
        
        if let Some(path) = FileDialog::new()
            .set_file_name(&default_name)
            .add_filter("Text", &["txt"])
            .save_file() 
        {
            if let Err(e) = fs::write(path, &self.content) {
                eprintln!("Saving failed.: {}", e);
            }
        }
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([480.0, 500.0]),
        ..Default::default()
    };
    
    eframe::run_native(
        "StringCounter Pro",
        options,
        Box::new(|_cc| {
            // 日本語表示のためのフォント設定（必要に応じて）
            // _cc.egui_ctx.set_fonts(...); 
            Box::new(CharCounterApp::default())
        }),
    )
}