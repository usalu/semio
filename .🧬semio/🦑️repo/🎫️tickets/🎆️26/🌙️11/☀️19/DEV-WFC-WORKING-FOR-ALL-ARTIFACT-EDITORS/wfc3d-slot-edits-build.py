import glob, json, os, re, base64, hashlib
P = '/private/tmp/claude-501/s/853863778890/scratchpad/p3'
S = glob.glob(P + '/b/*s/*/*wfc/*/*3d/*/*1/*/*any')[0]
def one(pattern):
    found = glob.glob(S + '/' + pattern)
    assert len(found) == 1, (pattern, found)
    return found[0]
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
def after(path, needle, extra, count=1):
    sub(path, needle, needle + extra, count)

M = one('🧬️schema/🧬️mutations')
E = one('✏️editor')
old = M + '/🧷️set-slot-pins'
leaf = M + '/🧱️set-slot-restrictions'
assert not os.path.exists(leaf)

write(leaf + '/🦀️.rs', '''//! 🧱️ `wfc3d` mutation — `SetSlotRestrictions`: sets the restriction of any number of slots in one row, packed, so a
//! multi-slot restriction is one undo step for every document the schema allows. It is its own exact undo.

use crate::diff::Wfc3dDiff;
use crate::schema::snapshot::Wfc3dSnapshot;
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_artifact_wfc_3d_snapshot::standards::v1::subsets::any::schema::snapshot::{pack_slot_words, unpack_slot_words};

//#region 🔖️SetSlotRestrictions
/// 🤚️ The word of a slot whose restriction stays as it is.
pub const KEEP_RESTRICTION: u16 = u16::MAX;
/// 🍃️ The most slot changes a multi-slot edit writes as single-slot operations: each of those costs one pass over the document.
pub const WFC_3D_SLOT_EDIT_LEAVES: usize = 16;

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
    Op: protocol::ColdMutation<Wfc3dSnapshot, ReferenceDiff = Wfc3dDiff> + From<SetSlotRestrictions>,
{
    fn diff(&self, base: &Wfc3dSnapshot) -> protocol::MutationOutcome<Wfc3dDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &Wfc3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️SetSlotRestrictions
''')

write(leaf + '/🔺️diff/🦀️.rs', '''//! 🔺️ Sparse diff builder for `SetSlotRestrictions` — one patch per slot whose restriction really moves. Words packed
//! for another slot or tile list are refused whole.

use crate::diff::{Wfc3dDiff, Wfc3dSlotPatch, Wfc3dSlotsDelta, Wfc3dSlotsModification};
use crate::schema::snapshot::Wfc3dSnapshot;
use semio_s_artifact_wfc_3d_snapshot::standards::v1::subsets::any::schema::snapshot::{slot_layout_digest, unpack_slot_words};

pub fn diff(payload: &super::SetSlotRestrictions, base: &Wfc3dSnapshot) -> protocol::MutationOutcome<Wfc3dDiff> {
    let invariant = |reason: &str| protocol::MutationOutcome::error("mutation.invariant", reason.to_string(), Vec::<String>::new());
    if payload.layout != slot_layout_digest(base) {
        return protocol::MutationOutcome::error("mutation.target-missing", "The slots or tiles changed after these restrictions were packed.".to_string(), Vec::<String>::new());
    }
    let (Some(words), Some(sets)) = (unpack_slot_words(&payload.slots, base.slots.len()), super::unpack_tile_sets(&payload.tile_sets)) else {
        return invariant("The restrictions do not hold one word per slot and whole tile sets.");
    };
    let mut listed = Vec::with_capacity(sets.len());
    for set in &sets {
        let Some(ids) = set.iter().map(|index| base.tiles.get(usize::from(*index)).map(|tile| tile.id.clone())).collect::<Option<Vec<_>>>() else {
            return invariant("The restrictions name a tile the document does not have.");
        };
        listed.push(crate::standards::v1::subsets::any::schema::mutations::restrict_slot::canonical_tile_ids(ids));
    }
    let mut modified = Vec::new();
    for (slot, word) in base.slots.iter().zip(words) {
        if word == super::KEEP_RESTRICTION {
            continue;
        }
        let Some(tile_ids) = listed.get(usize::from(word)) else {
            return invariant("The restrictions name a tile set the operation does not carry.");
        };
        if &slot.restricted_tile_ids != tile_ids {
            modified.push(Wfc3dSlotsModification { id: slot.id.clone(), patch: Wfc3dSlotPatch { restricted_tile_ids: Some(tile_ids.clone()), ..Default::default() } });
        }
    }
    if modified.is_empty() {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "Every named slot already has that restriction.".to_string());
    }
    protocol::MutationOutcome::new(Wfc3dDiff { slots: Wfc3dSlotsDelta { modified, ..Default::default() }, ..Default::default() })
}
''')

write(leaf + '/↩️inverse/🦀️.rs', '''//! ↩️ Inverse for `SetSlotRestrictions` — the same mutation carrying the prior restriction of every slot that moves.

use crate::schema::snapshot::Wfc3dSnapshot;
use crate::standards::v1::subsets::any::schema::mutations::set_slot_restrictions::set_slot_restrictions;
use semio_s_artifact_wfc_3d_snapshot::standards::v1::subsets::any::schema::snapshot::{pack_slot_words, slot_layout_digest, unpack_slot_words};
use std::collections::HashMap;

/// 🧾️ The prior restrictions of the slots `held` accepts, as one operation; nothing when it accepts none.
pub(crate) fn restoring<Op>(base: &Wfc3dSnapshot, held: impl Fn(usize) -> bool) -> Result<Option<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::set_slot_restrictions::SetSlotRestrictions>,
{
    let refused = || semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "A slot restriction cannot be packed for this document.");
    let index: HashMap<&str, u16> = base.tiles.iter().zip(0..u16::MAX).map(|(tile, index)| (tile.id.as_str(), index)).collect();
    let mut palette: HashMap<&[String], u16> = HashMap::new();
    let mut sets = Vec::new();
    let mut words = vec![super::KEEP_RESTRICTION; base.slots.len()];
    for (at, slot) in base.slots.iter().enumerate().filter(|(at, _)| held(*at)) {
        words[at] = match palette.get(slot.restricted_tile_ids.as_slice()) {
            Some(known) => *known,
            None => {
                let known = u16::try_from(sets.len()).ok().filter(|known| *known != super::KEEP_RESTRICTION).ok_or_else(refused)?;
                sets.push(slot.restricted_tile_ids.iter().map(|id| index.get(id.as_str()).copied().ok_or_else(refused)).collect::<Result<Vec<u16>, _>>()?);
                palette.insert(slot.restricted_tile_ids.as_slice(), known);
                known
            }
        };
    }
    Ok((!sets.is_empty()).then(|| set_slot_restrictions(slot_layout_digest(base), super::pack_tile_sets(&sets), pack_slot_words(&words))))
}

pub fn inverse<Op>(payload: &super::SetSlotRestrictions, base: &Wfc3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::set_slot_restrictions::SetSlotRestrictions>,
{
    let (Some(words), Some(sets)) = (unpack_slot_words(&payload.slots, base.slots.len()).filter(|_| payload.layout == slot_layout_digest(base)), super::unpack_tile_sets(&payload.tile_sets)) else {
        return Ok(Vec::new());
    };
    let mut listed = Vec::with_capacity(sets.len());
    for set in &sets {
        let Some(ids) = set.iter().map(|index| base.tiles.get(usize::from(*index)).map(|tile| tile.id.clone())).collect::<Option<Vec<_>>>() else {
            return Ok(Vec::new());
        };
        listed.push(crate::standards::v1::subsets::any::schema::mutations::restrict_slot::canonical_tile_ids(ids));
    }
    let moves: Vec<bool> = base.slots.iter().zip(&words).map(|(slot, word)| listed.get(usize::from(*word)).is_some_and(|tile_ids| &slot.restricted_tile_ids != tile_ids)).collect();
    Ok(restoring(base, |at| moves[at])?.into_iter().collect())
}
''')

