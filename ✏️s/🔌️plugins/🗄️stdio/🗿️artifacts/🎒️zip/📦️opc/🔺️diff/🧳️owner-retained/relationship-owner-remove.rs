//! 🗂️ Removes one verified relationship owner with reversible paid shifts.

use super::relationship_owner_post::OpcRelationshipOwnerPostCheck;
use super::relationship_owner_preflight::{OpcRelationshipOwnerIndexEdit, OpcRelationshipOwnerPreflight};
use super::relationship_preflight::OpcRelationshipPreflightSource;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneRef, retained_clone_grant_admits}};
use semio_os_kernel::ApplyCapability;
use semio_s_artifact_stdio_zip_opc::opc::{OpcRelationship, OpcRelationshipOwners};
use std::mem::{ManuallyDrop, size_of};

type Owner = (String, Vec<OpcRelationship>);
type OwnerIdentity = (usize, usize, usize, usize);

/// 🧺 Retains a reversible whole-owner movement and detached nested allocations.
pub struct OpcRelationshipOwnerRemove {
    issuer: OriginalSourceTurnIssuerIdentity,
    backing: usize,
    len: usize,
    owner: OwnerIdentity,
    from: usize,
    current: usize,
    reversing: bool,
    retiring: bool,
    held: ManuallyDrop<Option<Owner>>,
}

impl OpcRelationshipOwnerRemove {
    /// 📦 Quotes placement of the fixed removal owner.
    pub fn birth_demand() -> RetirementDemand { fixed(size_of::<Option<Self>>()) }

