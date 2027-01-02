//! 🧪️ The nest run driven as the tool-run protocol drives it: start, pause, resume, cancel, accept, edits during
//! the run, and undo of the accepted layout. Layouts are judged by an independent axis-parallel rectangle check.

use super::job::{layout_ops, warm_rows};
use super::session::{contradicts, drag_rows, Nest2dNestSession};
use crate::mutations::{inverse_nest2d_mutation, pin_placements::PinPlacements, set_placements::SetPlacements, unpin_placements::UnpinPlacements, unplace_placements::UnplacePlacements, Nest2dMutation};
use crate::schema::snapshot::*;
use semio_framework_pack_json::{from_json_str, JsonMemberPolicy};
use semio_os_kernel::os_dsl::original_receiving::{check_receiving_round_trip, receive_to_completion, ReceivingStock};
use semio_os_kernel::OpBinary;
use std::sync::Arc;

/// 📏️ The engine's own geometric play in millimetres, rounded up.
const PLAY: f64 = 1e-3;
const FIXTURE: &str = include_str!("../🧫️fixtures/🔣️drag-pin.json");
const PUBLICATION: &str = include_str!("../🧫️fixtures/🔣️publication.json");

fn fixture() -> serde_json::Value {
    serde_json::from_str(FIXTURE).expect("fixture parses")
}

#[test]
fn curve_seed_paid_projection_checks_exact_frame_members() {
    use semio_framework_value::DslValue;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/curve-seed-admission.json")).unwrap();
    for case in fixture["members"].as_array().unwrap() {
        let source = DslValue::Array(vec![DslValue::uint(case["sourceByte"].as_u64().unwrap_or(1)); case["sourceLength"].as_u64().unwrap_or(32) as usize]);
        let provisional = if case.get("provisional").is_none() { Some(DslValue::Bool(false)) } else { None };
        let phase = DslValue::String(case["phase"].as_str().unwrap_or("done").into());
        let result = match case.get("result") {
            None => Some(DslValue::Object(Vec::new())),
            Some(result) if result.is_array() => Some(DslValue::Array(Vec::new())),
            _ => None,
        };
        let actual = crate::curve_fill_source::curve_frame_members_allowed([1; 32], Some(&source), provisional.as_ref(), Some(&phase), result.as_ref());
        assert_eq!(actual, case["allow"].as_bool().unwrap(), "{}", case["name"]);
    }
}

#[test]
fn curve_seed_requires_the_exact_ready_source() {
    use semio_framework_tool_run::{ToolRunId, ToolRunIdentity, ToolRunState};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/curve-seed-admission.json")).unwrap();
    let id = ToolRunId { app_instance_id: 1, run: 7 };
    let mut identity = ToolRunIdentity::new(id, [1; 32]);
    identity.generation = 1;
    for case in fixture["cases"].as_array().unwrap() {
        let byte = |name: &str| case[name].as_u64().unwrap_or(1) as u8;
        let mut payload = identity;
        payload.id.run = case["payloadRun"].as_u64().unwrap_or(7);
        payload.generation = case["payloadGeneration"].as_u64().unwrap_or(1) as u32;
        payload.base_revision = [byte("payloadRevision"); 32];
        let view = super::Nest2dRunView { source_revision: Some([byte("frameRevision"); 32]), linear_provisional: case["provisional"].as_bool().unwrap_or(false), phase: case["phase"].as_str().unwrap().into(), linear: case["linear"].as_bool().unwrap_or(true).then(Default::default), ..Default::default() };
        let state = ToolRunState::parse(&case["state"].as_str().unwrap().to_ascii_lowercase()).unwrap();
        let result = crate::curve_fill_source::curve_seed_allowed(case["tool"].as_str().unwrap_or("nest"), state, identity, Some((payload, case["complete"].as_bool().unwrap_or(true))), [byte("expectedRevision"); 32], &view);
        assert_eq!(result, case["allow"].as_bool().unwrap(), "{}", case["name"]);
    }
}

