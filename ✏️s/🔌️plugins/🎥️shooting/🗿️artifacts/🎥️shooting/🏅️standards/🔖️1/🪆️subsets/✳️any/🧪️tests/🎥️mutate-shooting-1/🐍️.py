"""🐍️ `s.shooting.shooting`'s second, independent implementation of its own 31-kind mutation
vocabulary.

`s.shooting.shooting` is a semio-NATIVE render-scene document — its `shooting.shooting.dsl` grammar,
with its typed table columns and `deg`-suffixed angle literals, is defined by this repository alone.
This subset's own no-oracle decision (`shooting-render-scene-mutation-semantics`) argues rather than
assumes the third-party negative: glTF 2.0, USD and Collada are named and declined on the one
structural point that matters — none of them models a SHOT, and eleven of the thirty-one kinds
address one. The reference is therefore a second IMPLEMENTATION, written from this subset's own
committed `../../🧬️schema/📸️snapshot/🔣️.json` document shape, each mutation's own committed
`(mutation, after)` leaf fixture (all thirty-one leaves share the SAME committed before-document,
confirmed byte-identical across all thirty-one copies by this feature's own description — SHA-1
`6441b72754e5c649b2b07a2f2b244313467f85a0`), and from
`.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️08/☀️12/SEMANTIC-MUTATIONS-DIRECT-LEAF-OVERHAUL/📓️taxonomy.md`'s
verb table. It imports nothing from the Rust it judges and transliterates none of it.

📐 Two conventions this vocabulary uses that are NOT read off the Rust implementation, because they
are forced by the committed vectors themselves or by the payload schemas' own declared shape, not by
an arbitrary code choice:
  - `create-<singular>{..., index}`: `index` is the destination position (`null` appends), clamped to the
    current length; `delete-*`'s inverse is a `create-*` carrying the removed member's original position,
    so deleting a non-trailing member is undone exactly. Every committed `create-*` vector appends
    (`index: null`), so the three committed vectors cannot tell clamping from rejection — this note
    records that rather than concealing it.
  - `replace-shot-camera{shotId, newCamera}` patches the SAVED CAMERA the named shot's `cameraId`
    resolves to, not the shot itself — read off the one committed vector, where the diff lands on
    `savedCameras[0]` (`cam-wide`, `shot-wide`'s own `cameraId`) rather than on `shots[0]`, and
    confirmed by the schema: `ReplaceShotCamera` carries no camera-VALUE field on the shot at all,
    only `shots[].cameraId`, a reference.

🧭 `rotate-assets`' quaternion composition and `scale-assets`' scale composition are ordinary
mathematics with no implementation freedom (Hamilton product of unit quaternions in `[x, y, z, w]`
order; component-wise scale multiply) — this reference derives them from that standard definition,
not from the Rust arithmetic. The one non-mathematical convention — which operand is composed on
which side (new orientation = axis-angle delta multiplied on the LEFT of the current orientation) —
is a real implementation choice this codebase makes, read off `apply_shooting_mutation`'s own
mathematics documentation, not invented; it is associative with its own inverse regardless of which
side is chosen, so the one committed vector (which starts from an identity orientation) cannot by
itself distinguish the two conventions, and this note records that rather than concealing it. `None`
`orientation`/`scale` reads as identity `[0,0,0,1]` / `[1,1,1]` before composing, per each mutation's
own payload schema (`orientation`/`scale` are optional array fields).

🚧 Scope: `drag-assets`/`rotate-assets`/`scale-assets` silently skip an addressed id that does not
exist among `assets` (the committed `drag-assets` vector addresses a THIRD, absent id — `asset-ghost`
— alongside two real ones, and only the two real ones move) — this reference reproduces that
skip-on-miss behaviour for the document transformation, not the `mutation.partial`/`mutation.
target-missing` diagnostic codes those same paths also raise, which are outside this reference's
claim (it is compared on the projected DOCUMENT, not on diagnostics).
"""

from __future__ import annotations

# region 🔖️Imports
import copy
import json
import math

from semio_repo_test import Adapter, Context, Outcome

# endregion 🔖️Imports


# region 🔖️Fixtures
_ROOT = "shared://🧬️mutations"

# 📸️ The ONE before-document all thirty-one leaves share (confirmed byte-identical across all
# thirty-one copies by this feature's own description) — read once, from where the domain already
# keeps it, rather than a thirty-second copy.
_BASE_URI = f"{_ROOT}/✏️rename-asset/🏷️renames/📸️snapshot/⬅️before/🔣️.json"

