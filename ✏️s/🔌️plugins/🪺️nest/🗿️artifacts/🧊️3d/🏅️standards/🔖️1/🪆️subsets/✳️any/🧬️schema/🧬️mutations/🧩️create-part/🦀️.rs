//! 🧩️ `create-part`: Adds a part at its canonical position.

use crate::diff::Nest3dDiff;
use crate::schema::snapshot::{Nest3dSnapshot, Part3d};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

/// 🧩️ Adds a part at its canonical position.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[mutation_leaf(contract = ::protocol)]
pub struct CreatePart {
    pub part: Part3d,
}

impl<Op> MutationKind<Nest3dSnapshot, Op> for CreatePart
where
    Op: protocol::Mutation<Nest3dSnapshot, Diff = Nest3dDiff> + From<crate::schema::mutations::create_part::CreatePart> + From<crate::schema::mutations::delete_part::DeletePart>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "create", entity: "part", kind: "create-part", record: "CreatedPart" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Create part \"{}\"", self.part.id), &format!("Teil \"{}\" anlegen", self.part.id))
    }

    fn target(&self) -> Vec<String> {
        vec![self.part.id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<Nest3dSnapshot, Op> for CreatePart
where
    Op: protocol::ColdMutation<Nest3dSnapshot, ReferenceDiff = Nest3dDiff> + From<crate::schema::mutations::create_part::CreatePart> + From<crate::schema::mutations::delete_part::DeletePart>,
{
    fn diff(&self, base: &Nest3dSnapshot) -> protocol::MutationOutcome<Nest3dDiff> {
        super::diff::diff(self, base)
    }

    fn inverse(&self, base: &Nest3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
