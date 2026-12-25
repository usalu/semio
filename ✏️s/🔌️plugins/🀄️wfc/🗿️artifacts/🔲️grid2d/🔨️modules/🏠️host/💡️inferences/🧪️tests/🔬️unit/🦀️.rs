//! 🧪️ `s.wfc.grid2d.solve` laws — determinism under a fixed seed, the unsatisfiable verdict, the
//! masked-cell omission and the entropy map's own shape.

use crate::host::inferences::{Grid2dInferenceJob, Grid2dInferenceRequest};
use crate::standards::v1::subsets::any::schema::inferences::Grid2dInferenceCommit;
use crate::schema::snapshot::Grid2dSnapshot;
use crate::host::inferences::*;
use crate::standards::v1::subsets::any::schema::inferences::{shannon_entropy_over_tiles, Grid2dEntropy };
use semio_framework_job::InteractiveJob;
use crate::schema::snapshot::{WfcAdjacencyRule2d, WfcCell2d, WfcDirection2d, WfcHeuristic2d, WfcPinnedCell2d, WfcRestart2d, WfcRestartKind2d, WfcRestrictedCell2d, WfcSolver2d, WfcTile2d, WfcTileMedia2d};

fn tile(id: &str, weight: f64) -> WfcTile2d {
    WfcTile2d { id: id.into(), label: None, weight, media: WfcTileMedia2d::default(), symmetry: Default::default() }
}

/// 🧩️ Two tiles that may sit beside each other in either canonical direction — always solvable.
fn permissive(width: u32, height: u32) -> Grid2dSnapshot {
    let mut rules = Vec::new();
    for a in ["ink", "void"] {
        for b in ["ink", "void"] {
            for (direction, slug) in [(WfcDirection2d::Right, "right"), (WfcDirection2d::Bottom, "bottom")] {
                rules.push(WfcAdjacencyRule2d { id: format!("rule-{slug}-{a}-{b}"), tile_a_id: a.into(), tile_b_id: b.into(), direction, allowed: true });
            }
        }
    }
    rules.sort_by(|left, right| left.id.cmp(&right.id));
    Grid2dSnapshot { seed: 7, width, height, tiles: vec![tile("ink", 1.0), tile("void", 3.0)], rules, ..Default::default() }
}

fn resumable_result(snapshot: &Grid2dSnapshot) -> Result<Grid2dInferenceCommit, String> {
    let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), semio_framework_job::Generation(1), snapshot.seed);
    let mut job = Grid2dInferenceJob::new(operation, Grid2dInferenceRequest { snapshot: Some(snapshot.clone()), checkpoint: None })?;
    let mut driver = semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::new(operation.operation, operation.generation);
    let bytes = driver.completed_output(&mut job, 64, 2_000_000)?;
    let text = std::str::from_utf8(&bytes).map_err(|error| error.to_string())?;
    crate::standards::v1::subsets::any::io::text::inferences::decode_inference_value::<Grid2dInferenceCommit>(text).map_err(|error| error.to_string())
}

#[test]
fn the_same_seed_solves_to_the_same_assignment() {
    let document = permissive(4, 3);
    let first = solve_with_clock(&document, semio_framework_job::logical_now_us).expect("solve completes");
    let second = solve_with_clock(&document, semio_framework_job::logical_now_us).expect("solve repeats");
    assert!(!first.contradiction, "a permissive rule set is satisfiable");
    assert_eq!(first.assignments.len(), 12, "every unmasked cell is assigned");
    assert_eq!(first.assignments, second.assignments, "the solve must be a pure function of the document, seed included");
}

#[test]
fn a_different_seed_is_still_a_valid_solve() {
    let mut document = permissive(4, 3);
    document.seed = 4_242;
    let commit = solve_with_clock(&document, semio_framework_job::logical_now_us).expect("solve completes");
    assert!(!commit.contradiction);
    assert!(commit.assignments.iter().all(|(_, _, tile)| tile == "ink" || tile == "void"));
}

