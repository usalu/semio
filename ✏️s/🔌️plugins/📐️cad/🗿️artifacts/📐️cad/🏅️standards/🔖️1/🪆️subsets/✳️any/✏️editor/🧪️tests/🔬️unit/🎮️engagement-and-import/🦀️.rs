//! 🎮️ Engagement and import tests of the CAD editor unit tests: the interaction sessions, window transient state and the spatial and OBJ imports. See [`super`].

use super::*;
use semio_framework_test_fixtures::fixture_path;

//#region 🔖️Engagement

fn spatial_scene_import_args() -> Value {
    let file_text = json!({
        "schema": "spatial.model",
        "revision": 1,
        "modelDefinitionId": "spatial.shape",
        "objects": [{
            "id": "object-engagement-reset",
            "label": "Engagement reset",
            "typology": "spatial.shape.primitive.box",
            "visible": true,
            "locked": false,
            "origin": [0.0, 0.0, 0.0],
            "primitives": []
        }]
    })
    .to_string();
    json!({ "payload": file_text, "name": "engagement-reset.spatial.json" })
}

#[semio_framework_async_macros::async_test]
async fn engagement_starts_box_interaction_session() {
    let app = CadPlayApp::default();
    let scene = default_document();
    let (emit, transient) = drive_engagement(&app, &scene, "engagementSubmit", Some(json!({ "pane": "shape" })), &CadConfig::default(), &typed("b")).expect("submit");
    assert!(emit.config_mutations.is_empty(), "starting an interaction is no config edit");
    assert!(cad_runtime_from(&CadConfig::default(), &transient).engagement_session.is_some(), "the window's transient holds the live session");
}

#[semio_framework_async_macros::async_test]
async fn engagement_submit_uses_the_authoritative_value_and_commits_the_sphere() {
    let raw = std::fs::read_to_string(fixture_path!("../../../⚙️engine/🕹️interaction/🧪️tests/🧫️fixtures/🔢️typed-values/🔣️.json")).expect("shared fixture");
    let fixture = semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(&raw, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("json"));
    let case = fixture.get("submitCases").and_then(DslValue::as_array).and_then(|cases| cases.first()).expect("sphere submit case");
    let interaction = case.get("interaction").and_then(DslValue::as_str).expect("interaction");
    let stale_draft = case.get("staleDraft").and_then(DslValue::as_str).expect("stale draft");
    let submitted_value = case.get("submitted").and_then(DslValue::as_str).expect("submitted input");
    let geometry = case.get("geometry").expect("expected geometry");
    let expected_radius = geometry.get("radius").and_then(DslValue::as_f64).expect("expected radius");
    let expected_extent = geometry.get("extent").and_then(DslValue::as_array).expect("expected physical extent");
    assert_eq!(expected_radius * 2.0, expected_extent.first().and_then(DslValue::as_f64).expect("sphere extent"));
    assert!(matches!(command_from_action("engagementSubmit", Some(&json!({ "pane": "shape" }))), CadCommand::EngagementSubmit(engagement_submit::EngagementSubmit { value: None, .. })), "an omitted value keeps programmatic confirmation semantics");
    assert!(matches!(command_from_action("engagementSubmit", Some(&json!({ "pane": "shape", "value": "" }))), CadCommand::EngagementSubmit(engagement_submit::EngagementSubmit { value: Some(value), .. }) if value.is_empty()), "an explicit empty value remains authoritative");
    let app = CadPlayApp::default();
    let scene = default_document();
    let config = CadConfig::default();
    let (_, started) = drive_engagement(&app, &scene, "startTool", Some(json!({ "pane": "shape", "tool": interaction })), &config, &CadWorldWindowTransient::default()).expect("start sphere");
    let (_, located) = drive_engagement(&app, &scene, "worldPointerDown", Some(json!({ "pane": "shape", "position": [0.0, 0.0, 0.0] })), &config, &started).expect("place sphere center");
    let mut stale = located;
    stale.engagement_input = stale_draft.to_string();
    let (emit, submitted) = drive_engagement(&app, &scene, "engagementSubmit", Some(json!({ "pane": "shape", "value": submitted_value })), &config, &stale).expect("submit exact host value");
    let runtime = cad_runtime_from(&config, &submitted);
    assert_eq!(runtime.last_finalized_interaction_id.as_deref(), Some(interaction), "submitted value must commit the selected sphere instead of consuming the stale draft");
    assert!(!emit.artifact_mutations.is_empty(), "the accepted diameter emits the sphere geometry transaction");
    let mutation_value = serde_json::to_value(semio_framework_value::ToValue::to_value(&emit.artifact_mutations)).expect("mutation value");
    assert!(mutation_value.to_string().contains(geometry.get("typology").and_then(DslValue::as_str).expect("sphere typology")), "the committed child mutation contains the fixture's physical sphere");
    assert!(mutation_value.to_string().contains(&expected_radius.to_string()) || mutation_value.to_string().contains(&expected_extent[0].as_f64().expect("sphere extent").to_string()), "the committed child mutation carries the fixture's expected sphere size");
}

