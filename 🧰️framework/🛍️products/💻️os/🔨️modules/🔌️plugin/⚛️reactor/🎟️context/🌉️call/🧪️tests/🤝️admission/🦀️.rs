//! 🤝️ OS guest publication composes the defining General Actor authority without a reverse source mount.
use super::super as guest_context;
use semio_framework_actor::{ActorGuestPhase,OriginalActorInput,RetainedTurnInput};
use semio_framework_actor::retained_turn::OriginalActorTurnWork;
use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress};
fn observe<T>(body:impl FnOnce()->T)->(T,(usize,usize)){let(value,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(body);(value,(heap.requested_bytes,heap.released_bytes))}
fn assert_delivery_choice(entry:&mut guest_context::OriginalActorGuestEntry,input:&mut RetainedTurnInput,local:bool)->bool{let mut spent=RetainedCloneProgress::default();let call=entry.context.dispatch_step(*input,semio_framework_job::StepBudget::new(input.work.fuel,input.work.absolute_deadline_us,input.grant),&mut spent,one_us,|cx|{cx.select_original_return_acknowledgement(local)?;assert!(cx.select_original_return_acknowledgement(!local).is_err());let switched=if local{false}else{assert!(cx.acknowledge_return_rows_locally().is_err());cx.select_original_return_acknowledgement(false).is_err()};Ok::<bool,semio_framework_job::OriginalTurnFailure>(switched)});let switched=call.result.unwrap();let returned=input.return_original(call.receipt_spent,call.work_units_spent).unwrap();input.epoch+=1;input.grant=returned.remaining;input.work.fuel=returned.remaining_fuel;switched}
#[test]
fn original_plugin_bootstrap_births_table_and_publisher_in_one_chain_under_the_whole_grant(){
 let _serial=semio_ui_contract_values::testkit::ui_arena_serial();
 let law:serde_json::Value=serde_json::from_str(include_str!("ui-funded.json")).unwrap();
 let native=&law["native"];let bytes=native["bytes"].as_u64().unwrap()as usize;
 let stock=RetainedCloneGrant{maximum_items:native["items"].as_u64().unwrap()as usize,maximum_copy_bytes:bytes,maximum_capacity_bytes:bytes,maximum_release_bytes:bytes,maximum_depth:64};let mut input=RetainedTurnInput{operation:8852,generation:1,epoch:1,work:OriginalActorTurnWork{clock_binding:8852,absolute_deadline_us:10000,fuel:native["fuel"].as_u64().unwrap()},grant:stock};let mut entry=guest_context::OriginalActorGuestEntry::new();let mut ready=false;let mut installs=0;
 for _ in 0..256{let call=entry.admit_plugin_step(semio_framework_actor::OriginalJobBudget{input,retained_policy:input.grant,fuel:input.work.fuel,deadline_us:input.work.absolute_deadline_us,cancelled:false},one_us,|_|{installs+=1;Ok(())});assert!(call.result.is_ok());ready=matches!(&call.result,Ok(admission) if admission.ready);if !entry.ui_arena.terminal_is_empty(){assert!(ready);assert!(call.work_units_spent>1);}let returned=input.return_original(call.receipt_spent,call.work_units_spent).unwrap();input.epoch+=1;input.grant=returned.remaining;input.work.fuel=returned.remaining_fuel;if ready{break}}assert!(ready);assert_eq!(installs,1);
 assert_delivery_choice(&mut entry,&mut input,true);for _ in 0..native["maximumRetirementSteps"].as_u64().unwrap(){if entry.terminal_is_empty(){break}let call=entry.close_plugin_step(semio_framework_actor::OriginalJobBudget{input,retained_policy:input.grant,fuel:input.work.fuel,deadline_us:input.work.absolute_deadline_us,cancelled:true});assert!(call.result.is_ok());let returned=input.return_original(call.receipt_spent,call.work_units_spent).unwrap();input.epoch+=1;input.grant=returned.remaining;input.work.fuel=returned.remaining_fuel}assert!(entry.terminal_is_empty());
}

#[test]
fn original_guarded_frame_admission_preserves_paid_bootstrap_and_cleanup(){
 let _serial=semio_ui_contract_values::testkit::ui_arena_serial();let law:serde_json::Value=serde_json::from_str(include_str!("ui-funded.json")).unwrap();let native=&law["native"];let bytes=native["bytes"].as_u64().unwrap()as usize;
 let stock=RetainedCloneGrant{maximum_items:native["items"].as_u64().unwrap()as usize,maximum_copy_bytes:bytes,maximum_capacity_bytes:bytes,maximum_release_bytes:bytes,maximum_depth:64};let mut input=RetainedTurnInput{operation:8854,generation:1,epoch:1,work:OriginalActorTurnWork{clock_binding:8854,absolute_deadline_us:10000,fuel:native["fuel"].as_u64().unwrap()},grant:stock};let mut entry=guest_context::OriginalActorGuestEntry::new();let mut ready=false;
 for _ in 0..256{let call=entry.admit_guarded_frame_step(input,semio_framework_job::StepBudget::new(input.work.fuel,input.work.absolute_deadline_us,input.grant),one_us);assert!(call.result.is_ok());ready=matches!(&call.result,Ok(admission) if admission.ready);let returned=input.return_original(call.receipt_spent,call.work_units_spent).unwrap();input.epoch+=1;input.grant=returned.remaining;input.work.fuel=returned.remaining_fuel;if ready{break}}assert!(ready);
 let switched=assert_delivery_choice(&mut entry,&mut input,false);for _ in 0..native["maximumRetirementSteps"].as_u64().unwrap(){if entry.terminal_is_empty(){break}let call=entry.close_plugin_step(semio_framework_actor::OriginalJobBudget{input,retained_policy:input.grant,fuel:input.work.fuel,deadline_us:input.work.absolute_deadline_us,cancelled:true});assert!(call.result.is_ok());let returned=input.return_original(call.receipt_spent,call.work_units_spent).unwrap();input.epoch+=1;input.grant=returned.remaining;input.work.fuel=returned.remaining_fuel}assert!(entry.terminal_is_empty());assert!(!switched,"guarded acknowledgement was switched to local");
}

#[test]
fn original_core_wire_publisher_is_ready_in_the_first_paid_bootstrap_borrow(){
 use semio_framework_job::StepBudget;
 let law:serde_json::Value=serde_json::from_str(include_str!("core-wire-birth.json")).unwrap();
 let stock:RetainedCloneGrant=serde_json::from_value(law["grant"].clone()).unwrap();
 let mut input=RetainedTurnInput{operation:law["operation"].as_u64().unwrap(),generation:law["generation"].as_u64().unwrap(),epoch:1,work:OriginalActorTurnWork{clock_binding:8853,absolute_deadline_us:law["deadline"].as_u64().unwrap(),fuel:law["fuel"].as_u64().unwrap()},grant:stock};
 let clock=||Some(1);
 let budget=|input:RetainedTurnInput|StepBudget::new(input.work.fuel,input.work.absolute_deadline_us,input.grant);
 let next=|input:&mut RetainedTurnInput,spent,work|{
  let returned=input.return_original(spent,work).unwrap();
  input.epoch+=1;
  input.grant=returned.remaining;
  input.work.fuel=returned.remaining_fuel;
 };
 let mut entry=guest_context::OriginalActorGuestEntry::new();
 for _ in 0..64{
  if entry.context.is_ready(){break}
  let call=entry.admit_step(input,budget(input),clock);
  assert!(call.result.is_ok());
  next(&mut input,call.receipt_spent,call.work_units_spent);
 }
 assert!(entry.context.is_ready());
 entry.context.begin_pending_context(input).unwrap();
 let mut spent=RetainedCloneProgress::default();
 let call=entry.context.dispatch_core_wire_step(input,budget(input),&mut spent,clock,true,|cx|cx.admit_original_escrow_publisher());
 assert_eq!(call.result.unwrap(),law["expected"]["publisherReadyOnFirstBorrow"].as_bool().unwrap());
 assert_eq!(call.receipt_spent.retained_capacity_bytes>0&&call.work_units_spent>0,law["expected"]["receiptHasPhysicalEffects"].as_bool().unwrap());
 next(&mut input,call.receipt_spent,call.work_units_spent);
 let mut last_start=0;
 for copy_bytes in law["dispatchCopyBytes"].as_array().unwrap(){
  let copy_bytes=usize::try_from(copy_bytes.as_u64().unwrap()).unwrap();
  let mut spent=RetainedCloneProgress::default();
  let mut observed=None;
  let call=entry.context.dispatch_core_wire_step(input,budget(input),&mut spent,clock,false,|cx| {
   let start=cx.original_call_start_progress().unwrap().copied_bytes;
   let before=cx.retained_progress().copied_bytes;
   cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:copy_bytes,..Default::default()})?;
   cx.consume_fuel(1);
   observed=Some((start,before,cx.retained_progress().copied_bytes));
   Ok::<(),semio_framework_job::OriginalTurnFailure>(())
  });
  call.result.unwrap();
  let (start,before,end)=observed.unwrap();
  assert!(start>last_start);
  assert_eq!(end-before,copy_bytes);
  assert_eq!(end-start,call.receipt_spent.copied_bytes);
  last_start=start;
  next(&mut input,call.receipt_spent,call.work_units_spent);
 }
 for _ in 0..1024{
  if entry.terminal_is_empty(){break}
  let call=entry.close_plugin_step(semio_framework_actor::OriginalJobBudget{input,retained_policy:input.grant,fuel:input.work.fuel,deadline_us:input.work.absolute_deadline_us,cancelled:true});
  assert!(call.result.is_ok());
  next(&mut input,call.receipt_spent,call.work_units_spent);
 }
 assert!(entry.terminal_is_empty());
}

