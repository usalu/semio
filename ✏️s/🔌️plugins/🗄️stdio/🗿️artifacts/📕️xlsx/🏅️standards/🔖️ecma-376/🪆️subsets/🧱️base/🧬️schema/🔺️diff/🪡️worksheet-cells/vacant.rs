//! ➕️ Plans sparse insertion and exact removal against ordered physical rows and cells.

use super::*;
use semio_s_artifact_stdio_xml::schema::{
    diff::{XmlChildAdded, XmlChildModified, XmlChildrenDiff, XmlElementDiff, XmlNodeDiff, diff_at_path},
    snapshot::XmlAttr,
};
use xlsx_inferences::{
    cell_address::{XLSX_MAX_COLUMN, XLSX_MAX_ROW, array_groups::validate_array_points, resolve_xlsx_worksheet_address, scoped_node_at_path},
    cell_nodes::new_cell,
    inventory::{part_root, qualified_like},
};
use xlsx_model::{
    snapshot::{XlsxCell, XlsxCellValue},
    vocabulary::{PositionedWorksheetChild, WorksheetAxis, column_letter, positioned_worksheet_children},
};

pub const MAX_INSERTED_CELLS: usize = 4_096;

pub struct VacantCellPatch {
    pub document: XmlDiff,
    pub after: Option<XlsxWorksheetAddress>,
    pub created_rows: Vec<u32>,
}

fn ordered_children<'a: 'scope, 'scope>(
    children: &'a [XmlNode], scope: &'scope [(String, String)], namespace: &'scope str, axis: WorksheetAxis,
) -> Result<Vec<PositionedWorksheetChild<'a, 'scope>>, String> {
    let children = positioned_worksheet_children(children, scope, namespace, axis).collect::<Result<Vec<_>, _>>()?;
    if children.windows(2).any(|pair| pair[0].position >= pair[1].position) {
        return Err("bulk insertion requires strictly ordered worksheet coordinates".into());
    }
    Ok(children)
}

fn child_slot<'a, 'scope, 'positions>(
    positions: &'positions [PositionedWorksheetChild<'a, 'scope>], position: u32,
) -> (usize, Option<&'positions PositionedWorksheetChild<'a, 'scope>>) {
    let offset = positions.partition_point(|child| child.position < position);
    match positions.get(offset) {
        Some(next) => (next.index, (next.position == position).then_some(next)),
        None => (positions.last().map_or(0, |previous| previous.index + 1), None),
    }
}

fn leaf(children: XmlChildrenDiff) -> XmlNodeDiff {
    XmlNodeDiff::Element(XmlElementDiff { name: None, attributes: None, children: Some(children) })
}

fn insert_cell(name: &str, scope: &[(String, String)], namespace: &str, cell: &XlsxCell) -> Result<XmlNode, String> {
    let reference = format!("{}{}", column_letter(cell.col), cell.row);
    new_cell(qualified_like(name, "c"), scope, namespace, &reference, &cell.value)
}

fn row_attributes(row: u32) -> Vec<XmlAttr> {
    vec![XmlAttr { name: "r".into(), value: row.to_string() }]
}

fn row_patch(
    name: &str, children: &[XmlNode], scope: &[(String, String)], namespace: &str, cells: &[XlsxCell], restore: bool,
) -> Result<XmlChildrenDiff, String> {
    let existing = ordered_children(children, scope, namespace, WorksheetAxis::Columns(cells[0].row))?;
    let mut patch = XmlChildrenDiff::default();
    for cell in cells {
        let (index, current) = child_slot(&existing, cell.col);
        let item = insert_cell(name, scope, namespace, cell)?;
        match (restore, current) {
            (false, None) => patch.added.push(XmlChildAdded { index: index + patch.added.len(), item }),
            (true, Some(original)) if original.node == &item => patch.removed.push(index),
            _ => return Err("bulk insertion cell differs from its declared vacancy or inverse".into()),
        }
    }
    Ok(patch)
}

pub fn vacant_cell_patch(
    snapshot: &XlsxSnapshot, worksheet: &XlsxWorksheetAddress, cells: &[XlsxCell],
    restore: Option<(&[u32], &str)>, include_inverse: bool,
) -> Result<VacantCellPatch, String> {
    if !(1..=MAX_INSERTED_CELLS).contains(&cells.len()) ||
        cells.iter().any(|cell| !(1..=XLSX_MAX_ROW).contains(&cell.row) || cell.col > XLSX_MAX_COLUMN || matches!(cell.value, XlsxCellValue::Empty)) ||
        cells.windows(2).any(|pair| (pair[0].row, pair[0].col) >= (pair[1].row, pair[1].col)) {
        return Err("bulk insertion requires nonempty cells at sorted unique coordinates".into());
    }
    if let Some((rows, _)) = restore {
        if rows.windows(2).any(|pair| pair[0] >= pair[1]) || rows.iter().any(|row| cells.binary_search_by_key(row, |cell| cell.row).is_err()) {
            return Err("bulk insertion inverse has invalid created rows".into());
        }
    }
    let resolved = resolve_xlsx_worksheet_address(snapshot, worksheet)?;
    let root = part_root(snapshot, &worksheet.part_path)?;
    validate_array_points(root, cells.len(), |index| cells.get(index).map(|cell| (cell.row, cell.col)))?;
    let (_, scope) = scoped_node_at_path(root, &worksheet.node_path)?;
    let XmlNode::Element { name, children, .. } = resolved.node else { return Err("missing worksheet cell data".into()) };
    let namespace = worksheet.namespace_uri.as_str();
    let existing = ordered_children(children, &scope, namespace, WorksheetAxis::Rows)?;
    let row_name = qualified_like(name, "row");
    let mut patch = XmlChildrenDiff::default();
    let mut created_rows = Vec::new();
    for input in cells.chunk_by(|first, second| first.row == second.row) {
        let row = input[0].row;
        let (index, current) = child_slot(&existing, row);
        let Some(current) = current else {
            if restore.is_some() { return Err("bulk insertion inverse row is absent".into()); }
            let children = input.iter().map(|cell| insert_cell(&row_name, &scope, namespace, cell)).collect::<Result<_, _>>()?;
            let item = XmlNode::Element { name: row_name.clone(), attrs: row_attributes(row), children };
            patch.added.push(XmlChildAdded { index: index + patch.added.len(), item });
            if include_inverse { created_rows.push(row); }
            continue;
        };
        let XmlNode::Element { name, attrs, children } = current.node else { return Err("invalid worksheet row".into()) };
        let changes = row_patch(name, children, &current.scope, namespace, input, restore.is_some())?;
        if restore.is_some_and(|(rows, _)| rows.binary_search(&row).is_ok()) {
            if name != &row_name || attrs != &row_attributes(row) || children.len() != changes.removed.len() {
                return Err("bulk insertion inverse row has additional XML".into());
            }
            patch.removed.push(index);
        } else {
            patch.modified.push(XmlChildModified { index, diff: leaf(changes) });
        }
    }
    let document = diff_at_path(&worksheet.node_path, leaf(patch));
    let after = (include_inverse || restore.is_some()).then(|| after_address(snapshot, worksheet, root, &document)).transpose()?;
    if let Some((_, expected)) = restore {
        if after.as_ref().is_none_or(|address| address.revision != expected) {
            return Err("bulk insertion inverse would change the original worksheet".into());
        }
    }
    Ok(VacantCellPatch { document, after, created_rows })
}
