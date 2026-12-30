//! 🎚️ Engagement submit, commit and probe tests of the CAD editor unit tests: the state confirm, the committing event, the interaction scope, the render cost probe and the solid export. See [`super`].

use super::*;
#[cfg(test)] use semio_s_artifact_cad_cad_modes as edit;

//#region 🔖️EngagementSubmit
/// ⏎️ The shell's Enter/Space on an empty action line during a session is the state's `confirm`:
/// box's `first_corner_height` accepts the typed height, which reaches the `ready` commit state (the spec's
/// `commit.fromStates` entry, so it commits at once). Without a session the empty line says that no tool is running.
#[semio_framework_async_macros::async_test]
async fn empty_submit_during_a_session_fires_the_state_confirm_and_commits() {
    let models = CadPaneModels(vec![(CadPaneId::Shape, "shape-model-test".into(), semio_s_artifact_cad_cad_model::geometry::semio_model_snapshot_from_objects(&[]))]);
    let mut runtime = CadPlayRuntime::default();
    assert!(start_interaction_session(&mut runtime, CadPaneId::Shape, "primitive.box"));
    {
        let session = runtime.engagement_session.as_mut().expect("session");
        assert!(apply_event(session, "pointer.down", Some(&semio_framework_value::DslValue::Array(vec![semio_framework_value::DslValue::float(0.0), semio_framework_value::DslValue::float(0.0), semio_framework_value::DslValue::float(0.0)]))));
        assert!(apply_event(session, "pointer.down", Some(&semio_framework_value::DslValue::Array(vec![semio_framework_value::DslValue::float(2.0), semio_framework_value::DslValue::float(3.0), semio_framework_value::DslValue::float(0.0)]))));
        assert_eq!(session.state, "first_corner_height");
    }
    runtime.engagement_input = "2".into();
    assert!(engagement_submit_entries(&models, &std::sync::Arc::<semio_s_artifact_cad_cad_interaction::CommitScene>::default, &mut runtime, CadPaneId::Shape).is_empty(), "the typed height is a scalar entry, not a commit");
    assert_eq!(runtime.engagement_session.as_ref().map(|session| session.state.as_str()), Some("first_corner_height"));
    assert!(runtime.engagement_input.is_empty(), "a consumed scalar entry clears the published line");
    let entries = engagement_submit_entries(&models, &std::sync::Arc::<semio_s_artifact_cad_cad_interaction::CommitScene>::default, &mut runtime, CadPaneId::Shape);
    assert_eq!(entries.len(), 1, "accepting the height reaches `ready` and commits exactly one box: {entries:?}");
    assert!(matches!(entries[0], CadToolEntry::Create { pane: CadPaneId::Shape, .. }));
    assert!(runtime.engagement_session.is_none(), "the committed session is closed");
    assert_eq!(runtime.engagement_step, "Committed 1 object(s)");
    assert!(engagement_submit_entries(&models, &std::sync::Arc::<semio_s_artifact_cad_cad_interaction::CommitScene>::default, &mut runtime, CadPaneId::Shape).is_empty());
    assert_eq!(runtime.engagement_step, "No tool");
}

/// ✋️ LAW: a confirmation is always answered; a state with nothing to confirm says so and keeps the tool.
#[semio_framework_async_macros::async_test]
async fn a_confirmation_a_state_cannot_take_is_answered_and_keeps_the_tool() {
    let models = CadPaneModels(vec![(CadPaneId::Shape, "shape-model-test".into(), semio_s_artifact_cad_cad_model::geometry::semio_model_snapshot_from_objects(&[]))]);
    let mut runtime = CadPlayRuntime::default();
    assert!(start_interaction_session(&mut runtime, CadPaneId::Shape, "primitive.box"));
    assert!(engagement_submit_entries(&models, &std::sync::Arc::<semio_s_artifact_cad_cad_interaction::CommitScene>::default, &mut runtime, CadPaneId::Shape).is_empty());
    assert_eq!(runtime.engagement_step, "Not yet");
    assert_eq!(runtime.engagement_session.as_ref().map(|session| session.state.as_str()), Some("first_corner"));
}
//#endregion 🔖️EngagementSubmit

