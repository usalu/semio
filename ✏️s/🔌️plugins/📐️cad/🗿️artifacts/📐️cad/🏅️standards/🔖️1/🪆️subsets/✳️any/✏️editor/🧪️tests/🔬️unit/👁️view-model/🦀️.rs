//! 👁️ View model tests of the CAD editor unit tests: the gumball, camera, utility, context menu and sun measure behaviour. See [`super`].

use super::*;
#[cfg(test)] use semio_s_artifact_cad_cad_modes as edit;

//#region 🔖️ViewModel
#[semio_framework_async_macros::async_test]
async fn gumball_config_fields_present_regardless_of_dislocate_activation() {
    let selection = edit::world_selection_json(&view(default_document(), CadPlayRuntime::default()), CadPaneId::Shape, &[], Some(CAD_DISLOCATE_UTILITY_ID), CadDislocateOptions::default());
    assert!(selection.contains("\"transformMode\":\"transform\""));
    assert!(selection.contains("\"moveAxes\":true"));
    assert!(selection.contains("\"rotate\":true"));
    assert!(selection.contains("\"scaleAxes\":false"));
    assert!(selection.contains("\"gumballActive\":false"), "no selection, no gumball");
    assert!(!selection.contains("\"gumballTarget\""));
}

/// 🕹️ The live `"cad"` domain reaches the world scene: selected/hovered ids ride the selection lane
/// and every instance carries its own flags, and the Dislocate gumball shows for a live selection.
#[semio_framework_async_macros::async_test]
async fn live_cad_selection_reaches_the_world_scene_and_arms_the_gumball() {
    let scene = forest_working_scene();
    let first = scene.building_objects[0].id.clone();
    let second = scene.building_objects[1].id.clone();
    let mut interaction = selecting(&[first.as_str()]);
    interaction.hovered_ids = vec![second.clone()];
    let view = view_with_interaction(forest_play_scene(), CadPlayRuntime::default(), interaction);
    let selection = edit::world_selection_json(&view, CadPaneId::Building, &scene.building_objects, Some(CAD_DISLOCATE_UTILITY_ID), CadDislocateOptions::default());
    assert!(selection.contains(&format!("\"ids\":[\"{first}\"]")), "selection lane carries the domain's ids: {selection}");
    assert!(selection.contains(&format!("\"hoveredId\":\"{second}\"")), "selection lane carries the domain's hover: {selection}");
    assert!(selection.contains("\"gumballActive\":true"), "dislocate + selection arms the gumball: {selection}");
    let lane: serde_json::Value = serde_json::from_str(&selection).expect("selection json");
    let target: [f64; 3] = serde_json::from_value(lane["gumballTarget"].clone()).expect("gumball pivot");
    assert_eq!(target, scene.building_objects[0].origin);
    let mut mixed = scene.building_objects[..2].to_vec();
    mixed[0].locked = true;
    let mixed_view = view_with_interaction(forest_play_scene(), CadPlayRuntime::default(), selecting(&[first.as_str(), second.as_str()]));
    let mixed_lane = edit::world_selection_json(&mixed_view, CadPaneId::Building, &mixed, Some(CAD_DISLOCATE_UTILITY_ID), CadDislocateOptions::default());
    let mixed_lane: serde_json::Value = serde_json::from_str(&mixed_lane).expect("mixed selection json");
    let mixed_target: [f64; 3] = serde_json::from_value(mixed_lane["gumballTarget"].clone()).expect("mixed selection pivot");
    assert_eq!(mixed_target, mixed[1].origin);
    assert_eq!(mixed_lane["ids"], serde_json::json!([first, second]));
    assert_eq!(mixed_lane["gumballSelectionIds"], serde_json::json!([second]));
    let other_pane = edit::world_selection_json(&view, CadPaneId::Energy, &scene.energy_objects, Some(CAD_DISLOCATE_UTILITY_ID), CadDislocateOptions::default());
    assert!(!other_pane.contains("\"gumballTarget\""));
    assert!(other_pane.contains("\"ids\":[]"), "a building selection never leaks into the energy pane's lane: {other_pane}");
    assert!(other_pane.contains("\"hoveredId\":null"), "a building hover never leaks into the energy pane's lane: {other_pane}");
    let instances: Vec<serde_json::Value> = serde_json::from_str(&edit::world_instances_json(&scene.building_objects, scene.building_geometry.as_ref(), &view)).expect("instances json");
    for instance in &instances[..2] {
        assert_eq!((&instance["selected"], &instance["hovered"]), (&serde_json::Value::Bool(false), &serde_json::Value::Bool(false)), "the host paints both from the selection lane, so selecting and hovering leave the instances lane as it is");
    }
    let idle = edit::world_selection_json(&view, CadPaneId::Building, &scene.building_objects, None, CadDislocateOptions::default());
    assert!(!idle.contains("\"gumballTarget\""));
    assert!(idle.contains("\"gumballActive\":false"), "no dislocate utility, no gumball even with a selection");
}

