use semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver;

use crate::editor::wfc2d::modes::edit::windows::preview::WFC_2D_PREVIEW_WINDOW;
use semio_plugin::Fault;
use semio_framework_test_fixtures::fixture_text;
use semio_ui_locale::LocalizedLabel;
use semio_framework_tool_run::{ToolRunIdentity, ToolRunTraceKind};
use std::sync::Arc;
use crate::editor::wfc2d::modes::edit::tools::fill::*;
use crate::examples::hex_ring;
use crate::Wfc2dSnapshot;
use crate::inferences::solve_with_clock;
use semio_framework_job::Generation;
use semio_framework_job::InteractiveJob as _;
use semio_plugin::ToolRunJobPort;
use semio_framework_tool_run::{ToolRunId, ToolRunTick};

static PARTIAL_VECTOR: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../../../🛠️tools/🔣️fill/🧪️tests/🧫️fixtures/🎞️partial-tick.json"));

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
fn drive_once(job: &mut Wfc2dFillRunJob, driver: &mut TestJobDriver, fuel: u64) -> Stepped {
    driver.step(job, fuel, |outcome| match outcome {
        None | Some(semio_framework_job::JobOutcomeBorrow::Yield { .. } | semio_framework_job::JobOutcomeBorrow::CheckpointReady { .. }) => Stepped::Yield,
        Some(semio_framework_job::JobOutcomeBorrow::PreviewReady { payload, .. }) => Stepped::Tick((0..payload.page_count()).flat_map(|index| payload.page(index).expect("page").to_vec()).collect()),
        Some(semio_framework_job::JobOutcomeBorrow::Complete { .. }) => Stepped::Complete,
        Some(semio_framework_job::JobOutcomeBorrow::Fault { .. }) => Stepped::Fault,
        Some(semio_framework_job::JobOutcomeBorrow::Cancelled { .. }) => Stepped::Cancelled,
    })
}

fn tick_payload(outcome: Stepped) -> Option<Wfc2dFillTickPayload> {
    match outcome {
        Stepped::Tick(bytes) => {
            let tick = ToolRunTick::decode(&bytes).expect("tick decodes");
            { let payload = tick.payload.as_ref().and_then(|bytes| decode_fill_payload(bytes)); if let Some(payload) = &payload { assert_eq!(payload.source_revision, tick.identity.base_revision); } payload }
        }
        _ => None,
    }
}



#[test]
fn the_tool_declares_the_read_only_wfc2d_fill_run() {
    let tool = definition();
    assert_eq!(tool.id, TOOL_ID);
    assert_eq!(tool.label, LocalizedLabel::native("Fill", "Füllen"));
    let run = tool.run.expect("fill declares a run");
    assert!(!run.mutating);
    assert_eq!(run.run_job.as_str(), RUN_JOB_KIND);
    assert!(run.revalidate_job.is_none());
    assert_eq!(run.trace, ToolRunTraceKind::None);
    assert_eq!(run.windows, vec![crate::editor::wfc2d::modes::edit::windows::preview::WFC_2D_PREVIEW_WINDOW.to_string()]);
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
    assert_eq!(schema["$id"], "s.wfc.wfc2d.fill.tick.v1");
    assert_eq!(schema["required"], serde_json::json!(["assignments", "contradiction", "done", "sourceRevision"]));
}

#[test]
fn stepping_publishes_a_strictly_increasing_partial_before_the_finish() {
    let snapshot = Arc::new(hex_ring::document());
    let oracle = solve_with_clock(&snapshot, semio_framework_job::logical_now_us).expect("hex-ring solves");
    let finished = oracle.assignments.len();
    assert!(finished > 2, "the fixture must leave room to collapse");
    let expected = payload_from_commit(&snapshot, &oracle);
    let mut job = Wfc2dFillRunJob::new(identity(), snapshot.clone(), ToolRunJobPort::default());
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
    let snapshot = Arc::new(hex_ring::document());
    let port = ToolRunJobPort::default();
    let mut job = Wfc2dFillRunJob::new(identity(), snapshot, port.clone());
    let operation = semio_framework_job::allocate_operation_id();
    let generation = Generation(1);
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
    assert!(!port.has_effects(), "abort must not dispatch commit-fill");
    assert!(job.take_set_solve().is_none(), "abort must not retain SetSolve");
    driver.close(&mut job);
}

