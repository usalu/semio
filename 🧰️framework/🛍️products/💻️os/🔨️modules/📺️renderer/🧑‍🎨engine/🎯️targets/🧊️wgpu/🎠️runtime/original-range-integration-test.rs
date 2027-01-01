//! 🧪️ Uses a real shard-issued range and a separately paid renderer fixture Source.
use super::*;
use semio_framework_job::{default_now_us, receive_original_retained_work, Generation, OperationId, OriginalJobFixtureCaller, OriginalTurnFailure};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneStep, RetainedWorkOutcome};
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_plugin_host::shard::executor::NativeRangeTestFixture;

const GRANT: RetainedCloneGrant = RetainedCloneGrant {
    maximum_items: 4096, maximum_copy_bytes: 4 << 20, maximum_capacity_bytes: 4 << 20,
    maximum_release_bytes: 4 << 20, maximum_depth: 64,
};

fn renderer_source(id: u64) -> OriginalJobFixtureCaller {
    let mut source = OriginalJobFixtureCaller::admit(OperationId(id), Generation(1), GRANT, default_now_us, u64::MAX, 10_000_000);
    source.retain_dispatch().unwrap();
    source
}

fn pay(
    source: &mut OriginalJobFixtureCaller, grant: RetainedCloneGrant,
    step: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError>,
) -> Result<RetainedCloneProgress, OriginalTurnFailure> {
    source.bare_turn(grant, |cx| {
        let grant = cx.retained_grant();
        let Some((result, performed)) = cx.with_original_source_effect(grant, |_, effect| step(effect))?
            else { return Ok(Default::default()); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result: result.map(RetainedCloneStep::Progress), work: performed })
            .map(|step| step.progress())
    })
}

fn retire_wire(source: &mut OriginalJobFixtureCaller, wire: Vec<u8>) {
    let body = GRANT.maximum_copy_bytes;
    let mut retirement = ControlledRetirement::retain(wire);
    for _ in 0..32 {
        if retirement.terminal_is_empty() { break; }
        let demand = retirement.next_demand(body).unwrap();
        source.bare_turn(GRANT, |cx| {
            semio_framework_job::close_original_source_effect_step(cx, demand, |effect| retirement.step(body, effect))
        }).unwrap();
    }
    assert!(retirement.terminal_is_empty());
}

#[test]
fn actual_shard_checkout_returns_the_original_wire_after_paid_renderer_acknowledgement() {
    exercise_paid_range_acceptance(false);
}

#[test]
fn fixed_shard_checkout_retires_in_place_before_returning_the_actor() {
    exercise_paid_range_acceptance(true);
}

