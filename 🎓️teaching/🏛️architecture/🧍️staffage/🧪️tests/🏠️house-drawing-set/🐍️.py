"""🏠️ Oracle of the house drawing set at 1:500 (ruling 13): python-jsonschema states every rule as a draft-07 schema over the list of drawings and lists the rules a set violates, without sharing code with the TypeScript validator.

The vectors are applied here with their own code; the catalog houses are read from their files.

@see https://python-jsonschema.readthedocs.io/en/stable/validate/
@see ./🥒️.feature
"""
import json
import re
from pathlib import Path

import numpy as np
from jsonschema import Draft7Validator

from semio_repo_test import Adapter, Outcome

ROOT = Path(__file__).resolve().parents[2]
DATA = json.loads((ROOT / "🧫️fixtures" / "🏠️house-drawing-set" / "🔣️.json").read_text(encoding="utf-8"))
ELEVATIONS = [("elevation", "forward"), ("elevation", "reverse"), ("front", "forward"), ("front", "reverse")]
ANNOTATIONS = ["name", "north-arrow", "levels"]


def const(value):
    return {"const": value}


def has(schema):
    return {"type": "array", "contains": {"type": "object", **schema}}


def text(en, de):
    return {"type": "object", "required": ["kind", "text"], "properties": {"kind": const("text"), "text": {"type": "object", "required": ["en", "de"], "properties": {"en": en, "de": de}}}}


def exactly(value):
    return {"type": "string", "pattern": "^(?i:" + re.escape(value) + ")$"}


def site(geometry):
    return {"required": ["kind", "viewpoint", "geometry"], "properties": {"kind": const("site-plan"), "viewpoint": const("plan"), "geometry": geometry}}


def rules(title, storeys, has_site):
    out = [("site-plan", site({}))]
    if has_site:
        out += [
            ("site-plan-name", site(has(text(exactly(title["en"]), exactly(title["de"]))))),
            ("site-plan-north-arrow", site({"allOf": [has(text(const("N"), const("N"))), has({"required": ["kind", "id"], "properties": {"kind": {"not": const("text")}, "id": {"pattern": "(^|-)north-(arrow|needle)(-|$)"}}})]})),
            ("site-plan-levels", site(has(text({"pattern": "^[±+−-][0-9]+\\.[0-9]{2}$"}, {"pattern": "^[±+−-][0-9]+,[0-9]{2}$"})))),
        ]
    out += [("floor-plan:" + storey, {"required": ["kind", "storey"], "properties": {"kind": const("floor-plan"), "storey": const(storey)}}) for storey in storeys]
    out.append(("section", {"required": ["kind", "section", "geometry"], "properties": {"kind": const("section"), "geometry": has({"required": ["cut"], "properties": {"cut": const(True)}})}}))
    out += [("elevation:%s:%s" % pair, {"required": ["kind", "viewpoint", "facing"], "properties": {"kind": const("elevation"), "viewpoint": const(pair[0]), "facing": const(pair[1])}}) for pair in ELEVATIONS]
    return out


def missing(title, storeys, drawings):
    has_site = any(d.get("kind") == "site-plan" and d.get("viewpoint") == "plan" for d in drawings)
    return [key for key, schema in rules(title, storeys, has_site) if not Draft7Validator(has(schema)).is_valid(drawings)]


def variant(vector):
    drawings = []
    for drawing in DATA["base"]["drawings"]:
        if drawing["id"] in vector.get("dropDrawings", []):
            continue
        dropped = vector.get("dropShapes", {}).get(drawing["id"], [])
        texts = vector.get("setText", {}).get(drawing["id"], {})
        shapes = []
        for shape in drawing["geometry"]:
            if shape["id"] in dropped:
                continue
            if shape["id"] in texts:
                shape = {**shape, "text": {"en": texts[shape["id"]][0], "de": texts[shape["id"]][1]}}
            shapes.append(shape)
        drawings.append({**drawing, "geometry": shapes})
    return drawings


def vector_verdicts(ctx):
    base = DATA["base"]
    return Outcome([{"name": v["name"], "missing": missing(base["title"], base["storeys"], variant(v))} for v in DATA["vectors"]])


def catalog_houses(ctx):
    rows = []
    for folder in sorted((ROOT / "🗂️catalog" / "🏠️houses").iterdir()):
        asset = json.loads((folder / "🔣️.json").read_text(encoding="utf-8"))["asset"]
        storeys = [s["id"] for s in asset["building"]["storeys"]]
        rows.append({"id": folder.name, "missing": missing(asset["title"], storeys, asset["representations"]["500"]["drawings"])})
    return Outcome(rows)


