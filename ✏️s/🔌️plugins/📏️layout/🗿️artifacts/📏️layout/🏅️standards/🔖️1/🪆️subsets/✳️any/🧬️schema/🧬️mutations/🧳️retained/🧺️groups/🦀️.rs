//! 🧺️ Retained group preparation: every decision, diff and inverse is one turn over the allocation-free group rules, quoting exactly the bytes it allocates.

use crate::LayoutMutation;
use semio_s_artifact_layout_layout_diff::{LayoutDiff, LayoutPagesDelta, LayoutPagesModification, PagePatch};
use semio_s_artifact_layout_layout_model::{groups::{self, GroupChange}, snapshot::LayoutSnapshot, Frame, FrameGroup, Page};
use std::mem::size_of;

/// 🎛️ The group change a group mutation authors, with the id of its page.
pub fn change(m: &LayoutMutation) -> Option<(&str, GroupChange<'_>)> {
    match m {
        LayoutMutation::GroupFrames(p) => Some((&p.page_id, p.change())),
        LayoutMutation::UngroupFrames(p) => Some((&p.page_id, p.change())),
        LayoutMutation::RenameGroup(p) => Some((&p.page_id, p.change())),
        LayoutMutation::SetPageGroups(p) => Some((&p.page_id, p.change())),
        LayoutMutation::AddGroupFrames(p) => Some((&p.page_id, p.change())),
        _ => None,
    }
}

/// 🗑️ The page and frame of a delete that takes a frame out of a group.
pub fn grouped_delete<'a>(m: &'a LayoutMutation, b: &'a LayoutSnapshot) -> Option<(&'a Page, &'a str)> {
    let LayoutMutation::DeleteFrame(p) = m else { return None };
    let page = b.pages.iter().find(|page| page.id == p.page_id)?;
    groups::direct_group(&page.groups, &p.frame_id).map(|_| (page, p.frame_id.as_str()))
}

fn page<'a>(b: &'a LayoutSnapshot, id: &str) -> Option<&'a Page> {
    b.pages.iter().find(|page| page.id == id)
}

/// ⚖️ Whether an admitted change is a no-op, or the code of its refusal.
pub fn verdict(m: &LayoutMutation, b: &LayoutSnapshot) -> Result<bool, &'static str> {
    let (page_id, change) = change(m).ok_or("mutation.target-mismatch")?;
    let page = page(b, page_id).ok_or("mutation.target-missing")?;
    match change.refusal(&page.groups, &page.frames) {
        Some((code, _)) => Err(code),
        None => Ok(change.unchanged(&page.groups)),
    }
}

/// 🧮️ The bytes [`diff`] allocates.
pub fn diff_bytes(m: &LayoutMutation, b: &LayoutSnapshot) -> usize {
    let Some((page_id, change)) = change(m) else { return 0 };
    let Some(page) = page(b, page_id) else { return 0 };
    size_of::<LayoutPagesModification>() + page.id.len() + change.bytes(&page.groups, &page.frames)
}

/// 🔺️ The page patch carrying the groups an admitted change leaves.
pub fn diff(m: &LayoutMutation, b: &LayoutSnapshot) -> Option<LayoutDiff> {
    let (page_id, change) = change(m)?;
    let page = page(b, page_id)?;
    let mut modified = Vec::with_capacity(1);
    modified.push(LayoutPagesModification { id: page.id.clone(), patch: PagePatch { groups: Some(change.built(&page.groups, &page.frames)), ..Default::default() } });
    Some(LayoutDiff { pages: Some(LayoutPagesDelta { modified, ..Default::default() }), ..Default::default() })
}

/// 🧮️ The bytes [`ungroup_deleted`] allocates.
pub fn delete_bytes(page: &Page, frame_id: &str) -> usize {
    GroupChange::Without { frame_id }.bytes(&page.groups, &page.frames)
}

/// ➖️ Adds the groups left behind to the diff of an admitted grouped delete.
pub fn ungroup_deleted(diff: &mut LayoutDiff, page: &Page, frame_id: &str) -> Option<()> {
    let row = diff.pages.as_mut()?.modified.first_mut()?;
    row.patch.groups = Some(GroupChange::Without { frame_id }.built(&page.groups, &page.frames));
    Some(())
}

