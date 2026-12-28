//! 🧮️ SpreadsheetML cell construction and shared-formula inspection.

use super::inventory::{part_root, qualified_like, shared_strings};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxCellValue, XlsxSnapshot};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{attribute_value, element_matches, encode_cell_text, namespace_scope};
use semio_s_artifact_stdio_xml::schema::snapshot::{XmlAttr, XmlNode};

pub fn text_element(name: String, text: String) -> XmlNode {
    XmlNode::Element { name, attrs: Vec::new(), children: vec![XmlNode::Text { text }] }
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn set_attr(attrs: &mut Vec<XmlAttr>, name: &str, value: Option<String>) {
    if let Some(index) = attrs.iter().position(|attr| attr.name == name) {
        if let Some(value) = value {
            attrs[index].value = value;
        } else {
            attrs.remove(index);
        }
    } else if let Some(value) = value {
        attrs.push(XmlAttr { name: name.into(), value });
    }
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn cell_value_nodes(cell_name: &str, current: &[XmlNode], scope: &[(String, String)], namespace: &str, value: &XlsxCellValue, effective: &XlsxCellValue) -> Result<(Option<String>, Vec<XmlNode>), String> {
    let child_name = |local| qualified_like(cell_name, local);
    let mut formula_node = None;
    for node in current {
        let child_scope = namespace_scope(scope, node);
        if element_matches(node, &child_scope, &[namespace], "f")? {
            formula_node = Some(node.clone());
            break;
        }
    }
    let v = |text: String| text_element(child_name("v"), text);
    Ok(match value {
        XlsxCellValue::Number(number) => (None, vec![v(number.to_string())]),
        XlsxCellValue::SharedString(index) => (Some("s".into()), vec![v(index.to_string())]),
        XlsxCellValue::InlineString(text) => (
            Some("inlineStr".into()),
            vec![XmlNode::Element {
                name: child_name("is"),
                attrs: Vec::new(),
                children: vec![text_element(child_name("t"), encode_cell_text(text).into_owned())],
            }],
        ),
        XlsxCellValue::IsoDate(text) => (Some("d".into()), vec![v(text.clone())]),
        XlsxCellValue::Boolean(value) => (Some("b".into()), vec![v(if *value { "1".into() } else { "0".into() })]),
        XlsxCellValue::Error(error) => (Some("e".into()), vec![v(error.clone())]),
        XlsxCellValue::Formula { expr, cached } => {
            let shared = formula_node.as_ref().is_some_and(|node| matches!(node, XmlNode::Element { attrs, .. } if attrs.iter().any(|attr| attr.name == "t" && attr.value == "shared")));
            let unchanged = matches!(effective, XlsxCellValue::Formula { expr: current, .. } if current == expr);
            let formula = match formula_node {
                Some(node) if shared && unchanged => node,
                Some(XmlNode::Element { attrs, .. }) if shared => XmlNode::Element { name: child_name("f"), attrs: attrs.into_iter().filter(|attr| !matches!(attr.name.as_str(), "t" | "si" | "ref")).collect(), children: vec![XmlNode::Text { text: expr.clone() }] },
                Some(XmlNode::Element { attrs, .. }) => XmlNode::Element { name: child_name("f"), attrs, children: vec![XmlNode::Text { text: expr.clone() }] },
                _ => XmlNode::Element { name: child_name("f"), attrs: Vec::new(), children: vec![XmlNode::Text { text: expr.clone() }] },
            };
            let mut children = vec![formula];
            let cell_type = match cached.as_deref() {
                Some(XlsxCellValue::Number(number)) => {
                    children.push(v(number.to_string()));
                    None
                }
                Some(XlsxCellValue::SharedString(index)) => {
                    children.push(v(index.to_string()));
                    Some("s".into())
                }
                Some(XlsxCellValue::InlineString(text)) => {
                    children.push(v(encode_cell_text(text).into_owned()));
                    Some("str".into())
                }
                Some(XlsxCellValue::IsoDate(text)) => {
                    children.push(v(text.clone()));
                    Some("d".into())
                }
                Some(XlsxCellValue::Boolean(value)) => {
                    children.push(v(if *value { "1".into() } else { "0".into() }));
                    Some("b".into())
                }
                Some(XlsxCellValue::Error(error)) => {
                    children.push(v(error.clone()));
                    Some("e".into())
                }
                _ => None,
            };
            (cell_type, children)
        }
        XlsxCellValue::Empty => (None, Vec::new()),
    })
}

/// 🔎️ The typed value the cell element `node` holds, read through the same projection the snapshot's workbook view uses; `at` is the cell's path in the part, which lets a dependent shared-formula cell spell its master's translated formula.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn cell_value_of(snapshot: &XlsxSnapshot, part_path: &str, node: &XmlNode, scope: &[(String, String)], namespace: &str, at: Option<&[usize]>) -> Result<XlsxCellValue, String> {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{extract_cell_value, shared_formula_index, shared_formula_masters, worksheet_cell_refs, SharedFormulas};
    let XmlNode::Element { children, .. } = node else { return Err("XLSX cell address resolved a non-element".into()) };
    let cell_type = attribute_value(node, scope, &[""], "t")?;
    let shared = shared_strings(snapshot).map_or(0, |table| table.positions.len());
    let (masters, position) = match (at, shared_formula_index(children, scope, namespace)?) {
        (Some(at), Some(_)) => {
            let refs = worksheet_cell_refs(part_root(snapshot, part_path)?)?;
            (shared_formula_masters(&refs)?, refs.iter().find(|cell| cell.path == at).map(|cell| (cell.row, cell.col)))
        }
        _ => (SharedFormulas::new(), None),
    };
    extract_cell_value(children, scope, namespace, cell_type, shared, part_path, &masters, position).map_err(|error| error.to_string())
}

pub fn rebuilt_cell(current: &XmlNode, scope: &[(String, String)], namespace: &str, value: &XlsxCellValue, effective: &XlsxCellValue) -> Result<XmlNode, String> {
    let XmlNode::Element { name, attrs, children } = current else { return Err("XLSX cell address resolved a non-element".into()) };
    let (cell_type, replacement) = cell_value_nodes(name, children, scope, namespace, value, effective)?;
    let mut new_attrs = attrs.clone();
    set_attr(&mut new_attrs, "t", cell_type);
    let mut kept = Vec::new();
    let mut insertion = None;
    for child in children {
        let child_scope = namespace_scope(scope, child);
        let mut is_value_child = false;
        for local in ["f", "v", "is"] {
            is_value_child |= element_matches(child, &child_scope, &[namespace], local)?;
        }
        if is_value_child {
            insertion.get_or_insert(kept.len());
        } else {
            kept.push(child.clone());
        }
    }
    let insertion = insertion.unwrap_or(kept.len()).min(kept.len());
    kept.splice(insertion..insertion, replacement);
    Ok(XmlNode::Element { name: name.clone(), attrs: new_attrs, children: kept })
}

/// 🧩️ The cell element a brand-new cell named `cell_name` holding `value` at `reference` is.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn new_cell(cell_name: String, scope: &[(String, String)], namespace: &str, reference: &str, value: &XlsxCellValue) -> Result<XmlNode, String> {
    let (cell_type, children) = cell_value_nodes(&cell_name, &[], scope, namespace, value, &XlsxCellValue::Empty)?;
    let mut attrs = vec![XmlAttr { name: "r".into(), value: reference.to_string() }];
    if let Some(cell_type) = cell_type {
        attrs.push(XmlAttr { name: "t".into(), value: cell_type });
    }
    Ok(XmlNode::Element { name: cell_name, attrs, children })
}