descriptor = json.loads(read(old + '/🔣️.json'))
text = read(old + '/🔣️.json').replace('set-slot-pins', 'set-slot-restrictions').replace('🧷️', '🧱️').replace('Set Slot Pins', 'Set Slot Restrictions').replace('SetSlotPins', 'SetSlotRestrictions').replace('"binaryTag": 22', '"binaryTag": 23')
write(leaf + '/🔣️.json', text)

def string(en, de, order, **extra):
    ui = {"role": "value", "label": {"en": en, "de": de}}
    if 'description' in extra:
        ui['description'] = extra.pop('description')
    ui.update({"group": "record", "order": order})
    return {"type": "string", **extra, "x-semio-ui": ui}
schema = json.loads(read(old + '/🧬️schema/🔣️.json'))
schema['$id'] = schema['$id'].replace('set-slot-pins', 'set-slot-restrictions')
schema['title'] = 'SetSlotRestrictions'
schema['required'] = ['layout', 'tileSets', 'slots']
schema['properties'] = {
    "layout": schema['properties']['layout'],
    "tileSets": string("Tile sets", "Kachelmengen", 20, pattern="^[A-Za-z0-9+/]*={0,2}$", description={"en": "Little-endian 16-bit words: every set as its length followed by its tile indices; an empty set lifts the restriction.", "de": "16-Bit-Wörter (Little Endian): jede Menge als Länge, gefolgt von ihren Kachelindizes; eine leere Menge hebt die Einschränkung auf."}),
    "slots": string("Slot restrictions", "Slot-Einschränkungen", 30, pattern="^[A-Za-z0-9+/]*={0,2}$", maxLength=174764, description={"en": "One little-endian 16-bit word per slot in document order: a set index, 0xFFFF to leave.", "de": "Ein 16-Bit-Wort (Little Endian) je Slot in Dokumentreihenfolge: ein Mengenindex, 0xFFFF zum Belassen."}),
}
write(leaf + '/🧬️schema/🔣️.json', json.dumps(schema, ensure_ascii=False, indent=2) + '\n')

def pack(words):
    return base64.b64encode(b''.join(w.to_bytes(2, 'little') for w in words)).decode()
def layout(slots, tiles):
    listed = lambda ids: b''.join(len(i.encode()).to_bytes(4, 'little') + i.encode() for i in ids)
    return hashlib.sha256(listed(slots) + b'\xff' * 4 + listed(tiles)).hexdigest()

law_slots, law_tiles = ['a', 'bé', 'c'], ['x', 'y']
large = 65536
law = {
    "slots": law_slots, "tiles": law_tiles, "layout": layout(law_slots, law_tiles),
    "sets": [[], [1], [0, 1]], "packedSets": pack([0, 1, 1, 2, 0, 1]),
    "words": [2, 65535, 0], "packed": pack([2, 65535, 0]),
    "largeSlots": large, "largeCharacters": len(pack([0] * large)), "largeSha256": hashlib.sha256(pack([0] * large).encode()).hexdigest(),
    "largestOperationBytes": 258048, "truncatedSets": pack([2, 0]),
}
write(leaf + '/🧪️tests/🧫️fixtures/📏️packed-sets.json', json.dumps(law, ensure_ascii=False, indent=2) + '\n')

write(leaf + '/🧪️tests/🧱️restrictions/🦀️.rs', '''use super::{pack_tile_sets, unpack_tile_sets};
use crate::mutations::{set_slot_restrictions, Wfc3dMutation};
use crate::schema::snapshot::Wfc3dSnapshot;
use protocol::{ColdMutation, OpBinary};
use semio_s_artifact_wfc_3d_snapshot::standards::v1::subsets::any::schema::snapshot::{pack_slot_words, slot_layout_digest};

fn law() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/📏️packed-sets.json")).expect("packed set law")
}

#[test]
fn packed_tile_sets_match_the_law() {
    let law = law();
    let sets: Vec<Vec<u16>> = serde_json::from_value(law["sets"].clone()).expect("sets");
    assert_eq!(pack_tile_sets(&sets), law["packedSets"].as_str().unwrap());
    assert_eq!(unpack_tile_sets(law["packedSets"].as_str().unwrap()), Some(sets));
    assert_eq!(unpack_tile_sets(law["truncatedSets"].as_str().unwrap()), None);
}

#[test]
fn the_largest_document_is_restricted_by_one_operation_and_restored_by_one() {
    let law = law();
    let mut base: Wfc3dSnapshot = crate::examples::two_room_corridor::snapshot();
    let slot = base.slots[0].clone();
    let tile = base.tiles[0].id.clone();
    let count = law["largeSlots"].as_u64().unwrap() as usize;
    base.slots = (0..count).map(|index| crate::schema::snapshot::Slot3d { id: format!("slot-{index:05}"), pinned_tile_id: None, restricted_tile_ids: if index % 3 == 0 { vec![tile.clone()] } else { Vec::new() }, ..slot.clone() }).collect();
    let operation: Wfc3dMutation = set_slot_restrictions(slot_layout_digest(&base), pack_tile_sets(&[vec![1]]), pack_slot_words(&vec![0; count]));
    assert!(operation.encode_op().expect("encodes").len() <= law["largestOperationBytes"].as_u64().unwrap() as usize);
    let inverse = <Wfc3dMutation as ColdMutation<Wfc3dSnapshot>>::inverse(&operation, &base).expect("inverse");
    assert_eq!(inverse.len(), 1);
    let restricted = vcs::apply_mutation(&base, &operation).expect("applies").0;
    assert!(restricted.slots.iter().all(|slot| slot.restricted_tile_ids.len() == 1));
    assert_eq!(vcs::apply_mutation(&restricted, &inverse[0]).expect("undoes").0, base);
}

#[test]
fn deleting_a_tile_the_largest_document_uses_everywhere_stays_one_small_undo_step() {
    let mut base: Wfc3dSnapshot = crate::examples::two_room_corridor::snapshot();
    let slot = base.slots[0].clone();
    let tile = base.tiles[0].id.clone();
    base.slots = (0..65536).map(|index| crate::schema::snapshot::Slot3d { id: format!("slot-{index:05}"), pinned_tile_id: Some(tile.clone()), restricted_tile_ids: vec![tile.clone()], ..slot.clone() }).collect();
    let operation: Wfc3dMutation = crate::mutations::delete_tile(tile);
    let inverse = <Wfc3dMutation as ColdMutation<Wfc3dSnapshot>>::inverse(&operation, &base).expect("inverse");
    assert!(inverse.len() <= 3 + base.rules.len());
    let deleted = vcs::apply_mutation(&base, &operation).expect("applies").0;
    let restored = inverse.iter().rev().fold(deleted, |current, step| vcs::apply_mutation(&current, step).expect("undoes").0);
    assert_eq!(restored, base);
}
''')

