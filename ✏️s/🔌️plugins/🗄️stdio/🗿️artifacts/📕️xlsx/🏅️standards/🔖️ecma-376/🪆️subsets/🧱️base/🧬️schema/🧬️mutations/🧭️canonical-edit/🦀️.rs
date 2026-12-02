//! 🧭️ Declarative SpreadsheetML mutation plans: every plan reads the BASE snapshot and builds the sparse typed diff of its own kind straight from the
//! payload, together with the concrete inverse that restores the exact absolute base
//! value. Revision-bound addresses an inverse must carry are computed against the state the forward leaves behind.

use super::*;
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_nodes::{text_element, set_attr, cell_value_of, rebuilt_cell, new_cell, cell_reference, materialized_dependents, old_children_spell_master};
use super::cell_address::array_groups::{array_formula_groups, validate_array_creation_bounds, validate_array_vacancy, ArrayCreationVacancyCursor, ArrayGroupStatus, OverlapStorage, OverlapStorageEffect};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::formula::content::{has_formula_content, FormulaContentCursor};
use std::sync::Arc;
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::inventory::{collect_references, part_root, qualified_like, shared_strings, workbook_path, workbook_sheets, SharedStrings};
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::array_edit::{array_group_for_cell, refuse_partial_array};
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::xml_edits::{removal_with_modifications_leaf, replacements_leaf};
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_placement::{cell_anchor_diff, worksheet_insertion, WorksheetInsertionProbe};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::diff::XlsxXmlPartDiff;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::diff::XlsxXmlPartInsertion;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::diff::XlsxXmlPartModification;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::diff::XlsxXmlPartRemoval;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::diff::XlsxXmlPartsDelta;
use semio_s_artifact_stdio_contract::list_delta::insertion_index;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxXmlPart;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{encode_cell_text, rich_string_text};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::attribute_value;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::sheet_metadata::{insertion_metadata, removal_metadata};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::column_letter;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::element_matches;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::expanded_element_name;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::namespace_scope;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::shift_shared_string_references;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::positioned_worksheet_children;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::PositionedWorksheetChild;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::WorksheetAxis;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::REL_TYPE_WORKSHEET;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::R_NS;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::R_NS_STRICT;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::SML_NS;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::SML_NS_STRICT;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::WORKSHEET_CONTENT_TYPE;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::worksheet_to_xml_with_namespace;
use semio_s_artifact_stdio_xml::schema::diff::{diff_at_path, XmlAttrModified, XmlAttributesDiff, XmlChildAdded, XmlChildModified, XmlChildrenDiff, XmlDiff, XmlElementDiff, XmlNodeDiff, XmlPatchView};
use semio_s_artifact_stdio_zip::opc::{fresh_relationship_id, resolve_relationship_target, OpcRelationship, OpcTargetMode};
use semio_s_artifact_stdio_zip::opc::diff::{OpcContentTypeEntriesDelta, OpcContentTypeRow, OpcContentTypesDiff, OpcDiff, OpcOwnerInsertion, OpcOwnerModification, OpcOwnerPatch, OpcOwnerRemoval, OpcOwnerRow, OpcOwnersDelta, OpcRelationshipsDelta};

const SPREADSHEETML_NAMESPACES: [&str; 2] = [SML_NS, SML_NS_STRICT];

/// 🧩️ The sparse diff one leaf produces, with the concrete mutations that undo it.
pub(crate) struct XlsxPlan {
    pub diff: XlsxDiff,
    pub inverse: Vec<XlsxMutation>,
}

type Planned = Result<XlsxPlan, String>;

#[path = "🔁️restore-shared/🦀️.rs"]
mod restore_shared;
pub(super) use restore_shared::restore_shared_formula_plan;

#[path = "🧮️outside-array/🦀️.rs"]
mod outside_array;
use outside_array::outside_array_matches;

//#region 🔖️DiffHelpers
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn children_leaf(removed: Vec<usize>, modified: Vec<XmlChildModified>, added: Vec<XmlChildAdded>) -> XmlNodeDiff {
    XmlNodeDiff::Element(XmlElementDiff { name: None, attributes: None, children: Some(XmlChildrenDiff { removed, modified, added }) })
}

/// 🌳 The element diff that sets attribute `name` of an element holding `attrs` to `value`.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn attribute_leaf(attrs: &[XmlAttr], name: &str, value: &str) -> XmlNodeDiff {
    XmlNodeDiff::Element(XmlElementDiff {
        name: None,
        attributes: Some(XmlAttributesDiff { order: attrs.iter().map(|attr| attr.name.clone()).collect(), modified: vec![XmlAttrModified { name: name.into(), value: value.into() }], ..Default::default() }),
        children: None,
    })
}

/// 🧩️ The diff that applies `leaf` to the node `node_path` names inside XML part `part_path`.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn part_diff(part_path: &str, node_path: &[usize], leaf: XmlNodeDiff) -> XlsxDiff {
    modified_parts(vec![(part_path.to_string(), diff_at_path(node_path, leaf))])
}

/// 🧩️ The diff that applies one XML diff to each named part.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn modified_parts(edits: Vec<(String, XmlDiff)>) -> XlsxDiff {
    if edits.is_empty() {
        return XlsxDiff::default();
    }
    let modified = edits.into_iter().map(|(id, document)| XlsxXmlPartModification { id, patch: XlsxXmlPartDiff { content_type: None, document: Some(document) } }).collect();
    XlsxDiff { opc: None, xml_parts: Some(XlsxXmlPartsDelta { modified, ..Default::default() }) }
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn node_at_mut<'a>(root: &'a mut XmlNode, path: &[usize]) -> Option<&'a mut XmlNode> {
    let Some((&index, rest)) = path.split_first() else { return Some(root) };
    let XmlNode::Element { children, .. } = root else { return None };
    node_at_mut(children.get_mut(index)?, rest)
}

//#endregion 🔖️DiffHelpers

//#region 🔖️CellPlans
/// 🔎️ Validates an authored array rectangle before any XML is changed.
pub(super) fn validate_array_creation(snapshot: &XlsxSnapshot, create: &create_array_formula::CreateArrayFormula) -> Result<(), String> {
    checked_array_creation(snapshot, create).map(|_| ())
}

fn checked_array_creation<'a>(snapshot: &'a XlsxSnapshot, create: &create_array_formula::CreateArrayFormula) -> Result<cell_address::ResolvedXlsxWorksheetAddress<'a>, String> {
    let worksheet = array_creation_worksheet(snapshot, create)?;
    let root = part_root(snapshot, &create.worksheet.part_path)?;
    validate_array_vacancy(root, array_creation_bounds(create))?;
    Ok(worksheet)
}

fn array_creation_worksheet<'a>(snapshot: &'a XlsxSnapshot, create: &create_array_formula::CreateArrayFormula) -> Result<cell_address::ResolvedXlsxWorksheetAddress<'a>, String> {
    let worksheet = cell_address::resolve_xlsx_worksheet_address(snapshot, &create.worksheet)?;
    validate_array_creation_fields(create)?;
    Ok(worksheet)
}

fn validate_array_creation_fields(create: &ArrayCreation) -> Result<(), String> {
    if !has_formula_content(&create.formula) { return Err("invalid array formula or rectangle".into()); }
    validate_array_creation_bounds(array_creation_bounds(create)).map_err(str::to_owned)
}

fn array_creation_bounds(create: &create_array_formula::CreateArrayFormula) -> (u32, u32, u32, u32) { (create.first_row, create.first_col, create.last_row, create.last_col) }

type ArrayCreation = create_array_formula::CreateArrayFormula;

/// 🧮️ Retains vacancy validation for one immutable workbook and one array creation payload.
pub struct ArrayCreationPreview {
    snapshot: Arc<XlsxSnapshot>,
    creation: Option<ArrayCreation>,
    part_index: usize,
    vacancy: ArrayCreationVacancyCursor,
    content: Option<FormulaContentCursor>,
    refused: bool,
}

impl ArrayCreationPreview {
    /// 🔐️ Verifies the worksheet revision and binds the preview to the supplied workbook.
    pub fn new(snapshot: Arc<XlsxSnapshot>, creation: ArrayCreation) -> Result<Self, String> {
        let part_index = cell_address::resolve_xlsx_worksheet_address(&snapshot, &creation.worksheet)?.part_index;
        let bounds = array_creation_bounds(&creation);
        validate_array_creation_bounds(bounds)?;
        Ok(Self::at_validated_part(snapshot, creation, part_index, bounds))
    }

