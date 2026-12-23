import copy, glob, importlib.util, json, pathlib, re, shutil, subprocess, sys
sys.dont_write_bytecode = True
W = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d"
P = "/private/tmp/claude-501/s/762468912341/scratchpad/restrictions"
for side in "ab":
    shutil.rmtree(f"{P}/{side}", ignore_errors=True)
    shutil.copytree(W, f"{P}/{side}", ignore=shutil.ignore_patterns("target", "__pycache__", "node_modules"), symlinks=True)
R = pathlib.Path(P, "b")
S = R / "🏅️standards/🔖️1/🪆️subsets/✳️any"
M = S / "🧬️schema/🧬️mutations"
E = S / "✏️editor"
IO = S / "🚪️io"
D3 = glob.glob(W.replace("◻️2d", "🧊️3d") + "/🏅️standards/*/🪆️subsets/*/🧬️schema/🧬️mutations/🧱️set-slot-restrictions")[0]

def read(p): return pathlib.Path(p).read_text()
def write(p, text):
    p = pathlib.Path(p); p.parent.mkdir(parents=True, exist_ok=True); p.write_text(text)
def sub(p, old, new, count=1):
    text = read(p); found = text.count(old)
    assert found == count, (str(p)[-90:], old[:120], found)
    write(p, text.replace(old, new))
def after(p, needle, extra, count=1): sub(p, needle, needle + extra, count)
def before(p, needle, extra, count=1): sub(p, needle, extra + needle, count)
def to2d(text):
    return (text.replace("Wfc3d", "Wfc2d").replace("WFC_3D", "WFC_2D").replace("wfc3d", "wfc2d")
            .replace("semio_s_artifact_wfc_3d_snapshot::standards::v1::subsets::any::schema::snapshot::", "crate::schema::snapshot::"))

leaf = M / "🧱️set-slot-restrictions"
assert not leaf.exists()
write(leaf / "🦀️.rs", to2d(read(D3 + "/🦀️.rs")))
diff_source = to2d(read(D3 + "/🔺️diff/🦀️.rs")).replace("restricted_tile_ids", "allowed_tile_ids")
write(leaf / "🔺️diff/🦀️.rs", diff_source)
write(leaf / "↩️inverse/🦀️.rs", to2d(read(D3 + "/↩️inverse/🦀️.rs")).replace("restricted_tile_ids", "allowed_tile_ids").replace("pub(crate) fn restoring", "pub fn restoring"))
write(leaf / "🧬️schema/🔣️.json", read(D3 + "/🧬️schema/🔣️.json").replace("wfc3d", "wfc2d"))
write(leaf / "🔣️.json", read(M / "🧲️set-slot-pins/🔣️.json").replace("set-slot-pins", "set-slot-restrictions").replace("🧲️", "🧱️").replace("Set Slot Pins", "Set Slot Restrictions").replace("SetSlotPins", "SetSlotRestrictions"))

# module trees
def block_of(body, name):
    start = f'                        #[path = "."]\n                        pub mod {name} {{'
    end = "\n                        }\n"
    a = body.index(start); b = body.index(end, a) + len(end)
    return a, b
TEST_MODS = [("🧱️restrictions", "tests_packed_restrictions"), ("🧱️restricts-every-slot", "tests_restricts_every_slot"), ("⛔️refuses-a-changed-layout", "tests_refuses_a_changed_layout")]
trees = [M / "📌️pin-slot/📦️packages/🦀️rust/🪞️mirror/🦀️.rs", M / "📦️packages/🦀️rust/🦀️.rs", R / "🏅️standards/🔖️1/📦️packages/🦀️rust/🪞️mirror/🦀️.rs", M / "🎲️change-seed/🧪️tests/🎲️reseeds/📦️packages/🦀️rust/🪞️mirror/🦀️.rs"]
for tree in trees:
    body = read(tree)
    _, end_of_replace = block_of(body, "replace_content")
    a, b = block_of(body, "set_slot_pins")
    block = body[a:b]
    tests = re.findall(r' *#\[cfg\(test\)\]\n *#\[path = "[^"]*"\]\n *pub mod \w+;\n', block)
    for test in tests: block = block.replace(test, "")
    block = block.replace("set_slot_pins", "set_slot_restrictions").replace("🧲️set-slot-pins", "🧱️set-slot-restrictions")
    if tests:
        indent = " " * 28
        mounted = "".join(f'{indent}#[cfg(test)]\n{indent}#[path = "../../../../../../🧱️set-slot-restrictions/🧪️tests/{folder}/🦀️.rs"]\n{indent}pub mod {module};\n' for folder, module in TEST_MODS)
        block = block.replace("\n                        }\n", "\n" + mounted + "                        }\n")
    write(tree, body[:end_of_replace] + block + body[end_of_replace:])