//#region 🔖️EngagementCommit
/// 🧵️ One engagement is at most one history item (design §17.4): every non-committing step (keystroke, start, pointer move,
/// pick) is window-transient state only, and the committing step — the empty line, which is the state's `confirm` into the
/// box's `ready` commit state — is the one stamped edit: an `insert-element` on the shape pane's model child, with no
/// parent mutation and no config edit (design §20.15).
#[semio_framework_async_macros::async_test]
async fn engagement_steps_are_window_state_until_the_one_committing_edit() {
    use semio_framework_pack_json::json;
    let mut mounted = new_app().await;
    let scene = mounted.snapshot().expect("snapshot");
    let children = mounted.test_child_content_view();
    let shape_child = semio_s_artifact_cad_cad_model::snapshot::cad_pane_model(&scene, CadPaneId::Shape).expect("the demo document composes a shape child").child_id.clone();
    let config = CadConfig::default();
    let history = empty_history();
    let operation = semio_plugin::AppOperationContext { app_instance_id: TEST_INSTANCE, parent_document_id: "cad-test-document".into(), operation_id: 1, generation: 1, canonical_base_revision: [0; 32], retained: UNBOUNDED_STEP_GRANT, authoring_seed: "seed-engagement".into() };
    let mut transient = CadWorldWindowTransient::default();
    let mut step = |action: &str, args: Value, what: &str| {
        let doc = ArtifactView::with_children(&scene, &history, children.clone()).bound_to_operation(operation.clone());
        let cfg = ConfigView { snapshot: &config, window: None };
        let mut ctx = CadDispatchCtx::new(CadInteractionSnapshot::default(), None, transient.clone());
        let emit = command_from_action(action, Some(&args)).dispatch(&doc, &cfg, &mut ctx).unwrap_or_else(|fault| panic!("{what}: {fault:?}"));
        if let Some(next) = ctx.next_window_transient.take() {
            transient = next;
        }
        emit
    };
    let window_only = |emit: &Emit<CadMutation, CadConfigMutation>, what: &str| {
        assert!(emit.config_mutations.is_empty() && emit.transaction.is_none(), "{what} is no config edit and opens no transaction");
        assert!(emit.artifact_mutations.is_empty() && emit.child_preparations.is_empty(), "{what} touches no document");
    };
    for (index, character) in ["B", "Bo", "Box"].iter().enumerate() {
        window_only(&step("engagementInput", json!({ "pane": "shape", "value": character }), "keystroke"), &format!("keystroke {index}"));
    }
    window_only(&step("engagementPossibleSelect", json!({ "pane": "shape", "possibleId": "primitive.box" }), "start"), "starting the interaction");
    window_only(&step("worldPointerMove", json!({ "position": [0.5, 0.5, 0.0] }), "move"), "a pointer move");
    for point in [[0.0, 0.0, 0.0], [2.0, 3.0, 0.0]] {
        window_only(&step("worldPointerDown", json!({ "pane": "shape", "position": point }), "pick"), "a non-committing pick");
    }
    window_only(&step("engagementInput", json!({ "pane": "shape", "value": "2" }), "height"), "the height keystroke");
    window_only(&step("engagementSubmit", json!({ "pane": "shape" }), "apply"), "applying the typed height");
    let mut emit = step("engagementSubmit", json!({ "pane": "shape" }), "commit");
    drop(step);
    assert!(emit.transaction.as_ref().is_some_and(|transaction| transaction.tool == "s.cad.cad@1/*#editor#primitive.box"), "the commit is its own stamped edit: {:?}", emit.transaction);
    assert!(emit.config_mutations.is_empty() && emit.artifact_mutations.is_empty(), "the commit edits neither the config nor the parent document");
    let mut ready = false;
    for _ in 0..4096 {
        match semio_plugin::artifact_app_laws::run_fixture_effect(UNBOUNDED_STEP_GRANT, |effect| emit.prepare_child_one(effect)).expect("funded fixture effect").expect("bounded child preparation") {
            semio_plugin::app::ChildEmitPreparationStep::Ready(_) => {
                ready = true;
                break;
            }
            semio_plugin::app::ChildEmitPreparationStep::Pending(_) => {}
            semio_plugin::app::ChildEmitPreparationStep::Refused(fault, _) => panic!("child preparation refused: {}", fault.message),
        }
    }
    assert!(ready, "the commit's child edit prepares within its bound");
    let groups: Vec<(String, String, usize)> = emit
        .child_emits
        .iter()
        .map(|child| (child.slot.clone(), child.child_id.clone(), child.ops.len()))
        .chain(emit.owned_child_emits.iter().filter_map(|owned| Some((owned.metadata()?.slot.clone(), owned.metadata()?.child_id.clone(), owned.mutations::<semio_s_artifact_stdio_semio_model::schema::mutations::SemioModelMutation>().map_or(0, <[_]>::len)))))
        .collect();
    assert_eq!(groups.len(), 1, "one pane child receives the box");
    assert_eq!((groups[0].0.as_str(), groups[0].1.as_str(), groups[0].2), ("shapeModel", shape_child.as_str(), 1), "one `insert-element` on the shape pane's child");
    let runtime = cad_runtime_from(&config, &transient);
    assert!(runtime.engagement_session.is_none());
    assert_eq!(runtime.engagement_step, "Committed 1 object(s)");
    std::mem::forget(emit);
    drop(children);
    close(&mut mounted);
}
//#endregion 🔖️EngagementCommit

