//! 📘️ Logical SpreadsheetML workbook projection from authoritative XML parts.

use crate::standards::v_ecma_376::subsets::base::schema::{refusal::XlsxError, vocabulary::*};
use crate::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxCell, XlsxCellValue, XlsxSheet, XlsxWorkbook};
use crate::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use crate::standards::v_ecma_376::subsets::base::schema::shared_formula::{expand_shared_formula, SharedMaster};
use semio_s_artifact_stdio_xml::schema::snapshot::{XmlDocument, XmlNode};
use std::{borrow::Cow, collections::HashMap, ops::{ControlFlow, Range}};

/// 📋️ Shared-formula masters keyed by group index (`si`).
pub type SharedFormulas = HashMap<String, SharedMaster>;
use semio_s_artifact_stdio_zip::opc::{self, REL_TYPE_OFFICE_DOCUMENT};

#[path = "active-tab.rs"]
mod active_tab;
#[path = "subtotal-rows.rs"]
mod subtotal_rows;
pub use subtotal_rows::{project_subtotal_rows, SubtotalRowVisibility, SubtotalRows};
#[path = "hidden-axis.rs"]
mod hidden_axis;
pub use hidden_axis::{worksheet_visibility, VisibilityInterval, WorksheetVisibility};
#[path = "bands.rs"]
mod bands;
pub use bands::{WorksheetAxisBands, WorksheetBandPlan};
#[path = "worksheet-names.rs"]
mod worksheet_names;
pub use worksheet_names::{WorksheetNameError, validate_worksheet_name};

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
        let scope = namespace_scope_for(&root_scope, si);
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
    state: Option<String>,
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
        let scope = namespace_scope_for(&root_scope, child);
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
        let scope = namespace_scope_for(&root_scope, group);
        if !element_matches(group, &scope, &[namespace.as_str()], "definedNames").map_err(&bad)? { continue }
        let XmlNode::Element { children, .. } = group else { unreachable!() };
        for node in children {
            let scope = namespace_scope_for(&scope, node);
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
        let scope = namespace_scope_for(&root_scope, child);
        if element_matches(child, &scope, &[namespace.as_str()], "sheets").map_err(&bad)? {
            let XmlNode::Element { children, .. } = child else { unreachable!() };
            sheets_match = Some((children, scope));
            break;
        }
    }
    let (sheets_el, sheets_scope) = sheets_match.ok_or_else(|| bad("missing SpreadsheetML <sheets>".into()))?;
    let mut out = Vec::new();
    for s in sheets_el {
        let scope = namespace_scope_for(&sheets_scope, s);
        if !element_matches(s, &scope, &[namespace.as_str()], "sheet").map_err(&bad)? {
            continue;
        }
        let sheet_name = attribute_value(s, &scope, &[""], "name").map_err(&bad)?.ok_or_else(|| bad("<sheet> missing unprefixed name".into()))?.to_string();
        let r_id = attribute_value(s, &scope, &OFFICE_RELATIONSHIP_NAMESPACES, "id").map_err(&bad)?.ok_or_else(|| bad("<sheet> missing namespaced relationship id".into()))?.to_string();
        let state = attribute_value(s, &scope, &[""], "state").map_err(&bad)?.map(str::to_owned);
        out.push(SheetRef { name: sheet_name, r_id, state });
    }
    Ok(out)
}
//#endregion 🔖️WorkbookXml

//#region 🔖️WorksheetXml
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn child_text<'a>(children: &'a [XmlNode], parent_scope: &[(String, String)], namespace: &str, local: &str) -> Result<Option<Cow<'a, str>>, String> {
    for child in children {
        let scope = namespace_scope_for(parent_scope, child);
        if element_matches(child, &scope, &[namespace], local)? {
            return Ok(Some(element_text(child)));
        }
    }
    Ok(None)
}

fn element_text(node: &XmlNode) -> Cow<'_, str> {
    let XmlNode::Element { children, .. } = node else { unreachable!() };
    let mut fragments = children.iter().filter_map(|child| match child {
        XmlNode::Text { text } | XmlNode::CData { text } => Some(text.as_str()),
        _ => None,
    });
    let first = fragments.next().unwrap_or_default();
    let Some(second) = fragments.next() else { return Cow::Borrowed(first); };
    let mut joined = String::with_capacity(first.len() + second.len());
    joined.push_str(first);
    joined.push_str(second);
    joined.extend(fragments);
    Cow::Owned(joined)
}

