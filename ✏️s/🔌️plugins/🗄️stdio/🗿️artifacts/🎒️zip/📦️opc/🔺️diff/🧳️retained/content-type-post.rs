//! 🔏 Verifies the affected row range of a private OPC candidate.

use super::{OpcContentTypeList, OpcContentTypes, retained_content_type::{OpcContentTypeIndexEdit, OpcContentTypePreflight, OpcContentTypePreflightSource}};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneRef, retained_clone_grant_admits}};
use std::{mem::size_of, ops::Range};

/// 🔍 Binds the paid comparison to the exact original Post projection and row storage.
pub struct OpcContentTypePostCheck {
    source: (u64, usize, usize, usize),
    diff: (u64, usize, usize, usize),
    before: (u64, usize, usize, usize),
    issuer: OriginalSourceTurnIssuerIdentity,
    list: OpcContentTypeList,
    edit: OpcContentTypeIndexEdit,
    backing: usize,
    len: usize,
    remaining: Range<usize>,
    value: bool,
    offset: usize,
}

impl OpcContentTypePostCheck {
    /// 📏 Quotes bounded row byte comparisons and storage of their cursor.
    pub fn quote(maximum: usize) -> (RetirementDemand, u64) {
        let units = maximum.min(128);
        if units == 0 { return (RetirementDemand::default(), 0); }
        (RetirementDemand { copy_bytes: size_of::<Option<Self>>(), depth: 1, ..Default::default() }, units as u64 + 1)
    }

    /// ⏭ Compares the affected rows in the original candidate before any mutation.
    pub fn advance<D: OpcContentTypePreflightSource>(
        check: &mut Option<Self>, scan: &OpcContentTypePreflight, diff: RetainedCloneRef<'_, D>,
        before: RetainedCloneRef<'_, D::Base>, post: RetainedCloneRef<'_, D::Base>,
        maximum: usize, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneStep, ValueError> {
        let (demand, work) = Self::quote(maximum);
        if work == 0 || !retained_clone_grant_admits(effect.grant(), demand)
            || effect.remaining_work_units()? < work || !effect.performed(work)?
        { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        let compared = (|| {
            let (list, edit) = Self::selection(scan, diff, before, effect)?;
            let original = Self::rows(D::content_types(before.get()), list);
            let candidate = Self::rows(D::content_types(post.get()), list);
            if original.len() != candidate.len() { return Err(Self::changed()); }
            let source = post.reference_identity();
            let issuer = effect.work_source_turn().ok_or_else(Self::changed)?.issuer();
            let diff = diff.reference_identity();
            let before = before.reference_identity();
            let current = check.get_or_insert_with(|| Self {
                source, diff, before, issuer, list, edit, backing: candidate.as_ptr() as usize, len: candidate.len(),
                remaining: match edit {
                    OpcContentTypeIndexEdit::Insert(at) | OpcContentTypeIndexEdit::Remove(at) => at..original.len(),
                    OpcContentTypeIndexEdit::Modify(at) => at..at + 1,
                    OpcContentTypeIndexEdit::Move { from, to } => from.min(to)..from.max(to) + 1,
                },
                value: false, offset: 0,
            });
            current.check_storage(list, edit, candidate)?;
            if current.source != source || current.diff != diff || current.before != before || current.issuer != issuer { return Err(Self::changed()); }
            for _ in 0..maximum.min(128) {
                if current.remaining.is_empty() { break; }
                let index = current.remaining.start;
                let (a, b) = (&original[index], &candidate[index]);
                let (a, b) = if current.value { (&a.1, &b.1) } else { (&a.0, &b.0) };
                match (a.as_bytes().get(current.offset), b.as_bytes().get(current.offset)) {
                    (Some(a), Some(b)) if a == b => current.offset += 1,
                    (None, None) => {
                        current.offset = 0;
                        if current.value { current.remaining.start += 1; }
                        current.value = !current.value;
                    }
                    _ => return Err(Self::changed()),
                }
            }
            Ok(current.remaining.is_empty())
        })().map_err(|error: ValueError| error.with_retained_progress(receipt))?;
        Ok(if compared { RetainedCloneStep::Complete(receipt) } else { RetainedCloneStep::Progress(receipt) })
    }

    /// 🛡 Reauthorizes the selected edit against the verified row storage before application.
    pub fn check_candidate<D: OpcContentTypePreflightSource>(
        &self, scan: &OpcContentTypePreflight, diff: RetainedCloneRef<'_, D>,
        before: RetainedCloneRef<'_, D::Base>, post: &OpcContentTypes,
        effect: &RetainedAllocationEffect<'_>,
    ) -> Result<(OpcContentTypeList, OpcContentTypeIndexEdit), ValueError> {
        let (list, edit) = Self::selection(scan, diff, before, effect)?;
        if self.diff != diff.reference_identity() || self.before != before.reference_identity()
            || effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer)
        { return Err(Self::changed()); }
        self.check_storage(list, edit, Self::rows(post, list))?;
        if !self.remaining.is_empty() { return Err(Self::changed()); }
        Ok((list, edit))
    }

    pub(crate) fn selection_ready(&self) -> Result<(OpcContentTypeList, OpcContentTypeIndexEdit), ValueError> {
        if self.remaining.is_empty() { Ok((self.list, self.edit)) } else { Err(Self::changed()) }
    }

    pub(crate) fn rebind_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<usize>(), depth: 1, ..Default::default() }
    }

    /// 🔄 Rebinds only the completed paid growth of this exact verified Post.
    pub fn rebind_growth(&mut self, growth: &super::content_type_growth::OpcContentTypeGrowth, post: &OpcContentTypes, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if !self.remaining.is_empty() || !growth.validates_rebind(self.list, self.edit, self.diff, self.before, self.issuer, self.backing, self.len, post, effect)? { return Err(Self::changed()); }
        let demand = Self::rebind_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 || !effect.performed(1)? { return Ok(None); }
        self.backing = Self::rows(post, self.list).as_ptr() as usize;
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }

    fn selection<D: OpcContentTypePreflightSource>(
        scan: &OpcContentTypePreflight, diff: RetainedCloneRef<'_, D>,
        before: RetainedCloneRef<'_, D::Base>, effect: &RetainedAllocationEffect<'_>,
    ) -> Result<(OpcContentTypeList, OpcContentTypeIndexEdit), ValueError> {
        let edit = scan.authorized(diff, before, effect)?.ok_or_else(Self::changed)?;
        let (list, _) = diff.get().content_type_diff().and_then(|opc| opc.single_content_type_edit()).ok_or_else(Self::changed)?;
        Ok((list, edit))
    }

    fn check_storage(&self, list: OpcContentTypeList, edit: OpcContentTypeIndexEdit, rows: &[(String, String)]) -> Result<(), ValueError> {
        if self.list != list || self.edit != edit || self.backing != rows.as_ptr() as usize || self.len != rows.len() {
            return Err(Self::changed());
        }
        Ok(())
    }

    fn rows(types: &OpcContentTypes, list: OpcContentTypeList) -> &[(String, String)] {
        match list {
            OpcContentTypeList::Defaults => &types.defaults,
            OpcContentTypeList::Overrides => &types.overrides,
        }
    }

    fn changed() -> ValueError { ValueError::invariant("OPC content-type edit changed its original Post") }
}
