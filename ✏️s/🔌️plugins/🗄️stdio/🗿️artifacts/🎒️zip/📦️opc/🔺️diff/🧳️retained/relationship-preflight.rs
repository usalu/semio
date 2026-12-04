//! 🔗 Authenticates one existing-owner relationship edit against its original rows.

use semio_s_artifact_stdio_zip_opc::opc::{OpcRelationshipOwners, diff::{OpcDiff, OpcRelationshipEdit}};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneRef, retained_clone_grant_admits}};

type Identity = (u64, usize, usize, usize);
const SCAN_LIMIT: usize = 128;

/// 📐 Gives the original owner and row coordinates proved for an edit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OpcRelationshipIndexEdit {
    pub owner: usize,
    pub edit: OpcRelationshipRowEdit,
}

/// 🧭 Identifies the proved row operation within an existing owner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpcRelationshipRowEdit {
    Insert(usize),
    Remove(usize),
    Modify(usize),
    Move { from: usize, to: usize },
}

/// 🧩 Borrows relationship authority from an original artifact and complete diff.
pub trait OpcRelationshipPreflightSource {
    type Base;
    fn relationship_diff(&self) -> Option<&OpcDiff>;
    fn relationship_owners(base: &Self::Base) -> &OpcRelationshipOwners;
}

impl OpcRelationshipPreflightSource for OpcDiff {
    type Base = OpcRelationshipOwners;
    fn relationship_diff(&self) -> Option<&OpcDiff> { Some(self) }
    fn relationship_owners(base: &Self::Base) -> &OpcRelationshipOwners { base }
}

/// 🔎 Incrementally checks the original owner and unique relationship identity.
pub struct OpcRelationshipPreflight {
    diff: Identity,
    base: Identity,
    issuer: OriginalSourceTurnIssuerIdentity,
    row: usize,
    offset: usize,
    owner: Option<usize>,
    matched: Option<usize>,
    duplicate: bool,
    scanning_rows: bool,
    ready: bool,
}

impl OpcRelationshipPreflight {
    /// 🌱 Quotes admission of the fixed cursor and both source coordinates.
    pub fn birth_demand() -> RetirementDemand { fixed(std::mem::size_of::<Option<Self>>()) }

