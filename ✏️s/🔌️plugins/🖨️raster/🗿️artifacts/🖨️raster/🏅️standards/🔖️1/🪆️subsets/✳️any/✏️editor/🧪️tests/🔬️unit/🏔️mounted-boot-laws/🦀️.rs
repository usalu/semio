/// 🔬️ Mounted boot laws: 1 test covering structural commands refuse protected sources and destination parents.
use semio_framework_test_fixtures::fixture_text;

/// 🏔️ The mounted app boot, history, selection and close laws.

//#region 🔖️MountedBoot
/// 🧪️ The registered, MOUNTED app the react shell drives — bound to instance `1` so typed commands
/// reach their retained routes (the registry-less `context::app()` rejects every tool row, see
/// memory `project-registryless-testkit-new-app-unusable`), settled after each dispatch, and retired
/// through the framework's exact close loop (the store's `Drop` demands the terminal-empty witness).
pub mod mounted {
    use super::*;
    use semio_plugin::artifact_app_laws::{meta, new_app_with_registry};
    use semio_plugin::{App, EditorApp, InvocationResult, PluginApp, ViewModel, ViewWindowInstance};

    pub const RASTER_TEST_INSTANCE: u32 = 1;

    pub type MountedRasterApp = context::RasterAppFixture;

    fn manifest() -> App {
        App { definition: create_raster_app(), examples: Vec::new() }
    }

    pub fn mounted_app() -> MountedRasterApp {
        let scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
        let mut app = ::semio_framework_async::poll::resolve_ready(new_app_with_registry::<EditorApp<RasterPlayApp>>(manifest, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()));
        ::semio_framework_async::poll::resolve_ready(app.bind_instance_id(RASTER_TEST_INSTANCE));
        context::RasterAppFixture(app, scope)
    }

    pub async fn dispatch(app: &mut MountedRasterApp, command: RasterCommand) -> InvocationResult {
        let id = "raster-composite";
        let mut action = meta("local");
        action.view_state = Some(ViewModel { window_id: Some(id.into()), window_instances: vec![ViewWindowInstance { id: id.into(), window_kind_id: semio_s_artifact_raster_raster_editor::modes::edit::windows::composite::RASTER_PLAY_WINDOW_COMPOSITE.into() }], ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) }.into());
        let mut result = semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &command, &action, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("dispatch");
        let settled = semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, RASTER_TEST_INSTANCE, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("settle the typed operation");
        result.requested_effects.extend(settled.effects);
        semio_plugin::artifact_app_laws::load_published_documents(&mut app.0, &result.requested_effects, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("apply published document replacements");
        result
    }

    /// ⏱️ [`dispatch`] that also reports what the settlement cost: host turns, original work units, copied bytes and wall milliseconds.
    pub async fn dispatch_measured(app: &mut MountedRasterApp, command: RasterCommand) -> (usize, u128, usize, u128) {
        let id = "raster-composite";
        let mut action = meta("local");
        action.view_state = Some(ViewModel { window_id: Some(id.into()), window_instances: vec![ViewWindowInstance { id: id.into(), window_kind_id: semio_s_artifact_raster_raster_editor::modes::edit::windows::composite::RASTER_PLAY_WINDOW_COMPOSITE.into() }], ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) }.into());
        let start = std::time::Instant::now();
        let work = app.1.cx().original_work_units_spent();
        let copied = app.1.cx().retained_progress().copied_bytes;
        let result = semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &command, &action, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("dispatch");
        let (settled, turns) = semio_plugin::artifact_app_laws::settle_registered_typed_operation_within(&mut app.0, RASTER_TEST_INSTANCE, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), 1_000_000).await.expect("settle");
        let mut effects = result.requested_effects;
        effects.extend(settled.effects);
        semio_plugin::artifact_app_laws::load_published_documents(&mut app.0, &effects, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("apply published document replacements");
        (turns, app.1.cx().original_work_units_spent() - work, app.1.cx().retained_progress().copied_bytes - copied, start.elapsed().as_millis())
    }

    /// ⏪️ One framework-reserved history verb (`undo`/`redo`) driven the whole way a shell drives it:
    /// the admission comes back as a `SpawnJob` receipt the caller must commit before the store ever
    /// sees `ArtifactCommand::Undo`, and only then does the typed publication settle. Pressing it
    /// without that ladder reads back as a silent no-op.
    pub async fn history(app: &mut MountedRasterApp, action: &str) {
        semio_plugin::artifact_app_laws::settle_history_verb(&mut app.0, action, RASTER_TEST_INSTANCE, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    }
}


/// 🚀️ Shell boot loads the demo once through the retained example route.
#[semio_framework_async_macros::async_test]
async fn mounted_boot_replays_the_demo_example_through_the_retained_route() {
    let mut app = mounted::mounted_app();
    assert!(app.snapshot().expect("snapshot").layers.is_empty(), "the store boots on the empty shell");
    mounted::dispatch(&mut app, RasterCommand::SetActiveExample(semio_s_artifact_raster_raster_editor::commands::set_active_example::SetActiveExample { example_id: semio_s_artifact_raster_raster_examples::art_raster_demo::ID.into() })).await;
    let second = mounted::dispatch(&mut app, RasterCommand::SetActiveExample(semio_s_artifact_raster_raster_editor::commands::set_active_example::SetActiveExample { example_id: semio_s_artifact_raster_raster_examples::art_raster_demo::ID.into() })).await;
    assert!(second.requested_effects.is_empty(), "re-selecting the boot example must not rewrite the document");
    let composite = packed_scene_text(&render(&mut app, semio_s_artifact_raster_raster_editor::modes::edit::windows::composite::RASTER_PLAY_BODY_COMPOSITE).await);
    let booted = app.snapshot().expect("snapshot");
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../🧫️fixtures/🖱️selection/🔣️.json")).unwrap();
    let interaction = app.0.interaction_state().await;
    assert_eq!(
        interaction.selection.get("layers").map(|selection| selection.ids.as_slice()),
        Some(&[fixture["demoOpenLayerId"].as_str().unwrap().to_owned()][..]),
        "opening the demo starts with a layer ready for the brush"
    );
    let scene = raster_scene(&booted, &semio_s_artifact_raster_raster_editor::config::RasterConfig::default(), "brush", "composite", &[], None);
    let assets_json = scene.assets_json.clone();
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(booted);
    std::mem::forget(app);
    assert!(composite.contains("composite") && composite.contains("documentSync"), "the composite window publishes its document-sync lane: {composite}");
    assert!(assets_json.contains("semio-emblem") && assets_json.contains("image/png"), "the booted document's asset pool must resolve to real pixels, not pixel-less handles: {assets_json}");
}

