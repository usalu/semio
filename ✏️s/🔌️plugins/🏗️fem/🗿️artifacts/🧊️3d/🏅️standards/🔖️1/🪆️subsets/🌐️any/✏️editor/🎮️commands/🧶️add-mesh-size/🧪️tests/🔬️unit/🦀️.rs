use crate::context::{dispatch, fem3d_demo_app};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation};
use semio_s_artifact_fem_3d_editor::editor::fem3d::Fem3dCommand;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::add_mesh_size::{handle, AddMeshSize};
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshot;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemMeshTarget;
use semio_s_artifact_fem_3d_mutations::standards::v1::subsets::any::schema::mutations::Fem3dMutation;

fn emit(snapshot: &Fem3dSnapshot, payload: AddMeshSize) -> Result<Emit<Fem3dMutation, NoConfigMutation>, Fault> {
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(snapshot, &history);
    let config = NoConfig::default();
    handle(&payload, &doc, &ConfigView { snapshot: &config, window: None })
}

fn code(result: Result<Emit<Fem3dMutation, NoConfigMutation>, Fault>) -> String {
    result.err().expect("the command refuses").code.as_str().to_string()
}

fn at(kind: &str, id: Option<&str>) -> AddMeshSize {
    AddMeshSize { target_kind: kind.into(), target_id: id.map(str::to_string), size: 0.1, ..Default::default() }
}

#[semio_framework_async_macros::async_test]
async fn add_mesh_size_adds_node_member_solid_and_point_sizes_with_generated_ids_3d() {
    let mut app = fem3d_demo_app().await;
    dispatch(&mut app, Fem3dCommand::AddMeshSize(at("node", Some("n00_g")))).await;
    dispatch(&mut app, Fem3dCommand::AddMeshSize(AddMeshSize { radius: Some(0.5), ..at("element", Some("e1")) })).await;
    dispatch(&mut app, Fem3dCommand::AddMeshSize(at("solid", Some("sol1")))).await;
    dispatch(&mut app, Fem3dCommand::AddMeshSize(AddMeshSize { id: Some("tip".into()), x: Some(1.0), y: Some(2.0), z: Some(3.0), ..at("point", None) })).await;
    let mesh = app.snapshot().expect("snapshot").mesh.clone().expect("mesh settings are present");
    let rows: Vec<_> = mesh.sizes.iter().map(|size| (size.id.as_str(), size.target.as_ref().clone(), size.size, size.radius)).collect();
    assert_eq!(rows, vec![
        ("ms1", FemMeshTarget::Node { id: "n00_g".into() }, 0.1, None),
        ("ms2", FemMeshTarget::Element { id: "e1".into() }, 0.1, Some(0.5)),
        ("ms3", FemMeshTarget::Solid { id: "sol1".into() }, 0.1, None),
        ("tip", FemMeshTarget::Point { at: [1.0, 2.0, 3.0] }, 0.1, None),
    ]);
}

#[semio_framework_async_macros::async_test]
async fn add_mesh_size_refuses_missing_targets_bad_kinds_incomplete_points_duplicates_and_bad_sizes_3d() {
    let app = fem3d_demo_app().await;
    let snapshot = app.snapshot().expect("snapshot");
    assert_eq!(code(emit(snapshot, at("node", Some("nowhere")))), "fem3d.mesh-size.target-missing");
    assert_eq!(code(emit(snapshot, at("element", Some("nowhere")))), "fem3d.mesh-size.target-missing");
    assert_eq!(code(emit(snapshot, at("solid", Some("nowhere")))), "fem3d.mesh-size.target-missing");
    assert_eq!(code(emit(snapshot, at("node", None))), "fem3d.mesh-size.target-id");
    assert_eq!(code(emit(snapshot, at("region", Some("sol1")))), "fem3d.mesh-size.target-kind");
    assert_eq!(code(emit(snapshot, AddMeshSize { x: Some(1.0), y: Some(2.0), ..at("point", None) })), "fem3d.mesh-size.point");
    assert_eq!(code(emit(snapshot, AddMeshSize { size: 0.0, ..at("node", Some("n00_g")) })), "fem3d.mesh.invalid");
    assert_eq!(code(emit(snapshot, AddMeshSize { radius: Some(-1.0), ..at("node", Some("n00_g")) })), "fem3d.mesh.invalid");
}

#[semio_framework_async_macros::async_test]
async fn add_mesh_size_refuses_a_repeated_id_3d() {
    let mut app = fem3d_demo_app().await;
    dispatch(&mut app, Fem3dCommand::AddMeshSize(AddMeshSize { id: Some("a".into()), ..at("node", Some("n00_g")) })).await;
    let snapshot = app.snapshot().expect("snapshot");
    assert_eq!(code(emit(snapshot, AddMeshSize { id: Some("a".into()), ..at("node", Some("n20_g")) })), "fem3d.mesh-size.duplicate");
}
