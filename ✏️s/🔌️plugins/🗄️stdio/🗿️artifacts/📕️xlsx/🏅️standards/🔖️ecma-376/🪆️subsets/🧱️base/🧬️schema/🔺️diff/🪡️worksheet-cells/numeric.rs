//! 🔢️ One sparse patch for existing numeric worksheet cells.

use super::*;
use semio_s_artifact_stdio_xml::schema::diff::{XmlChildModified, XmlChildrenDiff, XmlElementDiff, XmlNodeDiff};
use xlsx_inferences::{cell_address::{self, array_groups::validate_array_points, resolve_xlsx_worksheet_address}, inventory::part_root};
use xlsx_model::vocabulary::{XLSX_NUMERIC_BATCH_MAX_CELLS, attribute_value, element_matches, is_finite_numeric_lexeme, namespace_scope_view, visit_worksheet_cells};

pub struct NumericReplacement<'a> {
    pub row: u32,
    pub column: u32,
    pub lexeme: &'a str,
}

pub struct NumericCellPatch {
    pub document: XmlDiff,
    pub inverse: Option<(XlsxWorksheetAddress, Vec<(usize, String)>)>,
}

type NumericChange<'a> = ([usize; 5], usize, &'a str);

pub fn numeric_cell_patch(
    snapshot: &XlsxSnapshot, worksheet: &XlsxWorksheetAddress, cells: &[NumericReplacement<'_>], undo: bool,
) -> Result<Option<NumericCellPatch>, String> {
    if cells.is_empty() || cells.len() > XLSX_NUMERIC_BATCH_MAX_CELLS { return Err("numeric batch size is invalid".into()); }
    let mut previous = None;
    for cell in cells {
        let coordinate = (cell.row, cell.column);
        if cell.row == 0 || cell.row > cell_address::XLSX_MAX_ROW || cell.column > cell_address::XLSX_MAX_COLUMN || previous.is_some_and(|last| last >= coordinate) || !is_finite_numeric_lexeme(cell.lexeme) {
            return Err("numeric batch requires sorted unique coordinates and finite lexemes".into());
        }
        previous = Some(coordinate);
    }
    resolve_xlsx_worksheet_address(snapshot, worksheet)?;
    let root = part_root(snapshot, &worksheet.part_path)?;
    validate_array_points(root, cells.len(), |index| cells.get(index).map(|cell| (cell.row, cell.column)))?;
    let selected_row = |row| cells.get(cells.partition_point(|cell| cell.row < row)).is_some_and(|cell| cell.row == row);
    let mut seen = vec![false; cells.len()];
    let mut changes = Vec::new();
    visit_worksheet_cells(root, std::convert::identity, selected_row, |path, row, cell, namespace| {
        let column = cell.position;
        let Ok(index) = cells.binary_search_by_key(&(row, column), |cell| (cell.row, cell.column)) else { return Ok(()) };
        if seen[index] { return Ok(()); }
        if !path.starts_with(&worksheet.node_path) { return Err("numeric batch cell is outside its worksheet".into()); }
        if !matches!(attribute_value(cell.node, &cell.scope, &[""], "t")?, None | Some("n")) { return Err("numeric batch target is not an ordinary numeric cell".into()); }
        let XmlNode::Element { children, .. } = cell.node else { return Err("numeric batch target is not an element".into()) };
        let mut value = None;
        for (child_index, child) in children.iter().enumerate() {
            let XmlNode::Element { children, .. } = child else { continue };
            let scope = namespace_scope_view(&cell.scope, child);
            if element_matches(child, &scope, &[namespace], "f")? { return Err("numeric batch target has a formula".into()); }
            if element_matches(child, &scope, &[namespace], "v")? {
                if value.is_some() { return Err("numeric batch target has multiple values".into()); }
                let [XmlNode::Text { text }] = children.as_slice() else { return Err("numeric batch value is not plain text".into()) };
                if !is_finite_numeric_lexeme(text) { return Err("numeric batch original value is invalid".into()); }
                value = Some((child_index, text));
            }
        }
        let (child_index, original) = value.ok_or("numeric batch target has no value")?;
        seen[index] = true;
        if original != cells[index].lexeme {
            changes.push(([path[0], path[1], path[2], child_index, 0], index, original.as_str()));
        }
        Ok(())
    })?;
    if seen.contains(&false) { return Err("numeric batch target is absent".into()); }
    if changes.is_empty() { return Ok(None); }
    let document = XmlDiff { root: Some(numeric_patch(&changes, cells, 0)), ..Default::default() };
    let inverse = if undo {
        let worksheet = after_address(snapshot, worksheet, root, &document)?;
        let mut lexemes: Vec<_> = changes.into_iter().map(|(_, index, original)| (index, original.into())).collect();
        lexemes.sort_unstable_by_key(|&(index, _)| index);
        Some((worksheet, lexemes))
    } else { None };
    Ok(Some(NumericCellPatch { document, inverse }))
}

fn numeric_patch(changes: &[NumericChange<'_>], cells: &[NumericReplacement<'_>], depth: usize) -> XmlNodeDiff {
    if depth == 5 {
        debug_assert_eq!(changes.len(), 1);
        return XmlNodeDiff::Replace { node: Some(XmlNode::Text { text: cells[changes[0].1].lexeme.into() }) };
    }
    let groups = changes.chunk_by(|before, after| before.0[depth] == after.0[depth]);
    let mut modified = Vec::with_capacity(groups.clone().count());
    modified.extend(groups.map(|group| XmlChildModified {
        index: group[0].0[depth],
        diff: numeric_patch(group, cells, depth + 1),
    }));
    XmlNodeDiff::Element(XmlElementDiff {
        children: Some(XmlChildrenDiff { modified, ..Default::default() }),
        ..Default::default()
    })
}