/// 🔎️ Resolves a non-formula `<c>`'s value/cached-value given its `t` attribute (`None` =
/// numeric default). `t="s"` is bounds-checked against `sst_len` (an out-of-range index is a hard
/// `Malformed` error, never a silently-empty cell) but NOT resolved to text here — the caller
/// keeps the index (see the module doc comment). `t="e"`/non-formula `t="str"` normalize to
/// `InlineString` (a documented normalization: this union has no dedicated error/formula-string
/// variant for a BARE cell — see `Formula.cached`, which IS typed, for the formula case).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn read_typed_value<'a, const PROJECT: bool>(children: &[XmlNode], cell_scope: &[(String, String)], namespace: &str, t: Option<&str>, sst_len: usize, part: &str, value: impl FnOnce() -> Result<Option<Cow<'a, str>>, XlsxError>) -> Result<Option<XlsxCellValue>, XlsxError> {
    match t {
        Some("s") => {
            let v = value()?.ok_or_else(|| XlsxError::Xml { part: part.into(), detail: "t=\"s\" cell missing <v>".into() })?;
            let idx: usize = v.trim().parse().map_err(|_| XlsxError::Malformed(format!("cell in {part}: shared-string index {v:?} is not an integer")))?;
            if idx >= sst_len {
                return Err(XlsxError::Malformed(format!("cell in {part}: shared-string index {idx} out of range ({sst_len} entries)")));
            }
            Ok(PROJECT.then_some(XlsxCellValue::SharedString(idx)))
        }
        Some("str") => {
            let text = value()?.unwrap_or_default();
            Ok(PROJECT.then(|| {
                let text = match decode_cell_text(&text) {
                    Cow::Borrowed(_) => text.into_owned(),
                    Cow::Owned(decoded) => decoded,
                };
                XlsxCellValue::InlineString(text)
            }))
        }
        Some("inlineStr") => {
            let bad = |detail| XlsxError::Xml { part: part.into(), detail };
            for child in children {
                let scope = namespace_scope_for(cell_scope, child);
                if !element_matches(child, &scope, &[namespace], "is").map_err(bad)? { continue; }
                if PROJECT { return rich_string_text(child, cell_scope, namespace).map(|text| Some(XlsxCellValue::InlineString(text))).map_err(bad); }
                validate_rich_string(child, cell_scope, namespace).map_err(bad)?;
                return Ok(None);
            }
            Ok(PROJECT.then(|| XlsxCellValue::InlineString(String::new())))
        }
        Some("b") => {
            let v = value()?.unwrap_or_default();
            Ok(PROJECT.then(|| XlsxCellValue::Boolean(v.trim() == "1" || v.trim().eq_ignore_ascii_case("true"))))
        }
        None | Some("n") => match value()? {
            Some(v) if !v.is_empty() => v.trim().parse::<f64>().map(|number| PROJECT.then_some(XlsxCellValue::Number(number))).map_err(|_| XlsxError::Malformed(format!("cell in {part}: invalid numeric value {v:?}"))),
            _ => Ok(PROJECT.then_some(XlsxCellValue::Empty)),
        },
        Some(kind) => {
            let text = value()?.unwrap_or_default();
            Ok(PROJECT.then(|| match kind {
                "e" => XlsxCellValue::Error(text.into_owned()),
                "d" => XlsxCellValue::IsoDate(text.into_owned()),
                _ => XlsxCellValue::InlineString(text.into_owned()),
            }))
        }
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
        cells.push(WorksheetCellRef { path: path.into(), row, col: cell.position, node: cell.node, scope: cell.scope.into_owned(), namespace: namespace.into() });
        Ok(())
    })?;
    Ok(cells)
}

/// 🔎️ The `<f>` element of a cell and its `t`/`si` attributes.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn formula_element<'a, 'scope>(children: &'a [XmlNode], cell_scope: &'scope [(String, String)], namespace: &str) -> Result<Option<(&'a XmlNode, std::borrow::Cow<'scope, [(String, String)]>)>, String> {
    for child in children {
        let scope = namespace_scope_for(cell_scope, child);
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
    shared_formula_index_of(node, &scope)
}

fn shared_formula_index_of<'a>(node: &'a XmlNode, scope: &[(String, String)]) -> Result<Option<&'a str>, String> {
    if attribute_value(node, scope, &[""], "t")? != Some("shared") { return Ok(None); }
    attribute_value(node, scope, &[""], "si")
}

