//! 🔢 Atomic numeric text replacement and exact revision-bound inverses.
use super::*;
use xlsx_model::inferences::workbook::worksheet_cell_refs;
use std::collections::BTreeSet;

pub(in super::super) fn set_numeric_cells_plan(snapshot: &XlsxSnapshot, batch: &set_numeric_cells::SetNumericCells) -> Planned {
    cell_address::resolve_xlsx_worksheet_address(snapshot, &batch.worksheet)?;
    let root = part_root(snapshot, &batch.worksheet.part_path)?;
    cell_address::validate_cell_edit_worksheet_location(root, &batch.worksheet.node_path)?;
    let refs = worksheet_cell_refs(root)?;
    let arrays = array_formula_groups(root)?;
    let mut selected = BTreeSet::new();
    let mut changes = Vec::new();
    for item in &batch.cells {
        if !(1..=cell_address::XLSX_MAX_ROW).contains(&item.row) || item.column > cell_address::XLSX_MAX_COLUMN || !selected.insert((item.row, item.column)) {
            return Err("numeric batch has invalid or duplicate coordinates".into());
        }
        let number = item.lexeme.parse::<f64>().map_err(|_| "invalid numeric lexeme")?;
        if !number.is_finite() { return Err("numeric lexeme must be finite".into()); }
        let mut found = refs.iter().filter(|cell| cell.row == item.row && cell.col == item.column);
        let cell = found.next().ok_or("numeric batch target is missing")?;
        if found.next().is_some() || arrays.iter().any(|group| group.contains(item.row, item.column)) {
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
        if next != *cell.node { changes.push((cell.path.clone(), cell.node.clone(), next, old)); }
    }
    if changes.is_empty() { return Ok(XlsxPlan { diff: XlsxDiff::default(), inverse: Vec::new() }); }
    let mut after = root.clone();
    for (path, _, next, _) in &changes {
        *node_at_mut(&mut after, path).ok_or("numeric batch target disappeared")? = next.clone();
    }
    let mut inverse = Vec::with_capacity(changes.len());
    for (path, original, _, value) in changes.iter().rev() {
        let address = cell_address::cell_address_in(snapshot, &batch.worksheet.part_path, &after, path.clone())?;
        inverse.push(XlsxMutation::SetCell(set_cell::SetCell { address, value: value.clone(), node: Some(original.clone()) }));
        *node_at_mut(&mut after, path).ok_or("numeric batch inverse target disappeared")? = original.clone();
    }
    let edits = changes.iter().map(|(path, _, next, _)| (path.as_slice(), next.clone())).collect();
    Ok(XlsxPlan { diff: modified_parts(vec![(batch.worksheet.part_path.clone(), diff_at_path(&[], replacements_leaf(edits)))]), inverse })
}
