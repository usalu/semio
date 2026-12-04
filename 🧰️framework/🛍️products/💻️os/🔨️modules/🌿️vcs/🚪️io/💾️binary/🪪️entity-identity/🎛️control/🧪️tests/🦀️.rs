//! 📥️ Actual additional host input stays beside its original consuming receiving source on cancellation.
use super::*;
use semio_framework_test_fixtures::fixture_text;
use semio_framework_value::{retirement::{controlled::ControlledRetirement,RetireOwned},ErasedSnapshotRetirement,RetainedCloneGrant};
use crate::effect_harness::{bank,paid,Observed};
use semio_framework_value_testing_effect_bank::EffectBank;
fn step_owner<T:RetireOwned>(source:&mut EffectBank,owner:&mut ControlledRetirement<T>,body:usize,grant:RetainedCloneGrant)->Observed{paid(source,grant,|e,r,recover|if recover{owner.recover_step_into(body,e,r)}else{owner.step_into(body,e,r)})}
#[test]
fn original_host_scope_splits_readonly_measurement_from_the_same_unique_native_control(){
 let fixture:serde_json::Value=serde_json::from_str(fixture_text!("../../../../🚪️io/💾️binary/🪪️entity-identity/🎛️control/🧪️tests/🧫️fixtures/📥️input/🔣️.json")).unwrap();let case=&fixture["checkpointProjection"];let mut observer=|_:NativeEncodeProgress|true;let mut identity=EntityIdentityAuthority::new(case["originalMaximumBytes"].as_u64().unwrap()as usize,&mut observer).unwrap();let mut receiver=OriginalOperationReceiver::new(&mut identity);receiver.begin().unwrap();
 let(result,allocated,released)=crate::test_allocation::observe_backing(||receiver.with_host_io(|scope|{scope.control().charge(case["hostCharge"].as_u64().unwrap()as usize)?;let original=scope.control()as*mut NativeEncodeControl<'_>;scope.with_projected_host_charge(case["proposedCharge"].as_u64().unwrap()as usize,|view,control|{assert_eq!(view.retirement,case["projectedRetirement"].as_u64().unwrap()as usize);assert_eq!(control as*mut NativeEncodeControl<'_>,original);control.charge(case["splitAdditionalCharge"].as_u64().unwrap()as usize)?;Err::<(),_>(ValueError::literal(ValueRefusalKind::InvalidValue,"same original projection write refused after actual admission"))})}));assert_eq!(result.unwrap_err().kind,ValueRefusalKind::InvalidValue);assert_eq!((allocated,released),(0,0));let receipt=receiver.pause();let actual=case["actualRetirement"].as_u64().unwrap()as usize+case["splitAdditionalCharge"].as_u64().unwrap()as usize;assert_eq!(receipt.received_retirement,actual);assert_eq!(receipt.source_owned(),Some(actual));let mut receiver=OriginalOperationReceiver::resume(receipt,&mut identity).unwrap();receiver.finish(0).unwrap();receiver.ensure_finished().unwrap();
}
#[test]
fn original_host_scope_projects_borrowed_framing_and_settles_only_actual_charge(){
 let fixture:serde_json::Value=serde_json::from_str(fixture_text!("../../../../🚪️io/💾️binary/🪪️entity-identity/🎛️control/🧪️tests/🧫️fixtures/📥️input/🔣️.json")).unwrap();let case=&fixture["checkpointProjection"];let mut observer=|_:NativeEncodeProgress|true;let mut identity=EntityIdentityAuthority::new(case["originalMaximumBytes"].as_u64().unwrap()as usize,&mut observer).unwrap();let mut receiver=OriginalOperationReceiver::new(&mut identity);receiver.begin().unwrap();
 let result:Result<(),ValueError>=receiver.with_host_io(|scope|{scope.control().charge(case["hostCharge"].as_u64().unwrap()as usize)?;let(view,allocated,released)=crate::test_allocation::observe_backing(||scope.project_host_charge(case["proposedCharge"].as_u64().unwrap()as usize));assert_eq!((allocated,released),(0,0));let scalar=serde_json::to_value(view.unwrap()).unwrap();assert_eq!(scalar["received_retirement"],case["projectedRetirement"]);Err(ValueError::literal(ValueRefusalKind::InvalidValue,"actual host scope refused after admission"))});assert_eq!(result.unwrap_err().kind,ValueRefusalKind::InvalidValue);let receipt=receiver.pause();assert_eq!(receipt.received_retirement,case["actualRetirement"].as_u64().unwrap()as usize);assert_eq!(receipt.source_owned(),Some(case["actualRetirement"].as_u64().unwrap()as usize));let mut receiver=OriginalOperationReceiver::resume(receipt,&mut identity).unwrap();receiver.finish(0).unwrap();receiver.ensure_finished().unwrap();
}
#[test]
fn original_operation_receiving_input_retains_partial_backing_and_same_source_receipt(){
 let fixture:serde_json::Value=serde_json::from_str(fixture_text!("../../../../🚪️io/💾️binary/🪪️entity-identity/🎛️control/🧪️tests/🧫️fixtures/📥️input/🔣️.json")).unwrap();let cancelled=std::cell::Cell::new(false);let mut observer=|_:NativeEncodeProgress|!cancelled.get();let mut identity=EntityIdentityAuthority::new(fixture["maximum"].as_u64().unwrap()as usize,&mut observer).unwrap();let mut receiver=OriginalOperationReceiver::new(&mut identity);assert_eq!(receiver.begin().unwrap(),64);let mut partial=None;
 let (denied,births,releases)=crate::test_allocation::observe_backing(||receiver.encode_input(|control|{let mut bytes=control.allocate_vec::<u8>(4)?;bytes.extend_from_slice(b"ab");partial=Some(bytes);cancelled.set(true);control.checkpoint()}));assert_eq!(denied.unwrap_err().kind,ValueRefusalKind::Canceled);assert_eq!(births,4);assert_eq!(releases,0);assert_eq!(partial.as_ref().unwrap().as_slice(),b"ab");cancelled.set(false);receiver.finish(0).unwrap();let receipt=receiver.pause();assert_eq!(receipt.received_input,4);assert_eq!(receipt.source_owned(),Some(4));let mut receiver=OriginalOperationReceiver::resume(receipt,&mut identity).unwrap();receiver.continue_receiving_phase().unwrap();let (next,births,releases)=crate::test_allocation::observe_backing(||receiver.encode_input(|control|{let mut bytes=control.allocate_vec::<u8>(3)?;bytes.extend_from_slice(b"new");Ok(bytes)}));assert_eq!(births,3);assert_eq!(releases,0);let next=next.unwrap();receiver.finish(0).unwrap();let receipt=receiver.pause();assert_eq!(receipt.received_input,fixture["receivedInput"].as_u64().unwrap()as usize);assert_eq!(receipt.received_output,0);assert_eq!(receipt.source_owned(),Some(fixture["sourceOwned"].as_u64().unwrap()as usize));assert_eq!(identity.encode(|control|Ok::<_,ValueError>(control.owned_bytes())).unwrap(),7);drop(identity.pause().unwrap());
 let mut source=bank();for bytes in [partial.take().unwrap(),next]{let mut owner=ControlledRetirement::new(bytes).unwrap_or_else(|_|panic!("authored Vec input retirement failed"));let mut policy=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:64,maximum_capacity_bytes:4096,maximum_release_bytes:0,maximum_depth:32};let denied_release=step_owner(&mut source,&mut owner,64,policy).heap.1;assert_eq!(denied_release,0);policy.maximum_release_bytes=4096;while !owner.terminal_is_empty(){let step=step_owner(&mut source,&mut owner,64,policy);assert!(step.progress.fits(policy));assert_eq!(step.heap.0,step.progress.retained_capacity_bytes);assert_eq!(step.heap.1,step.progress.released_bytes);}let (_,_,terminal_release)=crate::test_allocation::observe_backing(||drop(owner));assert_eq!(terminal_release,0);}
}

