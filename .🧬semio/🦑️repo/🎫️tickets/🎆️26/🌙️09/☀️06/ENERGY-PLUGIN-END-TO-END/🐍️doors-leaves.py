"""🚪️ Writes the `door` mutation group of `s.energy.model` from one table: leaf sources, payload schemas, TypeScript twin,
crate and test sources. Refuses to overwrite a file whose content differs, so hand edits survive.

Run: python3 -I <this file> <repository root>
"""

import json
import pathlib
import sys

ROOT = pathlib.Path(sys.argv[1])
SUBSET = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any"
MUT = f"{SUBSET}/🧬️schema/🧬️mutations"
GROUP = f"{MUT}/🚪️door"
BRANCH = {"row": "StateDoor", "branchType": "ModelGeometryState", "branch": "geometry", "collection": "doors"}


def write(path: str, text: str) -> None:
    target = ROOT / path
    text = text if text.endswith("\n") else text + "\n"
    if target.exists() and target.read_text() != text:
        print("kept (differs):", path)
        return
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(text)


def dump(value) -> str:
    return json.dumps(value, indent=2, ensure_ascii=False)


def camel(name: str) -> str:
    head, *rest = name.split("_")
    return head + "".join(part.capitalize() for part in rest)


def ui(widget, role, en, de, group, order, **extra):
    value = {"widget": widget, "role": role, "label": {"en": en, "de": de}, "group": group, "order": order}
    if widget is None:
        del value["widget"]
    value.update(extra)
    return {"x-semio-ui": value}


def reference(kind, en, de, group, order):
    return {"type": "integer", "minimum": 0, **ui("reference", "target", en, de, group, order, ref={"kind": kind, "domain": "energyModel", "granularity": kind})}


def measure(en, de, unit, group, order, **bound):
    return {"type": "number", **bound, **ui("stepper", "value", en, de, group, order, unit=unit, step=0.01, precision=2)}


RING = [{"type": "array", "maxItems": 0}, {"type": "array", "minItems": 3}]
VERTICES = {"anyOf": RING, "type": "array", "items": {"type": "array", "items": {"type": "number"}, "minItems": 3, "maxItems": 3}, **ui(None, "value", "Vertices", "Eckpunkte", "geometry", 80, description={"en": "Polygon corners in the host surface's plane, at least three; empty derives the rectangle from area, height and sill height.", "de": "Polygonecken in der Ebene der Trägerfläche, mindestens drei; leer leitet das Rechteck aus Fläche, Höhe und Brüstungshöhe ab."})}

FIELDS = {
    "id": ("crate::model::EntityId", "number", None),
    "name": ("String", "string", {"type": "string", "pattern": "[^\\t\\n\\u000B\\f\\r \\u0085\\u00A0\\u1680\\u2000-\\u200A\\u2028\\u2029\\u202F\\u205F\\u3000]", **ui("text", "value", "Name", "Name", "identity", 20)}),
    "surface_id": ("crate::model::EntityId", "number", reference("surface", "Host surface", "Trägerfläche", "assignment", 30)),
    "construction_id": ("crate::model::EntityId", "number", reference("construction", "Construction", "Aufbau", "assignment", 40)),
    "area_m2": ("f64", "number", measure("Area", "Fläche", "m²", "geometry", 50, exclusiveMinimum=0)),
    "height_m": ("f64", "number", measure("Height", "Höhe", "m", "geometry", 60, exclusiveMinimum=0)),
    "sill_height_m": ("f64", "number", measure("Sill height", "Brüstungshöhe", "m", "geometry", 70, minimum=0)),
    "vertices_m": ("Vec<[f64; 3]>", "readonly (readonly [number, number, number])[]", VERTICES),
}

ID_EXISTING = {"type": "integer", "minimum": 0, **ui("reference", "target", "Door", "Tür", "target", 10, ref={"kind": "door", "domain": "energyModel", "granularity": "door"})}


def renamed(name):
    return f"new_{name}"


def labels(en, de):
    return {"en": en, "de": de}


def diagnostics(**extra):
    table = {
        "invalid": ("fatal", "mutation.invariant", "The door violates its authored field bounds."),
        "missing": ("error", "mutation.target-missing", "The addressed door does not exist."),
        "unchanged": ("warning", "mutation.no-op", "The door already carries this value."),
        **extra,
    }
    return {key: {"level": level, "code": code, "message": message} for key, (level, code, message) in table.items()}


