"""🧵️ Oracle of the loft shape: numpy and scipy place the superelliptic sections (scipy `Rotation` turns the section axes by the section quaternion), shapely takes the convex hull of every two consecutive section rings in each view and unites the hulls, python-jsonschema judges the schema, and the validator rules are restated on the raw document.

Every handler answers the projection its scenario of `🥒️.feature` states; distances that the former checks held to 0.5 mm are reported multiplied by 0.02 and areas that were held to 1e-6 m2 multiplied by 10, so that the 1e-5 of the comparison profile keeps every old tolerance.

@see ./🥒️.feature
@see ../../🧫️fixtures/🧊️loft-shape/🔣️.json
@see https://docs.scipy.org/doc/scipy/reference/generated/scipy.spatial.transform.Rotation.html
"""
import copy
import json
import math
from pathlib import Path

import numpy as np
from jsonschema import Draft7Validator
from scipy.spatial.transform import Rotation
from shapely.geometry import MultiPoint
from shapely.ops import unary_union

from semio_repo_test import Adapter, Outcome

STAFFAGE = Path(__file__).resolve().parents[2]
VECTORS = json.loads((STAFFAGE / "🧫️fixtures/🧊️loft-shape/🔣️.json").read_text(encoding="utf-8"))
SAMPLE = json.loads((STAFFAGE / "🧫️fixtures/👤️sample-figure/🔣️.json").read_text(encoding="utf-8"))["asset"]
SCHEMA = json.loads((STAFFAGE / "🧬️schema/🔣️.json").read_text(encoding="utf-8"))
VIEWS = {"elevation": (0, 1), "front": (2, 1), "plan": (0, 2)}
EDGES = ("minX", "maxX", "minY", "maxY")
DISTANCE, AREA = 0.02, 10
KERNEL_SEGMENTS = 64
SEGMENTS, BONE, SCALE = VECTORS["segments"], VECTORS["bone"], str(VECTORS["scale"])
DIRECTIONS = [[math.cos(math.pi * i / 6), math.sin(math.pi * i / 6) * math.cos(math.pi * j / 6), math.sin(math.pi * i / 6) * math.sin(math.pi * j / 6)] for i in range(7) for j in range(12)]
CONFORMS = Draft7Validator({"$schema": SCHEMA["$schema"], "$id": SCHEMA["$id"], "$defs": SCHEMA["$defs"], "$ref": "#/$defs/Asset"})


def axes(sections):
    centres = [np.array(section["at"], float) for section in sections]
    out = []
    for i, section in enumerate(sections):
        if "rotation" in section:
            turn = Rotation.from_quat(section["rotation"])
            out.append((turn.apply([1, 0, 0]), turn.apply([0, 1, 0])))
            continue
        travel = centres[min(len(centres) - 1, i + 1)] - centres[max(0, i - 1)]
        tangent = travel / np.linalg.norm(travel)
        x = np.array([1.0, 0, 0]) - tangent * tangent[0]
        if np.linalg.norm(x) < 1e-6:
            x = np.array([0, 0, 1.0]) - tangent * tangent[2]
        x = x / np.linalg.norm(x)
        out.append((x, np.cross(tangent, x)))
    return out


def rings(sections, segments=SEGMENTS):
    out = []
    for section, (x, y) in zip(sections, axes(sections)):
        power = 2 / section.get("exponent", 2)
        ring = []
        for j in range(segments):
            angle = 2 * np.pi * j / segments
            c, s = np.cos(angle), np.sin(angle)
            ring.append(np.array(section["at"], float) + x * section["rx"] * np.sign(c) * abs(c) ** power + y * section["ry"] * np.sign(s) * abs(s) ** power)
        out.append(ring)
    return out


def basis_of(case):
    return np.array([case["basis"]["u"], case["basis"]["v"], case["basis"]["w"]], float)


def carried(loft, basis):
    return [[point @ basis for point in ring] for ring in rings(loft["sections"])]


def hulls(world, view):
    a, b = VIEWS[view]
    return unary_union([MultiPoint([(p[a], p[b]) for p in first + second]).convex_hull for first, second in zip(world, world[1:])])


def edges(body, factor=1.0):
    minx, miny, maxx, maxy = body.bounds
    return {"minX": minx * factor + 0, "maxX": maxx * factor + 0, "minY": miny * factor + 0, "maxY": maxy * factor + 0}


def extents_of(points, view):
    a, b = VIEWS[view]
    return {"minX": min(p[a] for p in points), "maxX": max(p[a] for p in points), "minY": min(p[b] for p in points), "maxY": max(p[b] for p in points)}


