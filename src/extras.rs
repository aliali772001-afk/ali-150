use super::*;

pub fn is_video(p: &Path) -> bool {
    let e = p.extension().and_then(|x| x.to_str()).unwrap_or("").to_lowercase();
    ["mp4", "mkv", "webm", "3gp", "mov"].contains(&e.as_str())
}

/// egui has no Arabic shaping: join the letters and put them in visual order.
pub fn shape(s: &str) -> String {
    ar_reshaper::reshape_line(s).chars().rev().collect()
}

pub fn fonts(ctx: &egui::Context) {
    let mut f = egui::FontDefinitions::default();
    f.font_data.insert("ar".into(), egui::FontData::from_static(include_bytes!("../assets/DejaVuSans.ttf")));
    let list = f.families.entry(egui::FontFamily::Proportional).or_default();
    list.push("ar".into());
    if let Ok(b) = std::fs::read("/system/fonts/Roboto-Regular.ttf") {
        f.font_data.insert("roboto".into(), egui::FontData::from_owned(b));
        list.insert(0, "roboto".into());
    }
    ctx.set_fonts(f);
}

pub struct Edit {
    path: PathBuf,
    base: DynamicImage,
    turns: u8,
    flip: bool,
    filter: u8,
    bright: i32,
    crop: u8,
    preview: Option<egui::TextureHandle>,
}

impl Edit {
    fn apply(&self, mut img: DynamicImage) -> DynamicImage {
        let ratio = [0.0, 1.0, 4.0 / 3.0, 16.0 / 9.0][self.crop as usize];
        img = match self.turns { 1 => img.rotate90(), 2 => img.rotate180(), 3 => img.rotate270(), _ => img };
        if self.flip { img = img.fliph(); }
        if ratio > 0.0 {
            let (w, h) = (img.width(), img.height());
            let cw = w.min((h as f32 * ratio) as u32).max(1);
            let ch = h.min((cw as f32 / ratio) as u32).max(1);
            img = img.crop_imm((w - cw) / 2, (h - ch) / 2, cw, ch);
        }
        img = match self.filter {
            1 => img.grayscale(),
            2 | 3 | 4 => {
                let k = match self.filter { 2 => [1.15, 1.0, 0.8], 3 => [1.15, 1.05, 0.95], _ => [0.85, 1.0, 1.15] };
                let src = if self.filter == 2 { img.grayscale() } else { img };
                let mut rgb = src.to_rgb8();
                for p in rgb.pixels_mut() {
                    for i in 0..3 { p[i] = (p[i] as f32 * k[i]).min(255.0) as u8; }
                }
                DynamicImage::ImageRgb8(rgb)
            }
            5 => img.adjust_contrast(30.0),
            _ => img,
        };
        img.brighten(self.bright)
    }
}

fn load(path: &Path) -> Option<DynamicImage> {
    let mut d = image::ImageReader::open(path).ok()?.with_guessed_format().ok()?.into_decoder().ok()?;
    let o = d.orientation().ok();
    let mut img = DynamicImage::from_decoder(d).ok()?;
    if let Some(o) = o { img.apply_orientation(o); }
    Some(img)
}

impl MiniShell {
    pub fn tr(&self, en: &str, ar: &str) -> String {
        if self.arabic { shape(ar) } else { en.to_string() }
    }

    pub fn save_settings(&self) {
        if let Some(f) = &self.settings_file {
            let _ = std::fs::write(f, format!("{} {} {}", self.dark as u8, self.arabic as u8, self.columns));
        }
    }