CREATE_FIELDS = ["id", "name", "surface_id", "construction_id", "area_m2", "height_m", "sill_height_m", "vertices_m"]

LEAVES = [
    dict(kind="create-door", folder="🛎️create", emoji="🛎️", tag=320, verb="create", record="CreatedDoor", fields=CREATE_FIELDS,
         doc="Adds one door to a host surface; a construction of opaque layers makes it opaque, a glazing stack glazed.", en="Create door", de="Tür erstellen"),
    dict(kind="delete-door", folder="🗝️delete", emoji="🗝️", tag=321, verb="delete", record="DeletedDoor", fields=["id"],
         doc="Removes one door. Nothing references a door, so it neither cascades nor restricts.", en="Delete door", de="Tür löschen"),
    dict(kind="rename-door", folder="🔐️rename", emoji="🔐️", tag=322, verb="rename", record="RenamedDoor", fields=["id", "new_name"],
         doc="Gives one door another name, unique among doors.", en="Rename door", de="Tür umbenennen"),
    dict(kind="change-door-surface", folder="🛗️change-surface", emoji="🛗️", tag=323, verb="change", record="ChangedDoorSurface", fields=["id", "new_surface_id"],
         doc="Moves one door to another host surface.", en="Change door: Host surface", de="Tür: Trägerfläche ändern"),
    dict(kind="change-door-construction", folder="🪜️change-construction", emoji="🪜️", tag=324, verb="change", record="ChangedDoorConstruction", fields=["id", "new_construction_id"],
         doc="Assigns another construction to one door, which also decides whether it is opaque or glazed.", en="Change door: Construction", de="Tür: Aufbau ändern"),
    dict(kind="change-door-area", folder="🚏️change-area", emoji="🚏️", tag=325, verb="change", record="ChangedDoorArea", fields=["id", "new_area_m2"],
         doc="Sets one door's area in square metres.", en="Change door: Area", de="Tür: Fläche ändern"),
    dict(kind="change-door-height", folder="⛩️change-height", emoji="⛩️", tag=326, verb="change", record="ChangedDoorHeight", fields=["id", "new_height_m"],
         doc="Sets one door's head-to-sill height in metres.", en="Change door: Height", de="Tür: Höhe ändern"),
    dict(kind="change-door-sill-height", folder="🕌️change-sill-height", emoji="🕌️", tag=327, verb="change", record="ChangedDoorSillHeight", fields=["id", "new_sill_height_m"],
         doc="Sets the height of one door's sill above the floor of its wall in metres.", en="Change door: Sill height", de="Tür: Brüstungshöhe ändern"),
    dict(kind="replace-door-vertices", folder="🧵️replace-vertices", emoji="🧵️", tag=328, verb="replace", record="ReplacedDoorVertices", fields=["id", "new_vertices_m"],
         doc="Replaces one door's polygon in the plane of its host; an empty polygon derives the rectangle again.", en="Replace door polygon", de="Türpolygon ersetzen"),
]

for leaf in LEAVES:
    leaf["variant"] = "".join(part.capitalize() for part in leaf["kind"].split("-"))
    leaf["snake"] = leaf["kind"].replace("-", "_")


def base_of(field):
    return field.removeprefix("new_")


