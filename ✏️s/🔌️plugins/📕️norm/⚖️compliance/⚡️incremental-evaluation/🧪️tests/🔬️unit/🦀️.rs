//! 🧪️ Incremental evaluation tests: unit behaviour and the law "incremental evaluation equals full evaluation on random mutation sequences".

use semio_s_plugin_norm_compliance::incremental_evaluation::*;
use semio_s_plugin_norm_compliance::{CheckReport, CheckResult, Owners};
use semio_framework_value::{DslValue, FromValue, Number, ToValue};
use std::collections::{HashMap, HashSet, VecDeque};
use std::future::Future;
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::task::{Context, Poll};
use crate::{AnnexChoice, ClauseId, LocalizedCopy, Quantity, SubjectRef};
use std::sync::atomic::AtomicUsize;

#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue)]
pub(crate) struct Section {
    pub id: String,
    pub capacity: f64,
    pub note: String,
}

#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue)]
pub(crate) struct Member {
    pub id: String,
    pub section: String,
    pub load: f64,
}

#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue)]
pub(crate) struct Doc {
    pub gamma: f64,
    pub label: String,
    pub sections: Vec<Section>,
    pub members: Vec<Member>,
}

pub(crate) static RUNS: AtomicUsize = AtomicUsize::new(0);

pub(crate) fn result(id: &str, demand: f64, capacity: f64) -> CheckResult {
    CheckResult::assess(id, "mock", ClauseId::new("EN 0", "1", "1"), SubjectRef::new(id, id, LocalizedCopy::new(id, id)), LocalizedCopy::new("Capacity", "Tragfähigkeit"))
        .utilization(Quantity::force_kn(demand), Quantity::force_kn(capacity))
        .annex(AnnexChoice::De)
        .build()
}

pub(crate) struct Mock;

impl UnitSource for Mock {
    type Document = Doc;

    fn units(document: &Doc) -> Vec<CheckUnit<Doc>> {
        let mut units = vec![CheckUnit::new(UnitId::new("global", "label"), vec![], ReadSet::new(["gamma"]), CostTier::T0, |doc: &Doc| vec![result("global", doc.gamma, 4.0)])];
        for (index, member) in document.members.iter().enumerate() {
            let id = member.id.clone();
            let section_index = document.sections.iter().position(|section| section.id == member.section);
            let mut reads = ReadSet::new([format!("members.{index}"), "gamma".to_owned(), "sections.*.id".to_owned()]);
            if let Some(section_index) = section_index {
                reads = reads.with(format!("sections.{section_index}.capacity"));
            }
            let tier = if index % 3 == 0 { CostTier::T2 } else { CostTier::T1 };
            units.push(CheckUnit::streaming(
                UnitId::new("member", &id),
                vec![EntityRef::new("members", &id)],
                reads,
                tier,
                move |doc: &Doc, progress, _| {
                    RUNS.fetch_add(1, Ordering::SeqCst);
                    progress.report(0.5);
                    let member = doc.members.iter().find(|m| m.id == id).expect("member");
                    let capacity = doc.sections.iter().find(|s| s.id == member.section).map_or(0.0, |s| s.capacity);
                    vec![result(&id, member.load * doc.gamma, capacity)]
                },
            ));
        }
        units
    }

    fn references(document: &Doc) -> Vec<EntityEdge> {
        document.members.iter().map(|m| EntityEdge { from: EntityRef::new("members", &m.id), to: EntityRef::new("sections", &m.section) }).collect()
    }
}

pub(crate) fn base() -> Doc {
    Doc {
        gamma: 1.35,
        label: "frame".into(),
        sections: (0..4).map(|i| Section { id: format!("s{i}"), capacity: 100.0 + i as f64, note: String::new() }).collect(),
        members: (0..12).map(|i| Member { id: format!("m{i}"), section: format!("s{}", i % 4), load: 10.0 + i as f64 }).collect(),
    }
}

semio_s_plugin_norm_compliance::live_report!(mod committed_paint(Doc) = Mock);

#[test]
fn explicit_selection_reruns_exact_units_in_stable_order_and_rejects_unknown() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("explicit-selection.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let mut session = EvaluationSession::<Mock>::open(base());
        let initial = session.plan(&ChangedSet::all(), &[], session.token());
        assert_eq!(session.run(&initial, &mut |_| {}), RunOutcome::Completed);
        let before = session.shared_report();
        let selected = row["units"].as_array().map(|ids| ids.iter().map(|id| id.as_str().unwrap().to_string()).collect::<Vec<_>>());
        let mut done = Vec::new();
        let token = session.token();
        let actual = session.run_selected(selected.as_deref(), &token, &mut |event| if let SessionEvent::Done(unit) = event { assert!(unit.rerun); done.push(unit.id.0); });
        assert_eq!(actual.is_ok(), row["accepted"].as_bool().unwrap());
        assert_eq!(serde_json::to_value(done).unwrap(), row["expected"]);
        assert_eq!(*session.report(), *before);
        assert!(session.is_settled());
    }
}

#[test]
fn cancelled_explicit_selection_keeps_unfinished_selected_units_stale() {
    let mut session = EvaluationSession::<Mock>::open(base());
    let initial = session.plan(&ChangedSet::all(), &[], session.token());
    assert_eq!(session.run(&initial, &mut |_| {}), RunOutcome::Completed);
    let selected = vec!["member:m1".to_string(), "member:m3".to_string()];
    let handle = session.cancel_handle(); let token = handle.token();
    let outcome = session.run_selected(Some(&selected), &token, &mut |event| if matches!(event, SessionEvent::Done(_)) { handle.cancel(); }).unwrap();
    assert_eq!(outcome, RunOutcome::Cancelled);
    assert!(!session.is_stale(&UnitId::new("member", "m1")));
    assert!(session.is_stale(&UnitId::new("member", "m3")));
    assert!(session.progress().cancelled);
}

#[test]
fn explicit_selection_preserves_unselected_staleness_and_precancelled_state() {
    let mut session = EvaluationSession::<Mock>::open(base());
    let initial = session.plan(&ChangedSet::all(), &[], session.token());
    assert_eq!(session.run(&initial, &mut |_| {}), RunOutcome::Completed);
    let mut edited = base(); edited.gamma += 0.1;
    session.update(edited, &ChangedSet::at(["gamma"], vec![]), &[]);
    let selected = vec!["global:label".to_string()]; let token = session.token();
    assert_eq!(session.run_selected(Some(&selected), &token, &mut |_| {}).unwrap(), RunOutcome::Completed);
    assert!(!session.is_stale(&UnitId::new("global", "label")));
    assert!(session.is_stale(&UnitId::new("member", "m1")));
    let handle = session.cancel_handle(); let token = handle.token(); handle.cancel();
    assert_eq!(session.run_selected(Some(&selected), &token, &mut |_| {}).unwrap(), RunOutcome::Cancelled);
    assert!(!session.is_stale(&UnitId::new("global", "label")));
    assert!(session.is_stale(&UnitId::new("member", "m1")));
}

#[test]
fn selection_cursor_rejects_late_generations_and_stays_cancelled() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("selection-generation.json")).unwrap();
    let units = Mock::units(&base());
    for row in rows.as_array().unwrap() {
        let selected = row["selected"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_string()).collect::<Vec<_>>();
        let mut cursor = SelectedGeneration::new(&units, Some(&selected), row["generation"].as_u64().unwrap()).unwrap();
        for step in row["steps"].as_array().unwrap() {
            let actual = match cursor.next(&units, step["generation"].as_u64().unwrap(), step["cancel"].as_bool().unwrap()) {
                SelectionAdvance::Unit(index) => units[index].id.0.as_str(), SelectionAdvance::Finished => "finished", SelectionAdvance::Superseded => "superseded", SelectionAdvance::Cancelled => "cancelled",
            };
            assert_eq!(actual, step["result"].as_str().unwrap());
        }
    }
}

