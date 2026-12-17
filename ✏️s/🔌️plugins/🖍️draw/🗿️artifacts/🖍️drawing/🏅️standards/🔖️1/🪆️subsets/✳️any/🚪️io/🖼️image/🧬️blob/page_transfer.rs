//! 📤️ Sends one completed Draw page and receives the original correlated host reply.
use std::sync::Arc;
use semio_plugin::{__job::{OriginalTurnFailure,StepContext},__value::{RetainedCloneProgress,RetirementDemand,ValueError,retained_clone::retained_clone_grant_admits},reserved_blob_pages::{ReservedBlobPageExchange,exchange::{PageRequest,PageScope},guard::SourceGuard}};
use super::{blob_owner::DrawReservedBlobOwner,receipt::NativePageReceipt};

pub struct PageTransfer{scope:PageScope,request:Option<PageRequest>,receipt:NativePageReceipt}
impl PageTransfer{
 pub fn new(scope:PageScope)->Self{Self{scope,request:None,receipt:NativePageReceipt::new(scope)}}
 pub fn advance(&mut self,owner:&mut DrawReservedBlobOwner<Arc<ReservedBlobPageExchange>>,guard:&SourceGuard,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let dispatch=guard.verify_parent(cx)?;
  if owner.closing{return Err(ValueError::invariant("page transfer is closing").into())}
  if owner.cursor.as_ref().is_none_or(|c|c.digest()!=Some(self.scope.digest)||c.index()!=self.scope.index)||!owner.copy.as_ref().is_some_and(|c|c.complete()){return Err(ValueError::invariant("page transfer lost its completed source").into())}
  if owner.host_page.is_some()&&self.request.is_none(){
   let grant=cx.retained_grant();let demand=RetirementDemand{copy_bytes:std::mem::size_of::<PageRequest>(),depth:1,..Default::default()};
   if cx.should_yield()||cx.fuel_remaining()==0||!retained_clone_grant_admits(grant,demand){return Ok(false)}
   let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|{
    if !dispatch.permits(effect){return Err(ValueError::invariant("page request source changed"))}
    if effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(RetainedCloneProgress::default())}
    let bytes=owner.host_page.take().ok_or_else(||ValueError::invariant("page transfer has no owned host bytes"))?;
    self.request=Some(PageRequest{scope:self.scope,bytes});Ok(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})
   })? else{return Ok(false)};
   cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));let progress=result.map_err(|error|OriginalTurnFailure::debit_original(error,cx))?;cx.consume_retained(progress)?;return Ok(false)
  }
  if self.request.is_some(){
   let grant=cx.retained_grant();if cx.should_yield()||cx.fuel_remaining()==0{return Ok(false)}
   let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|owner.port.as_ref().expect("page port").submit(&mut self.request,&dispatch,effect).result)? else{return Ok(false)};
   cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));let progress=result.map_err(|error|OriginalTurnFailure::debit_original(error,cx))?;cx.consume_retained(progress)?;
   return Ok(false)
  }
  self.receipt.advance(owner.port.as_ref().expect("page port"),&dispatch,cx)
 }
 pub fn receipt(&mut self)->&mut NativePageReceipt{&mut self.receipt}
 pub fn receipt_ref(&self)->&NativePageReceipt{&self.receipt}
 pub fn has_request(&self)->bool{self.request.is_some()}
 pub fn acknowledge(&mut self,owner:&mut DrawReservedBlobOwner<Arc<ReservedBlobPageExchange>>,guard:&SourceGuard,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let dispatch=guard.verify_parent(cx)?;let reply=self.receipt.reply().ok_or_else(||ValueError::invariant("page receipt is absent"))?;
  let cursor=owner.cursor.as_mut().ok_or_else(||ValueError::invariant("page cursor is absent"))?;
  if cursor.confirmed().is_none(){
   let grant=cx.retained_grant();if cx.should_yield()||cx.fuel_remaining()==0{return Ok(false)}
   let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|cursor.acknowledge(reply,&dispatch,effect).result)? else{return Ok(false)};
   cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));let progress=result.map_err(|error|OriginalTurnFailure::debit_original(error,cx))?;cx.consume_retained(progress)?;return Ok(false)
  }
  if owner.port.as_ref().expect("page port").terminal_is_empty(){return Ok(true)}
  self.receipt.finish(owner.port.as_ref().expect("page port"),&dispatch,cx)
 }
 pub fn reclaim_queued(&mut self,port:&ReservedBlobPageExchange,guard:&SourceGuard,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.request.is_some(){return Ok(true)}let dispatch=guard.verify_parent(cx)?;let grant=cx.retained_grant();
  if cx.retirement_should_yield()||cx.fuel_remaining()==0{return Ok(false)}
  let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|port.reclaim_queued(self.scope,&mut self.request,&dispatch,effect).result)? else{return Ok(false)};
  cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));let progress=result.map_err(|error|OriginalTurnFailure::debit_original(error,cx))?;cx.consume_retained(progress)?;Ok(self.request.is_some())
 }
 pub fn take_reclaimed(&mut self,output:&mut Option<Vec<u8>>,guard:&SourceGuard,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if output.is_some(){return Err(ValueError::invariant("reclaimed page receiver occupied").into())}if self.request.is_none(){return Ok(false)}
  let dispatch=guard.verify_parent(cx)?;let grant=cx.retained_grant();let demand=RetirementDemand{copy_bytes:std::mem::size_of::<PageRequest>(),depth:1,..Default::default()};
  if cx.retirement_should_yield()||cx.fuel_remaining()==0||!retained_clone_grant_admits(grant,demand){return Ok(false)}
  let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|{
   if !dispatch.permits(effect){return Err(ValueError::invariant("reclaimed page source changed"))}if effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(RetainedCloneProgress::default())}
   *output=Some(self.request.take().ok_or_else(||ValueError::invariant("reclaimed page disappeared"))?.bytes);Ok(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})
  })? else{return Ok(false)};
  cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));let progress=result.map_err(|error|OriginalTurnFailure::debit_original(error,cx))?;cx.consume_retained(progress)?;Ok(output.is_some())
 }
}