def operation(leaf):
    kind = leaf["kind"]
    common = {"labels": labels(leaf["en"], leaf["de"]), "semantics": {"verb": leaf["verb"], "entity": "door", "kind": kind, "record": leaf["record"]}}
    if kind == "create-door":
        return {"category": "create-row", **BRANCH, "key": "id", "name": "name", "unique": False, "nameValidation": "nonblank", "inverse": "DeleteDoor", "validationBeforeRank": True, "defaultRank": "id-order", "scalarOrder": "after-rules",
                "rules": [{"input": "surface_id", "kind": "reference", "storage": "direct", "collections": ["Surfaces"], "target": "row"},
                          {"input": "construction_id", "kind": "reference", "storage": "direct", "collections": ["Constructions"], "target": "row"},
                          {"input": "vertices_m", "kind": "finite-ring"}],
                **common,
                "diagnostics": diagnostics(duplicate=("fatal", "mutation.duplicate-id", "A door with this identity already exists."), missing=("error", "mutation.target-missing", "The insertion rank is past the end of the doors."), reference=("error", "mutation.target-missing", "The referenced host surface or construction does not exist."), unchanged=("warning", "mutation.no-op", "The creation makes no change."))}
    if kind == "delete-door":
        return {"category": "delete-row", **BRANCH, "key": "id", "inverse": "CreateDoor", "restriction": "none", **common,
                "diagnostics": diagnostics(referenced=("error", "mutation.target-referenced", "The addressed door is still referenced."), unchanged=("warning", "mutation.no-op", "The removal makes no change."))}
    field = base_of(leaf["fields"][1])
    edit = {**BRANCH, "field": field, "input": leaf["fields"][1], "key": "id", **common}
    if kind == "rename-door":
        return {"category": "name-row", "unique": True, **edit, "diagnostics": diagnostics(invalid=("fatal", "mutation.invariant", "A door name must not be blank."), duplicate=("fatal", "mutation.duplicate-id", "Another door already has this name."))}
    if field in ("surface_id", "construction_id"):
        return {"category": "reference-row", "references": ["Surfaces" if field == "surface_id" else "Constructions"], **edit, "referenceTarget": "key",
                "diagnostics": diagnostics(reference=("error", "mutation.target-missing", "The referenced object does not exist."))}
    if field == "vertices_m":
        return {"category": "owned-row", "validation": "host-plane", **edit,
                "diagnostics": diagnostics(invalid=("fatal", "mutation.invariant", "A door polygon is empty or has at least three finite points."), context=("error", "mutation.target-mismatch", "Every door point must lie in the host surface's plane."))}
    return {"category": "scalar-row", **edit, "diagnostics": diagnostics()}


def payload_schema(leaf):
    kind = leaf["kind"]
    properties = {"mutation": {"const": camel(leaf["snake"])}}
    required = ["mutation"]
    if kind == "create-door":
        properties["index"] = {"type": ["integer", "null"], "minimum": 0, **ui("stepper", "value", "Position", "Position", "order", 5, step=1, precision=0)}
        required.append("index")
        properties["id"] = {"type": "integer", "minimum": 0, **ui("stepper", "value", "ID", "ID", "identity", 10, step=1, precision=0)}
    else:
        properties["id"] = ID_EXISTING
    for name in leaf["fields"]:
        if name != "id":
            entry = dict(FIELDS[base_of(name)][2])
            if kind == "replace-door-vertices":
                entry = dict(VERTICES)
            if name == "new_name":
                entry = {**entry, "minLength": 1}
            properties[camel(name)] = entry
    required += [camel(name) for name in leaf["fields"]]
    schema = {"$schema": "http://json-schema.org/draft-07/schema#", "$id": f"https://json.schemas.assets.semio-tech.com/s/energy/model/mutation/{kind}/schema.json", "title": leaf["variant"], "type": "object", "additionalProperties": False, "required": required, "properties": properties}
    if kind == "create-door":
        schema["x-semio-energy-row-birth"] = {"row": "StateDoor", "recreation": "exact", "fields": [{"field": name, "input": name, "storage": "sealed" if name in ("name", "vertices_m") else "fixed"} for name in CREATE_FIELDS]}
    schema["x-semio-energy-operation"] = operation(leaf)
    return schema


def payload_fields(leaf):
    out = [(name, FIELDS[base_of(name)][0]) for name in leaf["fields"]]
    if leaf["kind"] == "create-door":
        out.append(("index", "Option<u32>"))
    return out


