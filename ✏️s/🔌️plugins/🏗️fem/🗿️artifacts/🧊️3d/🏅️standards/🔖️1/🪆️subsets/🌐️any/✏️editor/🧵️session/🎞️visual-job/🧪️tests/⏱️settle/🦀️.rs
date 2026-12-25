use super::*;
use semio_framework_job::Generation;
use semio_framework_job::OperationId;
use semio_framework_job::RevisionId;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshotValue;

/// ⏱️ Drives the production numerical child over `doc` until it is terminal, returning the turns spent, the turns per stage and any fault.
fn settle(doc: Doc, request: Fem3dResultRequest, budget: usize) -> (bool, usize, std::collections::BTreeMap<String, usize>, Option<String>) {
    let operation = semio_framework_job::Operation::new(OperationId(13), RevisionId(11), Generation(19), 23);
    let mut child = Fem3dNumericalChild::new();
    child.request = request;
    let mut backing = Fem3dBackingCredit::new();
    let mut fields = Fem3dSolverView::new(freshness(19), doc.nodes.len());
    let bank = semio_s_fem_receiving::testkit::numerical_stock();
    let mut caller = semio_framework_job::OriginalJobFixtureCaller::admit(operation.operation, operation.generation, bank, || Some(1000), 1 << 40, 1 << 40);
    let mut stages = std::collections::BTreeMap::new();
    let (mut terminal, mut failure, mut turns) = (false, None, 0);
    while turns < budget && !terminal && failure.is_none() {
        turns += 1;
        let mut outcome = None;
        caller.turn(TEST_GRANT, |cx| { outcome = Some(child.step(&doc, &mut fields, &mut backing, freshness(19), operation, cx)); Ok(()) }).expect("original numerical turn");
        *stages.entry(format!("{:?}", child.stage)).or_insert(0) += 1;
        match outcome.expect("the numerical turn ran") { Ok(done) => terminal = done, Err(fault) => failure = Some(format!("{:?}: {fault:?}", child.stage)) }
    }
    for _ in 0..200_000 { if close_with(&mut caller, &mut child, TEST_GRANT).0 { break; } }
    caller.retire(bank);
    (terminal, turns, stages, failure)
}

/// ⏱️ LAW: the browser's default Add Solid slab (4 × 2 × 0.5, mesh 0.5, one layer) and the demo document each reach a terminal static and modal solve within an interactive turn budget, so the results caption never sticks at "Preparing analysis" or "Computing modes". Measured at 232, 43 and 900 turns; the budgets leave headroom but fail on any stage that falls back to one bounded unit, one payload scalar or one retained item per turn.
#[test]
fn a_default_slab_and_the_demo_settle_within_an_interactive_turn_budget() {
    use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::{FemAxis, FemDof, FemLoadCase, FemSolid, FemSupport};
    use semio_s_fem_material::volumetric::FemMaterialValue;
    use semio_s_fem_node::volumetric::FemNodeValue;
    let slab = Fem3dSnapshotValue {
        nodes: (0..4).map(|index| FemNodeValue { id: format!("n{index}"), x: [0.0, 4.0, 4.0, 0.0][index], y: [0.0, 0.0, 2.0, 2.0][index], z: 0.0 }).collect(),
        materials: vec![FemMaterialValue { id: "concrete".into(), name: "Concrete".into(), e: 30e9, g: 12.5e9, nu: 0.2, rho: 2400.0 , alpha: 0.0}],
        solids: vec![FemSolid { id: "s".into(), name: "S".into(), outline: vec![[0.0, 0.0], [4.0, 0.0], [4.0, 2.0], [0.0, 2.0]], holes: vec![], base_z: 0.0, height: 0.5, layers: 1, mesh_size: 0.5, material_id: "concrete".into(), axis: FemAxis::Z }],
        supports: (0..4).map(|index| FemSupport { id: format!("f{index}"), node_id: format!("n{index}"), fixed: vec![FemDof::Tx, FemDof::Ty, FemDof::Tz], spring: Default::default(), face: Default::default() }).collect(),
        load_cases: vec![FemLoadCase { id: "dead".into(), name: "Dead".into(), loads: vec![], self_weight: true }],
        ..Default::default()
    };
    let slab = Doc::new(Fem3dSnapshot::from_reference(slab).expect("sealed slab"));
    let demo = || Doc::new(semio_s_artifact_fem_3d_model::standards::v1::subsets::any::io::text::snapshot::fem3d_demo_snapshot().expect("demo"));
    for (name, doc, request, budget) in [("slab", slab, Fem3dResultRequest::default(), 400), ("demo", demo(), Fem3dResultRequest::default(), 100), ("demo-modal", demo(), Fem3dResultRequest { mode: Some(0), ..Fem3dResultRequest::default() }, 1_500)] {
        let (terminal, turns, stages, failure) = settle(doc, request, budget);
        let busiest = stages.iter().max_by_key(|(_, count)| **count).map(|(stage, count)| format!("{stage}×{count}"));
        assert!(failure.is_none() && terminal, "{name} did not settle within {budget} turns (spent {turns}), busiest stage {busiest:?}, stages {stages:?}: {failure:?}");
    }
}

