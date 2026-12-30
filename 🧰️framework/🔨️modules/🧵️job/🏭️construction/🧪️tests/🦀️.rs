//! 🧫️ The lower native gate consumes the same neutral axes and authentic fixture roots.
use semio_framework_value_testing_allocator as _;
use semio_framework_test_fixtures::fixture_text;
use super::*;
use crate::OriginalSourceBinding;
use crate::{OriginalJobFixtureCaller,OriginalJobDecodeOwner};
#[path="🧪️cancelled-recovery/🦀️.rs"]
mod cancelled_recovery;
#[test]
fn vacant_admission_fields_fit_one_turn_and_remain_safe_at_each_partial_cut(){
 for cut in 0..=OriginalConstructionAdmission::EMPTY_FIELD_COUNT{
  let mut storage=Box::<OriginalConstructionAdmission>::new_uninit();
  for index in 0..cut{
   let demand=OriginalConstructionAdmission::empty_field_demand(index).unwrap();
   assert!(demand.copy_bytes+std::mem::size_of::<(usize,usize)>()<=32768,"admission field {index}: {demand:?}");
   unsafe{OriginalConstructionAdmission::initialize_empty_field(storage.as_mut_ptr(),index,demand.copy_bytes).unwrap()};
  }
  if cut==OriginalConstructionAdmission::EMPTY_FIELD_COUNT{let admission=unsafe{storage.assume_init()};assert!(admission.terminal_is_empty());drop(admission)}else{drop(storage)}
 }
}
fn stock()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:100_000,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:128}}
fn clock()->Option<u64>{Some(1)}
fn finish(caller:&mut OriginalJobFixtureCaller,decoder:&mut OriginalJobDecodeOwner){for _ in 0..10000{if decoder.terminal_is_empty(){return}caller.turn(stock(),|cx|cx.with_original_retirement(|cx|{let demand=decoder.retirement_demands(cx.retained_grant().maximum_copy_bytes)?;decoder.close_on_source(cx)?;Ok(())})).unwrap();}panic!("original construction decoder close must terminate")}
#[test]
fn defining_five_currency_quotes_match_the_language_neutral_cases(){
 let law:serde_json::Value=serde_json::from_str(fixture_text!("../../🏭️construction/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
 for row in law["cases"].as_array().unwrap(){let q=|key:&str,index:usize|row[key][index].as_u64().unwrap()as usize;let demand=OriginalConstructionDemand{items:q("quote",0),copy_bytes:q("quote",1),capacity_bytes:q("quote",2),release_bytes:q("quote",3),depth:q("quote",4)};let grant=RetainedCloneGrant{maximum_items:q("grant",0),maximum_copy_bytes:q("grant",1),maximum_capacity_bytes:q("grant",2),maximum_release_bytes:q("grant",3),maximum_depth:q("grant",4)};assert_eq!(demand.fits(grant),row["accepted"].as_bool().unwrap(),"{}",row["name"]);}
}
#[test]
fn distinct_authentic_roots_with_identical_semantic_ids_do_not_match(){
 let mut original=OriginalJobFixtureCaller::admit(OperationId(71),Generation(3),stock(),clock,u64::MAX,10000);
 let mut foreign=OriginalJobFixtureCaller::admit(OperationId(71),Generation(3),stock(),clock,u64::MAX,10000);
 let binding=original.turn(stock(),|cx|Ok(OriginalSourceBinding::borrow(cx))).unwrap();
 original.turn(stock(),|cx|{assert!(binding.matches(cx));Ok(())}).unwrap();assert_eq!(original.receipt(),Default::default());
 let(result,heap)=observe_heap(||foreign.turn(stock(),|cx|{assert!(!binding.matches(cx));Ok(())}));result.unwrap();assert_eq!(heap,(0,0));assert_eq!(foreign.receipt(),Default::default());
 foreign.retire(stock());original.retire(stock());
}

fn bind(caller:&mut OriginalJobFixtureCaller,decoder:&mut OriginalJobDecodeOwner,admission:&mut OriginalConstructionAdmission){for _ in 0..16{if caller.turn(stock(),|cx|Ok(decoder.admit_step(cx)?)).unwrap(){break}}assert!(decoder.source_loan_admitted());let mut slot=None::<()>;caller.turn_with_decoder(stock(),decoder,|cx|{assert_eq!(admit_original_construction(cx,&mut slot,admission,OriginalConstructionDemand{items:1,copy_bytes:0,capacity_bytes:0,release_bytes:0,depth:1},1,|_,_|panic!("binding does not enter constructor"))?,OriginalConstructionStatus::Pending);Ok(())}).unwrap();assert!(admission.binding.is_some())}
fn retire<T:semio_framework_value::retirement::RetireOwned>(caller:&mut OriginalJobFixtureCaller,original:&mut Option<T>){
 let mut owner=None;
 caller.turn(stock(),|cx|{let bytes=std::mem::size_of::<Option<T>>()+std::mem::size_of::<Option<semio_framework_value::retirement::controlled::ControlledRetirement<T>>>();assert!(construction_metadata(cx,bytes,2)?);owner=Some(semio_framework_value::retirement::controlled::ControlledRetirement::retain(original.take().unwrap()));Ok(())}).unwrap();
 for _ in 0..10000{
  let retirement=owner.as_mut().unwrap();
  if retirement.terminal_is_empty(){break}
  caller.turn(stock(),|cx|cx.with_original_retirement(|cx|{
   let body=cx.retained_grant().maximum_copy_bytes;
   let demand=retirement.next_demand(body)?;
   crate::close_original_effect_step(cx,demand,|effect|retirement.step(body,effect)).map(|_|())
  })).unwrap();
 }
 assert!(owner.as_ref().unwrap().terminal_is_empty(),"original construction output retirement must terminate");
 caller.turn(stock(),|cx|{assert!(construction_metadata(cx,std::mem::size_of_val(&owner),1)?);owner=None;Ok(())}).unwrap();
}
fn close_admission(caller: &mut OriginalJobFixtureCaller, admission: &mut OriginalConstructionAdmission) {
    for _ in 0..16 {
        if admission.terminal_is_empty() { return; }
        let demand = admission.close_demand();
        let items = admission.close_items();
        let grant = RetainedCloneGrant { maximum_items: items, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
        caller.turn(stock(), |cx| cx.with_retained_loan(grant, |cx| cx.with_original_retirement(|cx| {
            let before = cx.retained_progress().copied_items;
            admission.close_step(cx)?;
            assert_eq!(cx.retained_progress().copied_items - before, items);
            Ok(())
        }))).unwrap();
    }
    panic!("construction control close must terminate under its exact quote");
}
#[test]
fn over_quote_preserves_the_born_candidate_and_actual_original_decoder_receipt(){
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(73),Generation(5),stock(),clock,u64::MAX,200000);let mut decoder=OriginalJobDecodeOwner::empty();let mut admission=OriginalConstructionAdmission::default();bind(&mut caller,&mut decoder,&mut admission);let mut output:Option<Box<[u8;70000]>>=None;
 let demand=OriginalConstructionDemand{items:1,copy_bytes:70000,capacity_bytes:69999,release_bytes:0,depth:1};
 let before=caller.cumulative_receipt();let(mut requested,mut released)=(0,0);let mut result=Ok(OriginalConstructionStatus::Pending);for _ in 0..16{let(turn,heap)=observe_heap(||caller.turn_with_decoder(stock(),&mut decoder,|cx|admit_original_construction(cx,&mut output,&mut admission,demand,1,|_,actual|{let value=Box::new([7;70000]);*actual=Some(70000);semio_framework_value::RetainedWorkOutcome::<_,ValueError>{result:Ok((value,RetainedCloneProgress{copied_items:1,copied_bytes:70000,retained_capacity_bytes:70000,..Default::default()})),work:1}})));requested+=heap.0;released+=heap.1;result=turn;if !matches!(result,Ok(OriginalConstructionStatus::Pending)){break}}
 assert_eq!(result.unwrap(),OriginalConstructionStatus::Failed);assert!(admission.is_failed());let failure=admission.child.as_ref().unwrap().as_ref().unwrap_err();assert!(failure.allocation_failure.is_some()||failure.native_allocation.is_some());assert_eq!(decoder.owned_bytes(),demand.capacity_bytes);let after=caller.cumulative_receipt();assert_eq!((after.retained_capacity_bytes-before.retained_capacity_bytes,after.released_bytes-before.released_bytes),(requested,released));assert_eq!(failure.allocation_failure.as_ref().and_then(|failure|failure.progress.actual_capacity_bytes).or_else(||failure.native_allocation.as_ref().and_then(|failure|failure.actual)),Some(70000));assert_eq!(output.as_deref().unwrap()[69999],7);
 let law:serde_json::Value=serde_json::from_str(include_str!("🔣️construction-interrupted.json")).unwrap();let expected=&law["failedCandidate"];
 let address=std::ptr::from_ref(output.as_deref().unwrap());caller.cancel().cancel_now();
 let denied=caller.turn(RetainedCloneGrant::default(),|cx|cx.with_original_retirement(|cx|{assert_eq!(cx.is_cancelled(),expected["cancelled"].as_bool().unwrap());admission.close_step(cx)})).unwrap();
 assert_eq!(if denied{"closed"}else{"pending"},expected["unfundedClose"].as_str().unwrap());
 let mut foreign=OriginalJobFixtureCaller::admit(OperationId(73),Generation(5),stock(),clock,u64::MAX,200000);
 let refused=foreign.turn(stock(),|cx|cx.with_original_retirement(|cx|admission.close_step(cx)));
 assert_eq!(if refused.is_err(){"refused"}else{"accepted"},expected["foreignClose"].as_str().unwrap());foreign.retire(stock());
 assert_eq!(output.as_deref().map(std::ptr::from_ref)==Some(address),expected["sameCandidate"].as_bool().unwrap());
 let mut failure=None;caller.turn(stock(),|cx|cx.with_original_retirement(|cx|{assert!(admission.take_failure_into_step(&mut failure,cx)?);Ok(())})).unwrap();retire(&mut caller,&mut output);retire(&mut caller,&mut failure);close_admission(&mut caller,&mut admission);
 assert_eq!(if admission.terminal_is_empty()&&output.is_none(){"closed"}else{"pending"},expected["paidClose"].as_str().unwrap());finish(&mut caller,&mut decoder);caller.retire(stock());
}

#[test]
fn a_refused_construction_closes_without_its_failure_ever_being_taken(){
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(7543),Generation(2),stock(),clock,u64::MAX,100000);let mut decoder=OriginalJobDecodeOwner::empty();let mut admission=OriginalConstructionAdmission::default();let mut output:Option<Box<u8>>=None;
 let demand=OriginalConstructionDemand{items:1,copy_bytes:0,capacity_bytes:1,release_bytes:0,depth:1};caller.admit_return_table();bind(&mut caller,&mut decoder,&mut admission);
 for _ in 0..16{if caller.turn_with_decoder(stock(),&mut decoder,|cx|{let status=admit_original_construction(cx,&mut output,&mut admission,demand,1,|_,_|semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::literal(ValueRefusalKind::InvalidValue,"refused construction")),work:1})?;Ok(status==OriginalConstructionStatus::Failed)}).unwrap(){break}}
 assert!(admission.failure_untaken()&&output.is_none());
 for _ in 0..16{
  if admission.terminal_is_empty(){break}
  let quote=admission.close_demand();let grant=RetainedCloneGrant{maximum_items:admission.close_items(),maximum_copy_bytes:quote.copy_bytes,maximum_capacity_bytes:quote.capacity_bytes,maximum_release_bytes:quote.release_bytes,maximum_depth:quote.depth};
  caller.turn(stock(),|cx|cx.with_retained_loan(grant,|cx|cx.with_original_retirement(|cx|{admission.close_step(cx)?;Ok(())}))).unwrap();
 }
 assert!(admission.terminal_is_empty(),"a refused construction must reach terminal through its own close, whoever never took the failure");
 finish(&mut caller,&mut decoder);caller.retire(stock());
}

