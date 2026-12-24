//! 🧵️ Public Process3d command and interaction acceptance laws.

use super::*;
use context::{action, process3d_app_manifest_for_tests};
use semio_plugin::{ContextMenuRequest, ContextMenuSurfaceTarget, EditorApp, UiMenuRef};
use semio_s_artifact_process_process3d_commands::{document::set_active_example, media::export_model, sun::set_sun_azimuth};
use semio_s_artifact_process_process3d_kit::{PROCESS3D_EXAMPLE_DEMO, PROCESS3D_EXAMPLE_PLATE};

/// 🚫️ An unaddressed face-drag command is not part of the editor.
#[test]
fn unaddressed_face_drag_is_not_an_editor_command() {
    assert!(Process3dPlayApp::command_from_action("worldFaceDragEnd", &mut None, &mut None).is_err());
}

/// 🧭️ Machine actions require an exact capability address and a valid coordinate when supplied.
#[test]
fn add_step_action_requires_an_exact_address_and_valid_optional_position() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("../🔬️unit/🧵️command-surface/add-step-address.json")).unwrap();
    for row in rows {
        let args = &row["args"];
        let result = Process3dPlayApp::command_from_action("addStep", &mut Some(DslValue::from(args)), &mut None);
        assert_eq!(result.is_ok(), row["accepted"].as_bool().unwrap(), "{args}");
        if let Ok(Process3dCommand::AddStep(step)) = result {
            let position: Option<[f64; 3]> = serde_json::from_value(row["position"].clone()).unwrap();
            assert_eq!(step.position, position, "{args}");
        }
    }
}

/// 🪚️ The stopped groove command accepts two complete neutral fixture points.
#[test]
fn plunge_action_requires_two_complete_finite_world_points() {
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../🧬️schema/💡️inferences/🧪️tests/🧫️cases/plunge-groove.json")).unwrap();
    let start:[f64;3]=serde_json::from_value(fixture["tests"][0]["start"].clone()).unwrap();
    let end:[f64;3]=serde_json::from_value(fixture["tests"][0]["end"].clone()).unwrap();
    let args=serde_json::json!({"machineId":"circularSaw","capabilityId":"plungeGroove","start":start,"end":end});
    let command=Process3dPlayApp::command_from_action("addPlungeGroove",&mut Some(DslValue::from(&args)),&mut None).unwrap();
    assert!(matches!(command,Process3dCommand::AddPlungeGroove(value) if value.start==start && value.end==end));
    let incomplete=serde_json::json!({"machineId":"circularSaw","capabilityId":"plungeGroove","start":start,"end":[0.1,0.2]});
    assert!(Process3dPlayApp::command_from_action("addPlungeGroove",&mut Some(DslValue::from(&incomplete)),&mut None).is_err());
}

/// 🧱️ Stock creation accepts declared materials and refuses unknown names.
#[test]
fn stock_action_selects_declared_material() {
    use semio_s_artifact_process_process3d_model::snapshot::StockMaterial;
    for (key, material) in [("concrete", StockMaterial::Concrete), ("freshConcrete", StockMaterial::FreshConcrete), ("mildSteel", StockMaterial::MildSteel), ("timber", StockMaterial::Timber)] {
        let args = DslValue::from(&serde_json::json!({"kind":"box", "material":key}));
        let command = Process3dPlayApp::command_from_action("setStock", &mut Some(args), &mut None).unwrap();
        assert!(matches!(command, Process3dCommand::SetStock(set_stock::SetStock { material: Some(actual), .. }) if actual == material));
    }
    let invalid = DslValue::from(&serde_json::json!({"kind":"box", "material":"unknown"}));
    assert!(Process3dPlayApp::command_from_action("setStock", &mut Some(invalid), &mut None).is_err());
}

/// 🌉️ Every Process action emitted by React or wgpu must enter the same closed typed command
/// vocabulary as native typed callers; undeclared strings fail at this single boundary.
#[semio_framework_async_macros::async_test]
async fn command_from_action_covers_every_declared_action_and_rejects_unknown_ones() {
    artifact_app_laws::assert_declared_actions_bridge_to_commands::<EditorApp<Process3dPlayApp>>(process3d_app_manifest_for_tests).await;
    assert!(Process3dPlayApp::command_from_action("nonsense", &mut None, &mut None).is_err());
}

