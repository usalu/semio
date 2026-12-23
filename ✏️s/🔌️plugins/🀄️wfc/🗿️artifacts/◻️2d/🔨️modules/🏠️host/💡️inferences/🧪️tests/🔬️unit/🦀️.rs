//! 🧪️ The solve inference — determinism, the contradiction verdict and the entropy map.

use crate::host::inferences::{Wfc2dInferenceJob, Wfc2dInferenceRequest, WFC_2D_PARTIAL_MAXIMUM_TEXT_BYTES};
use crate::standards::v1::subsets::any::schema::inferences::Wfc2dInferenceCommit;
use crate::schema::inferences::{solve_relations };


use crate::host::inferences::{solve_with_clock};
use crate::schema::snapshot::{Wfc2dRule, Wfc2dSnapshot};

/// 🎲 One seed, one answer: two solves of the same document agree exactly. This is what makes the
/// `DepHash` caching over the inferred fields sound.
fn resumable_result(snapshot: &Wfc2dSnapshot) -> Result<Wfc2dInferenceCommit, String> {
    let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), semio_framework_job::Generation(1), snapshot.seed);
    let mut job = Wfc2dInferenceJob::new(operation, Wfc2dInferenceRequest { snapshot: Some(snapshot.clone()), checkpoint: None })?;
    let mut driver = semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::new(operation.operation, operation.generation);
    let bytes = driver.completed_output(&mut job, 64, 2_000_000)?;
    let text = std::str::from_utf8(&bytes).map_err(|error| error.to_string())?;
    crate::standards::v1::subsets::any::io::text::inferences::decode_inference_value::<Wfc2dInferenceCommit>(text).map_err(|error| error.to_string())
}

#[test]
fn a_seed_pins_the_solve() {
    let document = crate::examples::two_room_corridor::document();
    let first = solve_with_clock(&document, semio_framework_job::logical_now_us).expect("the corridor spec solves");
    let second = solve_with_clock(&document, semio_framework_job::logical_now_us).expect("the corridor spec solves again");
    assert_eq!(first, second, "the same seed produced two different solves");
    assert!(!first.contradiction);
    assert_eq!(first.assignments.len(), document.slots.len());
}

/// 🚪️ The corridor spec FORCES an alternation: both same-tile adjacencies are denied, so a path of
/// three slots must two-colour — the middle differs from both ends and the two ends agree. Which of
/// the two colourings the seed picks is the solver's business; that it alternates is the law. (An
/// earlier version of this test asserted one specific colouring and was simply wrong: a path graph
/// under "no two neighbours alike" has two valid answers, not one.)
#[test]
fn the_forced_corridor_alternates() {
    let commit = solve_with_clock(&crate::examples::two_room_corridor::document(), semio_framework_job::logical_now_us).expect("solves");
    let middle = commit.assignments.get("corridor").expect("the middle slot is assigned");
    let left = commit.assignments.get("room-a").expect("the left slot is assigned");
    let right = commit.assignments.get("room-b").expect("the right slot is assigned");
    assert_ne!(middle, left, "two neighbours may not carry the same tile");
    assert_ne!(middle, right, "two neighbours may not carry the same tile");
    assert_eq!(left, right, "both ends sit at the same distance from the middle, so they agree");
}

/// 🩺 Two adjacent slots pinned to tiles whose pairing is forbidden is UNSATISFIABLE — the honest
/// answer is the contradiction verdict, never a fault and never a half-filled assignment. The engine
/// itself reports this as a `wfc-unsatisfiable` FAULT; turning that into a verdict is the inference's
/// own job, and this is the test that pins it.
#[test]
fn two_adjacent_pins_of_a_forbidden_pair_contradict() {
    let mut document = crate::examples::two_room_corridor::document();
    document.slots[1].pinned_tile_id = Some("room".into());
    document.slots[0].pinned_tile_id = Some("room".into());
    document.edges.retain(|edge| edge.id == "edge-a-corridor");
    let commit = solve_with_clock(&document, semio_framework_job::logical_now_us).expect("an unsatisfiable spec still commits a verdict");
    assert!(commit.contradiction, "pinning room beside room must contradict rule-room-room");
    assert!(commit.assignments.is_empty(), "a contradiction assigns nothing");
    assert_eq!(commit.entropy.len(), document.slots.len(), "the entropy map still covers every slot");
}

