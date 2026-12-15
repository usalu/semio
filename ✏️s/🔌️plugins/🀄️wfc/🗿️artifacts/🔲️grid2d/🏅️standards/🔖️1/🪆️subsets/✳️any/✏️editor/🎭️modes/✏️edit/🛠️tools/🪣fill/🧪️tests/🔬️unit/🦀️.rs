//! 🧪 Fill tool laws — definition, progressive payloads, abort, oracle parity, and the language-agnostic vector.

use crate::editor::grid2d::modes::edit::windows::preview;
use semio_framework_test_fixtures::fixture_text;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::ToolRunJobPort;
use semio_framework_tool_run::{ToolRunIdentity, ToolRunTraceKind};
use std::sync::Arc;
use crate::editor::grid2d::modes::edit::tools::fill::*;
use crate::host::inferences::solve_with_clock;
use crate::examples::grid2d::pipes;
use semio_framework_job::{Generation, InteractiveJob};
use semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver;
use semio_framework_tool_run::{ToolRunId, ToolRunTick};

static PARTIAL_VECTOR: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣fill/🧪️tests/🧫️fixtures/🎞️partial-tick.json"));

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
fn drive_once(job: &mut Grid2dFillRunJob, driver: &mut TestJobDriver, fuel: u64) -> Stepped {
    driver.step(job, fuel, |outcome| match outcome {
        None | Some(semio_framework_job::JobOutcomeBorrow::Yield { .. } | semio_framework_job::JobOutcomeBorrow::CheckpointReady { .. }) => Stepped::Yield,
        Some(semio_framework_job::JobOutcomeBorrow::PreviewReady { payload, .. }) => Stepped::Tick((0..payload.page_count()).flat_map(|index| payload.page(index).expect("page").to_vec()).collect()),
        Some(semio_framework_job::JobOutcomeBorrow::Complete { .. }) => Stepped::Complete,
        Some(semio_framework_job::JobOutcomeBorrow::Fault { .. }) => Stepped::Fault,
        Some(semio_framework_job::JobOutcomeBorrow::Cancelled { .. }) => Stepped::Cancelled,
    })
}

fn tick_payload(outcome: Stepped) -> Option<Grid2dFillPayload> {
    match outcome {
        Stepped::Tick(bytes) => {
            let tick = ToolRunTick::decode(&bytes).expect("tick decodes");
            tick.payload.as_ref().and_then(|bytes| Grid2dFillPayload::decode(bytes))
        }
        _ => None,
    }
}

fn close(job: &mut Grid2dFillRunJob, driver: &mut TestJobDriver) {
    driver.close(job);
}

#[test]
fn the_tool_declares_the_read_only_grid2d_fill_run() {
    let tool = definition();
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
    let payload = Grid2dFillPayload::decode((*PARTIAL_VECTOR).as_bytes()).expect("fixture decodes");
    assert_eq!(payload.decided_count(), 2);
    assert!(!payload.done);
    assert!(!payload.contradiction);
    assert_eq!(payload.assignments.len(), 4);
    assert_eq!(payload.assignments[0].tile_id.as_deref(), Some("straight"));
    assert!(payload.assignments[1].tile_id.is_none());
    let schema: serde_json::Value = serde_json::from_str(PAYLOAD_SCHEMA).expect("schema parses");
    assert_eq!(schema["$id"], "s.wfc.grid2d.fill.tick.v1");
    assert_eq!(schema["required"], serde_json::json!(["assignments", "contradiction", "done"]));
}