/// 📋️ The master of every shared-formula group of `cells`, keyed by its `si`: the cell of that group that spells the formula text.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn shared_formula_masters(cells: &[WorksheetCellRef<'_>]) -> Result<SharedFormulas, String> {
    let mut masters = SharedFormulas::new();
    for cell in cells { record_shared_master(&mut masters, cell.node, &cell.scope, &cell.namespace, (cell.row, cell.col))?; }
    Ok(masters)
}

fn record_shared_master(masters: &mut SharedFormulas, node: &XmlNode, scope: &[(String, String)], namespace: &str, position: (u32, u32)) -> Result<(), String> {
    let XmlNode::Element { children, .. } = node else { return Ok(()) };
    if let Some((formula, scope)) = formula_element(children, scope, namespace)? {
        record_shared_master_element(masters, formula, &scope, position)?;
    }
    Ok(())
}

fn record_shared_master_element(masters: &mut SharedFormulas, formula: &XmlNode, scope: &[(String, String)], (row, col): (u32, u32)) -> Result<(), String> {
    if let Some(index) = shared_formula_index_of(formula, scope)? {
        if !masters.contains_key(index) {
            let expr = element_text(formula);
            if !expr.is_empty() {
                masters.insert(index.to_owned(), SharedMaster { expr: expr.into_owned(), row, col });
            }
        }
    }
    Ok(())
}

fn read_cell_payload<const PROJECT: bool>(children: &[XmlNode], cell_scope: &[(String, String)], namespace: &str, t: Option<&str>, sst_len: usize, part: &str, has_formula: bool) -> Result<Option<XlsxCellValue>, XlsxError> {
    let bad = |detail| XlsxError::Xml { part: part.into(), detail };
    let value = || child_text(children, cell_scope, namespace, "v").map_err(bad);
    if !has_formula { return read_typed_value::<PROJECT>(children, cell_scope, namespace, t, sst_len, part, value); }
    match value()? {
        Some(text) if !text.is_empty() || t == Some("str") => read_typed_value::<PROJECT>(children, cell_scope, namespace, t, sst_len, part, || Ok(Some(text))),
        _ => Ok(None),
    }
}

/// 🔎️ Resolves one `<c>` element's full value — a `<f>` child present makes this a `Formula`
/// cell (ECMA-376 §18.3.1.40); its `cached` is the SAME `<v>`/`t` pair, re-typed by
/// `extract_typed_value`. An explicit empty string value is a calculated cache. A dependent shared-formula
/// cell (`<f t="shared" si/>` without text) spells its master's formula translated to `position`
/// (an orphan or an unknown position keeps the empty text).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn extract_cell_value(children: &[XmlNode], cell_scope: &[(String, String)], namespace: &str, t: Option<&str>, sst_len: usize, part: &str, shared: &SharedFormulas, position: Option<(u32, u32)>) -> Result<XlsxCellValue, XlsxError> {
    let bad = |detail| XlsxError::Xml { part: part.into(), detail };
    let Some((formula, scope)) = formula_element(children, cell_scope, namespace).map_err(bad)? else {
        return read_cell_payload::<true>(children, cell_scope, namespace, t, sst_len, part, false)
            .map(|value| value.expect("projected ordinary worksheet cell"));
    };
    let mut expr = element_text(formula);
    if expr.is_empty() {
        let master = shared_formula_index_of(formula, &scope).map_err(bad)?.and_then(|index| shared.get(index));
        if let Some((master, (row, col))) = master.zip(position) {
            expr = Cow::Owned(expand_shared_formula(master, row, col));
        }
    }
    let cached = read_cell_payload::<true>(children, cell_scope, namespace, t, sst_len, part, true)?.map(Box::new);
    Ok(XlsxCellValue::Formula { expr: expr.into_owned(), cached })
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
            match formula_element(children, &cell.scope, namespace).and_then(|formula| {
                if let Some((node, scope)) = formula {
                    shared_formula_index_of(node, &scope)?;
                    Ok(true)
                } else { Ok(false) }
            }) {
                Ok(has_formula) if value_result.is_ok() => value_result = validate_worksheet_cell_payload(&cell, namespace, sst_len, part, has_formula),
                Ok(_) => {},
                Err(error) => master_result = Err(error),
            }
        }
        Ok(())
    })?;
    if !found { return Err(bad("missing SpreadsheetML <sheetData>".into())); }
    master_result.map_err(&bad)?;
    value_result?;
    if !collect { return Ok(Vec::new()); }
    let mut cells = Vec::with_capacity(count);
    visit_projected_cells(root, part, sst_len, &masters, (0, None), |_, _| ControlFlow::Continue(true), |_, _| true, false, |cell, _| cells.push(cell))?;
    Ok(cells)
}

