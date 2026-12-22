use super::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_calculation::{XlsxDraftCell, XlsxDraftCoordinate};
use semio_s_artifact_stdio_xml::schema::snapshot::{XmlAttr, XmlNode};
use semio_s_artifact_stdio_zip::opc::OpcTargetMode;

const MAIN: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const MAIN_STRICT: &str = "http://purl.oclc.org/ooxml/spreadsheetml/main";
const REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const REL_STRICT: &str = "http://purl.oclc.org/ooxml/officeDocument/relationships";

fn attrs(node: &XmlNode) -> Option<&[XmlAttr]> {
    match node { XmlNode::Element { attrs, .. } if attrs.len() <= 16 => Some(attrs), _ => None }
}
fn attr<'a>(node: &'a XmlNode, key: &str) -> Option<&'a str> {
    let mut found = attrs(node)?.iter().filter(|item| item.name == key);
    let value = found.next()?.value.as_str();
    if found.next().is_some() || value.len() > 512 { return None; }
    Some(value)
}
fn unshadowed(node: &XmlNode) -> bool {
    attrs(node).is_some_and(|items| items.iter().all(|item| !item.name.starts_with("xmlns")))
}
fn child<'a>(node: &'a XmlNode, name: &str) -> Option<&'a XmlNode> {
    let XmlNode::Element { children, .. } = node else { return None };
    if children.len() > 256 { return None; }
    let mut matches = children.iter().filter(|item| matches!(item, XmlNode::Element { name: actual, .. } if actual == name));
    let value = matches.next()?;
    if matches.next().is_some() || !unshadowed(value) { return None; }
    Some(value)
}
fn part_root<'a>(snapshot: &'a XlsxSnapshot, path: &str) -> Option<&'a XmlNode> {
    if snapshot.xml_parts.len() > 64 || path.len() > 512 { return None; }
    let mut found = snapshot.xml_parts.iter().filter(|part| part.path == path);
    let root = found.next()?.document.root.as_ref()?;
    if found.next().is_some() { return None; }
    Some(root)
}
fn namespace<'a>(root: &'a XmlNode, name: &str) -> Option<&'a str> {
    let XmlNode::Element { name: actual, .. } = root else { return None };
    if actual != name { return None; }
    let value = attr(root, "xmlns")?;
    (value == MAIN || value == MAIN_STRICT).then_some(value)
}
fn address(text: &str) -> Option<(u32, u32)> {
    if !text.is_ascii() || text.len() > 16 { return None; }
    let bytes = text.as_bytes(); let mut at = usize::from(bytes.first() == Some(&b'$'));
    let start = at; let mut col = 0u32;
    while let Some(&byte) = bytes.get(at) {
        if !byte.is_ascii_alphabetic() { break; }
        col = col.checked_mul(26)?.checked_add(u32::from(byte.to_ascii_uppercase() - b'A' + 1))?; at += 1;
    }
    if at == start || col == 0 || col > 16_384 { return None; }
    if bytes.get(at) == Some(&b'$') { at += 1; }
    let row_text = text.get(at..)?;
    if row_text.is_empty() || row_text.len() > 7 || !row_text.bytes().all(|byte| byte.is_ascii_digit()) || row_text.starts_with('0') { return None; }
    let row: u32 = row_text.parse().ok()?;
    (row <= 1_048_576).then_some((row, col - 1))
}

/// 🔎️ Resolves explicit numeric cells in one bounded worksheet pass without allocation.
pub(super) fn numeric_cells(snapshot: &XlsxSnapshot, sheet: &str, references: &[Option<XlsxDraftCoordinate>; 16], origin_row: u32, origin_col: u32, values: &mut [Option<XlsxDraftCell>; 16], check: &mut dyn FnMut() -> bool) -> bool {
    resolve(snapshot, sheet, references, origin_row, origin_col, values, check).is_some()
}

