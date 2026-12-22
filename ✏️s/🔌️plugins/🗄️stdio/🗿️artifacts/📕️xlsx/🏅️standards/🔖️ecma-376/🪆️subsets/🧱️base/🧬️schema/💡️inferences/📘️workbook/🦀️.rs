//! 📘️ Logical SpreadsheetML workbook projection from authoritative XML parts.

use crate::standards::v_ecma_376::subsets::base::schema::{refusal::XlsxError, vocabulary::*};
use crate::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxCell, XlsxCellValue, XlsxSheet, XlsxWorkbook};
use crate::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use crate::standards::v_ecma_376::subsets::base::schema::shared_formula::{expand_shared_formula, SharedMaster};
use semio_s_artifact_stdio_xml::schema::snapshot::{XmlDocument, XmlNode};
use std::collections::HashMap;

/// 📋️ Shared-formula masters keyed by group index (`si`).
pub type SharedFormulas = HashMap<String, SharedMaster>;
use semio_s_artifact_stdio_zip::opc::{self, REL_TYPE_OFFICE_DOCUMENT};

//#region 🔖️SharedStringsXml
const SPREADSHEETML_NAMESPACES: [&str; 2] = [SML_NS, SML_NS_STRICT];
const OFFICE_RELATIONSHIP_NAMESPACES: [&str; 2] = [R_NS, R_NS_STRICT];

