//! 🔏 Verifies the affected row range of one private OPC relationship owner.

use super::relationship_preflight::{OpcRelationshipIndexEdit, OpcRelationshipPreflight, OpcRelationshipPreflightSource, OpcRelationshipRowEdit};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_zip_opc::opc::{OpcRelationship, OpcRelationshipOwners};
use std::{mem::size_of, ops::Range};

type Identity = (u64, usize, usize, usize);
const SCAN_LIMIT: usize = 128;

/// 🔍 Binds bounded row equality to the exact original Post and existing owner allocation.
pub struct OpcRelationshipPostCheck {
    diff: Identity,
    before: Identity,
    post: Identity,
    issuer: OriginalSourceTurnIssuerIdentity,
    selected: OpcRelationshipIndexEdit,
    owner: (usize, usize),
    rows: (usize, usize),
    capacity: usize,
    groups: usize,
    remaining: Range<usize>,
    column: usize,
    offset: usize,
    owner_ready: bool,
}

impl OpcRelationshipPostCheck {
    /// 📏 Quotes bounded byte comparisons and storage of their cursor.
    pub fn quote(maximum: usize) -> (RetirementDemand, u64) {
        let units = maximum.min(SCAN_LIMIT);
        if units == 0 { return (RetirementDemand::default(), 0); }
        (RetirementDemand { copy_bytes: size_of::<Option<Self>>(), depth: 1, ..Default::default() }, units as u64 + 1)
    }

    /// ⏭ Compares owner identity and affected rows in the original candidate before mutation.
    pub fn advance<D: OpcRelationshipPreflightSource>(
        state: &mut Option<Self>, scan: &OpcRelationshipPreflight, diff: RetainedCloneRef<'_, D>,
        before: RetainedCloneRef<'_, D::Base>, post: RetainedCloneRef<'_, D::Base>,
        maximum: usize, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneStep, ValueError> {
        let (demand, work) = Self::quote(maximum);
        if work == 0 || !retained_clone_grant_admits(effect.grant(), demand)
            || effect.remaining_work_units()? < work || !effect.performed(work)?
        { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        let compared = (|| {
            let selected = scan.authorized(diff, before, effect)?.ok_or_else(changed)?;
            let originals = D::relationship_owners(before.get());
            let candidates = D::relationship_owners(post.get());
            let (original_owner, original) = group(originals, selected.owner)?;
            let (candidate_owner, candidate) = group(candidates, selected.owner)?;
            if originals.owner_count() != candidates.owner_count() || original.len() != candidate.len() { return Err(changed()); }

            let issuer = effect.work_source_turn().ok_or_else(changed)?.issuer();
            let current = state.get_or_insert_with(|| Self {
                diff: diff.reference_identity(), before: before.reference_identity(), post: post.reference_identity(), issuer, selected,
                owner: owner_address(candidate_owner), rows: row_address(candidate), capacity: candidate.capacity(), groups: candidates.owner_count(),
                remaining: match selected.edit {
                    OpcRelationshipRowEdit::Insert(at) | OpcRelationshipRowEdit::Remove(at) => at..original.len(),
                    OpcRelationshipRowEdit::Modify(at) => at..at + 1,
                    OpcRelationshipRowEdit::Move { from, to } => from.min(to)..from.max(to) + 1,
                },
                column: 0, offset: 0, owner_ready: false,
            });
            current.check(diff, before, candidates, selected, effect)?;
            if current.post != post.reference_identity() { return Err(changed()); }

            for _ in 0..maximum.min(SCAN_LIMIT) {
                if !current.owner_ready {
                    current.owner_ready = compare_byte(original_owner.as_bytes(), candidate_owner.as_bytes(), &mut current.offset)?;
                    continue;
                }
                if current.remaining.is_empty() { break; }
                let index = current.remaining.start;
                let (old, new) = (&original[index], &candidate[index]);
                if current.column == 3 {
                    if old.target_mode != new.target_mode { return Err(changed()); }
                    current.remaining.start += 1;
                    current.column = 0;
                    continue;
                }
                if compare_byte(field(old, current.column), field(new, current.column), &mut current.offset)? {
                    current.column += 1;
                }
            }
            Ok(current.owner_ready && current.remaining.is_empty())
        })().map_err(|error: ValueError| error.with_retained_progress(receipt))?;
        Ok(if compared { RetainedCloneStep::Complete(receipt) } else { RetainedCloneStep::Progress(receipt) })
    }

    /// 🛡 Reauthorizes use of the verified existing owner's private row storage.
    pub fn check_candidate<D: OpcRelationshipPreflightSource>(
        &self, scan: &OpcRelationshipPreflight, diff: RetainedCloneRef<'_, D>,
        before: RetainedCloneRef<'_, D::Base>, post: &OpcRelationshipOwners,
        effect: &RetainedAllocationEffect<'_>,
    ) -> Result<OpcRelationshipIndexEdit, ValueError> {
        let selected = scan.authorized(diff, before, effect)?.ok_or_else(changed)?;
        self.check(diff, before, post, selected, effect)?;
        if !self.owner_ready || !self.remaining.is_empty() { return Err(changed()); }
        Ok(selected)
    }

    pub(crate) fn rebind_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: 3 * size_of::<usize>(), depth: 1, ..Default::default() }
    }

