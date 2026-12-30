//! 🖍️ Raster half of the icon drawing: what the vector exporter and the GPU each supply, and their bounded composite into straight-alpha sRGB pixels.

use serde_json::{json, Value};

/// 🎲️ Rotated-grid sample positions in pixels around the pixel centre.
pub(super) const SAMPLE_OFFSETS: [[f32; 2]; 4] = [[-0.375, -0.125], [0.125, -0.375], [0.375, 0.125], [-0.125, 0.375]];
const ACCUMULATE_PIXELS: usize = 16 * 1024;
const COMPOSITE_PIXELS: usize = 64 * 1024;
const CLOSE_ITEMS: usize = 16 * 1024;
/// 🔬️ The vector layer is rasterized this much finer: at 1:1 `tiny-skia` draws strokes up to one pixel wide as hairlines, which thins diagonals.
const VECTOR_SCALE: u32 = 2;
const FALLBACK_COLOR: [u8; 4] = [0x94, 0xa3, 0xb8, 255];

/// 🗺️ How one raster request splits into a vector request, a GPU surface layer and a background; the vector request is
/// drawn without its background. A section has no GPU layer: its surfaces are drawn as vectors, cut like the SVG.
pub(super) struct IconRasterPlan {
    pub(super) vector_request: String,
    pub(super) surfaces: bool,
    pub(super) surface_opacity: f32,
    pub(super) background: Option<[u8; 4]>,
    pub(super) ellipse: bool,
    pub(super) pixels_per_metre: u32,
}

pub(super) fn raster_plan(request_json: &str) -> Result<IconRasterPlan, String> {
    let mut request: Value = serde_json::from_str(request_json).map_err(|error| format!("icon export request was invalid: {error}"))?;
    let object = request.as_object_mut().ok_or("icon export request was not an object")?;
    let mut drawing = object.get("drawing").filter(|drawing| drawing.is_object()).cloned().unwrap_or_else(|| json!({}));
    let request_is_whole = object.get("section").is_none_or(Value::is_null);
    let fill = drawing["fill"].as_bool().unwrap_or(true);
    let opacity = drawing["fillOpacity"].as_f64().unwrap_or(1.0) as f32;
    let restyled = drawing["layerMappings"].as_array().is_some_and(|mappings| mappings.iter().any(|mapping| !mapping["fillColor"].is_null() || !mapping["opacity"].is_null() || mapping["visible"] == Value::Bool(false)));
    let surfaces = fill && opacity > 0.0 && request_is_whole && drawing["fillStyle"].as_str().unwrap_or("shaded") == "shaded" && drawing["fillColor"].is_null() && !restyled;
    let background = object.get("background").and_then(Value::as_str).map(str::trim).filter(|color| drawing["background"].as_bool().unwrap_or(true) && !color.is_empty() && !color.eq_ignore_ascii_case("transparent")).map(hex_color);
    let ellipse = object.get("shape").and_then(Value::as_str) == Some("ellipse");
    let pixels_per_metre = (object.get("resolution").and_then(Value::as_f64).unwrap_or(96.0) / 0.0254).round() as u32;
    if surfaces {
        drawing["fill"] = Value::Bool(false);
    }
    object.insert("drawing".into(), drawing);
    object.insert("format".into(), json!("svg"));
    object.remove("shape");
    Ok(IconRasterPlan { vector_request: request.to_string(), surfaces, surface_opacity: opacity.clamp(0.0, 1.0), background, ellipse, pixels_per_metre })
}

/// ✂️ The GPU surface pass draws no mesh edges: every raster line comes from the vector drawing.
pub(super) fn without_mesh_edges(environment_json: &str) -> String {
    let Ok(mut environment) = serde_json::from_str::<Value>(environment_json) else { return environment_json.to_owned() };
    if let Some(material) = environment.get_mut("material").and_then(Value::as_object_mut) {
        material.insert("stroke".into(), json!("none"));
    }
    environment.to_string()
}

fn hex_color(value: &str) -> [u8; 4] {
    let Some(hex) = value.strip_prefix('#').filter(|hex| hex.is_ascii()) else { return FALLBACK_COLOR };
    let expanded: String = if hex.len() == 3 { hex.chars().flat_map(|digit| [digit, digit]).collect() } else { hex.to_owned() };
    if expanded.len() < 6 {
        return FALLBACK_COLOR;
    }
    let channel = |offset: usize, fallback: u8| expanded.get(offset..offset + 2).and_then(|pair| u8::from_str_radix(pair, 16).ok()).unwrap_or(fallback);
    [channel(0, 148), channel(2, 148), channel(4, 148), if expanded.len() == 8 { channel(6, 255) } else { 255 }]
}

