#!/usr/bin/env python3
"""↕️ Applies the overlay layer order feature: anchored edits, leaves, vectors and oracle records, all validated before anything is written."""
import copy, hashlib, json, pathlib, re

ROOT = pathlib.Path(__file__).resolve().parents[8]
ARTIFACT = ROOT / "✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap"
SUBSET_PATH = "✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any"
SUBSET = ROOT / SUBSET_PATH
EDITOR = SUBSET / "✏️editor"
VIEWER = SUBSET / "👁️viewer"
ECONF_PATH = "✏️editor/🎭️modes/✏️edit/🪟️windows/🗺️map/🎚️config"
VCONF_PATH = "👁️viewer/🎭️modes/👁️view/🪟️windows/🗺️map/🎚️config"
ECONF = SUBSET / ECONF_PATH
VCONF = SUBSET / VCONF_PATH
EMAP = EDITOR / "🎭️modes/✏️edit/🪟️windows/🗺️map"
VMAP = VIEWER / "🎭️modes/👁️view/🪟️windows/🗺️map"
POLICY = ARTIFACT / "🗺️tiles/🌍️gis-policy"
FOLDER = "↕️set-layer-order"
pending = {}


def read(path):
    return pending[path] if path in pending else path.read_text(encoding="utf-8")


def sub(path, old, new, count=1):
    text = read(path)
    found = text.count(old)
    if found != count:
        raise SystemExit(f"{path}: expected {count} of {old!r}, found {found}")
    pending[path] = text.replace(old, new)


def add(path, value):
    pending[path] = value if isinstance(value, str) else json.dumps(value, indent=2, ensure_ascii=False) + "\n"


# policy
P = POLICY / "🦀️.rs"
sub(P, """/// 📨️ The scene map descriptor: the document's overlays plus the GIS policy under `policy`, which every tiled-map host installs on sync.
pub fn gis_map_scene_descriptor_json(document: &GisMapSnapshot) -> String {
    static POLICY: OnceLock<String> = OnceLock::new();
    let policy = POLICY.get_or_init(|| map_policy_descriptor_json(gis_map_policy()));
    format!("{{\\"overlays\\":{},\\"policy\\":{policy}}}", semio_framework_pack_json::to_json_string(&gis_map_overlays_value(document)))
}""", """/// ↕️ Every overlay layer id bottom to top: the known ids of `order` first, then the rest in the policy's declared order.
pub fn gis_map_layer_order(order: &[String]) -> Vec<String> {
    let declared: Vec<&str> = gis_map_policy().descriptor().overlays.iter().map(|layer| layer.id.as_str()).collect();
    let mut result: Vec<String> = Vec::with_capacity(declared.len());
    for id in order.iter().map(String::as_str).filter(|id| declared.contains(id)).chain(declared.iter().copied()) {
        if !result.iter().any(|known| known == id) {
            result.push(id.to_owned());
        }
    }
    result
}

/// 🔀️ The stored order after moving `layer_id` one `"up"` (towards the top) or `"down"` past the nearest layer `shown` admits;
/// the declared order is stored as empty. `None` when nothing moves.
pub fn gis_map_moved_layer_order(order: &[String], layer_id: &str, direction: &str, shown: impl Fn(&str) -> bool) -> Option<Vec<String>> {
    let mut next = gis_map_layer_order(order);
    let from = next.iter().position(|id| id == layer_id)?;
    let to = match direction {
        "up" => (from + 1..next.len()).find(|index| shown(&next[*index]))?,
        "down" => (0..from).rev().find(|index| shown(&next[*index]))?,
        _ => return None,
    };
    let moved = next.remove(from);
    next.insert(to, moved);
    Some(if next == gis_map_layer_order(&[]) { Vec::new() } else { next })
}

/// 📨️ The scene map descriptor: the document's overlays plus the GIS policy under `policy`, which every tiled-map host installs on sync.
/// The policy lists the overlay layers in `order` ([`gis_map_layer_order`]), and `reorderLayers` offers the host's legend the `moveLayer` command.
pub fn gis_map_scene_descriptor_json(document: &GisMapSnapshot, order: &[String]) -> String {
    static POLICY: OnceLock<String> = OnceLock::new();
    let declared = POLICY.get_or_init(|| map_policy_descriptor_json(gis_map_policy()));
    let ordered = (!order.is_empty()).then(|| {
        let order = gis_map_layer_order(order);
        let mut descriptor = gis_map_policy_descriptor();
        descriptor.overlays.sort_by_key(|layer| order.iter().position(|id| *id == layer.id));
        map_policy_descriptor_json(&DescribedMapPolicy::new(descriptor))
    });
    let policy = ordered.as_deref().unwrap_or(declared);
    format!("{{\\"overlays\\":{},\\"policy\\":{policy},\\"reorderLayers\\":true}}", semio_framework_pack_json::to_json_string(&gis_map_overlays_value(document)))
}""")
sub(P, """pub fn gis_map_editing_descriptor_json(document: &GisMapSnapshot, tool: &str) -> String {
    let mut descriptor = gis_map_scene_descriptor_json(document);""", """pub fn gis_map_editing_descriptor_json(document: &GisMapSnapshot, tool: &str, order: &[String]) -> String {
    let mut descriptor = gis_map_scene_descriptor_json(document, order);""")
