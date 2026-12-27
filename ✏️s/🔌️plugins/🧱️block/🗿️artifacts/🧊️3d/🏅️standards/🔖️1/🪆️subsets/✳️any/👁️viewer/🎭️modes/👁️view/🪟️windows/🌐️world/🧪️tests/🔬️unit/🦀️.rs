
use crate::modes::view::windows::world::*;

#[semio_framework_async_macros::async_test]
async fn definition_declares_the_shared_mesh_window_kind() {
    let def = definition();
    assert_eq!(def.id, "framework.window.mesh");
    assert_eq!(def.body_key, "framework.window.mesh");
}

#[semio_framework_async_macros::async_test]
async fn render_produces_a_scene_node_for_the_empty_document() {
    let document = semio_s_artifact_block_3d_schema::empty_block3d_snapshot();
    let node = render(&document, semio_ui_locale::Locale::En).expect("the empty document must still assemble a scene surface");
    assert!(matches!(node.component, semio_plugin::Component::Surface(_)));
}

/// 🎯️ A viewer declares no camera action at all (`Block3dViewCommand::Noop`) and boots on the
/// curated example, so an authored `camera3d` that misses the representation mesh would leave this
/// surface permanently empty with no way for the reader to recover it — it stages the same one-shot
/// fit as the editor's world window (ticket 26/09/19 play-grid visual audit, class 1).
#[semio_framework_async_macros::async_test]
async fn render_stages_a_one_shot_fit_for_the_booted_example() {
    let document = semio_s_artifact_block_3d_io::text::snapshot::block3d_boot_snapshot();
    assert!(!document.representations.is_empty(), "the booted example must carry the representation whose mesh this window frames");
    let node = render(&document, semio_ui_locale::Locale::En).expect("the booted example assembles its world surface");
    let scene: World3dScene = semio_plugin::artifact_app_laws::built_surface_scene(&node).expect("the world surface decodes as a 3d scene");
    let fit = scene.fit_json.as_deref().expect("the viewer's world window must publish a fit lane");
    assert!(fit.contains("\"enabled\":true"), "the fit lane must be enabled, else the authored camera is the only framing: {fit}");
    assert!(fit.contains(&format!("\"revision\":{}", semio_s_artifact_block_3d_model::block3d_world_fit_revision(&document))), "the lane must carry this document's own identity revision: {fit}");
}

#[semio_framework_async_macros::async_test]
async fn viewer_mesh_ids_match_shared_document_mapping() {
    let mut document = semio_s_artifact_block_3d_io::text::snapshot::block3d_boot_snapshot();
    document.representations.truncate(1);
    let mut second = document.representations[0].clone();
    document.representations[0].mesh_url = Some("/first/shared.glb".into());
    second.mesh_url = Some("/other/shared.glb".into());
    document.representations.push(second.clone());
    document.representations.push(second);
    let meshes: serde_json::Value = serde_json::from_str(&meshes_json(&document)).unwrap();
    let instances: serde_json::Value = serde_json::from_str(&instances_json(&document)).unwrap();
    let ids = semio_s_artifact_block_3d_model::block3d_mesh_ids(&document);
    assert_eq!(meshes.as_array().unwrap().len(), 2);
    for (instance, id) in instances.as_array().unwrap().iter().zip(ids) { assert_eq!(instance["meshId"].as_str(), id.as_deref()); }
}
