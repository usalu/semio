"""🧪 Run XLSX anchor slot custody with the native typed allocator."""
import ast
import json
from pathlib import Path
import shutil
import subprocess
import tempfile
import xml.dom.minidom as xml

ticket = Path(__file__).parent
root = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx")
owner = next(root.rglob("🧵️retained-source/🦀️.rs")).parent / "anchor-slot.rs"
fixture = json.loads((ticket / "xlsx-array-anchor-backing-law.json").read_text())
cell = xml.parseString(fixture["xml"]).documentElement
formula = cell.firstChild
expected = [cell.tagName, formula.tagName, cell.getAttribute("r"), formula.getAttribute("t"), formula.getAttribute("ref"), formula.firstChild.data]
literal = ", ".join(json.dumps(value) for value in expected)
vocabulary = next(root.rglob("🗣️vocabulary/🦀️.rs")).parent
tree = ast.parse((ticket / "audit-xlsx-array-anchor-lexemes.py").read_text())
support = next(ast.literal_eval(n.value) for n in tree.body if isinstance(n, ast.Assign) and isinstance(n.targets[0], ast.Name) and n.targets[0].id == "support")
storage = Path("🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/📦️storage/🦀️.rs").read_text()
storage = storage[storage.index("use crate::"):storage.index("#[cfg(test)]")]
storage = "\n".join(l for l in storage.splitlines() if not l.startswith("#[path="))
support += r'''
pub type RetainedCloneGrant=Grant;
pub use retained_clone::retained_clone_grant_admits;
pub enum ValueRefusalKind{AllocationFailed,WorkLimit,InvariantViolated}
impl ValueError{fn literal(_:ValueRefusalKind,message:&'static str)->Self{Self::invariant(message)}}
impl RetainedAllocationEffect<'_>{
 fn performed_work(&self)->u128{self.work as u128}
 fn maximum_work_units(&self)->u64{(self.fuel+self.work) as u64}
 fn work_source_turn(&self)->Option<()>{Some(())}
}
pub struct RetainedWorkOutcome<T=RetainedCloneStep,E=ValueError>{pub result:Result<T,E>,pub work:u128}
pub enum RetainedWorkPoll<T=RetainedCloneStep,E=ValueError>{Pending{work:u128},Complete(RetainedWorkOutcome<T,E>)}
extern crate self as semio_s_artifact_stdio_xml;
pub mod schema{pub mod snapshot{pub use crate::{XmlAttr,XmlNode};}}


extern crate self as semio_os_kernel;
pub trait ErasedSnapshotRetirement {}
impl<T> ErasedSnapshotRetirement for T {}
pub mod os_store{pub mod snapshot_read{
 use super::super::*;
 pub fn artifact_retirement_owned_birth_demands<T>(_:&Option<T>)->Result<RetirementDemand,ValueError>{
  Ok(RetirementDemand{copy_bytes:std::mem::size_of::<Option<T>>(),..Default::default()})
 }
 pub fn artifact_retirement_box_demands(_: &Box<dyn ErasedSnapshotRetirement>,_:usize)->Result<RetirementDemand,ValueError>{
  Ok(RetirementDemand{copy_bytes:std::mem::size_of::<Option<Box<dyn ErasedSnapshotRetirement>>>(),..Default::default()})
 }
 pub fn artifact_retirement_admit_owned<T:'static>(input:&mut Option<T>,child:&mut Option<Box<dyn ErasedSnapshotRetirement>>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{
  assert!(child.is_none()&&input.is_some());
  assert!(effect.performed(1).unwrap());
  *child=Some(Box::new(input.take().unwrap()));
  RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:1}
 }
 pub fn artifact_retirement_box_close_step(child:&mut Option<Box<dyn ErasedSnapshotRetirement>>,_:usize,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkPoll{
  assert!(child.is_some());
  assert!(effect.performed(1).unwrap());
  drop(child.take());
  RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:1})
 }
}}
extern crate self as semio_plugin;
pub mod retained_command{pub mod __job{
 pub use crate::{close_original_source_effect_step,InteractiveJobCloseStep,OriginalTurnFailure,StepContext,receive_original_retained_work};
}}
#[derive(Default)]
pub struct StepContext<'a>{source:u64,copy_bytes:usize,retiring:bool,refuse:bool,work:u128,mark:std::marker::PhantomData<&'a()>}
pub type OriginalTurnFailure=ValueError;
pub enum InteractiveJobCloseStep{Complete{progress:RetainedCloneProgress},Pending{progress:RetainedCloneProgress}}
struct Parent;
impl Parent{fn validate_borrowed_context(&self,_:&StepContext<'_>)->Result<(),ValueError>{Ok(())}}
impl StepContext<'_>{
 fn original_source_parent(&self)->Result<Parent,ValueError>{Ok(Parent)}
 fn original_retirement_active(&self)->bool{self.retiring}
 fn is_cancelled(&self)->bool{false}
 fn should_yield(&self)->bool{self.work>0}
 fn retirement_should_yield(&self)->bool{self.work>0}
 fn admit_work_step(&self,d:RetirementDemand)->Result<bool,ValueError>{Ok(self.copy_bytes>=d.copy_bytes&&self.work==0)}
 fn fuel_remaining(&self)->u64{u64::from(self.work==0)}
 fn retained_work_can_enter(&self,d:RetirementDemand)->bool{self.copy_bytes>=d.copy_bytes}
 fn retained_grant(&self)->Grant{let mut g=effect(RetirementDemand{copy_bytes:self.copy_bytes,..Default::default()}).grant;g.maximum_capacity_bytes=usize::MAX;g.maximum_release_bytes=usize::MAX;g}
 fn with_original_source_effect<R>(&self,g:Grant,f:impl FnOnce((),&mut RetainedAllocationEffect<'_>)->R)->Result<Option<(R,u128)>,ValueError>{
  let mut e=RetainedAllocationEffect::new(1,g.maximum_copy_bytes,self.fuel_remaining() as usize);
  e.grant=g;
  let result=f((),&mut e);
  Ok(Some((result,e.work as u128)))
 }
}
pub fn receive_original_retained_work(cx:&mut StepContext<'_>,turn:RetainedWorkOutcome)->Result<RetainedCloneStep,ValueError>{
 cx.work+=turn.work;
 if cx.refuse&&turn.work>0{return Err(ValueError::invariant("work receipt refused"));}
 turn.result
}
pub fn close_original_source_effect_step(cx:&mut StepContext<'_>,d:RetirementDemand,f:impl FnOnce(&mut RetainedAllocationEffect<'_>)->RetainedWorkPoll)->Result<InteractiveJobCloseStep,ValueError>{
 if cx.copy_bytes<d.copy_bytes{return Ok(InteractiveJobCloseStep::Pending{progress:Default::default()});}
 let Some((RetainedWorkPoll::Complete(turn),_))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|f(effect))? else{unreachable!()};
 let step=receive_original_retained_work(cx,turn)?;
 Ok(match step{
  RetainedCloneStep::Complete(progress)=>InteractiveJobCloseStep::Complete{progress},
  RetainedCloneStep::Progress(progress)=>InteractiveJobCloseStep::Pending{progress},
 })
}
struct OriginalWorksheetRead{source:u64,live:bool}
impl OriginalWorksheetRead{
 fn current(&self)->bool{self.live}
 fn snapshot(&self)->&u64{&self.source}
}
pub struct ArrayCreationPreview{source:u64,mark:Option<(usize,usize,usize)>,formula:Option<String>}
fn identity(s:&String)->(usize,usize,usize){(s.as_ptr() as usize,s.len(),s.capacity())}
impl ArrayCreationPreview{
 fn matches_snapshot_ref(&self,source:&u64)->bool{self.source==*source}
 fn matches_transferred_anchor_formula(&self,formula:&String)->bool{self.mark==Some(identity(formula))}
 fn holds_anchor_formula_storage(&self,origin:(usize,usize,usize))->bool{self.mark.is_none()&&self.formula.as_ref().is_some_and(|s|identity(s)==origin)}
 fn restore_anchor_formula(&mut self,formula:&mut Option<String>)->Result<(),&'static str>{
  if !formula.as_ref().is_some_and(|s|self.matches_transferred_anchor_formula(s)){return Err("wrong original formula");}
  self.formula=formula.take();self.mark=None;Ok(())
 }
}
mod insertion_revision{
 use super::*;
 #[derive(Clone,Copy,PartialEq,Eq)] pub struct InsertionRevisionTarget(pub u64,pub WorksheetChildInsertion);
 impl InsertionRevisionTarget{
  pub(super) fn assembly_issuer(&self,read:&OriginalWorksheetRead,cx:&StepContext<'_>)->bool{read.source==self.0&&cx.source==self.0}
  pub(super) fn assembly_site(&self)->WorksheetChildInsertion{self.1}
 }

 pub mod birth{
  use super::*;
  use std::sync::{Arc,Mutex};
  #[derive(Default)]
  pub struct InsertionFutureBirth{vacant:bool,published:bool}
  impl InsertionFutureBirth{
   pub fn is_published(&self)->bool{self.published}
   pub fn is_vacant(&self)->bool{self.vacant}
   pub(crate) fn allocate(&mut self,_:&Option<InsertionRevisionTarget>,source:&Option<OriginalWorksheetRead>,node:&Option<Box<Option<XmlNode>>>,_:&Option<Arc<Mutex<RevisionPollTurn>>>,_:u64,_:[u8;32],_:&Arc<XlsxSnapshot>,_:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
    assert!(source.is_some()&&node.as_ref().is_some_and(|node|node.is_some()));self.vacant=true;Ok(true)
   }
   pub(crate) fn publish(&mut self,target:&mut Option<InsertionRevisionTarget>,source:&mut Option<OriginalWorksheetRead>,node:&mut Option<Box<Option<XmlNode>>>,_:&mut Option<Arc<Mutex<RevisionPollTurn>>>,_:u64,_:[u8;32],_:&Arc<XlsxSnapshot>,_:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
    assert!(target.is_some()&&source.is_some()&&node.as_ref().is_some_and(|node|node.is_some()));self.published=true;Ok(true)
   }
  }
 }
}
impl ValueError{fn retained_progress(&self)->RetainedCloneProgress{self.1}}

pub struct XmlAttr{pub name:String,pub value:String}
pub enum XmlNode{Element{name:String,attrs:Vec<XmlAttr>,children:Vec<XmlNode>},Text{text:String}}
extern crate self as semio_s_artifact_stdio_xlsx_base_model;
extern crate self as semio_s_artifact_stdio_xlsx_base_mutations;
#[derive(Clone,Copy,PartialEq,Eq)]
pub enum WorksheetChildInsertion{Row{sheet_data:usize,row:usize},Cell{sheet_data:usize,row:usize,cell:usize}}
pub struct RevisionPollTurn;
pub type XlsxSnapshot=u64;
pub mod standards{pub mod v_ecma_376{pub mod subsets{pub mod base{pub mod schema{pub mod snapshot{pub use crate::XlsxSnapshot;} pub mod mutations{pub mod recalculation{pub use crate::ArrayCreationPreview;}} pub mod vocabulary{
 pub mod revision{pub use crate::{XmlNode,WorksheetChildInsertion,RevisionPollTurn};}
 pub mod array_anchor{pub use crate::array_anchor::*;}
 pub mod array_anchor_funding{pub use crate::funding::*;}
}}}}}}

'''
law = r'''
use slot::AnchorSlotBacking;
use funding::FundedArrayAnchor;
use array_anchor::ArrayAnchorParts;
fn attr(name:&str,value:&str)->XmlAttr{XmlAttr{name:name.into(),value:value.into()}}
fn funded_cursor()->(FundedArrayAnchor,usize){
 let [cell,formula,reference,kind,range,expression]=EXPECTED;
 let expression=expression.to_owned();
 let marker=expression.as_ptr() as usize;
 let mut parts=Some(ArrayAnchorParts{
  cell_name:cell.into(),formula_name:formula.into(),reference:attr("r",reference),array_type:attr("t",kind),
  array_ref:attr("ref",range),expression,cell_attrs:Vec::with_capacity(1),formula_attrs:Vec::with_capacity(2),
  formula_children:Vec::with_capacity(1),cell_children:Vec::with_capacity(1),
 });
 let mut out=None;
 let d=FundedArrayAnchor::receive_demand();
 FundedArrayAnchor::receive(&mut parts,&mut out,&mut effect(d)).unwrap();
 let mut out=out.unwrap();
 for _ in 0..5{let d=out.advance_demand().unwrap();out.advance(&mut effect(d)).unwrap();}
 (out,marker)
}

fn effect(d:RetirementDemand)->RetainedAllocationEffect<'static>{
 let mut e=RetainedAllocationEffect::new(1,d.copy_bytes,1);
 e.grant.maximum_capacity_bytes=d.capacity_bytes;e.grant.maximum_release_bytes=d.release_bytes;e
}

fn staged_law() {
 use anchor_staging::ArrayAnchorStaging;
 for missing_row in [false,true] {
  for cut in 0..=11 {
   let site=if missing_row {WorksheetChildInsertion::Row{sheet_data:1,row:2}} else {WorksheetChildInsertion::Cell{sheet_data:1,row:2,cell:0}};
   let [cell,formula,reference,kind,range,expression]=EXPECTED;
   let expression=expression.to_owned();
   let original=expression.as_ptr() as usize;
   let mut parts=Some(ArrayAnchorParts{
    cell_name:cell.into(),formula_name:formula.into(),reference:attr("r",reference),array_type:attr("t",kind),array_ref:attr("ref",range),
    expression,cell_attrs:Vec::with_capacity(1),formula_attrs:Vec::with_capacity(2),formula_children:Vec::with_capacity(1),cell_children:Vec::with_capacity(1),
   });
   let mut row=missing_row.then(||XmlNode::Element{name:"s:row".into(),attrs:vec![attr("r","2")],children:Vec::with_capacity(1)});
   let mut stage=ArrayAnchorStaging::default();
   for _ in 0..cut {
    let Some(d)=stage.demand(site).unwrap() else{break;};
    let mut short=effect(d);short.grant.maximum_copy_bytes-=1;
    assert_eq!(stage.advance(site,&mut parts,&mut row,&mut short).work,0);
    let mut paid=effect(d);
    let receipt=stage.advance(site,&mut parts,&mut row,&mut paid);
    assert_eq!(receipt.work,1);
    let p=receipt.result.unwrap().progress();
    assert_eq!((p.copied_bytes,p.retained_capacity_bytes),(d.copy_bytes,d.capacity_bytes));
   }
   if stage.demand(site).unwrap().is_none(){
    let different=WorksheetChildInsertion::Row{sheet_data:5,row:6};
    assert!(stage.demand(different).is_err());
    let boxed=stage.boxed_slot().take().unwrap();
    assert!(stage.close_demand().is_err());
    *stage.boxed_slot()=Some(Box::new(None));
    assert!(stage.close_demand().is_err());
    *stage.boxed_slot()=Some(boxed);
   }
   let mut close_turns=0;
   while let Some(d)=stage.close_demand().unwrap(){
    let mut short=effect(d);short.grant.maximum_copy_bytes-=1;
    assert_eq!(stage.close(&mut parts,&mut row,&mut short).work,0);
    let mut paid=effect(d);
    let receipt=stage.close(&mut parts,&mut row,&mut paid);
    assert_eq!(receipt.work,1);
    let p=receipt.result.unwrap().progress();
    assert_eq!((p.copied_bytes,p.released_bytes),(d.copy_bytes,d.release_bytes));
    close_turns+=1;
    assert!(close_turns<=12);
   }
   assert!(stage.boxed_slot().is_none());
   assert_eq!(parts.unwrap().expression.as_ptr() as usize,original);
   assert_eq!(row.is_some(),missing_row);
  }
 }
 println!("Verified funded row and cell staging, wrong site and box refusal, and cancellation at every assembly cut.");
}

fn original_law(){
 use anchor_original::OriginalAnchorStaging;
 for refuse in [false,true]{
  let site=WorksheetChildInsertion::Cell{sheet_data:1,row:2,cell:0};
  let target=insertion_revision::InsertionRevisionTarget(1,site);
  let live=OriginalWorksheetRead{source:1,live:true};
  let stale=OriginalWorksheetRead{source:1,live:false};
  let mut stage=OriginalAnchorStaging::default();
  let copy=OriginalAnchorStaging::receive_demand().copy_bytes;
  let mut foreign=StepContext{source:2,copy_bytes:copy,..Default::default()};
  assert!(stage.receive(&target,&live,&mut foreign).is_err());
  let mut short=StepContext{source:1,copy_bytes:copy-1,..Default::default()};
  assert!(!stage.receive(&target,&live,&mut short).unwrap());
  let mut full=StepContext{source:1,copy_bytes:copy,..Default::default()};
  assert!(stage.receive(&target,&live,&mut full).unwrap());
  assert_eq!(full.work,1);
  let [cell,formula,reference,kind,range,expression]=EXPECTED;
  let expression=expression.to_owned();
  let original=expression.as_ptr() as usize;
  let mut parts=Some(ArrayAnchorParts{
   cell_name:cell.into(),formula_name:formula.into(),reference:attr("r",reference),array_type:attr("t",kind),array_ref:attr("ref",range),
   expression,cell_attrs:Vec::with_capacity(1),formula_attrs:Vec::with_capacity(2),formula_children:Vec::with_capacity(1),cell_children:Vec::with_capacity(1),
  });
  let mut row=None;
  for n in 0..15{
   let Some(d)=stage.demand().unwrap() else{break;};
   let mut turn=StepContext{source:1,copy_bytes:d.copy_bytes,refuse:refuse&&n==1,..Default::default()};
   let result=stage.advance(&live,&mut parts,&mut row,&mut turn);
   assert_eq!(turn.work,1);
   if refuse&&n==1{assert!(result.is_err());break;}
   if result.unwrap(){break;}
  }
  if !refuse{
   assert!(stage.staged_node().is_some());
   let mut birth=insertion_revision::birth::InsertionFutureBirth::default();
   let mut wrong_target=Some(insertion_revision::InsertionRevisionTarget(1,WorksheetChildInsertion::Cell{sheet_data:1,row:2,cell:1}));
   let mut read_slot=Some(OriginalWorksheetRead{source:1,live:true});
   let mut alias=None;
   let owner=std::sync::Arc::new(1);
   let mut turn=StepContext{source:1,copy_bytes:usize::MAX,..Default::default()};
   assert!(stage.advance_revision_birth(&mut birth,&mut wrong_target,&mut read_slot,&mut alias,1,[0;32],&owner,&mut turn).is_err());
   let mut target_slot=Some(target);
   assert!(!stage.advance_revision_birth(&mut birth,&mut target_slot,&mut read_slot,&mut alias,1,[0;32],&owner,&mut turn).unwrap());
   assert!(stage.advance_revision_birth(&mut birth,&mut target_slot,&mut read_slot,&mut alias,1,[0;32],&owner,&mut turn).unwrap());
   let node=stage.boxed_slot().take().expect("paid stable node");
   let identity=node.as_ref() as *const _ as usize;
   let control=std::sync::Arc::new(std::sync::Mutex::new(RevisionPollTurn));
   let mut input=Some((target,OriginalWorksheetRead{source:1,live:false},node,std::sync::Arc::clone(&control),Ok(handback::RevisionHashStream)));
   let mut target_out=None;
   let mut control_out=None;
   let mut read=None;
   let demand=handback::restore_insertion_handback_demand();
   let mut short=StepContext{source:1,copy_bytes:demand.copy_bytes-1,retiring:true,..Default::default()};
   assert!(!handback::restore_insertion_handback(&mut input,&mut stage,&mut read,handback::InsertionRevisionHandback{target:&mut target_out,control:&mut control_out},&mut short).unwrap());
   assert!(input.is_some()&&read.is_none()&&target_out.is_none()&&control_out.is_none());
   let mut wrong=StepContext{source:2,copy_bytes:demand.copy_bytes,retiring:true,..Default::default()};
   assert!(handback::restore_insertion_handback(&mut input,&mut stage,&mut read,handback::InsertionRevisionHandback{target:&mut target_out,control:&mut control_out},&mut wrong).is_err());
   let mut paid=StepContext{source:1,copy_bytes:demand.copy_bytes,retiring:true,..Default::default()};
   let node=input.as_mut().unwrap().2.as_mut().take().unwrap();
   let original_box=std::mem::replace(&mut input.as_mut().unwrap().2,Box::new(Some(node)));
   assert!(handback::restore_insertion_handback(&mut input,&mut stage,&mut read,handback::InsertionRevisionHandback{target:&mut target_out,control:&mut control_out},&mut paid).is_err());
   let node=input.as_mut().unwrap().2.as_mut().take().unwrap();
   input.as_mut().unwrap().2=original_box;
   *input.as_mut().unwrap().2=Some(node);
   assert!(handback::restore_insertion_handback(&mut input,&mut stage,&mut read,handback::InsertionRevisionHandback{target:&mut target_out,control:&mut control_out},&mut paid).unwrap());
   assert_eq!(paid.work,1);
   assert!(target_out==Some(target));
   assert_eq!(read.as_ref().unwrap().source,1);
   assert!(std::sync::Arc::ptr_eq(&control,&control_out.unwrap()));
   assert_eq!(stage.boxed_slot().as_ref().unwrap().as_ref() as *const _ as usize,identity);
  }
  let mut next=StepContext{source:1,copy_bytes:usize::MAX,..Default::default()};
  assert!(stage.advance(&stale,&mut parts,&mut row,&mut next).is_err());
  if refuse{assert!(stage.advance(&live,&mut parts,&mut row,&mut next).is_err());}
  let mut wrong=StepContext{source:2,copy_bytes:usize::MAX,retiring:true,..Default::default()};
  assert!(stage.close(&stale,&mut parts,&mut row,&mut wrong).is_err());
  while let Some(d)=stage.close_demand().unwrap(){
   let mut turn=StepContext{source:1,copy_bytes:d.copy_bytes,retiring:true,..Default::default()};
   stage.close(&stale,&mut parts,&mut row,&mut turn).unwrap();
   assert_eq!(turn.work,1);
  }
  assert!(stage.boxed_slot().is_none());
  let marker=identity(&parts.as_ref().unwrap().expression);
  let mut payload=anchor_retirement::ArrayAnchorPayloadClose::default();
  assert!(payload.demand(&parts,&row,usize::MAX).is_err());
  let copy=anchor_retirement::ArrayAnchorPayloadClose::formula_demand().copy_bytes;
  let mut short=StepContext{source:1,copy_bytes:copy-1,retiring:true,..Default::default()};
  assert!(!payload.take_formula(&target,&stale,parts.as_mut().unwrap(),&mut short).unwrap());
  let mut turn=StepContext{source:1,copy_bytes:copy,retiring:true,..Default::default()};
  assert!(payload.take_formula(&target,&stale,parts.as_mut().unwrap(),&mut turn).unwrap());
  assert!(payload.demand(&parts,&row,usize::MAX).is_err());
  let mut wrong=ArrayCreationPreview{source:1,mark:Some((0,0,0)),formula:None};
  let mut turn=StepContext{source:1,copy_bytes:usize::MAX,retiring:true,..Default::default()};
  assert!(payload.return_formula(&target,&stale,&mut wrong,&mut turn).is_err());
  assert_eq!(turn.work,0);
  let mut preview=ArrayCreationPreview{source:1,mark:Some(marker),formula:None};
  let mut refused=StepContext{source:1,copy_bytes:usize::MAX,retiring:true,refuse:true,..Default::default()};
  assert!(payload.return_formula(&target,&stale,&mut preview,&mut refused).is_err());
  assert_eq!(refused.work,1);
  assert!(payload.demand(&parts,&row,usize::MAX).is_err());
  assert!(payload.return_formula(&target,&stale,&mut preview,&mut turn).unwrap());
  assert_eq!(turn.work,1);
  let formula=preview.formula.unwrap();
  assert_eq!(formula,EXPECTED[5]);
  assert_eq!(formula.as_ptr() as usize,original);
  while let Some(d)=payload.demand(&parts,&row,usize::MAX).unwrap(){
   let mut turn=StepContext{source:1,copy_bytes:d.copy_bytes,retiring:true,..Default::default()};
   payload.close(&target,&stale,&mut parts,&mut row,&mut turn).unwrap();
   assert_eq!(turn.work,1);
  }
  assert!(parts.is_none());
 }
 println!("Verified real original-effect wrapper against shaped issuers, including stale cancellation and refused receipts.");
}
fn main(){
 original_law();
 staged_law();
 for cut in 0..=3{
  let mut owner=AnchorSlotBacking::default();
  let mut boxed=None;
  let mut stable=None;
  for i in 0..cut {
   let d=owner.birth_demand();
   let mut short=effect(d);short.grant.maximum_copy_bytes-=1;
   assert_eq!(owner.birth(&mut boxed,&mut short).work,0);
   let mut full=effect(d);
   let result=owner.birth(&mut boxed,&mut full);
   assert_eq!(result.work,1);
   let p=result.result.unwrap().progress();
   assert_eq!((p.copied_bytes,p.retained_capacity_bytes),(d.copy_bytes,d.capacity_bytes));
   if i==0{assert_eq!(full.actual,Some(d.capacity_bytes));stable=owner.address();}
  }
  if let Some(slot)=boxed.as_mut(){
   assert_eq!(stable,Some(slot.as_ref() as *const _ as usize));
   assert!(slot.is_none());
   let (mut cursor, original)=funded_cursor();
   cursor.finish(slot.as_mut(),&mut effect(FundedArrayAnchor::finish_demand())).unwrap();
   let Some(XmlNode::Element{name,attrs,children})=slot.as_ref().as_ref() else{panic!("missing staged anchor")};
   let [XmlNode::Element{name:formula,attrs:properties,children:text}]=children.as_slice() else{panic!("missing formula element")};
   let [XmlNode::Text{text}]=text.as_slice() else{panic!("missing staged formula")};
   assert_eq!([name.as_str(),formula.as_str(),attrs[0].value.as_str(),properties[0].value.as_str(),properties[1].value.as_str(),text.as_str()],EXPECTED);
   assert_eq!(text.as_ptr() as usize,original);
   let d=AnchorSlotBacking::release_box_demand();
   let mut imitation=Some(Box::new(None));
   let mut wrong=effect(d);
   assert!(owner.release_box(&mut imitation,&mut wrong).result.is_err());
   assert_eq!(wrong.work,0);
   assert!(imitation.is_some());
   let mut attempt=effect(d);
   assert!(owner.release_box(&mut boxed,&mut attempt).result.is_err());
   assert_eq!(attempt.work,0);
   cursor.reclaim(boxed.as_mut().unwrap().as_mut(),&mut effect(FundedArrayAnchor::reclaim_demand())).unwrap();
   cursor.begin_close(&mut effect(FundedArrayAnchor::seal_demand())).unwrap();
   for _ in 0..5{let d=cursor.close_demand().unwrap();cursor.unwind(&mut effect(d)).unwrap();}
   let mut recovered=None;
   cursor.take_parts(&mut recovered,&mut effect(FundedArrayAnchor::return_demand())).unwrap();
   let expression=recovered.unwrap().expression;
   assert_eq!(expression.as_ptr() as usize,original);
   assert_eq!(expression,EXPECTED[5]);
   let mut short=effect(d);short.grant.maximum_release_bytes-=1;
   assert_eq!(owner.release_box(&mut boxed,&mut short).work,0);
   let released=RELEASED.load(Ordering::Relaxed);
   assert_eq!(owner.release_box(&mut boxed,&mut effect(d)).result.unwrap().progress().released_bytes,d.release_bytes);
   assert_eq!(RELEASED.load(Ordering::Relaxed)-released,d.release_bytes);
  }
  while let Some(d)=owner.close_demand(){
   let mut short=effect(d);short.grant.maximum_copy_bytes-=1;
   assert_eq!(owner.close(&mut short).work,0);
   let p=owner.close(&mut effect(d)).result.unwrap().progress();
   assert_eq!((p.copied_bytes,p.released_bytes),(d.copy_bytes,d.release_bytes));
  }
  assert!(boxed.is_none());
 }
 let mut owner=AnchorSlotBacking::default();
 let mut d=effect(owner.birth_demand());
 FAIL_NEXT.store(true,Ordering::Relaxed);
 let failed=owner.birth(&mut None,&mut d);
 assert_eq!((failed.work,d.actual),(1,Some(0)));
 assert!(failed.result.is_err()&&owner.close_demand().is_none());
 println!("Native anchor slot keeps its original address, handles four cancellation cuts, stages the XML fixture and reclaims the original formula before release.");
}
'''
with tempfile.TemporaryDirectory(prefix="anchor-slot-", dir=ticket / "🗑️generated") as work:
    place = Path(work)
    code = place / "law.rs"
    binary = place / ("law.exe" if __import__("sys").platform == "win32" else "law")
    hosted = "pub mod native_decoding{mod seed{pub(super) struct SeedState<T>(std::marker::PhantomData<T>);}\n" + storage + "}\n"
    owned = "mod slot{use crate::XmlNode;\n" + ("\n".join(l for l in owner.read_text().splitlines() if not l.startswith("//!"))+"\n" if owner.exists() else "") + "}\n"
    start = owned.find("use semio_s_artifact_stdio_xlsx_base_model")
    if start >= 0:
        owned = owned[:start] + owned[owned.index(";\n",start)+2:]
    anchor=(vocabulary/"🧮️array-anchor/🦀️.rs").read_text().replace("#[derive(semio_framework_value::RetireOwned)]\n","")
    modules="mod array_anchor{\n"+anchor+"\n}\n"
    modules += f'#[path="{(vocabulary / "array-anchor-funding.rs").resolve()}"] mod funding;\n'
    for module, name in (("array_row_wrap","array-row-wrap.rs"),("anchor_staging","anchor-staging.rs"),("anchor_original","anchor-original.rs"),("anchor_retirement","anchor-retirement.rs"),("effect","effect.rs")):
        owner_file=(owner.parent.parent / "📖️worksheet-read" / name if module == "effect" else owner.with_name(name)).resolve()
        modules += f'#[path="{owner_file}"] mod {module};\n'
    modules += "use slot as anchor_slot;\n"
    live_handback=owner.with_name("insertion-revision.rs").read_text()
    live_handback=live_handback[live_handback.index("/// 📥 Carries the remaining control"):live_handback.index("/// 🧵 Runs only inside caller-funded stable future")]
    handback_header="""mod handback{use super::*;use std::{mem::size_of,sync::{Arc,Mutex}};use super::insertion_revision::InsertionRevisionTarget;
 pub struct RevisionHashStream;
 pub type InsertionRevisionParts=(InsertionRevisionTarget,OriginalWorksheetRead,Box<Option<XmlNode>>,Arc<Mutex<RevisionPollTurn>>,Result<RevisionHashStream,&'static str>);
"""
    modules += handback_header + live_handback + "}\n"
    code.write_text(support + hosted + owned + modules + f"const EXPECTED:[&str;6]=[{literal}];\n" + law)
    subprocess.run([shutil.which("rustc"), "--edition=2021", "-Awarnings", str(code), "-o", str(binary)], check=True, timeout=30)
    subprocess.run([str(binary)], check=True, timeout=10)
