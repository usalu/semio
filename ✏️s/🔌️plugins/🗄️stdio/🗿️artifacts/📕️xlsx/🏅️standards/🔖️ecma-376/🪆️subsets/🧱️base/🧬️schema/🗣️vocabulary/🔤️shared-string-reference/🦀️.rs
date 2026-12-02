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
            let mut texts = Vec::new();
            for (text_index, value) in values.iter().enumerate() {
                let XmlNode::Text { text } = value else { continue };
                let index = text.trim().parse::<usize>().map_err(|_| format!("shared-string cell value {text:?} is not an integer"))?;
                let shifted = shift(index);
                if shifted != index {
                    texts.push(XmlChildModified { index: text_index, diff: XmlNodeDiff::Text { text: Some(shifted.to_string()) } });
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

#[cfg(test)]
mod tests {
    use super::*;
    use semio_s_artifact_stdio_xml::schema::snapshot::XmlAttr;
    fn text(value: &str) -> XmlNode { XmlNode::Text { text: value.into() } }
    fn element(name: &str, attrs: Vec<XmlAttr>, children: Vec<XmlNode>) -> XmlNode { XmlNode::Element { name: name.into(), attrs, children } }
    fn attr(name: &str, value: &str) -> XmlAttr { XmlAttr { name: name.into(), value: value.into() } }
    fn leaf(changes: Vec<XmlChildModified>) -> XmlNodeDiff { XmlNodeDiff::Element(XmlElementDiff { name: None, attributes: None, children: Some(XmlChildrenDiff { removed: vec![], modified: changes, added: vec![] }) }) }
    #[test]
    fn renumbers_each_text_without_crossing_foreign_namespace_or_other_cells() {
        let root = element("worksheet", vec![attr("xmlns", super::super::SML_NS)], vec![
            element("c", vec![attr("t", "s")], vec![element("v", vec![], vec![text(" 3 "), text("4")]), element("v", vec![attr("xmlns", "urn:foreign")], vec![text("not-number")])]),
            element("c", vec![], vec![element("v", vec![], vec![text("not-number")])]),
        ]);
        let actual = shift_shared_string_references(&root, &[], super::super::SML_NS, &|n| n + 1).unwrap();
        let expected = leaf(vec![XmlChildModified { index: 0, diff: leaf(vec![XmlChildModified { index: 0, diff: leaf(vec![XmlChildModified { index: 0, diff: XmlNodeDiff::Text { text: Some("4".into()) } }, XmlChildModified { index: 1, diff: XmlNodeDiff::Text { text: Some("5".into()) } }]) }]) }]);
        assert_eq!(actual, Some(expected));
        assert_eq!(shift_shared_string_references(&root, &[], super::super::SML_NS, &|n| n).unwrap(), None);
    }
    #[test]
    fn preserves_invalid_reference_and_unbound_prefix_errors() {
        let invalid = element("c", vec![attr("xmlns", super::super::SML_NS), attr("t", "s")], vec![element("v", vec![], vec![text("bad")])]);
        assert_eq!(shift_shared_string_references(&invalid, &[], super::super::SML_NS, &|n| n).unwrap_err(), "shared-string cell value \"bad\" is not an integer");
        let unbound = element("missing:c", vec![], vec![]);
        assert_eq!(shift_shared_string_references(&unbound, &[], super::super::SML_NS, &|n| n).unwrap_err(), "unbound XML namespace prefix in element missing:c");
    }
}
