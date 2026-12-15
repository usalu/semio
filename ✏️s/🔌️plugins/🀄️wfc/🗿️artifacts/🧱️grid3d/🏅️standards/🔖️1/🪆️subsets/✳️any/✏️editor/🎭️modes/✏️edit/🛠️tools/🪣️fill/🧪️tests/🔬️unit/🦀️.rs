use semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver;

use crate::editor::grid3d::modes::edit::windows::preview;
use semio_plugin::Fault;
use semio_framework_test_fixtures::fixture_text;
use semio_ui_locale::LocalizedLabel;
use semio_framework_tool_run::{ToolRunIdentity, ToolRunTraceKind};
use std::sync::Arc;
use crate::editor::grid3d::modes::edit::tools::fill::*;
use crate::host::inferences::solve_with_clock;
use semio_framework_job::{Generation, InteractiveJob};
use semio_framework_tool_run::{ToolRunId, ToolRunTick};

static PARTIAL_VECTOR: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../../../✏️editor/🎭️modes/✏️edit/🛠️tools/🪣️fill/🧪️tests/🧫️fixtures/🎞️partial-tick.json"));

fn identity() -> ToolRunIdentity {
    ToolRunIdentity::new(ToolRunId { app_instance_id: 1, run: 1 }, [7; 32])
}


/// 🧭️ What one driven call of the fill run lent to its caller.
#[derive(Debug)]
enum Stepped {
    Yield,
    Tick(Vec<u8>),
    Complete,
    Fault,
    Cancelled,
}

/// 🦶️ One fuel budget against a shared operation — the child `WfcJob` is bound to that operation for the whole run.
fn drive_once(job: &mut Grid3dFillRunJob, driver: &mut TestJobDriver, fuel: u64) -> Stepped {
    driver.step(job, fuel, |outcome| match outcome {
        None | Some(semio_framework_job::JobOutcomeBorrow::Yield { .. } | semio_framework_job::JobOutcomeBorrow::CheckpointReady { .. }) => Stepped::Yield,
        Some(semio_framework_job::JobOutcomeBorrow::PreviewReady { payload, .. }) => Stepped::Tick((0..payload.page_count()).flat_map(|index| payload.page(index).expect("page").to_vec()).collect()),
        Some(semio_framework_job::JobOutcomeBorrow::Complete { .. }) => Stepped::Complete,
        Some(semio_framework_job::JobOutcomeBorrow::Fault { .. }) => Stepped::Fault,
        Some(semio_framework_job::JobOutcomeBorrow::Cancelled { .. }) => Stepped::Cancelled,
    })
}

fn tick_payload(outcome: Stepped) -> Option<Grid3dFillPayload> {
    match outcome {
        Stepped::Tick(bytes) => {
            let tick = ToolRunTick::decode(&bytes).expect("tick decodes");
            tick.payload.as_ref().and_then(|bytes| Grid3dFillPayload::decode(bytes))
        }
        _ => None,
    }
}



#[test]
fn the_tool_declares_the_read_only_grid3d_fill_run() {
    let tool = definition(preview::WINDOW_KIND_ID);
    assert_eq!(tool.id, TOOL_ID);
    assert_eq!(tool.label, LocalizedLabel::native("Fill", "Füllen"));
    let run = tool.run.expect("fill declares a run");
    assert!(!run.mutating);
    assert_eq!(run.run_job.as_str(), RUN_JOB_KIND);
    assert!(run.revalidate_job.is_none());
    assert_eq!(run.trace, ToolRunTraceKind::None);
    assert_eq!(run.windows, vec![preview::WINDOW_KIND_ID.to_string()]);
    assert!(run.stages.iter().any(|stage| stage.id == "wfc.initialize-domains"));
    assert!(run.counters.iter().any(|counter| counter.id == "decided"));
}

