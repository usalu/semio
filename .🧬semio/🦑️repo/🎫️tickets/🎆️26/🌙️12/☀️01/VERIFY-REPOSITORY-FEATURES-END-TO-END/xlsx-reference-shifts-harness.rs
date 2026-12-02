#![allow(dead_code)]
#[derive(Clone,Debug,PartialEq,Eq)] struct XmlAttr { name:String, value:String }
#[derive(Clone,Debug,PartialEq,Eq)] enum XmlNode { Element { name:String, attrs:Vec<XmlAttr>, children:Vec<XmlNode> }, Text { text:String } }
#[derive(Clone,Debug,PartialEq,Eq)] enum XmlNodeDiff { Element(XmlElementDiff), Text { text:Option<String> } }
#[derive(Clone,Debug,PartialEq,Eq)] struct XmlElementDiff { name:Option<String>, attributes:Option<()>, children:Option<XmlChildrenDiff> }
#[derive(Clone,Debug,PartialEq,Eq)] struct XmlChildrenDiff { removed:Vec<usize>, modified:Vec<XmlChildModified>, added:Vec<()> }
#[derive(Clone,Debug,PartialEq,Eq)] struct XmlChildModified { index:usize, diff:XmlNodeDiff }
const SML_NS:&str="http://schemas.openxmlformats.org/spreadsheetml/2006/main";
/* NAMESPACE */
mod shared_string_reference { /* SOURCE */ }
