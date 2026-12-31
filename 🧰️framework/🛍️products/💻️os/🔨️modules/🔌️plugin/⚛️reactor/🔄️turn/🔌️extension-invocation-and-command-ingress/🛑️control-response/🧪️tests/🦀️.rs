use super::*;
use semio_framework_job::{logical_now_us, Generation, OperationId, OriginalJobFixtureCaller, OriginalRetirementPump};
use semio_plugin_commit_witness::commit_witness_control_response::{ControlKey, ControlResponse};
#[path="✅️witness-ack/🦀️.rs"]
mod witness_ack;
#[path="🧪️allocation/🦀️.rs"]
mod allocation;

fn grant() -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 65536, maximum_capacity_bytes: 65536, maximum_release_bytes: 65536, maximum_depth: 64 }
}
fn caller() -> OriginalJobFixtureCaller {
    let g = grant();
    let stock = RetainedCloneGrant { maximum_items: 1000 * g.maximum_items, maximum_copy_bytes: 1000 * g.maximum_copy_bytes, maximum_capacity_bytes: 1000 * g.maximum_capacity_bytes, maximum_release_bytes: 1000 * g.maximum_release_bytes, ..g };
    let mut c = OriginalJobFixtureCaller::admit(OperationId(7), Generation(1), stock, logical_now_us, u64::MAX, 1 << 16);
    c.retain_dispatch().unwrap();
    c
}
fn decoder(c:&mut OriginalJobFixtureCaller)->semio_framework_job::OriginalJobDecodeOwner{
    let mut decoder=semio_framework_job::OriginalJobDecodeOwner::empty();
    for _ in 0..100{if c.turn(grant(),|cx|decoder.admit_step(cx)).unwrap(){break}}
    assert!(decoder.source_loan_admitted());decoder
}
fn close_effects(effects: Vec<Effect>) {
    let mut owner = ControlledRetirement::new(effects).unwrap_or_else(|_| panic!("effect retirement"));
    for _ in 0..1000 {
        if owner.terminal_is_empty() {
            return;
        }
        let mut pump = OriginalRetirementPump::new();
        let mut turn = pump.turn(1 << 16, u64::MAX, logical_now_us, grant()).unwrap();
        let (poll, _) = turn.with_effect(|effect| owner.step(grant().maximum_copy_bytes, effect)).unwrap().unwrap();
        if let RetainedWorkPoll::Complete(result) = poll {
            result.result.unwrap();
        }
    }
    panic!("effect retirement stalled")
}

/// 🧪️ A real funded effect retains the exact outcome until matching acceptance.
#[test]
fn paid_control_effect_requires_exact_acceptance_and_retains_refused_input() {
    let state = Box::pin(ReactorTurnState::new());
    let key = ControlKey { receiver: 7, operation: 42, admission_generation: 9, request_id: 11, action: ControlAction::Poll };
    let response = ControlResponse { key, status: ControlStatus::Ready };
    let lifetime = semio_framework::kernel::ActorInstanceLifetime { activation_generation: 1, instance_id: 7, guest_lifetime: 1 };
    let close = instance_lifetime::NativeCloseKey { lifetime, allocation: 1 };
    let wrong = instance_lifetime::NativeCloseKey { allocation: 2, ..close };
    let mut c = caller();let mut decoder=decoder(&mut c);
    let denied = RetainedCloneGrant { maximum_items: 0, ..grant() };
    c.turn(denied, |cx| {
        assert!(!state.as_ref().reserve_control_response(key, close, cx)?);
        Ok(())
    })
    .unwrap();
    assert!(state.as_ref().terminal_is_empty());
    c.turn(grant(), |cx| {
        assert!(state.as_ref().reserve_control_response(key, close, cx)?);
        assert!(state.as_ref().control_response()?.complete(response));
        assert!(state.as_ref().prepare_control_frame(cx)?);
        Ok(())
    })
    .unwrap();
    for _ in 0..100 {
        if c.turn_with_decoder(grant(), &mut decoder, |cx| state.as_ref().advance_control_frame(cx)).unwrap() {
            break;
        }
    }
    let mut effects = Vec::new();
    c.turn(grant(), |cx| {
        assert!(!state.as_ref().publish_control_frame(&mut effects, 0, cx)?);
        assert!(state.as_ref().publish_control_frame(&mut effects, 1, cx)?);
        Ok(())
    })
    .unwrap();
    assert_eq!(effects.len(), 1);
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let hex = fixture["frameHex"].as_str().unwrap();
    let expected = (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap()).collect::<Vec<_>>();
    let Effect::SendMessage { target: MessageEndpoint::Shell { instance }, payload , .. } = &effects[0] else { panic!("control effect target") };
    assert_eq!(instance.0, "7");
    assert_eq!(*payload, expected);
    assert!(!state.as_ref().can_accept_control_response(response, wrong).unwrap());
    assert!(!state.as_ref().can_accept_control_response(ControlResponse { status: ControlStatus::Pending, ..response }, close).unwrap());
    assert!(state.as_ref().can_accept_control_response(response, close).unwrap());
    c.turn(denied, |cx| {
        assert!(!state.as_ref().accept_control_response(response, close, cx)?);
        Ok(())
    })
    .unwrap();
    assert!(!state.as_ref().terminal_is_empty());
    c.turn(grant(), |cx| {
        assert!(state.as_ref().accept_control_response(response, close, cx)?);
        assert!(state.as_ref().accept_control_response(response, close, cx)?);
        assert!(state.as_ref().prepare_control_frame(cx)?);
        Ok(())
    })
    .unwrap();
    for _ in 0..100 {
        if c.turn_with_decoder(grant(), &mut decoder, |cx| state.as_ref().advance_control_frame(cx)).unwrap() {
            break;
        }
    }
    c.turn(grant(), |cx| {
        assert!(state.as_ref().publish_control_frame(&mut effects, 2, cx)?);
        Ok(())
    })
    .unwrap();
    let settled = fixture["settledHex"].as_str().unwrap();
    let expected = (0..settled.len()).step_by(2).map(|i| u8::from_str_radix(&settled[i..i + 2], 16).unwrap()).collect::<Vec<_>>();
    let Effect::SendMessage { payload, .. } = &effects[1] else { panic!("settled effect") };
    assert_eq!(*payload, expected);
    c.turn(denied, |cx| {
        assert!(!state.as_ref().request_control_release(response, close, cx)?);
        Ok(())
    })
    .unwrap();
    c.turn(grant(), |cx| {
        assert!(!state.as_ref().request_control_release(response, wrong, cx)?);
        assert!(state.as_ref().request_control_release(response, close, cx)?);
        Ok(())
    })
    .unwrap();
    assert!(!state.as_ref().terminal_is_empty());
    for _ in 0..100 {
        if c.turn(grant(), |cx| state.as_ref().close_control_response(cx)).unwrap() {
            break;
        }
    }
    assert!(state.as_ref().terminal_is_empty());
    close_effects(effects);
    c.close_decoder(&mut decoder,grant());c.retire(grant());
}