/// ♻️ A cold owner retires in one release item with no frame; a warm owner births a retirement frame whose capacity lands in `received_retirement` beside the untouched input ledger.
fn retirement_frame_law<T:RetireOwned>(make:impl FnOnce(&mut NativeEncodeControl<'_>)->Result<T,ValueError>,warm:bool){
 let fixture:serde_json::Value=serde_json::from_str(fixture_text!("../../../../🚪️io/💾️binary/🪪️entity-identity/🎛️control/🧪️tests/🧫️fixtures/♻️host/🔣️.json")).unwrap();let mut observer=|_:NativeEncodeProgress|true;let mut identity=EntityIdentityAuthority::new(fixture["maximum"].as_u64().unwrap()as usize,&mut observer).unwrap();let mut receiver=OriginalOperationReceiver::new(&mut identity);receiver.begin().unwrap();let(bytes,input)=receiver.encode_input(|control|{let before=control.owned_bytes();let value=make(control)?;Ok((value,control.owned_bytes()-before))}).unwrap();receiver.finish(0).unwrap();let mut owner=ControlledRetirement::new(bytes).unwrap_or_else(|_|panic!("authored host backing retirement failed"));let mut source=bank();let denied=RetainedCloneGrant{maximum_items:0,maximum_copy_bytes:0,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:0};let step=step_owner(&mut source,&mut owner,0,denied);assert_eq!(step.progress,Default::default());assert_eq!(step.heap,(0,0));let body=64;let mut capacity=0;let mut released_total=0;
 while !owner.terminal_is_empty(){let quote=owner.next_demand(body).unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:quote.copy_bytes.max(body),maximum_capacity_bytes:quote.capacity_bytes.max(4096),maximum_release_bytes:quote.release_bytes.max(4096),maximum_depth:quote.depth.max(32)};let demand=owner.next_capacity_byte_demand(body).unwrap();let step=receiver.retire_host(|control|{control.charge(demand)?;Ok(step_owner(&mut source,&mut owner,body,grant))}).unwrap();let(progress,allocated,released)=(step.progress,step.heap.0,step.heap.1);assert!(progress.fits(grant));assert_eq!(allocated,progress.retained_capacity_bytes);assert_eq!(released,progress.released_bytes);assert_eq!(demand,allocated);capacity+=allocated;released_total+=released;let receipt=receiver.pause();assert_eq!(receipt.received_input,input);assert_eq!(receipt.received_output,0);assert_eq!(receipt.received_retirement,capacity);assert_eq!(receipt.source_owned(),Some(input+capacity));assert!(receipt.finished);receiver=OriginalOperationReceiver::resume(receipt,&mut identity).unwrap();}
 assert_eq!(capacity>0,warm,"only a warm owner births a retirement frame");assert!(released_total>=input);receiver.ensure_finished().unwrap();let receipt=receiver.pause();let canonical=serde_json::to_value(&receipt).unwrap();assert_eq!(canonical["received_retirement"].as_u64(),Some(capacity as u64));let (_,_,released)=crate::test_allocation::observe_backing(||drop(owner));assert_eq!(released,0);assert_eq!(identity.encode(|control|Ok::<_,ValueError>(control.owned_bytes())).unwrap(),input+capacity);
}
#[test]
fn original_operation_receiving_input_retirement_frame_preserves_distinct_source_ledger(){
 retirement_frame_law(|control|{let mut bytes=control.allocate_vec::<u8>(8)?;bytes.extend_from_slice(b"snapshot");Ok(bytes)},false);
}
#[test]
fn original_operation_receiving_warm_input_charges_its_retirement_frame_beside_the_distinct_source_ledger(){
 retirement_frame_law(|control|{let mut rows=control.allocate_vec::<String>(40)?;for _ in 0..40{rows.push(String::new())}Ok(rows)},true);
}
#[test]
fn original_checkpoint_projection_is_measurement_only_and_refusal_settles_actual_ledger(){
 let fixture:serde_json::Value=serde_json::from_str(fixture_text!("../../../../🚪️io/💾️binary/🪪️entity-identity/🎛️control/🧪️tests/🧫️fixtures/📥️input/🔣️.json")).unwrap();let case=&fixture["checkpointProjection"];
 let mut original_observer=|_:NativeEncodeProgress|true;let mut identity=EntityIdentityAuthority::new(case["originalMaximumBytes"].as_u64().unwrap()as usize,&mut original_observer).unwrap();let mut receiver=OriginalOperationReceiver::new(&mut identity);receiver.begin().unwrap();
 let result:Result<(),ValueError>=receiver.retire_host(|control|{control.charge(case["hostCharge"].as_u64().unwrap()as usize)?;Err(ValueError::literal(ValueRefusalKind::InvalidValue,"actual refused checkpoint stage"))});assert_eq!(result.unwrap_err().kind,ValueRefusalKind::InvalidValue);
 let receipt=receiver.pause();let(view,allocated,released)=crate::test_allocation::observe_backing(||receipt.project_retirement_charge(case["proposedCharge"].as_u64().unwrap()as usize));let view=view.unwrap();assert_eq!((allocated,released),(0,0));let scalar=serde_json::to_value(&view).unwrap();assert_eq!(scalar["received_retirement"],case["projectedRetirement"]);assert!(serde_json::from_value::<OriginalOperationReceipt>(scalar).is_err());assert_eq!(receipt.received_retirement,case["actualRetirement"].as_u64().unwrap()as usize);assert_eq!(receipt.source_owned(),Some(case["actualRetirement"].as_u64().unwrap()as usize));let scalar=serde_json::to_value(&receipt).unwrap();assert_eq!(scalar["received_retirement"],case["actualRetirement"]);let mut receiver=OriginalOperationReceiver::resume(receipt,&mut identity).unwrap();receiver.finish(0).unwrap();let receipt=receiver.pause();assert!(receipt.finished);assert_eq!(identity.encode(|control|Ok::<_,ValueError>(control.owned_bytes())).unwrap(),case["actualRetirement"].as_u64().unwrap()as usize);
}


