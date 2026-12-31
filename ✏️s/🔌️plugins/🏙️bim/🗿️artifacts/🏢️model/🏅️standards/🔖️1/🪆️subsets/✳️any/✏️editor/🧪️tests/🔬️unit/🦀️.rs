use semio_plugin::{ArtifactEditor, DslValue, ViewModel};
use semio_s_artifact_bim_model_bim::editor::bim::{BIM_TOOL_IDS, BimCommand, BimModelApp, bim_fault_notices, create_bim_app};

#[test]
fn engagement_reuses_the_mounted_preview_inference() {
    use semio_plugin::{ArtifactView, ConfigView, HistoryView};
    use semio_s_artifact_bim_model_tests::editor::bim::config::BimConfig;
    use semio_s_artifact_bim_model_bim::editor::bim::fixture::support::{demo, empty_instance};
    use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::ModelInferenceSession;

    let snapshot = demo();
    let history = HistoryView::empty();
    let owner = empty_instance();
    let doc = ArtifactView::new(&snapshot, &history).with_instance((*owner).clone());
    let config = BimConfig::default();
    let cfg = ConfigView { snapshot: &config, window: None };
    let state = view(Locale::En, &[("window", plan::WINDOW_KIND_ID)], Some("window"));
    assert!(owner.inference_is_empty());
    let first = BimModelApp::window_engagements(&doc, &cfg, &state);
    assert!(first.contains_key("window"));
    assert!(!owner.inference_is_empty());
    let second = BimModelApp::window_engagements(&doc, &cfg, &state);
    assert_eq!(serde_json::to_value(first).unwrap(), serde_json::to_value(second).unwrap());
    owner.with_inference_session_cold("bim.model-graph.preview", || panic!("engagement must retain its preview session"), |_: &mut ModelInferenceSession| Ok(()))
        .expect("mounted preview remains available");
}

#[semio_framework_async_macros::async_test]
async fn engagement_reuses_the_mounted_committed_inference() {
    use semio_framework_job::{Generation, RevisionId};
    use semio_plugin::{AppRenderOperationContext, ArtifactView, ChildContentView, ConfigView, HistoryView, MountedOwnerPolicyV1};
    use semio_s_artifact_bim_model_tests::editor::bim::config::BimConfig;
    use semio_s_artifact_bim_model_bim::editor::bim::fixture::support::{demo, empty_instance};
    use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::{instance::DOCUMENT, ModelInferenceSession};

    let snapshot = demo();
    let history = HistoryView::empty();
    let owner = empty_instance();
    let render = AppRenderOperationContext { app_instance_id: 1, base_revision: RevisionId(1), canonical_base_revision: [7; 32], generation: Generation(1), mounted_policy: MountedOwnerPolicyV1::INTERACTIVE_COMPONENT };
    let doc = ArtifactView::with_render_context(&snapshot, &history, ChildContentView::EMPTY, render, "bim-test", None).await.with_committed_render_snapshot(true).with_instance((*owner).clone());
    let config = BimConfig::default();
    let cfg = ConfigView { snapshot: &config, window: None };
    let state = view(Locale::En, &[("window", plan::WINDOW_KIND_ID)], Some("window"));
    assert!(BimModelApp::window_engagements(&doc, &cfg, &state).contains_key("window"));
    owner.with_inference_session_cold(DOCUMENT, || panic!("engagement must retain its committed session"), |_: &mut ModelInferenceSession| Ok(()))
        .expect("mounted committed session remains available");
}

#[semio_framework_async_macros::async_test]
async fn a_pointer_move_re_renders_only_the_overlay_and_the_plan_layer_is_built_once_per_revision() {
    use semio_framework_job::{Generation, RevisionId};
    use semio_plugin::{AppRenderOperationContext, ArtifactView, ChildContentView, ConfigView, HistoryView, MountedOwnerPolicyV1};
    use semio_s_artifact_bim_model_tests::editor::bim::config::BimConfig;
    use semio_s_artifact_bim_model_bim::editor::bim::fixture::support::demo;
    use semio_s_artifact_bim_model_bim::editor::bim::plan_body;
    use semio_s_artifact_bim_model_gestures::editor::bim::gestures::{render_census, GestureOwner, RenderCensus};
    use semio_s_artifact_bim_model_storey_levels::editor::bim::marks::{Mark, Preview, Style};

    let snapshot = demo();
    let history = HistoryView::empty();
    let owner = semio_plugin::ArtifactInstanceOperationOwnerHandle::new(Box::new(GestureOwner::default()));
    let render = |revision: u8| AppRenderOperationContext { app_instance_id: 1, base_revision: RevisionId(1), canonical_base_revision: [revision; 32], generation: Generation(1), mounted_policy: MountedOwnerPolicyV1::INTERACTIVE_COMPONENT };
    let config = BimConfig::default();
    let cfg = ConfigView { snapshot: &config, window: None };
    let state = view(Locale::En, &[("window", plan::WINDOW_KIND_ID)], Some("window"));
    let scene_of = |doc: &ArtifactView<'_, _>, marked: &[String], preview: &Preview| semio_plugin::artifact_app_laws::built_surface_scene::<semio_plugin::Canvas2dScene>(&plan_body(Some(&owner), doc, &cfg, &state, "wall", marked, marked, marked, preview, &Default::default()).expect("the plan body")).expect("a canvas scene");
    let painted = |doc: &ArtifactView<'_, _>, preview: &Preview| scene_of(doc, &[], preview).folded_layers_json().into_owned();
    let ghost = |length: f64| Preview::of(vec![Mark::path(&[[0.0, 0.0], [length, 0.0]], false, Style::Ghost), Mark::label([length / 2.0, 0.0], format!("{length:.2} m"))]);
    let first_doc = ArtifactView::with_render_context(&snapshot, &history, ChildContentView::EMPTY, render(7), "bim-test", None).await.with_committed_render_snapshot(true).with_instance(owner.clone());
    let at_rest = painted(&first_doc, &Preview::default());
    let after = render_census(&owner);
    assert_eq!(after, RenderCensus { built: 1, reused: 0 }, "the first paint builds the layer");
    let moved = painted(&first_doc, &ghost(3.0));
    let moved_again = painted(&first_doc, &ghost(4.0));
    assert_eq!(render_census(&owner), RenderCensus { built: 1, reused: 2 }, "a move re-renders only the overlay: the plan layer is reused, never rebuilt");
    let statics = at_rest.trim_end_matches(']');
    assert!(moved.starts_with(statics) && moved_again.starts_with(statics), "the static records are byte for byte what they were");
    assert!(moved.contains("3.00 m") && moved_again.contains("4.00 m") && !moved_again.contains("3.00 m"), "only the overlay follows the pointer");
    assert_eq!(painted(&first_doc, &ghost(4.0)), moved_again, "the same preview paints the same scene");
    let marked = scene_of(&first_doc, &["w-south".to_string()], &Preview::default());
    assert_eq!(marked.layers_json, scene_of(&first_doc, &[], &ghost(3.0)).layers_json, "selection, hover and preview leave the layers lane untouched");
    assert!(marked.overlay_layers_json.expect("an overlay lane").contains("selected:"));
    assert_eq!(render_census(&owner).built, 1, "selection and hover never rebuild the layer");
    let armed = plan_body(Some(&owner), &first_doc, &cfg, &state, "select", &[], &[], &[], &Preview::default(), &Default::default()).expect("the plan renders");
    let armed = semio_plugin::artifact_app_laws::built_surface_scene::<semio_plugin::Canvas2dScene>(&armed).expect("a canvas scene").folded_layers_json().into_owned();
    assert_ne!(armed, at_rest, "the meta record follows the armed utility");
    assert_eq!(render_census(&owner).built, 1, "arming a tool never rebuilds the layer");
    let second_doc = ArtifactView::with_render_context(&snapshot, &history, ChildContentView::EMPTY, render(8), "bim-test", None).await.with_committed_render_snapshot(true).with_instance(owner.clone());
    painted(&second_doc, &ghost(4.0));
    assert_eq!(render_census(&owner).built, 1, "a new committed revision that draws the same keeps the layer");
    let mut changed = snapshot.clone();
    (changed.walls, changed.openings) = (Default::default(), Default::default());
    let third_doc = ArtifactView::with_render_context(&changed, &history, ChildContentView::EMPTY, render(9), "bim-test", None).await.with_committed_render_snapshot(true).with_instance(owner.clone());
    painted(&third_doc, &ghost(4.0));
    assert_eq!(render_census(&owner).built, 2, "a changed drawing builds the layer again");
}

