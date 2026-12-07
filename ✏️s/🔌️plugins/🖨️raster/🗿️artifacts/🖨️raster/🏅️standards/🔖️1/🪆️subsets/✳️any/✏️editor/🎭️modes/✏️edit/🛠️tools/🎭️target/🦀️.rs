//! 🎭️ Shared paint target and mask coverage.

use crate::config::RasterConfig;
use crate::raster_measure_action;
use crate::terminology::RasterPlayLabels;
use semio_plugin::{MeasureSelectItem, WindowMeasure};

/// 🎯️ The canvas edit target and mask value, available with any active tool.
pub fn measure(config: &RasterConfig, labels: &RasterPlayLabels) -> WindowMeasure {
    WindowMeasure::Group {
        id: "raster-tool-options-target".into(),
        label: labels.paint_target.as_str().into(),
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
        children: vec![
            WindowMeasure::Select {
                id: "raster-paint-target".into(),
                label: Some(labels.paint_target.as_str().into()),
                value: config.paint_target.clone(),
                items: [("pixels", labels.paint_pixels.as_str()), ("mask", labels.paint_mask.as_str())]
                    .into_iter().map(|(value, label)| MeasureSelectItem {
                        id: value.into(), value: value.into(), label: label.into(),
                    }).collect(),
                on_change: raster_measure_action("setPaintTarget"),
            },
            WindowMeasure::Slider {
                id: "raster-mask-value".into(),
                label: Some(labels.mask_value.as_str().into()),
                value: f64::from(config.mask_value),
                min: 0.0,
                max: 255.0,
                step: Some(1.0),
                ready: None,
                loading: None,
                waiting: None,
                disabled: Some(config.paint_target != "mask"),
                on_change: raster_measure_action("setMaskValue"),
            },
        ],
    }
}