/// 🎲 A pinned slot has zero entropy; an open one has the prior over the tile weights.
#[test]
fn the_entropy_map_zeroes_pinned_slots() {
    let commit = solve_with_clock(&crate::examples::wall_roof_facade_strip::document(), semio_framework_job::logical_now_us).expect("solves");
    assert_eq!(commit.entropy.get("bay-1-top"), Some(&0.0));
    assert!(commit.entropy.get("bay-0-top").is_some_and(|entropy| *entropy > 0.0));
}

/// 🔗 A rule scoped to one relation only constrains that relation's edges.
#[test]
fn a_relation_scoped_rule_binds_only_its_own_class() {
    let document = crate::examples::wall_roof_facade_strip::document();
    assert_eq!(solve_relations(&document), vec!["above".to_string(), "beside".to_string()]);
    let commit = solve_with_clock(&document, semio_framework_job::logical_now_us).expect("the facade spec solves");
    assert!(!commit.contradiction);
    assert_eq!(commit.assignments.get("bay-1-top").map(String::as_str), Some("roof"));
    assert_eq!(commit.assignments.get("bay-0-top").map(String::as_str), Some("wall"), "roof beside roof is denied on the `beside` relation");
}

/// ⬡️ The non-rectangular ring solves, which is the whole reason this artifact is not `grid2d`.
#[test]
fn the_hex_ring_solves() {
    let commit = solve_with_clock(&crate::examples::hex_ring::document(), semio_framework_job::logical_now_us).expect("the ring solves");
    assert!(!commit.contradiction);
    assert_eq!(commit.assignments.len(), 6);
}

/// 💡️ The `InferredField` façades agree with the job they both drive.
#[test]
fn resumable_job_and_headless_batch_publish_the_same_answer() {
    let document = crate::examples::two_room_corridor::document();
    let stepped = resumable_result(&document).expect("resumable corridor completes");
    let batch = solve_with_clock(&document, semio_framework_job::logical_now_us).expect("headless corridor completes");
    assert_eq!(stepped, batch);
    assert!(!stepped.contradiction);
}

/// 🕳️ A document with no slots is trivially satisfiable and commits an empty assignment.
#[test]
fn an_empty_document_commits_nothing() {
    let commit = solve_with_clock(&Wfc2dSnapshot::default(), semio_framework_job::logical_now_us).expect("an empty spec still commits");
    assert!(commit.assignments.is_empty());
    assert!(!commit.contradiction);
}

/// ⛔️ A deny always beats an allow of the same pair, whichever order the rules are authored in: the
/// alternation the `room`/`room` deny forces survives a later `room`/`room` allow.
#[test]
fn a_deny_beats_an_allow_of_the_same_pair() {
    let mut document = crate::examples::two_room_corridor::document();
    document.rules.push(Wfc2dRule { id: "zz-rule-room-room-allow".into(), tile_a_id: "room".into(), tile_b_id: "room".into(), relation: None, allowed: true });
    let commit = solve_with_clock(&document, semio_framework_job::logical_now_us).expect("solves");
    assert_ne!(commit.assignments.get("corridor"), commit.assignments.get("room-a"), "the deny still forbids two like neighbours");
    assert_ne!(commit.assignments.get("corridor"), commit.assignments.get("room-b"), "the deny still forbids two like neighbours");
}

