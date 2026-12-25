"""🚪️ Door kinds: the second implementation of the `door` mutation group, written from its payload schemas."""

from __future__ import annotations

import copy
import math

from mutate_energy_model_1_mutation_vocabulary import applied, no_op, rejected, unchanged


# region 🔖️Fixtures
def _root(leaf, fixture):
    return f"shared://🧬️mutations/🚪️door/{leaf}/{fixture}"


#: 📂 `scenario id -> asset:// root`, mirroring the feature's `Examples` tables.
VECTOR_ROOTS = {
    "create-door-applies": _root("🛎️create", "✅️adds"),
    "create-door-refuses": _root("🛎️create", "⛔️refuses"),
    "delete-door-applies": _root("🗝️delete", "✅️removes"),
    "delete-door-refuses": _root("🗝️delete", "⛔️refuses"),
    "rename-door-applies": _root("🔐️rename", "✅️renames"),
    "rename-door-refuses": _root("🔐️rename", "⛔️refuses"),
    "change-door-surface-applies": _root("🛗️change-surface", "✅️moves"),
    "change-door-surface-refuses": _root("🛗️change-surface", "⛔️refuses"),
    "change-door-construction-applies": _root("🪜️change-construction", "✅️glazes"),
    "change-door-construction-refuses": _root("🪜️change-construction", "⛔️refuses"),
    "change-door-area-applies": _root("🚏️change-area", "✅️grows"),
    "change-door-area-refuses": _root("🚏️change-area", "⛔️refuses"),
    "change-door-height-applies": _root("⛩️change-height", "✅️raises"),
    "change-door-height-refuses": _root("⛩️change-height", "⛔️refuses"),
    "change-door-sill-height-applies": _root("🕌️change-sill-height", "✅️raises"),
    "change-door-sill-height-refuses": _root("🕌️change-sill-height", "⛔️refuses"),
    "replace-door-vertices-applies": _root("🧵️replace-vertices", "✅️reshapes"),
    "replace-door-vertices-refuses": _root("🧵️replace-vertices", "⛔️refuses"),
}
# endregion 🔖️Fixtures


# region 🔖️Vocabulary
FIELDS = {
    "rename-door": ("name", "newName"),
    "change-door-surface": ("surface_id", "newSurfaceId"),
    "change-door-construction": ("construction_id", "newConstructionId"),
    "change-door-area": ("area_m2", "newAreaM2"),
    "change-door-height": ("height_m", "newHeightM"),
    "change-door-sill-height": ("sill_height_m", "newSillHeightM"),
    "replace-door-vertices": ("vertices_m", "newVerticesM"),
}


def _find(before, collection, identifier):
    return next((row for row in before["model"][collection] if row["id"] == identifier), None)


def _refuse(before, code, identifier):
    return unchanged(before), rejected(code, [str(identifier)])


def _ring_is_shaped(ring):
    return (not ring or len(ring) >= 3) and all(math.isfinite(axis) for corner in ring for axis in corner)


def _on_plane(ring, host, tolerance=0.02):
    """📐️ Every point within `tolerance` metres of the host's Newell plane."""
    total = [0.0, 0.0, 0.0]
    for (ax, ay, az), (bx, by, bz) in zip(host, host[1:] + host[:1]):
        total = [total[0] + (ay - by) * (az + bz), total[1] + (az - bz) * (ax + bx), total[2] + (ax - bx) * (ay + by)]
    length = math.hypot(*total)
    if length < 1e-12:
        return True
    return all(abs(sum((point[axis] - host[0][axis]) * total[axis] / length for axis in range(3))) <= tolerance for point in ring)


