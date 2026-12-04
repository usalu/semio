//! 🧭 Advances worksheet lookup and its original Store effects through the address handoff.
use super::{
    WorksheetLookupOutcome, advance_worksheet_lookup, worksheet_lookup_demand,
    authority::WorksheetAuthorityWork,
    ingress::{ArrayWorksheetIngress, WorksheetLookupOwners},
    scratch::{WorksheetScratchWork, reserve_worksheet_output, worksheet_output_demand},
};
use crate::{array_input::paid_input_step, retained_source::OriginalWorksheetRead};
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError};
use semio_plugin::retained_command::__job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext, close_original_source_effect_step};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::{
    WorksheetAddressCursor, WorksheetAddressStatus as Address, WorksheetDiscoveryStatus as Status,
    WorksheetScratchSelection, XlsxWorksheetAuthority,
};
use std::{mem::size_of, sync::Arc};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WorksheetDiscoveryStep {
    Waiting,
    Progress,
    Traversal,
    Revision,
    Complete,
    Refused(&'static str),
}

#[derive(Default)]
pub struct WorksheetDiscoveryWork {
    outcome: Option<WorksheetLookupOutcome>,
    completed_revisions: u8,
    scratch: WorksheetScratchWork,
    authority: WorksheetAuthorityWork,
}

enum Action {
    Discover,
    Clear,
    SelectScratch(Address),
    GrowScratch,
    ReserveOutput(usize),
    Finish,
    Revision,
    Complete,
    Refused(&'static str),
}

impl WorksheetDiscoveryWork {
    /// 📏 Quotes the next native child without advancing the discovery owner.
    pub fn demand(&self, ingress: &ArrayWorksheetIngress, owners: &WorksheetLookupOwners) -> Result<RetirementDemand, ValueError> {
        let cursor = owners.cursor.as_deref().ok_or_else(missing_cursor)?;
        let read = owners.read.as_ref().ok_or_else(missing_read)?;
        ingress.check_cursor(cursor, read)?;
        Ok(match self.action(cursor) {
            Action::Discover => worksheet_lookup_demand(),
            Action::Clear => Self::outcome_demand(),
            Action::SelectScratch(_) => WorksheetScratchSelection::capture_demand(),
            Action::GrowScratch => self.scratch.demand(cursor, read)?,
            Action::ReserveOutput(capacity) => worksheet_output_demand(cursor, capacity)?,
            Action::Finish => WorksheetAuthorityWork::finish_demand(),
            Action::Revision | Action::Complete | Action::Refused(_) => RetirementDemand::default(),
        })
    }

    /// 🪜 Moves one paid discovery, scratch, output allocation, or output transfer frontier.
    pub fn advance(
        &mut self, ingress: &ArrayWorksheetIngress, owners: &mut WorksheetLookupOwners, snapshot: &Arc<XlsxSnapshot>,
        cx: &mut StepContext<'_>,
    ) -> Result<WorksheetDiscoveryStep, OriginalTurnFailure> {
        use WorksheetDiscoveryStep as S;
        let cursor = owners.cursor.as_deref_mut().ok_or_else(missing_cursor)?;
        let read = owners.read.as_ref().ok_or_else(missing_read)?;
        ingress.check_cursor(cursor, read)?;
        if !read.matches_turn(cx) || !read.current() || !std::ptr::eq(read.snapshot(), snapshot.as_ref()) {
            return Err(ValueError::invariant("worksheet discovery requires its original current Store read").into());
        }
        let before = cx.retained_progress();
        match self.action(cursor) {
            Action::Discover => {
                let input = ingress.input().ok_or_else(|| ValueError::invariant("worksheet discovery needs its original input"))?;
                advance_worksheet_lookup(cursor, read, snapshot, input, &mut self.outcome, cx)?;
                if matches!(self.outcome, Some(WorksheetLookupOutcome::Step(Status::Address(Address::Progress)))) {
                    return Ok(S::Traversal);
                }
            }
            Action::Clear => { self.clear_outcome(cx)?; }
            Action::SelectScratch(status) => { self.scratch.capture(ingress, cursor, read, status, cx)?; }
            Action::GrowScratch => { self.scratch.advance(cursor, read, cx)?; }
            Action::ReserveOutput(capacity) => { reserve_worksheet_output(ingress, cursor, read, capacity, cx)?; }
            Action::Finish => {
                if self.authority.finish(ingress, cursor, read, snapshot, cx)? { return Ok(S::Complete); }
            }
            Action::Revision => return Ok(S::Revision),
            Action::Complete => return Ok(S::Complete),
            Action::Refused(reason) => return Ok(S::Refused(reason)),
        }
        Ok(if cx.retained_progress() == before { S::Waiting } else { S::Progress })
    }

    pub fn revision_pending(&self) -> bool {
        self.outcome == Some(WorksheetLookupOutcome::Step(Status::Revision))
    }

    /// 📏 Quotes consumption of the parked outcome and the observed retained revision count.
    pub fn revision_acknowledgement_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: Self::outcome_demand().copy_bytes + size_of::<u8>(), depth: 1, ..Default::default() }
    }

    /// 🔁 Resumes discovery only after the actual revision worker returned the same advanced cursor.
    pub fn acknowledge_revision(
        &mut self, ingress: &ArrayWorksheetIngress, owners: &WorksheetLookupOwners, snapshot: &Arc<XlsxSnapshot>,
        cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        let cursor = owners.cursor.as_deref().ok_or_else(missing_cursor)?;
        let read = owners.read.as_ref().ok_or_else(missing_read)?;
        ingress.check_cursor(cursor, read)?;
        let completed = cursor.retained_revision_count();
        if !self.revision_pending() || !read.matches_turn(cx) || !read.current()
            || !std::ptr::eq(read.snapshot(), snapshot.as_ref())
            || Some(completed) != self.completed_revisions.checked_add(1)
            || cursor.retained_revision_pending(snapshot).map_err(ValueError::invariant)?
        {
            return Err(ValueError::invariant("worksheet discovery requires the completed original retained revision").into());
        }
        paid_input_step(cx, Self::revision_acknowledgement_demand(), 1, || {
            self.outcome = None;
            self.completed_revisions = completed;
        })
    }

    pub(crate) fn address_ready(&self) -> bool { self.authority.has_issued() }

    pub(crate) fn address_resident(&self) -> bool { self.authority.address_resident() }

    /// 📤 Lends the completed address to the preview's source-owned transfer.
    pub fn preview_input(&mut self, source: &OriginalWorksheetRead, cx: &StepContext<'_>) -> Result<&mut Option<XlsxWorksheetAuthority>, ValueError> {
        self.authority.preview_input(source, cx)
    }

    /// 📉 Quotes scratch or authority close before the worksheet ingress itself retires.
    pub fn close_demand(&self, ingress: &ArrayWorksheetIngress, owners: &WorksheetLookupOwners, copy: usize) -> Result<RetirementDemand, ValueError> {
        if self.terminal_is_empty() { return Ok(RetirementDemand::default()); }
        let cursor = owners.cursor.as_deref().ok_or_else(missing_cursor)?;
        let read = owners.read.as_ref().ok_or_else(missing_read)?;
        ingress.check_cursor(cursor, read)?;
        if !self.scratch.terminal_is_empty() {
            return self.scratch.close_demand(cursor, read);
        }
        if !self.authority.terminal_is_empty() { return self.authority.close_demand(copy); }
        Ok(if self.outcome.is_some() { Self::outcome_demand() } else { RetirementDemand::default() })
    }

    /// ♻ Pays one close while the original cursor and Store read are still available.
    pub fn close_step(
        &mut self, ingress: &ArrayWorksheetIngress, owners: &WorksheetLookupOwners, cx: &mut StepContext<'_>,
    ) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if self.terminal_is_empty() { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); }
        let read = owners.read.as_ref().ok_or_else(missing_read)?;
        let cursor = owners.cursor.as_deref().ok_or_else(missing_cursor)?;
        ingress.check_cursor(cursor, read)?;
        if !self.scratch.terminal_is_empty() {
            return self.scratch.close_step(cursor, read, cx);
        }
        if !self.authority.terminal_is_empty() { return self.authority.close_step(read, cx); }
        if !cx.original_retirement_active() || !read.matches_turn(cx) {
            return Err(ValueError::invariant("worksheet discovery outcome needs original retirement").into());
        }
        let demand = Self::outcome_demand();
        close_original_source_effect_step(cx, demand, |effect| {
            let result = effect.performed(1).map(|admitted| {
                let progress = if admitted {
                    self.outcome = None;
                    RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }
                } else {
                    Default::default()
                };
                RetainedCloneStep::Progress(progress)
            });
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
        })
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.outcome.is_none() && self.scratch.terminal_is_empty() && self.authority.terminal_is_empty()
    }

    fn action(&self, cursor: &WorksheetAddressCursor) -> Action {
        use WorksheetLookupOutcome as Outcome;
        if !self.scratch.terminal_is_empty() {
            return if self.outcome.is_some() { Action::Clear } else { Action::GrowScratch };
        }
        match self.outcome {
            None => Action::Discover,
            Some(Outcome::Refused(reason)) => Action::Refused(reason),
            Some(Outcome::Step(Status::Revision)) => Action::Revision,
            Some(Outcome::Step(Status::Address(status))) => match status {
                Address::Progress | Address::NeedBudget(0..=1) => Action::Clear,
                Address::NeedBudget(_) | Address::NeedOutputCopy(_) => Action::Refused("worksheet discovery exceeds its one-step grant"),
                status @ (Address::NeedWorkbookBytes(_) | Address::NeedWorksheetBytes(_) | Address::NeedSharedStringBytes(_) | Address::NeedFrames(_)) => Action::SelectScratch(status),
                Address::NeedOutputCapacity(capacity) => {
                    if cursor.storage_demand(status).capacity_bytes == 0 { Action::Clear } else { Action::ReserveOutput(capacity) }
                }
                Address::Complete => if self.authority.has_issued() { Action::Complete } else { Action::Finish },
            },
        }
    }

    fn outcome_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<WorksheetLookupOutcome>>(), depth: 1, ..Default::default() }
    }

    fn clear_outcome(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        paid_input_step(cx, Self::outcome_demand(), 1, || self.outcome = None)
    }
}

impl Drop for WorksheetDiscoveryWork {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.terminal_is_empty(), "worksheet discovery requires original retirement");
    }
}

fn missing_cursor() -> ValueError { ValueError::invariant("worksheet discovery needs the original cursor") }

fn missing_read() -> ValueError { ValueError::invariant("worksheet discovery needs the original Store read") }