PT = POLICY / "🧪️tests/🔬️unit/🦀️.rs"
sub(PT, "gis_map_scene_descriptor_json(&GisMapSnapshot::default())", "gis_map_scene_descriptor_json(&GisMapSnapshot::default(), &[])")
sub(PT, "gis_map_editing_descriptor_json(&document, tool)", "gis_map_editing_descriptor_json(&document, tool, &[])")
pending[PT] = read(PT) + """
/// ↕️ Moving a layer follows the neutral fixture, and the descriptor's policy lists the layers in the stored order.
#[test]
fn layer_order_follows_the_neutral_fixture() {
    use crate::tile_coordinates::gis_policy::{gis_map_layer_order, gis_map_moved_layer_order};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/↕️layer-order/🔣️.json")).expect("fixture");
    let strings = |value: &serde_json::Value| serde_json::from_value::<Vec<String>>(value.clone()).expect("strings");
    assert_eq!(gis_map_layer_order(&[]), strings(&fixture["declared"]));
    for case in fixture["cases"].as_array().expect("cases") {
        let hidden = strings(&case["hidden"]);
        let moved = gis_map_moved_layer_order(&strings(&case["order"]), case["layerId"].as_str().expect("layerId"), case["direction"].as_str().expect("direction"), |id| !hidden.iter().any(|other| other == id));
        assert_eq!(moved, serde_json::from_value::<Option<Vec<String>>>(case["stored"].clone()).expect("stored"), "{case}");
        let order = moved.unwrap_or_else(|| strings(&case["order"]));
        let descriptor: serde_json::Value = serde_json::from_str(&gis_map_scene_descriptor_json(&GisMapSnapshot::default(), &order)).expect("third-party JSON");
        let listed: Vec<&str> = descriptor["policy"]["overlays"].as_array().expect("overlays").iter().filter_map(|layer| layer["id"].as_str()).collect();
        assert_eq!(listed, gis_map_layer_order(&order), "{case}");
    }
}
"""
R, O, N = "regions", "routes", "positions"
add(POLICY / "🧪️tests/🧫️fixtures/↕️layer-order/🔣️.json", {"declared": [R, O, N], "cases": [
    {"order": [], "layerId": R, "direction": "up", "hidden": [], "stored": [O, R, N]},
    {"order": [], "layerId": N, "direction": "down", "hidden": [], "stored": [R, N, O]},
    {"order": [], "layerId": N, "direction": "down", "hidden": [O], "stored": [N, R, O]},
    {"order": [O, R, N], "layerId": R, "direction": "down", "hidden": [], "stored": []},
    {"order": [], "layerId": N, "direction": "up", "hidden": [], "stored": None},
    {"order": [], "layerId": R, "direction": "down", "hidden": [], "stored": None},
    {"order": [], "layerId": R, "direction": "up", "hidden": [O, N], "stored": None},
    {"order": [N], "layerId": R, "direction": "down", "hidden": [], "stored": []},
    {"order": [], "layerId": "water", "direction": "up", "hidden": [], "stored": None},
    {"order": [], "layerId": R, "direction": "left", "hidden": [], "stored": None},
]})
add(POLICY / "🧪️tests/↕️layer-order/🟦️.ts", """/** ↕️ The neutral layer order vectors, re-derived with lodash. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { findLast, isEqual, uniq, without, intersection } from "lodash";

type Case = { order: string[]; layerId: string; direction: string; hidden: string[]; stored: string[] | null };

const here = fileURLToPath(new URL(".", import.meta.url));
const fixture = JSON.parse(readFileSync(`${here}/../🧫️fixtures/↕️layer-order/🔣️.json`, "utf8")) as { declared: string[]; cases: Case[] };

const moved = ({ order, layerId, direction, hidden }: Case): string[] | null => {
  const full = uniq([...intersection(order, fixture.declared), ...fixture.declared]);
  const from = full.indexOf(layerId);
  if (from < 0 || (direction !== "up" && direction !== "down")) return null;
  const shown = (id: string) => !hidden.includes(id);
  const target = direction === "up" ? full.slice(from + 1).find(shown) : findLast(full.slice(0, from), shown);
  if (target === undefined) return null;
  const rest = without(full, layerId);
  rest.splice(full.indexOf(target), 0, layerId);
  return isEqual(rest, fixture.declared) ? [] : rest;
};

export function testGisMapLayerOrderOracle(): void {
  for (const row of fixture.cases) assert.deepEqual(moved(row), row.stored, JSON.stringify(row));
}

testGisMapLayerOrderOracle();
""")

# editor config
C = ECONF / "🦀️.rs"
sub(C, """    #[dsl(block)]
    pub layer_stroke_scale: LayerMap<f64>,
}""", """    #[dsl(block)]
    pub layer_stroke_scale: LayerMap<f64>,
    /// ↕️ Overlay layer ids bottom to top; empty keeps the map policy's declared order.
    pub layer_order: Vec<String>,
}""")
sub(C, """            layer_stroke_scale: LayerMap::new(),
        }""", """            layer_stroke_scale: LayerMap::new(),
            layer_order: Vec::new(),
        }""")
