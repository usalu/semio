//! 📥️ Keeps the command's exact captured interaction authority through Clipboard preparation.
use semio_framework_job::{OriginalTurnFailure, StepContext, receive_original_retained_work};
use semio_framework_value::{RetainedWorkOutcome, ValueError, retained_clone::{RetainedCloneRef, RetainedCloneSource, RetainedCloneStep, retained_clone_grant_admits}};
use crate::store::os_store::snapshot_read::{SnapshotRead, SnapshotReadSourceStaging};
use crate::protocol::InteractionState;

#[derive(Default, semio_framework_value::RetireOwned)]
#[value(send_only)]
pub(super) struct InteractionSource {
    source: Option<RetainedCloneSource<InteractionState, SnapshotRead<InteractionState>>>,
    read: Option<SnapshotRead<InteractionState>>,
    staging: SnapshotReadSourceStaging<InteractionState>,
}

impl InteractionSource {
    /// 📥️ Duplicates and seals the original command interaction without cloning its contents.
    pub(super) fn step(&mut self, input: &semio_plugin::ArtifactReservedToolInput, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if cx.should_yield() || cx.is_cancelled() { return Ok(false); }
        let semio_plugin::ArtifactReservedToolInput::Action { interaction, .. } = input else { return Err(ValueError::invariant("Clipboard original interaction input is absent").into()); };
        if self.source.is_some() && self.staging.terminal_is_empty() { return Ok(true); }
        if self.source.is_none() && self.read.is_none() && self.staging.terminal_is_empty() {
            let grant = cx.retained_grant();
            if cx.fuel_remaining() == 0 || !retained_clone_grant_admits(grant, SnapshotRead::<InteractionState>::duplicate_original_demands()) { return Ok(false); }
            let turn = interaction.duplicate_original(&mut self.read, grant);
            receive_original_retained_work(cx, RetainedWorkOutcome { result: turn.result.map(RetainedCloneStep::Progress), work: turn.work })?;
            return Ok(false);
        }
        if let Some(read) = self.read.take() {
            if let Err((error, read)) = self.staging.begin(read) { self.read = Some(read); return Err(error.into()); }
        }
        let grant = cx.retained_grant();
        if !retained_clone_grant_admits(grant, self.staging.next_demand()?) { return Ok(false); }
        let mut turn = None;
        let settlement = cx.with_original_effect(grant, |_, effect| { turn = Some(self.staging.step(&mut self.source, effect)); });
        let received = turn.map(|turn| receive_original_retained_work(cx, turn));
        match (received, settlement) {
            (Some(Err(mut failure)), Err(refusal)) => { if failure.context_refusal.is_none() { failure.context_refusal = Some(refusal); } Err(failure) },
            (Some(Err(failure)), _) => Err(failure),
            (_, Err(refusal)) => Err(refusal.into()),
            _ => Ok(false),
        }
    }
    /// 🪪️ Projects the original selected IDs without cloning or accepting an alternate selection.
    pub(super) fn selected(&self) -> Result<Option<RetainedCloneRef<'_, [String]>>, ValueError> {
        let source = self.source.as_ref().ok_or_else(|| ValueError::invariant("Clipboard original interaction source is absent"))?.try_borrow()?;
        if source.get().selection.get(crate::LAYOUT_INTERACTION_ELEMENTS).is_none() { return Ok(None); }
        let selected = source.try_project(0, |state| state.selection.get(crate::LAYOUT_INTERACTION_ELEMENTS).ok_or_else(|| ValueError::invariant("Clipboard original selection disappeared")))?;
        Ok(Some(selected.project(0, |selected| selected.ids.as_slice())))
    }
    pub(super) fn staging_terminal(&self) -> bool { self.staging.terminal_is_empty() }
    pub(super) fn close_staging_demand(&self) -> Result<semio_framework_value::RetirementDemand, ValueError> { self.staging.close_demand() }
    pub(super) fn close_staging(&mut self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        let demand = self.staging.close_demand()?;
        semio_framework_job::close_original_effect_step(cx, demand, |effect| {
            let turn = self.staging.close_step(&mut self.read, &mut self.source, effect);
            semio_framework_value::RetainedWorkPoll::Complete(RetainedWorkOutcome { result: turn.result.map_err(Into::into), work: turn.work })
        })?;
        Ok(())
    }
}
