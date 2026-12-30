//! 🧪️ A real mounted DIN evaluation replaces only the selected committed-window memo.
use super::*;
use crate::{create_din4108_app, windows};
use semio_plugin::{artifact_app_laws as laws, EditorApp, PluginApp, ViewModel, ViewWindowInstance};
use semio_s_plugin_norm_app_surface::StandardWindow;
use semio_s_plugin_norm_compliance::incremental_evaluation::{EvaluationSource, LiveRequest};

struct FirstReceiveGuard { source: EvaluationSource, window: String }

impl FirstReceiveGuard {
    fn register(source: EvaluationSource, window: &str) -> Self {
        register_first_receive(source, window);
        Self { source, window: window.to_owned() }
    }
}

impl Drop for FirstReceiveGuard {
    fn drop(&mut self) {
        take_first_receive(self.source, &self.window);
        take_evaluation_phases(self.source, &self.window);
        take_last_frontier(self.source, &self.window);
        take_last_reconcile(self.source, &self.window);
    }
}

async fn selected_evaluation_replaces_the_committed_window_memo(empty: bool) {
    let case: serde_json::Value = serde_json::from_str(include_str!("case.json")).unwrap();
    let window = case[if empty { "emptyWindow" } else { "window" }].as_str().unwrap();
    let selected = case["selected"].as_str().unwrap();
    let untouched = case["untouched"].as_str().unwrap();
    let kind = windows::standard::standard().window_id(StandardWindow::Checks);
    let owner = format!("window:{window}");
    let live = semio_s_artifact_norm_din4108_inferences::live::retire;
    live(&owner);
    let scope = laws::OriginalFixtureScope::admit();
    let mut scope = scope;
    let mut app = laws::new_app_with_registry::<EditorApp<Din4108PlayApp>>(
        || semio_plugin::App { definition: create_din4108_app(), examples: Vec::new() },
        semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()),
        semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT,
        &mut laws::fixture_identity(),
    ).await;
    let mut meta = laws::meta("local");
    ::semio_framework_async::poll::resolve_ready(app.bind_instance_id(meta.instance_id));
    let view = ViewModel {
        window_id: Some(window.into()),
        focused_window_id: Some(window.into()),
        window_instances: vec![ViewWindowInstance { id: window.into(), window_kind_id: kind.into() }],
        ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    };
    meta.view_state = Some(view.clone().into());
    let zone_count = app.snapshot().expect("initial committed snapshot").zones.len();
    assert_eq!(zone_count, case["initialZoneCount"].as_u64().unwrap() as usize);
    if empty {
        for index in (0..zone_count).rev() {
            let command = Din4108Command::RemoveItem(crate::commands::remove_item::RemoveItem { path: "zones".into(), index: index as u32 });
            laws::dispatch_original_fixture_command(&mut app, &command, &meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut laws::fixture_identity(), scope.cx()).await.expect("remove original zone");
            laws::settle_registered_typed_operation(&mut app, meta.instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut laws::fixture_identity(), scope.cx()).await.expect("zone removal settles");
        }
        assert!(app.snapshot().expect("committed empty-zone snapshot").zones.is_empty());
    }
    let source = EvaluationSource { app_instance_id: meta.instance_id, generation: app.stores.store.generation_now(), canonical_revision: app.stores.store.content_revision_now() };
    let body = windows::standard::standard().body_key(StandardWindow::Checks, false);
    for _ in 0..10_000 {
        laws::render_registered_fixture_app(&mut app, body, &view, scope.cx()).await.expect("committed checks paint");
        if semio_s_artifact_norm_din4108_inferences::live::settled(&owner)
            && semio_s_artifact_norm_din4108_inferences::live::test_memo(window, source, selected).is_some()
            && semio_s_artifact_norm_din4108_inferences::live::test_memo(window, source, untouched).is_some() { break; }
    }
    assert!(semio_s_artifact_norm_din4108_inferences::live::settled(&owner));
    let request = LiveRequest::painting(Some(window)).with_source(Some(source));
    let selected_revision = |owner, source, report: &semio_s_plugin_norm_compliance::CheckReport| semio_s_artifact_norm_din4108_inferences::live::selected_revision(&LiveRequest::painting(Some(owner)).with_source(Some(source)), report);
    let before_report = semio_s_artifact_norm_din4108_inferences::live::report(&app.snapshot().expect("committed snapshot"), &request);
    let witness = &case["selectedWitness"];
    assert_eq!(selected_revision(window, source, &before_report).is_some(), witness["before"].as_bool().unwrap());
    let before = semio_s_artifact_norm_din4108_inferences::live::test_memo(window, source, selected).expect("selected committed memo");
    let other = semio_s_artifact_norm_din4108_inferences::live::test_memo(window, source, untouched).expect("unrelated committed memo");
    if empty {
        assert_eq!(before.2.len(), 1);
        assert_eq!(before.2[0].id, case["emptyResultId"].as_str().unwrap());
    } else {
        assert!(before.2.is_empty());
    }
    let _diagnostic = FirstReceiveGuard::register(source, window);
    let command = Din4108Command::EvaluateUnits(semio_s_plugin_norm_app_surface::EvaluateUnitsArguments { units: Some(vec![selected.into()]), reason: case["reason"].as_str().unwrap().into() });
    laws::dispatch_original_fixture_command(&mut app, &command, &meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut laws::fixture_identity(), scope.cx()).await.expect("funded evaluation dispatch");
    laws::settle_registered_typed_operation(&mut app, meta.instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut laws::fixture_identity(), scope.cx()).await.unwrap_or_else(|error| panic!("funded evaluation: {error:?}; first receive flags={}; last frontier={:#x}; reconcile={:#x}; phases (phase, turns, progressing)={:?}", take_first_receive(source, window), take_last_frontier(source, window), take_last_reconcile(source, window), take_evaluation_phases(source, window)));
    if empty { assert_eq!(take_first_receive(source, window), 63, "first receive flags: seen=32, confirmed=1, pending=2, witness=4, one-call=8, admit=16"); }
    let after = semio_s_artifact_norm_din4108_inferences::live::test_memo(window, source, selected).expect("selected source remains bound");
    let other_after = semio_s_artifact_norm_din4108_inferences::live::test_memo(window, source, untouched).expect("unrelated source remains bound");
    assert_eq!(after.0, before.0 + case["revisionDelta"].as_u64().unwrap());
    assert_eq!((after.1, &after.2), (before.1, &before.2));
    assert_eq!((other_after.1, &other_after.2), (other.1, &other.2));
    laws::render_registered_fixture_app(&mut app, body, &view, scope.cx()).await.expect("checks paint after the funded result");
    let report = semio_s_artifact_norm_din4108_inferences::live::report(&app.snapshot().expect("same committed snapshot"), &request);
    assert_eq!(selected_revision(window, source, &report) == Some(after.0), witness["matching"].as_bool().unwrap());
    assert_eq!(selected_revision(window, source, &before_report).is_some(), witness["staleReport"].as_bool().unwrap());
    assert_eq!(selected_revision("other-checks-window", source, &report).is_some(), witness["foreignWindow"].as_bool().unwrap());
    let stale = EvaluationSource { canonical_revision: [0; 32], ..source };
    assert_eq!(selected_revision(window, stale, &report).is_some(), witness["staleSource"].as_bool().unwrap());
    assert_eq!(app.stores.store.generation_now(), source.generation);
    assert_eq!(app.stores.store.content_revision_now(), source.canonical_revision);
    let fallback = Din4108Command::EvaluateUnits(semio_s_plugin_norm_app_surface::EvaluateUnitsArguments { units: Some(vec!["fixture:unsupported".into()]), reason: case["reason"].as_str().unwrap().into() });
    laws::dispatch_original_fixture_command(&mut app, &fallback, &meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut laws::fixture_identity(), scope.cx()).await.expect("unsupported selection dispatch");
    laws::settle_registered_typed_operation(&mut app, meta.instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut laws::fixture_identity(), scope.cx()).await.expect("fallback settles");
    assert_eq!(semio_s_artifact_norm_din4108_inferences::live::test_memo(window, source, selected), Some(after));
    laws::close_registered_fixture_app(&mut app, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, scope.cx()).expect("paid fixture close");
    live(&owner);
}