write(leaf + '/🧪️tests/🧱️restrictions/🟦️.ts', '''/** 🔮️ Independent oracle of the packed tile sets and slot words, on node's own Buffer and SHA-256. */
import { describe, expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";

const law = JSON.parse(readFileSync(new URL("../🧫️fixtures/📏️packed-sets.json", import.meta.url), "utf8"));
const pack = (words: readonly number[]): string => {
  const bytes = Buffer.alloc(words.length * 2);
  words.forEach((word, index) => bytes.writeUInt16LE(word, index * 2));
  return bytes.toString("base64");
};
const sets = (packed: string): number[][] | null => {
  const bytes = Buffer.from(packed, "base64");
  const listed: number[][] = [];
  for (let at = 0; at < bytes.length; ) {
    const length = bytes.readUInt16LE(at);
    at += 2;
    if (at + length * 2 > bytes.length) return null;
    listed.push(Array.from({ length }, (_, index) => bytes.readUInt16LE(at + index * 2)));
    at += length * 2;
  }
  return listed;
};

describe("wfc3d set-slot-restrictions", () => {
  test("packs every set after its length", () => {
    expect(pack((law.sets as number[][]).flatMap((set) => [set.length, ...set]))).toBe(law.packedSets);
    expect(sets(law.packedSets)).toEqual(law.sets);
    expect(sets(law.truncatedSets)).toBeNull();
  });

  test("keeps the largest document in one operation", () => {
    const words = pack(Array.from({ length: law.largeSlots }, () => 0));
    expect(words.length).toBe(law.largeCharacters);
    expect(createHash("sha256").update(words).digest("hex")).toBe(law.largeSha256);
    expect(words.length + law.layout.length + pack([1, 1]).length).toBeLessThan(law.largestOperationBytes);
  });
});
''')

mirror = M + '/📦️packages/🦀️rust/🪞️mirror/🦀️.rs'
body = read(mirror)
start = body.index('                        #[path = "."]\n                        pub mod set_slot_pins {')
end = body.index('                        }\n', start) + len('                        }\n')
block = body[start:end].replace('set_slot_pins', 'set_slot_restrictions').replace('🧷️set-slot-pins', '🧱️set-slot-restrictions').replace('🧪️tests/🧷️pins/', '🧪️tests/🧱️restrictions/').replace('tests_pins_the_whole_solution', 'tests_restricts_every_slot')
write(mirror, body[:end] + block + body[end:])

agg = M + '/🦀️.rs'
sub(agg, 'sync_bounded(SetSlotPins)', 'sync_bounded(SetSlotPins, SetSlotRestrictions)')
after(agg, '    SetSlotPins(crate::standards::v1::subsets::any::schema::mutations::set_slot_pins::SetSlotPins),\n', '    SetSlotRestrictions(crate::standards::v1::subsets::any::schema::mutations::set_slot_restrictions::SetSlotRestrictions),\n')
after(agg, '    "set-slot-pins",\n', '    "set-slot-restrictions",\n')
body = read(agg)
start = body.index('/// 🏗️ Builder of the `set_slot_pins` leaf')
end = body.index('\n}\n', start) + 3
write(agg, body[:end] + '''
/// 🏗️ Builder of the `set_slot_restrictions` leaf for this aggregate; the leaf builder stays generic over its aggregate.
pub fn set_slot_restrictions(layout: String, tile_sets: String, slots: String) -> Wfc3dMutation {
    crate::standards::v1::subsets::any::schema::mutations::set_slot_restrictions::set_slot_restrictions::<Wfc3dMutation>(layout, tile_sets, slots)
}
''' + body[end:])
sub(M + '/🎯️history-target/🦀️.rs', 'SetSlotPins(_) => None', 'SetSlotPins(_) | SetSlotRestrictions(_) => None')
after(M + '/🔣️.json', '"$ref": "https://json.schemas.assets.semio-tech.com/s/wfc/wfc3d/1/any/mutation/set-slot-pins/schema.json"\n        }\n      }\n    }', ''',
    {
      "type": "object",
      "additionalProperties": false,
      "required": ["SetSlotRestrictions"],
      "properties": {
        "SetSlotRestrictions": {
          "$ref": "https://json.schemas.assets.semio-tech.com/s/wfc/wfc3d/1/any/mutation/set-slot-restrictions/schema.json"
        }
      }
    }''')
g = M + '/🔗️.graphql'
after(g, 'type SetSlotPins { layout: String! pins: String! }\n', 'type SetSlotRestrictions { layout: String! tileSets: String! slots: String! }\n')
after(g, '  | SetSlotPins', '\n  | SetSlotRestrictions')
ts = M + '/🟦️.ts'
after(ts, 'export interface SetSlotPins { layout: string; pins: string; }\n', 'export interface SetSlotRestrictions { layout: string; tileSets: string; slots: string; }\n')
sub(ts, '  | { SetSlotPins: SetSlotPins };', '  | { SetSlotPins: SetSlotPins }\n  | { SetSlotRestrictions: SetSlotRestrictions };')
after(ts, '  "set-slot-pins",\n', '  "set-slot-restrictions",\n')
for line in read(ts).split('\n'):
    assert not ('SetSlotPins' in line and ('interface' not in line and '|' not in line)), line
pr = M + '/🛰️.proto'
after(pr, '    SetSlotPins set_slot_pins = 23;\n', '    SetSlotRestrictions set_slot_restrictions = 24;\n')
after(pr, 'message SetSlotPins { string layout = 1; string pins = 2; }\n', 'message SetSlotRestrictions { string layout = 1; string tile_sets = 2; string slots = 3; }\n')

IO = one('🚪️io')
t = IO + '/📝️text/🧬️mutations/🦀️.rs'
after(t, 'use crate::schema::mutations::set_slot_pins::SetSlotPins;\n', 'use crate::schema::mutations::set_slot_restrictions::SetSlotRestrictions;\n')
after(t, '    SetSlotPins {\n        layout: String,\n        pins: String,\n    },\n', '    SetSlotRestrictions {\n        layout: String,\n        tile_sets: String,\n        slots: String,\n    },\n')
after(t, 'Wfc3dOperationDsl::SetSlotPins { layout: layout.clone(), pins: pins.clone() },\n', '        Wfc3dMutation::SetSlotRestrictions(SetSlotRestrictions { layout, tile_sets, slots }) => Wfc3dOperationDsl::SetSlotRestrictions { layout: layout.clone(), tile_sets: tile_sets.clone(), slots: slots.clone() },\n')
after(t, 'Wfc3dOperationDsl::SetSlotPins { layout, pins } => Wfc3dMutation::SetSlotPins(SetSlotPins { layout, pins }),\n', '        Wfc3dOperationDsl::SetSlotRestrictions { layout, tile_sets, slots } => Wfc3dMutation::SetSlotRestrictions(SetSlotRestrictions { layout, tile_sets, slots }),\n')
o = IO + '/💾️binary/🧬️mutations/🛬️original/🦀️.rs'
sub(o, 'set_slot_pins::SetSlotPins, ', 'set_slot_pins::SetSlotPins, set_slot_restrictions::SetSlotRestrictions, ')
after(o, '    SetSlotPins { layout: String, pins: String },\n', '    SetSlotRestrictions { layout: String, tile_sets: String, slots: String },\n')
after(o, 'WireOperation::SetSlotPins { layout, pins } => Wfc3dMutation::SetSlotPins(SetSlotPins { layout, pins }),\n', '        WireOperation::SetSlotRestrictions { layout, tile_sets, slots } => Wfc3dMutation::SetSlotRestrictions(SetSlotRestrictions { layout, tile_sets, slots }),\n')
p = IO + '/💾️binary/🧬️mutations/📡️.protocol.semio'
assert 'tag=23' not in read(p)
after(p, 'record set-slot-pins tag=22\nfield body bytes\n', 'record set-slot-restrictions tag=23\nfield body bytes\n')
for name, quote in (('📖️.grammar.semio', '"'), ('🔤️.ebnf', '"'), ('🅰️.g4', "'")):
    after(IO + '/📝️text/🧬️mutations/' + name, quote + 'set-slot-pins' + quote, (' / ' if name.startswith('📖') else ' | ') + quote + 'set-slot-restrictions' + quote)

