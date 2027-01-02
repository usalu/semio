//! 🧪️ The nest run driven as the tool-run protocol drives it: start, pause, resume, cancel, accept, edits during
//! the run, and undo of the accepted layout. Layouts are judged by an independent axis-parallel box check.

use super::job::{layout_ops, warm_rows, LAYOUT_OP_BYTES};
use super::session::{contradicts, drag_rows, Nest3dNestSession};
use super::view::Nest3dViewCache;
use super::TICK_PAYLOAD_SCHEMA;
use semio_framework_pack_json::{from_json_str, to_json_string, JsonMemberPolicy};
use semio_os_kernel::{ColdMutation, Mutation as _};
use semio_s_artifact_nest_3d_mut_any::schema::mutations::create_part::CreatePart;
use semio_s_artifact_nest_3d_mut_any::schema::mutations::pin_placements::PinPlacements;
use semio_s_artifact_nest_3d_mut_any::schema::mutations::set_placements::SetPlacements;
use semio_s_artifact_nest_3d_mut_any::schema::mutations::unpin_placements::UnpinPlacements;
use semio_s_artifact_nest_3d_mut_any::schema::mutations::unplace_placements::UnplacePlacements;
use semio_s_artifact_nest_3d_mut_any::schema::mutations::{inverse_nest3d_mutation, Nest3dMutation};
use semio_s_artifact_nest_3d_mut_any::schema::snapshot::*;
use std::sync::Arc;

const FIXTURE: &str = include_str!("../🧫️fixtures/🔣️drag-pin.json");

fn fixture() -> serde_json::Value {
    serde_json::from_str(FIXTURE).expect("fixture parses")
}

fn decode<T: semio_framework_value::FromValue>(value: &serde_json::Value) -> T {
    from_json_str(&value.to_string(), JsonMemberPolicy::Reject).expect("fixture decodes")
}

fn base() -> Nest3dSnapshot {
    decode(&fixture()["base"])
}

fn apply(document: &Nest3dSnapshot, mutation: &Nest3dMutation) -> Nest3dSnapshot {
    let outcome = mutation.diff(document);
    semio_os_kernel::apply_diff_cold(outcome.diff(), document).expect("mutation applies")
}

fn work(session: &mut Nest3dNestSession, units: u32) {
    for _ in 0..units {
        if session.is_exhausted() {
            break;
        }
        session.step(&mut || true);
    }
}

fn start(document: &Nest3dSnapshot) -> Nest3dNestSession {
    Nest3dNestSession::new(Arc::new(document.clone()), &[])
}

#[test]
fn lowering_live_work_limit_preserves_spent_effort_and_avoids_rebuild() {
    let mut document = base();
    document.rules.work_limit = Some(2);
    let mut session = start(&document);
    work(&mut session, 40);
    let before = session.metrics();
    assert!(before.work_units >= 2 && before.unplaced > 0);
    let builds = session.build_count();
    document.rules.work_limit = Some(1);
    document.rules.stall_rounds = Some(8000);
    session.rebind(Arc::new(document));
    session.step(&mut || true);
    assert_eq!(session.build_count(), builds);
    assert_eq!(session.metrics().work_units, before.work_units);
    assert_eq!(session.base().rules.work_limit, Some(1));
}

fn accept(document: &Nest3dSnapshot, session: &Nest3dNestSession) -> (Nest3dSnapshot, Vec<Nest3dMutation>) {
    let rows = session.best_rows();
    assert!(!contradicts(document, &rows), "the published rows contradict the document");
    let mutation = Nest3dMutation::SetPlacements(SetPlacements { placements: rows });
    let inverse = inverse_nest3d_mutation(document, &mutation).expect("inverse");
    (apply(document, &mutation), inverse)
}

fn bounds(document: &Nest3dSnapshot, row: &Placement3d) -> ([f64; 3], [f64; 3]) {
    let Shape3d::Box { width, depth, height } = document.part(&row.part_id).expect("part").shape else { panic!("a box") };
    let Pose3d { x, y, z, qx, qy, qz, qw } = row.pose;
    let turn = |v: [f64; 3]| {
        let t = [2.0 * (qy * v[2] - qz * v[1]), 2.0 * (qz * v[0] - qx * v[2]), 2.0 * (qx * v[1] - qy * v[0])];
        [v[0] + qw * t[0] + qy * t[2] - qz * t[1], v[1] + qw * t[1] + qz * t[0] - qx * t[2], v[2] + qw * t[2] + qx * t[1] - qy * t[0]]
    };
    let far = turn([width, depth, height]);
    let at = [x, y, z];
    ([0, 1, 2].map(|i| at[i] + far[i].min(0.0)), [0, 1, 2].map(|i| at[i] + far[i].max(0.0)))
}

fn assert_disjoint(document: &Nest3dSnapshot, rows: &[Placement3d]) {
    for (index, a) in rows.iter().enumerate() {
        let (min, max) = bounds(document, a);
        assert!((0..3).all(|i| min[i] >= -1e-6 && max[i] <= [100.0, 60.0, 40.0][i] + 1e-6), "{a:?} leaves the bin");
        for b in &rows[index + 1..] {
            let (other_min, other_max) = bounds(document, b);
            assert!(a.container_copy != b.container_copy || (0..3).any(|i| max[i] <= other_min[i] + 1e-6 || other_max[i] <= min[i] + 1e-6), "{a:?} overlaps {b:?}");
        }
    }
}

fn row(rows: &[Placement3d], part: &str, copy: u32) -> Option<Placement3d> {
    rows.iter().find(|row| row.part_id == part && row.copy == copy).cloned()
}

fn key(part: &str, copy: u32) -> Vec<PlacementKey> {
    vec![PlacementKey { part_id: part.into(), copy }]
}