/// 🚫️ A required argument that is absent never defaults to an empty id, index zero or an empty
/// contribution list (which would clear every machine); the bridge refuses it as `process3d.action.invalid`.
#[semio_framework_async_macros::async_test]
async fn missing_required_action_args_are_refused_as_invalid() {
    let refused = |action: &str, args: serde_json::Value| {
        let fault = Process3dPlayApp::command_from_action(action, &mut Some(DslValue::from(&args)), &mut None).expect_err(&format!("{action} {args} must be refused"));
        assert_eq!(fault.code.as_str(), "process3d.action.invalid", "{action}");
    };
    for (action, args) in [
        ("removeStep", serde_json::json!({})),
        ("removeStep", serde_json::json!({ "id": "" })),
        ("removeWorkshopMachine", serde_json::json!({})),
        ("addWorkshopMachine", serde_json::json!({ "catalogId": "wood" })),
        ("updateWorkshopMachine", serde_json::json!({})),
        ("moveStep", serde_json::json!({ "id": "cut-1" })),
        ("moveStep", serde_json::json!({ "index": 1 })),
        ("dropStep", serde_json::json!({ "documentId": "d", "stepId": "a", "targetId": "b" })),
        ("updateStep", serde_json::json!({})),
        ("placeMember", serde_json::json!({"dimensions":[0.125,0.125,-0.01],"position":[5,0,0],"material":"mildSteel"})),
        ("addRoutedPass", serde_json::json!({"machineId":"cncRouter","capabilityId":"pocket","position":[0,0,0],"start":[0,0]})),
        ("addRoutedPass", serde_json::json!({"machineId":"cncRouter","capabilityId":"pocket","position":[0,0,0],"start":[0,0],"end":[0.1,0,0]})),
        ("setStepEnabled", serde_json::json!({ "enabled": true })),
        ("patchInspector", serde_json::json!({ "target": "stock" })),
        ("patchInspector", serde_json::json!({ "target": "stock", "field": "width" })),
        ("stepCursor", serde_json::json!({})),
        ("importModelFile", serde_json::json!({ "name": "a.step" })),
        ("engagementInput", serde_json::json!({})),
        ("setSunAzimuth", serde_json::json!({})),
        ("setSunElevation", serde_json::json!({ "value": "high" })),
        ("setSunIntensity", serde_json::json!({})),
        ("setContributions", serde_json::json!({})),
        ("setSnapshot", serde_json::json!({})),
    ] {
        refused(action, args);
    }
    assert!(Process3dPlayApp::command_from_action("removeStep", &mut None, &mut None).is_err());
    assert!(Process3dPlayApp::command_from_action("setCursor", &mut None, &mut None).is_ok(), "setCursor without a value keeps meaning every step");
    let sun = Process3dPlayApp::command_from_action("setSunAzimuth", &mut Some(DslValue::from(&serde_json::json!({ "value": 135.0 }))), &mut None).expect("slider value arrives as args.value");
    assert_eq!(sun, Process3dCommand::SetSunAzimuth(set_sun_azimuth::SetSunAzimuth { value: 135.0 }));
}

/// 📤️ `exportModel` accepts exactly the manifest's formats and refuses anything else instead of falling back to STEP.
#[semio_framework_async_macros::async_test]
async fn export_model_refuses_unknown_formats() {
    for format in ["step", "obj", "stl", "glb"] {
        let command = Process3dPlayApp::command_from_action("exportModel", &mut Some(DslValue::from(&serde_json::json!({ "format": format }))), &mut None).expect("declared format");
        assert_eq!(command, Process3dCommand::ExportModel(export_model::ExportModel { format: format.into() }));
    }
    let fault = Process3dPlayApp::command_from_action("exportModel", &mut Some(DslValue::from(&serde_json::json!({ "format": "pdf" }))), &mut None).expect_err("unknown format");
    assert_eq!(fault.code.as_str(), "process3d.action.invalid");
    let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(&semio_s_artifact_process_process3d_model::standards::v1::subsets::any::io::text::snapshot::default_document());
    assert!(semio_s_artifact_process_process3d_io::export_process3d_model(&semio_s_artifact_process_process3d_model::snapshot::process_working_scene_to_snapshot(&scene, Default::default()), None, "pdf").is_err());
    assert!(semio_s_artifact_process_process3d_io::export_process3d_model(&semio_s_artifact_process_process3d_model::snapshot::process_working_scene_to_snapshot(&scene, Default::default()), None, "").is_err());
}

#[semio_framework_async_macros::async_test]
async fn the_artifact_panel_is_only_the_artifact_tree() {
    let mut app = app_with_registry();
    let json = super::context::render(&mut app, "process.play.artifact");
    assert!(json.contains("\"type\":\"tree\""), "{json}");
}

/// 🎥️ The manifest's `setCamera` declares exactly the camera fields the command consumes.
#[semio_framework_async_macros::async_test]
async fn set_camera_manifest_declares_only_consumed_fields() {
    let declared = format!("{:?}", process3d_app_manifest_for_tests().definition);
    assert!(declared.contains("\"fov\""), "setCamera keeps declaring the consumed field of view");
    assert!(!declared.contains("\"zoom\"") && !declared.contains("\"up\""), "setCamera must not declare fields the command ignores");
}

/// 🧾️ What the lane RETAINS is the distilled roster, never the host's whole contribution pack: an
/// entry addressed to this app's `process.machines` topic survives, everything else is dropped
/// (`installable_contributions`, the same discipline `🪵️sourcing` applies to its own config lane).

