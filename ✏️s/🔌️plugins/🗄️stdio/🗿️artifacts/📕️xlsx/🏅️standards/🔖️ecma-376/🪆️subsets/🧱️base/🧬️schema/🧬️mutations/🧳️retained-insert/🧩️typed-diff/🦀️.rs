//! 🧩️ Allocation-free framing of an already staged scalar insertion diff.

use super::{ScalarVacancyProof, SuccessorPatchDraft, xlsx_model::diff::{XlsxDiff, XlsxXmlPartDiff, XlsxXmlPartModification, XlsxXmlPartsDelta}};
use super::xlsx_model::vocabulary::revision::WorksheetChildInsertion;
use semio_framework_value::retained_clone::RetainedCloneRef;
use semio_s_artifact_stdio_xml::schema::{snapshot::XmlNode, diff::{XmlAttributesDiff, XmlChildAdded, XmlChildModified, XmlChildrenDiff, XmlDiff, XmlElementDiff, XmlNodeDiff}};
use std::mem::size_of;

/// 📦️ Caller-owned original fields and separately funded, empty result backing.
pub struct ScalarDiffInputs {
    pub part_path: Option<String>,
    pub node: Option<XmlNode>,
    pub added: Vec<XmlChildAdded>,
    pub inner: Vec<XmlChildModified>,
    pub outer: Vec<XmlChildModified>,
    pub parts: Vec<XlsxXmlPartModification>,
}

/// 📏️ Fixed metadata copy quote for framing a staged insertion without allocating.
pub fn scalar_diff_copy_demand() -> usize {
    8 * (size_of::<XmlNodeDiff>() + size_of::<XmlChildModified>() + size_of::<XlsxXmlPartModification>() + size_of::<XmlDiff>() + size_of::<XlsxDiff>())
}

fn compound_copy_demand(compound: bool) -> usize {
    let patch = if compound { size_of::<XmlAttributesDiff>() + size_of::<XmlChildModified>() + size_of::<Vec<XmlChildModified>>() } else { 0 };
    scalar_diff_copy_demand() + patch
}

pub(super) fn scalar_diff_frame_work(compound: bool) -> u64 { if compound { 12 } else { 8 } }

/// 🧩️ Frames staged, already validated fields into the exact sparse XML diff after a vacancy proof.
/// The caller binds the staged part path and node to the mutation, admits and accounts this fixed
/// transfer, and retains ownership of every input on an unfunded or refused turn.
pub fn frame_scalar_insertion(proof: &ScalarVacancyProof, source: RetainedCloneRef<'_, XmlNode>, inputs: &mut ScalarDiffInputs, maximum_copy: usize, maximum_work: u64) -> Result<Option<XlsxDiff>, &'static str> {
    frame_scalar_insertion_with_patch(proof, source, inputs, None, maximum_copy, maximum_work)
}

pub(super) struct ScalarSuccessorFrame<'a> {
    pub index: usize,
    pub patch: &'a mut SuccessorPatchDraft,
    pub modifications: &'a mut Vec<XmlChildModified>,
}