#[test]
fn an_empty_rule_set_contradicts_the_moment_two_cells_are_adjacent() {
    let mut document = permissive(3, 1);
    document.rules.clear();
    let commit = solve_with_clock(&document, semio_framework_job::logical_now_us).expect("solve completes");
    assert!(commit.contradiction, "with no rule authored every pair is forbidden, so a 3×1 grid is unsatisfiable");
    assert!(commit.assignments.is_empty());
}

#[test]
fn a_document_with_no_tiles_contradicts_without_reaching_the_solver() {
    let document = Grid2dSnapshot { width: 2, height: 2, ..Default::default() };
    let commit = solve_with_clock(&document, semio_framework_job::logical_now_us).expect("solve completes");
    assert!(commit.contradiction);
}

#[test]
fn a_masked_cell_is_omitted_from_the_assignment() {
    let mut document = permissive(3, 2);
    document.masked = vec![WfcCell2d { x: 2, y: 1 }];
    let commit = solve_with_clock(&document, semio_framework_job::logical_now_us).expect("solve completes");
    assert_eq!(commit.assignments.len(), 5, "the masked cell carries no assignment");
    assert!(commit.assignments.iter().all(|(x, y, _)| !(*x == 2 && *y == 1)));
}

#[test]
fn a_pinned_cell_keeps_the_tile_it_was_pinned_to() {
    let mut document = permissive(3, 2);
    document.pinned = vec![WfcPinnedCell2d { x: 1, y: 1, tile_id: "ink".into() }];
    let commit = solve_with_clock(&document, semio_framework_job::logical_now_us).expect("solve completes");
    let pinned = commit.assignments.iter().find(|(x, y, _)| *x == 1 && *y == 1).expect("the pinned cell is assigned");
    assert_eq!(pinned.2, "ink");
}

#[test]
fn the_entropy_map_states_one_row_per_cell_and_zero_where_the_cell_is_determined() {
    let mut document = permissive(3, 2);
    document.pinned = vec![WfcPinnedCell2d { x: 0, y: 0, tile_id: "ink".into() }];
    document.masked = vec![WfcCell2d { x: 2, y: 1 }];
    let commit = solve_with_clock(&document, semio_framework_job::logical_now_us).expect("solve completes");
    assert_eq!(commit.entropy.len(), 6);
    let value_at = |x: u32, y: u32| commit.entropy.iter().find(|(ex, ey, _)| *ex == x && *ey == y).map(|(_, _, value)| *value).expect("cell present");
    assert_eq!(value_at(0, 0), 0.0, "a pinned cell is fully determined");
    assert_eq!(value_at(2, 1), 0.0, "a masked cell is outside the problem");
    assert!(value_at(1, 1) > 0.0, "an open cell carries the prior entropy of the tile distribution");
}

#[test]
fn the_prior_entropy_is_the_shannon_entropy_of_the_weight_distribution() {
    let document = permissive(2, 2);
    let total = 1.0 + 3.0;
    let expected = -((1.0 / total) * (1.0f64 / total).ln() + (3.0 / total) * (3.0f64 / total).ln());
    assert!((shannon_entropy_over_tiles(&document) - expected).abs() < 1e-12);
}

#[test]
fn the_resumable_job_commits_the_complete_answer_and_entropy() {
    let document = permissive(3, 2);
    let solved = resumable_result(&document).expect("resumable permissive grid completes");
    assert_eq!(solved.assignments.len(), 6);
    assert!(!solved.contradiction);
    assert_eq!(solved.entropy.len(), 6);
    assert_eq!(<Grid2dEntropy as store::InferredField<Grid2dSnapshot>>::plan(&document).len(), 6);
}

