//! ⚙️ The document's analysis settings resolved into the numerical knobs of the analyses engine: the one place the solver, its preconditioner and tolerances, the eigen limits leave the document.
//!
//! 🔗️ Contract: `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️13/FULLY-CONTROLLABLE-FEM-MESHING-AND-FULL-FEATURED-ANALYSIS/gap-analysis-and-contract.md`, "FemAnalysisSettings gains these fields".

use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshot;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::{FemPreconditioner, FemSolver};
use semio_s_fem_analyses::{PreconditionerKind, SolverKind, SolverSettings};

/// ⚙️ Converts the analysis settings of a document, defaults filled in, into the engine's [`SolverSettings`]: every analysis of the bridge and of the mounted jobs takes exactly this value.
pub fn solver_settings(doc: &Fem3dSnapshot) -> SolverSettings {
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