#[semio_framework_async_macros::async_test]
async fn every_page_request_over_an_unchanged_world_or_section_window_reads_one_prepared_scene() {
    use semio_framework_job::{Generation, RevisionId};
    use semio_plugin::{AppRenderOperationContext, ArtifactView, ChildContentView, ConfigView, HistoryView, MountedOwnerPolicyV1};
    use semio_s_artifact_bim_model_tests::editor::bim::config::BimConfig;
    use semio_s_artifact_bim_model_bim::editor::bim::fixture::support::demo;
    use semio_s_artifact_bim_model_gestures::editor::bim::gestures::{scene_census, GestureOwner};
    use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::{section, world};

    let fixture: serde_json::Value = serde_json::from_str(include_str!("🗃️scene-keys.json")).unwrap();
    let requests = fixture["pageRequests"].as_u64().unwrap();
    let snapshot = demo();
    let history = HistoryView::empty();
    let owner = semio_plugin::ArtifactInstanceOperationOwnerHandle::new(Box::new(GestureOwner::default()));
    let config = BimConfig::default();
    let cfg = ConfigView { snapshot: &config, window: None };
    for (index, (kind, body_key)) in [(world::WINDOW_KIND_ID, world::BODY_KEY), (section::WINDOW_KIND_ID, section::BODY_KEY)].into_iter().enumerate() {
        let mut state = view(Locale::En, &[("window", kind)], Some("window"));
        state.tree_windows = vec![semio_framework::TreeWindowRequest { body_key: body_key.into(), node_key: semio_ui_contract::window_resource::WINDOW_RESOURCE_SCENE_SUPPORT_KEY.into(), open: None, offset: 0, rows: 0 }];
        let second = if body_key == section::BODY_KEY { (8, 1, 2 * requests - 1) } else { (8, 2, 2 * (requests - 1)) };
        for (revision, built, reused) in [(7_u8, 1, requests - 1), second] {
            let render = AppRenderOperationContext { app_instance_id: 1, base_revision: RevisionId(1), canonical_base_revision: [revision; 32], generation: Generation(1), mounted_policy: MountedOwnerPolicyV1::INTERACTIVE_COMPONENT };
            let doc = ArtifactView::with_render_context(&snapshot, &history, ChildContentView::EMPTY, render, "bim-test", None).await.with_committed_render_snapshot(true).with_instance(owner.clone());
            for _ in 0..requests {
                BimModelApp::render_with_instance_operation_owner(&owner, body_key, &doc, &cfg, &state).expect("the window renders");
            }
            let census = scene_census(&owner)[index];
            assert_eq!((census.built, census.reused), (built, reused), "{body_key}");
        }
    }
}

#[test]
fn a_prepared_scene_is_rebuilt_when_any_one_input_of_its_window_changes() {
    use semio_plugin::WindowResourceRequests;
    use semio_s_artifact_bim_model_bim::editor::bim::fixture::support::demo;
    use semio_s_artifact_bim_model_gestures::editor::bim::gestures::{section_pages, world_pages, GestureOwner};
    use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::with_inference;
    use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::{section, world};
    use semio_s_artifact_bim_model_storey_levels::editor::bim::marks::{Mark, Preview};
    use semio_s_artifact_bim_model_tests::editor::bim::terminology::BimLabels;

    let fixture: serde_json::Value = serde_json::from_str(include_str!("🗃️scene-keys.json")).unwrap();
    let inputs = |name: &str| fixture[name].as_array().unwrap().iter().map(|input| input.as_str().unwrap().to_string()).collect::<Vec<_>>();
    let snapshot = demo();
    let inference = with_inference(None, &snapshot, Clone::clone);
    let one = vec!["w-south".to_string()];
    let owner = semio_plugin::ArtifactInstanceOperationOwnerHandle::new(Box::new(GestureOwner::default()));
    let requests = WindowResourceRequests { window_id: "window", body_key: "body", requests: &[] };

    for input in inputs("world") {
        let render = |changed: bool| {
            let is = |name: &str| changed && input == name;
            let mut config = world::config::BimWorldWindowConfig::default();
            if is("camera") { config.camera.zoom = 2.0; }
            if is("projection") { config.projection.fov += 5.0; }
            if is("hiddenStoreys") { config.hidden_storeys = vec!["st-first".to_string()]; }
            if is("sectionPlane") { config.section_enabled = true; }
            if is("structuralOverlay") { config.structural_overlay = true; }
            if is("framed") { config.framed = true; }
            let selection: &[String] = if is("selection") { &one } else { &[] };
            let hover: &[String] = if is("hover") { &one } else { &[] };
            let preview = if is("preview") { Preview::of(vec![Mark::label([0.0, 0.0], "3.00 m")]) } else { Preview::default() };
            let framing = if is("framing") { 2 } else { 1 };
            let armed = is("armed");
            let committed = [if is("revision") { 8 } else { 7 }; 32];
            let key = world::SceneKey::of(committed, &config, selection, hover, framing, &preview, armed, false, None);
            let mut built = false;
            let pages = world_pages(Some(&owner), "window", Some(key), |meshes| {
                built = true;
                world::pages_over(&snapshot, &inference, &config, selection, hover, framing, &preview, armed, false, None, Some(committed), meshes, "window")
            }).expect("world pages");
            let published = world::render_pages(&pages, Locale::En, &requests).expect("published");
            let uncached = world::render_over_with_resources(&snapshot, &inference, &config, selection, hover, framing, Locale::En, &preview, armed, false, None, &requests).expect("uncached");
            assert_eq!(format!("{published:?}"), format!("{uncached:?}"), "world {input}");
            built
        };
        render(false);
        assert!(!render(false), "world: an unchanged window is not rebuilt");
        assert!(render(true), "world: {input} rebuilds");
        assert!(render(false), "world: {input} back rebuilds");
    }

    for input in inputs("section") {
        let render = |changed: bool| {
            let is = |name: &str| changed && input == name;
            let mut config = section::config::BimSectionWindowConfig::default();
            if is("camera") { config.viewport.zoom = 80.0; }
            if is("framed") { config.framed = true; }
            let selection: &[String] = if is("selection") { &one } else { &[] };
            let utility = if is("utility") { "wall" } else { "select" };
            let framing = if is("framing") { 2 } else { 1 };
            let labels = if is("language") { &BimLabels::NATIVE_DE } else { &BimLabels::NATIVE_EN };
            let overlay = if is("overlay") { vec![DslValue::Null] } else { Vec::new() };
            let key = section::SceneKey::of([if is("revision") { 8 } else { 7 }; 32], &config, selection, utility, framing, labels, &overlay);
            let mut built = false;
            let pages = section_pages(Some(&owner), "window", Some(key), || {
                built = true;
                section::pages_over(&snapshot, &inference, &config, selection, utility, framing, labels, &overlay, "window")
            }).expect("section pages");
            let published = section::render_pages(&pages, Locale::En, &requests).expect("published");
            let uncached = section::render_over_with_resources(&snapshot, &inference, &config, selection, utility, framing, labels, Locale::En, &overlay, &requests).expect("uncached");
            assert_eq!(format!("{published:?}"), format!("{uncached:?}"), "section {input}");
            built
        };
        render(false);
        assert!(!render(false), "section: an unchanged window is not rebuilt");
        assert!(render(true), "section: {input} rebuilds");
        assert!(render(false), "section: {input} back rebuilds");
    }
}

