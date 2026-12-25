use semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver;

use crate::editor::grid3d::modes::edit::windows::{grid, preview};
use crate::schema::scene_internals::volume::CellState;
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
    let windows = [preview::WINDOW_KIND_ID, grid::WINDOW_KIND_ID];
    let tool = definition(&windows);
    assert_eq!(tool.id, TOOL_ID);
    assert_eq!(tool.label, LocalizedLabel::native("Fill", "Füllen"));
    let run = tool.run.expect("fill declares a run");
    assert!(!run.mutating);
    assert_eq!(run.run_job.as_str(), RUN_JOB_KIND);
    assert!(run.revalidate_job.is_none());
    assert_eq!(run.trace, ToolRunTraceKind::None);
    assert_eq!(run.windows, windows.map(str::to_string).to_vec());
    assert!(run.stages.iter().any(|stage| stage.id == "wfc.initialize-domains"));
    assert!(run.counters.iter().any(|counter| counter.id == "decided"));
}

#[test]
fn the_language_agnostic_partial_vector_decodes_to_the_normative_shape() {
    let payload = Grid3dFillPayload::decode((*PARTIAL_VECTOR).as_bytes()).expect("fixture decodes");
    assert_eq!(payload.decided, 3);
    assert!(!payload.done);
    assert!(!payload.contradiction);
    assert_eq!(payload.states(), vec![CellState::Decided(0), CellState::Open(4), CellState::Decided(1), CellState::Open(2), CellState::Masked, CellState::Decided(2)]);
    assert_eq!((payload.active, payload.wave.as_slice(), payload.undone.as_slice()), (Some(1), [3, 5].as_slice(), [1].as_slice()));
    let schema: serde_json::Value = serde_json::from_str(PAYLOAD_SCHEMA).expect("schema parses");
    assert_eq!(schema["$id"], "s.wfc.grid3d.fill.tick.v1");
    assert_eq!(schema["required"], serde_json::json!(["sourceRevision", "tiles", "first", "count", "cells", "contradiction", "done", "decided"]));
}

fn sorted(mut rows: Vec<crate::schema::inferences::Grid3dAssignment>) -> Vec<crate::schema::inferences::Grid3dAssignment> {
    rows.sort_by_key(|row| (row.z, row.y, row.x));
    rows
}

#[test]
fn stepping_publishes_growing_partials_before_the_finish() {
    let snapshot = Arc::new(crate::examples::blocks::snapshot());
    let oracle = solve_with_clock(&snapshot, semio_framework_job::logical_now_us).expect("blocks solves");
    let finished = oracle.assignments.len();
    assert!(finished > 2, "the fixture must leave room to collapse");
    let mut job = Grid3dFillRunJob::new(identity(), snapshot.clone(), semio_plugin::ToolRunJobPort::default());
    let mut driver = TestJobDriver::new(semio_framework_job::allocate_operation_id(), Generation(1));
    let mut partials = Vec::new();
    let mut marked = false;
    for _ in 0..500_000 {
        let Some(payload) = tick_payload(drive_once(&mut job, &mut driver, 1)) else { continue };
        marked |= payload.active.is_some() || !payload.wave.is_empty();
        let masked: Vec<u32> = snapshot.masked.iter().map(|cell| crate::schema::scene_internals::volume::cell_index(&snapshot, cell.x, cell.y, cell.z) as u32).collect();
        assert!(payload.active.iter().chain(&payload.wave).chain(&payload.undone).all(|index| !masked.contains(index)), "a masked cell is never searched");
        if payload.done {
            assert!(!payload.contradiction);
            assert_eq!((payload.active, payload.wave.len(), payload.undone.len()), (None, 0, 0), "a finished run searches nowhere");
            assert_eq!(sorted(payload.decided_assignments(&snapshot)), sorted(oracle.assignments.clone()));
            assert!(partials.iter().any(|&count| count > 0 && count < finished), "need a decided count strictly between 0 and finished: {partials:?}");
            assert!(partials.windows(2).any(|pair| pair[1] > pair[0]), "two partial ticks must grow the decided count: {partials:?}");
            assert!(marked, "a running collapse shows where it is");
            driver.close(&mut job);
            return;
        }
        partials.push(payload.decided as usize);
    }
    driver.close(&mut job);
    panic!("fill never finished; partials={partials:?}");
}

