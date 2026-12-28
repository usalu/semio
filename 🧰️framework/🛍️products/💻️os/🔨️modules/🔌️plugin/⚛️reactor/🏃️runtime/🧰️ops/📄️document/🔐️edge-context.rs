//! 🔐️ Receives the guarded post-apply context under its original Source.
use semio_framework_job::{OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_framework_value::{RetainedCloneProgress,RetirementDemand,ValueError,ValueRefusalKind};
use semio_plugin_guest_contract::edge_source_context::{EdgeSourceContextRef,MAXIMUM_CONTEXT_BYTES};
use std::mem::size_of;

fn invalid(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,message)}
fn paid(cx:&mut StepContext<'_>,copy:usize,capacity:usize,release:usize,retiring:bool)->Result<bool,OriginalTurnFailure>{
 let grant=cx.retained_grant();let fuel=1+u64::try_from(copy.div_ceil(64)).unwrap_or(u64::MAX);
 if (if retiring{cx.retirement_should_yield()}else{cx.should_yield()||cx.is_cancelled()})||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<copy||grant.maximum_capacity_bytes<capacity||grant.maximum_release_bytes<release||cx.fuel_remaining()<fuel{return Ok(false)}
 cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:copy,retained_capacity_bytes:capacity,released_bytes:release})?;cx.consume_fuel(fuel);Ok(true)
}
/// 🪪️ A pinned recipient owns each guarded context byte until paid close.
pub struct OriginalEdgeContextReceiver{binding:OriginalSourceBinding,epoch:u64,address:usize,bytes:[u8;MAXIMUM_CONTEXT_BYTES],length:Option<usize>,filled:usize,validated:bool,closing:bool,closed:bool}
impl OriginalEdgeContextReceiver{
 /// 🎟️ Admits one empty receiver under the current Source.
 pub fn admit(output:&mut Option<Box<Self>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  cx.original_source_parent()?;if output.is_some(){return Err(invalid("edge context destination is occupied").into())}
  let epoch=cx.original_source_epoch().ok_or_else(||invalid("edge context requires its Source epoch"))?;
  if !cx.retained_recipient_is_admitted()||!paid(cx,size_of::<Self>(),size_of::<Self>(),0,false)?{return Ok(false)}
  let mut owner=Box::new(Self{binding:OriginalSourceBinding::borrow(cx),epoch,address:0,bytes:[0;MAXIMUM_CONTEXT_BYTES],length:None,filled:0,validated:false,closing:false,closed:false});
  owner.address=&*owner as*const Self as usize;*output=Some(owner);Ok(true)
 }
 fn validate(&self,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{
  cx.original_source_parent()?;if !self.binding.matches(cx)||cx.original_source_epoch().is_none_or(|epoch|epoch<self.epoch)||self.address!=self as*const Self as usize{return Err(invalid("edge context changed its pinned Source").into())}Ok(())
 }
 /// 📥️ Receives at most 64 sequential host bytes per funded turn.
 pub fn advance(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.validate(cx)?;if self.closing||self.closed{return Err(invalid("edge context is closing").into())}if cx.is_cancelled(){return Ok(false)}
  if self.length.is_none(){if !paid(cx,size_of::<Option<usize>>(),0,0,false)?{return Ok(false)}let length=semio_plugin_abi::pure::post_apply_edge_context(u32::MAX);if length<=0||length as usize>MAXIMUM_CONTEXT_BYTES{return Err(invalid("edge context host refused its bounded frame").into())}self.length=Some(length as usize);return Ok(false)}
  let length=self.length.unwrap();for _ in 0..64{if self.filled==length{break}if !paid(cx,size_of::<usize>()+1,0,0,false)?{return Ok(false)}let byte=semio_plugin_abi::pure::post_apply_edge_context(self.filled as u32);if !(0..=255).contains(&byte){return Err(invalid("edge context host refused its next byte").into())}self.bytes[self.filled]=byte as u8;self.filled+=1}
  if self.filled<length{return Ok(false)}if !self.validated{if !paid(cx,length+size_of::<bool>(),0,0,false)?{return Ok(false)}EdgeSourceContextRef::read(&self.bytes[..length]).ok_or_else(||invalid("invalid edge context frame"))?;self.validated=true}Ok(true)
 }
 /// 📖️ Lends the validated frame only under its funded original Source.
 pub fn view<'a>(&'a self,cx:&mut StepContext<'_>)->Result<Option<EdgeSourceContextRef<'a>>,OriginalTurnFailure>{
  self.validate(cx)?;if self.closing||self.closed||!self.validated||cx.is_cancelled(){return Ok(None)}let length=self.length.ok_or_else(||invalid("edge context length is absent"))?;if !paid(cx,length,0,0,false)?{return Ok(None)}Ok(Some(EdgeSourceContextRef::read(&self.bytes[..length]).ok_or_else(||invalid("edge context changed after validation"))?))
 }
 /// ⚖️ Compares expected fields against this held context and the separately issued actor.
 pub fn matches_expected(&self,expected:&semio_plugin_guest_contract::edge_query_metadata::EdgeQueryMetadataRef<'_>,actor:&str,cx:&mut StepContext<'_>)->Result<Option<bool>,OriginalTurnFailure>{
  if !expected.is_well_formed()||actor.is_empty()||actor.len()>256{return Err(invalid("invalid edge comparison values").into())}
  let Some(source)=self.view(cx)? else{return Ok(None)};
  let work=2usize+64+expected.parent.len()+expected.operation.len()+actor.len();let grant=cx.retained_grant();let fuel=u64::try_from(work).unwrap_or(u64::MAX);
  if cx.is_cancelled()||cx.should_yield()||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<size_of::<bool>()||cx.fuel_remaining()<fuel{return Ok(None)}
  cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<bool>(),..Default::default()})?;cx.consume_fuel(fuel);
  Ok(Some(source.document==expected.parent&&source.actor==actor&&source.operation==expected.operation&&source.authority_generation==expected.generation&&source.pack_sha256==expected.pack_sha256&&source.spr_sha256==expected.spr_sha256))
 }
 /// ♻️ Scrubs one bounded page under the same Source.
 pub fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  self.validate(cx)?;if self.closed{return Ok(true)}if !self.closing{if !paid(cx,size_of::<bool>(),0,0,true)?{return Ok(false)}self.closing=true;return Ok(false)}
  if self.filled>0{let count=self.filled.min(64);if !paid(cx,count+size_of::<usize>(),0,0,true)?{return Ok(false)}self.bytes[self.filled-count..self.filled].fill(0);self.filled-=count;return Ok(false)}
  if !paid(cx,2*size_of::<bool>()+size_of::<Option<usize>>(),0,0,true)?{return Ok(false)}self.length=None;self.validated=false;self.closed=true;Ok(true)
 }
 /// 📏️ Quotes the next owned close step.
 pub fn retirement_demands(&self)->RetirementDemand{if self.closed{Default::default()}else if !self.closing{RetirementDemand{copy_bytes:size_of::<bool>(),depth:1,..Default::default()}}else if self.filled>0{RetirementDemand{copy_bytes:self.filled.min(64)+size_of::<usize>(),depth:1,..Default::default()}}else{RetirementDemand{copy_bytes:2*size_of::<bool>()+size_of::<Option<usize>>(),depth:1,..Default::default()}}}
 pub fn terminal_is_empty(&self)->bool{self.closed&&self.filled==0}
}
impl Drop for OriginalEdgeContextReceiver{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"edge context requires paid close")}}

