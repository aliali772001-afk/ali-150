use crate::video::Player;
use eframe::egui;
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Default)]
pub struct VideoPlayerApp {
    path: Option<PathBuf>,
    player: Option<Player>,
    texture: Option<egui::TextureHandle>,
}

impl VideoPlayerApp {
    pub fn load_video(&mut self, ctx: &egui::Context, path: &Path) {
        self.texture = None;
        self.player = Some(Player::start(path.to_path_buf(), ctx.clone()));
        self.path = Some(path.to_path_buf());
    }

    pub fn ui(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        let Some(path) = self.path.clone() else {
            ui.label("Open a video from the file explorer.");
            return;
        };
        ui.label(path.file_name().and_then(|n| n.to_str()).unwrap_or("video"));

        let (mut toggle, mut replay) = (false, false);
        if let Some(p) = &self.player {
            if let Some(img) = p.frame() {
                match &mut self.texture {
                    Some(t) => t.set(img, egui::TextureOptions::LINEAR),
                    None => self.texture = Some(ctx.load_texture("video", img, egui::TextureOptions::LINEAR)),
                }
            }
            ui.horizontal(|ui| {
                let label = if p.ended() { "⟲ Replay" } else if p.paused() { "▶ Play" } else { "⏸ Pause" };
                if ui.button(label).clicked() {
                    if p.ended() { replay = true } else { toggle = true }
                }
            });
            ctx.request_repaint_after(Duration::from_millis(100));
        }
        if toggle {
            if let Some(p) = &self.player {
                p.toggle();
            }
        }
        if replay {
            self.load_video(ctx, &path);
        }
        if let Some(t) = &self.texture {
            let size = t.size_vec2();
            let scale = (ui.available_width() / size.x).min(1.0e3);
            ui.image((t.id(), size * scale));
        }
    }
}