#[test]
fn a_scoped_run_decides_only_its_cells_and_leaves_the_rest_open() {
    let snapshot = Arc::new(crate::examples::blocks::snapshot());
    let scope = vec![0u32, 1, 2];
    let mut job = Grid3dFillRunJob::new(identity(), snapshot.clone(), semio_plugin::ToolRunJobPort::default()).with_scope(scope.clone());
    let mut driver = TestJobDriver::new(semio_framework_job::allocate_operation_id(), Generation(1));
    for _ in 0..500_000 {
        let Some(payload) = tick_payload(drive_once(&mut job, &mut driver, semio_framework_job::INTERACTIVE_LANE_FUEL)) else { continue };
        if payload.done {
            let states = payload.states();
            assert!(!payload.contradiction);
            assert!(scope.iter().all(|&index| matches!(states[index as usize], CellState::Decided(_) | CellState::Masked)), "every scoped cell is decided: {:?}", &states[..3]);
            assert!(states.iter().any(|state| matches!(state, CellState::Open(_))), "cells outside the scope stay open");
            driver.close(&mut job);
            return;
        }
    }
    driver.close(&mut job);
    panic!("the scoped run never finished");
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
            if payload.decided > 0 && !payload.done {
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

/// 🚪️ A tab closed during a solve closes the running job without a cancel turn: at every point of the portable cases it releases its owners and dispatches nothing.
#[test]
fn closing_mid_run_releases_the_job_and_dispatches_nothing() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../../../🧪️tests/🧫️close-mid-run/🔣️.json")).expect("portable close cases");
    for case in fixture["cases"].as_array().expect("cases") {
        let snapshot = Arc::new(crate::examples::blocks::snapshot());
        let port = semio_plugin::ToolRunJobPort::default();
        let mut job = Grid3dFillRunJob::new(identity(), snapshot, port.clone());
        let mut driver = TestJobDriver::new(semio_framework_job::allocate_operation_id(), Generation(1));
        if case["closeAt"] == "afterFirstPartial" {
            let saw_partial = (0..500000).any(|_| tick_payload(drive_once(&mut job, &mut driver, 1)).is_some_and(|payload| payload.decided > 0 && !payload.done));
            assert!(saw_partial, "need a live partial before closing");
        }
        driver.close(&mut job);
        assert!(!port.has_effects(), "a closed run must not dispatch: {}", case["id"]);
    }
}

#[test]
fn grid3d_axis_completed_fill_matches_rules_and_reference() {
    for (snapshot, blocks) in [(crate::examples::blocks::snapshot(), true), (crate::examples::pipes_3d::snapshot(), false)] {
        assert_final_payload_matches_solve(Arc::new(snapshot), blocks);
    }
}

fn assert_final_payload_matches_solve(snapshot: Arc<crate::schema::snapshot::Grid3dSnapshot>, blocks: bool) {
    let oracle = solve_with_clock(&snapshot, semio_framework_job::logical_now_us).expect("blocks solves");
    let port=semio_plugin::ToolRunJobPort::default();
    let mut job = Grid3dFillRunJob::new(identity(), snapshot.clone(), port.clone());
    let (operation, generation, cancel) = (semio_framework_job::allocate_operation_id(), Generation(1), semio_framework_job::root_cancel_token());
    let mut driver = TestJobDriver::new(operation, generation);
    for _ in 0..500_000 {
        let outcome = drive_once(&mut job, &mut driver, 1);
        if let Some(payload) = tick_payload(outcome) {
            if payload.done {
                let got = sorted(payload.decided_assignments(&snapshot));
                assert_eq!(got, sorted(oracle.assignments.clone()));
                if blocks { assert_eq!(got.len(), 47); }
                let mut vertical_pairs = 0;
                for below in &got {
                    if let Some(above) = got.iter().find(|row| row.x == below.x && row.y == below.y + 1 && row.z == below.z) {
                        vertical_pairs += 1;
                        assert!(snapshot.rules.iter().any(|rule| rule.direction == crate::schema::snapshot::Grid3dDirection::Top && rule.allowed && rule.tile_a_id == below.tile_id && rule.tile_b_id == above.tile_id), "invalid vertical pair: {below:?} then {above:?}");
                    }
                }
                if blocks { assert_eq!(vertical_pairs, 31); }
                assert_eq!(payload.contradiction, !oracle.satisfiable);
                assert!((0..4096).any(|_| { drive_once(&mut job, &mut driver, 1); port.has_effects() }), "completion dispatches the instance-local transient commit");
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
fn a_large_grid_finishes_with_every_cell_decided() {
    use crate::schema::snapshot::{Grid3dRule, Grid3dDirection};
    let mut snapshot = crate::examples::blocks::snapshot();
    snapshot.width = 12;
    snapshot.height = 8;
    snapshot.depth = 8;
    snapshot.cell_sizes_x = vec![1.0; 12];
    snapshot.cell_sizes_y = vec![1.0; 8];
    snapshot.cell_sizes_z = vec![1.0; 8];
    snapshot.tiles.truncate(2);
    snapshot.pinned.clear();
    snapshot.masked.clear();
    snapshot.rules.clear();
    for direction in Grid3dDirection::ALL {
        for a in &snapshot.tiles {
            for b in &snapshot.tiles {
                snapshot.rules.push(Grid3dRule { id: snapshot.rules.len().to_string(), tile_a_id: a.id.clone(), tile_b_id: b.id.clone(), direction, allowed: true });
            }
        }
    }
    let mut job = Grid3dFillRunJob::new(identity(), Arc::new(snapshot.clone()), semio_plugin::ToolRunJobPort::default());
    let mut driver = TestJobDriver::new(semio_framework_job::allocate_operation_id(), Generation(1));
    let (mut ticks, mut complete) = (0, false);
    for _ in 0..10_000 {
        let Some(payload) = tick_payload(drive_once(&mut job, &mut driver, semio_framework_job::INTERACTIVE_LANE_FUEL)) else { continue };
        ticks += 1;
        if payload.done {
            assert_eq!(payload.states().len(), 768, "every grid cell must appear once");
            complete = !payload.contradiction && payload.decided == 768 && payload.decided_assignments(&snapshot).len() == 768;
            break;
        }
    }
    driver.close(&mut job);
    assert!(ticks > 1, "the run must publish partials while it works");
    assert!(complete, "the 768-cell model must finish without a contradiction");
}

#[test]
fn one_semantic_step_publishes_one_visible_turn() {
    let law: serde_json::Value = serde_json::from_str(semio_s_plugin_wfc_engine_oracle::step_context::SEMANTIC_STEP_VECTOR).unwrap();
    let snapshot = Arc::new(crate::examples::blocks::snapshot());
    let mut job = Grid3dFillRunJob::new(identity(), snapshot, semio_plugin::ToolRunJobPort::default());
    let mut driver = TestJobDriver::new(semio_framework_job::allocate_operation_id(), Generation(1));
    for _ in 0..500_000 {
        let bytes = driver.step_for_semantic(&mut job, semio_framework_job::INTERACTIVE_LANE_FUEL, law["start"].as_u64().unwrap(), |outcome| match outcome {
            Some(semio_framework_job::JobOutcomeBorrow::PreviewReady { payload, .. }) => Some((0..payload.page_count()).flat_map(|index| payload.page(index).unwrap().to_vec()).collect::<Vec<_>>()),
            Some(semio_framework_job::JobOutcomeBorrow::Complete { .. } | semio_framework_job::JobOutcomeBorrow::Fault { .. } | semio_framework_job::JobOutcomeBorrow::Cancelled { .. }) => panic!("run ended before a visible semantic step"),
            _ => None,
        });
        if let Some(bytes) = bytes {
            let tick = ToolRunTick::decode(&bytes).unwrap();
            let progress = tick.progress.expect("each preview has progress");
            if progress.completed > law["start"].as_u64().unwrap() {
                assert_eq!(progress.completed, law["expected"].as_u64().unwrap());
                assert_eq!(progress.total, None);
                let decided = progress.counters.iter().find(|counter| u64::from(counter.counter) == law["decidedCounter"].as_u64().unwrap()).expect("decided counter").value;
                let total = progress.counters.iter().find(|counter| u64::from(counter.counter) == law["totalCounter"].as_u64().unwrap()).expect("total counter").value;
                assert!(total > 1 && decided <= total, "the resolved projection must remain bounded");
                assert!(tick.payload.is_some(), "visible work must carry a preview");
                driver.close(&mut job);
                return;
            }
        }
    }
    driver.close(&mut job);
    panic!("semantic step never published visible work");
}

#[test]
fn a_changed_cell_rewrites_only_its_own_code() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🎞️changed-cells.json")).expect("fixture parses");
    for case in cases.as_array().expect("cases") {
        let number = |key: &str| case[key].as_u64().expect("number") as usize;
        let width = code_width(number("tiles"));
        let mut codes = CellCodes::filled(width, number("count"), number("initial") as u32);
        for change in case["changes"].as_array().expect("changes") {
            codes.set(change[0].as_u64().expect("index") as usize, change[1].as_u64().expect("code") as u32);
        }
        let (first, length) = (number("first"), number("length"));
        assert_eq!(codes.window(first, length), case["cells"].as_str().expect("cells"));
        assert_eq!(codes.window(first, length), pack_codes((first..first + length).map(|index| codes.get(index)), width));
    }
}

#[test]
fn a_tick_names_every_cell_that_looks_different() {
    let snapshot = Arc::new(crate::examples::blocks::snapshot());
    let mut job = Grid3dFillRunJob::new(identity(), snapshot, semio_plugin::ToolRunJobPort::default());
    let mut driver = TestJobDriver::new(semio_framework_job::allocate_operation_id(), Generation(1));
    let mut before: Option<Grid3dFillPayload> = None;
    let mut named = 0;
    for _ in 0..500_000 {
        let Some(payload) = tick_payload(drive_once(&mut job, &mut driver, 1)) else { continue };
        if let (Some(before), Some(changed)) = (before.as_ref(), payload.changed.as_ref()) {
            named += 1;
            assert_eq!(payload.revision, before.revision + 1);
            for (index, (was, is)) in before.states().iter().zip(payload.states()).enumerate() {
                assert!(*was == is || changed.contains(&(index as u32)), "cell {index} changed unnamed: {was:?} to {is:?}");
            }
        }
        let done = payload.done;
        before = Some(payload);
        if done {
            break;
        }
    }
    assert!(named > 0);
    driver.close(&mut job);
}

#[test]
fn every_refusal_has_both_texts_and_budgets_follow_the_document() {
    use crate::host::inferences::{headless_budget, refusal_index, REFUSALS};
    let rows: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🎞️refusals.json")).expect("fixture parses");
    let reasons = run_definition(&[]).reasons;
    for row in rows.as_array().expect("rows") {
        let text = |key: &str| row[key].as_str().expect("text");
        let at = refusal_index(text("code"));
        assert_eq!(REFUSALS[at], (text("code"), text("en"), text("de")));
        assert!(reasons.iter().any(|reason| reason.id == text("code") && reason.template == LocalizedLabel::native(REFUSALS[at].1, REFUSALS[at].2)));
    }
    assert_eq!(REFUSALS[refusal_index("wfc-checkpoint-overflow")].0, "wfc-checkpoint-truncated");
    assert_eq!(REFUSALS[refusal_index("anything else")].0, "wfc-internal-error");
    let budgets: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🎞️budgets.json")).expect("fixture parses");
    for case in budgets.as_array().expect("budgets") {
        let number = |key: &str| case[key].as_u64().expect("number");
        assert_eq!(headless_budget(number("cells"), number("patterns")), (number("items"), number("fuel"), number("microseconds")));
    }
}

#[test]
fn a_large_result_is_split_into_equal_runs_and_joined_only_when_complete() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🎞️parts.json")).expect("fixture parses");
    for case in cases["runs"].as_array().expect("runs") {
        let number = |key: &str| case[key].as_u64().expect("number") as usize;
        let expected: Vec<(usize, usize)> = serde_json::from_value(case["runs"].clone()).expect("pairs");
        assert_eq!(part_runs(number("total"), number("width") as u32, number("limit")), expected);
    }
    let tiles: Vec<String> = ["a", "b", "c"].map(String::from).to_vec();
    let codes = [2u32, 3, 4, 2, 5, 3, 1, 0, 4];
    let part = |at: u32, first: usize, count: usize| Grid3dFillPayload { source_revision: vec![7; 32], tiles: tiles.clone(), first: first as u32, count: count as u32, cells: pack_codes(codes[first..first + count].iter().copied(), code_width(tiles.len())), done: true, part: at, parts: 3, ..Default::default() };
    let text = |payload: Grid3dFillPayload| String::from_utf8(payload.encode()).expect("utf-8");
    let held = joined_payload(&joined_payload("", &text(part(0, 0, 4))), &text(part(1, 4, 4)));
    assert_eq!(Grid3dFillPayload::decode(held.as_bytes()).map(|payload| (payload.count, payload.parts)), Some((8, 3)));
    let joined = Grid3dFillPayload::decode(joined_payload(&held, &text(part(2, 8, 1))).as_bytes()).expect("complete");
    assert_eq!((joined.first, joined.count, joined.part, joined.parts, joined.cells), (0, 9, 0, 0, pack_codes(codes, code_width(tiles.len()))));
    assert!(joined_payload(&text(part(0, 0, 4)), &text(part(2, 8, 1))).is_empty(), "a gap drops everything held");
}

#[test]
fn a_tick_gathers_at_most_the_burst_of_the_grid() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🎞️bursts.json")).expect("fixture parses");
    for case in cases.as_array().expect("cases") {
        assert_eq!(tick_burst(case["openCells"].as_u64().expect("cells")), case["burst"].as_u64().expect("burst"));
    }
    let snapshot = Arc::new(crate::examples::blocks::snapshot());
    let mut job = Grid3dFillRunJob::new(identity(), snapshot, semio_plugin::ToolRunJobPort::default());
    let mut driver = TestJobDriver::new(semio_framework_job::allocate_operation_id(), Generation(1));
    let mut completed = 0;
    for _ in 0..10_000 {
        let Stepped::Tick(bytes) = drive_once(&mut job, &mut driver, semio_framework_job::INTERACTIVE_LANE_FUEL) else { continue };
        let tick = ToolRunTick::decode(&bytes).expect("tick decodes");
        let next = tick.progress.expect("progress").completed;
        assert!(next - completed <= tick_burst(47), "{completed} to {next}");
        completed = next;
        if tick.payload.as_ref().and_then(|bytes| Grid3dFillPayload::decode(bytes)).is_some_and(|payload| payload.done) {
            break;
        }
    }
    driver.close(&mut job);
}