#[test]
fn shared_selected_session_rejects_old_steps_and_rechecks_source_authority() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("selected-session.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let document = base(); let shared = SharedEvaluation::<Mock>::new(document.clone());
        shared.report_for(&document, &CancelToken::never());
        let selected = vec!["member:m1".to_string(), "member:m3".to_string()];
        if row["intervening"] == "owner-pre-cancel" {
            let owner = shared.cancel_handle();
            let caller = owner.token();
            let revision = shared.revision();
            owner.cancel();
            let mut run = shared.admit_selected(&document, Some(&selected), &caller, &|| true).unwrap();
            let outcome = run.step(&|| true, &mut |_| {});
            assert_eq!(if outcome == SelectionAdvance::Cancelled { "cancelled" } else { "unexpected" }, row["expected"].as_str().unwrap());
            assert_eq!(shared.revision(), revision);
            continue;
        }
        let token = CancelHandle::default(); let request = token.token();
        let mut run = shared.admit_selected(&document, Some(&selected), &request, &|| true).unwrap();
        let mut done = Vec::new();
        assert!(matches!(run.step(&|| true, &mut |event| if let SessionEvent::Done(unit) = event { done.push(unit.id.0); }), SelectionAdvance::Unit(_)));
        assert_eq!(done, ["member:m1"]);
        let mut replacement = None;
        match row["intervening"].as_str().unwrap() {
            "run" => { shared.report_for(&document, &CancelToken::never()); },
            "update" => { let mut newer = document.clone(); newer.gamma += 1.0; shared.report_for(&newer, &CancelToken::never()); },
            "replace" => { replacement = Some(shared.admit_selected(&document, Some(&selected), &request, &|| true).unwrap()); },
            "cancel" => token.cancel(),
            "owner-cancel" => shared.cancel_handle().cancel(),
            "source" => {},
            _ => panic!("unknown case"),
        }
        let before = shared.progress();
        let outcome = run.step(&|| row["intervening"] != "source", &mut |_| {});
        let observed = match outcome { SelectionAdvance::Superseded => "superseded", SelectionAdvance::Cancelled => "cancelled", _ => "unexpected" };
        assert_eq!(observed, row["expected"].as_str().unwrap(), "{}", row["id"]);
        if matches!(row["intervening"].as_str(), Some("run" | "update" | "replace")) { assert_eq!(shared.progress(), before); }
        assert_eq!(run.step(&|| true, &mut |_| {}), outcome);
        drop(replacement);
    }
    let document = base(); let shared = SharedEvaluation::<Mock>::new(document.clone()); let mut other = document.clone(); other.gamma += 1.0;
    let selected = vec!["member:m1".to_string()]; let invalid = vec!["missing:unit".to_string()];
    let mut live = shared.admit_selected(&document, Some(&selected), &CancelToken::never(), &|| true).unwrap();
    assert!(shared.admit_selected(&other, None, &CancelToken::never(), &|| true).is_err());
    assert!(shared.admit_selected(&document, None, &CancelToken::never(), &|| false).is_err());
    assert!(shared.admit_selected(&document, Some(&invalid), &CancelToken::never(), &|| true).is_err());
    assert!(matches!(live.step(&|| true, &mut |_| {}), SelectionAdvance::Unit(_)));
}

#[test]
fn owned_selected_session_returns_original_command_ids_after_a_late_step() {
    fn assert_send<T: Send>() {} assert_send::<OwnedSharedSelectedSession<Mock>>();
    let rows: serde_json::Value = serde_json::from_str(include_str!("owned-selection.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let document = base(); let shared = Arc::new(SharedEvaluation::<Mock>::new(document.clone()));
        let source = EvaluationSource { app_instance_id: 3, generation: 7, canonical_revision: [9; 32] };
        if let Some(worker) = shared.background_from_source(&document, source).unwrap() { worker.join(); }
        let values = row["units"].as_array().unwrap();
        let mut ids = Vec::with_capacity(values.len() + 4);
        ids.extend(values.iter().map(|value| value.as_str().unwrap().to_string()));
        let allocation = ids.as_ptr(); let capacity = ids.capacity(); let first_text = ids.first().map(|id| id.as_ptr());
        let requested = if row["id"] == "wrong-source" { EvaluationSource { generation: 8, ..source } } else { source };
        let outcome = shared.admit_selected_owned(requested, Some(ids), &CancelToken::never(), &|| row["id"] != "stale-source");
        if let Some(expected) = row["error"].as_str() {
            let (error, recovered) = match outcome { Err(value) => value, Ok(_) => panic!("unknown id was admitted") };
            let recovered = recovered.unwrap(); assert_eq!(error, expected);
            assert_eq!((recovered.as_ptr(), recovered.capacity(), recovered.first().map(|id| id.as_ptr())), (allocation, capacity, first_text));
            continue;
        }
        let mut run = match outcome { Ok(run) => run, Err(_) => panic!("valid selection was refused") };
        let weak = Arc::downgrade(&shared); drop(shared);
        let shared = weak.upgrade().expect("owned run retains its session");
        let mut seen = Vec::new();
        assert!(matches!(run.step(&|| true, &mut |event| if let SessionEvent::Done(unit) = event { seen.push(unit.id.0); }), SelectionAdvance::Unit(_)));
        assert_eq!(seen.first().map(String::as_str), row["first"].as_str());
        let mut newer = document.clone(); newer.gamma += 1.0; shared.report_for(&newer, &CancelToken::never());
        assert_eq!(run.step(&|| true, &mut |_| {}), SelectionAdvance::Superseded);
        assert_eq!(row["late"], "superseded");
        let custody = run.close(); let (owner, recovered, _, _) = custody.into_parts(); let recovered = recovered.unwrap();
        assert!(Arc::ptr_eq(&owner, &shared));
        assert_eq!((recovered.as_ptr(), recovered.capacity(), recovered.first().map(|id| id.as_ptr())), (allocation, capacity, first_text));
    }
}

#[test]
fn owned_selection_keeps_empty_distinct_from_absent() {
    let document = base(); let shared = Arc::new(SharedEvaluation::<Mock>::new(document.clone()));
    let source = EvaluationSource { app_instance_id: 3, generation: 7, canonical_revision: [9; 32] };
    if let Some(worker) = shared.background_from_source(&document, source).unwrap() { worker.join(); }
    let empty: Vec<String> = Vec::with_capacity(4); let allocation = empty.as_ptr(); let capacity = empty.capacity();
    let mut run = match shared.admit_selected_owned(source, Some(empty), &CancelToken::never(), &|| true) { Ok(run) => run, Err(_) => panic!("empty selection was refused") };
    assert_eq!(run.step(&|| true, &mut |_| {}), SelectionAdvance::Finished);
    let (_, ids, _, _) = run.close().into_parts(); let ids = ids.unwrap();
    assert!(ids.is_empty()); assert_eq!((ids.as_ptr(), ids.capacity()), (allocation, capacity));
    let mut all = match shared.admit_selected_owned(source, None, &CancelToken::never(), &|| true) { Ok(run) => run, Err(_) => panic!("whole selection was refused") };
    assert!(matches!(all.step(&|| true, &mut |_| {}), SelectionAdvance::Unit(_)));
    let (_, ids, _, _) = all.close().into_parts(); assert!(ids.is_none());
}

#[test]
fn committed_paint_binds_exact_source_and_rejects_older_observations() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("committed-source.json")).unwrap();
    let initial = EvaluationSource { app_instance_id: 3, generation: 7, canonical_revision: [9; 32] };
    let request = LiveRequest::painting(Some("source")).with_source(Some(initial));
    assert_eq!(request.with_token(CancelToken::never()).source(), Some(initial));
    for row in rows.as_array().unwrap() {
        for cooperative in [false, true] {
            let document = base(); let shared = Arc::new(SharedEvaluation::<Mock>::new(document.clone()));
            if cooperative { shared.step_background_from_source(&document, std::time::Duration::from_secs(1), Some(initial)).unwrap(); }
            else if let Some(worker) = shared.background_from_source(&document, initial).unwrap() { worker.join(); }
            let source = EvaluationSource { app_instance_id: row["instance"].as_u64().unwrap() as u32, generation: row["generation"].as_u64().unwrap(), canonical_revision: [row["revision"].as_u64().unwrap() as u8; 32] };
            let mut observed = document.clone(); if row["changed"].as_bool().unwrap() { observed.gamma += 1.0; }
            let accepted = if cooperative { shared.step_background_from_source(&observed, std::time::Duration::from_secs(1), Some(source)).is_ok() }
                else { match shared.background_from_source(&observed, source) { Ok(worker) => { if let Some(worker) = worker { worker.join(); } true }, Err(_) => false } };
            assert_eq!(accepted, row["accepted"].as_bool().unwrap(), "{} cooperative={cooperative}", row["id"]);
            let expected = if accepted { source } else { initial };
            let owned = shared.admit_selected_owned(expected, Some(vec![]), &CancelToken::never(), &|| true);
            let owned = match owned { Ok(owned) => owned, Err(_) => panic!("expected source was not bound") };
            let _ = owned.close().into_parts();
            if expected != source {
                let ids = vec!["member:m1".to_string()]; let pointer = ids.as_ptr();
                let rejected = match shared.admit_selected_owned(source, Some(ids), &CancelToken::never(), &|| true) { Err(value) => value, Ok(_) => panic!("stale source was admitted") };
                assert_eq!(rejected.0, "evaluation-document-stale"); assert_eq!(rejected.1.unwrap().as_ptr(), pointer);
            }
        }
    }
}

