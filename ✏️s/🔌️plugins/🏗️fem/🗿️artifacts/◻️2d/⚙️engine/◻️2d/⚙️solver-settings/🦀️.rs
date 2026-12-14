//! ⚙️ The document's analysis settings resolved into the numerical knobs of the analyses engine and the plane idealisation of the continuum elements: the one place the solver, its preconditioner and tolerances, the eigen limits and the formulation leave the document.
//!
//! 🔗️ Contract: `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️13/FULLY-CONTROLLABLE-FEM-MESHING-AND-FULL-FEATURED-ANALYSIS/gap-analysis-and-contract.md`, "FemAnalysisSettings gains these fields".

use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshot;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::{FemFormulation, FemPreconditioner, FemSolver};
use semio_s_fem_analyses::{PreconditionerKind, SolverKind, SolverSettings};
use semio_s_fem_elements2d::PlaneKind;

/// ⚙️ Converts the analysis settings of a document, defaults filled in, into the engine's [`SolverSettings`]: every analysis of the bridge and of the mounted jobs takes exactly this value.
pub fn solver_settings(doc: &Fem2dSnapshot) -> SolverSettings {
    SolverSettings {
        solver: match doc.analysis.solver() {
            FemSolver::Direct => SolverKind::Direct,
            FemSolver::Iterative => SolverKind::Iterative,
        },
        tolerance: doc.analysis.tolerance(),
        max_iterations: doc.analysis.max_iterations(),
        preconditioner: match doc.analysis.preconditioner() {
            FemPreconditioner::Jacobi => PreconditionerKind::Jacobi,
            FemPreconditioner::Ssor => PreconditionerKind::Ssor,
        },
        residual_limit: doc.analysis.residual_limit(),
        eigen_tolerance: doc.analysis.eigen_tolerance(),
        eigen_max_iterations: doc.analysis.eigen_max_iterations(),
    }
}

/// 🧱️ The plane idealisation every region element of the document is built with.
pub fn plane_kind(doc: &Fem2dSnapshot) -> PlaneKind {
    match doc.analysis.formulation() {
        FemFormulation::PlaneStress => PlaneKind::Stress,
        FemFormulation::PlaneStrain => PlaneKind::Strain,
    }
}
