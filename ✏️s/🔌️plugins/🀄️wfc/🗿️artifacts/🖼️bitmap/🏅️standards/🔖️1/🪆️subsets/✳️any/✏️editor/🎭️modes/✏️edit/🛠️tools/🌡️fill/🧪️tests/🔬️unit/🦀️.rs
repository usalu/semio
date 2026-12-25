use semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver;

use crate::editor::bitmap::modes::edit::windows::output;
use crate::schema::snapshot::BitmapSnapshot;
use crate::standards::v1::subsets::any::io::text::snapshot::decode_base64;
use semio_framework_job::InteractiveJob as _;
use semio_plugin::Fault;
use semio_framework_tool_run::{ToolRunIdentity, ToolRunRebasePolicy, ToolRunReconfigurePolicy, ToolRunTraceKind};
use crate::editor::bitmap::modes::edit::tools::fill::*;
use crate::schema::snapshot::{BitmapColor, BitmapInput, BitmapOutputSpec, BitmapOverlappingModel};
use semio_framework_job::Generation;
use semio_plugin::ToolRunJobPort;
use semio_framework_tool_run::{ToolRunId, ToolRunStepKind, ToolRunTick};

fn stripes() -> BitmapSnapshot {
    let indices: Vec<u8> = (0..16u32).map(|cell| (cell % 2) as u8).collect();
    BitmapSnapshot {
        seed: 11,
        input: BitmapInput { width: 4, height: 4, palette: vec![BitmapColor::opaque(0, 0, 0), BitmapColor::opaque(255, 255, 255)], pixels: (indices).to_vec() },
        output: BitmapOutputSpec { width: 6, height: 4, periodic: true },
        model: BitmapOverlappingModel { pattern_size: 2, symmetry: 1, periodic_input: true, ground: None },
        pinned: Vec::new(),
        ..BitmapSnapshot::default()
    }
}

fn odd_checkerboard(seed: u64) -> BitmapSnapshot {
    let indices: Vec<u8> = (0..16u32).map(|cell| ((cell % 4 + cell / 4) % 2) as u8).collect();
    BitmapSnapshot {
        seed,
        input: BitmapInput { width: 4, height: 4, palette: vec![BitmapColor::opaque(0, 0, 0), BitmapColor::opaque(255, 255, 255)], pixels: (indices).to_vec() },
        output: BitmapOutputSpec { width: 5, height: 5, periodic: true },
        model: BitmapOverlappingModel { pattern_size: 2, symmetry: 1, periodic_input: true, ground: None },
        pinned: Vec::new(),
        ..BitmapSnapshot::default()
    }
}