#[test]
fn model_export_declares_the_segmented_output_allowance() {
    use semio_plugin::{ArtifactEditor, app::ArtifactOutputChunks};
    let proofs = BimModelApp::bounded_first_step_tool_proofs();
    let export = proofs.iter().find(|proof| proof.tool_id() == "exportModel").expect("model export proof");
    assert_eq!(export.contract.max_output_bytes, ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES);
    assert_eq!(export.contract.max_work_units_per_step, export_model::MOUNTED_WORK_UNITS);
    assert!(proofs.iter().filter(|proof| proof.tool_id() != "exportModel").all(|proof| {
        proof.contract.max_output_bytes == 262_144 && proof.contract.max_work_units_per_step == 1
    }));
}
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::{BIM_MODEL_DIALECT, BIM_MODEL_DOCUMENT_SCHEMA};
use semio_s_artifact_bim_model_bim::editor::bim::commands::{analyse_model, canvas_double_click, canvas_pointer_down, canvas_pointer_move, canvas_pointer_up, export_model};
use semio_s_artifact_bim_model_commands::editor::bim::commands::{apply_template, conditions, edit_classification, edit_template, place_elements, place_grid_columns, remove_classification, remove_property, search_classification, select_findings, set_classification, set_property, split_wall};
use semio_s_artifact_bim_model_coordination::editor::bim::commands::{arm_utility, attach_walls, create_entity, flip_walls, rename_entity, set_camera, set_field, set_tool_option, set_view};
use semio_s_artifact_bim_model_gestures::editor::bim::commands::{canvas_commit_draft, canvas_escape, cursor_keys, delete_selection, engagement_input, engagement_submit, world_pointer_down, world_pointer_move, world_pointer_up, toggle_snap};
use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan;
use semio_s_artifact_bim_model_commands::editor::bim::commands::{browse_families, coordinate, import_issues, set_override};
use semio_s_artifact_bim_model_move_storey::editor::bim::commands::move_storey;
use semio_s_artifact_bim_model_gestures::editor::bim::commands::gesture_keys;
use semio_s_artifact_bim_model_commands::editor::bim::commands::{clipboard_actions, groups, flip_openings, tag_untagged, view_actions, wall_joins};
use semio_s_artifact_bim_model_bim::editor::bim::commands::{export_schedule_csv, export_sheets};
use semio_s_artifact_bim_model_coordination::editor::bim::commands::{create_view, edit_family, edit_schedule};
use semio_s_artifact_bim_model_bim::editor::bim::fixture::context::{bim_app, bim_app_with_demo, canvas_scene, dispatch, dispatch_in, history_verb, render_text, view, world_scene};
use semio_plugin::app::TypedOperationResultLane;
use semio_plugin::PluginApp;
use semio_ui_locale::Locale;
use std::future::Future;

fn plain(locale: Locale) -> ViewModel {
    view(locale, &[], None)
}

//#region 🔖️Manifest
#[semio_framework_async_macros::async_test]
async fn create_bim_app_builds_a_definition_for_the_editor_role() {
    let def = create_bim_app();
    assert_eq!(def.role, semio_framework::AppRole::Editor);
    assert_eq!(def.dialect, BIM_MODEL_DIALECT.into());
}

#[semio_framework_async_macros::async_test]
async fn editor_dialect_matches_the_artifact_coordinate() {
    assert_eq!(<BimModelApp as ArtifactEditor>::DIALECT, BIM_MODEL_DIALECT);
    assert_eq!(<BimModelApp as ArtifactEditor>::DOCUMENT_SCHEMA, BIM_MODEL_DOCUMENT_SCHEMA);
}

#[semio_framework_async_macros::async_test]
async fn the_editor_starts_from_an_empty_model() {
    assert_eq!(BimModelApp::reference_birth().expect("explicit reference snapshot producer")().expect("the reference snapshot births"), Default::default());
}