/// ⚙️ The one mapping turns every solver field into its engine counterpart and refuses non-canonical settings.
#[test]
fn the_solver_settings_map_onto_the_engine_job_config() {
    use crate::host::inferences::solver_job_config;
    use crate::schema::snapshot::{Wfc2dHeuristic, Wfc2dRestart, Wfc2dRestartKind, Wfc2dSolver};
    use semio_s_plugin_wfc_engine::job::{ObserveHeuristic, RestartSchedule, WfcJobConfig};
    assert_eq!(solver_job_config(&Wfc2dSolver::default()).expect("the default maps"), WfcJobConfig::default());
    let tuned = Wfc2dSolver { heuristic: Wfc2dHeuristic::Mrv, max_backtracks: Some(12), restart: Wfc2dRestart { kind: Wfc2dRestartKind::Geometric, base: Some(3), factor: Some(1.5) }, max_attempts: 4 };
    let config = solver_job_config(&tuned).expect("tuned settings map");
    assert_eq!((config.heuristic, config.max_backtracks, config.max_attempts), (ObserveHeuristic::Mrv, Some(12), 4));
    assert_eq!(config.restart, RestartSchedule::Geometric { base: 3, factor: 1.5 });
    let luby = Wfc2dSolver { restart: Wfc2dRestart { kind: Wfc2dRestartKind::Luby, base: Some(8), factor: None }, ..Wfc2dSolver::default() };
    assert_eq!(solver_job_config(&luby).expect("luby maps").restart, RestartSchedule::Luby(8));
    assert!(solver_job_config(&Wfc2dSolver { max_attempts: 0, ..Wfc2dSolver::default() }).is_err());
}

/// 🧭 Every heuristic the document selects reaches the job and still solves the corridor; invalid settings fail the inference.
#[test]
fn every_heuristic_solves_the_corridor_and_invalid_settings_fail() {
    use crate::schema::snapshot::{Wfc2dHeuristic, Wfc2dSolver};
    for heuristic in [Wfc2dHeuristic::Mrv, Wfc2dHeuristic::WeightedEntropy, Wfc2dHeuristic::Scanline] {
        let mut document = crate::examples::two_room_corridor::document();
        document.solver = Wfc2dSolver { heuristic, ..Wfc2dSolver::default() };
        let commit = solve_with_clock(&document, semio_framework_job::logical_now_us).expect("the corridor solves");
        assert!(!commit.contradiction);
        assert_eq!(commit.assignments.len(), document.slots.len());
    }
    let mut broken = crate::examples::two_room_corridor::document();
    broken.solver.max_attempts = 0;
    assert!(solve_with_clock(&broken, semio_framework_job::logical_now_us).is_err());
}

/// 🚧️ The language-neutral restriction fixture: a restricted slot only ever receives an allowed tile, and the job is handed one domain per slot.
#[test]
fn a_restricted_slot_only_receives_an_allowed_tile() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🚧️restricted-solve/🔣️.json")).expect("the restricted-solve fixture is JSON");
    let base: Wfc2dSnapshot = semio_framework_pack_json::from_json_str(&fixture["snapshot"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("the fixture snapshot decodes");
    assert!(crate::inferences::slot_initial_domains(&base).is_none(), "an unrestricted document hands the engine no domains");
    for case in fixture["cases"].as_array().expect("cases") {
        let mut document = base.clone();
        for slot in &mut document.slots {
            if let Some(ids) = case["allowedTileIds"].get(&slot.id).and_then(serde_json::Value::as_array) {
                slot.allowed_tile_ids = ids.iter().filter_map(serde_json::Value::as_str).map(str::to_string).collect();
            }
        }
        assert_eq!(crate::inferences::slot_initial_domains(&document).map(|domains| domains.len()), Some(document.slots.len()));
        let commit = solve_with_clock(&document, semio_framework_job::logical_now_us).expect("a restricted spec commits a verdict");
        let assignments: std::collections::BTreeMap<String, String> = commit.assignments.iter().map(|(slot, tile)| (slot.clone(), tile.clone())).collect();
        let expected: std::collections::BTreeMap<String, String> = case["assignments"].as_object().into_iter().flatten().map(|(slot, tile)| (slot.clone(), tile.as_str().unwrap_or_default().to_string())).collect();
        assert_eq!(commit.contradiction, case["assignments"].is_null(), "{}", case["name"]);
        assert_eq!(assignments, expected, "{}", case["name"]);
    }
}

fn search_ends() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔁️search-ends.json")).expect("fixture")
}

fn stated(value: &serde_json::Value) -> Wfc2dSnapshot {
    semio_framework_pack_json::from_json_str(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture document")
}

fn admitted(operation: semio_framework_job::Operation, snapshot: &Wfc2dSnapshot, checkpoint: Option<Vec<u8>>) -> (Wfc2dInferenceJob, semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver) {
    let job = Wfc2dInferenceJob::new(operation, Wfc2dInferenceRequest { snapshot: Some(snapshot.clone()), checkpoint }).expect("the job builds");
    (job, semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::new(operation.operation, operation.generation))
}

fn operation_of(snapshot: &Wfc2dSnapshot) -> semio_framework_job::Operation {
    semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), semio_framework_job::Generation(1), snapshot.seed)
}