fn identity() -> ToolRunIdentity {
    ToolRunIdentity::new(ToolRunId { app_instance_id: 1, run: 7 }, [0; 32])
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
fn drive_once(job: &mut BitmapFillRunJob, driver: &mut TestJobDriver, fuel: u64) -> Stepped {
    driver.step(job, fuel, |outcome| match outcome {
        None | Some(semio_framework_job::JobOutcomeBorrow::Yield { .. } | semio_framework_job::JobOutcomeBorrow::CheckpointReady { .. }) => Stepped::Yield,
        Some(semio_framework_job::JobOutcomeBorrow::PreviewReady { payload, .. }) => Stepped::Tick((0..payload.page_count()).flat_map(|index| payload.page(index).expect("page").to_vec()).collect()),
        Some(semio_framework_job::JobOutcomeBorrow::Complete { .. }) => Stepped::Complete,
        Some(semio_framework_job::JobOutcomeBorrow::Fault { .. }) => Stepped::Fault,
        Some(semio_framework_job::JobOutcomeBorrow::Cancelled { .. }) => Stepped::Cancelled,
    })
}

thread_local! {
    static FOLD: std::cell::RefCell<BitmapFillFold> = Default::default();
}

/// 🧩️ Folds one published tick; answers the full view once the tick is complete.
fn tick_payload(outcome: Stepped) -> Option<BitmapFillPayload> {
    match outcome {
        Stepped::Tick(bytes) => {
            let tick = ToolRunTick::decode(&bytes).ok()?;
            let part = tick.payload.as_ref().and_then(|raw| std::str::from_utf8(raw).ok()).and_then(BitmapFillPayload::decode_json)?;
            FOLD.with_borrow_mut(|fold| fold.take(&part).then(|| fold.view()))
        }
        _ => None,
    }
}



#[test]
fn the_fill_tool_declares_the_contract_shape() {
    let run = run_definition(output::WFC_BITMAP_WINDOW_OUTPUT);
    assert!(!run.mutating);
    assert_eq!(run.rebase, ToolRunRebasePolicy::Restart);
    assert_eq!(run.reconfigure, ToolRunReconfigurePolicy::Restart);
    assert_eq!(run.trace, ToolRunTraceKind::None);
    assert!(run.revalidate_job.is_none());
    assert_eq!(run.run_job.as_str(), RUN_JOB_KIND);
    assert!(run.windows.iter().any(|window| window.as_str() == output::WFC_BITMAP_WINDOW_OUTPUT));
    assert_eq!(definition(output::WFC_BITMAP_WINDOW_OUTPUT).id, TOOL_ID);
}

#[test]
fn the_tick_payload_schema_leaf_is_normative_json_schema() {
    let schema = payload_schema_text();
    assert!(schema.contains(PAYLOAD_SCHEMA_ID));
    assert!(schema.contains("\"decided\""));
    assert!(schema.contains("\"pixels\""));
    let payload = payload_from_assignment(2, 2, &[(0, 0), (3, 1)], false, false);
    let encoded = payload.encode_json();
    assert_eq!(BitmapFillPayload::decode_json(&encoded).expect("round-trips"), payload);
    assert_eq!(payload.decided_count(), 2);
}

#[test]
fn every_visible_solver_unit_reaches_the_bitmap_preview_in_order() {
    use semio_s_plugin_wfc_engine::{ids::PatternId, job::{SearchPulse, WfcJob}};

    let snapshot = stripes();
    let width = snapshot.output.width;
    let height = snapshot.output.height;
    let cells = width as usize * height as usize;
    let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), Generation(0), snapshot.seed);
    let (operation_id, generation) = (operation.operation, operation.generation);
    let parts = crate::inferences::compile_bitmap_collapse(&snapshot).expect("reference solver input");
    let mut reference = WfcJob::new(
        semio_framework_job::Operation::new(operation_id, semio_framework_job::RevisionId(0), generation, snapshot.seed),
        parts.model, parts.topology, snapshot.solver.job_config(), parts.domains, Vec::new(),
    );
    let mut expected = Vec::new();
    let mut visible = Vec::new();
    let mut trace = Vec::new();
    for _ in 0..500_000 {
        let pulse = reference.advance_one();
        assert!(!matches!(pulse, SearchPulse::Unsatisfiable));
        let done = matches!(pulse, SearchPulse::Solved);
        reference.drain_visible(&mut visible);
        if done || !visible.is_empty() {
            trace.extend(visible.drain(..).map(|event| BitmapFillTraceEvent {
                index: event.node,
                color: parts.decoder.anchor_tile(PatternId(event.pattern)).get(),
                discarded: event.discarded,
            }));
            let indices = reference.domain_masks().iter().take(cells).map(|domain| {
                domain.first_set().filter(|_| domain.count_ones() == 1)
                    .map(|pattern| parts.decoder.anchor_tile(pattern).get() as u8)
            }).collect::<Vec<_>>();
            expected.push((done, indices, trace.clone()));
        }
        if done { break; }
    }
    assert!(expected.last().is_some_and(|(done, indices, _)| *done && indices.iter().all(Option::is_some)), "reference reached a complete solution");
    assert!(expected.iter().any(|(done, indices, _)| !done && indices.iter().any(Option::is_some) && indices.iter().any(Option::is_none)), "reference reached an intermediate assignment");
    assert!(expected.len() > 2, "reference contains multiple nonterminal publications");

    let mut job = BitmapFillRunJob::new(identity(), ToolRunJobPort::default(), snapshot, operation);
    let mut driver = TestJobDriver::new(operation_id, generation);
    let mut expected = expected.into_iter().enumerate();
    let mut completed = false;
    for _ in 0..500_000 {
        match drive_once(&mut job, &mut driver, 1) {
            Stepped::Tick(bytes) => {
                let (index, (done, indices, trace)) = expected.next().expect("unexpected extra bitmap publication");
                let payload = tick_payload(Stepped::Tick(bytes)).expect("decodable bitmap publication");
                assert_eq!((payload.width, payload.height, payload.done, payload.contradiction), (width, height, done, false), "publication {index}");
                let (pixels, mask) = payload.render_indices();
                let actual = pixels.into_iter().zip(mask).map(|(pixel, decided)| decided.then_some(pixel)).collect::<Vec<_>>();
                assert_eq!(actual, indices, "preview assignment at publication {index}");
                assert_eq!(payload.trace, trace, "visible solver events at publication {index}");
            }
            Stepped::Yield => {}
            Stepped::Complete => {
                completed = true;
                break;
            }
            outcome => panic!("unexpected bitmap test outcome: {outcome:?}"),
        }
    }
    driver.close(&mut job);
    assert!(completed, "editor reached completion");
    assert!(expected.next().is_none(), "bitmap dropped a visible solver publication");
}

