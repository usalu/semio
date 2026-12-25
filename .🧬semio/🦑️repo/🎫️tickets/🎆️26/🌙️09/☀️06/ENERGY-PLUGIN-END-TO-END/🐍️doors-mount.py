"""🚪️ The exact edits that mount the door data part into existing files. Writes nothing into the sources.

python3 -I <this file> <repository root>           verify that every anchor occurs exactly once in the live file
python3 -I <this file> <repository root> --append  verify, then append the "Doors (data)" section to mount-plan.md
"""

import pathlib
import sys

ROOT = pathlib.Path(sys.argv[1])
A = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any"
E = "✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine"
W = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model"
M = f"{E}/🔋️model"
SC = f"{A}/🧬️schema"
MU = f"{SC}/🧬️mutations"
SN = f"{SC}/📸️snapshot"
ST = f"{SN}/🧳️state"
DF = f"{SC}/🔺️diff"
SQ = f"{A}/🚪️io/🪶️sqlite/📸️snapshot"
SS = f"{A}/🧵️simulation-session"
FX = f"{MU}/🧪️tests/🔬️fixtures"
TS = f"{A}/🧪️tests/🏛️mutate-energy-model-1"
SHORT = [(MU, "MU"), (ST, "ST"), (SN, "SN"), (DF, "DF"), (SQ, "SQ"), (SS, "SS"), (TS, "TS"), (SC, "SC"), (A, "A"), (M, "M"), (E, "E"), (W, "W")]

LEAVES = [("create-door", "CreateDoor", "🛎️create", 320, 950), ("delete-door", "DeleteDoor", "🗝️delete", 321, 951), ("rename-door", "RenameDoor", "🔐️rename", 322, 952), ("change-door-surface", "ChangeDoorSurface", "🛗️change-surface", 323, 953), ("change-door-construction", "ChangeDoorConstruction", "🪜️change-construction", 324, 954), ("change-door-area", "ChangeDoorArea", "🚏️change-area", 325, 955), ("change-door-height", "ChangeDoorHeight", "⛩️change-height", 326, 956), ("change-door-sill-height", "ChangeDoorSillHeight", "🕌️change-sill-height", 327, 957), ("replace-door-vertices", "ReplaceDoorVertices", "🧵️replace-vertices", 328, 958)]
FIELDS = {"create-door": ["id", "name", "surfaceId", "constructionId", "areaM2", "heightM", "sillHeightM", "verticesM", "index"], "delete-door": ["id"], "rename-door": ["id", "newName"], "change-door-surface": ["id", "newSurfaceId"], "change-door-construction": ["id", "newConstructionId"], "change-door-area": ["id", "newAreaM2"], "change-door-height": ["id", "newHeightM"], "change-door-sill-height": ["id", "newSillHeightM"], "replace-door-vertices": ["id", "newVerticesM"]}
TYPES = {"id": ("Int!", "uint32", "NUMBER"), "name": ("String!", "string", "TEXT"), "newName": ("String!", "string", "TEXT"), "surfaceId": ("Int!", "uint32", "NUMBER"), "newSurfaceId": ("Int!", "uint32", "NUMBER"), "constructionId": ("Int!", "uint32", "NUMBER"), "newConstructionId": ("Int!", "uint32", "NUMBER"), "areaM2": ("Float!", "double", "NUMBER"), "newAreaM2": ("Float!", "double", "NUMBER"), "heightM": ("Float!", "double", "NUMBER"), "newHeightM": ("Float!", "double", "NUMBER"), "sillHeightM": ("Float!", "double", "NUMBER"), "newSillHeightM": ("Float!", "double", "NUMBER"), "verticesM": ("[[Float!]!]!", "repeated Vertex3", "TEXT"), "newVerticesM": ("[[Float!]!]!", "repeated Vertex3", "TEXT"), "index": ("Int", "optional uint32", "NUMBER")}
FLOAT_FIELDS = ["id", "name", "surface_id", "construction_id", "area_m2", "height_m", "sill_height_m", "vertices_m"]


def snake(name):
    return "".join("_" + c.lower() if c.isupper() else c for c in name)


def kebab(name):
    return snake(name).replace("_", "-").replace("m2", "m2")


EDITS = []
PARTS = []


def part(title):
    PARTS.append((title, []))


def note(text):
    PARTS[-1][1].append(("note", text))


def after(path, anchor, added, count=1):
    PARTS[-1][1].append(("after", path, anchor, added, count))


def before(path, anchor, added, count=1):
    PARTS[-1][1].append(("before", path, anchor, added, count))


def replace(path, old, new, count=1):
    PARTS[-1][1].append(("replace", path, old, new, count))


# region M1 model crate
part("M1. Model crate (engine folder; owner energy-engine or energy-editor)")
note(f"New, unmounted: `M/🚪️door/{{🦀️.rs,🧪️tests}}`.")
after(f"{M}/🦀️.rs", "mod refusal;\npub use refusal::*;\n", '\n#[path = "🚪️door/🦀️.rs"]\nmod door;\npub use door::*;\n')
after(f"{M}/🧬️model-aggregate-and-fixtures/🦀️.rs", "    pub fenestrations: Vec<Fenestration>,\n", "    pub doors: Vec<Door>,\n")
before(f"{M}/🧬️model-aggregate-and-fixtures/🦀️.rs", "        for pv in &self.pv_systems {\n            if !pv.thermal_parameters_valid() {", '        for refusal in self.door_refusals() {\n            diag.push(Error::severe(format!("{} {} breaks a door or opening rule", refusal.rule.id(), refusal.entity)));\n        }\n\n')
R = f"{M}/🚫️refusal/🦀️.rs"
replace(R, "    FenestrationPolygon,\n}", "    FenestrationPolygon,\n    DuplicateDoor,\n    DoorHost,\n    DoorProperties,\n    DoorConstruction,\n    DoorPolygon,\n    OpeningArea,\n    OpeningPair,\n}")
replace(R, "pub const ALL: [Self; 23]", "pub const ALL: [Self; 30]")
replace(R, "Self::DuplicateZoneName, Self::FenestrationPolygon];", "Self::DuplicateZoneName, Self::FenestrationPolygon, Self::DuplicateDoor, Self::DoorHost, Self::DoorProperties, Self::DoorConstruction, Self::DoorPolygon, Self::OpeningArea, Self::OpeningPair];")
RULES = [("DuplicateDoor", "duplicateDoor", "Door {0} shares its id with another surface, window or door", "Tür {0} hat dieselbe ID wie eine andere Fläche, ein Fenster oder eine Tür"), ("DoorHost", "doorHost", "Door {0} sits in a surface the model does not have", "Tür {0} liegt in einer Fläche, die das Modell nicht enthält"), ("DoorProperties", "doorProperties", "Door {0} needs a positive area and height and a sill height of zero or more", "Tür {0} braucht eine positive Fläche und Höhe und eine Brüstungshöhe ab null"), ("DoorConstruction", "doorConstruction", "Door {0} needs a construction of opaque layers or a glazing stack", "Tür {0} braucht einen Aufbau aus opaken Schichten oder einen Verglasungsaufbau"), ("DoorPolygon", "doorPolygon", "The outline of door {0} is not a polygon in the plane of its surface", "Der Umriss von Tür {0} ist kein Vieleck in der Ebene seiner Fläche"), ("OpeningArea", "openingArea", "The windows and doors of surface {0} are larger than the surface", "Die Fenster und Türen der Fläche {0} sind größer als die Fläche"), ("OpeningPair", "openingPair", "Surface {0} and its interzone partner both carry openings; keep them on one side", "Fläche {0} und ihr Zonen-Gegenstück haben beide Öffnungen; nur eine Seite darf welche haben")]
replace(R, '            Self::FenestrationPolygon => "fenestrationPolygon",\n', '            Self::FenestrationPolygon => "fenestrationPolygon",\n' + "".join(f'            Self::{v} => "{i}",\n' for v, i, _, _ in RULES))
# endregion

