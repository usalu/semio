//! 📐️ `alignSelection` and `distributeSelection` — place the selected frames by their visual bounding boxes, against each other or, for one frame, against its page.

use crate::faults::{ARRANGEMENT_UNKNOWN, DISTRIBUTE_NEEDS_THREE};
use crate::modes::edit::windows::zoom::{frame_extent, page_bounds, selection_bounds};
use crate::selection_scope::{entered_group, hidden, movable, selected_by_page, unit_of, Arranged};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::Fault;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::{Frame, Page};
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use semio_s_artifact_layout_layout_mutations_frames::move_frame::MoveFrame;

pub use crate::selection_scope::needs_selection as handle;

/// 📏️ Every alignment: its value and labels.
pub const EDGES: [(&str, &str, &str); 6] = [("left", "Align Left", "Links ausrichten"), ("center", "Align Center", "Horizontal zentrieren"), ("right", "Align Right", "Rechts ausrichten"), ("top", "Align Top", "Oben ausrichten"), ("middle", "Align Middle", "Vertikal zentrieren"), ("bottom", "Align Bottom", "Unten ausrichten")];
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

/// 🧱️ The selected frames as units: a group moves as one box.
fn units<'a>(page: &'a Page, frames: &[&'a Frame]) -> Vec<Vec<&'a Frame>> {
    let ids: Vec<String> = frames.iter().map(|frame| frame.id().to_string()).collect();
    let container = entered_group(page, &ids);
    let mut seen: Vec<String> = Vec::new();
    let mut units = Vec::new();
    for id in &ids {
        if seen.contains(id) {
            continue;
        }
        let unit = unit_of(page, id, container);
        units.push(frames.iter().copied().filter(|frame| unit.iter().any(|member| member == frame.id())).collect());
        seen.extend(unit);
    }
    units
}

/// 📦️ The box around the visual boxes of a unit's frames.
fn unit_extent(frames: &[&Frame]) -> [f64; 4] {
    let [left, top, right, bottom] = frames.iter().map(|frame| frame_extent(frame.bounds())).fold([f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY], |held, [x, y, width, height]| [held[0].min(x), held[1].min(y), held[2].max(x + width), held[3].max(y + height)]);
    [left, top, right - left, bottom - top]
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
        let units = units(page, &frames);
        let against = if units.iter().filter(|unit| unit.iter().any(|frame| !hidden(page, frame))).count() > 1 { selection_bounds(page, &shown).unwrap_or_else(|| page_bounds(page)) } else { page_bounds(page) };
        for unit in units {
            if !unit.iter().all(|frame| movable(document, page, frame)) {
                arranged.skipped = true;
                continue;
            }
            let [x, y, width, height] = unit_extent(&unit);
            let (dx, dy) = match payload.edge.as_str() {
                "left" => (against[0] - x, 0.0),
                "center" => (against[0] + against[2] * 0.5 - (x + width * 0.5), 0.0),
                "right" => (against[0] + against[2] - (x + width), 0.0),
                "top" => (0.0, against[1] - y),
                "middle" => (0.0, against[1] + against[3] * 0.5 - (y + height * 0.5)),
                _ => (0.0, against[1] + against[3] - (y + height)),
            };
            arranged.mutations.extend(unit.iter().filter_map(|frame| shift(page, frame, dx, dy)));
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
        let units = units(page, &frames);
        let count = units.len();
        let mut boxes: Vec<(Vec<&Frame>, f64, f64)> = units.into_iter().filter(|unit| unit.iter().all(|frame| movable(document, page, frame))).map(|unit| { let extent = unit_extent(&unit); (unit, extent[axis], extent[axis + 2]) }).collect();
        arranged.skipped |= boxes.len() < count;
        if boxes.len() < 3 {
            continue;
        }
        distributed = true;
        boxes.sort_by(|a, b| (a.1 + a.2 * 0.5).total_cmp(&(b.1 + b.2 * 0.5)));
        let (first, last) = (boxes[0].1, boxes[boxes.len() - 1].1 + boxes[boxes.len() - 1].2);
        let gap = (last - first - boxes.iter().map(|row| row.2).sum::<f64>()) / (boxes.len() - 1) as f64;
        let mut cursor = first;
        for (unit, start, length) in boxes {
            let delta = cursor - start;
            arranged.mutations.extend(unit.iter().filter_map(|frame| shift(page, frame, if axis == 0 { delta } else { 0.0 }, if axis == 1 { delta } else { 0.0 })));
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
