import base64, copy, glob, importlib.util, json, os, pathlib, re, shutil, subprocess, sys
sys.dont_write_bytecode = True
W = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d"
P = "/private/tmp/claude-501/s/762468912341/scratchpad/replace"
for side in "ab":
    shutil.rmtree(f"{P}/{side}", ignore_errors=True)
    shutil.copytree(W, f"{P}/{side}", ignore=shutil.ignore_patterns("target", "__pycache__", "node_modules"), symlinks=True)
R = pathlib.Path(P, "b")
S = R / "🏅️standards/🔖️1/🪆️subsets/✳️any"
M = S / "🧬️schema/🧬️mutations"
E = S / "✏️editor"
IO = S / "🚪️io"
def read(p): return pathlib.Path(p).read_text()
def write(p, text):
    p = pathlib.Path(p); p.parent.mkdir(parents=True, exist_ok=True); p.write_text(text)
def sub(p, old, new, count=1):
    text = read(p); found = text.count(old)
    assert found == count, (str(p)[-90:], old[:120], found)
    write(p, text.replace(old, new))
def after(p, needle, extra, count=1): sub(p, needle, needle + extra, count)
def before(p, needle, extra, count=1): sub(p, needle, extra + needle, count)
def cut(body, start, end_marker):
    a = body.index(start); b = body.index(end_marker, a) + len(end_marker)
    return a, b
leaf = M / "🔁️replace-content"
assert not leaf.exists()

write(leaf / "🦀️.rs", '''//! 🔁️ `wfc2d` mutation — `ReplaceContent`: replaces everything the document holds in one row, so loading an example is one
//! undo step whatever the size of the document it replaces. It is its own exact undo.

use crate::diff::Wfc2dDiff;
use crate::schema::snapshot::{Wfc2dRule, Wfc2dSlot, Wfc2dSlotEdge, Wfc2dSnapshot, Wfc2dSolver, Wfc2dTile};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️ReplaceContent
/// 📦️ Everything a document holds besides its schema, every list in ascending id order.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Wfc2dContent {
    pub seed: u64,
    pub solver: Wfc2dSolver,
    pub slots: Vec<Wfc2dSlot>,
    pub edges: Vec<Wfc2dSlotEdge>,
    pub tiles: Vec<Wfc2dTile>,
    pub rules: Vec<Wfc2dRule>,
}

impl Wfc2dContent {
    /// 📸️ The content `document` holds, in canonical order.
    pub fn of(document: &Wfc2dSnapshot) -> Self {
        let mut content = Self { seed: document.seed, solver: document.solver, slots: document.slots.clone(), edges: document.edges.clone(), tiles: document.tiles.clone(), rules: document.rules.clone() };
        content.slots.sort_by(|left, right| left.id.cmp(&right.id));
        content.edges.sort_by(|left, right| left.id.cmp(&right.id));
        content.tiles.sort_by(|left, right| left.id.cmp(&right.id));
        content.rules.sort_by(|left, right| left.id.cmp(&right.id));
        content
    }

    /// ⚖️ Whether `document` already holds exactly this content.
    pub fn is_held_by(&self, document: &Wfc2dSnapshot) -> bool {
        self.seed == document.seed && self.solver == document.solver && self.slots == document.slots && self.edges == document.edges && self.tiles == document.tiles && self.rules == document.rules
    }
}

/// 🧱️ The replaced content travels whole, so the forward operation must fit one sync message.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[mutation_leaf(contract = ::protocol)]
pub struct ReplaceContent {
    pub content: Wfc2dContent,
}

/// 🏗️ Builder — wraps the payload in its dispatch variant.
pub fn replace_content<Op>(content: Wfc2dContent) -> Op
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::replace_content::ReplaceContent>,
{
    Op::from(ReplaceContent { content })
}

impl<Op> MutationKind<Wfc2dSnapshot, Op> for ReplaceContent
where
    Op: protocol::Mutation<Wfc2dSnapshot, Diff = Wfc2dDiff> + From<ReplaceContent>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "replace", entity: "content", kind: "replace-content", record: "ReplaceContent" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Replace document content", "Dokumentinhalt ersetzen")
    }
    fn target(&self) -> Vec<String> {
        Vec::new()
    }
}

impl<Op> protocol::ColdMutationKind<Wfc2dSnapshot, Op> for ReplaceContent
where
    Op: protocol::ColdMutation<Wfc2dSnapshot, ReferenceDiff = Wfc2dDiff> + From<ReplaceContent>,
{
    fn diff(&self, base: &Wfc2dSnapshot) -> protocol::MutationOutcome<Wfc2dDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &Wfc2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️ReplaceContent
''')

