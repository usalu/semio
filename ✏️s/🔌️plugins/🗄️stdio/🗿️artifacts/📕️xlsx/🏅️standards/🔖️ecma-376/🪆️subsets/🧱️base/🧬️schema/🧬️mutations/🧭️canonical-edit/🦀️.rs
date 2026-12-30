//! 🧭️ Declarative SpreadsheetML mutation plans: every plan reads the BASE snapshot and builds the sparse typed diff of its own kind straight from the
//! payload, together with the concrete inverse that restores the exact absolute base
//! value. Revision-bound addresses an inverse must carry are computed against the state the forward leaves behind.

use super::*;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema as xlsx_model;
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences as xlsx_inferences;
use xlsx_inferences::cell_nodes::{text_element, set_attr, cell_value_of, rebuilt_cell, new_cell, cell_reference, materialized_dependents, old_children_spell_master};
use super::cell_address::array_groups::{array_formula_groups, validate_array_creation_bounds, validate_array_vacancy, ArrayCreationVacancyCursor, ArrayGroupStatus, OverlapStorage, OverlapStorageEffect};
use xlsx_model::vocabulary::formula::content::{has_formula_content, FormulaContentCursor};
use xlsx_model::vocabulary::revision::{WorksheetChildRemoval, WorksheetRemovalView};
use xlsx_model::vocabulary::array_anchor_lexemes::ArrayAnchorCoordinates;
use cell_address::XlsxWorksheetAddress;
use std::sync::Arc;
use xlsx_inferences::inventory::{collect_references, is_workbook_structure_locked, part_root, qualified_like, shared_strings, workbook_path, workbook_sheets, PackagePartNames, SharedStrings, Sheets};
use xlsx_inferences::array_edit::{array_group_for_cell, refuse_partial_array};
use xlsx_inferences::xml_edits::{removal_with_modifications_leaf, replacements_leaf};
use xlsx_inferences::cell_placement::{cell_anchor_diff, worksheet_insertion, WorksheetInsertionProbe};
use xlsx_model::diff::{XlsxXmlPartDiff, XlsxXmlPartInsertion, XlsxXmlPartModification, XlsxXmlPartRemoval, XlsxXmlPartsDelta};
use semio_s_artifact_stdio_contract::list_delta::insertion_index;
use xlsx_model::snapshot::XlsxXmlPart;
use xlsx_model::vocabulary::{REL_TYPE_WORKSHEET, REL_TYPE_WORKSHEET_STRICT, R_NS, R_NS_STRICT, SML_NS, SML_NS_STRICT, WORKSHEET_CONTENT_TYPE, WorksheetAxis, attribute_value, authored_worksheet_relationship_attributes, column_letter, element_matches, encode_cell_text, expanded_element_name, namespace_scope, positioned_worksheet_children, rich_string_text, shift_shared_string_references, worksheet_child_at};
use xlsx_model::vocabulary::sheet_id;
use xlsx_model::vocabulary::sheet_metadata::{insertion_metadata_diff, positional_references_leaf, removal_metadata};
use xlsx_model::construction::worksheet_to_xml_with_namespace;
use xlsx_model::inferences::workbook::validate_worksheet_name;
use semio_s_artifact_stdio_xml::schema::diff::{diff_at_path, XmlAttrModified, XmlAttributesDiff, XmlChildAdded, XmlChildModified, XmlChildrenDiff, XmlDiff, XmlElementDiff, XmlNodeDiff, XmlPatchView};
use xlsx_model::vocabulary::{WorksheetRelationshipAllocator, WorksheetRelationshipDialect};
use semio_s_artifact_stdio_zip::opc::{fresh_relationship_id, resolve_relationship_target, OpcRelationship, OpcTargetMode};
use semio_s_artifact_stdio_zip::opc::diff::{OpcContentTypeEntriesDelta, OpcContentTypeRow, OpcContentTypesDiff, OpcDiff, OpcOwnerInsertion, OpcOwnerModification, OpcOwnerPatch, OpcOwnerRemoval, OpcOwnerRow, OpcOwnersDelta, OpcRelationshipsDelta};

const SPREADSHEETML_NAMESPACES: [&str; 2] = [SML_NS, SML_NS_STRICT];

/// 🧩️ The sparse diff one leaf produces, with the concrete mutations that undo it.
pub(crate) struct XlsxPlan {
    pub diff: XlsxDiff,
    pub inverse: Vec<XlsxMutation>,
}

type Planned = Result<XlsxPlan, String>;

#[path = "sheet-slot-identity.rs"]
mod sheet_slot_identity;

#[path = "numeric-batch.rs"]
mod numeric_batch;
#[path = "dynamic-array-metadata.rs"]
pub(super) mod dynamic_array_metadata;
pub(super) use numeric_batch::set_numeric_cells_plan;

mod restore_shared {
    //! 🔁️ Cold staging and validation for shared formula restoration.

    use super::*;
    use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::xml_edits::{worksheet_document_patch, worksheet_round_trip_preserves_source};
    use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::scoped_node_at_path_in;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{shared_formula_index, worksheet_cell_refs};

