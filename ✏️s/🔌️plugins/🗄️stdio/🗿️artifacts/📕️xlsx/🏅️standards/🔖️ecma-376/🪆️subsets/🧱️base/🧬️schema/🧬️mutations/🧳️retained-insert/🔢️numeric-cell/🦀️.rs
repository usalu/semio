//! 🔢️ Funded assembly of a staged numeric SpreadsheetML cell.

use super::{ScalarAddressBinding, xlsx_inferences::cell_address::XlsxCellVacancyAddress};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError, retained_clone::{RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xml::schema::snapshot::{XmlAttr, XmlNode};
use std::mem::{size_of, take};

/// 📦️ Original staged strings and separately paid empty XML backing.
pub struct ScalarNumericCellParts {
    pub cell_name: Option<String>,
    pub value_name: Option<String>,
    pub reference_name: Option<String>,
    pub reference: Option<String>,
    pub numeric_text: Option<String>,
    pub cell_type: [Option<String>; 2],
    pub cell_attrs: Vec<XmlAttr>,
    pub cell_children: Vec<XmlNode>,
    pub value_children: Vec<XmlNode>,
}

/// 📏️ Quotes the fixed, allocation-free move of staged numeric XML fields.
pub fn scalar_numeric_cell_demand() -> RetirementDemand {
    RetirementDemand { copy_bytes: 8 * (size_of::<XmlNode>() + size_of::<XmlAttr>() + size_of::<Option<String>>() + size_of::<Vec<XmlNode>>()), depth: 1, ..Default::default() }
}

/// 🧩️ Assembles a numeric cell only from separately staged fields and already paid empty buffers.
/// The caller binds the staged names, coordinate and numeric text to the issued mutation, and
/// retains and retires the constructed node until an actual decision accepts its custody.
pub fn assemble_scalar_numeric_cell(binding: &ScalarAddressBinding, source: RetainedCloneRef<'_, XmlNode>, address: RetainedCloneRef<'_, XlsxCellVacancyAddress>, parts: &mut ScalarNumericCellParts, output: &mut Option<XmlNode>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
    if binding.site(source, address).is_none() { return Err(ValueError::invariant("scalar numeric cell source changed")); }
    let typed = match &parts.cell_type {
        [None, None] => false,
        [Some(name), Some(value)] if name == "t" && value == "b" => true,
        _ => return Err(ValueError::invariant("scalar direct cell type is not staged")),
    };
    if output.is_some() || parts.cell_name.is_none() || parts.value_name.is_none() || parts.reference_name.is_none() || parts.reference.is_none() || parts.numeric_text.is_none() || !parts.cell_attrs.is_empty() || !parts.cell_children.is_empty() || !parts.value_children.is_empty() || parts.cell_attrs.capacity() < 1 + usize::from(typed) || parts.cell_children.capacity() < 1 || parts.value_children.capacity() < 1 { return Err(ValueError::invariant("scalar numeric cell inputs are not staged")); }
    let demand = scalar_numeric_cell_demand();
    if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 8 { return Ok(RetainedCloneStep::Progress(Default::default())); }
    if !effect.performed(8)? { return Err(ValueError::invariant("scalar numeric cell exceeded Work")); }
    parts.cell_attrs.push(XmlAttr { name: parts.reference_name.take().expect("staged reference name"), value: parts.reference.take().expect("staged reference") });
    if typed {
        let [name, value] = take(&mut parts.cell_type);
        parts.cell_attrs.push(XmlAttr { name: name.expect("staged type name"), value: value.expect("staged type") });
    }
    parts.value_children.push(XmlNode::Text { text: parts.numeric_text.take().expect("staged numeric text") });
    parts.cell_children.push(XmlNode::Element { name: parts.value_name.take().expect("staged value name"), attrs: Vec::new(), children: take(&mut parts.value_children) });
    *output = Some(XmlNode::Element { name: parts.cell_name.take().expect("staged cell name"), attrs: take(&mut parts.cell_attrs), children: take(&mut parts.cell_children) });
    Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
}
