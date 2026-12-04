//! 🔗 Drives a retained relationship edit in one private Store Post.

use super::{relationship_insert::OpcRelationshipInsert, relationship_modify::OpcRelationshipModify, relationship_physical::OpcRelationshipPhysicalEdit, relationship_post::OpcRelationshipPostCheck, relationship_preflight::{OpcRelationshipPreflight, OpcRelationshipPreflightSource, OpcRelationshipRowEdit}, tracked_post::TrackedPost};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, native_decoding::OriginalConstructionPostProof, retained_clone::{RetainedCloneRef, retained_clone_grant_admits}};
use semio_os_kernel::RetainedDiffPreflightAdvance;
use semio_s_artifact_stdio_zip_opc::opc::OpcRelationshipOwners;
use std::mem::size_of;

#[path = "relationship-apply-authored.rs"]
mod authored;
use authored::AuthoredPlan;

enum PhysicalEdit {
    Reorder(OpcRelationshipPhysicalEdit),
    Modify(OpcRelationshipModify),
    Insert(OpcRelationshipInsert),
}

impl PhysicalEdit {
    fn final_write(&self) -> bool {
        match self { Self::Reorder(edit) => edit.final_write(), Self::Modify(edit) => edit.final_write(), Self::Insert(edit) => edit.final_step() }
    }

    fn applied(&self) -> bool {
        match self { Self::Reorder(edit) => edit.applied(), Self::Modify(edit) => edit.applied(), Self::Insert(edit) => edit.complete() }
    }

    fn quote(&self) -> (RetirementDemand, u64) {
        match self { Self::Reorder(edit) => edit.quote(false), Self::Modify(edit) => edit.quote(), Self::Insert(edit) => edit.quote() }
    }

    fn advance(&mut self, owners: &mut OpcRelationshipOwners, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        match self { Self::Reorder(edit) => edit.advance(owners, false, effect).result, Self::Modify(edit) => edit.advance(owners, effect).result, Self::Insert(edit) => edit.advance(owners, false, effect) }
    }

    fn check_applied(&self, owners: &OpcRelationshipOwners, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        match self { Self::Reorder(edit) => edit.check_applied(owners, effect), Self::Modify(edit) => edit.check_applied(owners, effect), Self::Insert(edit) => edit.check_applied(owners, effect) }
    }

    fn close_demand(&self) -> Result<Option<RetirementDemand>, ValueError> {
        match self { Self::Reorder(edit) => edit.release_demand(), Self::Modify(edit) => edit.close_demand(), Self::Insert(edit) => edit.release_demand().map(|(demand, work)| (work != 0).then_some(demand)) }
    }

    fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        match self { Self::Reorder(edit) => edit.release(effect), Self::Modify(edit) => edit.close(effect), Self::Insert(edit) => edit.release(effect) }
    }
}

/// 🧭 Projects the private candidate's mutable relationship authority.
pub trait OpcRelationshipApplySource: OpcRelationshipPreflightSource {
    fn relationship_owners_mut(base: &mut Self::Base) -> &mut OpcRelationshipOwners;
}

#[derive(Default)]
/// 📬 Verifies a sparse relationship edit, applies it, and settles its exact tracked Post.
pub struct RelationshipPlan {
    scan: Option<OpcRelationshipPreflight>,
    verification: Option<OpcRelationshipPostCheck>,
    physical: Option<PhysicalEdit>,
    authored: AuthoredPlan,
    receipt: TrackedPost,
}

impl RelationshipPlan {
    pub fn preflight_quote(&self, body: usize, maximum: u64) -> (RetirementDemand, u64) {
        let units = scan_units(body, maximum);
        match &self.scan {
            None => (OpcRelationshipPreflight::birth_demand(), 1),
            Some(scan) if !scan.ready() => scan.quote(units),
            Some(_) => OpcRelationshipPostCheck::quote(units),
        }
    }

    pub fn preflight<D: OpcRelationshipApplySource>(
        &mut self, diff: RetainedCloneRef<'_, D>, before: RetainedCloneRef<'_, D::Base>,
        post: RetainedCloneRef<'_, D::Base>, body: usize, maximum: u64, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedDiffPreflightAdvance, ValueError> {
        let (demand, work) = self.preflight_quote(body, maximum);
        if !granted(effect, demand, work, maximum)? { return Ok(RetainedDiffPreflightAdvance::Progress(Default::default())); }
        let Some(scan) = &mut self.scan else {
            let admitted = OpcRelationshipPreflight::begin(diff, before, effect).result?.ok_or_else(changed)?;
            self.scan = Some(admitted);
            return Ok(RetainedDiffPreflightAdvance::Progress(progress(demand)));
        };
        let units = scan_units(body, maximum);
        if !scan.ready() {
            return scan.advance(diff, before, units, effect).result.map(|step| RetainedDiffPreflightAdvance::Progress(step.progress()));
        }
        let result = OpcRelationshipPostCheck::advance(&mut self.verification, scan, diff, before, post, units, effect)?;
        Ok(match result {
            RetainedCloneStep::Complete(receipt) => RetainedDiffPreflightAdvance::Ready(receipt, true),
            RetainedCloneStep::Progress(receipt) => RetainedDiffPreflightAdvance::Progress(receipt),
        })
    }

