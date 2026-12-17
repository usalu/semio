#[test]
fn cold_carrier_funds_terminal_and_cancellation() {
 for mode in 0..4 {
  let cancel=mode==1; let oversized=mode==2;
  let mut caller=fixture::OriginalFixtureCaller::admit().unwrap();
  let mut owner=carrier::ColdFaultCarrier::new();
  caller.host_turn(|cx|{assert!(!owner.prepare(71,cx)?);Ok(())}).unwrap();
  caller.host_turn(|cx|{let denied=semio_framework_value::RetainedCloneGrant{maximum_capacity_bytes:0,..cx.retained_grant()};cx.with_retained_loan(denied,|cx|{let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||owner.prepare(71,cx));assert!(!result?);assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));Ok(())})}).unwrap();
  let mut foreign=fixture::OriginalFixtureCaller::admit().unwrap();foreign.host_turn(|cx|{assert!(owner.prepare(71,cx).is_err());Ok(())}).unwrap();foreign.retire_host().unwrap();
  caller.host_turn(|cx|{assert!(owner.prepare(72,cx).is_err());Ok(())}).unwrap();
  for _ in 0..20 { if caller.host_turn(|cx|owner.prepare(71,cx)).unwrap(){break} }
  let message=if oversized { "z".repeat(5000) } else { "naïve 🧬 \" quote".to_string() };
  let mut input=Some(Fault::new(FaultOrigin::Plugin,"cold.test",message));
  let expected=semio_framework_diagnostic::encode_fault_bytes(input.as_ref().unwrap());
  caller.host_turn(|cx|{let denied=semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:0,..cx.retained_grant()};cx.with_retained_loan(denied,|cx|{assert!(!owner.accept(71,&mut input,cx)?);Ok(())})}).unwrap();
  assert!(input.is_some());
  if mode==3 {
   let mut called=false;
   caller.host_turn(|cx|{let denied=semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:0,..cx.retained_grant()};cx.with_retained_loan(denied,|cx|{assert!(owner.poll_reserved(71,cx,|_,_|{called=true;Ok(true)})?.is_none());Ok(())})}).unwrap();assert!(!called);
   assert_eq!(caller.host_turn(|cx|owner.poll_reserved(71,cx,|loan,slot|{*slot=input.take();let remaining=loan.fuel_remaining();loan.consume_fuel(remaining);Ok(true)})).unwrap(),Some(true));
  } else { assert!(caller.host_turn(|cx|owner.accept(71,&mut input,cx)).unwrap()); }
  assert!(input.is_none());
  let mut refused=false;
  for turn in 0..20000 { if cancel&&turn==40{break} match caller.host_turn(|cx|owner.advance(71,cx)) { Ok(true)=>break, Ok(false)=>{}, Err(_)=>{refused=true;break} } }
  assert_eq!(refused,oversized);
  let mut output=None;
  if !cancel && !oversized {
   for _ in 0..100 { if caller.host_turn(|cx|cx.with_original_retirement(|cx|owner.take_bytes(71,&mut output,cx))).unwrap(){break} }
   let result=output.take().expect("funded output");let actual:serde_json::Value=serde_json::from_slice(&result).unwrap();let oracle:serde_json::Value=serde_json::from_slice(&expected).unwrap();assert_eq!(actual,oracle);
   let mut close=semio_framework_value::retirement::controlled::ControlledRetirement::retain(result);
   for _ in 0..10000 {if close.terminal_is_empty(){break}caller.host_turn(|cx|cx.with_original_retirement(|cx|{let grant=cx.retained_grant();let (turn,work)=cx.with_original_effect(grant,|_,effect|close.step(grant.maximum_copy_bytes,effect))?.unwrap();cx.consume_work(work);if let semio_framework_value::RetainedWorkPoll::Complete(result)=turn{cx.consume_retained(result.result?.progress())?}Ok(())})).unwrap();}assert!(close.terminal_is_empty());drop(close);
  }
  let mut closed=false;for _ in 0..10000 {if caller.host_turn(|cx|cx.with_original_retirement(|cx|owner.close(71,cx))).unwrap(){closed=true;break}}
  assert!(closed);drop(owner);caller.retire_host().unwrap();
 }
}

