use eframe::egui;
use std::fs;
use std::path::{Path, PathBuf};

pub struct ImageViewerApp {
    current_path: Option<PathBuf>,
    texture: Option<egui::TextureHandle>,
    dimensions: Option<[usize; 2]>,
    zoom: f32,
    fit_to_window: bool,
    error: Option<String>,
}

impl Default for ImageViewerApp {
    fn default() -> Self {
        Self {
            current_path: None,
            texture: None,
            dimensions: None,
            zoom: 1.0,
            fit_to_window: true,
            error: None,
        }
    }
}

impl ImageViewerApp {
    pub fn load_image(&mut self, ctx: &egui::Context, path: &Path) {
        self.error = None;
        self.current_path = Some(path.to_path_buf());

        match fs::read(path).and_then(|bytes| {
            image::load_from_memory(&bytes)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
        }) {
            Ok(img) => {
                let rgba = img.to_rgba8();
                let size = [rgba.width() as usize, rgba.height() as usize];
                let color_image = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                let handle = ctx.load_texture(
                    path.to_string_lossy().to_string(),
                    color_image,
                    egui::TextureOptions::LINEAR,
                );
                self.dimensions = Some(size);
                self.texture = Some(handle);
            }
            Err(err) => {
                self.error = Some(format!("Failed to load image: {}", err));
                self.texture = None;
                self.dimensions = None;
            }
        }
    }

    pub fn ui(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            #[cfg(not(target_os = "android"))]
            if ui.button("📂 Open").clicked() {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("Images", &["png", "jpg", "jpeg", "gif", "webp", "bmp"])
                    .pick_file()
                {
                    self.load_image(ctx, &path);
                }
            }
            #[cfg(target_os = "android")]
            let _ = ctx;

            ui.checkbox(&mut self.fit_to_window, "Fit");

            if !self.fit_to_window {
                ui.add(egui::Slider::new(&mut self.zoom, 0.1..=4.0).text("Zoom"));
            }

            if let Some([w, h]) = self.dimensions {
                ui.label(format!("{}x{}", w, h));
            }
        });

        ui.separator();

        if let Some(err) = &self.error {
            ui.colored_label(egui::Color32::LIGHT_RED, err);
            return;
        }

        if let Some(tex) = &self.texture {
            let [w, h] = self.dimensions.unwrap_or([1, 1]);
            let avail = ui.available_size();

            let draw_size = if self.fit_to_window {
                let scale = (avail.x / w as f32).min(avail.y / h as f32).min(1.0);
                egui::vec2(w as f32 * scale, h as f32 * scale)
            } else {
                egui::vec2(w as f32 * self.zoom, h as f32 * self.zoom)
            };

            egui::ScrollArea::both().show(ui, |ui| {
                ui.centered_and_justified(|ui| {
                    ui.image((tex.id(), draw_size));
                });
            });
        } else {
            ui.centered_and_justified(|ui| {
                ui.label("Select an image from File Explorer.");
            });
        }
    }
}