/// 🧮️ LAW: a construction quote that names no depth can never be funded by any grant, so the turn refuses it by name as the caller's defect — never as an exhausted ownership ceiling and never by waiting forever.
#[test]
fn a_quote_without_depth_is_refused_as_the_callers_defect_not_as_a_ceiling(){
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(7544),Generation(2),stock(),clock,u64::MAX,100000);let mut decoder=OriginalJobDecodeOwner::empty();let mut admission=OriginalConstructionAdmission::default();let mut output:Option<()>=None;
 caller.admit_return_table();bind(&mut caller,&mut decoder,&mut admission);
 let nothing=OriginalConstructionDemand{items:1,copy_bytes:0,capacity_bytes:0,release_bytes:0,depth:0};
 let refused=caller.turn_with_decoder(stock(),&mut decoder,|cx|admit_original_construction(cx,&mut output,&mut admission,nothing,1,|_,_|semio_framework_value::RetainedWorkOutcome{result:Ok(((),RetainedCloneProgress{copied_items:1,..Default::default()})),work:1}));
 let failure=refused.err().expect("a depthless quote is refused");
 let error=match &failure.primary{crate::OriginalTurnPrimary::Value(error)=>error.clone(),_=>panic!("typed value refusal expected")};
 assert_eq!(error.kind,ValueRefusalKind::InvariantViolated);assert!(error.message.contains("names no depth"),"{}",error.message);assert!(!error.message.contains("ceiling"));
 finish(&mut caller,&mut decoder);caller.retire(stock());
}

fn actual_byte_birth(_: &mut semio_framework_value_native_owned::native_decoding::construction::NativeConstructionScope<'_, '_>,actual:&mut Option<usize>)->semio_framework_value::RetainedWorkOutcome<(Box<u8>,RetainedCloneProgress)>{
 let raw=unsafe{std::alloc::alloc(std::alloc::Layout::new::<u8>())};*actual=Some(usize::from(!raw.is_null()));
 if raw.is_null(){return semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"actual original byte birth refused")),work:1}}
 unsafe{raw.write(7);}semio_framework_value::RetainedWorkOutcome{result:Ok((unsafe{Box::from_raw(raw)},RetainedCloneProgress{copied_items:1,retained_capacity_bytes:1,..Default::default()})),work:1}
}
thread_local!{static REFUSED_ATTEMPTS:std::cell::Cell<usize>=const{std::cell::Cell::new(0)};}
fn refused_byte_birth(_: &mut semio_framework_value_native_owned::native_decoding::construction::NativeConstructionScope<'_, '_>,actual:&mut Option<usize>)->semio_framework_value::RetainedWorkOutcome<(Box<u8>,RetainedCloneProgress)>{
 let(raw,attempts)=semio_framework_value_testing_allocator::refuse_one_allocation_on_this_thread(||unsafe{std::alloc::alloc(std::alloc::Layout::new::<u8>())});REFUSED_ATTEMPTS.with(|cell|cell.set(attempts));*actual=Some(usize::from(!raw.is_null()));
 if raw.is_null(){return semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"actual original byte birth refused")),work:1}}
 unsafe{raw.write(7);}semio_framework_value::RetainedWorkOutcome{result:Ok((unsafe{Box::from_raw(raw)},RetainedCloneProgress{copied_items:1,retained_capacity_bytes:1,..Default::default()})),work:1}
}