    /// 📨 Takes the worksheet address and formula only after checking both original payloads.
    /// The caller funds the fixed owner transfers and keeps the Store read alive for the shared alias.
    pub fn take_from_worksheet(
        snapshot: &Arc<XlsxSnapshot>, worksheet: &mut Option<cell_address::XlsxWorksheetAuthority>,
        bounds: (u32, u32, u32, u32), formula: &mut Option<String>,
    ) -> Result<Self, &'static str> {
        let authority = worksheet.as_ref().ok_or("missing worksheet authority")?;
        if !authority.matches_snapshot(snapshot) { return Err("worksheet authority has a different snapshot"); }
        validate_array_creation_bounds(bounds)?;
        if formula.is_none() { return Err("missing array formula"); }
        let (worksheet, part_index) = worksheet.take().expect("checked worksheet authority").into_parts(snapshot).expect("checked workbook owner");
        let (first_row, first_col, last_row, last_col) = bounds;
        let creation = ArrayCreation { worksheet, first_row, first_col, last_row, last_col, formula: formula.take().expect("checked formula") };
        Ok(Self::at_validated_part(Arc::clone(snapshot), creation, part_index, bounds))
    }

    fn at_validated_part(snapshot: Arc<XlsxSnapshot>, creation: ArrayCreation, part_index: usize, bounds: (u32, u32, u32, u32)) -> Self {
        Self { snapshot, creation: Some(creation), part_index, vacancy: ArrayCreationVacancyCursor::new(bounds), content: Some(FormulaContentCursor::default()), refused: false }
    }

    /// ⏭️ Advances formula content and then vacancy validation against the bound workbook.
    pub fn advance(&mut self, grant: usize) -> Result<(usize, ArrayGroupStatus), String> {
        if self.refused || self.vacancy.is_retiring() { return Err("array creation preview was refused".into()); }
        if let Some(cursor) = &mut self.content {
            let (work, result) = cursor.advance(&self.creation.as_ref().expect("creation payload").formula, grant);
            return match result { None if work == 0 => Ok((0, ArrayGroupStatus::NeedBudget(1))), None => Ok((work, ArrayGroupStatus::Progress)), Some(true) => { self.content = None; Ok((work, ArrayGroupStatus::Progress)) }, Some(false) => { self.refused = true; Err("invalid array formula or rectangle".into()) } };
        }
        if self.vacancy.is_complete() { return Ok((0, ArrayGroupStatus::Complete)); }
        let root = self.snapshot.xml_parts[self.part_index].document.root.as_ref().expect("verified worksheet root");
        let result = self.vacancy.advance(root, grant);
        self.refused = result.is_err();
        result
    }

    /// 📦️ Quotes or admits overlap storage, and retires it separately after scanning.
    pub fn storage_demand(&self, demand: OverlapStorage) -> OverlapStorageEffect { self.vacancy.storage_demand(demand) }
    pub fn reserve(&mut self, demand: OverlapStorage) -> Result<OverlapStorageEffect, &'static str> { self.vacancy.reserve(demand) }
    pub fn next_release_bytes(&self) -> usize { self.vacancy.next_release_bytes() }
    pub fn release_storage(&mut self, granted: usize) -> usize { self.vacancy.release_storage(granted) }

    /// 🛑️ Starts full retirement and forbids further preview or prepared handoff.
    pub fn begin_retirement(&mut self) { self.vacancy.begin_retirement(); }

    /// 📨️ Transfers the held diagnostic for separately admitted framework retirement.
    pub fn take_retirement_diagnostic(&mut self) -> Option<String> { self.vacancy.take_retirement_diagnostic() }

    /// ✅️ Reports when internal vacancy allocations and its diagnostic have been transferred or released.
    pub fn retirement_ready(&self) -> bool { self.vacancy.retirement_ready() }

    /// 📤️ Transfers both remaining owners after the caller admits the fixed-size transfer.
    /// The caller retires the creation and releases the snapshot alias while the Store read remains alive.
    pub fn into_retirement_parts(self) -> Result<(Arc<XlsxSnapshot>, Option<ArrayCreation>), Self> {
        if !self.retirement_ready() { return Err(self); }
        Ok((self.snapshot, self.creation))
    }

    /// 📦️ Prepares the forward diff for the bound snapshot after vacancy validation and storage retirement.
    pub fn prepared_diff(&self) -> Result<XlsxDiff, String> {
        if self.refused || self.vacancy.is_retiring() || !self.vacancy.is_complete() { return Err("array creation vacancy is incomplete".into()); }
        if self.next_release_bytes() != 0 { return Err("retire array vacancy storage before applying the preview".into()); }
        let creation = self.creation.as_ref().expect("completed creation payload");
        let root = self.snapshot.xml_parts[self.part_index].document.root.as_ref().expect("verified worksheet root");
        let (node, _) = cell_address::scoped_node_at_path(root, &creation.worksheet.node_path)?;
        if creation.worksheet.node_path.as_slice() != [self.vacancy.sheet_data_index(root)?] { return Err("created array group is invalid".into()); }
        finish_array_formula_plan(&self.snapshot, creation, ArrayCreationPlanMode::Forward, cell_address::ResolvedXlsxWorksheetAddress { part_index: self.part_index, node }, Some(self.vacancy.insertion_placement()?)).map(|plan| plan.diff)
    }

    /// 🧾️ Transfers the verified operation after applying its forward diff to a new preview.
    pub fn finish(&mut self) -> Result<(ArrayCreation, XlsxSnapshot), String> {
        let next = protocol::apply_diff_cold(&self.prepared_diff()?, &self.snapshot).map_err(|error| error.to_string())?;
        self.refused = true;
        Ok((self.creation.take().expect("completed creation payload"), next))
    }
}

/// 🚦️ Selects forward planning or an exact undo for array creation.
pub(super) enum ArrayCreationPlanMode { Forward, WithInverse }

/// ➕️ Creates an array anchor and requests recalculation.
pub(super) fn create_array_formula_plan(snapshot: &XlsxSnapshot, create: &create_array_formula::CreateArrayFormula, mode: ArrayCreationPlanMode) -> Planned {
    finish_array_formula_plan(snapshot, create, mode, checked_array_creation(snapshot, create)?, None)
}

fn finish_array_formula_plan(snapshot: &XlsxSnapshot, create: &create_array_formula::CreateArrayFormula, mode: ArrayCreationPlanMode, resolved: cell_address::ResolvedXlsxWorksheetAddress<'_>, verified_placement: Option<(Option<usize>, WorksheetInsertionProbe)>) -> Planned {
    let original = resolved.node;
    let vacancy = cell_address::XlsxCellVacancyAddress { worksheet: create.worksheet.clone(), row: create.first_row, column: create.first_col, placement: None };
    let first = format!("{}{}", column_letter(create.first_col), create.first_row);
    let last = format!("{}{}", column_letter(create.last_col), create.last_row);
    let range = if first == last { first } else { format!("{first}:{last}") };
    let include_inverse = matches!(mode, ArrayCreationPlanMode::WithInverse);
    let CellInsertion { mut diff, after, .. } = prepare_cell_insertion(snapshot, &vacancy, &XlsxCellValue::Formula { expr: create.formula.clone(), cached: None }, None, true, Some((range, resolved, include_inverse, verified_placement)))?;
    let mut inverse = Vec::new();
    if let Some(after) = after {
        let groups = array_formula_groups(&after)?;
        if !groups.iter().any(|g| (g.first_row, g.first_col, g.last_row, g.last_col) == array_creation_bounds(create)) { return Err("created array group is invalid".into()); }
        let worksheet = cell_address::worksheet_address_in(snapshot, &create.worksheet.part_path, &after, create.worksheet.node_path.clone())?;
        inverse.push(XlsxMutation::ReplaceArrayCells(replace_array_cells::ReplaceArrayCells { worksheet, first_row: create.first_row, first_col: create.first_col, last_row: create.last_row, last_col: create.last_col, cells: Vec::new(), restore: Some(original.clone()) }));
    }
    if let Some(calculation) = super::calculation_properties::plan_full_calculation(snapshot, true)? {
        let calculation = calculation.plan(snapshot, include_inverse).map_err(|_| "array calculation request was refused")?;
        inverse.splice(0..0, calculation.inverse);
        protocol::ColdMutationDiff::absorb(&mut diff, calculation.diff);
    }
    Ok(XlsxPlan { diff, inverse })
}

/// 🧮️ Rewrites an array anchor and invalidates every existing member cache as one diff.
pub(super) fn update_array_formula_plan(snapshot: &XlsxSnapshot, update: &update_array_formula::UpdateArrayFormula) -> Planned {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::worksheet_cell_refs;
    let anchor = cell_address::resolve_xlsx_cell_address(snapshot, &update.address)?;
    let root = part_root(snapshot, &update.address.part_path)?;
    let group = array_formula_groups(root)?.into_iter().find(|group| group.anchor_path == update.address.node_path).ok_or_else(|| "array formula anchor required".to_string())?;
    if let Some(cache) = &update.cache {
        if update.formula.is_some() || update.restore.is_some() || cache.len() as u64 != u64::from(group.last_row - group.first_row + 1) * u64::from(group.last_col - group.first_col + 1) || cache.iter().any(|value| !matches!(value, XlsxCellValue::Number(_) | XlsxCellValue::Boolean(_) | XlsxCellValue::InlineString(_) | XlsxCellValue::Error(_))) { return Err("array cache requires one scalar result per member".into()); }
        let scope = cell_address::addressed_cell_scope(snapshot, &update.address)?;
        let XlsxCellValue::Formula { expr, .. } = cell_value_of(snapshot, &update.address.part_path, anchor.node, &scope, &update.address.namespace_uri, Some(&update.address.node_path))? else { return Err("array anchor has no formula".into()) };
        let sheet_path = update.address.node_path.get(..update.address.node_path.len().checked_sub(2).ok_or("invalid array anchor path")?).ok_or("invalid array anchor path")?.to_vec();
        let (original, _) = cell_address::scoped_node_at_path(root, &sheet_path)?;
        let original = original.clone();
        let mut next = snapshot.clone();
        for (index, value) in cache.iter().enumerate() {
            let width = (group.last_col - group.first_col + 1) as usize;
            let row = group.first_row + (index / width) as u32;
            let col = group.first_col + (index % width) as u32;
            let current = part_root(&next, &update.address.part_path)?;
            let path = worksheet_cell_refs(current)?.into_iter().find(|cell| cell.row == row && cell.col == col).map(|cell| cell.path);
            let value = if row == group.first_row && col == group.first_col { XlsxCellValue::Formula { expr: expr.clone(), cached: Some(Box::new(value.clone())) } } else { value.clone() };
            let plan = if let Some(path) = path {
                let address = cell_address::cell_address_in(&next, &update.address.part_path, current, path)?;
                set_cell_plan_inner(&next, &address, &value, None, true, true)?
            } else {
                let worksheet = cell_address::worksheet_address_in(&next, &update.address.part_path, current, sheet_path.clone())?;
                insert_cell_plan_inner(&next, &cell_address::XlsxCellVacancyAddress { worksheet, row, column: col, placement: None }, &value, None, true)?
            };
            next = protocol::apply_diff_cold(&plan.diff, &next).map_err(|error| error.to_string())?;
        }
        let after_root = part_root(&next, &update.address.part_path)?;
        if !array_formula_groups(after_root)?.iter().any(|candidate| (candidate.first_row, candidate.first_col, candidate.last_row, candidate.last_col) == (group.first_row, group.first_col, group.last_row, group.last_col)) { return Err("array cache changed group identity".into()); }
        let (after, _) = cell_address::scoped_node_at_path(after_root, &sheet_path)?;
        if *after == original { return Ok(XlsxPlan { diff: XlsxDiff::default(), inverse: Vec::new() }); }
        let worksheet = cell_address::worksheet_address_in(&next, &update.address.part_path, after_root, sheet_path.clone())?;
        let inverse = XlsxMutation::ReplaceArrayCells(replace_array_cells::ReplaceArrayCells { worksheet, first_row: group.first_row, first_col: group.first_col, last_row: group.last_row, last_col: group.last_col, cells: Vec::new(), restore: Some(original) });
        return Ok(XlsxPlan { diff: part_diff(&update.address.part_path, &sheet_path, XmlNodeDiff::Replace { node: Some(after.clone()) }), inverse: vec![inverse] });
    }
    if update.formula.as_ref().is_some_and(|formula| formula.is_empty()) || (update.formula.is_some() && update.restore.is_some()) { return Err("array update requires a nonempty formula or an inverse, not both".into()); }
    let refs = worksheet_cell_refs(root)?;
    let members: Vec<_> = refs.iter().filter(|cell| group.contains(cell.row, cell.col)).collect();
    let mut originals = Vec::with_capacity(members.len());
    let mut replacements = Vec::new();
    let mut after = root.clone();
    for cell in members {
        originals.push(update_array_formula::ArrayFormulaNode { path: cell.path.clone(), node: cell.node.clone() });
        let next = if let Some(restore) = &update.restore {
            let mut candidates = restore.iter().filter(|item| item.path == cell.path);
            let item = candidates.next().ok_or_else(|| "array inverse is missing a member".to_string())?;
            if candidates.next().is_some() || cell_reference(&item.node, &cell.scope, &cell.namespace)? != cell_reference(cell.node, &cell.scope, &cell.namespace)? { return Err("array inverse member identity mismatch".into()); }
            item.node.clone()
        } else {
            let mut node = cell.node.clone();
            let XmlNode::Element { attrs, children, .. } = &mut node else { unreachable!() };
            set_attr(attrs, "t", None);
            let mut kept = Vec::new();
            for mut child in std::mem::take(children) {
                let scope = namespace_scope(&cell.scope, &child);
                if element_matches(&child, &scope, &[cell.namespace.as_str()], "v")? || element_matches(&child, &scope, &[cell.namespace.as_str()], "is")? { continue; }
                if cell.path == group.anchor_path && element_matches(&child, &scope, &[cell.namespace.as_str()], "f")? {
                    if let (Some(formula), XmlNode::Element { children, .. }) = (&update.formula, &mut child) { *children = vec![XmlNode::Text { text: formula.clone() }]; }
                }
                kept.push(child);
            }
            *children = kept;
            node
        };
        if next != *cell.node {
            *node_at_mut(&mut after, &cell.path).ok_or_else(|| "array member path is stale".to_string())? = next.clone();
            replacements.push((cell.path.clone(), next));
        }
    }
    if update.restore.as_ref().is_some_and(|nodes| nodes.len() != originals.len()) { return Err("array inverse has extra members".into()); }
    if !array_formula_groups(&after)?.contains(&group) { return Err("array update changed group identity".into()); }
    if replacements.is_empty() { return Ok(XlsxPlan { diff: XlsxDiff::default(), inverse: Vec::new() }); }
    let address = cell_address::cell_address_in(snapshot, &update.address.part_path, &after, update.address.node_path.clone())?;
    let inverse = XlsxMutation::UpdateArrayFormula(update_array_formula::UpdateArrayFormula { address, formula: None, cache: None, restore: Some(originals) });
    let edits = replacements.iter().map(|(path, node)| (path.as_slice(), node.clone())).collect();
    let _ = anchor;
    Ok(XlsxPlan { diff: modified_parts(vec![(update.address.part_path.clone(), diff_at_path(&[], replacements_leaf(edits)))]), inverse: vec![inverse] })
}

