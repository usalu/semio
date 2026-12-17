//! 🎯️ The direct static solve reproduces SciPy `spsolve` on a seeded renumbered 3D system (language-agnostic vector `🎯️direct-static`), orders with fill close to SuperLU's, reports its residual and closes every owner.
use super::*;
use semio_s_fem_sparse::{Coo, StaticSolution};

fn corpus() -> serde_json::Value { serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🎯️direct-static/🔣️.json")).expect("direct static vector") }

fn slots(values: &[f64]) -> MountedScalarSlots {
    let mut slots = MountedScalarSlots::new();
    while !slots.admit_one(values.len(), usize::MAX).expect("admitted").0 {}
    for value in values { slots.push(*value).expect("slot"); }
    slots
}

fn system(corpus: &serde_json::Value) -> (Csr, Vec<f64>) {
    let n = corpus["order"].as_u64().unwrap() as usize;
    let (rows, cols, values) = (corpus["rows"].as_array().unwrap(), corpus["cols"].as_array().unwrap(), corpus["values"].as_array().unwrap());
    let mut coo = Coo::new(n);
    for index in 0..rows.len() { coo.add(rows[index].as_u64().unwrap() as usize, cols[index].as_u64().unwrap() as usize, values[index].as_f64().unwrap()); }
    (coo.to_csr(), corpus["rhs"].as_array().unwrap().iter().map(|value| value.as_f64().unwrap()).collect())
}

fn drive(mut kernel: DirectSolve, slice: u64) -> (DirectSolve, usize) {
    let mut slices = 0;
    loop {
        slices += 1;
        let mut budget = slice;
        if kernel.advance(&mut budget) { return (kernel, slices); }
        assert!(slices < 5_000_000, "the kernel makes no progress in {:?}", kernel.phase());
    }
}

fn close(mut kernel: DirectSolve) { while !kernel.close_step(1 << 20).0 {} assert!(kernel.terminal_is_empty()); }

#[test]
fn the_solution_matches_scipy_spsolve_entry_by_entry_and_the_fill_is_close_to_superlu() {
    let corpus = corpus();
    let (matrix, rhs) = system(&corpus);
    let (kernel, slices) = drive(DirectSolve::new(matrix, slots(&rhs), 1e-8, usize::MAX), 20_000);
    assert!(kernel.fault().is_none() && kernel.converged(), "{:?}", kernel.fault());
    assert!(slices > 20, "the solve runs in work-budgeted slices, not one");
    let expected = corpus["solution"].as_array().unwrap();
    let scale = expected.iter().map(|value| value.as_f64().unwrap().abs()).fold(0.0, f64::max);
    for (index, reference) in expected.iter().enumerate() {
        let reference = reference.as_f64().unwrap();
        assert!((kernel.displacement(index).unwrap() - reference).abs() <= 1e-10 * scale, "x[{index}] {} against spsolve {reference}", kernel.displacement(index).unwrap());
    }
    assert!(kernel.relative_residual() < 1e-12, "{}", kernel.relative_residual());
    let superlu = corpus["superluFill"].as_u64().unwrap() as f64;
    assert!((kernel.factor_entries() as f64) < 1.6 * superlu, "fill {} against SuperLU minimum degree {superlu}", kernel.factor_entries());
    close(kernel);
}

#[test]
fn the_residual_rows_are_b_minus_kx_and_the_stiffness_returns_for_the_modal_handoff() {
    let corpus = corpus();
    let (matrix, rhs) = system(&corpus);
    let reference = matrix.clone();
    let (mut kernel, _) = drive(DirectSolve::new(matrix, slots(&rhs), 1e-8, usize::MAX), 1 << 22);
    for row in (0..kernel.order()).step_by(37) {
        let mut product = 0.0;
        for entry in reference.indptr(row).unwrap() as usize..reference.indptr(row + 1).unwrap() as usize { product += reference.value(entry).unwrap() * kernel.displacement(reference.index(entry).unwrap() as usize).unwrap(); }
        assert!((kernel.residual_row(row).unwrap() - (rhs[row] - product)).abs() < 1e-12, "row {row}");
    }
    let returned = kernel.take_completed_matrix().expect("stiffness returned once converged");
    assert_eq!((returned.n, returned.entries_len()), (reference.n, reference.entries_len()));
    assert!(kernel.take_completed_matrix().is_none());
    let mut returned = returned;
    while !returned.close_step(1 << 20).0 {}
    close(kernel);
}

#[test]
fn the_trait_object_reports_the_same_figures_as_the_job() {
    let mut coo = Coo::new(3);
    for index in 0..3 { coo.add(index, index, 2.0 + index as f64); }
    let mut job = DirectSolveJob::new(coo.to_csr(), slots(&[2.0, 6.0, 12.0]), 1e-8, usize::MAX);
    let mut budget = 1 << 20;
    assert!(job.kernel_advance_for_test(&mut budget));
    let solution: &mut dyn StaticSolution = &mut job;
    let scalar = solution.visual_scalar(2).expect("scalar");
    assert!((scalar.displacement - 3.0).abs() < 1e-14 && scalar.residual.abs() < 1e-14 && (scalar.reaction + scalar.residual).abs() == 0.0);
    let (phase, phases, residual, tolerance, converged) = solution.visual_progress();
    assert!(phase == phases && residual < tolerance && converged);
    assert!(solution.visual_scalar(3).is_none());
}

#[test]
fn a_singular_system_faults_with_a_pivot_and_a_fill_beyond_the_storage_with_storage() {
    let mut coo = Coo::new(2);
    coo.add(0, 0, 1.0); coo.add(0, 1, 1.0); coo.add(1, 0, 1.0); coo.add(1, 1, 1.0);
    let (kernel, _) = drive(DirectSolve::new(coo.to_csr(), slots(&[1.0, 1.0]), 1e-8, usize::MAX), 1 << 16);
    assert_eq!((kernel.fault(), kernel.converged()), (Some(DirectFault::Pivot), false));
    close(kernel);
    let (matrix, rhs) = system(&corpus());
    let (kernel, _) = drive(DirectSolve::new(matrix, slots(&rhs), 1e-8, 1 << 10), 1 << 22);
    assert_eq!(kernel.fault(), Some(DirectFault::Storage));
    close(kernel);
    let mut coo = Coo::new(2);
    coo.add(0, 0, 1.0); coo.add(1, 1, f64::NAN);
    let (kernel, _) = drive(DirectSolve::new(coo.to_csr(), slots(&[1.0, 1.0]), 1e-8, usize::MAX), 1 << 16);
    assert_eq!(kernel.fault(), Some(DirectFault::Input));
    close(kernel);
}

#[test]
fn storage_refusal_returns_both_original_inputs_exactly_once() {
    let (matrix, rhs) = system(&corpus());
    let expected = (matrix.n, matrix.entries_len());
    let mut job = DirectSolveJob::new(matrix, slots(&rhs), 1e-8, 1);
    assert!(job.take_storage_rejected_inputs().is_none());
    let mut finished = false;
    for _ in 0..1000 {
        if job.kernel_advance_for_test(&mut (1 << 22)) { finished = true; break; }
    }
    assert!(finished);
    assert_eq!(job.kernel().fault(), Some(DirectFault::Storage));
    let (mut matrix, mut input) = job.take_storage_rejected_inputs().expect("both original inputs");
    assert_eq!((matrix.n, matrix.entries_len()), expected);
    assert_eq!((0..input.len()).map(|index| input.get(index).unwrap()).collect::<Vec<_>>(), rhs);
    assert!(job.take_storage_rejected_inputs().is_none());
    assert!(job.terminal_is_empty());
    while !job.close_step(1 << 20).0 {}
    assert!(job.terminal_is_empty());
    while !matrix.close_step(1 << 20).0 {}
    while !input.close_step(1 << 20).0 {}
}

#[test]
fn a_zero_right_hand_side_solves_to_zero_and_a_mismatched_one_is_refused() {
    let mut coo = Coo::new(4);
    for index in 0..4 { coo.add(index, index, 1.0 + index as f64); }
    let matrix = coo.to_csr();
    let (kernel, _) = drive(DirectSolve::new(matrix.clone(), slots(&[0.0; 4]), 1e-8, usize::MAX), 1 << 16);
    assert!(kernel.converged() && (0..4).all(|row| kernel.displacement(row) == Some(0.0)));
    close(kernel);
    let (kernel, _) = drive(DirectSolve::new(matrix, slots(&[1.0; 3]), 1e-8, usize::MAX), 1 << 16);
    assert_eq!(kernel.fault(), Some(DirectFault::Input));
    close(kernel);
}

#[test]
fn a_system_without_free_equations_is_solved_at_once() {
    let (kernel, _) = drive(DirectSolve::new(Coo::new(0).to_csr(), slots(&[]), 1e-8, usize::MAX), 1 << 10);
    assert!(kernel.converged() && kernel.fault().is_none() && kernel.relative_residual() == 0.0 && kernel.displacement(0).is_none());
    close(kernel);
}
