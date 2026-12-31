//! 🎮️ Mounted Process3d interaction laws across the document, viewport and configuration lanes.

#![recursion_limit = "512"]

use semio_s_artifact_process_process3d_harness as context;

use context::{
    app, app_with_registry, dispatch, dispatch_with_utility, main_window_measures, main_window_view,
    published_a_document_mutation, render as render_body, settled_dispatch, settled_dispatch_with_utility,
};
use pack::snapshot::ArtifactPack;
use semio_framework::{kernel::Effect, DslValue};
use semio_plugin::{artifact_app_laws, ArtifactEditor, PluginApp, WindowMeasure};
use semio_s_artifact_process_process3d_commands::{
    cursor::{set_cursor, step_cursor, step_cursor_back, step_cursor_forward},
    step::{add_step, set_step_enabled},
    stock::set_stock,
    sun::toggle_sun,
    workshop::add_workshop_machine,
    world::world_pointer_down,
};
use semio_s_artifact_process_process3d_editor::{Process3dCommand, Process3dPlayApp, PROCESS_3D_PLAY_BODY_MAIN};
use semio_s_artifact_process_process3d_kit::{
    axis_angle_from_up_to, editor::process3d::terminology::process3d_labels, installed_catalogs,
    process_json_envelope_is_bounded, PROCESS_CONTRIBUTION_MAX_BYTES, PROCESS_CONTRIBUTION_MAX_DEPTH,
    PROCESS_CONTRIBUTION_MAX_ITEMS, PROCESS_CONTRIBUTION_MAX_STRING_BYTES,
};
use semio_s_artifact_process_process3d_model::snapshot::{MachineCatalog, Process3dSnapshot, WorkingSolid, WorkshopMachine};
use semio_s_artifact_process_process3d_modes::windows::workpiece;
use std::collections::HashMap;

//#region 🔖️CrossCutting
#[semio_framework_async_macros::async_test]
async fn labels_resolve_native_by_default_and_in_german() {
    let english = semio_plugin::ViewModel { locale: semio_ui_locale::Locale::En, ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    assert_eq!(process3d_labels(&english).stock.as_str(), "Stock");
    let german = semio_plugin::ViewModel { locale: semio_ui_locale::Locale::De, ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::De, semio_ui_locale::Terminology::Native) };
    assert_eq!(process3d_labels(&german).stock.as_str(), "Rohteil");
}

/// ↩️ Ticket `26/09/01/PROCESS-END-TO-END`: `AddStep` dispatches a real `CreateStep` mutation
/// against the durable `step_payloads` timeline — the minted `steps` flow child gains a node,
/// so its content-addressed handle changes. Undo restores the pre-add handle; redo re-applies it.
#[semio_framework_async_macros::async_test]
async fn undo_after_add_step_restores_the_steps_handle() {
    let mut app = app();
    let before = app.snapshot().expect("snapshot").steps.clone();
    artifact_app_laws::assert_undo_redo_round_trip(&mut app.0, Process3dCommand::AddStep(add_step::AddStep { machine_id: "saw".into(), capability_id: "cut".into(), position: None }), |app| app.snapshot().expect("snapshot").steps == before, true, false, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx())
    .await;
}

#[semio_framework_async_macros::async_test]
async fn undo_after_add_workshop_machine_restores_previous_machine_count() {
    let mut app = app();
    let before = app.snapshot().expect("snapshot").workshop.machines.len();
    artifact_app_laws::assert_undo_redo_round_trip(&mut app.0, Process3dCommand::AddWorkshopMachine(add_workshop_machine::AddWorkshopMachine { catalog_id: "metal".into(), machine_id: "chopSaw".into() }), |app| app.snapshot().expect("snapshot").workshop.machines.len(), before, before + 1, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx())
    .await;
}

/// 🧬️ Swapping the stock kind resets the whole document (stock + cleared timeline), which has no
/// in-history mutation (a whole-snapshot variant is banned outright). The mounted operation
/// publishes a typed document load, which the in-process harness does not apply to its own store.
#[semio_framework_async_macros::async_test]
async fn arg_form_set_stock_emits_ops_reading_kind_arg() {
    let mut app = app();
    let result = dispatch(&mut app, Process3dCommand::SetStock(set_stock::SetStock { kind: "cylinder".into(), material: None }));
    assert!(result.mutations.is_empty(), "setStock replaces the whole document via an effect, not in-history mutations");
    let (pack, origin) = result.requested_effects.iter().find_map(|effect| match effect {
        Effect::LoadOperationDocument { pack, origin, .. } => Some((pack, origin)),
        _ => None,
    }).expect("setStock must publish a typed document load");
    assert!(origin.receiver > 0 && origin.attempt > 0, "document load retains its typed operation origin");
    let document = <Process3dSnapshot as ArtifactPack>::decode_pack(pack).expect("decode loaded document pack");
    let expected_solid = semio_s_artifact_process_process3d_model::snapshot::brep_child_handle("stock", &semio_s_artifact_process_process3d_model::snapshot::brep_snapshot_for_working_solid(&WorkingSolid::Cylinder { radius: 0.3, height: 1.0 }));
    assert_eq!(document.stock_solid, expected_solid, "setStock kind=cylinder must swap the stock solid to the real cylinder-content handle");
    let cleared_steps = semio_s_artifact_process_process3d_model::snapshot::flow_child_handle(&semio_s_artifact_process_process3d_model::snapshot::flow_snapshot_for_steps(&[], &Default::default()));
    assert_eq!(document.steps, cleared_steps, "swapping stock resets the step timeline");
}

