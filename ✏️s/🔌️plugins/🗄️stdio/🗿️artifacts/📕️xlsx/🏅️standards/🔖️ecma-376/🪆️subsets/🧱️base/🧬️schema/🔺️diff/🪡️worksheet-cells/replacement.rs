//! 🔁️ Sparse replacement of occupied worksheet scalar cells and exact reversal.

use super::*;
use semio_s_artifact_stdio_xml::schema::diff::{XmlChildModified, XmlChildrenDiff, XmlElementDiff, XmlNodeDiff};
use xlsx_inferences::{
    cell_address::{XLSX_MAX_COLUMN, XLSX_MAX_ROW, array_groups::validate_array_points, resolve_xlsx_worksheet_address, scoped_node_at_path},
    cell_nodes::rebuilt_cell,
    inventory::part_root,
};
use xlsx_model::{
    snapshot::{XlsxCell, XlsxCellValue},
    vocabulary::{attribute_value, element_matches, namespace_scope_view, visit_worksheet_cells},
};

pub struct ReplacementCellPatch {
    pub document: XmlDiff,
    pub inverse: Option<(XlsxWorksheetAddress, Vec<XmlNode>)>,
}

fn ordinary(node: &XmlNode, scope: &[(String, String)], namespace: &str) -> Result<bool, String> {
    let XmlNode::Element { children, .. } = node else { return Ok(false); };
    if !element_matches(node, scope, &[namespace], "c")? { return Ok(false); }
    let mut formula = false;
    for child in children {
        if element_matches(child, &namespace_scope_view(scope, child), &[namespace], "f")? {
            let XmlNode::Element { attrs, children, .. } = child else { return Ok(false) };
            if formula || !attrs.is_empty() || children.iter().any(|node| !matches!(node, XmlNode::Text { .. })) { return Ok(false); }
            formula = true;
        }
    }
    Ok(true)
}

type Replacement = ([usize; 3], Option<XmlNode>);

pub fn replacement_cell_patch(
    snapshot: &XlsxSnapshot, worksheet: &XlsxWorksheetAddress, cells: &[XlsxCell],
    restore: Option<&[XmlNode]>, include_inverse: bool,
) -> Result<ReplacementCellPatch, String> {
    if !(1..=MAX_INSERTED_CELLS).contains(&cells.len()) ||
        cells.iter().any(|cell| !(1..=XLSX_MAX_ROW).contains(&cell.row) || cell.col > XLSX_MAX_COLUMN ||
            matches!(cell.value, XlsxCellValue::Empty | XlsxCellValue::SharedString(_)) ||
            matches!(cell.value, XlsxCellValue::Number(number) if !number.is_finite())) ||
        cells.windows(2).any(|pair| (pair[0].row, pair[0].col) >= (pair[1].row, pair[1].col)) ||
        restore.is_some_and(|nodes| nodes.len() != cells.len()) {
        return Err("bulk replacement requires sorted unique scalar worksheet cells".into());
    }
    resolve_xlsx_worksheet_address(snapshot, worksheet)?;
    let root = part_root(snapshot, &worksheet.part_path)?;
    validate_array_points(root, cells.len(), |index| cells.get(index).map(|cell| (cell.row, cell.col)))?;
    let selected_row = |row| cells.binary_search_by_key(&row, |cell| cell.row).is_ok();
    let mut seen = vec![false; cells.len()];
    let mut previous = Vec::new();
    let mut patches = Vec::new();
    visit_worksheet_cells(root, std::convert::identity, selected_row, |path, row, cell, namespace| {
        let Ok(index) = cells.binary_search_by_key(&(row, cell.position), |cell| (cell.row, cell.col)) else { return Ok(()) };
        if seen[index] { return Ok(()); }
        if !path.starts_with(&worksheet.node_path) || !ordinary(cell.node, &cell.scope, namespace)? {
            return Err("bulk replacement target is not an ordinary worksheet cell".into());
        }
        let replacement = if let Some(nodes) = restore {
            let item = &nodes[index];
            let (_, parent) = scoped_node_at_path(root, &path[..2])?;
            let scope = namespace_scope_view(&parent, item);
            if !ordinary(item, &scope, namespace)? || attribute_value(item, &scope, &[""], "r")? != attribute_value(cell.node, &cell.scope, &[""], "r")? {
                return Err("bulk replacement inverse changes the cell identity".into());
            }
            item.clone()
        } else {
            rebuilt_cell(cell.node, &cell.scope, namespace, &cells[index].value, &XlsxCellValue::Empty)?
        };
        seen[index] = true;
        if include_inverse { previous.push((index, cell.node.clone())); }
        if &replacement != cell.node { patches.push((path, Some(replacement))); }
        Ok(())
    })?;
    if seen.contains(&false) { return Err("bulk replacement target is absent".into()); }
    let document = XmlDiff { root: (!patches.is_empty()).then(|| replacement_node(&mut patches, 0)), ..Default::default() };
    let inverse = if include_inverse && document.root.is_some() {
        let after = after_address(snapshot, worksheet, root, &document)?;
        previous.sort_unstable_by_key(|row| row.0);
        Some((after, previous.into_iter().map(|(_, node)| node).collect()))
    } else { None };
    Ok(ReplacementCellPatch { document, inverse })
}

fn replacement_node(nodes: &mut [Replacement], depth: usize) -> XmlNodeDiff {
    if depth == 3 { return XmlNodeDiff::Replace { node: nodes[0].1.take() }; }
    let modified = nodes.chunk_by_mut(|before, after| before.0[depth] == after.0[depth])
        .map(|group| XmlChildModified { index: group[0].0[depth], diff: replacement_node(group, depth + 1) }).collect();
    XmlNodeDiff::Element(XmlElementDiff {
        children: Some(XmlChildrenDiff { modified, ..Default::default() }),
        ..Default::default()
    })
}
