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
    let mut job = BitmapInferenceJob::new(operation, BitmapInferenceRequest { snapshot: Some(snapshot.clone()), document: None, checkpoint: None })?;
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
    let rejected = BitmapInferenceJob::new(operation, BitmapInferenceRequest { snapshot: Some(snapshot), document: None, checkpoint: Some(checkpoint) });
    assert!(rejected.is_err(), "a checkpoint past the engine ceiling is an admission refusal");
}

#[test]
fn a_within_budget_checkpoint_request_is_admitted_on_the_inference_job() {
    let snapshot = stripes();
    let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), semio_framework_job::Generation(0), snapshot.seed);
    let admitted = BitmapInferenceJob::new(operation, BitmapInferenceRequest { snapshot: Some(snapshot), document: None, checkpoint: Some(vec![0u8; 16]) });
    assert!(admitted.is_ok(), "a within-budget checkpoint request is a real inference input");
    let mut job = admitted.expect("admitted");
    let mut driver = semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::new(operation.operation, operation.generation);
    driver.close(&mut job);
}

//#region 📜️PublishedContract
/// 📜️ The contract this inference PUBLISHES is the contract its request actually decodes: the
/// binding names `document`, the request carries a `document`, and the schema id is the one the
/// factory already answered to `payload_schema_id()` and nothing published
/// (`📓️ce3-four-mcp-gates-green.md` §3.3: "no payload contract is published anywhere an agent can
/// read it").
#[test]
fn the_published_contract_binds_the_field_the_request_decodes() {
    let contract = bitmap_inference_metadata().payload.expect("the bitmap solve publishes a payload contract");
    assert_eq!(contract.payload_schema_id, BITMAP_INFERENCE_PAYLOAD_SCHEMA);
    assert_eq!(contract.progress_unit, "cells");
    assert!(contract.input_schema.contains("\"document\"") && contract.input_schema.contains("\"snapshot\""), "the request schema names both carriers");
    assert_eq!(contract.output_schema, fixture_text!("../../../../../../💡️inferences/🔣️.json"), "the result schema is the facet leaf, carried verbatim");
    let binding = contract.artifact_binding.expect("this solve runs ON an artifact");
    assert_eq!(binding.field, "document");
    assert_eq!(binding.encoding, semio_framework::INFERENCE_ARTIFACT_PACK_BASE64);
    assert!(binding.required, "a bitmap solve cannot be stated by hand, so the binding is required");

    let wire = format!("{{\"{}\":{{\"pack\":\"AAAA\",\"spr\":\"AAAA\"}}}}", binding.field);
    let request: BitmapInferenceRequest = crate::standards::v1::subsets::any::io::text::snapshot::bitmap_json_decode(&wire).expect("the field the contract names is the field the request decodes");
    assert!(request.document.is_some() && request.snapshot.is_none());
}

/// 🚧️ A request that states neither carrier is refused by NAME, and the refusal says how to fix it
/// — never a default snapshot and never a panic.
#[test]
fn a_request_with_neither_carrier_is_refused_by_name() {
    let error = BitmapInferenceRequest { snapshot: None, document: None, checkpoint: None }.resolve_snapshot().expect_err("neither carrier is present");
    assert!(error.contains("inference-no-snapshot") && error.contains("artifactId"), "{error}");
}

/// 📸️ A stated snapshot still wins and is carried through untouched — the in-shell solve path,
/// which never had an artifact binding, is unchanged by this route.
#[test]
fn a_stated_snapshot_is_resolved_unchanged() {
    let snapshot = stripes();
    let resolved = BitmapInferenceRequest { snapshot: Some(snapshot.clone()), document: None, checkpoint: None }.resolve_snapshot().expect("a stated snapshot resolves");
    assert_eq!(resolved.seed, snapshot.seed);
    assert_eq!(resolved.output.width, snapshot.output.width);
}
//#endregion 📜️PublishedContract