# region M2 session
part("M2. Run session: reason texts and capture of the doors")
S = f"{SS}/🦀️.rs"
replace(S, "pub const ALL: [Self; 43]", "pub const ALL: [Self; 50]")
replace(S, "Self::ModelRefused(ModelRule::FenestrationPolygon)", "Self::ModelRefused(ModelRule::FenestrationPolygon), " + ", ".join(f"Self::ModelRefused(ModelRule::{v})" for v, _, _, _ in RULES))
note("If `ALL` no longer ends its refusals with `FenestrationPolygon`, append the seven at the END of `ALL` (the code is the index).")
after(S, '                ModelRule::FenestrationPolygon => "modelFenestrationPolygon",\n', "".join(f'                ModelRule::{v} => "model{v}",\n' for v, _, _, _ in RULES))
after(S, 'LocalizedLabel::native("The outline of window {0} is not a polygon in the plane of its surface", "Der Umriss von Fenster {0} ist kein Vieleck in der Ebene seiner Fläche"),\n', "".join(f'                ModelRule::{v} => LocalizedLabel::native("{en}", "{de}"),\n' for v, _, en, de in RULES))
note("Any localization or JSON roster of session reason ids (`SS/🔣️.json`, editor catalogue) gains the seven `model…` ids with the same texts.")
replace(S, "const CAPTURE_LAST_LANE: u8 = 47;", "const CAPTURE_LAST_LANE: u8 = 48;")
note("Lane 48 = doors. If another change already took 48, use the next free lane in all three places and set `CAPTURE_LAST_LANE` to it.")
RI = f"{SS}/🧮️retained-input/🦀️.rs"
before(RI, "            _ => return Ok(true),\n        }\n        Ok(self.lane > CAPTURE_LAST_LANE)\n    }\n}\n\nfn vector_credit", "            48 => nested!(doors, |item: &native::StateDoor| (item.name.capacity(), item.name.capacity())),\n")
before(RI, "            _ => return Ok(true),\n        }\n        Ok(self.lane > CAPTURE_LAST_LANE)\n    }\n\n\n    pub(super) fn demand", """            48 => dynamic!(doors, source_item, target_item, |item: &native::StateDoor| crate::model::Door { id: item.id, name: String::new(), surface_id: item.surface_id, construction_id: item.construction_id, area_m2: item.area_m2, height_m: item.height_m, sill_height_m: item.sill_height_m, vertices_m: Vec::new() }, {
                match self.substage {
                    0 => text!(&mut target_item.name, &source_item.name),
                    1 => items!(&mut target_item.vertices_m, &source_item.vertices_m),
                    _ => finish_record!(),
                }
            }),
""")
after(RI, "         47=>{if let Some((target,row))=rows!(gas_materials){match self.substage{0=>text!(&target.name,&row.name), _=>{}}}},\n", "         48=>{if let Some((target,row))=rows!(doors){match self.substage{0=>text!(&target.name,&row.name),1=>child!(&target.vertices_m,&row.vertices_m), _=>{}}}},\n")
# endregion

# region M3 snapshot
part("M3. Snapshot: state, reads, diff rows, genesis, structure, schemas")
text = (ROOT / f"{ST}/🦀️.rs").read_text()
start = text.index("/// 🌀️ Original Fenestration fields")
end = text.index("/// 🧱️ Original Material fields")
block = text[start:end]
head = block[block.index("\n", block.index("///")) + 1:block.index("pub struct StateFenestration")]
note("`StateDoor` takes exactly the attribute lines that stand above `pub struct StateFenestration`.")
before(f"{ST}/🦀️.rs", "/// 🧱️ Original Material fields", f"/// 🚪️ Original Door fields retain independent immutable payload authorities.\n{head}pub struct StateDoor {{\n pub id: EntityId,\n pub name: SealedShared<String>,\n pub surface_id: EntityId,\n pub construction_id: EntityId,\n pub area_m2: f64,\n pub height_m: f64,\n pub sill_height_m: f64,\n pub vertices_m: SealedShared<Vec<[f64; 3]>>,\n}}\n\n")
replace(f"{ST}/🦀️.rs", " fenestrations:PersistentList<StateFenestration>,shading_surfaces:", " fenestrations:PersistentList<StateFenestration>,doors:PersistentList<StateDoor>,shading_surfaces:")
RD = f"{ST}/👁️read/🦀️.rs"
after(RD, " pub fenestrations:&'a PersistentList<StateFenestration>,\n", " pub doors:&'a PersistentList<StateDoor>,\n")
after(RD, "fenestrations:&state.geometry.fenestrations,\n", " doors:&state.geometry.doors,\n")
after(RD, " pub fenestrations:Rows<'a,StateFenestration,Fenestration>,\n", " pub doors:Rows<'a,StateDoor,Door>,\n")
after(RD, "fenestrations:Rows::over(self.fenestrations,fault),\n", "  doors:Rows::over(self.doors,fault),\n")
note("Import `Door` and `StateDoor` in that file beside `Fenestration` / `StateFenestration` if they are named one by one.")
before(f"{ST}/🔺️diff/🦀️.rs", "state_patch!(StateMaterialPatch,", "state_patch!(StateDoorPatch,state_door_fields for StateDoor {\n name:SealedShared<String>,\n surface_id:EntityId,\n construction_id:EntityId,\n area_m2:f64,\n height_m:f64,\n sill_height_m:f64,\n vertices_m:SealedShared<Vec<[f64; 3]>>,\n});\n")
replace(f"{ST}/🪡️fields/🔎️key/🦀️.rs", "StateSurface,StateFenestration,", "StateSurface,StateFenestration,StateDoor,")
replace(f"{SN}/🧬️original/🌱️genesis/🦀️.rs", "fenestrations:PersistentList::default(),", "fenestrations:PersistentList::default(),doors:PersistentList::default(),")
after(f"{SN}/🌳️structure/🦀️.rs", '                ("fenestrations", model.fenestrations.len()),\n', '                ("doors", model.doors.len()),\n')
replace(f"{SN}/🌳️structure/🦀️.rs", '        "fenestrations" => "Öffnungen",\n', '        "fenestrations" => "Fenster",\n        "doors" => "Türen",\n')
DE = f"{DF}/🧱️entities/🦀️.rs"
before(DE, "row_patch! {\n    /// 🩹 Sparse patch over one [`Fenestration`] row.", "row_patch! {\n    /// 🩹 Sparse patch over one [`Door`] row.\n    DoorPatch for crate::model::Door {\n        key id: crate::model::EntityId;\n        Set name: String,\n        Set surface_id: crate::model::EntityId,\n        Set construction_id: crate::model::EntityId,\n        Set area_m2: f64,\n        Set height_m: f64,\n        Set sill_height_m: f64,\n        Set vertices_m: Vec<[f64; 3]>,\n    }\n}\n\n")
after(DE, "        Coll fenestrations: FenestrationPatch,\n", "        Coll doors: DoorPatch,\n")
J = f"{SN}/⚡️model/🔣️.json"
replace(J, '    "fenestrations",\n', '    "fenestrations",\n    "doors",\n')
before(J, '    "materials": {\n      "type": "array",', '    "doors": {\n      "type": "array",\n      "items": {\n        "$ref": "#/$defs/Door"\n      }\n    },\n')
before(J, '    "Fenestration": {\n', '    "Door": {\n      "type": "object",\n      "additionalProperties": false,\n      "required": ["id", "name", "surface_id", "construction_id", "area_m2", "height_m", "sill_height_m", "vertices_m"],\n      "properties": {\n        "id": {"type": "integer", "minimum": 0},\n        "name": {"type": "string"},\n        "surface_id": {"type": "integer", "minimum": 0},\n        "construction_id": {"type": "integer", "minimum": 0},\n        "area_m2": {"type": "number"},\n        "height_m": {"type": "number"},\n        "sill_height_m": {"type": "number"},\n        "vertices_m": {"type": "array", "items": {"type": "array", "items": {"type": "number"}, "minItems": 3, "maxItems": 3}}\n      }\n    },\n')
TSM = f"{SN}/⚡️model/🟦️.ts"
before(TSM, "export interface EnergyFenestration{", "export interface EnergyDoor{id:number;name:string;surface_id:number;construction_id:number;area_m2:EnergyFloat;height_m:EnergyFloat;sill_height_m:EnergyFloat;vertices_m:EnergyVertex[]}\n")
replace(TSM, "fenestrations:EnergyFenestration[];", "fenestrations:EnergyFenestration[];doors:EnergyDoor[];")
DJ = f"{DF}/🔣️.json"
replace(DJ, '            "fenestrations",\n', '            "fenestrations",\n            "doors",\n')
before(DJ, '            "shading_surfaces": {\n              "$ref"', '            "doors": {\n              "$ref": "https://json.schemas.assets.semio-tech.com/s/energy/model/model.json#/properties/doors"\n            },\n')
replace(f"{DF}/🟦️.ts", '"surfaces"|"fenestrations"|"shading_surfaces"', '"surfaces"|"fenestrations"|"doors"|"shading_surfaces"')
RF = f"{DF}/🧊️reference"
before(f"{RF}/🔗️.graphql", "type EnergyMaterialPatch {", "type EnergyDoorPatch {\n  id: Int!\n  name: String\n  surface_id: Int\n  construction_id: Int\n  area_m2: Float\n  height_m: Float\n  sill_height_m: Float\n  vertices_m: [[Float!]!]\n}\n\ntype EnergyDoorRows {\n  removed: [EnergyRowCut!]\n  inserted: [EnergyRowPut!]\n  modified: [EnergyDoorPatch!]\n}\n\n")
after(f"{RF}/🔗️.graphql", "  fenestrations: EnergyFenestrationRows\n", "  doors: EnergyDoorRows\n")
before(f"{RF}/🛰️.proto", "message EnergyMaterialPatch {", "message EnergyDoorPatch {\n  uint32 id = 1;\n  optional string name = 2;\n  optional uint32 surface_id = 3;\n  optional uint32 construction_id = 4;\n  optional double area_m2 = 5;\n  optional double height_m = 6;\n  optional double sill_height_m = 7;\n  repeated repeated double vertices_m = 8;\n}\n\nmessage EnergyDoorRows {\n  repeated EnergyRowCut removed = 1;\n  repeated EnergyRowPut inserted = 2;\n  repeated EnergyDoorPatch modified = 3;\n}\n\n")
after(f"{RF}/🛰️.proto", "  optional EnergyFenestrationRows fenestrations = 7;\n", "  optional EnergyDoorRows doors = 959;\n")
note("`vertices_m = 8` copies the neighbouring `EnergyFenestrationPatch` spelling.")
before(f"{RF}/🟦️.ts", "export interface EnergyMaterialPatch ", "export interface EnergyDoorPatch { readonly id:number; name?:string; surface_id?:number; construction_id?:number; area_m2?:EnergyFloat; height_m?:EnergyFloat; sill_height_m?:EnergyFloat; vertices_m?:((EnergyFloat)[])[] }\n")
note("In `DF/🧊️reference/🟦️.ts` also add `EnergyDoor` to the type import of line 2 and, in `EnergyModelPatch`, `doors?:EnergyRows<EnergyDoor,number,EnergyDoorPatch>;`.")
RJ = f"{RF}/🔣️.json"
before(RJ, '    "Fenestration": {\n', '    "Door": {"type": "object", "additionalProperties": false, "required": ["id", "name", "surface_id", "construction_id", "area_m2", "height_m", "sill_height_m", "vertices_m"], "properties": {"id": {"type": "integer", "minimum": 0}, "name": {"type": "string"}, "surface_id": {"type": "integer", "minimum": 0}, "construction_id": {"type": "integer", "minimum": 0}, "area_m2": {"type": "number"}, "height_m": {"type": "number"}, "sill_height_m": {"type": "number"}, "vertices_m": {"type": "array", "items": {"type": "array", "items": {"type": "number"}, "minItems": 3, "maxItems": 3}}}},\n    "DoorPatch": {"type": "object", "additionalProperties": false, "required": ["id"], "properties": {"id": {"type": "integer", "minimum": 0}, "name": {"type": "string"}, "surface_id": {"type": "integer", "minimum": 0}, "construction_id": {"type": "integer", "minimum": 0}, "area_m2": {"type": "number"}, "height_m": {"type": "number"}, "sill_height_m": {"type": "number"}, "vertices_m": {"type": "array", "items": {"type": "array", "items": {"type": "number"}, "minItems": 3, "maxItems": 3}}}},\n    "DoorRows": {"type": "object", "additionalProperties": false, "properties": {"removed": {"type": "array", "items": {"type": "object", "additionalProperties": false, "required": ["index", "key"], "properties": {"index": {"type": "integer", "minimum": 0}, "key": {"type": "integer", "minimum": 0}}}}, "inserted": {"type": "array", "items": {"type": "object", "additionalProperties": false, "required": ["index", "row"], "properties": {"index": {"type": "integer", "minimum": 0}, "row": {"$ref": "#/$defs/Door"}}}}, "modified": {"type": "array", "items": {"$ref": "#/$defs/DoorPatch"}}}},\n')
before(RJ, '        "fenestrations": {\n          "$ref": "#/$defs/FenestrationRows"', '        "doors": {\n          "$ref": "#/$defs/DoorRows"\n        },\n')
note("Every committed snapshot document (mutation, snapshot, diff, SQLite and io fixtures, `W/**/🗣️.dsl.semio` assets that spell every collection) gains `\"doors\": []` right after `fenestrations`, by hand, in the same batch as the schema change. The door vectors already have it.")
# endregion

