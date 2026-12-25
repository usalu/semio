use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use protocol::InferenceError;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::compute::take_computed;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::projection::{apply, project, rebuild_diagnostics, retract};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::{kinds, ModelGraph, ModelNode, ModelValue, READS};
#[allow(unused_imports)]
use protocol::{DiffRegions, MutationDiff, FieldChange, FieldDelta, FieldUpdate, InferenceCache, InferenceCacheConfig, InferenceWorkFailure, InferenceFault, InferenceSession, TouchedPaths};
#[allow(unused_imports)]
use std::collections::BTreeMap;
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::session::ModelInferenceSession;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{Axis, Point2};
use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::schema::diff::algebra::Entry;
use semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::diff::ModelDiff;
use semio_s_artifact_bim_model_tests_2::standards::v1::subsets::any::schema::diff::patches::site_and_spaces::{ProjectPatch, StoreyPatch};
use semio_s_artifact_bim_model_tests_2::standards::v1::subsets::any::schema::diff::patches::building_elements::walls_and_curtain_walls::WallPatch;
use protocol::Inference;
use semio_framework_pack_json::{from_json_str, JsonMemberPolicy};
use semio_framework_test_fixtures::fixture_text;

static HOUSE: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../../../../🧪️tests/🧫️fixtures/💡️inferences/🏠️house/📸️snapshot/🔣️.json"));

fn house() -> ModelSnapshot {
    from_json_str((*HOUSE), JsonMemberPolicy::Reject).expect("the snapshot decodes")
}

fn fresh(snapshot: &ModelSnapshot) -> ModelInference {
    ModelInference::infer(snapshot).expect("infers")
}

fn line(from: (f64, f64), to: (f64, f64)) -> Axis {
    Axis::Line { start: Point2 { x: from.0, y: from.1 }, end: Point2 { x: to.0, y: to.1 } }
}

fn taller() -> ModelDiff {
    ModelDiff::storeys("st-ground", Entry::Patched(StoreyPatch { height: Some(3.4), ..Default::default() }))
}

fn moved_wall() -> ModelDiff {
    ModelDiff::walls("w-ground-south", Entry::Patched(WallPatch { axis: Some(line((0.0, 0.5), (8.0, 0.5))), ..Default::default() }))
}

fn renamed() -> ModelDiff {
    ModelDiff { project: Some(ProjectPatch { name: Some("Renamed".into()), ..Default::default() }), ..Default::default() }
}

fn after(snapshot: &ModelSnapshot, diff: &ModelDiff) -> ModelSnapshot {
    protocol::apply_diff_cold(diff, snapshot).expect("the edit applies")
}

#[test]
fn a_stepped_run_reports_a_monotonic_progress_and_equals_a_fresh_inference() {
    let snapshot = house();
    let mut session = ModelInferenceSession::new();
    let mut run = session.begin_full();
    assert_eq!(run.progress().fraction, 0.0, "nothing is planned before the first step");
    let mut fractions = vec![run.progress().fraction];
    loop {
        let progress = session.step_cold(&mut run, &snapshot, 4).expect("the step runs");
        fractions.push(progress.fraction);
        assert!(progress.completed <= progress.total);
        if progress.done {
            break;
        }
    }
    assert!(fractions.len() > 3, "a fuel of 4 splits the run into several steps: {fractions:?}");
    assert!(fractions.windows(2).all(|pair| pair[0] <= pair[1]), "the progress never decreases: {fractions:?}");
    assert_eq!(fractions.last(), Some(&1.0));
    let inference = session.finish_cold(run, &snapshot).expect("a finished run is adopted").clone();
    assert_eq!(inference, fresh(&snapshot), "the stepped run equals a fresh inference");
    assert_eq!(session.report().computed, session.report().nodes, "a cold run computes every node once");
}

