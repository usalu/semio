//! 👁️ Projects sparse worksheet row visibility for subtotal calculations.

use super::{WorksheetAxis, XLSX_MAX_ROW, XlsxError, XlsxSnapshot, XmlNode, attribute_value, element_matches, namespace_scope, positioned_worksheet_children, spreadsheet_root, workbook_sheets_from_xml};
use super::{R_NS, R_NS_STRICT};
use super::opc::{resolve_relationship_target, OpcTargetMode};
use std::collections::BTreeMap;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SubtotalRowVisibility {
    Visible,
    Hidden,
    PossiblyFiltered,
}

#[derive(PartialEq)]
pub struct SubtotalRows<'a> {
    default_hidden: bool,
    overrides: BTreeMap<u32, bool>,
    filter_mode: Option<bool>,
    possible_filters: Vec<((u32, u32), &'a XmlNode)>,
    table_filters_unknown: bool,
}

impl SubtotalRows<'_> {
    /// 👁️ Classifies a row without assuming that a hidden row inside a filter was filtered out.
    pub fn visibility(&self, row: u32) -> SubtotalRowVisibility {
        let hidden = self.overrides.get(&row).copied().unwrap_or(self.default_hidden);
        if !hidden {
            SubtotalRowVisibility::Visible
        } else if self.table_filters_unknown || self.possible_filters.iter().any(|&((first, last), _)| (first..=last).contains(&row)) {
            SubtotalRowVisibility::PossiblyFiltered
        } else {
            SubtotalRowVisibility::Hidden
        }
    }

    /// 🧾 Compares authored row flags and worksheet filter definitions before reusing a cache.
    pub fn same_visibility(&self, previous: &Self) -> bool {
        !self.table_filters_unknown && !previous.table_filters_unknown && self == previous
    }
}

fn flag(value: Option<&str>) -> Result<Option<bool>, String> {
    match value {
        None => Ok(None),
        Some("0" | "false") => Ok(Some(false)),
        Some("1" | "true") => Ok(Some(true)),
        Some(_) => Err("invalid worksheet visibility flag".into()),
    }
}

fn filter_rows(reference: Option<&str>) -> (u32, u32) {
    fn row(cell: &str) -> Option<u32> {
        let column = cell.trim_end_matches(|character: char| character.is_ascii_digit());
        let index = cell[column.len()..].parse().ok()?;
        (index > 0 && index <= XLSX_MAX_ROW).then_some(index)
    }
    reference
        .and_then(|reference| {
            let (first, last) = reference.split_once(':')?;
            let first = row(first)?;
            let last = row(last)?;
            (first < last).then_some((first + 1, last))
        })
        .unwrap_or((1, XLSX_MAX_ROW))
}

fn filter_has_columns(node: &XmlNode, scope: &[(String, String)], namespace: &str) -> Result<bool, String> {
    let XmlNode::Element { children, .. } = node else { return Ok(false); };
    for column in children {
        if element_matches(column, &namespace_scope(scope, column), &[namespace], "filterColumn")? {
            return Ok(true);
        }
    }
    Ok(false)
}

fn table_filters<'a>(
    snapshot: &'a XlsxSnapshot, path: &str, table_parts: &XmlNode, scope: &[(String, String)], namespace: &str,
) -> Option<Vec<((u32, u32), &'a XmlNode)>> {
    let XmlNode::Element { children, .. } = table_parts else { return None; };
    let relationships = snapshot.opc.relationships_for(path);
    let mut filters = Vec::new();
    for child in children {
        let child_scope = namespace_scope(scope, child);
        if !element_matches(child, &child_scope, &[namespace], "tablePart").ok()? {
            continue;
        }
        let id = attribute_value(child, &child_scope, &[R_NS, R_NS_STRICT], "id").ok()??;
        let relationship = relationships.iter().find(|relationship| relationship.id == id)?;
        if relationship.target_mode != OpcTargetMode::Internal || !matches!(relationship.rel_type.as_str(),
            "http://schemas.openxmlformats.org/officeDocument/2006/relationships/table" | "http://purl.oclc.org/ooxml/officeDocument/relationships/table"
        ) {
            return None;
        }
        let table_path = resolve_relationship_target(path, &relationship.target);
        let document = &snapshot.xml_part(&table_path)?.document;
        let (root, table_scope, table_namespace) = spreadsheet_root(document, &table_path, "table").ok()?;
        let XmlNode::Element { children, .. } = root else { return None; };
        for candidate in children {
            let filter_scope = namespace_scope(&table_scope, candidate);
            if element_matches(candidate, &filter_scope, &[table_namespace.as_str()], "autoFilter").ok()?
                && filter_has_columns(candidate, &filter_scope, &table_namespace).ok()?
            {
                let reference = attribute_value(candidate, &filter_scope, &[""], "ref").ok()?;
                filters.push((filter_rows(reference), candidate));
            }
        }
    }
    Some(filters)
}

