//! 🌬️ The block shift-invert solver reproduces SciPy `eigsh` on a seeded 3D pencil (language-agnostic vector `🌬️block-shift-invert`), orders with fill close to SuperLU's minimum degree and slices its work by budget.
use super::*;
use semio_s_fem_sparse::Coo;

fn corpus() -> serde_json::Value { serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🌬️block-shift-invert/🔣️.json")).expect("block shift-invert vector") }

fn matrix(order: usize, triplets: &serde_json::Value) -> Csr {
    let mut coo = Coo::new(order);
    let (rows, cols, values) = (triplets["rows"].as_array().unwrap(), triplets["cols"].as_array().unwrap(), triplets["values"].as_array().unwrap());
    for index in 0..rows.len() { coo.add(rows[index].as_u64().unwrap() as usize, cols[index].as_u64().unwrap() as usize, values[index].as_f64().unwrap()); }
    coo.to_csr()
}

fn drive(mut kernel: BlockEigen, slice: u64) -> (BlockEigen, usize) {
    let mut slices = 0;
    loop {
        slices += 1;
        if kernel.releasing() { while !kernel.release_step(usize::MAX).0 {} }
        let mut budget = slice;
        if kernel.advance(&mut budget) { return (kernel, slices); }
        assert!(slices < 5_000_000, "the kernel makes no progress in {:?}", kernel.phase());
    }
}

fn close(mut kernel: BlockEigen) { while !kernel.close_step(1 << 20).0 {} assert!(kernel.terminal_is_empty()); }

#[test]
fn modal_eigenvalues_match_scipy_eigsh_and_the_fill_is_close_to_superlu() {
    let corpus = corpus();
    let n = corpus["order"].as_u64().unwrap() as usize;
    let modes = corpus["modes"].as_u64().unwrap() as usize;
    let mass = corpus["mass"].as_array().unwrap();
    let mut slots = semio_s_fem_sparse::MountedScalarSlots::new();
    while !slots.admit_one(n, usize::MAX).expect("admitted").0 {}
    for value in mass { slots.push(value.as_f64().unwrap()).expect("slot"); }
    let kernel = BlockEigen::new(matrix(n, &corpus["stiffness"]), BlockRight::Diagonal(slots), modes, 400, 1e-6, usize::MAX, 7);
    let (kernel, slices) = drive(kernel, 50_000);
    assert!(kernel.fault().is_none() && kernel.converged(), "{:?}", kernel.fault());
    assert!(slices > 20, "the solve runs in work-budgeted slices, not one");
    assert!(kernel.workspaces_released(), "a finished solve owns the modes and no workspace");
    assert!((0..n).any(|equation| kernel.mode_scalar(0, equation).is_some_and(|(value, _)| value != 0.0)), "the first mode is still readable after the workspaces are freed");
    let expected = corpus["modal"].as_array().unwrap();
    let found = kernel.eigenvalues();
    for index in 0..modes { let reference = expected[index].as_f64().unwrap(); assert!((found[index] - reference).abs() / reference < 1e-6, "modal {index}: {} against eigsh {reference}", found[index]); }
    let superlu = corpus["superluFill"].as_u64().unwrap() as f64;
    assert!((kernel.factor_entries() as f64) < 1.6 * superlu, "fill {} against SuperLU minimum degree {superlu}", kernel.factor_entries());
    close(kernel);
}

#[test]
fn buckling_eigenvalues_of_an_indefinite_right_matrix_match_scipy_eigsh() {
    let corpus = corpus();
    let n = corpus["order"].as_u64().unwrap() as usize;
    let modes = corpus["modes"].as_u64().unwrap() as usize;
    let kernel = BlockEigen::new(matrix(n, &corpus["stiffness"]), BlockRight::General(matrix(n, &corpus["right"])), modes, 400, 1e-6, usize::MAX, 11);
    let (kernel, _) = drive(kernel, 1 << 20);
    assert!(kernel.fault().is_none() && kernel.converged(), "{:?} after {} iterations", kernel.fault(), kernel.iteration());
    assert!(kernel.workspaces_released(), "a finished buckling solve owns the modes and no workspace");
    let expected = corpus["buckling"].as_array().unwrap();
    let found = kernel.eigenvalues();
    assert!(found.len() >= expected.len());
    for (index, reference) in expected.iter().enumerate() { let reference = reference.as_f64().unwrap(); assert!((found[index] - reference).abs() / reference < 1e-6, "buckling {index}: {} against eigsh {reference}", found[index]); }
    close(kernel);
}

#[test]
fn a_right_matrix_without_entries_has_no_positive_spectrum_and_a_small_stiffness_is_solved_exactly() {
    let mut empty = Coo::new(30);
    empty.add(0, 0, 0.0);
    let mut stiffness = Coo::new(30);
    for index in 0..30 { stiffness.add(index, index, 2.0 + index as f64); }
    let kernel = BlockEigen::new(stiffness.to_csr(), BlockRight::General(empty.to_csr()), 1, 50, 1e-6, usize::MAX, 3);
    let (kernel, _) = drive(kernel, 1 << 16);
    assert!(kernel.converged() && kernel.positive_count() == 0 && kernel.right_is_empty());
    close(kernel);
    let mut stiffness = Coo::new(3);
    let mut right = Coo::new(3);
    for index in 0..3 { stiffness.add(index, index, 4.0 * (index + 1) as f64); right.add(index, index, 1.0); }
    let kernel = BlockEigen::new(stiffness.to_csr(), BlockRight::General(right.to_csr()), 2, 50, 1e-6, usize::MAX, 3);
    let (kernel, _) = drive(kernel, 1 << 16);
    assert!(kernel.converged());
    let found = kernel.eigenvalues();
    assert!((found[0] - 4.0).abs() < 1e-12 && (found[1] - 8.0).abs() < 1e-12, "{found:?}");
    close(kernel);
}

#[test]
fn a_factor_larger_than_the_admitted_storage_is_refused_and_an_indefinite_stiffness_is_a_pivot_fault() {
    let corpus = corpus();
    let n = corpus["order"].as_u64().unwrap() as usize;
    let refused = BlockEigen::new(matrix(n, &corpus["stiffness"]), BlockRight::General(matrix(n, &corpus["right"])), 2, 50, 1e-6, 1 << 16, 1);
    let (refused, _) = drive(refused, 1 << 20);
    assert_eq!(refused.fault(), Some(BlockFault::Storage));
    close(refused);
    let mut stiffness = Coo::new(4);
    for index in 0..4 { stiffness.add(index, index, if index == 2 { -1.0 } else { 3.0 }); }
    let mut right = Coo::new(4);
    for index in 0..4 { right.add(index, index, 1.0); }
    let indefinite = BlockEigen::new(stiffness.to_csr(), BlockRight::General(right.to_csr()), 1, 50, 1e-6, usize::MAX, 1);
    let (indefinite, _) = drive(indefinite, 1 << 16);
    assert_eq!(indefinite.fault(), Some(BlockFault::Pivot));
    close(indefinite);
}

#[test]
fn the_cold_one_shot_drive_matches_scipy_eigsh_for_modal_and_buckling_and_equals_the_sliced_job() {
    let corpus = corpus();
    let n = corpus["order"].as_u64().unwrap() as usize;
    let modes = corpus["modes"].as_u64().unwrap() as usize;
    let stiffness = matrix(n, &corpus["stiffness"]);
    let mut mass = Coo::new(n);
    for (index, value) in corpus["mass"].as_array().unwrap().iter().enumerate() { mass.add(index, index, value.as_f64().unwrap()); }
    let (modal, buckling) = (block_eigen_within(&stiffness, &mass.to_csr(), RightDefiniteness::Semidefinite, modes, 400, 1e-6).expect("cold modal"), block_eigen_within(&stiffness, &matrix(n, &corpus["right"]), RightDefiniteness::Indefinite, modes, 400, 1e-6).expect("cold buckling"));
    for (found, expected) in [(&modal, &corpus["modal"]), (&buckling, &corpus["buckling"])] {
        assert_eq!(found.vectors.len(), found.values.len());
        for (value, reference) in found.values.iter().zip(expected.as_array().unwrap()) { let reference = reference.as_f64().unwrap(); assert!((value - reference).abs() / reference < 1e-6, "cold {value} against eigsh {reference}"); }
        for vector in &found.vectors { assert!((0..n).map(|row| vector.get(row).abs()).fold(0.0, f64::max) - 1.0 < 1e-12, "unit maximum"); }
    }
    let sliced = drive(BlockEigen::new(stiffness.clone(), BlockRight::General(matrix(n, &corpus["right"])), modes, 400, 1e-6, usize::MAX, COLD_EIGEN_SEED), 50_000).0;
    assert_eq!(sliced.eigenvalues().into_iter().take(modes).collect::<Vec<_>>(), buckling.values, "a one-shot drive is the same job as the sliced one");
}