# region M4 crates and aggregate
part("M4. Crates, aggregate, ledger")
note("Record in `📓️mutation-tag-ledger.md`: 950-958 = the nine door kinds (table in `doors-interface.md`); `binaryTag` 320-328. Then `repo dependencies lock`.")
after(f"{W}/Cargo.toml", '    "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🪟️fenestration/📦️packages/🦀️rust",\n', '    "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🚪️door/📦️packages/🦀️rust",\n')
before(f"{W}/Cargo.toml", "[workspace.dependencies.semio-s-artifact-energy-model-mut-fenestration]\n", '[workspace.dependencies.semio-s-artifact-energy-model-mut-door]\npath = "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🚪️door/📦️packages/🦀️rust"\n\n')
DEP = "semio-s-artifact-energy-model-mut-door = { workspace = true }\n"
for manifest in (f"{MU}/📦️packages/🦀️rust/Cargo.toml", f"{MU}/🧱️surface/📦️packages/🦀️rust/Cargo.toml", f"{FX}/📦️packages/🦀️rust/Cargo.toml"):
    before(manifest, "semio-s-artifact-energy-model-mut-fenestration = { workspace = true }\n", DEP)
AG = f"{MU}/🦀️.rs"
after(AG, "extern crate semio_s_artifact_energy_model_mut_fenestration as fenestration_mutations;\n", "extern crate semio_s_artifact_energy_model_mut_door as door_mutations;\n")
after(AG, "    DeleteGasMaterial(crate::window_layer_gas_mutations::DeleteGasMaterial),\n", "".join(f"    {v}(crate::door_mutations::{v}),\n" for _, v, _, _, _ in LEAVES))
note("Door variants go at the END of the enum (before `MoveSelection` if that is mounted in the same batch or later; order in the enum is the binary ordinal, so follow what is already landed).")
after(f"{MU}/🔣️.json", '      "$ref": "https://json.schemas.assets.semio-tech.com/s/energy/model/mutation/delete-gas-material/schema.json"\n    },\n', "".join(f'    {{\n      "$ref": "https://json.schemas.assets.semio-tech.com/s/energy/model/mutation/{k}/schema.json"\n    }},\n' for k, _, _, _, _ in LEAVES))
after(f"{MU}/🟦️.ts", 'from "./🪟️fenestration/🟦️.ts";\n', "import type { " + ", ".join(v for _, v, _, _, _ in LEAVES) + ' } from "./🚪️door/🟦️.ts";\n')
after(f"{MU}/🟦️.ts", "  | DeleteGasMaterial\n", "".join(f"  | {v}\n" for _, v, _, _, _ in LEAVES))
after(f"{MU}/🔗️.graphql", "  | DeleteGasMaterial\n", "".join(f"  | {v}\n" for _, v, _, _, _ in LEAVES))
before(f"{MU}/🔗️.graphql", "type ChangePvSystemTemperatureCoefficient {", "".join(f"type {v} {{ " + " ".join(f"{f}:{TYPES[f][0]}" for f in FIELDS[k]) + " }\n" for k, v, _, _, _ in LEAVES))
PR = f"{MU}/🛰️.proto"
after(PR, "    DeleteGasMaterial delete_gas_material = 940;\n", "".join(f"    {v} {k.replace('-', '_')} = {p};\n" for k, v, _, _, p in LEAVES))
before(PR, "message ChangePvSystemTemperatureCoefficient {", "message Vertex3 { double x = 1; double y = 2; double z = 3; }\n" + "".join(f"message {v} {{ " + " ".join(f"{TYPES[f][1]} {snake(f)} = {i};" for i, f in enumerate(FIELDS[k], 1)) + " }\n" for k, v, _, _, _ in LEAVES))
note("If `Vertex3` (or another three-double message used for polygons) already exists in that proto, use it and drop the added one.")
PT = f"{A}/🚪️io/💾️binary/🧬️mutations/📡️.protocol.semio"
after(PT, "record delete-gas-material tag=312\nfield payload bytes\n", "".join(f"record {k} tag={t}\nfield payload bytes\n" for k, _, _, t, _ in LEAVES))
for grammar in ("📖️.grammar.semio", "📖️mutations.grammar.semio"):
    G = f"{A}/🚪️io/📝️text/🧬️mutations/{grammar}"
    after(G, 'delete-gas-material = "delete-gas-material" "id" "=" NUMBER', "".join(f'\n{k} = "{k}" ' + " ".join(f'"{snake(f).replace("_", "-")}" "=" {TYPES[f][2]}' for f in FIELDS[k]) for k, _, _, _, _ in LEAVES))
