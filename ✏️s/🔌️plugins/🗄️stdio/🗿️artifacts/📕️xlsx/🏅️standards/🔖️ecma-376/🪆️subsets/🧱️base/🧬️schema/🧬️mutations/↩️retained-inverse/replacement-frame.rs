//! 🧩 Allocation-free framing for a staged whole-cell worksheet replacement.

use super::StoreCellSource;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, retained_clone::{RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::XlsxCellAddress;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::diff::{XlsxDiff, XlsxXmlPartDiff, XlsxXmlPartModification, XlsxXmlPartsDelta};
use semio_s_artifact_stdio_xml::schema::{diff::{XmlChildModified, XmlChildrenDiff, XmlDiff, XmlElementDiff, XmlNodeDiff}, snapshot::XmlNode};
use std::mem::{size_of, take};

/// 🧺 Original staged fields and separately funded backing for each physical path level.
#[derive(Default)]
pub struct ReplacementDiffParts {
    pub part_path: Option<String>,
    pub node: Option<XmlNode>,
    pub cell: Vec<XmlChildModified>,
    pub row: Vec<XmlChildModified>,
    pub sheet_data: Vec<XmlChildModified>,
    pub parts: Vec<XlsxXmlPartModification>,
}

/// 📏 Quotes fixed metadata transfer with no allocation.
pub fn replacement_frame_demand() -> RetirementDemand {
    RetirementDemand {
        copy_bytes: 2 * size_of::<Option<XlsxDiff>>() + size_of::<ReplacementDiffParts>()
            + 3 * size_of::<XmlChildModified>() + 3 * size_of::<XmlChildrenDiff>()
            + size_of::<XlsxXmlPartModification>() + size_of::<XmlDiff>(),
        depth: 1,
        ..Default::default()
    }
}

/// 🧩 Moves separately admitted authored fields into the caller's original typed diff slot.
///
/// The caller owns the staged path, verifies its bytes against the original address, and transfers the
/// authored node from its Store-bound source. This step does not allocate or inspect the cell subtree.
pub fn frame_replacement_paid(
    target: &StoreCellSource, address: RetainedCloneRef<'_, XlsxCellAddress>, input: &mut ReplacementDiffParts,
    output: &mut Option<XlsxDiff>, effect: &mut RetainedAllocationEffect<'_>,
) -> Result<RetainedCloneStep, ValueError> {
    let demand = replacement_frame_demand();
    if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 12 || !effect.performed(12)? {
        return Ok(RetainedCloneStep::Progress(Default::default()));
    }
    let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
    let failed = || ValueError::invariant("whole-cell replacement lacks its original address or staged backing").with_retained_progress(progress);
    let [sheet_data, row, cell] = target.position_for(address).ok_or_else(failed)?.path;
    if output.is_some() || !input.part_path.as_ref().is_some_and(|path| !path.is_empty() && path.len() == address.get().part_path.len())
        || !matches!(input.node, Some(XmlNode::Element { .. })) || !input.parts.is_empty() || input.parts.capacity() == 0
        || [&input.cell, &input.row, &input.sheet_data].iter().any(|rows| !rows.is_empty() || rows.capacity() == 0)
    {
        return Err(failed());
    }
    let leaf = XmlNodeDiff::Replace { node: input.node.take() };
    let row_diff = wrap(cell, leaf, &mut input.cell);
    let data_diff = wrap(row, row_diff, &mut input.row);
    let root = wrap(sheet_data, data_diff, &mut input.sheet_data);
    let path = input.part_path.take().expect("checked staged part path");
    input.parts.push(XlsxXmlPartModification {
        id: path,
        patch: XlsxXmlPartDiff { content_type: None, document: Some(XmlDiff { root: Some(root), ..Default::default() }) },
    });
    *output = Some(XlsxDiff { opc: None, xml_parts: Some(XlsxXmlPartsDelta { modified: take(&mut input.parts), ..Default::default() }) });
    Ok(RetainedCloneStep::Complete(progress))
}

fn wrap(index: usize, diff: XmlNodeDiff, owned: &mut Vec<XmlChildModified>) -> XmlNodeDiff {
    owned.push(XmlChildModified { index, diff });
    XmlNodeDiff::Element(XmlElementDiff { name: None, attributes: None, children: Some(XmlChildrenDiff { modified: take(owned), ..Default::default() }) })
}