#[test]
fn actual_native_construction_forwards_null_attempt_work_without_inventing_physical_items(){
 let row:serde_json::Value=serde_json::from_str(fixture_text!("../../🏭️construction/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let law=&row["workLaw"];let controller:serde_json::Value=serde_json::from_str(include_str!("admission.json")).unwrap();let controller=&controller["controller"];let candidate_work=controller["candidateWork"].as_u64().unwrap();let candidate_items=controller["candidateItems"].as_u64().unwrap();let mut caller=OriginalJobFixtureCaller::admit(OperationId(7542),Generation(2),stock(),clock,u64::MAX,100000);let mut decoder=OriginalJobDecodeOwner::empty();let mut admission=OriginalConstructionAdmission::default();let mut output=None;let demand=OriginalConstructionDemand{items:1,copy_bytes:0,capacity_bytes:1,release_bytes:0,depth:1};caller.admit_return_table();bind(&mut caller,&mut decoder,&mut admission);
 caller.turn_with_decoder(RetainedCloneGrant{maximum_items:0,..stock()},&mut decoder,|cx|{let before=cx.original_work_units_spent();assert_eq!(admit_original_construction(cx,&mut output,&mut admission,demand,1,actual_byte_birth)?,OriginalConstructionStatus::Pending);assert_eq!(cx.original_work_units_spent()-before,u128::from(law["deniedWork"].as_u64().unwrap()));assert!(output.is_none());Ok(())}).unwrap();
 let(mut work,mut items)=(0u128,0usize);for _ in 0..16{if caller.turn_with_decoder(stock(),&mut decoder,|cx|{let before=cx.original_work_units_spent();let physical=cx.retained_progress();let(result,heap)=observe_heap(||admit_original_construction(cx,&mut output,&mut admission,demand,1,refused_byte_birth));let result=result?;work+=cx.original_work_units_spent()-before;items+=cx.retained_progress().copied_items-physical.copied_items;if result==OriginalConstructionStatus::Pending{return Ok(false)}let attempts=REFUSED_ATTEMPTS.with(|cell|cell.take());assert_eq!(attempts,1);assert_eq!(result,OriginalConstructionStatus::Failed);assert!(admission.is_failed());assert_eq!(work,u128::from(law["attemptWork"].as_u64().unwrap()+candidate_work));assert_eq!(items,(law["failedItems"].as_u64().unwrap()+candidate_items)as usize);assert!(output.is_none());assert_eq!((heap.0,heap.1),(0,0));Ok(true)}).unwrap(){break}}
 let mut failure=None;caller.turn(stock(),|cx|{assert!(admission.take_failure_into_step(&mut failure,cx)?);Ok(())}).unwrap();retire(&mut caller,&mut failure);close_admission(&mut caller,&mut admission);
 // Measure both physical attempts with a fresh scope and an already resident return table.
 finish(&mut caller,&mut decoder);
 decoder=OriginalJobDecodeOwner::empty();
 bind(&mut caller,&mut decoder,&mut admission);
 caller.turn_with_decoder(stock(),&mut decoder,|cx|{let before=cx.original_work_units_spent();let physical=cx.retained_progress();let(result,heap)=observe_heap(||admit_original_construction(cx,&mut output,&mut admission,demand,1,actual_byte_birth));assert_eq!(result?,OriginalConstructionStatus::Pending);assert_eq!(cx.receiving_issued_grant(),None,"a born candidate returns its physical scope before metadata settlement");assert_eq!(cx.receiving_child_progress(),RetainedCloneProgress::default());assert_eq!(cx.original_work_units_spent()-before,u128::from(law["attemptWork"].as_u64().unwrap()+candidate_work+controller["candidateWork"].as_u64().unwrap()));let child_items=(law["successItems"].as_u64().unwrap()+controller["candidateItems"].as_u64().unwrap())as usize;assert_eq!(admission.child.as_ref().unwrap().as_ref().unwrap().copied_items,child_items);assert_eq!(cx.retained_progress().copied_items-physical.copied_items,child_items+candidate_items as usize);assert_eq!((heap.0,heap.1),(1,0));Ok(())}).unwrap();assert_eq!(serde_json::to_value(**output.as_ref().unwrap()).unwrap(),law["value"]);
 caller.turn(stock(),|cx|{assert_eq!(admit_original_construction(cx,&mut output,&mut admission,demand,1,|_,_|panic!("ready attempt must not rerun"))?,OriginalConstructionStatus::Ready);Ok(())}).unwrap();
 let held=output.take();let outcome=caller.turn(stock(),|cx|admit_original_construction(cx,&mut output,&mut admission,demand,1,|_,_|panic!("completed constructor cannot rerun")));let law:serde_json::Value=serde_json::from_str(include_str!("🔣️construction-interrupted.json")).unwrap();assert_eq!(if outcome.is_err(){"refused"}else{"accepted"},law["missingReadyCandidate"].as_str().unwrap());output=held;
 retire(&mut caller,&mut output);close_admission(&mut caller,&mut admission);finish(&mut caller,&mut decoder);caller.retire(stock());
}
fn observe_heap<T>(run:impl FnOnce()->T)->(T,(usize,usize)){let(value,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(run);(value,(heap.requested_bytes,heap.released_bytes))}
fn valued_byte_birth(value:u8,ran:&std::cell::Cell<bool>,actual:&mut Option<usize>)->semio_framework_value::RetainedWorkOutcome<(Box<u8>,RetainedCloneProgress)>{
 ran.set(true);let raw=unsafe{std::alloc::alloc(std::alloc::Layout::new::<u8>())};*actual=Some(usize::from(!raw.is_null()));
 if raw.is_null(){return semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"actual original byte birth refused")),work:1}}
 unsafe{raw.write(value);}semio_framework_value::RetainedWorkOutcome{result:Ok((unsafe{Box::from_raw(raw)},RetainedCloneProgress{copied_items:1,retained_capacity_bytes:1,..Default::default()})),work:1}
}
thread_local!{static CLOCK_READS_LEFT:std::cell::Cell<usize>=const{std::cell::Cell::new(usize::MAX)};static CLOCK_TICK:std::cell::Cell<u64>=const{std::cell::Cell::new(1)};}
fn expiring_clock()->Option<u64>{CLOCK_READS_LEFT.with(|left|match left.get(){0=>{left.set(usize::MAX);None}n=>{if n!=usize::MAX{left.set(n-1)}Some(CLOCK_TICK.with(|tick|{tick.set(tick.get()+1000);tick.get()}))}})}
fn prepared(operation:u64)->(OriginalJobFixtureCaller,OriginalJobDecodeOwner,OriginalConstructionAdmission){let mut caller=OriginalJobFixtureCaller::admit(OperationId(operation),Generation(2),stock(),expiring_clock,1<<40,100000);let mut decoder=caller.admitted_decoder();let mut admission=OriginalConstructionAdmission::default();bind(&mut caller,&mut decoder,&mut admission);(caller,decoder,admission)}
fn quote_grant(quote:OriginalConstructionDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:quote.items,maximum_copy_bytes:quote.copy_bytes,maximum_capacity_bytes:quote.capacity_bytes,maximum_release_bytes:quote.release_bytes,maximum_depth:quote.depth}}
#[test]
fn settled_constructor_rejects_an_occupied_candidate_before_construction(){
 let(mut caller,mut decoder,mut admission)=prepared(8999);let mut output=Some(Box::new(9u8));let demand=OriginalConstructionDemand{items:1,copy_bytes:0,capacity_bytes:1,release_bytes:0,depth:1};
 let result=caller.refreshed_turn_with_decoder(stock(),&mut decoder,|cx|admit_original_construction_settled(cx,&mut admission,&mut output,demand,1,|_,_|panic!("foreign candidate must not construct")));
 assert!(result.is_err());assert_eq!(output.as_deref(),Some(&9));retire(&mut caller,&mut output);close_admission(&mut caller,&mut admission);finish(&mut caller,&mut decoder);caller.retire(stock());
}
#[test]
fn settled_constructor_exact_turn_quote_funds_source_binding_and_retirement(){
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(8998),Generation(2),stock(),clock,u64::MAX,100000);let mut decoder=caller.admitted_decoder();let mut admission=OriginalConstructionAdmission::default();let mut output=None;let demand=OriginalConstructionDemand{items:1,copy_bytes:0,capacity_bytes:1,release_bytes:0,depth:1};
 let(grant,_)=original_construction_settled_turn_quote::<Box<u8>>(demand,1).unwrap();
 assert!(caller.refreshed_turn_with_decoder(grant,&mut decoder,|cx|admit_original_construction_settled(cx,&mut admission,&mut output,demand,1,actual_byte_birth)).unwrap());
 assert!(admission.terminal_is_empty());assert_eq!(output.as_deref(),Some(&7));retire(&mut caller,&mut output);finish(&mut caller,&mut decoder);caller.retire(stock());
}
/// ⏰️ Each interrupted construction resumes on a fresh clock without duplicating its original candidate.
#[test]
fn deadline_interrupted_construction_resumes_the_original_candidate(){
 let fixture:serde_json::Value=serde_json::from_str(fixture_text!("../../🏭️construction/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let law=&fixture["deadlineResume"];let demand=OriginalConstructionDemand{items:1,copy_bytes:0,capacity_bytes:1,release_bytes:0,depth:1};let mut interrupted=0;
 for reads in law["firstRead"].as_u64().unwrap()..=law["lastRead"].as_u64().unwrap(){
  CLOCK_READS_LEFT.with(|left|left.set(usize::MAX));let(mut caller,mut decoder,mut admission)=prepared(9000+reads);let mut output=None::<Box<u8>>;let calls=std::cell::Cell::new(0);
  CLOCK_READS_LEFT.with(|left|left.set(reads as usize));
  let first=caller.refreshed_turn_with_decoder(stock(),&mut decoder,|cx|admit_original_construction_settled(cx,&mut admission,&mut output,demand,1,|scope,actual|{calls.set(calls.get()+1);actual_byte_birth(scope,actual)}));
  CLOCK_READS_LEFT.with(|left|left.set(usize::MAX));
  let mut settled=match first{
   Ok(value)=>value,
   Err(error)=>{
    let resident=format!("producer calls={}, candidate={}, frame={:?}, Source={:?}, child={:?}",calls.get(),output.is_some(),admission.frame.phase(),admission.source,admission.child);
    std::mem::forget((caller,decoder,admission,output));
    panic!("deadline cut {reads} failed: {error:?}; {resident}")
   }
  };
  let retained_address = output.as_deref().map(std::ptr::from_ref);
  if !settled{interrupted+=1}
  for _ in 0..32{if settled{break}let next=caller.refreshed_turn_with_decoder(stock(),&mut decoder,|cx|admit_original_construction_settled(cx,&mut admission,&mut output,demand,1,|scope,actual|{calls.set(calls.get()+1);actual_byte_birth(scope,actual)}));settled=match next{Ok(value)=>value,Err(error)=>{std::mem::forget((caller,decoder,admission,output));panic!("deadline cut {reads} did not resume: {error:?}")}};}
   assert!(settled,"deadline cut {reads} did not settle");assert!(admission.terminal_is_empty());assert_eq!(output.as_deref().copied(),Some(law["value"].as_u64().unwrap() as u8));assert_eq!(calls.get(),law["constructorCalls"].as_u64().unwrap() as usize);
  if let Some(address) = retained_address {
   assert_eq!(output.as_deref().map(std::ptr::from_ref), Some(address));
  }
  retire(&mut caller,&mut output);close_admission(&mut caller,&mut admission);finish(&mut caller,&mut decoder);caller.retire(stock());
 }
 assert!(interrupted>0,"the sweep must interrupt a construction");
}
/// 🪫️ LAW: every deadline cut followed by turns too small to construct only waits, and the full turn after them settles the one candidate.
#[test]
fn deadline_cuts_under_narrow_grants_only_wait(){
 let fixture:serde_json::Value=serde_json::from_str(fixture_text!("../../🏭️construction/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let law=&fixture["deadlineResume"];let narrow=&fixture["deadlineNarrow"];let demand=OriginalConstructionDemand{items:1,copy_bytes:0,capacity_bytes:1,release_bytes:0,depth:1};
 let number=|value:&serde_json::Value|value.as_u64().unwrap() as usize;
 for(level,row)in narrow["grants"].as_array().unwrap().iter().enumerate(){
  let small=RetainedCloneGrant{maximum_items:number(&row["items"]),maximum_copy_bytes:number(&row["copyBytes"]),maximum_capacity_bytes:number(&row["capacityBytes"]),..stock()};
  for reads in law["firstRead"].as_u64().unwrap()..=law["lastRead"].as_u64().unwrap(){
   CLOCK_READS_LEFT.with(|left|left.set(usize::MAX));let(mut caller,mut decoder,mut admission)=prepared(40000+level as u64*1000+reads);let mut output=None::<Box<u8>>;let calls=std::cell::Cell::new(0);let mut settled=false;
   for turn in 0..64{
    if settled{break}
    CLOCK_READS_LEFT.with(|left|left.set(if turn==0{reads as usize}else{usize::MAX}));
    let grant=if turn>0&&turn<=number(&narrow["narrowTurns"]){small}else{stock()};
    let next=caller.refreshed_turn_with_decoder(grant,&mut decoder,|cx|admit_original_construction_settled(cx,&mut admission,&mut output,demand,1,|scope,actual|{calls.set(calls.get()+1);actual_byte_birth(scope,actual)}));
    settled=match next{Ok(value)=>value,Err(error)=>{std::mem::forget((caller,decoder,admission,output));panic!("grant level {level} cut {reads} turn {turn} failed: {error:?}")}};
   }
   CLOCK_READS_LEFT.with(|left|left.set(usize::MAX));
    assert!(settled,"grant level {level} cut {reads} did not settle");assert!(admission.terminal_is_empty());assert_eq!(output.as_deref().copied(),Some(number(&law["value"]) as u8));assert_eq!(calls.get(),number(&law["constructorCalls"]));
   retire(&mut caller,&mut output);close_admission(&mut caller,&mut admission);finish(&mut caller,&mut decoder);caller.retire(stock());
  }
 }
}
/// 🧵️ A deadline-interrupted construction frame must retire after its actual caller cancels.
#[test]
#[ignore = "requires paid typed construction-frame recovery"]
fn cancelled_interrupted_construction_retires_its_original_frame() {
 let law:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/cancelled-frame.json")).unwrap();
 let demand=OriginalConstructionDemand{items:1,copy_bytes:0,capacity_bytes:1,release_bytes:0,depth:1};
 let mut witnessed=false;
 for reads in 0..=law["clockSweep"].as_u64().unwrap() as usize {
  CLOCK_READS_LEFT.with(|left|left.set(usize::MAX));
  let(mut caller,mut decoder,mut admission)=prepared(30000+reads as u64);
  let mut output=None::<Box<u8>>;let entered=std::cell::Cell::new(false);
  CLOCK_READS_LEFT.with(|left|left.set(reads));
  let first=caller.refreshed_turn_with_decoder(stock(),&mut decoder,|cx|admit_original_construction_resumable_step(cx,&mut output,&mut admission,demand,1,|_,actual|valued_byte_birth(law["candidate"].as_u64().unwrap() as u8,&entered,actual)));
  CLOCK_READS_LEFT.with(|left|left.set(usize::MAX));
  if admission.frame.has_pending_recovery() {
   witnessed=true;let candidate=output.as_deref().map(std::ptr::from_ref);caller.cancel().cancel_now();
   let mut recovered=false;
   for _ in 0..1024 {
    let turn=caller.refreshed_turn_with_decoder(stock(),&mut decoder,|cx|cx.with_original_retirement(|cx|{assert_eq!(cx.is_cancelled(),law["cancelled"].as_bool().unwrap());admission.close_step(cx)}));
    if turn.is_err(){break}
    if admission.terminal_is_empty(){recovered=true;break}
   }
   if !recovered { std::mem::forget((caller,decoder,admission,output)); panic!("cancelled original frame never retired"); }
   assert_eq!(recovered,law["recovered"].as_bool().unwrap());
   if let Some(address)=candidate { assert_eq!(output.as_deref().map(std::ptr::from_ref),Some(address)); }
   if output.is_some(){retire(&mut caller,&mut output)}
   assert_eq!(admission.terminal_is_empty()&&output.is_none(),law["retired"].as_bool().unwrap());
   finish(&mut caller,&mut decoder);caller.retire(stock());break
  }
  if first.is_err(){std::mem::forget((caller,decoder,admission,output));continue}
  if output.is_some(){retire(&mut caller,&mut output)}
  close_admission(&mut caller,&mut admission);finish(&mut caller,&mut decoder);caller.retire(stock());
 }
 assert!(witnessed,"the clock sweep must interrupt an actual construction frame");
}

/// 🛑️ A genuinely cancelled Source never starts a constructor on a later turn.
#[test]
fn cancelled_source_does_not_resume_construction(){
 CLOCK_READS_LEFT.with(|left|left.set(usize::MAX));let(mut caller,mut decoder,mut admission)=prepared(9300);let demand=OriginalConstructionDemand{items:1,copy_bytes:0,capacity_bytes:1,release_bytes:0,depth:1};let mut output=None::<Box<u8>>;caller.cancel().cancel_now();
 for _ in 0..2{let status=caller.refreshed_turn_with_decoder(stock(),&mut decoder,|cx|admit_original_construction_settled(cx,&mut admission,&mut output,demand,1,|_,_|panic!("cancelled constructor ran"))).unwrap();assert!(!status);assert!(output.is_none());assert!(admission.deadline.is_none());}
 close_admission(&mut caller,&mut admission);finish(&mut caller,&mut decoder);caller.retire(stock());
}
/// 🔁️ A settled construction whose reset went unpaid leaves its completion marker for the next output, whose constructor must still run; the sweep moves one clock refusal across every deadline check of the turn.
#[test]
fn settled_construction_whose_reset_went_unpaid_still_runs_the_next_outputs_constructor(){
 let demand=OriginalConstructionDemand{items:1,copy_bytes:0,capacity_bytes:1,release_bytes:0,depth:1};let(quote,_)=original_construction_settled_quote::<Box<u8>>(demand,1).unwrap();let mut hits=Vec::new();
 for reads in 0..=160usize{
  CLOCK_READS_LEFT.with(|left|left.set(usize::MAX));let(mut caller,mut decoder,mut admission)=prepared(7600+reads as u64);
  let mut first=None::<Box<u8>>;let ran_first=std::cell::Cell::new(false);
  CLOCK_READS_LEFT.with(|left|left.set(reads));
  let turn=caller.refreshed_turn_with_decoder(quote_grant(quote),&mut decoder,|cx|admit_original_construction_settled(cx,&mut admission,&mut first,demand,1,|_,actual|valued_byte_birth(7,&ran_first,actual)));
  CLOCK_READS_LEFT.with(|left|left.set(usize::MAX));
  let Ok(mut settled)=turn else{std::mem::forget((caller,decoder,admission));continue};
  if settled{assert!(first.is_some())}
  if first.is_none(){std::mem::forget((caller,decoder,admission));continue}
  if !settled&&admission.complete{hits.push(reads)}
  for _ in 0..16{if settled{break}settled=caller.refreshed_turn_with_decoder(stock(),&mut decoder,|cx|admit_original_construction_settled(cx,&mut admission,&mut first,demand,1,|_,actual|valued_byte_birth(7,&ran_first,actual))).unwrap();}
  assert!(settled&&ran_first.get());assert_eq!(first.as_deref(),Some(&7));
  let mut second=None::<Box<u8>>;let ran_second=std::cell::Cell::new(false);let mut done=false;
  for _ in 0..16{let status=caller.refreshed_turn_with_decoder(stock(),&mut decoder,|cx|admit_original_construction_settled(cx,&mut admission,&mut second,demand,1,|_,actual|valued_byte_birth(9,&ran_second,actual))).unwrap();if status{assert!(second.is_some(),"settled reported with an empty output (clock reads {reads})");done=true;break}}
  assert!(done&&ran_second.get(),"the second constructor never ran (clock reads {reads})");assert_eq!(second.as_deref(),Some(&9));
  drop(second);drop(first);close_admission(&mut caller,&mut admission);finish(&mut caller,&mut decoder);caller.retire(stock());
 }
 assert!(!hits.is_empty(),"no variant cut the reset");
}

fn retirement_decoder(operation:u64)->(OriginalJobFixtureCaller,OriginalJobDecodeOwner){
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(operation),Generation(1),stock(),clock,u64::MAX,200000);
 let mut decoder=caller.admitted_decoder();
 assert!(caller.turn_with_decoder(stock(),&mut decoder,|cx|{
  let mut outcome=None;
  let ran=cx.with_native_receiving(&mut outcome,|_,_|Ok(()))?;
  cx.settle_receiving_scope()?;
  Ok(ran)
 }).unwrap());
 (caller,decoder)
}

#[test]
fn native_retirement_receipt_allows_same_turn_forward_receiving(){
 let(mut caller,mut decoder)=retirement_decoder(7862);
 let law:serde_json::Value=serde_json::from_str(fixture_text!("../../🏭️construction/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
 let expected=&law["retirementScope"];
 let demand=RetirementDemand{copy_bytes:expected["copiedBytes"].as_u64().unwrap() as usize,depth:1,..Default::default()};
 let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
 let mut effect=semio_framework_value_native_owned::native_decoding::NativeReceivingEffect::default();
 let mut observed=None;
 for _ in 0..16{
  observed=caller.turn_with_decoder(stock(),&mut decoder,|cx|{
   use semio_framework_value_native_owned::native_decoding::NativeReceivingEffectPoll;
   let mut outcome=None;
   let mut completed=None;
   if !cx.with_original_retirement(|cx|{
    cx.with_native_retirement_receiving(&mut outcome,StepContext::native_retirement_quote(demand,1),|native,_,_|{
     completed=Some(native.receive_effect(demand,1,&mut effect,|_,effect|{
      assert!(effect.performed(1).unwrap());
      semio_framework_value::RetainedWorkOutcome{result:Ok::<_,ValueError>(RetainedCloneStep::Complete(progress)),work:1}
     })?);
     Ok(())
    })
   })?{return Ok(None)}
   let outcome=outcome.unwrap();
   assert!(outcome.call.is_ok(),"{}",outcome.message());
   match completed{
    Some(NativeReceivingEffectPoll::Complete(turn))=>{
     assert_eq!(cx.receiving_child_progress(),progress);
     let paid=cx.retained_progress();
     crate::receive_original_receiving_work(cx,semio_framework_value::RetainedWorkOutcome{result:turn.result.map_err(|error|crate::OriginalTurnPrimary::Receiving(error.receiving)),work:turn.work})?;
     let added=cx.retained_progress().copied_bytes-paid.copied_bytes;
     let mut forward=None;
     let opened=cx.with_native_receiving(&mut forward,|_,_|Ok(())).is_ok();
     if opened{cx.settle_receiving_scope()?}
     Ok(Some((added,opened)))
    }
    _=>Ok(None),
   }
  }).unwrap();
  if observed.is_some(){break}
 }
 finish(&mut caller,&mut decoder);
 caller.retire(stock());
 let(added,opened)=observed.expect("original retirement effect must post within its quoted turns");
 assert_eq!(serde_json::json!({"copiedBytes":progress.copied_bytes,"duplicateBytes":added,"forwardOpens":opened}),*expected);
}

#[test]
fn typed_native_retirement_uses_its_reserved_receipt_without_leaving_a_child_charge(){
 use semio_framework_value_native_owned::native_decoding::{NativeReceivingEffect,NativeReceivingEffectPoll};
 let(mut caller,mut decoder)=retirement_decoder(7863);
 let law:serde_json::Value=serde_json::from_str(fixture_text!("../../🏭️construction/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
 let expected=&law["reservedRetirementScope"];
 let demand=RetirementDemand{copy_bytes:expected["copiedBytes"].as_u64().unwrap() as usize,depth:1,..Default::default()};
 let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
 let mut effect=NativeReceivingEffect::<ValueError>::default();
 let mut observed=None;
 for _ in 0..16{
  observed=caller.turn_with_decoder(stock(),&mut decoder,|cx|{
   let mut outcome=None;
   let before=cx.retained_progress();
   let ran=cx.with_original_retirement(|cx|{
    cx.with_native_retirement_receiving_value(&mut outcome,StepContext::native_retirement_quote(demand,1),|native,_,_|{
     let poll=native.receive_effect(demand,1,&mut effect,|_,effect|{
      assert!(effect.performed(1).unwrap());
      semio_framework_value::RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(progress)),work:1}
     })?;
     let NativeReceivingEffectPoll::Complete(turn)=poll else{panic!("quoted typed retirement stayed pending")};
     Ok(turn.result.unwrap().progress().copied_bytes)
    })
   })?;
   if !ran{return Ok(None)}
   let outcome=outcome.unwrap();
   assert!(outcome.source_refusal.is_none(),"{}",outcome.message());
   assert!(cx.retained_progress().copied_bytes-before.copied_bytes>=demand.copy_bytes);
   Ok(Some((outcome.call.unwrap(),cx.receiving_child_progress().copied_bytes,cx.receiving_issued_grant().is_some())))
  }).unwrap();
  if observed.is_some(){break}
 }
 finish(&mut caller,&mut decoder);
 caller.retire(stock());
 let(copied_bytes,child_bytes,scope_open)=observed.expect("typed original receipt must post within its quoted turns");
 assert_eq!(serde_json::json!({"copiedBytes":copied_bytes,"childBytes":child_bytes,"scopeOpen":scope_open}),*expected);
}

#[test]
fn native_retirement_recovery_redeems_its_reserved_receipt_without_leaving_a_child_charge(){
 use semio_framework_value_native_owned::native_decoding::{NativeReceivingEffect,NativeReceivingEffectPhase};
 let(mut caller,mut decoder)=retirement_decoder(7864);
 caller.retain_dispatch().unwrap();
 let law:serde_json::Value=serde_json::from_str(fixture_text!("../../🏭️construction/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
 let expected=&law["reservedRetirementScope"];
 let demand=RetirementDemand{copy_bytes:expected["copiedBytes"].as_u64().unwrap() as usize,depth:1,..Default::default()};
 let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
 let mut effect=NativeReceivingEffect::<ValueError>::default();
 let mut reply=None;
 let dispatch=caller.turn_with_decoder(stock(),&mut decoder,|cx|{
  let mut forward=None;
  assert!(cx.with_native_receiving(&mut forward,|native,_|{
   let interrupted=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||native.receive_allocation_effect(demand,&mut effect,false,1,|effect|{
    assert!(effect.performed(1).unwrap());
    reply=Some(semio_framework_value::RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(progress)),work:1});
    panic!("interrupt at the original effect reply")
   })));
   assert!(interrupted.is_err());
   Ok(())
  })?);
  cx.settle_receiving_scope()?;
  Ok(cx.original_source_turn_identity().unwrap())
 }).unwrap();
 assert_eq!(effect.phase(),NativeReceivingEffectPhase::EffectStarted);
 caller.cancel().cancel_now();
 let(copied_bytes,posted_bytes,child_bytes,scope_open)=caller.turn_with_decoder(stock(),&mut decoder,|cx|{
  assert_eq!(cx.original_source_turn_identity(),Some(dispatch));
  let mut outcome=None;
  let mut copied_bytes=None;
  let before=cx.retained_progress();
  assert!(cx.with_original_retirement(|cx|cx.with_native_retirement_receiving(&mut outcome,StepContext::native_retirement_quote(demand,1),|native,_,_|{
   native.resolve_unallocated_receiving_child(&mut effect,reply.take().unwrap()).unwrap();
   copied_bytes=Some(native.finish_receiving(&mut effect).result.unwrap().copied_bytes);
   Ok(())
  }))?);
  let outcome=outcome.unwrap();
  assert!(outcome.call.is_ok()&&outcome.source_refusal.is_none(),"{}",outcome.message());
  Ok((copied_bytes.unwrap(),cx.retained_progress().copied_bytes-before.copied_bytes,cx.receiving_child_progress().copied_bytes,cx.receiving_issued_grant().is_some()))
 }).unwrap();
 assert_eq!(effect.phase(),NativeReceivingEffectPhase::Empty);
 assert!(posted_bytes>=demand.copy_bytes);
 finish(&mut caller,&mut decoder);
 caller.retire(stock());
 assert_eq!(serde_json::json!({"copiedBytes":copied_bytes,"childBytes":child_bytes,"scopeOpen":scope_open}),*expected);
}

/// 🧾️ A produced construction child remains with its original receiver until paid recovery.
#[test]
fn interrupted_prepared_construction_recovers_its_exact_child_after_cancellation() {
    use semio_framework_value_native_owned::native_decoding::{NativeReceivingEffect, NativeReceivingEffectPhase, OriginalEffectAuthority};
    let law: serde_json::Value = serde_json::from_str(include_str!("🔣️construction-interrupted.json")).unwrap();
    let expected = &law["expected"];
    let bytes = law["copyBytes"].as_u64().unwrap() as usize;
    let work = law["work"].as_u64().unwrap();
    let demand = RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
    let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() };
    let (mut caller, mut decoder) = retirement_decoder(7867);
    caller.retain_dispatch().unwrap();
    let mut frame = NativeReceivingEffect::<ValueError>::default();
    let mut authority = OriginalEffectAuthority::new(ConstructionProducer::default());
    let calls = std::cell::Cell::new(0);
    let source = caller.turn_with_decoder(stock(), &mut decoder, |cx| {
        let mut outcome = None;
        assert!(cx.with_native_receiving(&mut outcome, |native, _| {
            let witness = native.source_witness()?;
            let interruption = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                native.receive_prepared_construction(demand, &mut frame, work, &mut authority, |_, effect, authority, action| {
                    let mut run = |effect: &mut semio_framework_value::RetainedAllocationEffect<'_>| {
                        calls.set(calls.get() + 1);
                        assert!(effect.performed(work)?);
                        Ok(RetainedCloneStep::Progress(progress))
                    };
                    assert!(authority.drive(&mut ConstructionRun { witness, run: &mut run }, effect, action)?);
                    panic!("interrupt the recorded construction reply before receipt")
                })
            }));
            assert!(interruption.is_err());
            assert_eq!(frame.same_work(native), expected["sameWork"].as_bool().unwrap(), "the interrupted frame retains the issuing Work family");
            Ok(())
        })?);
        cx.settle_receiving_scope()?;
        Ok(cx.original_source_turn_identity().unwrap())
    }).unwrap();
    assert_eq!(frame.phase(), NativeReceivingEffectPhase::EffectStarted);
    assert_eq!(authority.inspect(|producer| producer.claimed), expected["replyRetained"].as_bool().unwrap());
    caller.cancel().cancel_now();
    let (copied, child, open) = caller.turn_with_decoder(stock(), &mut decoder, |cx| {
        assert_eq!(cx.original_source_turn_identity(), Some(source));
        assert_eq!(cx.is_cancelled(), expected["cancellation"].as_bool().unwrap());
        let mut outcome = None;
        let mut copied = None;
        assert!(cx.with_original_retirement(|cx| cx.with_native_retirement_receiving(&mut outcome, StepContext::native_retirement_quote(demand, work), |native, _, _| {
            assert_eq!(native.same_receiving_work(&frame), expected["sameWork"].as_bool().unwrap(), "retirement must retain the frame Work family");
            let witness = native.source_witness()?;
            let turn = native.receive_original_effect(demand, work, &mut frame, &mut authority, |_, effect, authority, action| {
                let mut run = |_: &mut semio_framework_value::RetainedAllocationEffect<'_>| -> Result<RetainedCloneStep, ValueError> { panic!("recorded construction must not run twice") };
                authority.drive(&mut ConstructionRun { witness, run: &mut run }, effect, action)
            })?;
            let semio_framework_value_native_owned::native_decoding::NativeReceivingEffectPoll::Complete(turn) = turn else { panic!("recorded construction recovery remained pending") };
            copied = Some(turn.result.unwrap().progress().copied_bytes);
            Ok(())
        }))?);
        let outcome = outcome.unwrap();
        assert!(outcome.call.is_ok() && outcome.source_refusal.is_none(), "{}", outcome.message());
        Ok((copied.unwrap(), cx.receiving_child_progress().copied_bytes, cx.receiving_issued_grant().is_some()))
    }).unwrap();
    assert_eq!(calls.get(), 1);
    assert_eq!(frame.phase(), NativeReceivingEffectPhase::Empty);
    assert_eq!(copied as u64, expected["recoveredCopyBytes"].as_u64().unwrap());
    assert_eq!(child as u64, expected["childBytesAfter"].as_u64().unwrap());
    assert_eq!(open, expected["scopeOpenAfter"].as_bool().unwrap());
    assert!(authority.into_producer().is_ok());
    finish(&mut caller, &mut decoder);
    caller.retire(stock());
}

