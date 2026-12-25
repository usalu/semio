use super::*;
use semio_framework_job::StepBudget;
use semio_framework_job::Generation;
use semio_framework_job::OperationId;
use semio_framework_job::RevisionId;

/// 🗑️ Test owner of a sealed snapshot: the last alias retires through the funded protocol instead of a bare drop.
struct Doc(Option<Fem3dSnapshot>);
impl Doc {
    fn new(snapshot: Fem3dSnapshot) -> Self { Self(Some(snapshot)) }
}
impl Default for Doc {
    fn default() -> Self { Self::new(Fem3dSnapshot::default()) }
}
impl std::ops::Deref for Doc {
    type Target = Fem3dSnapshot;
    fn deref(&self) -> &Fem3dSnapshot { self.0.as_ref().expect("live test snapshot") }
}
impl Drop for Doc {
    fn drop(&mut self) { if let Some(snapshot) = self.0.take() { semio_s_fem_receiving::testkit::retire(snapshot); } }
}

fn release_grant(maximum_release_bytes: usize) -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_release_bytes, ..PAGE_GRANT }
}

const PAGE_GRANT: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 0, maximum_capacity_bytes: 0, maximum_release_bytes: WORLD3D_SNAPSHOT_PAGE_BYTE_CAPACITY, maximum_depth: 1 };

const TEST_GRANT: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 2 << 20, maximum_depth: 128 };

fn close_child(child: &mut Fem3dNumericalChild, grant: RetainedCloneGrant) -> (bool, usize, usize) {
    let bank = RetainedCloneGrant { maximum_items: 1 << 12, maximum_copy_bytes: 1 << 24, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 24, maximum_depth: 1 << 12 };
    let mut caller = semio_framework_job::OriginalJobFixtureCaller::admit(semio_framework_job::OperationId(17), Generation(1), bank, || Some(1000), 12345, 64 * 32);
    let (done, progress) = caller.turn(grant, |cx| cx.with_original_retirement(|cx| child.close_step(cx, grant))).expect("original close turn");
    caller.retire(bank);
    (done, progress.copied_items, progress.released_bytes)
}

fn close_with(caller: &mut semio_framework_job::OriginalJobFixtureCaller, child: &mut Fem3dNumericalChild, grant: RetainedCloneGrant) -> (bool, usize, usize) {
    let (done, progress) = caller.turn(grant, |cx| cx.with_original_retirement(|cx| child.close_step(cx, grant))).expect("original close turn");
    (done, progress.copied_items, progress.released_bytes)
}

fn freshness(generation: u64) -> Fem3dVisualFreshness {
    Fem3dVisualFreshness { app_instance_id: 7, model_revision: 11, document_generation: generation, operation: 13, numerical_preview_sequence: 17, surface_generation: generation, renderer_scene_generation: generation }
}

#[test]
fn fem3d_numerical_child_absent_lanes_retain_later_close_owners() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/📦️numerical-close/🔣️.json")).unwrap();
    let mut observations = Vec::new();
    for row in corpus["cases"].as_array().unwrap() {
        let lane = row["lane"].as_u64().unwrap() as u8;
        let mut child = Fem3dNumericalChild::new();
        child.close_lane = lane;
        if row["model"].as_bool().unwrap() {
            let model = child.model.as_mut().unwrap();
            while !model.admit_node_one(1, MOUNTED_ANALYSIS_BACKING_BYTES).unwrap().complete {}
            model.push_node(Node { id: "retained-model-node".into(), pos: [0.0; 3] }).unwrap();
        } else { child.model = None; }
        if row["nodeIds"].as_bool().unwrap() {
            while !child.analysis_node_ids.admit_one(1, MOUNTED_ANALYSIS_BACKING_BYTES).unwrap().0 {}
            child.analysis_node_ids.push("retained-analysis-node".into()).unwrap();
        }
        let zero = close_child(&mut child, release_grant(0));
        let held = child.close_lane == lane && child.model.is_some() == row["model"].as_bool().unwrap() && child.analysis_node_ids.len() == usize::from(row["nodeIds"].as_bool().unwrap());
        let first = close_child(&mut child, release_grant(semio_framework_job_payload::JOB_PAYLOAD_PAGE_BYTES));
        let actual = serde_json::json!({ "lane": child.close_lane, "complete": first.0 });
        for _ in 0..1_024 {
            let step = close_child(&mut child, release_grant(semio_framework_job_payload::JOB_PAYLOAD_PAGE_BYTES));
            if step.0 {
                if child.close_lane < 22 { child.close_lane += 1; }
                else { break; }
            }
        }
        let emptied = child.model.is_none() && child.analysis_node_ids.terminal_is_empty();
        observations.push((lane, zero, held, actual, row["expected"].clone(), emptied));
    }
    for (lane, zero, held, actual, expected, emptied) in observations {
        assert!(emptied, "lane {lane} closes retained test owners");
        assert_eq!(zero, (false, 0, 0), "lane {lane} zero grant");
        assert!(held, "lane {lane} zero grant preserves owner");
        assert_eq!(actual, expected, "lane {lane} absence advances instead of completing");
    }
}

