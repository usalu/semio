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
    document = apply(&document, &Nest3dMutation::CreatePart(CreatePart { part: extra }));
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