/// 🧮️ Applies a complete scalar matrix to an array rectangle and retains exact XML for its inverse.
pub(super) fn replace_array_cells_plan(snapshot: &XlsxSnapshot, replace: &replace_array_cells::ReplaceArrayCells) -> Planned {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::worksheet_cell_refs;
    let resolved = cell_address::resolve_xlsx_worksheet_address(snapshot, &replace.worksheet)?;
    let root = part_root(snapshot, &replace.worksheet.part_path)?;
    let bounds = |group: &semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::array_formula::ArrayFormulaGroup| (group.first_row, group.first_col, group.last_row, group.last_col);
    let expected = (replace.first_row, replace.first_col, replace.last_row, replace.last_col);
    if replace.first_row == 0 || replace.first_row > replace.last_row || replace.first_col > replace.last_col { return Err("invalid array rectangle".into()); }
    let sheet_scope = cell_address::addressed_worksheet_scope(snapshot, &replace.worksheet)?;
    let original = resolved.node;
    let (next, restore_diff) = if let Some(restore) = &replace.restore {
        if !replace.cells.is_empty() { return Err("array inverse cannot carry cell values".into()); }
        let mut restored_root = root.clone();
        *node_at_mut(&mut restored_root, &replace.worksheet.node_path).ok_or_else(|| "array worksheet path is stale".to_string())? = restore.clone();
        if !array_formula_groups(&restored_root)?.iter().any(|group| bounds(group) == expected) && !array_formula_groups(root)?.iter().any(|group| bounds(group) == expected) { return Err("array inverse must restore or replace its group".into()); }
        if !outside_array_matches(original, restore, &sheet_scope, &replace.worksheet.namespace_uri, expected)? { return Err("array inverse changed outside its rectangle".into()); }
        let diff = part_diff(&replace.worksheet.part_path, &replace.worksheet.node_path, XmlNodeDiff::Replace { node: Some(restore.clone()) });
        let next = protocol::apply_diff_cold(&diff, snapshot).map_err(|error| error.to_string())?;
        (next, Some(diff))
    } else {
        if !array_formula_groups(root)?.iter().any(|group| bounds(group) == expected) { return Err("array replacement must cover one complete group".into()); }
        let area = u64::from(replace.last_row - replace.first_row + 1) * u64::from(replace.last_col - replace.first_col + 1);
        let mut positions = std::collections::BTreeSet::new();
        for cell in &replace.cells {
            if !(replace.first_row..=replace.last_row).contains(&cell.row) || !(replace.first_col..=replace.last_col).contains(&cell.column) || !positions.insert((cell.row, cell.column)) { return Err("array replacement contains a duplicate or out-of-range cell".into()); }
        }
        if positions.len() as u64 != area { return Err("array replacement must select every cell including vacancies".into()); }
        let existing: std::collections::BTreeSet<_> = worksheet_cell_refs(root)?.into_iter().map(|cell| (cell.row, cell.col)).collect();
        let mut next = snapshot.clone();
        for cell in &replace.cells {
            if matches!(&cell.value, XlsxCellValue::Empty) && !existing.contains(&(cell.row, cell.column)) { continue; }
            let current_root = part_root(&next, &replace.worksheet.part_path)?;
            let path = worksheet_cell_refs(current_root)?.into_iter().find(|candidate| candidate.row == cell.row && candidate.col == cell.column).map(|candidate| candidate.path);
            let plan = if let Some(path) = path {
                let address = cell_address::cell_address_in(&next, &replace.worksheet.part_path, current_root, path)?;
                let resolved = cell_address::resolve_xlsx_cell_address(&next, &address)?;
                let styled = matches!(resolved.node, XmlNode::Element { attrs, .. } if attrs.iter().any(|attr| attr.name == "s"));
                if (cell.row, cell.column) != (replace.first_row, replace.first_col) && !matches!(&cell.value, XlsxCellValue::Empty | XlsxCellValue::Formula { .. }) {
                    let scope = cell_address::addressed_cell_scope(&next, &address)?;
                    if cell_value_of(&next, &address.part_path, resolved.node, &scope, &address.namespace_uri, Some(&address.node_path))? == cell.value { continue; }
                }
                if matches!(&cell.value, XlsxCellValue::Empty) && !styled { Some(remove_cell_plan_inner(&next, &address, false, true)?) }
                else { Some(set_cell_plan_inner(&next, &address, &cell.value, None, true, false)?) }
            } else if matches!(&cell.value, XlsxCellValue::Empty) { None } else {
                let worksheet = cell_address::worksheet_address_in(&next, &replace.worksheet.part_path, current_root, replace.worksheet.node_path.clone())?;
                let address = cell_address::XlsxCellVacancyAddress { worksheet, row: cell.row, column: cell.column, placement: None };
                Some(insert_cell_plan_inner(&next, &address, &cell.value, None, true)?)
            };
            if let Some(plan) = plan { next = protocol::apply_diff_cold(&plan.diff, &next).map_err(|error| error.to_string())?; }
        }
        (next, None)
    };
    let after_root = part_root(&next, &replace.worksheet.part_path)?;
    let (after, _) = cell_address::scoped_node_at_path(after_root, &replace.worksheet.node_path)?;
    if replace.restore.is_none() && !outside_array_matches(original, after, &sheet_scope, &replace.worksheet.namespace_uri, expected)? { return Err("array replacement changed outside its rectangle".into()); }
    if after == original { return Ok(XlsxPlan { diff: XlsxDiff::default(), inverse: Vec::new() }); }
    let worksheet = cell_address::worksheet_address_in(&next, &replace.worksheet.part_path, after_root, replace.worksheet.node_path.clone())?;
    let inverse = XlsxMutation::ReplaceArrayCells(replace_array_cells::ReplaceArrayCells { worksheet, first_row: replace.first_row, first_col: replace.first_col, last_row: replace.last_row, last_col: replace.last_col, cells: Vec::new(), restore: Some(original.clone()) });
    let diff = restore_diff.unwrap_or_else(|| part_diff(&replace.worksheet.part_path, &replace.worksheet.node_path, XmlNodeDiff::Replace { node: Some(after.clone()) }));
    Ok(XlsxPlan { diff, inverse: vec![inverse] })
}

/// ✍️ Replaces the addressed cell (by `node` verbatim, or by `value` rebuilt in place); the inverse restores the cell it held, carrying that element verbatim when
/// rebuilding it from its typed value would lose something, and is named by the address the cell has afterwards. A shared-formula master that stops being that group's
/// formula first turns every dependent of its group into an explicit formula, so no other cell changes what it computes; the inverse restores each of them verbatim.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn set_cell_plan(snapshot: &XlsxSnapshot, address: &cell_address::XlsxCellAddress, value: &XlsxCellValue, node: Option<&XmlNode>) -> Planned {
    set_cell_plan_inner(snapshot, address, value, node, false, false)
}

