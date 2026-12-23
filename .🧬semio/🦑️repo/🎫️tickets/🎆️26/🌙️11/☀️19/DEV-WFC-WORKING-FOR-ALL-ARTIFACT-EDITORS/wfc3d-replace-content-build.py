import glob, json, os, re, base64, hashlib
P = '/private/tmp/claude-501/s/853863778890/scratchpad/p5'
S = glob.glob(P + '/b/*s/*/*wfc/*/*3d/*/*1/*/*any')[0]
def one(pattern):
    found = glob.glob(S + '/' + pattern)
    assert len(found) == 1, (pattern, found)
    return found[0]
def read(path): return open(path, encoding='utf-8').read()
def write(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    open(path, 'w', encoding='utf-8').write(text)
def sub(path, old, new, count=1):
    text = read(path)
    found = text.count(old)
    assert found == count if count else found > 0, (path[-90:], old[:120], found)
    write(path, text.replace(old, new))
def after(path, needle, extra, count=1): sub(path, needle, needle + extra, count)
compact = lambda value: json.dumps(value, ensure_ascii=False, separators=(',', ':'))

M = one('🧬️schema/🧬️mutations')
E = one('✏️editor')
IO = one('🚪️io')
leaf = M + '/🔁️replace-content'
assert not os.path.exists(leaf)
model = M + '/🧱️set-slot-restrictions'

write(leaf + '/🦀️.rs', '''//! 🔁️ `wfc3d` mutation — `ReplaceContent`: replaces everything the document holds in one row, so loading an example is one
//! undo step whatever the size of the document it replaces. It is its own exact undo.

use crate::diff::Wfc3dDiff;
use crate::schema::snapshot::{GraphRule, Slot3d, SlotEdge, Tile, Wfc3dSnapshot, Wfc3dSolver};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️ReplaceContent
/// 📦️ Everything a document holds besides its schema, every list in ascending id order.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Wfc3dContent {
    pub seed: u64,
    pub solver: Wfc3dSolver,
    pub slots: Vec<Slot3d>,
    pub edges: Vec<SlotEdge>,
    pub tiles: Vec<Tile>,
    pub rules: Vec<GraphRule>,
}

impl Wfc3dContent {
    /// 📸️ The content `document` holds.
    pub fn of(document: &Wfc3dSnapshot) -> Self {
        Self { seed: document.seed, solver: document.solver, slots: document.slots.clone(), edges: document.edges.clone(), tiles: document.tiles.clone(), rules: document.rules.clone() }
    }

    /// ⚖️ Whether `document` already holds exactly this content.
    pub fn is_held_by(&self, document: &Wfc3dSnapshot) -> bool {
        self.seed == document.seed && self.solver == document.solver && self.slots == document.slots && self.edges == document.edges && self.tiles == document.tiles && self.rules == document.rules
    }
}

/// 🧱️ The replaced content travels whole, so the forward operation must fit one sync message.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[mutation_leaf(contract = ::protocol)]
pub struct ReplaceContent {
    pub content: Wfc3dContent,
}

/// 🏗️ Builder — wraps the payload in its dispatch variant.
pub fn replace_content<Op>(content: Wfc3dContent) -> Op
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::replace_content::ReplaceContent>,
{
    Op::from(ReplaceContent { content })
}

impl<Op> MutationKind<Wfc3dSnapshot, Op> for ReplaceContent
where
    Op: protocol::Mutation<Wfc3dSnapshot, Diff = Wfc3dDiff> + From<ReplaceContent>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "replace", entity: "content", kind: "replace-content", record: "ReplaceContent" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Replace document content", "Dokumentinhalt ersetzen")
    }
    fn target(&self) -> Vec<String> {
        Vec::new()
    }
}

impl<Op> protocol::ColdMutationKind<Wfc3dSnapshot, Op> for ReplaceContent
where
    Op: protocol::ColdMutation<Wfc3dSnapshot, ReferenceDiff = Wfc3dDiff> + From<ReplaceContent>,
{
    fn diff(&self, base: &Wfc3dSnapshot) -> protocol::MutationOutcome<Wfc3dDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &Wfc3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️ReplaceContent
''')

write(leaf + '/🔺️diff/🦀️.rs', '''//! 🔺️ Diff builder for `ReplaceContent` — every held row removed, every carried row inserted. Content that breaks an
//! invariant of the document is refused whole.

use crate::diff::{Wfc3dDiff, Wfc3dEdgesDelta, Wfc3dEdgesInsertion, Wfc3dEdgesRemoval, Wfc3dRulesDelta, Wfc3dRulesInsertion, Wfc3dRulesRemoval, Wfc3dSlotsDelta, Wfc3dSlotsInsertion, Wfc3dSlotsRemoval, Wfc3dTilesDelta, Wfc3dTilesInsertion, Wfc3dTilesRemoval};
use crate::schema::snapshot::Wfc3dSnapshot;
use std::collections::HashSet;

/// 🔤️ Whether the ids of a list ascend strictly, which also makes them unique.
fn ascending<'rows>(mut ids: impl Iterator<Item = &'rows str>) -> bool {
    let Some(mut held) = ids.next() else { return true };
    ids.all(|id| std::mem::replace(&mut held, id) < id)
}

/// 🚧️ The first invariant `content` breaks.
fn broken(content: &super::Wfc3dContent) -> Option<&'static str> {
    if let Err(reason) = content.solver.validate() {
        return Some(reason);
    }
    if !(ascending(content.slots.iter().map(|row| row.id.as_str())) && ascending(content.edges.iter().map(|row| row.id.as_str())) && ascending(content.tiles.iter().map(|row| row.id.as_str())) && ascending(content.rules.iter().map(|row| row.id.as_str()))) {
        return Some("Every list must hold unique ids in ascending order.");
    }
    let tiles: HashSet<&str> = content.tiles.iter().map(|tile| tile.id.as_str()).collect();
    let slots: HashSet<&str> = content.slots.iter().map(|slot| slot.id.as_str()).collect();
    if content.tiles.iter().any(|tile| tile.weight.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater)) {
        return Some("Every tile must carry a positive selection weight.");
    }
    if content.slots.iter().any(|slot| slot.width <= 0.0 || slot.height <= 0.0 || slot.depth <= 0.0) {
        return Some("Every slot must have a positive width, height and depth.");
    }
    if content.slots.iter().any(|slot| !slot.restricted_tile_ids.windows(2).all(|pair| pair[0] < pair[1])) {
        return Some("Every slot must list its restricted tiles sorted and unique.");
    }
    if content.slots.iter().any(|slot| slot.pinned_tile_id.iter().chain(&slot.restricted_tile_ids).any(|id| !tiles.contains(id.as_str()))) {
        return Some("A slot names a tile the content does not have.");
    }
    if content.edges.iter().any(|edge| edge.from_slot_id == edge.to_slot_id || !slots.contains(edge.from_slot_id.as_str()) || !slots.contains(edge.to_slot_id.as_str())) {
        return Some("An edge must join two different slots of the content.");
    }
    if content.rules.iter().any(|rule| !tiles.contains(rule.tile_a_id.as_str()) || !tiles.contains(rule.tile_b_id.as_str())) {
        return Some("A rule names a tile the content does not have.");
    }
    None
}

pub fn diff(payload: &super::ReplaceContent, base: &Wfc3dSnapshot) -> protocol::MutationOutcome<Wfc3dDiff> {
    let content = &payload.content;
    if let Some(reason) = broken(content) {
        return protocol::MutationOutcome::error("mutation.invariant", reason.to_string(), Vec::<String>::new());
    }
    if content.is_held_by(base) {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The document already holds this content.".to_string());
    }
    protocol::MutationOutcome::new(Wfc3dDiff {
        seed: (content.seed != base.seed).then_some(content.seed),
        solver: (content.solver != base.solver).then_some(content.solver),
        slots: Wfc3dSlotsDelta {
            removed: base.slots.iter().enumerate().map(|(index, row)| Wfc3dSlotsRemoval { id: row.id.clone(), index }).collect(),
            inserted: content.slots.iter().cloned().enumerate().map(|(index, row)| Wfc3dSlotsInsertion { index, row }).collect(),
            ..Default::default()
        },
        edges: Wfc3dEdgesDelta {
            removed: base.edges.iter().enumerate().map(|(index, row)| Wfc3dEdgesRemoval { id: row.id.clone(), index }).collect(),
            inserted: content.edges.iter().cloned().enumerate().map(|(index, row)| Wfc3dEdgesInsertion { index, row }).collect(),
            ..Default::default()
        },
        tiles: Wfc3dTilesDelta {
            removed: base.tiles.iter().enumerate().map(|(index, row)| Wfc3dTilesRemoval { id: row.id.clone(), index }).collect(),
            inserted: content.tiles.iter().cloned().enumerate().map(|(index, row)| Wfc3dTilesInsertion { index, row }).collect(),
            ..Default::default()
        },
        rules: Wfc3dRulesDelta {
            removed: base.rules.iter().enumerate().map(|(index, row)| Wfc3dRulesRemoval { id: row.id.clone(), index }).collect(),
            inserted: content.rules.iter().cloned().enumerate().map(|(index, row)| Wfc3dRulesInsertion { index, row }).collect(),
            ..Default::default()
        },
        ..Default::default()
    })
}
''')

write(leaf + '/↩️inverse/🦀️.rs', '''//! ↩️ Inverse for `ReplaceContent` — the same mutation carrying what the document held before.

use crate::schema::snapshot::Wfc3dSnapshot;
use crate::standards::v1::subsets::any::schema::mutations::replace_content::{replace_content, Wfc3dContent};

pub fn inverse<Op>(payload: &super::ReplaceContent, base: &Wfc3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::replace_content::ReplaceContent>,
{
    Ok((!payload.content.is_held_by(base)).then(|| replace_content(Wfc3dContent::of(base))).into_iter().collect())
}
''')

# descriptor and schema
text = read(model + '/🔣️.json').replace('set-slot-restrictions', 'replace-content').replace('🧱️', '🔁️').replace('Set Slot Restrictions', 'Replace Content').replace('SetSlotRestrictions', 'ReplaceContent').replace('"binaryTag": 23', '"binaryTag": 24')
assert '"binaryTag": 24' in text
write(leaf + '/🔣️.json', text)
def schema_of(name):
    found = [d for d in os.listdir(M) if d.endswith(name) and not d.endswith('dis' + name) and not d[:-len(name)].isascii() and '-' not in d[:-len(name)]]
    assert len(found) == 1, (name, found)
    return json.loads(read(M + '/' + found[0] + '/🧬️schema/🔣️.json'))
def array(source, prop, en, de, order):
    item = json.loads(json.dumps(schema_of(source)['properties'][prop]))
    item.pop('x-semio-ui', None)
    return {"type": "array", "items": item, "x-semio-ui": {"role": "value", "label": {"en": en, "de": de}, "group": "record", "order": order}}
properties = {
    "seed": schema_of('change-seed')['properties']['seed'],
    "solver": schema_of('change-solver')['properties']['solver'],
    "slots": array('create-slot', 'slot', 'Slots', 'Slots', 30),
    "edges": array('connect-slots', 'edge', 'Edges', 'Kanten', 40),
    "tiles": array('create-tile', 'tile', 'Tiles', 'Kacheln', 50),
    "rules": array('create-rule', 'rule', 'Rules', 'Regeln', 60),
}
schema = {"$schema": "http://json-schema.org/draft-07/schema#", "$id": schema_of('set-slot-restrictions')['$id'].replace('set-slot-restrictions', 'replace-content'), "title": "ReplaceContent", "type": "object", "additionalProperties": False, "required": ["content"],
    "properties": {"content": {"title": "Wfc3dContent", "type": "object", "additionalProperties": False, "required": list(properties), "properties": properties,
        "x-semio-ui": {"role": "value", "label": {"en": "Content", "de": "Inhalt"}, "group": "record", "order": 10}}}}
write(leaf + '/🧬️schema/🔣️.json', json.dumps(schema, ensure_ascii=False, indent=2) + '\n')

# mirror
mirror = M + '/📦️packages/🦀️rust/🪞️mirror/🦀️.rs'
body = read(mirror)
start = body.index('                        #[path = "."]\n                        pub mod set_slot_restrictions {')
end = body.index('                        }\n', start) + len('                        }\n')
block = body[start:end].replace('set_slot_restrictions', 'replace_content').replace('🧱️set-slot-restrictions', '🔁️replace-content')
block, n = re.subn(r' *#\[cfg\(test\)\]\n *#\[path = "[^"]*🧪️tests[^"]*"\]\n *pub mod \w+;\n', '', block)
assert n == 1, n
write(mirror, body[:end] + block + body[end:])

agg = M + '/🦀️.rs'
sub(agg, 'sync_bounded(SetSlotPins, SetSlotRestrictions)', 'sync_bounded(SetSlotPins, SetSlotRestrictions, ReplaceContent)')
after(agg, '    SetSlotRestrictions(crate::standards::v1::subsets::any::schema::mutations::set_slot_restrictions::SetSlotRestrictions),\n', '    ReplaceContent(crate::standards::v1::subsets::any::schema::mutations::replace_content::ReplaceContent),\n')
after(agg, '    "set-slot-restrictions",\n', '    "replace-content",\n')
body = read(agg)
start = body.index('/// 🏗️ Builder of the `set_slot_restrictions` leaf')
end = body.index('\n}\n', start) + 3
write(agg, body[:end] + '''
/// 🏗️ Builder of the `replace_content` leaf for this aggregate; the leaf builder stays generic over its aggregate.
pub fn replace_content(content: crate::standards::v1::subsets::any::schema::mutations::replace_content::Wfc3dContent) -> Wfc3dMutation {
    crate::standards::v1::subsets::any::schema::mutations::replace_content::replace_content::<Wfc3dMutation>(content)
}
''' + body[end:])
sub(M + '/🎯️history-target/🦀️.rs', 'SetSlotRestrictions(_) => None', 'SetSlotRestrictions(_) | ReplaceContent(_) => None')
j = M + '/🔣️.json'
after(j, '"$ref": "https://json.schemas.assets.semio-tech.com/s/wfc/wfc3d/1/any/mutation/set-slot-restrictions/schema.json"\n        }\n      }\n    }', ''',
    {
      "type": "object",
      "additionalProperties": false,
      "required": ["ReplaceContent"],
      "properties": {
        "ReplaceContent": {
          "$ref": "https://json.schemas.assets.semio-tech.com/s/wfc/wfc3d/1/any/mutation/replace-content/schema.json"
        }
      }
    }''')
json.loads(read(j))
g = M + '/🔗️.graphql'
after(g, 'type SetSlotRestrictions { layout: String! tileSets: String! slots: String! }\n', 'type Wfc3dContent { seed: Float! solver: Wfc3dSolver! slots: [Slot3d!]! edges: [SlotEdge!]! tiles: [Tile!]! rules: [GraphRule!]! }\ntype ReplaceContent { content: Wfc3dContent! }\n')
after(g, '  | SetSlotRestrictions', '\n  | ReplaceContent')
ts = M + '/🟦️.ts'
after(ts, 'export interface SetSlotRestrictions { layout: string; tileSets: string; slots: string; }\n', 'export interface Wfc3dContent { seed: number; solver: Wfc3dSolver; slots: Slot3d[]; edges: SlotEdge[]; tiles: Tile[]; rules: GraphRule[]; }\nexport interface ReplaceContent { content: Wfc3dContent; }\n')
after(ts, '  | { SetSlotRestrictions: SetSlotRestrictions }', '\n  | { ReplaceContent: ReplaceContent }')
after(ts, '  "set-slot-restrictions",\n', '  "replace-content",\n')
pr = M + '/🛰️.proto'
after(pr, '    SetSlotRestrictions set_slot_restrictions = 24;\n', '    ReplaceContent replace_content = 25;\n')
after(pr, 'message SetSlotRestrictions { string layout = 1; string tile_sets = 2; string slots = 3; }\n', 'message Wfc3dContent { uint64 seed = 1; semio.s.wfc.wfc3d.snapshot.Wfc3dSolver solver = 2; repeated semio.s.wfc.wfc3d.snapshot.Slot3d slots = 3; repeated semio.s.wfc.wfc3d.snapshot.SlotEdge edges = 4; repeated semio.s.wfc.wfc3d.snapshot.Tile tiles = 5; repeated semio.s.wfc.wfc3d.snapshot.GraphRule rules = 6; }\nmessage ReplaceContent { Wfc3dContent content = 1; }\n')

t = IO + '/📝️text/🧬️mutations/🦀️.rs'
after(t, 'use crate::schema::mutations::set_slot_restrictions::SetSlotRestrictions;\n', 'use crate::schema::mutations::replace_content::ReplaceContent;\n')
after(t, '    SetSlotRestrictions {\n        layout: String,\n        tile_sets: String,\n        slots: String,\n    },\n', '    ReplaceContent {\n        content: semio_framework_value::DslValue,\n    },\n')
after(t, 'slots: slots.clone() },\n', '        Wfc3dMutation::ReplaceContent(ReplaceContent { content }) => Wfc3dOperationDsl::ReplaceContent { content: semio_framework_value::ToValue::to_value(content) },\n')
after(t, 'Wfc3dOperationDsl::SetSlotRestrictions { layout, tile_sets, slots } => Wfc3dMutation::SetSlotRestrictions(SetSlotRestrictions { layout, tile_sets, slots }),\n', '''        Wfc3dOperationDsl::ReplaceContent { content } => Wfc3dMutation::ReplaceContent(ReplaceContent {
            content: semio_framework_value::FromValue::from_value(content).map_err(|error| semio_framework_diagnostic::TextError::new(error.kind, format!("invalid document content: {error}"), semio_framework_diagnostic::TextSpan::at(1, 1)))?,
        }),
''')
o = IO + '/💾️binary/🧬️mutations/🛬️original/🦀️.rs'
sub(o, 'set_slot_restrictions::SetSlotRestrictions, ', 'set_slot_restrictions::SetSlotRestrictions, replace_content::{ReplaceContent, Wfc3dContent}, ')
sub(o, 'MediaOrigin', 'ValueOrigin', 0)
body = read(o)
start = body.index('#[derive(RetireOwned)]\npub struct WireMedia')
middle = body.index('pub struct ValueOrigin;', start)
head_end = body.index('#[derive(DslRecord, DslOwnedReceiving, RetireOwned)]\npub struct WireTile', start)
media = body[start:head_end]
pieces = media[:media.index('pub struct ValueOrigin;')] + media[media.index('impl DslOwnedReceivingField for WireMedia'):]
content = pieces.replace('WireMedia', 'WireContent').replace('TileMedia3d', 'Wfc3dContent').replace('expected WFC 3D media', 'expected WFC 3D document content')
write(o, body[:head_end] + content + body[head_end:])
after(o, '    SetSlotRestrictions { layout: String, tile_sets: String, slots: String },\n', '    ReplaceContent { content: WireContent },\n')
after(o, 'WireOperation::SetSlotRestrictions { layout, tile_sets, slots } => Wfc3dMutation::SetSlotRestrictions(SetSlotRestrictions { layout, tile_sets, slots }),\n', '        WireOperation::ReplaceContent { content } => Wfc3dMutation::ReplaceContent(ReplaceContent { content: content.0.unwrap_or_default() }),\n')
p = IO + '/💾️binary/🧬️mutations/📡️.protocol.semio'
assert 'tag=24' not in read(p)
after(p, 'record set-slot-restrictions tag=23\nfield body bytes\n', 'record replace-content tag=24\nfield body bytes\n')
for name, quote in (('📖️.grammar.semio', '"'), ('🔤️.ebnf', '"'), ('🅰️.g4', "'")):
    after(IO + '/📝️text/🧬️mutations/' + name, quote + 'set-slot-restrictions' + quote, (' / ' if name.startswith('📖') else ' | ') + quote + 'replace-content' + quote)

# vectors
V = one('🧪️tests/🧫️fixtures/🧬️mutations')
src = glob.glob(V + '/🧱️set-slot-restrictions/⛔️*')[0]
rel = {os.path.relpath(a + '/' + f, src): read(a + '/' + f) for a, _, fs in os.walk(src) for f in fs}
value = lambda part: json.loads([v for k, v in rel.items() if part in k][0])
before = value('⬅️before')
empty = value('diff')
default_solver = {"heuristic": "weighted-entropy", "restart": {"kind": "never"}, "maxAttempts": 1}
content = {"seed": before['seed'] + 1, "solver": before.get('solver', default_solver),
    "slots": [dict(before['slots'][0], id='hall', restrictedTileIds=['room'])], "edges": [], "tiles": [t for t in before['tiles'] if t['id'] == 'room'], "rules": []}
content['slots'][0].pop('pinnedTileId', None)
after_doc = dict(before, seed=content['seed'], slots=content['slots'], edges=[], tiles=content['tiles'], rules=[])
diff = json.loads(compact(empty))
diff['seed'] = content['seed']
for field in ('slots', 'edges', 'tiles', 'rules'):
    diff[field]['removed'] = [{"id": row['id'], "index": at} for at, row in enumerate(before[field])]
    diff[field]['inserted'] = [{"index": at, "row": row} for at, row in enumerate(content[field])]
unsorted = dict(content, tiles=content['tiles'] * 2)
def vector(name, payload, outcome, changed, delta):
    for key, old_text in rel.items():
        v = {'ReplaceContent': {'content': payload}} if 'mutation' in key and 'snapshot' not in key else outcome if 'outcome' in key else delta if 'diff' in key else changed if '➡️' in key else before
        write(V + '/🔁️replace-content/' + name + '/' + key, compact(v) + ('\n' if old_text.endswith('\n') else ''))
vector('🔁️loads-another-document', content, {"status": "applied"}, after_doc, diff)
vector('⛔️refuses-a-repeated-tile', unsorted, {"status": "rejected", "messages": [{"level": "error", "code": "mutation.invariant"}]}, before, empty)
u = M + '/🧪️tests/🔬️unit/🦀️.rs'
after(u, '        ("🧱️set-slot-restrictions", "🧱️restricts-both-rooms", fixture_base(), rooms(&fixture_base())),\n', '        ("🔁️replace-content", "🔁️loads-another-document", fixture_base(), loaded(&fixture_base())),\n')
after(u, 'pack_slot_words(&words))\n}\n\n/// 🧱️', '') if False else None
after(u, '/// 🧱️ The packed restriction of both rooms', '') 
sub(u, '/// 🧱️ The packed restriction of both rooms', '''/// 🔁️ A one-slot document with the room tile replacing everything `base` holds.
fn loaded(base: &Wfc3dSnapshot) -> Wfc3dMutation {
    let mut content = crate::standards::v1::subsets::any::schema::mutations::replace_content::Wfc3dContent::of(base);
    content.seed += 1;
    content.slots.truncate(1);
    content.slots[0].id = "hall".into();
    content.slots[0].pinned_tile_id = None;
    content.slots[0].restricted_tile_ids = vec!["room".into()];
    content.tiles.retain(|tile| tile.id == "room");
    content.edges.clear();
    content.rules.clear();
    crate::mutations::replace_content(content)
}

/// 🧱️ The packed restriction of both rooms''')
sub(u, 'assert_eq!(Wfc3dMutation::kinds().len(), 24);', 'assert_eq!(Wfc3dMutation::kinds().len(), 25);')
sub(u, 'twenty-four', 'twenty-five', 0)
after(u, '        vector!("🧱️set-slot-restrictions/⛔️refuses-a-changed-layout"),\n', '        vector!("🔁️replace-content/🔁️loads-another-document"),\n        vector!("🔁️replace-content/⛔️refuses-a-repeated-tile"),\n')
f = one('🧪️tests/🧩️mutate-wfc3d-1/🥒️.feature')
after(f, '      | set-slot-restrictions | set-slot-restrictions | 🧱️set-slot-restrictions/🧱️restricts-both-rooms |\n', '      | replace-content | replace-content | 🔁️replace-content/🔁️loads-another-document |\n', 2)

py = one('🧪️tests/🧩️mutate-wfc3d-1/🐍️.py')
sub(py, 'def diff_create_tile(document, payload):', '''def content_of(document):
    """📦️ Everything a document holds besides its schema."""
    return {"seed": document["seed"], "solver": document.get("solver", DEFAULT_SOLVER), **{field: document[field] for field in COLLECTIONS}}


def content_broken(content):
    """🚧️ Whether replacement content breaks an invariant of the document."""
    for field in COLLECTIONS:
        ids = [row["id"] for row in content[field]]
        if any(left >= right for left, right in zip(ids, ids[1:])):
            return True
    tiles = {tile["id"] for tile in content["tiles"]}
    slots = {slot["id"] for slot in content["slots"]}
    for slot in content["slots"]:
        allowed = slot.get("restrictedTileIds", [])
        named = allowed + ([slot["pinnedTileId"]] if slot.get("pinnedTileId") is not None else [])
        if min(slot["width"], slot["height"], slot["depth"]) <= 0 or allowed != sorted(set(allowed)) or not set(named) <= tiles:
            return True
    return (
        any(tile["weight"] <= 0 for tile in content["tiles"])
        or any(edge["fromSlotId"] == edge["toSlotId"] or not {edge["fromSlotId"], edge["toSlotId"]} <= slots for edge in content["edges"])
        or any(not {rule["tileAId"], rule["tileBId"]} <= tiles for rule in content["rules"])
    )


def diff_replace_content(document, payload):
    """🔁️ Every held row is removed and every carried row is inserted."""
    content = payload["content"]
    if content_broken(content):
        return empty_diff(), [("error", "mutation.invariant")]
    held = content_of(document)
    if held == content:
        return empty_diff(), [("warning", "mutation.no-op")]
    delta = empty_diff()
    for field in ("seed", "solver"):
        if held[field] != content[field]:
            delta[field] = content[field]
    for field in COLLECTIONS:
        delta[field] = rows(removed=[row["id"] for row in document[field]], added=content[field])
    return delta, []


def diff_create_tile(document, payload):''')
after(py, '    "SetSlotRestrictions": diff_set_slot_restrictions,\n', '    "ReplaceContent": diff_replace_content,\n')
sub(py, '    if variant == "SetSlotRestrictions":\n', '    if variant == "ReplaceContent":\n        return [] if content_of(document) == payload["content"] else [{"ReplaceContent": {"content": content_of(document)}}]\n    if variant == "SetSlotRestrictions":\n')

orc = one('🔮️oracles/🔣️.json')
after(orc, '''            {"id": "refuses-a-changed-layout", "directoryName": "⛔️refuses-a-changed-layout"}
          ]
        }''', ''',
        {
          "mutationId": "replace-content",
          "sourceMutationDirectoryName": "🔁️replace-content",
          "mutationDirectoryName": "🔁️replace-content",
          "scenarios": [
            {"id": "loads-another-document", "directoryName": "🔁️loads-another-document"},
            {"id": "refuses-a-repeated-tile", "directoryName": "⛔️refuses-a-repeated-tile"}
          ]
        }''', 2) if read(orc).count('"refuses-a-changed-layout"') == 2 and False else None
body = read(orc)
at = body.index('"mutationId": "set-slot-restrictions"')
end = body.index(']\n        }', at) + len(']\n        }')
write(orc, body[:end] + ''',
        {
          "mutationId": "replace-content",
          "sourceMutationDirectoryName": "🔁️replace-content",
          "mutationDirectoryName": "🔁️replace-content",
          "scenarios": [
            {"id": "loads-another-document", "directoryName": "🔁️loads-another-document"},
            {"id": "refuses-a-repeated-tile", "directoryName": "⛔️refuses-a-repeated-tile"}
          ]
        }''' + body[end:])
body = read(orc)
start = body.index('        {\n          "id": "set-slot-restrictions",')
end = body.index('\n      ]\n    }\n  ],\n  "oracleHostPackages"', start)
block = body[start:end].replace('set-slot-restrictions', 'replace-content').replace('SetSlotRestrictions', 'ReplaceContent')
write(orc, body[:end] + ',\n' + block + body[end:])
text = read(orc)
text, n = re.subn(r'(\n\s*)"set-slot-restrictions"(\n\s*\])', lambda m: m.group(1) + '"set-slot-restrictions",' + m.group(1) + '"replace-content"' + m.group(2), text)
assert n == 1, n
write(orc, text); json.loads(text)
sub(one('🧪️tests/🧫️fixtures/🧩️mount-contract/🔣️.json'), '"set-slot-restrictions"', '"set-slot-restrictions", "replace-content"')

# the editor loads an example through the one operation
ex = E + '/🧰️examples-and-graph-edit/🦀️.rs'
body = read(ex)
at = body.index('pub fn replace_document_mutations(')
start = body.rindex('\n\n', 0, at) + 2
end = body.index('\n}\n', at) + 3
write(ex, body[:start] + '''/// 🧰️ Loading `next` over `current` is one operation, so one undo step for any document; nothing when `current` already holds it.
pub fn replace_document_mutations(current: &Wfc3dSnapshot, next: &Wfc3dSnapshot) -> Vec<Wfc3dMutation> {
    let content = crate::standards::v1::subsets::any::schema::mutations::replace_content::Wfc3dContent::of(next);
    if content.is_held_by(current) {
        return Vec::new();
    }
    vec![crate::mutations::replace_content(content)]
}
''' + body[end:])

# the packed form from two slot changes on
sub(model + '/🦀️.rs', 'pub const WFC_3D_SLOT_EDIT_LEAVES: usize = 16;', 'pub const WFC_3D_SLOT_EDIT_LEAVES: usize = 1;')
sub(py, 'if len(pinned) + len(restricted) <= 16:', 'if len(pinned) + len(restricted) <= 1:')
law = E + '/🧺️batch-commands/🧪️tests/🧫️fixtures/🪜️slot-edit.json'
cases = [(1, 1, 1, 1), (1, 2, 2, 1), (2, 1, 1, 1), (17, 1, 1, 1), (65536, 2, 2, 32)]
write(law, json.dumps({"budget": 4096, "leaves": 1, "cases": [dict(zip(("slots", "changesPerSlot", "mutations", "steps"), c)) for c in cases]}, indent=2) + '\n')
tsl = E + '/🧺️batch-commands/🧪️tests/🪜️slot-edit/🟦️.ts'
sub(tsl, 'writes single-slot operations for a few changes and one packed operation per field beyond', 'writes a single-slot operation for one change and one packed operation per field beyond')
batch = E + '/🧺️batch-commands/🧪️tests/🧫️fixtures/🧺️batch.json'
for old, new in (('["c", ["c"]]], "mutations": 3 },\n    { "command": "pin", "slots": ["s1"]', '["c", ["c"]]], "mutations": 2 },\n    { "command": "pin", "slots": ["s1"]'),):
    sub(batch, old, new)
lines = read(batch).split('\n')
counts = iter([2, 0, 2, 1, 2, 1, 1])
out = [re.sub(r'"mutations": \d+', lambda m: '"mutations": %d' % next(counts), line) if '"mutations"' in line else line for line in lines]
assert next(counts, None) is None
write(batch, '\n'.join(out))
tsb = E + '/🧺️batch-commands/🧪️tests/🧩️batch/🟦️.ts'
sub(tsb, '  let mutations = 0;\n', '  const changed = { pin: 0, restriction: 0 };\n')
sub(tsb, '      mutations += Number(pin !== slot.pin) + Number(restriction.join() !== slot.restriction.join());\n', '      changed.pin += Number(pin !== slot.pin);\n      changed.restriction += Number(restriction.join() !== slot.restriction.join());\n')
sub(tsb, '  return { slots, mutations: command === "keep" ? Math.min(mutations, 1) : mutations };\n', '''  const total = changed.pin + changed.restriction;
  const packed = Math.min(changed.pin, 1) + Math.min(changed.restriction, 1);
  return { slots, mutations: command !== "keep" && total <= 1 ? total : packed };
''')

write(leaf + '/🧪️tests/🔁️content/🦀️.rs', '''use crate::mutations::{replace_content, Wfc3dMutation};
use crate::schema::snapshot::{Slot3d, Wfc3dSnapshot};
use crate::standards::v1::subsets::any::schema::mutations::replace_content::Wfc3dContent;
use protocol::{ColdMutation, OpBinary};

#[test]
fn replacing_the_largest_document_is_one_small_operation_with_one_exact_undo() {
    let next = crate::examples::tower_stack::snapshot();
    let mut base: Wfc3dSnapshot = crate::examples::two_room_corridor::snapshot();
    let slot = base.slots[0].clone();
    base.slots = (0..65536).map(|index| Slot3d { id: format!("slot-{index:05}"), ..slot.clone() }).collect();
    base.edges.clear();
    let operation: Wfc3dMutation = replace_content(Wfc3dContent::of(&next));
    assert!(operation.encode_op().expect("encodes").len() <= 258_048);
    let inverse = <Wfc3dMutation as ColdMutation<Wfc3dSnapshot>>::inverse(&operation, &base).expect("inverse");
    assert_eq!(inverse.len(), 1);
    let replaced = vcs::apply_mutation(&base, &operation).expect("applies").0;
    assert!(Wfc3dContent::of(&next).is_held_by(&replaced));
    assert_eq!(vcs::apply_mutation(&replaced, &inverse[0]).expect("undoes").0, base);
}
''')
after(mirror, '                            #[path = "../../../🔁️replace-content/↩️inverse/🦀️.rs"]\n                            pub mod inverse;\n', '                            #[cfg(test)]\n                            #[path = "../../../🔁️replace-content/🧪️tests/🔁️content/🦀️.rs"]\n                            pub mod tests_replaces_the_content;\n')