    /// 📥 Admits the exact original identities for one existing-owner edit.
    pub fn begin<D: OpcRelationshipPreflightSource>(diff: RetainedCloneRef<'_, D>, base: RetainedCloneRef<'_, D::Base>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<Self>> {
        let before = effect.performed_work();
        let result = (|| {
            if !retained_clone_grant_admits(effect.grant(), Self::birth_demand()) || !effect.performed(1)? { return Ok(None); }
            let issuer = effect.work_source_turn().ok_or_else(source_changed)?.issuer();
            Ok(diff.get().relationship_diff().and_then(OpcDiff::single_relationship_edit).map(|_| Self {
                diff: diff.reference_identity(), base: base.reference_identity(), issuer,
                row: 0, offset: 0, owner: None, matched: None, duplicate: false, scanning_rows: false, ready: false,
            }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// ✅ Reports completion of both bounded original scans.
    pub fn ready(&self) -> bool { self.ready }

    /// 📏 Quotes bounded row and byte comparisons without reading the originals.
    pub fn quote(&self, maximum: usize) -> (RetirementDemand, u64) {
        if self.ready || maximum == 0 { return (RetirementDemand::default(), 0); }
        (fixed(std::mem::size_of::<Self>()), maximum.min(SCAN_LIMIT) as u64 + 1)
    }

    /// ⏭ Pays for a bounded prefix of the owner and relationship scans.
    pub fn advance<D: OpcRelationshipPreflightSource>(&mut self, diff: RetainedCloneRef<'_, D>, base: RetainedCloneRef<'_, D::Base>, maximum: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep> {
        let before = effect.performed_work();
        let result = (|| {
            self.check(diff, base, effect)?;
            if self.ready { return Ok(RetainedCloneStep::Complete(Default::default())); }
            let (demand, work) = self.quote(maximum);
            if work == 0 || !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work || !effect.performed(work)? {
                return Ok(RetainedCloneStep::Progress(Default::default()));
            }
            let (owner, edit) = diff.get().relationship_diff().and_then(OpcDiff::single_relationship_edit).ok_or_else(source_changed)?;
            let id = match &edit {
                OpcRelationshipEdit::Insert(row) => &row.row.id,
                OpcRelationshipEdit::Remove(row) => &row.id,
                OpcRelationshipEdit::Modify(row) => &row.id,
                OpcRelationshipEdit::Move(row) => &row.id,
            };
            let owners = D::relationship_owners(base.get());
            for _ in 0..maximum.min(SCAN_LIMIT) {
                let key = if self.scanning_rows {
                    let rows = owners.groups().nth(self.owner.ok_or_else(source_changed)?).ok_or_else(source_changed)?.1;
                    match rows.get(self.row) { Some(row) => row.id.as_str(), None => { self.ready = true; break; } }
                } else {
                    match owners.groups().nth(self.row) {
                        Some((key, _)) => key.as_str(),
                        None => {
                            if self.owner.is_none() { self.ready = true; break; }
                            self.scanning_rows = true;
                            self.row = 0;
                            self.offset = 0;
                            continue;
                        }
                    }
                };
                let expected = if self.scanning_rows { id.as_str() } else { owner };
                match (key.as_bytes().get(self.offset), expected.as_bytes().get(self.offset)) {
                    (Some(a), Some(b)) if a == b => { self.offset += 1; continue; }
                    (None, None) => {
                        let found = if self.scanning_rows { &mut self.matched } else { &mut self.owner };
                        if found.is_some() { self.duplicate = true; self.ready = true; break; }
                        *found = Some(self.row);
                    }
                    _ => {}
                }
                self.row += 1;
                self.offset = 0;
            }
            let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
            Ok(if self.ready { RetainedCloneStep::Complete(receipt) } else { RetainedCloneStep::Progress(receipt) })
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 🎯 Reads the verified coordinates on the original Store issuer.
    pub fn authorized<D: OpcRelationshipPreflightSource>(&self, diff: RetainedCloneRef<'_, D>, base: RetainedCloneRef<'_, D::Base>, effect: &RetainedAllocationEffect<'_>) -> Result<Option<OpcRelationshipIndexEdit>, ValueError> {
        self.check(diff, base, effect)?;
        if !self.ready { return Ok(None); }
        let (_, edit) = diff.get().relationship_diff().and_then(OpcDiff::single_relationship_edit).ok_or_else(source_changed)?;
        let owner = self.owner.ok_or_else(invalid_edit)?;
        let len = D::relationship_owners(base.get()).groups().nth(owner).ok_or_else(source_changed)?.1.len();
        if self.duplicate { return Err(invalid_edit()); }
        let edit = match (edit, self.matched) {
            (OpcRelationshipEdit::Insert(row), None) if row.index <= len => OpcRelationshipRowEdit::Insert(row.index),
            (OpcRelationshipEdit::Remove(row), Some(index)) if row.index == index => OpcRelationshipRowEdit::Remove(index),
            (OpcRelationshipEdit::Modify(_), Some(index)) => OpcRelationshipRowEdit::Modify(index),
            (OpcRelationshipEdit::Move(row), Some(index)) if row.from == index && row.to < len => OpcRelationshipRowEdit::Move { from: index, to: row.to },
            _ => return Err(invalid_edit()),
        };
        Ok(Some(OpcRelationshipIndexEdit { owner, edit }))
    }

    fn check<D: OpcRelationshipPreflightSource>(&self, diff: RetainedCloneRef<'_, D>, base: RetainedCloneRef<'_, D::Base>, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if self.diff != diff.reference_identity() || self.base != base.reference_identity() || effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) {
            return Err(source_changed());
        }
        Ok(())
    }
}

fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn source_changed() -> ValueError { ValueError::invariant("relationship preflight changed its original source or issuer") }
fn invalid_edit() -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, "relationship edit does not match the original owner and rows") }