# 🗺️ kind -> (dir, document, wire tag). The wire tag is the `"mutation"` field's own committed value.
VECTORS = {
    "create-asset": ("➕️create-asset", "➕️appends", "createAsset"),
    "delete-asset": ("🗑️delete-asset", "🗑️removes", "deleteAsset"),
    "rename-asset": ("✏️rename-asset", "🏷️renames", "renameAsset"),
    "change-asset-url": ("🌐️change-asset-url", "🌐️points", "changeAssetUrl"),
    "reorder-assets": ("🔀️reorder-assets", "🔀️moves", "reorderAssets"),
    "drag-assets": ("↔️drag-assets", "🚚️offsets", "dragAssets"),
    "rotate-assets": ("🔄️rotate-assets", "🔄️spins", "rotateAssets"),
    "scale-assets": ("↕️scale-assets", "📏️doubles", "scaleAssets"),
    "create-shot": ("📸️create-shot", "📸️appends", "createShot"),
    "delete-shot": ("🚮️delete-shot", "🚫️removes", "deleteShot"),
    "rename-shot": ("🏷️rename-shot", "🔤️relabels", "renameShot"),
    "change-shot-width": ("📏️change-shot-width", "↔️widens", "changeShotWidth"),
    "change-shot-height": ("📐️change-shot-height", "↕️heightens", "changeShotHeight"),
    "change-shot-format": ("🖼️change-shot-format", "🎨️switches", "changeShotFormat"),
    "change-shot-shape": ("✂️change-shot-shape", "⭕️rounds", "changeShotShape"),
    "reorder-shots": ("🔃️reorder-shots", "⬆️moves", "reorderShots"),
    "replace-shot-camera": ("📷️replace-shot-camera", "📷️rewrites", "replaceShotCamera"),
    "create-saved-camera": ("🎥️create-saved-camera", "🎥️appends", "createSavedCamera"),
    "delete-saved-camera": ("🧹️delete-saved-camera", "🚫️removes", "deleteSavedCamera"),
    "rename-saved-camera": ("🪪️rename-saved-camera", "🔤️relabels", "renameSavedCamera"),
    "replace-saved-camera-view": ("🎞️replace-saved-camera-view", "📍️repositions", "replaceSavedCameraView"),
    "reorder-saved-cameras": ("🔁️reorder-saved-cameras", "🔁️moves", "reorderSavedCameras"),
    "set-active-shot": ("🎯️set-active-shot", "🎯️activates", "setActiveShot"),
    "set-active-asset": ("📌️set-active-asset", "📌️activates", "setActiveAsset"),
    "change-scene-sun-enabled": ("☀️change-scene-sun-enabled", "☀️switches", "changeSceneSunEnabled"),
    "change-scene-sun-azimuth": ("🧭️change-scene-sun-azimuth", "🧭️turns", "changeSceneSunAzimuth"),
    "change-scene-sun-elevation": ("🌅️change-scene-sun-elevation", "🌅️raises", "changeSceneSunElevation"),
    "change-scene-sun-intensity": ("💡️change-scene-sun-intensity", "💡️dims", "changeSceneSunIntensity"),
    "change-scene-ambient-intensity": ("🔅️change-scene-ambient-intensity", "🔅️dims", "changeSceneAmbientIntensity"),
    "change-scene-shadow-enabled": ("🌑️change-scene-shadow-enabled", "🌑️switches", "changeSceneShadowEnabled"),
    "change-scene-shadow-softness": ("🌘️change-scene-shadow-softness", "🌘️sets", "changeSceneShadowSoftness"),
    "change-scene-shadow-opacity": ("🌒️change-scene-shadow-opacity", "🌒️sets", "changeSceneShadowOpacity"),
    "set-shot-drawing": ("✒️set-shot-drawing", "🖌️assigns", "setShotDrawing"),
    "patch-shot-camera": ("🎛️patch-shot-camera", "📐️frames", "patchShotCamera"),
    "set-shot-auto-fit": ("🎯️set-shot-auto-fit", "📐️sets", "setShotAutoFit"),
    "set-shot-sheet": ("📄️set-shot-sheet", "📄️sizes", "setShotSheet"),
    "set-shot-section": ("🔪️set-shot-section", "🔪️cuts", "setShotSection"),
    "set-shot-sources": ("🧩️set-shot-sources", "🧩️selects", "setShotSources"),
    "change-scene-material-roughness": ("🪨️change-scene-material-roughness", "✨️polishes", "changeSceneMaterialRoughness"),
}