fn visit_projected_cells(root: &XmlNode, part: &str, sst_len: usize, masters: &SharedFormulas, start: (usize, Option<u32>), rows: impl FnMut(usize, u32) -> ControlFlow<(), bool>, mut selects: impl FnMut(u32, u32) -> bool, unique: bool, mut visit: impl FnMut(XlsxCell, [usize; 3])) -> Result<(), XlsxError> {
    let mut selected = std::collections::HashSet::new();
    visit_worksheet_cells_from(root, |detail| XlsxError::Xml { part: part.into(), detail }, start, rows, |path, row, cell, namespace| {
        if selects(row, cell.position) && (!unique || selected.insert((row, cell.position))) {
            let value = worksheet_cell_value(&cell, namespace, sst_len, part, masters, Some((row, cell.position)))?;
            visit(XlsxCell { row, col: cell.position, value }, path);
        }
        Ok(())
    }).map(|_| ())
}

fn validate_worksheet_cell_payload(cell: &PositionedWorksheetChild<'_, '_>, namespace: &str, sst_len: usize, part: &str, has_formula: bool) -> Result<(), XlsxError> {
    let XmlNode::Element { children, .. } = cell.node else { unreachable!() };
    let t = attribute_value(cell.node, &cell.scope, &[""], "t").map_err(|detail| XlsxError::Xml { part: part.into(), detail })?;
    read_cell_payload::<false>(children, &cell.scope, namespace, t, sst_len, part, has_formula).map(|_| ())
}

fn worksheet_cell_value(cell: &PositionedWorksheetChild<'_, '_>, namespace: &str, sst_len: usize, part: &str, masters: &SharedFormulas, position: Option<(u32, u32)>) -> Result<XlsxCellValue, XlsxError> {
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

fn worksheet_is_visible(state: Option<&str>, path: &str) -> Result<bool, XlsxError> {
    match state {
        None | Some("visible") => Ok(true),
        Some("hidden" | "veryHidden") => Ok(false),
        Some(_) => Err(XlsxError::Xml { part: path.into(), detail: "invalid worksheet visibility".into() }),
    }
}

/// 👁️ Reads worksheet visibility in workbook order, refusing unknown authored states.
pub fn project_worksheet_visibility(snapshot: &XlsxSnapshot) -> Result<Vec<bool>, XlsxError> {
    let path = snapshot.workbook_part_path().ok_or(XlsxError::MissingWorkbookRelationship)?;
    let document = &snapshot.xml_part(&path).ok_or_else(|| XlsxError::MissingPart(path.clone()))?.document;
    workbook_sheets_from_xml(document, &path)?.iter().map(|sheet| worksheet_is_visible(sheet.state.as_deref(), &path)).collect()
}

/// 🧭️ Resolves the saved active tab, falling back to the first visible worksheet.
pub fn project_initial_worksheet(snapshot: &XlsxSnapshot) -> Result<Option<usize>, XlsxError> {
    let path = snapshot.workbook_part_path().ok_or(XlsxError::MissingWorkbookRelationship)?;
    let document = &snapshot.xml_part(&path).ok_or_else(|| XlsxError::MissingPart(path.clone()))?.document;
    let visible: Vec<_> = workbook_sheets_from_xml(document, &path)?.iter().map(|sheet| worksheet_is_visible(sheet.state.as_deref(), &path)).collect::<Result<_, _>>()?;
    Ok(active_tab::select(&visible, saved_active_tab(document, &path)?))
}

/// 📚️ The worksheet catalogue in physical workbook order and the initially displayed sheet.
pub struct WorksheetCatalogue<'a> {
    snapshot: &'a XlsxSnapshot,
    workbook_path: String,
    pub sheets: Vec<(String, String)>,
    pub visible: Vec<bool>,
    pub initial: Option<usize>,
}

impl<'a> WorksheetCatalogue<'a> {
    /// 🎫️ Prepares a declared worksheet from the catalogue's original workbook.
    pub fn prepare(&self, relationship_id: &str) -> Result<PreparedWorksheet<'a>, XlsxError> {
        let (_, name) = self.sheets.iter().find(|(id, _)| id == relationship_id)
            .ok_or_else(|| XlsxError::Malformed(format!("unknown worksheet relationship id {relationship_id}")))?;
        prepare_worksheet_source(self.snapshot, &self.workbook_path, relationship_id, name.clone())
    }
}