#[semio_framework_async_macros::async_test]
async fn an_empty_document_survives_save_and_load() {
    use semio_os_kernel::snapshot::{ArtifactDsl, ArtifactPack};
    use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
    let empty = ModelSnapshot::default();
    assert_eq!(empty.schema, BIM_MODEL_DOCUMENT_SCHEMA);
    assert_eq!(ModelSnapshot::parse_dsl(&empty.print_dsl()).expect("the text form reads back"), empty);
    assert_eq!(ModelSnapshot::decode_pack(&empty.encode_pack()).expect("the binary form reads back"), empty);
    assert_eq!(semio_framework_pack_json::from_json_str::<ModelSnapshot>(&semio_framework_pack_json::to_json_string(&empty), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("the JSON form reads back"), empty);
    let mut born = bim_app().await;
    let saved = born.document_pack().await.expect("the empty document saves");
    let mut opened = bim_app_with_demo().await;
    semio_plugin::artifact_app_laws::load_document(&mut opened.0, &saved, &mut semio_plugin::artifact_app_laws::fixture_identity(), opened.1.cx()).await.expect("the empty document loads");
    assert!(opened.snapshot().expect("snapshot").storeys.is_empty() && opened.snapshot().expect("snapshot").walls.is_empty());
    let again = opened.document_pack().await.expect("the loaded document saves");
    assert_eq!(ModelSnapshot::decode_pack(&again.pack).expect("the saved bytes"), ModelSnapshot::decode_pack(&saved.pack).expect("the first bytes"));
}

#[semio_framework_async_macros::async_test]
async fn the_manifest_stitches_every_window_panel_domain_and_command() {
    let json = serde_json::to_string(&create_bim_app()).expect("app definition json");
    for window in [semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::WINDOW_KIND_ID, semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::WINDOW_KIND_ID, semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::section::WINDOW_KIND_ID, semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::schedule::WINDOW_KIND_ID, semio_s_artifact_bim_model_dispatch_context::editor::bim::modes::edit::windows::family::WINDOW_KIND_ID, semio_s_artifact_bim_model_dispatch_context::editor::bim::modes::edit::windows::family::VIEW_KIND_ID] {
        assert!(json.contains(window), "window kind {window} missing from the manifest");
    }
    for body in [semio_s_artifact_bim_model_dispatch_context::editor::bim::panels::outliner::BODY_KEY, semio_s_artifact_bim_model_gestures::editor::bim::panels::properties::BODY_KEY, semio_s_artifact_bim_model_dispatch_context::editor::bim::panels::library::BODY_KEY, semio_s_artifact_bim_model_dispatch_context::editor::bim::panels::diagnostics::BODY_KEY] {
        assert!(json.contains(body), "panel body {body} missing from the manifest");
    }
    for domain in [semio_s_artifact_bim_model_interaction::editor::bim::interaction::BIM_ELEMENT_DOMAIN, semio_s_artifact_bim_model_interaction::editor::bim::interaction::BIM_LIBRARY_DOMAIN] {
        assert!(json.contains(&format!("\"{domain}\"")), "interaction domain {domain} missing from the manifest");
    }
    for id in BIM_TOOL_IDS {
        assert!(json.contains(&format!("\"{id}\"")), "command {id} missing from the manifest");
    }
    assert!(json.contains("3d.bim-model"), "artifact kind missing from the manifest");
}

#[semio_framework_async_macros::async_test]
async fn the_manifest_binds_undo_redo_and_delete_while_the_framework_owns_escape_and_select_all() {
    let json = serde_json::to_string(&create_bim_app()).expect("app definition json");
    for action in ["undo", "redo", "deleteSelection"] {
        assert!(json.contains(&format!("\"{action}\"")), "keybinding action {action} missing");
    }
    let actions = semio_framework::interaction_action_definitions(&create_bim_app());
    let keys = |id: &str| actions.iter().find(|action| action.id == id).and_then(|action| action.keys.clone());
    assert_eq!((keys("clearSelection").as_deref(), keys("selectAll").as_deref()), (Some("escape"), Some("mod+a")), "escape clears and mod+a selects all through the framework's own actions");
}
//#endregion 🔖️Manifest

//#region 🔖️CommandSurface
pub(crate) fn every_command() -> Vec<BimCommand> {
    vec![
        BimCommand::CreateEntity(create_entity::CreateEntity { kind: "storey".into(), parent: "bldg-1".into(), name: "Attic".into() }),
        BimCommand::DeleteSelection(delete_selection::DeleteSelection { ids: vec!["w-south".into()] }),
        BimCommand::RenameEntity(rename_entity::RenameEntity { id: "st-first".into(), name: "Upper".into() }),
        BimCommand::SetField(set_field::SetField { ids: vec!["st-ground".into()], field: "height".into(), value: "3.4".into() }),
        BimCommand::SetView(set_view::SetView { field: "view".into(), value: "v-plan-st-first".into(), pressed: None }),
        BimCommand::SetCamera(set_camera::SetCamera { camera2d: Some(store::Viewport2d { x: 1.0, y: 2.0, zoom: 3.0 }), camera3d: None }),
        BimCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { x: 10.0, y: 20.0, width: 800.0, height: 600.0, shift: true, ctrl: false, alt: false, meta: false, context: false }),
        BimCommand::CanvasPointerMove(canvas_pointer_move::CanvasPointerMove { x: 11.0, y: 21.0, width: 800.0, height: 600.0, ..Default::default() }),
        BimCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { x: 12.0, y: 22.0, width: 800.0, height: 600.0, cancelled: true, ..Default::default() }),
        BimCommand::CanvasDoubleClick(canvas_double_click::CanvasDoubleClick { x: 13.0, y: 23.0, width: 800.0, height: 600.0, ..Default::default() }),
        BimCommand::CanvasCommitDraft(canvas_commit_draft::CanvasCommitDraft {}),
        BimCommand::CanvasEscape(canvas_escape::CanvasEscape {}),
        BimCommand::WorldPointerDown(world_pointer_down::WorldPointerDown { pane: "w".into(), position: vec![1.0, 2.0, 0.0], shift_key: true, ..Default::default() }),
        BimCommand::WorldPointerMove(world_pointer_move::WorldPointerMove { pane: "w".into(), position: vec![3.0, 4.0, 0.0], ..Default::default() }),
        BimCommand::WorldPointerUp(world_pointer_up::WorldPointerUp { pane: "w".into(), position: vec![3.0, 4.0, 0.0], ..Default::default() }),
        BimCommand::ToggleSnap(toggle_snap::ToggleSnap { kind: "face".into() }),
        BimCommand::SetToolOption(set_tool_option::SetToolOption { tool: "wall".into(), option: "type".into(), value: "wt-1".into() }),
        BimCommand::ArmPaste(arm_utility::ArmPaste {}),
        BimCommand::ArmDrawSection(arm_utility::ArmDrawSection {}),
        BimCommand::ArmDrawElevation(arm_utility::ArmDrawElevation {}),
        BimCommand::ArmCorner(arm_utility::ArmCorner {}),
        BimCommand::ArmMatch(arm_utility::ArmMatch {}),
        BimCommand::ArmFillet(arm_utility::ArmFillet {}),
        BimCommand::JoinWalls(wall_joins::JoinWalls { ids: vec!["w-south".into()] }),
        BimCommand::UnjoinWalls(wall_joins::UnjoinWalls { ids: vec!["w-south".into()] }),
        BimCommand::AttachWallBases(wall_joins::AttachWallBases { ids: vec!["w-south".into()], target: "sl-1".into() }),
        BimCommand::DetachWalls(wall_joins::DetachWalls { ids: vec!["w-south".into()] }),
        BimCommand::PasteInPlace(clipboard_actions::PasteInPlace {}),
        BimCommand::DuplicateSelection(clipboard_actions::DuplicateSelection { ids: vec!["w-south".into()] }),
        BimCommand::SelectPlaced(clipboard_actions::SelectPlaced {}),
        BimCommand::SelectSimilar(clipboard_actions::SelectSimilar {}),
        BimCommand::CopyToStoreys(clipboard_actions::CopyToStoreys { ids: vec!["w-south".into()], storeys: vec!["st-first".into()], range: "above".into() }),
        BimCommand::TagUntagged(tag_untagged::TagUntagged { categories: vec!["doors".into(), "spaces".into()] }),
        BimCommand::GroupSelection(groups::GroupSelection {}),
        BimCommand::UngroupSelection(groups::UngroupSelection {}),
        BimCommand::RemoveFromGroup(groups::RemoveFromGroup {}),
        BimCommand::EnterGroup(groups::EnterGroup {}),
        BimCommand::LeaveGroup(groups::LeaveGroup {}),
        BimCommand::FlipOpenings(flip_openings::FlipOpenings { ids: vec!["o-1".into()], axis: "hand".into() }),
        BimCommand::IsolateElements(view_actions::IsolateElements {}),
        BimCommand::HideElements(view_actions::HideElements {}),
        BimCommand::ShowAllElements(view_actions::ShowAllElements {}),
        BimCommand::ViewStoreyUp(view_actions::ViewStoreyUp {}),
        BimCommand::ViewStoreyDown(view_actions::ViewStoreyDown {}),
        BimCommand::ArmSelect(arm_utility::ArmSelect {}),
        BimCommand::ArmWall(arm_utility::ArmWall {}),
        BimCommand::ArmWallArc(arm_utility::ArmWallArc {}),
        BimCommand::ArmCurtainWall(arm_utility::ArmCurtainWall {}),
        BimCommand::ArmColumn(arm_utility::ArmColumn {}),
        BimCommand::ArmBeam(arm_utility::ArmBeam {}),
        BimCommand::ArmBeamArc(arm_utility::ArmBeamArc {}),
        BimCommand::ArmColumnTilt(arm_utility::ArmColumnTilt {}),
        BimCommand::ArmCurtainGrid(arm_utility::ArmCurtainGrid {}),
        BimCommand::ArmCurtainCell(arm_utility::ArmCurtainCell {}),
        BimCommand::ArmSlab(arm_utility::ArmSlab {}),
        BimCommand::ArmRoof(arm_utility::ArmRoof {}),
        BimCommand::ArmWindow(arm_utility::ArmWindow {}),
        BimCommand::ArmDoor(arm_utility::ArmDoor {}),
        BimCommand::ArmOpening(arm_utility::ArmOpening {}),
        BimCommand::ArmStair(arm_utility::ArmStair {}),
        BimCommand::ArmRailing(arm_utility::ArmRailing {}),
        BimCommand::ArmSpace(arm_utility::ArmSpace {}),
        BimCommand::ArmGrid(arm_utility::ArmGrid {}),
        BimCommand::ArmMeasure(arm_utility::ArmMeasure {}),
        BimCommand::ArmMove(arm_utility::ArmMove {}),
        BimCommand::ArmRotate(arm_utility::ArmRotate {}),
        BimCommand::ArmSlabWalls(arm_utility::ArmSlabWalls {}),
        BimCommand::ArmSplitWall(arm_utility::ArmSplitWall {}),
        BimCommand::ArmCopy(arm_utility::ArmCopy {}),
        BimCommand::ArmMirror(arm_utility::ArmMirror {}),
        BimCommand::ArmArray(arm_utility::ArmArray {}),
        BimCommand::ArmArrayRadial(arm_utility::ArmArrayRadial {}),
        BimCommand::ArmOffset(arm_utility::ArmOffset {}),
        BimCommand::ArmTrim(arm_utility::ArmTrim {}),
        BimCommand::ArmExtend(arm_utility::ArmExtend {}),
        BimCommand::ArmAlign(arm_utility::ArmAlign {}),
        BimCommand::ArmSplit(arm_utility::ArmSplit {}),
        BimCommand::ArmSweep(arm_utility::ArmSweep {}),
        BimCommand::FlipWalls(flip_walls::FlipWalls { ids: vec!["w-south".into()] }),
        BimCommand::AttachWalls(attach_walls::AttachWalls { ids: vec!["w-south".into()], target: "roof-1".into() }),
        BimCommand::SplitWallAt(split_wall::SplitWallAt { ids: vec!["w-south".into()], at: "0.25".into() }),
        BimCommand::SetProperty(set_property::SetProperty { ids: vec!["w-south".into()], pset: "Pset".into(), property: "Load".into(), value: "2.5".into() }),
        BimCommand::RemoveProperty(remove_property::RemoveProperty { ids: vec!["w-south".into()], pset: "Pset".into(), property: "Load".into() }),
        BimCommand::PlaceAt(place_elements::PlaceAt { ids: vec!["w-south".into()], at: "1, 2".into() }),
        BimCommand::PlaceGridColumns(place_grid_columns::PlaceGridColumns { storey: "st-ground".into(), ids: vec![] }),
        BimCommand::SelectFindings(select_findings::SelectFindings { ids: vec!["w-south".into(), "st-ground".into()] }),
        BimCommand::AnalyseModel(analyse_model::AnalyseModel { pressed: None }),
        BimCommand::ExportModel(export_model::ExportModel { format: "ifc2x3".into(), pressed: None, locale: None }),
        BimCommand::SetClassification(set_classification::SetClassification { ids: vec!["w-south".into()], system: "cs-uni".into(), code: "Ss_25".into() }),
        BimCommand::RemoveClassification(remove_classification::RemoveClassification { ids: vec!["w-south".into()], system: "cs-uni".into() }),
        BimCommand::ApplyTemplate(apply_template::ApplyTemplate { ids: vec!["w-south".into()], template: "pt-wall".into() }),
        BimCommand::ApplyConditions(conditions::ApplyConditions { source: "sp-a".into(), ids: vec!["sp-b".into()] }),
        BimCommand::ClearConditions(conditions::ClearConditions { ids: vec!["sp-b".into()] }),
        BimCommand::EditTemplate(edit_template::EditTemplate { id: "pt-wall".into(), op: "set".into(), index: "0".into(), field: "unit".into(), value: "m".into() }),
        BimCommand::EditClassification(edit_classification::EditClassification { id: "cs-uni".into(), op: "add".into(), code: "Ss_25".into(), title: "Walls".into(), parent: String::new() }),
        BimCommand::SearchClassification(search_classification::SearchClassification { system: "cs-uni".into(), query: "wall".into() }),
        BimCommand::CursorLeft(cursor_keys::CursorLeft {}),
        BimCommand::CursorRight(cursor_keys::CursorRight {}),
        BimCommand::CursorUp(cursor_keys::CursorUp {}),
        BimCommand::CursorDown(cursor_keys::CursorDown {}),
        BimCommand::CursorLeftFar(cursor_keys::CursorLeftFar {}),
        BimCommand::CursorRightFar(cursor_keys::CursorRightFar {}),
        BimCommand::CursorUpFar(cursor_keys::CursorUpFar {}),
        BimCommand::CursorDownFar(cursor_keys::CursorDownFar {}),
        BimCommand::CursorPlace(cursor_keys::CursorPlace {}),
        BimCommand::BimOutlinePage(semio_s_artifact_bim_model_bim::editor::bim::bim_outline_page::BimOutlinePage { offset: 64, anchor: "plan:r7".into() }),
        BimCommand::EngagementInput(engagement_input::EngagementInput { value: "3, 4".into() }),
        BimCommand::EngagementSubmit(engagement_submit::EngagementSubmit { value: "@2<90".into() }),
        BimCommand::ArmCeiling(arm_utility::ArmCeiling {}),
        BimCommand::ArmCeilingSpace(arm_utility::ArmCeilingSpace {}),
        BimCommand::ArmComponent(arm_utility::ArmComponent {}),
        BimCommand::ArmDimension(arm_utility::ArmDimension {}),
        BimCommand::ArmLeader(arm_utility::ArmLeader {}),
        BimCommand::ArmLoadArea(arm_utility::ArmLoadArea {}),
        BimCommand::ArmLoadLine(arm_utility::ArmLoadLine {}),
        BimCommand::ArmLoadPoint(arm_utility::ArmLoadPoint {}),
        BimCommand::ArmRamp(arm_utility::ArmRamp {}),
        BimCommand::ArmRoute(arm_utility::ArmRoute {}),
        BimCommand::ArmSupport(arm_utility::ArmSupport {}),
        BimCommand::ArmTag(arm_utility::ArmTag {}),
        BimCommand::ArmTextNote(arm_utility::ArmTextNote {}),
        BimCommand::ArmViewport(arm_utility::ArmViewport {}),
        BimCommand::GestureTurn(gesture_keys::GestureTurn {}),
        BimCommand::GestureTurnBack(gesture_keys::GestureTurnBack {}),
        BimCommand::GestureQuarter(gesture_keys::GestureQuarter {}),
        BimCommand::GestureMirror(gesture_keys::GestureMirror {}),
        BimCommand::GestureNext(gesture_keys::GestureNext {}),
        BimCommand::GesturePrevious(gesture_keys::GesturePrevious {}),
        BimCommand::GestureRaise(gesture_keys::GestureRaise {}),
        BimCommand::GestureLower(gesture_keys::GestureLower {}),
        BimCommand::GestureBack(gesture_keys::GestureBack {}),
        BimCommand::GestureSystem(gesture_keys::GestureSystem {}),
        BimCommand::CreateView(create_view::CreateView { kind: "section".into(), parent: "bldg-1".into(), name: "Section A".into() }),
        BimCommand::EditFamily(edit_family::EditFamily { id: "fam-1".into(), part: "parameter".into(), op: "set".into(), key: "width".into(), value: "0.9".into() }),
        BimCommand::EditSchedule(edit_schedule::EditSchedule { id: "sch-wall".into(), part: "column".into(), op: "add".into(), key: "length".into(), value: String::new() }),
        BimCommand::ExportScheduleCsv(export_schedule_csv::ExportScheduleCsv { id: "sch-wall".into(), pressed: None }),
        BimCommand::ExportSheets(export_sheets::ExportSheets { format: "pdf".into(), sheet: None, locale: Some("de".into()), pressed: None }),
        BimCommand::PlaceComponent(browse_families::PlaceComponent { family: "fam-1".into() }),
        BimCommand::OpenFamily(browse_families::OpenFamily { family: "fam-1".into() }),
        BimCommand::SearchFamilies(browse_families::SearchFamilies { query: "door".into(), category: "door".into() }),
        BimCommand::SetOverride(set_override::SetOverride { component: "cmp-1".into(), name: "width".into(), value: "1.2".into() }),
        BimCommand::StoreyUp(move_storey::StoreyUp { ids: vec!["w-south".into()] }),
        BimCommand::StoreyDown(move_storey::StoreyDown { ids: vec!["w-south".into()] }),
        BimCommand::ViewClash(coordinate::ViewClash { first: "b-1".into(), second: "c-1".into(), mode: "zoom".into() }),
        BimCommand::RaiseIssue(coordinate::RaiseIssue { set: "cs-frame".into(), first: "b-1".into(), second: "c-1".into() }),
        BimCommand::ImportIssues(import_issues::ImportIssues { pressed: None }),
        BimCommand::CaptureViewpoint(coordinate::CaptureViewpoint { issue: "i-1".into() }),
        BimCommand::RestoreViewpoint(coordinate::RestoreViewpoint { issue: "i-1".into() }),
    ]
}

