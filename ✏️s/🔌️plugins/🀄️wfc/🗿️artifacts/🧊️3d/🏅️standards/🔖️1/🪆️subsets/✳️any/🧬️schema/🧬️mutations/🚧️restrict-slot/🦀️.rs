//! 🚧️ `wfc3d` mutation — `RestrictSlot`: narrows one slot to the tiles the solve may place there; an empty list lifts the restriction.

use crate::diff::Wfc3dDiff;
use crate::schema::snapshot::Wfc3dSnapshot;
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};
//#region 🔖️RestrictSlot
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[mutation_leaf(contract = ::protocol)]
pub struct RestrictSlot {
    pub id: String,
    pub tile_ids: Vec<String>,
}

/// 🔤️ The canonical form of a restriction list: sorted and unique.
pub fn canonical_tile_ids(mut tile_ids: Vec<String>) -> Vec<String> {
    tile_ids.sort();
    tile_ids.dedup();
    tile_ids
}

/// 🏗️ Builder — wraps the canonical payload in its dispatch variant.
pub fn restrict_slot<Op>(id: String, tile_ids: Vec<String>) -> Op
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::restrict_slot::RestrictSlot>,
{
    Op::from(RestrictSlot { id, tile_ids: canonical_tile_ids(tile_ids) })
}

impl<Op> MutationKind<Wfc3dSnapshot, Op> for RestrictSlot
where
    Op: protocol::Mutation<Wfc3dSnapshot, Diff = Wfc3dDiff> + From<RestrictSlot>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "set", entity: "slot", kind: "restrict-slot", record: "Set" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        if self.tile_ids.is_empty() {
            return semio_ui_locale::LocalizedLabel::native(&format!("Lift the restriction on slot \"{}\"", self.id), &format!("Einschränkung von Slot \"{}\" aufheben", self.id));
        }
        let tiles = self.tile_ids.join(", ");
        semio_ui_locale::LocalizedLabel::native(&format!("Restrict slot \"{}\" to {tiles}", self.id), &format!("Slot \"{}\" auf {tiles} einschränken", self.id))
    }
    fn target(&self) -> Vec<String> {
        vec![self.id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<Wfc3dSnapshot, Op> for RestrictSlot
where
    Op: protocol::ColdMutation<Wfc3dSnapshot, ReferenceDiff = Wfc3dDiff> + From<RestrictSlot> + From<crate::standards::v1::subsets::any::schema::mutations::pin_slot::PinSlot>,
{
    fn diff(&self, base: &Wfc3dSnapshot) -> protocol::MutationOutcome<Wfc3dDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &Wfc3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️RestrictSlot
