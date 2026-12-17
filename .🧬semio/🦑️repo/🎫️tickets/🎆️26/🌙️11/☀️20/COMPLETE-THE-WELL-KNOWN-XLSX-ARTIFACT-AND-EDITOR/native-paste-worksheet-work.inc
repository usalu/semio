//! 🧭 Owns the worksheet preparation children of one native paste packet.
use super::{
    reserved_worksheet_cursor::{ReservedWorksheetCursor, advance_reserved_worksheet_cursor},
    worksheet_index_child::ActionWorksheetIndex,
    worksheet_preparation::{WorksheetPreparationStep, advance_worksheet_preparation},
    worksheet_selection::{SelectedPasteWorksheet, select_packet_worksheet},
};
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_plugin::{ArtifactApp, ArtifactReservedSnapshotGuard, retained_command::__job::{
    InteractiveJobCloseStep, OriginalTurnFailure, StepContext, receive_original_retained_work,
}};
use semio_s_artifact_stdio_xlsx_base_commands::lookup::discovery::{WorksheetDiscoveryStep, WorksheetDiscoveryWork};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_native_ingress::{advance_producer::AdvanceContext, success::AdvanceHandoff};
use semio_s_artifact_stdio_xlsx_base_native_packet::action_packet::{ActionPacketFailure, ActionPacketStatus};
use semio_s_artifact_stdio_xlsx_base_worksheet_read::WorksheetReadView;
use std::mem::size_of;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum NativeWorksheetStep { Pending, ArrayReady, Indexed, Refused(&'static str) }

/// 📦 Carries worksheet work alongside the already-resident packet in the original job.
#[derive(Default)]
pub(super) struct NativePasteWorksheetWork {
    selection: Option<SelectedPasteWorksheet>,
    cursor: Option<ReservedWorksheetCursor>,
    discovery: WorksheetDiscoveryWork,
    index: Option<ActionWorksheetIndex>,
}

impl NativePasteWorksheetWork {
    /// ⏭ Advances the same native packet through worksheet selection, discovery and indexing.
    pub(super) fn advance<A: ArtifactApp<Snapshot = XlsxSnapshot>>(
        &mut self, handoff: &AdvanceHandoff, context: &mut AdvanceContext<'_, A>, guard: &mut ArtifactReservedSnapshotGuard,
        cx: &mut StepContext<'_>,
    ) -> Result<Option<Result<NativeWorksheetStep, ActionPacketFailure>>, OriginalTurnFailure> {
        original(handoff, context, cx)?;
        if self.selection.is_none() {
            return select_packet_worksheet(&mut self.selection, handoff, context, guard, cx)
                .map(|step| step.map(|result| result.map(|_| NativeWorksheetStep::Pending)));
        }
        let selection = self.selection.as_ref().ok_or_else(invalid)?;
        if !self.cursor.as_ref().is_some_and(ReservedWorksheetCursor::ready_for_discovery) {
            return advance_reserved_worksheet_cursor(&mut self.cursor, selection, handoff, context, guard, cx)
                .map(|step| step.map(|result| result.map(|_| NativeWorksheetStep::Pending)));
        }
        if !self.discovery.is_sealed() {
            let cursor = self.cursor.as_mut().ok_or_else(invalid)?;
            let step = cursor.advance_discovery(&mut self.discovery, &*context.request, guard, cx)?;
            if step == Some(WorksheetDiscoveryStep::Complete) {
                guard.with_original_preparation(&*context.request, cx, |original, cx| {
                    let read = WorksheetReadView::reserved(&original)?;
                    cursor.seal_discovery(&mut self.discovery, read, cx)
                })?;
            }
            return Ok(step.map(|step| Ok(match step {
                WorksheetDiscoveryStep::Refused(reason) => NativeWorksheetStep::Refused(reason),
                _ => NativeWorksheetStep::Pending,
            })));
        }

        let authority = guard.with_original_preparation(&*context.request, cx, |original, cx| {
            let read = WorksheetReadView::reserved(&original)?;
            self.discovery.preview_input_borrowed(read, cx)?.as_ref().ok_or_else(invalid).map_err(Into::into)
        })?;
        let Some(authority) = authority else { return Ok(None); };
        if self.index.is_none() {
            funded_slot(cx, size_of::<Option<ActionWorksheetIndex>>(), || self.index = Some(ActionWorksheetIndex::default()))?;
            return Ok(Some(Ok(NativeWorksheetStep::Pending)));
        }
        let index = self.index.as_mut().ok_or_else(invalid)?;
        advance_worksheet_preparation(index, handoff, context, authority, guard, cx).map(|step| {
            step.map(|result| result.map(|step| match step {
                WorksheetPreparationStep::Pending => NativeWorksheetStep::Pending,
                WorksheetPreparationStep::ArrayBlocked => NativeWorksheetStep::ArrayReady,
                WorksheetPreparationStep::Indexed => NativeWorksheetStep::Indexed,
            }))
        })
    }

    /// 🧾 Lends the resident index to scalar routing while the packet still owns the authored cells.
    pub(super) fn index_mut(&mut self) -> Option<&mut ActionWorksheetIndex> {
        self.index.as_mut().filter(|index| index.is_ready())
    }

    /// 🧷 Lends discovery's retained authority for the array route.
    pub(super) fn discovery_mut(&mut self) -> &mut WorksheetDiscoveryWork { &mut self.discovery }

    /// ♻ Drains the index, revision, discovery, cursor and selection before packet retirement.
    pub(super) fn close<A: ArtifactApp<Snapshot = XlsxSnapshot>>(
        &mut self, handoff: &AdvanceHandoff, context: &mut AdvanceContext<'_, A>, guard: &ArtifactReservedSnapshotGuard,
        cx: &mut StepContext<'_>,
    ) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        original(handoff, context, cx)?;
        let request = &*context.request;
        if let Some(index) = self.index.as_mut() {
            return guard.with_original_retirement_snapshot(request, cx, |_, cx| {
                if index.terminal_is_empty() {
                    let progress = funded_slot(cx, size_of::<Option<ActionWorksheetIndex>>(), || self.index = None)?;
                    return Ok(InteractiveJobCloseStep::Pending { progress });
                }
                let packet = context.packet.as_mut().ok_or_else(invalid)?;
                let grant = cx.retained_grant();
                let Some((turn, observed)) = cx.with_original_source_effect(grant, |cx, effect| index.close(packet, cx, effect))?
                    else { return Ok(InteractiveJobCloseStep::Pending { progress: Default::default() }); };
                let result = turn.result.map_err(|error| match error {
                    ActionPacketFailure::Value(error) => error,
                    ActionPacketFailure::Packet(failure) => invalid().with_retained_progress(failure.progress),
                });
                let progress = result.as_ref().map_or_else(|error| error.retained_progress(), |step| step.progress());
                if observed != turn.work { return Err(invalid().with_retained_progress(progress).into()); }
                receive_original_retained_work(cx, RetainedWorkOutcome { result, work: observed })?;
                Ok(InteractiveJobCloseStep::Pending { progress })
            });
        }
        if let Some(cursor) = self.cursor.as_mut() {
            if !cursor.terminal_is_empty() {
                let step = cursor.close_original(&mut self.discovery, request, guard, cx)?;
                return Ok(InteractiveJobCloseStep::Pending { progress: step.progress() });
            }
            let progress = funded_slot(cx, size_of::<Option<ReservedWorksheetCursor>>(), || self.cursor = None)?;
            return Ok(InteractiveJobCloseStep::Pending { progress });
        }
        if self.selection.is_some() {
            let progress = funded_slot(cx, size_of::<Option<SelectedPasteWorksheet>>(), || self.selection = None)?;
            return Ok(InteractiveJobCloseStep::Pending { progress });
        }
        if !self.terminal_is_empty() { return Err(invalid().into()); }
        Ok(InteractiveJobCloseStep::Complete { progress: Default::default() })
    }

    /// 📭 Reports when the original packet can enter retirement.
    pub(super) fn terminal_is_empty(&self) -> bool {
        self.selection.is_none() && self.cursor.is_none() && self.index.is_none() && self.discovery.terminal_is_empty()
    }
}

fn original<A: ArtifactApp>(
    handoff: &AdvanceHandoff, context: &AdvanceContext<'_, A>, cx: &StepContext<'_>,
) -> Result<(), OriginalTurnFailure> {
    cx.original_source_parent()?.validate_borrowed_context(cx)?;
    if handoff.status() != Some(ActionPacketStatus::NativeReady) || !handoff.matches_context(cx, context) {
        return Err(invalid().into());
    }
    Ok(())
}

fn funded_slot(cx: &mut StepContext<'_>, bytes: usize, apply: impl FnOnce()) -> Result<RetainedCloneProgress, OriginalTurnFailure> {
    let demand = RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
    let waits = if cx.original_retirement_active() { cx.retirement_should_yield() } else { cx.should_yield() || cx.is_cancelled() };
    if waits || cx.fuel_remaining() == 0 || !cx.admit_work_step(demand)? { return Ok(Default::default()); }
    let grant = cx.retained_grant();
    let Some((result, work)) = cx.with_original_source_effect(grant, |_, effect| -> Result<RetainedCloneStep, ValueError> {
        if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        apply();
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }))
    })? else { return Ok(Default::default()); };
    let progress = result.as_ref().map_or_else(|error| error.retained_progress(), |step| step.progress());
    receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
    Ok(progress)
}

fn invalid() -> ValueError { ValueError::invariant("native worksheet work changed original packet custody") }
