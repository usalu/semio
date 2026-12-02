#![allow(dead_code, private_interfaces)]
use std::collections::HashMap;
#[derive(Clone, Debug, PartialEq)] pub struct XmlAttr { pub name: String, pub value: String }
#[derive(Clone, Debug, PartialEq)] pub enum XmlNode { Element { name: String, attrs: Vec<XmlAttr>, children: Vec<XmlNode> }, Text { text: String }, CData { text: String }, Comment { text: String }, ProcessingInstruction { target: String, data: String } }
#[derive(Clone, Debug)] pub enum XmlNodeDiff { Element(XmlElementDiff), Text { text: Option<String> }, Replace { node: Option<XmlNode> } }
#[derive(Clone, Debug)] pub struct XmlElementDiff { name: Option<String>, attributes: Option<()>, children: Option<XmlChildrenDiff> }
#[derive(Clone, Debug, Default)] pub struct XmlChildrenDiff { removed: Vec<usize>, modified: Vec<XmlChildModified>, added: Vec<XmlChildAdded> }
#[derive(Clone, Debug)] pub struct XmlChildModified { index: usize, diff: XmlNodeDiff }
#[derive(Clone, Debug)] pub struct XmlChildAdded { index: usize, item: XmlNode }
pub struct Document { root: Option<XmlNode> }
pub struct XmlPart { document: Document }
pub struct XlsxSnapshot { opc: bool, xml_parts: Vec<XmlPart> }
const SPREADSHEETML_NAMESPACES: [&str; 2] = ["http://schemas.openxmlformats.org/spreadsheetml/2006/main", "http://purl.oclc.org/ooxml/spreadsheetml/main"];
const OFFICE_RELATIONSHIP_NAMESPACES: [&str; 2] = ["r", "r2"];
#[derive(Clone, Copy, Debug, Default)] struct WorksheetRelationshipCursor;
impl WorksheetRelationshipCursor {
    fn advance_type_suffix(&mut self, _: &bool, _: &[u8], _: &str, _: usize) -> (usize, bool) { (1, true) }
    fn target<'a>(&self, opc: &'a bool) -> Option<&'a [u8]> { if *opc { Some(b"path") } else { None } }
}
#[derive(Clone, Copy, Debug, Default)] struct RelationshipTargetCursor;
impl RelationshipTargetCursor {
    fn required_capacity(_: &[u8], _: &[u8]) -> usize { 4 }
    fn advance(&mut self, _: &[u8], _: &[u8], buffer: &mut [u8], remaining: &mut usize) -> bool { buffer[..4].copy_from_slice(b"path"); *remaining -= 1; true }
    fn result_range(&self, _: usize) -> Option<std::ops::Range<usize>> { Some(0..4) }
}
#[derive(Clone, Copy, Debug, Default)] struct WorksheetPartCursor { selected: bool }
impl WorksheetPartCursor {
    fn advance(&mut self, _: &XlsxSnapshot, path: &[u8], _: usize) -> (usize, bool) { assert_eq!(path, b"path"); self.selected = true; (1, true) }
    fn part_index(&self) -> Option<usize> { self.selected.then_some(0) }
}
fn workbook_path(_: &XlsxSnapshot) -> Result<String, String> { Ok("xl/workbook.xml".into()) }
fn shared_string_table_error(error: &'static str, _: Option<&str>) -> String { error.into() }
#[derive(Clone, Debug, PartialEq)] pub struct XlsxCellAddress { part_path: String, node_path: Vec<usize>, namespace_uri: String, local_name: String, revision: String }
#[derive(Clone, Debug, PartialEq)] pub struct XlsxWorksheetAddress { part_path: String, node_path: Vec<usize>, namespace_uri: String, local_name: String, revision: String }
/* VOCAB */
mod cell_address {
    use super::*;
    mod shared_string_index { /* INDEX */ }
    mod shared_string_table { /* TABLE */ }
    use shared_string_table::{RevisionSharedStringEntryCursor, RevisionSharedStringEntryStatus, RevisionSharedStringEntryStorage};
    /* CORE */
    /* NAME */
    /* ATTRIBUTE */
    /* INDEX_CURSOR */
    /* REVISION */
    /* ADDRESS */
}
mod xml_edits { use super::*; use super::cell_address::XmlRevisionView; /* PATCH */ }
#[cfg(test)] mod tests {
    use super::*; use cell_address::*; use xml_edits::*;
    fn attr(name: &str, value: &str) -> XmlAttr { XmlAttr { name: name.into(), value: value.into() } }
    fn el(name: &str, attrs: Vec<XmlAttr>, children: Vec<XmlNode>) -> XmlNode { XmlNode::Element { name: name.into(), attrs, children } }
    fn text(value: &str) -> XmlNode { XmlNode::Text { text: value.into() } }
    fn shared(index: &str) -> XmlNode { el("c", vec![attr("t","s")], vec![el("v", vec![], vec![text(index)])]) }
    fn base() -> XmlNode { el("worksheet",vec![attr("xmlns",SPREADSHEETML_NAMESPACES[0])],vec![el("sheetData",vec![],vec![el("row",vec![],vec![shared("0"),el("c",vec![],vec![]),shared("1")]),el("row",vec![],vec![shared("0")])])]) }
    fn snapshot(value: &str) -> XlsxSnapshot { XlsxSnapshot { opc: true, xml_parts: vec![XmlPart { document: Document { root: Some(el("sst",vec![attr("xmlns",SPREADSHEETML_NAMESPACES[0])],vec![el("si",vec![],vec![text("zero")]),el("si",vec![],vec![text(value)])])) } }] } }
    fn wrap(path: &[usize], mut diff: XmlNodeDiff) -> XmlNodeDiff { for index in path.iter().rev() { diff = XmlNodeDiff::Element(XmlElementDiff { name: None, attributes: None, children: Some(XmlChildrenDiff { modified: vec![XmlChildModified { index: *index, diff }], ..Default::default() }) }); } diff }
    fn structural(removed: Vec<usize>, added: Vec<XmlChildAdded>) -> XmlNodeDiff { XmlNodeDiff::Element(XmlElementDiff { name: None, attributes: None, children: Some(XmlChildrenDiff { removed, modified: vec![], added }) }) }
    fn applied(node: &XmlNode, diff: &XmlNodeDiff) -> XmlNode {
        match (node, diff) {
            (_, XmlNodeDiff::Replace { node: Some(replacement) }) => replacement.clone(),
            (XmlNode::Element { name, attrs, children }, XmlNodeDiff::Element(diff)) => {
                let mut next=children.clone();
                if let Some(changes)=&diff.children { for edit in &changes.modified { next[edit.index]=applied(&next[edit.index],&edit.diff); } for index in changes.removed.iter().rev() { next.remove(*index); } for edit in &changes.added { next.insert(edit.index,edit.item.clone()); } }
                el(name,attrs.clone(),next)
            },
            _ => panic!("unsupported patch"),
        }
    }
    fn check(patch: XmlNodeDiff, target: &[usize]) {
        let source=base(); let actual=applied(&source,&patch); let view=WorksheetXmlPatchView::new(&source,&patch).unwrap();
        let data=snapshot("one");
        assert_eq!(worksheet_address_in(&data,"xl/worksheets/sheet1.xml",&actual,vec![0]).unwrap(),worksheet_address_in_view(&data,"xl/worksheets/sheet1.xml",&view,vec![0]).unwrap());
        let direct=cell_address_in(&data,"xl/worksheets/sheet1.xml",&actual,target.to_vec()).unwrap();
        let borrowed=cell_address_in_view(&data,"xl/worksheets/sheet1.xml",&view,target.to_vec()).unwrap();
        assert_eq!(direct,borrowed);
        assert_eq!(borrowed.namespace_uri,SPREADSHEETML_NAMESPACES[0]); assert_eq!(borrowed.local_name,"c");
        let changed=snapshot("changed");
        let changed_direct=cell_address_in(&changed,"xl/worksheets/sheet1.xml",&actual,target.to_vec()).unwrap();
        let changed_borrowed=cell_address_in_view(&changed,"xl/worksheets/sheet1.xml",&view,target.to_vec()).unwrap();
        assert_eq!(changed_direct,changed_borrowed); assert_ne!(borrowed.revision,changed_borrowed.revision);
    }
    #[test] fn complete_addresses_match_after_replacement_insertion_and_removal() {
        check(wrap(&[0,0,0],XmlNodeDiff::Replace { node: Some(shared("1")) }), &[0,0,0]);
        check(wrap(&[0],structural(vec![],vec![XmlChildAdded { index: 0, item: el("row",vec![],vec![shared("1")]) }])), &[0,0,0]);
        check(wrap(&[0,0],structural(vec![1],vec![])), &[0,0,1]);
    }
}