/// 🚀️ Reads sheet declarations once for a viewer render, retaining the visible order and active worksheet.
pub fn project_worksheet_catalogue(snapshot: &XlsxSnapshot) -> Result<WorksheetCatalogue<'_>, XlsxError> {
    let path = snapshot.workbook_part_path().ok_or(XlsxError::MissingWorkbookRelationship)?;
    let document = &snapshot.xml_part(&path).ok_or_else(|| XlsxError::MissingPart(path.clone()))?.document;
    let declarations = workbook_sheets_from_xml(document, &path)?;
    let mut sheets = Vec::with_capacity(declarations.len());
    let mut visible = Vec::with_capacity(declarations.len());
    for sheet in declarations {
        visible.push(worksheet_is_visible(sheet.state.as_deref(), &path)?);
        sheets.push((sheet.r_id, sheet.name));
    }
    let initial = active_tab::select(&visible, saved_active_tab(document, &path).ok().flatten());
    Ok(WorksheetCatalogue { snapshot, workbook_path: path, sheets, visible, initial })
}

fn saved_active_tab(document: &XmlDocument, path: &str) -> Result<Option<usize>, XlsxError> {
    let bad = |detail: String| XlsxError::Xml { part: path.into(), detail };
    let (root, root_scope, namespace) = spreadsheet_root(document, path, "workbook")?;
    let XmlNode::Element { children, .. } = root else { unreachable!() };
    let mut active = None;
    for child in children {
        let scope = namespace_scope_for(&root_scope, child);
        if !element_matches(child, &scope, &[namespace.as_str()], "bookViews").map_err(&bad)? { continue; }
        let XmlNode::Element { children, .. } = child else { unreachable!() };
        for view in children {
            let view_scope = namespace_scope_for(&scope, view);
            if element_matches(view, &view_scope, &[namespace.as_str()], "workbookView").map_err(&bad)? {
                active = attribute_value(view, &view_scope, &[""], "activeTab").map_err(&bad)?.and_then(active_tab::parse);
                break;
            }
        }
        break;
    }
    Ok(active)
}

#[derive(Clone, Copy)]
struct WorksheetRowCheckpoint {
    index: usize,
    row: u32,
    previous: Option<u32>,
}

struct WorksheetRowIndex {
    checkpoints: Option<Vec<WorksheetRowCheckpoint>>,
    previous: Option<u32>,
}

impl WorksheetRowIndex {
    const STRIDE: usize = 256;

    fn new() -> Self {
        Self { checkpoints: Some(Vec::new()), previous: None }
    }

    fn observe(&mut self, index: usize, row: u32) {
        let previous = self.previous.replace(row);
        let Some(checkpoints) = &mut self.checkpoints else { return };
        if previous.is_some_and(|previous| row < previous) {
            self.checkpoints = None;
        } else if checkpoints.last().is_none_or(|checkpoint| index - checkpoint.index >= Self::STRIDE) {
            checkpoints.push(WorksheetRowCheckpoint { index, row, previous });
        }
    }

    fn coordinate_bands<'a>(&self, rows: &'a [usize]) -> impl Iterator<Item = &'a [usize]> {
        let unordered = self.checkpoints.is_none();
        rows.chunk_by(move |first, second| unordered || second - first <= Self::STRIDE)
    }

    fn start(&self, first: usize) -> (usize, Option<u32>) {
        self.checkpoints.as_ref().and_then(|checkpoints| {
            let count = checkpoints.partition_point(|checkpoint| checkpoint.row as usize <= first);
            count.checked_sub(1).map(|index| (checkpoints[index].index, checkpoints[index].previous))
        }).unwrap_or((0, None))
    }

    fn includes(&self, row: u32, range: &Range<usize>) -> ControlFlow<(), bool> {
        let offset = row.saturating_sub(1) as usize;
        if self.checkpoints.is_some() && offset >= range.end {
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(row != 0 && range.contains(&offset))
        }
    }
}