#[test]
fn the_final_payload_matches_solve_with_job() {
    for (name, snapshot) in [
        ("stripes", stripes()),
        ("rooms-16", crate::examples::rooms_16::snapshot()),
        ("flowers-24", crate::examples::flowers_24::snapshot()),
    ] {
        let oracle = crate::inferences::solve_with_clock(&snapshot, semio_framework_job::logical_now_us)
            .unwrap_or_else(|error| panic!("{name}: native inference failed: {error}"));
        let width = snapshot.output.width;
        let height = snapshot.output.height;
        let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), Generation(0), snapshot.seed);
        let mut driver = TestJobDriver::new(operation.operation, operation.generation);
        let mut job = BitmapFillRunJob::new(identity(), ToolRunJobPort::default(), snapshot, operation);
        let mut finished = None;
        let mut completed = false;
        for _ in 0..500_000 {
            match drive_once(&mut job, &mut driver, semio_framework_job::INTERACTIVE_LANE_FUEL) {
                Stepped::Tick(bytes) => {
                    let payload = tick_payload(Stepped::Tick(bytes)).expect("decodable bitmap preview");
                    if payload.done {
                        assert!(finished.replace(payload).is_none(), "{name}: repeated terminal preview");
                    }
                }
                Stepped::Complete => {
                    completed = true;
                    break;
                }
                Stepped::Yield => {}
                outcome => panic!("{name}: unexpected fill outcome {outcome:?}"),
            }
        }
        let source = &job.committed_solve().expect("committed source").source_revision;
        assert_eq!(source, &crate::standards::v1::subsets::any::io::text::snapshot::encode_base64(&identity().base_revision), "{name}");
        driver.close(&mut job);

        assert!(completed, "{name}: editor must complete");
        let finished = finished.unwrap_or_else(|| panic!("{name}: missing terminal preview"));
        assert_eq!((finished.width, finished.height, finished.contradiction), (width, height, oracle.contradiction), "{name}");
        if oracle.contradiction {
            assert!(finished.pixels.is_empty() || finished.decided_count() == 0, "{name}");
        } else {
            assert_eq!(finished.decided_count(), oracle.pixels.len(), "{name}");
            assert_eq!(decode_base64(&finished.pixels).expect("bitmap palette indices"), oracle.pixels, "{name}");
        }
        assert_eq!(finished.to_set_solve().contradiction, oracle.contradiction, "{name}");
    }
}

#[test]
fn aborting_mid_run_does_not_publish_set_solve() {
    let snapshot = stripes();
    let port = ToolRunJobPort::default();
    let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), Generation(0), snapshot.seed);
    let (operation_id, generation) = (operation.operation, operation.generation);
    let mut job = BitmapFillRunJob::new(identity(), port.clone(), snapshot, operation);
    let mut driver = TestJobDriver::new(operation_id, generation);
    let mut saw_partial = false;
    for _ in 0..20_000 {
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
    assert!(!port.has_effects(), "abort must not dispatch commit-fill-solve / SetSolve");
    driver.close(&mut job);
    assert!(!port.has_effects(), "close after abort still must not publish SetSolve");
    assert!(job.committed_solve().is_none());
}

