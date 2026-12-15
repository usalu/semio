#!/usr/bin/env python3
"""Generates the three wfc2d update-mutation leaves (change-tile-label, change-rule, change-edge-relation) and their fixture quintets."""
import json, pathlib, copy
V = "️"
ROOT = pathlib.Path("/Users/ueli/Documents/semio/✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any")
MUT = ROOT / "🧬️schema/🧬️mutations"
FIX = ROOT / "🧪️tests/🧫️fixtures/🧬️mutations"
OWNER = "✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations"
BASE = json.loads((FIX / f"⚖{V}change-tile-weight/⚖{V}raises/📸{V}snapshot/⬅{V}before/🔣{V}.json").read_text())

def w(path, text):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")

def j(v):
    return json.dumps(v, ensure_ascii=False, indent=2) + "\n"

HEAD = "use crate::diff::Wfc2dDiff;\nuse crate::schema::snapshot::Wfc2dSnapshot;\nuse protocol::{MutationKind, SemanticDescriptor};\nuse semio_framework_value_derive::{FromValue, ToValue};\n"
DERIVE = "#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]\n#[canonical_json(owner = semio_framework_pack_json)]\n#[mutation_leaf(contract = ::protocol)]\n#[value(rename_all = \"camelCase\")]\n"

def ui(widget, role, en, de, group, order, extra=None, desc=None):
    d = {"widget": widget, "role": role, "label": {"en": en, "de": de}}
    if extra: d.update(extra)
    if desc: d["description"] = {"en": desc[0], "de": desc[1]}
    d["group"] = group
    d["order"] = order
    return d

def ref(kind, en, de):
    return ui("reference", "target", en, de, "target", 10, {"ref": {"kind": kind}})