D = ECONF / "🧬️schema/🔺️diff/🦀️.rs"
sub(D, """    pub layer_stroke_scale: BTreeMap<String, Option<f64>>,
}""", """    pub layer_stroke_scale: BTreeMap<String, Option<f64>>,
    pub layer_order: Option<Vec<String>>,
}""")
sub(D, """        if let Some(value) = &self.lod_mode {
            next.lod_mode = value.clone();
        }
""", """        if let Some(value) = &self.lod_mode {
            next.lod_mode = value.clone();
        }
        if let Some(value) = &self.layer_order {
            next.layer_order = value.clone();
        }
""")
sub(D, """            self.lod_mode = later.lod_mode.clone();
        }
""", """            self.lod_mode = later.lod_mode.clone();
        }
        if later.layer_order.is_some() {
            self.layer_order = later.layer_order.clone();
        }
""")
sub(D, "layer_stroke_scale: folded.layer_stroke_scale.keys().map(|id| (id.clone(), base.layer_stroke_scale.get(id).copied())).collect(),\n", "layer_stroke_scale: folded.layer_stroke_scale.keys().map(|id| (id.clone(), base.layer_stroke_scale.get(id).copied())).collect(),\n            layer_order: folded.layer_order.as_ref().map(|_| base.layer_order.clone()),\n")
sub(ECONF / "🧬️schema/🦀️.rs", "    pub layer_stroke_scale: LayerMap<f64>,\n}", "    pub layer_stroke_scale: LayerMap<f64>,\n    #[state(config)]\n    pub layer_order: Vec<String>,\n}")
M = ECONF / "🧬️schema/🧬️mutations/🦀️.rs"
sub(M, "//#region 🧬️Leaves\n", '//#region 🧬️Leaves\n#[path = "↕️set-layer-order/🦀️.rs"]\nmod set_layer_order;\n')
sub(M, "pub use set_layer_stroke_scale::SetLayerStrokeScale;\n", "pub use set_layer_order::SetLayerOrder;\npub use set_layer_stroke_scale::SetLayerStrokeScale;\n")
sub(M, "    SetLayerStrokeScale(SetLayerStrokeScale),\n}", "    SetLayerStrokeScale(SetLayerStrokeScale),\n    SetLayerOrder(SetLayerOrder),\n}")
sub(M, """                Self::SetLayerStrokeScale(SetLayerStrokeScale { layer_id, value: displaced })
            }
""", """                Self::SetLayerStrokeScale(SetLayerStrokeScale { layer_id, value: displaced })
            }
            Self::SetLayerOrder(SetLayerOrder { order }) => Self::SetLayerOrder(SetLayerOrder { order: std::mem::replace(&mut post.layer_order, order) }),
""")
sub(M, "Self::SetLodMode(SetLodMode { value }) => value.len(),\n", "Self::SetLodMode(SetLodMode { value }) => value.len(),\n            Self::SetLayerOrder(SetLayerOrder { order }) => order.iter().map(String::len).sum(),\n")
LEAF = ECONF / "🧬️schema/🧬️mutations" / FOLDER
add(LEAF / "🦀️.rs", """//! ↕️ Exact replacement of one window's overlay layer order.

use crate::editor::gis2d::modes::edit::windows::map::config::component::{MapWindowConfig, MapWindowConfigDelta, MapWindowConfigDiff};
use protocol::{MutationKind, MutationOutcome, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🧬️Payload
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, dsl::MutationLeaf, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[mutation_leaf(contract = ::protocol)]
#[cfg_attr(test, serde(rename_all = "camelCase", deny_unknown_fields))]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[dsl(keyword = "set-layer-order")]
pub struct SetLayerOrder {
    pub order: Vec<String>,
}
//#endregion 🧬️Payload

//#region ⚙️Behavior
impl<Op> MutationKind<MapWindowConfig, Op> for SetLayerOrder
where
    Op: protocol::Mutation<MapWindowConfig, Diff = MapWindowConfigDiff> + From<SetLayerOrder>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "set", entity: "layer-order", kind: "set-layer-order", record: "SetLayerOrder" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Set layer order", "Ebenenreihenfolge setzen")
    }
    fn target(&self) -> Vec<String> {
        vec!["layerOrder".into()]
    }
}

impl<Op> protocol::ColdMutationKind<MapWindowConfig, Op> for SetLayerOrder
where
    Op: protocol::ColdMutation<MapWindowConfig, ReferenceDiff = MapWindowConfigDiff> + From<SetLayerOrder>,
{
    fn diff(&self, base: &MapWindowConfig) -> MutationOutcome<MapWindowConfigDiff> {
        if base.layer_order == self.order {
            return MutationOutcome::empty().warning("mutation.no-op", "The layer order is already the requested one.");
        }
        MutationOutcome::new(MapWindowConfigDelta { layer_order: Some(self.order.clone()), ..Default::default() }.into())
    }
    fn inverse(&self, base: &MapWindowConfig) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(vec![Self { order: base.layer_order.clone() }.into()])
    }
}
//#endregion ⚙️Behavior

//#region 🧪️Contracts
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Contracts
""")
add(LEAF / "🧪️tests/🔬️unit/🦀️.rs", """use crate::editor::gis2d::modes::edit::windows::map::config::mutations::set_layer_order::*;
use crate::editor::gis2d::modes::edit::windows::map::config::MapWindowConfigMutation;
use semio_framework_test_fixtures::fixture_text;

#[test]
fn direct_payload_metadata_codecs_and_inverse_match_the_neutral_fixture() {
    crate::editor::gis2d::modes::edit::windows::map::config::direct_mutation_tests::assert_leaf::<SetLayerOrder>(8, MapWindowConfigMutation::SetLayerOrder, fixture_text!("../../🧬️schema/🧬️mutations/↕️set-layer-order/🔣️.json"));
}
""")
add(LEAF / "🔣️.json", {"schemaVersion": 1, "owner": f"{SUBSET_PATH}/{ECONF_PATH}/🧬️schema/🧬️mutations/{FOLDER}", "semanticKind": "set-layer-order", "displayName": "Set Layer Order", "emoji": "↕️", "aggregateVariant": "SetLayerOrder", "payloadSchema": "🧬️schema/🔣️.json", "textOpcode": "set-layer-order", "binaryTag": 6, "invertibility": "explicit-mutation", "diffParticipation": "apply-only", "outcomeClasses": ["applied", "no-op"], "composition": "atomic", "requiredLanguageSurfaces": ["rust", "json-schema", "text", "binary"]})
EID = "https://json.schemas.assets.semio-tech.com/window/gis/map/config"
ORDER_SCHEMA = {"type": "array", "items": {"type": "string"}, "uniqueItems": True}
add(LEAF / "🧬️schema/🔣️.json", {"$schema": "http://json-schema.org/draft-07/schema#", "$id": f"{EID}/mutation/set-layer-order/schema.json", "title": "SetLayerOrder", "type": "object", "additionalProperties": False, "required": ["operation", "order"], "properties": {"operation": {"const": "setLayerOrder"}, "order": {**ORDER_SCHEMA, "x-semio-ui": {"widget": "list", "role": "value", "label": {"en": "Layer order", "de": "Ebenenreihenfolge"}, "description": {"en": "Bottom to top; empty follows the map's order.", "de": "Von unten nach oben; leer folgt der Reihenfolge der Karte."}, "group": "layer", "order": 10}}}})