/// ⏭️ The identity of a later request: an operation, revision and generation of its own.
fn later_run(snapshot: &Wfc2dSnapshot) -> semio_framework_job::Operation {
    semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(1), semio_framework_job::Generation(2), snapshot.seed)
}

/// 🏁️ The fault detail a job ends with, `None` when it completes.
fn fault_of(job: &mut Wfc2dInferenceJob, driver: &mut semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver) -> Option<String> {
    use semio_framework_job::JobOutcomeBorrow;
    (0..100_000)
        .find_map(|_| {
            driver.step(job, 1, |outcome| match outcome {
                Some(JobOutcomeBorrow::Fault { detail, .. }) => Some(Some(String::from_utf8_lossy(&(0..detail.page_count()).flat_map(|index| detail.page(index).expect("page").to_vec()).collect::<Vec<u8>>()).into_owned())),
                Some(JobOutcomeBorrow::Complete { .. }) => Some(None),
                _ => None,
            })
        })
        .expect("the job ends")
}

/// 🧱️ The first checkpoint a run publishes, after narrowing it to `scope` when one is given.
fn checkpoint_of(operation: semio_framework_job::Operation, snapshot: &Wfc2dSnapshot, scope: Option<Vec<semio_s_plugin_wfc_engine::ids::NodeId>>) -> Vec<u8> {
    use semio_framework_job::JobOutcomeBorrow;
    let (mut job, mut driver) = admitted(operation, snapshot, None);
    let mut narrowed = scope.is_none();
    let checkpoint = (0..100_000).find_map(|_| {
        let checkpoint = driver.step(&mut job, 1, |outcome| match outcome {
            Some(JobOutcomeBorrow::CheckpointReady { state, .. }) => Some((0..state.page_count()).flat_map(|index| state.page(index).expect("page").to_vec()).collect::<Vec<u8>>()),
            _ => None,
        });
        narrowed = narrowed || job.narrow_for_laws(scope.clone().unwrap_or_default());
        checkpoint
    });
    driver.close(&mut job);
    checkpoint.expect("the run publishes a checkpoint")
}

#[test]
fn every_way_a_search_ends_follows_the_portable_cases() {
    for case in search_ends()["cases"].as_array().expect("cases") {
        let document = stated(&case["document"]);
        let (mut job, mut driver) = admitted(operation_of(&document), &document, None);
        let fault = fault_of(&mut job, &mut driver);
        driver.close(&mut job);
        let end = fault.unwrap_or_else(|| if solve_with_clock(&document, semio_framework_job::logical_now_us).expect("completes").contradiction { "contradiction".into() } else { "solved".into() });
        assert_eq!(end, case["end"].as_str().expect("end"), "{}", case["id"]);
    }
}

#[test]
fn a_run_resumed_by_a_later_request_commits_what_an_uninterrupted_one_does() {
    let document = stated(&search_ends()["resume"]["document"]);
    let operation = operation_of(&document);
    let checkpoint = checkpoint_of(operation, &document, None);
    let (mut resumed, mut driver) = admitted(later_run(&document), &document, Some(checkpoint));
    let bytes = driver.completed_output(&mut resumed, 64, 2_000_000).expect("the resumed run completes");
    driver.close(&mut resumed);
    let commit = crate::standards::v1::subsets::any::io::text::inferences::decode_inference_value::<Wfc2dInferenceCommit>(std::str::from_utf8(&bytes).expect("utf8")).expect("commit");
    assert_eq!(commit, resumable_result(&document).expect("uninterrupted run"));
}

#[test]
fn a_checkpoint_of_another_scope_is_refused() {
    let resume = &search_ends()["resume"];
    let document = stated(&resume["document"]);
    let operation = operation_of(&document);
    let scope = resume["foreignScope"].as_array().expect("scope").iter().map(|node| semio_s_plugin_wfc_engine::ids::NodeId::from_index(node.as_u64().expect("node") as usize)).collect();
    let checkpoint = checkpoint_of(operation, &document, Some(scope));
    let (mut resumed, mut driver) = admitted(later_run(&document), &document, Some(checkpoint));
    let fault = fault_of(&mut resumed, &mut driver);
    driver.close(&mut resumed);
    assert_eq!(fault.as_deref(), resume["refusal"].as_str());
}

