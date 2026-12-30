use crate::panels::inspection::*;
use semio_s_plugin_norm_compliance::NormHost;
use crate::En1990Family;

#[semio_framework_async_macros::async_test]
async fn inspection_renders_with_locale() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let host = NormHost::<En1990Family>::live(semio_s_artifact_norm_en1990_model::En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De), &live());
    let _node = render(&host, None, semio_ui_locale::Locale::En, None).expect("node assembly");
}

/// 🪟️ The request of the window of the running test: its owner is the test thread, so tests running in parallel never share a retained evaluation.
fn live() -> semio_s_plugin_norm_compliance::LiveRequest {
    semio_s_plugin_norm_compliance::LiveRequest::of_thread(semio_s_plugin_norm_compliance::incremental_evaluation::CancelToken::never())
}