fn spreadsheet_root<'a>(doc: &'a XmlDocument, part: &str, local: &str) -> Result<(&'a XmlNode, Vec<(String, String)>, String), XlsxError> {
    let bad = |detail: String| XlsxError::Xml { part: part.into(), detail };
    let root = doc.root.as_ref().ok_or_else(|| bad("empty document".into()))?;
    let scope = namespace_scope(&[], root);
    if !element_matches(root, &scope, &SPREADSHEETML_NAMESPACES, local).map_err(&bad)? {
        let actual = match root {
            XmlNode::Element { name, .. } => expanded_element_name(name, &scope).map_err(&bad)?.1,
            _ => return Err(bad("root is not an element".into())),
        };
        return Err(bad(format!("expected SpreadsheetML <{local}>, got <{actual}>")));
    }
    let XmlNode::Element { name, .. } = root else { unreachable!() };
    let namespace = expanded_element_name(name, &scope).map_err(&bad)?.0;
    Ok((root, scope, namespace))
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn shared_strings_from_xml(doc: &XmlDocument, part: &str, collect: bool) -> Result<(Vec<String>, usize), XlsxError> {
    let bad = |detail: String| XlsxError::Xml { part: part.into(), detail };
    let (root, root_scope, namespace) = spreadsheet_root(doc, part, "sst")?;
    let XmlNode::Element { children, .. } = root else { unreachable!() };
    let (mut out, mut count) = (Vec::new(), 0);
    for si in children {
        let scope = namespace_scope(&root_scope, si);
        if element_matches(si, &scope, &[namespace.as_str()], "si").map_err(&bad)? {
            if collect { out.push(rich_string_text(si, &root_scope, &namespace).map_err(&bad)?); }
            else { validate_rich_string(si, &root_scope, &namespace).map_err(&bad)?; }
            count += 1;
        }
    }
    Ok((out, count))
}
//#endregion 🔖️SharedStringsXml

//#region 🔖️WorkbookXml
struct SheetRef {
    name: String,
    r_id: String,
}

/// 📅 Projects the workbook date epoch, retaining unknown authored values.
pub fn project_date_1904(snapshot: &XlsxSnapshot) -> Result<Option<bool>, XlsxError> {
    let path = snapshot.workbook_part_path().ok_or(XlsxError::MissingWorkbookRelationship)?;
    let document = &snapshot.xml_part(&path).ok_or_else(|| XlsxError::MissingPart(path.clone()))?.document;
    let bad = |detail: String| XlsxError::Xml { part: path.clone(), detail };
    let (root, root_scope, namespace) = spreadsheet_root(document, &path, "workbook")?;
    let XmlNode::Element { children, .. } = root else { unreachable!() };
    let mut result = None;
    for child in children {
        let scope = namespace_scope(&root_scope, child);
        if !element_matches(child, &scope, &[namespace.as_str()], "workbookPr").map_err(&bad)? { continue; }
        if result.is_some() { return Err(bad("duplicate workbookPr".into())); }
        let flag = attribute_value(child, &scope, &[""], "date1904").map_err(&bad)?;
        result = Some(match flag { None | Some("0" | "false") => Some(false), Some("1" | "true") => Some(true), Some(_) => None });
    }
    Ok(result.unwrap_or(Some(false)))
}

/// 📅 Converts a workbook serial day using its declared date system.
pub fn xlsx_date_from_serial(day: u64, date_1904: bool) -> Option<(u32, u32, u32)> {
    if !date_1904 {
        match day {
            0 => return Some((1900, 1, 0)),
            60 => return Some((1900, 2, 29)),
            _ => {}
        }
    }
    let origin = if date_1904 { 1904 } else { 1900 };
    let elapsed = if date_1904 { day } else { day.checked_sub(if day > 60 { 2 } else { 1 })? };
    let year_start = |year: u32| {
        let prior = u64::from(year - 1);
        365 * prior + prior / 4 - prior / 100 + prior / 400
    };
    let absolute = year_start(origin).checked_add(elapsed)?;
    if absolute >= year_start(10_000) { return None; }
    let (mut year, mut next_year) = (origin, 10_000);
    while next_year - year > 1 {
        let middle = year + (next_year - year) / 2;
        if year_start(middle) <= absolute { year = middle; } else { next_year = middle; }
    }
    let mut days = absolute - year_start(year);
    let leap = year_start(year + 1) - year_start(year) == 366;
    let months = [31, if leap { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    for (month, length) in months.into_iter().enumerate() {
        if days < length { return Some((year, month as u32 + 1, days as u32 + 1)); }
        days -= length;
    }
    None
}

/// 🏷️ One workbook or worksheet scoped defined name and its formula text.
#[derive(Clone, Debug, PartialEq)]
pub struct XlsxDefinedName {
    pub name: String,
    pub local_sheet: Option<usize>,
    pub expression: String,
}

/// 🏷️ Projects defined names from the canonical workbook part without changing its XML.
pub fn project_defined_names(snapshot: &XlsxSnapshot) -> Result<Vec<XlsxDefinedName>, XlsxError> {
    let path = snapshot.opc.resolve_relationship("", REL_TYPE_OFFICE_DOCUMENT).or_else(|| snapshot.opc.resolve_relationship("", REL_TYPE_OFFICE_DOCUMENT_STRICT)).ok_or(XlsxError::MissingWorkbookRelationship)?;
    let document = &snapshot.xml_part(&path).ok_or_else(|| XlsxError::MissingPart(path.clone()))?.document;
    let bad = |detail: String| XlsxError::Xml { part: path.clone(), detail };
    let (root, root_scope, namespace) = spreadsheet_root(document, &path, "workbook")?;
    let XmlNode::Element { children, .. } = root else { unreachable!() };
    let mut names = Vec::new();
    for group in children {
        let scope = namespace_scope(&root_scope, group);
        if !element_matches(group, &scope, &[namespace.as_str()], "definedNames").map_err(&bad)? { continue }
        let XmlNode::Element { children, .. } = group else { unreachable!() };
        for node in children {
            let scope = namespace_scope(&scope, node);
            if !element_matches(node, &scope, &[namespace.as_str()], "definedName").map_err(&bad)? { continue }
            let name = attribute_value(node, &scope, &[""], "name").map_err(&bad)?.ok_or_else(|| bad("defined name is missing its name".into()))?.to_string();
            let local_sheet = attribute_value(node, &scope, &[""], "localSheetId").map_err(&bad)?.map(|value| value.parse::<usize>().map_err(|_| bad("invalid localSheetId".into()))).transpose()?;
            let XmlNode::Element { children, .. } = node else { unreachable!() };
            let expression = children.iter().filter_map(|child| match child { XmlNode::Text { text } | XmlNode::CData { text } => Some(text.as_str()), _ => None }).collect();
            names.push(XlsxDefinedName { name, local_sheet, expression });
        }
    }
    Ok(names)
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn workbook_sheets_from_xml(doc: &XmlDocument, part: &str) -> Result<Vec<SheetRef>, XlsxError> {
    let bad = |detail: String| XlsxError::Xml { part: part.into(), detail };
    let (root, root_scope, namespace) = spreadsheet_root(doc, part, "workbook")?;
    let XmlNode::Element { children, .. } = root else { unreachable!() };
    let mut sheets_match = None;
    for child in children {
        let scope = namespace_scope(&root_scope, child);
        if element_matches(child, &scope, &[namespace.as_str()], "sheets").map_err(&bad)? {
            let XmlNode::Element { children, .. } = child else { unreachable!() };
            sheets_match = Some((children, scope));
            break;
        }
    }
    let (sheets_el, sheets_scope) = sheets_match.ok_or_else(|| bad("missing SpreadsheetML <sheets>".into()))?;
    let mut out = Vec::new();
    for s in sheets_el {
        let scope = namespace_scope(&sheets_scope, s);
        if !element_matches(s, &scope, &[namespace.as_str()], "sheet").map_err(&bad)? {
            continue;
        }
        let sheet_name = attribute_value(s, &scope, &[""], "name").map_err(&bad)?.ok_or_else(|| bad("<sheet> missing unprefixed name".into()))?.to_string();
        let r_id = attribute_value(s, &scope, &OFFICE_RELATIONSHIP_NAMESPACES, "id").map_err(&bad)?.ok_or_else(|| bad("<sheet> missing namespaced relationship id".into()))?.to_string();
        out.push(SheetRef { name: sheet_name, r_id });
    }
    Ok(out)
}
//#endregion 🔖️WorkbookXml

//#region 🔖️WorksheetXml
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn child_text(children: &[XmlNode], parent_scope: &[(String, String)], namespace: &str, local: &str) -> Result<Option<String>, String> {
    for child in children {
        let scope = namespace_scope(parent_scope, child);
        if element_matches(child, &scope, &[namespace], local)? {
            let XmlNode::Element { children, .. } = child else { unreachable!() };
            let mut text = String::new();
            for node in children {
                if let XmlNode::Text { text: value } | XmlNode::CData { text: value } = node {
                    text.push_str(value);
                }
            }
            return Ok(Some(text));
        }
    }
    Ok(None)
}

/// 🔎️ Resolves a non-formula `<c>`'s value/cached-value given its `t` attribute (`None` =
/// numeric default). `t="s"` is bounds-checked against `sst_len` (an out-of-range index is a hard
/// `Malformed` error, never a silently-empty cell) but NOT resolved to text here — the caller
/// keeps the index (see the module doc comment). `t="e"`/non-formula `t="str"` normalize to
/// `InlineString` (a documented normalization: this union has no dedicated error/formula-string
/// variant for a BARE cell — see `Formula.cached`, which IS typed, for the formula case).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn extract_typed_value(children: &[XmlNode], cell_scope: &[(String, String)], namespace: &str, t: Option<&str>, sst_len: usize, part: &str) -> Result<XlsxCellValue, XlsxError> {
    let child_text = |local| child_text(children, cell_scope, namespace, local).map_err(|detail| XlsxError::Xml { part: part.into(), detail });
    match t {
        Some("s") => {
            let v = child_text("v")?.ok_or_else(|| XlsxError::Xml { part: part.into(), detail: "t=\"s\" cell missing <v>".into() })?;
            let idx: usize = v.trim().parse().map_err(|_| XlsxError::Malformed(format!("cell in {part}: shared-string index {v:?} is not an integer")))?;
            if idx >= sst_len {
                return Err(XlsxError::Malformed(format!("cell in {part}: shared-string index {idx} out of range ({sst_len} entries)")));
            }
            Ok(XlsxCellValue::SharedString(idx))
        }
        Some("str") => Ok(XlsxCellValue::InlineString(decode_cell_text(&child_text("v")?.unwrap_or_default()).into_owned())),
        Some("inlineStr") => {
            let mut text = String::new();
            for child in children {
                let scope = namespace_scope(cell_scope, child);
                if element_matches(child, &scope, &[namespace], "is").map_err(|detail| XlsxError::Xml { part: part.into(), detail })? {
                    text = rich_string_text(child, cell_scope, namespace).map_err(|detail| XlsxError::Xml { part: part.into(), detail })?;
                    break;
                }
            }
            Ok(XlsxCellValue::InlineString(text))
        }
        Some("b") => {
            let v = child_text("v")?.unwrap_or_default();
            Ok(XlsxCellValue::Boolean(v.trim() == "1" || v.trim().eq_ignore_ascii_case("true")))
        }
        Some("e") => Ok(XlsxCellValue::Error(child_text("v")?.unwrap_or_default())),
        None | Some("n") => match child_text("v")? {
            Some(v) if v.is_empty() => Ok(XlsxCellValue::Empty),
            Some(v) => v.trim().parse::<f64>().map(XlsxCellValue::Number).map_err(|_| XlsxError::Malformed(format!("cell in {part}: invalid numeric value {v:?}"))),
            None => Ok(XlsxCellValue::Empty),
        },
        Some(_) => Ok(XlsxCellValue::InlineString(child_text("v")?.unwrap_or_default())),
    }
}

/// 🧭️ One worksheet cell element with its document path and logical coordinates (1-based row, 0-based column).
pub struct WorksheetCellRef<'a> {
    pub path: Vec<usize>,
    pub row: u32,
    pub col: u32,
    pub node: &'a XmlNode,
    pub scope: Vec<(String, String)>,
    pub namespace: String,
}

/// 🧭️ Every cell of the worksheet whose root element is `root`, in document order.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn worksheet_cell_refs(root: &XmlNode) -> Result<Vec<WorksheetCellRef<'_>>, String> {
    let mut cells = Vec::new();
    visit_worksheet_cells(root, std::convert::identity, |_| true, |path, row, cell, namespace| {
        cells.push(WorksheetCellRef { path: path.into(), row, col: cell.position, node: cell.node, scope: cell.scope, namespace: namespace.into() });
        Ok(())
    })?;
    Ok(cells)
}

/// 🔎️ The `<f>` element of a cell and its `t`/`si` attributes.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn formula_element<'a>(children: &'a [XmlNode], cell_scope: &[(String, String)], namespace: &str) -> Result<Option<(&'a XmlNode, Vec<(String, String)>)>, String> {
    for child in children {
        let scope = namespace_scope(cell_scope, child);
        if element_matches(child, &scope, &[namespace], "f")? {
            return Ok(Some((child, scope)));
        }
    }
    Ok(None)
}