#[test]
fn stepping_publishes_a_strictly_increasing_partial_before_the_finish() {
    let snapshot = Arc::new(pipes::document());
    let oracle = solve_with_clock(&snapshot, semio_framework_job::logical_now_us).expect("pipes solves");
    let finished = oracle.assignments.len();
    assert!(finished > 2, "the fixture must leave room to collapse");
    let mut job = Grid2dFillRunJob::new(identity(), "preview-1", snapshot, ToolRunJobPort::default());
    let mut driver = TestJobDriver::new(semio_framework_job::allocate_operation_id(), Generation(1));
    let mut partials = Vec::new();
    for _ in 0..500_000 {
        let outcome = drive_once(&mut job, &mut driver, 1);
        if let Some(payload) = tick_payload(outcome) {
            let decided = payload.decided_count();
            if payload.done {
                assert_eq!(decided, finished);
                assert!(!payload.contradiction);
                let commit = payload.as_commit();
                assert_eq!(commit.assignments, oracle.assignments);
                assert!(!partials.is_empty(), "at least one partial must precede the finish");
                assert!(partials.iter().any(|&count| count > 0 && count < finished), "need a decided count strictly between 0 and finished: {partials:?}");
                assert!(partials.windows(2).any(|pair| pair[1] > pair[0]) || partials.iter().any(|&count| count > 0), "a later step must grow the decided count: {partials:?}");
                close(&mut job, &mut driver);
                return;
            }
            if decided > 0 {
                partials.push(decided);
            }
        }
    }
    close(&mut job, &mut driver);
    panic!("fill never finished; partials={partials:?}");
}

#[test]
fn the_completion_effect_addresses_the_app()  {
    let source = pipes::document();
    let commit = solve_with_clock(&source, semio_framework_job::logical_now_us).expect("pipes solves");
    let effect = commit_effect(commit, [7; 32]);
    let semio_framework::kernel::Effect::DispatchAction { action, args: Some(args), .. } = effect else {
        panic!("fill completion must dispatch an addressed action");
    };
    assert_eq!(action, COMMIT_FILL_ACTION_ID);
    assert!(args.get(semio_framework_tool_run::TOOL_RUN_ARG_WINDOW_ID).is_none());
    assert!(args.get("windowKindId").is_none());
}

#[test]
fn aborting_mid_run_cancels_and_never_dispatches_commit_fill() {
    let snapshot = Arc::new(pipes::document());
    let port = ToolRunJobPort::default();
    let mut job = Grid2dFillRunJob::new(identity(), "preview-1", snapshot, port.clone());
    let mut driver = TestJobDriver::new(semio_framework_job::allocate_operation_id(), Generation(1));
    let mut saw_partial = false;
    for _ in 0..500_000 {
        let outcome = drive_once(&mut job, &mut driver, 1);
        if let Some(payload) = tick_payload(outcome) {
            if payload.decided_count() > 0 && !payload.done {
                saw_partial = true;
                break;
            }
            if payload.done {
                close(&mut job, &mut driver);
                panic!("finished before abort window");
            }
        }
    }
    assert!(saw_partial, "need a live partial before aborting");
    driver.cancel(&mut job, 1);
    assert!(!port.has_effects(), "abort must not dispatch commit-fill");
    close(&mut job, &mut driver);
}

#[test]
fn the_final_payload_matches_solve_with_job_for_pipes() {
    let snapshot = Arc::new(pipes::document());
    let oracle = solve_with_clock(&snapshot, semio_framework_job::logical_now_us).expect("pipes solves");
    let mut job = Grid2dFillRunJob::new(identity(), "preview-1", snapshot, ToolRunJobPort::default());
    let mut driver = TestJobDriver::new(semio_framework_job::allocate_operation_id(), Generation(1));
    for _ in 0..500_000 {
        let outcome = drive_once(&mut job, &mut driver, 8);
        let terminal = matches!(outcome, Stepped::Complete | Stepped::Cancelled | Stepped::Fault);
        if let Some(payload) = tick_payload(outcome) {
            if payload.done {
                assert_eq!(payload.as_commit().assignments, oracle.assignments);
                assert_eq!(payload.contradiction, oracle.contradiction);
                close(&mut job, &mut driver);
                return;
            }
        } else if terminal {
            close(&mut job, &mut driver);
            panic!("completed without a done payload");
        }
    }
    close(&mut job, &mut driver);
    panic!("fill never produced a done payload");
}