fn set_cell_plan_inner(snapshot: &XlsxSnapshot, address: &cell_address::XlsxCellAddress, value: &XlsxCellValue, node: Option<&XmlNode>, whole_array: bool, preserve_array: bool) -> Planned {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::shared_formula_index;
    let resolved = cell_address::resolve_xlsx_cell_address(snapshot, address)?;
    let array = array_group_for_cell(snapshot, address)?;
    if !whole_array && array.as_ref().is_some_and(|group| !group.is_single()) { return Err("a multi-cell array formula must be edited as a whole range".into()); }
    let scope = cell_address::addressed_cell_scope(snapshot, address)?;
    let at = Some(address.node_path.as_slice());
    let old_value = cell_value_of(snapshot, &address.part_path, resolved.node, &scope, &address.namespace_uri, at)?;
    let mut next = match node {
        Some(node) => {
            let parent_path = &address.node_path[..address.node_path.len().saturating_sub(1)];
            let root = part_root(snapshot, &address.part_path)?;
            let (_, parent_scope) = cell_address::scoped_node_at_path(root, parent_path)?;
            if cell_reference(node, &parent_scope, &address.namespace_uri)? != attribute_value(resolved.node, &scope, &[""], "r")? {
                return Err("a verbatim cell replacement must preserve its reference".into());
            }
            node.clone()
        }
        None => rebuilt_cell(resolved.node, &scope, &address.namespace_uri, value, &old_value)?,
    };
    if node.is_none() && !preserve_array && array.is_some_and(|group| whole_array || group.is_single()) && matches!((&old_value, value), (XlsxCellValue::Formula { expr: old, .. }, XlsxCellValue::Formula { expr: new, .. }) if whole_array || old != new) {
        if let XmlNode::Element { children, .. } = &mut next {
            for formula in children {
                let formula_scope = namespace_scope(&scope, formula);
                if element_matches(formula, &formula_scope, &[address.namespace_uri.as_str()], "f")? {
                    if let XmlNode::Element { attrs, .. } = formula { attrs.retain(|attr| !matches!(attr.name.as_str(), "t" | "ref")); }
                }
            }
        }
    }
    if next == *resolved.node {
        return Ok(XlsxPlan { diff: XlsxDiff::default(), inverse: Vec::new() });
    }
    let XmlNode::Element { children: old_children, .. } = resolved.node else { unreachable!() };
    let XmlNode::Element { children: next_children, .. } = &next else { return Err("XLSX cell replacement is not an element".into()) };
    let group = shared_formula_index(old_children, &scope, &address.namespace_uri)?;
    let dependents = match group {
        Some(index) if matches!(&old_value, XlsxCellValue::Formula { expr, .. } if !expr.is_empty()) && shared_formula_index(next_children, &scope, &address.namespace_uri)?.as_deref() != Some(index.as_str()) && old_children_spell_master(old_children, &scope, &address.namespace_uri)? => {
            materialized_dependents(snapshot, &address.part_path, &index, &address.node_path)?
        }
        _ => Vec::new(),
    };
    let after_value = cell_value_of(snapshot, &address.part_path, &next, &scope, &address.namespace_uri, at)?;
    let exact = (rebuilt_cell(&next, &scope, &address.namespace_uri, &old_value, &after_value)? != *resolved.node).then(|| resolved.node.clone());
    let root = part_root(snapshot, &address.part_path)?;
    let mut edits = vec![(address.node_path.as_slice(), next)];
    edits.extend(dependents.iter().map(|(path, _, replacement, _)| (path.as_slice(), replacement.clone())));
    let patch = replacements_leaf(edits);
    let view = XmlPatchView::new(root, &patch).map_err(|error| error.to_string())?;
    let restored = cell_address::cell_address_in_view(snapshot, &address.part_path, &view, address.node_path.clone())?;
    let anchor = set_cell::SetCell { address: restored, value: old_value, node: exact };
    let inverse = if dependents.is_empty() {
        XlsxMutation::SetCell(anchor)
    } else {
        let mut followers = Vec::new();
        for (path, original, _, original_value) in dependents {
            let dependent = cell_address::cell_address_in_view(snapshot, &address.part_path, &view, path)?;
            followers.push(set_cell::SetCell { address: dependent, value: original_value, node: Some(original) });
        }
        let refs = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::worksheet_cell_refs(root)?;
        let mut members = followers.iter().map(|follower| refs.iter().find(|cell| cell.path == follower.address.node_path).map(|cell| restore_shared_formula::SharedFormulaMember { row: cell.row, column: cell.col }).ok_or("missing materialized follower")).collect::<Result<Vec<_>, _>>()?;
        members.sort_by_key(|member| (member.row, member.column));
        XlsxMutation::RestoreSharedFormula(restore_shared_formula::RestoreSharedFormula { set_anchor: Some(anchor), insert_anchor: None, followers, members })
    };
    Ok(XlsxPlan { diff: part_diff(&address.part_path, &[], patch), inverse: vec![inverse] })
}

/// 🔎️ Whether a shared-formula cell carries its group's formula text itself, which makes it the master.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
/// ➕️ Inserts a worksheet cell, creating its row when necessary and preserving neighboring coordinates.
pub(super) fn insert_cell_plan(snapshot: &XlsxSnapshot, address: &cell_address::XlsxCellVacancyAddress, value: &XlsxCellValue, exact: Option<&XmlNode>) -> Planned {
    insert_cell_plan_inner(snapshot, address, value, exact, false)
}

fn insert_cell_plan_inner(snapshot: &XlsxSnapshot, address: &cell_address::XlsxCellVacancyAddress, value: &XlsxCellValue, exact: Option<&XmlNode>, whole_array: bool) -> Planned {
    let CellInsertion { diff, created, keep_row, .. } = prepare_cell_insertion(snapshot, address, value, exact, whole_array, None)?;
    let created = created.ok_or("scalar insertion undo address missing")?;
    Ok(XlsxPlan { diff, inverse: vec![XlsxMutation::RemoveCell(remove_cell::RemoveCell { address: created, keep_row })] })
}

struct CellInsertion { diff: XlsxDiff, after: Option<XmlNode>, created: Option<cell_address::XlsxCellAddress>, keep_row: bool }