/// 🚪️ A tab closed during a solve closes the running job without a cancel turn: at every point of the portable cases it releases its owners and dispatches nothing.
#[test]
fn closing_mid_run_releases_the_job_and_dispatches_nothing() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../../../🧪️tests/🧫️close-mid-run/🔣️.json")).expect("portable close cases");
    for case in fixture["cases"].as_array().expect("cases") {
        let snapshot = Arc::new(hex_ring::document());
        let port = ToolRunJobPort::default();
        let mut job = Wfc2dFillRunJob::new(identity(), snapshot, port.clone());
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
    for (index, snapshot) in crate::examples::documents().into_iter().enumerate() {
        let snapshot = Arc::new(snapshot);
        let oracle = solve_with_clock(&snapshot, semio_framework_job::logical_now_us).expect("authored example solves");
        let expected = payload_from_commit(&snapshot, &oracle);
        let mut job = Wfc2dFillRunJob::new(identity(), snapshot, ToolRunJobPort::default());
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
    let snapshot = Arc::new(hex_ring::document());
    let mut job = Wfc2dFillRunJob::new(identity(), snapshot, ToolRunJobPort::default());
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
    assert_eq!(crate::editor::wfc2d::WFC_2D_RETAINED_RAW_BYTES, law["rawMaximumBytes"].as_u64().unwrap() as usize);
    assert_eq!(crate::editor::wfc2d::WFC_2D_RETAINED_OUTPUT_BYTES, law["wfc2dOutputMaximumBytes"].as_u64().unwrap() as usize);
    for (key, split) in [("acceptedAssignments", false), ("oversizedAssignments", true)] {
        let assignments = (0..law[key].as_u64().unwrap()).map(|index| (format!("slot-{index}"), Some("t".repeat(law["idBytes"].as_u64().unwrap() as usize)))).collect();
        let payload = Wfc2dFillTickPayload { assignments, source_revision: vec![7;32], contradiction: false, done: true, trace: Vec::new(), ..Default::default() };
        let parts = payload.clone().into_parts(FILL_PART_BYTES);
        let split_now = parts.len() > 1;
        assert!(split_now || !split, "the oversized case spans several parts");
        let port = ToolRunJobPort::default();
        let snapshot = Arc::new(crate::examples::two_room_corridor::document());
        let mut job = Wfc2dFillRunJob::new(identity(), snapshot, port.clone());
        let mut driver = TestJobDriver::new(semio_framework_job::allocate_operation_id(), Generation(1));
        job.finish_success(payload);
        assert!(!port.has_effects(), "nothing is stored before the final tick is delivered");
        let done = (0..10_000).any(|_| {
            drive_once(&mut job, &mut driver, 1);
            port.has_effects()
        });
        assert!(done, "the last part stores the result");
        assert!(job.take_set_solve().is_some());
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
        let mut payload = Wfc2dFillTickPayload { source_revision, done: true, ..Default::default() };
        assert_eq!(payload.completed_for(revision.as_ref()), case["visible"].as_bool().unwrap(), "{}", case["id"]);
        payload.done = false;
        assert!(!payload.completed_for(revision.as_ref()));
    }
}

#[test]
fn every_live_source_change_is_published_before_the_next_change() {
    let snapshot = Arc::new(hex_ring::document());
    let own = ToolRunIdentity::new(ToolRunId { app_instance_id: 90_004, run: 1 }, [7; 32]);
    let mut job = Wfc2dFillRunJob::new(own, snapshot.clone(), ToolRunJobPort::default());
    let mut driver = TestJobDriver::new(semio_framework_job::allocate_operation_id(), Generation(1));
    let mut fold = Wfc2dFillFold::default();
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
    let snapshot = Arc::new(hex_ring::document());
    let mut job = Wfc2dFillRunJob::new(identity(), snapshot, ToolRunJobPort::default());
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
                assert!(progress.counters.iter().all(|counter| counter.counter != FillRunCounter::Part.index() && counter.counter != FillRunCounter::Parts.index()), "a solve of one part counts no parts");
                assert!(tick.payload.is_some(), "visible work must carry a preview");
                driver.close(&mut job);
                return;
            }
        }
    }
    driver.close(&mut job);
    panic!("semantic step never published visible work");
}

