//! 🔁️ `replace-content`: Replaces the whole document; used by imports.

use crate::diff::Nest2dDiff;
use crate::schema::snapshot::{Nest2dSnapshot};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️ReplaceContent
/// 🔁️ Replaces the whole document; used by imports.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct ReplaceContent {
    pub snapshot: Nest2dSnapshot,
}

impl<Op> MutationKind<Nest2dSnapshot, Op> for ReplaceContent
where
    Op: protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + From<ReplaceContent>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "replace", entity: "content", kind: "replace-content", record: "ReplacedContent" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&"Replace the document content".to_string(), &"Dokumentinhalt ersetzen".to_string())
    }

    fn target(&self) -> Vec<String> {
        vec!["snapshot".to_string()]
    }
}

impl<Op> protocol::ColdMutationKind<Nest2dSnapshot, Op> for ReplaceContent
where
    Op: protocol::ColdMutation<Nest2dSnapshot, ReferenceDiff = Nest2dDiff> + From<ReplaceContent>,
{
    fn diff(&self, base: &Nest2dSnapshot) -> protocol::MutationOutcome<Nest2dDiff> {
        super::diff::diff(self, base)
    }

    fn inverse(&self, base: &Nest2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️ReplaceContent
