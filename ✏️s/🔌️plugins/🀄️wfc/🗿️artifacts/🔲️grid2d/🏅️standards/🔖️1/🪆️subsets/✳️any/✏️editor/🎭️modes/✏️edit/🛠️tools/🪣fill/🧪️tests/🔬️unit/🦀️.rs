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
            let payload = tick.payload.as_deref().and_then(Grid2dFillPayload::decode).expect("every preview tick carries a decodable payload");
            if let Some(trace) = expected.pop_front() {
                assert_eq!(payload.trace, trace, "each visible solver turn must be published in order");
            }
            let decided = payload.decided_count();
            if payload.done {
                assert_eq!(decided, finished);
                assert!(!payload.contradiction);
                let commit = payload.as_commit();
                assert_eq!(commit.assignments, oracle.assignments);
                assert!(!partials.is_empty(), "at least one partial must precede the finish");
                assert!(partials.iter().any(|&count| count > 0 && count < finished), "need a decided count strictly between 0 and finished: {partials:?}");
                assert!(partials.windows(2).any(|pair| pair[1] > pair[0]), "two partial ticks must grow the decided count: {partials:?}");
                assert!(qualifying >= 2, "fixture must exercise multiple visible solver turns");
                assert!(expected.is_empty(), "every qualifying turn must be published before completion");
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

type RuleKey = (String, String, crate::schema::snapshot::WfcDirection2d);

fn independent_rules(snapshot: &crate::schema::snapshot::Grid2dSnapshot) -> std::collections::BTreeMap<RuleKey, bool> {
    use crate::schema::snapshot::{WfcDirection2d::*, WfcTileSymmetry2d::*};
    let mut resolved = std::collections::BTreeMap::new();
    for rule in &snapshot.rules {
        let key = (rule.tile_a_id.clone(), rule.tile_b_id.clone(), rule.direction);
        resolved.entry(key).and_modify(|allowed| *allowed |= rule.allowed).or_insert(rule.allowed);
    }
    let transforms = [(1, 0, 0, 1), (0, -1, 1, 0), (-1, 0, 0, -1), (0, 1, -1, 0), (-1, 0, 0, 1), (1, 0, 0, -1), (0, 1, 1, 0), (0, -1, -1, 0)];
    let preserves = |symmetry, index| match symmetry {
        None | F => index == 0,
        X => true,
        I => [0, 2, 4, 5].contains(&index),
        Diagonal => [0, 2, 6, 7].contains(&index),
        T => [0, 4].contains(&index),
        L => [0, 6].contains(&index),
    };
    for rule in &snapshot.rules {
        let Some(a) = snapshot.tiles.iter().find(|tile| tile.id == rule.tile_a_id) else { continue };
        let Some(b) = snapshot.tiles.iter().find(|tile| tile.id == rule.tile_b_id) else { continue };
        let (x, y) = match rule.direction { Left => (-1, 0), Right => (1, 0), Top => (0, -1), Bottom => (0, 1) };
        for (index, &(xx, xy, yx, yy)) in transforms.iter().enumerate() {
            if !preserves(a.symmetry, index) || !preserves(b.symmetry, index) { continue }
            let direction = match (xx * x + xy * y, yx * x + yy * y) {
                (-1, 0) => Left, (1, 0) => Right, (0, -1) => Top, (0, 1) => Bottom, _ => unreachable!(),
            };
            resolved.entry((rule.tile_a_id.clone(), rule.tile_b_id.clone(), direction)).or_insert(rule.allowed);
        }
    }
    resolved
}

fn independent_pair(rules: &std::collections::BTreeMap<RuleKey, bool>, a: &str, b: &str, direction: crate::schema::snapshot::WfcDirection2d) -> bool {
    use crate::schema::snapshot::WfcDirection2d::*;
    let inverse = match direction { Left => Right, Right => Left, Top => Bottom, Bottom => Top };
    rules.get(&(a.into(), b.into(), direction)).copied().unwrap_or(false)
        || rules.get(&(b.into(), a.into(), inverse)).copied().unwrap_or(false)
}

#[test]
fn independent_adjacency_obeys_explicit_and_symmetry_precedence() {
    use crate::schema::snapshot::{WfcAdjacencyRule2d, WfcDirection2d::*, WfcTileSymmetry2d::X};
    let mut snapshot = pipes::document();
    for tile in &mut snapshot.tiles { tile.symmetry = X; }
    let rule = |id: &str, direction, allowed| WfcAdjacencyRule2d { id: id.into(), tile_a_id: "empty".into(), tile_b_id: "pipe-h".into(), direction, allowed };
    snapshot.rules = vec![rule("allow", Right, true), rule("explicit-deny", Bottom, false)];
    let resolved = independent_rules(&snapshot);
    assert!(independent_pair(&resolved, "empty", "pipe-h", Left));
    assert!(!independent_pair(&resolved, "empty", "pipe-h", Bottom));
    assert!(independent_pair(&resolved, "pipe-h", "empty", Right));
    snapshot.rules = vec![rule("first-deny", Right, false), rule("later-allow", Top, true)];
    let resolved = independent_rules(&snapshot);
    assert!(!independent_pair(&resolved, "empty", "pipe-h", Left));
    assert!(independent_pair(&resolved, "empty", "pipe-h", Top));
}

fn assert_valid_adjacencies(snapshot: &crate::schema::snapshot::Grid2dSnapshot, assignments: &[(u32, u32, String)]) {
    use crate::schema::snapshot::WfcDirection2d::*;
    let rules = independent_rules(snapshot);
    let assigned: std::collections::BTreeMap<_, _> = assignments.iter().map(|(x, y, tile)| ((*x, *y), tile.as_str())).collect();
    assert_eq!(assigned.len(), assignments.len(), "duplicate assigned cells");
    assert_eq!(assigned.len(), snapshot.width as usize * snapshot.height as usize - snapshot.masked.len());
    for pin in &snapshot.pinned { assert_eq!(assigned.get(&(pin.x, pin.y)).copied(), Some(pin.tile_id.as_str())); }
    let directions = [(-1, 0, Left), (1, 0, Right), (0, -1, Top), (0, 1, Bottom)];
    let mut edges = 0usize;
    for y in 0..snapshot.height {
        for x in 0..snapshot.width {
            if snapshot.masked.iter().any(|cell| (cell.x, cell.y) == (x, y)) { continue }
            let a = assigned.get(&(x, y)).expect("open cell is assigned");
            assert!(snapshot.tiles.iter().any(|tile| tile.id == *a), "undeclared tile {a}");
            for &(dx, dy, direction) in &directions {
                let (mut nx, mut ny) = (i64::from(x) + dx, i64::from(y) + dy);
                if snapshot.periodic_x { nx = nx.rem_euclid(i64::from(snapshot.width)); }
                if snapshot.periodic_y { ny = ny.rem_euclid(i64::from(snapshot.height)); }
                if nx < 0 || nx >= i64::from(snapshot.width) || ny < 0 || ny >= i64::from(snapshot.height) { continue }
                let (nx, ny) = (nx as u32, ny as u32);
                if snapshot.masked.iter().any(|cell| (cell.x, cell.y) == (nx, ny)) { continue }
                let b = assigned.get(&(nx, ny)).expect("open neighbour is assigned");
                assert!(independent_pair(&rules, a, b, direction), "forbidden {direction:?} pair {a}/{b} at {x}:{y} -> {nx}:{ny}");
                edges += 1;
            }
        }
    }
    let expected = if snapshot.width == 6 { 116 } else { 240 };
    assert_eq!(edges, expected, "all directed open faces must be checked");
}

#[test]
fn the_final_payload_matches_solve_for_every_example() {
    for snapshot in [pipes::document(), crate::examples::grid2d::terrain::document()] {
        assert_final_payload_matches_solve(Arc::new(snapshot));
    }
}

fn assert_final_payload_matches_solve(snapshot: Arc<crate::schema::snapshot::Grid2dSnapshot>) {
    let oracle = solve_with_clock(&snapshot, semio_framework_job::logical_now_us).expect("example solves");
    let mut job = Grid2dFillRunJob::new(identity(), "preview-1", snapshot.clone(), ToolRunJobPort::default());
    let mut driver = TestJobDriver::new(semio_framework_job::allocate_operation_id(), Generation(1));
    for _ in 0..500_000 {
        let outcome = drive_once(&mut job, &mut driver, 8);
        let terminal = matches!(outcome, Stepped::Complete | Stepped::Cancelled | Stepped::Fault);
        if let Some(payload) = tick_payload(outcome) {
            if payload.done {
                assert_valid_adjacencies(&snapshot, &payload.as_commit().assignments);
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
    for _ in 0..10_000 {
        let Some(payload) = tick_payload(drive_once(&mut job, &mut driver, semio_framework_job::INTERACTIVE_LANE_FUEL)) else {
            continue;
        };
        let decided = payload.decided_count();
        if payload.done {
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
    let snapshot = Arc::new(pipes::document());
    let mut job = Grid2dFillRunJob::new(identity(), "preview-1", snapshot, ToolRunJobPort::default());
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
