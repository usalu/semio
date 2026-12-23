//! 🔗️ Incremental dependency discovery over original paged Clipboard selections.
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::ValueError;
use semio_s_artifact_layout_layout_clipboard_core::admit_scan_turn;
use semio_s_artifact_layout_layout_model::{Frame, snapshot::LayoutSnapshot};
use crate::selection::PagedSelection;

/// 🔖️ Identifies a source frame containing a Clipboard dependency without cloning it.
#[derive(Clone, Copy, semio_framework_value::RetireOwned)]
pub enum ReferenceStep { Frame(usize), Story(usize), Link(usize), Complete }

/// 🧭️ Walks selected original frames while retaining no document borrow across turns.
#[derive(Default, semio_framework_value::RetireOwned)]
pub struct PagedReferences {
    page: Option<usize>,
    expected: Option<usize>,
    position: usize,
    current: Option<usize>,
    pending: Option<ReferenceStep>,
    complete: bool,
}

impl PagedReferences {
    /// ⏭️ Resolves at most one original index or publishes one dependency per funded turn.
    pub fn step(&mut self, document: &LayoutSnapshot, selection: &PagedSelection, cx: &mut StepContext<'_>) -> Result<Option<ReferenceStep>, OriginalTurnFailure> {
        if !selection.complete() { return Err(ValueError::invariant("Clipboard dependency selection is incomplete").into()); }
        if cx.should_yield() || cx.is_cancelled() { return Ok(None); }
        let page_index = selection.page().ok_or_else(|| ValueError::invariant("Clipboard dependency page is absent"))?;
        let count = selection.len();
        let bytes = 2 * std::mem::size_of::<Option<usize>>() + 2 * std::mem::size_of::<usize>() + 2 * std::mem::size_of::<Option<ReferenceStep>>() + std::mem::size_of::<bool>();
        if self.expected.is_none() {
            if !admit_scan_turn(cx, "clipboard-reference-start", bytes)? { return Ok(None); }
            self.page = Some(page_index); self.expected = Some(count); return Ok(None);
        }
        if self.page != Some(page_index) || self.expected != Some(count) { return Err(ValueError::invariant("Clipboard dependency source changed").into()); }
        if self.complete {
            if !admit_scan_turn(cx, "clipboard-reference-complete", bytes)? { return Ok(None); }
            return Ok(Some(ReferenceStep::Complete));
        }
        if self.pending.is_some() {
            if !admit_scan_turn(cx, "clipboard-reference-publish", bytes)? { return Ok(None); }
            return Ok(self.pending.take());
        }
        if self.position == count {
            if !admit_scan_turn(cx, "clipboard-reference-complete", bytes)? { return Ok(None); }
            self.complete = true; return Ok(Some(ReferenceStep::Complete));
        }
        if self.current.is_none() { selection.read(self.position, &mut self.current, cx)?; return Ok(None); }
        let index = self.current.unwrap();
        let frame = document.pages.get(page_index).and_then(|page| page.frames.get(index)).ok_or_else(|| ValueError::invariant("Clipboard dependency frame disappeared"))?;
        if !admit_scan_turn(cx, "clipboard-reference-frame", bytes)? { return Ok(None); }
        self.current = None; self.position += 1;
        self.pending = match frame { Frame::Text { .. } => Some(ReferenceStep::Story(index)), Frame::Image { .. } | Frame::Card { link_id: Some(_), .. } => Some(ReferenceStep::Link(index)), _ => None };
        Ok(Some(ReferenceStep::Frame(index)))
    }
}

#[cfg(test)]
#[path = "🧪️references.rs"]
mod tests;