fn decode<T: semio_framework_value::FromValue>(value: &serde_json::Value) -> T {
    from_json_str(&value.to_string(), JsonMemberPolicy::Reject).expect("fixture decodes")
}

fn base() -> Nest2dSnapshot {
    decode(&fixture()["base"])
}

fn apply(document: &Nest2dSnapshot, mutation: &Nest2dMutation) -> Nest2dSnapshot {
    semio_os_kernel::apply_mutation(document, mutation).map(|(state, _)| state).expect("mutation applies")
}

fn work(session: &mut Nest2dNestSession, quanta: u32) {
    for _ in 0..quanta {
        if session.is_exhausted() {
            break;
        }
        session.step(&mut || true);
    }
}

fn start(document: &Nest2dSnapshot) -> Nest2dNestSession {
    Nest2dNestSession::new(Arc::new(document.clone()), &[])
}

fn accept(document: &Nest2dSnapshot, session: &Nest2dNestSession) -> (Nest2dSnapshot, Vec<Nest2dMutation>) {
    let rows = session.best_rows();
    assert!(!contradicts(document, &rows), "the published rows contradict the document");
    let mutation = Nest2dMutation::SetPlacements(SetPlacements { placements: rows });
    let inverse = inverse_nest2d_mutation(document, &mutation).expect("inverse");
    (apply(document, &mutation), inverse)
}

fn rectangle(document: &Nest2dSnapshot, row: &Nest2dPlacement) -> [f64; 4] {
    let part = document.parts.iter().find(|part| part.id == row.part_id).expect("part");
    let mut bounds = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
    for point in std::iter::once(part.outline.start).chain(part.outline.segments.iter().map(Nest2dSegment::to)) {
        let (sin, cos) = row.pose.angle.to_radians().sin_cos();
        let x = point[0] * cos - point[1] * sin + row.pose.x;
        let y = point[0] * sin + point[1] * cos + row.pose.y;
        bounds = [bounds[0].min(x), bounds[1].min(y), bounds[2].max(x), bounds[3].max(y)];
    }
    bounds
}

fn assert_disjoint(document: &Nest2dSnapshot, rows: &[Nest2dPlacement]) {
    for (index, a) in rows.iter().enumerate() {
        let first = rectangle(document, a);
        assert!(first[0] >= -PLAY && first[1] >= -PLAY && first[2] <= 120.0 + PLAY && first[3] <= 60.0 + PLAY, "{a:?} leaves the sheet");
        for b in &rows[index + 1..] {
            let second = rectangle(document, b);
            let apart = a.stock_copy != b.stock_copy || first[2] <= second[0] + PLAY || second[2] <= first[0] + PLAY || first[3] <= second[1] + PLAY || second[3] <= first[1] + PLAY;
            assert!(apart, "{a:?} overlaps {b:?}");
        }
    }
}

fn row(rows: &[Nest2dPlacement], part: &str, copy: u32) -> Option<Nest2dPlacement> {
    rows.iter().find(|row| row.part_id == part && row.copy == copy).cloned()
}

fn play(document: &mut Nest2dSnapshot, session: &mut Nest2dNestSession) {
    for event in fixture()["events"].as_array().expect("events") {
        if let Some(quanta) = event["work"].as_u64() {
            work(session, quanta as u32);
        } else if let Some(held) = event.get("hold") {
            let held: Vec<Nest2dMutation> = held.as_array().expect("leaves").iter().map(decode).collect();
            session.hold(drag_rows(&held.iter().collect::<Vec<_>>()));
        } else {
            for mutation in event["commit"].as_array().expect("commit") {
                *document = apply(document, &decode(mutation));
            }
            session.rebind(Arc::new(document.clone()));
        }
    }
}

