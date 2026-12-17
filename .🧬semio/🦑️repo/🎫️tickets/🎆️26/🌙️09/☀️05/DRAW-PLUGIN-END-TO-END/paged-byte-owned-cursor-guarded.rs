//! 📖️ Exclusive, resumable original byte-page traversal with funded restoration.
use super::{Page,PagedList,FANOUT};
use std::mem::{ManuallyDrop,size_of};
use semio_framework_value_control_contract::{RetainedAllocationEffect,RetainedCloneProgress,RetirementDemand,ValueError,ValueRefusalKind};
const STACK:usize=usize::BITS as usize/4+2;
struct Frame {parent:Vec<Page<u8>>,slot:usize}
#[derive(Clone,Copy,PartialEq,Eq)]
enum Action {Start,Descend,Skip,Read,Rejoin,Restore,Complete}
/// 🪢️ Holds the exact source exclusively while its radix path is detached.
pub struct PagedByteOwnedCursor<const N:usize>{
 owner:ManuallyDrop<Option<PagedList<u8,N>>>,current:ManuallyDrop<Vec<Page<u8>>>,frames:ManuallyDrop<[Option<Frame>;STACK]>,depth:usize,index:usize,read:usize,closing:bool,ready:bool,
}
impl<const N:usize> PagedByteOwnedCursor<N>{
 /// 📏️ Quotes the original owner transfer and fixed inline cursor state.
 pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Self>()+2*size_of::<Option<PagedList<u8,N>>>(),depth:1,..Default::default()}}
 /// 🌱️ Admits an exact original list only under the quoted effect.
 pub fn begin(source:&mut Option<PagedList<u8,N>>,effect:&mut RetainedAllocationEffect<'_>)->Result<(Option<Self>,RetainedCloneProgress),ValueError>{
  if source.is_none(){return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"paged byte cursor source absent"))}
  let demand=Self::birth_demand();if !admit(effect,demand)?{return Ok((None,Default::default()))}
  let owner=source.take().expect("validated owner");let ready=owner.is_empty();
  Ok((Some(Self{owner:ManuallyDrop::new(Some(owner)),current:ManuallyDrop::new(Vec::new()),frames:ManuallyDrop::new(std::array::from_fn(|_|None)),depth:0,index:0,read:0,closing:false,ready}),progress(demand)))
 }
 fn action(&self)->Result<Action,ValueError>{
  if self.ready{return Ok(Action::Complete)}
  let owner=self.owner.as_ref().ok_or_else(invariant)?;
  if self.closing||self.read==owner.len(){return if self.depth>0{Ok(Action::Rejoin)}else if !self.current.is_empty(){Ok(Action::Restore)}else{Ok(Action::Complete)}}
  if self.current.is_empty(){return if owner.root.is_empty(){Err(invariant())}else{Ok(Action::Start)}}
  if self.current.len()!=1{return Err(invariant())}
  match &self.current[0]{
   Page::Branch{children,..}=>if self.index>=FANOUT{if self.depth>0{Ok(Action::Rejoin)}else{Err(invariant())}}else if children[self.index].is_empty(){Ok(Action::Skip)}else if self.depth<STACK{Ok(Action::Descend)}else{Err(invariant())},
   Page::Leaf{items,..}=>if self.index<items.len(){Ok(Action::Read)}else if self.depth>0{Ok(Action::Rejoin)}else{Err(invariant())},
  }
 }
 /// 📏️ Quotes one next pointer-header transfer, scalar traversal, or original byte read.
 pub fn demand(&self)->Result<RetirementDemand,ValueError>{
  let copy_bytes=match self.action()?{Action::Start|Action::Restore=>2*size_of::<Vec<Page<u8>>>(),Action::Descend|Action::Rejoin=>2*size_of::<Vec<Page<u8>>>()+2*size_of::<Option<Frame>>(),Action::Skip=>size_of::<usize>(),Action::Read=>1,Action::Complete=>0};
  Ok(RetirementDemand{copy_bytes,depth:usize::from(!self.ready),..Default::default()})
 }
 /// ▶️ Pays and performs at most one bounded transition; the byte is copied only on a read transition.
 pub fn step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<(RetainedCloneProgress,Option<u8>),ValueError>{
  let action=self.action()?;if action==Action::Complete{self.ready=true;return Ok((Default::default(),None))}
  let demand=self.demand()?;if !admit(effect,demand)?{return Ok((Default::default(),None))}
  let mut byte=None;
  match action{
   Action::Start=>{self.current=ManuallyDrop::new(std::mem::take(&mut self.owner.as_mut().expect("held owner").root));self.index=0},
   Action::Descend=>{let Page::Branch{children,..}=&mut self.current[0]else{unreachable!()};let child=std::mem::take(&mut children[self.index]);let parent=std::mem::replace(&mut *self.current,child);self.frames[self.depth]=Some(Frame{parent,slot:self.index});self.depth+=1;self.index=0},
   Action::Skip=>self.index+=1,
   Action::Read=>{let Page::Leaf{items,..}=&self.current[0]else{unreachable!()};byte=Some(items[self.index]);self.index+=1;self.read+=1},
   Action::Rejoin=>{self.depth-=1;let Frame{mut parent,slot}=self.frames[self.depth].take().expect("active frame");let Page::Branch{children,..}=&mut parent[0]else{unreachable!()};assert!(children[slot].is_empty());children[slot]=std::mem::take(&mut *self.current);*self.current=parent;self.index=slot+1},
   Action::Restore=>{let owner=self.owner.as_mut().expect("held owner");assert!(owner.root.is_empty());owner.root=std::mem::take(&mut *self.current);self.ready=true},Action::Complete=>unreachable!(),
  }
  Ok((progress(demand),byte))
 }
 /// 🛑️ Stops further reads and begins paid restoration of the original path.
 pub fn cancel(&mut self){self.closing=true}
 /// ✅️ The exact original source is fully reassembled and available for funded transfer.
 pub fn ready(&self)->bool{self.ready}
 /// 📏️ Quotes the reassembled owner's return to its caller.
 pub fn take_demand()->RetirementDemand{RetirementDemand{copy_bytes:2*size_of::<Option<PagedList<u8,N>>>(),depth:1,..Default::default()}}
 /// 📤️ Returns the original owner only after its full radix path has been restored.
 pub fn take(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<(Option<PagedList<u8,N>>,RetainedCloneProgress),ValueError>{
  if !self.ready{return Ok((None,Default::default()))}let demand=Self::take_demand();if !admit(effect,demand)?{return Ok((None,Default::default()))}let source=self.owner.take().ok_or_else(invariant)?;Ok((Some(source),progress(demand)))
 }
}
fn invariant()->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,"paged byte cursor invalid custody")}
fn progress(d:RetirementDemand)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}}
fn admit(effect:&mut RetainedAllocationEffect<'_>,d:RetirementDemand)->Result<bool,ValueError>{let g=effect.grant();if g.maximum_items==0||g.maximum_copy_bytes<d.copy_bytes||g.maximum_depth<d.depth||effect.remaining_work_units()?<1{return Ok(false)}if !effect.performed(1)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"paged byte cursor exceeded Work"))}Ok(true)}
impl<const N:usize> Drop for PagedByteOwnedCursor<N>{fn drop(&mut self){let empty=self.owner.is_none()&&self.current.is_empty()&&self.current.capacity()==0&&self.frames.iter().all(Option::is_none);assert!(std::thread::panicking()||empty,"paged byte cursor requires funded source restoration and return");if empty{unsafe{ManuallyDrop::drop(&mut self.owner);ManuallyDrop::drop(&mut self.current);ManuallyDrop::drop(&mut self.frames)}}}}