# delete-tile: compact inverse for a widely used tile
dt = M + '/🗑️delete-tile/'
inv = dt + '↩️inverse/🦀️.rs'
after(inv, 'use crate::standards::v1::subsets::any::schema::mutations::restrict_slot::restrict_slot;\n', 'use crate::standards::v1::subsets::any::schema::mutations::set_slot_pins::{set_slot_pins, KEEP_PIN};\nuse crate::standards::v1::subsets::any::schema::mutations::set_slot_restrictions::WFC_3D_SLOT_EDIT_LEAVES;\nuse semio_s_artifact_wfc_3d_snapshot::standards::v1::subsets::any::schema::snapshot::{pack_slot_words, slot_layout_digest};\n')
sub(inv, '//! own BASE position, then every pin it released and every restriction it narrowed — each a single step of this same vocabulary.', '//! own BASE position, then every pin it released and every restriction it narrowed — single-slot steps of this same\n//! vocabulary for a few slots, one packed step each beyond that, so the undo of a widely used tile stays within one edit.')
sub(inv, 'From<crate::standards::v1::subsets::any::schema::mutations::restrict_slot::RestrictSlot>,', 'From<crate::standards::v1::subsets::any::schema::mutations::restrict_slot::RestrictSlot> + From<crate::standards::v1::subsets::any::schema::mutations::set_slot_pins::SetSlotPins> + From<crate::standards::v1::subsets::any::schema::mutations::set_slot_restrictions::SetSlotRestrictions>,')
body = read(inv)
start = body.index('    Ok((|| {')
end = body.index('    })())', start) + len('    })())\n')
write(inv, body[:start] + '''    let Some(index) = base.tiles.iter().position(|tile| tile.id == payload.id) else {
        return Ok(Vec::new());
    };
    let mut restore = vec![create_tile(index, base.tiles[index].clone())];
    for (rule_index, rule) in base.rules.iter().enumerate() {
        if rule.tile_a_id == payload.id || rule.tile_b_id == payload.id {
            restore.push(create_rule(rule_index, rule.clone()));
        }
    }
    let pinned = |at: usize| base.slots[at].pinned_tile_id.as_deref() == Some(payload.id.as_str());
    let restricted = |at: usize| base.slots[at].restricted_tile_ids.contains(&payload.id);
    let changes = (0..base.slots.len()).map(|at| usize::from(pinned(at)) + usize::from(restricted(at))).sum::<usize>();
    if changes <= WFC_3D_SLOT_EDIT_LEAVES {
        for (at, slot) in base.slots.iter().enumerate() {
            if pinned(at) {
                restore.push(pin_slot(slot.id.clone(), payload.id.clone()));
            }
            if restricted(at) {
                restore.push(restrict_slot(slot.id.clone(), slot.restricted_tile_ids.clone()));
            }
        }
    } else {
        if (0..base.slots.len()).any(pinned) {
            let word = u16::try_from(index).map_err(|_| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "A tile index does not fit a slot word."))?;
            restore.push(set_slot_pins(slot_layout_digest(base), pack_slot_words(&(0..base.slots.len()).map(|at| if pinned(at) { word } else { KEEP_PIN }).collect::<Vec<_>>())));
        }
        restore.extend(crate::standards::v1::subsets::any::schema::mutations::set_slot_restrictions::inverse::restoring::<Op>(base, restricted)?);
    }
    restore.reverse();
    Ok(restore)
''' + body[end:])
d = dt + '🦀️.rs'
text = read(d)
text, n = re.subn(r'From<crate::standards::v1::subsets::any::schema::mutations::restrict_slot::RestrictSlot>', lambda m: m.group(0) + ' + From<crate::standards::v1::subsets::any::schema::mutations::set_slot_pins::SetSlotPins> + From<crate::standards::v1::subsets::any::schema::mutations::set_slot_restrictions::SetSlotRestrictions>', text)
assert n >= 1, n
write(d, text)

# mutation vectors
V = one('🧪️tests/🧫️fixtures/🧬️mutations')
src = glob.glob(V + '/🧷️set-slot-pins/⛔️*')[0]
before = json.loads(read(glob.glob(src + '/📸️snapshot/⬅️*/🔣️.json')[0] if glob.glob(src + '/📸️snapshot/⬅️*/🔣️.json') else glob.glob(src + '/📸️snapshot/⬅️*')[0]))
rel = {os.path.relpath(a + '/' + f, src): read(a + '/' + f) for a, _, fs in os.walk(src) for f in fs}
slot_ids = [s['id'] for s in before['slots']]
tile_ids = [t['id'] for t in before['tiles']]
room = tile_ids.index('room')
words = [0 if i in ('room-a', 'room-b') else 65535 for i in slot_ids]
empty = json.loads([v for k, v in rel.items() if 'diff' in k][0])
compact = lambda value: json.dumps(value, ensure_ascii=False, separators=(',', ':'))
def vector(name, payload, outcome, restrict):
    after_doc = json.loads(compact(before))
    diff = json.loads(compact(empty))
    for slot in after_doc['slots']:
        if slot['id'] in restrict:
            slot['restrictedTileIds'] = ['room']
            diff['slots']['modified'].append({"id": slot['id'], "patch": {"x": None, "y": None, "z": None, "width": None, "height": None, "depth": None, "restrictedTileIds": ['room'], "pinnedTileId": None}})
    for key, old_text in rel.items():
        value = {'SetSlotRestrictions': payload} if 'mutation' in key and 'snapshot' not in key else outcome if 'outcome' in key else diff if 'diff' in key else after_doc if '➡️' in key else before
        new = compact(value) + ('\n' if old_text.endswith('\n') else '')
        write(V + '/🧱️set-slot-restrictions/' + name + '/' + key, new)
vector('🧱️restricts-both-rooms', {"layout": layout(slot_ids, tile_ids), "tileSets": pack([1, room]), "slots": pack(words)}, {"status": "applied"}, ('room-a', 'room-b'))
vector('⛔️refuses-a-changed-layout', {"layout": '0' * 64, "tileSets": pack([1, room]), "slots": pack(words)}, {"status": "rejected", "messages": [{"level": "error", "code": "mutation.target-missing"}]}, ())

u = M + '/🧪️tests/🔬️unit/🦀️.rs'
after(u, '        ("🧷️set-slot-pins", "🔀️releases-a-pin-and-keeps-the-rest", fixture_base_kept(), pins(&fixture_base_kept(), [u16::MAX - 1, 0, u16::MAX])),\n', '        ("🧱️set-slot-restrictions", "🧱️restricts-both-rooms", fixture_base(), rooms(&fixture_base())),\n')
after(u, 'set_slot_pins(slot_layout_digest(base), pack_slot_words(&words))\n}\n', '''
/// 🧱️ The packed restriction of both rooms to the room tile over `base`'s own layout.
fn rooms(base: &Wfc3dSnapshot) -> Wfc3dMutation {
    use semio_s_artifact_wfc_3d_snapshot::standards::v1::subsets::any::schema::snapshot::{pack_slot_words, slot_layout_digest};
    let room = base.tiles.iter().position(|tile| tile.id == "room").expect("room tile") as u16;
    let words: Vec<u16> = base.slots.iter().map(|slot| if slot.id == "corridor" { u16::MAX } else { 0 }).collect();
    crate::mutations::set_slot_restrictions(slot_layout_digest(base), crate::standards::v1::subsets::any::schema::mutations::set_slot_restrictions::pack_tile_sets(&[vec![room]]), pack_slot_words(&words))
}
''')
sub(u, 'assert_eq!(Wfc3dMutation::kinds().len(), 23);', 'assert_eq!(Wfc3dMutation::kinds().len(), 24);')
sub(u, 'twenty-three', 'twenty-four', 0)
after(u, '        vector!("🧷️set-slot-pins/⛔️refuses-a-changed-layout"),\n', '        vector!("🧱️set-slot-restrictions/🧱️restricts-both-rooms"),\n        vector!("🧱️set-slot-restrictions/⛔️refuses-a-changed-layout"),\n')