/// 🧮️ An oversized target stays owned through paid cleanup and exact response replay.
#[test]
fn control_effect_overcapacity_retains_target_and_replays_exact_outcome() {
    let law: serde_json::Value = serde_json::from_str(include_str!("capacity.json")).unwrap();
    for row in law["cases"].as_array().unwrap() {
        let parse = |name: &str| row[name].as_str().unwrap().parse::<u128>().unwrap();
        let values = (usize::try_from(parse("vector")), usize::try_from(parse("target")), usize::try_from(parse("budget")));
        let actual = match values {
            (Ok(a), Ok(b), Ok(c)) => bounded_capacity(a, b, c).is_some(),
            _ => false,
        };
        assert_eq!(actual, row["ok"].as_bool().unwrap(), "{}", row["name"])
    }
    let state = Box::pin(ReactorTurnState::new());
    let key = ControlKey { receiver: 7, operation: 42, admission_generation: 9, request_id: 11, action: ControlAction::Poll };
    let response = ControlResponse { key, status: ControlStatus::Ready };
    let lifetime = semio_framework::kernel::ActorInstanceLifetime { activation_generation: 1, instance_id: 7, guest_lifetime: 1 };
    let close = instance_lifetime::NativeCloseKey { lifetime, allocation: 1 };
    let mut c = caller();let mut decoder=decoder(&mut c);
    c.turn(grant(), |cx| {
        assert!(state.as_ref().reserve_control_response(key, close, cx)?);
        assert!(state.as_ref().control_response()?.complete(response));
        assert!(state.as_ref().prepare_control_frame(cx)?);
        Ok(())
    })
    .unwrap();
    for _ in 0..100 {
        if c.turn_with_decoder(grant(), &mut decoder, |cx| state.as_ref().advance_control_frame(cx)).unwrap() {
            break;
        }
    }
    let mut effects = Vec::with_capacity(1);
    let narrow = RetainedCloneGrant { maximum_capacity_bytes: 1, ..grant() };
    let failure = c.turn(narrow, |cx| state.as_ref().publish_control_frame_using(&mut effects, 1, cx, |target, n| target.try_reserve_exact(n + 8))).unwrap_err();
    assert!(failure.effects.retained_capacity_bytes > narrow.maximum_capacity_bytes);
    assert!(effects.is_empty());
    assert_eq!(state.as_ref().control_response().unwrap().pending(), Some(response));
    assert!(state.as_ref().get_ref().control_frame.borrow().target.is_some());
    for _ in 0..100 {
        if c.turn(grant(), |cx| state.as_ref().close_control_frame(cx)).unwrap() {
            break;
        }
    }
    assert!(state.as_ref().get_ref().control_frame.borrow().empty());
    assert_eq!(state.as_ref().control_response().unwrap().pending(), Some(response));
    c.turn(grant(), |cx| {
        assert!(state.as_ref().prepare_control_frame(cx)?);
        Ok(())
    })
    .unwrap();
    for _ in 0..100 {
        if c.turn_with_decoder(grant(), &mut decoder, |cx| state.as_ref().advance_control_frame(cx)).unwrap() {
            break;
        }
    }
    c.turn(grant(), |cx| {
        assert!(state.as_ref().publish_control_frame(&mut effects, 1, cx)?);
        Ok(())
    })
    .unwrap();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let hex = fixture["frameHex"].as_str().unwrap();
    let expected = (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap()).collect::<Vec<_>>();
    let Effect::SendMessage { payload, .. } = &effects[0] else { panic!("replayed control effect") };
    assert_eq!(*payload, expected);
    for _ in 0..100 {
        if c.turn(grant(), |cx| state.as_ref().close_control_response(cx)).unwrap() {
            break;
        }
    }
    assert!(state.as_ref().terminal_is_empty());
    close_effects(effects);
    c.close_decoder(&mut decoder,grant());c.retire(grant());
}
