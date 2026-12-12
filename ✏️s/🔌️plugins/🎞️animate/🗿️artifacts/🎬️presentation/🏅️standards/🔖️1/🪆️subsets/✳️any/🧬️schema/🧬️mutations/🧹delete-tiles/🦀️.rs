//! 🗑️ `delete-tiles` mutation payload — removes multiple figure tile crops from `tiles` by id (the
//! `delete-selection` multi-select editor gesture; a real plural mutation per the taxonomy's
//! bulk/plural rule, never a bare `Vec` arg bolted onto the singular `delete-tile`).

use crate::diff::PresentationDiff;
use crate::PresentationSnapshot;
use protocol::{MutationKind, SemanticDescriptor};

//#region 🔹Payload
/// 🗑️ Removes every `tiles` entry addressed by `ids` (BASE-state). Diff/inverse delegate to the
/// sibling `🔺️diff`/`↩️inverse` leaves.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "delete-tiles")]
pub struct DeleteTiles {
    pub ids: Vec<String>,
}

impl<Op> MutationKind<PresentationSnapshot, Op> for DeleteTiles
where
    Op: protocol::Mutation<PresentationSnapshot, Diff = PresentationDiff> + From<DeleteTiles> + From<crate::standards::v1::subsets::any::schema::mutations::create_tile::CreateTile>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "delete", entity: "tiles", kind: "delete-tiles", record: "DeletedTiles" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Delete {} tiles", self.ids.len()), &format!("{} Kacheln löschen", self.ids.len()))
    }

    fn target(&self) -> Vec<String> {
        let mut target = vec!["tiles".to_string()];
        target.extend(self.ids.iter().cloned());
        target
    }
}

impl<Op> protocol::ColdMutationKind<PresentationSnapshot, Op> for DeleteTiles
where
    Op: protocol::ColdMutation<PresentationSnapshot, ReferenceDiff = PresentationDiff> + From<DeleteTiles> + From<crate::standards::v1::subsets::any::schema::mutations::create_tile::CreateTile>,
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
