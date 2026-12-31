//! 📇️ Paid retirement of the exact owned history-head state.
use super::*;
use semio_framework_value::{OriginalRetirementPoll, RetirementPollExit};
use std::mem::size_of;

pub use semio_os_store_text_io::text_format::history_head_retirement::HistoryHeadStateRetirement;

impl<P, M> RetainedPersistedDocumentHydration<P, M>
where
    P: ArtifactPack + semio_os_store_text_io::ArtifactStoreSnapshot + semio_os_spr::StoreState,
    M: semio_os_spr::StoreMutationFor<P> + protocol::OpBinaryReceiving,
{
    /// 📏️ Quotes the original caller’s untransferred archive snapshot against this catalog.
    pub fn archive_snapshot_retirement_demand(&self, snapshot: &P) -> Result<RetirementDemand, ValueError> {
        self.owners.as_ref().ok_or_else(|| ValueError::invariant("archive snapshot lost its original catalog"))?
            .initial_snapshot_retirement_demand(snapshot)
    }

    /// ♻️ Admits retirement of an archive snapshot the caller still owns.
    pub fn retire_archive_snapshot(
        &self, snapshot: &mut Option<P>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>,
    ) -> Result<semio_framework_value::RetainedWorkPoll<(Box<dyn ErasedSnapshotRetirement>, RetainedCloneProgress), semio_framework_value::OriginalRetirementFailure>, ValueError> {
        Ok(self.owners.as_ref().ok_or_else(|| ValueError::invariant("archive snapshot lost its original catalog"))?
            .retire_initial_snapshot_owned(snapshot, effect))
    }

    /// 🫙️ Whether normal hydration has finished retiring rejected or consumed head metadata.
    pub fn head_cleanup_ready(&self) -> bool {
        self.rejected_head.is_none() && self.head_state_retirement.is_none() && self.head_active.is_none()
    }

    /// 📏️ Quotes the original head cleanup that runs before the next hydration phase.
    pub fn pending_head_cleanup_demand(&self, body: usize) -> Result<Option<RetirementDemand>, ValueError> {
        if self.head_cleanup_ready() { Ok(None) } else { self.head_close_demand(body, false).map(Some) }
    }

    pub(super) fn head_close_demand(&self, body: usize, include_accepted: bool) -> Result<RetirementDemand, ValueError> {
        if let Some(active) = self.head_active.as_ref() { return semio_os_store_read::artifact_retirement_box_demands(active, body); }
        if let Some(state) = self.head_state_retirement.as_ref() { return state.next_demand(body); }
        let pending = self.rejected_head.as_ref().or_else(|| if include_accepted { self.head.as_ref() } else { None });
        if let Some(head) = pending {
            if let Some(snapshot) = head.snapshot.as_ref() {
                let owners = self.owners.as_ref().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "head snapshot lost its original catalog"))?;
                return owners.initial_snapshot_retirement_demand(snapshot);
            }
            let copy = size_of::<HydrationHead<P>>().checked_add(size_of::<Option<HistoryHeadStateRetirement>>()).ok_or_else(|| ValueError::literal(ValueRefusalKind::OwnershipLimit, "head owner move overflow"))?;
            return Ok(RetirementDemand { copy_bytes: copy, depth: 1, ..Default::default() });
        }
        if include_accepted {
            if let Some(snapshot) = self.head_snapshot.as_ref() {
                let owners = self.owners.as_ref().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "head output lost its original catalog"))?;
                return owners.initial_snapshot_retirement_demand(snapshot);
            }
        }
        Ok(Default::default())
    }

    pub(super) fn head_close_step(&mut self, body: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, include_accepted: bool) -> OriginalRetirementPoll {
        let result = (|| -> Result<RetainedCloneStep, RetirementPollExit> {
            let grant = effect.grant(); let empty = RetainedCloneProgress::default();
            let demand = self.head_close_demand(body, include_accepted)?;
            if grant.maximum_items == 0 || !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) { return Ok(RetainedCloneStep::Progress(empty)); }
            if self.head_active.is_some() { return Ok(RetainedCloneStep::Progress(RetirementPollExit::resume(semio_os_store_read::artifact_retirement_box_close_step(&mut self.head_active, body, effect))?.progress())); }
            if let Some(state) = self.head_state_retirement.as_mut() {
                if state.terminal_is_empty() { if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(empty)); } self.head_state_retirement.take(); return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, ..empty })); }
                let step = RetirementPollExit::resume(state.close_step(body, effect))?;
                return Ok(RetainedCloneStep::Progress(step.progress()));
            }
            let head = if self.rejected_head.is_some() { self.rejected_head.as_mut() } else if include_accepted { self.head.as_mut() } else { None };
            if let Some(head) = head {
                if head.snapshot.is_some() {
                    let owners = self.owners.as_ref().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "head snapshot lost its original catalog"))?;
                    let child = RetainedCloneGrant { maximum_depth: grant.maximum_depth.saturating_sub(1), ..grant };
                    let (owner, progress) = RetirementPollExit::resume(owners.retire_initial_snapshot_owned(&mut head.snapshot, &mut effect.nested(child)))?;
                    *self.head_active = Some(owner);
                    return Ok(RetainedCloneStep::Progress(progress));
                }
                if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(empty)); }
                let head = if self.rejected_head.is_some() { self.rejected_head.take() } else { self.head.take() }.expect("selected head remains retained");
                *self.head_state_retirement = Some(HistoryHeadStateRetirement::new(head.state));
                return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..empty }));
            }
            if include_accepted && self.head_snapshot.is_some() {
                let owners = self.owners.as_ref().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "head output lost its original catalog"))?;
                let child = RetainedCloneGrant { maximum_depth: grant.maximum_depth.saturating_sub(1), ..grant };
                let (owner, progress) = RetirementPollExit::resume(owners.retire_initial_snapshot_owned(&mut self.head_snapshot, &mut effect.nested(child)))?;
                self.head_applied = None;
                *self.head_active = Some(owner);
                return Ok(RetainedCloneStep::Progress(progress));
            }
            Ok(RetainedCloneStep::Complete(empty))
        })();
        RetirementPollExit::settle(effect, result)
    }

    /// 🚜️ Retires one rejected or consumed head step while normal hydration still owns its catalog.
    pub fn advance_head_cleanup(&mut self, cx: &mut StepContext<'_>, grant: RetainedCloneGrant) -> Result<bool, MemberOpenDiagnostic> {
        if self.head_cleanup_ready() { return Ok(true); }
        if cx.is_cancelled() || cx.should_yield() { return Ok(false); }
        let before = cx.retained_progress();
        let grant = RetainedCloneGrant { maximum_items: grant.maximum_items.min(1), ..grant };
        let demand = self.head_close_demand(grant.maximum_copy_bytes, false).map_err(|_| MemberOpenDiagnostic::Initialization)?;
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) { return Ok(false); }
        let offered = match cx.with_original_effect(grant, |_, effect| self.head_close_step(grant.maximum_copy_bytes, effect, false)) {
            Ok(value) => value,
            Err(failure) => { *self.original_failure = Some(failure.into()); return Err(MemberOpenDiagnostic::Initialization); }
        };
        let Some((poll, performed)) = offered else { return Ok(false) };
        let turn = match poll {
            semio_framework_value::RetainedWorkPoll::Pending { .. } => { cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX)); return Ok(false); }
            semio_framework_value::RetainedWorkPoll::Complete(turn) => turn,
        };
        let progress = match &turn.result { Ok(step) => step.progress(), Err(failure) => failure.retained_progress() };
        let receipt = cx.consume_retained(progress);
        cx.consume_fuel(u64::try_from(performed.max(1)).unwrap_or(u64::MAX));
        if let Err(failure) = turn.result {
            let mut original: semio_framework_job::OriginalTurnFailure = failure.into();
            original.effects = progress;
            original.receipt_refusal = receipt.err();
            *self.original_failure = Some(original);
            return Err(MemberOpenDiagnostic::Initialization);
        }
        if let Err(failure) = receipt { *self.original_failure = Some(failure.into()); return Err(MemberOpenDiagnostic::Initialization); }
        self.note_retired(cx, before);
        self.retirement_unfunded = cx.retained_progress() == before && performed == 0;
        Ok(self.head_cleanup_ready())
    }
}