note("The two grammars: add each new rule name to the file's mutation alternation as well, wherever `delete-gas-material` is listed there. Vertex rings follow the spelling of `replace-shading-surface-vertices`.")
after(f"{FX}/🦀️.rs", "extern crate semio_s_artifact_energy_model_mut_fenestration as fenestration_mutations;\n", "extern crate semio_s_artifact_energy_model_mut_door as door_mutations;\n")
after(f"{FX}/🏷️kinds/🦀️.rs", '    "delete-gas-material",\n', "".join(f'    "{k}",\n' for k, _, _, _, _ in LEAVES))
after(f"{FX}/🗂️directories/🦀️.rs", '    ("delete-gas-material", "🥂️window-layer/💨️delete-gas"),\n', "".join(f'    ("{k}", "🚪️door/{d}"),\n' for k, _, d, _, _ in LEAVES))
before(f"{FX}/📦️packages/🦀️rust/Cargo.toml", '[[test]]\nname = "enclosure_vectors"\n', '[[test]]\nname = "door_vectors"\npath = "../../../🔬️door/🦀️.rs"\n\n')
note("`🧵️probe-corpus` / `wire_probes()`: add one literal per door variant where the corpus lists the variants.")
# endregion

# region M5 native
part("M5. Native paths: ring rule, host-plane rule for doors, wall deletion, construction deletion")
RU = f"{MU}/✨️derive/🌱️create/🧭️rules/🦀️.rs"
replace(RU, ' "finite-points"=>{let Type::Array(array)=ty', ' "finite-points"|"finite-ring"=>{let Type::Array(array)=ty')
replace(RU, 'quote!(input.get().#field[offset][0].is_finite()&&input.get().#field[offset][1].is_finite()&&input.get().#field[offset][2].is_finite())},', 'let finite=quote!(input.get().#field[offset][0].is_finite()&&input.get().#field[offset][1].is_finite()&&input.get().#field[offset][2].is_finite());if kind=="finite-ring"{quote!(input.get().#field.len()>=3&&#finite)}else{finite}},')
note("`finite-ring` = empty, or at least three finite points. If `kind` is a `String` there, compare `kind.as_str()`.")
DS = f"{MU}/✨️derive/🧬️schema/🔣️.json"
replace(DS, '"finite-points",\n              "ordered-identifiers"', '"finite-points",\n              "finite-ring",\n              "ordered-identifiers"')
replace(DS, '"fenestrations",\n        "adjacency_pairs"\n      ]', '"fenestrations",\n        "doors",\n        "adjacency_pairs"\n      ]')
DV = f"{MU}/✨️derive/🦀️.rs"
replace(DV, 'if row!="StateFenestration"||field!="vertices_m"', 'if (row!="StateFenestration"&&row!="StateDoor")||field!="vertices_m"')
replace(DV, "OriginalFenestrationPlane for #plan{const TOLERANCE", "OriginalFenestrationPlane for #plan{type Row=#snapshot::state::#row;const TOLERANCE")
PL = f"{MU}/🧳️native/🧬️value/🌐️plane/🦀️.rs"
replace(PL, "use crate::snapshot::state::{StateFenestration,StateSurface};", "use crate::snapshot::state::{StateDoor,StateFenestration,StateSurface};\n/// 🕳️ An opening row names the surface whose plane holds its polygon.\npub trait HostedRow:EntityRow+'static{fn host(&self)->&u32;}\nimpl HostedRow for StateFenestration{fn host(&self)->&u32{&self.surface_id.0}}\nimpl HostedRow for StateDoor{fn host(&self)->&u32{&self.surface_id.0}}")
replace(PL, "pub trait OriginalFenestrationPlane:Send+Sync+'static{const TOLERANCE:f64;", "pub trait OriginalFenestrationPlane:Send+Sync+'static{type Row:HostedRow;const TOLERANCE:f64;")
replace(PL, "r:RetainedCloneRef<'_,StateFenestration>)->Result<(),ValueError>{", "r:RetainedCloneRef<'_,S::Row>)->Result<(),ValueError>{")
replace(PL, "OwnedRowValidation<Vec<[f64;3]>,StateFenestration> for", "OwnedRowValidation<Vec<[f64;3]>,S::Row> for")
replace(PL, "r:RetainedCloneRef<'_,StateFenestration>,body:usize,_:u64)", "r:RetainedCloneRef<'_,S::Row>,body:usize,_:u64)")
replace(PL, "r:RetainedCloneRef<'_,StateFenestration>,body:usize,max:u64,", "r:RetainedCloneRef<'_,S::Row>,body:usize,max:u64,")
replace(PL, "r.project(0,|r|&r.surface_id.0)", "r.project(0,|r|r.host())", 2)
note("`EntityRow` comes in through `use super::*`; if not, import it from `crate::snapshot::state::fields`. Re-export `HostedRow` next to `OriginalFenestrationPlane` in `🧳️native/🧬️value/🦀️.rs` only if a caller names it (the derive does not).")

SD = f"{MU}/✨️derive/✂️delete/🧱️surface/🦀️.rs"
replace(SD, 'json!(["fenestrations","adjacency_pairs"])', 'json!(["fenestrations","doors","adjacency_pairs"])')
replace(SD, 'let cascade=diagnostic(&r["diagnostics"],"cascade",c)?;', 'let cascade=diagnostic(&r["diagnostics"],"cascade",c)?;let door=quote::format_ident!("{}Door",plan);let door_spec=quote!(<<crate::CreateDoor as ::semio_s_artifact_energy_model_native_mutations_lifecycle::construction::RowRecreation>::Spec as ::semio_s_artifact_energy_model_native_mutations_lifecycle::construction::RowBirthSpec>);')
replace(SD, "Vertices(crate::ReplaceFenestrationVertices),Pair(crate::ConnectSurfaces)}", "Vertices(crate::ReplaceFenestrationVertices),Door(crate::CreateDoor),Pair(crate::ConnectSurfaces)}\n #[doc(hidden)]pub struct #door;impl ::semio_s_artifact_energy_model_native_mutations_lifecycle::construction::RowBirthSpec for #door{type Payload=#s::state::StateDoor;type Context=usize;type Row=#item;type Fields=#door_spec::Fields;fn validate_context(rank:usize)->Result<(),::semio_framework_value::ValueError>{#door_spec::validate_context(rank)}fn finish(p: ::semio_framework_value::RetainedCloneRef<'_,Self::Payload>,f:<Self::Fields as ::semio_s_artifact_energy_model_native_mutations_lifecycle::construction::RowFieldsPreparation<Self::Payload>>::Fields,rank:usize)->Result<Self::Row,::semio_framework_value::ValueError>{Ok(#item::Door(#door_spec::finish(p,f,rank)?))}}")
replace(SD, "type Vertices=#vertices;const CASCADE", "type Vertices=#vertices;type Door=#door;const CASCADE")
replace(SD, "+From<crate::ReplaceFenestrationVertices>+From<crate::ConnectSurfaces>)", "+From<crate::ReplaceFenestrationVertices>+From<crate::CreateDoor>+From<crate::ConnectSurfaces>)")
replace(SD, "#item::Vertices(p)=>p.into(),#item::Pair(p)=>p.into()}", "#item::Vertices(p)=>p.into(),#item::Door(p)=>p.into(),#item::Pair(p)=>p.into()}")
after(f"{MU}/🧱️surface/🦀️.rs", "pub use fenestration_mutations::{CreateFenestration};\n", "pub use door_mutations::CreateDoor;\n")