    pub fn settings(&mut self, ui: &mut egui::Ui) {
        let before = (self.dark, self.arabic, self.columns);
        ui.add_space(12.0);
        ui.label(self.tr("Appearance", "المظهر"));
        ui.horizontal(|ui| {
            let (l, d) = (self.tr("Light", "نهاري"), self.tr("Dark", "ليلي"));
            ui.selectable_value(&mut self.dark, false, l);
            ui.selectable_value(&mut self.dark, true, d);
        });
        ui.separator();
        ui.label(self.tr("Language", "اللغة"));
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.arabic, false, "English");
            ui.selectable_value(&mut self.arabic, true, shape("العربية"));
        });
        ui.separator();
        ui.label(self.tr("Photos per row", "عدد الصور في الصف"));
        ui.add(egui::Slider::new(&mut self.columns, 2..=5));
        ui.separator();
        if ui.button(self.tr("Rescan library", "تحديث المكتبة")).clicked() { self.rescan(); }
        ui.separator();
        ui.weak("Ali 150 • 0.2");
        if before != (self.dark, self.arabic, self.columns) { self.save_settings(); }
    }

    pub fn info(&mut self, ctx: &egui::Context, path: &Path) {
        let mut open = self.show_info;
        egui::Window::new(self.tr("Info", "معلومات")).open(&mut open).collapsible(false).resizable(false)
            .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0)).show(ctx, |ui| {
            ui.set_max_width(300.0);
            ui.label(path.file_name().unwrap_or_default().to_string_lossy());
            if let Ok((w, h)) = image::image_dimensions(path) {
                ui.label(format!("{w} × {h} px  ({:.1} MP)", w as f64 * h as f64 / 1e6));
            }
            if let Ok(m) = std::fs::metadata(path) {
                ui.label(format!("{:.2} MB", m.len() as f64 / 1048576.0));
                if let Ok(t) = m.modified() {
                    ui.label(DateTime::<Local>::from(t).format("%d %b %Y  %H:%M").to_string());
                }
            }
            ui.label(path.display().to_string());
        });
        self.show_info = open;
    }

    pub fn start_edit(&mut self, path: PathBuf) {
        if let Some(img) = load(&path) {
            self.edit = Some(Edit { path, base: img.thumbnail(1200, 1200), turns: 0, flip: false, filter: 0, bright: 0, crop: 0, preview: None });
        }
    }

    pub fn editor(&mut self, ui: &mut egui::Ui) {
        let Some(mut e) = self.edit.take() else { return };
        let (mut close, mut save, mut changed) = (false, false, false);
        ui.horizontal(|ui| {
            close = ui.button(self.tr("Cancel", "إلغاء")).clicked();
            save = ui.button(self.tr("Save copy", "حفظ نسخة")).clicked();
        });
        ui.horizontal_wrapped(|ui| {
            if ui.button(self.tr("Rotate", "تدوير")).clicked() { e.turns = (e.turns + 1) % 4; changed = true; }
            if ui.button(self.tr("Flip", "قلب")).clicked() { e.flip = !e.flip; changed = true; }
        });
        ui.horizontal_wrapped(|ui| {
            ui.label(self.tr("Crop", "قص"));
            for (i, n) in [self.tr("Original", "الأصلي"), "1:1".into(), "4:3".into(), "16:9".into()].into_iter().enumerate() {
                changed |= ui.selectable_value(&mut e.crop, i as u8, n).changed();
            }
        });
        ui.horizontal_wrapped(|ui| {
            let names = [("None", "بدون"), ("Mono", "أبيض وأسود"), ("Sepia", "بني"), ("Warm", "دافئ"), ("Cool", "بارد"), ("Vivid", "قوي")];
            for (i, (en, ar)) in names.into_iter().enumerate() {
                changed |= ui.selectable_value(&mut e.filter, i as u8, self.tr(en, ar)).changed();
            }
        });
        ui.horizontal(|ui| {
            ui.label(self.tr("Brightness", "السطوع"));
            changed |= ui.add(egui::Slider::new(&mut e.bright, -80..=80)).changed();
        });
        if changed || e.preview.is_none() {
            let rgba = e.apply(e.base.clone()).to_rgba8();
            let img = egui::ColorImage::from_rgba_unmultiplied([rgba.width() as usize, rgba.height() as usize], rgba.as_raw());
            e.preview = Some(ui.ctx().load_texture("edit", img, egui::TextureOptions::LINEAR));
        }
        if let Some(t) = &e.preview {
            let s = t.size_vec2();
            let a = ui.available_size();
            ui.image((t.id(), s * (a.x / s.x).min(a.y / s.y)));
        }
        if save {
            let dir = Path::new(if cfg!(target_os = "android") { "/sdcard/Pictures/Ali150" } else { "." });
            let stamp = Local::now().format("%Y%m%d_%H%M%S");
            let ok = load(&e.path).is_some_and(|img| {
                std::fs::create_dir_all(dir).is_ok()
                    && e.apply(img).to_rgb8().save(dir.join(format!("edit_{stamp}.jpg"))).is_ok()
            });
            if ok { self.open = None; self.rescan(); return; }
            self.error = true;
        }
        if self.error { ui.colored_label(Color32::RED, self.tr("Could not save", "تعذر الحفظ")); }
        if close { self.error = false; } else { self.edit = Some(e); }
    }
}
