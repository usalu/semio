//! 🧪️ Actual inline scalar receipt bytes preserve failed effects and maximum-width original identities.
use super::*;

#[test]
fn close_output_retires_only_accepted_poll_causes_before_reentry() {
    use semio_framework_actor::ActorFailureCallKind::{AdmitActorInput, CloseActorOutput, Poll};
    let cases: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/poll-failure-retirement.json")).unwrap();
    let stock = RetainedCloneGrant {
        maximum_items: 65_536,
        maximum_copy_bytes: 16 * 1024 * 1024,
        maximum_capacity_bytes: 16 * 1024 * 1024,
        maximum_release_bytes: 16 * 1024 * 1024,
        maximum_depth: 64,
    };
    for (index, row) in cases.as_array().unwrap().iter().enumerate() {
        let kind = match row["kind"].as_str().unwrap() {
            "Poll" => Poll,
            "AdmitActorInput" => AdmitActorInput,
            _ => unreachable!(),
        };
        let accepted = row["accepted"].as_bool().unwrap();
        let failure_frame_released = row["frameReleased"].as_bool().unwrap();
        let operation = 9230 + index as u64;
        let mut input = RetainedTurnInput {
            operation, generation: 1, epoch: 1, grant: stock,
            work: semio_framework_actor::OriginalActorTurnWork {
                clock_binding: operation, absolute_deadline_us: u64::MAX, fuel: 1_000_000,
            },
        };
        let clock = || Some(1);
        let budget = |input: RetainedTurnInput| super::super::StepBudget::new(input.work.fuel, input.work.absolute_deadline_us, input.grant);
        let settle = |input: &mut RetainedTurnInput, spent, work| {
            let returned = input.return_original(spent, work).unwrap();
            input.epoch += 1;
            input.grant = returned.remaining;
            input.work.fuel = returned.remaining_fuel;
        };
        let mut entry = super::super::OriginalActorGuestEntry::new();
        for _ in 0..64 {
            if entry.context.is_ready() { break; }
            let call = entry.admit_step(input, budget(input), clock);
            assert!(call.result.is_ok());
            settle(&mut input, call.receipt_spent, call.work_units_spent);
        }
        assert!(entry.context.is_ready());
        entry.context.begin_pending_context(input).unwrap();
        let address = &entry as *const _ as usize;
        let cause = &*entry.value_fault as *const _ as usize;
        let mut debit = RetainedCloneProgress::default();
        let mut origin = None;
        let call = entry.context.dispatch_core_wire_step(input, budget(input), &mut debit, clock, true, |cx| {
            cx.admit_original_escrow_publisher()?;
            origin = Some(OriginalActorFailureOrigin::borrow(input, kind, address, cause, cx)?);
            Ok::<(), OriginalTurnFailure>(())
        });
        call.result.unwrap();
        settle(&mut input, call.receipt_spent, call.work_units_spent);
        *entry.value_fault = Some(ValueError::literal(ValueRefusalKind::InvalidValue, "retained test cause").into());
        entry.failure_origin = origin;
        if accepted {
            let reference = entry.failure_origin.unwrap().reference();
            for _ in 0..2 {
                let mut debit = RetainedCloneProgress::default();
                let call = entry.context.dispatch_core_wire_step(input, budget(input), &mut debit, clock, false, |cx| {
                    let mut body = OriginalHeaderFailureBody {
                        value_fault: entry.value_fault.as_ref(), cleanup_fault: None, origin: &mut entry.failure_origin,
                        cleanup_origin: &mut entry.cleanup_origin, input_identity: None, entry: address,
                        value_address: cause, cleanup_address: 0, value_publication: &mut entry.value_publication,
                    };
                    cx.with_original_retirement(|cx| body.acknowledge_publication_step(reference, cx))
                });
                call.result.unwrap();
                settle(&mut input, call.receipt_spent, call.work_units_spent);
            }
        }
        let requires_retirement = retires_poll_failure(CloseActorOutput, entry.failure_origin.map(|origin| origin.kind));
        let mut advance_close = !requires_retirement;
        let mode = HeaderMode::CloseOutput { failure_frame_released };
        if requires_retirement && mode.poll_frame_released() {
            for _ in 0..64 {
                let mut debit = RetainedCloneProgress::default();
                let call = entry.context.dispatch_core_wire_step(input, budget(input), &mut debit, clock, false, |cx| {
                    let before = cx.retained_progress();
                    let result = cx.with_original_retirement(|cx| close_accepted_failure_causes_step(address, &mut entry.value_fault, &mut entry.value_retirement, &mut entry.cleanup_fault, &mut entry.cleanup_fault_retirement, &mut entry.value_publication, &mut entry.failure_origin, &mut entry.cleanup_origin, None, cx));
                    if !accepted { assert_eq!(cx.retained_progress(), before); }
                    result
                });
                advance_close = call.result.unwrap();
                settle(&mut input, call.receipt_spent, call.work_units_spent);
                if !accepted || advance_close { break; }
            }
        }
        assert_eq!(Some(advance_close), row["advanceClose"].as_bool());
        assert_eq!(entry.failure_origin.is_none(), requires_retirement && accepted && failure_frame_released);
        assert_eq!(entry.value_fault.is_none(), requires_retirement && accepted && failure_frame_released);
        if let Some(origin) = entry.failure_origin.as_mut() { origin.accepted = true; }
        for _ in 0..1024 {
            if entry.terminal_is_empty() { break; }
            let call = entry.close_plugin_step(semio_framework_actor::OriginalJobBudget {
                input, retained_policy: input.grant, fuel: input.work.fuel,
                deadline_us: input.work.absolute_deadline_us, cancelled: true,
            });
            assert!(call.result.is_ok());
            settle(&mut input, call.receipt_spent, call.work_units_spent);
        }
        assert!(entry.terminal_is_empty());
    }
}

