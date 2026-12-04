//! 🔄 Applies verified existing-owner relationship moves and removals.

use super::relationship_post::OpcRelationshipPostCheck;
use super::relationship_preflight::{OpcRelationshipPreflight, OpcRelationshipPreflightSource, OpcRelationshipRowEdit};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_zip_opc::opc::{OpcRelationship, OpcRelationshipOwners};
use std::mem::{ManuallyDrop, size_of};

type RowIdentity = (usize, usize, usize, usize, usize, usize);

/// 🧺 Retains a reversible row movement and any removed relationship allocation.
pub struct OpcRelationshipPhysicalEdit {
    owner: usize,
    issuer: OriginalSourceTurnIssuerIdentity,
    backing: usize,
    owner_key: (usize, usize),
    groups: usize,
    len: usize,
    row: RowIdentity,
    from: usize,
    to: usize,
    current: usize,
    removing: bool,
    reversing: bool,
    displaced: ManuallyDrop<Option<OpcRelationship>>,
    released: bool,
}

impl OpcRelationshipPhysicalEdit {
    /// 📦 Quotes placement of the fixed physical owner.
    pub fn birth_demand() -> RetirementDemand { fixed(size_of::<Option<Self>>()) }

    /// 📥 Admits the exact verified original edit and private candidate allocation.
    pub fn begin<D: OpcRelationshipPreflightSource>(
        scan: &OpcRelationshipPreflight, verification: &OpcRelationshipPostCheck,
        diff: RetainedCloneRef<'_, D>, before: RetainedCloneRef<'_, D::Base>,
        post: &OpcRelationshipOwners, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<Self>> {
        let start = effect.performed_work();
        let result = (|| {
            if !retained_clone_grant_admits(effect.grant(), Self::birth_demand())
                || effect.remaining_work_units()? < 1 || !effect.performed(1)? { return Ok(None); }
            let selected = verification.check_candidate(scan, diff, before, post, effect)?;
            let (key, rows) = post.groups().nth(selected.owner).ok_or_else(changed)?;
            let (from, to, removing) = match selected.edit {
                OpcRelationshipRowEdit::Move { from, to } => (from, to, false),
                OpcRelationshipRowEdit::Remove(from) => (from, rows.len().checked_sub(1).ok_or_else(changed)?, true),
                _ => return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "relationship edit is not a move or removal")),
            };
            let row = rows.get(from).ok_or_else(changed)?;
            Ok(Some(Self {
                owner: selected.owner, issuer: effect.work_source_turn().ok_or_else(changed)?.issuer(),
                backing: rows.as_ptr() as usize, owner_key: (key.as_ptr() as usize, key.len()), groups: post.owner_count(), len: rows.len(), row: row_identity(row),
                from, to, current: from, removing, reversing: false,
                displaced: ManuallyDrop::new(None), released: false,
            }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - start }
    }

    /// 📬 Selects the final operation that must receive tracked physical Post custody.
    pub fn final_write(&self) -> bool {
        !self.reversing && !self.released && self.displaced.is_none()
            && if self.removing { self.current == self.to } else { self.current.abs_diff(self.to) == 1 }
    }

    /// ✅ Reports completion of a forward movement or removal.
    pub fn complete(&self) -> bool {
        !self.reversing && !self.released && if self.removing { self.displaced.is_some() } else { self.current == self.to }
    }

    /// ✅ Reports a physically applied move or held removal.
    pub fn applied(&self) -> bool { self.complete() }

    /// 🛡 Validates the exact applied candidate on its original issuer.
    pub fn check_applied(&self, post: &OpcRelationshipOwners, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        self.check(post, effect)?;
        if !self.applied() { return Err(changed()); }
        Ok(())
    }

    /// 📏 Quotes one adjacent swap or exact held-row transfer.
    pub fn quote(&self, reverse: bool) -> (RetirementDemand, u64) {
        if self.released { return (RetirementDemand::default(), 0); }
        if self.removing && if reverse { self.displaced.is_some() } else { self.final_write() } {
            return (fixed(2 * size_of::<Option<OpcRelationship>>() + size_of::<bool>() + size_of::<usize>()), 2);
        }
        if self.displaced.is_some() || self.current == if reverse { self.from } else { self.to } {
            return (RetirementDemand::default(), 0);
        }
        (fixed(3 * size_of::<OpcRelationship>() + size_of::<usize>() + size_of::<bool>()), 2)
    }

    /// ⏭ Pays for one reversible swap or the final exact row transfer.
    pub fn advance(&mut self, post: &mut OpcRelationshipOwners, reverse: bool, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep> {
        let start = effect.performed_work();
        let result = (|| {
            if self.released || !reverse && self.reversing { return Err(changed()); }
            self.check(post, effect)?;
            if self.displaced.is_some() && !reverse { return Ok(RetainedCloneStep::Complete(Default::default())); }
            let (demand, work) = self.quote(reverse);
            if work == 0 { return Ok(RetainedCloneStep::Complete(Default::default())); }
            if !retained_clone_grant_admits(effect.grant(), demand)
                || effect.remaining_work_units()? < work || !effect.performed(work)? {
                return Ok(RetainedCloneStep::Progress(Default::default()));
            }
            let rows = rows_mut(post, self.owner)?;
            if self.displaced.is_some() {
                rows.push(self.displaced.take().ok_or_else(changed)?);
                self.reversing = true;
            } else if self.removing && !reverse && self.current == self.to {
                *self.displaced = rows.pop();
            } else {
                let target = if reverse { self.from } else { self.to };
                let neighbor = if self.current < target { self.current + 1 } else { self.current - 1 };
                rows.swap(self.current, neighbor);
                self.current = neighbor;
                if reverse { self.reversing = true; }
            }
            let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
            let done = if reverse { self.displaced.is_none() && self.current == self.from } else { self.complete() };
            Ok(if done { RetainedCloneStep::Complete(receipt) } else { RetainedCloneStep::Progress(receipt) })
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - start }
    }

    /// 🧾 Borrows the exact relationship removed from the candidate.
    pub fn displaced(&self) -> Option<&OpcRelationship> { self.displaced.as_ref() }

    /// 📏 Quotes release of the original detached row after Post settlement.
    pub fn release_demand(&self) -> Result<Option<RetirementDemand>, ValueError> {
        let Some(row) = self.displaced() else { return Ok(None); };
        let release_bytes = row.id.capacity().checked_add(row.rel_type.capacity()).and_then(|n| n.checked_add(row.target.capacity())).ok_or_else(changed)?;
        Ok(Some(RetirementDemand { release_bytes, ..fixed(2 * size_of::<Option<OpcRelationship>>()) }))
    }

    /// ♻ Retires the detached allocation without borrowing mutable Post.
    pub fn release(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(changed()); }
        let demand = self.release_demand()?.ok_or_else(changed)?;
        if !retained_clone_grant_admits(effect.grant(), demand)
            || effect.remaining_work_units()? < 1 || !effect.performed(1)? {
            return Ok(RetainedCloneStep::Progress(Default::default()));
        }
        drop(self.displaced.take());
        self.released = true;
        Ok(RetainedCloneStep::Progress(RetainedCloneProgress {
            copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default()
        }))
    }

    fn check(&self, post: &OpcRelationshipOwners, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        let (key, rows) = post.groups().nth(self.owner).ok_or_else(changed)?;
        let detached = self.displaced.is_some();
        if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer)
            || post.owner_count() != self.groups || (key.as_ptr() as usize, key.len()) != self.owner_key
            || rows.as_ptr() as usize != self.backing || rows.len() != self.len - usize::from(detached)
            || if detached { self.displaced.as_ref().map(row_identity) != Some(self.row) }
               else { rows.get(self.current).map(row_identity) != Some(self.row) }
        { return Err(changed()); }
        Ok(())
    }
}

impl Drop for OpcRelationshipPhysicalEdit {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.displaced.is_none(), "displaced OPC relationship requires paid release");
        if self.displaced.is_none() { unsafe { ManuallyDrop::drop(&mut self.displaced) } }
    }
}

fn rows_mut(owners: &mut OpcRelationshipOwners, index: usize) -> Result<&mut Vec<OpcRelationship>, ValueError> {
    owners.group_at_mut(index).map(|(_, rows)| rows).ok_or_else(changed)
}
fn row_identity(row: &OpcRelationship) -> RowIdentity {
    (row.id.as_ptr() as usize, row.id.len(), row.rel_type.as_ptr() as usize, row.rel_type.len(), row.target.as_ptr() as usize, row.target.len())
}
fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn changed() -> ValueError { ValueError::invariant("relationship physical edit changed its original candidate or issuer") }
