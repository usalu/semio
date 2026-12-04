"""🧪 Exercise actual source-bound location with the live one-unit worksheet cursor."""
from pathlib import Path
import ast,shutil,subprocess,sys,tempfile
cache=Path.home()/".cache/uv/archive-v0";sys.path[:0]=[str(p) for p in cache.glob("*") if any((p/n/"__init__.py").is_file() for n in ("openpyxl","et_xmlfile"))]
from openpyxl import Workbook,load_workbook
book=Workbook(); sheet=book.active; sheet["A1"]=-25; sheet["C3"]="#DIV/0!";sheet["B5"]=True
assert [(r,c) in sheet._cells for r,c in [(1,1),(3,3),(2,2)]] == [True,True,False]
with tempfile.TemporaryDirectory(prefix="reference-oracle-",dir=Path(__file__).parent/"🗑️generated") as d:
 path=Path(d)/"oracle.xlsx";book.save(path);read=load_workbook(path,data_only=True).active
 assert (read["A1"].value,read["C3"].value,read["B5"].value,read["D7"].value)==(-25,"#DIV/0!",True,None)
ticket=Path(__file__).parent
repo=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx")
prior=ast.parse((ticket/"audit-xlsx-array-one-unit-real.py").read_text())
head=next(ast.literal_eval(n.value) for n in prior.body if isinstance(n,ast.Assign) and any(isinstance(t,ast.Name) and t.id=="head" for t in n.targets))
base=next(repo.glob("**/💡️inferences/🧭️cell-address/🦀️.rs")).parents[2]
address=(base/"💡️inferences/🧭️cell-address/🦀️.rs").read_text()
names=(base/"🗣️vocabulary/🏷️qualified-names/🦀️.rs").read_text()
names=names[names.index("/// 🏷️ Incrementally splits"):]
attrs=address[address.index("/// 🏷️ Resumable selection of a sheet"):address.index("/// 📄️ Resumable selection of the first named")]
v=(base/"🗣️vocabulary/🦀️.rs").read_text()
axis=v[v.index("/// 🧭️ Specifies which sheetData coordinate"):v.index("/// 🧭️ Visits the first qualified sheetData")]
revision=(base/"🗣️vocabulary/🧭️revision/🦀️.rs").read_text();view=revision[revision.index("pub trait XmlRevisionView"):revision.index("/// 🔤️ A resumable length-prefixed")]
cell=base/"💡️inferences/🧭️cell-address/🔎️worksheet-cells/🦀️.rs"
worker=next(repo.rglob("numeric-reference-lookup.rs")).read_text()
pure=next(repo.rglob("🧵️retained-source/reference-literal.rs")).read_text();pure=pure[pure.index("/// 🚦 Literal results"):]
worker=worker[worker.index("/// 🚦 Physical locations"):]
worker="\n".join(line for line in worker.splitlines() if not line.startswith("use semio_") and not line.startswith("use crate::retained_source::reference_literal"))
worker=worker.replace("super::super::","crate::")
head=head.replace("}, Text }","}, Text {text:String}, CData {text:String} }")
evaluator=next(repo.rglob("numeric-evaluator.rs")).read_text()
defs=evaluator[evaluator.index("/// 🚦 Preserves the calculator"):evaluator.index("impl NumericEvaluator{")]
direct=evaluator[evaluator.index("    /// 📏 Quotes a direct-reference"):evaluator.index("    fn current(",evaluator.index("    /// 📏 Quotes a direct-reference"))]
status=evaluator[evaluator.index("    fn current("):evaluator.index("    /// 📏 Quotes stack allocation")]
closing=evaluator[evaluator.index("    /// 📏 Quotes one sealing, stack item"):evaluator.rindex("}")]
evaluator_module="mod numeric_evaluator {use super::*;use parser::NumericValue;"+defs+"impl NumericEvaluator{"+direct+status+closing+"}}"
evaluator_module=evaluator_module.replace("super::numeric_reference::lookup::","crate::").replace("super::numeric_reference::ReferenceCursor","crate::ReferenceCursor").replace("super::NumericPreview","crate::NumericPreview")

