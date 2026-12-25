"""🧊️ Fenestration vertices, glazing and gas material kinds and surface roughness."""

from __future__ import annotations

import copy

from mutate_energy_model_1_mutation_vocabulary import applied, no_op, rejected, unchanged


# region 🔖️Fixtures
#: 📂 `scenario id -> asset:// root`, mirroring the feature's `Examples` tables.
VECTOR_ROOTS = {
    "replace-fenestration-vertices-shapes-a-gable": "shared://🧬️mutations/🪟️fenestration/🔶️replace-vertices/✅️shapes",
    "replace-fenestration-vertices-refuses-a-line": "shared://🧬️mutations/🪟️fenestration/🔶️replace-vertices/⛔️refuses",
    "change-glazing-material-thickness-applies": "shared://🧬️mutations/🥂️window-layer/🔷️change-glazing-thickness/✅️applies",
    "change-glazing-material-thickness-refuses": "shared://🧬️mutations/🥂️window-layer/🔷️change-glazing-thickness/⛔️refuses",
    "change-glazing-material-conductivity-applies": "shared://🧬️mutations/🥂️window-layer/🟠️change-glazing-conductivity/✅️applies",
    "change-glazing-material-conductivity-refuses": "shared://🧬️mutations/🥂️window-layer/🟠️change-glazing-conductivity/⛔️refuses",
    "change-glazing-material-solar-transmittance-applies": "shared://🧬️mutations/🥂️window-layer/🟡️change-glazing-solar-transmittance/✅️applies",
    "change-glazing-material-solar-transmittance-refuses": "shared://🧬️mutations/🥂️window-layer/🟡️change-glazing-solar-transmittance/⛔️refuses",
    "change-glazing-material-visible-transmittance-applies": "shared://🧬️mutations/🥂️window-layer/🥽️glazing-visible-transmittance/✅️applies",
    "change-glazing-material-visible-transmittance-refuses": "shared://🧬️mutations/🥂️window-layer/🥽️glazing-visible-transmittance/⛔️refuses",
    "change-glazing-material-infrared-emissivity-applies": "shared://🧬️mutations/🥂️window-layer/🩻️change-glazing-infrared-emissivity/✅️applies",
    "change-glazing-material-infrared-emissivity-refuses": "shared://🧬️mutations/🥂️window-layer/🩻️change-glazing-infrared-emissivity/⛔️refuses",
    "change-glazing-material-solar-reflectance-front-applies": "shared://🧬️mutations/🥂️window-layer/🔅️solar-front/✅️applies",
    "change-glazing-material-solar-reflectance-front-refuses": "shared://🧬️mutations/🥂️window-layer/🔅️solar-front/⛔️refuses",
    "change-glazing-material-solar-reflectance-back-applies": "shared://🧬️mutations/🥂️window-layer/🔆️solar-back/✅️applies",
    "change-glazing-material-solar-reflectance-back-refuses": "shared://🧬️mutations/🥂️window-layer/🔆️solar-back/⛔️refuses",
    "change-glazing-material-visible-reflectance-front-applies": "shared://🧬️mutations/🥂️window-layer/🔎️visible-front/✅️applies",
    "change-glazing-material-visible-reflectance-front-refuses": "shared://🧬️mutations/🥂️window-layer/🔎️visible-front/⛔️refuses",
    "change-glazing-material-visible-reflectance-back-applies": "shared://🧬️mutations/🥂️window-layer/🪞️visible-back/✅️applies",
    "change-glazing-material-visible-reflectance-back-refuses": "shared://🧬️mutations/🥂️window-layer/🪞️visible-back/⛔️refuses",
    "change-glazing-material-infrared-transmittance-applies": "shared://🧬️mutations/🥂️window-layer/🌡️infrared-transmittance/✅️applies",
    "change-glazing-material-infrared-transmittance-refuses": "shared://🧬️mutations/🥂️window-layer/🌡️infrared-transmittance/⛔️refuses",
    "rename-glazing-material-applies": "shared://🧬️mutations/🥂️window-layer/🟢️rename-glazing/✅️applies",
    "rename-glazing-material-refuses": "shared://🧬️mutations/🥂️window-layer/🟢️rename-glazing/⛔️refuses",
    "change-gas-material-thickness-applies": "shared://🧬️mutations/🥂️window-layer/🟣️change-gas-thickness/✅️applies",
    "change-gas-material-thickness-refuses": "shared://🧬️mutations/🥂️window-layer/🟣️change-gas-thickness/⛔️refuses",
    "change-gas-material-gas-applies": "shared://🧬️mutations/🥂️window-layer/🟤️change-gas-type/✅️applies",
    "change-gas-material-gas-refuses": "shared://🧬️mutations/🥂️window-layer/🟤️change-gas-type/⛔️refuses",
    "rename-gas-material-applies": "shared://🧬️mutations/🥂️window-layer/🔘️rename-gas/✅️applies",
    "rename-gas-material-refuses": "shared://🧬️mutations/🥂️window-layer/🔘️rename-gas/⛔️refuses",
    "create-glazing-material-applies": "shared://🧬️mutations/🥂️window-layer/🧊️create-glazing/✅️applies",
    "create-glazing-material-refuses": "shared://🧬️mutations/🥂️window-layer/🧊️create-glazing/⛔️refuses",
    "delete-glazing-material-applies": "shared://🧬️mutations/🥂️window-layer/🫗️delete-glazing/✅️applies",
    "delete-glazing-material-refuses": "shared://🧬️mutations/🥂️window-layer/🫗️delete-glazing/⛔️refuses",
    "create-gas-material-applies": "shared://🧬️mutations/🥂️window-layer/🫧️create-gas/✅️applies",
    "create-gas-material-refuses": "shared://🧬️mutations/🥂️window-layer/🫧️create-gas/⛔️refuses",
    "delete-gas-material-applies": "shared://🧬️mutations/🥂️window-layer/💨️delete-gas/✅️applies",
    "delete-gas-material-refuses": "shared://🧬️mutations/🥂️window-layer/💨️delete-gas/⛔️refuses",
    "change-material-roughness-applies": "shared://🧬️mutations/🎨️finish/🗻️change-roughness/✅️applies",
    "change-material-roughness-refuses": "shared://🧬️mutations/🎨️finish/🗻️change-roughness/⛔️refuses",
}
# endregion 🔖️Fixtures