    pub fn commit_quote<D: OpcRelationshipApplySource>(&self, _: RetainedCloneRef<'_, D>) -> Result<(RetirementDemand, u64), ValueError> {
        let Some(edit) = &self.physical else {
            let verification = self.verification.as_ref().ok_or_else(changed)?;
            let selected = verification.selection_ready()?;
            return if matches!(selected.edit, OpcRelationshipRowEdit::Insert(_) | OpcRelationshipRowEdit::Modify(_)) {
                self.authored.quote::<D>(verification)
            } else {
                Ok((OpcRelationshipPhysicalEdit::birth_demand(), 1))
            };
        };
        if edit.applied() { return Ok((RetirementDemand { depth: 1, ..Default::default() }, 1)); }
        let (mut demand, mut work) = edit.quote();
        if edit.final_write() {
            demand.copy_bytes += TrackedPost::demand().copy_bytes;
            work += 1;
        }
        Ok((demand, work))
    }

    pub fn commit<D: OpcRelationshipApplySource>(
        &mut self, diff: RetainedCloneRef<'_, D>, before: RetainedCloneRef<'_, D::Base>,
        post: &mut D::Base, maximum: u64, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneStep, ValueError> {
        if !self.receipt.empty() { return Err(changed()); }
        let (demand, work) = self.commit_quote(diff)?;
        if !granted(effect, demand, work, maximum)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let scan = self.scan.as_ref().ok_or_else(changed)?;
        let selected = scan.authorized(diff, before, effect)?.ok_or_else(changed)?;
        let owners = D::relationship_owners_mut(post);
        let Some(edit) = &mut self.physical else {
            let verification = self.verification.as_mut().ok_or_else(changed)?;
            if matches!(selected.edit, OpcRelationshipRowEdit::Insert(_) | OpcRelationshipRowEdit::Modify(_)) {
                let (owner, step) = self.authored.advance(verification, scan, diff, before, owners, effect)?;
                self.physical = owner;
                return Ok(step);
            }
            self.physical = OpcRelationshipPhysicalEdit::begin(scan, verification, diff, before, owners, effect).result?.map(PhysicalEdit::Reorder);
            return Ok(RetainedCloneStep::Progress(self.physical.as_ref().map_or_else(Default::default, |_| progress(demand))));
        };
        if edit.applied() {
            edit.check_applied(owners, effect)?;
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            return Ok(RetainedCloneStep::Complete(Default::default()));
        }
        if !edit.final_write() { return edit.advance(owners, effect); }
        let Some(identity) = self.receipt.reserve(effect)? else { return Ok(RetainedCloneStep::Progress(Default::default())); };
        let result = edit.advance(owners, effect)?;
        if matches!(result, RetainedCloneStep::Complete(_)) {
            self.receipt.record(identity);
            return Ok(RetainedCloneStep::Complete(progress(demand)));
        }
        Ok(result)
    }

    pub fn post_demand(&self) -> Option<(RetirementDemand, u64)> {
        (self.receipt.empty() && self.physical.as_ref().is_some_and(PhysicalEdit::final_write))
            .then_some((TrackedPost::demand(), 2))
    }

    pub fn post_pending(&self) -> bool { self.receipt.pending() }

    pub fn acknowledge<D: OpcRelationshipApplySource>(
        &mut self, diff: RetainedCloneRef<'_, D>, before: RetainedCloneRef<'_, D::Base>, post: &D::Base,
        proof: &OriginalConstructionPostProof<'_>, effect: &mut RetainedAllocationEffect<'_>, recover: bool,
    ) -> Result<RetainedCloneProgress, ValueError> {
        let scan = self.scan.as_ref().ok_or_else(changed)?;
        let edit = self.physical.as_ref().ok_or_else(changed)?;
        self.receipt.acknowledge(proof, effect, recover, |effect| {
            if scan.authorized(diff, before, effect)?.is_none() { return Err(changed()); }
            edit.check_applied(D::relationship_owners(post), effect)
        })
    }

    pub fn empty(&self) -> bool {
        self.scan.is_none() && self.verification.is_none() && self.physical.is_none() && self.authored.empty() && self.receipt.empty()
    }

    pub fn close_demand(&self) -> Result<RetirementDemand, ValueError> {
        if let Some(edit) = &self.physical {
            if let Some(demand) = edit.close_demand()? { return Ok(demand); }
        }
        if let Some(demand) = self.authored.close_demand()? { return Ok(demand); }
        Ok(RetirementDemand { copy_bytes: size_of::<Self>(), depth: 1, ..Default::default() })
    }

    pub fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if self.post_pending() { return Err(changed()); }
        if let Some(edit) = &mut self.physical {
            if edit.close_demand()?.is_some() { return edit.close(effect).map(|step| RetainedCloneStep::Progress(step.progress())); }
        }
        if self.authored.close_demand()?.is_some() { return self.authored.close(effect); }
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

fn changed() -> ValueError { ValueError::invariant("OPC relationship edit changed its original Post") }