write(leaf / "🔺️diff/🦀️.rs", '''//! 🔺️ Diff builder for `ReplaceContent` — every held row removed, every carried row inserted. Content that breaks an
//! invariant of the document is refused whole.

use crate::diff::{Wfc2dDiff, Wfc2dEdgesDelta, Wfc2dEdgesInsertion, Wfc2dEdgesRemoval, Wfc2dRulesDelta, Wfc2dRulesInsertion, Wfc2dRulesRemoval, Wfc2dSlotsDelta, Wfc2dSlotsInsertion, Wfc2dSlotsRemoval, Wfc2dTilesDelta, Wfc2dTilesInsertion, Wfc2dTilesRemoval};
use crate::schema::snapshot::Wfc2dSnapshot;
use std::collections::HashSet;

/// 🔤️ Whether the ids of a list ascend strictly, which also makes them unique.
fn ascending<'rows>(mut ids: impl Iterator<Item = &'rows str>) -> bool {
    let Some(mut held) = ids.next() else { return true };
    ids.all(|id| std::mem::replace(&mut held, id) < id)
}

/// 🚧️ The first invariant `content` breaks.
fn broken(content: &super::Wfc2dContent) -> Option<&'static str> {
    if let Err(reason) = content.solver.validate() {
        return Some(reason);
    }
    if !(ascending(content.slots.iter().map(|row| row.id.as_str())) && ascending(content.edges.iter().map(|row| row.id.as_str())) && ascending(content.tiles.iter().map(|row| row.id.as_str())) && ascending(content.rules.iter().map(|row| row.id.as_str()))) {
        return Some("Every list must hold unique ids in ascending order.");
    }
    let tiles: HashSet<&str> = content.tiles.iter().map(|tile| tile.id.as_str()).collect();
    let slots: HashSet<&str> = content.slots.iter().map(|slot| slot.id.as_str()).collect();
    if content.tiles.len() > usize::from(u16::MAX - 1) || content.tiles.iter().any(|tile| !(tile.weight >= 0.0)) {
        return Some("A document holds at most 65,534 tiles, none with a negative weight.");
    }
    if content.slots.iter().any(|slot| !(slot.width > 0.0 && slot.height > 0.0)) {
        return Some("Every slot must have a positive width and height.");
    }
    if content.slots.iter().any(|slot| !slot.allowed_tile_ids.windows(2).all(|pair| pair[0] < pair[1])) {
        return Some("Every slot must list its allowed tiles sorted and unique.");
    }
    if content.slots.iter().any(|slot| slot.pinned_tile_id.iter().chain(&slot.allowed_tile_ids).any(|id| !tiles.contains(id.as_str()))) {
        return Some("A slot names a tile the content does not have.");
    }
    if content.edges.iter().any(|edge| edge.relation.is_empty() || !slots.contains(edge.from_slot_id.as_str()) || !slots.contains(edge.to_slot_id.as_str())) {
        return Some("An edge must name a relation and join slots of the content.");
    }
    if content.rules.iter().any(|rule| !tiles.contains(rule.tile_a_id.as_str()) || !tiles.contains(rule.tile_b_id.as_str())) {
        return Some("A rule names a tile the content does not have.");
    }
    None
}

pub fn diff(payload: &super::ReplaceContent, base: &Wfc2dSnapshot) -> protocol::MutationOutcome<Wfc2dDiff> {
    let content = &payload.content;
    if let Some(reason) = broken(content) {
        return protocol::MutationOutcome::error("mutation.invariant", reason.to_string(), Vec::<String>::new());
    }
    if content.is_held_by(base) {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The document already holds this content.".to_string());
    }
    protocol::MutationOutcome::new(Wfc2dDiff {
        seed: (content.seed != base.seed).then_some(content.seed),
        solver: (content.solver != base.solver).then_some(content.solver),
        slots: Wfc2dSlotsDelta {
            removed: base.slots.iter().enumerate().map(|(index, row)| Wfc2dSlotsRemoval { id: row.id.clone(), index }).collect(),
            inserted: content.slots.iter().cloned().enumerate().map(|(index, row)| Wfc2dSlotsInsertion { index, row }).collect(),
            ..Default::default()
        },
        edges: Wfc2dEdgesDelta {
            removed: base.edges.iter().enumerate().map(|(index, row)| Wfc2dEdgesRemoval { id: row.id.clone(), index }).collect(),
            inserted: content.edges.iter().cloned().enumerate().map(|(index, row)| Wfc2dEdgesInsertion { index, row }).collect(),
            ..Default::default()
        },
        tiles: Wfc2dTilesDelta {
            removed: base.tiles.iter().enumerate().map(|(index, row)| Wfc2dTilesRemoval { id: row.id.clone(), index }).collect(),
            inserted: content.tiles.iter().cloned().enumerate().map(|(index, row)| Wfc2dTilesInsertion { index, row }).collect(),
            ..Default::default()
        },
        rules: Wfc2dRulesDelta {
            removed: base.rules.iter().enumerate().map(|(index, row)| Wfc2dRulesRemoval { id: row.id.clone(), index }).collect(),
            inserted: content.rules.iter().cloned().enumerate().map(|(index, row)| Wfc2dRulesInsertion { index, row }).collect(),
            ..Default::default()
        },
        ..Default::default()
    })
}
''')