/// 🧹️ Every object command runs under a view that arms Dislocate in its window (a non-empty ordered window map in the dispatch's view clone), on its success and its refusal path: the ordered-map Drop guard would panic on any unretired root.
#[semio_framework_async_macros::async_test]
async fn every_object_command_retires_the_dispatch_view_when_a_utility_is_armed() {
    let scene = default_document();
    let target = "object-a".to_string();
    let commands = [
        ("addObject", json!({})),
        ("addObject", json!({ "typology": "spatial.shape.primitive.box" })),
        ("patchObject", json!({ "objectId": target, "field": "visible", "value": "false" })),
        ("patchObject", json!({ "objectId": "", "field": "visible" })),
        ("patchSelection", json!({ "objectIds": [target], "field": "origin.x", "delta": 1.0 })),
        ("patchSelection", json!({ "objectIds": [], "field": "visible", "value": "false" })),
        ("deleteObject", json!({ "objectId": target })),
        ("deleteObject", json!({ "objectId": "object-absent" })),
        ("duplicateObject", json!({ "objectId": target })),
        ("duplicateObject", json!({ "objectId": "object-absent" })),
        ("translateSelection", json!({ "objectIds": [target], "dx": 1.0, "dy": 0.0, "dz": 0.0 })),
        ("rotateSelection", json!({ "objectIds": [target], "ax": 0.0, "ay": 0.0, "az": 1.0, "angle": 15.0 })),
        ("scaleSelection", json!({ "objectIds": [target], "sx": 1.5, "sy": 1.5, "sz": 1.5 })),
    ];
    for (action, args) in commands {
        let _ = drive_in_armed_window(&scene, action, Some(args), "building-right", building::WINDOW_KIND_ID);
    }
}

/// 🎯️ Palette object commands without arguments edit the live selection; explicit ids override it.
#[semio_framework_async_macros::async_test]
async fn palette_object_commands_target_the_selected_children() {
    let mut mounted = new_app().await;
    let scene = mounted.snapshot().expect("snapshot");
    let selected = pane_objects(&mounted, CadPaneId::Shape).await[0].id.clone();
    let children = mounted.test_child_content_view();
    let history = empty_history();
    let config = CadConfig::default();
    let operation = semio_plugin::AppOperationContext { app_instance_id: TEST_INSTANCE, parent_document_id: "cad-test-document".into(), operation_id: 1, generation: 1, canonical_base_revision: [0; 32], retained: UNBOUNDED_STEP_GRANT, authoring_seed: "seed-selection".into() };
    for action in ["deleteObject", "duplicateObject"] {
        for (args, expected) in [(None, 1), (Some(json!({ "objectId": "object-absent" })), 0)] {
            let doc = ArtifactView::with_children(&scene, &history, children.clone()).bound_to_operation(operation.clone());
            let cfg = ConfigView { snapshot: &config, window: None };
            let mut ctx = CadDispatchCtx::new(selecting(&[&selected]), None, CadWorldWindowTransient::default());
            let mut emit = command_from_action(action, args.as_ref()).dispatch(&doc, &cfg, &mut ctx).expect("object command");
            assert_eq!(emit.child_preparations.len(), expected, "{action} targets the expected child");
            let mut ready = false;
            for _ in 0..4096 {
                match semio_plugin::artifact_app_laws::run_fixture_effect(UNBOUNDED_STEP_GRANT, |effect| emit.prepare_child_one(effect)).expect("funded fixture effect").expect("bounded child preparation") {
                    semio_plugin::app::ChildEmitPreparationStep::Ready(_) => { ready = true; break; }
                    semio_plugin::app::ChildEmitPreparationStep::Pending(_) => {}
                    semio_plugin::app::ChildEmitPreparationStep::Refused(fault, _) => panic!("child preparation refused: {}", fault.message),
                }
            }
            assert!(ready, "{action} prepares its child edit");
            let mut closed = false;
            for _ in 0..4096 {
                let result = semio_plugin::artifact_app_laws::run_fixture_effect(UNBOUNDED_STEP_GRANT, |effect| emit.close_child_original(effect))
                    .expect("funded fixture effect")
                    .expect("prepared child retires under its original effect");
                if result.is_none() {
                    closed = true;
                    break;
                }
            }
            assert!(closed, "{action} returns every prepared child owner");
        }
    }
    drop(children);
    close(&mut mounted);
}

