"""🧪 Exercise actual source-bound worksheet/diff correspondence with shaped Store issuance."""
from pathlib import Path
import runpy
import shutil
import subprocess
import tempfile

ticket=Path(__file__).parent
parts=runpy.run_path(str(ticket/'audit-xlsx-sparse-diff-plan.py'))
header=parts['header']
header=header.replace("pub struct XmlDocument{pub name:&'static str}", 'pub use crate::XmlNode;pub struct XmlDocument{pub root:Option<crate::XmlNode>}')
header=header.replace('pub struct XlsxXmlPart{document:schema::snapshot::XmlDocument}','pub struct XlsxXmlPart{path:String,document:schema::snapshot::XmlDocument}')
header=header.replace('pub struct Turn(pub u8);','#[derive(Clone,Copy,PartialEq,Eq)]pub struct Turn(pub u8);')
header=header.replace("impl<T> RetainedOwnedProjectionAdmission<T>{","impl<T> RetainedOwnedProjectionAdmission<T>{pub fn demand(&self,_:RetainedCloneRef<'_,T>)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{depth:1,copy_bytes:23})}pub fn work_demand(&self,_:RetainedCloneRef<'_,T>)->Result<u64,ValueError>{Ok(2)}",1)
header=header.replace('self.value=Some(NonNull::from(source.get()));Ok(reply.complete', 'self.value=Some(NonNull::from(source.get()));self.id=source.id;Ok(reply.complete',1)
prefix=parts['law'].split('fn main(){',1)[0]
prefix=prefix.replace('enum XmlNodeDiff{Element(ElementDiff),Replace}', 'enum XmlNodeDiff{Element(ElementDiff),Replace{node:Option<XmlNode>}}')
a=prefix.index('//MOCK_TARGET_BEGIN');b=prefix.index('//MOCK_TARGET_END',a)+len('//MOCK_TARGET_END');prefix=prefix[:a]+prefix[b:]
prefix=prefix.replace('pub struct XmlNode{value:u8}', 'pub enum XmlNode{Element{children:Vec<XmlNode>},Text}').replace('pub struct XmlChildAdded{item:XmlNode}', 'pub struct XmlChildAdded{index:usize,item:XmlNode}')
prefix=prefix.replace('pub struct XmlDiff{value:u32,root:', 'pub struct XmlDiff{prolog:Option<()>,epilog:Option<()>,declaration:Option<()>,doctype:Option<()>,value:u32,root:')
prefix=prefix.replace('pub struct ElementDiff{children:', 'pub struct ElementDiff{name:Option<String>,attributes:Option<()>,children:')
prefix=prefix.replace('pub struct XmlChildrenDiff{added:', 'pub struct XmlChildrenDiff{removed:Vec<usize>,added:')
prefix=prefix.replace('pub struct Patch{document:', 'pub struct Patch{content_type:Option<String>,document:')
prefix=prefix.replace('pub struct XlsxXmlPartModification{patch:Patch}', 'pub struct XlsxXmlPartModification{id:String,patch:Patch}')
prefix=prefix.replace('pub mod revision{pub use crate::XmlNode;}', 'pub mod revision{pub use crate::{XmlNode,WorksheetChildInsertion,WorksheetChildRemoval};}')
prefix+='\n#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum IndexedEditKind{Added,Removed,Modified}\n'
prefix+='\n#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum WorksheetChildRemoval{Row{sheet_data:usize,row:usize},Cell{sheet_data:usize,row:usize,cell:usize}}\n'
source=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧵️retained-source/sparse-worksheet-target.rs').resolve()
bridge=source.parent.parent/'🧩️sparse-apply'/'indexed-preflight.rs'
header=header.replace('pub mod retained_clone{',r"""pub mod retained_clone{
 pub struct OriginalEffectAuthority<P>{producer:P,pending:bool}
 impl OriginalEffectAuthority<crate::RetainedXmlCaptureProducer>{
  pub fn new(producer:crate::RetainedXmlCaptureProducer)->Self{Self{producer,pending:true}}
  pub fn settle_for_test(&mut self){self.pending=false}
  pub fn producer_transfer_demand()->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{copy_bytes:19,depth:1})}
  pub fn transfer_producer(slot:&mut Option<Self>,context:&crate::RetainedXmlCaptureContext<'_>,output:&mut Option<crate::RetainedXmlCaptureProducer>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
   assert!(output.is_none());
   let current=slot.as_ref().unwrap();
   if current.pending||current.producer.0.parent!=context.parent.get() as *const _ as usize{return RetainedWorkOutcome{result:Err(ValueError::invariant("capture still pending or foreign parent")),work:0}}
   assert!(effect.performed(1).unwrap());*output=Some(slot.take().unwrap().producer);
   RetainedWorkOutcome{result:Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:19})),work:1}
  }
 }
""",1)
prefix=prefix.replace('pub use crate::added::RetainedXmlAddedNodeFrame;', 'pub use crate::{added::RetainedXmlAddedNodeFrame,RetainedXmlChildrenClone};')
shape=(source.parents[2]/'🧬️schema'/'🔺️diff'/'🪡️worksheet-edit'/'authored-insertion.rs').read_text()
shape=shape.split('\n',1)[1]
shape=shape.replace('use semio_s_artifact_stdio_xml::schema::{diff::{XmlChildrenDiff as RetainedXmlChildrenDiff, XmlDiff as RetainedXmlDiff, XmlNodeDiff as RetainedXmlNodeDiff}, snapshot::XmlNode};', 'use crate::{XmlChildrenDiff as RetainedXmlChildrenDiff, XmlDiff as RetainedXmlDiff, XmlNodeDiff as RetainedXmlNodeDiff, XmlNode};')
shape=shape.replace('use semio_s_artifact_stdio_xlsx_base_vocabulary::revision::{WorksheetChildInsertion,WorksheetChildRemoval};', 'use crate::{WorksheetChildInsertion,WorksheetChildRemoval};')
shape=shape.replace('use semio_s_artifact_stdio_xml::schema::diff::retained_children_clone::{RetainedXmlCaptureContext, RetainedXmlCaptureProducer, RetainedXmlChildrenClone};', 'use crate::{RetainedXmlCaptureContext, RetainedXmlCaptureProducer, RetainedXmlChildrenClone};')
shape=shape.replace('use semio_s_artifact_stdio_xml::schema::diff::retained_children_source::RetainedXmlChildrenSource;', 'use crate::RetainedXmlChildrenSource;')
commit_sources=source.parents[2]/'🧬️schema'/'🔺️diff'/'🪡️worksheet-edit'/'commit-sources.rs'
shape=shape.replace('path = "compound-anchor.rs"', 'path = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🔺️diff/🪡️worksheet-edit/compound-anchor.rs"')
shape=shape.replace('path = "replacement-shape.rs"', 'path = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🔺️diff/🪡️worksheet-edit/replacement-shape.rs"')
shape="pub mod worksheet_insertion {\n"+shape+"\n}"
prefix=prefix.replace('pub mod diff{pub use crate::{XlsxDiff', 'pub mod diff{pub use crate::worksheet_insertion;pub use crate::{XlsxDiff')
law=r"""
impl<T> retained_clone::RetainedOwnedProjectionAdmission<T>{
 pub fn requires_original_birth(&self)->bool{false}
 pub fn close_original_birth_step(&mut self,_:&mut OriginalRetirementCloseLoan<'_>,_:retained_clone::RetainedCloneGrant)->OriginalRetirementPoll{panic!("no birth in shaped alias")}
}
extern crate self as semio_plugin;
pub mod retained_command{pub mod __job{pub struct StepContext<'a>{pub turn:crate::retained_clone::Turn,pub p:std::marker::PhantomData<&'a()>}impl StepContext<'_>{pub fn original_source_turn_identity(&self)->Option<crate::retained_clone::Turn>{Some(self.turn)}}}}
pub struct OriginalWorksheetRead{snapshot:*const XlsxSnapshot,current:bool}impl OriginalWorksheetRead{fn current(&self)->bool{self.current}fn snapshot(&self)->&XlsxSnapshot{unsafe{&*self.snapshot}}}
pub mod insertion_revision{use super::*;#[derive(Clone,Copy)]pub struct InsertionRevisionTarget{pub part:usize,pub site:WorksheetChildInsertion,pub issuer:u8}impl InsertionRevisionTarget{pub fn assembly_issuer(&self,_:&OriginalWorksheetRead,cx:&retained_command::__job::StepContext<'_>)->bool{self.issuer==cx.turn.0}pub fn assembly_location(&self)->(usize,WorksheetChildInsertion){(self.part,self.site)}}}
SHAPE
use worksheet_insertion as authored_insertion;
#[path="COMMIT_SOURCES"] mod commit_sources;
impl sparse_swap::WorksheetChildrenStorage for XlsxSnapshot {
 fn worksheet_root(&self,part:usize)->Option<&XmlNode>{self.xml_parts.get(part)?.document.root.as_ref()}
}
impl worksheet_insertion::WorksheetPartStorage for XlsxSnapshot {
 fn worksheet_part_count(&self)->usize{self.xml_parts.len()}
 fn worksheet_path(&self,part:usize)->Option<&str>{Some(&self.xml_parts.get(part)?.path)}
}
impl worksheet_insertion::WorksheetPatchStorage for XlsxDiff {
 fn worksheet_modification_path(&self,n:usize)->Option<&str>{Some(&self.xml_parts.as_ref()?.modified.get(n)?.id)}
 fn worksheet_modification_document(&self,n:usize)->Option<&XmlDiff>{let patch=&self.xml_parts.as_ref()?.modified.get(n)?.patch;if patch.content_type.is_some(){return None;}patch.document.as_ref()}
}
#[path="TARGET"] mod sparse_worksheet_target;
extern crate self as semio_s_artifact_stdio_xlsx_base_worksheet_source;
extern crate self as semio_s_artifact_stdio_xlsx_base_worksheet_edit;
impl RetainedCloneProgress{
 fn checked_add(self,other:Self)->Result<Self,ValueError>{Ok(self.saturating_add(other))}
 fn saturating_add(self,other:Self)->Self{Self{copied_bytes:self.copied_bytes+other.copied_bytes,copied_items:self.copied_items+other.copied_items}}
}
pub struct RetainedXmlChildrenClone{parent:usize,available:bool}
pub struct RetainedXmlCaptureContext<'a>{pub parent:retained_clone::RetainedCloneRef<'a,XmlNode>,pub turn:retained_clone::Turn}
pub struct RetainedXmlCaptureProducer(pub RetainedXmlChildrenClone);
impl RetainedXmlCaptureProducer{
 pub fn new(clone:RetainedXmlChildrenClone)->Self{Self(clone)}
 pub fn handback_demand()->RetirementDemand{RetirementDemand{copy_bytes:23,depth:1}}
 pub fn handback(producer:&mut Option<Self>,parent:retained_clone::RetainedCloneRef<'_,XmlNode>,output:&mut Option<RetainedXmlChildrenClone>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
  let current=producer.as_ref().unwrap();
  assert!(output.is_none());assert_eq!(current.0.parent,parent.get() as *const _ as usize);
  assert!(effect.performed(2).unwrap());*output=Some(producer.take().unwrap().0);
  RetainedWorkOutcome{result:Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:23})),work:2}
 }
}

pub struct RetainedXmlChildrenSource{parent:usize}
impl RetainedXmlChildrenSource{
 pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:9,depth:1}}
 pub fn demand(&self,_:retained_clone::RetainedCloneRef<'_,XmlNode>,_:&retained_clone::RetainedOwnedProjectionAdmission<Vec<XmlNode>>)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{copy_bytes:14,depth:1})}
 pub fn work_demand(&self,_:retained_clone::RetainedCloneRef<'_,XmlNode>,_:&retained_clone::RetainedOwnedProjectionAdmission<Vec<XmlNode>>)->Result<u64,ValueError>{Ok(4)}
 pub fn admit_into<'r>(&self,parent:retained_clone::RetainedCloneRef<'_,XmlNode>,output:&mut retained_clone::RetainedOwnedProjectionAdmission<Vec<XmlNode>>,effect:&mut RetainedAllocationEffect<'_>,reply:retained_clone::OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{
  assert!(effect.performed(4).unwrap());
  assert_eq!(self.parent,parent.get() as *const _ as usize);
  let XmlNode::Element{children}=parent.get()else{panic!()};
  output.value=Some(std::ptr::NonNull::from(children));
  Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:14}))))
 }

 pub fn receive(parent:retained_clone::RetainedCloneRef<'_,XmlNode>,output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
  assert!(effect.performed(2).unwrap());
  assert!(output.is_none());*output=Some(Self{parent:parent.get() as *const _ as usize});
  RetainedWorkOutcome{result:Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:9})),work:2}
 }
}
impl RetainedXmlChildrenClone{
 pub fn clone_ready(&self)->bool{self.available}
 pub fn matches_original(&self,parent:retained_clone::RetainedCloneRef<'_,XmlNode>,_:&RetainedAllocationEffect<'_>)->Result<bool,ValueError>{Ok(self.parent==parent.get() as *const _ as usize)}

 pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:13,depth:1}}
 pub fn birth_work()->Result<u64,ValueError>{Ok(3)}
 pub fn receive(parent:retained_clone::RetainedCloneRef<'_,XmlNode>,source:&mut Option<retained_clone::RetainedOwnedProjectionAdmission<Vec<XmlNode>>>,output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
  assert!(effect.performed(3).unwrap());
  let XmlNode::Element{children}=parent.get()else{panic!()};
  if source.as_ref().and_then(|alias|alias.value).map(|p|p.as_ptr())!=Some(std::ptr::from_ref(children).cast_mut()){
   return RetainedWorkOutcome{result:Err(ValueError::invariant("foreign children alias")),work:3};
  }
  assert!(output.is_none());source.take();*output=Some(Self{parent:parent.get() as *const _ as usize,available:true});
  RetainedWorkOutcome{result:Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:13})),work:3}
 }
}

pub mod candidate_slot{pub struct WorksheetCandidateAllocation;}
use candidate_slot::WorksheetCandidateAllocation;
extern crate self as semio_framework_value_edit;
pub enum IndexedEditStep{Progress(RetainedCloneProgress),Admitted(RetainedCloneProgress),Refused((),RetainedCloneProgress)}
pub mod indexed_insertion{
 use super::*;use retained_clone::RetainedCloneRef;
 pub struct WorksheetIndexedEdit{pub parent:usize,pub addition:usize,pub index:usize}
 pub struct WorksheetIndexedCommit<'work,'source>{pub owner:&'work mut WorksheetIndexedEdit,pub addition:RetainedCloneRef<'source,XmlNode>}

 impl WorksheetIndexedEdit{
  pub const fn stage_swap_work()->u64{3}
  pub fn stage_swap<S:sparse_swap::WorksheetChildrenStorage>(&mut self,_:RetainedCloneRef<'_,S>,parent:RetainedCloneRef<'_,XmlNode>,_:&mut S,_:sparse_swap::WorksheetChildrenTarget,output:&mut Option<sparse_swap::WorksheetChildrenSwap>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
   assert!(effect.performed(3).unwrap());
   assert_eq!(self.parent,parent.get() as *const _ as usize);
   *output=Some(sparse_swap::WorksheetChildrenSwap{index:self.index});
   RetainedWorkOutcome{result:Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:11})),work:3}
  }
  pub fn commit_demand(&self,parent:RetainedCloneRef<'_,XmlNode>,addition:RetainedCloneRef<'_,XmlNode>,_:usize,_:u64)->Result<RetirementDemand,ValueError>{
   if self.parent!=parent.get() as *const _ as usize||self.addition!=addition.get() as *const _ as usize{return Err(ValueError::invariant("commit sources changed"));}
   Ok(RetirementDemand{depth:1,copy_bytes:2})
  }
  pub fn commit_work_demand(&self,parent:RetainedCloneRef<'_,XmlNode>,addition:RetainedCloneRef<'_,XmlNode>,body:usize,work:u64)->Result<u64,ValueError>{
   self.commit_demand(parent,addition,body,work)?;Ok(u64::from(work>0))
  }
  pub fn commit_parts<'work,'source>(&'work mut self,parent:RetainedCloneRef<'_,XmlNode>,addition:RetainedCloneRef<'source,XmlNode>,_:&RetainedAllocationEffect<'_>)->Result<WorksheetIndexedCommit<'work,'source>,ValueError>{
   if self.parent!=parent.get() as *const _ as usize||self.addition!=addition.get() as *const _ as usize{return Err(ValueError::invariant("commit sources changed"));}
   Ok(WorksheetIndexedCommit{owner:self,addition})
  }
  pub fn prepare_demand(&self)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{depth:3,copy_bytes:11})}
  pub fn prepare_work_demand(&self)->u64{3}
  pub fn prepare(&mut self,source:RetainedCloneRef<'_,XmlNode>,added:RetainedCloneRef<'_,XmlNode>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<IndexedEditStep>{
   assert_eq!(source.get() as *const _ as usize,self.parent);assert_eq!(added.get() as *const _ as usize,self.addition);assert!(effect.performed(3).unwrap());
   RetainedWorkOutcome{result:Ok(IndexedEditStep::Admitted(RetainedCloneProgress{copied_bytes:11,copied_items:1})),work:3}
  }

  pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:9,depth:1}}
  pub fn birth_work()->u64{3}
  pub fn receive(parent:RetainedCloneRef<'_,XmlNode>,added:RetainedCloneRef<'_,XmlNode>,capture:&mut RetainedXmlChildrenClone,candidate:&mut Option<WorksheetCandidateAllocation>,index:usize,output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
   assert!(effect.performed(3).unwrap());
   let parent=parent.get() as *const _ as usize;
   if capture.parent!=parent{return RetainedWorkOutcome{result:Err(ValueError::invariant("foreign worksheet capture")),work:3};}
   assert!(capture.available&&candidate.is_some());
   capture.available=false;let _slot=candidate.take().unwrap();
   *output=Some(Self{parent,addition:added.get() as *const _ as usize,index});
   RetainedWorkOutcome{result:Ok(Some(RetainedCloneProgress{copied_bytes:9,copied_items:1})),work:3}
  }
 }
}
pub mod swap_transaction{
 use super::*;
 pub struct WorksheetSwapTransaction{pub index:usize}
 impl WorksheetSwapTransaction{
  pub fn birth_demand()->RetirementDemand{RetirementDemand{depth:1,copy_bytes:24}}
  pub fn stage(output:&mut Option<Self>,work:u64,effect:&mut RetainedAllocationEffect<'_>,stage:impl FnOnce(&mut Option<sparse_swap::WorksheetChildrenSwap>,&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
   assert_eq!(work,3);let mut swap=None;let result=stage(&mut swap,effect);*output=swap.map(|swap|Self{index:swap.index});result
  }
 }
}
pub mod sparse_swap{pub trait WorksheetChildrenStorage{fn worksheet_root(&self,part:usize)->Option<&crate::XmlNode>;}
 use super::*;use retained_clone::RetainedCloneRef;
 #[derive(Clone,Copy)] pub enum WorksheetChildrenTarget{SheetData{part:usize,sheet_data:usize},Row{part:usize,sheet_data:usize,row:usize}}
 pub struct WorksheetChildrenSwap{pub index:usize}
 pub fn worksheet_parent_demand()->RetirementDemand{RetirementDemand{copy_bytes:std::mem::size_of::<RetainedCloneRef<'_,XmlNode>>(),depth:1}}
 pub fn worksheet_parent_work_demand()->u64{11}
 pub fn project_worksheet_parent<'a,S:WorksheetChildrenStorage>(original:RetainedCloneRef<'a,S>,target:WorksheetChildrenTarget,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneRef<'a,XmlNode>>>{
  assert!(effect.performed(11).unwrap());
  let projected=original.project(0,|s|{
   let(part,sd,row)=match target{WorksheetChildrenTarget::SheetData{part,sheet_data}=>(part,sheet_data,None),WorksheetChildrenTarget::Row{part,sheet_data,row}=>(part,sheet_data,Some(row))};
   let XmlNode::Element{children}=s.worksheet_root(part).unwrap()else{panic!()};
   let sheet=&children[sd];let Some(row)=row else{return sheet};
   let XmlNode::Element{children}=sheet else{panic!()}; &children[row]
  });
  RetainedWorkOutcome{result:Ok(Some(projected)),work:11}
 }
}
#[path="BRIDGE"] mod indexed_preflight;
fn element(children:Vec<XmlNode>)->XmlNode{XmlNode::Element{children}}
fn removal_law(){
 use WorksheetChildRemoval::{Cell,Row};
 let established=element(vec![XmlNode::Text,element(vec![element(vec![XmlNode::Text,element(vec![])]),element(vec![])])]);
 let source=XlsxSnapshot{xml_parts:vec![XlsxXmlPart{path:"xl/remove.xml".into(),document:schema::snapshot::XmlDocument{root:Some(established)}}]};
 let established=source.xml_parts[0].document.root.as_ref().unwrap();
 let original=retained_clone::RetainedCloneRef{v:&source,id:(8,0,&source as *const _ as usize,0)};

 let child=|removed,added,modified|XmlNodeDiff::Element(ElementDiff{name:None,attributes:None,children:Some(XmlChildrenDiff{removed,added,modified})});
 let change=|index,diff|XmlChildModified{index,diff};
 for (is_cell,index,extra,expected) in [
  (false,0,false,Some(Row{sheet_data:1,row:0})),
  (true,1,false,Some(Cell{sheet_data:1,row:0,cell:1})),
  (false,2,false,None),
  (true,2,false,None),
  (false,0,true,None),
  (true,1,true,None),
 ] {
  let added=if extra{vec![XmlChildAdded{index:0,item:XmlNode::Text}]}else{vec![]};
  let leaf=child(vec![index],added,vec![]);
  let sheet=if is_cell{child(vec![],vec![],vec![change(0,leaf)])}else{leaf};
  let patch=XmlDiff{prolog:None,epilog:None,declaration:None,doctype:None,value:1,root:Some(child(vec![],vec![],vec![change(1,sheet)]))};
  let removal=worksheet_insertion::discover_removal(Some(&established),&patch);
  match expected {
   None=>assert!(removal.is_err()),
   Some(expected)=>{
    let actual=removal.unwrap();assert_eq!(actual.site,expected);
    let XmlNode::Element{children}= &established else{unreachable!()};
    let XmlNode::Element{children:rows,..}= &children[1] else{unreachable!()};
    let targeted=if is_cell{let XmlNode::Element{children:cells,..}=&rows[0]else{unreachable!()};&cells[index]}else{&rows[index]};
    assert!(std::ptr::eq(actual.removed,targeted));
    let root=retained_clone::RetainedCloneRef{v:established,id:(10,0,established as *const _ as usize,0)};
    let document=retained_clone::RetainedCloneRef{v:&patch,id:(11,0,&patch as *const _ as usize,0)};
    let demand=worksheet_insertion::removal_source_demand();let work=worksheet_insertion::removal_source_work().unwrap();
    let mut short=effect(demand.copy_bytes,work-1);
    assert!(worksheet_insertion::project_removal(root,document,&mut short).result.unwrap().is_none());assert_eq!(short.done,0);
    let mut paid=effect(demand.copy_bytes,work);
    let(removed,site,receipt)=worksheet_insertion::project_removal(root,document,&mut paid).result.unwrap().unwrap();
    assert_eq!(site,expected);assert!(std::ptr::eq(removed.get(),targeted));assert_eq!(paid.done,u128::from(work));assert_eq!(receipt.copied_bytes,demand.copy_bytes);
    assert!(worksheet_insertion::discover(Some(established),&patch).is_err());
    let diff=XlsxDiff{xml_parts:Some(Delta{modified:vec![XlsxXmlPartModification{id:"xl/remove.xml".into(),patch:Patch{content_type:None,document:Some(patch)}}]})};
    let issued=retained_clone::RetainedCloneRef{v:&diff,id:(17,0,&diff as *const _ as usize,0)};
    let mut matched=None;
    let quote=worksheet_insertion::WorksheetPartBinding::birth_demand();
    worksheet_insertion::WorksheetPartBinding::receive(original,issued,0,0,&mut matched,&mut effect(quote.copy_bytes,2)).result.unwrap().unwrap();
    let mut matched=matched.unwrap();
    for _ in 0..32{if matched.is_matched(){break}let d=matched.advance_demand();matched.advance(original,issued,&mut effect(d.copy_bytes,2)).result.unwrap().unwrap();}
    let quote=worksheet_insertion::WorksheetPartBinding::removal_demand::<XlsxSnapshot,XlsxDiff>();
    let work=worksheet_insertion::WorksheetPartBinding::removal_work::<XlsxSnapshot,XlsxDiff>().unwrap();
    let mut foreign=effect(quote.copy_bytes,work);foreign.issued=99;
    assert!(matched.project_removal(original,issued,&mut foreign).result.is_err());
    let mut paid=effect(quote.copy_bytes,work);
    let(node,site,receipt)=matched.project_removal(original,issued,&mut paid).result.unwrap().unwrap();
    assert!(std::ptr::eq(node.get(),targeted));assert_eq!(site,expected);
    assert_eq!(paid.done,u128::from(work));assert_eq!(receipt.copied_bytes,quote.copy_bytes);
    let quote=worksheet_insertion::WorksheetPartBinding::removal_sources_demand::<XlsxSnapshot,XlsxDiff>();
    let work=worksheet_insertion::WorksheetPartBinding::removal_sources_work::<XlsxSnapshot,XlsxDiff>().unwrap();
    let mut paid=effect(quote.copy_bytes,work);
    let sources=matched.project_removal_sources(original,issued,&mut paid).result.unwrap().unwrap();
    assert_eq!(sources.kind,IndexedEditKind::Removed);assert!(std::ptr::eq(sources.node.get(),targeted));
    assert_eq!(sources.index,index);assert_eq!(paid.done,u128::from(work));
    let mut owner=None;let birth=commit_sources::WorksheetCommitSources::birth_demand();
    commit_sources::WorksheetCommitSources::receive(&sources,&mut owner,&mut effect(birth.copy_bytes,2)).result.unwrap().unwrap();
    let mut owner=owner.unwrap();assert!(owner.is_removal());
    for _ in 0..2{
      let d=owner.demand(&sources).unwrap().unwrap();let w=owner.work_demand(&sources).unwrap();
      owner.admit(&sources,&mut effect(d.copy_bytes,w)).result.unwrap().unwrap();
    }
    let (_,issued_node)=owner.borrow(&effect(1024,1)).unwrap();assert!(std::ptr::eq(issued_node.get(),targeted));



   }
  }
 }
}
fn main(){removal_law();use retained_clone::*;use sparse_diff_plan::{NestedAdditionPath as Path,NestedModification as M};use sparse_worksheet_target::WorksheetArrayTargetCheck as C;use insertion_revision::InsertionRevisionTarget as Target;
 for existing in [false,true]{let row=element(vec![XmlNode::Text]);let sheet=element(vec![element(vec![]),row]);let snapshot=XlsxSnapshot{xml_parts:vec![XlsxXmlPart{path:"xl/表.xml".into(),document:schema::snapshot::XmlDocument{root:Some(element(vec![XmlNode::Text,sheet]))}}]};let original=RetainedCloneRef{v:&snapshot,id:(7,0,&snapshot as *const _ as usize,0)};let leaf=XmlNodeDiff::Element(ElementDiff{name:None,attributes:None,children:Some(XmlChildrenDiff{removed:vec![],added:vec![XmlChildAdded{index:1,item:XmlNode::Text}],modified:vec![]})});let sheet=if existing{XmlNodeDiff::Element(ElementDiff{name:None,attributes:None,children:Some(XmlChildrenDiff{removed:vec![],added:vec![],modified:vec![XmlChildModified{index:1,diff:leaf}]})})}else{leaf};let root=XmlNodeDiff::Element(ElementDiff{name:None,attributes:None,children:Some(XmlChildrenDiff{removed:vec![],added:vec![],modified:vec![XmlChildModified{index:1,diff:sheet}]})});let diff=XlsxDiff{xml_parts:Some(Delta{modified:vec![XlsxXmlPartModification{id:"xl/表.xml".into(),patch:Patch{content_type:None,document:Some(XmlDiff{prolog:None,epilog:None,declaration:None,doctype:None,value:1,root:Some(root)})}}]})};let authored=RetainedCloneRef{v:&diff,id:(8,0,&diff as *const _ as usize,0)};let target=Target{part:0,issuer:1,site:if existing{WorksheetChildInsertion::Cell{sheet_data:1,row:1,cell:1}}else{WorksheetChildInsertion::Row{sheet_data:1,row:1}}};let read=OriginalWorksheetRead{snapshot:&snapshot,current:true};let cx=retained_command::__job::StepContext{turn:Turn(1),p:PhantomData};let path=Path{sheet_data:M{ordinal:0,index:1},row:if existing{Some(M{ordinal:0,index:1})}else{None}};let d=C::birth_demand();let mut check=None;
 let mut short=effect(d.copy_bytes,1);assert!(C::receive(original,authored,&target,&read,path,0,0,&mut check,&cx,&mut short).result.unwrap().is_none());assert_eq!(short.done,0);let mut foreign=effect(d.copy_bytes,2);foreign.issued=2;assert!(C::receive(original,authored,&target,&read,path,0,0,&mut check,&cx,&mut foreign).result.is_err());assert!(check.is_none());let mut paid=effect(d.copy_bytes,2);assert!(C::receive(original,authored,&target,&read,path,0,0,&mut check,&cx,&mut paid).result.unwrap().is_some());
 let document=authored.project(0,|diff|&diff.xml_parts.as_ref().unwrap().modified[0]).project(0,|row|row.patch.document.as_ref().unwrap());let loan=OriginalConstructionLoan{p:PhantomData};let accepted=OriginalConstructionCompletion{accepted:true};let refused=OriginalConstructionCompletion{accepted:false};let work=OriginalWorkBorrow{p:PhantomData};let proof=OriginalWorkActionProof{finished:true,id:1};assert!(!check.as_ref().unwrap().authorizes(original,authored,document,path,0,&loan,&accepted,&work,&proof,&effect(usize::MAX,2)).unwrap());let demand=check.as_ref().unwrap().demand(original).unwrap();let units=check.as_ref().unwrap().work_demand();let mut denied=effect(demand.copy_bytes,units);assert!(check.as_mut().unwrap().advance(original,authored,&read,&cx,&loan,&refused,&work,&proof,&mut denied).result.is_err());assert_eq!(denied.done,1);let mut steps=0;loop{let current=check.as_mut().unwrap();let demand=current.demand(original).unwrap();if demand.depth==0{break}let units=current.work_demand();let mut paid=effect(demand.copy_bytes,units);assert!(current.advance(original,authored,&read,&cx,&loan,&accepted,&work,&proof,&mut paid).result.unwrap().is_some());assert_eq!(paid.done,units as u128);steps+=1;assert!(steps<100);}assert_eq!(steps,"xl/表.xml".len()+3);assert!(check.as_ref().unwrap().authorizes(original,authored,document,path,0,&loan,&accepted,&work,&proof,&effect(usize::MAX,2)).unwrap());assert!(!check.as_ref().unwrap().authorizes(original,authored,document,path,0,&loan,&refused,&work,&proof,&effect(usize::MAX,2)).unwrap());let foreign_work=OriginalWorkActionProof{finished:true,id:2};assert!(check.as_ref().unwrap().authorizes(original,authored,document,path,0,&loan,&accepted,&work,&foreign_work,&effect(usize::MAX,2)).is_err());let wrong=RetainedCloneRef{v:&diff,id:(9,0,&diff as *const _ as usize,0)};assert!(!check.as_ref().unwrap().authorizes(original,wrong,document,path,0,&loan,&accepted,&work,&proof,&effect(usize::MAX,2)).unwrap());let mut foreign=effect(d.copy_bytes,2);foreign.issued=2;assert!(C::retire(&mut check,&mut foreign).result.is_err());assert!(check.is_some());let mut plan=sparse_diff_plan::SparseDiffPreflight::new();for _ in 0..2{let demand=plan.demand(authored).unwrap();let units=plan.work_demand(authored).unwrap();let mut reply=None;drop(plan.preflight_into(authored,128,units,&mut effect(demand.copy_bytes,units),RetainedReply::borrow(&mut reply).unwrap(),false).unwrap());assert!(matches!(reply,Some(Ok(RetainedDiffPreflightAdvance::Progress(_)))));}let attach=sparse_diff_plan::SparseDiffPreflight::target_attach_demand();let mut denied=effect(attach.copy_bytes,7);assert!(plan.attach_target(original,authored,path,0,&mut check,&loan,&refused,&work,&proof,&mut denied).result.is_err());assert!(check.is_some());let mut transfer=effect(attach.copy_bytes,7);assert!(plan.attach_target(original,authored,path,0,&mut check,&loan,&accepted,&work,&proof,&mut transfer).result.unwrap().is_some());assert_eq!(transfer.done,7);assert!(check.is_none());let demand=sparse_diff_plan::SparseDiffPreflight::nested_addition_demand(path).unwrap();let units=sparse_diff_plan::SparseDiffPreflight::nested_addition_work(path).unwrap();let mut bad=effect(demand.copy_bytes,units);assert!(plan.prepare_nested_addition(original,authored,path,0,&loan,&accepted,&work,&foreign_work,&loan,&accepted,&work,&proof,&mut bad).result.is_err());let mut refused_attach=effect(demand.copy_bytes,units);assert!(plan.prepare_nested_addition(original,authored,path,0,&loan,&accepted,&work,&proof,&loan,&refused,&work,&proof,&mut refused_attach).result.is_err());assert_eq!(refused_attach.done,8);let mut foreign_attach=effect(demand.copy_bytes,units);assert!(plan.prepare_nested_addition(original,authored,path,0,&loan,&accepted,&work,&proof,&loan,&accepted,&work,&foreign_work,&mut foreign_attach).result.is_err());assert_eq!(foreign_attach.done,8);let mut paid=effect(demand.copy_bytes,units);assert!(matches!(plan.prepare_nested_addition(original,authored,path,0,&loan,&accepted,&work,&proof,&loan,&accepted,&work,&proof,&mut paid).result.unwrap(),Some(sparse_diff_plan::RootAdditionPreparation::Prepared(_))));assert_eq!(paid.done,units as u128);assert!(plan.retire_target(&loan,&accepted,&work,&proof,&mut effect(usize::MAX,4)).result.is_err());let node_demand=plan.nested_added_node_demand().unwrap();let node_work=plan.nested_added_node_work().unwrap();let mut short=effect(node_demand.copy_bytes-1,node_work);assert!(plan.nested_added_node(original,authored,0,&loan,&accepted,&work,&proof,&loan,&accepted,&work,&proof,&loan,&accepted,&work,&proof,&mut short).result.unwrap().is_none());assert_eq!(short.done,0);let mut refused_node=effect(node_demand.copy_bytes,node_work);assert!(plan.nested_added_node(original,authored,0,&loan,&accepted,&work,&proof,&loan,&accepted,&work,&proof,&loan,&refused,&work,&proof,&mut refused_node).result.is_err());assert_eq!(refused_node.done,10);let mut paid_node=effect(node_demand.copy_bytes,node_work);{let(addition,progress)=plan.nested_added_node(original,authored,0,&loan,&accepted,&work,&proof,&loan,&accepted,&work,&proof,&loan,&accepted,&work,&proof,&mut paid_node).result.unwrap().unwrap();assert_eq!(addition.part,0);let patch=diff.xml_parts.as_ref().unwrap().modified[0].patch.document.as_ref().unwrap();let typed=worksheet_insertion::validate(snapshot.xml_parts[0].document.root.as_ref(),patch,addition.site).unwrap();assert!(std::ptr::eq(typed.authored,addition.node.get()));assert_eq!(typed.index(),1);let resolved=worksheet_insertion::discover(snapshot.xml_parts[0].document.root.as_ref(),patch).unwrap();assert_eq!(resolved.site,addition.site);let mut binding=None;let quote=worksheet_insertion::WorksheetPartBinding::birth_demand();let mut denied=effect(quote.copy_bytes-1,2);
 assert!(worksheet_insertion::WorksheetPartBinding::receive(original,authored,0,0,&mut binding,&mut denied).result.unwrap().is_none());assert_eq!(denied.done,0);
 worksheet_insertion::WorksheetPartBinding::receive(original,authored,0,0,&mut binding,&mut effect(quote.copy_bytes,2)).result.unwrap().unwrap();
 let mut binding=binding.unwrap();assert!(!binding.is_matched());
 let quote=binding.advance_demand();
 let mut foreign_effect=effect(quote.copy_bytes,2);foreign_effect.issued=7;
 assert!(binding.advance(original,authored,&mut foreign_effect).result.is_err());
 let mut checked=0;
 while !binding.is_matched(){binding.advance(original,authored,&mut effect(quote.copy_bytes,2)).result.unwrap().unwrap();checked+=1;assert!(checked<100);}
 assert_eq!(checked,"xl/表.xml".len()+2);
 let mut lookup=None;
 let d=worksheet_insertion::WorksheetPartLookup::birth_demand();
 worksheet_insertion::WorksheetPartLookup::receive(original,authored,0,&mut lookup,&mut effect(d.copy_bytes,2)).result.unwrap().unwrap();
 let lookup=lookup.as_mut().unwrap();
 let mut found=None;
 for _ in 0..100{
  let d=lookup.demand();let mut paid=effect(d.copy_bytes,2);
  if let Some(receipt)=lookup.advance(original,authored,&mut found,&mut paid).result.unwrap(){
   assert_eq!(receipt.copied_bytes,d.copy_bytes);assert_eq!(paid.done,2);
   if found.is_some(){break;}
  }
 }
 assert!(found.as_ref().unwrap().is_matched());
 for paths in [vec!["xl/別.xml","xl/表.xml","xl/末.xml"],vec!["xl/表.xml","xl/表.xml"],vec!["xl/別.xml"]] {
  let unique=paths.len()==3;
  let input=XlsxSnapshot{xml_parts:paths.iter().map(|path|XlsxXmlPart{path:(*path).into(),document:schema::snapshot::XmlDocument{root:None}}).collect()};
  let original=RetainedCloneRef{v:&input,id:(17,0,&input as *const _ as usize,0)};
  let mut search=None;let mut result=None;
  let d=worksheet_insertion::WorksheetPartLookup::birth_demand();
  worksheet_insertion::WorksheetPartLookup::receive(original,authored,0,&mut search,&mut effect(d.copy_bytes,2)).result.unwrap().unwrap();
  let search=search.as_mut().unwrap();let mut refused=false;
  for _ in 0..100{
   let d=search.demand();
   if search.advance(original,authored,&mut result,&mut effect(d.copy_bytes,2)).result.is_err(){refused=true;break;}
   if result.is_some(){break;}
  }
  assert_eq!(result.is_some(),unique);assert_eq!(refused,!unique);
 }

 let mut paid=effect(lookup.demand().copy_bytes,2);
 assert!(lookup.advance(original,authored,&mut found,&mut paid).result.unwrap().is_none());

 let quote=worksheet_insertion::WorksheetPartBinding::insertion_demand::<XlsxSnapshot,XlsxDiff>();let work=worksheet_insertion::WorksheetPartBinding::insertion_work::<XlsxSnapshot,XlsxDiff>().unwrap();
 let mut paid=effect(quote.copy_bytes,work);
 let (bound,site,receipt)=binding.project_insertion(original,authored,&mut paid).result.unwrap().unwrap();
 assert_eq!(site,addition.site);assert!(std::ptr::eq(bound.get(),addition.node.get()));assert_eq!(paid.done,work as u128);assert_eq!(receipt.copied_bytes,quote.copy_bytes);
 let quote=worksheet_insertion::WorksheetPartBinding::sources_demand::<XlsxSnapshot,XlsxDiff>();let units=worksheet_insertion::WorksheetPartBinding::sources_work::<XlsxSnapshot,XlsxDiff>().unwrap();
 let mut paid=effect(quote.copy_bytes,units);
 let sources=binding.project_sources(original,authored,&mut paid).result.unwrap().unwrap();
 assert_eq!(sources.index,1);assert!(std::ptr::eq(sources.node.get(),addition.node.get()));
 assert_eq!(sources.progress.copied_bytes,quote.copy_bytes);assert_eq!(paid.done,units as u128);
 use commit_sources::WorksheetCommitSources;
 let mut aliases=None;let d=WorksheetCommitSources::birth_demand();
 assert!(WorksheetCommitSources::receive(&sources,&mut aliases,&mut effect(d.copy_bytes-1,2)).result.unwrap().is_none());
 WorksheetCommitSources::receive(&sources,&mut aliases,&mut effect(d.copy_bytes,2)).result.unwrap().unwrap();
 let mut aliases=aliases.unwrap();
 assert!(aliases.borrow(&effect(1024,1)).is_err());
 let premature=indexed_insertion::WorksheetIndexedEdit{parent:0,addition:0,index:0};assert!(aliases.commit_demand(&premature,1024,3).is_err());
 for _ in 0..2 {
  let quote=aliases.demand(&sources).unwrap().unwrap();let n=aliases.work_demand(&sources).unwrap();
  let short=aliases.admit(&sources,&mut effect(quote.copy_bytes,n-1));
  assert!(short.result.unwrap().is_none());assert_eq!(short.work,0);
  assert!(aliases.admit(&sources,&mut effect(quote.copy_bytes,n)).result.unwrap().is_some());
  let moved=aliases;aliases=moved;
 }
 let (parent,authored_node)=aliases.borrow(&effect(1024,1)).unwrap();
 assert!(std::ptr::eq(parent.get(),sources.parent.get()));assert!(std::ptr::eq(authored_node.get(),addition.node.get()));
 assert!(aliases.demand(&sources).unwrap().is_none());
 let mut edit=indexed_insertion::WorksheetIndexedEdit{parent:parent.get() as *const _ as usize,addition:authored_node.get() as *const _ as usize,index:1};
 let mut wrong=indexed_insertion::WorksheetIndexedEdit{parent:edit.parent,addition:0,index:1};
 assert!(aliases.commit_parts(&mut wrong,&effect(1024,1)).is_err());
 assert!(aliases.commit_demand(&wrong,1024,3).is_err());
 assert_eq!(aliases.commit_demand(&edit,1024,3).unwrap().copy_bytes,2);
 assert_eq!(aliases.commit_work_demand(&edit,1024,3).unwrap(),1);
 let commit=aliases.commit_parts(&mut edit,&effect(1024,1)).unwrap();
 assert_eq!(commit.owner.index,1);assert!(std::ptr::eq(commit.addition.get(),addition.node.get()));
 let mut private=XlsxSnapshot{xml_parts:vec![]};let mut swap=None;
 assert!(aliases.stage_swap(&mut edit,original,&mut private,&mut swap,&mut effect(1024,3)).result.unwrap().is_some());assert_eq!(swap.unwrap().index,1);


 let mut foreign_effect=effect(1024,1);foreign_effect.issued=7;assert!(aliases.borrow(&foreign_effect).is_err());
 assert!(aliases.retirement(&effect(1024,1)).is_err());
 let d=WorksheetCommitSources::begin_close_demand();
 assert!(aliases.begin_close(&mut effect(d.copy_bytes,1)).result.unwrap().is_none());
 assert!(aliases.begin_close(&mut effect(d.copy_bytes,2)).result.unwrap().is_some());
 assert!(aliases.admit(&sources,&mut effect(1024,10)).result.is_err());
 assert!(aliases.retirement(&effect(1024,1)).unwrap().is_some());aliases.retirement(&effect(1024,1)).unwrap().unwrap().value=None;
 assert!(aliases.borrow(&effect(1024,1)).is_err());
 assert!(aliases.retirement(&effect(1024,1)).unwrap().is_some());aliases.retirement(&effect(1024,1)).unwrap().unwrap().value=None;
 assert!(aliases.retirement(&effect(1024,1)).unwrap().is_none());assert!(aliases.terminal_is_empty());

 let quote=worksheet_insertion::WorksheetPartBinding::stage_demand::<XlsxSnapshot,XlsxDiff>();let units=worksheet_insertion::WorksheetPartBinding::stage_work::<XlsxSnapshot,XlsxDiff>().unwrap();
 let mut slot=Some(WorksheetCandidateAllocation);

 let mut witness=None;let mut staged_clone=None;
 let d=worksheet_insertion::WorksheetPartBinding::children_source_demand::<XlsxSnapshot,XlsxDiff>();let n=worksheet_insertion::WorksheetPartBinding::children_source_work::<XlsxSnapshot,XlsxDiff>().unwrap();
 let mut paid=effect(d.copy_bytes,n);
 assert_eq!(binding.receive_children_source(original,authored,&mut witness,&mut paid).result.unwrap().unwrap().copied_bytes,d.copy_bytes);
 assert_eq!(paid.done,n as u128);assert_eq!(witness.as_ref().unwrap().parent,sources.parent.get() as *const _ as usize);
 let witness=witness.unwrap();
 let mut alias=retained_clone::RetainedOwnedProjectionAdmission::default();
 let d=sources.children_alias_demand(&witness,&alias).unwrap();let n=sources.children_alias_work(&witness,&alias).unwrap();
 let mut denied=effect(d.copy_bytes-1,n);
 assert!(sources.admit_children_alias(&witness,&mut alias,&mut denied).result.unwrap().is_none());assert_eq!(denied.done,0);assert!(alias.value.is_none());
 let mut exact=effect(d.copy_bytes,n);
 assert_eq!(sources.admit_children_alias(&witness,&mut alias,&mut exact).result.unwrap().unwrap().copied_bytes,d.copy_bytes);
 assert_eq!(exact.done,n as u128);
 let mut source=Some(alias);
 let d=worksheet_insertion::WorksheetPartBinding::children_clone_demand::<XlsxSnapshot,XlsxDiff>();let n=worksheet_insertion::WorksheetPartBinding::children_clone_work::<XlsxSnapshot,XlsxDiff>().unwrap();
 let mut paid=effect(d.copy_bytes,n);
 let mut denied=effect(d.copy_bytes,n-1);
 assert!(binding.receive_children_clone(original,authored,&mut source,&mut staged_clone,&mut denied).result.unwrap().is_none());assert_eq!(denied.done,0);assert!(source.is_some());
 assert_eq!(binding.receive_children_clone(original,authored,&mut source,&mut staged_clone,&mut paid).result.unwrap().unwrap().copied_bytes,d.copy_bytes);
 assert_eq!(paid.done,n as u128);assert!(source.is_none());
 let foreign=Vec::new();let mut wrong=Some(retained_clone::RetainedOwnedProjectionAdmission{value:Some(std::ptr::NonNull::from(&foreign)),id:(0,0,0,0)});
 let mut rejected=None;
 assert!(binding.receive_children_clone(original,authored,&mut wrong,&mut rejected,&mut effect(d.copy_bytes,n)).result.is_err());
 assert!(wrong.is_some()&&rejected.is_none());


 let mut authority=None;
 let d=worksheet_insertion::WorksheetPartBinding::capture_demand::<XlsxSnapshot,XlsxDiff>();let n=worksheet_insertion::WorksheetPartBinding::capture_work::<XlsxSnapshot,XlsxDiff>().unwrap();
 let mut denied=effect(d.copy_bytes,n-1);
 assert!(binding.receive_capture_authority(original,authored,&mut staged_clone,&mut authority,&mut denied).result.unwrap().is_none());assert_eq!(denied.done,0);assert!(staged_clone.is_some());
 let mut exact=effect(d.copy_bytes,n);
 assert_eq!(binding.receive_capture_authority(original,authored,&mut staged_clone,&mut authority,&mut exact).result.unwrap().unwrap().copied_bytes,d.copy_bytes);
 assert_eq!(exact.done,n as u128);assert!(staged_clone.is_none()&&authority.is_some());
 assert!(std::ptr::eq(sources.capture_context(&effect(1024,1)).unwrap().parent.get(),sources.parent.get()));let mut foreign=effect(1024,1);foreign.issued=7;assert!(sources.capture_context(&foreign).is_err());

 let mut producer=None;
 let d=worksheet_insertion::WorksheetPartBinding::capture_transfer_demand::<XlsxSnapshot,XlsxDiff>().unwrap();let n=worksheet_insertion::WorksheetPartBinding::capture_transfer_work::<XlsxSnapshot,XlsxDiff>().unwrap();
 let mut pending=effect(d.copy_bytes,n);
 assert!(binding.transfer_capture(original,authored,&mut authority,&mut producer,&mut pending).result.is_err());assert!(authority.is_some()&&producer.is_none());
 authority.as_mut().unwrap().settle_for_test();
 let mut paid=effect(d.copy_bytes,n);
 assert_eq!(binding.transfer_capture(original,authored,&mut authority,&mut producer,&mut paid).result.unwrap().unwrap().copied_bytes,d.copy_bytes);
 assert_eq!(paid.done,n as u128);assert!(authority.is_none()&&producer.is_some());
 let mut capture=None;
 let d=worksheet_insertion::WorksheetPartBinding::capture_handback_demand::<XlsxSnapshot,XlsxDiff>();let n=worksheet_insertion::WorksheetPartBinding::capture_handback_work::<XlsxSnapshot,XlsxDiff>().unwrap();
 let mut denied=effect(d.copy_bytes-1,n);
 assert!(binding.handback_capture(original,authored,&mut producer,&mut capture,&mut denied).result.unwrap().is_none());assert_eq!(denied.done,0);assert!(producer.is_some()&&capture.is_none());
 let mut exact=effect(d.copy_bytes,n);
 assert_eq!(binding.handback_capture(original,authored,&mut producer,&mut capture,&mut exact).result.unwrap().unwrap().copied_bytes,d.copy_bytes);
 assert_eq!(exact.done,n as u128);assert!(producer.is_none());
 let mut capture=capture.unwrap();
 let mut staged=None;
 let mut denied=effect(quote.copy_bytes-1,units);
 assert!(binding.stage(original,authored,&mut capture,&mut slot,&mut staged,&mut denied).result.unwrap().is_none());assert_eq!(denied.done,0);assert!(capture.available&&slot.is_some());
 let mut exact=effect(quote.copy_bytes,units);
 let receipt=binding.stage(original,authored,&mut capture,&mut slot,&mut staged,&mut exact).result.unwrap().unwrap();
 assert_eq!(receipt.copied_bytes,quote.copy_bytes);assert_eq!(exact.done,units as u128);assert!(slot.is_none()&&!capture.available);let mut staged=staged.unwrap();assert_eq!(staged.index,1);
 let d=worksheet_insertion::WorksheetPartBinding::prepare_staged_demand::<XlsxSnapshot,XlsxDiff>(&staged).unwrap();
 let n=worksheet_insertion::WorksheetPartBinding::prepare_staged_work::<XlsxSnapshot,XlsxDiff>(&staged).unwrap();
 assert_eq!(d.depth,3);
 let mut short=effect(d.copy_bytes,n-1);
 assert!(matches!(binding.prepare_staged(original,authored,&mut staged,&mut short).result.unwrap(),IndexedEditStep::Progress(p) if p.copied_bytes==0));assert_eq!(short.done,0);
 let mut paid=effect(d.copy_bytes,n);
 assert!(matches!(binding.prepare_staged(original,authored,&mut staged,&mut paid).result.unwrap(),IndexedEditStep::Admitted(p) if p.copied_bytes==d.copy_bytes));assert_eq!(paid.done,n as u128);


 assert_eq!(sources.parent.get() as *const _ as usize, if existing {let XmlNode::Element{children}=snapshot.xml_parts[0].document.root.as_ref().unwrap()else{panic!()};let XmlNode::Element{children}= &children[1] else {panic!()}; &children[1]} else {let XmlNode::Element{children}=snapshot.xml_parts[0].document.root.as_ref().unwrap()else{panic!()}; &children[1]} as *const _ as usize);


 let forged=RetainedCloneRef{v:&diff,id:(99,0,&diff as *const _ as usize,0)};
 assert!(binding.advance(original,forged,&mut effect(quote.copy_bytes,2)).result.is_err());let original_root=original.project(0,|s|s.xml_parts[0].document.root.as_ref().unwrap());let quote=worksheet_insertion::source_demand();let units=worksheet_insertion::source_work().unwrap();
 let mut short=effect(quote.copy_bytes-1,units);
 assert!(worksheet_insertion::project(original_root,document,&mut short).result.unwrap().is_none());assert_eq!(short.done,0);
 let mut paid=effect(quote.copy_bytes,units);
 let (source,site,projection_progress)=worksheet_insertion::project(original_root,document,&mut paid).result.unwrap().unwrap();
 assert_eq!(site,addition.site);assert!(std::ptr::eq(source.get(),addition.node.get()));assert_eq!(paid.done,units as u128);assert_eq!(projection_progress.copied_bytes,quote.copy_bytes);assert!(std::ptr::eq(resolved.authored,typed.authored));assert!(matches!(addition.site,WorksheetChildInsertion::Cell{sheet_data:1,row:1,cell:1} if existing)||matches!(addition.site,WorksheetChildInsertion::Row{sheet_data:1,row:1} if !existing));let node=addition.node;let XmlNodeDiff::Element(root)=diff.xml_parts.as_ref().unwrap().modified[0].patch.document.as_ref().unwrap().root.as_ref().unwrap()else{panic!()};let XmlNodeDiff::Element(sheet)=&root.children.as_ref().unwrap().modified[0].diff else{panic!()};let leaf=if existing{let XmlNodeDiff::Element(row)=&sheet.children.as_ref().unwrap().modified[0].diff else{panic!()};row}else{sheet};assert!(std::ptr::eq(node.get(),&leaf.children.as_ref().unwrap().added[0].item));assert_eq!(progress.copied_bytes,node_demand.copy_bytes);}assert_eq!(paid_node.done,node_work as u128);
 use indexed_preflight::{SettledInsertionAction as A,WorksheetInsertionReceipts as R,worksheet_insertion_birth_demand,worksheet_insertion_birth_work,receive_worksheet_insertion};
 let opened=A{loan:&loan,completion:&accepted,work:&work,proof:&proof};
 let refused_action=A{completion:&refused,..opened};
 let receipts=R{target:opened,transfer:opened,addition:opened};
 let quote=worksheet_insertion_birth_demand(&plan).unwrap();let units=worksheet_insertion_birth_work(&plan).unwrap();
 let XmlNode::Element{children}=snapshot.xml_parts[0].document.root.as_ref().unwrap()else{panic!()};
 let sheet=&children[1];let XmlNode::Element{children}=sheet else{panic!()};let parent=if existing{&children[1]}else{sheet};
 let mut capture=RetainedXmlChildrenClone{parent:parent as *const _ as usize,available:true};let mut candidate=Some(WorksheetCandidateAllocation);let mut indexed=None;
 let mut short=effect(quote.copy_bytes,units-1);
 assert!(receive_worksheet_insertion(&mut plan,original,authored,0,receipts,&mut capture,&mut candidate,&mut indexed,&mut short).result.unwrap().is_none());assert_eq!(short.done,0);
 let mut denied=effect(quote.copy_bytes,units);
 assert!(receive_worksheet_insertion(&mut plan,original,authored,0,R{addition:refused_action,..receipts},&mut capture,&mut candidate,&mut indexed,&mut denied).result.is_err());
 assert!(capture.available&&candidate.is_some()&&indexed.is_none());
 let mut foreign_capture=RetainedXmlChildrenClone{parent:0,available:true};
 assert!(receive_worksheet_insertion(&mut plan,original,authored,0,receipts,&mut foreign_capture,&mut candidate,&mut indexed,&mut effect(quote.copy_bytes,units)).result.is_err());assert!(foreign_capture.available&&candidate.is_some());
 let mut admitted=effect(quote.copy_bytes,units);
 let receipt=receive_worksheet_insertion(&mut plan,original,authored,0,receipts,&mut capture,&mut candidate,&mut indexed,&mut admitted).result.unwrap().unwrap();
 let indexed=indexed.unwrap();assert_eq!(indexed.parent,parent as *const _ as usize);assert_eq!(indexed.index,1);assert_ne!(indexed.addition,0);
 assert_eq!(receipt.copied_bytes,quote.copy_bytes);assert_eq!(admitted.done,units as u128);assert!(!capture.available&&candidate.is_none());
 use indexed_preflight::{worksheet_insertion_sources_demand,worksheet_insertion_sources_work,borrow_worksheet_insertion_sources};
 let reborrow=worksheet_insertion_sources_demand(&plan).unwrap();let reborrow_units=worksheet_insertion_sources_work(&plan).unwrap();
 let mut next=effect(reborrow.copy_bytes,reborrow_units);
 {let again=borrow_worksheet_insertion_sources(&mut plan,original,authored,0,receipts,&mut next).result.unwrap().unwrap();
 assert_eq!(again.parent.get() as *const _ as usize,indexed.parent);assert_eq!(again.addition.get() as *const _ as usize,indexed.addition);
 assert_eq!(again.index,indexed.index);assert_eq!(again.progress.copied_bytes,reborrow.copy_bytes);}
 assert_eq!(next.done,reborrow_units as u128);
 let forged=RetainedCloneRef{v:&snapshot,id:(33,0,&snapshot as *const _ as usize,0)};
 assert!(borrow_worksheet_insertion_sources(&mut plan,forged,authored,0,receipts,&mut effect(reborrow.copy_bytes,reborrow_units)).result.is_err());

let demand=sparse_diff_plan::SparseDiffPreflight::nested_addition_borrow_demand(path).unwrap();let units=sparse_diff_plan::SparseDiffPreflight::nested_addition_borrow_work(path);let wrong_snapshot=RetainedCloneRef{v:&snapshot,id:(77,0,&snapshot as *const _ as usize,0)};let mut wrong_original=effect(demand.copy_bytes,units);assert!(plan.nested_addition_parts(wrong_snapshot,authored,0,&loan,&accepted,&work,&proof,&loan,&accepted,&work,&proof,&loan,&accepted,&work,&proof,&mut wrong_original).result.is_err());assert_eq!(wrong_original.done,7);let mut refused_birth=effect(demand.copy_bytes,units);assert!(plan.nested_addition_parts(original,authored,0,&loan,&accepted,&work,&proof,&loan,&accepted,&work,&proof,&loan,&refused,&work,&proof,&mut refused_birth).result.is_err());assert_eq!(refused_birth.done,9);let mut foreign_birth=effect(demand.copy_bytes,units);assert!(plan.nested_addition_parts(original,authored,0,&loan,&accepted,&work,&proof,&loan,&accepted,&work,&proof,&loan,&accepted,&work,&foreign_work,&mut foreign_birth).result.is_err());assert_eq!(foreign_birth.done,9);{let mut paid=effect(demand.copy_bytes,units);let (frame,children,_)=plan.nested_addition_parts(original,authored,0,&loan,&accepted,&work,&proof,&loan,&accepted,&work,&proof,&loan,&accepted,&work,&proof,&mut paid).result.unwrap().unwrap();let (node,_)=frame.project(children,&mut effect(usize::MAX,6)).result.unwrap().unwrap();assert!(matches!(node.get(),XmlNode::Text));}let demand=plan.addition_retirement_demand().unwrap();let units=plan.nested_addition_retirement_work();let unfinished=OriginalWorkActionProof{finished:false,id:1};assert!(plan.retire_nested_addition(&loan,&accepted,&work,&unfinished,&mut effect(demand.copy_bytes,units)).result.is_err());let completion=if existing{&accepted}else{&refused};assert!(plan.retire_nested_addition(&loan,completion,&work,&proof,&mut effect(demand.copy_bytes,units)).result.unwrap().is_some());assert!(plan.retire_target(&loan,&accepted,&work,&unfinished,&mut effect(usize::MAX,4)).result.is_err());let completion=if existing{&accepted}else{&refused};assert!(plan.retire_target(&loan,completion,&work,&proof,&mut effect(usize::MAX,4)).result.unwrap().is_some());plan.document_retirement().unwrap().value=None;assert!(plan.retire_witness(&mut effect(usize::MAX,2)).result.unwrap().is_some());assert!(plan.terminal_is_empty());
 let bad_target=Target{part:0,issuer:1,site:if existing{WorksheetChildInsertion::Cell{sheet_data:1,row:1,cell:0}}else{WorksheetChildInsertion::Row{sheet_data:1,row:0}}};let mut bad=None;assert!(C::receive(original,authored,&bad_target,&read,path,0,0,&mut bad,&cx,&mut effect(d.copy_bytes,2)).result.unwrap().is_some());let mut failed=false;for _ in 0..100{let state=bad.as_mut().unwrap();let demand=state.demand(original).unwrap();if demand.depth==0{break}let units=state.work_demand();if state.advance(original,authored,&read,&cx,&loan,&accepted,&work,&proof,&mut effect(demand.copy_bytes,units)).result.is_err(){failed=true;break}}assert!(failed);assert!(C::retire(&mut bad,&mut effect(d.copy_bytes,2)).result.unwrap().is_some());
 let other=XlsxSnapshot{xml_parts:vec![XlsxXmlPart{path:"xl/別.xml".into(),document:schema::snapshot::XmlDocument{root:Some(element(vec![XmlNode::Text,element(vec![element(vec![]),element(vec![XmlNode::Text])])]))}}]};let other_source=RetainedCloneRef{v:&other,id:(19,0,&other as *const _ as usize,0)};let other_read=OriginalWorksheetRead{snapshot:&other,current:true};let mut bad=None;assert!(C::receive(other_source,authored,&target,&other_read,path,0,0,&mut bad,&cx,&mut effect(d.copy_bytes,2)).result.unwrap().is_some());let mut failed=false;for _ in 0..100{let state=bad.as_mut().unwrap();let demand=state.demand(other_source).unwrap();if demand.depth==0{break}let units=state.work_demand();if state.advance(other_source,authored,&other_read,&cx,&loan,&accepted,&work,&proof,&mut effect(demand.copy_bytes,units)).result.is_err(){failed=true;break}}assert!(failed);assert!(C::retire(&mut bad,&mut effect(d.copy_bytes,2)).result.unwrap().is_some());
 let mut compound=diff;
 let document=compound.xml_parts.as_mut().unwrap().modified[0].patch.document.as_mut().unwrap();
 if existing {
  let XmlNodeDiff::Element(root)=document.root.as_mut().unwrap()else{panic!()};
  let children=root.children.as_mut().unwrap();
  children.modified.push(XmlChildModified{index:0,diff:XmlNodeDiff::Replace{node:None}});
 }else{document.prolog=Some(());}
 let compound=RetainedCloneRef{v:&compound,id:(44,0,&compound as *const _ as usize,0)};
 let mut wrong=None;
 assert!(C::receive(original,compound,&target,&read,path,0,0,&mut wrong,&cx,&mut effect(d.copy_bytes,2)).result.unwrap().is_some());
 let mut refused=false;
 for _ in 0..100{
  let state=wrong.as_mut().unwrap();let demand=state.demand(original).unwrap();if demand.depth==0{break;}
  let units=state.work_demand();
  if state.advance(original,compound,&read,&cx,&loan,&accepted,&work,&proof,&mut effect(demand.copy_bytes,units)).result.is_err(){refused=true;break;}
 }
 assert!(refused);

 }
 println!("actual worksheet target checker matched issued snapshot, UTF-8 part path, physical slot and authored nested diff");}
""".replace('TARGET',str(source)).replace('SHAPE',shape).replace('COMMIT_SOURCES',str(commit_sources)).replace('BRIDGE',str(bridge))
with tempfile.TemporaryDirectory(dir=ticket/'🗑️generated') as d:
 d=Path(d);src=d/'law.rs';src.write_text(header+prefix+law)
 subprocess.run([shutil.which('rustc'),'--edition=2021','-A','warnings',str(src),'-o',str(d/'law')],check=True,timeout=30)
 subprocess.run([str(d/'law')],check=True,timeout=10)
