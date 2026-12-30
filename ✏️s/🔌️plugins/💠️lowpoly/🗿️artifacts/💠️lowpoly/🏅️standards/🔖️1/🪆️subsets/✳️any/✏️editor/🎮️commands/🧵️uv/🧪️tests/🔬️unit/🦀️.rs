extern crate semio_os_kernel as protocol;
#[path = "../../../../🧪️tests/🧰️support/🦀️.rs"]
mod context;
use crate::context::{act, app_with_registry, committed_edits, dispatch, dispatch_refused, LowpolyApp};
use semio_plugin::PluginApp;
use semio_s_artifact_lowpoly_lowpoly_commands::uv::{self, UvPointer};
use semio_s_artifact_lowpoly_lowpoly_config::LowpolyConfig;
use semio_s_artifact_lowpoly_lowpoly_editor::LowpolyCommand;
use semio_s_artifact_lowpoly_lowpoly_model::managed_mesh::LowpolyMeshState;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::{LowpolyObject, LowpolySelection};

fn object(app: &LowpolyApp) -> LowpolyObject {
    app.snapshot().expect("projection").objects[0].clone()
}

fn mesh(app: &LowpolyApp) -> LowpolyMeshState {
    object(app).mesh_state.expect("managed mesh")
}

/// 🧱️ Everything a texture edit must leave alone: positions, connectivity and paint.
fn kept(app: &LowpolyApp) -> (String, String, String) {
    let object = object(app);
    let state = object.mesh_state.clone().expect("managed mesh");
    (format!("{:?}", state.vertices), format!("{:?}", state.halfedges.iter().map(|edge| (edge.vertex, edge.twin, edge.next, edge.face)).collect::<Vec<_>>()), format!("{:?}", object.paint_layers))
}

fn uvs(state: &LowpolyMeshState) -> Vec<[f32; 2]> {
    state.halfedges.iter().map(|edge| edge.uv).collect()
}

async fn one_edit_one_undo(app: &mut LowpolyApp, command: LowpolyCommand) {
    let verb = command.command_id().to_string();
    let (before, held, edits) = (mesh(app), kept(app), committed_edits(app).await);
    dispatch(app, command).await;
    assert_ne!(mesh(app), before, "{verb} changed nothing");
    assert_eq!(kept(app), held, "{verb} changed more than the texture channel");
    assert_eq!(committed_edits(app).await, edits + 1, "{verb} is one edit");
    act(app, "undo", serde_json::json!({})).await;
    assert_eq!(mesh(app), before, "one undo restores the mesh exactly after {verb}");
}

fn typed(translate_u: Option<f32>, angle: Option<f32>, mirror: Option<&str>) -> LowpolyCommand {
    LowpolyCommand::TransformUv(uv::transform_uv::TransformUv { translate_u, translate_v: None, angle, scale_u: None, scale_v: None, mirror: mirror.map(str::to_string) })
}

#[semio_framework_async_macros::async_test]
async fn every_texture_edit_is_one_exactly_undoable_step_that_keeps_topology_and_paint() {
    let mut app = app_with_registry().await;
    dispatch(&mut app, LowpolyCommand::UnwrapActive(uv::unwrap_active::UnwrapActive {})).await;
    one_edit_one_undo(&mut app, typed(Some(0.125), None, None)).await;
    one_edit_one_undo(&mut app, typed(None, Some(90.0), None)).await;
    one_edit_one_undo(&mut app, typed(None, None, Some("u"))).await;
    one_edit_one_undo(&mut app, LowpolyCommand::ProjectUv(uv::project_uv::ProjectUv { kind: Some("z".into()), model_window_id: None })).await;
}

#[semio_framework_async_macros::async_test]
async fn a_transform_without_values_and_an_unknown_projection_are_refused() {
    let mut app = app_with_registry().await;
    assert!(!dispatch_refused(&mut app, typed(None, None, None)).await.is_empty());
    assert!(!dispatch_refused(&mut app, LowpolyCommand::ProjectUv(uv::project_uv::ProjectUv { kind: Some("torus".into()), model_window_id: None })).await.is_empty());
}

