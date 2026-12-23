//! 🧷️ `wfc3d` mutation — `SetSlotPins`: sets the pins of any number of slots in one row, packed, so keeping a finished
//! solution is one undo step for every document the schema allows. It is its own exact undo.

use crate::diff::Wfc3dDiff;
use crate::schema::snapshot::Wfc3dSnapshot;
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️SetSlotPins
/// 🤚️ The word of a slot whose pin stays as it is.
pub const KEEP_PIN: u16 = u16::MAX;
/// 📍️ The word of a slot that loses its pin.
pub const UNPIN: u16 = u16::MAX - 1;

/// 🧷️ `pins` holds one word per slot of the layout named by `layout`: a tile index, [`UNPIN`] or [`KEEP_PIN`].
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[mutation_leaf(contract = ::protocol)]
pub struct SetSlotPins {
    pub layout: String,
    pub pins: String,
}

/// 🏗️ Builder — wraps the payload in its dispatch variant.
pub fn set_slot_pins<Op>(layout: String, pins: String) -> Op
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::set_slot_pins::SetSlotPins>,
{
    Op::from(SetSlotPins { layout, pins })
}

impl SetSlotPins {
    /// 🔢️ How many slots the payload changes.
    pub fn changes(&self) -> usize {
        semio_s_artifact_wfc_3d_snapshot::standards::v1::subsets::any::schema::snapshot::unpack_slot_words(&self.pins, self.pins.trim_end_matches('=').len() * 3 / 8).map_or(0, |words| words.into_iter().filter(|word| *word != KEEP_PIN).count())
    }
}

impl<Op> MutationKind<Wfc3dSnapshot, Op> for SetSlotPins
where
    Op: protocol::Mutation<Wfc3dSnapshot, Diff = Wfc3dDiff> + From<SetSlotPins>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "set", entity: "slot-pins", kind: "set-slot-pins", record: "SetSlotPins" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        match self.changes() {
            1 => semio_ui_locale::LocalizedLabel::native("Set 1 slot pin", "1 Slot-Anheftung setzen"),
            count => semio_ui_locale::LocalizedLabel::native(&format!("Set {count} slot pins"), &format!("{count} Slot-Anheftungen setzen")),
        }
    }
    fn target(&self) -> Vec<String> {
        Vec::new()
    }
}

impl<Op> protocol::ColdMutationKind<Wfc3dSnapshot, Op> for SetSlotPins
where
    Op: protocol::ColdMutation<Wfc3dSnapshot, ReferenceDiff = Wfc3dDiff> + From<SetSlotPins>,
{
    fn diff(&self, base: &Wfc3dSnapshot) -> protocol::MutationOutcome<Wfc3dDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &Wfc3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️SetSlotPins