#[test]
fn the_routed_metadata_names_this_artifact_and_its_own_tool_id() {
    let metadata = grid2d_inference_metadata();
    assert_eq!(metadata.owner, "wfc");
    assert_eq!(metadata.artifact_kind, "s.wfc.grid2d");
    assert_eq!(metadata.inference_schema, GRID2D_INFERENCE_TOOL_ID);
    assert_eq!(GRID2D_INFERENCE_JOB_KIND, "semio.infer");
}

#[test]
fn the_inference_descriptor_carries_five_real_leaves() {
    let descriptor = grid2d_artifact_inference_descriptor();
    assert_eq!(descriptor.id, "s.wfc.grid2d.solve");
    for format in semio_framework_schema_registry::SchemaFormat::ALL {
        let leaf = semio_framework_schema_registry::resolved_leaf_body(descriptor.id, "inference", format, &descriptor.inference);
        assert!(!leaf.trim().is_empty(), "{format:?}");
    }
}

#[test]
fn the_inference_job_publishes_a_twenty_five_byte_preview() {
    let document = permissive(3, 2);
    let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), semio_framework_job::Generation(1), document.seed);
    let mut job = Grid2dInferenceJob::new(operation, Grid2dInferenceRequest { snapshot: Some(document), checkpoint: None }).expect("admit");
    let mut driver = semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::new(operation.operation, operation.generation);
    for _ in 0..100_000 {
        let preview = driver.step(&mut job, 1, |outcome| match outcome {
            Some(semio_framework_job::JobOutcomeBorrow::PreviewReady { payload, .. }) => Some((0..payload.page_count()).flat_map(|index| payload.page(index).expect("page").to_vec()).collect::<Vec<u8>>()),
            Some(semio_framework_job::JobOutcomeBorrow::Complete { .. } | semio_framework_job::JobOutcomeBorrow::Cancelled { .. } | semio_framework_job::JobOutcomeBorrow::Fault { .. }) => panic!("expected a preview before the terminal outcome"),
            _ => None,
        });
        if let Some(bytes) = preview {
            assert_eq!(bytes.len(), 25, "the parent inference preview is a fixed 25-byte progress record");
            driver.close(&mut job);
            return;
        }
    }
    driver.close(&mut job);
    panic!("no preview published");
}

/// 🔁️ Three cells in a ring where only unlike neighbours may touch: every domain keeps support, so only search proves the odd cycle unsatisfiable.
fn odd_ring(solver: WfcSolver2d) -> Grid2dSnapshot {
    let mut document = permissive(3, 1);
    document.periodic_x = true;
    document.rules.retain(|rule| rule.direction != WfcDirection2d::Right || rule.tile_a_id != rule.tile_b_id);
    document.solver = solver;
    document
}

fn failure_of(snapshot: &Grid2dSnapshot) -> Option<semio_s_plugin_wfc_engine::job::WfcFailureKind> {
    let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), semio_framework_job::Generation(1), snapshot.seed);
    let mut job = Grid2dInferenceJob::new(operation, Grid2dInferenceRequest { snapshot: Some(snapshot.clone()), checkpoint: None }).expect("the job builds");
    let mut driver = semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::new(operation.operation, operation.generation);
    driver.completed_output(&mut job, 64, 2_000_000).expect("the contradicted solve still completes");
    job.failure()
}

#[test]
fn the_default_solver_proves_an_odd_ring_unsatisfiable() {
    assert_eq!(failure_of(&odd_ring(WfcSolver2d::default())), Some(semio_s_plugin_wfc_engine::job::WfcFailureKind::Unsatisfiable));
}

#[test]
fn a_zero_backtrack_budget_reaches_the_solve_and_exhausts_it() {
    let solver = WfcSolver2d { max_backtracks: Some(0), ..WfcSolver2d::default() };
    assert_eq!(failure_of(&odd_ring(solver)), Some(semio_s_plugin_wfc_engine::job::WfcFailureKind::BacktrackBudgetExhausted));
}

