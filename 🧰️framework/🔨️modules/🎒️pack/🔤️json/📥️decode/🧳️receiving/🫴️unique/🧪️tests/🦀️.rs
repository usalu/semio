//! 🧪️ Real Original Source loans fund every output prefix, foreign-borrow refusal, typed capture and physical cleanup.
use super::*;
use semio_framework_job::{Generation,OperationId,OriginalTurnFailure,StepContext};
use semio_framework_job_testing_caller::OriginalJobFixtureCaller;
use semio_framework_job_native_decode::OriginalNativeDecodePolicy;
use semio_framework_value::{retirement::controlled::ControlledRetirement};
use semio_framework_value_testing_allocator::observe_retirement_allocations as observe;
#[derive(Debug,PartialEq,serde::Serialize,serde::Deserialize,semio_framework_value::NativeReceive,semio_framework_value::RetireOwned)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
#[value(crate="::semio_framework_value",rename_all="camelCase",deny_unknown_fields)]
struct Projection{message:String,values:Vec<u8>}
fn drain(caller:&mut OriginalJobFixtureCaller,g:RetainedCloneGrant,state:&mut OriginalJsonOutputSource<Projection>,closes:&mut Vec<ControlledRetirement<OriginalJsonOutputOutcome>>){let mut spins=0usize;while let Some(close)=closes.last_mut(){spins+=1;assert!(spins<20000,"deferred outcome cleanup must reach its terminal empty state");if close.terminal_is_empty(){closes.pop();continue}match funded(caller,g,|cx|state.close_owned_step(close,cx)){Some(receipt)=>{assert!(receipt.receiving_refusal.is_none());receipt.value.unwrap();},None=>break}}}
fn clock()->Option<u64>{Some(1)}
fn funded<T>(caller:&mut OriginalJobFixtureCaller,g:RetainedCloneGrant,run:impl FnOnce(&mut StepContext<'_>)->Result<T,OriginalTurnFailure>)->T{let(result,heap)=observe(||caller.turn(g,run));let p=caller.receipt();assert_eq!(heap,(p.retained_capacity_bytes,p.released_bytes));result.unwrap()}
#[test]
fn unique_json_output_keeps_original_source_and_every_cancelled_typed_prefix(){
 let c:serde_json::Value=serde_json::from_str(include_str!("../🔣️.json")).unwrap();let stock=&c["stock"];let g=RetainedCloneGrant{maximum_items:stock["items"].as_u64().unwrap()as usize,maximum_copy_bytes:stock["copyBytes"].as_u64().unwrap()as usize,maximum_capacity_bytes:stock["capacityBytes"].as_u64().unwrap()as usize,maximum_release_bytes:stock["releaseBytes"].as_u64().unwrap()as usize,maximum_depth:stock["depth"].as_u64().unwrap()as usize};let limits=JsonReadLimits{maximum_bytes:2048,maximum_allocation_bytes:g.maximum_capacity_bytes,maximum_depth:16,maximum_items:10000};
 for row in c["cases"].as_array().unwrap(){for cut in std::iter::once(None).chain(c["cancelPrefixes"].as_array().unwrap().iter().map(|v|Some(v.as_u64().unwrap()as usize))){let wire=row["wire"].as_str().unwrap();let accepted=row["accepted"].as_bool().unwrap();let oracle=serde_json::from_str::<Projection>(wire);assert_eq!(oracle.is_ok(),accepted);let mut caller=OriginalJobFixtureCaller::admit(OperationId(941),Generation(1),g,clock,100000000,stock["fuel"].as_u64().unwrap());caller.retain_dispatch().unwrap();let mut state=OriginalJsonOutputSource::<Projection>::new(OriginalNativeDecodePolicy{maximum_owned_bytes:g.maximum_capacity_bytes},limits);let mut captured=None;let mut failed=false;let mut checked_foreign=false;let mut closes=Vec::new();
  for at in 0..100000{if cut==Some(at){break}let outcome=funded(&mut caller,g,|cx|if state.ready(){state.take_step(&mut captured,cx)}else{state.receive_step(wire.as_bytes(),cx)});
   if let Some(outcome)=outcome{assert!(outcome.receiving_refusal.is_none());failed=outcome.value.is_err();closes.push(ControlledRetirement::retain(outcome));drain(&mut caller,g,&mut state,&mut closes);if failed{break}}
   if !checked_foreign&&state.receiver().is_some(){let foreign=wire.as_bytes().to_vec();let result=funded(&mut caller,g,|cx|state.receive_step(&foreign,cx)).unwrap();assert!(result.receiving_refusal.is_none());assert!(result.value.is_err());assert_eq!(result.progress,Default::default());assert_eq!(result.work,0);closes.push(ControlledRetirement::retain(result));drain(&mut caller,g,&mut state,&mut closes);checked_foreign=true;}
   if captured.is_some(){break}assert!(at<99999);
  }
  if cut.is_none(){assert_eq!(failed,!accepted);assert_eq!(captured.is_some(),accepted);if let Some(value)=captured.as_ref(){assert_eq!(value,&oracle.unwrap());}}
  caller.cancel().cancel_now();drain(&mut caller,g,&mut state,&mut closes);
  if let Some(value)=captured{let(mut close,heap)=observe(||ControlledRetirement::new(value).unwrap_or_else(|_|panic!("unique captured output supports controlled retirement")));assert_eq!(heap,(0,0));for at in 0..100000{if close.terminal_is_empty(){break}if let Some(outcome)=funded(&mut caller,g,|cx|state.close_owned_step(&mut close,cx)){assert!(outcome.receiving_refusal.is_none());outcome.value.unwrap();}assert!(at<99999)}assert!(close.terminal_is_empty());}
  for at in 0..100000{if state.terminal_is_empty(){break}drain(&mut caller,g,&mut state,&mut closes);match funded(&mut caller,g,|cx|state.close_step(cx)){OriginalJsonOutputClose::Producer(Some(outcome))=>{assert!(outcome.receiving_refusal.is_none());outcome.value.unwrap();},_=>{}}assert!(at<99999)}assert!(closes.is_empty());assert!(state.terminal_is_empty());assert!(caller.fuel_remaining()>0);caller.retire(g);
 }}
}

#[test]
fn source_owned_unique_output_returns_real_typed_capture_before_decoder_retirement(){
 let corpus:serde_json::Value=serde_json::from_str(include_str!("../🔣️.json")).unwrap();let g=RetainedCloneGrant{maximum_items:1000000,maximum_copy_bytes:16777216,maximum_capacity_bytes:16777216,maximum_release_bytes:16777216,maximum_depth:64};
 let mut worst=0usize;for row in corpus["cases"].as_array().unwrap(){for cut in std::iter::once(None).chain(corpus["cancelPrefixes"].as_array().unwrap().iter().map(|value|Some(value.as_u64().unwrap()as usize))){let wire=row["wire"].as_str().unwrap();let oracle=serde_json::from_str::<Projection>(wire);let mut caller=OriginalJobFixtureCaller::admit(OperationId(942),Generation(1),g,clock,100000000,1000000);caller.retain_dispatch().unwrap();let mut state=OriginalJsonOutputSource::<Projection>::new(OriginalNativeDecodePolicy{maximum_owned_bytes:g.maximum_capacity_bytes},JsonReadLimits{maximum_bytes:2048,maximum_allocation_bytes:g.maximum_capacity_bytes,maximum_depth:16,maximum_items:10000});let mut captured=None;let mut refused=false;let mut used=0usize;let mut closes=Vec::new();
  for at in 0..100000{if cut==Some(at){break}let outcome=funded(&mut caller,g,|cx|if state.ready(){state.take_step(&mut captured,cx)}else{state.receive_step(wire.as_bytes(),cx)});if let Some(outcome)=outcome{assert!(outcome.receiving_refusal.is_none());let failed=outcome.value.is_err();closes.push(ControlledRetirement::retain(outcome));drain(&mut caller,g,&mut state,&mut closes);if failed{refused=true;used=at+1;break}}if captured.is_some(){used=at+1;break}assert!(at<99999)}if cut.is_none(){worst=worst.max(used);assert_eq!(refused,oracle.is_err());assert_eq!(captured.as_ref(),oracle.as_ref().ok());}
  caller.cancel().cancel_now();drain(&mut caller,g,&mut state,&mut closes);if let Some(value)=captured{let mut close=ControlledRetirement::new(value).unwrap_or_else(|_|panic!("captured output supports controlled retirement"));for at in 0..100000{if close.terminal_is_empty(){break}if let Some(outcome)=funded(&mut caller,g,|cx|state.close_owned_step(&mut close,cx)){assert!(outcome.receiving_refusal.is_none());outcome.value.unwrap();}assert!(at<99999)}}for at in 0..100000{if state.terminal_is_empty(){break}drain(&mut caller,g,&mut state,&mut closes);match funded(&mut caller,g,|cx|state.close_step(cx)){OriginalJsonOutputClose::Producer(Some(outcome))=>{assert!(outcome.receiving_refusal.is_none());outcome.value.unwrap();},_=>{}}assert!(at<99999)}assert!(closes.is_empty());assert!(state.terminal_is_empty());assert!(caller.fuel_remaining()>0);caller.retire(g);
 }}
 assert!(worst<=12,"a 39-byte wire completes within a bounded number of receive turns: {worst}");
}

#[test]
fn per_turn_outcome_costs_what_it_holds_and_failures_stay_out_of_line(){
 use std::mem::size_of;
 let(outcome,ticket,turn,primary)=(size_of::<OriginalJsonOutputOutcome>(),size_of::<OriginalJsonOutputFailure>(),size_of::<OriginalTurnFailure>(),size_of::<semio_framework_value_native_owned::OriginalReceivingPrimary>());
 assert!(ticket<=128,"failure ticket {ticket} bytes");
 assert!(outcome<=256,"per-turn outcome {outcome} bytes must not hold the {turn} byte receiving refusal inline");
 assert!(primary<=turn);
}

#[test]
fn invalid_utf8_keeps_its_paid_prefix_and_failure_owner(){
 let corpus:serde_json::Value=serde_json::from_str(include_str!("../🔣️.json")).unwrap();
 let mut wire=corpus["cases"].as_array().unwrap().iter().find(|row|row["name"]=="unicode").unwrap()["wire"].as_str().unwrap().as_bytes().to_vec();
 let prefix=corpus["invalidUtf8"]["validPrefix"].as_u64().unwrap()as usize;
 wire[prefix]=corpus["invalidUtf8"]["invalidByte"].as_u64().unwrap()as u8;
 assert!(serde_json::from_slice::<Projection>(&wire).is_err());
 let g=RetainedCloneGrant{maximum_items:1_000_000,maximum_copy_bytes:16_777_216,maximum_capacity_bytes:16_777_216,maximum_release_bytes:16_777_216,maximum_depth:64};
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(943),Generation(1),g,clock,100_000_000,1_000_000);
 caller.retain_dispatch().unwrap();
 let limits=JsonReadLimits{maximum_bytes:2048,maximum_allocation_bytes:g.maximum_capacity_bytes,maximum_depth:16,maximum_items:10000};
 let mut source=OriginalJsonOutputSource::<Projection>::new(OriginalNativeDecodePolicy{maximum_owned_bytes:g.maximum_capacity_bytes},limits);
 let mut closes=Vec::new();
 let mut refused=false;
 for _ in 0..100 {
  if let Some(outcome)=funded(&mut caller,g,|cx|source.receive_step(&wire,cx)){
   assert!(outcome.receiving_refusal.is_none());
   if outcome.value.is_err(){
    let receiver=source.receiver().unwrap();
    let parser=receiver.parser.as_ref().unwrap();
    assert_eq!(parser.owned_turn_quote(&wire,0,10),(0,0));
    assert_eq!(parser.owned_turn_quote(&wire,1,10),(1,0));
    assert!(matches!(receiver.syntax_error(),Some(JsonError::InvalidUtf8)));
    assert!(receiver.failure().is_some());
    assert!(receiver.action.terminal_is_empty());
    assert_eq!(receiver.bytes_read(),0);
    assert_eq!(parser.last_turn_work(),prefix as u64+1);
    assert_eq!(parser.normal_step_progress().copied_items,prefix+1);
    refused=true;
   }
   closes.push(ControlledRetirement::retain(outcome));
   drain(&mut caller,g,&mut source,&mut closes);
   if refused{break}
  }
 }
 assert!(refused);
 caller.cancel().cancel_now();
 for _ in 0..100000{
  drain(&mut caller,g,&mut source,&mut closes);
  if source.terminal_is_empty(){break}
  if let OriginalJsonOutputClose::Producer(Some(outcome))=funded(&mut caller,g,|cx|source.close_step(cx)){
   assert!(outcome.receiving_refusal.is_none());
   outcome.value.unwrap();
  }
 }
 assert!(closes.is_empty());
 assert!(source.terminal_is_empty());
 caller.retire(g);
}

#[path="📏️work-equivalence/🦀️.rs"]
mod work_equivalence;

thread_local! {
    static SLICED_CLOCK: std::cell::Cell<Option<u64>> = const { std::cell::Cell::new(None) };
}

fn sliced_clock() -> Option<u64> {
    SLICED_CLOCK.with(|clock| {
        let remaining = clock.get();
        clock.set(remaining.map(|reads| reads.saturating_sub(1)));
        (remaining != Some(0)).then_some(1)
    })
}

#[test]
fn owned_output_close_recovers_every_selected_clock_cut() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../🔣️.json")).unwrap();
    let law: serde_json::Value = serde_json::from_str(include_str!("🔣️owned-clock-cuts.json")).unwrap();
    let row = corpus["cases"].as_array().unwrap().iter().find(|row| row["name"] == law["case"]).unwrap();
    let wire = row["wire"].as_str().unwrap().as_bytes();
    let expected: Projection = serde_json::from_slice(wire).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 1 << 24, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 24, maximum_depth: 64 };
    let limits = JsonReadLimits { maximum_bytes: 2048, maximum_allocation_bytes: grant.maximum_capacity_bytes, maximum_depth: 16, maximum_items: 10_000 };
    let max_turns = law["maximumTurns"].as_u64().unwrap() as usize;
    for selected in law["closeTurns"].as_array().unwrap() {
        for reads in law["clockReads"][0].as_u64().unwrap()..law["clockReads"][1].as_u64().unwrap() {
            SLICED_CLOCK.with(|clock| clock.set(None));
            let mut caller = OriginalJobFixtureCaller::admit(OperationId(946), Generation(1), grant, sliced_clock, 100_000_000, 10_000_000);
            caller.retain_dispatch().unwrap();
            let mut source = OriginalJsonOutputSource::<Projection>::new(OriginalNativeDecodePolicy { maximum_owned_bytes: grant.maximum_capacity_bytes }, limits);
            let mut captured = None;
            let mut receipts = Vec::new();
            for turn in 0..max_turns {
                if let Some(outcome) = funded(&mut caller, grant, |cx| if source.ready() { source.take_step(&mut captured, cx) } else { source.receive_step(wire, cx) }) {
                    assert!(outcome.receiving_refusal.is_none()); assert!(outcome.value.is_ok()); receipts.push(ControlledRetirement::retain(outcome));
                    drain(&mut caller, grant, &mut source, &mut receipts);
                }
                if captured.is_some() { break; }
                assert!(turn + 1 < max_turns);
            }
            assert_eq!(captured.as_ref(), Some(&expected));
            caller.cancel().cancel_now();
            drain(&mut caller, grant, &mut source, &mut receipts);
            let mut owner = ControlledRetirement::retain(captured.take().unwrap());
            let mut injected = false;
            for turn in 0..max_turns {
                if owner.terminal_is_empty() { break; }
                let outcome = funded(&mut caller, grant, |cx| {
                    if turn == selected.as_u64().unwrap() as usize { cx.restore_clock_stride(semio_framework_job::ClockStride::new()); SLICED_CLOCK.with(|clock| clock.set(Some(reads))); injected = true; }
                    let result = source.close_owned_step(&mut owner, cx);
                    SLICED_CLOCK.with(|clock| clock.set(None));
                    result
                });
                if let Some(outcome) = outcome { assert!(outcome.receiving_refusal.is_none()); outcome.value.unwrap(); }
                assert!(turn + 1 < max_turns);
            }
            assert!(injected); assert!(owner.terminal_is_empty());
            for turn in 0..max_turns {
                if source.terminal_is_empty() { break; }
                drain(&mut caller, grant, &mut source, &mut receipts);
                if let OriginalJsonOutputClose::Producer(Some(outcome)) = funded(&mut caller, grant, |cx| source.close_step(cx)) { assert!(outcome.receiving_refusal.is_none()); outcome.value.unwrap(); }
                assert!(turn + 1 < max_turns);
            }
            assert!(receipts.is_empty()); assert!(source.terminal_is_empty()); caller.retire(grant);
        }
    }
}

