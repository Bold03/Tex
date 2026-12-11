use super::bake::PbrSet;
use image::{ImageBuffer, Luma, Rgba};
use std::path::Path;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Png,
    Tga,
}

impl Format {
    pub fn ext(self) -> &'static str {
        match self {
            Format::Png => "png",
            Format::Tga => "tga",
        }
    }
}

pub fn export(set: &PbrSet, dir: &Path, name: &str, fmt: Format) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let s = set.size;
    let path = |map: &str| dir.join(format!("{name}_{map}.{}", fmt.ext()));
    let err = |e: image::ImageError| e.to_string();

    let rgba = |data: &[u8]| ImageBuffer::<Rgba<u8>, _>::from_raw(s, s, data.to_vec());
    let gray = |data: &[u8]| {
        let px: Vec<u8> = data.iter().step_by(4).copied().collect();
        ImageBuffer::<Luma<u8>, _>::from_raw(s, s, px)
    };

    for (map, data) in [("albedo", &set.albedo), ("normal", &set.normal)] {
        rgba(data).ok_or("ukuran buffer salah")?.save(path(map)).map_err(err)?;
    }
    for (map, data) in [
        ("roughness", &set.roughness),
        ("metallic", &set.metallic),
        ("ao", &set.ao),
    ] {
        gray(data).ok_or("ukuran buffer salah")?.save(path(map)).map_err(err)?;
    }

    let to01 = |v: &f32| v.clamp(0.0, 1.0);
    if fmt == Format::Png {
        let px: Vec<u16> = set.height.iter().map(|v| (to01(v) * 65535.0) as u16).collect();
        ImageBuffer::<Luma<u16>, _>::from_raw(s, s, px)
            .ok_or("ukuran buffer salah")?
            .save(path("height"))
            .map_err(err)
    } else {
        let px: Vec<u8> = set.height.iter().map(|v| (to01(v) * 255.0) as u8).collect();
        ImageBuffer::<Luma<u8>, _>::from_raw(s, s, px)
            .ok_or("ukuran buffer salah")?
            .save(path("height"))
            .map_err(err)
    }
}
