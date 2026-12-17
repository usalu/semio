use semio_framework_value_testing_effect_bank::{EffectBank,Wallet};
use semio_framework_value_control_contract::{RetainedAllocationEffect,RetainedWorkOutcome,RetainedWorkPoll};

mod admission_for_test {
 pub use crate::*;
 use crate::sealed::*;
 use std::mem::{ManuallyDrop,size_of};
 use std::sync::Arc;
 use semio_framework_value_retained_clone::{ValueError,ValueRefusalKind,RetirementDemand,retirement::{RetireOwned,RetirementCursor,RetirementStep}};
 use semio_framework_value_shared_issuance::{SealedShared,SharedIssuer};
 #[path="SOURCE_ADMISSION"] mod source_admission;
 pub use source_admission::OriginalCallerSourceAdmission;
}
use admission_for_test::OriginalCallerSourceAdmission;

fn pay(bank:&mut EffectBank,grant:RetainedCloneGrant,work:u64,run:impl FnOnce(&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome){
 let grant=bank.wallet().within(grant);
 let ((poll,_),heap)=semio_framework_value_testing_allocator::observe_retirement_allocations(||bank.run(grant,work,|effect|RetainedWorkPoll::Complete(run(effect))));
 let RetainedWorkPoll::Complete(turn)=poll else{panic!("fixture admission pending")};let step=turn.result.unwrap();bank.post(step.progress(),grant,heap);assert_eq!(bank.take_admitted(),Some(true));
}
fn main(){
 let stock=RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<26,maximum_capacity_bytes:1<<26,maximum_release_bytes:1<<26,maximum_depth:128};
 let mut bank=EffectBank::new(Wallet::from_profile(&serde_json::json!({"items":1<<20,"copyBytes":1<<26,"capacityBytes":1<<26,"releaseBytes":1<<26,"depth":128,"fuel":1<<22})));
 let (cancel,_)=CancelToken::admit_root(stock).result.unwrap().unwrap();let mut actual=None;let(authority,_)=JobPayloadAuthority::admit(OperationId(91),Generation(9),stock,&mut actual).result.unwrap().unwrap();
 let mut authority=Some(authority);let mut cancel=Some(cancel);let mut admission=OriginalCallerSourceAdmission::new().with_logical_clock(||Some(0));let mut parent=None;
 pay(&mut bank,stock,1,|e|admission.prepare(&mut authority,&mut cancel,e));pay(&mut bank,stock,OriginalCallerSourceAdmission::backing_work_demand(),|e|admission.admit_backing(e));pay(&mut bank,stock,1,|e|admission.publish(&mut parent,e));
 let mut parent=parent.unwrap();let turn=parent.issue_dispatch().unwrap();let mut seq=0;let mut spent=RetainedCloneProgress::default();let mut decoder=OriginalJobDecodeOwner::empty();
 {
  let mut cx=parent.borrow_context_for_turn(&turn,StepBudget::new(10000,u64::MAX,stock),||Some(0),&mut seq,&mut spent).unwrap();
  cx.bind_original_clock_binding(42).unwrap();
  let identity=cx.original_source_turn_identity().unwrap();let op=cx.operation();let generation=cx.generation();let before=cx.fuel_remaining();let retained=cx.retained_progress();let available=cx.retained_grant();let mut scope=None;let mut receipt=None;
  let(result,_,_)=cx.lend_same_source_decoder_turn(&mut decoder,stock,&mut scope,&mut receipt,|child|{assert_eq!(child.operation(),op);assert_eq!(child.generation(),generation);assert_eq!(child.original_source_turn_identity(),Some(identity));assert_eq!(child.retained_grant(),available);assert!(child.charge_work_units(7));child.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:9,..Default::default()})?;Ok(42u64)}).unwrap();
  assert_eq!(result.unwrap(),42);assert_eq!(cx.fuel_remaining(),before-7);assert_eq!(cx.retained_progress().copied_bytes,retained.copied_bytes+9);assert!(scope.is_none()&&receipt.is_none());
  let(result,_,_)=cx.lend_same_source_decoder_turn(&mut decoder,stock,&mut scope,&mut receipt,|child|{let mut outcome=None;let opened=child.with_native_receiving(&mut outcome,|_,_|Ok(()))?;assert!(!opened&&outcome.is_none());Ok(())}).unwrap();result.unwrap();assert!(decoder.source_loan_admitted());assert!(scope.is_none()&&receipt.is_none());
  let before=cx.fuel_remaining();let _=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||{let _=cx.lend_same_source_decoder_turn::<()>(&mut decoder,stock,&mut scope,&mut receipt,|child|{assert!(child.charge_work_units(3));panic!("interrupt")});}));assert_eq!(cx.fuel_remaining(),before-3);
  for _ in 0..100{if decoder.terminal_is_empty(){break}cx.with_original_retirement(|cx|{decoder.close_on_source(cx)?;Ok(())}).unwrap();}assert!(decoder.terminal_is_empty());
 }
 assert!(decoder.terminal_is_empty());drop(decoder);drop(turn);
 for _ in 0..10000 {if parent.terminal_is_empty(){break}let grant=bank.wallet().within(stock);let ((poll,_),heap)=semio_framework_value_testing_allocator::observe_retirement_allocations(||bank.run(grant,1<<20,|e|parent.close_step(e)));let admitted=bank.take_admitted();match poll{RetainedWorkPoll::Pending{..}=>{},RetainedWorkPoll::Complete(turn)=>{let step=turn.result.unwrap();if admitted==Some(true){bank.post(step.progress(),grant,heap);}}}}
 assert!(parent.terminal_is_empty());drop(parent);println!("same Source turn, wallet and unwind accounting preserved; decoder and Source closed");
}
