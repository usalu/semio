//! 🧪️ Inference facet — the solve is DETERMINISTIC for a seed, a sample that cannot tile its output
//! is reported as a contradiction rather than a wrong answer, and the roster identity is the one the
//! plugin root advertises.

use crate::host::inferences::{BitmapInferenceJob, BitmapInferenceRequest};
use crate::standards::v1::subsets::any::schema::inferences::BitmapInferenceCommit;
use semio_framework_job::InteractiveJob;
use crate::schema::snapshot::BitmapSnapshot;
use crate::host::inferences::*;
use crate::standards::v1::subsets::any::schema::inferences::{pattern_universe_entropy, symmetry_group, BitmapEntropy };
use crate::schema::snapshot::{BitmapColor, BitmapInput, BitmapOutputSpec, BitmapOverlappingModel, BitmapPinnedPixel};
use semio_framework_test_fixtures::fixture_text;

/// 🧪️ A 4 × 4 vertical-stripe sample: every `2 × 2` window is one of two patterns, so a periodic
/// output of any even width tiles cleanly.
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

fn resumable_result(snapshot: &BitmapSnapshot) -> Result<BitmapInferenceCommit, String> {
    let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), semio_framework_job::Generation(1), snapshot.seed);
    let mut job = BitmapInferenceJob::new(operation, BitmapInferenceRequest { snapshot: Some(snapshot.clone()), checkpoint: None })?;
    let mut driver = semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::new(operation.operation, operation.generation);
    let bytes = driver.completed_output(&mut job, 64, 2_000_000)?;
    let text = std::str::from_utf8(&bytes).map_err(|error| error.to_string())?;
    crate::standards::v1::subsets::any::io::text::snapshot::bitmap_json_decode::<BitmapInferenceCommit>(text).map_err(|error| error.to_string())
}

#[test]
fn the_roster_identity_is_the_wfc_owned_solve_route() {
    let metadata = bitmap_inference_metadata();
    assert_eq!(metadata.owner, "wfc");
    assert_eq!(metadata.artifact_kind, crate::WFC_BITMAP_DOCUMENT_SCHEMA);
    assert_eq!(metadata.inference_schema, BITMAP_INFERENCE_TOOL_ID);
    assert_eq!(BITMAP_INFERENCE_TOOL_ID, "s.wfc.bitmap.solve");
    assert_eq!(BITMAP_INFERENCE_JOB_KIND, "semio.infer");
    assert_eq!(BITMAP_INFERENCE_PAYLOAD_SCHEMA, "s.wfc.bitmap.inference.request.v1");
}

#[test]
fn the_descriptor_carries_five_real_leaves() {
    let descriptor = bitmap_artifact_inference_descriptor();
    assert_eq!(descriptor.id, BITMAP_INFERENCE_TOOL_ID);
    for leaf in [descriptor.inference.rust, descriptor.inference.typescript, descriptor.inference.graphql, descriptor.inference.json_schema, descriptor.inference.proto] {
        assert!(!leaf.trim().is_empty());
    }
}

#[test]
fn the_symmetry_count_selects_a_prefix_of_d4() {
    assert_eq!(symmetry_group(1).elements().len(), 1);
    assert_eq!(symmetry_group(4).elements().len(), 4);
    assert_eq!(symmetry_group(8).elements().len(), 8);
    assert_eq!(symmetry_group(99).elements().len(), 8, "the count is clamped, never a panic");
    assert_eq!(symmetry_group(3).elements()[0], semio_s_plugin_wfc_engine::symmetry::Transform2d::Identity, "the identity is always in the group");
    assert_eq!(symmetry_group(2).elements()[1], semio_s_plugin_wfc_engine::symmetry::Transform2d::FlipH, "count 2 is a MIRROR, not a quarter turn");
    let full: std::collections::HashSet<_> = symmetry_group(8).elements().into_iter().collect();
    assert_eq!(full.len(), 8, "count 8 is the whole dihedral group, with no repeats");
}

#[test]
fn the_solve_is_deterministic_for_a_seed() {
    let snapshot = stripes();
    let first = solve_with_clock(&snapshot, semio_framework_job::logical_now_us).expect("the stripe sample solves");
    let second = solve_with_clock(&snapshot, semio_framework_job::logical_now_us).expect("the stripe sample solves again");
    assert_eq!(first, second, "the same seed and the same spec give the same bitmap");
    assert!(!first.contradiction);
    let pixels = first.pixels.clone();
    assert_eq!(pixels.len(), 24, "one palette index per output cell");
    assert!(pixels.iter().all(|index| *index < 2), "every index names a real palette entry");
    assert_eq!(first.entropy.len(), 24, "one entropy value per output cell");
}

