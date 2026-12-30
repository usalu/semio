//! 🪜️ Drives the receiving floor through a live Source: the half share stays, a larger floor raises it, and a floor beyond the whole turn is refused for no more than an idle turn costs.
use super::{account,caller,close,measured,quantum,OriginalJobDecodeOwner,OriginalJobFixtureCaller};
use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress,RetirementDemand};
use serde_json::Value;

static DEADLINE_CLOCK:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);
fn deadline_clock()->Option<u64>{Some(DEADLINE_CLOCK.load(std::sync::atomic::Ordering::SeqCst))}

#[test]
fn typed_scoped_witness_distinguishes_deadline_and_resumes(){
 use semio_framework_job::{Generation,NativeReadinessInterruption,OperationId};
 DEADLINE_CLOCK.store(0,std::sync::atomic::Ordering::SeqCst);
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(759),Generation(1),super::stock(),deadline_clock,u64::MAX,1_000_000);let mut decoder=caller.admitted_decoder();
 let quote=(RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:4096,maximum_release_bytes:4096,maximum_depth:4},4096);
 let mut results=Vec::with_capacity(2);
 for expire in [true,false]{for _ in 0..64{let mut finished=false;caller.refreshed_turn_with_decoder(super::quantum(),&mut decoder,|cx|cx.with_original_work_loan(100_000,if expire{100}else{300},|cx|{
  let mut out=None;let(opened,reason)=account(cx,|cx|cx.with_native_receiving_exact_value_interruption(&mut out,quote,false,|native,_,witness|{
   if expire{DEADLINE_CLOCK.store(200,std::sync::atomic::Ordering::SeqCst);for _ in 0..8192{if native.checkpoint().is_err(){break}}assert_eq!(witness.interruption(),Some(NativeReadinessInterruption::Deadline));}
   else{native.checkpoint()?;assert_eq!(witness.interruption(),None);}
   Ok(23u64)
  }))?;
  if opened{let issued=cx.receiving_issued_grant().unwrap();cx.consume_receiving_retained(issued,cx.receiving_child_progress())?;let value=account(cx,|_|out.take().unwrap().into_result().unwrap());results.push((reason,value));finished=true;}Ok(())
 })).unwrap();if finished{break}}
 }
 assert_eq!(results,[(Some(NativeReadinessInterruption::Deadline),23),(None,23)]);close(caller,decoder);
}

#[test]
fn typed_receiving_values_use_the_actual_original_scope_and_exact_quote(){
 let law:Value=serde_json::from_str(include_str!("🧫️fixtures/typed-receiving.json")).unwrap();
 let quote=(RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:4096,maximum_release_bytes:4096,maximum_depth:4},4096);
 let mut caller=caller();let mut decoder=caller.admitted_decoder();
 for exact in [false,true] {let mut received=None;
  for _ in 0..64 {if received.is_some(){break}measured(&mut caller,&mut decoder,|cx|{
   let mut out=None;
   let opened=if exact{account(cx,|cx|cx.with_native_receiving_exact_value(&mut out,quote,|_,grant|Ok((grant,law["value"].as_u64().unwrap()))))?}else{account(cx,|cx|cx.with_native_receiving_work_value(&mut out,RetirementDemand{depth:1,..Default::default()},|_,grant,_|Ok((grant,law["value"].as_u64().unwrap()))))?};
   if opened {let issued=cx.receiving_issued_grant().unwrap();cx.consume_receiving_retained(issued,cx.receiving_child_progress())?;received=Some(account(cx,|_|out.take().unwrap().into_result().unwrap()));}
   Ok(())
  });}
  let (grant,value)=received.expect("typed receiving scope admitted");assert_eq!(value,law["value"].as_u64().unwrap());if exact{assert_eq!(grant,quote.0)}
 }
 close(caller,decoder);
}