fn play(document: &mut Nest3dSnapshot, session: &mut Nest3dNestSession) {
    for event in fixture()["events"].as_array().expect("events") {
        if let Some(units) = event["work"].as_u64() {
            work(session, units as u32);
        } else if let Some(held) = event.get("hold") {
            let held: Vec<Nest3dMutation> = held.as_array().expect("leaves").iter().map(decode).collect();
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
fn the_fixture_ends_with_the_pin_kept_and_everything_placed() {
    let mut document = base();
    let mut session = start(&document);
    play(&mut document, &mut session);
    let expected = fixture()["expected"].clone();
    let rows = session.best_rows();
    for pin in expected["pinned"].as_array().expect("pinned").iter().map(decode::<Placement3d>) {
        assert_eq!(row(&rows, &pin.part_id, pin.copy), Some(pin));
    }
    assert_eq!(rows.len() as u64, expected["placed"].as_u64().expect("placed"));
    assert_eq!(session.unplaced().len() as u64, expected["unplaced"].as_u64().expect("unplaced"));
    assert_disjoint(&document, &rows);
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
    assert!((1..5).contains(&first));
    work(&mut session, 500);
    assert!(session.is_exhausted());
    assert_eq!(session.best_rows().len(), 5);
}

#[test]
fn a_paused_run_keeps_its_layout_and_resumes_to_the_same_result() {
    let mut paused = start(&base());
    work(&mut paused, 3);
    let shown = paused.live_rows();
    assert_eq!(paused.live_rows(), shown);
    work(&mut paused, 500);
    let mut straight = start(&base());
    work(&mut straight, 503);
    assert_eq!(paused.best_rows(), straight.best_rows());
}

#[test]
fn cancelling_leaves_the_document_alone() {
    let document = base();
    let mut session = start(&document);
    work(&mut session, 8);
    drop(session);
    assert_eq!(document, base());
}

#[test]
fn accepting_emits_one_layout_that_one_undo_takes_back() {
    let document = base();
    let mut session = start(&document);
    work(&mut session, 500);
    let (accepted, inverse) = accept(&document, &session);
    assert_eq!(accepted.placements.len(), 5);
    assert_disjoint(&accepted, &accepted.placements);
    let undone = inverse.iter().rev().fold(accepted, |state, mutation| apply(&state, mutation));
    assert_eq!(undone, document);
}

#[test]
fn the_best_so_far_can_be_accepted_before_the_run_ends() {
    let document = base();
    let mut session = start(&document);
    work(&mut session, 4);
    assert!(!session.is_exhausted());
    let (accepted, _) = accept(&document, &session);
    assert!(!accepted.placements.is_empty());
    assert_disjoint(&accepted, &accepted.placements);
}

#[test]
fn a_dragged_copy_is_an_obstacle_and_is_not_published() {
    let mut session = start(&base());
    work(&mut session, 500);
    let mut held = row(&session.best_rows(), "cube", 0).expect("placed");
    (held.pose.x, held.pose.y, held.pose.z) = (0.0, 0.0, 0.0);
    session.hold(vec![held.clone()]);
    work(&mut session, 500);
    assert_eq!(row(&session.live_rows(), "cube", 0), Some(held.clone()));
    let mut rows = session.best_rows();
    assert_eq!(row(&rows, "cube", 0), None);
    rows.push(held);
    assert_disjoint(&base(), &rows);
}

#[test]
fn an_abandoned_drag_returns_the_copy() {
    let mut session = start(&base());
    work(&mut session, 500);
    let mut held = row(&session.best_rows(), "cube", 0).expect("placed");
    (held.pose.x, held.pose.y) = (80.0, 40.0);
    session.hold(vec![held]);
    work(&mut session, 500);
    session.hold(Vec::new());
    work(&mut session, 500);
    let rows = session.best_rows();
    assert!(!row(&rows, "cube", 0).expect("placed").pinned);
    assert_eq!(rows.len(), 5);
    assert_disjoint(&base(), &rows);
}

fn commit(document: &mut Nest3dSnapshot, session: &mut Nest3dNestSession, mutation: Nest3dMutation) -> Vec<Nest3dMutation> {
    let inverse = inverse_nest3d_mutation(document, &mutation).expect("inverse");
    *document = apply(document, &mutation);
    session.rebind(Arc::new(document.clone()));
    work(session, 500);
    inverse
}

fn accepted_run() -> (Nest3dSnapshot, Nest3dNestSession) {
    let document = base();
    let mut session = start(&document);
    work(&mut session, 500);
    let (document, _) = accept(&document, &session);
    let session = start(&document);
    (document, session)
}

#[test]
fn pinning_unpinning_and_undo_follow_the_document() {
    let (mut document, mut session) = accepted_run();
    let inverse = commit(&mut document, &mut session, Nest3dMutation::PinPlacements(PinPlacements { keys: key("cube", 0) }));
    let pinned = row(&document.placements, "cube", 0).expect("pinned row");
    assert_eq!(row(&session.best_rows(), "cube", 0), Some(pinned));
    for mutation in inverse.into_iter().rev() {
        commit(&mut document, &mut session, mutation);
    }
    assert!(!row(&session.best_rows(), "cube", 0).expect("still placed").pinned);
    commit(&mut document, &mut session, Nest3dMutation::PinPlacements(PinPlacements { keys: key("cube", 0) }));
    commit(&mut document, &mut session, Nest3dMutation::UnpinPlacements(UnpinPlacements { keys: key("cube", 0) }));
    assert!(!row(&session.best_rows(), "cube", 0).expect("still placed").pinned);
    assert_eq!(session.best_rows().len(), 5);
}

#[test]
fn an_unplaced_copy_stays_off_and_undo_brings_it_back() {
    let (mut document, mut session) = accepted_run();
    let original = document.clone();
    let inverse = commit(&mut document, &mut session, Nest3dMutation::UnplacePlacements(UnplacePlacements { keys: key("slab", 1) }));
    assert_eq!(row(&session.best_rows(), "slab", 1), None);
    for mutation in inverse.into_iter().rev() {
        commit(&mut document, &mut session, mutation);
    }
    assert_eq!(document, original);
    assert!(row(&session.best_rows(), "slab", 1).is_some());
}

#[test]
fn a_part_added_during_the_run_joins_without_moving_the_picture() {
    let (mut document, mut session) = accepted_run();
    let before = session.best_rows();
    let mut extra = document.parts[0].clone();
    extra.id = "rib".into();
    extra.quantity = 1;
    document = apply(&document, &Nest3dMutation::CreatePart(CreatePart { part: extra, placements: Vec::new(), counterpart_sources: Vec::new(), reservations: Vec::new() }));
    session.rebind(Arc::new(document.clone()));
    work(&mut session, 1);
    for old in &before {
        assert_eq!(row(&session.best_rows(), &old.part_id, old.copy).as_ref(), Some(old));
    }
    work(&mut session, 500);
    assert!(row(&session.best_rows(), "rib", 0).is_some());
}

#[test]
fn accepting_over_a_moved_pin_is_a_contradiction() {
    let (mut document, mut session) = accepted_run();
    let stale = session.best_rows();
    commit(&mut document, &mut session, Nest3dMutation::PinPlacements(PinPlacements { keys: key("cube", 0) }));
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
    work(&mut session, 500);
    assert_eq!(session.refusal(), None);
    assert_eq!(session.best_rows().len(), 5);
}

#[test]
fn unavailable_mesh_reports_its_target_and_recovers_after_edit() {
    let mut document = base();
    let shape = serde_json::json!({ "kind": "meshChild", "scale": [1.0, 1.0, 1.0], "child": { "childId": "mesh", "target": { "artifactId": "mesh", "dialect": { "artifactKind": "s.stdio.semio", "standard": "v1", "subset": "mesh" } } } });
    document.containers[0].shape = decode(&shape);
    let mut session = start(&document);
    assert_eq!(session.mesh_refusal(), Some((super::REASON_TARGET_MESH_UNAVAILABLE, 1)));
    assert!(session.is_exhausted());
    assert!(contradicts(&document, &[]));
    session.rebind(Arc::new(base()));
    work(&mut session, 500);
    assert_eq!(session.mesh_refusal(), None);
    assert_eq!(session.best_rows().len(), 5);
}

#[test]
fn the_preview_payload_matches_its_schema_members() {
    let mut session = start(&base());
    work(&mut session, 500);
    let view = Nest3dViewCache::default().view(&session);
    let payload: serde_json::Value = serde_json::from_str(&to_json_string(&view)).expect("JSON");
    let schema: serde_json::Value = serde_json::from_str(TICK_PAYLOAD_SCHEMA).expect("schema");
    let members = payload.as_object().expect("object");
    assert!(members.keys().all(|name| schema["properties"].get(name).is_some()));
    assert!(schema["required"].as_array().expect("required").iter().all(|name| members.contains_key(name.as_str().expect("name"))));
    assert!(view.history.len() <= 256 && !view.containers.is_empty() && view.sequence.len() == 5);
}

#[test]
fn a_large_layout_is_published_in_small_operations_that_fold_to_the_whole() {
    let mut document = base();
    document.parts[0].quantity = 600;
    let container = document.containers[0].id.clone();
    let rows: Vec<Placement3d> = (0..600)
        .map(|copy| Placement3d { part_id: document.parts[0].id.clone(), copy, container_id: container.clone(), container_copy: 0, pose: Pose3d { x: f64::from(copy) / 7.0, qw: 1.0, ..Pose3d::default() }, pinned: false })
        .collect();
    let ops = layout_ops(&rows).expect("operations");
    assert!(ops.len() > 1 && ops.iter().all(|op| op.len() <= LAYOUT_OP_BYTES), "{:?}", ops.iter().map(Vec::len).collect::<Vec<_>>());
    let mutations: Vec<Nest3dMutation> = ops.iter().map(|op| semio_os_kernel::OpBinary::decode_op(op).expect("operation decodes")).collect();
    let folded = mutations.iter().fold(document.clone(), |state, mutation| apply(&state, mutation));
    assert_eq!(folded, apply(&document, &Nest3dMutation::SetPlacements(SetPlacements { placements: rows.clone() })));
    assert_eq!(warm_rows(&mutations), folded.placements);
}

#[test]
fn display_only_stock_edits_preserve_setup_and_solver_inputs_restart_it() {
    let mut document = base();
    let mut session = Nest3dNestSession::with_children_preparing(Arc::new(document.clone()), &[], None);
    assert_eq!(session.build_count(), 1);
    session.step(&mut || true);
    let before = session.preparation_progress().unwrap().0;
    document.parts[0].label = Some("new label".into());
    document.parts[0].material = Some("new material".into());
    document.containers[0].label = Some("new target".into());
    document.containers[0].material = Some("new material".into());
    session.rebind(Arc::new(document.clone()));
    session.step(&mut || true);
    assert_eq!(session.build_count(), 1);
    assert!(session.preparation_progress().unwrap().0 > before);
    document.parts[0].mass += 1.0;
    session.rebind(Arc::new(document));
    session.step(&mut || true);
    assert_eq!(session.build_count(), 2);
}

#[test]
fn live_target_model_preparation_yields_and_latest_edit_wins() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/target-preparing.json")).unwrap();
    let document = base();
    let mut session = Nest3dNestSession::with_children_preparing(Arc::new(document.clone()), &[], None);
    while session.preparation_progress().is_some() { session.step(&mut || true); }
    let before = session.metrics().work_units;
    let mut first = document.clone();
    first.containers[0].shape = ContainerShape3d::Box { width: fixture["widths"][0].as_f64().unwrap(), depth: 60.0, height: 40.0 };
    session.rebind(Arc::new(first));
    session.step(&mut || true);
    assert!(session.has_pending_base());
    assert!(session.preparation_progress().is_some());
    assert_eq!(session.metrics().work_units, before);
    let mut latest = document;
    latest.containers[0].shape = ContainerShape3d::Box { width: fixture["widths"][1].as_f64().unwrap(), depth: 60.0, height: 40.0 };
    let latest = Arc::new(latest);
    session.rebind(Arc::clone(&latest));
    let mut turns = 0;
    while session.has_input() { session.step(&mut || true); turns += 1; assert!(turns < 1000); }
    assert!(turns > 1);
    assert!(Arc::ptr_eq(session.base(), &latest));
    assert!(session.refusal().is_none());
}

#[test]
fn changing_target_during_preparation_keeps_the_provisional_warm_layout() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/target-preparing.json")).unwrap();
    let document = base();
    let warm: Placement3d = decode(&fixture["warm"]);
    let mut session = Nest3dNestSession::with_children_preparing(Arc::new(document.clone()), &[warm.clone()], None);
    assert!(session.preparation_progress().is_some());
    for width in fixture["widths"].as_array().unwrap() {
        let mut next = document.clone();
        next.containers[0].shape = ContainerShape3d::Box { width: width.as_f64().unwrap(), depth: 60.0, height: 40.0 };
        session.rebind(Arc::new(next));
        session.step(&mut || true);
        assert!(session.preparation_progress().is_some());
        assert!(session.best_rows().is_empty());
    }
    while session.preparation_progress().is_some() { session.step(&mut || true); }
    assert_eq!(row(&session.best_rows(), &warm.part_id, warm.copy), Some(warm));
}

#[test]
fn target_rebind_during_preparation_keeps_concurrent_committed_placement() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/target-preparing.json")).unwrap();
    let document = base();
    let warm: Placement3d = decode(&fixture["warm"]);
    let mut session = Nest3dNestSession::with_children_preparing(Arc::new(document.clone()), &[warm.clone()], None);
    let mut held = warm.clone();
    held.copy = 1;
    held.pose.x = fixture["heldX"].as_f64().unwrap();
    session.hold(vec![held.clone()]);
    session.step(&mut || true);
    let mut next = document;
    next.containers[0].shape = ContainerShape3d::Box { width: fixture["widths"][0].as_f64().unwrap(), depth: 60.0, height: 40.0 };
    let reserved = PlacementKey { part_id: "slab".into(), copy: 0 };
    next.waiting_reservations.push(reserved.clone());
    let mut committed = warm;
    committed.pose.x = fixture["peerX"].as_f64().unwrap();
    next.placements.push(committed.clone());
    assert_eq!(session.build_count(), 1);
    session.rebind(Arc::new(next));
    session.step(&mut || true);
    assert_eq!(session.build_count(), 2);
    while session.has_input() || session.preparation_progress().is_some() { session.step(&mut || true); }
    assert_eq!(row(&session.best_rows(), &committed.part_id, committed.copy), Some(committed));
    assert!(session.held_rows().any(|row| row == &held));
    assert!(row(&session.best_rows(), &reserved.part_id, reserved.copy).is_none());
}