#[test]
fn a_different_seed_is_free_to_answer_differently_but_stays_valid() {
    let mut other = stripes();
    other.seed = 4_242;
    let solved = solve_with_clock(&other, semio_framework_job::logical_now_us).expect("the stripe sample solves under another seed");
    assert!(!solved.contradiction);
    assert_eq!(solved.pixels.clone().len(), 24);
}

/// 🩺 The sample `0 1 0` learned as 2 × 2 windows over a periodic input yields three patterns
/// whose only horizontal rule is "a pattern's right column must be the next one's left column".
/// Colour 1 is the anchor of exactly ONE pattern, whose right column is `1`, and no pattern's
/// left column is `1` except that same one — which its own rule forbids following itself. Pinning
/// two ADJACENT output cells to colour 1 therefore asks for an adjacency the sample never
/// contains, and no assignment exists.
#[test]
fn a_sample_that_cannot_tile_the_output_reports_a_contradiction() {
    let snapshot = BitmapSnapshot {
        seed: 5,
        input: BitmapInput { width: 3, height: 1, palette: vec![BitmapColor::opaque(0, 0, 0), BitmapColor::opaque(255, 255, 255)], pixels: ([0, 1, 0]).to_vec() },
        output: BitmapOutputSpec { width: 3, height: 1, periodic: false },
        model: BitmapOverlappingModel { pattern_size: 2, symmetry: 1, periodic_input: true, ground: None },
        pinned: vec![BitmapPinnedPixel { x: 0, y: 0, color: 1 }, BitmapPinnedPixel { x: 1, y: 0, color: 1 }],
        ..BitmapSnapshot::default()
    };
    let solved = solve_with_clock(&snapshot, semio_framework_job::logical_now_us).expect("the job completes even when the spec is unsatisfiable");
    assert!(solved.contradiction, "a spec with no consistent assignment is a verdict, never a wrong bitmap");
    assert!(solved.pixels.is_empty(), "a contradiction carries no output pixels");
    assert_eq!(solved.entropy.len(), 3, "the entropy map still describes the output it could not fill");
    let streamed = resumable_result(&snapshot).expect("resumable unsatisfiable answer completes");
    assert_eq!(streamed, solved);
}

/// 🎛️ The solver settings of the snapshot reach the engine job: a spec solved under every heuristic and restart schedule still yields a bitmap for the same seed, an unlimited budget is the default behaviour, and a contradictory spec under any limits ends either as the contradiction verdict or as a typed engine failure code — never as a wrong bitmap.
#[test]
fn the_snapshot_solver_settings_reach_the_engine_job() {
    use crate::schema::snapshot::{BitmapRestart, BitmapSolver};
    let base = stripes();
    let baseline = solve_with_clock(&base, semio_framework_job::logical_now_us).expect("the default solver completes");
    assert!(!baseline.contradiction);
    let explicit_default = BitmapSnapshot { solver: BitmapSolver { heuristic: crate::schema::snapshot::BitmapHeuristic::WeightedEntropy, max_backtracks: None, restart: BitmapRestart { kind: crate::schema::snapshot::BitmapRestartKind::Never, base: None, factor: None }, max_attempts: 1 }, ..base.clone() };
    assert_eq!(solve_with_clock(&explicit_default, semio_framework_job::logical_now_us).expect("explicit default completes"), baseline, "the default solver is the engine default");
    for heuristic in crate::schema::snapshot::BitmapHeuristic::ALL {
        for restart in [BitmapRestart { kind: crate::schema::snapshot::BitmapRestartKind::Never, base: None, factor: None }, BitmapRestart { kind: crate::schema::snapshot::BitmapRestartKind::Fixed, base: Some(50), factor: None }, BitmapRestart { kind: crate::schema::snapshot::BitmapRestartKind::Geometric, base: Some(10), factor: Some(2.0) }, BitmapRestart { kind: crate::schema::snapshot::BitmapRestartKind::Luby, base: Some(10), factor: None }] {
            let snapshot = BitmapSnapshot { solver: BitmapSolver { heuristic, max_backtracks: Some(1_000_000), restart: restart.clone(), max_attempts: 3 }, ..base.clone() };
            let solved = solve_with_clock(&snapshot, semio_framework_job::logical_now_us).unwrap_or_else(|failure| panic!("{heuristic:?} {restart:?} must complete: {failure:?}"));
            assert!(!solved.contradiction && solved.pixels.len() == 24, "{heuristic:?} {restart:?}");
            assert_eq!(resumable_result(&snapshot).expect("resumable run completes"), solved, "{heuristic:?} {restart:?} is deterministic across the resumable path");
        }
    }
    let contradictory = BitmapSnapshot {
        seed: 5,
        input: BitmapInput { width: 3, height: 1, palette: vec![BitmapColor::opaque(0, 0, 0), BitmapColor::opaque(255, 255, 255)], pixels: ([0, 1, 0]).to_vec() },
        output: BitmapOutputSpec { width: 3, height: 1, periodic: false },
        model: BitmapOverlappingModel { pattern_size: 2, symmetry: 1, periodic_input: true, ground: None },
        pinned: vec![BitmapPinnedPixel { x: 0, y: 0, color: 1 }, BitmapPinnedPixel { x: 1, y: 0, color: 1 }],
        solver: BitmapSolver { max_backtracks: Some(0), restart: BitmapRestart { kind: crate::schema::snapshot::BitmapRestartKind::Fixed, base: Some(1), factor: None }, max_attempts: 4, ..BitmapSolver::default() },
        ..BitmapSnapshot::default()
    };
    match solve_with_clock(&contradictory, semio_framework_job::logical_now_us) {
        Ok(commit) => assert!(commit.contradiction && commit.pixels.is_empty()),
        Err(failure) => {
            let text = format!("{failure:?}");
            assert!(["wfc-unsatisfiable", "wfc-backtrack-budget-exhausted", "wfc-attempts-exhausted"].iter().any(|code| text.contains(code)), "{text}");
        }
    }
}