def source(leaf):
    fields = payload_fields(leaf)
    birth = leaf["kind"] == "create-door"
    derives = "Clone, Debug, PartialEq, ToValueDerive, FromValueDerive, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::NativeReceive, semio_s_artifact_energy_model_native_derive::EnergyNativeMutation, "
    derives += "semio_s_artifact_energy_model_native_derive::EnergyNativeRowBirth, " if birth else ""
    derives += "semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree"
    birth_attribute = '#[energy_native_birth(schema="🧬️schema/🔣️.json")]\n' if birth else ""
    members = "".join(f"    pub {name}: {kind},\n" for name, kind in fields)
    arguments = ", ".join(f"{name}: {kind}" for name, kind in fields)
    names = ", ".join(name for name, _ in fields)
    return f'''//! {leaf["emoji"]} Energy model mutation — `{leaf["variant"]}`: {leaf["doc"]}

use semio_framework_value_derive::{{FromValue as FromValueDerive, ToValue as ToValueDerive}};

//#region 🔖️Mutation
/// {leaf["emoji"]} `{leaf["kind"]}` payload. {leaf["doc"]}
#[derive({derives})]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[energy_native(schema="🧬️schema/🔣️.json")]
{birth_attribute}#[value(rename_all = "camelCase")]
#[dsl(keyword = "{leaf["kind"]}")]
pub struct {leaf["variant"]} {{
{members}}}

/// 🏗️ Builder — wraps the payload in whichever dispatch aggregate the caller names.
pub fn {leaf["snake"]}<Op: From<{leaf["variant"]}>>({arguments}) -> Op {{
    {leaf["variant"]} {{ {names} }}.into()
}}
//#endregion 🔖️Mutation
'''


def modifying(change):
    return f"protocol::MutationOutcome::new(EnergyModelDiff::of(ModelPatch {{ doors: Rows::modifying(DoorPatch {{ {change}, ..DoorPatch::of(payload.id) }}), ..Default::default() }}))"


def refuse(severity, code, message):
    return f'return protocol::MutationOutcome::{severity}("{code}", {message}, [payload.id.0.to_string()]);'


MISSING = refuse("error", "mutation.target-missing", 'format!("Door {} does not exist.", payload.id.0)')
FIND = f'''let Some(existing) = base.model.doors.iter().find(|item| item.id == payload.id) else {{
        {MISSING}
    }};'''


def noop(condition, what):
    return f'''if {condition} {{
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Door {{}} already has this {what}.", payload.id.0));
    }}'''


def bound(value, allow_zero):
    return f"!{value}.is_finite() || {value} {'<' if allow_zero else '<='} 0.0"


PAST = """format!("Index {} is past the end of the model's {} doors.", position, base.model.doors.len())"""


TAKEN = r"""format!("Another door is already named \"{}\".", payload.new_name)"""


OFF_PLANE = """format!("Door {}: the polygon must lie in its host surface's plane.", payload.id.0)"""


RING_BROKEN = "!payload.{f}.is_empty() && payload.{f}.len() < 3 || !payload.{f}.iter().flatten().all(|coordinate| coordinate.is_finite())"


