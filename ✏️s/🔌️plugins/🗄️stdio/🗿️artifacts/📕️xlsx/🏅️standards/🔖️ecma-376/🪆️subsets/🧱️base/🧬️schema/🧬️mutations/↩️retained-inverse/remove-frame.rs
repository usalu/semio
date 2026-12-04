//! 🧽 Paid sparse framing and publication identity for numeric cell removal.

use super::{NumericRemoveMutationSource, NumericRemoveProof, NumericRemovalAnchor, ReplacementDiffParts, SuccessorPatchDraft};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, retained_clone::{RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::XlsxCellAddress;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{diff::{XlsxDiff, XlsxXmlPartDiff, XlsxXmlPartModification, XlsxXmlPartsDelta}, vocabulary::revision::WorksheetChildRemoval};
use semio_s_artifact_stdio_xml::schema::{diff::{XmlAttributesDiff, XmlChildModified, XmlChildrenDiff, XmlDiff, XmlElementDiff, XmlNodeDiff}, snapshot::XmlNode};
use std::mem::{size_of, take};

/// 📏 Quotes the single physical removed-index allocation.
pub fn removal_index_demand() -> RetirementDemand {
    RetirementDemand { copy_bytes: size_of::<Vec<usize>>(), capacity_bytes: size_of::<usize>(), depth: 1, ..Default::default() }
}

/// 🧺 Funds the removed-index backing before the publication framing turn.
pub fn prepare_removal_index(index: &mut Vec<usize>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
    if !index.is_empty() || index.capacity() != 0 { return Err(fault()); }
    let demand = removal_index_demand();
    if !funded(effect, demand, 1)? || !effect.performed(1)? { return Ok(pending()); }
    if effect.actual().is_some() { return Err(fault()); }
    *effect.actual() = Some(0);
    let allocated = index.try_reserve_exact(1).is_ok();
    let bytes = index.capacity().checked_mul(size_of::<usize>()).ok_or_else(fault)?;
    *effect.actual() = Some(bytes);
    let mark = RetainedCloneProgress { retained_capacity_bytes: bytes, ..progress(demand) };
    if !allocated || bytes < demand.capacity_bytes || bytes > effect.grant().maximum_capacity_bytes { return Err(fault().with_retained_progress(mark)); }
    Ok(RetainedCloneStep::Complete(mark))
}

/// 📏 Quotes ownership moves for one sparse removal and its already funded vectors.
pub fn numeric_removal_frame_demand() -> RetirementDemand {
    RetirementDemand { copy_bytes: size_of::<ReplacementDiffParts>() + size_of::<Vec<usize>>() + 2 * size_of::<Option<XlsxDiff>>() + 2 * size_of::<XmlChildModified>() + 3 * size_of::<XmlChildrenDiff>() + size_of::<XlsxXmlPartModification>() + size_of::<XmlDiff>() + size_of::<XmlAttributesDiff>() + size_of::<XmlChildModified>(), depth: 1, ..Default::default() }
}

pub(super) fn numeric_removal_frame_work(anchored: bool) -> u64 { if anchored { 16 } else { 12 } }

/// 🧩 Publishes the exact proven physical removal without cloning the original XML node.
pub(super) fn frame_numeric_removal_paid<M: NumericRemoveMutationSource>(
    proof: &NumericRemoveProof, source: RetainedCloneRef<'_, M>, address: RetainedCloneRef<'_, XlsxCellAddress>,
    root: RetainedCloneRef<'_, XmlNode>, node: RetainedCloneRef<'_, XmlNode>, input: &mut ReplacementDiffParts,
    removed: &mut Vec<usize>, anchor: &mut Option<SuccessorPatchDraft>, output: &mut Option<XlsxDiff>, effect: &mut RetainedAllocationEffect<'_>,
) -> Result<RetainedCloneStep, ValueError> {
    let demand = numeric_removal_frame_demand();
    let work = numeric_removal_frame_work(anchor.is_some());
    if !funded(effect, demand, work)? || !effect.performed(work)? { return Ok(pending()); }
    let mark = progress(demand);
    let site = proof.site(source, address, root, node).ok_or_else(|| fault().with_retained_progress(mark))?;
    if output.is_some() || !input.part_path.as_ref().is_some_and(|path| !path.is_empty() && path.len() == address.get().part_path.len())
        || input.node.is_some() || !input.parts.is_empty() || input.parts.capacity() == 0
        || [&input.row, &input.sheet_data].iter().any(|rows| !rows.is_empty() || rows.capacity() == 0)
        || !input.cell.is_empty() || !removed.is_empty() || removed.capacity() == 0
        || site.anchor.is_some() != anchor.is_some() || site.anchor.is_some() && input.cell.capacity() == 0
    { return Err(fault().with_retained_progress(mark)); }
    let (sheet_data, row, leaf) = match site.removal {
        WorksheetChildRemoval::Row { sheet_data, row } => (sheet_data, row, None),
        WorksheetChildRemoval::Cell { sheet_data, row, cell } => (sheet_data, row, Some(cell)),
    };
    let modified = if let Some(successor) = site.anchor {
        let attributes = anchor.as_mut().and_then(SuccessorPatchDraft::take_attributes).ok_or_else(|| fault().with_retained_progress(mark))?;
        input.cell.push(XmlChildModified { index: successor.index, diff: XmlNodeDiff::Element(XmlElementDiff { attributes: Some(attributes), ..Default::default() }) });
        take(&mut input.cell)
    } else { Vec::new() };
    removed.push(leaf.unwrap_or(row));
    let deletion = XmlNodeDiff::Element(XmlElementDiff { name: None, attributes: None, children: Some(XmlChildrenDiff { removed: take(removed), modified, ..Default::default() }) });
    let data_diff = if leaf.is_some() { wrap(row, deletion, &mut input.row) } else { deletion };
    let root_diff = wrap(sheet_data, data_diff, &mut input.sheet_data);
    input.parts.push(XlsxXmlPartModification { id: input.part_path.take().expect("funded path"), patch: XlsxXmlPartDiff { content_type: None, document: Some(XmlDiff { root: Some(root_diff), ..Default::default() }) } });
    *output = Some(XlsxDiff { opc: None, xml_parts: Some(XlsxXmlPartsDelta { modified: take(&mut input.parts), ..Default::default() }) });
    Ok(RetainedCloneStep::Complete(mark))
}

/// 🪪 Binds the exact typed diff allocation, removal site and original address.
pub struct NumericRemovalDiffBinding {
    slot: usize,
    allocation: usize,
    address: (u64, usize, usize, usize),
    site: WorksheetChildRemoval,
    anchor: Option<NumericRemovalAnchor>,
    checked: usize,
    ready: bool,
}

impl NumericRemovalDiffBinding {
    /// 📏 Quotes the resident binding and its later paid return.
    pub fn demand() -> RetirementDemand { fixed(size_of::<Option<Self>>()) }

    /// 📥 Binds only a sparse diff with the exact source-proven removal.
    pub fn receive<M: NumericRemoveMutationSource>(proof: &NumericRemoveProof, source: RetainedCloneRef<'_, M>, address: RetainedCloneRef<'_, XlsxCellAddress>, root: RetainedCloneRef<'_, XmlNode>, node: RetainedCloneRef<'_, XmlNode>, published: &Option<XlsxDiff>, owner: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if owner.is_some() { return Err(fault()); }
        let demand = Self::demand();
        if !funded(effect, demand, 12)? || !effect.performed(12)? { return Ok(pending()); }
        let mark = progress(demand);
        let site = proof.site(source, address, root, node).ok_or_else(|| fault().with_retained_progress(mark))?;
        let part = part(published.as_ref().ok_or_else(|| fault().with_retained_progress(mark))?).map_err(|error| error.with_retained_progress(mark))?;
        validate(part, site.removal, site.anchor).map_err(|error| error.with_retained_progress(mark))?;
        *owner = Some(Self { slot: std::ptr::from_ref(published) as usize, allocation: part as *const XlsxXmlPartModification as usize, address: address.reference_identity(), site: site.removal, anchor: site.anchor, checked: 0, ready: false });
        Ok(RetainedCloneStep::Complete(mark))
    }

    /// 📏 Quotes one bounded comparison of the staged and original part paths.
    pub fn path_demand() -> RetirementDemand { fixed(size_of::<usize>() + size_of::<bool>()) }

    /// 🧭 Checks the exact path in bounded byte chunks before publication.
    pub fn advance_path(&mut self, address: RetainedCloneRef<'_, XlsxCellAddress>, published: &Option<XlsxDiff>, maximum: u64, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if self.address != address.reference_identity() || !self.matches_slot(published) { return Err(fault()); }
        let demand = Self::path_demand();
        let available = maximum.min(effect.remaining_work_units()?);
        if !retained_clone_grant_admits(effect.grant(), demand) || available < 2 { return Ok(pending()); }
        let mark = progress(demand);
        if !effect.performed(1)? { return Err(fault()); }
        let staged = part(published.as_ref().ok_or_else(fault)?)?.id.as_bytes();
        let original = address.get().part_path.as_bytes();
        if staged.len() != original.len() || original.is_empty() || self.checked > original.len() { return Err(fault().with_retained_progress(mark)); }
        let end = self.checked + (original.len() - self.checked).min(usize::try_from(available - 1).unwrap_or(usize::MAX));
        if !effect.performed((end - self.checked) as u64)? || staged[self.checked..end] != original[self.checked..end] { return Err(fault().with_retained_progress(mark)); }
        self.checked = end; self.ready = end == original.len();
        Ok(if self.ready { RetainedCloneStep::Complete(mark) } else { RetainedCloneStep::Progress(mark) })
    }

    /// ✅ Checks the original publication slot before transferring its diff.
    pub fn matches_publication(&self, published: &Option<XlsxDiff>) -> bool { self.ready && self.matches_slot(published) }

    /// 🧷 Checks the Store-issued diff against the same physical allocation and removal path.
    pub fn matches_admitted(&self, address: RetainedCloneRef<'_, XlsxCellAddress>, admitted: RetainedCloneRef<'_, XlsxDiff>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<(bool, RetainedCloneProgress)>> {
        let before = effect.performed_work();
        let result = (|| {
            if !self.ready || self.address != address.reference_identity() { return Err(fault()); }
            let demand = fixed(size_of::<bool>());
            if !funded(effect, demand, 12)? || !effect.performed(12)? { return Ok(None); }
            let mark = progress(demand);
            let part = part(admitted.get()).map_err(|error| error.with_retained_progress(mark))?;
            Ok(Some((self.allocation == part as *const XlsxXmlPartModification as usize && validate(part, self.site, self.anchor).is_ok(), mark)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// ♻ Returns the empty publication binding under its fixed quote.
    pub fn retire(owner: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if owner.is_none() { return Ok(RetainedCloneStep::Complete(Default::default())); }
        let demand = Self::demand();
        if !funded(effect, demand, 1)? || !effect.performed(1)? { return Ok(pending()); }
        *owner = None; Ok(RetainedCloneStep::Complete(progress(demand)))
    }

    fn matches_slot(&self, published: &Option<XlsxDiff>) -> bool {
        self.slot == std::ptr::from_ref(published) as usize && published.as_ref().and_then(|diff| part(diff).ok()).is_some_and(|part| self.allocation == part as *const XlsxXmlPartModification as usize)
    }
}

fn wrap(index: usize, diff: XmlNodeDiff, owned: &mut Vec<XmlChildModified>) -> XmlNodeDiff {
    owned.push(XmlChildModified { index, diff });
    XmlNodeDiff::Element(XmlElementDiff { name: None, attributes: None, children: Some(XmlChildrenDiff { modified: take(owned), ..Default::default() }) })
}
fn part(diff: &XlsxDiff) -> Result<&XlsxXmlPartModification, ValueError> {
    let parts = diff.xml_parts.as_ref().ok_or_else(fault)?;
    if diff.opc.is_some() || !parts.removed.is_empty() || !parts.inserted.is_empty() || !parts.moved.is_empty() { return Err(fault()); }
    let [part] = parts.modified.as_slice() else { return Err(fault()); }; Ok(part)
}
fn validate(part: &XlsxXmlPartModification, site: WorksheetChildRemoval, anchor: Option<NumericRemovalAnchor>) -> Result<(), ValueError> {
    let document = part.patch.document.as_ref().ok_or_else(fault)?;
    if part.patch.content_type.is_some() || document.prolog.is_some() || document.epilog.is_some() || document.declaration.is_some() || document.doctype.is_some() { return Err(fault()); }
    let (sheet, row, cell) = match site { WorksheetChildRemoval::Row { sheet_data, row } => (sheet_data, row, None), WorksheetChildRemoval::Cell { sheet_data, row, cell } => (sheet_data, row, Some(cell)) };
    let root = document.root.as_ref().ok_or_else(fault)?;
    let data = modified(root, sheet)?;
    let (parent, index) = if let Some(cell) = cell { (modified(data, row)?, cell) } else { (data, row) };
    let XmlNodeDiff::Element(element) = parent else { return Err(fault()); };
    if element.name.is_some() || element.attributes.is_some() { return Err(fault()); }
    let children = element.children.as_ref().ok_or_else(fault)?;
    if children.removed.as_slice() != [index] || !children.added.is_empty() { return Err(fault()); }
    match (anchor, children.modified.as_slice()) {
        (None, []) => {}
        (Some(anchor), [successor]) if successor.index == anchor.index => {
            let XmlNodeDiff::Element(element) = &successor.diff else { return Err(fault()); };
            let attrs = element.attributes.as_ref().ok_or_else(fault)?;
            let [added] = attrs.added.as_slice() else { return Err(fault()); };
            if element.name.is_some() || element.children.is_some() || !attrs.removed.is_empty()
                || !attrs.modified.is_empty() || added.name != "r" || added.value != anchor.reference()
                || attrs.order.last().is_none_or(|name| name != "r")
            { return Err(fault()); }
        }
        _ => return Err(fault()),
    }
    Ok(())
}
fn modified(node: &XmlNodeDiff, index: usize) -> Result<&XmlNodeDiff, ValueError> {
    let XmlNodeDiff::Element(element) = node else { return Err(fault()); };
    if element.name.is_some() || element.attributes.is_some() { return Err(fault()); }
    let children = element.children.as_ref().ok_or_else(fault)?;
    let ([], [], [child]) = (children.removed.as_slice(), children.added.as_slice(), children.modified.as_slice()) else { return Err(fault()); };
    if child.index != index { return Err(fault()); } Ok(&child.diff)
}
fn funded(effect: &RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64) -> Result<bool, ValueError> { Ok(retained_clone_grant_admits(effect.grant(), demand) && effect.remaining_work_units()? >= work) }
fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn progress(demand: RetirementDemand) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() } }
fn pending() -> RetainedCloneStep { RetainedCloneStep::Progress(Default::default()) }
fn fault() -> ValueError { ValueError::invariant("numeric removal publication source or backing changed") }
