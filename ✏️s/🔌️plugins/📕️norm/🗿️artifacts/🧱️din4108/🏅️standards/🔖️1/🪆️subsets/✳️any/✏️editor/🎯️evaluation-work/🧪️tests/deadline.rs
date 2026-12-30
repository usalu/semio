//! ⏰️ A deadline or cancellation just before an observed rule starts never leaves the evaluation waiting.
use super::*;
use semio_framework_job_receiving::testkit::{NativeConstructionRefusalScope, NativeWorkQuoteRefusal, NativeWorkQuoteRefusalScope};
use std::{cell::Cell, rc::Rc};

const ARM_POSTED: u64 = 1 << 15;
const OBSERVED: u64 = 1;
const ADMISSION_BORN: u64 = 1 << 17;
const ADMISSION_POSTED: u64 = 1 << 18;

async fn refused_start_ends(fixture: &str, index: usize) {
    refusal_ends(fixture, index, (ARM_POSTED | OBSERVED, ARM_POSTED), NativeWorkQuoteRefusalScope::arm).await;
}

async fn refusal_ends<S>(fixture: &str, index: usize, (mask, frontier): (u64, u64), arm: impl FnOnce(NativeWorkQuoteRefusal) -> S) {
    let fixture: serde_json::Value = serde_json::from_str(fixture).unwrap();
    let case = &fixture["cases"][index];
    let quotes = case["refusedQuotes"].as_u64().unwrap();
    let (window, selected) = (case["window"].as_str().unwrap().to_owned(), fixture["selected"].as_str().unwrap());
    let owner = format!("window:{window}");
    let live = semio_s_artifact_norm_din4108_inferences::live::retire;
    live(&owner);
    let mut scope = laws::OriginalFixtureScope::admit();
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let mut app = laws::new_app_with_registry::<EditorApp<Din4108PlayApp>>(|| semio_plugin::App { definition: create_din4108_app(), examples: Vec::new() }, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), policy, &mut laws::fixture_identity()).await;
    let mut meta = laws::meta("local");
    ::semio_framework_async::poll::resolve_ready(app.bind_instance_id(meta.instance_id));
    let kind = windows::standard::standard().window_id(StandardWindow::Checks);
    let view = ViewModel { window_id: Some(window.clone()), focused_window_id: Some(window.clone()), window_instances: vec![ViewWindowInstance { id: window.clone(), window_kind_id: kind.into() }], ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    meta.view_state = Some(view.clone().into());
    for index in (0..app.snapshot().expect("initial committed snapshot").zones.len()).rev() {
        let command = Din4108Command::RemoveItem(crate::commands::remove_item::RemoveItem { path: "zones".into(), index: index as u32 });
        laws::dispatch_original_fixture_command(&mut app, &command, &meta, policy, &mut laws::fixture_identity(), scope.cx()).await.expect("remove original zone");
        laws::settle_registered_typed_operation(&mut app, meta.instance_id, policy, &mut laws::fixture_identity(), scope.cx()).await.expect("zone removal settles");
    }
    assert!(app.snapshot().expect("committed empty-zone snapshot").zones.is_empty(), "only a document without zones has a row to receive");
    let source = EvaluationSource { app_instance_id: meta.instance_id, generation: app.stores.store.generation_now(), canonical_revision: app.stores.store.content_revision_now() };
    let body = windows::standard::standard().body_key(StandardWindow::Checks, false);
    let memo = || semio_s_artifact_norm_din4108_inferences::live::test_memo(&window, source, selected);
    for _ in 0..10_000 {
        laws::render_registered_fixture_app(&mut app, body, &view, scope.cx()).await.expect("checks paint");
        if semio_s_artifact_norm_din4108_inferences::live::settled(&owner) && memo().is_some() { break; }
    }
    let before = memo().expect("committed selected memo");
    let _diagnostic = FirstReceiveGuard::register(source, &window);
    let refused = Rc::new(Cell::new(0u64));
    let _refusal = arm({
        let (refused, window) = (refused.clone(), window.clone());
        Box::new(move || {
            let start = refused.get() < quotes && peek_last_frontier(source, &window) & mask == frontier;
            if start { refused.set(refused.get() + 1); }
            start
        })
    });
    let command = Din4108Command::EvaluateUnits(semio_s_plugin_norm_app_surface::EvaluateUnitsArguments { units: Some(vec![selected.into()]), reason: fixture["reason"].as_str().unwrap().into() });
    laws::dispatch_original_fixture_command(&mut app, &command, &meta, policy, &mut laws::fixture_identity(), scope.cx()).await.expect("funded evaluation dispatch");
    let maximum = fixture["maximumTurns"].as_u64().unwrap() as usize;
    let mut ended = None;
    for _ in 0..maximum {
        if refused.get() == quotes { break; }
        match laws::advance_registered_typed_operation_within(&mut app, meta.instance_id, policy, &mut laws::fixture_identity(), scope.cx(), 1).await {
            Ok((_, _, complete)) => assert!(!complete, "evaluation ended before its first observed rule"),
            Err(failure) if refused.get() == quotes => { ended = Some(failure); break; }
            Err(failure) => panic!("bounded evaluation turn: {failure:?}"),
        }
    }
    assert_eq!(refused.get(), quotes, "the evaluation reached the refused step");
    assert_eq!(peek_first_receive(source, &window) != 0, case["observedBeforeEnd"].as_bool().unwrap(), "the rule result exists exactly when the refusal came after it");
    if case["cancel"].as_bool().unwrap() {
        let operation = app.tools.operation_progress_snapshot().into_iter().find(|row| row.tool_id == "evaluateUnits" && row.window_id.as_deref() == Some(window.as_str())).expect("original operation mounted");
        let args = semio_framework_value::DslValue::Object(vec![("operationId".into(), semio_framework_value::DslValue::String(format!("{:016x}", operation.operation_id))), ("generation".into(), semio_framework_value::DslValue::String(format!("{:016x}", operation.generation)))]);
        let mut result = Some(app.tools.dispatch_operation_cancellation(Some(&args), &meta).await.expect("exact cancellation"));
        let mut active = None;
        assert!(laws::retire_fixture_owned(&mut result, &mut active, policy.close, scope.cx()).expect("cancel response retires"));
    }
    let settled = match ended {
        Some(failure) => Err(failure),
        None => laws::settle_registered_typed_operation(&mut app, meta.instance_id, policy, &mut laws::fixture_identity(), scope.cx()).await.map(|_| ()),
    };
    match (settled, case["faultCode"].as_str()) {
        (Err(failure), None) if case["faultText"].is_string() => {
            assert!(format!("{failure:?}").contains(case["faultText"].as_str().unwrap()), "{failure:?}");
            let mut failure = Some(failure);
            let mut active = None;
            assert!(laws::retire_fixture_owned(&mut failure, &mut active, policy.close, scope.cx()).expect("refusal retires"));
            laws::settle_registered_typed_operation(&mut app, meta.instance_id, policy, &mut laws::fixture_identity(), scope.cx()).await.expect("the owner closes after its refused construction");
        }
        (Ok(_), None) => assert!(!case["faultText"].is_string(), "the refused construction must end the evaluation"),
        (Err(failure), Some(code)) => {
            assert_eq!(failure.plain_refusal().unwrap_or_else(|| panic!("the refused start did not yield its fault: {failure:?}")).code.as_str(), code, "{failure:?}");
            let mut failure = Some(failure);
            let mut active = None;
            assert!(laws::retire_fixture_owned(&mut failure, &mut active, policy.close, scope.cx()).expect("fault retires"));
            laws::settle_registered_typed_operation(&mut app, meta.instance_id, policy, &mut laws::fixture_identity(), scope.cx()).await.expect("cancelled owner closes");
        }
        (Ok(_), Some(code)) => panic!("the refused start must end in {code}"),
        (Err(failure), None) => panic!("the refused start must be retried: {failure:?}; last frontier={:#x}; phases={:?}", take_last_frontier(source, &window), take_evaluation_phases(source, &window)),
    }
    assert_eq!(peek_declined_start(source, &window), case["declinedStart"].as_bool().unwrap(), "the retry stage released the refused start");
    let after = memo().expect("selected source remains bound");
    assert_eq!(after.0, before.0 + case["revisionDelta"].as_u64().unwrap());
    assert_eq!((after.1, &after.2), (before.1, &before.2));
    assert_eq!((app.stores.store.generation_now(), app.stores.store.content_revision_now()), (source.generation, source.canonical_revision));
    laws::close_registered_fixture_app(&mut app, policy, scope.cx()).expect("paid fixture closes");
    live(&owner);
}

#[semio_framework_async_macros::async_test]
async fn funded_evaluation_retries_a_rule_whose_deadline_passes_before_it_starts() {
    refused_start_ends(include_str!("deadline.json"), 0).await;
}

#[semio_framework_async_macros::async_test]
async fn funded_evaluation_cancelled_before_its_rule_starts_ends_in_the_recorded_fault() {
    refused_start_ends(include_str!("deadline.json"), 1).await;
}

#[semio_framework_async_macros::async_test]
async fn funded_evaluation_closes_after_its_local_admission_is_refused() {
    refusal_ends(include_str!("refused-construction.json"), 0, (ADMISSION_BORN | ADMISSION_POSTED, ADMISSION_BORN), NativeConstructionRefusalScope::arm).await;
}

#[semio_framework_async_macros::async_test]
async fn funded_evaluation_still_retries_after_seven_declined_starts() {
    refused_start_ends(include_str!("declined-turns.json"), 0).await;
}

#[semio_framework_async_macros::async_test]
async fn funded_evaluation_fails_at_the_eighth_declined_start_in_a_row() {
    refused_start_ends(include_str!("declined-turns.json"), 1).await;
}