#[test]
fn fixed_receipt_prices_this_dispatch_against_its_resident_baseline() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/dispatch-receipt.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let read = |field: &str| case[field].as_u64().unwrap() as usize;
        let axis = read("axis");
        let progress = |amount| {
            let mut fields = [0; 4];
            fields[axis] = amount;
            RetainedCloneProgress {
                copied_items: fields[0],
                copied_bytes: fields[1],
                retained_capacity_bytes: fields[2],
                released_bytes: fields[3],
            }
        };
        let aggregate = dispatch_retained_progress(progress(read("baseline")), progress(read("observed")))
            .and_then(|receipt| receipt.checked_add(progress(read("completion"))))
            .and_then(|receipt| receipt.checked_add(progress(read("carry"))))
            .ok().map(|receipt| receipt.wire_fields()[axis].1 as u64);
        assert_eq!(aggregate, case["aggregate"].as_u64(), "{}", case["name"]);
        assert_eq!(aggregate.and_then(|amount| amount.checked_sub(read("redeemed") as u64)), case["fresh"].as_u64(), "{}", case["name"]);
    }
}

/// 🤝️ Attaches the failed call's origin to the retained admission fault and accepts it through the genuine acknowledgement steps.
pub(in super::super) fn accept_value_fault(entry:&mut super::super::OriginalActorGuestEntry,input:&mut RetainedTurnInput,kind:semio_framework_actor::ActorFailureCallKind,clock:fn()->Option<u64>){
    let budget=|input:RetainedTurnInput|super::super::StepBudget::new(input.work.fuel,input.work.absolute_deadline_us,input.grant);
    let settle=|input:&mut RetainedTurnInput,spent,work|{let returned=input.return_original(spent,work).unwrap();input.epoch+=1;input.grant=returned.remaining;input.work.fuel=returned.remaining_fuel};
    entry.context.begin_pending_context(*input).unwrap();
    let address=&*entry as *const _ as usize;
    let cause=&*entry.value_fault as *const _ as usize;
    let mut debit=RetainedCloneProgress::default();
    let mut origin=None;
    let call=entry.context.dispatch_core_wire_step(*input,budget(*input),&mut debit,clock,true,|cx|{
        cx.admit_original_escrow_publisher()?;
        origin=Some(OriginalActorFailureOrigin::borrow(*input,kind,address,cause,cx)?);
        Ok::<(),OriginalTurnFailure>(())
    });
    call.result.unwrap();
    settle(input,call.receipt_spent,call.work_units_spent);
    entry.failure_origin=origin;
    acknowledge_value_fault(entry,input,clock);
}

