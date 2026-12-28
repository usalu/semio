//! 📑️ Workbook view and defined-name indexes across sheet insertion, removal and moves.

use super::{element_matches, namespace_scope};
use semio_s_artifact_stdio_xml::schema::{diff::{XmlAttrModified, XmlAttributesDiff, XmlChildModified, XmlChildrenDiff, XmlElementDiff, XmlNodeDiff}, snapshot::{XmlAttr, XmlNode}};

/// 🔢 Preserves the authored decimal spelling while changing a parsed positional index.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SheetIndexText {
    pub plus: bool,
    pub padding: usize,
    pub value: usize,
}

impl SheetIndexText {
    /// 🧾 Derives the retained spelling from the already parsed original and its new value.
    pub fn from_parsed(original: &str, old: usize, value: usize) -> Self {
        let plus = original.starts_with('+');
        let padding = original.len().saturating_sub(usize::from(plus) + decimal_digits(old));
        Self { plus, padding, value }
    }

    /// 📏 Confirms the same signed and zero-padded spelling after exact decimal parsing.
    pub fn matches_parsed(self, text: &str, parsed: usize) -> bool {
        parsed == self.value && text.starts_with('+') == self.plus
            && text.len() == usize::from(self.plus) + self.padding + decimal_digits(self.value)
    }
}

impl std::fmt::Display for SheetIndexText {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.plus { formatter.write_str("+")?; }
        let width = self.padding + decimal_digits(self.value);
        write!(formatter, "{:0width$}", self.value)
    }
}

fn decimal_digits(value: usize) -> usize {
    value.checked_ilog10().map_or(1, |exponent| exponent as usize + 1)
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
                if old > removed { attr.value = SheetIndexText::from_parsed(&attr.value, old, old - 1).to_string(); }
            }
        } else if views && element_matches(&child, &child_scope, &[namespace], "workbookView")? {
            let XmlNode::Element { attrs, .. } = &mut child else { unreachable!() };
            for attr in attrs.iter_mut().filter(|attr| matches!(attr.name.as_str(), "activeTab" | "firstSheet")) {
                let old = attr.value.parse::<usize>().map_err(|_| "invalid workbook-view sheet index".to_string())?;
                let new = if old > removed { old - 1 } else if old == removed { old.min(sheet_count - 2) } else { old };
                if old != new { attr.value = SheetIndexText::from_parsed(&attr.value, old, new).to_string(); }
            }
        }
        rewritten.push(child);
    }
    *children = rewritten;
    Ok((result != *node).then_some(result))
}

/// ➕️ Builds a sparse edit for workbook indexes affected by worksheet insertion.
pub fn insertion_metadata_diff(node: &XmlNode, parent_scope: &[(String, String)], namespace: &str, inserted: usize, sheet_count: usize) -> Result<Option<XmlNodeDiff>, String> {
    let scope = namespace_scope(parent_scope, node);
    let defined = element_matches(node, &scope, &[namespace], "definedNames")?;
    let views = element_matches(node, &scope, &[namespace], "bookViews")?;
    if !defined && !views { return Ok(None) }
    let XmlNode::Element { children, .. } = node else { return Err("workbook metadata is not an element".into()) };
    let mut modified = Vec::new();
    for (index, child) in children.iter().enumerate() {
        let child_scope = namespace_scope(&scope, child);
        let is_name = defined && element_matches(child, &child_scope, &[namespace], "definedName")?;
        let is_view = views && element_matches(child, &child_scope, &[namespace], "workbookView")?;
        if !is_name && !is_view { continue }
        let XmlNode::Element { attrs, .. } = child else { unreachable!() };
        let mut changes = Vec::new();
        for attr in attrs.iter().filter(|attr| if is_name { attr.name == "localSheetId" } else { matches!(attr.name.as_str(), "activeTab" | "firstSheet") }) {
            let old = attr.value.parse::<usize>().map_err(|_| "invalid workbook sheet index".to_string())?;
            if is_name && old >= sheet_count { return Err("defined-name sheet index is outside the workbook".into()); }
            if old >= inserted {
                let next = old.checked_add(1).ok_or("workbook sheet index overflow")?;
                changes.push((attr.name.as_str(), SheetIndexText::from_parsed(&attr.value, old, next).to_string()));
            }
        }
        if !changes.is_empty() {
            modified.push(XmlChildModified { index, diff: attributes_leaf(attrs, changes) });
        }
    }
    Ok((!modified.is_empty()).then_some(XmlNodeDiff::Element(XmlElementDiff {
        children: Some(XmlChildrenDiff { modified, ..Default::default() }),
        ..Default::default()
    })))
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

