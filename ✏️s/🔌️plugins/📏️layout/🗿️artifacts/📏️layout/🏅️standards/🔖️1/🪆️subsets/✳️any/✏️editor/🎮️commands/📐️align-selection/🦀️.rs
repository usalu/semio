//! 📐️ `alignSelection` and `distributeSelection` — place the selected frames by their visual bounding boxes, against each other or, for one frame, against its page.

use crate::faults::{ARRANGEMENT_UNKNOWN, DISTRIBUTE_NEEDS_THREE};
use crate::modes::edit::windows::zoom::{frame_extent, page_bounds, selection_bounds};
use crate::selection_scope::{hidden, movable, selected_by_page, Arranged};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::Fault;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::{Frame, Page};
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use semio_s_artifact_layout_layout_mutations_frames::move_frame::MoveFrame;

pub use crate::selection_scope::needs_selection as handle;

/// 📏️ Every alignment: its value and labels.
pub const EDGES: [(&str, &str, &str); 6] = [("left", "Align Left", "Links ausrichten"), ("center", "Align Centre", "Horizontal zentrieren"), ("right", "Align Right", "Rechts ausrichten"), ("top", "Align Top", "Oben ausrichten"), ("middle", "Align Middle", "Vertikal zentrieren"), ("bottom", "Align Bottom", "Unten ausrichten")];
/// ↔️ Every distribution: its value and labels.
pub const AXES: [(&str, &str, &str); 2] = [("horizontal", "Distribute Horizontally", "Horizontal verteilen"), ("vertical", "Distribute Vertically", "Vertikal verteilen")];

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "align-selection")]
pub struct AlignSelection {
    pub edge: String,
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "distribute-selection")]
pub struct DistributeSelection {
    pub axis: String,
}

fn shift(page: &Page, frame: &Frame, dx: f64, dy: f64) -> Option<LayoutMutation> {
    let bounds = frame.bounds();
    (dx.abs() > 1e-9 || dy.abs() > 1e-9).then(|| LayoutMutation::MoveFrame(MoveFrame { page_id: page.id.clone(), frame_id: frame.id().to_string(), new_x: bounds.x + dx, new_y: bounds.y + dy }))
}

/// 📏️ Moves every movable selected frame so the named edge or centre of its box meets that of the selection's box, or the page's when one frame is selected.
pub fn align(payload: &AlignSelection, document: &LayoutSnapshot, selected: &[String]) -> Result<Arranged, Fault> {
    if !EDGES.iter().any(|row| row.0 == payload.edge) {
        return Err(ARRANGEMENT_UNKNOWN.fault());
    }
    let mut arranged = Arranged::default();
    for (page, frames) in selected_by_page(document, selected)? {
        let shown: Vec<String> = frames.iter().filter(|frame| !hidden(page, frame)).map(|frame| frame.id().to_string()).collect();
        let against = if shown.len() > 1 { selection_bounds(page, &shown).unwrap_or_else(|| page_bounds(page)) } else { page_bounds(page) };
        for frame in frames {
            if !movable(document, page, frame) {
                arranged.skipped = true;
                continue;
            }
            let [x, y, width, height] = frame_extent(frame.bounds());
            let (dx, dy) = match payload.edge.as_str() {
                "left" => (against[0] - x, 0.0),
                "center" => (against[0] + against[2] * 0.5 - (x + width * 0.5), 0.0),
                "right" => (against[0] + against[2] - (x + width), 0.0),
                "top" => (0.0, against[1] - y),
                "middle" => (0.0, against[1] + against[3] * 0.5 - (y + height * 0.5)),
                _ => (0.0, against[1] + against[3] - (y + height)),
            };
            arranged.mutations.extend(shift(page, frame, dx, dy));
        }
    }
    Ok(arranged)
}

/// ↔️ Spaces the movable selected frames of a page evenly between the first and the last of them, ordered by their box centres.
pub fn distribute(payload: &DistributeSelection, document: &LayoutSnapshot, selected: &[String]) -> Result<Arranged, Fault> {
    let axis = match payload.axis.as_str() {
        "horizontal" => 0,
        "vertical" => 1,
        _ => return Err(ARRANGEMENT_UNKNOWN.fault()),
    };
    let mut arranged = Arranged::default();
    let mut distributed = false;
    for (page, frames) in selected_by_page(document, selected)? {
        let mut boxes: Vec<(&Frame, f64, f64)> = frames.iter().filter(|frame| movable(document, page, frame)).map(|frame| (*frame, frame_extent(frame.bounds()))).map(|(frame, extent)| (frame, extent[axis], extent[axis + 2])).collect();
        arranged.skipped |= boxes.len() < frames.len();
        if boxes.len() < 3 {
            continue;
        }
        distributed = true;
        boxes.sort_by(|a, b| (a.1 + a.2 * 0.5).total_cmp(&(b.1 + b.2 * 0.5)));
        let (first, last) = (boxes[0], boxes[boxes.len() - 1]);
        let gap = (last.1 + last.2 - first.1 - boxes.iter().map(|row| row.2).sum::<f64>()) / (boxes.len() - 1) as f64;
        let mut cursor = first.1;
        for (frame, start, length) in boxes {
            let delta = cursor - start;
            arranged.mutations.extend(shift(page, frame, if axis == 0 { delta } else { 0.0 }, if axis == 1 { delta } else { 0.0 }));
            cursor += length + gap;
        }
    }
    if !distributed {
        return Err(DISTRIBUTE_NEEDS_THREE.fault());
    }
    Ok(arranged)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