def diff_body(leaf):
    kind = leaf["kind"]
    if kind == "create-door":
        return f'''if base.model.doors.iter().any(|item| item.id == payload.id) {{
        {refuse("fatal", "mutation.duplicate-id", 'format!("Door {} already exists.", payload.id.0)')}
    }}
    if payload.name.trim().is_empty() {{
        {refuse("fatal", "mutation.invariant", '"A door name must not be blank."')}
    }}
    if !base.model.surfaces.iter().any(|item| item.id == payload.surface_id) {{
        {refuse("error", "mutation.target-missing", 'format!("Surface {} does not exist.", payload.surface_id.0)')}
    }}
    if !base.model.constructions.iter().any(|item| item.id == payload.construction_id) {{
        {refuse("error", "mutation.target-missing", 'format!("Construction {} does not exist.", payload.construction_id.0)')}
    }}
    if {RING_BROKEN.format(f="vertices_m")} {{
        {refuse("fatal", "mutation.invariant", '"A door polygon is empty or has at least three finite points."')}
    }}
    if {bound("payload.area_m2", False)} || {bound("payload.height_m", False)} || {bound("payload.sill_height_m", True)} {{
        {refuse("fatal", "mutation.invariant", 'format!("Door {} needs a positive area and height and a sill height of zero or more.", payload.id.0)')}
    }}
    let position = payload.index.map_or_else(|| base.model.doors.iter().position(|item| item.id > payload.id).unwrap_or(base.model.doors.len()), |index| index as usize);
    if position > base.model.doors.len() {{
        {refuse("error", "mutation.target-missing", PAST)}
    }}
    protocol::MutationOutcome::new(EnergyModelDiff::of(ModelPatch {{ doors: Rows::inserting(position, crate::model::Door {{ id: payload.id, name: payload.name.clone(), surface_id: payload.surface_id, construction_id: payload.construction_id, area_m2: payload.area_m2, height_m: payload.height_m, sill_height_m: payload.sill_height_m, vertices_m: payload.vertices_m.clone() }}), ..Default::default() }}))'''
    if kind == "delete-door":
        return f'''if !base.model.doors.iter().any(|item| item.id == payload.id) {{
        {MISSING}
    }}
    protocol::MutationOutcome::new(EnergyModelDiff::of(ModelPatch {{ doors: Rows::removing(&base.model.doors, &payload.id), ..Default::default() }}))'''
    new = leaf["fields"][1]
    field = base_of(new)
    if field == "name":
        return f'''{FIND}
    if payload.new_name.trim().is_empty() {{
        {refuse("fatal", "mutation.invariant", '"A door name must not be blank."')}
    }}
    if base.model.doors.iter().any(|item| item.id != payload.id && item.name == payload.new_name) {{
        {refuse("fatal", "mutation.duplicate-id", TAKEN)}
    }}
    {noop("existing.name == payload.new_name", "name")}
    {modifying("name: Some(payload.new_name.clone())")}'''
    if field in ("surface_id", "construction_id"):
        collection, noun = ("surfaces", "Surface") if field == "surface_id" else ("constructions", "Construction")
        return f'''{FIND}
    if !base.model.{collection}.iter().any(|item| item.id == payload.{new}) {{
        {refuse("error", "mutation.target-missing", f'format!("{noun} {{}} does not exist.", payload.{new}.0)')}
    }}
    {noop(f"existing.{field} == payload.{new}", noun.lower())}
    {modifying(f"{field}: Some(payload.{new})")}'''
    if field == "vertices_m":
        return f'''{FIND}
    if {RING_BROKEN.format(f=new)} {{
        {refuse("fatal", "mutation.invariant", '"A door polygon is empty or has at least three finite points."')}
    }}
    if base.model.surfaces.iter().find(|item| item.id == existing.surface_id).is_some_and(|host| !crate::geometry::polygon_lies_on_plane(&payload.{new}, &host.vertices_m, crate::model::FENESTRATION_PLANE_TOLERANCE_M)) {{
        {refuse("error", "mutation.target-mismatch", OFF_PLANE)}
    }}
    {noop(f"existing.vertices_m == payload.{new}", "polygon")}
    {modifying(f"vertices_m: Some(payload.{new}.clone())")}'''
    return f'''{FIND}
    if {bound(f"payload.{new}", field == "sill_height_m")} {{
        {refuse("fatal", "mutation.invariant", f'format!("Door {{}}: the value {{}} is out of bounds.", payload.id.0, payload.{new})')}
    }}
    {noop(f"existing.{field} == payload.{new}", "value")}
    {modifying(f"{field}: Some(payload.{new})")}'''


def diff_source(leaf):
    patch = "" if leaf["kind"] in ("create-door", "delete-door") else "DoorPatch, "
    return f'''//! 🔺️ Sparse diff builder for `{leaf["variant"]}` — the artifact's delta is built straight from the
//! payload and BASE, never by applying and capturing.

use crate::diff::{{ReferenceEnergyModelDiff as EnergyModelDiff, {patch}ModelPatch}};
use crate::diff_patch::{{Rows}};
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Diff
pub fn diff(payload: &super::{leaf["variant"]}, base: &EnergyModelSnapshot) -> protocol::MutationOutcome<EnergyModelDiff> {{
    {diff_body(leaf)}
}}
//#endregion 🔖️Diff
'''