#[semio_framework_async_macros::async_test]
async fn funded_selected_evaluation_replaces_the_committed_window_memo() {
    selected_evaluation_replaces_the_committed_window_memo(false).await;
}

#[semio_framework_async_macros::async_test]
async fn funded_selected_empty_zone_evaluation_replaces_the_committed_window_memo() {
    selected_evaluation_replaces_the_committed_window_memo(true).await;
}

#[test]
fn selected_request_routes_only_supported_window_and_unit() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("checkpoint-selection.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let units = case["units"].as_array().map(|values| values.iter().map(|value| value.as_str().unwrap().to_owned()).collect::<Vec<_>>());
        assert_eq!(selected_request(case["window"].as_bool().unwrap(), units.as_deref()), case["selected"].as_bool().unwrap(), "case={case}");
    }
    selected_evaluation_contract_covers_native_scope_work();
}

#[test]
fn a_request_is_refused_only_when_the_source_can_never_open_another_scope() {
    let law: serde_json::Value = serde_json::from_str(include_str!("request-work.json")).unwrap();
    assert_eq!(original_receiving_scope_headroom().2, law["scopeWork"].as_u64().unwrap());
    for case in law["cases"].as_array().unwrap() {
        let units = |key: &str| case[key].as_u64().unwrap();
        match armed_units(units("quoted"), units("free"), units("source")) {
            Ok(armed) => assert_eq!(Some(armed), case["units"].as_u64(), "{}", case["name"]),
            Err(error) => {
                assert!(case["units"].is_null(), "{}: {error:?}", case["name"]);
                assert_eq!(error.kind, ValueRefusalKind::WorkLimit, "{}", case["name"]);
            }
        }
    }
}