#[test]
fn yielded_output_retirement_preserves_the_accepted_payload() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../🔣️.json")).unwrap();
    let case = &corpus["pausedRetirement"];
    let fixture = corpus["cases"].as_array().unwrap().iter().find(|row| row["name"] == case["case"]).unwrap();
    let wire = fixture["wire"].as_str().unwrap().as_bytes();
    let expected: Projection = serde_json::from_value(case["output"].clone()).unwrap();
    assert_eq!(serde_json::from_slice::<Projection>(wire).unwrap(), expected);
    let grant = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 1 << 24, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 24, maximum_depth: 64 };
    let limits = JsonReadLimits { maximum_bytes: 2048, maximum_allocation_bytes: grant.maximum_capacity_bytes, maximum_depth: 16, maximum_items: 10_000 };
    let mut slices = Vec::new();
    let clock_reads = &case["clockReads"];
    for reads in clock_reads[0].as_u64().unwrap()..clock_reads[1].as_u64().unwrap() {
        SLICED_CLOCK.with(|clock| clock.set(None));
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(945), Generation(1), grant, sliced_clock, 100_000_000, 1_000_000);
        caller.retain_dispatch().unwrap();
        let mut source = OriginalJsonOutputSource::<Projection>::new(OriginalNativeDecodePolicy { maximum_owned_bytes: grant.maximum_capacity_bytes }, limits);
        let mut captured = None;
        let mut closes = Vec::new();
        let mut sliced = false;
        let mut refused = None;
        for _ in 0..1000 {
            let phase = source.receiver().map(|receiver| receiver.phase());
            let offered = RetainedCloneGrant { maximum_items: if phase == Some("take") { 1 } else { grant.maximum_items }, ..grant };
            let outcome = funded(&mut caller, offered, |cx| {
                if !sliced && phase == case["phase"].as_str() {
                    cx.restore_clock_stride(semio_framework_job::ClockStride::new());
                    SLICED_CLOCK.with(|clock| clock.set(Some(reads)));
                    sliced = true;
                }
                assert!(!cx.is_cancelled());
                let outcome = if source.ready() { source.take_step(&mut captured, cx) } else { source.receive_step(wire, cx) };
                SLICED_CLOCK.with(|clock| clock.set(None));
                outcome
            });
            if let Some(outcome) = outcome {
                if outcome.value.is_err() || outcome.receiving_refusal.is_some() {
                    refused = Some(format!("{:?}; {:?}", outcome.value, source.failure()));
                }
                closes.push(ControlledRetirement::retain(outcome));
                drain(&mut caller, grant, &mut source, &mut closes);
            }
            if captured.is_some() || refused.is_some() { break; }
        }
        assert!(sliced);
        let correct = captured.as_ref() == Some(&expected);
        caller.cancel().cancel_now();
        let mut output = captured.map(ControlledRetirement::retain);
        for _ in 0..1000 {
            if output.as_ref().is_none_or(ControlledRetirement::terminal_is_empty) { break; }
            if let Some(outcome) = funded(&mut caller, grant, |cx| source.close_owned_step(output.as_mut().unwrap(), cx)) {
                assert!(outcome.receiving_refusal.is_none());
                outcome.value.unwrap();
            }
        }
        assert!(output.as_ref().is_none_or(ControlledRetirement::terminal_is_empty));
        for _ in 0..1000 {
            if source.terminal_is_empty() { break; }
            if let OriginalJsonOutputClose::Producer(Some(outcome)) = funded(&mut caller, grant, |cx| source.close_step(cx)) {
                assert!(outcome.receiving_refusal.is_none());
                outcome.value.unwrap();
            }
        }
        assert!(source.terminal_is_empty());
        caller.retire(grant);
        if !correct || refused.is_some() { slices.push((reads, refused)); }
    }
    assert!(slices.is_empty(), "{slices:?}");
}

