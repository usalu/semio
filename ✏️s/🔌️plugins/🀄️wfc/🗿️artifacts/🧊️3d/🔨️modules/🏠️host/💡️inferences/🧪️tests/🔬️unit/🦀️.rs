//! 🧪️ The solve inference's laws: it is a pure function of the document (seed included), it reports a
//! contradiction instead of panicking or hanging, it respects a pin, and its entropy field tracks the
//! tile weight distribution.

use crate::host::inferences::{Wfc3dInferenceJob, Wfc3dInferenceRequest};
use crate::standards::v1::subsets::any::schema::inferences::Wfc3dInferenceCommit;
use std::collections::BTreeMap;
use crate::host::inferences::*;
use crate::standards::v1::subsets::any::schema::inferences::{Wfc3dEntropy, MAX_WFC3D_TILES};
use crate::schema::snapshot::{GraphRule, Slot3d, SlotEdge, Tile, Wfc3dRestart, Wfc3dRestartKind, Wfc3dSnapshot, Wfc3dSolver, WFC3D_DOCUMENT_SCHEMA};

//#region 🧸️Fixtures
fn tile(id: &str, weight: f64) -> Tile {
    Tile { id: id.into(), label: None, weight, media: crate::unit_box_media(None) }
}

fn slot(id: &str, x: f64) -> Slot3d {
    Slot3d { id: id.into(), x, y: 0.0, z: 0.0, width: 1.0, height: 1.0, depth: 1.0, pinned_tile_id: None, restricted_tile_ids: Vec::new() }
}

/// 🧸️ Two slots, one `beside` edge, two tiles, and the ONE rule that admits them next to each other —
/// a WFC instance small enough to reason about by hand: every seed must find SOME solution. The rules
/// are an ALLOW-LIST, so without that rule nothing could sit next to anything.
fn two_slot_two_tile() -> Wfc3dSnapshot {
    Wfc3dSnapshot {
        schema: WFC3D_DOCUMENT_SCHEMA.into(),
        seed: 7,
        slots: vec![slot("s1", 0.0), slot("s2", 1.0)],
        edges: vec![SlotEdge { id: "e1".into(), from_slot_id: "s1".into(), to_slot_id: "s2".into(), relation: "beside".into() }],
        tiles: vec![tile("a", 1.0), tile("b", 1.0)],
        rules: vec![GraphRule { id: "r-ab".into(), tile_a_id: "a".into(), tile_b_id: "b".into(), relation: None, allowed: true }],
        solver: Wfc3dSolver::default(),
    }
}

/// 🧸️ Six free slots and an odd three-slot cycle that only alternating tiles may border: propagation cannot refute the cycle, so every refutation needs search and backtracking.
fn thrashing(solver: Wfc3dSolver) -> Wfc3dSnapshot {
    let mut snapshot = two_slot_two_tile();
    snapshot.slots = (0..9).map(|index| slot(&format!("s{index}"), f64::from(index))).collect();
    snapshot.edges = (0..3).map(|index| SlotEdge { id: format!("e{index}"), from_slot_id: format!("s{}", 6 + index), to_slot_id: format!("s{}", 6 + (index + 1) % 3), relation: "beside".into() }).collect();
    snapshot.solver = solver;
    snapshot
}

fn failure_code(solver: Wfc3dSolver) -> String {
    solve_with_clock(&thrashing(solver), semio_framework_job::logical_now_us).expect_err("the odd cycle cannot be tiled").message().to_string()
}
//#endregion 🧸️Fixtures

fn resumable_result(snapshot: &Wfc3dSnapshot) -> Result<Wfc3dInferenceCommit, String> {
    let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), semio_framework_job::Generation(1), snapshot.seed);
    let mut job = Wfc3dInferenceJob::new(operation, Wfc3dInferenceRequest { snapshot: Some(snapshot.clone()), checkpoint: None })?;
    let mut driver = semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::new(operation.operation, operation.generation);
    let bytes = driver.completed_output(&mut job, 64, 2_000_000)?;
    let text = std::str::from_utf8(&bytes).map_err(|error| error.to_string())?;
    crate::standards::v1::subsets::any::io::text::inferences::decode_inference_value::<Wfc3dInferenceCommit>(text).map_err(|error| error.to_string())
}