#[test]
fn exact_typed_receiving_reuses_only_its_own_held_capacity() {
 let law:Value=serde_json::from_str(include_str!("🧫️fixtures/receiving-held-capacity.json")).unwrap();
 let n=|key:&str|law[key].as_u64().unwrap() as usize;
 let mut caller=caller();
 let turn=super::stock();
 caller.birth_returns(turn);
 let mut decoder=caller.admitted_decoder();
 let quote=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:n("quotedCapacity"),maximum_release_bytes:n("quotedRelease"),maximum_depth:4};
 let admission=RetainedCloneGrant{maximum_release_bytes:turn.maximum_release_bytes/2,..turn};
 let mut admitted=false;
 for _ in 0..n("maximumTurns"){
  caller.turn_with_decoder(admission,&mut decoder,|cx|{
   admitted=cx.original_receiving_scope_held()||cx.admit_original_receiving_scope()?;
   Ok(())
  }).unwrap();
  if admitted{break}
 }
 assert!(admitted);
 let mut received=None;
 for _ in 0..n("maximumTurns"){
  caller.turn_with_decoder(turn,&mut decoder,|cx|{
   let serial=cx.original_receiving_scope_serial().unwrap();
   let pressure=cx.retained_grant().maximum_capacity_bytes.saturating_sub(n("freshCapacity"));
   assert!(cx.retained_grant().maximum_release_bytes>=pressure);
   let allocation=account(cx,|_|Vec::<u8>::with_capacity(pressure));
   let before=super::testkit::return_budget_snapshot(cx);
   assert_eq!(cx.retained_grant().maximum_capacity_bytes,n("freshCapacity"));
   assert!(before.held_capacity_bytes>=quote.maximum_capacity_bytes);
   let (resident,_)=cx.native_receiving_resident_allowance()?.unwrap();
   assert!(resident.maximum_capacity_bytes>=quote.maximum_capacity_bytes);
   assert!(resident.maximum_release_bytes>=quote.maximum_release_bytes);
   for narrow in [RetainedCloneGrant{maximum_capacity_bytes:n("freshCapacity"),..turn},RetainedCloneGrant{maximum_depth:quote.maximum_depth-1,..turn}]{
    cx.with_retained_loan(narrow,|cx|{
     let (resident,_)=cx.native_receiving_resident_allowance()?.unwrap();
     assert!(resident.maximum_capacity_bytes<=narrow.maximum_capacity_bytes);
     assert!(resident.maximum_release_bytes<=narrow.maximum_release_bytes);
     assert!(resident.maximum_depth<=narrow.maximum_depth);
     let mut denied=None;
     assert!(!cx.with_native_receiving_exact_scope_value(&mut denied,(quote,4096),|_,_|->Result<(),semio_framework_value::ValueError>{panic!("nested ceiling must bound held credit")})?);
     assert!(denied.is_none());
     Ok(())
    })?;
   }
   let mut output=None;
   if cx.with_native_receiving_exact_scope_value(&mut output,(quote,4096),|_,grant|Ok(grant))?{
    assert!(cx.receiving_issued_grant().is_none(),"the original construction scope settled its own receipt");
    received=Some(output.unwrap().into_result().unwrap());
    assert_eq!(cx.original_receiving_scope_serial(),Some(serial));
    let after=super::testkit::return_budget_snapshot(cx);
    assert!(after.conserved());
    assert_eq!(after.held_capacity_bytes,before.held_capacity_bytes);
    assert!(after.held_items>0&&after.held_copy_bytes>0&&after.held_fuel>0);
    cx.with_original_retirement(|cx|cx.narrow_original_scope())?;
    let retirement=super::testkit::return_budget_snapshot(cx);
    assert_eq!((retirement.held_items,retirement.held_copy_bytes,retirement.held_fuel),(0,0,0));
    assert_eq!((retirement.held_capacity_bytes,retirement.held_release_bytes),(after.held_capacity_bytes,after.held_release_bytes));
    assert!(retirement.conserved());
   }
   account(cx,|_|drop(allocation));
   Ok(())
  }).unwrap();
  if received.is_some(){break}
 }
 assert_eq!(received,Some(quote));
 close(caller,decoder);
}

#[test]
fn sealed_observed_receiving_retains_the_original_child_refusal(){
 let law:Value=serde_json::from_str(include_str!("🧫️fixtures/observed-refusal.json")).unwrap();
 let quote=(RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:4096,maximum_release_bytes:4096,maximum_depth:4},4096);
 let mut caller=caller();let mut decoder=caller.admitted_decoder();let mut finished=false;let mut calls=0u64;let mut actual_work=0u64;
 for _ in 0..law["maximumTurns"].as_u64().unwrap(){if finished{break}measured(&mut caller,&mut decoder,|cx|{
  let mut out=None;
  let opened=account(cx,|cx|cx.with_native_receiving_exact_observed(&mut out,quote,|native,_,_issued|{
   calls+=1;let before=native.actual_work();let units=law["work"].as_u64().unwrap();
   assert!(native.prepare_work(units)?);native.commit_work(u128::from(units))?;
   actual_work=u64::try_from(native.actual_work()-before).unwrap();
   Err(semio_framework_value::ValueError::invariant("decode refused"))
  }))?;
  if opened{
   let progress=cx.receiving_child_progress();let outcome=out.take().expect("retained Source outcome");
   assert_eq!(outcome.is_refused(),law["refused"].as_bool().unwrap());
   assert!(outcome.call.is_err());assert!(outcome.observation_refusal.is_none());
   cx.consume_receiving_retained(cx.receiving_issued_grant().unwrap(),progress)?;
   account(cx,|_|drop(outcome));finished=true;
  }
  Ok(())
 });}
 assert!(finished,"sealed receiving scope did not open");assert_eq!(calls,law["calls"].as_u64().unwrap());assert_eq!(actual_work,law["work"].as_u64().unwrap());
 close(caller,decoder);
}