/// 🩺 With `N = 2` over a non-periodic `0 1 2`, only `0` and `1` are ever a window's top-left
/// cell, so colour `2` is not expressible as a pin at all. Silently ignoring the pin would hand
/// back a bitmap that quietly disobeys the document.
#[test]
fn a_pin_on_a_colour_no_pattern_anchors_is_refused_rather_than_dropped() {
    let snapshot = BitmapSnapshot {
        seed: 5,
        input: BitmapInput {
            width: 3,
            height: 2,
            palette: vec![BitmapColor::opaque(0, 0, 0), BitmapColor::opaque(120, 120, 120), BitmapColor::opaque(255, 255, 255)],
            pixels: ([0, 1, 2, 0, 1, 2]).to_vec(),
        },
        output: BitmapOutputSpec { width: 2, height: 2, periodic: false },
        model: BitmapOverlappingModel { pattern_size: 2, symmetry: 1, periodic_input: false, ground: None },
        pinned: vec![BitmapPinnedPixel { x: 0, y: 0, color: 2 }],
        ..BitmapSnapshot::default()
    };
    let refusal = solve_with_clock(&snapshot, semio_framework_job::logical_now_us).unwrap_err();
    assert!(refusal.terminal_is_empty(), "ordinary pin refusal returns all native custody");
    assert_eq!(refusal.message(), "wfc.bitmap.inference.unreachable-pin");
}

#[test]
fn an_oversized_output_is_refused_at_admission() {
    let mut snapshot = stripes();
    snapshot.output = BitmapOutputSpec { width: 512, height: 512, periodic: false };
    assert!(solve_with_clock(&snapshot, semio_framework_job::logical_now_us).is_err(), "an output past the admission ceiling is refused rather than attempted");
}

#[test]
fn a_single_observed_pattern_publishes_positive_zero_entropy() {
    let mut sample = stripes();
    sample.input.pixels.fill(0);
    sample.output.width = 1;
    sample.output.height = 1;
    let solved = solve_with_clock(&sample, semio_framework_job::logical_now_us).expect("one pattern solves");
    assert_eq!(solved.entropy.len(), 1);
    assert_eq!(solved.entropy[0].to_bits(), 0);
    assert_eq!(pattern_universe_entropy(&sample).to_bits(), 0);
}

/// 🧹️ Cancellation returns the admitted problem, extracted model and solver backing through paid close.
#[test]
fn bitmap_worker_cancellation_accounts_for_owned_solver_storage() {
    use semio_s_plugin_wfc_engine_oracle::step_context::{observe_retirement_allocations,TestJobDriver};
    for checkpoint in [None,Some(vec![0;64])] {
        let snapshot=stripes();
        let operation=semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(),semio_framework_job::RevisionId(0),semio_framework_job::Generation(1),snapshot.seed);
        let mut job=BitmapInferenceJob::from_admitted_snapshot(operation,snapshot,checkpoint);
        let mut driver=TestJobDriver::new(operation.operation,operation.generation);
        for _ in 0..12 {
            driver.step(&mut job,1,|outcome|{
                assert!(!matches!(outcome,Some(semio_framework_job::JobOutcomeBorrow::Complete{..})));
            });
        }
        driver.cancel(&mut job,1);
        let mut released=0;
        driver.close_with(&mut job,|job,cx|{
            let (result,physical)=observe_retirement_allocations(||job.close_step(cx));
            let step=result?;
            let progress=step.progress();
            assert_eq!(physical,(progress.retained_capacity_bytes,progress.released_bytes));
            released+=progress.released_bytes;
            Ok(step)
        });
        assert!(job.terminal_is_empty());
        assert!(released>0);
        let (_,physical)=observe_retirement_allocations(||drop(job));
        assert_eq!(physical,(0,0));
    }
}