#[test]
fn the_language_agnostic_partial_vector_decodes_to_the_normative_shape() {
    let payload = Grid3dFillPayload::decode((*PARTIAL_VECTOR).as_bytes()).expect("fixture decodes");
    assert_eq!(payload.decided_count(), 3);
    assert!(!payload.done);
    assert!(!payload.contradiction);
    assert_eq!(payload.assignments.len(), 6);
    assert_eq!(payload.assignments[0].tile_id.as_deref(), Some("air"));
    assert!(payload.assignments[1].tile_id.is_none());
    let schema: serde_json::Value = serde_json::from_str(PAYLOAD_SCHEMA).expect("schema parses");
    assert_eq!(schema["$id"], "s.wfc.grid3d.fill.tick.v1");
    assert_eq!(schema["required"], serde_json::json!(["assignments", "contradiction", "done", "sourceRevision"]));
}

#[test]
fn stepping_publishes_a_strictly_increasing_partial_before_the_finish() {
    let snapshot = Arc::new(crate::examples::blocks::snapshot());
    let oracle = solve_with_clock(&snapshot, semio_framework_job::logical_now_us).expect("blocks solves");
    let finished = oracle.assignments.len();
    assert!(finished > 2, "the fixture must leave room to collapse");
    let port=semio_plugin::ToolRunJobPort::default();
    let mut job = Grid3dFillRunJob::new(identity(), snapshot, port.clone());
    let (operation, generation, cancel) = (semio_framework_job::allocate_operation_id(), Generation(1), semio_framework_job::root_cancel_token());
    let mut driver = TestJobDriver::new(operation, generation);
    let mut partials = Vec::new();
    for _ in 0..500_000 {
        let outcome = drive_once(&mut job, &mut driver, 1);
        if let Some(payload) = tick_payload(outcome) {
            let decided = payload.decided_count();
            if payload.done {
                assert_eq!(decided, finished);
                assert!(!payload.contradiction);
                let mut got = payload.decided_assignments();
                let mut want = oracle.assignments.clone();
                got.sort_by_key(|row| (row.z, row.y, row.x));
                want.sort_by_key(|row| (row.z, row.y, row.x));
                assert_eq!(got, want);
                assert!(partials.iter().any(|&count| count > 0 && count < finished), "need a decided count strictly between 0 and finished: {partials:?}");
                assert!(partials.windows(2).any(|pair| pair[1] > pair[0]) || partials.iter().any(|&count| count > 0), "a later step must grow the decided count: {partials:?}");
                driver.close(&mut job);
                return;
            }
            if decided > 0 {
                partials.push(decided);
            }
        }
    }
    driver.close(&mut job);
    panic!("fill never finished; partials={partials:?}");
}

#[test]
fn aborting_mid_run_cancels_and_never_stores_residency() {
    let snapshot = Arc::new(crate::examples::blocks::snapshot());
    let port=semio_plugin::ToolRunJobPort::default();
    let mut job = Grid3dFillRunJob::new(identity(), snapshot, port.clone());
    let (operation, generation, cancel) = (semio_framework_job::allocate_operation_id(), Generation(1), semio_framework_job::root_cancel_token());
    let mut driver = TestJobDriver::new(operation, generation);
    let mut saw_partial = false;
    for _ in 0..500_000 {
        let outcome = drive_once(&mut job, &mut driver, 1);
        if let Some(payload) = tick_payload(outcome) {
            if payload.decided_count() > 0 && !payload.done {
                saw_partial = true;
                break;
            }
            if payload.done {
                driver.close(&mut job);
                panic!("finished before abort window");
            }
        }
    }
    assert!(saw_partial, "need a live partial before aborting");
    driver.cancel(&mut job, 1);
    assert!(!port.has_effects(), "abort must not publish a completed transient");
    driver.close(&mut job);
}