shape=r"""
use std::{mem::size_of,sync::Arc,marker::PhantomData};
use worksheet_cells::{WorksheetCellCursor,WorksheetCellStatus};
#[derive(Clone,Copy,Debug,PartialEq)]enum NumericScalar{Number(f64),Boolean(bool),Empty}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]enum NumericScalarFailure{Excel(&'static str),Unresolved,Unsupported}
mod parser{#[derive(Clone,Copy,Debug,PartialEq)]pub enum NumericValue{Number(f64),Boolean(bool),Empty}}
struct NumericProgramIngress;impl NumericProgramIngress{fn evaluator_current(&self,_:&OriginalWorksheetRead,_:u64,_:[u8;32],_:&Arc<XlsxSnapshot>,_:&StepContext)->bool{true}}#[derive(Clone,Copy)]struct NumericInstruction;

#[derive(Debug)]struct ValueError;
impl ValueError{fn invariant(_:&'static str)->Self{Self}}
type OriginalTurnFailure=ValueError;
#[derive(Clone,Copy)]struct OriginalSourceBinding(u8);
impl OriginalSourceBinding{fn borrow(cx:&StepContext)->Self{Self(cx.source)}fn matches(&self,cx:&StepContext)->bool{self.0==cx.source}}
#[derive(Default,Clone,Copy)]struct RetirementDemand{copy_bytes:usize,release_bytes:usize,depth:usize}
#[derive(Default)]struct RetainedCloneProgress{copied_items:usize,copied_bytes:usize,released_bytes:usize}
enum RetainedCloneStep{Progress(RetainedCloneProgress),Complete(RetainedCloneProgress)}
struct RetainedWorkOutcome{result:Result<RetainedCloneStep,ValueError>,work:u64}
struct Part{document:Document}struct Document{root:Option<XmlNode>}
struct XlsxSnapshot{xml_parts:Vec<Part>}
struct OriginalWorksheetRead{owner:Arc<XlsxSnapshot>,live:bool}
impl OriginalWorksheetRead{fn lease(&self)->Option<(usize,u16,u64)>{Some((1,2,3))}fn snapshot(&self)->&XlsxSnapshot{&self.owner}fn matches_turn(&self,cx:&StepContext)->bool{cx.source==1}fn matches(&self,_:u64,_:[u8;32],owner:&Arc<XlsxSnapshot>)->bool{self.live&&Arc::ptr_eq(&self.owner,owner)}fn has_read(&self)->bool{true}}
struct NumericPreview{part:usize,formula:usize}
impl NumericPreview{fn reference_preview<'a>(&'a self,r:&OriginalWorksheetRead,g:u64,v:[u8;32],o:&Arc<XlsxSnapshot>,c:&StepContext)->Result<&'a Self,ValueError>{self.reference_part(r,g,v,o,c)?;Ok(self)}fn reference_part(&self,r:&OriginalWorksheetRead,_:u64,_:[u8;32],o:&Arc<XlsxSnapshot>,_:&StepContext)->Result<usize,ValueError>{if !r.live||!Arc::ptr_eq(&r.owner,o){return Err(ValueError)}Ok(self.part)}fn parser_identity(&self,r:&OriginalWorksheetRead,g:u64,v:[u8;32],o:&Arc<XlsxSnapshot>,c:&StepContext)->Result<(usize,usize),ValueError>{self.reference_part(r,g,v,o,c)?;Ok((self.formula,1))}}
#[derive(Clone,Copy)]enum ReferenceStatus{Reference{row:u32,col:u32,absolute_row:bool,absolute_col:bool}}
struct ReferenceCursor{row:u32,col:u32}
impl ReferenceCursor{fn current(&self,r:&OriginalWorksheetRead,g:u64,v:[u8;32],o:&Arc<XlsxSnapshot>,p:&NumericPreview,c:&StepContext)->Result<(),ValueError>{if !r.matches_turn(c){return Err(ValueError)}p.reference_part(r,g,v,o,c)?;Ok(())}fn status(&self)->ReferenceStatus{ReferenceStatus::Reference{row:self.row,col:self.col,absolute_row:false,absolute_col:false}}}
mod retained_source{pub mod reference_membership{use crate::*;pub struct ReferenceMembership{pub row:u32,pub col:u32,pub member:Option<bool>}impl ReferenceMembership{pub fn result(&self,_:&OriginalWorksheetRead,_:u64,_:[u8;32],_:&Arc<XlsxSnapshot>,_:&NumericPreview,_:&StepContext)->Result<Option<(u32,u32,bool)>,ValueError>{Ok(self.member.map(|b|(self.row,self.col,b)))}}}}
struct Parent;impl Parent{fn validate_borrowed_context(&self,_:&StepContext)->Result<(),ValueError>{Ok(())}}
struct StepContext<'a>{source:u8,copy:usize,work:u64,retire:bool,cancel:bool,phantom:PhantomData<&'a()>}
impl StepContext<'_>{fn original_source_parent(&self)->Result<Parent,ValueError>{Ok(Parent)}fn original_retirement_active(&self)->bool{self.retire}fn is_cancelled(&self)->bool{self.cancel}fn should_yield(&self)->bool{false}fn fuel_remaining(&self)->u64{1}fn retained_work_can_enter(&self,d:RetirementDemand)->bool{self.copy>=d.copy_bytes}fn retirement_should_yield(&self)->bool{false}fn admit_work_step(&self,d:RetirementDemand)->Result<bool,ValueError>{Ok(self.copy>=d.copy_bytes)}fn retained_grant(&self)->usize{self.copy}fn with_original_source_effect<R>(&mut self,_:usize,f:impl FnOnce(&mut Self,&mut Effect)->R)->Result<Option<(R,u64)>,ValueError>{let mut e=Effect(0);let r=f(self,&mut e);Ok(Some((r,e.0)))}}
struct Effect(u64);impl Effect{fn performed(&mut self,n:u64)->Result<bool,ValueError>{self.0+=n;Ok(true)}}
fn receive_original_retained_work(cx:&mut StepContext,turn:RetainedWorkOutcome)->Result<RetainedCloneStep,ValueError>{cx.work+=turn.work;turn.result}
mod array_input{use super::*;pub fn paid_input_step(cx:&mut StepContext,d:RetirementDemand,n:u64,f:impl FnOnce())->Result<bool,ValueError>{if cx.cancel||cx.copy<d.copy_bytes{return Ok(false)}cx.work+=n;f();Ok(true)}}
fn turn(copy:usize,retire:bool)->StepContext<'static>{StepContext{source:1,copy,work:0,retire,cancel:false,phantom:PhantomData}}
fn element(n:&str,a:&[(&str,&str)],c:Vec<XmlNode>)->XmlNode{XmlNode::Element{name:n.into(),attrs:a.iter().map(|(n,v)|XmlAttr{name:(*n).into(),value:(*v).into()}).collect(),children:c}}
"""
law=r"""
fn literal(kind:&str,children:Vec<XmlNode>,expected:ReferenceLiteral){
 let root=element("worksheet",&[("xmlns",SPREADSHEETML_NAMESPACES[0]),("xmlns:x",SPREADSHEETML_NAMESPACES[0]),("xmlns:y","urn:foreign")],vec![element("sheetData",&[],vec![element("row",&[("r","1")],vec![element("c",&[("r","A1"),("t",kind)],children)])])]);
 let owner=Arc::new(XlsxSnapshot{xml_parts:vec![Part{document:Document{root:Some(root)}}]});let read=OriginalWorksheetRead{owner:owner.clone(),live:true};let preview=NumericPreview{part:0,formula:91};let reference=ReferenceCursor{row:1,col:0};let mut lookup=None;
 assert!(ReferenceLookup::receive(&read,1,[0;32],&owner,&preview,&reference,&mut lookup,&mut turn(usize::MAX,false)).unwrap());
 for _ in 0..2000{let c=lookup.as_mut().unwrap();if c.location()!=ReferenceLocation::Progress{break}assert!(c.advance(&read,1,[0;32],&owner,&preview,&reference,&mut turn(usize::MAX,false)).unwrap())}
 let mut value=None;assert!(ReferenceLiteralCursor::receive(&read,1,[0;32],&owner,&preview,&reference,lookup.as_ref().unwrap(),&mut value,&mut turn(usize::MAX,false)).unwrap());
 for _ in 0..2000{let v=value.as_mut().unwrap();if v.status()!=ReferenceLiteral::Progress{break}let mut cancelled=turn(usize::MAX,false);cancelled.cancel=true;assert!(!v.advance(&read,1,[0;32],&owner,&preview,&reference,lookup.as_ref().unwrap(),&mut cancelled).unwrap());assert_eq!(cancelled.work,0);let mut short=turn(0,false);assert!(!v.advance(&read,1,[0;32],&owner,&preview,&reference,lookup.as_ref().unwrap(),&mut short).unwrap());assert_eq!(short.work,0);let mut full=turn(usize::MAX,false);assert!(v.advance(&read,1,[0;32],&owner,&preview,&reference,lookup.as_ref().unwrap(),&mut full).unwrap());assert_eq!(full.work,1)}
 assert_eq!(value.as_ref().unwrap().status(),expected);
 let good=retained_source::reference_membership::ReferenceMembership{row:1,col:0,member:Some(false)};
 assert_eq!(AuthenticatedReferenceLiteral(expected).evaluation(),value.as_ref().unwrap().resolved(&read,1,[0;32],&owner,&preview,&reference,lookup.as_ref().unwrap(),&good,&turn(usize::MAX,false)).unwrap().unwrap().evaluation());
 assert_eq!(value.as_ref().unwrap().resolved(&read,1,[0;32],&owner,&preview,&reference,lookup.as_ref().unwrap(),&good,&turn(usize::MAX,false)).unwrap(),Some(AuthenticatedReferenceLiteral(expected)));
 let mut evaluation=None;let source=numeric_evaluator::NumericDirectSource::Cell(lookup.as_ref().unwrap(),value.as_ref().unwrap());
 let stale_read=OriginalWorksheetRead{owner:owner.clone(),live:false};let mut absent=None;
 assert!(numeric_evaluator::NumericEvaluator::receive_direct(&stale_read,1,[0;32],&owner,&preview,&reference,&good,source,&mut absent,&mut turn(usize::MAX,false)).is_err());

 let mut no=turn(0,false);assert!(!numeric_evaluator::NumericEvaluator::receive_direct(&read,1,[0;32],&owner,&preview,&reference,&good,source,&mut evaluation,&mut no).unwrap());assert_eq!(no.work,0);
 let mut canceled=turn(usize::MAX,false);canceled.cancel=true;assert!(!numeric_evaluator::NumericEvaluator::receive_direct(&read,1,[0;32],&owner,&preview,&reference,&good,source,&mut evaluation,&mut canceled).unwrap());
 let mut one=turn(usize::MAX,false);assert!(numeric_evaluator::NumericEvaluator::receive_direct(&read,1,[0;32],&owner,&preview,&reference,&good,source,&mut evaluation,&mut one).unwrap());assert_eq!(one.work,1);assert_eq!(evaluation.as_ref().unwrap().status(),AuthenticatedReferenceLiteral(expected).evaluation());assert_eq!(evaluation.as_ref().unwrap().status_on(&read,1,[0;32],&owner,&turn(usize::MAX,false)).unwrap(),AuthenticatedReferenceLiteral(expected).evaluation());assert!(evaluation.as_ref().unwrap().status_on(&stale_read,1,[0;32],&owner,&turn(usize::MAX,false)).is_err());
 let mut ingress=None;assert!(evaluation.as_mut().unwrap().close_step(&read,&mut ingress,&mut turn(usize::MAX,true)).unwrap());assert!(numeric_evaluator::NumericEvaluator::retire(&mut evaluation,&read,&mut turn(usize::MAX,true)).unwrap());
 let inside=retained_source::reference_membership::ReferenceMembership{row:1,col:0,member:Some(true)};
 assert_eq!(value.as_ref().unwrap().resolved(&read,1,[0;32],&owner,&preview,&reference,lookup.as_ref().unwrap(),&inside,&turn(usize::MAX,false)).unwrap(),Some(AuthenticatedReferenceLiteral(ReferenceLiteral::Failure(NumericScalarFailure::Unresolved))));
 let mut blocked=None;assert!(numeric_evaluator::NumericEvaluator::receive_direct(&read,1,[0;32],&owner,&preview,&reference,&inside,source,&mut blocked,&mut turn(usize::MAX,false)).unwrap());assert_eq!(blocked.as_ref().unwrap().status(),numeric_evaluator::NumericEvaluationStatus::Failure(NumericScalarFailure::Unresolved));let mut ingress=None;assert!(blocked.as_mut().unwrap().close_step(&read,&mut ingress,&mut turn(usize::MAX,true)).unwrap());assert!(numeric_evaluator::NumericEvaluator::retire(&mut blocked,&read,&mut turn(usize::MAX,true)).unwrap());
 let pending=retained_source::reference_membership::ReferenceMembership{row:1,col:0,member:None};let mut no_answer=None;let mut turn_pending=turn(usize::MAX,false);assert!(!numeric_evaluator::NumericEvaluator::receive_direct(&read,1,[0;32],&owner,&preview,&reference,&pending,source,&mut no_answer,&mut turn_pending).unwrap());assert_eq!(turn_pending.work,0);

 let foreign=retained_source::reference_membership::ReferenceMembership{row:2,col:0,member:Some(false)};
 assert!(value.as_ref().unwrap().resolved(&read,1,[0;32],&owner,&preview,&reference,lookup.as_ref().unwrap(),&foreign,&turn(usize::MAX,false)).is_err());
 let stale=OriginalWorksheetRead{owner:owner.clone(),live:false};assert!(ReferenceLiteralCursor::retire(&mut value,&stale,&mut turn(usize::MAX,true)).unwrap());assert!(ReferenceLookup::retire(&mut lookup,&stale,&mut turn(usize::MAX,true)).unwrap());
}
fn main(){
 literal("n",vec![element("x:v",&[],vec![XmlNode::Text{text:"-2.5e".into()},XmlNode::CData{text:"1".into()}])],ReferenceLiteral::Value(NumericScalar::Number(-25.0)));
 literal("e",vec![element("v",&[],vec![XmlNode::Text{text:"#DIV/0!".into()}])],ReferenceLiteral::Failure(NumericScalarFailure::Excel("#DIV/0!")));
 literal("n",vec![],ReferenceLiteral::Value(NumericScalar::Empty));
 literal("b",vec![element("v",&[],vec![XmlNode::Text{text:"1".into()}])],ReferenceLiteral::Value(NumericScalar::Boolean(true)));
 literal("n",vec![element("y:f",&[],vec![]),element("v",&[],vec![XmlNode::Text{text:"3".into()}])],ReferenceLiteral::Value(NumericScalar::Number(3.0)));
 literal("n",vec![element("v",&[],vec![XmlNode::Text{text:"3".into()}]),element("x:f",&[],vec![])],ReferenceLiteral::Failure(NumericScalarFailure::Unresolved));
 literal("n",vec![element("v",&[],vec![XmlNode::Text{text:"9".repeat(65)}])],ReferenceLiteral::Failure(NumericScalarFailure::Unsupported));

 for &(row,col,expected) in &[(1,0,Some([0,0,0])),(3,2,Some([0,1,0])),(2,1,None)]{
 let root=element("worksheet",&[("xmlns",SPREADSHEETML_NAMESPACES[0])],vec![element("sheetData",&[],vec![element("row",&[("r","1")],vec![element("c",&[("r","A1")],vec![])]),element("row",&[("r","3")],vec![element("c",&[("r","C3")],vec![])])])]);
 let owner=Arc::new(XlsxSnapshot{xml_parts:vec![Part{document:Document{root:Some(root)}}]});let read=OriginalWorksheetRead{owner:owner.clone(),live:true};let preview=NumericPreview{part:0,formula:91};let reference=ReferenceCursor{row,col};let mut cursor=None;
 assert!(!ReferenceLookup::receive(&read,1,[0;32],&owner,&preview,&reference,&mut cursor,&mut turn(0,false)).unwrap());
 assert!(ReferenceLookup::receive(&read,1,[0;32],&owner,&preview,&reference,&mut cursor,&mut turn(usize::MAX,false)).unwrap());
 for _ in 0..2000{let c=cursor.as_mut().unwrap();if c.location()!=ReferenceLocation::Progress{break}let mut short=turn(0,false);assert!(!c.advance(&read,1,[0;32],&owner,&preview,&reference,&mut short).unwrap());assert_eq!(short.work,0);let mut full=turn(usize::MAX,false);assert!(c.advance(&read,1,[0;32],&owner,&preview,&reference,&mut full).unwrap());assert_eq!(full.work,1)}
 assert_eq!(cursor.as_ref().unwrap().location(),expected.map_or(ReferenceLocation::Missing,ReferenceLocation::Cell));
 if expected.is_none(){let clear=retained_source::reference_membership::ReferenceMembership{row,col,member:Some(false)};assert_eq!(cursor.as_ref().unwrap().resolved_missing(&read,1,[0;32],&owner,&preview,&reference,&clear,&turn(usize::MAX,false)).unwrap(),Some(AuthenticatedReferenceLiteral(ReferenceLiteral::Value(NumericScalar::Empty))));let mut answer=None;let source=numeric_evaluator::NumericDirectSource::Missing(cursor.as_ref().unwrap());assert!(numeric_evaluator::NumericEvaluator::receive_direct(&read,1,[0;32],&owner,&preview,&reference,&clear,source,&mut answer,&mut turn(usize::MAX,false)).unwrap());assert_eq!(answer.as_ref().unwrap().status(),numeric_evaluator::NumericEvaluationStatus::Value(parser::NumericValue::Empty));let mut ingress=None;assert!(answer.as_mut().unwrap().close_step(&read,&mut ingress,&mut turn(usize::MAX,true)).unwrap());assert!(numeric_evaluator::NumericEvaluator::retire(&mut answer,&read,&mut turn(usize::MAX,true)).unwrap());let inside=retained_source::reference_membership::ReferenceMembership{row,col,member:Some(true)};assert_eq!(cursor.as_ref().unwrap().resolved_missing(&read,1,[0;32],&owner,&preview,&reference,&inside,&turn(usize::MAX,false)).unwrap(),Some(AuthenticatedReferenceLiteral(ReferenceLiteral::Failure(NumericScalarFailure::Unresolved))));}
 let stale=OriginalWorksheetRead{owner:owner.clone(),live:false};let mut close=turn(usize::MAX,true);assert!(ReferenceLookup::retire(&mut cursor,&stale,&mut close).unwrap());assert_eq!(close.work,1);
 }
 println!("one-unit actual worksheet locator: three coordinates, denied grants and stale retirement passed");
}
"""
with tempfile.TemporaryDirectory(prefix="reference-lookup-",dir=ticket/"🗑️generated") as d:
 d=Path(d);src=d/"law.rs";exe=d/"law";src.write_text("\n".join([head,view,names,attrs,axis,f'#[path="{cell.resolve()}"] mod worksheet_cells;',shape,pure,worker,evaluator_module,law]));subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(src),"-o",str(exe)],check=True,timeout=30);subprocess.run([str(exe)],check=True,timeout=10)