#[test]
fn the_prior_entropy_is_zero_for_a_pinned_cell_and_positive_elsewhere() {
    let mut snapshot = stripes();
    snapshot.pinned = vec![BitmapPinnedPixel { x: 0, y: 0, color: 0 }];
    let universe = pattern_universe_entropy(&snapshot);
    assert!(universe > 0.0, "a two-pattern universe has real entropy");
    assert_eq!(<BitmapEntropy as store::InferredField<BitmapSnapshot>>::compute(&snapshot, &"0".to_string(), &[]), 0.0);
    assert_eq!(<BitmapEntropy as store::InferredField<BitmapSnapshot>>::compute(&snapshot, &"5".to_string(), &[]), universe);
    assert_eq!(<BitmapEntropy as store::InferredField<BitmapSnapshot>>::plan(&snapshot).len(), 24);
}

#[test]
fn the_resumable_job_commits_pixels_for_a_tileable_sample() {
    let snapshot = stripes();
    let solved = resumable_result(&snapshot).expect("resumable stripe sample completes");
    assert_eq!(solved.pixels.len(), 24);
    assert!(!solved.contradiction);
    assert_eq!(solved.entropy.len(), 24);
}

//#region 🧩️LocalSimilarity
/// 🧩️ The SYMMETRY-EXPANDED window set the extractor learns from this document's own input — the
/// exact enumeration `extract_2d` performs: every window position (wrapped when `periodicInput`,
/// otherwise only fully in-bounds), each expanded under the same `symmetry_group(n)` transforms.
fn expanded_input_windows(snapshot: &BitmapSnapshot) -> std::collections::HashSet<Vec<u8>> {
    let indices = snapshot.input.indices().expect("the sample decodes");
    let (width, height) = (snapshot.input.width as usize, snapshot.input.height as usize);
    let window = snapshot.model.pattern_size as usize;
    let periodic = snapshot.model.periodic_input;
    let (x_positions, y_positions) = if periodic { (width, height) } else { (width.saturating_sub(window - 1), height.saturating_sub(window - 1)) };
    let transforms = symmetry_group(snapshot.model.symmetry).elements();
    let mut expanded = std::collections::HashSet::new();
    for origin_y in 0..y_positions {
        for origin_x in 0..x_positions {
            let mut base = Vec::with_capacity(window * window);
            for row in 0..window {
                for column in 0..window {
                    let x = if periodic { (origin_x + column) % width } else { origin_x + column };
                    let y = if periodic { (origin_y + row) % height } else { origin_y + row };
                    base.push(semio_s_plugin_wfc_engine::ids::TileId(u32::from(indices[y * width + x])));
                }
            }
            for transform in &transforms {
                let (_, _, tiles) = transform.apply_window(window, window, &base);
                expanded.insert(tiles.into_iter().map(|tile| tile.get() as u8).collect::<Vec<u8>>());
            }
        }
    }
    expanded
}

/// 🧩️ Every window of the SOLVED output, with wrap-around when the output is periodic and only the
/// fully in-bounds positions when it is not — the positions the four-neighbour stencil actually
/// constrained.
fn output_windows(snapshot: &BitmapSnapshot, pixels: &[u8]) -> Vec<((usize, usize), Vec<u8>)> {
    let (width, height) = (snapshot.output.width as usize, snapshot.output.height as usize);
    let window = snapshot.model.pattern_size as usize;
    let periodic = snapshot.output.periodic;
    let (x_positions, y_positions) = if periodic { (width, height) } else { (width.saturating_sub(window - 1), height.saturating_sub(window - 1)) };
    let mut windows = Vec::new();
    for origin_y in 0..y_positions {
        for origin_x in 0..x_positions {
            let mut cells = Vec::with_capacity(window * window);
            for row in 0..window {
                for column in 0..window {
                    let x = if periodic { (origin_x + column) % width } else { origin_x + column };
                    let y = if periodic { (origin_y + row) % height } else { origin_y + row };
                    cells.push(pixels[y * width + x]);
                }
            }
            windows.push(((origin_x, origin_y), cells));
        }
    }
    windows
}