    pub(crate) fn restore_shared_formula_plan(snapshot: &XlsxSnapshot, operation: &restore_shared_formula::RestoreSharedFormula) -> Planned {
        if operation.followers.is_empty() { return Err("shared formula restoration requires followers".into()); }
        let (part, row, col, anchor_plan) = match (&operation.set_anchor, &operation.insert_anchor) {
            (Some(anchor), None) => {
                if anchor.node.is_none() { return Err("shared formula master must be exact".into()); }
                let refs = worksheet_cell_refs(part_root(snapshot, &anchor.address.part_path)?)?;
                let cell = refs.iter().find(|cell| cell.path == anchor.address.node_path).ok_or("shared formula anchor is missing")?;
                (anchor.address.part_path.clone(), cell.row, cell.col, set_cell_plan(snapshot, &anchor.address, &anchor.value, anchor.node.as_ref())?)
            }
            (None, Some(anchor)) => {
                if anchor.node.is_none() { return Err("shared formula master must be exact".into()); }
                (anchor.address.worksheet.part_path.clone(), anchor.address.row, anchor.address.column, insert_cell_plan(snapshot, &anchor.address, &anchor.value, anchor.node.as_ref())?)
            }
            _ => return Err("shared formula restoration needs exactly one anchor".into()),
        };
        let before_root = part_root(snapshot, &part)?;
        let before = worksheet_cell_refs(before_root)?;
        let arrays = array_formula_groups(before_root)?;
        let mut positions = Vec::new();
        let mut members = std::collections::BTreeSet::new();
        for follower in &operation.followers {
            if follower.address.part_path != part || follower.node.is_none() { return Err("shared formula follower must be exact and on the same worksheet".into()); }
            cell_address::resolve_xlsx_cell_address(snapshot, &follower.address)?;
            let cell = before.iter().find(|cell| cell.path == follower.address.node_path).ok_or("shared formula follower is missing")?;
            let position = (cell.row, cell.col);
            if arrays.iter().find(|group| group.contains(cell.row, cell.col)).is_some_and(|group| !group.is_single()) {
                return Err("a multi-cell array formula must be edited as a whole range".into());
            }
            let XmlNode::Element { children, .. } = cell.node else { return Err("shared formula follower is not a cell".into()) };
            if shared_formula_index(children, &cell.scope, &cell.namespace)?.is_some() && old_children_spell_master(children, &cell.scope, &cell.namespace)? {
                return Err("shared formula follower is another shared master".into());
            }
            if position == (row, col) || !members.insert(position) { return Err("duplicate shared formula follower".into()); }
            positions.push(position);
        }
        if operation.members.len() != members.len() || operation.members.iter().zip(&members).any(|(member, position)| (member.row, member.column) != *position) {
            return Err("shared formula follower witness differs".into());
        }
        let anchor_redo = anchor_plan.inverse.into_iter().next().ok_or("shared formula anchor has no inverse")?;
        let paths = operation.followers.iter().map(|follower| follower_after_anchor(&follower.address.node_path, &anchor_redo)).collect::<Result<Vec<_>, _>>()?;
        let mut combined = anchor_plan.diff;
        let patch = worksheet_document_patch(&combined, &part)?.root.as_ref().ok_or("shared formula anchor has no worksheet patch")?;
        let view = XmlPatchView::new(before_root, patch).map_err(|error| error.to_string())?;
        let mut edits = Vec::new();
        for (follower, path) in operation.followers.iter().zip(&paths) {
            let (_, parent) = path.split_last().ok_or("shared formula follower has no parent")?;
            let (current, scope) = scoped_node_at_path_in(&view, path)?;
            let (_, parent_scope) = scoped_node_at_path_in(&view, parent)?;
            let exact = follower.node.as_ref().ok_or("shared formula follower must be exact")?;
            if cell_reference(exact, &parent_scope, &follower.address.namespace_uri)? != attribute_value(current, &scope, &[""], "r")? {
                return Err("a verbatim cell replacement must preserve its reference".into());
            }
            edits.push((path.as_slice(), exact.clone()));
        }
        drop(view);
        protocol::ColdMutationDiff::absorb(&mut combined, part_diff(&part, &[], replacements_leaf(edits)));
        let restored = protocol::apply_diff_cold(&combined, snapshot).map_err(|error| error.to_string())?;
        let root = part_root(&restored, &part)?;
        let refs = worksheet_cell_refs(root)?;
        let master = refs.iter().find(|cell| cell.row == row && cell.col == col).ok_or("restored master missing")?;
        let XmlNode::Element { children, .. } = master.node else { return Err("restored master is not a cell".into()) };
        let index = shared_formula_index(children, &master.scope, &master.namespace)?.ok_or("restored anchor is not shared")?;
        if !old_children_spell_master(children, &master.scope, &master.namespace)? { return Err("restored anchor is not a shared master".into()); }
        for (follower, &(row, col)) in operation.followers.iter().zip(&positions) {
            let cell = refs.iter().find(|cell| cell.row == row && cell.col == col).ok_or("restored follower missing")?;
            let value = cell_value_of(&restored, &part, cell.node, &cell.scope, &cell.namespace, Some(&cell.path))?;
            if value != follower.value { return Err("shared formula follower value differs from its materialization".into()); }
        }
        let dependents = materialized_dependents(&restored, &part, &index, &master.path)?;
        if dependents.len() != positions.len() { return Err("shared formula follower set is incomplete".into()); }
        for (path, _, _, _) in &dependents {
            let cell = refs.iter().find(|cell| cell.path == *path).ok_or("restored follower missing")?;
            if !members.contains(&(cell.row, cell.col)) { return Err("shared formula follower set differs".into()); }
        }
        let address = cell_address::cell_address_in(&restored, &part, root, master.path.clone())?;
        let redo = match anchor_redo {
            XlsxMutation::SetCell(mut redo) => { redo.address = address; XlsxMutation::SetCell(redo) }
            XlsxMutation::RemoveCell(mut redo) => { redo.address = address; XlsxMutation::RemoveCell(redo) }
            _ => return Err("invalid shared formula anchor inverse".into()),
        };
        let redo_plan = match &redo {
            XlsxMutation::SetCell(redo) => set_cell_plan(&restored, &redo.address, &redo.value, redo.node.as_ref())?,
            XlsxMutation::RemoveCell(redo) => remove_cell_plan(&restored, &redo.address, redo.keep_row)?,
            _ => unreachable!(),
        };
        if !worksheet_round_trip_preserves_source(snapshot, &restored, &part, &combined, &redo_plan.diff)? {
            return Err("shared formula restoration does not reproduce the current revision".into());
        }
        let diff = protocol::ColdDiffAlgebra::inverse(&redo_plan.diff, &restored);
        Ok(XlsxPlan { diff, inverse: vec![redo] })
    }

    /// 📍️ Transports a current follower path past the anchor's physical insertion.
    fn follower_after_anchor(path: &[usize], inverse: &XlsxMutation) -> Result<Vec<usize>, String> {
        let mut path = path.to_vec();
        match inverse {
            XlsxMutation::SetCell(_) => {},
            XlsxMutation::RemoveCell(remove) => {
                let inserted = &remove.address.node_path;
                let depth = inserted.len().checked_sub(if remove.keep_row { 1 } else { 2 }).ok_or("shared formula anchor insertion path is invalid")?;
                if !path.starts_with(&inserted[..depth]) { return Ok(path); }
                if let Some(index) = path.get_mut(depth).filter(|index| **index >= inserted[depth]) {
                    *index = index.checked_add(1).ok_or("shared formula follower path is out of range")?;
                }
            }
            _ => return Err("invalid shared formula anchor inverse".into()),
        }
        Ok(path)
    }
}
pub(super) use restore_shared::restore_shared_formula_plan;

mod outside_array {
    //! 🧮️ Borrowed comparison of worksheet content outside an array rectangle.

    use super::*;
    struct OutsideNode<'a> {
        node: &'a XmlNode,
        reference: Option<String>,
        children: Option<Vec<OutsideNode<'a>>>,
    }

    impl<'a> OutsideNode<'a> {
        fn raw(node: &'a XmlNode) -> Self { Self { node, reference: None, children: None } }

        fn matches(&self, other: &Self) -> bool {
            let (XmlNode::Element { name: left_name, attrs: left_attrs, children: left_children }, XmlNode::Element { name: right_name, attrs: right_attrs, children: right_children }) = (self.node, other.node) else { return self.node == other.node };
            let attrs_match = match (self.reference.as_deref(), other.reference.as_deref()) {
                (None, None) => left_attrs == right_attrs,
                (left, right) => attributes(left_attrs, left).eq(attributes(right_attrs, right)),
            };
            if left_name != right_name || !attrs_match { return false; }
            match (&self.children, &other.children) {
                (None, None) => left_children == right_children,
                (left, right) => {
                    let left_len = left.as_ref().map_or(left_children.len(), Vec::len);
                    let right_len = right.as_ref().map_or(right_children.len(), Vec::len);
                    left_len == right_len && (0..left_len).all(|i| {
                        let raw_left = OutsideNode::raw(&left_children[i]);
                        let raw_right = OutsideNode::raw(&right_children[i]);
                        left.as_ref().map_or(&raw_left, |nodes| &nodes[i]).matches(right.as_ref().map_or(&raw_right, |nodes| &nodes[i]))
                    })
                }
            }
        }
    }

    fn attributes<'a>(attrs: &'a [XmlAttr], reference: Option<&'a str>) -> impl Iterator<Item = (&'a str, &'a str)> {
        let replace = reference.and_then(|_| attrs.iter().position(|attr| attr.name == "r"));
        attrs.iter().enumerate().map(move |(index, attr)| {
            let value = if replace == Some(index) { reference.unwrap() } else { attr.value.as_str() };
            (attr.name.as_str(), value)
        }).chain(reference.filter(|_| replace.is_none()).map(|value| ("r", value)))
    }

    fn outside_array_view<'a>(sheet: &'a XmlNode, scope: &[(String, String)], namespace: &str, bounds: (u32, u32, u32, u32)) -> Result<OutsideNode<'a>, String> {
        let XmlNode::Element { children: rows, .. } = sheet else { return Err("array worksheet is not sheetData".into()) };
        let positions: Vec<_> = positioned_worksheet_children(rows, scope, namespace, WorksheetAxis::Rows).map(|row| row.map(|row| (row.index, row.position, row.scope))).collect::<Result<_, _>>()?;
        let mut result: Vec<_> = rows.iter().map(|node| Some(OutsideNode::raw(node))).collect();
        let (first_row, first_col, last_row, last_col) = bounds;
        for (index, row_number, row_scope) in positions.into_iter().rev() {
            if !(first_row..=last_row).contains(&row_number) { continue; }
            let XmlNode::Element { attrs, children, .. } = &rows[index] else { unreachable!() };
            let cells: Vec<_> = positioned_worksheet_children(children, &row_scope, namespace, WorksheetAxis::Columns(row_number)).map(|cell| cell.map(|cell| (cell.index, cell.position))).collect::<Result<_, _>>()?;
            let mut kept: Vec<_> = children.iter().map(|node| Some(OutsideNode::raw(node))).collect();
            for (cell_index, column) in cells.into_iter().rev() {
                if (first_col..=last_col).contains(&column) { kept[cell_index] = None; }
                else {
                    kept[cell_index].as_mut().expect("positioned cell").reference = Some(format!("{}{row_number}", column_letter(column)));
                }
            }
            let kept: Vec<_> = kept.into_iter().flatten().collect();
            if kept.is_empty() && attrs.len() == 1 && attrs[0].name == "r" && attrs[0].value == row_number.to_string() { result[index] = None; }
            else { result[index].as_mut().expect("positioned row").children = Some(kept); }
        }
        Ok(OutsideNode { node: sheet, reference: None, children: Some(result.into_iter().flatten().collect()) })
    }

    /// 🧮️ Compares the exact outside-array transformations without cloning either worksheet.
    pub(super) fn outside_array_matches(left: &XmlNode, right: &XmlNode, scope: &[(String, String)], namespace: &str, bounds: (u32, u32, u32, u32)) -> Result<bool, String> {
        let left = outside_array_view(left, scope, namespace, bounds)?;
        let right = outside_array_view(right, scope, namespace, bounds)?;
        Ok(left.matches(&right))
    }
}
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

