"""🚪️ Judges the committed language-neutral door vectors with the Python second implementation of the `door` group
(the adapter beside `mutate-energy-model-1`), deriving each diff from the two documents.

python3 -I <this file> <repository root>           check every door vector (exit 1 on any difference)
python3 -I <this file> <repository root> --write   write vectors and Rust law files that do not exist yet
"""

import copy
import importlib.util
import json
import pathlib
import sys

ROOT = pathlib.Path(sys.argv[1])
WRITE = "--write" in sys.argv
SUBSET = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any"
FIXTURES = ROOT / SUBSET / "🧪️tests/🧫️fixtures/🧬️mutations"
LEAVES = ROOT / SUBSET / "🧬️schema/🧬️mutations"
TEMPLATE = FIXTURES / "🪟️fenestration/🪟️create/✅️adds/📸️snapshot/⬅️before/🔣️.json"

WALL = [[0.0, 0.0, 0.0], [8.0, 0.0, 0.0], [8.0, 0.0, 2.7], [0.0, 0.0, 2.7]]
RING = [[1.0, 0.0, 0.0], [1.9, 0.0, 0.0], [1.9, 0.0, 2.1], [1.0, 0.0, 2.1]]
NARROW = [[1.0, 0.0, 0.0], [1.8, 0.0, 0.0], [1.8, 0.0, 2.0], [1.0, 0.0, 2.0]]
OFF_PLANE = [[1.0, 0.5, 0.0], [1.9, 0.5, 0.0], [1.9, 0.5, 2.1]]


# region Scenario
def wall(identifier, name):
    return {"id": identifier, "name": name, "zone_id": 1, "class": "ExteriorWall", "vertices_m": copy.deepcopy(WALL), "construction_id": 2, "outside_boundary_condition": "OutdoorAir", "sun_exposed": True, "wind_exposed": True, "multiplier": 1}


def door(identifier=7, name="DOOR SOUTH", surface=3, construction=2, ring=None):
    return {"id": identifier, "name": name, "surface_id": surface, "construction_id": construction, "area_m2": 1.89, "height_m": 2.1, "sill_height_m": 0.0, "vertices_m": copy.deepcopy(ring or [])}


def document(doors, extra_construction=False):
    snapshot = json.loads(TEMPLATE.read_text())
    model = {}
    for key, value in snapshot["model"].items():
        model[key] = value
        if key == "fenestrations":
            model["doors"] = copy.deepcopy(doors)
    model["surfaces"] = [wall(3, "WALL SOUTH"), wall(4, "WALL NORTH")]
    model["materials"] = [{"id": 1, "name": "PLASTERBOARD", "roughness": "MediumRough", "thickness_m": 0.012, "conductivity_w_m_k": 0.16, "density_kg_m3": 950.0, "specific_heat_j_kg_k": 840.0, "thermal_absorptance": 0.9, "solar_absorptance": 0.6, "visible_absorptance": 0.6}]
    model["glazing_materials"] = [{"id": 5, "name": "PANE", "thickness_m": 0.003, "conductivity_w_m_k": 1.06, "solar_transmittance": 0.837, "solar_reflectance_front": 0.075, "solar_reflectance_back": 0.075, "visible_transmittance": 0.898, "visible_reflectance_front": 0.081, "visible_reflectance_back": 0.081, "infrared_transmittance": 0.0, "infrared_emissivity_front": 0.84, "infrared_emissivity_back": 0.84}]
    model["constructions"] = [{"id": 2, "name": "SOLID", "layer_material_ids": [1]}, {"id": 6, "name": "GLASS", "layer_material_ids": [5]}]
    if extra_construction:
        model["constructions"].append({"id": 8, "name": "DOOR LEAF", "layer_material_ids": [1]})
    snapshot["model"] = model
    return snapshot