f = one('🧪️tests/🧩️mutate-wfc3d-1/🥒️.feature')
after(f, '      | set-slot-pins | set-slot-pins | 🧷️set-slot-pins/🧷️pins-the-whole-solution |\n', '      | set-slot-restrictions | set-slot-restrictions | 🧱️set-slot-restrictions/🧱️restricts-both-rooms |\n', 2)
py = one('🧪️tests/🧩️mutate-wfc3d-1/🐍️.py')
sub(py, 'def diff_create_tile(document, payload):', '''def words_of(packed):
    """🔢️ The little-endian u16 words of a base64 string of whole words, else nothing."""
    data = base64.b64decode(packed, validate=True)
    return None if len(data) % 2 else [int.from_bytes(data[at : at + 2], "little") for at in range(0, len(data), 2)]


def packed_words(words):
    return base64.b64encode(b"".join(word.to_bytes(2, "little") for word in words)).decode()


def tile_sets(document, packed):
    """🗂️ Every set is its length followed by its tile indices."""
    words = words_of(packed)
    sets = []
    at = 0
    while words is not None and at < len(words):
        chosen = words[at + 1 : at + 1 + words[at]]
        if len(chosen) != words[at] or any(index >= len(document["tiles"]) for index in chosen):
            return None
        sets.append(sorted({document["tiles"][index]["id"] for index in chosen}))
        at += 1 + len(chosen)
    return None if words is None else sets


def diff_set_slot_restrictions(document, payload):
    """🧱️ 0xFFFF leaves a restriction, anything else names one of the carried tile sets."""
    if payload["layout"] != layout_digest(document):
        return empty_diff(), [("error", "mutation.target-missing")]
    words, sets = words_of(payload["slots"]), tile_sets(document, payload["tileSets"])
    if words is None or sets is None or len(words) != len(document["slots"]) or any(word != 0xFFFF and word >= len(sets) for word in words):
        return empty_diff(), [("error", "mutation.invariant")]
    delta = empty_diff()
    for slot, word in zip(document["slots"], words):
        if word != 0xFFFF and slot.get("restrictedTileIds", []) != sets[word]:
            delta["slots"]["patched"].append(patch("slots", slot["id"], restrictedTileIds=sets[word]))
    if not delta["slots"]["patched"]:
        return empty_diff(), [("warning", "mutation.no-op")]
    return delta, []


def restoring_restrictions(document, held):
    """🧾️ One operation carrying the prior restriction of every held slot, or none."""
    position = {tile["id"]: index for index, tile in enumerate(document["tiles"])}
    palette, words = [], []
    for at, slot in enumerate(document["slots"]):
        if at not in held:
            words.append(0xFFFF)
            continue
        prior = slot.get("restrictedTileIds", [])
        if prior not in palette:
            palette.append(prior)
        words.append(palette.index(prior))
    if not palette:
        return []
    flat = [word for prior in palette for word in [len(prior), *(position[identifier] for identifier in prior)]]
    return [{"SetSlotRestrictions": {"layout": layout_digest(document), "tileSets": packed_words(flat), "slots": packed_words(words)}}]


def diff_create_tile(document, payload):''')
sub(py, '    "SetSlotPins": diff_set_slot_pins,\n', '    "SetSlotPins": diff_set_slot_pins,\n    "SetSlotRestrictions": diff_set_slot_restrictions,\n')
body = read(py)
start = body.index('        for slot in document["slots"]:\n            if slot.get("pinnedTileId") == payload["id"]:\n                steps.append({"PinSlot"')
end = body.index('        return steps\n', start)
write(py, body[:start] + '''        pinned = [at for at, slot in enumerate(document["slots"]) if slot.get("pinnedTileId") == payload["id"]]
        restricted = [at for at, slot in enumerate(document["slots"]) if payload["id"] in slot.get("restrictedTileIds", [])]
        if len(pinned) + len(restricted) <= 16:
            for slot in document["slots"]:
                if slot.get("pinnedTileId") == payload["id"]:
                    steps.append({"PinSlot": {"id": slot["id"], "tileId": payload["id"]}})
                if payload["id"] in slot.get("restrictedTileIds", []):
                    steps.append({"RestrictSlot": {"id": slot["id"], "tileIds": slot["restrictedTileIds"]}})
        else:
            if pinned:
                words = [index if at in pinned else 0xFFFF for at in range(len(document["slots"]))]
                steps.append({"SetSlotPins": {"layout": layout_digest(document), "pins": packed_words(words)}})
            steps.extend(restoring_restrictions(document, set(restricted)))
''' + body[end:])
body = read(py)
start = body.index('    if variant == "SetSlotPins":')
write(py, body[:start] + '''    if variant == "SetSlotRestrictions":
        delta, _ = diff_set_slot_restrictions(document, payload)
        moved = {row["id"] for row in delta["slots"]["patched"]}
        return restoring_restrictions(document, {at for at, slot in enumerate(document["slots"]) if slot["id"] in moved})
''' + body[start:])

o = one('🔮️oracles/🔣️.json')
after(o, '''            {"id": "refuses-a-changed-layout", "directoryName": "⛔️refuses-a-changed-layout"}
          ]
        }''', ''',
        {
          "mutationId": "set-slot-restrictions",
          "sourceMutationDirectoryName": "🧱️set-slot-restrictions",
          "mutationDirectoryName": "🧱️set-slot-restrictions",
          "scenarios": [
            {"id": "restricts-both-rooms", "directoryName": "🧱️restricts-both-rooms"},
            {"id": "refuses-a-changed-layout", "directoryName": "⛔️refuses-a-changed-layout"}
          ]
        }''')
body = read(o)
start = body.index('        {\n          "id": "set-slot-pins",')
end = body.index('\n      ]\n    }\n  ],\n  "oracleHostPackages"', start)
block = body[start:end].replace('set-slot-pins', 'set-slot-restrictions').replace('SetSlotPins', 'SetSlotRestrictions')
write(o, body[:end] + ',\n' + block + body[end:])
text = read(o)
text, n = re.subn(r'(\n\s*)"set-slot-pins"(\n\s*\])', lambda m: m.group(1) + '"set-slot-pins",' + m.group(1) + '"set-slot-restrictions"' + m.group(2), text)
assert n == 1, n
write(o, text)
json.loads(text)
sub(one('🧪️tests/🧫️fixtures/🧩️mount-contract/🔣️.json'), '"set-slot-pins"', '"set-slot-pins", "set-slot-restrictions"')

