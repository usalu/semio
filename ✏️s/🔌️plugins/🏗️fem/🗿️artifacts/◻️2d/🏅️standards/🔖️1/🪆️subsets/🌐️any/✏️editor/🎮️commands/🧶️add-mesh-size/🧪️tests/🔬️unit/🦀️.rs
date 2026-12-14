use crate::context::{dispatch, fem2d_app};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation};
use semio_s_artifact_fem_2d_editor::editor::fem2d::Fem2dCommand;
use semio_s_artifact_fem_2d_editor_commands::editor::fem2d::commands::add_mesh_size::{handle, AddMeshSize};
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::io::text::snapshot::default_fem2d_snapshot;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::{Fem2dSnapshot, Fem2dSnapshotRetiring};
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemMeshTarget;
use semio_s_artifact_fem_2d_mutations::standards::v1::subsets::any::schema::mutations::Fem2dMutation;

fn demo() -> Fem2dSnapshotRetiring {
    Fem2dSnapshotRetiring::new(default_fem2d_snapshot().expect("the bundled demo fixture parses"))
}

fn emit(snapshot: &Fem2dSnapshot, payload: AddMeshSize) -> Result<Emit<Fem2dMutation, NoConfigMutation>, Fault> {
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(snapshot, &history);
    let config = NoConfig::default();
    handle(&payload, &doc, &ConfigView { snapshot: &config, window: None })
}

fn code(result: Result<Emit<Fem2dMutation, NoConfigMutation>, Fault>) -> String {
    result.err().expect("the command refuses").code.as_str().to_string()
}

fn at(kind: &str, id: Option<&str>) -> AddMeshSize {
    AddMeshSize { target_kind: kind.into(), target_id: id.map(str::to_string), size: 0.1, ..Default::default() }
}

#[semio_framework_async_macros::async_test]
async fn add_mesh_size_adds_node_member_region_and_point_sizes_with_generated_ids_2d() {
    let mut app = fem2d_app();
    dispatch(&mut app, Fem2dCommand::AddMeshSize(at("node", Some("p8")))).await;
    dispatch(&mut app, Fem2dCommand::AddMeshSize(AddMeshSize { radius: Some(0.5), ..at("element", Some("e3")) })).await;
    dispatch(&mut app, Fem2dCommand::AddMeshSize(at("region", Some("r1")))).await;
    dispatch(&mut app, Fem2dCommand::AddMeshSize(AddMeshSize { id: Some("tip".into()), x: Some(1.0), y: Some(2.0), ..at("point", None) })).await;
    let mesh = app.snapshot().expect("snapshot").mesh.clone().expect("mesh settings are present");
    let rows: Vec<_> = mesh.sizes.iter().map(|size| (size.id.as_str(), size.target.as_ref().clone(), size.size, size.radius)).collect();
    assert_eq!(rows, vec![
        ("ms1", FemMeshTarget::Node { id: "p8".into() }, 0.1, None),
        ("ms2", FemMeshTarget::Element { id: "e3".into() }, 0.1, Some(0.5)),
        ("ms3", FemMeshTarget::Region { id: "r1".into() }, 0.1, None),
        ("tip", FemMeshTarget::Point { at: [1.0, 2.0] }, 0.1, None),
    ]);
}

#[test]
fn add_mesh_size_refuses_missing_targets_bad_kinds_incomplete_points_duplicates_and_bad_sizes() {
    let demo = demo();
    assert_eq!(code(emit(&demo, at("node", Some("nowhere")))), "fem2d.mesh-size.target-missing");
    assert_eq!(code(emit(&demo, at("element", Some("nowhere")))), "fem2d.mesh-size.target-missing");
    assert_eq!(code(emit(&demo, at("region", Some("nowhere")))), "fem2d.mesh-size.target-missing");
    assert_eq!(code(emit(&demo, at("node", None))), "fem2d.mesh-size.target-id");
    assert_eq!(code(emit(&demo, at("solid", Some("r1")))), "fem2d.mesh-size.target-kind");
    assert_eq!(code(emit(&demo, AddMeshSize { x: Some(1.0), ..at("point", None) })), "fem2d.mesh-size.point");
    assert_eq!(code(emit(&demo, AddMeshSize { size: 0.0, ..at("node", Some("p8")) })), "fem2d.mesh.invalid");
    assert_eq!(code(emit(&demo, AddMeshSize { radius: Some(-1.0), ..at("node", Some("p8")) })), "fem2d.mesh.invalid");
}

#[semio_framework_async_macros::async_test]
async fn add_mesh_size_refuses_a_repeated_id() {
    let mut app = fem2d_app();
    dispatch(&mut app, Fem2dCommand::AddMeshSize(AddMeshSize { id: Some("a".into()), ..at("node", Some("p8")) })).await;
    let snapshot = app.snapshot().expect("snapshot").clone();
    assert_eq!(code(emit(&snapshot, AddMeshSize { id: Some("a".into()), ..at("node", Some("n1")) })), "fem2d.mesh-size.duplicate");
}
