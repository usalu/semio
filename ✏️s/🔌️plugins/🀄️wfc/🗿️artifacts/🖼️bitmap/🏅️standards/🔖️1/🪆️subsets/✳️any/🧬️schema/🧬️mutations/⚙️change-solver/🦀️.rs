//! 🎛️ Bitmap mutation — `ChangeSolver`: the solver settings the solve and the interactive fill both run under
//! (observation heuristic, backtrack budget, restart schedule, attempt count). A PERSISTED snapshot field, authored
//! ONLY here — never ambient — so the solve inference's `DepHash` caching stays sound.

use crate::diff::BitmapDiff;
use crate::schema::snapshot::{BitmapSnapshot, BitmapSolver};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️ChangeSolver
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct ChangeSolver {
    pub solver: BitmapSolver,
}

/// 🏗️ Builder — wraps the payload in its dispatch variant.
pub fn change_solver<Op>(solver: BitmapSolver) -> Op
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::change_solver::ChangeSolver>,
{
    Op::from(ChangeSolver { solver })
}

impl<Op> MutationKind<BitmapSnapshot, Op> for ChangeSolver
where
    Op: protocol::Mutation<BitmapSnapshot, Diff = BitmapDiff> + From<ChangeSolver>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "change", entity: "solver", kind: "change-solver", record: "ChangedSolver" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Change solver to {} with {} attempt(s)", self.solver.heuristic.as_str(), self.solver.max_attempts), &format!("Solver auf {} mit {} Versuch(en) ändern", self.solver.heuristic.as_str(), self.solver.max_attempts))
    }
}

impl<Op> protocol::ColdMutationKind<BitmapSnapshot, Op> for ChangeSolver
where
    Op: protocol::ColdMutation<BitmapSnapshot, ReferenceDiff = BitmapDiff> + From<ChangeSolver>,
{
    fn diff(&self, base: &BitmapSnapshot) -> protocol::MutationOutcome<BitmapDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &BitmapSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️ChangeSolver
