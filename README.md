# PBR Texture Generator

Generator tekstur PBR prosedural (Albedo, Normal, Roughness, Metallic, AO, Height) berbasis Rust + wgpu + egui.

## Menjalankan
```
cargo run --release
```
Hasil export tersimpan di folder `output/`.

## Cek kode
```
cargo check && cargo clippy --all-targets -- -D warnings
cargo test
```

## Rilis otomatis
Buat tag, mis. `v0.1.0`, lalu push. GitHub Actions akan membangun Windows, Linux, macOS dan membuat GitHub Release.

## Menambah generator baru
1. Buat folder/file di `src/generators/<kategori>/` dengan shader `.wgsl`.
2. Implementasikan trait `TextureGenerator` (parameter `seed`, `scale`, `intensity`, `contrast`).
3. Daftarkan di `generators` pada `src/ui/mod.rs`.
