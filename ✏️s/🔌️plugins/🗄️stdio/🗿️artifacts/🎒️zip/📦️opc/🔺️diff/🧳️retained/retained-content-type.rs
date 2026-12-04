//! 🪪 Admits a sparse content-type delta against its immutable original rows.

use super::{OpcContentTypeEdit, OpcContentTypeList, OpcContentTypes, OpcDiff};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneRef, retained_clone_grant_admits}};

#[path = "content-type-remove.rs"]
mod remove;
pub use remove::OpcContentTypeRemove;

type Identity = (u64, usize, usize, usize);
const SCAN_LIMIT: usize = 128;

/// 📐 Gives the indexed edit proved against one package content-type list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpcContentTypeIndexEdit {
    Insert(usize),
    Remove(usize),
    Modify(usize),
    Move { from: usize, to: usize },
}

/// 🧩 Borrows the content-type authority from an original artifact and its complete diff.
pub trait OpcContentTypePreflightSource {
    type Base;
    fn content_type_diff(&self) -> Option<&OpcDiff>;
    fn content_types(base: &Self::Base) -> &OpcContentTypes;
    fn content_types_mut(base: &mut Self::Base) -> &mut OpcContentTypes;
}
impl OpcContentTypePreflightSource for OpcDiff {
    type Base = OpcContentTypes;
    fn content_type_diff(&self) -> Option<&OpcDiff> { Some(self) }
    fn content_types(base: &OpcContentTypes) -> &OpcContentTypes { base }
    fn content_types_mut(base: &mut OpcContentTypes) -> &mut OpcContentTypes { base }
}

/// 🔎 Checks one received edit under the exact original package and diff sources.
pub struct OpcContentTypePreflight {
    diff: Identity,
    base: Identity,
    issuer: OriginalSourceTurnIssuerIdentity,
    row: usize,
    offset: usize,
    matched: Option<usize>,
    duplicate: bool,
    ready: bool,
}

impl OpcContentTypePreflight {
    /// 🌱 Quotes admission of the fixed cursor and both source coordinates.
    pub fn birth_demand() -> RetirementDemand {
        fixed(std::mem::size_of::<Option<Self>>())
    }