/// ⏱️ What one measured drive of the production numerical child cost: its solve turns, close turns and peak retained heap.
struct Measured {
    terminal: bool,
    solve_turns: usize,
    close_turns: usize,
    peak_heap: isize,
    failure: Option<String>,
}

/// ⏱️ Drives the production numerical child over `doc` under a renewed per-turn fuel (the deterministic stand-in for a host frame) until it is terminal or `stop` holds, then closes it, measuring both phases.
fn measure(doc: &Doc, mut stop: impl FnMut(&Fem3dNumericalChild, usize) -> bool) -> Measured {
    let operation = semio_framework_job::Operation::new(OperationId(13), RevisionId(11), Generation(19), 23);
    let mut child = Fem3dNumericalChild::new();
    let mut backing = Fem3dBackingCredit::new();
    let mut fields = Fem3dSolverView::new(freshness(19), doc.nodes.len());
    let bank = semio_s_fem_receiving::testkit::numerical_stock();
    let mut caller = semio_framework_job::OriginalJobFixtureCaller::admit(operation.operation, operation.generation, bank, || Some(1000), 1 << 40, 1 << 40);
    caller.renew_each_turn(TURN_FUEL, 1 << 40);
    semio_framework_trace::reset_heap_peak_on_this_thread();
    let base = semio_framework_trace::retained_heap_bytes_on_this_thread();
    let (mut terminal, mut failure, mut solve_turns) = (false, None, 0usize);
    while !stop(&child, solve_turns) && !terminal && failure.is_none() {
        solve_turns += 1;
        let mut outcome = None;
        caller.turn(TEST_GRANT, |cx| { outcome = Some(child.step(doc, &mut fields, &mut backing, freshness(19), operation, cx)); Ok(()) }).expect("original numerical turn");
        match outcome.expect("the numerical turn ran") { Ok(done) => terminal = done, Err(fault) => failure = Some(format!("{:?}: {fault:?}", child.stage)) }
    }
    let peak_heap = semio_framework_trace::peak_heap_bytes_on_this_thread() - base;
    let mut close_turns = 0usize;
    while close_turns < 20_000_000 { close_turns += 1; if close_with(&mut caller, &mut child, TEST_GRANT).0 { break; } }
    assert!(child.terminal_is_empty(), "the measured child closes to its exact terminal");
    caller.retire(bank);
    Measured { terminal, solve_turns, close_turns, peak_heap, failure }
}

fn house() -> Doc {
    Doc::new(semio_s_artifact_fem_3d_model::standards::v1::subsets::any::io::text::snapshot::parse_dsl(include_str!("../../../../../🖼️assets/🏠️house/🗣️.dsl.semio")).expect("house parses"))
}