SF = f"{MU}/🧳️native-lifecycle/✂️deletion/🧱️surface/🦀️.rs"
replace(SF, "StateFenestration,StateAdjacencyPair,fields::RetainedBranchProjection}", "StateFenestration,StateDoor,StateAdjacencyPair,fields::RetainedBranchProjection}")
after(SF, " type Vertices:RowBirthSpec<Payload=StateFenestration,Context=usize,Row=Self::Inverse>;\n", " type Door:RowBirthSpec<Payload=StateDoor,Context=usize,Row=Self::Inverse>;\n")
replace(SF, " surfaces:Option<Box<CascadeFilter<StateSurface>>>,", " doors:Option<Box<CascadeFilter<StateDoor>>>,next_doors:Held<PersistentList<StateDoor>>,old_doors:Held<PersistentList<StateDoor>>,door_inverse:Option<Box<RowBirthPreparation<S::Door,OwnedRecordForm>>>,\n surfaces:Option<Box<CascadeFilter<StateSurface>>>,")
replace(SF, "custody_impl!(surface_inverse,window_inverse,", "custody_impl!(door_inverse,doors,next_doors,old_doors,surface_inverse,window_inverse,")
replace(SF, "   31=>Ok((nested(self.branch.as_ref().ok_or_else(invalid)?.take_demand()?,", "   33=>Ok((birth::<CascadeFilter<StateDoor>>(),1)),\n   34=>{let(d,w)=self.doors.as_ref().ok_or_else(invalid)?.quote(ge.project(3,|g|&g.doors),nb,max)?;Ok((nested(d,1)?,w))},\n   35=>{let(d,w)=self.doors.as_ref().ok_or_else(invalid)?.take_quote(nb)?;Ok((nested(d,2*size_of::<Option<PersistentList<StateDoor>>>()+2*size_of::<usize>()+1)?,w))},\n   36=>Ok((Cursor::demand(&self.doors,b)?,Cursor::work(&self.doors,b)?)),\n   37=>Ok((nested(RetainedBranchProjection::<Geometry>::exchange_demand::<PersistentList<StateDoor>>(),1)?,1)),\n   31=>Ok((nested(self.branch.as_ref().ok_or_else(invalid)?.take_demand()?,")
replace(SF, "p=step.progress();if self.pairs.is_none(){self.phase=24;}},", "p=step.progress();if self.pairs.is_none(){self.phase=33;}},\n    33=>{self.doors=Some(Box::new(CascadeFilter::new(|r:&StateDoor,k|usize::from(r.surface_id.0==k))));self.phase=34;p=receipt(birth::<CascadeFilter<StateDoor>>());},\n    34=>{let key=self.key;let c=self.doors.as_mut().ok_or_else(invalid)?;let src=ge.project(3,|g|&g.doors);let step=protocol::retained_routed!(self.flight,effect,recover,1,b,max,None,work,|r| c.advance_reply(src,key,nb,max,&mut effect.nested(child(g,1)),r,false),c.advance_reply(src,key,nb,max,&mut effect.nested(child(g,1)),r,true));p=add(step?.progress(),1)?;if c.ready(){self.phase=35;}},\n    35=>{let extra=2*size_of::<Option<PersistentList<StateDoor>>>()+2*size_of::<usize>()+1;let c=self.doors.as_mut().ok_or_else(invalid)?;let(v,paid)=c.take(nb,effect,&mut work)?;p=add(paid,extra)?;if let Some(v)=v{self.count=self.count.checked_add(c.weight()).ok_or_else(invalid)?;self.next_doors.set(v);c.begin_close();self.phase=36;}},\n    36=>{let step=custody::finish(&mut self.flight,&mut self.doors,b,effect,&mut work,recover)?;p=step.progress();if self.doors.is_none(){self.phase=24;}},")
replace(SF, "p=add(c.exchange(|b|&mut b.adjacency_pairs,next_pairs.slot(),old_pairs.slot(),&mut effect.nested(child(g,1)))?.1,1)?;self.phase=29;},", "p=add(c.exchange(|b|&mut b.adjacency_pairs,next_pairs.slot(),old_pairs.slot(),&mut effect.nested(child(g,1)))?.1,1)?;self.phase=37;},\n    37=>{let Self{branch,next_doors,old_doors,..}=self;let c=branch.as_mut().ok_or_else(invalid)?;p=add(c.exchange(|b|&mut b.doors,next_doors.slot(),old_doors.slot(),&mut effect.nested(child(g,1)))?.1,1)?;self.phase=29;},")
note("The guard `self.phase>=99` and the terminal phases 99/100 are unchanged; 33-37 are the unused numbers below them.")
replace(SF, "0=>Ok((scalar(size_of::<StateAdjacencyPair>()+size_of::<StateFenestration>()+", "0=>Ok((scalar(size_of::<StateAdjacencyPair>()+size_of::<StateFenestration>()+size_of::<StateDoor>()+")
replace(SF, "3=>Ok((birth::<RowBirthPreparation<S::Surface,OwnedRecordForm>>(),1)),_=>Err(invalid())},", "3=>Ok((birth::<RowBirthPreparation<S::Surface,OwnedRecordForm>>(),1)),6=>Ok((birth::<RowBirthPreparation<S::Door,OwnedRecordForm>>(),1)),_=>Err(invalid())},")
replace(SF, "    3=>{let(d,w)=self.surface_inverse.as_ref().ok_or_else(invalid)?.quote(", "    6=>{let(d,w)=self.door_inverse.as_ref().ok_or_else(invalid)?.quote(Self::door_of(&self.source,self.inverse_rank)?,nb,max)?;Ok((nested(d,1)?,w))},\n    3=>{let(d,w)=self.surface_inverse.as_ref().ok_or_else(invalid)?.quote(")
replace(SF, "3=>self.surface_inverse.as_ref().ok_or_else(invalid)?.take_quote()?,_=>return Err(invalid())}", "3=>self.surface_inverse.as_ref().ok_or_else(invalid)?.take_quote()?,6=>self.door_inverse.as_ref().ok_or_else(invalid)?.take_quote()?,_=>return Err(invalid())}")
replace(SF, "3=>Ok((Cursor::demand(&self.surface_inverse,b)?,Cursor::work(&self.surface_inverse,b)?)),_=>Err(invalid())},", "3=>Ok((Cursor::demand(&self.surface_inverse,b)?,Cursor::work(&self.surface_inverse,b)?)),6=>Ok((Cursor::demand(&self.door_inverse,b)?,Cursor::work(&self.door_inverse,b)?)),_=>Err(invalid())},")
before(SF, " fn check_body(&self,b:usize)", " fn door_of(source:&Sourced<GeometryAlias>,rank:usize)->Result<RetainedCloneRef<'_,StateDoor>,ValueError>{source.get().ok_or_else(invalid)?.borrow().try_project(rank,|g|g.get().doors.get(rank).ok_or_else(invalid))}\n")
replace(SF, "0=>{if self.inverse_rank==0{self.inverse_mode=1;self.inverse_rank=ge.get().fenestrations.len();}", "0=>{if self.inverse_rank==0{self.inverse_mode=5;self.inverse_rank=ge.get().doors.len();}")
replace(SF, "      1=>{if self.inverse_rank==0{self.inverse_mode=3;", "      5=>{if self.inverse_rank==0{self.inverse_mode=1;self.inverse_rank=ge.get().fenestrations.len();}else{self.inverse_rank-=1;let row=ge.get().doors.get(self.inverse_rank).ok_or_else(invalid)?;if row.surface_id.0==self.key{self.inverse_mode=6;self.inverse_phase=1;}}},\n      1=>{if self.inverse_rank==0{self.inverse_mode=3;")
replace(SF, "3=>self.surface_inverse=Some(Box::new(RowBirthPreparation::with_context(self.rank.ok_or_else(invalid)?))),", "3=>self.surface_inverse=Some(Box::new(RowBirthPreparation::with_context(self.rank.ok_or_else(invalid)?))),6=>self.door_inverse=Some(Box::new(RowBirthPreparation::with_context(self.inverse_rank))),")
replace(SF, "let Self{source,row,vertices_inverse,window_inverse,surface_inverse,", "let Self{source,row,door_inverse,vertices_inverse,window_inverse,surface_inverse,")
replace(SF, "3=>drive!(surface_inverse,row.as_ref().ok_or_else(invalid)?.borrow()?),", "3=>drive!(surface_inverse,row.as_ref().ok_or_else(invalid)?.borrow()?),6=>drive!(door_inverse,Self::door_of(source,rank)?),")
replace(SF, "3=>self.surface_inverse.as_mut().ok_or_else(invalid)?.take(&mut effect.nested(child(g,extra)))?,", "3=>self.surface_inverse.as_mut().ok_or_else(invalid)?.take(&mut effect.nested(child(g,extra)))?,6=>self.door_inverse.as_mut().ok_or_else(invalid)?.take(&mut effect.nested(child(g,extra)))?,")
replace(SF, "3=>self.surface_inverse.as_mut().ok_or_else(invalid)?.begin_close(),_=>{}}", "3=>self.surface_inverse.as_mut().ok_or_else(invalid)?.begin_close(),6=>self.door_inverse.as_mut().ok_or_else(invalid)?.begin_close(),_=>{}}")
replace(SF, "3=>custody::finish(&mut self.flight,&mut self.surface_inverse,b,effect,work,recover)?,", "3=>custody::finish(&mut self.flight,&mut self.surface_inverse,b,effect,work,recover)?,6=>custody::finish(&mut self.flight,&mut self.door_inverse,b,effect,work,recover)?,")
replace(SF, "3=>self.surface_inverse.is_none(),_=>false};", "3=>self.surface_inverse.is_none(),6=>self.door_inverse.is_none(),_=>false};")
replace(SF, "3=>{self.inverse_mode=4;self.inverse_phase=5;},", "3=>{self.inverse_mode=4;self.inverse_phase=5;},6=>{self.inverse_mode=5;self.inverse_phase=0;},")
replace(SF, "surface_inverse:None,window_inverse:None,vertices_inverse:None,", "surface_inverse:None,window_inverse:None,vertices_inverse:None,doors:None,next_doors:Default::default(),old_doors:Default::default(),door_inverse:None,")

