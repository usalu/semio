//! 🧲️ `wfc2d` mutation — `SetSlotPins`: sets the pins of any number of slots in one row, packed, so keeping a finished
//! solution is one undo step for every document the schema allows.

use crate::diff::Wfc2dDiff;
use crate::schema::snapshot::Wfc2dSnapshot;
use crate::schema::snapshot::{pack_slot_words, slot_layout_digest, unpack_slot_words};
use std::collections::HashMap;
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️SetSlotPins
/// 🤚️ In the form by position, the word of a slot whose pin stays as it is.
pub const KEEP_PIN: u16 = u16::MAX - 1;
/// 📍️ The word of a slot that loses its pin.
pub const UNPIN: u16 = u16::MAX;
/// 📏️ The most bytes of names a packed operation carries before it is stored by position: three quarters of one sync message.
pub const WFC_2D_ID_FORM_BYTES: usize = 196_608;

/// 🚫️ Why a packed payload cannot be read against a document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unreadable {
    Payload,
    Layout,
}

/// 🧲️ Gives any number of slots their pins: `pins` holds one word per named slot, an index into `tiles` or [`UNPIN`]. The
/// slots are named by id in `slots`, so the operation merges with other users' edits. An edit too large for that leaves
/// `slots` empty and holds one word per slot of the document named by `layout`, [`KEEP_PIN`] for the untouched ones.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[mutation_leaf(contract = ::protocol)]
pub struct SetSlotPins {
    pub slots: Vec<String>,
    pub tiles: Vec<String>,
    pub pins: String,
    pub layout: String,
}

/// 🏗️ Builder — wraps the payload in its dispatch variant.
pub fn set_slot_pins<Op>(slots: Vec<String>, tiles: Vec<String>, pins: String, layout: String) -> Op
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::set_slot_pins::SetSlotPins>,
{
    Op::from(SetSlotPins { slots, tiles, pins, layout })
}

/// 🪪️ Whether these names are few enough to travel in the operation itself.
pub fn named_by_id<'a>(names: impl IntoIterator<Item = &'a str>) -> bool {
    names.into_iter().map(|name| name.len() + 7).sum::<usize>() <= WFC_2D_ID_FORM_BYTES
}

/// 🗜️ One operation that gives every listed slot, given by its position in `base`, its listed pin; nothing for an empty
/// list or more tiles than a word can name.
pub fn pinning<'a, Op>(base: &Wfc2dSnapshot, changes: impl IntoIterator<Item = (usize, Option<&'a str>)>) -> Option<Op>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::set_slot_pins::SetSlotPins>,
{
    let mut known: HashMap<&str, u16> = HashMap::new();
    let (mut positions, mut tiles, mut words) = (Vec::new(), Vec::new(), Vec::new());
    for (at, pin) in changes {
        words.push(match pin {
            None => UNPIN,
            Some(tile) => match known.get(tile) {
                Some(word) => *word,
                None => {
                    let word = u16::try_from(tiles.len()).ok().filter(|word| *word < KEEP_PIN)?;
                    tiles.push(tile.to_string());
                    known.insert(tile, word);
                    word
                }
            },
        });
        positions.push(at);
    }
    if positions.is_empty() {
        return None;
    }
    let ids = positions.iter().map(|at| base.slots[*at].id.as_str());
    Some(if named_by_id(ids.clone().chain(tiles.iter().map(String::as_str))) {
        set_slot_pins(ids.map(str::to_string).collect(), tiles, pack_slot_words(&words), String::new())
    } else {
        let mut all = vec![KEEP_PIN; base.slots.len()];
        positions.iter().zip(words).for_each(|(at, word)| all[*at] = word);
        set_slot_pins(Vec::new(), tiles, pack_slot_words(&all), slot_layout_digest(base))
    })
}

/// 💬️ The notice for slots that no longer take an edit: how many of how many, and the first few.
pub fn skipped_notice<'a>(skipped: impl IntoIterator<Item = &'a str>, total: usize) -> protocol::MutationMessage {
    let mut ids: Vec<&str> = skipped.into_iter().collect();
    ids.sort_unstable();
    let count = ids.len();
    ids.truncate(3);
    let first = ids.join(", ");
    protocol::MutationMessage::warning("mutation.partial", format!("Skipped {count} of {total} slots whose slot or tile is gone or excluded: {first}. / {count} von {total} Slots übersprungen, deren Slot oder Kachel fehlt oder ausgeschlossen ist: {first}.")).at(ids.into_iter().map(str::to_string).collect::<Vec<_>>())
}

/// 💬️ The notice for pins that a restriction releases: how many, and the first few slots.
pub fn released_notice<'a>(released: impl IntoIterator<Item = &'a str>) -> protocol::MutationMessage {
    let mut ids: Vec<&str> = released.into_iter().collect();
    let count = ids.len();
    ids.truncate(3);
    let first = ids.join(", ");
    protocol::MutationMessage::info("mutation.cascade", format!("Released {count} pins that the restriction excludes: {first}. / {count} Anheftungen gelöst, die die Einschränkung ausschliesst: {first}.")).at(ids.into_iter().map(str::to_string).collect::<Vec<_>>())
}

impl SetSlotPins {
    /// 🔢️ How many slots the payload changes.
    pub fn changes(&self) -> usize {
        if self.layout.is_empty() {
            return self.slots.len();
        }
        unpack_slot_words(&self.pins, self.pins.trim_end_matches('=').len() * 3 / 8).map_or(0, |words| words.into_iter().filter(|word| *word != KEEP_PIN).count())
    }

    /// 🔓️ The pin of every slot the payload changes, read against `base`.
    pub fn listed<'a>(&'a self, base: &'a Wfc2dSnapshot) -> Result<HashMap<&'a str, Option<&'a str>>, Unreadable> {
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
        let words = unpack_slot_words(&self.pins, ids.len()).ok_or(Unreadable::Payload)?;
        let mut listed = HashMap::new();
        for (id, word) in ids.into_iter().zip(words) {
            if positional && word == KEEP_PIN {
                continue;
            }
            let pin = match word {
                UNPIN => None,
                index => Some(self.tiles.get(usize::from(index)).ok_or(Unreadable::Payload)?.as_str()),
            };
            if listed.insert(id, pin).is_some() {
                return Err(Unreadable::Payload);
            }
        }
        Ok(listed)
    }
}

impl<Op> MutationKind<Wfc2dSnapshot, Op> for SetSlotPins
where
    Op: protocol::Mutation<Wfc2dSnapshot, Diff = Wfc2dDiff> + From<SetSlotPins>,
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

impl<Op> protocol::ColdMutationKind<Wfc2dSnapshot, Op> for SetSlotPins
where
    Op: protocol::ColdMutation<Wfc2dSnapshot, ReferenceDiff = Wfc2dDiff> + From<SetSlotPins>,
{
    fn diff(&self, base: &Wfc2dSnapshot) -> protocol::MutationOutcome<Wfc2dDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &Wfc2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️SetSlotPins