/// 🔖️ The shared-formula group index a `<f t="shared" si>` element belongs to; `None` for every other formula.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn shared_formula_index(children: &[XmlNode], cell_scope: &[(String, String)], namespace: &str) -> Result<Option<String>, String> { shared_formula_index_ref(children, cell_scope, namespace).map(|index| index.map(str::to_owned)) }
fn shared_formula_index_ref<'a>(children: &'a [XmlNode], cell_scope: &[(String, String)], namespace: &str) -> Result<Option<&'a str>, String> {
    let Some((node, scope)) = formula_element(children, cell_scope, namespace)? else { return Ok(None) };
    if attribute_value(node, &scope, &[""], "t")? != Some("shared") { return Ok(None); }
    attribute_value(node, &scope, &[""], "si")
}

/// 📋️ The master of every shared-formula group of `cells`, keyed by its `si`: the cell of that group that spells the formula text.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn shared_formula_masters(cells: &[WorksheetCellRef<'_>]) -> Result<SharedFormulas, String> {
    let mut masters = SharedFormulas::new();
    for cell in cells { record_shared_master(&mut masters, cell.node, &cell.scope, &cell.namespace, (cell.row, cell.col))?; }
    Ok(masters)
}

fn record_shared_master(masters: &mut SharedFormulas, node: &XmlNode, scope: &[(String, String)], namespace: &str, (row, col): (u32, u32)) -> Result<(), String> {
    let XmlNode::Element { children, .. } = node else { return Ok(()) };
    if let Some(index) = shared_formula_index_ref(children, scope, namespace)? {
        let expr = child_text(children, scope, namespace, "f")?.unwrap_or_default();
        if !expr.is_empty() { masters.entry(index.to_owned()).or_insert(SharedMaster { expr, row, col }); }
    }
    Ok(())
}