/// 🖼️ THE DEFINING PROPERTY OF THIS ARTIFACT, asserted through its OWN pipeline: a solved output
/// "looks locally similar to the input" means every `N × N` window of the output is a window the
/// input actually contains, under the same symmetry expansion the extractor applied. Driven through
/// `BitmapSnapshot` → `s.wfc.bitmap.solve`, so the base64 carrier, the palette, the ground row and
/// the pin anchoring are all in the path — the engine's own generic test exercises none of those and
/// only ever runs `SymmetryGroup2d::None`.
#[test]
fn every_output_window_of_a_solved_example_occurs_in_the_symmetry_expanded_input() {
    for (label, snapshot) in [("rooms-16", crate::examples::rooms_16::snapshot()), ("flowers-24", crate::examples::flowers_24::snapshot())] {
        assert!(snapshot.model.symmetry > 1, "{label}: this law is only worth asserting with a real symmetry expansion");
        let commit = solve_with_clock(&snapshot, semio_framework_job::logical_now_us).unwrap_or_else(|error| panic!("{label}: the job completes: {error}"));
        assert!(!commit.contradiction, "{label}: a bundled example must tile its own declared output");
        let pixels = commit.pixels.clone();
        assert_eq!(pixels.len(), (snapshot.output.width as usize) * (snapshot.output.height as usize), "{label}");
        let allowed = expanded_input_windows(&snapshot);
        assert!(!allowed.is_empty(), "{label}: an empty pattern universe proves nothing");
        let windows = output_windows(&snapshot, &pixels);
        assert!(!windows.is_empty(), "{label}: the output is smaller than one pattern window");
        for ((x, y), cells) in windows {
            assert!(allowed.contains(&cells), "{label}: the output window at ({x}, {y}) does not occur in the symmetry-expanded input");
        }
    }
}

/// 🎲 The same law, re-checked on a second seed, so a pass cannot be an accident of one sampler
/// trajectory — and the two seeds must really produce different bitmaps, or the check is vacuous.
#[test]
fn local_similarity_holds_under_a_different_seed_and_a_non_periodic_output() {
    let mut snapshot = crate::examples::flowers_24::snapshot();
    assert!(!snapshot.output.periodic, "this case exists to cover the non-periodic boundary");
    let first = solve_with_clock(&snapshot, semio_framework_job::logical_now_us).expect("the flowers sample solves");
    snapshot.seed = 20_260_918;
    let second = solve_with_clock(&snapshot, semio_framework_job::logical_now_us).expect("the flowers sample solves under another seed");
    assert!(!second.contradiction);
    let allowed = expanded_input_windows(&snapshot);
    let pixels = second.pixels.clone();
    for ((x, y), cells) in output_windows(&snapshot, &pixels) {
        assert!(allowed.contains(&cells), "the reseeded output window at ({x}, {y}) does not occur in the symmetry-expanded input");
    }
    assert_ne!(first.pixels, second.pixels, "two seeds that agree byte for byte would make the law vacuous");
}
//#endregion 🧩️LocalSimilarity


#[test]
fn an_oversized_checkpoint_request_is_refused_at_admission() {
    let snapshot = stripes();
    let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), semio_framework_job::Generation(0), snapshot.seed);
    let checkpoint = vec![0u8; semio_s_plugin_wfc_engine::job::MAX_CHECKPOINT_BYTES.saturating_add(1)];
    let rejected = BitmapInferenceJob::new(operation, BitmapInferenceRequest { snapshot: Some(snapshot), checkpoint: Some(checkpoint) });
    assert!(rejected.is_err(), "a checkpoint past the engine ceiling is an admission refusal");
}

#[test]
fn a_within_budget_checkpoint_request_is_admitted_on_the_inference_job() {
    let snapshot = stripes();
    let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), semio_framework_job::Generation(0), snapshot.seed);
    let admitted = BitmapInferenceJob::new(operation, BitmapInferenceRequest { snapshot: Some(snapshot), checkpoint: Some(vec![0u8; 16]) });
    assert!(admitted.is_ok(), "a within-budget checkpoint request is a real inference input");
    let mut job = admitted.expect("admitted");
    let mut driver = semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::new(operation.operation, operation.generation);
    driver.close(&mut job);
}

//#region 📜️PublishedContract
/// 📜️ The published contract binds the artifact's head pack beside the request body.
#[test]
fn the_published_contract_binds_the_artifact_pack_beside_the_request() {
    let contract = bitmap_inference_metadata().payload.expect("the bitmap solve publishes a payload contract");
    assert_eq!(contract.payload_schema_id, BITMAP_INFERENCE_PAYLOAD_SCHEMA);
    assert_eq!(contract.progress_unit, "cells");
    assert!(!contract.input_schema.contains("\"document\""), "the artifact does not travel inside the request body");
    assert_eq!(contract.output_schema, fixture_text!("../../../../../../💡️inferences/🔣️.json"), "the result schema is the facet leaf, carried verbatim");
    let binding = contract.artifact_binding.expect("this solve runs ON an artifact");
    assert_eq!(binding.encoding, semio_framework::INFERENCE_ARTIFACT_PACK_MEMBER);
    assert!(binding.required, "a bitmap solve cannot be stated by hand, so the binding is required");
}