fn resolve(snapshot: &XlsxSnapshot, sheet: &str, references: &[Option<XlsxDraftCoordinate>; 16], origin_row: u32, origin_col: u32, values: &mut [Option<XlsxDraftCell>; 16], check: &mut dyn FnMut() -> bool) -> Option<()> {
    let mut targets = [None; 16];
    for (index, reference) in references.iter().enumerate() {
        if let Some(reference) = reference {
            let target = (reference.row, reference.column);
            if target == (origin_row, origin_col) { return None; }
            targets[index] = Some(target);
        }
    }
    if sheet.len() > 512 || snapshot.opc.relationships.owner_count() > 64 { return None; }
    let roots = snapshot.opc.relationships_for("");
    if roots.len() > 64 || roots.iter().filter(|rel| matches!(rel.target_mode, OpcTargetMode::Internal) && (rel.rel_type == format_rel_office(false) || rel.rel_type == format_rel_office(true)) && (rel.target == "xl/workbook.xml" || rel.target == "/xl/workbook.xml")).count() != 1 { return None; }
    let workbook = part_root(snapshot, "xl/workbook.xml")?;
    let ns = namespace(workbook, "workbook")?;
    if !roots.iter().any(|rel| matches!(rel.target_mode, OpcTargetMode::Internal) && rel.rel_type == format_rel_office(ns == MAIN_STRICT) && (rel.target == "xl/workbook.xml" || rel.target == "/xl/workbook.xml")) { return None; }
    let expected_rel_ns = if ns == MAIN { REL } else { REL_STRICT };
    if attr(workbook, "xmlns:r")? != expected_rel_ns { return None; }
    let sheets = child(workbook, "sheets")?;
    let XmlNode::Element { children, .. } = sheets else { return None };
    if children.len() > 256 { return None; }
    let mut matching = children.iter().filter(|node| matches!(node, XmlNode::Element { name, .. } if name == "sheet") && attr(node, "name") == Some(sheet));
    let selected = matching.next()?;
    if matching.next().is_some() || !unshadowed(selected) { return None; }
    let rid = attr(selected, "r:id")?;
    let relationships = snapshot.opc.relationships_for("xl/workbook.xml");
    if relationships.len() > 64 { return None; }
    let mut rels = relationships.iter().filter(|rel| rel.id == rid);
    let rel = rels.next()?;
    if rels.next().is_some() || !matches!(rel.target_mode, OpcTargetMode::Internal) || rel.rel_type != worksheet_rel(ns == MAIN_STRICT) { return None; }
    let relative = rel.target.strip_prefix("/xl/").unwrap_or(&rel.target);
    if relative.len() > 500 || !relative.starts_with("worksheets/") || relative.split('/').any(|part| part == ".." || part == ".") || relative.bytes().any(|byte| matches!(byte, b'?' | b'#' | b'\\')) { return None; }
    let mut found = snapshot.xml_parts.iter().filter(|part| part.path.strip_prefix("xl/") == Some(relative));
    let root = found.next()?.document.root.as_ref()?;
    if found.next().is_some() || namespace(root, "worksheet")? != ns { return None; }
    let data = child(root, "sheetData")?;
    let XmlNode::Element { children: rows, .. } = data else { return None };
    if rows.len() > 256 { return None; }
    if targets.iter().all(Option::is_none) { return Some(()); }
    let mut seen_rows = [false; 16];
    let mut seen_cells = [false; 16];
    let mut scanned = 0usize;
    for node in rows {
        if !check() { return None; }
        if !matches!(node, XmlNode::Element { name, .. } if name == "row") { continue; }
        if !unshadowed(node) { return None; }
        let number: u32 = attr(node, "r")?.parse().ok()?;
        for (index, target) in targets.iter().enumerate() {
            if target.is_some_and(|(row, _)| row == number) { if seen_rows[index] { return None; } seen_rows[index] = true; }
        }
        let XmlNode::Element { children: cells, .. } = node else { return None };
        if cells.len() > 256 { return None; }
        for cell in cells {
            scanned = scanned.checked_add(1)?;
            if scanned > 1024 || scanned % 32 == 0 && !check() { return None; }
            if !matches!(cell, XmlNode::Element { name, .. } if name == "c") { continue; }
            if !unshadowed(cell) { return None; }
            let position = address(attr(cell, "r")?)?;
            if position.0 != number { return None; }
            if !targets.contains(&Some(position)) { continue; }
            let cell_attrs = attrs(cell)?;
            if cell_attrs.iter().filter(|item| item.name == "t").count() > 1 || cell_attrs.iter().any(|item| item.name == "t" && item.value != "n") { return None; }
            let XmlNode::Element { children, .. } = cell else { return None };
            if children.len() > 16 || children.iter().any(|node| matches!(node, XmlNode::Element { name, .. } if name == "f")) { return None; }
            let has_value = children.iter().any(|node| matches!(node, XmlNode::Element { name, .. } if name == "v"));
            let resolved = if has_value {
                let value = child(cell, "v")?;
                let XmlNode::Element { children, .. } = value else { return None };
                let [XmlNode::Text { text }] = children.as_slice() else { return None };
                if text.len() > 64 { return None; }
                XlsxDraftCell::Number(text.parse::<f64>().ok().filter(|value| value.is_finite())?)
            } else { XlsxDraftCell::Blank };
            for (index, target) in targets.iter().enumerate() {
                if *target == Some(position) { if seen_cells[index] { return None; } seen_cells[index] = true; values[index] = Some(resolved); }
            }
        }
    }
    for (index, target) in targets.iter().enumerate() { if target.is_some() && !seen_cells[index] { values[index] = Some(XlsxDraftCell::Blank); } }
    Some(())
}

fn format_rel_office(strict: bool) -> &'static str { if strict { "http://purl.oclc.org/ooxml/officeDocument/relationships/officeDocument" } else { "http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" } }
fn worksheet_rel(strict: bool) -> &'static str { if strict { "http://purl.oclc.org/ooxml/officeDocument/relationships/worksheet" } else { "http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" } }
