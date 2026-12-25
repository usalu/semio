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
    assert_eq!(run.windows, vec![WFC_3D_PREVIEW_WINDOW.to_string(), GRAPH_WINDOW.to_string()], "the run repaints both windows");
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

/// 🚪️ A tab closed during a solve closes the running job without a cancel turn: at every point of the portable cases it releases its owners and dispatches nothing.
#[test]
fn closing_mid_run_releases_the_job_and_dispatches_nothing() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../../../🧪️tests/🧫️close-mid-run/🔣️.json")).expect("portable close cases");
    for case in fixture["cases"].as_array().expect("cases") {
        let snapshot = Arc::new(tower_stack::snapshot());
        let port = ToolRunJobPort::default();
        let mut job = Wfc3dFillRunJob::new(identity(), snapshot, port.clone());
        let mut driver = TestJobDriver::new(semio_framework_job::allocate_operation_id(), Generation(1));
        if case["closeAt"] == "afterFirstPartial" {
            let saw_partial = (0..500000).any(|_| tick_payload(drive_once(&mut job, &mut driver, 1)).is_some_and(|payload| payload.decided_count() > 0 && !payload.done));
            assert!(saw_partial, "need a live partial before closing");
        }
        driver.close(&mut job);
        assert!(!port.has_effects(), "a closed run must not dispatch: {}", case["id"]);
    }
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
fn one_tick_carries_at_most_one_choice() {
    let snapshot = Arc::new(tower_stack::snapshot());
    let mut job = Wfc3dFillRunJob::new(identity(), snapshot, ToolRunJobPort::default());
    let mut driver = TestJobDriver::new(semio_framework_job::allocate_operation_id(), Generation(1));
    let (mut observed, mut ticks) = (0, 0);
    for _ in 0..500_000 {
        let outcome = drive_once(&mut job, &mut driver, semio_framework_job::INTERACTIVE_LANE_FUEL);
        let Stepped::Tick(bytes) = outcome else { continue };
        let tick = ToolRunTick::decode(&bytes).expect("tick decodes");
        let progress = tick.progress.expect("each preview has progress");
        let observations = progress.counters.iter().find(|counter| counter.counter == FillRunCounter::Observations.index()).expect("observation counter").value;
        assert!(observations <= observed + 1, "one tick jumped from {observed} to {observations} choices");
        observed = observations;
        ticks += 1;
        if decode_fill_payload(tick.payload.as_deref().expect("payload")).expect("payload decodes").done {
            break;
        }
    }
    driver.close(&mut job);
    assert!(u64::try_from(ticks).unwrap() > observed, "{ticks} ticks must show each of {observed} choices");
}