agg = M / "🦀️.rs"
sub(agg, "sync_bounded(SetSlotPins, ReplaceContent)", "sync_bounded(SetSlotPins, SetSlotRestrictions, ReplaceContent)")
after(agg, "    ReplaceContent(crate::standards::v1::subsets::any::schema::mutations::replace_content::ReplaceContent),\n", "    SetSlotRestrictions(crate::standards::v1::subsets::any::schema::mutations::set_slot_restrictions::SetSlotRestrictions),\n")
after(agg, '    "replace-content",\n', '    "set-slot-restrictions",\n')
before(agg, "/// 🏗️ Builder of the `resize_slot` leaf", '''/// 🧱️ Builder of the `set_slot_restrictions` leaf for this aggregate; the leaf builder stays generic over its aggregate.
pub fn set_slot_restrictions(layout: String, tile_sets: String, slots: String) -> Wfc2dMutation {
    crate::standards::v1::subsets::any::schema::mutations::set_slot_restrictions::set_slot_restrictions::<Wfc2dMutation>(layout, tile_sets, slots)
}

''')

# delete-tile: a few changes stay single rows, more become one packed row per kind
delete = M / "🗑️delete-tile"
bound = " + From<crate::standards::v1::subsets::any::schema::mutations::restrict_slot::RestrictSlot>"
extra = " + From<crate::standards::v1::subsets::any::schema::mutations::set_slot_pins::SetSlotPins> + From<crate::standards::v1::subsets::any::schema::mutations::set_slot_restrictions::SetSlotRestrictions>"
for name in ("🦀️.rs", "↩️inverse/🦀️.rs"):
    path = delete / name
    text = read(path); assert bound in text, name
    write(path, text.replace(bound, bound + extra))
inverse = delete / "↩️inverse/🦀️.rs"
after(inverse, "use crate::standards::v1::subsets::any::schema::mutations::restrict_slot::restrict_slot;\n", '''use crate::standards::v1::subsets::any::schema::mutations::set_slot_pins::{set_slot_pins, KEEP_PIN};
use crate::standards::v1::subsets::any::schema::mutations::set_slot_restrictions::WFC_2D_SLOT_EDIT_LEAVES;
use crate::schema::snapshot::{pack_slot_words, slot_layout_digest};
''')
sub(inverse, "//! yields an empty inverse (nothing to undo) rather than a fabricated one.", "//! yields an empty inverse (nothing to undo) rather than a fabricated one. A few released pins and narrowed restrictions\n//! come back as single-slot steps, more as one packed step each, so the undo of a widely used tile stays within one edit.")
text = read(inverse)
start = text.index("    Ok((|| {")
write(inverse, text[:start] + '''    let Some(index) = base.tiles.iter().position(|tile| tile.id == payload.id) else {
        return Ok(Vec::new());
    };
    let mut restore = vec![create_tile(base.tiles[index].clone())];
    for rule in &base.rules {
        if rule.tile_a_id == payload.id || rule.tile_b_id == payload.id {
            restore.push(create_rule(rule.clone()));
        }
    }
    let pinned = |at: usize| base.slots[at].pinned_tile_id.as_deref() == Some(payload.id.as_str());
    let narrowed = |at: usize| base.slots[at].allowed_tile_ids.contains(&payload.id);
    let changes: usize = (0..base.slots.len()).map(|at| usize::from(pinned(at)) + usize::from(narrowed(at))).sum();
    if changes <= WFC_2D_SLOT_EDIT_LEAVES {
        restore.extend((0..base.slots.len()).filter(|at| pinned(*at)).map(|at| pin_slot(base.slots[at].id.clone(), payload.id.clone())));
        restore.extend((0..base.slots.len()).filter(|at| narrowed(*at)).map(|at| restrict_slot(base.slots[at].id.clone(), base.slots[at].allowed_tile_ids.clone())));
    } else {
        if (0..base.slots.len()).any(pinned) {
            let word = u16::try_from(index).map_err(|_| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "A tile index does not fit a slot word."))?;
            restore.push(set_slot_pins(slot_layout_digest(base), pack_slot_words(&(0..base.slots.len()).map(|at| if pinned(at) { word } else { KEEP_PIN }).collect::<Vec<_>>())));
        }
        restore.extend(crate::standards::v1::subsets::any::schema::mutations::set_slot_restrictions::inverse::restoring::<Op>(base, narrowed)?);
    }
    restore.reverse();
    Ok(restore)
}
''')