#[test]
fn a_restarting_solver_with_two_attempts_exhausts_its_attempts() {
    let solver = WfcSolver2d { heuristic: WfcHeuristic2d::Scanline, restart: WfcRestart2d { kind: WfcRestartKind2d::Fixed, base: Some(1), factor: None }, max_attempts: 2, ..WfcSolver2d::default() };
    let mut two_levels = odd_ring(solver);
    two_levels.height = 2;
    two_levels.masked = vec![crate::schema::snapshot::WfcCell2d { x: 2, y: 0 }];
    assert_eq!(failure_of(&two_levels), Some(semio_s_plugin_wfc_engine::job::WfcFailureKind::AttemptsExhausted));
}

#[test]
fn a_satisfiable_document_records_no_failure_under_any_solver() {
    let mut document = permissive(4, 3);
    document.solver = WfcSolver2d { heuristic: WfcHeuristic2d::Scanline, max_backtracks: Some(0), ..WfcSolver2d::default() };
    assert_eq!(failure_of(&document), None);
}

/// 🚪️ A checkpoint of a run that solved only a selection is refused by the whole-grid job, which publishes the refusal instead of resuming.
#[test]
fn a_checkpoint_of_another_scope_is_refused() {
    use semio_framework_job::JobOutcomeBorrow;
    let document = permissive(4, 3);
    let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), semio_framework_job::Generation(1), document.seed);
    let admit = |operation: semio_framework_job::Operation, checkpoint| {
        let job = Grid2dInferenceJob::new(operation, Grid2dInferenceRequest { snapshot: Some(document.clone()), checkpoint }).expect("the job builds");
        (job, semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::new(operation.operation, operation.generation))
    };
    let (mut scoped, mut driver) = admit(operation, None);
    let mut narrowed = false;
    let mut checkpoint = None;
    for _ in 0..100_000 {
        checkpoint = driver.step(&mut scoped, 1, |outcome| match outcome {
            Some(JobOutcomeBorrow::CheckpointReady { state, .. }) => Some((0..state.page_count()).flat_map(|index| state.page(index).expect("page").to_vec()).collect::<Vec<u8>>()),
            _ => None,
        });
        if checkpoint.is_some() {
            break;
        }
        narrowed = narrowed || scoped.narrow_for_laws(vec![semio_s_plugin_wfc_engine::ids::NodeId::from_index(0)]);
    }
    driver.close(&mut scoped);
    let later = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(1), semio_framework_job::Generation(2), document.seed);
    let (mut resumed, mut driver) = admit(later, Some(checkpoint.expect("the scoped run publishes a checkpoint")));
    let refused = (0..100_000).find_map(|_| {
        driver.step(&mut resumed, 1, |outcome| match outcome {
            Some(JobOutcomeBorrow::Fault { detail, .. }) => Some(String::from_utf8_lossy(&(0..detail.page_count()).flat_map(|index| detail.page(index).expect("page").to_vec()).collect::<Vec<u8>>()).into_owned()),
            Some(JobOutcomeBorrow::Complete { .. }) => Some("completed".to_owned()),
            _ => None,
        })
    });
    driver.close(&mut resumed);
    assert_eq!(refused.as_deref(), Some("wfc-checkpoint-scope-mismatch"));
}

/// 🏋️ No permitted document exceeds its headless budget by construction.
#[test]
fn headless_budgets_follow_the_document() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🏋️budgets.json")).expect("budget fixture");
    for row in fixture["budgets"].as_array().expect("budgets") {
        let number = |key: &str| row[key].as_u64().expect("number");
        assert_eq!(headless_budget(number("cells"), number("patterns")), (number("fuel"), number("items") as usize, number("micros")), "{row}");
    }
}

