//! 🌿 Connects authored owner cloning to paid whole-owner insertion.

use super::{
    relationship_apply::OpcRelationshipApplySource,
    relationship_owner_apply::RelationshipOwnerProof,
    relationship_owner_clone_stage::OwnerCloneStage,
    relationship_owner_insert_plan::RelationshipOwnerInsertionPlan,
    relationship_owner_preflight::OpcRelationshipOwnerIndexEdit,
};
use semio_framework_value::{
    native_decoding::OriginalConstructionPostProof,
    retained_clone::{retained_clone_grant_admits, RetainedCloneRef},
    OriginalRetirementCloseLoan, OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneGrant,
    RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError,
};
use semio_os_kernel::{ApplyCapability, RetainedDiffPreflightAdvance, RetainedDone, RetainedReply};
use std::mem::size_of;

/// 📁 Binds preflight, clone staging, and physical insertion to one private Post.
#[derive(Default)]
pub struct RelationshipOwnerInsertion {
    proof: RelationshipOwnerProof,
    stage: Option<OwnerCloneStage>,
    physical: RelationshipOwnerInsertionPlan,
}

impl RelationshipOwnerInsertion {
    pub fn preflight_quote(&self, body: usize, maximum: u64) -> (RetirementDemand, u64) {
        self.proof.preflight_quote(body, maximum)
    }

    pub fn preflight<D: OpcRelationshipApplySource>(
        &mut self, diff: RetainedCloneRef<'_, D>, before: RetainedCloneRef<'_, D::Base>,
        post: RetainedCloneRef<'_, D::Base>, body: usize, maximum: u64, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedDiffPreflightAdvance, ValueError> {
        self.proof.preflight(diff, before, post, body, maximum, effect)
    }

    pub fn commit_quote<D: OpcRelationshipApplySource>(
        &self, diff: RetainedCloneRef<'_, D>, post: &D::Base, body: usize, maximum: u64,
    ) -> Result<(RetirementDemand, u64), ValueError> {
        if self.physical.holds_staged_row() || self.stage.as_ref().is_some_and(OwnerCloneStage::ready) {
            return self.physical.quote(D::relationship_owners(post));
        }
        match &self.stage {
            Some(stage) => stage.quote(diff, body, maximum),
            None => Ok((fixed(size_of::<Option<OwnerCloneStage>>()), 1)),
        }
    }

