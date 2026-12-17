//! 🎯️ Laws of the direct static solve of the mounted numerical child: it reproduces the iterative solve on the Demo and the House, settles within a measured turn budget, faults typed on a mechanism and closes every owner. See [`semio_s_fem_sparse_subspace::DirectSolveJob`].

use super::*;
use semio_framework_job::Generation;
use semio_framework_job::OperationId;
use semio_framework_job::RevisionId;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemSolver;

/// 🔀️ `doc` with the solver of its analysis settings replaced; `tolerance` replaces the iterative tolerance when given.
fn with_solver(doc: &Doc, solver: FemSolver, tolerance: Option<f64>) -> Doc {
    let mut value = doc.to_reference();
    value.analysis.solver = Some(solver);
    if tolerance.is_some() { value.analysis.tolerance = tolerance; }
    Doc::new(Fem3dSnapshot::from_reference(value).expect("document with the chosen solver"))
}

fn demo() -> Doc { Doc::new(semio_s_artifact_fem_3d_model::standards::v1::subsets::any::io::text::snapshot::fem3d_demo_snapshot().expect("demo")) }

fn house() -> Doc {
    Doc::new(semio_s_artifact_fem_3d_model::standards::v1::subsets::any::io::text::snapshot::parse_dsl(include_str!("../../../../../🖼️assets/🏠️house/🗣️.dsl.semio")).expect("house parses"))
}

/// ⏱️ One drive of the production numerical child: turns and wall time per stage, the solved displacements and the figures of the end of the static solve.
struct Run {
    terminal: bool,
    turns: usize,
    close_turns: usize,
    peak_heap: isize,
    failure: Option<String>,
    stages: Vec<(String, usize, u128)>,
    displacements: Vec<f64>,
    residual: f64,
}

impl Run {
    fn solve_turns(&self) -> usize { self.stages.iter().filter(|entry| matches!(entry.0.as_str(), "BeginSolve" | "PreparePcg" | "Pcg" | "Direct")).map(|entry| entry.1).sum() }
    fn solve_millis(&self) -> u128 { self.stages.iter().filter(|entry| matches!(entry.0.as_str(), "BeginSolve" | "PreparePcg" | "Pcg" | "Direct")).map(|entry| entry.2).sum::<u128>() / 1000 }
}

fn run(doc: &Doc, request: Fem3dResultRequest, limit: usize) -> Run {
    run_with_direct_storage(doc, request, limit, semio_s_fem_analyses_model::MOUNTED_EIGEN_OWNER_BYTES)
}

fn run_with_direct_storage(doc: &Doc, request: Fem3dResultRequest, limit: usize, direct_storage_bytes: usize) -> Run {
    let operation = semio_framework_job::Operation::new(OperationId(13), RevisionId(11), Generation(19), 23);
    let mut child = Fem3dNumericalChild::new();
    child.direct_storage_bytes = direct_storage_bytes;
    child.request = request;
    let mut backing = Fem3dBackingCredit::new();
    let mut fields = Fem3dSolverView::new(freshness(19), doc.nodes.len());
    let bank = semio_s_fem_receiving::testkit::numerical_stock();
    let mut caller = semio_framework_job::OriginalJobFixtureCaller::admit(operation.operation, operation.generation, bank, || Some(1000), 1 << 40, 1 << 40);
    caller.renew_each_turn(100_000, 1 << 40);
    semio_framework_trace::reset_heap_peak_on_this_thread();
    let base = semio_framework_trace::retained_heap_bytes_on_this_thread();
    let (mut terminal, mut failure, mut turns) = (false, None, 0usize);
    let (mut stages, mut displacements, mut residual): (Vec<(String, usize, u128)>, Vec<f64>, f64) = (Vec::new(), Vec::new(), f64::NAN);
    while turns < limit && !terminal && failure.is_none() {
        turns += 1;
        let (name, started) = (format!("{:?}", child.stage), std::time::Instant::now());
        let mut outcome = None;
        caller.turn(TEST_GRANT, |cx| { outcome = Some(child.step(doc, &mut fields, &mut backing, freshness(19), operation, cx)); Ok(()) }).expect("original numerical turn");
        let elapsed = started.elapsed().as_micros();
        match stages.iter_mut().find(|entry| entry.0 == name) { Some(entry) => { entry.1 += 1; entry.2 += elapsed; } None => stages.push((name, 1, elapsed)) }
        match outcome.expect("the numerical turn ran") { Ok(done) => terminal = done, Err(fault) => failure = Some(format!("{:?}: {fault:?}", child.stage)) }
        if displacements.is_empty() && child.stage == Fem3dNumericalStage::ReserveReactionRows {
            displacements = (0..).map_while(|index| child.solved_scalar(index).map(|scalar| scalar.displacement)).collect();
            residual = child.solution().map_or(f64::NAN, |solution| solution.visual_progress().2);
        }
    }
    let peak_heap = semio_framework_trace::peak_heap_bytes_on_this_thread() - base;
    let mut close_turns = 0usize;
    while close_turns < 20_000_000 { close_turns += 1; if close_with(&mut caller, &mut child, TEST_GRANT).0 { break; } }
    assert!(child.terminal_is_empty(), "the child closes to its exact terminal");
    caller.retire(bank);
    Run { terminal, turns, close_turns, peak_heap, failure, stages, displacements, residual }
}

