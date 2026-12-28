//! 🪜️ Drives the receiving floor through a live Source: the half share stays, a larger floor raises it, and a floor beyond the whole turn is refused for no more than an idle turn costs.
use super::{account,caller,close,measured,quantum,OriginalJobDecodeOwner,OriginalJobFixtureCaller};
use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress,RetirementDemand};
use serde_json::Value;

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
fn scoped_typed_observation_reports_actual_receipt_and_retains_refusal(){
 let law:Value=serde_json::from_str(include_str!("🧫️fixtures/typed-receiving.json")).unwrap();
 let quote=(RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:4096,maximum_release_bytes:4096,maximum_depth:4},4096);
 let mut caller=caller();let mut decoder=caller.admitted_decoder();
 for case in law["cases"].as_array().unwrap(){let mut finished=false;let mut calls=0;let mut seen=None;let mut actual_work=None;
  let call_fails=case["callFails"].as_bool().unwrap();let observer_fails=case["observerFails"].as_bool().unwrap();
  let value=law["value"].as_u64().unwrap();let expected_calls=case["observations"].as_u64().unwrap();
  for _ in 0..64{if finished{break}measured(&mut caller,&mut decoder,|cx|{
   let mut out=None;
   let opened=account(cx,|cx|cx.with_native_receiving_scoped_test(&mut out,quote,|native,_,_|{let before=native.actual_work();assert!(native.prepare_work(1)?);native.commit_work(1)?;actual_work=Some(u64::try_from(native.actual_work()-before).unwrap());if call_fails{Err(semio_framework_value::ValueError::invariant("decode refused"))}else{Ok(value)}},|value,progress,work|{calls+=1;seen=Some((*value,progress,work));if observer_fails{Err(semio_framework_value::ValueError::invariant("observation refused"))}else{Ok(())}}))?;
   if opened{
    let progress=cx.receiving_child_progress();let outcome=out.take().expect("retained Source outcome");
    assert_eq!(seen,(expected_calls!=0).then(||(value,progress,actual_work.unwrap())));
    assert_eq!(outcome.observation_refusal.is_some(),observer_fails&&expected_calls!=0);
    assert_eq!(outcome.is_refused(),case["refused"].as_bool().unwrap());
    assert_eq!(outcome.call.as_ref().ok().copied(),case["keepsValue"].as_bool().unwrap().then_some(value));
    cx.consume_receiving_retained(cx.receiving_issued_grant().unwrap(),progress)?;account(cx,|_|drop(outcome));finished=true;
   }
   Ok(())
  });}
  assert!(finished,"scoped observation did not open");assert_eq!(calls,expected_calls);
 }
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
