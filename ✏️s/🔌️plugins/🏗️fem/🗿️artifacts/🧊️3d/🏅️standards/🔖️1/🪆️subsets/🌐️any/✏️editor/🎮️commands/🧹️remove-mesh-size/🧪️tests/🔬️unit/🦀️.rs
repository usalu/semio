use crate::context::{dispatch, fem3d_demo_app};
use semio_s_artifact_fem_3d_editor::editor::fem3d::Fem3dCommand;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::add_mesh_size::AddMeshSize;
use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::remove_mesh_size::{handle, RemoveMeshSize};
use semio_plugin::{ArtifactView, ConfigView, NoConfig};

#[semio_framework_async_macros::async_test]
async fn remove_mesh_size_drops_only_the_named_size_and_keeps_the_other_settings_3d() {
    let mut app = fem3d_demo_app().await;
    for (id, node) in [("a", "n00_g"), ("b", "n20_g")] {
        dispatch(&mut app, Fem3dCommand::AddMeshSize(AddMeshSize { id: Some(id.into()), target_kind: "node".into(), target_id: Some(node.into()), size: 0.1, ..Default::default() })).await;
    }
    dispatch(&mut app, Fem3dCommand::RemoveMeshSize(RemoveMeshSize { id: "a".into() })).await;
    let mesh = app.snapshot().expect("snapshot").mesh.clone().expect("mesh");
    assert_eq!(mesh.sizes.iter().map(|size| size.id.as_str()).collect::<Vec<_>>(), vec!["b"]);
}

#[semio_framework_async_macros::async_test]
async fn remove_mesh_size_refuses_an_unknown_id_3d() {
    let app = fem3d_demo_app().await;
    let snapshot = app.snapshot().expect("snapshot");
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(snapshot, &history);
    let config = NoConfig::default();
    let refusal = handle(&RemoveMeshSize { id: "nowhere".into() }, &doc, &ConfigView { snapshot: &config, window: None }).err().expect("refused");
    assert_eq!(refusal.code.as_str().to_string(), "fem3d.mesh-size.missing");
}