/// ⏱️ A crossing ends on the grant, a lossless outcome or the terminal, never once per preview or output entry.
#[test]
fn a_whole_solve_grant_settles_the_solve_in_a_bounded_number_of_crossings() {
    use semio_framework_job::JobOutcomeBorrow;
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/⏱️relay-crossing-grant-law.json")).expect("relay crossing law parses");
    let side = |key: &str| law[key].as_u64().expect("side") as u32;
    let snapshot = permissive(side("width"), side("height"));
    let grant = &law["wholeSolveGrant"];
    let started = std::time::Instant::now();
    solve_with_clock(&snapshot, semio_framework_job::logical_now_us).expect("solves natively");
    let native = started.elapsed();
    let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), semio_framework_job::Generation(1), snapshot.seed);
    let mut job = Grid2dInferenceJob::new(operation, Grid2dInferenceRequest { snapshot: Some(snapshot), checkpoint: None }).expect("admits").with_terminal_publications();
    let fuel = grant["fuel"].as_u64().expect("fuel");
    let mut driver = semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::with_work_stock(operation.operation, operation.generation, fuel);
    let ceiling = grant["maxCrossings"].as_u64().expect("ceiling") as usize;
    let started = std::time::Instant::now();
    let mut crossings = 0;
    let mut stages = std::collections::BTreeMap::<String, usize>::new();
    let completed = loop {
        crossings += 1;
        *stages.entry(format!("{:?}", job.stage())).or_default() += 1;
        assert!(crossings <= 100_000, "the solve does not settle");
        let settled = driver.step(&mut job, fuel, |outcome| match outcome {
            Some(JobOutcomeBorrow::Complete { .. }) => Some(true),
            Some(JobOutcomeBorrow::Fault { .. } | JobOutcomeBorrow::Cancelled { .. }) => Some(false),
            _ => None,
        });
        if let Some(completed) = settled {
            break completed;
        }
    };
    let relayed = started.elapsed();
    driver.close(&mut job);
    assert!(completed, "the solve failed after {crossings} crossings");
    std::io::Write::write_fmt(&mut std::io::stderr(), format_args!("[grid2d-whole-solve] {crossings} crossings, by stage {stages:?}\n")).expect("stderr");
    assert!(crossings <= ceiling, "{crossings} crossings, the law allows {ceiling}; by stage {stages:?}");
    let allowed = grant["maxWallRatioToHeadlessNative"].as_f64().expect("ratio");
    let ratio = relayed.as_secs_f64() / native.as_secs_f64();
    assert!(ratio <= allowed, "{relayed:?} against {native:?} natively ({ratio:.2}x), the law allows {allowed}x");
}

/// 🧩️ The small example of the service: one hole, one pinned and one restricted cell.
fn served() -> Grid2dSnapshot {
    Grid2dSnapshot {
        masked: vec![WfcCell2d { x: 3, y: 2 }],
        pinned: vec![WfcPinnedCell2d { x: 0, y: 0, tile_id: "ink".into() }],
        restricted: vec![WfcRestrictedCell2d { x: 1, y: 0, tile_ids: vec!["ink".into()] }],
        ..permissive(4, 3)
    }
}

/// ⏭️ A later operation on the same document: new id, revision and generation.
fn later_operation() -> semio_framework_job::Operation {
    semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(1), semio_framework_job::Generation(2), served().seed)
}

fn served_operation() -> semio_framework_job::Operation {
    semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), semio_framework_job::Generation(1), served().seed)
}

fn admitted(operation: semio_framework_job::Operation, seed: Option<u64>, checkpoint: Option<Vec<u8>>) -> Grid2dInferenceJob {
    let pack = pack::snapshot::ArtifactPack::encode_pack(&served());
    <Grid2dInferenceJob as semio_plugin::RetainedInferenceJob>::admit(operation, &pack, semio_plugin::SeededInferenceRequest { seed, checkpoint }).expect("admitted")
}

fn commit_of(bytes: &[u8]) -> Grid2dInferenceCommit {
    let text = std::str::from_utf8(bytes).expect("utf-8");
    crate::standards::v1::subsets::any::io::text::inferences::decode_inference_value::<Grid2dInferenceCommit>(text).expect("commit shape")
}