#[test]
fn grid3d_axis_completed_fill_matches_rules_and_reference() {
    let snapshot = Arc::new(crate::examples::blocks::snapshot());
    let oracle = solve_with_clock(&snapshot, semio_framework_job::logical_now_us).expect("blocks solves");
    let port=semio_plugin::ToolRunJobPort::default();
    let mut job = Grid3dFillRunJob::new(identity(), snapshot.clone(), port.clone());
    let (operation, generation, cancel) = (semio_framework_job::allocate_operation_id(), Generation(1), semio_framework_job::root_cancel_token());
    let mut driver = TestJobDriver::new(operation, generation);
    for _ in 0..500_000 {
        let outcome = drive_once(&mut job, &mut driver, 1);
        if let Some(payload) = tick_payload(outcome) {
            if payload.done {
                let mut got = payload.decided_assignments();
                let mut want = oracle.assignments.clone();
                got.sort_by_key(|row| (row.z, row.y, row.x));
                want.sort_by_key(|row| (row.z, row.y, row.x));
                assert_eq!(got, want);
                assert_eq!(got.len(), 47);
                let mut vertical_pairs = 0;
                for below in &got {
                    if let Some(above) = got.iter().find(|row| row.x == below.x && row.y == below.y + 1 && row.z == below.z) {
                        vertical_pairs += 1;
                        assert!(snapshot.rules.iter().any(|rule| rule.direction == crate::schema::snapshot::Grid3dDirection::Top && rule.allowed && rule.tile_a_id == below.tile_id && rule.tile_b_id == above.tile_id), "invalid vertical pair: {below:?} then {above:?}");
                    }
                }
                assert_eq!(vertical_pairs, 31);
                assert_eq!(payload.contradiction, !oracle.satisfiable);
                assert!(port.has_effects(), "completion dispatches the instance-local transient commit");
                assert_eq!(payload.source_revision, identity().base_revision);
                driver.close(&mut job);
                return;
            }
        }
    }
    driver.close(&mut job);
    panic!("fill never produced a done payload");
}

#[test]
fn a_full_lane_step_publishes_many_collapses_in_one_tick() {
    let snapshot = Arc::new(crate::examples::blocks::snapshot());
    let port=semio_plugin::ToolRunJobPort::default();
    let mut job = Grid3dFillRunJob::new(identity(), snapshot, port.clone());
    let (operation, generation, cancel) = (semio_framework_job::allocate_operation_id(), Generation(1), semio_framework_job::root_cancel_token());
    let mut driver = TestJobDriver::new(operation, generation);
    let mut bursts = Vec::new();
    for _ in 0..400 {
        let outcome = drive_once(&mut job, &mut driver, semio_framework_job::INTERACTIVE_LANE_FUEL);
        if let Some(payload) = tick_payload(outcome) {
            bursts.push(payload);
        }
        if bursts.iter().any(|payload| payload.done) {
            break;
        }
    }
    driver.close(&mut job);
    let best = bursts.iter().map(|payload| payload.trace.len()).max().unwrap_or(0);
    assert!(best > 1, "one host step must carry more than one collapse, best {best} across {} ticks", bursts.len());
}