/// 🧪 Exercises a candidate whose Original receiving frame still owns its receipt.
#[test]
fn ready_never_escapes_an_unfinished_native_construction_receipt() {
    let contract: serde_json::Value = serde_json::from_str(include_str!("🔣️receipt-recovery.json")).unwrap();
    let sweep = contract["clockSweep"].as_u64().unwrap() as usize;
    let value = contract["candidate"].as_u64().unwrap() as u8;
    let demand = OriginalConstructionDemand { items: 1, copy_bytes: 0, capacity_bytes: 1, release_bytes: 0, depth: 1 };
    let (quote, _) = original_construction_reserve::<Box<u8>>(demand, 1).unwrap();
    let mut exercised = 0;
    let mut cancelled_after_birth = false;
    for reads in 0..=sweep {
        CLOCK_READS_LEFT.with(|left| left.set(usize::MAX));
        let (mut caller, mut decoder, mut admission) = prepared(9100 + reads as u64);
        let mut slot = None::<Box<u8>>;
        let ran = std::cell::Cell::new(false);
        let mut cut = Ok(OriginalConstructionStatus::Pending);
        for _ in 0..16 {
            CLOCK_READS_LEFT.with(|left| left.set(reads));
            let turn = caller.refreshed_turn_with_decoder(quote_grant(quote), &mut decoder, |cx| {
                original_construction_step(cx, &mut slot, &mut admission, demand, 1, true, |_, actual| valued_byte_birth(value, &ran, actual))
            });
            CLOCK_READS_LEFT.with(|left| left.set(usize::MAX));
            if turn.is_err() || admission.is_failed() || slot.is_some() {
                cut = turn;
                break;
            }
        }
        if cut.is_err() || admission.is_failed() || slot.is_none() {
            std::mem::forget((caller, decoder, admission, slot));
            continue;
        }
        let deferred = admission.deadline == Some(InterruptedConstruction::SettleCandidate);
        if deferred {
            exercised += 1;
            assert_eq!(cut.unwrap(), OriginalConstructionStatus::Pending);
            assert!(!admission.complete);
        }
        let address = std::ptr::from_ref(slot.as_deref().unwrap());
        let original = **slot.as_ref().unwrap();
        assert_eq!(original, value);
        if deferred && !cancelled_after_birth {
            caller.cancel().cancel_now();
            let status = caller.refreshed_turn_with_decoder(stock(), &mut decoder, |cx| {
                original_construction_step(cx, &mut slot, &mut admission, demand, 1, true, |_, _| {
                    panic!("cancelled born candidate may never be constructed twice")
                })
            }).unwrap();
            assert_eq!(status, OriginalConstructionStatus::Pending);
            assert_eq!(slot.as_deref().map(std::ptr::from_ref), Some(address));
            retire(&mut caller, &mut slot);
            close_admission(&mut caller, &mut admission);
            finish(&mut caller, &mut decoder);
            caller.retire(stock());
            cancelled_after_birth = true;
            continue;
        }
        let mut settled = false;
        for _ in 0..32 {
            let status = caller.refreshed_turn_with_decoder(stock(), &mut decoder, |cx| {
                let result = original_construction_step(cx, &mut slot, &mut admission, demand, 1, true, |_, _| panic!("born candidate may never be constructed twice"))?;
                if result == OriginalConstructionStatus::Ready {
                    assert!(admission.reset_step(cx)?, "Ready must permit a paid reset");
                }
                Ok(result)
            }).unwrap();
            if status == OriginalConstructionStatus::Ready {
                settled = true;
                break;
            }
        }
        assert!(settled, "Original receipt must settle after its clock resumes");
        assert_eq!(slot.as_deref(), Some(&value));
        assert_eq!(slot.as_deref().map(std::ptr::from_ref), Some(address));
        retire(&mut caller, &mut slot);
        close_admission(&mut caller, &mut admission);
        finish(&mut caller, &mut decoder);
        caller.retire(stock());
    }
    assert!(exercised > 0, "the clock sweep must defer a born candidate before receipt closure");
    assert!(cancelled_after_birth, "the clock sweep must exercise real cancellation of a deferred candidate");
}

