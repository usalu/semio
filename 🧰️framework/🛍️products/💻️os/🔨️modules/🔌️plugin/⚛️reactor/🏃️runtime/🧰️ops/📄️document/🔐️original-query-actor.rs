//! 🔐️ Receives the issued query actor from the Source-owned host cursor before Store admission.
use semio_framework_job::{OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_framework_value::{RetirementDemand,RetainedCloneProgress,RetainedCloneStep,ValueError,ValueRefusalKind,retirement::controlled::ControlledRetirement,SharedUtf8};
use semio_plugin_mounted_owner::actor_capture::{ActorCapture,MOUNTED_ACTOR_TEXT_BYTES};
use std::mem::size_of;

fn invalid(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,message)}
fn paid(cx:&mut StepContext<'_>,copy:usize,capacity:usize,release:usize,retiring:bool)->Result<bool,OriginalTurnFailure>{
 let grant=cx.retained_grant();let fuel=1+u64::try_from(copy.div_ceil(64)).unwrap_or(u64::MAX);
 if (if retiring{cx.retirement_should_yield()}else{cx.should_yield()})||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<copy||grant.maximum_capacity_bytes<capacity||grant.maximum_release_bytes<release||cx.fuel_remaining()<fuel{return Ok(false)}
 cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:copy,retained_capacity_bytes:capacity,released_bytes:release})?;cx.consume_fuel(fuel);Ok(true)
}
/// 🪪️ A pinned recipient owns each paid actor byte until an exact, validated ActorId is transferred.
pub struct OriginalQueryActorReceiver{
 binding:OriginalSourceBinding,epoch:u64,address:usize,bytes:[u8;MOUNTED_ACTOR_TEXT_BYTES],length:Option<usize>,filled:usize,
 capture:ActorCapture,actor:Option<ControlledRetirement<SharedUtf8>>,closing:bool,closed:bool,transferred:bool,
}
impl OriginalQueryActorReceiver{
 pub fn admit(output:&mut Option<Box<Self>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  cx.original_source_parent()?;if output.is_some(){return Err(invalid("query actor destination is occupied").into())}
  let epoch=cx.original_source_epoch().ok_or_else(||invalid("query actor requires its Source epoch"))?;
  if !cx.retained_recipient_is_admitted()||!paid(cx,size_of::<Self>(),size_of::<Self>(),0,false)?{return Ok(false)}
  let mut owner=Box::new(Self{binding:OriginalSourceBinding::borrow(cx),epoch,address:0,bytes:[0;MOUNTED_ACTOR_TEXT_BYTES],length:None,filled:0,capture:ActorCapture::new(),actor:None,closing:false,closed:false,transferred:false});
  owner.address=&*owner as *const Self as usize;*output=Some(owner);Ok(true)
 }
 fn validate(&self,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{
  cx.original_source_parent()?;
  if !self.binding.matches(cx)||cx.original_source_epoch().is_none_or(|epoch|epoch<self.epoch)||self.address!=self as *const Self as usize{return Err(invalid("query actor changed its pinned Source").into())}Ok(())
 }
 pub fn advance(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.validate(cx)?;if self.closing||self.closed||self.transferred{return Err(invalid("query actor is closing or transferred").into())}if cx.is_cancelled(){return Ok(false)}
  if self.length.is_none(){
   if !paid(cx,size_of::<Option<usize>>(),0,0,false)?{return Ok(false)}
   let length=semio_plugin_abi::pure::original_query_actor(u32::MAX);
   if length<=0||length as usize>MOUNTED_ACTOR_TEXT_BYTES{return Err(invalid("query actor host refused its bounded identity").into())}
   self.length=Some(length as usize);return Ok(false)
  }
  let length=self.length.unwrap();
  for _ in 0..64{
   if self.filled==length{break}
   if cx.is_cancelled()||!paid(cx,size_of::<usize>()+1,0,0,false)?{return Ok(false)}
   let byte=semio_plugin_abi::pure::original_query_actor(self.filled as u32);
   if !(0..=255).contains(&byte){return Err(invalid("query actor host refused its next byte").into())}
   self.bytes[self.filled]=byte as u8;self.filled+=1;
  }
  if self.filled<length{return Ok(false)}
  if !paid(cx,length,0,0,false)?{return Ok(false)}
  let text=std::str::from_utf8(&self.bytes[..length]).map_err(|_|invalid("query actor is not UTF-8"))?;
  let turn=self.capture.advance(text,&mut self.actor,cx.retained_grant());
  semio_framework_job::receive_original_retained_work(cx,turn)?;
  Ok(self.actor.is_some()&&self.capture.terminal_is_empty())
 }
 pub fn take_actor(&mut self,output:&mut Option<crate::protocol::ActorId>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.validate(cx)?;if self.closing||self.closed||self.transferred||cx.is_cancelled()||output.is_some()||!self.capture.terminal_is_empty(){return Err(invalid("query actor handoff is not ready").into())}
  let Some(owner)=self.actor.as_mut()else{return Ok(false)};
  if !paid(cx,size_of::<Option<crate::protocol::ActorId>>()+size_of::<Option<ControlledRetirement<SharedUtf8>>>()+size_of::<bool>(),0,0,false)?{return Ok(false)}
  let actor=owner.take_original().ok_or_else(||invalid("query actor owner is absent"))?;self.actor.take();self.transferred=true;*output=Some(crate::protocol::ActorId(actor));Ok(true)
 }
 pub fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.validate(cx)?;if self.closed{return Ok(true)}
  if !self.closing{if !paid(cx,size_of::<bool>(),0,0,true)?{return Ok(false)}self.closing=true;return Ok(false)}
  if let Some(owner)=self.actor.as_mut(){
   if !owner.terminal_is_empty(){let grant=cx.retained_grant();let Some((poll,_))=cx.with_original_effect(grant,|_,effect|owner.step(grant.maximum_copy_bytes,effect))?else{return Ok(false)};let turn=semio_framework_value::RetirementPollExit::settled(poll).map_err(|_|invalid("query actor retirement is pending"))?;semio_framework_job::receive_original_retained_work(cx,turn)?;return Ok(false)}
   if !paid(cx,size_of::<Option<ControlledRetirement<SharedUtf8>>>(),0,0,true)?{return Ok(false)}self.actor.take();return Ok(false)
  }
  if !self.capture.terminal_is_empty(){let turn=self.capture.close_step(cx.retained_grant());semio_framework_job::receive_original_retained_work(cx,turn)?;return Ok(false)}
  if self.filled>0{let count=self.filled.min(64);if !paid(cx,count+size_of::<usize>(),0,0,true)?{return Ok(false)}self.bytes[self.filled-count..self.filled].fill(0);self.filled-=count;return Ok(false)}
  if !paid(cx,size_of::<bool>()+size_of::<Option<usize>>(),0,0,true)?{return Ok(false)}self.length=None;self.closed=true;Ok(true)
 }
 pub fn retirement_demands(&self,copy:usize)->Result<RetirementDemand,ValueError>{
  let step=|copy_bytes:usize|RetirementDemand{copy_bytes,depth:1,..Default::default()};
  if self.closed{return Ok(Default::default())}
  if !self.closing{return Ok(step(size_of::<bool>()))}
  if let Some(owner)=self.actor.as_ref(){return if owner.terminal_is_empty(){Ok(step(size_of::<Option<ControlledRetirement<SharedUtf8>>>()))}else{owner.next_demand(copy)}}
  if !self.capture.terminal_is_empty(){return Ok(self.capture.close_demand())}
  if self.filled>0{return Ok(step(self.filled.min(64)+size_of::<usize>()))}
  Ok(step(size_of::<bool>()+size_of::<Option<usize>>()))
 }
 pub fn terminal_is_empty(&self)->bool{self.closed&&self.actor.is_none()&&self.capture.terminal_is_empty()&&self.filled==0}
}
impl Drop for OriginalQueryActorReceiver{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"query actor requires paid close")}}