#[semio_framework_async_macros::async_test]
async fn command_ids_are_unique_and_cover_the_tool_roster() {
    let ids: Vec<&str> = every_command().iter().map(|command| command.command_id()).collect();
    let mut sorted = ids.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), ids.len(), "duplicate command ids in {ids:?}");
    let (mut covered, mut roster) = (ids.clone(), BIM_TOOL_IDS.to_vec());
    covered.sort_unstable();
    roster.sort_unstable();
    assert_eq!(covered, roster, "every command row is a bounded tool and every_command() covers every row");
    assert_eq!(BimCommand::TOOL_JOB_IDS, BIM_TOOL_IDS);
}

#[test]
fn every_command_proves_its_cancellation() {
    let proven: Vec<&str> = <BimModelApp as ArtifactEditor>::bounded_first_step_tool_proofs().iter().map(|proof| proof.tool_id).collect();
    assert_eq!(proven, BIM_TOOL_IDS);
}

#[semio_framework_async_macros::async_test]
async fn every_command_round_trips_through_text_and_binary() {
    for command in every_command() {
        semio_os_store_test_support::assert_op_text_binary_equivalence(&command);
    }
}

#[semio_framework_async_macros::async_test]
async fn the_creation_verbs_offer_their_kind_as_a_localized_choice() {
    let manifest = serde_json::to_value(create_bim_app()).expect("app definition json");
    let options = |verb: &str| {
        let action = manifest["actions"].as_array().expect("actions").iter().chain(manifest["commands"].as_array().expect("commands").iter()).find(|action| action["id"] == verb).unwrap_or_else(|| panic!("{verb} is declared"));
        let kind = action["args"].as_array().expect("args").iter().find(|arg| arg["id"] == "kind").unwrap_or_else(|| panic!("{verb} takes a kind")).clone();
        kind["schema"]["options"].as_array().unwrap_or_else(|| panic!("the kind of {verb} is a choice: {kind}")).iter().map(|option| (option["value"].as_str().expect("value").to_string(), option["label"].to_string())).collect::<Vec<_>>()
    };
    let entities = options("createEntity");
    for (kind, english, german) in [("wall", "Wall", "Wand"), ("storey", "Storey", "Geschoss")] {
        let (_, label) = entities.iter().find(|(value, _)| value == kind).unwrap_or_else(|| panic!("{kind} is a choice"));
        assert!(label.contains(english) && label.contains(german), "{label}");
    }
    assert!(entities.iter().all(|(value, _)| semio_s_artifact_bim_model_entities::editor::bim::entities::kind_of(value).is_some_and(|row| !row.library && row.create.is_some())), "only creatable, non-library kinds are offered");
    let views = options("createView");
    for (kind, english, german) in [("ceiling-plan", "Ceiling plan", "Deckenspiegel"), ("section", "Section", "Schnitt"), ("elevation", "Elevation", "Fassade"), ("elevations", "All four elevations", "Alle vier Fassaden"), ("perspective", "3D view", "3D-Ansicht")] {
        let (_, label) = views.iter().find(|(value, _)| value == kind).unwrap_or_else(|| panic!("{kind} is a choice"));
        assert!(label.contains(english) && label.contains(german), "{label}");
    }
}

#[semio_framework_async_macros::async_test]
async fn every_command_row_declares_a_manifest_action_with_a_description() {
    let manifest = create_bim_app();
    let mut declared = manifest.actions.iter().map(|action| action.id.as_str()).chain(manifest.commands.iter().map(|command| command.id.as_str())).filter(|id| BIM_TOOL_IDS.contains(id)).collect::<Vec<_>>();
    let mut expected = BIM_TOOL_IDS.to_vec();
    declared.sort_unstable();
    expected.sort_unstable();
    assert_eq!(declared, expected);
    assert!(manifest.commands.iter().all(|command| manifest.actions.iter().all(|action| action.id != command.id)), "no verb is declared as both an action and a command");
}
//#endregion 🔖️CommandSurface

//#region 🔖️ActionBridge
fn args(value: serde_json::Value) -> DslValue {
    semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture JSON"))
}

