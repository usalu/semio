//! 🎨️ The paint of a facet: material, lighting and fill style, in linear light and encoded as sRGB.

use ui_scene::math::{SceneAuthoredMaterial3d, SceneMaterialAlpha3d};

use crate::request::{IconRenderDrawingFields, IconRenderFillStyle, IconRenderMaterialFields, IconRenderRequestFields};

/// 🧴️ The part of a material a vector drawing can show.
#[derive(Clone, Copy)]
pub(super) struct Surface {
    pub color: [f32; 4],
    pub emissive: [f32; 3],
    pub alpha: SceneMaterialAlpha3d,
    pub cutoff: f32,
    pub double_sided: bool,
    pub vertex_color: bool,
}

impl Surface {
    pub(super) fn authored(material: &SceneAuthoredMaterial3d) -> Self {
        Self { color: material.base_color, emissive: material.emissive, alpha: material.alpha, cutoff: material.alpha_cutoff, double_sided: material.double_sided, vertex_color: material.preserve_vertex_color }
    }

    fn requested(material: &IconRenderMaterialFields) -> Self {
        let color = parse_color(material.color.as_deref().unwrap_or("#9aa0ab"));
        let intensity = material.emissive_intensity.unwrap_or(1.0) as f32;
        let emissive = material.emissive.as_deref().map(parse_color).map_or([0.0; 3], |[r, g, b, _]| [r * intensity, g * intensity, b * intensity]);
        Self { color, emissive, alpha: if color[3] < 1.0 { SceneMaterialAlpha3d::Blend } else { SceneMaterialAlpha3d::Opaque }, cutoff: 0.5, double_sided: false, vertex_color: false }
    }

    /// 🫧️ Coverage under the material's alpha mode: opaque ignores alpha, a mask cuts at its threshold.
    pub(super) fn opacity(&self, tint: [f32; 4]) -> f32 {
        let alpha = self.color[3] * if self.vertex_color { tint[3] } else { 1.0 };
        match self.alpha {
            SceneMaterialAlpha3d::Opaque => 1.0,
            SceneMaterialAlpha3d::Mask => if alpha >= self.cutoff { 1.0 } else { 0.0 },
            SceneMaterialAlpha3d::Blend => alpha.clamp(0.0, 1.0),
        }
    }
}

/// 💡️ Lights and fill settings of one request.
pub(super) struct Shading {
    direction: [f64; 3],
    ambient: [f32; 3],
    sun: [f32; 3],
    style: IconRenderFillStyle,
    steps: f64,
    fill_color: Option<[f32; 3]>,
    pub material: Option<Surface>,
}

impl Shading {
    pub(super) fn new(request: &IconRenderRequestFields, drawing: &IconRenderDrawingFields) -> Self {
        let lights = request.lights.clone();
        let (ambient_intensity, sun_intensity) = lights.as_ref().map_or((1.0, 0.0), |lights| (lights.ambient_intensity as f32, lights.sun_intensity as f32));
        let lights = lights.unwrap_or_default();
        let (azimuth, elevation) = (lights.sun_azimuth.to_radians(), lights.sun_elevation.to_radians());
        let scaled = |color: Option<&str>, intensity: f32| {
            let [r, g, b, _] = parse_color(color.unwrap_or("#ffffff"));
            [r * intensity, g * intensity, b * intensity]
        };
        Self {
            direction: [elevation.cos() * azimuth.cos(), elevation.cos() * azimuth.sin(), elevation.sin()],
            ambient: scaled(lights.ambient_color.as_deref(), ambient_intensity),
            sun: scaled(lights.sun_color.as_deref(), sun_intensity),
            style: drawing.fill_style,
            steps: f64::from(drawing.fill_tones.max(2) - 1),
            fill_color: drawing.fill_color.as_deref().map(parse_linear),
            material: request.material.as_ref().map(Surface::requested),
        }
    }

    /// 🎨️ The unlit linear colour of a surface under a layer's or the drawing's fill colour.
    pub(super) fn albedo(&self, surface: &Surface, replacement: Option<[f32; 3]>) -> [f32; 3] {
        replacement.or(self.fill_color).unwrap_or([surface.color[0], surface.color[1], surface.color[2]])
    }

    /// 🖌️ The encoded colour of one facet; `replacement` is a layer's fill colour, `normal` faces the viewer.
    pub(super) fn color(&self, surface: &Surface, replacement: Option<[f32; 3]>, tint: [f32; 4], normal: [f64; 3]) -> [u8; 3] {
        if let Some(color) = replacement.or(self.fill_color) {
            return encode(color);
        }
        let albedo: [f32; 3] = std::array::from_fn(|axis| surface.color[axis] * if surface.vertex_color { tint[axis] } else { 1.0 });
        if self.style == IconRenderFillStyle::Flat {
            return encode(albedo);
        }
        let mut amount = (0..3).map(|axis| normal[axis] * self.direction[axis]).sum::<f64>().max(0.0);
        if self.style == IconRenderFillStyle::Tones {
            amount = (amount * self.steps + 0.5).floor() / self.steps;
        }
        let amount = amount as f32;
        encode(std::array::from_fn(|axis| (self.ambient[axis] + self.sun[axis] * amount) * albedo[axis] + surface.emissive[axis]))
    }
}

pub(super) fn parse_linear(value: &str) -> [f32; 3] {
    let [r, g, b, _] = parse_color(value);
    [r, g, b]
}

pub(super) fn parse_color(value: &str) -> [f32; 4] {
    let hex = value.trim().strip_prefix('#').filter(|hex| hex.is_ascii()).unwrap_or("94a3b8");
    let expanded = if matches!(hex.len(), 3 | 4) { hex.chars().flat_map(|digit| [digit, digit]).collect::<String>() } else { hex.to_string() };
    if expanded.len() < 6 {
        return parse_color("#94a3b8");
    }
    let channels = [0, 2, 4].map(|offset| u8::from_str_radix(&expanded[offset..offset + 2], 16).unwrap_or(148) as f32 / 255.0);
    let alpha = if expanded.len() == 8 { f32::from(u8::from_str_radix(&expanded[6..8], 16).unwrap_or(255)) / 255.0 } else { 1.0 };
    [srgb_to_linear(channels[0]), srgb_to_linear(channels[1]), srgb_to_linear(channels[2]), alpha]
}

fn srgb_to_linear(channel: f32) -> f32 {
    if channel <= 0.04045 { channel / 12.92 } else { ((channel + 0.055) / 1.055).powf(2.4) }
}

pub(super) fn encode(linear: [f32; 3]) -> [u8; 3] {
    linear.map(|channel| {
        let channel = channel.clamp(0.0, 1.0);
        let encoded = if channel <= 0.003_130_8 { channel * 12.92 } else { 1.055 * channel.powf(1.0 / 2.4) - 0.055 };
        (encoded * 255.0).round() as u8
    })
}

pub(super) fn css_rgb([red, green, blue]: [u8; 3]) -> String {
    format!("rgb({red},{green},{blue})")
}