def frame(pose):
    offsets = next(p for p in SAMPLE["poses"] if p["id"] == pose).get("bones", {})
    bones = {bone["id"]: bone for bone in SAMPLE["rig"]["bones"]}
    chain = []
    bone = bones[BONE]
    while bone is not None:
        chain.insert(0, bone)
        bone = bones.get(bone["parent"]) if bone["parent"] else None
    rotation = np.eye(3)
    for bone in chain:
        joint = bone["joint"]
        angle = offsets.get(bone["id"], {}).get("angleDeg", 0.0)
        if joint["type"] == "revolute":
            angle = min(max(angle, joint.get("minDeg", -math.inf)), joint.get("maxDeg", math.inf))
        total = math.radians(bone["angleDeg"] + angle)
        rotation = rotation @ np.array([[math.cos(total), -math.sin(total), 0.0], [math.sin(total), math.cos(total), 0.0], [0.0, 0.0, 1.0]])
    return rotation.T


def shapes_of(lofts):
    return [{"id": name, "kind": "loft", "bone": BONE, "role": "body", "z": 1, "filled": True, "tone": 0.5, **geometry} for name, geometry in lofts.items()]


def asset_with(lofts):
    asset = copy.deepcopy(SAMPLE)
    geometry = asset["representations"][SCALE]["geometry"]
    for view in VIEWS:
        geometry[view] = copy.deepcopy(lofts)
    return asset


def loft_shape(name, geometry):
    return shapes_of({name: geometry})[0]


def hand_vectors(ctx):
    limb = VECTORS["lofts"]["limb"]
    first = rings(limb["sections"])
    cases = VECTORS["cases"]
    outlines = []
    for case in cases:
        row = []
        for name in VECTORS["lofts"]:
            for view in VIEWS:
                body = hulls(carried(VECTORS["lofts"][name], basis_of(case)), view)
                row.append(1 if body.geom_type == "Polygon" else len(body.geoms))
        outlines.append(row)
    return Outcome({
        "extents": [{"pose": c["pose"], "lofts": {name: {view: {edge: views[view][edge] + 0 for edge in EDGES} for view in VIEWS} for name, views in c["extents"].items()}} for c in cases],
        "outlines": outlines,
        "points": {"counts": [len(ring) for ring in first], "first": [float(value) + 0 for value in first[0][0]]},
    })


def support(points, direction):
    return max(float(point @ np.array(direction)) for point in points) * DISTANCE + 0


def section_frames(ctx):
    projection = {}
    for name, geometry in VECTORS["lofts"].items():
        kernel = [p for ring in rings(geometry["sections"], KERNEL_SEGMENTS) for p in ring]
        drawn = [p for ring in rings(geometry["sections"]) for p in ring]
        projection[name] = {"kernel": [support(kernel, d) for d in DIRECTIONS], "drawn": [support(drawn, d) for d in DIRECTIONS]}
    return Outcome(projection)


def analytic_extents(ctx):
    limb = VECTORS["lofts"]["limb"]
    return Outcome([{"pose": c["pose"], "views": {view: {edge: value * DISTANCE + 0 for edge, value in extents_of([p for ring in carried(limb, basis_of(c)) for p in ring], view).items()} for view in VIEWS}} for c in VECTORS["cases"]])


def shapely_hulls(ctx):
    projection = []
    for c in VECTORS["cases"]:
        lofts = {}
        for name, geometry in VECTORS["lofts"].items():
            world = carried(geometry, basis_of(c))
            lofts[name] = {view: edges(hulls(world, view)) | {"area": hulls(world, view).area * AREA} for view in VIEWS}
        projection.append({"pose": c["pose"], "lofts": lofts})
    return Outcome(projection)


def one_body(ctx):
    projection = []
    for pose in SAMPLE["poses"]:
        rotation = frame(pose["id"])
        lofts = {}
        for name, geometry in VECTORS["lofts"].items():
            points = [p @ rotation for ring in rings(geometry["sections"]) for p in ring]
            elevation, front, plan = (extents_of(points, view) for view in VIEWS)
            lofts[name] = {
                "height": bool(abs(elevation["minY"] - front["minY"]) + abs(elevation["maxY"] - front["maxY"]) <= 1e-9),
                "forward": bool(abs(elevation["minX"] - plan["minX"]) + abs(elevation["maxX"] - plan["maxX"]) <= 1e-9),
                "lateral": bool(abs(front["minX"] - plan["minY"]) + abs(front["maxX"] - plan["maxY"]) <= 1e-9),
            }
        projection.append({"pose": pose["id"], "lofts": lofts})
    return Outcome(projection)


def skinned_rigid(ctx):
    limb = VECTORS["lofts"]["limb"]
    projection = []
    for c in VECTORS["cases"]:
        basis = basis_of(c)
        rigid = [p for ring in carried(limb, basis) for p in ring]
        blended = [1.0 * (point @ basis) for ring in rings(limb["sections"]) for point in ring]
        views = {}
        for view in VIEWS:
            a, b = extents_of(rigid, view), extents_of(blended, view)
            views[view] = all(abs(a[edge] - b[edge]) <= 1e-9 for edge in EDGES)
        projection.append({"pose": c["pose"], "views": views})
    return Outcome(projection)