WIRE_TAG_TO_KIND = {tag: kind for kind, (_dir, _fixture, tag) in VECTORS.items()}


def _leaf_root(kind: str) -> str:
    dirname, fixture, _tag = VECTORS[kind]
    return f"{_ROOT}/{dirname}/{fixture}"


def _read_json(ctx: Context, uri: str):
    return json.loads(ctx.input_bytes(uri))


def unwrap(wire):
    """📨 The internally-tagged form every committed vector uses: `{"mutation": "<tag>", ...fields}`."""
    if isinstance(wire, dict) and isinstance(wire.get("mutation"), str):
        return wire["mutation"], {key: value for key, value in wire.items() if key != "mutation"}
    raise AssertionError("unrecognised mutation wire form: %s" % json.dumps(wire))
# endregion 🔖️Fixtures


# region 🔖️Addressing
def _find(items, item_id, key="id"):
    for index, item in enumerate(items):
        if item.get(key) == item_id:
            return index, item
    raise AssertionError(f"no member with {key}={item_id!r} among {[i.get(key) for i in items]!r}")
# endregion 🔖️Addressing


# region 🔖️Rotation / scale math — standard definitions, not read off the Rust arithmetic
def quat_from_axis_angle(ax, ay, az, angle):
    """🧭 Unit quaternion for a rotation of `angle` radians about `(ax, ay, az)`, `[x, y, z, w]`."""
    length = math.sqrt(ax * ax + ay * ay + az * az)
    if length < 1e-8:
        return [0.0, 0.0, 0.0, 1.0]
    half = angle * 0.5
    s = math.sin(half)
    return [ax / length * s, ay / length * s, az / length * s, math.cos(half)]


def quat_mul(a, b):
    """🧭 Hamilton product `a * b`, both `[x, y, z, w]` — the standard quaternion composition."""
    ax, ay, az, aw = a
    bx, by, bz, bw = b
    return [
        aw * bx + ax * bw + ay * bz - az * by,
        aw * by - ax * bz + ay * bw + az * bx,
        aw * bz + ax * by - ay * bx + az * bw,
        aw * bw - ax * bx - ay * by - az * bz,
    ]


def _reciprocal(value):
    return 1.0 if abs(value) < 1e-8 else 1.0 / value
# endregion 🔖️Rotation / scale math


# region 🔖️Vocabulary — forward appliers
def _insert(items, item, index):
    """➕ Inserts `item` at `index` (clamped to the current length); `None` appends."""
    items.insert(len(items) if index is None else min(index, len(items)), copy.deepcopy(item))


def apply_create_asset(doc, p):
    after = copy.deepcopy(doc)
    _insert(after["assets"], p["asset"], p.get("index"))
    return after


def apply_delete_asset(doc, p):
    after = copy.deepcopy(doc)
    idx, _ = _find(after["assets"], p["id"])
    after["assets"].pop(idx)
    if not any(asset["id"] == p["id"] for asset in after["assets"]):
        for shot in after["shots"]:
            if "sources" in shot:
                shot["sources"] = [source for source in shot["sources"] if source["assetId"] != p["id"]]
    return after


def apply_rename_asset(doc, p):
    after = copy.deepcopy(doc)
    _, a = _find(after["assets"], p["id"])
    a["name"] = p["newName"]
    return after


def apply_change_asset_url(doc, p):
    after = copy.deepcopy(doc)
    _, a = _find(after["assets"], p["id"])
    a["url"] = p["newUrl"]
    return after


def apply_reorder_assets(doc, p):
    after = copy.deepcopy(doc)
    idx, item = _find(after["assets"], p["id"])
    after["assets"].pop(idx)
    after["assets"].insert(min(p["toIndex"], len(after["assets"])), item)
    return after


def apply_drag_assets(doc, p):
    after = copy.deepcopy(doc)
    ids = set(p["assetIds"])
    for a in after["assets"]:
        if a["id"] in ids:
            a["origin"] = [a["origin"][0] + p["dx"], a["origin"][1] + p["dy"], a["origin"][2] + p["dz"]]
    return after


def apply_rotate_assets(doc, p):
    after = copy.deepcopy(doc)
    ids = set(p["assetIds"])
    delta = quat_from_axis_angle(p["ax"], p["ay"], p["az"], p["angle"])
    for a in after["assets"]:
        if a["id"] in ids:
            current = a.get("orientation") or [0.0, 0.0, 0.0, 1.0]
            a["orientation"] = quat_mul(delta, current)
    return after


