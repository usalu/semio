//! 🖌️ PDF page editor graphics state tracked while the content stream is interpreted.

use super::*;
use semio_s_artifact_stdio_pdf_snapshot_2::standards::v1_7::subsets::base::schema::snapshot::PdfExtGState;

//#region 🖌️Graphics
#[derive(Clone, Debug, PartialEq)]
pub struct PathClip {
    pub path: std::sync::Arc<[VectorSegment]>,
    pub even_odd: bool,
}

/// 🫧️ Constant alpha and blend mode of the painting state. The `group_*` values belong to the transparency groups around it, which composite their content as one object.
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
    pub transparency: Transparency,
    pub ctm: PdfMatrix,
    pub clip_quads: std::sync::Arc<Vec<ClipQuad>>,
    pub clip_paths: std::sync::Arc<Vec<PathClip>>,
    pub fill: [f64; 3],
    pub stroke: [f64; 3],
    pub line_width: f64,
    pub vector_stroke: VectorStroke,
    pub font: String,
    pub font_size: f64,
    pub leading: f64,
    pub text_rise: f64,
    pub text_render_mode: u32,
    pub char_spacing: f64,
    pub word_spacing: f64,
    pub horizontal_scale: f64,
    pub text_matrix: PdfMatrix,
    pub line_matrix: PdfMatrix,
}

impl Default for Graphics {
    fn default() -> Self {
        Self {
            transparency: Transparency::default(),
            ctm: PDF_IDENTITY_MATRIX,
            clip_quads: Default::default(),
            clip_paths: Default::default(),
            fill: [0.0, 0.0, 0.0],
            stroke: [0.0, 0.0, 0.0],
            line_width: 1.0,
            vector_stroke: VectorStroke::default(),
            font: String::new(),
            font_size: 12.0,
            leading: 0.0,
            text_rise: 0.0,
            text_render_mode: 0,
            char_spacing: 0.0,
            word_spacing: 0.0,
            horizontal_scale: 100.0,
            text_matrix: PDF_IDENTITY_MATRIX,
            line_matrix: PDF_IDENTITY_MATRIX,
        }
    }
}
//#endregion 🖌️Graphics
