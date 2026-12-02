
use super::*;
use semio_hub_space_foundation::S_PLAY_BODY_WORKFLOW;

#[semio_framework_async_macros::async_test]
async fn renders_workflow_scene() {
    let mut app = crate::unit_tests::context::app_with_registry().await;
    let json = crate::unit_tests::context::render_body(&mut app, S_PLAY_BODY_WORKFLOW).await;
    assert!(json.contains("node-graph"));
    crate::unit_tests::context::close_app(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn workflow_scene_uses_flow_engine_with_fixture() {
    let mut app = crate::unit_tests::context::app_with_registry().await;
    let json = crate::unit_tests::context::render_body(&mut app, S_PLAY_BODY_WORKFLOW).await;
    let scene = semio_plugin::artifact_app_laws::decode_fixture_scene::<semio_ui_scene::NodeGraphScene>(&json).expect("node-graph scene");
    assert!(scene.capabilities_json.as_deref().is_some_and(|capabilities| capabilities.contains(r#""engine":"flow""#)));
    assert!(scene.host_snapshot_json.as_deref().is_some_and(|snapshot| snapshot.contains(r#""schema":"flow.host_snapshot""#)));
    crate::unit_tests::context::close_app(&mut app);
}