write(leaf / "↩️inverse/🦀️.rs", '''//! ↩️ Inverse for `ReplaceContent` — the same mutation carrying what the document held before.

use crate::schema::snapshot::Wfc2dSnapshot;
use crate::standards::v1::subsets::any::schema::mutations::replace_content::{replace_content, Wfc2dContent};

pub fn inverse<Op>(payload: &super::ReplaceContent, base: &Wfc2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::replace_content::ReplaceContent>,
{
    Ok((!payload.content.is_held_by(base)).then(|| replace_content(Wfc2dContent::of(base))).into_iter().collect())
}
''')

write(leaf / "🔣️.json", read(M / "🧲️set-slot-pins/🔣️.json").replace("set-slot-pins", "replace-content").replace("🧲️", "🔁️").replace("Set Slot Pins", "Replace Content").replace("SetSlotPins", "ReplaceContent"))
def schema_of(kind):
    found = [d for d in M.iterdir() if d.is_dir() and d.name.endswith(kind) and "-" not in d.name[:-len(kind)] and d.name[:-len(kind)] and not d.name[:-len(kind)][-1].isascii()]
    assert len(found) == 1, (kind, found)
    return json.loads(read(found[0] / "🧬️schema/🔣️.json"))
def array(kind, prop, en, de, order):
    item = json.loads(json.dumps(schema_of(kind)["properties"][prop])); item.pop("x-semio-ui", None)
    return {"type": "array", "items": item, "x-semio-ui": {"role": "value", "label": {"en": en, "de": de}, "group": "record", "order": order}}
properties = {
    "seed": schema_of("change-seed")["properties"]["seed"],
    "solver": schema_of("change-solver")["properties"]["solver"],
    "slots": array("create-slot", "slot", "Slots", "Slots", 30),
    "edges": array("connect-slots", "edge", "Edges", "Kanten", 40),
    "tiles": array("create-tile", "tile", "Tiles", "Kacheln", 50),
    "rules": array("create-rule", "rule", "Rules", "Regeln", 60),
}
pins_schema = schema_of("set-slot-pins")
schema = {"$schema": "http://json-schema.org/draft-07/schema#", "$id": pins_schema["$id"].replace("set-slot-pins", "replace-content"), "title": "ReplaceContent", "type": "object", "additionalProperties": False, "required": ["content"],
    "properties": {"content": {"title": "Wfc2dContent", "type": "object", "additionalProperties": False, "required": list(properties), "properties": properties,
        "x-semio-ui": {"role": "value", "label": {"en": "Content", "de": "Inhalt"}, "group": "record", "order": 10}}}}
write(leaf / "🧬️schema/🔣️.json", json.dumps(schema, ensure_ascii=False, indent=2) + "\n")

# module trees: the leaf lives beside set-slot-pins, every other tree re-exports it
pin_mirror = M / "📌️pin-slot/📦️packages/🦀️rust/🪞️mirror/🦀️.rs"
body = read(pin_mirror)
a, b = cut(body, '                        #[path = "."]\n                        pub mod set_slot_pins {', "\n                        }\n")
write(pin_mirror, body[:b] + body[a:b].replace("set_slot_pins", "replace_content").replace("🧲️set-slot-pins", "🔁️replace-content") + body[b:])
for tree in (M / "📦️packages/🦀️rust/🦀️.rs", R / "🏅️standards/🔖️1/📦️packages/🦀️rust/🪞️mirror/🦀️.rs", M / "🎲️change-seed/🧪️tests/🎲️reseeds/📦️packages/🦀️rust/🪞️mirror/🦀️.rs"):
    body = read(tree)
    a, b = cut(body, '                        #[path = "."]\n                        pub mod set_slot_pins {', "\n                        }\n")
    block = body[a:b]
    tests = re.findall(r' *#\[cfg\(test\)\]\n *#\[path = "[^"]*"\]\n *pub mod \w+;\n', block)
    for test in tests: block = block.replace(test, "")
    block = block.replace("set_slot_pins", "replace_content")
    if tests:
        indent = "                            "
        block = block.replace("\n                        }\n", f'\n{indent}#[cfg(test)]\n{indent}#[path = "../../../../../../🔁️replace-content/🧪️tests/🔁️content/🦀️.rs"]\n{indent}pub mod tests_replaces_the_content;\n                        }}\n')
    write(tree, body[:b] + block + body[b:])

