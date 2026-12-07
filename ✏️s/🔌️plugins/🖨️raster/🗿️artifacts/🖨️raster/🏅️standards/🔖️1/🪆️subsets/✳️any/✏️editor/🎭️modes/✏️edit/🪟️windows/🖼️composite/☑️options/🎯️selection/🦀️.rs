//! 🎯️ The shared selection gesture settings for one Composite window.

use crate::raster_measure_action;
use crate::terminology::RasterPlayLabels;
use semio_plugin::{MeasureSelectItem, WindowMeasure};

/// 🎚️ Configures how the next pixel selection gesture combines with the current coverage.
pub fn measure(selection_merge: &str, labels: &RasterPlayLabels) -> WindowMeasure {
    WindowMeasure::Select {
        id: "raster-selection-merge".into(),
        label: Some(labels.selection_merge.as_str().into()),
        value: selection_merge.into(),
        items: [
            ("replace", labels.selection_replace),
            ("add", labels.selection_add),
            ("subtract", labels.selection_subtract),
            ("intersect", labels.selection_intersect),
        ].into_iter().map(|(value, label)| MeasureSelectItem {
            id: value.into(),
            value: value.into(),
            label: label.as_str().into(),
        }).collect(),
        on_change: raster_measure_action("setSelectionMerge"),
    }
}