fn srgb_to_linear(channel: u8) -> f32 {
    let value = f32::from(channel) / 255.0;
    if value <= 0.04045 { value / 12.92 } else { ((value + 0.055) / 1.055).powf(2.4) }
}

fn linear_to_srgb(value: f32) -> f32 {
    if value <= 0.003_130_8 { value * 12.92 } else { 1.055 * value.powf(1.0 / 2.4) - 0.055 }
}

/// 🧅️ Owns the vector drawing and the accumulated surface samples until the composite is published.
pub struct IconRasterComposite {
    surfaces: bool,
    surface_opacity: f32,
    background: Option<[u8; 4]>,
    ellipse: bool,
    pixels_per_metre: u32,
    vector: Vec<u8>,
    tree: Option<usvg::Tree>,
    width: u32,
    height: u32,
    sum: Vec<[f32; 4]>,
    linear: [f32; 256],
    sample: usize,
    accumulated: usize,
    row: u32,
    output: Vec<u8>,
}

impl IconRasterComposite {
    pub(super) fn new(plan: &IconRasterPlan, vector: Vec<u8>, width: u32, height: u32) -> Self {
        Self { surfaces: plan.surfaces, surface_opacity: plan.surface_opacity, background: plan.background, ellipse: plan.ellipse, pixels_per_metre: plan.pixels_per_metre, vector, tree: None, width, height, sum: Vec::new(), linear: std::array::from_fn(|channel| srgb_to_linear(channel as u8)), sample: 0, accumulated: 0, row: 0, output: Vec::new() }
    }

    /// 📏️ The physical density the encoded sheet declares.
    pub(super) fn pixels_per_metre(&self) -> u32 {
        self.pixels_per_metre
    }

    fn samples(&self) -> usize {
        if self.surfaces { SAMPLE_OFFSETS.len() } else { 1 }
    }

    pub(super) fn sample_offset(&self) -> [f32; 2] {
        if self.surfaces { SAMPLE_OFFSETS[self.sample.min(SAMPLE_OFFSETS.len() - 1)] } else { [0.0; 2] }
    }

    pub(super) fn needs_sample(&self) -> bool {
        self.sample < self.samples()
    }

    /// ➕️ Adds one bounded run of a premultiplied framebuffer sample in linear light; true once the sample is complete.
    pub(super) fn accumulate(&mut self, premultiplied: &[u8]) -> Result<bool, String> {
        let pixels = self.width as usize * self.height as usize;
        if premultiplied.len() != pixels * 4 {
            return Err("icon raster surface sample had the wrong size".into());
        }
        if self.surfaces {
            if self.sum.len() < pixels {
                self.sum.try_reserve_exact(pixels - self.sum.len()).map_err(|_| "icon raster sample allocation was refused")?;
            }
            let end = (self.accumulated + ACCUMULATE_PIXELS).min(pixels);
            if self.sum.len() < end {
                self.sum.resize(end, [0.0; 4]);
            }
            for pixel in self.accumulated..end {
                let source = &premultiplied[pixel * 4..pixel * 4 + 4];
                let alpha = u32::from(source[3]);
                if alpha != 0 {
                    let weight = alpha as f32 / 255.0;
                    let target = &mut self.sum[pixel];
                    for axis in 0..3 {
                        target[axis] += self.linear[((u32::from(source[axis]) * 255 + alpha / 2) / alpha).min(255) as usize] * weight;
                    }
                    target[3] += weight;
                }
            }
            self.accumulated = end;
            if end < pixels {
                return Ok(false);
            }
        }
        self.accumulated = 0;
        self.sample += 1;
        Ok(true)
    }