/// 📍 Physical insertion site proved against the preview's original worksheet.
#[non_exhaustive]
pub struct ArrayAnchorPlacement<'a> {
    pub worksheet: &'a cell_address::XlsxWorksheetAddress,
    pub parent_name: &'a str,
    pub row_index: Option<usize>,
    pub child_index: usize,
    pub coordinates: ArrayAnchorCoordinates,
}

/// 🧮️ Retains vacancy validation for one immutable workbook and one array creation payload.
pub struct ArrayCreationPreview {
    snapshot: Arc<XlsxSnapshot>,
    creation: Option<ArrayCreation>,
    part_index: usize,
    vacancy: ArrayCreationVacancyCursor,
    content: Option<FormulaContentCursor>,
    refused: bool,
    anchor_formula: Option<(usize, usize, usize)>,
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
        let creation = ArrayCreation { worksheet, first_row, first_col, last_row, last_col, dynamic: false, formula: formula.take().expect("checked formula") };
        Ok(Self::at_validated_part(Arc::clone(snapshot), creation, part_index, bounds))
    }

    fn at_validated_part(snapshot: Arc<XlsxSnapshot>, creation: ArrayCreation, part_index: usize, bounds: (u32, u32, u32, u32)) -> Self {
        Self { snapshot, creation: Some(creation), part_index, vacancy: ArrayCreationVacancyCursor::new(bounds), content: Some(FormulaContentCursor::default()), refused: false, anchor_formula: None }
    }

    /// 🔐️ Checks the preview against its original immutable workbook allocation.
    pub fn matches_snapshot(&self, snapshot: &Arc<XlsxSnapshot>) -> bool { Arc::ptr_eq(&self.snapshot, snapshot) }

    /// 🧷 Checks the allocation held by the original Store read without cloning it.
    pub fn matches_snapshot_ref(&self, snapshot: &XlsxSnapshot) -> bool { std::ptr::eq(self.snapshot.as_ref(), snapshot) }

    /// 📍 Projects the original worksheet part only for its exact snapshot.
    pub fn worksheet_part(&self, snapshot: &XlsxSnapshot) -> Option<usize> { std::ptr::eq(self.snapshot.as_ref(), snapshot).then_some(self.part_index) }

    /// 🔎️ Borrows the original expression while its creation owner remains resident.
    pub fn formula(&self) -> Option<&str> { if self.anchor_formula.is_some() { None } else { self.creation.as_ref().map(|creation| creation.formula.as_str()) } }

    /// 🧷 Reports whether anchor construction still owns the transferred expression.
    pub fn anchor_formula_transferred(&self) -> bool { self.anchor_formula.is_some() }

    /// ✅ Checks that the original expression can enter anchor construction.
    pub fn anchor_formula_ready(&self) -> bool {
        !self.refused && !self.vacancy.is_retiring() && self.vacancy.is_complete() && self.next_release_bytes() == 0 && self.anchor_formula.is_none()
    }

    /// 📤 Transfers the original expression only after the vacancy proof and scratch retirement.
    pub fn take_anchor_formula(&mut self, output: &mut Option<String>) -> Result<(), &'static str> {
        if !self.anchor_formula_ready() || output.is_some() {
            return Err("array preview formula is not ready for anchor construction");
        }
        let formula = &mut self.creation.as_mut().expect("completed creation payload").formula;
        self.anchor_formula = Some((formula.as_ptr() as usize, formula.len(), formula.capacity()));
        *output = Some(std::mem::take(formula));
        Ok(())
    }

    /// 🪪 Verifies the exact allocation transferred to anchor construction.
    pub fn matches_transferred_anchor_formula(&self, formula: &String) -> bool {
        self.anchor_formula == Some((formula.as_ptr() as usize, formula.len(), formula.capacity()))
    }

    /// 🧷 Checks the resident storage returned after a refused original handback receipt.
    pub fn holds_anchor_formula_storage(&self, storage: (usize,usize,usize)) -> bool {
        self.anchor_formula.is_none() && self.creation.as_ref().is_some_and(|creation| {
            let formula = &creation.formula;
            (formula.as_ptr() as usize, formula.len(), formula.capacity()) == storage
        })
    }

    /// 📥 Restores the exact original expression after cancelled anchor construction.
    pub fn restore_anchor_formula(&mut self, input: &mut Option<String>) -> Result<(), &'static str> {
        let formula = input.as_ref().ok_or("array preview formula return is absent")?;
        if !self.matches_transferred_anchor_formula(formula) { return Err("array preview formula return changed"); }
        self.creation.as_mut().expect("creation payload").formula = input.take().expect("checked formula");
        self.anchor_formula = None;
        Ok(())
    }

    /// ⏭️ Advances formula content and then vacancy validation against the bound workbook.
    pub fn advance(&mut self, grant: usize) -> Result<(usize, ArrayGroupStatus), &'static str> {
        if self.refused || self.vacancy.is_retiring() || self.anchor_formula.is_some() { return Err("array creation preview was refused".into()); }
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

    /// 💾 Drives one replacement action for the bound preview's overlap backing.
    pub fn select_overlap_growth(&self, demand: OverlapStorage) -> Result<xlsx_model::vocabulary::rectangle_overlap::growth::OverlapGrowth, semio_framework_value::ValueError> { self.vacancy.select_growth(demand) }
    pub fn overlap_growth_demand(&self, growth: &xlsx_model::vocabulary::rectangle_overlap::growth::OverlapGrowth) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> { self.vacancy.growth_demand(growth) }
    pub fn advance_overlap_growth(&mut self, growth: &mut xlsx_model::vocabulary::rectangle_overlap::growth::OverlapGrowth, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::RetainedWorkOutcome<semio_framework_value::RetainedCloneStep, semio_framework_value::ValueError> { self.vacancy.advance_growth(growth, effect) }

    /// 📦️ Quotes or admits overlap storage, and retires it separately after scanning.
    pub fn storage_demand(&self, demand: OverlapStorage) -> OverlapStorageEffect { self.vacancy.storage_demand(demand) }
    pub fn reserve(&mut self, demand: OverlapStorage) -> Result<OverlapStorageEffect, &'static str> { self.vacancy.reserve(demand) }
    pub fn next_release_bytes(&self) -> usize { self.vacancy.next_release_bytes() }
    pub fn release_storage(&mut self, granted: usize) -> usize { self.vacancy.release_storage(granted) }

    /// ✅ Reports a completed, unrefused vacancy proof while its storage is resident.
    pub fn vacancy_complete(&self) -> bool { !self.refused && !self.vacancy.is_retiring() && self.vacancy.is_complete() }

    /// 🧷 Borrows the validated original worksheet and bounds without moving its creation payload.
    pub fn inverse_source(&self, snapshot: &XlsxSnapshot) -> Result<(&XlsxWorksheetAddress, (u32, u32, u32, u32)), &'static str> {
        if !self.matches_snapshot_ref(snapshot) || !self.vacancy_complete() { return Err("array inverse requires its completed original preview"); }
        let creation = self.creation.as_ref().ok_or("array creation payload missing")?;
        Ok((&creation.worksheet, array_creation_bounds(creation)))
    }

    /// 📏️ Quotes fixed metadata overwritten by the next scratch release.
    pub fn next_release_copy_bytes(&self) -> usize { self.vacancy.next_release_copy_bytes() }

    /// 🚦️ Reports whether retirement has sealed the vacancy cursor.
    pub fn is_retiring(&self) -> bool { self.vacancy.is_retiring() }

    /// 🛑️ Starts full retirement and forbids further preview or prepared handoff.
    pub fn begin_retirement(&mut self) { self.vacancy.begin_retirement(); }

    /// 📨️ Transfers the held diagnostic for separately admitted framework retirement.
    pub fn take_retirement_diagnostic(&mut self) -> Option<&'static str> { self.vacancy.take_retirement_diagnostic() }

    /// ✅️ Reports when internal vacancy allocations and its diagnostic have been transferred or released.
    pub fn retirement_ready(&self) -> bool { self.vacancy.retirement_ready() }

    /// 📤️ Transfers both remaining owners after the caller admits the fixed-size transfer.
    /// 📤 Releases the validated original creation and workbook alias for publication.
    pub fn into_validated_creation(mut self) -> Result<(Arc<XlsxSnapshot>,ArrayCreation),Self> {
        if self.insertion_site().is_err() || !self.anchor_formula_ready() { return Err(self); }
        let creation=self.creation.take().expect("validated creation payload");
        Ok((self.snapshot,creation))
    }

    /// The caller retires the creation and releases the snapshot alias while the Store read remains alive.
    pub fn into_retirement_parts(self) -> Result<(Arc<XlsxSnapshot>, Option<ArrayCreation>), Self> {
        if !self.retirement_ready() { return Err(self); }
        Ok((self.snapshot, self.creation))
    }

    /// 🪡 Borrows the proved insertion site even while anchor construction owns the formula.
    pub fn anchor_placement(&self) -> Result<ArrayAnchorPlacement<'_>, &'static str> {
        let (sheet_data, (row_index, probe)) = self.insertion_site()?;
        let creation = self.creation.as_ref().expect("completed creation payload");
        let parent = match row_index {
            Some(row_index) => {
                let XmlNode::Element { children, .. } = sheet_data else { return Err("array anchor sheet data is not an element"); };
                children.get(row_index).ok_or("array anchor row changed")?
            }
            None => sheet_data,
        };
        let XmlNode::Element { name, children, .. } = parent else { return Err("array anchor parent is not an element"); };
        let (axis, coordinate) = match row_index {
            Some(_) => (WorksheetAxis::Columns(creation.first_row), creation.first_col),
            None => (WorksheetAxis::Rows, creation.first_row),
        };
        let (child_index, _) = probe.resolve(axis, coordinate)?;
        if child_index > children.len() { return Err("array anchor insertion site changed"); }
        let coordinates = ArrayAnchorCoordinates::new(creation.first_row, creation.first_col, creation.last_row, creation.last_col)?;
        Ok(ArrayAnchorPlacement { worksheet: &creation.worksheet, parent_name: name, row_index, child_index, coordinates })
    }

    /// 🔎 Reselects the immutable lexical parent from a previously verified insertion site.
    pub fn anchor_parent_at(&self, sheet_data: usize, row: Option<usize>) -> Option<&str> {
        let XmlNode::Element { children, .. } = self.snapshot.xml_parts.get(self.part_index)?.document.root.as_ref()? else { return None; };
        let parent = children.get(sheet_data)?;
        let XmlNode::Element { name, children, .. } = parent else { return None; };
        let Some(row) = row else { return Some(name); };
        let XmlNode::Element { name, .. } = children.get(row)? else { return None; };
        Some(name)
    }

    /// 📍 Projects the exact validated original part and insertion position for retained revision work.
    pub fn revision_target(&self, snapshot: &XlsxSnapshot) -> Result<(usize, [usize; 1], xlsx_model::vocabulary::revision::WorksheetChildInsertion), &'static str> {
        use xlsx_model::vocabulary::revision::WorksheetChildInsertion;
        if !std::ptr::eq(self.snapshot.as_ref(), snapshot) { return Err("array preview has a different snapshot"); }
        let (sheet, (row, probe)) = self.insertion_site()?;
        let creation = self.creation.as_ref().ok_or("array creation payload missing")?;
        let [sheet_data] = creation.worksheet.node_path.as_slice() else { return Err("array anchor requires canonical sheet data"); };
        let (parent, axis, coordinate) = match row {
            Some(row) => {
                let XmlNode::Element { children, .. } = sheet else { return Err("array anchor sheet data is not an element"); };
                (children.get(row).ok_or("array anchor row changed")?, WorksheetAxis::Columns(creation.first_row), creation.first_col)
            }
            None => (sheet, WorksheetAxis::Rows, creation.first_row),
        };
        let XmlNode::Element { children, .. } = parent else { return Err("array anchor parent is not an element"); };
        let (index, _) = probe.resolve(axis, coordinate)?;
        if index > children.len() { return Err("array anchor insertion site changed"); }
        let site = match row {
            Some(row) => WorksheetChildInsertion::Cell { sheet_data: *sheet_data, row, cell: index },
            None => WorksheetChildInsertion::Row { sheet_data: *sheet_data, row: index },
        };
        Ok((self.part_index, [*sheet_data], site))
    }

    fn insertion_site(&self) -> Result<(&XmlNode, (Option<usize>, WorksheetInsertionProbe)), &'static str> {
        if self.refused || self.vacancy.is_retiring() || !self.vacancy.is_complete() { return Err("array creation vacancy is incomplete"); }
        if self.next_release_bytes() != 0 { return Err("retire array vacancy storage before applying the preview"); }
        let worksheet = &self.creation.as_ref().expect("completed creation payload").worksheet;
        let root = self.snapshot.xml_parts[self.part_index].document.root.as_ref().expect("verified worksheet root");
        let index = self.vacancy.sheet_data_index(root)?;
        let XmlNode::Element { children, .. } = root else { return Err("worksheet root is not an element"); };
        if worksheet.node_path.as_slice() != [index] { return Err("created array group is invalid"); }
        Ok((children.get(index).ok_or("array anchor sheet data changed")?, self.vacancy.insertion_placement()?))
    }

    /// 📦️ Prepares the forward diff for the bound snapshot after vacancy validation and storage retirement.
    pub fn prepared_diff(&self) -> Result<XlsxDiff, String> {
        if self.anchor_formula.is_some() { return Err("array creation vacancy is incomplete".into()); }
        let (node, placement) = self.insertion_site()?;
        let creation = self.creation.as_ref().expect("completed creation payload");
        finish_array_formula_plan(&self.snapshot, creation, ArrayCreationPlanMode::Forward, cell_address::ResolvedXlsxWorksheetAddress { part_index: self.part_index, node }, Some(placement)).map(|plan| plan.diff)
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

fn prepare_array_insertion(snapshot: &XlsxSnapshot, create: &ArrayCreation, resolved: cell_address::ResolvedXlsxWorksheetAddress<'_>, metadata_cell: Option<usize>, inverse: bool, placement: Option<(Option<usize>, WorksheetInsertionProbe)>) -> Result<CellInsertion, String> {
    let vacancy = cell_address::XlsxCellVacancyAddress { worksheet: create.worksheet.clone(), row: create.first_row, column: create.first_col, placement: None };
    let coordinates = ArrayAnchorCoordinates::new(create.first_row, create.first_col, create.last_row, create.last_col)?;
    let value = XlsxCellValue::Formula { expr: create.formula.clone(), cached: None };
    prepare_cell_insertion(snapshot, &vacancy, &value, None, true, Some((coordinates.range().to_owned(), resolved, metadata_cell, inverse, placement)))
}

fn inverse_array_insertion(create: &ArrayCreation, location: (Option<usize>, usize), worksheet: XlsxWorksheetAddress, metadata_cell: Option<usize>, metadata_edit: Option<dynamic_array_metadata::DynamicMetadataReceipt>) -> XlsxMutation {
    XlsxMutation::SetArrayAnchor(set_array_anchor::SetArrayAnchor { worksheet, first_row: create.first_row, first_col: create.first_col, last_row: create.last_row, last_col: create.last_col, row_index: location.0, child_index: location.1, result_revision: create.worksheet.revision.clone(), formula: None, metadata_cell, metadata_edit })
}

fn array_metadata(snapshot: &XlsxSnapshot, dynamic: bool) -> Result<(Option<usize>, XlsxDiff, Option<dynamic_array_metadata::DynamicMetadataReceipt>), String> {
    if !dynamic { return Ok((None, XlsxDiff::default(), None)); }
    let (index, diff, receipt) = dynamic_array_metadata::plan_dynamic_metadata(snapshot)?;
    Ok((Some(index), diff, receipt))
}

fn finish_array_formula_plan(snapshot: &XlsxSnapshot, create: &ArrayCreation, mode: ArrayCreationPlanMode, resolved: cell_address::ResolvedXlsxWorksheetAddress<'_>, verified_placement: Option<(Option<usize>, WorksheetInsertionProbe)>) -> Planned {
    let include_inverse = matches!(mode, ArrayCreationPlanMode::WithInverse);
    let (metadata_cell, metadata_diff, metadata_edit) = array_metadata(snapshot, create.dynamic)?;
    let CellInsertion { mut diff, post_worksheet, array_location, .. } = prepare_array_insertion(snapshot, create, resolved, metadata_cell, include_inverse, verified_placement)?;
    protocol::ColdMutationDiff::absorb(&mut diff, metadata_diff);
    let mut inverse = post_worksheet.map(|worksheet| inverse_array_insertion(create, array_location.expect("array insertion location"), worksheet, metadata_cell, metadata_edit)).into_iter().collect::<Vec<_>>();
    if let Some(calculation) = super::calculation_properties::plan_full_calculation(snapshot, true)? {
        let calculation = calculation.plan(snapshot, include_inverse).map_err(|_| "array calculation request was refused")?;
        inverse.splice(0..0, calculation.inverse);
        protocol::ColdMutationDiff::absorb(&mut diff, calculation.diff);
    }
    Ok(XlsxPlan { diff, inverse })
}

pub(super) fn set_array_anchor_plan(snapshot: &XlsxSnapshot, edit: &set_array_anchor::SetArrayAnchor, inverse: bool) -> Planned {
    if let Some(formula) = &edit.formula {
        let create = ArrayCreation { worksheet: edit.worksheet.clone(), first_row: edit.first_row, first_col: edit.first_col, last_row: edit.last_row, last_col: edit.last_col, dynamic: edit.metadata_cell.is_some(), formula: formula.clone() };
        let resolved = checked_array_creation(snapshot, &create)?;
        let (metadata_cell, metadata_diff, metadata_edit) = array_metadata(snapshot, create.dynamic)?;
        if metadata_cell != edit.metadata_cell || metadata_edit != edit.metadata_edit { return Err("dynamic array metadata reservation has changed".into()); }
        let CellInsertion { mut diff, post_worksheet, array_location, .. } = prepare_array_insertion(snapshot, &create, resolved, metadata_cell, true, None)?;
        protocol::ColdMutationDiff::absorb(&mut diff, metadata_diff);
        let location = (edit.row_index, edit.child_index);
        if array_location != Some(location) { return Err("array anchor insertion site has changed".into()); }
        let worksheet = post_worksheet.expect("array insertion requested its resulting worksheet");
        if worksheet.revision != edit.result_revision { return Err("array anchor would change its declared result revision".into()); }
        let inverse = if inverse { vec![inverse_array_insertion(&create, location, worksheet, metadata_cell, metadata_edit)] } else { Vec::new() };
        return Ok(XlsxPlan { diff, inverse });
    }
    remove_array_anchor(snapshot, edit, inverse)
}

fn remove_array_anchor(snapshot: &XlsxSnapshot, edit: &set_array_anchor::SetArrayAnchor, inverse: bool) -> Planned {
    let worksheet = cell_address::resolve_xlsx_worksheet_address(snapshot, &edit.worksheet)?;
    let root = part_root(snapshot, &edit.worksheet.part_path)?;
    let [sheet_data] = edit.worksheet.node_path.as_slice() else { return Err("array anchor requires canonical sheet data".into()); };
    cell_address::validate_cell_edit_worksheet_location(root, &[*sheet_data])?;
    let (parent, site, cell_path) = match edit.row_index {
        Some(row) => (vec![*sheet_data, row], WorksheetChildRemoval::Cell { sheet_data: *sheet_data, row, cell: edit.child_index }, [*sheet_data, row, edit.child_index]),
        None => (vec![*sheet_data], WorksheetChildRemoval::Row { sheet_data: *sheet_data, row: edit.child_index }, [*sheet_data, edit.child_index, 0]),
    };
    let view = WorksheetRemovalView::new(root, site)?;
    let bounds = (edit.first_row, edit.first_col, edit.last_row, edit.last_col);
    validate_array_creation_bounds(bounds)?;
    if !array_formula_groups(root)?.iter().any(|group| group.anchor_path == cell_path && (group.first_row, group.first_col, group.last_row, group.last_col) == bounds) {
        return Err("array anchor identity has changed".into());
    }
    let (cell, _) = cell_address::scoped_node_at_path(root, &cell_path)?;
    let (row, scope) = cell_address::scoped_node_at_path(root, &cell_path[..2])?;
    let XmlNode::Element { name: row_name, attrs: row_attrs, children: row_children } = row else { return Err("array anchor row missing".into()); };
    if edit.row_index.is_none() {
        let XmlNode::Element { name: sheet_name, .. } = worksheet.node else { return Err("array anchor sheet data missing".into()); };
        if row_children.len() != 1 || *row_name != qualified_like(sheet_name, "row")
            || row_attrs.as_slice() != [XmlAttr { name: "r".into(), value: edit.first_row.to_string() }]
        {
            return Err("array anchor row has changes beyond the inserted anchor".into());
        }
    }
    let XmlNode::Element { children, .. } = cell else { return Err("array anchor is not a cell".into()); };
    let [XmlNode::Element { children, .. }] = children.as_slice() else { return Err("expected uncached array formula".into()); };
    let [XmlNode::Text { text: formula }] = children.as_slice() else { return Err("expected single array expression".into()); };
    let namespace = edit.worksheet.namespace_uri.as_str();
    let coordinates = ArrayAnchorCoordinates::new(edit.first_row, edit.first_col, edit.last_row, edit.last_col)?;
    let value = XlsxCellValue::Formula { expr: formula.clone(), cached: None };
    let expected = new_cell(qualified_like(row_name, "c"), &scope, namespace, coordinates.reference(), &value)?;
    if *cell != tag_array_cell(expected, &scope, namespace, coordinates.range(), edit.metadata_cell)? { return Err("array anchor XML has changed".into()); }
    if let Some(index) = edit.metadata_cell {
        if !dynamic_array_metadata::dynamic_cell_index(snapshot, index)? { return Err("array anchor metadata has changed".into()); }
    }
    let worksheet = cell_address::worksheet_address_in_view(snapshot, &edit.worksheet.part_path, &view, edit.worksheet.node_path.clone())?;
    if worksheet.revision != edit.result_revision { return Err("array anchor would change its declared result revision".into()); }
    let mut diff = part_diff(&edit.worksheet.part_path, &parent, children_leaf(vec![edit.child_index], Vec::new(), Vec::new()));
    let mut metadata_edit = edit.metadata_edit.clone();
    if let Some(receipt) = &edit.metadata_edit {
        if edit.metadata_cell != Some(receipt.cm_index) { return Err("array anchor metadata receipt does not match".into()); }
        if dynamic_array_metadata::dynamic_metadata_shared(snapshot, receipt.cm_index, &edit.worksheet.part_path, &cell_path)? {
            metadata_edit = None;
        } else {
            protocol::ColdMutationDiff::absorb(&mut diff, dynamic_array_metadata::rollback_dynamic_metadata(snapshot, receipt)?);
        }
    }
    let inverse = if inverse {
        vec![XlsxMutation::SetArrayAnchor(set_array_anchor::SetArrayAnchor {
            worksheet, result_revision: edit.worksheet.revision.clone(), formula: Some(formula.clone()), metadata_edit, ..edit.clone()
        })]
    } else { Vec::new() };
    Ok(XlsxPlan { diff, inverse })
}

/// 🧮️ Rewrites an array anchor and invalidates every existing member cache as one diff.
pub(super) fn update_array_formula_plan(snapshot: &XlsxSnapshot, update: &update_array_formula::UpdateArrayFormula) -> Planned {
    use xlsx_model::inferences::workbook::worksheet_cell_refs;
    let anchor = cell_address::resolve_xlsx_cell_address(snapshot, &update.address)?;
    let root = part_root(snapshot, &update.address.part_path)?;
    let group = array_formula_groups(root)?.into_iter().find(|group| group.anchor_path == update.address.node_path).ok_or_else(|| "array formula anchor required".to_string())?;
    if let Some(cache) = &update.cache {
        if update.formula.is_some() || update.restore.is_some() || cache.len() as u64 != u64::from(group.last_row - group.first_row + 1) * u64::from(group.last_col - group.first_col + 1) || cache.iter().any(|value| !matches!(value, XlsxCellValue::Number(_) | XlsxCellValue::Boolean(_) | XlsxCellValue::InlineString(_) | XlsxCellValue::IsoDate(_) | XlsxCellValue::Error(_))) { return Err("array cache requires one scalar result per member".into()); }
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
    use xlsx_model::inferences::workbook::worksheet_cell_refs;
    let resolved = cell_address::resolve_xlsx_worksheet_address(snapshot, &replace.worksheet)?;
    let root = part_root(snapshot, &replace.worksheet.part_path)?;
    let bounds = |group: &xlsx_model::inferences::array_formula::ArrayFormulaGroup| (group.first_row, group.first_col, group.last_row, group.last_col);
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
    use xlsx_model::inferences::workbook::shared_formula_index;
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
        let refs = xlsx_model::inferences::workbook::worksheet_cell_refs(root)?;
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

struct CellInsertion {
    diff: XlsxDiff,
    created: Option<cell_address::XlsxCellAddress>,
    keep_row: bool,
    array_location: Option<(Option<usize>, usize)>,
    post_worksheet: Option<XlsxWorksheetAddress>,
}

fn tag_array_anchor(mut cell: XmlNode, scope: &[(String, String)], namespace: &str, range: &str) -> Result<XmlNode, String> {
    let cell_scope = namespace_scope(scope, &cell);
    let XmlNode::Element { children, .. } = &mut cell else { return Err("created anchor cell missing".into()); };
    let formula = children.iter_mut().find(|node| element_matches(node, &namespace_scope(&cell_scope, node), &[namespace], "f").unwrap_or(false)).ok_or("created anchor formula missing")?;
    let XmlNode::Element { attrs, .. } = formula else { unreachable!() };
    set_attr(attrs, "t", Some("array".into()));
    set_attr(attrs, "ref", Some(range.into()));
    Ok(cell)
}

fn tag_array_cell(cell: XmlNode, scope: &[(String, String)], namespace: &str, range: &str, metadata_cell: Option<usize>) -> Result<XmlNode, String> {
    let mut cell = tag_array_anchor(cell, scope, namespace, range)?;
    if let Some(index) = metadata_cell {
        let XmlNode::Element { attrs, .. } = &mut cell else { return Err("array anchor is not a cell".into()) };
        set_attr(attrs, "cm", Some(index.to_string()));
    }
    Ok(cell)
}

fn prepare_cell_insertion(snapshot: &XlsxSnapshot, address: &cell_address::XlsxCellVacancyAddress, value: &XlsxCellValue, exact: Option<&XmlNode>, whole_array: bool, array: Option<(String, cell_address::ResolvedXlsxWorksheetAddress<'_>, Option<usize>, bool, Option<(Option<usize>, WorksheetInsertionProbe)>)>) -> Result<CellInsertion, String> {
    let (array_range, resolved, metadata_cell, mint_array_inverse, verified_placement) = match array {
        Some((range, worksheet, metadata_cell, mint_array_inverse, verified)) => (Some(range), worksheet, metadata_cell, mint_array_inverse, verified),
        None => (None, cell_address::resolve_xlsx_cell_vacancy_address(snapshot, address)?, None, false, None),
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
            let cell = new_cell(cell_name, scope, namespace, &reference, value)?;
            match &array_range { Some(range) => tag_array_cell(cell, scope, namespace, range, metadata_cell), None => Ok(cell) }
        }
    };
    let mut matching_row = verified_placement.and_then(|(row, _)| row).map(|index| (index, &rows[index], xlsx_model::vocabulary::namespace_scope_for(&sheet_data_scope, &rows[index])));
    if verified_placement.is_none() {
        for row in positioned_worksheet_children(rows, &sheet_data_scope, namespace, WorksheetAxis::Rows) { let row = row?; if row.position == row_number { matching_row = Some((row.index, row.node, row.scope)); break; } }
    }
    let mut cell_path = worksheet.node_path.clone();
    let keep_row = matching_row.is_some();
    let (parent_depth, leaf) = if let Some((row_index, row, row_scope)) = matching_row {
        let XmlNode::Element { name, children, .. } = row else { unreachable!() };
        let (index, previous, next) = if let Some((_, probe)) = verified_placement { let (index, previous) = probe.resolve(axis, column)?; (index, previous, None) } else { let slot = worksheet_insertion(children, &row_scope, namespace, axis, column, physical)?; (slot.index, slot.previous, slot.next) };
        let cell = make_cell(qualified_like(name, "c"), &row_scope, previous)?;
        cell_path.push(row_index);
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
        let parent_depth = cell_path.len();
        cell_path.extend([index, 0]);
        (parent_depth, children_leaf(Vec::new(), Vec::new(), vec![XmlChildAdded { index, item: row }]))
    };
    let document = diff_at_path(&cell_path[..parent_depth], leaf);
    let array_location = array_range.as_ref().map(|_| {
        if keep_row { (Some(cell_path[parent_depth - 1]), cell_path[parent_depth]) }
        else { (None, cell_path[parent_depth]) }
    });
    let (created, post_worksheet) = if array_range.is_none() || mint_array_inverse {
        let patch = document.root.as_ref().ok_or("insertion worksheet patch missing")?;
        let view = XmlPatchView::new(root, patch).map_err(|error| error.to_string())?;
        if array_range.is_none() {
            (Some(cell_address::cell_address_in_view(snapshot, &worksheet.part_path, &view, cell_path)?), None)
        } else {
            (None, Some(cell_address::worksheet_address_in_view(snapshot, &worksheet.part_path, &view, worksheet.node_path.clone())?))
        }
    } else { (None, None) };
    let diff = modified_parts(vec![(worksheet.part_path.clone(), document)]);
    Ok(CellInsertion { diff, created, keep_row, array_location, post_worksheet })
}

/// ➖️ Removes the addressed cell and materializes a following implicit coordinate when removal would move it.
pub(super) fn remove_cell_plan(snapshot: &XlsxSnapshot, address: &cell_address::XlsxCellAddress, keep_row: bool) -> Planned {
    remove_cell_plan_inner(snapshot, address, keep_row, false)
}

fn remove_cell_plan_inner(snapshot: &XlsxSnapshot, address: &cell_address::XlsxCellAddress, keep_row: bool, whole_array: bool) -> Planned {
    use xlsx_model::inferences::workbook::shared_formula_index;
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
    let before_refs = xlsx_model::inferences::workbook::worksheet_cell_refs(root)?;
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
fn editable_workbook_sheets(snapshot: &XlsxSnapshot) -> Result<Sheets<'_>, String> {
    if is_workbook_structure_locked(snapshot)? { return Err("workbook structure is protected".into()); }
    workbook_sheets(snapshot)
}

/// 🏷️ Renames the sheet `name` to `new_name`; the inverse renames it back.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn rename_sheet_plan(snapshot: &XlsxSnapshot, name: &str, new_name: &str) -> Planned {
    let sheets = editable_workbook_sheets(snapshot)?;
    let entry = sheets.entries.iter().find(|entry| entry.name == name).ok_or_else(|| format!("missing worksheet {name:?}"))?;
    if name == new_name {
        return Ok(XlsxPlan { diff: XlsxDiff::default(), inverse: Vec::new() });
    }
    let peers = || sheets.entries.iter().filter(|other| other.physical != entry.physical).map(|other| other.name.as_str());
    validate_worksheet_name(new_name, peers()).map_err(|error| error.to_string())?;
    validate_worksheet_name(name, peers()).map_err(|error| format!("cannot reversibly rename worksheet {name:?}: {error}"))?;
    let XmlNode::Element { attrs, .. } = &sheets.children[entry.physical] else { unreachable!() };
    Ok(XlsxPlan {
        diff: part_diff(&sheets.workbook_path, &[sheets.sheets_index, entry.physical], attribute_leaf(attrs, "name", new_name)),
        inverse: vec![XlsxMutation::RenameSheet(rename_sheet::RenameSheet { name: new_name.into(), new_name: name.into() })],
    })
}

/// 🧮️ The attribute diff that sets each `(name, value)` of `changes` on an element holding `attrs`.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
/// ↕️ Moves the sheet `name` to the zero-based position `index` among the sheets: the `sheet` entries swap places inside the `sheets` element, and every positional reference to a sheet (`definedName@localSheetId`,
/// `workbookView@activeTab`) follows its sheet. Relationships, parts and content types are keyed by id, not position, so they stay as they are. The inverse moves the sheet back.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn move_sheet_plan(snapshot: &XlsxSnapshot, name: &str, index: usize) -> Planned {
    let sheets = editable_workbook_sheets(snapshot)?;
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
    let sheets = editable_workbook_sheets(snapshot)?;
    validate_worksheet_name(&sheet.name, sheets.entries.iter().map(|entry| entry.name.as_str())).map_err(|error| error.to_string())?;
    let workbook_path = sheets.workbook_path.clone();
    let workbook_relationships = snapshot.opc.relationships_for(&workbook_path);
    let mut ids = WorksheetRelationshipAllocator::default();
    let mut occupied = vec![0; WorksheetRelationshipAllocator::required_words(workbook_relationships.len())?];
    let choice = ids.advance(
        workbook_relationships.len(),
        |index| workbook_relationships.get(index).map(|relationship| (relationship.id.as_str(), relationship.rel_type.as_str())),
        WorksheetRelationshipDialect::from_workbook(&sheets.namespace),
        &mut occupied,
        usize::MAX,
    )?.1.ok_or("worksheet relationship identity is missing")?;
    let relationship_namespace = choice.dialect.namespace();
    let part_names = PackagePartNames::new(snapshot);
    let (sheet_id, part_path, target) = sheet_slot_identity::sheet_slot_identity(
        &workbook_path,
        sheets.entries.len(),
        sheets.entries.iter().filter_map(|entry| entry.sheet_id),
        part_names.count(),
        |index| part_names.get(index),
    )?;
    let relationship_id = format!("rId{}", choice.ordinal);
    let relationship_type = choice.dialect.relationship_type().into();
    let relationship = OpcRelationship { id: relationship_id.clone(), rel_type: relationship_type, target, target_mode: OpcTargetMode::Internal };
    let (declaration, id) = authored_worksheet_relationship_attributes(&sheets.sheets_name);
    let attrs = vec![
        XmlAttr { name: "name".into(), value: sheet.name.clone() },
        XmlAttr { name: "sheetId".into(), value: sheet_id.to_string() },
        XmlAttr { name: declaration.into(), value: relationship_namespace.into() },
        XmlAttr { name: id.into(), value: relationship_id },
    ];
    let entry = XmlNode::Element { name: sheets.sheets_name, attrs, children: Vec::new() };
    Ok(insert_sheet::XlsxSheetSlot { entry, relationship, part_path, content_type: WORKSHEET_CONTENT_TYPE.to_string(), document: worksheet_to_xml_with_namespace(sheet, &sheets.namespace), part_relationships: Vec::new(), workbook_metadata: Vec::new(), placement: None })
}

fn validate_sheet_slot(entry: &XmlNode, sheets: &Sheets<'_>, sheet_name: &str, slot: &insert_sheet::XlsxSheetSlot) -> Result<(), String> {
    let scope = namespace_scope(&sheets.scope, entry);
    if !element_matches(entry, &scope, &[&sheets.namespace], "sheet")? || attribute_value(entry, &scope, &[""], "name")? != Some(sheet_name) {
        return Err("the sheet entry must carry the sheet's own name and namespace".into());
    }
    let relationship = &slot.relationship;
    if relationship.id.is_empty()
        || attribute_value(entry, &scope, &[R_NS, R_NS_STRICT], "id")? != Some(relationship.id.as_str())
        || relationship.target_mode != OpcTargetMode::Internal
        || resolve_relationship_target(&sheets.workbook_path, &relationship.target) != slot.part_path
    {
        return Err("the sheet entry and its internal worksheet relationship must name the authored part".into());
    }
    let sheet_id = attribute_value(entry, &scope, &[""], "sheetId")?
        .map(sheet_id::parse_sheet_id)
        .transpose()
        .map_err(str::to_string)?;
    if sheet_id.is_some_and(|id| sheets.entries.iter().any(|entry| entry.sheet_id == Some(id))) {
        return Err("worksheet sheetId is already in use".into());
    }
    if slot.placement.is_none() {
        if !sheet_id.is_some_and(|id| (1..=u64::from(u32::MAX)).contains(&id)) {
            return Err("an authored worksheet requires a positive unsigned 32-bit sheetId".into());
        }
        if slot.content_type != WORKSHEET_CONTENT_TYPE
            || (relationship.rel_type != REL_TYPE_WORKSHEET && relationship.rel_type != REL_TYPE_WORKSHEET_STRICT)
        {
            return Err("an authored worksheet requires a worksheet relationship and media type".into());
        }
        let root = slot.document.root.as_ref().ok_or("worksheet part has no root element")?;
        if !element_matches(root, &namespace_scope(&[], root), &[&sheets.namespace], "worksheet")? {
            return Err("the authored worksheet part has the wrong root element".into());
        }
    }
    Ok(())
}

/// ➕️ Inserts a sheet at `index` (appended when `None`), written verbatim from the `slot` its gesture minted; the part, relationship and content-type entry follow
/// the position of the sheet it lands before. The inverse removes it.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn insert_sheet_plan(snapshot: &XlsxSnapshot, sheet: &XlsxSheet, index: Option<usize>, slot: Option<&insert_sheet::XlsxSheetSlot>) -> Planned {
    let slot = slot.ok_or_else(|| "insert-sheet carries the slot its gesture minted (see InsertSheet::minted)".to_string())?;
    let sheets = editable_workbook_sheets(snapshot)?;
    if slot.placement.is_none() {
        validate_worksheet_name(&sheet.name, sheets.entries.iter().map(|entry| entry.name.as_str())).map_err(|error| error.to_string())?;
    } else if sheets.entries.iter().any(|entry| entry.name == sheet.name) {
        return Err(format!("worksheet {:?} already exists", sheet.name));
    }
    let position = index.unwrap_or(sheets.entries.len());
    if position > sheets.entries.len() {
        return Err(format!("sheet index {position} is outside the workbook"));
    }
    let workbook_path = sheets.workbook_path.clone();
    let workbook_relationships = snapshot.opc.relationships_for(&workbook_path);
    validate_sheet_slot(&slot.entry, &sheets, &sheet.name, slot)?;
    let occupied = workbook_relationships.iter().any(|existing| existing.id == slot.relationship.id) || {
        let part_names = PackagePartNames::new(snapshot);
        let mut collision = xlsx_model::vocabulary::WorksheetPartCollisionCursor::default();
        collision.advance(&slot.part_path, part_names.count(), |index| part_names.get(index), usize::MAX)?
            .1.ok_or("worksheet part collision check did not finish")?
    };
    if occupied { return Err("the sheet's relationship id or part path is already taken".into()); }
    let worksheet_path = slot.part_path.clone();
    let relationship = slot.relationship.clone();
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
            if let Some(diff) = insertion_metadata_diff(node, &workbook_scope, &sheets.namespace, position, sheets.entries.len())? {
                metadata_edits.push(XmlChildModified { index, diff });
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
            if let Some(diff) = insertion_metadata_diff(node, &workbook_scope, &sheets.namespace, position, sheets.entries.len())? {
                metadata_edits.push(XmlChildModified { index, diff });
            }
        }
    }
    let neighbour_relationship = neighbour.and_then(|entry| entry.relationship_id.as_deref()).and_then(|id| workbook_relationships.iter().enumerate().find(|(_, relationship)| relationship.id == id));
    let neighbour_path = neighbour_relationship.map(|(_, relationship)| resolve_relationship_target(&workbook_path, &relationship.target));
    let override_name = format!("/{worksheet_path}");
    let neighbour_override = neighbour_path.as_ref().map(|path| format!("/{path}"));
    let relationship_index = slot.placement.as_ref().map_or_else(|| insertion_index(workbook_relationships.len(), place(neighbour_relationship.map(|(position, _)| position))), |placement| placement.relationship_index);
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
    let owner_index = match &slot.placement {
        Some(placement) if placement.owner_index.is_none() && !slot.part_relationships.is_empty() => return Err("restored sheet relationship owner is missing".into()),
        Some(placement) => placement.owner_index,
        None if slot.part_relationships.is_empty() => None,
        None => Some(snapshot.opc.relationships.groups().take_while(|(owner, _)| owner.as_str() < worksheet_path.as_str()).count()),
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
                patch: XlsxXmlPartDiff { content_type: None, document: Some(diff_at_path(&[], children_leaf(Vec::new(), std::iter::once(XmlChildModified { index: sheets.sheets_index, diff: children_leaf(Vec::new(), Vec::new(), vec![XmlChildAdded { index: physical, item: slot.entry.clone() }]) }).chain(metadata_edits).collect(), Vec::new()))) },
            }],
            ..Default::default()
        }),
    };
    Ok(XlsxPlan { diff, inverse: vec![XlsxMutation::RemoveSheet(remove_sheet::RemoveSheet { name: sheet.name.clone() })] })
}

