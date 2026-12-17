//! ❄️ The cold, one-shot drive of the block shift-invert kernel: the same job the mounted analyses run under host turns, run to its end without a host.

use super::*;

/// 🌱 The seed of the cold block, so a cold solve replays bit for bit.
pub const COLD_EIGEN_SEED: u64 = 1;

/// 🎯️ The relative pair residual a cold outcome solve must meet.
pub const BLOCK_DEFAULT_TOLERANCE: f64 = 1e-6;

/// 🔭 Work one cold slice runs before the loop looks at the kernel again.
const COLD_SLICE_WORK: u64 = 1 << 20;

/// 🧱️ What the caller knows about the right matrix `B`: a positive semidefinite one (a mass matrix) needs no shift, an indefinite one (a geometric stiffness) gets the spectral shift that ranks positive modes above negative ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RightDefiniteness {
    Semidefinite,
    Indefinite,
}

/// 📐️ The lowest positive eigenpairs of a generalized eigenproblem, ascending by value; each vector is scaled to unit maximum.
#[derive(Clone, Debug, PartialEq)]
pub struct EigenPairs {
    pub values: Vec<f64>,
    pub vectors: Vec<VecD>,
}

/// 🚧️ The eigen solve stopped at its iteration bound with `residual` as the worst relative pair residual still above the tolerance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EigenStalled {
    pub iterations: usize,
    pub residual: f64,
}

/// 🚫️ Why a cold eigen solve returned no pairs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ColdEigenFault {
    Stalled(EigenStalled),
    Refused(BlockFault),
}

fn cold_kernel(stiffness: &Csr, right: &Csr, definiteness: RightDefiniteness, modes: usize, max_iterations: usize, tolerance: f64) -> BlockEigen {
    let mut kernel = BlockEigen::new(stiffness.clone(), match definiteness { RightDefiniteness::Semidefinite => BlockRight::Semidefinite(right.clone()), RightDefiniteness::Indefinite => BlockRight::General(right.clone()) }, modes, max_iterations, tolerance, usize::MAX, COLD_EIGEN_SEED);
    loop {
        if kernel.releasing() { while !kernel.release_step(usize::MAX).0 {} }
        let mut budget = COLD_SLICE_WORK;
        if kernel.advance(&mut budget) { return kernel; }
    }
}

/// 🎯️ The lowest positive eigenpairs of `Kφ = λBφ` (`K` positive definite, `B` symmetric of the declared `definiteness`, both full) to the relative pair `tolerance` within `max_iterations`: a typed [`ColdEigenFault`] replaces a panic when the bound is reached or the pencil is refused. Fewer than `modes` pairs come back when the pencil has fewer positive eigenvalues. See [`BlockEigenJob`] for the mounted form and [SciPy `eigsh`](https://docs.scipy.org/doc/scipy/reference/generated/scipy.sparse.linalg.eigsh.html) for the third-party reference.
pub fn block_eigen_within(stiffness: &Csr, right: &Csr, definiteness: RightDefiniteness, modes: usize, max_iterations: usize, tolerance: f64) -> Result<EigenPairs, ColdEigenFault> {
    let kernel = cold_kernel(stiffness, right, definiteness, modes, max_iterations, tolerance);
    if let Some(fault) = kernel.fault() { return Err(ColdEigenFault::Refused(fault)); }
    if !kernel.converged() { return Err(ColdEigenFault::Stalled(EigenStalled { iterations: kernel.iteration() + 1, residual: kernel.worst_residual() })); }
    let values = kernel.eigenvalues();
    let vectors = (0..values.len().min(modes)).map(|mode| VecD::from_vec(kernel.mode_vector(mode).unwrap_or_default())).collect();
    Ok(EigenPairs { values: values.into_iter().take(modes).collect(), vectors })
}

/// 🧭️ The typed outcome the cold solve reaches for `index`, the pure reference of what the mounted job reports; `geometric` names a buckling pencil.
pub fn block_eigen_outcome(stiffness: &Csr, right: &Csr, definiteness: RightDefiniteness, modes: usize, max_iterations: usize, index: usize, geometric: bool) -> EigenOutcome {
    cold_kernel(stiffness, right, definiteness, modes, max_iterations, BLOCK_DEFAULT_TOLERANCE).outcome(index, geometric)
}
