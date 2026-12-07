//! 🔍️ Persisted zoom for the addressed raster window.

use crate::raster_measure_action;
use crate::terminology::RasterPlayLabels;
use semio_plugin::WindowMeasure;

/// 🔍️ The current window's zoom, committed through its window action.
pub fn measure(zoom: f64, labels: &RasterPlayLabels) -> WindowMeasure {
    WindowMeasure::Slider {
        id: "raster-window-zoom".into(),
        label: Some(labels.zoom.as_str().into()),
        value: zoom,
        min: 0.05,
        max: 32.0,
        step: Some(0.05),
        ready: None,
        loading: None,
        waiting: None,
        disabled: None,
        on_change: raster_measure_action("setCameraZoom"),
    }
}