/// 🔭️ Runs one funded turn under the floor and returns the grant the receiving body was offered, if the scope opened.
fn offered(caller:&mut OriginalJobFixtureCaller,decoder:&mut OriginalJobDecodeOwner,floor:RetirementDemand)->Option<RetainedCloneGrant>{
 let mut seen=None;
 measured(caller,decoder,|cx|{let mut out=None;account(cx,|cx|cx.with_native_receiving_work(&mut out,floor,|_,grant,_|{seen=Some(grant);Ok(())}))?;account(cx,|_|drop(out));if seen.is_some(){cx.consume_receiving_retained(cx.receiving_issued_grant().unwrap(),RetainedCloneProgress::default())?;}Ok(())});
 seen
}

/// 🧾️ The stock one turn took, in items and copy bytes.
fn fee(before:RetainedCloneGrant,after:RetainedCloneGrant)->(usize,usize){(before.maximum_items-after.maximum_items,before.maximum_copy_bytes-after.maximum_copy_bytes)}

#[test]
fn a_receiving_floor_raises_the_half_share_up_to_the_whole_turn_and_refuses_beyond_it_at_no_charge(){
 let law:Value=serde_json::from_str(include_str!("🧫️fixtures/receiving-floor.json")).unwrap();let n=|value:&Value,key:&str|value[key].as_u64().unwrap() as usize;
 let whole=quantum().maximum_copy_bytes;assert_eq!(n(&law,"turnCopyBytes"),whole);
 let mut caller=caller();let mut decoder=caller.admitted_decoder();let funded=caller.fuel_remaining();
 let idle={let stock=caller.remaining_grant();measured(&mut caller,&mut decoder,|_|Ok(()));fee(stock,caller.remaining_grant())};
 let share=(0..funded).find_map(|_|offered(&mut caller,&mut decoder,RetirementDemand::default())).expect("the automatic receiving share never opened");
 assert!(share.maximum_copy_bytes<=whole.div_ceil(2),"the automatic share exceeds half of the turn");
 for case in law["cases"].as_array().unwrap(){
  let id=case["id"].as_str().unwrap();let floor=RetirementDemand{copy_bytes:n(case,"floorCopyBytes"),depth:1,..Default::default()};
  match case["expect"].as_str().unwrap(){
   "share"=>{let grant=offered(&mut caller,&mut decoder,floor).unwrap_or_else(||panic!("{id} did not open"));assert_eq!(grant,share,"{id}");assert!(grant.maximum_copy_bytes>=floor.copy_bytes,"{id}");},
   "floor"=>{let grant=offered(&mut caller,&mut decoder,floor).unwrap_or_else(||panic!("{id} did not open"));assert_eq!(grant,RetainedCloneGrant{maximum_copy_bytes:floor.copy_bytes,..share},"{id}");assert!(grant.maximum_copy_bytes<whole,"{id}");},
   "refused"=>{assert!(floor.copy_bytes>whole,"{id}");for turn in 0..n(&law,"refusalTurns"){let stock=caller.remaining_grant();assert!(offered(&mut caller,&mut decoder,floor).is_none(),"{id} opened on turn {turn}");if turn>=n(&law,"settlingTurns"){let spent=fee(stock,caller.remaining_grant());assert!(spent.0<=idle.0&&spent.1<=idle.1,"{id} charged more than an idle turn on refused turn {turn}: {spent:?} against {idle:?}");}}},
   other=>panic!("unknown floor expectation {other}"),
  }
 }
 close(caller,decoder);
}

/// 🪙️ A quoted scope whose copy quote exceeds the whole turn never opens and is charged no more than an idle turn.
#[test]
fn a_quoted_receiving_scope_beyond_the_turn_is_refused_at_no_charge(){
 let law:Value=serde_json::from_str(include_str!("🧫️fixtures/receiving-quote-refusal.json")).unwrap();let n=|key:&str|law[key].as_u64().unwrap();
 let mut caller=caller();let mut decoder=caller.admitted_decoder();
 let idle={let stock=caller.remaining_grant();measured(&mut caller,&mut decoder,|_|Ok(()));fee(stock,caller.remaining_grant())};
 let quote=(RetainedCloneGrant{maximum_items:4,maximum_copy_bytes:n("quoteCopyBytes") as usize,maximum_depth:1,..Default::default()},1000);
 for turn in 0..n("refusalTurns"){
  let stock=caller.remaining_grant();let mut opened=false;
  measured(&mut caller,&mut decoder,|cx|{let mut out=None;account(cx,|cx|cx.with_native_receiving_quoted(&mut out,quote,|_,_|{opened=true;Ok(())}))?;account(cx,|_|drop(out));Ok(())});
  assert!(!opened,"the over-quoted scope opened on turn {turn}");
  if turn>=n("settlingTurns"){let spent=fee(stock,caller.remaining_grant());assert!(spent.0<=idle.0&&spent.1<=idle.1,"refused turn {turn} charged {spent:?} against an idle {idle:?}");}
 }
 close(caller,decoder);
}