# planner
b = E + '/🧺️batch-commands/🦀️.rs'
sub(b, 'use crate::mutations::{restrict_slot, set_slot_pins};\nuse crate::schema::mutations::set_slot_pins::KEEP_PIN;\n', 'use crate::mutations::{restrict_slot, set_slot_pins, set_slot_restrictions};\nuse crate::schema::mutations::set_slot_pins::{KEEP_PIN, UNPIN};\nuse crate::schema::mutations::set_slot_restrictions::{pack_tile_sets, KEEP_RESTRICTION, WFC_3D_SLOT_EDIT_LEAVES};\n')
sub(b, 'use std::collections::{BTreeMap, BTreeSet};\n', 'use std::collections::{BTreeMap, BTreeSet, HashSet};\n')
after(b, 'const SELECT_HOP_REQUEST: u64 = 0x0077_fc3d_5e1e;\n', '/// 🪜️ How many named ids or slots one step of a multi-slot edit reads.\npub const WFC_3D_SLOT_EDIT_STEP: usize = 4_096;\n')
body = read(b)
start = body.index('/// 🧷️ The one packed mutation that pins')
end = body.index('/// 🧺️ The emission of one multi-slot command')
planner = '''#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SlotEditKind {
    Pin,
    Restrict,
    Release,
    Keep,
}

/// 🪜️ A multi-slot edit planned in bounded steps and emitted as ONE undo step: a few slot changes as single-slot
/// operations, more as one packed operation for the pins and one for the restrictions.
pub struct Wfc3dSlotEdit {
    kind: SlotEditKind,
    named: Vec<String>,
    by_target: bool,
    wanted: HashSet<String>,
    indexed: usize,
    everything: bool,
    matched: usize,
    tiles: Vec<String>,
    set: Vec<u16>,
    words: BTreeMap<String, u16>,
    shown: BTreeMap<String, String>,
    pins: Vec<u16>,
    restrictions: Vec<u16>,
    changes: usize,
}

impl Wfc3dSlotEdit {
    /// 🚦️ Checks what can be refused before any slot is read; `None` for a command that edits no set of slots.
    pub fn begin(command: &Wfc3dEditorCommand, document: &Wfc3dSnapshot, config: &Wfc3dConfig, scope: &Wfc3dCommandScope) -> Result<Option<Self>, Fault> {
        let (kind, ids, tiles) = match command {
            Wfc3dEditorCommand::PinSlots { ids, tile_id } => {
                let named = if tile_id.is_empty() { Vec::new() } else { vec![tile_id.clone()] };
                (SlotEditKind::Pin, ids, vec![chosen_tiles(document, config, &named)?.remove(0)])
            }
            Wfc3dEditorCommand::RestrictSlots { ids, tile_ids } => {
                let mut tiles = chosen_tiles(document, config, tile_ids)?;
                if tiles.len() == document.tiles.len() {
                    tiles.clear();
                }
                (SlotEditKind::Restrict, ids, tiles)
            }
            Wfc3dEditorCommand::ReleaseSlots { ids } => (SlotEditKind::Release, ids, Vec::new()),
            Wfc3dEditorCommand::KeepPreview { ids } => (SlotEditKind::Keep, ids, Vec::new()),
            _ => return Ok(None),
        };
        let by_target = ids.is_empty();
        let named = if by_target { scope.selected.clone() } else { ids.clone() };
        if kind == SlotEditKind::Keep && scope.shown.is_empty() {
            return Err(if scope.stale {
                fault("wfc3d.preview.stale", "The document changed after this solve. Solve again, then keep the result.")
            } else {
                fault("wfc3d.preview.nothing-shown", "Solve first, then keep what the preview shows.")
            });
        }
        if kind != SlotEditKind::Keep && named.is_empty() {
            return Err(fault("wfc3d.selection.empty", "Select at least one slot."));
        }
        let words: BTreeMap<String, u16> = document.tiles.iter().zip(0..UNPIN).map(|(tile, index)| (tile.id.clone(), index)).collect();
        let set = tiles.iter().filter_map(|tile| words.get(tile).copied()).collect();
        let everything = named.is_empty();
        let shown = if kind == SlotEditKind::Keep { scope.shown.clone() } else { BTreeMap::new() };
        Ok(Some(Self { kind, named, by_target, wanted: HashSet::new(), indexed: 0, everything, matched: 0, tiles, set, words, shown, pins: Vec::new(), restrictions: Vec::new(), changes: 0 }))
    }

    /// 📊️ The named ids and slots read so far.
    pub fn read(&self) -> usize {
        self.indexed + self.pins.len()
    }

    /// 👣️ Reads at most `budget` named ids and slots; `true` once every slot is planned.
    pub fn step(&mut self, document: &Wfc3dSnapshot, mut budget: usize) -> bool {
        let next = self.indexed.saturating_add(budget).min(self.named.len());
        self.wanted.extend(self.named[self.indexed..next].iter().cloned());
        budget -= next - self.indexed;
        self.indexed = next;
        if self.indexed < self.named.len() {
            return false;
        }
        let from = self.pins.len();
        let to = from.saturating_add(budget).min(document.slots.len());
        for slot in &document.slots[from..to] {
            let hit = self.everything || if self.by_target { self.wanted.contains(&slot_target(&slot.id)) } else { self.wanted.contains(&slot.id) };
            let (mut pin, mut restriction) = (KEEP_PIN, KEEP_RESTRICTION);
            if hit {
                self.matched += 1;
                let restricted = &slot.restricted_tile_ids;
                match self.kind {
                    SlotEditKind::Pin => {
                        if !restricted.is_empty() && !restricted.contains(&self.tiles[0]) {
                            restriction = 0;
                        }
                        if slot.pinned_tile_id.as_ref() != Some(&self.tiles[0]) {
                            pin = self.set[0];
                        }
                    }
                    SlotEditKind::Restrict => {
                        if slot.pinned_tile_id.as_ref().is_some_and(|pinned| !self.tiles.is_empty() && !self.tiles.contains(pinned)) {
                            pin = UNPIN;
                        }
                        if restricted != &self.tiles {
                            restriction = 0;
                        }
                    }
                    SlotEditKind::Release => {
                        if slot.pinned_tile_id.is_some() {
                            pin = UNPIN;
                        }
                        if !restricted.is_empty() {
                            restriction = 0;
                        }
                    }
                    SlotEditKind::Keep => {
                        pin = self.shown.get(&slot.id).filter(|tile| slot.pinned_tile_id.as_ref() != Some(*tile)).and_then(|tile| self.words.get(tile).copied()).unwrap_or(KEEP_PIN);
                    }
                }
            }
            self.changes += usize::from(pin != KEEP_PIN) + usize::from(restriction != KEEP_RESTRICTION);
            self.pins.push(pin);
            self.restrictions.push(restriction);
        }
        if self.pins.len() < document.slots.len() {
            return false;
        }
        if self.kind == SlotEditKind::Keep && self.matched == 0 && !self.everything {
            self.everything = true;
            self.pins.clear();
            self.restrictions.clear();
            return false;
        }
        true
    }

    /// 🏁️ The emission of a fully planned edit.
    pub fn finish(self, document: &Wfc3dSnapshot) -> Result<Emit<Wfc3dMutation, Wfc3dConfigMutation>, Fault> {
        if self.kind != SlotEditKind::Keep && self.matched == 0 {
            return Err(fault("wfc3d.selection.empty", "Select at least one slot."));
        }
        if self.changes == 0 {
            return Ok(Emit::default());
        }
        let mut mutations = Vec::new();
        if self.kind != SlotEditKind::Keep && self.changes <= WFC_3D_SLOT_EDIT_LEAVES {
            for ((slot, pin), restriction) in document.slots.iter().zip(&self.pins).zip(&self.restrictions) {
                let restrict = (*restriction != KEEP_RESTRICTION).then(|| restrict_slot(slot.id.clone(), self.tiles_of_restriction()));
                let pinned = match *pin {
                    KEEP_PIN => None,
                    UNPIN => Some(unpin_slot(slot.id.clone())),
                    _ => Some(pin_slot(slot.id.clone(), self.tiles[0].clone())),
                };
                if self.kind == SlotEditKind::Pin {
                    mutations.extend(restrict.into_iter().chain(pinned));
                } else {
                    mutations.extend(pinned.into_iter().chain(restrict));
                }
            }
            return Ok(batch(mutations));
        }
        let layout = slot_layout_digest(document);
        let pins = self.pins.iter().any(|word| *word != KEEP_PIN).then(|| set_slot_pins(layout.clone(), pack_slot_words(&self.pins)));
        let restrictions = self.restrictions.iter().any(|word| *word != KEEP_RESTRICTION).then(|| {
            let set = if self.kind == SlotEditKind::Restrict { self.set.clone() } else { Vec::new() };
            set_slot_restrictions(layout.clone(), pack_tile_sets(&[set]), pack_slot_words(&self.restrictions))
        });
        if self.kind == SlotEditKind::Pin {
            mutations.extend(restrictions.into_iter().chain(pins));
        } else {
            mutations.extend(pins.into_iter().chain(restrictions));
        }
        Ok(batch(mutations))
    }

    fn tiles_of_restriction(&self) -> Vec<String> {
        if self.kind == SlotEditKind::Restrict {
            self.tiles.clone()
        } else {
            Vec::new()
        }
    }
}

'''
write(b, body[:start] + planner + body[end:])
body = read(b)
start = body.index('    let members = |ids: &BTreeSet<String>|')
end = body.index('        Wfc3dEditorCommand::CollapseSelectedSlots { ids } => {')
write(b, body[:start] + '''    if let Some(mut edit) = Wfc3dSlotEdit::begin(command, document, config, scope)? {
        while !edit.step(document, usize::MAX) {}
        return edit.finish(document).map(Some);
    }
    let emit = match command {
''' + body[end:])

