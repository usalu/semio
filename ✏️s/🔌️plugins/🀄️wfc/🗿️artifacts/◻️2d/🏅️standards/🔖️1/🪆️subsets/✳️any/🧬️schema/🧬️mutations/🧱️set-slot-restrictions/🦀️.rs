//! 🧱️ `wfc2d` mutation — `SetSlotRestrictions`: sets the restriction of any number of slots in one row, packed, so a
//! multi-slot restriction is one undo step for every document the schema allows. It is its own exact undo.

use crate::diff::Wfc2dDiff;
use crate::schema::snapshot::Wfc2dSnapshot;
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};
use crate::schema::snapshot::{pack_slot_words, unpack_slot_words};

//#region 🔖️SetSlotRestrictions
/// 🤚️ The word of a slot whose restriction stays as it is.
pub const KEEP_RESTRICTION: u16 = u16::MAX;
/// 🍃️ The most slot changes a multi-slot edit writes as single-slot operations: each of those costs one pass over the document.
pub const WFC_2D_SLOT_EDIT_LEAVES: usize = 16;

/// 🧱️ `slots` holds one word per slot of the layout named by `layout`: an index into the sets or [`KEEP_RESTRICTION`].
/// `tile_sets` holds every set as its length followed by its tile indices; an empty set lifts the restriction.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[mutation_leaf(contract = ::protocol)]
pub struct SetSlotRestrictions {
    pub layout: String,
    pub tile_sets: String,
    pub slots: String,
}

/// 🏗️ Builder — wraps the payload in its dispatch variant.
pub fn set_slot_restrictions<Op>(layout: String, tile_sets: String, slots: String) -> Op
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::set_slot_restrictions::SetSlotRestrictions>,
{
    Op::from(SetSlotRestrictions { layout, tile_sets, slots })
}

/// 🗜️ The packed form of a list of tile index sets.
pub fn pack_tile_sets(sets: &[Vec<u16>]) -> String {
    pack_slot_words(&sets.iter().flat_map(|set| std::iter::once(set.len() as u16).chain(set.iter().copied())).collect::<Vec<_>>())
}

/// 🔢️ The words of a packed string of any length.
pub fn packed_words(packed: &str) -> Option<Vec<u16>> {
    unpack_slot_words(packed, packed.trim_end_matches('=').len() * 3 / 8)
}

/// 🔓️ The tile index sets of their packed form, else `None`.
pub fn unpack_tile_sets(packed: &str) -> Option<Vec<Vec<u16>>> {
    let words = packed_words(packed)?;
    let mut sets = Vec::new();
    let mut rest = words.as_slice();
    while let Some((length, tail)) = rest.split_first() {
        if tail.len() < usize::from(*length) {
            return None;
        }
        let (set, next) = tail.split_at(usize::from(*length));
        sets.push(set.to_vec());
        rest = next;
    }
    Some(sets)
}

impl SetSlotRestrictions {
    /// 🔢️ How many slots the payload changes.
    pub fn changes(&self) -> usize {
        packed_words(&self.slots).map_or(0, |words| words.into_iter().filter(|word| *word != KEEP_RESTRICTION).count())
    }
}

impl<Op> MutationKind<Wfc2dSnapshot, Op> for SetSlotRestrictions
where
    Op: protocol::Mutation<Wfc2dSnapshot, Diff = Wfc2dDiff> + From<SetSlotRestrictions>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "set", entity: "slot-restrictions", kind: "set-slot-restrictions", record: "SetSlotRestrictions" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        match self.changes() {
            1 => semio_ui_locale::LocalizedLabel::native("Set 1 slot restriction", "1 Slot-Einschränkung setzen"),
            count => semio_ui_locale::LocalizedLabel::native(&format!("Set {count} slot restrictions"), &format!("{count} Slot-Einschränkungen setzen")),
        }
    }
    fn target(&self) -> Vec<String> {
        Vec::new()
    }
}

impl<Op> protocol::ColdMutationKind<Wfc2dSnapshot, Op> for SetSlotRestrictions
where
    Op: protocol::ColdMutation<Wfc2dSnapshot, ReferenceDiff = Wfc2dDiff> + From<SetSlotRestrictions>,
{
    fn diff(&self, base: &Wfc2dSnapshot) -> protocol::MutationOutcome<Wfc2dDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &Wfc2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️SetSlotRestrictions