agg = M / "🦀️.rs"
sub(agg, "sync_bounded(SetSlotPins)", "sync_bounded(SetSlotPins, ReplaceContent)")
after(agg, "    SetSlotPins(crate::standards::v1::subsets::any::schema::mutations::set_slot_pins::SetSlotPins),\n", "    ReplaceContent(crate::standards::v1::subsets::any::schema::mutations::replace_content::ReplaceContent),\n")
after(agg, '    "set-slot-pins",\n', '    "replace-content",\n')
before(agg, "/// 🏗️ Builder of the `resize_slot` leaf", '''/// 🔁️ Builder of the `replace_content` leaf for this aggregate; the leaf builder stays generic over its aggregate.
pub fn replace_content(content: crate::standards::v1::subsets::any::schema::mutations::replace_content::Wfc2dContent) -> Wfc2dMutation {
    crate::standards::v1::subsets::any::schema::mutations::replace_content::replace_content::<Wfc2dMutation>(content)
}

''')
history = M / "🎯️history-target/🦀️.rs"
text = read(history)
if "SetSlotPins" in text:
    write(history, text.replace("SetSlotPins(_)", "SetSlotPins(_) | ReplaceContent(_)", 1))

j = M / "🔣️.json"
sub(j, '/mutation/set-slot-pins/schema.json"\n        }\n      }\n    }', '''/mutation/set-slot-pins/schema.json"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "ReplaceContent"
      ],
      "properties": {
        "ReplaceContent": {
          "$ref": "https://json.schemas.assets.semio-tech.com/s/wfc/wfc2d/1/any/mutation/replace-content/schema.json"
        }
      }
    }''')
json.loads(read(j))
g = M / "🔗️.graphql"
before(g, '"""🧬️ `CreateTile` payload."""\n', '"""📦️ Everything a document holds besides its schema."""\ntype Wfc2dContent {\n  seed: Float!\n  solver: Wfc2dSolver!\n  slots: [Wfc2dSlot!]!\n  edges: [Wfc2dSlotEdge!]!\n  tiles: [Wfc2dTile!]!\n  rules: [Wfc2dRule!]!\n}\n\n"""🔁️ `ReplaceContent` payload."""\ntype Wfc2dReplaceContent {\n  content: Wfc2dContent!\n}\n\n')
after(g, "  setSlotPins: Wfc2dSetSlotPins\n", "  replaceContent: Wfc2dReplaceContent\n")
pr = M / "🛰️.proto"
before(pr, "message Wfc2dCreateTile {", "message Wfc2dContent {\n  uint64 seed = 1;\n  Wfc2dSolver solver = 2;\n  repeated Wfc2dSlot slots = 3;\n  repeated Wfc2dSlotEdge edges = 4;\n  repeated Wfc2dTile tiles = 5;\n  repeated Wfc2dRule rules = 6;\n}\n\nmessage Wfc2dReplaceContent {\n  Wfc2dContent content = 1;\n}\n\n")
after(pr, "    Wfc2dSetSlotPins set_slot_pins = 23;\n", "    Wfc2dReplaceContent replace_content = 24;\n")

