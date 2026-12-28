//! 🧪️ Complete lifecycle source ownership and original-context laws use the neutral corpus.
use super::*;
use semio_framework::{FaultCode,FaultOrigin};
use semio_framework_job::{Generation,OperationId,StepBudget,root_cancel_token};
use semio_framework_value::{ValueRefusalKind,retirement::controlled::ControlledRetirement};
fn corpus()->serde_json::Value{serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap()}
fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:3,maximum_capacity_bytes:262144,maximum_release_bytes:262144,maximum_depth:128}}
fn source(kind:&str,corpus:&serde_json::Value,progress:RetainedCloneProgress)->PluginLifecycleFailure{
 if kind=="fault"{let mut fault=Fault::new(FaultOrigin::Plugin,FaultCode::new(corpus["fault"]["code"].as_str().unwrap()),corpus["fault"]["message"].as_str().unwrap()).with_retained_progress(progress);fault.causes.push(semio_framework_diagnostic::FaultCause{message:corpus["fault"]["cause"].as_str().unwrap().into(),code:None,retained_progress:None});fault.into()}else{ValueError::new(ValueRefusalKind::UnsupportedOwner,corpus["value"]["message"].as_str().unwrap()).with_retained_progress(progress).into()}
}
fn pointer(source:&PluginLifecycleFailure)->*const u8{match &source.primary{PluginLifecyclePrimary::Fault(fault)=>fault.message.as_ptr(),PluginLifecyclePrimary::Value(error)=>error.message.as_ptr(),PluginLifecyclePrimary::Domain(original)=>original.message().as_ptr(),PluginLifecyclePrimary::Receiving(original)=>original.message().as_ptr(),PluginLifecyclePrimary::NativeSource(original)=>original.message().as_ptr(),PluginLifecyclePrimary::Retirement(original)=>original.primary().or(original.work_refusal()).or(original.receipt_refusal()).expect("retirement cause").message.as_ptr(),PluginLifecyclePrimary::RetirementReceiving(original)=>original.receiving_primary.message.as_ptr(),PluginLifecyclePrimary::Original(original)=>original.message().as_ptr()}}
#[test]
fn native_source_failure_round_trip_keeps_original_owner(){
 let message=corpus()["value"]["message"].as_str().unwrap().to_owned();
 let error=ValueError::new(ValueRefusalKind::UnsupportedOwner,message);let address=error.message.as_ptr();
 let outcome=semio_framework_job::OriginalNativeReceivingOutcome{call:Ok(()),source_refusal:None,scope_refusal:Some(error),observation_refusal:None,settlement_refusal:None};
 let turn=semio_framework_job::OriginalTurnFailure::from(semio_framework_job::OriginalTurnPrimary::NativeSource(outcome));
 let lifecycle=PluginLifecycleFailure::from(turn);assert_eq!(pointer(&lifecycle),address);
 let returned:semio_framework_job::OriginalTurnFailure=lifecycle.into();
 let semio_framework_job::OriginalTurnPrimary::NativeSource(outcome)=returned.primary else{panic!("original native source required")};
 assert_eq!(outcome.scope_refusal.unwrap().message.as_ptr(),address);
}
fn close(source:PluginLifecycleFailure,copy:usize)->(usize,usize){
 let(mut owner,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||ControlledRetirement::new(source).unwrap_or_else(|_|panic!("lifecycle failure retirement unsupported")));let(mut born,mut freed)=(heap.requested_bytes,heap.released_bytes);let mut wallet=crate::bounded_ownership::effect_fixture::wallet(); for turn in 0..100000{if owner.terminal_is_empty(){break}let d=owner.next_demand(copy).unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth.max(1)};let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||crate::bounded_ownership::effect_fixture::run_poll(&mut wallet,grant,|effect|owner.step(grant.maximum_copy_bytes,effect)));let progress=step.result.unwrap().progress();assert!(progress.fits(grant));assert_eq!((heap.requested_bytes,heap.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));born+=heap.requested_bytes;freed+=heap.released_bytes;assert!(turn<99999)}assert!(owner.terminal_is_empty());let(_,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||drop(owner));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));(born,freed)
}

