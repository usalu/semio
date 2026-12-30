use crate::panels::inspection::*;
use crate::unit_tests::context;
use semio_s_plugin_norm_compliance::NormHost;
use semio_s_artifact_norm_din18599_editor::DinV18599Family;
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
    let host = NormHost::<DinV18599Family>::live(semio_s_artifact_norm_din18599_model::Din18599Snapshot::default(), &live());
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

/// 0️⃣ The row of the zeros offers each open entry; once stated, the reason stands there, and saving an empty text opens the entry again.
#[test]
fn an_open_loss_is_stated_and_withdrawn_where_its_row_is_shown() {
    use semio_framework_value::DslValue;
    use semio_s_artifact_norm_din18599_model::Din18599Snapshot;
    use semio_s_artifact_norm_din18599_mutations::{mutation_bridge::apply_din18599_mutation, resolve_edit};
    use semio_s_plugin_norm_compliance::{CheckStatus, STATED_ZERO_FIELD};
    let (row, entry) = ("din18599.2.zero-entries", "dhw.storageLossKwhA");
    let mut document = semio_s_artifact_norm_din18599_model::subjects::compliant_detached_house();
    document.dhw.storage_loss_kwh_a = 0.0;
    let shown = |document: &Din18599Snapshot| {
        let host = NormHost::<DinV18599Family>::live(document.clone(), &live());
        let status = host.report().checks.iter().find(|check| check.id == row).expect("zero row").status;
        (status, stated_zero_fields(&host, Some(row)).into_iter().map(|field| (field.entry, field.reason)).collect::<Vec<_>>())
    };
    let written = |document: &Din18599Snapshot, reason: &str| {
        let steps = resolve_edit(document, &semio_s_plugin_norm_app_surface::NormEdit::SetField { path: format!("{entry}{STATED_ZERO_FIELD}"), value: DslValue::String(reason.into()) }).expect("edit");
        steps.iter().fold(document.clone(), |document, step| apply_din18599_mutation(&document, step).expect("applied").0)
    };
    assert_eq!(shown(&document), (CheckStatus::UnverifiedBasis, vec![(entry.to_owned(), String::new())]));
    let stated = written(&document, "Plan H-3");
    assert_eq!(shown(&stated), (CheckStatus::Info, vec![(entry.to_owned(), "Plan H-3".to_owned())]));
    assert_eq!(written(&stated, ""), document);
}

/// 🪟️ The request of the window of the running test: its owner is the test thread, so tests running in parallel never share a retained evaluation.
fn live() -> semio_s_plugin_norm_compliance::LiveRequest {
    semio_s_plugin_norm_compliance::LiveRequest::of_thread(semio_s_plugin_norm_compliance::incremental_evaluation::CancelToken::never())
}
