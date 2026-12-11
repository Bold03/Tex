pub mod noise;

use crate::engine::GpuContext;

#[derive(Clone, Copy)]
pub struct CommonParams {
    pub seed: u32,
    pub scale: f32,
    pub intensity: f32,
    pub contrast: f32,
}

impl Default for CommonParams {
    fn default() -> Self {
        Self {
            seed: 1,
            scale: 4.0,
            intensity: 1.0,
            contrast: 1.5,
        }
    }
}

pub trait TextureGenerator {
    fn name(&self) -> &'static str;
    fn common(&mut self) -> &mut CommonParams;
    /// Menghasilkan height map tileable (size*size, nilai 0..1) lewat GPU.
    fn generate(&self, gpu: &GpuContext, size: u32) -> Vec<f32>;
    /// Parameter tambahan khusus generator; kembalikan true bila ada yang berubah.
    fn extra_ui(&mut self, _ui: &mut eframe::egui::Ui) -> bool {
        false
    }
}