#[test]
fn target_rebind_preserves_unrelated_warm_rows_when_a_peer_places_another_copy() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/target-preparing.json")).unwrap();
    let document = base();
    let warm: Placement3d = decode(&fixture["warm"]);
    let mut session = Nest3dNestSession::with_children_preparing(Arc::new(document.clone()), &[warm.clone()], None);
    let mut peer = warm.clone();
    peer.copy = 1;
    peer.pose.x = fixture["peerX"].as_f64().unwrap();
    let mut next = document;
    next.containers[0].shape = ContainerShape3d::Box { width: fixture["widths"][0].as_f64().unwrap(), depth: 60.0, height: 40.0 };
    next.placements.push(peer.clone());
    let reserved = PlacementKey { part_id: "slab".into(), copy: 0 };
    next.waiting_reservations.push(reserved.clone());
    session.rebind(Arc::new(next));
    session.step(&mut || true);
    assert_eq!(session.build_count(), 2);
    while session.has_input() || session.preparation_progress().is_some() { session.step(&mut || true); }
    assert_eq!(row(&session.best_rows(), &warm.part_id, warm.copy), Some(warm));
    assert_eq!(row(&session.best_rows(), &peer.part_id, peer.copy), Some(peer));
    assert!(row(&session.best_rows(), &reserved.part_id, reserved.copy).is_none());
}

