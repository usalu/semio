//! ↔️ `nudgeSelection` — moves the selected frames by one page unit, or ten, in one of four directions.

use crate::faults::ARRANGEMENT_UNKNOWN;
use crate::selection_scope::{movable, selected_by_page, Arranged};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::Fault;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use semio_s_artifact_layout_layout_mutations_frames::drag_frames::DragFrames;

pub use crate::selection_scope::needs_selection as handle;

/// 🧭️ Every direction: its value, labels, unit offset in page coordinates and arrow key.
pub const DIRECTIONS: [(&str, &str, &str, (f64, f64), &str); 4] = [
    ("left", "Left", "Links", (-1.0, 0.0), "arrowleft"),
    ("right", "Right", "Rechts", (1.0, 0.0), "arrowright"),
    ("up", "Up", "Oben", (0.0, -1.0), "arrowup"),
    ("down", "Down", "Unten", (0.0, 1.0), "arrowdown"),
];
pub const LARGE_STEP: f64 = 10.0;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "nudge-selection")]
pub struct NudgeSelection {
    pub direction: String,
    #[value(default)]
    pub large: bool,
}

/// ✋️ One `drag-frames` per page over the frames that may move.
pub fn apply(payload: &NudgeSelection, document: &LayoutSnapshot, selected: &[String]) -> Result<Arranged, Fault> {
    let (.., (x, y), _) = DIRECTIONS.iter().find(|row| row.0 == payload.direction).ok_or_else(|| ARRANGEMENT_UNKNOWN.fault())?;
    let step = if payload.large { LARGE_STEP } else { 1.0 };
    let mut arranged = Arranged::default();
    for (page, frames) in selected_by_page(document, selected)? {
        let targets: Vec<String> = frames.iter().filter(|frame| movable(document, page, frame)).map(|frame| frame.id().to_string()).collect();
        arranged.skipped |= targets.len() < frames.len();
        if !targets.is_empty() {
            arranged.mutations.push(LayoutMutation::DragFrames(DragFrames { page_id: page.id.clone(), targets, dx: x * step, dy: y * step }));
        }
    }
    Ok(arranged)
}