/// 🌉️ `WorldPointerDown` dispatches `insert_step_mutations` → a real `CreateStep` mutation
/// against `step_payloads`, appended at the resolved-up-to cursor (or the timeline end). This
/// asserts the command dispatches a mutation for a real world-space click.
#[semio_framework_async_macros::async_test]
async fn world_pointer_down_dispatches_a_mutation_for_a_real_click() {
    let mut app = app();
    let (_, receipt) = settled_dispatch_with_utility(&mut app, Process3dCommand::WorldPointerDown(world_pointer_down::WorldPointerDown { position: [1.0, 2.0, 3.0] }), "cut");
    assert!(published_a_document_mutation(&receipt), "worldPointerDown must still dispatch a mutation for a real click");
}

#[semio_framework_async_macros::async_test]
async fn world_pointer_down_resets_active_utility_to_select() {
    let mut app = app();
    let result = dispatch_with_utility(&mut app, Process3dCommand::WorldPointerDown(world_pointer_down::WorldPointerDown { position: [1.0, 2.0, 3.0] }), "cut");
    assert!(!result.requested_effects.iter().any(|effect| matches!(effect, Effect::SetActiveUtility { .. })), "placing a step commits its utility request as state, never as a one-shot host effect");
    assert_eq!(requested_utility(&mut app, workpiece::PROCESS_3D_PLAY_WINDOW_MAIN), Some(("select".into(), 1)), "placing a step commits the request to disengage the click-to-place utility");
}

/// 🌉️ Two distinct real clicks each dispatch their own `CreateStep`, appended in order.
#[semio_framework_async_macros::async_test]
async fn repeated_world_pointer_down_each_dispatch_a_mutation() {
    let mut app = app();
    let (_, first) = settled_dispatch_with_utility(&mut app, Process3dCommand::WorldPointerDown(world_pointer_down::WorldPointerDown { position: [1.0, 0.0, 0.0] }), "cut");
    let (_, second) = settled_dispatch_with_utility(&mut app, Process3dCommand::WorldPointerDown(world_pointer_down::WorldPointerDown { position: [2.0, 0.0, 0.0] }), "cut");
    assert!(published_a_document_mutation(&first) && published_a_document_mutation(&second), "each real click must dispatch its own mutation");
}

/// ⏱️ The replay cursor is view state: every cursor verb publishes the CONFIG lane only — never the document lane,
/// never a history row — and the document is unchanged after a whole replay session.
#[semio_framework_async_macros::async_test]
async fn stepping_the_replay_cursor_never_edits_the_document() {
    let mut app = app();
    let before = app.snapshot().expect("snapshot");
    for command in [
        Process3dCommand::StepCursorBack(step_cursor_back::StepCursorBack {}),
        Process3dCommand::StepCursorBack(step_cursor_back::StepCursorBack {}),
        Process3dCommand::StepCursorForward(step_cursor_forward::StepCursorForward {}),
        Process3dCommand::SetCursor(set_cursor::SetCursor { value: Some(1) }),
        Process3dCommand::StepCursor(step_cursor::StepCursor { delta: 2 }),
    ] {
        let (_, receipt) = settled_dispatch(&mut app, command);
        assert!(!published_a_document_mutation(&receipt), "a cursor move must never write the document: {:?}", receipt.lanes);
        assert!(receipt.lanes.contains(&semio_plugin::app::TypedOperationResultLane::Config), "a cursor move writes the viewer's config: {:?}", receipt.lanes);
    }
    assert_eq!(app.snapshot().expect("snapshot"), before, "a replay session leaves the document untouched");
}

#[semio_framework_async_macros::async_test]
async fn toggle_sun_round_trips_through_config_and_defaults_off() {
    let mut app = app();
    let measures = app.window_measures(&main_window_view()).await;
    let sun_group = |measures: &HashMap<String, Vec<WindowMeasure>>| {
        measures[workpiece::PROCESS_3D_PLAY_WINDOW_MAIN]
            .iter()
            .find_map(|measure| match measure {
                WindowMeasure::Group { id, children, .. } if id == "process3d-measure-sun" => Some(children.clone()),
                _ => None,
            })
            .expect("sun measure group")
    };
    let children = sun_group(&measures);
    assert!(children.iter().any(|measure| matches!(measure, WindowMeasure::Toggle { pressed, .. } if !*pressed)));
    dispatch(&mut app, Process3dCommand::ToggleSun(toggle_sun::ToggleSun {}));
    let measures = app.window_measures(&main_window_view()).await;
    let children = sun_group(&measures);
    assert!(children.iter().any(|measure| matches!(measure, WindowMeasure::Toggle { pressed, .. } if *pressed)));
}

#[semio_framework_async_macros::async_test]
async fn window_measures_surface_the_sun_group() {
    let mut app = app();
    let measures = main_window_measures(&mut app);
    assert_eq!(measures.len(), 1);
    assert!(matches!(&measures[0], WindowMeasure::Group { id, .. } if id == "process3d-measure-sun"));
}

#[semio_framework_async_macros::async_test]
async fn an_unknown_body_key_renders_a_diagnostic_instead_of_panicking() {
    let mut app = app();
    assert!(render_body(&mut app, "process3d.play.nope").contains("Unknown body"));
}

#[semio_framework_async_macros::async_test]
async fn window_body_accepts_the_framework_instance_suffix() {
    let mut app = app();
    let body_key = format!("{}:{}", PROCESS_3D_PLAY_BODY_MAIN, workpiece::PROCESS_3D_PLAY_WINDOW_MAIN);
    let rendered = render_body(&mut app, &body_key);
    let scene = semio_plugin::artifact_app_laws::decode_fixture_scene_with_lanes::<semio_plugin::World3dScene>(&rendered).expect("window-instance body renders the process world");
    let instances: serde_json::Value = serde_json::from_str(&scene.instances_json).unwrap();
    assert!(!instances.as_array().unwrap().is_empty());
}