#[test]
fn a_trivially_satisfiable_spec_assigns_every_slot() {
    let commit = resumable_result(&two_slot_two_tile()).expect("resumable graph completes");
    assert_eq!(commit.assignments.len(), 2, "both slots must be assigned");
}

#[test]
fn the_resumable_job_and_headless_batch_publish_the_same_assignment() {
    let snapshot = two_slot_two_tile();
    let stepped = resumable_result(&snapshot).expect("resumable graph completes");
    let batch = solve_with_clock(&snapshot, semio_framework_job::logical_now_us).expect("headless graph completes");
    assert_eq!(stepped, batch);
}

/// 🩺 One tile and one edge, with no rule admitting that tile beside itself: nothing can fill both
/// slots, and the inference must SAY so rather than panic, hang, or invent an assignment.
#[test]
fn an_unsatisfiable_spec_is_reported_as_a_contradiction_not_a_panic() {
    let mut snapshot = two_slot_two_tile();
    snapshot.tiles = vec![tile("a", 1.0)];
    snapshot.rules.clear();
    assert!(resumable_result(&snapshot).is_err(), "no commit can be published for an unsatisfiable graph");
}

/// ⛓️ A forbidding rule always beats an admitting one, whatever order they were authored in — the
/// compile-time law `ModelBuilder::deny` states and the `wall-roof-facade-strip` example leans on.
#[test]
fn a_forbidding_rule_beats_an_admitting_one() {
    let mut snapshot = two_slot_two_tile();
    snapshot.tiles = vec![tile("a", 1.0)];
    snapshot.rules = vec![GraphRule { id: "r-aa".into(), tile_a_id: "a".into(), tile_b_id: "a".into(), relation: None, allowed: true }];
    assert!(resumable_result(&snapshot).is_ok(), "the admitting rule alone must solve");
    snapshot.rules.push(GraphRule { id: "r-aa-no".into(), tile_a_id: "a".into(), tile_b_id: "a".into(), relation: None, allowed: false });
    assert!(resumable_result(&snapshot).is_err(), "the forbidding rule must win");
}

/// 🔁 The determinism law: `compute` is a pure function of the snapshot, WFC's internal randomness
/// notwithstanding, because the seed itself lives in the snapshot. Without this, `DepHash` caching
/// over the solve field would be unsound.
#[test]
fn identical_seed_and_spec_always_produce_the_same_solution() {
    let snapshot = two_slot_two_tile();
    let first = resumable_result(&snapshot).expect("first solve completes");
    let second = resumable_result(&snapshot).expect("second solve completes");
    assert_eq!(first, second);
}

#[test]
fn changing_only_the_seed_still_solves_a_satisfiable_spec() {
    let mut snapshot = two_slot_two_tile();
    snapshot.seed = 999;
    assert!(resumable_result(&snapshot).is_ok());
}

#[test]
fn a_pinned_slot_always_resolves_to_its_pinned_tile() {
    let mut snapshot = two_slot_two_tile();
    snapshot.slots[0].pinned_tile_id = Some("a".into());
    snapshot.slots[1].pinned_tile_id = Some("b".into());
    let commit = resumable_result(&snapshot).expect("pinned-and-admitted pair completes");
    assert_eq!(commit.assignments["s1"], "a");
    assert_eq!(commit.assignments["s2"], "b");
}

/// ⛓️ Relations are separate constraint channels: a rule scoped to `beside` admits the pair `beside`
/// and says nothing at all about `above`, which — under an allow-list — leaves `above` forbidden.
#[test]
fn a_relation_scoped_rule_only_constrains_its_own_relation() {
    let mut snapshot = two_slot_two_tile();
    snapshot.tiles = vec![tile("a", 1.0)];
    snapshot.rules = vec![GraphRule { id: "r-aa-beside".into(), tile_a_id: "a".into(), tile_b_id: "a".into(), relation: Some("beside".into()), allowed: true }];
    assert!(resumable_result(&snapshot).is_ok(), "the beside relation is admitted");
    snapshot.edges[0].relation = "above".into();
    assert!(resumable_result(&snapshot).is_err(), "a beside rule cannot admit another relation");
}