ts = M / "🟦️.ts"
after(ts, '  "set-slot-pins",\n', '  "replace-content",\n')
sub(ts, "  | { readonly SetSlotPins: { readonly layout: string; readonly pins: string } };", "  | { readonly SetSlotPins: { readonly layout: string; readonly pins: string } }\n  | { readonly ReplaceContent: { readonly content: Wfc2dContent } };")
before(ts, "/** 🤚️ The word of a slot whose pin stays. */", '''/** 📦️ Everything a document holds besides its schema, every list in ascending id order. */
export type Wfc2dContent = Pick<Wfc2dSnapshot, "seed" | "solver" | "slots" | "edges" | "tiles" | "rules">;

/** 📸️ The content `base` holds. */
export function wfc2dContent(base: Wfc2dSnapshot): Wfc2dContent {
  return { seed: base.seed, solver: base.solver, slots: base.slots, edges: base.edges, tiles: base.tiles, rules: base.rules };
}

/** 🚧️ Whether replacement content breaks an invariant of the document. */
function contentBroken(content: Wfc2dContent): boolean {
  const ascending = (rows: readonly { readonly id: string }[]) => rows.every((row, index) => index === 0 || rows[index - 1]!.id < row.id);
  if (wfc2dSolverRefusal(content.solver) !== null || ![content.slots, content.edges, content.tiles, content.rules].every(ascending)) return true;
  const tiles = new Set(content.tiles.map((tile) => tile.id));
  const slots = new Set(content.slots.map((slot) => slot.id));
  const slotBroken = (slot: Wfc2dSlot) => {
    const allowed = slot.allowedTileIds ?? [];
    const named = slot.pinnedTileId === undefined ? allowed : [...allowed, slot.pinnedTileId];
    return !(binary64Value(slot.width) > 0 && binary64Value(slot.height) > 0) || !named.every((id) => tiles.has(id)) || !allowed.every((id, index) => index === 0 || allowed[index - 1]! < id);
  };
  return (
    content.tiles.length > UNPIN ||
    content.tiles.some((tile) => !(binary64Value(tile.weight) >= 0)) ||
    content.slots.some(slotBroken) ||
    content.edges.some((edge) => edge.relation.length === 0 || !slots.has(edge.fromSlotId) || !slots.has(edge.toSlotId)) ||
    content.rules.some((rule) => !tiles.has(rule.tileAId) || !tiles.has(rule.tileBId))
  );
}

''')
before(ts, '  if ("SetSlotPins" in mutation) {\n    const { layout, pins } = mutation.SetSlotPins;\n    if (layout !== slotLayoutDigest(base)) return refuse', '''  if ("ReplaceContent" in mutation) {
    const { content } = mutation.ReplaceContent;
    if (contentBroken(content)) return refuse("error", "mutation.invariant");
    const held = wfc2dContent(base);
    if (isDeepStrictEqual(held, content)) return noop();
    const all = <T extends { readonly id: string }, P>(rows: readonly T[], next: readonly T[]) => wfc2dRows<T, P>(rows, { removed: rows.map((row) => row.id), added: next });
    return ok({
      ...(isDeepStrictEqual(held.seed, content.seed) ? {} : { seed: content.seed }),
      ...(isDeepStrictEqual(held.solver, content.solver) ? {} : { solver: content.solver }),
      slots: all(base.slots, content.slots),
      edges: all(base.edges, content.edges),
      tiles: all(base.tiles, content.tiles),
      rules: all(base.rules, content.rules),
    });
  }
''')
before(ts, '  if ("SetSlotPins" in mutation) {\n    const { layout, pins } = mutation.SetSlotPins;\n    const words = slotWords(base, pins);\n    if (layout !== slotLayoutDigest(base) || !words)', '''  if ("ReplaceContent" in mutation) {
    const held = wfc2dContent(base);
    return isDeepStrictEqual(held, mutation.ReplaceContent.content) ? [] : [{ ReplaceContent: { content: held } }];
  }
''')
after(ts, 'import {createHash} from "node:crypto";\n', 'import {isDeepStrictEqual} from "node:util";\n')
support = S / "🧬️schema/🧪️tests/🧩️suite/🧰️support/🟦️.ts"
sub(support, "if('SetSlotPins'in r){", "if('ReplaceContent'in r){const c=row(row(r.ReplaceContent).content);return{ReplaceContent:{content:{seed:seed(c.seed),solver:solver(c.solver),slots:list(c.slots).map(slot),edges:list(c.edges).map(edge),tiles:list(c.tiles).map(tile),rules:list(c.rules).map(rule)}}};}if('SetSlotPins'in r){")