/// 🖱️ The interaction payload shape that regressed retains its identifier through the transport
/// bridge instead of being dropped into ad-hoc host state.
/// 🏠️ The registered `demo` example id loads the default document.
#[semio_framework_async_macros::async_test]
async fn demo_example_action_loads_the_default_document() {
    let mut app = app_with_registry();
    let result = action(&mut app, "setActiveExample", Some(&DslValue::from(&serde_json::json!({ "exampleId": PROCESS3D_EXAMPLE_DEMO }))));
    let [Effect::LoadOperationDocument { pack, origin, .. }] = result.requested_effects.as_slice() else {
        panic!("expected exactly one typed document load; received {:?}", result.requested_effects);
    };
    assert!(origin.receiver > 0 && origin.attempt > 0, "document load retains its typed operation origin");
    let loaded = <Process3dSnapshot as ArtifactPack>::decode_pack(pack).expect("decode example document");
    assert_eq!(loaded, semio_s_artifact_process_process3d_model::standards::v1::subsets::any::io::text::snapshot::default_document());
}

/// 🚫️ An unknown example id is refused with a fault and never requests a document load.
#[semio_framework_async_macros::async_test]
async fn unknown_example_action_is_refused_without_loading_a_document() {
    let mut app = app_with_registry();
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| action(&mut app, "setActiveExample", Some(&DslValue::from(&serde_json::json!({ "exampleId": "no-such-example" }))))));
    if let Ok(result) = outcome {
        assert!(!result.requested_effects.iter().any(|effect| matches!(effect, Effect::LoadDocument { .. } | Effect::LoadOperationDocument { .. })), "an unknown example must not load a document");
        assert!(!result.diagnostics.is_empty(), "an unknown example must be reported: {:?}", result.output);
    }
}

/// 🕹️ FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM (26/08/14): `setHover`/`contextMenuAt` were
/// app-owned selection/hover commands, deleted along with `Process3dConfig::selected_id`/
/// `hovered_id` — hover/selection now decode through the framework's auto-injected
/// `interactionHover`/`interactionSelect` verbs instead of this app's own command vocabulary.
#[semio_framework_async_macros::async_test]
async fn interaction_actions_decode_into_typed_commands() {
    assert_eq!(
        Process3dPlayApp::command_from_action("setActiveExample", &mut Some((DslValue::from(&serde_json::json!({ "exampleId": PROCESS3D_EXAMPLE_PLATE }))).clone()), &mut None).expect("example bridge"),
        Process3dCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: PROCESS3D_EXAMPLE_PLATE.into() })
    );
}

/// 📄️ Example switching exercises the complete registry-backed action path and emits the
/// architecture's typed whole-document load effect for the requested fixture.
#[semio_framework_async_macros::async_test]
async fn registry_backed_example_action_emits_the_requested_document() {
    let mut app = app_with_registry();
    let result = action(&mut app, "setActiveExample", Some(&DslValue::from(&serde_json::json!({ "exampleId": PROCESS3D_EXAMPLE_PLATE }))));
    let [Effect::LoadOperationDocument { pack, origin, .. }] = result.requested_effects.as_slice() else {
        panic!("expected exactly one typed document load; received {:?}", result.requested_effects);
    };
    assert!(origin.receiver > 0 && origin.attempt > 0, "document load retains its typed operation origin");
    let loaded = <Process3dSnapshot as ArtifactPack>::decode_pack(pack).expect("decode example document");
    assert_eq!(loaded, semio_s_artifact_process_process3d_model::standards::v1::subsets::any::io::text::snapshot::plate_document());
}

/// 🕹️ FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM (26/08/14): `worldPick` (a pure selection-setting
/// command) is deleted along with `Process3dConfig::selected_face_id` — object/face picking now
/// decodes through the framework's auto-injected `interactionSelect` verb, and the rendered
/// world3d selection JSON carries no live selection ids anymore (see
/// `🎭️modes/✏️edit/🪟️windows/🪚️workpiece`'s `process3d_selection_json` doc comment).
#[semio_framework_async_macros::async_test]
async fn world3d_render_carries_no_stale_selection_json_fields() {
    let mut app = app();
    let rendered = render_body(&mut app, PROCESS_3D_PLAY_BODY_MAIN);
    assert!(!rendered.contains("componentIds"), "componentIds is no longer emitted by the render boundary: {rendered}");
}

/// 🖱️ A world right-click has an app-owned menu to request; the host no longer falls through to
/// an empty default.
#[semio_framework_async_macros::async_test]
async fn world_context_menu_exposes_process_commands() {
    let mut app = app_with_registry();
    let request = ContextMenuRequest {
        menu: UiMenuRef { id: "window".into(), args: None },
        surface: Some(ContextMenuSurfaceTarget { surface_id: "process.play".into(), kind: "world3d".into(), hits: Vec::new(), selection: Vec::new(), text: None }),
        window_instance_id: None,
        point: None,
    };
    let menu = app.context_menu(&request, &semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)).await;
    let ids: Vec<&str> = menu.iter().map(|item| item.id.as_str()).collect();
    assert!(!ids.contains(&"addStep"), "work is selected from installed capabilities: {ids:?}");
    assert!(ids.contains(&"undo") && ids.contains(&"redo"), "right-click menu must expose history commands: {ids:?}");
}