//#region 🔖️InteractionScope
/// 🎯️ A hover on the `cad` domain repaints the four world bodies and nothing else — never the
/// framework's `Full` fallback (every window body, every panel, the rails) on pointer motion; a
/// selection adds the Inspection and Artifact panels plus the HUD count; a verb on a foreign domain
/// is handed back to the framework.
#[semio_framework_async_macros::async_test]
async fn cad_interaction_scope_keeps_hover_to_the_world_bodies() {
    use semio_framework::kernel::UiDirtyScope;
    use semio_plugin::InteractionVerb;
    let Some(UiDirtyScope::Partial { window_bodies, panel_bodies, utilities, tools, engagements, measures, labels }) = cad_interaction_scope(InteractionVerb::Hover, &[CAD_INTERACTION_DOMAIN]) else {
        panic!("hover answers a partial scope");
    };
    assert_eq!(window_bodies, CAD_WORLD_BODY_KEYS.map(str::to_string).to_vec());
    assert!(panel_bodies.is_empty() && !utilities && !tools && !engagements && !measures && !labels);
    let Some(UiDirtyScope::Partial { panel_bodies, engagements, .. }) = cad_interaction_scope(InteractionVerb::Select, &[CAD_INTERACTION_DOMAIN]) else {
        panic!("select answers a partial scope");
    };
    assert_eq!(panel_bodies, vec![inspection::CAD_PLAY_BODY_PROPERTIES.to_string(), document::CAD_PLAY_BODY_ARTIFACT.to_string()]);
    assert!(engagements);
    assert_eq!(cad_interaction_scope(InteractionVerb::SetGranularity, &[CAD_INTERACTION_DOMAIN]), Some(UiDirtyScope::None));
    assert_eq!(cad_interaction_scope(InteractionVerb::Hover, &["vortex"]), None);
    assert_eq!(cad_interaction_scope(InteractionVerb::Hover, &[]), None);
}
//#endregion 🔖️InteractionScope

//#region 🔖️RenderCostProbe
/// 🩺️ Where a warm window render spends its time (a probe, printed with `--nocapture`; the only
/// assertion is that a warm render is cheaper than a cold one).
#[semio_framework_async_macros::async_test]
async fn world_scene_render_cost_probe() {
    let view = forest_view();
    let options = CadDislocateOptions::default();
    let cold = std::time::Instant::now();
    let _ = edit::build_world_scene_for_pane(&view, CadPaneId::Building, "cad.play.scene3d/building", None, options, semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::En).expect("scene");
    let cold = cold.elapsed();
    let warm = std::time::Instant::now();
    for _ in 0..10 {
        let _ = edit::build_world_scene_for_pane(&view, CadPaneId::Building, "cad.play.scene3d/building", None, options, semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::En).expect("scene");
    }
    let warm = warm.elapsed() / 10;
    let composed = view.panes.pane(CadPaneId::Building);
    let lane = std::time::Instant::now();
    let meshes = edit::world_meshes_json_cached(CadPaneId::Building, composed.genesis.as_ref(), &composed.objects, composed.geometry(CadPaneId::Building), composed.geometry_stamp());
    let lane = lane.elapsed();
    let carrier = std::time::Instant::now();
    let _ = semio_plugin::paged_text_carrier("meshes", &meshes);
    let carrier = carrier.elapsed();
    assert!(warm < cold);
}
//#endregion 🔖️RenderCostProbe

//#region 🔖️PaneSolidExport
/// ⚖️ A pane's current export writes the pane's real geometry: the forest's Building pane has world-space solids and
/// exports as STEP, OBJ and STL files — never the empty spatial fallback (io-matrix 27 19:5x measured
/// `cad.current.spatial.dsl` with `objects: []` for all three). The files' parsers (ISO 10303-21 structure, three.js
/// OBJ/STL loaders) judge them live in `verify io`.
#[semio_framework_async_macros::async_test]
async fn current_pane_exports_its_real_solids() {
    let view = forest_view();
    let mut kernel = cad_brep_kernel();
    assert!(!collect_pane_solids(&mut kernel, &view, CadPaneId::Building).is_empty(), "the Building pane has solids");
    for (format, extension) in [("step", ".step"), ("obj", ".obj"), ("stl", ".stl")] {
        let export = export_solid_for_pane(&view, CadPaneId::Building, format).expect("a solid export");
        assert!(export.filename.ends_with(extension), "{} names its format", export.filename);
    }
}
//#endregion 🔖️PaneSolidExport