# region 🔖️Vocabulary
def replace_fenestration_vertices(before, payload):
    """🔶️ `replace-fenestration-vertices{id,newVerticesM}` — Swaps the aperture's own polygon. An empty ring hands the shape back to the derived area/height/sill rectangle; three or more vertices, planar and in the host surface's plane, ARE the aperture."""
    entity_id, value = payload["id"], payload["newVerticesM"]
    item = next((row for row in before["model"]["fenestrations"] if row["id"] == entity_id), None)
    if item is None:
        return unchanged(before), rejected("mutation.target-missing", [str(entity_id)])
    if value and len(value) < 3:
        return unchanged(before), rejected("mutation.invariant", [str(entity_id)])
    if any(not _finite(axis) for corner in value for axis in corner):
        return unchanged(before), rejected("mutation.invariant", [str(entity_id)])
    host = next((row for row in before["model"]["surfaces"] if row["id"] == item["surface_id"]), None)
    if host is not None and not _on_plane(value, host["vertices_m"]):
        return unchanged(before), rejected("mutation.target-mismatch", [str(entity_id)])
    if item["vertices_m"] == value:
        return unchanged(before), no_op()
    after = copy.deepcopy(before)
    for row in after["model"]["fenestrations"]:
        if row["id"] == entity_id:
            row["vertices_m"] = value
    return after, applied()


def _invert_replace_fenestration_vertices(before, payload):
    item = next(row for row in before["model"]["fenestrations"] if row["id"] == payload["id"])
    return [("replace-fenestration-vertices", {"id": payload["id"], "newVerticesM": item["vertices_m"]})]


def _finite(value):
    """🔢️ True when `value` is a real, finite number (the payload schema admits JSON numbers only)."""
    return isinstance(value, (int, float)) and value == value and value not in (float("inf"), float("-inf"))


