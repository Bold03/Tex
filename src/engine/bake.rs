use super::GpuContext;
use bytemuck::{Pod, Zeroable};

pub struct BakeParams {
    pub normal_strength: f32,
    pub roughness: f32,
    pub metallic: f32,
    pub color_a: [f32; 3],
    pub color_b: [f32; 3],
}

impl Default for BakeParams {
    fn default() -> Self {
        Self {
            normal_strength: 4.0,
            roughness: 0.7,
            metallic: 0.0,
            color_a: [0.18, 0.16, 0.14],
            color_b: [0.62, 0.58, 0.52],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Uniform {
    size: u32,
    normal_strength: f32,
    roughness: f32,
    metallic: f32,
    color_a: [f32; 4],
    color_b: [f32; 4],
}

/// Semua peta PBR. Peta berformat RGBA8, `height` berupa f32 0..1.
pub struct PbrSet {
    pub size: u32,
    pub height: Vec<f32>,
    pub albedo: Vec<u8>,
    pub normal: Vec<u8>,
    pub roughness: Vec<u8>,
    pub metallic: Vec<u8>,
    pub ao: Vec<u8>,
}

pub fn bake(gpu: &GpuContext, height: Vec<f32>, size: u32, p: &BakeParams) -> PbrSet {
    let u = Uniform {
        size,
        normal_strength: p.normal_strength,
        roughness: p.roughness,
        metallic: p.metallic,
        color_a: [p.color_a[0], p.color_a[1], p.color_a[2], 1.0],
        color_b: [p.color_b[0], p.color_b[1], p.color_b[2], 1.0],
    };
    let map_bytes = (size as usize) * (size as usize) * 4;
    let raw = gpu.dispatch(
        include_str!("pbr.wgsl"),
        bytemuck::bytes_of(&u),
        &[bytemuck::cast_slice(&height)],
        (map_bytes * 5) as u64,
        size,
    );
    let mut chunks = raw.chunks_exact(map_bytes).map(<[u8]>::to_vec);
    let mut next = || chunks.next().unwrap_or_default();
    PbrSet {
        size,
        height,
        albedo: next(),
        normal: next(),
        roughness: next(),
        metallic: next(),
        ao: next(),
    }
}