/// 🪣️ A quoted scope opened over a held scope that carries no capacity is served the capacity it quotes, never a grant nobody can run, and waits or tops up instead.
#[test]
fn a_quoted_receiving_scope_over_a_held_scope_is_never_served_less_capacity_than_it_quotes(){
 let mut caller=caller();let mut decoder=caller.admitted_decoder();let funded=caller.fuel_remaining();
 assert!(offered(&mut caller,&mut decoder,RetirementDemand::default()).is_some(),"the held scope never opened");
 let quote=(RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:2368,maximum_capacity_bytes:2384,maximum_depth:1,..Default::default()},1);
 let mut served=None;
 for _ in 0..funded.min(64){
  measured(&mut caller,&mut decoder,|cx|{let mut out=None;account(cx,|cx|cx.with_native_receiving_quoted(&mut out,quote,|_,grant|{served=Some(grant);Ok(())}))?;account(cx,|_|drop(out));if served.is_some(){cx.consume_receiving_retained(cx.receiving_issued_grant().unwrap(),RetainedCloneProgress::default())?;}Ok(())});
  if served.is_some(){break}
 }
 if let Some(grant)=served{assert!(grant.maximum_capacity_bytes>=quote.0.maximum_capacity_bytes,"a quoted scope was served {grant:?} for a capacity quote of {}",quote.0.maximum_capacity_bytes)}
 close(caller,decoder);
}

/// 🪣️ A receiving scope opened over a held scope is served every axis it quotes with `exact`, never a shrunken grant whose first action nobody can fund.
#[test]
fn an_exact_receiving_scope_over_a_held_scope_is_served_every_axis_it_quotes(){
 let quote=(RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:8240,maximum_release_bytes:4312,maximum_depth:4},4097);
 let mut caller=caller();let mut decoder=caller.admitted_decoder();let funded=caller.fuel_remaining();
 assert!(offered(&mut caller,&mut decoder,RetirementDemand::default()).is_some(),"the held scope never opened");
 let mut served=None;
 for _ in 0..funded.min(64){
  measured(&mut caller,&mut decoder,|cx|{let mut out=None;account(cx,|cx|cx.with_native_receiving_exact(&mut out,quote,|_,grant|{served=Some(grant);Ok(())}))?;account(cx,|_|drop(out));if served.is_some(){cx.consume_receiving_retained(cx.receiving_issued_grant().unwrap(),RetainedCloneProgress::default())?;}Ok(())});
  if served.is_some(){break}
 }
 let grant=served.expect("an exact scope over a held scope never opened");
 assert!(grant.maximum_items>=quote.0.maximum_items&&grant.maximum_copy_bytes>=quote.0.maximum_copy_bytes&&grant.maximum_capacity_bytes>=quote.0.maximum_capacity_bytes&&grant.maximum_release_bytes>=quote.0.maximum_release_bytes&&grant.maximum_depth>=quote.0.maximum_depth,"an exact scope was served {grant:?} for the quote {:?}",quote.0);
 close(caller,decoder);
}

#[test]
fn nested_native_decoder_obeys_the_exact_original_grant() {
 use semio_framework_value::{RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll};
 let law:Value=serde_json::from_str(include_str!("../../../🛬️nested-receiving/🧪️tests/🔣️.json")).unwrap();
 for case in law["cases"].as_array().unwrap(){
  let mut caller=caller();let mut decoder=caller.admitted_decoder();let mut calls=0usize;
  let copy=if case["copyBeyondTurn"].as_bool().unwrap(){quantum().maximum_copy_bytes+1}else{1};
  let quote=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_depth:1,..Default::default()};
  for _ in 0..64{if calls>0{break}measured(&mut caller,&mut decoder,|cx|{
   account(cx,|cx|semio_framework_job::run_nested_native_receiving(cx,quote,1,|_,_|{calls+=1;RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:1})}))?;
   Ok(())
  });}
  assert_eq!(calls,case["expectedCalls"].as_u64().unwrap() as usize,"{}",case["id"]);
  close(caller,decoder);
 }
}
