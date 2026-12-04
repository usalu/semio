//! ✍️ Exchanges verified authored fields of one existing OPC relationship.

use super::relationship_authored::{AuthoredRelationshipFields, OpcAuthoredRelationship, OpcStagedRelationshipRow};
use super::relationship_post::OpcRelationshipPostCheck;
use super::relationship_preflight::{OpcRelationshipPreflight, OpcRelationshipPreflightSource, OpcRelationshipRowEdit};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_zip_opc::opc::{OpcRelationship, OpcRelationshipOwners, OpcTargetMode};
use std::mem::{ManuallyDrop, size_of};

type RowIdentity = ((usize, usize), (usize, usize), (usize, usize), OpcTargetMode);

/// 🧺 Owns staged fields, then the displaced original fields of one relationship.
pub struct OpcRelationshipModify {
    owner: usize,
    index: usize,
    issuer: OriginalSourceTurnIssuerIdentity,
    owner_key: (usize, usize),
    groups: usize,
    backing: usize,
    len: usize,
    original: RowIdentity,
    result: Option<RowIdentity>,
    held: ManuallyDrop<Option<OpcAuthoredRelationship>>,
}

impl OpcRelationshipModify {
    /// 📦 Quotes admission and transfer of the fixed owner and staged fields.
    pub fn birth_demand() -> RetirementDemand {
        fixed(size_of::<Option<Self>>() + OpcStagedRelationshipRow::take_demand().copy_bytes)
    }

    /// 📥 Admits one verified modification with its exact original authored fields.
    pub fn begin<D: OpcRelationshipPreflightSource>(
        scan: &OpcRelationshipPreflight, verification: &OpcRelationshipPostCheck,
        diff: RetainedCloneRef<'_, D>, before: RetainedCloneRef<'_, D::Base>,
        post: &OpcRelationshipOwners, source: &AuthoredRelationshipFields<'_>,
        staged: &mut Option<OpcStagedRelationshipRow>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<Self>> {
        let start = effect.performed_work();
        let result = (|| {
            let demand = Self::birth_demand();
            if !funded(effect, demand, 1)? || !effect.performed(1)? { return Ok(None); }
            let selected = verification.check_candidate(scan, diff, before, post, effect)?;
            let OpcRelationshipRowEdit::Modify(index) = selected.edit else { return Err(changed()); };
            let staged_ref = staged.as_ref().ok_or_else(changed)?;
            if selected != source.edit() || selected != staged_ref.location() || !staged_ref.matches(source, effect) { return Err(changed()); }
            let (key, rows) = post.groups().nth(selected.owner).ok_or_else(changed)?;
            let row = rows.get(index).ok_or_else(changed)?;
            let issuer = effect.work_source_turn().ok_or_else(changed)?.issuer();
            let original = row_identity(row);
            let mut staged = staged.take().ok_or_else(changed)?;
            let held = staged.take_prepaid();
            Ok(Some(Self {
                owner: selected.owner, index, issuer, owner_key: (key.as_ptr() as usize, key.len()),
                groups: post.owner_count(), backing: rows.as_ptr() as usize, len: rows.len(),
                original, result: None, held: ManuallyDrop::new(Some(held)),
            }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - start }
    }

    /// 📬 Selects the single tracked physical exchange.
    pub fn final_write(&self) -> bool { self.result.is_none() && self.held.is_some() }

    /// ✅ Reports whether the selected fields have been exchanged.
    pub fn applied(&self) -> bool { self.result.is_some() }

    /// 📏 Quotes the complete fixed-size field exchange.
    pub fn quote(&self) -> (RetirementDemand, u64) {
        if !self.final_write() { return (RetirementDemand::default(), 0); }
        (fixed(size_of::<OpcRelationship>() + 2 * size_of::<OpcAuthoredRelationship>() + size_of::<Option<RowIdentity>>()), 1)
    }

    /// ⏭ Exchanges only authored fields, keeping original untouched fields in place.
    pub fn advance(&mut self, post: &mut OpcRelationshipOwners, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep> {
        let start = effect.performed_work();
        let result = (|| {
            self.check(post, effect)?;
            if self.applied() { return Ok(RetainedCloneStep::Complete(Default::default())); }
            let (demand, work) = self.quote();
            if !funded(effect, demand, work)? || !effect.performed(work)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let (_, rows) = post.group_at_mut(self.owner).ok_or_else(changed)?;
            let row = rows.get_mut(self.index).ok_or_else(changed)?;
            let held = self.held.as_mut().ok_or_else(changed)?;
            if let Some(value) = &mut held.rel_type { std::mem::swap(&mut row.rel_type, value); }
            if let Some(value) = &mut held.target { std::mem::swap(&mut row.target, value); }
            if let Some(value) = &mut held.target_mode { std::mem::swap(&mut row.target_mode, value); }
            self.result = Some(row_identity(row));
            Ok(RetainedCloneStep::Complete(progress(demand)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - start }
    }

    /// 🛡 Validates the exact applied candidate on its original Source issuer.
    pub fn check_applied(&self, post: &OpcRelationshipOwners, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        self.check(post, effect)?;
        if !self.applied() { return Err(changed()); }
        Ok(())
    }

    /// 📏 Quotes source-free release of staged or displaced field allocations.
    pub fn close_demand(&self) -> Result<Option<RetirementDemand>, ValueError> {
        let Some(row) = self.held.as_ref() else { return Ok(None); };
        let release_bytes = [row.id.as_ref(), row.rel_type.as_ref(), row.target.as_ref()].into_iter().flatten()
            .try_fold(0usize, |n, value| n.checked_add(value.capacity())).ok_or_else(changed)?;
        Ok(Some(RetirementDemand { release_bytes, ..fixed(2 * size_of::<Option<OpcAuthoredRelationship>>()) }))
    }

    /// ♻ Retires the held fields without borrowing the original or mutable Post.
    pub fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(changed()); }
        let demand = self.close_demand()?.ok_or_else(changed)?;
        if !funded(effect, demand, 1)? || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        drop(self.held.take());
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress {
            released_bytes: demand.release_bytes, ..progress(demand)
        }))
    }

    fn check(&self, post: &OpcRelationshipOwners, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        let (key, rows) = post.groups().nth(self.owner).ok_or_else(changed)?;
        let row = rows.get(self.index).ok_or_else(changed)?;
        if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer)
            || post.owner_count() != self.groups || (key.as_ptr() as usize, key.len()) != self.owner_key
            || rows.as_ptr() as usize != self.backing || rows.len() != self.len
            || row_identity(row) != self.result.unwrap_or(self.original)
        { return Err(changed()); }
        Ok(())
    }
}

impl Drop for OpcRelationshipModify {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.held.is_none(), "relationship modification requires paid retirement");
        if self.held.is_none() { unsafe { ManuallyDrop::drop(&mut self.held) } }
    }
}

fn row_identity(row: &OpcRelationship) -> RowIdentity {
    ((row.id.as_ptr() as usize, row.id.len()), (row.rel_type.as_ptr() as usize, row.rel_type.len()),
     (row.target.as_ptr() as usize, row.target.len()), row.target_mode)
}
fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn funded(effect: &RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64) -> Result<bool, ValueError> {
    Ok(work != 0 && effect.remaining_work_units()? >= work && retained_clone_grant_admits(effect.grant(), demand))
}
fn progress(demand: RetirementDemand) -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }
}
fn changed() -> ValueError { ValueError::invariant("relationship modification changed its original candidate or authored fields") }
