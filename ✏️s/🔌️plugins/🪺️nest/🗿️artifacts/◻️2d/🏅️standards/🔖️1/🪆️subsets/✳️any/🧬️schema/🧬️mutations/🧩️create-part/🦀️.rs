//! 🧩️ `create-part`: Adds one part at its canonical position.

use crate::diff::Nest2dDiff;
use crate::schema::snapshot::{Nest2dPart, Nest2dSnapshot};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️CreatePart
/// 🧩️ Adds one part at its canonical position.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct CreatePart {
    pub part: Nest2dPart,
}

impl<Op> MutationKind<Nest2dSnapshot, Op> for CreatePart
where
    Op: protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + From<CreatePart>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "create", entity: "part", kind: "create-part", record: "CreatedPart" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Add part \"{}\"", self.part.id), &format!("Teil \"{}\" hinzufügen", self.part.id))
    }

    fn target(&self) -> Vec<String> {
        vec![self.part.id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<Nest2dSnapshot, Op> for CreatePart
where
    Op: protocol::ColdMutation<Nest2dSnapshot, ReferenceDiff = Nest2dDiff> + From<CreatePart> + From<crate::standards::v1::subsets::any::schema::mutations::delete_part::DeletePart>,
{
    fn diff(&self, base: &Nest2dSnapshot) -> protocol::MutationOutcome<Nest2dDiff> {
        super::diff::diff(self, base)
    }

    fn inverse(&self, base: &Nest2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️CreatePart