#[test]
fn held_target_rebinds_the_live_solver_and_cancel_restores_the_head() {
    use super::job::{held_target_shapes, target_preview};
    use semio_s_artifact_nest_3d_mut_any::schema::mutations::resize_container::ResizeContainer;
    let mut document = base();
    document.containers[0].cost = 12.0;
    let head = Arc::new(document.clone());
    let mut target = document.containers[0].clone();
    target.shape = ContainerShape3d::Box { width: 50.0, depth: 60.0, height: 40.0 };
    let mutation = Nest3dMutation::ResizeContainer(ResizeContainer { id: target.id, expected: document.containers[0].shape.clone(), shape: target.shape });
    let shapes = held_target_shapes(&[&mutation]);
    let preview = target_preview(&head, &shapes);
    assert_eq!(preview.containers[0].cost, 12.0);
    assert_ne!(preview.containers[0].shape, head.containers[0].shape);
    let mut conflicting = document.clone();
    conflicting.containers[0].shape = ContainerShape3d::Box { width: 70.0, depth: 60.0, height: 40.0 };
    assert_eq!(target_preview(&Arc::new(conflicting.clone()), &shapes).containers[0].shape, conflicting.containers[0].shape);
    let mut session = start(&head);
    work(&mut session, 500);
    session.rebind(Arc::clone(&preview));
    work(&mut session, 500);
    assert_eq!(session.base().containers[0].shape, preview.containers[0].shape);
    assert!(!contradicts(&preview, &session.best_rows()));
    session.rebind(target_preview(&head, &held_target_shapes(&[])));
    work(&mut session, 500);
    assert_eq!(session.base().containers[0].shape, head.containers[0].shape);
    assert!(!contradicts(&head, &session.best_rows()));
}