/// 🙆️ Accepts the retained admission fault through the genuine acknowledgement steps of the origin its own failed call captured.
pub(in super::super) fn acknowledge_value_fault(entry:&mut super::super::OriginalActorGuestEntry,input:&mut RetainedTurnInput,clock:fn()->Option<u64>){
    let budget=|input:RetainedTurnInput|super::super::StepBudget::new(input.work.fuel,input.work.absolute_deadline_us,input.grant);
    let settle=|input:&mut RetainedTurnInput,spent,work|{let returned=input.return_original(spent,work).unwrap();input.epoch+=1;input.grant=returned.remaining;input.work.fuel=returned.remaining_fuel};
    let address=&*entry as *const _ as usize;
    let cause=&*entry.value_fault as *const _ as usize;
    let reference=entry.failure_origin.unwrap().reference();
    for _ in 0..4096{
        if entry.failure_origin.is_some_and(|origin|origin.is_accepted()){break}
        let mut debit=RetainedCloneProgress::default();
        let call=entry.context.dispatch_core_wire_step(*input,budget(*input),&mut debit,clock,false,|cx|{
            let mut body=OriginalHeaderFailureBody{
                value_fault:entry.value_fault.as_ref(),cleanup_fault:None,origin:&mut entry.failure_origin,
                cleanup_origin:&mut entry.cleanup_origin,input_identity:None,entry:address,
                value_address:cause,cleanup_address:0,value_publication:&mut entry.value_publication,
            };
            cx.with_original_retirement(|cx|body.acknowledge_publication_step(reference,cx))
        });
        call.result.unwrap();
        settle(input,call.receipt_spent,call.work_units_spent);
    }
    assert!(entry.failure_origin.is_some_and(|origin|origin.is_accepted()),"the acknowledgement steps never accepted the retained fault: publication_empty={} grant={:?} fuel={}",entry.value_publication.terminal_is_empty(),input.grant,input.work.fuel);
}

#[test]
fn pending_and_semantic_yield_preserve_actual_core_wire_receipt() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/pending-settlement.json")).unwrap();
    let amount = |name: &str| fixture[name].as_u64().unwrap();
    let grant = RetainedCloneGrant { maximum_items: 65_536, maximum_copy_bytes: 16 * 1024 * 1024, maximum_capacity_bytes: 16 * 1024 * 1024, maximum_release_bytes: 16 * 1024 * 1024, maximum_depth: 64 };
    for (index, case) in fixture["cases"].as_array().unwrap().iter().enumerate() {
        let operation = 9520 + index as u64;
        let mut input = RetainedTurnInput { operation, generation: 1, epoch: 1, grant, work: semio_framework_actor::OriginalActorTurnWork { clock_binding: operation, absolute_deadline_us: u64::MAX, fuel: 1_000_000 } };
        let budget = |input: RetainedTurnInput| super::super::StepBudget::new(input.work.fuel, input.work.absolute_deadline_us, input.grant);
        let settle = |input: &mut RetainedTurnInput, spent, work| { let receipt = input.return_original(spent, work).unwrap(); input.epoch += 1; input.grant = receipt.remaining; input.work.fuel = receipt.remaining_fuel; };
        let clock: fn() -> Option<u64> = || Some(1);
        let mut entry = super::super::OriginalActorGuestEntry::new();
        for _ in 0..64 {
            if entry.context.is_ready() { break; }
            let call = entry.admit_step(input, budget(input), clock);
            assert!(call.result.is_ok());
            settle(&mut input, call.receipt_spent, call.work_units_spent);
        }
        assert!(entry.context.is_ready());
        let mut recipient = RetainedCloneProgress::default();
        let semantic = case.as_str().unwrap() == "semantic";
        let issued = input;
        let call = entry.context.dispatch_core_wire_step(issued, budget(issued), &mut recipient, clock, false, |cx| -> Result<Option<u64>, OriginalTurnFailure> {
            cx.consume_retained(RetainedCloneProgress { copied_items: amount("items") as usize, copied_bytes: amount("copyBytes") as usize, ..Default::default() })?;
            cx.consume_fuel(amount("work"));
            if semantic { Err(ValueError::literal(ValueRefusalKind::InvalidValue, "fixture semantic failure").into()) } else { Ok(None) }
        });
        assert!(if semantic { matches!(&call.result, Err(super::super::OriginalActorCallError::Semantic(_))) } else { matches!(&call.result, Ok(None)) }, "unexpected actor call: result={:?}, spent={:?}, work={}", call.result, call.receipt_spent, call.work_units_spent);
        assert_eq!(call.input, issued);
        assert_eq!(call.receipt_spent, recipient);
        assert!(call.receipt_spent.copied_items >= amount("items") as usize);
        assert!(call.receipt_spent.copied_bytes >= amount("copyBytes") as usize);
        assert!(call.work_units_spent >= amount("work"));
        if semantic { assert!(matches!(call.result, Err(super::super::OriginalActorCallError::Semantic(_)))); } else { assert!(matches!(call.result, Ok(None))); }
        settle(&mut input, call.receipt_spent, call.work_units_spent);
        for _ in 0..1024 {
            if entry.terminal_is_empty() { break; }
            let call = entry.close_plugin_step(semio_framework_actor::OriginalJobBudget { input, retained_policy: input.grant, fuel: input.work.fuel, deadline_us: input.work.absolute_deadline_us, cancelled: true });
            assert!(call.result.is_ok());
            settle(&mut input, call.receipt_spent, call.work_units_spent);
        }
        assert!(entry.terminal_is_empty());
    }
}