t = IO / "📝️text/🧬️mutations/🦀️.rs"
after(t, "use crate::schema::mutations::set_slot_pins::SetSlotPins;\n", "use crate::schema::mutations::replace_content::ReplaceContent;\n")
before(t, "    SetSlotPins {\n", "    ReplaceContent {\n        content: semio_framework_value::DslValue,\n    },\n")
after(t, "        Wfc2dMutation::SetSlotPins(SetSlotPins { layout, pins }) => Wfc2dOperationDsl::SetSlotPins { layout: layout.clone(), pins: pins.clone() },\n", "        Wfc2dMutation::ReplaceContent(ReplaceContent { content }) => Wfc2dOperationDsl::ReplaceContent { content: semio_framework_value::ToValue::to_value(content) },\n")
after(t, "        Wfc2dOperationDsl::SetSlotPins { layout, pins } => Wfc2dMutation::SetSlotPins(SetSlotPins { layout, pins }),\n", '''        Wfc2dOperationDsl::ReplaceContent { content } => Wfc2dMutation::ReplaceContent(ReplaceContent {
            content: semio_framework_value::FromValue::from_value(content).map_err(|error| semio_framework_diagnostic::TextError::new(error.kind, format!("invalid document content: {error}"), semio_framework_diagnostic::TextSpan::at(1, 1)))?,
        }),
''')
o = IO / "💾️binary/🧬️mutations/original.rs"
sub(o, "set_slot_pins::SetSlotPins,", "set_slot_pins::SetSlotPins, replace_content::{ReplaceContent, Wfc2dContent},")
body = read(o)
start = body.index("#[derive(RetireOwned)]\npub struct WireMedia")
end = body.index("#[derive(DslRecord, DslOwnedReceiving, RetireOwned)]\npub struct WireTile", start)
media = body[start:end]
pieces = media.replace("WireMedia", "WireContent").replace("Wfc2dTileMedia", "Wfc2dContent").replace("expected WFC2D tile media", "expected WFC2D document content")
write(o, body[:end] + pieces + body[end:])
after(o, "    SetSlotPins { layout: String, pins: String },\n", "    ReplaceContent { content: WireContent },\n")
after(o, "        Wire::SetSlotPins { layout, pins } => Wfc2dMutation::SetSlotPins(SetSlotPins { layout, pins }),\n", "        Wire::ReplaceContent { content } => Wfc2dMutation::ReplaceContent(ReplaceContent { content: content.0.unwrap_or_default() }),\n")
for name, quote, joint in (("📖️.grammar.semio", '"', " / "), ("🔤️.ebnf", '"', " | "), ("🅰️.g4", "'", " | ")):
    after(IO / "📝️text/🧬️mutations" / name, quote + "set-slot-pins" + quote, joint + quote + "replace-content" + quote)

py = S / "🧪️tests/🧩️mutate-wfc2d-1/🐍️.py"
after(py, '    "set-slot-pins",\n', '    "replace-content",\n')
sub(py, '    if variant == "SetSlotPins":\n        if payload["layout"] != layout_digest(document):', '''    if variant == "ReplaceContent":
        content = payload["content"]
        if content_broken(content):
            return refuse("error", "mutation.invariant")
        held = content_of(document)
        if held == content:
            return noop()
        delta = diff_of(**{member: rows(removed=[row["id"] for row in document[member]], added=content[member]) for member in COLLECTIONS})
        for member in ("seed", "solver"):
            if held[member] != content[member]:
                delta[member] = content[member]
        return delta, []
    if variant == "SetSlotPins":
        if payload["layout"] != layout_digest(document):''')
before(py, '    if variant == "SetSlotPins":\n        words = pin_words(document, payload)\n        if payload["layout"] != layout_digest(document) or words is None:', '''    if variant == "ReplaceContent":
        return [] if content_of(document) == payload["content"] else [{"ReplaceContent": {"content": content_of(document)}}]
''')
before(py, "def legacy_mutate(document, mutation):", '''def content_of(document):
    """📦️ Everything a document holds besides its schema."""
    return {member: document[member] for member in MEMBERS if member != "schema"}


def content_broken(content):
    """🚧️ Whether replacement content breaks an invariant of the document."""
    for member in COLLECTIONS:
        ids = [row["id"] for row in content[member]]
        if any(left >= right for left, right in zip(ids, ids[1:])):
            return True
    tiles = {tile["id"] for tile in content["tiles"]}
    slots = {slot["id"] for slot in content["slots"]}
    for slot in content["slots"]:
        allowed = slot.get("allowedTileIds", [])
        named = allowed + ([slot["pinnedTileId"]] if slot.get("pinnedTileId") is not None else [])
        if min(slot["width"], slot["height"]) <= 0 or allowed != sorted(set(allowed)) or not set(named) <= tiles:
            return True
    return (
        solver_refused(content["solver"])
        or len(tiles) > 0xFFFE
        or any(tile["weight"] < 0 for tile in content["tiles"])
        or any(not edge["relation"] or not {edge["fromSlotId"], edge["toSlotId"]} <= slots for edge in content["edges"])
        or any(not {rule["tileAId"], rule["tileBId"]} <= tiles for rule in content["rules"])
    )


''')
feature = S / "🧪️tests/🧩️mutate-wfc2d-1/🥒️.feature"
lines = read(feature).split("\n"); out = []; rows_added = 0
for line in lines:
    out.append(line)
    if line.strip().startswith("| set-slot-pins "):
        out.append(line.split("|")[0] + "| replace-content              | replace-content      | 🔁️replace-content/🔁️loads-another-document                        |"); rows_added += 1
