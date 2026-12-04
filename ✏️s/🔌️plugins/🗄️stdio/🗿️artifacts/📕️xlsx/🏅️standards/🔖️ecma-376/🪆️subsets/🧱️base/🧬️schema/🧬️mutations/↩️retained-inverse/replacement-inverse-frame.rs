//! ↩️ Paid, source-bound framing of a whole-cell replacement inverse.
use super::{ReplacementCellRevision, ReplacementCellSources};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError, retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::XlsxCellAddress;
use semio_s_artifact_stdio_xlsx_base_retained_insert::ScalarInverseParts;
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use std::mem::{size_of, take};

type Source = (u64, usize, usize, usize);

/// 🧺 Original certified value and exact original XML clone beside the funded inverse address and row.
pub struct ReplacementInverseParts<M, V> { pub address: ScalarInverseParts<M>, pub original: Option<XmlNode>, pub value: Option<V> }

/// 🏗️ Builds one domain row from already owned inverse fields without allocation or callbacks.
///
/// # Safety
/// Construction must not allocate, unwind, invoke external code or inspect variable-length fields.
pub unsafe trait ReplacementInverseRow<V>: Sized { fn from_replacement_inverse(address: XlsxCellAddress, value: V, original: XmlNode) -> Self; }

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Path, Namespace, Frame, Complete }

/// 🧷 Holds staged inverse fields until bounded validation and their one paid transfer finish.
pub struct ReplacementInverseFrame<M, V> {
    parts: Option<ReplacementInverseParts<M, V>>,
    sources: [Source; 3], address: Source, path: [usize; 3], issuer: OriginalSourceTurnIssuerIdentity,
    revision: u64, phase: Phase, offset: usize,
}

impl<M: ReplacementInverseRow<V>, V> ReplacementInverseFrame<M, V> {
    /// 📏 Quotes custody and authentication of the post-replacement revision token.
    pub fn receive_quote() -> (RetirementDemand, u64) {
        (fixed(2 * size_of::<Option<Self>>() + 2 * size_of::<Option<ReplacementInverseParts<M, V>>>() + size_of::<u64>()), 12)
    }

