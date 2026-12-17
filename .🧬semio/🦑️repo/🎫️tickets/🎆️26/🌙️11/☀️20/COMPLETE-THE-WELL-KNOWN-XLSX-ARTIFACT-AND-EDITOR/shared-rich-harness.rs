#![allow(dead_code)]
use std::sync::atomic::{AtomicUsize,Ordering};
extern crate self as semio_s_artifact_stdio_xml;
extern crate self as semio_s_artifact_stdio_zip;
pub mod schema { pub mod snapshot {
 #[derive(Clone,Debug)] pub struct XmlAttr{pub name:String,pub value:String}
 #[derive(Clone,Debug)] pub enum XmlNode{Element{name:String,attrs:Vec<XmlAttr>,children:Vec<XmlNode>},Text{text:String}}
}}
use schema::snapshot::{XmlNode,XmlAttr};
#[path="__QUALIFIED__"] mod qualified;
pub use qualified::{WorksheetNamespaceCursor,WorksheetQualifiedNameCursor};
#[path="__RICH__"] pub mod rich_string_cursor;
const SPREADSHEETML_NAMESPACES:[&str;2]=["urn:s","urn:x"];
#[derive(Default)] struct Opc{relationship:bool}
struct Doc{root:Option<XmlNode>}
struct Part{document:Doc}
struct XlsxSnapshot{opc:Opc,xml_parts:Vec<Part>}
static SCANS:AtomicUsize=AtomicUsize::new(0);
#[derive(Clone,Copy,Debug,Default)] struct WorksheetRelationshipCursor;
impl WorksheetRelationshipCursor{
 fn advance_type_suffix(&mut self,_:&Opc,_:&[u8],_:&str,grant:usize)->(usize,bool){SCANS.fetch_add(1,Ordering::SeqCst);(usize::from(grant>0),grant>0)}
 fn target<'a>(&self,o:&'a Opc)->Option<&'a str>{o.relationship.then_some("s")}
}
pub mod opc {
 #[derive(Clone,Copy,Debug,Default)] pub struct RelationshipTargetCursor;
 impl RelationshipTargetCursor {
  pub fn required_capacity(_:&[u8],_:&str)->usize{1}
  pub fn advance(&mut self,_:&[u8],_:&str,b:&mut [u8],remaining:&mut usize)->bool{if *remaining==0{return false}b[0]=b's';*remaining-=1;true}
  pub fn result_range(&self,_:usize)->Option<std::ops::Range<usize>>{Some(0..1)}
 }
}
#[derive(Clone,Copy,Debug,Default)] struct WorksheetPartCursor{found:bool}
impl WorksheetPartCursor {
 fn advance(&mut self,s:&XlsxSnapshot,_:&[u8],grant:usize)->(usize,bool){if grant==0{return(0,false)}self.found=!s.xml_parts.is_empty();(1,true)}
 fn part_index(&self)->Option<usize>{self.found.then_some(0)}
}
__SHEETS__
#[path="candidate-test.rs"] mod table;
use table::{SharedRichCursor,SharedRichStatus};
fn a(n:&str,v:&str)->XmlAttr{XmlAttr{name:n.into(),value:v.into()}}
fn el(n:&str,attrs:Vec<XmlAttr>,children:Vec<XmlNode>)->XmlNode{XmlNode::Element{name:n.into(),attrs,children}}
fn fixture()->XlsxSnapshot{XlsxSnapshot{opc:Opc{relationship:true},xml_parts:vec![Part{document:Doc{root:Some(el("sst",vec![a("xmlns","urn:s")],vec![
 el("si",vec![a("xmlns","urn:x")],vec![el("t",vec![],vec![])]),
 el("si",vec![],vec![el("t",vec![],vec![]),el("r",vec![],vec![el("t",vec![],vec![])])]),
 el("si",vec![],vec![el("t",vec![],vec![])])
]))}}]}}
fn run(snapshot:&XlsxSnapshot,index:usize)->(Vec<SharedRichStatus>,usize){
 let mut c=SharedRichCursor::new(snapshot,b"book", "urn:s",index).unwrap();let mut path=[0];let mut statuses=Vec::new();let mut at_select=None;
 for turn in 1..10000 {let (used,s)=c.advance(&mut path,1).unwrap();assert!(used<=1);
  match s {SharedRichStatus::Progress=>{},SharedRichStatus::Selected=>{at_select=Some(SCANS.load(Ordering::SeqCst));statuses.push(s)},SharedRichStatus::Complete=>{if let Some(n)=at_select{assert_eq!(SCANS.load(Ordering::SeqCst),n)}return(statuses,turn)},_=>statuses.push(s)}
 }
 panic!("did not finish")
}
fn main(){
 let s=fixture();let mut probe=SharedRichCursor::new(&s,b"book","urn:s",0).unwrap();let mut empty=[];assert_eq!(probe.advance(&mut empty,1).unwrap().1,SharedRichStatus::Progress);assert_eq!(probe.advance(&mut empty,1).unwrap().1,SharedRichStatus::NeedPathBytes(1));assert!(probe.selected_entry().is_none());let (result,turns)=run(&s,0);
 assert_eq!(result,vec![SharedRichStatus::Selected,SharedRichStatus::Text(rich_string_cursor::RichTextPath::Direct(0)),SharedRichStatus::Text(rich_string_cursor::RichTextPath::Run(1,0))]);
 println!("matched index 0 with mixed namespaces, turns {}",turns);
 let (result,turns)=run(&s,1);assert_eq!(result,vec![SharedRichStatus::Selected,SharedRichStatus::Text(rich_string_cursor::RichTextPath::Direct(0))]);println!("matched index 1 turns {}",turns);
 assert_eq!(run(&s,2).0,vec![SharedRichStatus::IndexOutOfBounds]);
 let no=XlsxSnapshot{opc:Opc{relationship:false},xml_parts:vec![]};assert_eq!(run(&no,0).0,vec![SharedRichStatus::MissingRelationship]);
 let no=XlsxSnapshot{opc:Opc{relationship:true},xml_parts:vec![]};assert_eq!(run(&no,0).0,vec![SharedRichStatus::MissingTable]);
 assert!(SharedRichCursor::new(&s,b"book","urn:wrong",0).is_err());
 println!("out-of-bounds, missing relationship/table, namespace and no reselection passed");
}