SS_ = f"{MU}/🧱️surface/🪚️delete/🧬️schema/🔣️.json"
note(f"In `MU/🧱️surface/🪚️delete/🧬️schema/🔣️.json`: `\"cascade\": [\"fenestrations\", \"doors\", \"adjacency_pairs\"]` and the cascade message `Surface deletion also removed hosted fenestrations, doors and adjacency pairs.` (same key order as the file).")
SDF = f"{MU}/🧱️surface/🪚️delete/🔺️diff/🦀️.rs"
replace(SDF, "AdjacencyPairPatch, FenestrationPatch, ModelPatch", "AdjacencyPairPatch, DoorPatch, FenestrationPatch, ModelPatch")
after(SDF, "    let fenestrations = base.model.fenestrations.iter().filter(|item| item.surface_id == payload.id).count();\n", "    let doors = base.model.doors.iter().filter(|item| item.surface_id == payload.id).count();\n")
after(SDF, "        fenestrations: Rows::<FenestrationPatch>::removing_where(&base.model.fenestrations, |item| item.surface_id == payload.id),\n", "        doors: Rows::<DoorPatch>::removing_where(&base.model.doors, |item| item.surface_id == payload.id),\n")
replace(SDF, "if fenestrations + pairs == 0 {", "if fenestrations + doors + pairs == 0 {")
replace(SDF, '{fenestrations} fenestration(s) and {pairs} adjacency pair(s)', '{fenestrations} fenestration(s), {doors} door(s) and {pairs} adjacency pair(s)')
SIV = f"{MU}/🧱️surface/🪚️delete/↩️inverse/🦀️.rs"
replace(SIV, "+ From<crate::fenestration_geometry_mutations::ReplaceFenestrationVertices>,", "+ From<crate::fenestration_geometry_mutations::ReplaceFenestrationVertices> + From<crate::door_mutations::CreateDoor>,")
before(SIV, "    for (pair_index, pair) in base.model.adjacency_pairs.iter()", "    for (door_index, door) in base.model.doors.iter().enumerate().filter(|(_, item)| item.surface_id == payload.id) {\n        steps.push(crate::door_mutations::create_door(door.id, door.name.clone(), door.surface_id, door.construction_id, door.area_m2, door.height_m, door.sill_height_m, door.vertices_m.clone(), Some(door_index as u32)));\n    }\n")
note("In `MU/🧱️surface/🪚️delete/🧊️reference/🦀️.rs` add `+ From<crate::door_mutations::CreateDoor>` to both `Op:` bound lists (as `CreateFenestration` stands there).")
after(f"{MU}/🧱️surface/🦀️.rs", "extern crate semio_s_artifact_energy_model_mut_fenestration as fenestration_mutations;\n", "extern crate semio_s_artifact_energy_model_mut_door as door_mutations;\n")

CDF = f"{MU}/🏗️construction/🧨️delete/🔺️diff/🦀️.rs"
replace(CDF, "        || base.model.fenestrations.iter().any(|fenestration| fenestration.glazing_construction_id == Some(payload.id)) {", "        || base.model.fenestrations.iter().any(|fenestration| fenestration.glazing_construction_id == Some(payload.id))\n        || base.model.doors.iter().any(|door| door.construction_id == payload.id) {")
replace(CDF, "is still assigned to a surface or fenestration.", "is still assigned to a surface, fenestration or door.")
replace(f"{MU}/🏗️construction/🧨️delete/↩️inverse/🦀️.rs", "if base.model.surfaces.iter().any(|surface| surface.construction_id == payload.id) {", "if base.model.surfaces.iter().any(|surface| surface.construction_id == payload.id) || base.model.doors.iter().any(|door| door.construction_id == payload.id) {")
before(f"{MU}/🏗️construction/🧨️delete/🧬️schema/🔣️.json", '        {\n          "kind": "references",\n          "row": "StateFenestration",', '        {\n          "kind": "references",\n          "row": "StateDoor",\n          "branch": "geometry",\n          "collection": "doors",\n          "field": "construction_id",\n          "storage": "direct"\n        },\n')
note("Adjust the indentation of that block to the file.")
after(f"{MU}/🧪️tests/🔬️surface/🦀️.rs", "    mod tests_cascades_a_window;\n", '    #[path = "../../🧱️surface/🪚️delete/🧪️tests/✅️cascades-a-door/🦀️.rs"]\n    mod tests_cascades_a_door;\n')
after(f"{MU}/🧪️tests/🔬️construction/🦀️.rs", '    #[path = "../../🏗️construction/🧨️delete/🧪️tests/✅️applies/🦀️.rs"]\n    mod tests_applies;\n', '    #[path = "../../🏗️construction/🧨️delete/🧪️tests/⛔️refuses-a-door/🦀️.rs"]\n    mod tests_refuses_a_door;\n')
# endregion