#[test]
fn simultaneous_target_axis_holds_reach_the_same_live_preview() {
    use super::job::{held_target_shapes, target_preview};
    use semio_s_artifact_nest_3d_mut_any::schema::mutations::resize_container::ResizeContainer;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/held-target-axes.json")).unwrap();
    let values = |name: &str| -> Vec<f64> { serde_json::from_value(fixture[name].clone()).unwrap() };
    let initial = values("base");
    let expected = values("expected");
    let mut document = base();
    document.containers[0].shape = ContainerShape3d::Box { width: initial[0], depth: initial[1], height: initial[2] };
    let original = document.containers[0].shape.clone();
    let id = document.containers[0].id.clone();
    let width = Nest3dMutation::ResizeContainer(ResizeContainer { id: id.clone(), expected: original.clone(), shape: ContainerShape3d::Box { width: fixture["width"].as_f64().unwrap(), depth: initial[1], height: initial[2] } });
    let depth = Nest3dMutation::ResizeContainer(ResizeContainer { id, expected: original.clone(), shape: ContainerShape3d::Box { width: initial[0], depth: fixture["depth"].as_f64().unwrap(), height: initial[2] } });
    let head = Arc::new(document);
    let preview = target_preview(&head, &held_target_shapes(&[&width, &depth]));
    assert_eq!(preview.containers[0].shape, ContainerShape3d::Box { width: expected[0], depth: expected[1], height: expected[2] });
    let later = Nest3dMutation::ResizeContainer(ResizeContainer { id: head.containers[0].id.clone(), expected: original.clone(), shape: ContainerShape3d::Box { width: 45.0, depth: initial[1], height: initial[2] } });
    assert_eq!(target_preview(&head, &held_target_shapes(&[&width, &later])).containers[0].shape, ContainerShape3d::Box { width: 45.0, depth: initial[1], height: initial[2] });
    let mut session = start(&head);
    work(&mut session, 40);
    session.rebind(Arc::clone(&preview));
    work(&mut session, 40);
    assert_eq!(session.base().containers[0].shape, preview.containers[0].shape);
    let only_depth = target_preview(&head, &held_target_shapes(&[&depth]));
    assert_eq!(only_depth.containers[0].shape, ContainerShape3d::Box { width: initial[0], depth: expected[1], height: initial[2] });
    session.rebind(Arc::clone(&only_depth));
    work(&mut session, 40);
    assert_eq!(session.base().containers[0].shape, only_depth.containers[0].shape);
    assert_eq!(target_preview(&head, &held_target_shapes(&[])).containers[0].shape, original);
    let mut peer = head.as_ref().clone();
    peer.containers[0].shape = ContainerShape3d::Box { width: 70.0, depth: initial[1], height: initial[2] };
    assert_eq!(target_preview(&Arc::new(peer.clone()), &held_target_shapes(&[&width, &depth])).containers[0].shape, ContainerShape3d::Box { width: 70.0, depth: expected[1], height: initial[2] });
}