#[test]
fn a_restricted_slot_resolves_within_its_restriction_and_has_that_entropy() {
    let mut snapshot = two_slot_two_tile();
    assert!(crate::schema::snapshot::allowed_patterns(&snapshot).is_none());
    snapshot.slots[0].restricted_tile_ids = vec!["b".into()];
    let domains = crate::schema::snapshot::allowed_patterns(&snapshot).expect("one slot is restricted");
    assert_eq!(domains.iter().map(|domain| domain.count_ones()).collect::<Vec<_>>(), vec![1, 2]);
    let commit = resumable_result(&snapshot).expect("the restricted pair completes");
    assert_eq!(commit.assignments["s1"], "b");
    assert_eq!(commit.assignments["s2"], "a");
    let entropy = store::infer_field::<Wfc3dSnapshot, Wfc3dEntropy>(&snapshot, None);
    assert_eq!(entropy["s1"], 0.0);
    assert!((entropy["s2"] - std::f64::consts::LN_2).abs() < 1e-9);
}

#[test]
fn restrictions_no_rule_admits_are_a_contradiction() {
    let mut snapshot = two_slot_two_tile();
    for slot in &mut snapshot.slots {
        slot.restricted_tile_ids = vec!["a".into()];
    }
    assert!(resumable_result(&snapshot).is_err());
}

#[test]
fn an_empty_document_solves_trivially_with_no_assignments() {
    let commit = resumable_result(&Wfc3dSnapshot::default()).expect("empty graph completes");
    assert_eq!(commit.assignments, BTreeMap::new());
}

#[test]
fn a_pinned_slot_has_zero_entropy_and_an_open_one_does_not() {
    let mut snapshot = two_slot_two_tile();
    snapshot.slots[0].pinned_tile_id = Some("a".into());
    let entropy = store::infer_field::<Wfc3dSnapshot, Wfc3dEntropy>(&snapshot, None);
    assert_eq!(entropy["s1"], 0.0);
    assert!(entropy["s2"] > 0.0);
}

#[test]
fn uniform_weights_over_two_tiles_yield_ln2_entropy() {
    let entropy = store::infer_field::<Wfc3dSnapshot, Wfc3dEntropy>(&two_slot_two_tile(), None);
    assert!((entropy["s1"] - std::f64::consts::LN_2).abs() < 1e-9);
}

#[test]
fn skewed_weights_lower_the_entropy_below_uniform() {
    let mut snapshot = two_slot_two_tile();
    snapshot.tiles = vec![tile("a", 100.0), tile("b", 0.01)];
    let entropy = store::infer_field::<Wfc3dSnapshot, Wfc3dEntropy>(&snapshot, None);
    assert!(entropy["s1"] < std::f64::consts::LN_2);
}

/// 🧭️ The routed cold-job identity is what the plugin roster and the MCP inference lookup key off;
/// a drift here is invisible until a client asks for the route and gets nothing.
#[test]
fn the_routed_inference_metadata_names_this_artifacts_own_schema() {
    let metadata = wfc3d_inference_metadata();
    assert_eq!(metadata.owner, "wfc");
    assert_eq!(metadata.artifact_kind, "s.wfc.wfc3d");
    assert_eq!(metadata.artifact_schema, "s.wfc.wfc3d");
    assert_eq!(metadata.inference_schema, WFC3D_INFERENCE_TOOL_ID);
    assert_eq!(WFC3D_INFERENCE_TOOL_ID, "s.wfc.wfc3d.solve");
    assert_eq!(WFC3D_INFERENCE_JOB_KIND, "semio.infer");
}

