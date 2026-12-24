//! 🚩️ `flagSelection` — locks, unlocks, hides or shows the selected frames; without a selection, unlock and show reach every frame of the shown page.

use crate::faults::{ARRANGEMENT_UNKNOWN, PAGE_UNKNOWN};
use crate::selection_scope::{selected_by_page, Arranged};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::Fault;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::{layer_locked, Frame, Page};
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use semio_s_artifact_layout_layout_mutations_frames::set_frame_flags::SetFrameFlags;

pub use crate::selection_scope::needs_selection as handle;

/// 🚩️ Every flag change: its value, labels and icon.
pub const FLAGS: [(&str, &str, &str, &str); 4] = [("lock", "Lock", "Sperren", "lock"), ("unlock", "Unlock", "Entsperren", "unlock"), ("hide", "Hide", "Ausblenden", "eye-off"), ("show", "Show", "Einblenden", "eye")];

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "flag-selection")]
pub struct FlagSelection {
    pub flag: String,
}

/// 🚩️ One `set-frame-flags` per frame that changes; a layer that keeps an unlocked or shown frame blocked is noticed.
pub fn apply(payload: &FlagSelection, document: &LayoutSnapshot, selected: &[String], page_id: &str) -> Result<Arranged, Fault> {
    let (locked, visible) = match payload.flag.as_str() {
        "lock" => (Some(true), None),
        "unlock" => (Some(false), None),
        "hide" => (None, Some(false)),
        "show" => (None, Some(true)),
        _ => return Err(ARRANGEMENT_UNKNOWN.fault()),
    };
    let releases = locked == Some(false) || visible == Some(true);
    let targets: Vec<(&Page, Vec<&Frame>)> = if selected.is_empty() && releases {
        let page = document.pages.iter().find(|page| page.id == page_id).or_else(|| document.pages.first()).ok_or_else(|| PAGE_UNKNOWN.fault())?;
        vec![(page, page.frames.iter().collect())]
    } else {
        selected_by_page(document, selected)?
    };
    let mut arranged = Arranged::default();
    for (page, frames) in targets {
        for frame in frames {
            let layer_blocks = locked == Some(false) && layer_locked(document, page, frame.layer_id()) || visible == Some(true) && page.layers.iter().any(|layer| layer.id == frame.layer_id() && !layer.visible);
            arranged.skipped |= layer_blocks;
            if locked.is_some_and(|value| value != frame.locked()) || visible.is_some_and(|value| value != frame.visible()) {
                arranged.mutations.push(LayoutMutation::SetFrameFlags(SetFrameFlags { page_id: page.id.clone(), frame_id: frame.id().to_string(), locked, visible }));
            }
        }
    }
    Ok(arranged)
}