def _on_plane(polygon, host, tolerance=1e-3):
    """📐️ True when every vertex of `polygon` sits within `tolerance` metres of `host`'s plane."""
    if len(host) < 3:
        return True
    normal = [0.0, 0.0, 0.0]
    for index, current in enumerate(host):
        following = host[(index + 1) % len(host)]
        normal[0] += (current[1] - following[1]) * (current[2] + following[2])
        normal[1] += (current[2] - following[2]) * (current[0] + following[0])
        normal[2] += (current[0] - following[0]) * (current[1] + following[1])
    length = sum(axis * axis for axis in normal) ** 0.5
    if length <= 1e-12:
        return True
    normal = [axis / length for axis in normal]
    anchor = host[0]
    return all(abs(sum((vertex[axis] - anchor[axis]) * normal[axis] for axis in range(3))) <= tolerance for vertex in polygon)


def _change_glazing_scalar(before, payload, key, field, fraction):
    """🪟️ Shared body of every one-scalar glazing-material change."""
    entity_id, value = payload["id"], payload[key]
    item = next((row for row in before["model"]["glazing_materials"] if row["id"] == entity_id), None)
    if item is None:
        return unchanged(before), rejected("mutation.target-missing", [str(entity_id)])
    admissible = _finite(value) and (0.0 <= value <= 1.0 if fraction else value > 0.0)
    if not admissible:
        return unchanged(before), rejected("mutation.invariant", [str(entity_id)])
    if item[field] == value:
        return unchanged(before), no_op()
    after = copy.deepcopy(before)
    for row in after["model"]["glazing_materials"]:
        if row["id"] == entity_id:
            row[field] = value
    return after, applied()


def _invert_glazing_scalar(before, payload, kind, key, field):
    item = next(row for row in before["model"]["glazing_materials"] if row["id"] == payload["id"])
    return [(kind, {"id": payload["id"], key: item[field]})]


def change_glazing_material_thickness(before, payload):
    """🔷️ `change-glazing-material-thickness{id,newThicknessM}` — Sets pane thickness (m) on one glazing material, addressed by id."""
    return _change_glazing_scalar(before, payload, "newThicknessM", "thickness_m", False)


def _invert_change_glazing_material_thickness(before, payload):
    return _invert_glazing_scalar(before, payload, "change-glazing-material-thickness", "newThicknessM", "thickness_m")


def change_glazing_material_conductivity(before, payload):
    """🟠️ `change-glazing-material-conductivity{id,newConductivityWMK}` — Sets pane conductivity (W/m·K) on one glazing material, addressed by id."""
    return _change_glazing_scalar(before, payload, "newConductivityWMK", "conductivity_w_m_k", False)


def _invert_change_glazing_material_conductivity(before, payload):
    return _invert_glazing_scalar(before, payload, "change-glazing-material-conductivity", "newConductivityWMK", "conductivity_w_m_k")


def change_glazing_material_solar_transmittance(before, payload):
    """🟡️ `change-glazing-material-solar-transmittance{id,newSolarTransmittance}` — Sets normal-incidence solar transmittance on one glazing material, addressed by id."""
    return _change_glazing_scalar(before, payload, "newSolarTransmittance", "solar_transmittance", True)


def _invert_change_glazing_material_solar_transmittance(before, payload):
    return _invert_glazing_scalar(before, payload, "change-glazing-material-solar-transmittance", "newSolarTransmittance", "solar_transmittance")


def change_glazing_material_visible_transmittance(before, payload):
    """🥽️ `change-glazing-material-visible-transmittance{id,newVisibleTransmittance}` — Sets normal-incidence visible transmittance on one glazing material, addressed by id."""
    return _change_glazing_scalar(before, payload, "newVisibleTransmittance", "visible_transmittance", True)


def _invert_change_glazing_material_visible_transmittance(before, payload):
    return _invert_glazing_scalar(before, payload, "change-glazing-material-visible-transmittance", "newVisibleTransmittance", "visible_transmittance")


