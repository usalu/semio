//! ⚙️ WFC 2D mutation — `ChangeSolver`: sets the persisted solver settings (heuristic, backtrack budget, restart schedule,
//! attempt budget) of the document. Authored ONLY here — never ambient — so the headless solve and the interactive fill
//! read one field and a cached solve equals the interactive preview.

use crate::diff::Wfc2dDiff;
use crate::schema::snapshot::{Wfc2dSnapshot, Wfc2dSolver};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️ChangeSolver
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct ChangeSolver {
    pub solver: Wfc2dSolver,
}

/// 🏗️ Builder — wraps the payload in its dispatch variant.
pub fn change_solver<Op>(solver: Wfc2dSolver) -> Op
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::change_solver::ChangeSolver>,
{
    Op::from(ChangeSolver { solver })
}

impl<Op> MutationKind<Wfc2dSnapshot, Op> for ChangeSolver
where
    Op: protocol::Mutation<Wfc2dSnapshot, Diff = Wfc2dDiff> + From<ChangeSolver>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "change", entity: "solver", kind: "change-solver", record: "ChangedSolver" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Change Solver", "Solver ändern")
    }
}

impl<Op> protocol::ColdMutationKind<Wfc2dSnapshot, Op> for ChangeSolver
where
    Op: protocol::ColdMutation<Wfc2dSnapshot, ReferenceDiff = Wfc2dDiff> + From<ChangeSolver>,
{
    fn diff(&self, base: &Wfc2dSnapshot) -> protocol::MutationOutcome<Wfc2dDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &Wfc2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(super::inverse::inverse(self, base)?)
    }
}
//#endregion 🔖️ChangeSolver