/// 🚧️ A headless request without a snapshot is refused by name.
#[test]
fn a_request_without_a_snapshot_is_refused_by_name() {
    let error = BitmapInferenceRequest { snapshot: None, checkpoint: None }.resolve_snapshot().expect_err("no snapshot is stated");
    assert!(error.contains("inference-no-snapshot"), "{error}");
}

/// 📸️ A stated snapshot is carried through untouched.
#[test]
fn a_stated_snapshot_is_resolved_unchanged() {
    let snapshot = stripes();
    let resolved = BitmapInferenceRequest { snapshot: Some(snapshot.clone()), checkpoint: None }.resolve_snapshot().expect("a stated snapshot resolves");
    assert_eq!(resolved.seed, snapshot.seed);
    assert_eq!(resolved.output.width, snapshot.output.width);
}
//#endregion 📜️PublishedContract

/// 🌱️ A ground colour no pattern anchors is refused by name on BOTH the headless and the resumable route, never silently ignored.
#[test]
fn a_ground_on_a_colour_no_pattern_anchors_is_refused_rather_than_ignored() {
    let snapshot = BitmapSnapshot {
        seed: 5,
        input: BitmapInput { width: 3, height: 2, palette: vec![BitmapColor::opaque(0, 0, 0), BitmapColor::opaque(120, 120, 120), BitmapColor::opaque(255, 255, 255)], pixels: ([0, 1, 2, 0, 1, 2]).to_vec() },
        output: BitmapOutputSpec { width: 2, height: 2, periodic: false },
        model: BitmapOverlappingModel { pattern_size: 2, symmetry: 1, periodic_input: false, ground: Some(2) },
        pinned: Vec::new(),
        ..BitmapSnapshot::default()
    };
    let refusal = solve_with_clock(&snapshot, semio_framework_job::logical_now_us).unwrap_err();
    assert_eq!(refusal.message(), "wfc.bitmap.inference.unreachable-ground");
    assert_eq!(resumable_result(&snapshot).unwrap_err(), "wfc.bitmap.inference.unreachable-ground");
    assert_eq!(crate::standards::v1::subsets::any::schema::inferences::compile_bitmap_collapse(&snapshot).err().as_deref(), Some("wfc.bitmap.inference.unreachable-ground"));
    let mut anchored = snapshot;
    anchored.model.ground = Some(0);
    assert!(solve_with_clock(&anchored, semio_framework_job::logical_now_us).is_ok());
}

/// ⏭️ The identity of a later request: an operation, revision and generation of its own.
fn later_run(seed: u64) -> semio_framework_job::Operation {
    semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(1), semio_framework_job::Generation(2), seed)
}

/// 💾️ The first checkpoint a solve of this snapshot publishes, scoped to the named output cells.
fn first_checkpoint(snapshot: &BitmapSnapshot, operation: semio_framework_job::Operation, scope: Option<Vec<u32>>) -> Vec<u8> {
    let parts = crate::standards::v1::subsets::any::schema::inferences::compile_bitmap_collapse(snapshot).expect("learnable sample");
    let scope = scope.map(|cells| cells.into_iter().map(|cell| semio_s_plugin_wfc_engine::ids::NodeId::from_index(cell as usize)).collect());
    let mut job = semio_s_plugin_wfc_engine::job::WfcJob::new(operation, parts.model, parts.topology, snapshot.solver.job_config(), parts.domains, Vec::new()).with_scope(scope);
    let mut driver = semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::new(operation.operation, operation.generation);
    let bytes = (0..1_000_000)
        .find_map(|_| {
            driver.step(&mut job, 64, |outcome| match outcome {
                Some(semio_framework_job::JobOutcomeBorrow::CheckpointReady { state, .. }) => Some((0..state.page_count()).flat_map(|index| state.page(index).expect("checkpoint page").iter().copied()).collect::<Vec<u8>>()),
                _ => None,
            })
        })
        .expect("a checkpoint");
    driver.close(&mut job);
    bytes
}

