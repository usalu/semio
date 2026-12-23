//! 📏️ Canvas window option — grid visibility and spacing, and the rulers. Their commands live in `🎮️commands/🔭️view-window`.

use crate::modes::edit::windows::canvas::config::{DrawingCanvasWindowConfig, DRAWING_GRID_SPACING_RANGE};
use crate::DRAWING_EDITOR_APP_ID;
use semio_plugin::{ActionDescriptor, WindowMeasure};
use semio_s_artifact_draw_drawing_editor_interaction::terminology::DrawingPlayLabels;

//#region 🔖️Measure
fn guide_action(action: &str) -> ActionDescriptor {
    ActionDescriptor { controller_id: DRAWING_EDITOR_APP_ID.into(), action: action.into(), args: None }
}

/// 📏️ The grid and ruler controls of one Canvas window, showing its persisted local config.
pub fn measure(config: &DrawingCanvasWindowConfig, labels: &DrawingPlayLabels) -> WindowMeasure {
    WindowMeasure::measure_group(
        "drawing-play-measures.guides",
        labels.guides.as_str(),
        vec![
            WindowMeasure::Toggle { id: "drawing-play-measures.grid".into(), icon_id: "layout-grid".into(), label: Some(labels.show_grid.into()), pressed: config.grid_visible, text: None, on_change: guide_action("setGridVisible") },
            WindowMeasure::Number { id: "drawing-play-measures.grid-spacing".into(), label: Some(labels.grid_spacing.into()), value: config.grid_spacing, min: Some(*DRAWING_GRID_SPACING_RANGE.start()), max: Some(*DRAWING_GRID_SPACING_RANGE.end()), step: Some(1.0), ready: None, loading: None, waiting: None, disabled: None, on_change: guide_action("setGridSpacing") },
            WindowMeasure::Toggle { id: "drawing-play-measures.rulers".into(), icon_id: "ruler".into(), label: Some(labels.show_rulers.into()), pressed: config.rulers_visible, text: None, on_change: guide_action("setRulersVisible") },
        ],
    )
}
//#endregion 🔖️Measure
