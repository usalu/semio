//! 🎯️ Source-owned expected edge metadata survives the request handoff.
use semio_framework_job::{OriginalSourceBinding,OriginalTurnFailure,StepContext};
use semio_framework_value::{RetainedCloneProgress,RetirementDemand,ValueError,ValueRefusalKind};
use semio_plugin_guest_contract::edge_query_metadata::{EdgeQueryMetadataCursor,EdgeQueryMetadataRef,MAXIMUM_METADATA_BYTES};
use std::mem::size_of;
fn invalid(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,message)}
fn paid(cx:&mut StepContext<'_>,copy:usize,capacity:usize,release:usize,work:u64,retiring:bool)->Result<bool,OriginalTurnFailure>{let grant=cx.retained_grant();if (if retiring{cx.retirement_should_yield()}else{cx.should_yield()||cx.is_cancelled()})||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<copy||grant.maximum_capacity_bytes<capacity||grant.maximum_release_bytes<release||cx.fuel_remaining()<work{return Ok(false)}cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:copy,retained_capacity_bytes:capacity,released_bytes:release})?;cx.consume_fuel(work);Ok(true)}
/// 🧷️ Owns bounded canonical bytes and its non-borrowing parser until paid close.
pub struct LayoutEdgeExpected{source:OriginalSourceBinding,epoch:u64,address:usize,input:Option<(usize,usize)>,bytes:[u8;MAXIMUM_METADATA_BYTES],length:usize,filled:usize,cursor:Option<EdgeQueryMetadataCursor>,ready:bool,closing:bool,closed:bool}
impl LayoutEdgeExpected{
 /// 🎟️ Pins one bounded owner without copying the input.
 pub fn admit(input:&[u8],output:&mut Option<Box<Self>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{cx.original_source_parent()?;if input.is_empty()||input.len()>MAXIMUM_METADATA_BYTES||output.is_some(){return Err(invalid("invalid expected edge admission").into())}let epoch=cx.original_source_epoch().ok_or_else(||invalid("expected edge requires Source epoch"))?;if !cx.retained_recipient_is_admitted()||!paid(cx,size_of::<Self>(),size_of::<Self>(),0,1,false)?{return Ok(false)}let mut owner=Box::new(Self{source:OriginalSourceBinding::borrow(cx),epoch,address:0,input:Some((input.as_ptr() as usize,input.len())),bytes:[0;MAXIMUM_METADATA_BYTES],length:input.len(),filled:0,cursor:None,ready:false,closing:false,closed:false});owner.address=&*owner as*const Self as usize;*output=Some(owner);Ok(true)}
 fn validate(&self,cx:&StepContext<'_>)->Result<(),OriginalTurnFailure>{cx.original_source_parent()?;if !self.source.matches(cx)||cx.original_source_epoch().is_none_or(|epoch|epoch<self.epoch)||self.address!=self as*const Self as usize{return Err(invalid("expected edge changed its pinned Source").into())}Ok(())}
 /// 📥️ Copies and validates at most one bounded page or metadata field per turn.
 pub fn advance(&mut self,input:&[u8],cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.validate(cx)?;if self.closing||self.closed{return Err(invalid("expected edge is closing").into())}if self.ready{return Ok(true)}if self.input!=Some((input.as_ptr() as usize,input.len())){return Err(invalid("expected edge input changed").into())}if cx.is_cancelled()||cx.should_yield(){return Ok(false)}
  if self.filled<self.length{let count=(self.length-self.filled).min(64);if !paid(cx,count+size_of::<usize>(),0,0,count as u64,false)?{return Ok(false)}self.bytes[self.filled..self.filled+count].copy_from_slice(&input[self.filled..self.filled+count]);self.filled+=count;return Ok(false)}
  if self.cursor.is_none(){if !paid(cx,size_of::<Option<EdgeQueryMetadataCursor>>(),0,0,1,false)?{return Ok(false)}self.cursor=Some(EdgeQueryMetadataCursor::new(&self.bytes[..self.length]));return Ok(false)}
  let cursor=self.cursor.as_mut().unwrap();let cost=cursor.next_cost(&self.bytes[..self.length]).ok_or_else(||invalid("invalid expected edge extent"))?;
  if cost==0{let cost=cursor.view_cost(&self.bytes[..self.length]).ok_or_else(||invalid("invalid expected edge completion"))?;if !paid(cx,size_of::<bool>()+size_of::<Option<(usize,usize)>>(),0,0,cost.max(1) as u64,false)?{return Ok(false)}cursor.view(&self.bytes[..self.length]).ok_or_else(||invalid("invalid expected edge value"))?;self.input=None;self.ready=true;return Ok(true)}
  if !paid(cx,size_of::<EdgeQueryMetadataCursor>(),0,0,cost.max(1) as u64,false)?{return Ok(false)}cursor.advance(&self.bytes[..self.length]).ok_or_else(||invalid("invalid expected edge field"))?;Ok(false)
 }
 /// 📖️ Lends the immutable expected fields only after funded revalidation.
 pub fn view<'a>(&'a self,cx:&mut StepContext<'_>)->Result<Option<EdgeQueryMetadataRef<'a>>,OriginalTurnFailure>{self.validate(cx)?;if self.closing||self.closed||!self.ready||cx.is_cancelled(){return Ok(None)}let cursor=self.cursor.as_ref().ok_or_else(||invalid("expected edge cursor is absent"))?;let cost=cursor.view_cost(&self.bytes[..self.length]).ok_or_else(||invalid("expected edge owner changed"))?;if !paid(cx,size_of::<EdgeQueryMetadataRef<'_>>(),0,0,cost.max(1) as u64,false)?{return Ok(None)}Ok(Some(cursor.view(&self.bytes[..self.length]).ok_or_else(||invalid("expected edge is invalid"))?))}
 /// ♻️ Returns the inline bytes and cursor under their original Source.
 pub fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.validate(cx)?;if self.closed{return Ok(true)}if !self.closing{if !paid(cx,size_of::<bool>(),0,0,1,true)?{return Ok(false)}self.closing=true;return Ok(false)}if self.cursor.is_some(){if !paid(cx,size_of::<Option<EdgeQueryMetadataCursor>>(),0,0,1,true)?{return Ok(false)}self.cursor=None;return Ok(false)}if self.filled>0{let count=self.filled.min(64);if !paid(cx,count+size_of::<usize>(),0,0,1,true)?{return Ok(false)}self.bytes[self.filled-count..self.filled].fill(0);self.filled-=count;return Ok(false)}if !paid(cx,size_of::<Option<(usize,usize)>>() + 2*size_of::<bool>(),0,0,1,true)?{return Ok(false)}self.input=None;self.ready=false;self.closed=true;Ok(true)}
 /// 📏️ Quotes the next close step.
 pub fn retirement_demands(&self)->RetirementDemand{let copy=if self.closed{0}else if !self.closing{size_of::<bool>()}else if self.cursor.is_some(){size_of::<Option<EdgeQueryMetadataCursor>>()}else if self.filled>0{self.filled.min(64)+size_of::<usize>()}else{size_of::<Option<(usize,usize)>>() + 2*size_of::<bool>()};RetirementDemand{copy_bytes:copy,depth:usize::from(!self.closed),..Default::default()}}
 pub fn terminal_is_empty(&self)->bool{self.closed&&self.filled==0&&self.cursor.is_none()}
}
impl Drop for LayoutEdgeExpected{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"expected edge requires paid close")}}

#[cfg(test)]
mod tests{
 use super::*;use semio_framework_job::{OriginalJobFixtureCaller,OperationId,Generation};use semio_framework_value::RetainedCloneGrant;use semio_plugin_guest_contract::edge_query_metadata::{EdgeQueryMetadataFrame,EdgeQueryMetadataRef};
 fn clock()->Option<u64>{Some(1)}
 #[test]
 fn expected_edge_survives_input_retirement_and_closes_under_source(){
  let value=EdgeQueryMetadataRef{parent:"parent",owner:"",slot:"pages",entry:"page",child:"child",artifact:"drawing",kind:"s.draw.drawing",standard:"1",subset:"*",operation:"operation",pack_sha256:&[1;32],spr_sha256:&[2;32],generation:0,entry_index:0};let frame=EdgeQueryMetadataFrame::new(&value).unwrap();let input=frame.as_bytes().to_vec();
  let grant=RetainedCloneGrant{maximum_items:20000,maximum_copy_bytes:2000000,maximum_capacity_bytes:2000000,maximum_release_bytes:2000000,maximum_depth:64};let mut caller=OriginalJobFixtureCaller::admit(OperationId(1301),Generation(1),grant,clock,100000,1000000);let mut foreign=OriginalJobFixtureCaller::admit(OperationId(1302),Generation(1),grant,clock,100000,1000000);let mut epoch=1;let mut owner=None;
  assert!(caller.turn(grant,|cx|{cx.bind_original_source_epoch(epoch)?;LayoutEdgeExpected::admit(&input,&mut owner,cx)}).unwrap());assert!(foreign.turn(grant,|cx|{cx.bind_original_source_epoch(epoch)?;owner.as_mut().unwrap().advance(&input,cx)}).is_err());
  let mut ready=false;for _ in 0..4096{epoch+=1;if caller.turn(grant,|cx|{cx.bind_original_source_epoch(epoch)?;owner.as_mut().unwrap().advance(&input,cx)}).unwrap(){ready=true;break}}assert!(ready);drop(input);drop(frame);
  epoch+=1;caller.turn(grant,|cx|{cx.bind_original_source_epoch(epoch)?;assert_eq!(owner.as_ref().unwrap().view(cx)?.unwrap(),value);Ok(())}).unwrap();caller.cancel().cancel_now();
  for _ in 0..4096{epoch+=1;if caller.turn(grant,|cx|{cx.bind_original_source_epoch(epoch)?;owner.as_mut().unwrap().close_step(cx)}).unwrap(){break}}assert!(owner.as_ref().unwrap().terminal_is_empty());
  epoch+=1;caller.turn(grant,|cx|{cx.bind_original_source_epoch(epoch)?;cx.consume_retained(RetainedCloneProgress{copied_items:1,released_bytes:size_of::<LayoutEdgeExpected>(),..Default::default()})?;cx.consume_fuel(1);drop(owner.take());Ok(())}).unwrap();caller.retire(grant);foreign.retire(grant);
 }
}
