//! 🗂️ Proves one structural relationship owner edit against its original sorted owners.

use super::relationship_preflight::OpcRelationshipPreflightSource;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_zip_opc::opc::diff::{OpcDiff, OpcRelationshipOwnerEdit};
use std::cmp::Ordering;

type Identity = (u64, usize, usize, usize);
const SCAN_LIMIT: usize = 128;

/// 📐 Gives the proved sorted coordinate of a structural owner edit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpcRelationshipOwnerIndexEdit { Insert(usize), Remove(usize) }

/// 🔎 Checks sorted original owners and unique authored relationship IDs incrementally.
pub struct OpcRelationshipOwnerPreflight {
    diff: Identity,
    base: Identity,
    issuer: OriginalSourceTurnIssuerIdentity,
    row: usize,
    offset: usize,
    sorted: bool,
    matched: Option<usize>,
    rank: usize,
    inner: bool,
    left: usize,
    right: usize,
    ready: bool,
    invalid: bool,
}

impl OpcRelationshipOwnerPreflight {
    /// 🌱 Quotes admission of the fixed cursor and both original coordinates.
    pub fn birth_demand() -> RetirementDemand { fixed(std::mem::size_of::<Option<Self>>()) }

    /// 📥 Admits the exact original structural diff, base and Source issuer.
    pub fn begin<D: OpcRelationshipPreflightSource>(diff: RetainedCloneRef<'_, D>, base: RetainedCloneRef<'_, D::Base>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<Self>> {
        let start = effect.performed_work();
        let result = (|| {
            if !retained_clone_grant_admits(effect.grant(), Self::birth_demand())
                || effect.remaining_work_units()? < 1 || !effect.performed(1)? { return Ok(None); }
            let issuer = effect.work_source_turn().ok_or_else(changed)?.issuer();
            Ok(diff.get().relationship_diff().and_then(OpcDiff::single_relationship_owner_edit).map(|_| Self {
                diff: diff.reference_identity(), base: base.reference_identity(), issuer,
                row: 0, offset: 0, sorted: false, matched: None, rank: 0,
                inner: false, left: 0, right: 1, ready: false, invalid: false,
            }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - start }
    }

    /// ✅ Reports completion of both bounded original scans.
    pub fn ready(&self) -> bool { self.ready }

    /// 📏 Quotes bounded byte and row comparisons without reading the originals.
    pub fn quote(&self, maximum: usize) -> (RetirementDemand, u64) {
        if self.ready || maximum == 0 { return (RetirementDemand::default(), 0); }
        (fixed(std::mem::size_of::<Self>()), maximum.min(SCAN_LIMIT) as u64 + 1)
    }

    /// ⏭ Pays for a bounded prefix of sorted owner and authored ID comparisons.
    pub fn advance<D: OpcRelationshipPreflightSource>(&mut self, diff: RetainedCloneRef<'_, D>, base: RetainedCloneRef<'_, D::Base>, maximum: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep> {
        let start = effect.performed_work();
        let result = (|| {
            self.check(diff, base, effect)?;
            if self.ready { return Ok(RetainedCloneStep::Complete(Default::default())); }
            let (demand, work) = self.quote(maximum);
            if work == 0 || !retained_clone_grant_admits(effect.grant(), demand)
                || effect.remaining_work_units()? < work || !effect.performed(work)? {
                return Ok(RetainedCloneStep::Progress(Default::default()));
            }
            let edit = diff.get().relationship_diff().and_then(OpcDiff::single_relationship_owner_edit).ok_or_else(changed)?;
            let name = match &edit {
                OpcRelationshipOwnerEdit::Insert(row) => &row.row.owner,
                OpcRelationshipOwnerEdit::Remove(row) => &row.id,
            };
            let owners = D::relationship_owners(base.get());
            for _ in 0..maximum.min(SCAN_LIMIT) {
                if self.inner {
                    let OpcRelationshipOwnerEdit::Insert(insert) = &edit else { return Err(changed()); };
                    let entries = &insert.row.relationships;
                    if entries.is_empty() { self.invalid = true; self.ready = true; break; }
                    if self.left >= entries.len() { self.ready = true; break; }
                    if self.right >= entries.len() {
                        self.left += 1;
                        self.right = self.left + 1;
                        self.offset = 0;
                        continue;
                    }
                    match compare(entries[self.left].id.as_bytes(), entries[self.right].id.as_bytes(), &mut self.offset) {
                        None => continue,
                        Some(Ordering::Equal) => { self.invalid = true; self.ready = true; break; }
                        Some(_) => { self.right += 1; self.offset = 0; continue; }
                    }
                }
                let Some((key, _)) = owners.groups().nth(self.row) else {
                    if matches!(edit, OpcRelationshipOwnerEdit::Insert(_)) { self.inner = true; }
                    else { self.ready = true; }
                    self.offset = 0;
                    continue;
                };
                if !self.sorted && self.row > 0 {
                    let (previous, _) = owners.groups().nth(self.row - 1).ok_or_else(changed)?;
                    match compare(previous.as_bytes(), key.as_bytes(), &mut self.offset) {
                        None => continue,
                        Some(Ordering::Less) => { self.sorted = true; self.offset = 0; continue; }
                        Some(_) => { self.invalid = true; self.ready = true; break; }
                    }
                }
                match compare(key.as_bytes(), name.as_bytes(), &mut self.offset) {
                    None => continue,
                    Some(Ordering::Less) => self.rank += 1,
                    Some(Ordering::Equal) => self.matched = Some(self.row),
                    Some(Ordering::Greater) => {}
                }
                self.row += 1;
                self.sorted = false;
                self.offset = 0;
            }
            let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
            Ok(if self.ready { RetainedCloneStep::Complete(receipt) } else { RetainedCloneStep::Progress(receipt) })
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - start }
    }

    /// 🎯 Reads the exact proved owner rank under the original Source issuer.
    pub fn authorized<D: OpcRelationshipPreflightSource>(&self, diff: RetainedCloneRef<'_, D>, base: RetainedCloneRef<'_, D::Base>, effect: &RetainedAllocationEffect<'_>) -> Result<Option<OpcRelationshipOwnerIndexEdit>, ValueError> {
        self.check(diff, base, effect)?;
        if !self.ready { return Ok(None); }
        if self.invalid { return Err(invalid()); }
        let edit = diff.get().relationship_diff().and_then(OpcDiff::single_relationship_owner_edit).ok_or_else(changed)?;
        Ok(Some(match (edit, self.matched) {
            (OpcRelationshipOwnerEdit::Insert(row), None) if row.index == self.rank => OpcRelationshipOwnerIndexEdit::Insert(self.rank),
            (OpcRelationshipOwnerEdit::Remove(row), Some(index)) if row.index == index => OpcRelationshipOwnerIndexEdit::Remove(index),
            _ => return Err(invalid()),
        }))
    }

    fn check<D: OpcRelationshipPreflightSource>(&self, diff: RetainedCloneRef<'_, D>, base: RetainedCloneRef<'_, D::Base>, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if diff.reference_identity() != self.diff || base.reference_identity() != self.base
            || effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(changed()); }
        Ok(())
    }
}

fn compare(a: &[u8], b: &[u8], offset: &mut usize) -> Option<Ordering> {
    match (a.get(*offset), b.get(*offset)) {
        (Some(a), Some(b)) if a == b => { *offset += 1; None }
        (Some(a), Some(b)) => Some(a.cmp(b)),
        (None, None) => Some(Ordering::Equal),
        (None, Some(_)) => Some(Ordering::Less),
        (Some(_), None) => Some(Ordering::Greater),
    }
}
fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn changed() -> ValueError { ValueError::invariant("relationship owner preflight changed its original source or issuer") }
fn invalid() -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, "relationship owner edit does not match sorted original owners or unique authored IDs") }
