use crate::engine::bake::{bake, BakeParams, PbrSet};
use crate::engine::export::{export, Format};
use crate::engine::GpuContext;
use crate::generators::noise::Fbm;
use crate::generators::TextureGenerator;
use eframe::egui::{self, Color32, ColorImage, Pos2, Rect, TextureHandle, TextureOptions};

const MAPS: [&str; 6] = ["Albedo", "Normal", "Roughness", "Metallic", "AO", "Height"];
const SIZES: [u32; 4] = [256, 512, 1024, 2048];

pub struct App {
    gpu: Result<GpuContext, String>,
    generators: Vec<Box<dyn TextureGenerator>>,
    active: usize,
    bake: BakeParams,
    size: u32,
    set: Option<PbrSet>,
    textures: Vec<TextureHandle>,
    selected: usize,
    tile: bool,
    format: Format,
    dirty: bool,
    status: String,
}

impl App {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self {
            gpu: GpuContext::new(),
            generators: vec![Box::new(Fbm::default())],
            active: 0,
            bake: BakeParams::default(),
            size: 512,
            set: None,
            textures: Vec::new(),
            selected: 0,
            tile: true,
            format: Format::Png,
            dirty: true,
            status: String::new(),
        }
    }

    fn regenerate(&mut self, ctx: &egui::Context) {
        let Ok(gpu) = &self.gpu else { return };
        let height = self.generators[self.active].generate(gpu, self.size);
        let set = bake(gpu, height, self.size, &self.bake);

        let dim = [self.size as usize, self.size as usize];
        let gray: Vec<u8> = set
            .height
            .iter()
            .flat_map(|v| {
                let g = (v.clamp(0.0, 1.0) * 255.0) as u8;
                [g, g, g, 255]
            })
            .collect();
        let images = [&set.albedo, &set.normal, &set.roughness, &set.metallic, &set.ao, &gray];
        self.textures = images
            .iter()
            .zip(MAPS)
            .map(|(data, name)| {
                ctx.load_texture(
                    name,
                    ColorImage::from_rgba_unmultiplied(dim, data),
                    TextureOptions::LINEAR,
                )
            })
            .collect();
        self.set = Some(set);
    }

    fn controls(&mut self, ui: &mut egui::Ui) {
        let mut changed = false;

        ui.heading("Generator");
        egui::ComboBox::from_id_source("gen")
            .selected_text(self.generators[self.active].name())
            .show_ui(ui, |ui| {
                for i in 0..self.generators.len() {
                    let name = self.generators[i].name();
                    changed |= ui.selectable_value(&mut self.active, i, name).changed();
                }
            });

        egui::ComboBox::from_label("Resolusi")
            .selected_text(format!("{0}x{0}", self.size))
            .show_ui(ui, |ui| {
                for s in SIZES {
                    changed |= ui
                        .selectable_value(&mut self.size, s, format!("{s}x{s}"))
                        .changed();
                }
            });

        let g = &mut self.generators[self.active];
        let c = g.common();
        changed |= ui
            .add(egui::DragValue::new(&mut c.seed).prefix("Seed: "))
            .changed();
        changed |= ui
            .add(egui::Slider::new(&mut c.scale, 1.0..=32.0).text("Scale"))
            .changed();
        changed |= ui
            .add(egui::Slider::new(&mut c.intensity, 0.0..=1.0).text("Intensity"))
            .changed();
        changed |= ui
            .add(egui::Slider::new(&mut c.contrast, 0.5..=4.0).text("Contrast"))
            .changed();
        changed |= g.extra_ui(ui);

        ui.separator();
        ui.heading("Material");
        changed |= ui
            .add(egui::Slider::new(&mut self.bake.normal_strength, 0.0..=16.0).text("Normal"))
            .changed();
        changed |= ui
            .add(egui::Slider::new(&mut self.bake.roughness, 0.0..=1.0).text("Roughness"))
            .changed();
        changed |= ui
            .add(egui::Slider::new(&mut self.bake.metallic, 0.0..=1.0).text("Metallic"))
            .changed();
        ui.horizontal(|ui| {
            changed |= egui::color_picker::color_edit_button_rgb(ui, &mut self.bake.color_a).changed();
            changed |= egui::color_picker::color_edit_button_rgb(ui, &mut self.bake.color_b).changed();
            ui.label("Warna gelap / terang");
        });

        ui.separator();
        ui.heading("Export");
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.format, Format::Png, "PNG");
            ui.selectable_value(&mut self.format, Format::Tga, "TGA");
        });
        if ui.button("Export semua map").clicked() {
            if let Some(set) = &self.set {
                self.status = match export(set, "output".as_ref(), "texture", self.format) {
                    Ok(()) => "Tersimpan di folder 'output'".into(),
                    Err(e) => format!("Gagal: {e}"),
                };
            }
        }
        ui.label(&self.status);

        self.dirty |= changed;
    }

    fn preview(&self, ui: &mut egui::Ui) {
        let Some(tex) = self.textures.get(self.selected) else { return };
        let side = ui.available_width().min(ui.available_height());
        let (rect, _) = ui.allocate_exact_size(egui::vec2(side, side), egui::Sense::hover());
        let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        let n = if self.tile { 2 } else { 1 };
        let cell = side / n as f32;
        for y in 0..n {
            for x in 0..n {
                let min = rect.min + egui::vec2(x as f32 * cell, y as f32 * cell);
                let r = Rect::from_min_size(min, egui::vec2(cell, cell));
                ui.painter().image(tex.id(), r, uv, Color32::WHITE);
            }
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Err(e) = &self.gpu {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.heading("GPU tidak tersedia");
                ui.label(e);
            });
            return;
        }

        egui::SidePanel::left("controls")
            .min_width(280.0)
            .show(ctx, |ui| self.controls(ui));

        if self.dirty || self.set.is_none() {
            self.dirty = false;
            self.regenerate(ctx);
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                for (i, name) in MAPS.iter().enumerate() {
                    ui.selectable_value(&mut self.selected, i, *name);
                }
                ui.checkbox(&mut self.tile, "Tiling 2x2");
            });
            self.preview(ui);
        });
    }
}
