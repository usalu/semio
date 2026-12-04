//! 🪪 Reissues only the authored cell from the exact published replacement diff.

use super::StoreCellSource;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, retained_clone::{RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::XlsxCellAddress;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::diff::{XlsxDiff, XlsxXmlPartModification};
use semio_s_artifact_stdio_xml::schema::{diff::XmlNodeDiff, snapshot::XmlNode};
use std::mem::size_of;

/// 🧷 Retains the exact published allocation and addressed cell through Store's transfer.
pub struct ReplacementDiffBinding {
    slot: usize,
    allocation: usize,
    address: (u64, usize, usize, usize),
    path: [usize; 3],
    checked: usize,
    ready: bool,
}

impl ReplacementDiffBinding {
    /// 📏 Quotes the fixed source binding, or its later paid return.
    pub fn binding_demand() -> RetirementDemand { fixed(size_of::<Option<Self>>()) }

    /// 📥 Admits the staged physical leaf before it transfers to Store.
    pub fn receive(
        target: &StoreCellSource, address: RetainedCloneRef<'_, XlsxCellAddress>, published: &Option<XlsxDiff>,
        owner: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneStep, ValueError> {
        if owner.is_some() { return Err(fault()); }
        let demand = Self::binding_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 12 || !effect.performed(12)? {
            return Ok(RetainedCloneStep::Progress(Default::default()));
        }
        let mark = progress(demand);
        let path = target.position_for(address).ok_or_else(fault)?.path;
        if address.get().node_path.as_slice() != path { return Err(fault().with_retained_progress(mark)); }
        let diff = published.as_ref().ok_or_else(fault)?;
        let part = replacement_part(diff)?;
        replacement_node(part, path).map_err(|error| error.with_retained_progress(mark))?;
        *owner = Some(Self {
            slot: std::ptr::from_ref(published) as usize, allocation: part as *const XlsxXmlPartModification as usize,
            address: address.reference_identity(), path, checked: 0, ready: false,
        });
        Ok(RetainedCloneStep::Complete(mark))
    }

    /// 📏 Quotes the offset and completion metadata for one bounded part-path comparison.
    pub fn path_demand() -> RetirementDemand { fixed(size_of::<usize>() + size_of::<bool>()) }

    /// 🧭 Checks the exact part path one bounded byte chunk at a time.
    pub fn advance_path(&mut self, address: RetainedCloneRef<'_, XlsxCellAddress>, published: &Option<XlsxDiff>, maximum: u64, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if !self.matches_slot(published) || address.reference_identity() != self.address { return Err(fault()); }
        let demand = Self::path_demand();
        let available = maximum.min(effect.remaining_work_units()?);
        if !retained_clone_grant_admits(effect.grant(), demand) || available < 2 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let mark = progress(demand);
        if !effect.performed(1)? { return Err(fault()); }
        let authored = replacement_part(published.as_ref().ok_or_else(fault)?)?.id.as_bytes();
        let original = address.get().part_path.as_bytes();
        if authored.len() != original.len() || original.is_empty() || self.checked > original.len() { return Err(fault().with_retained_progress(mark)); }
        let span = original.len().saturating_sub(self.checked).min(usize::try_from(available - 1).unwrap_or(usize::MAX));
        let end = self.checked + span;
        if !effect.performed(span as u64)? || original[self.checked..end] != authored[self.checked..end] { return Err(fault().with_retained_progress(mark)); }
        self.checked = end;
        self.ready = end == original.len();
        Ok(if self.ready { RetainedCloneStep::Complete(mark) } else { RetainedCloneStep::Progress(mark) })
    }

    /// ✅ Checks that the original output slot owns the verified patch before its move to Store.
    pub fn matches_publication(&self, published: &Option<XlsxDiff>) -> bool { self.ready && self.matches_slot(published) }

    /// 📏 Quotes projecting the admitted authored cell from the transferred typed diff.
    pub fn projection_demand() -> RetirementDemand { RetainedCloneRef::<XlsxDiff>::projection_demand::<XmlNode>() }

    /// ⛽ Quotes the structural descent and allocation identity check under the issued diff.
    pub fn projection_work() -> Result<u64, ValueError> { RetainedCloneRef::<XlsxDiff>::projection_work_demand(12) }

    /// 🌿 Projects the exact authored replacement only after its original verified publication.
    pub fn project<'a>(&self, address: RetainedCloneRef<'_, XlsxCellAddress>, admitted: RetainedCloneRef<'a, XlsxDiff>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<(RetainedCloneRef<'a, XmlNode>, RetainedCloneProgress)>> {
        let start = effect.performed_work();
        let result = (|| {
            if !self.ready || self.address != address.reference_identity() { return Err(fault()); }
            let work = Self::projection_work()?;
            if !retained_clone_grant_admits(effect.grant(), Self::projection_demand()) || effect.remaining_work_units()? < work || !effect.performed(work)? {
                return Ok(None);
            }
            let turn = admitted.project_paid(0, 12, work, effect.grant(), |diff| {
                let result = (|| {
                    let part = replacement_part(diff)?;
                    if self.allocation != part as *const XlsxXmlPartModification as usize { return Err(fault()); }
                    replacement_node(part, self.path)
                })();
                RetainedWorkOutcome { result, work: 12 }
            });
            if turn.work != u128::from(work) { return Err(turn.result.err().unwrap_or_else(fault)); }
            turn.result
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - start }
    }

    /// 🔁 Reborrows the verified publication for a quote or original-action replay.
    pub fn reborrow<'a>(&self,address:RetainedCloneRef<'_,XlsxCellAddress>,admitted:RetainedCloneRef<'a,XlsxDiff>)->Result<RetainedCloneRef<'a,XmlNode>,ValueError>{
        if !self.ready||self.address!=address.reference_identity(){return Err(fault());}
        admitted.try_project(0,|diff|{let part=replacement_part(diff)?;if self.allocation!=part as *const XlsxXmlPartModification as usize{return Err(fault());}replacement_node(part,self.path)})
    }

    /// ♻ Returns the allocation-free publication binding without touching the transferred diff.
    pub fn retire(owner: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if owner.is_none() { return Ok(RetainedCloneStep::Complete(Default::default())); }
        let demand = Self::binding_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 || !effect.performed(1)? {
            return Ok(RetainedCloneStep::Progress(Default::default()));
        }
        *owner = None;
        Ok(RetainedCloneStep::Complete(progress(demand)))
    }

    fn matches_slot(&self, published: &Option<XlsxDiff>) -> bool {
        self.slot == std::ptr::from_ref(published) as usize && published.as_ref().and_then(|diff| replacement_part(diff).ok())
            .is_some_and(|part| self.allocation == part as *const XlsxXmlPartModification as usize)
    }
}

fn replacement_part(diff: &XlsxDiff) -> Result<&XlsxXmlPartModification, ValueError> {
    let parts = diff.xml_parts.as_ref().ok_or_else(fault)?;
    if diff.opc.is_some() || !parts.removed.is_empty() || !parts.inserted.is_empty() || !parts.moved.is_empty() { return Err(fault()); }
    let [part] = parts.modified.as_slice() else { return Err(fault()); };
    Ok(part)
}

fn replacement_node(part: &XlsxXmlPartModification, path: [usize; 3]) -> Result<&XmlNode, ValueError> {
    let document = part.patch.document.as_ref().ok_or_else(fault)?;
    if part.patch.content_type.is_some() || document.prolog.is_some() || document.epilog.is_some() || document.declaration.is_some() || document.doctype.is_some() { return Err(fault()); }
    let mut node = document.root.as_ref().ok_or_else(fault)?;
    for index in path {
        let XmlNodeDiff::Element(element) = node else { return Err(fault()); };
        if element.name.is_some() || element.attributes.is_some() { return Err(fault()); }
        let children = element.children.as_ref().ok_or_else(fault)?;
        let ([], [], [modified]) = (children.removed.as_slice(), children.added.as_slice(), children.modified.as_slice()) else { return Err(fault()); };
        if modified.index != index { return Err(fault()); }
        node = &modified.diff;
    }
    let XmlNodeDiff::Replace { node: Some(replacement @ XmlNode::Element { .. }) } = node else { return Err(fault()); };
    Ok(replacement)
}

fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn progress(demand: RetirementDemand) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() } }
fn fault() -> ValueError { ValueError::invariant("replacement diff changed its original physical slot or publication") }