fn prepare_cell_insertion(snapshot: &XlsxSnapshot, address: &cell_address::XlsxCellVacancyAddress, value: &XlsxCellValue, exact: Option<&XmlNode>, whole_array: bool, array: Option<(String, cell_address::ResolvedXlsxWorksheetAddress<'_>, bool, Option<(Option<usize>, WorksheetInsertionProbe)>)>) -> Result<CellInsertion, String> {
    let (array_range, resolved, retain_after, verified_placement) = match array {
        Some((range, worksheet, retain_after, verified)) => (Some(range), worksheet, retain_after, verified),
        None => (None, cell_address::resolve_xlsx_cell_vacancy_address(snapshot, address)?, false, None),
    };
    if !whole_array { refuse_partial_array(snapshot, &address.worksheet.part_path, address.row, address.column)?; }
    let worksheet = &address.worksheet;
    let namespace = worksheet.namespace_uri.as_str();
    let row_number = address.row;
    let column = address.column;
    let axis = WorksheetAxis::Columns(row_number);
    let reference = format!("{}{row_number}", column_letter(column));
    let root = snapshot.xml_parts[resolved.part_index].document.root.as_ref().ok_or_else(|| format!("worksheet part {} has no root", worksheet.part_path))?;
    if array_range.is_some() && verified_placement.is_none() { cell_address::validate_cell_edit_worksheet_location(root, &worksheet.node_path)?; }
    let (_, sheet_data_scope) = cell_address::scoped_node_at_path(root, &worksheet.node_path)?;
    let XmlNode::Element { name: sheet_data_name, children: rows, .. } = resolved.node else { unreachable!() };
    let physical = address.placement.as_ref().map(|placement| placement.index);
    let unanchor = address.placement.as_ref().is_some_and(|placement| placement.unanchor_next);
    let make_cell = |cell_name: String, scope: &[(String, String)], previous| -> Result<XmlNode, String> {
        if let Some(node) = exact {
            if axis.coordinate(cell_reference(node, scope, namespace)?, previous)? != column {
                return Err(format!("a verbatim cell must resolve to {reference}"));
            }
            Ok(node.clone())
        } else {
            let mut cell = new_cell(cell_name, scope, namespace, &reference, value)?;
            if let Some(range) = &array_range {
                let cell_scope = namespace_scope(scope, &cell);
                let XmlNode::Element { children, .. } = &mut cell else { unreachable!() };
                let formula = children.iter_mut().find(|node| element_matches(node, &namespace_scope(&cell_scope, node), &[namespace], "f").unwrap_or(false)).ok_or("created anchor formula missing")?;
                let XmlNode::Element { attrs, .. } = formula else { unreachable!() };
                set_attr(attrs, "t", Some("array".into()));
                set_attr(attrs, "ref", Some(range.clone()));
            }
            Ok(cell)
        }
    };
    let mut matching_row = verified_placement.and_then(|(row, _)| row).map(|index| (index, &rows[index], namespace_scope(&sheet_data_scope, &rows[index])));
    if verified_placement.is_none() {
        for row in positioned_worksheet_children(rows, &sheet_data_scope, namespace, WorksheetAxis::Rows) { let row = row?; if row.position == row_number { matching_row = Some((row.index, row.node, row.scope)); break; } }
    }
    let mut after = retain_after.then(|| root.clone());
    let mut cell_path = worksheet.node_path.clone();
    let keep_row = matching_row.is_some();
    let (parent_depth, leaf) = if let Some((row_index, row, row_scope)) = matching_row {
        let XmlNode::Element { name, children, .. } = row else { unreachable!() };
        let (index, previous, next) = if let Some((_, probe)) = verified_placement { let (index, previous) = probe.resolve(axis, column)?; (index, previous, None) } else { let slot = worksheet_insertion(children, &row_scope, namespace, axis, column, physical)?; (slot.index, slot.previous, slot.next) };
        let cell = make_cell(qualified_like(name, "c"), &row_scope, previous)?;
        cell_path.push(row_index);
        let after_children = after.as_mut().map(|root| {
            let Some(XmlNode::Element { children, .. }) = node_at_mut(root, &cell_path) else { unreachable!("verified row in worksheet clone") };
            children
        });
        let mut modified = Vec::new();
        if unanchor {
            let next = next.filter(|next| next.explicit && Some(next.position) == column.checked_add(1)).ok_or_else(|| "XLSX cell placement has no consecutive anchored successor".to_string())?;
            let XmlNode::Element { attrs, .. } = next.node else { unreachable!() };
            let anchor = format!("{}{row_number}", column_letter(next.position));
            if !attrs.last().is_some_and(|attr| attr.name == "r" && attr.value == anchor) {
                return Err("XLSX cell placement does not match the successor anchor".into());
            }
            modified.push(XmlChildModified { index: next.index, diff: cell_anchor_diff(attrs, None) });
        }
        if let Some(children) = after_children { children.insert(index, cell.clone()); }
        let parent_depth = cell_path.len();
        cell_path.push(index);
        (parent_depth, children_leaf(Vec::new(), modified, vec![XmlChildAdded { index, item: cell }]))
    } else {
        if unanchor {
            return Err("XLSX cell placement cannot unanchor a cell in a missing row".into());
        }
        let index = if let Some((_, probe)) = verified_placement { probe.resolve(WorksheetAxis::Rows, row_number)?.0 } else { worksheet_insertion(rows, &sheet_data_scope, namespace, WorksheetAxis::Rows, row_number, physical)?.index };
        let row_name = qualified_like(sheet_data_name, "row");
        let cell = make_cell(qualified_like(&row_name, "c"), &sheet_data_scope, None)?;
        let row = XmlNode::Element { name: row_name, attrs: vec![XmlAttr { name: "r".into(), value: row_number.to_string() }], children: vec![cell] };
        if let Some(root) = &mut after {
            let Some(XmlNode::Element { children, .. }) = node_at_mut(root, &worksheet.node_path) else { unreachable!("verified rows in worksheet clone") };
            children.insert(index, row.clone());
        }
        let parent_depth = cell_path.len();
        cell_path.extend([index, 0]);
        (parent_depth, children_leaf(Vec::new(), Vec::new(), vec![XmlChildAdded { index, item: row }]))
    };
    let document = diff_at_path(&cell_path[..parent_depth], leaf);
    let created = if array_range.is_none() {
        let patch = document.root.as_ref().ok_or("insertion worksheet patch missing")?;
        let view = XmlPatchView::new(root, patch).map_err(|error| error.to_string())?;
        Some(cell_address::cell_address_in_view(snapshot, &worksheet.part_path, &view, cell_path)?)
    } else { None };
    let diff = modified_parts(vec![(worksheet.part_path.clone(), document)]);
    Ok(CellInsertion { diff, after, created, keep_row })
}

/// ➖️ Removes the addressed cell and materializes a following implicit coordinate when removal would move it.
pub(super) fn remove_cell_plan(snapshot: &XlsxSnapshot, address: &cell_address::XlsxCellAddress, keep_row: bool) -> Planned {
    remove_cell_plan_inner(snapshot, address, keep_row, false)
}

fn remove_cell_plan_inner(snapshot: &XlsxSnapshot, address: &cell_address::XlsxCellAddress, keep_row: bool, whole_array: bool) -> Planned {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::shared_formula_index;
    let resolved = cell_address::resolve_xlsx_cell_address(snapshot, address)?;
    if !whole_array && array_group_for_cell(snapshot, address)?.is_some_and(|group| !group.is_single()) { return Err("a multi-cell array formula must be edited as a whole range".into()); }
    let scope = cell_address::addressed_cell_scope(snapshot, address)?;
    let namespace = address.namespace_uri.as_str();
    let old_value = cell_value_of(snapshot, &address.part_path, resolved.node, &scope, namespace, Some(&address.node_path))?;
    let (&cell_index, row_path) = address.node_path.split_last().ok_or_else(|| "cannot remove worksheet root".to_string())?;
    let (&row_index, sheet_data_path) = row_path.split_last().ok_or_else(|| "cell has no row".to_string())?;
    let root = part_root(snapshot, &address.part_path)?;
    let (sheet_data, sheet_data_scope) = cell_address::scoped_node_at_path(root, sheet_data_path)?;
    let XmlNode::Element { name: sheet_data_name, children: rows, .. } = sheet_data else { return Err("cell has no sheet data parent".into()) };
    if !element_matches(sheet_data, &sheet_data_scope, &[namespace], "sheetData")? {
        return Err("cell has no SpreadsheetML sheet data parent".into());
    }
    let mut rows = positioned_worksheet_children(rows, &sheet_data_scope, namespace, WorksheetAxis::Rows);
    let row = worksheet_child_at(&mut rows, row_index)?;
    let row_number = row.position;
    let next_row = rows.next().transpose()?;
    let XmlNode::Element { name: row_name, attrs: row_attrs, children: row_children } = row.node else { unreachable!() };
    let axis = WorksheetAxis::Columns(row_number);
    let mut cells = positioned_worksheet_children(row_children, &row.scope, namespace, axis);
    let cell = worksheet_child_at(&mut cells, cell_index)?;
    let column = cell.position;
    let next_cell = cells.next().transpose()?;
    let reference = format!("{}{row_number}", column_letter(column));
    let drops_row = !keep_row && row_children.len() == 1
        && *row_name == qualified_like(sheet_data_name, "row")
        && row_attrs.as_slice() == [XmlAttr { name: "r".into(), value: row_number.to_string() }]
        && next_row.is_none_or(|next| next.explicit);
    let XmlNode::Element { children: old_children, .. } = resolved.node else { unreachable!() };
    let dependents = match shared_formula_index(old_children, &scope, namespace)? {
        Some(index) if old_children_spell_master(old_children, &scope, namespace)? => materialized_dependents(snapshot, &address.part_path, &index, &address.node_path)?,
        _ => Vec::new(),
    };
    let mut edits: Vec<_> = dependents.iter().map(|(path, _, node, _)| (path.as_slice(), XmlNodeDiff::Replace { node: Some(node.clone()) })).collect();
    let successor = next_cell.filter(|next| !next.explicit);
    let unanchor_next = successor.is_some();
    let mut successor_path = Vec::new();
    if let Some(next) = successor {
        successor_path.extend_from_slice(row_path);
        successor_path.push(next.index);
        let path = successor_path.as_slice();
        let anchor = format!("{}{row_number}", column_letter(next.position));
        if let Some((_, XmlNodeDiff::Replace { node: Some(XmlNode::Element { attrs, .. }) })) = edits.iter_mut().find(|(existing, _)| *existing == path) {
            set_attr(attrs, "r", Some(anchor));
        } else {
            let XmlNode::Element { attrs, .. } = next.node else { unreachable!() };
            edits.push((path, cell_anchor_diff(attrs, Some(anchor))));
        }
    }
    let (parent, index) = if drops_row { (sheet_data_path, row_index) } else { (row_path, cell_index) };
    let mut removed = parent.to_vec();
    removed.push(index);
    let patch = removal_with_modifications_leaf(&removed, edits);
    let view = XmlPatchView::new(root, &patch).map_err(|error| error.to_string())?;
    let worksheet = cell_address::worksheet_address_in_view(snapshot, &address.part_path, &view, sheet_data_path.to_vec())?;
    let exact = (new_cell(qualified_like(row_name, "c"), &scope, namespace, &reference, &old_value)? != *resolved.node).then(|| resolved.node.clone());
    let vacancy = cell_address::XlsxCellVacancyAddress { worksheet, row: row_number, column, placement: Some(cell_address::XlsxCellPlacement { index, unanchor_next }) };
    let anchor = insert_cell::InsertCell { address: vacancy, value: old_value, node: exact };
    if dependents.is_empty() {
        return Ok(XlsxPlan { diff: part_diff(&address.part_path, &[], patch), inverse: vec![XlsxMutation::InsertCell(anchor)] });
    }
    let before_refs = semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::worksheet_cell_refs(root)?;
    let mut followers = Vec::new();
    let mut members = Vec::new();
    for (mut path, original, _, value) in dependents {
        let before = before_refs.iter().find(|cell| cell.path == path).ok_or("missing shared follower")?;
        members.push(restore_shared_formula::SharedFormulaMember { row: before.row, column: before.col });
        if path.starts_with(parent) && path.get(parent.len()).is_some_and(|child| *child > index) {
            path[parent.len()] -= 1;
        }
        let dependent = cell_address::cell_address_in_view(snapshot, &address.part_path, &view, path)?;
        followers.push(set_cell::SetCell { address: dependent, value, node: Some(original) });
    }
    members.sort_by_key(|member| (member.row, member.column));
    let inverse = XlsxMutation::RestoreSharedFormula(restore_shared_formula::RestoreSharedFormula { set_anchor: None, insert_anchor: Some(anchor), followers, members });
    Ok(XlsxPlan { diff: part_diff(&address.part_path, &[], patch), inverse: vec![inverse] })
}

/// 🧭️ Resolves the logical coordinates of a cell inserted at an exact worksheet row child.
pub(super) fn inserted_cell_coordinates(
    root: &XmlNode, worksheet: &cell_address::XlsxWorksheetAddress, row_index: usize, index: usize, cell: &XmlNode,
) -> Result<(u32, u32), String> {
    let (sheet_data, scope) = cell_address::scoped_node_at_path(root, &worksheet.node_path)?;
    let namespace = worksheet.namespace_uri.as_str();
    let XmlNode::Element { children, .. } = sheet_data else { unreachable!() };
    let row = worksheet_child_at(&mut positioned_worksheet_children(children, &scope, namespace, WorksheetAxis::Rows), row_index)?;
    let XmlNode::Element { children, .. } = row.node else { unreachable!() };
    let axis = WorksheetAxis::Columns(row.position);
    let preceding_children = children.get(..index).ok_or_else(|| "XLSX cell insertion index is outside its row".to_string())?;
    let mut previous = None;
    for preceding in positioned_worksheet_children(preceding_children, &row.scope, namespace, axis) {
        previous = Some(preceding?.position);
    }
    let column = axis.coordinate(cell_reference(cell, &row.scope, namespace)?, previous)?;
    worksheet_insertion(children, &row.scope, namespace, axis, column, Some(index))?;
    Ok((row.position, column))
}

/// 📍️ Advances a worksheet axis to the given physical child and leaves the successor available.
fn worksheet_child_at<'a>(
    children: &mut impl Iterator<Item = Result<PositionedWorksheetChild<'a>, String>>,
    index: usize,
) -> Result<PositionedWorksheetChild<'a>, String> {
    for child in children {
        let child = child?;
        if child.index == index {
            return Ok(child);
        }
        if child.index > index {
            break;
        }
    }
    Err("XLSX cell address does not name a worksheet coordinate".into())
}
//#endregion 🔖️CellPlans

//#region 🔖️SharedStringPlans
/// 🔀️ The per-worksheet diffs that renumber every shared-string reference through `shift`.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn reference_shifts(snapshot: &XlsxSnapshot, shift: &dyn Fn(usize) -> usize) -> Result<Vec<(String, XmlDiff)>, String> {
    let mut edits = Vec::new();
    for part in &snapshot.xml_parts {
        let Some(root) = part.document.root.as_ref() else { continue };
        let XmlNode::Element { name, .. } = root else { continue };
        let (namespace, local) = expanded_element_name(name, &namespace_scope(&[], root))?;
        if local == "worksheet" && SPREADSHEETML_NAMESPACES.contains(&namespace.as_str()) {
            if let Some(leaf) = shift_shared_string_references(root, &[], &namespace, shift)? {
                edits.push((part.path.clone(), diff_at_path(&[], leaf)));
            }
        }
    }
    Ok(edits)
}