#[semio_framework_async_macros::async_test]
async fn a_box_drag_selects_and_a_move_drag_previews_then_commits_once() {
    let mut app = app_with_registry().await;
    dispatch(&mut app, LowpolyCommand::UnwrapActive(uv::unwrap_active::UnwrapActive {})).await;
    let object = object(&app);
    let config = LowpolyConfig::default();
    let selection = LowpolySelection::default();
    let sample = |utility: &str, down: bool, up: bool, point: [f32; 2]| UvPointer { window: "uv".into(), utility: utility.into(), down, up, points: vec![point], ..Default::default() };
    let start = uv::pointer(&sample("uvSelect", true, false, [-200.0, -200.0]), &object, &config, &Default::default(), &selection, "face", None).expect("press").drag.flatten().expect("an open box");
    let wide = uv::pointer(&sample("uvSelect", false, false, [200.0, 200.0]), &object, &config, &Default::default(), &selection, "face", Some(&start)).expect("move").drag.flatten().expect("an open box");
    let done = uv::pointer(&sample("uvSelect", false, true, [200.0, 200.0]), &object, &config, &Default::default(), &selection, "face", Some(&wide)).expect("release");
    assert_eq!(done.drag, Some(None));
    assert_eq!(done.emit.effects.len(), 1);
    assert!(done.emit.artifact_mutations.is_empty());

    let selected = LowpolySelection { mode: "face".into(), ids: vec![0], ..Default::default() };
    let mesh = semio_s_artifact_lowpoly_lowpoly_engine::cached_mesh(&object).expect("mesh");
    let corner = mesh.halfedge.face_halfedge_ids(semio_framework_3d::mesh::FaceId(0)).expect("face")[0];
    let centre = mesh.halfedge.uv_centre(&mesh.halfedge.face_halfedge_ids(semio_framework_3d::mesh::FaceId(0)).expect("face")).expect("centre");
    let world = [(centre[0] - 0.5) * 256.0, (0.5 - centre[1]) * 256.0];
    let press = uv::pointer(&sample("uvMove", true, false, world), &object, &config, &Default::default(), &selected, "face", None).expect("press").drag.flatten().expect("a drag");
    assert!(press.corners.contains(&corner));
    let preview = uv::pointer(&sample("uvMove", false, false, [world[0] + 16.0, world[1]]), &object, &config, &Default::default(), &selected, "face", Some(&press)).expect("move");
    assert!(preview.emit.artifact_mutations.is_empty());
    let held = preview.drag.flatten().expect("a drag");
    assert!(held.leaf.is_some());
    let release = uv::pointer(&sample("uvMove", false, true, [world[0] + 16.0, world[1]]), &object, &config, &Default::default(), &selected, "face", Some(&held)).expect("release");
    assert_eq!(release.drag, Some(None));
    assert_eq!(release.emit.artifact_mutations.len(), 1);
}

#[test]
fn drags_mean_translation_rotation_and_scale_about_the_pivot() {
    let pivot = [0.5, 0.5];
    let near = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).abs() < 1e-5 && (a[1] - b[1]).abs() < 1e-5;
    assert!(near(uv::dragged("uvMove", pivot, [0.1, 0.1], [0.2, 0.3], None, true).apply(pivot), [0.6, 0.7]));
    assert!(near(uv::dragged("uvRotate", pivot, [0.75, 0.5], [0.5, 0.75], None, true).apply([0.75, 0.5]), [0.5, 0.75]));
    assert!(near(uv::dragged("uvScale", pivot, [0.75, 0.5], [1.0, 0.5], None, true).apply([0.75, 0.75]), [1.0, 1.0]));
    assert!(near(uv::texture_point([-128.0, 128.0]), [0.0, 0.0]));
}

#[semio_framework_async_macros::async_test]
async fn clearing_seams_without_marks_is_refused() {
    let mut app = app_with_registry().await;
    assert!(!dispatch_refused(&mut app, LowpolyCommand::ClearSeam(uv::clear_seam::ClearSeam {})).await.is_empty());
}

/// 📊️ A second render of an unchanged, unmoved object reuses its seam segments.
#[semio_framework_async_macros::async_test]
async fn unchanged_seams_are_not_rebuilt() {
    let mut session = semio_s_artifact_lowpoly_lowpoly_engine::LowpolyDocument::new(semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot::default()).expect("session");
    session.add_primitive("box").expect("box");
    let mut object = session.snapshot().objects[0].clone();
    let first = uv::object_seams(&object).expect("mesh");
    assert!(std::rc::Rc::ptr_eq(&first, &uv::object_seams(&object).expect("mesh")));
    object.transform.position[0] += 1.0;
    assert!(!std::rc::Rc::ptr_eq(&first, &uv::object_seams(&object).expect("mesh")));
}
