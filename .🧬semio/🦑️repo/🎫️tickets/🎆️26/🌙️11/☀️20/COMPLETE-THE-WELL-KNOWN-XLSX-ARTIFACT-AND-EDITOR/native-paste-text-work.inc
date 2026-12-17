//! 📄️ Prepares TSV rows and placement under the unchanged clipboard packet.
use semio_framework_value::{
    RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome,
    RetainedWorkPoll, RetirementDemand, ValueError, retained_clone::RetainedCloneClose,
};
use semio_plugin::{ArtifactApp, retained_command::__job::{
    InteractiveJobCloseStep, OriginalTurnFailure, StepContext, close_original_effect_step, receive_original_retained_work,
}};
use semio_s_artifact_stdio_xlsx_base_native_ingress::{advance_producer::AdvanceContext, success::AdvanceHandoff};
use semio_s_artifact_stdio_xlsx_base_native_packet::{
    action_packet::{ActionPacketStatus, PastePlacement, PastePlacementCursor},
    text::{FundedClipboardRows, action::{self, TextFailure}},
};
use std::mem::size_of;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum TextWorkStep { Pending, Ready, Fault }

/// 🧷️ Keeps the text loan, its parsed pages and the original packet in separate stable slots.
#[derive(Default)]
pub(super) struct NativePasteTextWork {
    placement_cursor: Option<PastePlacementCursor>,
    placement: Option<PastePlacement>,
    rows: Option<FundedClipboardRows>,
    fault: Option<TextFailure>,
    rows_close: RetainedCloneClose,
    fault_close: RetainedCloneClose,
}

impl NativePasteTextWork {
    /// ⏭️ Drives one placement, scalar parsing or paged ownership action.
    pub(super) fn advance<A: ArtifactApp>(
        &mut self, handoff: &AdvanceHandoff, context: &mut AdvanceContext<'_, A>, cx: &mut StepContext<'_>,
    ) -> Result<TextWorkStep, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if handoff.status() != Some(ActionPacketStatus::Text) || !handoff.matches_context(cx, context)
            || cx.original_retirement_active()
        {
            return Err(invalid().into());
        }
        let packet = context.packet.as_mut().ok_or_else(invalid)?;
        if self.fault.is_some() { return Ok(TextWorkStep::Fault); }
        if self.placement.is_none() {
            if let Some(cursor) = self.placement_cursor.as_mut() {
                paid(cx, PastePlacementCursor::demand(), 1, 1, |effect| {
                    packet.advance_placement(cursor, &mut self.placement, effect)
                })?;
            } else {
                put_slot(cx, &mut self.placement_cursor, Some(PastePlacementCursor::default()))?;
            }
            return Ok(TextWorkStep::Pending);
        }
        if self.rows.as_ref().is_some_and(FundedClipboardRows::is_ready) { return Ok(TextWorkStep::Ready); }
        let (mut demand, work, items) = action::step_quote(self.rows.as_ref())?;
        let fault_bytes = size_of::<Option<TextFailure>>();
        demand.copy_bytes = demand.copy_bytes.checked_add(fault_bytes).ok_or_else(invalid)?;
        let ceiling = work.checked_add(1).ok_or_else(invalid)?;
        paid(cx, demand, ceiling, items + 1, |effect| {
            let start = effect.performed_boundary();
            let grant = effect.grant();
            let result = (|| {
                let clipped = semio_framework_value::RetainedCloneGrant {
                    maximum_items: grant.maximum_items - 1,
                    maximum_copy_bytes: grant.maximum_copy_bytes - fault_bytes,
                    ..grant
                };
                let result = {
                    let mut loan = effect.reborrow(clipped, work)?;
                    action::step(packet, &mut self.rows, &mut loan).result
                };
                match result {
                    Ok((_, progress)) => Ok(RetainedCloneStep::Progress(progress)),
                    Err(fault) => {
                        let progress = fault.progress;
                        let placed = RetainedCloneProgress { copied_items: 1, copied_bytes: fault_bytes, ..Default::default() };
                        let posted = progress.checked_add(placed)?;
                        if !effect.performed(1)? { return Err(invalid().with_retained_progress(progress)); }
                        self.fault = Some(fault);
                        Ok(RetainedCloneStep::Progress(posted))
                    }
                }
            })();
            RetainedWorkOutcome { result, work: effect.performed_since(start).expect("native TSV Work receipt") }
        })?;
        Ok(if self.fault.is_some() { TextWorkStep::Fault } else if self.ready().is_some() { TextWorkStep::Ready } else { TextWorkStep::Pending })
    }

    /// 📚️ Lends the settled rows and their exact original placement to worksheet authoring.
    pub(super) fn ready(&self) -> Option<(&FundedClipboardRows, &PastePlacement)> {
        let rows = self.rows.as_ref().filter(|rows| rows.is_ready())?;
        Some((rows, self.placement.as_ref()?))
    }

    /// 🧾️ Lends the original typed parser or packet failure before funded retirement.
    pub(super) fn fault(&self) -> Option<&TextFailure> { self.fault.as_ref() }

    /// ♻️ Returns text pages, fault and placement before the source packet can be retired.
    pub(super) fn close(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if !cx.original_retirement_active() { return Err(invalid().into()); }
        let body = cx.retained_grant().maximum_copy_bytes;
        let progress = if self.fault.is_some() || !self.fault_close.is_empty() {
            retire(&mut self.fault, &mut self.fault_close, body, cx)?.progress()
        } else if self.rows.is_some() || !self.rows_close.is_empty() {
            retire(&mut self.rows, &mut self.rows_close, body, cx)?.progress()
        } else if self.placement.is_some() {
            put_slot(cx, &mut self.placement, None)?
        } else if self.placement_cursor.is_some() {
            put_slot(cx, &mut self.placement_cursor, None)?
        } else {
            return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() });
        };
        Ok(InteractiveJobCloseStep::Pending { progress })
    }

    /// 🪹️ Indicates whether the original packet may be returned after text preparation.
    pub(super) fn terminal_is_empty(&self) -> bool {
        self.placement_cursor.is_none() && self.placement.is_none() && self.rows.is_none()
            && self.fault.is_none() && self.rows_close.is_empty() && self.fault_close.is_empty()
    }
}