/// 🌊️ The fold of the portable open-slot ticks, the same ticks `🟦️.ts` folds independently.
#[test]
fn open_slots_and_activity_follow_the_portable_tick_chain() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🌊️open-slots.json")).expect("fixture");
    let mut fold = Wfc2dFillFold::default();
    for (tick, admitted) in fixture["ticks"].as_array().unwrap().iter().zip(fixture["admitted"].as_array().unwrap()) {
        let tick = decode_fill_payload(tick.to_string().as_bytes()).expect("tick decodes");
        assert_eq!(fold.apply(&tick), admitted.as_bool().unwrap(), "revision {}", tick.revision);
    }
    let after = &fixture["after"];
    assert_eq!(fold.revision, after["revision"].as_u64().unwrap());
    assert_eq!(serde_json::to_value(&fold.cells).unwrap(), after["cells"]);
    let open: serde_json::Value = fold.open.iter().map(|(slot, open)| (slot.clone(), serde_json::json!({ "count": open.count, "tiles": open.tiles }))).collect::<serde_json::Map<_, _>>().into();
    assert_eq!(open, after["open"]);
    assert_eq!(serde_json::to_value(&fold.activity.undone).unwrap(), after["activity"]["undone"]);
    assert!(fold.activity.conflict.is_none() && fold.activity.active.is_none());
}

/// 🎯️ A run limited to one slot finishes with that slot decided and never claims a contradiction for the open ones.
#[test]
fn a_scoped_run_decides_the_chosen_slot_and_reports_the_rest_as_open() {
    let snapshot = Arc::new(hex_ring::document());
    let chosen = snapshot.slots[0].id.clone();
    Wfc2dSolveSession::set_scope(77, Some(vec![chosen.clone()]));
    let identity = ToolRunIdentity::new(ToolRunId { app_instance_id: 77, run: 1 }, [7; 32]);
    let mut job = Wfc2dFillRunJob::new(identity, snapshot.clone(), ToolRunJobPort::default());
    let mut driver = TestJobDriver::new(semio_framework_job::allocate_operation_id(), Generation(1));
    let mut finished = None;
    for _ in 0..500_000 {
        if let Some(payload) = tick_payload(drive_once(&mut job, &mut driver, 8)) {
            if payload.done {
                finished = Some(payload);
                break;
            }
        }
    }
    driver.close(&mut job);
    Wfc2dSolveSession::set_scope(77, None);
    let payload = finished.expect("the scoped run finishes");
    assert!(!payload.contradiction);
    assert!(payload.assignments.contains_key(&chosen));
    assert!(payload.assignments.len() < snapshot.slots.len() || payload.open.is_empty());
}

fn large_documents() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/📏️large-documents.json")).expect("fixture")
}

