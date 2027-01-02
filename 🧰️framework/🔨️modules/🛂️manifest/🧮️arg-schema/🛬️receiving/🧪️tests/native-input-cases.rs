//! 🧪️ Paid descriptor receiving agrees with the neutral corpus and keeps cancellation and denied frontiers allocation-free.
use super::*;
use semio_framework_value::{DslValue, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneStep, RetainedWorkOutcome};
use semio_framework_value::retained_clone::RetainedCloneSource;
use semio_framework_value::retirement::RetireOwned;
use semio_framework_value::OriginalRetirementControl;
use semio_framework_value_native_decoding_loan::NativeDecodeWithRetirement;
use semio_framework_value_native_owned::native_decoding::owned::tree::NativeReceiveSlot;
#[path = "../../../../🌱️value/🧪️testing/📥️admission/receiver-driver.rs"]
mod receiver_driver;
fn corpus()->&'static str{semio_framework_test_fixtures::repo_text!("🧰️framework/🔨️modules/🛂️manifest/🧪️tests/🧫️fixtures/🧫️mutation-inputs/🔣️.json")}


struct Fixture { bank: semio_framework_value_testing_admission::EffectBank }
impl Fixture {
    fn stock() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 2_000_000, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 28, maximum_release_bytes: 1 << 28, maximum_depth: 4096 } }
    fn new() -> Self { Self { bank: test_bank() } }
}
thread_local! { static SOURCE_CALLER: std::cell::RefCell<Option<Fixture>> = const { std::cell::RefCell::new(None) }; }
fn grant() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 4096 } }
fn test_bank()->semio_framework_value_testing_admission::EffectBank { semio_framework_value_testing_admission::EffectBank::new(semio_framework_value_testing_admission::Wallet::new(Fixture::stock(),u64::MAX)) }
fn observed_native(slot:&mut NativeReceiveSlot<DslValue,Vec<ActionArgDef>>,source:&RetainedCloneSource<DslValue>,issued:RetainedCloneGrant)->RetainedWorkOutcome<RetainedCloneStep,semio_framework_value_native_owned::native_decoding::NativeReceivingFailure> {
    SOURCE_CALLER.with(|owner| {
        let mut owner=owner.borrow_mut(); let fixture=owner.as_mut().unwrap();
        semio_framework_value_testing_admission::session_open(&fixture.bank);
        let (mut work,mut allocated,mut released)=(0u128,0usize,0usize);
        for _ in 0..4096 {
            let (poll,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||
                semio_framework_value_testing_admission::session_nested(&fixture.bank,issued,|control,witness|slot.advance(source.borrow(),control,witness,4096,1 << 20,issued)));
            allocated=allocated.checked_add(heap.requested_bytes).unwrap(); released=released.checked_add(heap.released_bytes).unwrap();
            work=work.checked_add(poll.work()).unwrap();
            if let semio_framework_value::RetainedWorkPoll::Complete(turn)=poll {
                let receipt=match &turn.result { Ok(step)=>step.progress(),Err(error)=>error.retained_progress() };
                fixture.bank.post(receipt,issued,(allocated,released));
                return RetainedWorkOutcome { result:turn.result, work };
            }
        }
        panic!("native descriptor receiving did not settle");
    })
}
fn take_native(slot:&mut NativeReceiveSlot<DslValue,Vec<ActionArgDef>>)->Vec<ActionArgDef> {
    SOURCE_CALLER.with(|owner| {
        let mut owner=owner.borrow_mut(); let fixture=owner.as_mut().unwrap();
        semio_framework_value_testing_admission::session_open(&fixture.bank);
        let mut output=None; let (mut allocated,mut released)=(0usize,0usize);
        for _ in 0..4096 {
            let ((poll,_),heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||
                semio_framework_value_testing_admission::session_run(&mut fixture.bank,grant(),1 << 20,|effect|slot.take(&mut output,effect)));
            allocated=allocated.checked_add(heap.requested_bytes).unwrap(); released=released.checked_add(heap.released_bytes).unwrap();
            if let semio_framework_value::RetainedWorkPoll::Complete(turn)=poll {
                let receipt=match &turn.result { Ok(step)=>step.progress(),Err(error)=>error.retained_progress() };
                fixture.bank.post(receipt,grant(),(allocated,released));
                turn.result.expect("paid descriptor publication");
                allocated=0; released=0;
                if output.is_some() { return output.take().unwrap(); }
            }
        }
        panic!("native descriptor output did not transfer");
    })
}
fn finish() {
    SOURCE_CALLER.with(|owner| { let fixture=owner.borrow_mut().take().unwrap(); assert!(fixture.bank.is_idle()); });
}
fn capture(value: DslValue) -> semio_framework_value_testing_admission::FixtureSource<DslValue> {
    SOURCE_CALLER.with(|owner| { assert!(owner.borrow().is_none()); *owner.borrow_mut()=Some(Fixture::new()); });
    semio_framework_value_testing_admission::FixtureSource::from_owner(value)
}
fn close_fixture_source(mut source: semio_framework_value_testing_admission::FixtureSource<DslValue>) {
    for _ in 0..2_000_000 {
        if source.terminal_is_empty() { return; }
        source.close_once().expect("original descriptor source retirement");
    }
    panic!("original descriptor source did not retire");
}
type DescriptorSlot = NativeReceiveSlot<DslValue,Vec<ActionArgDef>>;
struct SlotClose;
impl semio_framework_value_testing_admission::OriginalEffectProducer for SlotClose {
    type Output=RetainedCloneStep;
    type Failure=semio_framework_value::OriginalRetirementFailure;
    type Context<'a,'b>=(&'a mut DescriptorSlot,bool,Option<&'a mut semio_framework_value::OriginalRetirementCloseLoan<'b>>) where 'b:'a;
    fn validate_context<'a,'b>(&self,_:&Self::Context<'a,'b>)->Result<(),ValueError> where 'b:'a {Ok(())}
    fn source_turn<'a,'b>(&self,_:&Self::Context<'a,'b>)->Option<semio_framework_value_testing_admission::OriginalSourceTurnIdentity> where 'b:'a {None}
    fn receive<'r,'a,'b>(&mut self,c:&mut Self::Context<'a,'b>,effect:&mut RetainedAllocationEffect<'_>,reply:semio_framework_value_testing_admission::OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<semio_framework_value_testing_admission::OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError> where 'b:'a {
        if c.1 { return c.0.begin_close_into(effect,reply); }
        match c.2.as_deref_mut(){Some(loan)=>c.0.close_original_into(loan,4096,effect,reply),None=>c.0.close_into(4096,effect,reply)}
    }
    fn recover<'r,'a,'b>(&mut self,c:&mut Self::Context<'a,'b>,effect:&mut RetainedAllocationEffect<'_>,reply:semio_framework_value_testing_admission::OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<semio_framework_value_testing_admission::OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError> where 'b:'a {
        if c.1 { return c.0.recover_begin_close_into(effect,reply); }
        match c.2.as_deref_mut(){Some(loan)=>c.0.recover_close_original_into(loan,4096,effect,reply),None=>c.0.recover_close_into(4096,effect,reply)}
    }
}
struct SlotCloseAck;
impl semio_framework_value_testing_admission::OriginalEffectProducer for SlotCloseAck {
    type Output=RetainedCloneStep;
    type Failure=ValueError;
    type Context<'a,'b>=(&'a mut semio_framework_value_native_owned::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>,&'a mut Option<RetainedCloneStep>) where 'b:'a;
    fn validate_context<'a,'b>(&self,_:&Self::Context<'a,'b>)->Result<(),ValueError> where 'b:'a {Ok(())}
    fn source_turn<'a,'b>(&self,_:&Self::Context<'a,'b>)->Option<semio_framework_value_testing_admission::OriginalSourceTurnIdentity> where 'b:'a {None}
    fn receive<'r,'a,'b>(&mut self,c:&mut Self::Context<'a,'b>,effect:&mut RetainedAllocationEffect<'_>,reply:semio_framework_value_testing_admission::OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<semio_framework_value_testing_admission::OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError> where 'b:'a {c.0.acknowledge_resident_success_into(c.1,effect,reply)}
    fn recover<'r,'a,'b>(&mut self,c:&mut Self::Context<'a,'b>,effect:&mut RetainedAllocationEffect<'_>,reply:semio_framework_value_testing_admission::OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<semio_framework_value_testing_admission::OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError> where 'b:'a {c.0.acknowledge_resident_success_into(c.1,effect,reply)}
}
fn close_slot(slot:&mut DescriptorSlot) {
    use semio_framework_value_native_owned::native_decoding::{NativeReceivingEffect,NativeReceivingEffectPoll,NativeReceivingEffectState,OriginalEffectAuthority};
    use semio_framework_value::RetainedWorkPoll;
    SOURCE_CALLER.with(|owner| {
        let mut owner=owner.borrow_mut();let fixture=owner.as_mut().unwrap();let bank=&mut fixture.bank;
        semio_framework_value_testing_admission::session_open(bank);
        let mut frame=NativeReceivingEffect::<semio_framework_value::OriginalRetirementFailure>::default();
        let mut authority=OriginalEffectAuthority::new(SlotClose);
        let (mut birth_allocated,mut birth_released)=(0usize,0usize);
        for _ in 0..2_000_000 {
            if slot.terminal_is_empty(){assert!(authority.into_producer().is_ok());return}
            if slot.requires_original_birth(){
                let (poll,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||semio_framework_value_testing_admission::session_nested(bank,grant(),|control,_|control.with_retirement(grant(),|funding|funding.with_original_close(|loan|Ok::<_,ValueError>(slot.close_original_birth_step(loan,grant())))).unwrap()));
                birth_allocated+=heap.requested_bytes;birth_released+=heap.released_bytes;
                if let RetainedWorkPoll::Complete(turn)=poll{let receipt=match &turn.result{Ok(step)=>step.progress(),Err(error)=>error.retained_progress()};bank.post(receipt,grant(),(birth_allocated,birth_released));turn.result.expect("slot retirement birth");birth_allocated=0;birth_released=0;}
                continue;
            }
            let starting=!slot.is_closing();
            let demand=if starting{slot.begin_close_demand().unwrap()}else{slot.close_demands(4096).unwrap()};
            let work=if starting{slot.begin_close_work_demand().unwrap()}else{slot.close_work_demand(4096).unwrap()};
            let original=!starting&&slot.requires_original_control();
            let (mut allocated,mut released)=(0usize,0usize);
            let mut ready=false;
            for _ in 0..4096 {
                let (poll,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||semio_framework_value_testing_admission::session_nested(bank,grant(),|control,_|{
                    let before=control.actual_work();
                    let result=if original {
                        control.receive_original_effect_retained_with(demand,work.max(1),&mut frame,&mut authority,|control,effect,owner,action|control.with_retirement(grant(),|funding|funding.with_original_close(|loan|owner.drive(&mut (&mut *slot,false,Some(loan)),effect,action))))
                    } else {
                        control.receive_original_effect_retained(demand,work.max(1),&mut frame,&mut authority,&mut (&mut *slot,starting,None))
                    };
                    RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:control.actual_work()-before})
                }));
                allocated+=heap.requested_bytes;released+=heap.released_bytes;
                let RetainedWorkPoll::Complete(turn)=poll else{continue};
                if matches!(turn.result.expect("slot close drive"),NativeReceivingEffectState::Ready{..}){ready=true;break}
            }
            assert!(ready,"recorded slot close did not settle");
            let mut ack=NativeReceivingEffect::<ValueError>::default();let mut ack_owner=OriginalEffectAuthority::new(SlotCloseAck);let mut output=None;
            let ack_demand=frame.resident_success_ack_demand().unwrap_or_else(|error| panic!("slot close not resident success: {error:?}, phase={:?}, transfer_ready={}, child_work={:?}, child_failure={:?}, work_unreported={}", frame.phase(), frame.transfer_ready(), frame.child_work(), frame.child_failure(), frame.child_work_unreported()));
            let (mut ack_allocated,mut ack_released)=(0usize,0usize);
            let mut acknowledged=false;
            for _ in 0..4096 {
                let (poll,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||semio_framework_value_testing_admission::session_nested(bank,grant(),|control,_|{
                    let before=control.actual_work();
                    let result=control.receive_original_effect(ack_demand,1,&mut ack,&mut ack_owner,|_,effect,owner,action|owner.drive(&mut (&mut frame,&mut output),effect,action));
                    RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:control.actual_work()-before})
                }));
                ack_allocated+=heap.requested_bytes;ack_released+=heap.released_bytes;
                let RetainedWorkPoll::Complete(turn)=poll else{continue};
                if let NativeReceivingEffectPoll::Complete(turn)=turn.result.expect("slot close acknowledgement") {
                    let receipt=match &turn.result{Ok(step)=>step.progress(),Err(error)=>error.retained_progress()};
                    bank.post(receipt,grant(),(ack_allocated,ack_released));turn.result.expect("paid slot acknowledgement");acknowledged=true;break;
                }
            }
            assert!(acknowledged&&ack_owner.into_producer().is_ok(),"slot close acknowledgement did not settle");
            bank.post(output.expect("resident slot close result").progress(),grant(),(allocated,released));
        }
        panic!("descriptor receiver did not retire");
    });
}
fn normalized(mut value: serde_json::Value) -> serde_json::Value {
    match &mut value {
        serde_json::Value::Array(values) => for value in values { *value = normalized(value.take()); },
        serde_json::Value::Object(fields) => for value in fields.values_mut() { *value = normalized(value.take()); },
        serde_json::Value::Number(number) => if let Some(value) = number.as_f64().filter(|value| value.fract() == 0.0 && value.abs() <= 9_007_199_254_740_991.0) { *number = serde_json::Number::from(value as i64); },
        _ => {},
    }
    value
}
#[test]
fn actual_paid_input_receiving_matches_all_neutral_ready_cases() {
    let corpus: serde_json::Value = serde_json::from_str(corpus()).unwrap();
    let mut count = 0;
    for case in corpus["cases"].as_array().unwrap() {
        let Some(expected) = case.get("expectedInputs") else { continue };
        count += 1;
        let source = capture(DslValue::from(expected));
        let original = source.borrow().get() as *const DslValue;
        let mut slot = NativeReceiveSlot::<DslValue, Vec<ActionArgDef>>::default();
        let mut idle = 0usize;
        for step in 0usize..2_000_000 {
            if slot.ready() { break; }
            let (demand, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| slot.demands(source.borrow(), 4096, 1 << 20));
            let demand = demand.unwrap(); assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));
            if step < 16 || step.is_power_of_two() || demand.capacity_bytes > 0 || demand.release_bytes > 0 {
                for axis in 0..5 {
                    let mut denied = grant();
                    match axis { 0 => denied.maximum_items = 0, 1 if demand.copy_bytes > 0 => denied.maximum_copy_bytes = demand.copy_bytes - 1, 2 if demand.capacity_bytes > 0 => denied.maximum_capacity_bytes = demand.capacity_bytes - 1, 3 if demand.release_bytes > 0 => denied.maximum_release_bytes = demand.release_bytes - 1, 4 if demand.depth > 0 => denied.maximum_depth = demand.depth - 1, _ => continue }
                    let turn = observed_native(&mut slot,&source,denied);
                    assert_eq!(turn.work, 0); assert_eq!(turn.result.unwrap().progress(), Default::default());
                    assert_eq!(slot.demands(source.borrow(), 4096, 1 << 20).unwrap(), demand);
                    assert_eq!(source.borrow().get() as *const DslValue, original);
                }
            }
            let turn = observed_native(&mut slot,&source,grant());
            let progress = match &turn.result { Ok(value) => value.progress(), Err(_) => Default::default() };
            idle = if turn.result.is_ok() && turn.work == 0 && progress == Default::default() { idle + 1 } else { 0 };
            assert!(idle < 16, "{} native descriptor stalled at step {step}: demand={:?}, work_demand={:?}, pending={}, grant={:?}", case["name"], slot.demands(source.borrow(),4096,1 << 20), slot.advance_work_demand(source.borrow(),4096), slot.advance_pending(), grant());
            if let Err(error) = turn.result { close_slot(&mut slot); close_fixture_source(source); panic!("{} native descriptor refusal: {error:?}", case["name"]); }
            assert!(step < 1_999_999);
        }
        assert!(slot.ready());
        let actual = take_native(&mut slot);
        close_slot(&mut slot);
        assert_eq!(normalized(serde_json::to_value(&actual).unwrap()), normalized(expected.clone()), "{}", case["name"]);
        receiver_driver::retire(actual, &mut receiver_driver::bank()); close_fixture_source(source); finish();
    }
    assert!(count >= 18);
}
#[test]
fn cancelling_native_input_receiving_closes_every_selected_prefix_without_losing_the_original() {
    let corpus: serde_json::Value = serde_json::from_str(corpus()).unwrap();
    let expected = corpus["cases"].as_array().unwrap().iter().filter_map(|case| case.get("expectedInputs")).max_by_key(|value| value.to_string().len()).unwrap();
    for cut in [0, 1, 2, 4, 8, 16, 32, 64, 128, 256] {
        let source = capture(DslValue::from(expected));
        let original = source.borrow().get() as *const DslValue;
        let mut slot = NativeReceiveSlot::<DslValue, Vec<ActionArgDef>>::default();
        for _ in 0..cut {
            if slot.ready() { break; }
            observed_native(&mut slot,&source,grant()).result.unwrap();
        }
        assert_eq!(source.borrow().get() as *const DslValue, original);
        close_slot(&mut slot); close_fixture_source(source); finish();
    }
}

