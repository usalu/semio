//! 🔤️ Replaces shared-string text while preserving its formatting runs.

use super::*;
use xlsx_inferences::{cell_nodes::text_element, inventory::qualified_like};
use xlsx_model::vocabulary::{element_matches, encode_cell_text, namespace_scope};

/// ✍️ Writes the replacement text and preserves the original rich-string structure.
pub fn replace_shared_string_text(node: &mut XmlNode, scope: &[(String, String)], namespace: &str, value: &str) -> Result<(), String> {
    fn replace(node: &mut XmlNode, value: &str, replaced: &mut bool) {
        let XmlNode::Element { children, .. } = node else { return };
        let mut has_text = false;
        for child in children.iter_mut() {
            if let XmlNode::Text { text } | XmlNode::CData { text } = child {
                has_text = true;
                text.clear();
                if !*replaced {
                    text.push_str(value);
                    if matches!(child, XmlNode::CData { .. }) && value.contains("]]>") {
                        *child = XmlNode::Text { text: value.into() };
                    }
                    *replaced = true;
                }
            }
        }
        if !has_text && !*replaced {
            children.push(XmlNode::Text { text: value.into() });
            *replaced = true;
        }
    }
    let value = encode_cell_text(value);
    let mut replaced = false;
    if let XmlNode::Element { children, .. } = node {
        let mut index = 0;
        while index < children.len() {
            let child_scope = namespace_scope(scope, &children[index]);
            if element_matches(&children[index], &child_scope, &[namespace], "rPh")? || element_matches(&children[index], &child_scope, &[namespace], "phoneticPr")? { children.remove(index); continue; }
            if element_matches(&children[index], &child_scope, &[namespace], "t")? { replace(&mut children[index], &value, &mut replaced); }
            else if element_matches(&children[index], &child_scope, &[namespace], "r")? {
                if let XmlNode::Element { children: run, .. } = &mut children[index] {
                    for text in run {
                        if element_matches(text, &namespace_scope(&child_scope, text), &[namespace], "t")? { replace(text, &value, &mut replaced); }
                    }
                }
            }
            index += 1;
        }
    }
    if !replaced {
        if let XmlNode::Element { name, children, .. } = node {
            let mut index = children.len();
            for (position, child) in children.iter().enumerate() {
                if element_matches(child, &namespace_scope(scope, child), &[namespace], "r")? { index = position; break; }
            }
            children.insert(index, text_element(qualified_like(name, "t"), value.into_owned()));
        }
    }
    Ok(())
}