/// 🧪️ The registry-enforced app must accept every declared manifest action id without a kind-
/// discipline error — proves the `app_commands!` rows and the manifest's `.operation`/`.shell_action`/
/// `.action_with` declarations stay in sync.
#[semio_framework_async_macros::async_test]
async fn registry_enforced_app_accepts_a_declared_operation_action() {
    let mut app = app_with_registry();
    let (_, receipt) = settled_dispatch(&mut app, Process3dCommand::AddStep(add_step::AddStep { machine_id: "saw".into(), capability_id: "cut".into(), position: None }));
    assert!(published_a_document_mutation(&receipt), "a declared operation action must reach the document lane");
}

/// 🙈️ LAW: `setStepEnabled` — the step row's eye — is idempotent by value: the value the row's target asks for publishes
/// one document edit, replaying it publishes none and leaves the step exactly as the first dispatch set it; a dispatch
/// without its value is refused at the command boundary, never defaulted into a flip.
#[semio_framework_async_macros::async_test]
async fn set_step_enabled_is_idempotent_by_value_and_refuses_a_missing_value() {
    let mut app = app_with_registry();
    settled_dispatch(&mut app, Process3dCommand::AddStep(add_step::AddStep { machine_id: "saw".into(), capability_id: "cut".into(), position: None }));
    let step = app.snapshot().expect("snapshot with the added step").step_payloads.last().cloned().expect("the added step");
    let bare = DslValue::object([("id".to_string(), DslValue::String(step.id.clone()))]);
    assert!(<Process3dPlayApp as ArtifactEditor>::command_from_action("setStepEnabled", &mut Some((bare).clone()), &mut None).is_err(), "setStepEnabled without its value must be refused");
    let command = || Process3dCommand::SetStepEnabled(set_step_enabled::SetStepEnabled { id: step.id.clone(), enabled: !step.enabled });
    let (_, first) = settled_dispatch(&mut app, command());
    assert!(published_a_document_mutation(&first), "setStepEnabled with the inverse value is one document edit");
    let set = app.snapshot().expect("snapshot after the first set");
    assert_eq!(set.step_payloads.iter().find(|entry| entry.id == step.id).map(|entry| entry.enabled), Some(!step.enabled), "the step reaches the value the row asked for");
    let (_, replay) = settled_dispatch(&mut app, command());
    assert!(!published_a_document_mutation(&replay), "replaying setStepEnabled with the same value publishes no second edit");
    assert_eq!(app.snapshot().expect("snapshot after the replay"), set, "replaying setStepEnabled with the same value leaves the document unchanged");
}
//#endregion 🔖️CrossCutting

//#region 🔖️BehaviorTests
#[semio_framework_async_macros::async_test]
async fn face_drag_orients_box_along_normal() {
    let (axis, angle) = axis_angle_from_up_to([0.0, 1.0, 0.0]);
    assert!((angle - std::f64::consts::FRAC_PI_2).abs() < 1e-9);
    assert!((axis[0] - (-1.0)).abs() < 1e-9 && axis[1].abs() < 1e-9 && axis[2].abs() < 1e-9);
}

#[semio_framework_async_macros::async_test]
async fn face_drag_degenerate_antiparallel_normal_does_not_panic() {
    let (_, angle) = axis_angle_from_up_to([0.0, 0.0, -1.0]);
    assert!((angle - std::f64::consts::PI).abs() < 1e-9);
}

#[semio_framework_async_macros::async_test]
async fn process_machine_contributions_are_configuration_owned() {
    use semio_framework::{ProgramContributionEntry, TopicContribution};
    let machine = WorkshopMachine { id: "hot-saw".into(), label: "Hot Saw".into(), icon_id: "scissors".into(), catalog_id: None, capabilities: vec![] };
    let entry = ProgramContributionEntry {
        plugin_id: "process-module-test".into(),
        topic_contribution: Some(TopicContribution::new(
            "process.machines",
            DslValue::object([
                ("appId".to_string(), DslValue::String("process3d-play".to_string())),
                ("moduleId".to_string(), DslValue::String("hot-catalog".to_string())),
                ("label".to_string(), DslValue::String("Hot Catalog".to_string())),
                ("iconId".to_string(), DslValue::String("wrench".to_string())),
                ("machinesJson".to_string(), DslValue::String(semio_framework_pack_json::to_json_string(&vec![machine]))),
            ]),
        )),
    };
    let json = semio_framework_pack_json::to_json_string(&vec![entry]);
    assert!(installed_catalogs(&[semio_s_artifact_process_process3d_config::SharedUtf8::from(json)]).iter().any(|catalog| catalog.catalog_id() == "hot-catalog"));
    assert!(!installed_catalogs(&[]).iter().any(|catalog| catalog.catalog_id() == "hot-catalog"));
}

#[semio_framework_async_macros::async_test]
async fn process_contribution_envelope_accepts_exact_limits_and_rejects_plus_one() {
    let raw_max = format!("{{}}{}", " ".repeat(PROCESS_CONTRIBUTION_MAX_BYTES - 2));
    assert!(process_json_envelope_is_bounded(&raw_max));
    assert!(!process_json_envelope_is_bounded(&(raw_max + " ")));

    let depth_max = format!("{}0{}", "[".repeat(PROCESS_CONTRIBUTION_MAX_DEPTH), "]".repeat(PROCESS_CONTRIBUTION_MAX_DEPTH));
    assert!(process_json_envelope_is_bounded(&depth_max));
    let depth_plus_one = format!("{}0{}", "[".repeat(PROCESS_CONTRIBUTION_MAX_DEPTH + 1), "]".repeat(PROCESS_CONTRIBUTION_MAX_DEPTH + 1));
    assert!(!process_json_envelope_is_bounded(&depth_plus_one));

    let string_max = format!("\"{}\"", "x".repeat(PROCESS_CONTRIBUTION_MAX_STRING_BYTES));
    assert!(process_json_envelope_is_bounded(&string_max));
    let string_plus_one = format!("\"{}\"", "x".repeat(PROCESS_CONTRIBUTION_MAX_STRING_BYTES + 1));
    assert!(!process_json_envelope_is_bounded(&string_plus_one));

    let items_max = format!("[{}]", vec!["0"; PROCESS_CONTRIBUTION_MAX_ITEMS - 1].join(","));
    assert!(process_json_envelope_is_bounded(&items_max));
    let items_plus_one = format!("[{}]", vec!["0"; PROCESS_CONTRIBUTION_MAX_ITEMS].join(","));
    assert!(!process_json_envelope_is_bounded(&items_plus_one));
}
//#endregion 🔖️BehaviorTests

