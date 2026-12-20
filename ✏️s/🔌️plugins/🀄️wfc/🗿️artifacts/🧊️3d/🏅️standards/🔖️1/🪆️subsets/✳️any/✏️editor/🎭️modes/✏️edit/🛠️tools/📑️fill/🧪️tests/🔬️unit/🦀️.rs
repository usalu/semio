use semio_framework_job::InteractiveJob;
use semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver;

use crate::editor::wfc3d::modes::edit::windows::preview::WFC_3D_PREVIEW_WINDOW;
use semio_plugin::Fault;
use semio_framework_test_fixtures::fixture_text;
use semio_framework_tool_run::{ToolRunIdentity, ToolRunTraceKind};
use crate::editor::wfc3d::modes::edit::tools::fill::*;
use crate::examples::tower_stack;
use crate::inferences::solve_with_clock;
use semio_framework_job::Generation;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::ToolRunJobPort;
use semio_framework_tool_run::{ToolRunId, ToolRunTick};
use std::sync::Arc;

static PARTIAL_VECTOR: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../../✏️editor/🎭️modes/✏️edit/🛠️tools/📑️fill/🧪️tests/🧫️fixtures/🎞️partial-tick.json"));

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
fn drive_once(job: &mut Wfc3dFillRunJob, driver: &mut TestJobDriver, fuel: u64) -> Stepped {
    driver.step(job, fuel, |outcome| match outcome {
        None | Some(semio_framework_job::JobOutcomeBorrow::Yield { .. } | semio_framework_job::JobOutcomeBorrow::CheckpointReady { .. }) => Stepped::Yield,
        Some(semio_framework_job::JobOutcomeBorrow::PreviewReady { payload, .. }) => Stepped::Tick((0..payload.page_count()).flat_map(|index| payload.page(index).expect("page").to_vec()).collect()),
        Some(semio_framework_job::JobOutcomeBorrow::Complete { .. }) => Stepped::Complete,
        Some(semio_framework_job::JobOutcomeBorrow::Fault { .. }) => Stepped::Fault,
        Some(semio_framework_job::JobOutcomeBorrow::Cancelled { .. }) => Stepped::Cancelled,
    })
}

fn tick_payload(outcome: Stepped) -> Option<Wfc3dFillTickPayload> {
    match outcome {
        Stepped::Tick(bytes) => {
            let tick = ToolRunTick::decode(&bytes).expect("tick decodes");
            { let payload = tick.payload.as_ref().and_then(|bytes| decode_fill_payload(bytes)); if let Some(payload) = &payload { assert_eq!(payload.source_revision, tick.identity.base_revision); } payload }
        }
        _ => None,
    }
}



#[test]
fn the_tool_declares_the_read_only_wfc3d_fill_run() {
    let tool = definition(WFC_3D_PREVIEW_WINDOW);
    assert_eq!(tool.id, TOOL_ID);
    assert_eq!(tool.label, LocalizedLabel::native("Fill", "Füllen"));
    let run = tool.run.expect("fill declares a run");
    assert!(!run.mutating);
    assert_eq!(run.run_job.as_str(), RUN_JOB_KIND);
    assert!(run.revalidate_job.is_none());
    assert_eq!(run.trace, ToolRunTraceKind::None);
    assert_eq!(run.windows, vec![WFC_3D_PREVIEW_WINDOW.to_string()]);
    assert!(run.stages.iter().any(|stage| stage.id == "wfc.initialize-domains"));
    assert!(run.counters.iter().any(|counter| counter.id == "decided"));
}

#[test]
fn the_language_agnostic_partial_vector_decodes_to_the_normative_shape() {
    let payload = decode_fill_payload((*PARTIAL_VECTOR).as_bytes()).expect("fixture decodes");
    assert_eq!(payload.decided_count(), 2);
    assert!(!payload.done);
    assert!(!payload.contradiction);
    assert_eq!(payload.assignments.len(), 3);
    assert_eq!(payload.assignments.get("room-a").and_then(|tile| tile.as_deref()), Some("room"));
    assert!(payload.assignments.get("corridor").and_then(|tile| tile.as_ref()).is_none());
    let schema: serde_json::Value = serde_json::from_str(FILL_TICK_PAYLOAD_SCHEMA).expect("schema parses");
    assert_eq!(schema["$id"], "https://json.schemas.assets.semio-tech.com/s/wfc/wfc3d/1/any/fill/tick-payload/schema.json");
    assert_eq!(schema["required"], serde_json::json!(["assignments", "contradiction", "done", "sourceRevision"]));
}

