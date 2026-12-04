//! 🗂️ Drives one whole-owner removal through the private retained Store Post.

use super::{relationship_apply::OpcRelationshipApplySource, relationship_owner_post::OpcRelationshipOwnerPostCheck, relationship_owner_preflight::OpcRelationshipOwnerPreflight, relationship_owner_remove::OpcRelationshipOwnerRemove, tracked_post::TrackedPost};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, native_decoding::OriginalConstructionPostProof, retained_clone::{RetainedCloneRef, retained_clone_grant_admits}};
use semio_os_kernel::{ApplyCapability, RetainedDiffPreflightAdvance};
use std::mem::size_of;

#[derive(Default)]
pub(crate) struct RelationshipOwnerProof {
    pub(crate) scan: Option<OpcRelationshipOwnerPreflight>,
    pub(crate) verification: Option<OpcRelationshipOwnerPostCheck>,
}

impl RelationshipOwnerProof {
    pub(crate) fn empty(&self) -> bool { self.scan.is_none() && self.verification.is_none() }

    pub(crate) fn preflight_quote(&self, body: usize, maximum: u64) -> (RetirementDemand, u64) {
        let units = scan_units(body, maximum);
        match &self.scan {
            None => (OpcRelationshipOwnerPreflight::birth_demand(), 1),
            Some(scan) if !scan.ready() => scan.quote(units),
            Some(_) => OpcRelationshipOwnerPostCheck::quote(units),
        }
    }

    pub(crate) fn preflight<D: OpcRelationshipApplySource>(
        &mut self, diff: RetainedCloneRef<'_, D>, before: RetainedCloneRef<'_, D::Base>,
        post: RetainedCloneRef<'_, D::Base>, body: usize, maximum: u64, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedDiffPreflightAdvance, ValueError> {
        let (demand, work) = self.preflight_quote(body, maximum);
        if !granted(effect, demand, work, maximum)? { return Ok(RetainedDiffPreflightAdvance::Progress(Default::default())); }
        let Some(scan) = &mut self.scan else {
            self.scan = Some(OpcRelationshipOwnerPreflight::begin(diff, before, effect).result?.ok_or_else(changed)?);
            return Ok(RetainedDiffPreflightAdvance::Progress(progress(demand)));
        };
        let units = scan_units(body, maximum);
        if !scan.ready() {
            return scan.advance(diff, before, units, effect).result.map(|step| RetainedDiffPreflightAdvance::Progress(step.progress()));
        }
        let checked = OpcRelationshipOwnerPostCheck::advance(&mut self.verification, scan, diff, before, post, units, effect)?;
        Ok(match checked {
            RetainedCloneStep::Complete(receipt) => RetainedDiffPreflightAdvance::Ready(receipt, true),
            RetainedCloneStep::Progress(receipt) => RetainedDiffPreflightAdvance::Progress(receipt),
        })
    }

}

/// 📬 Pays for the owner edit, tracks its final Post, and retires the detached owner.
#[derive(Default)]
pub struct RelationshipOwnerPlan {
    proof: RelationshipOwnerProof,
    removal: Option<OpcRelationshipOwnerRemove>,
    receipt: TrackedPost,
}

impl RelationshipOwnerPlan {
    pub fn preflight_quote(&self, body: usize, maximum: u64) -> (RetirementDemand, u64) {
        self.proof.preflight_quote(body, maximum)
    }

    pub fn preflight<D: OpcRelationshipApplySource>(
        &mut self, diff: RetainedCloneRef<'_, D>, before: RetainedCloneRef<'_, D::Base>,
        post: RetainedCloneRef<'_, D::Base>, body: usize, maximum: u64, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedDiffPreflightAdvance, ValueError> {
        self.proof.preflight(diff, before, post, body, maximum, effect)
    }

    pub fn commit_quote(&self) -> (RetirementDemand, u64) {
        let Some(removal) = &self.removal else { return (OpcRelationshipOwnerRemove::birth_demand(), 1); };
        let (mut demand, mut work) = removal.quote(false);
        if removal.final_write() {
            demand.copy_bytes += TrackedPost::demand().copy_bytes;
            work += 1;
        }
        (demand, work)
    }