/// 🔎️ Checks that a verbatim element remains a SpreadsheetML cell in its parent scope.
pub fn cell_reference<'a>(node: &'a XmlNode, scope: &[(String, String)], namespace: &str) -> Result<Option<&'a str>, String> {
    let scope = namespace_scope(scope, node);
    if !element_matches(node, &scope, &[namespace], "c")? {
        return Err("a verbatim cell must be a SpreadsheetML cell element".into());
    }
    attribute_value(node, &scope, &[""], "r")
}

/// 🧩️ The diff that replaces each addressed node of one part: `edits` pairs a path below the part root with the node that stands there afterwards.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
/// 📋️ The dependents of the shared-formula group `index` as explicit-formula cells: each keeps its other children and spells the formula its master translated to it, as `(path, old node, new node, old value)`.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn materialized_dependents(snapshot: &XlsxSnapshot, part_path: &str, index: &str, master_path: &[usize]) -> Result<Vec<(Vec<usize>, XmlNode, XmlNode, XlsxCellValue)>, String> {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{shared_formula_index, worksheet_cell_refs};
    let refs = worksheet_cell_refs(part_root(snapshot, part_path)?)?;
    let mut dependents = Vec::new();
    for cell in refs.iter().filter(|cell| cell.path != master_path) {
        let XmlNode::Element { name, attrs, children } = cell.node else { continue };
        if shared_formula_index(children, &cell.scope, &cell.namespace)?.as_deref() != Some(index) {
            continue;
        }
        let old_value = cell_value_of(snapshot, part_path, cell.node, &cell.scope, &cell.namespace, Some(&cell.path))?;
        let XlsxCellValue::Formula { expr, .. } = &old_value else { continue };
        if expr.is_empty() {
            continue;
        }
        let mut rebuilt = Vec::with_capacity(children.len());
        for child in children {
            let child_scope = namespace_scope(&cell.scope, child);
            match child {
                XmlNode::Element { name, attrs, children } if element_matches(child, &child_scope, &[cell.namespace.as_str()], "f")? => {
                    let kept = attrs.iter().filter(|attr| !matches!(attr.name.as_str(), "t" | "si" | "ref")).cloned().collect();
                    let text = if children.is_empty() { vec![XmlNode::Text { text: expr.clone() }] } else { children.clone() };
                    rebuilt.push(XmlNode::Element { name: name.clone(), attrs: kept, children: text });
                }
                other => rebuilt.push(other.clone()),
            }
        }
        dependents.push((cell.path.clone(), cell.node.clone(), XmlNode::Element { name: name.clone(), attrs: attrs.clone(), children: rebuilt }, old_value));
    }
    Ok(dependents)
}

pub fn old_children_spell_master(children: &[XmlNode], scope: &[(String, String)], namespace: &str) -> Result<bool, String> {
    for child in children {
        let child_scope = namespace_scope(scope, child);
        if let XmlNode::Element { children: text, .. } = child {
            if element_matches(child, &child_scope, &[namespace], "f")? {
                return Ok(text.iter().any(|node| matches!(node, XmlNode::Text { text } if !text.is_empty())));
            }
        }
    }
    Ok(false)
}