#[test]
fn labels_preserve_retained_setup_and_running_solver() {
    let mut document = base();
    let mut session = Nest2dNestSession::new_retained(Arc::new(document.clone()), &[]);
    session.step(&mut || true);
    let before = session.preparation_progress().unwrap();
    document.parts[0].label = Some("part label".into());
    document.stock[0].label = Some("stock label".into());
    let head = Arc::new(document.clone());
    session.rebind(Arc::clone(&head));
    assert!(session.has_pending_base());
    session.step(&mut || true);
    assert!(!session.has_pending_base());
    assert!(Arc::ptr_eq(session.base(), &head));
    assert!(session.preparation_progress().is_some_and(|units| units > before));
    while !session.warm_replay_preparing() && session.preparation_progress().is_some() { session.step(&mut || true); }
    assert!(session.warm_replay_preparing());
    let before = session.preparation_progress().unwrap();
    document.parts[0].label = Some("changed again".into());
    session.rebind(Arc::new(document.clone()));
    session.step(&mut || true);
    assert!(session.preparation_progress().is_none_or(|units| units > before));
    while session.preparation_progress().is_some() { session.step(&mut || true); }
    work(&mut session, 10);
    let before = session.metrics().work_units;
    document.stock[0].label = Some("new sheet".into());
    let head = Arc::new(document.clone());
    session.rebind(Arc::clone(&head));
    session.step(&mut || true);
    assert!(Arc::ptr_eq(session.base(), &head));
    assert!(session.metrics().work_units >= before);
}

#[test]
fn live_search_limit_keeps_planar_preparation_and_search_progress() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/live-search-work-limit.json")).unwrap();
    let mut document = base();
    document.rules.work_limit = cases[0]["limit"].as_u64();
    let mut session = Nest2dNestSession::new_retained(Arc::new(document.clone()), &[]);
    session.step(&mut || true);
    let initial_preparation = session.preparation_progress().unwrap();
    document.rules.work_limit = cases[1]["limit"].as_u64();
    session.rebind(Arc::new(document.clone()));
    session.step(&mut || true);
    assert!(!session.has_pending_base());
    assert!(session.preparation_progress().is_none_or(|units| units >= initial_preparation));

    document.rules.work_limit = cases[0]["limit"].as_u64();
    session.rebind(Arc::new(document.clone()));
    work(&mut session, 10_000);
    assert!(session.is_exhausted());
    let consumed = session.metrics().work_units;
    let iterations = session.metrics().iterations;
    assert!(consumed >= document.rules.work_limit.unwrap());
    for case in cases.as_array().unwrap().iter().skip(1) {
        let before = session.metrics().work_units;
        let before_iterations = session.metrics().iterations;
        let layout = session.best_rows();
        document.rules.work_limit = case["limit"].as_u64();
        let head = Arc::new(document.clone());
        session.rebind(Arc::clone(&head));
        session.step(&mut || true);
        assert!(Arc::ptr_eq(session.base(), &head));
        assert!(session.preparation_progress().is_none());
        assert_eq!(!session.is_exhausted(), case["continueSearch"].as_bool().unwrap());
        assert!(session.metrics().work_units >= before);
        if session.is_exhausted() {
            assert_eq!(session.metrics().work_units, before);
            assert_eq!(session.best_rows(), layout);
        } else {
            assert!(session.metrics().iterations > before_iterations);
        }
    }
    assert!(session.metrics().iterations > iterations);
}

#[test]
fn the_fixture_ends_with_the_pin_kept_and_everything_placed() {
    let mut document = base();
    let mut session = start(&document);
    play(&mut document, &mut session);
    let expected = fixture()["expected"].clone();
    let rows = session.best_rows();
    let pinned: Vec<Nest2dPlacement> = expected["pinned"].as_array().expect("pinned").iter().map(decode).collect();
    for pin in &pinned {
        assert_eq!(row(&rows, &pin.part_id, pin.copy).as_ref(), Some(pin));
    }
    assert_eq!(rows.len() as u64, expected["placed"].as_u64().expect("placed"));
    assert_eq!(session.unplaced().len() as u64, expected["unplaced"].as_u64().expect("unplaced"));
    assert_disjoint(&document, &rows);
}