    /// 🔄 Binds the exact installed replacement of the same original owner.
    pub fn rebind_growth(
        &mut self, growth: &super::relationship_growth::OpcRelationshipGrowth,
        post: &OpcRelationshipOwners, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if !self.owner_ready || !self.remaining.is_empty() || post.owner_count() != self.groups
            || !growth.validates_rebind(self.selected, self.owner, self.rows, self.diff, self.before, post, effect)?
        { return Err(changed()); }
        let demand = Self::rebind_demand();
        if !retained_clone_grant_admits(effect.grant(), demand)
            || effect.remaining_work_units()? < 1 || !effect.performed(1)?
        { return Ok(None); }
        let (_, candidate) = group(post, self.selected.owner)?;
        self.rows = row_address(candidate);
        self.capacity = candidate.capacity();
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }

    pub(crate) fn selection_ready(&self) -> Result<OpcRelationshipIndexEdit, ValueError> {
        if !self.owner_ready || !self.remaining.is_empty() { return Err(changed()); }
        Ok(self.selected)
    }

    pub(crate) fn insertion_requires_growth(&self) -> Result<bool, ValueError> {
        Ok(matches!(self.selection_ready()?.edit, OpcRelationshipRowEdit::Insert(_)) && self.rows.1 == self.capacity)
    }

    fn check<D: OpcRelationshipPreflightSource>(
        &self, diff: RetainedCloneRef<'_, D>, before: RetainedCloneRef<'_, D::Base>,
        post: &OpcRelationshipOwners, selected: OpcRelationshipIndexEdit, effect: &RetainedAllocationEffect<'_>,
    ) -> Result<(), ValueError> {
        if diff.reference_identity() != self.diff || before.reference_identity() != self.before
            || effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer)
            || selected != self.selected || post.owner_count() != self.groups
        { return Err(changed()); }
        let (owner, rows) = group(post, selected.owner)?;
        if owner_address(owner) != self.owner || row_address(rows) != self.rows || rows.capacity() != self.capacity { return Err(changed()); }
        Ok(())
    }
}

fn group(owners: &OpcRelationshipOwners, index: usize) -> Result<(&str, &Vec<OpcRelationship>), ValueError> {
    owners.groups().nth(index).map(|(owner, rows)| (owner.as_str(), rows)).ok_or_else(changed)
}

fn owner_address(owner: &str) -> (usize, usize) { (owner.as_ptr() as usize, owner.len()) }

fn row_address(rows: &[OpcRelationship]) -> (usize, usize) { (rows.as_ptr() as usize, rows.len()) }

fn field(row: &OpcRelationship, column: usize) -> &[u8] {
    match column { 0 => row.id.as_bytes(), 1 => row.rel_type.as_bytes(), _ => row.target.as_bytes() }
}

fn compare_byte(before: &[u8], post: &[u8], offset: &mut usize) -> Result<bool, ValueError> {
    match (before.get(*offset), post.get(*offset)) {
        (Some(a), Some(b)) if a == b => { *offset += 1; Ok(false) }
        (None, None) => { *offset = 0; Ok(true) }
        _ => Err(changed()),
    }
}

fn changed() -> ValueError { ValueError::invariant("OPC relationship edit changed its original Post") }