/// 🪟️ Worksheet metadata and formula masters used to project a bounded viewport.
pub struct PreparedWorksheet<'a> {
    root: &'a XmlNode,
    path: String,
    pub name: String,
    pub shared_strings: Vec<String>,
    masters: SharedFormulas,
    row_index: WorksheetRowIndex,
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
        self.visit_row_band(rows, |column| columns.contains(&column), visit)
    }

    /// 🧊️ Streams the admitted fixed and scrolling bands with their authoritative source paths.
    pub fn visit_bands(&self, rows: WorksheetAxisBands, columns: WorksheetAxisBands, max_cells: usize, mut visit: impl FnMut(XlsxCell, [usize; 3])) -> Result<(), XlsxError> {
        let plan = WorksheetBandPlan::new(rows, columns, XLSX_MAX_ROW as usize, XLSX_MAX_COLUMN as usize + 1, max_cells)
            .ok_or_else(|| XlsxError::Malformed("invalid worksheet bands or cell budget".into()))?;
        if plan.columns().len() == 0 { return Ok(()); }
        for rows in plan.rows().ranges() {
            if !rows.is_empty() { self.visit_row_band(rows, |column| plan.columns().contains(column), &mut visit)?; }
        }
        Ok(())
    }


    /// 👁 Projects sorted physical coordinates from a compact visible viewport.
    pub fn visit_coordinates(&self, rows: &[usize], columns: &[usize], max_cells: usize, mut visit: impl FnMut(XlsxCell, [usize; 3])) -> Result<(), XlsxError> {
        if rows.is_empty() || columns.is_empty() { return Ok(()); }
        let invalid = rows.windows(2).any(|pair| pair[0] >= pair[1])
            || columns.windows(2).any(|pair| pair[0] >= pair[1])
            || rows[rows.len() - 1] >= XLSX_MAX_ROW as usize
            || columns[columns.len() - 1] > XLSX_MAX_COLUMN as usize
            || rows.len().saturating_mul(columns.len()) > max_cells;
        if invalid { return Err(XlsxError::Malformed("invalid worksheet coordinates or cell budget".into())); }
        for band in self.row_index.coordinate_bands(rows) {
            let bounds = band[0]..band[band.len() - 1] + 1;
            visit_projected_cells(
                self.root, &self.path, self.shared_strings.len(), &self.masters, self.row_index.start(bounds.start),
                |_, row| self.row_index.includes(row, &bounds)
                    .map_continue(|within| within && row.checked_sub(1).is_some_and(|row| band.binary_search(&(row as usize)).is_ok())),
                |_, column| columns.binary_search(&(column as usize)).is_ok(),
                true, &mut visit,
            )?;
        }
        Ok(())
    }

    fn visit_row_band(&self, rows: Range<usize>, mut columns: impl FnMut(usize) -> bool, visit: impl FnMut(XlsxCell, [usize; 3])) -> Result<(), XlsxError> {
        visit_projected_cells(self.root, &self.path, self.shared_strings.len(), &self.masters, self.row_index.start(rows.start), |_, row| self.row_index.includes(row, &rows), |_, column| columns(column as usize), true, visit)
    }

    /// 🎯️ Projects selected cells, skipping cell traversal for rejected one-based rows.
    pub fn project_matching(&self, mut rows: impl FnMut(u32) -> bool, selects: impl FnMut(u32, u32) -> bool) -> Result<Vec<XlsxCell>, XlsxError> {
        let mut cells = Vec::new();
        visit_projected_cells(self.root, &self.path, self.shared_strings.len(), &self.masters, (0, None), |_, row| ControlFlow::Continue(rows(row)), selects, true, |cell, _| cells.push(cell))?;
        Ok(cells)
    }
}

/// 🧭️ Resolves one worksheet and collects its extent and shared-formula masters.
pub fn prepare_selected_worksheet<'a>(snapshot: &'a XlsxSnapshot, relationship_id: &str) -> Result<PreparedWorksheet<'a>, XlsxError> {
    let workbook_path = snapshot.workbook_part_path().ok_or(XlsxError::MissingWorkbookRelationship)?;
    let workbook_xml = &snapshot.xml_part(&workbook_path).ok_or_else(|| XlsxError::MissingPart(workbook_path.clone()))?.document;
    let sheet = workbook_sheets_from_xml(workbook_xml, &workbook_path)?.into_iter().find(|sheet| sheet.r_id == relationship_id)
        .ok_or_else(|| XlsxError::Malformed(format!("unknown worksheet relationship id {relationship_id}")))?;
    prepare_worksheet_source(snapshot, &workbook_path, &sheet.r_id, sheet.name)
}

