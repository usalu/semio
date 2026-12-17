//! 🧪️ Source-holder control-flow test; framework owners below are explicit stand-ins.
extern crate self as semio_framework_value;
extern crate self as semio_framework_job;
extern crate self as semio_os_kernel;
extern crate self as semio_s_artifact_draw_drawing_model;
extern crate self as semio_framework_value_persistent;
use std::{cell::Cell,rc::Rc};

#[derive(Clone,Debug,Eq,PartialEq)] pub struct LocalInteractionIdentity { pub app_instance_id:u32,pub generation:u64,pub revision:[u8;32],pub document_revision:[u8;32],pub topology_revision:[u8;32] }
pub mod list {
 pub struct PagedList<T,const N:usize>(pub Vec<T>);
 pub struct PagedListError;
 pub struct ReadOutcome<T> {pub result:Result<Option<T>,PagedListError>,pub work:u128}
 impl<T,const N:usize> From<Vec<T>> for PagedList<T,N>{fn from(value:Vec<T>)->Self{Self(value)}}
 impl<T,const N:usize> PagedList<T,N>{pub fn len(&self)->usize{self.0.len()} pub fn get_source_step(&self,index:usize,maximum:u64)->ReadOutcome<&T>{if maximum<2{return ReadOutcome{result:Ok(None),work:0}};ReadOutcome{result:self.0.get(index).map(Some).ok_or(PagedListError),work:2}}}
}
pub struct Group { pub children: list::PagedList<DrawingLayerNode,{usize::MAX}> }
pub enum DrawingLayerNode { Group(Group), Boolean, Shape }
pub mod snapshot { pub struct DrawingSnapshot { pub value: usize, pub layers: crate::list::PagedList<crate::DrawingLayerNode,{usize::MAX}> } }
#[derive(Default,Clone,Copy)] pub struct RetirementDemand { pub copy_bytes:usize,pub capacity_bytes:usize,pub release_bytes:usize,pub depth:usize }
#[derive(Default,Clone,Copy)] pub struct RetainedCloneGrant { pub maximum_items:usize,pub maximum_copy_bytes:usize,pub maximum_depth:usize }
pub mod retained_clone { use super::*; pub fn retained_clone_grant_admits(g:RetainedCloneGrant,d:RetirementDemand)->bool {g.maximum_items>0&&g.maximum_copy_bytes>=d.copy_bytes&&g.maximum_depth>=d.depth} }
#[derive(Debug)] pub struct ValueError; impl From<list::PagedListError> for ValueError {fn from(_:list::PagedListError)->Self{Self}} impl ValueError { pub fn invariant(_: &str)->Self{Self} }
#[derive(Debug)] pub struct OriginalRetirementFailure;
impl OriginalRetirementFailure { pub fn from_primary(_:ValueError)->Self{Self} }
#[derive(Debug)] pub struct OriginalTurnFailure;
impl From<ValueError> for OriginalTurnFailure {fn from(_:ValueError)->Self{Self}}
#[derive(Default)] pub struct Progress;
#[derive(Default)] pub struct RetainedCloneProgress { pub copied_items:usize, pub copied_bytes:usize }
pub enum RetainedCloneStep { Progress(Progress),Complete(Progress) }
pub struct RetainedWorkOutcome<E=ValueError> { pub result:Result<RetainedCloneStep,E>,pub work:u128 }
pub enum RetainedWorkPoll {Complete(RetainedWorkOutcome<OriginalRetirementFailure>)}
pub trait ErasedSnapshotRetirement {}
pub struct RetainedAllocationEffect<'a> { pub grant:RetainedCloneGrant,pub remaining:u64,pub performed:u64,pub marker:std::marker::PhantomData<&'a ()> }
impl RetainedAllocationEffect<'_> {pub fn grant(&self)->RetainedCloneGrant{self.grant} pub fn remaining_work_units(&self)->Result<u64,ValueError>{Ok(self.remaining)} pub fn performed(&mut self,n:u64)->Result<bool,ValueError>{if n>self.remaining{return Ok(false)}self.remaining-=n;self.performed+=n;Ok(true)} }
pub struct StepContext<'a> {pub effect:RetainedAllocationEffect<'a>}
impl StepContext<'_>{pub fn retained_grant(&self)->RetainedCloneGrant{self.effect.grant()}}
pub enum InteractiveJobCloseStep {Blocked,Progress,Complete{progress:Progress}}
pub fn close_original_effect_step(cx:&mut StepContext<'_>,_:RetirementDemand,run:impl FnOnce(&mut RetainedAllocationEffect<'_>)->RetainedWorkPoll)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{let RetainedWorkPoll::Complete(outcome)=run(&mut cx.effect);match outcome.result {Ok(RetainedCloneStep::Progress(_))=>Ok(InteractiveJobCloseStep::Progress),Ok(RetainedCloneStep::Complete(_))=>Ok(InteractiveJobCloseStep::Complete{progress:Progress}),Err(_)=>Err(OriginalTurnFailure)}}
pub mod os_store { pub mod snapshot_read {
 use super::super::*;
 pub struct SnapshotRead<T> {pub value:T,pub generation:u64,pub revision:[u8;32],pub live:Rc<Cell<bool>>,pub drops:Rc<Cell<usize>>}
 impl<T> SnapshotRead<T>{pub fn commit_authority_matches(&self,generation:u64,revision:[u8;32])->bool{self.live.get()&&self.generation==generation&&self.revision==revision}pub fn try_get(&self)->Option<&T>{Some(&self.value)}}
 impl<T> Drop for SnapshotRead<T>{fn drop(&mut self){self.drops.set(self.drops.get()+1)}}
 struct Owned<T>(SnapshotRead<T>);impl<T> ErasedSnapshotRetirement for Owned<T>{}
 pub fn artifact_retirement_owned_birth_demands<T>(pending:&Option<T>)->Result<RetirementDemand,ValueError>{Ok(if pending.is_some(){RetirementDemand{depth:1,..Default::default()}}else{Default::default()})}
 pub fn artifact_retirement_box_demands(_: &Box<dyn ErasedSnapshotRetirement>,_:usize)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{depth:1,..Default::default()})}
 pub fn artifact_retirement_admit_owned<T:'static>(pending:&mut Option<T>,active:&mut Option<Box<dyn ErasedSnapshotRetirement>>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome where Owned<T>:ErasedSnapshotRetirement {
  if effect.grant().maximum_items==0{return RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Progress)),work:0}};
  let _=effect.performed(1); let value=pending.take().expect("pending");*active=Some(Box::new(OwnedValue(value)));RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Progress)),work:1}
 }
 struct OwnedValue<T>(T);impl<T> ErasedSnapshotRetirement for OwnedValue<T>{}
 pub fn artifact_retirement_box_close_step(active:&mut Option<Box<dyn ErasedSnapshotRetirement>>,_:usize,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkPoll{
  if effect.grant().maximum_items==0{return RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Progress)),work:0})};
  let _=effect.performed(1);drop(active.take());RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(Progress)),work:1})
 }
} }
#[path = "../../../../../../../.cache/drawrangesource/tree/✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🌳️visible-range/🔒️source/🦀️.rs"] mod source;
#[path = "../../../../../../../.cache/drawrangesource/tree/✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🌳️visible-range/🧭️ordinal/🦀️.rs"] mod ordinal;
#[cfg(test)] mod tests {
 use super::*;use source::{DrawRangeSource,SourceVisit};
 fn identity()->LocalInteractionIdentity{LocalInteractionIdentity{app_instance_id:7,generation:9,revision:[1;32],document_revision:[2;32],topology_revision:[3;32]}}
 fn effect(items:usize,work:u64)->RetainedAllocationEffect<'static>{RetainedAllocationEffect{grant:RetainedCloneGrant{maximum_items:items,maximum_copy_bytes:1024,maximum_depth:2},remaining:work,performed:0,marker:std::marker::PhantomData}}
 #[test] fn cancel_blocks_visit_and_paid_close_returns_original_once() {
  let current=identity();let live=Rc::new(Cell::new(true));let drops=Rc::new(Cell::new(0));let read=os_store::snapshot_read::SnapshotRead{value:snapshot::DrawingSnapshot{value:42,layers:vec![].into()},generation:5,revision:current.document_revision,live:live.clone(),drops:drops.clone()};
  let mut owner=DrawRangeSource::from_actor_capture(current.clone(),5,read);let mut zero=effect(0,0);let called=Cell::new(0);
  assert!(matches!(owner.with_source(&current,&mut zero,|_,_|{called.set(1);Ok(())}).unwrap(),SourceVisit::Pending));assert_eq!(called.get(),0);
  let mut foreign=current.clone();foreign.topology_revision[31]^=1;let mut paid=effect(1,4);assert!(matches!(owner.with_source(&foreign,&mut paid,|_,_|{called.set(2);Ok(())}).unwrap(),SourceVisit::Stale));assert_eq!(paid.performed,0);
  assert!(matches!(owner.with_source(&current,&mut paid,|value,_|Ok(value.value)).unwrap(),SourceVisit::Ready(42)));assert_eq!(paid.performed,1);
  live.set(false);assert!(matches!(owner.with_source(&current,&mut paid,|_,_|Ok(())).unwrap(),SourceVisit::Stale));owner.begin_close();assert!(matches!(owner.with_source(&current,&mut paid,|_,_|Ok(())).unwrap(),SourceVisit::Closed));assert_eq!(drops.get(),0);
  let mut cx=StepContext{effect:effect(0,0)};assert!(matches!(owner.close_step(&mut cx).unwrap(),InteractiveJobCloseStep::Progress));assert_eq!(drops.get(),0);assert!(!owner.terminal_is_empty());
  cx.effect=effect(1,2);assert!(matches!(owner.close_step(&mut cx).unwrap(),InteractiveJobCloseStep::Progress));assert_eq!(drops.get(),0);assert!(!owner.terminal_is_empty());
  assert!(matches!(owner.close_step(&mut cx).unwrap(),InteractiveJobCloseStep::Complete{..}));assert_eq!(drops.get(),1);assert!(owner.terminal_is_empty());
 }
 #[test] fn paid_owned_cursor_reborrows_and_does_not_skip_blocked_row() {
  use ordinal::{OrdinalCursor,CursorStep,Decision};
  let current=identity();let live=Rc::new(Cell::new(true));let drops=Rc::new(Cell::new(0));
  let snapshot=snapshot::DrawingSnapshot{value:7,layers:vec![DrawingLayerNode::Shape,DrawingLayerNode::Group(Group{children:vec![DrawingLayerNode::Shape].into()}),DrawingLayerNode::Boolean].into()};
  let read=os_store::snapshot_read::SnapshotRead{value:snapshot,generation:5,revision:current.document_revision,live,drops};
  let mut owner=DrawRangeSource::from_actor_capture(current.clone(),5,read);let mut cursor=OrdinalCursor::default();let mut zero=effect(0,0);
  assert!(matches!(owner.with_source(&current,&mut zero,|snapshot,effect|cursor.advance(snapshot,effect,|_,_|panic!("zero work"))).unwrap(),SourceVisit::Pending));
  let mut paid=effect(1,10000);let mut positions=Vec::new();let mut attempts=0;
  loop {let result=owner.with_source(&current,&mut paid,|snapshot,effect|cursor.advance(snapshot,effect,|row,_|{attempts+=1;if attempts==1{return Ok(Decision::Pending)} positions.push((row.ancestors.to_vec(),row.ordinal));Ok(Decision::Accepted{open:true})})).unwrap();
   let SourceVisit::Ready(turn)=result else {panic!("source refused")};
   if turn.step==CursorStep::Complete {break} assert!(matches!(turn.step,CursorStep::Pending|CursorStep::Progress));
  }
  assert_eq!(positions,vec![(vec![],0),(vec![],1),(vec![1],0),(vec![],2)]);assert_eq!(attempts,5);
 }

 #[test] fn insufficient_reborrow_grant_does_no_work_then_admitted_turn_progresses() {
  use ordinal::{OrdinalCursor,CursorStep,Decision};
  let snapshot=snapshot::DrawingSnapshot{value:0,layers:vec![DrawingLayerNode::Shape].into()}; let mut cursor=OrdinalCursor::default(); let minimum=cursor.minimum_reborrow_work(); let mut short=effect(1,minimum-1);
  assert_eq!(cursor.advance(&snapshot,&mut short,|_,_|panic!("underfunded")).unwrap().step,CursorStep::Pending);assert_eq!(short.performed,0);
  let mut enough=effect(1,minimum);assert_eq!(cursor.advance(&snapshot,&mut enough,|row,_|{assert_eq!(row.ordinal,0);Ok(Decision::Accepted{open:false})}).unwrap().step,CursorStep::Progress);assert!(enough.performed>0);
 }

}