RUST_MODEL = """    let mut model = crate::model::Model {{ name: "BESTEST 600".into(), ..crate::model::Model::default() }};
    model.zones.push(zone(1, "ZONE ONE"));
    model.surfaces.push(fixtures::surface(3, "WALL SOUTH", 1, 2));
    model.surfaces.push(fixtures::surface(4, "WALL NORTH", 1, 2));
    model.materials.push(fixtures::material(1, "PLASTERBOARD"));
    model.glazing_materials.push(fixtures::glazing_material(5, "PANE"));
    model.constructions.push(fixtures::construction(2, "SOLID", 1));
    model.constructions.push(fixtures::construction(6, "GLASS", 5));
{extra}"""


def rust_value(value):
    return "vec![" + ", ".join("[" + ", ".join(repr(x) for x in point) + "]" for point in value) + "]"


def rust_door(row):
    ring = rust_value(row["vertices_m"]) if row["vertices_m"] else "Vec::new()"
    return f'crate::model::Door {{ id: crate::model::EntityId({row["id"]}), name: "{row["name"]}".into(), surface_id: crate::model::EntityId({row["surface_id"]}), construction_id: crate::model::EntityId({row["construction_id"]}), area_m2: {row["area_m2"]}, height_m: {row["height_m"]}, sill_height_m: {row["sill_height_m"]}, vertices_m: {ring} }}'


# endregion Scenario


# region Second implementation
def load(alias, path):
    spec = importlib.util.spec_from_file_location(alias, path)
    module = importlib.util.module_from_spec(spec)
    sys.modules[alias] = module
    spec.loader.exec_module(module)
    return module


ADAPTERS = ROOT / SUBSET / "🧪️tests/🏛️mutate-energy-model-1"
load("mutate_energy_model_1_mutation_vocabulary", ADAPTERS / "🧱️mutation-vocabulary/🐍️.py")
DOORS = load("mutate_energy_model_1_schedules_doors", ADAPTERS / "📆️schedules-and-layers/🚪️doors/🐍️.py")


def slug(mutation):
    return "".join("-" + c.lower() if c.isupper() else c for c in mutation["mutation"])


def cascade(before, mutation):
    """The two other groups' kinds that doors change: surface deletion takes them, construction deletion is held by them."""
    model, identifier = before["model"], mutation["id"]
    after = copy.deepcopy(before)
    if mutation["mutation"] == "deleteConstruction":
        if any(row["construction_id"] == identifier for row in model["surfaces"] + model["doors"]):
            return after, {"status": "rejected", "code": "mutation.target-referenced", "path": [str(identifier)]}
        after["model"]["constructions"] = [row for row in model["constructions"] if row["id"] != identifier]
        return after, {"status": "applied", "messages": []}
    after["model"]["surfaces"] = [row for row in model["surfaces"] if row["id"] != identifier]
    count = 0
    for collection in ("fenestrations", "doors"):
        after["model"][collection] = [row for row in model[collection] if row["surface_id"] != identifier]
        count += len(model[collection]) - len(after["model"][collection])
    return after, {"status": "applied", "messages": [{"level": "info", "code": "mutation.cascade"}] if count else []}


def difference(before, after):
    """The sparse diff between two snapshots, read off the documents alone."""
    changed = {}
    for collection, rows in before["model"].items():
        new = after["model"][collection]
        if rows == new:
            continue
        old_ids, new_ids = [row["id"] for row in rows], [row["id"] for row in new]
        entry = {}
        removed = [{"index": index, "key": key} for index, key in enumerate(old_ids) if key not in new_ids]
        inserted = [{"index": index, "row": row} for index, row in enumerate(new) if row["id"] not in old_ids]
        modified = [{"id": row["id"], **{field: value for field, value in row.items() if rows[old_ids.index(row["id"])][field] != value}} for row in new if row["id"] in old_ids and rows[old_ids.index(row["id"])] != row]
        for name, value in (("removed", removed), ("inserted", inserted), ("modified", modified)):
            if value:
                entry[name] = value
        changed[collection] = entry
    return {"model": changed} if changed else {}


