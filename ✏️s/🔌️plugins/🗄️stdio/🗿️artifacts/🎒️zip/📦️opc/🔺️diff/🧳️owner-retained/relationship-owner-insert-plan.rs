//! 🌿 Publishes one fully staged owner through its private sorted Post.

use super::{relationship_owner_growth::OpcRelationshipOwnerGrowth, relationship_owner_insert::OpcRelationshipOwnerInsert, relationship_owner_post::OpcRelationshipOwnerPostCheck, relationship_owner_preflight::OpcRelationshipOwnerPreflight, relationship_preflight::OpcRelationshipPreflightSource, tracked_post::TrackedPost};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, native_decoding::OriginalConstructionPostProof, retained_clone::{RetainedCloneRef, retained_clone_grant_admits}};
use semio_os_kernel::ApplyCapability;
use semio_s_artifact_stdio_zip_opc::opc::{OpcRelationshipOwners, diff::OpcOwnerRow};
use std::mem::size_of;

#[derive(Default)]
pub(crate) struct RelationshipOwnerInsertionPlan {
    growth: Option<OpcRelationshipOwnerGrowth>,
    rebound: bool,
    insertion: Option<OpcRelationshipOwnerInsert>,
    receipt: TrackedPost,
}

enum Action { BeginGrowth, Grow, Rebind, BeginInsert, Insert }

impl RelationshipOwnerInsertionPlan {
    fn next(&self, post: &OpcRelationshipOwners) -> Action {
        if self.insertion.is_some() { return Action::Insert; }
        match &self.growth {
            Some(growth) if !growth.installed() => Action::Grow,
            Some(_) if !self.rebound => Action::Rebind,
            None if post.owner_count() == post.owner_capacity() => Action::BeginGrowth,
            _ => Action::BeginInsert,
        }
    }

    pub fn quote(&self, post: &OpcRelationshipOwners) -> Result<(RetirementDemand, u64), ValueError> {
        Ok(match self.next(post) {
            Action::BeginGrowth => (OpcRelationshipOwnerGrowth::birth_demand(), 1),
            Action::Grow => self.growth.as_ref().ok_or_else(changed)?.quote()?,
            Action::Rebind => (rebind_demand(), 1),
            Action::BeginInsert => (OpcRelationshipOwnerInsert::birth_demand(), 1),
            Action::Insert => {
                let insertion = self.insertion.as_ref().ok_or_else(changed)?;
                let (mut demand, mut work) = insertion.quote();
                if insertion.final_write() {
                    demand.copy_bytes += TrackedPost::demand().copy_bytes;
                    work += 1;
                }
                (demand, work)
            }
        })
    }

    pub fn advance<D: OpcRelationshipPreflightSource>(
        &mut self, verification: &mut OpcRelationshipOwnerPostCheck, scan: &OpcRelationshipOwnerPreflight,
        diff: RetainedCloneRef<'_, D>, before: RetainedCloneRef<'_, D::Base>, post: &mut OpcRelationshipOwners,
        staged: &mut Option<OpcOwnerRow>, maximum: u64, effect: &mut RetainedAllocationEffect<'_>, capability: ApplyCapability,
    ) -> Result<RetainedCloneStep, ValueError> {
        if !self.receipt.empty() { return Err(changed()); }
        let (demand, work) = self.quote(post)?;
        if work > maximum || effect.remaining_work_units()? < work || !retained_clone_grant_admits(effect.grant(), demand) {
            return Ok(RetainedCloneStep::Progress(Default::default()));
        }
        let _ = scan.authorized(diff, before, effect)?.ok_or_else(changed)?;
        Ok(match self.next(post) {
            Action::BeginGrowth => RetainedCloneStep::Progress(
                OpcRelationshipOwnerGrowth::begin(verification, scan, diff, before, post, &mut self.growth, effect)?.progress()
            ),
            Action::Grow => RetainedCloneStep::Progress(self.growth.as_mut().ok_or_else(changed)?.advance(post, capability, effect)?.progress()),
            Action::Rebind => {
                let result = verification.rebind_growth(self.growth.as_ref().ok_or_else(changed)?, post, effect)?;
                if result.is_some() { self.rebound = true; }
                RetainedCloneStep::Progress(result.map_or_else(Default::default, |_| progress(demand)))
            }
            Action::BeginInsert => RetainedCloneStep::Progress(
                OpcRelationshipOwnerInsert::begin(verification, scan, diff, before, post, staged, &mut self.insertion, effect)?.progress()
            ),
            Action::Insert => {
                let insertion = self.insertion.as_mut().ok_or_else(changed)?;
                if !insertion.final_write() { return insertion.advance(post, false, capability, effect); }
                let Some(identity) = self.receipt.reserve(effect)? else { return Ok(RetainedCloneStep::Progress(Default::default())); };
                let step = insertion.advance(post, false, capability, effect)?;
                if matches!(step, RetainedCloneStep::Complete(_)) {
                    self.receipt.record(identity);
                    RetainedCloneStep::Complete(progress(demand))
                } else { step }
            }
        })
    }