/// 🪢️ Both original error kinds preserve their exact body, causes and separately owned receipt refusal.
#[test]
fn original_lifecycle_whole_primary_and_raw_failure_debit_once(){
 let corpus=corpus();for kind in corpus["primaryTypes"].as_array().unwrap(){for copy in [1,3,64]{let((source,source_pointer),initial)=semio_framework_trace::observe_heap_allocations_on_this_thread(||{let source=source(kind.as_str().unwrap(),&corpus,RetainedCloneProgress{copied_items:1,copied_bytes:4,..Default::default()});let pointer=pointer(&source);(source,pointer)});let mut receipt=Default::default();let mut sequence=0;let mut cx=StepContext::new(OperationId(17),Generation(9),StepBudget::new(2,12345,grant()),root_cancel_token(),||Some(1),&mut sequence,&mut receipt);
  let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||original_lifecycle_step(&mut cx,grant(),RetirementDemand::default(),|_,_|Err(source)));let failure=result.unwrap_err();assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(pointer(&failure),source_pointer);assert_eq!(failure.retained_progress(),cx.retained_progress());assert_eq!(cx.retained_progress().copied_bytes,4);assert_eq!(cx.fuel_remaining(),1);let refusal=failure.receipt_refusal.as_ref().unwrap();assert_eq!(refusal.kind,ValueRefusalKind::InvariantViolated);assert_eq!(refusal.retained_progress(),failure.retained_progress());if let PluginLifecyclePrimary::Fault(fault)=&failure.primary{assert_eq!(fault.code.0,corpus["fault"]["code"].as_str().unwrap());assert_eq!(fault.causes[0].message,corpus["fault"]["cause"].as_str().unwrap())}let(born,freed)=close(failure,copy);assert_eq!(initial.requested_bytes+born,initial.released_bytes+freed);
 }}
}

/// 🚦️ Every denied currency, work grant and original deadline preserves the actual source with zero System effects.
#[test]
fn original_lifecycle_denials_preserve_original_source_and_upper_loan(){
 let corpus=corpus();let(source,initial)=semio_framework_trace::observe_heap_allocations_on_this_thread(||source("fault",&corpus,Default::default()));let source_pointer=pointer(&source);let mut held=Some(source);let mut sequence=0;let demand=RetirementDemand{copy_bytes:3,capacity_bytes:7,release_bytes:11,depth:2};let full=grant();
 for axis in corpus["denials"].as_array().unwrap(){let axis=axis.as_str().unwrap();let mut loan=full;match axis{"items"=>loan.maximum_items=0,"copy"=>loan.maximum_copy_bytes=2,"capacity"=>loan.maximum_capacity_bytes=6,"release"=>loan.maximum_release_bytes=10,"depth"=>loan.maximum_depth=1,_=>{}}let mut receipt=Default::default();let mut cx=StepContext::new(OperationId(17),Generation(9),StepBudget::new(if axis=="work"{0}else{1},if axis=="deadline"{0}else{12345},full),root_cancel_token(),||Some(1),&mut sequence,&mut receipt);let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||original_lifecycle_step(&mut cx,loan,demand,|_,_|{drop(held.take());panic!("denied lifecycle body ran")}));assert_eq!(result.unwrap().progress(),Some(Default::default()));assert_eq!(cx.retained_progress(),Default::default());assert_eq!(pointer(held.as_ref().unwrap()),source_pointer);assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));}
 let mut receipt=Default::default();let mut cx=StepContext::new(OperationId(17),Generation(9),StepBudget::new(1,12345,full),root_cancel_token(),||Some(1),&mut sequence,&mut receipt);let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||original_lifecycle_step(&mut cx,full,Default::default(),|_,actual|{assert_eq!(actual.maximum_items,1);Ok((PluginLifecycleStep::Progress(Default::default()),false))}));assert_eq!(step.unwrap().progress(),Some(Default::default()));assert_eq!(cx.fuel_remaining(),0);assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));let(born,freed)=close(held.take().unwrap(),3);assert_eq!(initial.requested_bytes+born,initial.released_bytes+freed);
}

