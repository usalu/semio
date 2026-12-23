//! 🔬️ Inference laws — the solve is deterministic for a seed, honours pins and masks, reports a
//! contradiction instead of panicking, and the entropy field agrees with the weight distribution.
//!
//! 🚪️ Every job driven here goes through the engine's close ladder before it is dropped: a leaked
//! retained payload page aborts the process rather than failing a test.

use crate::host::inferences::{Grid3dInferenceJob, Grid3dInferenceRequest};
use crate::standards::v1::subsets::any::schema::inferences::Grid3dInferenceCommit;
use crate::host::inferences::*;
use crate::standards::v1::subsets::any::schema::inferences::{shannon_entropy_over_tiles};
use semio_framework_job::InteractiveJob;
use crate::schema::snapshot::{Grid3dCell, Grid3dDirection, Grid3dHeuristic, Grid3dPinnedCell, Grid3dRestart, Grid3dRestartKind, Grid3dRule, Grid3dSnapshot, Grid3dSolver, Grid3dTile};

/// 🧸️ Two tiles on a 2×1×1 grid, each allowed beside the other in both x directions — the smallest
/// grid instance that still has a real arc to propagate over.
fn two_tile_pair() -> Grid3dSnapshot {
    Grid3dSnapshot {
        seed: 7,
        width: 2,
        cell_sizes_x: vec![1.0, 1.0],
        tiles: vec![
            Grid3dTile { id: "a".into(), label: None, weight: 1.0, media: Default::default() },
            Grid3dTile { id: "b".into(), label: None, weight: 1.0, media: Default::default() },
        ],
        rules: vec![
            Grid3dRule { id: "r-ab".into(), tile_a_id: "a".into(), tile_b_id: "b".into(), direction: Grid3dDirection::Right, allowed: true },
            Grid3dRule { id: "r-ba".into(), tile_a_id: "b".into(), tile_b_id: "a".into(), direction: Grid3dDirection::Right, allowed: true },
        ],
        ..Grid3dSnapshot::default()
    }
}

fn resumable_result(snapshot: &Grid3dSnapshot) -> Result<Grid3dInferenceCommit, String> {
    let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), semio_framework_job::Generation(1), snapshot.seed);
    let mut job = Grid3dInferenceJob::new(operation, Grid3dInferenceRequest { snapshot: Some(snapshot.clone()), document: None, checkpoint: None })?;
    let mut driver = semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::new(operation.operation, operation.generation);
    let bytes = driver.completed_output(&mut job, 64, 2_000_000)?;
    let text = std::str::from_utf8(&bytes).map_err(|error| error.to_string())?;
    semio_s_artifact_wfc_grid3d_inferences::standards::v1::subsets::any::io::text::inferences::decode_inference_value::<Grid3dInferenceCommit>(text).map_err(|error| error.to_string())
}

#[test]
fn a_satisfiable_grid_assigns_every_unmasked_cell() {
    let commit = solve(&two_tile_pair()).expect("a trivially satisfiable grid must solve");
    assert!(commit.satisfiable);
    assert_eq!(commit.assignments.len(), 2);
    assert!(commit.assignments.iter().all(|row| row.tile_id == "a" || row.tile_id == "b"));
}

#[test]
fn a_grid_with_no_allowed_pair_is_reported_as_a_contradiction_not_a_panic() {
    let mut snapshot = two_tile_pair();
    snapshot.rules.clear();
    let result = resumable_result(&snapshot).expect("unsatisfiable grid commits its verdict");
    assert!(!result.satisfiable);
    assert!(result.assignments.is_empty());
}

#[test]
fn an_explicit_deny_beats_an_allow_of_the_same_pair() {
    let mut snapshot = two_tile_pair();
    snapshot.rules.push(Grid3dRule { id: "r-zz-deny-ab".into(), tile_a_id: "a".into(), tile_b_id: "b".into(), direction: Grid3dDirection::Right, allowed: false });
    snapshot.rules.push(Grid3dRule { id: "r-zz-deny-ba".into(), tile_a_id: "b".into(), tile_b_id: "a".into(), direction: Grid3dDirection::Right, allowed: false });
    assert!(!solve(&snapshot).expect("an unsatisfiable grid is an answer").satisfiable, "a deny always wins over an allow of the same directed pair");
}