/// 📏️ The composed close quote follows its actual receiver and controlled owner.
#[test]
fn unique_json_source_quotes_the_selected_close_owner(){
 let grant=RetainedCloneGrant{maximum_items:1_000_000,maximum_copy_bytes:16_777_216,maximum_capacity_bytes:16_777_216,maximum_release_bytes:16_777_216,maximum_depth:64};
 let limits=JsonReadLimits{maximum_bytes:2048,maximum_allocation_bytes:grant.maximum_capacity_bytes,maximum_depth:16,maximum_items:10000};
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(944),Generation(1),grant,clock,100_000_000,1_000_000);caller.retain_dispatch().unwrap();
 let mut source=OriginalJsonOutputSource::<Projection>::new(OriginalNativeDecodePolicy{maximum_owned_bytes:grant.maximum_capacity_bytes},limits);
 let mut owned=ControlledRetirement::retain(String::from("quoted owner"));assert_eq!(source.close_owned_demands(&owned,4096).unwrap(),owned.next_demand(4096).unwrap());drop(owned.take_original());
 let mut receipts=Vec::new();for at in 0..1000{if source.receiver().is_some(){break}if let Some(receipt)=funded(&mut caller,grant,|cx|source.receive_step(br#"{"message":"ok","values":[]}"#,cx)){receipts.push(ControlledRetirement::retain(receipt))}assert!(at<999)}
 let receiver=source.receiver().expect("actual receiver was admitted");assert_eq!(source.close_demands(4096).unwrap(),receiver.close_demands(4096).unwrap());
 caller.cancel().cancel_now();for at in 0..100_000{drain(&mut caller,grant,&mut source,&mut receipts);if source.terminal_is_empty(){break}if let OriginalJsonOutputClose::Producer(Some(receipt))=funded(&mut caller,grant,|cx|source.close_step(cx)){assert!(receipt.receiving_refusal.is_none());receipt.value.unwrap();}assert!(at<99_999)}assert!(receipts.is_empty());assert!(source.terminal_is_empty());caller.retire(grant);
}


#[test]
fn original_paid_receiver_admission_preserves_controlled_slot_and_source(){
 use std::cell::Cell;
 use semio_framework_pack_json::{JsonPaidGrammarReceiver,JsonReadSource,Value};
 struct Counted<'a>{bytes:&'a [u8],reads:Cell<usize>}
 impl JsonReadSource for Counted<'_>{
  fn byte_len(&self)->usize{self.bytes.len()}
  fn byte_at(&self,index:usize)->Option<u8>{self.reads.set(self.reads.get()+1);self.bytes.get(index).copied()}
 }
 let corpus:serde_json::Value=serde_json::from_str(include_str!("../🔣️.json")).unwrap();
 let wire=corpus["cases"].as_array().unwrap().iter().find(|row|row["accepted"]==true).unwrap()["wire"].as_str().unwrap();
 assert!(serde_json::from_str::<Projection>(wire).is_ok());
 let input=Counted{bytes:wire.as_bytes(),reads:Cell::new(0)};
 let grant=RetainedCloneGrant{maximum_items:1000000,maximum_copy_bytes:16777216,maximum_capacity_bytes:16777216,maximum_release_bytes:16777216,maximum_depth:64};
 let limits=JsonReadLimits{maximum_bytes:2048,maximum_allocation_bytes:grant.maximum_capacity_bytes,maximum_depth:16,maximum_items:10000};
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(944),Generation(1),grant,clock,100000000,1000000);
 caller.retain_dispatch().unwrap();
 let mut state=OriginalJsonOutputSource::<Projection>::new(OriginalNativeDecodePolicy{maximum_owned_bytes:grant.maximum_capacity_bytes},limits);
 let mut owner=ControlledRetirement::<JsonPaidGrammarReceiver<Value>>::empty();
 let (demand,work)=OriginalJsonOutputSource::<Projection>::paid_receiver_demand::<Value>().unwrap();
 let mut denied=grant;denied.maximum_copy_bytes=demand.copy_bytes-1;
 let mut closes=Vec::new();
 if let Some(outcome)=funded(&mut caller,denied,|cx|state.paid_receiver_step(&input,JsonMemberPolicy::Reject,limits,&mut owner,cx)){
  assert!(outcome.receiving_refusal.is_none());outcome.value.as_ref().unwrap();
  closes.push(ControlledRetirement::retain(outcome));drain(&mut caller,grant,&mut state,&mut closes);
 }
 assert!(owner.original().is_none());assert_eq!(input.reads.get(),0);
 for _ in 0..1000{
  if owner.original().is_some(){break}
  if let Some(outcome)=funded(&mut caller,grant,|cx|state.paid_receiver_step(&input,JsonMemberPolicy::Reject,limits,&mut owner,cx)){
   assert!(outcome.receiving_refusal.is_none());outcome.value.as_ref().unwrap();
   if owner.original().is_some(){assert_eq!(outcome.progress.copied_bytes,demand.copy_bytes);assert!(outcome.work>=work)}
   closes.push(ControlledRetirement::retain(outcome));drain(&mut caller,grant,&mut state,&mut closes);
  }
 }
 assert!(owner.original().is_some());assert_eq!(input.reads.get(),0);
 let mut session=ControlledRetirement::<semio_framework_pack_json::JsonPaidGrammarSession<Value>>::empty();
 let (session_demand,_)=OriginalJsonOutputSource::<Projection>::paid_session_demand::<Value>().unwrap();
 let mut short=grant;short.maximum_copy_bytes=session_demand.copy_bytes-1;
 if let Some(outcome)=funded(&mut caller,short,|cx|state.paid_session_step(&mut owner,&mut session,cx)){
  assert!(outcome.receiving_refusal.is_none());outcome.value.as_ref().unwrap();
  closes.push(ControlledRetirement::retain(outcome));drain(&mut caller,grant,&mut state,&mut closes);
 }
 assert!(owner.original().is_some());assert!(session.original().is_none());assert_eq!(input.reads.get(),0);
 for _ in 0..1000{
  if session.original().is_some(){break}
  if let Some(outcome)=funded(&mut caller,grant,|cx|state.paid_session_step(&mut owner,&mut session,cx)){
   assert!(outcome.receiving_refusal.is_none());outcome.value.as_ref().unwrap();
   closes.push(ControlledRetirement::retain(outcome));drain(&mut caller,grant,&mut state,&mut closes);
  }
 }
 assert!(owner.terminal_is_empty());assert!(session.original().is_some());
 for _ in 0..1000{
  if input.reads.get()>0{break}
  if let Some(outcome)=funded(&mut caller,grant,|cx|state.paid_session_advance(&input,&mut session,cx)){
   assert!(outcome.receiving_refusal.is_none());outcome.value.as_ref().unwrap();
   let mut close=ControlledRetirement::retain(outcome);
   for _ in 0..100000{
    if close.terminal_is_empty(){break}
    if let Some(settled)=funded(&mut caller,grant,|cx|state.close_owned_step(&mut close,cx)){assert!(settled.receiving_refusal.is_none());settled.value.unwrap();}
   }
   assert!(close.terminal_is_empty());
  }
 }
 assert!(input.reads.get()>0);
 caller.cancel().cancel_now();
 assert!(funded(&mut caller,grant,|cx|state.paid_session_advance(&input,&mut session,cx)).is_none());
 for _ in 0..100000{
  if session.terminal_is_empty(){break}
  if let Some(outcome)=funded(&mut caller,grant,|cx|state.close_owned_step(&mut session,cx)){assert!(outcome.receiving_refusal.is_none());outcome.value.unwrap();}
 }
 assert!(session.terminal_is_empty());
 for _ in 0..100000{
  drain(&mut caller,grant,&mut state,&mut closes);
  if state.terminal_is_empty(){break}
  if let OriginalJsonOutputClose::Producer(Some(outcome))=funded(&mut caller,grant,|cx|state.close_step(cx)){assert!(outcome.receiving_refusal.is_none());outcome.value.unwrap();}
 }
 assert!(closes.is_empty());assert!(state.terminal_is_empty());caller.retire(grant);
}