//#region 🔖️ArmedPlacementCommit
/// 🌐️ The view exactly as the browser shell sends it: the utility rides `activeUtilityByWindowId` for the window instance.
fn browser_view(utility: &str) -> semio_plugin::ViewModel {
    let window = workpiece::PROCESS_3D_PLAY_WINDOW_MAIN;
    serde_json::from_value(serde_json::json!({
        "activeModeId": "edit",
        "activeUtilityByWindowId": { window: utility },
        "activeUtilityId": utility,
        "locale": "en",
        "terminology": "native",
        "windowId": window,
        "focusedWindowId": window,
        "windowInstances": [{ "id": window, "windowKindId": window }],
    })).expect("browser view")
}

/// 🎯️ A context capability action selects its hit piece before placement.
#[semio_framework_async_macros::async_test]
async fn contextual_capability_arms_on_the_hit_piece() {
    let mut app = app_with_registry();
    let snapshot = app.snapshot().unwrap();
    let piece = semio_s_artifact_process_process3d_model::snapshot::process3d_append_input(&snapshot);
    let args = DslValue::from(&serde_json::json!({"machineId": "saw", "capabilityId": "cut", "pieceId": piece}));
    let metadata = semio_plugin::ActionMeta { view_state: Some(std::sync::Arc::new(browser_view("select"))), ..artifact_app_laws::meta("local") };
    let admitted = semio_framework_async::poll::resolve_ready(artifact_app_laws::dispatch_fixture_action(&mut app.0, "placeCapability", Some(args), &metadata, &mut artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close)).expect("dispatch");
    let result = semio_framework_async::poll::resolve_ready(artifact_app_laws::settle_framework_reserved_admission(&mut app.0, admitted, app.1.cx())).expect("settle");
    assert!(result.requested_effects.iter().any(|effect| matches!(effect, Effect::SetActiveUtility { utility_id, .. } if utility_id == workpiece::placement::PLACE_CAPABILITY_UTILITY)));
    context::settle(&mut app);
    let rendered = context::render_with_view(&mut app, PROCESS_3D_PLAY_BODY_MAIN, &browser_view("select"));
    let scene = artifact_app_laws::decode_fixture_scene_with_lanes::<semio_plugin::World3dScene>(&rendered).unwrap();
    let selection: serde_json::Value = serde_json::from_str(&scene.selection_json).unwrap();
    assert_eq!(selection["ids"], serde_json::json!([piece]));
    let invalid = DslValue::from(&serde_json::json!({"machineId": "saw", "capabilityId": "cut", "pieceId": "missing#0"}));
    let admitted = semio_framework_async::poll::resolve_ready(artifact_app_laws::dispatch_fixture_action(&mut app.0, "placeCapability", Some(invalid), &metadata, &mut artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close)).expect("dispatch invalid target");
    let result = semio_framework_async::poll::resolve_ready(artifact_app_laws::settle_framework_reserved_admission(&mut app.0, admitted, app.1.cx())).expect("settle invalid target");
    assert!(result.requested_effects.is_empty());
}