    /// 📥 Admits the exact verified original owner and candidate allocation.
    pub fn begin<D: OpcRelationshipPreflightSource>(
        scan: &OpcRelationshipOwnerPreflight, verification: &OpcRelationshipOwnerPostCheck,
        diff: RetainedCloneRef<'_, D>, before: RetainedCloneRef<'_, D::Base>,
        post: &OpcRelationshipOwners, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<Self>> {
        let start = effect.performed_work();
        let result = (|| {
            if !paid(effect, Self::birth_demand(), 1)? || !effect.performed(1)? { return Ok(None); }
            let OpcRelationshipOwnerIndexEdit::Remove(from) = verification.check_candidate(scan, diff, before, post, effect)? else { return Err(changed()); };
            let rows = post.as_rows();
            let owner = rows.get(from).ok_or_else(changed)?;
            Ok(Some(Self {
                issuer: effect.work_source_turn().ok_or_else(changed)?.issuer(),
                backing: rows.as_ptr() as usize, len: rows.len(), owner: owner_identity(owner),
                from, current: from, reversing: false, retiring: false, held: ManuallyDrop::new(None),
            }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - start }
    }

    /// 📬 Selects the final pop requiring tracked physical Post custody.
    pub fn final_write(&self) -> bool {
        !self.reversing && !self.retiring && self.held.is_none() && self.current + 1 == self.len
    }

    /// ✅ Reports a removed owner whose original allocations remain held.
    pub fn applied(&self) -> bool { !self.reversing && !self.retiring && self.held.is_some() }

    /// 🛡 Verifies the exact applied candidate and held original owner.
    pub fn check_applied(&self, post: &OpcRelationshipOwners, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        self.check(post, effect)?;
        if !self.applied() { return Err(changed()); }
        Ok(())
    }

    /// 📏 Quotes the next adjacent swap or exact owner transfer.
    pub fn quote(&self, reverse: bool) -> (RetirementDemand, u64) {
        if self.retiring { return (RetirementDemand::default(), 0); }
        if if reverse { self.held.is_some() } else { self.final_write() } {
            return (fixed(2 * size_of::<Option<Owner>>() + size_of::<usize>() + size_of::<bool>()), 2);
        }
        if self.held.is_some() || self.current == if reverse { self.from } else { self.len - 1 } {
            return (RetirementDemand::default(), 0);
        }
        (fixed(3 * size_of::<Owner>() + size_of::<usize>() + size_of::<bool>()), 2)
    }

    /// ⏭ Pays for one reversible swap or the final exact owner transfer.
    pub fn advance(&mut self, post: &mut OpcRelationshipOwners, reverse: bool, capability: ApplyCapability, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep> {
        let start = effect.performed_work();
        let result = (|| {
            if self.retiring || !reverse && self.reversing { return Err(changed()); }
            self.check(post, effect)?;
            if self.held.is_some() && !reverse { return Ok(RetainedCloneStep::Complete(Default::default())); }
            let (demand, work) = self.quote(reverse);
            if work == 0 { return Ok(RetainedCloneStep::Complete(Default::default())); }
            if !paid(effect, demand, work)? || !effect.performed(work)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            if self.held.is_some() {
                let owner = self.held.take().ok_or_else(changed)?;
                if let Err(owner) = post.push_owner_for_apply(owner, capability) {
                    *self.held = Some(owner);
                    return Err(changed());
                }
                self.reversing = true;
            } else if !reverse && self.final_write() {
                *self.held = post.pop_owner_for_apply(capability);
                if self.held.is_none() { return Err(changed()); }
            } else {
                let lower = if reverse { self.current.checked_sub(1).ok_or_else(changed)? } else { self.current };
                if !post.swap_adjacent_for_apply(lower, capability) { return Err(changed()); }
                self.current = if reverse { lower } else { lower + 1 };
                if reverse { self.reversing = true; }
            }
            let receipt = progress(demand);
            let done = if reverse { self.held.is_none() && self.current == self.from } else { self.applied() };
            Ok(if done { RetainedCloneStep::Complete(receipt) } else { RetainedCloneStep::Progress(receipt) })
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - start }
    }

    /// 🧾 Borrows the exact detached owner before paid retirement begins.
    pub fn detached(&self) -> Option<&Owner> { self.held.as_ref() }

    /// 📏 Quotes one nested relationship release or final vector/key release.
    pub fn release_demand(&self) -> Result<Option<RetirementDemand>, ValueError> {
        let Some((key, rows)) = self.held.as_ref() else { return Ok(None); };
        let (copy_bytes, release_bytes) = if let Some(row) = rows.last() {
            let bytes = row.id.capacity().checked_add(row.rel_type.capacity()).and_then(|n| n.checked_add(row.target.capacity())).ok_or_else(changed)?;
            (2 * size_of::<OpcRelationship>() + size_of::<usize>(), bytes)
        } else {
            let bytes = rows.capacity().checked_mul(size_of::<OpcRelationship>()).and_then(|n| n.checked_add(key.capacity())).ok_or_else(changed)?;
            (2 * size_of::<Option<Owner>>(), bytes)
        };
        Ok(Some(RetirementDemand { release_bytes, ..fixed(copy_bytes) }))
    }

    /// ♻ Retires one detached nested owner allocation without mutable Post.
    pub fn release(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(changed()); }
        let demand = self.release_demand()?.ok_or_else(changed)?;
        if !paid(effect, demand, 1)? || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        self.retiring = true;
        let (_, rows) = self.held.as_mut().ok_or_else(changed)?;
        if rows.is_empty() { drop(self.held.take()); } else { drop(rows.pop()); }
        Ok(if self.held.is_none() { RetainedCloneStep::Complete(released(demand)) } else { RetainedCloneStep::Progress(released(demand)) })
    }

    fn check(&self, post: &OpcRelationshipOwners, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        let rows = post.as_rows();
        let detached = self.held.is_some();
        if self.retiring || effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer)
            || rows.as_ptr() as usize != self.backing || rows.len() != self.len - usize::from(detached)
            || if detached { self.held.as_ref().map(owner_identity) != Some(self.owner) }
               else { rows.get(self.current).map(owner_identity) != Some(self.owner) } { return Err(changed()); }
        Ok(())
    }
}

impl Drop for OpcRelationshipOwnerRemove {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.held.is_none(), "detached relationship owner requires paid retirement");
        if self.held.is_none() { unsafe { ManuallyDrop::drop(&mut self.held) } }
    }
}

fn owner_identity(owner: &Owner) -> OwnerIdentity {
    (owner.0.as_ptr() as usize, owner.0.len(), owner.1.as_ptr() as usize, owner.1.len())
}
fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn paid(effect: &RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64) -> Result<bool, ValueError> {
    Ok(work != 0 && effect.remaining_work_units()? >= work && retained_clone_grant_admits(effect.grant(), demand))
}
fn progress(demand: RetirementDemand) -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }
}
fn released(demand: RetirementDemand) -> RetainedCloneProgress {
    RetainedCloneProgress { released_bytes: demand.release_bytes, ..progress(demand) }
}
fn changed() -> ValueError { ValueError::invariant("relationship owner removal changed its original candidate or issuer") }