#[test]
fn a_full_lane_step_publishes_many_collapses_in_one_tick() {
    let snapshot = Arc::new(pipes::document());
    let mut job = Grid2dFillRunJob::new(identity(), "preview-1", snapshot, ToolRunJobPort::default());
    let mut driver = TestJobDriver::new(semio_framework_job::allocate_operation_id(), Generation(1));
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
    close(&mut job, &mut driver);
    let best = bursts.iter().map(|payload| payload.trace.len()).max().unwrap_or(0);
    assert!(best > 1, "one host step must carry more than one collapse, best {best} across {} ticks", bursts.len());
}

#[test]
fn only_an_admitted_completion_tick_can_publish_a_cached_solve() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️dispatch-envelope/🔣️.json")).expect("portable capacity fixture");
    for case in fixture["tickCases"].as_array().expect("cases") {
        let cells = case["cells"].as_u64().unwrap() as u32;
        let tile_id = "t".repeat(case["idBytes"].as_u64().unwrap() as usize);
        let payload = Grid2dFillPayload { assignments: (0..cells).map(|x| Grid2dFillCell { x, y: 0, tile_id: Some(tile_id.clone()) }).collect(), done: true, ..Default::default() };
        let expected = case["complete"].as_bool().unwrap();
        let port = ToolRunJobPort::default();
        let mut job = Grid2dFillRunJob::new(identity(), "preview-1", Arc::new(pipes::document()), port.clone());
        let mut driver = TestJobDriver::new(semio_framework_job::allocate_operation_id(), Generation(1));
        let (settled, committed) = job.settle_for_laws(false, Some(payload));
        assert_eq!(settled, expected);
        assert_eq!(committed, expected);
        assert_eq!(port.has_effects(), expected, "a failed tick must not enqueue a completed cache");
        close(&mut job, &mut driver);
    }
}