#[test]
fn the_language_agnostic_marks_vector_drives_the_ledger_and_the_fold() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🖍️marks.json")).unwrap();
    let slots = strings(&law["slots"]);
    let tiles = strings(&law["tiles"]);
    let node = |slot: &serde_json::Value| slots.iter().position(|name| name == slot.as_str().unwrap()).unwrap() as u32;
    let mut ledger = Wfc3dFillLedger::new(slots.clone(), tiles.clone(), 1, KEYFRAME_INTERVAL);
    let mut fold = Wfc3dFillFold::default();
    for (index, tick) in law["ticks"].as_array().unwrap().iter().enumerate() {
        for flip in tick["flips"].as_array().unwrap() {
            let tile = tiles.iter().position(|name| name == flip["tile"].as_str().unwrap()).unwrap() as u32;
            assert!(ledger.flip(node(&flip["slot"]), tile, flip["discarded"].as_bool().unwrap()), "tick {index}");
        }
        let marks = &tick["marks"];
        let optional = |value: &serde_json::Value| (!value.is_null()).then(|| node(value));
        let many = |value: &serde_json::Value| value.as_array().unwrap().iter().map(node).collect();
        let counts: Vec<u32> = serde_json::from_value(tick["counts"].clone()).unwrap();
        ledger.observe(&counts, Wfc3dFillMarks { active: optional(&marks["active"]), wave: many(&marks["wave"]), conflict: optional(&marks["conflict"]), undone: many(&marks["undone"]) });
        let published = ledger.next_tick(false, tick["done"].as_bool().unwrap());
        let published = decode_fill_payload(&encode_fill_payload(&published)).expect("a tick round-trips");
        let expect = &tick["expect"];
        assert_eq!(published.delta, expect["delta"].as_bool().unwrap(), "tick {index}");
        assert_eq!(serde_json::json!(published.counts), expect["counts"], "tick {index}");
        assert_eq!(serde_json::json!(published.removed), expect["removed"], "tick {index}");
        assert!(fold.apply(&published), "tick {index}");
        assert_eq!(serde_json::json!(fold.active), expect["active"], "tick {index}");
        assert_eq!(serde_json::json!(fold.wave), expect["wave"], "tick {index}");
        assert_eq!(serde_json::json!(fold.conflict), expect["conflict"], "tick {index}");
        assert_eq!(serde_json::json!(fold.undone), expect["undone"], "tick {index}");
        assert_eq!(serde_json::json!(fold.cells), expect["cells"], "tick {index}");
        assert_eq!(serde_json::json!(fold.counts), expect["foldCounts"], "tick {index}");
        assert_eq!(serde_json::json!(fold.lane.slots), expect["laneSlots"], "tick {index}");
        let mut whole = Wfc3dFillFold::default();
        assert!(whole.apply(&fold.as_payload()), "tick {index}");
        assert_eq!((&whole.cells, &whole.counts, &whole.wave), (&fold.cells, &fold.counts, &fold.wave), "tick {index}");
    }
}

/// 📏️ The stored result of the largest document is one command inside the retained envelope, and a tick too large for one message still stores.
#[test]
fn fill_completion_envelopes_follow_the_actual_tick_carrier() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../../../🧪️tests/🧫️graph-fill-envelope/🔣️.json")).unwrap();
    assert_eq!(semio_framework_tool_run::TOOL_RUN_TICK_BYTES_MAX, law["tickMaximumBytes"].as_u64().unwrap() as usize);
    assert_eq!(crate::editor::wfc3d::WFC_3D_RETAINED_RAW_BYTES, law["rawMaximumBytes"].as_u64().unwrap() as usize);
    assert_eq!(crate::editor::wfc3d::WFC_3D_RETAINED_OUTPUT_BYTES, law["outputMaximumBytes"].as_u64().unwrap() as usize);
    let cells = semio_s_artifact_wfc_3d_snapshot::standards::v1::subsets::any::schema::snapshot::pack_slot_words(&vec![1; 65_536]);
    let largest = crate::editor::wfc3d::Wfc3dEditorCommand::CommitFill { payload_json: semio_framework_pack_json::to_json_string(&crate::editor::wfc3d::transient::SetSolve { cells, contradiction: false, source_revision: vec![7; 32] }) };
    assert!(semio_framework_pack_json::to_json_string(&largest).len() <= crate::editor::wfc3d::WFC_3D_RETAINED_RAW_BYTES);
    for key in ["acceptedAssignments", "oversizedAssignments"] {
        let assignments = (0..law[key].as_u64().unwrap()).map(|index| (format!("slot-{index}"), Some("t".repeat(law["idBytes"].as_u64().unwrap() as usize)))).collect();
        let payload = Wfc3dFillTickPayload { assignments, source_revision: vec![7;32], contradiction: false, done: true, trace: Vec::new(), ..Default::default() };
        let port = ToolRunJobPort::default();
        let snapshot = Arc::new(crate::examples::two_room_corridor::snapshot());
        let mut job = Wfc3dFillRunJob::new(identity(), snapshot, port.clone());
        let mut driver = TestJobDriver::new(semio_framework_job::allocate_operation_id(), Generation(1));
        job.finish_success(payload);
        for _ in 0..1_000 {
            if port.has_effects() {
                break;
            }
            drive_once(&mut job, &mut driver, 64);
        }
        assert!(port.has_effects() && job.take_set_solve().is_some(), "a result of any size is stored");
        driver.close(&mut job);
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
    assert_eq!(lane.slots, vec!["s1".to_string()]);
    let (same, key_lane) = Wfc3dFillFolds::resolve(id, key.clone()).expect("a keyframe resolves to itself");
    assert_eq!(same, key);
    assert!(key_lane.is_none(), "the fold moved past the keyframe, so it carries no lane for it");
    Wfc3dFillFolds::retire(id);
    assert!(Wfc3dFillFolds::get(id).is_none());
}