def apply_scale_assets(doc, p):
    after = copy.deepcopy(doc)
    ids = set(p["assetIds"])
    for a in after["assets"]:
        if a["id"] in ids:
            current = a.get("scale") or [1.0, 1.0, 1.0]
            a["scale"] = [current[0] * p["sx"], current[1] * p["sy"], current[2] * p["sz"]]
    return after


def apply_create_shot(doc, p):
    after = copy.deepcopy(doc)
    _insert(after["shots"], p["shot"], p.get("index"))
    return after


def apply_delete_shot(doc, p):
    after = copy.deepcopy(doc)
    idx, _ = _find(after["shots"], p["id"])
    after["shots"].pop(idx)
    return after


def apply_rename_shot(doc, p):
    after = copy.deepcopy(doc)
    _, s = _find(after["shots"], p["id"])
    s["label"] = p["newLabel"]
    return after


def apply_change_shot_width(doc, p):
    after = copy.deepcopy(doc)
    _, s = _find(after["shots"], p["id"])
    s["width"] = p["newWidth"]
    return after


def apply_change_shot_height(doc, p):
    after = copy.deepcopy(doc)
    _, s = _find(after["shots"], p["id"])
    s["height"] = p["newHeight"]
    return after


def apply_change_shot_format(doc, p):
    after = copy.deepcopy(doc)
    _, s = _find(after["shots"], p["id"])
    s["format"] = p["newFormat"]
    return after


def apply_change_shot_shape(doc, p):
    after = copy.deepcopy(doc)
    _, s = _find(after["shots"], p["id"])
    s["shape"] = p["newShape"]
    return after


def apply_reorder_shots(doc, p):
    after = copy.deepcopy(doc)
    idx, item = _find(after["shots"], p["id"])
    after["shots"].pop(idx)
    after["shots"].insert(min(p["toIndex"], len(after["shots"])), item)
    return after


def apply_replace_shot_camera(doc, p):
    """📷 Patches the SAVED CAMERA the named shot's `cameraId` resolves to — not the shot."""
    after = copy.deepcopy(doc)
    _, shot = _find(after["shots"], p["shotId"])
    camera_id = shot.get("cameraId")
    assert camera_id, f"shot {p['shotId']!r} has no saved camera to replace"
    _, cam = _find(after["savedCameras"], camera_id)
    cam["camera"] = copy.deepcopy(p["newCamera"])
    return after


def apply_create_saved_camera(doc, p):
    after = copy.deepcopy(doc)
    _insert(after["savedCameras"], p["savedCamera"], p.get("index"))
    return after


def apply_delete_saved_camera(doc, p):
    after = copy.deepcopy(doc)
    idx, _ = _find(after["savedCameras"], p["id"])
    after["savedCameras"].pop(idx)
    return after


def apply_rename_saved_camera(doc, p):
    after = copy.deepcopy(doc)
    _, c = _find(after["savedCameras"], p["id"])
    c["label"] = p["newLabel"]
    return after


def apply_replace_saved_camera_view(doc, p):
    after = copy.deepcopy(doc)
    _, c = _find(after["savedCameras"], p["id"])
    c["camera"] = copy.deepcopy(p["newCamera"])
    return after


def apply_reorder_saved_cameras(doc, p):
    after = copy.deepcopy(doc)
    idx, item = _find(after["savedCameras"], p["id"])
    after["savedCameras"].pop(idx)
    after["savedCameras"].insert(min(p["toIndex"], len(after["savedCameras"])), item)
    return after


def apply_set_active_shot(doc, p):
    after = copy.deepcopy(doc)
    after["activeShotId"] = p["shotId"]
    return after


def apply_set_active_asset(doc, p):
    after = copy.deepcopy(doc)
    after["activeAssetId"] = p["assetId"]
    return after


def apply_change_scene_sun_enabled(doc, p):
    after = copy.deepcopy(doc)
    after["scene"]["sun"]["enabled"] = p["newEnabled"]
    return after


def apply_change_scene_sun_azimuth(doc, p):
    after = copy.deepcopy(doc)
    after["scene"]["sun"]["azimuth"] = p["newAzimuth"]
    return after


def apply_change_scene_sun_elevation(doc, p):
    after = copy.deepcopy(doc)
    after["scene"]["sun"]["elevation"] = p["newElevation"]
    return after


def apply_change_scene_sun_intensity(doc, p):
    after = copy.deepcopy(doc)
    after["scene"]["sun"]["intensity"] = p["newIntensity"]
    return after