/// 🤝️ A nested producer receives the original context and its physical effects remain posted exactly once.
#[test]
fn original_lifecycle_adopts_nested_context_receipt_without_second_debit(){
 let mut sequence=0;for failed in [false,true]{let progress=RetainedCloneProgress{copied_items:1,copied_bytes:3,..Default::default()};let source=source("value",&corpus(),progress);let source_pointer=pointer(&source);let mut source=Some(source);let mut receipt=Default::default();let mut cx=StepContext::new(OperationId(17),Generation(9),StepBudget::new(2,12345,grant()),root_cancel_token(),||Some(1),&mut sequence,&mut receipt);
  let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||original_lifecycle_step(&mut cx,grant(),Default::default(),|original,loan|{assert_eq!((original.operation().0,original.generation().0),(17,9));assert_eq!(loan.maximum_items,1);original.consume_fuel(1);original.consume_retained(progress).unwrap();if failed{Err(source.take().unwrap())}else{Ok((PluginLifecycleStep::Progress(progress),false))}}));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(cx.retained_progress(),progress);assert_eq!(cx.fuel_remaining(),1);if failed{let failure=result.unwrap_err();assert_eq!(pointer(&failure),source_pointer);assert!(failure.receipt_refusal.is_none());close(failure,3);}else{assert_eq!(result.unwrap().progress(),Some(progress));close(source.take().unwrap(),3);}
 }
}

/// 🔒️ A lifecycle step runs on a context narrowed to its loan, so a second posted item is refused inside the step and the step itself fails typed instead of spending the whole-turn grant.
#[test]
fn original_lifecycle_step_cannot_reach_the_whole_turn_grant(){
 let mut sequence=0;let whole=RetainedCloneGrant{maximum_items:4,..grant()};let one=RetainedCloneProgress{copied_items:1,..Default::default()};let mut receipt=Default::default();
 let mut cx=StepContext::new(OperationId(17),Generation(9),StepBudget::new(2,12345,whole),root_cancel_token(),||Some(1),&mut sequence,&mut receipt);
 let result=original_lifecycle_step(&mut cx,grant(),Default::default(),|same,loan|{assert_eq!(same.retained_grant().maximum_items,loan.maximum_items);same.consume_retained(one).unwrap();let second=same.consume_retained(one);assert!(second.is_err());Ok((PluginLifecycleStep::Progress(one),false))});
 assert!(result.is_err(),"an over-posting step never succeeds");assert_eq!(cx.retained_progress().copied_items,2);
}

/// 🚧️ The terminal-frame guard admits frames up to the 64 KiB bound, refuses one byte more and a 1.6 MB frame as oversized, and keeps an absent quote unadmitted.
#[test]
fn terminal_frame_guard_refuses_frames_above_the_close_release_bound(){
 let maximum=TERMINAL_FRAME_GUARD_BYTES;
 assert_eq!(checked_work_frame_bytes(Some(0)),Ok(0));assert_eq!(checked_work_frame_bytes(Some(maximum)),Ok(maximum));
 assert_eq!(checked_work_frame_bytes(Some(maximum+1)),Err(WorkFrameRefusal::Oversized));assert_eq!(checked_work_frame_bytes(Some(1_675_904)),Err(WorkFrameRefusal::Oversized));
 assert_eq!(checked_work_frame_bytes(None),Err(WorkFrameRefusal::Unadmitted));
 assert_work_frame_fits::<[u8;1024]>();assert!(std::panic::catch_unwind(assert_work_frame_fits::<[u8;65537]>).is_err());
}

/// 🔄️ Job and lifecycle boundaries transfer both complete original owners without replacing their storage.
#[test]
fn original_lifecycle_job_pair_transfer_preserves_both_owned_pointers(){
 let corpus=corpus();for kind in ["fault","value"]{
  let mut failure=source(kind,&corpus,Default::default());
  failure.receipt_refusal=Some(ValueError::new(ValueRefusalKind::InvariantViolated,corpus["independentRefusals"]["receipt"].as_str().unwrap()));
  failure.context_refusal=Some(ValueError::new(ValueRefusalKind::InvariantViolated,corpus["independentRefusals"]["context"].as_str().unwrap()));
  failure.work_refusal=Some(ValueError::new(ValueRefusalKind::WorkLimit,corpus["independentRefusals"]["work"].as_str().unwrap()));
  let pointers=(pointer(&failure),failure.receipt_refusal.as_ref().unwrap().message.as_ptr(),failure.context_refusal.as_ref().unwrap().message.as_ptr(),failure.work_refusal.as_ref().unwrap().message.as_ptr());
  let(failure,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||{let job:semio_framework_job::OriginalTurnFailure=failure.into();PluginLifecycleFailure::from(job)});
  assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
  assert_eq!((pointer(&failure),failure.receipt_refusal.as_ref().unwrap().message.as_ptr(),failure.context_refusal.as_ref().unwrap().message.as_ptr(),failure.work_refusal.as_ref().unwrap().message.as_ptr()),pointers);
  assert_eq!(failure.work_refusal.as_ref().unwrap().message,corpus["independentRefusals"]["work"].as_str().unwrap());close(failure,3);
 }
}