fn next_member<'a>(groups: &[FrameGroup], frames: &'a [Frame], id: &str, after: Option<&str>) -> Option<&'a str> {
    frames.iter().map(Frame::id).filter(|frame| after.is_none_or(|after| *frame > after) && groups::holds_frame(groups, id, frame)).min()
}

fn member_count(groups: &[FrameGroup], frames: &[Frame], id: &str) -> (usize, usize) {
    let (mut count, mut bytes, mut last) = (0, 0, None);
    while let Some(frame) = next_member(groups, frames, id, last) {
        count += 1;
        bytes += size_of::<String>() + frame.len();
        last = Some(frame);
    }
    (count, bytes)
}

/// 🧮️ The bytes [`inverse`] allocates.
pub fn inverse_bytes(m: &LayoutMutation, b: &LayoutSnapshot) -> usize {
    let Some(page) = change(m).and_then(|(page_id, _)| page(b, page_id)) else { return 0 };
    size_of::<LayoutMutation>() + page.id.len() + match m {
        LayoutMutation::GroupFrames(p) => p.id.len(),
        LayoutMutation::UngroupFrames(p) => groups::group(&page.groups, &p.id).map_or(0, |held| held.id.len() + held.name.len() + held.parent_id.as_ref().map_or(0, String::len) + member_count(&page.groups, &page.frames, &held.id).1),
        LayoutMutation::RenameGroup(p) => p.id.len() + groups::group(&page.groups, &p.id).map_or(0, |held| held.name.len()),
        LayoutMutation::SetPageGroups(_) | LayoutMutation::AddGroupFrames(_) => groups::copy_bytes(&page.groups),
        _ => 0,
    }
}

/// ↩️ The one inverse row of an admitted group mutation.
pub fn inverse(m: &LayoutMutation, b: &LayoutSnapshot) -> Option<Vec<LayoutMutation>> {
    let page = page(b, change(m)?.0)?;
    let row = match m {
        LayoutMutation::GroupFrames(p) => LayoutMutation::UngroupFrames(crate::ungroup_frames::UngroupFrames { page_id: page.id.clone(), id: p.id.clone() }),
        LayoutMutation::UngroupFrames(p) => {
            let held = groups::group(&page.groups, &p.id)?;
            let mut targets = Vec::with_capacity(member_count(&page.groups, &page.frames, &held.id).0);
            let mut last = None;
            while let Some(frame) = next_member(&page.groups, &page.frames, &held.id, last) {
                targets.push(frame.to_owned());
                last = Some(frame);
            }
            LayoutMutation::GroupFrames(crate::group_frames::GroupFrames { page_id: page.id.clone(), id: held.id.clone(), name: held.name.clone(), parent_id: held.parent_id.clone(), targets })
        }
        LayoutMutation::RenameGroup(p) => LayoutMutation::RenameGroup(crate::rename_group::RenameGroup { page_id: page.id.clone(), id: p.id.clone(), name: groups::group(&page.groups, &p.id)?.name.clone() }),
        LayoutMutation::SetPageGroups(_) | LayoutMutation::AddGroupFrames(_) => LayoutMutation::SetPageGroups(crate::set_page_groups::SetPageGroups { page_id: page.id.clone(), groups: page.groups.clone() }),
        _ => return None,
    };
    let mut rows = Vec::with_capacity(1);
    rows.push(row);
    Some(rows)
}

/// 🧮️ The bytes the restoring row of a grouped delete allocates.
pub fn restore_bytes(page: &Page) -> usize {
    page.id.len() + groups::copy_bytes(&page.groups)
}

/// ➕️ Puts the groups' restoring row ahead of the frame's own inverse, into the slot reserved for it.
pub fn restore_groups(rows: &mut Vec<LayoutMutation>, page: &Page) {
    rows.insert(0, LayoutMutation::SetPageGroups(crate::set_page_groups::SetPageGroups { page_id: page.id.clone(), groups: page.groups.clone() }));
}
