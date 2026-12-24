//! 🧺️ What a selection command acts on and what it yields: the selected frames per page, which of them may move, and one emit that is one undo step.

use crate::config::{LayoutConfig, LayoutConfigMutation};
use crate::faults::SELECTION_REQUIRED;
use semio_framework::kernel::Effect;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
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

/// 🕹️ The dispatch of a selection command that reached no selection.
pub fn needs_selection<T>(_payload: &T, _doc: &ArtifactView<'_, LayoutSnapshot>, _cfg: &ConfigView<'_, LayoutConfig>) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> {
    Err(SELECTION_REQUIRED.fault())
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
pub(crate) mod tests;
