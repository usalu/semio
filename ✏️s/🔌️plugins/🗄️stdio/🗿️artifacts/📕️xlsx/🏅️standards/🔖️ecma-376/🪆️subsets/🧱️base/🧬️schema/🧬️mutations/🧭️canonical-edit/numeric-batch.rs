//! 🔢 Atomic numeric text replacement and exact revision-bound inverses.
use super::*;
use xlsx_model::inferences::workbook::WorksheetCellRef;
use xlsx_model::vocabulary::visit_worksheet_cells;
use std::collections::BTreeMap;

pub(in super::super) fn set_numeric_cells_plan(snapshot: &XlsxSnapshot, batch: &set_numeric_cells::SetNumericCells, undo: bool) -> Planned {
    cell_address::resolve_xlsx_worksheet_address(snapshot, &batch.worksheet)?;
    let root = part_root(snapshot, &batch.worksheet.part_path)?;
    cell_address::validate_cell_edit_worksheet_location(root, &batch.worksheet.node_path)?;
    let mut requested = BTreeMap::new();
    for (index, item) in batch.cells.iter().enumerate() {
        requested.entry((item.row, item.column)).or_insert((index, None, false));
    }
    visit_worksheet_cells(root, std::convert::identity, |_| true, |path, row, cell, namespace| {
        if let Some((_, target, ambiguous)) = requested.get_mut(&(row, cell.position)) {
            if target.is_some() {
                *ambiguous = true;
            } else {
                *target = Some(WorksheetCellRef { path: path.into(), row, col: cell.position, node: cell.node, scope: cell.scope.into_owned(), namespace: namespace.into() });
            }
        }
        Ok(())
    })?;
    let arrays = array_formula_groups(root)?;
    let mut changes = Vec::new();
    for (index, item) in batch.cells.iter().enumerate() {
        let (first, target, ambiguous) = &requested[&(item.row, item.column)];
        if !(1..=cell_address::XLSX_MAX_ROW).contains(&item.row) || item.column > cell_address::XLSX_MAX_COLUMN || *first != index {
            return Err("numeric batch has invalid or duplicate coordinates".into());
        }
        let number = item.lexeme.parse::<f64>().map_err(|_| "invalid numeric lexeme")?;
        if !number.is_finite() { return Err("numeric lexeme must be finite".into()); }
        let cell = target.as_ref().ok_or("numeric batch target is missing")?;
        if *ambiguous || arrays.iter().any(|group| group.contains(item.row, item.column)) {
            return Err("numeric batch target is ambiguous or in an array".into());
        }
        let old = cell_value_of(snapshot, &batch.worksheet.part_path, cell.node, &cell.scope, &cell.namespace, Some(&cell.path))?;
        if !matches!(old, XlsxCellValue::Number(_)) { return Err("numeric batch target is not a scalar number".into()); }
        let mut next = cell.node.clone();
        let XmlNode::Element { children, .. } = &mut next else { return Err("numeric batch cell is not an element".into()); };
        let mut value_index = None;
        for (index, child) in children.iter().enumerate() {
            let scope = namespace_scope(&cell.scope, child);
            if element_matches(child, &scope, &[cell.namespace.as_str()], "v")? {
                if value_index.replace(index).is_some() { return Err("numeric batch cell has duplicate values".into()); }
            }
        }
        let value = children.get_mut(value_index.ok_or("numeric batch cell has no value")?).ok_or("numeric value disappeared")?;
        let XmlNode::Element { children, .. } = value else { return Err("numeric value is not an element".into()); };
        if children.iter().any(|child| matches!(child, XmlNode::Element { .. })) { return Err("numeric value has nested elements".into()); }
        *children = vec![XmlNode::Text { text: item.lexeme.clone() }];
        if next != *cell.node { changes.push((cell, next, old)); }
    }
    if changes.is_empty() { return Ok(XlsxPlan { diff: XlsxDiff::default(), inverse: Vec::new() }); }
    let mut inverse = Vec::new();
    if undo {
        let mut after = root.clone();
        for (cell, next, _) in &changes {
            *node_at_mut(&mut after, &cell.path).ok_or("numeric batch target disappeared")? = next.clone();
        }
        inverse.reserve(changes.len());
        for (cell, _, value) in changes.iter().rev() {
            let address = cell_address::cell_address_in(snapshot, &batch.worksheet.part_path, &after, cell.path.clone())?;
            inverse.push(XlsxMutation::SetCell(set_cell::SetCell { address, value: value.clone(), node: Some(cell.node.clone()) }));
            *node_at_mut(&mut after, &cell.path).ok_or("numeric batch inverse target disappeared")? = cell.node.clone();
        }
    }
    let edits = changes.into_iter().map(|(cell, next, _)| (cell.path.as_slice(), next)).collect();
    Ok(XlsxPlan { diff: modified_parts(vec![(batch.worksheet.part_path.clone(), diff_at_path(&[], replacements_leaf(edits)))]), inverse })
}