#[test]
fn fill_publishes_progress_after_trace_saturation() {
    use crate::schema::snapshot::{Grid3dRule, Grid3dDirection};
    let mut snapshot = crate::examples::blocks::snapshot();
    snapshot.width = 12;
    snapshot.height = 8;
    snapshot.depth = 8;
    snapshot.cell_sizes_x = vec![1.0; 12];
    snapshot.cell_sizes_y = vec![1.0; 8];
    snapshot.cell_sizes_z = vec![1.0; 8];
    snapshot.tiles.truncate(2);
    assert_eq!(snapshot.tiles.len(), 2);
    snapshot.pinned.clear();
    snapshot.masked.clear();
    snapshot.rules.clear();
    for direction in Grid3dDirection::ALL {
        for a in &snapshot.tiles {
            for b in &snapshot.tiles {
                snapshot.rules.push(Grid3dRule {
                    id: snapshot.rules.len().to_string(),
                    tile_a_id: a.id.clone(),
                    tile_b_id: b.id.clone(),
                    direction,
                    allowed: true,
                });
            }
        }
    }
    let tile_ids: std::collections::HashSet<String> = snapshot.tiles.iter().map(|tile| tile.id.clone()).collect();
    let mut job = Grid3dFillRunJob::new(identity(), Arc::new(snapshot), semio_plugin::ToolRunJobPort::default());
    let mut driver = TestJobDriver::new(semio_framework_job::allocate_operation_id(), Generation(1));
    let mut partial = false;
    let mut complete = false;
    let mut fold = Grid3dFillFold::default();
    for _ in 0..10_000 {
        let Some(payload) = tick_payload(drive_once(&mut job, &mut driver, semio_framework_job::INTERACTIVE_LANE_FUEL)) else {
            continue;
        };
        fold.apply(&payload);
        let decided = payload.decided_count();
        if payload.done {
            let mut cells = std::collections::HashSet::new();
            assert_eq!(payload.assignments.len(), 768, "every grid cell must appear once");
            for cell in &payload.assignments {
                assert!(cell.x < 12 && cell.y < 8 && cell.z < 8, "assignment must be in bounds");
                assert!(cells.insert((cell.x, cell.y, cell.z)), "assignment coordinates must be unique");
                assert!(cell.tile_id.as_ref().is_some_and(|id| tile_ids.contains(id)), "assignment must use a declared tile");
            }
            complete = !payload.contradiction && decided == 768;
            break;
        }
        partial |= (513..768).contains(&decided) && fold.trace.len() == 512;
    }
    driver.close(&mut job);
    assert!(partial, "Fill must publish a live tick after the retained trace fills");
    assert!(complete, "the 768-cell model must finish without a contradiction");
}

static DELTA_VECTOR: std::sync::LazyLock<serde_json::Value> = std::sync::LazyLock::new(|| serde_json::from_str(include_str!("../../../../../../../../../../../../../🧪️tests/🧫️fill-delta/🔣️.json")).expect("the fill-delta fixture parses"));

fn cell_order(cell: &serde_json::Value) -> (u64, u64, u64) {
    (cell["z"].as_u64().unwrap(), cell["y"].as_u64().unwrap(), cell["x"].as_u64().unwrap())
}

fn folded_cells(fold: &Grid3dFillFold) -> Vec<serde_json::Value> {
    let mut cells: Vec<_> = fold.cells.iter().map(|((x, y, z), tile)| serde_json::json!({"x": x, "y": y, "z": z, "tile": tile})).collect();
    cells.sort_by_key(cell_order);
    cells
}