# union schema, graphql, proto
j = M / "🔣️.json"
sub(j, '/mutation/replace-content/schema.json"\n        }\n      }\n    }', '''/mutation/replace-content/schema.json"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "SetSlotRestrictions"
      ],
      "properties": {
        "SetSlotRestrictions": {
          "$ref": "https://json.schemas.assets.semio-tech.com/s/wfc/wfc2d/1/any/mutation/set-slot-restrictions/schema.json"
        }
      }
    }''')
json.loads(read(j))
g = M / "🔗️.graphql"
before(g, '"""🧬️ `CreateTile` payload."""\n', '"""🧱️ `SetSlotRestrictions` payload."""\ntype Wfc2dSetSlotRestrictions {\n  layout: String!\n  tileSets: String!\n  slots: String!\n}\n\n')
after(g, "  replaceContent: Wfc2dReplaceContent\n", "  setSlotRestrictions: Wfc2dSetSlotRestrictions\n")
pr = M / "🛰️.proto"
before(pr, "message Wfc2dCreateTile {", "message Wfc2dSetSlotRestrictions {\n  string layout = 1;\n  string tile_sets = 2;\n  string slots = 3;\n}\n\n")
after(pr, "    Wfc2dReplaceContent replace_content = 24;\n", "    Wfc2dSetSlotRestrictions set_slot_restrictions = 25;\n")