/// ✍️ Replaces the shared string at `index` (by `node` verbatim, or its text replaced in place); the inverse restores the entry, carrying it verbatim when
/// rebuilding it from its text would lose something (rich-text runs, properties).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn set_shared_string_plan(snapshot: &XlsxSnapshot, index: usize, value: &str, node: Option<&XmlNode>) -> Planned {
    let table = shared_strings(snapshot)?;
    let physical = *table.positions.get(index).ok_or_else(|| format!("shared string index {index} is outside the table"))?;
    let current = &table.children[physical];
    let scope = namespace_scope(&table.scope, current);
    let old_text = rich_string_text(current, &table.scope, &table.namespace)?;
    if node.is_none() && value == old_text { return Ok(XlsxPlan { diff: XlsxDiff::default(), inverse: Vec::new() }); }
    let next = match node {
        Some(node) => {
            if !element_matches(node, &namespace_scope(&table.scope, node), &[table.namespace.as_str()], "si")? {
                return Err("a verbatim shared string must be an si element".into());
            }
            node.clone()
        }
        None => {
            let mut next = current.clone();
            replace_text_contributions(&mut next, &scope, &table.namespace, value)?;
            next
        }
    };
    if next == *current {
        return Ok(XlsxPlan { diff: XlsxDiff::default(), inverse: Vec::new() });
    }
    let mut back = next.clone();
    replace_text_contributions(&mut back, &namespace_scope(&table.scope, &next), &table.namespace, &old_text)?;
    let exact = (node.is_some() || back != *current).then(|| current.clone());
    Ok(XlsxPlan { diff: part_diff(&table.path, &[physical], XmlNodeDiff::Replace { node: Some(next) }), inverse: vec![XlsxMutation::SetSharedString(set_shared_string::SetSharedString { index, value: old_text, node: exact })] })
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn replace_text_contributions(node: &mut XmlNode, scope: &[(String, String)], namespace: &str, value: &str) -> Result<(), String> {
    fn replace(node: &mut XmlNode, value: &str, replaced: &mut bool) {
        let XmlNode::Element { children, .. } = node else { return };
        let mut has_text = false;
        for child in children.iter_mut() {
            if let XmlNode::Text { text } | XmlNode::CData { text } = child {
                has_text = true;
                text.clear();
                if !*replaced {
                    text.push_str(value);
                    if matches!(child, XmlNode::CData { .. }) && value.contains("]]>") {
                        *child = XmlNode::Text { text: value.into() };
                    }
                    *replaced = true;
                }
            }
        }
        if !has_text && !*replaced {
            children.push(XmlNode::Text { text: value.into() });
            *replaced = true;
        }
    }
    let value = encode_cell_text(value);
    let mut replaced = false;
    if let XmlNode::Element { children, .. } = node {
        let mut index = 0;
        while index < children.len() {
            let child_scope = namespace_scope(scope, &children[index]);
            if element_matches(&children[index], &child_scope, &[namespace], "rPh")? || element_matches(&children[index], &child_scope, &[namespace], "phoneticPr")? { children.remove(index); continue; }
            if element_matches(&children[index], &child_scope, &[namespace], "t")? { replace(&mut children[index], &value, &mut replaced); }
            else if element_matches(&children[index], &child_scope, &[namespace], "r")? {
                if let XmlNode::Element { children: run, .. } = &mut children[index] {
                    for text in run {
                        if element_matches(text, &namespace_scope(&child_scope, text), &[namespace], "t")? { replace(text, &value, &mut replaced); }
                    }
                }
            }
            index += 1;
        }
    }
    if !replaced {
        if let XmlNode::Element { name, children, .. } = node {
            let mut index = children.len();
            for (position, child) in children.iter().enumerate() {
                if element_matches(child, &namespace_scope(scope, child), &[namespace], "r")? { index = position; break; }
            }
            children.insert(index, text_element(qualified_like(name, "t"), value.into_owned()));
        }
    }
    Ok(())
}

/// 🧩️ The `si` element a fresh shared string holding `value` is, named like the table's own entries.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn new_shared_string(table: &SharedStrings<'_>, value: &str) -> XmlNode {
    let name = table.scope.iter().find(|(_, uri)| *uri == table.namespace).map_or_else(|| "si".into(), |(prefix, _)| if prefix.is_empty() { "si".into() } else { format!("{prefix}:si") });
    XmlNode::Element {
        name: name.clone(),
        attrs: Vec::new(),
        children: vec![text_element(qualified_like(&name, "t"), encode_cell_text(value).into_owned())],
    }
}

/// ➕️ Inserts a shared string (`node` verbatim, or `value` built fresh) at `index` (appended when `None`), renumbering the references behind it; the inverse removes it again.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn insert_shared_string_plan(snapshot: &XlsxSnapshot, value: &str, index: Option<usize>, node: Option<&XmlNode>) -> Planned {
    let table = shared_strings(snapshot)?;
    let count = table.positions.len();
    let at = index.unwrap_or(count);
    if at > count {
        return Err(format!("shared string index {at} is outside the table"));
    }
    let physical = table.positions.get(at).copied().unwrap_or(table.children.len());
    let entry = match node {
        Some(node) => {
            if !element_matches(node, &namespace_scope(&table.scope, node), &[table.namespace.as_str()], "si")? {
                return Err("a verbatim shared string must be an si element".into());
            }
            node.clone()
        }
        None => new_shared_string(&table, value),
    };
    let root = children_leaf(Vec::new(), Vec::new(), vec![XmlChildAdded { index: physical, item: entry }]);
    let mut edits = vec![(table.path.clone(), diff_at_path(&[], root))];
    if at < count {
        edits.extend(reference_shifts(snapshot, &|reference| if reference >= at { reference + 1 } else { reference })?);
    }
    Ok(XlsxPlan { diff: modified_parts(edits), inverse: vec![XlsxMutation::RemoveSharedString(remove_shared_string::RemoveSharedString { index: at })] })
}

/// ➖️ Removes the unreferenced shared string at `index`, renumbering the references behind it; the inverse inserts its text back at `index`.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn remove_shared_string_plan(snapshot: &XlsxSnapshot, index: usize) -> Planned {
    let table = shared_strings(snapshot)?;
    let physical = *table.positions.get(index).ok_or_else(|| format!("shared string index {index} is outside the table"))?;
    let mut references = Vec::new();
    for part in &snapshot.xml_parts {
        let Some(root) = part.document.root.as_ref() else { continue };
        let XmlNode::Element { name, .. } = root else { continue };
        let (namespace, local) = expanded_element_name(name, &namespace_scope(&[], root))?;
        if local == "worksheet" && SPREADSHEETML_NAMESPACES.contains(&namespace.as_str()) {
            collect_references(root, &[], &namespace, &mut references)?;
        }
    }
    if references.contains(&index) {
        return Err(format!("shared string index {index} is still referenced"));
    }
    let old_text = rich_string_text(&table.children[physical], &table.scope, &table.namespace)?;
    let root = children_leaf(vec![physical], Vec::new(), Vec::new());
    let mut edits = vec![(table.path.clone(), diff_at_path(&[], root))];
    edits.extend(reference_shifts(snapshot, &|reference| if reference > index { reference - 1 } else { reference })?);
    let exact = (new_shared_string(&table, &old_text) != table.children[physical]).then(|| table.children[physical].clone());
    Ok(XlsxPlan { diff: modified_parts(edits), inverse: vec![XlsxMutation::InsertSharedString(insert_shared_string::InsertSharedString { value: old_text, index: Some(index), node: exact })] })
}
//#endregion 🔖️SharedStringPlans

//#region 🔖️SheetPlans
/// 🏷️ Renames the sheet `name` to `new_name`; the inverse renames it back.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn rename_sheet_plan(snapshot: &XlsxSnapshot, name: &str, new_name: &str) -> Planned {
    let sheets = workbook_sheets(snapshot)?;
    if sheets.entries.iter().any(|entry| entry.name == new_name) {
        return Err(format!("worksheet {new_name:?} already exists"));
    }
    let entry = sheets.entries.iter().find(|entry| entry.name == name).ok_or_else(|| format!("missing worksheet {name:?}"))?;
    let XmlNode::Element { attrs, .. } = &sheets.children[entry.physical] else { unreachable!() };
    Ok(XlsxPlan {
        diff: part_diff(&sheets.workbook_path, &[sheets.sheets_index, entry.physical], attribute_leaf(attrs, "name", new_name)),
        inverse: vec![XlsxMutation::RenameSheet(rename_sheet::RenameSheet { name: new_name.into(), new_name: name.into() })],
    })
}

/// 🧮️ The attribute diff that sets each `(name, value)` of `changes` on an element holding `attrs`.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn attributes_leaf(attrs: &[XmlAttr], changes: Vec<(&str, String)>) -> XmlNodeDiff {
    XmlNodeDiff::Element(XmlElementDiff {
        name: None,
        attributes: Some(XmlAttributesDiff { order: attrs.iter().map(|attr| attr.name.clone()).collect(), modified: changes.into_iter().map(|(name, value)| XmlAttrModified { name: name.into(), value }).collect(), ..Default::default() }),
        children: None,
    })
}

/// 🧭️ The diff of the positional sheet references below workbook child `child` (`definedNames`, `bookViews`) after the sheets moved: each `localSheetId` and `activeTab` follows its sheet to `new_of_old`; `firstSheet` is a scroll position of the tab bar, not a sheet, and stays.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn positional_references_leaf(child: &XmlNode, scope: &[(String, String)], namespace: &str, new_of_old: &[usize]) -> Result<Option<XmlNodeDiff>, String> {
    let XmlNode::Element { children, .. } = child else { return Ok(None) };
    let (item, attributes): (&str, &[&str]) = if element_matches(child, scope, &[namespace], "definedNames")? {
        ("definedName", &["localSheetId"])
    } else if element_matches(child, scope, &[namespace], "bookViews")? {
        ("workbookView", &["activeTab"])
    } else {
        return Ok(None);
    };
    let mut modified = Vec::new();
    for (index, node) in children.iter().enumerate() {
        let XmlNode::Element { attrs, .. } = node else { continue };
        let node_scope = namespace_scope(scope, node);
        if !element_matches(node, &node_scope, &[namespace], item)? {
            continue;
        }
        let changes: Vec<(&str, String)> = attributes
            .iter()
            .filter_map(|name| {
                let current = attrs.iter().find(|attr| attr.name == *name)?;
                let moved = *new_of_old.get(current.value.parse::<usize>().ok()?)?;
                (moved.to_string() != current.value).then(|| (*name, moved.to_string()))
            })
            .collect();
        if !changes.is_empty() {
            modified.push(XmlChildModified { index, diff: attributes_leaf(attrs, changes) });
        }
    }
    Ok((!modified.is_empty()).then(|| children_leaf(Vec::new(), modified, Vec::new())))
}