/// 🧪️ Forwarded authoring retains its allocation Source while an explicitly supplied Work lender funds an encoder action.
#[test]
fn forwarded_identity_uses_only_its_explicit_original_work_lender() {
 use semio_framework_value::native_decoding::{NativeAllocationAuthority,NativeAllocationAuthorityPort,NativeAllocationReply,NativeAllocationReplyComplete};
 use semio_framework_value::native_encoding::{NativeAllocationEvent,OriginalWorkAuthority,OriginalWorkRecipient,OriginalWorkQuote,OriginalWorkQuoteComplete,OriginalWorkPartialCheck,OriginalWorkPartialCheckComplete,OriginalSourceTurnIdentity};
 use std::sync::{Arc,atomic::{AtomicUsize,Ordering}};
 struct Allocation;
 impl NativeAllocationAuthorityPort for Allocation {
  type Context<'a,'b> = () where 'b: 'a;
  fn validate_context<'a,'b>(&self,_:&())->Result<(),ValueError> where 'b:'a { Ok(()) }
  fn source_turn<'a,'b>(&self,_:&())->Option<OriginalSourceTurnIdentity> where 'b:'a { None }
  fn receive<'r,'a,'b>(&mut self,_:&mut (),_:NativeAllocationEvent,reply:NativeAllocationReply<'r>)->Result<NativeAllocationReplyComplete<'r>,ValueError> where 'b:'a { Ok(reply.complete(Ok(()))) }
  fn recover<'r,'a,'b>(&mut self,_:&mut (),_:NativeAllocationEvent,reply:NativeAllocationReply<'r>)->Result<NativeAllocationReplyComplete<'r>,ValueError> where 'b:'a { Ok(reply.pending()) }
 }
 struct Work;
 impl OriginalWorkRecipient for Work {
  type Context<'a,'b> = () where 'b: 'a;
  fn validate_context<'a,'b>(&self,_:&())->Result<(),ValueError> where 'b:'a { Ok(()) }
  fn source_turn<'a,'b>(&self,_:&())->Option<OriginalSourceTurnIdentity> where 'b:'a { None }
  fn admits<'r,'a,'b>(&mut self,_:&mut (),quote:OriginalWorkQuote<'r>,observed:u64,additional:u64)->OriginalWorkQuoteComplete<'r> where 'b:'a { quote.complete(Ok(observed.checked_add(additional).is_some())) }
  fn settle_partial<'r,'a,'b>(&mut self,_:&mut (),check:OriginalWorkPartialCheck<'r>)->OriginalWorkPartialCheckComplete<'r> where 'b:'a { check.complete(Ok(())) }
  fn recover_partial<'r,'a,'b>(&mut self,_:&mut (),check:OriginalWorkPartialCheck<'r>)->OriginalWorkPartialCheckComplete<'r> where 'b:'a { check.pending() }
 }
 struct Lender(OriginalWorkAuthority<Work>,Arc<AtomicUsize>);
 impl IdentityWorkLender for Lender {
  fn lend(&mut self,control:&mut NativeEncodeControl<'_>,operation:&mut dyn FnMut(&mut NativeEncodeControl<'_>)->Result<(),ValueError>)->Result<(),ValueError>{self.1.fetch_add(1,Ordering::SeqCst);self.0.with_loan(&mut (),|loan|control.with_work_recipient(loan,|control|operation(control)))?}
 }
 struct RefuseLender;
 impl IdentityWorkLender for RefuseLender {
  fn lend(&mut self,_:&mut NativeEncodeControl<'_>,_:&mut dyn FnMut(&mut NativeEncodeControl<'_>)->Result<(),ValueError>)->Result<(),ValueError>{Err(ValueError::literal(ValueRefusalKind::Canceled,"actual Work lender refused"))}
 }
 let law:serde_json::Value=serde_json::from_str(include_str!("forwarded-work.json")).unwrap();
 let calls=Arc::new(AtomicUsize::new(0));let mut allocation=NativeAllocationAuthority::new(Allocation);let mut observer=|_:NativeEncodeProgress|true;
 allocation.with_send_loan(&mut (),|loan|{
  let maximum=law["maximumBytes"].as_u64().unwrap() as usize;
  let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:0,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:1};
  let mut unloaned=EntityIdentityAuthority::new_forwarded(maximum,&mut observer,loan).unwrap();
  let refused=unloaned.encode(|control|control.with_effect(grant,1,|_,effect|effect.performed(1)).map(|_|()));
  assert_eq!(refused.unwrap_err().kind,ValueRefusalKind::UnsupportedOwner);assert_eq!(unloaned.pause_forwarded().unwrap().owned_bytes(),0);
  let mut denying=EntityIdentityAuthority::new_forwarded(maximum,&mut observer,loan).unwrap().with_work_lender(Box::new(RefuseLender));
  let mut ran=false;let denied=denying.encode(|_|{ran=true;Ok::<_,ValueError>(())});assert_eq!(denied.unwrap_err().kind,ValueRefusalKind::Canceled);assert!(!ran);assert_eq!(denying.pause_forwarded().unwrap().owned_bytes(),0);
  let mut identity=EntityIdentityAuthority::new_forwarded(maximum,&mut observer,loan).unwrap().with_work_lender(Box::new(Lender(OriginalWorkAuthority::new(Work),calls.clone())));
  let result=identity.encode(|control|{control.with_effect(grant,1,|_,effect|effect.performed(1))?.ok_or_else(||ValueError::invariant("fixture Work refused"))??;Ok::<_,ValueError>(control.actual_work())});
  assert_eq!(result.unwrap(),law["performed"].as_u64().unwrap() as u128);assert_eq!(calls.load(Ordering::SeqCst),1);
  let failed:Result<(),ValueError>=identity.encode(|control|{control.charge(law["refusedCharge"].as_u64().unwrap() as usize)?;control.with_effect(grant,1,|_,effect|effect.performed(1))?.ok_or_else(||ValueError::invariant("fixture Work refused"))??;Err(ValueError::literal(ValueRefusalKind::InvalidValue,"actual forwarded operation refusal"))});
  assert_eq!(failed.unwrap_err().kind,ValueRefusalKind::InvalidValue);assert_eq!(calls.load(Ordering::SeqCst),2);
  assert_eq!(identity.encode(|control|Ok::<_,ValueError>(control.actual_work())).unwrap(),law["afterRefusalWork"].as_u64().unwrap() as u128);assert_eq!(calls.load(Ordering::SeqCst),3);
  assert_eq!(identity.pause_forwarded().unwrap().owned_bytes(),law["refusedCharge"].as_u64().unwrap() as usize);
 }).unwrap();
 assert!(allocation.into_port().is_ok());
}

