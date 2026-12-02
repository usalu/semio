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