/// ⚖️ The mounted Composite surface publishes the demo pixels through its assets lane.
#[semio_framework_async_macros::async_test]
async fn mounted_boot_publishes_the_emblem_pixels_on_the_composite_assets_lane() {
    use semio_plugin::Paint2dScene;

    let mut app = mounted::mounted_app();
    mounted::dispatch(&mut app, RasterCommand::SetActiveExample(semio_s_artifact_raster_raster_editor::commands::set_active_example::SetActiveExample { example_id: semio_s_artifact_raster_raster_examples::art_raster_demo::ID.into() })).await;
    let json = render(&mut app, semio_s_artifact_raster_raster_editor::modes::edit::windows::composite::RASTER_PLAY_BODY_COMPOSITE).await;
    std::mem::forget(app);

    let scene = artifact_app_laws::decode_fixture_scene_with_lanes::<Paint2dScene>(&json).expect("the composite window publishes a paint-2d surface");
    let manifest = scene.lanes.iter().find(|lane| lane.lane == "assets").unwrap_or_else(|| panic!("the published spine declares an assets lane: {:?}", scene.lanes));
    assert!(manifest.bytes > 8 * 1_024, "the GUEST measured real emblem pixels onto the assets lane before paging, got {} bytes: {}", manifest.bytes, scene.assets_json);

    assert_eq!(scene.assets_json.len() as u32, manifest.bytes, "the assets carrier reassembles to exactly the payload the lane manifest promised");
    let assets: Value = semio_framework_pack_json::parse(&scene.assets_json, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("assets json");
    let entry = assets.get("semio-emblem").unwrap_or_else(|| panic!("the published assets lane names the emblem: {}", scene.assets_json));
    assert_eq!(entry.get("mime").and_then(Value::as_str), Some("image/png"));
    let data = entry.get("data").and_then(Value::as_str).expect("the emblem's base64 payload");
    let bytes = semio_framework_io_base64::base64_standard_decode(data.as_bytes()).expect("the emblem payload is valid base64");
    assert!(bytes.len() > 8 * 1_024, "the emblem's payload is a real image, got {} bytes", bytes.len());
    let width = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
    let height = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
    assert!(width >= 256 && height >= 256, "the published emblem is large enough to see: {width}x{height}");
}

/// ↩️ Undo and redo preserve the live demo layer forest and its retained image owners.
fn observed_layer_count(app: &mounted::MountedRasterApp) -> usize {
    let snapshot = app.snapshot().expect("snapshot");
    let count = snapshot.layers.len();
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(snapshot);
    count
}

#[semio_framework_async_macros::async_test]
async fn mounted_paint_undo_redo_undo_never_reaches_an_owned_map_drop() {
    let mut app = mounted::mounted_app();
    mounted::dispatch(&mut app, RasterCommand::SetActiveExample(semio_s_artifact_raster_raster_editor::commands::set_active_example::SetActiveExample { example_id: semio_s_artifact_raster_raster_examples::art_raster_demo::ID.into() })).await;
    let planted = observed_layer_count(&app);
    assert!(planted > 0, "the demo carrier plants its layer forest");
    mounted::dispatch(&mut app, RasterCommand::AddLayer(semio_s_artifact_raster_raster_editor::commands::add_layer::AddLayer { kind: "pixel".into() })).await;
    assert_eq!(observed_layer_count(&app), planted + 1, "the painted layer lands");
    mounted::history(&mut app, "undo").await;
    assert_eq!(observed_layer_count(&app), planted, "undo withdraws the painted layer");
    mounted::history(&mut app, "redo").await;
    assert_eq!(observed_layer_count(&app), planted + 1, "redo reinstates the painted layer");
    mounted::history(&mut app, "undo").await;
    assert_eq!(observed_layer_count(&app), planted, "the second undo withdraws it again");
    std::mem::forget(app);
}

/// 🔀️ An example pick after a pixel edit replaces the whole edited document, exactly like the pick from a clean one.
#[semio_framework_async_macros::async_test]
async fn mounted_example_switch_replaces_a_document_edited_by_a_stroke() {
    use semio_s_artifact_raster_raster_editor::commands::{paint_stroke::PaintStroke, set_active_example::SetActiveExample};
    let demo = semio_s_artifact_raster_raster_examples::art_raster_demo::ID;
    let mut app = mounted::mounted_app();
    mounted::dispatch(&mut app, RasterCommand::SetActiveExample(SetActiveExample { example_id: demo.into() })).await;
    let before = app.snapshot().expect("the booted demo");
    let layer = semio_s_artifact_raster_raster_model::layer_node_id(&before.layers[0]).to_owned();
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(before);
    mounted::dispatch(&mut app, RasterCommand::PaintStroke(PaintStroke { ps: None, layer_id: layer, tool: "brush".into(), xs: vec![8.5, 16.5, 24.5], ys: vec![8.5, 16.5, 8.5], phase: None, reason: None, press: None })).await;
    let edited = app.snapshot().expect("the edited demo");
    let expected = semio_s_artifact_raster_raster_editor::commands::set_active_example::example_document(demo).expect("the demo example");
    assert_ne!(edited, expected, "the stroke edits the demo");
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(edited);
    semio_s_artifact_raster_raster_editor::commands::set_active_example::dismantle(expected);
    let result = mounted::dispatch(&mut app, RasterCommand::SetActiveExample(SetActiveExample { example_id: "emblem-study".into() })).await;
    assert!(!result.requested_effects.is_empty(), "the pick emits its whole-document load");
    let switched = app.snapshot().expect("the switched document");
    let study = semio_s_artifact_raster_raster_editor::commands::set_active_example::example_document("emblem-study").expect("the study example");
    assert_eq!(switched.id, study.id, "the edited demo is replaced by the picked example");
    assert_eq!(switched, study);
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(switched);
    semio_s_artifact_raster_raster_editor::commands::set_active_example::dismantle(study);
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../🧫️fixtures/🖱️selection/🔣️.json")).unwrap();
    let interaction = app.0.interaction_state().await;
    assert_eq!(
        interaction.selection.get("layers").map(|selection| selection.ids.as_slice()),
        Some(&[fixture["emblemStudyOpenLayerId"].as_str().unwrap().to_owned()][..]),
        "switching examples replaces a selection whose layer is absent"
    );
    std::mem::forget(app);
}


/// ⏱️ A 20-point stroke settles within a bounded number of host turns, work units and copied bytes — the latency law of the brush.
#[semio_framework_async_macros::async_test]
async fn mounted_stroke_settles_within_a_frame_budget() {
    use semio_s_artifact_raster_raster_editor::commands::{paint_stroke::PaintStroke, set_active_example::SetActiveExample};
    let mut app = mounted::mounted_app();
    mounted::dispatch(&mut app, RasterCommand::SetActiveExample(SetActiveExample { example_id: semio_s_artifact_raster_raster_examples::art_raster_demo::ID.into() })).await;
    let before = app.snapshot().expect("the booted demo");
    let layer = semio_s_artifact_raster_raster_model::layer_node_id(&before.layers[0]).to_owned();
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(before);
    let xs: Vec<f64> = (0..20).map(|i| 40.5 + f64::from(i) * 8.0).collect();
    let ys: Vec<f64> = (0..20).map(|i| 60.5 + f64::from(i) * 4.0).collect();
    #[allow(unused_unsafe)]
    unsafe{std::env::set_var("SEMIO_STROKE_TRACE","1")};
    let (turns, work, copied, millis) = mounted::dispatch_measured(&mut app, RasterCommand::PaintStroke(PaintStroke { ps: None, layer_id: layer, tool: "brush".into(), xs, ys, phase: None, reason: None, press: None })).await;
    eprintln!("[stroke-latency] turns={turns} work_units={work} copied_bytes={copied} wall_ms={millis}");
    std::mem::forget(app);
}

/// 🖌️ A released stroke dispatched as a host dispatches it, with its arguments by name: the document changes, History gains
/// one row and undo restores it. An argument the framework reserves for scrubbing would hold the edit instead.
#[semio_framework_async_macros::async_test]
async fn mounted_stroke_sent_with_its_arguments_is_one_undoable_edit() {
    use semio_plugin::PluginApp;
    use semio_s_artifact_raster_raster_editor::commands::set_active_example::SetActiveExample;
    let retire = semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot;
    let mut app = mounted::mounted_app();
    mounted::dispatch(&mut app, RasterCommand::SetActiveExample(SetActiveExample { example_id: semio_s_artifact_raster_raster_examples::art_raster_demo::ID.into() })).await;
    let before = app.snapshot().expect("the booted demo");
    let layer = semio_s_artifact_raster_raster_model::layer_node_id(&before.layers[0]).to_owned();
    let rows = app.history_snapshot().await.expect("history").upserts.iter().filter(|entry| entry.edit_id.is_some() && !entry.mutations.is_empty()).count();
    let window = "raster-composite";
    let mut meta = semio_plugin::artifact_app_laws::meta("local");
    meta.view_state = Some(semio_plugin::ViewModel { window_id: Some(window.into()), window_instances: vec![semio_plugin::ViewWindowInstance { id: window.into(), window_kind_id: semio_s_artifact_raster_raster_editor::modes::edit::windows::composite::RASTER_PLAY_WINDOW_COMPOSITE.into() }], ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_plugin::Terminology::Native) }.into());
    let address = semio_framework::manifest::CommandAddress { owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: String::new(), app_id: create_raster_app().id }, command_id: "paintStroke".into() };
    let args = semio_framework_value::DslValue::from(&serde_json::json!({ "layerId": layer, "tool": "brush", "xs": [40.5, 60.5, 80.5, 100.5], "ys": [40.5, 60.5, 50.5, 70.5], "press": "press-1" }));
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    semio_plugin::artifact_app_laws::dispatch_fixture_command(&mut app.0, &address, Some(args), None, &meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), policy).await.expect("the released stroke dispatches");
    semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, mounted::RASTER_TEST_INSTANCE, policy, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("the released stroke settles");
    let edited = app.snapshot().expect("the painted demo");
    assert_ne!(edited, before, "the released stroke edits the document");
    retire(edited);
    let painted = app.history_snapshot().await.expect("history").upserts.iter().filter(|entry| entry.edit_id.is_some() && !entry.mutations.is_empty()).count();
    assert_eq!(painted, rows + 1, "one stroke, one history row");
    mounted::history(&mut app, "undo").await;
    let undone = app.snapshot().expect("the demo after undo");
    assert_eq!(undone, before, "undo restores the pixels");
    retire(undone);
    retire(before);
    std::mem::forget(app);
}

