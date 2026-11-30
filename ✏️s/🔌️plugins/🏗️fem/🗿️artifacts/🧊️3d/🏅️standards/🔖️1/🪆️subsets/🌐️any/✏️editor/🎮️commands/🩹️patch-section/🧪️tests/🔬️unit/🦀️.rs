use super::*;

/// 🤝️ Independently authored section properties remain independent during replay and inverse replay.
#[test]
fn concurrent_section_fields_preserve_both_authors_intent() {
    let base = Fem3dSnapshotValue { sections: vec![semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemSection { id: "target".into(), name: "Original".into(), area: 0.01, iy: 1e-6, iz: 1e-6, j: 1e-6 }], ..Default::default() };
    let persistent = Retiring::new(Fem3dSnapshot::from_reference(base.clone()).expect("persistent base"));
    let lower = |field: &str, value: &str| {
        let history = semio_plugin::HistoryView::empty();
        let doc = ArtifactView::new(&*persistent, &history);
        let config = NoConfig::default();
        handle(&PatchSection { id: "target".into(), field: field.into(), value: value.into() }, &doc, &ConfigView { snapshot: &config, window: None }).expect("field intent").artifact_mutations.remove(0)
    };
    let first = lower("name", "Edited Section");
    let second = lower("area", "0.02");
    for sequence in [[&first, &second], [&second, &first]] {
        let mut snapshot = base.clone();
        for mutation in sequence { semio_s_artifact_fem_3d_mutations::central_apply::apply_fem3d_mutation(&mut snapshot, mutation).expect("independent field replay"); }
        assert_eq!(snapshot.sections[0].name, "Edited Section");
        assert_eq!(snapshot.sections[0].area, 0.02);
        for inverse in protocol::ColdMutation::inverse(&first, &base).expect("field inverse").iter().rev() {
            semio_s_artifact_fem_3d_mutations::central_apply::apply_fem3d_mutation(&mut snapshot, inverse).expect("independent field inverse replay");
        }
        assert_eq!(snapshot.sections[0].name, base.sections[0].name);
        assert_eq!(snapshot.sections[0].area, 0.02);
    }
}
use crate::context::dispatch;
use crate::context::Retiring;
use crate::context::fem3d_demo_app;
use semio_s_artifact_fem_3d_editor::editor::fem3d::Fem3dCommand;
#[cfg(test)] use semio_plugin::component::ArtifactView;
#[cfg(test)] use semio_plugin::component::NoConfig;
#[cfg(test)] use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::{Fem3dSnapshot, Fem3dSnapshotValue};
#[cfg(test)] use semio_s_artifact_fem_3d_editor_commands::editor::fem3d::commands::patch_section::{handle, PatchSection};
#[cfg(test)] use semio_plugin::ConfigView;
#[cfg(test)] use semio_plugin::component::Emit;
#[cfg(test)] use semio_s_artifact_fem_3d_mutations::standards::v1::subsets::any::schema::mutations::Fem3dMutation;
#[cfg(test)] use semio_plugin::component::NoConfigMutation;
#[cfg(test)] use semio_framework::Fault;

fn emit(snapshot: &Fem3dSnapshot, payload: PatchSection) -> Result<Emit<Fem3dMutation, NoConfigMutation>, Fault> {
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(snapshot, &history);
    let config = NoConfig::default();
    handle(&payload, &doc, &ConfigView { snapshot: &config, window: None })
}

#[semio_framework_async_macros::async_test]
async fn patch_section_edits_one_property_on_the_live_demo_3d() {
    let mut app = fem3d_demo_app().await;
    dispatch(&mut app, Fem3dCommand::PatchSection(PatchSection { id: "hea200".into(), field: "j".into(), value: "0.0000012".into() })).await;
    let snapshot = app.snapshot().expect("snapshot");
    let section = snapshot.sections.iter().find(|section| section.id == "hea200").expect("hea200");
    assert_eq!((section.j, section.area), (0.0000012, 0.00538));
    assert!(emit(&snapshot, PatchSection { id: "hea200".into(), field: "iy".into(), value: "wide".into() }).is_err());
    assert!(emit(&snapshot, PatchSection { id: "hea200".into(), field: "width".into(), value: "1".into() }).is_err());
    assert!(emit(&snapshot, PatchSection { id: "ghost".into(), field: "area".into(), value: "1".into() }).is_err());
}

/// 🛡️ LAW: a section area of zero passes the command (it only parses the number) and the mounted commit refuses it on the diff's own `Fatal` message: typed refusal (`mutation.invariant`), no history row, no change to the document, EN and DE notices.
#[semio_framework_async_macros::async_test]
async fn a_section_patch_the_diff_guard_rejects_commits_nothing_3d() {
    let mut app = fem3d_demo_app().await;
    let id = app.snapshot().expect("snapshot").sections[0].id.as_str().to_string();
    let rows = |patch: semio_framework::kernel::HistoryPatch| patch.upserts.into_iter().map(|row| (row.seq, row.action_id, row.applied)).collect::<Vec<_>>();
    let history_before = rows(semio_plugin::PluginApp::history_snapshot(&mut app.0).await.expect("history"));
    let document_before = format!("{:?}", app.snapshot().expect("snapshot").sections);
    let outcome = crate::context::dispatch_outcome(&mut app, Fem3dCommand::PatchSection(PatchSection { id, field: "area".into(), value: "0".into() })).await;
    let rows_after = rows(semio_plugin::PluginApp::history_snapshot(&mut app.0).await.expect("history"));
    assert!(outcome.as_ref().is_err_and(|refusal| refusal.contains("mutation.invariant")), "typed refusal expected: {outcome:?}, history {history_before:?} -> {rows_after:?}, document {:?}", app.snapshot().expect("snapshot").sections);
    assert_eq!(rows(semio_plugin::PluginApp::history_snapshot(&mut app.0).await.expect("history")), history_before, "a refused commit leaves no history row");
    assert_eq!(format!("{:?}", app.snapshot().expect("snapshot").sections), document_before, "a refused commit leaves the document unchanged");
    let table = semio_framework::fault_notice_definitions(<semio_s_artifact_fem_3d_editor::editor::fem3d::Fem3dPlayApp as semio_plugin::ArtifactEditor>::fault_notices());
    assert!(semio_framework::validate_fault_notices(&table).is_empty());
    for (locale, expected) in [(semio_ui_locale::Locale::En, "Nothing was changed"), (semio_ui_locale::Locale::De, "Nichts wurde geändert")] {
        let shown = semio_framework::fault_notice_text(&table, "mutation.invariant", None, semio_ui_locale::Terminology::Native, locale).expect("notice");
        assert!(shown.contains(expected), "{locale:?}: {shown}");
    }
}
