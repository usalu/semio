//! 🔎 SpreadsheetML projection for the XLSX editor's direct XML edits.

use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::{cell_address, cell_nodes::{cell_reference, cell_value_of}, cell_placement::worksheet_insertion, inventory::{part_root, shared_strings, workbook_sheets}};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{snapshot::{XlsxCellValue, XlsxSnapshot}, vocabulary::{WorksheetAxis, expanded_element_name, namespace_scope, positioned_worksheet_children, rich_string_text, worksheet_child_at}};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use semio_s_artifact_stdio_zip::opc::resolve_relationship_target;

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

/// 🧭️ What an XML part is to the workbook: the part of one named worksheet, the shared strings, the workbook itself, or none of them.
pub(super) enum PartRole {
    Worksheet(String),
    SharedStrings,
    Workbook,
    Other,
}

/// 🧭️ The role part `part_path` plays, read from the workbook's own relationships.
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
pub(super) fn shared_string_text(snapshot: &XlsxSnapshot, node: &XmlNode) -> Result<String, String> {
    let table = shared_strings(snapshot)?;
    rich_string_text(node, &table.scope, &table.namespace)
}

/// 🔢️ The table position of the shared-string entry that is child `physical` of the table part, or the number of entries before that child when it is none.
pub(super) fn shared_string_position(snapshot: &XlsxSnapshot, physical: usize) -> Result<(usize, bool), String> {
    let table = shared_strings(snapshot)?;
    let before = table.positions.iter().take_while(|position| **position < physical).count();
    Ok((before, table.positions.get(before) == Some(&physical)))
}

/// 📛️ The name a `sheet` element of the workbook carries.
pub(super) fn sheet_element_name(node: &XmlNode) -> Option<&str> {
    let XmlNode::Element { attrs, .. } = node else { return None };
    attrs.iter().find(|attr| attr.name == "name").map(|attr| attr.value.as_str())
}