/// 🔎️ Resolves one `<c>` element's full value — a `<f>` child present makes this a `Formula`
/// cell (ECMA-376 §18.3.1.40); its `cached` is the SAME `<v>`/`t` pair, re-typed by
/// `extract_typed_value`. An explicit empty string value is a calculated cache. A dependent shared-formula
/// cell (`<f t="shared" si/>` without text) spells its master's formula translated to `position`
/// (an orphan or an unknown position keeps the empty text).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn extract_cell_value(children: &[XmlNode], cell_scope: &[(String, String)], namespace: &str, t: Option<&str>, sst_len: usize, part: &str, shared: &SharedFormulas, position: Option<(u32, u32)>) -> Result<XlsxCellValue, XlsxError> {
    let bad = |detail| XlsxError::Xml { part: part.into(), detail };
    if let Some(mut expr) = child_text(children, cell_scope, namespace, "f").map_err(bad)? {
        if expr.is_empty() {
            let master = shared_formula_index_ref(children, cell_scope, namespace).map_err(bad)?.and_then(|index| shared.get(index));
            if let (Some(master), Some((row, col))) = (master, position) {
                expr = expand_shared_formula(master, row, col);
            }
        }
        let cached = if child_text(children, cell_scope, namespace, "v").map_err(bad)?.is_some_and(|text| !text.is_empty() || t == Some("str")) { Some(Box::new(extract_typed_value(children, cell_scope, namespace, t, sst_len, part)?)) } else { None };
        return Ok(XlsxCellValue::Formula { expr, cached });
    }
    extract_typed_value(children, cell_scope, namespace, t, sst_len, part)
}

