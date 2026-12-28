//! 🧪️ Original source capture denies unfunded moves and returns the same backing on cancellation.
use super::*;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::{RetainedWorkOutcome, RetainedCloneGrant};
use semio_framework_value::retained_clone::OriginalEffectReply;

fn grant(copy: usize) -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: copy, maximum_capacity_bytes: 65536, maximum_release_bytes: 65536, maximum_depth: 128 } }

#[test]
fn denied_capture_and_cancelled_return_keep_the_original_backing() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(759), Generation(6), grant(1 << 20), || Some(0), u64::MAX, 1_000_000);
    let mut decoder = caller.admitted_decoder();
    let mut owner = GeometryWireOwner::default();
    let mut input = Some("{\"schema\":\"block5d.catalog.geometry.v2\"}".as_bytes().to_vec());
    let pointer = input.as_ref().unwrap().as_ptr();
    for case in law["cases"].as_array().unwrap().iter().take(2) {
        let copy = case["copyBytes"].as_u64().unwrap() as usize;
        let mut completed = false;
        for _ in 0..64 {
            if completed { break; }
            caller.refreshed_turn_with_decoder(grant(copy), &mut decoder, |cx| {
                let mut answer = None;
                let mut work = 0;
                let turn = cx.with_original_source_effect(cx.retained_grant(), |_, effect| {
                    let reply = OriginalEffectReply::borrow(&mut answer).unwrap();
                    drop(owner.capture_into(&mut input, effect, reply).unwrap());
                    work = effect.performed_work();
                })?;
                if let Some(result) = answer.take() {
                    let step = semio_framework_job::receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
                    completed = step.progress().copied_items != 0;
                }
                if let Some(((), performed)) = turn { assert_eq!(work, performed); }
                Ok(())
            }).unwrap();
            if copy == 0 { break; }
        }
        assert_eq!(completed, case["moved"].as_bool().unwrap());
    }
    assert!(input.is_none());
    let binding = caller.refreshed_turn_with_decoder(grant(65536), &mut decoder, |cx| Ok(OriginalSourceBinding::borrow(cx))).unwrap();
    let source_demand = |owner: &GeometryWireOwner| owner.source.demand(semio_framework_value::retained_clone::OriginalSourceMode::Original, 4096).unwrap().unwrap();
    let initial = source_demand(&owner);
    let source_turns = law["sourceTurns"].as_array().unwrap();
    caller.refreshed_turn_with_decoder(grant(0), &mut decoder, |cx| {
        assert!(!owner.prepare_media_source(cx, binding, 4096)?);
        Ok(())
    }).unwrap();
    assert_eq!(source_demand(&owner), initial);
    assert_eq!(owner.wire.is_some(), source_turns[0]["hasAlias"].as_bool().unwrap());
    for _ in 0..64 {
        if source_demand(&owner) != initial { break; }
        caller.refreshed_turn_with_decoder(grant(65536), &mut decoder, |cx| {
            assert!(!owner.prepare_media_source(cx, binding, 4096)?);
            Ok(())
        }).unwrap();
    }
    assert_ne!(source_demand(&owner), initial);
    assert_eq!(owner.wire.is_some(), source_turns[1]["hasAlias"].as_bool().unwrap());
    owner.begin_close();
    let mut returned = None;
    let denied = caller.refreshed_turn_with_decoder(grant(0), &mut decoder, |cx| {
        owner.return_media_source(cx, binding, 4096, &mut returned)
    }).unwrap();
    assert_eq!(denied, GeometrySourceReturnStep::Pending);
    assert!(returned.is_none());
    for _ in 0..64 {
        let step = caller.refreshed_turn_with_decoder(grant(65536), &mut decoder, |cx| {
            owner.return_media_source(cx, binding, 4096, &mut returned)
        }).unwrap();
        match step {
            GeometrySourceReturnStep::Pending => {}
            GeometrySourceReturnStep::Returned => break,
            other => panic!("early Source handback selected unexpected native turn {other:?}"),
        }
    }
    assert_eq!(owner.wire.is_some(), source_turns[2]["hasAlias"].as_bool().unwrap());
    assert_eq!(returned.as_ref().unwrap().as_ptr(), pointer);
    assert!(owner.terminal_is_empty());
    while !decoder.terminal_is_empty() { caller.bare_turn(grant(65536), |cx| cx.with_original_retirement(|cx| { decoder.close_on_source(cx)?; Ok(()) })).unwrap(); }
    caller.retire(grant(65536));
}

#[test]
fn geometry_receiver_routes_every_owned_handoff_turn() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in law["receiverTurns"].as_array().unwrap() {
        let ready = row["ready"].as_bool().unwrap();
        let pending = row["handoffPending"].as_bool().unwrap();
        let output = row["output"].as_bool().unwrap();
        let closing = row["closing"].as_bool().unwrap();
        let route = match receiver_handoff(ready, pending, output, closing) {
            Ok(false) => "decode",
            Ok(true) => "handoff",
            Err(_) => "refuse",
        };
        assert_eq!(route, row["route"].as_str().unwrap(), "{}", row["id"]);
    }
}
