//! ⚙️ `change-rules`: Replaces the nesting rules.

use crate::diff::Nest2dDiff;
use crate::schema::snapshot::{Nest2dRules, Nest2dSnapshot};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️ChangeRules
/// ⚙️ Replaces the nesting rules.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct ChangeRules {
    pub rules: Nest2dRules,
}

impl<Op> MutationKind<Nest2dSnapshot, Op> for ChangeRules
where
    Op: protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + From<ChangeRules>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "change", entity: "rules", kind: "change-rules", record: "ChangedRules" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&"Change nesting rules".to_string(), &"Verschachtelungsregeln ändern".to_string())
    }

    fn target(&self) -> Vec<String> {
        vec!["rules".to_string()]
    }
}

impl<Op> protocol::ColdMutationKind<Nest2dSnapshot, Op> for ChangeRules
where
    Op: protocol::ColdMutation<Nest2dSnapshot, ReferenceDiff = Nest2dDiff> + From<ChangeRules>,
{
    fn diff(&self, base: &Nest2dSnapshot) -> protocol::MutationOutcome<Nest2dDiff> {
        super::diff::diff(self, base)
    }

    fn inverse(&self, base: &Nest2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️ChangeRules