/// 🌳 Projects sparse cells from explicit and ordinal SpreadsheetML references.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn worksheet_cells_from_xml(doc: &XmlDocument, sst_len: usize, part: &str, collect: bool) -> Result<Vec<XlsxCell>, XlsxError> {
    let bad = |detail: String| XlsxError::Xml { part: part.into(), detail };
    let (root, _, _) = spreadsheet_root(doc, part, "worksheet")?;
    let mut masters = SharedFormulas::new();
    let mut master_result = Ok(());
    let mut value_result = Ok(());
    let mut count = 0;
    let found = visit_worksheet_cells(root, &bad, |_| true, |_, row, cell, namespace| {
        count += 1;
        if master_result.is_ok() && collect {
            master_result = record_shared_master(&mut masters, cell.node, &cell.scope, namespace, (row, cell.position));
        } else if master_result.is_ok() {
            let XmlNode::Element { children, .. } = cell.node else { unreachable!() };
            master_result = shared_formula_index_ref(children, &cell.scope, namespace).map(|_| ());
            if master_result.is_ok() && value_result.is_ok() {
                value_result = worksheet_cell_value(&cell, namespace, sst_len, part, &masters, None).map(|_| ());
            }
        }
        Ok(())
    })?;
    if !found { return Err(bad("missing SpreadsheetML <sheetData>".into())); }
    master_result.map_err(&bad)?;
    value_result?;
    if !collect { return Ok(Vec::new()); }
    let mut cells = Vec::with_capacity(count);
    visit_projected_cells(root, part, sst_len, &masters, |_| true, |_, _| true, false, |cell, _| cells.push(cell))?;
    Ok(cells)
}

fn visit_projected_cells(root: &XmlNode, part: &str, sst_len: usize, masters: &SharedFormulas, rows: impl FnMut(u32) -> bool, mut selects: impl FnMut(u32, u32) -> bool, unique: bool, mut visit: impl FnMut(XlsxCell, [usize; 3])) -> Result<(), XlsxError> {
    let mut selected = std::collections::HashSet::new();
    visit_worksheet_cells(root, |detail| XlsxError::Xml { part: part.into(), detail }, rows, |path, row, cell, namespace| {
        if selects(row, cell.position) && (!unique || selected.insert((row, cell.position))) {
            let value = worksheet_cell_value(&cell, namespace, sst_len, part, masters, Some((row, cell.position)))?;
            visit(XlsxCell { row, col: cell.position, value }, path);
        }
        Ok(())
    }).map(|_| ())
}

fn worksheet_cell_value(cell: &PositionedWorksheetChild<'_>, namespace: &str, sst_len: usize, part: &str, masters: &SharedFormulas, position: Option<(u32, u32)>) -> Result<XlsxCellValue, XlsxError> {
    let XmlNode::Element { children, .. } = cell.node else { unreachable!() };
    let t = attribute_value(cell.node, &cell.scope, &[""], "t").map_err(|detail| XlsxError::Xml { part: part.into(), detail })?;
    extract_cell_value(children, &cell.scope, namespace, t, sst_len, part, masters, position)
}

//#endregion 🔖️WorksheetXml

//#region 🔖️Codec
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn project_snapshot_workbook(snapshot: &XlsxSnapshot) -> Result<XlsxWorkbook, XlsxError> { workbook_from_snapshot(snapshot, true) }