/// 🚪️ A tab closed during a solve closes the running job without a cancel turn: at every point of the portable cases it releases its owners and dispatches nothing.
#[test]
fn closing_mid_run_releases_the_job_and_dispatches_nothing() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../../../🧪️tests/🧫️close-mid-run/🔣️.json")).expect("portable close cases");
    for case in fixture["cases"].as_array().expect("cases") {
        let snapshot = stripes();
        let port = ToolRunJobPort::default();
        let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), Generation(0), snapshot.seed);
        let (operation_id, generation) = (operation.operation, operation.generation);
        let mut job = BitmapFillRunJob::new(identity(), port.clone(), snapshot, operation);
        let mut driver = TestJobDriver::new(operation_id, generation);
        if case["closeAt"] == "afterFirstPartial" {
            let saw_partial = (0..20000).any(|_| tick_payload(drive_once(&mut job, &mut driver, 1)).is_some_and(|payload| payload.decided_count() > 0 && !payload.done));
            assert!(saw_partial, "need a live partial before closing");
        }
        driver.close(&mut job);
        assert!(!port.has_effects(), "a closed run must not dispatch: {}", case["id"]);
    }
}

#[test]
fn a_full_lane_step_publishes_a_burst_of_collapses_and_keeps_discards() {
    let snapshot = stripes();
    let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), Generation(0), snapshot.seed);
    let (operation_id, generation) = (operation.operation, operation.generation);
    let mut job = BitmapFillRunJob::new(identity(), ToolRunJobPort::default(), snapshot.clone(), operation);
    let mut driver = TestJobDriver::new(operation_id, generation);
    let mut bursts = Vec::new();
    for _ in 0..20 {
        let outcome = drive_once(&mut job, &mut driver, semio_framework_job::INTERACTIVE_LANE_FUEL);
        if let Some(payload) = tick_payload(outcome) {
            bursts.push(payload);
        }
        if bursts.iter().any(|payload| payload.done) {
            break;
        }
    }
    driver.close(&mut job);
    assert!(bursts.iter().any(|payload| payload.trace.len() > 1), "one host step must carry more than one collapse");
    let mut discarded = None;
    for seed in 1..6 {
        let snapshot = odd_checkerboard(seed);
        let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), Generation(0), snapshot.seed);
        let (operation_id, generation) = (operation.operation, operation.generation);
        let mut job = BitmapFillRunJob::new(identity(), ToolRunJobPort::default(), snapshot.clone(), operation);
        let mut driver = TestJobDriver::new(operation_id, generation);
        let mut found = None;
        for _ in 0..40 {
            let outcome = drive_once(&mut job, &mut driver, semio_framework_job::INTERACTIVE_LANE_FUEL);
            if let Some(payload) = tick_payload(outcome) {
                if !payload.done && payload.trace.iter().any(|event| event.discarded) {
                    found = Some((snapshot, payload));
                    break;
                }
            }
        }
        driver.close(&mut job);
        if found.is_some() {
            discarded = found;
            break;
        }
    }
    let (document, payload) = discarded.expect("an odd periodic checkerboard must discard a collapsed cell");
    let painted = crate::editor::bitmap::modes::edit::windows::output::layers_from_fill_payload(&document, &payload, &[]);
    let mut silent = payload.clone();
    silent.trace.clear();
    let bare = crate::editor::bitmap::modes::edit::windows::output::layers_from_fill_payload(&document, &silent, &[]);
    assert_ne!(painted, bare, "a discarded cell must stay on the canvas");
    assert!(bursts.iter().any(|payload| payload.trace.iter().any(|event| !event.discarded)), "a collapse must be in the trace");
    let document = snapshot;
    let with_trace = bursts.iter().find(|payload| payload.trace.iter().any(|event| event.discarded)).or_else(|| bursts.first());
    let payload = with_trace.expect("a burst");
    let painted = crate::editor::bitmap::modes::edit::windows::output::layers_from_fill_payload(&document, payload, &[]);
    let mut silent = payload.clone();
    silent.trace.clear();
    let bare = crate::editor::bitmap::modes::edit::windows::output::layers_from_fill_payload(&document, &silent, &[]);
    if payload.trace.iter().any(|event| event.discarded) {
        assert_ne!(painted, bare, "a discarded cell must change the paint");
    }
}