#[test]
fn live_report_responsive_binds_source_for_owned_admission() {
    let document = base(); let source = EvaluationSource { app_instance_id: 3, generation: 7, canonical_revision: [9; 32] };
    let request = LiveRequest::new("window:committed-paint-fixture", CancelToken::never()).with_source(Some(source));
    committed_paint::responsive(&document, std::time::Duration::from_secs(1), &request);
    let run = match committed_paint::admit_selected_owned(request.owner(), source, Some(vec![]), &CancelToken::never(), &|| true) { Ok(run) => run, Err(_) => panic!("paint did not bind its committed source") };
    let _ = run.close().into_parts();
    let mut stale_document = document.clone(); stale_document.gamma += 1.0;
    let stale = request.clone().with_source(Some(EvaluationSource { generation: 6, ..source }));
    let (stale_report, settled) = committed_paint::responsive(&stale_document, std::time::Duration::ZERO, &stale);
    assert!(!settled);
    assert!(stale_report.checks.is_empty());
    let run = match committed_paint::admit_selected_owned(request.owner(), source, Some(vec![]), &CancelToken::never(), &|| true) { Ok(run) => run, Err(_) => panic!("old paint replaced the bound source") };
    let _ = run.close().into_parts(); committed_paint::retire(request.owner());
}

#[test]
fn selected_handoff_fences_authority_and_returns_displaced_owner() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("selected-handoff.json")).unwrap();
    let pool = SessionPool::<Mock>::new();
    let document = Doc::default();
    let source = EvaluationSource { app_instance_id: 3, generation: 7, canonical_revision: [9; 32] };
    let shared = pool.session_of("window:handoff", || document.clone());
    if let Some(worker) = shared.background_from_source(&document, source).unwrap() { worker.join(); }
    assert!(shared.settled());
    let unit = fixture["unit"].as_str().unwrap();
    let mut reservation = match pool.reserve_window("handoff", source, Some(vec![unit.to_owned()]), &|| true) { Ok(value) => value, Err(_) => panic!("reservation") };
    let pending = loop { match pool.candidate_window("handoff", &mut reservation, unit, false, &|| true) { CandidatePoll::Pending => {}, CandidatePoll::Ready(value) => break value, _ => panic!("candidate") } };
    let produced = vec![result("paid", 1.0, 4.0)];
    let pointer = produced.as_ptr();
    let producer = match pool.handoff_window("handoff", &mut reservation, &pending, produced, false, &|| false, |_| panic!("stale authority must not transfer")) { Handoff::Refused(owner) => owner, _ => panic!("expected refusal") };
    assert_eq!(producer.as_ptr() == pointer, fixture["refusalKeepsOwner"].as_bool().unwrap());
    let displaced = match pool.handoff_window("handoff", &mut reservation, &pending, producer, false, &|| true, Ok) { Handoff::Accepted(owner) => owner, _ => panic!("expected handoff") };
    assert_eq!(displaced.len(), 1);
    assert_eq!(shared.settled(), fixture["aggregateSettled"].as_bool().unwrap());
    let (old_report, old_settled) = shared.report_from_source(source).unwrap();
    assert_eq!(old_settled, fixture["aggregateSettled"].as_bool().unwrap());
    assert_eq!(old_report.checks[0].id, fixture["reportBefore"].as_str().unwrap());
    let revision = shared.revision();
    if let Some(worker) = shared.background_from_source(&document, source).unwrap() { worker.join(); }
    let (refreshed_report, refreshed_settled) = shared.report_from_source(source).unwrap();
    assert_eq!(refreshed_settled, fixture["paintSettled"].as_bool().unwrap());
    assert_eq!(refreshed_report.checks[0].id, fixture["reportAfter"].as_str().unwrap());
    assert_eq!(shared.revision(), revision);
    let duplicate = Vec::<CheckResult>::new();
    assert_eq!(matches!(pool.handoff_window("handoff", &mut reservation, &pending, duplicate, false, &|| true, |_| panic!("duplicate must not transfer")), Handoff::Refused(_)), fixture["duplicateRefused"].as_bool().unwrap());
    let _ = reservation.close();
    let mut second = match pool.reserve_window("handoff", source, Some(vec![unit.to_owned()]), &|| true) { Ok(value) => value, Err(_) => panic!("second reservation") };
    let next = loop { match pool.candidate_window("handoff", &mut second, unit, false, &|| true) { CandidatePoll::Pending => {}, CandidatePoll::Ready(value) => break value, _ => panic!("second candidate") } };
    let returned = match pool.handoff_window("handoff", &mut second, &next, displaced, false, &|| true, Ok) { Handoff::Accepted(owner) => owner, _ => panic!("second handoff") };
    assert_eq!(returned.as_ptr() == pointer, fixture["acceptedSwapsOwner"].as_bool().unwrap());
    let _ = second.close();
    let mut third = match pool.reserve_window("handoff", source, Some(vec![unit.to_owned()]), &|| true) { Ok(value) => value, Err(_) => panic!("third reservation") };
    let last = loop { match pool.candidate_window("handoff", &mut third, unit, false, &|| true) { CandidatePoll::Pending => {}, CandidatePoll::Ready(value) => break value, _ => panic!("third candidate") } };
    pool.cancel("window:handoff");
    let returned = match pool.handoff_window("handoff", &mut third, &last, returned, false, &|| true, |_| panic!("cancelled transfer")) { Handoff::Refused(owner) => owner, _ => panic!("cancel must refuse") };
    assert_eq!(returned.as_ptr(), pointer);
    pool.retire("window:handoff");
    let returned = match pool.handoff_window("handoff", &mut third, &last, returned, false, &|| true, |_| panic!("retired transfer")) { Handoff::Refused(owner) => owner, _ => panic!("retire must refuse") };
    assert_eq!(returned.as_ptr(), pointer);
    let _ = third.close();
}

#[test]
fn newer_committed_source_on_equal_document_supersedes_an_owned_selection() {
    let document = base(); let shared = Arc::new(SharedEvaluation::<Mock>::new(document.clone()));
    let old = EvaluationSource { app_instance_id: 3, generation: 7, canonical_revision: [9; 32] };
    let new = EvaluationSource { generation: 8, canonical_revision: [10; 32], ..old };
    if let Some(worker) = shared.background_from_source(&document, old).unwrap() { worker.join(); }
    let mut run = match shared.admit_selected_owned(old, Some(vec!["member:m1".into(), "member:m3".into()]), &CancelToken::never(), &|| true) { Ok(run) => run, Err(_) => panic!("initial source was not bound") };
    assert!(matches!(run.step(&|| true, &mut |_| {}), SelectionAdvance::Unit(_)));
    if let Some(worker) = shared.background_from_source(&document, new).unwrap() { worker.join(); }
    assert_eq!(run.step(&|| true, &mut |_| {}), SelectionAdvance::Superseded);
    let _ = run.close().into_parts();
    assert!(shared.admit_selected_owned(old, None, &CancelToken::never(), &|| true).is_err());
    let current = match shared.admit_selected_owned(new, None, &CancelToken::never(), &|| true) { Ok(run) => run, Err(_) => panic!("new source was not bound") };
    let _ = current.close().into_parts();
}

#[test]
fn document_replacement_clears_the_committed_source_marker() {
    let document = base(); let shared = Arc::new(SharedEvaluation::<Mock>::new(document.clone()));
    let source = EvaluationSource { app_instance_id: 3, generation: 7, canonical_revision: [9; 32] };
    if let Some(worker) = shared.background_from_source(&document, source).unwrap() { worker.join(); }
    let mut changed = document.clone(); changed.gamma += 1.0; shared.report_for(&changed, &CancelToken::never());
    let ids = vec!["member:m1".to_string()]; let pointer = ids.as_ptr();
    let rejected = match shared.admit_selected_owned(source, Some(ids), &CancelToken::never(), &|| true) { Err(value) => value, Ok(_) => panic!("a replaced document kept its source marker") };
    assert_eq!(rejected.0, "evaluation-document-stale"); assert_eq!(rejected.1.unwrap().as_ptr(), pointer);
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("committed-source.json")).unwrap();
    let older = rows.iter().find(|row| row["id"] == "older-source").unwrap();
    let stale = EvaluationSource {
        app_instance_id: older["instance"].as_u64().unwrap() as u32,
        generation: older["generation"].as_u64().unwrap(),
        canonical_revision: [older["revision"].as_u64().unwrap() as u8; 32],
    };
    assert!(shared.background_from_source(&document, stale).is_err());
    assert!(shared.step_background_from_source(&document, std::time::Duration::ZERO, Some(stale)).is_err());
    if let Some(worker) = shared.background_from_source(&document, source).unwrap() { worker.join(); }
    let current = match shared.admit_selected_owned(source, None, &CancelToken::never(), &|| true) {
        Ok(run) => run,
        Err(_) => panic!("a committed repaint did not restore its source marker"),
    };
    let _ = current.close().into_parts();
}

#[cfg(not(target_arch = "wasm32"))]
mod selected_source_race {
    use super::*;
    use std::sync::atomic::AtomicBool;
    static STARTED: AtomicBool = AtomicBool::new(false);
    static RELEASE: AtomicBool = AtomicBool::new(false);
    static CURRENT: AtomicBool = AtomicBool::new(true);