#[derive(semio_framework_value::RetireOwned)]
struct SharedDescriptor<T:RetireOwned+Sync+'static>(semio_framework_value::shared_issuance::SealedShared<T>);
impl<T:RetireOwned+Sync+'static> semio_framework_value::retained_clone::OriginalSourceProjection<T> for SharedDescriptor<T> {
    fn projection_work_demand(&self)->Result<u64,ValueError>{Ok(1)}
    fn project_source<'reply,'source>(&'source self,effect:&mut RetainedAllocationEffect<'_>,reply:semio_framework_value::retained_clone::OriginalProjectionReply<'reply,'source,T>)->Result<semio_framework_value_testing_admission::OriginalEffectReplyComplete<'reply,std::ptr::NonNull<T>,ValueError>,ValueError>{
        if !effect.performed(1)? { return Ok(reply.complete(Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"descriptor fixture projection")))); }
        Ok(reply.complete(Ok(self.0.get())))
    }
    fn recover_source_projection<'reply,'source>(&'source self,_:&mut RetainedAllocationEffect<'_>,reply:semio_framework_value::retained_clone::OriginalProjectionReply<'reply,'source,T>)->Result<semio_framework_value_testing_admission::OriginalEffectReplyComplete<'reply,std::ptr::NonNull<T>,ValueError>,ValueError>{Ok(reply.pending())}
}