#[test]
fn a_checkpoint_of_another_selection_or_other_pins_is_refused_and_the_solve_starts_fresh() {
    use semio_s_plugin_wfc_engine::job::WfcRestoreRefusal;
    let snapshot = stripes();
    let mut pinned = stripes();
    pinned.pinned = vec![BitmapPinnedPixel { x: 0, y: 0, color: 1 }];
    for (target, scope, expected) in [(&snapshot, Some(vec![0, 1]), Some(WfcRestoreRefusal::Scope)), (&pinned, None, None)] {
        let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), semio_framework_job::Generation(1), snapshot.seed);
        let checkpoint = first_checkpoint(&snapshot, operation, scope);
        let operation = later_run(snapshot.seed);
        let mut job = BitmapInferenceJob::new(operation, BitmapInferenceRequest { snapshot: Some(target.clone()), checkpoint: Some(checkpoint) }).expect("admitted");
        let mut driver = semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::new(operation.operation, operation.generation);
        let bytes = driver.completed_output(&mut job, 64, 2_000_000).expect("a fresh solve completes");
        let refusal = job.checkpoint_refusal().expect("the checkpoint is refused");
        assert!(expected.is_none_or(|expected| refusal == expected), "{refusal:?}");
        assert!(checkpoint_refusal_code(refusal).starts_with("wfc.bitmap.inference.checkpoint-"));
        let text = std::str::from_utf8(&bytes).expect("utf8");
        let commit: BitmapInferenceCommit = crate::standards::v1::subsets::any::io::text::snapshot::bitmap_json_decode(text).expect("commit");
        assert_eq!(commit, resumable_result(target).expect("a solve without checkpoint"));
    }
}

//#region 🛎️Service
/// ▶️ Runs one admitted service job to its committed result.
fn admitted_result(pack: &[u8], request: semio_plugin::SeededInferenceRequest) -> BitmapInferenceCommit {
    use semio_plugin::RetainedInferenceJob;
    let operation = later_run(0);
    let mut job = <BitmapInferenceJob as RetainedInferenceJob>::admit(operation, pack, request).expect("admitted");
    let mut driver = semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::new(operation.operation, operation.generation);
    let bytes = driver.completed_output(&mut job, 64, 2_000_000).expect("the solve completes");
    crate::standards::v1::subsets::any::io::text::snapshot::bitmap_json_decode(std::str::from_utf8(&bytes).expect("utf8")).expect("commit")
}

/// 📦️ The service solves the whole bound document, with the caller's seed in place of its own, and resumes from a checkpoint.
#[test]
fn the_service_admits_the_artifact_pack_with_its_pins_restrictions_seed_and_checkpoint() {
    let mut snapshot = stripes();
    snapshot.pinned = vec![BitmapPinnedPixel { x: 0, y: 0, color: 1 }];
    snapshot.restricted = vec![crate::schema::snapshot::BitmapRestrictedPixel { x: 0, y: 1, color: 0 }];
    let pack = pack::snapshot::ArtifactPack::encode_pack(&snapshot);
    assert_eq!(admitted_result(&pack, Default::default()), resumable_result(&snapshot).expect("solves"));
    let seeded = BitmapSnapshot { seed: 99, ..snapshot.clone() };
    let request = semio_plugin::SeededInferenceRequest { seed: Some(99), checkpoint: None };
    assert_eq!(admitted_result(&pack, request.clone()), resumable_result(&seeded).expect("solves"));
    assert_eq!(admitted_result(&pack, request.clone()), admitted_result(&pack, request));
    let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), semio_framework_job::Generation(1), snapshot.seed);
    let open = stripes();
    let resumed = semio_plugin::SeededInferenceRequest { seed: None, checkpoint: Some(first_checkpoint(&open, operation, None)) };
    assert_eq!(admitted_result(&pack::snapshot::ArtifactPack::encode_pack(&open), resumed), resumable_result(&open).expect("solves"));
}

/// 👁️ A partial result names decided pixels only and ends with all of them; the counts say the same.
#[test]
fn the_service_reports_its_decided_pixels_while_it_solves() {
    use semio_plugin::RetainedInferenceJob;
    let snapshot = stripes();
    let pack = pack::snapshot::ArtifactPack::encode_pack(&snapshot);
    let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), semio_framework_job::Generation(1), 0);
    let mut job = <BitmapInferenceJob as RetainedInferenceJob>::admit(operation, &pack, Default::default()).expect("admitted");
    let total = (snapshot.output.width * snapshot.output.height) as usize;
    let partial = |job: &BitmapInferenceJob| -> serde_json::Value { serde_json::from_slice(&job.partial().expect("partial")).expect("json") };
    let bytes = |value: &serde_json::Value, member: &str| crate::standards::v1::subsets::any::io::text::snapshot::decode_base64(value[member].as_str().expect("base64")).expect("canonical");
    assert_eq!(job.cells(), (0, total));
    assert_eq!(bytes(&partial(&job), "decided"), vec![0; total]);
    let mut driver = semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::new(operation.operation, operation.generation);
    let done = (0..2_000_000).any(|_| {
        let done = driver.step(&mut job, 64, |outcome| matches!(outcome, Some(semio_framework_job::JobOutcomeBorrow::Complete { .. })));
        job.count_decided(None);
        let now = partial(&job);
        let (pixels, decided) = (bytes(&now, "pixels"), bytes(&now, "decided"));
        assert_eq!(decided.iter().filter(|flag| **flag == 1).count(), job.cells().0);
        assert!(pixels.iter().zip(&decided).all(|(pixel, flag)| *flag == 1 || *pixel == 0));
        done
    });
    assert!(done, "the solve completes");
    assert_eq!(job.cells(), (total, total));
    assert_eq!(bytes(&partial(&job), "pixels"), resumable_result(&snapshot).expect("solves").pixels);
    driver.close(&mut job);
}