fn facade_with_a_restriction() -> Wfc2dSnapshot {
    let mut document = crate::examples::wall_roof_facade_strip::document();
    let slot = document.slots.iter_mut().find(|slot| slot.id == "bay-0-top").expect("the open top slot");
    slot.allowed_tile_ids = vec!["wall".into()];
    document
}

fn served(operation: semio_framework_job::Operation, pack: &[u8], request: semio_plugin::SeededInferenceRequest) -> (Wfc2dInferenceJob, semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver) {
    let job = <Wfc2dInferenceJob as semio_plugin::RetainedInferenceJob>::admit(operation, pack, request).expect("admitted");
    (job, semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::new(operation.operation, operation.generation))
}

fn decoded(bytes: &[u8]) -> Wfc2dInferenceCommit {
    crate::standards::v1::subsets::any::io::text::inferences::decode_inference_value::<Wfc2dInferenceCommit>(std::str::from_utf8(bytes).expect("utf-8")).expect("commit shape")
}

fn result_of(operation: semio_framework_job::Operation, pack: &[u8], request: semio_plugin::SeededInferenceRequest) -> Wfc2dInferenceCommit {
    let (mut job, mut driver) = served(operation, pack, request);
    let bytes = driver.completed_output(&mut job, 64, 2_000_000).expect("the solve completes");
    driver.close(&mut job);
    decoded(&bytes)
}

#[test]
fn a_job_admitted_from_the_pack_keeps_pins_restrictions_and_the_given_seed() {
    let document = facade_with_a_restriction();
    let pack = pack::snapshot::ArtifactPack::encode_pack(&document);
    let own = result_of(operation_of(&document), &pack, semio_plugin::SeededInferenceRequest::default());
    assert_eq!(own, resumable_result(&document).expect("direct run"));
    assert_eq!(own.assignments.get("bay-1-top").map(String::as_str), Some("roof"));
    assert_eq!(own.assignments.get("bay-0-top").map(String::as_str), Some("wall"));
    let mut reseeded = document.clone();
    reseeded.seed = document.seed + 7;
    let request = || semio_plugin::SeededInferenceRequest { seed: Some(reseeded.seed), checkpoint: None };
    let first = result_of(operation_of(&reseeded), &pack, request());
    assert_eq!(first, result_of(operation_of(&reseeded), &pack, request()));
    assert_eq!(first, resumable_result(&reseeded).expect("direct run"));
}

#[test]
fn partial_results_name_only_decided_slots_and_grow_to_all_of_them() {
    use semio_plugin::RetainedInferenceJob;
    let document = facade_with_a_restriction();
    let pack = pack::snapshot::ArtifactPack::encode_pack(&document);
    let result = result_of(operation_of(&document), &pack, semio_plugin::SeededInferenceRequest::default());
    let (mut job, mut driver) = served(operation_of(&document), &pack, semio_plugin::SeededInferenceRequest::default());
    assert_eq!(job.cells(), (0, document.slots.len()));
    let mut counts = vec![0];
    for _ in 0..100_000 {
        let ended = driver.step(&mut job, 1, |outcome| matches!(outcome, Some(semio_framework_job::JobOutcomeBorrow::Complete { .. })));
        let partial = decoded(&job.partial().expect("partial"));
        assert!(partial.assignments.iter().all(|(slot, tile)| result.assignments.get(slot) == Some(tile)));
        assert_eq!(job.cells(), (partial.assignments.len(), document.slots.len()));
        counts.push(partial.assignments.len());
        if ended {
            break;
        }
    }
    driver.close(&mut job);
    assert!(counts.windows(2).all(|pair| pair[0] <= pair[1]), "{counts:?}");
    assert_eq!(counts.last(), Some(&document.slots.len()));
}