/// ⏱️ LAW: loading the House example solves within a bounded number of interactive turns, within a peak-memory budget, and retires every numerical owner within a bounded number of close turns (the close used to take millions of one-scalar turns).
#[test]
fn the_house_example_solves_within_a_turn_and_memory_budget() {
    let measured = measure(&house(), |_, turns| turns > HOUSE_SOLVE_TURNS_MAXIMUM);
    assert!(measured.failure.is_none() && measured.terminal, "the house did not settle within {HOUSE_SOLVE_TURNS_MAXIMUM} turns: {measured:?}", measured = (measured.terminal, measured.solve_turns, &measured.failure));
    assert!(measured.solve_turns <= HOUSE_SOLVE_TURNS_MAXIMUM, "{} solve turns", measured.solve_turns);
    assert!(measured.close_turns <= HOUSE_CLOSE_TURNS_MAXIMUM, "{} close turns", measured.close_turns);
    assert!(measured.peak_heap <= HOUSE_PEAK_HEAP_BYTES_MAXIMUM, "{} peak heap bytes", measured.peak_heap);
}

/// 🔀️ LAW: switching House to Default while the House solve is mid-flight applies Default within a bounded number of turns: the superseded solve is dropped at its next step, its owners close within a bounded number of close turns and the replacement document settles, independent of how long the House solve would have run.
#[test]
fn switching_house_to_default_mid_solve_applies_default_within_a_bounded_number_of_turns() {
    let demo = Doc::new(semio_s_artifact_fem_3d_model::standards::v1::subsets::any::io::text::snapshot::fem3d_demo_snapshot().expect("demo"));
    let default = measure(&demo, |_, turns| turns > SWITCH_DEFAULT_SOLVE_TURNS_MAXIMUM);
    assert!(default.failure.is_none() && default.terminal && default.solve_turns <= SWITCH_DEFAULT_SOLVE_TURNS_MAXIMUM, "default solve {}: {:?}", default.solve_turns, default.failure);
    for (midpoint, extra) in [("SolidMesh", 20usize), ("PrepareAssembly", 20), ("BuildCsr", 20), ("Pcg", 40)] {
        let mut seen = None;
        let superseded = measure(&house(), |child, turns| { let here = format!("{:?}", child.stage); if here == midpoint && seen.is_none() { seen = Some(turns); } seen.is_some_and(|first| turns >= first + extra) || turns > HOUSE_SOLVE_TURNS_MAXIMUM });
        assert!(!superseded.terminal && superseded.failure.is_none() && seen.is_some(), "the house is mid-solve in {midpoint}");
        let turns_to_default = 1 + superseded.close_turns + default.solve_turns;
        assert!(turns_to_default <= SWITCH_TURNS_MAXIMUM, "switching in {midpoint} needs {turns_to_default} turns to apply Default");
    }
}

/// ⏱️ Turn and memory budgets of the House laws, measured on the constant clock so they are deterministic.
const HOUSE_SOLVE_TURNS_MAXIMUM: usize = 3_600;
const HOUSE_CLOSE_TURNS_MAXIMUM: usize = 1_000;
const HOUSE_PEAK_HEAP_BYTES_MAXIMUM: isize = 24 << 20;
const SWITCH_DEFAULT_SOLVE_TURNS_MAXIMUM: usize = 100;
const SWITCH_TURNS_MAXIMUM: usize = 1_000;
/// ⛽️ Fuel one interactive turn is issued, about what a release build spends in one 4 ms slice.
const TURN_FUEL: u64 = 100_000;