/// 🪡️ An actual receiving scope hands its producer error back raw, and a refused receipt joins it without copying it.
#[test]
fn original_receiving_refusal_keeps_the_raw_semantic_owner(){
 let stock=RetainedCloneGrant{maximum_items:1000000,maximum_copy_bytes:4194304,maximum_capacity_bytes:4194304,maximum_release_bytes:4194304,maximum_depth:128};
 let original=source("value",&corpus(),Default::default());let original_pointer=pointer(&original);let PluginLifecyclePrimary::Value(error)=original.primary else{unreachable!("the value source keeps a value primary")};
 let mut held=Some(error);let mut out=None;let mut paired=None;
 let mut caller=semio_framework_job::OriginalJobFixtureCaller::admit(OperationId(97533),Generation(18),stock,close_clock,600000000,1000000);let mut decoder=caller.admitted_decoder();
 caller.turn_with_decoder(stock,&mut decoder,|cx|{
  let issued=cx.retained_grant();
  let ran=cx.with_native_receiving(&mut out,|_,_|Err(held.take().unwrap()))?;assert!(ran);
  let mut invalid=issued;invalid.maximum_depth+=1;
  let receipt=cx.consume_receiving_retained(invalid,Default::default());
  assert!(receipt.is_err());
  let error=out.take().expect("the refused scope keeps its outcome").call.err().expect("the producer error is retained").operation.expect("the raw producer error");
  let(failure,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||PluginLifecyclePrimary::Value(error).with_receiving_receipt(receipt));
  assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(pointer(&failure),original_pointer);assert!(failure.receipt_refusal.is_some());assert!(failure.context_refusal.is_none()&&failure.work_refusal.is_none());
  paired=Some(failure);Ok(())
 }).unwrap();
 while !decoder.terminal_is_empty(){caller.turn(stock,|cx|{decoder.close_on_source(cx)?;Ok(())}).unwrap();}
 let(born,freed)=close(paired.unwrap(),stock.maximum_copy_bytes);assert!(freed>born,"the paid close releases the raw owner it kept");
 caller.retire(stock);
}

thread_local!{static CLOSE_CLOCK:std::cell::Cell<u64>=const{std::cell::Cell::new(1)};}
fn close_clock()->Option<u64>{Some(CLOSE_CLOCK.get())}
#[test]
fn original_lifecycle_expired_deadline_needs_actual_paid_retirement_permission(){
    CLOSE_CLOCK.set(1);let stock=RetainedCloneGrant{maximum_items:32,maximum_copy_bytes:65536,..grant()};let mut caller=semio_framework_job::OriginalJobFixtureCaller::admit(OperationId(97532),Generation(18),stock,close_clock,100,10000);CLOSE_CLOCK.set(101);let demand=RetirementDemand{copy_bytes:3,depth:1,..Default::default()};let progress=RetainedCloneProgress{copied_items:1,copied_bytes:3,..Default::default()};
    caller.turn(stock,|cx|{let before=cx.retained_progress();let ordinary=original_lifecycle_step(cx,stock,demand,|_,_|panic!("expired semantic lifecycle ran")).map_err(semio_framework_job::OriginalTurnFailure::from)?;assert_eq!(ordinary.progress(),Some(Default::default()));assert_eq!(cx.retained_progress(),before);cx.with_original_retirement(|cx|{let paid=original_lifecycle_step(cx,stock,demand,|_,_|Ok((PluginLifecycleStep::Complete(progress),true))).map_err(semio_framework_job::OriginalTurnFailure::from)?;assert_eq!(paid.progress(),Some(progress));Ok(())})}).unwrap();caller.retire(stock);CLOSE_CLOCK.set(1);
}