#[test]
fn held_mesh_scale_rebinds_without_replacing_target_source_or_stock() {
    use super::job::{held_target_shapes, target_preview};
    use semio_s_artifact_nest_3d_mut_any::schema::mutations::scale_mesh_container::ScaleMeshContainer;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../🔨️modules/🧮️problem/🧪️tests/🧫️fixtures/mesh-scale.json")).unwrap();
    let positions: Vec<f64> = serde_json::from_value(fixture["positions"].clone()).unwrap();
    let indices: Vec<u32> = serde_json::from_value(fixture["indices"].clone()).unwrap();
    let scale = serde_json::from_value(fixture["scale"].clone()).unwrap();
    let source_id = mesh_source_id(&positions, &indices);
    let mut document = base();
    let target = &mut document.containers[0];
    target.shape = ContainerShape3d::Mesh { positions, indices, source_id: source_id.clone(), scale: [1.0; 3] };
    target.cost = 12.0;
    let edit = Nest3dMutation::ScaleMeshContainer(ScaleMeshContainer { id: target.id.clone(), expected_source_id: source_id, expected_scale: [1.0; 3], scale });
    let x = Nest3dMutation::ScaleMeshContainer(ScaleMeshContainer { id: target.id.clone(), expected_source_id: target.shape.mesh_scale_source().unwrap().0, expected_scale: [1.0; 3], scale: [1.5, 1.0, 1.0] });
    let y = Nest3dMutation::ScaleMeshContainer(ScaleMeshContainer { id: target.id.clone(), expected_source_id: target.shape.mesh_scale_source().unwrap().0, expected_scale: [1.0; 3], scale: [1.0, 1.25, 1.0] });
    let head = Arc::new(document);
    let combined = target_preview(&head, &held_target_shapes(&[&x, &y]));
    assert_eq!(combined.containers[0].shape.mesh_scale_source().unwrap().1, [1.5, 1.25, 1.0]);
    let mut peer = head.as_ref().clone();
    let source = peer.containers[0].shape.mesh_scale_source().unwrap().0;
    assert!(peer.containers[0].shape.scale_mesh(&source, [1.0; 3], [1.0, 1.25, 1.0]));
    let inverse = inverse_nest3d_mutation(&peer, &x).unwrap();
    let updated = apply(&peer, &x);
    assert_eq!(updated.containers[0].shape.mesh_scale_source().unwrap().1, [1.5, 1.25, 1.0]);
    let restored = inverse.iter().rev().fold(updated, |state, mutation| apply(&state, mutation));
    assert_eq!(restored, peer);
    assert!(peer.containers[0].shape.scale_mesh(&source, [1.0, 1.25, 1.0], [1.75, 1.25, 1.0]));
    assert_eq!(apply(&peer, &x), peer);
    assert!(inverse_nest3d_mutation(&peer, &x).unwrap().is_empty());
    let held = held_target_shapes(&[&edit]);
    let preview = target_preview(&head, &held);
    assert_eq!(preview.parts, head.parts);
    assert_eq!(preview.placements, head.placements);
    assert_eq!(preview.containers[0].cost, 12.0);
    assert_eq!(preview.as_ref(), &apply(&head, &edit));
    let mut session = start(&head);
    session.rebind(Arc::clone(&preview));
    work(&mut session, 40);
    assert_eq!(session.base().containers[0].shape, preview.containers[0].shape);
    session.rebind(target_preview(&head, &held_target_shapes(&[])));
    work(&mut session, 40);
    assert_eq!(session.base().containers[0].shape, head.containers[0].shape);
    assert!(Arc::ptr_eq(&preview, &target_preview(&preview, &held)));
}

#[test]
fn resize_applies_against_current_container_and_has_guarded_inverse() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️resize-concurrency.json")).unwrap();
    let mut document = base();
    let shape: ContainerShape3d = decode(&fixture["shape"]);
    let mutation = Nest3dMutation::ResizeContainer(semio_s_artifact_nest_3d_mut_any::schema::mutations::resize_container::ResizeContainer { id: document.containers[0].id.clone(), expected: document.containers[0].shape.clone(), shape });
    document.containers[0].cost = fixture["concurrentCost"].as_f64().unwrap();
    let inverse = inverse_nest3d_mutation(&document, &mutation).unwrap();
    let changed = apply(&document, &mutation);
    assert_eq!(changed.containers[0].cost, document.containers[0].cost);
    assert_eq!(apply(&changed, &inverse[0]), document);
    let mut conflicted = document.clone();
    conflicted.containers[0].shape = decode(&fixture["conflictingShape"]);
    assert_eq!(apply(&conflicted, &mutation), conflicted);
    assert!(inverse_nest3d_mutation(&conflicted, &mutation).unwrap().is_empty());
    let mut removed = document.clone();
    removed.containers.clear();
    assert_eq!(apply(&removed, &mutation), removed);
}

#[test]
fn a_held_copy_tracks_concurrent_pin_changes() {
    let (mut document, mut session) = accepted_run();
    let held = row(&document.placements, "cube", 0).unwrap();
    session.hold(vec![held]);
    work(&mut session, 1);
    commit(&mut document, &mut session, Nest3dMutation::PinPlacements(PinPlacements { keys: key("cube", 0) }));
    assert!(row(&session.live_rows(), "cube", 0).unwrap().pinned);
    commit(&mut document, &mut session, Nest3dMutation::UnpinPlacements(UnpinPlacements { keys: key("cube", 0) }));
    assert!(!row(&session.live_rows(), "cube", 0).unwrap().pinned);
}

#[test]
fn displayed_rows_keep_an_empty_live_candidate() {
    let data: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️displayed.json")).unwrap();
    let rows = |values: &serde_json::Value| values.as_array().unwrap().iter().map(|copy| Placement3d { copy: copy.as_u64().unwrap() as u32, ..Placement3d::default() }).collect::<Vec<_>>();
    for case in data["cases"].as_array().unwrap() {
        let retained_live = case.get("retained").map(&rows).unwrap_or_default();
        let view = super::view::Nest3dRunView { phase: case["phase"].as_str().unwrap_or_default().into(), live: rows(&case["live"]), best: rows(&case["best"]), retained_live, ..Default::default() };
        assert_eq!(view.displayed_rows(), rows(&case["expected"]));
        let using_authored = case["authored"].as_bool().unwrap_or(false);
        assert_eq!(view.placement_preview().is_none(), using_authored);
    }
}


#[test]
fn preparing_preview_preserves_current_stock_without_adopting_old_poses() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/spatial-retarget-preview.json")).unwrap();
    let counts = |field: &str| serde_json::from_value::<std::collections::BTreeMap<String, u32>>(fixture[field].clone()).unwrap();
    let rows = |field: &str| fixture[field].as_array().unwrap().iter().map(|row| Placement3d {
        part_id: row[0].as_str().unwrap().into(), copy: row[1].as_u64().unwrap() as u32,
        container_id: row[2].as_str().unwrap().into(), container_copy: row[3].as_u64().unwrap() as u32,
        pose: Pose3d { x: row[4].as_f64().unwrap(), ..Default::default() }, ..Default::default()
    }).collect::<Vec<_>>();
    let document = Nest3dSnapshot {
        parts: counts("parts").into_iter().map(|(id, quantity)| Part3d { id, quantity, ..Default::default() }).collect(),
        containers: counts("targets").into_iter().map(|(id, quantity)| Container3d { id, quantity, ..Default::default() }).collect(),
        waiting_reservations: fixture["reserved"].as_array().unwrap().iter().map(|row| PlacementKey { part_id: row[0].as_str().unwrap().into(), copy: row[1].as_u64().unwrap() as u32 }).collect(),
        placements: rows("authored"),
        ..Default::default()
    };
    let held = fixture["held"].as_array().unwrap().iter().map(|row| PlacementKey { part_id: row[0].as_str().unwrap().into(), copy: row[1].as_u64().unwrap() as u32 }).collect();
    let mut view = super::view::Nest3dRunView { phase: "preparing".into(), retained_live: rows("retained"), held_reservations_in_targets: held, ..Default::default() };
    view.retain_current_stock(&document);
    assert_eq!(view.display_preview(), Some(rows("expected").as_slice()));
    assert!(view.placement_preview().is_none());
    assert!(view.live.is_empty() && view.best.is_empty());
}

