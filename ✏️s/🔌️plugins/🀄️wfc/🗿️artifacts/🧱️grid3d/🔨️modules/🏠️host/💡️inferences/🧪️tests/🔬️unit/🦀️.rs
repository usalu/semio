//! 🔬️ Inference laws — the solve is deterministic for a seed, honours pins and masks, reports a
//! contradiction instead of panicking, and the entropy field agrees with the weight distribution.
//!
//! 🚪️ Every job driven here goes through the engine's close ladder before it is dropped: a leaked
//! retained payload page aborts the process rather than failing a test.

use crate::host::inferences::{Grid3dInferenceJob, Grid3dInferenceRequest};
use crate::standards::v1::subsets::any::schema::inferences::Grid3dInferenceCommit;
use crate::host::inferences::*;
use crate::standards::v1::subsets::any::schema::inferences::{shannon_entropy_over_tiles};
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
    let mut job = Grid3dInferenceJob::new(operation, Grid3dInferenceRequest { snapshot: Some(snapshot.clone()), checkpoint: None })?;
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
fn a_restricted_cell_only_takes_one_of_its_candidates() {
    let mut snapshot = two_tile_pair();
    let kept = snapshot.tiles[1].id.clone();
    snapshot.restricted.push(crate::schema::snapshot::Grid3dRestrictedCell { x: 1, y: 0, z: 0, tile_ids: vec![kept.clone()] });
    let commit = resumable_result(&snapshot).expect("a restricted grid solves");
    assert_eq!(commit.assignments.iter().find(|row| row.x == 1).map(|row| row.tile_id.clone()), Some(kept));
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
    assert!(Grid3dInferenceJob::new(operation, Grid3dInferenceRequest { snapshot: Some(snapshot), checkpoint: None }).is_err());
}

#[test]
fn the_inference_job_publishes_a_twenty_five_byte_preview() {
    let document = two_tile_pair();
    let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), semio_framework_job::Generation(0), document.seed);
    let mut job = Grid3dInferenceJob::new(operation, Grid3dInferenceRequest { snapshot: Some(document), checkpoint: None }).expect("admit");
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
        let mut job = Grid3dInferenceJob::new(operation, Grid3dInferenceRequest { snapshot: Some(snapshot), checkpoint: None }).expect("the job builds");
        let mut driver = semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::new(operation.operation, operation.generation);
        driver.completed_output(&mut job, 64, 2_000_000).expect("the solve completes");
        assert_eq!(job.failure().map(semio_s_plugin_wfc_engine::job::WfcFailureKind::code), case["failure"].as_str(), "{}", case["id"]);
    }
}

/// 🧫️ Six cells in a row where any tile may follow any tile; the first is pinned and the second restricted.
fn service_row() -> Grid3dSnapshot {
    let mut snapshot = two_tile_pair();
    snapshot.width = 6;
    snapshot.cell_sizes_x = vec![1.0; 6];
    snapshot.rules = [("a", "a"), ("a", "b"), ("b", "a"), ("b", "b")]
        .into_iter()
        .map(|(a, b)| Grid3dRule { id: format!("right-{a}-{b}"), tile_a_id: a.into(), tile_b_id: b.into(), direction: Grid3dDirection::Right, allowed: true })
        .collect();
    snapshot.pinned.push(Grid3dPinnedCell { x: 0, y: 0, z: 0, tile_id: "b".into() });
    snapshot.restricted.push(crate::schema::snapshot::Grid3dRestrictedCell { x: 1, y: 0, z: 0, tile_ids: vec!["a".into()] });
    snapshot.masked.push(Grid3dCell { x: 5, y: 0, z: 0 });
    snapshot
}

struct ServiceRun {
    commit: Grid3dInferenceCommit,
    partials: Vec<(usize, usize, Vec<String>)>,
    checkpoint: Option<Vec<u8>>,
}

fn decode_commit(bytes: &[u8]) -> Grid3dInferenceCommit {
    semio_s_artifact_wfc_grid3d_inferences::standards::v1::subsets::any::io::text::inferences::decode_inference_value(std::str::from_utf8(bytes).expect("utf-8")).expect("commit shape")
}

