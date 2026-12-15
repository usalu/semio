//! 🎛️ `s.wfc.grid2d` mutation — `ChangeSolver`: replaces the persisted solver settings (observation
//! heuristic, backtrack budget, restart schedule, attempt budget) the solve inference and the
//! interactive fill both map to the engine's job configuration. PERSISTED snapshot state, authored
//! ONLY here — never ambient — so the solve inference's `DepHash` caching stays sound.

use crate::diff::Grid2dDiff;
use crate::schema::snapshot::*;
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️ChangeSolver
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct ChangeSolver {
    pub heuristic: WfcHeuristic2d,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub max_backtracks: Option<u64>,
    pub restart: WfcRestart2d,
    pub max_attempts: u32,
}

impl ChangeSolver {
    /// ⚙️ The settings this mutation installs.
    pub fn settings(&self) -> WfcSolver2d {
        WfcSolver2d { heuristic: self.heuristic, max_backtracks: self.max_backtracks, restart: self.restart, max_attempts: self.max_attempts }
    }
}

impl From<WfcSolver2d> for ChangeSolver {
    fn from(solver: WfcSolver2d) -> Self {
        Self { heuristic: solver.heuristic, max_backtracks: solver.max_backtracks, restart: solver.restart, max_attempts: solver.max_attempts }
    }
}

/// 🏗️ Builder — wraps the payload in its dispatch variant.
pub fn change_solver<Op>(solver: WfcSolver2d) -> Op
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::change_solver::ChangeSolver>,
{
    Op::from(ChangeSolver::from(solver))
}

impl<Op> MutationKind<Grid2dSnapshot, Op> for ChangeSolver
where
    Op: protocol::Mutation<Grid2dSnapshot, Diff = Grid2dDiff> + From<ChangeSolver>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "change", entity: "solver", kind: "change-solver", record: "ChangedSolver" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Change solver to {}, {} attempt(s)", self.heuristic.label(), self.max_attempts), &format!("Solver auf {}, {} Versuch(e) ändern", self.heuristic.label(), self.max_attempts))
    }
}

impl<Op> protocol::ColdMutationKind<Grid2dSnapshot, Op> for ChangeSolver
where
    Op: protocol::ColdMutation<Grid2dSnapshot, ReferenceDiff = Grid2dDiff> + From<ChangeSolver>,
{
    fn diff(&self, base: &Grid2dSnapshot) -> protocol::MutationOutcome<Grid2dDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &Grid2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️ChangeSolver
