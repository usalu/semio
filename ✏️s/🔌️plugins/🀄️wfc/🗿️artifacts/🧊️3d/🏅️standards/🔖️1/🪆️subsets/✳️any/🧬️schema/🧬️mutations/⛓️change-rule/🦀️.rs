//! ⛓️ `wfc3d` mutation — `ChangeRule`: sets one adjacency rule's relation scope and its allow/forbid verdict, leaving its tile pair untouched.

use crate::diff::Wfc3dDiff;
use crate::schema::snapshot::Wfc3dSnapshot;
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};
//#region 🔖️ChangeRule
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct ChangeRule {
    pub id: String,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub relation: Option<String>,
    pub allowed: bool,
}

/// 🏗️ Builder — wraps the payload in its dispatch variant.
pub fn change_rule<Op>(id: String, relation: Option<String>, allowed: bool) -> Op
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::change_rule::ChangeRule>,
{
    Op::from(ChangeRule { id, relation, allowed })
}

impl<Op> MutationKind<Wfc3dSnapshot, Op> for ChangeRule
where
    Op: protocol::Mutation<Wfc3dSnapshot, Diff = Wfc3dDiff> + From<ChangeRule>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "change", entity: "rule", kind: "change-rule", record: "ChangedRule" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Change rule \"{}\"", self.id), &format!("Regel \"{}\" ändern", self.id))
    }
    fn target(&self) -> Vec<String> {
        vec![self.id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<Wfc3dSnapshot, Op> for ChangeRule
where
    Op: protocol::ColdMutation<Wfc3dSnapshot, ReferenceDiff = Wfc3dDiff> + From<ChangeRule>,
{
    fn diff(&self, base: &Wfc3dSnapshot) -> protocol::MutationOutcome<Wfc3dDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &Wfc3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️ChangeRule