/// 🧲️ The gumball's wire (`ids`, `mode`, `phase`, `dx`…) addresses the dragged objects: the host's `ids` reach the typed command.
#[semio_framework_async_macros::async_test]
async fn gumball_wire_ids_address_the_translated_objects() {
    let command = command_from_action("translateSelection", Some(&json!({ "mode": "instance", "ids": ["object-a"], "dx": 1.0, "dy": 0.0, "dz": 0.0, "phase": "stream" })));
    let CadCommand::TranslateSelection(translate) = command else { panic!("translateSelection decodes to its command") };
    assert_eq!(translate.object_ids, vec!["object-a".to_string()]);
    let scene = default_document();
    let _ = drive_in_armed_window(&scene, "translateSelection", Some(json!({ "mode": "instance", "ids": ["object-a"], "dx": 1.0, "dy": 0.0, "dz": 0.0, "phase": "stream" })), "building-right", building::WINDOW_KIND_ID);
}

/// 🎥️ Camera edits target the host-authenticated exact window and never app or document state.
#[semio_framework_async_macros::async_test]
async fn set_camera_writes_config_not_mutations() {
    let app = CadPlayApp::default();
    let scene = default_document();
    let emit = drive_in_window(&app, &scene, "setCamera", Some(json!({ "surfaceId": "cad.play.scene3d/building", "camera": { "position": [1.0, 2.0, 3.0], "target": [0.0, 0.0, 0.0], "zoom": 2.0, "fov": 60.0 } })), &CadConfig::default(), "building-right", building::WINDOW_KIND_ID).expect("addressed camera command");
    assert!(emit.artifact_mutations.is_empty(), "setCamera must not emit a VCS operation");
    assert!(emit.config_mutations.is_empty(), "setCamera must not mutate app configuration");
    assert_eq!(emit.window_config_mutations.len(), 1);
    assert_eq!(emit.window_config_mutations[0].window_id(), "building-right");
    assert_eq!(emit.window_config_mutations[0].window_kind_id(), building::WINDOW_KIND_ID);
}

/// 🧭️ Aligning the camera with the active construction plane belongs to its exact window instance.
#[semio_framework_async_macros::async_test]
async fn look_at_construction_plane_writes_only_the_invoking_window_config() {
    let app = CadPlayApp::default();
    let scene = default_document();
    let emit = drive_in_window(&app, &scene, "setStandardView", Some(json!({ "view": "constructionPlane" })), &CadConfig::default(), "building-right", building::WINDOW_KIND_ID).expect("look at construction plane");
    assert!(emit.artifact_mutations.is_empty());
    assert!(emit.config_mutations.is_empty());
    assert_eq!(emit.window_config_mutations.len(), 1);
    assert_eq!(emit.window_config_mutations[0].window_id(), "building-right");
    assert_eq!(emit.window_config_mutations[0].window_kind_id(), building::WINDOW_KIND_ID);
}