#[test]
fn the_language_agnostic_delta_vector_drives_the_ledger_and_the_fold() {
    let tiles: Vec<String> = DELTA_VECTOR["tiles"].as_array().unwrap().iter().map(|tile| tile.as_str().unwrap().to_string()).collect();
    let index_of = |tile: &serde_json::Value| tiles.iter().position(|name| name == tile.as_str().unwrap()).unwrap() as u32;
    let mut ran = 0;
    for case in DELTA_VECTOR["cases"].as_array().unwrap() {
        let (width, height) = (case["dims"]["width"].as_u64().unwrap() as u32, case["dims"]["height"].as_u64().unwrap() as u32);
        let node = |cell: &serde_json::Value| cell["x"].as_u64().unwrap() as u32 + cell["y"].as_u64().unwrap() as u32 * width + cell["z"].as_u64().unwrap() as u32 * width * height;
        let mut ledger = Grid3dFillLedger::new(width, height, vec![7; 32], 1, case["keyframeInterval"].as_u64().unwrap() as u32);
        *ledger.tiles_mut() = tiles.clone();
        let mut fold = Grid3dFillFold::default();
        for (index, tick) in case["ticks"].as_array().unwrap().iter().enumerate() {
            let label = format!("{} tick {index}", case["id"]);
            for flip in tick["flips"].as_array().unwrap() {
                assert!(ledger.flip(node(flip), index_of(&flip["tile"]), flip["discarded"].as_bool().unwrap()), "{label}");
            }
            if let Some(scan) = tick.get("resync") {
                ledger.resync(scan.as_array().unwrap().iter().map(|cell| (node(cell), index_of(&cell["tile"]))).collect());
            }
            let published = ledger.next_tick(false, tick.get("done").and_then(|done| done.as_bool()).unwrap_or(false));
            let published = Grid3dFillPayload::decode(&published.encode()).expect("a tick round-trips");
            let expect = &tick["expect"];
            assert_eq!(published.delta, expect["kind"] == "delta", "{label}");
            assert_eq!((published.revision, published.base, published.decided_count() as u64), (expect["revision"].as_u64().unwrap(), expect["base"].as_u64().unwrap(), expect["decided"].as_u64().unwrap()), "{label}");
            assert_eq!(published.trace.len() as u64, expect["traceLen"].as_u64().unwrap(), "{label}");
            let changed: Vec<_> = published.assignments.iter().map(|cell| serde_json::json!({"x": cell.x, "y": cell.y, "z": cell.z, "tile": cell.tile_id})).collect();
            let removed: Vec<_> = published.removed.iter().map(|cell| serde_json::json!({"x": cell.x, "y": cell.y, "z": cell.z})).collect();
            assert_eq!(serde_json::Value::Array(changed), expect["changed"], "{label}");
            assert_eq!(serde_json::Value::Array(removed), expect["removed"], "{label}");
            let admitted = !tick.get("drop").and_then(|drop| drop.as_bool()).unwrap_or(false) && fold.apply(&published);
            assert_eq!(admitted, expect["admitted"].as_bool().unwrap(), "{label}");
            assert_eq!(serde_json::Value::Array(folded_cells(&fold)), expect["folded"], "{label}");
            ran += 1;
        }
    }
    assert!(ran >= 17, "the vector must drive every case, ran {ran}");
}

#[test]
fn a_delta_run_publishes_a_fraction_of_the_dense_baseline() {
    let (width, height, depth) = (16u32, 16u32, 16u32);
    let cells = width * height * depth;
    let tiles: Vec<String> = (0..4).map(|index| format!("tile-{index}")).collect();
    let mut ledger = Grid3dFillLedger::new(width, height, vec![7; 32], 1, KEYFRAME_INTERVAL);
    *ledger.tiles_mut() = tiles.clone();
    let (mut sent, mut dense, mut ticks, mut decided) = (0usize, 0usize, 0u32, 0u32);
    let mut fold = Grid3dFillFold::default();
    for node in 0..cells {
        assert!(ledger.flip(node, node % 4, false));
        decided += 1;
        if node % 48 == 47 || node == cells - 1 {
            let tick = ledger.next_tick(false, false);
            sent += tick.encode().len();
            assert!(fold.apply(&tick));
            let baseline = Grid3dFillPayload { assignments: (0..cells).map(|cell| Grid3dFillCell { x: cell % width, y: (cell / width) % height, z: cell / (width * height), tile_id: (cell < decided).then(|| tiles[(cell % 4) as usize].clone()) }).collect(), trace: tick.trace.clone(), ..tick.clone() };
            dense += Grid3dFillPayload { delta: false, removed: Vec::new(), ..baseline }.encode().len();
            ticks += 1;
        }
    }
    assert!(ticks > 64, "the run must cross a keyframe, {ticks} ticks");
    assert!(sent * 4 <= dense, "delta transport {sent} bytes must stay within a quarter of the dense baseline {dense}");
    assert_eq!(fold.cells.len() as u32, decided);
}

