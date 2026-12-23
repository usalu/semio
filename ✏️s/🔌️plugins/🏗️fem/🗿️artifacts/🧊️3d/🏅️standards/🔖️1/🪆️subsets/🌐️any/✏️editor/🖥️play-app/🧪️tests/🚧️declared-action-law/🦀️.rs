//! 🚧️ The declared-action law of this app.

/// 🚧️ No declared action of this editor leads nowhere.
#[semio_framework_async_macros::async_test]
async fn every_declared_action_has_a_handler() {
    semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::EditorApp<super::Fem3dPlayApp>>(crate::editor::fem3d::create_fem3d_app).await;
}