#[test]
fn construction_gives_the_layout_of_the_fixture() {
    let mut session = start(&base());
    let constructed = &fixture()["constructed"];
    work(&mut session, constructed["work"].as_u64().expect("work units") as u32);
    let expected: Vec<Nest2dPlacement> = constructed["layout"].as_array().expect("layout").iter().map(decode).collect();
    let rows = session.best_rows();
    assert_eq!(rows.len(), expected.len());
    for (row, want) in rows.iter().zip(&expected) {
        assert_eq!((row.key(), row.stock_copy), (want.key(), want.stock_copy));
        assert!((row.pose.x - want.pose.x).abs() < 1e-3 && (row.pose.y - want.pose.y).abs() < 1e-3, "{row:?} is not at {want:?}");
    }
    assert_disjoint(&base(), &rows);
}

#[test]
fn the_same_events_give_the_same_layout() {
    let run = || {
        let mut document = base();
        let mut session = start(&document);
        play(&mut document, &mut session);
        session.best_rows()
    };
    assert_eq!(run(), run());
}

#[test]
fn starting_places_copies_one_small_step_at_a_time() {
    let mut session = start(&base());
    assert!(!session.is_exhausted());
    assert!(session.step(&mut || true));
    let first = session.live_rows().len();
    assert!(first >= 1 && first < 4);
    work(&mut session, 100);
    assert_eq!(session.best_rows().len(), 4);
}

#[test]
fn retained_start_yields_retargets_and_replays_held_rows() {
    let mut document = base();
    let mut session = Nest2dNestSession::new_retained(Arc::new(document.clone()), &[]);
    assert_eq!(session.preparation_progress(), Some(0));
    assert!(!session.is_exhausted());
    session.step(&mut || true);
    assert_eq!(session.preparation_progress(), Some(1));
    let held = Nest2dPlacement { part_id: "square".into(), copy: 0, stock_id: "sheet".into(), stock_copy: 0, pose: Nest2dPose { x: 70.0, y: 0.0, angle: 0.0, mirrored: false }, pinned: false };
    session.hold(vec![held.clone()]);
    document.parts[0].priority += 1;
    session.rebind(Arc::new(document.clone()));
    session.step(&mut || true);
    assert_eq!(session.preparation_progress(), Some(1));
    assert_eq!(row(&session.live_rows(), "square", 0), Some(held.clone()));
    session.hold(vec![held.clone()]);
    session.step(&mut || true);
    assert_eq!(session.preparation_progress(), Some(2));
    for _ in 0..128 {
        if session.preparation_progress().is_none() { break; }
        session.step(&mut || true);
    }
    assert_eq!(session.preparation_progress(), None);
    assert_eq!(session.refusal(), None);
    assert_eq!(row(&session.live_rows(), "square", 0), Some(held));
    assert_eq!(row(&session.best_rows(), "square", 0), None);
    session.hold(Vec::new());
    work(&mut session, 100);
    assert!(session.best_rows().iter().any(|row| row.part_id == "square" && row.copy == 0));
    assert_disjoint(&document, &session.best_rows());
}

#[test]
fn a_paused_run_keeps_its_layout_and_resumes_to_the_same_result() {
    let mut paused = start(&base());
    work(&mut paused, 1);
    let shown = paused.live_rows();
    assert_eq!(paused.live_rows(), shown);
    work(&mut paused, 100);
    let mut straight = start(&base());
    work(&mut straight, 100);
    assert_eq!(paused.best_rows(), straight.best_rows());
}

