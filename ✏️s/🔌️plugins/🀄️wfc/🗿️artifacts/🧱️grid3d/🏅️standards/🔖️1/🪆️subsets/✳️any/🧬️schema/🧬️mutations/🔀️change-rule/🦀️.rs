//! 🔀 `s.wfc.grid3d` mutation — `ChangeRule`: rewrites one existing adjacency rule in place (tile pair, direction, permission) at its existing row, so toggling `allowed` needs no delete and recreate.

use crate::diff::Grid3dDiff;
use crate::schema::snapshot::*;
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️ChangeRule
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct ChangeRule {
    pub id: String,
    pub tile_a_id: String,
    pub tile_b_id: String,
    pub direction: Grid3dDirection,
    pub allowed: bool,
}

/// 🏗️ Builder — wraps the payload in its dispatch variant.
pub fn change_rule<Op>(id: String, tile_a_id: String, tile_b_id: String, direction: Grid3dDirection, allowed: bool) -> Op
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::change_rule::ChangeRule>,
{
    Op::from(ChangeRule { id, tile_a_id, tile_b_id, direction, allowed })
}

impl<Op> MutationKind<Grid3dSnapshot, Op> for ChangeRule
where
    Op: protocol::Mutation<Grid3dSnapshot, Diff = Grid3dDiff> + From<ChangeRule>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "change", entity: "rule", kind: "change-rule", record: "ChangedRule" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Change rule \"{}\"", self.id), &format!("Regel \"{}\" ändern", self.id))
    }
    fn target(&self) -> Vec<String> {
        vec![self.id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<Grid3dSnapshot, Op> for ChangeRule
where
    Op: protocol::ColdMutation<Grid3dSnapshot, ReferenceDiff = Grid3dDiff> + From<ChangeRule>,
{
    fn diff(&self, base: &Grid3dSnapshot) -> protocol::MutationOutcome<Grid3dDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &Grid3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️ChangeRule
