//! 🔀 Edits one existing adjacency rule — flips its `allowed` bit and/or moves it to another direction; its id and tile pair stay.

use crate::diff::Grid2dDiff;
use crate::schema::snapshot::{Grid2dSnapshot, WfcDirection2d};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️ChangeRule
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct ChangeRule {
    pub id: String,
    pub direction: WfcDirection2d,
    pub allowed: bool,
}

/// 🏗️ Builder — wraps the payload in its dispatch variant.
pub fn change_rule<Op>(id: String, direction: WfcDirection2d, allowed: bool) -> Op
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::change_rule::ChangeRule>,
{
    Op::from(ChangeRule { id, direction, allowed })
}

impl<Op> MutationKind<Grid2dSnapshot, Op> for ChangeRule
where
    Op: protocol::Mutation<Grid2dSnapshot, Diff = Grid2dDiff> + From<ChangeRule>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "change", entity: "rule", kind: "change-rule", record: "ChangedRule" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        let (verb_en, verb_de) = if self.allowed { ("allow", "erlauben") } else { ("forbid", "verbieten") };
        semio_ui_locale::LocalizedLabel::native(&format!("Rule \"{}\": {verb_en} {:?}", self.id, self.direction), &format!("Regel \"{}\": {:?} {verb_de}", self.id, self.direction))
    }
    fn target(&self) -> Vec<String> {
        vec![self.id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<Grid2dSnapshot, Op> for ChangeRule
where
    Op: protocol::ColdMutation<Grid2dSnapshot, ReferenceDiff = Grid2dDiff> + From<ChangeRule>,
{
    fn diff(&self, base: &Grid2dSnapshot) -> protocol::MutationOutcome<Grid2dDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &Grid2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️ChangeRule