#[test]
fn construction_without_candidate_recovery_refuses_a_post_birth_deadline() {
    let contract: serde_json::Value = serde_json::from_str(include_str!("🔣️receipt-recovery.json")).unwrap();
    let sweep = contract["clockSweep"].as_u64().unwrap() as usize;
    let value = contract["candidate"].as_u64().unwrap() as u8;
    let demand = OriginalConstructionDemand { items: 1, copy_bytes: 0, capacity_bytes: 1, release_bytes: 0, depth: 1 };
    let mut refused = 0;
    let mut deferred = 0;
    for reads in 0..=sweep {
        CLOCK_READS_LEFT.with(|left| left.set(usize::MAX));
        let (mut caller, mut decoder, mut admission) = prepared(15000 + reads as u64);
        let mut candidate = None::<Box<u8>>;
        let entered = std::cell::Cell::new(false);
        CLOCK_READS_LEFT.with(|left| left.set(reads));
        let status = caller.refreshed_turn_with_decoder(stock(), &mut decoder, |cx| {
            admit_original_construction(cx, &mut candidate, &mut admission, demand, 1, |_, actual| {
                valued_byte_birth(value, &entered, actual)
            })
        });
        CLOCK_READS_LEFT.with(|left| left.set(usize::MAX));
        if entered.get() && admission.deadline == Some(InterruptedConstruction::SettleCandidate) {
            deferred += 1;
        }
        if entered.get() && matches!(status, Ok(OriginalConstructionStatus::Failed))
            && admission.child.as_ref().and_then(|child| child.as_ref().err())
                .and_then(|cause| cause.refusal_kind()) == Some(ValueRefusalKind::Canceled)
        {
            assert_eq!(candidate.as_deref(), Some(&value));
            refused += 1;
        }
        if status.is_err() || !admission.frame.has_no_retained_custody() {
            std::mem::forget((caller, decoder, admission, candidate));
            continue;
        }
        if candidate.is_some() { retire(&mut caller, &mut candidate); }
        close_admission(&mut caller, &mut admission);
        finish(&mut caller, &mut decoder);
        caller.retire(stock());
    }
    assert_eq!(deferred, 0, "an ordinary constructor cannot defer a born candidate");
    assert!(refused > 0, "the sweep must observe a real post-birth deadline");
}

