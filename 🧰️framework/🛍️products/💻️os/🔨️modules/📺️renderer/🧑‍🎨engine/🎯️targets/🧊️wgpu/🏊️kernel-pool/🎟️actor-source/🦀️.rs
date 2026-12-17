//! 🎟️ Owns one real Host Source through actor admission, checkout and funded closure.
use semio_framework::kernel::Budget;
use semio_framework_actor::{ActorId,RetainedTurnInput,RetainedTurnReceipt};
use semio_framework_job::OriginalTurnFailure;
use semio_plugin_host::{GuestRelayAdmissionFailure,GuestRelayWakeDriver};

/// ⚠️ Retains the actual Host failure rather than replacing it with a synthetic receipt.
pub enum NativeActorSourceError{Admission(GuestRelayAdmissionFailure),Turn(OriginalTurnFailure),Kernel(semio_framework_actor::KernelError),State(&'static str)}

/// 📨 Keeps the original shard result until both owners have accepted its actual receipt.
enum PendingActorReturn{Raw{raw:semio_framework_actor::OriginalActorGuestReturn,continuation:bool,settled:bool,failed:bool},Completed{result:semio_framework_actor::TurnResult,now:u64,settled:bool,failed:bool}}
/// 📬 Returns the actual completed result after its two owners have accepted it.
pub enum NativeActorAccepted{Raw(RetainedTurnReceipt),Completed(semio_framework_actor::TurnResult)}

/// 🏦 A driver and its exact checkout stay together until actor retirement and paid Source close.
pub struct NativeActorSource{driver:GuestRelayWakeDriver,ready:bool,checkout:Option<RetainedTurnInput>,returned:Option<RetainedTurnReceipt>,pending:Option<PendingActorReturn>,actor:Option<ActorId>,closed:bool}
impl NativeActorSource{
 pub fn new(driver:GuestRelayWakeDriver)->Self{Self{driver,ready:false,checkout:None,returned:None,pending:None,actor:None,closed:false}}
 pub fn admit_step(&mut self)->Result<bool,NativeActorSourceError>{if self.closed||self.checkout.is_some()||self.actor.is_some(){return Err(NativeActorSourceError::State("actor source cannot admit in its current phase"))}if !self.ready{self.ready=self.driver.admit_root_step().map_err(NativeActorSourceError::Admission)?}Ok(self.ready)}
 pub fn checkout_step(&mut self,previous:Option<RetainedTurnReceipt>)->Result<Option<Budget>,NativeActorSourceError>{if !self.ready||self.closed||self.checkout.is_some()||self.pending.is_some()||previous!=self.returned{return Err(NativeActorSourceError::State("actor source cannot issue another checkout without its exact prior return"))}let input=self.driver.begin_actor_turn(previous).map_err(|error|NativeActorSourceError::Turn(error.into()))?;let Some(input)=input else{return Ok(None)};self.checkout=Some(input);self.returned=None;self.driver.actor_budget(input).map(Some).map_err(|error|NativeActorSourceError::Turn(error.into()))}
 pub fn bind_actor(&mut self,actor:ActorId,input:RetainedTurnInput)->Result<(),NativeActorSourceError>{if self.closed||self.actor.is_some()||self.checkout!=Some(input){return Err(NativeActorSourceError::State("actor registration differs from its held Source checkout"))}self.actor=Some(actor);Ok(())}
 pub fn budget(&self)->Result<Budget,NativeActorSourceError>{let input=self.checkout.ok_or(NativeActorSourceError::State("actor Source has no held checkout"))?;self.driver.actor_budget(input).map_err(|error|NativeActorSourceError::Turn(error.into()))}
 pub fn actor(&self)->Option<ActorId>{self.actor}
 pub fn input(&self)->Option<RetainedTurnInput>{self.checkout}
 pub(crate) fn driver_for(&self,actor:ActorId)->Option<&GuestRelayWakeDriver>{(self.actor==Some(actor)).then_some(&self.driver)}
 pub fn return_unpublished(&mut self)->Result<RetainedTurnReceipt,NativeActorSourceError>{if self.actor.is_some(){return Err(NativeActorSourceError::State("registered actor checkout cannot be returned as unpublished"))}let input=self.checkout.ok_or(NativeActorSourceError::State("actor Source has no unpublished checkout"))?;let receipt=self.driver.finish_actor_step(input).map_err(NativeActorSourceError::Turn)?;self.checkout=None;self.returned=Some(receipt);Ok(receipt)}
 fn receive(&mut self,actor:ActorId,receipt:RetainedTurnReceipt)->Result<bool,NativeActorSourceError>{if self.actor!=Some(actor)||self.checkout!=Some(receipt.input){return Err(NativeActorSourceError::State("actor receipt differs from its held Source checkout"))}let returned=self.driver.return_actor_turn(receipt).map_err(NativeActorSourceError::Turn)?;if returned{self.checkout=None;self.returned=Some(receipt)}Ok(returned)}
 /// 📥 Holds one raw actor output before either Source or scheduler can accept it.
 pub fn retain_raw(&mut self,actor:ActorId,raw:semio_framework_actor::OriginalActorGuestReturn,continuation:bool)->Result<(),(NativeActorSourceError,semio_framework_actor::OriginalActorGuestReturn)>{if self.actor!=Some(actor)||self.pending.is_some(){return Err((NativeActorSourceError::State("actor return custody is occupied or belongs to another actor"),raw))}self.pending=Some(PendingActorReturn::Raw{raw,continuation,settled:false,failed:false});Ok(())}
 /// 📦 Holds the actual completed result, including all of its owned effects.
 pub fn retain_completed(&mut self,actor:ActorId,result:semio_framework_actor::TurnResult,now:u64)->Result<(),(NativeActorSourceError,semio_framework_actor::TurnResult)>{if self.actor!=Some(actor)||self.pending.is_some(){return Err((NativeActorSourceError::State("actor return custody is occupied or belongs to another actor"),result))}self.pending=Some(PendingActorReturn::Completed{result,now,settled:false,failed:false});Ok(())}
 /// ⚖️ Settles the original result with the Source and scheduler exactly once each.
 pub async fn reconcile(&mut self,kernel:&mut semio_framework_actor::Kernel)->Result<Option<NativeActorAccepted>,NativeActorSourceError>{
  let actor=self.actor.ok_or(NativeActorSourceError::State("actor return has no registration"))?;let mut pending=self.pending.take().ok_or(NativeActorSourceError::State("actor return custody is empty"))?;
  let (receipt,settled,failed)=match &mut pending{PendingActorReturn::Raw{raw,settled,failed,..}=>{let receipt=match raw.input.return_original(raw.spent,raw.work_units_spent){Ok(receipt)if raw.claimed_remaining.is_none_or(|value|value==receipt.remaining)&&raw.claimed_remaining_fuel.is_none_or(|value|value==receipt.remaining_fuel)=>receipt,_=>{self.pending=Some(pending);return Err(NativeActorSourceError::State("raw actor return does not conserve its original input"))}};(receipt,settled,failed)},PendingActorReturn::Completed{result,settled,failed,..}=>(result.retained_receipt,settled,failed)};
  if *failed{self.pending=Some(pending);return Err(NativeActorSourceError::State("actor return refusal remains held"))}
  if !*settled{match self.receive(actor,receipt){Ok(true)=>*settled=true,Ok(false)=>{self.pending=Some(pending);return Ok(None)},Err(error)=>{*failed=true;self.pending=Some(pending);return Err(error)}}}
  let accepted=match &pending{PendingActorReturn::Raw{raw,continuation,..}=>kernel.receive_original_call(actor,*raw,*continuation).map(|actual|actual==receipt),PendingActorReturn::Completed{result,now,..}=>kernel.complete(actor,result,*now).await.map(|_|true)};
  match accepted{Ok(true)=>{},Ok(false)=>{match &mut pending{PendingActorReturn::Raw{failed,..}|PendingActorReturn::Completed{failed,..}=>*failed=true}self.pending=Some(pending);return Err(NativeActorSourceError::State("scheduler receipt differs from the actual Source receipt"))},Err(error)=>{match &mut pending{PendingActorReturn::Raw{failed,..}|PendingActorReturn::Completed{failed,..}=>*failed=true}self.pending=Some(pending);return Err(NativeActorSourceError::Kernel(error))}}
  Ok(Some(match pending{PendingActorReturn::Raw{..}=>NativeActorAccepted::Raw(receipt),PendingActorReturn::Completed{result,..}=>NativeActorAccepted::Completed(result)}))
 }
 pub fn detach(&mut self,actor:ActorId)->Result<(),NativeActorSourceError>{if self.actor!=Some(actor)||self.checkout.is_some()||self.pending.is_some(){return Err(NativeActorSourceError::State("actor Source still owns a checkout, return or another actor"))}self.actor=None;Ok(())}
 pub fn close_step(&mut self)->Result<bool,NativeActorSourceError>{if self.actor.is_some()||self.checkout.is_some()||self.pending.is_some(){return Err(NativeActorSourceError::State("actor Source cannot close before checkout and registration return"))}if !self.closed{self.closed=self.driver.close_root_step().map_err(NativeActorSourceError::Admission)?}Ok(self.closed)}
}
impl Drop for NativeActorSource{fn drop(&mut self){assert!(std::thread::panicking()||self.closed,"actor Source dropped before funded closure")}}

#[cfg(test)]
mod tests{
 use super::*;
 fn source()->NativeActorSource{
  let mut policy:semio_plugin_host::GuestRelayDriverPolicy=serde_json::from_str(include_str!("../../../../../../🔌️plugin/🖥️host/🔔️wake/📃️policy/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
  let(demand,work)=semio_framework_actor::retained_context::OriginalActorContextSlot::bootstrap_birth_reserve();policy.admission.maximum_copy_bytes=policy.admission.maximum_copy_bytes.max(demand.copy_bytes);policy.admission.maximum_capacity_bytes=policy.admission.maximum_capacity_bytes.max(demand.capacity_bytes);policy.root.turn_fuel=policy.root.turn_fuel.max(work);policy.drive.maximum_items=32;
  NativeActorSource::new(GuestRelayWakeDriver::new(policy,||Some(1000),Box::new(||false)).ok().unwrap())
 }
 fn admit(source:&mut NativeActorSource){for _ in 0..64{if source.admit_step().ok().unwrap(){return}}panic!("Source admission did not finish")}
 fn close(source:&mut NativeActorSource){for _ in 0..64{if source.close_step().ok().unwrap(){return}}panic!("Source close did not finish")}
 #[test]
 fn exact_actor_checkout_survives_transfer_and_funded_close(){
  let law:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();let mut source=source();admit(&mut source);let budget=source.checkout_step(None).ok().flatten().unwrap();let actor=ActorId(7);assert!(source.bind_actor(actor,budget.retained).is_ok());assert_eq!(source.close_step().is_err(),law["closeWhileCheckedOutRefused"].as_bool().unwrap());assert!(source.return_unpublished().is_err());assert!(source.driver_for(ActorId(8)).is_none());
  let receipt=budget.retained.return_original(Default::default(),0).unwrap();assert_eq!(source.receive(ActorId(8),receipt).is_err(),law["wrongActorRefused"].as_bool().unwrap());assert_eq!(source.input(),Some(budget.retained));assert!(source.receive(actor,receipt).ok().unwrap());assert_eq!(source.receive(actor,receipt).is_err(),law["duplicateReturnRefused"].as_bool().unwrap());assert!(source.detach(actor).is_ok());close(&mut source);assert_eq!(source.closed,law["closeAfterReturn"].as_bool().unwrap());
 }
 #[test]
 fn unpublished_checkout_returns_before_paid_close(){let mut source=source();admit(&mut source);let budget=source.checkout_step(None).ok().flatten().unwrap();assert!(source.close_step().is_err());let receipt=source.return_unpublished().ok().unwrap();assert_eq!(receipt.input,budget.retained);assert_eq!(receipt.spent,Default::default());close(&mut source)}
 #[test]
 fn scheduler_transfers_real_source_through_raw_and_completed_receipts(){
  use semio_framework_actor::{ActivationEvent,ActorKind,Backpressure,Envelope,Kernel,Lane,Origin,OriginalActorGuestReturn,OriginalActorTurnLoan,PackageId,Payload,ShardKind,TurnResult,TurnStatus,Usage};
  use semio_framework_actor::retained_context::OriginalActorContextSlot;
  use semio_framework_job::StepBudget;
  semio_framework_async::block_on(async{
   let mut source=source();admit(&mut source);let budget=source.checkout_step(None).ok().flatten().unwrap();let mut kernel=Kernel::new(ShardKind::Native,1,0,1).await;let package=PackageId("source-fixture".into());let loan=OriginalActorTurnLoan{retained_policy:budget.retained_policy,work_fuel:budget.work_fuel,deadline_us:budget.deadline_us};let actor=kernel.activate(package.clone(),1,ActorKind::PluginApp{plugin:package,app_id:"fixture".into(),instance_id:1},Lane::Interactive,None,ActivationEvent::Manual,budget.retained,loan).await;assert!(source.bind_actor(actor,budget.retained).is_ok());
   let event=|seq|Envelope{to:actor,from:Origin::Kernel,lane:Lane::Interactive,seq,deadline_ms:None,coalesce:None,cancel_of:None,payload:Payload::Event{bytes:vec![1]}};assert_ne!(kernel.submit(&event(1)).await,Backpressure::Rejected);let mut guest=OriginalActorContextSlot::empty();let mut previous=None;let mut time=1;
   loop{if let Some(receipt)=previous{assert!(source.checkout_step(Some(receipt)).ok().flatten().is_some())}let issued=kernel.tick(time).await.run.pop().unwrap();assert_eq!(source.input(),Some(issued.retained));let step=StepBudget::new(issued.loan.work_fuel,issued.loan.deadline_us,issued.loan.retained_policy);let call=guest.admit_step(issued.retained,step,||Some(1000));let receipt=call.receipt().unwrap();let ready=call.result.unwrap().ready;let raw=OriginalActorGuestReturn{input:call.input,spent:call.receipt_spent,work_units_spent:call.work_units_spent,claimed_remaining:Some(receipt.remaining),claimed_remaining_fuel:Some(receipt.remaining_fuel)};assert!(source.retain_raw(actor,raw,true).is_ok());assert!(matches!(source.reconcile(&mut kernel).await.ok().flatten(),Some(NativeActorAccepted::Raw(actual)) if actual==receipt));previous=Some(receipt);time+=1;if ready{break}assert!(time<64)}
   assert!(source.checkout_step(previous).ok().flatten().is_some());let issued=kernel.tick(time).await.run.pop().unwrap();assert_eq!(source.input(),Some(issued.retained));let mut recipient=Default::default();let call=guest.dispatch_step(issued.retained,StepBudget::new(issued.loan.work_fuel,issued.loan.deadline_us,issued.loan.retained_policy),&mut recipient,||Some(1000),|cx|{cx.consume_fuel(1);Ok::<(),semio_framework_job::OriginalTurnFailure>(())});assert!(call.result.is_ok());let receipt=call.receipt().unwrap();let result=TurnResult{retained_receipt:receipt,ui_patches:Vec::new(),effects:Vec::new(),command_ingress:Vec::new(),cold_pair_ingress:Default::default(),lifecycle_receipt:None,ui_patch_receipt:None,next_wake:None,status:TurnStatus::Idle,usage:Usage{fuel:0,wall_us:0,memory_bytes:0}};assert!(source.retain_completed(actor,result,time).is_ok());assert!(matches!(source.reconcile(&mut kernel).await.ok().flatten(),Some(NativeActorAccepted::Completed(actual)) if actual.retained_receipt==receipt));previous=Some(receipt);time+=1;assert_ne!(kernel.submit(&event(2)).await,Backpressure::Rejected);
   while !guest.terminal_is_empty(){assert!(source.checkout_step(previous).ok().flatten().is_some());let issued=kernel.tick(time).await.run.pop().unwrap();let call=guest.close_step(issued.retained,StepBudget::new(issued.loan.work_fuel,issued.loan.deadline_us,issued.loan.retained_policy));let receipt=call.receipt().unwrap();assert!(call.result.is_ok());let raw=OriginalActorGuestReturn{input:call.input,spent:call.receipt_spent,work_units_spent:call.work_units_spent,claimed_remaining:Some(receipt.remaining),claimed_remaining_fuel:Some(receipt.remaining_fuel)};assert!(source.retain_raw(actor,raw,!guest.terminal_is_empty()).is_ok());assert!(matches!(source.reconcile(&mut kernel).await.ok().flatten(),Some(NativeActorAccepted::Raw(actual)) if actual==receipt));previous=Some(receipt);time+=1;assert!(time<128)}
   assert!(kernel.deactivate(actor).await.unwrap().contains(&actor));assert!(source.detach(actor).is_ok());close(&mut source);
  });
 }

}