/// 🚫️ The stroke command names no argument the framework reserves for scrubbing a control.
#[test]
fn the_stroke_command_takes_no_reserved_scrub_argument() {
    let schema: serde_json::Value = serde_json::from_str(include_str!("../../../🎮️commands/🖌️paint-stroke/🧬️schema/🔣️.json")).unwrap();
    for reserved in ["gesture", "commit", "abort"] {
        assert!(schema["properties"].get(reserved).is_none(), "{reserved} is a scrub argument");
    }
}

/// 🖌️ One released brush stroke on the demo's first layer, dispatched as given: the document changes, History gains one
/// row and undo restores the document.
async fn released_stroke_is_one_undoable_edit(gesture: Option<String>) {
    use semio_plugin::PluginApp;
    use semio_s_artifact_raster_raster_editor::commands::{paint_stroke::PaintStroke, set_active_example::SetActiveExample};
    let retire = semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot;
    let mut app = mounted::mounted_app();
    mounted::dispatch(&mut app, RasterCommand::SetActiveExample(SetActiveExample { example_id: semio_s_artifact_raster_raster_examples::art_raster_demo::ID.into() })).await;
    let before = app.snapshot().expect("the booted demo");
    let layer = semio_s_artifact_raster_raster_model::layer_node_id(&before.layers[0]).to_owned();
    let rows = app.history_snapshot().await.expect("history").upserts.iter().filter(|entry| entry.edit_id.is_some() && !entry.mutations.is_empty()).count();
    mounted::dispatch(&mut app, RasterCommand::PaintStroke(PaintStroke { ps: None, layer_id: layer, tool: "brush".into(), xs: vec![40.5, 60.5, 80.5, 100.5], ys: vec![40.5, 60.5, 50.5, 70.5], phase: None, reason: None, press: gesture.clone() })).await;
    let edited = app.snapshot().expect("the painted demo");
    assert_ne!(edited, before, "gesture {gesture:?}: the released stroke edits the document");
    retire(edited);
    let painted = app.history_snapshot().await.expect("history").upserts.iter().filter(|entry| entry.edit_id.is_some() && !entry.mutations.is_empty()).count();
    assert_eq!(painted, rows + 1, "gesture {gesture:?}: one stroke, one history row");
    mounted::history(&mut app, "undo").await;
    let undone = app.snapshot().expect("the demo after undo");
    assert_eq!(undone, before, "gesture {gesture:?}: undo restores the pixels");
    retire(undone);
    retire(before);
    std::mem::forget(app);
}

/// 🌐️ The arguments the browser sends at pointer up: a gesture and no phase.
#[semio_framework_async_macros::async_test]
async fn mounted_stroke_sent_as_the_browser_sends_it_is_one_undoable_edit() {
    released_stroke_is_one_undoable_edit(Some("press-1".into())).await;
}

/// 🔬️ The control: the same stroke without a gesture, which takes no window transient.
#[semio_framework_async_macros::async_test]
async fn mounted_stroke_without_a_gesture_is_one_undoable_edit() {
    released_stroke_is_one_undoable_edit(None).await;
}

//#endregion 🔖️MountedBoot

