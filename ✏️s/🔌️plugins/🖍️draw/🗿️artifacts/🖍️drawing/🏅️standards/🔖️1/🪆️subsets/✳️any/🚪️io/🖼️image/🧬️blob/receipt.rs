//! 📮️ Receives the original correlated host page result under its mounted source.
use semio_plugin::{__job::{OriginalTurnFailure,StepContext,InteractiveJobCloseStep,close_original_retained_effect_step,close_original_effect_step},__value::{RetainedCloneProgress,RetainedCloneStep,RetainedWorkPoll,RetainedWorkOutcome,OriginalRetirementFailure,RetirementDemand,ValueError,retained_clone::RetainedCloneClose},reserved_blob_pages::{ReservedBlobPageExchange,SharedRequestReceiver,exchange::PageScope,guard::VerifiedDispatch}};

pub struct NativePageReceipt{scope:PageScope,receiver:Option<SharedRequestReceiver>,reply:Option<Vec<u8>>,retirement:RetainedCloneClose}
impl NativePageReceipt{
 pub fn new(scope:PageScope)->Self{Self{scope,receiver:None,reply:None,retirement:Default::default()}}
 pub fn advance(&mut self,port:&ReservedBlobPageExchange,dispatch:&VerifiedDispatch,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.reply.is_some(){return Ok(true)}
  if self.receiver.is_none(){
   let grant=cx.retained_grant();
   if cx.should_yield()||cx.fuel_remaining()==0{return Ok(false)}
   let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|port.take_receiver(self.scope,&mut self.receiver,dispatch,effect).result)? else{return Ok(false)};
   cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));
   let progress=result.map_err(|error|OriginalTurnFailure::debit_original(error,cx))?;cx.consume_retained(progress)?;
   return Ok(false)
  }
  let receiver=self.receiver.as_mut().unwrap();
  match receiver.take_original(cx)?{
   Some(Ok(reply))=>{self.reply=Some(reply);Ok(true)},
   Some(Err(fault))=>Err(fault.into()),
   None if receiver.is_disconnected()=>Err(ValueError::invariant("blob page host disconnected without a receipt").into()),
   None=>Ok(false),
  }
 }
 pub fn reply(&self)->Option<&[u8]>{self.reply.as_deref()}
 pub fn receiver(&mut self)->Option<&mut SharedRequestReceiver>{self.receiver.as_mut()}
 pub fn scope(&self)->PageScope{self.scope}
 pub fn finish(&mut self,port:&ReservedBlobPageExchange,dispatch:&VerifiedDispatch,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let reply=self.reply.as_deref().ok_or_else(||ValueError::invariant("blob page receipt is absent"))?;
  let grant=cx.retained_grant();if cx.should_yield()||cx.fuel_remaining()==0{return Ok(false)}
  let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|port.finish(self.scope,reply,dispatch,effect).result)? else{return Ok(false)};
  cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));let progress=result.map_err(|error|OriginalTurnFailure::debit_original(error,cx))?;cx.consume_retained(progress)?;
  Ok(progress.copied_items!=0)
 }
 pub fn abandon(&mut self,port:&ReservedBlobPageExchange,dispatch:&VerifiedDispatch,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.receiver.is_none()||!self.receiver_is_empty(){return Err(ValueError::invariant("close the original page receiver before abandonment").into())}
  let grant=cx.retained_grant();if cx.retirement_should_yield()||cx.fuel_remaining()==0{return Ok(false)}
  let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|port.abandon_awaiting(self.scope,dispatch,effect).result)? else{return Ok(false)};
  cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));let progress=result.map_err(|error|OriginalTurnFailure::debit_original(error,cx))?;cx.consume_retained(progress)?;
  Ok(progress.copied_items!=0)
 }
 pub fn close_receiver(&mut self,cx:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{
  let Some(receiver)=self.receiver.as_mut() else{return Ok(InteractiveJobCloseStep::Complete{progress:Default::default()})};
  if receiver.terminal_is_empty(){return Ok(InteractiveJobCloseStep::Complete{progress:Default::default()})}
  let demand=receiver.close_demands(cx.retained_grant().maximum_copy_bytes)?;
  close_original_retained_effect_step(cx,demand,|effect|receiver.close_step(effect))
 }
 pub fn receiver_is_empty(&self)->bool{self.receiver.as_ref().is_none_or(SharedRequestReceiver::terminal_is_empty)}
 pub fn receiver_is_pending(&self)->bool{self.receiver.as_ref().is_some_and(SharedRequestReceiver::is_pending)}
 pub fn cancel_demand(&self)->RetirementDemand{RetirementDemand{copy_bytes:std::mem::size_of::<Option<semio_framework_value::retained_clone::OriginalSourceTurnIssuerIdentity>>().max(std::mem::size_of::<Option<semio_plugin::reserved_blob_pages::exchange::Cancel<semio_plugin::reserved_blob_pages::RequestCancellationIdentity>>>()),depth:1,..Default::default()}}
 pub fn request_cancel(&self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  let receiver=self.receiver.as_ref().ok_or_else(||ValueError::invariant("cancelled page receiver is absent"))?;if !receiver.is_pending(){return Ok(true)}let demand=self.cancel_demand();let grant=cx.retained_grant();
  if cx.retirement_should_yield()||cx.fuel_remaining()==0||!semio_framework_value::retained_clone::retained_clone_grant_admits(grant,demand){return Ok(false)}
  let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|receiver.request_cancel(effect))? else{return Ok(false)};cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));let step=result.map_err(|error|OriginalTurnFailure::debit_original(error,cx))?;cx.consume_retained(step.progress())?;Ok(matches!(step,semio_framework_value::RetainedCloneStep::Complete(_)))
 }
 pub fn mark_cancel(&self,port:&ReservedBlobPageExchange,dispatch:&VerifiedDispatch,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{
  let receiver=self.receiver.as_ref().ok_or_else(||ValueError::invariant("cancelled page receiver is absent"))?;
  if receiver.cancellation_requested()!=Some(true){return Ok(())}
  let grant=cx.retained_grant();if cx.retirement_should_yield()||cx.fuel_remaining()==0{return Ok(())}
  let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|receiver.cancellation_identity(effect))? else{return Ok(())};
  cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));let Some((identity,progress))=result.map_err(|error|OriginalTurnFailure::debit_original(error,cx))? else{return Ok(())};cx.consume_retained(progress)?;
  let grant=cx.retained_grant();let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|port.mark_cancel(self.scope,identity,dispatch,effect).result)? else{return Ok(())};
  cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));let progress=result.map_err(|error|OriginalTurnFailure::debit_original(error,cx))?;cx.consume_retained(progress)?;Ok(())
 }
 pub fn cancellation_requested(&self)->Option<bool>{self.receiver.as_ref()?.cancellation_requested()}
 pub fn receiver_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{self.receiver.as_ref().map_or(Ok(Default::default()),|receiver|receiver.close_demands(body))}
 pub fn reply_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{self.retirement.next_owner_demands::<Vec<u8>>(self.reply.is_some(),&None,body)}
 pub fn has_receiver(&self)->bool{self.receiver.is_some()}
 pub fn take_receiver_for_close(&mut self,port:&ReservedBlobPageExchange,dispatch:&VerifiedDispatch,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.receiver.is_some(){return Ok(true)}let grant=cx.retained_grant();if cx.retirement_should_yield()||cx.fuel_remaining()==0{return Ok(false)}
  let Some((result,performed))=cx.with_original_source_effect(grant,|_,effect|port.take_receiver(self.scope,&mut self.receiver,dispatch,effect).result)? else{return Ok(false)};
  cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));let progress=result.map_err(|error|OriginalTurnFailure::debit_original(error,cx))?;cx.consume_retained(progress)?;Ok(self.receiver.is_some())
 }
 pub fn close_reply(&mut self,cx:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{
  let body=cx.retained_grant().maximum_copy_bytes;let demand=self.retirement.next_owner_demands::<Vec<u8>>(self.reply.is_some(),&None,body)?;
  close_original_effect_step(cx,demand,|effect|if self.retirement.is_empty(){let turn=self.retirement.begin_granted(&mut self.reply,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{work:turn.work,result:turn.result.map(|step|step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(OriginalRetirementFailure::from)})}else{self.retirement.step_granted(body,effect)})
 }
 pub fn terminal_is_empty(&self)->bool{self.receiver_is_empty()&&self.reply.is_none()&&self.retirement.is_empty()}
}
impl Drop for NativePageReceipt{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"native page receipt requires funded close")}}