#[cfg(test)]
mod tests{
 use super::*;
 use std::{cell::Cell,rc::Rc};
 use semio_framework_job::{OriginalJobFixtureCaller,OperationId,Generation};
 use semio_framework_value::RetainedCloneGrant;
 use semio_plugin_abi::pure::{NativePureHost,OperationReturnAllocation};
 struct Host{bytes:Vec<u8>,cursor:Cell<usize>,started:Cell<bool>}
 impl NativePureHost for Host{
  fn log(&self,_:&str,_:&str){}
  fn now_ms(&self)->i64{0}
  fn operation_clock_us(&self,_:u64)->Option<u64>{Some(1)}
  fn actor_execution_clock_us(&self,_:u64)->Option<u64>{None}
  fn original_query_actor(&self,index:u32)->i32{
   if index==u32::MAX{if self.started.replace(true)||self.bytes.is_empty(){return -1}return self.bytes.len() as i32}
   let cursor=self.cursor.get();if !self.started.get()||index as usize!=cursor||cursor>=self.bytes.len(){return -1}self.cursor.set(cursor+1);i32::from(self.bytes[cursor])
  }
  fn trace_span(&self,_:&str){}
  fn operation_begin(&self)->Result<u64,u32>{Err(6)}
  fn operation_progress(&self,_:u64,_:u64,_:u64)->u32{6}
  fn operation_allocation(&self,_:u64,_:u64,_:u64,_:u64)->u32{6}
  fn operation_reserve_return(&self,_:OperationReturnAllocation,_:u64)->u32{6}
  fn operation_finish(&self,_:u64)->u32{6}
  fn report_fault(&self,_:&[u8]){}
 }
 fn clock()->Option<u64>{Some(1)}
 fn stock()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:20000,maximum_copy_bytes:2000000,maximum_capacity_bytes:2000000,maximum_release_bytes:2000000,maximum_depth:64}}
 #[test]
 fn protected_actor_source_receives_exact_utf8_and_retires_partial(){
  let law:serde_json::Value=serde_json::from_str(include_str!("🔏️query-actor.json")).unwrap();
  for row in law["cases"].as_array().unwrap(){
   let bytes=row["bytes"].as_array().unwrap().iter().map(|x|x.as_u64().unwrap() as u8).collect();
   let _host=semio_plugin_abi::pure::install_native_host(Rc::new(Host{bytes,cursor:Cell::new(0),started:Cell::new(false)}));
   let grant=stock();let mut caller=OriginalJobFixtureCaller::admit(OperationId(1031),Generation(1),grant,clock,100000,1000000);
   let mut foreign=OriginalJobFixtureCaller::admit(OperationId(1032),Generation(1),grant,clock,100000,1000000);
   let mut epoch=1;let mut owner=None;
   assert!(caller.turn(grant,|cx|{cx.bind_original_source_epoch(epoch)?;OriginalQueryActorReceiver::admit(&mut owner,cx)}).unwrap());
   assert!(foreign.turn(grant,|cx|{cx.bind_original_source_epoch(epoch)?;owner.as_mut().unwrap().advance(cx)}).is_err());
   let mut ready=false;let mut failed=false;
   for _ in 0..4096{epoch+=1;match caller.turn(grant,|cx|{cx.bind_original_source_epoch(epoch)?;owner.as_mut().unwrap().advance(cx)}){Ok(true)=>{ready=true;break},Ok(false)=>{},Err(_)=>{failed=true;break}}}
   let expected=row["outcome"].as_str().unwrap();
   assert_eq!(ready,expected=="ready","{}",row["name"]);assert_eq!(failed,expected=="invalid","{}",row["name"]);
   let mut actor=None;
   if ready{epoch+=1;assert!(caller.turn(grant,|cx|{cx.bind_original_source_epoch(epoch)?;owner.as_mut().unwrap().take_actor(&mut actor,cx)}).unwrap());assert_eq!(actor.as_ref().unwrap().0.as_str(),row["text"].as_str().unwrap());}
   caller.cancel().cancel_now();
   for _ in 0..4096{epoch+=1;if caller.turn(grant,|cx|{cx.bind_original_source_epoch(epoch)?;owner.as_mut().unwrap().close_step(cx)}).unwrap(){break}}
   assert!(owner.as_ref().unwrap().terminal_is_empty());epoch+=1;
   caller.turn(grant,|cx|{cx.bind_original_source_epoch(epoch)?;cx.consume_retained(RetainedCloneProgress{copied_items:1,released_bytes:size_of::<OriginalQueryActorReceiver>(),..Default::default()})?;cx.consume_fuel(1);drop(owner.take());Ok(())}).unwrap();
   if let Some(actor)=actor.take(){let mut retired=ControlledRetirement::retain(actor);for _ in 0..4096{epoch+=1;if caller.turn(grant,|cx|{cx.bind_original_source_epoch(epoch)?;let g=cx.retained_grant();let Some((poll,_))=cx.with_original_effect(g,|_,effect|retired.step(g.maximum_copy_bytes,effect))?else{return Ok(false)};let turn=semio_framework_value::RetirementPollExit::settled(poll).map_err(|_|invalid("actor retirement is pending"))?;semio_framework_job::receive_original_retained_work(cx,turn).map(|step|matches!(step,RetainedCloneStep::Complete(_)))}).unwrap(){break}}assert!(retired.terminal_is_empty())}
   caller.retire(grant);foreign.retire(grant);
  }
 }
 #[test]
 fn cancellation_scrubs_partial_actor_without_publication(){
  let _host=semio_plugin_abi::pure::install_native_host(Rc::new(Host{bytes:vec![65;71],cursor:Cell::new(0),started:Cell::new(false)}));
  let grant=stock();let mut caller=OriginalJobFixtureCaller::admit(OperationId(1033),Generation(1),grant,clock,100000,1000000);let mut epoch=1;let mut owner=None;
  assert!(caller.turn(grant,|cx|{cx.bind_original_source_epoch(epoch)?;OriginalQueryActorReceiver::admit(&mut owner,cx)}).unwrap());
  for _ in 0..2{epoch+=1;assert!(!caller.turn(grant,|cx|{cx.bind_original_source_epoch(epoch)?;owner.as_mut().unwrap().advance(cx)}).unwrap())}
  assert_eq!(owner.as_ref().unwrap().filled,64);assert!(owner.as_ref().unwrap().actor.is_none());caller.cancel().cancel_now();
  for _ in 0..4096{epoch+=1;if caller.turn(grant,|cx|{cx.bind_original_source_epoch(epoch)?;owner.as_mut().unwrap().close_step(cx)}).unwrap(){break}}
  assert!(owner.as_ref().unwrap().terminal_is_empty());epoch+=1;caller.turn(grant,|cx|{cx.bind_original_source_epoch(epoch)?;cx.consume_retained(RetainedCloneProgress{copied_items:1,released_bytes:size_of::<OriginalQueryActorReceiver>(),..Default::default()})?;cx.consume_fuel(1);drop(owner.take());Ok(())}).unwrap();caller.retire(grant);
 }

}