    #[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue)]
    struct Document { value: u32 }
    struct Source;
    impl UnitSource for Source {
        type Document = Document;
        fn units(_: &Document) -> Vec<CheckUnit<Document>> {
            vec![CheckUnit::new(UnitId::new("source", "race"), vec![], ReadSet::new(["value"]), CostTier::T2, |_: &Document| {
                STARTED.store(true, Ordering::SeqCst);
                while !RELEASE.load(Ordering::SeqCst) { std::thread::yield_now(); }
                Vec::new()
            })]
        }
    }

    #[test]
    fn source_change_during_a_unit_cannot_commit_its_result() {
        let rows: serde_json::Value = serde_json::from_str(include_str!("selected-session.json")).unwrap();
        let expected = rows.as_array().unwrap().iter().find(|row| row["id"] == "source-during-unit").unwrap()["expected"].as_str().unwrap();
        STARTED.store(false, Ordering::SeqCst); RELEASE.store(false, Ordering::SeqCst); CURRENT.store(true, Ordering::SeqCst);
        let document = Document { value: 1 }; let shared = SharedEvaluation::<Source>::new(document.clone());
        let outcome = std::thread::scope(|scope| {
            let worker = scope.spawn(|| {
                let mut run = shared.admit_selected(&document, None, &CancelToken::never(), &|| CURRENT.load(Ordering::SeqCst)).unwrap();
                run.step(&|| CURRENT.load(Ordering::SeqCst), &mut |_| {})
            });
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
            while !STARTED.load(Ordering::SeqCst) && std::time::Instant::now() < deadline { std::thread::yield_now(); }
            let started = STARTED.load(Ordering::SeqCst);
            CURRENT.store(false, Ordering::SeqCst); RELEASE.store(true, Ordering::SeqCst);
            let outcome = worker.join().unwrap(); assert!(started); outcome
        });
        let observed = if outcome == SelectionAdvance::Superseded { "superseded" } else { "unexpected" };
        assert_eq!(observed, expected); assert_eq!(shared.revision(), 0); assert!(shared.progress().cancelled);
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod cooperative_fence {
    use super::*;
    use std::sync::atomic::AtomicBool;

    static OLD_WAIT: AtomicBool = AtomicBool::new(false);
    static NEW_WAIT: AtomicBool = AtomicBool::new(false);
    static OLD_STARTED: AtomicBool = AtomicBool::new(false);
    static NEW_STARTED: AtomicBool = AtomicBool::new(false);

    #[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue)]
    struct Document { value: u32 }
    struct Source;
    impl UnitSource for Source {
        type Document = Document;
        fn units(_: &Document) -> Vec<CheckUnit<Document>> {
            (0..2).map(|index| CheckUnit::new(UnitId::new("cooperative", &index.to_string()), vec![], ReadSet::new(["value"]), CostTier::T2, move |document: &Document| {
                if index == 0 {
                    let (wait, started) = if document.value == 1 { (&OLD_WAIT, &OLD_STARTED) } else { (&NEW_WAIT, &NEW_STARTED) };
                    started.store(true, Ordering::SeqCst);
                    while wait.load(Ordering::SeqCst) { std::thread::yield_now(); }
                }
                Vec::new()
            })).collect()
        }
    }

    fn wait_started(flag: &AtomicBool) {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while !flag.load(Ordering::SeqCst) && std::time::Instant::now() < deadline { std::thread::yield_now(); }
        if !flag.load(Ordering::SeqCst) { OLD_WAIT.store(false, Ordering::SeqCst); NEW_WAIT.store(false, Ordering::SeqCst); panic!("cooperative fence worker did not start"); }
    }

    #[test]
    fn superseded_cooperative_work_cannot_clear_a_newer_run() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("cooperative-fence.json")).unwrap();
        for case in cases.as_array().unwrap() {
            let block_old = case["blockOld"].as_bool().unwrap();
            OLD_STARTED.store(false, Ordering::SeqCst); NEW_STARTED.store(false, Ordering::SeqCst);
            OLD_WAIT.store(block_old, Ordering::SeqCst); NEW_WAIT.store(true, Ordering::SeqCst);
            let shared = Arc::new(SharedEvaluation::<Source>::new(Document { value: 0 }));
            let old = if block_old {
                let shared = shared.clone();
                Some(std::thread::spawn(move || shared.step_background(&Document { value: 1 }, std::time::Duration::ZERO)))
            } else {
                assert!(!shared.step_background(&Document { value: 1 }, std::time::Duration::ZERO)); None
            };
            if block_old { wait_started(&OLD_STARTED); }
            if case["id"] == "cancelled-current" {
                shared.cancel_handle().cancel(); OLD_WAIT.store(false, Ordering::SeqCst); NEW_WAIT.store(false, Ordering::SeqCst);
                old.unwrap().join().unwrap();
                assert_eq!(shared.progress().cancelled, case["clearCurrent"].as_bool().unwrap()); assert!(shared.progress().running.is_empty()); assert!(!shared.settled());
                continue;
            }
            let newer = shared.commit_background(Document { value: 2 }, &ChangedSet::all(), &[]);
            wait_started(&NEW_STARTED);
            if let Some(old) = old { OLD_WAIT.store(false, Ordering::SeqCst); old.join().unwrap(); }
            else { shared.step_background(&Document { value: 2 }, std::time::Duration::ZERO); }
            let duplicate = shared.background(&Document { value: 2 });
            let spawned = duplicate.is_some();
            NEW_WAIT.store(false, Ordering::SeqCst);
            let _ = newer.join(); if let Some(duplicate) = duplicate { let _ = duplicate.join(); }
            assert_eq!(spawned, case["duplicate"].as_bool().unwrap(), "{}", case["id"]);
            assert_eq!(spawned, case["clearCurrent"].as_bool().unwrap(), "{}", case["id"]);
            assert!(shared.settled());
        }
    }
}

static OWNER_CLONES: AtomicUsize = AtomicUsize::new(0);
static OWNER_VALUES: std::sync::Mutex<Vec<u32>> = std::sync::Mutex::new(Vec::new());
static OWNER_WAIT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static OWNER_STARTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static OWNER_TICK: AtomicUsize = AtomicUsize::new(0);

#[derive(Debug, PartialEq, value_derive::ToValue, value_derive::FromValue)]
struct RevisionDocument { value: u32 }

impl Clone for RevisionDocument {
    fn clone(&self) -> Self { OWNER_CLONES.fetch_add(1, Ordering::SeqCst); Self { value: self.value } }
}

struct RevisionSource;
impl UnitSource for RevisionSource {
    type Document = RevisionDocument;
    fn units(_: &RevisionDocument) -> Vec<CheckUnit<RevisionDocument>> {
        (0..3).map(|index| CheckUnit::streaming(UnitId::new("revision", &index.to_string()), vec![], ReadSet::new(["value"]), CostTier::T2, move |document: &RevisionDocument, progress, _| {
            OWNER_VALUES.lock().unwrap().push(document.value);
            if document.value == 17 && index == 0 && OWNER_WAIT.load(Ordering::SeqCst) { OWNER_STARTED.store(true, Ordering::SeqCst); while OWNER_WAIT.load(Ordering::SeqCst) { std::thread::yield_now(); } progress.report(OWNER_TICK.load(Ordering::SeqCst) as f32 / 1000.0); }
            Vec::new()
        })).collect()
    }
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn detached_jobs_share_the_revision_owner_without_cloning_the_document() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("revision-owner.json")).unwrap();
    let values = fixture["revisions"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u32).collect::<Vec<_>>();
    OWNER_TICK.store(fixture["progress"]["supersededPermille"].as_u64().unwrap() as usize, Ordering::SeqCst);
    OWNER_CLONES.store(0, Ordering::SeqCst); OWNER_VALUES.lock().unwrap().clear(); OWNER_STARTED.store(false, Ordering::SeqCst); OWNER_WAIT.store(true, Ordering::SeqCst);
    let shared = Arc::new(SharedEvaluation::<RevisionSource>::new(RevisionDocument { value: 0 }));
    let first = shared.commit_background(RevisionDocument { value: values[0] }, &ChangedSet::all(), &[]);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while !OWNER_STARTED.load(Ordering::SeqCst) && std::time::Instant::now() < deadline { std::thread::yield_now(); }
    if !OWNER_STARTED.load(Ordering::SeqCst) { OWNER_WAIT.store(false, Ordering::SeqCst); panic!("first unit did not start"); }
    let second = shared.commit_background(RevisionDocument { value: values[1] }, &ChangedSet::all(), &[]);
    let second_outcome = second.join(); OWNER_WAIT.store(false, Ordering::SeqCst);
    assert_eq!(second_outcome, RunOutcome::Completed); assert_eq!(first.join(), RunOutcome::Cancelled);
    assert_eq!(u64::from(shared.progress().running_permille), fixture["progress"]["currentPermille"].as_u64().unwrap());
    let expected = fixture["overlapObserved"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u32).collect::<Vec<_>>();
    assert_eq!(*OWNER_VALUES.lock().unwrap(), expected);
    assert_eq!(serde_json::to_value(&*OWNER_VALUES.lock().unwrap()).unwrap(), fixture["overlapObserved"]);
    assert_eq!(OWNER_CLONES.load(Ordering::SeqCst), fixture["documentClones"].as_u64().unwrap() as usize);
}