#[semio_framework_async_macros::async_test]
async fn world_pointer_move_updates_live_preview_without_committing_or_emitting_mutations() {
    let app = CadPlayApp::default();
    let scene = default_document();
    let config = CadConfig::default();
    let (_, started) = drive_engagement(&app, &scene, "engagementSubmit", Some(json!({ "pane": "shape" })), &config, &typed("b")).expect("submit");
    let (emit, moved) = drive_engagement(&app, &scene, "worldPointerMove", Some(json!({ "pane": "shape", "position": [3.0, 4.0, 0.0] })), &config, &started).expect("move");
    assert!(emit.artifact_mutations.is_empty() && emit.config_mutations.is_empty() && emit.transaction.is_none(), "a pointer move is window state only");
    let runtime = cad_runtime_from(&config, &moved);
    let session = runtime.engagement_session.as_ref().expect("session still active");
    assert_eq!(session.state, "first_corner", "pointer.move must not change state");
    assert_eq!(session.context.0.get("cursor"), Some(&semio_framework_pack_json::to_dsl_value(&json!([3.0, 4.0, 0.0]))));
}

/// 🫧️ LAW (design §17.4): every engagement step that commits nothing — a keystroke, starting the interaction, a pointer
/// move, an abort — is the addressed window's transient alone: no config edit, no coalesce key, no document edit; a scene
/// import and an example switch reset the window's engagement.
#[semio_framework_async_macros::async_test]
async fn every_engagement_step_is_window_transient_state_never_config() {
    let app = CadPlayApp::default();
    let scene = default_document();
    let config = CadConfig::default();
    let window_only = |emit: &Emit<CadMutation, CadConfigMutation>, what: &str| {
        assert!(emit.config_mutations.is_empty(), "{what} is no config edit");
        assert!(emit.artifact_mutations.is_empty() && emit.transaction.is_none(), "{what} touches no document");
    };
    let (emit, typed_line) = drive_engagement(&app, &scene, "engagementInput", Some(json!({ "pane": "shape", "value": "b" })), &config, &CadWorldWindowTransient::default()).expect("keystroke");
    window_only(&emit, "a keystroke");
    assert_eq!(typed_line.engagement_input, "b");
    let (emit, started) = drive_engagement(&app, &scene, "engagementSubmit", Some(json!({ "pane": "shape" })), &config, &typed_line).expect("submit");
    window_only(&emit, "starting the interaction");
    assert!(started.engagement_session_json.is_some());
    let (emit, moved) = drive_engagement(&app, &scene, "worldPointerMove", Some(json!({ "position": [1.0, 2.0, 0.0] })), &config, &started).expect("move");
    window_only(&emit, "a pointer move");
    assert_ne!(moved.engagement_pointer_json, started.engagement_pointer_json, "the move updates the live session");
    let (emit, aborted) = drive_engagement(&app, &scene, "engagementAbort", None, &config, &moved).expect("abort");
    window_only(&emit, "an abort");
    assert!(aborted.engagement_session_json.is_none() && aborted.engagement_step == "Idle");
    let refused = drive_engagement(&app, &scene, "importCadFile", Some(spatial_scene_import_args()), &config, &started).err().expect("an inline spatial document is refused: it needs the archive import route");
    assert_eq!(refused.code.0, "cad.import.unreadable");
    let (emit, switched) = drive_engagement(&app, &scene, "setActiveExample", Some(json!({ "exampleId": "" })), &config, &started).expect("example switch");
    assert!(switched.engagement_session_json.is_none(), "an example switch resets the window's engagement");
    assert_eq!(emit.config_mutations.len(), 1, "the example switch records the active example in config");
}