def change_glazing_material_infrared_emissivity(before, payload):
    """🩻️ `change-glazing-material-infrared-emissivity{id,newInfraredEmissivityFront,newInfraredEmissivityBack}` — Sets both long-wave emissivities of one glazing pane in one step."""
    entity_id = payload["id"]
    front, back = payload["newInfraredEmissivityFront"], payload["newInfraredEmissivityBack"]
    item = next((row for row in before["model"]["glazing_materials"] if row["id"] == entity_id), None)
    if item is None:
        return unchanged(before), rejected("mutation.target-missing", [str(entity_id)])
    if any(not (_finite(value) and 0.0 <= value <= 1.0) for value in (front, back)):
        return unchanged(before), rejected("mutation.invariant", [str(entity_id)])
    if item["infrared_emissivity_front"] == front and item["infrared_emissivity_back"] == back:
        return unchanged(before), no_op()
    after = copy.deepcopy(before)
    for row in after["model"]["glazing_materials"]:
        if row["id"] == entity_id:
            row["infrared_emissivity_front"] = front
            row["infrared_emissivity_back"] = back
    return after, applied()


def _invert_change_glazing_material_infrared_emissivity(before, payload):
    item = next(row for row in before["model"]["glazing_materials"] if row["id"] == payload["id"])
    return [("change-glazing-material-infrared-emissivity", {"id": payload["id"], "newInfraredEmissivityFront": item["infrared_emissivity_front"], "newInfraredEmissivityBack": item["infrared_emissivity_back"]})]


def change_glazing_material_solar_reflectance_front(before, payload):
    """🔅️ `change-glazing-material-solar-reflectance-front{id,newSolarReflectanceFront}` — Sets one optical fraction of one glazing material, addressed by id."""
    return _change_glazing_scalar(before, payload, "newSolarReflectanceFront", "solar_reflectance_front", True)


def _invert_change_glazing_material_solar_reflectance_front(before, payload):
    return _invert_glazing_scalar(before, payload, "change-glazing-material-solar-reflectance-front", "newSolarReflectanceFront", "solar_reflectance_front")


def change_glazing_material_solar_reflectance_back(before, payload):
    """🔆️ `change-glazing-material-solar-reflectance-back{id,newSolarReflectanceBack}` — Sets one optical fraction of one glazing material, addressed by id."""
    return _change_glazing_scalar(before, payload, "newSolarReflectanceBack", "solar_reflectance_back", True)


def _invert_change_glazing_material_solar_reflectance_back(before, payload):
    return _invert_glazing_scalar(before, payload, "change-glazing-material-solar-reflectance-back", "newSolarReflectanceBack", "solar_reflectance_back")


def change_glazing_material_visible_reflectance_front(before, payload):
    """🔎️ `change-glazing-material-visible-reflectance-front{id,newVisibleReflectanceFront}` — Sets one optical fraction of one glazing material, addressed by id."""
    return _change_glazing_scalar(before, payload, "newVisibleReflectanceFront", "visible_reflectance_front", True)


def _invert_change_glazing_material_visible_reflectance_front(before, payload):
    return _invert_glazing_scalar(before, payload, "change-glazing-material-visible-reflectance-front", "newVisibleReflectanceFront", "visible_reflectance_front")


def change_glazing_material_visible_reflectance_back(before, payload):
    """🪞️ `change-glazing-material-visible-reflectance-back{id,newVisibleReflectanceBack}` — Sets one optical fraction of one glazing material, addressed by id."""
    return _change_glazing_scalar(before, payload, "newVisibleReflectanceBack", "visible_reflectance_back", True)


def _invert_change_glazing_material_visible_reflectance_back(before, payload):
    return _invert_glazing_scalar(before, payload, "change-glazing-material-visible-reflectance-back", "newVisibleReflectanceBack", "visible_reflectance_back")


def change_glazing_material_infrared_transmittance(before, payload):
    """🌡️ `change-glazing-material-infrared-transmittance{id,newInfraredTransmittance}` — Sets one optical fraction of one glazing material, addressed by id."""
    return _change_glazing_scalar(before, payload, "newInfraredTransmittance", "infrared_transmittance", True)


def _invert_change_glazing_material_infrared_transmittance(before, payload):
    return _invert_glazing_scalar(before, payload, "change-glazing-material-infrared-transmittance", "newInfraredTransmittance", "infrared_transmittance")