    pub fn commit_into<'r, D: OpcRelationshipApplySource>(
        &mut self, diff: RetainedCloneRef<'_, D>, before: RetainedCloneRef<'_, D::Base>, post: &mut D::Base,
        body: usize, maximum: u64, effect: &mut RetainedAllocationEffect<'_>, capability: ApplyCapability,
        reply: RetainedReply<'r>, recover: bool,
    ) -> Result<RetainedDone<'r>, ValueError> {
        let scan = self.proof.scan.as_ref().ok_or_else(changed)?;
        let verification = self.proof.verification.as_mut().ok_or_else(changed)?;
        let Some(stage) = &mut self.stage else {
            if recover { return Err(changed()); }
            let (demand, work) = (fixed(size_of::<Option<OwnerCloneStage>>()), 1);
            if maximum < work || body < demand.copy_bytes || !pay(effect, demand)? {
                return Ok(reply.complete(Ok(pending())));
            }
            let Some(OpcRelationshipOwnerIndexEdit::Insert(rank)) = scan.authorized(diff, before, effect)? else {
                return Err(changed());
            };
            verification.check_candidate(scan, diff, before, D::relationship_owners(post), effect)?;
            self.stage = Some(OwnerCloneStage::new(rank));
            return Ok(reply.complete(Ok(RetainedCloneStep::Progress(progress(demand)))));
        };
        if !self.physical.holds_staged_row() && !stage.ready() {
            return stage.advance_into(scan, diff, before, body, maximum, effect, reply, recover);
        }
        if recover { return Err(changed()); }
        let mut consumed = None;
        let staged = if stage.ready() { stage.take_slot_for_insert(effect)? } else { &mut consumed };
        Ok(reply.complete(self.physical.advance(
            verification, scan, diff, before, D::relationship_owners_mut(post), staged, maximum, effect, capability,
        ).map_err(Into::into)))
    }

    pub fn post_demand(&self) -> Option<(RetirementDemand, u64)> { self.physical.post_demand() }

    pub fn post_pending(&self) -> bool { self.physical.post_pending() }

    pub fn acknowledge<D: OpcRelationshipApplySource>(
        &mut self, diff: RetainedCloneRef<'_, D>, before: RetainedCloneRef<'_, D::Base>, post: &D::Base,
        proof: &OriginalConstructionPostProof<'_>, effect: &mut RetainedAllocationEffect<'_>, recover: bool,
    ) -> Result<RetainedCloneProgress, ValueError> {
        let scan = self.proof.scan.as_ref().ok_or_else(changed)?;
        self.physical.acknowledge(scan, diff, before, D::relationship_owners(post), proof, effect, recover)
    }

    pub fn empty(&self) -> bool { self.proof.empty() && self.stage.is_none() && self.physical.empty() }

    pub fn requires_original_birth(&self) -> bool {
        self.stage.as_ref().is_some_and(OwnerCloneStage::requires_original_birth)
    }

    pub fn requires_original_control(&self) -> bool {
        self.stage.as_ref().is_some_and(OwnerCloneStage::requires_original_control)
    }

    pub fn close_original_birth_step(
        &mut self, original: &mut OriginalRetirementCloseLoan<'_>, grant: RetainedCloneGrant,
    ) -> OriginalRetirementPoll {
        match self.stage.as_mut().ok_or_else(changed).and_then(|stage| stage.close_original_birth_step(original, grant)) {
            Ok(poll) => poll,
            Err(error) => RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(error.into()), work: 0 }),
        }
    }

    pub fn close_quote(&self, body: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if let Some(stage) = self.stage.as_ref().filter(|stage| !stage.empty()) { return stage.close_quote(body); }
        if !self.physical.empty() { return Ok((self.physical.close_demand()?, 1)); }
        Ok((fixed(size_of::<Self>()), 1))
    }

    pub fn close_into<'r>(
        &mut self, original: Option<&mut OriginalRetirementCloseLoan<'_>>, body: usize,
        effect: &mut RetainedAllocationEffect<'_>, reply: RetainedReply<'r>, recover: bool,
    ) -> Result<RetainedDone<'r>, ValueError> {
        if self.post_pending() { return Err(changed()); }
        if let Some(stage) = self.stage.as_mut().filter(|stage| !stage.empty()) {
            return stage.close_into(original, body, effect, reply, recover);
        }
        if recover || original.is_some() { return Err(changed()); }
        if !self.physical.empty() {
            return Ok(reply.complete(self.physical.close(effect)
                .map(|step| RetainedCloneStep::Progress(step.progress())).map_err(Into::into)));
        }
        let (demand, _) = self.close_quote(body)?;
        if !pay(effect, demand)? { return Ok(reply.complete(Ok(pending()))); }
        *self = Self::default();
        Ok(reply.complete(Ok(RetainedCloneStep::Progress(progress(demand)))))
    }
}

fn pay(effect: &mut RetainedAllocationEffect<'_>, demand: RetirementDemand) -> Result<bool, ValueError> {
    Ok(retained_clone_grant_admits(effect.grant(), demand) && effect.remaining_work_units()? > 0 && effect.performed(1)?)
}

fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn pending() -> RetainedCloneStep { RetainedCloneStep::Progress(Default::default()) }
fn progress(demand: RetirementDemand) -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }
}
fn changed() -> ValueError { ValueError::invariant("OPC relationship owner insertion changed its original source or Post") }