/// 🧲️ Browser path: Catalogue "Place capability" arms the saw cut, then ONE viewport press commits exactly one enabled Cut
/// step from machine saw / capability cut, through the registry-backed action bridge, with the viewer's replay cursor at `cursor`.
fn armed_generic_saw_cut_commits_one_enabled_cut_step(cursor: Option<Option<u64>>, hover_first: bool, overlap: bool) {
    use semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure;
    let mut app = app_with_registry();
    let before = app.snapshot().expect("published snapshot").step_payloads.len();
    let window_id = workpiece::PROCESS_3D_PLAY_WINDOW_MAIN.to_string();
    let act_with = |app: &mut context::Process3dApp, utility: &str, verb: &str, values: serde_json::Value, settle: bool| {
        let args = semio_framework_pack_json::from_json_str::<DslValue>(&values.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let metadata = semio_plugin::ActionMeta { view_state: Some(std::sync::Arc::new(browser_view(utility))), ..artifact_app_laws::meta("local") };
        let admitted = semio_framework_async::poll::resolve_ready(artifact_app_laws::dispatch_fixture_action(&mut app.0, verb, Some(args), &metadata, &mut artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close)).expect("dispatch action");
        let mut result = semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0, admitted, app.1.cx())).expect("settle reserved action");
        let receipt = settle.then(|| context::settle(app));
        if let Some(receipt) = &receipt { result.requested_effects.extend(receipt.effects.iter().cloned()); }
        (result, receipt)
    };
    let act = |app: &mut context::Process3dApp, utility: &str, verb: &str, values: serde_json::Value| { let (result, receipt) = act_with(app, utility, verb, values, true); (result, receipt.expect("settled")) };
    if let Some(value) = cursor {
        act(&mut app, "select", "setCursor", serde_json::json!({"value": value.map(|value| value.min(before as u64))}));
    }
    let (result, receipt) = act(&mut app, "select", "placeCapability", serde_json::json!({"machineId": "saw", "capabilityId": "cut"}));
    assert!(!published_a_document_mutation(&receipt), "arming writes no document mutation");
    assert!(result.requested_effects.iter().any(|effect| matches!(effect, Effect::SetActiveUtility { window_id: id, utility_id } if *id == window_id && utility_id == workpiece::placement::PLACE_CAPABILITY_UTILITY)), "arming hands the host SetActiveUtility(placeCapability)");
    let armed = workpiece::placement::PLACE_CAPABILITY_UTILITY;
    if hover_first {
        assert!(act_with(&mut app, armed, "worldPointerMove", serde_json::json!({"pane": "", "position": [0.0, 0.0, 0.5]}), !overlap).1.is_none_or(|receipt| !published_a_document_mutation(&receipt)), "hover is local");
    }
    let (mut result, receipt) = act(&mut app, armed, "worldPointerDown", serde_json::json!({"pane": "", "position": [0.0, 0.0, 0.5], "shiftKey": false, "ctrlKey": false, "metaKey": false}));
    result.requested_effects.extend(receipt.effects.iter().cloned());
    assert!(published_a_document_mutation(&receipt), "the armed press commits a document mutation");
    assert!(receipt.lanes.contains(&semio_plugin::app::TypedOperationResultLane::Config), "the commit publishes its utility request on the config lane");
    assert!(!result.requested_effects.iter().any(|effect| matches!(effect, Effect::SetActiveUtility { .. })), "the commit disarms through committed state, not a host effect");
    assert_eq!(requested_utility(&mut app, workpiece::PROCESS_3D_PLAY_WINDOW_MAIN), Some(("select".into(), 1)), "the commit disarms back to select");
    let snapshot = app.snapshot().expect("published snapshot");
    assert_eq!(snapshot.step_payloads.len(), before + 1, "exactly one step is added");
    let added = snapshot.step_payloads.iter().filter(|step| step.origin.as_ref().is_some_and(|origin| (origin.machine_id.as_str(), origin.capability_id.as_str()) == ("saw", "cut"))).count();
    assert!(added >= 1);
    let step = &snapshot.step_payloads[cursor.flatten().map_or(before, |value| value.min(before as u64) as usize)];
    let origin = step.origin.as_ref().expect("origin");
    assert_eq!((origin.machine_id.as_str(), origin.capability_id.as_str()), ("saw", "cut"));
    assert!(step.enabled);
    assert!(matches!(step.measure, ProcessMeasure::Cut { .. }));
    assert!(receipt.history_patches.last().is_some_and(|patch| patch.can_undo && !patch.upserts.is_empty()), "the placement's history patch offers Undo to the shell: {:?}", receipt.history_patches);
    let history = render_body(&mut app, "framework.body.history");
    assert!(history_action_enabled(&history, "framework.history.undo"), "Undo stays offered after the placement");
    assert!(!history_action_enabled(&history, "framework.history.redo"), "nothing to redo yet");
    act(&mut app, "select", "undo", serde_json::json!({}));
    assert_eq!(app.snapshot().expect("published snapshot").step_payloads.len(), before, "undo takes the placement back");
    let history = render_body(&mut app, "framework.body.history");
    assert!(history_action_enabled(&history, "framework.history.redo"), "Redo is offered after the undo");
}

/// ↩️ Whether the history body offers the history action `key` as an enabled row, as the Actions panel reads it.
fn history_action_enabled(history: &str, key: &str) -> bool {
    fn find<'a>(node: &'a serde_json::Value, key: &str) -> Option<&'a serde_json::Value> {
        if node["key"].as_str() == Some(key) {
            return Some(node);
        }
        node["children"].as_array()?.iter().find_map(|child| find(child, key))
    }
    let tree: serde_json::Value = serde_json::from_str(history).expect("history body parses");
    find(&tree, key).is_some_and(|row| row["disabled"] == false)
}

#[semio_framework_async_macros::async_test]
async fn armed_generic_saw_cut_commits_one_enabled_cut_step_on_a_bare_viewport_press() {
    armed_generic_saw_cut_commits_one_enabled_cut_step(None, false, false);
}

#[semio_framework_async_macros::async_test]
async fn armed_generic_saw_cut_commits_after_hover_and_with_the_cursor_at_the_end() {
    armed_generic_saw_cut_commits_one_enabled_cut_step(Some(Some(u64::MAX)), true, false);
}

#[semio_framework_async_macros::async_test]
async fn armed_generic_saw_cut_commits_with_the_cursor_mid_timeline() {
    armed_generic_saw_cut_commits_one_enabled_cut_step(Some(Some(1)), true, false);
}

#[semio_framework_async_macros::async_test]
async fn armed_generic_saw_cut_commits_while_the_hover_move_is_still_in_flight() {
    armed_generic_saw_cut_commits_one_enabled_cut_step(None, true, true);
}
//#endregion 🔖️ArmedPlacementCommit

//#region 🔖️PlacementUtilityReturn
#[test]
fn catalogue_placement_captures_only_the_addressed_or_sole_workpiece() {
    let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("panel-placement-target.json")).unwrap();
    let command = Process3dCommand::PlaceCapability(semio_s_artifact_process_process3d_commands::world::place_capability::PlaceCapability { machine_id: "saw".into(), capability_id: "cut".into(), piece_id: None });
    let unrelated = Process3dCommand::WorldPointerDown(world_pointer_down::WorldPointerDown { position: [0.0; 3] });
    for case in cases {
        let windows: Vec<_> = case["windows"].as_array().unwrap().iter().map(|window| serde_json::json!({
            "id": window["id"], "windowKindId": if window["kind"] == "workpiece" { workpiece::PROCESS_3D_PLAY_WINDOW_MAIN } else { "other" }
        })).collect();
        let view: semio_plugin::ViewModel = serde_json::from_value(serde_json::json!({
            "activeModeId": "edit", "locale": "en", "terminology": "native", "windowId": case["windowId"], "windowInstances": windows
        })).unwrap();
        let target = <Process3dPlayApp as ArtifactEditor>::retained_window_transient_target(&command, Some(&view)).unwrap();
        assert_eq!(target.map(|(id, _)| id), case["target"].as_str(), "{}", case["name"]);
        assert!(target.is_none_or(|(_, kind)| kind == workpiece::PROCESS_3D_PLAY_WINDOW_MAIN));
        assert!(<Process3dPlayApp as ArtifactEditor>::retained_window_transient_target(&unrelated, Some(&view)).unwrap().is_none());
    }
}