def inverse_source(leaf):
    variant, kind = leaf["variant"], leaf["kind"]
    bounds = f"Op: From<super::{variant}>"
    if kind == "create-door":
        bounds += " + From<crate::DeleteDoor>"
        body = '''let outcome = super::diff::diff(payload, base);
    if outcome.diff() == &Default::default() {
        return Vec::new();
    }
    vec![vocabulary::delete_door(payload.id)]'''
    elif kind == "delete-door":
        bounds += " + From<crate::CreateDoor>"
        body = '''let Some((index, existing)) = base.model.doors.iter().enumerate().find(|(_, item)| item.id == payload.id) else {
        return Vec::new();
    };
    vec![vocabulary::create_door(existing.id, existing.name.clone(), existing.surface_id, existing.construction_id, existing.area_m2, existing.height_m, existing.sill_height_m, existing.vertices_m.clone(), Some(index as u32))]'''
    else:
        field = base_of(leaf["fields"][1])
        old = f"existing.{field}.clone()" if field in ("name", "vertices_m") else f"existing.{field}"
        body = f'''let Some(existing) = base.model.doors.iter().find(|item| item.id == payload.id) else {{
        return Vec::new();
    }};
    if super::diff::diff(payload, base).diff() == &Default::default() {{
        return Vec::new();
    }}
    vec![vocabulary::{leaf["snake"]}(payload.id, {old})]'''
    return f'''//! ↩️ Inverse for `{variant}` — always computed from BASE, never by inverting the delta.

use crate as vocabulary;
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Inverse
/// ↩️ A refused or no-op forward step has nothing to undo, so it answers with no steps at all.
pub fn inverse<Op>(payload: &super::{variant}, base: &EnergyModelSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    {bounds},
{{
    Ok((|| {{
    {body}
    }})())
}}
//#endregion 🔖️Inverse
'''


def reference_source(leaf):
    variant, kind = leaf["variant"], leaf["kind"]
    others = {"create-door": " + From<crate::DeleteDoor>", "delete-door": " + From<crate::CreateDoor>"}.get(kind, "")
    if kind == "create-door":
        english, german, values = 'Create door \\"{}\\"', 'Tür \\"{}\\" erstellen', "self.name"
    elif kind == "delete-door":
        english, german, values = "Delete door {}", "Tür {} löschen", "self.id.0"
    else:
        english, german, values = f"{leaf['en']} ({{}})", f"{leaf['de']} ({{}})", "self.id.0"
    return f'''//! 🧊️ Explicit reference behavior retains its declared concrete cold capabilities.
use super::{variant};
use crate::{{diff::ReferenceEnergyModelDiff as EnergyModelDiff, snapshot::reference::EnergyModelSnapshot}};
impl<Op> protocol::MutationKind<EnergyModelSnapshot, Op> for {variant}
where
    Op: protocol::Mutation<EnergyModelSnapshot, Diff = EnergyModelDiff> + From<{variant}>{others},
{{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor {{ verb: "{leaf["verb"]}", entity: "door", kind: "{kind}", record: "{leaf["record"]}" }};

    fn label(&self) -> semio_ui_locale::LocalizedLabel {{
        semio_ui_locale::LocalizedLabel::native(&format!("{english}", {values}), &format!("{german}", {values}))
    }}

    fn target(&self) -> Vec<String> {{
        vec![self.id.0.to_string()]
    }}
}}

impl<Op> protocol::ColdMutationKind<EnergyModelSnapshot, Op> for {variant}
where
    Op: protocol::ColdMutation<EnergyModelSnapshot, ReferenceDiff = EnergyModelDiff> + From<{variant}>{others},
{{
    fn diff(&self, base: &EnergyModelSnapshot) -> protocol::MutationOutcome<EnergyModelDiff> {{
        super::diff::diff(self, base)
    }}

    fn inverse(&self, base: &EnergyModelSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {{
        super::inverse::inverse(self, base)
    }}
}}
'''


def descriptor(leaf):
    kind = leaf["kind"]
    outcomes = ["applied", "rejected"] if kind in ("create-door", "delete-door") else ["applied", "no-op", "rejected"]
    return {"schemaVersion": 1, "owner": f"{GROUP}/{leaf['folder']}", "semanticKind": kind, "displayName": " ".join(part.capitalize() for part in kind.split("-")), "emoji": leaf["emoji"], "aggregateVariant": leaf["variant"], "payloadSchema": "🧬️schema/🔣️.json", "textOpcode": kind, "binaryTag": leaf["tag"], "invertibility": "explicit-mutation", "diffParticipation": "detect", "outcomeClasses": outcomes, "composition": "atomic", "requiredLanguageSurfaces": ["rust", "json-schema", "text", "binary"]}