#[test]
fn a_checkpoint_resumes_through_the_service_and_an_unreadable_pack_is_refused() {
    let document = stated(&search_ends()["resume"]["document"]);
    let pack = pack::snapshot::ArtifactPack::encode_pack(&document);
    let operation = operation_of(&document);
    let request = semio_plugin::SeededInferenceRequest { seed: None, checkpoint: Some(checkpoint_of(operation, &document, None)) };
    assert_eq!(result_of(later_run(&document), &pack, request), resumable_result(&document).expect("uninterrupted run"));
    let refused = <Wfc2dInferenceJob as semio_plugin::RetainedInferenceJob>::admit(operation, b"not a pack", semio_plugin::SeededInferenceRequest::default()).err();
    assert!(refused.is_some_and(|reason| reason.starts_with("wfc2d-document:")));
}

#[test]
fn a_partial_result_counts_ids_as_json_writes_them() {
    use semio_plugin::RetainedInferenceJob;
    let mut document = crate::examples::two_room_corridor::document();
    let template = document.slots[0].clone();
    document.edges.clear();
    document.slots = (0..600)
        .map(|index| {
            let mut slot = template.clone();
            slot.id = format!("{index:04}{}", "\"".repeat(500));
            slot.x = f64::from(index);
            slot
        })
        .collect();
    let total = document.slots.len();
    assert!(document.slots.iter().map(|slot| slot.id.len() + 16).sum::<usize>() < WFC_2D_PARTIAL_MAXIMUM_TEXT_BYTES);
    let pack = pack::snapshot::ArtifactPack::encode_pack(&document);
    let (mut job, mut driver) = served(operation_of(&document), &pack, semio_plugin::SeededInferenceRequest::default());
    for _ in 0..2_000_000 {
        if job.cells().0 == total {
            break;
        }
        driver.step(&mut job, 64, |_| ());
    }
    let bytes = job.partial().expect("partial");
    let named = decoded(&bytes).assignments.len();
    assert!(named > 0 && named < total, "{named}");
    assert!(bytes.len() <= WFC_2D_PARTIAL_MAXIMUM_TEXT_BYTES + 64, "{}", bytes.len());
    driver.close(&mut job);
}

#[test]
fn the_service_turns_a_run_into_checkpoints_and_one_result_and_refuses_a_cancelled_one() {
    use semio_framework_job::InteractiveJob;
    use semio_plugin::{InferenceJobTurn, RetainedInferenceJob};
    let document = stated(&search_ends()["resume"]["document"]);
    let pack = pack::snapshot::ArtifactPack::encode_pack(&document);
    let (mut job, mut driver) = served(operation_of(&document), &pack, semio_plugin::SeededInferenceRequest::default());
    let mut checkpoints = 0;
    let bytes = (0..2_000_000)
        .find_map(|_| match driver.turn(|cx| job.turn(cx)).expect("turn") {
            InferenceJobTurn::Complete(bytes) => Some(bytes),
            InferenceJobTurn::Checkpoint(checkpoint) => {
                assert!(!checkpoint.is_empty());
                checkpoints += 1;
                None
            }
            InferenceJobTurn::Working => None,
            InferenceJobTurn::Refused => panic!("a solvable run is not refused"),
        })
        .expect("the run completes");
    driver.close(&mut job);
    assert!(checkpoints > 0);
    assert_eq!(decoded(&bytes), resumable_result(&document).expect("direct run"));
    let (mut job, mut driver) = served(operation_of(&document), &pack, semio_plugin::SeededInferenceRequest::default());
    job.begin_close();
    let refused = (0..4096).any(|_| matches!(driver.turn(|cx| job.turn(cx)).expect("turn"), InferenceJobTurn::Refused));
    driver.close(&mut job);
    assert!(refused);
}

#[test]
fn a_cancel_while_the_model_compiles_ends_the_run() {
    use semio_framework_job::InteractiveJob;
    use semio_plugin::{InferenceJobTurn, RetainedInferenceJob};
    let document = stated(&search_ends()["resume"]["document"]);
    let pack = pack::snapshot::ArtifactPack::encode_pack(&document);
    let (mut job, mut driver) = served(operation_of(&document), &pack, semio_plugin::SeededInferenceRequest::default());
    job.begin_close();
    assert!(!job.is_searching());
    let refused = (0..4096).any(|_| matches!(driver.turn(|cx| job.turn(cx)).expect("turn"), InferenceJobTurn::Refused));
    assert!(refused && !job.is_searching(), "a run closed before its model exists searches nothing");
    driver.close(&mut job);
}

