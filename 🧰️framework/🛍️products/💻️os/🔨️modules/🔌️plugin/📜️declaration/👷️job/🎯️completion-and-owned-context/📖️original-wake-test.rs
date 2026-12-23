use super::*;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::{RetainedWorkOutcome, RetainedWorkPoll, retirement::controlled::ControlledRetirement};
use semio_plugin_actor_host::{Host, requests::RequestRegistry};

#[test]
fn original_reply_wakes_only_its_parked_operation() {
    let law: Vec<serde_json::Value> = serde_json::from_str(include_str!("📖️original-wake.json")).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 65_536,
        maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(91), Generation(1), grant, || Some(1), u64::MAX, 1 << 20);
    caller.retain_dispatch().unwrap();
    let mut wake = None;
    let mut other = None;
    assert!(caller.bare_turn(grant, |cx| DocumentOriginalReadWake::admit(&mut wake, cx)).unwrap());
    assert!(caller.bare_turn(grant, |cx| DocumentOriginalReadWake::admit(&mut other, cx)).unwrap());
    let wake = wake.unwrap();
    let other = other.unwrap();
    let registry = RequestRegistry::new();
    let host = Host::new(registry.for_instance(9)).retained_original_host();
    for case in law {
        let order = case["order"].as_str().unwrap();
        let mut closer = OriginalJobFixtureCaller::admit(OperationId(91), Generation(1), grant, || Some(1), u64::MAX, 1 << 20);
        closer.retain_dispatch().unwrap();
        let mut receiver = host.original_open_retained("doc".into(), "picker".into(), [1; 32], wake.waker()).unwrap();
        let req = registry.pending_ids()[0];
        let _ = registry.drain();
        let mut bytes = Some(Ok(vec![1]));
        if order == "before-arm" {
            let receipt = registry.accept_document_original(req, &mut bytes).unwrap().unwrap();
            assert!(!wake.park_while_pending(&receiver));
            receipt.wake();
        } else {
            assert_eq!(wake.park_while_pending(&receiver), case["parked"].as_bool().unwrap());
            if order == "other-then-after-arm" {
                other.waker().wake();
                assert!(wake.is_waiting());
            }
            let receipt = registry.accept_document_original(req, &mut bytes).unwrap().unwrap();
            assert!(wake.is_waiting());
            receipt.wake();
        }
        assert!(!wake.is_waiting());
        registry.release_document_original(req);
        for _ in 0..64 {
            if receiver.terminal_is_empty() { break; }
            closer.retirement_turn(grant, |cx| {
                let demand = receiver.close_demands(cx.retained_grant().maximum_copy_bytes)?;
                semio_framework_job::close_original_source_effect_step(cx, demand, |effect| {
                    let result = receiver.close_step(effect);
                    RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
                })?;
                Ok(())
            }).unwrap();
        }
        assert!(receiver.terminal_is_empty());
        closer.retire(grant);
    }
    for value in [wake, other] {
        let mut owner = ControlledRetirement::retain(value);
        for _ in 0..64 {
            if owner.terminal_is_empty() { break; }
            caller.retirement_turn(grant, |cx| {
                let body = cx.retained_grant().maximum_copy_bytes;
                let demand = owner.next_demand(body)?;
                semio_framework_job::close_original_source_effect_step(cx, demand, |effect| owner.step(body, effect))?;
                Ok(())
            }).unwrap();
        }
        assert!(owner.terminal_is_empty());
    }
    caller.retire(grant);
}
