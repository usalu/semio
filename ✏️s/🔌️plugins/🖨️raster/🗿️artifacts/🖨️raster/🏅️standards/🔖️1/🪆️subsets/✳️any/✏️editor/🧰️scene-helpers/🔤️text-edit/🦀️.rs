//! 🔤️ The on-canvas text field the composite publishes while the session's `text_edit` names a new canvas point or a text
//! layer.

use crate::config::RasterConfig;
use semio_plugin::{TextOverlay, TextOverlayActions, TextOverlayAlign, TextOverlayEscape, TextOverlayStyle};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_model::{layer_node_id, RasterFontFamily, RasterLayerContent, RasterLayerNode, RasterTextAlignment, BOLD_FONT_WEIGHT};

/// 📏️ Font size and line advance of a text that does not exist yet; `add-text-layer` uses the same.
const NEW_TEXT_SIZE: f64 = 48.0;
const NEW_LINE_HEIGHT: f64 = 1.25;
/// 📏️ The longest text a layer holds, in UTF-8 bytes.
const TEXT_LIMIT_BYTES: u32 = 4096;

fn rgba(paint: &str) -> [f64; 4] {
    let channel = |index: usize| paint.get(1 + index * 2..3 + index * 2).and_then(|pair| u8::from_str_radix(pair, 16).ok()).map(|value| f64::from(value) / 255.0);
    [channel(0).unwrap_or(0.0), channel(1).unwrap_or(0.0), channel(2).unwrap_or(0.0), channel(3).unwrap_or(1.0)]
}

fn multiply(outer: [f64; 6], inner: [f64; 6]) -> [f64; 6] {
    let [a, b, c, d, e, f] = outer;
    let [g, h, i, j, k, l] = inner;
    [a * g + c * h, b * g + d * h, a * i + c * j, b * i + d * j, a * k + c * l + e, b * k + d * l + f]
}

/// 🧭️ The layer `id` and its canvas placement through every enclosing group.
fn placed<'a>(layers: &'a [RasterLayerNode], id: &str, outer: [f64; 6]) -> Option<(&'a RasterLayerNode, [f64; 6])> {
    layers.iter().find_map(|layer| match layer {
        RasterLayerNode::Pixel { transform, .. } if layer_node_id(layer) == id => Some((layer, multiply(outer, [transform.a, transform.b, transform.c, transform.d, transform.x, transform.y]))),
        RasterLayerNode::Group { children, transform, .. } => placed(children, id, multiply(outer, [transform.a, transform.b, transform.c, transform.d, transform.x, transform.y])),
        _ => None,
    })
}

fn overlay(id: &str, value: String, transform: [f64; 6], width: Option<f64>, style: TextOverlayStyle) -> TextOverlay {
    TextOverlay {
        id: id.to_owned(),
        value,
        transform,
        width,
        style,
        label: "Text".into(),
        escape: TextOverlayEscape::Cancel,
        closing: false,
        lines: Vec::new(),
        limit: Some(TEXT_LIMIT_BYTES),
        live: false,
        revision: 0,
        actions: TextOverlayActions { input: String::new(), commit: "commitTextEdit".into(), cancel: "cancelTextEdit".into(), chords: Vec::new() },
    }
}

/// 🔤️ The open text field, if `text_edit` still names a canvas point or an existing text layer.
pub fn text_overlay(document: &RasterSnapshot, runtime: &RasterConfig) -> Option<TextOverlay> {
    let id = runtime.paint_tools.text_edit.as_str();
    if let Some((x, y)) = id.strip_prefix("new:").and_then(|point| point.split_once(',')).and_then(|(x, y)| Some((x.parse::<f64>().ok()?, y.parse::<f64>().ok()?))) {
        let style = TextOverlayStyle { font_family: RasterFontFamily::default().face(false).into(), font_size: NEW_TEXT_SIZE, line_height: NEW_LINE_HEIGHT, letter_spacing: 0.0, color: rgba(&runtime.brush_color), align: TextOverlayAlign::Start, italic: false, bold: false };
        return (x.is_finite() && y.is_finite()).then(|| overlay(id, String::new(), [1.0, 0.0, 0.0, 1.0, x, y], None, style));
    }
    let (RasterLayerNode::Pixel { content: Some(RasterLayerContent::Text { text, font_family, size, weight, italic, alignment, color, line_height, box_width, .. }), .. }, placement) = placed(&document.layers, id.strip_prefix("layer:")?, [1.0, 0.0, 0.0, 1.0, 0.0, 0.0])? else {
        return None;
    };
    let height = text.split('\n').count() as f64 * size * line_height;
    let left = box_width.map_or(0.0, |width| -width / 2.0);
    let align = match alignment {
        _ if box_width.is_none() => TextOverlayAlign::Center,
        RasterTextAlignment::Left => TextOverlayAlign::Start,
        RasterTextAlignment::Center => TextOverlayAlign::Center,
        RasterTextAlignment::Right => TextOverlayAlign::End,
    };
    let style = TextOverlayStyle { font_family: font_family.face(false).into(), font_size: *size, line_height: *line_height, letter_spacing: 0.0, color: rgba(color), align, italic: *italic, bold: *weight == BOLD_FONT_WEIGHT };
    Some(overlay(id, text.clone(), multiply(placement, [1.0, 0.0, 0.0, 1.0, left, -height / 2.0]), *box_width, style))
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_overlay_projects_weight_and_italic() {
        let rows: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
        let mut document = semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot();
        let mut config = RasterConfig::default();
        config.paint_tools.text_edit = "layer:sample".into();
        for row in rows.as_array().unwrap() {
            let content = RasterLayerContent::Text { text: "Sample".into(), font_family: RasterFontFamily::default(), size: 24.0, weight: row["weight"].as_u64().unwrap() as u32, italic: row["italic"].as_bool().unwrap(), alignment: RasterTextAlignment::default(), color: "#000000ff".into(), line_height: 1.25, box_width: None };
            document.layers = vec![RasterLayerNode::Pixel { id: "sample".into(), name: "Sample".into(), visible: true, locked: false, clipping: false, alpha_locked: false, opacity: 1.0, blend_mode: Default::default(), transform: Default::default(), mask: None, width: Some(64), height: Some(64), image_key: None, content: Some(content), style: None }];
            let projected = text_overlay(&document, &config).unwrap();
            assert_eq!(projected.style.bold, row["bold"].as_bool().unwrap());
            assert_eq!(projected.style.italic, row["italic"].as_bool().unwrap());
            assert_eq!(projected.value, "Sample");
        }
        config.paint_tools.text_edit = "new:1,2".into();
        let fresh = text_overlay(&document, &config).unwrap();
        assert!(!fresh.style.bold && !fresh.style.italic);
    }
}