# region M6 move
part("M6. `move-selection` carries doors (after its own mount and its step 2a, which puts doors into `Building::apertures`)")
MK = f"{MU}/🧭️selection/🧮️kernel/🦀️.rs"
after(MK, "    Area(u32, f64),\n", "    DoorPolygon(u32, Vec<P3>),\n    DoorSill(u32, f64),\n    DoorHeight(u32, f64),\n    DoorArea(u32, f64),\n")
before(MK, "    for zone in &before.zones {\n        let (was, now)", """    for new in after.apertures.iter().filter(|opening| opening.authored) {
        let (Some(old), Some(stored)) = (before.aperture(new.id), model.doors.iter().find(|door| door.id.0 == new.id)) else { continue };
        if old.ring == new.ring && old.area == new.area && old.height == new.height && old.sill == new.sill { continue; }
        let held = found.len();
        if (old.area - new.area).abs() > 1e-9 { found.push(Change::DoorArea(new.id, new.area)); }
        if (old.height - new.height).abs() > 1e-9 { found.push(Change::DoorHeight(new.id, new.height)); }
        if (old.sill - new.sill).abs() > 1e-9 { found.push(Change::DoorSill(new.id, new.sill)); }
        if stored.vertices_m != new.ring { found.push(Change::DoorPolygon(new.id, new.ring.clone())); }
        let host = model.surfaces.iter().find(|surface| surface.id == stored.surface_id);
        let restorable = stored.has_valid_properties() && host.is_none_or(|host| crate::engine_geometry::polygon_lies_on_plane(&stored.vertices_m, &host.vertices_m, FENESTRATION_PLANE_TOLERANCE_M));
        if found.len() > held && !restorable { return Err(Rejection::Unrestorable(new.id)); }
    }
""")
MD = f"{MU}/🧭️selection/↔️move/🔺️diff/🦀️.rs"
replace(MD, "use crate::diff::{AdjacencyPairPatch, FenestrationPatch,", "use crate::diff::{AdjacencyPairPatch, DoorPatch, FenestrationPatch,")
after(MD, "    let window = |row: FenestrationPatch| ModelPatch { fenestrations: Rows::modifying(row), ..Default::default() };\n", "    let door = |row: DoorPatch| ModelPatch { doors: Rows::modifying(row), ..Default::default() };\n")
after(MD, "            Change::Area(id, area) => window(FenestrationPatch { area_m2: Some(area), ..FenestrationPatch::of(EntityId(id)) }),\n", "            Change::DoorPolygon(id, ring) => door(DoorPatch { vertices_m: Some(ring), ..DoorPatch::of(EntityId(id)) }),\n            Change::DoorSill(id, sill) => door(DoorPatch { sill_height_m: Some(sill), ..DoorPatch::of(EntityId(id)) }),\n            Change::DoorHeight(id, height) => door(DoorPatch { height_m: Some(height), ..DoorPatch::of(EntityId(id)) }),\n            Change::DoorArea(id, area) => door(DoorPatch { area_m2: Some(area), ..DoorPatch::of(EntityId(id)) }),\n")
MI = f"{MU}/🧭️selection/↔️move/↩️inverse/🦀️.rs"
replace(MI, "        + From<crate::zone_mutations::ChangeZoneVolume>,\n", "        + From<crate::zone_mutations::ChangeZoneVolume>\n        + From<crate::door_mutations::ReplaceDoorVertices>\n        + From<crate::door_mutations::ChangeDoorSillHeight>\n        + From<crate::door_mutations::ChangeDoorHeight>\n        + From<crate::door_mutations::ChangeDoorArea>,\n")
after(MI, "    let window = |id: u32| model.fenestrations.iter().find(|row| row.id.0 == id);\n", "    let door = |id: u32| model.doors.iter().find(|row| row.id.0 == id);\n")
before(MI, "                Change::Unpair(a, b) => {", "                Change::DoorPolygon(id, _) => (3, 0, crate::door_mutations::replace_door_vertices(EntityId(id), door(id)?.vertices_m.clone())),\n                Change::DoorSill(id, _) => (3, 0, crate::door_mutations::change_door_sill_height(EntityId(id), door(id)?.sill_height_m)),\n                Change::DoorHeight(id, _) => (3, 0, crate::door_mutations::change_door_height(EntityId(id), door(id)?.height_m)),\n                Change::DoorArea(id, _) => (3, 0, crate::door_mutations::change_door_area(EntityId(id), door(id)?.area_m2)),\n")
note("The `🧊️reference` bounds of `move-selection` list the same `From` set: add the four door payloads there. `🧭️selection` crate: `extern crate semio_s_artifact_energy_model_mut_door as door_mutations;` and the dependency. Any consumer matching `kernel::Change` exhaustively (live preview, `GeometryRowsPreparation`) gets the four arms.")
# endregion

# region M7 sqlite
part("M7. SQLite snapshot (without it doors are silently lost on export)")
EN = f"{SQ}/🏘️envelope/🦀️.rs"
after(EN, "const SPACE:&[FloatColumn]=&[FloatColumn::Binary64(6)];\n", "const DOOR:&[FloatColumn]=&[FloatColumn::Binary64(7),FloatColumn::Binary64(8),FloatColumn::Binary64(9)];\n")
before(EN, " for(n,v)in m.materials.iter().enumerate(){", ' for(n,v)in m.doors.iter().enumerate(){let parent=emit(p,"energy_door",n,&[i(v.id.0),Cell::Text(&v.name),i(v.surface_id.0),i(v.construction_id.0),Cell::Real(v.area_m2),Cell::Real(v.height_m),Cell::Real(v.sill_height_m)],DOOR)?;vertices(p,"energy_door_vertex",parent,&v.vertices_m)?;}\n')
before(EN, ' for v in r.rows("energy_material",1,13,MATERIAL)?{', ' for v in r.rows("energy_door",1,10,DOOR)?{m.doors.push(Door{id:entity(v,3)?,name:r.text(v,4)?,surface_id:entity(v,5)?,construction_id:entity(v,6)?,area_m2:v.real(7)?,height_m:v.real(8)?,sill_height_m:v.real(9)?,vertices_m:read_vertices(r,"energy_door_vertex",v.rowid)?});}\n')
CE = f"{SQ}/📏️cells/🦀️.rs"
after(CE, '("energy_fenestration_vertex",12),\n', '("energy_door",16),\n("energy_door_vertex",12),\n')
before(CE, ' collection(m,"materials","energy_material",', ' for v in items(member(m,"doors",n)?)?{entity("energy_door",v,&[("id",U32),("name",Text),("surface_id",U32),("construction_id",U32),("area_m2",Float),("height_m",Float),("sill_height_m",Float)],c,n)?;vertices(member(v,"vertices_m",n)?,"energy_door_vertex",c,n)?;}\n')
FLOATS = "".join(f", {f}_ieee754_bits INTEGER NOT NULL, {f}_ieee754_class TEXT NOT NULL" for f in ("area_m2", "height_m", "sill_height_m"))
before(f"{SQ}/🗄️.sql", "CREATE TABLE energy_material (", "CREATE TABLE energy_door (id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES energy_document(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), entity_id INTEGER NOT NULL CHECK(entity_id BETWEEN 0 AND 4294967295), name TEXT NOT NULL, surface_id INTEGER NOT NULL CHECK(surface_id BETWEEN 0 AND 4294967295), construction_id INTEGER NOT NULL CHECK(construction_id BETWEEN 0 AND 4294967295), area_m2 REAL, height_m REAL, sill_height_m REAL" + FLOATS + ");\nCREATE TABLE energy_door_vertex (id INTEGER PRIMARY KEY, door_id INTEGER NOT NULL REFERENCES energy_door(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), x_m REAL, y_m REAL, z_m REAL, x_m_ieee754_bits INTEGER NOT NULL, x_m_ieee754_class TEXT NOT NULL, y_m_ieee754_bits INTEGER NOT NULL, y_m_ieee754_class TEXT NOT NULL, z_m_ieee754_bits INTEGER NOT NULL, z_m_ieee754_class TEXT NOT NULL);\n")
ET = f"{SQ}/🏘️envelope/🟦️.ts"
replace(ET, "const ZONE=columns([5]),", "const DOOR=columns([7,8,9]),ZONE=columns([5]),")
before(ET, " for(let n=0;n<m.fenestrations.length;n++){", ' for(let n=0;n<m.doors.length;n++){const v=m.doors[n]!,parent=await emit(p,"energy_door",n,[uint(v.id),v.name,uint(v.surface_id),uint(v.construction_id),v.area_m2,v.height_m,v.sill_height_m],DOOR,o);await vertices(p,"energy_door_vertex",parent,v.vertices_m,o)}\n')
replace(ET, '|"fenestrations"|"materials"', '|"fenestrations"|"doors"|"materials"')
replace(ET, "fenestrations:[],materials:[]", "fenestrations:[],doors:[],materials:[]")
before(ET, ' for(const v of await r.rows("energy_fenestration",', ' for(const v of await r.rows("energy_door",1n,10,DOOR))m.doors.push({id:v.u(3),name:v.text(4),surface_id:v.u(5),construction_id:v.u(6),area_m2:v.float(7),height_m:v.float(8),sill_height_m:v.float(9),vertices_m:await readVertices(r,"energy_door_vertex",v.rowid,o)});\n')
note("Copy the exact argument list of the `readVertices` call on the `energy_fenestration` line. `⚙️systems/🟦️.ts`: add `|\"doors\"` to the `Omit<EnergyModel,…>` list beside `\"fenestrations\"`. The SQLite cell corpus (`🧪️tests/🧫️fixtures`) gains the two tables with its next regeneration by hand.")
replace(f"{SQ}/⚙️systems/🟦️.ts", '|"fenestrations"|"materials"', '|"fenestrations"|"doors"|"materials"')
# endregion

