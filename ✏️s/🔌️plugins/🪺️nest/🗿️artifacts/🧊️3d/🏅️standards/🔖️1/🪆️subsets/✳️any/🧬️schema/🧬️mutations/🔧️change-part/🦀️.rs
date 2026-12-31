//! 🔧️ Replaces geometry while retaining current metadata and quantity.

use crate::diff::Nest3dDiff;
use crate::schema::snapshot::{Nest3dSnapshot, Shape3d};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

/// 🔧️ Replaces part geometry while retaining current metadata and quantity.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[mutation_leaf(contract = ::protocol)]
pub struct ChangePart {
    pub id: String,
    pub expected: Shape3d,
    pub shape: Shape3d,
}

impl<Op> MutationKind<Nest3dSnapshot, Op> for ChangePart
where
    Op: protocol::Mutation<Nest3dSnapshot, Diff = Nest3dDiff> + From<crate::schema::mutations::change_part::ChangePart>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "change", entity: "part", kind: "change-part", record: "ChangedPart" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Change part \"{}\"", self.id), &format!("Teil \"{}\" ändern", self.id))
    }

    fn target(&self) -> Vec<String> {
        vec![self.id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<Nest3dSnapshot, Op> for ChangePart
where
    Op: protocol::ColdMutation<Nest3dSnapshot, ReferenceDiff = Nest3dDiff> + From<crate::schema::mutations::change_part::ChangePart>,
{
    fn diff(&self, base: &Nest3dSnapshot) -> protocol::MutationOutcome<Nest3dDiff> {
        super::diff::diff(self, base)
    }

    fn inverse(&self, base: &Nest3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
