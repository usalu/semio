//! 🎨 Visible worksheet number styles inherited from rows and columns.

use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{attribute_value, element_matches, namespace_scope_for, SML_NS, SML_NS_STRICT};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use std::{collections::BTreeMap, ops::Range};

const NAMESPACES: [&str; 2] = [SML_NS, SML_NS_STRICT];

fn children(node: &XmlNode) -> &[XmlNode] {
    match node { XmlNode::Element { children, .. } => children, _ => &[] }
}

/// ↔️ Resolves column styles only for the materialized column window.
pub fn columns(root: &XmlNode, window: Range<usize>) -> BTreeMap<u32, usize> {
    let mut result = BTreeMap::new();
    if !window.is_empty() {
        visit_column_styles(root, |range, style| {
            for column in window.start.max(range.start)..window.end.min(range.end) {
                result.entry(column as u32).or_insert(style);
            }
        });
    }
    result
}

/// 🎯️ Resolves styles for sorted zero-based physical columns without filling the intervening range.
pub fn selected_columns(root: &XmlNode, columns: &[usize]) -> BTreeMap<u32, usize> {
    let mut result = BTreeMap::new();
    if !columns.is_empty() {
        visit_column_styles(root, |range, style| {
            let start = columns.partition_point(|&column| column < range.start);
            let stop = columns.partition_point(|&column| column < range.end);
            for &column in &columns[start..stop] {
                result.entry(column as u32).or_insert(style);
            }
        });
    }
    result
}

fn visit_column_styles(root: &XmlNode, mut visit: impl FnMut(Range<usize>, usize)) {
    let root_scope = namespace_scope_for(&[], root);
    for group in children(root) {
        let group_scope = namespace_scope_for(&root_scope, group);
        if !element_matches(group, &group_scope, &NAMESPACES, "cols").unwrap_or(false) { continue; }
        for node in children(group) {
            let scope = namespace_scope_for(&group_scope, node);
            if !element_matches(node, &scope, &NAMESPACES, "col").unwrap_or(false) { continue; }
            let number = |name| attribute_value(node, &scope, &[""], name).ok().flatten().and_then(|value| value.parse::<usize>().ok());
            let (Some(first), Some(last), Some(style)) = (number("min"), number("max"), number("style")) else { continue };
            if first == 0 || last < first { continue; }
            visit(first - 1..last, style);
        }
    }
}

/// 🧮 Resolves explicit cell style, then row style, column style, and workbook default.
pub fn cell(root: &XmlNode, path: [usize; 3], column: u32, columns: &BTreeMap<u32, usize>) -> Result<usize, String> {
    let root_scope = namespace_scope_for(&[], root);
    let data = children(root).get(path[0]).ok_or("missing worksheet data")?;
    let data_scope = namespace_scope_for(&root_scope, data);
    let row = children(data).get(path[1]).ok_or("missing worksheet row")?;
    let row_scope = namespace_scope_for(&data_scope, row);
    let cell = children(row).get(path[2]).ok_or("missing worksheet cell")?;
    let cell_scope = namespace_scope_for(&row_scope, cell);
    if let Some(style) = attribute_value(cell, &cell_scope, &[""], "s")? { return style.parse().map_err(|_| "invalid cell style".into()); }
    if matches!(attribute_value(row, &row_scope, &[""], "customFormat")?, Some("1" | "true")) {
        return attribute_value(row, &row_scope, &[""], "s")?.unwrap_or("0").parse().map_err(|_| "invalid row style".into());
    }
    Ok(columns.get(&column).copied().unwrap_or(0))
}