fn static_paid_source<T>(text:&str,expected:&serde_json::Value)
where T:NativeReceive<DslValue>+Sync+serde::Serialize+'static{
    use semio_framework_pack_json::JsonReadLimits;
    use semio_framework_pack_json_native_input::JsonNativeInputCursor;
    let pointer=text.as_ptr();
    let mut bank=test_bank();
    semio_framework_value_testing_admission::session_open(&bank);
    let (admission,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||
        semio_framework_value_testing_admission::session_step(&bank,grant(),1,|control,effect|{
            assert!(effect.performed(1).unwrap());
            JsonNativeInputCursor::<semio_framework_value::shared_issuance::SealedShared<T>>::admit(text,JsonReadLimits{maximum_bytes:text.len() as u64,maximum_allocation_bytes:1<<20,maximum_depth:4096,maximum_items:2_000_000},control,grant())
        }));
    let (mut cursor,receipt)=admission.expect("constructor work").unwrap().expect("funded constructor");
    bank.debit_work(1);bank.post(receipt,grant(),(heap.requested_bytes,heap.released_bytes));
    let mut idle = 0usize;
    for step in 0..2_000_000 {
        if cursor.ready(){break}
        let (mut allocated,mut released,mut settled)=(0usize,0usize,false);
        for _ in 0..4096 {
            let (poll,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||semio_framework_value_testing_admission::session_nested(&bank,grant(),|control,witness|cursor.advance(control,witness,4096,1 << 20,grant())));
            allocated+=heap.requested_bytes;released+=heap.released_bytes;
            if let semio_framework_value::RetainedWorkPoll::Complete(turn)=poll {
                let receipt=match &turn.result{Ok(step)=>step.progress(),Err(error)=>error.retained_progress()};
                idle = if turn.result.is_ok() && turn.work == 0 && receipt == Default::default() { idle + 1 } else { 0 };
                assert!(idle < 16, "native JSON stalled at step {step}: demand={:?}, recovery={:?}, completed={}, grant={:?}", cursor.demands(4096,1 << 20), cursor.local_recovery_state(), cursor.output_completed(), grant());
                bank.post(receipt,grant(),(allocated,released));turn.result.expect("paid JSON receiving");settled=true;break;
            }
        }
        assert!(settled,"JSON receiving did not settle");
        assert_eq!(cursor.source().as_ptr(),pointer);assert!(step<1_999_999);
    }
    let mut output=None;
    for _ in 0..4096 {
        let (turn,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||semio_framework_value_testing_admission::session_step(&bank,grant(),1 << 20,|control,effect|cursor.take(control,&mut output,effect)));
        let turn=turn.expect("JSON output work");let receipt=match &turn.result{Ok(step)=>step.progress(),Err(error)=>error.retained_progress()};
        bank.debit_work(turn.work);bank.post(receipt,grant(),(heap.requested_bytes,heap.released_bytes));turn.result.expect("paid JSON output");
        if output.is_some(){break}
    }
    let (mut allocated,mut released)=(0usize,0usize);
    for step in 0..2_000_000 {
        if cursor.terminal_is_empty(){break}
        let (poll,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||semio_framework_value_testing_admission::session_step(&bank,grant(),1 << 20,|control,effect|control.with_retirement(grant(),|retirement|Ok::<_,ValueError>(cursor.close_step(retirement,effect)))));
        let poll=poll.expect("JSON retirement work").expect("original JSON retirement");
        allocated=allocated.checked_add(heap.requested_bytes).unwrap();released=released.checked_add(heap.released_bytes).unwrap();
        bank.debit_work(poll.work());
        if let semio_framework_value::RetainedWorkPoll::Complete(turn)=poll {
            let receipt=match &turn.result{Ok(step)=>step.progress(),Err(error)=>error.retained_progress()};
            bank.post(receipt,grant(),(allocated,released));turn.result.expect("paid JSON retirement");allocated=0;released=0;
        }
        assert!(step<1_999_999);
    }
    let output=output.unwrap();
    assert_eq!(normalized(serde_json::to_value(output.get()).unwrap()),normalized(expected.clone()));
    let pointer=output.get() as *const T;
    let source=match semio_framework_value_testing_admission::admit_projected::<T,_,_>(&mut bank,SharedDescriptor(output),(),grant()).result{Ok((source,_))=>source,Err(_)=>panic!("projected source admission")};
    assert_eq!(source.borrow().get() as *const T,pointer);
    receiver_driver::retire(source,&mut bank);
}