#[test]
fn selected_evaluation_contract_covers_native_scope_work() {
    use semio_framework_job::{OriginalNativeDecodeSource, OriginalNativeFrameSource, OriginalNativeReceivingOutcome, OriginalObservedReceivingPoll};
    use semio_s_plugin_norm_app_surface::NormRetainedEditor;
    let next = |base:u64,headroom:u64,placement:u64| { let need=base+2*(headroom+2*placement);let mut work=1;while work<need { work*=2; }work };
    let case:serde_json::Value=serde_json::from_str(include_str!("case.json")).unwrap();
    for row in case["contractSizing"].as_array().unwrap() {
        let placements=row["placements"].as_array().unwrap().iter().map(|value|value.as_u64().unwrap()).max().unwrap();
        assert_eq!(next(row["base"].as_u64().unwrap(),row["headroom"].as_u64().unwrap(),placements),row["expected"].as_u64().unwrap());
    }
    let placement=[OriginalNativeDecodeSource::typed_placement_work(),OriginalNativeFrameSource::typed_placement_work(),OriginalNativeReceivingOutcome::<OriginalObservedReceivingPoll>::typed_placement_work()].into_iter().map(Result::unwrap).max().unwrap();
    let base=semio_s_plugin_norm_app_surface::norm_bounded_contract().max_work_units_per_step;
    let headroom=semio_framework_job::original_receiving_scope_headroom().2;
    let actual=Din4108PlayApp::retained_command_contract().max_work_units_per_step;
    assert_eq!(actual,next(base,headroom,placement));
    assert!(actual>headroom+2*placement);
}

#[test]
fn first_receive_diagnostic_keeps_source_and_window_separate() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("first-receive.json")).unwrap();
    let source = EvaluationSource { app_instance_id: u32::MAX, generation: 1, canonical_revision: [7; 32] };
    for row in rows.as_array().unwrap() {
        let source = EvaluationSource { generation: row["generation"].as_u64().unwrap(), ..source };
        register_first_receive(source, row["window"].as_str().unwrap());
    }
    for row in rows.as_array().unwrap() {
        let source = EvaluationSource { generation: row["generation"].as_u64().unwrap(), ..source };
        for bits in row["values"].as_array().unwrap() { record_first_receive(source, row["window"].as_str().unwrap(), bits.as_u64().unwrap() as u8); }
        record_last_frontier(source, row["window"].as_str().unwrap(), row["expected"].as_u64().unwrap() + 1);
        record_last_reconcile(source, row["window"].as_str().unwrap(), row["expected"].as_u64().unwrap() + 2);
    }
    for row in rows.as_array().unwrap() {
        let source = EvaluationSource { generation: row["generation"].as_u64().unwrap(), ..source };
        assert_eq!(take_first_receive(source, row["window"].as_str().unwrap()), row["expected"].as_u64().unwrap() as u8);
        assert_eq!(take_last_frontier(source, row["window"].as_str().unwrap()), row["expected"].as_u64().unwrap() + 1);
        assert_eq!(take_last_reconcile(source, row["window"].as_str().unwrap()), row["expected"].as_u64().unwrap() + 2);
    }
}

#[path = "cancellation.rs"]
mod cancellation;

#[path = "deadline.rs"]
mod deadline;