#[test]
fn original_lifecycle_retirement_roundtrip_preserves_nested_owners(){
 let primary=ValueError::new(ValueRefusalKind::InvalidValue,"outer original");
 let child=ValueError::new(ValueRefusalKind::WorkLimit,"nested original");
 let child_pointer=child.message.as_ptr();
 let nested=semio_framework_value::OriginalRetirementFailure::from_owned_parts(Some(primary),None,None,None,Some(Box::new(semio_framework_value::OriginalRetirementFailure::from_primary(child))),None);
 let outer_pointer=nested.primary().unwrap().message.as_ptr();
 let lifecycle:PluginLifecycleFailure=nested.into();
 let(job,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||semio_framework_job::OriginalTurnFailure::from(lifecycle));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
 let(lifecycle,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||PluginLifecycleFailure::from(job));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
 let PluginLifecyclePrimary::Retirement(original)=&lifecycle.primary else{panic!("retirement owner was flattened")};
 assert_eq!(original.primary().unwrap().message.as_ptr(),outer_pointer);assert_eq!(original.child().unwrap().primary().unwrap().message.as_ptr(),child_pointer);
 close(lifecycle,3);
}

/// 🧮️ A denied original owner turn consumes no work; admitted turns consume their actual selected work.
#[test]
fn original_quoted_typed_owner_denial_and_paid_work(){
 let stock=RetainedCloneGrant{maximum_items:32,maximum_copy_bytes:65536,..grant()};
 let mut caller=semio_framework_job::OriginalJobFixtureCaller::admit(OperationId(97534),Generation(19),stock,close_clock,100,10000);
 let cases=corpus();let denied_case=&cases["typedOwnerWork"][0];let paid_case=&cases["typedOwnerWork"][1];
 let mut source=Some(String::from("original material"));let pointer=source.as_ref().unwrap().as_ptr();let mut active=None;
 let denied=RetainedCloneGrant{maximum_items:0,..stock};
 caller.turn(denied,|cx|cx.with_original_retirement(|cx|{let before=cx.fuel_remaining();let demand=crate::bounded_ownership::plugin_typed_owner_demand(&source,&active,stock.maximum_copy_bytes)?;let step=semio_framework_job::close_original_effect_step(cx,demand,|effect|crate::bounded_ownership::plugin_typed_owner_original(&mut source,&mut active,effect))?;assert_eq!(step.progress(),Default::default());assert_eq!(before-cx.fuel_remaining(),denied_case["fuelDebit"].as_u64().unwrap());assert_eq!(source.as_ref().unwrap().as_ptr(),pointer);Ok(())})).unwrap();
 let mut observed_paid=false;
 for _ in 0..100000{if source.is_none()&&active.is_none(){break}caller.turn(stock,|cx|cx.with_original_retirement(|cx|{let before=cx.fuel_remaining();let birth=source.is_some()&&active.is_none();let demand=crate::bounded_ownership::plugin_typed_owner_demand(&source,&active,stock.maximum_copy_bytes)?;semio_framework_job::close_original_effect_step(cx,demand,|effect|crate::bounded_ownership::plugin_typed_owner_original(&mut source,&mut active,effect))?;if birth{assert_eq!(before-cx.fuel_remaining(),paid_case["fuelDebit"].as_u64().unwrap())}observed_paid|=cx.fuel_remaining()<before;Ok(())})).unwrap();}
 assert!(source.is_none()&&active.is_none());assert!(observed_paid);caller.retire(stock);
}

/// 🧭️ LAW: only a fault that spent and retained nothing and carries no refusal is a plain refusal, the one a per-operation boundary answers as that operation's own terminal fault; a value refusal, a spent receipt or a refused debit keeps it a turn failure.
#[test]
fn only_a_plain_fault_is_a_plain_refusal(){
 let fault=||Fault::new(FaultOrigin::Framework,FaultCode::new("interactive-job.stale"),"the document changed");
 let plain=PluginLifecycleFailure::from(fault());
 assert_eq!(plain.plain_refusal().map(|fault|fault.code.0.as_str()),Some("interactive-job.stale"));
 let mut spent=PluginLifecycleFailure::from(fault());spent.effects.copied_items=1;
 assert!(spent.plain_refusal().is_none(),"a refusal that spent a receipt is not plain");
 let mut refused=PluginLifecycleFailure::from(fault());refused.receipt_refusal=Some(ValueError::literal(ValueRefusalKind::InvariantViolated,"the debit was refused"));
 assert!(refused.plain_refusal().is_none(),"a refused receipt debit is not plain");
 let value=PluginLifecycleFailure::from(ValueError::literal(ValueRefusalKind::InvariantViolated,"a value refusal"));
 assert!(value.plain_refusal().is_none(),"a value refusal is not a semantic fault");
 std::mem::forget((plain,spent,refused,value));
}