#[test]
fn fem3d_production_numerical_child_solid_reaction_modal_and_close_are_cursorized() {

    use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::{FemAxis, FemDof};
    use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshotValue;
    use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemLoadCase;
    use semio_s_fem_material::volumetric::FemMaterialValue;
    use semio_s_fem_node::volumetric::FemNodeValue;
    use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemSolid;
    use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemSupport;
    use semio_framework_trace::INTERACTIVE_STEP_CEILING_US;

    let doc = Doc::new(Fem3dSnapshot::from_reference(Fem3dSnapshotValue {
        nodes: vec![FemNodeValue { id: "n0".into(), x: 0.0, y: 0.0, z: 0.0 }, FemNodeValue { id: "n1".into(), x: 1.0, y: 0.0, z: 0.0 }, FemNodeValue { id: "n2".into(), x: 1.0, y: 1.0, z: 0.0 }, FemNodeValue { id: "n3".into(), x: 0.0, y: 1.0, z: 0.0 }],
        materials: vec![FemMaterialValue { id: "m".into(), name: "M".into(), e: 30e9, g: 12.5e9, nu: 0.2, rho: 2400.0 , alpha: 0.0}],
        solids: vec![FemSolid { id: "s".into(), name: "S".into(), outline: vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]], holes: vec![], base_z: 0.0, height: 0.25, layers: 1, mesh_size: 2.0, material_id: "m".into(), axis: FemAxis::Z }],
        supports: (0..4).map(|index| FemSupport { id: format!("f{index}"), node_id: format!("n{index}"), fixed: vec![FemDof::Tx, FemDof::Ty, FemDof::Tz], spring: Default::default(), face: Default::default() }).collect(),
        load_cases: vec![FemLoadCase { id: "g".into(), name: "G".into(), loads: vec![], self_weight: true }],
        ..Default::default()
    }).expect("sealed test snapshot"));
    let operation = semio_framework_job::Operation::new(OperationId(13), RevisionId(11), Generation(19), 23);
    let mut child = Fem3dNumericalChild::new();
    child.request = Fem3dResultRequest { mode: Some(0), ..Fem3dResultRequest::default() };
    child.request.mode = Some(0);
    let mut backing = Fem3dBackingCredit::new();
    let mut fields = Fem3dSolverView::new(freshness(19), doc.nodes.len());
    let bank = semio_s_fem_receiving::testkit::numerical_stock();
    thread_local! {
        static READS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    }
    fn virtual_clock() -> Option<u64> {
        READS.with(|reads| { let read = reads.get(); reads.set(read + 1); Some(1000 + read) })
    }
    let mut caller = semio_framework_job::OriginalJobFixtureCaller::admit(operation.operation, operation.generation, bank, virtual_clock, 1 << 40, 1 << 40);
    caller.slice_each_turn(INTERACTIVE_STEP_CEILING_US / 2);
    let mut idle = 0usize;
    let mut terminal = false;
    let mut last_stage = "initial";
    /// Measured on the virtual clock: 153 turns, at most 65 932 fuel in one turn. The ceiling is twice the measured maximum (131 072 = 2^17) and the turn budget twice the measured turns: a deterministic count that a spinning step (the 8 ms wall slice now burns whole fuel stocks on idle runs) or a lost batching (more turns) breaks, while a small change of the solver's work per turn does not.
    const TURN_FUEL_CEILING: u64 = 1 << 17;
    const MAXIMUM_TURNS: usize = 320;
    let mut sustained_overruns = 0usize;
    let mut maximum_spent = 0u64;
    let mut turns = 0usize;
    let modal_columns = 9usize;
    let maximum_modal_order = 40usize;
    let jacobi_sweep_steps = modal_columns * modal_columns + 1 + modal_columns * (modal_columns - 1) / 2 * (12 * modal_columns + 16) + modal_columns;
    let maximum_turns = 200_000 + 30 * (100 * jacobi_sweep_steps + 32 * maximum_modal_order.pow(2) * modal_columns);
    let mut failure = None;
    for _ in 0..maximum_turns {
        let mut preview_receipt = RetainedCloneProgress::default();
        let before = (child.stage, child.node_cursor, child.scalar_axis, child.reaction_entry);
        let mut stage = "initial";
        let mut spent = 0;
        let mut outcome = None;
        caller.turn(TEST_GRANT, |cx| { let fuel = cx.fuel_remaining(); outcome = Some(child.step(&doc, &mut fields, &mut backing, freshness(19), operation, cx)); stage = cx.stage(); spent = fuel - cx.fuel_remaining(); Ok(()) }).expect("original numerical turn");
        match outcome.expect("the original numerical turn ran") {
            Ok(complete) => terminal = complete,
            Err(fault) => failure = Some(format!("production numerical child at {:?}/{}: {fault:?}", child.stage, stage)),
        }
        turns += 1;
        maximum_spent = maximum_spent.max(spent);
        sustained_overruns = if spent > TURN_FUEL_CEILING { sustained_overruns + 1 } else { 0 };
        let after = (child.stage, child.node_cursor, child.scalar_axis, child.reaction_entry);
        idle = if spent == 0 && before == after && !terminal { idle + 1 } else { 0 };
        if idle > 1_000 {
            failure.get_or_insert_with(|| format!("numerical unconsumed opportunity before={before:?}, after={after:?}, context {stage}, terminal={terminal}"));
        }
        let _ = &mut preview_receipt;
        last_stage = stage;
        if sustained_overruns >= semio_framework_job::SUSTAINED_OVERRUN_QUARANTINE_STEPS as usize {
            failure.get_or_insert_with(|| format!("numerical turns overran their fuel ceiling {sustained_overruns} times in a row before={before:?}, after={after:?}"));
        }
        if terminal || failure.is_some() {
            break;
        }
    }
    let progress = (child.stage, child.pcg.as_ref().map(PcgJob::visual_progress), child.subspace.as_ref().map(SubspaceIterationJob::visual_progress));
    let ready = fields.ready();
    let has_static = (0..fields.len).filter_map(|index| fields.scalar(index)).any(|scalar| scalar.displacement != [0.0; 3] || scalar.reaction != [0.0; 3]);
    let has_modal = (0..fields.len).filter_map(|index| fields.scalar(index)).any(|scalar| scalar.eigen_estimate > 0.0 && scalar.mode_shape != [0.0; 3]);
    assert_eq!(close_with(&mut caller, &mut child, release_grant(0)), (false, 0, 0));
    let mut closed = false;
    for _ in 0..200_000 {
        if close_with(&mut caller, &mut child, TEST_GRANT).0 {
            closed = true;
            break;
        }
    }
    assert!(closed && child.terminal_is_empty(), "numerical child close did not reach exact terminal: {failure:?}");
    assert!(turns <= MAXIMUM_TURNS, "{turns} numerical turns, at most {MAXIMUM_TURNS}");
    assert!(maximum_spent <= TURN_FUEL_CEILING, "one numerical turn spent {maximum_spent} fuel");
    assert!(failure.is_none(), "[TRACE] {failure:?}");
    assert!(terminal, "[TRACE] numerical stopped at {progress:?}/{last_stage}");
    assert!(ready);
    assert!(has_static);
    assert!(has_modal);
    caller.retire(bank);
}
/// 🕳️ LAW: closing a numerical child that holds a live solve never answers a long run of empty receipts; a wait must be a real receipt, never an empty `Progress`.
#[test]
fn fem3d_numerical_child_close_with_live_solve_never_reports_a_run_of_empty_receipts() {
    use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::{FemAxis, FemDof, FemLoadCase, FemSolid, FemSupport};
    use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshotValue;
    use semio_s_fem_material::volumetric::FemMaterialValue;
    use semio_s_fem_node::volumetric::FemNodeValue;

    let doc = Doc::new(Fem3dSnapshot::from_reference(Fem3dSnapshotValue {
        nodes: vec![FemNodeValue { id: "n0".into(), x: 0.0, y: 0.0, z: 0.0 }, FemNodeValue { id: "n1".into(), x: 1.0, y: 0.0, z: 0.0 }, FemNodeValue { id: "n2".into(), x: 1.0, y: 1.0, z: 0.0 }, FemNodeValue { id: "n3".into(), x: 0.0, y: 1.0, z: 0.0 }],
        materials: vec![FemMaterialValue { id: "m".into(), name: "M".into(), e: 30e9, g: 12.5e9, nu: 0.2, rho: 2400.0 , alpha: 0.0}],
        solids: vec![FemSolid { id: "s".into(), name: "S".into(), outline: vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]], holes: vec![], base_z: 0.0, height: 0.25, layers: 1, mesh_size: 2.0, material_id: "m".into(), axis: FemAxis::Z }],
        supports: (0..4).map(|index| FemSupport { id: format!("f{index}"), node_id: format!("n{index}"), fixed: vec![FemDof::Tx, FemDof::Ty, FemDof::Tz], spring: Default::default(), face: Default::default() }).collect(),
        load_cases: vec![FemLoadCase { id: "g".into(), name: "G".into(), loads: vec![], self_weight: true }],
        ..Default::default()
    }).expect("sealed test snapshot"));
    let operation = semio_framework_job::Operation::new(OperationId(13), RevisionId(11), Generation(19), 23);
    for solve_turns in [1usize, 3, 8, 20, 60, 200, 600] {
        let mut child = Fem3dNumericalChild::new();
        child.request = Fem3dResultRequest { mode: Some(0), ..Fem3dResultRequest::default() };
        let mut backing = Fem3dBackingCredit::new();
        let mut fields = Fem3dSolverView::new(freshness(19), doc.nodes.len());
        let bank = semio_s_fem_receiving::testkit::numerical_stock();
        let mut caller = semio_framework_job::OriginalJobFixtureCaller::admit(operation.operation, operation.generation, bank, || Some(1000), 1 << 40, 1 << 40);
        for _ in 0..solve_turns {
            let mut finished = false;
            caller.turn(TEST_GRANT, |cx| { finished = matches!(child.step(&doc, &mut fields, &mut backing, freshness(19), operation, cx), Ok(true)); Ok(()) }).expect("original numerical turn");
            if finished { break; }
        }
        let (mut run, mut longest, mut closed) = (0usize, 0usize, false);
        for _ in 0..200_000 {
            let (done, items, bytes) = close_with(&mut caller, &mut child, TEST_GRANT);
            run = if !done && items == 0 && bytes == 0 { run + 1 } else { 0 };
            longest = longest.max(run);
            if done { closed = true; break; }
        }
        assert!(closed && child.terminal_is_empty(), "solve_turns {solve_turns}: close reaches its exact terminal");
        assert!(longest < 8, "solve_turns {solve_turns}: {longest} consecutive empty close receipts while a live solve closes");
        caller.retire(bank);
    }
}