#[test]
fn native_pending_producer_returns_and_recovers_under_original_job_source(){
 use semio_framework_value::retained_clone::{OriginalEffectAuthority,OriginalEffectProducer,OriginalEffectReply,OriginalEffectReplyComplete,OriginalSourceTurnIdentity};
 use semio_framework_value_native_owned::native_decoding::{NativeReceivingEffect,NativeReceivingEffectPoll};
 use std::cell::Cell;
 struct Pending<'a>{receive:&'a Cell<u64>,recover:&'a Cell<u64>}
 impl OriginalEffectProducer for Pending<'_>{
  type Output=RetainedCloneStep;type Failure=ValueError;type Context<'a,'b>=OriginalSourceTurnIdentity where 'b:'a;
  fn validate_context<'a,'b>(&self,_:&Self::Context<'a,'b>)->Result<(),ValueError>where 'b:'a{Ok(())}
  fn source_turn<'a,'b>(&self,turn:&Self::Context<'a,'b>)->Option<OriginalSourceTurnIdentity>where 'b:'a{Some(*turn)}
  fn receive<'r,'a,'b>(&mut self,_:&mut Self::Context<'a,'b>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError>where 'b:'a{self.receive.set(self.receive.get()+1);assert!(effect.performed(1)?);Ok(reply.pending())}
  fn recover<'r,'a,'b>(&mut self,_:&mut Self::Context<'a,'b>,_:&mut semio_framework_value::RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError>where 'b:'a{self.recover.set(self.recover.get()+1);Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:8,..Default::default()}))))}
 }
 let law:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/pending-receiving.json")).unwrap();let receives=Cell::new(0);let recovers=Cell::new(0);let mut producer=OriginalEffectAuthority::new(Pending{receive:&receives,recover:&recovers});let mut frame=NativeReceivingEffect::<ValueError>::default();let demand=RetirementDemand{copy_bytes:law["copiedBytes"].as_u64().unwrap() as usize,depth:1,..Default::default()};let(mut caller,mut decoder)=retirement_decoder(7865);caller.retain_dispatch().unwrap();
 let dispatch=caller.turn_with_decoder(stock(),&mut decoder,|cx|{let mut outcome=None;let mut pending=None;assert!(cx.with_native_receiving(&mut outcome,|native,_|{pending=Some(native.receive_original_effect(demand,2,&mut frame,&mut producer,|_,effect,authority,action|{let turn=effect.work_source_turn().ok_or_else(||ValueError::invariant("pending producer Source absent"))?;authority.drive(&mut turn.clone(),effect,action)})?);Ok(())})?);let scope=outcome.unwrap();assert!(scope.call.is_ok()&&scope.source_refusal.is_none(),"{}",scope.message());assert!(matches!(pending,Some(NativeReceivingEffectPoll::Pending{work}) if work==u128::from(law["firstWork"].as_u64().unwrap())));cx.settle_receiving_scope()?;Ok(cx.original_source_turn_identity().unwrap())}).unwrap();
 let witnessed=caller.turn_with_decoder(stock(),&mut decoder,|cx|{assert_eq!(cx.original_source_turn_identity(),Some(dispatch));cx.with_original_retirement(|cx|{cx.with_native_retirement(|_|Ok(()))?;Ok(())})});assert!(witnessed.is_ok(),"retirement hop must retain the resident receiving action under its original Source");assert!(frame.has_pending_recovery());
 let mut foreign=OriginalJobFixtureCaller::admit(OperationId(7866),Generation(1),stock(),clock,u64::MAX,200000);let mut foreign_entered=false;let rejected=foreign.turn_with_decoder(stock(),&mut decoder,|cx|{let mut outcome=None;let ran=cx.with_native_receiving(&mut outcome,|_,_|{foreign_entered=true;Ok(())})?;if ran{cx.settle_receiving_scope()?;}Ok(ran)});assert!(rejected.as_ref().is_err()||!rejected.as_ref().unwrap());assert!(!foreign_entered);foreign.retire(stock());
 caller.cancel().cancel_now();
 caller.turn_with_decoder(stock(),&mut decoder,|cx|{assert_eq!(cx.is_cancelled(),law["cancelledRecovery"].as_bool().unwrap());Ok(())}).unwrap();
 let recovered=Cell::new(None);let result=caller.turn_with_decoder(stock(),&mut decoder,|cx|{assert_eq!(cx.original_source_turn_identity(),Some(dispatch));let before=cx.retained_progress();let progress=cx.with_original_retirement(|cx|cx.recover_native_receiving(demand,|native|{match native.receive_original_effect(demand,2,&mut frame,&mut producer,|_,effect,authority,action|{let turn=effect.work_source_turn().ok_or_else(||ValueError::invariant("recovered producer Source absent"))?;authority.drive(&mut turn.clone(),effect,action)}){Ok(NativeReceivingEffectPoll::Pending{work})=>semio_framework_value::RetainedWorkOutcome{result:Ok(Default::default()),work},Ok(NativeReceivingEffectPoll::Complete(turn))=>{let progress=turn.result.expect("pending producer recovery refused").progress();recovered.set(Some(progress));semio_framework_value::RetainedWorkOutcome{result:Ok(progress),work:turn.work}},Err(error)=>semio_framework_value::RetainedWorkOutcome{result:Err(error.into()),work:0}}}))?;assert_eq!(progress.copied_bytes,cx.retained_progress().copied_bytes-before.copied_bytes);Ok(progress)}).unwrap();assert_eq!(recovered.get().unwrap().copied_bytes,law["copiedBytes"].as_u64().unwrap() as usize);assert!(result.copied_bytes>=recovered.get().unwrap().copied_bytes);assert_eq!(receives.get(),law["receiveCalls"].as_u64().unwrap());assert_eq!(recovers.get(),law["recoverCalls"].as_u64().unwrap());assert!(!frame.has_pending_recovery());assert!(producer.into_producer().is_ok());finish(&mut caller,&mut decoder);caller.retire(stock());
}

