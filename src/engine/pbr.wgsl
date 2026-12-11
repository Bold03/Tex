struct P {
    size: u32,
    normal_strength: f32,
    roughness: f32,
    metallic: f32,
    color_a: vec4<f32>,
    color_b: vec4<f32>,
};

@group(0) @binding(0) var<uniform> p: P;
@group(0) @binding(1) var<storage, read> height: array<f32>;
@group(0) @binding(2) var<storage, read_write> out: array<u32>;

fn h(x: i32, y: i32) -> f32 {
    let s = i32(p.size);
    let xi = ((x % s) + s) % s;
    let yi = ((y % s) + s) % s;
    return height[u32(yi) * p.size + u32(xi)];
}

@compute @workgroup_size(8, 8)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    if (id.x >= p.size || id.y >= p.size) { return; }
    let x = i32(id.x);
    let y = i32(id.y);
    let n = p.size * p.size;
    let i = id.y * p.size + id.x;
    let c = h(x, y);

    let dx = (h(x + 1, y - 1) + 2.0 * h(x + 1, y) + h(x + 1, y + 1))
           - (h(x - 1, y - 1) + 2.0 * h(x - 1, y) + h(x - 1, y + 1));
    let dy = (h(x - 1, y + 1) + 2.0 * h(x, y + 1) + h(x + 1, y + 1))
           - (h(x - 1, y - 1) + 2.0 * h(x, y - 1) + h(x + 1, y - 1));
    let nrm = normalize(vec3<f32>(-dx * p.normal_strength, -dy * p.normal_strength, 1.0));

    var avg = 0.0;
    let r = max(2, i32(p.size) / 128);
    for (var k = 0; k < 8; k++) {
        let a = f32(k) * 0.785398;
        avg += h(x + i32(round(cos(a) * f32(r))), y + i32(round(sin(a) * f32(r))));
    }
    avg = avg / 8.0;
    let ao = clamp(1.0 - (avg - c) * 3.0, 0.0, 1.0);

    let albedo = mix(p.color_a.rgb, p.color_b.rgb, c);
    let rough = clamp(p.roughness + (0.5 - c) * 0.4, 0.0, 1.0);

    out[i] = pack4x8unorm(vec4<f32>(albedo, 1.0));
    out[n + i] = pack4x8unorm(vec4<f32>(nrm * 0.5 + 0.5, 1.0));
    out[2u * n + i] = pack4x8unorm(vec4<f32>(vec3<f32>(rough), 1.0));
    out[3u * n + i] = pack4x8unorm(vec4<f32>(vec3<f32>(p.metallic), 1.0));
    out[4u * n + i] = pack4x8unorm(vec4<f32>(vec3<f32>(ao), 1.0));
}
