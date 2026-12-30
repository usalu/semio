//! 🧠️ Laws of the CAD editor's caches and faults: what an unchanged revision or a pointer move leaves alone, what an edit
//! rebuilds, and how an unreadable child reads. See [`super`].

use super::*;
use super::context::*;
#[cfg(test)] use semio_s_artifact_cad_cad_modes as edit;
use semio_s_artifact_cad_cad_interaction::{CommitScene, SceneIndex};
use semio_s_artifact_cad_cad_play::{cad_composed_pane_count, CadChildRead, CadComposedPane, CadComposedPanes};
use semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot;
use semio_s_artifact_stdio_semio_model::schema::snapshot::SemioModelSnapshot;

fn boxes(count: usize) -> Vec<CadObject> {
    (0..count).map(|at| CadObject { origin: [at as f64 * 2.0, 0.0, 0.0], ..make_object_for_typology("spatial.shape.primitive.box", at, CadPaneId::Shape) }).collect()
}

fn pointer(x: f64) -> semio_framework_value::DslValue {
    semio_framework_value::DslValue::Array([x, 1.0, 0.0].into_iter().map(semio_framework_value::DslValue::float).collect())
}

/// ⚖️ LAW: an unchanged revision composes nothing; a changed document identity composes afresh.
#[semio_framework_async_macros::async_test]
async fn a_pane_is_composed_once_per_revision() {
    let scene = forest_play_scene();
    let first = CadComposedPanes::compose(&scene, &ChildContentView::EMPTY);
    let composed = cad_composed_pane_count();
    let again = CadComposedPanes::compose(&scene, &ChildContentView::EMPTY);
    assert_eq!(cad_composed_pane_count(), composed, "a second read of the same revision composes no pane");
    assert!(CadPaneId::all().into_iter().all(|pane| std::sync::Arc::ptr_eq(first.shared(pane), again.shared(pane))));
    let mut other = scene.clone();
    other.id = format!("{}-other", scene.id);
    let _ = CadComposedPanes::compose(&other, &ChildContentView::EMPTY);
    assert_eq!(cad_composed_pane_count(), composed + 4, "another document composes its four panes");
}