#[test]
fn a_cancelled_run_keeps_the_finished_nodes_and_leaves_the_inference_untouched() {
    let snapshot = house();
    let mut session = ModelInferenceSession::new();
    let before = session.inference().clone();
    let mut run = session.begin_full();
    let first = session.step_cold(&mut run, &snapshot, 5).expect("the step runs");
    assert!(!first.done && run.finished() > 0, "the run is under way: {first:?}");
    let finished = run.finished();
    run.cancel();
    assert!(run.is_cancelled());
    assert_eq!(session.step_cold(&mut run, &snapshot, 5), Err(InferenceError::Cancelled), "a cancelled run refuses to step");
    assert_eq!(session.finish_cold(run, &snapshot).err(), Some(InferenceError::Cancelled));
    assert!(session.report().cancelled && session.report().fault == Some(InferenceError::Cancelled));
    assert_eq!(session.report().computed, finished, "the report counts what the cancelled run finished");
    assert_eq!(session.inference(), &before, "a cancelled run publishes nothing");
    let inference = session.try_refresh(&snapshot).expect("the next run completes").clone();
    let report = session.report().clone();
    assert_eq!(report.computed, report.nodes - finished, "only the unfinished nodes compute again: {report:?}");
    assert_eq!(report.reused, finished, "the finished nodes were served by the cache");
    assert_eq!(inference, fresh(&snapshot));
}

#[test]
fn a_cancelled_update_unsettles_the_session_so_a_gated_diff_cannot_serve_stale_values() {
    let snapshot = house();
    let mut session = ModelInferenceSession::new();
    session.update(&snapshot, &ModelDiff::default());
    let edit = taller();
    let edited = after(&snapshot, &edit);
    let mut run = session.begin(&edit);
    session.step_cold(&mut run, &edited, 2).expect("the step runs");
    run.cancel();
    assert!(session.finish_cold(run, &edited).is_err());
    let inference = session.update(&edited, &renamed()).clone();
    assert!(!session.report().gated, "a diff that touches nothing is not trusted after a cancelled run");
    assert_eq!(inference, fresh(&edited));
}

#[test]
fn a_finished_early_run_is_a_value_not_a_panic() {
    let snapshot = house();
    let mut session = ModelInferenceSession::new();
    let mut run = session.begin_full();
    session.step_cold(&mut run, &snapshot, 3).expect("the step runs");
    let error = session.finish_cold(run, &snapshot).err().expect("an unfinished run is refused");
    assert!(matches!(error, InferenceError::Compute { .. }), "{error}");
    assert_eq!(session.report().fault.as_ref(), Some(&error));
    assert_eq!(session.refresh(&snapshot), &fresh(&snapshot), "the session recovers with the next run");
    assert_eq!(session.report().fault, None);
}

#[test]
fn a_gated_run_is_done_without_a_step() {
    let snapshot = house();
    let mut session = ModelInferenceSession::new();
    session.update(&snapshot, &ModelDiff::default());
    let run = session.begin(&ModelDiff::default());
    assert!(run.progress().done && run.progress().fraction == 1.0);
    session.finish_cold(run, &snapshot).expect("a gated run finishes");
    assert!(session.report().gated && session.report().computed == 0);
}

#[test]
fn a_synced_session_equals_a_fresh_inference_after_every_kind_of_edit() {
    let snapshot = house();
    let mut session = ModelInferenceSession::new();
    session.sync(&snapshot);
    assert!(!session.report().gated, "the first sync walks the plan");
    assert_eq!(session.sync(&snapshot), &fresh(&snapshot));
    assert!(session.report().gated && session.report().computed == 0, "the same snapshot is answered from memory");
    let mut current = snapshot;
    for edit in [taller(), moved_wall(), renamed()] {
        let next = after(&current, &edit);
        session.record(edit.clone());
        let synced = session.sync(&next).clone();
        assert_eq!(synced, fresh(&next), "recorded edit {edit:?}");
        current = next;
    }
    assert!(session.report().computed == session.report().computed_by_kind.get("sheet").copied().unwrap_or(0), "a project rename computes at most the sheets that print the name");
}

