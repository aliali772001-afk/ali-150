pub mod apps;
pub mod video;

use apps::{
    file_explorer::{ExplorerAction, FileExplorerApp},
    image_viewer::ImageViewerApp,
    video_player::VideoPlayerApp,
};
use chrono::Local;
use eframe::egui;
use std::path::PathBuf;

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    use winit::platform::android::EventLoopBuilderExtAndroid;

    let _ = request_storage_permissions(&app);

    let options = eframe::NativeOptions {
        event_loop_builder: Some(Box::new(move |builder| {
            builder.with_android_app(app);
        })),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Ali 150",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            Ok(Box::new(MiniShell::default()))
        }),
    );
}

/// Asks the user for media access; without it the file explorer is empty.
#[cfg(target_os = "android")]
fn request_storage_permissions(
    app: &winit::platform::android::activity::AndroidApp,
) -> jni::errors::Result<()> {
    use jni::objects::{JObject, JValue};

    // SAFETY: both pointers come from the running AndroidApp and stay valid here.
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) }?;
    let mut env = vm.attach_current_thread()?;
    let activity = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };

    let sdk = env
        .get_static_field("android/os/Build$VERSION", "SDK_INT", "I")?
        .i()?;
    let names: &[&str] = if sdk >= 33 {
        &[
            "android.permission.READ_MEDIA_IMAGES",
            "android.permission.READ_MEDIA_VIDEO",
        ]
    } else {
        &["android.permission.READ_EXTERNAL_STORAGE"]
    };

    let empty = env.new_string("")?;
    let array = env.new_object_array(names.len() as i32, "java/lang/String", &empty)?;
    for (i, name) in names.iter().enumerate() {
        let value = env.new_string(name)?;
        env.set_object_array_element(&array, i as i32, &value)?;
    }
    env.call_method(
        &activity,
        "requestPermissions",
        "([Ljava/lang/String;I)V",
        &[JValue::Object(&array), JValue::Int(1)],
    )?;
    Ok(())
}

pub struct MiniShell {
    show_explorer: bool,
    show_image_viewer: bool,
    show_video_player: bool,
    explorer: FileExplorerApp,
    image_viewer: ImageViewerApp,
    video_player: VideoPlayerApp,
    status_message: String,
    last_log: String,
}

impl Default for MiniShell {
    fn default() -> Self {
        Self {
            show_explorer: true,
            show_image_viewer: false,
            show_video_player: false,
            explorer: FileExplorerApp::default(),
            image_viewer: ImageViewerApp::default(),
            video_player: VideoPlayerApp::default(),
            status_message: "Ready".to_string(),
            last_log: video::read_log(),
        }
    }
}

impl MiniShell {
    fn open_path(&mut self, ctx: &egui::Context, path: PathBuf) {
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_lowercase())
            .unwrap_or_default();

        match ext.as_str() {
            "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" => {
                self.image_viewer.load_image(ctx, &path);
                self.show_image_viewer = true;
                self.status_message = format!("Image: {}", path.display());
            }
            "mp4" | "mkv" | "webm" | "mov" | "avi" => {
                self.video_player.load_video(ctx, &path);
                self.show_video_player = true;
                self.status_message = format!("Video: {}", path.display());
            }
            _ => {
                self.status_message = format!("Unsupported: .{}", ext);
            }
        }
    }
}

impl eframe::App for MiniShell {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.strong("🦀 Ali 150");
                ui.separator();

                if ui.selectable_label(self.show_explorer, "📁 Files").clicked() {
                    self.show_explorer = !self.show_explorer;
                }
                if ui.selectable_label(self.show_image_viewer, "🖼 Images").clicked() {
                    self.show_image_viewer = !self.show_image_viewer;
                }
                if ui.selectable_label(self.show_video_player, "🎬 Video").clicked() {
                    self.show_video_player = !self.show_video_player;
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let now = Local::now().format("%H:%M").to_string();
                    ui.label(now);
                });
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(12.0);
                ui.heading("Ali 150");
                ui.label(&self.status_message);
                if !self.last_log.is_empty() {
                    ui.collapsing("Last video log", |ui| {
                        ui.monospace(&self.last_log);
                    });
                }
            });
        });

        let mut explorer_open = self.show_explorer;
        let mut pending_open: Option<PathBuf> = None;
        egui::Window::new("📁 File Explorer")
            .open(&mut explorer_open)
            .default_size([320.0, 400.0])
            .resizable(true)
            .show(ctx, |ui| {
                if let Some(ExplorerAction::OpenFile(path)) = self.explorer.ui(ui) {
                    pending_open = Some(path);
                }
            });
        self.show_explorer = explorer_open;

        if let Some(path) = pending_open {
            self.open_path(ctx, path);
        }

        let mut img_open = self.show_image_viewer;
        egui::Window::new("🖼 Image Viewer")
            .open(&mut img_open)
            .default_size([340.0, 380.0])
            .resizable(true)
            .show(ctx, |ui| {
                self.image_viewer.ui(ctx, ui);
            });
        self.show_image_viewer = img_open;

        let mut vid_open = self.show_video_player;
        egui::Window::new("🎬 Video Player")
            .open(&mut vid_open)
            .default_size([340.0, 340.0])
            .resizable(true)
            .show(ctx, |ui| {
                self.video_player.ui(ctx, ui);
            });
        self.show_video_player = vid_open;
    }
}
