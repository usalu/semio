//! 📥 Inserts one funded owner into its verified sorted private Post.

use super::{relationship_owner_growth::owner_release_demand, relationship_owner_post::OpcRelationshipOwnerPostCheck, relationship_owner_preflight::{OpcRelationshipOwnerIndexEdit, OpcRelationshipOwnerPreflight}, relationship_preflight::OpcRelationshipPreflightSource};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneRef, retained_clone_grant_admits}};
use semio_os_kernel::ApplyCapability;
use semio_s_artifact_stdio_zip_opc::opc::{OpcRelationship, OpcRelationshipOwners, diff::OpcOwnerRow};
use std::mem::{ManuallyDrop, size_of};

type Owner = (String, Vec<OpcRelationship>);
type OwnerIdentity = (usize, usize, usize, usize);

/// 🗂️ Holds a staged owner until its paid sorted insertion, or returns it on compensation.
pub struct OpcRelationshipOwnerInsert {
    index: usize,
    length: usize,
    current: usize,
    backing: usize,
    issuer: OriginalSourceTurnIssuerIdentity,
    identity: OwnerIdentity,
    held: ManuallyDrop<Option<Owner>>,
    applied: bool,
    reversing: bool,
    retiring: bool,
}

impl OpcRelationshipOwnerInsert {
    /// 📏 Quotes movement of the funded authored owner into the private insertion controller.
    pub fn birth_demand() -> RetirementDemand {
        fixed(2 * size_of::<Option<Self>>() + 2 * size_of::<Option<OpcOwnerRow>>())
    }

    pub(crate) fn begin<D: OpcRelationshipPreflightSource>(
        verification: &OpcRelationshipOwnerPostCheck, scan: &OpcRelationshipOwnerPreflight,
        diff: RetainedCloneRef<'_, D>, before: RetainedCloneRef<'_, D::Base>,
        post: &OpcRelationshipOwners, authored: &mut Option<OpcOwnerRow>,
        output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneStep, ValueError> {
        if output.is_some() || authored.is_none() { return Err(changed()); }
        let OpcRelationshipOwnerIndexEdit::Insert(index) = verification.check_candidate(scan, diff, before, post, effect)? else {
            return Err(changed());
        };
        let rows = post.as_rows();
        if index > rows.len() || rows.len() == post.owner_capacity() { return Err(changed()); }
        let issuer = effect.work_source_turn().ok_or_else(changed)?.issuer();
        let demand = Self::birth_demand();
        if !paid(effect, demand, 1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let row = authored.take().expect("checked authored owner");
        let held = (row.owner, row.relationships);
        *output = Some(Self {
            index, length: rows.len(), current: rows.len(), backing: rows.as_ptr() as usize, issuer,
            identity: owner_identity(&held), held: ManuallyDrop::new(Some(held)),
            applied: false, reversing: false, retiring: false,
        });
        Ok(RetainedCloneStep::Complete(progress(demand)))
    }

    /// 📬 Selects the single final physical action covered by the tracked Post.
    pub fn final_write(&self) -> bool {
        !self.applied && !self.reversing && !self.retiring && if self.held.is_some() {
            self.index == self.length
        } else {
            self.current == self.index + 1
        }
    }

    /// ✅ Reports that the exact authored owner occupies its approved sorted coordinate.
    pub fn applied(&self) -> bool { self.applied && !self.reversing && !self.retiring }

    /// ↩️ Reports compensation of every paid physical edit.
    pub fn restored(&self) -> bool { self.reversing && self.held.is_some() && !self.retiring }

    /// 📏 Quotes one adjacent swap or exact owner transfer.
    pub fn quote(&self) -> (RetirementDemand, u64) {
        (fixed(3 * size_of::<Owner>() + 2 * size_of::<usize>() + 2 * size_of::<bool>()), 2)
    }

    /// ⏭ Performs one paid append, swap, or compensating swap or transfer.
    pub fn advance(&mut self, post: &mut OpcRelationshipOwners, reverse: bool, capability: ApplyCapability, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if self.retiring || !reverse && (self.applied || self.reversing) || reverse && self.restored() { return Err(changed()); }
        self.check(post, effect)?;
        let (demand, work) = self.quote();
        if !paid(effect, demand, work)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let receipt = progress(demand);
        if reverse {
            self.reversing = true;
            if self.held.is_none() {
                if self.current == self.length {
                    *self.held = post.pop_owner_for_apply(capability);
                    self.applied = false;
                } else {
                    if !post.swap_adjacent_for_apply(self.current, capability) { return Err(changed().with_retained_progress(receipt)); }
                    self.current += 1;
                }
            }
        } else if let Some(row) = self.held.take() {
            if let Err(row) = post.push_owner_for_apply(row, capability) {
                *self.held = Some(row);
                return Err(changed().with_retained_progress(receipt));
            }
            self.current = self.length;
            self.applied = self.current == self.index;
        } else {
            let neighbor = self.current - 1;
            if !post.swap_adjacent_for_apply(neighbor, capability) { return Err(changed().with_retained_progress(receipt)); }
            self.current = neighbor;
            self.applied = self.current == self.index;
        }
        Ok(if self.applied() || self.restored() { RetainedCloneStep::Complete(receipt) } else { RetainedCloneStep::Progress(receipt) })
    }

    /// 🛡 Verifies the exact applied row and backing for the tracked Post acknowledgement.
    pub fn check_applied(&self, post: &OpcRelationshipOwners, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if !self.applied() { return Err(changed()); }
        self.check(post, effect)
    }

    /// 📏 Quotes one owned nested release on a candidate abandoned before publication.
    pub fn release_demand(&self) -> Result<Option<RetirementDemand>, ValueError> {
        self.held.as_ref().map(owner_release_demand).transpose()
    }

    /// ♻ Retires one held child or the empty owner under its issuing Source.
    pub fn release(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(changed()); }
        let demand = self.release_demand()?.ok_or_else(changed)?;
        if !paid(effect, demand, 1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        self.retiring = true;
        let (_, rows) = self.held.as_mut().expect("quoted authored owner");
        if rows.is_empty() { drop(self.held.take()); } else { drop(rows.pop()); }
        Ok(RetainedCloneStep::Progress(progress(demand)))
    }

    fn check(&self, post: &OpcRelationshipOwners, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        let rows = post.as_rows();
        if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer)
            || rows.as_ptr() as usize != self.backing || post.owner_capacity() <= self.length
        { return Err(changed()); }
        let valid = if let Some(held) = self.held.as_ref() {
            rows.len() == self.length && owner_identity(held) == self.identity
        } else {
            rows.len() == self.length + 1 && rows.get(self.current).map(owner_identity) == Some(self.identity)
        };
        if !valid { return Err(changed()); }
        Ok(())
    }
}

impl Drop for OpcRelationshipOwnerInsert {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.held.is_none(), "staged relationship owner requires paid retirement");
        if self.held.is_none() { unsafe { ManuallyDrop::drop(&mut self.held) } }
    }
}

fn owner_identity((key, rows): &Owner) -> OwnerIdentity {
    (key.as_ptr() as usize, key.len(), rows.as_ptr() as usize, rows.len())
}

fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }

fn paid(effect: &mut RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64) -> Result<bool, ValueError> {
    Ok(retained_clone_grant_admits(effect.grant(), demand) && effect.remaining_work_units()? >= work && effect.performed(work)?)
}

fn progress(demand: RetirementDemand) -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() }
}

fn changed() -> ValueError { ValueError::invariant("OPC relationship owner insertion changed its original Post") }