#[cfg(test)]
mod tests{
 use super::*;
 use std::{cell::Cell,rc::Rc};
 use semio_framework_job::{OriginalJobFixtureCaller,OperationId,Generation};
 use semio_framework_value::RetainedCloneGrant;
 use semio_plugin_abi::pure::{NativePureHost,OperationReturnAllocation};
 use semio_plugin_guest_contract::edge_source_context::{EdgeSourceContextFrame,EdgeSourceContextRef};
 struct Host{bytes:Vec<u8>,cursor:Cell<usize>,started:Cell<bool>}
 impl NativePureHost for Host{
  fn log(&self,_:&str,_:&str){}
  fn now_ms(&self)->i64{0}
  fn operation_clock_us(&self,_:u64)->Option<u64>{Some(1)}
  fn actor_execution_clock_us(&self,_:u64)->Option<u64>{None}
  fn post_apply_edge_context(&self,index:u32)->i32{
   if index==u32::MAX{if self.started.replace(true)||self.bytes.is_empty(){return -1}return self.bytes.len() as i32}
   let cursor=self.cursor.get();if !self.started.get()||index as usize!=cursor||cursor>=self.bytes.len(){return -1}self.cursor.set(cursor+1);i32::from(self.bytes[cursor])
  }
  fn original_query_actor(&self,_:u32)->i32{-1}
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
 fn edge_context_is_source_bound_and_scrubs_after_cancel(){
  let value=EdgeSourceContextRef{space:"space",document:"document",db_document:"db",actor:"actor",operation:"operation",authority_generation:0,head_seq:0,commit_seq:0,chain_hash:&[0;32],epoch:0,head_edit_id:None,pack_sha256:&[1;32],spr_sha256:&[2;32]};
  let frame=EdgeSourceContextFrame::new(&value).unwrap();let _host=semio_plugin_abi::pure::install_native_host(Rc::new(Host{bytes:frame.as_bytes().to_vec(),cursor:Cell::new(0),started:Cell::new(false)}));
  let grant=stock();let mut caller=OriginalJobFixtureCaller::admit(OperationId(1201),Generation(1),grant,clock,100000,1000000);let mut foreign=OriginalJobFixtureCaller::admit(OperationId(1202),Generation(1),grant,clock,100000,1000000);let mut epoch=1;let mut owner=None;
  assert!(caller.turn(grant,|cx|{cx.bind_original_source_epoch(epoch)?;OriginalEdgeContextReceiver::admit(&mut owner,cx)}).unwrap());
  assert!(foreign.turn(grant,|cx|{cx.bind_original_source_epoch(epoch)?;owner.as_mut().unwrap().advance(cx)}).is_err());
  let mut ready=false;for _ in 0..4096{epoch+=1;if caller.turn(grant,|cx|{cx.bind_original_source_epoch(epoch)?;owner.as_mut().unwrap().advance(cx)}).unwrap(){ready=true;break}}assert!(ready);
  epoch+=1;caller.turn(grant,|cx|{cx.bind_original_source_epoch(epoch)?;let view=owner.as_ref().unwrap().view(cx)?.unwrap();assert_eq!(view,value);Ok(())}).unwrap();
  let expected=semio_plugin_guest_contract::edge_query_metadata::EdgeQueryMetadataRef{parent:"document",owner:"",slot:"pages",entry:"page",child:"child",artifact:"drawing",kind:"s.draw.drawing",standard:"1",subset:"*",operation:"operation",pack_sha256:&[1;32],spr_sha256:&[2;32],generation:0,entry_index:0};
  epoch+=1;caller.turn(grant,|cx|{cx.bind_original_source_epoch(epoch)?;assert_eq!(owner.as_ref().unwrap().matches_expected(&expected,"actor",cx)?,Some(true));Ok(())}).unwrap();
  epoch+=1;caller.turn(grant,|cx|{cx.bind_original_source_epoch(epoch)?;assert_eq!(owner.as_ref().unwrap().matches_expected(&expected,"foreign",cx)?,Some(false));Ok(())}).unwrap();
  for changed in [semio_plugin_guest_contract::edge_query_metadata::EdgeQueryMetadataRef{parent:"foreign",..expected},semio_plugin_guest_contract::edge_query_metadata::EdgeQueryMetadataRef{operation:"foreign",..expected},semio_plugin_guest_contract::edge_query_metadata::EdgeQueryMetadataRef{generation:1,..expected},semio_plugin_guest_contract::edge_query_metadata::EdgeQueryMetadataRef{pack_sha256:&[3;32],..expected},semio_plugin_guest_contract::edge_query_metadata::EdgeQueryMetadataRef{spr_sha256:&[3;32],..expected}]{epoch+=1;caller.turn(grant,|cx|{cx.bind_original_source_epoch(epoch)?;assert_eq!(owner.as_ref().unwrap().matches_expected(&changed,"actor",cx)?,Some(false));Ok(())}).unwrap()}
  caller.cancel().cancel_now();for _ in 0..4096{epoch+=1;if caller.turn(grant,|cx|{cx.bind_original_source_epoch(epoch)?;owner.as_mut().unwrap().close_step(cx)}).unwrap(){break}}
  assert!(owner.as_ref().unwrap().terminal_is_empty());epoch+=1;caller.turn(grant,|cx|{cx.bind_original_source_epoch(epoch)?;cx.consume_retained(RetainedCloneProgress{copied_items:1,released_bytes:size_of::<OriginalEdgeContextReceiver>(),..Default::default()})?;cx.consume_fuel(1);drop(owner.take());Ok(())}).unwrap();caller.retire(grant);foreign.retire(grant);
 }
}