def apply_change_scene_ambient_intensity(doc, p):
    after = copy.deepcopy(doc)
    after["scene"]["ambient"]["intensity"] = p["newIntensity"]
    return after


def apply_change_scene_shadow_enabled(doc, p):
    after = copy.deepcopy(doc)
    after["scene"]["shadow"]["enabled"] = p["newEnabled"]
    return after


def apply_change_scene_shadow_opacity(doc, p):
    after = copy.deepcopy(doc)
    after["scene"]["shadow"]["opacity"] = p["newOpacity"]
    return after


def apply_change_scene_shadow_softness(doc, p):
    after = copy.deepcopy(doc)
    after["scene"]["shadow"]["softness"] = p["newSoftness"]
    return after


_DRAWING_DEFAULTS = {
    "background": True,
    "fill": True,
    "fillOpacity": 1,
    "visibleLines": True,
    "hiddenLines": False,
    "outlineLines": False,
    "visibleColor": "#000000",
    "hiddenColor": "#808080",
    "outlineColor": "#000000",
    "visibleWidth": 1,
    "hiddenWidth": 1,
    "outlineWidth": 2,
    "lineEasing": 0,
    "creaseAngle": 30,
    "intersectionLines": True,
    "fillStyle": "shaded",
    "fillTones": 3,
    "layerMappings": [],
}


def _locate_shot_camera(base, p):
    shot = next(shot for shot in base["shots"] if shot["id"] == p["shotId"])
    linked = next((entry for entry in base["savedCameras"] if entry["id"] == shot.get("cameraId")), None)
    return shot, linked, f'shot-camera:{shot["id"]}'


def apply_patch_shot_camera(base, p):
    after = copy.deepcopy(base)
    shot, linked, slot = _locate_shot_camera(after, p)
    if p.get("release") and (not linked or linked["id"] != slot):
        return after
    camera = copy.deepcopy(linked["camera"] if linked else p["fallback"])
    field, source = p["field"], p["camera"]
    if field in ("projection", "zoom", "fov"):
        if field in source:
            camera[field] = source[field]
        else:
            camera.pop(field, None)
    else:
        vector, axis = {"eye":"position", "target":"target", "up":"up"}[field[:-1]], "XYZ".index(field[-1])
        default_up = [0, 0, 1]
        selected = camera.get(vector, default_up.copy())
        selected[axis] = source.get(vector, default_up)[axis]
        if vector == "up" and vector not in source and selected == default_up:
            camera.pop(vector, None)
        else:
            camera[vector] = selected
    if linked and linked["id"] == slot:
        release = p.get("release")
        if release and camera == release["seed"]:
            after["savedCameras"].remove(linked)
            if "cameraId" in release:
                shot["cameraId"] = release["cameraId"]
            else:
                shot.pop("cameraId", None)
        else:
            linked["camera"] = camera
    else:
        after["savedCameras"].append({"id":slot, "label":shot["label"], "camera":camera})
        shot["cameraId"] = slot
    return after


def apply_set_shot_auto_fit(base, p):
    after = copy.deepcopy(base)
    shot = next(shot for shot in after["shots"] if shot["id"] == p["id"])
    if p["autoFit"] is None:
        shot.pop("autoFit", None)
    else:
        shot["autoFit"] = p["autoFit"]
    return after


def apply_set_shot_sheet(base, p):
    """📄️ Assigns or clears a shot's resolution and drawing scale."""
    doc = copy.deepcopy(base)
    _index, shot = _find(doc["shots"], p["id"])
    for key in ("resolution", "scale"):
        if p[key] is None:
            shot.pop(key, None)
        else:
            shot[key] = p[key]
    return doc


def apply_set_shot_sources(base, p):
    """🧩️ Assigns an ordered source list or restores active-asset inheritance."""
    doc = copy.deepcopy(base)
    _index, shot = _find(doc["shots"], p["id"])
    if p["sources"] is None:
        shot.pop("sources", None)
    else:
        shot["sources"] = copy.deepcopy(p["sources"])
    return doc


def apply_set_shot_section(base, p):
    """🔪️ Assigns or clears a shot's cut plane."""
    doc = copy.deepcopy(base)
    _index, shot = _find(doc["shots"], p["id"])
    if p["section"] is None:
        shot.pop("section", None)
    else:
        shot["section"] = copy.deepcopy(p["section"])
    return doc


_ASSIGNED_DRAWING_FIELDS = ("fillColor", "sectionWidth")