fn one_us()->Option<u64>{Some(1)}
#[test]
fn original_plugin_publisher_receipt_failure_retains_complete_cause(){
 let _serial=semio_ui_contract_values::testkit::ui_arena_serial();
 use semio_framework_job::StepBudget;
 fn next(input:&mut RetainedTurnInput,spent:RetainedCloneProgress,work:u64){let returned=input.return_original(spent,work).unwrap();input.epoch+=1;input.grant=returned.remaining;input.work.fuel=returned.remaining_fuel;}
 let stock=RetainedCloneGrant{maximum_items:4096,maximum_copy_bytes:1048576,maximum_capacity_bytes:1048576,maximum_release_bytes:1048576,maximum_depth:64};let mut input=RetainedTurnInput{operation:8850,generation:1,epoch:1,work:OriginalActorTurnWork{clock_binding:8850,absolute_deadline_us:10000,fuel:10000},grant:stock};let mut entry=guest_context::OriginalActorGuestEntry::new();
 for _ in 0..64{if entry.context.is_ready(){break}let q=RetainedCloneGrant{maximum_items:1,..input.grant};let call=entry.admit_step(input,semio_framework_job::StepBudget::new(input.work.fuel,input.work.absolute_deadline_us,q),one_us);assert!(call.result.is_ok());next(&mut input,call.receipt_spent,call.work_units_spent)}assert!(entry.context.is_ready());
 let birth_items=semio_framework_job::OriginalJobFixtureCaller::table_birth().maximum_items; let birth=|entry:&mut guest_context::OriginalActorGuestEntry,input:RetainedTurnInput,q:RetainedCloneGrant|{let mut receipt=RetainedCloneProgress::default();let(call,heap)=observe(||entry.context.dispatch_step(input,StepBudget::new(input.work.fuel,input.work.absolute_deadline_us,q),&mut receipt,one_us,|cx|->Result<bool,semio_framework_job::OriginalTurnFailure>{cx.select_original_return_acknowledgement(true)?;if !cx.admit_original_core_wire_delivery()?{return Ok(false)}cx.admit_original_return_table()?;let present=semio_framework_job::testkit::return_table_present(cx);Ok(present)}));(call.result.unwrap(),call.receipt_spent,call.work_units_spent,heap)}; let mut table=false;let mut unstarted=false;for _ in 0..64{let below=RetainedCloneGrant{maximum_items:birth_items-1,..input.grant};let(present,spent,work,heap)=birth(&mut entry,input,below);assert!(!present,"one item below the table birth quote must not birth the table");assert_eq!(heap,(spent.retained_capacity_bytes,spent.released_bytes));let idle=spent==RetainedCloneProgress::default()&&work==0;if idle{assert_eq!(heap,(0,0))}next(&mut input,spent,work);let q=RetainedCloneGrant{maximum_items:birth_items,..input.grant};let(present,spent,work,heap)=birth(&mut entry,input,q);assert_eq!(heap,(spent.retained_capacity_bytes,spent.released_bytes));unstarted|=idle&&spent.retained_capacity_bytes>0;table=present;next(&mut input,spent,work);if table{break}}assert!(table);assert!(unstarted,"the table birth must start only at its quote: a grant one item below it spends nothing");
 for _ in 0..1024{if entry.terminal_is_empty(){break}let call=entry.close_plugin_step(semio_framework_actor::OriginalJobBudget{input,retained_policy:input.grant,fuel:input.work.fuel,deadline_us:input.work.absolute_deadline_us,cancelled:true});assert!(call.result.is_ok());next(&mut input,call.receipt_spent,call.work_units_spent)}assert!(entry.terminal_is_empty());
 let law:serde_json::Value=serde_json::from_str(include_str!("ui-funded.json")).unwrap();
 let native=&law["native"];let bytes=native["bytes"].as_u64().unwrap()as usize;
 let stock=RetainedCloneGrant{maximum_items:native["items"].as_u64().unwrap()as usize,maximum_copy_bytes:bytes,maximum_capacity_bytes:bytes,maximum_release_bytes:bytes,maximum_depth:64};
 let mut input=RetainedTurnInput{operation:8851,generation:1,epoch:1,work:OriginalActorTurnWork{clock_binding:8851,absolute_deadline_us:10000,fuel:native["fuel"].as_u64().unwrap()},grant:stock};let mut entry=guest_context::OriginalActorGuestEntry::new();for _ in 0..64{if entry.context.is_ready(){break}let q=RetainedCloneGrant{maximum_items:1,..input.grant};let call=entry.admit_step(input,StepBudget::new(input.work.fuel,input.work.absolute_deadline_us,q),one_us);assert!(call.result.is_ok());next(&mut input,call.receipt_spent,call.work_units_spent)}assert!(entry.context.is_ready());
 let q=RetainedCloneGrant{maximum_items:1,..input.grant};let requested=entry.admit_plugin_step(semio_framework_actor::OriginalJobBudget{input,retained_policy:q,fuel:input.work.fuel,deadline_us:input.work.absolute_deadline_us,cancelled:false},one_us,|_|Ok(()));assert!(matches!(requested.result,Ok(ref admission) if !admission.ready));next(&mut input,requested.receipt_spent,requested.work_units_spent);
 semio_framework_job::testkit::set_publisher_birth_receipt_refusal(true);let mut failed=false;for _ in 0..64{let call=entry.admit_plugin_step(semio_framework_actor::OriginalJobBudget{input,retained_policy:input.grant,fuel:input.work.fuel,deadline_us:input.work.absolute_deadline_us,cancelled:false},one_us,|_|Ok(()));if call.result.is_err(){assert!(call.receipt_spent.retained_capacity_bytes>0, "publisher failure: {:?}, work: {}", call.result, call.work_units_spent);failed=true;}else{assert!(matches!(call.result,Ok(ref admission) if !admission.ready));}next(&mut input,call.receipt_spent,call.work_units_spent);if failed{break}}assert!(failed,"publisher refusal must be observed");let retained=entry.original_job_refusal().expect("complete original publisher refusal") as *const _;assert!(entry.original_job_refusal().unwrap().primary_value().is_some());
 let q=RetainedCloneGrant{maximum_items:1,..input.grant};let retry=entry.admit_plugin_step(semio_framework_actor::OriginalJobBudget{input,retained_policy:q,fuel:input.work.fuel,deadline_us:input.work.absolute_deadline_us,cancelled:false},one_us,|_|Ok(()));assert!(retry.result.is_err());assert_eq!(retry.receipt_spent,RetainedCloneProgress::default());assert_eq!(entry.original_job_refusal().unwrap() as *const _,retained);next(&mut input,retry.receipt_spent,retry.work_units_spent);
 let mut binding=None;let mut receipt=RetainedCloneProgress::default();let call=entry.dispatch_cleanup_value_step(input,StepBudget::new(input.work.fuel,input.work.absolute_deadline_us,input.grant),&mut receipt,one_us,|cx|cx.with_original_retirement(|cx|{cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<Option<semio_framework_job::OriginalSourceBinding>>(),..Default::default()})?;cx.consume_fuel(1);binding=Some(semio_framework_job::OriginalSourceBinding::borrow(cx));Ok::<_,semio_framework_job::OriginalTurnFailure>(true)}));assert!(matches!(call.result,Ok(true)),"cleanup dispatch: {:?}, cause {:?}, spent {:?}, work {}",call.result,entry.original_cleanup_refusal(),call.receipt_spent,call.work_units_spent);next(&mut input,call.receipt_spent,call.work_units_spent);
 let mut descriptor=None;for _ in 0..4096{if descriptor.is_some(){break}let mut receipt=RetainedCloneProgress::default();let call=entry.publish_failure_into(input,StepBudget::new(input.work.fuel,input.work.absolute_deadline_us,input.grant),&mut receipt,one_us,binding.unwrap(),&mut descriptor);assert!(call.result.is_ok());next(&mut input,call.receipt_spent,call.work_units_spent)}let mut descriptor=descriptor.unwrap();let step=descriptor.acknowledge(input.grant).result.unwrap();next(&mut input,step.progress(),0);assert!(descriptor.is_acknowledged());drop(descriptor);super::fixed_receipt::tests::acknowledge_value_fault(&mut entry,&mut input,one_us);
 for _ in 0..1024{if entry.terminal_is_empty(){break}let q=RetainedCloneGrant{maximum_items:1,..input.grant};let call=entry.close_plugin_step(semio_framework_actor::OriginalJobBudget{input,retained_policy:q,fuel:input.work.fuel,deadline_us:input.work.absolute_deadline_us,cancelled:true});assert!(call.result.is_ok());next(&mut input,call.receipt_spent,call.work_units_spent)}assert!(entry.terminal_is_empty());
}