#[test]
fn a_change_no_recorded_diff_explains_walks_the_plan_and_matches_a_fresh_run() {
    let snapshot = house();
    let mut session = ModelInferenceSession::new();
    session.sync(&snapshot);
    let edited = after(&snapshot, &taller());
    let synced = session.sync(&edited).clone();
    assert!(!session.report().gated && session.report().computed > 0);
    assert_eq!(synced, fresh(&edited));
    let described = after(&edited, &renamed());
    session.record(renamed());
    let other = after(&described, &moved_wall());
    let synced = session.sync(&other).clone();
    assert!(!session.report().gated, "a recorded diff that does not carry the held snapshot to the read one is not trusted");
    assert_eq!(synced, fresh(&other));
}

#[test]
fn a_recorded_diff_computes_only_what_it_touches() {
    let snapshot = house();
    let mut session = ModelInferenceSession::new();
    session.sync(&snapshot);
    let nodes = session.report().nodes;
    let edit = moved_wall();
    let edited = after(&snapshot, &edit);
    session.record(edit);
    session.sync(&edited);
    let report = session.report();
    assert!(report.computed > 0 && report.computed < nodes, "{} of {nodes} nodes", report.computed);
}

#[test]
fn a_run_another_run_overtook_is_dropped_and_changes_nothing() {
    let snapshot = house();
    let mut session = ModelInferenceSession::new();
    let mut slow = session.begin_full();
    session.step_cold(&mut slow, &snapshot, 3).expect("the step runs");
    let edited = after(&snapshot, &taller());
    let current = session.refresh(&edited).clone();
    assert!(matches!(session.step_cold(&mut slow, &snapshot, 3), Err(protocol::InferenceError::Cancelled)));
    assert_eq!(session.finish_cold(slow, &snapshot).expect("an overtaken run is dropped, not an error").clone(), current);
    assert_eq!(session.inference(), &fresh(&edited), "the newer run's inference stands");
    assert_eq!(session.sync(&edited), &fresh(&edited));
    assert!(session.report().gated, "the session is settled at the newer snapshot");
}

#[test]
fn a_gated_sync_while_a_cold_run_is_in_flight_never_cancels_that_run() {
    let snapshot = house();
    let mut session = ModelInferenceSession::new();
    session.sync(&snapshot);
    let mut cold = session.begin_full();
    assert!(!session.step_cold(&mut cold, &snapshot, 3).expect("the step runs").done, "the cold run is under way");
    for _ in 0..3 {
        session.sync(&snapshot);
        assert!(session.report().gated && session.report().computed == 0, "a pointer move answers from memory");
    }
    loop {
        match session.step_cold(&mut cold, &snapshot, 3) {
            Ok(progress) if progress.done => break,
            Ok(_) => {}
            Err(error) => panic!("the gated syncs cancelled the cold run: {error}"),
        }
    }
    assert_eq!(session.finish_cold(cold, &snapshot).expect("the cold run is adopted").clone(), fresh(&snapshot));
    assert!(!session.report().gated && session.report().fault.is_none(), "the cold run finished as a walk of the plan");
}

fn stamp(byte: u8) -> Option<semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::SnapshotStamp> {
    Some(semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::SnapshotStamp([byte; 32]))
}

#[test]
fn the_settled_revision_is_answered_without_comparing_or_cloning_the_snapshot() {
    let snapshot = house();
    let mut session = ModelInferenceSession::new();
    session.try_sync_at(stamp(1), &snapshot).expect("the first sync walks the plan");
    assert_eq!((session.report().compared, session.report().cloned), (0, 1), "the first sync keeps one copy and compares nothing");
    for _ in 0..3 {
        assert_eq!(session.try_sync_at(stamp(1), &snapshot).expect("syncs"), &fresh(&snapshot));
        let report = session.report();
        assert!(report.gated && report.computed == 0 && (report.compared, report.cloned) == (0, 0), "{report:?}");
    }
}