/// ✅ The largest entrywise difference of two displacement vectors relative to the largest displacement.
fn relative_difference(left: &[f64], right: &[f64]) -> f64 {
    assert_eq!(left.len(), right.len(), "both solves free the same equations");
    let scale = right.iter().fold(0.0_f64, |largest, value| largest.max(value.abs())).max(1e-300);
    left.iter().zip(right).fold(0.0_f64, |largest, (a, b)| largest.max((a - b).abs())) / scale
}

/// 📏️ Per-stage turns and wall milliseconds of the static solve, Direct against Iterative, on the Demo and the House (printed for the ticket).
#[test]
#[ignore]
fn ws38_direct_versus_iterative_profile() {
    for (name, doc) in [("demo", demo()), ("house", house())] {
        for (kind, solver) in [("direct", FemSolver::Direct), ("iterative", FemSolver::Iterative)] {
            let run = run(&with_solver(&doc, solver, None), Fem3dResultRequest::default(), 400_000);
            eprintln!("[WS38] {name} {kind}: terminal {} turns {} close {} heap {} MiB solve turns {} solve {} ms fault {:?}", run.terminal, run.turns, run.close_turns, run.peak_heap >> 20, run.solve_turns(), run.solve_millis(), run.failure);
            for (stage, count, micros) in &run.stages { eprintln!("[WS38] {name} {kind} {stage}: {count} turns {} ms", micros / 1000); }
        }
    }
}

/// 🎯️ LAW: the direct and the iterative static solve free the same equations and compute the same displacements, to `1e-8` of the largest displacement, on the Demo; the iterative one is run to `1e-12`.
#[test]
fn direct_and_iterative_displacements_agree_on_the_demo() {
    let direct = run(&with_solver(&demo(), FemSolver::Direct, None), Fem3dResultRequest::default(), 2_000);
    let iterative = run(&with_solver(&demo(), FemSolver::Iterative, Some(1e-12)), Fem3dResultRequest::default(), 4_000);
    assert!(direct.terminal && direct.failure.is_none() && iterative.terminal && iterative.failure.is_none(), "{:?} {:?}", direct.failure, iterative.failure);
    assert!(!direct.displacements.is_empty() && direct.residual < 1e-9, "direct residual {}", direct.residual);
    let difference = relative_difference(&direct.displacements, &iterative.displacements);
    assert!(difference < 1e-8, "direct against iterative: {difference}");
    assert!(direct.stages.iter().any(|entry| entry.0 == "Direct") && !direct.stages.iter().any(|entry| entry.0 == "Pcg"));
    assert!(iterative.stages.iter().any(|entry| entry.0 == "Pcg") && !iterative.stages.iter().any(|entry| entry.0 == "Direct"));
}

/// 🔄 Storage refusal resumes the mounted solve using the same numerical system.
#[test]
fn the_mounted_direct_solve_reuses_its_system_after_storage_refusal() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️storage-fallback.json")).unwrap();
    let tolerance = fixture["referenceTolerance"].as_f64().unwrap();
    let direct = with_solver(&demo(), FemSolver::Direct, Some(tolerance));
    let iterative = with_solver(&demo(), FemSolver::Iterative, Some(tolerance));
    let fallback = run_with_direct_storage(&direct, Fem3dResultRequest::default(), 4_000, fixture["directStorageBytes"].as_u64().unwrap() as usize);
    let reference = run(&iterative, Fem3dResultRequest::default(), 4_000);
    assert!(fallback.terminal && reference.terminal, "{:?} {:?}", fallback.failure, reference.failure);
    let mut stages = fallback.stages.iter();
    for stage in fixture["requiredStages"].as_array().unwrap() {
        let expected = stage.as_str().unwrap();
        assert!(stages.any(|entry| entry.0 == expected), "missing {expected} in {:?}", fallback.stages);
    }
    assert!(fallback.residual < fixture["maximumRelativeResidual"].as_f64().unwrap());
    assert!(relative_difference(&fallback.displacements, &reference.displacements) < fixture["relativeDisplacementTolerance"].as_f64().unwrap());
}

