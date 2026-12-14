use crate::context::{dispatch, fem2d_app};
use semio_s_artifact_fem_2d_editor::editor::fem2d::Fem2dCommand;
use semio_s_artifact_fem_2d_editor_commands::editor::fem2d::commands::add_mesh_size::AddMeshSize;
use semio_s_artifact_fem_2d_editor_commands::editor::fem2d::commands::remove_mesh_size::{handle, RemoveMeshSize};
use semio_plugin::{ArtifactView, ConfigView, NoConfig};

#[semio_framework_async_macros::async_test]
async fn remove_mesh_size_drops_only_the_named_size_and_keeps_the_other_settings_2d() {
    let mut app = fem2d_app();
    for (id, node) in [("a", "p8"), ("b", "n1")] {
        dispatch(&mut app, Fem2dCommand::AddMeshSize(AddMeshSize { id: Some(id.into()), target_kind: "node".into(), target_id: Some(node.into()), size: 0.1, ..Default::default() })).await;
    }
    dispatch(&mut app, Fem2dCommand::RemoveMeshSize(RemoveMeshSize { id: "a".into() })).await;
    let mesh = app.snapshot().expect("snapshot").mesh.clone().expect("mesh");
    assert_eq!(mesh.sizes.iter().map(|size| size.id.as_str()).collect::<Vec<_>>(), vec!["b"]);
}

#[semio_framework_async_macros::async_test]
async fn remove_mesh_size_refuses_an_unknown_id_2d() {
    let mut app = fem2d_app();
    let snapshot = app.snapshot().expect("snapshot").clone();
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(&snapshot, &history);
    let config = NoConfig::default();
    let refusal = handle(&RemoveMeshSize { id: "nowhere".into() }, &doc, &ConfigView { snapshot: &config, window: None }).err().expect("refused");
    assert_eq!(refusal.code.as_str().to_string(), "fem2d.mesh-size.missing");
}