def evaluate(before, mutation):
    kind = slug(mutation)
    after, outcome = DOORS.VOCABULARY[kind](before, mutation) if kind in DOORS.VOCABULARY else cascade(before, mutation)
    return after, difference(before, after), outcome


def undo(before, mutation):
    """The snapshot reached by applying the mutation and then its inverse; None for the other groups' kinds."""
    kind = slug(mutation)
    if kind not in DOORS.VOCABULARY:
        return None
    snapshot, outcome = DOORS.VOCABULARY[kind](before, mutation)
    if outcome["status"] != "applied":
        return None
    for step, payload in DOORS.EXTRA_INVERT[kind](before, mutation):
        snapshot, _ = DOORS.VOCABULARY[step](snapshot, payload)
    return snapshot


# endregion Second implementation


# region Cases
def edit(kind, **payload):
    return {"mutation": kind, "id": payload.pop("id", 7), **payload}


def create(identifier, name, surface, construction, ring):
    return {"mutation": "createDoor", "id": identifier, "name": name, "surfaceId": surface, "constructionId": construction, "areaM2": 1.89, "heightM": 2.1, "sillHeightM": 0.0, "verticesM": ring, "index": None}


def opt(value):
    return "None" if value is None else f"Some({value})"


def builder(mutation):
    kind = mutation["mutation"]
    ident = f"crate::model::EntityId({mutation['id']})"
    if kind == "createDoor":
        ring = rust_value(mutation["verticesM"]) if mutation["verticesM"] else "Vec::new()"
        return f'super::create_door({ident}, "{mutation["name"]}".into(), crate::model::EntityId({mutation["surfaceId"]}), crate::model::EntityId({mutation["constructionId"]}), {mutation["areaM2"]}, {mutation["heightM"]}, {mutation["sillHeightM"]}, {ring}, {opt(mutation["index"])})'
    name = "".join("_" + c.lower() if c.isupper() else c for c in kind)
    arguments = [ident]
    for key, value in mutation.items():
        if key in ("mutation", "id"):
            continue
        if key == "newName":
            arguments.append(f'"{value}".into()')
        elif key in ("newSurfaceId", "newConstructionId"):
            arguments.append(f"crate::model::EntityId({value})")
        elif key == "newVerticesM":
            arguments.append(rust_value(value) if value else "Vec::new()")
        else:
            arguments.append(repr(value))
    return f"super::{name}({', '.join(arguments)})"