/// 🚪️ LAW: Escape works one layer at a time — it ends the running tool and keeps the selection; with no tool running it
/// clears the selection.
#[semio_framework_async_macros::async_test]
async fn escape_ends_the_running_tool_and_without_one_clears_the_selection() {
    let app = CadPlayApp::default();
    let scene = default_document();
    let config = CadConfig::default();
    let (_, running) = drive_engagement(&app, &scene, "engagementSubmit", Some(json!({ "pane": "shape" })), &config, &typed("b")).expect("submit");
    let escape = |transient: &CadWorldWindowTransient| {
        let history = empty_history();
        let mut ctx = CadDispatchCtx::new(CadInteractionSnapshot { ids: vec!["object-a".into()], ..CadInteractionSnapshot::default() }, None, transient.clone());
        let emit = command_from_action("engagementAbort", None).dispatch(&ArtifactView::new(&scene, &history), &ConfigView { snapshot: &config, window: None }, &mut ctx).expect("escape");
        (emit, ctx.next_window_transient.take().unwrap_or_else(|| transient.clone()))
    };
    let (emit, ended) = escape(&running);
    assert!(ended.engagement_session_json.is_none() && emit.interaction_writes.is_empty(), "the tool ends and the selection stays");
    let (emit, _) = escape(&ended);
    assert!(matches!(emit.interaction_writes.as_slice(), [write] if write.targets.is_empty() && write.merge == protocol::MergeMode::Replace), "the selection clears");
}

/// 🔁️ LAW: repeat-last restarts the interaction the window last finalized. `📦️box.json` defaults to `point` mode, so the
/// line `d` selects the two-corner diagonal flow; `set.height` only records the height, and `Confirm` reaches `ready`, the
/// box's commit state.
#[semio_framework_async_macros::async_test]
async fn engagement_repeat_last_restarts_the_last_finalized_interaction() {
    let app = CadPlayApp::default();
    let mut scene = default_document();
    let config = CadConfig::default();
    let step = |scene: &CadSnapshot, action: &str, args: Option<Value>, transient: &CadWorldWindowTransient| drive_engagement(&app, scene, action, args, &config, transient).unwrap_or_else(|fault| panic!("{action}: {fault:?}"));
    let (_, mut transient) = step(&scene, "engagementSubmit", Some(json!({ "pane": "shape" })), &typed("b"));
    assert!(cad_runtime_from(&config, &transient).engagement_session.is_some());
    transient.engagement_input = "d".into();
    (_, transient) = step(&scene, "engagementSubmit", Some(json!({ "pane": "shape" })), &transient);
    for position in [json!([0.0, 0.0, 0.0]), json!([2.0, 3.0, 0.0])] {
        let (emit, next) = step(&scene, "worldPointerDown", Some(json!({ "pane": "shape", "position": position })), &transient);
        scene = apply_mutations(&scene, &emit.artifact_mutations);
        transient = next;
    }
    transient.engagement_input = "SetHeight2.5".into();
    (_, transient) = step(&scene, "engagementSubmit", Some(json!({ "pane": "shape" })), &transient);
    transient.engagement_input = "Confirm".into();
    let (emit, committed) = step(&scene, "engagementSubmit", Some(json!({ "pane": "shape" })), &transient);
    scene = apply_mutations(&scene, &emit.artifact_mutations);
    let runtime = cad_runtime_from(&config, &committed);
    assert!(runtime.engagement_session.is_none(), "box should have committed");
    assert_eq!(runtime.last_finalized_interaction_id.as_deref(), Some("primitive.box"));
    let (_, repeated) = step(&scene, "engagementRepeatLast", Some(json!({ "pane": "shape" })), &committed);
    let runtime = cad_runtime_from(&config, &repeated);
    let session = runtime.engagement_session.as_ref().expect("repeat-last should start a session");
    assert_eq!(session.interaction_id, "primitive.box");
}