/// 🎯️ A window command naming another pane than its invoking window, or no pane at all, fails typed instead of writing to the invoking window.
#[semio_framework_async_macros::async_test]
async fn pane_addressed_window_commands_reject_a_foreign_or_unknown_pane() {
    let app = CadPlayApp::default();
    let scene = default_document();
    let config = CadConfig::default();
    for (action, args) in [
        ("setCamera", json!({ "surfaceId": "cad.play.scene3d/energy", "camera": {} })),
        ("setProjection", json!({ "surfaceId": "cad.play.scene3d/energy", "field": "mode", "value": "orthographic" })),
        ("setProjectionParam", json!({ "surfaceId": "cad.play.scene3d/energy", "field": "fov", "value": 40.0 })),
        ("toggleSun", json!({ "surfaceId": "cad.play.scene3d/energy" })),
        ("setSunAzimuth", json!({ "surfaceId": "cad.play.scene3d/energy", "value": 10.0 })),
        ("setSunElevation", json!({ "surfaceId": "cad.play.scene3d/energy", "value": 10.0 })),
        ("setSunIntensity", json!({ "surfaceId": "cad.play.scene3d/energy", "value": 0.5 })),
    ] {
        let fault = drive_in_window(&app, &scene, action, Some(args), &config, "building-right", building::WINDOW_KIND_ID).err().unwrap_or_else(|| panic!("{action}: expected a refusal"));
        assert!(fault.message.contains("cad.window.pane-mismatch"), "{action}: {fault:?}");
    }
    let unknown = drive_in_window(&app, &scene, "toggleSun", Some(json!({ "surfaceId": "cad.play.scene3d/nowhere" })), &config, "building-right", building::WINDOW_KIND_ID).err().expect("unknown pane");
    assert!(unknown.message.contains("cad.window.pane-unknown"), "{unknown:?}");
    for (action, args) in [("toggleSun", json!({ "surfaceId": "cad.play.scene3d/building" })), ("setSunAzimuth", json!({ "surfaceId": "cad.play.scene3d/building", "value": 10.0 })), ("setProjection", json!({ "surfaceId": "cad.play.scene3d/building", "field": "mode", "value": "orthographic" }))] {
        let emit = drive_in_window(&app, &scene, action, Some(args), &config, "building-right", building::WINDOW_KIND_ID).expect(action);
        assert_eq!(emit.window_config_mutations[0].window_id(), "building-right", "{action}");
    }
}