/// 🗂️ Reads worksheet relationship IDs and names in workbook order directly from the workbook part.
pub fn project_worksheet_index(snapshot: &XlsxSnapshot) -> Result<Vec<(String, String)>, XlsxError> {
    let path = snapshot.workbook_part_path().ok_or(XlsxError::MissingWorkbookRelationship)?;
    let document = &snapshot.xml_part(&path).ok_or_else(|| XlsxError::MissingPart(path.clone()))?.document;
    Ok(workbook_sheets_from_xml(document, &path)?.into_iter().map(|sheet| (sheet.r_id, sheet.name)).collect())
}

/// 🪟️ Worksheet metadata and formula masters used to project a bounded viewport.
pub struct PreparedWorksheet<'a> {
    root: &'a XmlNode,
    path: String,
    pub name: String,
    pub shared_strings: Vec<String>,
    masters: SharedFormulas,
    max_row: u32,
    columns_used: u32,
}

impl PreparedWorksheet<'_> {
    /// 📐️ Last used row and column, both zero for a worksheet without cells.
    pub fn used_extent(&self) -> (u32, u32) {
        (self.max_row, self.columns_used.saturating_sub(1))
    }

    /// 📏️ The used row and column coordinates, including an optional vacant edge.
    pub fn extent(&self) -> (usize, usize) {
        let rows = (self.max_row as usize + 1).min(XLSX_MAX_ROW as usize);
        let columns = (self.columns_used as usize + 1).min(XLSX_MAX_COLUMN as usize + 1);
        (rows, columns)
    }

    /// 📊️ Projects only cells inside zero-based row and column ranges.
    pub fn project_window(&self, rows: std::ops::Range<usize>, columns: std::ops::Range<usize>) -> Result<Vec<XlsxCell>, XlsxError> {
        let mut cells = Vec::new();
        self.visit_window(rows, columns, |cell, _| cells.push(cell))?;
        Ok(cells)
    }

    /// 🧷️ Borrows the selected source identity for address authority checks.
    pub fn source(&self) -> (&str, &XmlNode) { (&self.path, self.root) }
    /// 🪟️ Streams each first-physical cell and its structural source into the caller's window.
    pub fn visit_window(&self, rows: std::ops::Range<usize>, columns: std::ops::Range<usize>, visit: impl FnMut(XlsxCell, [usize; 3])) -> Result<(), XlsxError> {
        if rows.is_empty() || columns.is_empty() { return Ok(()); }
        visit_projected_cells(self.root, &self.path, self.shared_strings.len(), &self.masters, |row| row > 0 && rows.contains(&((row - 1) as usize)), |_, column| columns.contains(&(column as usize)), true, visit)
    }

    /// 🎯️ Projects selected cells, skipping cell traversal for rejected one-based rows.
    pub fn project_matching(&self, rows: impl FnMut(u32) -> bool, selects: impl FnMut(u32, u32) -> bool) -> Result<Vec<XlsxCell>, XlsxError> {
        let mut cells = Vec::new();
        visit_projected_cells(self.root, &self.path, self.shared_strings.len(), &self.masters, rows, selects, true, |cell, _| cells.push(cell))?;
        Ok(cells)
    }
}