#[test]
fn cold_witness_fault_carrier_retire_together() {
 for cancel in [false,true] {
  let mut caller=fixture::OriginalFixtureCaller::admit().unwrap();
  let lifetime=ActorInstanceLifetime{activation_generation:41,instance_id:7,guest_lifetime:13};
  let pack=b"pack".to_vec();let spr=b"history".to_vec();let mut both=pack.clone();both.extend_from_slice(&spr);
  let header=ColdDocumentPairHeader{lifetime,transfer_generation:23,descriptor_sha256:[17;32],baseline_frontier:ColdDocumentPairFrontier{document_id:"doc".into(),head_edit_ordinal:7,head_edit_id:"edit".into(),last_commit_seq:5,chain_sha256:[34;32]},pack_sha256:semio_framework_hash::Sha256::digest(&pack),spr_sha256:semio_framework_hash::Sha256::digest(&spr),aggregate_sha256:semio_framework_hash::Sha256::digest(&both),pack_length:pack.len() as u64,spr_length:spr.len() as u64,page_count:1};
  let mut pair=ColdPairAuthority::reserve(header.clone()).unwrap();assert!(pair.accept(&ColdDocumentPairPage{header,page_index:0,bytes:both}).unwrap());assert!(pair.finish_receiving());assert!(pair.claim_loading(lifetime,23,Some(lifetime)));
  let mut witness=Some(caller.host_turn(|cx|pair.issue_lease(lifetime,23,Some(lifetime),cx)).unwrap().unwrap());
  struct Resident;impl requests::ActivationOwner for Resident {fn activation_is_live(&self)->bool{true}}
  let resident=std::sync::Arc::new(Resident);let activation=requests::ActivationLease::from_owner(&resident);let issuer=requests::ActivationLease::from_owner(&resident);let mut attached=attachment::ColdArchiveAttachment::empty();
  assert!(caller.host_turn(|cx|attached.attach(&mut witness,(1u64<<63)|23,lifetime,Some(lifetime),&activation,&issuer,cx)).unwrap());assert!(witness.is_none());
  let mut carrier=carrier::ColdFaultCarrier::new();for _ in 0..20 {if caller.host_turn(|cx|carrier.prepare((1u64<<63)|23,cx)).unwrap(){break}}
  let mut fault=Some(Fault::new(FaultOrigin::Plugin,"cold.poll","poll failed: 🧬"));
  let expected=semio_framework_diagnostic::encode_fault_bytes(fault.as_ref().unwrap());
  assert_eq!(caller.host_turn(|cx|carrier.poll_reserved((1u64<<63)|23,cx,|loan,slot|{*slot=fault.take();let remaining=loan.fuel_remaining();loan.consume_fuel(remaining);Ok(true)})).unwrap(),Some(true));
  for n in 0..20000 {if cancel&&n==19{break} if caller.host_turn(|cx|carrier.advance((1u64<<63)|23,cx)).unwrap(){break}}
  let mut output=None;if !cancel {for _ in 0..30 {if caller.host_turn(|cx|cx.with_original_retirement(|cx|carrier.take_bytes((1u64<<63)|23,&mut output,cx))).unwrap(){break}} let bytes=output.take().unwrap();assert_eq!(serde_json::from_slice::<serde_json::Value>(&bytes).unwrap(),serde_json::from_slice::<serde_json::Value>(&expected).unwrap());let mut output_retire=semio_framework_value::retirement::controlled::ControlledRetirement::retain(bytes);for _ in 0..10000 {if output_retire.terminal_is_empty(){break}caller.host_turn(|cx|cx.with_original_retirement(|cx|{let grant=cx.retained_grant();let(turn,work)=cx.with_original_effect(grant,|_,effect|output_retire.step(grant.maximum_copy_bytes,effect))?.unwrap();cx.consume_work(work);if let semio_framework_value::RetainedWorkPoll::Complete(result)=turn{cx.consume_retained(result.result?.progress())?}Ok(())})).unwrap()}assert!(output_retire.terminal_is_empty());drop(output_retire);}
  if cancel {pair.mark_closing();}
  assert!(caller.host_turn(|cx|cx.with_original_retirement(|cx|attached.close(&activation,cx))).unwrap());
  assert!(caller.host_turn(|cx|cx.with_original_retirement(|cx|pair.release_gate_source(cx))).unwrap());
  let mut closed=false;for _ in 0..10000 {if caller.host_turn(|cx|cx.with_original_retirement(|cx|carrier.close((1u64<<63)|23,cx))).unwrap(){closed=true;break}}assert!(closed);drop(carrier);
  assert!(pair.close_step().closed);drop(pair);caller.retire_host().unwrap();
 }
}

