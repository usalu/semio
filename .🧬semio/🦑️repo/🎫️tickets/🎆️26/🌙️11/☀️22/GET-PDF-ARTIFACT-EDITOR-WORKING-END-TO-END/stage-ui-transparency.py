"""Transparency and blend modes (defect 8)."""
exec(open(__import__("pathlib").Path(__file__).with_name("stage-ui-edit.py")).read())
P = "✏️editor/🖼️page/"

G = P + "🖌️graphics/🦀️.rs"
edit(G, "use super::*;\n", "use super::*;\nuse semio_s_artifact_stdio_pdf_snapshot_2::standards::v1_7::subsets::base::schema::snapshot::PdfExtGState;\n")
edit(G, "#[derive(Clone, Debug, PartialEq)]\npub struct Graphics {", '''/// 🫧️ Constant alpha and blend mode of the painting state. The `group_*` values belong to the transparency groups around it, which composite their content as one object.
/// [PDF 32000-1 11](https://opensource.adobe.com/dc-acrobat-sdk-docs/pdfstandards/PDF32000_2008.pdf)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transparency {
    pub fill_alpha: f64,
    pub stroke_alpha: f64,
    pub blend: &'static str,
    pub group_alpha: f64,
    pub group_blend: &'static str,
}

impl Default for Transparency {
    fn default() -> Self {
        Self { fill_alpha: 1.0, stroke_alpha: 1.0, blend: "normal", group_alpha: 1.0, group_blend: "normal" }
    }
}

impl Transparency {
    pub fn fill(&self) -> f64 { self.fill_alpha * self.group_alpha }

    pub fn stroke(&self) -> f64 { self.stroke_alpha * self.group_alpha }

    pub fn mode(&self) -> &'static str { if self.blend == "normal" { self.group_blend } else { self.blend } }

    /// 🗂️ The state the content of a transparency group painted under this one starts with.
    pub fn grouped(&self) -> Self {
        Self { group_alpha: self.fill(), group_blend: self.mode(), ..Self::default() }
    }

    /// 🎚️ Takes over the alpha and blend entries of an extended graphics state.
    pub fn apply(&mut self, settings: &PdfExtGState) {
        if let Some(alpha) = settings.fill_alpha.filter(|alpha| alpha.is_finite()) { self.fill_alpha = alpha.clamp(0.0, 1.0); }
        if let Some(alpha) = settings.stroke_alpha.filter(|alpha| alpha.is_finite()) { self.stroke_alpha = alpha.clamp(0.0, 1.0); }
        if let Some(blend) = settings.blend_mode.as_ref().and_then(|names| names.iter().find_map(|name| blend_mode(name))) { self.blend = blend; }
    }
}

/// 🎭️ The canvas name of a PDF blend mode; `None` for a name this reader does not know, so the next one of the list applies.
pub fn blend_mode(name: &str) -> Option<&'static str> {
    Some(match name {
        "Normal" | "Compatible" => "normal",
        "Multiply" => "multiply",
        "Screen" => "screen",
        "Overlay" => "overlay",
        "Darken" => "darken",
        "Lighten" => "lighten",
        "ColorDodge" => "colorDodge",
        "ColorBurn" => "colorBurn",
        "HardLight" => "hardLight",
        "SoftLight" => "softLight",
        "Difference" => "difference",
        "Exclusion" => "exclusion",
        "Hue" => "hue",
        "Saturation" => "saturation",
        "Color" => "color",
        "Luminosity" => "luminosity",
        _ => return None,
    })
}

#[derive(Clone, Debug, PartialEq)]
pub struct Graphics {
    pub transparency: Transparency,''')
edit(G, "        Self {\n            ctm: PDF_IDENTITY_MATRIX,", "        Self {\n            transparency: Transparency::default(),\n            ctm: PDF_IDENTITY_MATRIX,")

M = P + "🧱️model/🦀️.rs"
edit(M, "    pub form_graphics: Option<Graphics>,", "    pub form_graphics: Option<Graphics>,\n    pub transparency: Transparency,")

J = P + "🧭️geometry/🦀️.rs"
edit(J, "                    let state = stack.last_mut().expect(\"graphics\");\n                    if let Some(width) = settings.line_width", "                    let state = stack.last_mut().expect(\"graphics\");\n                    state.transparency.apply(settings);\n                    if let Some(width) = settings.line_width")
edit(J, "    state.ctm = multiply(ctm, form.matrix);\n", "    state.ctm = multiply(ctm, form.matrix);\n    if form.group.is_some() { state.transparency = state.transparency.grouped(); }\n")
edit(J, "        form_graphics: None,\n", "        form_graphics: None,\n        transparency: state.transparency,\n")