/// 🗂️ How many catalogue rows one set of window measures carries.
fn catalogue_rows(measures: &[semio_plugin::WindowMeasure]) -> usize {
    measures
        .iter()
        .filter_map(|measure| match measure {
            semio_plugin::WindowMeasure::Group { id, children, .. } if id == semio_plugin::CATALOGUE_MEASURE_ID => Some(children),
            _ => None,
        })
        .flatten()
        .map(|category| match category {
            semio_plugin::WindowMeasure::Group { children, .. } => children.len(),
            _ => 0,
        })
        .sum()
}

/// 🗂️ LAW: the catalogue is published with the window's measures; a pointer move asks for no measures, so 100 moves of a
/// running tool publish no catalogue row again.
#[semio_framework_async_macros::async_test]
async fn a_hundred_pointer_moves_publish_no_catalogue_row_again() {
    use semio_framework::kernel::UiDirtyScope;
    let scene = forest_play_scene();
    let config = CadConfig::default();
    let published = {
        let history = empty_history();
        let doc = ArtifactView::new(&scene, &history);
        let view = ViewModel {
            window_id: Some("cad-window-shape".into()),
            window_instances: vec![semio_plugin::ViewWindowInstance { id: "cad-window-shape".into(), window_kind_id: shape::WINDOW_KIND_ID.into() }],
            ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
        };
        let app = CadPlayApp::default();
        window_measures_direct(&app, &doc, &config, &view).values().map(|measures| catalogue_rows(measures)).sum::<usize>()
    };
    assert!(published > 12, "the first publication carries the rows: {published}");
    let app = CadPlayApp::default();
    let (_, mut transient) = drive_engagement(&app, &scene, "engagementPossibleSelect", Some(json!({ "pane": "shape", "possibleId": "primitive.box" })), &config, &CadWorldWindowTransient::default()).expect("start the box");
    let mut again = 0;
    for step in 0..100 {
        let (emit, next) = drive_engagement(&app, &scene, "worldPointerMove", Some(json!({ "position": [f64::from(step) * 0.1, 0.0, 0.0] })), &config, &transient).expect("move");
        transient = next;
        match emit.ui_scope {
            UiDirtyScope::None => {}
            UiDirtyScope::Partial { measures: false, .. } => {}
            _ => again += published,
        }
    }
    assert_eq!(again, 0, "a pointer move asks for no window measures");
}