/// 🪟️ A window command may address its pane by the open window instance id (the pointer-driven gumball and construct paths do): it resolves through the window kind and runs, never `cad.window.pane-unknown`.
#[semio_framework_async_macros::async_test]
async fn pane_addressed_by_open_window_instance_id_resolves() {
    let app = CadPlayApp::default();
    let scene = default_document();
    let config = CadConfig::default();
    let emit = drive_in_window(&app, &scene, "toggleSun", Some(json!({ "surfaceId": "window:building-right" })), &config, "building-right", building::WINDOW_KIND_ID).expect("window surface id addresses the invoking pane");
    assert_eq!(emit.window_config_mutations[0].window_id(), "building-right");
    let browser = drive_in_window(&app, &scene, "toggleSun", Some(json!({ "surfaceId": "window:cad-play-building" })), &config, "cad-play-building", building::WINDOW_KIND_ID).expect("the surface id the browser sends addresses the invoking pane");
    assert_eq!(browser.window_config_mutations[0].window_id(), "cad-play-building");
    let closed = drive_in_window(&app, &scene, "toggleSun", Some(json!({ "surfaceId": "window:cad-play-nowhere" })), &config, "building-right", building::WINDOW_KIND_ID).err().expect("a window that is not open");
    assert!(closed.message.contains("cad.window.pane-unknown"), "{closed:?}");

    let corpus: serde_json::Value = serde_json::from_str(include_str!("🔣️pane-address.json")).expect("pane address fixtures");
    let invoking = corpus["invokingWindow"].as_str().expect("invoking window");
    let view = || ViewModel {
        window_id: Some(invoking.into()),
        active_window_kind_id: Some(building::WINDOW_KIND_ID.into()),
        window_instances: corpus["windows"].as_array().expect("open windows").iter().map(|window| {
            let kind = match window["pane"].as_str().expect("pane kind") {
                "building" => building::WINDOW_KIND_ID,
                "energy" => energy::WINDOW_KIND_ID,
                pane => panic!("unexpected fixture pane {pane}"),
            };
            semio_plugin::ViewWindowInstance { id: window["id"].as_str().expect("window id").into(), window_kind_id: kind.into() }
        }).collect(),
        ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    };
    for row in corpus["cases"].as_array().expect("address cases") {
        let surface = row["surface"].as_str().expect("surface address");
        let outcome = row["outcome"].as_str().expect("expected outcome");
        for (command, args) in [
            ("toggleSun", json!({ "surfaceId": surface })),
            ("setDislocateOption", json!({ "pane": surface, "option": "rotate", "pressed": false })),
        ] {
            let result = drive_in_view(&scene, command, Some(args), &config, view());
            if outcome == invoking {
                let emit = result.unwrap_or_else(|fault| panic!("{command} {surface}: {fault:?}"));
                assert_eq!(emit.window_config_mutations.len(), 1, "{command} {surface}");
                assert_eq!(emit.window_config_mutations[0].window_id(), invoking, "{command} {surface}");
            } else {
                let fault = result.err().unwrap_or_else(|| panic!("{command} {surface}: expected {outcome}"));
                assert!(fault.message.starts_with(&format!("cad.window.{outcome}:")), "{command} {surface}: {fault:?}");
            }
        }

        let reference = drive_in_view(&scene, "setReferenceSelection", Some(json!({ "pane": surface, "referenceId": "ref-building" })), &config, view());
        if outcome == invoking {
            let emit = reference.unwrap_or_else(|fault| panic!("{surface}: {fault:?}"));
            let runtime = runtime_after(&emit, &config);
            assert_eq!(runtime.selected_reference_model_definition_id.as_deref(), Some(CadPaneId::Building.model_definition_id()), "{surface}");
            assert_eq!(runtime.selected_reference_id.as_deref(), Some("ref-building"), "{surface}");
        } else {
            let fault = reference.err().unwrap_or_else(|| panic!("{surface}: expected {outcome}"));
            assert!(fault.message.starts_with(&format!("cad.window.{outcome}:")), "reference {surface}: {fault:?}");
        }
    }

    let panel_reference = drive_in_view(
        &scene, "setReferenceSelection", Some(json!({
            "modelDefinitionId": CadPaneId::Energy.model_definition_id(),
            "referenceId": "ref-energy",
        })), &config, view(),
    ).expect("the Artifact pane can explicitly select a reference owned by another CAD model");
    let runtime = runtime_after(&panel_reference, &config);
    assert_eq!(runtime.selected_reference_model_definition_id.as_deref(), Some(CadPaneId::Energy.model_definition_id()));

    let placement = &corpus["placement"];
    let position: Vec<f64> = serde_json::from_value(placement["point"].clone()).expect("placement point");
    let interaction = placement["interaction"].as_str().expect("interaction id");
    let address = format!("window:{invoking}");
    let (_, mut transient) = drive_engagement_in_view(
        &scene, "engagementPossibleSelect", Some(json!({ "pane": address, "possibleId": interaction })),
        &config, &CadWorldWindowTransient::default(), Some(view()),
    ).expect("the Building window starts its wall interaction");
    let session = cad_runtime_from(&config, &transient).engagement_session.expect("started wall interaction");
    assert_eq!(session.pane, CadPaneId::Building);
    assert_eq!(session.interaction_id, interaction);

    let (pick, next) = drive_engagement_in_view(
        &scene, "worldPointerDown", Some(json!({ "pane": address, "position": position.clone() })),
        &config, &transient, Some(view()),
    ).expect("the first pointer event belongs to the Building interaction");
    assert!(pick.transaction.is_none(), "the first point does not commit a wall");
    transient = next;
    let session = cad_runtime_from(&config, &transient).engagement_session.expect("wall interaction waits for its second point");
    assert_eq!(session.pane, CadPaneId::Building);
    assert_eq!(session.state, placement["afterFirstPoint"].as_str().expect("first pointer transition"));

    let foreign = placement["foreignWindow"].as_str().expect("foreign window");
    let fault = drive_engagement_in_view(
        &scene, "worldPointerDown", Some(json!({ "pane": format!("window:{foreign}"), "position": [3.0, 0.0, 2.0] })),
        &config, &transient, Some(view()),
    ).err().expect("another Building window cannot commit this window's wall");
    assert!(fault.message.starts_with("cad.window.pane-mismatch:"), "{fault:?}");
}

/// 🖼️ The four panes' reference overlays share one reference id; only the pane whose model
/// definition the app-owned reference selection names paints it selected.
#[semio_framework_async_macros::async_test]
async fn reference_selection_paints_only_its_own_pane() {
    let runtime = CadPlayRuntime { selected_reference_model_definition_id: Some(CAD_MODEL_DEFINITION_ENERGY.into()), selected_reference_id: Some("ref-concrete-forest".into()), ..CadPlayRuntime::default() };
    let view = view(forest_play_scene(), runtime);
    let energy = edit::world_selection_json(&view, CadPaneId::Energy, &[], None, CadDislocateOptions::default());
    assert!(energy.contains("\"referenceSelectedId\":\"ref-concrete-forest\""), "{energy}");
    let building = edit::world_selection_json(&view, CadPaneId::Building, &[], None, CadDislocateOptions::default());
    assert!(!building.contains("referenceSelectedId"), "{building}");
}

