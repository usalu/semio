mod cold_fault_test {
 use semio_framework_value::ValueError;
 struct Active { operation:u64, ready:bool, empty:bool, cold_fault_taken:bool, blob_source:Option<semio_framework_job::OriginalSourceBinding>, fault:Vec<u8> }
 impl Active {
  fn terminal(&self)->bool { self.ready }
  fn inputs_are_empty(&self)->bool { self.empty }
  REPLACE_ACTUAL_FAULT_BORROW
  REPLACE_ACTUAL_FAULT_METHOD
 }
 #[test]
 fn cold_exact_terminal_fault_moves_only_with_matching_source_and_budget() {
  let mut issuer=crate::fixture::OriginalFixtureCaller::admit().unwrap();
  let mut foreign=crate::fixture::OriginalFixtureCaller::admit().unwrap();
  let bytes=vec![0,255,42,128,0,9]; let ptr=bytes.as_ptr();
  let mut active=Active{operation:71,ready:true,empty:true,cold_fault_taken:false,blob_source:None,fault:bytes};
  issuer.host_turn(|cx|{active.blob_source=Some(semio_framework_job::OriginalSourceBinding::borrow(cx));Ok(())}).unwrap();
  let mut out=None;
  foreign.host_turn(|cx|{assert!(active.borrow_cold_terminal_fault(71,cx).is_err());Ok(())}).unwrap();
  issuer.host_turn(|cx|cx.with_original_work_loan(0,u64::MAX,|cx|{assert!(active.borrow_cold_terminal_fault(71,cx)?.is_none());Ok(())})).unwrap();
  issuer.host_turn(|cx|{let bytes=active.borrow_cold_terminal_fault(71,cx)?.unwrap();assert_eq!(bytes.as_ptr(),ptr);assert_eq!(bytes,&[0,255,42,128,0,9]);Ok(())}).unwrap();
  foreign.host_turn(|cx|{assert!(active.take_cold_terminal_fault(71,&mut out,cx).is_err());Ok(())}).unwrap();
  issuer.host_turn(|cx|{assert!(active.take_cold_terminal_fault(72,&mut out,cx).is_err());Ok(())}).unwrap();
  active.empty=false;issuer.host_turn(|cx|{assert!(active.take_cold_terminal_fault(71,&mut out,cx).is_err());Ok(())}).unwrap();active.empty=true;
  issuer.host_turn(|cx|{let denied=semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:0,..cx.retained_grant()};cx.with_retained_loan(denied,|cx|cx.with_original_retirement(|cx|{assert!(!active.take_cold_terminal_fault(71,&mut out,cx)?);Ok(())}))}).unwrap();
  assert!(out.is_none());assert_eq!(active.fault.as_ptr(),ptr);
  assert!(issuer.host_turn(|cx|cx.with_original_retirement(|cx|{let (result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||active.take_cold_terminal_fault(71,&mut out,cx));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));result})).unwrap());
  let moved=out.take().unwrap();assert_eq!(moved.as_ptr(),ptr);assert_eq!(moved,vec![0,255,42,128,0,9]);assert!(active.fault.is_empty());
  issuer.host_turn(|cx|{assert!(active.take_cold_terminal_fault(71,&mut out,cx).is_err());Ok(())}).unwrap();
  foreign.retire_host().unwrap();issuer.retire_host().unwrap();
 }
 #[test]
 fn cold_terminal_ack_retry_retains_exact_transferred_owner() {
  for cancel in [false,true] {
   let mut issuer=crate::fixture::OriginalFixtureCaller::admit().unwrap();let mut foreign=crate::fixture::OriginalFixtureCaller::admit().unwrap();
   let bytes=vec![0,255,42,128,0,9];let ptr=bytes.as_ptr();let mut active=Active{operation:71,ready:true,empty:true,cold_fault_taken:false,blob_source:None,fault:bytes};
   issuer.host_turn(|cx|{active.blob_source=Some(semio_framework_job::OriginalSourceBinding::borrow(cx));Ok(())}).unwrap();
   let mut slot=crate::terminal_slot::ColdTerminalSlot::new();assert!(issuer.host_turn(|cx|slot.open(71,cx)).unwrap());
   foreign.host_turn(|cx|{assert!(slot.destination(71,cx).is_err());Ok(())}).unwrap();
   issuer.host_turn(|cx|{assert!(slot.destination(72,cx).is_err());Ok(())}).unwrap();
   assert!(issuer.host_turn(|cx|cx.with_original_retirement(|cx|{let destination=slot.destination(71,cx)?.unwrap();active.take_cold_terminal_fault(71,destination,cx)})).unwrap());
   for _ in 0..3 {assert!(!issuer.host_turn(|cx|cx.with_original_retirement(|cx|slot.try_acknowledge(71,cx,|_|Ok(false)))).unwrap());issuer.host_turn(|cx|{let bytes=slot.pending(71,cx)?.unwrap();assert_eq!(bytes.as_ptr(),ptr);assert_eq!(bytes,&[0,255,42,128,0,9]);Ok(())}).unwrap();}
   let failed=issuer.host_turn(|cx|cx.with_original_retirement(|cx|slot.try_acknowledge(71,cx,|_|Err(ValueError::invariant("simulated acknowledgement failure").into()))));assert!(failed.is_err());
   issuer.host_turn(|cx|{assert_eq!(slot.pending(71,cx)?.unwrap().as_ptr(),ptr);Ok(())}).unwrap();
   let mut output=None;issuer.host_turn(|cx|{assert!(slot.take(71,&mut output,cx).is_err());Ok(())}).unwrap();
   if !cancel {
    assert!(issuer.host_turn(|cx|cx.with_original_retirement(|cx|slot.try_acknowledge(71,cx,|loan|{let remaining=loan.fuel_remaining();loan.consume_fuel(remaining);Ok(true)}))).unwrap());
    issuer.host_turn(|cx|{let denied=semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:0,..cx.retained_grant()};cx.with_retained_loan(denied,|cx|cx.with_original_retirement(|cx|{assert!(!slot.take(71,&mut output,cx)?);Ok(())}))}).unwrap();
    assert!(output.is_none());assert!(issuer.host_turn(|cx|cx.with_original_retirement(|cx|slot.take(71,&mut output,cx))).unwrap());let result=output.take().unwrap();assert_eq!(result.as_ptr(),ptr);assert_eq!(result,[0,255,42,128,0,9]);
    let mut retire=semio_framework_value::retirement::controlled::ControlledRetirement::retain(result);for _ in 0..10000 {if retire.terminal_is_empty(){break}issuer.host_turn(|cx|cx.with_original_retirement(|cx|{let grant=cx.retained_grant();let(turn,work)=cx.with_original_effect(grant,|_,effect|retire.step(grant.maximum_copy_bytes,effect))?.unwrap();cx.consume_work(work);if let semio_framework_value::RetainedWorkPoll::Complete(result)=turn{cx.consume_retained(result.result?.progress())?}Ok(())})).unwrap()}assert!(retire.terminal_is_empty());drop(retire);
   }
   let mut closed=false;for _ in 0..10000 {if issuer.host_turn(|cx|cx.with_original_retirement(|cx|slot.close(cx))).unwrap(){closed=true;break}}assert!(closed);drop(slot);foreign.retire_host().unwrap();issuer.retire_host().unwrap();
  }
 }

 #[test]
 fn cold_uninstalled_empty_receipt_keeps_source_until_ack_or_cancel() {
  for cancel in [false,true] {
   let mut caller=crate::fixture::OriginalFixtureCaller::admit().unwrap();let mut slot=crate::terminal_slot::ColdTerminalSlot::new();assert!(caller.host_turn(|cx|slot.open(71,cx)).unwrap());
   caller.host_turn(|cx|{let denied=semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:0,..cx.retained_grant()};cx.with_retained_loan(denied,|cx|cx.with_original_retirement(|cx|{assert!(!slot.seed_empty(71,cx)?);Ok(())}))}).unwrap();assert!(!slot.has_bytes());
   caller.host_turn(|cx|cx.with_original_retirement(|cx|{let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||slot.seed_empty(71,cx));assert!(result?);assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));Ok(())})).unwrap();
   assert!(slot.has_bytes());if !cancel {for _ in 0..3{assert!(!caller.host_turn(|cx|cx.with_original_retirement(|cx|slot.try_acknowledge(71,cx,|_|Ok(false)))).unwrap());}assert!(caller.host_turn(|cx|cx.with_original_retirement(|cx|slot.try_acknowledge(71,cx,|_|Ok(true)))).unwrap());}
   let mut closed=false;for _ in 0..10000{if caller.host_turn(|cx|cx.with_original_retirement(|cx|slot.close(cx))).unwrap(){closed=true;break}}assert!(closed);drop(slot);caller.retire_host().unwrap();
  }
 }

}
