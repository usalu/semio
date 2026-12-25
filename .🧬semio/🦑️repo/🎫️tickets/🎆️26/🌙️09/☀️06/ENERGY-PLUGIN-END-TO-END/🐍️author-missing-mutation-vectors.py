"""🧫️ Writes the specification vectors of the glazing/gas create and delete kinds (from their Rust leaf scenarios) and of
the nine PV thermal and glazing optics kinds (from their payload schemas), with every expected value stated here rather
than computed by the oracle that is judged against it."""

import copy
import json
from pathlib import Path

ANY = Path(__file__).resolve().parents[7] / "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any"
ROOT = ANY / "🧪️tests/🧫️fixtures/🧬️mutations"


def read(path):
    return json.loads((ROOT / path).read_text("utf-8"))


def write(path, value):
    target = ROOT / path
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(json.dumps(value, ensure_ascii=False, indent=2) + "\n", "utf-8")


def vector(folder, before, mutation, after, diff, outcome):
    for name, value in (("📸️snapshot/⬅️before", before), ("🦠️mutation", mutation), ("📸️snapshot/➡️after", after), ("🔺️diff", diff), ("🎯️outcome", outcome)):
        write(f"{folder}/{name}/🔣️.json", value)


APPLIED = {"status": "applied", "messages": []}


def rejected(code, entity):
    return {"status": "rejected", "code": code, "path": [str(entity)]}


def applies(folder, before, mutation, collection, patch, after):
    vector(f"{folder}/✅️applies", before, mutation, after, {"model": {collection: patch}}, APPLIED)


def refuses(folder, before, mutation, code, entity):
    vector(f"{folder}/⛔️refuses", before, mutation, before, {}, rejected(code, entity))


glazing = read("🥂️window-layer/🟢️rename-glazing/✅️applies/📸️snapshot/⬅️before/🔣️.json")
pv = read("☀️pv-system/🟨️change-area/✅️applies/📸️snapshot/⬅️before/🔣️.json")

OPTICS = {"thickness_m": 0.006, "conductivity_w_m_k": 0.9, "solar_transmittance": 0.6, "solar_reflectance_front": 0.17, "solar_reflectance_back": 0.22, "visible_transmittance": 0.84, "visible_reflectance_front": 0.055, "visible_reflectance_back": 0.078, "infrared_transmittance": 0.0, "infrared_emissivity_front": 0.84, "infrared_emissivity_back": 0.1}
GAS = {"thickness_m": 0.0127, "gas": "Argon"}
CAMEL = {"thickness_m": "thicknessM", "conductivity_w_m_k": "conductivityWMK", "gas": "gas"}


def camel(field):
    if field in CAMEL:
        return CAMEL[field]
    head, *tail = field.split("_")
    return head + "".join(word.title() for word in tail)


for noun, tag, collection, values, create, delete in (
    ("Glazing", "GlazingMaterial", "glazing_materials", OPTICS, "🧊️create-glazing", "🫗️delete-glazing"),
    ("Gas", "GasMaterial", "gas_materials", GAS, "🫧️create-gas", "💨️delete-gas"),
):
    before = copy.deepcopy(glazing)
    before["model"]["glazing_materials"], before["model"]["gas_materials"], before["model"]["constructions"] = [], [], []
    before["model"][collection] = [{"id": 1, "name": "FIRST", **values}, {"id": 2, "name": "SECOND", **values}]

    row = {"id": 3, "name": "THIRD", **values}
    mutation = {"mutation": f"create{tag}", "index": 2, "id": 3, "name": "THIRD", **{camel(k): v for k, v in values.items()}}
    after = copy.deepcopy(before)
    after["model"][collection].append(row)
    applies(f"🥂️window-layer/{create}", before, mutation, collection, {"inserted": [{"index": 2, "row": row}]}, after)
    refuses(f"🥂️window-layer/{create}", before, {**mutation, "id": 1}, "mutation.duplicate-id", 1)

    after = copy.deepcopy(before)
    del after["model"][collection][1]
    applies(f"🥂️window-layer/{delete}", before, {"mutation": f"delete{tag}", "id": 2}, collection, {"removed": [{"index": 1, "key": 2}]}, after)
    layered = copy.deepcopy(before)
    layered["model"]["constructions"] = [{"id": 10, "name": "STACK", "layer_material_ids": [1]}]
    refuses(f"🥂️window-layer/{delete}", layered, {"mutation": f"delete{tag}", "id": 1}, "mutation.target-referenced", 1)


def change(folder, before, collection, tag, key, field, entity, good, bad_payload, code):
    after = copy.deepcopy(before)
    next(row for row in after["model"][collection] if row["id"] == entity)[field] = good
    applies(folder, before, {"mutation": tag, "id": entity, key: good}, collection, {"modified": [{"id": entity, field: good}]}, after)
    refuses(folder, before, {"mutation": tag, **bad_payload}, code, bad_payload["id"])


for folder, field, good in (
    ("🔅️solar-front", "solar_reflectance_front", 0.12),
    ("🔆️solar-back", "solar_reflectance_back", 0.13),
    ("🔎️visible-front", "visible_reflectance_front", 0.11),
    ("🪞️visible-back", "visible_reflectance_back", 0.14),
    ("🌡️infrared-transmittance", "infrared_transmittance", 0.05),
):
    key = camel("new_" + field)
    tag = camel("change_glazing_material_" + field)
    change(f"🥂️window-layer/{folder}", glazing, "glazing_materials", tag, key, field, 1, good, {"id": 1, key: 1.5}, "mutation.invariant")

for folder, tag, key, field, good, bad, code in (
    ("🌡️change-temperature", "changePvSystemTemperatureCoefficient", "newTemperatureCoefficient", "temperature_coefficient", -0.0035, {"id": 999, "newTemperatureCoefficient": -0.0035}, "mutation.target-missing"),
    ("🧊️change-heat-loss", "changePvSystemFaimanHeatLossConstant", "newFaimanHeatLossConstantWM2k", "faiman_heat_loss_constant_w_m2k", 29.0, {"id": 300, "newFaimanHeatLossConstantWM2k": 0.0}, "mutation.invariant"),
    ("💨️change-wind-loss", "changePvSystemFaimanHeatLossWind", "newFaimanHeatLossWindWSM3k", "faiman_heat_loss_wind_w_s_m3k", 0.0, {"id": 300, "newFaimanHeatLossWindWSM3k": -1.0}, "mutation.invariant"),
    ("🏠️change-mounting", "changePvSystemMounting", "newMounting", "mounting", "CloseRoof", {"id": 999, "newMounting": "CloseRoof"}, "mutation.target-missing"),
):
    change(f"☀️pv-system/{folder}", pv, "pv_systems", tag, key, field, 300, good, bad, code)

write("🔋️model/🔢️change-version/⛔️refuses/🎯️outcome/🔣️.json", rejected("mutation.invariant", ""))
