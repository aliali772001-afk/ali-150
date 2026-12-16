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
    f.font_data.insert("inter".into(), egui::FontData::from_static(include_bytes!("../assets/inter.ttf")));
    f.font_data.insert("plex".into(), egui::FontData::from_static(include_bytes!("../assets/plex.ttf")));
    let list = f.families.entry(egui::FontFamily::Proportional).or_default();
    list.insert(0, "inter".into());
    list.insert(1, "plex".into());
    ctx.set_fonts(f);
}

const MONTHS: [&str; 12] = ["كانون الثاني", "شباط", "آذار", "نيسان", "أيار", "حزيران", "تموز", "آب", "أيلول", "تشرين الأول", "تشرين الثاني", "كانون الأول"];

impl MiniShell {
    pub fn month(&self, t: SystemTime) -> String {
        let d = DateTime::<Local>::from(t);
        let n: usize = d.format("%m").to_string().parse().unwrap_or(1);
        if self.arabic { format!("{} {}", d.format("%Y"), shape(MONTHS[n - 1])) } else { d.format("%B %Y").to_string() }
    }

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
        let card = |ui: &mut egui::Ui, title: String, body: &mut dyn FnMut(&mut egui::Ui)| {
            ui.add_space(14.0);
            ui.label(egui::RichText::new(title).size(13.0).weak());
            egui::Frame::none().fill(ui.visuals().faint_bg_color).rounding(14.0).inner_margin(14.0).show(ui, |ui| {
                ui.set_width(ui.available_width());
                body(ui);
            });
        };
        let (light, dark) = (self.tr("Light", "نهاري"), self.tr("Dark", "ليلي"));
        card(ui, self.tr("Appearance", "المظهر"), &mut |ui| {
            ui.columns(2, |c| {
                c[0].vertical_centered_justified(|ui| ui.selectable_value(&mut self.dark, false, light.as_str()));
                c[1].vertical_centered_justified(|ui| ui.selectable_value(&mut self.dark, true, dark.as_str()));
            });
        });
        card(ui, self.tr("Language", "اللغة"), &mut |ui| {
            ui.columns(2, |c| {
                c[0].vertical_centered_justified(|ui| ui.selectable_value(&mut self.arabic, false, "English"));
                c[1].vertical_centered_justified(|ui| ui.selectable_value(&mut self.arabic, true, shape("العربية")));
            });
        });
        card(ui, self.tr("Photos per row", "عدد الصور في الصف"), &mut |ui| {
            ui.columns(4, |c| {
                for (i, ui) in c.iter_mut().enumerate() {
                    ui.vertical_centered_justified(|ui| ui.selectable_value(&mut self.columns, i + 2, (i + 2).to_string()));
                }
            });
        });
        let update = self.tr("Update library", "تحديث المكتبة");
        card(ui, self.tr("Library", "المكتبة"), &mut |ui| {
            if ui.button(update.as_str()).clicked() { self.rescan(); }
        });
        ui.add_space(14.0);
        ui.weak("Ali 150 • 0.3");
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

}