#[semio_framework_async_macros::async_test]
async fn placement_session_belongs_to_the_addressed_workpiece() {
    let mut app = app_with_registry();
    let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("window-utilities.json")).unwrap();
    for case in cases {
        let view: semio_plugin::ViewModel = serde_json::from_value(serde_json::json!({
            "activeModeId": "edit", "locale": "en", "terminology": "native", "windowId": "left",
            "activeUtilityId": case["projected"], "activeUtilityByWindowId": {"left": case["left"], "right": case["right"]},
            "windowInstances": [{"id":"left","windowKindId":workpiece::PROCESS_3D_PLAY_WINDOW_MAIN},
                                {"id":"right","windowKindId":workpiece::PROCESS_3D_PLAY_WINDOW_MAIN}]
        })).unwrap();
        let engagements = app.window_engagements(&view).await;
        for (index, id) in ["left", "right"].iter().enumerate() {
            assert_eq!(engagements[*id].session_active, case["sessions"][index].as_bool());
        }
    }
}

/// 🎯️ The utility request the engagement of window instance `window_id` projects, as the shell reads it: `(utility, revision)`.
fn requested_utility(app: &mut context::Process3dApp, window_id: &str) -> Option<(String, u32)> {
    let view: semio_plugin::ViewModel = serde_json::from_value(serde_json::json!({
        "activeModeId": "edit", "locale": "en", "terminology": "native", "windowId": window_id, "focusedWindowId": window_id,
        "windowInstances": [{ "id": window_id, "windowKindId": workpiece::PROCESS_3D_PLAY_WINDOW_MAIN }],
    })).expect("probe view");
    let engagements = semio_framework_async::poll::resolve_ready(app.window_engagements(&view));
    engagements.get(window_id)?.requested_utility.as_ref().map(|request| (request.utility.clone(), request.revision))
}

#[semio_framework_async_macros::async_test]
async fn catalogue_panel_arms_the_sole_workpiece_and_publishes_its_transient() {
    let mut app = app_with_registry();
    let args = semio_framework_pack_json::from_json_str::<DslValue>(r#"{"machineId":"saw","capabilityId":"cut"}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let metadata = semio_plugin::ActionMeta { view_state: Some(std::sync::Arc::new(browser_view("select").for_panel())), ..artifact_app_laws::meta("local") };
    let admitted = semio_framework_async::poll::resolve_ready(artifact_app_laws::dispatch_fixture_action(&mut app.0, "placeCapability", Some(args), &metadata, &mut artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close)).expect("dispatch action");
    semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0, admitted, app.1.cx())).expect("settle reserved action");
    let receipt = context::settle(&mut app);
    assert!(receipt.effects.iter().any(|effect| matches!(effect, Effect::SetActiveUtility { window_id, utility_id } if window_id == workpiece::PROCESS_3D_PLAY_WINDOW_MAIN && utility_id == workpiece::placement::PLACE_CAPABILITY_UTILITY)));
    assert!(receipt.lanes.contains(&semio_plugin::app::TypedOperationResultLane::WindowTransient));
}

/// 🧭️ Publication order law: no host may observe a commit's window transient before its effect, so every durable and host lane precedes the ephemeral lanes. Arming publishes one effect and one placement-hover transient.
#[semio_framework_async_macros::async_test]
async fn a_commit_publishes_its_effect_page_before_its_window_transient_page() {
    let mut app = app_with_registry();
    let args = semio_framework_pack_json::from_json_str::<DslValue>(r#"{"machineId":"saw","capabilityId":"cut"}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let metadata = semio_plugin::ActionMeta { view_state: Some(std::sync::Arc::new(browser_view("select"))), ..artifact_app_laws::meta("local") };
    let admitted = semio_framework_async::poll::resolve_ready(artifact_app_laws::dispatch_fixture_action(&mut app.0, "placeCapability", Some(args), &metadata, &mut artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close)).expect("dispatch action");
    semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0, admitted, app.1.cx())).expect("settle reserved action");
    let receipt = context::settle(&mut app);
    let position = |wanted| receipt.lanes.iter().position(|lane| *lane == wanted);
    let effect = position(semio_plugin::app::TypedOperationResultLane::Effect).expect("arming publishes its SetActiveUtility effect page");
    let transient = position(semio_plugin::app::TypedOperationResultLane::WindowTransient).expect("arming publishes its placement-hover window transient page");
    assert!(effect < transient, "the effect page must be host-visible before the window transient page: {:?}", receipt.lanes);
}