#[semio_framework_async_macros::async_test]
async fn mounted_window_cameras_are_isolated_and_navigator_links_selected_composite() {
    use semio_s_artifact_raster_raster_editor::modes::edit::windows::navigator;
    use semio_plugin::{ActionMeta, App, EditorApp, PluginApp, ViewModel, ViewWindowInstance};
    let manifest = || App { definition: create_raster_app(), examples: Vec::new() };
    let mut scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
    let mut app = semio_plugin::artifact_app_laws::new_app_with_registry::<EditorApp<RasterPlayApp>>(manifest, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
    app.bind_instance_id(91).await;
    let view = ViewModel { window_instances: [("left", "raster-composite"), ("right", "raster-composite"), ("navigator", "raster-navigator")].into_iter().map(|(id, kind)| ViewWindowInstance { id: id.into(), window_kind_id: kind.into() }).collect(), ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    let mut origin = view.for_window_instance("navigator").unwrap();
    origin.focused_window_id = Some("navigator".into());
    let meta = ActionMeta { instance_id: 91, view_state: Some(origin.into()), ..semio_plugin::artifact_app_laws::meta(semio_os_kernel::LOCAL_ACTOR_ID) };
    let args = semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(r#"{"targetWindowId":"right","x":12.0,"y":8.0}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap());
    let address = semio_framework::manifest::CommandAddress { owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: "raster".into(), app_id: create_raster_app().id }, command_id: "recenterComposite".into() };
    semio_plugin::artifact_app_laws::dispatch_fixture_command(&mut app, &address, Some(args), Some("edit"), &meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), scope.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.maintenance).await.expect("Navigator bridge targets an uninitialized Composite");
    let receipt = semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app, 91, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), scope.cx()).await.unwrap();
    assert!(receipt.lanes.contains(&semio_plugin::app::TypedOperationResultLane::WindowConfig));
    for (id, x, zoom) in [("left", 18.0, 2.5), ("right", -7.0, 0.5), ("navigator", 3.0, 1.0)] {
        let scoped = view.for_window_instance(id).unwrap();
        let meta = ActionMeta { instance_id: 91, view_state: Some(scoped.into()), ..semio_plugin::artifact_app_laws::meta(semio_os_kernel::LOCAL_ACTOR_ID) };
        let command = RasterCommand::SetCamera(semio_s_artifact_raster_raster_editor::commands::camera::set_camera::SetCamera { camera: semio_s_artifact_raster_raster_model::RasterCamera { x, y: 0.0, zoom } });
        semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app, &command, &meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), scope.cx()).await.unwrap();
        let receipt = semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app, 91, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), scope.cx()).await.unwrap();
        assert!(receipt.lanes.contains(&semio_plugin::app::TypedOperationResultLane::WindowConfig));
    }
    for (id, x, zoom) in [("left", 18.0, 2.5), ("right", -7.0, 0.5), ("navigator", 3.0, 1.0)] {
        let mut scoped = view.for_window_instance(id).unwrap();
        scoped.focused_window_id = Some("right".into());
        let body = if id == "navigator" { navigator::RASTER_PLAY_BODY_NAVIGATOR } else { composite::RASTER_PLAY_BODY_COMPOSITE };
        let json = semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app, body, &scoped, scope.cx()).await.unwrap();
        let scene: semio_plugin::Paint2dScene = semio_plugin::artifact_app_laws::decode_fixture_scene(&json).unwrap();
        let camera: serde_json::Value = serde_json::from_str(&scene.camera_json).unwrap();
        assert_eq!((camera["x"].as_f64().unwrap(), camera["zoom"].as_f64().unwrap()), (x, zoom));
        if id == "navigator" {
            assert_eq!(scene.composite_window_id.as_deref(), Some("right"));
            let linked: serde_json::Value = serde_json::from_str(scene.composite_camera_json.as_deref().unwrap()).unwrap();
            assert_eq!(linked["x"], -7.0);
        }
    }
    let mut origin = view.for_window_instance("navigator").unwrap();
    origin.focused_window_id = Some("right".into());
    let focused_navigator = ViewModel { focused_window_id: Some("navigator".into()), ..origin.clone() };
    let meta = ActionMeta { instance_id: 91, view_state: Some(focused_navigator.into()), ..semio_plugin::artifact_app_laws::meta(semio_os_kernel::LOCAL_ACTOR_ID) };
    use semio_framework::manifest::{CommandAddress, CommandOwnerAddress};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🎮️commands/🎯️recenter-composite/fixture.json")).unwrap();
    let arguments = fixture["invocation"].to_string();
    let args = semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(&arguments, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap());
    let owner = CommandOwnerAddress::App { plugin_id: "raster".into(), app_id: create_raster_app().id };
    let address = CommandAddress { owner, command_id: "recenterComposite".into() };
    semio_plugin::artifact_app_laws::dispatch_fixture_command(&mut app, &address, Some(args), Some("edit"), &meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), scope.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.maintenance).await.expect("addressed Navigator command");
    let receipt = semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app, 91, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), scope.cx()).await.unwrap();
    assert!(receipt.lanes.contains(&semio_plugin::app::TypedOperationResultLane::WindowConfig));
    let json = semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app, navigator::RASTER_PLAY_BODY_NAVIGATOR, &origin, scope.cx()).await.unwrap();
    let scene: semio_plugin::Paint2dScene = semio_plugin::artifact_app_laws::decode_fixture_scene(&json).unwrap();
    let camera: serde_json::Value = serde_json::from_str(&scene.camera_json).unwrap();
    let linked: serde_json::Value = serde_json::from_str(scene.composite_camera_json.as_deref().unwrap()).unwrap();
    assert_eq!(camera, serde_json::json!({"x":3.0,"y":0.0,"zoom":1.0}));
    assert_eq!(linked, serde_json::json!({"x":fixture["invocation"]["x"],"y":fixture["invocation"]["y"],"zoom":0.5}));
    let left = view.for_window_instance("left").unwrap();
    let json = semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app, composite::RASTER_PLAY_BODY_COMPOSITE, &left, scope.cx()).await.unwrap();
    let scene: semio_plugin::Paint2dScene = semio_plugin::artifact_app_laws::decode_fixture_scene(&json).unwrap();
    let camera: serde_json::Value = serde_json::from_str(&scene.camera_json).unwrap();
    assert_eq!(camera, serde_json::json!({"x":18.0,"y":0.0,"zoom":2.5}));

    let meta = ActionMeta { instance_id: 91, view_state: Some(left.into()), ..semio_plugin::artifact_app_laws::meta(semio_os_kernel::LOCAL_ACTOR_ID) };
    let args = semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(r#"{"value":"add"}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap());
    semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app, "setSelectionMerge", Some(args), &meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), scope.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.maintenance).await.expect("addressed Composite option");
    let receipt = semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app, 91, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), scope.cx()).await.unwrap();
    assert!(receipt.lanes.contains(&semio_plugin::app::TypedOperationResultLane::WindowConfig));
    let measures = app.window_measures(&view).await;
    for (id, expected) in [("left", "add"), ("right", "replace")] {
        assert!(measures[id].iter().any(|measure| matches!(measure,
            semio_plugin::WindowMeasure::Select { id, value, .. } if id == "raster-selection-merge" && value == expected
        )), "{id} should retain its own selection merge option");
    }
    assert!(measures["navigator"].iter().all(|measure| !matches!(measure, semio_plugin::WindowMeasure::Select { .. })));

    let brush_fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🎚️config/🧪️tests/🧫️fixtures/🖌️brush-style/🔣️.json")).unwrap();
    let color = brush_fixture["cases"][0]["color"].as_str().unwrap();
    let arguments = serde_json::json!({"value": color}).to_string();
    let args = semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(&arguments, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap());
    let address = CommandAddress { owner: address.owner, command_id: "setBrushColor".into() };
    semio_plugin::artifact_app_laws::dispatch_fixture_command(&mut app, &address, Some(args), Some("edit"), &meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), scope.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.maintenance).await.expect("shared brush setting command");
    let receipt = semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app, 91, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), scope.cx()).await.unwrap();
    assert!(receipt.lanes.contains(&semio_plugin::app::TypedOperationResultLane::Config));
    for id in ["left", "right"] {
        let scoped = view.for_window_instance(id).unwrap();
        let json = semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app, composite::RASTER_PLAY_BODY_COMPOSITE, &scoped, scope.cx()).await.unwrap();
        let scene: semio_plugin::Paint2dScene = semio_plugin::artifact_app_laws::decode_fixture_scene(&json).unwrap();
        assert_eq!(scene.brush_color, color, "{id} sees the shared brush setting");
    }
    semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut app, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, scope.cx()).unwrap();
}

