//! 🎓️ The Process3D tutorial state machine, headless: a recorded stock tour is validated, composed into UI state at any playhead, interpolated into camera poses, sliced into forward and backward ticks, and its recorded document edits are real Process3D mutations whose backwards operations restore the document. Driven by `🧫️fixtures/🎓️tutorial-stock-tour.json`, which the TypeScript oracle beside this file recomputes independently.

extern crate semio_os_kernel as protocol;

use semio_framework::onboarding::{compose_tutorial_ui, tutorial_camera_at, tutorial_slice, validate_tutorial, TutorialCameraState, TutorialDefinition, TutorialDocumentEventKind, TutorialUiChange};
use semio_s_artifact_process_process3d_model::snapshot::{Process3dSnapshot, WorkingSolid};
use semio_s_artifact_process_process3d_mutations::Process3dMutation;
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🎓️tutorial-stock-tour.json")).expect("tutorial fixture parses")
}

fn set_path(root: &mut Value, path: &str, value: &Value) {
    let mut node = root;
    let parts: Vec<&str> = path.split('.').collect();
    for part in &parts[..parts.len() - 1] {
        node = node.get_mut(*part).expect("path member");
    }
    node[parts[parts.len() - 1]] = value.clone();
}

fn parse(definition: &Value) -> Result<TutorialDefinition, serde_json::Error> {
    serde_json::from_value(definition.clone())
}

fn definition() -> TutorialDefinition {
    parse(&fixture()["definition"]).expect("the fixture definition decodes")
}

fn vector(value: &Value) -> [f64; 3] {
    let items = value.as_array().expect("vector");
    [items[0].as_f64().expect("x"), items[1].as_f64().expect("y"), items[2].as_f64().expect("z")]
}

fn floats(value: &Value) -> Value {
    match value {
        Value::Number(number) => Value::from(number.as_f64().expect("finite number")),
        Value::Array(items) => Value::Array(items.iter().map(floats).collect()),
        Value::Object(members) => Value::Object(members.iter().map(|(key, member)| (key.clone(), floats(member))).collect()),
        other => other.clone(),
    }
}

fn kind_of(change: &TutorialUiChange) -> String {
    serde_json::to_value(change).expect("change json")["kind"].as_str().expect("kind").to_string()
}

//#region 🔖️Definition
/// ✅️ The recorded tour is a valid, losslessly round-tripping tutorial.
#[semio_framework_async_macros::async_test]
async fn the_recorded_tour_is_valid_and_round_trips() {
    let definition = definition();
    validate_tutorial(&definition).expect("the fixture tour is structurally valid");
    let json = serde_json::to_value(&definition).expect("definition json");
    assert_eq!(parse(&json).expect("round trip"), definition);
    assert_eq!(definition.chapters.iter().map(|chapter| chapter.id.as_str()).collect::<Vec<_>>(), ["catalogue", "resize", "history"]);
    assert_eq!(serde_json::to_value(&definition.title).expect("title json"), fixture()["definition"]["title"], "the localized title keeps both languages");
}

/// 🚫️ Every structural violation of the fixture is rejected with a named track, and every malformed wire shape is rejected while decoding.
#[semio_framework_async_macros::async_test]
async fn invalid_and_malformed_tours_are_refused() {
    let fixture = fixture();
    for row in fixture["invalid"].as_array().expect("invalid rows") {
        let mut candidate = fixture["definition"].clone();
        set_path(&mut candidate, row["path"].as_str().expect("path"), &row["value"]);
        let decoded = parse(&candidate).unwrap_or_else(|error| panic!("{}: decodes, found {error}", row["name"]));
        assert!(validate_tutorial(&decoded).is_err(), "{}: must be refused", row["name"]);
    }
    for row in fixture["malformed"].as_array().expect("malformed rows") {
        let mut candidate = fixture["definition"].clone();
        set_path(&mut candidate, row["path"].as_str().expect("path"), &row["value"]);
        assert!(parse(&candidate).is_err(), "{}: must not decode", row["name"]);
    }
}
//#endregion 🔖️Definition

//#region 🔖️Playback
/// 🧮️ The UI state at every probed playhead is the base, then the deltas, with a snapshot replacing everything before it.
#[semio_framework_async_macros::async_test]
async fn ui_state_composes_at_every_playhead() {
    let fixture = fixture();
    let definition = definition();
    for row in fixture["ui"].as_array().expect("ui rows") {
        let state = compose_tutorial_ui(&definition, row["at"].as_f64().expect("at"));
        let expected_tabs: std::collections::BTreeMap<String, String> = row["panelTabs"].as_object().expect("tabs").iter().map(|(group, tab)| (group.clone(), tab.as_str().expect("tab").to_string())).collect();
        let actual_tabs: std::collections::BTreeMap<String, String> = state.active_panel_tab_by_group.clone().into_iter().collect();
        assert_eq!(actual_tabs, expected_tabs, "tabs at {}", row["at"]);
        assert_eq!(state.active_tool_id.as_deref(), row["activeTool"].as_str(), "tool at {}", row["at"]);
        assert_eq!(state.active_mode_id.as_deref(), row["activeMode"].as_str(), "mode at {}", row["at"]);
    }
    assert_eq!(compose_tutorial_ui(&definition, -10.0), compose_tutorial_ui(&definition, 0.0), "a playhead before the start composes the start state");
    assert_eq!(compose_tutorial_ui(&definition, 99_999.0), compose_tutorial_ui(&definition, 4000.0), "a playhead past the end composes the end state");
}

