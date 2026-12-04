//! ♻ Projects one staged cell replacement over an immutable worksheet view.
use super::{XmlNode, XmlRevisionView, stable::StableRevisionView};

/// 🧮 Borrows the prior worksheet order and one whole replacement cell.
#[derive(Clone, Copy)]
pub struct WorksheetCellReplacementView<'node, V> {
    base: V,
    row: &'node XmlNode,
    replacement: &'node XmlNode,
    index: usize,
}

impl<'node, V: XmlRevisionView<Node = &'node XmlNode>> WorksheetCellReplacementView<'node, V> {
    /// 📍 Binds the replacement to the exact effective cell at a physical worksheet coordinate.
    pub fn new(
        base: V, [sheet_data, row, index]: [usize; 3],
        expected: &'node XmlNode, replacement: &'node XmlNode,
    ) -> Result<Self, &'static str> {
        let root = base.root();
        let data = base.child(root, sheet_data).ok_or("worksheet sheetData missing")?;
        let row = base.child(data, row).ok_or("worksheet row missing")?;
        let actual = base.child(row, index).ok_or("worksheet replacement cell missing")?;
        if !std::ptr::eq(actual, expected) {
            return Err("worksheet replacement has a different original cell");
        }
        if [root, data, row].into_iter().any(|ancestor| std::ptr::eq(replacement, ancestor)) {
            return Err("worksheet replacement would recursively contain its parent");
        }
        if !matches!((base.header(actual).0, replacement), (XmlNode::Element { .. }, XmlNode::Element { .. })) {
            return Err("worksheet replacement requires a cell element");
        }
        Ok(Self { base, row, replacement, index })
    }
}

impl<'node, V: XmlRevisionView<Node = &'node XmlNode>> XmlRevisionView for WorksheetCellReplacementView<'node, V> {
    type Node = &'node XmlNode;

    fn root(&self) -> Self::Node { self.base.root() }

    fn header(&self, node: Self::Node) -> (&XmlNode, Option<usize>) {
        if std::ptr::eq(node, self.replacement) {
            let XmlNode::Element { children, .. } = node else { unreachable!("replacement cell admitted as an element") };
            return (node, Some(children.len()));
        }
        self.base.header(node)
    }

    fn child(&self, node: Self::Node, index: usize) -> Option<Self::Node> {
        if std::ptr::eq(node, self.row) && index == self.index {
            return Some(self.replacement);
        }
        if std::ptr::eq(node, self.replacement) {
            let XmlNode::Element { children, .. } = node else { unreachable!("replacement cell admitted as an element") };
            return children.get(index);
        }
        self.base.child(node, index)
    }
}

impl<'node, V: StableRevisionView<Node = &'node XmlNode>> StableRevisionView
    for WorksheetCellReplacementView<'node, V>
{}