/// 🧭️ LAW (live fault: a cancelled load's cleanup closing a retained schema matcher refused `schema close changed Source or Work`): every lifecycle close effect carries the resident Source's own turn, so a retained matcher closing after a cancel finds the Source its invocation names.
#[test]
fn a_lifecycle_close_effect_carries_the_resident_source_turn(){
 let stock=RetainedCloneGrant{maximum_items:32,maximum_copy_bytes:65536,..grant()};
 let mut caller=semio_framework_job::OriginalJobFixtureCaller::admit(OperationId(97535),Generation(20),stock,close_clock,100,10000);
 caller.turn(stock,|cx|cx.with_original_retirement(|cx|{
  let turn=cx.original_source_turn_identity();assert!(turn.is_some(),"the fixture caller is a resident Source");
  let closed=crate::bounded_ownership::plugin_effect_close::<PluginLifecycleFailure>(cx,stock,|effect|{assert_eq!(effect.work_source_turn(),turn,"plugin_effect_close effect");Ok(semio_framework_value::RetainedCloneStep::Progress(Default::default()))}).unwrap();
  assert_eq!(closed.progress(),Default::default());
  Ok(())
 })).unwrap();
 caller.retire(stock);
}

/// 🧭️ LAW (live fault: a returned snapshot's shared custody bound itself to the resident Source's turn and its next step, driven by the plain-result turn helper, ran without any Source: `shared close resumed without a Source turn after binding to one`): the plain-result effect turn carries the resident Source's own turn exactly like the lifecycle close effect.
#[test]
fn a_plain_result_effect_turn_carries_the_resident_source_turn(){
 let stock=RetainedCloneGrant{maximum_items:32,maximum_copy_bytes:65536,..grant()};
 let mut caller=semio_framework_job::OriginalJobFixtureCaller::admit(OperationId(97536),Generation(20),stock,close_clock,100,10000);
 caller.turn(stock,|cx|cx.with_original_retirement(|cx|{
  let turn=cx.original_source_turn_identity();assert!(turn.is_some(),"the fixture caller is a resident Source");
  let mut ran=false;
  crate::bounded_ownership::plugin_effect_turn::<semio_framework_value::ValueError>(cx,|effect|{ran=true;assert_eq!(effect.work_source_turn(),turn,"plugin_effect_turn effect");Ok(semio_framework_value::RetainedCloneStep::Progress(Default::default()))}).unwrap();
  assert!(ran,"the effect turn ran its closer");
  Ok(())
 })).unwrap();
 caller.retire(stock);
}

/// 🪫️ With no retained item left the effect does not run and nothing is posted; the next funded turn runs it.
#[test]
fn an_exhausted_item_grant_runs_no_effect_and_the_next_turn_does(){
 let mut sequence=0;let mut receipt=Default::default();let whole=grant();
 let mut cx=StepContext::new(OperationId(17),Generation(9),StepBudget::new(1,12345,whole),root_cancel_token(),||Some(1),&mut sequence,&mut receipt);
 let idle=||semio_framework_value::RetainedCloneStep::Progress(Default::default());
 let mut ran=0;
 cx.with_retained_loan(RetainedCloneGrant{maximum_items:0,..whole},|same|{
  let step=plugin_effect_turn::<ValueError>(same,|_|{ran+=1;Ok(idle())})?;
  assert!(matches!(step,semio_framework_value::RetainedCloneStep::Progress(progress) if progress==Default::default()));
  Ok(())
 }).unwrap();
 assert_eq!((ran,cx.retained_progress()),(0,Default::default()));
 plugin_effect_turn::<ValueError>(&mut cx,|_|{ran+=1;Ok(idle())}).unwrap();
 assert_eq!(ran,1);
}