# region M8 subset test
part("M8. Subset law `mutate-energy-model-1` (second implementation already written)")
note("New, unmounted: `TS/📆️schedules-and-layers/🚪️doors/{🐍️.py,🦀️.rs}`.")
TP = f"{TS}/📆️schedules-and-layers/🐍️.py"
after(TP, 'c2 = _load("mutate_energy_model_1_schedules_glazing", "🧊️glazing-and-materials")\n', 'c3 = _load("mutate_energy_model_1_schedules_doors", "🚪️doors")\n')
after(TP, "    **c2.VECTOR_ROOTS,\n", "    **c3.VECTOR_ROOTS,\n")
after(TP, "    **c2.VOCABULARY,\n", "    **c3.VOCABULARY,\n")
after(TP, "    **c2.EXTRA_INVERT,\n", "    **c3.EXTRA_INVERT,\n")
TR = f"{TS}/🦀️.rs"
after(TR, '#[path = "📆️schedules-and-layers/🦀️.rs"]\nmod schedules;\n', '#[path = "📆️schedules-and-layers/🚪️doors/🦀️.rs"]\nmod doors;\nuse self::doors::DOOR_VECTORS;\n')
replace(TR, ".chain(SCHEDULE_VECTORS)", ".chain(SCHEDULE_VECTORS).chain(DOOR_VECTORS)")
after(f"{TS}/🏷️kinds/🦀️.rs", '    "delete-gas-material",\n', "".join(f'    "{k}",\n' for k, _, _, _, _ in LEAVES))
GOOD = dict(zip([k for k, *_ in LEAVES], ["✅️adds", "✅️removes", "✅️renames", "✅️moves", "✅️glazes", "✅️grows", "✅️raises", "✅️raises", "✅️reshapes"]))
ROWS = "".join(f"      | {k}-{s} | 🚪️door/{d} | {f} |\n" for k, _, d, _, _ in LEAVES for s, f in (("applies", GOOD[k]), ("refuses", "⛔️refuses")))
after(f"{TS}/🥒️.feature", "      | delete-gas-material-refuses | 🥂️window-layer/💨️delete-gas | ⛔️refuses |\n", ROWS, 2)
BP = f"{TS}/🏠️building/🐍️.py"
after(BP, '    windows = [row for row in before["model"]["fenestrations"] if row["surface_id"] == entity_id]\n', '    doors = [row for row in before["model"]["doors"] if row["surface_id"] == entity_id]\n')
after(BP, '    after["model"]["fenestrations"] = [row for row in after["model"]["fenestrations"] if row["surface_id"] != entity_id]\n', '    after["model"]["doors"] = [row for row in after["model"]["doors"] if row["surface_id"] != entity_id]\n')
replace(BP, "    if not windows and not pairs:\n", "    if not windows and not doors and not pairs:\n")
before(BP, '    for pair_index, pair in enumerate(before["model"]["adjacency_pairs"]):\n        if entity_id in (pair["surface_a_id"], pair["surface_b_id"]):\n            steps.append(("connect-surfaces"', '    for door_index, door in enumerate(before["model"]["doors"]):\n        if door["surface_id"] == entity_id:\n            steps.append(("create-door", {"id": door["id"], "name": door["name"], "surfaceId": door["surface_id"], "constructionId": door["construction_id"], "areaM2": door["area_m2"], "heightM": door["height_m"], "sillHeightM": door["sill_height_m"], "verticesM": door["vertices_m"], "index": door_index}))\n')
replace(f"{TS}/🪨️fabric-and-gains/🐍️.py", 'if any(row["construction_id"] == payload["id"] for row in before["model"]["surfaces"]):\n        return unchanged(before), rejected("mutation.target-referenced"', 'if any(row["construction_id"] == payload["id"] for row in before["model"]["surfaces"] + before["model"]["doors"]):\n        return unchanged(before), rejected("mutation.target-referenced"')
note("`A/🔮️oracles/🔣️.json`: one mutation entry per door kind in the shape of `rename-gas-material` (`mutationId`, `sourceMutationDirectoryName` and `mutationDirectoryName` = the leaf folder, scenarios `<kind>-applies` in the `✅️…` folder of the feature rows and `<kind>-refuses` in `⛔️refuses`). The carrier/dsl vocabulary of the adapter (`TS/🐍️.py`) reads collections generically; no edit.")
# endregion


def main():
    failures, out = [], ["\n## Doors (data part; written unmounted, not compiled)\n", "Interface: `doors-interface.md`. Prefixes: `A` model subset, `SC` = `A/🧬️schema`, `MU` = `SC/🧬️mutations`, `SN` = `SC/📸️snapshot`, `ST` = `SN/🧳️state`, `DF` = `SC/🔺️diff`, `SQ` = `A/🚪️io/🪶️sqlite/📸️snapshot`, `SS` = `A/🧵️simulation-session`, `TS` = `A/🧪️tests/🏛️mutate-energy-model-1`, `E` engine, `M` = `E/🔋️model`, `W` = the `🔋️model` artifact folder. Regenerate and re-check anchors: `python3 -I T/🐍️doors-mount.py .`. Mount M1-M5, M7 and M8 as one batch (the enum, fields and fixtures only compile together); M6 after `move-selection` 2a. M3 before \"Doors UI\".\n"]
    texts = {}
    for title, entries in PARTS:
        out.append(f"\n### {title}\n")
        for entry in entries:
            if entry[0] == "note":
                out.append(f"- {entry[1]}\n")
                continue
            op, path, anchor, added, count = entry
            if path not in texts:
                texts[path] = (ROOT / path).read_text()
            found = texts[path].count(anchor)
            short = path
            for prefix, name in SHORT:
                if path.startswith(prefix):
                    short = name + path[len(prefix):]
                    break
            if found != count:
                failures.append(f"{short}: anchor found {found} times, wanted {count}: {anchor[:90]!r}")
            verb = {"after": "after", "before": "before", "replace": "replace"}[op]
            times = f" (all {count})" if count > 1 else ""
            body = f"````\n{anchor.rstrip(chr(10))}\n````\n{'with' if op == 'replace' else 'insert'}:\n````\n{added.strip(chr(10))}\n````\n"
            out.append(f"\n`{short}`: {verb}{times}\n{body}")
    for failure in failures:
        print(failure)
    print(f"{sum(1 for _, entries in PARTS for e in entries if e[0] != 'note')} edits, {len(failures)} anchor problems")
    if failures:
        sys.exit(1)
    if "--append" in sys.argv:
        plan = pathlib.Path(__file__).with_name("mount-plan.md")
        current = plan.read_text()
        if "## Doors (data part" in current:
            sys.exit("the section is already there")
        with plan.open("a") as handle:
            handle.write("".join(out))
        print("appended")


main()