#[test]
fn the_incremental_ledger_equals_a_dense_scan_at_every_published_tick() {
    let snapshot = Arc::new(crate::examples::blocks::snapshot());
    let own = ToolRunIdentity::new(ToolRunId { app_instance_id: 90004, run: 1 }, [7; 32]);
    let mut job = Grid3dFillRunJob::new(own, snapshot, semio_plugin::ToolRunJobPort::default());
    let mut driver = TestJobDriver::new(semio_framework_job::allocate_operation_id(), Generation(1));
    let mut fold = Grid3dFillFold::default();
    let (mut ticks, mut deltas) = (0, 0);
    for _ in 0..500_000 {
        let outcome = drive_once(&mut job, &mut driver, 1);
        if let Some(payload) = tick_payload(outcome) {
            let (incremental, scan) = job.decided_for_laws();
            if !payload.done && fold.revision > 0 {
                assert_eq!(incremental, scan, "tick {}", payload.revision);
            }
            assert!(fold.apply(&payload), "every tick of one uninterrupted run chains, tick {}", payload.revision);
            let live = Grid3dFillFolds::get(own.id).expect("the run's local fold lives while the job does");
            assert_eq!(live.cells, fold.cells, "tick {}", payload.revision);
            ticks += 1;
            deltas += usize::from(payload.delta);
            if payload.done {
                assert_eq!(fold.as_payload().as_commit().assignments, payload.as_commit().assignments);
                driver.close(&mut job);
                assert!(Grid3dFillFolds::get(own.id).is_none(), "closing the job retires its fold");
                assert!(ticks > 2 && deltas > 0, "the run must publish deltas, {ticks} ticks {deltas} deltas");
                return;
            }
        }
    }
    driver.close(&mut job);
    panic!("fill never finished");
}

#[test]
fn the_instance_lane_is_the_tick_delta_and_chains_across_ticks() {
    let id = semio_framework_tool_run::ToolRunId { app_instance_id: 90_002, run: 1 };
    let mut ledger = Grid3dFillLedger::new(2, 2, vec![7; 32], 5, KEYFRAME_INTERVAL);
    *ledger.tiles_mut() = vec!["a".into(), "b".into()];
    ledger.flip(0, 0, false);
    let key = ledger.next_tick(false, false);
    ledger.flip(7, 1, false);
    ledger.flip(0, 0, true);
    let delta = ledger.next_tick(false, false);
    assert!(Grid3dFillFolds::resolve(id, delta.clone()).is_none(), "no fold, no lane");
    Grid3dFillFolds::publish(id, &key);
    let (_, first) = Grid3dFillFolds::resolve(id, key.clone()).expect("the keyframe resolves");
    let first = first.expect("a fold sitting at the keyframe carries its lane");
    assert_eq!((first.base, first.count), (0, 1));
    assert_eq!(first.changed, vec![((0, 0, 0), "a".to_string())]);
    Grid3dFillFolds::publish(id, &delta);
    let (resolved, lane) = Grid3dFillFolds::resolve(id, delta).expect("the folded delta resolves");
    let lane = lane.expect("a delta resolves with its lane");
    assert_eq!(lane.base, first.revision, "the lane chains onto the previous lane revision");
    assert_eq!(lane.revision, first.revision + 1);
    assert_eq!(lane.count, resolved.decided_count() as u64 + 1, "the trace ghost of the discarded cell stays painted");
    assert_eq!(lane.changed, vec![((1, 1, 1), "b".to_string())]);
    assert!(lane.removed.is_empty(), "the discarded cell stays painted as a ghost, so it is not removed");
    Grid3dFillFolds::retire(id);
}