def create_door(before, payload):
    """🛎️ Adds one door to a host surface."""
    identifier, rows = payload["id"], before["model"]["doors"]
    if _find(before, "doors", identifier) is not None:
        return _refuse(before, "mutation.duplicate-id", identifier)
    if not payload["name"].strip():
        return _refuse(before, "mutation.invariant", identifier)
    if _find(before, "surfaces", payload["surfaceId"]) is None or _find(before, "constructions", payload["constructionId"]) is None:
        return _refuse(before, "mutation.target-missing", identifier)
    if not _ring_is_shaped(payload["verticesM"]) or not (payload["areaM2"] > 0 and payload["heightM"] > 0 and payload["sillHeightM"] >= 0):
        return _refuse(before, "mutation.invariant", identifier)
    index = payload["index"]
    if index is None:
        index = next((position for position, row in enumerate(rows) if row["id"] > identifier), len(rows))
    if index > len(rows):
        return _refuse(before, "mutation.target-missing", identifier)
    after = copy.deepcopy(before)
    after["model"]["doors"].insert(index, {"id": identifier, "name": payload["name"], "surface_id": payload["surfaceId"], "construction_id": payload["constructionId"], "area_m2": payload["areaM2"], "height_m": payload["heightM"], "sill_height_m": payload["sillHeightM"], "vertices_m": payload["verticesM"]})
    return after, applied()


def delete_door(before, payload):
    """🗝️ Removes one door."""
    if _find(before, "doors", payload["id"]) is None:
        return _refuse(before, "mutation.target-missing", payload["id"])
    after = copy.deepcopy(before)
    after["model"]["doors"] = [row for row in after["model"]["doors"] if row["id"] != payload["id"]]
    return after, applied()


def _edit(kind):
    field, key = FIELDS[kind]

    def edit(before, payload):
        identifier, value = payload["id"], payload[key]
        door = _find(before, "doors", identifier)
        if door is None:
            return _refuse(before, "mutation.target-missing", identifier)
        if field == "name":
            if not value.strip():
                return _refuse(before, "mutation.invariant", identifier)
            if any(row["id"] != identifier and row["name"] == value for row in before["model"]["doors"]):
                return _refuse(before, "mutation.duplicate-id", identifier)
        elif field in ("surface_id", "construction_id"):
            if _find(before, "surfaces" if field == "surface_id" else "constructions", value) is None:
                return _refuse(before, "mutation.target-missing", identifier)
        elif field == "vertices_m":
            if not _ring_is_shaped(value):
                return _refuse(before, "mutation.invariant", identifier)
            host = _find(before, "surfaces", door["surface_id"])
            if host is not None and not _on_plane(value, host["vertices_m"]):
                return _refuse(before, "mutation.target-mismatch", identifier)
        elif not (math.isfinite(value) and (value >= 0 if field == "sill_height_m" else value > 0)):
            return _refuse(before, "mutation.invariant", identifier)
        if door[field] == value:
            return unchanged(before), no_op()
        after = copy.deepcopy(before)
        _find(after, "doors", identifier)[field] = value
        return after, applied()

    return edit


def _invert_create_door(before, payload):
    return [("delete-door", {"id": payload["id"]})]


def _invert_delete_door(before, payload):
    index, row = next((index, row) for index, row in enumerate(before["model"]["doors"]) if row["id"] == payload["id"])
    return [("create-door", {"id": row["id"], "name": row["name"], "surfaceId": row["surface_id"], "constructionId": row["construction_id"], "areaM2": row["area_m2"], "heightM": row["height_m"], "sillHeightM": row["sill_height_m"], "verticesM": row["vertices_m"], "index": index})]


def _invert_edit(kind):
    field, key = FIELDS[kind]
    return lambda before, payload: [(kind, {"id": payload["id"], key: _find(before, "doors", payload["id"])[field]})]


VOCABULARY = {"create-door": create_door, "delete-door": delete_door, **{kind: _edit(kind) for kind in FIELDS}}

#: ↩️ Catalog id -> the undo steps that kind owes.
EXTRA_INVERT = {"create-door": _invert_create_door, "delete-door": _invert_delete_door, **{kind: _invert_edit(kind) for kind in FIELDS}}
# endregion 🔖️Vocabulary