fn finished(operation: semio_framework_job::Operation, mut job: Grid2dInferenceJob) -> Vec<(u32, u32, String)> {
    let mut driver = semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::new(operation.operation, operation.generation);
    commit_of(&driver.completed_output(&mut job, 64, 2_000_000).expect("the solve completes")).assignments
}

#[test]
fn a_job_admitted_from_the_pack_reads_pins_restrictions_and_the_given_seed() {
    let solve = |seed| {
        let operation = served_operation();
        finished(operation, admitted(operation, seed, None))
    };
    let own = solve(None);
    assert_eq!(own.len(), 11, "the hole is left out");
    for cell in [(0, 0), (1, 0)] {
        assert!(own.contains(&(cell.0, cell.1, "ink".to_string())), "{cell:?}");
    }
    assert_eq!(solve(Some(served().seed)), own, "the document's own seed, given, changes nothing");
    let replaced = solve(Some(4_242));
    assert_eq!(solve(Some(4_242)), replaced, "the same seed gives the same result");
    let mut reseeded = served();
    reseeded.seed = 4_242;
    assert_eq!(replaced, resumable_result(&reseeded).expect("solves").assignments, "a given seed replaces the document's own");
}

#[test]
fn partial_results_name_decided_cells_only_and_grow() {
    use semio_plugin::RetainedInferenceJob;
    let operation = served_operation();
    let last = finished(operation, admitted(operation, None, None));
    let mut job = admitted(operation, None, None);
    let mut driver = semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::new(operation.operation, operation.generation);
    let mut seen = vec![0];
    for _ in 0..100_000 {
        let done = driver.step(&mut job, 1, |outcome| matches!(outcome, Some(semio_framework_job::JobOutcomeBorrow::Complete { .. })));
        let (solved, total) = job.cells();
        assert_eq!(total, 11);
        let partial = commit_of(&job.partial().expect("partial")).assignments;
        assert_eq!(partial.len(), solved);
        assert!(partial.iter().all(|row| last.contains(row)), "{partial:?}");
        assert!(solved >= seen[seen.len() - 1], "a solve without contradictions never loses a cell");
        if solved > seen[seen.len() - 1] {
            seen.push(solved);
        }
        if done {
            break;
        }
    }
    driver.close(&mut job);
    assert_eq!(seen.last(), Some(&11));
    assert!(seen.len() > 2, "cells arrive over several turns: {seen:?}");
}

#[test]
fn a_partial_result_with_long_quoted_tile_ids_stays_bounded_and_still_counts_every_cell() {
    use semio_plugin::RetainedInferenceJob;
    let long = |id: &str| format!("{id}{}", "\"".repeat(1_000));
    let mut snapshot = Grid2dSnapshot { width: 20, height: 20, ..served() };
    for tile in &mut snapshot.tiles {
        tile.id = long(&tile.id);
    }
    for rule in &mut snapshot.rules {
        rule.tile_a_id = long(&rule.tile_a_id);
        rule.tile_b_id = long(&rule.tile_b_id);
    }
    snapshot.pinned[0].tile_id = long("ink");
    snapshot.restricted[0].tile_ids = vec![long("ink")];
    let operation = served_operation();
    let pack = pack::snapshot::ArtifactPack::encode_pack(&snapshot);
    let mut job = <Grid2dInferenceJob as RetainedInferenceJob>::admit(operation, &pack, semio_plugin::SeededInferenceRequest::default()).expect("admitted");
    let mut driver = semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::new(operation.operation, operation.generation);
    for _ in 0..100_000 {
        driver.step(&mut job, 1, |_| ());
        if job.cells().0 == 399 {
            break;
        }
    }
    let partial = job.partial().expect("partial");
    assert!(partial.len() <= WFC_GRID2D_PARTIAL_MAXIMUM_TEXT_BYTES, "{}", partial.len());
    let named = commit_of(&partial).assignments.len();
    assert!((200..300).contains(&named), "{named}");
    assert_eq!(job.cells(), (399, 399));
    driver.close(&mut job);
}

