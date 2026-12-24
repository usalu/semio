use super::*;

/// 🚧️ No declared action of the layout editor leads nowhere.
#[semio_framework_async_macros::async_test]
async fn every_declared_action_has_a_handler() {
    semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::EditorApp<LayoutPlayApp>>(crate::create_layout_app).await;
}