S = P + "🗺️scene/🦀️.rs"
edit(S, "                attach_clips(page, item, &mut layers[first..]);\n                return true;\n            }\n            let paint = mode & 3;", "                attach_clips(page, item, &mut layers[first..]);\n                return true;\n            }\n            let paint = mode & 3;")
edit(S, "            if truetype_text::paint_truetype_text(item, content, paint, color, stroke, layers, forms) {\n                attach_clips(page, item, &mut layers[first..]);", "            if truetype_text::paint_truetype_text(item, content, paint, color, stroke, layers, forms) {\n                apply_transparency(item.object.transparency, &mut layers[first..]);\n                attach_clips(page, item, &mut layers[first..]);")
edit(S, "                layers.extend(photo_backdrop(snapshot, item));", "                layers.extend(photo_backdrop(snapshot, item).filter(|_| item.object.transparency == Transparency::default()));")
edit(S, "    }\n    attach_clips(page, item, &mut layers[first..]);\n    displayed\n}\n", '''    }
    apply_transparency(item.object.transparency, &mut layers[first..]);
    attach_clips(page, item, &mut layers[first..]);
    displayed
}

/// 🫧️ Carries the constant alpha into every colour of the layers of one object, into the layer opacity of its images, and names the blend mode.
fn apply_transparency(state: Transparency, layers: &mut [Value]) {
    if state == Transparency::default() { return; }
    for layer in layers {
        if let Some(color) = layer.get_mut("fill").and_then(|fill| fill.get_mut("color")) { fade(color, state.fill()); }
        if let Some(stops) = layer.get_mut("fill").and_then(|fill| fill.get_mut("stops")).and_then(Value::as_array_mut) {
            for stop in stops { if let Some(color) = stop.get_mut("color") { fade(color, state.fill()); } }
        }
        if let Some(color) = layer.get_mut("stroke").and_then(|stroke| stroke.get_mut("color")) { fade(color, state.stroke()); }
        if layer.get("image").is_some() && state.fill() < 1.0 { layer["opacity"] = json!(layer["opacity"].as_f64().unwrap_or(1.0) * state.fill()); }
        if state.mode() != "normal" { layer["blendMode"] = json!(state.mode()); }
    }
}

fn fade(color: &mut Value, alpha: f64) {
    let Some(channels) = color.as_array_mut().filter(|channels| channels.len() >= 3) else { return };
    let faded = channels.get(3).and_then(Value::as_f64).unwrap_or(1.0) * alpha;
    channels.truncate(3);
    channels.push(json!(faded));
}
''')

Y = P + "🗺️scene/🔡️type3-text/🦀️.rs"
edit(Y, "            ctm, fill: item.object.fill,", "            ctm, transparency: item.object.transparency, fill: item.object.fill,")

C = "🧰️framework/🔨️modules/🔲️pixels/🧩️compositing/🦀️.rs"
edit(C, "fn blend(back:[f64;3],front:[f64;3],mode:CompositeBlend)->[f64;3] {", "/// 🎨️ The blended colour of `front` over an opaque `back`, straight channels from 0 to 1.\npub fn blend(back:[f64;3],front:[f64;3],mode:CompositeBlend)->[f64;3] {")

R = P + "🖼️page-picture/🦀️.rs"
edit(R, "Gradients, dashes, caps, joins and multiply blending follow the layers.", "Gradients, dashes, caps, joins, constant alpha and blend modes follow the layers.")
edit(R, "use std::sync::OnceLock;\n", "use std::sync::OnceLock;\nuse semio_framework_pixels::compositing::{blend, CompositeBlend};\n")
edit(R, "    /// 🎨️ Lays `paint` over the covered pixels, multiplied with what is there when `multiply`.\n    fn blend(&mut self, mask: &Mask, clips: &[Mask], multiply: bool, paint: impl Fn(usize, usize) -> Option<[f64; 4]>) {\n        BlendSpan::new().advance(self, mask, clips, multiply, mask.len(), paint);", "    /// 🎨️ Lays `paint` over the covered pixels, blended with what is there by `mode`.\n    fn lay(&mut self, mask: &Mask, clips: &[Mask], mode: CompositeBlend, paint: impl Fn(usize, usize) -> Option<[f64; 4]>) {\n        BlendSpan::new().advance(self, mask, clips, mode, mask.len(), paint);")
edit(R, "        multiply: bool,\n        maximum_cells: usize,", "        mode: CompositeBlend,\n        maximum_cells: usize,")
edit(R, "            for (channel, value) in picture.pixels[y * picture.width + x].iter_mut().zip([r, g, b]) {\n                let over = if multiply { *channel * value } else { value };\n                *channel += (over - *channel) * alpha;\n            }", "            let pixel = &mut picture.pixels[y * picture.width + x];\n            let over = if mode == CompositeBlend::Normal { [r, g, b] } else { blend(*pixel, [r, g, b], mode) };\n            for (channel, over) in pixel.iter_mut().zip(over) { *channel += (over - *channel) * alpha; }")
edit(R, "    multiply: bool,\n", "    mode: CompositeBlend,\n")
edit(R, "maximum_cells, |x, y| {", "maximum_cells, |x, y| {") 
edit(R, "&self.clips, self.multiply, maximum_cells", "&self.clips, self.mode, maximum_cells")
edit(R, "        let multiply = layer[\"blendMode\"] == \"multiply\";\n", "        let mode = layer[\"blendMode\"].as_str().and_then(|name| name.parse().ok()).unwrap_or(CompositeBlend::Normal);\n")
edit(R, "picture.blend(&mask, &clips, multiply, paint);", "picture.lay(&mask, &clips, mode, paint);")
edit(R, "size: [image_width, image_height], opacity, multiply, span", "size: [image_width, image_height], opacity, mode, span")