def edit_json(path, change):
    value = json.loads(read(path))
    change(value)
    add(path, value)


def with_property(schema):
    schema["required"].append("layerOrder")
    schema["properties"]["layerOrder"] = {**ORDER_SCHEMA, "x-semio-state": "config"}


edit_json(ECONF / "🧬️schema/🔣️.json", with_property)
edit_json(ECONF / "🧬️schema/🔺️diff/🔣️.json", lambda s: s["$defs"]["delta"]["properties"].update({"layerOrder": {"type": ["array", "null"], "items": {"type": "string"}}}))
edit_json(ECONF / "🧬️schema/🧬️mutations/🔣️.json", lambda s: s["oneOf"].append({"$ref": f"{EID}/mutation/set-layer-order/schema.json"}))
sub(next((ECONF / "🧬️schema").glob("*.graphql")), "  layerStrokeScale: [Gis2dNumberEntry!]! @state(class: CONFIG)\n", "  layerStrokeScale: [Gis2dNumberEntry!]! @state(class: CONFIG)\n  layerOrder: [String!]! @state(class: CONFIG)\n")
sub(next((ECONF / "🧬️schema").glob("*.proto")), "  map<string, double> layer_stroke_scale = 6;\n", "  map<string, double> layer_stroke_scale = 6;\n  // @state config\n  repeated string layer_order = 7;\n")
T = ECONF / "🧬️schema/🟦️.ts"
sub(T, "  layerStrokeScale: Record<string, number>;\n", "  layerStrokeScale: Record<string, number>;\n  /** ↕️ @state config */\n  layerOrder: string[];\n")
sub(T, '  | { operation: "setLayerStrokeScale"; layerId: string; value: number | null };', '  | { operation: "setLayerStrokeScale"; layerId: string; value: number | null }\n  | { operation: "setLayerOrder"; order: string[] };')
sub(T, "    layerStrokeScale: gisMapWindowConfigNumberRecord(row[\"layerStrokeScale\"], `${at}.layerStrokeScale`),\n", "    layerStrokeScale: gisMapWindowConfigNumberRecord(row[\"layerStrokeScale\"], `${at}.layerStrokeScale`),\n    layerOrder: gisMapWindowConfigGuardArray(row[\"layerOrder\"], `${at}.layerOrder`).map((id, index) => gisMapWindowConfigGuardString(id, `${at}.layerOrder.${index}`)),\n")
sub(T, '    case "setLodMode": next.lodMode = mutation.value; break;\n', '    case "setLodMode": next.lodMode = mutation.value; break;\n    case "setLayerOrder": next.layerOrder = [...mutation.order]; break;\n')

# editor window tests
W = ECONF / "🧪️tests/🔬️window/🟦️.ts"
sub(W, '      case "setLodMode": return { op: "replace", path: "/lodMode", value: mutation.value };\n', '      case "setLodMode": return { op: "replace", path: "/lodMode", value: mutation.value };\n      case "setLayerOrder": return { op: "replace", path: "/layerOrder", value: mutation.order };\n')
WF = ECONF / "🧪️tests/🧫️fixtures/🔬️window/🔣️.json"
text = read(WF)
text = re.sub(r'("layerStrokeScale": \{[^{}]*\})(\n\s*)\}', lambda m: m[1] + "," + m[2] + '  "layerOrder": []' + m[2] + "}", text)
text = text.replace('"expected": {\n    "gis-map-left": {', '"expected": {\n    "gis-map-left": {', 1)
pending[WF] = text
row = lambda order: f'    {{ "windowId": "gis-map-left", "windowKindId": "gis2d-main", "mutation": {{ "operation": "setLayerOrder", "order": {json.dumps(order)} }} }}'
moved = ["routes", "regions", "positions"]
for key, order, before in [("mutations", moved, False), ("redoMutations", moved, False), ("undoMutations", [], True)]:
    text = pending[WF]
    start = text.index(f'"{key}": [')
    if before:
        at = start + len(f'"{key}": [\n')
        pending[WF] = text[:at] + row(order) + ",\n" + text[at:]
    else:
        at = text.index("\n  ],", start)
        pending[WF] = text[:at] + ",\n" + row(order) + text[at:]
value = json.loads(pending[WF])
value["expected"]["gis-map-left"]["layerOrder"] = moved
head, tail = pending[WF].split('"expected"')
pending[WF] = head + '"expected"' + tail.replace('"layerOrder": []', f'"layerOrder": {json.dumps(moved)}', 1)
assert json.loads(pending[WF]) == value

DF = ECONF / "🧪️tests/🧫️fixtures/🧬️mutations/🪟️map-window-config-direct/🔣️.json"
direct = json.loads(read(DF))
assert len(direct["valid"]) == 8
direct["valid"].append({"name": "layer order", "payload": {"operation": "setLayerOrder", "order": moved}})
direct["invalid"].append({"name": "layer order requires its list", "payload": {"operation": "setLayerOrder"}})
for case in direct["stateCases"]:
    for key in ("before", "after"):
        if key in case and "cameraJson" in case[key]:
            case[key]["layerOrder"] = []