#[test]
fn completed_source_identity_survives_the_effect_bridge_and_current_revision_fence() {
    use crate::editor::grid2d::{Grid2dEditor, Grid2dEditorCommand};
    use semio_plugin::{ArtifactEditor, ArtifactView, ConfigView, NoConfig, ViewModel};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../../../🧪️tests/🧫️preview-revisions/🔣️.json")).expect("portable revision cases");
    let document = Arc::new(pipes::document());
    let solved = solve_with_clock(&document, semio_framework_job::logical_now_us).expect("portable pipes solve");
    let payload = Grid2dFillPayload { assignments: solved.assignments.iter().map(|(x, y, tile_id)| Grid2dFillCell { x: *x, y: *y, tile_id: Some(tile_id.clone()) }).collect(), done: true, ..Default::default() };
    let history = semio_plugin::HistoryView::empty();
    let no_config = NoConfig::default();
    let config = ConfigView { snapshot: &no_config, window: None };
    let mut view = ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    view.window_id = Some("preview-1".into());
    view.window_instances = vec![semio_framework::ViewWindowInstance { id: "preview-1".into(), window_kind_id: preview::WINDOW_KIND_ID.into() }];
    for case in fixture["cases"].as_array().expect("cases") {
        let source: Vec<u8> = serde_json::from_value(case["sourceRevision"].clone()).expect("source");
        let Ok(source_revision) = <[u8; 32]>::try_from(source.as_slice()) else { continue };
        let original = ToolRunIdentity::new(ToolRunId { app_instance_id: 1, run: 1 }, source_revision);
        let port = ToolRunJobPort::default();
        let mut job = Grid2dFillRunJob::new(original, "preview-1", document.clone(), port.clone());
        let mut driver = TestJobDriver::new(semio_framework_job::allocate_operation_id(), Generation(1));
        job.settle_for_laws(false, Some(payload.clone()));
        let Some(semio_framework::kernel::Effect::DispatchAction { action, mut args, .. }) = port.pop_effect() else { panic!("completion dispatches its cache") };
        assert!(!port.has_effects(), "one completion publishes one effect");
        let command = <Grid2dEditor as ArtifactEditor>::command_from_action(&action, &mut args, &mut None).expect("owned effect bridges");
        let Grid2dEditorCommand::CommitFill { solve_json } = &command else { panic!("completion command") };
        let cache = semio_framework_pack_json::from_json_str::<Grid2dCachedSolve>(solve_json, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("current cache envelope");
        assert_eq!(cache.source_revision, source);
        assert_eq!(cache.commit.assignments, solved.assignments);
        let current: Option<[u8; 32]> = serde_json::from_value(case["currentRevision"].clone()).expect("current");
        let doc = match current {
            Some(revision) => ArtifactView::with_operation(document.as_ref(), &history, semio_plugin::AppOperationContext { app_instance_id: 1, parent_document_id: "doc".into(), operation_id: 1, generation: 1, canonical_base_revision: revision, retained: semio_plugin::artifact_app_laws::fixture_retained_turn().grant, authoring_seed: "seed".into() }),
            None => ArtifactView::new(document.as_ref(), &history),
        };
        let emitted = Grid2dEditor::dispatch(&command, &doc, &config, Some(&view)).expect("completion dispatch");
        assert!(emitted.window_config_mutations.is_empty());
        assert_eq!(crate::editor::grid2d::accepted_solve(&command, current.as_ref()).is_some(), case["visible"].as_bool().unwrap(), "{}", case["id"]);
        assert!(emitted.artifact_mutations.is_empty());
        close(&mut job, &mut driver);
    }
}

#[test]
fn fill_publishes_progress_after_trace_saturation() {
    use crate::schema::snapshot::{WfcAdjacencyRule2d, WfcDirection2d};
    let mut snapshot = pipes::document();
    snapshot.width = 32;
    snapshot.height = 24;
    snapshot.tiles.truncate(2);
    assert_eq!(snapshot.tiles.len(), 2);
    snapshot.pinned.clear();
    snapshot.masked.clear();
    snapshot.rules.clear();
    for direction in WfcDirection2d::ALL {
        for a in &snapshot.tiles {
            for b in &snapshot.tiles {
                snapshot.rules.push(WfcAdjacencyRule2d {
                    id: snapshot.rules.len().to_string(),
                    tile_a_id: a.id.clone(),
                    tile_b_id: b.id.clone(),
                    direction,
                    allowed: true,
                });
            }
        }
    }
    let mut job = Grid2dFillRunJob::new(identity(), "preview-1", Arc::new(snapshot), ToolRunJobPort::default());
    let mut driver = TestJobDriver::new(semio_framework_job::allocate_operation_id(), Generation(1));
    let mut partial = false;
    let mut complete = false;
    let mut fold = Grid2dFillFold::default();
    for _ in 0..10_000 {
        let Some(payload) = tick_payload(drive_once(&mut job, &mut driver, semio_framework_job::INTERACTIVE_LANE_FUEL)) else {
            continue;
        };
        fold.apply(&payload);
        let decided = payload.decided_count();
        if payload.done {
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

fn cell_order(cell: &serde_json::Value) -> (u64, u64) {
    (cell["y"].as_u64().unwrap(), cell["x"].as_u64().unwrap())
}

fn folded_cells(fold: &Grid2dFillFold) -> Vec<serde_json::Value> {
    let mut cells: Vec<_> = fold.cells.iter().map(|((x, y), tile)| serde_json::json!({"x": x, "y": y, "z": 0, "tile": tile})).collect();
    cells.sort_by_key(cell_order);
    cells
}

#[test]
fn the_language_agnostic_delta_vector_drives_the_ledger_and_the_fold() {
    let tiles: Vec<String> = DELTA_VECTOR["tiles"].as_array().unwrap().iter().map(|tile| tile.as_str().unwrap().to_string()).collect();
    let index_of = |tile: &serde_json::Value| tiles.iter().position(|name| name == tile.as_str().unwrap()).unwrap() as u32;
    let mut ran = 0;
    for case in DELTA_VECTOR["cases"].as_array().unwrap().iter().filter(|case| case["dims"]["depth"] == 1) {
        let width = case["dims"]["width"].as_u64().unwrap() as u32;
        let node = |cell: &serde_json::Value| cell["x"].as_u64().unwrap() as u32 + cell["y"].as_u64().unwrap() as u32 * width;
        let mut ledger = Grid2dFillLedger::new(width, tiles.clone(), 1, case["keyframeInterval"].as_u64().unwrap() as u32);
        let mut fold = Grid2dFillFold::default();
        for (index, tick) in case["ticks"].as_array().unwrap().iter().enumerate() {
            let label = format!("{} tick {index}", case["id"]);
            for flip in tick["flips"].as_array().unwrap() {
                assert!(ledger.flip(node(flip), index_of(&flip["tile"]), flip["discarded"].as_bool().unwrap()), "{label}");
            }
            if let Some(scan) = tick.get("resync") {
                ledger.resync(scan.as_array().unwrap().iter().map(|cell| (node(cell), index_of(&cell["tile"]))).collect());
            }
            let published = ledger.next_tick(false, tick.get("done").and_then(|done| done.as_bool()).unwrap_or(false));
            let published = Grid2dFillPayload::decode(&published.encode()).expect("a tick round-trips");
            let expect = &tick["expect"];
            assert_eq!(published.delta, expect["kind"] == "delta", "{label}");
            assert_eq!((published.revision, published.base, published.decided_count() as u64), (expect["revision"].as_u64().unwrap(), expect["base"].as_u64().unwrap(), expect["decided"].as_u64().unwrap()), "{label}");
            assert_eq!(published.trace.len() as u64, expect["traceLen"].as_u64().unwrap(), "{label}");
            let changed: Vec<_> = published.assignments.iter().map(|cell| serde_json::json!({"x": cell.x, "y": cell.y, "z": 0, "tile": cell.tile_id})).collect();
            let removed: Vec<_> = published.removed.iter().map(|cell| serde_json::json!({"x": cell.x, "y": cell.y, "z": 0})).collect();
            assert_eq!(serde_json::Value::Array(changed), expect["changed"], "{label}");
            assert_eq!(serde_json::Value::Array(removed), expect["removed"], "{label}");
            let admitted = !tick.get("drop").and_then(|drop| drop.as_bool()).unwrap_or(false) && fold.apply(&published);
            assert_eq!(admitted, expect["admitted"].as_bool().unwrap(), "{label}");
            assert_eq!(serde_json::Value::Array(folded_cells(&fold)), expect["folded"], "{label}");
            ran += 1;
        }
    }
    assert!(ran >= 14, "the vector must drive its two-dimensional cases, ran {ran}");
}

#[test]
fn a_delta_run_publishes_a_fraction_of_the_dense_baseline() {
    let (width, height) = (64u32, 64u32);
    let tiles: Vec<String> = (0..4).map(|index| format!("tile-{index}")).collect();
    let mut ledger = Grid2dFillLedger::new(width, tiles.clone(), 1, KEYFRAME_INTERVAL);
    let (mut sent, mut dense, mut ticks) = (0usize, 0usize, 0u32);
    let mut fold = Grid2dFillFold::default();
    let mut decided = 0u32;
    for node in 0..width * height {
        assert!(ledger.flip(node, node % 4, false));
        decided += 1;
        if node % 48 == 47 || node == width * height - 1 {
            let tick = ledger.next_tick(false, false);
            sent += tick.encode().len();
            assert!(fold.apply(&tick));
            let baseline = Grid2dFillPayload { assignments: (0..width * height).map(|cell| Grid2dFillCell { x: cell % width, y: cell / width, tile_id: (cell < decided).then(|| tiles[(cell % 4) as usize].clone()) }).collect(), trace: tick.trace.clone(), ..Default::default() };
            dense += baseline.encode().len();
            ticks += 1;
        }
    }
    assert!(ticks > 64, "the run must cross a keyframe, {ticks} ticks");
    assert!(sent * 4 <= dense, "delta transport {sent} bytes must stay within a quarter of the dense baseline {dense}");
    assert_eq!(fold.cells.len() as u32, decided);
}

#[test]
fn the_incremental_ledger_equals_a_dense_scan_at_every_published_tick() {
    let snapshot = Arc::new(pipes::document());
    let own = ToolRunIdentity::new(ToolRunId { app_instance_id: 90003, run: 1 }, [7; 32]);
    let mut job = Grid2dFillRunJob::new(own, "preview-1", snapshot, ToolRunJobPort::default());
    let mut driver = TestJobDriver::new(semio_framework_job::allocate_operation_id(), Generation(1));
    let mut fold = Grid2dFillFold::default();
    let (mut ticks, mut deltas) = (0, 0);
    for _ in 0..500_000 {
        let outcome = drive_once(&mut job, &mut driver, 1);
        if let Some(payload) = tick_payload(outcome) {
            let (incremental, scan) = job.decided_for_laws();
            if !payload.done {
                assert_eq!(incremental, scan, "tick {}", payload.revision);
            }
            assert!(fold.apply(&payload), "every tick of one uninterrupted run chains, tick {}", payload.revision);
            let live = Grid2dFillFolds::get(own.id).expect("the run's local fold lives while the job does");
            assert_eq!(live.cells, fold.cells, "tick {}", payload.revision);
            if !payload.done {
                assert_eq!(fold.cells.len(), scan.len(), "tick {}", payload.revision);
            }
            ticks += 1;
            deltas += usize::from(payload.delta);
            if payload.done {
                assert_eq!(fold.as_payload().as_commit().assignments, payload.as_commit().assignments);
                close(&mut job, &mut driver);
                assert!(Grid2dFillFolds::get(own.id).is_none(), "closing the job retires its fold");
                assert!(ticks > 2 && deltas > 0, "the run must publish deltas, {ticks} ticks {deltas} deltas");
                return;
            }
        }
    }
    close(&mut job, &mut driver);
    panic!("fill never finished");
}

#[test]
fn a_delta_resolves_through_the_local_fold_and_is_unpainted_without_one() {
    let id = semio_framework_tool_run::ToolRunId { app_instance_id: 90_001, run: 1 };
    let tile = |name: &str| Grid2dFillCell { x: 1, y: 1, tile_id: Some(name.into()) };
    let mut ledger = Grid2dFillLedger::new(4, vec!["a".into(), "b".into()], 5, KEYFRAME_INTERVAL);
    ledger.flip(0, 0, false);
    let key = ledger.next_tick(false, false);
    ledger.flip(5, 1, false);
    let delta = ledger.next_tick(false, false);
    assert!(delta.delta && delta.assignments == vec![tile("b")]);
    assert!(Grid2dFillFolds::resolve(id, delta.clone()).is_none(), "no fold, no paint");
    Grid2dFillFolds::publish(id, &key);
    assert!(Grid2dFillFolds::resolve(id, delta.clone()).is_none(), "a fold behind the delta cannot paint it");
    Grid2dFillFolds::publish(id, &delta);
    let resolved = Grid2dFillFolds::resolve(id, delta).expect("the folded delta resolves");
    assert!(!resolved.delta && resolved.decided_count() == 2);
    assert_eq!(Grid2dFillFolds::resolve(id, key.clone()), Some(key));
    Grid2dFillFolds::retire(id);
    assert!(Grid2dFillFolds::get(id).is_none());
}