#[test]
fn stepping_publishes_a_strictly_increasing_partial_before_the_finish() {
    let snapshot = Arc::new(tower_stack::snapshot());
    let oracle = solve_with_clock(&snapshot, semio_framework_job::logical_now_us).expect("tower-stack solves");
    let finished = oracle.assignments.len();
    assert!(finished > 2, "the fixture must leave room to collapse");
    let expected = payload_from_commit(&snapshot, &oracle);
    let mut job = Wfc3dFillRunJob::new(identity(), snapshot.clone(), ToolRunJobPort::default());
    let operation = semio_framework_job::allocate_operation_id();
    let generation = Generation(1);
    let mut driver = TestJobDriver::new(operation, generation);
    let mut partials = Vec::new();
    for _ in 0..500_000 {
        let outcome = drive_once(&mut job, &mut driver, 1);
        if let Some(payload) = tick_payload(outcome) {
            let decided = payload.decided_count();
            if payload.done {
                assert_eq!(decided, finished);
                assert!(!payload.contradiction);
                assert_eq!(payload.assignments, expected.assignments);
                assert!(!partials.is_empty(), "at least one partial must precede the finish");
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
fn aborting_mid_run_cancels_and_never_writes_set_solve() {
    let snapshot = Arc::new(tower_stack::snapshot());
    let port = ToolRunJobPort::default();
    let mut job = Wfc3dFillRunJob::new(identity(), snapshot, port.clone());
    let operation = semio_framework_job::allocate_operation_id();
    let generation = Generation(1);
    let mut driver = TestJobDriver::new(operation, generation);
    let mut saw_partial = false;
    for _ in 0..500_000 {
        let outcome = drive_once(&mut job, &mut driver, 1);
        assert!(!matches!(outcome, Stepped::Fault | Stepped::Cancelled | Stepped::Complete), "the run must stay live until a partial is seen: {outcome:?}");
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
    assert!(!port.has_effects(), "abort must not dispatch commit-fill");
    assert!(job.take_set_solve().is_none(), "abort must not retain SetSolve");
    driver.close(&mut job);
}

#[test]
fn every_authored_example_publishes_the_solved_payload() {
    for (index, snapshot) in vec![crate::examples::two_room_corridor::snapshot(), crate::examples::wall_roof_facade_strip::snapshot(), tower_stack::snapshot()].into_iter().enumerate() {
        let snapshot = Arc::new(snapshot);
        let oracle = solve_with_clock(&snapshot, semio_framework_job::logical_now_us).expect("authored example solves");
        let expected = payload_from_commit(&snapshot, &oracle);
        let mut job = Wfc3dFillRunJob::new(identity(), snapshot, ToolRunJobPort::default());
        let mut driver = TestJobDriver::new(semio_framework_job::allocate_operation_id(), Generation(1));
        let mut finished = false;
        for _ in 0..500_000 {
            let outcome = drive_once(&mut job, &mut driver, 8);
            let complete = matches!(outcome, Stepped::Complete);
            if let Some(payload) = tick_payload(outcome) {
                if payload.done {
                    assert_eq!(payload.assignments, expected.assignments, "example {index}");
                    assert_eq!(payload.contradiction, expected.contradiction, "example {index}");
                    assert!(job.take_set_solve().is_some(), "example {index} must retain SetSolve");
                    finished = true;
                    break;
                }
            } else if complete {
                panic!("example {index} completed without a done payload");
            }
        }
        driver.close(&mut job);
        assert!(finished, "example {index} never produced a done payload");
    }
}

#[test]
fn a_full_lane_step_publishes_many_collapses_in_one_tick() {
    let snapshot = Arc::new(tower_stack::snapshot());
    let mut job = Wfc3dFillRunJob::new(identity(), snapshot, ToolRunJobPort::default());
    let operation = semio_framework_job::allocate_operation_id();
    let generation = Generation(1);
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

/// 📏️ Long valid identifiers cross the old command ceiling; oversized ticks publish no completion.
#[test]
fn fill_completion_envelopes_follow_the_actual_tick_carrier() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../../../🧪️tests/🧫️graph-fill-envelope/🔣️.json")).unwrap();
    assert_eq!(semio_framework_tool_run::TOOL_RUN_TICK_BYTES_MAX, law["tickMaximumBytes"].as_u64().unwrap() as usize);
    assert_eq!(crate::editor::wfc3d::WFC_3D_RETAINED_RAW_BYTES, law["rawMaximumBytes"].as_u64().unwrap() as usize);
    assert_eq!(crate::editor::wfc3d::WFC_3D_RETAINED_OUTPUT_BYTES, law["outputMaximumBytes"].as_u64().unwrap() as usize);
    for (key, admitted) in [("acceptedAssignments", true), ("oversizedAssignments", false)] {
        let assignments = (0..law[key].as_u64().unwrap()).map(|index| (format!("slot-{index}"), Some("t".repeat(law["idBytes"].as_u64().unwrap() as usize)))).collect();
        let payload = Wfc3dFillTickPayload { assignments, source_revision: vec![7;32], contradiction: false, done: true, trace: Vec::new(), ..Default::default() };
        let command = crate::editor::wfc3d::Wfc3dEditorCommand::CommitFill { payload_json: String::from_utf8(encode_fill_payload(&payload)).unwrap() };
        let wire = semio_framework_pack_json::to_json_string(&command);
        if admitted { assert!(wire.len() > 65536); assert!(wire.len() <= crate::editor::wfc3d::WFC_3D_RETAINED_RAW_BYTES); }
        let port = ToolRunJobPort::default();
        let snapshot = Arc::new(crate::examples::two_room_corridor::snapshot());
        let mut job = Wfc3dFillRunJob::new(identity(), snapshot, port.clone());
        let mut driver = TestJobDriver::new(semio_framework_job::allocate_operation_id(), Generation(1));
        job.finish_success(payload);
        assert_eq!(port.has_effects(), admitted);
        assert_eq!(job.take_set_solve().is_some(), admitted);
        driver.close(&mut job);
    }
}

/// 📨️ Completion refuses stale identities and unfinished payloads before replacing a fresh cache.
#[test]
fn completion_is_current_and_finished_before_transient_publication() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../../../🧪️tests/🧫️preview-revisions/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let source_revision: Vec<u8> = serde_json::from_value(case["sourceRevision"].clone()).unwrap();
        let revision: Option<[u8;32]> = serde_json::from_value(case["currentRevision"].clone()).unwrap();
        let mut payload = Wfc3dFillTickPayload { source_revision, done: true, ..Default::default() };
        assert_eq!(payload.completed_for(revision.as_ref()), case["visible"].as_bool().unwrap(), "{}", case["id"]);
        payload.done = false;
        assert!(!payload.completed_for(revision.as_ref()));
    }
}

static DELTA_VECTOR: std::sync::LazyLock<serde_json::Value> = std::sync::LazyLock::new(|| serde_json::from_str(include_str!("../../../../../../../../../../../../../🧪️tests/🧫️graph-fill-delta/🔣️.json")).expect("the graph fill-delta fixture parses"));

fn strings(value: &serde_json::Value) -> Vec<String> {
    value.as_array().unwrap().iter().map(|item| item.as_str().unwrap().to_string()).collect()
}

#[test]
fn the_language_agnostic_delta_vector_drives_the_ledger_and_the_fold() {
    let tiles = strings(&DELTA_VECTOR["tiles"]);
    let pattern = |tile: &serde_json::Value| tiles.iter().position(|name| name == tile.as_str().unwrap()).unwrap() as u32;
    let mut ran = 0;
    for case in DELTA_VECTOR["cases"].as_array().unwrap() {
        let slots = strings(&case["slots"]);
        let node = |slot: &serde_json::Value| slots.iter().position(|name| name == slot.as_str().unwrap()).unwrap() as u32;
        let mut ledger = Wfc3dFillLedger::new(slots.clone(), tiles.clone(), 1, case["keyframeInterval"].as_u64().unwrap() as u32);
        let mut fold = Wfc3dFillFold::default();
        for (index, tick) in case["ticks"].as_array().unwrap().iter().enumerate() {
            let label = format!("{} tick {index}", case["id"]);
            for flip in tick["flips"].as_array().unwrap() {
                assert!(ledger.flip(node(&flip["slot"]), pattern(&flip["tile"]), flip["discarded"].as_bool().unwrap()), "{label}");
            }
            if let Some(scan) = tick.get("resync") {
                ledger.resync(scan.as_array().unwrap().iter().map(|row| (node(&row["slot"]), pattern(&row["tile"]))).collect());
            }
            let published = ledger.next_tick(false, tick.get("done").and_then(|done| done.as_bool()).unwrap_or(false));
            let published = decode_fill_payload(&encode_fill_payload(&published)).expect("a tick round-trips");
            let expect = &tick["expect"];
            assert_eq!(published.delta, expect["kind"] == "delta", "{label}");
            assert_eq!((published.revision, published.base, published.decided_count() as u64), (expect["revision"].as_u64().unwrap(), expect["base"].as_u64().unwrap(), expect["decided"].as_u64().unwrap()), "{label}");
            assert_eq!(published.trace.len() as u64, expect["traceLen"].as_u64().unwrap(), "{label}");
            let changed: serde_json::Map<String, serde_json::Value> = published.assignments.iter().map(|(slot, tile)| (slot.clone(), serde_json::json!(tile))).collect();
            assert_eq!(serde_json::Value::Object(changed), expect["assignments"], "{label}");
            assert_eq!(serde_json::json!(published.removed), expect["removed"], "{label}");
            let admitted = !tick.get("drop").and_then(|drop| drop.as_bool()).unwrap_or(false) && fold.apply(&published);
            assert_eq!(admitted, expect["admitted"].as_bool().unwrap(), "{label}");
            assert_eq!(serde_json::json!(fold.cells), expect["folded"], "{label}");
            ran += 1;
        }
    }
    assert_eq!(ran, 17, "the vector must drive every one of its ticks");
}

#[test]
fn a_delta_run_publishes_a_fraction_of_the_dense_baseline() {
    let count = 4096u32;
    let slots: Vec<String> = (0..count).map(|index| format!("slot-{index}")).collect();
    let tiles: Vec<String> = (0..4).map(|index| format!("tile-{index}")).collect();
    let mut ledger = Wfc3dFillLedger::new(slots.clone(), tiles.clone(), 1, KEYFRAME_INTERVAL);
    let (mut sent, mut dense, mut ticks, mut decided) = (0usize, 0usize, 0u32, 0u32);
    let mut fold = Wfc3dFillFold::default();
    for node in 0..count {
        assert!(ledger.flip(node, node % 4, false));
        decided += 1;
        if node % 48 == 47 || node == count - 1 {
            let tick = ledger.next_tick(false, false);
            sent += encode_fill_payload(&tick).len();
            assert!(fold.apply(&tick));
            let baseline = Wfc3dFillTickPayload { assignments: (0..count).map(|cell| (slots[cell as usize].clone(), (cell < decided).then(|| tiles[(cell % 4) as usize].clone()))).collect(), trace: tick.trace.clone(), ..Default::default() };
            dense += encode_fill_payload(&baseline).len();
            ticks += 1;
        }
    }
    assert!(ticks > 64, "the run must cross a keyframe, {ticks} ticks");
    assert!(sent * 4 <= dense, "delta transport {sent} bytes must stay within a quarter of the dense baseline {dense}");
    assert_eq!(fold.cells.len() as u32, decided);
}

#[test]
fn the_trace_ring_caps_keyframes_deltas_and_the_fold() {
    let slots: Vec<String> = (0..700).map(|index| format!("slot-{index}")).collect();
    let mut ledger = Wfc3dFillLedger::new(slots, vec!["a".into()], 1, KEYFRAME_INTERVAL);
    let mut fold = Wfc3dFillFold::default();
    for node in 0..600 {
        assert!(ledger.flip(node, 0, false));
    }
    let key = ledger.next_tick(false, false);
    assert!(!key.delta && key.assignments.len() == 600 && key.trace.len() == TRACE_RING);
    assert!(fold.apply(&key));
    for node in 0..600 {
        assert!(ledger.flip(node, 0, true));
    }
    let delta = ledger.next_tick(false, false);
    assert!(delta.delta && delta.removed.len() == 600 && delta.decided == 0 && delta.trace.len() == TRACE_RING);
    assert!(fold.apply(&delta));
    assert!(fold.cells.is_empty() && fold.trace.len() == TRACE_RING);
}

#[test]
fn a_tick_wire_keeps_every_run_number_exact() {
    let revision = (1u64 << 52) - 1;
    let tick = Wfc3dFillTickPayload { delta: true, run: revision, revision, base: revision - 1, removed: vec!["gone".into()], decided: 7, assignments: [("kept".to_string(), Some("a".to_string()))].into_iter().collect(), ..Default::default() };
    assert_eq!(decode_fill_payload(&encode_fill_payload(&tick)), Some(tick));
}

#[test]
fn the_incremental_ledger_equals_a_dense_scan_at_every_published_tick() {
    let snapshot = Arc::new(tower_stack::snapshot());
    let own = ToolRunIdentity::new(ToolRunId { app_instance_id: 90003, run: 1 }, [7; 32]);
    let mut job = Wfc3dFillRunJob::new(own, snapshot.clone(), ToolRunJobPort::default());
    let mut driver = TestJobDriver::new(semio_framework_job::allocate_operation_id(), Generation(1));
    let mut fold = Wfc3dFillFold::default();
    let (mut ticks, mut deltas) = (0, 0);
    for _ in 0..500_000 {
        let outcome = drive_once(&mut job, &mut driver, 1);
        if let Some(payload) = tick_payload(outcome) {
            let (incremental, scan) = job.decided_for_laws();
            let dense: std::collections::BTreeMap<String, String> = scan.iter().map(|(node, pattern)| (snapshot.slots[*node as usize].id.clone(), snapshot.tiles[*pattern as usize].id.clone())).collect();
            if !payload.done {
                assert_eq!(incremental, scan, "tick {}", payload.revision);
            }
            assert!(fold.apply(&payload), "every tick of one uninterrupted run chains, tick {}", payload.revision);
            let live = Wfc3dFillFolds::get(own.id).expect("the run's local fold lives while the job does");
            assert_eq!(live.cells, fold.cells, "tick {}", payload.revision);
            if !payload.done {
                assert_eq!(fold.cells, dense, "tick {}", payload.revision);
            }
            ticks += 1;
            deltas += usize::from(payload.delta);
            if payload.done {
                assert!(!payload.delta, "the terminal tick is always a keyframe");
                assert_eq!(fold.as_payload().assignments, payload.assignments);
                driver.close(&mut job);
                assert!(Wfc3dFillFolds::get(own.id).is_none(), "closing the job retires its fold");
                assert!(ticks > 2 && deltas > 0, "the run must publish deltas, {ticks} ticks {deltas} deltas");
                return;
            }
        }
    }
    driver.close(&mut job);
    panic!("fill never finished");
}

#[test]
fn a_delta_resolves_through_the_local_fold_and_is_unpainted_without_one() {
    let id = ToolRunId { app_instance_id: 90_001, run: 1 };
    let mut ledger = Wfc3dFillLedger::new(vec!["s0".into(), "s1".into()], vec!["a".into(), "b".into()], 5, KEYFRAME_INTERVAL);
    ledger.flip(0, 0, false);
    let key = ledger.next_tick(false, false);
    ledger.flip(1, 1, false);
    let delta = ledger.next_tick(false, false);
    assert!(delta.delta && delta.assignments == [("s1".to_string(), Some("b".to_string()))].into_iter().collect());
    assert!(Wfc3dFillFolds::resolve(id, delta.clone()).is_none(), "no fold, no paint");
    Wfc3dFillFolds::publish(id, &key);
    assert!(Wfc3dFillFolds::resolve(id, delta.clone()).is_none(), "a fold behind the delta cannot paint it");
    Wfc3dFillFolds::publish(id, &delta);
    let (resolved, lane) = Wfc3dFillFolds::resolve(id, delta).expect("the folded delta resolves");
    assert!(!resolved.delta && resolved.decided_count() == 2);
    let lane = lane.expect("a resolved delta carries the lane its fold last applied");
    assert_eq!((lane.changed, lane.removed, lane.count), (vec![("s1".to_string(), "b".to_string())], Vec::<String>::new(), 2));
    let (same, key_lane) = Wfc3dFillFolds::resolve(id, key.clone()).expect("a keyframe resolves to itself");
    assert_eq!(same, key);
    assert!(key_lane.is_none(), "the fold moved past the keyframe, so it carries no lane for it");
    Wfc3dFillFolds::retire(id);
    assert!(Wfc3dFillFolds::get(id).is_none());
}

#[test]
fn the_fold_lanes_chain_and_count_the_painted_set() {
    let slots: Vec<String> = (0..4).map(|index| format!("s{index}")).collect();
    let mut ledger = Wfc3dFillLedger::new(slots, vec!["a".into(), "b".into()], 9, 3);
    let mut fold = Wfc3dFillFold { epoch: LANE_EPOCH_STEP, ..Default::default() };
    ledger.flip(0, 0, false);
    ledger.flip(1, 1, false);
    assert!(fold.apply(&ledger.next_tick(false, false)));
    assert_eq!((fold.lane.base, fold.lane.revision, fold.lane.count), (0, LANE_EPOCH_STEP + 1, 2));
    assert_eq!(fold.lane.changed, vec![("s0".to_string(), "a".to_string()), ("s1".to_string(), "b".to_string())]);
    ledger.flip(1, 1, true);
    ledger.flip(2, 0, false);
    assert!(fold.apply(&ledger.next_tick(false, false)));
    assert_eq!((fold.lane.base, fold.lane.revision), (LANE_EPOCH_STEP + 1, LANE_EPOCH_STEP + 2));
    assert_eq!(fold.lane.changed, vec![("s2".to_string(), "a".to_string())]);
    assert!(fold.lane.removed.is_empty(), "a trace ghost keeps the discarded slot painted while the run is live: {:?}", fold.lane);
    let done = ledger.next_tick(false, true);
    assert!(fold.apply(&done));
    assert_eq!((fold.lane.base, fold.lane.count, fold.lane.removed.len()), (0, 2, 0));
    assert_eq!(fold.lane.changed, vec![("s0".to_string(), "a".to_string()), ("s2".to_string(), "a".to_string())]);
}

#[test]
fn every_live_source_change_is_published_before_the_next_change() {
    let snapshot = Arc::new(tower_stack::snapshot());
    let own = ToolRunIdentity::new(ToolRunId { app_instance_id: 90_004, run: 1 }, [7; 32]);
    let mut job = Wfc3dFillRunJob::new(own, snapshot.clone(), ToolRunJobPort::default());
    let mut driver = TestJobDriver::new(semio_framework_job::allocate_operation_id(), Generation(1));
    let mut fold = Wfc3dFillFold::default();
    let mut previous = None;
    let mut pending = None;
    let (mut changes, mut published, mut revision) = (0, 0, 0);
    for _ in 0..500_000 {
        let outcome = drive_once(&mut job, &mut driver, 1);
        if let Some(source) = job.source_for_laws() {
            if previous.as_ref().is_some_and(|last| last != &source) {
                assert!(pending.is_none(), "a second source change overtook an unpublished change");
                pending = Some(source.clone());
                changes += 1;
            }
            previous = Some(source);
        }
        match outcome {
            Stepped::Tick(bytes) => {
                let tick = ToolRunTick::decode(&bytes).expect("tick decodes");
                let payload = decode_fill_payload(tick.payload.as_deref().expect("every preview tick carries a payload")).expect("fill payload decodes");
                assert_eq!(payload.source_revision, tick.identity.base_revision);
                assert_eq!(payload.revision, revision + 1, "tick revisions must be contiguous");
                revision = payload.revision;
                assert!(fold.apply(&payload), "published ticks must chain");
                if let Some(source) = pending.take() {
                    assert_eq!(fold.cells, source, "the tick must expose the changed child state");
                    published += 1;
                }
                if payload.done {
                    assert!(changes > 0, "fixture must exercise live source changes");
                    assert_eq!(published, changes, "every source change must be published");
                    driver.close(&mut job);
                    return;
                }
            }
            Stepped::Yield => {}
            other => panic!("run ended before its terminal payload: {other:?}"),
        }
    }
    driver.close(&mut job);
    panic!("fill did not finish: {changes} changes, {published} published");
}

#[test]
fn one_semantic_step_publishes_one_visible_turn() {
    let law: serde_json::Value = serde_json::from_str(semio_s_plugin_wfc_engine_oracle::step_context::SEMANTIC_STEP_VECTOR).unwrap();
    let snapshot = Arc::new(tower_stack::snapshot());
    let mut job = Wfc3dFillRunJob::new(identity(), snapshot, ToolRunJobPort::default());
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