/// 🖱️ Pointer preview leaves authored parameter collection to the inspector that renders those fields.
#[semio_framework_async_macros::async_test]
async fn pointer_preview_leaves_authored_shape_parameters_to_inspection() {
    use semio_s_artifact_cad_cad_editor_fixture_view::render_registered_fixture_app;
    use semio_s_artifact_cad_cad_kit::{cad_authored_shapes_built, element_shape, entry_text};
    use semio_ui_locale::{Locale, Terminology};

    let mut app = new_app().await;
    let before = pane_model(&app, CadPaneId::Shape).await;
    let meta = window_meta("cad-window-shape", shape::WINDOW_KIND_ID);
    let view_state = meta.view_state.as_deref().expect("view for the addressed Shape window");
    async fn step(app: &mut CadFixtureApp, meta: &semio_plugin::ActionMeta, action: &str, args: Value) {
        let command = command_from_action(action, Some(&args));
        dispatch_original_fixture_command(&mut app.0, &command, meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap_or_else(|fault| panic!("{action}: {fault:?}"));
        settle(app).await;
    }
    let fixture: Value = semio_framework_pack_json::from_json_str(include_str!("authored-shape-preview.instances.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("shared pointer fixture");
    let box_case = &fixture["box"];
    let cone_case = &fixture["cone"];
    let point = |position: &Value| json!({"pane": "shape", "position": position, "unitsPerPixel": fixture["unitsPerPixel"]});
    step(&mut app, &meta, "engagementPossibleSelect", json!({"pane": "shape", "possibleId": "primitive.box"})).await;
    step(&mut app, &meta, "worldPointerDown", point(&box_case["anchor"])).await;
    let initial_shape_collections = cad_authored_shapes_built();
    let mut previews = Vec::new();
    for position in box_case["moves"].as_array().expect("box moves") {
        step(&mut app, &meta, "worldPointerMove", point(position)).await;
        let tree = render_registered_fixture_app(&mut app.0, shape::BODY_KEY, view_state, app.1.cx()).await.expect("render the addressed world body");
        let world: semio_plugin::World3dScene = semio_plugin::artifact_app_laws::decode_fixture_scene_with_lanes(&tree).expect("decode the Shape world");
        previews.push(world.engagement_preview_json.expect("world pointer move publishes a preview"));
    }
    assert!(previews.iter().all(|preview| preview.contains("box-preview")), "{previews:?}");
    assert_ne!(previews[0], previews[1], "the pointer changes the box preview before committing");
    assert_eq!(cad_authored_shapes_built() - initial_shape_collections, box_case["expectedShapeReads"].as_u64().unwrap() as usize, "world pointer renders do not collect inspector parameters");
    assert_eq!(pane_model(&app, CadPaneId::Shape).await, before, "pointer previews leave the model child unchanged");

    step(&mut app, &meta, "engagementAbort", json!({"pane": "shape"})).await;
    step(&mut app, &meta, "engagementPossibleSelect", json!({"pane": "shape", "possibleId": "solid.cone"})).await;
    for position in cone_case["points"].as_array().expect("cone points") {
        step(&mut app, &meta, "worldPointerDown", point(position)).await;
    }
    let after = pane_model(&app, CadPaneId::Shape).await;
    assert_eq!(after.elements.len(), before.elements.len() + 1, "one cone was committed");
    let authored = after.elements.iter().find(|element| before.elements.iter().all(|prior| prior.id != element.id)).expect("new cone element");
    assert!(element_shape(authored).is_some(), "the cone records its authored parameters on the live model child");

    let panel = {
        let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
        let selection = selecting(&[authored.id.as_str()]);
        let view = CadPlayView::of(&app.snapshot().expect("snapshot"), &app.test_child_content_view(), CadPlayRuntime::default(), selection).with_axes(Terminology::Native, Locale::En);
        let before_inspection = cad_authored_shapes_built();
        let panel = inspection::build_properties_panel(&view, cad_labels(view_state), None, &semio_plugin::TreeWindows::unhosted()).expect("render selected cone properties");
        assert_eq!(cad_authored_shapes_built() - before_inspection, cone_case["expectedShapeReads"].as_u64().unwrap() as usize, "inspection reads the authored map once");
        semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(panel)).expect("project the inspector")
    };
    close(&mut app);
    let projected: Value = semio_framework_pack_json::from_json_str(&panel, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("decode the inspector tree");
    let mut nodes = vec![&projected];
    let input = loop {
        let node = nodes.pop().expect("the selected cone shows its top radius input");
        if node["key"].as_str() == Some("cad-play-inspector.object.shape.topRadius.input") {
            break node;
        }
        nodes.extend(node["children"].as_array().into_iter().flatten());
    };
    assert_eq!(input["component"]["value"].as_str(), Some(entry_text(cone_case["expectedTopRadius"].as_f64().unwrap(), 3, "m", Locale::En).as_str()));
}

/// 🖱️ LAW: a click is never dropped. Three clicks of the cone with no pointer move between them — centre, radius, height,
/// each still naming revision 0 although the height step draws along its own axis — take the tool to its last step, with
/// the click's ray from the host and without it.
#[semio_framework_async_macros::async_test]
async fn three_clicks_without_a_move_between_them_all_count() {
    let scene = forest_play_scene();
    let config = CadConfig::default();
    let app = CadPlayApp::default();
    for rayed in [true, false] {
        let (_, mut transient) = drive_engagement(&app, &scene, "engagementPossibleSelect", Some(json!({ "pane": "shape", "possibleId": "solid.cone" })), &config, &CadWorldWindowTransient::default()).expect("start the cone");
        for (position, step) in [([0.0, 0.0, 0.0], "radius"), ([2.0, 0.0, 0.0], "height"), ([3.0, 1.0, 0.0], "top")] {
            let click = if rayed {
                json!({ "pane": "shape", "position": position, "revision": 0.0, "rayOrigin": [position[0], position[1] - 10.0, position[2] + 4.0], "rayDirection": [0.0, 0.928_476_690_885_259_3, -0.371_390_676_354_103_7] })
            } else {
                json!({ "pane": "shape", "position": position, "revision": 0.0 })
            };
            let (_, next) = drive_engagement(&app, &scene, "worldPointerDown", Some(click), &config, &transient).expect("click");
            transient = next;
            assert_eq!(transient.engagement_step, step, "the click at {position:?} counts, rayed {rayed}");
        }
    }
}