#[test]
fn cold_carrier_funds_exact_static_cancel_and_partial_retirement() {
 for cancel in [false,true] {
  let mut caller=fixture::OriginalFixtureCaller::admit().unwrap();let mut owner=carrier::ColdFaultCarrier::new();
  for _ in 0..20 {if caller.host_turn(|cx|owner.prepare(71,cx)).unwrap(){break}}
  const TEXT:&[u8]=b"cold-pair.load-cancelled";
  assert!(!caller.host_turn(|cx|cx.with_original_retirement(|cx|owner.write_literal(71,TEXT,cx))).unwrap());
  caller.host_turn(|cx|{let denied=semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:0,..cx.retained_grant()};cx.with_retained_loan(denied,|cx|cx.with_original_retirement(|cx|{assert!(!owner.write_literal(71,TEXT,cx)?);Ok(())}))}).unwrap();
  caller.host_turn(|cx|{assert!(owner.write_literal(71,b"different",cx).is_err());Ok(())}).unwrap();
  if cancel {caller.host_turn(|cx|{let partial=semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:std::mem::size_of::<usize>()+3,..cx.retained_grant()};cx.with_retained_loan(partial,|cx|cx.with_original_retirement(|cx|{assert!(!owner.write_literal(71,TEXT,cx)?);Ok(())}))}).unwrap();}
  if !cancel {
   let mut complete=false;for _ in 0..100 {if caller.host_turn(|cx|cx.with_original_retirement(|cx|owner.write_literal(71,TEXT,cx))).unwrap(){complete=true;break}}assert!(complete);
   let mut out=None;assert!(caller.host_turn(|cx|cx.with_original_retirement(|cx|owner.take_bytes(71,&mut out,cx))).unwrap());let result=out.take().unwrap();assert_eq!(result,TEXT);
   let mut retire=semio_framework_value::retirement::controlled::ControlledRetirement::retain(result);for _ in 0..10000 {if retire.terminal_is_empty(){break}caller.host_turn(|cx|cx.with_original_retirement(|cx|{let grant=cx.retained_grant();let(turn,work)=cx.with_original_effect(grant,|_,effect|retire.step(grant.maximum_copy_bytes,effect))?.unwrap();cx.consume_work(work);if let semio_framework_value::RetainedWorkPoll::Complete(result)=turn{cx.consume_retained(result.result?.progress())?}Ok(())})).unwrap()}assert!(retire.terminal_is_empty());drop(retire);
  }
  let mut closed=false;for _ in 0..10000 {if caller.host_turn(|cx|cx.with_original_retirement(|cx|owner.close(71,cx))).unwrap(){closed=true;break}}assert!(closed);drop(owner);caller.retire_host().unwrap();
 }
}