struct Rng(u64);

impl Rng {
    fn next(&mut self, bound: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % bound as u64) as usize
    }
}

fn mutate(doc: &mut Doc, rng: &mut Rng, serial: &mut usize) -> ChangedSet {
    match rng.next(7) {
        0 if !doc.members.is_empty() => {
            let i = rng.next(doc.members.len());
            doc.members[i].load += rng.next(20) as f64;
            ChangedSet::at([format!("members.{i}.load")], vec![])
        }
        1 => {
            let i = rng.next(doc.sections.len());
            doc.sections[i].capacity += rng.next(50) as f64 - 10.0;
            ChangedSet::at([format!("sections.{i}.capacity")], vec![EntityRef::new("sections", &doc.sections[i].id)])
        }
        2 => {
            doc.gamma += 0.05;
            ChangedSet::at(["gamma"], vec![])
        }
        3 => {
            *serial += 1;
            let section = doc.sections[rng.next(doc.sections.len())].id.clone();
            doc.members.push(Member { id: format!("n{serial}"), section, load: 5.0 });
            ChangedSet::at(["members"], vec![])
        }
        4 if doc.members.len() > 1 => {
            doc.members.remove(rng.next(doc.members.len()));
            ChangedSet::at(["members"], vec![])
        }
        5 if !doc.members.is_empty() => {
            let i = rng.next(doc.members.len());
            doc.members[i].section = doc.sections[rng.next(doc.sections.len())].id.clone();
            ChangedSet::at([format!("members.{i}.section")], vec![])
        }
        _ => {
            doc.label.push('x');
            ChangedSet::at(["label"], vec![])
        }
    }
}

fn settle(session: &mut EvaluationSession<Mock>, plan: &Plan) -> RunOutcome {
    session.run(plan, &mut |_| {})
}

#[test]
fn full_run_equals_reference_fold() {
    let mut session = EvaluationSession::<Mock>::open(base());
    let plan = session.plan(&ChangedSet::all(), &[], session.token());
    assert_eq!(plan.units.len(), 13);
    assert_eq!(settle(&mut session, &plan), RunOutcome::Completed);
    assert_eq!(session.report(), &evaluate_units::<Mock>(&base()));
    assert!(session.stale().is_empty());
}

#[test]
fn incremental_equals_full_on_random_mutation_sequences() {
    for seed in 1..=40u64 {
        let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let mut doc = base();
        let mut serial = 0;
        let mut session = EvaluationSession::<Mock>::open(doc.clone());
        let plan = session.plan(&ChangedSet::all(), &[], session.token());
        settle(&mut session, &plan);
        for step in 0..60 {
            let changed = mutate(&mut doc, &mut rng, &mut serial);
            let plan = session.update(doc.clone(), &changed, &[]);
            if step % 5 == 0 {
                session.cancel_handle().cancel();
                assert_eq!(settle(&mut session, &plan), RunOutcome::Cancelled);
                let retry = session.plan(&ChangedSet::default(), &[], session.token());
                assert_eq!(settle(&mut session, &retry), RunOutcome::Completed);
            } else {
                assert_eq!(settle(&mut session, &plan), RunOutcome::Completed);
            }
            assert_eq!(session.report(), &evaluate_units::<Mock>(&doc), "seed {seed} step {step}");
        }
    }
}

#[test]
fn single_field_edit_reruns_only_dependent_units() {
    let mut doc = base();
    let mut session = EvaluationSession::<Mock>::open(doc.clone());
    let plan = session.plan(&ChangedSet::all(), &[], session.token());
    settle(&mut session, &plan);
    doc.sections[1].capacity += 7.0;
    let plan = session.update(doc.clone(), &ChangedSet::at(["sections.1.capacity"], vec![EntityRef::new("sections", "s1")]), &[]);
    let mut reran = Vec::new();
    session.run(&plan, &mut |event| {
        if let SessionEvent::Done(done) = event {
            if done.rerun {
                reran.push(done.id.0);
            }
        }
    });
    reran.sort();
    assert_eq!(reran, vec!["member:m1", "member:m5", "member:m9"]);
    doc.label.push('!');
    let plan = session.update(doc.clone(), &ChangedSet::at(["label"], vec![]), &[]);
    assert!(plan.units.is_empty());
}

#[test]
fn unchanged_hash_skips_rerun_even_when_planned() {
    let mut session = EvaluationSession::<Mock>::open(base());
    let plan = session.plan(&ChangedSet::all(), &[], session.token());
    settle(&mut session, &plan);
    let before = session.revision();
    let plan = session.update(base(), &ChangedSet::all(), &[]);
    settle(&mut session, &plan);
    assert_eq!(session.revision(), before);
}

#[test]
fn plan_orders_cheap_tiers_first_then_focus() {
    let session = EvaluationSession::<Mock>::open(base());
    let focus = [EntityRef::new("members", "m5")];
    let plan = session.plan(&ChangedSet::all(), &focus, session.token());
    let tiers: Vec<CostTier> = plan.units.iter().map(|u| u.tier).collect();
    assert!(tiers.windows(2).all(|w| w[0] <= w[1]));
    assert_eq!(plan.units[0].tier, CostTier::T0);
    assert_eq!(plan.units[1].id.0, "member:m5");
}

#[test]
fn superseded_plan_is_cancelled_and_leaves_units_stale() {
    let mut session = EvaluationSession::<Mock>::open(base());
    let plan = session.plan(&ChangedSet::all(), &[], session.token());
    let handle = session.cancel_handle();
    let mut seen = 0;
    let outcome = session.run(&plan, &mut |event| {
        if matches!(event, SessionEvent::Done(_)) {
            seen += 1;
            if seen == 3 {
                handle.cancel();
            }
        }
    });
    assert_eq!(outcome, RunOutcome::Cancelled);
    assert!(session.progress().cancelled);
    assert_eq!(session.stale().len(), 10);
}

#[test]
fn progress_reports_every_unit_and_ticks() {
    let mut session = EvaluationSession::<Mock>::open(base());
    let plan = session.plan(&ChangedSet::all(), &[], session.token());
    let (mut ticks, mut last) = (0, EvalProgress::default());
    session.run(&plan, &mut |event| match event {
        SessionEvent::Tick { fraction, .. } => {
            assert_eq!(fraction, 0.5);
            ticks += 1;
        }
        SessionEvent::Progress(progress) => last = progress,
        SessionEvent::Done(_) => {}
    });
    assert_eq!(ticks, 12);
    assert_eq!((last.done, last.total, last.cancelled), (13, 13, false));
}

#[test]
fn entity_graph_closure_is_transitive() {
    let graph = EntityGraph::from_edges([
        EntityEdge { from: EntityRef::new("members", "a"), to: EntityRef::new("sections", "s") },
        EntityEdge { from: EntityRef::new("joints", "j"), to: EntityRef::new("members", "a") },
    ]);
    let closure = graph.closure(&[EntityRef::new("sections", "s")]);
    assert_eq!(closure.len(), 3);
    assert_eq!(graph.used_by(&EntityRef::new("sections", "s")).len(), 1);
}

#[test]
fn read_set_cover_and_overlap_with_wildcards() {
    let reads = ReadSet::new(["members.*.load", "gamma"]);
    assert!(reads.covers("members.3.load") && reads.covers("gamma") && !reads.covers("members.3.section"));
    assert!(reads.overlaps("members") && reads.overlaps("members.1.load") && !reads.overlaps("label"));
}

#[test]
fn read_audit_accepts_declared_and_flags_undeclared_reads() {
    let doc = base();
    for unit in Mock::units(&doc) {
        assert_eq!(audit_reads(&unit, &doc), Vec::<String>::new(), "{:?}", unit.id);
    }
    let leaky = CheckUnit::new(UnitId::new("leaky", "x"), vec![], ReadSet::new(["gamma"]), CostTier::T0, |doc: &Doc| vec![result("leaky", doc.gamma + doc.sections[0].capacity, 1.0)]);
    assert_eq!(audit_reads(&leaky, &doc), vec!["sections.0.capacity".to_owned()]);
    let mut units = Mock::units(&doc);
    units.push(leaky);
    let mut rows = audit_unit_reads(&units, &doc);
    assert_eq!(rows.pop(), Some(vec!["sections.0.capacity".to_owned()]));
    assert!(rows.iter().all(Vec::is_empty), "{rows:?}");
}

