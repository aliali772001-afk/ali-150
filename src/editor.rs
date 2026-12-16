use super::*;
use egui::{Stroke, RichText};

const GOLD: Color32 = Color32::from_rgb(255, 196, 0);
const FILTERS: [(&str, &str); 6] = [("Original", "الأصلي"), ("Vivid", "حيوي"), ("Warm", "دافئ"), ("Cool", "بارد"), ("Mono", "أحادي"), ("Sepia", "بني")];
const ADJUST: [(&str, &str); 4] = [("Brightness", "السطوع"), ("Contrast", "التباين"), ("Saturation", "الإشباع"), ("Warmth", "الدفء")];

pub struct Edit {
    path: PathBuf,
    base: DynamicImage,
    turns: u8,
    flip: bool,
    filter: usize,
    adj: [f32; 4],
    tool: usize,
    which: usize,
    crop: Rect,
    corner: Option<(bool, bool)>,
    preview: Option<egui::TextureHandle>,
    thumbs: Vec<egui::TextureHandle>,
}

fn full() -> Rect { Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)) }

fn turn(mut img: DynamicImage, turns: u8, flip: bool) -> DynamicImage {
    img = match turns { 1 => img.rotate90(), 2 => img.rotate180(), 3 => img.rotate270(), _ => img };
    if flip { img.fliph() } else { img }
}

fn color(img: &DynamicImage, filter: usize, a: [f32; 4]) -> image::RgbImage {
    let mut out = img.to_rgb8();
    let [bright, contrast, sat, warm] = a.map(|v| v / 100.0);
    let (fs, fw, fc) = [(1.0, 0.0, 0.0), (1.35, 0.0, 0.12), (1.0, 0.3, 0.0), (1.0, -0.3, 0.0), (0.0, 0.0, 0.1), (0.0, 0.6, 0.0)][filter];
    let (s, w, c) = ((1.0 + sat) * fs, warm * 0.4 + fw * 0.4, 1.0 + contrast * 0.6 + fc);
    for p in out.pixels_mut() {
        let grey = 0.3 * p[0] as f32 + 0.59 * p[1] as f32 + 0.11 * p[2] as f32;
        for i in 0..3 {
            let v = (grey + (p[i] as f32 - grey) * s) * [1.0 + w, 1.0, 1.0 - w][i];
            p[i] = ((v - 128.0) * c + 128.0 + bright * 90.0).clamp(0.0, 255.0) as u8;
        }
    }
    out
}

fn upload(ctx: &egui::Context, img: image::RgbImage) -> egui::TextureHandle {
    let c = egui::ColorImage::from_rgb([img.width() as usize, img.height() as usize], img.as_raw());
    ctx.load_texture("edit", c, egui::TextureOptions::LINEAR)
}

fn cut(img: DynamicImage, r: Rect) -> DynamicImage {
    let (w, h) = (img.width() as f32, img.height() as f32);
    img.crop_imm((r.min.x * w) as u32, (r.min.y * h) as u32, ((r.width() * w) as u32).max(1), ((r.height() * h) as u32).max(1))
}

impl MiniShell {
    pub fn start_edit(&mut self, path: PathBuf) {
        let open = || {
            let mut d = image::ImageReader::open(&path).ok()?.with_guessed_format().ok()?.into_decoder().ok()?;
            let o = d.orientation().ok();
            let mut img = DynamicImage::from_decoder(d).ok()?;
            if let Some(o) = o { img.apply_orientation(o); }
            Some(img)
        };
        if let Some(img) = open() {
            self.error = false;
            self.edit = Some(Edit { base: img.thumbnail(900, 900), path, turns: 0, flip: false, filter: 0, adj: [0.0; 4], tool: 0, which: 0, crop: full(), corner: None, preview: None, thumbs: Vec::new() });
        }
    }

    fn save_edit(&mut self, e: &Edit) -> bool {
        let Ok(mut d) = image::ImageReader::open(&e.path).and_then(|r| r.with_guessed_format()).map_err(image::ImageError::IoError).and_then(|r| r.into_decoder()) else { return false };
        let o = d.orientation().ok();
        let Ok(mut img) = DynamicImage::from_decoder(d) else { return false };
        if let Some(o) = o { img.apply_orientation(o); }
        let img = cut(turn(img, e.turns, e.flip), e.crop);
        let dir = Path::new(if cfg!(target_os = "android") { "/sdcard/Pictures/Ali150" } else { "." });
        let name = format!("edit_{}.jpg", Local::now().format("%Y%m%d_%H%M%S"));
        std::fs::create_dir_all(dir).is_ok() && color(&img, e.filter, e.adj).save(dir.join(name)).is_ok()
    }

