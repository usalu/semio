//! 🌟️ Canvas window option — the parameters of the armed creation tool and whether it stays armed. Its commands live in
//! `🎮️commands/🎚️set-tool-option` and `🎮️commands/📌️set-keep-tool-active`.

use crate::modes::edit::windows::canvas::config::DrawingCanvasWindowConfig;
use crate::DRAWING_EDITOR_APP_ID;
use semio_framework_value::DslValue;
use semio_plugin::{ActionDescriptor, WindowMeasure};
use semio_s_artifact_draw_drawing_editor_interaction::terminology::DrawingPlayLabels;

//#region 🔖️Measure
fn number(option: &str, label: &str, value: f64, [minimum, maximum, step]: [f64; 3]) -> WindowMeasure {
    WindowMeasure::Number {
        id: format!("drawing-play-measures.shape.{option}"),
        label: Some(label.into()),
        value,
        min: Some(minimum),
        max: Some(maximum),
        step: Some(step),
        ready: None,
        loading: None,
        waiting: None,
        disabled: None,
        on_change: ActionDescriptor { controller_id: DRAWING_EDITOR_APP_ID.into(), action: "setToolOption".into(), args: Some(DslValue::object([("option".to_string(), DslValue::String(option.into()))])) },
    }
}

/// 🪶️ Whether a stroke drawn without pen pressure thins with speed, switched beside its strength.
fn speed_thinning(labels: &DrawingPlayLabels, pressed: bool) -> WindowMeasure {
    WindowMeasure::Toggle { id: "drawing-play-measures.shape.brushSpeedThinning".into(), icon_id: "feather".into(), label: Some(labels.brush_speed_thinning.as_str().into()), pressed, text: None, on_change: ActionDescriptor { controller_id: DRAWING_EDITOR_APP_ID.into(), action: "setToolOption".into(), args: Some(DslValue::object([("option".to_string(), DslValue::String("brushThinning".into()))])) } }
}

/// 🌟️ The options of the creation tool `utility`, shown while it is armed; `None` for a tool that creates no layer.
pub fn measure(config: &DrawingCanvasWindowConfig, labels: &DrawingPlayLabels, utility: &str) -> Option<WindowMeasure> {
    let options = config.generator_options();
    let mut children = match utility {
        "shapeRoundedRect" => vec![number("cornerRadius", labels.corner_radius.as_str(), options.corner_radius, [0.0, 100_000.0, 1.0])],
        "shapeRegularPolygon" => vec![number("polygonSides", labels.polygon_sides.as_str(), options.polygon_sides, [3.0, 64.0, 1.0])],
        "shapeStar" => vec![number("starPoints", labels.star_points.as_str(), options.star_points, [3.0, 64.0, 1.0]), number("starInnerRatio", labels.star_inner_ratio.as_str(), options.star_inner_ratio, [0.05, 0.95, 0.05])],
        "shapeArc" => vec![number("arcSweep", labels.arc_sweep.as_str(), options.arc_sweep, [1.0, 360.0, 5.0])],
        "shapeSpiral" => vec![number("spiralTurns", labels.spiral_turns.as_str(), options.spiral_turns, [0.25, 32.0, 0.25])],
        "brush" => {
            let brush = config.brush_options();
            vec![number("brushSize", labels.brush_size.as_str(), brush.size, [0.5, 500.0, 0.5]), number("brushSmoothing", labels.brush_smoothing.as_str(), brush.smoothing, [0.0, 1.0, 0.05]), number("brushThinning", labels.brush_thinning.as_str(), brush.thinning, [0.0, 1.0, 0.05]), speed_thinning(labels, brush.thinning > 0.0)]
        }
        "eraser" => vec![number("eraserSize", labels.eraser_size.as_str(), config.eraser_size, [1.0, 500.0, 1.0])],
        "pen" | "pencil" | "shapeRect" | "shapeEllipse" | "shapeLine" | "shapePolygon" | "trace" => Vec::new(),
        _ => return None,
    };
    children.push(WindowMeasure::Toggle { id: "drawing-play-measures.shape.keepToolActive".into(), icon_id: "pin".into(), label: Some(labels.keep_tool_active.as_str().into()), pressed: config.keep_tool_active, text: None, on_change: ActionDescriptor { controller_id: DRAWING_EDITOR_APP_ID.into(), action: "setKeepToolActive".into(), args: None } });
    let mut measure = WindowMeasure::measure_group("drawing-play-measures.shape", labels.shape_options.as_str(), children);
    if let WindowMeasure::Group { active_utility_id, .. } = &mut measure {
        *active_utility_id = Some(utility.into());
    }
    Some(measure)
}
//#endregion 🔖️Measure
