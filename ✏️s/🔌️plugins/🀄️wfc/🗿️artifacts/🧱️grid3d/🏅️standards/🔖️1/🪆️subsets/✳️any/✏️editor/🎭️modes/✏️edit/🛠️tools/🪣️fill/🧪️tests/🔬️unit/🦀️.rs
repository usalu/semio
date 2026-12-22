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
    let mut observed = job.observed_trace().cloned().collect::<Vec<_>>();
    let mut expected = std::collections::VecDeque::new();
    let mut qualifying = 0usize;
    for _ in 0..500_000 {
        let outcome = drive_once(&mut job, &mut driver, 1);
        let current = job.observed_trace().cloned().collect::<Vec<_>>();
        if current != observed {
            expected.push_back(current.clone());
            observed = current;
            qualifying += 1;
        }
        if let Stepped::Tick(bytes) = outcome {
            let tick = ToolRunTick::decode(&bytes).expect("tick decodes");
            let payload = tick.payload.as_deref().and_then(Grid3dFillPayload::decode).expect("every preview tick carries a decodable payload");
            if let Some(trace) = expected.pop_front() {
                assert_eq!(payload.trace, trace, "each visible solver turn must be published in order");
            }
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
                assert!(partials.windows(2).any(|pair| pair[1] > pair[0]), "two partial ticks must grow the decided count: {partials:?}");
                assert!(qualifying >= 2, "fixture must exercise multiple visible solver turns");
                assert!(expected.is_empty(), "every qualifying turn must be published before completion");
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
                let mut got = payload.decided_assignments();
                let mut want = oracle.assignments.clone();
                got.sort_by_key(|row| (row.z, row.y, row.x));
                want.sort_by_key(|row| (row.z, row.y, row.x));
                assert_eq!(got, want);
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
    for _ in 0..10_000 {
        let Some(payload) = tick_payload(drive_once(&mut job, &mut driver, semio_framework_job::INTERACTIVE_LANE_FUEL)) else {
            continue;
        };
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
        partial |= (513..768).contains(&decided) && payload.trace.len() == 512;
    }
    driver.close(&mut job);
    assert!(partial, "Fill must publish a live tick after the retained trace fills");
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