//#region 🌱️ArtifactBoundGenesis
/// 🌱️ The canonical pair `artifact_create` of an `s.wfc.bitmap` answers over the semio MCP
/// (captured live, G4 session 10): the artifact-bound carrier must decode to the genesis snapshot and
/// that snapshot must solve, exactly like the stated-snapshot carrier.
const GENESIS_PACK_BASE64: &str = "iVNFTQ0KGgoSAAAAd2ZjLmJpdG1hcC5wYWNrIHYxiVNQSw0KGgoBAAAAAQAAAAEAAADvZe+IAAAAAAAAAAADAxAOY+Qp1itPS9ZLyizJTSwAAClm/p8EA6wBqgPjZWBjYGRhZ2IRYGYRYGG/weTo6OgMxEDgCaHSwZSTY6Crk6MjEAe6OoLZgUB1ILFAT4hcOlgOqBdFDVSfI5RGkUO3A2ovihqoPjQ7IPbC3IFqNnb7HR0h/kD1G9gcNLfB/IHiNzQ1EH047McWfra2rCwSbCwS7EwcLMycLBxcTDwizCwMDMxqjxiPMTIC6XuMLYxMDMx6lxg9mBmY/zOCIK8IAzNQDVAaKAMAvzu7TAEDMjBj+PH28NHH/f2nXdQftkRY3Wg5UdRX+sW6Wen6vDyVf5dlHltsY2RUkGAAglXMvAyMAGOtXysAAAB6o2RgU1BLRk9PVDEBAAAAAQAAAO4AAAAAAAAAOgAAAAAAAACDAQAAAAAAAIpDqEbUaRgDDs1P6htRYTSodwW++npI2e6EP3NjDg6FAAAAAAAAAACMWMpz";
const GENESIS_SPR_BASE64: &str = "iVNQUg0KGgoBAAAAAQAAAAEAAABv3uXPAAAAAAAAAAAqAwIBAAIXcy53ZmMuYml0bWFwQDEvKiNlZGl0b3IMcy53ZmMuYml0bWFwwYNpoTMAAAAHAQIBAQABAQY4LAwQAAAACQMCAQICATEBKl5NgEISAAAACkEAAQIBAQECAQNojUfJEwAAAEIMAgEAAAAAAAAAAAAAAAAAAABoAAAAAAAAAAQAAAAAAAAAT2/GOvLREraRMQ76Y5Hc2YPnnZpw7/JgKceH3PJJ3c5CncDjSwAAAA==";

#[test]
fn the_artifact_bound_genesis_document_resolves_and_solves() {
    let document = semio_plugin::ArtifactDocumentPayload { pack: GENESIS_PACK_BASE64.to_string(), spr: GENESIS_SPR_BASE64.to_string() };
    let snapshot = BitmapInferenceRequest { snapshot: None, document: Some(document), checkpoint: None }.resolve_snapshot().expect("the genesis pair decodes");
    assert_eq!((snapshot.input.width, snapshot.input.height, snapshot.input.palette.len()), (16, 16, 3));
    assert_eq!((snapshot.output.width, snapshot.output.height, snapshot.output.periodic), (24, 24, true));
    assert_eq!((snapshot.model.pattern_size, snapshot.model.symmetry), (3, 8));
    let commit = solve_with_clock(&snapshot, semio_framework_job::logical_now_us).expect("the genesis snapshot solves");
    assert!(!commit.contradiction);
    assert_eq!(commit.pixels.clone().len(), 24 * 24);
}
//#endregion 🌱️ArtifactBoundGenesis

//#region ⏱️RelayCrossingGrant
static RELAY_CROSSING_LAW: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../../../../🧪️tests/🧫️fixtures/💡️inferences/⏱️relay-crossing-grant-law.json"));

/// 🏁 Drives the genesis inference job under the whole-solve grant exactly as the host relay does, one fixture step per crossing, and reports how many crossings it took and how long.
fn run_genesis_crossings(snapshot: &BitmapSnapshot, grant: &serde_json::Value) -> (usize, std::time::Duration) {
    use semio_framework_job::JobOutcomeBorrow;
    let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), semio_framework_job::Generation(1), snapshot.seed);
    let mut job = BitmapInferenceJob::new(operation, BitmapInferenceRequest { snapshot: Some(snapshot.clone()), document: None, checkpoint: None }).expect("the genesis job admits");
    let fuel = grant["fuel"].as_u64().expect("law fuel");
    let mut driver = semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::with_work_stock(operation.operation, operation.generation, fuel);
    let started = std::time::Instant::now();
    let mut crossings = 0usize;
    let completed = loop {
        crossings += 1;
        if crossings > 5_000_000 {
            let stall = job.stall_report();
            let work = driver.turn(|context| Ok(context.original_source_fuel_remaining())).expect("live original fixture Source");
            driver.close(&mut job);
            panic!("the genesis solve stayed in {stall} with {work} original work units remaining");
        }
        let settled = driver.step(&mut job, fuel, |outcome| match outcome {
            Some(JobOutcomeBorrow::Complete { .. }) => Some(true),
            Some(JobOutcomeBorrow::Fault { .. }) | Some(JobOutcomeBorrow::Cancelled { .. }) => Some(false),
            _ => None,
        });
        if let Some(completed) = settled { break completed; }
    };
    let elapsed = started.elapsed();
    driver.close(&mut job);
    assert!(completed, "the genesis solve failed after {crossings} crossings");
    (crossings, elapsed)
}