#[test]
fn cancelling_leaves_the_document_alone() {
    let document = base();
    let mut session = start(&document);
    work(&mut session, 2);
    drop(session);
    assert_eq!(document, base());
}

#[test]
fn accepting_emits_one_layout_that_one_undo_takes_back() {
    let document = base();
    let mut session = start(&document);
    work(&mut session, 100);
    let (accepted, inverse) = accept(&document, &session);
    assert_eq!(accepted.placements.len(), 4);
    assert_disjoint(&accepted, &accepted.placements);
    let undone = inverse.iter().rev().fold(accepted, |state, mutation| apply(&state, mutation));
    assert_eq!(undone, document);
}

#[test]
fn the_best_so_far_can_be_accepted_before_the_run_ends() {
    let document = base();
    let mut session = start(&document);
    work(&mut session, 1);
    let (accepted, _) = accept(&document, &session);
    assert!(!accepted.placements.is_empty());
    assert_disjoint(&accepted, &accepted.placements);
}

#[test]
fn a_dragged_copy_is_an_obstacle_and_is_not_published() {
    let mut session = start(&base());
    work(&mut session, 100);
    let mut held = row(&session.best_rows(), "square", 0).expect("placed");
    (held.pose.x, held.pose.y) = (0.0, 0.0);
    session.hold(vec![held.clone()]);
    work(&mut session, 100);
    assert_eq!(row(&session.live_rows(), "square", 0), Some(held));
    let mut shown = session.best_rows();
    assert_eq!(row(&shown, "square", 0), None);
    shown.push(row(&session.live_rows(), "square", 0).expect("held"));
    assert_disjoint(&base(), &shown);
}

#[test]
fn a_guarded_part_field_rebind_keeps_a_held_copy() {
    use crate::mutations::change_part::{ChangePart, PartFieldEdit};
    let mut document = base();
    let mut session = start(&document);
    work(&mut session, 100);
    let mut held = row(&session.best_rows(), "square", 0).expect("placed");
    (held.pose.x, held.pose.y) = (0.0, 0.0);
    session.hold(vec![held.clone()]);
    work(&mut session, 1);
    let part = document.parts.iter().find(|part| part.id == held.part_id).unwrap();
    let edit = ChangePart { id: part.id.clone(), edit: PartFieldEdit::Priority { expected: part.priority, replacement: part.priority + 1 } };
    document = apply(&document, &Nest2dMutation::ChangePart(edit));
    session.rebind(Arc::new(document.clone()));
    work(&mut session, 100);
    assert_eq!(row(&session.live_rows(), "square", 0), Some(held));
    assert_eq!(row(&session.best_rows(), "square", 0), None);
}

#[test]
fn an_abandoned_drag_returns_the_copy() {
    let mut session = start(&base());
    work(&mut session, 100);
    let before = row(&session.best_rows(), "square", 0).expect("placed");
    let mut held = before.clone();
    (held.pose.x, held.pose.y) = (90.0, 30.0);
    session.hold(vec![held]);
    work(&mut session, 100);
    session.hold(Vec::new());
    work(&mut session, 100);
    let restored = row(&session.best_rows(), "square", 0).expect("the copy returns to the layout");
    assert_eq!(restored.pinned, before.pinned);
    assert!(crate::inferences::conversion::same_pose(&restored, &before));
}

fn commit(document: &mut Nest2dSnapshot, session: &mut Nest2dNestSession, mutation: Nest2dMutation) -> Vec<Nest2dMutation> {
    let inverse = inverse_nest2d_mutation(document, &mutation).expect("inverse");
    *document = apply(document, &mutation);
    session.rebind(Arc::new(document.clone()));
    work(session, 100);
    inverse
}

fn accepted_run() -> (Nest2dSnapshot, Nest2dNestSession) {
    let document = base();
    let mut session = start(&document);
    work(&mut session, 100);
    let (document, _) = accept(&document, &session);
    let session = start(&document);
    (document, session)
}