#[test]
fn rooms_16_paints_several_new_cells_in_one_host_step() {
    let snapshot = crate::examples::rooms_16::snapshot();
    let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), Generation(0), snapshot.seed);
    let (operation_id, generation) = (operation.operation, operation.generation);
    let mut job = BitmapFillRunJob::new(identity(), ToolRunJobPort::default(), snapshot, operation);
    let mut driver = TestJobDriver::new(operation_id, generation);
    let mut previous = 0usize;
    let mut best_delta = 0usize;
    for _ in 0..48 {
        let outcome = drive_once(&mut job, &mut driver, semio_framework_job::INTERACTIVE_LANE_FUEL);
        if let Some(payload) = tick_payload(outcome) {
            let len = payload.trace.len();
            best_delta = best_delta.max(len.saturating_sub(previous));
            previous = len;
            if payload.done {
                break;
            }
        }
    }
    driver.close(&mut job);
    assert!(best_delta > 1, "one host step on rooms-16 must paint more than one new cell, best {best_delta}");
}

#[test]
fn one_semantic_step_publishes_one_visible_turn() {
    let law: serde_json::Value = serde_json::from_str(semio_s_plugin_wfc_engine_oracle::step_context::SEMANTIC_STEP_VECTOR).unwrap();
    let snapshot = stripes();
    let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), Generation(1), snapshot.seed);
    let (operation_id, generation) = (operation.operation, operation.generation);
    let mut job = BitmapFillRunJob::new(identity(), ToolRunJobPort::default(), snapshot, operation);
    let mut driver = TestJobDriver::new(operation_id, generation);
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

/// 📏️ The largest tick the schema permits, every pixel decided with a full trace and full activity lists, fits one tool-run tick.
#[test]
fn the_largest_tick_fits_one_tool_run_tick() {
    let cells = 256 * 256;
    let assigned: Vec<(usize, u8)> = (0..cells).map(|index| (index, u8::MAX)).collect();
    let mut payload = payload_from_assignment(256, 256, &assigned, false, false);
    payload.trace = vec![BitmapFillTraceEvent { index: u32::MAX, color: u32::MAX, discarded: false }; 512];
    payload.wave = vec![u32::MAX; 1_024];
    payload.backtrack = vec![u32::MAX; 1_024];
    assert!(payload.encode_json().len() < semio_framework_tool_run::TOOL_RUN_TICK_BYTES_MAX * 7 / 8, "{}", payload.encode_json().len());
}

/// 🧩️ A tick larger than one part joins in order, shows nothing before its last part and is dropped when a part is missing.
#[test]
fn tick_parts_join_in_order_and_later_ticks_touch_only_their_pixels() {
    let cell = BitmapFillCell { decided: true, color: 3, ..Default::default() };
    let side = 512u32;
    let records = pack_records((0..side * side).map(|index| (index, cell)));
    let chunks = split_records(&records);
    assert!(chunks.len() > 1 && chunks.iter().all(|(_, _, cells)| cells.len() <= PART_BYTES));
    let ticks: Vec<BitmapFillPayload> = chunks.into_iter().map(|(part, parts, cells)| BitmapFillPayload { width: side, height: side, revision: 1, part, parts, cells, ..Default::default() }).collect();
    let mut fold = BitmapFillFold::default();
    assert!(!fold.take(&ticks[0]) && !fold.take(&ticks[2]) && !fold.take(&ticks[1]), "a gap drops everything held");
    for (index, tick) in ticks.iter().enumerate() {
        assert_eq!(fold.take(tick), index + 1 == ticks.len(), "part {index}");
    }
    assert_eq!(fold.board.decided(), (side * side) as usize);
    let cleared = pack_records([(7, BitmapFillCell::default())]);
    assert_eq!(cleared.len(), RECORD_BYTES);
    let delta = BitmapFillPayload { width: side, height: side, revision: 2, base: 1, cells: split_records(&cleared).remove(0).2, ..Default::default() };
    assert!(fold.take(&delta));
    assert_eq!(fold.board.decided(), (side * side) as usize - 1);
    assert_eq!(decode_base64(&fold.view().decided).map(|mask| (mask[6], mask[7])), Some((1, 0)));
}

