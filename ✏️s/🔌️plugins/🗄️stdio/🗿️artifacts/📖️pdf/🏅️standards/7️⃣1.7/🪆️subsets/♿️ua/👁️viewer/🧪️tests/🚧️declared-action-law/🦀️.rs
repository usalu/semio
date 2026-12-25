//! 🚧️ The declared-action law of this app.

/// 🚧️ No declared action of this viewer leads nowhere.
#[semio_framework_async_macros::async_test]
async fn every_declared_action_has_a_handler() {
    semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::ViewerApp<super::Pdf17UaViewer>>(super::create_pdf17_ua_viewer).await;
}