fn prepare_worksheet_source<'a>(snapshot: &'a XlsxSnapshot, workbook_path: &str, relationship_id: &str, name: String) -> Result<PreparedWorksheet<'a>, XlsxError> {
    let relationships = snapshot.opc.relationships_for(workbook_path);
    let shared_strings = match relationships.iter().find(|rel| rel.rel_type == REL_TYPE_SHARED_STRINGS || rel.rel_type == REL_TYPE_SHARED_STRINGS_STRICT) {
        Some(rel) => {
            let path = opc::resolve_relationship_target(workbook_path, &rel.target);
            let document = &snapshot.xml_part(&path).ok_or_else(|| XlsxError::MissingPart(path.clone()))?.document;
            shared_strings_from_xml(document, &path, true)?.0
        }
        None => Vec::new(),
    };
    let relationship = relationships.iter().find(|rel| rel.id == relationship_id)
        .ok_or_else(|| XlsxError::Malformed(format!("sheet {name:?} references unknown relationship id {relationship_id}")))?;
    let path = opc::resolve_relationship_target(workbook_path, &relationship.target);
    let document = &snapshot.xml_part(&path).ok_or_else(|| XlsxError::MissingPart(path.clone()))?.document;
    let (root, _, _) = spreadsheet_root(document, &path, "worksheet")?;
    let bad = |detail: String| XlsxError::Xml { part: path.clone(), detail };
    let mut masters = SharedFormulas::new();
    let mut value_result = Ok(());
    let mut max_row = 0;
    let mut columns_used = 0;
    let mut row_index = WorksheetRowIndex::new();
    let found = visit_worksheet_cells_from(root, &bad, (0, None), |index, row| {
        row_index.observe(index, row);
        ControlFlow::Continue(true)
    }, |_, row, cell, namespace| {
        max_row = max_row.max(row);
        columns_used = columns_used.max(cell.position + 1);
        let XmlNode::Element { children, .. } = cell.node else { unreachable!() };
        let formula = formula_element(children, &cell.scope, namespace).map_err(&bad)?;
        if let Some((formula, scope)) = formula.as_ref() {
            record_shared_master_element(&mut masters, formula, scope, (row, cell.position)).map_err(&bad)?;
        }
        if value_result.is_ok() {
            value_result = validate_worksheet_cell_payload(&cell, namespace, shared_strings.len(), &path, formula.is_some());
        }
        Ok(())
    })?;
    if !found { return Err(bad("missing SpreadsheetML <sheetData>".into())); }
    value_result?;
    Ok(PreparedWorksheet { root, path, name, shared_strings, masters, row_index, max_row, columns_used })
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


#[cfg(test)]
mod row_index_tests {
    use super::*;

