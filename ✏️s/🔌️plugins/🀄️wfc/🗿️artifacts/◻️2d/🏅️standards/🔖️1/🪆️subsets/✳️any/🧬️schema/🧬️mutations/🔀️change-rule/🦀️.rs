//! 🔀 Edits one existing adjacency rule — its tile pair, relation class and allowed bit; its id stays.

use crate::diff::Wfc2dDiff;
use crate::schema::snapshot::Wfc2dSnapshot;
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️ChangeRule
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct ChangeRule {
    pub id: String,
    pub tile_a_id: String,
    pub tile_b_id: String,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub relation: Option<String>,
    pub allowed: bool,
}

/// 🏗️ Builder — wraps the payload in its dispatch variant.
pub fn change_rule<Op>(id: String, tile_a_id: String, tile_b_id: String, relation: Option<String>, allowed: bool) -> Op
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::change_rule::ChangeRule>,
{
    Op::from(ChangeRule { id, tile_a_id, tile_b_id, relation, allowed })
}

impl<Op> MutationKind<Wfc2dSnapshot, Op> for ChangeRule
where
    Op: protocol::Mutation<Wfc2dSnapshot, Diff = Wfc2dDiff> + From<ChangeRule>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "change", entity: "rule", kind: "change-rule", record: "ChangedRule" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        let (verb_en, verb_de) = if self.allowed { ("allow", "erlauben") } else { ("forbid", "verbieten") };
        semio_ui_locale::LocalizedLabel::native(&format!("Rule \"{}\": {verb_en} \"{}\" next to \"{}\"", self.id, self.tile_a_id, self.tile_b_id), &format!("Regel \"{}\": \"{}\" neben \"{}\" {verb_de}", self.id, self.tile_a_id, self.tile_b_id))
    }
    fn target(&self) -> Vec<String> {
        vec![self.id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<Wfc2dSnapshot, Op> for ChangeRule
where
    Op: protocol::ColdMutation<Wfc2dSnapshot, ReferenceDiff = Wfc2dDiff> + From<ChangeRule>,
{
    fn diff(&self, base: &Wfc2dSnapshot) -> protocol::MutationOutcome<Wfc2dDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &Wfc2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️ChangeRule
