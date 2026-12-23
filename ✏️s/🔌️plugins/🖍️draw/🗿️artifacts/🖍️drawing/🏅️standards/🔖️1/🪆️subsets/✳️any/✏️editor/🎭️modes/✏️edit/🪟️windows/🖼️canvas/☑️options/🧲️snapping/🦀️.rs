//! 🧲️ Canvas window option — the snapping group (to objects, to the grid). Its commands live in `🎮️commands/🧲️set-snap-objects`
//! and `🎮️commands/🌐️set-snap-grid`.

use crate::modes::edit::windows::canvas::config::DrawingCanvasWindowConfig;
use crate::DRAWING_EDITOR_APP_ID;
use semio_plugin::{ActionDescriptor, WindowMeasure};
use semio_s_artifact_draw_drawing_editor_interaction::terminology::DrawingPlayLabels;

//#region 🔖️Measure
fn snap_action(action: &str) -> ActionDescriptor {
    ActionDescriptor { controller_id: DRAWING_EDITOR_APP_ID.into(), action: action.into(), args: None }
}

/// 🧲️ The snapping toggles of one Canvas window, pressed as its persisted local config says.
pub fn measure(config: &DrawingCanvasWindowConfig, labels: &DrawingPlayLabels) -> WindowMeasure {
    WindowMeasure::measure_group(
        "drawing-play-measures.snapping",
        labels.snapping.as_str(),
        vec![
            WindowMeasure::Toggle { id: "drawing-play-measures.snap-objects".into(), icon_id: "magnet".into(), label: Some(labels.snap_to_objects.as_str().into()), pressed: config.snap_to_objects, text: None, on_change: snap_action("setSnapObjects") },
            WindowMeasure::Toggle { id: "drawing-play-measures.snap-grid".into(), icon_id: "layout-grid".into(), label: Some(labels.snap_to_grid.as_str().into()), pressed: config.snap_to_grid, text: None, on_change: snap_action("setSnapGrid") },
        ],
    )
}
//#endregion 🔖️Measure