/// ➖️ Removes the sheet `name` together with its part, relationships and content-type entry; the inverse inserts it back at the position it held, carrying every
/// piece of the sheet's slot (entry attributes, relationship, part document and its own relationships) so the sheet returns verbatim.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn remove_sheet_plan(snapshot: &XlsxSnapshot, name: &str, make_inverse: bool) -> Planned {
    let sheets = editable_workbook_sheets(snapshot)?;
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
    let workbook = part_root(snapshot, &sheets.workbook_path)?;
    let XmlNode::Element { children: workbook_children, .. } = workbook else { return Err("workbook root is not an element".into()) };
    let workbook_scope = namespace_scope(&[], workbook);
    let mut metadata_edits = Vec::new();
    let mut restore_metadata = Vec::new();
    for (index, node) in workbook_children.iter().enumerate() {
        if let Some(after) = removal_metadata(node, &workbook_scope, &sheets.namespace, logical, sheets.entries.len())? {
            if make_inverse {
                restore_metadata.push(insert_sheet::XlsxSheetMetadata { index, before: node.clone(), after: after.clone() });
            }
            metadata_edits.push(XmlChildModified { index, diff: XmlNodeDiff::Replace { node: Some(after) } });
        }
    }
    let override_name = format!("/{worksheet_path}");
    let overrides = &snapshot.opc.content_types.overrides;
    let override_index = overrides.iter().position(|(existing, _)| *existing == override_name);
    let owner_at = snapshot.opc.relationships.groups().position(|(owner, _)| *owner == worksheet_path);
    let inverse = if make_inverse {
        let slot = insert_sheet::XlsxSheetSlot {
            entry: sheets.children[entry.physical].clone(),
            relationship: relationship.clone(),
            part_path: worksheet_path.clone(),
            content_type: part.content_type.clone(),
            document: part.document.clone(),
            part_relationships: snapshot.opc.relationships_for(&worksheet_path).to_vec(),
            workbook_metadata: restore_metadata,
            placement: Some(insert_sheet::XlsxSheetPlacement { sheet_child_index: entry.physical, relationship_index: relationship_at, part_index: part_at, override_index, override_content_type: override_index.map(|index| overrides[index].1.clone()), owner_index: owner_at }),
        };
        vec![XlsxMutation::InsertSheet(insert_sheet::InsertSheet { sheet: XlsxSheet { name: name.into(), cells: Vec::new() }, index: Some(logical), slot: Some(slot) })]
    } else {
        Vec::new()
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
                patch: XlsxXmlPartDiff { content_type: None, document: Some(diff_at_path(&[], children_leaf(Vec::new(), std::iter::once(XmlChildModified { index: sheets.sheets_index, diff: children_leaf(vec![entry.physical], Vec::new(), Vec::new()) }).chain(metadata_edits).collect(), Vec::new()))) },
            }],
            ..Default::default()
        }),
    };
    Ok(XlsxPlan { diff, inverse })
}
//#endregion 🔖️SheetPlans