#[semio_framework_async_macros::async_test]
async fn gumball_inactive_without_selection() {
    let selection = edit::world_selection_json(&view(default_document(), CadPlayRuntime::default()), CadPaneId::Shape, &[], Some(CAD_DISLOCATE_UTILITY_ID), CadDislocateOptions::default());
    assert!(selection.contains("\"gumballActive\":false"));
    assert!(!selection.contains("\"gumballTarget\""));
}

#[semio_framework_async_macros::async_test]
async fn active_utility_flows_from_the_host_view_into_scene() {
    let app = CadPlayApp::default();
    let scene = default_document();
    let history = empty_history();
    let doc = ArtifactView::new(&scene, &history);
    let config = CadConfig::default();
    let view_state = ViewModel { active_utility_id: Some(CAD_DISLOCATE_UTILITY_ID.into()), ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    let node = render_direct(&app, shape::BODY_KEY, &doc, &config, &view_state).expect("CAD UI assembly");
    let selection = scene_lane(&node, "selection");
    assert!(selection.contains(r#""transformMode":"transform""#), "render sources Dislocate from ViewModel.active_utility_id: {selection}");
}

#[semio_framework_async_macros::async_test]
async fn dislocate_utility_is_scoped_by_each_window_view_context() {
    let app = CadPlayApp::default();
    let scene = default_document();
    let config = CadConfig::default();
    let history = empty_history();
    let doc = ArtifactView::new(&scene, &history);
    let shape_view = ViewModel { active_utility_id: Some(CAD_DISLOCATE_UTILITY_ID.into()), ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    let building_view = ViewModel { active_utility_id: None, ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    let shape = scene_lane(&render_direct(&app, shape::BODY_KEY, &doc, &config, &shape_view).expect("CAD UI assembly"), "selection");
    let building = scene_lane(&render_direct(&app, building::BODY_KEY, &doc, &config, &building_view).expect("CAD UI assembly"), "selection");
    assert!(shape.contains(r#""gumballActive":false"#), "the interaction-less render path has no selection to arm: {shape}");
    assert!(shape.contains(r#""transformMode":"transform""#));
    assert!(building.contains(r#""gumballActive":false"#));
    assert!(!building.contains(r#""transformMode":"transform""#));
}

#[semio_framework_async_macros::async_test]
async fn context_menu_resolves_labels_from_the_registry() {
    let app = CadPlayApp::default();
    let scene = default_document();
    let history = empty_history();
    let doc = ArtifactView::new(&scene, &history);
    let registry = AppActionRegistry::from_definition(&create_cad_app());
    let config = CadConfig::default();

    let view_state = ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let items = context_menu_direct(&app, &doc, &config, &view_state, &registry);
    assert!(items.iter().any(|item| item.id == "translateSelection" && item.label.is_some()), "labels must resolve from the registry: {items:?}");
    assert!(items.iter().any(|item| item.id == "deleteObject" && item.destructive == Some(true)), "deleteObject must be marked destructive: {items:?}");
}

/// 🗂️ GROUPED-PROGRESSIVELY-DISCLOSED-CONTEXT-MENUS: the selection context menu stays a shallow,
/// disclosed list (top-level verbs + a handful of taxonomy groups) rather than a flat wall of rows,
/// and the destructive `deleteObject` action stays the trailing item.
#[semio_framework_async_macros::async_test]
async fn context_menu_is_grouped_and_keeps_delete_object_last() {
    let app = CadPlayApp::default();
    let scene = default_document();
    let history = empty_history();
    let doc = ArtifactView::new(&scene, &history);
    let registry = AppActionRegistry::from_definition(&create_cad_app());
    let config = CadConfig::default();

    let view_state = ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let items = context_menu_direct(&app, &doc, &config, &view_state, &registry);

    assert!(items.len() <= 9, "top-level context menu should stay progressively disclosed: {items:?}");
    assert_eq!(items.last().map(|item| item.id.as_str()), Some("deleteObject"), "deleteObject must stay the trailing item: {items:?}");
    assert_eq!(items.last().and_then(|item| item.destructive), Some(true), "trailing deleteObject must be marked destructive: {items:?}");
}

/// 🎛️ Dislocate preferences target an exact window instance.
#[semio_framework_async_macros::async_test]
async fn dislocate_move_and_rotate_options_are_per_pane() {
    let app = CadPlayApp::default();
    let scene = default_document();
    let emit = drive_in_window(&app, &scene, "setDislocateOption", Some(json!({ "pane": "building", "option": "rotate", "pressed": false })), &CadConfig::default(), "building-left", building::WINDOW_KIND_ID).expect("addressed utility command");
    assert!(emit.artifact_mutations.is_empty());
    assert!(emit.config_mutations.is_empty());
    assert_eq!(emit.window_config_mutations.len(), 1);
    assert_eq!(emit.window_config_mutations[0].window_id(), "building-left");
    assert_eq!(emit.window_config_mutations[0].window_kind_id(), building::WINDOW_KIND_ID);
}

/// 🎛️ LAW: utility switching lives in the framework utility bar; while no tool runs, the options of a window's engagement
/// are its construction plane switcher alone.
#[semio_framework_async_macros::async_test]
async fn engagement_hud_no_longer_carries_utility_switcher_options() {
    let mut app = new_app().await;
    let engagements = app.window_engagements(&four_pane_view()).await;
    assert_eq!(engagements.len(), CAD_PANE_WINDOW_KIND_IDS.len(), "every pane must project an engagement for this law to say anything");
    for engagement in engagements.values() {
        let actions: Vec<&str> = engagement.options.iter().flatten().filter_map(|option| option.action.as_ref()).map(|action| action.action.as_str()).collect();
        assert!(!actions.is_empty() && actions.iter().all(|action| *action == "setConstructionPlane"), "only the plane switcher is offered: {actions:?}");
        assert_eq!(actions.len(), engagement.options.iter().flatten().count(), "every option acts");
    }
    close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn utility_switch_has_no_plugin_command_or_config_lane() {
    assert!(<CadPlayApp as ArtifactEditor>::command_from_action(SET_ACTIVE_UTILITY_ACTION_ID, &mut None, &mut None).is_err());
    assert!(!CAD_RETAINED_TOOL_IDS.contains(&SET_ACTIVE_UTILITY_ACTION_ID));
    assert!(!every_command().iter().any(|command| command.command_id() == SET_ACTIVE_UTILITY_ACTION_ID));
}

#[semio_framework_async_macros::async_test]
async fn sun_measures_registered_for_all_four_panes_and_default_off() {
    let app = CadPlayApp::default();
    let base_config = CadConfig::default();
    assert!(!edit::windows::config::CadWorldWindowConfig::default().sun.enabled, "sun must be off by default");
    let scene = default_document();
    let history = empty_history();
    let doc = ArtifactView::new(&scene, &history);
    let view_state = ViewModel {
        window_id: Some("shape-sun".into()),
        active_window_kind_id: Some(shape::WINDOW_KIND_ID.into()),
        window_instances: vec![semio_plugin::ViewWindowInstance { id: "shape-sun".into(), window_kind_id: shape::WINDOW_KIND_ID.into() }],
        ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    };
    let measures = window_measures_direct(&app, &doc, &base_config, &view_state);
    assert!(measures.contains_key("shape-sun"), "missing exact-window sun measures");
    let emit = drive_in_window(&app, &scene, "toggleSun", None, &base_config, "shape-sun", shape::WINDOW_KIND_ID).expect("addressed sun command");
    assert!(emit.config_mutations.is_empty());
    assert_eq!(emit.window_config_mutations.len(), 1);
    assert_eq!(emit.window_config_mutations[0].window_id(), "shape-sun");
}

// 🕹️ FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM (26/08/14): `worldPick`/`setHover`/`setSelection`
// and their round-trip tests are DELETED, not migrated — mesh object/vertex/edge/face
// selection AND hover are now the framework-owned `"cad"` interaction domain, dispatched
// through the auto-injected `interactionSelect`/`interactionHover` verbs (never app-declared)
// and tested once, centrally, by the framework's own `semio-plugin` suite.
//#endregion 🔖️ViewModel