LEAVES = {
 "change-tile-label": dict(
    emoji="📛", variant="ChangeTileLabel", display="Change Tile Label", entity="tile-label", record="ChangedTileLabel", fn="change_tile_label",
    doc="📛 Renames one tile's display label — the id, weight, media, rules and pins stay untouched; an absent label clears it.",
    struct="pub struct ChangeTileLabel {\n    pub tile_id: String,\n    #[value(default, skip_serializing_if = \"Option::is_none\")]\n    pub label: Option<String>,\n}",
    sig="tile_id: String, label: Option<String>", args="tile_id, label", fields="tile_id, label",
    label_rs='''match &self.label {
            Some(label) => semio_ui_locale::LocalizedLabel::native(&format!("Rename tile \\"{}\\" to \\"{label}\\"", self.tile_id), &format!("Kachel \\"{}\\" in \\"{label}\\" umbenennen", self.tile_id)),
            None => semio_ui_locale::LocalizedLabel::native(&format!("Clear the label of tile \\"{}\\"", self.tile_id), &format!("Bezeichnung der Kachel \\"{}\\" entfernen", self.tile_id)),
        }''',
    target="self.tile_id",
    diff_use="Wfc2dDiff, Wfc2dOptionalText, Wfc2dTilePatch, Wfc2dTilesDelta, Wfc2dTilesModification",
    diff_body='''    let Some(tile) = base.tiles.iter().find(|tile| tile.id == payload.tile_id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Tile \\"{}\\" does not exist.", payload.tile_id), [payload.tile_id.clone()]);
    };
    if payload.label.as_deref().is_some_and(|label| label.trim().is_empty()) {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Tile \\"{}\\" may not carry a blank label; omit it to clear.", payload.tile_id), [payload.tile_id.clone()]);
    }
    if tile.label == payload.label {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Tile \\"{}\\" already carries this label.", payload.tile_id));
    }
    protocol::MutationOutcome::new(Wfc2dDiff { tiles: Wfc2dTilesDelta { modified: vec![Wfc2dTilesModification { id: payload.tile_id.clone(), patch: Wfc2dTilePatch { label: Some(Wfc2dOptionalText { value: payload.label.clone() }), ..Default::default() } }], ..Default::default() }, ..Default::default() })''',
    inv_find="base.tiles.iter().find(|tile| tile.id == payload.tile_id)", inv_args="payload.tile_id.clone(), tile.label.clone()",
    schema_req=["tileId"],
    schema_props={
      "tileId": {"type": "string", "x-semio-ui": ref("tile", "Tile", "Kachel")},
      "label": {"type": "string", "minLength": 1, "x-semio-ui": ui("text", "value", "Label", "Bezeichnung", "identity", 20, desc=("Display name of the tile; leave empty to clear it.", "Anzeigename der Kachel; leer lassen, um sie zu entfernen."))},
    },
    scenario=f"📛{V}relabels", scenario_id="relabels-the-roof-tile",
    mutation={"ChangeTileLabel": {"tileId": "tile-roof", "label": "Roof"}},
 ),
 "change-rule": dict(
    emoji="🔀", variant="ChangeRule", display="Change Rule", entity="rule", record="ChangedRule", fn="change_rule",
    doc="🔀 Edits one existing adjacency rule — its tile pair, relation class and allowed bit; its id stays.",
    struct="pub struct ChangeRule {\n    pub id: String,\n    pub tile_a_id: String,\n    pub tile_b_id: String,\n    #[value(default, skip_serializing_if = \"Option::is_none\")]\n    pub relation: Option<String>,\n    pub allowed: bool,\n}",
    sig="id: String, tile_a_id: String, tile_b_id: String, relation: Option<String>, allowed: bool", args="id, tile_a_id, tile_b_id, relation, allowed", fields="id, tile_a_id, tile_b_id, relation, allowed",
    label_rs='''let (verb_en, verb_de) = if self.allowed { ("allow", "erlauben") } else { ("forbid", "verbieten") };
        semio_ui_locale::LocalizedLabel::native(&format!("Rule \\"{}\\": {verb_en} \\"{}\\" next to \\"{}\\"", self.id, self.tile_a_id, self.tile_b_id), &format!("Regel \\"{}\\": \\"{}\\" neben \\"{}\\" {verb_de}", self.id, self.tile_a_id, self.tile_b_id))''',
    target="self.id",
    diff_use="Wfc2dDiff, Wfc2dOptionalText, Wfc2dRulePatch, Wfc2dRulesDelta, Wfc2dRulesModification",
    diff_body='''    let Some(rule) = base.rules.iter().find(|rule| rule.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Rule \\"{}\\" does not exist.", payload.id), [payload.id.clone()]);
    };
    for tile_id in [&payload.tile_a_id, &payload.tile_b_id] {
        if !base.tiles.iter().any(|tile| &tile.id == tile_id) {
            return protocol::MutationOutcome::fatal("mutation.invariant", format!("Rule \\"{}\\" references unknown tile \\"{tile_id}\\".", payload.id), [tile_id.clone()]);
        }
    }
    if payload.relation.as_deref().is_some_and(|relation| relation.trim().is_empty()) {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Rule \\"{}\\" may not carry a blank relation; omit it to clear.", payload.id), [payload.id.clone()]);
    }
    if rule.tile_a_id == payload.tile_a_id && rule.tile_b_id == payload.tile_b_id && rule.relation == payload.relation && rule.allowed == payload.allowed {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Rule \\"{}\\" already has these fields.", payload.id));
    }
    let patch = Wfc2dRulePatch {
        tile_a_id: (rule.tile_a_id != payload.tile_a_id).then(|| payload.tile_a_id.clone()),
        tile_b_id: (rule.tile_b_id != payload.tile_b_id).then(|| payload.tile_b_id.clone()),
        allowed: (rule.allowed != payload.allowed).then_some(payload.allowed),
        relation: (rule.relation != payload.relation).then(|| Wfc2dOptionalText { value: payload.relation.clone() }),
    };
    protocol::MutationOutcome::new(Wfc2dDiff { rules: Wfc2dRulesDelta { modified: vec![Wfc2dRulesModification { id: payload.id.clone(), patch }], ..Default::default() }, ..Default::default() })''',
    inv_find="base.rules.iter().find(|rule| rule.id == payload.id)", inv_args="payload.id.clone(), rule.tile_a_id.clone(), rule.tile_b_id.clone(), rule.relation.clone(), rule.allowed",
    schema_req=["id", "tileAId", "tileBId", "allowed"],
    schema_props={
      "id": {"type": "string", "x-semio-ui": ref("rule", "Rule", "Regel")},
      "tileAId": {"type": "string", "x-semio-ui": ui("reference", "value", "First tile", "Erste Kachel", "rule", 20, {"ref": {"kind": "tile"}})},
      "tileBId": {"type": "string", "x-semio-ui": ui("reference", "value", "Second tile", "Zweite Kachel", "rule", 30, {"ref": {"kind": "tile"}})},
      "relation": {"type": "string", "minLength": 1, "x-semio-ui": ui("text", "value", "Relation", "Beziehung", "rule", 40, desc=("Relation class the rule applies to; leave empty for every relation.", "Beziehungsklasse, auf die die Regel gilt; leer lassen für jede Beziehung."))},
      "allowed": {"type": "boolean", "x-semio-ui": ui("toggle", "value", "Allowed", "Erlaubt", "rule", 50, desc=("Whether the pair may be neighbours; off forbids it.", "Ob das Paar benachbart sein darf; aus verbietet es."))},
    },
    scenario=f"🔀{V}forbids", scenario_id="forbids-roof-over-wall",
    mutation={"ChangeRule": {"id": "rule-roof-wall", "tileAId": "tile-roof", "tileBId": "tile-wall", "relation": "above", "allowed": False}},
 ),
 "change-edge-relation": dict(
    emoji="🧷", variant="ChangeEdgeRelation", display="Change Edge Relation", entity="edge-relation", record="ChangedEdgeRelation", fn="change_edge_relation",
    doc="🧷 Reclassifies one adjacency edge — its endpoints stay, only the relation class changes.",
    struct="pub struct ChangeEdgeRelation {\n    pub id: String,\n    pub relation: String,\n}",
    sig="id: String, relation: String", args="id, relation", fields="id, relation",
    label_rs='''semio_ui_locale::LocalizedLabel::native(&format!("Set relation of edge \\"{}\\" to \\"{}\\"", self.id, self.relation), &format!("Beziehung der Kante \\"{}\\" auf \\"{}\\" setzen", self.id, self.relation))''',
    target="self.id",
    diff_use="Wfc2dDiff, Wfc2dEdgePatch, Wfc2dEdgesDelta, Wfc2dEdgesModification",
    diff_body='''    let Some(edge) = base.edges.iter().find(|edge| edge.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Edge \\"{}\\" does not exist.", payload.id), [payload.id.clone()]);
    };
    if payload.relation.trim().is_empty() {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Edge \\"{}\\" needs a non-blank relation.", payload.id), [payload.id.clone()]);
    }
    if edge.relation == payload.relation {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Edge \\"{}\\" already has that relation.", payload.id));
    }
    protocol::MutationOutcome::new(Wfc2dDiff { edges: Wfc2dEdgesDelta { modified: vec![Wfc2dEdgesModification { id: payload.id.clone(), patch: Wfc2dEdgePatch { relation: Some(payload.relation.clone()), ..Default::default() } }], ..Default::default() }, ..Default::default() })''',
    inv_find="base.edges.iter().find(|edge| edge.id == payload.id)", inv_args="payload.id.clone(), edge.relation.clone()",
    schema_req=["id", "relation"],
    schema_props={
      "id": {"type": "string", "x-semio-ui": ref("edge", "Edge", "Kante")},
      "relation": {"type": "string", "minLength": 1, "x-semio-ui": ui("text", "value", "Relation", "Beziehung", "edge", 20, desc=("Relation class of the adjacency edge.", "Beziehungsklasse der Nachbarschaftskante."))},
    },
    scenario=f"🧷{V}reclassifies", scenario_id="reclassifies-edge-ab",
    mutation={"ChangeEdgeRelation": {"id": "edge-ab", "relation": "above"}},
 ),
}