X = P + "📤️export/🦀️.rs"
edit(X, "    if layer[\"blendMode\"] == \"multiply\" { opacity.push_str(\" style=\\\"mix-blend-mode:multiply\\\"\"); }", "    if let Some(mode) = layer[\"blendMode\"].as_str().filter(|mode| *mode != \"normal\").and_then(svg_blend_mode) { opacity.push_str(&format!(\" style=\\\"mix-blend-mode:{mode}\\\"\")); }")
edit(X, "/// 🖌️ One canvas layer as SVG, its gradient and clips declared in `definitions`.\n", '''/// 🎭️ The CSS name of a canvas blend mode.
fn svg_blend_mode(mode: &str) -> Option<&'static str> {
    Some(match mode {
        "multiply" => "multiply",
        "screen" => "screen",
        "overlay" => "overlay",
        "darken" => "darken",
        "lighten" => "lighten",
        "colorDodge" => "color-dodge",
        "colorBurn" => "color-burn",
        "hardLight" => "hard-light",
        "softLight" => "soft-light",
        "difference" => "difference",
        "exclusion" => "exclusion",
        "hue" => "hue",
        "saturation" => "saturation",
        "color" => "color",
        "luminosity" => "luminosity",
        _ => return None,
    })
}

/// 🖌️ One canvas layer as SVG, its gradient and clips declared in `definitions`.
''')

F = P + "🧪️tests/🔬️unit/🌈️paint-fidelity/🦀️.rs"
edit(F, "        for (colour, alpha) in samples {\n            for channel in 0..3 {\n                let source = if layer[\"blendMode\"] == \"multiply\" { rgb[channel] * colour[channel] } else { colour[channel] };\n                rgb[channel] = rgb[channel] * (1.0 - alpha) + source * alpha;\n            }\n        }", "        let mode: CompositeBlend = layer[\"blendMode\"].as_str().map_or(CompositeBlend::Normal, |name| name.parse().unwrap());\n        for (colour, alpha) in samples {\n            let source = blend(rgb, colour, mode);\n            for channel in 0..3 { rgb[channel] = rgb[channel] * (1.0 - alpha) + source[channel] * alpha; }\n        }")
edit(F, "use super::*;\n", "use super::*;\nuse semio_framework_pixels::compositing::{blend, CompositeBlend};\n")
edit(F, "        render_window(&snapshot, semio_ui_locale::Locale::En).expect(", '''        if case["kind"] == "transparency" { matches_exports(name, case, &snapshot, &scene); }
        render_window(&snapshot, semio_ui_locale::Locale::En).expect(''')
file = tree / (B + F)
file.write_text(file.read_text() + '''
/// 🖼️ The PNG raster and the SVG of one transparency case agree with the probes and name every blend mode of the scene.
fn matches_exports(name: &str, case: &Value, snapshot: &PdfSnapshot, scene: &[Value]) {
    let [width, height] = [0, 1].map(|axis| case["page"][axis].as_f64().unwrap());
    let mut raster = PageRaster::new(PageRaster::dimensions([0.0, 0.0, width, height], width).unwrap(), None, true).unwrap();
    for layer in scene { raster.draw_export(layer).unwrap(); }
    let image = raster.finish(1.0).unwrap();
    let tolerance = case["tolerance"].as_f64().unwrap();
    for probe in case["probes"].as_array().unwrap() {
        let [x, y] = [0, 1].map(|axis| probe["at"][axis].as_u64().unwrap() as usize);
        let offset = (y * image.width as usize + x) * 4;
        for channel in 0..3 {
            let actual = f64::from(image.pixels[offset + channel]);
            assert!((actual - probe["rgb"][channel].as_f64().unwrap()).abs() <= tolerance, "{name} PNG at [{x}, {y}] channel {channel}: {actual}");
        }
    }
    let svg = export_svg(snapshot, 0..1, semio_ui_locale::Locale::En).unwrap();
    let blended = scene.iter().filter(|layer| layer["blendMode"].is_string()).count();
    assert_eq!(svg.matches("mix-blend-mode:").count(), blended, "{name}: SVG blend modes");
}
''')