/// 🧭️ Resolves one worksheet and collects its extent and shared-formula masters.
pub fn prepare_selected_worksheet<'a>(snapshot: &'a XlsxSnapshot, relationship_id: &str) -> Result<PreparedWorksheet<'a>, XlsxError> {
    let workbook_path = snapshot.workbook_part_path().ok_or(XlsxError::MissingWorkbookRelationship)?;
    let workbook_xml = &snapshot.xml_part(&workbook_path).ok_or_else(|| XlsxError::MissingPart(workbook_path.clone()))?.document;
    let sheet = workbook_sheets_from_xml(workbook_xml, &workbook_path)?.into_iter().find(|sheet| sheet.r_id == relationship_id)
        .ok_or_else(|| XlsxError::Malformed(format!("unknown worksheet relationship id {relationship_id}")))?;
    let relationships = snapshot.opc.relationships_for(&workbook_path);
    let shared_strings = match relationships.iter().find(|rel| rel.rel_type == REL_TYPE_SHARED_STRINGS || rel.rel_type == REL_TYPE_SHARED_STRINGS_STRICT) {
        Some(rel) => {
            let path = opc::resolve_relationship_target(&workbook_path, &rel.target);
            let document = &snapshot.xml_part(&path).ok_or_else(|| XlsxError::MissingPart(path.clone()))?.document;
            shared_strings_from_xml(document, &path, true)?.0
        }
        None => Vec::new(),
    };
    let relationship = relationships.iter().find(|rel| rel.id == sheet.r_id).ok_or_else(|| XlsxError::Malformed(format!("sheet {:?} references unknown relationship id {}", sheet.name, sheet.r_id)))?;
    let path = opc::resolve_relationship_target(&workbook_path, &relationship.target);
    let document = &snapshot.xml_part(&path).ok_or_else(|| XlsxError::MissingPart(path.clone()))?.document;
    let (root, _, _) = spreadsheet_root(document, &path, "worksheet")?;
    let bad = |detail: String| XlsxError::Xml { part: path.clone(), detail };
    let mut masters = SharedFormulas::new();
    let mut value_result = Ok(());
    let mut max_row = 0;
    let mut columns_used = 0;
    let found = visit_worksheet_cells(root, &bad, |_| true, |_, row, cell, namespace| {
        max_row = max_row.max(row);
        columns_used = columns_used.max(cell.position + 1);
        record_shared_master(&mut masters, cell.node, &cell.scope, namespace, (row, cell.position)).map_err(&bad)?;
        if value_result.is_ok() { value_result = worksheet_cell_value(&cell, namespace, shared_strings.len(), &path, &masters, None).map(|_| ()); }
        Ok(())
    })?;
    if !found { return Err(bad("missing SpreadsheetML <sheetData>".into())); }
    value_result?;
    Ok(PreparedWorksheet { root, path, name: sheet.name, shared_strings, masters, max_row, columns_used })
}

/// 🔬️ Runs workbook interpretation and validation without retaining worksheet cells.
pub(crate) fn workbook_from_snapshot(snapshot: &XlsxSnapshot, collect: bool) -> Result<XlsxWorkbook, XlsxError> {
    let workbook_path = snapshot.opc.resolve_relationship("", REL_TYPE_OFFICE_DOCUMENT).or_else(|| snapshot.opc.resolve_relationship("", REL_TYPE_OFFICE_DOCUMENT_STRICT)).ok_or(XlsxError::MissingWorkbookRelationship)?;
    let workbook_xml = &snapshot.xml_part(&workbook_path).ok_or_else(|| XlsxError::MissingPart(workbook_path.clone()))?.document;
    let sheet_refs = workbook_sheets_from_xml(workbook_xml, &workbook_path)?;

    let workbook_rels = snapshot.opc.relationships_for(&workbook_path);
    let (shared_strings, sst_len) = match workbook_rels.iter().find(|r| r.rel_type == REL_TYPE_SHARED_STRINGS || r.rel_type == REL_TYPE_SHARED_STRINGS_STRICT) {
        Some(rel) => {
            let path = opc::resolve_relationship_target(&workbook_path, &rel.target);
            let doc = &snapshot.xml_part(&path).ok_or_else(|| XlsxError::MissingPart(path.clone()))?.document;
            shared_strings_from_xml(doc, &path, collect)?
        }
        None => (Vec::new(), 0),
    };

    let mut sheets = Vec::with_capacity(if collect { sheet_refs.len() } else { 0 });
    for sheet_ref in &sheet_refs {
        let rel = workbook_rels.iter().find(|r| r.id == sheet_ref.r_id).ok_or_else(|| XlsxError::Malformed(format!("sheet {:?} references unknown relationship id {}", sheet_ref.name, sheet_ref.r_id)))?;
        let path = opc::resolve_relationship_target(&workbook_path, &rel.target);
        let doc = &snapshot.xml_part(&path).ok_or_else(|| XlsxError::MissingPart(path.clone()))?.document;
        let cells = worksheet_cells_from_xml(doc, sst_len, &path, collect)?;
        if collect { sheets.push(XlsxSheet { name: sheet_ref.name.clone(), cells }); }
    }

    let date_1904 = project_date_1904(snapshot)?.ok_or_else(|| XlsxError::Malformed("invalid workbook date system".into()))?;
    Ok(XlsxWorkbook { date_1904, sheets, shared_strings })
}