add(DF, direct)
DT = ECONF / "🧪️tests/🧬️direct/🦀️.rs"
sub(DT, "DESCRIPTORS.len(), 6);", "DESCRIPTORS.len(), 7);")

# editor commands
V = EDITOR / "🎮️commands/👁️view/🦀️.rs"
pending[V] = read(V).rstrip("\n") + """

//#region 🔖️MoveLayer
pub mod move_layer {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "move-layer")]
    pub struct MoveLayer {
        pub layer_id: String,
        pub direction: String,
    }

    pub fn handle(_payload: &MoveLayer, _doc: &ArtifactView<'_, GisMapSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisMapMutation, NoConfigMutation>, Fault> {
        Ok(Emit::default())
    }

    /// 🔀️ The window's stored layer order after the move, skipping layers that are hidden or hold no features.
    pub fn order(payload: &MoveLayer, document: &GisMapSnapshot, config: &MapWindowConfig) -> Option<Vec<String>> {
        crate::tile_coordinates::gis_policy::gis_map_moved_layer_order(&config.layer_order, &payload.layer_id, &payload.direction, |id| {
            let features = match id {
                "positions" => &document.positions,
                "routes" => &document.routes,
                _ => &document.regions,
            };
            !features.is_empty() && crate::editor::gis2d::modes::edit::windows::map::config::layer_visible(config, id)
        })
    }
}
//#endregion 🔖️MoveLayer
"""
K = EDITOR / "🕹️commands-and-retained-jobs/🦀️.rs"
sub(K, '        "fitSelection" as "fit-selection" => fit_selection::FitSelection,\n', '        "fitSelection" as "fit-selection" => fit_selection::FitSelection,\n        "moveLayer" as "move-layer" => move_layer::MoveLayer,\n')
sub(K, '"goTo", "fitSelection"];', '"goTo", "fitSelection", "moveLayer"];')
sub(K, '    ArtifactToolPublicationContract { tool_id: "fitSelection", lanes: &[ArtifactToolPublicationLane::WindowConfig] },\n', '    ArtifactToolPublicationContract { tool_id: "fitSelection", lanes: &[ArtifactToolPublicationLane::WindowConfig] },\n    ArtifactToolPublicationContract { tool_id: "moveLayer", lanes: &[ArtifactToolPublicationLane::WindowConfig] },\n')
sub(K, '"goTo", "fitSelection",\n        ]', '"goTo", "fitSelection", "moveLayer",\n        ]')
sub(K, "        Gis2dCommand::FitWorld(_) => {\n", "        Gis2dCommand::MoveLayer(payload) => move_layer::order(payload, document, config).map(|order| MapWindowConfigMutation::SetLayerOrder(map_config_mutations::SetLayerOrder { order })),\n        Gis2dCommand::FitWorld(_) => {\n")
sub(EDITOR / "🦀️.rs", "set_vector_style, toggle_layer_visibility};", "set_vector_style, toggle_layer_visibility, move_layer};")
F = EDITOR / "🧾️manifest/🦀️.rs"
sub(F, '            .view_action("setLayerStrokeScale",', '            .view_action("moveLayer", LocalizedLabel::native("Move Layer", "Ebene verschieben"))\n            .view_action("setLayerStrokeScale",')
sub(F, '            .action_interactive_job("setLayerStrokeScale",', '            .action_interactive_job("moveLayer", InteractiveJobClassification::Migrated)\n            .action_interactive_job("setLayerStrokeScale",')
sub(F, '            .action_args("setLayerStrokeScale", vec![\n', '''            .action_args("moveLayer", vec![
                ActionArgDef::select("layerId", LocalizedLabel::native("Layer", "Ebene"), GIS_MAP_LAYER_IDS.iter().zip(GIS_MAP_LAYER_ARG_NAMES).filter(|((id, _, _), _)| ["positions", "routes", "regions"].contains(id)).map(|((id, _, _), (english, german))| ActionArgOption::new(*id, LocalizedLabel::native(*english, *german))).collect()).default_value(&"positions").required(),
                ActionArgDef::select("direction", LocalizedLabel::native("Direction", "Richtung"), vec![ActionArgOption::new("up", LocalizedLabel::native("Up", "Nach oben")), ActionArgOption::new("down", LocalizedLabel::native("Down", "Nach unten"))]).default_value(&"up").required(),
            ])
            .action_args("setLayerStrokeScale", vec![
''')
sub(F, '            .action_audience("setLayerStrokeScale",', '            .action_describe("moveLayer", LocalizedLabel::native("Draws the positions, routes or regions layer above or below its neighbour in this map window.", "Zeichnet die Ebene der Orte, Routen oder Gebiete in diesem Kartenfenster über oder unter ihre Nachbarebene."))\n            .action_audience("moveLayer", semio_plugin::CapabilityAudience::Chrome)\n            .action_audience("setLayerStrokeScale",')
sub(EDITOR / "🧭️play-app-editor/🦀️.rs", '            "fitWorld" => Ok(', '            "moveLayer" => Ok(Gis2dCommand::MoveLayer(move_layer::MoveLayer { layer_id: str_arg(&["layerId", "layer_id"]).unwrap_or_default(), direction: str_arg(&["direction"]).unwrap_or_default() })),\n            "fitWorld" => Ok(')
MR = EMAP / "🦀️.rs"
sub(MR, "gis_map_editing_descriptor_json(document, tool)", "gis_map_editing_descriptor_json(document, tool, &cfg.layer_order)")
ET = EDITOR / "🧪️tests/🔬️unit/🦀️.rs"
sub(ET, '"go-to", "fit-selection"];', '"go-to", "fit-selection", "move-layer"];')