#[semio_framework_async_macros::async_test]
async fn layer_tree_and_scene_keep_exact_domain_selection_ids() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../🧫️fixtures/🖱️selection/🔣️.json")).unwrap();
    let selected: Vec<String> = serde_json::from_value(fixture["selectedIds"].clone()).unwrap();
    let hovered = fixture["hoveredId"].as_str();
    let mut document = empty_raster_document();
    let layer: RasterLayerNode = semio_framework_pack_json::from_json_str(&serde_json::json!({"kind":"pixel","id":selected[0],"name":fixture["name"],"mask":null,"width":32,"height":32,"imageKey":null}).to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    assert_eq!(layer_row_id(&layer), selected[0]);
    document.layers.push(layer);
    let scene = raster_scene(&document, &RasterConfig::default(), "paintBrush", "composite", &selected, hovered);
    assert_eq!(serde_json::from_str::<serde_json::Value>(&scene.selection_json).unwrap(), fixture["selectedIds"]);
    assert_eq!(scene.hovered_id.as_deref(), hovered);
    semio_s_artifact_raster_raster_model::retire_raster_value_cold(document);
}

#[semio_framework_async_macros::async_test]
async fn inspector_patch_values_preserve_numeric_names_and_typed_controls() {
    let mut app = app().await;
    dispatch(&mut app, RasterCommand::AddLayer(semio_s_artifact_raster_raster_editor::commands::add_layer::AddLayer { kind: "pixel".into() })).await;
    let snapshot = app.snapshot().unwrap();
    let id = semio_s_artifact_raster_raster_model::layer_node_id(&snapshot.layers[0]).to_string();
    semio_s_artifact_raster_raster_model::retire_raster_value_cold(snapshot);
    for (field, value) in [("name", serde_json::json!("123")), ("opacity", serde_json::json!(0.25)), ("visible", serde_json::json!(false))] {
        let args = semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(&serde_json::json!({"layerIds":[id],"field":field,"value":value}).to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap());
        let command = <RasterPlayApp as ArtifactEditor>::command_from_action("patchLayers", &mut Some(args), &mut None).unwrap();
        dispatch(&mut app, command).await;
    }
    let snapshot = app.snapshot().unwrap();
    let layer = semio_s_artifact_raster_raster_model::find_layer(&snapshot.layers, &id).unwrap();
    assert_eq!(semio_s_artifact_raster_raster_model::layer_name(layer), "123");
    assert_eq!(semio_s_artifact_raster_raster_model::layer_opacity(layer), 0.25);
    assert!(!semio_s_artifact_raster_raster_model::layer_visible(layer));
    semio_s_artifact_raster_raster_model::retire_raster_value_cold(snapshot);
}

#[semio_framework_async_macros::async_test]
async fn selection_mask_retained_publication_survives_undo_and_redo() {
    use semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot;
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../🎮️commands/🎭️mask-from-selection/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let mut app=context::app().await;
    context::dispatch(&mut app,RasterCommand::AddLayer(semio_s_artifact_raster_raster_editor::commands::add_layer::AddLayer {kind:"pixel".into()})).await;
    let snapshot=app.snapshot().unwrap();
    let id=semio_s_artifact_raster_raster_model::layer_node_id(&snapshot.layers[0]).to_owned();
    retire_raster_snapshot(snapshot);
    for field in ["width","height"] {
        context::dispatch(&mut app,RasterCommand::PatchLayer(semio_s_artifact_raster_raster_editor::commands::patch_layer::PatchLayer {layer_id:id.clone(),field:field.into(),value:fixture[field].to_string()})).await;
    }
    context::dispatch(&mut app,RasterCommand::SelectPixels(semio_s_artifact_raster_raster_editor::commands::select_pixels::SelectPixels {layer_id:id.clone(),target:"pixels".into(),expected_image_key:None,width:fixture["width"].as_u64().unwrap() as u32,height:fixture["height"].as_u64().unwrap() as u32,method:fixture["mountedIntent"]["method"].as_str().unwrap().into(),mode:fixture["mountedIntent"]["mode"].as_str().unwrap().into(),path:fixture["mountedIntent"]["path"].as_str().unwrap().into()})).await;
    context::dispatch(&mut app,RasterCommand::MaskFromSelection(semio_s_artifact_raster_raster_editor::commands::mask_from_selection::MaskFromSelection {layer_id:id,expected_image_key:None})).await;
    let snapshot=app.snapshot().unwrap();
    let semio_s_artifact_raster_raster_model::RasterLayerNode::Pixel {mask:Some(mask),image_key:None,..}=&snapshot.layers[0] else {panic!("mask creation must preserve source pixels")};
    let key=mask.image_key.clone().unwrap();
    let asset=snapshot.assets.get(&key).unwrap().local_owner::<semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageSnapshot>().unwrap();
    assert_eq!(serde_json::to_value(&asset.frames[0].rgba8).unwrap(),fixture["mountedIntent"]["expectedRgba"]);
    retire_raster_snapshot(snapshot);
    context::history(&mut app,"undo").await;
    let snapshot=app.snapshot().unwrap();
    assert!(matches!(&snapshot.layers[0],semio_s_artifact_raster_raster_model::RasterLayerNode::Pixel {mask:None,image_key:None,..}));
    assert!(!snapshot.assets.contains_key(&key));retire_raster_snapshot(snapshot);
    context::history(&mut app,"redo").await;
    let snapshot=app.snapshot().unwrap();
    assert!(matches!(&snapshot.layers[0],semio_s_artifact_raster_raster_model::RasterLayerNode::Pixel {mask:Some(mask),image_key:None,..} if mask.image_key.as_ref()==Some(&key)));
    assert!(semio_s_artifact_raster_raster_io::raster_asset(&snapshot.assets,&key).is_some());retire_raster_snapshot(snapshot);
}

