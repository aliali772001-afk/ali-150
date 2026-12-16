#[cfg(not(target_os = "android"))]
fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1120.0, 720.0])
            .with_min_inner_size([720.0, 480.0])
            .with_title("Ali 150"),
        ..Default::default()
    };

    eframe::run_native(
        "Ali 150",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(eframe::egui::Visuals::dark());
            Ok(Box::new(rust_mini_shell::MiniShell::default()))
        }),
    )
}

#[cfg(target_os = "android")]
fn main() {}