/// 🗣️ LAW: a terminally refused construction says which owner, which quoted demand and which cause refused it.
#[test]
fn a_failed_construction_names_its_owner_demand_and_cause(){
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(7545),Generation(2),stock(),clock,u64::MAX,100000);let mut decoder=caller.admitted_decoder();let mut admission=OriginalConstructionAdmission::default();let mut output:Option<Box<u8>>=None;bind(&mut caller,&mut decoder,&mut admission);
 let demand=OriginalConstructionDemand{items:1,copy_bytes:0,capacity_bytes:1,release_bytes:0,depth:1};
 let failure=(0..32).find_map(|_|caller.refreshed_turn_with_decoder(stock(),&mut decoder,|cx|admit_original_construction_settled(cx,&mut admission,&mut output,demand,1,|_,_|semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::literal(ValueRefusalKind::InvalidValue,"refused construction")),work:1})).err()).expect("a refused constructor fails terminally");
 let error=match &failure.primary{crate::OriginalTurnPrimary::Value(error)=>error.clone(),_=>panic!("typed value refusal expected")};
 assert_eq!(error.kind,ValueRefusalKind::InvalidValue);for part in ["u8","capacity_bytes: 1","refused construction"]{assert!(error.message.contains(part),"{part} missing from {}",error.message);}
 let mut moved=None;for _ in 0..8{caller.turn(stock(),|cx|{admission.take_failure_into_step(&mut moved,cx)?;Ok(())}).unwrap();if moved.is_some(){break}}
 let later=admission.failure_refusal("u8");assert!(later.message.contains("already moved")&&later.message.contains("refused construction"),"{}",later.message);retire(&mut caller,&mut moved);
 close_admission(&mut caller,&mut admission);finish(&mut caller,&mut decoder);caller.retire(stock());
}