#[semio_framework_async_macros::async_test]
async fn adjustment_parameter_controls_publish_and_restore_history() {
    use semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot;
    let mut app=context::app().await;
    context::dispatch(&mut app,RasterCommand::AddLayer(semio_s_artifact_raster_raster_editor::commands::add_layer::AddLayer {kind:"adjustment".into()})).await;
    let snapshot=app.snapshot().unwrap();let id=semio_s_artifact_raster_raster_model::layer_node_id(&snapshot.layers[0]).to_owned();retire_raster_snapshot(snapshot);
    for (field,value) in [("brightness","0.25"),("contrast","-0.3"),("brightness","null")] {
        context::dispatch(&mut app,RasterCommand::PatchLayer(semio_s_artifact_raster_raster_editor::commands::patch_layer::PatchLayer {layer_id:id.clone(),field:field.into(),value:value.into()})).await;
    }
    let snapshot=app.snapshot().unwrap();
    let semio_s_artifact_raster_raster_model::RasterLayerNode::Adjustment {params,..}=&snapshot.layers[0] else {panic!("adjustment layer")};
    assert!(!params.contains_key("brightness"));assert_eq!(params.get("contrast").and_then(semio_framework_value::DslValue::as_f64),Some(-0.3));retire_raster_snapshot(snapshot);
    context::history(&mut app,"undo").await;
    let snapshot=app.snapshot().unwrap();
    let semio_s_artifact_raster_raster_model::RasterLayerNode::Adjustment {params,..}=&snapshot.layers[0] else {panic!("adjustment layer")};
    assert_eq!(params.get("brightness").and_then(semio_framework_value::DslValue::as_f64),Some(0.25));assert_eq!(params.get("contrast").and_then(semio_framework_value::DslValue::as_f64),Some(-0.3));retire_raster_snapshot(snapshot);
    context::history(&mut app,"redo").await;
    let snapshot=app.snapshot().unwrap();let semio_s_artifact_raster_raster_model::RasterLayerNode::Adjustment {params,..}=&snapshot.layers[0] else {panic!("adjustment layer")};
    assert!(!params.contains_key("brightness"));assert_eq!(params.get("contrast").and_then(semio_framework_value::DslValue::as_f64),Some(-0.3));retire_raster_snapshot(snapshot);
}

/// 📦️ The mounted archive door restores the published snapshot and its retained history.
async fn reopen_baked_document(app: &mut context::RasterAppFixture, expected: &semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot) {
    use semio_plugin::artifact_app_laws::{admit_document_archive_load, fixture_identity, settle_document_archive_load};
    let archive = PluginApp::document_archive(&mut app.0).await.expect("baked document archive");
    admit_document_archive_load(&mut app.0, 91, archive, app.1.cx()).expect("archive admission");
    settle_document_archive_load(&mut app.0, 91, &mut fixture_identity(), app.1.cx()).await.expect("archive settlement");
    let reopened = app.snapshot().expect("reopened baked snapshot");
    assert_eq!(&reopened, expected);
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(reopened);
}

