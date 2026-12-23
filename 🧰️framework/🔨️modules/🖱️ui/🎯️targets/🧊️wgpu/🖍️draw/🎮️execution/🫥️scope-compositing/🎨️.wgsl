struct Params {
    map: vec4<f32>,
    source: vec4<f32>,
    backdrop: vec4<f32>,
    shadow_color: vec4<f32>,
    shadow: vec4<f32>,
    filtering: vec4<f32>,
    mode: vec4<u32>,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var source_tex: texture_2d<f32>;
@group(0) @binding(2) var backdrop_tex: texture_2d<f32>;
@group(0) @binding(3) var shadow_tex: texture_2d<f32>;
@group(0) @binding(4) var linear_sampler: sampler;

@vertex
fn vs_main(@builtin(vertex_index) vertex: u32) -> @builtin(position) vec4<f32> {
    let x = f32((vertex << 1u) & 2u) * 2.0 - 1.0;
    let y = f32(vertex & 2u) * 2.0 - 1.0;
    return vec4<f32>(x, y, 0.0, 1.0);
}

fn decode(value: vec3<f32>) -> vec3<f32> {
    let low = value / 12.92;
    let high = pow((value + vec3<f32>(0.055)) / 1.055, vec3<f32>(2.4));
    return select(high, low, value <= vec3<f32>(0.04045));
}

fn encode(value: vec3<f32>) -> vec3<f32> {
    let low = value * 12.92;
    let high = 1.055 * pow(value, vec3<f32>(1.0 / 2.4)) - vec3<f32>(0.055);
    return select(high, low, value <= vec3<f32>(0.0031308));
}

fn srgb_premultiplied(stored: vec4<f32>) -> vec4<f32> {
    if (stored.a <= 0.0) { return vec4<f32>(0.0); }
    let straight = clamp(decode(stored.rgb) / stored.a, vec3<f32>(0.0), vec3<f32>(1.0));
    return vec4<f32>(encode(straight) * stored.a, stored.a);
}

fn texel_at(spot: vec2<i32>) -> vec4<f32> {
    if (spot.x < 0 || spot.y < 0 || spot.x >= i32(params.source.z) || spot.y >= i32(params.source.w)) { return vec4<f32>(0.0); }
    let value = textureLoad(source_tex, spot, 0);
    if (params.mode.y == 1u) { return srgb_premultiplied(value); }
    return value;
}

fn source_at(texel: vec2<f32>) -> vec4<f32> {
    if (texel.x < 0.0 || texel.y < 0.0 || texel.x > params.source.z || texel.y > params.source.w) { return vec4<f32>(0.0); }
    let value = textureSampleLevel(source_tex, linear_sampler, texel / params.source.xy, 0.0);
    if (params.mode.y == 1u) { return srgb_premultiplied(value); }
    return value;
}

@fragment
fn fs_downsample(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let factor = i32(params.mode.x);
    let origin = vec2<i32>(position.xy) * factor;
    var sum = vec4<f32>(0.0);
    for (var y = 0; y < factor; y++) {
        for (var x = 0; x < factor; x++) {
            sum += texel_at(origin + vec2<i32>(x, y));
        }
    }
    return sum / f32(factor * factor);
}

@fragment
fn fs_blur(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let center = vec2<i32>(position.xy);
    let direction = vec2<i32>(params.filtering.xy);
    let sigma = max(params.filtering.z, 0.0001);
    let radius = i32(params.filtering.w);
    var sum = vec4<f32>(0.0);
    var total = 0.0;
    for (var offset = -radius; offset <= radius; offset++) {
        let weight = exp(-0.5 * f32(offset * offset) / (sigma * sigma));
        sum += texel_at(center + direction * offset) * weight;
        total += weight;
    }
    return sum / total;
}

fn luminance(color: vec3<f32>) -> f32 {
    return dot(color, vec3<f32>(0.3, 0.59, 0.11));
}

fn saturation(color: vec3<f32>) -> f32 {
    return max(color.r, max(color.g, color.b)) - min(color.r, min(color.g, color.b));
}

fn set_luminance(color: vec3<f32>, value: f32) -> vec3<f32> {
    var out = color + vec3<f32>(value - luminance(color));
    let low = min(out.r, min(out.g, out.b));
    let high = max(out.r, max(out.g, out.b));
    if (low < 0.0) { out = vec3<f32>(value) + (out - vec3<f32>(value)) * value / (value - low); }
    if (high > 1.0) { out = vec3<f32>(value) + (out - vec3<f32>(value)) * (1.0 - value) / (high - value); }
    return out;
}

fn set_saturation(color: vec3<f32>, value: f32) -> vec3<f32> {
    let low = min(color.r, min(color.g, color.b));
    let high = max(color.r, max(color.g, color.b));
    if (high <= low) { return vec3<f32>(0.0); }
    return (color - vec3<f32>(low)) * value / (high - low);
}

fn channel(back: f32, front: f32, mode: u32) -> f32 {
    switch mode {
        case 1u: { return back * front; }
        case 2u: { return back + front - back * front; }
        case 3u: {
            if (back <= 0.5) { return 2.0 * back * front; }
            return 1.0 - 2.0 * (1.0 - back) * (1.0 - front);
        }
        case 4u: { return min(back, front); }
        case 5u: { return max(back, front); }
        case 6u: {
            if (back == 0.0) { return 0.0; }
            if (front >= 1.0) { return 1.0; }
            return min(back / (1.0 - front), 1.0);
        }
        case 7u: {
            if (back >= 1.0) { return 1.0; }
            if (front == 0.0) { return 0.0; }
            return 1.0 - min((1.0 - back) / front, 1.0);
        }
        case 8u: {
            if (front <= 0.5) { return 2.0 * back * front; }
            return 1.0 - 2.0 * (1.0 - back) * (1.0 - front);
        }
        case 9u: {
            if (front <= 0.5) { return back - (1.0 - 2.0 * front) * back * (1.0 - back); }
            var curve = sqrt(back);
            if (back <= 0.25) { curve = ((16.0 * back - 12.0) * back + 4.0) * back; }
            return back + (2.0 * front - 1.0) * (curve - back);
        }
        case 10u: { return abs(back - front); }
        case 11u: { return back + front - 2.0 * back * front; }
        default: { return front; }
    }
}

fn blended(back: vec3<f32>, front: vec3<f32>, mode: u32) -> vec3<f32> {
    switch mode {
        case 12u: { return set_luminance(set_saturation(front, saturation(back)), luminance(back)); }
        case 13u: { return set_luminance(set_saturation(back, saturation(front)), luminance(back)); }
        case 14u: { return set_luminance(front, luminance(back)); }
        case 15u: { return set_luminance(back, luminance(front)); }
        default: { return vec3<f32>(channel(back.r, front.r, mode), channel(back.g, front.g, mode), channel(back.b, front.b, mode)); }
    }
}

fn composited(position: vec4<f32>) -> vec4<f32> {
    let texel = position.xy * params.map.xy + params.map.zw;
    var source = source_at(texel);
    if (params.shadow.z > 0.0) {
        let spot = (texel - params.shadow.xy) / params.source.zw;
        var coverage = 0.0;
        if (spot.x >= 0.0 && spot.y >= 0.0 && spot.x <= 1.0 && spot.y <= 1.0) {
            coverage = textureSampleLevel(shadow_tex, linear_sampler, spot * params.backdrop.zw, 0.0).a * params.shadow_color.a;
        }
        source += vec4<f32>(params.shadow_color.rgb * coverage, coverage) * (1.0 - source.a);
    }
    var back = textureLoad(backdrop_tex, vec2<i32>(position.xy - params.backdrop.xy), 0);
    if (params.mode.z == 1u) { back = srgb_premultiplied(back); }
    let opacity = params.filtering.x;
    var result: vec4<f32>;
    if (params.mode.x >= 16u) {
        var kept = source.a;
        if (params.mode.x == 17u) { kept = dot(source.rgb, vec3<f32>(0.2126, 0.7152, 0.0722)); }
        result = back * kept * opacity;
    } else {
        let alpha = source.a * opacity;
        var front = vec3<f32>(0.0);
        if (source.a > 0.0) { front = source.rgb / source.a; }
        var behind = vec3<f32>(0.0);
        if (back.a > 0.0) { behind = back.rgb / back.a; }
        let mixed = blended(behind, front, params.mode.x);
        result = vec4<f32>(alpha * ((1.0 - back.a) * front + back.a * mixed) + (1.0 - alpha) * back.rgb, alpha + back.a * (1.0 - alpha));
    }
    return result;
}

@fragment
fn fs_composite(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let result = composited(position);
    if (result.a <= 0.0) { return vec4<f32>(0.0); }
    let straight = clamp(result.rgb / result.a, vec3<f32>(0.0), vec3<f32>(1.0));
    return vec4<f32>(decode(straight) * result.a, result.a);
}

@fragment
fn fs_composite_srgb(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    return composited(position);
}
