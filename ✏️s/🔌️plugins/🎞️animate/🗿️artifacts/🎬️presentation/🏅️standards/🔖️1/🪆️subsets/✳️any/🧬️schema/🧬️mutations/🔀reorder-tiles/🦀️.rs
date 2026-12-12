//! 🔀️ `reorder-tiles` mutation payload — repositions a figure tile within `tiles` by id (id-keyed
//! collection, so addressing is `id`+`to_index`, not a bare index pair).

use crate::diff::PresentationDiff;
use crate::PresentationSnapshot;
use protocol::{MutationKind, SemanticDescriptor};

//#region 🔹Payload
/// 🔀️ Moves the `tiles` entry addressed by `id` to `to_index`. Diff/inverse delegate to the
/// sibling `🔺️diff`/`↩️inverse` leaves.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "reorder-tiles")]
pub struct ReorderTiles {
    pub id: String,
    pub to_index: usize,
}

impl<Op> MutationKind<PresentationSnapshot, Op> for ReorderTiles
where
    Op: protocol::Mutation<PresentationSnapshot, Diff = PresentationDiff> + From<ReorderTiles>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "reorder", entity: "tiles", kind: "reorder-tiles", record: "ReorderedTiles" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Reorder tile \"{}\" to position {}", self.id, self.to_index), &format!("Kachel \"{}\" an Position {} verschieben", self.id, self.to_index))
    }

    fn target(&self) -> Vec<String> {
        vec!["tiles".into(), self.id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<PresentationSnapshot, Op> for ReorderTiles
where
    Op: protocol::ColdMutation<PresentationSnapshot, ReferenceDiff = PresentationDiff> + From<ReorderTiles>,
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