#[test]
fn the_bridge_folds_host_arguments_into_typed_commands() {
    use serde_json::json;
    let bridge = |action: &str, value: serde_json::Value| BimModelApp::command_from_action(action, &mut Some((args(value)).clone()), &mut None).unwrap_or_else(|error| panic!("{action} failed to bridge: {}", error.message));
    assert_eq!(bridge("bimOutlinePage", json!({"offset":64,"anchor":"plan:r7"})), BimCommand::BimOutlinePage(semio_s_artifact_bim_model_bim::editor::bim::bim_outline_page::BimOutlinePage { offset:64, anchor:"plan:r7".into() }));
    assert_eq!(bridge("createEntity", json!({ "kind": "wall" })), BimCommand::CreateEntity(create_entity::CreateEntity { kind: "wall".into(), parent: String::new(), name: String::new() }));
    assert_eq!(bridge("deleteSelection", json!({ "id": "w-south" })), BimCommand::DeleteSelection(delete_selection::DeleteSelection { ids: vec!["w-south".into()] }));
    assert_eq!(bridge("renameEntity", json!({ "id": "st-first", "value": "Upper" })), BimCommand::RenameEntity(rename_entity::RenameEntity { id: "st-first".into(), name: "Upper".into() }));
    assert_eq!(
        bridge("setField", json!({ "field": "height", "ids": ["st-ground"], "value": 3.5 })),
        BimCommand::SetField(set_field::SetField { ids: vec!["st-ground".into()], field: "height".into(), value: "3.5".into() })
    );
    assert_eq!(bridge("setView", json!({ "field": "section_enabled", "pressed": true })), BimCommand::SetView(set_view::SetView { field: "section_enabled".into(), value: String::new(), pressed: Some(true) }));
    assert_eq!(bridge("setView", json!({ "field": "cut_height", "value": 1.5 })), BimCommand::SetView(set_view::SetView { field: "cut_height".into(), value: "1.5".into(), pressed: None }));
    assert_eq!(
        bridge("setCamera", json!({ "windowId": "w1", "camera": { "x": 2, "y": -3, "zoom": 20 } })),
        BimCommand::SetCamera(set_camera::SetCamera { camera2d: Some(store::Viewport2d { x: 2.0, y: -3.0, zoom: 20.0 }), camera3d: None })
    );
    let BimCommand::SetCamera(semio_s_artifact_bim_model_coordination::editor::bim::commands::set_camera::SetCamera { camera2d: None, camera3d: Some(orbit) }) = bridge("setCamera", json!({ "position": [1, 2, 3], "target": [0, 0, 0], "zoom": 2 })) else { panic!("an orbit pose bridges to camera3d") };
    assert_eq!((orbit.position, orbit.zoom), ([1.0, 2.0, 3.0], 2.0));
    let BimCommand::CanvasPointerDown(press) = bridge("canvasPointerDown", json!({ "x": 5, "y": 6, "width": 800, "height": 600, "shift": true, "worldX": 1.5, "button": 0 })) else { panic!("a press bridges to canvasPointerDown") };
    assert_eq!((press.x, press.y, press.width, press.shift, press.ctrl), (5.0, 6.0, 800.0, true, false));
    let BimCommand::CanvasPointerMove(batch) = bridge("canvasPointerMove", json!({ "x": 7, "y": 8.5, "width": 800, "height": 600, "worldX": 1.5, "samples": [[5, 6], [6, 7.25], [7, 8.5]], "worldSamples": [[0.5, 1.0], [1.0, 1.5], [1.5, 2.0]] })) else { panic!("a move batch bridges to canvasPointerMove") };
    assert_eq!((batch.x, batch.y, batch.samples), (7.0, 8.5, vec![[5.0, 6.0], [6.0, 7.25], [7.0, 8.5]]), "the coalesced samples of the host lane reach the command oldest first");
    let BimCommand::CanvasPointerMove(single) = bridge("canvasPointerMove", json!({ "x": 7, "y": 8, "width": 800, "height": 600 })) else { panic!("a move bridges to canvasPointerMove") };
    assert!(single.samples.is_empty(), "a host that sends no samples still moves the pointer to x, y");
    assert_eq!(bridge("flipWalls", json!({ "id": "w-south" })), BimCommand::FlipWalls(flip_walls::FlipWalls { ids: vec!["w-south".into()] }));
    assert_eq!(bridge("attachWalls", json!({ "id": "w-south", "value": "roof-1" })), BimCommand::AttachWalls(attach_walls::AttachWalls { ids: vec!["w-south".into()], target: "roof-1".into() }));
    assert_eq!(bridge("attachWalls", json!({})), BimCommand::AttachWalls(attach_walls::AttachWalls { ids: Vec::new(), target: String::new() }));
    assert_eq!(bridge("armSweep", json!({})), BimCommand::ArmSweep(arm_utility::ArmSweep {}));
    assert_eq!(bridge("splitWall", json!({ "ids": ["w-south"], "value": 0.25 })), BimCommand::SplitWallAt(split_wall::SplitWallAt { ids: vec!["w-south".into()], at: "0.25".into() }));
    assert_eq!(bridge("splitWall", json!({})), BimCommand::SplitWallAt(split_wall::SplitWallAt { ids: Vec::new(), at: String::new() }));
    assert_eq!(
        bridge("setProperty", json!({ "id": "w-south", "value": "Pset.Fire = 90" })),
        BimCommand::SetProperty(set_property::SetProperty { ids: vec!["w-south".into()], pset: String::new(), property: String::new(), value: "Pset.Fire = 90".into() })
    );
    assert_eq!(
        bridge("removeProperty", json!({ "ids": ["w-south"], "pset": "Pset", "property": "Fire" })),
        BimCommand::RemoveProperty(remove_property::RemoveProperty { ids: vec!["w-south".into()], pset: "Pset".into(), property: "Fire".into() })
    );
    assert_eq!(bridge("placeElements", json!({ "ids": ["w-south"], "value": "1, 2" })), BimCommand::PlaceAt(place_elements::PlaceAt { ids: vec!["w-south".into()], at: "1, 2".into() }));
    assert_eq!(bridge("engagementSubmit", json!({ "value": "3, 4" })), BimCommand::EngagementSubmit(engagement_submit::EngagementSubmit { value: "3, 4".into() }));
    assert_eq!(bridge("engagementInput", json!({})), BimCommand::EngagementInput(engagement_input::EngagementInput { value: String::new() }));
    assert_eq!(bridge("armSlabWalls", json!({})), BimCommand::ArmSlabWalls(arm_utility::ArmSlabWalls {}));
    assert_eq!(bridge("selectFindings", json!({ "id": "w-south" })), BimCommand::SelectFindings(select_findings::SelectFindings { ids: vec!["w-south".into()] }));
    assert_eq!(bridge("exportModel", json!({ "format": "glb", "pressed": true })), BimCommand::ExportModel(export_model::ExportModel { format: "glb".into(), pressed: Some(true), locale: None }));
    assert_eq!(bridge("exportModel", json!({})), BimCommand::ExportModel(export_model::ExportModel { format: "ifc2x3".into(), pressed: None, locale: None }));
    assert_eq!(bridge("analyseModel", json!({ "pressed": false })), BimCommand::AnalyseModel(analyse_model::AnalyseModel { pressed: Some(false) }));
    assert_eq!(bridge("setClassification", json!({ "ids": ["w-south"], "system": "cs-uni", "code": "Ss_25" })), BimCommand::SetClassification(set_classification::SetClassification { ids: vec!["w-south".into()], system: "cs-uni".into(), code: "Ss_25".into() }));
    assert_eq!(bridge("setClassification", json!({ "id": "w-south", "system": "cs-uni", "value": "Ss_25" })), BimCommand::SetClassification(set_classification::SetClassification { ids: vec!["w-south".into()], system: "cs-uni".into(), code: "Ss_25".into() }));
    assert_eq!(bridge("removeClassification", json!({ "id": "w-south", "system": "cs-uni" })), BimCommand::RemoveClassification(remove_classification::RemoveClassification { ids: vec!["w-south".into()], system: "cs-uni".into() }));
    assert_eq!(bridge("applyTemplate", json!({ "id": "w-south", "template": "pt-wall" })), BimCommand::ApplyTemplate(apply_template::ApplyTemplate { ids: vec!["w-south".into()], template: "pt-wall".into() }));
    assert_eq!(bridge("editTemplate", json!({ "id": "pt-wall", "op": "add", "value": "Mass:real" })), BimCommand::EditTemplate(edit_template::EditTemplate { id: "pt-wall".into(), op: "add".into(), index: String::new(), field: String::new(), value: "Mass:real".into() }));
    assert_eq!(bridge("editClassification", json!({ "id": "cs-uni", "op": "add", "value": "Pr_20 | Products" })), BimCommand::EditClassification(edit_classification::EditClassification { id: "cs-uni".into(), op: "add".into(), code: String::new(), title: "Pr_20 | Products".into(), parent: String::new() }));
    assert_eq!(bridge("searchClassification", json!({ "system": "cs-uni", "value": "wall" })), BimCommand::SearchClassification(search_classification::SearchClassification { system: "cs-uni".into(), query: "wall".into() }));
    assert_eq!(bridge("cursorRightFar", json!({})), BimCommand::CursorRightFar(cursor_keys::CursorRightFar {}));
    assert!(BimModelApp::command_from_action("nonsense", &mut None, &mut None).is_err());
}
//#endregion 🔖️ActionBridge