mod scoped_forwarded_tests {
//! 🧪️ Scoped forwarded identity Work preserves the original receiving authority.
use super::*;
use semio_framework_value::native_decoding::{NativeAllocationAuthority,NativeAllocationAuthorityPort,NativeAllocationReply,NativeAllocationReplyComplete};
use semio_framework_value::native_encoding::{NativeAllocationEvent,OriginalWorkAuthority,OriginalWorkRecipient,OriginalWorkQuote,OriginalWorkQuoteComplete,OriginalWorkPartialCheck,OriginalWorkPartialCheckComplete,OriginalSourceTurnIdentity};
use std::sync::atomic::{AtomicBool,AtomicUsize,Ordering};

struct Allocation(Arc<AtomicUsize>);
impl NativeAllocationAuthorityPort for Allocation{
 type Context<'a,'b>=() where 'b:'a;
 fn validate_context<'a,'b>(&self,_:&())->Result<(),ValueError> where 'b:'a{Ok(())}
 fn source_turn<'a,'b>(&self,_:&())->Option<OriginalSourceTurnIdentity> where 'b:'a{None}
 fn receive<'r,'a,'b>(&mut self,_:&mut (),event:NativeAllocationEvent,reply:NativeAllocationReply<'r>)->Result<NativeAllocationReplyComplete<'r>,ValueError> where 'b:'a{if matches!(event,NativeAllocationEvent::Admit(_)){self.0.fetch_add(1,Ordering::SeqCst);}Ok(reply.complete(Ok(())))}
 fn recover<'r,'a,'b>(&mut self,_:&mut (),_:NativeAllocationEvent,reply:NativeAllocationReply<'r>)->Result<NativeAllocationReplyComplete<'r>,ValueError> where 'b:'a{Ok(reply.pending())}
}
struct Work;
impl OriginalWorkRecipient for Work{
 type Context<'a,'b>=() where 'b:'a;
 fn validate_context<'a,'b>(&self,_:&())->Result<(),ValueError> where 'b:'a{Ok(())}
 fn source_turn<'a,'b>(&self,_:&())->Option<OriginalSourceTurnIdentity> where 'b:'a{None}
 fn admits<'r,'a,'b>(&mut self,_:&mut (),quote:OriginalWorkQuote<'r>,observed:u64,additional:u64)->OriginalWorkQuoteComplete<'r> where 'b:'a{quote.complete(Ok(observed.checked_add(additional).is_some()))}
 fn settle_partial<'r,'a,'b>(&mut self,_:&mut (),check:OriginalWorkPartialCheck<'r>)->OriginalWorkPartialCheckComplete<'r> where 'b:'a{check.complete(Ok(()))}
 fn recover_partial<'r,'a,'b>(&mut self,_:&mut (),check:OriginalWorkPartialCheck<'r>)->OriginalWorkPartialCheckComplete<'r> where 'b:'a{check.pending()}
}
struct Lender(OriginalWorkAuthority<Work>,Arc<AtomicUsize>);
impl IdentityWorkLender for Lender{
 fn lend(&mut self,control:&mut NativeEncodeControl<'_>,operation:&mut dyn FnMut(&mut NativeEncodeControl<'_>)->Result<(),ValueError>)->Result<(),ValueError>{self.1.fetch_add(1,Ordering::SeqCst);self.0.with_loan(&mut (),|loan|control.with_work_recipient(loan,|control|operation(control)))?}
}
fn run<F:std::future::Future>(future:F)->F::Output{
 let mut future=std::pin::pin!(future);let mut context=std::task::Context::from_waker(std::task::Waker::noop());
 loop{if let std::task::Poll::Ready(result)=future.as_mut().poll(&mut context){return result}}
}
fn action(control:&mut NativeEncodeControl<'_>,charge:usize)->Result<u128,ValueError>{
 control.charge(charge)?;
 let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:0,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:1};
 control.with_effect(grant,1,|_,effect|effect.performed(1))?.ok_or_else(||ValueError::invariant("fixture Work refused"))??;
 Ok(control.actual_work())
}
#[test]
fn scoped_forwarded_work_keeps_receipt_observer_and_refusal(){
 let law:serde_json::Value=serde_json::from_str(include_str!("scoped-forwarded.json")).unwrap();
 let calls=Arc::new(AtomicUsize::new(0));let admissions=Arc::new(AtomicUsize::new(0));let observed=Arc::new(AtomicUsize::new(0));
 let cancelled=Arc::new(AtomicBool::new(false));let cancelled_observer=cancelled.clone();
 let mut allocation=NativeAllocationAuthority::new(Allocation(admissions.clone()));let observed_calls=observed.clone();
 let mut observer=move|_:NativeEncodeProgress|{observed_calls.fetch_add(1,Ordering::SeqCst);!cancelled_observer.load(Ordering::SeqCst)};
 allocation.with_send_loan(&mut (),|loan|{
  let mut identity=EntityIdentityAuthority::new_forwarded(law["maximumBytes"].as_u64().unwrap() as usize,&mut observer as &mut Observer<'_>,loan).unwrap();
  assert!(identity.needs_forwarded_work_lender());
  let lender=Lender(OriginalWorkAuthority::new(Work),calls.clone());
  let result=run(identity.with_forwarded_work_lender(Box::new(lender),async |scoped|{
   assert!(!scoped.needs_forwarded_work_lender());
   let first=scoped.encode(|control|action(control,law["successCharge"].as_u64().unwrap() as usize))?;
   let failure:Result<(),ValueError>=scoped.encode(|control|{action(control,law["refusedCharge"].as_u64().unwrap() as usize)?;Err(ValueError::literal(ValueRefusalKind::InvalidValue,"actual scoped operation refusal"))});
   assert_eq!(failure.unwrap_err().kind,ValueRefusalKind::InvalidValue);
   let nested=scoped.with_forwarded_work_lender(Box::new(Lender(OriginalWorkAuthority::new(Work),calls.clone())),async |_|()).await;
   assert_eq!(nested.unwrap_err().kind,ValueRefusalKind::InvariantViolated);
   let after=scoped.encode(|control|Ok::<_,ValueError>(control.actual_work()))?;
   Ok::<_,ValueError>((first,after))
  })).unwrap().unwrap();
  assert_eq!(result,(law["firstWork"].as_u64().unwrap() as u128,law["totalWork"].as_u64().unwrap() as u128));
  assert_eq!(calls.load(Ordering::SeqCst),3);assert!(admissions.load(Ordering::SeqCst)>0);assert!(observed.load(Ordering::SeqCst)>0);
  cancelled.store(true,Ordering::SeqCst);let cancelled_result=run(identity.with_forwarded_work_lender(Box::new(Lender(OriginalWorkAuthority::new(Work),calls.clone())),async |scoped|scoped.encode(|control|control.checkpoint()))).unwrap();assert_eq!(cancelled_result.unwrap_err().kind,ValueRefusalKind::Canceled);cancelled.store(false,Ordering::SeqCst);
  let before_drop=calls.load(Ordering::SeqCst);
  {
   let future=identity.with_forwarded_work_lender(Box::new(Lender(OriginalWorkAuthority::new(Work),calls.clone())),async |scoped|{
    scoped.encode(|control|action(control,law["dropCharge"].as_u64().unwrap() as usize)).unwrap();
    std::future::pending::<()>().await
   });
   let mut future=std::pin::pin!(future);let mut context=std::task::Context::from_waker(std::task::Waker::noop());
   assert!(std::future::Future::poll(future.as_mut(),&mut context).is_pending());
  }
  assert_eq!(calls.load(Ordering::SeqCst),before_drop+1);
  assert!(identity.needs_forwarded_work_lender());
  let denied=identity.encode(|control|action(control,0));assert_eq!(denied.unwrap_err().kind,ValueRefusalKind::UnsupportedOwner);
  let receipt=identity.pause_forwarded().unwrap();assert_eq!(receipt.owned_bytes(),law["ownedBytes"].as_u64().unwrap() as usize);
 }).unwrap();assert!(allocation.into_port().is_ok());
}
#[test]
fn scoped_work_rejects_native_receipts(){
 let mut observer=|_:NativeEncodeProgress|true;let mut identity=EntityIdentityAuthority::new(32,&mut observer as &mut Observer<'_>).unwrap();
 assert!(!identity.needs_forwarded_work_lender());
 let result=run(identity.with_forwarded_work_lender(Box::new(Lender(OriginalWorkAuthority::new(Work),Arc::new(AtomicUsize::new(0)))),async |_|()));
 assert_eq!(result.unwrap_err().kind,ValueRefusalKind::UnsupportedOwner);drop(identity.pause().unwrap());
}
}