/// 🧺️ The parts of a finished result join to the whole once, and only in order.
#[test]
fn result_parts_join_to_the_whole_result() {
    assert_eq!(BitmapCommitJoin::take(901, "r", 0, 0, "ab", "cd"), Some(("ab".into(), "cd".into())));
    assert_eq!(BitmapCommitJoin::take(901, "r", 0, 2, "ab", "cd"), None);
    assert_eq!(BitmapCommitJoin::take(901, "r", 1, 2, "ef", ""), Some(("abef".into(), "cd".into())));
    assert_eq!(BitmapCommitJoin::take(901, "r", 1, 2, "ef", ""), None);
}

/// 🧫️ The records and part counts match the portable cases.
#[test]
fn tick_records_match_the_portable_cases() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🧩️ticks/🔣️.json")).expect("tick cases");
    assert_eq!((fixture["partBytes"].as_u64(), fixture["recordBytes"].as_u64()), (Some(PART_BYTES as u64), Some(RECORD_BYTES as u64)));
    let byte = |value: &serde_json::Value| value.as_u64().expect("byte") as u8;
    let cells: Vec<(u32, BitmapFillCell)> = fixture["records"].as_array().expect("records").iter().map(|row| {
        (row["index"].as_u64().expect("index") as u32, BitmapFillCell { decided: row["decided"] == true, color: byte(&row["color"]), count: byte(&row["count"]), blend: [byte(&row["blend"][0]), byte(&row["blend"][1]), byte(&row["blend"][2])] })
    }).collect();
    let encoded = split_records(&pack_records(cells.clone())).remove(0).2;
    assert_eq!(Some(encoded.as_str()), fixture["encoded"].as_str());
    assert_eq!(unpack_records(&decode_base64(&encoded).expect("base64")).collect::<Vec<_>>(), cells);
    for row in fixture["splits"].as_array().expect("splits") {
        let changed = row["changed"].as_u64().expect("changed") as usize;
        assert_eq!(u64::from(split_records(&vec![0; changed * RECORD_BYTES])[0].1), row["parts"].as_u64().expect("parts"), "{changed}");
    }
}

/// 🧯️ A fill that gives up on its backtrack budget ends with a danger step and keeps every pixel it had decided; only the pixel the contradiction emptied is taken back, and the trace says so.
#[test]
fn a_fill_out_of_backtracks_keeps_every_decided_pixel() {
    let failed = (0..256u64).find_map(|seed| {
        let mut snapshot = if seed % 2 == 0 { crate::examples::rooms_16::snapshot() } else { crate::examples::flowers_24::snapshot() };
        snapshot.seed = seed;
        snapshot.solver.max_backtracks = Some(0);
        let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), Generation(0), snapshot.seed);
        let port = ToolRunJobPort::default();
        let mut driver = TestJobDriver::new(operation.operation, operation.generation);
        let mut job = BitmapFillRunJob::new(identity(), port.clone(), snapshot, operation);
        let mut danger = false;
        let mut last = None;
        for _ in 0..500_000 {
            match drive_once(&mut job, &mut driver, semio_framework_job::INTERACTIVE_LANE_FUEL) {
                Stepped::Tick(bytes) => {
                    danger |= ToolRunTick::decode(&bytes).expect("tick").steps.iter().any(|step| step.kind == ToolRunStepKind::Danger);
                    last = tick_payload(Stepped::Tick(bytes)).or(last);
                }
                Stepped::Complete => break,
                Stepped::Yield => {}
                outcome => panic!("seed {seed}: unexpected fill outcome {outcome:?}"),
            }
        }
        let solve = job.committed_solve().cloned();
        driver.close(&mut job);
        let last = last.filter(|last| last.done && danger && last.trace.len() > 1)?;
        Some((last, solve.expect("a stopped run hands its result over"), port.has_effects()))
    });
    let (last, solve, dispatched) = failed.expect("one seed runs out of backtracks after several pixels");
    assert!(dispatched && !last.contradiction && !solve.contradiction);
    let (indices, decided) = last.render_indices();
    let rejected: std::collections::BTreeSet<u32> = last.trace.iter().filter(|event| event.discarded).map(|event| event.index).collect();
    assert!(rejected.len() <= 1 && rejected.iter().all(|index| !decided[*index as usize]), "only the emptied pixel is taken back: {rejected:?}");
    for event in last.trace.iter().filter(|event| !rejected.contains(&event.index)) {
        assert!(decided[event.index as usize], "pixel {} was decided before the run stopped", event.index);
        assert_eq!(u32::from(indices[event.index as usize]), event.color);
    }
    assert!(last.decided_count() < decided.len());
    assert_eq!(solve.output_decided.as_deref(), Some(last.decided.as_str()));
    assert_eq!(solve.output_pixels.as_deref(), Some(last.pixels.as_str()));
}