# TypeScript twin
ts = M / "🟦️.ts"
after(ts, '  "replace-content",\n', '  "set-slot-restrictions",\n')
sub(ts, "  | { readonly ReplaceContent: { readonly content: Wfc2dContent } };", "  | { readonly ReplaceContent: { readonly content: Wfc2dContent } }\n  | { readonly SetSlotRestrictions: { readonly layout: string; readonly tileSets: string; readonly slots: string } };")
before(ts, "/** 🧮️ The canonical form of an allowed tile list: ascending and unique. */", '''/** 🤚️ The word of a slot whose restriction stays. */
const KEEP_RESTRICTION = 0xffff;
/** 🍃️ The most slot changes a multi-slot edit writes as single-slot operations. */
const SLOT_EDIT_LEAVES = 16;

/** 🔢️ The little-endian 16-bit words of a packed string. */
function packedWords(packed: string): number[] {
  const bytes = Buffer.from(packed, "base64");
  return Array.from({ length: bytes.length >> 1 }, (_, index) => bytes.readUInt16LE(index * 2));
}

/** 🗜️ The packed form of 16-bit words. */
function packWords(words: readonly number[]): string {
  const bytes = Buffer.alloc(words.length * 2);
  words.forEach((word, index) => bytes.writeUInt16LE(word, index * 2));
  return bytes.toString("base64");
}

/** 🔓️ The canonical tile id sets of their packed form, or nothing when a set is cut short or names an unknown tile. */
function tileSetsOf(base: Wfc2dSnapshot, packed: string): (readonly string[])[] | undefined {
  const words = packedWords(packed);
  const sets: (readonly string[])[] = [];
  for (let at = 0; at < words.length; at += 1 + words[at]!) {
    const set = words.slice(at + 1, at + 1 + words[at]!);
    if (set.length !== words[at] || set.some((word) => word >= base.tiles.length)) return undefined;
    sets.push(canonicalTileIds(set.map((word) => base.tiles[word]!.id)));
  }
  return sets;
}

/** 🧾️ The prior restrictions of the slots `held` accepts, as one operation. */
function restoringRestrictions(base: Wfc2dSnapshot, held: (slot: Wfc2dSlot, index: number) => boolean): Wfc2dMutation[] {
  const palette: string[] = [];
  const words = base.slots.map((slot, index) => {
    if (!held(slot, index)) return KEEP_RESTRICTION;
    const key = JSON.stringify(slot.allowedTileIds ?? []);
    const known = palette.indexOf(key);
    return known === -1 ? palette.push(key) - 1 : known;
  });
  const sets = palette.flatMap((key) => {
    const ids = JSON.parse(key) as string[];
    return [ids.length, ...ids.map((id) => base.tiles.findIndex((tile) => tile.id === id))];
  });
  return palette.length === 0 ? [] : [{ SetSlotRestrictions: { layout: slotLayoutDigest(base), tileSets: packWords(sets), slots: packWords(words) } }];
}

''')
before(ts, '  if ("SetSlotPins" in mutation) {\n    const { layout, pins } = mutation.SetSlotPins;\n    if (layout !== slotLayoutDigest(base)) return refuse', '''  if ("SetSlotRestrictions" in mutation) {
    const { layout, tileSets, slots } = mutation.SetSlotRestrictions;
    if (layout !== slotLayoutDigest(base)) return refuse("error", "mutation.target-missing");
    const words = slotWords(base, slots);
    const sets = tileSetsOf(base, tileSets);
    if (!words || !sets || words.some((word) => word !== KEEP_RESTRICTION && word >= sets.length)) return refuse("error", "mutation.invariant");
    const patched = base.slots.flatMap((slot, index) => {
      const ids = words[index] === KEEP_RESTRICTION ? undefined : sets[words[index]!]!;
      return ids === undefined || isDeepStrictEqual(slot.allowedTileIds ?? [], ids) ? [] : [slotPatch(slot.id, { allowedTileIds: ids })];
    });
    return patched.length === 0 ? noop() : ok({ slots: wfc2dRows(base.slots, { patched }) });
  }
''')
before(ts, '  if ("SetSlotPins" in mutation) {\n    const { layout, pins } = mutation.SetSlotPins;\n    const words = slotWords(base, pins);\n    if (layout !== slotLayoutDigest(base) || !words) return [];', '''  if ("SetSlotRestrictions" in mutation) {
    const { layout, tileSets, slots } = mutation.SetSlotRestrictions;
    const words = slotWords(base, slots);
    const sets = tileSetsOf(base, tileSets);
    if (layout !== slotLayoutDigest(base) || !words || !sets) return [];
    return restoringRestrictions(base, (slot, index) => words[index]! < sets.length && !isDeepStrictEqual(slot.allowedTileIds ?? [], sets[words[index]!]));
  }
''')
text = read(ts)
start = text.index('    for (const slot of base.slots) {\n      if (slot.pinnedTileId === id) restore.push({ PinSlot')
end = text.index("    return restore;", start)
write(ts, text[:start] + '''    const pinned = base.slots.filter((slot) => slot.pinnedTileId === id);
    const narrowed = base.slots.filter((slot) => slot.allowedTileIds?.includes(id));
    if (pinned.length + narrowed.length <= SLOT_EDIT_LEAVES) {
      restore.push(...pinned.map((slot) => ({ PinSlot: { id: slot.id, tileId: id } })), ...narrowed.map((slot) => ({ RestrictSlot: { id: slot.id, tileIds: slot.allowedTileIds! } })));
    } else {
      const word = base.tiles.indexOf(tile);
      if (pinned.length > 0) restore.push({ SetSlotPins: { layout: slotLayoutDigest(base), pins: packWords(base.slots.map((slot) => (slot.pinnedTileId === id ? word : KEEP_PIN))) } });
      restore.push(...restoringRestrictions(base, (slot) => slot.allowedTileIds?.includes(id) === true));
    }
''' + text[end:])
support = S / "🧬️schema/🧪️tests/🧩️suite/🧰️support/🟦️.ts"
before(support, "if('SetSlotPins'in r){", "if('SetSlotRestrictions'in r){const p=row(r.SetSlotRestrictions);return{SetSlotRestrictions:{layout:text(p.layout),tileSets:text(p.tileSets),slots:text(p.slots)}};}")

# text, binary, grammars
t = IO / "📝️text/🧬️mutations/🦀️.rs"
after(t, "use crate::schema::mutations::set_slot_pins::SetSlotPins;\n", "use crate::schema::mutations::set_slot_restrictions::SetSlotRestrictions;\n")
text = read(t)
a = text.index("    ReplaceContent {\n        content: semio_framework_value::DslValue,\n    },\n") + len("    ReplaceContent {\n        content: semio_framework_value::DslValue,\n    },\n")
write(t, text[:a] + "    SetSlotRestrictions {\n        layout: String,\n        tile_sets: String,\n        slots: String,\n    },\n" + text[a:])
after(t, "        Wfc2dMutation::ReplaceContent(ReplaceContent { content }) => Wfc2dOperationDsl::ReplaceContent { content: semio_framework_value::ToValue::to_value(content) },\n", "        Wfc2dMutation::SetSlotRestrictions(SetSlotRestrictions { layout, tile_sets, slots }) => Wfc2dOperationDsl::SetSlotRestrictions { layout: layout.clone(), tile_sets: tile_sets.clone(), slots: slots.clone() },\n")
before(t, "        Wfc2dOperationDsl::ReplaceContent { content } => Wfc2dMutation::ReplaceContent", "        Wfc2dOperationDsl::SetSlotRestrictions { layout, tile_sets, slots } => Wfc2dMutation::SetSlotRestrictions(SetSlotRestrictions { layout, tile_sets, slots }),\n")
o = IO / "💾️binary/🧬️mutations/original.rs"
sub(o, "set_slot_pins::SetSlotPins,", "set_slot_pins::SetSlotPins, set_slot_restrictions::SetSlotRestrictions,")
after(o, "    ReplaceContent { content: WireContent },\n", "    SetSlotRestrictions { layout: String, tile_sets: String, slots: String },\n")
after(o, "        Wire::ReplaceContent { content } => Wfc2dMutation::ReplaceContent(ReplaceContent { content: content.0.unwrap_or_default() }),\n", "        Wire::SetSlotRestrictions { layout, tile_sets, slots } => Wfc2dMutation::SetSlotRestrictions(SetSlotRestrictions { layout, tile_sets, slots }),\n")
for name, quote, joint in (("📖️.grammar.semio", '"', " / "), ("🔤️.ebnf", '"', " | "), ("🅰️.g4", "'", " | ")):
    after(IO / "📝️text/🧬️mutations" / name, quote + "replace-content" + quote, joint + quote + "set-slot-restrictions" + quote)