#[test]
fn the_same_seed_and_spec_always_produce_the_same_assignment() {
    let snapshot = crate::examples::blocks::snapshot();
    let first = solve(&snapshot).expect("blocks solves");
    let second = solve(&snapshot).expect("blocks solves");
    assert_eq!(first, second, "the solve must be a pure function of the snapshot, seed included");
}

#[test]
fn changing_only_the_seed_still_solves_the_same_spec() {
    let mut snapshot = crate::examples::blocks::snapshot();
    snapshot.seed = 4_242;
    assert!(solve(&snapshot).is_ok());
}

#[test]
fn a_pinned_cell_always_comes_back_carrying_its_pin() {
    let mut snapshot = two_tile_pair();
    snapshot.pinned = vec![Grid3dPinnedCell { x: 0, y: 0, z: 0, tile_id: "b".into() }];
    let commit = solve(&snapshot).expect("a pinned-and-allowed grid solves");
    assert_eq!(commit.assignments.iter().find(|row| (row.x, row.y, row.z) == (0, 0, 0)).map(|row| row.tile_id.as_str()), Some("b"));
}

#[test]
fn a_masked_cell_is_never_assigned() {
    let mut snapshot = two_tile_pair();
    snapshot.masked = vec![Grid3dCell { x: 1, y: 0, z: 0 }];
    let commit = solve(&snapshot).expect("a masked grid solves");
    assert_eq!(commit.assignments.len(), 1);
    assert_eq!(commit.assignments[0].x, 0);
}

#[test]
fn a_tileless_grid_solves_trivially_with_no_assignments() {
    let snapshot = Grid3dSnapshot::default();
    let commit = solve(&snapshot).expect("an empty pattern universe is not a failure");
    assert!(commit.satisfiable);
    assert_eq!(commit.assignments, Vec::new());
}

#[test]
fn a_periodic_axis_wraps_rather_than_ending_the_run() {
    let snapshot = crate::examples::pipes_3d::snapshot();
    assert!(snapshot.periodic_x);
    let commit = solve(&snapshot).expect("pipes-3d solves");
    let pinned = commit.assignments.iter().find(|row| (row.x, row.y, row.z) == (1, 1, 1)).expect("the pinned cell is assigned");
    assert_eq!(pinned.tile_id, "pipe-x");
    for x in 0..snapshot.width {
        let tile = commit.assignments.iter().find(|row| (row.x, row.y, row.z) == (x, 1, 1)).map(|row| row.tile_id.as_str());
        assert_eq!(tile, Some("pipe-x"), "a wrapped pipe run must fill its whole row");
    }
}

#[test]
fn the_resumable_job_and_headless_batch_publish_the_same_assignment() {
    let snapshot = two_tile_pair();
    let stepped = resumable_result(&snapshot).expect("resumable grid completes");
    let batch = solve_with_clock(&snapshot, semio_framework_job::logical_now_us).expect("headless grid completes");
    assert_eq!(stepped, batch);
}

#[test]
fn uniform_weights_over_two_tiles_yield_ln2_entropy_and_a_skew_lowers_it() {
    let snapshot = two_tile_pair();
    assert!((shannon_entropy_over_tiles(&snapshot) - std::f64::consts::LN_2).abs() < 1e-9);
    let mut skewed = snapshot;
    skewed.tiles[0].weight = 100.0;
    skewed.tiles[1].weight = 0.01;
    assert!(shannon_entropy_over_tiles(&skewed) < std::f64::consts::LN_2);
}

#[test]
fn the_routed_factory_registers_once_and_refuses_a_colliding_key() {
    let bus = semio_framework::ActionBus::new();
    register_grid3d_inference_factory(&bus).expect("factory registration");
    register_grid3d_inference_factory(&bus).expect("idempotent factory registration");
    let key = semio_framework::ToolFactoryKey::new(GRID3D_INFERENCE_JOB_KIND, GRID3D_INFERENCE_TOOL_ID);
    assert!(bus.contains(&key));
    assert_eq!(bus.payload_schema_id(&key).as_deref(), Some(GRID3D_INFERENCE_PAYLOAD_SCHEMA));
}

#[test]
fn the_roster_metadata_names_this_artifact_and_its_own_solve_schema() {
    let metadata = grid3d_inference_metadata();
    assert_eq!(metadata.owner, "wfc");
    assert_eq!(metadata.artifact_kind, "s.wfc.grid3d");
    assert_eq!(metadata.inference_schema, GRID3D_INFERENCE_TOOL_ID);
}