#[test]
fn a_checkpoint_of_a_run_resumes_to_the_same_result() {
    use semio_framework_job::JobOutcomeBorrow;
    let operation = served_operation();
    let mut job = admitted(operation, None, None);
    let mut driver = semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::new(operation.operation, operation.generation);
    let checkpoint = (0..100_000)
        .find_map(|_| {
            driver.step(&mut job, 1, |outcome| match outcome {
                Some(JobOutcomeBorrow::CheckpointReady { state, .. }) => Some((0..state.page_count()).flat_map(|index| state.page(index).expect("page").to_vec()).collect::<Vec<u8>>()),
                _ => None,
            })
        })
        .expect("the run publishes a checkpoint");
    driver.close(&mut job);
    let resumed = later_operation();
    assert_eq!(finished(resumed, admitted(resumed, None, Some(checkpoint))), finished(operation, admitted(operation, None, None)), "a checkpoint resumes under a new operation, revision and generation");
}

/// 🔁️ One turn as the host takes it, under one unit of loaned work.
fn turned(driver: &mut semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver, job: &mut Grid2dInferenceJob) -> semio_plugin::InferenceJobTurn {
    let mut reached = None;
    driver
        .turn(|cx| {
            let deadline = cx.original_absolute_deadline_us();
            cx.with_original_work_loan(1, deadline, |cx| {
                reached = Some(<Grid2dInferenceJob as semio_plugin::RetainedInferenceJob>::turn(job, cx)?);
                Ok(())
            })
        })
        .expect("the turn runs");
    reached.expect("one turn result")
}

#[test]
fn turns_reach_a_checkpoint_and_the_complete_result() {
    use semio_plugin::InferenceJobTurn;
    let operation = served_operation();
    let mut job = admitted(operation, None, None);
    let mut driver = semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::new(operation.operation, operation.generation);
    let mut checkpoint = None;
    let complete = (0..100_000)
        .find_map(|_| match turned(&mut driver, &mut job) {
            InferenceJobTurn::Working => None,
            InferenceJobTurn::Checkpoint(bytes) => {
                checkpoint = Some(bytes);
                None
            }
            InferenceJobTurn::Complete(bytes) => Some(bytes),
            InferenceJobTurn::Refused => panic!("a satisfiable run is not refused"),
        })
        .expect("the run completes");
    driver.close(&mut job);
    let assignments = commit_of(&complete).assignments;
    assert_eq!(assignments, finished(operation, admitted(operation, None, None)));
    let resumed = later_operation();
    assert_eq!(finished(resumed, admitted(resumed, None, Some(checkpoint.expect("a checkpoint on the way")))), assignments);
}

#[test]
fn a_turn_of_a_cancelled_run_is_refused() {
    use semio_plugin::InferenceJobTurn;
    let operation = served_operation();
    let mut job = admitted(operation, None, None);
    let mut driver = semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::new(operation.operation, operation.generation);
    assert!(matches!(turned(&mut driver, &mut job), InferenceJobTurn::Working));
    job.begin_close();
    assert!((0..4096).any(|_| matches!(turned(&mut driver, &mut job), InferenceJobTurn::Refused)), "cancellation ends the run");
    driver.close(&mut job);
}

#[test]
fn an_unreadable_pack_is_refused_by_name() {
    let refusal = <Grid2dInferenceJob as semio_plugin::RetainedInferenceJob>::admit(served_operation(), b"not a pack", semio_plugin::SeededInferenceRequest::default()).err().expect("refused");
    assert!(refusal.starts_with("grid2d-document:"), "{refusal}");
}