#[test]
fn pinning_unpinning_and_undo_follow_the_document() {
    let (mut document, mut session) = accepted_run();
    let key = vec![Nest2dInstanceKey { part_id: "square".into(), copy: 0 }];
    let inverse = commit(&mut document, &mut session, Nest2dMutation::PinPlacements(PinPlacements { keys: key.clone() }));
    let pinned = row(&document.placements, "square", 0).expect("pinned row");
    assert_eq!(row(&session.best_rows(), "square", 0), Some(pinned.clone()));
    for mutation in inverse.into_iter().rev() {
        commit(&mut document, &mut session, mutation);
    }
    assert!(!row(&session.best_rows(), "square", 0).expect("still placed").pinned);
    commit(&mut document, &mut session, Nest2dMutation::PinPlacements(PinPlacements { keys: key.clone() }));
    commit(&mut document, &mut session, Nest2dMutation::UnpinPlacements(UnpinPlacements { keys: key }));
    assert!(!row(&session.best_rows(), "square", 0).expect("still placed").pinned);
    assert_eq!(session.best_rows().len(), 4);
}

#[test]
fn pin_changes_during_a_hold_keep_preview_and_document_poses_separate() {
    let (mut document, mut session) = accepted_run();
    let draft: Nest2dPlacement = decode(&fixture()["events"][1]["hold"][0]["MovePlacements"]["placements"][0]);
    let key = draft.key();
    session.hold(vec![draft.clone()]);
    work(&mut session, 100);
    commit(&mut document, &mut session, Nest2dMutation::PinPlacements(PinPlacements { keys: vec![key.clone()] }));
    assert_eq!(row(&session.live_rows(), &key.part_id, key.copy), Some(Nest2dPlacement { pinned: true, ..draft.clone() }));
    assert_eq!(row(&session.best_rows(), &key.part_id, key.copy), row(&document.placements, &key.part_id, key.copy));
    commit(&mut document, &mut session, Nest2dMutation::UnpinPlacements(UnpinPlacements { keys: vec![key.clone()] }));
    assert_eq!(row(&session.live_rows(), &key.part_id, key.copy), Some(draft));

    session.hold(Vec::new());
    work(&mut session, 100);
    assert!(!row(&session.best_rows(), &key.part_id, key.copy).unwrap().pinned);
}

#[test]
fn an_unplaced_copy_stays_off_and_undo_brings_it_back() {
    let (mut document, mut session) = accepted_run();
    let inverse = commit(&mut document, &mut session, Nest2dMutation::UnplacePlacements(UnplacePlacements { keys: vec![Nest2dInstanceKey { part_id: "panel".into(), copy: 1 }] }));
    assert_eq!(row(&session.best_rows(), "panel", 1), None);
    for mutation in inverse.into_iter().rev() {
        commit(&mut document, &mut session, mutation);
    }
    assert!(row(&session.best_rows(), "panel", 1).is_some());
    assert_disjoint(&document, &session.best_rows());
}

#[test]
fn a_part_added_during_the_run_joins_without_moving_the_picture() {
    let (mut document, mut session) = accepted_run();
    let before = session.best_rows();
    let mut extra = document.parts[0].clone();
    extra.id = "rib".into();
    extra.quantity = 1;
    commit(&mut document, &mut session, Nest2dMutation::CreatePart(crate::mutations::create_part::CreatePart { part: extra, placements: Vec::new(), reservations: Vec::new(), counterpart_sources: Vec::new() }));
    let after = session.best_rows();
    for old in &before {
        assert_eq!(row(&after, &old.part_id, old.copy).as_ref(), Some(old));
    }
    assert!(row(&after, "rib", 0).is_some());
}