#[test]
fn a_recorded_edit_costs_one_read_only_comparison_and_no_clone_and_an_unexplained_change_one_clone() {
    let snapshot = house();
    let mut session = ModelInferenceSession::new();
    session.try_sync_at(stamp(1), &snapshot).expect("syncs");
    let edit = moved_wall();
    let edited = after(&snapshot, &edit);
    session.record(edit);
    assert_eq!(session.try_sync_at(stamp(1), &snapshot).expect("syncs"), &fresh(&snapshot), "the old revision still stands before the commit lands");
    assert!(session.report().gated && session.report().compared == 0);
    assert_eq!(session.try_sync_at(stamp(2), &edited).expect("syncs"), &fresh(&edited));
    let report = session.report();
    assert!(!report.gated && report.computed > 0 && (report.compared, report.cloned) == (1, 0), "{report:?}");
    assert_eq!(session.try_sync_at(stamp(2), &edited).expect("syncs"), &fresh(&edited));
    assert_eq!((session.report().compared, session.report().cloned), (0, 0));
    let undone = after(&edited, &taller());
    session.try_sync_at(stamp(3), &undone).expect("syncs");
    let report = session.report();
    assert!(!report.gated && (report.compared, report.cloned) == (1, 1), "{report:?}");
}

#[test]
fn a_cancelled_run_that_never_stepped_leaves_the_session_settled() {
    let snapshot = house();
    let mut session = ModelInferenceSession::new();
    session.sync(&snapshot);
    let mut run = session.begin_full();
    run.cancel();
    assert_eq!(session.finish_cold(run, &snapshot).err(), Some(InferenceError::Cancelled));
    assert_eq!(session.sync(&snapshot), &fresh(&snapshot));
    assert!(session.report().gated && session.report().computed == 0, "nothing was lost, so nothing is walked again");
}

/// 🏠️ Puts the space `id`, a three metre square at `x`, on `storey`.
fn place(snapshot: &mut ModelSnapshot, id: &str, storey: &str, x: f64) {
    let outline = [(x, 20.0), (x + 3.0, 20.0), (x + 3.0, 23.0), (x, 23.0)].map(|(x, y): (f64, f64)| format!(r#"{{"point":{{"x":{x:?},"y":{y:?}}},"bulge":0.0}}"#)).join(",");
    let space = format!(r#"{{"storey":"{storey}","number":"{id}","name":"{id}","boundary":{{"Explicit":{{"outline":[{outline}]}}}},"usage":"Office","phase":"New"}}"#);
    snapshot.spaces.cold_insert(id.into(), from_json_str(&space, JsonMemberPolicy::Reject).expect("the space decodes"));
}

/// ⚖️ A space that changes storey or is removed, also as the last one of its storey, leaves what a fresh inference holds, synced whole or one node per slice, and so does the undo.
#[test]
fn a_space_that_changes_or_empties_a_storey_ends_where_a_fresh_inference_does() {
    use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::session::Demand;
    for beside in [1, 2] {
        let mut start = house();
        for at in 0..beside {
            place(&mut start, &format!("sp-low-{at}"), "st-basement", 4.0 * f64::from(at));
            place(&mut start, &format!("sp-high-{at}"), "st-ground", 4.0 * f64::from(at) + 20.0);
        }
        for (id, to) in [("sp-low-0", Some("st-ground")), ("sp-high-0", Some("st-basement")), ("sp-low-0", None), ("sp-high-0", None)] {
            let mut edited = start.clone();
            match to {
                Some(storey) => place(&mut edited, id, storey, 40.0),
                None => {
                    edited.spaces.cold_remove(id);
                }
            }
            for fuel in [usize::MAX, 1] {
                let mut session = ModelInferenceSession::new();
                for (revision, snapshot) in [(1, &start), (2, &edited), (3, &start)] {
                    while !session.try_toward(stamp(revision), snapshot, &Demand::all(), fuel).expect("a slice runs") {}
                    assert_eq!(session.inference(), &fresh(snapshot), "{id} to {to:?} beside {beside}, revision {revision}, fuel {fuel}");
                }
            }
        }
    }
}

#[test]
fn stamped_sessions_and_displaced_projections_have_retirement_contracts() {
    fn requires_retirement<T: semio_framework_value::RetireOwned>() {}
    requires_retirement::<semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::SnapshotStamp>();
    let _: fn(ModelSnapshot) = <ModelDiff as protocol::MutationDiff<ModelSnapshot>>::retire_projection;
}