# Python oracle
py = S / "🧪️tests/🧩️mutate-wfc2d-1/🐍️.py"
after(py, '    "replace-content",\n', '    "set-slot-restrictions",\n')
before(py, '    if variant == "SetSlotPins":\n        if payload["layout"] != layout_digest(document):', '''    if variant == "SetSlotRestrictions":
        if payload["layout"] != layout_digest(document):
            return refuse("error", "mutation.target-missing")
        words, sets = packed_words(payload["slots"]), tile_sets_of(document, payload["tileSets"])
        if len(words) != len(document["slots"]) or sets is None or any(word != 0xFFFF and word >= len(sets) for word in words):
            return refuse("error", "mutation.invariant")
        narrowed = [patch("slots", slot["id"], allowedTileIds=sets[word]) for slot, word in zip(document["slots"], words) if word != 0xFFFF and slot.get("allowedTileIds", []) != sets[word]]
        return (diff_of(slots=rows(patched=narrowed)), []) if narrowed else noop()
''')
before(py, '    if variant == "SetSlotPins":\n        words = pin_words(document, payload)\n        if payload["layout"] != layout_digest(document) or words is None:', '''    if variant == "SetSlotRestrictions":
        words, sets = packed_words(payload["slots"]), tile_sets_of(document, payload["tileSets"])
        if payload["layout"] != layout_digest(document) or len(words) != len(document["slots"]) or sets is None:
            return []
        moved = {slot["id"] for slot, word in zip(document["slots"], words) if word < len(sets) and slot.get("allowedTileIds", []) != sets[word]}
        return restoring_restrictions(document, lambda slot: slot["id"] in moved)
''')
text = read(py)
start = text.index('        steps += [{"PinSlot"')
end = text.index("        return steps\n", start)
write(py, text[:start] + '''        pinned = [slot for slot in document["slots"] if slot.get("pinnedTileId") == identifier]
        narrowed = [slot for slot in document["slots"] if identifier in slot.get("allowedTileIds", [])]
        if len(pinned) + len(narrowed) <= 16:
            steps += [{"PinSlot": {"id": slot["id"], "tileId": identifier}} for slot in pinned]
            steps += [{"RestrictSlot": {"id": slot["id"], "tileIds": slot["allowedTileIds"]}} for slot in narrowed]
            return steps
        if pinned:
            word = find(document["tiles"], identifier)[0]
            pins = pack_words([word if slot.get("pinnedTileId") == identifier else 0xFFFF for slot in document["slots"]])
            steps.append({"SetSlotPins": {"layout": layout_digest(document), "pins": pins}})
        steps += restoring_restrictions(document, lambda slot: identifier in slot.get("allowedTileIds", []))
''' + text[end:])
before(py, "def apply_diff(document, diff):", '''def packed_words(packed):
    """🔢️ The little-endian u16 words of a packed string."""
    raw = base64.b64decode(packed, validate=True)
    return [int.from_bytes(raw[at : at + 2], "little") for at in range(0, len(raw) - 1, 2)]


def pack_words(words):
    """🗜️ The packed form of u16 words."""
    return base64.b64encode(b"".join(word.to_bytes(2, "little") for word in words)).decode()


def tile_sets_of(document, packed):
    """🔓️ The canonical tile id sets of their packed form, or nothing when a set is cut short or names an unknown tile."""
    words, sets, at = packed_words(packed), [], 0
    while at < len(words):
        chosen = words[at + 1 : at + 1 + words[at]]
        if len(chosen) != words[at] or any(word >= len(document["tiles"]) for word in chosen):
            return None
        sets.append(sorted({document["tiles"][word]["id"] for word in chosen}))
        at += 1 + words[at]
    return sets


def restoring_restrictions(document, held):
    """🧾️ The prior restrictions of the slots `held` accepts, as one operation."""
    index = {tile["id"]: at for at, tile in enumerate(document["tiles"])}
    palette, words = [], []
    for slot in document["slots"]:
        if not held(slot):
            words.append(0xFFFF)
            continue
        allowed = slot.get("allowedTileIds", [])
        if allowed not in palette:
            palette.append(allowed)
        words.append(palette.index(allowed))
    if not palette:
        return []
    sets = [word for ids in palette for word in [len(ids), *(index[identifier] for identifier in ids)]]
    return [{"SetSlotRestrictions": {"layout": layout_digest(document), "tileSets": pack_words(sets), "slots": pack_words(words)}}]


''')
feature = S / "🧪️tests/🧩️mutate-wfc2d-1/🥒️.feature"
lines = read(feature).split("\n"); out = []; rows_added = 0
for line in lines:
    out.append(line)
    if line.strip().startswith("| replace-content "):
        out.append(line.split("|")[0] + "| set-slot-restrictions        | set-slot-restrictions | 🧱️set-slot-restrictions/🧱️restricts-every-slot                    |"); rows_added += 1