static DECODED: AtomicUsize = AtomicUsize::new(0);

#[derive(Clone)]
struct Counted(Doc);

impl ToValue for Counted {
    fn to_value(&self) -> DslValue {
        self.0.to_value()
    }
}

impl FromValue for Counted {
    fn from_value(value: DslValue) -> Result<Self, semio_framework_value::ValueError> {
        DECODED.fetch_add(1, Ordering::Relaxed);
        Doc::from_value(value).map(Self)
    }
}

#[test]
fn read_audit_builds_each_changed_document_once_for_all_units() {
    let doc = Counted(base());
    let unit = CheckUnit::new(UnitId::new("probe", "x"), vec![], ReadSet::new(["gamma"]), CostTier::T0, |doc: &Counted| vec![result("probe", doc.0.gamma, 1.0)]);
    let decoded = |units: &[CheckUnit<Counted>]| {
        let before = DECODED.load(Ordering::Relaxed);
        audit_unit_reads(units, &doc);
        DECODED.load(Ordering::Relaxed) - before
    };
    let alone = decoded(std::slice::from_ref(&unit));
    assert!(alone > 1);
    assert_eq!(decoded(&[unit.clone(), unit.clone(), unit]), alone);
}

#[test]
fn async_run_matches_sync_run() {
    use std::task::{RawWaker, RawWakerVTable, Waker};
    fn noop() -> Waker {
        fn clone(_: *const ()) -> RawWaker {
            RawWaker::new(std::ptr::null(), &VTABLE)
        }
        fn nothing(_: *const ()) {}
        static VTABLE: RawWakerVTable = RawWakerVTable::new(clone, nothing, nothing, nothing);
        unsafe { Waker::from_raw(RawWaker::new(std::ptr::null(), &VTABLE)) }
    }
    let mut session = EvaluationSession::<Mock>::open(base());
    let plan = session.plan(&ChangedSet::all(), &[], session.token());
    let waker = noop();
    let mut cx = Context::from_waker(&waker);
    let mut sink = |_: SessionEvent| {};
    let mut future = Box::pin(session.run_async(&plan, &mut sink));
    let mut polls = 0;
    let outcome = loop {
        polls += 1;
        if let Poll::Ready(outcome) = future.as_mut().poll(&mut cx) {
            break outcome;
        }
    };
    drop(future);
    assert_eq!(outcome, RunOutcome::Completed);
    assert!(polls > 10);
    assert_eq!(session.report(), &evaluate_units::<Mock>(&base()));
}

#[test]
fn render_right_after_edit_has_checks_without_evaluate() {
    let shared = SharedEvaluation::<Mock>::new(base());
    assert_eq!(*shared.report_for(&base(), &CancelToken::never()), evaluate_units::<Mock>(&base()));
    let mut edited = base();
    edited.members[2].load += 40.0;
    let editor_view = shared.commit(edited.clone(), &ChangedSet::at(["members.2.load"], vec![]), &[], &CancelToken::never());
    let viewer_view = shared.report_for(&edited, &CancelToken::never());
    assert!(!editor_view.checks.is_empty());
    assert_eq!(editor_view, viewer_view);
    assert_eq!(*viewer_view, evaluate_units::<Mock>(&edited));
    let mut unseen = edited.clone();
    unseen.gamma += 0.1;
    assert_eq!(*shared.report_for(&unseen, &CancelToken::never()), evaluate_units::<Mock>(&unseen));
}

#[test]
fn a_settled_session_hands_every_reader_the_one_retained_report_without_copying() {
    let shared = SharedEvaluation::<Mock>::new(base());
    let first = shared.report_for(&base(), &CancelToken::never());
    assert!(Arc::ptr_eq(&first, &shared.report_for(&base(), &CancelToken::never())), "the same document answers with the same allocation");
    assert!(Arc::ptr_eq(&first, &shared.report_now()), "a paint that runs nothing reads the same allocation");
    let mut edited = base();
    edited.members[2].load += 40.0;
    let next = shared.report_for(&edited, &CancelToken::never());
    assert!(!Arc::ptr_eq(&first, &next), "an edit publishes a new report");
    assert_eq!(*first, evaluate_units::<Mock>(&base()), "a handle keeps the report it was given");
    assert_eq!(*next, evaluate_units::<Mock>(&edited));
}

#[test]
fn a_catch_up_that_re_runs_no_unit_does_not_merge_the_report_again() {
    let mut session = EvaluationSession::<Mock>::open(base());
    let plan = session.plan(&ChangedSet::all(), &[], session.token());
    session.run(&plan, &mut |_| {});
    let settled = session.shared_report();
    let revision = session.revision();
    let plan = session.plan(&ChangedSet::all(), &[], session.token());
    session.run(&plan, &mut |_| {});
    assert_eq!(session.revision(), revision, "every read hash still matches");
    assert!(Arc::ptr_eq(&settled, &session.shared_report()), "nothing re-ran, so nothing was merged");
}

struct Slow;

impl UnitSource for Slow {
    type Document = Doc;

    fn units(document: &Doc) -> Vec<CheckUnit<Doc>> {
        let mut rows = Rows::<Doc>::new(["gamma"]).global(|doc: &Doc| vec![result("global", doc.gamma, 4.0)]);
        for (index, member) in document.members.iter().enumerate() {
            let id = member.id.clone();
            rows = if index % 4 == 0 {
                rows.slow("member", "members", index, &member.id, CostTier::T2, &[], move |doc: &Doc, progress, token| {
                    for step in 0..50 {
                        if token.is_cancelled() {
                            return Vec::new();
                        }
                        progress.report(step as f32 / 50.0);
                        std::thread::sleep(std::time::Duration::from_millis(2));
                    }
                    vec![result(&id, doc.members[index].load * doc.gamma, 100.0)]
                })
            } else {
                rows.row("member", "members", index, &member.id, CostTier::T0, &[], move |doc: &Doc| vec![result(&id, doc.members[index].load * doc.gamma, 100.0)])
            };
        }
        rows.finish()
    }
}

#[test]
fn rows_scope_addresses_by_position_and_duplicate_ids_get_distinct_units() {
    assert!(Scope::All.admits("members", 3) && Scope::All.globals());
    assert!(!Scope::Globals.admits("members", 0) && Scope::Globals.globals());
    assert!(Scope::Row("members", 1).admits("members", 1) && !Scope::Row("members", 1).admits("members", 2) && !Scope::Row("members", 1).globals());
    let mut document = base();
    document.members[1].id = document.members[0].id.clone();
    let ids: HashSet<_> = Slow::units(&document).into_iter().map(|unit| unit.id).collect();
    assert_eq!(ids.len(), Slow::units(&document).len());
}

#[test]
fn global_and_part_units_with_declared_reads_depend_on_those_reads_only() {
    let units = Rows::<Doc>::new(["gamma"]).global_reading(&["gamma"], |doc: &Doc| vec![result("global", doc.gamma, 4.0)]).part_reading("sections-part", &["sections"], |doc: &Doc| vec![result("sections-part", doc.sections.len() as f64, 4.0)]).finish();
    assert_eq!(units.len(), 2);
    assert!(units[0].reads.covers("gamma") && !units[0].reads.overlaps("label") && !units[0].reads.overlaps("members.0.load"));
    assert!(units[1].reads.covers("sections.1.capacity") && !units[1].reads.overlaps("gamma"));
    let whole = Rows::<Doc>::new(["gamma"]).global(|doc: &Doc| vec![result("global", doc.gamma, 4.0)]).finish();
    assert!(whole[0].reads.overlaps("label"), "the plain global unit still reads the whole document");
}

#[test]
fn background_worker_settles_slow_units_and_equals_the_full_evaluation() {
    let shared = Arc::new(SharedEvaluation::<Slow>::new(Doc::default()));
    let worker = shared.commit_background(base(), &ChangedSet::all(), &[]);
    assert_eq!(worker.join(), RunOutcome::Completed);
    assert!(shared.settled());
    assert_eq!(*shared.report_now(), evaluate_units::<Slow>(&base()));
    assert!(shared.background(&base()).is_none());
}

#[test]
fn the_report_is_readable_while_the_worker_runs_and_the_edit_cancels_it() {
    let shared = Arc::new(SharedEvaluation::<Slow>::new(Doc::default()));
    let worker = shared.commit_background(base(), &ChangedSet::all(), &[]);
    let partial = shared.report_now();
    assert!(partial.checks.len() <= evaluate_units::<Slow>(&base()).checks.len());
    let mut edited = base();
    edited.members[1].load += 5.0;
    let latest = shared.commit(edited.clone(), &ChangedSet::at(["members.1.load"], vec![]), &[], &CancelToken::never());
    worker.join();
    assert_eq!(*latest, evaluate_units::<Slow>(&edited));
    assert_eq!(*shared.report_for(&edited, &CancelToken::never()), evaluate_units::<Slow>(&edited));
    assert!(shared.settled());
}