/// 🎥️ The camera pose is held before the first key, interpolated between keys and held after the last.
#[semio_framework_async_macros::async_test]
async fn the_camera_interpolates_between_keyframes_and_holds_at_both_ends() {
    let fixture = fixture();
    let definition = definition();
    for row in fixture["cameras"].as_array().expect("camera rows") {
        let expected = vector(&row["position"]);
        match tutorial_camera_at(&definition, "main", row["at"].as_f64().expect("at")).expect("the main window has a camera") {
            TutorialCameraState::Orbit { position, .. } => {
                for axis in 0..3 {
                    assert!((position[axis] - expected[axis]).abs() < 1e-9, "camera at {}: {position:?} vs {expected:?}", row["at"]);
                }
            }
            other => panic!("expected an orbit pose, found {other:?}"),
        }
    }
    assert!(tutorial_camera_at(&definition, "elsewhere", 100.0).is_none(), "a window without keyframes has no pose");
    match tutorial_camera_at(&definition, "main", -50.0) {
        Some(TutorialCameraState::Orbit { position, .. }) => assert_eq!(position, [3.0, -3.0, 2.0], "a playhead before the first key holds the first pose"),
        other => panic!("expected an orbit pose, found {other:?}"),
    }
}

/// ✂️ Forward ticks apply entries in time order and backward ticks in reverse, half-open at the origin; a snapshot crossed mid-tick is never flattened into deltas.
#[semio_framework_async_macros::async_test]
async fn slices_cross_the_playhead_in_both_directions() {
    let fixture = fixture();
    let definition = definition();
    for row in fixture["slices"].as_array().expect("slice rows") {
        let slice = tutorial_slice(&definition, row["from"].as_f64().expect("from"), row["to"].as_f64().expect("to"));
        assert_eq!(slice.forward, row["forward"].as_bool().expect("forward"), "{row}");
        let kinds: Vec<String> = slice.ui_changes.iter().map(kind_of).collect();
        let declared: Vec<String> = row["uiKinds"].as_array().expect("kinds").iter().map(|kind| kind.as_str().expect("kind").to_string()).collect();
        assert_eq!(kinds, declared, "{row}: ui");
        let at: Vec<u64> = slice.document.iter().map(|event| event.at).collect();
        let declared_at: Vec<u64> = row["documentAt"].as_array().expect("at").iter().map(|at| at.as_u64().expect("at")).collect();
        assert_eq!(at, declared_at, "{row}: document");
        assert!(slice.events.is_empty(), "{row}: the tour records no annotations");
    }
}

/// 🔁️ Playing a span forward then the same span backward visits the same entries mirrored, so a scrub back and forth is symmetric.
#[semio_framework_async_macros::async_test]
async fn forward_and_backward_slices_mirror_each_other() {
    let definition = definition();
    for (from, to) in [(0.0, 1500.0), (600.0, 3200.0), (0.0, 4000.0), (1200.0, 2800.0)] {
        let forward = tutorial_slice(&definition, from, to);
        let backward = tutorial_slice(&definition, to, from);
        let mirrored: Vec<String> = forward.ui_changes.iter().rev().map(kind_of).collect();
        assert_eq!(backward.ui_changes.iter().map(kind_of).collect::<Vec<_>>(), mirrored);
        let mirrored_at: Vec<u64> = forward.document.iter().rev().map(|event| event.at).collect();
        assert_eq!(backward.document.iter().map(|event| event.at).collect::<Vec<_>>(), mirrored_at);
    }
}
//#endregion 🔖️Playback

//#region 🔖️Document
/// 🧬️ The recorded document edit is a real Process3D resize: its forwards operation changes the stock to the recorded size and its backwards operation restores the exact document.
#[semio_framework_async_macros::async_test]
async fn the_recorded_edit_applies_and_reverts_as_process3d_mutations() {
    let fixture = fixture();
    let definition = definition();
    let base: Process3dSnapshot = semio_s_artifact_process_process3d_model::standards::v1::subsets::any::io::text::snapshot::default_document();
    let WorkingSolid::Box { width, .. } = &base.stock_payload.solid else { panic!("the default stock is a box") };
    assert_eq!(*width, fixture["baseWidth"].as_f64().expect("base width"));
    let TutorialDocumentEventKind::Edit { forwards, backwards, .. } = &definition.tracks.document[0].kind else { panic!("the first recorded document entry is an edit") };
    let decode = |operations: &[semio_framework::DslValue]| -> Vec<Process3dMutation> {
        operations
            .iter()
            .map(|operation| {
                let json: Value = serde_json::to_value(operation).expect("operation json");
                semio_framework_pack_json::from_json_str(&floats(&json).to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("a recorded operation is a Process3D mutation")
            })
            .collect()
    };
    let forward = decode(forwards);
    let backward = decode(backwards);
    let edited = forward.iter().fold(base.clone(), |snapshot, mutation| protocol::apply_mutation(&snapshot, mutation).expect("forwards applies").0);
    let WorkingSolid::Box { width: edited_width, .. } = &edited.stock_payload.solid else { panic!("still a box") };
    assert_eq!(*edited_width, 2.0);
    assert_ne!(edited, base);
    let restored = backward.iter().fold(edited, |snapshot, mutation| protocol::apply_mutation(&snapshot, mutation).expect("backwards applies").0);
    assert_eq!(restored.stock_payload, base.stock_payload, "backwards restores the authored stock");
    assert_eq!(restored.stock_pose, base.stock_pose, "a resize never moves the stock");
    assert_eq!(restored.stock_solid, semio_s_artifact_process_process3d_model::snapshot::working_solid_child_handle("stock", &restored.stock_payload.solid), "the composed child follows the authored solid");
    assert!(matches!(definition.tracks.document[1].kind, TutorialDocumentEventKind::Undo));
}
//#endregion 🔖️Document