/// 🏁️ A grid whose neighbouring slots must differ, so the search never backtracks and its length grows with the slots.
fn grid_workload(workload: &serde_json::Value) -> Wfc2dSnapshot {
    let (columns, rows) = (workload["columns"].as_u64().expect("columns"), workload["rows"].as_u64().expect("rows"));
    let relation = workload["relation"].as_str().expect("relation");
    let tiles: Vec<&str> = workload["tiles"].as_array().expect("tiles").iter().map(|tile| tile.as_str().expect("tile")).collect();
    let id = |column: u64, row: u64| format!("s{column}-{row}");
    let cells = (0..rows).flat_map(|row| (0..columns).map(move |column| (column, row)));
    let edge = |from: String, to: String| serde_json::json!({ "id": format!("{from}>{to}"), "fromSlotId": from, "toSlotId": to, "relation": relation });
    stated(&serde_json::json!({
        "schema": "s.wfc.wfc2d",
        "seed": 7,
        "solver": { "heuristic": "scanline", "restart": { "kind": "never" }, "maxBacktracks": 0, "maxAttempts": 1 },
        "slots": cells.clone().map(|(column, row)| serde_json::json!({ "id": id(column, row), "x": column, "y": row, "width": 1, "height": 1 })).collect::<Vec<_>>(),
        "edges": cells.flat_map(|(column, row)| [(column + 1 < columns).then(|| edge(id(column, row), id(column + 1, row))), (row + 1 < rows).then(|| edge(id(column, row), id(column, row + 1)))]).flatten().collect::<Vec<_>>(),
        "tiles": tiles.iter().map(|tile| serde_json::json!({ "id": tile, "weight": 1 })).collect::<Vec<_>>(),
        "rules": [{ "id": "unlike", "tileAId": tiles[0], "tileBId": tiles[1], "relation": relation, "allowed": true }],
    }))
}

/// ⏱️ With a grant that covers the whole solve, a crossing ends on the grant, a lossless outcome or the terminal, never on a preview, on the path whose caller reads only the verdict.
#[test]
fn a_whole_solve_grant_settles_the_solve_in_a_bounded_state_walk() {
    use semio_framework_job::JobOutcomeBorrow;
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/⏱️relay-crossing-grant-law.json")).expect("relay crossing law");
    let grant = &law["wholeSolveGrant"];
    let document = grid_workload(&law["workload"]);
    let native_started = std::time::Instant::now();
    solve_with_clock(&document, semio_framework_job::logical_now_us).expect("the workload solves natively");
    let native = native_started.elapsed();
    let operation = operation_of(&document);
    let fuel = grant["fuel"].as_u64().expect("fuel");
    let mut job = Wfc2dInferenceJob::new(operation, Wfc2dInferenceRequest { snapshot: Some(document.clone()), checkpoint: None }).expect("the job admits").with_terminal_publications();
    let mut driver = semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::with_work_stock(operation.operation, operation.generation, fuel);
    let ceiling = grant["maxCrossings"].as_u64().expect("crossings") as usize;
    let started = std::time::Instant::now();
    let mut crossings = 0usize;
    let mut stages = std::collections::BTreeMap::<String, usize>::new();
    let completed = (0..5_000_000).find_map(|_| {
        crossings += 1;
        *stages.entry(format!("{:?}", job.stage())).or_default() += 1;
        driver.step(&mut job, fuel, |outcome| match outcome {
            Some(JobOutcomeBorrow::Complete { .. }) => Some(true),
            Some(JobOutcomeBorrow::Fault { .. } | JobOutcomeBorrow::Cancelled { .. }) => Some(false),
            _ => None,
        })
    });
    let relayed = started.elapsed();
    driver.close(&mut job);
    assert_eq!(completed, Some(true));
    assert!(crossings <= ceiling, "{crossings} crossings under a whole-solve grant ({relayed:?}); the law allows {ceiling}; per stage {stages:?}");
    let ratio = relayed.as_secs_f64() / native.as_secs_f64();
    assert!(ratio <= grant["maxWallRatioToHeadlessNative"].as_f64().expect("wall ratio"), "{relayed:?} against {native:?} headless ({ratio:.2}x)");
}