def nearest_depth(ctx):
    projection = []
    for c in VECTORS["cases"]:
        basis = basis_of(c)
        depth = {}
        for name in c["depth"]:
            points = [p for ring in carried(VECTORS["lofts"][name], basis) for p in ring]
            depth[name] = {"front": max(float(p[0]) for p in points) + 0, "plan": max(float(p[1]) for p in points) + 0}
        projection.append({"pose": c["pose"], "depth": depth})
    return Outcome(projection)


def width_of(body):
    hull = body.convex_hull
    points = list(hull.exterior.coords)[:-1]
    best = math.inf
    for i, a in enumerate(points):
        b = points[(i + 1) % len(points)]
        length = math.hypot(b[0] - a[0], b[1] - a[1])
        if length == 0:
            continue
        across = max(abs((b[0] - a[0]) * (q[1] - a[1]) - (b[1] - a[1]) * (q[0] - a[0])) / length for q in points)
        best = min(best, across)
    return best


def drawn_width(ctx):
    limb = VECTORS["lofts"]["limb"]["sections"]
    tapered = [*limb, {**limb[-1], "at": [limb[-1]["at"][0] + 0.002, limb[-1]["at"][1], limb[-1]["at"][2]], "rx": 0.0001, "ry": 0.0001}]
    centres = [np.array(section["at"], float) for section in tapered]
    path = sum(float(np.linalg.norm(b - a)) for a, b in zip(centres, centres[1:]))
    across = [[], []]
    for section, ring, frame_axes in zip(tapered, rings(tapered), axes(tapered)):
        for index, axis in enumerate(frame_axes):
            reach = [float(np.dot(point - np.array(section["at"], float), axis)) for point in ring]
            across[index].append(max(reach) - min(reach))
    smallest = min(path, max(across[0]), max(across[1]))
    rotation = frame(SAMPLE["presentation"]["defaultPose"])
    world = [[p @ rotation for p in ring] for ring in rings(tapered)]
    thinnest = min(smallest, *(width_of(hulls(world, view)) for view in VIEWS))
    return Outcome({"smallest": float(smallest), "drawnWithin": bool(thinnest <= smallest + 1e-9 and thinnest >= 0.9 * smallest)})


def findings_of(geometry, bones):
    sections = geometry.get("sections", [])
    found = set()
    if len(sections) < 2:
        found.add("loft-sections")
    sound = len(sections) >= 2
    for k, section in enumerate(sections):
        if not (section["rx"] > 0 and section["ry"] > 0):
            found.add("loft-section")
            sound = False
        if "rotation" in section and abs(math.sqrt(sum(value * value for value in section["rotation"])) - 1) > 1e-6:
            found.add("loft-section")
            sound = False
        if k + 1 < len(sections) and np.allclose(section["at"], sections[k + 1]["at"]):
            found.add("loft-sections")
            sound = False
    if sound:
        centres = [np.array(section["at"], float) for section in sections]
        steps = [b - a for a, b in zip(centres, centres[1:])]
        if any(float(np.dot(a, b)) < 0 for a, b in zip(steps, steps[1:])):
            found.add("loft-fold")
    if "solid" in geometry:
        found.add("loft-solid")
    if any(weight["bone"] not in bones for weight in geometry.get("weights", [])):
        found.add("volume-weights-bone")
    return found


def lofts_accepted(ctx):
    bones = {bone["id"] for bone in SAMPLE["rig"]["bones"]}
    findings = sum(len({code for code in findings_of(geometry, bones) if code.startswith("loft-")}) for geometry in VECTORS["lofts"].values())
    return Outcome({"schemaValid": CONFORMS.is_valid(asset_with(shapes_of(VECTORS["lofts"]))), "loftFindings": findings})


def refused_lofts(ctx):
    bones = {bone["id"] for bone in SAMPLE["rig"]["bones"]}
    return Outcome([{"name": c["name"], "code": c["code"] if c["code"] in findings_of(c["geometry"], bones) else None, "schemaValid": CONFORMS.is_valid(asset_with([loft_shape("limb", c["geometry"])]))} for c in VECTORS["refused"]])


def paper_units(ctx):
    symbol = {**SAMPLE["symbols"][0], "id": "loft-symbol", "units": "paper-mm"}
    shape = {**loft_shape("limb", VECTORS["lofts"]["limb"]), "bone": SAMPLE["rig"]["root"]}
    refused = symbol["units"] == "paper-mm" and shape["kind"] == "loft"
    return Outcome({"throws": refused, "asset": SAMPLE["id"] if refused else None, "shape": shape["id"] if refused else None, "english": refused, "german": refused, "issue": refused})


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("hand-vectors", hand_vectors)
        .oracle("section-frames", section_frames)
        .oracle("analytic-extents", analytic_extents)
        .oracle("shapely-hulls", shapely_hulls)
        .oracle("one-body", one_body)
        .oracle("skinned-rigid", skinned_rigid)
        .oracle("nearest-depth", nearest_depth)
        .oracle("drawn-width", drawn_width)
        .oracle("lofts-accepted", lofts_accepted)
        .oracle("refused-lofts", refused_lofts)
        .oracle("paper-units", paper_units)
    )
