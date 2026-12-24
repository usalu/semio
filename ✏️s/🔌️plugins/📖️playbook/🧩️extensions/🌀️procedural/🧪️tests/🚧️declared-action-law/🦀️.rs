//! 🚧️ The declared-action law of this app.

use super::*;

/// 🚧️ No declared action of this editor leads nowhere.
#[semio_framework_async_macros::async_test]
async fn every_declared_action_has_a_handler() {
    semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<ModuleApp>(|| semio_framework_async::poll::resolve_ready(create_module_app()).expect("module app").definition).await;
}
