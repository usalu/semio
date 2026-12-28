//! 🔓 Resolves edit permissions from the authored worksheet and cell styles.

use super::{BTreeMap, BTreeSet, XlsxSnapshot, XmlNode, boolean, child_elements, document_scope, namespace_scope, style_document, unique_child};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{WorksheetAxis, attribute_value, positioned_worksheet_children, worksheet_cells_protected, XLSX_MAX_COLUMN, XLSX_MAX_ROW};

/// 🧮 Returns the style indices that allow editing on a protected sheet.
/// A missing set means the worksheet permits ordinary edits.
fn unlocked_worksheet_styles(snapshot: &XlsxSnapshot, worksheet: &XmlNode) -> Result<Option<BTreeSet<usize>>, String> {
    if !worksheet_cells_protected(worksheet)? { return Ok(None); }
    let workbook = snapshot.workbook_part_path().ok_or("missing workbook relationship")?;
    let Some(styles) = style_document(snapshot, &workbook)? else { return Ok(Some(BTreeSet::new())); };
    unlocked_styles(styles).map(Some)
}

/// 🛡 Finds the first protected cell among the exact coordinates a command would change.
pub fn first_locked_worksheet_cell(
    snapshot: &XlsxSnapshot, worksheet: &XmlNode, coordinates: impl IntoIterator<Item = (u32, u32)>,
) -> Result<Option<(u32, u32)>, String> {
    let Some(unlocked) = unlocked_worksheet_styles(snapshot, worksheet)? else { return Ok(None); };
    let mut coordinates = coordinates.into_iter();
    if unlocked.is_empty() { return Ok(coordinates.next()); }
    let mut requested = BTreeMap::<u32, BTreeMap<u32, usize>>::new();
    let mut min_column = u32::MAX;
    let mut max_column = 0;
    for (count, (row, column)) in coordinates.enumerate() {
        if count == 65_536 { return Err("protected worksheet edit exceeds the coordinate limit".into()); }
        if row == 0 || row > XLSX_MAX_ROW || column > XLSX_MAX_COLUMN { return Err("protected worksheet coordinate is invalid".into()); }
        min_column = min_column.min(column);
        max_column = max_column.max(column);
        requested.entry(row).or_default().insert(column, 0);
    }
    if requested.is_empty() { return Ok(None); }
    let columns = super::inherited_style::columns(worksheet, min_column as usize..max_column as usize + 1);
    for styles in requested.values_mut() {
        for (column, style) in styles { *style = columns.get(column).copied().unwrap_or(0); }
    }

    let (scope, namespace) = document_scope(worksheet, "worksheet")?;
    let data = unique_child(worksheet, &scope, &namespace, "sheetData")?.ok_or("protected worksheet has no sheet data")?;
    let XmlNode::Element { children: rows, .. } = data else { return Err("worksheet sheet data is not an element".into()); };
    let data_scope = namespace_scope(&scope, data);
    let mut matched_rows = BTreeSet::new();
    for row in positioned_worksheet_children(rows, &data_scope, &namespace, WorksheetAxis::Rows) {
        let row = row?;
        let Some(styles) = requested.get_mut(&row.position) else { continue; };
        if !matched_rows.insert(row.position) { return Err("protected worksheet row is ambiguous".into()); }
        if attribute_value(row.node, &row.scope, &[""], "customFormat")?
            .is_some_and(|value| matches!(value.trim(), "1" | "true"))
        {
            let style = attribute_value(row.node, &row.scope, &[""], "s")?.unwrap_or("0").trim().parse::<usize>()
                .map_err(|_| "invalid protected worksheet row style")?;
            for current in styles.values_mut() { *current = style; }
        }
        let XmlNode::Element { children, .. } = row.node else { return Err("protected worksheet row is not an element".into()); };
        let mut matched_columns = BTreeSet::new();
        for cell in positioned_worksheet_children(children, &row.scope, &namespace, WorksheetAxis::Columns(row.position)) {
            let cell = cell?;
            let Some(current) = styles.get_mut(&cell.position) else { continue; };
            if !matched_columns.insert(cell.position) { return Err("protected worksheet cell is ambiguous".into()); }
            if let Some(style) = attribute_value(cell.node, &cell.scope, &[""], "s")? {
                *current = style.trim().parse::<usize>().map_err(|_| "invalid protected worksheet cell style")?;
            }
        }
    }

    Ok(requested.into_iter().find_map(|(row, styles)| styles.into_iter()
        .find_map(|(column, style)| (!unlocked.contains(&style)).then_some((row, column)))))
}

fn unlocked_styles(styles: &XmlNode) -> Result<BTreeSet<usize>, String> {
    let (scope, namespace) = document_scope(styles, "styleSheet")?;
    let Some(cells) = unique_child(styles, &scope, &namespace, "cellXfs")? else { return Ok(BTreeSet::new()); };
    let cell_scope = namespace_scope(&scope, cells);
    let mut unlocked = BTreeSet::new();
    for (index, xf) in child_elements(cells, &cell_scope, &namespace, "xf")?.into_iter().enumerate() {
        boolean(xf, "applyProtection")?;
        let xf_scope = namespace_scope(&cell_scope, xf);
        if let Some(protection) = unique_child(xf, &xf_scope, &namespace, "protection")? {
            if boolean(protection, "locked")? == Some(false) { unlocked.insert(index); }
        }
    }
    Ok(unlocked)
}