    /// 📥 Admits the exact original source identities for a pure one-row diff.
    pub fn begin<D: OpcContentTypePreflightSource>(diff: RetainedCloneRef<'_, D>, base: RetainedCloneRef<'_, D::Base>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<Self>> {
        let before = effect.performed_work();
        let result = (|| {
            if !retained_clone_grant_admits(effect.grant(), Self::birth_demand()) || !effect.performed(1)? { return Ok(None); }
            let issuer = effect.work_source_turn().ok_or_else(source_changed)?.issuer();
            Ok(diff.get().content_type_diff().and_then(OpcDiff::single_content_type_edit).map(|_| Self {
                diff: diff.reference_identity(), base: base.reference_identity(), issuer,
                row: 0, offset: 0, matched: None, duplicate: false, ready: false,
            }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// ✅ Reports completion of the original key scan.
    pub fn ready(&self) -> bool { self.ready }

    /// 📏 Quotes bounded row and byte comparisons without reading the originals.
    pub fn quote(&self, maximum: usize) -> (RetirementDemand, u64) {
        if self.ready || maximum == 0 { return (RetirementDemand::default(), 0); }
        (fixed(std::mem::size_of::<Self>()), maximum.min(SCAN_LIMIT) as u64 + 1)
    }

    /// ⏭ Preserves the cursor across denied turns and scans a bounded original key prefix.
    pub fn advance<D: OpcContentTypePreflightSource>(&mut self, diff: RetainedCloneRef<'_, D>, base: RetainedCloneRef<'_, D::Base>, maximum: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep> {
        let before = effect.performed_work();
        let result = (|| {
            self.check(diff, base, effect)?;
            if self.ready { return Ok(RetainedCloneStep::Complete(Default::default())); }
            let (demand, work) = self.quote(maximum);
            if work == 0 || !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work || !effect.performed(work)? {
                return Ok(RetainedCloneStep::Progress(Default::default()));
            }
            let (list, edit) = diff.get().content_type_diff().and_then(OpcDiff::single_content_type_edit).ok_or_else(source_changed)?;
            let rows = entries(D::content_types(base.get()), list);
            let name = match &edit {
                OpcContentTypeEdit::Insert(row) => &row.row.name,
                OpcContentTypeEdit::Remove(row) => &row.id,
                OpcContentTypeEdit::Modify(row) => &row.id,
                OpcContentTypeEdit::Move(row) => &row.id,
            };
            let folded = list == OpcContentTypeList::Defaults && matches!(&edit, OpcContentTypeEdit::Insert(_));
            for _ in 0..maximum.min(SCAN_LIMIT) {
                let Some((key, _)) = rows.get(self.row) else { self.ready = true; break; };
                match (key.as_bytes().get(self.offset), name.as_bytes().get(self.offset)) {
                    (Some(a), Some(b)) if a == b || folded && a.eq_ignore_ascii_case(b) => {
                        self.offset += 1;
                        continue;
                    }
                    (None, None) => {
                        if self.matched.is_some() {
                            self.duplicate = true;
                            self.ready = true;
                            break;
                        }
                        self.matched = Some(self.row);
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
    pub fn authorized<D: OpcContentTypePreflightSource>(&self, diff: RetainedCloneRef<'_, D>, base: RetainedCloneRef<'_, D::Base>, effect: &RetainedAllocationEffect<'_>) -> Result<Option<OpcContentTypeIndexEdit>, ValueError> {
        self.check(diff, base, effect)?;
        if !self.ready { return Ok(None); }
        let (list, edit) = diff.get().content_type_diff().and_then(OpcDiff::single_content_type_edit).ok_or_else(source_changed)?;
        let len = entries(D::content_types(base.get()), list).len();
        if self.duplicate { return Err(invalid_edit()); }
        Ok(Some(match (edit, self.matched) {
            (OpcContentTypeEdit::Insert(row), None) if row.index <= len => OpcContentTypeIndexEdit::Insert(row.index),
            (OpcContentTypeEdit::Remove(row), Some(index)) if row.index == index => OpcContentTypeIndexEdit::Remove(index),
            (OpcContentTypeEdit::Modify(_), Some(index)) => OpcContentTypeIndexEdit::Modify(index),
            (OpcContentTypeEdit::Move(row), Some(index)) if row.from == index && row.to < len => OpcContentTypeIndexEdit::Move { from: index, to: row.to },
            _ => return Err(invalid_edit()),
        }))
    }

    /// 🧭 Binds an authorized move to the storage of its private Post candidate.
    pub fn begin_move<D: OpcContentTypePreflightSource>(
        &self, verification: &crate::content_type_post::OpcContentTypePostCheck, diff: RetainedCloneRef<'_, D>, base: RetainedCloneRef<'_, D::Base>,
        post: &OpcContentTypes, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<OpcContentTypeMove>> {
        let before = effect.performed_work();
        let result = (|| {
            if !retained_clone_grant_admits(effect.grant(), OpcContentTypeMove::birth_demand()) || !effect.performed(1)? { return Ok(None); }
            let (list, edit) = verification.check_candidate(self, diff, base, post, effect)?;
            let OpcContentTypeIndexEdit::Move { from, to } = edit else { return Err(invalid_edit()); };
            let candidate = entries(post, list);
            let row = candidate.get(from).ok_or_else(source_changed)?;
            Ok(Some(OpcContentTypeMove {
                list, issuer: self.issuer, backing: candidate.as_ptr() as usize, len: candidate.len(), row: row_identity(row),
                from, to, current: from, reversing: false,
            }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    fn check<D: OpcContentTypePreflightSource>(&self, diff: RetainedCloneRef<'_, D>, base: RetainedCloneRef<'_, D::Base>, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if self.diff != diff.reference_identity() || self.base != base.reference_identity() || effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) {
            return Err(source_changed());
        }
        Ok(())
    }
}

/// 🔄 Moves an authenticated row through private Post storage with bounded reversible swaps.
pub struct OpcContentTypeMove {
    list: OpcContentTypeList,
    issuer: OriginalSourceTurnIssuerIdentity,
    backing: usize,
    len: usize,
    row: (usize, usize, usize, usize),
    from: usize,
    to: usize,
    current: usize,
    reversing: bool,
}

impl OpcContentTypeMove {
    /// 📦 Quotes placement of the fixed move owner.
    pub fn birth_demand() -> RetirementDemand {
        fixed(std::mem::size_of::<Option<Self>>())
    }

    /// 📏 Quotes the next adjacent swap on the selected traversal.
    pub fn quote(&self, reverse: bool) -> (RetirementDemand, u64) {
        let target = if reverse { self.from } else { self.to };
        if target == self.current { return (RetirementDemand::default(), 0); }
        (fixed(3 * std::mem::size_of::<(String, String)>() + std::mem::size_of::<usize>() + std::mem::size_of::<bool>()), 2)
    }

    /// 📬 Reports the final swap, which requires the tracked physical Post.
    pub fn final_swap(&self) -> bool { !self.reversing && self.current.abs_diff(self.to) == 1 }

    /// ✅ Reports that the moved row occupies its authorized destination.
    pub fn complete(&self) -> bool { !self.reversing && self.current == self.to }

    /// 🛡 Verifies the exact candidate row and original Store issuer.
    pub fn check(&self, post: &OpcContentTypes, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        let rows = entries(post, self.list);
        if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer)
            || rows.as_ptr() as usize != self.backing || rows.len() != self.len
            || rows.get(self.current).map(row_identity) != Some(self.row)
        { return Err(source_changed()); }
        Ok(())
    }

    /// ⏭ Pays for a single forward or compensating swap of the exact candidate row.
    pub fn advance(&mut self, post: &mut OpcContentTypes, reverse: bool, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep> {
        let before = effect.performed_work();
        let result = (|| {
            if !reverse && self.reversing { return Err(source_changed()); }
            self.check(post, effect)?;
            let rows = entries_mut(post, self.list);
            let target = if reverse { self.from } else { self.to };
            let (demand, work) = self.quote(reverse);
            if work == 0 { return Ok(RetainedCloneStep::Complete(Default::default())); }
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work || !effect.performed(work)? {
                return Ok(RetainedCloneStep::Progress(Default::default()));
            }
            let neighbor = if self.current < target { self.current + 1 } else { self.current - 1 };
            rows.swap(self.current, neighbor);
            self.current = neighbor;
            self.reversing = reverse;
            let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
            Ok(if self.current == target { RetainedCloneStep::Complete(receipt) } else { RetainedCloneStep::Progress(receipt) })
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }
}

fn row_identity(row: &(String, String)) -> (usize, usize, usize, usize) {
    (row.0.as_ptr() as usize, row.0.len(), row.1.as_ptr() as usize, row.1.len())
}

fn entries(base: &OpcContentTypes, list: OpcContentTypeList) -> &[(String, String)] {
    match list {
        OpcContentTypeList::Defaults => &base.defaults,
        OpcContentTypeList::Overrides => &base.overrides,
    }
}

fn entries_mut(base: &mut OpcContentTypes, list: OpcContentTypeList) -> &mut Vec<(String, String)> {
    match list {
        OpcContentTypeList::Defaults => &mut base.defaults,
        OpcContentTypeList::Overrides => &mut base.overrides,
    }
}

fn fixed(copy_bytes: usize) -> RetirementDemand {
    RetirementDemand { copy_bytes, depth: 1, ..Default::default() }
}

fn source_changed() -> ValueError {
    ValueError::invariant("content-type preflight changed its original source or issuer")
}

fn invalid_edit() -> ValueError {
    ValueError::literal(ValueRefusalKind::InvalidValue, "content-type edit does not match the original package rows")
}
