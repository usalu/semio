use crate::panels::inspection::*;
use crate::En1991Family;
use semio_s_plugin_norm_compliance::NormHost;

#[semio_framework_async_macros::async_test]
async fn an_absent_selected_check_id_reports_the_unavailable_selection() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let host = NormHost::<En1991Family>::live(semio_s_artifact_norm_en1991_model::En1991Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De), &live());
    let first = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(render(&host, None, semio_ui_locale::Locale::En, None).expect("node assembly"))).expect("json");
    let absent = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(render(&host, Some("no.such.check"), semio_ui_locale::Locale::En, None).expect("node assembly"))).expect("json");
    if host.report().checks.is_empty() {
        assert_eq!(first, absent);
    } else {
        assert!(absent.contains("Selected check not available") && first != absent, "{absent}");
    }
}

/// 🪟️ The request of the window of the running test: its owner is the test thread, so tests running in parallel never share a retained evaluation.
fn live() -> semio_s_plugin_norm_compliance::LiveRequest {
    semio_s_plugin_norm_compliance::LiveRequest::of_thread(semio_s_plugin_norm_compliance::incremental_evaluation::CancelToken::never())
}
