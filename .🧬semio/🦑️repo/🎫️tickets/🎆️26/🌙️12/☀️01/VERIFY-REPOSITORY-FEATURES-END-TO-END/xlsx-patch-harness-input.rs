#[derive(Clone, Debug, PartialEq)] pub struct XmlAttr { name: String, value: String }
#[derive(Clone, Debug, PartialEq)] pub enum XmlNode { Element { name: String, attrs: Vec<XmlAttr>, children: Vec<XmlNode> }, Text { text: String } }
#[derive(Clone, Debug)] pub enum XmlNodeDiff { Element(XmlElementDiff), Text { text: Option<String> }, Replace { node: Option<XmlNode> } }
#[derive(Clone, Debug)] pub struct XmlElementDiff { name: Option<String>, attributes: Option<()>, children: Option<XmlChildrenDiff> }
#[derive(Clone, Debug)] pub struct XmlChildrenDiff { removed: Vec<usize>, modified: Vec<XmlChildModified>, added: Vec<XmlChildAdded> }
#[derive(Clone, Debug)] pub struct XmlChildModified { index: usize, diff: XmlNodeDiff }
#[derive(Clone, Debug)] pub struct XmlChildAdded { index: usize, item: XmlNode }
impl XmlChildrenDiff {
    fn apply_children(&self, base: &[XmlNode]) -> Result<Vec<XmlNode>, ()> {
        let mut children = base.to_vec();
        for change in &self.modified { children[change.index] = apply(&children[change.index], &change.diff); }
        for index in &self.removed { children.remove(*index); }
        for added in &self.added { children.insert(added.index, added.item.clone()); }
        Ok(children)
    }
}
fn apply(node: &XmlNode, diff: &XmlNodeDiff) -> XmlNode {
    match (node, diff) {
        (_, XmlNodeDiff::Replace { node: Some(replacement) }) => replacement.clone(),
        (XmlNode::Element { name, attrs, children }, XmlNodeDiff::Element(element)) => XmlNode::Element { name: name.clone(), attrs: attrs.clone(), children: element.children.as_ref().map_or_else(|| children.clone(), |changes| changes.apply_children(children).unwrap()) },
        _ => panic!("unsupported"),
    }
}
mod cell_address { use super::XmlNode; pub trait XmlRevisionView { type Node: Copy; fn root(&self) -> Self::Node; fn header(&self, node: Self::Node) -> (&XmlNode, Option<usize>); fn child(&self, node: Self::Node, index: usize) -> Option<Self::Node>; } }
mod xml_edits { /* SOURCE */ }