/// 📘 Reads the physical row flags and the extents of filters that could explain hidden rows.
pub fn project_subtotal_rows(snapshot: &XlsxSnapshot, sheet_index: usize) -> Result<SubtotalRows<'_>, XlsxError> {
    let workbook_path = snapshot.workbook_part_path().ok_or(XlsxError::MissingWorkbookRelationship)?;
    let workbook_document = &snapshot.xml_part(&workbook_path).ok_or_else(|| XlsxError::MissingPart(workbook_path.clone()))?.document;
    let sheets = workbook_sheets_from_xml(workbook_document, &workbook_path)?;
    let sheet = sheets.get(sheet_index).ok_or_else(|| XlsxError::Malformed("unknown subtotal worksheet".into()))?;
    let relationships = snapshot.opc.relationships_for(&workbook_path);
    let relationship = relationships.iter().find(|relationship| relationship.id == sheet.r_id).ok_or_else(|| XlsxError::Malformed("unknown subtotal worksheet relationship".into()))?;
    let path = super::opc::resolve_relationship_target(&workbook_path, &relationship.target);
    let document = &snapshot.xml_part(&path).ok_or_else(|| XlsxError::MissingPart(path.clone()))?.document;
    let (root, root_scope, namespace) = spreadsheet_root(document, &path, "worksheet")?;
    let XmlNode::Element { children, .. } = root else { unreachable!() };
    let bad = |detail: String| XlsxError::Xml { part: path.clone(), detail };
    let mut result = SubtotalRows { default_hidden: false, overrides: BTreeMap::new(), filter_mode: None, possible_filters: Vec::new(), table_filters_unknown: false };
    let mut sheet_data = None;
    for child in children {
        let scope = namespace_scope(&root_scope, child);
        let matches = |local| element_matches(child, &scope, &[namespace.as_str()], local).map_err(&bad);
        if matches("sheetPr")? {
            result.filter_mode = flag(attribute_value(child, &scope, &[""], "filterMode").map_err(&bad)?).map_err(&bad)?;
        } else if matches("sheetFormatPr")? {
            result.default_hidden = flag(attribute_value(child, &scope, &[""], "zeroHeight").map_err(&bad)?).map_err(&bad)?.unwrap_or(false);
        } else if matches("sheetData")? {
            sheet_data = Some((child, scope));
        } else if matches("autoFilter")? {
            result.possible_filters.push((filter_rows(attribute_value(child, &scope, &[""], "ref").map_err(&bad)?), child));
        } else if matches("tableParts")? {
            if let Some(filters) = table_filters(snapshot, &path, child, &scope, &namespace) {
                result.possible_filters.extend(filters);
            } else {
                result.table_filters_unknown = true;
            }
        }
    }
    let Some((XmlNode::Element { children, .. }, scope)) = sheet_data else {
        return Err(bad("missing worksheet sheetData".into()));
    };
    for row in positioned_worksheet_children(children, &scope, &namespace, WorksheetAxis::Rows) {
        let row = row.map_err(&bad)?;
        let raw = attribute_value(row.node, &row.scope, &[""], "hidden").map_err(&bad)?;
        if let Some(hidden) = flag(raw).map_err(&bad)? {
            if hidden != result.default_hidden {
                result.overrides.insert(row.position, hidden);
            }
        }
    }
    Ok(result)
}
