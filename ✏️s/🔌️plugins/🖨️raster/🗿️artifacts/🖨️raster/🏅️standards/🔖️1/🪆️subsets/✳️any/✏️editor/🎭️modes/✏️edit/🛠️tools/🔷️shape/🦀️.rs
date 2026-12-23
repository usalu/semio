//! 🔷️ App tool option — which shape the shape tool draws. The command handler lives in `🎮️commands/🔷️set-shape-kind`.

use crate::config::RasterConfig;
use crate::raster_measure_action;
use crate::terminology::RasterPlayLabels;
use semio_plugin::{MeasureSelectItem, WindowMeasure};

/// 🔷️ The shape picker of the shape tool.
pub fn measure(config: &RasterConfig, labels: &RasterPlayLabels) -> WindowMeasure {
    let picker = WindowMeasure::Select {
        id: "raster-shape-kind".into(),
        label: Some(labels.shape_kind.as_str().into()),
        value: config.paint_tools.shape_kind.clone(),
        items: [("rectangle", labels.shape_rectangle.as_str()), ("roundedRectangle", labels.shape_rounded_rectangle.as_str()), ("ellipse", labels.shape_ellipse.as_str()), ("line", labels.shape_line.as_str()), ("polygon", labels.shape_polygon.as_str())]
            .into_iter()
            .map(|(value, label)| MeasureSelectItem { id: value.into(), value: value.into(), label: label.into() })
            .collect(),
        on_change: raster_measure_action("setShapeKind"),
    };
    let mut set_sides = raster_measure_action("setPaintTool");
    set_sides.args = Some(semio_framework_value::DslValue::Object(vec![("name".into(), semio_framework_value::DslValue::String("shapeSides".into()))]));
    let sides = WindowMeasure::Slider {
        id: "raster-shape-sides".into(),
        label: Some(labels.shape_sides.as_str().into()),
        value: f64::from(config.paint_tools.shape_sides),
        min: 3.0,
        max: 64.0,
        step: Some(1.0),
        ready: None,
        loading: None,
        waiting: None,
        disabled: Some(config.paint_tools.shape_kind != "polygon"),
        on_change: set_sides,
    };
    WindowMeasure::Group { id: "raster-tool-options-shape".into(), label: labels.tool_option_shape.as_str().into(), default_open: Some(true), active_utility_id: None, value: None, min: None, max: None, step: None, ready: None, loading: None, waiting: None, on_change: None, children: vec![picker, sides] }
}
