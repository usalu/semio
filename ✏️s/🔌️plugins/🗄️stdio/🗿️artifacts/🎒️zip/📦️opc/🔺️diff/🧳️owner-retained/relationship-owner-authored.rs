//! 🪪 Projects the exact authored payload from a proved whole-owner insertion.

use super::{relationship_owner_preflight::{OpcRelationshipOwnerIndexEdit, OpcRelationshipOwnerPreflight}, relationship_preflight::OpcRelationshipPreflightSource};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError, retained_clone::{RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_zip_opc::opc::diff::{OpcDiff, OpcOwnerRow, OpcRelationshipOwnerEdit};
use std::mem::size_of;

/// 📦 Lends the original typed owner row and the authenticated rank of its insertion.
pub struct AuthoredRelationshipOwner<'a> {
    rank: usize,
    row: RetainedCloneRef<'a, OpcOwnerRow>,
}

impl<'a> AuthoredRelationshipOwner<'a> {
    /// 📍 Returns the proved sorted insertion rank.
    pub fn rank(&self) -> usize { self.rank }

    /// 🧬 Lends the exact original row for bounded authored cloning.
    pub fn row(&self) -> RetainedCloneRef<'a, OpcOwnerRow> { self.row }
}

/// 📏 Quotes the original typed projection and its authenticated header.
pub fn authored_owner_quote<D: OpcRelationshipPreflightSource>() -> Result<(RetirementDemand, u64), ValueError> {
    let mut demand = RetainedCloneRef::<D>::projection_demand::<OpcOwnerRow>();
    demand.copy_bytes = demand.copy_bytes.checked_add(size_of::<AuthoredRelationshipOwner<'_>>()).ok_or_else(changed)?;
    demand.depth = demand.depth.max(1);
    let work = RetainedCloneRef::<D>::projection_work_demand(2)?.checked_add(1).ok_or_else(changed)?;
    Ok((demand, work))
}

/// 📥 Projects the owner payload without copying its key or any child relationship.
pub fn project_authored_owner<'a, D: OpcRelationshipPreflightSource>(
    scan: &OpcRelationshipOwnerPreflight, diff: RetainedCloneRef<'a, D>, before: RetainedCloneRef<'_, D::Base>,
    effect: &mut RetainedAllocationEffect<'_>,
) -> RetainedWorkOutcome<Option<(AuthoredRelationshipOwner<'a>, RetainedCloneProgress)>> {
    let start = effect.performed_work();
    let result = (|| {
        let (demand, work) = authored_owner_quote::<D>()?;
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work { return Ok(None); }
        let Some(OpcRelationshipOwnerIndexEdit::Insert(rank)) = scan.authorized(diff, before, effect)? else { return Err(changed()); };
        if !effect.performed(work)? { return Ok(None); }
        let header = RetainedCloneProgress {
            copied_items: 1, copied_bytes: size_of::<AuthoredRelationshipOwner<'_>>(), ..Default::default()
        };
        let projected = diff.project_paid(0, 2, work - 1, effect.grant(), |original| {
            let result = match original.relationship_diff().and_then(OpcDiff::single_relationship_owner_edit) {
                Some(OpcRelationshipOwnerEdit::Insert(insert)) => Ok(&insert.row),
                _ => Err(changed()),
            };
            RetainedWorkOutcome { result, work: 2 }
        });
        if projected.work != u128::from(work - 1) {
            let error = projected.result.err().unwrap_or_else(changed);
            return Err(combine(error, header));
        }
        let (row, projection) = projected.result.map_err(|error| combine(error, header))?.ok_or_else(|| changed().with_retained_progress(header))?;
        let progress = RetainedCloneProgress { copied_items: 1, ..header.saturating_add(projection) };
        Ok(Some((AuthoredRelationshipOwner { rank, row }, progress)))
    })();
    RetainedWorkOutcome { result, work: effect.performed_work() - start }
}

pub(crate) fn borrow_owner_for_quote<'a, D: OpcRelationshipPreflightSource>(
    diff: RetainedCloneRef<'a, D>, rank: usize,
) -> Result<AuthoredRelationshipOwner<'a>, ValueError> {
    let row = diff.try_project(0, |original| {
        match original.relationship_diff().and_then(OpcDiff::single_relationship_owner_edit) {
            Some(OpcRelationshipOwnerEdit::Insert(insert)) if insert.index == rank => Ok(&insert.row),
            _ => Err(changed()),
        }
    })?;
    Ok(AuthoredRelationshipOwner { rank, row })
}

fn combine(error: ValueError, header: RetainedCloneProgress) -> ValueError {
    let progress = RetainedCloneProgress { copied_items: 1, ..header.saturating_add(error.retained_progress()) };
    error.with_retained_progress(progress)
}

fn changed() -> ValueError { ValueError::invariant("authored relationship owner changed its original insertion") }
