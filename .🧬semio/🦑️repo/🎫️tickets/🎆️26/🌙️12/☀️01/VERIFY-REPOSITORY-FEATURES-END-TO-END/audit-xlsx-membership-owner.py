"""🧪 Exercise actual membership owner with shaped original issuer and growth."""
from pathlib import Path
import shutil,subprocess,tempfile
ticket=Path(__file__).parent
repo=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx")
source=next(repo.rglob("🧵️retained-source/reference-membership.rs")).read_text()
source="\n".join(line for line in source.splitlines() if not line.startswith("//!") and not line.startswith("use super::") and not line.startswith("use semio_") and not line.startswith("use std::"))
shape=r"""
use std::{mem::size_of,sync::Arc,marker::PhantomData};
#[derive(Clone,Copy,Debug,Default)]struct RetainedCloneProgress{copied_items:usize,copied_bytes:usize,retained_capacity_bytes:usize,released_bytes:usize}
enum RetainedCloneStep{Progress(RetainedCloneProgress),Complete(RetainedCloneProgress)}
struct RetainedWorkOutcome<T=RetainedCloneStep,E=ValueError>{result:Result<T,E>,work:u128}
#[derive(Clone,Copy,Default)]struct RetirementDemand{copy_bytes:usize,capacity_bytes:usize,release_bytes:usize,depth:usize}
#[derive(Debug)]struct ValueError(RetainedCloneProgress);
impl ValueError{fn invariant(_:&'static str)->Self{Self(Default::default())}fn retained_progress(&self)->RetainedCloneProgress{self.0}fn with_retained_progress(mut self,p:RetainedCloneProgress)->Self{self.0=p;self}}
type OriginalTurnFailure=ValueError;
#[derive(Clone,Copy)]struct OriginalSourceBinding(u8);
impl OriginalSourceBinding{fn borrow(c:&StepContext)->Self{Self(c.source)}fn matches(&self,c:&StepContext)->bool{self.0==c.source}}
struct Parent;impl Parent{fn validate_borrowed_context(&self,_:&StepContext)->Result<(),ValueError>{Ok(())}}
struct Effect{work:u128}
impl Effect{fn performed(&mut self,n:u64)->Result<bool,ValueError>{self.work+=n as u128;Ok(true)}}
struct StepContext<'a>{source:u8,copy:usize,capacity:usize,release:usize,work:u128,cancel:bool,retire:bool,phantom:PhantomData<&'a()>}
impl StepContext<'_>{fn original_source_parent(&self)->Result<Parent,ValueError>{Ok(Parent)}fn original_retirement_active(&self)->bool{self.retire}fn is_cancelled(&self)->bool{self.cancel}fn should_yield(&self)->bool{false}fn retirement_should_yield(&self)->bool{false}fn fuel_remaining(&self)->u64{1}fn retained_work_can_enter(&self,d:RetirementDemand)->bool{self.copy>=d.copy_bytes&&self.capacity>=d.capacity_bytes&&self.release>=d.release_bytes}fn admit_work_step(&self,d:RetirementDemand)->Result<bool,ValueError>{Ok(self.retained_work_can_enter(d))}fn retained_grant(&self)->(){()}fn with_original_source_effect<R>(&self,_:(),f:impl FnOnce((),&mut Effect)->R)->Result<Option<(R,u128)>,ValueError>{let mut e=Effect{work:0};let r=f((),&mut e);Ok(Some((r,e.work)))}}
fn receive_original_retained_work(c:&mut StepContext,t:RetainedWorkOutcome)->Result<RetainedCloneStep,ValueError>{c.work+=t.work;t.result}
struct XmlNode(u8);struct Document{root:Option<XmlNode>}struct Part{document:Document}struct XlsxSnapshot{xml_parts:Vec<Part>}
struct OriginalWorksheetRead{owner:Arc<XlsxSnapshot>,live:bool}
impl OriginalWorksheetRead{fn matches_turn(&self,c:&StepContext)->bool{c.source==1}fn matches(&self,g:u64,r:[u8;32],o:&Arc<XlsxSnapshot>)->bool{self.live&&g==7&&r==[8;32]&&Arc::ptr_eq(&self.owner,o)}fn lease(&self)->Option<(usize,u16,u64)>{Some((1,2,3))}fn snapshot(&self)->&XlsxSnapshot{&self.owner}fn has_read(&self)->bool{true}}
#[derive(Clone,Copy,PartialEq,Eq)]enum WorksheetChildInsertion{Cell}
trait XmlRevisionView{}
struct MaterializedRevisionView<'a>(&'a XmlNode);impl XmlRevisionView for MaterializedRevisionView<'_>{}impl<'a> MaterializedRevisionView<'a>{fn new(root:&'a XmlNode)->Self{Self(root)}}
struct WorksheetInsertionView<'a>(&'a XmlNode);impl XmlRevisionView for WorksheetInsertionView<'_>{}impl<'a> WorksheetInsertionView<'a>{fn new(root:&'a XmlNode,_:&'a XmlNode,_:WorksheetChildInsertion)->Result<Self,&'static str>{Ok(Self(root))}}
struct InsertionRevisionOutput{read:OriginalWorksheetRead,node:XmlNode}
impl InsertionRevisionOutput{fn authenticated_read(&self,g:u64,r:[u8;32],o:&Arc<XlsxSnapshot>,cx:&StepContext)->Result<&OriginalWorksheetRead,ValueError>{if !self.read.matches(g,r,o)||!self.read.matches_turn(cx){return Err(ValueError::invariant("source"))}Ok(&self.read)}fn cell_revision_tree(&self)->Option<(&XmlNode,&XmlNode)>{Some((self.read.snapshot().xml_parts[0].document.root.as_ref()?,&self.node))}fn authenticate(&self,g:u64,r:[u8;32],o:&Arc<XlsxSnapshot>,cx:&StepContext)->Result<(&(),&XmlNode,WorksheetChildInsertion),ValueError>{self.authenticated_read(g,r,o,cx)?;Ok((&(),&self.node,WorksheetChildInsertion::Cell))}}
struct ArrayCreationPreview{owner:Arc<XlsxSnapshot>,formula:String}
impl ArrayCreationPreview{fn matches_snapshot(&self,o:&Arc<XlsxSnapshot>)->bool{Arc::ptr_eq(&self.owner,o)}fn worksheet_part(&self,s:&XlsxSnapshot)->Option<usize>{std::ptr::eq(self.owner.as_ref(),s).then_some(0)}fn formula(&self)->Option<&str>{Some(&self.formula)}}
fn validate_array_creation_bounds((r,c,_,_):(u32,u32,u32,u32))->Result<(),&'static str>{if r>0&&c<16384{Ok(())}else{Err("invalid")}}
#[derive(Clone,Copy,PartialEq,Eq)]struct OverlapStorage;
#[derive(Clone,Copy,PartialEq,Eq)]enum ArrayGroupStatus{Progress,NeedStorage(OverlapStorage),NeedBudget(usize),Complete}
struct OverlapGrowth{steps:u8}
impl OverlapGrowth{fn is_complete(&self)->bool{self.steps==2}fn terminal_is_empty(&self)->bool{self.steps==0||self.steps==2}fn close_demand(&self)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{release_bytes:8,..Default::default()})}fn close_step(&mut self,e:&mut Effect)->RetainedWorkOutcome{e.performed(1).unwrap();self.steps=0;RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(RetainedCloneProgress{released_bytes:8,..Default::default()})),work:1}}}
struct ArrayCreationVacancyCursor{phase:u8,member:bool,allocated:bool,closing:bool}
impl ArrayCreationVacancyCursor{
 fn new((row,_,_,_):(u32,u32,u32,u32))->Self{Self{phase:0,member:row==2,allocated:false,closing:false}}
 fn next_release_bytes(&self)->usize{if self.allocated{8}else{0}}fn next_release_copy_bytes(&self)->usize{if self.allocated{8}else{0}}
 fn select_growth(&self,_:OverlapStorage)->Result<OverlapGrowth,ValueError>{Ok(OverlapGrowth{steps:0})}
 fn growth_demand(&self,_:&OverlapGrowth)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{capacity_bytes:8,..Default::default()})}
 fn advance_growth(&mut self,g:&mut OverlapGrowth,e:&mut Effect)->RetainedWorkOutcome{e.performed(1).unwrap();g.steps+=1;if g.steps==2{self.allocated=true}RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(RetainedCloneProgress{retained_capacity_bytes:if g.steps==1{8}else{0},..Default::default()})),work:1}}
 fn advance_membership_in<V:XmlRevisionView>(&mut self,_:&V,_:usize)->Result<(usize,ArrayGroupStatus),&'static str>{self.phase+=1;Ok((1,match self.phase{1=>ArrayGroupStatus::NeedStorage(OverlapStorage),2=>ArrayGroupStatus::Progress,_=>ArrayGroupStatus::Complete}))}
 fn membership(&self)->Option<bool>{(self.phase>=3).then_some(self.member)}
 fn begin_retirement(&mut self){self.closing=true}fn retirement_ready(&self)->bool{self.closing&&!self.allocated}fn take_retirement_diagnostic(&mut self)->Option<&'static str>{None}
 fn release_storage(&mut self,n:usize)->usize{if n>=self.next_release_bytes(){self.allocated=false;8}else{0}}
}
fn cx(retire:bool)->StepContext<'static>{StepContext{source:1,copy:usize::MAX,capacity:usize::MAX,release:usize::MAX,work:0,cancel:false,retire,phantom:PhantomData}}
"""
law=r"""
fn main(){
 {
 let owner=Arc::new(XlsxSnapshot{xml_parts:vec![Part{document:Document{root:Some(XmlNode(0))}}]});let proof=InsertionRevisionOutput{read:OriginalWorksheetRead{owner:owner.clone(),live:true},node:XmlNode(1)};let preview=ArrayCreationPreview{owner:owner.clone(),formula:"A1".into()};let mut slot=None;
 assert!(ReferenceMembership::receive(&proof.read,7,[8;32],&owner,&preview,2,1,&mut slot,&mut cx(false)).unwrap());
 let m=slot.as_mut().unwrap();let mut denied=cx(false);denied.copy=0;assert!(!m.advance_insertion(&proof,&proof.read,7,[8;32],&owner,&preview,&mut denied).unwrap());assert_eq!(m.result_insertion(&proof,&proof.read,7,[8;32],&owner,&preview,&cx(false)).unwrap(),None);
 assert!(m.advance_insertion(&proof,&proof.read,7,[8;32],&owner,&preview,&mut cx(false)).unwrap());assert!(m.advance(&proof.read,7,[8;32],&owner,&preview,&mut cx(false)).is_err());assert!(m.result(&proof.read,7,[8;32],&owner,&preview,&cx(false)).is_err());
 for _ in 0..20{if m.is_complete(){break}m.advance_insertion(&proof,&proof.read,7,[8;32],&owner,&preview,&mut cx(false)).unwrap();}assert_eq!(m.result_insertion(&proof,&proof.read,7,[8;32],&owner,&preview,&cx(false)).unwrap(),Some((2,1,true)));
 for _ in 0..20{if slot.is_none(){break}ReferenceMembership::close(&mut slot,&proof.read,&mut cx(true)).unwrap();}assert!(slot.is_none());
 }
 for row in [1,2] {for cut in 0..10 {
  let owner=Arc::new(XlsxSnapshot{xml_parts:vec![Part{document:Document{root:Some(XmlNode(0))}}]});let read=OriginalWorksheetRead{owner:owner.clone(),live:true};let preview=ArrayCreationPreview{owner:owner.clone(),formula:"A1".into()};let mut slot=None;
  let mut no=cx(false);no.copy=0;assert!(!ReferenceMembership::receive(&read,7,[8;32],&owner,&preview,row,1,&mut slot,&mut no).unwrap());
  assert!(ReferenceMembership::receive(&read,7,[8;32],&owner,&preview,row,1,&mut slot,&mut cx(false)).unwrap());
  let foreign=Arc::new(XlsxSnapshot{xml_parts:vec![Part{document:Document{root:Some(XmlNode(0))}}]});
  assert!(slot.as_ref().unwrap().result(&read,7,[8;32],&foreign,&preview,&cx(false)).is_err());
  assert!(slot.as_ref().unwrap().result(&read,8,[8;32],&owner,&preview,&cx(false)).is_err());
  let mut wrong=cx(true);wrong.source=2;assert!(ReferenceMembership::close(&mut slot,&read,&mut wrong).is_err());assert!(slot.is_some());
  for _ in 0..cut {
   let v=slot.as_mut().unwrap();if v.result.is_some(){break}
   let mut no=cx(false);no.cancel=true;assert!(!v.advance(&read,7,[8;32],&owner,&preview,&mut no).unwrap());assert_eq!(no.work,0);
   let mut one=cx(false);v.advance(&read,7,[8;32],&owner,&preview,&mut one).unwrap();assert_eq!(one.work,1);
  }
  if let Some(value)=slot.as_ref().unwrap().result{assert_eq!(value,row==2);assert_eq!(slot.as_ref().unwrap().result(&read,7,[8;32],&owner,&preview,&cx(false)).unwrap(),Some((row,1,row==2)));}
  let stale=OriginalWorksheetRead{owner:owner.clone(),live:false};
  for _ in 0..20 {if slot.is_none(){break}let mut one=cx(true);ReferenceMembership::close(&mut slot,&stale,&mut one).unwrap();assert_eq!(one.work,1)}
  assert!(slot.is_none());
 }}
 println!("membership owner: source binding, denied turns, paid growth and ten cancellation cuts passed");
}
"""
with tempfile.TemporaryDirectory(prefix="membership-owner-",dir=ticket/"🗑️generated") as d:
 d=Path(d);src=d/"law.rs";exe=d/"law";src.write_text(shape+source+law);subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(src),"-o",str(exe)],check=True,timeout=30);subprocess.run([str(exe)],check=True,timeout=10)