# retained work and the removed document cap
r = E + '/🧵️retained-commands/🦀️.rs'
body = read(r)
start = body.index('/// 📏️ One bounded first step per route')
end = body.index('/// 🧵️ The ONE bounded work step')
write(r, body[:start] + '''/// 📏️ One unit of work per declared route whatever the document's size: a document the schema allows stays editable. A
/// single edit costs one pass over the document; a multi-slot edit is planned in bounded steps.
pub(super) fn wfc3d_retained_extent(command: &Wfc3dEditorCommand) -> Option<usize> {
    WFC_3D_RETAINED_TOOL_IDS.contains(&wfc3d_command_id(command)).then_some(1)
}

''' + body[end:])
sub(r, '/// 🧵️ The ONE bounded work step every wfc3d route runs — the pure `command_emit` reducer.', '/// 🧵️ The bounded work of every wfc3d route: the pure `command_emit` reducer in one step, a multi-slot edit in steps of\n/// [`WFC_3D_SLOT_EDIT_STEP`] with progress between them.')
sub(r, '    completed: bool,\n}\n\nimpl Wfc3dCommandWork {', '    completed: bool,\n    edit: Option<Wfc3dSlotEdit>,\n    closing: bool,\n}\n\nimpl Wfc3dCommandWork {')
sub(r, 'Self { tool_id, completed: false }', 'Self { tool_id, completed: false, edit: None, closing: false }')
sub(r, '''        _snapshot: &Wfc3dSnapshot,
        _interaction''', '''        _snapshot: &Wfc3dSnapshot,
        _interaction''', 0) if False else None
sub(r, 'snapshot: &Wfc3dSnapshot,\n        _interaction: &protocol::InteractionState,', '_snapshot: &Wfc3dSnapshot,\n        _interaction: &protocol::InteractionState,')
sub(r, '.then(|| wfc3d_retained_extent(command, snapshot)).flatten()', '.then(|| wfc3d_retained_extent(command)).flatten()')
sub(r, '        if self.completed || wfc3d_command_id(input.command) != self.tool_id {', '        if self.closing || self.completed || wfc3d_command_id(input.command) != self.tool_id {')
body = read(r)
start = body.index('        let selected = input.interaction.selection.get(')
end = body.index('        let transient = match input.command {')
scope = body[start:end]
first = scope[:scope.index('        let emit = command_emit_scoped')]
new = '''        if self.edit.is_none() {
''' + '\n'.join(('    ' + l) if l.strip() else l for l in first.rstrip('\n').split('\n')) + '''
            self.edit = Wfc3dSlotEdit::begin(input.command, input.snapshot, input.config, &scope)?;
        }
        if let Some(edit) = self.edit.as_mut() {
            if !edit.step(input.snapshot, WFC_3D_SLOT_EDIT_STEP) {
                return Ok(semio_plugin::retained_command::ArtifactCommandWorkStep::Progress { stage: "wfc3d-slot-edit", preview: br#"{"en":"Preparing the slot edit","de":"Slot-Bearbeitung wird vorbereitet"}"# });
            }
        }
        let emit = match self.edit.take() {
            Some(edit) => edit.finish(input.snapshot)?,
            None => {
''' + '\n'.join(('        ' + l) if l.strip() else l for l in first.rstrip('\n').split('\n')) + '''
                command_emit_scoped(input.command, input.snapshot, input.config, &input.operation.authoring_seed, &scope)?
            }
        };
'''
write(r, body[:start] + new + body[end:])
after(r, '        original.map_err(semio_framework_job::OriginalTurnFailure::from)\n    }\n', '''
    fn begin_close(&mut self) {
        self.closing = true;
    }

    fn close_step(&mut self, _cx: &mut semio_framework_job::StepContext<'_>) -> Result<semio_framework_job::InteractiveJobCloseStep, semio_framework_job::OriginalTurnFailure> {
        self.edit = None;
        Ok(semio_framework_job::InteractiveJobCloseStep::Complete { progress: Default::default() })
    }

    fn close_demand_without_owner(&self) -> Result<usize, semio_framework_value::ValueError> {
        Ok(usize::from(self.edit.is_some()))
    }

    fn terminal_is_empty(&self) -> bool {
        self.edit.is_none()
    }
''')
gv = E + '/🔗️graph-view-and-editor/🦀️.rs'
sub(gv, 'wfc3d_retained_extent(&original.command, &original.snapshot)', 'wfc3d_retained_extent(&original.command)')

# tests
bt = E + '/🧺️batch-commands/🧪️tests/🔬️unit/🦀️.rs'
write(bt, read(bt).rstrip('\n') + '''

/// 🪜️ The largest document is planned in bounded steps and leaves one undo step of one packed operation per field.
#[test]
fn pinning_every_slot_of_the_largest_document_takes_bounded_steps_and_one_packed_operation() {
    let mut document = crate::examples::two_room_corridor::snapshot();
    let slot = document.slots[0].clone();
    let tile = document.tiles[0].id.clone();
    let other = document.tiles[1].id.clone();
    document.slots = (0..65536).map(|index| Slot3d { id: format!("slot-{index:05}"), pinned_tile_id: None, restricted_tile_ids: vec![other.clone()], ..slot.clone() }).collect();
    let command = Wfc3dEditorCommand::PinSlots { ids: document.slots.iter().map(|slot| slot.id.clone()).collect(), tile_id: tile.clone() };
    let mut edit = Wfc3dSlotEdit::begin(&command, &document, &Wfc3dConfig::default(), &Wfc3dCommandScope::default()).expect("accepted").expect("a slot edit");
    let mut steps = 0;
    loop {
        let before = edit.read();
        let done = edit.step(&document, WFC_3D_SLOT_EDIT_STEP);
        assert!(edit.read() - before <= WFC_3D_SLOT_EDIT_STEP);
        steps += 1;
        if done {
            break;
        }
    }
    assert_eq!(steps, 2 * 65536 / WFC_3D_SLOT_EDIT_STEP);
    let emit = edit.finish(&document).expect("emits");
    assert_eq!(emit.artifact_mutations.len(), 2);
    let mut current = document.clone();
    let mut undo = Vec::new();
    for mutation in &emit.artifact_mutations {
        let inverse = <Wfc3dMutation as protocol::ColdMutation<Wfc3dSnapshot>>::inverse(mutation, &current).expect("inverse");
        assert_eq!(inverse.len(), 1);
        undo.extend(inverse);
        let outcome = <Wfc3dMutation as protocol::ColdMutation<Wfc3dSnapshot>>::diff(mutation, &current).into_parts().0;
        assert_eq!(outcome.slots.modified.len(), 65536);
        current = vcs::apply_mutation(&current, mutation).expect("applies").0;
    }
    assert!(current.slots.iter().all(|slot| slot.pinned_tile_id.as_ref() == Some(&tile) && slot.restricted_tile_ids.is_empty()));
    let restored = undo.iter().rev().fold(current, |current, mutation| vcs::apply_mutation(&current, mutation).expect("undoes").0);
    assert_eq!(restored, document);
}
''')
io = one('🚪️io/🧪️tests/🔬️unit/🦀️.rs')
body = read(io)
assert 'native_mutation_text_and_binary_round_trip_change_seed' in body
write(P + '/io_probe.txt', body)