def rename_glazing_material(before, payload):
    """🟢️ `rename-glazing-material{id,newName}` — Renames one glazing material, addressed by id."""
    entity_id, value = payload["id"], payload["newName"]
    item = next((row for row in before["model"]["glazing_materials"] if row["id"] == entity_id), None)
    if item is None:
        return unchanged(before), rejected("mutation.target-missing", [str(entity_id)])
    if not value.strip():
        return unchanged(before), rejected("mutation.invariant", [str(entity_id)])
    if item["name"] == value:
        return unchanged(before), no_op()
    after = copy.deepcopy(before)
    for row in after["model"]["glazing_materials"]:
        if row["id"] == entity_id:
            row["name"] = value
    return after, applied()


def _invert_rename_glazing_material(before, payload):
    item = next(row for row in before["model"]["glazing_materials"] if row["id"] == payload["id"])
    return [("rename-glazing-material", {"id": payload["id"], "newName": item["name"]})]


def change_gas_material_thickness(before, payload):
    """🟣️ `change-gas-material-thickness{id,newThicknessM}` — Sets gap width (m) on one gas material, addressed by id."""
    entity_id, value = payload["id"], payload["newThicknessM"]
    item = next((row for row in before["model"]["gas_materials"] if row["id"] == entity_id), None)
    if item is None:
        return unchanged(before), rejected("mutation.target-missing", [str(entity_id)])
    if not (_finite(value) and value > 0.0):
        return unchanged(before), rejected("mutation.invariant", [str(entity_id)])
    if item["thickness_m"] == value:
        return unchanged(before), no_op()
    after = copy.deepcopy(before)
    for row in after["model"]["gas_materials"]:
        if row["id"] == entity_id:
            row["thickness_m"] = value
    return after, applied()


def _invert_change_gas_material_thickness(before, payload):
    item = next(row for row in before["model"]["gas_materials"] if row["id"] == payload["id"])
    return [("change-gas-material-thickness", {"id": payload["id"], "newThicknessM": item["thickness_m"]})]


def change_gas_material_gas(before, payload):
    """🟤️ `change-gas-material-gas{id,newGas}` — Sets which fill gas occupies one glazing gap, addressed by id."""
    entity_id, value = payload["id"], payload["newGas"]
    item = next((row for row in before["model"]["gas_materials"] if row["id"] == entity_id), None)
    if item is None:
        return unchanged(before), rejected("mutation.target-missing", [str(entity_id)])
    if item["gas"] == value:
        return unchanged(before), no_op()
    after = copy.deepcopy(before)
    for row in after["model"]["gas_materials"]:
        if row["id"] == entity_id:
            row["gas"] = value
    return after, applied()


def _invert_change_gas_material_gas(before, payload):
    item = next(row for row in before["model"]["gas_materials"] if row["id"] == payload["id"])
    return [("change-gas-material-gas", {"id": payload["id"], "newGas": item["gas"]})]


def rename_gas_material(before, payload):
    """🔘️ `rename-gas-material{id,newName}` — Renames one gas material, addressed by id."""
    entity_id, value = payload["id"], payload["newName"]
    item = next((row for row in before["model"]["gas_materials"] if row["id"] == entity_id), None)
    if item is None:
        return unchanged(before), rejected("mutation.target-missing", [str(entity_id)])
    if not value.strip():
        return unchanged(before), rejected("mutation.invariant", [str(entity_id)])
    if item["name"] == value:
        return unchanged(before), no_op()
    after = copy.deepcopy(before)
    for row in after["model"]["gas_materials"]:
        if row["id"] == entity_id:
            row["name"] = value
    return after, applied()


def _invert_rename_gas_material(before, payload):
    item = next(row for row in before["model"]["gas_materials"] if row["id"] == payload["id"])
    return [("rename-gas-material", {"id": payload["id"], "newName": item["name"]})]


def create_glazing_material(before, payload):
    """🧊️ `create-glazing-material{index,…}` — Inserts one glazing pane at a stated position."""
    rows = before["model"]["glazing_materials"]
    if any(row["id"] == payload["id"] for row in rows):
        return unchanged(before), rejected("mutation.duplicate-id", [str(payload["id"])])
    if payload["index"] > len(rows):
        return unchanged(before), rejected("mutation.target-missing", [str(payload["id"])])
    after = copy.deepcopy(before)
    after["model"]["glazing_materials"].insert(payload["index"], {"id": payload["id"], "name": payload["name"], "thickness_m": payload["thicknessM"], "conductivity_w_m_k": payload["conductivityWMK"], "solar_transmittance": payload["solarTransmittance"], "solar_reflectance_front": payload["solarReflectanceFront"], "solar_reflectance_back": payload["solarReflectanceBack"], "visible_transmittance": payload["visibleTransmittance"], "visible_reflectance_front": payload["visibleReflectanceFront"], "visible_reflectance_back": payload["visibleReflectanceBack"], "infrared_transmittance": payload["infraredTransmittance"], "infrared_emissivity_front": payload["infraredEmissivityFront"], "infrared_emissivity_back": payload["infraredEmissivityBack"]})
    return after, applied()