fn exercise_paid_range_acceptance(fixed: bool) {
    semio_framework_async::block_on(async {
        let law: serde_json::Value = serde_json::from_str(include_str!("../../../../../🔌️plugin/🖥️host/🧵️shard/🧵️executor/range-testkit.json")).unwrap();
        let mut fixture = if fixed { NativeRangeTestFixture::new_fixed().await } else { NativeRangeTestFixture::new().await };
        let frame = fixture.claim_range().await.expect("exact raw native range");
        assert_eq!(frame.test_is_fixed(), fixed);
        let actor = fixture.actor();
        let issued = fixture.issued_input();
        let initial_wire = frame.inspect(|view| {
            assert_eq!(view.actor(), actor.0);
            let checkout = view.issued_input().unwrap();
            assert_eq!((checkout.operation, checkout.generation, checkout.epoch), (issued.operation, issued.generation, issued.epoch));
            (view.wire().as_ptr() as usize, view.wire().len(), view.sequence())
        }).unwrap();
        let inspection: serde_json::Value = serde_json::from_str(include_str!("original-range-inspection.json")).unwrap();
        let phase = |value| match value {
            NativeRangeInspection::Current(()) => "current",
            NativeRangeInspection::Busy => "busy",
            NativeRangeInspection::Stale => "stale",
        };
        assert_eq!(phase(frame.inspect_current(|_| ())), inspection["current"]["inspect"].as_str().unwrap());
        assert_eq!(
            frame.inspect_current(|view| view.wire().as_ptr() as usize),
            NativeRangeInspection::Current(initial_wire.0),
        );
        let mut pending = Some(PendingNativeRangeReceive { actor, issued, frame, decoded: None, fixed_refusal: None });
        let mut received = None;
        let mut source = renderer_source(1101);
        let mut foreign = renderer_source(1102);
        let busy = fixture.with_executor_state_held(|| {
            let state = pending.as_ref().unwrap().frame.inspect_current(|_| ());
            assert_eq!(phase(state), inspection["busy"]["inspect"].as_str().unwrap());
            pay(&mut source, GRANT, |effect| {
                ParallelRuntime::decode_checked_receive(Some(issued), pending.as_mut().unwrap(), effect)
            }).unwrap()
        });
        assert_eq!(busy, RetainedCloneProgress::default());
        assert_eq!(busy.copied_bytes > 0, inspection["busy"]["debit"].as_bool().unwrap());
        assert!(pending.as_ref().unwrap().decoded.is_none());
        let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..GRANT };
        let empty = pay(&mut source, denied, |effect| {
            ParallelRuntime::decode_checked_receive(Some(issued), pending.as_mut().unwrap(), effect)
        }).unwrap();
        assert_eq!(empty, RetainedCloneProgress::default());
        let changed = RetainedTurnInput { epoch: issued.epoch + 1, ..issued };
        assert!(pay(&mut source, GRANT, |effect| {
            ParallelRuntime::decode_checked_receive(Some(changed), pending.as_mut().unwrap(), effect)
        }).is_err());
        let decoded = pay(&mut source, GRANT, |effect| {
            ParallelRuntime::decode_checked_receive(Some(issued), pending.as_mut().unwrap(), effect)
        }).unwrap();
        assert_eq!(decoded.copied_bytes > 0, inspection["current"]["debit"].as_bool().unwrap());
        assert!(pay(&mut foreign, GRANT, |effect| {
            ParallelRuntime::admit_checked_receive(Some(issued), &mut pending, &mut received, effect)
        }).is_err());
        assert!(received.is_none());
        let admitted = pay(&mut source, GRANT, |effect| {
            ParallelRuntime::admit_checked_receive(Some(issued), &mut pending, &mut received, effect)
        }).unwrap();
        assert!(admitted.copied_bytes > 0 && pending.is_none());
        let mut received = received.unwrap();
        assert!(received.acknowledgement().is_none());
        let prepared = pay(&mut source, GRANT, |effect| {
            ParallelRuntime::prepare_checked_acknowledgement(Some(issued), &mut received, effect)
        }).unwrap();
        assert!(prepared.copied_bytes > 0);
        assert_eq!(received.acknowledgement().unwrap().checkout().2, initial_wire.2);

        let mut settled = None;
        assert!(source.bare_turn(GRANT, |cx| {
            ParallelRuntime::apply_test_checked_acknowledgement(Some(issued), &received, &mut settled, cx)
        }).is_err());
        assert!(settled.is_none());
        let mut offer = None;
        let handed = pay(&mut source, GRANT, |effect| received.take_prepared_offer_into(&mut offer, effect)).unwrap();
        assert!(handed.copied_bytes > 0);
        let offer = offer.unwrap();
        assert_eq!(offer.offset(), law["offset"].as_u64().unwrap());
        assert_eq!(u64::from(offer.length()), law["length"].as_u64().unwrap());
        assert_eq!(offer.url(), law["url"].as_str().unwrap());
        assert!(source.with_source_effect(GRANT, |effect| received.matches_prepared_offer(&offer, effect)).ok().unwrap());
        assert!(foreign.bare_turn(GRANT, |cx| {
            ParallelRuntime::apply_test_checked_acknowledgement(Some(issued), &received, &mut settled, cx)
        }).is_err());
        assert!(!source.bare_turn(denied, |cx| {
            ParallelRuntime::apply_test_checked_acknowledgement(Some(issued), &received, &mut settled, cx)
        }).unwrap());
        assert!(settled.is_none());
        assert!(received.frame.as_ref().unwrap().test_acknowledgement_status().is_none());

        for _ in 0..128 {
            if source.bare_turn(GRANT, |cx| {
                ParallelRuntime::apply_test_checked_acknowledgement(Some(issued), &received, &mut settled, cx)
            }).unwrap() { break; }
            semio_framework_async::yield_once().await;
        }
        let settled = settled.expect("paid acknowledgement reached the live executor");
        let (receipt_actor, _, sequence) = settled.checkout().unwrap();
        assert_eq!((receipt_actor, sequence), (actor, initial_wire.2));
        assert_eq!(settled.request_identity().unwrap().0, offer.request_id());
        let mut replayed = None;
        assert!(!source.bare_turn(GRANT, |cx| {
            ParallelRuntime::apply_test_checked_acknowledgement(Some(issued), &received, &mut replayed, cx)
        }).unwrap());
        assert!(replayed.is_none());
        let retained_frame = received.frame.as_ref().unwrap();
        assert_eq!(retained_frame.test_acknowledgement_status(), Some(true));
        assert_eq!(phase(retained_frame.inspect_current(|_| ())), inspection["accepted"]["inspect"].as_str().unwrap());
        if fixed {
            assert!(retained_frame.inspect(|view| view.wire().as_ptr() as usize).is_none());
            assert!(foreign.bare_turn(GRANT, |cx| {
                received.finish_test_fixed_retirement_step(&settled, cx)
            }).is_err());
            assert!(!source.bare_turn(denied, |cx| {
                received.finish_test_fixed_retirement_step(&settled, cx)
            }).unwrap());
            assert!(received.holds_test_fixed_wire());
            for _ in 0..128 {
                if source.bare_turn(GRANT, |cx| {
                    received.finish_test_fixed_retirement_step(&settled, cx)
                }).unwrap() { break; }
                semio_framework_async::yield_once().await;
            }
        } else {
            assert_eq!(retained_frame.inspect(|view| view.wire().as_ptr() as usize), Some(initial_wire.0));
            let mut returned = None;
            assert!(pay(&mut foreign, GRANT, |effect| {
                received.take_test_acknowledged_wire_into(&settled, &mut returned, effect)
            }).is_err());
            assert!(returned.is_none());
            let ended = pay(&mut source, GRANT, |effect| {
                received.take_test_acknowledged_wire_into(&settled, &mut returned, effect)
            }).unwrap();
            assert!(ended.copied_bytes > 0);
            let returned = returned.unwrap();
            assert_eq!((returned.as_ptr() as usize, returned.len()), (initial_wire.0, initial_wire.1));
            retire_wire(&mut source, returned);
        }
        assert!(received.frame.is_none() && received.acknowledgement().is_none());
        source.retire(GRANT);
        foreign.retire(GRANT);

        let ShardOutcome::Turn { actor: returned_actor, result, .. } = fixture.finish().await else {
            panic!("expected actor to return its original checkout");
        };
        assert_eq!(returned_actor, actor.0);
        let effects: Vec<semio_framework::kernel::Effect> = serde_json::from_slice(&result.effects).unwrap();
        assert!(!effects.iter().any(|effect| matches!(effect, semio_framework::kernel::Effect::CurrentByteRange { .. })));
    });
}