def apply_set_shot_drawing(base, p):
    after = copy.deepcopy(base)
    shot = next(shot for shot in after["shots"] if shot["id"] == p["id"])
    drawing = shot.get("drawing", _DRAWING_DEFAULTS).copy()
    patch = p["patch"]
    drawing.update((key, value) for key, value in patch.items() if key not in (*_ASSIGNED_DRAWING_FIELDS, "restoreAbsent"))
    for key in _ASSIGNED_DRAWING_FIELDS:
        if key in patch:
            assigned = patch[key]["value"]
            if assigned is None:
                drawing.pop(key, None)
            else:
                drawing[key] = assigned
    if patch.get("restoreAbsent") and drawing == _DRAWING_DEFAULTS:
        shot.pop("drawing", None)
    else:
        shot["drawing"] = drawing
    return after


def apply_change_scene_material_roughness(doc, p):
    after = copy.deepcopy(doc)
    after["scene"]["material"]["roughness"] = p["newRoughness"]
    return after


APPLIERS = {
    "create-asset": apply_create_asset,
    "delete-asset": apply_delete_asset,
    "rename-asset": apply_rename_asset,
    "change-asset-url": apply_change_asset_url,
    "reorder-assets": apply_reorder_assets,
    "drag-assets": apply_drag_assets,
    "rotate-assets": apply_rotate_assets,
    "scale-assets": apply_scale_assets,
    "create-shot": apply_create_shot,
    "delete-shot": apply_delete_shot,
    "rename-shot": apply_rename_shot,
    "change-shot-width": apply_change_shot_width,
    "change-shot-height": apply_change_shot_height,
    "change-shot-format": apply_change_shot_format,
    "change-shot-shape": apply_change_shot_shape,
    "reorder-shots": apply_reorder_shots,
    "replace-shot-camera": apply_replace_shot_camera,
    "create-saved-camera": apply_create_saved_camera,
    "delete-saved-camera": apply_delete_saved_camera,
    "rename-saved-camera": apply_rename_saved_camera,
    "replace-saved-camera-view": apply_replace_saved_camera_view,
    "reorder-saved-cameras": apply_reorder_saved_cameras,
    "set-active-shot": apply_set_active_shot,
    "set-active-asset": apply_set_active_asset,
    "change-scene-sun-enabled": apply_change_scene_sun_enabled,
    "change-scene-sun-azimuth": apply_change_scene_sun_azimuth,
    "change-scene-sun-elevation": apply_change_scene_sun_elevation,
    "change-scene-sun-intensity": apply_change_scene_sun_intensity,
    "change-scene-ambient-intensity": apply_change_scene_ambient_intensity,
    "change-scene-shadow-enabled": apply_change_scene_shadow_enabled,
    "change-scene-shadow-softness": apply_change_scene_shadow_softness,
    "change-scene-shadow-opacity": apply_change_scene_shadow_opacity,
    "change-scene-material-roughness": apply_change_scene_material_roughness,
    "set-shot-drawing": apply_set_shot_drawing,
    "patch-shot-camera": apply_patch_shot_camera,
    "set-shot-auto-fit": apply_set_shot_auto_fit,
    "set-shot-sheet": apply_set_shot_sheet,
    "set-shot-section": apply_set_shot_section,
    "set-shot-sources": apply_set_shot_sources,
}
# endregion 🔖️Vocabulary — forward appliers


