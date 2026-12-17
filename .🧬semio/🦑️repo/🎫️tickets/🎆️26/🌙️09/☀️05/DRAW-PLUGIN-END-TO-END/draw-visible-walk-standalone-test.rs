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
#[derive(Debug)] pub struct ValueError; impl From<list::PagedListError> for ValueError {fn from(_:list::PagedListError)->Self{Self}} impl ValueError { pub fn invariant(_: &str)->Self{Self} pub fn with_retained_progress(self,_:RetainedCloneProgress)->Self{self} }
#[derive(Debug)] pub struct OriginalRetirementFailure;
impl OriginalRetirementFailure { pub fn from_primary(_:ValueError)->Self{Self} }
#[derive(Debug)] pub struct OriginalTurnFailure;
impl From<ValueError> for OriginalTurnFailure {fn from(_:ValueError)->Self{Self}}
#[derive(Default)] pub struct Progress;
#[derive(Default,Clone,Copy)] pub struct RetainedCloneProgress { pub copied_items:usize, pub copied_bytes:usize, pub retained_capacity_bytes:usize, pub released_bytes:usize }
impl RetainedCloneProgress {pub fn fits(self,g:RetainedCloneGrant)->bool{self.copied_items<=g.maximum_items&&self.copied_bytes<=g.maximum_copy_bytes}}
pub enum RetainedCloneStep { Progress(Progress),Complete(Progress) }
pub struct RetainedWorkOutcome<E=ValueError> { pub result:Result<RetainedCloneStep,E>,pub work:u128 }
pub enum RetainedWorkPoll {Complete(RetainedWorkOutcome<OriginalRetirementFailure>)}
pub trait ErasedSnapshotRetirement {}
pub struct RetainedAllocationEffect<'a> { pub grant:RetainedCloneGrant,pub remaining:u64,pub performed:u64,pub marker:std::marker::PhantomData<&'a ()> }
impl RetainedAllocationEffect<'_> {pub fn reborrow(&mut self,grant:RetainedCloneGrant,maximum:u64)->Result<RetainedAllocationEffect<'_>,ValueError>{Ok(RetainedAllocationEffect{grant,remaining:maximum,performed:0,marker:std::marker::PhantomData})}pub fn grant(&self)->RetainedCloneGrant{self.grant} pub fn remaining_work_units(&self)->Result<u64,ValueError>{Ok(self.remaining)} pub fn performed(&mut self,n:u64)->Result<bool,ValueError>{if n>self.remaining{return Ok(false)}self.remaining-=n;self.performed+=n;Ok(true)} }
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
#[path = "../../../../../../../.cache/drawrangesource/tree/✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🌳️visible-range/🚶️walk/🦀️.rs"] mod walk;
#[cfg(test)]mod tests{
 use super::*;use walk::{VisibleRangeWalk,Classified,Child,Step};
 fn effect()->RetainedAllocationEffect<'static>{RetainedAllocationEffect{grant:RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1024,maximum_depth:2},remaining:10000,performed:0,marker:std::marker::PhantomData}}
 #[test]fn reverse_anchor_and_closed_group_visible_preorder(){let snapshot=snapshot::DrawingSnapshot{value:0,layers:vec![DrawingLayerNode::Group(Group{children:vec![DrawingLayerNode::Shape].into()}),DrawingLayerNode::Shape,DrawingLayerNode::Group(Group{children:vec![DrawingLayerNode::Shape].into()}),DrawingLayerNode::Shape].into()};let mut walk=VisibleRangeWalk::default();let mut out=Vec::new();let mut waits=0;for _ in 0..100{let mut e=effect();let r=walk.advance(&snapshot,&mut e,|row,_|{let root=row.ancestors.is_empty();Ok(Child::Ready(Classified{focus:root&&row.ordinal==0,anchor:root&&row.ordinal==3,open:root&&row.ordinal==2},Default::default()))},|row,_,_|{if waits==0{waits+=1;return Ok(Child::Pending(RetainedCloneProgress{copied_items:1,copied_bytes:1,..Default::default()}))}out.push((row.ancestors.to_vec(),row.ordinal));Ok(Child::Ready((),Default::default()))}).unwrap();assert!(r.progress.fits(e.grant));if r.step==Step::Ready{assert_eq!(walk.visited(),5);assert_eq!(out,vec![(vec![],0),(vec![],1),(vec![],2),(vec![2],0),(vec![],3)]);return}}panic!("range never completed")}
 #[test]fn missing_endpoint_never_ready(){let snapshot=snapshot::DrawingSnapshot{value:0,layers:vec![DrawingLayerNode::Shape].into()};let mut walk=VisibleRangeWalk::default();for _ in 0..20{let mut e=effect();let r=walk.advance(&snapshot,&mut e,|_,_|Ok(Child::Ready(Classified{focus:true,anchor:false,open:false},Default::default())),|_,_,_|Ok(Child::Ready((),Default::default()))).unwrap();assert_ne!(r.step,Step::Ready);if r.step==Step::MissingEndpoint{return}}panic!("missing endpoint was not reported")}
 #[test]fn nested_progress_and_row_accept_are_debited_once(){let snapshot=snapshot::DrawingSnapshot{value:0,layers:vec![DrawingLayerNode::Shape].into()};let mut walk=VisibleRangeWalk::default();let mut classify_calls=0;let mut append_calls=0;let mut receipts=Vec::new();for _ in 0..10{let mut e=effect();let r=walk.advance(&snapshot,&mut e,|_,_|{classify_calls+=1;let p=RetainedCloneProgress{copied_items:1,copied_bytes:if classify_calls==1{7}else{5},..Default::default()};Ok(if classify_calls==1{Child::Pending(p)}else{Child::Ready(Classified{focus:true,anchor:true,open:false},p)})},|_,_,_|{append_calls+=1;let p=RetainedCloneProgress{copied_items:1,copied_bytes:if append_calls==1{9}else{8},..Default::default()};Ok(if append_calls==1{Child::Pending(p)}else{Child::Ready((),p)})}).unwrap();receipts.push(r.progress.copied_bytes);if r.step==Step::Ready{let w=std::mem::size_of::<usize>();assert_eq!(receipts,vec![7,8*w+5,9,8*w+8,11*w]);assert_eq!(walk.visited(),1);assert_eq!((classify_calls,append_calls),(2,2));return}}panic!("range never completed")}

}
