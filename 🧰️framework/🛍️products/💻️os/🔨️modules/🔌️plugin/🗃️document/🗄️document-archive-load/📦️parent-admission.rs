//! 📦️ Retained original parent archive construction and retirement.

use super::*;
use semio_framework_job::{
    Generation, InteractiveJob, OperationId, OriginalConstructionAdmission, OriginalConstructionFailure, OriginalTurnFailure, StepContext,
};
use semio_framework_value::retirement::{admit_owned_retirement, owned_retirement_birth_bytes};
use semio_framework_value::{RetainedAllocationEffect, RetirementPollExit};
use store::os_store::document_store_owners::DocumentStoreOwners;

/// 🪪️ The replacement slot observed before issuing the original constructor.
#[derive(Clone, Copy)]
pub struct ArchiveParentReplacementIdentity {
    pub slot: usize,
    pub operation: OperationId,
    pub generation: Generation,
    pub revision: [u8; 32],
    pub child_generation: u64,
}

/// 🪢️ Holds the original hydrated parent while its replacement is admitted.
pub struct ArchiveParentAdmission<P: store::StoreState, M: store::StoreMutationFor<P>> {
    pub pair: Option<(ArtifactEnvelope<P, M>, DocumentStoreOwners<P, M>)>,
    pub head: Option<(usize, P)>,
    closing_head: Option<P>,
    pub head_present: bool,
    pub settled: bool,
    pub actor: Option<ActorId>,
    pub identity: Option<ArchiveParentReplacementIdentity>,
    pub construction: OriginalConstructionAdmission,
    pub failure: Option<OriginalConstructionFailure>,
    pub job: Option<ArtifactStoreInitializationJob<P, M>>,
}

impl<P: store::StoreState, M: store::StoreMutationFor<P>> ArchiveParentAdmission<P, M> {
    pub fn new(envelope: ArtifactEnvelope<P, M>, owners: DocumentStoreOwners<P, M>, head: Option<(usize, P)>) -> Self {
        Self {
            pair: Some((envelope, owners)), head_present: head.is_some(), head, closing_head: None, settled: false,
            actor: None, identity: None, construction: Default::default(), failure: None, job: None,
        }
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.pair.is_none() && self.head.is_none() && self.closing_head.is_none() && self.actor.is_none()
            && self.job.is_none() && self.failure.is_none() && self.construction.terminal_is_empty()
    }

    pub fn retirement_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.construction.terminal_is_empty() {
            return Ok(self.construction.interrupted_retirement_demand());
        }
        if let Some(job) = self.job.as_ref() { return job.retirement_demands(body); }
        if self.failure.is_some() {
            return Ok(RetirementDemand { capacity_bytes: owned_retirement_birth_bytes::<OriginalConstructionFailure>(), depth: 2, ..Default::default() });
        }
        if self.actor.is_some() {
            return Ok(RetirementDemand { capacity_bytes: owned_retirement_birth_bytes::<ActorId>(), depth: 2, ..Default::default() });
        }
        if self.head.is_some() {
            return Ok(RetirementDemand { copy_bytes: self.head_move_bytes(), depth: 1, ..Default::default() });
        }
        if let Some(snapshot) = self.closing_head.as_ref() {
            let (_, owners) = self.pair.as_ref().ok_or_else(|| ValueError::invariant("archive replacement head lost its original catalog"))?;
            return Self::outer_depth(owners.initial_snapshot_retirement_demand(snapshot)?);
        }
        if let Some((envelope, owners)) = self.pair.as_ref() {
            return Self::outer_depth(owners.uninstalled_envelope_retirement_demands(envelope));
        }
        Ok(Default::default())
    }

    fn outer_depth(mut demand: RetirementDemand) -> Result<RetirementDemand, ValueError> {
        demand.depth = demand.depth.checked_add(1)
            .ok_or_else(|| ValueError::invariant("archive replacement retirement depth overflow"))?;
        Ok(demand)
    }

    fn head_move_bytes(&self) -> usize {
        size_of_val(&self.head) + size_of_val(&self.closing_head)
    }

    /// 🔄️ Recovers and closes pending construction on its own Source before retiring values.
    pub fn close_original_context(&mut self, cx: &mut StepContext<'_>) -> Result<Option<RetainedCloneProgress>, OriginalTurnFailure> {
        if !self.construction.terminal_is_empty() {
            let before = cx.retained_progress();
            if self.construction.failure_untaken() {
                self.construction.take_failure_into_step(&mut self.failure, cx)?;
            } else {
                self.construction.retire_interrupted_step(cx)?;
            }
            return Ok(Some(semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before, cx.retained_progress())?));
        }
        if let Some(job) = self.job.as_mut() {
            let step = InteractiveJob::close_step(job, cx)?;
            if job.terminal_is_empty() { self.job.take(); }
            return Ok(Some(step.progress()));
        }
        Ok(None)
    }

    pub(super) fn close_original_values(&mut self, retained: &mut Option<Box<dyn store::ErasedSnapshotRetirement>>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, RetirementPollExit> {
        let empty = RetainedCloneProgress::default();
        let grant = effect.grant();
        let child = RetainedCloneGrant { maximum_depth: grant.maximum_depth - 1, ..grant };
        macro_rules! retire {
            ($field:ident) => {
                if self.$field.is_some() {
                    return match admit_owned_retirement(&mut self.$field, &mut effect.nested(child)).result {
                        Ok(Some((owner, progress))) => { *retained = Some(owner); Ok(RetainedCloneStep::Progress(progress)) }
                        Ok(None) => Ok(RetainedCloneStep::Progress(empty)),
                        Err(error) => Err(error.into()),
                    };
                }
            };
        }
        retire!(failure);
        retire!(actor);
        if self.head.is_some() {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(empty)); }
            let (_, snapshot) = self.head.take().expect("observed original archive head");
            self.closing_head = Some(snapshot);
            return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: self.head_move_bytes(), ..empty }));
        }
        if self.closing_head.is_some() {
            let (_, owners) = self.pair.as_ref().ok_or_else(|| ValueError::invariant("archive replacement head lost its original catalog"))?;
            let (owner, progress) = RetirementPollExit::resume(
                owners.retire_initial_snapshot_owned(&mut self.closing_head, &mut effect.nested(child))
            )?;
            *retained = Some(owner);
            return Ok(RetainedCloneStep::Progress(progress));
        }
        if self.pair.is_some() {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(empty)); }
            let (envelope, owners) = self.pair.take().expect("observed original archive parent pair");
            return match owners.retire_envelope_uninstalled(envelope, child) {
                Ok((owner, progress)) => { *retained = Some(owner); Ok(RetainedCloneStep::Progress(progress)) }
                Err((error, owners, envelope)) => { self.pair = Some((envelope, owners)); Err(error.into()) }
            };
        }
        Ok(RetainedCloneStep::Complete(empty))
    }
}
