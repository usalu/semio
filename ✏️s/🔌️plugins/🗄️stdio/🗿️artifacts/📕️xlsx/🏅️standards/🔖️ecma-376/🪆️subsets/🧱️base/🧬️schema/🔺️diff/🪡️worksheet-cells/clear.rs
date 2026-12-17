//! ✂️ Plans bounded sparse worksheet clears and their exact inverse.

use super::*;
use semio_s_artifact_stdio_xml::schema::{diff::{XmlChildAdded, XmlChildModified, XmlChildrenDiff, XmlElementDiff, XmlNodeDiff, diff_at_path}, snapshot::XmlAttr};
use xlsx_inferences::{cell_address::{XLSX_MAX_COLUMN, XLSX_MAX_ROW, array_groups::validate_array_points, resolve_xlsx_worksheet_address, scoped_node_at_path}, cell_nodes::rebuilt_cell, inventory::{part_root, qualified_like}};
use xlsx_model::{snapshot::XlsxCellValue, vocabulary::{WorksheetAxis, attribute_value, element_matches, namespace_scope_view, positioned_worksheet_children}};

pub struct ClearCellPatch {
    pub document: XmlDiff,
    pub inverse: XmlDiff,
    pub after: Option<XlsxWorksheetAddress>,
}

fn leaf(children: XmlChildrenDiff) -> XmlNodeDiff {
    XmlNodeDiff::Element(XmlElementDiff { children: Some(children), ..Default::default() })
}

/// ✂️ Clears sorted occupied coordinates with explicit row and cell positions.
pub fn clear_cell_patch(snapshot: &XlsxSnapshot, worksheet: &XlsxWorksheetAddress, cells: &[(u32, u32)]) -> Result<ClearCellPatch, String> {
    if !(1..=MAX_INSERTED_CELLS).contains(&cells.len()) || cells.iter().any(|&(row, col)| !(1..=XLSX_MAX_ROW).contains(&row) || col > XLSX_MAX_COLUMN) || cells.windows(2).any(|pair| pair[0] >= pair[1]) {
        return Err("bulk clear requires bounded sorted unique coordinates".into());
    }
    let sheet = resolve_xlsx_worksheet_address(snapshot, worksheet)?;
    let root = part_root(snapshot, &worksheet.part_path)?;
    validate_array_points(root, cells.len(), |index| cells.get(index).copied())?;
    let (_, scope) = scoped_node_at_path(root, &worksheet.node_path)?;
    let XmlNode::Element { name, children, .. } = sheet.node else { return Err("missing worksheet cell data".into()) };
    let namespace = worksheet.namespace_uri.as_str();
    let rows = positioned_worksheet_children(children, &scope, namespace, WorksheetAxis::Rows).collect::<Result<Vec<_>, _>>()?;
    if rows.iter().any(|row| !row.explicit) || rows.windows(2).any(|pair| pair[0].position >= pair[1].position) { return Err("bulk clear requires ordered explicit rows".into()); }
    let mut forward = XmlChildrenDiff::default();
    let mut reverse = XmlChildrenDiff::default();
    let mut removed_rows = 0;
    for input in cells.chunk_by(|a, b| a.0 == b.0) {
        let row_number = input[0].0;
        let row = rows.binary_search_by_key(&row_number, |row| row.position).ok().map(|index| &rows[index]).ok_or("bulk clear row is absent")?;
        let XmlNode::Element { name: row_name, attrs, children: row_children } = row.node else { return Err("invalid worksheet row".into()) };
        let positions = positioned_worksheet_children(row_children, &row.scope, namespace, WorksheetAxis::Columns(row_number)).collect::<Result<Vec<_>, _>>()?;
        if positions.iter().any(|cell| !cell.explicit) || positions.windows(2).any(|pair| pair[0].position >= pair[1].position) { return Err("bulk clear requires ordered explicit cells".into()); }
        let mut next = row_children.clone();
        let mut removals = Vec::new();
        for &(_, col) in input {
            let cell = positions.binary_search_by_key(&col, |cell| cell.position).ok().map(|index| &positions[index]).ok_or("bulk clear cell is absent")?;
            let XmlNode::Element { attrs, children, .. } = cell.node else { return Err("invalid worksheet cell".into()) };
            let mut formula_count = 0;
            let mut value_count = 0;
            let mut numeric_value = false;
            for child in children {
                let child_scope = namespace_scope_view(&cell.scope, child);
                if element_matches(child, &child_scope, &[namespace], "f")? {
                    let XmlNode::Element { attrs, children, .. } = child else { return Err("invalid formula".into()) };
                    if !attrs.is_empty() || children.iter().any(|child| !matches!(child, XmlNode::Text { .. })) { return Err("bulk clear cannot edit special formulas".into()); }
                    formula_count += 1;
                }
                if element_matches(child, &child_scope, &[namespace], "v")? {
                    value_count += 1;
                    let XmlNode::Element { children, .. } = child else { return Err("invalid value".into()) };
                    numeric_value = !semio_s_artifact_stdio_xml::schema::snapshot::immediate_text(children).is_empty();
                }
            }
            if formula_count > 1 || value_count > 1 { return Err("bulk clear cannot edit ambiguous cell content".into()); }
            let kind = attribute_value(cell.node, &cell.scope, &[""], "t")?;
            if formula_count == 0 && matches!(kind, None | Some("n")) && !numeric_value { continue; }
            if attrs.iter().any(|attr| attr.name == "s") {
                next[cell.index] = rebuilt_cell(cell.node, &cell.scope, namespace, &XlsxCellValue::Empty, &XlsxCellValue::Empty)?;
            } else {
                removals.push(cell.index);
            }
        }
        for index in removals.into_iter().rev() { next.remove(index); }
        if next == *row_children { continue; }
        let drop_row = next.is_empty() && *row_name == qualified_like(name, "row") && attrs.as_slice() == [XmlAttr { name: "r".into(), value: row_number.to_string() }];
        if drop_row {
            forward.removed.push(row.index);
            reverse.added.push(XmlChildAdded { index: row.index, item: row.node.clone() });
            removed_rows += 1;
        } else {
            let replacement = XmlNode::Element { name: row_name.clone(), attrs: attrs.clone(), children: next };
            forward.modified.push(XmlChildModified { index: row.index, diff: XmlNodeDiff::Replace { node: Some(replacement) } });
            reverse.modified.push(XmlChildModified { index: row.index - removed_rows, diff: XmlNodeDiff::Replace { node: Some(row.node.clone()) } });
        }
    }
    if forward.removed.is_empty() && forward.modified.is_empty() { return Ok(ClearCellPatch { document: XmlDiff::default(), inverse: XmlDiff::default(), after: None }); }
    let document = diff_at_path(&worksheet.node_path, leaf(forward));
    let after = Some(after_address(snapshot, worksheet, root, &document)?);
    let inverse = diff_at_path(&worksheet.node_path, leaf(reverse));
    Ok(ClearCellPatch { document, inverse, after })
}