#[test]
fn staged_hold_reserves_copy_across_quantity_and_kind_rebind_and_cancel() {
    let mut document = base();
    let pin = Placement3d { part_id: "cube".into(), copy: 0, container_id: "bin".into(), pose: Pose3d { x: 0.0, y: 0.0, z: 0.0, ..Pose3d::default() }, pinned: true, ..Placement3d::default() };
    document.placements.push(pin.clone());
    let staged = Placement3d { part_id: "cube".into(), copy: 1, ..Placement3d::default() };
    let mut session = start(&document);
    session.hold(vec![staged.clone()]);
    work(&mut session, 40);
    assert!(session.held_rows().any(|row| row == &staged));
    assert!(row(&session.live_rows(), "cube", 1).is_none());
    assert!(row(&session.best_rows(), "cube", 1).is_none());
    assert_eq!(row(&session.best_rows(), "cube", 0), Some(pin.clone()));
    document.parts[0].quantity += 1;
    document.containers[0].quantity += 1;
    let mut extra_part = document.parts[0].clone();
    extra_part.id = "a-new".into();
    document.parts.push(extra_part);
    let mut extra_target = document.containers[0].clone();
    extra_target.id = "a-new".into();
    document.containers.push(extra_target);
    session.rebind(Arc::new(document.clone()));
    work(&mut session, 40);
    assert!(session.held_rows().any(|row| row == &staged));
    assert!(row(&session.live_rows(), "cube", 1).is_none());
    assert!(row(&session.best_rows(), "cube", 1).is_none());
    assert_eq!(row(&session.best_rows(), "cube", 0), Some(pin.clone()));
    let target = Placement3d { container_id: "bin".into(), pose: Pose3d { x: 40.0, ..Pose3d::default() }, ..staged };
    session.hold(vec![target.clone()]);
    work(&mut session, 1);
    assert!(session.held_rows().any(|row| row == &target));
    assert!(row(&session.best_rows(), "cube", 1).is_none());
    session.hold(Vec::new());
    work(&mut session, 1);
    assert!(session.held_rows().next().is_none());
    assert_eq!(session.base().placements, vec![pin]);
    assert!(session.best_rows().iter().all(|row| !row.container_id.is_empty()));
}

#[test]
fn coalesced_staged_hold_cancels_to_solver_without_restoring_working_pose() {
    let mut document = base();
    let pin = Placement3d { part_id: "cube".into(), copy: 0, container_id: "bin".into(), pinned: true, ..Placement3d::default() };
    document.placements.push(pin.clone());
    let warm = Placement3d { part_id: "cube".into(), copy: 1, container_id: "bin".into(), pose: Pose3d { x: 60.0, ..Pose3d::default() }, ..Placement3d::default() };
    let staged = Placement3d { container_id: String::new(), ..warm.clone() };
    let target = Placement3d { pose: Pose3d { x: 40.0, ..Pose3d::default() }, ..warm.clone() };
    let mut session = Nest3dNestSession::new(Arc::new(document.clone()), &[warm.clone()]);
    session.hold(vec![staged]);
    session.hold(vec![target.clone()]);
    work(&mut session, 1);
    assert!(session.held_rows().any(|row| row == &target));
    session.hold(Vec::new());
    work(&mut session, 1);
    assert_eq!(session.base().placements, vec![pin]);
    assert_ne!(row(&session.best_rows(), "cube", 1), Some(warm));
}

#[test]
fn peer_commit_releases_staged_origin_hold_on_placement_and_problem_rebind() {
    for change_problem in [false, true] {
        let mut document = base();
        let staged = Placement3d { part_id: "cube".into(), copy: 1, ..Placement3d::default() };
        let target = Placement3d { container_id: "bin".into(), pose: Pose3d { x: 40.0, ..Pose3d::default() }, ..staged.clone() };
        let mut session = start(&document);
        session.hold(vec![staged]);
        session.hold(vec![target.clone()]);
        work(&mut session, 1);
        assert!(session.held_rows().any(|row| row == &target));
        let peer = Placement3d { pinned: true, ..target };
        document.placements.push(peer.clone());
        if change_problem { document.parts[0].quantity += 1; }
        session.rebind(Arc::new(document.clone()));
        work(&mut session, 1);
        assert!(session.held_rows().next().is_none());
        assert_eq!(row(&session.live_rows(), "cube", 1), Some(peer.clone()));
        assert_eq!(row(&session.best_rows(), "cube", 1), Some(peer.clone()));
        session.hold(Vec::new());
        work(&mut session, 1);
        assert_eq!(session.base().placements, vec![peer]);
    }
}

