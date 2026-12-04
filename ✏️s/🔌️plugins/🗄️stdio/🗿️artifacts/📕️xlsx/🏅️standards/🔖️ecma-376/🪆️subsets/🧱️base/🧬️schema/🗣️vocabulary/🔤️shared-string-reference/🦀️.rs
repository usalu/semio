//! 🔤️ SpreadsheetML shared-string reference renumbering.

use super::{element_matches, namespace_scope};
use semio_s_artifact_stdio_xml::schema::diff::{XmlChildModified, XmlChildrenDiff, XmlElementDiff, XmlNodeDiff};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;

fn reference_children_leaf(modified: Vec<XmlChildModified>) -> XmlNodeDiff {
    XmlNodeDiff::Element(XmlElementDiff { name: None, attributes: None, children: Some(XmlChildrenDiff { removed: Vec::new(), modified, added: Vec::new() }) })
}

/// 🔀️ The element diff that renumbers every shared-string reference under `node` through `shift`; `None` when no reference moves.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn shift_shared_string_references(node: &XmlNode, scope: &[(String, String)], namespace: &str, shift: &dyn Fn(usize) -> usize) -> Result<Option<XmlNodeDiff>, String> {
    let node_scope = namespace_scope(scope, node);
    let is_cell = element_matches(node, &node_scope, &[namespace], "c")?;
    let XmlNode::Element { attrs, children, .. } = node else { return Ok(None) };
    if is_cell {
        if !attrs.iter().any(|attr| attr.name == "t" && attr.value == "s") {
            return Ok(None);
        }
        let mut modified = Vec::new();
        for (value_index, child) in children.iter().enumerate() {
            if !element_matches(child, &namespace_scope(&node_scope, child), &[namespace], "v")? {
                continue;
            }
            let XmlNode::Element { children: values, .. } = child else { continue };
            let text: String = values.iter().filter_map(|value| match value {
                XmlNode::Text { text } | XmlNode::CData { text } => Some(text.as_str()),
                _ => None,
            }).collect();
            let index = text.trim().parse::<usize>().map_err(|_| format!("shared-string cell value {text:?} is not an integer"))?;
            let shifted = shift(index);
            let mut texts = Vec::new();
            if shifted != index {
                let mut first = true;
                for (text_index, value) in values.iter().enumerate() {
                    let replacement = if first { shifted.to_string() } else { String::new() };
                    let diff = match value {
                        XmlNode::Text { .. } => XmlNodeDiff::Text { text: Some(replacement) },
                        XmlNode::CData { .. } => XmlNodeDiff::Replace { node: Some(XmlNode::CData { text: replacement }) },
                        _ => continue,
                    };
                    first = false;
                    texts.push(XmlChildModified { index: text_index, diff });
                }
            }
            if !texts.is_empty() {
                modified.push(XmlChildModified { index: value_index, diff: reference_children_leaf(texts) });
            }
        }
        return Ok((!modified.is_empty()).then(|| reference_children_leaf(modified)));
    }
    let mut nested = Vec::new();
    for (index, child) in children.iter().enumerate() {
        if let Some(diff) = shift_shared_string_references(child, &node_scope, namespace, shift)? {
            nested.push(XmlChildModified { index, diff });
        }
    }
    Ok((!nested.is_empty()).then(|| reference_children_leaf(nested)))
}