/// 📇️ Registering the cold-job factory twice is idempotent, and a competing factory on the same key
/// is refused rather than silently shadowing this one.
#[test]
fn the_inference_factory_registers_once_and_refuses_a_collision() {
    let bus = semio_framework::ActionBus::new();
    register_wfc3d_inference_factory(&bus).expect("first registration");
    register_wfc3d_inference_factory(&bus).expect("idempotent registration");
    let key = semio_framework::ToolFactoryKey::new(WFC3D_INFERENCE_JOB_KIND, WFC3D_INFERENCE_TOOL_ID);
    assert!(bus.contains(&key));
    assert_eq!(bus.payload_schema_id(&key).as_deref(), Some(WFC3D_INFERENCE_PAYLOAD_SCHEMA));
}

/// 🚫️ An over-sized request is refused at ADMISSION, before any work is done.
#[test]
fn an_oversized_tile_catalogue_is_refused_at_admission() {
    let mut snapshot = two_slot_two_tile();
    snapshot.tiles = (0..(MAX_WFC3D_TILES + 1)).map(|index| tile(&format!("t{index}"), 1.0)).collect();
    let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), semio_framework_job::Generation(0), snapshot.seed);
    assert!(Wfc3dInferenceJob::new(operation, Wfc3dInferenceRequest { snapshot: Some(snapshot), checkpoint: None }).is_err());
}

#[test]
fn the_inference_descriptor_carries_five_non_empty_facet_leaves() {
    let descriptor = wfc3d_artifact_inference_descriptor();
    assert_eq!(descriptor.id, "s.wfc.wfc3d.solve");
    for leaf in [descriptor.inference.rust, descriptor.inference.typescript, descriptor.inference.graphql, descriptor.inference.json_schema, descriptor.inference.proto] {
        assert!(!leaf.trim().is_empty());
    }
}

/// ⚙️ The document's solver settings reach the engine job: the default search proves the odd cycle unsatisfiable, a zero backtrack budget gives up with its own failure, and a restart schedule with several attempts exhausts them.
#[test]
fn the_solver_settings_reach_the_engine_job() {
    assert_eq!(failure_code(Wfc3dSolver::default()), "wfc-unsatisfiable");
    assert_eq!(failure_code(Wfc3dSolver { max_backtracks: Some(0), ..Wfc3dSolver::default() }), "wfc-backtrack-budget-exhausted");
    let restarting = Wfc3dSolver { restart: Wfc3dRestart { kind: Wfc3dRestartKind::Fixed, base: Some(5), factor: None }, max_attempts: 3, ..Wfc3dSolver::default() };
    assert_eq!(failure_code(restarting), "wfc-attempts-exhausted");
}

/// 🧭 The single mapping from document settings to the engine's job configuration.
#[test]
fn the_solver_maps_onto_the_engine_job_config() {
    use semio_s_plugin_wfc_engine::job::{ObserveHeuristic, RestartSchedule, WfcJobConfig};
    use crate::schema::snapshot::Wfc3dHeuristic;
    let default = Wfc3dSolver::default().job_config();
    let engine = WfcJobConfig::default();
    assert_eq!((default.heuristic, default.max_backtracks, default.restart, default.max_attempts), (engine.heuristic, engine.max_backtracks, engine.restart, engine.max_attempts));
    let tuned = Wfc3dSolver { heuristic: Wfc3dHeuristic::Scanline, max_backtracks: Some(9), restart: Wfc3dRestart { kind: Wfc3dRestartKind::Geometric, base: Some(4), factor: Some(1.5) }, max_attempts: 5 }.job_config();
    assert_eq!((tuned.heuristic, tuned.max_backtracks, tuned.restart, tuned.max_attempts), (ObserveHeuristic::Scanline, Some(9), RestartSchedule::Geometric { base: 4, factor: 1.5 }, 5));
    assert_eq!(Wfc3dSolver { restart: Wfc3dRestart { kind: Wfc3dRestartKind::Luby, base: Some(2), factor: None }, ..Wfc3dSolver::default() }.job_config().restart, RestartSchedule::Luby(2));
}

/// ⏭️ The identity of a later request: an operation, revision and generation of its own.
fn later_run(snapshot: &Wfc3dSnapshot) -> semio_framework_job::Operation {
    semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(1), semio_framework_job::Generation(2), snapshot.seed)
}