#[test]
fn peer_commit_before_coalesced_staged_hold_wins() {
    let mut document = base();
    let staged = Placement3d { part_id: "cube".into(), copy: 1, ..Placement3d::default() };
    let target = Placement3d { container_id: "bin".into(), pose: Pose3d { x: 40.0, ..Pose3d::default() }, ..staged.clone() };
    let peer = Placement3d { pinned: true, ..target.clone() };
    let mut session = start(&document);
    session.hold(vec![staged]);
    session.hold(vec![target]);
    document.placements.push(peer.clone());
    session.rebind(Arc::new(document));
    work(&mut session, 1);
    assert!(session.held_rows().next().is_none());
    assert_eq!(row(&session.live_rows(), "cube", 1), Some(peer.clone()));
    assert_eq!(row(&session.best_rows(), "cube", 1), Some(peer));
}

#[test]
fn a_preview_matches_the_authoritative_document_revision() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("../🧫️fixtures/preview-revisions.json")).unwrap();
    let revision = |value: &serde_json::Value| value.as_u64().map(|seed| [seed as u8; 32]);
    for row in rows {
        let source = revision(&row["source"]);
        let current = revision(&row["current"]);
        assert_eq!(super::preview_revision_matches(source, current), row["visible"].as_bool().unwrap());
        let view = super::Nest3dRunView { source_revision: source, ..Default::default() };
        let encoded = semio_framework_pack_json::to_json_string(&view);
        let decoded: super::Nest3dRunView = semio_framework_pack_json::from_json_str(&encoded, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        assert_eq!(decoded.source_revision, source);
    }
}

#[test]
fn a_waiting_pin_survives_drag_cancel_and_releases_into_the_active_solver() {
    let mut document = base();
    let reserved = key("cube", 1).pop().unwrap();
    document.waiting_reservations.push(reserved.clone());
    let mut session = start(&document);
    work(&mut session, 40);
    assert!(session.unplaced().contains(&reserved));
    assert!(row(&session.live_rows(), "cube", 1).is_none());
    assert!(row(&session.best_rows(), "cube", 1).is_none());

    let staged = Placement3d { part_id: reserved.part_id.clone(), copy: reserved.copy, ..Placement3d::default() };
    let dragged = Placement3d { container_id: "bin".into(), pose: Pose3d { x: 40.0, ..Pose3d::default() }, ..staged.clone() };
    session.hold(vec![staged.clone()]);
    session.hold(vec![dragged.clone()]);
    work(&mut session, 1);
    assert_eq!(row(&session.live_rows(), "cube", 1), Some(dragged.clone()));
    assert!(row(&session.best_rows(), "cube", 1).is_none());
    session.hold(Vec::new());
    work(&mut session, 40);
    assert!(session.unplaced().contains(&reserved));
    assert!(row(&session.live_rows(), "cube", 1).is_none());

    document.waiting_reservations.clear();
    session.rebind(Arc::new(document.clone()));
    work(&mut session, 200);
    assert!(row(&session.best_rows(), "cube", 1).is_some());
    session.hold(vec![dragged.clone()]);
    work(&mut session, 1);
    document.waiting_reservations.push(reserved);
    session.rebind(Arc::new(document));
    session.hold(vec![dragged.clone()]);
    work(&mut session, 1);
    assert!(session.held_rows().next().is_none());
    assert!(row(&session.live_rows(), "cube", 1).is_none());
    assert!(row(&session.best_rows(), "cube", 1).is_none());
    session.hold(Vec::new());
    session.hold(vec![staged]);
    session.hold(vec![dragged.clone()]);
    work(&mut session, 1);
    assert_eq!(row(&session.live_rows(), "cube", 1), Some(dragged));
}

#[test]
fn mounted_spatial_setup_yields_and_rebinds_live_inventory() {
    let mut document = base();
    let mut session = Nest3dNestSession::with_children_preparing(Arc::new(document.clone()), &[], None);
    let initial = session.preparation_progress().unwrap();
    assert_eq!(initial.0, 0);
    assert!(session.step(&mut || true));
    assert_eq!(session.preparation_progress().unwrap().0, 1);
    document.parts[0].quantity += 1;
    session.rebind(Arc::new(document.clone()));
    assert!(session.step(&mut || true));
    assert_eq!(session.preparation_progress(), Some((1, initial.1 + 1)));
    assert!(!session.is_exhausted());
    work(&mut session, 800);
    assert!(session.preparation_progress().is_none());
    assert!(session.best_rows().iter().all(|row| document.admits(row)));
    let mut synchronous = start(&document);
    work(&mut synchronous, 800);
    assert_eq!(session.best_rows(), synchronous.best_rows());
}

#[test]
fn physical_preview_source_is_guarded_before_decoding() {
    use semio_framework_tool_run::{ToolRunId, ToolRunIdentity};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/preview-source.json")).unwrap();
    let revision = |value: &serde_json::Value| value.as_u64().map(|seed| [seed as u8; 32]);
    for case in fixture["cases"].as_array().unwrap() {
        let run = ToolRunIdentity { id: ToolRunId { app_instance_id: case["instance"].as_u64().unwrap() as u32, run: case["run"].as_u64().unwrap() }, generation: case["generation"].as_u64().unwrap() as u32, base_revision: [9; 32] };
        let source = ToolRunIdentity { id: ToolRunId { app_instance_id: case["payloadInstance"].as_u64().unwrap() as u32, run: case["payloadRun"].as_u64().unwrap() }, generation: case["payloadGeneration"].as_u64().unwrap() as u32, base_revision: revision(&case["payloadRevision"]).unwrap() };
        let requested = revision(&case["requested"]);
        let physical = super::preview_source_matches(run.id, source, requested);
        assert_eq!(physical, case["physical"].as_bool().unwrap(), "{case}");
        assert_eq!(physical && super::preview_revision_matches(revision(&case["decoded"]), requested), case["visible"].as_bool().unwrap(), "{case}");
    }
}