/// ↕️ Moves the sheet `name` to the zero-based position `index` among the sheets: the `sheet` entries swap places inside the `sheets` element, and every positional reference to a sheet (`definedName@localSheetId`,
/// `workbookView@activeTab`) follows its sheet. Relationships, parts and content types are keyed by id, not position, so they stay as they are. The inverse moves the sheet back.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn move_sheet_plan(snapshot: &XlsxSnapshot, name: &str, index: usize) -> Planned {
    let sheets = workbook_sheets(snapshot)?;
    let from = sheets.entries.iter().position(|entry| entry.name == name).ok_or_else(|| format!("missing worksheet {name:?}"))?;
    if index >= sheets.entries.len() {
        return Err(format!("sheet index {index} is outside the {} sheets of the workbook", sheets.entries.len()));
    }
    let inverse = vec![XlsxMutation::MoveSheet(move_sheet::MoveSheet { name: name.into(), index: from })];
    if from == index {
        return Ok(XlsxPlan { diff: XlsxDiff::default(), inverse });
    }
    let mut order: Vec<usize> = (0..sheets.entries.len()).collect();
    let moved = order.remove(from);
    order.insert(index, moved);
    let mut new_of_old = vec![0; order.len()];
    for (new, old) in order.iter().enumerate() {
        new_of_old[*old] = new;
    }
    let replaced = order
        .iter()
        .enumerate()
        .filter(|(new, old)| new != *old)
        .map(|(new, old)| XmlChildModified { index: sheets.entries[new].physical, diff: XmlNodeDiff::Replace { node: Some(sheets.children[sheets.entries[*old].physical].clone()) } })
        .collect::<Vec<_>>();
    let workbook = part_root(snapshot, &sheets.workbook_path)?;
    let XmlNode::Element { children: workbook_children, .. } = workbook else { return Err("workbook root is not an element".into()) };
    let root_scope = namespace_scope(&[], workbook);
    let mut changes = Vec::new();
    for (position, child) in workbook_children.iter().enumerate() {
        if position == sheets.sheets_index {
            changes.push(XmlChildModified { index: position, diff: children_leaf(Vec::new(), replaced.clone(), Vec::new()) });
            continue;
        }
        let scope = namespace_scope(&root_scope, child);
        if let Some(diff) = positional_references_leaf(child, &scope, &sheets.namespace, &new_of_old)? {
            changes.push(XmlChildModified { index: position, diff });
        }
    }
    Ok(XlsxPlan { diff: part_diff(&sheets.workbook_path, &[], children_leaf(Vec::new(), changes, Vec::new())), inverse })
}

/// 🪪️ Mints the slot a typed sheet needs when it is inserted: its `sheet` entry (name, the next free `sheetId`, the relationship id), the next free worksheet part path, its
/// relationship and content type, and the part document built from the typed cells. The GESTURE that inserts a sheet calls this once and carries the result in the
/// payload; the insert itself only writes what the payload names.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(crate) fn mint_sheet_slot(snapshot: &XlsxSnapshot, sheet: &XlsxSheet) -> Result<insert_sheet::XlsxSheetSlot, String> {
    let sheets = workbook_sheets(snapshot)?;
    let workbook_path = sheets.workbook_path.clone();
    let workbook_relationships = snapshot.opc.relationships_for(&workbook_path);
    let relationship_namespace = workbook_relationships
        .iter()
        .find(|relationship| relationship.rel_type.ends_with("/worksheet"))
        .map(|relationship| if relationship.rel_type.starts_with(R_NS_STRICT) { R_NS_STRICT } else { R_NS })
        .unwrap_or(if sheets.namespace == SML_NS_STRICT { R_NS_STRICT } else { R_NS });
    let relationship_prefix = sheets
        .scope
        .iter()
        .find(|(prefix, uri)| !prefix.is_empty() && uri == relationship_namespace)
        .map(|(prefix, _)| prefix.clone())
        .ok_or_else(|| "workbook has no namespace prefix for worksheet relationship attributes".to_string())?;
    let sheet_id = (1u64..).find(|candidate| sheets.entries.iter().all(|entry| entry.sheet_id != Some(*candidate))).expect("an unbounded range always yields a free sheet id");
    let directory = workbook_path.rsplit_once('/').map_or("", |(directory, _)| directory);
    let part_path = (1usize..)
        .map(|ordinal| if directory.is_empty() { format!("worksheets/sheet{ordinal}.xml") } else { format!("{directory}/worksheets/sheet{ordinal}.xml") })
        .find(|candidate| snapshot.xml_part(candidate).is_none() && snapshot.opc.part(candidate).is_none())
        .expect("an unbounded range always yields a free part path");
    let target = part_path.strip_prefix(&format!("{directory}/")).unwrap_or(&part_path).to_string();
    let mut taken: Vec<String> = workbook_relationships.iter().map(|relationship| relationship.id.clone()).collect();
    let relationship_id = fresh_relationship_id(&mut taken);
    let relationship_type = if relationship_namespace == R_NS_STRICT { format!("{R_NS_STRICT}/worksheet") } else { REL_TYPE_WORKSHEET.into() };
    let relationship = OpcRelationship { id: relationship_id.clone(), rel_type: relationship_type, target, target_mode: OpcTargetMode::Internal };
    let attrs = vec![XmlAttr { name: "name".into(), value: sheet.name.clone() }, XmlAttr { name: "sheetId".into(), value: sheet_id.to_string() }, XmlAttr { name: format!("{relationship_prefix}:id"), value: relationship_id }];
    Ok(insert_sheet::XlsxSheetSlot { attrs, relationship, part_path, content_type: WORKSHEET_CONTENT_TYPE.to_string(), document: worksheet_to_xml_with_namespace(sheet, &sheets.namespace), part_relationships: Vec::new(), workbook_metadata: Vec::new(), placement: None })
}

/// ➕️ Inserts a sheet at `index` (appended when `None`), written verbatim from the `slot` its gesture minted; the part, relationship and content-type entry follow
/// the position of the sheet it lands before. The inverse removes it.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn insert_sheet_plan(snapshot: &XlsxSnapshot, sheet: &XlsxSheet, index: Option<usize>, slot: Option<&insert_sheet::XlsxSheetSlot>) -> Planned {
    let slot = slot.ok_or_else(|| "insert-sheet carries the slot its gesture minted (see InsertSheet::minted)".to_string())?;
    let sheets = workbook_sheets(snapshot)?;
    if sheets.entries.iter().any(|entry| entry.name == sheet.name) {
        return Err(format!("worksheet {:?} already exists", sheet.name));
    }
    if sheet.name.is_empty() || sheet.name.chars().count() > 31 || sheet.name.chars().any(|character| matches!(character, ':' | '\\' | '/' | '?' | '*' | '[' | ']')) {
        return Err("worksheet name is invalid".into());
    }
    let position = index.unwrap_or(sheets.entries.len());
    if position > sheets.entries.len() {
        return Err(format!("sheet index {position} is outside the workbook"));
    }
    let workbook_path = sheets.workbook_path.clone();
    let workbook_relationships = snapshot.opc.relationships_for(&workbook_path);
    if slot.attrs.iter().find(|attr| attr.name == "name").map(|attr| attr.value.as_str()) != Some(sheet.name.as_str()) {
        return Err("the sheet entry must carry the sheet's own name".into());
    }
    if workbook_relationships.iter().any(|existing| existing.id == slot.relationship.id) || snapshot.xml_part(&slot.part_path).is_some() || snapshot.opc.part(&slot.part_path).is_some() {
        return Err("the sheet's relationship id or part path is already taken".into());
    }
    let worksheet_path = slot.part_path.clone();
    let relationship = slot.relationship.clone();
    let entry = XmlNode::Element { name: sheets.sheets_name.clone(), attrs: slot.attrs.clone(), children: Vec::new() };
    let before = sheets.entries.get(position);
    let neighbour = before.or_else(|| sheets.entries.last());
    let place = |found: Option<usize>| found.map(|index| if before.is_some() { index } else { index + 1 });
    let default_physical = before.map_or(sheets.children.len(), |entry| entry.physical);
    let physical = slot.placement.as_ref().map_or(default_physical, |placement| placement.sheet_child_index);
    let previous = position.checked_sub(1).map_or(0, |index| sheets.entries[index].physical + 1);
    if physical < previous || physical > default_physical { return Err("restored sheet position is stale".into()); }
    let workbook = part_root(snapshot, &workbook_path)?;
    let XmlNode::Element { children: workbook_children, .. } = workbook else { return Err("workbook root is not an element".into()) };
    let workbook_scope = namespace_scope(&[], workbook);
    let mut metadata_edits = Vec::new();
    if slot.placement.is_none() {
        if !slot.workbook_metadata.is_empty() { return Err("new sheet cannot carry removal metadata".into()); }
        for (index, node) in workbook_children.iter().enumerate() {
            if let Some(after) = insertion_metadata(node, &workbook_scope, &sheets.namespace, position, sheets.entries.len())? {
                metadata_edits.push(XmlChildModified { index, diff: XmlNodeDiff::Replace { node: Some(after) } });
            }
        }
    }
    for item in &slot.workbook_metadata {
        if metadata_edits.iter().any(|edit: &XmlChildModified| edit.index == item.index) || workbook_children.get(item.index) != Some(&item.after) || removal_metadata(&item.before, &workbook_scope, &sheets.namespace, position, sheets.entries.len() + 1)?.as_ref() != Some(&item.after) {
            return Err("restored sheet metadata is stale or invalid".into());
        }
        metadata_edits.push(XmlChildModified { index: item.index, diff: XmlNodeDiff::Replace { node: Some(item.before.clone()) } });
    }
    if slot.placement.is_some() {
        for (index, node) in workbook_children.iter().enumerate() {
            if metadata_edits.iter().any(|edit| edit.index == index) { continue }
            if let Some(after) = insertion_metadata(node, &workbook_scope, &sheets.namespace, position, sheets.entries.len())? {
                metadata_edits.push(XmlChildModified { index, diff: XmlNodeDiff::Replace { node: Some(after) } });
            }
        }
    }
    let neighbour_relationship = neighbour.and_then(|entry| entry.relationship_id.as_deref()).and_then(|id| workbook_relationships.iter().find(|relationship| relationship.id == id));
    let neighbour_path = neighbour_relationship.map(|relationship| resolve_relationship_target(&workbook_path, &relationship.target));
    let override_name = format!("/{worksheet_path}");
    let neighbour_override = neighbour_path.as_ref().map(|path| format!("/{path}"));
    let relationship_index = slot.placement.as_ref().map_or_else(|| insertion_index(workbook_relationships.len(), place(neighbour_relationship.and_then(|neighbour| workbook_relationships.iter().position(|relationship| relationship.id == neighbour.id)))), |placement| placement.relationship_index);
    let default_override_index = insertion_index(snapshot.opc.content_types.overrides.len(), place(neighbour_override.as_ref().and_then(|name| snapshot.opc.content_types.overrides.iter().position(|(existing, _)| existing == name))));
    let part_index = slot.placement.as_ref().map_or_else(|| insertion_index(snapshot.xml_parts.len(), place(neighbour_path.as_ref().and_then(|path| snapshot.xml_parts.iter().position(|part| part.path == *path)))), |placement| placement.part_index);
    let override_entry = match &slot.placement {
        Some(placement) => match (placement.override_index, &placement.override_content_type) {
            (Some(index), Some(content_type)) if index <= snapshot.opc.content_types.overrides.len() => Some((index, content_type.clone())),
            (None, None) => None,
            _ => return Err("restored content-type position is invalid".into()),
        },
        None => Some((default_override_index, slot.content_type.clone())),
    };
    if relationship_index > workbook_relationships.len() || part_index > snapshot.xml_parts.len() { return Err("restored sheet position is outside the workbook".into()); }
    let part = XlsxXmlPart { path: worksheet_path.clone(), content_type: slot.content_type.clone(), document: slot.document.clone() };
    let owner_rank = snapshot.opc.relationships.groups().take_while(|(owner, _)| owner.as_str() < worksheet_path.as_str()).count();
    let owner_index = match &slot.placement {
        Some(placement) if placement.owner_index.is_none() && !slot.part_relationships.is_empty() => return Err("restored sheet relationship owner is missing".into()),
        Some(placement) => placement.owner_index,
        None if slot.part_relationships.is_empty() => None,
        None => Some(owner_rank),
    };
    if owner_index.is_some_and(|index| index > snapshot.opc.relationships.groups().count()) { return Err("restored relationship owner position is invalid".into()); }
    let owners = OpcOwnersDelta {
        inserted: owner_index.map(|index| OpcOwnerInsertion { index, row: OpcOwnerRow { owner: worksheet_path.clone(), relationships: slot.part_relationships.clone() } }).into_iter().collect(),
        modified: vec![OpcOwnerModification { id: workbook_path.clone(), patch: OpcOwnerPatch { relationships: OpcRelationshipsDelta::insertion(relationship_index, relationship) } }],
        ..Default::default()
    };
    let diff = XlsxDiff {
        opc: Some(OpcDiff {
            content_types: override_entry.map(|(index, content_type)| OpcContentTypesDiff { defaults: None, overrides: Some(OpcContentTypeEntriesDelta::insertion(index, OpcContentTypeRow { name: override_name, content_type })) }),
            relationships: Some(owners),
            ..Default::default()
        }),
        xml_parts: Some(XlsxXmlPartsDelta {
            inserted: vec![XlsxXmlPartInsertion { index: part_index, row: part }],
            modified: vec![XlsxXmlPartModification {
                id: workbook_path,
                patch: XlsxXmlPartDiff { content_type: None, document: Some(diff_at_path(&[], children_leaf(Vec::new(), std::iter::once(XmlChildModified { index: sheets.sheets_index, diff: children_leaf(Vec::new(), Vec::new(), vec![XmlChildAdded { index: physical, item: entry }]) }).chain(metadata_edits).collect(), Vec::new()))) },
            }],
            ..Default::default()
        }),
    };
    Ok(XlsxPlan { diff, inverse: vec![XlsxMutation::RemoveSheet(remove_sheet::RemoveSheet { name: sheet.name.clone() })] })
}