    pub fn editor(&mut self, ui: &mut egui::Ui) {
        let Some(mut e) = self.edit.take() else { return };
        let (mut close, mut save, mut redo, mut turned) = (false, false, e.preview.is_none(), e.thumbs.is_empty());
        egui::TopBottomPanel::top("ed_top").show_inside(ui, |ui| {
            ui.horizontal(|ui| {
                close = ui.button(self.tr("Cancel", "إلغاء")).clicked();
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    save = ui.button(RichText::new(self.tr("Done", "تم")).color(GOLD).strong()).clicked();
                });
            });
            if self.error { ui.colored_label(Color32::RED, self.tr("Could not save", "تعذر الحفظ")); }
        });
        egui::TopBottomPanel::bottom("ed_bottom").show_inside(ui, |ui| {
            ui.add_space(8.0);
            match e.tool {
                0 => {
                    ui.horizontal_wrapped(|ui| {
                        for (i, (en, ar)) in ADJUST.iter().enumerate() {
                            ui.selectable_value(&mut e.which, i, self.tr(en, ar));
                        }
                    });
                    ui.spacing_mut().slider_width = ui.available_width() - 70.0;
                    redo |= ui.add(egui::Slider::new(&mut e.adj[e.which], -100.0..=100.0).fixed_decimals(0)).changed();
                }
                1 => {
                    egui::ScrollArea::horizontal().show(ui, |ui| ui.horizontal(|ui| {
                        for (i, t) in e.thumbs.iter().enumerate() {
                            ui.vertical(|ui| {
                                let b = egui::ImageButton::new((t.id(), vec2(64.0, 64.0))).selected(e.filter == i);
                                if ui.add(b).clicked() { e.filter = i; redo = true; }
                                ui.small(self.tr(FILTERS[i].0, FILTERS[i].1));
                            });
                        }
                    }));
                }
                _ => {
                    ui.horizontal_wrapped(|ui| {
                        if ui.button(self.tr("Rotate", "تدوير")).clicked() { e.turns = (e.turns + 1) % 4; turned = true; }
                        if ui.button(self.tr("Flip", "قلب")).clicked() { e.flip = !e.flip; turned = true; }
                        let (w, h) = (e.base.width() as f32, e.base.height() as f32);
                        let img_ratio = if e.turns % 2 == 0 { w / h } else { h / w };
                        for (name, r) in [(self.tr("Free", "حر"), 0.0), ("1:1".into(), 1.0), ("4:3".into(), 4.0 / 3.0), ("16:9".into(), 16.0 / 9.0)] {
                            if ui.button(name).clicked() {
                                let k = if r == 0.0 { 1.0 } else { r / img_ratio };
                                e.crop = Rect::from_center_size(pos2(0.5, 0.5), vec2(k.min(1.0), (1.0 / k).min(1.0)));
                            }
                        }
                    });
                }
            }
            ui.separator();
            ui.columns(3, |cols| {
                for (i, (ui, (en, ar))) in cols.iter_mut().zip([("Adjust", "ضبط"), ("Filters", "فلاتر"), ("Crop", "قص")]).enumerate() {
                    ui.vertical_centered(|ui| {
                        let c = if e.tool == i { GOLD } else { Color32::GRAY };
                        if ui.add(egui::Button::new(RichText::new(self.tr(en, ar)).color(c)).frame(false)).clicked() { e.tool = i; }
                    });
                }
            });
            ui.add_space(28.0);
        });
        if turned {
            e.crop = full();
            let small = turn(e.base.thumbnail(96, 96), e.turns, e.flip);
            let side = small.width().min(small.height());
            let small = small.crop_imm(0, 0, side, side);
            e.thumbs = (0..FILTERS.len()).map(|i| upload(ui.ctx(), color(&small, i, [0.0; 4]))).collect();
        }
        if redo || turned {
            e.preview = Some(upload(ui.ctx(), color(&turn(e.base.clone(), e.turns, e.flip), e.filter, e.adj)));
        }
        egui::CentralPanel::default().show_inside(ui, |ui| {
            let Some(t) = &e.preview else { return };
            let (area, resp) = ui.allocate_exact_size(ui.available_size(), Sense::drag());
            let uv = if e.tool == 2 { full() } else { e.crop };
            let s = t.size_vec2() * uv.size();
            let fit = ((area.width() - 24.0) / s.x).min((area.height() - 24.0) / s.y);
            let r = Rect::from_center_size(area.center(), s * fit);
            ui.painter().image(t.id(), r, uv, Color32::WHITE);
            if e.tool != 2 { return; }
            let at = |p: egui::Pos2| r.min + p.to_vec2() * r.size();
            let c = Rect::from_min_max(at(e.crop.min), at(e.crop.max));
            if resp.drag_started() {
                e.corner = resp.interact_pointer_pos().map(|p| (p.x < c.center().x, p.y < c.center().y));
            }
            if let (Some((left, top)), Some(p)) = (e.corner, resp.interact_pointer_pos()) {
                let n = (p - r.min) / r.size();
                if left { e.crop.min.x = n.x.clamp(0.0, e.crop.max.x - 0.1) } else { e.crop.max.x = n.x.clamp(e.crop.min.x + 0.1, 1.0) }
                if top { e.crop.min.y = n.y.clamp(0.0, e.crop.max.y - 0.1) } else { e.crop.max.y = n.y.clamp(e.crop.min.y + 0.1, 1.0) }
            }
            if resp.drag_stopped() { e.corner = None; }
            ui.painter().rect_stroke(c, 0.0, Stroke::new(2.0, GOLD));
            for p in [c.left_top(), c.right_top(), c.left_bottom(), c.right_bottom()] {
                ui.painter().circle_filled(p, 9.0, GOLD);
            }
        });
        if save {
            if self.save_edit(&e) { self.open = None; self.rescan(); return; }
            self.error = true;
        }
        if !close { self.edit = Some(e); }
    }
}