fn run_service(operation: semio_framework_job::Operation, pack: &[u8], request: semio_plugin::SeededInferenceRequest) -> ServiceRun {
    use semio_framework_job::JobOutcomeBorrow;
    use semio_plugin::RetainedInferenceJob;
    let mut job = <Grid3dInferenceJob as RetainedInferenceJob>::admit(operation, pack, request).expect("admitted");
    let operation = job.operation();
    let mut driver = semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::new(operation.operation, operation.generation);
    let mut partials: Vec<(usize, usize, Vec<String>)> = Vec::new();
    let mut checkpoint = None;
    for _ in 0..1_000_000 {
        let output = driver.step(&mut job, 1, |outcome| match outcome {
            Some(JobOutcomeBorrow::CheckpointReady { state, .. }) => {
                checkpoint = Some((0..state.page_count()).flat_map(|index| state.page(index).expect("page").to_vec()).collect::<Vec<u8>>());
                None
            }
            Some(JobOutcomeBorrow::Complete { output, .. }) => Some(output.map(|payload| (0..payload.page_count()).flat_map(|index| payload.page(index).expect("page").to_vec()).collect::<Vec<u8>>()).unwrap_or_default()),
            Some(JobOutcomeBorrow::Fault { detail, .. }) => panic!("the solve was refused: {}", String::from_utf8_lossy(&(0..detail.page_count()).flat_map(|index| detail.page(index).expect("page").to_vec()).collect::<Vec<u8>>())),
            Some(JobOutcomeBorrow::Cancelled { .. }) => panic!("the solve was cancelled"),
            _ => None,
        });
        job.count_decided(None);
        let (solved, total) = job.cells();
        let named = decode_commit(&job.partial().expect("partial")).assignments.iter().map(|row| format!("{}:{}", row.x, row.tile_id)).collect::<Vec<_>>();
        if partials.last().is_none_or(|last| last.2 != named) {
            partials.push((solved, total, named));
        }
        if let Some(bytes) = output {
            let commit = decode_commit(&bytes);
            driver.close(&mut job);
            return ServiceRun { commit, partials, checkpoint };
        }
    }
    panic!("the solve did not complete");
}

/// 🪪️ A fresh operation identity, one per request.
fn operation() -> semio_framework_job::Operation {
    semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), semio_framework_job::Generation(1), 0)
}

/// ⏭️ The identity of a later request: an operation, revision and generation of its own.
fn later_run() -> semio_framework_job::Operation {
    semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(1), semio_framework_job::Generation(2), 0)
}

fn seeded(seed: u64) -> semio_plugin::SeededInferenceRequest {
    semio_plugin::SeededInferenceRequest { seed: Some(seed), checkpoint: None }
}

#[test]
fn the_service_solves_the_document_pack_and_names_decided_cells_as_it_goes() {
    let pack = pack::snapshot::ArtifactPack::encode_pack(&service_row());
    let run = run_service(operation(), &pack, semio_plugin::SeededInferenceRequest::default());
    let rows: Vec<String> = run.commit.assignments.iter().map(|row| format!("{}:{}", row.x, row.tile_id)).collect();
    assert_eq!(rows.len(), 5);
    assert_eq!(&rows[..2], ["0:b", "1:a"]);
    assert!(run.partials.iter().all(|(solved, total, named)| *total == 5 && *solved == named.len() && named.iter().all(|row| rows.contains(row))));
    assert!(run.partials.windows(2).all(|pair| pair[0].0 < pair[1].0));
    assert!(run.partials.iter().any(|(solved, _, _)| (1..5).contains(solved)));
    assert_eq!(run.partials.last().map(|last| last.0), Some(5));
}

#[test]
fn a_given_seed_replaces_the_documents_own_and_repeats_its_result() {
    let mut document = service_row();
    let pack = pack::snapshot::ArtifactPack::encode_pack(&document);
    let results: Vec<_> = (0..8).map(|seed| run_service(operation(), &pack, seeded(seed)).commit).collect();
    assert_eq!(run_service(operation(), &pack, seeded(3)).commit, results[3]);
    assert!(results.iter().any(|commit| *commit != results[0]));
    document.seed = 3;
    assert_eq!(run_service(operation(), &pack::snapshot::ArtifactPack::encode_pack(&document), semio_plugin::SeededInferenceRequest::default()).commit, results[3]);
}

#[test]
fn a_checkpoint_taken_from_a_run_resumes_to_the_same_result() {
    let pack = pack::snapshot::ArtifactPack::encode_pack(&service_row());
    let operation = operation();
    let first = run_service(operation, &pack, seeded(3));
    let checkpoint = first.checkpoint.expect("the run publishes a checkpoint");
    assert_eq!(run_service(later_run(), &pack, semio_plugin::SeededInferenceRequest { seed: Some(3), checkpoint: Some(checkpoint) }).commit, first.commit);
}