#[test]
fn raw_range_refusal_preserves_wire_on_no_credit_and_releases_the_exact_actor_checkout() {
    semio_framework_async::block_on(async {
        let mut fixture = NativeRangeTestFixture::new().await;
        let frame = fixture.claim_range().await.expect("exact raw native range");
        let actor = fixture.actor();
        let issued = fixture.issued_input();
        let wire_identity = |frame: &NativeRangeFrameLease| {
            frame.inspect(|view| (view.wire().as_ptr() as usize, view.wire().len())).unwrap()
        };
        let initial_wire = wire_identity(&frame);
        let mut pending = Some(PendingNativeRangeReceive { actor, issued, frame, decoded: None, fixed_refusal: None });
        let mut output = None;
        let mut source = renderer_source(1103);
        let stale = RetainedTurnInput { epoch: issued.epoch + 1, ..issued };
        assert!(pay(&mut source, GRANT, |effect| {
            ParallelRuntime::refuse_test_checked_raw_range(Some(stale), &mut pending, &mut output, effect)
        }).is_err());
        let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..GRANT };
        assert_eq!(pay(&mut source, denied, |effect| {
            ParallelRuntime::refuse_test_checked_raw_range(Some(issued), &mut pending, &mut output, effect)
        }).unwrap(), RetainedCloneProgress::default());
        let retained = &pending.as_ref().unwrap().frame;
        assert_eq!(wire_identity(retained), initial_wire);
        assert!(retained.test_acknowledgement_status().is_none() && output.is_none());
        for _ in 0..64 {
            let paid = pay(&mut source, GRANT, |effect| {
                ParallelRuntime::refuse_test_checked_raw_range(Some(issued), &mut pending, &mut output, effect)
            }).unwrap();
            if paid.copied_bytes > 0 { break; }
            semio_framework_async::yield_once().await;
        }
        let returned = output.take().expect("funded refusal returns the original wire");
        assert!(pending.is_none());
        assert_eq!((returned.as_ptr() as usize, returned.len()), initial_wire);
        assert!(pay(&mut source, GRANT, |effect| {
            ParallelRuntime::refuse_test_checked_raw_range(Some(issued), &mut pending, &mut output, effect)
        }).is_err());
        retire_wire(&mut source, returned);
        source.retire(GRANT);

        let ShardOutcome::Turn { actor: returned_actor, .. } = fixture.finish().await else {
            panic!("expected actor to return its original checkout after refusal");
        };
        assert_eq!(returned_actor, actor.0);
    });
}