def _invert_create_glazing_material(before, payload):
    """↩️ Creation is undone by deleting exactly the inserted row."""
    return [("delete-glazing-material", {"id": payload["id"]})]


def delete_glazing_material(before, payload):
    """🫗️ `delete-glazing-material{id}` — Removes one glazing pane, refused while a construction names it as a layer."""
    if not any(row["id"] == payload["id"] for row in before["model"]["glazing_materials"]):
        return unchanged(before), rejected("mutation.target-missing", [str(payload["id"])])
    if any(payload["id"] in row["layer_material_ids"] for row in before["model"]["constructions"]):
        return unchanged(before), rejected("mutation.target-referenced", [str(payload["id"])])
    after = copy.deepcopy(before)
    after["model"]["glazing_materials"] = [row for row in after["model"]["glazing_materials"] if row["id"] != payload["id"]]
    return after, applied()


def _invert_delete_glazing_material(before, payload):
    """↩️ Re-creates the removed row at the index it held."""
    index, item = next((position, row) for position, row in enumerate(before["model"]["glazing_materials"]) if row["id"] == payload["id"])
    return [("create-glazing-material", {"index": index, "id": item["id"], "name": item["name"], "thicknessM": item["thickness_m"], "conductivityWMK": item["conductivity_w_m_k"], "solarTransmittance": item["solar_transmittance"], "solarReflectanceFront": item["solar_reflectance_front"], "solarReflectanceBack": item["solar_reflectance_back"], "visibleTransmittance": item["visible_transmittance"], "visibleReflectanceFront": item["visible_reflectance_front"], "visibleReflectanceBack": item["visible_reflectance_back"], "infraredTransmittance": item["infrared_transmittance"], "infraredEmissivityFront": item["infrared_emissivity_front"], "infraredEmissivityBack": item["infrared_emissivity_back"]})]


def create_gas_material(before, payload):
    """🫧️ `create-gas-material{index,…}` — Inserts one gas gap at a stated position."""
    rows = before["model"]["gas_materials"]
    if any(row["id"] == payload["id"] for row in rows):
        return unchanged(before), rejected("mutation.duplicate-id", [str(payload["id"])])
    if payload["index"] > len(rows):
        return unchanged(before), rejected("mutation.target-missing", [str(payload["id"])])
    after = copy.deepcopy(before)
    after["model"]["gas_materials"].insert(payload["index"], {"id": payload["id"], "name": payload["name"], "thickness_m": payload["thicknessM"], "gas": payload["gas"]})
    return after, applied()


def _invert_create_gas_material(before, payload):
    """↩️ Creation is undone by deleting exactly the inserted row."""
    return [("delete-gas-material", {"id": payload["id"]})]


def delete_gas_material(before, payload):
    """💨️ `delete-gas-material{id}` — Removes one gas gap, refused while a construction names it as a layer."""
    if not any(row["id"] == payload["id"] for row in before["model"]["gas_materials"]):
        return unchanged(before), rejected("mutation.target-missing", [str(payload["id"])])
    if any(payload["id"] in row["layer_material_ids"] for row in before["model"]["constructions"]):
        return unchanged(before), rejected("mutation.target-referenced", [str(payload["id"])])
    after = copy.deepcopy(before)
    after["model"]["gas_materials"] = [row for row in after["model"]["gas_materials"] if row["id"] != payload["id"]]
    return after, applied()


def _invert_delete_gas_material(before, payload):
    """↩️ Re-creates the removed row at the index it held."""
    index, item = next((position, row) for position, row in enumerate(before["model"]["gas_materials"]) if row["id"] == payload["id"])
    return [("create-gas-material", {"index": index, "id": item["id"], "name": item["name"], "thicknessM": item["thickness_m"], "gas": item["gas"]})]


