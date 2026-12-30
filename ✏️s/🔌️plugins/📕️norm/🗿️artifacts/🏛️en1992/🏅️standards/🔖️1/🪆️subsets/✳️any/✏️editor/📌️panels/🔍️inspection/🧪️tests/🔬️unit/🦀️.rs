use crate::panels::inspection::*;
use crate::unit_tests::context;
use semio_s_plugin_norm_compliance::NormHost;
use semio_s_artifact_norm_en1992_editor::En1992Family;
use semio_plugin::PanelGroup;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_ID;

#[semio_framework_async_macros::async_test]
async fn definition_binds_the_framework_inspection_tab_to_this_body_key() {
    assert_eq!(definition().body_key.as_deref(), Some(BODY_INSPECTION));
    assert_eq!(definition().id(), FRAMEWORK_PANEL_TAB_INSPECTION_ID);
    assert!(matches!(definition().group, PanelGroup::Details));
}

/// 👁️ An unknown selected check id renders the unavailable row instead of silently showing the first check.
#[semio_framework_async_macros::async_test]
async fn an_unknown_selected_check_id_renders_the_unavailable_row_not_the_first_check() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let host = NormHost::<En1992Family>::live(semio_s_artifact_norm_en1992_model::En1992Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De), &live());
    let project = |selected: Option<&str>| semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(render(&host, selected, semio_ui_locale::Locale::En, None).expect("node assembly"))).expect("json");
    assert_ne!(project(None), project(Some("no-such-check")));
}

/// 🩹️ The selected failing anchor interaction offers its joint remedy as an `applyRemedy` action in English and German.
#[semio_framework_async_macros::async_test]
async fn the_failing_anchor_interaction_offers_its_joint_remedy_in_both_languages() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let host = NormHost::<En1992Family>::live(semio_s_artifact_norm_en1992_model::En1992Snapshot::failing_under_reinforced(), &live());
    for (locale, wording) in [(semio_ui_locale::Locale::En, "written together with"), (semio_ui_locale::Locale::De, "gemeinsam mit")] {
        let shown = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(render(&host, Some("en1992-4.interaction.anc-1"), locale, Some(semio_s_artifact_norm_en1992_editor::CONTROLLER_ID)).expect("node assembly"))).expect("json");
        assert!(shown.contains("applyRemedy") && shown.contains(wording), "{wording}: {shown}");
        assert!(!shown.contains("written together with anchors[") && !shown.contains("gemeinsam mit anchors["), "the text names the fields, not their paths: {shown}");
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