def typescript():
    out = ["/** 🧾️ Energy-model mutation payloads of the `door` group: the TypeScript twin of the Rust leaves below `./`, one interface per leaf, wire-tagged by the camelCase variant name. */"]
    for leaf in LEAVES:
        lines = [f"  readonly mutation: \"{camel(leaf['snake'])}\";"]
        for name in leaf["fields"]:
            kind = FIELDS[base_of(name)][1]
            if name == "id":
                kind = "number"
            lines.append(f"  readonly {camel(name)}: {kind};")
        if leaf["kind"] == "create-door":
            lines.append("  readonly index: number | null;")
        out.append(f"/** {leaf['emoji']} `{leaf['kind']}` payload. */\nexport interface {leaf['variant']} {{\n" + "\n".join(lines) + "\n}\n")
    return "\n".join(out)


def modules():
    out = ['''//! 🚪️ Energy model mutation domain `door`: ''' + ", ".join(f"`{leaf['kind']}`" for leaf in LEAVES) + '''

#![allow(async_fn_in_trait)]
#![allow(clippy::too_many_arguments)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_s_artifact_energy_model_diff as diff;
extern crate semio_s_artifact_energy_model_diff_patch as diff_patch;
extern crate semio_s_plugin_energy_engine_geometry as geometry;
extern crate semio_s_plugin_energy_engine_model as model;
extern crate semio_s_artifact_energy_model_snapshot as snapshot;

use crate::diff::ReferenceEnergyModelDiff as EnergyModelDiff;
use crate::snapshot::reference::EnergyModelSnapshot;
''']
    for leaf in LEAVES:
        out.append(f'''#[path = "."]
pub mod {leaf["snake"]} {{
    #[path = "{leaf["folder"]}/🦀️.rs"]
    mod component;
    pub use component::*;
    #[path = "{leaf["folder"]}/🧊️reference/🦀️.rs"]
    mod reference;
    #[path = "{leaf["folder"]}/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "{leaf["folder"]}/↩️inverse/🦀️.rs"]
    pub mod inverse;
}}
''')
    out.append("".join(f"pub use {leaf['snake']}::{{{leaf['snake']}, {leaf['variant']}}};\n" for leaf in LEAVES))
    return "\n".join(out)


CARGO = '''[package]
workspace = "../../../../../../../../.."
name = "semio-s-artifact-energy-model-mut-door"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
description = "Energy model mutation domain door: payloads, builders, diff and inverse of its operations"

[package.metadata.semio]
role = "library"

[lints]
workspace = true

[lib]
path = "../../🦀️.rs"

[dependencies]
semio-framework-value-native-owned = { workspace = true }
semio-framework-value-persistent = { workspace = true }
semio-s-artifact-energy-model-native-mutations = { workspace = true }
semio-s-artifact-energy-model-native-mutations-lifecycle = { workspace = true }
semio-s-artifact-energy-model-native-derive = { workspace = true }
semio-framework-dsl-record = { workspace = true }
semio-framework-dsl-record-derive = { workspace = true }
semio-os-kernel = { workspace = true }
semio-framework-pack-json = { workspace = true }
semio-ui-locale = { workspace = true }
semio-framework-value = { workspace = true }
semio-framework-value-derive = { workspace = true }
semio-s-artifact-energy-model-diff = { workspace = true }
semio-s-artifact-energy-model-diff-patch = { workspace = true }
semio-s-artifact-energy-model-snapshot = { workspace = true }
semio-s-plugin-energy-engine-geometry = { workspace = true }
semio-s-plugin-energy-engine-model = { workspace = true }
'''

for leaf in LEAVES:
    folder = f"{GROUP}/{leaf['folder']}"
    write(f"{folder}/🔣️.json", dump(descriptor(leaf)))
    write(f"{folder}/🧬️schema/🔣️.json", dump(payload_schema(leaf)))
    write(f"{folder}/🦀️.rs", source(leaf))
    write(f"{folder}/🔺️diff/🦀️.rs", diff_source(leaf))
    write(f"{folder}/↩️inverse/🦀️.rs", inverse_source(leaf))
    write(f"{folder}/🧊️reference/🦀️.rs", reference_source(leaf))
write(f"{GROUP}/🦀️.rs", modules())
write(f"{GROUP}/🟦️.ts", typescript())
write(f"{GROUP}/📦️packages/🦀️rust/Cargo.toml", CARGO)
