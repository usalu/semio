//! 🎟️ Claim law over the real BREP extension.

use semio_framework::kernel::extension_routing::{extension_release_request, stamp_extension_session, EXTENSION_CLAIMS_CAPABILITY};
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::RetainedCloneGrant as Grant;

fn stock() -> Grant {
    Grant { maximum_items: 65536, maximum_copy_bytes: 128 << 20, maximum_capacity_bytes: 256 << 20, maximum_release_bytes: 512 << 20, maximum_depth: 4096 }
}

fn drive(owner: &mut semio_plugin::ExtensionBundle, caller: &mut OriginalJobFixtureCaller, capability: &str, request: &str) -> Vec<u8> {
    let mut payload = None;
    for _ in 0..100_000 {
        caller.turn(stock(), |cx| cx.with_original_retirement(|cx| cx.with_original_work_loan(1, 1500, |cx| {
            let turn = owner.invoke(capability, request.as_bytes(), cx).unwrap();
            assert!(turn.refusal.is_none(), "{capability} refused its funded invocation");
            payload = turn.payload;
            Ok(())
        }))).unwrap();
        if payload.is_some() { break; }
    }
    payload.expect("the guest completes")
}

fn evaluate(owner: &mut semio_plugin::ExtensionBundle, caller: &mut OriginalJobFixtureCaller, session: &str, operator: &str, hash: u64, inputs: &[(&str, f64)]) -> String {
    let input: serde_json::Map<String, serde_json::Value> = inputs.iter().map(|(name, value)| (name.to_string(), serde_json::json!({ "$schema": "number", "value": value }))).collect();
    let mut request = serde_json::json!({ "neuronId": session, "operatorId": operator, "nodeHash": hash, "inputJson": serde_json::Value::Object(input).to_string(), "roundUnits": 1 });
    for _ in 0..2000 {
        let payload = drive(owner, caller, "evaluate", &stamp_extension_session("evaluate", &request.to_string(), session));
        let answer = serde_json::to_value(pack::record::decode_value_record_body_exact(&payload, 1, &pack::PackLimits::default()).unwrap()).unwrap();
        if answer["done"] == true {
            return handle_of(&answer["output"]).expect("the operator publishes one handle");
        }
        request["inputJson"] = "".into();
        request["resume"] = true.into();
    }
    panic!("{operator} did not finish");
}

fn handle_of(value: &serde_json::Value) -> Option<String> {
    match value {
        serde_json::Value::Object(members) => members.get("handle").and_then(serde_json::Value::as_str).map(str::to_string).or_else(|| members.values().find_map(handle_of)),
        serde_json::Value::Array(items) => items.iter().find_map(handle_of),
        _ => None,
    }
}

fn claim(owner: &mut semio_plugin::ExtensionBundle, caller: &mut OriginalJobFixtureCaller, session: &str, handle: &str) {
    let request = serde_json::json!({ "handles": [handle] }).to_string();
    drive(owner, caller, EXTENSION_CLAIMS_CAPABILITY, &stamp_extension_session(EXTENSION_CLAIMS_CAPABILITY, &request, session));
}

fn close(mut owner: semio_plugin::ExtensionBundle, mut caller: OriginalJobFixtureCaller) {
    owner.begin_close();
    for _ in 0..100_000 {
        if owner.terminal_is_empty() { break; }
        let demand = owner.retirement_demands(64).unwrap();
        let grant = Grant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes.max(64), maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
        caller.turn(grant, |cx| cx.with_original_retirement(|cx| cx.with_original_work_loan(1, 1500, |cx| { owner.close_step(cx)?; Ok(()) }))).unwrap();
    }
    assert!(owner.terminal_is_empty());
    caller.retire(stock());
}

fn holds(owner: &mut semio_plugin::ExtensionBundle, caller: &mut OriginalJobFixtureCaller, handle: &str) -> bool {
    let request = serde_json::json!({ "handle": handle, "tolerance": 0.05, "nodeHash": 7, "windowId": "claims", "windowKindId": "flow" }).to_string();
    let mut outcome = None;
    for _ in 0..100_000 {
        caller.turn(stock(), |cx| cx.with_original_retirement(|cx| cx.with_original_work_loan(1, 1500, |cx| {
            match owner.invoke("tessellate", request.as_bytes(), cx) {
                Ok(turn) => outcome = turn.payload.map(|payload| {
                    let answer = serde_json::to_value(pack::record::decode_value_record_body_exact(&payload, 1, &pack::PackLimits::default()).unwrap()).unwrap();
                    answer["mesh"]["positions"].as_array().is_some_and(|positions| !positions.is_empty())
                }),
                Err(_) => outcome = Some(false),
            }
            Ok(())
        }))).unwrap();
        if let Some(held) = outcome { return held; }
    }
    panic!("tessellate did not answer");
}

#[test]
fn two_sessions_of_slider_changes_release_superseded_solids_and_keep_the_live_ones() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let sessions: Vec<&str> = law["sessions"].as_array().unwrap().iter().map(|session| session.as_str().unwrap()).collect();
    let closed = law["closed"].as_str().unwrap();
    let mut owner = semio_s_plugin_flow_brep::extension_guest::bundle();
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(97171), Generation(17), stock(), || Some(1000), 1500, 1_000_000);
    let mut live: Vec<Option<String>> = vec![None; sessions.len()];
    let mut superseded = Vec::new();
    for round in 0..law["rounds"].as_u64().unwrap() {
        for (index, session) in sessions.iter().enumerate() {
            let size = 1.0 + (round * sessions.len() as u64 + index as u64) as f64;
            let handle = evaluate(&mut owner, &mut caller, session, "brep.prim3d.box", 1000 + round * 10 + index as u64, &[("width", size), ("depth", 1.0), ("height", 1.0)]);
            claim(&mut owner, &mut caller, session, &handle);
            superseded.extend(live[index].replace(handle));
            for held in live.iter().flatten() { assert!(holds(&mut owner, &mut caller, held), "a claimed handle must stay"); }
        }
    }
    for handle in &superseded { assert!(!holds(&mut owner, &mut caller, handle), "a superseded handle must be released"); }
    for (session, handle) in sessions.iter().zip(&live) {
        if *session == closed {
            drive(&mut owner, &mut caller, EXTENSION_CLAIMS_CAPABILITY, &extension_release_request(session));
            assert!(!holds(&mut owner, &mut caller, handle.as_deref().unwrap()), "a closed session frees its share");
        }
    }
    for (session, handle) in sessions.iter().zip(&live) {
        if *session != closed {
            assert!(holds(&mut owner, &mut caller, handle.as_deref().unwrap()), "another session keeps its share");
        }
    }
    close(owner, caller);
}