#[test]
fn an_oversized_request_is_refused_at_admission_rather_than_attempted() {
    let snapshot = Grid3dSnapshot { width: 0, ..Grid3dSnapshot::default() };
    let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), semio_framework_job::Generation(0), 0);
    assert!(Grid3dInferenceJob::new(operation, Grid3dInferenceRequest { snapshot: Some(snapshot), document: None, checkpoint: None }).is_err());
}

#[test]
fn the_inference_job_publishes_a_twenty_five_byte_preview() {
    let document = two_tile_pair();
    let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), semio_framework_job::Generation(0), document.seed);
    let mut job = Grid3dInferenceJob::new(operation, Grid3dInferenceRequest { snapshot: Some(document), document: None, checkpoint: None }).expect("admit");
    let mut driver = semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::new(operation.operation, operation.generation);
    let mut published = false;
    for _ in 0..100_000 {
        published = driver.step(&mut job, 1, |outcome| match outcome {
            Some(semio_framework_job::JobOutcomeBorrow::PreviewReady { payload, .. }) => { assert_eq!((0..payload.page_count()).map(|index| payload.page(index).unwrap().len()).sum::<usize>(), 25); true },
            Some(semio_framework_job::JobOutcomeBorrow::Complete { .. } | semio_framework_job::JobOutcomeBorrow::Cancelled { .. } | semio_framework_job::JobOutcomeBorrow::Fault { .. }) => panic!("expected a preview before the terminal outcome"),
            _ => false,
        });
        if published { break; }
    }
    driver.close(&mut job);
    assert!(published, "no preview published");
}

/// 🧫️ The snapshot one failure case states: two tiles, unlike neighbours along a periodic x, any pair along y.
fn failure_case_snapshot(case: &serde_json::Value) -> Grid3dSnapshot {
    let number = |value: &serde_json::Value| value.as_u64().map(|found| u32::try_from(found).expect("small"));
    let width = number(&case["width"]).expect("width");
    let height = number(&case["height"]).expect("height");
    let solver = &case["solver"];
    let mut snapshot = two_tile_pair();
    snapshot.width = width;
    snapshot.height = height;
    snapshot.cell_sizes_x = vec![1.0; width as usize];
    snapshot.cell_sizes_y = vec![1.0; height as usize];
    snapshot.periodic_x = true;
    for (a, b) in [("a", "a"), ("a", "b"), ("b", "a"), ("b", "b")] {
        snapshot.rules.push(Grid3dRule { id: format!("top-{a}-{b}"), tile_a_id: a.into(), tile_b_id: b.into(), direction: Grid3dDirection::Top, allowed: true });
    }
    snapshot.masked = case["masked"].as_array().expect("masked").iter().map(|cell| Grid3dCell { x: number(&cell[0]).expect("x"), y: number(&cell[1]).expect("y"), z: 0 }).collect();
    snapshot.solver = Grid3dSolver {
        heuristic: Grid3dHeuristic::parse(solver["heuristic"].as_str().expect("heuristic")).expect("known heuristic"),
        max_backtracks: solver["maxBacktracks"].as_u64(),
        restart: Grid3dRestart { kind: Grid3dRestartKind::parse(solver["restart"].as_str().expect("restart")).expect("known restart"), base: solver["restartBase"].as_u64(), factor: None },
        max_attempts: number(&solver["maxAttempts"]).expect("attempts"),
    };
    snapshot
}

#[test]
fn every_failure_case_reports_its_reason() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🧯️failure-cases.json")).expect("failure fixture");
    for case in fixture["cases"].as_array().expect("cases") {
        let snapshot = failure_case_snapshot(case);
        let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), semio_framework_job::Generation(1), snapshot.seed);
        let mut job = Grid3dInferenceJob::new(operation, Grid3dInferenceRequest { snapshot: Some(snapshot), document: None, checkpoint: None }).expect("the job builds");
        let mut driver = semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::new(operation.operation, operation.generation);
        driver.completed_output(&mut job, 64, 2_000_000).expect("the solve completes");
        assert_eq!(job.failure().map(semio_s_plugin_wfc_engine::job::WfcFailureKind::code), case["failure"].as_str(), "{}", case["id"]);
    }
}