assert rows_added == 2, rows_added
write(feature, "\n".join(out).replace("twenty-four", "twenty-five"))
sub(py, "twenty-four", "twenty-five", read(py).count("twenty-four"))

orc = S / "🔮️oracles/🔣️.json"
body = read(orc)
body, n = re.subn(r'(\n\s*)"replace-content"(\n\s*\])', lambda m: m[1] + '"replace-content",' + m[1] + '"set-slot-restrictions"' + m[2], body); assert n == 1, n
at = body.index('"mutationId": "replace-content"'); end = body.index("]\n        }", at) + len("]\n        }")
body = body[:end] + ''',
        {
          "mutationId": "set-slot-restrictions",
          "sourceMutationDirectoryName": "🧱️set-slot-restrictions",
          "mutationDirectoryName": "🧱️set-slot-restrictions",
          "scenarios": [
            {
              "id": "restricts-every-slot",
              "directoryName": "🧱️restricts-every-slot"
            },
            {
              "id": "refuses-a-changed-layout",
              "directoryName": "⛔️refuses-a-changed-layout"
            }
          ]
        }''' + body[end:]
at = body.index('"id": "replace-content",\n          "capability"'); start = body.rindex("        {\n", 0, at)
end = body.index("\n      ]\n    }", at)
block = body[start:end].replace("replace-content", "set-slot-restrictions").replace("ReplaceContent", "SetSlotRestrictions")
body = body[:end] + ",\n" + block + body[end:]
json.loads(body); write(orc, body)

unit = M / "🧪️tests/🔬️unit/🦀️.rs"
sub(unit, "assert_eq!(KINDS.len(), 24);", "assert_eq!(KINDS.len(), 25);")
after(unit, '    assert_eq!(KINDS[23], "replace-content");\n', '    assert_eq!(KINDS[24], "set-slot-restrictions");\n')
after(unit, "        crate::mutations::replace_content(crate::schema::mutations::replace_content::Wfc2dContent::of(&document)),\n", "        crate::mutations::set_slot_restrictions(crate::schema::snapshot::slot_layout_digest(&document), crate::schema::mutations::set_slot_restrictions::pack_tile_sets(&[vec![0], Vec::new()]), crate::schema::snapshot::pack_slot_words(&[0, 1, 0xffff])),\n")

