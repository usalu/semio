use crate::context::{dispatch, fem2d_app};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation};
use semio_s_artifact_fem_2d_editor::editor::fem2d::Fem2dCommand;
use semio_s_artifact_fem_2d_editor_commands::editor::fem2d::commands::add_mesh_size::AddMeshSize;
use semio_s_artifact_fem_2d_editor_commands::editor::fem2d::commands::patch_mesh_size::{handle, PatchMeshSize};
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshot;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemMeshTarget;
use semio_s_artifact_fem_2d_mutations::standards::v1::subsets::any::schema::mutations::Fem2dMutation;

fn emit(snapshot: &Fem2dSnapshot, id: &str, field: &str, value: &str) -> Result<Emit<Fem2dMutation, NoConfigMutation>, Fault> {
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(snapshot, &history);
    let config = NoConfig::default();
    handle(&PatchMeshSize { id: id.into(), field: field.into(), value: value.into() }, &doc, &ConfigView { snapshot: &config, window: None })
}

fn code(result: Result<Emit<Fem2dMutation, NoConfigMutation>, Fault>) -> String {
    result.err().expect("the command refuses").code.as_str().to_string()
}

#[semio_framework_async_macros::async_test]
async fn patch_mesh_size_edits_size_radius_and_retargets_2d() {
    let mut app = fem2d_app();
    dispatch(&mut app, Fem2dCommand::AddMeshSize(AddMeshSize { id: Some("a".into()), target_kind: "node".into(), target_id: Some("p8".into()), size: 0.1, ..Default::default() })).await;
    dispatch(&mut app, Fem2dCommand::PatchMeshSize(PatchMeshSize { id: "a".into(), field: "size".into(), value: "0.05".into() })).await;
    dispatch(&mut app, Fem2dCommand::PatchMeshSize(PatchMeshSize { id: "a".into(), field: "radius".into(), value: "0.7".into() })).await;
    dispatch(&mut app, Fem2dCommand::PatchMeshSize(PatchMeshSize { id: "a".into(), field: "targetId".into(), value: "n1".into() })).await;
    let size = app.snapshot().expect("snapshot").mesh.clone().expect("mesh").sizes[0].clone();
    assert_eq!((size.size, size.radius, size.target.as_ref().clone()), (0.05, Some(0.7), FemMeshTarget::Node { id: "n1".into() }));
    dispatch(&mut app, Fem2dCommand::PatchMeshSize(PatchMeshSize { id: "a".into(), field: "radius".into(), value: "".into() })).await;
    dispatch(&mut app, Fem2dCommand::PatchMeshSize(PatchMeshSize { id: "a".into(), field: "targetKind".into(), value: "point".into() })).await;
    let size = app.snapshot().expect("snapshot").mesh.clone().expect("mesh").sizes[0].clone();
    assert_eq!(size.radius, None);
    assert_eq!(size.target.as_ref().clone(), FemMeshTarget::Node { id: "n1".into() }, "a point target needs coordinates, so the retarget was refused and the node target stays");
}

#[semio_framework_async_macros::async_test]
async fn patch_mesh_size_refuses_unknown_sizes_fields_values_and_targets_and_ignores_the_unchanged() {
    let mut app = fem2d_app();
    dispatch(&mut app, Fem2dCommand::AddMeshSize(AddMeshSize { id: Some("a".into()), target_kind: "node".into(), target_id: Some("p8".into()), size: 0.1, ..Default::default() })).await;
    let snapshot = app.snapshot().expect("snapshot").clone();
    assert_eq!(code(emit(&snapshot, "nowhere", "size", "1")), "fem2d.mesh-size.missing");
    assert_eq!(code(emit(&snapshot, "a", "colour", "1")), "fem2d.mesh-size.field");
    assert_eq!(code(emit(&snapshot, "a", "size", "fine")), "fem2d.mesh-size.value");
    assert_eq!(code(emit(&snapshot, "a", "size", "0")), "fem2d.mesh.invalid");
    assert_eq!(code(emit(&snapshot, "a", "targetId", "nowhere")), "fem2d.mesh-size.target-missing");
    assert!(emit(&snapshot, "a", "size", "0.1").unwrap().artifact_mutations.is_empty());
}