/// 🧮️ Drives the House through assembly, CSR build and the PCG solve, then hands back its free stiffness matrix, the PCG displacements and residuals
/// (so `b = K x + r`), the PCG statistics and the peak retained heap of the whole drive.
fn solved_house_system() -> (Csr, Vec<f64>, Vec<f64>, (usize, bool), isize) {
    let doc = house();
    let operation = semio_framework_job::Operation::new(OperationId(13), RevisionId(11), Generation(19), 23);
    let mut child = Fem3dNumericalChild::new();
    let mut backing = Fem3dBackingCredit::new();
    let mut fields = Fem3dSolverView::new(freshness(19), doc.nodes.len());
    let bank = semio_s_fem_receiving::testkit::numerical_stock();
    let mut caller = semio_framework_job::OriginalJobFixtureCaller::admit(operation.operation, operation.generation, bank, || Some(1000), 1 << 40, 1 << 40);
    caller.renew_each_turn(TURN_FUEL, 1 << 40);
    semio_framework_trace::reset_heap_peak_on_this_thread();
    let base = semio_framework_trace::retained_heap_bytes_on_this_thread();
    for _ in 0..HOUSE_SOLVE_TURNS_MAXIMUM {
        if child.stage == Fem3dNumericalStage::ReserveReactionRows { break; }
        let mut outcome = None;
        caller.turn(TEST_GRANT, |cx| { outcome = Some(child.step(&doc, &mut fields, &mut backing, freshness(19), operation, cx)); Ok(()) }).expect("original numerical turn");
        assert!(outcome.expect("the numerical turn ran").is_ok(), "the house solve faulted in {:?}", child.stage);
    }
    assert_eq!(child.stage, Fem3dNumericalStage::ReserveReactionRows, "the house reaches the end of its PCG solve");
    let peak = semio_framework_trace::peak_heap_bytes_on_this_thread() - base;
    let pcg = child.pcg.as_mut().expect("the solved PCG job");
    let order = pcg.solution().0.len();
    let (displacement, residual): (Vec<f64>, Vec<f64>) = (0..order).map(|index| { let scalar = pcg.visual_scalar(index).expect("solved scalar"); (scalar.displacement, scalar.residual) }).unzip();
    let progress = pcg.visual_progress();
    let matrix = pcg.take_completed_matrix().expect("the converged stiffness matrix");
    for _ in 0..20_000_000 { if close_with(&mut caller, &mut child, TEST_GRANT).0 { break; } }
    caller.retire(bank);
    (matrix, displacement, residual, (progress.0, progress.4), peak)
}

/// 🧮️ LAW: the House free system, assembled from the upper triangle and expanded to both triangles, is solved by PCG to the displacements a third-party sparse direct solver
/// (SciPy `spsolve`) computes from the very same matrix and right-hand side. The vector in `🏠️house-scipy` is language-agnostic: matrix checksums, right-hand side norm and sampled displacements.
/// Setting `FEM_DUMP_HOUSE_SYSTEM` to a path writes the system (CSR and `b = K x + r`) as JSON for `house-scipy-vector.py` to regenerate the vector.
#[test]
fn the_house_free_system_displacements_match_scipy_spsolve() {
    let (matrix, displacement, residual, _, _) = solved_house_system();
    let (indptr, indices, values): (Vec<u32>, Vec<u32>, Vec<f64>) = (matrix.indptr.iter().copied().collect(), matrix.indices.iter().copied().collect(), matrix.vals.iter().copied().collect());
    let rhs: Vec<f64> = (0..matrix.n).map(|row| (indptr[row] as usize..indptr[row + 1] as usize).map(|entry| values[entry] * displacement[indices[entry] as usize]).sum::<f64>() + residual[row]).collect();
    if let Ok(path) = std::env::var("FEM_DUMP_HOUSE_SYSTEM") {
        let list = |values: &mut dyn Iterator<Item = String>| values.collect::<Vec<_>>().join(",");
        let json = format!("{{\"order\":{},\"indptr\":[{}],\"indices\":[{}],\"values\":[{}],\"rhs\":[{}],\"displacement\":[{}]}}", matrix.n, list(&mut matrix.indptr.iter().map(|value| value.to_string())), list(&mut matrix.indices.iter().map(|value| value.to_string())), list(&mut matrix.vals.iter().map(|value| format!("{value:e}"))), list(&mut rhs.iter().map(|value| format!("{value:e}"))), list(&mut displacement.iter().map(|value| format!("{value:e}"))));
        std::fs::write(path, json).expect("house system dump");
    }
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🏠️house-scipy/🔣️.json")).expect("SciPy house vector");
    assert_eq!(matrix.n, fixture["order"].as_u64().unwrap() as usize);
    assert_eq!(matrix.entries_len(), fixture["entries"].as_u64().unwrap() as usize, "the assembled stiffness pattern is the one SciPy solved");
    let relative = |actual: f64, expected: f64| (actual - expected).abs() / expected.abs().max(1e-300);
    assert!(relative(matrix.vals.iter().sum::<f64>(), fixture["valueSum"].as_f64().unwrap()) <= 1e-9, "stiffness value sum");
    assert!(relative(matrix.vals.iter().map(|value| value.abs()).sum::<f64>(), fixture["absoluteValueSum"].as_f64().unwrap()) <= 1e-9, "stiffness absolute value sum");
    assert!(relative(rhs.iter().map(|value| value * value).sum::<f64>().sqrt(), fixture["rhsNorm"].as_f64().unwrap()) <= 1e-6, "right-hand side norm");
    let largest = displacement.iter().fold(0.0_f64, |largest, value| largest.max(value.abs()));
    assert!(relative(largest, fixture["maximumDisplacement"].as_f64().unwrap()) <= 1e-5, "maximum displacement {largest}");
    assert!(relative(displacement.iter().map(|value| value * value).sum::<f64>().sqrt(), fixture["displacementNorm"].as_f64().unwrap()) <= 1e-5, "displacement norm");
    let tolerance = fixture["tolerance"].as_f64().unwrap() * largest;
    for sample in fixture["samples"].as_array().unwrap() {
        let index = sample["index"].as_u64().unwrap() as usize;
        let expected = sample["displacement"].as_f64().unwrap();
        assert!((displacement[index] - expected).abs() <= tolerance, "displacement {index}: {} against SciPy {expected}", displacement[index]);
    }
}

