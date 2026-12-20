//! 🛟️ Original receiving recovery remains bound to its Source.
use semio_framework_value_native_decoding::*;
use semio_framework_value_native_decoding_loan::NativeDecodeWithRetirement;
use semio_framework_value_retirement::retirement::{controlled::ControlledRetirement,RetirementCursor};
fn grant(d:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth.max(1)}}
fn observe<T>(operation:impl FnOnce()->T)->(T,(usize,usize)){semio_framework_value_testing_allocator::observe_retirement_allocations(operation)}

/// 🛟️ A cancelled original finishes its actual pending receipt; another issuer returns the reply donor.
#[test]
fn retirement_recovery_preserves_callback_origin_work_and_complete_child_role(){
 use semio_framework_value_native_decoding::native_decoding::{NativeConstructionRecipientIssuer,NativeDecodeConstructionRecipient,NativeDecodeWorkIssuer,NativeDecodeWorkRecipient,NativeReceivingEffect,NativeReceivingEffectPhase};
 use std::cell::{Cell,RefCell};
 struct Recipient<'a>{calls:&'a Cell<u64>,reply:&'a RefCell<Option<Result<(),ValueError>>>}
 impl NativeDecodeConstructionRecipient for Recipient<'_>{
  fn submitted(&self)->RetainedCloneProgress{Default::default()}
  fn grant(&mut self,d:RetirementDemand)->Result<RetainedCloneGrant,ValueError>{Ok(RetainedCloneGrant{maximum_items:1,maximum_depth:d.depth,..Default::default()})}
  fn accept(&mut self,_:RetainedCloneGrant,_:RetainedCloneProgress)->Result<(),ValueError>{self.calls.set(self.calls.get()+1);*self.reply.borrow_mut()=Some(Ok(()));panic!("actual receipt callback boundary")}
 }
 struct Work{maximum:u64}
 impl NativeDecodeWorkRecipient for Work{
  fn available_work(&mut self,observed:u64)->Result<u64,ValueError>{self.maximum.checked_sub(observed).ok_or_else(||ValueError::invariant("recovery fixture exhausted its original work"))}
  fn admits(&mut self,observed:u64,additional:u64)->Result<bool,ValueError>{Ok(observed.checked_add(additional).is_some_and(|n|n<=self.maximum))}
 }
 let law:serde_json::Value=serde_json::from_str(include_str!("recovery.json")).unwrap();
 for role in law["roles"].as_array().unwrap(){
  let cancelled=Cell::new(false);let calls=Cell::new(0);let replies=RefCell::new(None);let child_calls=Cell::new(0);let mut observer=|_:NativeDecodeProgress|!cancelled.get();let mut native=NativeDecodeControl::new(0,&mut observer);let mut retirement_recipient=NativeDecodeRetirementRecipient::new();native.install_retirement_recipient(&mut retirement_recipient).unwrap();let ledger=native.ledger_identity();let recipient_id=native.retirement_recipient_identity();let mut recipient=Recipient{calls:&calls,reply:&replies};let mut issuer=NativeConstructionRecipientIssuer::new();let mut loan=issuer.loan(&mut recipient);let mut work=Work{maximum:law["maximumWork"].as_u64().unwrap()};let mut work_issuer=NativeDecodeWorkIssuer::new();let mut work_loan=work_issuer.loan(&mut work);let mut child=semio_framework_value_native_receiver_protocol::NativeReceivingChild::<ValueError>::default();let mut retirement_frame=NativeReceivingEffect::<semio_framework_value_retirement::OriginalRetirementFailure>::default();let mut held=None;let mut foreign_refusal=None;let is_retirement=role.as_str()==Some("retirement");
  native.with_work_recipient(&mut work_loan,|native|native.with_construction_recipient(&mut loan,|native|{
   let demand=RetirementDemand{depth:1,..Default::default()};
   let interrupted=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||{
     if is_retirement{let _=native.receive_retirement(demand,&mut retirement_frame,false,law["work"].as_u64().unwrap(),|_,_|{child_calls.set(child_calls.get()+1);semio_framework_value_native_decoding::RetainedWorkOutcome{result:Err(ValueError::literal(ValueRefusalKind::InvalidValue,"original retirement child remains whole").into()),work:law["work"].as_u64().unwrap()}});}else{let _=native.receive_allocation(demand,&mut child.effect,false,law["work"].as_u64().unwrap(),|_,_|{child_calls.set(child_calls.get()+1);semio_framework_value_native_decoding::RetainedWorkOutcome{result:Err(ValueError::literal(ValueRefusalKind::InvalidValue,"original value child remains whole")),work:law["work"].as_u64().unwrap()}});}
    }));assert!(interrupted.is_err());cancelled.set(true);assert_eq!(if is_retirement{retirement_frame.phase()}else{child.effect.phase()},NativeReceivingEffectPhase::ReceiptStarted);
   let foreign_calls=Cell::new(0);let foreign_replies=RefCell::new(None);let mut foreign_recipient=Recipient{calls:&foreign_calls,reply:&foreign_replies};let mut foreign_issuer=NativeConstructionRecipientIssuer::new();let mut foreign_loan=foreign_issuer.loan(&mut foreign_recipient);let mut foreign_observer=|_|true;let mut foreign_native=NativeDecodeControl::new(0,&mut foreign_observer);let mut foreign_retirement=NativeDecodeRetirementRecipient::new();foreign_native.install_retirement_recipient(&mut foreign_retirement)?;
   foreign_native.with_construction_recipient(&mut foreign_loan,|foreign|foreign.with_retirement(grant(demand),|close|{
     if !is_retirement{let denied=child.finish_recovery(close);assert!(denied.result.is_err());assert_eq!(denied.work,0);assert!(child.has_pending_recovery());}let reply=replies.borrow_mut().take().unwrap();let denied=if is_retirement{close.resolve_receiving_receipt(&mut retirement_frame,reply)}else{close.resolve_receiving_receipt(&mut child.effect,reply)};let(refusal,reply)=denied.unwrap_err();assert_eq!(refusal.kind,ValueRefusalKind::InvariantViolated);foreign_refusal=Some(refusal);assert!(reply.is_ok());*replies.borrow_mut()=Some(reply);Ok::<_,ValueError>(())
   }))?;assert_eq!(foreign_calls.get(),0);
   native.with_retirement(grant(demand),|close|{
    assert_eq!(close.ledger_identity(),ledger);assert_eq!(close.retirement_recipient_identity(),recipient_id);assert_eq!(close.owned_bytes(),law["newCapacity"].as_u64().unwrap()as usize);let reply=replies.borrow_mut().take().unwrap();
    if is_retirement{close.resolve_receiving_receipt(&mut retirement_frame,reply).unwrap();let turn=close.finish_recovery(semio_framework_value_native_decoding::native_decoding::construction::NativeRecoveryLoan::retirement(&mut retirement_frame));assert_eq!(turn.work,law["work"].as_u64().unwrap());let failure=turn.result.unwrap_err();assert!(failure.retirement_failure.is_some());assert!(failure.allocation_refusal.is_none());held=Some(failure);}else{close.resolve_receiving_receipt(&mut child.effect,reply).unwrap();let turn=child.finish_recovery(close);assert_eq!(turn.work,law["work"].as_u64().unwrap());let failure=turn.result.unwrap_err();assert!(failure.allocation_refusal.is_some());assert!(failure.retirement_failure.is_none());held=Some(failure);}
    Ok::<_,ValueError>(())
   })?;assert_eq!(native.checkpoint().unwrap_err().kind,ValueRefusalKind::Canceled);Ok::<_,ValueError>(())
  })).unwrap();assert_eq!(child_calls.get(),1);assert_eq!(calls.get(),1);assert_eq!(child.effect.phase(),NativeReceivingEffectPhase::Empty);assert_eq!(retirement_frame.phase(),NativeReceivingEffectPhase::Empty);assert_eq!(native.actual_work(),law["work"].as_u64().unwrap());drop(work_loan);drop(loan);assert_eq!(issuer.outstanding(),0);assert!(!work_issuer.has_pending_work());
  let mut owner=ControlledRetirement::retain((held,foreign_refusal));let mut stock=RetainedCloneGrant{maximum_items:4096,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128};let mut fuel=4096u64;
  for _ in 0..128{if owner.terminal_is_empty(){break}let needed=owner.next_computational_work(stock.maximum_copy_bytes).unwrap();assert!(needed<=fuel);let mut actual=None;let(result,heap)=observe(||owner.step(stock,&mut actual));let progress=result.unwrap().progress();assert_eq!(heap,(progress.retained_capacity_bytes,progress.released_bytes));assert_eq!(actual.unwrap_or(0),heap.0);assert!(progress.fits(stock));fuel=fuel.checked_sub(owner.last_turn_work()).unwrap();stock.maximum_items-=progress.copied_items;stock.maximum_copy_bytes-=progress.copied_bytes;stock.maximum_capacity_bytes-=progress.retained_capacity_bytes;stock.maximum_release_bytes-=progress.released_bytes;}assert!(owner.terminal_is_empty());
 }
}