#[test]
fn an_unreadable_pack_is_refused_by_name() {
    use semio_plugin::RetainedInferenceJob;
    let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), semio_framework_job::Generation(1), 0);
    let refusal = <Grid3dInferenceJob as RetainedInferenceJob>::admit(operation, b"not a pack", semio_plugin::SeededInferenceRequest::default()).err().expect("refused");
    assert!(refusal.starts_with("grid3d-document:"), "{refusal}");
}

#[test]
fn a_partial_result_of_quoted_ids_stays_within_its_text_limit() {
    use semio_framework_job::JobOutcomeBorrow;
    use semio_plugin::RetainedInferenceJob;
    let id = "\"".repeat(600);
    let mut snapshot = two_tile_pair();
    snapshot.width = 32;
    snapshot.height = 32;
    snapshot.cell_sizes_x = vec![1.0; 32];
    snapshot.cell_sizes_y = vec![1.0; 32];
    snapshot.tiles = vec![Grid3dTile { id: id.clone(), label: None, weight: 1.0, media: Default::default() }];
    snapshot.rules = [Grid3dDirection::Right, Grid3dDirection::Top].into_iter().enumerate().map(|(at, direction)| Grid3dRule { id: format!("r{at}"), tile_a_id: id.clone(), tile_b_id: id.clone(), direction, allowed: true }).collect();
    let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), semio_framework_job::Generation(1), 0);
    let mut job = <Grid3dInferenceJob as RetainedInferenceJob>::admit(operation, &pack::snapshot::ArtifactPack::encode_pack(&snapshot), semio_plugin::SeededInferenceRequest::default()).expect("admitted");
    let operation = job.operation();
    let mut driver = semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::new(operation.operation, operation.generation);
    let solved = (0..1_000_000).any(|_| {
        driver.step(&mut job, 64, |outcome| assert!(!matches!(outcome, Some(JobOutcomeBorrow::Fault { .. }))));
        job.count_decided(None);
        job.cells() == (1_024, 1_024)
    });
    assert!(solved);
    let partial = job.partial().expect("partial");
    let named = decode_commit(&partial).assignments.len();
    assert!(partial.len() <= GRID3D_PARTIAL_MAXIMUM_TEXT_BYTES + 64, "{}", partial.len());
    assert!((300..500).contains(&named), "{named}");
    driver.close(&mut job);
}

fn service_turn(driver: &mut semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver, job: &mut Grid3dInferenceJob) -> semio_plugin::InferenceJobTurn {
    use semio_plugin::RetainedInferenceJob;
    driver
        .turn(|cx| {
            let deadline = cx.original_absolute_deadline_us();
            let mut turn = None;
            cx.with_original_work_loan(64, deadline, |cx| {
                turn = Some(job.turn(cx)?);
                Ok(())
            })?;
            Ok(turn.expect("one turn"))
        })
        .expect("the turn runs")
}

fn admitted_row() -> (Grid3dInferenceJob, semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver) {
    use semio_plugin::RetainedInferenceJob;
    let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), semio_framework_job::Generation(1), 0);
    let job = <Grid3dInferenceJob as RetainedInferenceJob>::admit(operation, &pack::snapshot::ArtifactPack::encode_pack(&service_row()), semio_plugin::SeededInferenceRequest::default()).expect("admitted");
    let operation = job.operation();
    (job, semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::new(operation.operation, operation.generation))
}

#[test]
fn turns_publish_a_checkpoint_and_end_with_the_result() {
    use semio_plugin::InferenceJobTurn;
    let (mut job, mut driver) = admitted_row();
    let mut checkpoints = 0;
    let bytes = (0..1_000_000)
        .find_map(|_| match service_turn(&mut driver, &mut job) {
            InferenceJobTurn::Complete(bytes) => Some(bytes),
            InferenceJobTurn::Checkpoint(_) => {
                checkpoints += 1;
                None
            }
            InferenceJobTurn::Working => None,
            InferenceJobTurn::Refused => panic!("the solve was refused"),
        })
        .expect("the solve completes");
    assert!(checkpoints > 0);
    assert_eq!(decode_commit(&bytes).assignments.len(), 5);
    driver.close(&mut job);
}

#[test]
fn a_cancelled_run_is_refused() {
    let (mut job, mut driver) = admitted_row();
    assert!(matches!(service_turn(&mut driver, &mut job), semio_plugin::InferenceJobTurn::Working));
    let mut token = None;
    driver.turn(|cx| cx.admit_original_cancel_alias(&mut token)).expect("cancel alias");
    token.expect("admitted alias").cancel_now();
    assert!((0..4_096).any(|_| matches!(service_turn(&mut driver, &mut job), semio_plugin::InferenceJobTurn::Refused)));
    driver.close(&mut job);
}

