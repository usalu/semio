//! ✂️ Original funded staging of the exact selected Cut mutations.
#[path = "../📇️index/🦀️.rs"]
mod index;
#[path = "✂️paged-cut.rs"]
pub mod paged_cut;
#[path = "🧵️frame-job.rs"]
pub mod frame_job;
#[path = "🖼️frame-section.rs"]
mod frame_section;
#[path = "🖼️frame-row.rs"]
pub mod frame_row;
#[path = "🔗️references.rs"]
pub mod references;
#[path = "🧭️selection.rs"]
pub mod selection;
#[path = "📥️input.rs"]
pub mod input;
#[path = "🪪️source.rs"]
pub mod source;
#[path = "📥️pipeline.rs"]
pub mod pipeline;
#[path = "🏭️factory.rs"]
pub mod factory;
#[path = "🧯️failure.rs"]
pub mod failure;

use semio_framework_job::{InteractiveJobCloseStep, OriginalConstructionAdmission, OriginalConstructionDemand, OriginalConstructionStatus, OriginalTurnFailure, StepContext, admit_original_construction_resumable_step, close_original_effect_step};
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::RetainedCloneClose};
use semio_s_artifact_layout_layout_clipboard_core::admit_scan_turn;
#[path = "📝️text.rs"]
mod text;
use text::ChunkedText;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use semio_s_artifact_layout_layout_mutations_frames::delete_frame::DeleteFrame;

/// ✂️ Retains the exact Cut mutations until atomic publication or paid cancellation.
#[derive(Default)]
pub struct CutStage {
    mutations: Option<Vec<LayoutMutation>>,
    admission: OriginalConstructionAdmission,
    retirement: RetainedCloneClose,
    remaining: Option<(Option<Vec<LayoutMutation>>, Option<String>, Option<String>)>,
    page_text: ChunkedText,
    frame_text: ChunkedText,
    page_id: Option<String>,
    frame_id: Option<String>,
    index: usize,
    expected: Option<usize>,
    allocation_ready: bool,
    page_closing: bool,
    frame_closing: bool,
    page_credit: bool,
    frame_credit: bool,
    taken: bool,
    closing: bool,
}