ONE = [door()]
SHAPED = [door(ring=RING)]
CASES = [
    ("create-door", "🚪️door/🛎️create", "✅️adds", "adds an opaque door", [], create(7, "DOOR SOUTH", 3, 2, [])),
    ("create-door", "🚪️door/🛎️create", "✅️adds-glazed", "adds a glazed door with its own polygon", [], create(7, "DOOR SOUTH", 3, 6, RING)),
    ("create-door", "🚪️door/🛎️create", "⛔️refuses", "refuses an absent host surface", [], create(7, "DOOR SOUTH", 9, 2, [])),
    ("delete-door", "🚪️door/🗝️delete", "✅️removes", "removes the first of two doors", [door(), door(9, "DOOR NORTH", 4)], edit("deleteDoor")),
    ("delete-door", "🚪️door/🗝️delete", "⛔️refuses", "refuses an absent door", ONE, edit("deleteDoor", id=8)),
    ("rename-door", "🚪️door/🔐️rename", "✅️renames", "renames the door", ONE, edit("renameDoor", newName="ENTRANCE")),
    ("rename-door", "🚪️door/🔐️rename", "⛔️refuses", "refuses a name another door has", [door(), door(9, "DOOR NORTH", 4)], edit("renameDoor", newName="DOOR NORTH")),
    ("rename-door", "🚪️door/🔐️rename", "⏸️keeps", "keeps the same name", ONE, edit("renameDoor", newName="DOOR SOUTH")),
    ("change-door-surface", "🚪️door/🛗️change-surface", "✅️moves", "moves the door to the other wall", ONE, edit("changeDoorSurface", newSurfaceId=4)),
    ("change-door-surface", "🚪️door/🛗️change-surface", "⛔️refuses", "refuses an absent surface", ONE, edit("changeDoorSurface", newSurfaceId=9)),
    ("change-door-surface", "🚪️door/🛗️change-surface", "⏸️keeps", "keeps the same wall", ONE, edit("changeDoorSurface", newSurfaceId=3)),
    ("change-door-construction", "🚪️door/🪜️change-construction", "✅️glazes", "turns the door into a glazed one", ONE, edit("changeDoorConstruction", newConstructionId=6)),
    ("change-door-construction", "🚪️door/🪜️change-construction", "⛔️refuses", "refuses an absent construction", ONE, edit("changeDoorConstruction", newConstructionId=9)),
    ("change-door-construction", "🚪️door/🪜️change-construction", "⏸️keeps", "keeps the same construction", ONE, edit("changeDoorConstruction", newConstructionId=2)),
    ("change-door-area", "🚪️door/🚏️change-area", "✅️grows", "enlarges the door", ONE, edit("changeDoorArea", newAreaM2=2.31)),
    ("change-door-area", "🚪️door/🚏️change-area", "⛔️refuses", "refuses a door without area", ONE, edit("changeDoorArea", newAreaM2=0.0)),
    ("change-door-area", "🚪️door/🚏️change-area", "⏸️keeps", "keeps the same area", ONE, edit("changeDoorArea", newAreaM2=1.89)),
    ("change-door-height", "🚪️door/⛩️change-height", "✅️raises", "raises the door", ONE, edit("changeDoorHeight", newHeightM=2.4)),
    ("change-door-height", "🚪️door/⛩️change-height", "⛔️refuses", "refuses a door without height", ONE, edit("changeDoorHeight", newHeightM=0.0)),
    ("change-door-height", "🚪️door/⛩️change-height", "⏸️keeps", "keeps the same height", ONE, edit("changeDoorHeight", newHeightM=2.1)),
    ("change-door-sill-height", "🚪️door/🕌️change-sill-height", "✅️raises", "raises the sill", ONE, edit("changeDoorSillHeight", newSillHeightM=0.15)),
    ("change-door-sill-height", "🚪️door/🕌️change-sill-height", "⛔️refuses", "refuses a sill below the floor", ONE, edit("changeDoorSillHeight", newSillHeightM=-0.1)),
    ("change-door-sill-height", "🚪️door/🕌️change-sill-height", "⏸️keeps", "keeps the same sill", ONE, edit("changeDoorSillHeight", newSillHeightM=0.0)),
    ("replace-door-vertices", "🚪️door/🧵️replace-vertices", "✅️reshapes", "narrows the polygon", SHAPED, edit("replaceDoorVertices", newVerticesM=NARROW)),
    ("replace-door-vertices", "🚪️door/🧵️replace-vertices", "⛔️refuses", "refuses a polygon beside the wall", SHAPED, edit("replaceDoorVertices", newVerticesM=OFF_PLANE)),
    ("replace-door-vertices", "🚪️door/🧵️replace-vertices", "⏸️keeps", "keeps the same polygon", SHAPED, edit("replaceDoorVertices", newVerticesM=RING)),
    ("delete-surface", "🧱️surface/🪚️delete", "✅️cascades-a-door", "takes the wall's door with it", SHAPED, edit("deleteSurface", id=3)),
    ("delete-construction", "🏗️construction/🧨️delete", "⛔️refuses-a-door", "refuses a construction a door uses", [door(construction=8)], edit("deleteConstruction", id=8)),
]
# endregion Cases