# viewer config
VC = VCONF / "🧬️schema/🦀️.rs"
sub(VC, "    pub lod_mode: String,\n}\n\nimpl Default", "    pub lod_mode: String,\n    pub layer_order: Vec<String>,\n}\n\nimpl Default")
sub(VC, 'lod_mode: "automatic".into() }', 'lod_mode: "automatic".into(), layer_order: Vec::new() }')
sub(VC, "    pub lod_mode: Option<String>,\n}", '    pub lod_mode: Option<String>,\n    #[value(skip_serializing_if = "Option::is_none")]\n    #[cfg_attr(test, serde(skip_serializing_if = "Option::is_none"))]\n    pub layer_order: Option<Vec<String>>,\n}')
sub(VC, "        self.lod_mode = other.lod_mode.or_else(|| self.lod_mode.take());\n", "        self.lod_mode = other.lod_mode.or_else(|| self.lod_mode.take());\n        self.layer_order = other.layer_order.or_else(|| self.layer_order.take());\n")
sub(VC, "            lod_mode: self.lod_mode.clone().unwrap_or_else(|| base.lod_mode.clone()),\n", "            lod_mode: self.lod_mode.clone().unwrap_or_else(|| base.lod_mode.clone()),\n            layer_order: self.layer_order.clone().unwrap_or_else(|| base.layer_order.clone()),\n")
sub(VC, "            lod_mode: self.lod_mode.as_ref().map(|_| base.lod_mode.clone()),\n", "            lod_mode: self.lod_mode.as_ref().map(|_| base.lod_mode.clone()),\n            layer_order: self.layer_order.as_ref().map(|_| base.layer_order.clone()),\n")
VM = VCONF / "🧬️schema/🧬️mutations/🦀️.rs"
sub(VM, "mod set_lod_mode;\n", 'mod set_lod_mode;\n#[path = "↕️set-layer-order/🦀️.rs"]\nmod set_layer_order;\npub use set_layer_order::SetLayerOrder;\n')
sub(VM, "    SetLodMode(SetLodMode),\n}", '    SetLodMode(SetLodMode),\n    #[dsl(key = "set-layer-order")]\n    SetLayerOrder(SetLayerOrder),\n}')
sub(VM, "std::mem::replace(&mut post.lod_mode, value) }),\n", "std::mem::replace(&mut post.lod_mode, value) }),\n            Self::SetLayerOrder(SetLayerOrder { order }) => Self::SetLayerOrder(SetLayerOrder { order: std::mem::replace(&mut post.layer_order, order) }),\n")
sub(VM, "Self::SetLodMode(SetLodMode { value }) => value.len(),\n", "Self::SetLodMode(SetLodMode { value }) => value.len(),\n            Self::SetLayerOrder(SetLayerOrder { order }) => order.iter().map(String::len).sum(),\n")
VLEAF = VCONF / "🧬️schema/🧬️mutations" / FOLDER
add(VLEAF / "🦀️.rs", """//! ↕️ Replaces the overlay layer order of ONE addressed viewer window.

use super::{GisMapViewerWindowConfig, GisMapViewerWindowConfigDiff, GisMapViewerWindowConfigMutation};

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(test, serde(rename_all = "camelCase"))]
#[dsl(keyword = "set-layer-order")]
#[mutation_leaf(contract = ::protocol)]
pub struct SetLayerOrder {
    pub order: Vec<String>,
}

impl protocol::MutationKind<GisMapViewerWindowConfig, GisMapViewerWindowConfigMutation> for SetLayerOrder {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "set", entity: "layer-order", kind: "set-layer-order", record: "SetLayerOrder" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Set layer order", "Ebenenreihenfolge setzen")
    }
    fn target(&self) -> Vec<String> {
        vec!["layerOrder".into()]
    }
}

impl protocol::ColdMutationKind<GisMapViewerWindowConfig, GisMapViewerWindowConfigMutation> for SetLayerOrder {
    fn diff(&self, base: &GisMapViewerWindowConfig) -> protocol::MutationOutcome<GisMapViewerWindowConfigDiff> {
        if base.layer_order == self.order {
            return protocol::MutationOutcome::new(GisMapViewerWindowConfigDiff::default()).warning("mutation.no-op", "The map window already holds this value.");
        }
        protocol::MutationOutcome::new(GisMapViewerWindowConfigDiff { layer_order: Some(self.order.clone()), ..Default::default() })
    }
    fn inverse(&self, base: &GisMapViewerWindowConfig) -> Result<Vec<GisMapViewerWindowConfigMutation>, semio_framework_value::ValueError> {
        Ok((base.layer_order != self.order).then(|| GisMapViewerWindowConfigMutation::SetLayerOrder(SetLayerOrder { order: base.layer_order.clone() })).into_iter().collect())
    }
}
""")
VID = "https://json.schemas.assets.semio-tech.com/app/gis/gismap/map-viewer-window/config"
add(VLEAF / "🔣️.json", {"schemaVersion": 1, "owner": f"{SUBSET_PATH}/{VCONF_PATH}/🧬️schema/🧬️mutations/{FOLDER}", "semanticKind": "set-layer-order", "displayName": "Set Layer Order", "emoji": "↕️", "aggregateVariant": "SetLayerOrder", "payloadSchema": "🧬️schema/🔣️.json", "textOpcode": "set-layer-order", "binaryTag": 5, "invertibility": "explicit-mutation", "diffParticipation": "apply-only", "outcomeClasses": ["applied", "no-op"], "composition": "atomic", "requiredLanguageSurfaces": ["rust", "text", "binary", "json-schema"]})
add(VLEAF / "🧬️schema/🔣️.json", {"$schema": "http://json-schema.org/draft-07/schema#", "$id": f"{VID}/mutation/set-layer-order/schema.json", "title": "SetLayerOrder", "type": "object", "additionalProperties": False, "required": ["kind", "order"], "properties": {"kind": {"const": "set-layer-order"}, "order": ORDER_SCHEMA}})


