use semio_s_artifact_remodel_remodeling_modes::editor::remodeling::modes::model::windows::model::*;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::default_remodeling_scene;
use crate::editor::remodeling::unit_tests::context::{app, render as render_body};
use semio_s_artifact_remodel_remodeling_modes::editor::remodeling::modes::model::windows::model::config::RemodelingModelWindowConfig;

fn scene(config: &RemodelingModelWindowConfig) -> semio_plugin::World3dScene {
    let node = render(&default_remodeling_scene(), config, semio_plugin::Locale::En).expect("model surface");
    semio_plugin::artifact_app_laws::built_surface_scene(&node).expect("model scene")
}

#[semio_framework_async_macros::async_test]
async fn default_scene_seeds_the_world3d_mesh_json() {
    let scene = scene(&RemodelingModelWindowConfig::default());
    assert!(scene.meshes_json.contains("remodeling-result"));
    assert!(scene.instances_json.contains("remodeling-result"));
}

#[semio_framework_async_macros::async_test]
async fn hiding_the_mesh_layer_drops_the_instance() {
    let mut config = RemodelingModelWindowConfig::default();
    config.layers.mesh = false;
    assert_eq!(scene(&config).instances_json, "[]");
}

#[semio_framework_async_macros::async_test]
async fn renders_a_world_3d_surface() {
    let mut app = app().await;
    assert!(render_body(&mut app, REMODELING_PLAY_BODY_MAIN).await.contains("world-3d"));
}