#[test]
fn fixed_shard_refusal_returns_the_actor_with_the_original_effect() {
    semio_framework_async::block_on(async {
        let mut fixture = NativeRangeTestFixture::new_fixed().await;
        let frame = fixture.claim_range().await.expect("parked fixed refusal wire");
        let actor = fixture.actor();
        let issued = fixture.issued_input();
        assert!(frame.test_is_fixed());
        let mut pending = Some(PendingNativeRangeReceive { actor, issued, frame, decoded: None, fixed_refusal: None });
        let mut source = renderer_source(1104);
        let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..GRANT };
        assert!(!source.bare_turn(denied, |cx| {
            ParallelRuntime::refuse_test_checked_fixed_range_step(Some(issued), &mut pending, cx)
        }).unwrap());
        assert!(pending.as_ref().unwrap().fixed_refusal.is_none());

        for _ in 0..128 {
            if source.bare_turn(GRANT, |cx| {
                ParallelRuntime::refuse_test_checked_fixed_range_step(Some(issued), &mut pending, cx)
            }).unwrap() { break; }
            semio_framework_async::yield_once().await;
        }
        assert!(pending.is_none());
        assert!(source.bare_turn(GRANT, |cx| {
            ParallelRuntime::refuse_test_checked_fixed_range_step(Some(issued), &mut pending, cx)
        }).is_err());
        source.retire(GRANT);

        let ShardOutcome::Turn { actor: returned_actor, result, .. } = fixture.finish().await else {
            panic!("fixed refusal needs the actual ordinary actor return");
        };
        assert_eq!(returned_actor, actor.0);
        let effects: Vec<semio_framework::kernel::Effect> = serde_json::from_slice(&result.effects).unwrap();
        assert_eq!(effects.iter().filter(|effect| matches!(effect, semio_framework::kernel::Effect::CurrentByteRange { .. })).count(), 1);
    });
}
