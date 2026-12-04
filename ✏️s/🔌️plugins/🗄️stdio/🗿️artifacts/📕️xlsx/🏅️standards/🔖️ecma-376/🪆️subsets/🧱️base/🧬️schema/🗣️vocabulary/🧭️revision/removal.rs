//! 🌿 Borrowed worksheet revision with one physical row or cell removed.
use super::{XmlNode, XmlRevisionView, stable::StableRevisionView};

/// 📍 Physical child introduced by an array creation on a validated worksheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorksheetChildRemoval {
    Row { sheet_data: usize, row: usize },
    Cell { sheet_data: usize, row: usize, cell: usize },
}

/// 🧮 Projects one removal while preserving the original XML nodes and header order.
pub struct WorksheetRemovalView<'a> {
    root: &'a XmlNode,
    parent: &'a XmlNode,
    removed: usize,
    successor: Option<(&'a XmlNode, &'a str)>,
}

impl<'a> WorksheetRemovalView<'a> {
    /// 🔎 Locates the physical child. The caller validates its worksheet identity and contents.
    pub fn new(root: &'a XmlNode, removal: WorksheetChildRemoval) -> Result<Self, &'static str> {
        let (sheet_data, row, cell) = match removal {
            WorksheetChildRemoval::Row { sheet_data, row } => (sheet_data, row, None),
            WorksheetChildRemoval::Cell { sheet_data, row, cell } => (sheet_data, row, Some(cell)),
        };
        let sheet = children(root)?.get(sheet_data).ok_or("worksheet sheetData missing")?;
        let (parent, removed) = match cell {
            None => (sheet, row),
            Some(cell) => (children(sheet)?.get(row).ok_or("worksheet row missing")?, cell),
        };
        if removed >= children(parent)?.len() { return Err("worksheet removal child missing"); }
        Ok(Self { root, parent, removed, successor: None })
    }
    /// 🧷 Appends an already validated `r` value to a later original sibling's attributes.
    pub fn with_anchored_successor(root: &'a XmlNode, removal: WorksheetChildRemoval, successor: usize, value: &'a str) -> Result<Self, &'static str> {
        if !matches!(removal, WorksheetChildRemoval::Cell { .. }) { return Err("successor anchor requires cell removal"); }
        let mut view = Self::new(root, removal)?;
        if successor <= view.removed { return Err("successor must follow removed cell"); }
        let node = children(view.parent)?.get(successor).ok_or("successor cell missing")?;
        let XmlNode::Element { attrs, .. } = node else { return Err("successor cell is not an element"); };
        attrs.len().checked_add(1).ok_or("successor attribute count overflow")?;
        view.successor = Some((node, value)); Ok(view)
    }
}

impl<'a> XmlRevisionView for WorksheetRemovalView<'a> {
    type Node = &'a XmlNode;

    fn root(&self) -> Self::Node { self.root }

    fn header(&self, node: Self::Node) -> (&XmlNode, Option<usize>) {
        let count = children(node).ok().map(|children| children.len() - usize::from(std::ptr::eq(node, self.parent)));
        (node, count)
    }

    fn attribute_count(&self, node: Self::Node) -> Option<usize> {
        let XmlNode::Element { attrs, .. } = node else { return None; };
        Some(attrs.len() + usize::from(self.successor.is_some_and(|(target, _)| std::ptr::eq(node, target))))
    }

    fn attribute(&self, node: Self::Node, index: usize) -> Option<(&str, &str)> {
        let XmlNode::Element { attrs, .. } = node else { return None; };
        if let Some((target, value)) = self.successor { if std::ptr::eq(node, target) && index == attrs.len() { return Some(("r", value)); } }
        attrs.get(index).map(|a| (a.name.as_str(), a.value.as_str()))
    }

    fn child(&self, node: Self::Node, index: usize) -> Option<Self::Node> {
        let offset = usize::from(std::ptr::eq(node, self.parent) && index >= self.removed);
        children(node).ok()?.get(index.checked_add(offset)?)
    }
}

impl StableRevisionView for WorksheetRemovalView<'_> {}

fn children(node: &XmlNode) -> Result<&[XmlNode], &'static str> {
    match node {
        XmlNode::Element { children, .. } => Ok(children),
        _ => Err("worksheet removal descends through a non-element"),
    }
}
