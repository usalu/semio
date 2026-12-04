//! 📑️ Workbook view and defined-name indexes across sheet insertion, removal and moves.

use super::{element_matches, namespace_scope};
use semio_s_artifact_stdio_xml::schema::{diff::{XmlAttrModified, XmlAttributesDiff, XmlChildModified, XmlChildrenDiff, XmlElementDiff, XmlNodeDiff}, snapshot::{XmlAttr, XmlNode}};

fn reindexed_text(original: &str, value: usize) -> String {
    let (sign, digits) = original.strip_prefix('+').map_or(("", original), |digits| ("+", digits));
    let significant = digits.trim_start_matches('0');
    let padding = if significant.is_empty() { digits.len().saturating_sub(1) } else { digits.len() - significant.len() };
    format!("{sign}{}{value}", "0".repeat(padding))
}

/// ➖️ Rebases one workbook metadata element after removing a sheet.
pub fn removal_metadata(node: &XmlNode, parent_scope: &[(String, String)], namespace: &str, removed: usize, sheet_count: usize) -> Result<Option<XmlNode>, String> {
    let scope = namespace_scope(parent_scope, node);
    let defined = element_matches(node, &scope, &[namespace], "definedNames")?;
    let views = element_matches(node, &scope, &[namespace], "bookViews")?;
    if !defined && !views { return Ok(None) }
    let mut result = node.clone();
    let XmlNode::Element { children, .. } = &mut result else { return Err("workbook metadata is not an element".into()) };
    let mut rewritten = Vec::with_capacity(children.len());
    for mut child in std::mem::take(children) {
        let child_scope = namespace_scope(&scope, &child);
        if defined && element_matches(&child, &child_scope, &[namespace], "definedName")? {
            let XmlNode::Element { attrs, .. } = &mut child else { unreachable!() };
            if let Some(attr) = attrs.iter_mut().find(|attr| attr.name == "localSheetId") {
                let old = attr.value.parse::<usize>().map_err(|_| "invalid defined-name sheet index".to_string())?;
                if old >= sheet_count { return Err("defined-name sheet index is outside the workbook".into()) }
                if old == removed { continue }
                if old > removed { attr.value = reindexed_text(&attr.value, old - 1); }
            }
        } else if views && element_matches(&child, &child_scope, &[namespace], "workbookView")? {
            let XmlNode::Element { attrs, .. } = &mut child else { unreachable!() };
            for attr in attrs.iter_mut().filter(|attr| matches!(attr.name.as_str(), "activeTab" | "firstSheet")) {
                let old = attr.value.parse::<usize>().map_err(|_| "invalid workbook-view sheet index".to_string())?;
                let new = if old > removed { old - 1 } else if old == removed { old.min(sheet_count - 2) } else { old };
                if old != new { attr.value = reindexed_text(&attr.value, new); }
            }
        }
        rewritten.push(child);
    }
    *children = rewritten;
    Ok((result != *node).then_some(result))
}

/// ➕️ Rebases one workbook metadata element after inserting a sheet.
pub fn insertion_metadata(node: &XmlNode, parent_scope: &[(String, String)], namespace: &str, inserted: usize, sheet_count: usize) -> Result<Option<XmlNode>, String> {
    let scope = namespace_scope(parent_scope, node);
    let defined = element_matches(node, &scope, &[namespace], "definedNames")?;
    let views = element_matches(node, &scope, &[namespace], "bookViews")?;
    if !defined && !views { return Ok(None) }
    let mut result = node.clone();
    let XmlNode::Element { children, .. } = &mut result else { return Err("workbook metadata is not an element".into()) };
    for child in children {
        let child_scope = namespace_scope(&scope, child);
        let is_name = defined && element_matches(child, &child_scope, &[namespace], "definedName")?;
        let is_view = views && element_matches(child, &child_scope, &[namespace], "workbookView")?;
        if !is_name && !is_view { continue }
        let XmlNode::Element { attrs, .. } = child else { unreachable!() };
        for attr in attrs.iter_mut().filter(|attr| if is_name { attr.name == "localSheetId" } else { matches!(attr.name.as_str(), "activeTab" | "firstSheet") }) {
            let old = attr.value.parse::<usize>().map_err(|_| "invalid workbook sheet index".to_string())?;
            if is_name && old >= sheet_count { return Err("defined-name sheet index is outside the workbook".into()) }
            if old >= inserted { attr.value = reindexed_text(&attr.value, old.checked_add(1).ok_or_else(|| "workbook sheet index overflow".to_string())?); }
        }
    }
    Ok((result != *node).then_some(result))
}

fn attributes_leaf(attrs: &[XmlAttr], changes: Vec<(&str, String)>) -> XmlNodeDiff {
    XmlNodeDiff::Element(XmlElementDiff {
        name: None,
        attributes: Some(XmlAttributesDiff { order: attrs.iter().map(|attr| attr.name.clone()).collect(), modified: changes.into_iter().map(|(name, value)| XmlAttrModified { name: name.into(), value }).collect(), ..Default::default() }),
        children: None,
    })
}

/// 🧭️ The diff of the positional sheet references below workbook child `child` (`definedNames`, `bookViews`) after the sheets moved: each `localSheetId` and `activeTab` follows its sheet to `new_of_old`; `firstSheet` is a scroll position of the tab bar, not a sheet, and stays.
pub fn positional_references_leaf(child: &XmlNode, scope: &[(String, String)], namespace: &str, new_of_old: &[usize]) -> Result<Option<XmlNodeDiff>, String> {
    let XmlNode::Element { children, .. } = child else { return Ok(None) };
    let (item, attributes): (&str, &[&str]) = if element_matches(child, scope, &[namespace], "definedNames")? {
        ("definedName", &["localSheetId"])
    } else if element_matches(child, scope, &[namespace], "bookViews")? {
        ("workbookView", &["activeTab"])
    } else {
        return Ok(None);
    };
    let mut modified = Vec::new();
    for (index, node) in children.iter().enumerate() {
        let XmlNode::Element { attrs, .. } = node else { continue };
        let node_scope = namespace_scope(scope, node);
        if !element_matches(node, &node_scope, &[namespace], item)? {
            continue;
        }
        let changes: Vec<(&str, String)> = attributes
            .iter()
            .filter_map(|name| {
                let current = attrs.iter().find(|attr| attr.name == *name)?;
                let moved = *new_of_old.get(current.value.parse::<usize>().ok()?)?;
                (moved.to_string() != current.value).then(|| (*name, moved.to_string()))
            })
            .collect();
        if !changes.is_empty() {
            modified.push(XmlChildModified { index, diff: attributes_leaf(attrs, changes) });
        }
    }
    Ok((!modified.is_empty()).then(|| XmlNodeDiff::Element(XmlElementDiff { name: None, attributes: None, children: Some(XmlChildrenDiff { modified, ..Default::default() }) })))
}

