#![allow(dead_code, private_interfaces)]
#[derive(Clone, Debug, PartialEq, Eq)] pub struct XmlAttr { pub name:String, pub value:String }
#[derive(Clone, Debug, PartialEq, Eq)] pub enum XmlNode { Element { name:String, attrs:Vec<XmlAttr>, children:Vec<XmlNode> }, Text { text:String } }
#[derive(Clone, Debug)] pub enum XmlNodeDiff { Element(XmlElementDiff), Text { text:Option<String> }, Replace { node:Option<XmlNode> } }
#[derive(Clone, Debug, Default)] pub struct XmlElementDiff { pub name:Option<String>,pub attributes:Option<XmlAttributesDiff>,pub children:Option<XmlChildrenDiff> }
#[derive(Clone, Debug, Default)] pub struct XmlAttributesDiff { pub removed:Vec<String>,pub modified:Vec<XmlAttrModified>,pub added:Vec<XmlAttrAdded>,pub order:Vec<String> }
#[derive(Clone, Debug)] pub struct XmlAttrModified { pub name:String,pub value:String }
#[derive(Clone, Debug)] pub struct XmlAttrAdded { pub name:String,pub value:String }
#[derive(Clone, Debug, Default)] pub struct XmlChildrenDiff { pub removed:Vec<usize>,pub modified:Vec<XmlChildModified>,pub added:Vec<XmlChildAdded> }
#[derive(Clone, Debug)] pub struct XmlChildModified { pub index:usize,pub diff:XmlNodeDiff }
#[derive(Clone, Debug)] pub struct XmlChildAdded { pub index:usize,pub item:XmlNode }
#[derive(Debug)] pub struct MutationApplyError { code:&'static str, message:&'static str }
impl MutationApplyError { fn new(code:&'static str,message:&'static str)->Self { Self { code,message } } }
type MutationApplyResult<T>=Result<T,MutationApplyError>;
/* VALIDATE */
/* ATTRS */
fn apply_node(node:&XmlNode,diff:&XmlNodeDiff)->XmlNode { match (node,diff) {
    (_,XmlNodeDiff::Replace { node:Some(replacement) }) => replacement.clone(),
    (XmlNode::Element { name,attrs,children },XmlNodeDiff::Element(diff)) => XmlNode::Element { name:diff.name.clone().unwrap_or_else(|| name.clone()),attrs:diff.attributes.as_ref().map_or_else(||attrs.clone(),|change|apply_attrs_diff(attrs,change)),children:diff.children.as_ref().map_or_else(||children.clone(),|change|change.apply_children(children).unwrap()) },
    _=>panic!("unsupported test diff"),
} }
impl XmlChildrenDiff { fn apply_children(&self,base:&[XmlNode])->MutationApplyResult<Vec<XmlNode>> { let mut out=base.to_vec(); for edit in &self.modified {out[edit.index]=apply_node(&out[edit.index],&edit.diff)} let mut removed=self.removed.clone();removed.sort_unstable();for index in removed.iter().rev(){out.remove(*index);} let mut added=self.added.clone();added.sort_by_key(|item|item.index);for edit in added{out.insert(edit.index,edit.item);}Ok(out) } }
mod patch_view { /* SOURCE */ }
