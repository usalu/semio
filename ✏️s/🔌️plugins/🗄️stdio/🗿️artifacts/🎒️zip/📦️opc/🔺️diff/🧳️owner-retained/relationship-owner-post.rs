//! 🔏 Verifies the affected suffix of an original private relationship-owner list.

use super::{relationship_owner_preflight::{OpcRelationshipOwnerIndexEdit, OpcRelationshipOwnerPreflight}, relationship_preflight::OpcRelationshipPreflightSource};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_zip_opc::opc::{OpcRelationship, OpcRelationshipOwners};
use std::mem::size_of;

type Identity = (u64, usize, usize, usize);
const SCAN_LIMIT: usize = 128;

/// 🔍 Binds bounded whole-owner comparison to the exact original Post and outer backing.
pub struct OpcRelationshipOwnerPostCheck {
    diff: Identity,
    before: Identity,
    post: Identity,
    issuer: OriginalSourceTurnIssuerIdentity,
    selected: OpcRelationshipOwnerIndexEdit,
    backing: usize,
    len: usize,
    capacity: usize,
    index: usize,
    row: usize,
    column: usize,
    offset: usize,
    key_done: bool,
}

impl OpcRelationshipOwnerPostCheck {
    /// 📏 Quotes a bounded owner/row byte comparison turn.
    pub fn quote(maximum: usize) -> (RetirementDemand, u64) {
        let units = maximum.min(SCAN_LIMIT);
        if units == 0 { return (RetirementDemand::default(), 0); }
        (RetirementDemand { copy_bytes: size_of::<Option<Self>>(), depth: 1, ..Default::default() }, units as u64 + 1)
    }

    /// ⏭ Compares keys and nested relationship rows from the affected owner rank onward.
    pub fn advance<D: OpcRelationshipPreflightSource>(
        state: &mut Option<Self>, scan: &OpcRelationshipOwnerPreflight, diff: RetainedCloneRef<'_, D>,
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
            let originals = D::relationship_owners(before.get()).as_rows();
            let candidate_owners = D::relationship_owners(post.get());
            let candidates = candidate_owners.as_rows();
            if originals.len() != candidates.len() { return Err(changed()); }
            let issuer = effect.work_source_turn().ok_or_else(changed)?.issuer();
            let current = state.get_or_insert_with(|| Self {
                diff: diff.reference_identity(), before: before.reference_identity(), post: post.reference_identity(), issuer, selected,
                backing: candidates.as_ptr() as usize, len: candidates.len(), capacity: candidate_owners.owner_capacity(),
                index: match selected { OpcRelationshipOwnerIndexEdit::Insert(at) | OpcRelationshipOwnerIndexEdit::Remove(at) => at },
                row: 0, column: 0, offset: 0, key_done: false,
            });
            current.check(diff, before, candidate_owners, selected, effect)?;
            if current.post != post.reference_identity() { return Err(changed()); }
            for _ in 0..maximum.min(SCAN_LIMIT) {
                if current.index == current.len { break; }
                let (old, new) = (&originals[current.index], &candidates[current.index]);
                if !current.key_done {
                    if old.1.len() != new.1.len() { return Err(changed()); }
                    current.key_done = compare_byte(old.0.as_bytes(), new.0.as_bytes(), &mut current.offset)?;
                    continue;
                }
                if current.row == old.1.len() {
                    current.index += 1;
                    current.row = 0;
                    current.key_done = false;
                    continue;
                }
                let (old, new) = (&old.1[current.row], &new.1[current.row]);
                if current.column == 3 {
                    if old.target_mode != new.target_mode { return Err(changed()); }
                    current.row += 1;
                    current.column = 0;
                } else if compare_byte(field(old, current.column), field(new, current.column), &mut current.offset)? {
                    current.column += 1;
                }
            }
            Ok(current.index == current.len)
        })().map_err(|error: ValueError| error.with_retained_progress(receipt))?;
        Ok(if compared { RetainedCloneStep::Complete(receipt) } else { RetainedCloneStep::Progress(receipt) })
    }

    /// 🛡 Reauthorizes use of the exact verified original sorted owner backing.
    pub fn check_candidate<D: OpcRelationshipPreflightSource>(
        &self, scan: &OpcRelationshipOwnerPreflight, diff: RetainedCloneRef<'_, D>,
        before: RetainedCloneRef<'_, D::Base>, post: &OpcRelationshipOwners,
        effect: &RetainedAllocationEffect<'_>,
    ) -> Result<OpcRelationshipOwnerIndexEdit, ValueError> {
        let selected = scan.authorized(diff, before, effect)?.ok_or_else(changed)?;
        self.check(diff, before, post, selected, effect)?;
        if self.index != self.len { return Err(changed()); }
        Ok(selected)
    }

    pub(crate) fn rebind_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: 2 * size_of::<usize>(), depth: 1, ..Default::default() }
    }

    /// 🔄 Binds the exact installed replacement of the verified sorted owner list.
    pub fn rebind_growth(
        &mut self, growth: &super::relationship_owner_growth::OpcRelationshipOwnerGrowth,
        post: &OpcRelationshipOwners, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if self.index != self.len || !growth.validates_rebind(self.selected, (self.backing, self.len), self.diff, self.before, post, effect)? {
            return Err(changed());
        }
        let demand = Self::rebind_demand();
        if !retained_clone_grant_admits(effect.grant(), demand)
            || effect.remaining_work_units()? < 1 || !effect.performed(1)?
        { return Ok(None); }
        self.backing = post.as_rows().as_ptr() as usize;
        self.capacity = post.owner_capacity();
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }

    fn check<D: OpcRelationshipPreflightSource>(
        &self, diff: RetainedCloneRef<'_, D>, before: RetainedCloneRef<'_, D::Base>,
        post: &OpcRelationshipOwners, selected: OpcRelationshipOwnerIndexEdit,
        effect: &RetainedAllocationEffect<'_>,
    ) -> Result<(), ValueError> {
        if diff.reference_identity() != self.diff || before.reference_identity() != self.before
            || effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer)
            || selected != self.selected || post.owner_count() != self.len || post.as_rows().as_ptr() as usize != self.backing
            || post.owner_capacity() != self.capacity
        { return Err(changed()); }
        Ok(())
    }
}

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

fn changed() -> ValueError { ValueError::invariant("OPC relationship owner edit changed its original Post") }
