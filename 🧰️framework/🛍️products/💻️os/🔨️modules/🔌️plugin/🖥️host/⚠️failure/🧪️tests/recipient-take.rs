//! 🧪️ Exact Source custody of an accepted failure capsule.
use super::*;
use crate::ActorFailureHome;
use semio_framework_actor::ActorFailureCallKind;
use semio_framework_job::{Generation,OperationId,OriginalNativeLease};
use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
use semio_framework_value::RetainedCloneGrant;
fn clock()->Option<u64>{Some(1)}
#[test]
fn accepted_capsule_requires_its_funded_exact_home_and_moves_once(){
 let stock=RetainedCloneGrant{maximum_items:1_000_000,maximum_copy_bytes:32_000_000,maximum_capacity_bytes:32_000_000,maximum_release_bytes:32_000_000,maximum_depth:128};
 let grant=RetainedCloneGrant{maximum_items:128,maximum_copy_bytes:65536,maximum_capacity_bytes:65536,maximum_release_bytes:65536,maximum_depth:64};
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(889),Generation(1),stock,clock,100_000_000,10_000_000);
 let mut foreign=OriginalJobFixtureCaller::admit(OperationId(890),Generation(1),stock,clock,100_000_000,10_000_000);
 caller.admit_return_table();
 let(mut producer_input,mut producer)=(Some(ActorFailureHome::empty()),None);
 let(mut fault_input,mut fault)=(Some(ActorFailureHome::empty()),None);
 for _ in 0..4096{caller.turn(grant,|cx|{if producer.is_none(){cx.admit_original_native(&mut producer_input,&mut producer)?;}if fault.is_none(){cx.admit_original_native(&mut fault_input,&mut fault)?;}Ok(())}).unwrap();if producer.is_some()&&fault.is_some(){break}}
 let producer_id=producer.as_ref().unwrap().recipient_identity();let recipient_id=fault.as_ref().unwrap().recipient_identity();
 let reference=ActorFailureCallReference{failed_epoch:1,call_kind:ActorFailureCallKind::StartJob};
 let permit=caller.retirement_turn(grant,|cx|Ok(ActorFailurePermit{recipient:recipient_id,producer:producer_id,reference,binding:OriginalSourceBinding::borrow(cx)})).unwrap();
 let mut capsule=Some(ActorFailureCapsule{native:fault.take(),reference,producer:producer_id,binding:permit.binding});
 let mut recipient=ActorFailureRecipient::empty();
 for _ in 0..4096{if caller.retirement_turn(grant,|cx|recipient.prepare_step(cx)).unwrap(){break}}assert!(recipient.ready);
 let(mut donor,mut acquired,mut written)=(None,false,false);
 for _ in 0..4096{if caller.retirement_turn(grant,|cx|recipient.lend_step(&mut donor,&mut acquired,cx)).unwrap(){break}}assert!(acquired);
 assert!(caller.retirement_turn(grant,|cx|donor.as_mut().unwrap().receive_step(&mut capsule,&permit,cx)).unwrap());
 for _ in 0..4096{if caller.retirement_turn(grant,|cx|recipient.return_home_step(&mut donor,&mut written,cx)).unwrap(){break}}assert!(written);
 for _ in 0..4096{if caller.retirement_turn(grant,|cx|recipient.slot.settle_step(cx)).unwrap(){break}}
 let home=recipient.slot.peek().unwrap();let address=home as*const ActorFailureRecipientHome as usize;
 let proof=ActorFailureRecipientAccepted{producer:producer_id,recipient:recipient_id,reference,binding:permit.binding,home:address};
 assert!(foreign.retirement_turn(grant,|cx|recipient.take_accepted_step(&proof,&permit,cx)).is_err());
 assert!(caller.retirement_turn(RetainedCloneGrant{maximum_items:0,..grant},|cx|recipient.take_accepted_step(&proof,&permit,cx)).unwrap().is_none());
 assert_eq!(recipient.slot.peek().unwrap() as*const ActorFailureRecipientHome as usize,address);assert!(recipient.slot.peek().unwrap().capsule.is_some());
 let mut moved=None;for _ in 0..4096{moved=caller.retirement_turn(grant,|cx|recipient.take_accepted_step(&proof,&permit,cx)).unwrap();if moved.is_some(){break}}assert!(moved.is_some());
 assert!(caller.retirement_turn(grant,|cx|recipient.take_accepted_step(&proof,&permit,cx)).is_err());
 for _ in 0..4096{if caller.retirement_turn(grant,|cx|moved.as_mut().unwrap().return_step(cx)).unwrap(){break}}drop(moved.take());
 for _ in 0..4096{if caller.retirement_turn(grant,|cx|recipient.close_on_source(cx)).unwrap(){break}}assert!(recipient.terminal_is_empty());
 for _ in 0..4096{if caller.retirement_turn(grant,|cx|OriginalNativeLease::return_slot_step(&mut producer,cx)).unwrap(){break}}assert!(producer.is_none());
 for _ in 0..4096{if caller.retirement_turn(grant,|cx|cx.close_original_native_step()).unwrap(){break}}foreign.retire(grant);caller.retire(grant);
}