/// ⏱️ With a grant that covers the whole solve, the machine needs only its fixed state walk — dispatch, the pump, the commit's outcome pages and the session's retirement — never a crossing
/// per preview, and it costs no more than the law's wall ratio over the headless native driver solving the same snapshot in the same process. The crossing count is load-independent: a crossing
/// ends on the grant, a lossless outcome or the terminal, never on time.
#[test]
fn a_whole_solve_grant_settles_the_genesis_inference_in_a_bounded_state_walk() {
    let law: serde_json::Value = serde_json::from_str(*RELAY_CROSSING_LAW).expect("relay crossing law parses");
    let grant = &law["wholeSolveGrant"];
    let snapshot = BitmapInferenceRequest { snapshot: None, document: Some(semio_plugin::ArtifactDocumentPayload { pack: GENESIS_PACK_BASE64.to_string(), spr: GENESIS_SPR_BASE64.to_string() }), checkpoint: None }.resolve_snapshot().expect("the genesis pair decodes");
    let native_started = std::time::Instant::now();
    solve_with_clock(&snapshot, semio_framework_job::logical_now_us).expect("the genesis snapshot solves natively");
    let native = native_started.elapsed();
    let (crossings, relayed) = run_genesis_crossings(&snapshot, grant);
    let ceiling = grant["maxCrossings"].as_u64().expect("law crossing ceiling") as usize;
    assert!(crossings <= ceiling, "the genesis solve took {crossings} crossings under a whole-solve grant ({relayed:?}); the law allows {ceiling}");
    let ratio = relayed.as_secs_f64() / native.as_secs_f64();
    let wall_ceiling = grant["maxWallRatioToHeadlessNative"].as_f64().expect("law wall ratio");
    assert!(ratio <= wall_ceiling, "the job protocol took {relayed:?} against {native:?} for the headless native driver ({ratio:.2}x); the law allows {wall_ceiling}x");
}
//#endregion ⏱️RelayCrossingGrant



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
    driver.cancel(&mut job, 64);
    driver.close(&mut job);
    bytes
}

#[test]
fn a_checkpoint_of_another_selection_or_other_pins_is_refused_and_the_solve_starts_fresh() {
    use semio_s_plugin_wfc_engine::job::WfcRestoreRefusal;
    let snapshot = stripes();
    let mut pinned = stripes();
    pinned.pinned = vec![BitmapPinnedPixel { x: 0, y: 0, color: 1 }];
    for (source, scope, expected) in [(&snapshot, Some(vec![0, 1]), Some(WfcRestoreRefusal::Scope)), (&pinned, None, None)] {
        let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), semio_framework_job::Generation(1), snapshot.seed);
        let checkpoint = first_checkpoint(source, operation, scope);
        let mut job = BitmapInferenceJob::new(operation, BitmapInferenceRequest { snapshot: Some(snapshot.clone()), document: None, checkpoint: Some(checkpoint) }).expect("admitted");
        let mut driver = semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::new(operation.operation, operation.generation);
        let bytes = driver.completed_output(&mut job, 64, 2_000_000).expect("a fresh solve completes");
        let refusal = job.checkpoint_refusal().expect("the checkpoint is refused");
        assert!(expected.is_none_or(|expected| refusal == expected), "{refusal:?}");
        assert!(checkpoint_refusal_code(refusal).starts_with("wfc.bitmap.inference.checkpoint-"));
        let text = std::str::from_utf8(&bytes).expect("utf8");
        let commit: BitmapInferenceCommit = crate::standards::v1::subsets::any::io::text::snapshot::bitmap_json_decode(text).expect("commit");
        assert_eq!(commit, resumable_result(&snapshot).expect("a solve without checkpoint"));
    }
}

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