//#region 🔖️Dispatch
#[semio_framework_async_macros::async_test]
async fn creating_a_storey_stacks_it_on_the_last_one_and_undo_redo_round_trips() {
    let mut app = bim_app_with_demo().await;
    let result = dispatch(&mut app, BimCommand::CreateEntity(semio_s_artifact_bim_model_coordination::editor::bim::commands::create_entity::CreateEntity { kind: "storey".into(), parent: "bldg-1".into(), name: "Attic".into() })).await;
    assert!(result.edited_document(), "creating an entity writes the document lane");
    let snapshot = app.snapshot().expect("snapshot");
    assert_eq!(snapshot.storeys.len(), 3);
    let attic = snapshot.storeys.values().find(|storey| storey.name == "Attic").expect("the new storey is named as asked");
    assert_eq!((attic.level, attic.building.as_str()), (2, "bldg-1"));
    history_verb(&mut app, "undo").await;
    assert_eq!(app.snapshot().expect("snapshot").storeys.len(), 2);
    history_verb(&mut app, "redo").await;
    assert_eq!(app.snapshot().expect("snapshot").storeys.len(), 3);
}

#[semio_framework_async_macros::async_test]
async fn a_default_name_comes_from_the_addressed_locale_and_an_unknown_kind_is_refused() {
    let mut app = bim_app_with_demo().await;
    let german = view(Locale::De, &[], None);
    let result = dispatch_in(&mut app, BimCommand::CreateEntity(semio_s_artifact_bim_model_coordination::editor::bim::commands::create_entity::CreateEntity { kind: "storey".into(), parent: String::new(), name: String::new() }), &german).await;
    assert!(result.edited_document());
    assert!(app.snapshot().expect("snapshot").storeys.values().any(|storey| storey.name == "Geschoss 3"), "the default name is the German kind label and the next ordinal");
}

#[semio_framework_async_macros::async_test]
async fn resizing_a_storey_through_set_field_re_infers_the_walls_above_it() {
    let mut app = bim_app_with_demo().await;
    let result = dispatch(&mut app, BimCommand::SetField(semio_s_artifact_bim_model_coordination::editor::bim::commands::set_field::SetField { ids: vec!["st-ground".into()], field: "height".into(), value: "3.6".into() })).await;
    assert!(result.edited_document());
    let snapshot = app.snapshot().expect("snapshot");
    assert!((snapshot.storeys["st-ground"].height - 3.6).abs() < 1e-12);
    let height = semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::with_inference(None, &snapshot, |inference| inference.wall_layout["w-south"].height);
    assert!((height - 3.6).abs() < 1e-9, "the wall follows its storey by inference, got {height}");
}

#[semio_framework_async_macros::async_test]
async fn renaming_deleting_and_undoing_walks_the_history() {
    let mut app = bim_app_with_demo().await;
    assert!(dispatch(&mut app, BimCommand::RenameEntity(rename_entity::RenameEntity { id: "st-first".into(), name: "Upper".into() })).await.edited_document());
    assert_eq!(app.snapshot().expect("snapshot").storeys["st-first"].name, "Upper");
    assert!(dispatch(&mut app, BimCommand::DeleteSelection(delete_selection::DeleteSelection { ids: vec!["w-south".into()] })).await.edited_document());
    assert!(!app.snapshot().expect("snapshot").walls.contains_key("w-south"));
    history_verb(&mut app, "undo").await;
    assert!(app.snapshot().expect("snapshot").walls.contains_key("w-south"), "the delete's concrete inverse restores the wall");
    assert_eq!(app.snapshot().expect("snapshot").storeys["st-first"].name, "Upper");
}

#[semio_framework_async_macros::async_test]
async fn deleting_walls_is_one_history_row_and_undo_restores_them() {
    let mut app = bim_app_with_demo().await;
    assert!(dispatch(&mut app, BimCommand::DeleteSelection(delete_selection::DeleteSelection { ids: vec!["w-south".into(), "w-east".into()] })).await.edited_document());
    let snapshot = app.snapshot().expect("snapshot");
    assert_eq!(snapshot.walls.keys().cloned().collect::<Vec<_>>(), vec!["w-north".to_string(), "w-west".to_string()]);
    history_verb(&mut app, "undo").await;
    let restored = app.snapshot().expect("snapshot");
    assert_eq!(restored.walls.len(), 4);
}
//#endregion 🔖️Dispatch

//#region 🔖️Windows
const LEFT: &str = "bim-plan-left";
const RIGHT: &str = "bim-plan-right";

fn two_plans() -> (ViewModel, ViewModel) {
    let windows = [(LEFT, semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::WINDOW_KIND_ID), (RIGHT, semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::WINDOW_KIND_ID), ("bim-world", semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::WINDOW_KIND_ID)];
    (view(Locale::En, &windows, Some(LEFT)), view(Locale::En, &windows, Some(RIGHT)))
}

#[test]
fn two_plan_windows_keep_their_own_storey_and_camera_and_the_document_stays_untouched() {
    std::thread::Builder::new()
        .name("bim-plan-window-isolation".into())
        .stack_size(8 * 1024 * 1024)
        .spawn(|| {
            let mut future = std::pin::pin!(async {
                let mut app = bim_app_with_demo().await;
                let (left, right) = two_plans();
                let before = app.document_pack().await.expect("pack");
                let moved = dispatch_in(&mut app, BimCommand::SetView(set_view::SetView { field: "view".into(), value: "v-plan-st-first".into(), pressed: None }), &left).await;
                assert!(moved.wrote(TypedOperationResultLane::WindowConfig) && !moved.edited_document(), "a view parameter writes the window config lane only");
                let panned = dispatch_in(&mut app, BimCommand::SetCamera(set_camera::SetCamera { camera2d: Some(store::Viewport2d { x: 4.0, y: -3.0, zoom: 25.0 }), camera3d: None }), &right).await;
                assert!(panned.wrote(TypedOperationResultLane::WindowConfig));
                let left_scene = canvas_scene(&mut app, plan::BODY_KEY, &left).await;
                let right_scene = canvas_scene(&mut app, plan::BODY_KEY, &right).await;
                assert!(left_scene.layers_json.len() < right_scene.layers_json.len(), "the first storey has no walls, the ground storey has");
                assert_eq!((right_scene.camera_x, right_scene.camera_y, right_scene.zoom), (4.0, -3.0, 25.0));
                assert!(right_scene.framing.is_none(), "a navigated window keeps its pose");
                assert_ne!((left_scene.camera_x, left_scene.zoom), (right_scene.camera_x, right_scene.zoom), "the cameras never cross windows");
                let after = app.document_pack().await.expect("pack");
                assert!(before.pack == after.pack && before.spr == after.spr, "window config never changes document bytes");
            });
            let waker = std::task::Waker::noop();
            let mut context = std::task::Context::from_waker(waker);
            loop {
                if let std::task::Poll::Ready(()) = future.as_mut().poll(&mut context) {
                    break;
                }
                std::thread::yield_now();
            }
        })
        .expect("spawn")
        .join()
        .expect("window isolation law");
}

#[semio_framework_async_macros::async_test]
async fn the_world_window_renders_one_instance_per_wall_with_the_elements_domain() {
    let mut app = bim_app_with_demo().await;
    let world_view = view(Locale::En, &[("bim-world", semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::WINDOW_KIND_ID)], Some("bim-world"));
    let scene = world_scene(&mut app, &world_view).await;
    assert_eq!(scene.domain_id.as_deref(), Some(semio_s_artifact_bim_model_interaction::editor::bim::interaction::BIM_ELEMENT_DOMAIN));
    let instances: Vec<serde_json::Value> = serde_json::from_str(&scene.instances_json).expect("instances");
    assert_eq!(instances.len(), 4);
}
//#endregion 🔖️Windows