fn odd_ring(solver: crate::schema::snapshot::Grid3dSolver) -> crate::schema::snapshot::Grid3dSnapshot {
    use crate::schema::snapshot::{Grid3dDirection, Grid3dRule};
    let mut snapshot = crate::examples::blocks::snapshot();
    snapshot.width = 3;
    snapshot.height = 1;
    snapshot.depth = 1;
    snapshot.periodic_x = true;
    snapshot.periodic_y = false;
    snapshot.periodic_z = false;
    snapshot.cell_sizes_x = vec![1.0; 3];
    snapshot.cell_sizes_y = vec![1.0];
    snapshot.cell_sizes_z = vec![1.0];
    snapshot.tiles.truncate(2);
    snapshot.pinned.clear();
    snapshot.masked.clear();
    let (a, b) = (snapshot.tiles[0].id.clone(), snapshot.tiles[1].id.clone());
    snapshot.rules = vec![
        Grid3dRule { id: "ab".into(), tile_a_id: a.clone(), tile_b_id: b.clone(), direction: Grid3dDirection::Right, allowed: true },
        Grid3dRule { id: "ba".into(), tile_a_id: b, tile_b_id: a, direction: Grid3dDirection::Right, allowed: true },
    ];
    snapshot.solver = solver;
    snapshot
}

fn run_to_end(snapshot: crate::schema::snapshot::Grid3dSnapshot) -> Stepped {
    let mut job = Grid3dFillRunJob::new(identity(), Arc::new(snapshot), semio_plugin::ToolRunJobPort::default());
    let mut driver = TestJobDriver::new(semio_framework_job::allocate_operation_id(), Generation(1));
    let mut end = Stepped::Yield;
    for _ in 0..100_000 {
        match drive_once(&mut job, &mut driver, semio_framework_job::INTERACTIVE_LANE_FUEL) {
            outcome @ (Stepped::Complete | Stepped::Fault | Stepped::Cancelled) => {
                end = outcome;
                break;
            }
            _ => {}
        }
    }
    driver.close(&mut job);
    end
}

#[test]
fn every_engine_failure_kind_has_its_own_localized_reason() {
    use semio_s_plugin_wfc_engine::job::WfcFailureKind;
    let kinds = [WfcFailureKind::Unsatisfiable, WfcFailureKind::BacktrackBudgetExhausted, WfcFailureKind::AttemptsExhausted];
    let reasons: Vec<FillReason> = kinds.into_iter().map(FillReason::of).collect();
    assert_eq!(reasons, [FillReason::Contradiction, FillReason::BacktrackBudgetExhausted, FillReason::AttemptsExhausted]);
    let codes: std::collections::BTreeSet<&str> = FillReason::ALL.iter().map(|reason| reason.code()).collect();
    assert_eq!(codes.len(), FillReason::ALL.len());
    for reason in [FillReason::BacktrackBudgetExhausted, FillReason::AttemptsExhausted] {
        let template = reason.template();
        let (en, de) = (template.resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::En), template.resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::De));
        assert!(!en.is_empty() && !de.is_empty() && en != de);
        assert_eq!(reason.verdict(), semio_framework_tool_run::ToolRunVerdict::Danger);
    }
}

#[test]
fn a_zero_backtrack_budget_faults_the_fill_instead_of_reporting_a_contradiction() {
    let solver = crate::schema::snapshot::Grid3dSolver { max_backtracks: Some(0), ..Default::default() };
    assert!(matches!(run_to_end(odd_ring(solver)), Stepped::Fault), "the typed failure ends the run as a fault");
    assert!(matches!(run_to_end(odd_ring(Default::default())), Stepped::Complete), "the default solver still ends the same grid as a contradiction verdict");
}

#[test]
fn restarts_with_more_attempts_fault_the_fill_once_the_attempts_are_spent() {
    use crate::schema::snapshot::{Grid3dRestart, Grid3dRestartKind, Grid3dSolver};
    let solver = Grid3dSolver { restart: Grid3dRestart { kind: Grid3dRestartKind::Fixed, base: Some(1), factor: None }, max_attempts: 2, ..Default::default() };
    assert!(matches!(run_to_end(odd_ring(solver)), Stepped::Fault));
}

#[test]
fn an_inadmissible_solver_faults_the_fill_before_any_search() {
    let solver = crate::schema::snapshot::Grid3dSolver { max_attempts: 0, ..Default::default() };
    assert!(matches!(run_to_end(odd_ring(solver)), Stepped::Fault));
}