/// 🎯️ Contract: every click-placement utility (Cut, Drill, Attach) commits exactly one step and hands the host `SetActiveUtility(select)`, exactly like the Catalogue Place capability.
fn utility_placement_returns_to_select(utility: &str) {
    let mut app = app_with_registry();
    let before = app.snapshot().expect("published snapshot").step_payloads.len();
    let args = semio_framework_pack_json::from_json_str::<DslValue>(r#"{"pane":"","position":[0.0,0.0,0.5],"shiftKey":false,"ctrlKey":false,"metaKey":false}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let metadata = semio_plugin::ActionMeta { view_state: Some(std::sync::Arc::new(browser_view(utility))), ..artifact_app_laws::meta("local") };
    let admitted = semio_framework_async::poll::resolve_ready(artifact_app_laws::dispatch_fixture_action(&mut app.0, "worldPointerDown", Some(args), &metadata, &mut artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close)).expect("dispatch action");
    let mut result = semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0, admitted, app.1.cx())).expect("settle reserved action");
    let receipt = context::settle(&mut app);
    result.requested_effects.extend(receipt.effects.iter().cloned());
    assert!(published_a_document_mutation(&receipt), "{utility}: the press commits a document mutation");
    assert_eq!(app.snapshot().expect("published snapshot").step_payloads.len(), before + 1, "{utility}: exactly one step is added");
    assert!(!result.requested_effects.iter().any(|effect| matches!(effect, Effect::SetActiveUtility { .. })), "{utility}: the return is committed state, not a host effect");
    assert_eq!(requested_utility(&mut app, workpiece::PROCESS_3D_PLAY_WINDOW_MAIN), Some(("select".into(), 1)), "{utility}: the commit returns the window to select");
}

#[semio_framework_async_macros::async_test]
async fn the_cut_utility_returns_to_select_after_placing() {
    utility_placement_returns_to_select("cut");
}

#[semio_framework_async_macros::async_test]
async fn the_drill_utility_returns_to_select_after_placing() {
    utility_placement_returns_to_select("drill");
}

#[semio_framework_async_macros::async_test]
async fn the_attach_utility_returns_to_select_after_placing() {
    utility_placement_returns_to_select("attach");
}

/// ⏳️ The retained path as the browser runs it: the press is admitted, its operation settles AFTER the call answered, and the view the shell captured at dispatch lists no (or a different) window instance. The disarm must still reach the host, whichever way the shell described the window.
fn deferred_placement_returns_to_select(utility: &str, view: serde_json::Value) {
    let mut app = app_with_registry();
    let args = semio_framework_pack_json::from_json_str::<DslValue>(r#"{"pane":"","position":[0.0,0.0,0.5],"shiftKey":false,"ctrlKey":false,"metaKey":false}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let view: semio_plugin::ViewModel = serde_json::from_value(view).expect("browser view");
    let probe_window = view.window_id.clone().expect("browser view window");
    let metadata = semio_plugin::ActionMeta { view_state: Some(std::sync::Arc::new(view)), ..artifact_app_laws::meta("local") };
    let admitted = semio_framework_async::poll::resolve_ready(artifact_app_laws::dispatch_fixture_action(&mut app.0, "worldPointerDown", Some(args), &metadata, &mut artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close)).expect("dispatch action");
    let mut result = semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0, admitted, app.1.cx())).expect("settle reserved action");
    let receipt = context::settle(&mut app);
    result.requested_effects.extend(receipt.effects.iter().cloned());
    assert!(published_a_document_mutation(&receipt), "{utility}: the deferred press still commits");
    assert_eq!(requested_utility(&mut app, &probe_window), Some(("select".into(), 1)), "{utility}: the deferred commit still returns the window to select");
}

#[semio_framework_async_macros::async_test]
async fn a_placement_commit_returns_to_select_when_the_window_instance_id_differs_from_its_kind() {
    let window = workpiece::PROCESS_3D_PLAY_WINDOW_MAIN;
    let instance = format!("{window}:1");
    deferred_placement_returns_to_select("cut", serde_json::json!({
        "activeModeId": "edit", "activeUtilityByWindowId": { instance.clone(): "cut" }, "activeUtilityId": "cut", "locale": "en", "terminology": "native",
        "windowId": instance, "activeWindowKindId": window, "focusedWindowId": instance, "windowInstances": [{ "id": instance, "windowKindId": window }],
    }));
}

//#endregion 🔖️PlacementUtilityReturn


/// 🧲️ Installed capability selection retargets a complete origin atomically.
#[test]
fn history_capability_selection_keeps_the_installed_machine_pair() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../🧪️tests/👥️two-human/capability-selection.json")).unwrap();
    for row in rows["cases"].as_array().unwrap() {
        assert_eq!(semio_s_artifact_process_process3d_kit::process3d_capability_row_id(row["machine"].as_str().unwrap(), row["capability"].as_str().unwrap()), row["id"].as_str().unwrap());
    }
    let mut snapshot = app().snapshot().expect("snapshot").clone();
    let mut cnc = { use semio_s_artifact_process_process3d_model::snapshot::MachineCatalog; semio_s_artifact_process_process3d_model::GenericCatalog.machines().remove(0) };
    cnc.id = "cnc".into(); cnc.capabilities.truncate(1); cnc.capabilities[0].id = "pocket".into();
    let mut drill = cnc.clone(); drill.id = "drill".into(); drill.capabilities[0].id = "bore".into();
    cnc.capabilities.push(drill.capabilities[0].clone());
    snapshot.workshop.machines = vec![cnc, drill];
    let origin = DslValue::object([("machineId".into(), DslValue::String("cnc".into())), ("capabilityId".into(), DslValue::String("pocket".into()))]);
    let draft = DslValue::object([("newOrigin".into(), origin)]);
    let pick = |kinds: &[String], row: &str, path: &str| <Process3dPlayApp as ArtifactEditor>::selection_reference_id(&snapshot, kinds, row, path, &draft);
    assert_eq!(pick(&["capability".into()], "capability:5:drillbore", "/newOrigin/capabilityId"), Some(("bore".into(), Some(("/newOrigin/machineId".into(), "drill".into())))));
    let create_draft = DslValue::object([("step".into(), DslValue::object([("origin".into(), draft.get("newOrigin").unwrap().clone())]))]);
    assert_eq!(<Process3dPlayApp as ArtifactEditor>::selection_reference_id(&snapshot, &["capability".into()], "capability:5:drillbore", "/step/origin/capabilityId", &create_draft), Some(("bore".into(), Some(("/step/origin/machineId".into(), "drill".into())))));
    assert_eq!(pick(&["capability".into()], "capability:3:cncbore", "/newOrigin/capabilityId"), Some(("bore".into(), Some(("/newOrigin/machineId".into(), "cnc".into())))));
    assert_eq!(pick(&["capability".into()], "capability:5:drillpocket", "/newOrigin/capabilityId"), None);
    assert_eq!(pick(&["capability".into()], "process3d-catalogue.drill.bore", "/newOrigin/capabilityId"), None);
    assert_eq!(pick(&["machine".into()], "machine:drill", "/newOrigin/machineId"), None);
    assert_eq!(pick(&["machine".into()], "machine:cnc", "/newOrigin/machineId"), Some(("cnc".into(), None)));
}

