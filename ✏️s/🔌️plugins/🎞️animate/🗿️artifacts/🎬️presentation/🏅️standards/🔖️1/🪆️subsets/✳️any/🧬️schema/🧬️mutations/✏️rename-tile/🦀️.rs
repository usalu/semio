//! ✏️ `rename-tile` mutation payload — sets a figure tile crop's display name.

use crate::diff::PresentationDiff;
use crate::PresentationSnapshot;
use protocol::{MutationKind, SemanticDescriptor};

//#region 🔹Payload
/// ✏️ Sets the `tiles` entry addressed by `id`'s `name` to `new_name`. Diff/inverse delegate to
/// the sibling `🔺️diff`/`↩️inverse` leaves.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "rename-tile")]
pub struct RenameTile {
    pub id: String,
    pub new_name: String,
}

impl<Op> MutationKind<PresentationSnapshot, Op> for RenameTile
where
    Op: protocol::Mutation<PresentationSnapshot, Diff = PresentationDiff> + From<RenameTile>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "rename", entity: "tile", kind: "rename-tile", record: "RenamedTile" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Rename tile to \"{}\"", self.new_name), &format!("Kachel in \"{}\" umbenennen", self.new_name))
    }

    fn target(&self) -> Vec<String> {
        vec!["tiles".into(), self.id.clone(), "name".into()]
    }
}

impl<Op> protocol::ColdMutationKind<PresentationSnapshot, Op> for RenameTile
where
    Op: protocol::ColdMutation<PresentationSnapshot, ReferenceDiff = PresentationDiff> + From<RenameTile>,
{
    fn diff(&self, base: &PresentationSnapshot) -> protocol::MutationOutcome<PresentationDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &PresentationSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok({
        super::inverse::inverse(self, base)?
    
    })
}
}
//#endregion 🔹Payload