assert rows_added == 2, rows_added
write(feature, "\n".join(out).replace("twenty-three", "twenty-four"))
sub(py, "twenty-three", "twenty-four", read(py).count("twenty-three"))

orc = S / "🔮️oracles/🔣️.json"
body = read(orc)
body, n = re.subn(r'(\n\s*)"set-slot-pins"(\n\s*\])', lambda m: m[1] + '"set-slot-pins",' + m[1] + '"replace-content"' + m[2], body); assert n == 1, n
at = body.index('"mutationId": "set-slot-pins"'); end = body.index("]\n        }", at) + len("]\n        }")
body = body[:end] + ''',
        {
          "mutationId": "replace-content",
          "sourceMutationDirectoryName": "🔁️replace-content",
          "mutationDirectoryName": "🔁️replace-content",
          "scenarios": [
            {
              "id": "loads-another-document",
              "directoryName": "🔁️loads-another-document"
            },
            {
              "id": "refuses-a-repeated-tile",
              "directoryName": "⛔️refuses-a-repeated-tile"
            }
          ]
        }''' + body[end:]
at = body.index('"id": "set-slot-pins",\n          "capability"'); start = body.rindex("        {\n", 0, at)
end = body.index("\n      ]\n    }", at)
block = body[start:end].replace("set-slot-pins", "replace-content").replace("SetSlotPins", "ReplaceContent")
body = body[:end] + ",\n" + block + body[end:]
json.loads(body); write(orc, body)

unit = M / "🧪️tests/🔬️unit/🦀️.rs"
sub(unit, "assert_eq!(KINDS.len(), 23);", "assert_eq!(KINDS.len(), 24);")
after(unit, '    assert_eq!(KINDS[22], "set-slot-pins");\n', '    assert_eq!(KINDS[23], "replace-content");\n')
after(unit, "crate::schema::snapshot::pack_slot_words(&[1, 0xfffe, 0xffff])),\n", "        crate::mutations::replace_content(crate::schema::mutations::replace_content::Wfc2dContent::of(&document)),\n")

write(leaf / "🧪️tests/🔁️content/🦀️.rs", '''use crate::mutations::{replace_content, Wfc2dMutation};
use crate::schema::snapshot::{Wfc2dSlot, Wfc2dSnapshot};
use crate::standards::v1::subsets::any::schema::mutations::replace_content::Wfc2dContent;
use protocol::{ColdMutation, Mutation, OpBinary};

#[test]
fn loading_over_the_largest_document_is_one_small_operation_that_undoes_and_redoes_exactly() {
    let next = Wfc2dContent::of(&crate::examples::hex_ring::document());
    let mut base: Wfc2dSnapshot = crate::examples::two_room_corridor::document();
    let slot = base.slots[0].clone();
    base.slots = (0..65536).map(|index| Wfc2dSlot { id: format!("slot-{index:05}"), ..slot.clone() }).collect();
    base.edges.clear();
    let operation: Wfc2dMutation = replace_content(next.clone());
    assert!(operation.encode_op().expect("encodes").len() <= 258_048);
    assert_eq!(<Wfc2dMutation as Mutation<Wfc2dSnapshot>>::inverse_rows(&operation), 1);
    let undo = <Wfc2dMutation as ColdMutation<Wfc2dSnapshot>>::inverse(&operation, &base).expect("inverse");
    assert_eq!(undo.len(), 1);
    let loaded = vcs::apply_mutation(&base, &operation).expect("loads").0;
    assert!(next.is_held_by(&loaded));
    let undone = vcs::apply_mutation(&loaded, &undo[0]).expect("undoes").0;
    assert_eq!(undone, base);
    assert_eq!(vcs::apply_mutation(&undone, &operation).expect("redoes").0, loaded);
}

#[test]
fn every_example_is_loadable_content() {
    let mut document = crate::examples::two_room_corridor::document();
    for next in crate::examples::documents() {
        let content = Wfc2dContent::of(&next);
        if !content.is_held_by(&document) {
            document = vcs::apply_mutation(&document, &replace_content::<Wfc2dMutation>(content.clone())).expect("loads").0;
        }
        assert!(content.is_held_by(&document));
    }
}
''')

