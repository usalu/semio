//! 🌳️ `change-expression` — replaces the equation's expression tree below its root, as one edit. The root keeps its
//! `EquationNodeLabel`; the payload carries the labels of the new nodes and the allocator that follows them.

use crate::standards::v1::subsets::any::schema::snapshot::EquationNodeKind;
use crate::EquationSnapshot;
use semio_framework_value_derive::{FromValue as FromValueDerive, ToValue as ToValueDerive};

//#region 🔖️Payload
#[derive(Clone, Debug, PartialEq, ToValueDerive, FromValueDerive, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct ChangeExpression {
    pub expression: EquationNodeKind,
    pub next_label: u64,
}

impl<Op> protocol::MutationKind<EquationSnapshot, Op> for ChangeExpression
where
    Op: protocol::Mutation<EquationSnapshot, Diff = crate::EquationDiff> + From<ChangeExpression>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "expression", kind: "change-expression", record: "ChangedExpression" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Change expression", "Ausdruck ändern")
    }
    fn target(&self) -> Vec<String> {
        vec!["equation".into()]
    }
}

impl<Op> protocol::ColdMutationKind<EquationSnapshot, Op> for ChangeExpression
where
    Op: protocol::ColdMutation<EquationSnapshot, ReferenceDiff = crate::EquationDiff> + From<ChangeExpression>,
{
    fn diff(&self, base: &EquationSnapshot) -> protocol::MutationOutcome<<Op as protocol::ColdMutation<EquationSnapshot>>::ReferenceDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &EquationSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️Payload
