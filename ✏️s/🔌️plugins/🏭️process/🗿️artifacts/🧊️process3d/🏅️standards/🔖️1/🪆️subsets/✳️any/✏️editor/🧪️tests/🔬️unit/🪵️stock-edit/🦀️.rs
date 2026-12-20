//! 🪵️ Process3d stock resize and move: edge cases, undo and redo, and constraint violations, driven by the language-agnostic fixture `🧪️tests/🧫️fixtures/🪵️stock-edit.json`.
//!
//! The same fixture is read by the TypeScript oracle beside this file, which recomputes every outcome with independent arithmetic.

#![recursion_limit = "512"]

extern crate semio_os_kernel as protocol;

use semio_plugin::artifact_app_laws;
use semio_s_artifact_process_process3d_editor::Process3dCommand;
use semio_s_artifact_process_process3d_harness as context;
use semio_s_artifact_process_process3d_model::snapshot::{empty_process3d_snapshot, Pose, Process3dSnapshot, WorkingSolid};
use semio_s_artifact_process_process3d_mutations::Process3dMutation;

use context::{app, published_a_document_mutation, settled_action, settled_dispatch, Process3dApp};
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("../../🧫️fixtures/🪵️stock-edit.json")).expect("stock edit fixture parses")
}

fn patch(app: &mut Process3dApp, field: &str, number: Option<f64>, text: Option<&str>) -> bool {
    let target = app.snapshot().expect("snapshot").stock_id;
    let command = Process3dCommand::PatchInspector(semio_s_artifact_process_process3d_commands::inspector::patch_inspector::PatchInspector { target, field: field.into(), number, text: text.map(str::to_owned) });
    published_a_document_mutation(&settled_dispatch(app, command).1)
}

fn state(app: &Process3dApp) -> (WorkingSolid, Pose, String) {
    let snapshot = app.snapshot().expect("snapshot");
    (snapshot.stock_payload.solid.clone(), snapshot.stock_pose.clone(), snapshot.stock_solid.child_id.clone())
}

fn width(solid: &WorkingSolid) -> f64 {
    match solid {
        WorkingSolid::Box { width, .. } => *width,
        other => panic!("the default stock is a box, found {other:?}"),
    }
}

fn pose_value(pose: &Pose, field: &str) -> Option<f64> {
    match field {
        "posX" => Some(pose.position[0]),
        "posY" => Some(pose.position[1]),
        "posZ" => Some(pose.position[2]),
        "angle" => Some(pose.angle),
        _ => None,
    }
}

fn undo(app: &mut Process3dApp) {
    settled_action(app, "undo", None);
}

fn redo(app: &mut Process3dApp) {
    settled_action(app, "redo", None);
}

fn apply_op(app: &mut Process3dApp, step: &Value) -> bool {
    let number = step["number"].as_f64();
    match step["op"].as_str().expect("op") {
        "resize" | "move" => patch(app, step["field"].as_str().expect("field"), number, None),
        other => panic!("unknown op {other}"),
    }
}

fn outcome_of(app: &mut Process3dApp, row: &Value, field: &str, current: f64) -> bool {
    let before = state(app);
    let number = if row["current"].as_bool() == Some(true) { Some(current) } else { row["number"].as_f64() };
    let published = patch(app, field, number, row["text"].as_str());
    let after = state(app);
    assert_eq!(published, before != after, "{}: a publication and a state change must coincide", row["name"]);
    published
}

fn snapshot_with(solid: WorkingSolid) -> Process3dSnapshot {
    let mut snapshot = empty_process3d_snapshot();
    snapshot.stock_payload.solid = solid;
    snapshot.stock_solid = semio_s_artifact_process_process3d_model::snapshot::working_solid_child_handle("stock", &snapshot.stock_payload.solid);
    snapshot
}

fn floats(value: &Value) -> Value {
    match value {
        Value::Number(number) => Value::from(number.as_f64().expect("finite number")),
        Value::Array(items) => Value::Array(items.iter().map(floats).collect()),
        Value::Object(members) => Value::Object(members.iter().map(|(key, member)| (key.clone(), floats(member))).collect()),
        other => other.clone(),
    }
}