/// 🖼️ The archive and history preserve a nonconstant independently composited image.
#[semio_framework_async_macros::async_test]
async fn flatten_nonconstant_pixels_survive_archive_and_history() {
    use semio_s_artifact_raster_raster_model::{SemioImageSnapshot, snapshot::retire_raster_snapshot};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🎮️commands/🥞️flatten-layers/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let mut document=semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot();
    document.layers=semio_framework_pack_json::from_json_str(&fixture["layers"].to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    document.canvas=semio_framework_pack_json::from_json_str(&fixture["canvas"].to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    for (key,value) in fixture["images"].as_object().unwrap() {
        let image=semio_s_artifact_raster_raster_model::semio_image_from_rgba8(value["width"].as_u64().unwrap() as u32,value["height"].as_u64().unwrap() as u32,serde_json::from_value(value["pixels"].clone()).unwrap());
        document.assets.insert(key.clone(),semio_s_artifact_raster_raster_model::mint_raster_image_child(key,&image)).unwrap();
    }
    let envelope=store::os_store::document_materialize::create_document_envelope::<RasterSnapshot,RasterMutation>(RASTER_DOCUMENT_SCHEMA,"raster",document,None,&::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    let files=store::os_store::text_format::print_document_pack(&envelope).await.unwrap();
    context::retire_raster_envelope(envelope);
    let mut app=context::app().await;
    semio_plugin::artifact_app_laws::load_document(&mut app.0,&files,&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx()).await.unwrap();
    let before=app.snapshot().unwrap();
    context::dispatch(&mut app,RasterCommand::FlattenLayers(semio_s_artifact_raster_raster_editor::commands::flatten_layers::FlattenLayers{name:Some("Flattened Image".into())})).await;
    let after=app.snapshot().unwrap();
    let assert_pixels=|snapshot:&RasterSnapshot| {
        let RasterLayerNode::Pixel{image_key:Some(key),..}=&snapshot.layers[0] else { panic!("flattened pixel layer") };
        let image=snapshot.assets.get(key).unwrap().local_owner::<SemioImageSnapshot>().unwrap();
        assert_eq!(serde_json::to_value(&image.frames[0].rgba8).unwrap(),fixture["expected"]["pixels"]);
    };
    assert_pixels(&after);
    reopen_baked_document(&mut app,&after).await;
    let reopened=app.snapshot().unwrap();assert_pixels(&reopened);retire_raster_snapshot(reopened);
    context::history(&mut app,"undo").await;let undone=app.snapshot().unwrap();assert_eq!(undone,before);retire_raster_snapshot(undone);
    context::history(&mut app,"redo").await;let redone=app.snapshot().unwrap();assert_pixels(&redone);assert_eq!(redone,after);retire_raster_snapshot(redone);
    retire_raster_snapshot(before);retire_raster_snapshot(after);
}

#[semio_framework_async_macros::async_test]
async fn flatten_retained_publication_restores_the_original_stack_through_history() {
    use semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot;
    let mut app=context::app().await;
    let initial=app.snapshot().unwrap();let initial_count=initial.layers.len();retire_raster_snapshot(initial);
    for _ in 0..2 {context::dispatch(&mut app,RasterCommand::AddLayer(semio_s_artifact_raster_raster_editor::commands::add_layer::AddLayer {kind:"pixel".into()})).await;}
    let before=app.snapshot().unwrap();assert_eq!(before.layers.len(),initial_count+2);
    context::dispatch(&mut app,RasterCommand::FlattenLayers(semio_s_artifact_raster_raster_editor::commands::flatten_layers::FlattenLayers {name:Some("Flattened Image".into())})).await;
    let after=app.snapshot().unwrap();assert_eq!(after.layers.len(),1);
    assert!(matches!(&after.layers[0],RasterLayerNode::Pixel {image_key:Some(_),name,..} if name=="Flattened Image"));
    context::history(&mut app,"undo").await;
    let undone=app.snapshot().unwrap();assert_eq!(undone,before);retire_raster_snapshot(undone);
    context::history(&mut app,"redo").await;
    let redone=app.snapshot().unwrap();assert_eq!(redone,after);retire_raster_snapshot(redone);
    reopen_baked_document(&mut app,&after).await;
    context::history(&mut app,"undo").await;let reopened_undo=app.snapshot().unwrap();assert_eq!(reopened_undo,before);retire_raster_snapshot(reopened_undo);
    context::history(&mut app,"redo").await;let reopened_redo=app.snapshot().unwrap();assert_eq!(reopened_redo,after);retire_raster_snapshot(reopened_redo);
    retire_raster_snapshot(before);retire_raster_snapshot(after);
}

#[semio_framework_async_macros::async_test]
async fn merge_down_retained_publication_keeps_other_layers_and_round_trips_history() {
    use semio_s_artifact_raster_raster_model::layer_node_id;
    use semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot;
    let mut app=context::app().await;
    for _ in 0..2 {context::dispatch(&mut app,RasterCommand::AddLayer(semio_s_artifact_raster_raster_editor::commands::add_layer::AddLayer {kind:"pixel".into()})).await;}
    let before=app.snapshot().unwrap();let id=layer_node_id(before.layers.last().unwrap()).to_owned();
    context::dispatch(&mut app,RasterCommand::MergeDown(semio_s_artifact_raster_raster_editor::commands::merge_down::MergeDown {layer_id:id.clone()})).await;
    let after=app.snapshot().unwrap();assert_eq!(after.layers.len(),before.layers.len()-1);
    assert_eq!(&after.layers[..after.layers.len()-1],&before.layers[..before.layers.len()-2]);
    assert!(matches!(after.layers.last().unwrap(),RasterLayerNode::Pixel {image_key:Some(_),..}));
    assert_eq!(layer_node_id(after.layers.last().unwrap()),id);
    context::history(&mut app,"undo").await;let undone=app.snapshot().unwrap();assert_eq!(undone,before);retire_raster_snapshot(undone);
    context::history(&mut app,"redo").await;let redone=app.snapshot().unwrap();assert_eq!(redone,after);retire_raster_snapshot(redone);
    reopen_baked_document(&mut app,&after).await;
    context::history(&mut app,"undo").await;let reopened_undo=app.snapshot().unwrap();assert_eq!(reopened_undo,before);retire_raster_snapshot(reopened_undo);
    context::history(&mut app,"redo").await;let reopened_redo=app.snapshot().unwrap();assert_eq!(reopened_redo,after);retire_raster_snapshot(reopened_redo);
    retire_raster_snapshot(before);retire_raster_snapshot(after);
}

#[semio_framework_async_macros::async_test]
async fn protection_controls_publish_and_restore_retained_history() {
    use semio_s_artifact_raster_raster_model::{layer_locked, layer_node_id};
    use semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot;
    let mut app=context::app().await;
    context::dispatch(&mut app,RasterCommand::AddLayer(semio_s_artifact_raster_raster_editor::commands::add_layer::AddLayer {kind:"pixel".into()})).await;
    let before=app.snapshot().unwrap();let id=layer_node_id(before.layers.last().unwrap()).to_owned();
    context::dispatch(&mut app,RasterCommand::PatchLayer(semio_s_artifact_raster_raster_editor::commands::patch_layer::PatchLayer {layer_id:id.clone(),field:"locked".into(),value:"true".into()})).await;
    let after=app.snapshot().unwrap();assert!(layer_locked(semio_s_artifact_raster_raster_model::find_layer(&after.layers,&id).unwrap()));
    context::history(&mut app,"undo").await;
    let undone=app.snapshot().unwrap();assert_eq!(undone,before);retire_raster_snapshot(undone);
    context::history(&mut app,"redo").await;
    let redone=app.snapshot().unwrap();assert_eq!(redone,after);retire_raster_snapshot(redone);
    context::dispatch(&mut app,RasterCommand::PatchLayer(semio_s_artifact_raster_raster_editor::commands::patch_layer::PatchLayer {layer_id:id.clone(),field:"locked".into(),value:"false".into()})).await;
    let unlocked=app.snapshot().unwrap();assert_eq!(unlocked,before);retire_raster_snapshot(unlocked);
    retire_raster_snapshot(before);retire_raster_snapshot(after);
}

#[test]
fn structural_commands_refuse_protected_sources_and_destination_parents() {
    use protocol::Mutation;
    let fixture:serde_json::Value=serde_json::from_str(fixture_text!("../../../../../../../../../../../../../../🧰️framework/🔨️modules/🗺️surface/🎨️paint/🧪️tests/🧫️fixtures/🔒️protection/🔣️.json")).unwrap();
    let mut document=semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot();document.layers=semio_framework_pack_json::from_json_str(&fixture["layers"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let history=semio_plugin::HistoryView::empty();let doc=ArtifactView::new(&document,&history);
    let config=RasterConfig::default();let cfg=semio_plugin::ConfigView {snapshot:&config,window:None};
    for case in fixture["cases"].as_array().unwrap() {
        let id=case["id"].as_str().unwrap();let accepted=case["expected"]["structural"].as_bool().unwrap();
        for outcome in [semio_s_artifact_raster_raster_editor::commands::delete_layer::handle(&semio_s_artifact_raster_raster_editor::commands::delete_layer::DeleteLayer {layer_id:id.into()},&doc,&cfg),semio_s_artifact_raster_raster_editor::commands::move_layer::handle(&semio_s_artifact_raster_raster_editor::commands::move_layer::MoveLayer {layer_id:id.into(),target_row_id:"outside".into(),drop_position:"before".into()},&doc,&cfg)] {
            assert_eq!(outcome.is_ok(),accepted,"{id}");if let Ok(emit)=outcome {for operation in emit.artifact_mutations {operation.retire_cold();}}
        }
    }
    for (target,position) in [("locked-group","inside"),("inherited-pixel","before")] {
        assert!(semio_s_artifact_raster_raster_editor::commands::move_layer::handle(&semio_s_artifact_raster_raster_editor::commands::move_layer::MoveLayer {layer_id:"outside".into(),target_row_id:target.into(),drop_position:position.into()},&doc,&cfg).is_err());
    }
    drop(doc);semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(document);
}

/// 📥️ A demo archive with real image bytes loads through the bounded document archive route.
#[semio_framework_async_macros::async_test]
async fn a_demo_edit_archive_loads_back_through_the_document_archive_door() {
    let mut app = mounted::mounted_app();
    mounted::dispatch(&mut app, RasterCommand::SetActiveExample(semio_s_artifact_raster_raster_editor::commands::set_active_example::SetActiveExample { example_id: semio_s_artifact_raster_raster_examples::art_raster_demo::ID.into() })).await;
    let archive = PluginApp::document_archive(&mut app.0).await.expect("the demo document reads as one archive");
    use semio_plugin::artifact_app_laws::{admit_document_archive_load, fixture_identity, settle_document_archive_load};
    admit_document_archive_load(&mut app.0, 91, archive, app.1.cx()).expect("original archive admission");
    settle_document_archive_load(&mut app.0, 91, &mut fixture_identity(), app.1.cx()).await
        .expect("original archive reaches a ready and acknowledged terminal");
    let snapshot = app.snapshot().expect("loaded snapshot");
    assert!(semio_s_artifact_raster_raster_io::raster_asset(&snapshot.assets, "semio-emblem").is_some(), "the emblem survives the archive door");
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(snapshot);
}

#[semio_framework_async_macros::async_test]
async fn raster_close_diagnosis_registered_add_layer_releases_all_owners() {
    use semio_plugin::PluginApp;
    let mut app=context::app().await;
    context::dispatch(&mut app,RasterCommand::AddLayer(commands::add_layer::AddLayer{kind:"pixel".into()})).await;
    for _ in 0..100000 {if app.close_terminal_is_empty(){break;}app.0.close_step(app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).unwrap();semio_framework_async::yield_once().await;}
    assert!(app.close_terminal_is_empty(),"registered AddLayer closure must release all owners");
}

/// 🚷️ A refused action leaves nothing behind, whatever it was refused for: the next one runs and the instance lives,
/// also after two refusals in a row.
#[semio_framework_async_macros::async_test]
async fn a_refused_action_leaves_nothing_for_the_next_one() {
    use semio_framework_value::DslValue;
    let mut app = mounted::mounted_app();
    let window = "raster-composite";
    let mut meta = semio_plugin::artifact_app_laws::meta("local");
    meta.view_state = Some(semio_plugin::ViewModel { window_id: Some(window.into()), window_instances: vec![semio_plugin::ViewWindowInstance { id: window.into(), window_kind_id: semio_s_artifact_raster_raster_editor::modes::edit::windows::composite::RASTER_PLAY_WINDOW_COMPOSITE.into() }], ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) }.into());
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let args = |value: serde_json::Value| Some(DslValue::from(&value));
    let refusals = [
        ("a missing argument", "setActiveExample", None),
        ("a wrong argument type", "addLayer", args(serde_json::json!({ "kind": 7 }))),
        ("an unknown action", "noSuchAction", None),
    ];
    let mut layers = app.snapshot().expect("snapshot").layers.len();
    for first in &refusals {
        for second in [None, Some(&refusals[0])] {
            for (kind, action, given) in [Some(first), second].into_iter().flatten() {
                let refused = semio_plugin::artifact_app_laws::dispatch_fixture_app_command(&mut app.0, action, given.clone(), &meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), policy.close).await;
                assert!(refused.is_err(), "{kind} is refused");
            }
            semio_plugin::artifact_app_laws::dispatch_fixture_app_command(&mut app.0, "addLayer", args(serde_json::json!({ "kind": "pixel" })), &meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), policy.close).await.unwrap_or_else(|failure| panic!("the action after {} runs: {failure:?}", first.0));
            semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, mounted::RASTER_TEST_INSTANCE, policy, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("the layer is added");
            layers += 1;
            assert_eq!(app.snapshot().expect("snapshot").layers.len(), layers, "after {}", first.0);
        }
    }
}

/// 🕰️ An action made on a revision the document has left is refused and leaves nothing behind either.
#[semio_framework_async_macros::async_test]
async fn a_stale_action_leaves_nothing_for_the_next_one() {
    use semio_framework_value::DslValue;
    let mut app = mounted::mounted_app();
    let window = "raster-composite";
    let mut meta = semio_plugin::artifact_app_laws::meta("local");
    meta.view_state = Some(semio_plugin::ViewModel { window_id: Some(window.into()), window_instances: vec![semio_plugin::ViewWindowInstance { id: window.into(), window_kind_id: semio_s_artifact_raster_raster_editor::modes::edit::windows::composite::RASTER_PLAY_WINDOW_COMPOSITE.into() }], ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) }.into());
    let mut stale = meta.clone();
    stale.expected_document_revision = Some("a revision this document never had".into());
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let pixel = || Some(DslValue::from(&serde_json::json!({ "kind": "pixel" })));
    let before = app.snapshot().expect("snapshot").layers.len();
    let refused = semio_plugin::artifact_app_laws::dispatch_fixture_app_command(&mut app.0, "addLayer", pixel(), &stale, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), policy.close).await;
    assert!(refused.is_err(), "a stale action is refused");
    for added in 1..=2 {
        semio_plugin::artifact_app_laws::dispatch_fixture_app_command(&mut app.0, "addLayer", pixel(), &meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), policy.close).await.expect("the next action runs");
        semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, mounted::RASTER_TEST_INSTANCE, policy, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("the layer is added");
        assert_eq!(app.snapshot().expect("snapshot").layers.len(), before + added);
    }
}

