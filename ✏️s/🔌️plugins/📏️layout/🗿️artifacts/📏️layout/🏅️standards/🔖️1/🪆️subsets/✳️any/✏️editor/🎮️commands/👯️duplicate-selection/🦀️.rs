//! 👯️ `duplicateSelection` — copies the selected frames onto the top of their page and selects the copies; repeating it repeats the offset of the last copy.

use crate::modes::edit::windows::blueprint::transient::LayoutDuplicateRun;
use crate::selection_scope::{entered_group, movable, selected_by_page, Arranged};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::Fault;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::Frame;
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use semio_s_artifact_layout_layout_model::groups::copied_groups;
use semio_s_artifact_layout_layout_mutations_frames::create_frame::CreateFrame;
use semio_s_artifact_layout_layout_mutations_frames::group_frames::GroupFrames;
use semio_s_artifact_layout_layout_mutations_frames::add_group_frames::AddGroupFrames;

pub use crate::selection_scope::needs_selection as handle;

/// ↘️ How far the first copy lands from its source, on both axes.
pub const OFFSET: f64 = 12.0;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "duplicate-selection")]
pub struct DuplicateSelection {}

/// 🪪️ `frame` as a new frame `id`, moved by `offset` and threading into `thread`.
pub fn copy_of(frame: &Frame, new_id: &str, offset: (f64, f64), thread: Option<String>) -> Frame {
    let mut copy = frame.clone();
    match &mut copy {
        Frame::Rect { id, bounds, .. } | Frame::Image { id, bounds, .. } | Frame::Card { id, bounds, .. } => {
            (*id, bounds.x, bounds.y) = (new_id.to_string(), bounds.x + offset.0, bounds.y + offset.1);
        }
        Frame::Text { id, bounds, thread_next, .. } => {
            (*id, bounds.x, bounds.y, *thread_next) = (new_id.to_string(), bounds.x + offset.0, bounds.y + offset.1, thread);
        }
    }
    copy
}

/// ↘️ The offset between the first source and its copy when the selection is still the last run's copies, else [`OFFSET`].
fn repeated_offset(document: &LayoutSnapshot, selected: &[String], last: Option<&LayoutDuplicateRun>) -> (f64, f64) {
    let bounds = |id: &String| document.pages.iter().flat_map(|page| page.frames.iter()).find(|frame| frame.id() == id).map(|frame| frame.bounds());
    last.filter(|run| run.copies.len() == selected.len() && run.copies.iter().all(|id| selected.contains(id)))
        .and_then(|run| Some((bounds(run.sources.first()?)?, bounds(run.copies.first()?)?)))
        .map_or((OFFSET, OFFSET), |(source, copy)| (copy.x - source.x, copy.y - source.y))
}

/// 👯️ One `create-frame` per copy, thread targets first; a thread that leaves the selection is cut on the copy.
pub fn apply(document: &LayoutSnapshot, selected: &[String], last: Option<&LayoutDuplicateRun>, mint: impl Fn(&str) -> Result<String, Fault>) -> Result<(Arranged, LayoutDuplicateRun), Fault> {
    let offset = repeated_offset(document, selected, last);
    let mut arranged = Arranged::default();
    let mut run = LayoutDuplicateRun::default();
    for (page, frames) in selected_by_page(document, selected)? {
        let mut pending: Vec<&Frame> = frames.iter().filter(|frame| movable(document, page, frame)).copied().collect();
        arranged.skipped |= pending.len() < frames.len();
        let copies = pending.iter().map(|frame| Ok((frame.id().to_string(), mint(frame.id())?))).collect::<Result<Vec<_>, Fault>>()?;
        let copy_id = |source: &str| copies.iter().find(|pair| pair.0 == source).map(|pair| pair.1.clone());
        for (source, copy) in &copies {
            run.sources.push(source.clone());
            run.copies.push(copy.clone());
        }
        while !pending.is_empty() {
            let waits = |frame: &&Frame| matches!(frame, Frame::Text { thread_next: Some(next), .. } if pending.iter().any(|held| held.id() == next));
            let at = pending.iter().position(|frame| !waits(frame)).unwrap_or(0);
            let frame = pending.remove(at);
            let thread = match frame {
                Frame::Text { thread_next: Some(next), .. } => copy_id(next),
                _ => None,
            };
            let Some(id) = copy_id(frame.id()) else { continue };
            arranged.mutations.push(LayoutMutation::CreateFrame(CreateFrame { page_id: page.id.clone(), frame: copy_of(frame, &id, offset, thread), index: None, layer_id: Some(frame.layer_id().to_string()) }));
        }
        let ids: Vec<String> = frames.iter().map(|frame| frame.id().to_string()).collect();
        let container = entered_group(page, &ids);
        if let Some(container) = container.filter(|_| !copies.is_empty()) {
            arranged.mutations.push(LayoutMutation::AddGroupFrames(AddGroupFrames { page_id: page.id.clone(), id: container.to_string(), targets: copies.iter().map(|pair| pair.1.clone()).collect() }));
        }
        for (group, targets) in copied_groups(&page.groups, &page.frames, &copies) {
            let id = mint(&format!("{}:{}", group.id, targets[0]))?;
            arranged.mutations.push(LayoutMutation::GroupFrames(GroupFrames { page_id: page.id.clone(), id, name: group.name.clone(), parent_id: container.map(str::to_string), targets }));
        }
    }
    arranged.select = run.copies.clone();
    Ok((arranged, run))
}