# region 🔖️Vocabulary — inverse rule
def inverse_mutation(kind, base, payload):
    """↩️ Every inverse is computed from BASE — the one shared committed before-document — never
    from the payload. Returns `(wire_tag, inverse_payload)`."""
    if kind == "create-asset":
        return "deleteAsset", {"id": payload["asset"]["id"]}
    if kind == "delete-asset":
        idx, asset = _find(base["assets"], payload["id"])
        return "createAsset", {"asset": asset, "index": idx}
    if kind == "rename-asset":
        _, a = _find(base["assets"], payload["id"])
        return "renameAsset", {"id": payload["id"], "newName": a["name"]}
    if kind == "change-asset-url":
        _, a = _find(base["assets"], payload["id"])
        return "changeAssetUrl", {"id": payload["id"], "newUrl": a["url"]}
    if kind == "reorder-assets":
        idx, _a = _find(base["assets"], payload["id"])
        return "reorderAssets", {"id": payload["id"], "toIndex": idx}
    if kind == "drag-assets":
        return "dragAssets", {"assetIds": payload["assetIds"], "dx": -payload["dx"], "dy": -payload["dy"], "dz": -payload["dz"]}
    if kind == "rotate-assets":
        return "rotateAssets", {"assetIds": payload["assetIds"], "ax": payload["ax"], "ay": payload["ay"], "az": payload["az"], "angle": -payload["angle"]}
    if kind == "scale-assets":
        return "scaleAssets", {"assetIds": payload["assetIds"], "sx": _reciprocal(payload["sx"]), "sy": _reciprocal(payload["sy"]), "sz": _reciprocal(payload["sz"])}
    if kind == "create-shot":
        return "deleteShot", {"id": payload["shot"]["id"]}
    if kind == "delete-shot":
        idx, shot = _find(base["shots"], payload["id"])
        return "createShot", {"shot": shot, "index": idx}
    if kind == "rename-shot":
        _, s = _find(base["shots"], payload["id"])
        return "renameShot", {"id": payload["id"], "newLabel": s["label"]}
    if kind == "change-shot-width":
        _, s = _find(base["shots"], payload["id"])
        return "changeShotWidth", {"id": payload["id"], "newWidth": s["width"]}
    if kind == "change-shot-height":
        _, s = _find(base["shots"], payload["id"])
        return "changeShotHeight", {"id": payload["id"], "newHeight": s["height"]}
    if kind == "change-shot-format":
        _, s = _find(base["shots"], payload["id"])
        return "changeShotFormat", {"id": payload["id"], "newFormat": s["format"]}
    if kind == "change-shot-shape":
        _, s = _find(base["shots"], payload["id"])
        return "changeShotShape", {"id": payload["id"], "newShape": s["shape"]}
    if kind == "reorder-shots":
        idx, _s = _find(base["shots"], payload["id"])
        return "reorderShots", {"id": payload["id"], "toIndex": idx}
    if kind == "replace-shot-camera":
        _, shot = _find(base["shots"], payload["shotId"])
        _, cam = _find(base["savedCameras"], shot["cameraId"])
        return "replaceShotCamera", {"shotId": payload["shotId"], "newCamera": cam["camera"]}
    if kind == "create-saved-camera":
        return "deleteSavedCamera", {"id": payload["savedCamera"]["id"]}
    if kind == "delete-saved-camera":
        idx, cam = _find(base["savedCameras"], payload["id"])
        return "createSavedCamera", {"savedCamera": cam, "index": idx}
    if kind == "rename-saved-camera":
        _, c = _find(base["savedCameras"], payload["id"])
        return "renameSavedCamera", {"id": payload["id"], "newLabel": c["label"]}
    if kind == "replace-saved-camera-view":
        _, c = _find(base["savedCameras"], payload["id"])
        return "replaceSavedCameraView", {"id": payload["id"], "newCamera": c["camera"]}
    if kind == "reorder-saved-cameras":
        idx, _c = _find(base["savedCameras"], payload["id"])
        return "reorderSavedCameras", {"id": payload["id"], "toIndex": idx}
    if kind == "set-active-shot":
        return "setActiveShot", {"shotId": base["activeShotId"]}
    if kind == "set-active-asset":
        return "setActiveAsset", {"assetId": base["activeAssetId"]}
    if kind == "change-scene-sun-enabled":
        return "changeSceneSunEnabled", {"newEnabled": base["scene"]["sun"]["enabled"]}
    if kind == "change-scene-sun-azimuth":
        return "changeSceneSunAzimuth", {"newAzimuth": base["scene"]["sun"]["azimuth"]}
    if kind == "change-scene-sun-elevation":
        return "changeSceneSunElevation", {"newElevation": base["scene"]["sun"]["elevation"]}
    if kind == "change-scene-sun-intensity":
        return "changeSceneSunIntensity", {"newIntensity": base["scene"]["sun"]["intensity"]}
    if kind == "change-scene-ambient-intensity":
        return "changeSceneAmbientIntensity", {"newIntensity": base["scene"]["ambient"]["intensity"]}
    if kind == "change-scene-shadow-enabled":
        return "changeSceneShadowEnabled", {"newEnabled": base["scene"]["shadow"]["enabled"]}
    if kind == "change-scene-shadow-softness":
        return "changeSceneShadowSoftness", {"newSoftness": base["scene"]["shadow"]["softness"]}
    if kind == "change-scene-shadow-opacity":
        return "changeSceneShadowOpacity", {"newOpacity": base["scene"]["shadow"]["opacity"]}
    if kind == "change-scene-material-roughness":
        return "changeSceneMaterialRoughness", {"newRoughness": base["scene"]["material"]["roughness"]}
    if kind == "patch-shot-camera":
        shot, linked, slot = _locate_shot_camera(base, payload)
        before = linked["camera"] if linked else payload["fallback"]
        inverse = {"shotId": shot["id"], "field": payload["field"], "camera": before, "fallback": before}
        if not linked or linked["id"] != slot:
            inverse["release"] = {"seed": before}
            if "cameraId" in shot:
                inverse["release"]["cameraId"] = shot["cameraId"]
        return "patchShotCamera", inverse
    if kind == "set-shot-sheet":
        _index, shot = _find(base["shots"], payload["id"])
        return "setShotSheet", {"id": payload["id"], "resolution": shot.get("resolution"), "scale": shot.get("scale")}
    if kind == "set-shot-sources":
        _index, shot = _find(base["shots"], payload["id"])
        return "setShotSources", {"id": payload["id"], "sources": copy.deepcopy(shot.get("sources"))}
    if kind == "set-shot-section":
        _index, shot = _find(base["shots"], payload["id"])
        return "setShotSection", {"id": payload["id"], "section": shot.get("section")}
    if kind == "set-shot-auto-fit":
        shot = next(shot for shot in base["shots"] if shot["id"] == payload["id"])
        return "setShotAutoFit", {"id": payload["id"], "autoFit": shot.get("autoFit")}
    if kind == "set-shot-drawing":
        shot = next(shot for shot in base["shots"] if shot["id"] == payload["id"])
        before = shot.get("drawing", _DRAWING_DEFAULTS)
        inverse = {
            key: {"value": before.get(key)} if key in _ASSIGNED_DRAWING_FIELDS else before[key]
            for key in payload["patch"] if key != "restoreAbsent"
        }
        if "drawing" not in shot:
            inverse["restoreAbsent"] = True
        return "setShotDrawing", {"id": payload["id"], "patch": inverse}
    raise AssertionError(f"no inverse rule for kind {kind!r}")
