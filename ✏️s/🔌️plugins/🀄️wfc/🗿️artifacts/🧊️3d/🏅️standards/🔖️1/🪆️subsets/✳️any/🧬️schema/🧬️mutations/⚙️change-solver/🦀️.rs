//! ⚙️ WFC 3D mutation — `ChangeSolver`: sets the persisted solver settings (heuristic, backtrack budget, restart schedule,
//! attempt budget) of the document. Authored ONLY here — never ambient — so the headless solve and the interactive fill
//! read one field and a cached solve equals the interactive preview.

use crate::diff::Wfc3dDiff;
use crate::schema::snapshot::{Wfc3dSnapshot, Wfc3dSolver};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️ChangeSolver
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct ChangeSolver {
    pub solver: Wfc3dSolver,
}

/// 🏗️ Builder — wraps the payload in its dispatch variant.
pub fn change_solver<Op>(solver: Wfc3dSolver) -> Op
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::change_solver::ChangeSolver>,
{
    Op::from(ChangeSolver { solver })
}

impl<Op> MutationKind<Wfc3dSnapshot, Op> for ChangeSolver
where
    Op: protocol::Mutation<Wfc3dSnapshot, Diff = Wfc3dDiff> + From<ChangeSolver>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "change", entity: "solver", kind: "change-solver", record: "ChangedSolver" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Change Solver", "Solver ändern")
    }
}

impl<Op> protocol::ColdMutationKind<Wfc3dSnapshot, Op> for ChangeSolver
where
    Op: protocol::ColdMutation<Wfc3dSnapshot, ReferenceDiff = Wfc3dDiff> + From<ChangeSolver>,
{
    fn diff(&self, base: &Wfc3dSnapshot) -> protocol::MutationOutcome<Wfc3dDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &Wfc3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(super::inverse::inverse(self, base)?)
    }
}
//#endregion 🔖️ChangeSolver
