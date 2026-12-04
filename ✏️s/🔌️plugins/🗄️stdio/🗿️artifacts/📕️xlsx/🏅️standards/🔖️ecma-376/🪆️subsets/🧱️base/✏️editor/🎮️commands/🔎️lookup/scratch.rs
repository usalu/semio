//! 💾️ Original Store effects for worksheet scratch and address capacity.
use super::ingress::ArrayWorksheetIngress;
use crate::retained_source::OriginalWorksheetRead;
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind};
use semio_plugin::retained_command::__job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext, close_original_source_effect_step};
pub(crate) use semio_s_artifact_stdio_xlsx_base_worksheet_source::effect::run_work;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::{
    WorksheetAddressCursor, WorksheetAddressStatus, WorksheetScratchFailure, WorksheetScratchPhase, WorksheetScratchSelection,
};
use std::mem::size_of;

#[derive(Default)]
pub struct WorksheetScratchWork {
    selected: Option<WorksheetScratchSelection>,
}

impl WorksheetScratchWork {
    /// 📏 Reports the next child demand from the resident backing state.
    pub fn demand(&self, cursor: &WorksheetAddressCursor, source: &OriginalWorksheetRead) -> Result<RetirementDemand, ValueError> {
        use WorksheetScratchPhase as P;
        let selection = self.selected.as_ref().ok_or_else(missing_selection)?;
        let read = source.retained_scratch_read()?;
        let phase = selection.phase(cursor, read).map_err(scratch_error)?;
        Ok(match phase {
            P::Allocate => selection.target().1,
            P::Copy => selection.advance_demand(cursor, read).map_err(scratch_error)?,
            P::Install => selection.finish_demand(cursor, read).map_err(scratch_error)?,
            P::RetireOriginal => selection.original_retirement_demand(cursor, read).map_err(scratch_error)?,
            P::RetireSelection => WorksheetScratchSelection::retirement_demand(),
            P::CancelReplacement => return Err(ValueError::invariant("unusable worksheet scratch needs original retirement")),
        })
    }

    /// 🎟️ Selects the exact Store lease, cursor and pending scratch target in one paid turn.
    pub fn capture(
        &mut self, ingress: &ArrayWorksheetIngress, cursor: &WorksheetAddressCursor, source: &OriginalWorksheetRead,
        status: WorksheetAddressStatus, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        if self.selected.is_some() {
            return Err(ValueError::invariant("worksheet scratch selection is occupied").into());
        }
        ingress.check_cursor(cursor, source)?;
        let (read, generation, revision) = source.scratch_issuer(cx)?;
        run_work(cx, WorksheetScratchSelection::capture_demand(), |effect| {
            WorksheetScratchSelection::capture(cursor, read, generation, revision, status, &mut self.selected, effect)
        })?;
        Ok(self.selected.is_some())
    }

    /// ⏭️ Performs one paid allocation, copy, installation or retirement on the same issued source.
    pub fn advance(
        &mut self, cursor: &mut WorksheetAddressCursor, source: &OriginalWorksheetRead, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        use WorksheetScratchPhase as P;
        let (read, _, _) = source.scratch_issuer(cx)?;
        let demand = self.demand(cursor, source)?;
        let phase = self.selected.as_ref().expect("quoted worksheet scratch selection").phase(cursor, read).map_err(scratch_error)?;
        if matches!(phase, P::RetireSelection) {
            return run_work(cx, demand, |effect| WorksheetScratchSelection::retire(&mut self.selected, effect));
        }
        let selection = self.selected.as_mut().expect("quoted worksheet scratch selection");
        run_work(cx, demand, |effect| {
            let turn = match phase {
                P::Allocate => selection.allocate(cursor, read, effect),
                P::Copy => selection.advance(cursor, read, effect),
                P::Install => selection.finish(cursor, read, effect),
                P::RetireOriginal => selection.retire_original(cursor, read, effect),
                P::RetireSelection | P::CancelReplacement => unreachable!("selected worksheet scratch work phase"),
            };
            RetainedWorkOutcome { result: turn.result.map_err(scratch_error), work: turn.work }
        })?;
        Ok(self.selected.is_none())
    }