//#region 🔖️Panels
#[semio_framework_async_macros::async_test]
async fn the_outliner_nests_the_model_and_speaks_both_languages() {
    let mut app = bim_app_with_demo().await;
    let english = render_text(&mut app, semio_s_artifact_bim_model_dispatch_context::editor::bim::panels::outliner::BODY_KEY, &plain(Locale::En)).await;
    for expected in ["Demo House", "Plot", "House", "Ground", "First", "Walls"] {
        assert!(english.contains(expected), "the English outliner shows '{expected}': {english}");
    }
    let german = render_text(&mut app, semio_s_artifact_bim_model_dispatch_context::editor::bim::panels::outliner::BODY_KEY, &plain(Locale::De)).await;
    assert!(german.contains("Wände") && !german.contains("Add "), "the German outliner is German: {german}");
}

#[semio_framework_async_macros::async_test]
async fn the_properties_panel_summarises_the_model_when_nothing_is_selected() {
    let mut app = bim_app_with_demo().await;
    let english = render_text(&mut app, semio_s_artifact_bim_model_gestures::editor::bim::panels::properties::BODY_KEY, &plain(Locale::En)).await;
    assert!(english.contains("Nothing selected") && english.contains("s.bim.model@1"), "{english}");
    let german = render_text(&mut app, semio_s_artifact_bim_model_gestures::editor::bim::panels::properties::BODY_KEY, &plain(Locale::De)).await;
    assert!(german.contains("Nichts ausgewählt"), "{german}");
}

#[semio_framework_async_macros::async_test]
async fn the_library_lists_the_types_and_materials_of_the_model() {
    let mut app = bim_app_with_demo().await;
    let text = render_text(&mut app, semio_s_artifact_bim_model_dispatch_context::editor::bim::panels::library::BODY_KEY, &plain(Locale::En)).await;
    for expected in ["Materials", "Brick", "Mineral Wool", "Wall types", "Brick 300"] {
        assert!(text.contains(expected), "the library shows '{expected}': {text}");
    }
}

#[semio_framework_async_macros::async_test]
async fn the_schedule_lists_the_walls_and_the_section_cuts_them() {
    let mut app = bim_app_with_demo().await;
    assert!(dispatch(&mut app, BimCommand::CreateEntity(create_entity::CreateEntity { kind: "schedule".into(), parent: "wall".into(), name: "Wall schedule".into() })).await.edited_document());
    let created = app.snapshot().expect("snapshot").schedules.keys().next().cloned().expect("the new wall schedule");
    let schedule_window = view(Locale::En, &[("bim-schedule", semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::schedule::WINDOW_KIND_ID)], Some("bim-schedule"));
    assert!(dispatch_in(&mut app, BimCommand::SetView(set_view::SetView { field: "schedule".into(), value: created, pressed: None }), &schedule_window).await.wrote(TypedOperationResultLane::WindowConfig));
    let schedule_text = render_text(&mut app, semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::schedule::BODY_KEY, &schedule_window).await;
    assert!(schedule_text.contains("South") && schedule_text.contains("Net volume"), "{schedule_text}");
    let section_view = view(Locale::En, &[("bim-section", semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::section::WINDOW_KIND_ID)], Some("bim-section"));
    let section_scene = canvas_scene(&mut app, semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::section::BODY_KEY, &section_view).await;
    assert!(section_scene.layers_json.contains("st-ground/Datum/0"), "the section draws the storey datum lines");
}

#[semio_framework_async_macros::async_test]
async fn an_unknown_body_is_named_not_crashed_on() {
    let mut app = bim_app().await;
    assert!(render_text(&mut app, "bim.edit.nowhere", &plain(Locale::De)).await.contains("bim.edit.nowhere"));
}
//#endregion 🔖️Panels

//#region 🔖️Faults
#[semio_framework_async_macros::async_test]
async fn every_refusal_code_the_commands_raise_has_an_english_and_a_german_notice() {
    let codes: Vec<&str> = bim_fault_notices().iter().map(|(code, _)| *code).collect();
    for code in [
        "bim.create.kind-unknown",
        "bim.create.unsupported",
        "bim.create.storey-missing",
        "bim.delete.unsupported",
        "bim.rename.unsupported",
        "bim.set.read-only",
        "bim.set.value-invalid",
        "bim.view.window-required",
        "bim.camera.pose-mismatch",
        "bim.tool.input-invalid",
        "bim.split.fraction-invalid",
        "bim.flip.wall-missing",
        "bim.storey.target-missing",
        "bim.storey.no-neighbour",
        "bim.property.value-invalid",
        "bim.place.point-invalid",
    ] {
        assert!(codes.contains(&code), "no notice for {code}");
    }
    let mut unique = codes.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(unique.len(), codes.len());
}
//#endregion 🔖️Faults

semio_plugin::history_edit_acceptance_law!(
    "bim",
    semio_s_artifact_bim_model_bim::editor::bim::BimModelApp,
    semio_s_artifact_bim_model_bim::editor::bim::fixture::context::bim_app_manifest_for_tests,
    fixtures_root = semio_framework_test_fixtures::repo_root!().join("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any")
);

#[test]
fn a_window_reads_its_drawing_once_per_revision_and_keys_an_unchanged_one_like_the_first() {
    use semio_s_artifact_bim_model_gestures::editor::bim::gestures::{drawn_since, kept, GestureOwner};
    let owner = semio_plugin::ArtifactInstanceOperationOwnerHandle::new(Box::new(GestureOwner::default()));
    let reads = std::cell::Cell::new(0);
    let since = |revision: u8, drawing: &str| {
        drawn_since(Some(&owner), "window", (), [revision; 32], || {
            reads.set(reads.get() + 1);
            drawing.to_string()
        })
    };
    assert_eq!((since(1, "a"), since(1, "a"), since(2, "a"), since(3, "b"), since(4, "b")), ([1; 32], [1; 32], [1; 32], [3; 32], [3; 32]));
    assert_eq!(reads.get(), 4, "one read for each new revision");
    let shown = |view: u8, revision: u8, drawing: &str| drawn_since(Some(&owner), "other", view, [revision; 32], || drawing.to_string());
    assert_eq!((shown(1, 1, "a"), shown(2, 1, "ab"), shown(2, 2, "a")), ([1; 32], [1; 32], [2; 32]), "a view switch never carries the drawing of the view before");
    let made = std::cell::Cell::new(0);
    let layers = |key: u8| {
        kept(Some(&owner), "window", key, || {
            made.set(made.get() + 1);
            key.to_string()
        })
    };
    assert_eq!((layers(1), layers(1), layers(2), made.get()), ("1".to_string(), "1".to_string(), "2".to_string(), 2));
}

#[test]
fn every_window_kind_of_the_manifest_takes_arm_escape_enter_and_submit() {
    std::thread::Builder::new()
        .name("bim-window-kinds-commands".into())
        .stack_size(8 * 1024 * 1024)
        .spawn(|| {
            let mut future = std::pin::pin!(async {
                let definition = create_bim_app();
                let kinds: Vec<String> = definition.window_kinds.iter().map(|kind| kind.id.clone()).collect();
                let mut app = bim_app_with_demo().await;
                for kind in &kinds {
                    let addressed = view(Locale::En, &[("window", kind.as_str())], Some("window"));
                    let armed = dispatch_in(&mut app, BimCommand::ArmWall(arm_utility::ArmWall {}), &addressed).await;
                    assert!(format!("{:?}", armed.result.requested_effects).contains("SetActiveUtility"), "{kind}: the tool is armed");
                    dispatch_in(&mut app, BimCommand::CanvasEscape(canvas_escape::CanvasEscape {}), &addressed).await;
                    dispatch_in(&mut app, BimCommand::CanvasCommitDraft(canvas_commit_draft::CanvasCommitDraft {}), &addressed).await;
                    dispatch_in(&mut app, BimCommand::EngagementSubmit(engagement_submit::EngagementSubmit { value: String::new() }), &addressed).await;
                }
            });
            let waker = std::task::Waker::noop();
            let mut context = std::task::Context::from_waker(waker);
            loop {
                if let std::task::Poll::Ready(()) = future.as_mut().poll(&mut context) {
                    break;
                }
                std::thread::yield_now();
            }
        })
        .expect("spawn")
        .join()
        .expect("window kinds law");
}

#[test]
fn delete_declares_every_lane_of_the_back_step_it_hands_a_running_gesture() {
    let lanes = |id: &str| semio_s_artifact_bim_model_bim::editor::bim::BIM_PUBLICATION_CONTRACTS.iter().find(|contract| contract.tool_id == id).expect("a declared command").lanes;
    assert!(lanes("gestureBack").iter().all(|lane| lanes("deleteSelection").contains(lane)));
}