    /// 📥 Binds the exact worksheet, former cell, replacement and address before taking staged fields.
    /// The caller supplies the value and node produced by the original certified value and clone owners.
    pub fn receive(
        proof: &ReplacementCellRevision, snapshot: RetainedCloneRef<'_, XlsxSnapshot>, sources: ReplacementCellSources<'_, '_, '_>, address: RetainedCloneRef<'_, XlsxCellAddress>,
        parts: &mut Option<ReplacementInverseParts<M, V>>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            if output.is_some() || parts.is_none() { return Err(fault()); }
            let (demand, work) = Self::receive_quote();
            if !admits(effect, demand, work)? { return Ok(None); }
            let issuer = effect.work_source_turn().map(|turn| turn.issuer()).ok_or_else(fault)?;
            let identities = [sources.worksheet.reference_identity(), sources.before.reference_identity(), sources.after.reference_identity()];
            let path = sources.path;
            let token = proof.token(snapshot, sources, effect);
            let (revision, token_progress) = token.result?.ok_or_else(fault)?;
            if token.work != 4 || !effect.performed(8)? { return Err(fault().with_retained_progress(token_progress)); }
            let progress = progress(demand);
            let staged = parts.as_ref().ok_or_else(fault)?;
            let original = address.get();
            if original.node_path.as_slice() != path || staged.address.node_path.as_slice() != path
                || staged.address.part_path.as_ref().is_none_or(|value| value.len() != original.part_path.len())
                || staged.address.namespace.as_ref().is_none_or(|value| value.len() != original.namespace_uri.len())
                || staged.address.local_name.as_deref() != Some("c") || original.local_name != "c"
                || staged.address.revision.as_deref().is_none_or(|value| !revision_matches(value, revision))
                || !staged.address.rows.is_empty() || staged.address.rows.capacity() == 0
                || !matches!(staged.original, Some(XmlNode::Element { .. })) || staged.value.is_none()
            { return Err(fault().with_retained_progress(progress)); }
            *output = Some(Self { parts: parts.take(), sources: identities, address: address.reference_identity(), path, issuer, revision, phase: Phase::Path, offset: 0 });
            Ok(Some(progress))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 📏 Quotes one bounded comparison or the final owned row transfer.
    pub fn advance_quote(&self, maximum: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if self.phase == Phase::Complete { return Ok((RetirementDemand::default(), 0)); }
        if self.phase == Phase::Frame { return Ok((Self::frame_demand(), 24)); }
        let units = maximum.min(128);
        if units == 0 { return Ok((RetirementDemand::default(), 0)); }
        Ok((fixed(size_of::<usize>() + size_of::<Phase>()), u64::try_from(units).ok().and_then(|value| value.checked_add(4)).ok_or_else(fault)?))
    }

    /// ⏭ Compares staged bytes in paid slices, then moves the exact original node and value into one inverse row.
    pub fn advance(
        &mut self, sources: ReplacementCellSources<'_, '_, '_>, address: RetainedCloneRef<'_, XlsxCellAddress>,
        output: &mut Option<Vec<M>>, maximum: usize, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            if self.phase == Phase::Complete { return Ok(None); }
            if self.sources != [sources.worksheet.reference_identity(), sources.before.reference_identity(), sources.after.reference_identity()]
                || self.address != address.reference_identity() || self.path != sources.path || effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) { return Err(fault()); }
            let (demand, work) = self.advance_quote(maximum)?;
            if work == 0 || !admits(effect, demand, work)? { return Ok(None); }
            if self.phase == Phase::Frame { return self.frame(address, output, effect, demand, work); }
            if !effect.performed(4)? { return Err(fault()); }
            let staged = self.parts.as_ref().ok_or_else(fault)?;
            let (left, right) = match self.phase {
                Phase::Path => (staged.address.part_path.as_ref().ok_or_else(fault)?.as_bytes(), address.get().part_path.as_bytes()),
                Phase::Namespace => (staged.address.namespace.as_ref().ok_or_else(fault)?.as_bytes(), address.get().namespace_uri.as_bytes()),
                _ => return Err(fault()),
            };
            if left.len() != right.len() || self.offset > left.len() { return Err(fault().with_retained_progress(progress(demand))); }
            let count = maximum.min(128).min(left.len() - self.offset);
            if count > 0 && !effect.performed(u64::try_from(count).map_err(|_| fault())?)? { return Err(fault().with_retained_progress(progress(demand))); }
            let end = self.offset + count;
            if left[self.offset..end] != right[self.offset..end] { return Err(fault().with_retained_progress(progress(demand))); }
            self.offset = end;
            if end == left.len() { self.offset = 0; self.phase = if self.phase == Phase::Path { Phase::Namespace } else { Phase::Frame }; }
            Ok(Some(progress(demand)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    fn frame_demand() -> RetirementDemand {
        fixed(2 * size_of::<Option<Vec<M>>>() + 2 * size_of::<XlsxCellAddress>() + size_of::<M>() + size_of::<Option<XmlNode>>() + size_of::<Option<V>>())
    }
    fn frame(&mut self, address: RetainedCloneRef<'_, XlsxCellAddress>, output: &mut Option<Vec<M>>, effect: &mut RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if output.is_some() || !effect.performed(work)? { return Err(fault()); }
        let receipt = progress(demand);
        let parts = self.parts.as_mut().ok_or_else(fault)?;
        if parts.address.node_path.as_slice() != self.path || address.get().node_path.as_slice() != self.path
            || parts.address.revision.as_deref().is_none_or(|value| !revision_matches(value, self.revision))
            || parts.address.local_name.as_deref() != Some("c") || parts.address.rows.capacity() == 0 || !parts.address.rows.is_empty()
            || parts.original.is_none() || parts.value.is_none() { return Err(fault().with_retained_progress(receipt)); }
        let cell = XlsxCellAddress { part_path: parts.address.part_path.take().ok_or_else(fault)?, node_path: take(&mut parts.address.node_path), namespace_uri: parts.address.namespace.take().ok_or_else(fault)?, local_name: parts.address.local_name.take().ok_or_else(fault)?, revision: parts.address.revision.take().ok_or_else(fault)? };
        parts.address.rows.push(M::from_replacement_inverse(cell, parts.value.take().ok_or_else(fault)?, parts.original.take().ok_or_else(fault)?));
        *output = Some(take(&mut parts.address.rows));
        self.phase = Phase::Complete;
        Ok(Some(receipt))
    }

    /// 📏 Quotes paid handback of the empty or canceled staged-field owner.
    pub fn handback_quote() -> RetirementDemand { fixed(2 * size_of::<Option<Self>>() + 2 * size_of::<Option<ReplacementInverseParts<M, V>>>()) }
    /// 🧺 Returns all untransferred fields for their ordinary child-first retirement.
    pub fn handback(slot: &mut Option<Self>, output: &mut Option<ReplacementInverseParts<M, V>>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            let owner = slot.as_mut().ok_or_else(fault)?;
            if output.is_some() || effect.work_source_turn().map(|turn| turn.issuer()) != Some(owner.issuer) { return Err(fault()); }
            let demand = Self::handback_quote();
            if !admits(effect, demand, 1)? || !effect.performed(1)? { return Ok(None); }
            *output = owner.parts.take();
            *slot = None;
            Ok(Some(progress(demand)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }
}
impl<M, V> Drop for ReplacementInverseFrame<M, V> { fn drop(&mut self) { assert!(std::thread::panicking() || self.parts.is_none(), "replacement inverse frame requires paid handback"); } }
fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn progress(demand: RetirementDemand) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() } }
fn admits(effect: &RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64) -> Result<bool, ValueError> { Ok(retained_clone_grant_admits(effect.grant(), demand) && effect.remaining_work_units()? >= work) }
fn revision_matches(text: &str, hash: u64) -> bool {
    let bytes = text.as_bytes(); if bytes.len() != 16 { return false; } let hex = b"0123456789abcdef";
    (0..16).all(|index| bytes[index] == hex[((hash >> (60 - 4 * index)) & 15) as usize])
}
fn fault() -> ValueError { ValueError::invariant("replacement inverse changed its original source, staged fields, or paid custody") }
