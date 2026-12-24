//! 🗂️ `orderSelection` — restacks the selected frames: one step forward or backward within their layer, or to the front or back of the page.

use crate::faults::ARRANGEMENT_UNKNOWN;
use crate::selection_scope::{movable, selected_by_page, Arranged};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::Fault;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use semio_s_artifact_layout_layout_mutations_frames::reorder_frame::ReorderFrame;

pub use crate::selection_scope::needs_selection as handle;

/// 🪜️ Every restacking: its value, labels and chords. Alt with the arrows stands in where a bracket needs AltGr or Option.
pub const ORDERS: [(&str, &str, &str, &str); 4] = [
    ("front", "Bring to Front", "Ganz nach vorne", "mod+shift+],alt+shift+arrowup"),
    ("forward", "Bring Forward", "Eine Ebene nach vorne", "mod+],alt+arrowup"),
    ("backward", "Send Backward", "Eine Ebene nach hinten", "mod+[,alt+arrowdown"),
    ("back", "Send to Back", "Ganz nach hinten", "mod+shift+[,alt+shift+arrowdown"),
];

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "order-selection")]
pub struct OrderSelection {
    pub to: String,
}

/// 🪜️ One `reorder-frame` per moved frame, so the selected frames keep their order among themselves.
pub fn apply(payload: &OrderSelection, document: &LayoutSnapshot, selected: &[String]) -> Result<Arranged, Fault> {
    if !ORDERS.iter().any(|row| row.0 == payload.to) {
        return Err(ARRANGEMENT_UNKNOWN.fault());
    }
    let forward = matches!(payload.to.as_str(), "front" | "forward");
    let to_end = matches!(payload.to.as_str(), "front" | "back");
    let mut arranged = Arranged::default();
    for (page, frames) in selected_by_page(document, selected)? {
        let mut moving: Vec<&str> = frames.iter().filter(|frame| movable(document, page, frame)).map(|frame| frame.id()).collect();
        arranged.skipped |= moving.len() < frames.len();
        if payload.to == "forward" || payload.to == "back" {
            moving.reverse();
        }
        let mut stack: Vec<(&str, &str)> = page.frames.iter().map(|frame| (frame.id(), frame.layer_id())).collect();
        for id in &moving {
            let Some(from) = stack.iter().position(|row| row.0 == *id) else { continue };
            let passes = |at: &usize| stack[*at].1 == stack[from].1 && !moving.contains(&stack[*at].0);
            let target = match (to_end, forward) {
                (true, true) => Some(stack.len() - 1),
                (true, false) => Some(0),
                (false, true) => (from + 1..stack.len()).find(passes),
                (false, false) => (0..from).rev().find(passes),
            };
            let Some(target) = target.filter(|target| *target != from) else { continue };
            arranged.mutations.push(LayoutMutation::ReorderFrame(ReorderFrame { page_id: page.id.clone(), frame_id: id.to_string(), to_index: target }));
            let row = stack.remove(from);
            stack.insert(target, row);
        }
    }
    Ok(arranged)
}
