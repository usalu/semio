//! 🖌️ The session settings of the gradient, retouch, shape and text tools: gradient shape, dithering and custom colour
//! stops, the tonal range of dodge and burn, the shape the shape tool draws with its polygon side count, the text being typed on the canvas and whether the magic wand takes only the connected region.

use super::{RasterConfig, RasterConfigMutation, SetBrushHardnessEdit, SetBrushOpacityEdit, SetBrushSizeEdit};

#[path = "🖊️presets/🦀️.rs"]
mod presets;
pub use presets::*;

/// 🌈️ The most colour stops a gradient holds.
pub const RASTER_GRADIENT_STOPS_MAXIMUM: usize = 16;

/// 📏️ Widest stroke outline the options hold.
pub const RASTER_STROKE_OPTION_WIDTH_MAXIMUM: u32 = 256;

/// 📏️ The longest identity an on-canvas text edit carries.
const TEXT_EDIT_MAXIMUM_BYTES: usize = 4096;

/// 🖌️ Tool settings. `text_edit` is empty (no editor open), `new:<x>,<y>` or `layer:<id>`. `gradient_stops` is empty (foreground to background) or 2 to 16 space-separated
/// `at:#rrggbbaa` entries with `at` in 0..=65536 ascending.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, semio_framework_schema::ArtifactSchema)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[artifact_schema(id = "s.raster.raster.painttools")]
#[derive(semio_framework_value::NativeReceive,semio_framework_dsl_record_derive::DslOwnedReceiving)]
pub struct RasterPaintTools {
    #[state(config)]
    pub gradient_shape: String,
    #[state(config)]
    pub gradient_dither: bool,
    #[state(config)]
    pub gradient_stops: String,
    #[state(config)]
    pub tonal_range: String,
    #[state(config)]
    pub shape_kind: String,
    #[state(config)]
    pub shape_sides: u32,
    #[state(config)]
    pub text_edit: String,
    #[state(config)]
    pub magic_contiguous: bool,
    #[state(config)]
    pub sample_all_layers: bool,
    #[state(config)]
    pub eyedropper_sample_all: bool,
    #[state(config)]
    pub eyedropper_sample_size: u32,
    #[state(config)]
    pub pressure_size: bool,
    #[state(config)]
    pub pressure_opacity: bool,
    #[state(config)]
    pub brush_presets: String,
    #[state(config)]
    pub stroke_width: u32,
    #[state(config)]
    pub stroke_position: String,
    #[state(config)]
    pub stroke_opacity: u32,
}

impl Default for RasterPaintTools {
    fn default() -> Self { Self { gradient_shape: "linear".into(), gradient_dither: false, gradient_stops: String::new(), tonal_range: "midtones".into(), shape_kind: "rectangle".into(), shape_sides: 3, text_edit: String::new(), magic_contiguous: true, sample_all_layers: false, eyedropper_sample_all: false, eyedropper_sample_size: 1, pressure_size: true, pressure_opacity: false, brush_presets: String::new(), stroke_width: 4, stroke_position: "center".into(), stroke_opacity: 100 } }
}

semio_s_artifact_raster_raster_model::raster_native_default!(RasterPaintTools);

impl RasterPaintTools {
    pub fn valid(&self) -> bool {
        matches!(self.gradient_shape.as_str(), "linear" | "radial")
            && matches!(self.tonal_range.as_str(), "shadows" | "midtones" | "highlights" | "all")
            && matches!(self.shape_kind.as_str(), "rectangle" | "roundedRectangle" | "ellipse" | "line" | "polygon")
            && (3..=64).contains(&self.shape_sides)
            && matches!(self.eyedropper_sample_size, 1 | 3 | 5)
            && (1..=RASTER_STROKE_OPTION_WIDTH_MAXIMUM).contains(&self.stroke_width)
            && matches!(self.stroke_position.as_str(), "inside" | "center" | "outside")
            && (1..=100).contains(&self.stroke_opacity)
            && (self.text_edit.is_empty() || (self.text_edit.len() <= TEXT_EDIT_MAXIMUM_BYTES && (self.text_edit.starts_with("new:") || self.text_edit.starts_with("layer:"))))
            && parse_brush_presets(&self.brush_presets).is_some()
            && (self.gradient_stops.is_empty() || parse_gradient_stops(&self.gradient_stops).is_some())
    }
}