/// ⚖️ LAW: an edit of one pane's child recomposes that pane and leaves the others' composition shared.
#[semio_framework_async_macros::async_test]
async fn an_edit_invalidates_the_edited_pane_only() {
    let mut app = new_app().await;
    let scene = app.snapshot().expect("snapshot");
    let before = CadComposedPanes::compose(&scene, &app.test_child_content_view());
    let command = command_from_action("addObject", None);
    dispatch_original_fixture_command(&mut app.0, &command, &meta("local"), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("add");
    settle(&mut app).await;
    let after = CadComposedPanes::compose(&app.snapshot().expect("snapshot"), &app.test_child_content_view());
    assert_eq!(after.pane(CadPaneId::Shape).objects.len(), before.pane(CadPaneId::Shape).objects.len() + 1);
    assert!(!std::sync::Arc::ptr_eq(before.shared(CadPaneId::Shape), after.shared(CadPaneId::Shape)));
    assert!(std::sync::Arc::ptr_eq(before.shared(CadPaneId::Building), after.shared(CadPaneId::Building)));
    settle_history_verb(&mut app.0, "undo", TEST_INSTANCE, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    let undone = CadComposedPanes::compose(&app.snapshot().expect("snapshot"), &app.test_child_content_view());
    assert!(std::sync::Arc::ptr_eq(before.shared(CadPaneId::Shape), undone.shared(CadPaneId::Shape)), "an undo returns to the composition held before the edit");
    close(&mut app);
}

/// ⚖️ LAW: a pointer move over a pane of 1,000 objects rebuilds neither a lane nor a mesh; an edit of one object
/// re-tessellates one mesh.
#[semio_framework_async_macros::async_test]
async fn a_pointer_move_over_a_thousand_objects_recomputes_only_the_overlay() {
    let objects = boxes(1_000);
    let shape = std::sync::Arc::new(CadComposedPane::of_objects(objects.clone()));
    let empty = std::sync::Arc::new(CadComposedPane::default());
    let mut runtime = CadPlayRuntime::default();
    assert!(start_interaction_session(&mut runtime, CadPaneId::Shape, "primitive.box"));
    let mut view = CadPlayView { document: default_document(), panes: CadComposedPanes::from_panes([shape, empty.clone(), empty.clone(), empty.clone()]), runtime, children: ChildContentView::EMPTY, interaction: CadInteractionSnapshot::default(), axes: None };
    let render = |view: &CadPlayView| {
        let _ = edit::build_world_scene_for_pane(view, CadPaneId::Shape, "cad.play.scene3d/shape", None, CadDislocateOptions::default(), semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::En);
    };
    let rows_before = edit::cad_mesh_rows_built();
    render(&view);
    let built = (edit::cad_scene_lanes_built(), edit::cad_mesh_rows_built());
    assert_eq!(built.1 - rows_before, 1_000);
    for x in [1.0, 2.0, 3.0] {
        apply_event(view.runtime.engagement_session.as_mut().expect("session"), "pointer.move", Some(&pointer(x)));
        render(&view);
    }
    assert_eq!((edit::cad_scene_lanes_built(), edit::cad_mesh_rows_built()), built, "a pointer move rebuilds only the overlay");
    let mut edited = objects;
    edited[7].extent = Some([2.0, 2.0, 2.0]);
    view.panes = CadComposedPanes::from_panes([std::sync::Arc::new(CadComposedPane::of_objects(edited)), empty.clone(), empty.clone(), empty]);
    render(&view);
    assert_eq!((edit::cad_scene_lanes_built(), edit::cad_mesh_rows_built()), (built.0 + 1, built.1 + 1), "one edited object is one tessellation");
}

/// ⚖️ LAW: a pointer move writes only the changed context entries; it neither decodes nor encodes the whole session.
#[semio_framework_async_macros::async_test]
async fn a_pointer_move_leaves_the_persisted_session_alone() {
    let app = CadPlayApp::default();
    let scene = default_document();
    let config = CadConfig::default();
    let (_, started) = drive_engagement(&app, &scene, "engagementSubmit", Some(semio_framework_pack_json::json!({ "pane": "shape" })), &config, &typed("b")).expect("submit");
    let (_, first) = drive_engagement(&app, &scene, "worldPointerMove", Some(semio_framework_pack_json::json!({ "position": [1.0, 2.0, 0.0] })), &config, &started).expect("move");
    let counted = semio_s_artifact_cad_cad_kit::cad_session_codec_counts();
    let (emit, second) = drive_engagement(&app, &scene, "worldPointerMove", Some(semio_framework_pack_json::json!({ "position": [3.0, 4.0, 0.0] })), &config, &first).expect("move");
    assert_eq!(semio_s_artifact_cad_cad_kit::cad_session_codec_counts(), counted);
    assert_eq!(second.engagement_session_json, started.engagement_session_json);
    assert_ne!(second.engagement_pointer_json, first.engagement_pointer_json);
    let session = cad_runtime_from(&config, &second).engagement_session.expect("session");
    assert_eq!(session.context.0.get("cursor"), Some(&semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!([3.0, 4.0, 0.0]))));
    assert!(matches!(emit.ui_scope, semio_framework::kernel::UiDirtyScope::Partial { ref window_bodies, engagements: true, .. } if window_bodies.len() == 1), "a move repaints one view: {:?}", emit.ui_scope);
}

/// ⚖️ LAW: only an absent child reads as genesis; an unreadable one is a fault over an empty pane.
#[semio_framework_async_macros::async_test]
async fn an_unreadable_child_is_a_fault_and_never_genesis() {
    let fixture: semio_framework_value::DslValue = semio_framework_pack_json::from_json_str(include_str!("🧫️fixtures/🚨️pane-read/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture");
    let scene = forest_play_scene();
    for row in fixture.get("rows").and_then(|rows| rows.as_array()).expect("rows") {
        let flag = |key: &str| matches!(row.get(key), Some(semio_framework_value::DslValue::Bool(true)));
        let unreadable = row.get("model").and_then(|model| model.as_str()) == Some("unreadable");
        let pane = CadComposedPane::compose_read(
            &scene,
            CadPaneId::Building,
            |_| if unreadable { CadChildRead::<std::sync::Arc<SemioModelSnapshot>>::Unreadable } else { CadChildRead::Absent },
            |_| CadChildRead::<std::sync::Arc<SemioBrepSnapshot>>::Absent,
            |_| None,
            None,
        );
        assert_eq!(pane.fault.is_some(), flag("fault"));
        assert_eq!(!pane.objects.is_empty(), flag("genesisObjects"));
    }
}

/// 🪆️ A live model child of `pane` holding `content`, as a child store would publish it.
fn with_model_child<T: Send + Sync + 'static>(children: &ChildContentView, registry: &store::os_store::SnapshotReadRegistryHandle, scene: &CadSnapshot, pane: CadPaneId, content: T) -> ChildContentView {
    let handle = semio_s_artifact_cad_cad_model::snapshot::cad_pane_model(scene, pane).expect("a model child handle");
    let slot = semio_s_artifact_cad_cad_model::snapshot::cad_pane_model_slot(pane);
    let content = std::sync::Arc::new(content);
    let lease = registry.try_issue(std::sync::Arc::clone(&content)).unwrap_or_else(|_| panic!("a free read lease"));
    let index = ChildContentView::hash(semio_plugin::app::MemberKeyRef::root(slot, &handle.child_id)).expect("a member slot");
    children.insert_entry_admitted(index, semio_plugin::app::ChildContentEntry { owner: String::new(), slot: slot.into(), child_id: handle.child_id.clone(), artifact_id: handle.target.artifact_id.clone(), dialect: handle.target.dialect.clone(), revision: [pane.index() as u8 + 1; 32], snapshot: store::os_store::snapshot_read::ErasedSnapshotRead::new(content, lease) })
}

/// ⚖️ LAW: a really unreadable child shows its notice in its window and blocks an edit of another pane.
#[test]
fn an_unreadable_child_shows_the_notice_and_blocks_edits() {
    let scene = forest_play_scene();
    let registry = store::os_store::SnapshotReadRegistryHandle::new();
    let readable = with_model_child(&ChildContentView::EMPTY, &registry, &scene, CadPaneId::Shape, semio_s_artifact_cad_cad_model::geometry::semio_model_snapshot_from_objects(&[]));
    let children = with_model_child(&readable, &registry, &scene, CadPaneId::Building, String::from("not a model"));
    let panes = CadComposedPanes::compose(&scene, &children);
    assert!(panes.pane(CadPaneId::Building).fault.is_some() && panes.pane(CadPaneId::Building).objects.is_empty());
    assert!(panes.pane(CadPaneId::Shape).fault.is_none());
    let history = empty_history();
    let config = CadConfig::default();
    let doc = ArtifactView::with_children(&scene, &history, children.clone());
    let app = CadPlayApp::default();
    let node = render_direct(&app, building::BODY_KEY, &doc, &config, &four_pane_view()).expect("notice body");
    let drawn = format!("{node:?}");
    assert!(drawn.contains("cannot be read") || drawn.contains("kann nicht gelesen"), "{drawn}");
    let cfg = ConfigView { snapshot: &config, window: None };
    let mut ctx = CadDispatchCtx::new(CadInteractionSnapshot::default(), None, CadWorldWindowTransient::default());
    let emit = command_from_action("addObject", None).dispatch(&doc, &cfg, &mut ctx).expect("the readable pane takes the object");
    assert!(!emit.child_preparations.is_empty());
    let fault = semio_s_artifact_cad_cad_kit::cad_admit_emit(&scene, &children, emit).err().expect("the edit is refused");
    assert_eq!(fault.code.0, "cad.pane.unreadable");
    drop(doc);
    std::mem::forget((readable, children, registry));
}

/// ⚖️ LAW: a snap examines the items near the pointer, not every long wall of the scene.
#[semio_framework_async_macros::async_test]
async fn long_walls_elsewhere_are_not_examined_by_a_snap() {
    let walls = (0..200_u32).map(|at| CadObject { origin: [0.0, f64::from(at) * 40.0, 0.0], extent: Some([100.0, 0.2, 3.0]), solid_handle: None, primitives: Vec::new(), ..make_object_for_typology("building.building.wall", at as usize, CadPaneId::Building) }).collect();
    let index = SceneIndex::build(&CommitScene::new(walls, None));
    let _ = index.snap([50.0, 0.0, 0.0], 0.25);
    assert!(index.probes() < 100, "examined {}", index.probes());
}

/// ⚖️ LAW: every import format has its row in the format table.
#[test]
fn every_import_format_has_a_table_row() {
    for format in semio_s_artifact_cad_cad_io::import_admission::CadImportFormat::ALL {
        assert!(!format.stdio_kind().is_empty() && !format.extensions().is_empty(), "{}", format.id());
    }
}

/// ⚖️ LAW: a window of many finely tessellated solids publishes through its scene resources in a surface of bounded size,
/// where the same lanes inline refused the window (`4098 items against 4097` at 20 boxes and 2 spheres).
#[semio_framework_async_macros::async_test]
async fn two_hundred_boxes_and_twenty_spheres_publish_within_one_surface() {
    let mut objects = boxes(200);
    objects.extend((0..20).map(|at| CadObject { origin: [at as f64 * 4.0, 10.0, 0.0], extent: Some([2.0 + at as f64 * 0.01; 3]), ..make_object_for_typology("spatial.shape.solid.sphere", 200 + at, CadPaneId::Shape) }));
    let shape_pane = std::sync::Arc::new(CadComposedPane::of_objects(objects));
    let empty = std::sync::Arc::new(CadComposedPane::default());
    let view = CadPlayView { document: default_document(), panes: CadComposedPanes::from_panes([shape_pane, empty.clone(), empty.clone(), empty]), runtime: CadPlayRuntime::default(), children: ChildContentView::EMPTY, interaction: CadInteractionSnapshot::default(), axes: None };
    let support = [semio_framework::TreeWindowRequest { body_key: shape::BODY_KEY.into(), node_key: "framework.resource.scene.v1".into(), open: None, offset: 1, rows: 0 }];
    let requests = semio_plugin::WindowResourceRequests { window_id: "cad-window-shape", body_key: shape::BODY_KEY, requests: &support };
    let surface = edit::publish_world_scene_for_pane(&view, CadPaneId::Shape, shape::SURFACE_ID, None, CadDislocateOptions::default(), semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::En, &requests).expect("the window shows");
    fn nodes(node: &semio_plugin::BuiltNode) -> usize {
        1 + node.children.iter().map(nodes).sum::<usize>()
    }
    assert!(nodes(&surface) <= 128, "{} nodes", nodes(&surface));
}