fn frame_scalar_insertion_with_patch(proof: &ScalarVacancyProof, source: RetainedCloneRef<'_, XmlNode>, inputs: &mut ScalarDiffInputs, successor: Option<ScalarSuccessorFrame<'_>>, maximum_copy: usize, maximum_work: u64) -> Result<Option<XlsxDiff>, &'static str> {
    if maximum_copy < compound_copy_demand(successor.is_some())
        || maximum_work < scalar_diff_frame_work(successor.is_some()) { return Ok(None); }
    let site = proof.verified_site(source)?;
    if inputs.part_path.is_none() || inputs.node.is_none() || !inputs.added.is_empty() || !inputs.inner.is_empty() || !inputs.outer.is_empty() || !inputs.parts.is_empty() { return Err("scalar diff inputs are not staged"); }
    let needs_inner = matches!(site.insertion, WorksheetChildInsertion::Cell { .. });
    if inputs.added.capacity() < 1 || inputs.outer.capacity() < 1 || inputs.parts.capacity() < 1 || (needs_inner && inputs.inner.capacity() < 1) { return Err("scalar diff backing is not admitted"); }
    let (sheet_data, row, child) = match site.insertion {
        WorksheetChildInsertion::Row { sheet_data, row } => (sheet_data, None, row),
        WorksheetChildInsertion::Cell { sheet_data, row, cell } => (sheet_data, Some(row), cell),
    };
    let modified = if let Some(successor) = successor {
        if row.is_none() || successor.index < child || !successor.modifications.is_empty() || successor.modifications.capacity() == 0 {
            return Err("scalar successor patch backing is not admitted");
        }
        let attributes = successor.patch.take_attributes().ok_or("scalar successor attributes are not staged")?;
        successor.modifications.push(XmlChildModified { index: successor.index, diff: XmlNodeDiff::Element(XmlElementDiff { attributes: Some(attributes), ..Default::default() }) });
        std::mem::take(successor.modifications)
    } else { Vec::new() };
    inputs.added.push(XmlChildAdded { index: child, item: inputs.node.take().expect("staged scalar node") });
    let leaf = XmlNodeDiff::Element(XmlElementDiff { name: None, attributes: None, children: Some(XmlChildrenDiff { added: std::mem::take(&mut inputs.added), modified, ..Default::default() }) });
    let sheet = if let Some(row) = row {
        inputs.inner.push(XmlChildModified { index: row, diff: leaf });
        XmlNodeDiff::Element(XmlElementDiff { name: None, attributes: None, children: Some(XmlChildrenDiff { modified: std::mem::take(&mut inputs.inner), ..Default::default() }) })
    } else { leaf };
    inputs.outer.push(XmlChildModified { index: sheet_data, diff: sheet });
    let root = XmlNodeDiff::Element(XmlElementDiff { name: None, attributes: None, children: Some(XmlChildrenDiff { modified: std::mem::take(&mut inputs.outer), ..Default::default() }) });
    inputs.parts.push(XlsxXmlPartModification { id: inputs.part_path.take().expect("staged scalar part path"), patch: XlsxXmlPartDiff { content_type: None, document: Some(XmlDiff { root: Some(root), ..Default::default() }) } });
    Ok(Some(XlsxDiff { opc: None, xml_parts: Some(XlsxXmlPartsDelta { modified: std::mem::take(&mut inputs.parts), ..Default::default() }) }))
}

/// 📏️ Quotes the fixed metadata and destination custody for one framed sparse insertion.
pub fn scalar_diff_frame_demand() -> semio_framework_value::RetirementDemand {
    frame_demand(false)
}

pub(super) fn frame_demand(compound: bool) -> semio_framework_value::RetirementDemand {
    semio_framework_value::RetirementDemand { copy_bytes: compound_copy_demand(compound) + 2 * size_of::<Option<XlsxDiff>>(), depth: 1, ..Default::default() }
}

/// 🧩️ Moves separately staged insertion fields into the caller's original paid diff slot.
/// The caller binds the staged fields and must retire either the resulting diff or all inputs.
pub fn frame_scalar_insertion_paid(proof: &ScalarVacancyProof, source: RetainedCloneRef<'_, XmlNode>, inputs: &mut ScalarDiffInputs, output: &mut Option<XlsxDiff>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneStep, semio_framework_value::ValueError> {
    frame_scalar_insertion_patch_paid(proof, source, inputs, None, output, effect)
}

pub(super) fn frame_scalar_insertion_patch_paid(proof: &ScalarVacancyProof, source: RetainedCloneRef<'_, XmlNode>, inputs: &mut ScalarDiffInputs, successor: Option<ScalarSuccessorFrame<'_>>, output: &mut Option<XlsxDiff>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneStep, semio_framework_value::ValueError> {
    use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, ValueError, retained_clone::retained_clone_grant_admits};
    if output.is_some() { return Err(ValueError::invariant("scalar diff output is occupied")); }
    let demand = frame_demand(successor.is_some());
    let work = scalar_diff_frame_work(successor.is_some());
    if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work { return Ok(RetainedCloneStep::Progress(Default::default())); }
    if !effect.performed(work)? { return Err(ValueError::invariant("scalar diff framing exceeded Work")); }
    let receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
    let diff = frame_scalar_insertion_with_patch(proof, source, inputs, successor, demand.copy_bytes, work).map_err(|error| ValueError::invariant(error).with_retained_progress(receipt))?.ok_or_else(|| ValueError::invariant("funded scalar diff did not frame").with_retained_progress(receipt))?;
    *output = Some(diff);
    Ok(RetainedCloneStep::Complete(receipt))
}