# endregion 🔖️Vocabulary — inverse rule


# region 🔖️Oracle
def _mutate_for(kind):
    def handler(ctx: Context) -> Outcome:
        base = _read_json(ctx, _BASE_URI)
        root = _leaf_root(kind)
        _dir, _fixture, wire_tag = VECTORS[kind]
        actual_tag, payload = unwrap(_read_json(ctx, f"{root}/🦠️mutation/🔣️.json"))
        assert actual_tag == wire_tag, f"unexpected wire tag {actual_tag!r} for scenario mutate-{kind}"
        after = APPLIERS[kind](base, payload)
        expected_after = _read_json(ctx, f"{root}/📸️snapshot/➡️after/🔣️.json")
        assert after == expected_after, f"mutate-{kind}: {after} != committed after-document {expected_after}"
        raw = json.dumps(after, sort_keys=True, separators=(",", ":")).encode("utf-8")
        return Outcome(projection=after, raw=raw)

    return handler


def _inverse_for(kind):
    def handler(ctx: Context) -> Outcome:
        base = _read_json(ctx, _BASE_URI)
        root = _leaf_root(kind)
        _dir, _fixture, wire_tag = VECTORS[kind]
        actual_tag, payload = unwrap(_read_json(ctx, f"{root}/🦠️mutation/🔣️.json"))
        assert actual_tag == wire_tag, f"unexpected wire tag {actual_tag!r} for scenario inverse-{kind}"
        after = APPLIERS[kind](base, payload)
        assert after != base, f"inverse-{kind}: the forward mutation left the document untouched, so restoring it proves nothing"
        inv_tag, inv_payload = inverse_mutation(kind, base, payload)
        inv_kind = WIRE_TAG_TO_KIND[inv_tag]
        restored = APPLIERS[inv_kind](after, inv_payload)
        assert restored == base, f"inverse-{kind}: {restored} != committed shared before-document {base}"
        raw = json.dumps(restored, sort_keys=True, separators=(",", ":")).encode("utf-8")
        return Outcome(projection=restored, raw=raw)

    return handler
# endregion 🔖️Oracle


# region 🔖️Registration
def adapter() -> Adapter:
    """🧭️ Registration is by full expanded scenario id, mirroring the feature's `Examples` tables.
    Oracle role only — `identity-round-trip` stays subject-only, exactly as the Rust adapter already
    treats it: the real committed artifact is `.dsl.semio` text only, and decoding it needs this
    subset's own codec, which this reference does not carry."""
    built = Adapter("python")
    for kind in VECTORS:
        built = built.oracle(f"mutate-{kind}", _mutate_for(kind)).oracle(f"inverse-{kind}", _inverse_for(kind))
    return built
# endregion 🔖️Registration
