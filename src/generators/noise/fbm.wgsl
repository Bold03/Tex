struct P {
    size: u32,
    seed: u32,
    scale: f32,
    intensity: f32,
    contrast: f32,
    octaves: u32,
    pad0: u32,
    pad1: u32,
};

@group(0) @binding(0) var<uniform> p: P;
@group(0) @binding(1) var<storage, read_write> out: array<f32>;

fn hash(x: u32, y: u32, s: u32) -> u32 {
    var h = x * 374761393u + y * 668265263u + s * 2246822519u;
    h = (h ^ (h >> 13u)) * 1274126177u;
    return h ^ (h >> 16u);
}

fn grad(ix: u32, iy: u32, period: u32, s: u32, d: vec2<f32>) -> f32 {
    let a = f32(hash(ix % period, iy % period, s)) * (6.2831853 / 4294967296.0);
    return dot(vec2<f32>(cos(a), sin(a)), d);
}

// Perlin periodik: hasil tileable pada uv 0..1 untuk frekuensi bulat.
fn perlin(uv: vec2<f32>, freq: u32, s: u32) -> f32 {
    let q = uv * f32(freq);
    let i = vec2<u32>(floor(q));
    let f = fract(q);
    let w = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    let n00 = grad(i.x, i.y, freq, s, f);
    let n10 = grad(i.x + 1u, i.y, freq, s, f - vec2<f32>(1.0, 0.0));
    let n01 = grad(i.x, i.y + 1u, freq, s, f - vec2<f32>(0.0, 1.0));
    let n11 = grad(i.x + 1u, i.y + 1u, freq, s, f - vec2<f32>(1.0, 1.0));
    return mix(mix(n00, n10, w.x), mix(n01, n11, w.x), w.y);
}

@compute @workgroup_size(8, 8)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    if (id.x >= p.size || id.y >= p.size) { return; }
    let uv = vec2<f32>(id.xy) / f32(p.size);
    let base = max(1u, u32(round(p.scale)));

    var sum = 0.0;
    var amp = 1.0;
    var norm = 0.0;
    var freq = base;
    for (var o = 0u; o < p.octaves; o++) {
        sum += amp * perlin(uv, freq, p.seed + o * 101u);
        norm += amp;
        amp *= 0.5;
        freq *= 2u;
    }

    var v = 0.5 + (sum / norm) * 1.2;
    v = clamp((v - 0.5) * p.contrast + 0.5, 0.0, 1.0);
    v = mix(0.5, v, p.intensity);
    out[id.y * p.size + id.x] = v;
}