r = E + '/🧵️retained-commands/🦀️.rs'
body = read(r)
start = body.index('        if self.edit.is_none() {\n')
end = body.index('        let transient = match input.command {', start)
write(r, body[:start] + '''        let scope = || {
            let selected = input.interaction.selection.get(WFC_3D_INTERACTION_DOMAIN).map_or(&[][..], |selection| selection.ids.as_slice());
            Wfc3dCommandScope::of(input.operation.app_instance_id, &input.operation.canonical_base_revision, selected).in_window(input.context.and_then(|context| context.view_state.as_deref()))
        };
        if self.edit.is_none() && matches!(input.command, Wfc3dEditorCommand::PinSlots { .. } | Wfc3dEditorCommand::RestrictSlots { .. } | Wfc3dEditorCommand::ReleaseSlots { .. } | Wfc3dEditorCommand::KeepPreview { .. }) {
            self.edit = Wfc3dSlotEdit::begin(input.command, input.snapshot, input.config, &scope())?;
        }
        let emit = match self.edit.take() {
            Some(mut edit) => {
                if !edit.step(input.snapshot, WFC_3D_SLOT_EDIT_STEP) {
                    self.edit = Some(edit);
                    return Ok(semio_plugin::retained_command::ArtifactCommandWorkStep::Progress { stage: "wfc3d-slot-edit", preview: br#"{"en":"Preparing the slot edit","de":"Slot-Bearbeitung wird vorbereitet"}"# });
                }
                edit.finish(input.snapshot)?
            }
            None => command_emit_scoped(input.command, input.snapshot, input.config, &input.operation.authoring_seed, &scope())?,
        };
''' + body[end:])
sub(E + '/🧺️batch-commands/🦀️.rs', '    fn tiles_of_restriction(&self)', '    /// 🧱️ The restriction a changed slot takes.\n    fn tiles_of_restriction(&self)')

io = one('🚪️io/🧪️tests/🔬️unit/🦀️.rs')
sub(io, '#[test]\nfn slot_restrictions_round_trip_through_every_snapshot_carrier() {', '''#[test]
fn the_packed_mutations_of_the_largest_document_round_trip_in_text_and_binary() {
    use crate::standards::v1::subsets::any::schema::mutations::set_slot_restrictions::pack_tile_sets;
    use semio_s_artifact_wfc_3d_snapshot::standards::v1::subsets::any::schema::snapshot::pack_slot_words;
    for count in [3, 65536] {
        let layout = "0".repeat(64);
        let words = pack_slot_words(&vec![0; count]);
        for (keyword, tag, operation) in [
            ("set-slot-pins ", 22, mutation_builders::set_slot_pins(layout.clone(), words.clone())),
            ("set-slot-restrictions ", 23, mutation_builders::set_slot_restrictions(layout.clone(), pack_tile_sets(&[vec![0, 1]]), words.clone())),
        ] {
            let line = mutation_text::print_op(&operation);
            assert!(line.starts_with(keyword), "{keyword}");
            assert_eq!(mutation_text::parse_op(&line).expect("op text parses"), operation);
            let bytes = mutation_binary::encode_op(&operation).expect("op binary encodes");
            assert_eq!(bytes[..2], [1, tag]);
            assert_eq!(mutation_binary::decode_op(&bytes).expect("op binary decodes"), operation);
            dsl::original_receiving::check_receiving_round_trip(std::slice::from_ref(&operation)).expect("original binary receiving");
        }
    }
}

#[test]
fn slot_restrictions_round_trip_through_every_snapshot_carrier() {''')

bt = E + '/🧺️batch-commands/🧪️tests'
write(bt + '/🧫️fixtures/🪜️slot-edit.json', json.dumps({"budget": 4096, "leaves": 16, "cases": [
    {"slots": 8, "changesPerSlot": 2, "mutations": 16, "steps": 1},
    {"slots": 9, "changesPerSlot": 2, "mutations": 2, "steps": 1},
    {"slots": 17, "changesPerSlot": 1, "mutations": 1, "steps": 1},
    {"slots": 65536, "changesPerSlot": 2, "mutations": 2, "steps": 32},
]}, indent=2) + '\n')
body = read(bt + '/🔬️unit/🦀️.rs')
write(bt + '/🔬️unit/🦀️.rs', body.rstrip('\n') + '''

#[test]
fn the_language_agnostic_slot_edit_law_holds() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🪜️slot-edit.json")).expect("the law parses");
    assert_eq!(law["budget"].as_u64(), Some(WFC_3D_SLOT_EDIT_STEP as u64));
    assert_eq!(law["leaves"].as_u64(), Some(crate::schema::mutations::set_slot_restrictions::WFC_3D_SLOT_EDIT_LEAVES as u64));
    for case in law["cases"].as_array().expect("cases") {
        let mut document = crate::examples::two_room_corridor::snapshot();
        let slot = document.slots[0].clone();
        let other = document.tiles[1].id.clone();
        let restricted = if case["changesPerSlot"].as_u64() == Some(2) { vec![other] } else { Vec::new() };
        document.slots = (0..case["slots"].as_u64().expect("slots")).map(|index| Slot3d { id: format!("slot-{index:05}"), pinned_tile_id: None, restricted_tile_ids: restricted.clone(), ..slot.clone() }).collect();
        let command = Wfc3dEditorCommand::PinSlots { ids: document.slots.iter().map(|slot| slot.id.clone()).collect(), tile_id: document.tiles[0].id.clone() };
        let mut edit = Wfc3dSlotEdit::begin(&command, &document, &Wfc3dConfig::default(), &Wfc3dCommandScope::default()).expect("accepted").expect("a slot edit");
        let mut steps = 1;
        while !edit.step(&document, WFC_3D_SLOT_EDIT_STEP) {
            steps += 1;
        }
        assert_eq!(Some(steps), case["steps"].as_u64(), "{case}");
        assert_eq!(Some(edit.finish(&document).expect("emits").artifact_mutations.len() as u64), case["mutations"].as_u64(), "{case}");
    }
}
''')
write(bt + '/🪜️slot-edit/🟦️.ts', '''/** 🔮️ Independent model of how many steps a multi-slot pin takes and how many operations it leaves. */
import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";

const law = JSON.parse(readFileSync(new URL("../🧫️fixtures/🪜️slot-edit.json", import.meta.url), "utf8"));

describe("wfc3d multi-slot edit", () => {
  test("reads every named id and then every slot within the step budget", () => {
    for (const item of law.cases) {
      let left = 2 * item.slots;
      let steps = 0;
      while (left > 0) {
        left -= Math.min(left, law.budget);
        steps += 1;
      }
      expect(steps).toBe(item.steps);
    }
  });

  test("writes single-slot operations for a few changes and one packed operation per field beyond", () => {
    for (const item of law.cases) {
      const changes = item.slots * item.changesPerSlot;
      expect(changes <= law.leaves ? changes : item.changesPerSlot).toBe(item.mutations);
    }
  });
});
''')

sub(E + '/🧵️retained-commands/🦀️.rs', 'pub const WFC_3D_RETAINED_WORK_ITEMS: usize = 4_096;', "/// 🧮️ The work items the bounded route declares. A route answers one unit whatever the document's size, so this bounds no document.\npub const WFC_3D_RETAINED_WORK_ITEMS: usize = 4_096;")