/// 🔭️ What the search did last reaches the output window: each tick's active, propagated, taken-back and contradicting pixels name output pixels and are drawn as their own layers.
#[test]
fn the_last_step_of_the_search_reaches_the_output_window() {
    let mut seen = std::collections::BTreeSet::<&str>::new();
    for seed in 0..256u64 {
        let mut snapshot = if seed % 2 == 0 { crate::examples::rooms_16::snapshot() } else { crate::examples::flowers_24::snapshot() };
        snapshot.seed = seed;
        let cells = (snapshot.output.width * snapshot.output.height) as usize;
        let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), Generation(0), snapshot.seed);
        let mut driver = TestJobDriver::new(operation.operation, operation.generation);
        let mut job = BitmapFillRunJob::new(identity(), ToolRunJobPort::default(), snapshot.clone(), operation);
        for _ in 0..500_000 {
            let view = match drive_once(&mut job, &mut driver, semio_framework_job::INTERACTIVE_LANE_FUEL) {
                Stepped::Complete => break,
                outcome => tick_payload(outcome),
            };
            let Some(view) = view.filter(|view| !view.done) else { continue };
            let layers = output::render_layers_fingerprint(&snapshot, &Default::default(), &Default::default(), Some((&view, [0; 32])), Some([0; 32]));
            let marks = [("out-active", view.active.into_iter().collect::<Vec<_>>()), ("out-wave", view.wave.clone()), ("out-backtrack", view.backtrack.clone()), ("out-conflict", view.conflict.into_iter().collect())];
            for (layer, pixels) in marks {
                assert!(pixels.iter().all(|pixel| (*pixel as usize) < cells), "seed {seed}: {layer} names something other than a pixel: {pixels:?}");
                if !pixels.is_empty() {
                    assert!(layers.contains(&format!("\"{layer}\"")), "seed {seed}: {layer} is not drawn for {pixels:?}");
                    seen.insert(layer);
                }
            }
        }
        driver.close(&mut job);
        if seen.len() == 4 {
            break;
        }
    }
    assert_eq!(seen.into_iter().collect::<Vec<_>>(), ["out-active", "out-backtrack", "out-conflict", "out-wave"]);
}

/// 🎨️ While the search runs, every pixel's listed colours are the ones its tick counts, and a decided pixel lists exactly its own.
#[test]
fn the_running_search_lists_the_colours_each_pixel_has_left() {
    let snapshot = crate::examples::flowers_24::snapshot();
    let pixels: Vec<u32> = (0..snapshot.output.width * snapshot.output.height).collect();
    let id = ToolRunId { app_instance_id: 4242, run: 1 };
    let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), Generation(0), snapshot.seed);
    let mut driver = TestJobDriver::new(operation.operation, operation.generation);
    let mut job = BitmapFillRunJob::new(ToolRunIdentity::new(id, [0; 32]), ToolRunJobPort::default(), snapshot, operation);
    let mut checked = 0;
    for _ in 0..500_000 {
        let view = match drive_once(&mut job, &mut driver, semio_framework_job::INTERACTIVE_LANE_FUEL) {
            Stepped::Complete => break,
            outcome => tick_payload(outcome),
        };
        let Some(view) = view.filter(|view| !view.done) else { continue };
        let counts = decode_base64(&view.counts).expect("counts");
        BitmapFillFolds::view(id, u64::MAX);
        let search = BitmapFillFolds::inspect(id, &pixels).expect("the run has ticked");
        assert_eq!((search.total, search.decided), (pixels.len(), view.decided_count()));
        for (index, cell) in search.cells.iter().enumerate() {
            if let Some(colors) = &cell.colors {
                assert_eq!(colors.len(), usize::from(counts[index]), "pixel {index}");
                assert!(cell.decided.is_none_or(|color| colors == &[u32::from(color)]), "pixel {index}: {cell:?}");
            }
        }
        checked += 1;
    }
    driver.close(&mut job);
    assert!(checked > 1);
}
