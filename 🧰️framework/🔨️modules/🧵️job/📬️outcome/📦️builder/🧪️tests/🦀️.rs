//! 🧪️ Borrowed contexts retain the exact private Arc count while public admission laws live independently.
use super::*;
#[test]
fn original_payload_authority_private_borrow_does_not_clone_its_ledger(){
 let stock=RetainedCloneGrant{maximum_items:1000,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:64};
 let mut caller=semio_framework_job::OriginalJobFixtureCaller::admit(OperationId(99203),Generation(7),stock,||Some(1),u64::MAX,1000);
 let mut original=None;
 for _ in 0..17{
  let((pointer,count),heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||caller.turn(RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:0,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:1},|cx|{let ledger=semio_framework_job::JobPayloadStep::payload_ledger(&*cx);let observation=(Arc::as_ptr(ledger),Arc::strong_count(ledger));cx.consume_fuel(1);Ok(observation)}).unwrap());
  assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(caller.receipt(),Default::default());
  match original{Some(expected)=>assert_eq!((pointer,count),expected),None=>original=Some((pointer,count))}
 }
 caller.retire(stock);
}


#[test]
fn original_payload_builder_initializes_the_real_staged_slot_in_each_empty_carrier(){
 let grant=RetainedCloneGrant{maximum_items:1024,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:128};let mut caller=semio_framework_job::OriginalJobFixtureCaller::admit(OperationId(99204),Generation(7),grant,||Some(1),u64::MAX,4096);
 caller.turn(grant,|cx|{let empty=RetainedPayloadBuilder::new(JobPayloadStream::CommitState);semio_framework_job::receive_original_retained_work(cx,crate::RetainedWorkOutcome::<_,ValueError>{result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,..Default::default()})),work:1})?;assert!(empty.staged.is_none());assert!(empty.terminal_is_empty());assert_eq!(empty.staged_page_len(),None);drop(empty);Ok(())}).unwrap();let mut storage=MaybeUninit::<RetainedPayloadBuilder>::uninit();
 caller.turn(grant,|cx|{let progress=RetainedCloneProgress{copied_items:1,copied_bytes:RetainedPayloadBuilder::empty_carrier_copy_bytes(),..Default::default()};unsafe{RetainedPayloadBuilder::initialize_empty_at(storage.as_mut_ptr(),JobPayloadStream::CommitOutput);}semio_framework_job::receive_original_retained_work(cx,crate::RetainedWorkOutcome::<_,ValueError>{result:Ok(RetainedCloneStep::Progress(progress)),work:1})?;Ok(())}).unwrap();
 let initialized=unsafe{storage.assume_init()};assert!(initialized.staged.is_none());assert!(initialized.terminal_is_empty());assert_eq!(initialized.staged_page_remaining(),0);drop(initialized);
 assert_eq!(RetainedPayloadBuilder::empty_carrier_copy_bytes(),0);assert_eq!(RetainedPayloadBuilder::boxed_birth_demands().copy_bytes,0);caller.retire(grant);
}

#[test]
fn pristine_original_excludes_uninitialized_sealed_and_reserved_carriers() {
 let mut builder = RetainedPayloadBuilder::new(JobPayloadStream::CommitState);
 assert!(!builder.is_pristine_original());
 builder.original.write(RetainedJobPayload::empty(JobPayloadStream::CommitState)); builder.ready = true;
 assert!(builder.is_pristine_original());
 builder.sealed = true; assert!(!builder.is_pristine_original()); builder.sealed = false;
 builder.reservation = Some(OriginalPageReservation { ledger: None, extent: 1, held: false });
 assert!(!builder.is_pristine_original()); builder.reservation = None;
 unsafe { builder.original.assume_init_drop(); } builder.ready = false;
}