# the editor: a large selection is one packed row per kind
h = E / "✋️manual-collapse/🦀️.rs"
sub(h, "use crate::mutations::{pin_slot, restrict_slot, set_slot_pins, unpin_slot};\n", "use crate::mutations::{pin_slot, restrict_slot, set_slot_pins, set_slot_restrictions, unpin_slot};\n")
after(h, "use crate::schema::mutations::set_slot_pins::{KEEP_PIN, UNPIN};\n", "use crate::schema::mutations::set_slot_restrictions::{pack_tile_sets, KEEP_RESTRICTION, WFC_2D_SLOT_EDIT_LEAVES};\n")
sub(h, "use std::collections::{BTreeMap, BTreeSet};", "use std::collections::{BTreeMap, BTreeSet, HashMap};")
before(h, "/// 📌️ Fixes every chosen slot to `tile`", '''/// 🗜️ `rows` as they are for a few slot changes, which merge between users; beyond that one packed restriction row and one packed pin row.
fn compact(document: &Wfc2dSnapshot, rows: Vec<Wfc2dMutation>) -> Vec<Wfc2dMutation> {
    if rows.len() <= WFC_2D_SLOT_EDIT_LEAVES {
        return rows;
    }
    let slots: HashMap<&str, usize> = document.slots.iter().enumerate().map(|(at, slot)| (slot.id.as_str(), at)).collect();
    let tiles: HashMap<&str, u16> = document.tiles.iter().zip(0..UNPIN).map(|(tile, index)| (tile.id.as_str(), index)).collect();
    let mut pins = vec![KEEP_PIN; document.slots.len()];
    let mut words = vec![KEEP_RESTRICTION; document.slots.len()];
    let mut palette: HashMap<Vec<String>, u16> = HashMap::new();
    let mut sets: Vec<Vec<u16>> = Vec::new();
    let mut rest = Vec::new();
    for row in rows {
        match row {
            Wfc2dMutation::PinSlot(row) => pins[slots[row.id.as_str()]] = tiles[row.tile_id.as_str()],
            Wfc2dMutation::UnpinSlot(row) => pins[slots[row.id.as_str()]] = UNPIN,
            Wfc2dMutation::RestrictSlot(row) => {
                words[slots[row.id.as_str()]] = *palette.entry(row.tile_ids).or_insert_with_key(|ids| {
                    sets.push(ids.iter().map(|id| tiles[id.as_str()]).collect());
                    (sets.len() - 1) as u16
                });
            }
            other => rest.push(other),
        }
    }
    let layout = slot_layout_digest(document);
    if !sets.is_empty() {
        rest.push(set_slot_restrictions(layout.clone(), pack_tile_sets(&sets), pack_slot_words(&words)));
    }
    if pins.iter().any(|word| *word != KEEP_PIN) {
        rest.push(set_slot_pins(layout, pack_slot_words(&pins)));
    }
    rest
}

''')
text = read(h)
for name, following in (("pin_slots", "/// ✂️ Leaves"), ("restrict_slots", "/// 🔓️ Drops"), ("release_slots", "/// 🧷️ Pins every")):
    a = text.index(f"pub fn {name}("); b = text.index(following, a)
    body_start = text.index("    chosen(document, ids)\n", a); body_end = text.index("        .collect()\n}", body_start)
    inner = text[body_start:body_end] + "        .collect();\n    compact(document, rows)\n}"
    inner = inner.replace("    chosen(document, ids)\n", "    let rows = chosen(document, ids)\n", 1)
    text = text[:body_start] + inner + text[body_end + len("        .collect()\n}"):]
write(h, text)
u = E / "✋️manual-collapse/🧪️tests/🔬️unit/🦀️.rs"
write(u, read(u) + '''
#[test]
fn a_large_selection_is_one_packed_row_per_kind_and_undoes_exactly() {
    let mut document = crate::examples::two_room_corridor::document();
    let slot = document.slots[0].clone();
    let tile = document.tiles[0].id.clone();
    document.slots = (0..20_000).map(|index| crate::schema::snapshot::Wfc2dSlot { id: format!("slot-{index:05}"), pinned_tile_id: (index % 2 == 0).then(|| tile.clone()), allowed_tile_ids: Vec::new(), ..slot.clone() }).collect();
    document.edges.clear();
    let ids: Vec<String> = document.slots.iter().map(|slot| slot.id.clone()).collect();
    let restrict = super::restrict_slots(&document, &ids, &[tile.clone()]);
    assert_eq!(restrict.len(), 2);
    let mut narrowed = document.clone();
    let mut undo = Vec::new();
    for row in &restrict {
        undo.push(crate::mutations::inverse_wfc2d_mutation(&narrowed, row).expect("inverse"));
        narrowed = vcs::apply_mutation(&narrowed, row).expect("restricts").0;
    }
    assert!(narrowed.slots.iter().all(|slot| slot.pinned_tile_id.is_none() && slot.allowed_tile_ids == [tile.clone()]));
    let released = super::release_slots(&narrowed, &ids);
    assert_eq!(released.len(), 1);
    for steps in undo.iter().rev() {
        for step in steps.iter().rev() {
            narrowed = vcs::apply_mutation(&narrowed, step).expect("undoes").0;
        }
    }
    assert_eq!(narrowed, document);
}
''')

