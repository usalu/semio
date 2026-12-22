//! 🎯️ App tool option — how far grow, shrink and feather reach from the selection edge. The command handler lives in
//! `🎮️commands/🪄️set-selection-radius`.

use crate::config::RasterConfig;
use crate::raster_measure_action;
use crate::terminology::RasterPlayLabels;
use semio_plugin::WindowMeasure;

//#region 🔖️Measure
pub fn measure(config: &RasterConfig, labels: &RasterPlayLabels) -> WindowMeasure {
    WindowMeasure::Group {
        id: "raster-tool-options-selection".into(),
        label: labels.selection_radius.as_str().to_owned(),
        default_open: Some(true),
        active_utility_id: None,
        value: None,
        min: None,
        max: None,
        step: None,
        ready: None,
        loading: None,
        waiting: None,
        on_change: None,
        children: vec![WindowMeasure::Slider {
            id: "raster-selection-radius".into(),
            label: Some(labels.selection_radius.as_str().to_string()),
            value: f64::from(config.selection_radius),
            min: 1.0,
            max: f64::from(crate::selection::refinement::RASTER_SELECTION_RADIUS_MAXIMUM),
            step: Some(1.0),
            ready: None,
            loading: None,
            waiting: None,
            disabled: None,
            on_change: raster_measure_action("setSelectionRadius"),
        }],
    }
}
//#endregion 🔖️Measure