/// ➖️ Removes the sheet `name` together with its part, relationships and content-type entry; the inverse inserts it back at the position it held, carrying every
/// piece of the sheet's slot (entry attributes, relationship, part document and its own relationships) so the sheet returns verbatim.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn remove_sheet_plan(snapshot: &XlsxSnapshot, name: &str) -> Planned {
    let sheets = workbook_sheets(snapshot)?;
    if sheets.entries.len() <= 1 {
        return Err("a workbook must retain at least one worksheet".into());
    }
    let logical = sheets.entries.iter().position(|entry| entry.name == name).ok_or_else(|| format!("missing worksheet {name:?}"))?;
    let entry = &sheets.entries[logical];
    let relationship_id = entry.relationship_id.clone().ok_or_else(|| format!("worksheet {name:?} has no relationship id"))?;
    let workbook_relationships = snapshot.opc.relationships_for(&sheets.workbook_path);
    let relationship_at = workbook_relationships.iter().position(|relationship| relationship.id == relationship_id).ok_or_else(|| format!("worksheet {name:?} references an unknown relationship"))?;
    let relationship = &workbook_relationships[relationship_at];
    if relationship.target_mode != OpcTargetMode::Internal {
        return Err("worksheet relationship is external".into());
    }
    let worksheet_path = resolve_relationship_target(&sheets.workbook_path, &relationship.target);
    let part_at = snapshot.xml_parts.iter().position(|part| part.path == worksheet_path).ok_or_else(|| format!("missing worksheet part {worksheet_path}"))?;
    let part = &snapshot.xml_parts[part_at];
    let XmlNode::Element { attrs: entry_attrs, .. } = &sheets.children[entry.physical] else { unreachable!() };
    let workbook = part_root(snapshot, &sheets.workbook_path)?;
    let XmlNode::Element { children: workbook_children, .. } = workbook else { return Err("workbook root is not an element".into()) };
    let workbook_scope = namespace_scope(&[], workbook);
    let mut metadata = Vec::new();
    for (index, node) in workbook_children.iter().enumerate() {
        if let Some(after) = removal_metadata(node, &workbook_scope, &sheets.namespace, logical, sheets.entries.len())? {
            metadata.push(insert_sheet::XlsxSheetMetadata { index, before: node.clone(), after });
        }
    }
    let override_name = format!("/{worksheet_path}");
    let overrides = &snapshot.opc.content_types.overrides;
    let override_index = overrides.iter().position(|(existing, _)| *existing == override_name);
    let owner_at = snapshot.opc.relationships.groups().position(|(owner, _)| *owner == worksheet_path);
    let slot = insert_sheet::XlsxSheetSlot {
        attrs: entry_attrs.clone(),
        relationship: relationship.clone(),
        part_path: worksheet_path.clone(),
        content_type: part.content_type.clone(),
        document: part.document.clone(),
        part_relationships: snapshot.opc.relationships_for(&worksheet_path).to_vec(),
        workbook_metadata: metadata.clone(),
        placement: Some(insert_sheet::XlsxSheetPlacement { sheet_child_index: entry.physical, relationship_index: relationship_at, part_index: part_at, override_index, override_content_type: override_index.map(|index| overrides[index].1.clone()), owner_index: owner_at }),
    };
    let owners = OpcOwnersDelta {
        removed: owner_at.map(|index| OpcOwnerRemoval { id: worksheet_path.clone(), index }).into_iter().collect(),
        modified: vec![OpcOwnerModification { id: sheets.workbook_path.clone(), patch: OpcOwnerPatch { relationships: OpcRelationshipsDelta::removal_by_id(relationship_id.clone(), relationship_at) } }],
        ..Default::default()
    };
    let diff = XlsxDiff {
        opc: Some(OpcDiff {
            content_types: override_index.map(|index| OpcContentTypesDiff { defaults: None, overrides: Some(OpcContentTypeEntriesDelta::removal_by_id(override_name.clone(), index)) }),
            relationships: Some(owners),
            ..Default::default()
        }),
        xml_parts: Some(XlsxXmlPartsDelta {
            removed: vec![XlsxXmlPartRemoval { id: worksheet_path, index: part_at }],
            modified: vec![XlsxXmlPartModification {
                id: sheets.workbook_path.clone(),
                patch: XlsxXmlPartDiff { content_type: None, document: Some(diff_at_path(&[], children_leaf(Vec::new(), std::iter::once(XmlChildModified { index: sheets.sheets_index, diff: children_leaf(vec![entry.physical], Vec::new(), Vec::new()) }).chain(metadata.iter().map(|item| XmlChildModified { index: item.index, diff: XmlNodeDiff::Replace { node: Some(item.after.clone()) } })).collect(), Vec::new()))) },
            }],
            ..Default::default()
        }),
    };
    Ok(XlsxPlan { diff, inverse: vec![XlsxMutation::InsertSheet(insert_sheet::InsertSheet { sheet: XlsxSheet { name: name.to_string(), cells: Vec::new() }, index: Some(logical), slot: Some(slot) })] })
}
//#endregion 🔖️SheetPlans

//#region 🔖️EditResolution
/// 🧭️ What an XML part is to the workbook: the part of one named worksheet, the shared strings, the workbook itself, or none of them.
pub(super) enum PartRole {
    Worksheet(String),
    SharedStrings,
    Workbook,
    Other,
}

/// 🧭️ The role part `part_path` plays, read from the workbook's own relationships.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn part_role(snapshot: &XlsxSnapshot, part_path: &str) -> Result<PartRole, String> {
    let sheets = workbook_sheets(snapshot)?;
    if sheets.workbook_path == part_path {
        return Ok(PartRole::Workbook);
    }
    for entry in &sheets.entries {
        let Some(relationship_id) = entry.relationship_id.as_deref() else { continue };
        let Some(relationship) = snapshot.opc.relationships_for(&sheets.workbook_path).iter().find(|relationship| relationship.id == relationship_id) else { continue };
        if resolve_relationship_target(&sheets.workbook_path, &relationship.target) == part_path {
            return Ok(PartRole::Worksheet(entry.name.clone()));
        }
    }
    Ok(if shared_strings(snapshot).is_ok_and(|table| table.path == part_path) { PartRole::SharedStrings } else { PartRole::Other })
}

/// 🔎️ The typed value the cell element `node` (a child of the element at `parent_path`) of worksheet part `part_path` holds, read through the workbook projection.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn node_cell_value(snapshot: &XlsxSnapshot, part_path: &str, parent_path: &[usize], node: &XmlNode) -> Result<XlsxCellValue, String> {
    let root = part_root(snapshot, part_path)?;
    let mut scope = namespace_scope(&[], root);
    let mut cursor = root;
    for &index in parent_path {
        let XmlNode::Element { children, .. } = cursor else { return Err("node path descends through non-element".into()) };
        cursor = children.get(index).ok_or_else(|| format!("node path child {index} is outside {} children", children.len()))?;
        scope = namespace_scope(&scope, cursor);
    }
    let XmlNode::Element { name, .. } = root else { return Err("worksheet root is not an element".into()) };
    let (namespace, _) = expanded_element_name(name, &namespace_scope(&[], root))?;
    let cell_scope = namespace_scope(&scope, node);
    cell_value_of(snapshot, part_path, node, &cell_scope, &namespace, None)
}

/// 🔤️ The text a shared-string entry `node` spells.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn shared_string_text(snapshot: &XlsxSnapshot, node: &XmlNode) -> Result<String, String> {
    let table = shared_strings(snapshot)?;
    rich_string_text(node, &table.scope, &table.namespace)
}

/// 🔢️ The table position of the shared-string entry that is child `physical` of the table part, or the number of entries before that child when it is none.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn shared_string_position(snapshot: &XlsxSnapshot, physical: usize) -> Result<(usize, bool), String> {
    let table = shared_strings(snapshot)?;
    let before = table.positions.iter().take_while(|position| **position < physical).count();
    Ok((before, table.positions.get(before) == Some(&physical)))
}

/// 📛️ The name a `sheet` element of the workbook carries.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn sheet_element_name(node: &XmlNode) -> Option<&str> {
    let XmlNode::Element { attrs, .. } = node else { return None };
    attrs.iter().find(|attr| attr.name == "name").map(|attr| attr.value.as_str())
}
//#endregion 🔖️EditResolution