    /// 🥞️ Composites one band: background, surfaces, then the vector drawing exactly as an SVG viewer paints it; true once every row is published.
    pub(super) fn composite(&mut self) -> Result<bool, String> {
        if self.tree.is_none() {
            self.tree = Some(usvg::Tree::from_data(&self.vector, &usvg::Options::default()).map_err(|error| error.to_string())?);
            let bytes = self.width as usize * self.height as usize * 4;
            self.output.try_reserve_exact(bytes).map_err(|_| "icon raster output allocation was refused")?;
            return Ok(false);
        }
        let rows = (COMPOSITE_PIXELS / self.width as usize).max(1).min((self.height - self.row) as usize) as u32;
        if rows == 0 {
            return Ok(true);
        }
        let tree = self.tree.as_ref().ok_or("icon raster drawing was missing")?;
        let mut drawing = tiny_skia::Pixmap::new(self.width * VECTOR_SCALE, rows * VECTOR_SCALE).ok_or("icon raster band allocation failed")?;
        let natural = tree.size();
        let scale = VECTOR_SCALE as f32;
        let transform = tiny_skia::Transform::from_row(self.width as f32 * scale / natural.width(), 0.0, 0.0, self.height as f32 * scale / natural.height(), 0.0, -(self.row as f32 * scale));
        resvg::render(tree, transform, &mut drawing.as_mut());
        let mask = if self.ellipse { Some(ellipse_band(self.width, self.height, self.row, rows)?) } else { None };
        let samples = self.samples() as f32;
        for local in 0..self.width as usize * rows as usize {
            let vector = box_filter(drawing.data(), self.width as usize, local);
            let pixel = self.row as usize * self.width as usize + local;
            let mut color = self.background.map_or([0.0; 4], |[red, green, blue, alpha]| {
                let alpha = f32::from(alpha) / 255.0;
                [f32::from(red) * alpha, f32::from(green) * alpha, f32::from(blue) * alpha, alpha]
            });
            if let Some(sum) = self.sum.get(pixel).filter(|sum| sum[3] > 0.0) {
                let alpha = sum[3] / samples * self.surface_opacity;
                for axis in 0..3 {
                    color[axis] = linear_to_srgb((sum[axis] / sum[3]).clamp(0.0, 1.0)) * 255.0 * alpha + color[axis] * (1.0 - alpha);
                }
                color[3] = alpha + color[3] * (1.0 - alpha);
            }
            let alpha = vector[3] / 255.0;
            for axis in 0..3 {
                color[axis] = vector[axis] + color[axis] * (1.0 - alpha);
            }
            color[3] = alpha + color[3] * (1.0 - alpha);
            if let Some(mask) = &mask {
                let coverage = f32::from(mask.data()[local * 4 + 3]) / 255.0;
                color = color.map(|channel| channel * coverage);
            }
            let alpha = (color[3] * 255.0).round().clamp(0.0, 255.0) as u8;
            let channel = |axis: usize| if alpha == 0 { 0 } else { (color[axis] / color[3]).round().clamp(0.0, 255.0) as u8 };
            self.output.extend_from_slice(&[channel(0), channel(1), channel(2), alpha]);
        }
        self.row += rows;
        Ok(self.row == self.height)
    }

    pub(super) fn progress(&self) -> (usize, usize) {
        (self.row as usize, self.height as usize)
    }

    pub(super) fn take_rgba(&mut self) -> Option<Vec<u8>> {
        (self.row == self.height && !self.output.is_empty()).then(|| std::mem::take(&mut self.output))
    }

    pub(super) fn close_step(&mut self) -> bool {
        self.tree = None;
        for bytes in [&mut self.vector, &mut self.output] {
            if !bytes.is_empty() {
                bytes.truncate(bytes.len().saturating_sub(CLOSE_ITEMS * 4));
                return false;
            }
        }
        if !self.sum.is_empty() {
            self.sum.truncate(self.sum.len().saturating_sub(CLOSE_ITEMS));
            return false;
        }
        true
    }
}

fn box_filter(samples: &[u8], width: usize, pixel: usize) -> [f32; 4] {
    let side = VECTOR_SCALE as usize;
    let (x, y) = (pixel % width, pixel / width);
    let mut sum = [0_u32; 4];
    for row in y * side..(y + 1) * side {
        for column in x * side..(x + 1) * side {
            let offset = (row * width * side + column) * 4;
            for axis in 0..4 {
                sum[axis] += u32::from(samples[offset + axis]);
            }
        }
    }
    sum.map(|channel| channel as f32 / (side * side) as f32)
}

fn ellipse_band(width: u32, height: u32, row: u32, rows: u32) -> Result<tiny_skia::Pixmap, String> {
    let bounds = tiny_skia::Rect::from_xywh(0.0, 0.0, width as f32, height as f32).ok_or("icon raster ellipse bounds were invalid")?;
    let oval = tiny_skia::PathBuilder::from_oval(bounds).ok_or("icon raster ellipse was invalid")?;
    let mut mask = tiny_skia::Pixmap::new(width, rows).ok_or("icon raster mask allocation failed")?;
    let mut paint = tiny_skia::Paint::default();
    paint.set_color_rgba8(255, 255, 255, 255);
    mask.fill_path(&oval, &paint, tiny_skia::FillRule::Winding, tiny_skia::Transform::from_translate(0.0, -(row as f32)), None);
    Ok(mask)
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "../../../../🧪️tests/📤️raster-export/🦀️.rs"]
mod tests;
