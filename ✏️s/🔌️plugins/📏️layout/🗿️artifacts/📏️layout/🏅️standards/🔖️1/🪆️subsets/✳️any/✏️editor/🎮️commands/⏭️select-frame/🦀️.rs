//! ⏭️ `selectNextFrame` and `selectPreviousFrame` — walk the frames of the shown page in reading order, so frames are selectable without a pointer.

use crate::faults::{NOTHING_SELECTABLE, PAGE_UNKNOWN};
use crate::modes::edit::windows::zoom::frame_extent;
use crate::selection_scope::{clicked_unit, movable, Arranged};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::Fault;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::Page;

pub use crate::selection_scope::needs_selection as handle;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "select-next-frame")]
pub struct SelectNextFrame {}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "select-previous-frame")]
pub struct SelectPreviousFrame {}

/// 📖️ The unlocked, visible frames of `page`, top to bottom and then left to right by their visual bounding boxes.
pub fn reading_order<'a>(document: &LayoutSnapshot, page: &'a Page) -> Vec<&'a str> {
    let mut frames: Vec<_> = page.frames.iter().filter(|frame| movable(document, page, frame)).map(|frame| (frame_extent(frame.bounds()), frame.id())).collect();
    frames.sort_by(|a, b| a.0[1].total_cmp(&b.0[1]).then(a.0[0].total_cmp(&b.0[0])));
    frames.into_iter().map(|(_, id)| id).collect()
}

/// ⏭️ Selects the frame after (or before) the selection on the named page, wrapping around; without a selection the first (or last) one.
pub fn step(document: &LayoutSnapshot, selected: &[String], page_id: &str, forward: bool) -> Result<Arranged, Fault> {
    let page = document.pages.iter().find(|page| page.id == page_id).or_else(|| document.pages.first()).ok_or_else(|| PAGE_UNKNOWN.fault())?;
    let mut order: Vec<Vec<String>> = Vec::new();
    for id in reading_order(document, page) {
        if !order.iter().any(|unit| unit.iter().any(|member| member == id)) {
            order.push(clicked_unit(page, id, selected));
        }
    }
    let count = order.len();
    if count == 0 {
        return Err(NOTHING_SELECTABLE.fault());
    }
    let mut held = order.iter().enumerate().filter(|(_, unit)| unit.iter().any(|id| selected.contains(id))).map(|(at, _)| at);
    let next = if forward { held.last().map_or(0, |at| (at + 1) % count) } else { held.next().map_or(count - 1, |at| (at + count - 1) % count) };
    Ok(Arranged { select: order.swap_remove(next), ..Default::default() })
}