def change_material_roughness(before, payload):
    """🗻️ `change-material-roughness{id,newRoughness}` — Sets the surface roughness class of one material, addressed by id."""
    entity_id, value = payload["id"], payload["newRoughness"]
    item = next((row for row in before["model"]["materials"] if row["id"] == entity_id), None)
    if item is None:
        return unchanged(before), rejected("mutation.target-missing", [str(entity_id)])
    if item["roughness"] == value:
        return unchanged(before), no_op()
    after = copy.deepcopy(before)
    for row in after["model"]["materials"]:
        if row["id"] == entity_id:
            row["roughness"] = value
    return after, applied()


def _invert_change_material_roughness(before, payload):
    item = next(row for row in before["model"]["materials"] if row["id"] == payload["id"])
    return [("change-material-roughness", {"id": payload["id"], "newRoughness": item["roughness"]})]


VOCABULARY = {
    "replace-fenestration-vertices": replace_fenestration_vertices,
    "change-glazing-material-thickness": change_glazing_material_thickness,
    "change-glazing-material-conductivity": change_glazing_material_conductivity,
    "change-glazing-material-solar-transmittance": change_glazing_material_solar_transmittance,
    "change-glazing-material-visible-transmittance": change_glazing_material_visible_transmittance,
    "change-glazing-material-infrared-emissivity": change_glazing_material_infrared_emissivity,
    "change-glazing-material-solar-reflectance-front": change_glazing_material_solar_reflectance_front,
    "change-glazing-material-solar-reflectance-back": change_glazing_material_solar_reflectance_back,
    "change-glazing-material-visible-reflectance-front": change_glazing_material_visible_reflectance_front,
    "change-glazing-material-visible-reflectance-back": change_glazing_material_visible_reflectance_back,
    "change-glazing-material-infrared-transmittance": change_glazing_material_infrared_transmittance,
    "rename-glazing-material": rename_glazing_material,
    "change-gas-material-thickness": change_gas_material_thickness,
    "change-gas-material-gas": change_gas_material_gas,
    "rename-gas-material": rename_gas_material,
    "create-glazing-material": create_glazing_material,
    "delete-glazing-material": delete_glazing_material,
    "create-gas-material": create_gas_material,
    "delete-gas-material": delete_gas_material,
    "change-material-roughness": change_material_roughness,
}

#: ↩️ Catalog id -> the undo steps that kind owes, for every kind whose spec row states its own.
EXTRA_INVERT = {
    "replace-fenestration-vertices": _invert_replace_fenestration_vertices,
    "change-glazing-material-thickness": _invert_change_glazing_material_thickness,
    "change-glazing-material-conductivity": _invert_change_glazing_material_conductivity,
    "change-glazing-material-solar-transmittance": _invert_change_glazing_material_solar_transmittance,
    "change-glazing-material-visible-transmittance": _invert_change_glazing_material_visible_transmittance,
    "change-glazing-material-infrared-emissivity": _invert_change_glazing_material_infrared_emissivity,
    "change-glazing-material-solar-reflectance-front": _invert_change_glazing_material_solar_reflectance_front,
    "change-glazing-material-solar-reflectance-back": _invert_change_glazing_material_solar_reflectance_back,
    "change-glazing-material-visible-reflectance-front": _invert_change_glazing_material_visible_reflectance_front,
    "change-glazing-material-visible-reflectance-back": _invert_change_glazing_material_visible_reflectance_back,
    "change-glazing-material-infrared-transmittance": _invert_change_glazing_material_infrared_transmittance,
    "rename-glazing-material": _invert_rename_glazing_material,
    "change-gas-material-thickness": _invert_change_gas_material_thickness,
    "change-gas-material-gas": _invert_change_gas_material_gas,
    "rename-gas-material": _invert_rename_gas_material,
    "create-glazing-material": _invert_create_glazing_material,
    "delete-glazing-material": _invert_delete_glazing_material,
    "create-gas-material": _invert_create_gas_material,
    "delete-gas-material": _invert_delete_gas_material,
    "change-material-roughness": _invert_change_material_roughness,
}
# endregion 🔖️Vocabulary