#[test]
fn a_run_cancelled_while_compiling_is_refused() {
    use semio_framework_job::InteractiveJob;
    let (mut job, mut driver) = admitted_row();
    assert!(matches!(service_turn(&mut driver, &mut job), semio_plugin::InferenceJobTurn::Working));
    job.begin_close();
    assert!((0..4_096).any(|_| matches!(service_turn(&mut driver, &mut job), semio_plugin::InferenceJobTurn::Refused)), "cancellation ends the run");
    driver.close(&mut job);
}

/// 🧫️ The law's grid: every tile may follow every tile in every direction.
fn open_grid(workload: &serde_json::Value) -> Grid3dSnapshot {
    let side = |key: &str| u32::try_from(workload[key].as_u64().expect("side")).expect("small");
    let tiles: Vec<&str> = workload["tiles"].as_array().expect("tiles").iter().map(|tile| tile.as_str().expect("tile id")).collect();
    let mut snapshot = two_tile_pair();
    (snapshot.width, snapshot.height, snapshot.depth) = (side("width"), side("height"), side("depth"));
    (snapshot.cell_sizes_x, snapshot.cell_sizes_y, snapshot.cell_sizes_z) = (vec![1.0; snapshot.width as usize], vec![1.0; snapshot.height as usize], vec![1.0; snapshot.depth as usize]);
    snapshot.tiles = tiles.iter().map(|id| Grid3dTile { id: (*id).into(), label: None, weight: 1.0, media: Default::default() }).collect();
    snapshot.rules.clear();
    for (axis, direction) in [Grid3dDirection::Right, Grid3dDirection::Top, Grid3dDirection::Front].into_iter().enumerate() {
        for a in &tiles {
            for b in &tiles {
                snapshot.rules.push(Grid3dRule { id: format!("{axis}-{a}-{b}"), tile_a_id: (*a).into(), tile_b_id: (*b).into(), direction, allowed: true });
            }
        }
    }
    snapshot
}

/// ⏱️ With a grant that covers the whole solve, the headless path returns to the host a bounded number of times and costs little more than the headless native solve.
#[test]
fn a_whole_solve_grant_settles_the_solve_in_a_bounded_number_of_crossings() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/⏱️relay-crossing-grant-law.json")).expect("law parses");
    let grant = &law["wholeSolveGrant"];
    let snapshot = open_grid(&law["workload"]);
    let started = std::time::Instant::now();
    solve_with_clock(&snapshot, semio_framework_job::logical_now_us).expect("the grid solves natively");
    let native = started.elapsed();
    let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), semio_framework_job::Generation(1), snapshot.seed);
    let mut job = Grid3dInferenceJob::new(operation, Grid3dInferenceRequest { snapshot: Some(snapshot), checkpoint: None }).expect("admit").with_terminal_publications();
    let fuel = grant["fuel"].as_u64().expect("fuel");
    let mut driver = semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::with_work_stock(operation.operation, operation.generation, fuel);
    let ceiling = grant["maxCrossings"].as_u64().expect("ceiling") as usize;
    let started = std::time::Instant::now();
    let mut kinds = std::collections::BTreeMap::new();
    let crossings = (1..=1_000_000_usize)
        .find(|_| {
            let stage = job.stage();
            let (kind, complete) = driver.step(&mut job, fuel, |outcome| match outcome {
                None => ("none", false),
                Some(semio_framework_job::JobOutcomeBorrow::PreviewReady { .. }) => ("preview", false),
                Some(semio_framework_job::JobOutcomeBorrow::CheckpointReady { .. }) => ("checkpoint", false),
                Some(semio_framework_job::JobOutcomeBorrow::Yield { .. }) => ("yield", false),
                Some(semio_framework_job::JobOutcomeBorrow::Complete { .. }) => ("complete", true),
                Some(semio_framework_job::JobOutcomeBorrow::Fault { .. } | semio_framework_job::JobOutcomeBorrow::Cancelled { .. }) => panic!("the solve failed"),
            });
            *kinds.entry(format!("{stage:?} {kind}")).or_insert(0_usize) += 1;
            complete
        })
        .expect("the solve completes");
    let relayed = started.elapsed();
    driver.close(&mut job);
    assert!(crossings <= ceiling, "{crossings} crossings in {relayed:?} {kinds:?}; the law allows {ceiling}");
    let ratio = relayed.as_secs_f64() / native.as_secs_f64();
    assert!(ratio <= grant["maxWallRatioToHeadlessNative"].as_f64().expect("ratio"), "{relayed:?} against {native:?} native ({ratio:.2}x)");
}
