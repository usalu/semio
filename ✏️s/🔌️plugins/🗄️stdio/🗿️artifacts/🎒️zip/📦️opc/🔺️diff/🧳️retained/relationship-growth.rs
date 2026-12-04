//! 🌱 Funds larger storage for one verified existing relationship owner.

use super::{relationship_post::OpcRelationshipPostCheck, relationship_preflight::{OpcRelationshipIndexEdit, OpcRelationshipPreflight, OpcRelationshipPreflightSource, OpcRelationshipRowEdit}, row_storage_growth::PaidRowGrowth};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_zip_opc::opc::{OpcRelationship, OpcRelationshipOwners, OpcTargetMode};
use std::mem::size_of;

type Identity = (u64, usize, usize, usize);

/// 🌿 Holds the original row storage until one retained insertion settles or is discarded.
pub struct OpcRelationshipGrowth {
    selected: OpcRelationshipIndexEdit,
    owner: (usize, usize),
    diff: Identity,
    before: Identity,
    issuer: OriginalSourceTurnIssuerIdentity,
    storage: PaidRowGrowth<OpcRelationship>,
}

impl OpcRelationshipGrowth {
    /// 📏 Quotes custody of the original storage witness.
    pub fn birth_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: 2 * size_of::<Option<Self>>(), depth: 1, ..Default::default() }
    }

    /// 📥 Admits only the exact full-capacity owner from an original verified Post.
    pub fn begin<D: OpcRelationshipPreflightSource>(
        verification: &OpcRelationshipPostCheck, scan: &OpcRelationshipPreflight,
        diff: RetainedCloneRef<'_, D>, before: RetainedCloneRef<'_, D::Base>,
        post: &OpcRelationshipOwners, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneStep, ValueError> {
        if output.is_some() { return Err(changed()); }
        let selected = verification.check_candidate(scan, diff, before, post, effect)?;
        if !matches!(selected.edit, OpcRelationshipRowEdit::Insert(_)) { return Err(changed()); }
        let (owner, rows) = post.groups().nth(selected.owner).ok_or_else(changed)?;
        if rows.len() < rows.capacity() { return Err(changed()); }
        let issuer = effect.work_source_turn().ok_or_else(changed)?.issuer();
        let demand = Self::birth_demand();
        if !retained_clone_grant_admits(effect.grant(), demand)
            || effect.remaining_work_units()? < 1 || !effect.performed(1)?
        { return Ok(RetainedCloneStep::Progress(Default::default())); }
        *output = Some(Self {
            selected, owner: address(owner), diff: diff.reference_identity(), before: before.reference_identity(),
            issuer, storage: PaidRowGrowth::new(rows),
        });
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }

    /// ✅ Reports installation of the larger private vector.
    pub fn installed(&self) -> bool { self.storage.installed() }

    /// 📏 Quotes one paid allocation, row move or backing exchange.
    pub fn quote(&self) -> Result<(RetirementDemand, u64), ValueError> { self.storage.quote() }

    /// ⏭ Moves one row or exchanges the fully staged replacement into the private owner.
    pub fn advance(&mut self, post: &mut OpcRelationshipOwners, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let rows = self.rows(post, effect)?;
        self.storage.advance(rows, || OpcRelationship {
            id: String::new(), rel_type: String::new(), target: String::new(), target_mode: OpcTargetMode::Internal,
        }, effect)
    }

    /// 📏 Quotes exact compensation while the original private candidate is available.
    pub fn reverse_quote(&self) -> Result<(RetirementDemand, u64), ValueError> { self.storage.reverse_quote() }

    /// ↩️ Returns the original row owners and exact original vector one turn at a time.
    pub fn reverse(&mut self, post: &mut OpcRelationshipOwners, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let rows = self.rows(post, effect)?;
        self.storage.reverse(rows, effect)
    }

    /// 📏 Quotes release of one detached row or its now empty vector.
    pub fn discard_quote(&self) -> Result<(RetirementDemand, u64), ValueError> { self.storage.discard_quote(released_row_bytes) }

    /// ♻ Retires detached storage after the original Post settles or enters cancellation.
    pub fn discard(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        self.check_issuer(effect)?;
        self.storage.discard(released_row_bytes, effect)
    }

    pub(crate) fn validates_rebind(
        &self, selected: OpcRelationshipIndexEdit, owner: (usize, usize), rows: (usize, usize),
        diff: Identity, before: Identity, post: &OpcRelationshipOwners, effect: &RetainedAllocationEffect<'_>,
    ) -> Result<bool, ValueError> {
        self.check_issuer(effect)?;
        let (key, candidate) = post.groups().nth(self.selected.owner).ok_or_else(changed)?;
        Ok(self.owner == owner && address(key) == owner && self.selected == selected && self.diff == diff && self.before == before
            && self.storage.verifies_install(rows.0, rows.1, candidate))
    }

    fn check_issuer(&self, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(changed()); }
        Ok(())
    }

    fn rows<'a>(&self, post: &'a mut OpcRelationshipOwners, effect: &RetainedAllocationEffect<'_>) -> Result<&'a mut Vec<OpcRelationship>, ValueError> {
        self.check_issuer(effect)?;
        let (key, rows) = post.group_at_mut(self.selected.owner).ok_or_else(changed)?;
        if address(key) != self.owner { return Err(changed()); }
        Ok(rows)
    }
}

fn address(text: &str) -> (usize, usize) { (text.as_ptr() as usize, text.len()) }

fn released_row_bytes(row: &OpcRelationship) -> Result<usize, ValueError> {
    row.id.capacity().checked_add(row.rel_type.capacity()).and_then(|bytes| bytes.checked_add(row.target.capacity())).ok_or_else(changed)
}

fn changed() -> ValueError { ValueError::invariant("OPC relationship capacity changed its original Post") }