LAWS = [("writes_the_committed_vector_when_requested", "write_when_requested"), ("forward_reaches_the_committed_after_snapshot", "assert_forward"), ("inverse_restores_the_committed_before_snapshot", "assert_inverse"), ("committed_documents_are_canonical", "assert_canonical"), ("declared_outcome_holds", "assert_outcome"), ("produces_the_committed_diff", "assert_diff"), ("committed_diff_is_canonical", "assert_diff_canonical"), ("committed_diff_alone_carries_before_to_after", "assert_diff_applies"), ("inverse_diffs_sum_to_the_negative_diff", "assert_inverse_sum")]


def rust_case(kind, directory, case, title, doors, mutation):
    extra = "".join(f"    model.doors.push({rust_door(item)});\n" for item in doors)
    if kind == "delete-construction":
        extra = '    model.constructions.push(fixtures::construction(8, "DOOR LEAF", 1));\n' + extra
    call = builder(mutation)
    tests = "".join(f"\n#[semio_framework_async_macros::async_test]\nasync fn {name}() {{\n    fixtures::{law}(&case());\n}}\n" for name, law in LAWS)
    tests += "".join(f"\n#[semio_framework_async_macros::async_test]\nasync fn {name}() {{\n    fixtures::{law}(&case()).await;\n}}\n" for name, law in [("semantic_descriptor_and_inverse_are_complete", "assert_semantics"), ("inverse_and_absorb_laws_hold", "assert_laws")])
    return f'''//! 🧪️ `{kind}` fixture — `{case}`: {title}.
//!
//! The committed `(before, mutation, after, diff, outcome)` vector beside the suite is the specification; the
//! independent Python implementation of the door ticket produced it.

use crate::fixtures::{{self, snapshot, zone, Case}};
use crate::mutations::EnergyModelMutation;
use crate::snapshot::reference::EnergyModelSnapshot;

fn scenario() -> (EnergyModelSnapshot, EnergyModelMutation) {{
{RUST_MODEL.format(extra=extra)}    (snapshot(model), {call})
}}

fn case() -> Case {{
    Case::load("{kind}", "{directory}/{case}", scenario)
}}
{tests}'''


PARTS = {"before": "📸️snapshot/⬅️before", "after": "📸️snapshot/➡️after", "mutation": "🦠️mutation", "diff": "🔺️diff", "outcome": "🎯️outcome"}


def main():
    failures = []
    for kind, directory, case, title, doors, mutation in CASES:
        before = document(doors, kind == "delete-construction")
        after, diff, outcome = evaluate(before, mutation)
        expected = {"before": before, "after": after, "mutation": mutation, "diff": diff, "outcome": outcome}
        wanted = "⛔️" if outcome["status"] == "rejected" else "⏸️" if outcome["status"] == "no-op" else "✅️"
        if not case.startswith(wanted):
            failures.append(f"{directory}/{case}: the second implementation answers {outcome}")
        for name, part in PARTS.items():
            path = FIXTURES / directory / case / part / "🔣️.json"
            if not path.exists():
                if not WRITE:
                    failures.append(f"missing {path}")
                    continue
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(json.dumps(expected[name], indent=2, ensure_ascii=False) + "\n")
            if json.loads(path.read_text()) != expected[name]:
                failures.append(f"differs: {directory}/{case}/{part}")
        restored = undo(before, mutation)
        if restored is not None and restored != before:
            failures.append(f"{directory}/{case}: the inverse does not restore the before snapshot")
        source = LEAVES / directory / "🧪️tests" / case / "🦀️.rs"
        if not source.exists():
            if WRITE:
                source.parent.mkdir(parents=True, exist_ok=True)
                source.write_text(rust_case(kind, directory, case, title, doors, mutation))
            else:
                failures.append(f"missing {source}")
    for failure in failures:
        print(failure)
    print(f"{len(CASES)} vectors, {len(failures)} problems")
    sys.exit(1 if failures else 0)


main()
