use eframe::egui;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const FRAME_W: usize = 640;
const FRAME_H: usize = 360;
const TARGET_FPS: u64 = 24;

pub struct VideoPlayerApp {
    current_path: Option<PathBuf>,
    child: Option<Child>,
    texture: Option<egui::TextureHandle>,
    frame_buf: Vec<u8>,
    playing: bool,
    last_frame_time: Instant,
    error: Option<String>,
}

impl Default for VideoPlayerApp {
    fn default() -> Self {
        Self {
            current_path: None,
            child: None,
            texture: None,
            frame_buf: vec![0u8; FRAME_W * FRAME_H * 4],
            playing: false,
            last_frame_time: Instant::now(),
            error: None,
        }
    }
}

impl Drop for VideoPlayerApp {
    fn drop(&mut self) {
        self.stop_process();
    }
}

impl VideoPlayerApp {
    fn stop_process(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        self.playing = false;
    }

    pub fn load_video(&mut self, path: &Path) {
        self.stop_process();
        self.error = None;
        self.current_path = Some(path.to_path_buf());

        #[cfg(target_os = "android")]
        {
            self.error = Some(
                "Video playback is not supported on Android yet."
                    .to_string(),
            );
            return;
        }

        #[cfg(not(target_os = "android"))]
        {
            let spawn = Command::new("ffmpeg")
                .args([
                    "-re",
                    "-i",
                    &path.to_string_lossy(),
                    "-vf",
                    &format!("scale={}:{}", FRAME_W, FRAME_H),
                    "-r",
                    &TARGET_FPS.to_string(),
                    "-f",
                    "rawvideo",
                    "-pix_fmt",
                    "rgba",
                    "-",
                ])
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn();

            match spawn {
                Ok(child) => {
                    self.child = Some(child);
                    self.playing = true;
                    self.last_frame_time = Instant::now();
                }
                Err(err) => {
                    self.error = Some(format!("Could not start ffmpeg: {}", err));
                }
            }
        }
    }

    pub fn ui(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            #[cfg(not(target_os = "android"))]
            if ui.button("📂 Open").clicked() {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("Videos", &["mp4", "mkv", "webm", "mov", "avi"])
                    .pick_file()
                {
                    self.load_video(&path);
                }
            }

            if self.playing {
                if ui.button("⏹ Stop").clicked() {
                    self.stop_process();
                }
            } else if let Some(path) = self.current_path.clone() {
                if ui.button("▶ Replay").clicked() {
                    self.load_video(&path);
                }
            }
        });

        ui.separator();

        if let Some(err) = &self.error {
            ui.colored_label(egui::Color32::LIGHT_RED, err);
            return;
        }

        if self.playing && self.last_frame_time.elapsed() >= Duration::from_millis(1000 / TARGET_FPS) {
            if let Some(child) = &mut self.child {
                if let Some(stdout) = &mut child.stdout {
                    if stdout.read_exact(&mut self.frame_buf).is_ok() {
                        let image = egui::ColorImage::from_rgba_unmultiplied(
                            [FRAME_W, FRAME_H],
                            &self.frame_buf,
                        );
                        match &mut self.texture {
                            Some(tex) => tex.set(image, egui::TextureOptions::LINEAR),
                            None => {
                                self.texture = Some(ctx.load_texture(
                                    "video_frame",
                                    image,
                                    egui::TextureOptions::LINEAR,
                                ));
                            }
                        }
                        self.last_frame_time = Instant::now();
                    } else {
                        self.stop_process();
                    }
                }
            }
        }

        if self.playing {
            ctx.request_repaint_after(Duration::from_millis(1000 / TARGET_FPS));
        }

        if let Some(tex) = &self.texture {
            let avail = ui.available_size();
            let scale = (avail.x / FRAME_W as f32).min(avail.y / FRAME_H as f32).min(1.0);
            let draw_size = egui::vec2(FRAME_W as f32 * scale, FRAME_H as f32 * scale);
            ui.centered_and_justified(|ui| {
                ui.image((tex.id(), draw_size));
            });
        } else {
            ui.centered_and_justified(|ui| {
                ui.label("Select a video from File Explorer.");
            });
        }
    }
}