fn put_slot<T>(
    cx: &mut StepContext<'_>, slot: &mut Option<T>, value: Option<T>,
) -> Result<RetainedCloneProgress, OriginalTurnFailure> {
    let bytes = size_of::<Option<T>>();
    paid(cx, RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }, 1, 1, |effect| {
        let before = effect.performed_boundary();
        let result = effect.performed(1).map(|admitted| {
            if !admitted { return RetainedCloneStep::Progress(Default::default()); }
            *slot = value;
            RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })
        });
        RetainedWorkOutcome { result, work: effect.performed_since(before).expect("native TSV slot receipt") }
    })
}

fn retire<T: semio_framework_value::retirement::RetireOwned>(
    outcome: &mut Option<T>, close: &mut RetainedCloneClose, body: usize, cx: &mut StepContext<'_>,
) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
    let demand = close.next_owner_demands::<T>(outcome.is_some(), &None, body)?;
    close_original_effect_step(cx, demand, |effect| {
        if close.is_empty() {
            let turn = close.begin_granted(outcome, effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome {
                work: turn.work,
                result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Progress(Default::default()))).map_err(Into::into),
            })
        } else { close.step_granted(body, effect) }
    })
}

fn paid(
    cx: &mut StepContext<'_>, demand: RetirementDemand, work: u64, items: usize,
    run: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome,
) -> Result<RetainedCloneProgress, OriginalTurnFailure> {
    let wait = if cx.original_retirement_active() { cx.retirement_should_yield() } else { cx.should_yield() || cx.is_cancelled() };
    let grant = cx.retained_grant();
    if wait || grant.maximum_items < items || cx.fuel_remaining() < work || !cx.admit_work_step(demand)? {
        return Ok(Default::default());
    }
    let Some((turn, observed)) = cx.with_original_source_effect(grant, |_, effect| run(effect))? else {
        return Ok(Default::default());
    };
    let progress = turn.result.as_ref().map_or_else(|error| error.retained_progress(), |step| step.progress());
    if observed != turn.work { return Err(invalid().with_retained_progress(progress).into()); }
    receive_original_retained_work(cx, turn)?;
    Ok(progress)
}

fn invalid() -> ValueError { ValueError::invariant("native TSV preparation changed original paste custody") }