# the editor
d = E / "🧭️dispatch-and-artifact-editor/🦀️.rs"
sub(d, "            return Ok(Emit::effect(wfc2d_load_document_effect(&next)));\n", '''            let content = crate::schema::mutations::replace_content::Wfc2dContent::of(&next);
            return Ok(if content.is_held_by(document) { Emit::default() } else { Emit::mutations(vec![crate::mutations::replace_content(content)]) });
''')
v = E / "🕸️graph-view-args-and-gestures/🦀️.rs"
body = read(v)
a = body.index("/// 🗃️ The whole-document load the picker answers with."); b = body.index("//#endregion 🗃️Examples", a)
write(v, body[:a] + body[b:])
sub(E / "🦀️.rs", ", wfc2d_load_document_effect", "")
c = E / "🧾️command-enum-and-retained-routes/🦀️.rs"
sub(c, '''The example
/// picker is `HostOnly` — it answers a whole-document `Effect::LoadDocument`, which is not an edit, so
/// re-picking the boot example mints no phantom undo entry.''', '''The example
/// picker replaces the document content in one artifact mutation, so loading is one undo step.''')
sub(c, "    ArtifactToolPublicationContract { tool_id: WFC_2D_SET_ACTIVE_EXAMPLE, lanes: &[ArtifactToolPublicationLane::HostOnly] },\n", "    artifact_route(WFC_2D_SET_ACTIVE_EXAMPLE),\n")
u = E / "🧪️tests/🔬️unit/🦀️.rs"
body = read(u)
a = body.index("/// 🗃️ The example picker answers a whole-document LOAD"); b = body.index('    let Err(fault) = dispatch(&Wfc2dEditorCommand::SetActiveExample { example_id: "not-an-example"', a)
write(u, body[:a] + '''/// 🗃️ Loading an example replaces the content in one mutation, so one undo step; the content already held is no edit.
#[test]
fn the_example_picker_replaces_the_content_in_one_mutation() {
    let document = crate::examples::two_room_corridor::document();
    for example_id in [crate::examples::two_room_corridor::ID, crate::examples::wall_roof_facade_strip::ID, crate::examples::hex_ring::ID, crate::examples::terrain_ring::ID] {
        let emit = dispatch(&Wfc2dEditorCommand::SetActiveExample { example_id: example_id.to_string() }, &document, &Wfc2dConfig::default()).expect("every offered example loads");
        assert!(emit.effects.is_empty(), "no load effect drops the history");
        assert_eq!(emit.artifact_mutations.len(), usize::from(example_id != crate::examples::two_room_corridor::ID));
    }
''' + body[b:])

# vectors, written by the independent Python model
spec = importlib.util.spec_from_file_location("oracle", py)
oracle = importlib.util.module_from_spec(spec); spec.loader.exec_module(oracle)
F = S / "🧪️tests/🧫️fixtures/🧬️mutations"
base = json.loads(read(F / "🚧️restrict-slot/🚧️restricts-slot-a-to-the-roof-tile/📸️snapshot/⬅️before/🔣️.json"))
content = copy.deepcopy(oracle.content_of(base))
content["seed"] += 1
content["tiles"] = content["tiles"][:1]
only = content["tiles"][0]["id"]
hall = dict(content["slots"][0], id="hall", allowedTileIds=[only]); hall.pop("pinnedTileId", None)
content["slots"], content["edges"], content["rules"] = [hall], [], []
repeated = dict(content, tiles=content["tiles"] * 2)
for folder, carried in (("🔁️loads-another-document", content), ("⛔️refuses-a-repeated-tile", repeated)):
    mutation = {"ReplaceContent": {"content": carried}}
    diff, messages = oracle.mutate(base, mutation)
    applied = oracle.apply_diff(base, diff)
    rejected = any(message["level"] in ("error", "fatal") for message in messages)
    outcome = {"status": "rejected" if rejected else "applied"}
    if messages: outcome["messages"] = messages
    state = copy.deepcopy(applied)
    for step in ([] if rejected else oracle.inverse(base, mutation)):
        state = oracle.apply_diff(state, oracle.mutate(state, step)[0])
    assert rejected or (state == base and applied != base), folder
    for name, value in (("📸️snapshot/⬅️before", base), ("📸️snapshot/➡️after", applied), ("🦠️mutation", mutation), ("🔺️diff", diff), ("🎯️outcome", outcome)):
        write(F / "🔁️replace-content" / folder / name / "🔣️.json", json.dumps(value, ensure_ascii=False, indent=2) + "\n")

patch = subprocess.run(["diff", "-ruN", "a", "b"], cwd=P, capture_output=True).stdout
pathlib.Path(P, "wfc2d-replace-content.patch").write_bytes(patch)
print("patch bytes", len(patch))