/// 🔁️ A first admission that failed and yielded mid-publication keeps its fault and origin; the same wire resumes it once, any other call stays refused.
#[test]
fn a_retried_admission_after_a_yielded_failed_first_attempt_resumes_its_origin() {
    use semio_framework_actor::ActorFailureCallKind::AdmitActorInput;
    let stock = RetainedCloneGrant { maximum_items: 65_536, maximum_copy_bytes: 16 * 1024 * 1024, maximum_capacity_bytes: 16 * 1024 * 1024, maximum_release_bytes: 16 * 1024 * 1024, maximum_depth: 64 };
    let operation = 9300;
    let origin_input = RetainedTurnInput { operation, generation: 1, epoch: 1, grant: stock, work: semio_framework_actor::OriginalActorTurnWork { clock_binding: operation, absolute_deadline_us: u64::MAX, fuel: 1_000_000 } };
    let clock = || Some(1);
    let budget = |input: RetainedTurnInput, fuel: u64| super::super::StepBudget::new(fuel, input.work.absolute_deadline_us, input.grant);
    let wire = [7u8; 16];
    let pointer = wire.as_ptr() as usize;
    let fail = |_: &mut StepContext<'_>| Err::<OriginalActorFixedKind, OriginalTurnFailure>(ValueError::literal(ValueRefusalKind::InvalidValue, "first attempt fails").into());
    let mut entry = super::super::OriginalActorGuestEntry::new();
    let mut input = origin_input;
    let settle = |input: &mut RetainedTurnInput, spent, work| {
        let receipt = input.return_original(spent, work).unwrap();
        input.epoch += 1;
        input.grant = receipt.remaining;
        input.work.fuel = receipt.remaining_fuel;
    };
    for _ in 0..64 {
        if entry.context.is_ready() { break; }
        let call = entry.admit_step(input, budget(input, input.work.fuel), clock);
        assert!(call.result.is_ok());
        settle(&mut input, call.receipt_spent, call.work_units_spent);
    }
    assert!(entry.context.is_ready());
    let mut debit = RetainedCloneProgress::default();
    let policy = entry.context.dispatch_step(input, budget(input, input.work.fuel), &mut debit, clock, |cx| {
        cx.select_original_return_acknowledgement(true)?;
        Ok::<(),OriginalTurnFailure>(())
    });
    policy.result.unwrap();
    settle(&mut input, policy.receipt_spent, policy.work_units_spent);
    INTERRUPT.set(true);
    CAPSULE.set(Some(0));
    let first = entry.dispatch_actor_input_header_step(&wire, false, input, budget(input, input.work.fuel), clock, |_| Ok(None), fail);
    assert!(matches!(first, Ok(None)), "{first:?}");
    assert!(!INTERRUPT.get());
    let (progress, work) = DEBIT.take().unwrap();
    settle(&mut input, progress, work);
    assert!(entry.resumes_failed_admission(AdmitActorInput, input, Some((pointer, 16))));
    let origin = entry.failure_origin.unwrap().reference();
    assert!(!entry.resumes_failed_admission(AdmitActorInput, input, Some((pointer + 1, 16))));
    assert!(!entry.resumes_failed_admission(AdmitActorInput, input, None));
    let other = RetainedTurnInput { operation: operation + 1, ..input };
    assert!(!entry.resumes_failed_admission(AdmitActorInput, other, Some((pointer, 16))));
    assert!(entry.dispatch_actor_input_header_step(&[9u8; 16], false, input, budget(input, input.work.fuel), clock, |_| Ok(None), fail).is_err());
    let retried = entry.dispatch_actor_input_header_step(&wire, false, input, budget(input, input.work.fuel), clock, |_| Ok(None), |_| panic!("a resumed failure never re-runs its producer"));
    let capsule = CAPSULE.take().unwrap();
    assert_ne!(capsule, 0, "retry must reach the original escrow writer");
    if u32::try_from(capsule).is_ok() {
        let word = retried.unwrap().expect("the retry completes its failure header");
        assert_eq!(word >> 32, 144);
        assert!(entry.source_header.owns_pointer(word as u32 as usize));
    } else {
        assert_eq!(retried.unwrap(), None, "native addresses outside guest memory must be refused");
        assert!(entry.source_header.cell.loan().is_none());
    }
    assert!(entry.dispatch_actor_input_header_step(&wire, false, input, budget(input, input.work.fuel), clock, |_| Ok(None), fail).is_err());
    assert_eq!(entry.failure_origin.unwrap().reference(), origin);
    assert!(entry.value_fault.is_some());
    let (progress, work) = DEBIT.take().unwrap();
    settle(&mut input, progress, work);

    for _ in 0..1024 {
        if !entry.source_header_is_held() { break; }
        let call = entry.close_source_header_step(input, budget(input, input.work.fuel));
        assert!(call.result.is_ok(), "{:?}, cause {:?}, epoch {}, prepared {}, prior {:?}", call.result.err(),entry.close_fault.as_ref().map(|e|e.primary.message()),input.epoch,entry.source_header.prepared,entry.cleanup_fault.as_ref().map(|e|e.primary.message()));
        settle(&mut input, call.receipt_spent, call.work_units_spent);
    }
    assert!(!entry.source_header_is_held());
    acknowledge_value_fault(&mut entry, &mut input, clock);
    let mut debit = RetainedCloneProgress::default();
    let call = entry.context.dispatch_core_wire_step(input, budget(input, input.work.fuel), &mut debit, clock, false, |cx| {
        let (p,n,binding) = entry.pending_input.as_ref().unwrap();
        assert_eq!((*p,*n),(pointer,wire.len()));
        assert!(binding.matches(cx));
        cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of_val(&entry.pending_input),..Default::default()})?;
        cx.consume_fuel(1);
        entry.pending_input = None;
        Ok::<(),OriginalTurnFailure>(())
    });
    call.result.unwrap();
    settle(&mut input, call.receipt_spent, call.work_units_spent);
    for _ in 0..1024 {
        if entry.terminal_is_empty() { break; }
        let call = entry.close_plugin_step(semio_framework_actor::OriginalJobBudget { input, retained_policy: input.grant, fuel: input.work.fuel, deadline_us: input.work.absolute_deadline_us, cancelled: true });
        assert!(call.result.is_ok(), "{:?}, cause {:?}, epoch {}, prepared {}, prior {:?}", call.result.err(),entry.close_fault.as_ref().map(|e|e.primary.message()),input.epoch,entry.source_header.prepared,entry.cleanup_fault.as_ref().map(|e|e.primary.message()));
        settle(&mut input, call.receipt_spent, call.work_units_spent);
    }
    assert!(entry.terminal_is_empty(),"input {input:?} context {} native {} failure {} origin {} ledger {} source {}",entry.context.terminal_is_empty(),entry.context.native_sources_pending(),entry.value_fault.is_some(),entry.failure_origin.is_some(),entry.value_retirement.is_some(),entry.source_header_is_held());
}

thread_local! {
    pub(super) static INTERRUPT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    pub(super) static DEBIT: std::cell::Cell<Option<(RetainedCloneProgress,u64)>> = const { std::cell::Cell::new(None) };
    pub(super) static CAPSULE: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
}

thread_local!{pub(super) static GUEST_HANDLES:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}

#[path="🔁️succession/🦀️.rs"]
mod succession;