/// 🧪️ A demo with no restrained degrees of freedom must report numerical nonconvergence within the interactive solve budget.
#[test]
fn unrestrained_demo_reports_pcg_nonconvergence() {
    let demo = Doc::new(semio_s_artifact_fem_3d_model::standards::v1::subsets::any::io::text::snapshot::fem3d_demo_snapshot().expect("demo"));
    let mut value = demo.to_reference();
    for support in &mut value.supports { support.fixed.clear(); }
    let doc = Doc::new(Fem3dSnapshot::from_reference(value).expect("unsupported demo"));
    let (terminal, turns, stages, failure) = settle(doc, Fem3dResultRequest::default(), 2_000);
    let expected = format!("{:?}", b"fem3d.numerical-pcg-unconverged".to_vec());
    assert!(!terminal && failure.as_ref().is_some_and(|fault| fault.contains(&expected)), "unsupported demo must report numerical nonconvergence in {turns} turns: {stages:?}, {failure:?}");
}

/// 🧪️ An unsupported static demo reports its missing restraints before meshing or solving.
#[test]
fn unsupported_static_demo_reports_missing_restraints() {
    let demo = Doc::new(semio_s_artifact_fem_3d_model::standards::v1::subsets::any::io::text::snapshot::fem3d_demo_snapshot().expect("demo"));
    let mut value = demo.to_reference();
    value.supports.clear();
    let doc = Doc::new(Fem3dSnapshot::from_reference(value).expect("unsupported demo"));
    let (terminal, turns, stages, failure) = settle(doc, Fem3dResultRequest::default(), 2_000);
    let expected = format!("{:?}", b"fem3d.numerical-unrestrained".to_vec());
    assert!(!terminal && failure.as_ref().is_some_and(|fault| fault.contains(&expected)) && !stages.contains_key("Pcg"), "unsupported static demo must fail before solving in {turns} turns: {stages:?}, {failure:?}");
}
/// 🎵️ A missing-support static guard does not refuse modal or buckling requests at admission.
#[test]
fn unsupported_eigen_requests_pass_static_restraint_guard() {
    for request in [Fem3dResultRequest { mode: Some(0), ..Default::default() }, Fem3dResultRequest { buckling: Some(0), ..Default::default() }] {
        let demo = Doc::new(semio_s_artifact_fem_3d_model::standards::v1::subsets::any::io::text::snapshot::fem3d_demo_snapshot().expect("demo"));
        let mut value = demo.to_reference();
        value.supports.clear();
        let doc = Doc::new(Fem3dSnapshot::from_reference(value).expect("unsupported demo"));
        let (_, _, stages, failure) = settle(doc, request, 1);
        assert!(failure.is_none(), "eigen request was refused at admission: {stages:?}, {failure:?}");
    }
}