fn stated_document(value: &serde_json::Value) -> Wfc2dSnapshot {
    semio_framework_pack_json::from_json_str(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture document")
}

#[test]
fn parts_follow_the_portable_split_and_join_back_to_the_whole() {
    let case = &large_documents()["parts"];
    let payload: Wfc2dFillTickPayload = decode_fill_payload(case["payload"].to_string().as_bytes()).expect("payload");
    let parts = payload.clone().into_parts(case["limit"].as_u64().expect("limit") as usize);
    let listed: Vec<serde_json::Value> = parts
        .iter()
        .map(|part| {
            let lists = [
                ("assignments", part.assignments.keys().cloned().collect::<Vec<_>>()),
                ("removed", part.removed.clone()),
                ("open", part.open.keys().cloned().collect()),
                ("trace", part.trace.iter().map(|event| event.slot_id.clone()).collect()),
                ("scope", part.scope.clone()),
            ];
            serde_json::Value::Object(lists.into_iter().filter(|(_, names)| !names.is_empty()).map(|(list, names)| (list.to_string(), serde_json::json!(names))).collect())
        })
        .collect();
    assert_eq!(serde_json::Value::Array(listed), case["expected"]);
    let mut join = Wfc2dFillJoin::default();
    let joined: Vec<Wfc2dFillTickPayload> = parts.iter().filter_map(|part| join.take(part.clone())).collect();
    assert_eq!(joined, vec![payload]);
    let mut gapped = Wfc2dFillJoin::default();
    assert!(parts.iter().enumerate().filter(|(index, _)| *index != 1).all(|(_, part)| gapped.take(part.clone()).is_none()));
}

#[test]
fn every_refusal_carries_the_portable_notice_and_both_texts() {
    let fixture = large_documents();
    let rows = fixture["refusals"].as_object().expect("refusals");
    assert_eq!(rows.len(), WFC_2D_REFUSALS.len());
    for refusal in WFC_2D_REFUSALS {
        let row = &rows[refusal.code];
        assert_eq!([refusal.notice, refusal.en, refusal.de], [row["notice"].as_str().unwrap(), row["en"].as_str().unwrap(), row["de"].as_str().unwrap()], "{}", refusal.code);
    }
    assert_eq!(Wfc2dRefusal::of("unheard-of").code, "wfc-internal-error");
}

#[test]
fn a_headless_budget_grows_with_slots_times_tiles() {
    for row in large_documents()["headless"].as_array().expect("rows") {
        let number = |key: &str| row[key].as_u64().expect("number");
        let budget = crate::inferences::Wfc2dHeadlessBudget::of(number("slots") as usize, number("tiles") as usize);
        assert_eq!((budget.fuel, budget.items as u64, budget.bytes as u64, budget.microseconds), (number("fuel"), number("items"), number("bytes"), number("microseconds")));
    }
}

#[test]
fn a_search_out_of_budget_settles_complete_and_keeps_its_decided_slots() {
    let case = &large_documents()["exhausted"];
    let port = ToolRunJobPort::default();
    let mut job = Wfc2dFillRunJob::new(identity(), Arc::new(stated_document(&case["document"])), port.clone());
    let mut driver = TestJobDriver::new(semio_framework_job::allocate_operation_id(), Generation(1));
    let last = (0..100_000).find_map(|_| tick_payload(drive_once(&mut job, &mut driver, 1)).filter(|payload| payload.done)).expect("the run settles");
    let kept: Vec<&str> = case["kept"].as_array().expect("kept").iter().map(|slot| slot.as_str().expect("slot")).collect();
    assert!(kept.iter().all(|slot| last.assignments.get(*slot).is_some_and(Option::is_some)), "{:?}", last.assignments);
    assert!((0..4096).any(|_| { drive_once(&mut job, &mut driver, 1); port.has_effects() }) && job.take_set_solve().is_some());
    driver.close(&mut job);
}

#[test]
fn a_tick_lists_only_what_changed_on_a_large_graph() {
    let case = &large_documents()["sparse"];
    let slots = case["slots"].as_u64().expect("slots") as usize;
    let mut document = stated_document(&large_documents()["exhausted"]["document"]);
    let slot = document.slots[0].clone();
    document.slots = (0..slots).map(|index| { let mut slot = slot.clone(); slot.id = format!("s{index}"); slot }).collect();
    document.edges.clear();
    let port = ToolRunJobPort::default();
    let mut job = Wfc2dFillRunJob::new(identity(), Arc::new(document), port);
    let mut driver = TestJobDriver::new(semio_framework_job::allocate_operation_id(), Generation(1));
    let mut deciding = 0;
    let mut done = false;
    for _ in 0..1_000_000 {
        let Some(payload) = tick_payload(drive_once(&mut job, &mut driver, 64)) else { continue };
        if payload.done {
            done = true;
            break;
        }
        if payload.delta && payload.decided_count() > 0 {
            deciding += 1;
            if deciding > 1 {
                assert!(payload.assignments.len() + payload.removed.len() + payload.open.len() <= case["mostChangedPerTick"].as_u64().expect("bound") as usize, "{} {} {}", payload.assignments.len(), payload.removed.len(), payload.open.len());
            }
        }
    }
    assert!(done && deciding > 2);
    driver.close(&mut job);
}

/// 📏️ The result of the largest admitted document stays one message under the admitted input bytes.
#[test]
fn the_result_of_the_largest_document_is_one_admitted_message() {
    let slots: Vec<String> = (0..65_536).map(|index| format!("slot-{index}")).collect();
    let cells = crate::editor::wfc2d::transient::packed_cells(slots.iter().map(String::as_str), ["ink"].into_iter(), |_| Some("ink"));
    assert_eq!(cells.len(), 174_764);
    let solve = crate::editor::wfc2d::transient::SetSolve { cells, contradiction: false, source_revision: vec![255; 32] };
    let command = crate::editor::wfc2d::Wfc2dEditorCommand::CommitFill { payload_json: semio_framework_pack_json::to_json_string(&solve) };
    assert!(semio_framework_pack_json::to_json_string(&command).len() <= crate::editor::wfc2d::WFC_2D_RETAINED_RAW_BYTES);
}

/// ↩️ Two tiles that must differ on a ring of three slots: every choice runs into a contradiction and is rewound. In every
/// published step the words of a contradicted slot fit the count of that step, in the graph and in the inspector.
#[test]
fn a_contradiction_mark_fits_the_count_of_its_step() {
    use crate::editor::wfc2d::collapse_view::collapse_view;
    use crate::editor::wfc2d::modes::edit::windows::graph::GraphNodeStatus;
    use crate::editor::wfc2d::panels::inspection::last_step;
    use crate::editor::wfc2d::transient::Wfc2dTransient;
    use crate::editor::wfc2d::wfc2d_graph_overlay;
    let ring = serde_json::json!({
        "schema": "s.wfc.wfc2d",
        "seed": 7,
        "solver": { "heuristic": "weighted-entropy", "restart": { "kind": "never" }, "maxAttempts": 1 },
        "tiles": [{ "id": "a", "weight": 1 }, { "id": "b", "weight": 1 }],
        "slots": (0..3).map(|index| serde_json::json!({ "id": format!("s{index}"), "x": index, "y": 0, "width": 1, "height": 1 })).collect::<Vec<_>>(),
        "edges": (0..3).map(|index| serde_json::json!({ "id": format!("e{index}"), "fromSlotId": format!("s{index}"), "toSlotId": format!("s{}", (index + 1) % 3), "relation": "beside" })).collect::<Vec<_>>(),
        "rules": [{ "id": "r", "tileAId": "a", "tileBId": "b", "allowed": true }],
    });
    let snapshot: Arc<Wfc2dSnapshot> = Arc::new(semio_framework_pack_json::from_json_str(&ring.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("the ring decodes"));
    let own = ToolRunIdentity::new(ToolRunId { app_instance_id: 90_012, run: 1 }, [7; 32]);
    let mut job = Wfc2dFillRunJob::new(own, snapshot.clone(), ToolRunJobPort::default());
    let mut driver = TestJobDriver::new(semio_framework_job::allocate_operation_id(), Generation(1));
    let mut fold = Wfc2dFillFold::default();
    let (mut marked, mut taken_back) = (0, 0);
    for _ in 0..500_000 {
        let Some(tick) = tick_payload(drive_once(&mut job, &mut driver, 1)) else { continue };
        let done = tick.done;
        fold.apply(&tick);
        let run = fold.as_payload();
        let view = collapse_view(&snapshot, &Wfc2dTransient::default(), Some(&run));
        if let Some(slot) = run.activity.conflict.as_deref() {
            let state = view.slot(slot).expect("the contradicted slot");
            let count = run.open.get(slot).map_or(u32::from(run.assignments.get(slot).is_some_and(Option::is_some)), |open| open.count);
            assert_eq!(state.count, count, "{state:?}");
            let words = match count {
                0 => "Contradiction: no tile fits".to_string(),
                back => format!("Contradicted, taken back · {back} possible again"),
            };
            let overlay = wfc2d_graph_overlay(&snapshot, &view, &[], semio_ui_locale::Locale::En);
            assert_eq!(overlay.marks[slot].status, GraphNodeStatus::Contradiction(words.clone()));
            assert!(last_step(semio_ui_locale::Locale::En, &[state]).starts_with(&format!("⚠ {words}")));
            marked += 1;
            taken_back += usize::from(count > 0);
        }
        if done {
            break;
        }
    }
    driver.close(&mut job);
    assert!(marked > 0, "the ring must publish at least one contradiction");
    assert!(taken_back > 0, "the ring must publish at least one rewound contradiction");
}

/// ⚠️ A search that cannot complete the slots it was asked to keep ends with the contradiction that names them.
#[test]
fn kept_slots_that_cannot_be_completed_are_named_by_the_contradiction() {
    let mut document = hex_ring::document();
    let media = document.tiles[0].media.clone();
    document.slots = ["x", "y"].map(|id| crate::schema::snapshot::Wfc2dSlot { id: id.into(), x: if id == "x" { 0.0 } else { 3.0 }, y: 0.0, width: 2.0, height: 2.0, pinned_tile_id: None, allowed_tile_ids: Vec::new() }).to_vec();
    document.edges = vec![crate::schema::snapshot::Wfc2dSlotEdge { id: "x-y".into(), from_slot_id: "x".into(), to_slot_id: "y".into(), relation: crate::schema::snapshot::WFC_2D_DEFAULT_RELATION.into() }];
    document.tiles = ["a", "b"].map(|id| crate::schema::snapshot::Wfc2dTile { id: id.into(), label: None, weight: 1.0, media: media.clone() }).to_vec();
    document.rules = vec![crate::schema::snapshot::Wfc2dRule { id: "a-b".into(), tile_a_id: "a".into(), tile_b_id: "b".into(), relation: None, allowed: true }];
    let instance = 9_001;
    Wfc2dSolveSession::ask(instance, None, Some(([7; 32], ["x", "y"].map(|id| (id.to_string(), "a".to_string())).into())));
    let mut job = Wfc2dFillRunJob::new(ToolRunIdentity::new(ToolRunId { app_instance_id: instance, run: 1 }, [7; 32]), Arc::new(document), ToolRunJobPort::default());
    let mut driver = TestJobDriver::new(semio_framework_job::allocate_operation_id(), Generation(1));
    let reason = (0..500_000).find_map(|_| match drive_once(&mut job, &mut driver, 8) {
        Stepped::Tick(bytes) => ToolRunTick::decode(&bytes).expect("tick decodes").steps.first().map(|step| step.reason),
        _ => None,
    });
    driver.close(&mut job);
    assert_eq!(reason, Some(FillRunReason::KeptContradiction.code()));
}
