//! 📦️ Funded private capture of all backbone messages from one original turn.
use super::{McpBackboneCapture,McpBackboneCaptureError,McpOwnedBackboneMessage};
use semio_framework::kernel::{Effect,MessageEndpoint};
use semio_framework_value::{OriginalRetirementFailure,RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkPoll,RetirementDemand,RetireOwned,ValueError};
use semio_framework_value::retained_clone::{retained_clone_grant_admits,RetainedCloneClose};
use std::mem::size_of;

/// 🚫️ Refusal retains every captured owner for controlled cancellation.
#[derive(Debug)]
pub enum McpBackboneTurnError { Source, Capacity, Incomplete, Stopped, Capture(McpBackboneCaptureError), Authority(ValueError), Retirement(OriginalRetirementFailure) }
impl From<ValueError> for McpBackboneTurnError {fn from(value:ValueError)->Self{Self::Authority(value)}}
impl From<McpBackboneCaptureError> for McpBackboneTurnError {fn from(value:McpBackboneCaptureError)->Self{Self::Capture(value)}}
#[derive(Clone,Copy,PartialEq,Eq)]
enum Phase {Scan,Reserve,Visit,StartChild,Copy,CloseChild,Push,Ready,Stopped}

/// 🧵️ Retains every matching message until one complete original turn has been captured.
pub struct McpBackboneTurnCapture {
 source:usize,source_len:usize,actor:usize,actor_len:usize,index:usize,count:usize,bytes:usize,captured_bytes:usize,maximum_messages:usize,maximum_bytes:usize,
 rows:Option<Vec<McpOwnedBackboneMessage>>,child:Option<McpBackboneCapture>,pending:Option<McpOwnedBackboneMessage>,close:RetainedCloneClose,phase:Phase,cancelling:bool,last_items:usize,last_bytes:usize,last_capacity:usize,
}
impl McpBackboneTurnCapture {
 /// ⛽️ Quotes the inline owner construction without allocating.
 pub fn construction_demand()->RetirementDemand {Self::fixed(size_of::<Self>())}
 /// 🎟️ Binds a stable source slice and actor label under the original effect.
 pub fn new(actor:&str,effects:&[Effect],maximum_messages:usize,maximum_bytes:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(Self,RetainedCloneProgress)>,McpBackboneTurnError> {
  if actor.len()>4096{return Err(McpBackboneTurnError::Source)}
  let demand=Self::construction_demand();if !Self::paid(effect,demand)?{return Ok(None)}
  let owner=Self {source:effects.as_ptr() as usize,source_len:effects.len(),actor:actor.as_ptr() as usize,actor_len:actor.len(),index:0,count:0,bytes:0,captured_bytes:0,maximum_messages,maximum_bytes,rows:Some(Vec::new()),child:None,pending:None,close:RetainedCloneClose::vacant(),phase:Phase::Scan,cancelling:false,last_items:0,last_bytes:0,last_capacity:0};
  Ok(Some((owner,RetainedCloneProgress {copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})))
 }
 /// 📊️ Reports the current effect and number of completely captured messages.
 pub fn progress(&self)->(usize,usize,u8){(self.index,self.rows.as_ref().map_or(0,Vec::len),self.phase as u8)}
 /// ✅️ Reports a complete private turn awaiting paid transfer.
 pub fn is_ready(&self)->bool{self.phase==Phase::Ready&&!self.cancelling}
 /// 🧾️ Reports the latest physical receipt, including refused reservations.
 pub fn last_turn_progress(&self)->RetainedCloneProgress{RetainedCloneProgress{copied_items:self.last_items,copied_bytes:self.last_bytes,retained_capacity_bytes:self.last_capacity,..Default::default()}}
 fn fixed(bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes:bytes,depth:2,..Default::default()}}
 fn paid_work(effect:&mut RetainedAllocationEffect<'_>,demand:RetirementDemand,work:u64)->Result<bool,McpBackboneTurnError>{let grant=effect.grant();Ok(grant.maximum_items!=0&&retained_clone_grant_admits(grant,demand)&&effect.performed(work)?)}
 fn paid(effect:&mut RetainedAllocationEffect<'_>,demand:RetirementDemand)->Result<bool,McpBackboneTurnError>{Self::paid_work(effect,demand,1)}
 fn close_demand<T:RetireOwned>(&self,present:bool)->Result<RetirementDemand,McpBackboneTurnError>{Ok(self.close.next_owner_demands::<T>(present,&None,256)?)}
 fn close_work<T:RetireOwned>(&self,present:bool)->Result<u64,McpBackboneTurnError>{Ok(self.close.next_owner_work::<T>(present,&None,256)?)}
 fn retire<T:RetireOwned>(close:&mut RetainedCloneClose,value:&mut Option<T>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,McpBackboneTurnError>{
  if close.is_empty(){let turn=close.begin_granted(value,effect);return Ok(turn.result.map_err(McpBackboneTurnError::Authority)?.map_or(RetainedCloneProgress::default(),|step|step.progress()))}
  match close.step_granted(256,effect){RetainedWorkPoll::Pending{..}=>Ok(RetainedCloneProgress::default()),RetainedWorkPoll::Complete(turn)=>Ok(turn.result.map_err(McpBackboneTurnError::Retirement)?.progress())}
 }
 /// ⛽️ Quotes the next scan, allocation, copy, transfer or retirement turn.
 pub fn next_demand(&self)->Result<RetirementDemand,McpBackboneTurnError>{
  if self.cancelling{return self.cleanup_demand()}
  Ok(match self.phase {
   Phase::Scan|Phase::Visit=>Self::fixed(size_of::<McpBackboneCapture>()+3*size_of::<usize>()),
   Phase::Reserve=>RetirementDemand{copy_bytes:size_of::<Vec<McpOwnedBackboneMessage>>(),capacity_bytes:self.count.checked_mul(size_of::<McpOwnedBackboneMessage>()).ok_or(McpBackboneTurnError::Capacity)?,depth:2,..Default::default()},
   Phase::StartChild=>McpBackboneCapture::construction_demand(),
   Phase::Copy=>self.child.as_ref().expect("capture").next_demand(),
   Phase::CloseChild=>return self.close_demand::<McpBackboneCapture>(self.child.is_some()),
   Phase::Push=>Self::fixed(size_of::<McpOwnedBackboneMessage>()+size_of::<usize>()),
   Phase::Ready=>Self::fixed(size_of::<Vec<McpOwnedBackboneMessage>>()),
   Phase::Stopped=>RetirementDemand::default(),
  })
 }
 /// 🧮️ Quotes the minimum original work for the next turn.
 pub fn next_work_units(&self)->Result<u64,McpBackboneTurnError>{
  if self.cancelling{return self.cleanup_work()}
  Ok(match self.phase {Phase::CloseChild=>return self.close_work::<McpBackboneCapture>(self.child.is_some()),Phase::Scan|Phase::Visit|Phase::StartChild=>(self.actor_len as u64)+1,Phase::Stopped=>0,_=>1})
 }
 fn matches(actor:&str,effect:&Effect)->Option<usize>{match effect {Effect::SendMessage{target:MessageEndpoint::Backbone{uri},payload,..} if uri==actor=>Some(payload.len()),_=>None}}
 /// ▶️ Executes one funded scan, reservation, message copy or retirement step.
 pub fn advance(&mut self,actor:&str,effects:&[Effect],effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,McpBackboneTurnError>{
  self.last_items=0;self.last_bytes=0;self.last_capacity=0;
  if self.cancelling{return self.cleanup_step(effect)}
  if self.phase==Phase::Stopped{return Err(McpBackboneTurnError::Stopped)}
  if effects.as_ptr() as usize!=self.source||effects.len()!=self.source_len||actor.as_ptr() as usize!=self.actor||actor.len()!=self.actor_len{return Err(McpBackboneTurnError::Source)}
  if self.phase==Phase::Ready{return Ok(RetainedCloneProgress::default())}
  match self.phase {
   Phase::Scan=>{
    let demand=self.next_demand()?;if !Self::paid_work(effect,demand,(self.actor_len as u64)+1)?{return Ok(RetainedCloneProgress::default())}
    self.last_items=1;self.last_bytes=demand.copy_bytes;
    if self.index==self.source_len{self.index=0;self.phase=Phase::Reserve}else{
     if let Some(length)=Self::matches(actor,&effects[self.index]){
      self.count=self.count.checked_add(1).ok_or(McpBackboneTurnError::Capacity)?;self.bytes=self.bytes.checked_add(length).ok_or(McpBackboneTurnError::Capacity)?;
      if self.count>self.maximum_messages||self.bytes>self.maximum_bytes{return Err(McpBackboneTurnError::Capacity)}
     }self.index+=1;
    }Ok(self.last_turn_progress())
   }
   Phase::Reserve=>{
    let demand=self.next_demand()?;if demand.capacity_bytes!=0&&effect.actual().is_some()||!Self::paid(effect,demand)?{return Ok(RetainedCloneProgress::default())}
    let rows=self.rows.as_mut().expect("rows");rows.try_reserve_exact(self.count).map_err(|_|McpBackboneTurnError::Capacity)?;let capacity=rows.capacity()*size_of::<McpOwnedBackboneMessage>();
    if capacity!=0{*effect.actual()=Some(capacity)}self.last_items=1;self.last_bytes=demand.copy_bytes;self.last_capacity=capacity;
    if capacity>effect.grant().maximum_capacity_bytes{return Err(McpBackboneTurnError::Capacity)}
    self.phase=Phase::Visit;Ok(self.last_turn_progress())
   }
   Phase::Visit=>{
    let demand=self.next_demand()?;if !Self::paid_work(effect,demand,(self.actor_len as u64)+1)?{return Ok(RetainedCloneProgress::default())}
    self.last_items=1;self.last_bytes=demand.copy_bytes;
    if self.index==self.source_len{if self.rows.as_ref().expect("rows").len()!=self.count||self.captured_bytes!=self.bytes{return Err(McpBackboneTurnError::Source)}self.phase=Phase::Ready}else if Self::matches(actor,&effects[self.index]).is_some(){
     self.phase=Phase::StartChild;
    }else{self.index+=1}
    Ok(self.last_turn_progress())
   }
   Phase::StartChild=>{
    if let Some((child,receipt))=McpBackboneCapture::new(actor,&effects[self.index],self.maximum_bytes,effect)?{self.child=Some(child);self.phase=Phase::Copy;Ok(receipt)}else{Ok(RetainedCloneProgress::default())}
   }
   Phase::Copy=>{
    let child=self.child.as_mut().expect("capture");
    if !child.is_ready(){let result=child.advance(actor,&effects[self.index],effect);let receipt=child.last_turn_progress();self.last_items=receipt.copied_items;self.last_bytes=receipt.copied_bytes;self.last_capacity=receipt.retained_capacity_bytes;return result.map_err(Into::into)}
    if let Some((message,receipt))=child.take(effect)?{self.pending=Some(message);self.phase=Phase::CloseChild;Ok(receipt)}else{Ok(RetainedCloneProgress::default())}
   }
   Phase::CloseChild=>{let receipt=Self::retire(&mut self.close,&mut self.child,effect)?;if self.child.is_none()&&self.close.is_empty(){self.phase=Phase::Push}Ok(receipt)}
   Phase::Push=>{let demand=self.next_demand()?;if !Self::paid(effect,demand)?{return Ok(RetainedCloneProgress::default())}self.last_items=1;self.last_bytes=demand.copy_bytes;let rows=self.rows.as_mut().expect("rows");let size=self.pending.as_ref().expect("message").bytes.len();let total=self.captured_bytes.checked_add(size).ok_or(McpBackboneTurnError::Source)?;if rows.len()>=self.count||rows.len()==rows.capacity()||total>self.bytes{return Err(McpBackboneTurnError::Source)}rows.push(self.pending.take().expect("message"));self.captured_bytes=total;self.index+=1;self.phase=Phase::Visit;Ok(self.last_turn_progress())}
   Phase::Ready|Phase::Stopped=>unreachable!(),
  }
 }
 /// 📤️ Moves the complete private message batch in one funded action.
 pub fn take(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(Vec<McpOwnedBackboneMessage>,RetainedCloneProgress)>,McpBackboneTurnError>{
  self.last_items=0;self.last_bytes=0;self.last_capacity=0;if self.cancelling||self.phase==Phase::Stopped{return Err(McpBackboneTurnError::Stopped)}if !self.is_ready(){return Err(McpBackboneTurnError::Incomplete)}
  let demand=self.next_demand()?;if !Self::paid(effect,demand)?{return Ok(None)}self.phase=Phase::Stopped;self.last_items=1;self.last_bytes=demand.copy_bytes;let receipt=self.last_turn_progress();Ok(Some((self.rows.take().expect("rows"),receipt)))
 }
 /// 🛑️ Begins paid retirement without releasing any private message.
 pub fn cancel(&mut self){self.cancelling=true;if let Some(child)=&mut self.child{child.cancel()}}
 /// 🧹️ Reports completion of controlled cancellation.
 pub fn is_empty(&self)->bool{self.cancelling&&self.child.is_none()&&self.pending.is_none()&&self.rows.is_none()&&self.close.is_empty()}
 fn cleanup_demand(&self)->Result<RetirementDemand,McpBackboneTurnError>{
  if !self.close.is_empty(){return self.close_demand::<McpBackboneCapture>(false)}if self.child.is_some(){return self.close_demand::<McpBackboneCapture>(true)}if self.pending.is_some(){return self.close_demand::<McpOwnedBackboneMessage>(true)}self.close_demand::<Vec<McpOwnedBackboneMessage>>(self.rows.is_some())
 }
 fn cleanup_work(&self)->Result<u64,McpBackboneTurnError>{
  if !self.close.is_empty(){return self.close_work::<McpBackboneCapture>(false)}if self.child.is_some(){return self.close_work::<McpBackboneCapture>(true)}if self.pending.is_some(){return self.close_work::<McpOwnedBackboneMessage>(true)}self.close_work::<Vec<McpOwnedBackboneMessage>>(self.rows.is_some())
 }
 fn cleanup_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,McpBackboneTurnError>{
  if !self.close.is_empty()||self.child.is_some(){return Self::retire(&mut self.close,&mut self.child,effect)}if self.pending.is_some(){return Self::retire(&mut self.close,&mut self.pending,effect)}Self::retire(&mut self.close,&mut self.rows,effect)
 }
}
impl Drop for McpBackboneTurnCapture {fn drop(&mut self){assert!(std::thread::panicking()||self.child.is_none()&&self.pending.is_none()&&self.rows.is_none()&&self.close.is_empty(),"MCP backbone turn requires transfer or funded cancellation")}}

#[cfg(test)]
#[path="🧪️turn.rs"]
mod tests;
