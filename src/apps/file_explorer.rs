use eframe::egui;
use std::fs;
use std::path::PathBuf;

pub enum ExplorerAction {
    OpenFile(PathBuf),
}

pub struct FileExplorerApp {
    current_dir: PathBuf,
    entries: Vec<PathBuf>,
    error: Option<String>,
}

impl Default for FileExplorerApp {
    fn default() -> Self {
        #[cfg(target_os = "android")]
        let start_dir = PathBuf::from("/sdcard");
        #[cfg(not(target_os = "android"))]
        let start_dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));

        let mut app = Self {
            current_dir: start_dir,
            entries: Vec::new(),
            error: None,
        };
        app.refresh();
        app
    }
}

impl FileExplorerApp {
    pub fn refresh(&mut self) {
        self.entries.clear();
        self.error = None;
        match fs::read_dir(&self.current_dir) {
            Ok(read_dir) => {
                let mut items: Vec<PathBuf> = read_dir
                    .filter_map(|e| e.ok().map(|entry| entry.path()))
                    .collect();
                items.sort_by(|a, b| {
                    let a_dir = a.is_dir();
                    let b_dir = b.is_dir();
                    b_dir.cmp(&a_dir).then_with(|| a.file_name().cmp(&b.file_name()))
                });
                self.entries = items;
            }
            Err(err) => {
                self.error = Some(format!("Cannot read directory: {}", err));
            }
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) -> Option<ExplorerAction> {
        let mut action = None;

        ui.horizontal_wrapped(|ui| {
            if ui.button("⬆ Up").clicked() {
                if let Some(parent) = self.current_dir.parent() {
                    self.current_dir = parent.to_path_buf();
                    self.refresh();
                }
            }
            if ui.button("🔄 Refresh").clicked() {
                self.refresh();
            }
            #[cfg(target_os = "android")]
            if ui.button("🖼 Pictures").clicked() {
                self.current_dir = PathBuf::from("/sdcard/Pictures");
                self.refresh();
            }
            #[cfg(not(target_os = "android"))]
            if ui.button("📂 Choose").clicked() {
                if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                    self.current_dir = folder;
                    self.refresh();
                }
            }
        });

        ui.label(format!("Path: {}", self.current_dir.display()));
        ui.separator();

        if let Some(err) = &self.error {
            ui.colored_label(egui::Color32::LIGHT_RED, err);
        }

        let mut next_dir: Option<PathBuf> = None;

        egui::ScrollArea::vertical().show(ui, |ui| {
            for path in &self.entries {
                let name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("(unknown)");

                if path.is_dir() {
                    if ui.button(format!("📁 {}", name)).clicked() {
                        next_dir = Some(path.clone());
                    }
                } else {
                    let ext = path
                        .extension()
                        .and_then(|e| e.to_str())
                        .map(|e| e.to_lowercase())
                        .unwrap_or_default();

                    let icon = match ext.as_str() {
                        "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" => "🖼",
                        "mp4" | "mkv" | "webm" | "mov" | "avi" => "🎬",
                        _ => "📄",
                    };

                    if ui.button(format!("{} {}", icon, name)).clicked() {
                        action = Some(ExplorerAction::OpenFile(path.clone()));
                    }
                }
            }
        });

        if let Some(dir) = next_dir {
            self.current_dir = dir;
            self.refresh();
        }

        action
    }
}