def viewer_property(schema):
    schema["required"].append("layerOrder")
    schema["properties"]["layerOrder"] = {**ORDER_SCHEMA, "x-semio-state": "config", "x-semio-owner": "window"}


edit_json(VCONF / "🧬️schema/🔣️.json", viewer_property)
edit_json(VCONF / "🧬️schema/🧬️mutations/🔣️.json", lambda s: s["oneOf"].append({"$ref": f"{VID}/mutation/set-layer-order/schema.json"}))
VU = VCONF / "🧪️tests/🔬️unit/🦀️.rs"
sub(VU, '        vector!("🔽️set-lod-mode/🟰️nop"),\n', '        vector!("🔽️set-lod-mode/🟰️nop"),\n        vector!("↕️set-layer-order/✅️ok"),\n        vector!("↕️set-layer-order/🟰️nop"),\n')

# viewer commands
VW = VMAP / "🦀️.rs"
sub(VW, "gis_map_scene_descriptor_json(document)", "gis_map_scene_descriptor_json(document, window.map_or(&[][..], |window| &window.layer_order))")
sub(VW, 'pub const SET_LOD_MODE_ACTION_ID: &str = "setLodMode";\n', 'pub const SET_LOD_MODE_ACTION_ID: &str = "setLodMode";\npub const MOVE_LAYER_ACTION_ID: &str = "moveLayer";\n')
sub(VW, "        view_action(SET_RENDER_MODE_ACTION_ID,", '''        view_action(
            MOVE_LAYER_ACTION_ID,
            LocalizedLabel::native("Move layer", "Ebene verschieben"),
            LocalizedLabel::native("Draws the positions, routes or regions layer above or below its neighbour in this map window.", "Zeichnet die Ebene der Orte, Routen oder Gebiete in diesem Kartenfenster über oder unter ihre Nachbarebene."),
            vec![
                ActionArgDef::select("layerId", LocalizedLabel::native("Layer", "Ebene"), vec![ActionArgOption::new("positions", LocalizedLabel::native("Positions", "Orte")), ActionArgOption::new("routes", LocalizedLabel::native("Routes", "Routen")), ActionArgOption::new("regions", LocalizedLabel::native("Regions", "Gebiete"))]).required(),
                ActionArgDef::select("direction", LocalizedLabel::native("Direction", "Richtung"), vec![ActionArgOption::new("up", LocalizedLabel::native("Up", "Nach oben")), ActionArgOption::new("down", LocalizedLabel::native("Down", "Nach unten"))]).required(),
            ],
        ),
        view_action(SET_RENDER_MODE_ACTION_ID,''')
VA = VIEWER / "🦀️.rs"
sub(VA, '    #[dsl(key = "setLodMode")]\n    SetLodMode { value: String },\n}', '    #[dsl(key = "setLodMode")]\n    SetLodMode { value: String },\n    #[dsl(key = "moveLayer")]\n    MoveLayer { layer_id: String, direction: String },\n}')
sub(VA, "            Self::SetLodMode { .. } => map::SET_LOD_MODE_ACTION_ID,\n", "            Self::SetLodMode { .. } => map::SET_LOD_MODE_ACTION_ID,\n            Self::MoveLayer { .. } => map::MOVE_LAYER_ACTION_ID,\n")
sub(VA, "    };\n    let measures = matches!(", '''        GisMapViewCommand::MoveLayer { layer_id, direction } => {
            let layer_id = known(layer_id, crate::tile_coordinates::gis_policy::gis_map_layer_order(&[]).into_iter())?;
            let direction = known(direction, ["up", "down"].into_iter().map(str::to_string))?;
            let order = crate::tile_coordinates::gis_policy::gis_map_moved_layer_order(&window.layer_order, layer_id, direction, |id| {
                let features = match id {
                    "positions" => &document.positions,
                    "routes" => &document.routes,
                    _ => &document.regions,
                };
                !features.is_empty() && !window.hidden_layers.iter().any(|hidden| hidden == id)
            });
            Mutation::SetLayerOrder(map::config::SetLayerOrder { order: order.unwrap_or_else(|| window.layer_order.clone()) })
        }
    };
    let measures = matches!(''')
sub(VA, "        map::SET_LOD_MODE_ACTION_ID => GisMapViewCommand::SetLodMode { value: text(\"value\") },\n", '        map::SET_LOD_MODE_ACTION_ID => GisMapViewCommand::SetLodMode { value: text("value") },\n        map::MOVE_LAYER_ACTION_ID => GisMapViewCommand::MoveLayer { layer_id: text("layerId"), direction: text("direction") },\n')
sub(VA, '"setVectorStyle", "setLodMode"]', '"setVectorStyle", "setLodMode", "moveLayer"]')
VT = VIEWER / "🧪️tests/🔬️unit/🦀️.rs"
sub(VT, '("setLodMode", "{\\"value\\":\\"automatic\\"}")] {', '("setLodMode", "{\\"value\\":\\"automatic\\"}"), ("moveLayer", "{\\"layerId\\":\\"routes\\",\\"direction\\":\\"up\\"}")] {')
sub(VT, '"setLodMode", "focusFeature"] {', '"setLodMode", "focusFeature", "moveLayer"] {')
# snapshots, vectors, oracles, cases
for config in (ECONF, VCONF):
    for path in sorted((config / "🧪️tests/🧫️fixtures").rglob("🔣️.json")):
        if "📸️snapshot" not in path.parts:
            continue
        text = path.read_text(encoding="utf-8")
        body = text.rstrip()
        assert body.endswith("}") and "layerOrder" not in body, path
        head = body[:-1].rstrip()
        indent = "\n  " if "\n" in body else " "
        close = "\n}" if "\n" in body else " }"
        pending[path] = head + "," + indent + '"layerOrder": []' + close + text[len(body):]