/// 🤏️ LAW: pressing, dragging and letting go draws in one gesture: the press takes the first point, the release the last one
/// and commits. Letting go where the pointer was pressed leaves the tool waiting for its second click.
#[semio_framework_async_macros::async_test]
async fn a_drag_commits_on_release_and_a_click_does_not() {
    let mut app = new_app().await;
    let lines = pane_objects(&app, CadPaneId::Shape).await.len();
    let step = async |app: &mut CadFixtureApp, action: &str, args: Value| {
        let command = command_from_action(action, Some(&args));
        dispatch_original_fixture_command(&mut app.0, &command, &window_meta("cad-window-shape", shape::WINDOW_KIND_ID), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap_or_else(|fault| panic!("{action}: {fault:?}"));
        settle(app).await;
    };
    let at = |x: f64| json!({ "pane": "shape", "position": [x, 100.0, 0.0], "unitsPerPixel": 0.01 });
    step(&mut app, "engagementPossibleSelect", json!({ "pane": "shape", "possibleId": "curve.line" })).await;
    step(&mut app, "worldPointerDown", at(100.0)).await;
    step(&mut app, "worldPointerUp", at(100.0)).await;
    assert_eq!(pane_objects(&app, CadPaneId::Shape).await.len(), lines, "letting go where the pointer was pressed commits nothing");
    step(&mut app, "engagementAbort", json!({ "pane": "shape" })).await;
    step(&mut app, "engagementPossibleSelect", json!({ "pane": "shape", "possibleId": "curve.line" })).await;
    step(&mut app, "worldPointerDown", at(100.0)).await;
    step(&mut app, "worldPointerUp", at(104.0)).await;
    for _ in 0..4096 {
        if pane_objects(&app, CadPaneId::Shape).await.len() > lines {
            break;
        }
        step(&mut app, "previewResult", json!({ "windowId": "cad-window-shape" })).await;
        step(&mut app, "engagementSubmit", json!({ "pane": "shape" })).await;
    }
    assert_eq!(pane_objects(&app, CadPaneId::Shape).await.len(), lines + 1, "the release takes the last point and commits");
    close(&mut app);
}
/// 🚪️ LAW: `cancel`, typed or chosen, ends the tool completely, and saying it again puts no word into the action line.
#[semio_framework_async_macros::async_test]
async fn cancel_releases_the_tool_and_never_becomes_typed_text() {
    let app = CadPlayApp::default();
    let scene = default_document();
    let config = CadConfig::default();
    let choose = |possible: &str, transient: &CadWorldWindowTransient| drive_engagement(&app, &scene, "engagementPossibleSelect", Some(json!({ "pane": "shape", "possibleId": possible })), &config, transient).unwrap_or_else(|fault| panic!("{possible}: {fault:?}")).1;
    let started = choose("curve.line", &CadWorldWindowTransient::default());
    assert!(cad_runtime_from(&config, &started).engagement_session.is_some());
    let cancelled = choose("cancel", &started);
    let runtime = cad_runtime_from(&config, &cancelled);
    assert!(runtime.engagement_session.is_none(), "the tool is released");
    assert_eq!(runtime.engagement_step, "Idle", "the resting step, never a state name");
    let again = choose("cancel", &cancelled);
    assert_eq!(cad_runtime_from(&config, &again).engagement_input, "");
}
//#endregion 🔖️Engagement

//#region 🔖️Import
#[semio_framework_async_macros::async_test]
async fn import_spatial_modelspace_round_trips() {
    let payload = json!({
        "schema": "spatial.modelspace",
        "revision": 1,
        "activeModelDefinitionId": "spatial.shape",
        "models": [{
            "id": "spatial.shape",
            "model": {
                "schema": "spatial.model",
                "revision": 1,
                "objects": [{
                    "id": "object-imported",
                    "label": "Imported",
                    "typology": "spatial.shape.primitive.box",
                    "visible": true,
                    "locked": false,
                    "origin": [1.0, 2.0, 3.0],
                    "primitives": []
                }]
            }
        }]
    });
    let scene = scene_from_spatial_payload(&semio_framework_pack_json::to_dsl_value(&payload)).expect("scene");
    assert!(scene.shape_model.is_some(), "a real imported object must mint a shape-model child");
}

#[semio_framework_async_macros::async_test]
async fn an_inline_spatial_document_is_refused_by_name() {
    let app = CadPlayApp::default();
    let scene = default_document();
    let file_text = json!({
        "schema": "spatial.model",
        "revision": 1,
        "modelDefinitionId": "spatial.shape",
        "objects": [{
            "id": "object-loaded",
            "label": "Loaded",
            "typology": "spatial.shape.primitive.box",
            "visible": true,
            "locked": false,
            "origin": [1.0, 2.0, 3.0],
            "primitives": []
        }]
    })
    .to_string();
    let refused = drive_result(&app, &scene, "importCadFile", Some(json!({ "payload": file_text, "name": "cad.spatial.json" })), &CadConfig::default()).err().expect("an inline spatial document is refused: only the archive import route keeps its model and topology");
    assert_eq!(refused.code.0, "cad.import.unreadable");
}

/// 📥️ A single object file lands as ONE `insert-element` on the shape pane's model child (design §20.15); where no model
/// child is composed the import is refused by name, never dropped. Selecting the imported object stays the host's
/// follow-up `interactionSelect` (selection is framework-owned).
#[semio_framework_async_macros::async_test]
async fn import_cad_file_action_imports_obj_by_extension() {
    let obj_text = "v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n";
    let obj_data_url = format!("data:model/obj;base64,{}", base64_codec::base64_standard_encode(obj_text));
    let fault = drive_result(&CadPlayApp::default(), &empty_cad_snapshot(), "importCadFile", Some(json!({ "payload": obj_data_url.clone(), "name": "triangle.obj" })), &CadConfig::default()).err().expect("an object import into a pane without a model child is refused");
    assert_eq!(fault.code.0, "cad.import.object-refused");
    let mut app = new_app().await;
    let parent = app.snapshot().expect("snapshot");
    let before = pane_objects(&app, CadPaneId::Shape).await.len();
    dispatch_original_fixture_command(&mut app.0, &CadCommand::ImportCadFile(import_cad_file::ImportCadFile { name: "triangle.obj".into(), payload: obj_data_url }), &meta("local"), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("import dispatch");
    settle(&mut app).await;
    assert_eq!(pane_objects(&app, CadPaneId::Shape).await.len(), before + 1, "the imported object is one more element of the shape pane's model child");
    let mut imported = app.snapshot().expect("snapshot");
    assert!(parent.breps.iter().all(|held| imported.breps.contains(held)), "an import keeps every topology the document held");
    imported.breps = parent.breps.clone();
    imported.layers = parent.layers.clone();
    assert_eq!(imported, parent, "an object import adds only its topology and its layers to the parent document");
    close(&mut app);
}
//#endregion 🔖️Import