#[test]
fn cancelling_a_background_run_keeps_finished_units_and_leaves_the_rest_stale() {
    let shared = Arc::new(SharedEvaluation::<Slow>::new(Doc::default()));
    let worker = shared.commit_background(base(), &ChangedSet::all(), &[]);
    shared.cancel_handle().cancel();
    assert_eq!(worker.join(), RunOutcome::Cancelled);
    assert!(!shared.settled());
    assert!(shared.progress().cancelled);
    assert_eq!(*shared.report_for(&base(), &CancelToken::never()), evaluate_units::<Slow>(&base()));
}

/// 🧷️ The session is shared by every caller of a family: a `cancel` of the live paint never truncates the report of a synchronous commit or `report_for` of another caller, and a narrow changed set relative to the caller's previous document never serves a unit that an interleaved `report_for` of another document left stale.
#[test]
fn a_concurrent_cancel_of_the_shared_handle_never_truncates_a_commit_or_a_report() {
    let shared = Arc::new(SharedEvaluation::<Slow>::new(Doc::default()));
    let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let canceller = {
        let (shared, stop) = (shared.clone(), stop.clone());
        std::thread::spawn(move || {
            while !stop.load(std::sync::atomic::Ordering::Acquire) {
                shared.cancel_handle().cancel();
                std::thread::yield_now();
            }
        })
    };
    for round in 0..6 {
        let mut edited = base();
        edited.members[1].load += f64::from(round);
        let committed = shared.commit(edited.clone(), &ChangedSet::at(["members.1.load"], vec![]), &[], &CancelToken::never());
        assert_eq!(*committed, evaluate_units::<Slow>(&edited), "round {round}: commit (a changed set relative to the caller's previous document, not the session's)");
        let mut other = base();
        other.members[0].load += f64::from(round) + 0.5;
        assert_eq!(*shared.report_for(&other, &CancelToken::never()), evaluate_units::<Slow>(&other), "round {round}: report_for");
    }
    stop.store(true, std::sync::atomic::Ordering::Release);
    canceller.join().expect("the canceller thread ends");
}

/// ⏱️ One window's long evaluation holds only its own session: the report of another document is served at once, never behind the slow one, and a cancel of the shared handle does not wait for the session lock.
#[test]
fn a_slow_evaluation_of_one_document_never_delays_the_report_of_another() {
    let pool = Arc::new(SessionPool::<Slow>::new());
    let started = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let mut slow = base();
    slow.members = (0..40).map(|i| Member { id: format!("m{i}"), section: "s0".into(), load: 10.0 + f64::from(i) }).collect();
    let worker = {
        let (pool, started, slow) = (pool.clone(), started.clone(), slow.clone());
        std::thread::spawn(move || {
            let session = pool.session_of("window:slow", Doc::default);
            started.store(true, std::sync::atomic::Ordering::Release);
            let begun = std::time::Instant::now();
            let report = session.report_for(&slow, &CancelToken::never());
            (begun.elapsed(), report)
        })
    };
    while !started.load(std::sync::atomic::Ordering::Acquire) {
        std::thread::yield_now();
    }
    std::thread::sleep(std::time::Duration::from_millis(50));
    let quick = Doc { members: Vec::new(), ..base() };
    let begun = std::time::Instant::now();
    let report = pool.session_of("window:quick", Doc::default).report_for(&quick, &CancelToken::never());
    let waited = begun.elapsed();
    assert_eq!(*report, evaluate_units::<Slow>(&quick));
    let cancelled = std::time::Instant::now();
    pool.cancel("window:slow");
    assert!(cancelled.elapsed() < std::time::Duration::from_millis(100), "a cancel never waits for the session lock held by a running evaluation");
    let (slow_took, slow_report) = worker.join().expect("the slow evaluation ends");
    assert!(slow_took > std::time::Duration::from_millis(500), "the slow document really is slow ({slow_took:?}); the bound below is only meaningful then");
    assert!(waited < std::time::Duration::from_millis(250), "the report of another document waited {waited:?} behind a {slow_took:?} evaluation");
    let _ = slow_report;
}

/// 🖼️ Windows on different documents never evict each other: each owner leases its own session by its key, whatever another owner painted in between, and the repaint of an unchanged document re-runs nothing.
#[test]
fn two_owners_on_different_documents_keep_their_own_retained_evaluation() {
    let pool = SessionPool::<Slow>::new();
    let (a, mut b) = (base(), base());
    b.gamma += 0.5;
    let settled_a = pool.session_of("window:a", Doc::default).report_for(&a, &CancelToken::never());
    pool.session_of("window:b", Doc::default).report_for(&b, &CancelToken::never());
    let (for_a, for_b) = (pool.session_of("window:a", Doc::default), pool.session_of("window:b", Doc::default));
    assert!(!Arc::ptr_eq(&for_a, &for_b), "each owner reads its own session");
    assert!(Arc::ptr_eq(&pool.session_of("window:a", Doc::default), &for_a), "the repaint of A after B's paint reads A's session again");
    assert!(Arc::ptr_eq(&settled_a, &for_a.report_now()), "with its memoised report, nothing re-run");
    assert_eq!(*for_b.report_now(), evaluate_units::<Slow>(&b));
}

/// 🪟️ Two owners on the same document do not displace each other, cancelling one owner never reaches the other and closing a window drops its session.
#[test]
fn owners_cancel_and_retire_independently_and_the_pool_stays_bounded() {
    let pool = SessionPool::<Slow>::new();
    let one = pool.session_of("window:one", Doc::default);
    let two = pool.session_of("window:two", Doc::default);
    one.report_for(&base(), &CancelToken::never());
    two.report_for(&base(), &CancelToken::never());
    pool.cancel("window:one");
    assert!(two.report_for(&base(), &CancelToken::never()).checks.len() == evaluate_units::<Slow>(&base()).checks.len());
    assert!(pool.peek("window:one").is_some());
    pool.retire("window:one");
    assert!(pool.peek("window:one").is_none() && pool.peek("window:two").is_some());
    for index in 0..SessionPool::<Slow>::MAX_OWNERS * 2 {
        pool.session_of(&format!("window:{index}"), Doc::default);
    }
    assert!(pool.len() <= SessionPool::<Slow>::MAX_OWNERS);
}

/// 🛑️ The caller's own token does stop its commit: the unfinished slow units stay stale, and a later settle completes them.
#[test]
fn cancelling_the_callers_own_token_stops_its_commit_and_its_report() {
    let shared = Arc::new(SharedEvaluation::<Slow>::new(Doc::default()));
    let handle = CancelHandle::default();
    let token = handle.token();
    handle.cancel();
    let mut edited = base();
    edited.members[0].load += 3.0;
    let truncated = shared.commit(edited.clone(), &ChangedSet::all(), &[], &token);
    assert_ne!(*truncated, evaluate_units::<Slow>(&edited), "a cancelled commit leaves the slow units unfinished");
    assert!(!shared.settled());
    assert_ne!(*shared.report_for(&edited, &token), evaluate_units::<Slow>(&edited), "a cancelled report stays partial");
    assert_eq!(*shared.report_for(&edited, &CancelToken::never()), evaluate_units::<Slow>(&edited));
    assert!(shared.settled());
}

#[test]
fn a_summary_aggregates_the_merged_unit_results_after_the_fold() {
    struct Summed;

    impl UnitSource for Summed {
        type Document = Doc;

        fn units(document: &Doc) -> Vec<CheckUnit<Doc>> {
            Mock::units(document)
        }

        fn references(document: &Doc) -> Vec<EntityEdge> {
            Mock::references(document)
        }

        fn summarise(_document: &Doc, report: &CheckReport) -> Vec<CheckResult> {
            vec![result("summary", report.checks.len() as f64, 100.0)]
        }
    }

    let full = evaluate_units::<Summed>(&base());
    assert_eq!(full.checks.last().map(|c| c.id.as_str()), Some("summary"));
    let mut session = EvaluationSession::<Summed>::open(base());
    let plan = session.plan(&ChangedSet::all(), &[], session.token());
    session.run(&plan, &mut |_| {});
    assert_eq!(session.report(), &full);
}

#[test]
fn repeated_catch_ups_never_restart_a_running_worker_and_settle_to_the_full_evaluation() {
    let shared = Arc::new(SharedEvaluation::<Slow>::new(Doc::default()));
    let first = shared.background(&base()).expect("first catch-up starts a worker");
    assert!(shared.background(&base()).is_none());
    assert_eq!(first.join(), RunOutcome::Completed);
    assert!(shared.settled() && shared.background(&base()).is_none());
    assert_eq!(*shared.report_now(), evaluate_units::<Slow>(&base()));
}

crate::live_report!(mod live_slow(Doc) = Slow);