/// 🚪️ Drives one inference to its end and returns its checkpoint, its assignment and why a given checkpoint was refused.
fn solve_from(operation: semio_framework_job::Operation, snapshot: &Wfc3dSnapshot, checkpoint: Option<Vec<u8>>) -> (Vec<u8>, Wfc3dInferenceCommit, Option<semio_s_plugin_wfc_engine::job::WfcRestoreRefusal>) {
    let mut job = Wfc3dInferenceJob::new(operation, Wfc3dInferenceRequest { snapshot: Some(snapshot.clone()), checkpoint }).expect("admitted");
    let mut driver = semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::new(operation.operation, operation.generation);
    let (state, output) = (0..2_000_000)
        .find_map(|_| {
            driver.step(&mut job, 64, |outcome| match outcome {
                Some(semio_framework_job::JobOutcomeBorrow::Complete { state, output, .. }) => Some((
                    state.map(|payload| (0..payload.page_count()).flat_map(|index| payload.page(index).expect("page").to_vec()).collect::<Vec<u8>>()).expect("checkpoint"),
                    output.map(|payload| (0..payload.page_count()).flat_map(|index| payload.page(index).expect("page").to_vec()).collect::<Vec<u8>>()).expect("assignment"),
                )),
                Some(semio_framework_job::JobOutcomeBorrow::Fault { .. }) => panic!("the inference faulted"),
                _ => None,
            })
        })
        .expect("inference ends");
    let refusal = job.restore_refusal();
    driver.close(&mut job);
    let commit = crate::standards::v1::subsets::any::io::text::inferences::decode_inference_value::<Wfc3dInferenceCommit>(std::str::from_utf8(&output).expect("text")).expect("commit");
    (state, commit, refusal)
}

/// 🚪️ A checkpoint of one selection is refused under another, and the solve starts fresh instead of continuing from it.
#[test]
fn a_checkpoint_of_another_selection_is_refused_and_the_solve_starts_fresh() {
    use semio_s_plugin_wfc_engine::job::WfcRestoreRefusal;
    let mut first = two_slot_two_tile();
    first.slots[0].pinned_tile_id = Some("a".into());
    let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), semio_framework_job::Generation(1), first.seed);
    let (checkpoint, resumed, _) = solve_from(operation, &first, None);

    let (_, same, refusal) = solve_from(later_run(&first), &first, Some(checkpoint.clone()));
    assert_eq!((same, refusal), (resumed, None));

    let mut repinned = first.clone();
    repinned.slots[0].pinned_tile_id = Some("b".into());
    let (_, commit, refusal) = solve_from(later_run(&repinned), &repinned, Some(checkpoint.clone()));
    assert_eq!(refusal, Some(WfcRestoreRefusal::Pins));
    assert_eq!(commit.assignments.get("s1").map(String::as_str), Some("b"));

    let mut restricted = first.clone();
    restricted.slots[1].restricted_tile_ids = vec!["b".into()];
    let (_, commit, refusal) = solve_from(later_run(&restricted), &restricted, Some(checkpoint));
    assert_eq!(refusal, Some(WfcRestoreRefusal::Restrictions));
    assert_eq!(commit.assignments.get("s2").map(String::as_str), Some("b"));
}

/// 🛎️ One pinned slot, one restricted slot, the neighbour that restriction decides and two free slots.
fn service_example() -> Wfc3dSnapshot {
    let mut snapshot = two_slot_two_tile();
    snapshot.slots = (0..5).map(|index| slot(&format!("s{index}"), f64::from(index))).collect();
    snapshot.slots[0].pinned_tile_id = Some("a".into());
    snapshot.slots[1].restricted_tile_ids = vec!["b".into()];
    snapshot.edges = vec![SlotEdge { id: "e1".into(), from_slot_id: "s1".into(), to_slot_id: "s2".into(), relation: "beside".into() }];
    snapshot
}

fn operation_of(snapshot: &Wfc3dSnapshot) -> semio_framework_job::Operation {
    semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), semio_framework_job::Generation(1), snapshot.seed)
}