/// 🖌️ The brush as it is set now, as a preset called `name`.
pub fn current_brush(config: &RasterConfig, name: &str) -> BrushPreset {
    BrushPreset::new(name, config.brush_size, config.brush_hardness, config.brush_opacity, config.paint_tools.pressure_size, config.paint_tools.pressure_opacity)
}

/// 🖊️ The edits choosing `preset` makes: the brush's size, hardness, opacity and what its pressure scales.
pub fn brush_preset_edits(preset: &BrushPreset, config: &RasterConfig) -> Vec<RasterConfigMutation> {
    let tools = RasterPaintTools { pressure_size: preset.pressure_size, pressure_opacity: preset.pressure_opacity, ..config.paint_tools.clone() };
    let mut edits = vec![RasterConfigMutation::SetBrushSize(SetBrushSizeEdit { value: preset.size }), RasterConfigMutation::SetBrushHardness(SetBrushHardnessEdit { value: preset.hardness }), RasterConfigMutation::SetBrushOpacity(SetBrushOpacityEdit { value: preset.opacity })];
    if tools != config.paint_tools {
        edits.push(RasterConfigMutation::SetPaintTools(tools));
    }
    edits
}

/// 🔎️ The stops of the text form, `None` unless it holds 2 to 16 well-formed ascending entries.
pub fn parse_gradient_stops(text: &str) -> Option<Vec<(u32, [u8; 4])>> {
    let stops = text.split(' ').take(RASTER_GRADIENT_STOPS_MAXIMUM + 1).map(|entry| {
        let (at, color) = entry.split_once(":#")?;
        let at = at.parse::<u32>().ok().filter(|at| *at <= 65536)?;
        (color.len() == 8 && color.bytes().all(|byte| byte.is_ascii_hexdigit())).then(|| u32::from_str_radix(color, 16).ok()).flatten().map(|rgba| (at, rgba.to_be_bytes()))
    }).collect::<Option<Vec<_>>>()?;
    ((2..=RASTER_GRADIENT_STOPS_MAXIMUM).contains(&stops.len()) && stops.windows(2).all(|pair| pair[0].0 <= pair[1].0)).then_some(stops)
}

/// ✍️ The text form of `stops`.
pub fn gradient_stops_text(stops: &[(u32, [u8; 4])]) -> String {
    stops.iter().map(|(at, color)| format!("{at}:#{:08x}", u32::from_be_bytes(*color))).collect::<Vec<_>>().join(" ")
}

/// 🌈️ The stops the next gradient paints: the custom colours, else foreground to background. A mask takes grey levels:
/// custom colours as their luminance, else the mask value to its inverse.
pub fn resolved_gradient_stops(config: &RasterConfig) -> Vec<(u32, [u8; 4])> {
    let mask = config.paint_target == "mask";
    if let Some(stops) = parse_gradient_stops(&config.paint_tools.gradient_stops) {
        return stops.into_iter().map(|(at, color)| (at, if mask { let grey = luminance(color); [grey, grey, grey, color[3]] } else { color })).collect();
    }
    if mask {
        let grey = config.mask_value.min(255) as u8;
        return vec![(0, [grey, grey, grey, 255]), (65536, [255 - grey, 255 - grey, 255 - grey, 255])];
    }
    let rgba = |value: &str| u32::from_str_radix(value.trim_start_matches('#'), 16).map_or([0, 0, 0, 255], |rgb| (rgb << 8 | 0xff).to_be_bytes());
    vec![(0, rgba(&config.brush_color)), (65536, rgba(&config.secondary_color))]
}

/// 🌗️ Rec. 709 luminance, the mask coverage of an opaque colour.
fn luminance(color: [u8; 4]) -> u8 {
    (0.2126 * f64::from(color[0]) + 0.7152 * f64::from(color[1]) + 0.0722 * f64::from(color[2])).round() as u8
}
