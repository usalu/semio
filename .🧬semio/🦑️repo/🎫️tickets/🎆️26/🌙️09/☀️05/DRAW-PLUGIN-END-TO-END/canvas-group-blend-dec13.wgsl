// 🎨 Close an isolated Canvas group over a copied parent attachment.
struct GroupParameters {
    opacity: f32,
    mode: u32,
    backdrop_origin: vec2<u32>,
}

override ATTACHMENT_LINEAR_SRGB: bool = true;

@group(0) @binding(0) var source_texture: texture_2d<f32>;
@group(0) @binding(1) var backdrop_texture: texture_2d<f32>;
@group(0) @binding(2) var<uniform> group: GroupParameters;

@vertex
fn vs_main(@builtin(vertex_index) vertex: u32) -> @builtin(position) vec4<f32> {
    let positions = array(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0));
    return vec4(positions[vertex], 0.0, 1.0);
}

fn linear_to_srgb(color: vec3<f32>) -> vec3<f32> {
    let encoded = select(1.055 * pow(color, vec3(1.0 / 2.4)) - 0.055, 12.92 * color, color <= vec3(0.0031308));
    return select(encoded, vec3(1.0), color == vec3(1.0));
}

fn srgb_to_linear(color: vec3<f32>) -> vec3<f32> {
    return select(pow((color + 0.055) / 1.055, vec3(2.4)), color / 12.92, color <= vec3(0.04045));
}

fn blend_color(pixel: vec4<f32>) -> vec3<f32> {
    let straight = clamp(pixel.rgb / pixel.a, vec3(0.0), vec3(1.0));
    if ATTACHMENT_LINEAR_SRGB {
        return linear_to_srgb(straight);
    }
    return straight;
}

fn attachment_color(color: vec3<f32>, alpha: f32) -> vec4<f32> {
    let straight = clamp(color, vec3(0.0), vec3(1.0));
    if ATTACHMENT_LINEAR_SRGB {
        return vec4(srgb_to_linear(straight) * alpha, alpha);
    }
    return vec4(straight * alpha, alpha);
}

fn hard_light(backdrop: vec3<f32>, source: vec3<f32>) -> vec3<f32> {
    return select(1.0 - 2.0 * (1.0 - backdrop) * (1.0 - source), 2.0 * backdrop * source, source <= vec3(0.5));
}

fn dodge(backdrop: f32, source: f32) -> f32 {
    if backdrop == 0.0 { return 0.0; }
    if source == 1.0 { return 1.0; }
    return min(1.0, backdrop / (1.0 - source));
}

fn burn(backdrop: f32, source: f32) -> f32 {
    if backdrop == 1.0 { return 1.0; }
    if source == 0.0 { return 0.0; }
    return 1.0 - min(1.0, (1.0 - backdrop) / source);
}

fn soft_light(backdrop: vec3<f32>, source: vec3<f32>) -> vec3<f32> {
    let curve = select(sqrt(backdrop), ((16.0 * backdrop - 12.0) * backdrop + 4.0) * backdrop, backdrop <= vec3(0.25));
    return select(
        backdrop + (2.0 * source - 1.0) * (curve - backdrop),
        backdrop - (1.0 - 2.0 * source) * backdrop * (1.0 - backdrop),
        source <= vec3(0.5),
    );
}

fn lower(color: vec3<f32>) -> f32 {
    return min(color.r, min(color.g, color.b));
}

fn upper(color: vec3<f32>) -> f32 {
    return max(color.r, max(color.g, color.b));
}

fn luminosity(color: vec3<f32>) -> f32 {
    return dot(color, vec3(0.30, 0.59, 0.11));
}

fn saturation(color: vec3<f32>) -> f32 {
    return upper(color) - lower(color);
}

fn with_saturation(color: vec3<f32>, value: f32) -> vec3<f32> {
    let spread = saturation(color);
    if spread == 0.0 { return vec3(0.0); }
    return (color - lower(color)) * (value / spread);
}

fn with_luminosity(color: vec3<f32>, value: f32) -> vec3<f32> {
    var shifted = color + (value - luminosity(color));
    let minimum = lower(shifted);
    let maximum = upper(shifted);
    if minimum < 0.0 {
        shifted = value + (shifted - value) * (value / (value - minimum));
    }
    if maximum > 1.0 {
        shifted = value + (shifted - value) * ((1.0 - value) / (maximum - value));
    }
    return shifted;
}

fn apply_blend(backdrop: vec3<f32>, source: vec3<f32>, mode: u32) -> vec3<f32> {
    switch mode {
        case 1u: { return backdrop * source; }
        case 2u: { return 1.0 - (1.0 - backdrop) * (1.0 - source); }
        case 3u: { return hard_light(source, backdrop); }
        case 4u: { return min(backdrop, source); }
        case 5u: { return max(backdrop, source); }
        case 6u: { return vec3(dodge(backdrop.r, source.r), dodge(backdrop.g, source.g), dodge(backdrop.b, source.b)); }
        case 7u: { return vec3(burn(backdrop.r, source.r), burn(backdrop.g, source.g), burn(backdrop.b, source.b)); }
        case 8u: { return hard_light(backdrop, source); }
        case 9u: { return soft_light(backdrop, source); }
        case 10u: { return abs(backdrop - source); }
        case 11u: { return backdrop + source - 2.0 * backdrop * source; }
        case 12u: { return with_luminosity(with_saturation(source, saturation(backdrop)), luminosity(backdrop)); }
        case 13u: { return with_luminosity(with_saturation(backdrop, saturation(source)), luminosity(backdrop)); }
        case 14u: { return with_luminosity(source, luminosity(backdrop)); }
        case 15u: { return with_luminosity(backdrop, luminosity(source)); }
        default: { return source; }
    }
}

@fragment
fn fs_main(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let pixel = vec2<u32>(position.xy);
    let source = textureLoad(source_texture, vec2<i32>(pixel), 0);
    let backdrop = textureLoad(backdrop_texture, vec2<i32>(pixel - group.backdrop_origin), 0);
    let source_alpha = source.a * group.opacity;
    if source_alpha <= 0.0 { return backdrop; }
    if backdrop.a <= 0.0 { return source * group.opacity; }

    let source_color = blend_color(source);
    let backdrop_color = blend_color(backdrop);
    let blended = apply_blend(backdrop_color, source_color, group.mode);
    let alpha = source_alpha + backdrop.a * (1.0 - source_alpha);
    let color = (1.0 - source_alpha) * backdrop.a * backdrop_color
        + (1.0 - backdrop.a) * source_alpha * source_color
        + source_alpha * backdrop.a * blended;
    return attachment_color(color / alpha, alpha);
}