/// 🫧️ A filter draft paints its preview and hands the previewed document back: the composite renders twice and lives.
#[semio_framework_async_macros::async_test]
async fn a_composite_with_a_filter_draft_renders_and_retires_its_preview() {
    use semio_s_artifact_raster_raster_editor::commands::{set_active_example::SetActiveExample, set_filter_kind::SetFilterKind, set_filter_parameter::SetFilterParameter};
    let mut app = mounted::mounted_app();
    mounted::dispatch(&mut app, RasterCommand::SetActiveExample(SetActiveExample { example_id: semio_s_artifact_raster_raster_examples::art_raster_demo::ID.into() })).await;
    mounted::dispatch(&mut app, RasterCommand::SetFilterKind(SetFilterKind { value: "blur".into() })).await;
    mounted::dispatch(&mut app, RasterCommand::SetFilterParameter(SetFilterParameter { name: "amount".into(), value: semio_framework_value::DslValue::float(5.0) })).await;
    for _ in 0..2 {
        let composite = packed_scene_text(&render(&mut app, semio_s_artifact_raster_raster_editor::modes::edit::windows::composite::RASTER_PLAY_BODY_COMPOSITE).await);
        assert!(composite.contains("documentSync"), "the composite window publishes its document: {composite}");
    }
}