#[test]
fn original_paid_session_output_is_transferred_once_only_when_funded(){
 use std::cell::Cell;
 use semio_framework_pack_json::{JsonPaidGrammarReceiver,JsonReadSource,Value};
 struct Counted<'a>{bytes:&'a [u8],reads:Cell<usize>}
 impl JsonReadSource for Counted<'_>{
  fn byte_len(&self)->usize{self.bytes.len()}
  fn byte_at(&self,index:usize)->Option<u8>{self.reads.set(self.reads.get()+1);self.bytes.get(index).copied()}
 }
 let corpus:serde_json::Value=serde_json::from_str(include_str!("../🔣️.json")).unwrap();
 let wire=corpus["cases"].as_array().unwrap().iter().find(|row|row["accepted"]==true).unwrap()["wire"].as_str().unwrap();
 assert!(serde_json::from_str::<Projection>(wire).is_ok());
 let input=Counted{bytes:wire.as_bytes(),reads:Cell::new(0)};
 let grant=RetainedCloneGrant{maximum_items:1000000,maximum_copy_bytes:16777216,maximum_capacity_bytes:16777216,maximum_release_bytes:16777216,maximum_depth:64};
 let limits=JsonReadLimits{maximum_bytes:2048,maximum_allocation_bytes:grant.maximum_capacity_bytes,maximum_depth:16,maximum_items:10000};
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(944),Generation(1),grant,clock,100000000,1000000);
 caller.retain_dispatch().unwrap();
 let mut state=OriginalJsonOutputSource::<Projection>::new(OriginalNativeDecodePolicy{maximum_owned_bytes:grant.maximum_capacity_bytes},limits);
 let mut owner=ControlledRetirement::<JsonPaidGrammarReceiver<Value>>::empty();
 let (demand,work)=OriginalJsonOutputSource::<Projection>::paid_receiver_demand::<Value>().unwrap();
 let mut denied=grant;denied.maximum_copy_bytes=demand.copy_bytes-1;
 let mut closes=Vec::new();
 if let Some(outcome)=funded(&mut caller,denied,|cx|state.paid_receiver_step(&input,JsonMemberPolicy::Reject,limits,&mut owner,cx)){
  assert!(outcome.receiving_refusal.is_none());outcome.value.as_ref().unwrap();
  closes.push(ControlledRetirement::retain(outcome));drain(&mut caller,grant,&mut state,&mut closes);
 }
 assert!(owner.original().is_none());assert_eq!(input.reads.get(),0);
 for _ in 0..1000{
  if owner.original().is_some(){break}
  if let Some(outcome)=funded(&mut caller,grant,|cx|state.paid_receiver_step(&input,JsonMemberPolicy::Reject,limits,&mut owner,cx)){
   assert!(outcome.receiving_refusal.is_none());outcome.value.as_ref().unwrap();
   if owner.original().is_some(){assert_eq!(outcome.progress.copied_bytes,demand.copy_bytes);assert!(outcome.work>=work)}
   closes.push(ControlledRetirement::retain(outcome));drain(&mut caller,grant,&mut state,&mut closes);
  }
 }
 assert!(owner.original().is_some());assert_eq!(input.reads.get(),0);
 let mut session=ControlledRetirement::<semio_framework_pack_json::JsonPaidGrammarSession<Value>>::empty();
 let (session_demand,_)=OriginalJsonOutputSource::<Projection>::paid_session_demand::<Value>().unwrap();
 let mut short=grant;short.maximum_copy_bytes=session_demand.copy_bytes-1;
 if let Some(outcome)=funded(&mut caller,short,|cx|state.paid_session_step(&mut owner,&mut session,cx)){
  assert!(outcome.receiving_refusal.is_none());outcome.value.as_ref().unwrap();
  closes.push(ControlledRetirement::retain(outcome));drain(&mut caller,grant,&mut state,&mut closes);
 }
 assert!(owner.original().is_some());assert!(session.original().is_none());assert_eq!(input.reads.get(),0);
 for _ in 0..1000{
  if session.original().is_some(){break}
  if let Some(outcome)=funded(&mut caller,grant,|cx|state.paid_session_step(&mut owner,&mut session,cx)){
   assert!(outcome.receiving_refusal.is_none());outcome.value.as_ref().unwrap();
   closes.push(ControlledRetirement::retain(outcome));drain(&mut caller,grant,&mut state,&mut closes);
  }
 }
 assert!(owner.terminal_is_empty());assert!(session.original().is_some());
 for _ in 0..1000{
  if input.reads.get()>0{break}
  if let Some(outcome)=funded(&mut caller,grant,|cx|state.paid_session_advance(&input,&mut session,cx)){
   assert!(outcome.receiving_refusal.is_none());outcome.value.as_ref().unwrap();
   let mut close=ControlledRetirement::retain(outcome);
   for _ in 0..100000{
    if close.terminal_is_empty(){break}
    if let Some(settled)=funded(&mut caller,grant,|cx|state.close_owned_step(&mut close,cx)){assert!(settled.receiving_refusal.is_none());settled.value.unwrap();}
   }
   assert!(close.terminal_is_empty());
  }
 }
 assert!(input.reads.get()>0);
 for at in 0..100000 {
  if session.original().unwrap().phase()=="ready" {break}
  if let Some(outcome)=funded(&mut caller,grant,|cx|state.paid_session_advance(&input,&mut session,cx)){
   assert!(outcome.receiving_refusal.is_none());outcome.value.as_ref().unwrap();
   let mut close=ControlledRetirement::retain(outcome);
   for _ in 0..100000 {if close.terminal_is_empty(){break} if let Some(settled)=funded(&mut caller,grant,|cx|state.close_owned_step(&mut close,cx)){assert!(settled.receiving_refusal.is_none());settled.value.unwrap();}}
   assert!(close.terminal_is_empty());
  }
  assert!(at<99999);
 }
 let (demand,_)=session.original().unwrap().slot_handoff_demand().unwrap().unwrap();
 let mut output=ControlledRetirement::<Value>::empty();
 let mut short=grant;short.maximum_copy_bytes=demand.copy_bytes-1;
 if let Some(outcome)=funded(&mut caller,short,|cx|state.paid_session_output_step(&mut session,&mut output,cx)){
  assert!(outcome.receiving_refusal.is_none());outcome.value.as_ref().unwrap();closes.push(ControlledRetirement::retain(outcome));drain(&mut caller,grant,&mut state,&mut closes);
 }
 assert!(output.original().is_none());assert_eq!(session.original().unwrap().phase(),"ready");
 for at in 0..1000 {
  if output.original().is_some(){break}
  if let Some(outcome)=funded(&mut caller,grant,|cx|state.paid_session_output_step(&mut session,&mut output,cx)){
   assert!(outcome.receiving_refusal.is_none());outcome.value.as_ref().unwrap();closes.push(ControlledRetirement::retain(outcome));drain(&mut caller,grant,&mut state,&mut closes);
  }
  assert!(at<999);
 }
 assert_eq!(session.original().unwrap().phase(),"published");
 let reads=input.reads.get();
 if let Some(outcome)=funded(&mut caller,grant,|cx|state.paid_session_output_step(&mut session,&mut output,cx)){
  assert!(outcome.receiving_refusal.is_none());assert!(outcome.value.is_err());closes.push(ControlledRetirement::retain(outcome));drain(&mut caller,grant,&mut state,&mut closes);
 }
 assert_eq!(session.original().unwrap().phase(),"published");assert!(output.original().is_some());assert_eq!(input.reads.get(),reads);
 let expected:serde_json::Value=serde_json::from_str(wire).unwrap();
 assert_eq!(serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_string(output.original().unwrap())).unwrap(),expected);
 caller.cancel().cancel_now();
 for _ in 0..100000 {if output.terminal_is_empty(){break}if let Some(outcome)=funded(&mut caller,grant,|cx|state.close_owned_step(&mut output,cx)){assert!(outcome.receiving_refusal.is_none());outcome.value.unwrap();}}
 assert!(output.terminal_is_empty());
 assert!(funded(&mut caller,grant,|cx|state.paid_session_advance(&input,&mut session,cx)).is_none());
 for _ in 0..100000{
  if session.terminal_is_empty(){break}
  if let Some(outcome)=funded(&mut caller,grant,|cx|state.close_owned_step(&mut session,cx)){assert!(outcome.receiving_refusal.is_none());outcome.value.unwrap();}
 }
 assert!(session.terminal_is_empty());
 for _ in 0..100000{
  drain(&mut caller,grant,&mut state,&mut closes);
  if state.terminal_is_empty(){break}
  if let OriginalJsonOutputClose::Producer(Some(outcome))=funded(&mut caller,grant,|cx|state.close_step(cx)){assert!(outcome.receiving_refusal.is_none());outcome.value.unwrap();}
 }
 assert!(closes.is_empty());assert!(state.terminal_is_empty());caller.retire(grant);
}

