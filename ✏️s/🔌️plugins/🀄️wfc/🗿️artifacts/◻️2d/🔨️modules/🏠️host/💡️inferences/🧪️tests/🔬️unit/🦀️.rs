//! 🧪️ The solve inference — determinism, the contradiction verdict and the entropy map.

use crate::host::inferences::{Wfc2dInferenceJob, Wfc2dInferenceRequest};
use crate::standards::v1::subsets::any::schema::inferences::Wfc2dInferenceCommit;
use crate::schema::inferences::{solve_relations };


use crate::host::inferences::{solve_with_clock};
use crate::schema::snapshot::{Wfc2dRule, Wfc2dSnapshot};

/// 🎲 One seed, one answer: two solves of the same document agree exactly. This is what makes the
/// `DepHash` caching over the inferred fields sound.
fn resumable_result(snapshot: &Wfc2dSnapshot) -> Result<Wfc2dInferenceCommit, String> {
    let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), semio_framework_job::Generation(1), snapshot.seed);
    let mut job = Wfc2dInferenceJob::new(operation, Wfc2dInferenceRequest { snapshot: Some(snapshot.clone()), document: None, checkpoint: None })?;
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
    let job = Wfc2dInferenceJob::new(operation, Wfc2dInferenceRequest { snapshot: Some(snapshot.clone()), document: None, checkpoint }).expect("the job builds");
    (job, semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::new(operation.operation, operation.generation))
}

fn operation_of(snapshot: &Wfc2dSnapshot) -> semio_framework_job::Operation {
    semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), semio_framework_job::Generation(1), snapshot.seed)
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
fn a_resumed_run_with_the_same_operation_commits_what_an_uninterrupted_one_does() {
    let document = stated(&search_ends()["resume"]["document"]);
    let operation = operation_of(&document);
    let checkpoint = checkpoint_of(operation, &document, None);
    let (mut resumed, mut driver) = admitted(operation, &document, Some(checkpoint));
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
    let (mut resumed, mut driver) = admitted(operation, &document, Some(checkpoint));
    let fault = fault_of(&mut resumed, &mut driver);
    driver.close(&mut resumed);
    assert_eq!(fault.as_deref(), resume["refusal"].as_str());
}
