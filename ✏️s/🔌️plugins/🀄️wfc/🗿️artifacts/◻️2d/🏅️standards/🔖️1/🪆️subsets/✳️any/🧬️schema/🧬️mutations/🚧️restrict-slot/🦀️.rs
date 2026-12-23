//! 🚧 WFC 2D mutation — `RestrictSlot`: narrows the tiles one slot may take, a hand-made partial collapse.
//! An empty tile list lifts the restriction; a pin is independent content and stays untouched.

use crate::diff::Wfc2dDiff;
use crate::schema::snapshot::Wfc2dSnapshot;
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️RestrictSlot
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct RestrictSlot {
    pub id: String,
    pub tile_ids: Vec<String>,
}

/// 🧮️ The canonical form of an allowed tile list: ascending and unique.
pub fn canonical_tile_ids(mut tile_ids: Vec<String>) -> Vec<String> {
    tile_ids.sort();
    tile_ids.dedup();
    tile_ids
}

/// 🚧️ Builder — wraps the canonical payload in its dispatch variant.
pub fn restrict_slot<Op>(id: String, tile_ids: Vec<String>) -> Op
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::restrict_slot::RestrictSlot>,
{
    Op::from(RestrictSlot { id, tile_ids: canonical_tile_ids(tile_ids) })
}

impl<Op> MutationKind<Wfc2dSnapshot, Op> for RestrictSlot
where
    Op: protocol::Mutation<Wfc2dSnapshot, Diff = Wfc2dDiff> + From<RestrictSlot>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "set", entity: "slot", kind: "restrict-slot", record: "SetSlot" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Restrict Slot", "Slot einschränken")
    }
}

impl<Op> protocol::ColdMutationKind<Wfc2dSnapshot, Op> for RestrictSlot
where
    Op: protocol::ColdMutation<Wfc2dSnapshot, ReferenceDiff = Wfc2dDiff> + From<RestrictSlot> + From<crate::standards::v1::subsets::any::schema::mutations::pin_slot::PinSlot>,
{
    fn diff(&self, base: &Wfc2dSnapshot) -> protocol::MutationOutcome<Wfc2dDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &Wfc2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️RestrictSlot