/// 📨️ Mounted Editor host events and shell notes preserve the document and settle on their own routes.
#[semio_framework_async_macros::async_test]
async fn editor_host_events_and_shell_note_settle_without_document_mutation() {
    use semio_plugin::artifact_app_laws::{dispatch_fixture_action, fixture_identity, meta, with_document_view};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("host-actions.json")).unwrap();
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let mut app = context::unseeded_app_with_registry();
    let mut identity = fixture_identity();
    let actor = meta("local");
    let before = with_document_view(&mut app.0, |view| (view.snapshot.clone(), view.history.commands.len())).await.expect("Editor document");
    for row in fixture["events"].as_array().unwrap() {
        let kind = row["kind"].as_str().unwrap();
        let args = DslValue::from(&serde_json::json!({ "windowId": workpiece::PROCESS_3D_PLAY_WINDOW_MAIN, "kind": kind }));
        let result = dispatch_fixture_action(&mut app.0, semio_framework::HOST_EVENT_ACTION_ID, Some(args), &actor, &mut identity, app.1.cx(), policy.maintenance).await;
        if let Some(code) = row["fault"].as_str() {
            assert_eq!(result.err().and_then(|failure| failure.primary_fault().map(|fault| fault.code.clone())), Some(semio_framework::FaultCode::new(code)), "{kind}");
        } else {
            assert!(result.unwrap_or_else(|fault| panic!("{kind}: {fault:?}")).mutations.is_empty());
        }
    }
    let after = with_document_view(&mut app.0, |view| (view.snapshot.clone(), view.history.commands.len())).await.expect("Editor document");
    assert_eq!(after, before);
    let note = &fixture["note"];
    let admitted = dispatch_fixture_action(&mut app.0, "noteShellCommand", Some(DslValue::from(note)), &actor, &mut identity, app.1.cx(), policy.maintenance).await.expect("shell note admission");
    let settled = semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0, admitted, app.1.cx()).await.expect("shell note settlement");
    assert!(settled.mutations.is_empty());
    let patch = app.0.render_ctx().history_patch(true).await.expect("history patch");
    let row = patch.upserts.iter().find(|row| row.action_id == note["commandId"].as_str().unwrap()).expect("shell note in Editor history");
    assert_eq!(row.label.resolve(semio_plugin::Terminology::Native, semio_plugin::Locale::En), note["label"]["en"].as_str().unwrap());
    assert_eq!(row.label.resolve(semio_plugin::Terminology::Native, semio_plugin::Locale::De), note["label"]["de"].as_str().unwrap());
    let snapshot = with_document_view(&mut app.0, |view| view.snapshot.clone()).await.expect("Editor document");
    assert_eq!(snapshot, before.0);
}

/// ⏱️ Public cursor actions move the mounted workpiece stepper and clamp at both timeline bounds.
#[semio_framework_async_macros::async_test]
async fn public_cursor_actions_step_and_clamp_the_mounted_editor() {
    let mut app = app_with_registry();
    for _ in 0..3 {
        if app.snapshot().expect("snapshot").step_payloads.len() >= 3 { break; }
        let (_, receipt) = settled_dispatch(&mut app, Process3dCommand::AddStep(add_step::AddStep { machine_id: "saw".into(), capability_id: "cut".into(), position: None }));
        assert!(published_a_document_mutation(&receipt));
    }
    let before = app.snapshot().expect("snapshot");
    let end = before.step_payloads.len();
    assert!((3..=1000).contains(&end));
    let cases: serde_json::Value = serde_json::from_str(include_str!("cursor-actions.json")).unwrap();
    let view = browser_view("select");
    for case in cases.as_array().unwrap() {
        let action = case["action"].as_str().unwrap();
        let args = DslValue::from(&case["args"]);
        let metadata = semio_plugin::ActionMeta { view_state: Some(std::sync::Arc::new(view.clone())), ..artifact_app_laws::meta("local") };
        let admitted = artifact_app_laws::dispatch_fixture_action(&mut app.0, action, Some(args), &metadata, &mut artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("cursor action");
        semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0, admitted, app.1.cx()).await.expect("cursor admission");
        let receipt = context::settle(&mut app);
        assert!(!published_a_document_mutation(&receipt), "{action}");
        let engagements = app.window_engagements(&view).await;
        let control = engagements.get(workpiece::PROCESS_3D_PLAY_WINDOW_MAIN).and_then(|engagement| engagement.control.as_ref()).expect("workpiece stepper");
        let semio_plugin::WindowEngagementControl::Stepper { value, min, max, .. } = control else { panic!("expected stepper") };
        let expected = match case["expected"].as_str().unwrap() { "end" => end, "end-1" => end - 1, number => number.parse().unwrap() };
        assert_eq!((*value, *min, *max), (expected as f64, Some(0.0), Some(end as f64)), "{action}");
    }
    assert_eq!(app.snapshot().expect("snapshot"), before);
}
