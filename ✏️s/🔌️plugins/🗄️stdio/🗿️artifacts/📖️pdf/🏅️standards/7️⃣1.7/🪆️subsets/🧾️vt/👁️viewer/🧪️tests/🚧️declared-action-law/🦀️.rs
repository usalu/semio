//! 🚧️ The declared-action law of this app.

use super::*;

/// 🚧️ No declared action of this viewer leads nowhere.
#[semio_framework_async_macros::async_test]
async fn every_declared_action_has_a_handler() {
    semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::ViewerApp<Pdf17VtViewer>>(create_pdf17_vt_viewer).await;
}
