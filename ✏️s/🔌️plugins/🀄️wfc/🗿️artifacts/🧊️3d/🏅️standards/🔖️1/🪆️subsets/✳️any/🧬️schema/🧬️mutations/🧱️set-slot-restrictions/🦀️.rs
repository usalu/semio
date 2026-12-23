//! 🧱️ `wfc3d` mutation — `SetSlotRestrictions`: sets the restriction of any number of slots in one row, packed, so a
//! multi-slot restriction is one undo step for every document the schema allows.

use crate::diff::Wfc3dDiff;
use crate::schema::snapshot::Wfc3dSnapshot;
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};
use crate::standards::v1::subsets::any::schema::mutations::set_slot_pins::{named_by_id, Unreadable};
use semio_s_artifact_wfc_3d_snapshot::standards::v1::subsets::any::schema::snapshot::{pack_slot_words, slot_layout_digest, unpack_slot_words};
use std::collections::HashMap;

//#region 🔖️SetSlotRestrictions
/// 🤚️ In the form by position, the word of a slot whose restriction stays as it is.
pub const KEEP_RESTRICTION: u16 = u16::MAX;
/// 🍃️ The most slot changes a multi-slot edit writes as single-slot operations: each of those costs one pass over the document.
pub const WFC_3D_SLOT_EDIT_LEAVES: usize = 16;

/// 🧱️ Gives any number of slots their restrictions: `restrictions` holds one set index per named slot, `tile_sets` every
/// set as its length followed by its indices into `tiles`; an empty set lifts the restriction. The slots are named by id in
/// `slots`; an edit too large for that leaves `slots` empty and holds one word per slot of the document named by `layout`,
/// [`KEEP_RESTRICTION`] for the untouched ones. A pin that a new restriction excludes is released.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[mutation_leaf(contract = ::protocol)]
pub struct SetSlotRestrictions {
    pub slots: Vec<String>,
    pub tiles: Vec<String>,
    pub tile_sets: String,
    pub restrictions: String,
    pub layout: String,
}

/// 🏗️ Builder — wraps the payload in its dispatch variant.
pub fn set_slot_restrictions<Op>(slots: Vec<String>, tiles: Vec<String>, tile_sets: String, restrictions: String, layout: String) -> Op
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::set_slot_restrictions::SetSlotRestrictions>,
{
    Op::from(SetSlotRestrictions { slots, tiles, tile_sets, restrictions, layout })
}

/// 🗜️ One operation that gives every listed slot, given by its position in `base`, its listed tile list; nothing for an
/// empty list or more tiles or sets than a word can name.
pub fn restricting<'a, Op>(base: &Wfc3dSnapshot, changes: impl IntoIterator<Item = (usize, &'a [String])>) -> Option<Op>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::set_slot_restrictions::SetSlotRestrictions>,
{
    let mut known: HashMap<&str, u16> = HashMap::new();
    let mut palette: HashMap<&[String], u16> = HashMap::new();
    let (mut positions, mut tiles, mut sets, mut words) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for (at, allowed) in changes {
        words.push(match palette.get(allowed) {
            Some(word) => *word,
            None => {
                let word = u16::try_from(sets.len()).ok().filter(|word| *word != KEEP_RESTRICTION)?;
                let mut set = Vec::with_capacity(allowed.len());
                for tile in allowed {
                    set.push(match known.get(tile.as_str()) {
                        Some(index) => *index,
                        None => {
                            let index = u16::try_from(tiles.len()).ok()?;
                            tiles.push(tile.clone());
                            known.insert(tile, index);
                            index
                        }
                    });
                }
                sets.push(set);
                palette.insert(allowed, word);
                word
            }
        });
        positions.push(at);
    }
    if positions.is_empty() {
        return None;
    }
    let ids = positions.iter().map(|at| base.slots[*at].id.as_str());
    Some(if named_by_id(ids.clone().chain(tiles.iter().map(String::as_str))) {
        set_slot_restrictions(ids.map(str::to_string).collect(), tiles, pack_tile_sets(&sets), pack_slot_words(&words), String::new())
    } else {
        let mut all = vec![KEEP_RESTRICTION; base.slots.len()];
        positions.iter().zip(words).for_each(|(at, word)| all[*at] = word);
        set_slot_restrictions(Vec::new(), tiles, pack_tile_sets(&sets), pack_slot_words(&all), slot_layout_digest(base))
    })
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
        if self.layout.is_empty() {
            return self.slots.len();
        }
        packed_words(&self.restrictions).map_or(0, |words| words.into_iter().filter(|word| *word != KEEP_RESTRICTION).count())
    }

    /// 🔓️ The canonical tile list of every slot the payload changes, read against `base`.
    pub fn listed<'a>(&'a self, base: &'a Wfc3dSnapshot) -> Result<HashMap<&'a str, Vec<String>>, Unreadable> {
        let positional = !self.layout.is_empty();
        let ids: Vec<&str> = if !positional {
            self.slots.iter().map(String::as_str).collect()
        } else if !self.slots.is_empty() {
            return Err(Unreadable::Payload);
        } else if self.layout != slot_layout_digest(base) {
            return Err(Unreadable::Layout);
        } else {
            base.slots.iter().map(|slot| slot.id.as_str()).collect()
        };
        let sets = unpack_tile_sets(&self.tile_sets)
            .and_then(|sets| sets.iter().map(|set| set.iter().map(|index| self.tiles.get(usize::from(*index)).cloned()).collect::<Option<Vec<_>>>().map(crate::standards::v1::subsets::any::schema::mutations::restrict_slot::canonical_tile_ids)).collect::<Option<Vec<_>>>())
            .ok_or(Unreadable::Payload)?;
        let words = unpack_slot_words(&self.restrictions, ids.len()).ok_or(Unreadable::Payload)?;
        let mut listed = HashMap::new();
        for (id, word) in ids.into_iter().zip(words) {
            if positional && word == KEEP_RESTRICTION {
                continue;
            }
            if listed.insert(id, sets.get(usize::from(word)).ok_or(Unreadable::Payload)?.clone()).is_some() {
                return Err(Unreadable::Payload);
            }
        }
        Ok(listed)
    }
}

impl<Op> MutationKind<Wfc3dSnapshot, Op> for SetSlotRestrictions
where
    Op: protocol::Mutation<Wfc3dSnapshot, Diff = Wfc3dDiff> + From<SetSlotRestrictions>,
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

impl<Op> protocol::ColdMutationKind<Wfc3dSnapshot, Op> for SetSlotRestrictions
where
    Op: protocol::ColdMutation<Wfc3dSnapshot, ReferenceDiff = Wfc3dDiff> + From<SetSlotRestrictions> + From<crate::standards::v1::subsets::any::schema::mutations::set_slot_pins::SetSlotPins>,
{
    fn diff(&self, base: &Wfc3dSnapshot) -> protocol::MutationOutcome<Wfc3dDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &Wfc3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️SetSlotRestrictions