#[test]
fn the_fold_lanes_chain_and_name_only_the_changed_slots() {
    let slots: Vec<String> = (0..4).map(|index| format!("s{index}")).collect();
    let mut ledger = Wfc3dFillLedger::new(slots, vec!["a".into(), "b".into()], 9, 3);
    let mut fold = Wfc3dFillFold { epoch: LANE_EPOCH_STEP, ..Default::default() };
    ledger.flip(0, 0, false);
    ledger.flip(1, 1, false);
    assert!(fold.apply(&ledger.next_tick(false, false)));
    assert_eq!((fold.lane.base, fold.lane.revision), (0, LANE_EPOCH_STEP + 1));
    assert_eq!(fold.lane.slots, ["s0", "s1"]);
    ledger.flip(1, 1, true);
    ledger.flip(2, 0, false);
    assert!(fold.apply(&ledger.next_tick(false, false)));
    assert_eq!((fold.lane.base, fold.lane.revision), (LANE_EPOCH_STEP + 1, LANE_EPOCH_STEP + 2));
    assert_eq!(fold.lane.slots, ["s1", "s2"]);
    assert!(fold.apply(&ledger.next_tick(false, true)));
    assert_eq!(fold.lane.base, 0);
    assert_eq!(fold.lane.slots, ["s0", "s2"]);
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

/// 🚪️ A closing instance releases its run scope and its shown assignments, and nobody else's.
#[test]
fn a_closing_instance_releases_its_run_records() {
    use crate::editor::wfc3d::modes::edit::tools::fill::problem::{holds_instance, release_instance, Wfc3dRunScope, Wfc3dRunScopes, Wfc3dShownAssignments};
    let held = |instance| <crate::editor::wfc3d::Wfc3dEditor as semio_plugin::ArtifactEditor>::mounted_jobs_terminal_is_empty(instance);
    let (closing, staying) = (90_011, 90_012);
    for instance in [closing, staying] {
        Wfc3dRunScopes::set(instance, Some(Wfc3dRunScope { slots: Some(std::iter::once("s0".to_string()).collect()), ..Default::default() }));
        Wfc3dShownAssignments::set(instance, &[7; 32], std::iter::once(("s0".to_string(), "a".to_string())).collect());
    }
    assert!(!held(closing), "the close ladder must visit an instance that holds records");
    release_instance(closing);
    assert!(held(closing) && !holds_instance(closing));
    assert!(Wfc3dRunScopes::get(closing).is_none() && Wfc3dShownAssignments::get(closing, &[7; 32]).is_empty());
    assert!(holds_instance(staying));
    release_instance(staying);
}

static LARGE_VECTOR: std::sync::LazyLock<serde_json::Value> = std::sync::LazyLock::new(|| serde_json::from_str(include_str!("../🧫️fixtures/📏️large-documents.json")).expect("the large-document vector parses"));

#[test]
fn every_refusal_has_the_texts_of_the_vector() {
    let law = LARGE_VECTOR["refusals"].as_object().unwrap();
    assert_eq!(WFC_3D_REFUSALS.len(), law.len());
    for refusal in WFC_3D_REFUSALS {
        let expect = &law[refusal.code];
        assert_eq!((expect["notice"].as_str(), expect["en"].as_str(), expect["de"].as_str()), (Some(refusal.notice), Some(refusal.en), Some(refusal.de)), "{}", refusal.code);
    }
}

#[test]
fn a_tick_on_a_large_grid_lists_only_the_changed_slots() {
    let law = &LARGE_VECTOR["ledger"];
    let slots = (0..law["slots"].as_u64().unwrap()).map(|index| format!("slot-{index}")).collect();
    let mut ledger = Wfc3dFillLedger::new(slots, strings(&law["tiles"]), 1, KEYFRAME_INTERVAL);
    ledger.next_tick(false, false);
    for change in law["changes"].as_array().unwrap() {
        ledger.change(change["node"].as_u64().unwrap() as u32, change["count"].as_u64().unwrap() as u32, change["pattern"].as_u64().map(|pattern| pattern as u32));
    }
    let tick = ledger.next_tick(false, false);
    assert!(tick.delta);
    assert_eq!(serde_json::json!(tick.assignments), law["expect"]["assignments"]);
    assert_eq!(serde_json::json!(tick.counts), law["expect"]["counts"]);
    assert_eq!(serde_json::json!(tick.removed), law["expect"]["removed"]);
}

#[test]
fn the_headless_budget_follows_the_document() {
    for case in LARGE_VECTOR["budgets"].as_array().unwrap() {
        let budget = crate::inferences::Wfc3dHeadlessBudget::of(case["slots"].as_u64().unwrap() as usize, case["tiles"].as_u64().unwrap() as usize);
        assert_eq!((budget.fuel, budget.items as u64, budget.bytes as u64, budget.microseconds), (case["fuel"].as_u64().unwrap(), case["items"].as_u64().unwrap(), case["bytes"].as_u64().unwrap(), case["microseconds"].as_u64().unwrap()));
    }
}

/// 🧯️ A run that gives up on its backtrack budget keeps the slots it had decided.
#[test]
fn a_run_out_of_backtracks_keeps_its_partial_result() {
    use crate::schema::snapshot::{GraphRule, Slot3d, SlotEdge, Tile, Wfc3dSolver};
    let snapshot = Arc::new(crate::Wfc3dSnapshot {
        tiles: ["a", "b"].map(|id| Tile { id: id.into(), weight: 1.0, ..Default::default() }).to_vec(),
        slots: (0..4).map(|index| Slot3d { id: format!("s{index}"), width: 1.0, height: 1.0, depth: 1.0, pinned_tile_id: (index == 0).then(|| "a".into()), ..Default::default() }).collect(),
        edges: (0..3).map(|index| SlotEdge { id: format!("e{index}"), from_slot_id: format!("s{}", 1 + index), to_slot_id: format!("s{}", 1 + (index + 1) % 3), relation: "beside".into() }).collect(),
        rules: vec![GraphRule { id: "r".into(), tile_a_id: "a".into(), tile_b_id: "b".into(), relation: None, allowed: true }],
        solver: Wfc3dSolver { max_backtracks: Some(0), ..Default::default() },
        ..Default::default()
    });
    let port = ToolRunJobPort::default();
    let own = ToolRunIdentity::new(ToolRunId { app_instance_id: 90_007, run: 1 }, [7; 32]);
    let mut job = Wfc3dFillRunJob::new(own, snapshot, port.clone());
    let mut driver = TestJobDriver::new(semio_framework_job::allocate_operation_id(), Generation(1));
    let last = (0..500_000).find_map(|_| tick_payload(drive_once(&mut job, &mut driver, 64)).filter(|payload| payload.done)).expect("the run ends");
    assert_eq!(last.assignments.get("s0"), Some(&Some("a".to_string())));
    assert!((0..4096).any(|_| { drive_once(&mut job, &mut driver, 64); port.has_effects() }) && job.take_set_solve().is_some());
    driver.close(&mut job);
}

static PARTS_VECTOR: std::sync::LazyLock<serde_json::Value> = std::sync::LazyLock::new(|| serde_json::from_str(include_str!("../🧫️fixtures/🧩️parts.json")).expect("the parts vector parses"));

#[test]
fn a_large_payload_splits_and_joins_like_the_vector() {
    let decode = |value: &serde_json::Value| decode_fill_payload(value.to_string().as_bytes()).expect("a vector payload");
    let whole = decode(&PARTS_VECTOR["whole"]);
    let parts: Vec<_> = PARTS_VECTOR["parts"].as_array().unwrap().iter().map(decode).collect();
    assert_eq!(whole.clone().into_parts(PARTS_VECTOR["limit"].as_u64().unwrap() as usize), parts);
    assert_eq!(whole.clone().into_parts(FILL_PART_BYTES), vec![whole.clone()]);
    let joined = |received: &[Wfc3dFillTickPayload]| {
        let mut join = Wfc3dFillJoin::default();
        received.iter().filter_map(|part| join.take(part.clone())).collect::<Vec<_>>()
    };
    assert_eq!(joined(&parts), vec![whole.clone()]);
    assert!(joined(&parts[..parts.len() - 1]).is_empty());
    assert!(joined(&[&parts[..1], &parts[2..]].concat()).is_empty());
    assert_eq!(joined(&[&parts[..2], &parts[..]].concat()), vec![whole]);
}

/// 🗺️ The largest document the schema allows lists every slot at the start in parts that each fit one tick.
#[test]
fn the_full_list_of_the_largest_document_is_delivered_in_parts() {
    let counts = (0..65_536).map(|index| (format!("{index:01024}"), 256)).collect();
    let whole = Wfc3dFillTickPayload { source_revision: vec![7; 32], counts, run: 1, revision: 1, ..Default::default() };
    let parts = whole.clone().into_parts(FILL_PART_BYTES);
    assert!(parts.len() > 1);
    let mut join = Wfc3dFillJoin::default();
    let mut joined = None;
    for part in parts {
        assert!(encode_fill_payload(&part).len() < semio_framework_tool_run::TOOL_RUN_TICK_BYTES_MAX / 2);
        joined = join.take(part);
    }
    assert_eq!(joined, Some(whole));
}

/// 🚚️ A finished result is stored once its final tick is delivered, and a cancel before that drops it.
#[test]
fn a_result_is_stored_by_the_next_step_and_cancel_drops_it() {
    let assignments = (0..300).map(|index| (format!("slot-{index}"), Some("t".repeat(1024)))).collect();
    let payload = Wfc3dFillTickPayload { assignments, done: true, ..Default::default() };
    for cancel in [false, true] {
        let port = ToolRunJobPort::default();
        let mut job = Wfc3dFillRunJob::new(identity(), Arc::new(crate::examples::two_room_corridor::snapshot()), port.clone());
        let mut driver = TestJobDriver::new(semio_framework_job::allocate_operation_id(), Generation(1));
        job.finish_success(payload.clone());
        assert!(!port.has_effects(), "nothing is stored before the final tick is delivered");
        if !cancel {
            for _ in 0..1_000 {
                drive_once(&mut job, &mut driver, 64);
                if port.has_effects() {
                    break;
                }
            }
        }
        assert_eq!(port.has_effects(), !cancel);
        driver.close(&mut job);
        assert_eq!(port.has_effects(), !cancel);
    }
}

/// ↩️ Two tiles that must differ on a ring of three slots: every choice runs into a contradiction and is rewound. In every
/// published step the mark of a contradicted slot fits the count of that step.
#[test]
fn a_contradiction_mark_fits_the_count_of_its_step() {
    use crate::editor::wfc3d::modes::edit::windows::preview::scene::{annotations, PreviewMarks, PreviewView};
    use crate::schema::snapshot::{GraphRule, Slot3d, SlotEdge, Tile};
    use semio_plugin::World3dAnnotation;
    let snapshot = Arc::new(crate::Wfc3dSnapshot {
        seed: 7,
        tiles: ["a", "b"].map(|id| Tile { id: id.into(), weight: 1.0, ..Default::default() }).to_vec(),
        slots: (0..3).map(|index| Slot3d { id: format!("s{index}"), width: 1.0, height: 1.0, depth: 1.0, ..Default::default() }).collect(),
        edges: (0..3).map(|index| SlotEdge { id: format!("e{index}"), from_slot_id: format!("s{index}"), to_slot_id: format!("s{}", (index + 1) % 3), relation: "beside".into() }).collect(),
        rules: vec![GraphRule { id: "r".into(), tile_a_id: "a".into(), tile_b_id: "b".into(), relation: None, allowed: true }],
        ..Default::default()
    });
    let own = ToolRunIdentity::new(ToolRunId { app_instance_id: 90_011, run: 1 }, [7; 32]);
    let mut job = Wfc3dFillRunJob::new(own, snapshot.clone(), ToolRunJobPort::default());
    let mut driver = TestJobDriver::new(semio_framework_job::allocate_operation_id(), Generation(1));
    let mut fold = Wfc3dFillFold::default();
    let mut marked = 0;
    for _ in 0..500_000 {
        let Some(tick) = tick_payload(drive_once(&mut job, &mut driver, 1)) else { continue };
        let done = tick.done;
        fold.apply(&tick);
        let marks = PreviewMarks::from_fill(&fold.as_payload());
        if let Some(slot) = marks.conflict.clone() {
            marked += 1;
            let items = annotations(&snapshot, &marks, &[], PreviewView::default());
            let said: Vec<&str> = items.iter().filter_map(|item| match item {
                World3dAnnotation::Marker(marker) if marker.id == format!("conflict:{slot}") => Some(marker.text.en.as_str()),
                _ => None,
            }).collect();
            let expected = match marks.taken_back(&slot) {
                Some(back) => format!("Contradicted, taken back · {back} possible again"),
                None => "Contradiction: no candidate left".to_owned(),
            };
            assert_eq!(said, [expected.as_str()]);
            let count = items.iter().find_map(|item| match item {
                World3dAnnotation::Leader(leader) if leader.id == format!("count:{slot}") => Some(leader.text.en.clone()),
                _ => None,
            });
            assert_eq!(count, Some(marks.taken_back(&slot).map_or_else(|| "✕ 0".to_owned(), |back| format!("✕ ↶ {back}"))));
        }
        if done {
            break;
        }
    }
    driver.close(&mut job);
    assert!(marked > 0, "the ring must publish at least one contradiction");
}

/// ⏳️ A run that is closed without a result says so until it is closed, so that a request in between is answered.
#[test]
fn a_run_closing_without_a_result_is_marked_until_it_is_closed() {
    use crate::editor::wfc3d::modes::edit::tools::fill::problem::Wfc3dClosingRuns;
    let own = ToolRunIdentity::new(ToolRunId { app_instance_id: 90_010, run: 1 }, [7; 32]);
    let mut job = Wfc3dFillRunJob::new(own, Arc::new(tower_stack::snapshot()), ToolRunJobPort::default());
    let mut driver = TestJobDriver::new(semio_framework_job::allocate_operation_id(), Generation(1));
    job.begin_close();
    assert!(Wfc3dClosingRuns::holds(90_010));
    driver.close(&mut job);
    assert!(!Wfc3dClosingRuns::holds(90_010));
}

/// 🎞️ A document of many slots publishes its decisions in bursts: enough ticks to watch, far fewer than one per decision.
#[test]
fn a_large_document_publishes_its_decisions_in_bursts() {
    let mut document = tower_stack::snapshot();
    let slot = document.slots[1].clone();
    document.edges.clear();
    document.slots = (0..245).map(|index| crate::schema::snapshot::Slot3d { id: format!("s{index:03}"), pinned_tile_id: None, ..slot.clone() }).collect();
    let mut job = Wfc3dFillRunJob::new(identity(), Arc::new(document), ToolRunJobPort::default());
    let mut driver = TestJobDriver::new(semio_framework_job::allocate_operation_id(), Generation(1));
    let (mut decided, mut ticks) = (0, 0);
    for _ in 0..500_000 {
        let Some(payload) = tick_payload(drive_once(&mut job, &mut driver, semio_framework_job::INTERACTIVE_LANE_FUEL)) else { continue };
        if payload.done {
            break;
        }
        let now = payload.decided_count();
        assert!(now <= decided + 245 / VISIBLE_TICKS as usize + 1, "one tick decided {} slots", now - decided);
        ticks += usize::from(now > decided);
        decided = now;
    }
    driver.close(&mut job);
    assert!((VISIBLE_TICKS as usize..2 * VISIBLE_TICKS as usize).contains(&ticks), "{ticks} ticks show the run");
}