#[test]
fn accepting_over_a_moved_pin_is_a_contradiction() {
    let (mut document, mut session) = accepted_run();
    let stale = session.best_rows();
    commit(&mut document, &mut session, Nest2dMutation::PinPlacements(PinPlacements { keys: vec![Nest2dInstanceKey { part_id: "square".into(), copy: 0 }] }));
    assert!(contradicts(&document, &stale));
    assert!(!contradicts(&document, &session.best_rows()));
}

#[test]
fn an_unusable_problem_is_named_and_recovers_with_the_next_edit() {
    let mut empty = base();
    empty.parts.clear();
    let mut session = start(&empty);
    assert!(session.refusal().is_some() && session.is_exhausted());
    session.rebind(Arc::new(base()));
    work(&mut session, 100);
    assert_eq!(session.refusal(), None);
    assert_eq!(session.best_rows().len(), 4);
}

fn large_layout() -> (Nest2dSnapshot, Vec<Nest2dPlacement>, serde_json::Value) {
    let expected: serde_json::Value = serde_json::from_str(PUBLICATION).expect("fixture parses");
    let count = expected["placements"].as_u64().expect("placements") as u32;
    let columns = expected["columns"].as_u64().expect("columns") as u32;
    let pitch = expected["pitch"].as_f64().expect("pitch");
    let part_id = expected["part"].as_str().expect("part").to_owned();
    let mut document = base();
    document.parts.iter_mut().find(|part| part.id == part_id).expect("part").quantity = count;
    let stock_id = document.stock[0].id.clone();
    let rows = (0..count)
        .map(|copy| Nest2dPlacement { part_id: part_id.clone(), copy, stock_id: stock_id.clone(), stock_copy: 0, pose: Nest2dPose { x: f64::from(copy % columns) * pitch, y: f64::from(copy / columns) * pitch, angle: 0.0, mirrored: false }, pinned: false })
        .collect();
    (document, rows, expected)
}

#[test]
fn a_large_layout_is_published_as_small_operations_the_store_receives() {
    let (document, rows, expected) = large_layout();
    let limit = expected["operationBytesMax"].as_u64().expect("limit") as usize;
    let operations = layout_ops(&rows).expect("layout encodes");
    assert!(operations.len() > 1);
    let decoded: Vec<Nest2dMutation> = operations
        .iter()
        .map(|bytes| {
            assert!(bytes.len() <= limit, "{} bytes", bytes.len());
            Nest2dMutation::decode_op(bytes).expect("operation decodes")
        })
        .collect();
    assert!(matches!(decoded[0], Nest2dMutation::SetPlacements(_)));
    assert!(decoded[1..].iter().all(|operation| matches!(operation, Nest2dMutation::MovePlacements(_))));
    check_receiving_round_trip(&decoded).expect("the store receives every operation");
    assert_eq!(warm_rows(&decoded), rows);
    let mut state = document.clone();
    let mut inverses = Vec::new();
    for operation in &decoded {
        inverses.push(inverse_nest2d_mutation(&state, operation).expect("inverse"));
        state = apply(&state, operation);
    }
    assert_eq!(state.placements, rows);
    let undone = inverses.iter().rev().flat_map(|steps| steps.iter().rev()).fold(state, |state, mutation| apply(&state, mutation));
    assert_eq!(undone, document);
}

#[test]
fn a_bare_wire_value_is_not_an_operation_the_store_receives() {
    let (_, rows, expected) = large_layout();
    let operation = Nest2dMutation::SetPlacements(SetPlacements { placements: rows[..1].to_vec() });
    let bare = semio_os_kernel::os_pack::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(&operation));
    let grant = semio_framework_value::RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 24, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 24, maximum_depth: 64 };
    let stock = ReceivingStock { stock: grant, quantum: semio_framework_value::RetainedCloneGrant { maximum_copy_bytes: 1 << 16, ..grant }, fuel: 1 << 20 };
    let refused = receive_to_completion::<Nest2dMutation>(&bare, (0, bare.len()), stock).expect_err("the receiver refuses");
    let message = refused.message();
    assert!(message.contains(expected["bareRefusal"].as_str().expect("refusal")), "{message}");
}


