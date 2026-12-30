import subprocess
from pathlib import Path
base=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base')
v=base/'🧬️schema/🗣️vocabulary'
qualified=(v/'🏷️qualified-names/🦀️.rs').read_text().split('use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;',1)[1]
revision=(v/'🧭️revision/🦀️.rs').read_text();revision=revision[revision.index('pub trait XmlRevisionView'):revision.index('/// 🔤️ A resumable length-prefixed')]
codec=(v/'📅️iso-date/🦀️.rs').read_text().split('#[cfg(test)]')[0].replace('//!','//',1)
literal=(base/'✏️editor/🧵️retained-source/reference-literal.rs').read_text().replace('//!','//',1).split('\n',2)[2].split('#[cfg(test)]')[0]
command=(base/'✏️editor/🎮️commands/numeric-reference-lookup.rs').read_text()
owner=(base/'✏️editor/🧵️retained-source/workbook-source.rs').read_text()
def extract(s, marker):
 start=s.index(marker);i=s.index('{',start)+1;depth=1
 while depth:
  if s[i]=='{':depth+=1
  if s[i]=='}':depth-=1
  i+=1
 return s[start:i]
methods=extract(command,'    pub fn advance_with_epoch(')+'\n'+extract(command,'    fn advance_inner(')
source_methods=extract(owner,'    pub fn matches_read(')+'\n'+extract(owner,'    pub fn epoch(')
support=r'''
use std::{sync::Arc,mem::size_of};
#[derive(Clone,Debug)] pub struct XmlAttr { pub name:String,pub value:String }
#[derive(Clone,Debug)] pub enum XmlNode { Element { name:String,attrs:Vec<XmlAttr>,children:Vec<XmlNode> },Text{text:String},CData{text:String} }
extern crate self as semio_s_artifact_stdio_xlsx_base_model;
extern crate self as semio_s_artifact_stdio_xlsx_base_worksheet_source;
mod standards { pub mod v_ecma_376 { pub mod subsets { pub mod base { pub mod schema { pub mod vocabulary {
 pub use crate::{WorksheetQualifiedNameCursor,WorksheetNamespaceCursor};
 pub mod iso_date { pub use crate::{parse_xlsx_iso_date,XlsxIsoEpoch}; }
 pub mod revision { pub use crate::{XmlNode,XmlRevisionView,MaterializedRevisionView}; }
}}}}}}
#[derive(Debug)] pub struct ValueError;
impl ValueError { fn invariant(_: &str)->Self{Self} }
#[derive(Debug)] pub struct OriginalTurnFailure;
impl From<ValueError> for OriginalTurnFailure { fn from(_:ValueError)->Self{Self} }
#[derive(Clone,Copy)] struct Binding;
impl Binding { fn matches(&self,_:&StepContext<'_>)->bool{true} }
struct Part { document:Document } struct Document { root:Option<XmlNode> }
struct XlsxSnapshot { xml_parts:Vec<Part> }
struct OriginalWorksheetRead { snapshot:Arc<XlsxSnapshot> }
impl OriginalWorksheetRead { fn lease(&self)->Option<(usize,u16,u64)>{Some((1,2,3))} fn snapshot(&self)->&XlsxSnapshot{&self.snapshot} }
struct Parent; impl Parent {fn validate_borrowed_context(&self,_:&StepContext<'_>)->Result<(),ValueError>{Ok(())}}
struct StepContext<'a>{ready:bool,_l:std::marker::PhantomData<&'a()>}
impl StepContext<'_>{fn original_source_parent(&self)->Result<Parent,ValueError>{Ok(Parent)}}
mod array_input { use super::*; pub fn paid_input_step(cx:&mut StepContext<'_>,_:usize,_:u8,f:impl FnOnce())->Result<bool,OriginalTurnFailure>{if !cx.ready{return Ok(false)} f();Ok(true)} }
#[derive(Clone,Copy)] struct Proof<'a>(&'a OriginalWorksheetRead);
impl<'a> Proof<'a>{fn authenticated_read(self,_:u64,_:[u8;32],_:&Arc<XlsxSnapshot>,_:&StepContext<'_>)->Result<&'a OriginalWorksheetRead,ValueError>{Ok(self.0)}}
pub mod workbook_source { use super::*;
 pub struct WorkbookSource<'a>{pub(super) proof:Proof<'a>,pub(super) generation:u64,pub(super) revision:[u8;32],pub(super) owner:&'a Arc<XlsxSnapshot>,pub(super) settled:bool,pub(super) epoch_result:Option<XlsxIsoEpoch>}
 impl WorkbookSource<'_>{fn current(&self,_:&StepContext<'_>)->Result<&XlsxSnapshot,ValueError>{Ok(self.proof.0.snapshot())}
 SOURCE_METHODS
 }}
struct NumericPreview;
impl NumericPreview {
 fn parser_identity(&self,_:&OriginalWorksheetRead,_:u64,_:[u8;32],_:&Arc<XlsxSnapshot>,_:&StepContext<'_>)->Result<(usize,usize),ValueError>{Ok((4,5))}
 fn reference_part(&self,_:&OriginalWorksheetRead,_:u64,_:[u8;32],_:&Arc<XlsxSnapshot>,_:&StepContext<'_>)->Result<usize,ValueError>{Ok(0)}
}
struct ReferenceCursor;
impl ReferenceCursor {fn current(&self,_:&OriginalWorksheetRead,_:u64,_:[u8;32],_:&Arc<XlsxSnapshot>,_:&NumericPreview,_:&StepContext<'_>)->Result<(),ValueError>{Ok(())}}
#[derive(PartialEq)] enum ReferenceLocation{Cell([usize;3])}
struct Namespace; impl Namespace{fn namespace<'a>(&self,_:&'a XmlNode)->Option<&'a str>{Some("http://schemas.openxmlformats.org/spreadsheetml/2006/main")}}
struct ReferenceLookup{snapshot:usize,part:usize,formula:(usize,usize),cursor:Namespace}
impl ReferenceLookup{fn location(&self)->ReferenceLocation{ReferenceLocation::Cell([0,0,0])}}
#[derive(Debug,PartialEq)] enum ReferenceLiteral{Progress,Done}
struct ReferenceLiteralCursor{binding:Binding,lease:(usize,u16,u64),snapshot:usize,part:usize,path:[usize;3],settled:bool,cursor:LiteralCellCursor}
impl ReferenceLiteralCursor {
 fn demand()->usize{size_of::<LiteralCellCursor>()}
 fn status(&self)->ReferenceLiteral{if self.cursor.status()==LiteralStatus::Progress{ReferenceLiteral::Progress}else{ReferenceLiteral::Done}}
 COMMAND_METHODS
}
fn e(name:&str,attrs:Vec<XmlAttr>,children:Vec<XmlNode>)->XmlNode{XmlNode::Element{name:name.into(),attrs,children}}
'''
test=r'''
#[test] fn exact_original_epoch_handoff(){
 let root=e("worksheet",vec![XmlAttr{name:"xmlns".into(),value:"http://schemas.openxmlformats.org/spreadsheetml/2006/main".into()}],
 vec![e("sheetData",vec![],vec![e("row",vec![],vec![e("c",vec![XmlAttr{name:"t".into(),value:"d".into()}],vec![e("v",vec![],vec![XmlNode::Text{text:"2025-03-04".into()}])])])])]);
 let owner=Arc::new(XlsxSnapshot{xml_parts:vec![Part{document:Document{root:Some(root)}}]});let read=OriginalWorksheetRead{snapshot:owner.clone()};
 let other=OriginalWorksheetRead{snapshot:owner.clone()};let snapshot=std::ptr::from_ref(read.snapshot()) as usize;
 let lookup=ReferenceLookup{snapshot,part:0,formula:(4,5),cursor:Namespace};let preview=NumericPreview;let reference=ReferenceCursor;
 let mut literal=ReferenceLiteralCursor{binding:Binding,lease:(1,2,3),snapshot,part:0,path:[0,0,0],settled:true,cursor:LiteralCellCursor::new([0,0,0])};
 let mut source=workbook_source::WorkbookSource{proof:Proof(&read),generation:0,revision:[0;32],owner:&owner,settled:true,epoch_result:None};
 let mut cx=StepContext{ready:true,_l:std::marker::PhantomData};
 assert!(!literal.advance_with_epoch(&read,0,[0;32],&owner,&preview,&reference,&lookup,&source,&mut cx).unwrap());
 source.epoch_result=Some(XlsxIsoEpoch::Calendar1900);source.proof=Proof(&other);
 assert!(literal.advance_with_epoch(&read,0,[0;32],&owner,&preview,&reference,&lookup,&source,&mut cx).is_err());
 source.proof=Proof(&read);
 for _ in 0..10000 { literal.advance_with_epoch(&read,0,[0;32],&owner,&preview,&reference,&lookup,&source,&mut cx).unwrap();if literal.status()!=ReferenceLiteral::Progress{break} }
 assert_eq!(literal.cursor.status(),LiteralStatus::Number(45720.0));
}
'''
support=support.replace('SOURCE_METHODS',source_methods).replace('COMMAND_METHODS',methods)
out=Path(__file__).parent/'🗑️generated/iso-date-handoff-native'
r=subprocess.run(['rustc','--crate-name','iso_handoff','--edition','2021','--test','-','-o',str(out)],input=support+qualified+revision+codec+literal+test,text=True,capture_output=True)
if r.returncode:print(r.stderr);raise SystemExit(r.returncode)
r=subprocess.run([str(out)],capture_output=True,text=True);print(r.stdout);print(r.stderr);raise SystemExit(r.returncode)