#[test]
fn static_json_descriptor_inputs_have_a_paid_native_source_lifecycle(){
 let corpus:serde_json::Value=serde_json::from_str(corpus()).unwrap();
 let expected=corpus["cases"].as_array().unwrap().iter().filter_map(|case|case.get("expectedInputs")).max_by_key(|value|value.to_string().len()).unwrap();
 static_paid_source::<Vec<ActionArgDef>>(&expected.to_string(),expected);
}
#[test]
fn static_json_shape_seeds_have_a_paid_native_source_lifecycle(){
 let corpus:serde_json::Value=serde_json::from_str(corpus()).unwrap();
 let original=corpus["cases"].as_array().unwrap().iter().filter_map(|case|case.get("expectedInputs")).max_by_key(|value|value.to_string().len()).unwrap();
 let inputs:Vec<ActionArgDef>=serde_json::from_value(original.clone()).unwrap();
 let seeds=crate::action_arg_shape_seeds(&inputs);let expected=serde_json::to_value(&seeds).unwrap();
 let text=semio_framework_pack_json::to_json_string(&seeds.to_value());
 static_paid_source::<Vec<crate::ActionArgShapeSeed>>(&text,&expected);
}

#[test]
fn static_json_singleton_seed_arrays_have_a_paid_original_native_source_lifecycle(){
 let laws:serde_json::Value=serde_json::from_str(semio_framework_test_fixtures::repo_text!("🧰️framework/🔨️modules/🛂️manifest/🧮️arg-schema/🌱️shape-seeds/singleton-cases.json")).unwrap();
 for row in laws["cases"].as_array().unwrap().iter().filter(|row|!row["singleton"].is_null()){
  let schema:crate::ArgSchema=serde_json::from_value(row["schema"].clone()).unwrap();
  let mut input=ActionArgDef::with_schema("/items",crate::LocalizedLabel::native("Items","Einträge"),schema);input.default=row.get("default").map(|value|serde_json::from_value(value.clone()).unwrap());
  let seeds=crate::action_arg_shape_seeds(&[input]);let expected=serde_json::to_value(&seeds).unwrap();assert_eq!(expected[0]["singleton"],row["singleton"]);
  let text=semio_framework_pack_json::to_json_string(&seeds.to_value());static_paid_source::<Vec<crate::ActionArgShapeSeed>>(&text,&expected);
 }
}