#[test]
fn fem3d_numerical_child_classifies_every_lent_outcome_without_retaining_it() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../🧪️tests/🧫️fixtures/🧒️child-outcomes/🔣️.json")).expect("neutral child outcomes");
    let operation = semio_framework_job::Operation::new(OperationId(991), RevisionId(997), Generation(1009), 0);
    for row in corpus["cases"].as_array().expect("cases") {
        let kind = row["kind"].as_str().expect("kind");
        let end = match kind {
            "preview" | "checkpoint" => ChildEnd::Lent,
            "complete" => ChildEnd::Complete,
            "fault" => ChildEnd::Fault,
            _ => unreachable!(),
        };
        let mut child = Box::new(Fem3dNumericalChild::new());
        let result = child.observe_child_end(end);
        assert_eq!(result.is_err(), kind == "fault");
        if let Ok(complete) = result {
            assert_eq!(complete, kind == "complete");
        }
        assert!(child.observe_child_end(ChildEnd::Cancelled).is_err());
        assert_eq!(child.observe_child_end(ChildEnd::Yield), Ok(false));
        let doc = Doc::default();
        let mut solver = Fem3dSolverView::new(freshness(19), 0);
        let mut backing = Fem3dBackingCredit::new();
        let mut sequence = 0;
        let mut receipt = RetainedCloneProgress::default();
        for budget in [StepBudget::new(0, u64::MAX, TEST_GRANT), StepBudget::new(1, 0, TEST_GRANT)] {
            let mut context = StepContext::new(operation.operation, operation.generation, budget, semio_framework_job::root_cancel_token(), || Some(0), &mut sequence, &mut receipt);
            assert!(matches!(child.step(&doc, &mut solver, &mut backing, freshness(19), operation, &mut context), Ok(false)));
        }
        let cancelled = semio_framework_job::root_cancel_token();
        cancelled.cancel_now();
        let mut context = StepContext::new(operation.operation, operation.generation, StepBudget::new(1, u64::MAX, TEST_GRANT), cancelled, || Some(0), &mut sequence, &mut receipt);
        assert!(child.step(&doc, &mut solver, &mut backing, freshness(19), operation, &mut context).is_err());
        let mut complete = false;
        for _ in 0..256 {
            if close_child(&mut child, release_grant(semio_framework_job_payload::JOB_PAYLOAD_PAGE_BYTES)).0 {
                complete = true;
                break;
            }
        }
        assert!(complete, "all numerical owners close");
    }
}


#[path = "../🎵️modal-buckling/🦀️.rs"]
mod modal_buckling;

#[path = "../⏱️settle/🦀️.rs"]
mod settle;

#[path = "../⏱️eigen-budget/🦀️.rs"]
mod eigen_budget;