# vectors by the independent Python model, then the Rust tests of the leaf
spec = importlib.util.spec_from_file_location("oracle", py)
oracle = importlib.util.module_from_spec(spec); spec.loader.exec_module(oracle)
F = S / "🧪️tests/🧫️fixtures/🧬️mutations"
base = json.loads(read(F / "🧲️set-slot-pins/🧲️pins-the-whole-solution/📸️snapshot/⬅️before/🔣️.json"))
words = [0] + [1] * (len(base["slots"]) - 1)
good = {"SetSlotRestrictions": {"layout": oracle.layout_digest(base), "tileSets": oracle.pack_words([1, 0, 0]), "slots": oracle.pack_words(words)}}
if all(slot.get("allowedTileIds", []) == [base["tiles"][0]["id"]] for slot in base["slots"][:1]):
    raise SystemExit("base already restricted")
stale = copy.deepcopy(good); stale["SetSlotRestrictions"]["layout"] = "0" * 64
for folder, mutation in (("🧱️restricts-every-slot", good), ("⛔️refuses-a-changed-layout", stale)):
    diff, messages = oracle.mutate(base, mutation)
    applied = oracle.apply_diff(base, diff)
    rejected = any(message["level"] in ("error", "fatal") for message in messages)
    outcome = {"status": "rejected" if rejected else "applied"}
    if messages: outcome["messages"] = messages
    state = copy.deepcopy(applied)
    for step in ([] if rejected else reversed(oracle.inverse(base, mutation))):
        state = oracle.apply_diff(state, oracle.mutate(state, step)[0])
    assert rejected or (state == base and applied != base), folder
    for name, value in (("📸️snapshot/⬅️before", base), ("📸️snapshot/➡️after", applied), ("🦠️mutation", mutation), ("🔺️diff", diff), ("🎯️outcome", outcome)):
        write(F / "🧱️set-slot-restrictions" / folder / name / "🔣️.json", json.dumps(value, ensure_ascii=False, indent=2) + "\n")
    source = read(M / "🧲️set-slot-pins/🧪️tests/🧲️pins-the-whole-solution/🦀️.rs").replace("set-slot-pins", "set-slot-restrictions").replace("🧲️set-slot-restrictions", "🧱️set-slot-restrictions").replace("🧲️pins-the-whole-solution", folder)
    write(leaf / "🧪️tests" / folder / "🦀️.rs", source)

# the large graph: a tile used everywhere
write(leaf / "🧪️tests/🧱️restrictions/🦀️.rs", '''use crate::mutations::{delete_tile, inverse_wfc2d_mutation, Wfc2dMutation};
use crate::schema::snapshot::{Wfc2dSlot, Wfc2dSnapshot};
use protocol::{Mutation, OpBinary};

fn applied(document: &Wfc2dSnapshot, operation: &Wfc2dMutation) -> Wfc2dSnapshot {
    vcs::apply_mutation(document, operation).expect("applies").0
}

#[test]
fn deleting_a_tile_used_everywhere_undoes_and_redoes_exactly_in_a_few_rows() {
    let mut base = crate::examples::two_room_corridor::document();
    let slot = base.slots[0].clone();
    let mut allowed: Vec<String> = base.tiles.iter().take(2).map(|tile| tile.id.clone()).collect();
    allowed.sort();
    let used = allowed[0].clone();
    base.slots = (0..20_000).map(|index| Wfc2dSlot { id: format!("slot-{index:05}"), pinned_tile_id: (index % 2 == 0).then(|| used.clone()), allowed_tile_ids: allowed.clone(), ..slot.clone() }).collect();
    base.edges.clear();
    let operation: Wfc2dMutation = delete_tile(used);
    let undo = inverse_wfc2d_mutation(&base, &operation).expect("inverse");
    assert!(undo.len() <= 3 + base.rules.len(), "one tile, its rules and one packed row per kind");
    assert!(undo.iter().all(|step| step.encode_op().expect("encodes").len() <= 258_048));
    let deleted = applied(&base, &operation);
    let undone = undo.iter().rev().fold(deleted.clone(), |document, step| applied(&document, step));
    assert_eq!(undone, base);
    assert_eq!(applied(&undone, &operation), deleted);
    assert!(undo.iter().any(|step| <Wfc2dMutation as Mutation<Wfc2dSnapshot>>::descriptor(step).semantic_kind == "set-slot-restrictions"));
}
''')

patch = subprocess.run(["diff", "-ruN", "a", "b"], cwd=P, capture_output=True).stdout
pathlib.Path(P, "wfc2d-restrictions.patch").write_bytes(patch)
print("patch bytes", len(patch))