fn mutation_of(row: &Value) -> Process3dMutation {
    semio_framework_pack_json::from_json_str(&floats(&row["mutation"]).to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture mutation decodes")
}

fn base_of(fixture: &Value) -> Process3dSnapshot {
    let solid: WorkingSolid = semio_framework_pack_json::from_json_str(&floats(&fixture["mutations"]["base"]["solid"]).to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("base solid");
    snapshot_with(solid)
}

fn patch_command(app: &Process3dApp, field: &str, number: f64) -> Process3dCommand {
    let target = app.snapshot().expect("snapshot").stock_id;
    Process3dCommand::PatchInspector(semio_s_artifact_process_process3d_commands::inspector::patch_inspector::PatchInspector { target, field: field.into(), number: Some(number), text: None })
}

fn raised(mutation: &Process3dMutation, base: &Process3dSnapshot) -> (Value, Vec<(String, String)>) {
    let outcome = <Process3dMutation as protocol::ColdMutation<Process3dSnapshot>>::diff(mutation, base);
    let diff: Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(outcome.diff())).expect("diff json");
    let messages = outcome
        .messages()
        .iter()
        .map(|message| (semio_framework_value::ToValue::to_value(&message.level).as_str().unwrap_or_default().to_string(), message.code.0.clone()))
        .collect();
    (diff, messages)
}

fn touched(diff: &Value) -> Vec<String> {
    let mut keys: Vec<String> = diff.as_object().expect("diff object").iter().filter(|(_, value)| !value.is_null()).map(|(key, _)| key.clone()).collect();
    keys.sort();
    keys
}

//#region 🔖️Inspector
/// 📏️ Every resize edge case of the fixture is accepted or refused exactly as declared, and a refusal never publishes a mutation.
#[semio_framework_async_macros::async_test]
async fn resize_edge_cases_match_the_shared_fixture() {
    let fixture = fixture();
    for row in fixture["inspector"]["resize"].as_array().expect("resize rows") {
        let mut app = app();
        assert_eq!(width(&state(&app).0), fixture["baseWidth"].as_f64().expect("base width"), "the default stock is the fixture's base");
        let before = state(&app);
        let published = outcome_of(&mut app, row, "width", width(&before.0));
        let after = state(&app);
        match row["outcome"].as_str().expect("outcome") {
            "applied" => {
                assert!(published, "{}: must publish", row["name"]);
                let expected = row["number"].as_f64().or_else(|| row["text"].as_str().map(|text| text.trim().parse().expect("numeric text")));
                assert_eq!(Some(width(&after.0)), expected, "{}: the authored width", row["name"]);
                assert_ne!(after.2, before.2, "{}: the composed solid child is rebound with the authored geometry", row["name"]);
                assert_eq!(after.1, before.1, "{}: a resize never moves the stock", row["name"]);
            }
            _ => {
                assert!(!published, "{}: must publish nothing", row["name"]);
                assert_eq!(after, before, "{}: the stock is untouched", row["name"]);
            }
        }
    }
}

/// 🧭️ Every move edge case of the fixture is accepted or refused exactly as declared, and a move never touches the solid.
#[semio_framework_async_macros::async_test]
async fn move_edge_cases_match_the_shared_fixture() {
    let fixture = fixture();
    for row in fixture["inspector"]["move"].as_array().expect("move rows") {
        let mut app = app();
        let before = state(&app);
        let field = row["field"].as_str().expect("field");
        let published = outcome_of(&mut app, row, field, pose_value(&before.1, field).unwrap_or_default());
        let after = state(&app);
        match row["outcome"].as_str().expect("outcome") {
            "applied" => {
                assert!(published, "{}: must publish", row["name"]);
                let expected = row["number"].as_f64().or_else(|| row["text"].as_str().map(|text| text.trim().parse().expect("numeric text")));
                assert_eq!(pose_value(&after.1, field), expected, "{}: the edited pose field", row["name"]);
                assert_eq!((&after.0, &after.2), (&before.0, &before.2), "{}: a move leaves the solid and its child untouched", row["name"]);
            }
            _ => {
                assert!(!published, "{}: must publish nothing", row["name"]);
                assert_eq!(after, before, "{}: the stock is untouched", row["name"]);
            }
        }
    }
}

/// 🚫️ A non-finite number written as text never reaches the document, for resize and for every pose field.
#[semio_framework_async_macros::async_test]
async fn non_finite_text_is_refused_for_resize_and_move() {
    for field in ["width", "posX", "posY", "posZ", "angle"] {
        for text in ["NaN", "inf", "-inf", "infinity", "1e999"] {
            let mut app = app();
            let before = state(&app);
            assert!(!patch(&mut app, field, None, Some(text)), "{field} = {text}");
            assert_eq!(state(&app), before, "{field} = {text}");
        }
    }
}

/// 🧱️ A dimension the stock's solid kind does not have is refused for every kind: the box has no radius, a cylinder has no width, a sphere has no height.
#[semio_framework_async_macros::async_test]
async fn dimensions_follow_the_solid_kind() {
    let kinds = [
        ("box", WorkingSolid::Box { width: 1.0, depth: 2.0, height: 3.0 }, vec!["width", "depth", "height"], vec!["radius"]),
        ("cylinder", WorkingSolid::Cylinder { radius: 0.5, height: 2.0 }, vec!["radius", "height"], vec!["width", "depth"]),
        ("sphere", WorkingSolid::Sphere { radius: 0.5 }, vec!["radius"], vec!["width", "depth", "height"]),
    ];
    for (name, solid, valid, invalid) in kinds {
        for field in valid {
            let mut expected = solid.clone();
            *expected.dimension_mut(field).expect("valid dimension") = 7.0;
            let base = snapshot_with(solid.clone());
            let resize: Process3dMutation = semio_framework_pack_json::from_json_str(&serde_json::json!({ "mutation": "resizeStock", "field": field, "size": 7.0 }).to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("resize");
            let (after, messages) = protocol::apply_mutation(&base, &resize).expect("applies");
            assert!(messages.is_empty(), "{name}.{field}");
            assert_eq!(after.stock_payload.solid, expected, "{name}.{field}");
            assert_eq!(after.stock_solid, semio_s_artifact_process_process3d_model::snapshot::working_solid_child_handle("stock", &expected), "{name}.{field}: the child is the content handle of the new solid");
        }
        for field in invalid {
            let base = snapshot_with(solid.clone());
            let resize: Process3dMutation = semio_framework_pack_json::from_json_str(&serde_json::json!({ "mutation": "resizeStock", "field": field, "size": 7.0 }).to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("resize");
            let (diff, messages) = raised(&resize, &base);
            assert!(touched(&diff).is_empty(), "{name}.{field}");
            assert_eq!(messages.iter().map(|(_, code)| code.as_str()).collect::<Vec<_>>(), ["mutation.invalid-field"], "{name}.{field}");
            assert_eq!(protocol::apply_mutation(&base, &resize).expect("applies").0, base, "{name}.{field}");
        }
    }
    for solid in [WorkingSolid::ImportedMesh { mesh_url: "mesh".into() }, WorkingSolid::ImportedSolid { brep_pack: "pack".into() }, WorkingSolid::Reference { reference_id: "none".into() }] {
        for field in ["width", "radius", "height"] {
            let base = snapshot_with(solid.clone());
            let resize: Process3dMutation = semio_framework_pack_json::from_json_str(&serde_json::json!({ "mutation": "resizeStock", "field": field, "size": 7.0 }).to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("resize");
            let (diff, messages) = raised(&resize, &base);
            assert!(touched(&diff).is_empty(), "{solid:?}.{field}");
            assert_eq!(messages.iter().map(|(_, code)| code.as_str()).collect::<Vec<_>>(), ["mutation.invalid-field"], "{solid:?}.{field}");
        }
    }
}
//#endregion 🔖️Inspector

//#region 🔖️History
/// ↩️ One resize and one move each undo to the exact prior stock and redo to the exact edited stock.
#[semio_framework_async_macros::async_test]
async fn a_single_resize_and_a_single_move_undo_and_redo() {
    for (field, number) in [("width", 1.5), ("posX", 0.25)] {
        let mut expected_app = app();
        let before = state(&expected_app);
        let command = patch_command(&expected_app, field, number);
        assert!(published_a_document_mutation(&settled_dispatch(&mut expected_app, command).1));
        let after = state(&expected_app);
        let mut app = app();
        let command = patch_command(&app, field, number);
        artifact_app_laws::assert_undo_redo_round_trip(
            &mut app.0,
            command,
            |app| {
                let snapshot = app.snapshot().expect("snapshot");
                (snapshot.stock_payload.solid.clone(), snapshot.stock_pose.clone(), snapshot.stock_solid.child_id.clone())
            },
            before,
            after,
            semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT,
            &mut artifact_app_laws::fixture_identity(),
            app.1.cx(),
        )
        .await;
    }
}

/// 🎞️ The fixture's mixed resize and move sequence undoes step by step to every earlier state and redoes forward to the same states.
#[semio_framework_async_macros::async_test]
async fn a_mixed_sequence_walks_back_and_forward_through_every_state() {
    let fixture = fixture();
    let steps = fixture["sequence"]["steps"].as_array().expect("sequence steps");
    let mut app = app();
    let mut states = vec![state(&app)];
    for step in steps {
        assert!(apply_op(&mut app, step), "{step} publishes");
        states.push(state(&app));
    }
    for window in states.windows(2) {
        assert_ne!(window[0], window[1], "every sequence step changes the stock");
    }
    for expected in states.iter().rev().skip(1) {
        undo(&mut app);
        assert_eq!(&state(&app), expected, "undo returns to the prior state");
    }
    for expected in states.iter().skip(1) {
        redo(&mut app);
        assert_eq!(&state(&app), expected, "redo returns to the edited state");
    }
    redo(&mut app);
    assert_eq!(&state(&app), states.last().expect("last"), "redo past the end is a no-op");
}

/// ✂️ A new edit after an undo discards the redo branch, and undoing everything stops at the first state.
#[semio_framework_async_macros::async_test]
async fn a_new_edit_after_undo_discards_redo_and_undo_stops_at_the_start() {
    let fixture = fixture();
    let steps = fixture["sequence"]["steps"].as_array().expect("sequence steps");
    let mut app = app();
    let initial = state(&app);
    for step in steps {
        assert!(apply_op(&mut app, step));
    }
    undo(&mut app);
    undo(&mut app);
    let branch_point = state(&app);
    assert!(apply_op(&mut app, &fixture["sequence"]["interleavedEdit"]), "the interleaved edit publishes");
    let branched = state(&app);
    assert_ne!(branched, branch_point);
    redo(&mut app);
    assert_eq!(state(&app), branched, "the discarded redo branch cannot come back");
    for _ in 0..steps.len() + 3 {
        undo(&mut app);
    }
    assert_eq!(state(&app), initial, "undo past the start stops at the initial stock");
}

/// 🔁️ A refused or unchanged edit leaves the history untouched: the next undo reverts the last real edit, not the refusal.
#[semio_framework_async_macros::async_test]
async fn refused_edits_leave_no_history_entry() {
    let mut app = app();
    let initial = state(&app);
    assert!(patch(&mut app, "width", Some(1.5), None));
    let edited = state(&app);
    for (field, number) in [("width", 0.0), ("width", -1.0), ("width", 1.5), ("radius", 2.0), ("posW", 1.0)] {
        assert!(!patch(&mut app, field, Some(number), None), "{field} = {number}");
        assert_eq!(state(&app), edited);
    }
    undo(&mut app);
    assert_eq!(state(&app), initial, "one undo reverts the only real edit");
}

//#endregion 🔖️History

//#region 🔖️Mutations
/// 🧬️ Every fixture mutation reports the declared status and code, touches exactly the declared diff members and leaves every other member alone.
#[semio_framework_async_macros::async_test]
async fn mutations_report_their_declared_outcome_and_touch_only_declared_members() {
    let fixture = fixture();
    let base = base_of(&fixture);
    for group in ["resize", "move"] {
        for row in fixture["mutations"][group].as_array().expect("rows") {
            let mutation = mutation_of(row);
            let (diff, messages) = raised(&mutation, &base);
            let name = &row["name"];
            let declared: Vec<String> = row["touches"].as_array().expect("touches").iter().map(|value| value.as_str().expect("member").to_string()).collect();
            let mut declared_sorted = declared.clone();
            declared_sorted.sort();
            assert_eq!(touched(&diff), declared_sorted, "{name}: diff members");
            let codes: Vec<&str> = messages.iter().map(|(_, code)| code.as_str()).collect();
            match row["code"].as_str() {
                Some(code) => assert_eq!(codes, [code], "{name}: diagnostics"),
                None => assert!(codes.is_empty(), "{name}: no diagnostics, found {codes:?}"),
            }
            let (after, _) = protocol::apply_mutation(&base, &mutation).expect("a rejected mutation still applies as an empty diff");
            match row["status"].as_str().expect("status") {
                "applied" => assert_ne!(after, base, "{name}: applied changes the snapshot"),
                _ => assert_eq!(after, base, "{name}: nothing changes"),
            }
        }
    }
}

/// ↩️ Every applied fixture mutation inverts to the exact base, replays to the exact result after the inverse (redo), and satisfies the inverse-sum law.
#[semio_framework_async_macros::async_test]
async fn applied_mutations_invert_replay_and_satisfy_the_inverse_sum_law() {
    let fixture = fixture();
    let base = base_of(&fixture);
    for group in ["resize", "move"] {
        for row in fixture["mutations"][group].as_array().expect("rows") {
            if row["status"].as_str() != Some("applied") {
                continue;
            }
            let mutation = mutation_of(row);
            let (after, _) = protocol::apply_mutation(&base, &mutation).expect("forward");
            let inverse = <Process3dMutation as protocol::ColdMutation<Process3dSnapshot>>::inverse(&mutation, &base).expect("inverse");
            let mut restored = after.clone();
            for step in &inverse {
                restored = protocol::apply_mutation(&restored, step).expect("inverse step").0;
            }
            assert_eq!(restored, base, "{}: undo", row["name"]);
            let (redone, _) = protocol::apply_mutation(&restored, &mutation).expect("redo");
            assert_eq!(redone, after, "{}: redo", row["name"]);
            protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&mutation, &base).await;
        }
    }
}

/// 🔗️ A resize whose composed child handle is stale restores the stale handle on undo: the inverse carries the child replacement exactly when the base was not content-addressed.
#[semio_framework_async_macros::async_test]
async fn resize_inverse_restores_a_stale_child_handle() {
    let mut base = snapshot_with(WorkingSolid::Box { width: 1.0, depth: 1.0, height: 1.0 });
    base.stock_solid = semio_s_artifact_process_process3d_model::snapshot::working_solid_child_handle("rebound", &base.stock_payload.solid);
    let resize: Process3dMutation = semio_framework_pack_json::from_json_str(&serde_json::json!({ "mutation": "resizeStock", "field": "width", "size": 2.0 }).to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("resize");
    let inverse = <Process3dMutation as protocol::ColdMutation<Process3dSnapshot>>::inverse(&resize, &base).expect("inverse");
    assert_eq!(inverse.len(), 2, "the resize inverse plus the child replacement");
    let (after, _) = protocol::apply_mutation(&base, &resize).expect("forward");
    let restored = inverse.iter().fold(after, |snapshot, step| protocol::apply_mutation(&snapshot, step).expect("step").0);
    assert_eq!(restored, base);
    let fresh = snapshot_with(WorkingSolid::Box { width: 1.0, depth: 1.0, height: 1.0 });
    assert_eq!(<Process3dMutation as protocol::ColdMutation<Process3dSnapshot>>::inverse(&resize, &fresh).expect("inverse").len(), 1, "a content-addressed base needs no child replacement");
}

/// 🚫️ A non-finite or non-positive size and a non-finite pose are rejected by the mutation itself, not only by the inspector in front of it.
#[semio_framework_async_macros::async_test]
async fn the_mutations_guard_their_own_constraints() {
    let base = snapshot_with(WorkingSolid::Box { width: 1.0, depth: 1.0, height: 1.0 });
    for size in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0.0, -0.0, -1.0] {
        let mut resize: Process3dMutation = semio_framework_pack_json::from_json_str(&serde_json::json!({ "mutation": "resizeStock", "field": "width", "size": 2.0 }).to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("resize");
        if let Process3dMutation::ResizeStock(value) = &mut resize {
            value.size = size;
        }
        let (diff, messages) = raised(&resize, &base);
        assert!(touched(&diff).is_empty(), "size {size}");
        assert_eq!(messages.iter().map(|(_, code)| code.as_str()).collect::<Vec<_>>(), ["mutation.invalid-value"], "size {size}");
        assert_eq!(protocol::apply_mutation(&base, &resize).expect("applies").0, base, "size {size}");
    }
    for index in 0..7 {
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let mut moved: Process3dMutation = semio_framework_pack_json::from_json_str(&serde_json::json!({ "mutation": "moveStock", "newPose": { "position": [1.0, 2.0, 3.0], "axis": [0.0, 0.0, 1.0], "angle": 0.5 } }).to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("move");
            if let Process3dMutation::MoveStock(value) = &mut moved {
                match index {
                    0..=2 => value.new_pose.position[index] = bad,
                    3..=5 => value.new_pose.axis[index - 3] = bad,
                    _ => value.new_pose.angle = bad,
                }
            }
            let (diff, messages) = raised(&moved, &base);
            assert!(touched(&diff).is_empty(), "pose slot {index} = {bad}");
            assert_eq!(messages.iter().map(|(_, code)| code.as_str()).collect::<Vec<_>>(), ["mutation.invariant"], "pose slot {index} = {bad}");
            assert_eq!(protocol::apply_mutation(&base, &moved).expect("applies").0, base, "pose slot {index} = {bad}");
        }
    }
}

/// 🧩️ Resize and move touch disjoint document members, so applying them in either order reaches the same snapshot.
#[semio_framework_async_macros::async_test]
async fn resize_and_move_commute() {
    let fixture = fixture();
    let base = base_of(&fixture);
    let resize = mutation_of(&fixture["mutations"]["resize"][0]);
    let moved = mutation_of(&fixture["mutations"]["move"][0]);
    let forward = protocol::apply_mutation(&protocol::apply_mutation(&base, &resize).expect("resize").0, &moved).expect("move").0;
    let backward = protocol::apply_mutation(&protocol::apply_mutation(&base, &moved).expect("move").0, &resize).expect("resize").0;
    assert_eq!(forward, backward);
}
//#endregion 🔖️Mutations