def vectors(config, base, payload, diff):
    after = {**base, "layerOrder": moved}
    for directory, before, difference, status in [("✅️ok", base, diff, {"status": "applied", "messages": []}), ("🟰️nop", after, None, {"status": "no-op", "messages": [{"level": "warning", "code": "mutation.no-op"}]})]:
        vector = config / "🧪️tests/🧫️fixtures" / FOLDER / directory
        add(vector / "📸️snapshot/⬅️before/🔣️.json", before)
        add(vector / "📸️snapshot/➡️after/🔣️.json", after)
        add(vector / "🦠️mutation/🔣️.json", payload)
        add(vector / "🔺️diff/🔣️.json", difference if difference is not None else ({"steps": []} if config == ECONF else {}))
        add(vector / "🎯️outcome/🔣️.json", status)


ebase = {"layerVisibility": {}, "cameraJson": '{"x":0,"y":0,"zoom":1}', "renderMode": "combined", "vectorStyle": "colored", "lodMode": "automatic", "layerStrokeScale": {}, "layerOrder": []}
vbase = {"camera": {"x": 0.0, "y": 0.0, "zoom": 1.0}, "hiddenLayers": [], "renderMode": "combined", "vectorStyle": "colored", "lodMode": "automatic", "layerOrder": []}
vectors(ECONF, ebase, {"operation": "setLayerOrder", "order": moved}, {"steps": [{"layerVisibility": {}, "cameraJson": None, "renderMode": None, "vectorStyle": None, "lodMode": None, "layerStrokeScale": {}, "layerOrder": moved}]})
vectors(VCONF, vbase, {"kind": "set-layer-order", "order": moved}, {"layerOrder": moved})
for path in sorted((ECONF / "🧪️tests/🧫️fixtures").rglob("🔺️diff/🔣️.json")):
    if FOLDER in path.parts:
        continue
    value = json.loads(path.read_text(encoding="utf-8"))
    if value.get("steps"):
        for step in value["steps"]:
            step["layerOrder"] = None
        add(path, value)


def content(path):
    return pending[path].encode("utf-8") if path in pending else path.read_bytes()


for config, surface in [(ECONF, ECONF_PATH), (VCONF, VCONF_PATH)]:
    oracles_path = config / "🔮️oracles/🔣️.json"
    oracles = json.loads(read(oracles_path))
    oracles["mutationCatalogs"][0]["kinds"].append("set-layer-order")
    manifest = oracles["mutationManifests"][0]["mutations"]
    entry = copy.deepcopy(manifest[0])
    entry.update({"id": "set-layer-order", "outcomes": ["applied", "no-op"]})
    entry["productionDispatch"].update({"operation": "set-layer-order", "variant": "SetLayerOrder"})
    manifest.append(entry)
    for outcome, directory in [("applied", "✅️ok"), ("no-op", "🟰️nop")]:
        template = next(item for item in oracles["testEvidence"] if item["outcome"] == outcome)
        item = copy.deepcopy(template)
        item.update({"id": f"set-layer-order-{outcome}", "mutation": "set-layer-order"})
        item["notes"] = "Set Layer Order changes exactly its own field" if outcome == "applied" else "Set Layer Order is a warned no-op when the window already holds the value."
        for file in item["files"]:
            tail = file["path"].split("/")
            at = next(index for index, part in enumerate(tail) if part in ("✅️ok", "🟰️nop"))
            file["path"] = "/".join(tail[:at - 1] + [FOLDER, directory] + tail[at + 1:])
        oracles["testEvidence"].append(item)
    for item in oracles["testEvidence"]:
        for file in item["files"]:
            data = content(config / file["path"].removeprefix("../"))
            file["sha256"] = "sha256:" + hashlib.sha256(data).hexdigest()
            file["bytes"] = len(data)
    add(oracles_path, oracles)

for name, config_path, previous in [("🎚️mutate-gis-gismap-1-any-editor-edit-map-config", ECONF_PATH, "set-layer-stroke-scale"), ("🎚️mutate-gis-gismap-1-any-viewer-view-map-config", VCONF_PATH, "set-lod-mode")]:
    feature = SUBSET / "🧪️tests" / name / "🥒️.feature"
    sub(feature, f"      | {previous} |\n", f"      | {previous} |\n      | set-layer-order |\n", 3)
    adapter = SUBSET / "🧪️tests" / name / "🦀️.rs"
    base = f"../../{config_path}/🧪️tests/🧫️fixtures/{FOLDER}"
    for directory, observable, message in [("✅️ok", "true", '        other => return Err(format!("no committed vector for {other:?}")),'), ("🟰️nop", "false", '        other => return Err(format!("no committed no-op vector for {other:?}")),')]:
        arm = '        "set-layer-order" => Vector {\n' + "".join(f'            {field}: include_str!("{base}/{directory}/{tail}/🔣️.json"),\n' for field, tail in [("before", "📸️snapshot/⬅️before"), ("mutation", "🦠️mutation"), ("after", "📸️snapshot/➡️after"), ("diff", "🔺️diff"), ("outcome", "🎯️outcome")]) + f"            observable: {observable},\n        }},\n"
        sub(adapter, message, arm + message)

for path, value in pending.items():
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(value, encoding="utf-8")
    print(path.relative_to(ROOT))