impl CutStage {
    fn allocate(&mut self, count: usize, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if count == 0 || count > semio_s_artifact_layout_layout_clipboard_core::MAX_ITEMS { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "Clipboard Cut selection exceeds capacity").into()); }
        let capacity_bytes = count.checked_mul(std::mem::size_of::<LayoutMutation>()).ok_or_else(|| ValueError::invariant("Clipboard Cut allocation overflow"))?;
        let demand = OriginalConstructionDemand { items: 1, copy_bytes: std::mem::size_of::<Vec<LayoutMutation>>(), capacity_bytes, release_bytes: 0, depth: 1 };
        let status = admit_original_construction_resumable_step(cx, &mut self.mutations, &mut self.admission, demand, 1, |_, actual| {
            let mut rows = Vec::<LayoutMutation>::new();
            let result = rows.try_reserve_exact(count).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "Clipboard Cut backing refused")).and_then(|()| {
                let capacity = rows.capacity().checked_mul(std::mem::size_of::<LayoutMutation>()).ok_or_else(|| ValueError::invariant("Clipboard Cut backing overflow"))?;
                *actual = Some(capacity);
                Ok((rows, RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<Vec<LayoutMutation>>(), retained_capacity_bytes: capacity, ..Default::default() }))
            });
            RetainedWorkOutcome { result, work: 1 }
        })?;
        match status {
            OriginalConstructionStatus::Ready => Ok(true),
            OriginalConstructionStatus::Pending => Ok(false),
            OriginalConstructionStatus::Failed => Err(ValueError::invariant("Clipboard Cut allocation failed; causes remain retained").into()),
        }
    }

    /// 🧱️ Stages one bounded part of the selected Cut.
    pub fn step(&mut self, document: &LayoutSnapshot, page_index: usize, selected: &[usize], cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.step_current(document, page_index, selected.len(), selected.get(self.index).copied(), cx)
    }

    fn step_current(&mut self, document: &LayoutSnapshot, page_index: usize, count: usize, frame_index: Option<usize>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.closing || self.taken { return Err(ValueError::invariant("Clipboard Cut stage is closed").into()); }
        if cx.should_yield() || cx.is_cancelled() { return Ok(false); }
        if self.expected.is_none() {
            if count == 0 || count > semio_s_artifact_layout_layout_clipboard_core::MAX_ITEMS { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "Clipboard Cut selection exceeds capacity").into()); }
            if !admit_scan_turn(cx, "clipboard-cut-count", std::mem::size_of::<Option<usize>>() + std::mem::size_of::<bool>())? { return Ok(false); }
            self.expected = Some(count); return Ok(false);
        }
        if self.expected != Some(count) { return Err(ValueError::invariant("Clipboard Cut selection changed").into()); }
        if !self.allocation_ready { if self.allocate(count, cx)? { self.allocation_ready = true; } return Ok(false); }
        if self.index == count { return Ok(true); }
        let page = document.pages.get(page_index).ok_or_else(|| ValueError::invariant("Clipboard Cut page disappeared"))?;
        let frame = page.frames.get(frame_index.ok_or_else(|| ValueError::invariant("Clipboard Cut frame index is absent"))?).ok_or_else(|| ValueError::invariant("Clipboard Cut frame disappeared"))?;
        if self.page_id.is_none() {
            if !self.page_credit {
                if !admit_scan_turn(cx, "clipboard-cut-page-owner", 2 * std::mem::size_of::<bool>())? { return Ok(false); }
                self.page_credit = true; return Ok(false);
            }
            if self.page_text.take_step(&page.id, &mut self.page_id, cx)? { self.page_closing = true; self.page_credit = false; self.page_text.begin_close(); }
            return Ok(false);
        }
        if self.page_closing {
            if !self.page_text.terminal_is_empty() { self.page_text.close_step(&page.id, cx)?; return Ok(false); }
            if self.page_text.terminal_is_empty() {
                if !admit_scan_turn(cx, "clipboard-cut-page-reset", std::mem::size_of::<ChunkedText>() + std::mem::size_of::<bool>())? { return Ok(false); }
                self.page_text = ChunkedText::default(); self.page_closing = false;
            }
            return Ok(false);
        }
        if self.frame_id.is_none() {
            if !self.frame_credit {
                if !admit_scan_turn(cx, "clipboard-cut-frame-owner", 2 * std::mem::size_of::<bool>())? { return Ok(false); }
                self.frame_credit = true; return Ok(false);
            }
            if self.frame_text.take_step(frame.id(), &mut self.frame_id, cx)? { self.frame_closing = true; self.frame_credit = false; self.frame_text.begin_close(); }
            return Ok(false);
        }
        if self.frame_closing {
            if !self.frame_text.terminal_is_empty() { self.frame_text.close_step(frame.id(), cx)?; return Ok(false); }
            if self.frame_text.terminal_is_empty() {
                if !admit_scan_turn(cx, "clipboard-cut-frame-reset", std::mem::size_of::<ChunkedText>() + std::mem::size_of::<bool>())? { return Ok(false); }
                self.frame_text = ChunkedText::default(); self.frame_closing = false;
            }
            return Ok(false);
        }
        let bytes = std::mem::size_of::<LayoutMutation>() + 2 * std::mem::size_of::<Option<String>>() + std::mem::size_of::<usize>();
        if !admit_scan_turn(cx, "clipboard-cut-mutation", bytes)? { return Ok(false); }
        self.mutations.as_mut().expect("settled Cut backing").push(LayoutMutation::DeleteFrame(DeleteFrame { page_id: self.page_id.take().expect("funded page identifier"), frame_id: self.frame_id.take().expect("funded frame identifier") }));
        self.index += 1;
        Ok(false)
    }

    /// 📤️ Transfers a complete mutation batch into an empty emission.
    pub fn transfer(&mut self, output: &mut Vec<LayoutMutation>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.closing || self.taken || self.expected != Some(self.index) || !output.is_empty() || output.capacity() != 0 || self.page_id.is_some() || self.frame_id.is_some() { return Err(ValueError::invariant("Clipboard Cut transfer is invalid").into()); }
        if !admit_scan_turn(cx, "clipboard-cut-transfer", 2 * std::mem::size_of::<Vec<LayoutMutation>>() + std::mem::size_of::<bool>())? { return Ok(false); }
        *output = self.mutations.take().ok_or_else(|| ValueError::invariant("Clipboard Cut backing is absent"))?;
        self.taken = true;
        Ok(true)
    }

    /// ♻️ Begins paid retirement of all retained Cut owners.
    pub fn begin_close(&mut self) { self.closing = true; self.page_text.begin_close(); self.frame_text.begin_close(); }

    /// 📏️ Quotes the next retirement frontier.
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.admission.terminal_is_empty() { return Ok(self.admission.close_demand()); }
        if !self.page_text.terminal_is_empty() { return self.page_text.close_demand(body); }
        if !self.frame_text.terminal_is_empty() { return self.frame_text.close_demand(body); }
        if self.remaining.is_none() && (self.mutations.is_some() || self.page_id.is_some() || self.frame_id.is_some()) { return Ok(RetirementDemand { copy_bytes: std::mem::size_of::<(Option<Vec<LayoutMutation>>, Option<String>, Option<String>)>(), depth: 1, ..Default::default() }); }
        self.retirement.next_owner_demands::<(Option<Vec<LayoutMutation>>, Option<String>, Option<String>)>(self.remaining.is_some(), &None, body)
    }

    /// 🧹️ Retires one frontier while retaining original source authority.
    pub fn close_step(&mut self, document: &LayoutSnapshot, page_index: usize, selected: &[usize], cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        self.close_current(document, page_index, selected.len(), selected.get(self.index).copied(), cx)
    }

    fn close_current(&mut self, document: &LayoutSnapshot, page_index: usize, count: usize, frame_index: Option<usize>, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if !self.closing { return Ok(InteractiveJobCloseStep::Blocked); }
        if self.admission.pending_recovery().is_some() {
            let before = cx.retained_progress();
            self.allocate(count, cx)?;
            let after = cx.retained_progress();
            return Ok(InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress { copied_items: after.copied_items - before.copied_items, copied_bytes: after.copied_bytes - before.copied_bytes, retained_capacity_bytes: after.retained_capacity_bytes - before.retained_capacity_bytes, released_bytes: after.released_bytes - before.released_bytes } });
        }
        if !self.admission.terminal_is_empty() { let step = self.admission.retire_step(cx)?; return Ok(InteractiveJobCloseStep::Pending { progress: step.progress() }); }
        let page = document.pages.get(page_index);
        if !self.page_text.terminal_is_empty() { let step = self.page_text.close_step(page.map_or("", |page| page.id.as_str()), cx)?; return Ok(InteractiveJobCloseStep::Pending { progress: step.progress() }); }
        if !self.frame_text.terminal_is_empty() {
            let frame = page.and_then(|page| frame_index.and_then(|index| page.frames.get(index)));
            let step = self.frame_text.close_step(frame.map_or("", |frame| frame.id()), cx)?; return Ok(InteractiveJobCloseStep::Pending { progress: step.progress() });
        }
        if self.remaining.is_none() && (self.mutations.is_some() || self.page_id.is_some() || self.frame_id.is_some()) {
            let bytes = std::mem::size_of::<(Option<Vec<LayoutMutation>>, Option<String>, Option<String>)>();
            let grant = cx.retained_grant();
            if cx.retirement_should_yield() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes { return Ok(InteractiveJobCloseStep::Blocked); }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
            cx.consume_fuel(1);
            self.remaining = Some((self.mutations.take(), self.page_id.take(), self.frame_id.take()));
            return Ok(InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() } });
        }
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.close_demand(body)?;
        let step = close_original_effect_step(cx, demand, |effect| {
            if self.retirement.is_empty() {
                let turn = self.retirement.begin_granted(&mut self.remaining, effect);
                RetainedWorkPoll::Complete(RetainedWorkOutcome { work: turn.work, result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into) })
            } else { self.retirement.step_granted(body, effect) }
        })?;
        Ok(if self.terminal_is_empty() { InteractiveJobCloseStep::Complete { progress: step.progress() } } else { InteractiveJobCloseStep::Pending { progress: step.progress() } })
    }

    /// ✅️ Reports whether all Cut owners have retired.
    pub fn terminal_is_empty(&self) -> bool {
        self.closing && self.admission.terminal_is_empty() && self.page_text.terminal_is_empty() && self.frame_text.terminal_is_empty() && self.remaining.is_none() && self.mutations.is_none() && self.page_id.is_none() && self.frame_id.is_none() && self.retirement.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_job::{default_now_us, Generation, OperationId, OriginalJobFixtureCaller};
    use semio_framework_value::{RetainedCloneGrant, retirement::controlled::ControlledRetirement};

    const GRANT: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 4096, maximum_capacity_bytes: 1024 * 1024, maximum_release_bytes: 1024 * 1024, maximum_depth: 64 };
    const STOCK: RetainedCloneGrant = RetainedCloneGrant { maximum_items: usize::MAX / 4, maximum_copy_bytes: usize::MAX / 4, maximum_capacity_bytes: usize::MAX / 4, maximum_release_bytes: usize::MAX / 4, maximum_depth: 128 };

    #[test]
    fn cut_stages_exact_source_frames_and_retires() {
        let document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
        let selected = [0usize, 2];
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(733), Generation(1), STOCK, default_now_us, u64::MAX, u64::MAX);
        let mut cut = CutStage::default();
        for _ in 0..10000 { if caller.turn(GRANT, |cx| cut.step(&document, 0, &selected, cx)).unwrap() { break; } }
        assert_eq!(cut.index, selected.len());
        let mut output = Vec::new();
        for _ in 0..128 { if caller.turn(GRANT, |cx| cut.transfer(&mut output, cx)).unwrap() { break; } }
        assert_eq!(output.len(), selected.len());
        for (mutation, index) in output.iter().zip(selected) {
            let LayoutMutation::DeleteFrame(row) = mutation else { panic!("Cut must delete a frame") };
            assert_eq!(row.page_id, document.pages[0].id);
            assert_eq!(row.frame_id, document.pages[0].frames[index].id());
        }
        cut.begin_close();
        for _ in 0..10000 { if cut.terminal_is_empty() { break; } caller.retirement_turn(GRANT, |cx| cut.close_step(&document, 0, &selected, cx)).unwrap(); }
        assert!(cut.terminal_is_empty());
        let mut output = ControlledRetirement::retain(output);
        for _ in 0..10000 {
            if output.terminal_is_empty() { break; }
            caller.retirement_turn(GRANT, |cx| { let body = cx.retained_grant().maximum_copy_bytes; close_original_effect_step(cx, output.next_demand(body)?, |effect| output.step(body, effect))?; Ok(()) }).unwrap();
        }
        assert!(output.terminal_is_empty());
        caller.retire(STOCK);
    }

    #[test]
    fn cut_cancel_retires_staged_mutations() {
        let document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
        let selected = [0usize, 1, 2];
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(734), Generation(1), STOCK, default_now_us, u64::MAX, u64::MAX);
        let mut cut = CutStage::default();
        for _ in 0..10000 {
            caller.turn(GRANT, |cx| cut.step(&document, 0, &selected, cx)).unwrap();
            if cut.index == 1 { break; }
        }
        assert_eq!(cut.index, 1);
        cut.begin_close();
        caller.cancel().cancel_now();
        for _ in 0..10000 { if cut.terminal_is_empty() { break; } caller.retirement_turn(GRANT, |cx| cut.close_step(&document, 0, &selected, cx)).unwrap(); }
        assert!(cut.terminal_is_empty());
        caller.retire(STOCK);
    }
}

#[cfg(test)]
#[path = "🧪️typed.rs"]
mod typed_tests;
