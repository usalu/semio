use crate::context::{dispatch, fem3d_demo_app};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation};
use semio_s_artifact_fem_3d_editor::editor::fem3d::Fem3dCommand;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::add_mesh_size::AddMeshSize;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::patch_mesh_size::{handle, PatchMeshSize};
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshot;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemMeshTarget;
use semio_s_artifact_fem_3d_mutations::standards::v1::subsets::any::schema::mutations::Fem3dMutation;

fn emit(snapshot: &Fem3dSnapshot, id: &str, field: &str, value: &str) -> Result<Emit<Fem3dMutation, NoConfigMutation>, Fault> {
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(snapshot, &history);
    let config = NoConfig::default();
    handle(&PatchMeshSize { id: id.into(), field: field.into(), value: value.into() }, &doc, &ConfigView { snapshot: &config, window: None })
}

fn code(result: Result<Emit<Fem3dMutation, NoConfigMutation>, Fault>) -> String {
    result.err().expect("the command refuses").code.as_str().to_string()
}

async fn with_node_size() -> crate::context::Fem3dApp {
    let mut app = fem3d_demo_app().await;
    dispatch(&mut app, Fem3dCommand::AddMeshSize(AddMeshSize { id: Some("a".into()), target_kind: "node".into(), target_id: Some("n00_g".into()), size: 0.1, ..Default::default() })).await;
    app
}

#[semio_framework_async_macros::async_test]
async fn patch_mesh_size_edits_size_radius_and_retargets_3d() {
    let mut app = with_node_size().await;
    dispatch(&mut app, Fem3dCommand::PatchMeshSize(PatchMeshSize { id: "a".into(), field: "size".into(), value: "0.05".into() })).await;
    dispatch(&mut app, Fem3dCommand::PatchMeshSize(PatchMeshSize { id: "a".into(), field: "radius".into(), value: "0.7".into() })).await;
    dispatch(&mut app, Fem3dCommand::PatchMeshSize(PatchMeshSize { id: "a".into(), field: "targetId".into(), value: "n20_g".into() })).await;
    let size = app.snapshot().expect("snapshot").mesh.clone().expect("mesh").sizes[0].clone();
    assert_eq!((size.size, size.radius, size.target.as_ref().clone()), (0.05, Some(0.7), FemMeshTarget::Node { id: "n20_g".into() }));
    dispatch(&mut app, Fem3dCommand::PatchMeshSize(PatchMeshSize { id: "a".into(), field: "radius".into(), value: "".into() })).await;
    let size = app.snapshot().expect("snapshot").mesh.clone().expect("mesh").sizes[0].clone();
    assert_eq!(size.radius, None);
}

#[semio_framework_async_macros::async_test]
async fn patch_mesh_size_turns_a_node_size_into_a_point_size_coordinate_by_coordinate_3d() {
    let mut app = with_node_size().await;
    dispatch(&mut app, Fem3dCommand::PatchMeshSize(PatchMeshSize { id: "a".into(), field: "targetKind".into(), value: "solid".into() })).await;
    assert_eq!(app.snapshot().expect("snapshot").mesh.clone().expect("mesh").sizes[0].target.as_ref().clone(), FemMeshTarget::Node { id: "n00_g".into() }, "a solid target needs a solid id, so the retarget was refused");
    dispatch(&mut app, Fem3dCommand::PatchMeshSize(PatchMeshSize { id: "a".into(), field: "targetKind".into(), value: "point".into() })).await;
    assert_eq!(app.snapshot().expect("snapshot").mesh.clone().expect("mesh").sizes[0].target.as_ref().clone(), FemMeshTarget::Node { id: "n00_g".into() }, "a point target needs coordinates, so the retarget was refused");
}

#[semio_framework_async_macros::async_test]
async fn patch_mesh_size_refuses_unknown_sizes_fields_values_and_targets_and_ignores_the_unchanged_3d() {
    let app = with_node_size().await;
    let snapshot = app.snapshot().expect("snapshot");
    assert_eq!(code(emit(snapshot, "nowhere", "size", "1")), "fem3d.mesh-size.missing");
    assert_eq!(code(emit(snapshot, "a", "colour", "1")), "fem3d.mesh-size.field");
    assert_eq!(code(emit(snapshot, "a", "size", "fine")), "fem3d.mesh-size.value");
    assert_eq!(code(emit(snapshot, "a", "size", "0")), "fem3d.mesh.invalid");
    assert_eq!(code(emit(snapshot, "a", "targetId", "nowhere")), "fem3d.mesh-size.target-missing");
    assert!(emit(snapshot, "a", "size", "0.1").unwrap().artifact_mutations.is_empty());
}
