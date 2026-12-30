use crate::panels::inspection::*;
use crate::unit_tests::context;
use semio_s_plugin_norm_compliance::NormHost;
use semio_s_artifact_norm_en1995_editor::En1995Family;
use semio_plugin::PanelGroup;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_ID;

#[semio_framework_async_macros::async_test]
async fn definition_binds_the_framework_inspection_tab_to_this_body_key() {
    assert_eq!(definition().body_key.as_deref(), Some(BODY_INSPECTION));
    assert_eq!(definition().id(), FRAMEWORK_PANEL_TAB_INSPECTION_ID);
    assert!(matches!(definition().group, PanelGroup::Details));
}

/// 👁️ The config-driven pointer: an id the report does not hold reports the unavailable selection instead of silently showing the first check; no selection shows the first check.
#[semio_framework_async_macros::async_test]
async fn an_absent_selected_check_id_reports_the_unavailable_selection() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut host = NormHost::<En1995Family>::live(semio_s_artifact_norm_en1995_model::En1995Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De), &live());
    host.evaluate();
    let first = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(render(&host, None, semio_ui_locale::Locale::En, None).expect("node assembly"))).expect("json");
    let absent = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(render(&host, Some("no.such.check"), semio_ui_locale::Locale::En, None).expect("node assembly"))).expect("json");
    if host.report().checks.is_empty() {
        assert_eq!(first, absent);
    } else {
        assert!(absent.contains("Selected check not available") && first != absent, "{absent}");
    }
}

#[semio_framework_async_macros::async_test]
async fn renders_a_single_check() {
    let mut app = context::app_with_registry().await;
    assert!(!context::render(&mut app, BODY_INSPECTION).await.contains("Unknown body"));
    context::close(&mut app);
}

/// 🪟️ The request of the window of the running test: its owner is the test thread, so tests running in parallel never share a retained evaluation.
fn live() -> semio_s_plugin_norm_compliance::LiveRequest {
    semio_s_plugin_norm_compliance::LiveRequest::of_thread(semio_s_plugin_norm_compliance::incremental_evaluation::CancelToken::never())
}