#[test]
fn typed_source_birth_requires_the_original_paid_session_and_bytes(){
 use std::cell::Cell;
 use semio_framework_pack_json::{JsonPaidGrammarReceiver,JsonReadSource,Value};
 struct Counted<'a>{bytes:&'a [u8],reads:Cell<usize>}
 impl JsonReadSource for Counted<'_>{
  fn byte_len(&self)->usize{self.bytes.len()}
  fn byte_at(&self,index:usize)->Option<u8>{self.reads.set(self.reads.get()+1);self.bytes.get(index).copied()}
 }
 let corpus:serde_json::Value=serde_json::from_str(include_str!("../🔣️.json")).unwrap();
 let wire=corpus["cases"].as_array().unwrap().iter().find(|row|row["accepted"]==true).unwrap()["wire"].as_str().unwrap();
 assert!(serde_json::from_str::<Projection>(wire).is_ok());
 let input=Counted{bytes:wire.as_bytes(),reads:Cell::new(0)};
 let grant=RetainedCloneGrant{maximum_items:1000000,maximum_copy_bytes:16777216,maximum_capacity_bytes:16777216,maximum_release_bytes:16777216,maximum_depth:64};
 let limits=JsonReadLimits{maximum_bytes:2048,maximum_allocation_bytes:grant.maximum_capacity_bytes,maximum_depth:16,maximum_items:10000};
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(944),Generation(1),grant,clock,100000000,1000000);
 caller.retain_dispatch().unwrap();
 let mut state=OriginalJsonOutputSource::<Projection>::new(OriginalNativeDecodePolicy{maximum_owned_bytes:grant.maximum_capacity_bytes},limits);
 let mut owner=ControlledRetirement::<JsonPaidGrammarReceiver<Value>>::empty();
 let (demand,work)=OriginalJsonOutputSource::<Projection>::paid_receiver_demand::<Value>().unwrap();
 let mut denied=grant;denied.maximum_copy_bytes=demand.copy_bytes-1;
 let mut closes=Vec::new();
 if let Some(outcome)=funded(&mut caller,denied,|cx|state.paid_receiver_step(&input,JsonMemberPolicy::Reject,limits,&mut owner,cx)){
  assert!(outcome.receiving_refusal.is_none());outcome.value.as_ref().unwrap();
  closes.push(ControlledRetirement::retain(outcome));drain(&mut caller,grant,&mut state,&mut closes);
 }
 assert!(owner.original().is_none());assert_eq!(input.reads.get(),0);
 for _ in 0..1000{
  if owner.original().is_some(){break}
  if let Some(outcome)=funded(&mut caller,grant,|cx|state.paid_receiver_step(&input,JsonMemberPolicy::Reject,limits,&mut owner,cx)){
   assert!(outcome.receiving_refusal.is_none());outcome.value.as_ref().unwrap();
   if owner.original().is_some(){assert_eq!(outcome.progress.copied_bytes,demand.copy_bytes);assert!(outcome.work>=work)}
   closes.push(ControlledRetirement::retain(outcome));drain(&mut caller,grant,&mut state,&mut closes);
  }
 }
 assert!(owner.original().is_some());assert_eq!(input.reads.get(),0);
 let mut session=ControlledRetirement::<semio_framework_pack_json::JsonPaidGrammarSession<Value>>::empty();
 let (session_demand,_)=OriginalJsonOutputSource::<Projection>::paid_session_demand::<Value>().unwrap();
 let mut short=grant;short.maximum_copy_bytes=session_demand.copy_bytes-1;
 if let Some(outcome)=funded(&mut caller,short,|cx|state.paid_session_step(&mut owner,&mut session,cx)){
  assert!(outcome.receiving_refusal.is_none());outcome.value.as_ref().unwrap();
  closes.push(ControlledRetirement::retain(outcome));drain(&mut caller,grant,&mut state,&mut closes);
 }
 assert!(owner.original().is_some());assert!(session.original().is_none());assert_eq!(input.reads.get(),0);
 for _ in 0..1000{
  if session.original().is_some(){break}
  if let Some(outcome)=funded(&mut caller,grant,|cx|state.paid_session_step(&mut owner,&mut session,cx)){
   assert!(outcome.receiving_refusal.is_none());outcome.value.as_ref().unwrap();
   closes.push(ControlledRetirement::retain(outcome));drain(&mut caller,grant,&mut state,&mut closes);
  }
 }
 assert!(owner.terminal_is_empty());assert!(session.original().is_some());
 for _ in 0..1000{
  if input.reads.get()>0{break}
  if let Some(outcome)=funded(&mut caller,grant,|cx|state.paid_session_advance(&input,&mut session,cx)){
   assert!(outcome.receiving_refusal.is_none());outcome.value.as_ref().unwrap();
   let mut close=ControlledRetirement::retain(outcome);
   for _ in 0..100000{
    if close.terminal_is_empty(){break}
    if let Some(settled)=funded(&mut caller,grant,|cx|state.close_owned_step(&mut close,cx)){assert!(settled.receiving_refusal.is_none());settled.value.unwrap();}
   }
   assert!(close.terminal_is_empty());
  }
 }
 assert!(input.reads.get()>0);
 for at in 0..100000 {
  if session.original().unwrap().phase()=="ready" {break}
  if let Some(outcome)=funded(&mut caller,grant,|cx|state.paid_session_advance(&input,&mut session,cx)){
   assert!(outcome.receiving_refusal.is_none());outcome.value.as_ref().unwrap();
   let mut close=ControlledRetirement::retain(outcome);
   for _ in 0..100000 {if close.terminal_is_empty(){break} if let Some(settled)=funded(&mut caller,grant,|cx|state.close_owned_step(&mut close,cx)){assert!(settled.receiving_refusal.is_none());settled.value.unwrap();}}
   assert!(close.terminal_is_empty());
  }
  assert!(at<99999);
 }
 let mut staged=OriginalJsonStagedSource::<Value>::empty();
 let other=Counted{bytes:wire.as_bytes(),reads:Cell::new(0)};
 let mut refused=false;
 for at in 0..1000 {
  if let Some(outcome)=funded(&mut caller,grant,|cx|state.paid_session_typed_source_step(&other,&mut session,&mut staged,cx)){
   assert!(outcome.receiving_refusal.is_none());assert!(outcome.value.is_err());closes.push(ControlledRetirement::retain(outcome));drain(&mut caller,grant,&mut state,&mut closes);refused=true;break
  }
  assert!(at<999);
 }
 assert!(refused);assert!(!staged.is_admitted());assert_eq!(session.original().unwrap().phase(),"ready");assert_eq!(other.reads.get(),0);
 let (demand,_)=OriginalJsonOutputSource::<Projection>::paid_session_typed_source_demand(session.original().unwrap()).unwrap().unwrap();
 let mut short=grant;short.maximum_copy_bytes=demand.copy_bytes-1;
 if let Some(outcome)=funded(&mut caller,short,|cx|state.paid_session_typed_source_step(&input,&mut session,&mut staged,cx)){
  assert!(outcome.receiving_refusal.is_none());outcome.value.as_ref().unwrap();closes.push(ControlledRetirement::retain(outcome));drain(&mut caller,grant,&mut state,&mut closes);
 }
 assert!(!staged.is_admitted());assert_eq!(session.original().unwrap().phase(),"ready");
 for at in 0..1000 {
  if staged.is_admitted(){break}
  if let Some(outcome)=funded(&mut caller,grant,|cx|state.paid_session_typed_source_step(&input,&mut session,&mut staged,cx)){
   assert!(outcome.receiving_refusal.is_none());outcome.value.as_ref().unwrap();closes.push(ControlledRetirement::retain(outcome));drain(&mut caller,grant,&mut state,&mut closes);
  }
  assert!(at<999);
 }
 assert_eq!(session.original().unwrap().phase(),"published");
 let expected:serde_json::Value=serde_json::from_str(wire).unwrap();
 let encoded=caller.turn(grant,|cx|{
  let(value,_)=cx.with_original_source_effect(grant,|_,effect|{
   staged.with_original(effect,|owner,_|semio_framework_pack_json::to_string(owner.original_authority().unwrap()))
  })?.expect("original Source value inspection");
  Ok(value?.expect("staged parsed value"))
 }).unwrap();
 assert_eq!(serde_json::from_str::<serde_json::Value>(&encoded).unwrap(),expected);
 let mut foreign=OriginalJobFixtureCaller::admit(OperationId(944),Generation(1),grant,clock,100000000,1000000);
 foreign.retain_dispatch().unwrap();
 let refused=foreign.turn(grant,|cx|{
  let(result,_)=cx.with_original_source_effect(grant,|_,effect|{
   staged.with_original(effect,|_,_| -> () { panic!("foreign Source read a staged value") })
  })?.expect("foreign original Source turn");
  Ok(result.is_err())
 }).unwrap();
 assert!(refused);
 assert!(foreign.turn(grant,|cx|state.close_staged_source_step(&mut staged,cx)).is_err());
 assert!(staged.is_admitted());
 foreign.retire(grant);
 caller.cancel().cancel_now();
 for _ in 0..100000 {if staged.terminal_is_empty(){break}if let Some(outcome)=funded(&mut caller,grant,|cx|state.close_staged_source_step(&mut staged,cx)){assert!(outcome.receiving_refusal.is_none());outcome.value.unwrap();}}
 assert!(staged.terminal_is_empty());
 for _ in 0..100000{
  if session.terminal_is_empty(){break}
  if let Some(outcome)=funded(&mut caller,grant,|cx|state.close_owned_step(&mut session,cx)){assert!(outcome.receiving_refusal.is_none());outcome.value.unwrap();}
 }
 assert!(session.terminal_is_empty());
 for _ in 0..100000{
  drain(&mut caller,grant,&mut state,&mut closes);
  if state.terminal_is_empty(){break}
  if let OriginalJsonOutputClose::Producer(Some(outcome))=funded(&mut caller,grant,|cx|state.close_step(cx)){assert!(outcome.receiving_refusal.is_none());outcome.value.unwrap();}
 }
 assert!(closes.is_empty());assert!(state.terminal_is_empty());caller.retire(grant);
}
