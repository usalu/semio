//! 🖊️ Appends to one reserved byte leaf under exclusive funded custody.
use super::{FANOUT,Page,PagedList};
use semio_framework_value_control_contract::{RetainedAllocationEffect,RetainedCloneProgress,RetirementDemand,ValueError,ValueRefusalKind};
use std::mem::{ManuallyDrop,size_of,take};
const STACK:usize=usize::BITS as usize/4+2;
const INDEX:usize=size_of::<usize>();
const LINK:usize=size_of::<Vec<Page<u8>>>();
struct Frame{parent:Vec<Page<u8>>,slot:usize}
#[derive(Clone,Copy)]
enum Action{Open,Descend(usize),Append(usize),Rejoin,Restore,Seal,Complete}
impl Action{fn demand(self,count:usize)->RetirementDemand{let copy_bytes=match self{Self::Open=>2*LINK,Self::Descend(_)|Self::Rejoin=>2*LINK+2*size_of::<Option<Frame>>()+INDEX+size_of::<bool>(),Self::Append(_)=>2*INDEX+count,Self::Restore=>2*LINK+size_of::<bool>(),Self::Seal=>size_of::<bool>(),Self::Complete=>return Default::default()};RetirementDemand{copy_bytes,depth:1,..Default::default()}}}
/// 🪢️ Holds one exact list while its reserved append leaf is detached.
pub struct PagedByteOwnedAppend<const N:usize>{owner:ManuallyDrop<Option<PagedList<u8,N>>>,current:ManuallyDrop<Vec<Page<u8>>>,frames:ManuallyDrop<[Option<Frame>;STACK]>,depth:usize,page:usize,closing:bool,ready:bool}
impl<const N:usize> PagedByteOwnedAppend<N>{
 /// 📏️ Quotes the original list transfer and inline cursor state.
 pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Self>()+2*size_of::<PagedList<u8,N>>(),depth:1,..Default::default()}}
 /// 🌱️ Transfers an original list with at least one reserved slot into exclusive custody.
 pub fn begin(source:&mut PagedList<u8,N>,effect:&mut RetainedAllocationEffect<'_>)->Result<(Option<Self>,RetainedCloneProgress),ValueError>{
  if !source.has_reserved_slot(){return Err(invariant())}let demand=Self::birth_demand();if !admit(effect,demand,1)?{return Ok((None,Default::default()))}let page=source.len()/source.page_items();let owner=take(source);
  Ok((Some(Self{owner:ManuallyDrop::new(Some(owner)),current:ManuallyDrop::new(Vec::new()),frames:ManuallyDrop::new(std::array::from_fn(|_|None)),depth:0,page,closing:false,ready:false}),progress(demand)))
 }
 fn action(&self)->Result<Action,ValueError>{
  if self.ready{return Ok(Action::Complete)}let owner=self.owner.as_ref().ok_or_else(invariant)?;
  if self.closing{return Ok(if self.depth>0{Action::Rejoin}else if !self.current.is_empty(){Action::Restore}else{Action::Seal})}
  if self.current.is_empty(){return if owner.root.is_empty(){Err(invariant())}else{Ok(Action::Open)}}
  if self.current.len()!=1{return Err(invariant())}
  match &self.current[0]{Page::Branch{height,children}=>{if *height==0||self.depth>=STACK{return Err(invariant())}let slot=PagedList::<u8,N>::slot(self.page,*height);if slot>=FANOUT||children[slot].is_empty(){return Err(invariant())}Ok(Action::Descend(slot))},Page::Leaf{items,slots}=>{if items.len()>*slots||items.capacity()<*slots||items.len()!=owner.len().saturating_sub(self.page*owner.page_items()){return Err(invariant())}let available=(slots-items.len()).min(owner.capacity()-owner.len());if available==0{return Ok(if self.depth>0{Action::Rejoin}else{Action::Restore})}Ok(Action::Append(available))}}
 }
 /// 🖊️ Reports the immediately writable extent of the detached leaf.
 pub fn writable(&self)->Result<usize,ValueError>{Ok(match self.action()?{Action::Append(available)=>available,_=>0})}
 /// 📐️ Quotes one structural transition or one appended byte.
 pub fn demand(&self)->Result<RetirementDemand,ValueError>{let action=self.action()?;Ok(action.demand(usize::from(matches!(action,Action::Append(_)))))}
 /// ▶️ Pays one structural transition or a contiguous run in the selected reserved leaf.
 pub fn step(&mut self,source:&[u8],effect:&mut RetainedAllocationEffect<'_>)->Result<(RetainedCloneProgress,usize),ValueError>{
  let action=self.action()?;let(count,work)=match action{Action::Complete=>return Ok((Default::default(),0)),Action::Append(available)=>{let copy=effect.grant().maximum_copy_bytes.saturating_sub(2*INDEX);let work=usize::try_from(effect.remaining_work_units()?).unwrap_or(usize::MAX);let count=available.min(copy).min(work).min(source.len());if count==0{return Ok((Default::default(),0))}(count,u64::try_from(count).map_err(|_|invariant())?)},_=>(0,1)};
  let demand=action.demand(count);if !admit(effect,demand,work)?{return Ok((Default::default(),0))}
  match action{
   Action::Open=>*self.current=take(&mut self.owner.as_mut().expect("held list").root),
   Action::Descend(slot)=>{let Page::Branch{children,..}=&mut self.current[0]else{unreachable!()};let child=take(&mut children[slot]);let parent=std::mem::replace(&mut *self.current,child);self.frames[self.depth]=Some(Frame{parent,slot});self.depth+=1},
   Action::Append(_)=>{let Page::Leaf{items,..}=&mut self.current[0]else{unreachable!()};items.extend_from_slice(&source[..count]);self.owner.as_mut().expect("held list").length+=count},
   Action::Rejoin=>{self.closing=true;self.depth-=1;let Frame{mut parent,slot}=self.frames[self.depth].take().expect("held frame");let Page::Branch{children,..}=&mut parent[0]else{unreachable!()};assert!(children[slot].is_empty());children[slot]=take(&mut *self.current);*self.current=parent},
   Action::Restore=>{let owner=self.owner.as_mut().expect("held list");assert!(owner.root.is_empty());owner.root=take(&mut *self.current);self.ready=true},Action::Seal=>self.ready=true,Action::Complete=>unreachable!(),
  }Ok((progress(demand),count))
 }
 /// 🏁️ Finishes a partially filled leaf and restores its original path.
 pub fn finish(&mut self){self.closing=true}
 /// 🛑️ Stops publication and restores the path containing all previously appended bytes.
 pub fn cancel(&mut self){self.finish()}
 /// ✅️ The exact original list is ready for funded return.
 pub fn ready(&self)->bool{self.ready}
 /// 📏️ Quotes returning the reassembled list.
 pub fn take_demand()->RetirementDemand{RetirementDemand{copy_bytes:2*size_of::<Option<PagedList<u8,N>>>(),depth:1,..Default::default()}}
 /// 📤️ Restores the exact original list into empty storage.
 pub fn return_into(&mut self,destination:&mut PagedList<u8,N>,effect:&mut RetainedAllocationEffect<'_>)->Result<(bool,RetainedCloneProgress),ValueError>{if !self.ready{return Ok((false,Default::default()))}if self.owner.is_none()||!destination.terminal_is_empty(){return Err(invariant())}let demand=Self::take_demand();if !admit(effect,demand,1)?{return Ok((false,Default::default()))}*destination=self.owner.take().expect("held list");Ok((true,progress(demand)))}
}
fn invariant()->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,"paged byte append invalid custody")}
fn progress(d:RetirementDemand)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}}
fn admit(effect:&mut RetainedAllocationEffect<'_>,d:RetirementDemand,work:u64)->Result<bool,ValueError>{let g=effect.grant();if g.maximum_items==0||g.maximum_copy_bytes<d.copy_bytes||g.maximum_depth<d.depth||effect.remaining_work_units()?<work{return Ok(false)}if !effect.performed(work)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"paged byte append exceeded Work"))}Ok(true)}
impl<const N:usize> Drop for PagedByteOwnedAppend<N>{fn drop(&mut self){let empty=self.owner.is_none()&&self.current.capacity()==0&&self.frames.iter().all(Option::is_none);assert!(std::thread::panicking()||empty,"paged byte append requires funded list restoration and return");if empty{unsafe{ManuallyDrop::drop(&mut self.owner);ManuallyDrop::drop(&mut self.current);ManuallyDrop::drop(&mut self.frames)}}}}
