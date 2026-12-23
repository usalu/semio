#!/usr/bin/env python3
"""🏗️ Builds wfc3d-keep-solution.patch: run with a working directory holding `a/` (the tree) and `b/` (a copy to edit)."""
import glob, json, os, re, base64, hashlib, copy

P = os.getcwd()
W = glob.glob(P + '/b/*s/*/*wfc')[0]
A = glob.glob(W + '/*/*3d')[0]
S = glob.glob(A + '/*/*1/*/*any')[0]
def one(pattern, root=None):
    found = glob.glob((root or S) + '/' + pattern)
    assert len(found) == 1, (pattern, found)
    return found[0]
E = one('*editor')
M = one('*schema/*mutations')
F = one('*modes/*edit/*tools/*fill', E)
T = one('*transient', E)
def read(path):
    return open(path, encoding='utf-8').read()
def write(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    open(path, 'w', encoding='utf-8').write(text)
def sub(path, old, new, count=1):
    text = read(path)
    found = text.count(old)
    assert found == count if count else found > 0, (path[-80:], old[:120], found)
    write(path, text.replace(old, new))
def resub(path, pattern, new, count=1, flags=re.S):
    text = read(path)
    result, found = re.subn(pattern, lambda _: new, text, flags=flags)
    assert found == count, (path[-80:], pattern[:120], found)
    write(path, result)

#region g_mutation

snapshot = one('*schema/*snapshot/🦀️.rs')
write(snapshot, read(snapshot).rstrip('\n') + '''

//#region 🗜️PackedSlots
/// 🕳️ The packed word of a slot that holds nothing.
pub const WFC_3D_NO_TILE: u16 = u16::MAX;

/// 🗜️ One little-endian u16 per slot in document order as padded base64: the words of 65536 slots are 174764 characters whatever the ids are.
pub fn pack_slot_words(words: &[u16]) -> String {
    base64_codec::base64_standard_encode(words.iter().flat_map(|word| word.to_le_bytes()).collect::<Vec<u8>>())
}

/// 🔓️ The words of exactly `slots` slots, else `None`.
pub fn unpack_slot_words(cells: &str, slots: usize) -> Option<Vec<u16>> {
    let bytes = base64_codec::base64_standard_decode(cells).ok()?;
    (bytes.len() == slots.checked_mul(2)?).then(|| bytes.chunks_exact(2).map(|pair| u16::from_le_bytes([pair[0], pair[1]])).collect())
}

/// 🪪️ SHA-256 hex over the slot ids and then the tile ids in document order, every id after its u32 LE byte length and the two lists separated by four 0xFF bytes: what packed words are indexed against.
pub fn slot_layout_digest(snapshot: &Wfc3dSnapshot) -> String {
    let mut bytes = Vec::new();
    let mut push = |id: &str| {
        bytes.extend_from_slice(&(id.len() as u32).to_le_bytes());
        bytes.extend_from_slice(id.as_bytes());
    };
    snapshot.slots.iter().for_each(|slot| push(&slot.id));
    bytes.extend_from_slice(&u32::MAX.to_le_bytes());
    let mut push = |id: &str| {
        bytes.extend_from_slice(&(id.len() as u32).to_le_bytes());
        bytes.extend_from_slice(id.as_bytes());
    };
    snapshot.tiles.iter().for_each(|tile| push(&tile.id));
    semio_framework_hash::sha256_hex(&bytes)
}
//#endregion 🗜️PackedSlots
''')
cargo = one('*schema/*snapshot/*packages/*rust/Cargo.toml')
up = '../' * 13
sub(cargo, '[dependencies]\n', '[dependencies]\nbase64_codec = { path = "' + up + '🧰️framework/🔨️modules/🚪️io/🔤️base64/📦️packages/🦀️rust", package = "semio-framework-io-base64" }\nsemio-framework-hash = { workspace = true }\n')

leaf = M + '/🧷️set-slot-pins'
write(leaf + '/🦀️.rs', '''//! 🧷️ `wfc3d` mutation — `SetSlotPins`: sets the pins of any number of slots in one row, packed, so keeping a finished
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
''')
write(leaf + '/🔺️diff/🦀️.rs', '''//! 🔺️ Sparse diff builder for `SetSlotPins` — one patch per slot whose pin really moves. Words packed for another slot or
//! tile list are refused whole.

use crate::diff::{Wfc3dDiff, Wfc3dOptionalText, Wfc3dSlotPatch, Wfc3dSlotsDelta, Wfc3dSlotsModification};
use crate::schema::snapshot::Wfc3dSnapshot;
use semio_s_artifact_wfc_3d_snapshot::standards::v1::subsets::any::schema::snapshot::{slot_layout_digest, unpack_slot_words};

pub fn diff(payload: &super::SetSlotPins, base: &Wfc3dSnapshot) -> protocol::MutationOutcome<Wfc3dDiff> {
    if payload.layout != slot_layout_digest(base) {
        return protocol::MutationOutcome::error("mutation.target-missing", "The slots or tiles changed after these pins were packed.".to_string(), Vec::<String>::new());
    }
    let Some(words) = unpack_slot_words(&payload.pins, base.slots.len()) else {
        return protocol::MutationOutcome::error("mutation.invariant", "The pins do not hold one word per slot.".to_string(), Vec::<String>::new());
    };
    let mut modified = Vec::new();
    for (slot, word) in base.slots.iter().zip(words) {
        let pin = match word {
            super::KEEP_PIN => continue,
            super::UNPIN => None,
            index => match base.tiles.get(usize::from(index)) {
                Some(tile) => Some(tile.id.clone()),
                None => return protocol::MutationOutcome::error("mutation.invariant", "The pins name a tile the document does not have.".to_string(), Vec::<String>::new()),
            },
        };
        if slot.pinned_tile_id != pin {
            modified.push(Wfc3dSlotsModification { id: slot.id.clone(), patch: Wfc3dSlotPatch { pinned_tile_id: Some(Wfc3dOptionalText { value: pin }), ..Default::default() } });
        }
    }
    if modified.is_empty() {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "Every named slot already has that pin.".to_string());
    }
    protocol::MutationOutcome::new(Wfc3dDiff { slots: Wfc3dSlotsDelta { modified, ..Default::default() }, ..Default::default() })
}
''')
write(leaf + '/↩️inverse/🦀️.rs', '''//! ↩️ Inverse for `SetSlotPins` — the same mutation carrying the prior pin of every slot that moves.

use crate::schema::snapshot::Wfc3dSnapshot;
use crate::standards::v1::subsets::any::schema::mutations::set_slot_pins::set_slot_pins;
use semio_s_artifact_wfc_3d_snapshot::standards::v1::subsets::any::schema::snapshot::{pack_slot_words, slot_layout_digest, unpack_slot_words};

pub fn inverse<Op>(payload: &super::SetSlotPins, base: &Wfc3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::set_slot_pins::SetSlotPins>,
{
    let layout = slot_layout_digest(base);
    let Some(words) = unpack_slot_words(&payload.pins, base.slots.len()).filter(|_| payload.layout == layout) else {
        return Ok(Vec::new());
    };
    let index: std::collections::HashMap<&str, u16> = base.tiles.iter().zip(0..super::UNPIN).map(|(tile, index)| (tile.id.as_str(), index)).collect();
    let mut prior = vec![super::KEEP_PIN; words.len()];
    let mut moves = false;
    for ((slot, word), held) in base.slots.iter().zip(words).zip(prior.iter_mut()) {
        let pin = match word {
            super::KEEP_PIN => continue,
            super::UNPIN => None,
            tile => match base.tiles.get(usize::from(tile)) {
                Some(tile) => Some(tile.id.as_str()),
                None => return Ok(Vec::new()),
            },
        };
        if slot.pinned_tile_id.as_deref() == pin {
            continue;
        }
        *held = match &slot.pinned_tile_id {
            None => super::UNPIN,
            Some(previous) => *index.get(previous.as_str()).ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "A slot is pinned to a tile the document does not have."))?,
        };
        moves = true;
    }
    Ok(if moves { vec![set_slot_pins(layout, pack_slot_words(&prior))] } else { Vec::new() })
}
''')
manifest = json.loads(read(M + '/🚧️restrict-slot/🔣️.json'))
manifest.update({"owner": manifest["owner"].replace('🚧️restrict-slot', '🧷️set-slot-pins'), "semanticKind": "set-slot-pins", "displayName": "Set Slot Pins", "emoji": "🧷️", "aggregateVariant": "SetSlotPins", "binaryTag": 22})
write(leaf + '/🔣️.json', json.dumps(manifest, ensure_ascii=False, indent=2) + '\n')
schema = {"$schema": "http://json-schema.org/draft-07/schema#", "$id": "https://json.schemas.assets.semio-tech.com/s/wfc/wfc3d/1/any/mutation/set-slot-pins/schema.json", "title": "SetSlotPins", "type": "object", "additionalProperties": False, "required": ["layout", "pins"], "properties": {
    "layout": {"type": "string", "pattern": "^[0-9a-f]{64}$", "x-semio-ui": {"role": "value", "label": {"en": "Slot and tile layout", "de": "Slot- und Kachelanordnung"}, "group": "record", "order": 10}},
    "pins": {"type": "string", "pattern": "^[A-Za-z0-9+/]*={0,2}$", "maxLength": 174764, "x-semio-ui": {"role": "value", "label": {"en": "Pins", "de": "Anheftungen"}, "description": {"en": "One little-endian 16-bit word per slot in document order: a tile index, 0xFFFE to unpin, 0xFFFF to leave.", "de": "Ein 16-Bit-Wort (Little Endian) je Slot in Dokumentreihenfolge: ein Kachelindex, 0xFFFE zum Lösen, 0xFFFF zum Belassen."}, "group": "record", "order": 20}}}}
write(leaf + '/🧬️schema/🔣️.json', json.dumps(schema, ensure_ascii=False, indent=2) + '\n')

sub(one('*packages/*rust/*mirror/🦀️.rs', M), '''                        #[path = "."]
                        pub mod delete_tile {''', '''                        #[path = "."]
                        pub mod set_slot_pins {
                            #[path = "../../../🧷️set-slot-pins/🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../../../🧷️set-slot-pins/🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../../../🧷️set-slot-pins/↩️inverse/🦀️.rs"]
                            pub mod inverse;
                            #[cfg(test)]
                            #[path = "../../../🧷️set-slot-pins/🧪️tests/🧷️pins/🦀️.rs"]
                            pub mod tests_pins_the_whole_solution;
                        }
                        #[path = "."]
                        pub mod delete_tile {''')

agg = M + '/🦀️.rs'
sub(agg, 'schema = "wfc3d", reference = Wfc3dSnapshot, reference_diff = Wfc3dDiff)]', 'schema = "wfc3d", reference = Wfc3dSnapshot, reference_diff = Wfc3dDiff, sync_bounded(SetSlotPins))]')
sub(agg, '    RestrictSlot(crate::standards::v1::subsets::any::schema::mutations::restrict_slot::RestrictSlot),\n', '    RestrictSlot(crate::standards::v1::subsets::any::schema::mutations::restrict_slot::RestrictSlot),\n    SetSlotPins(crate::standards::v1::subsets::any::schema::mutations::set_slot_pins::SetSlotPins),\n')
sub(agg, '    "restrict-slot",\n];', '    "restrict-slot",\n    "set-slot-pins",\n];')
write(agg, read(agg).replace('//#endregion 🔖️ConcreteBuilders', '''
/// 🏗️ Builder of the `set_slot_pins` leaf for this aggregate; the leaf builder stays generic over its aggregate.
pub fn set_slot_pins(layout: String, pins: String) -> Wfc3dMutation {
    crate::standards::v1::subsets::any::schema::mutations::set_slot_pins::set_slot_pins::<Wfc3dMutation>(layout, pins)
}
//#endregion 🔖️ConcreteBuilders'''))
sub(M + '/🎯️history-target/🦀️.rs', 'ChangeSeed(_) | ChangeSolver(_) => None,', 'ChangeSeed(_) | ChangeSolver(_) | SetSlotPins(_) => None,')

resub(M + '/🔣️.json', r'("restrict-slot/schema\.json"\s*\}\s*\}\s*)\n(\s*)\]', None) if False else None
text = read(M + '/🔣️.json')
head, tail = text.rsplit(']', 1)
write(M + '/🔣️.json', head.rstrip() + ',\n    {\n      "type": "object",\n      "additionalProperties": false,\n      "required": ["SetSlotPins"],\n      "properties": {\n        "SetSlotPins": {\n          "$ref": "https://json.schemas.assets.semio-tech.com/s/wfc/wfc3d/1/any/mutation/set-slot-pins/schema.json"\n        }\n      }\n    }\n  ]' + tail)
sub(M + '/🛰️.proto', '    RestrictSlot restrict_slot = 22;\n', '    RestrictSlot restrict_slot = 22;\n    SetSlotPins set_slot_pins = 23;\n')
sub(M + '/🛰️.proto', 'message RestrictSlot { string id = 1; repeated string tile_ids = 2; }\n', 'message RestrictSlot { string id = 1; repeated string tile_ids = 2; }\nmessage SetSlotPins { string layout = 1; string pins = 2; }\n')
sub(M + '/🔗️.graphql', 'type RestrictSlot { id: String! tileIds: [String!]! }\n', 'type RestrictSlot { id: String! tileIds: [String!]! }\ntype SetSlotPins { layout: String! pins: String! }\n')
sub(M + '/🔗️.graphql', '  | RestrictSlot', '  | RestrictSlot\n  | SetSlotPins')
ts = M + '/🟦️.ts'
sub(ts, 'export interface RestrictSlot { id: string; tileIds: string[]; }\n', 'export interface RestrictSlot { id: string; tileIds: string[]; }\nexport interface SetSlotPins { layout: string; pins: string; }\n')
sub(ts, '  | { RestrictSlot: RestrictSlot };', '  | { RestrictSlot: RestrictSlot }\n  | { SetSlotPins: SetSlotPins };')
sub(ts, '  "restrict-slot",\n] as const;', '  "restrict-slot",\n  "set-slot-pins",\n] as const;')

io = one('*io/*text/*mutations/🦀️.rs')
sub(io, '    RestrictSlot {\n        id: String,\n        tile_ids: Option<Vec<String>>,\n    },\n', '    RestrictSlot {\n        id: String,\n        tile_ids: Option<Vec<String>>,\n    },\n    SetSlotPins {\n        layout: String,\n        pins: String,\n    },\n')
sub(io, '        Wfc3dMutation::MoveSlot(MoveSlot { id, x, y, z }) => Wfc3dOperationDsl::MoveSlot', '        Wfc3dMutation::SetSlotPins(SetSlotPins { layout, pins }) => Wfc3dOperationDsl::SetSlotPins { layout: layout.clone(), pins: pins.clone() },\n        Wfc3dMutation::MoveSlot(MoveSlot { id, x, y, z }) => Wfc3dOperationDsl::MoveSlot')
sub(io, '        Wfc3dOperationDsl::MoveSlot { id, x, y, z } => Wfc3dMutation::MoveSlot', '        Wfc3dOperationDsl::SetSlotPins { layout, pins } => Wfc3dMutation::SetSlotPins(SetSlotPins { layout, pins }),\n        Wfc3dOperationDsl::MoveSlot { id, x, y, z } => Wfc3dMutation::MoveSlot')
sub(io, 'use crate::schema::mutations::restrict_slot::RestrictSlot;\n', 'use crate::schema::mutations::restrict_slot::RestrictSlot;\nuse crate::schema::mutations::set_slot_pins::SetSlotPins;\n')
binary = one('*io/*binary/*mutations/*original/🦀️.rs')
sub(binary, 'RestrictSlot { id: String, tile_ids: Option<Vec<String>> },\n', 'RestrictSlot { id: String, tile_ids: Option<Vec<String>> },\n    SetSlotPins { layout: String, pins: String },\n')
sub(binary, '        WireOperation::MoveSlot { id, x, y, z } =>', '        WireOperation::SetSlotPins { layout, pins } => Wfc3dMutation::SetSlotPins(SetSlotPins { layout, pins }),\n        WireOperation::MoveSlot { id, x, y, z } =>')
resub(binary, r'move_slot::MoveSlot, pin_slot::PinSlot, resize_slot::ResizeSlot, restrict', 'move_slot::MoveSlot, pin_slot::PinSlot, resize_slot::ResizeSlot, set_slot_pins::SetSlotPins, restrict')
sub(one('*io/*binary/*mutations/📡️.protocol.semio'), 'record restrict-slot tag=21\nfield body bytes', 'record restrict-slot tag=21\nfield body bytes\nrecord set-slot-pins tag=22\nfield body bytes')
for name, old, new in [('🅰️.g4', "'restrict-slot'", "'restrict-slot' | 'set-slot-pins'"), ('🔤️.ebnf', '"restrict-slot"', '"restrict-slot" | "set-slot-pins"'), ('📖️.grammar.semio', '"restrict-slot"', '"restrict-slot" / "set-slot-pins"')]:
    sub(one('*io/*text/*mutations/' + name), old, new)
print('mutation ok')

#endregion g_mutation

#region g_editor
SNAP = 'semio_s_artifact_wfc_3d_snapshot::standards::v1::subsets::any::schema::snapshot'

p = T + '/🦀️.rs'
resub(p, r'/// 🏁 One solved slot.*?pub struct Wfc3dAssignment \{.*?\n\}\n\n/// 🫧️ `Wfc3dEditor::Transient` — the inferred assignment in the document\'s own slot order, plus the\n/// contradiction verdict the preview banner reads\.\n', '''/// 🫧️ `Wfc3dEditor::Transient` — the inferred assignment packed in the slot order of the revision it was solved on, one tile
/// index per slot, plus the contradiction verdict the preview banner reads.
''')
sub(p, '    #[dsl(table)]\n    pub assignments: Vec<Wfc3dAssignment>,\n', '    pub cells: String,\n')
resub(p, r'/// 🗺️ Every slot\'s assigned tile, indexed once.*?\n//#endregion 🔖️Transient', '''/// 🗜️ The packed cells of one assignment over `slots` and `tiles` in document order; empty when no slot has a tile.
pub fn packed_cells<'a, 'b>(slots: impl Iterator<Item = &'b str>, tiles: impl Iterator<Item = &'b str>, assigned: impl Fn(&str) -> Option<&'a str>) -> String {
    let index: std::collections::HashMap<&str, u16> = tiles.zip(0..''' + SNAP + '''::WFC_3D_NO_TILE).collect();
    let words: Vec<u16> = slots.map(|slot| assigned(slot).and_then(|tile| index.get(tile).copied()).unwrap_or(''' + SNAP + '''::WFC_3D_NO_TILE)).collect();
    if words.iter().all(|word| *word == ''' + SNAP + '''::WFC_3D_NO_TILE) {
        return String::new();
    }
    ''' + SNAP + '''::pack_slot_words(&words)
}

fn words(transient: &Wfc3dTransient) -> Vec<u16> {
    ''' + SNAP + '''::unpack_slot_words(&transient.cells, transient.cells.trim_end_matches('=').len() * 3 / 8).unwrap_or_default()
}

/// 🔢️ How many slots the last solve assigned.
pub fn solved_count(transient: &Wfc3dTransient) -> usize {
    words(transient).into_iter().filter(|word| *word != ''' + SNAP + '''::WFC_3D_NO_TILE).count()
}

/// 🗺️ Every assigned slot's tile over the document of the solved revision, decoded once so a render looks each slot up in
/// constant time; empty when the cells do not fit the document.
pub fn assignment_index<'a>(transient: &Wfc3dTransient, document: &'a ''' + SNAP + '''::Wfc3dSnapshot) -> std::collections::HashMap<&'a str, &'a str> {
    let words = words(transient);
    if words.len() != document.slots.len() {
        return Default::default();
    }
    document.slots.iter().zip(words).filter_map(|(slot, word)| Some((slot.id.as_str(), document.tiles.get(usize::from(word))?.id.as_str()))).collect()
}

//#endregion 🔖️Transient''')

p = T + '/🧬️schema/🧬️mutations/🏁️set-solve/🦀️.rs'
sub(p, 'use crate::editor::wfc3d::transient::Wfc3dAssignment;\n', '')
sub(p, '    #[dsl(table)]\n    pub assignments: Vec<Wfc3dAssignment>,\n', '    pub cells: String,\n')
sub(p, 'vec!["assignments".into()]', 'vec!["cells".into()]')
sub(p, 'assignments: (base.assignments != self.assignments).then(|| self.assignments.clone())', 'cells: (base.cells != self.cells).then(|| self.cells.clone())')
sub(p, 'Self { assignments: base.assignments.clone(),', 'Self { cells: base.cells.clone(),')
sub(p, 'assignments: Some(value.assignments),', 'cells: Some(value.cells),')
sub(p, 'SetSolve { assignments: root.assignments,', 'SetSolve { cells: root.cells,')
p = T + '/🧬️schema/🧬️mutations/🦀️.rs'
sub(p, 'use crate::editor::wfc3d::transient::{Wfc3dTransient, Wfc3dAssignment};', 'use crate::editor::wfc3d::transient::Wfc3dTransient;')
sub(p, 'pub assignments: Option<Vec<Wfc3dAssignment>>,', 'pub cells: Option<String>,')
sub(p, '{ assignments: Vec<Wfc3dAssignment>, contradiction: bool,', '{ cells: String, contradiction: bool,')
sub(p, '{ assignments, contradiction, source_revision }', '{ cells, contradiction, source_revision }')
sub(p, 'self.assignments.is_none() &&', 'self.cells.is_none() &&')
sub(p, 'assignments: self.assignments.as_ref().map(|_| base.assignments.clone()),', 'cells: self.cells.as_ref().map(|_| base.cells.clone()),')
sub(p, '''        if later.assignments.is_some() {
            self.assignments = later.assignments;
        }''', '''        if later.cells.is_some() {
            self.cells = later.cells;
        }''')
sub(p, '''        if let Some(value) = &self.assignments {
            unpublished.assignments.clone_from(value);
        }''', '''        if let Some(value) = &self.cells {
            unpublished.cells.clone_from(value);
        }''')
p = T + '/🧪️testing/🦀️.rs'
sub(p, 'use super::{Wfc3dTransient, Wfc3dAssignment};', 'use super::{packed_cells, Wfc3dTransient};')
sub(p, 'Ok(commit) => Wfc3dTransient { source_revision: Vec::new(), contradiction: false, assignments: commit.assignments.into_iter().map(|(slot_id, tile_id)| Wfc3dAssignment { slot_id, tile_id }).collect() },', 'Ok(commit) => Wfc3dTransient { source_revision: Vec::new(), contradiction: false, cells: packed_cells(document.slots.iter().map(|slot| slot.id.as_str()), document.tiles.iter().map(|tile| tile.id.as_str()), |slot| commit.assignments.get(slot).map(String::as_str)) },')

fill = F + '/🦀️.rs'
resub(fill, r'    /// 🪪️ Only a finished payload of the current command source may replace the solve cache\.\n    pub fn completed_for.*?\n\n', '')
resub(fill, r'    /// 🏁️ The `SetSolve` mutations a successful \(or contradictory\) finish publishes\.\n    pub fn into_transient.*?\n//#region 🧩️Parts', '''    /// 🏁️ The solve cache this payload's assignment is over the document it was solved on.
    pub fn into_transient(&self, document: &Wfc3dSnapshot) -> crate::editor::wfc3d::transient::Wfc3dTransient {
        self.packed_over(document.slots.iter().map(|slot| slot.id.as_str()), document.tiles.iter().map(|tile| tile.id.as_str()))
    }

    fn packed_over<'a>(&self, slots: impl Iterator<Item = &'a str>, tiles: impl Iterator<Item = &'a str>) -> crate::editor::wfc3d::transient::Wfc3dTransient {
        crate::editor::wfc3d::transient::Wfc3dTransient {
            cells: crate::editor::wfc3d::transient::packed_cells(slots, tiles, |slot| self.assignments.get(slot).and_then(Option::as_deref)),
            contradiction: self.contradiction,
            source_revision: self.source_revision.clone(),
        }
    }
}

//#region 🧩️Parts''')
sub(fill, '/// 📏️ The most JSON bytes of list entries one part carries; a tick and a finished result split at the same size.', '/// 📏️ The most JSON bytes of list entries one part of a tick carries.')
resub(fill, r'fn commit_fill_effect\(payload: &Wfc3dFillTickPayload\) -> Effect \{\n    let args = semio_framework::dsl_value!\(\{ "payloadJson": semio_framework_pack_json::to_json_string\(payload\) \}\);', '''fn commit_fill_effect(solve: &SetSolve) -> Effect {
    let args = semio_framework::dsl_value!({ "payloadJson": semio_framework_pack_json::to_json_string(solve) });''')
sub(fill, '    /// 🏁️ Settles the run as complete under `reason`; a stored result is sent in the same parts as a tick and applied once all arrived.', '    /// 🏁️ Settles the run as complete under `reason`; a stored result travels packed, so it is one message at any size.')
sub(fill, 'self.commit = store.then(|| (payload.set_solve_mutations(), payload.clone().into_parts(FILL_PART_BYTES).iter().map(commit_fill_effect).collect()));', '''self.commit = store.then(|| {
            let solve = self.ledger.solve(&payload);
            let effects = vec![commit_fill_effect(&solve)];
            (vec![solve.into()], effects)
        });''')
sub(fill, '    fn slot_of(&self, node: u32) -> Option<String> {', '''    /// 🗜️ The `SetSolve` of `payload`'s assignment, packed over this run's slot and tile order.
    pub fn solve(&self, payload: &Wfc3dFillTickPayload) -> SetSolve {
        let packed = payload.packed_over(self.slots.iter().map(String::as_str), self.tiles.iter().map(String::as_str));
        SetSolve { cells: packed.cells, contradiction: packed.contradiction, source_revision: packed.source_revision }
    }

    fn slot_of(&self, node: u32) -> Option<String> {''')

problem = F + '/🧮️problem/🦀️.rs'
resub(problem, r'static PARTS: Mutex<BTreeMap<u32, super::Wfc3dFillJoin>>.*?\n/// 🚪️ Drops', '/// 🚪️ Drops')
sub(problem, ' || PARTS.lock().is_ok_and(|parts| parts.contains_key(&instance))', '')
sub(problem, '''    if let Ok(mut parts) = PARTS.lock() {
        parts.remove(&instance);
    }
''', '')
sub(problem, '    pub fn get(instance: u32, revision: &[u8]) -> BTreeMap<String, String> {', '''    /// 🕰️ Whether the instance shows an assignment of another revision.
    pub fn is_stale(instance: u32, revision: &[u8]) -> bool {
        SHOWN.lock().is_ok_and(|shown| shown.get(&instance).is_some_and(|(source, assignments)| source != revision && !assignments.is_empty()))
    }

    pub fn get(instance: u32, revision: &[u8]) -> BTreeMap<String, String> {''')

batch = E + '/🧺️batch-commands/🦀️.rs'
sub(batch, 'use crate::mutations::restrict_slot;\n', 'use crate::mutations::{restrict_slot, set_slot_pins};\nuse crate::schema::mutations::set_slot_pins::KEEP_PIN;\nuse ' + SNAP + '::{pack_slot_words, slot_layout_digest};\n')
sub(batch, '    pub shown: BTreeMap<String, String>,\n', '    pub shown: BTreeMap<String, String>,\n    pub stale: bool,\n')
resub(batch, r'    /// 🪪️ The scope of one command of an app instance on one document revision: its selection, and what its preview\n.*?\n    /// 🪟️', '''    /// 🪪️ The scope of one command of an app instance on one document revision: its selection, what its preview shows, and
    /// whether the preview still shows another revision.
    pub fn of(instance: u32, revision: &[u8; 32], selected: &[String]) -> Self {
        let shown = Wfc3dShownAssignments::get(instance, revision);
        let stale = shown.is_empty() && Wfc3dShownAssignments::is_stale(instance, revision);
        Self { instance, selected: selected.to_vec(), shown, stale, window_id: None }
    }

    /// 🪟️''')
resub(batch, r'            if scope\.shown\.is_empty\(\) \{\n                return Err\(fault\("wfc3d\.preview\.nothing-shown".*?\n        \}\n        Wfc3dEditorCommand::CollapseSelectedSlots', '''            if scope.shown.is_empty() {
                return Err(if scope.stale {
                    fault("wfc3d.preview.stale", "The document changed after this solve. Solve again, then keep the result.")
                } else {
                    fault("wfc3d.preview.nothing-shown", "Solve first, then keep what the preview shows.")
                });
            }
            batch(kept_pins(document, &slots, &scope.shown))
        }
        Wfc3dEditorCommand::CollapseSelectedSlots''')
sub(batch, '/// 🧺️ The emission of one multi-slot command;', '''/// 🧷️ The one packed mutation that pins every slot of `slots` to the tile `shown` has for it, or nothing when no pin moves.
fn kept_pins(document: &Wfc3dSnapshot, slots: &BTreeSet<String>, shown: &BTreeMap<String, String>) -> Vec<Wfc3dMutation> {
    let index: BTreeMap<&str, u16> = document.tiles.iter().zip(0..KEEP_PIN - 1).map(|(tile, index)| (tile.id.as_str(), index)).collect();
    let words: Vec<u16> = document
        .slots
        .iter()
        .map(|slot| shown.get(&slot.id).filter(|tile| slots.contains(&slot.id) && slot.pinned_tile_id.as_ref() != Some(*tile)).and_then(|tile| index.get(tile.as_str()).copied()).unwrap_or(KEEP_PIN))
        .collect();
    if words.iter().all(|word| *word == KEEP_PIN) {
        return Vec::new();
    }
    vec![set_slot_pins(slot_layout_digest(document), pack_slot_words(&words))]
}

/// 🧺️ The emission of one multi-slot command;''')

routes = E + '/🧵️retained-commands/🦀️.rs'
resub(routes, r'/// 📬️ A stored solve of the largest admitted result.*?\n', '/// 📬️ Two complete solve records and their sparse diff fit within the admitted tick carrier.\n', flags=0)
sub(routes, 'pub const WFC_3D_RETAINED_OUTPUT_BYTES: usize = 1 << 25;', 'pub const WFC_3D_RETAINED_OUTPUT_BYTES: usize = 4 * semio_framework_tool_run::TOOL_RUN_TICK_BYTES_MAX + 16_384;')
resub(routes, r'/// edit fit inside `WFC_3D_RETAINED_WORK_ITEMS`\..*?\npub\(super\) fn', '''/// edit fit inside `WFC_3D_RETAINED_WORK_ITEMS`. Starting a solve, storing its packed result and keeping it as one packed
/// mutation are admitted at any size.
pub(super) fn''')
sub(routes, 'if id == "solve" || id == fill::COMMIT_FILL_ACTION_ID {', 'if id == "solve" || id == "keep-preview" || id == fill::COMMIT_FILL_ACTION_ID {')
sub(routes, 'Wfc3dCommandScope::of(input.operation.app_instance_id, &input.operation.canonical_base_revision, selected, None)', 'Wfc3dCommandScope::of(input.operation.app_instance_id, &input.operation.canonical_base_revision, selected)')
resub(routes, r'                let part = fill::decode_fill_payload\(payload_json\.as_bytes\(\)\).*?\n                whole\.map_or_else\(Vec::new, \|payload\| payload\.set_solve_mutations\(\)\)\n', '''                let solve: crate::editor::wfc3d::transient::SetSolve = semio_framework_pack_json::from_json_str(payload_json, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|_| Fault::from("wfc3d-commit-fill-payload"))?;
                if crate::editor::wfc3d::transient::source_matches(&solve.source_revision, Some(&input.operation.canonical_base_revision)) { vec![solve.into()] } else { Vec::new() }
''')

gv = E + '/🔗️graph-view-and-editor/🦀️.rs'
sub(gv, 'Wfc3dCommandScope::of(operation.app_instance_id, &operation.canonical_base_revision, selected, None)', 'Wfc3dCommandScope::of(operation.app_instance_id, &operation.canonical_base_revision, selected)')
sub(gv, '(None, _) if transient.assignments.is_empty() &&', '(None, _) if transient.cells.is_empty() &&')
sub(gv, '            ("wfc3d.window.required",', '            ("wfc3d.preview.stale", LocalizedLabel::native("The document changed after this solve. Solve again, then keep the result.", "Das Dokument wurde nach dieser Lösung geändert. Erneut lösen und das Ergebnis dann übernehmen.")),\n            ("wfc3d.window.required",')

preview = one('*modes/*edit/*windows/*preview/🦀️.rs', E)
sub(preview, 'let assigned = assignment_index(transient);', 'let assigned = assignment_index(transient, document);')
sub(preview, 'status_json(document, &payload.into_transient(), locale)', 'status_json(document, &payload.into_transient(document), locale)')
sub(preview, 'transient.assignments.len() };', 'solved_count(transient) };')
sub(preview, 'use crate::editor::wfc3d::transient::{assignment_index, Wfc3dTransient};', 'use crate::editor::wfc3d::transient::{assignment_index, solved_count, Wfc3dTransient};')
scene = one('*modes/*edit/*windows/*preview/*scene/🦀️.rs', E)
sub(scene, 'assignment_index(transient).into_iter()', 'assignment_index(transient, document).into_iter()')
viewer = one('*viewer/*modes/*view/*windows/*preview/🦀️.rs')
sub(viewer, '!transient.assignments.is_empty()', '!transient.cells.is_empty()')
print('editor ok')

#endregion g_editor

#region g_tests
import copy
FIX = one('*tests/*fixtures/*mutations')
dump = lambda v: json.dumps(v, ensure_ascii=False, separators=(',', ':'))
pack = lambda words: base64.b64encode(b''.join(w.to_bytes(2, 'little') for w in words)).decode()
def digest(slots, tiles):
    seq = lambda ids: b''.join(len(i.encode()).to_bytes(4, 'little') + i.encode() for i in ids)
    return hashlib.sha256(seq(slots) + b'\xff' * 4 + seq(tiles)).hexdigest()
before = json.loads(read(one('*restrict-slot/*narrows*/*snapshot/*before/*.json', FIX)))
slots = [s['id'] for s in before['slots']]
tiles = [t['id'] for t in before['tiles']]
layout = digest(slots, tiles)
fields = ['x', 'y', 'z', 'width', 'height', 'depth', 'restrictedTileIds', 'pinnedTileId']
empty = lambda: {"removed": [], "inserted": [], "moved": [], "modified": []}
def diff(pins):
    out = {"schema": None, "seed": None, "solver": None, "slots": empty(), "edges": empty(), "tiles": empty(), "rules": empty()}
    for identifier, tile in pins:
        patch = dict.fromkeys(fields)
        patch['pinnedTileId'] = {"value": tile}
        out['slots']['modified'].append({"id": identifier, "patch": patch})
    return out
def pinned(document, pins):
    after = copy.deepcopy(document)
    for identifier, tile in pins:
        slot = next(s for s in after['slots'] if s['id'] == identifier)
        slot.pop('pinnedTileId', None)
        if tile is not None:
            slot['pinnedTileId'] = tile
    return after
CASES = {'🧷️pins-the-whole-solution': ('pins-the-whole-solution', before, layout, [0, 1, 1], [('corridor', 'corridor'), ('room-a', 'room'), ('room-b', 'room')], {"status": "applied"})}
solved = pinned(before, CASES['🧷️pins-the-whole-solution'][4])
CASES['🔀️releases-a-pin-and-keeps-the-rest'] = ('releases-a-pin-and-keeps-the-rest', solved, layout, [0xFFFE, 0, 0xFFFF], [('corridor', None), ('room-a', 'corridor')], {"status": "applied"})
CASES['⛔️refuses-a-changed-layout'] = ('refuses-a-changed-layout', before, '0' * 64, [0, 1, 1], [], {"status": "rejected", "messages": [{"level": "error", "code": "mutation.target-missing"}]})
for directory, (_, base, named, words, pins, outcome) in CASES.items():
    root = FIX + '/🧷️set-slot-pins/' + directory
    write(root + '/📸️snapshot/⬅️before/🔣️.json', dump(base))
    write(root + '/📸️snapshot/➡️after/🔣️.json', dump(pinned(base, pins)))
    write(root + '/🦠️mutation/🔣️.json', dump({"SetSlotPins": {"layout": named, "pins": pack(words)}}))
    write(root + '/🔺️diff/🔣️.json', dump(diff(pins)))
    write(root + '/🎯️outcome/🔣️.json', dump(outcome))

leaf = M + '/🧷️set-slot-pins/🧪️tests'
large = pack([i % 2 for i in range(65536)])
write(leaf + '/🧫️fixtures/📏️packed-slots.json', json.dumps({"slots": slots, "tiles": tiles, "layout": layout, "words": [0, 1, 65534, 65535], "packed": pack([0, 1, 65534, 65535]), "largeSlots": 65536, "largeCharacters": len(large), "largeSha256": hashlib.sha256(large.encode()).hexdigest(), "largestOperationBytes": 258048}, ensure_ascii=False, indent=2) + '\n')
write(leaf + '/🧷️pins/🟦️.ts', '''/** 🔮️ Independent oracle of the packed slot words and the layout digest, on node's own Buffer and SHA-256. */
import { describe, expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";

const law = JSON.parse(readFileSync(new URL("../🧫️fixtures/📏️packed-slots.json", import.meta.url), "utf8"));
const pack = (words: readonly number[]): string => {
  const bytes = Buffer.alloc(words.length * 2);
  words.forEach((word, index) => bytes.writeUInt16LE(word, index * 2));
  return bytes.toString("base64");
};
const digest = (slots: readonly string[], tiles: readonly string[]): string => {
  const hash = createHash("sha256");
  const list = (ids: readonly string[]) =>
    ids.forEach((id) => {
      const length = Buffer.alloc(4);
      length.writeUInt32LE(Buffer.byteLength(id));
      hash.update(length).update(id);
    });
  list(slots);
  hash.update(Buffer.alloc(4, 0xff));
  list(tiles);
  return hash.digest("hex");
};

describe("wfc3d set-slot-pins", () => {
  test("packs one little-endian word per slot", () => {
    expect(pack(law.words)).toBe(law.packed);
  });

  test("names the slot and tile layout", () => {
    expect(digest(law.slots, law.tiles)).toBe(law.layout);
    expect(digest([...law.slots].reverse(), law.tiles)).not.toBe(law.layout);
  });

  test("keeps the largest document in one operation", () => {
    const packed = pack(Array.from({ length: law.largeSlots }, (_, index) => index % 2));
    expect(packed.length).toBe(law.largeCharacters);
    expect(createHash("sha256").update(packed).digest("hex")).toBe(law.largeSha256);
    expect(packed.length + law.layout.length).toBeLessThan(law.largestOperationBytes);
  });
});
''')
write(leaf + '/🧷️pins/🦀️.rs', '''use crate::mutations::{set_slot_pins, Wfc3dMutation};
use crate::schema::snapshot::Wfc3dSnapshot;
use protocol::{ColdMutation, OpBinary};
use semio_s_artifact_wfc_3d_snapshot::standards::v1::subsets::any::schema::snapshot::{pack_slot_words, slot_layout_digest, unpack_slot_words};

fn law() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/📏️packed-slots.json")).expect("packed slot law")
}

#[test]
fn packed_words_and_layout_match_the_law() {
    let law = law();
    let words: Vec<u16> = law["words"].as_array().unwrap().iter().map(|word| word.as_u64().unwrap() as u16).collect();
    assert_eq!(pack_slot_words(&words), law["packed"].as_str().unwrap());
    assert_eq!(unpack_slot_words(law["packed"].as_str().unwrap(), words.len()), Some(words.clone()));
    assert_eq!(unpack_slot_words(law["packed"].as_str().unwrap(), words.len() + 1), None);
}

#[test]
fn the_largest_document_is_pinned_by_one_operation_and_restored_by_one() {
    let law = law();
    let mut base: Wfc3dSnapshot = crate::examples::two_room_corridor::snapshot();
    let slot = base.slots[0].clone();
    let count = law["largeSlots"].as_u64().unwrap() as usize;
    base.slots = (0..count).map(|index| crate::schema::snapshot::Slot3d { id: format!("slot-{index:05}"), pinned_tile_id: None, restricted_tile_ids: Vec::new(), ..slot.clone() }).collect();
    let operation: Wfc3dMutation = set_slot_pins(slot_layout_digest(&base), pack_slot_words(&(0..count).map(|index| (index % 2) as u16).collect::<Vec<_>>()));
    assert!(operation.encode_op().expect("encodes").len() <= law["largestOperationBytes"].as_u64().unwrap() as usize);
    let inverse = <Wfc3dMutation as ColdMutation<Wfc3dSnapshot>>::inverse(&operation, &base).expect("inverse");
    assert_eq!(inverse.len(), 1);
    let pinned = vcs::apply_mutation(&base, &operation).expect("applies").0;
    assert!(pinned.slots.iter().all(|slot| slot.pinned_tile_id.is_some()));
    assert_eq!(vcs::apply_mutation(&pinned, &inverse[0]).expect("undoes").0, base);
}
''')

py = one('*tests/*mutate-wfc3d-1/🐍️.py')
sub(py, 'import argparse\nimport json\n', 'import argparse\nimport base64\nimport hashlib\nimport json\n')
sub(py, 'def diff_create_tile(document, payload):', '''def layout_digest(document):
    """🪪️ SHA-256 over the length-prefixed slot ids, four 0xFF bytes and the length-prefixed tile ids."""
    listed = lambda rows: b"".join(len(row["id"].encode()).to_bytes(4, "little") + row["id"].encode() for row in rows)
    return hashlib.sha256(listed(document["slots"]) + b"\\xff" * 4 + listed(document["tiles"])).hexdigest()


def pin_words(document, payload):
    """🗜️ One little-endian u16 per slot, or nothing when the length is wrong."""
    packed = base64.b64decode(payload["pins"], validate=True)
    if len(packed) != 2 * len(document["slots"]):
        return None
    return [int.from_bytes(packed[at : at + 2], "little") for at in range(0, len(packed), 2)]


def diff_set_slot_pins(document, payload):
    """🧷️ 0xFFFF leaves a pin, 0xFFFE releases it, anything else pins that tile index."""
    if payload["layout"] != layout_digest(document):
        return empty_diff(), [("error", "mutation.target-missing")]
    words = pin_words(document, payload)
    if words is None or any(word < 0xFFFE and word >= len(document["tiles"]) for word in words):
        return empty_diff(), [("error", "mutation.invariant")]
    delta = empty_diff()
    for slot, word in zip(document["slots"], words):
        if word == 0xFFFF:
            continue
        tile = None if word == 0xFFFE else document["tiles"][word]["id"]
        if slot.get("pinnedTileId") != tile:
            delta["slots"]["patched"].append(patch("slots", slot["id"], pinnedTileId=tile))
    if not delta["slots"]["patched"]:
        return empty_diff(), [("warning", "mutation.no-op")]
    return delta, []


def diff_create_tile(document, payload):''')
sub(py, '    "RestrictSlot": diff_restrict_slot,\n', '    "RestrictSlot": diff_restrict_slot,\n    "SetSlotPins": diff_set_slot_pins,\n')
sub(py, '    if variant == "CreateTile":\n        return', '''    if variant == "SetSlotPins":
        words = pin_words(document, payload)
        if payload["layout"] != layout_digest(document) or words is None:
            return []
        index = {tile["id"]: at for at, tile in enumerate(document["tiles"])}
        prior = []
        for slot, word in zip(document["slots"], words):
            held = slot.get("pinnedTileId")
            tile = held if word == 0xFFFF else None if word == 0xFFFE else document["tiles"][word]["id"]
            prior.append(0xFFFF if tile == held else 0xFFFE if held is None else index[held])
        if all(word == 0xFFFF for word in prior):
            return []
        pins = base64.b64encode(b"".join(word.to_bytes(2, "little") for word in prior)).decode()
        return [{"SetSlotPins": {"layout": payload["layout"], "pins": pins}}]
    if variant == "CreateTile":
        return''')

feature = one('*tests/*mutate-wfc3d-1/🥒️.feature')
row = '      | restrict-slot | restrict-slot | 🚧️restrict-slot/🚧️narrows-room-a-to-the-room-tile |'
lines = read(feature).split('\n')
out = []
for line in lines:
    out.append(line)
    if line.startswith('      | restrict-slot | restrict-slot |'):
        out.append(line.replace('restrict-slot | restrict-slot | 🚧️restrict-slot/🚧️narrows-room-a-to-the-room-tile', 'set-slot-pins | set-slot-pins | 🧷️set-slot-pins/🧷️pins-the-whole-solution'))
assert len(out) == len(lines) + 2
write(feature, '\n'.join(out))

oracles = one('*oracles/*.json')
sub(oracles, '"change-solver",\n        "restrict-slot"\n      ],', '"change-solver",\n        "restrict-slot",\n        "set-slot-pins"\n      ],')
scenarios = ',\n'.join('            {"id": "%s", "directoryName": "%s"}' % (case[0], directory) for directory, case in CASES.items())
sub(oracles, '"directoryName": "⛔️refuses-an-unknown-tile"}\n          ]\n        }\n      ]\n    }\n  ],\n  "mutationManifests"', '"directoryName": "⛔️refuses-an-unknown-tile"}\n          ]\n        },\n        {\n          "mutationId": "set-slot-pins",\n          "sourceMutationDirectoryName": "🧷️set-slot-pins",\n          "mutationDirectoryName": "🧷️set-slot-pins",\n          "scenarios": [\n' + scenarios + '\n          ]\n        }\n      ]\n    }\n  ],\n  "mutationManifests"')
text = read(oracles)
start = text.rindex('        {\n          "id": "restrict-slot",')
end = text.index('\n      ]\n    }\n  ],\n  "oracleHostPackages"', start)
block = text[start:end]
write(oracles, text[:end] + ',\n' + block.replace('"restrict-slot"', '"set-slot-pins"').replace('"RestrictSlot"', '"SetSlotPins"') + text[end:])

unit = one('*schema/*mutations/*tests/*unit/🦀️.rs')
resub(unit, r'assert_eq!\(([^;\n]*?)\b22\b', None) if False else None
mount = one('*tests/*mount-contract/🔣️.json', S + '/🧪️tests/🧫️fixtures/..') if False else one('*tests/*fixtures/*mount-contract/🔣️.json')
text = read(mount)
found = re.findall(r'"restrict-slot"', text)
assert len(found) == 1, found
write(mount, re.sub(r'("restrict-slot")', r'\1, "set-slot-pins"', text))

batch = one('*batch-commands/*tests/*fixtures/*batch.json', E)
print(read(batch)[:2500])
for p in (unit,):
    for i, l in enumerate(read(p).split('\n')[:130]):
        print(i + 1, l[:170])
print('tests ok')

#endregion g_tests

#region g_tests2
unit = one('*schema/*mutations/*tests/*unit/🦀️.rs')
sub(unit, 'assert_eq!(Wfc3dMutation::kinds().len(), 22);', 'assert_eq!(Wfc3dMutation::kinds().len(), 23);')
sub(unit, 'twenty-two kinds', 'twenty-three kinds')
sub(unit, '//#endregion 🧸️Fixtures', '''/// 🧷️ `fixture_base` after the whole solution was kept.
pub fn fixture_base_kept() -> Wfc3dSnapshot {
    let mut snapshot = fixture_base();
    snapshot.slots.iter_mut().for_each(|slot| slot.pinned_tile_id = Some(if slot.id == "corridor" { "corridor" } else { "room" }.into()));
    snapshot
}

/// 🗜️ The packed pin mutation over `base`'s own layout.
fn pins(base: &Wfc3dSnapshot, words: [u16; 3]) -> Wfc3dMutation {
    use semio_s_artifact_wfc_3d_snapshot::standards::v1::subsets::any::schema::snapshot::{pack_slot_words, slot_layout_digest};
    set_slot_pins(slot_layout_digest(base), pack_slot_words(&words))
}
//#endregion 🧸️Fixtures''')
sub(unit, '        ),\n    ]\n}\n/// 🧷️', '        ),\n        ("🧷️set-slot-pins", "🧷️pins-the-whole-solution", fixture_base(), pins(&fixture_base(), [0, 1, 1])),\n        ("🧷️set-slot-pins", "🔀️releases-a-pin-and-keeps-the-rest", fixture_base_kept(), pins(&fixture_base_kept(), [u16::MAX - 1, 0, u16::MAX])),\n    ]\n}\n\n/// 🧷️')
sub(unit, 'fn committed_restriction_vectors_hold()', 'fn committed_vectors_hold()')
sub(unit, '        vector!("🗑️delete-tile/🧹️narrows-the-restriction-on-room-a"),\n', '        vector!("🗑️delete-tile/🧹️narrows-the-restriction-on-room-a"),\n        vector!("🧷️set-slot-pins/🧷️pins-the-whole-solution"),\n        vector!("🧷️set-slot-pins/🔀️releases-a-pin-and-keeps-the-rest"),\n        vector!("🧷️set-slot-pins/⛔️refuses-a-changed-layout"),\n')

editor = one('*tests/*unit/🦀️.rs', E)
sub(editor, 'let gesture_only = ["drag-slots", "set-slot-positions"];', 'let without_command = ["drag-slots", "set-slot-positions", "set-slot-pins"];')
sub(editor, 'assert!(gesture_only.iter().all(|kind| crate::mutations::KINDS.contains(kind)), "the gesture-only kinds are document mutation kinds");', 'assert!(without_command.iter().all(|kind| crate::mutations::KINDS.contains(kind)), "the kinds without a command of their own are document mutation kinds");')
sub(editor, 'assert_eq!(commands.len(), crate::mutations::KINDS.len() - gesture_only.len(), "every document mutation kind but the drag gestures has a command");', 'assert_eq!(commands.len(), crate::mutations::KINDS.len() - without_command.len(), "every document mutation kind but the drag gestures and the kept solution has a command");')
sub(editor, 'use crate::editor::wfc3d::transient::{Wfc3dAssignment, Wfc3dTransient};', 'use crate::editor::wfc3d::transient::{packed_cells, Wfc3dTransient};')
sub(editor, 'assignments: vec![Wfc3dAssignment { slot_id: slot, tile_id: tile("expected") }], ..Default::default() };', 'cells: packed_cells(document.slots.iter().map(|slot| slot.id.as_str()), document.tiles.iter().map(|tile| tile.id.as_str()), |id| (id == slot).then_some(document.tiles[case["expected"].as_u64().unwrap() as usize].id.as_str())), ..Default::default() };')
sub(editor, '''    assert!(applied(&document, &emit.artifact_mutations).slots.iter().all(|slot| slot.pinned_tile_id.as_deref() == Some("room")));
    let one''', '''    assert_eq!(emit.artifact_mutations.len(), 1, "a kept solution is one mutation, so one undo step");
    let kept = applied(&document, &emit.artifact_mutations);
    assert!(kept.slots.iter().all(|slot| slot.pinned_tile_id.as_deref() == Some("room")));
    assert!(scoped(&Wfc3dEditorCommand::KeepPreview { ids: Vec::new() }, &kept, &all).expect("keep again").artifact_mutations.is_empty(), "nothing moves, nothing is recorded");
    let stale = Wfc3dCommandScope { stale: true, ..Default::default() };
    let Err(fault) = scoped(&Wfc3dEditorCommand::KeepPreview { ids: Vec::new() }, &document, &stale) else { panic!("an old solve is not kept") };
    assert_eq!(fault.code.0, "wfc3d.preview.stale");
    let one''')

batch = one('*batch-commands/*tests/*fixtures/*batch.json', E)
sub(batch, '["c", ["c"]]], "mutations": 2 }\n  ]', '["c", ["c"]]], "mutations": 1 }\n  ]') if False else None
lines = read(batch).split('\n')
changed = 0
for i, line in enumerate(lines):
    if '"command": "keep"' in line and '"mutations": 2' in line:
        lines[i] = line.replace('"mutations": 2', '"mutations": 1'); changed += 1
assert changed == 1
write(batch, '\n'.join(lines))
ts = one('*batch-commands/*tests/*batch/🟦️.ts', E)
sub(ts, '  return { slots, mutations };\n}', '  return { slots, mutations: command === "keep" ? Math.min(mutations, 1) : mutations };\n}')

routes = E + '/🧵️retained-commands/🦀️.rs'
sub(routes, 'use crate::editor::wfc3d::transient::{Wfc3dAssignment, Wfc3dTransient};', 'use crate::editor::wfc3d::transient::{packed_cells, SetSolve, Wfc3dTransient};')
resub(routes, r'            let payload = fill::Wfc3dFillTickPayload \{ source_revision, done: true.*?let command = Wfc3dEditorCommand::CommitFill \{ payload_json: String::from_utf8\(fill::encode_fill_payload\(&payload\)\)\.unwrap\(\) \};\n', '''            let cells = |tile: usize| packed_cells(snapshot.slots.iter().map(|slot| slot.id.as_str()), snapshot.tiles.iter().map(|tile| tile.id.as_str()), |slot| (slot == snapshot.slots[0].id).then_some(snapshot.tiles[tile].id.as_str()));
            let solve = SetSolve { cells: cells(snapshot.tiles.len() - 1), contradiction: false, source_revision };
            let Some(revision) = current else { assert!(!crate::editor::wfc3d::transient::source_matches(&solve.source_revision, None)); continue; };
            let operation = semio_plugin::AppOperationContext { app_instance_id: 1, parent_document_id: "wfc3d".into(), operation_id: 1, generation: 1, canonical_base_revision: revision, retained: grant, authoring_seed: "completion".into() };
            let command = Wfc3dEditorCommand::CommitFill { payload_json: semio_framework_pack_json::to_json_string(&solve) };
''')
sub(routes, 'let mut cache = Wfc3dTransient { source_revision: revision.to_vec(), assignments: vec![Wfc3dAssignment { slot_id: snapshot.slots[0].id.clone(), tile_id: snapshot.tiles[0].id.clone() }], contradiction: false };', 'let mut cache = Wfc3dTransient { source_revision: revision.to_vec(), cells: cells(0), contradiction: false };')

#endregion g_tests2

#region g_tests3
t = one('*tests/*unit/🦀️.rs', T)
sub(t, 'use crate::editor::wfc3d::transient::{assigned_tile, SetSolve, Wfc3dAssignment, Wfc3dTransient, Wfc3dTransientMutation};', 'use crate::editor::wfc3d::transient::{assignment_index, packed_cells, solved_count, SetSolve, Wfc3dTransient, Wfc3dTransientMutation};')
sub(t, '#[test]\nfn a_fresh_transient_holds_no_solve() {', '''fn solved(document: &crate::Wfc3dSnapshot, slot_id: &str, tile_id: &str) -> Wfc3dTransient {
    let cells = packed_cells(document.slots.iter().map(|slot| slot.id.as_str()), document.tiles.iter().map(|tile| tile.id.as_str()), |slot| (slot == slot_id).then_some(tile_id));
    Wfc3dTransient { source_revision: Vec::new(), cells, contradiction: false }
}

#[test]
fn a_fresh_transient_holds_no_solve() {''')
sub(t, '''    assert!(transient.assignments.is_empty());
    assert!(!transient.contradiction);
    assert_eq!(assigned_tile(&transient, "slot-a"), None);''', '''    assert!(transient.cells.is_empty());
    assert!(!transient.contradiction);
    assert!(assignment_index(&transient, &crate::examples::two_room_corridor::snapshot()).is_empty());''')
sub(t, 'let base = Wfc3dTransient { source_revision: Vec::new(), assignments: vec![Wfc3dAssignment { slot_id: "room-a".into(), tile_id: "room".into() }], contradiction: false };', 'let base = solved(&crate::examples::two_room_corridor::snapshot(), "room-a", "room");')
sub(t, 'SetSolve { source_revision: Vec::new(), assignments: Vec::new(), contradiction: true };', 'SetSolve { source_revision: Vec::new(), cells: String::new(), contradiction: true };')
sub(t, 'assert_eq!(produced.assignments, Some(Vec::new()));', 'assert_eq!(produced.cells, Some(String::new()));')
sub(t, 'SetSolve { source_revision: Vec::new(), assignments: base.assignments, contradiction: false }', 'SetSolve { source_revision: Vec::new(), cells: base.cells, contradiction: false }')
resub(t, r'fn assigned_tile_finds_the_solved_row\(\) \{.*?\n\}\n', '''fn packed_cells_answer_the_solved_slot_only() {
    let document = crate::examples::two_room_corridor::snapshot();
    let transient = solved(&document, "corridor", "corridor");
    assert_eq!(assignment_index(&transient, &document), std::collections::HashMap::from([("corridor", "corridor")]));
    assert_eq!(solved_count(&transient), 1);
    let mut shorter = document.clone();
    shorter.slots.pop();
    assert!(assignment_index(&transient, &shorter).is_empty(), "cells of another slot list answer nothing");
}
''')
sub(t, 'assert_eq!(transient.assignments.len(), document.slots.len());', 'assert_eq!(solved_count(&transient), document.slots.len());')

v = one('*viewer/*tests/*unit/🦀️.rs')
sub(v, 'use crate::editor::wfc3d::transient::{Wfc3dAssignment, Wfc3dTransient};', 'use crate::editor::wfc3d::transient::{packed_cells, Wfc3dTransient};')
sub(v, 'assignments: vec![Wfc3dAssignment { slot_id: document.slots[0].id.clone(), tile_id: document.tiles[0].id.clone() }], contradiction: false };', 'cells: packed_cells(document.slots.iter().map(|slot| slot.id.as_str()), document.tiles.iter().map(|tile| tile.id.as_str()), |slot| (slot == document.slots[0].id).then_some(document.tiles[0].id.as_str())), contradiction: false };')

pv = one('*modes/*edit/*windows/*preview/*tests/*unit/🦀️.rs', E)
text = read(pv)
sub(pv, 'assert_eq!(instances.len(), transient.assignments.len());', 'assert_eq!(instances.len(), solved_count(&transient));', 0)
sub(pv, 'assert_eq!(delta["count"].as_u64().expect("count"), transient.assignments.len() as u64);', 'assert_eq!(delta["count"].as_u64().expect("count"), solved_count(&transient) as u64);')
sub(pv, 'assert_eq!(delta["changed"].as_array().expect("changed").len(), transient.assignments.len());', 'assert_eq!(delta["changed"].as_array().expect("changed").len(), solved_count(&transient));')
sub(pv, 'transient.assignments.truncate(row["assignments"].as_u64().unwrap() as usize);', '''let kept: Vec<(String, String)> = assignment_index(&transient, &document).into_iter().map(|(slot, tile)| (slot.to_owned(), tile.to_owned())).collect();
        let shown: std::collections::HashMap<&str, &str> = kept.iter().take(row["assignments"].as_u64().unwrap() as usize).map(|(slot, tile)| (slot.as_str(), tile.as_str())).collect();
        transient.cells = packed_cells(document.slots.iter().map(|slot| slot.id.as_str()), document.tiles.iter().map(|tile| tile.id.as_str()), |slot| shown.get(slot).copied());''')
resub(pv, r'let finished_transient = Wfc3dTransient \{ source_revision: Vec::new\(\),.*?\n    \};\n', '''let finished_transient = Wfc3dTransient {
        cells: packed_cells(document.slots.iter().map(|slot| slot.id.as_str()), document.tiles.iter().map(|tile| tile.id.as_str()), |slot| oracle.assignments.get(slot).map(String::as_str)),
        ..Default::default()
    };
''')
sub(pv, 'partial.into_transient()', 'partial.into_transient(&document)')
text = read(pv)
for i, line in enumerate(text.split('\n')[:30]):
    if line.startswith('use'):
        print(line)
print([l.strip()[:200] for l in text.split('\n') if 'oracle.assignments' in l or 'instances_json(&document, &transient)' in l])

fill = one('*modes/*edit/*tools/*fill/*tests/*unit/🦀️.rs', E)
resub(fill, r'/// 📏️ Long valid identifiers cross the old command ceiling; oversized ticks publish no completion\.', '/// 📏️ The stored result of the largest document is one command inside the retained envelope, and a tick too large for one message still stores.', flags=0)
sub(fill, 'assert_eq!(crate::editor::wfc3d::WFC_3D_RETAINED_OUTPUT_BYTES, law["wfc3dOutputMaximumBytes"].as_u64().unwrap() as usize);', '''assert_eq!(crate::editor::wfc3d::WFC_3D_RETAINED_OUTPUT_BYTES, law["outputMaximumBytes"].as_u64().unwrap() as usize);
    let cells = semio_s_artifact_wfc_3d_snapshot::standards::v1::subsets::any::schema::snapshot::pack_slot_words(&vec![1; 65_536]);
    let largest = crate::editor::wfc3d::Wfc3dEditorCommand::CommitFill { payload_json: semio_framework_pack_json::to_json_string(&crate::editor::wfc3d::transient::SetSolve { cells, contradiction: false, source_revision: vec![7; 32] }) };
    assert!(semio_framework_pack_json::to_json_string(&largest).len() <= crate::editor::wfc3d::WFC_3D_RETAINED_RAW_BYTES);''')
resub(fill, r'    for \(key, admitted\) in \[\("acceptedAssignments", true\), \("oversizedAssignments", false\)\] \{', '    for key in ["acceptedAssignments", "oversizedAssignments"] {', flags=0)
resub(fill, r'        let command = crate::editor::wfc3d::Wfc3dEditorCommand::CommitFill \{ payload_json: String::from_utf8\(encode_fill_payload\(&payload\)\)\.unwrap\(\) \};\n        let wire = semio_framework_pack_json::to_json_string\(&command\);\n        if admitted \{[^\n]*\}\n', '')
sub(fill, '/// 🚚️ A result too large for one message is stored only after its last part was published.\n#[test]\nfn a_large_result_is_committed_in_parts_and_cancel_drops_them() {', '/// 🚚️ A finished result is stored by the step after the finish, and a cancel before it drops it.\n#[test]\nfn a_result_is_stored_by_the_next_step_and_cancel_drops_it() {')
sub(fill, '"nothing is stored before the last part"', '"nothing is stored before the next step"')
fixture = glob.glob(W + '/🧪️tests/*graph-fill-envelope/*.json')[0]
resub(fixture, r'\s*"wfc3dOutputMaximumBytes": 33554432,', '', flags=0)

#endregion g_tests3

#region g_tests4
pv = one('*modes/*edit/*windows/*preview/*tests/*unit/🦀️.rs', E)
sub(pv, 'use crate::editor::wfc3d::transient::Wfc3dTransient;\n', 'use crate::editor::wfc3d::transient::{assignment_index, packed_cells, solved_count, Wfc3dTransient};\n')
sub(pv, 'assert_eq!(transient.assignments.len(), document.slots.len(), "this example solves completely");', 'assert_eq!(solved_count(&transient), document.slots.len(), "this example solves completely");')
sub(pv, '''        let mut transient = solved_preview(&document);
        document.slots.truncate(row["cells"].as_u64().unwrap() as usize);
        let kept: Vec<(String, String)> = assignment_index(&transient, &document).into_iter().map(|(slot, tile)| (slot.to_owned(), tile.to_owned())).collect();
''', '''        let mut transient = solved_preview(&document);
        let kept: Vec<(String, String)> = assignment_index(&transient, &document).into_iter().map(|(slot, tile)| (slot.to_owned(), tile.to_owned())).collect();
        document.slots.truncate(row["cells"].as_u64().unwrap() as usize);
''')
sub(pv, 'let shown: std::collections::HashMap<&str, &str> = kept.iter().take(', 'let shown: std::collections::HashMap<&str, &str> = kept.iter().filter(|(slot, _)| document.slots.iter().any(|row| &row.id == slot)).take(')

#endregion g_tests4