    pub fn post_demand(&self) -> Option<(RetirementDemand, u64)> {
        (self.receipt.empty() && self.insertion.as_ref().is_some_and(OpcRelationshipOwnerInsert::final_write))
            .then_some((TrackedPost::demand(), 2))
    }

    pub fn post_pending(&self) -> bool { self.receipt.pending() }

    pub(crate) fn holds_staged_row(&self) -> bool { self.insertion.is_some() }

    pub fn acknowledge<D: OpcRelationshipPreflightSource>(
        &mut self, scan: &OpcRelationshipOwnerPreflight, diff: RetainedCloneRef<'_, D>, before: RetainedCloneRef<'_, D::Base>,
        post: &OpcRelationshipOwners, proof: &OriginalConstructionPostProof<'_>, effect: &mut RetainedAllocationEffect<'_>, recover: bool,
    ) -> Result<RetainedCloneProgress, ValueError> {
        let insertion = self.insertion.as_ref().ok_or_else(changed)?;
        self.receipt.acknowledge(proof, effect, recover, |effect| {
            if scan.authorized(diff, before, effect)?.is_none() { return Err(changed()); }
            insertion.check_applied(post, effect)
        })
    }

    pub fn empty(&self) -> bool { self.growth.is_none() && !self.rebound && self.insertion.is_none() && self.receipt.empty() }

    pub fn close_demand(&self) -> Result<RetirementDemand, ValueError> {
        if let Some(insertion) = &self.insertion {
            if let Some(demand) = insertion.release_demand()? { return Ok(demand); }
        }
        if let Some(growth) = &self.growth {
            let (demand, work) = growth.discard_quote()?;
            if work != 0 { return Ok(demand); }
        }
        Ok(RetirementDemand { copy_bytes: size_of::<Self>(), depth: 1, ..Default::default() })
    }

    pub fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if self.post_pending() { return Err(changed()); }
        if let Some(insertion) = &mut self.insertion {
            if insertion.release_demand()?.is_some() { return insertion.release(effect); }
        }
        if let Some(growth) = &mut self.growth {
            if growth.discard_quote()?.1 != 0 { return growth.discard(effect); }
        }
        let demand = self.close_demand()?;
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 || !effect.performed(1)? {
            return Ok(RetainedCloneStep::Progress(Default::default()));
        }
        *self = Self::default();
        Ok(RetainedCloneStep::Progress(progress(demand)))
    }
}

fn progress(demand: RetirementDemand) -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }
}

fn rebind_demand() -> RetirementDemand {
    let mut demand = OpcRelationshipOwnerPostCheck::rebind_demand();
    demand.copy_bytes += size_of::<bool>();
    demand
}

fn changed() -> ValueError { ValueError::invariant("OPC relationship owner insertion changed its original Post") }
