//! 🛂️ Admission of one icon export request: its format, pixel extent and drawing values.

use crate::request::{IconRenderFormat, IconRenderLayerMappingFields, IconRenderRequestFields};

/// 🗂️ The file format an export writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconExportFormat {
    Png,
    Svg,
}

/// 🎫️ A request that passed admission, with its pixel extent and format.
pub struct ValidatedIconExportRequest {
    pub request: IconRenderRequestFields,
    pub dimensions: (u32, u32),
    pub format: IconExportFormat,
}

const MAX_EXPORT_SIDE: u32 = 16_384;

fn exact_dimension(value: f64) -> Option<u32> {
    (value.is_finite() && value >= 1.0 && value <= f64::from(MAX_EXPORT_SIDE) && value.fract() == 0.0).then_some(value as u32)
}

fn validate_layer_mappings(mappings: &[IconRenderLayerMappingFields]) -> Result<(), String> {
    if mappings.len() > 256 {
        return Err("icon drawing layer mappings exceeded 256 entries".into());
    }
    let mut sources = std::collections::HashSet::new();
    for mapping in mappings {
        if std::iter::once(&mapping.source).chain(&mapping.target).any(|name| !(1..=256).contains(&name.chars().count())) {
            return Err("icon drawing layer names must have between one and 256 characters".into());
        }
        if mapping.width.is_some_and(|width| !(0.0..=64.0).contains(&width)) {
            return Err("icon drawing layer widths must be between zero and 64 pixels".into());
        }
        if mapping.opacity.is_some_and(|opacity| !(0.0..=1.0).contains(&opacity)) {
            return Err("icon drawing layer opacity must be between zero and one".into());
        }
        if !sources.insert(mapping.source.as_str()) {
            return Err("icon drawing layer mapping sources must be unique".into());
        }
    }
    Ok(())
}

fn is_drawing_color(color: &str) -> bool {
    color.strip_prefix('#').is_some_and(|hex| matches!(hex.len(), 3 | 6) && hex.bytes().all(|byte| byte.is_ascii_hexdigit()))
}

/// 🛂️ Parses one export request and refuses every value outside the bounds of the drawing.
pub fn validate_request(request_json: &str) -> Result<ValidatedIconExportRequest, String> {
    let request = serde_json::from_str::<IconRenderRequestFields>(request_json).map_err(|error| format!("icon export request was invalid: {error}"))?;
    request.validate_sources().map_err(str::to_owned)?;
    if request.camera.position.iter().chain(request.camera.target.iter()).chain(request.camera.up.iter().flatten()).any(|value| !value.is_finite()) {
        return Err("icon export camera vectors must be finite".into());
    }
    if !request.camera.zoom.is_finite() || request.camera.zoom <= 0.0 {
        return Err("icon export camera zoom must be positive".into());
    }
    if request.camera.fov.is_some_and(|fov| !fov.is_finite() || fov <= 0.0 || fov >= 180.0) {
        return Err("icon export camera field of view must be between zero and 180 degrees".into());
    }
    if request.shape.as_deref().is_some_and(|shape| !matches!(shape, "rectangle" | "ellipse")) {
        return Err("icon export shape was invalid".into());
    }
    if request.resolution.is_some_and(|resolution| !(1.0..=2400.0).contains(&resolution)) {
        return Err("icon export resolution must be between one and 2400 dots per inch".into());
    }
    if request.scale.is_some_and(|scale| !(scale > 0.0 && scale <= 1_000_000.0)) {
        return Err("icon export drawing scale must be more than zero and at most 1000000".into());
    }
    if let Some(section) = &request.section {
        if !section.origin.iter().all(|value| value.is_finite()) || semio_renderer_projected_linework::section::normalize_normal(section.normal).is_none() {
            return Err("icon export section needs a finite origin and a non-zero normal".into());
        }
        if section.fill.as_ref().is_some_and(|color| !color.strip_prefix('#').is_some_and(|hex| matches!(hex.len(), 3 | 4 | 6 | 8) && hex.bytes().all(|byte| byte.is_ascii_hexdigit()))) {
            return Err("icon section fill must use three-, four-, six- or eight-digit hex notation".into());
        }
        if section.fill_opacity.is_some_and(|opacity| !(0.0..=1.0).contains(&opacity)) {
            return Err("icon section fill opacity must be between zero and one".into());
        }
    }
    if let Some(drawing) = &request.drawing {
        if drawing.section_width.is_some_and(|width| !(width > 0.0 && width <= 64.0)) {
            return Err("icon drawing stroke widths must be between zero and 64 pixels".into());
        }
        if [drawing.visible_width, drawing.hidden_width, drawing.outline_width].into_iter().any(|width| !(width > 0.0 && width <= 64.0)) {
            return Err("icon drawing stroke widths must be between zero and 64 pixels".into());
        }
        if !(0.0..=10.0).contains(&drawing.line_easing) {
            return Err("icon drawing line easing must be between zero and 10 pixels".into());
        }
        if !(0.0..=1.0).contains(&drawing.fill_opacity) {
            return Err("icon drawing fill opacity must be between zero and one".into());
        }
        if !(0.0..=180.0).contains(&drawing.crease_angle) {
            return Err("icon drawing crease angle must be between zero and 180 degrees".into());
        }
        if !(2..=16).contains(&drawing.fill_tones) {
            return Err("icon drawing fill tones must be between two and 16".into());
        }
        validate_layer_mappings(&drawing.layer_mappings)?;
        let mapping_colors = drawing.layer_mappings.iter().flat_map(|mapping| mapping.color.iter().chain(&mapping.fill_color));
        if drawing.fill_color.iter().chain(&drawing.visible_color).chain(&drawing.hidden_color).chain(&drawing.outline_color).chain(mapping_colors).any(|color| !is_drawing_color(color)) {
            return Err("icon drawing colors must use three- or six-digit hex notation".into());
        }
    }
    let dimension = |value: f64, axis: &str| exact_dimension(value).ok_or_else(|| format!("icon export {axis} must be a whole number of pixels between 1 and {MAX_EXPORT_SIDE}, not {value}"));
    let width = dimension(request.width, "width")?;
    let height = dimension(request.height, "height")?;
    semio_framework_pixels::editing::validate_extent(width, height).map_err(|error| error.to_string())?;
    let format = match request.format {
        IconRenderFormat::Png => IconExportFormat::Png,
        IconRenderFormat::Svg => IconExportFormat::Svg,
    };
    Ok(ValidatedIconExportRequest { request, dimensions: (width, height), format })
}