#[test]
fn a_responsive_paint_returns_within_its_budget_and_a_later_one_is_the_full_evaluation() {
    let budget = std::time::Duration::from_millis(5);
    let started = std::time::Instant::now();
    let request = LiveRequest::new("window:slow-paint", CancelToken::never());
    let (partial, settled) = live_slow::responsive(&base(), budget, &request);
    assert!(!settled, "three slow units of 100 ms cannot finish inside 5 ms");
    assert!(started.elapsed() < std::time::Duration::from_millis(90), "a paint never waits for the slow units");
    assert!(partial.checks.len() < evaluate_units::<Slow>(&base()).checks.len());
    assert!(live_slow::progress(request.owner()).total > 0);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while !live_slow::settled(request.owner()) && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let (full, settled) = live_slow::responsive(&base(), budget, &request);
    assert!(settled);
    assert_eq!(*full, evaluate_units::<Slow>(&base()));
    assert_eq!(full, live_slow::report(&base(), &request));
    assert!(live_slow::report_now(request.owner()).checks.len() == full.checks.len());
    live_slow::retire(request.owner());
    assert!(live_slow::report_now(request.owner()).checks.is_empty(), "a retired owner holds no session");
}

static WHOLE_CONVERSIONS: AtomicUsize = AtomicUsize::new(0);

#[derive(Clone)]
struct Counting(Doc);

impl ToValue for Counting {
    fn to_value(&self) -> DslValue {
        WHOLE_CONVERSIONS.fetch_add(1, Ordering::SeqCst);
        self.0.to_value()
    }

    fn value_at_path(&self, path: &[&str]) -> Result<DslValue, semio_framework_value::ValueError> {
        self.0.value_at_path(path)
    }

    fn value_key_at_path(&self, path: &[&str], index: usize) -> Result<String, semio_framework_value::ValueError> {
        self.0.value_key_at_path(path, index)
    }
}

#[test]
fn the_shared_reads_come_from_the_field_names_without_converting_the_document() {
    let counted = Counting(base());
    let units = Rows::<Counting>::except(&counted, &["sections", "members"]).row("members", "members", 0, "m0", CostTier::T0, &[], |_| Vec::new()).finish();
    assert_eq!(WHOLE_CONVERSIONS.load(Ordering::SeqCst), 0, "no whole value tree is built to list the field names");
    let DslValue::Object(entries) = base().to_value() else { panic!("a document is an object") };
    let by_tree: Vec<String> = entries.into_iter().map(|(key, _)| key).filter(|key| key != "sections" && key != "members").chain(["members.0".to_owned()]).collect();
    assert_eq!(units[0].reads.paths(), by_tree.as_slice(), "the same shared reads as the whole-tree reading");
}

static METERED_CONVERSIONS: AtomicUsize = AtomicUsize::new(0);

#[derive(Clone, Debug, PartialEq)]
struct Metered(Doc);

impl ToValue for Metered {
    fn to_value(&self) -> DslValue {
        METERED_CONVERSIONS.fetch_add(1, Ordering::SeqCst);
        self.0.to_value()
    }

    fn value_at_path(&self, path: &[&str]) -> Result<DslValue, semio_framework_value::ValueError> {
        self.0.value_at_path(path)
    }

    fn value_key_at_path(&self, path: &[&str], index: usize) -> Result<String, semio_framework_value::ValueError> {
        self.0.value_key_at_path(path, index)
    }
}

impl FromValue for Metered {
    fn from_value(value: DslValue) -> Result<Self, semio_framework_value::ValueError> {
        Doc::from_value(value).map(Metered)
    }
}

struct MeteredSource;

impl UnitSource for MeteredSource {
    type Document = Metered;

    fn units(document: &Metered) -> Vec<CheckUnit<Metered>> {
        Rows::<Metered>::except(document, &["sections", "members"]).global(|document: &Metered| vec![result("global", document.0.gamma, 4.0)]).finish()
    }
}

#[test]
fn the_session_and_every_other_reader_of_one_revision_convert_the_document_once() {
    let document = Metered(base());
    let session = EvaluationSession::<MeteredSource>::open(document.clone());
    let tree = shared_value_tree(&document);
    let again = shared_value_tree(&document.clone());
    assert_eq!(METERED_CONVERSIONS.load(Ordering::SeqCst), 1, "opening the session (units and merge included) and two further readers convert once");
    assert!(Arc::ptr_eq(&tree, &again));
    assert_eq!(*tree, base().to_value(), "the shared tree is the plain conversion");
    assert_eq!(session.document(), &document);
    let mut edited = document.clone();
    edited.0.gamma += 0.1;
    let next = shared_value_tree(&edited);
    assert!(!Arc::ptr_eq(&tree, &next) && *next == edited.0.to_value(), "an edit is a new revision with its own tree");
    assert!(Arc::ptr_eq(&tree, &shared_value_tree(&document)), "the previous revision is still served, committed and preview documents alternate");
}

#[test]
fn a_gate_is_computed_once_for_all_units_of_a_list_and_every_list_has_its_own() {
    let calls = Arc::new(AtomicUsize::new(0));
    let gate = Gate::<usize>::new();
    let other_unit = gate.clone();
    let counter = calls.clone();
    assert_eq!(*gate.get(|| { counter.fetch_add(1, Ordering::SeqCst); 7 }), 7);
    assert_eq!(*other_unit.get(|| 9), 7, "a clone of the gate shares the one verdict");
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(*Gate::<usize>::default().get(|| 9), 9, "the unit list of another revision computes its own verdict");
}

#[test]
fn global_and_part_units_read_the_shared_paths_plus_only_the_collections_they_declare() {
    let units = Rows::<Doc>::except(&base(), &["sections", "members"])
        .global_sharing(&["members.*.id"], |doc: &Doc| vec![result("global", doc.gamma, 4.0)])
        .part_sharing("verdict", &["sections"], |doc: &Doc| vec![result("verdict", doc.gamma, 4.0)])
        .finish();
    assert_eq!(units[0].reads.paths(), ["gamma", "label", "members.*.id"]);
    assert_eq!(units[1].reads.paths(), ["gamma", "label", "sections"]);
    assert!(units[0].reads.covers("members.7.id") && !units[0].reads.overlaps("members.7.load") && !units[0].reads.overlaps("sections"), "a member load drag leaves the global unit clean");
    assert!(units[1].reads.overlaps("sections.2.capacity") && !units[1].reads.overlaps("members"), "the part unit follows its collection only");
}

#[derive(Clone, PartialEq, Default, value_derive::ToValue, value_derive::FromValue)]
struct DeferredDocument {
    value: u32,
}

struct DeferredSource;

impl UnitSource for DeferredSource {
    type Document = DeferredDocument;

    fn units(_: &DeferredDocument) -> Vec<CheckUnit<DeferredDocument>> {
        (0..3).map(|index| CheckUnit::new(UnitId::new("deferred", &index.to_string()), vec![], ReadSet::new(["value"]), CostTier::T2, |_: &DeferredDocument| Vec::new())).collect()
    }
}

/// ⚖️ LAW: a paint that cannot finish leaves its run to the deferred work, which settles it without another paint.
#[test]
fn a_run_longer_than_one_paint_is_finished_by_deferred_work() {
    use semio_framework_job::deferred::{advance_deferred_work, deferred_work_pending, take_deferred_read};
    let document = DeferredDocument { value: 1 };
    let shared = Arc::new(SharedEvaluation::<DeferredSource>::new(DeferredDocument::default()));
    assert!(!shared.step_background(&document, std::time::Duration::ZERO));
    shared.defer_unsettled();
    assert!(take_deferred_read() && deferred_work_pending());
    for _ in 0..3 {
        advance_deferred_work(std::time::Duration::ZERO);
    }
    assert!(!deferred_work_pending());
    assert!(shared.settled());
}

/// ⚖️ LAW: once a paint observed a newer revision, the run of the older one gets no further slice.
#[test]
fn a_run_of_an_older_revision_ends_instead_of_sharing_slices() {
    use semio_framework_job::deferred::{advance_deferred_work, deferred_work_pending};
    let source = |generation: u64| EvaluationSource { app_instance_id: 41, generation, canonical_revision: [generation as u8; 32] };
    let older = Arc::new(SharedEvaluation::<DeferredSource>::new(DeferredDocument::default()));
    let newer = Arc::new(SharedEvaluation::<DeferredSource>::new(DeferredDocument::default()));
    assert!(!older.step_background_from_source(&DeferredDocument { value: 1 }, std::time::Duration::ZERO, Some(source(1))).unwrap());
    older.defer_unsettled();
    assert!(!newer.step_background_from_source(&DeferredDocument { value: 2 }, std::time::Duration::ZERO, Some(source(2))).unwrap());
    assert!(advance_deferred_work(std::time::Duration::ZERO));
    assert!(!deferred_work_pending() && !older.settled());
}