    pub fn commit<D: OpcRelationshipApplySource>(
        &mut self, diff: RetainedCloneRef<'_, D>, before: RetainedCloneRef<'_, D::Base>, post: &mut D::Base,
        maximum: u64, effect: &mut RetainedAllocationEffect<'_>, capability: ApplyCapability,
    ) -> Result<RetainedCloneStep, ValueError> {
        if !self.receipt.empty() { return Err(changed()); }
        let (demand, work) = self.commit_quote();
        if !granted(effect, demand, work, maximum)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let scan = self.proof.scan.as_ref().ok_or_else(changed)?;
        if scan.authorized(diff, before, effect)?.is_none() { return Err(changed()); }
        let owners = D::relationship_owners_mut(post);
        let Some(removal) = &mut self.removal else {
            let verification = self.proof.verification.as_ref().ok_or_else(changed)?;
            self.removal = OpcRelationshipOwnerRemove::begin(scan, verification, diff, before, owners, effect).result?;
            return Ok(RetainedCloneStep::Progress(self.removal.as_ref().map_or_else(Default::default, |_| progress(demand))));
        };

        if !removal.final_write() { return removal.advance(owners, false, capability, effect).result; }
        let Some(identity) = self.receipt.reserve(effect)? else { return Ok(RetainedCloneStep::Progress(Default::default())); };
        let result = removal.advance(owners, false, capability, effect).result?;
        if matches!(result, RetainedCloneStep::Complete(_)) {
            self.receipt.record(identity);
            return Ok(RetainedCloneStep::Complete(progress(demand)));
        }
        Ok(result)
    }

    pub fn post_demand(&self) -> Option<(RetirementDemand, u64)> {
        (self.receipt.empty() && self.removal.as_ref().is_some_and(OpcRelationshipOwnerRemove::final_write))
            .then_some((TrackedPost::demand(), 2))
    }

    pub fn post_pending(&self) -> bool { self.receipt.pending() }

    pub fn acknowledge<D: OpcRelationshipApplySource>(
        &mut self, diff: RetainedCloneRef<'_, D>, before: RetainedCloneRef<'_, D::Base>, post: &D::Base,
        proof: &OriginalConstructionPostProof<'_>, effect: &mut RetainedAllocationEffect<'_>, recover: bool,
    ) -> Result<RetainedCloneProgress, ValueError> {
        let scan = self.proof.scan.as_ref().ok_or_else(changed)?;
        let removal = self.removal.as_ref().ok_or_else(changed)?;
        self.receipt.acknowledge(proof, effect, recover, |effect| {
            if scan.authorized(diff, before, effect)?.is_none() { return Err(changed()); }
            removal.check_applied(D::relationship_owners(post), effect)
        })
    }

    pub fn empty(&self) -> bool {
        self.proof.empty() && self.removal.is_none() && self.receipt.empty()
    }

    pub fn close_demand(&self) -> Result<RetirementDemand, ValueError> {
        if let Some(removal) = &self.removal {
            if let Some(demand) = removal.release_demand()? { return Ok(demand); }
        }
        Ok(RetirementDemand { copy_bytes: size_of::<Self>(), depth: 1, ..Default::default() })
    }

    pub fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if self.post_pending() { return Err(changed()); }
        if let Some(removal) = &mut self.removal {
            if removal.detached().is_some() { return removal.release(effect).map(|step| RetainedCloneStep::Progress(step.progress())); }
        }
        let demand = self.close_demand()?;
        if !granted(effect, demand, 1, 1)? || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        *self = Self::default();
        Ok(RetainedCloneStep::Progress(progress(demand)))
    }
}

fn scan_units(body: usize, maximum: u64) -> usize {
    body.min(usize::try_from(maximum.saturating_sub(1)).unwrap_or(usize::MAX))
}

fn granted(effect: &RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64, maximum: u64) -> Result<bool, ValueError> {
    Ok(work != 0 && work <= maximum && effect.remaining_work_units()? >= work && retained_clone_grant_admits(effect.grant(), demand))
}

fn progress(demand: RetirementDemand) -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }
}

fn changed() -> ValueError { ValueError::invariant("OPC relationship owner removal changed its original Post") }