def snake(kind): return kind.replace("-", "_")

for kind, L in LEAVES.items():
    d = MUT / f"{L['emoji']}{V}{kind}"
    mod = snake(kind)
    path = f"crate::standards::v1::subsets::any::schema::mutations::{mod}"
    w(d / "🔣️.json".replace("️", V), j({"schemaVersion": 1, "owner": f"{OWNER}/{L['emoji']}{V}{kind}", "semanticKind": kind, "displayName": L["display"], "emoji": L["emoji"], "aggregateVariant": L["variant"], "payloadSchema": f"🧬{V}schema/🔣{V}.json", "textOpcode": kind, "binaryTag": None, "invertibility": "explicit-mutation", "diffParticipation": "detect", "outcomeClasses": ["applied", "no-op", "rejected"], "composition": "atomic", "requiredLanguageSurfaces": ["rust", "json-schema", "text", "binary"]}))
    sch = {"$schema": "http://json-schema.org/draft-07/schema#", "$id": f"https://json.schemas.assets.semio-tech.com/s/wfc/wfc2d/1/any/mutation/{kind}/schema.json", "title": L["variant"], "type": "object", "additionalProperties": False, "required": L["schema_req"], "properties": L["schema_props"]}
    w(d / f"🧬{V}schema/🔣{V}.json", j(sch))
    w(d / f"🦀{V}.rs", f'''//! {L["doc"]}

{HEAD}
//#region 🔖️{L["variant"]}
{DERIVE}{L["struct"]}

/// 🏗️ Builder — wraps the payload in its dispatch variant.
pub fn {L["fn"]}<Op>({L["sig"]}) -> Op
where
    Op: From<{path}::{L["variant"]}>,
{{
    Op::from({L["variant"]} {{ {L["fields"]} }})
}}

impl<Op> MutationKind<Wfc2dSnapshot, Op> for {L["variant"]}
where
    Op: protocol::Mutation<Wfc2dSnapshot, Diff = Wfc2dDiff> + From<{L["variant"]}>,
{{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor {{ verb: "change", entity: "{L["entity"]}", kind: "{kind}", record: "{L["record"]}" }};

    fn label(&self) -> semio_ui_locale::LocalizedLabel {{
        {L["label_rs"]}
    }}
    fn target(&self) -> Vec<String> {{
        vec![{L["target"]}.clone()]
    }}
}}

impl<Op> protocol::ColdMutationKind<Wfc2dSnapshot, Op> for {L["variant"]}
where
    Op: protocol::ColdMutation<Wfc2dSnapshot, ReferenceDiff = Wfc2dDiff> + From<{L["variant"]}>,
{{
    fn diff(&self, base: &Wfc2dSnapshot) -> protocol::MutationOutcome<Wfc2dDiff> {{
        super::diff::diff(self, base)
    }}
    fn inverse(&self, base: &Wfc2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {{
        super::inverse::inverse(self, base)
    }}
}}
//#endregion 🔖️{L["variant"]}
'''.replace("🔖️", "🔖️"))
    w(d / f"🔺{V}diff/🦀{V}.rs", f'''//! 🔺️ Sparse diff builder for `{L["variant"]}` — an in-place patch at the row's EXISTING index.

use crate::diff::{{{L["diff_use"]}}};
use crate::schema::snapshot::Wfc2dSnapshot;

pub fn diff(payload: &super::{L["variant"]}, base: &Wfc2dSnapshot) -> protocol::MutationOutcome<Wfc2dDiff> {{
{L["diff_body"]}
}}
''')
    w(d / f"↩{V}inverse/🦀{V}.rs", f'''//! ↩️ Inverse for `{L["variant"]}` — restores the base fields (empty when the target is gone).

use crate::schema::snapshot::Wfc2dSnapshot;
use {path}::{L["fn"]};

pub fn inverse<Op>(payload: &super::{L["variant"]}, base: &Wfc2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<{path}::{L["variant"]}>,
{{
    Ok(match {L["inv_find"]} {{
        Some({ "tile" if "tile" in L["inv_find"] else "rule" if "rule" in L["inv_find"] else "edge"}) => vec![{L["fn"]}({L["inv_args"]})],
        None => Vec::new(),
    }})
}}
''')
    # fixtures
    before = copy.deepcopy(BASE)
    after = copy.deepcopy(BASE)
    sc = L["scenario"]
    fx = FIX / f"{L['emoji']}{V}{kind}" / sc
    if kind == "change-tile-label":
        after["tiles"][0]["label"] = "Roof"
        diff = {"tiles": ("modified", [{"id": "tile-roof", "patch": {"weight": None, "media": None, "label": {"value": "Roof"}}}])}
    elif kind == "change-rule":
        r = after["rules"][0]; r["relation"] = "above"; r["allowed"] = False
        diff = {"rules": ("modified", [{"id": "rule-roof-wall", "patch": {"tileAId": None, "tileBId": None, "allowed": False, "relation": {"value": "above"}}}])}
    else:
        after["edges"][0]["relation"] = "above"
        diff = {"edges": ("modified", [{"id": "edge-ab", "patch": {"fromSlotId": None, "toSlotId": None, "relation": "above"}}])}
    lanes = {m: {"removed": [], "inserted": [], "moved": [], "modified": []} for m in ("slots", "edges", "tiles", "rules")}
    for lane, (key, rows) in diff.items(): lanes[lane][key] = rows
    full = {"schema": None, "seed": None, **lanes}
    w(fx / f"📸{V}snapshot/⬅{V}before/🔣{V}.json", j(before))
    w(fx / f"📸{V}snapshot/➡{V}after/🔣{V}.json", j(after))
    w(fx / f"🦠{V}mutation/🔣{V}.json", j(L["mutation"]))
    w(fx / f"🔺{V}diff/🔣{V}.json", j(full))
    w(fx / f"🎯{V}outcome/🔣{V}.json", j({"status": "applied"}))
    # mounted test: clone the weight test with substitutions
    tpl = (MUT / f"⚖{V}change-tile-weight/🧪{V}tests/⚖{V}raises/🦀{V}.rs").read_text()
    t = tpl.replace(f"⚖{V}change-tile-weight/⚖{V}raises", f"{L['emoji']}{V}{kind}/{sc}").replace("change-tile-weight", kind).replace(f"⚖{V}raises", sc).replace("⚖", L["emoji"])
    w(d / f"🧪{V}tests/{sc}/🦀{V}.rs", t)
print("ok")