    #[test]
    fn worksheet_windows_keep_physical_addresses_while_skipping_validated_rows() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("row-window.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let root = worksheet(case);
            let mut row_index = WorksheetRowIndex::new();
            visit_worksheet_cells_from(&root, |message| message, (0, None), |index, row| {
                row_index.observe(index, row);
                ControlFlow::Continue(true)
            }, |_, _, _, _| Ok(())).unwrap();
            let coordinates = case.get("coordinates").map(|value| serde_json::from_value::<Vec<usize>>(value.clone()).unwrap());
            let coordinate = |index: usize| case["window"][index].as_u64().unwrap() as usize;
            let ranges = match &coordinates {
                Some(rows) => row_index.coordinate_bands(rows).map(|band| band[0]..band[band.len() - 1] + 1).collect(),
                None => vec![coordinate(0)..coordinate(1)],
            };
            let mut visited = 0;
            let mut projected = Vec::new();
            let mut owned_scopes = Vec::new();
            let mut selected = std::collections::BTreeSet::new();
            for range in ranges {
                visit_worksheet_cells_from(&root, |message| message, row_index.start(range.start), |_, row| {
                    visited += 1;
                    row_index.includes(row, &range).map_continue(|within| {
                        within && coordinates.as_ref().is_none_or(|rows| rows.binary_search(&(row.saturating_sub(1) as usize)).is_ok())
                    })
                }, |path, row, cell, _| {
                    if matches!(cell.scope, std::borrow::Cow::Owned(_)) { owned_scopes.push(row); }
                    if selected.insert((row, cell.position)) { projected.push([row as usize, path[1]]); }
                    Ok(())
                }).unwrap();
            }
            let expected: Vec<[usize; 2]> = serde_json::from_value(case["expected"].clone()).unwrap();
            assert_eq!(projected, expected, "{}", case["name"]);
            let expected_owned: Vec<u32> = case.get("ownedScopes").map(|value| serde_json::from_value(value.clone()).unwrap()).unwrap_or_default();
            assert_eq!(owned_scopes, expected_owned, "{}", case["name"]);
            assert!(visited <= case["maxVisited"].as_u64().unwrap() as usize, "{} visited {visited} rows", case["name"]);
        }
    }


    #[test]
    fn worksheet_text_projection_retains_typed_values_and_formula_caches() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("cell-lexemes.json")).unwrap();
        let scope = vec![(String::new(), SML_NS.into())];
        for case in cases.as_array().unwrap() {
            let elements = case["elements"].as_array().unwrap().iter().map(|element| {
                let name = element["name"].as_str().unwrap();
                let (name, attrs) = match element["namespace"].as_str() {
                    Some("local") => (format!("local:{name}"), vec![attr("xmlns:local", SML_NS)]),
                    Some("foreign") => (name.into(), vec![attr("xmlns", "urn:fixture:foreign")]),
                    _ => (name.into(), Vec::new()),
                };
                let children = element["text"].as_array().unwrap().iter().enumerate().map(|(index, part)| {
                    let text = part.as_str().unwrap().into();
                    if index > 0 && element["cdata"] == true { XmlNode::CData { text } } else { XmlNode::Text { text } }
                }).collect();
                XmlNode::Element { name, attrs, children }
            }).collect::<Vec<_>>();
            let cell_type = case["type"].as_str();
            let result = extract_cell_value(&elements, &scope, SML_NS, cell_type, 2, "worksheet", &SharedFormulas::new(), None);
            let formula = formula_element(&elements, &scope, SML_NS).unwrap().is_some();
            let validation = read_cell_payload::<false>(&elements, &scope, SML_NS, cell_type, 2, "worksheet", formula);
            if let Some(message) = case["error"].as_str() {
                assert!(matches!(result, Err(XlsxError::Malformed(detail)) if detail == message), "{}", case["name"]);
                assert!(matches!(validation, Err(XlsxError::Malformed(detail)) if detail == message), "{}", case["name"]);
            } else {
                assert_eq!(result.unwrap(), fixture_cell(&case["expected"]), "{}", case["name"]);
                assert!(validation.unwrap().is_none(), "{}", case["name"]);
            }
        }
        let text = XmlNode::Element { name: "v".into(), attrs: Vec::new(), children: vec![XmlNode::Text { text: "42".into() }] };
        assert!(matches!(child_text(&[text], &scope, SML_NS, "v").unwrap(), Some(std::borrow::Cow::Borrowed("42"))));
    }

    fn fixture_cell(value: &serde_json::Value) -> XlsxCellValue {
        let text = || value[1].as_str().unwrap().into();
        match value[0].as_str().unwrap() {
            "empty" => XlsxCellValue::Empty,
            "number" => XlsxCellValue::Number(value[1].as_f64().unwrap()),
            "shared" => XlsxCellValue::SharedString(value[1].as_u64().unwrap() as usize),
            "boolean" => XlsxCellValue::Boolean(value[1].as_bool().unwrap()),
            "text" => XlsxCellValue::InlineString(text()),
            "error" => XlsxCellValue::Error(text()),
            "formula" => XlsxCellValue::Formula { expr: text(), cached: (!value[2].is_null()).then(|| Box::new(fixture_cell(&value[2]))) },
            _ => unreachable!(),
        }
    }

    fn worksheet(case: &serde_json::Value) -> XmlNode {
        let namespace = if case["strict"].as_bool().unwrap_or(false) { SML_NS_STRICT } else { SML_NS };
        let mut rows = Vec::new();
        for run in case["rows"].as_array().unwrap() {
            let count = run["implicit"].as_u64().unwrap_or(1);
            for _ in 0..count {
                let foreign = run["foreign"].as_u64();
                let attrs = run["row"].as_u64().or(foreign).into_iter().map(|row| attr("r", &row.to_string())).collect();
                let cells = if run["empty"].as_bool().unwrap_or(false) { Vec::new() } else {
                    let local = run["localCellPrefix"].as_bool().unwrap_or(false);
                    let name = if local { "local:c" } else { "c" };
                    let attrs = if local { vec![attr("xmlns:local", namespace)] } else { Vec::new() };
                    vec![XmlNode::Element { name: name.into(), attrs, children: Vec::new() }]
                };
                let name = if foreign.is_some() { "foreign:row" } else { "row" };
                rows.push(XmlNode::Element { name: name.into(), attrs, children: cells });
            }
        }
        XmlNode::Element {
            name: "worksheet".into(),
            attrs: vec![attr("xmlns", namespace), attr("xmlns:foreign", "urn:fixture:foreign")],
            children: vec![XmlNode::Element { name: "sheetData".into(), attrs: Vec::new(), children: rows }],
        }
    }
}