#[test]
fn an_empty_live_candidate_does_not_show_the_earlier_best() {
    let run = super::Nest2dRunView { live: Vec::new(), best: vec![Nest2dPlacement::default()], ..Default::default() };
    assert!(run.displayed_rows().is_empty());
}
#[test]
fn finalized_linear_result_requires_the_same_revision() {
    use semio_framework_tool_run::ToolRunState;
    assert!(super::run_view_allowed(ToolRunState::Running, true, Some([1; 32]), None));
    assert!(super::run_view_allowed(ToolRunState::Running, true, Some([1; 32]), Some([1; 32])));
    assert!(!super::run_view_allowed(ToolRunState::Running, true, Some([1; 32]), Some([2; 32])));
    assert!(!super::run_view_allowed(ToolRunState::Running, false, None, Some([2; 32])));
    assert!(super::run_view_allowed(ToolRunState::Running, false, Some([2; 32]), Some([2; 32])));
    assert!(!super::run_view_allowed(ToolRunState::Running, false, Some([1; 32]), Some([2; 32])));
    assert!(super::run_view_allowed(ToolRunState::Finalized, true, Some([1; 32]), Some([1; 32])));
    assert!(!super::run_view_allowed(ToolRunState::Finalized, true, Some([1; 32]), Some([2; 32])));
    assert!(!super::run_view_allowed(ToolRunState::Finalized, false, None, Some([1; 32])));
}

#[test]
fn reserved_waiting_copy_stays_out_of_the_live_solver_until_released() {
    let mut document = base();
    let key = Nest2dInstanceKey { part_id: document.parts[0].id.clone(), copy: 0 };
    document.placements.retain(|row| row.key() != key);
    document.waiting_reservations.push(key.clone());
    let mut session = start(&document);
    work(&mut session, 200);
    assert!(session.live_rows().iter().all(|row| row.key() != key));
    assert!(session.best_rows().iter().all(|row| row.key() != key));
    document.waiting_reservations.clear();
    session.rebind(Arc::new(document.clone()));
    work(&mut session, 200);
    assert!(session.best_rows().iter().any(|row| row.key() == key));
    document.waiting_reservations.push(key.clone());
    session.rebind(Arc::new(document));
    work(&mut session, 200);
    assert!(session.best_rows().iter().all(|row| row.key() != key));
}

#[test]
fn peer_pin_revokes_an_existing_gesture_until_release() {
    let mut document = base();
    let committed = document.placements[0].clone();
    let mut dragged = committed.clone();
    dragged.pose.x += 20.0;
    let mut session = start(&document);
    session.hold(vec![dragged.clone()]);
    work(&mut session, 1);
    document.placements[0].pinned = true;
    session.rebind(Arc::new(document.clone()));
    session.hold(vec![dragged]);
    work(&mut session, 1);
    assert_eq!(session.live_rows().iter().find(|row| row.key() == committed.key()), Some(&document.placements[0]));
    session.hold(Vec::new());
    work(&mut session, 1);
    assert_eq!(session.best_rows().iter().find(|row| row.key() == committed.key()), Some(&document.placements[0]));
}

#[test]
fn reserved_copy_can_be_held_but_cancel_restores_exclusion() {
    let mut document = base();
    let held = document.placements.remove(0);
    let key = held.key();
    document.waiting_reservations.push(key.clone());
    let mut session = start(&document);
    session.hold(vec![held.clone()]);
    work(&mut session, 1);
    assert!(session.live_rows().iter().any(|row| row.key() == key));
    assert!(session.best_rows().iter().all(|row| row.key() != key));
    session.hold(Vec::new());
    work(&mut session, 50);
    assert!(session.live_rows().iter().all(|row| row.key() != key));
    assert!(session.best_rows().iter().all(|row| row.key() != key));
}
