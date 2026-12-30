use crate::panels::inspection::*;
use semio_s_plugin_norm_compliance::NormHost;
use semio_s_artifact_norm_en1998_editor::En1998Family;
use semio_plugin::PanelGroup;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_ID;

#[semio_framework_async_macros::async_test]
async fn definition_binds_the_framework_inspection_tab_to_this_body_key() {
    assert_eq!(definition().body_key.as_deref(), Some(BODY_INSPECTION));
    assert_eq!(definition().id(), FRAMEWORK_PANEL_TAB_INSPECTION_ID);
    assert!(matches!(definition().group, PanelGroup::Details));
}

#[semio_framework_async_macros::async_test]
async fn an_absent_selected_check_id_reports_the_unavailable_selection() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut host = NormHost::<En1998Family>::live(semio_s_artifact_norm_en1998_model::En1998Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De), &live());
    host.evaluate();
    let first = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(render(&host, None, semio_ui_locale::Locale::En, None).expect("node assembly")))
    .expect("json");
    let absent = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(render(&host, Some("no.such.check"), semio_ui_locale::Locale::En, None).expect("node assembly")))
    .expect("json");
    if host.report().checks.is_empty() {
        assert_eq!(first, absent);
    } else {
        assert!(absent.contains("Selected check not available") && first != absent, "{absent}");
    }
}

/// 0️⃣ The open zone exemption offers its entry; once stated, the reason stands there, and saving an empty text opens the check again.
#[test]
fn an_open_zone_is_stated_and_withdrawn_where_its_check_is_shown() {
    use semio_framework_value::DslValue;
    use semio_s_artifact_norm_en1998_model::En1998Snapshot;
    use semio_s_artifact_norm_en1998_mutations::{apply_en1998_mutation, resolve_edit};
    use semio_s_plugin_norm_compliance::{CheckStatus, STATED_ZERO_FIELD};
    let document = En1998Snapshot { stated_zeros: None, ..En1998Snapshot::low_seismicity() };
    let (row, entry) = ("en1998.site.zone0", "site.sApR");
    let shown = |document: &En1998Snapshot| {
        let mut host = NormHost::<En1998Family>::live(document.clone(), &live());
        host.evaluate();
        let status = host.report().checks.iter().find(|check| check.id == row).expect("zone row").status;
        (status, stated_zero_fields(&host, Some(row)).into_iter().map(|field| (field.entry, field.reason)).collect::<Vec<_>>())
    };
    let written = |document: &En1998Snapshot, reason: &str| {
        let steps = resolve_edit(document, &semio_s_plugin_norm_app_surface::NormEdit::SetField { path: format!("{entry}{STATED_ZERO_FIELD}"), value: DslValue::String(reason.into()) }).expect("edit");
        steps.iter().fold(document.clone(), |document, step| apply_en1998_mutation(&document, step).expect("applied").0)
    };
    assert_eq!(shown(&document), (CheckStatus::UnverifiedBasis, vec![(entry.to_owned(), String::new())]));
    let stated = written(&document, "Seismic zone map");
    assert_eq!(shown(&stated), (CheckStatus::NotApplicable, vec![(entry.to_owned(), "Seismic zone map".to_owned())]));
    assert_eq!(written(&stated, ""), document);
}

/// 🪟️ The request of the window of the running test: its owner is the test thread, so tests running in parallel never share a retained evaluation.
fn live() -> semio_s_plugin_norm_compliance::LiveRequest {
    semio_s_plugin_norm_compliance::LiveRequest::of_thread(semio_s_plugin_norm_compliance::incremental_evaluation::CancelToken::never())
}