TOLERANCE = 1e-3


def bone_origin(bones, bone_id):
    origin = np.zeros(3)
    while bone_id is not None:
        bone = bones[bone_id]
        if bone.get("angleDeg", 0) != 0:
            raise ValueError("rotated bone " + bone_id)
        origin = origin + np.array([bone.get("x", 0.0), bone.get("y", 0.0), bone.get("z", 0.0)])
        bone_id = bone["parent"]
    return origin


def rotation_matrix(q):
    x, y, z, w = q
    return np.array([
        [1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
        [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
        [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)],
    ])


def solid_corners(solid):
    if solid["kind"] == "box":
        a, b, c = solid["size"]
        corners = np.array([[sx * a / 2, sy * b / 2, sz * c / 2] for sx in (-1, 1) for sy in (-1, 1) for sz in (-1, 1)])
    else:
        lo, hi = solid["from"], solid["to"]
        order = {"xy": (0, 1, 2), "yz": (1, 2, 0), "zx": (2, 0, 1)}[solid["plane"]]
        corners = []
        for u, v in solid["profile"]:
            for depth in (lo, hi):
                point = np.zeros(3)
                point[order[0]], point[order[1]], point[order[2]] = u, v, depth
                corners.append(point)
        corners = np.array(corners)
    transform = solid.get("transform", {})
    if "rotation" in transform:
        corners = corners @ rotation_matrix(transform["rotation"]).T
    return corners + np.array(transform.get("translation", [0.0, 0.0, 0.0]))


def cantilever_ranges(asset):
    volume = asset["volumes"]["500"]
    bones = {b["id"]: b for b in asset["rig"]["bones"]}
    names = {c["id"] for c in asset["building"]["cantilevers"]} | {b for b in bones if {"cantilever", "overhang"} & set(b.split("-"))}
    body = {s["id"]: s for s in volume["body"]}
    solids = {s["id"]: s for s in volume["body"] if s["bone"] in names}
    for item in volume["structure"]:
        if item["member"] in names and item["part"] == "member":
            solid = body.get(item["of"]) if "of" in item else item
            if solid is not None:
                solids[solid["id"]] = solid
    ranges = []
    for solid in solids.values():
        if solid["kind"] not in ("box", "extrude"):
            continue
        points = solid_corners(solid) + bone_origin(bones, solid["bone"])
        ranges.append((solid["id"], points.min(axis=0), points.max(axis=0)))
    return ranges


def through(ranges, drawing, shift=0.0):
    theta = np.radians(drawing["section"].get("angleDeg", 0.0))
    normal = np.array([-np.sin(theta), np.cos(theta)]) if drawing["viewpoint"] == "elevation" else np.array([np.cos(theta), np.sin(theta)])
    plane = drawing["section"]["plane"] + shift
    for _, lo, hi in ranges:
        along = np.array([[x, z] for x in (lo[0], hi[0]) for z in (lo[2], hi[2])]) @ normal
        if along.min() - TOLERANCE <= plane <= along.max() + TOLERANCE:
            return True
    return False


def cantilever_sections(ctx):
    rows = []
    for folder in sorted((ROOT / "🗂️catalog" / "🏠️houses").iterdir()):
        asset = json.loads((folder / "🔣️.json").read_text(encoding="utf-8"))["asset"]
        ranges = cantilever_ranges(asset)
        sections = [d for d in asset["representations"]["500"]["drawings"] if d["kind"] == "section"]
        storeys = [s["id"] for s in asset["building"]["storeys"]]
        extra = ["section-cantilever"] if sections and ranges and not any(through(ranges, d) for d in sections) else []
        rows.append({
            "id": folder.name,
            "solids": sorted(r[0] for r in ranges),
            "through": [[d["id"], through(ranges, d)] for d in sections],
            "shiftedThrough": [[d["id"], through(ranges, d, 100.0)] for d in sections],
            "missing": missing(asset["title"], storeys, asset["representations"]["500"]["drawings"]) + extra,
        })
    return Outcome(rows)


def annotation_vocabulary(ctx):
    base = DATA["base"]
    drawings = [d for d in variant({}) if d["id"] == "site-plan"]
    carried = [name for name in ANNOTATIONS if ("site-plan-" + name) not in missing(base["title"], [], drawings)]
    return Outcome({"schema": ANNOTATIONS, "carried": carried})


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("vector-verdicts", vector_verdicts)
        .oracle("catalog-houses", catalog_houses)
        .oracle("cantilever-sections", cantilever_sections)
        .oracle("annotation-vocabulary", annotation_vocabulary)
    )
