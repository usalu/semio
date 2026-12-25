//! 🧺️ What a selection command acts on and what it yields: the selected frames per page, which of them may move, and one emit that is one undo step.

use crate::config::{LayoutConfig, LayoutConfigMutation};
use crate::faults::SELECTION_REQUIRED;
use semio_framework::kernel::Effect;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::groups::{holds_frame, outer_group};
use semio_s_artifact_layout_layout_model::{frame_edits_blocked, Frame, Page};
use semio_s_artifact_layout_layout_mutations::LayoutMutation;

/// 📦️ The outcome of one arrangement: its mutations, the frames to select afterwards and whether a locked or hidden frame was left out.
#[derive(Clone, Debug, Default)]
pub struct Arranged {
    pub mutations: Vec<LayoutMutation>,
    pub select: Vec<String>,
    pub skipped: bool,
}

impl Arranged {
    /// 📤️ The emit: every mutation in one transaction, the new selection and `notice` when something was left out.
    pub fn emit(self, notice: Option<&str>) -> Emit<LayoutMutation, LayoutConfigMutation> {
        let mut effects = Vec::new();
        if !self.select.is_empty() {
            effects.push(crate::layout_select_effect(&self.select, "replace"));
        }
        if let (true, Some(notice)) = (self.skipped, notice) {
            effects.push(Effect::Notify { message: notice.to_string() });
        }
        Emit { artifact_mutations: self.mutations, effects, ..Default::default() }
    }
}

/// 🙈️ Whether the frame or its layer is switched invisible.
pub fn hidden(page: &Page, frame: &Frame) -> bool {
    !frame.visible() || page.layers.iter().any(|layer| layer.id == frame.layer_id() && !layer.visible)
}

/// ✋️ Whether an arrangement may move or copy the frame.
pub fn movable(document: &LayoutSnapshot, page: &Page, frame: &Frame) -> bool {
    !hidden(page, frame) && !frame_edits_blocked(document, page, frame)
}

/// 📄️ The selected frames of every page in paint order; refused when no selected id names a page frame.
pub fn selected_by_page<'a>(document: &'a LayoutSnapshot, selected: &[String]) -> Result<Vec<(&'a Page, Vec<&'a Frame>)>, Fault> {
    let pages: Vec<_> = document
        .pages
        .iter()
        .filter_map(|page| {
            let frames: Vec<_> = page.frames.iter().filter(|frame| selected.iter().any(|id| id == frame.id())).collect();
            (!frames.is_empty()).then_some((page, frames))
        })
        .collect();
    if pages.is_empty() {
        return Err(SELECTION_REQUIRED.fault());
    }
    Ok(pages)
}

/// 👥️ The frames of the group, nested groups included, in paint order.
pub fn group_members(page: &Page, group_id: &str) -> Vec<String> {
    page.frames.iter().filter(|frame| holds_frame(&page.groups, group_id, frame.id())).map(|frame| frame.id().to_string()).collect()
}

/// 🚪️ The group the selection has entered: the smallest one holding every selected frame without being wholly selected.
pub fn entered_group<'a>(page: &'a Page, selected: &[String]) -> Option<&'a str> {
    if selected.is_empty() {
        return None;
    }
    page.groups
        .iter()
        .filter(|group| selected.iter().all(|id| holds_frame(&page.groups, &group.id, id)))
        .map(|group| (group_members(page, &group.id), group.id.as_str()))
        .filter(|(members, _)| members.iter().any(|member| !selected.contains(member)))
        .min_by_key(|(members, _)| members.len())
        .map(|(_, id)| id)
}

/// 🧱️ What the frame stands for inside `container`: the frames of its outermost group there, or the frame itself.
pub fn unit_of(page: &Page, frame_id: &str, container: Option<&str>) -> Vec<String> {
    match outer_group(&page.groups, frame_id, container) {
        Some(group_id) => group_members(page, group_id),
        None => vec![frame_id.to_string()],
    }
}

/// 🧺️ The hit frames widened to whole groups inside `container`, each frame once.
pub fn whole_units(page: &Page, hits: &[String], container: Option<&str>) -> Vec<String> {
    let mut selected: Vec<String> = Vec::new();
    for hit in hits {
        if !selected.contains(hit) {
            selected.extend(unit_of(page, hit, container));
        }
    }
    selected
}

/// 🎯️ What a click on `hit` selects: its unit inside the entered group, or its outermost group once the click leaves it.
pub fn clicked_unit(page: &Page, hit: &str, selected: &[String]) -> Vec<String> {
    let container = entered_group(page, selected).filter(|group_id| holds_frame(&page.groups, group_id, hit));
    unit_of(page, hit, container)
}

/// 🚪️ What a double click selects: one level into the wholly selected group under it. `None` when there is no level left.
pub fn entering(page: &Page, hit: &str, selected: &[String]) -> Option<Vec<String>> {
    if !selected.iter().any(|id| id == hit) {
        return None;
    }
    let mut container = entered_group(page, selected);
    while let Some(group_id) = outer_group(&page.groups, hit, container) {
        let members = group_members(page, group_id);
        if members.len() != selected.len() || !members.iter().all(|member| selected.contains(member)) {
            return None;
        }
        container = Some(group_id);
        let inner = unit_of(page, hit, container);
        if inner.len() < selected.len() {
            return Some(inner);
        }
    }
    None
}

/// 🕹️ The dispatch of a selection command that reached no selection.
pub fn needs_selection<T>(_payload: &T, _doc: &ArtifactView<'_, LayoutSnapshot>, _cfg: &ConfigView<'_, LayoutConfig>) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> {
    Err(SELECTION_REQUIRED.fault())
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
pub(crate) mod tests;