/// 🎯️ LAW: the same on the House (65 073 equations, release build): direct against the iterative solve run to `1e-12`, `1e-8` of the largest displacement.
#[test]
fn direct_and_iterative_displacements_agree_on_the_house() {
    let direct = run(&with_solver(&house(), FemSolver::Direct, None), Fem3dResultRequest::default(), 100_000);
    let iterative = run(&with_solver(&house(), FemSolver::Iterative, Some(1e-12)), Fem3dResultRequest::default(), 400_000);
    assert!(direct.terminal && direct.failure.is_none() && iterative.terminal && iterative.failure.is_none(), "{:?} {:?}", direct.failure, iterative.failure);
    assert!(direct.residual < 1e-9, "direct residual {}", direct.residual);
    let difference = relative_difference(&direct.displacements, &iterative.displacements);
    assert!(difference < 1e-8, "direct against iterative: {difference}");
}

/// ⏱️ LAW: the House static solve with the direct solver settles within a measured turn budget, closes within a measured close budget and stays within the heap budget; the iterative solve keeps its own, larger budget.
#[test]
fn the_house_direct_static_solve_settles_within_a_measured_turn_budget() {
    let direct = run(&with_solver(&house(), FemSolver::Direct, None), Fem3dResultRequest::default(), HOUSE_DIRECT_SOLVE_TURNS_MAXIMUM + 1);
    eprintln!("[WS38] house direct turns {} (solve {}) close {} heap {}", direct.turns, direct.solve_turns(), direct.close_turns, direct.peak_heap);
    assert!(direct.terminal && direct.failure.is_none(), "{:?}", (direct.turns, &direct.failure));
    assert!(direct.turns <= HOUSE_DIRECT_SOLVE_TURNS_MAXIMUM, "{} solve turns", direct.turns);
    assert!(direct.close_turns <= HOUSE_DIRECT_CLOSE_TURNS_MAXIMUM, "{} close turns", direct.close_turns);
    assert!(direct.peak_heap <= HOUSE_DIRECT_PEAK_HEAP_BYTES_MAXIMUM, "{} peak heap bytes", direct.peak_heap);
}

/// ⏱️ LAW: the House iterative solve still settles within the budget it had before the direct solver became the default.
#[test]
fn the_house_iterative_static_solve_settles_within_its_turn_budget() {
    let iterative = run(&with_solver(&house(), FemSolver::Iterative, None), Fem3dResultRequest::default(), HOUSE_ITERATIVE_SOLVE_TURNS_MAXIMUM + 1);
    assert!(iterative.terminal && iterative.failure.is_none(), "{:?}", (iterative.turns, &iterative.failure));
    assert!(iterative.turns <= HOUSE_ITERATIVE_SOLVE_TURNS_MAXIMUM && iterative.close_turns <= HOUSE_ITERATIVE_CLOSE_TURNS_MAXIMUM && iterative.peak_heap <= HOUSE_ITERATIVE_PEAK_HEAP_BYTES_MAXIMUM, "{:?}", (iterative.turns, iterative.close_turns, iterative.peak_heap));
}

/// 🧪️ LAW: a demo with no restrained degree of freedom is a mechanism: the direct solve ends with a typed pivot fault, where the iterative one reports its nonconvergence.
#[test]
fn an_unrestrained_demo_faults_with_a_pivot_under_the_direct_solver() {
    let mut value = demo().to_reference();
    for support in &mut value.supports { support.fixed.clear(); }
    let doc = Doc::new(Fem3dSnapshot::from_reference(value).expect("unsupported demo"));
    let direct = run(&with_solver(&doc, FemSolver::Direct, None), Fem3dResultRequest::default(), 2_000);
    let expected = format!("{:?}", b"fem3d.numerical-direct-pivot".to_vec());
    assert!(!direct.terminal && direct.failure.as_ref().is_some_and(|fault| fault.contains(&expected)), "{:?}", direct.failure);
}

/// ⏱️ House budgets of the iterative solve (constant clock, release build, 15 percent over the measurement): 27 689 turns of which 19 714 are the solve, 880 close turns, 140 MiB peak heap.
const HOUSE_ITERATIVE_SOLVE_TURNS_MAXIMUM: usize = 31_900;
const HOUSE_ITERATIVE_CLOSE_TURNS_MAXIMUM: usize = 1_010;
const HOUSE_ITERATIVE_PEAK_HEAP_BYTES_MAXIMUM: isize = 161 << 20;
/// ⏱️ House budgets of the direct solve (same clock, 15 percent over the measurement): 9 086 turns of which 1 111 are the solve, 126 close turns, 172 MiB peak heap.
const HOUSE_DIRECT_SOLVE_TURNS_MAXIMUM: usize = 10_500;
const HOUSE_DIRECT_CLOSE_TURNS_MAXIMUM: usize = 145;
const HOUSE_DIRECT_PEAK_HEAP_BYTES_MAXIMUM: isize = 198 << 20;