/// 🚫️ A pack that is no bitmap document is refused by name.
#[test]
fn the_service_refuses_an_unreadable_pack() {
    use semio_plugin::RetainedInferenceJob;
    let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), semio_framework_job::Generation(1), 0);
    let refusal = <BitmapInferenceJob as RetainedInferenceJob>::admit(operation, &[1, 2, 3], Default::default()).err().expect("refused");
    assert!(refusal.starts_with("bitmap-document:"), "{refusal}");
}

/// 🔁️ A whole run through the service's turns passes a checkpoint and ends in a result document; a cancelled run is refused.
#[test]
fn the_service_turns_run_to_a_result_and_refuse_a_cancelled_run() {
    use semio_plugin::{InferenceJobTurn, RetainedInferenceJob};
    let snapshot = stripes();
    let pack = pack::snapshot::ArtifactPack::encode_pack(&snapshot);
    for cancelled in [false, true] {
        let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), semio_framework_job::Generation(1), 0);
        let mut job = <BitmapInferenceJob as RetainedInferenceJob>::admit(operation, &pack, Default::default()).expect("admitted");
        let mut driver = semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::new(operation.operation, operation.generation);
        if cancelled {
            driver.turn(|cx| { cx.original_cancel_token().cancel_now(); Ok(()) }).expect("cancel");
        }
        let mut checkpoints = 0;
        let end = (0..2_000_000)
            .find_map(|_| match driver.turn(|cx| job.turn(cx)).expect("turn") {
                InferenceJobTurn::Working => None,
                InferenceJobTurn::Checkpoint(bytes) => {
                    assert!(!bytes.is_empty());
                    checkpoints += 1;
                    None
                }
                InferenceJobTurn::Complete(bytes) => Some(Some(bytes)),
                InferenceJobTurn::Refused => Some(None),
            })
            .expect("the run ends");
        match end {
            Some(bytes) => {
                assert!(!cancelled && checkpoints > 0, "{checkpoints} checkpoints");
                let commit: BitmapInferenceCommit = crate::standards::v1::subsets::any::io::text::snapshot::bitmap_json_decode(std::str::from_utf8(&bytes).expect("utf8")).expect("commit");
                assert_eq!(commit, resumable_result(&snapshot).expect("solves"));
            }
            None => assert!(cancelled, "an uncancelled run must not be refused"),
        }
        driver.close(&mut job);
    }
}

/// 📏️ The partial result of the largest solvable output stays within what the host keeps.
#[test]
fn the_largest_partial_result_stays_below_512_kibibytes() {
    use semio_plugin::RetainedInferenceJob;
    let mut snapshot = stripes();
    snapshot.output.width = 256;
    snapshot.output.height = 256;
    let pack = pack::snapshot::ArtifactPack::encode_pack(&snapshot);
    let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), semio_framework_job::Generation(1), 0);
    let mut job = <BitmapInferenceJob as RetainedInferenceJob>::admit(operation, &pack, Default::default()).expect("admitted");
    let length = job.partial().expect("partial").len();
    assert!(length < 512 << 10, "{length} bytes");
    semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::new(operation.operation, operation.generation).close(&mut job);
}
//#endregion 🛎️Service

/// ⛽️ The headless budget follows the document, so the largest permitted one cannot exceed it.
#[test]
fn the_headless_budget_follows_the_document() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️budgets/🔣️.json")).expect("budget cases");
    for case in fixture["cases"].as_array().expect("cases") {
        let number = |key: &str| case[key].as_u64().expect("number");
        let mut snapshot = BitmapSnapshot::reference_scene();
        snapshot.input.width = number("inputWidth") as u32;
        snapshot.input.height = number("inputHeight") as u32;
        snapshot.model.symmetry = number("symmetry") as u32;
        snapshot.output.width = number("outputWidth") as u32;
        snapshot.output.height = number("outputHeight") as u32;
        assert_eq!(headless_budget(&snapshot), number("budget"), "{}", case["id"]);
    }
}

/// 🚫️ Every headless runner message reads as one named stop.
#[test]
fn headless_messages_read_as_named_stops() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️refusals/🔣️.json")).expect("refusal cases");
    for case in fixture["cases"].as_array().expect("cases") {
        let message = case["message"].as_str().expect("message");
        assert_eq!(Some(headless_notice(message)), case["notice"].as_str(), "{message}");
    }
}