    /// 📉 Quotes retirement while the same Store lease and cursor still exist.
    pub fn close_demand(&self, cursor: &WorksheetAddressCursor, source: &OriginalWorksheetRead) -> Result<RetirementDemand, ValueError> {
        let Some(selection) = self.selected.as_ref() else { return Ok(RetirementDemand::default()); };
        let demand = selection.cancel_demand(cursor, source.retained_scratch_read()?).map_err(scratch_error)?;
        Ok(if demand.depth == 0 { WorksheetScratchSelection::retirement_demand() } else { demand })
    }

    /// ♻️ Returns abandoned or superseded backing under the original Store issuer.
    pub fn close_step(
        &mut self, cursor: &WorksheetAddressCursor, source: &OriginalWorksheetRead, cx: &mut StepContext<'_>,
    ) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if self.selected.is_none() { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); }
        if !cx.original_retirement_active() {
            return Err(ValueError::invariant("worksheet scratch close requires original retirement").into());
        }
        let (read, _, _) = source.scratch_issuer(cx)?;
        let selection = self.selected.as_mut().expect("live worksheet scratch selection");
        let demand = selection.cancel_demand(cursor, read).map_err(scratch_error)?;
        if demand.depth == 0 {
            return close_original_source_effect_step(cx, WorksheetScratchSelection::retirement_demand(), |effect| {
                RetainedWorkPoll::Complete(WorksheetScratchSelection::retire(&mut self.selected, effect))
            });
        }
        close_original_source_effect_step(cx, demand, |effect| {
            let turn = selection.cancel(cursor, read, effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result: turn.result.map_err(scratch_error), work: turn.work })
        })
    }

    pub fn terminal_is_empty(&self) -> bool { self.selected.is_none() }
}

/// 📐 Reports capacity for the current unallocated address field.
pub fn worksheet_output_demand(cursor: &WorksheetAddressCursor, capacity: usize) -> Result<RetirementDemand, ValueError> {
    let capacity_bytes = cursor.fresh_output_demand(capacity)
        .ok_or_else(|| ValueError::invariant("worksheet address capacity must start from a vacant field"))?;
    Ok(RetirementDemand {
        copy_bytes: size_of::<String>().max(size_of::<Vec<usize>>()), capacity_bytes, depth: 1, ..Default::default()
    })
}

/// 💿️ Creates one address output allocation and posts its actual extent.
pub fn reserve_worksheet_output(
    ingress: &ArrayWorksheetIngress, cursor: &mut WorksheetAddressCursor,
    source: &OriginalWorksheetRead, capacity: usize, cx: &mut StepContext<'_>,
) -> Result<bool, OriginalTurnFailure> {
    ingress.check_cursor(cursor, source)?;
    let (read, generation, revision) = source.scratch_issuer(cx)?;
    if cursor.snapshot_binding_matches(read.get()) != Some(true) {
        return Err(ValueError::invariant("worksheet output requires its original snapshot cursor").into());
    }
    let demand = worksheet_output_demand(cursor, capacity)?;
    run_work(cx, demand, |effect| {
        let result = (|| {
            if !read.commit_authority_matches(generation, revision) {
                return Err(ValueError::invariant("worksheet output Store revision changed"));
            }
            if effect.actual().is_some() { return Err(ValueError::invariant("worksheet output allocation recipient is occupied")); }
            if effect.remaining_work_units()? == 0 || !effect.performed(1)? {
                return Ok(RetainedCloneStep::Progress(Default::default()));
            }
            *effect.actual() = Some(0);
            let actual = cursor.reserve(WorksheetAddressStatus::NeedOutputCapacity(capacity))
                .map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "worksheet address output allocation failed"))?.capacity_bytes;
            *effect.actual() = Some(actual);
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: actual, ..Default::default() };
            if actual < demand.capacity_bytes || actual > effect.grant().maximum_capacity_bytes {
                return Err(ValueError::invariant("worksheet address output allocation differed from its grant").with_retained_progress(progress));
            }
            Ok(RetainedCloneStep::Complete(progress))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() }
    })
}

fn missing_selection() -> ValueError { ValueError::invariant("worksheet scratch selection is absent") }

fn scratch_error(failure: WorksheetScratchFailure) -> ValueError {
    let (error, progress) = failure.into_value_and_progress();
    if progress == RetainedCloneProgress::default() { error } else { error.with_retained_progress(progress) }
}

