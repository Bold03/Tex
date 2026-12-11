use crate::engine::GpuContext;
use crate::generators::{CommonParams, TextureGenerator};
use bytemuck::{Pod, Zeroable};
use eframe::egui;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Uniform {
    size: u32,
    seed: u32,
    scale: f32,
    intensity: f32,
    contrast: f32,
    octaves: u32,
    _pad: [u32; 2],
}

pub struct Fbm {
    pub common: CommonParams,
    pub octaves: u32,
}

impl Default for Fbm {
    fn default() -> Self {
        Self {
            common: CommonParams::default(),
            octaves: 5,
        }
    }
}

impl TextureGenerator for Fbm {
    fn name(&self) -> &'static str {
        "Noise: FBM (Perlin)"
    }

    fn common(&mut self) -> &mut CommonParams {
        &mut self.common
    }

    fn generate(&self, gpu: &GpuContext, size: u32) -> Vec<f32> {
        let u = Uniform {
            size,
            seed: self.common.seed,
            scale: self.common.scale,
            intensity: self.common.intensity,
            contrast: self.common.contrast,
            octaves: self.octaves,
            _pad: [0; 2],
        };
        let bytes = gpu.dispatch(
            include_str!("fbm.wgsl"),
            bytemuck::bytes_of(&u),
            &[],
            u64::from(size) * u64::from(size) * 4,
            size,
        );
        bytemuck::cast_slice(&bytes).to_vec()
    }

    fn extra_ui(&mut self, ui: &mut egui::Ui) -> bool {
        ui.add(egui::Slider::new(&mut self.octaves, 1..=8).text("Octaves"))
            .changed()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn output_in_range_and_tileable() {
        let Ok(gpu) = GpuContext::new() else { return };
        let size = 64usize;
        let h = Fbm::default().generate(&gpu, size as u32);
        assert_eq!(h.len(), size * size);
        assert!(h.iter().all(|v| (0.0..=1.0).contains(v)));
        let edge: f32 = (0..size)
            .map(|y| (h[y * size] - h[y * size + size - 1]).abs())
            .sum::<f32>()
            / size as f32;
        let inner: f32 = (0..size)
            .map(|y| (h[y * size + 31] - h[y * size + 32]).abs())
            .sum::<f32>()
            / size as f32;
        assert!(edge < inner * 3.0 + 0.05);
    }
}
