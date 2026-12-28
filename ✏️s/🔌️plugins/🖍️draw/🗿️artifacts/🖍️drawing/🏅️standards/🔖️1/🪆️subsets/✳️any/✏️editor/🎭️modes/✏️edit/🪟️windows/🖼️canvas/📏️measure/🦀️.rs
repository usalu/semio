//! 📏️ The measured line on the canvas: the line, its end ticks and one upright readout beside its middle.
use super::*;
use semio_s_artifact_draw_drawing_editor_tool::measure_readout;

/// 📏️ Screen-constant records for the line `[x1, y1, x2, y2]` at `zoom`.
pub(super) fn measure_records([x1, y1, x2, y2]: [f64; 4], zoom: f64, template: &str) -> Vec<DslValue> {
    let length = (x2 - x1).hypot(y2 - y1);
    let [nx, ny] = if length > 0.0 { [(y1 - y2) / length, (x2 - x1) / length] } else { [0.0, 1.0] };
    let tick = 5.0 / zoom;
    let line = |from: [f64; 2], to: [f64; 2]| [PathSegment::Move { to: from }, PathSegment::Line { to }];
    let segments = [[x1, y1, x2, y2], [x1 - nx * tick, y1 - ny * tick, x1 + nx * tick, y1 + ny * tick], [x2 - nx * tick, y2 - ny * tick, x2 + nx * tick, y2 + ny * tick]].into_iter().flat_map(|[a, b, c, d]| line([a, b], [c, d])).collect::<Vec<_>>();
    let size = 12.0 / zoom;
    vec![
        overlay_record("overlay:measure", [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], &segments, None, DRAWING_OVERLAY_SELECTION_STROKE, 1.5 / zoom),
        DslValue::object([
            ("id".to_string(), DslValue::String("overlay:measure:readout".to_string())),
            ("role".to_string(), DslValue::String("overlay".to_string())),
            ("transform".to_string(), semio_framework_value::ToValue::to_value(&vec![1.0_f64, 0.0, 0.0, 1.0, (x1 + x2) / 2.0 + size / 2.0, (y1 + y2) / 2.0 - size / 2.0])),
            ("segments".to_string(), DslValue::Array(Vec::new())),
            ("fill".to_string(), DslValue::object([("kind".to_string(), DslValue::String("solid".to_string())), ("color".to_string(), semio_framework_value::ToValue::to_value(&DRAWING_OVERLAY_SELECTION_STROKE.to_vec()))])),
            ("opacity".to_string(), DslValue::float(1.0)),
            ("blendMode".to_string(), DslValue::String("normal".to_string())),
            ("visible".to_string(), DslValue::Bool(true)),
            ("text".to_string(), DslValue::object([("content".to_string(), DslValue::String(measure_readout(template, [x1, y1], [x2, y2]))), ("size".to_string(), DslValue::float(size)), ("fontFamily".to_string(), DslValue::String(semio_s_artifact_draw_drawing_model::font_family::DrawingFontFamily::Anta.catalog_family().to_string()))])),
        ]),
    ]
}
