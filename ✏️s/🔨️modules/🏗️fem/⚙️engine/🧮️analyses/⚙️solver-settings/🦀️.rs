//! ⚙️ Typed solver settings and the progress an analysis reports while it solves.

use super::*;

// #region 🔖️SolverSettings
/// 🔀️ How the free-free stiffness system is solved: the shared sparse LDLT factor, or preconditioned conjugate gradients.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SolverKind {
    #[default]
    Direct,
    Iterative,
}

/// 🧮️ The preconditioner of the iterative solver: the diagonal, or one symmetric Gauss-Seidel sweep pair (SSOR with relaxation one).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PreconditionerKind {
    Jacobi,
    #[default]
    Ssor,
}

impl PreconditionerKind {
    pub(super) fn pcg(self) -> PcgPreconditioner {
        match self {
            Self::Jacobi => PcgPreconditioner::Jacobi,
            Self::Ssor => PcgPreconditioner::SymmetricGaussSeidel,
        }
    }
}

/// 🎛️ Every numerical knob of the analyses; `Default` is the document default (direct solve, SSOR, `1e-8` and `10000` for PCG, residual gate `1e-6`, eigen tolerance `1e-6` within `30` iterations).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SolverSettings {
    pub solver: SolverKind,
    pub tolerance: f64,
    pub max_iterations: usize,
    pub preconditioner: PreconditionerKind,
    pub residual_limit: f64,
    pub eigen_tolerance: f64,
    pub eigen_max_iterations: usize,
}

impl Default for SolverSettings {
    fn default() -> Self {
        Self { solver: SolverKind::Direct, tolerance: 1e-8, max_iterations: 10_000, preconditioner: PreconditionerKind::Ssor, residual_limit: 1e-6, eigen_tolerance: 1e-6, eigen_max_iterations: 30 }
    }
}
// #endregion 🔖️SolverSettings

// #region 🔖️SolveProgress
/// 📡️ One progress report of a running analysis: the job stage, and for iterative solves the iteration and its relative residual.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FemSolveProgress {
    pub stage: FemJobStage,
    pub case: usize,
    pub cases: usize,
    pub iteration: usize,
    pub iteration_limit: usize,
    pub residual: f64,
}

/// 🛑️ The observer of a running analysis; returning `false` cancels it with `FemError::Cancelled`.
pub type SolveObserver<'a> = &'a mut dyn FnMut(FemSolveProgress) -> bool;
// #endregion 🔖️SolveProgress