fn served(operation: semio_framework_job::Operation, pack: &[u8], request: semio_plugin::SeededInferenceRequest) -> (Wfc3dInferenceJob, semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver) {
    let job = <Wfc3dInferenceJob as semio_plugin::RetainedInferenceJob>::admit(operation, pack, request).expect("admitted");
    (job, semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::new(operation.operation, operation.generation))
}

fn decoded(bytes: &[u8]) -> Wfc3dInferenceCommit {
    crate::standards::v1::subsets::any::io::text::inferences::decode_inference_value::<Wfc3dInferenceCommit>(std::str::from_utf8(bytes).expect("utf-8")).expect("commit shape")
}

fn result_of(operation: semio_framework_job::Operation, pack: &[u8], request: semio_plugin::SeededInferenceRequest) -> Wfc3dInferenceCommit {
    let (mut job, mut driver) = served(operation, pack, request);
    decoded(&driver.completed_output(&mut job, 64, 2_000_000).expect("the solve completes"))
}

#[test]
fn a_job_admitted_from_the_pack_keeps_pins_restrictions_and_the_given_seed() {
    let document = service_example();
    let pack = pack::snapshot::ArtifactPack::encode_pack(&document);
    let own = result_of(operation_of(&document), &pack, semio_plugin::SeededInferenceRequest::default());
    assert_eq!(own, resumable_result(&document).expect("direct run"));
    assert_eq!((own.assignments["s0"].as_str(), own.assignments["s1"].as_str(), own.assignments["s2"].as_str()), ("a", "b", "a"));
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
    let document = service_example();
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

/// ✂️ The quotes in these ids double in JSON: the raw text stays under the limit and the written text does not.
#[test]
fn a_partial_result_is_limited_by_written_text_while_cells_stay_true() {
    use semio_plugin::RetainedInferenceJob;
    let mut document = two_slot_two_tile();
    document.tiles = vec![tile("a", 1.0)];
    document.rules.clear();
    document.edges.clear();
    document.slots = (0..600).map(|index| slot(&format!("{index:04}{}", "\"".repeat(500)), f64::from(index))).collect();
    let total = document.slots.len();
    assert!(document.slots.iter().map(|slot| slot.id.len() + 7).sum::<usize>() < WFC_3D_PARTIAL_MAXIMUM_TEXT_BYTES);
    let pack = pack::snapshot::ArtifactPack::encode_pack(&document);
    let (mut job, mut driver) = served(operation_of(&document), &pack, semio_plugin::SeededInferenceRequest::default());
    for _ in 0..2_000_000 {
        if job.cells().0 == total {
            break;
        }
        driver.step(&mut job, 64, |_| ());
    }
    assert_eq!(job.cells(), (total, total));
    let bytes = job.partial().expect("partial");
    let named = decoded(&bytes).assignments.len();
    assert!(named > 0 && named < total, "{named}");
    assert!(bytes.len() <= WFC_3D_PARTIAL_MAXIMUM_TEXT_BYTES + 32, "{}", bytes.len());
    driver.close(&mut job);
}

#[test]
fn a_checkpoint_resumes_through_the_service_and_an_unreadable_pack_is_refused() {
    let document = service_example();
    let pack = pack::snapshot::ArtifactPack::encode_pack(&document);
    let operation = operation_of(&document);
    let (checkpoint, uninterrupted, _) = solve_from(operation, &document, None);
    let (mut job, mut driver) = served(later_run(&document), &pack, semio_plugin::SeededInferenceRequest { seed: None, checkpoint: Some(checkpoint) });
    let resumed = decoded(&driver.completed_output(&mut job, 64, 2_000_000).expect("the solve completes"));
    assert_eq!((resumed, job.restore_refusal()), (uninterrupted, None));
    let refused = <Wfc3dInferenceJob as semio_plugin::RetainedInferenceJob>::admit(operation, b"not a pack", semio_plugin::SeededInferenceRequest::default()).err();
    assert!(refused.is_some_and(|reason| reason.starts_with("wfc3d-document:")));
}

/// 🔂️ One turn of the service's job under a work loan of its own.
fn turned(job: &mut Wfc3dInferenceJob, driver: &mut semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver) -> semio_plugin::InferenceJobTurn {
    let mut reached = None;
    driver
        .turn(|cx| {
            let deadline = cx.original_absolute_deadline_us();
            cx.with_original_work_loan(64, deadline, |cx| {
                reached = Some(semio_plugin::RetainedInferenceJob::turn(job, cx)?);
                Ok(())
            })
        })
        .expect("turn");
    reached.expect("one turn reaches one state")
}

/// 🏁️ Turns a job to its result and returns it with the first checkpoint seen and the cells solved at that moment.
fn turned_to_complete(job: &mut Wfc3dInferenceJob, driver: &mut semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver) -> (Wfc3dInferenceCommit, Option<(Vec<u8>, usize)>) {
    let mut first = None;
    for _ in 0..2_000_000 {
        match turned(job, driver) {
            semio_plugin::InferenceJobTurn::Working => {}
            semio_plugin::InferenceJobTurn::Checkpoint(bytes) => {
                let solved = semio_plugin::RetainedInferenceJob::cells(job).0;
                first.get_or_insert((bytes, solved));
            }
            semio_plugin::InferenceJobTurn::Complete(bytes) => return (decoded(&bytes), first),
            semio_plugin::InferenceJobTurn::Refused => panic!("the search was refused"),
        }
    }
    panic!("the search did not end");
}

#[test]
fn a_whole_run_through_turn_checkpoints_on_the_way_and_completes() {
    let document = service_example();
    let pack = pack::snapshot::ArtifactPack::encode_pack(&document);
    let operation = operation_of(&document);
    let (mut job, mut driver) = served(operation, &pack, semio_plugin::SeededInferenceRequest::default());
    let (result, checkpoint) = turned_to_complete(&mut job, &mut driver);
    driver.close(&mut job);
    assert_eq!(result, resumable_result(&document).expect("direct run"));
    let (checkpoint, solved) = checkpoint.expect("a checkpoint on the way");
    assert!(solved < document.slots.len(), "{solved}");
    let (mut job, mut driver) = served(later_run(&document), &pack, semio_plugin::SeededInferenceRequest { seed: None, checkpoint: Some(checkpoint) });
    let (resumed, _) = turned_to_complete(&mut job, &mut driver);
    assert_eq!((resumed, job.restore_refusal()), (result, None));
    driver.close(&mut job);
}

#[test]
fn a_run_cancelled_while_the_model_is_compiled_ends_as_cancelled() {
    use semio_framework_job::JobOutcomeBorrow;
    let document = service_example();
    let operation = operation_of(&document);
    let mut job = Wfc3dInferenceJob::new(operation, Wfc3dInferenceRequest { snapshot: Some(document), checkpoint: None }).expect("admitted");
    let mut driver = semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::new(operation.operation, operation.generation);
    let compiling = (0..64).any(|_| {
        driver.step(&mut job, 1, |_| ());
        job.position().1 > 0
    });
    assert!(compiling && !job.has_engine_job(), "the model is still being compiled");
    let reached = job.position();
    semio_framework_job::InteractiveJob::begin_close(&mut job);
    let cancelled = (0..16).any(|_| {
        driver.step(&mut job, 64, |outcome| match outcome {
            Some(JobOutcomeBorrow::Cancelled { .. }) => true,
            Some(JobOutcomeBorrow::Complete { .. } | JobOutcomeBorrow::Fault { .. }) => panic!("a cancelled run neither completes nor faults"),
            _ => false,
        })
    });
    assert!(cancelled, "the solve runs on");
    assert_eq!(job.position(), reached, "a cancelled run compiles no further");
    assert!(!job.has_engine_job(), "a cancelled run starts no engine job");
    driver.close(&mut job);
}

#[test]
fn a_cancelled_run_is_refused_through_turn() {
    let document = service_example();
    let pack = pack::snapshot::ArtifactPack::encode_pack(&document);
    let (mut job, mut driver) = served(operation_of(&document), &pack, semio_plugin::SeededInferenceRequest::default());
    assert!(matches!(turned(&mut job, &mut driver), semio_plugin::InferenceJobTurn::Working));
    let refused = (0..4096).any(|_| {
        let reached = driver.turn(|cx| {
            cx.observe_original_cancellation()?;
            semio_plugin::RetainedInferenceJob::turn(&mut job, cx)
        });
        matches!(reached.expect("cancelled turn"), semio_plugin::InferenceJobTurn::Refused)
    });
    assert!(refused);
    driver.close(&mut job);
}

/// 📐️ The law's workload: a square grid of slots whose east and south neighbours are related, and tiles every pair of which may touch.
fn law_workload(workload: &serde_json::Value) -> Wfc3dSnapshot {
    let side = workload["side"].as_u64().expect("side");
    let tiles = workload["tiles"].as_u64().expect("tiles");
    let mut snapshot = two_slot_two_tile();
    snapshot.slots = (0..side * side).map(|index| slot(&format!("s{index}"), (index % side) as f64)).collect();
    snapshot.edges = (0..side * side)
        .flat_map(|index| [(index % side + 1 < side).then_some((index, index + 1)), (index / side + 1 < side).then_some((index, index + side))])
        .flatten()
        .map(|(from, to)| SlotEdge { id: format!("e{from}-{to}"), from_slot_id: format!("s{from}"), to_slot_id: format!("s{to}"), relation: "beside".into() })
        .collect();
    snapshot.tiles = (0..tiles).map(|index| tile(&format!("t{index}"), 1.0)).collect();
    snapshot.rules = (0..tiles * tiles).map(|index| GraphRule { id: format!("r{index}"), tile_a_id: format!("t{}", index / tiles), tile_b_id: format!("t{}", index % tiles), relation: None, allowed: true }).collect();
    snapshot
}

/// ⏱️ Under a grant that covers the whole solve, the headless job returns to its host a bounded number of times — never once per preview or output part — and costs no more than the law's wall ratio over the headless native driver.
#[test]
fn a_whole_solve_grant_settles_the_inference_in_a_bounded_state_walk() {
    use semio_framework_job::JobOutcomeBorrow;
    let law: serde_json::Value = serde_json::from_str(include_str!("../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/💡️inferences/⏱️relay-crossing-grant-law.json")).expect("relay crossing law");
    let grant = &law["wholeSolveGrant"];
    let snapshot = law_workload(&law["workload"]);
    let native_started = std::time::Instant::now();
    solve_with_clock(&snapshot, semio_framework_job::logical_now_us).expect("the workload solves natively");
    let native = native_started.elapsed();
    let operation = operation_of(&snapshot);
    let mut job = Wfc3dInferenceJob::new(operation, Wfc3dInferenceRequest { snapshot: Some(snapshot.clone()), checkpoint: None }).expect("admitted");
    job.without_intermediate_results();
    let fuel = grant["fuel"].as_u64().expect("fuel");
    let ceiling = grant["maxCrossings"].as_u64().expect("crossing ceiling");
    let mut driver = semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::with_work_stock(operation.operation, operation.generation, fuel);
    let relayed_started = std::time::Instant::now();
    let mut stages = std::collections::BTreeMap::<String, usize>::new();
    let settled = (1..=ceiling).find_map(|crossings| {
        *stages.entry(format!("{:?}", job.position().0)).or_default() += 1;
        driver.step(&mut job, fuel, |outcome| match outcome {
            Some(JobOutcomeBorrow::Complete { .. }) => Some((crossings, true)),
            Some(JobOutcomeBorrow::Fault { .. } | JobOutcomeBorrow::Cancelled { .. }) => Some((crossings, false)),
            _ => None,
        })
    });
    let relayed = relayed_started.elapsed();
    driver.close(&mut job);
    assert!(matches!(settled, Some((_, true))), "the solve did not complete within {ceiling} crossings: {settled:?}; by stage {stages:?}");
    let ratio = relayed.as_secs_f64() / native.as_secs_f64();
    let wall_ceiling = grant["maxWallRatioToHeadlessNative"].as_f64().expect("wall ratio");
    assert!(ratio <= wall_ceiling, "the job protocol took {relayed:?} against {native:?} for the headless native driver ({ratio:.2}x); the law allows {wall_ceiling}x");
}
