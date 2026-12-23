use crate::editor::flow::modes::edit::windows::main::config::FlowMainWindowConfig;
use crate::FlowSnapshot;
use flow::FlowEvalSession;
#[allow(unused_imports)]
use crate::FlowMutation;
#[allow(unused_imports)]
use semio_plugin::NoConfig;
#[allow(unused_imports)]
use semio_plugin::NoConfigMutation;
#[allow(unused_imports)]
use semio_plugin::{ArtifactView, ConfigView, Effect, Emit, Fault};
#[allow(unused_imports)]
use semio_framework_value_derive::{FromValue, ToValue};
use crate::editor::flow::commands::flow_eval_tick::*;
use crate::editor::flow::commands::evaluate::evaluate_result;
use crate::editor::flow::editor_vocabulary::FLOW_PLAY_WINDOW_MAIN;

/// 🎟️ A window-latch grant that funds every admission and heap birth these laws request.
fn latch_grant()->semio_framework_value::RetainedCloneGrant{semio_framework_value::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:64,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:4096}}

/// ⚖️ LAW: a probe arms at most one hop for a window, and an unchanged snapshot probed again arms none. This is the host's
/// refresh poll (`FlowPlayApp::pending_effects`) asked repeatedly with no edit in between. The pre-fix probe rebuilt a
/// throwaway `FlowEvalSession` per poll, so its latch was empty by construction and every poll minted one.
#[test]
fn an_unchanged_snapshot_owes_no_second_hop() {
    let snapshot = FlowSnapshot::default();
    let config = FlowMainWindowConfig::default();
    let mut session = FlowEvalSession::new();
    assert!(evaluate_result(&snapshot, &config, &mut session, FLOW_PLAY_WINDOW_MAIN, FLOW_PLAY_WINDOW_MAIN).unwrap().effects.len() <= 1);
    for poll in 0..16 {
        assert!(evaluate_result(&snapshot, &config, &mut session, FLOW_PLAY_WINDOW_MAIN, FLOW_PLAY_WINDOW_MAIN).unwrap().effects.is_empty(), "refresh poll {poll} minted a second hop");
    }
    session.retire_cold();
}

/// ⚖️ LAW: a hop is ADDRESSED — it discharges the latch of the window its payload names and no
/// other. A field-less payload could not, which is why every hop landed on whichever window the
/// shell redispatched it under and no window's latch was ever discharged.
#[test]
fn a_hop_discharges_only_the_window_its_payload_names() {
    let mut session = FlowEvalSession::new();
    assert!(session.arm_owed_window_tick(FLOW_PLAY_WINDOW_MAIN,latch_grant()).unwrap().0, "a window that has never ticked owes its first hop");
    assert!(!session.arm_owed_window_tick(FLOW_PLAY_WINDOW_MAIN,latch_grant()).unwrap().0, "a window whose hop is already armed owes no second");
    assert!(session.arm_owed_window_tick("flow-main-2",latch_grant()).unwrap().0, "a second window owes its own first hop");
    session.begin_window_tick(FLOW_PLAY_WINDOW_MAIN,latch_grant()).unwrap();
    assert!(!session.window_tick_is_armed(FLOW_PLAY_WINDOW_MAIN), "the named window's arm is discharged by its own hop");
    assert!(session.window_tick_is_armed("flow-main-2"), "a sibling window's arm is untouched");
    session.retire_cold();
}

/// ⚖️ LAW: a hop that parks extension answers arms NOTHING — the answers own the continuation, and
/// only the last of a fan-out to settle re-arms. Re-arming beside the parked answers is what turned
/// one graph into 298 invocations against 111 settles in 80 s of live console.
#[test]
fn parked_extension_answers_own_the_continuation() {
    let mut session = FlowEvalSession::new();
    session.note_window_tick_outcome(FLOW_PLAY_WINDOW_MAIN, true,latch_grant()).unwrap();
    session.note_window_extensions_in_flight(FLOW_PLAY_WINDOW_MAIN, 2,latch_grant()).unwrap();
    assert!(!session.arm_owed_window_tick(FLOW_PLAY_WINDOW_MAIN,latch_grant()).unwrap().0, "a window waiting on answers is not armed");
    assert!(!session.settle_window_extension(FLOW_PLAY_WINDOW_MAIN,latch_grant()).unwrap().0, "the first of two answers arms nothing");
    assert!(!session.settle_window_extension(FLOW_PLAY_WINDOW_MAIN,latch_grant()).unwrap().0 && session.arm_owed_window_tick(FLOW_PLAY_WINDOW_MAIN,latch_grant()).unwrap().0, "the last answer arms exactly one successor");
    assert_eq!(session.window_extensions_in_flight(FLOW_PLAY_WINDOW_MAIN), 0);
    session.retire_cold();
}

/// ⚖️ LAW: a document parked on unserved kinds asks its host for exactly one deferred extension per namespace, as a typed
/// `PublishEvent` on the on-demand topic whose payload is the wire JSON the host's activator admits; a served document asks nothing.
#[test]
fn unserved_kinds_publish_one_typed_activation_request_per_namespace() {
    let effects = on_demand_effects(&["brep.bool.cut".to_string(), "math.add".to_string(), "brep.prim3d.box".to_string()]);
    let rows: Vec<(String, String)> = effects.iter().map(|effect| match effect {
        Effect::PublishEvent { topic, payload } => (topic.clone(), String::from_utf8(payload.clone()).expect("the payload is UTF-8 JSON")),
        other => panic!("an activation request is a PublishEvent, got {other:?}"),
    }).collect();
    assert_eq!(rows, vec![
        (flow::ON_DEMAND_REQUEST_TOPIC.to_string(), r#"{"kind":"node-kind","nodeKind":"brep.bool.cut"}"#.to_string()),
        (flow::ON_DEMAND_REQUEST_TOPIC.to_string(), r#"{"kind":"node-kind","nodeKind":"math.add"}"#.to_string()),
    ]);
    assert!(on_demand_effects(&[]).is_empty());
}
