"""🧮️ Independent oracle of the cad interaction commits: the scene, the scripted steps and the numbers every topology-editing
commit must produce, computed here with the Python standard library only (closed-form solids, interval arithmetic, polyline
geometry) — no code of the cad crates and no kernel. The Rust law `every_interaction_commits_the_result_its_fixture_declares`
reads the fixture this script writes and measures the committed topology against it.

Usage:  python3 🐍️.py --check            fixture equals what the oracle computes
        python3 🐍️.py --write RECORDED   regenerate the fixture; RECORDED is the generic driver's recorded step table
See `🧫️fixtures/🧾️interaction-commits/🔣️.json` and `🧾️commits/🦀️.rs`.
"""
import json
import math
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve()
FIXTURE = HERE.parents[2] / "🧫️fixtures" / "🧾️interaction-commits" / "🔣️.json"

SOLID_PRIMITIVE = "spatial.shape.primitive.box"
CYLINDER = "spatial.shape.solid.cylinder"
PLANE = "spatial.shape.surface.plane"

OBJECTS = [
    {"id": "box-a", "typology": SOLID_PRIMITIVE, "origin": [0, 0, 0], "extent": [2, 2, 2]},
    {"id": "box-b", "typology": SOLID_PRIMITIVE, "origin": [1, 1, 1], "extent": [2, 2, 2]},
    {"id": "box-c", "typology": SOLID_PRIMITIVE, "origin": [6, 0, 0], "extent": [1, 1, 1]},
    {"id": "box-d", "typology": SOLID_PRIMITIVE, "origin": [8.5, -2, -1], "extent": [3, 4, 3]},
    {"id": "cyl-a", "typology": CYLINDER, "origin": [10, 0, 0], "extent": [2, 2, 4]},
    {"id": "plane-1", "typology": PLANE, "origin": [0, 0, 1], "extent": [4, 4, 0.02]},
]
WIRES = {
    "w-a": [[0, 0, 0], [3, 0, 0]],
    "w-b": [[4, 1, 0], [4, 5, 0]],
    "w-c": [[0, 0, 0], [4, 0, 0], [4, 3, 0]],
    "w-cut2": [[2, -1, 0], [2, 5, 0]],
    "w-sq1": [[0, 0, 0], [4, 0, 0], [4, 4, 0], [0, 4, 0], [0, 0, 0]],
    "w-sq2": [[1, 1, 3], [3, 1, 3], [3, 3, 3], [1, 3, 3], [1, 1, 3]],
    "w-rail": [[0, 0, 0], [0, 0, 5]],
    "w-rail2": [[2, 0, 0], [2, 0, 5]],
    "w-sec": [[0, 0, 0], [1, 0, 0], [1, 1, 0], [0, 1, 0], [0, 0, 0]],
    "w-rect": [[0, 0, 0], [3, 0, 0], [3, 2, 0], [0, 2, 0], [0, 0, 0]],
    "n1": [[0, 0, 0], [3, 0, 0]],
    "n2": [[3, 0, 0], [3, 3, 0]],
    "n3": [[3, 3, 0], [0, 3, 0]],
    "n4": [[0, 3, 0], [0, 0, 0]],
    "j1": [[0, 0, 0], [2, 0, 0]],
    "j2": [[2, 0, 0], [2, 2, 0]],
    "j3": [[2, 2, 0], [0, 2, 0]],
}
SCENE = {"objects": OBJECTS, "wires": [{"id": name, "points": points} for name, points in WIRES.items()]}
BARS = {name: [f"{name}/{index + 1}" for index in range(len(points) - 1)] for name, points in WIRES.items()}
BOXES = {item["id"]: (item["origin"], [item["origin"][axis] + item["extent"][axis] for axis in range(3)]) for item in OBJECTS if item["typology"] == SOLID_PRIMITIVE}


def overlap(a, b):
    """Interval arithmetic: the axis-aligned box two boxes share, or None."""
    low = [max(a[0][axis], b[0][axis]) for axis in range(3)]
    high = [min(a[1][axis], b[1][axis]) for axis in range(3)]
    return (low, high) if all(low[axis] < high[axis] for axis in range(3)) else None


def volume(box):
    return math.prod(box[1][axis] - box[0][axis] for axis in range(3))


def polyline_length(points):
    return sum(math.dist(points[index], points[index + 1]) for index in range(len(points) - 1))


def bbox(points):
    return [[min(point[axis] for point in points) for axis in range(3)], [max(point[axis] for point in points) for axis in range(3)]]


def select(*ids):
    return {"select": list(ids)}


def event(name, **payload):
    return {"event": name, **payload}


def expect_replace(**fields):
    return {"outcomes": ["replace"], **fields}


def hand_cases():
    cases = []
    a, b, c, d = BOXES["box-a"], BOXES["box-b"], BOXES["box-c"], BOXES["box-d"]
    shared = overlap(a, b)
    union_volume = volume(a) + volume(b) - volume(shared)
    cases.append({"interaction": "solid.booleanUnion", "steps": [event("start"), select("box-a", "box-b"), event("confirm")], "expect": expect_replace(consumed=["box-a", "box-b"], created=1, typology="spatial.shape.solid.boolean-union", volume=union_volume, bounds=bbox([a[0], a[1], b[0], b[1]]))})
    cases.append({"interaction": "solid.booleanIntersection", "steps": [event("start"), select("box-a"), event("confirm"), select("box-b"), event("confirm")], "expect": expect_replace(consumed=["box-a", "box-b"], created=1, typology="spatial.shape.solid.boolean-intersection", volume=volume(shared), bounds=bbox([shared[0], shared[1]]))})
    cases.append({"interaction": "solid.booleanDifference", "steps": [event("start"), select("box-a"), event("confirm"), select("box-b"), event("confirm")], "expect": expect_replace(consumed=["box-a", "box-b"], created=1, typology="spatial.shape.solid.boolean-difference", volume=volume(a) - volume(shared), bounds=bbox([a[0], a[1]]))})
    cylinder_above_box = math.pi * 1.0 ** 2 * (4 - d[1][2])
    cases.append({"interaction": "solid.booleanDifference", "steps": [event("start"), select("cyl-a"), event("confirm"), select("box-d"), event("confirm")], "expect": expect_replace(consumed=["cyl-a", "box-d"], created=1, typology="spatial.shape.solid.boolean-difference", volume=cylinder_above_box, tolerance=1e-3)})
    half = volume(a) / 2
    cases.append({"interaction": "edit.split", "steps": [event("start"), select("box-a"), event("confirm"), select("plane-1"), event("confirm")], "expect": expect_replace(consumed=["box-a"], created=2, volume=2 * half, bounds=bbox([a[0], a[1]]))})
    cases.append({"interaction": "edit.split", "steps": [event("start"), select("w-c"), event("confirm"), select("w-cut2"), event("confirm")], "expect": expect_replace(consumed=BARS["w-c"], created=3, bars=3, wires=2, length=polyline_length(WIRES["w-c"]))})
    kept = [[2, 0, 0], [4, 0, 0], [4, 3, 0]]
    cases.append({"interaction": "edit.trim", "steps": [event("start"), select("w-cut2"), event("confirm"), select("w-c"), event("confirm")], "expect": expect_replace(consumed=BARS["w-c"], created=2, bars=2, wires=1, length=polyline_length(kept), bounds=bbox(kept))})
    joined = [[0, 0, 0], [2, 0, 0], [2, 2, 0], [0, 2, 0]]
    cases.append({"interaction": "edit.join", "steps": [event("start"), select("j1", "j2", "j3"), event("confirm")], "expect": expect_replace(consumed=BARS["j1"] + BARS["j2"] + BARS["j3"], created=3, bars=3, wires=1, length=polyline_length(joined), bounds=bbox(joined))})
    cases.append({"interaction": "edit.explode", "steps": [event("start"), select("w-c"), event("confirm")], "expect": expect_replace(consumed=BARS["w-c"], created=2, bars=2, wires=2, length=polyline_length(WIRES["w-c"]))})
    cases.append({"interaction": "edit.explode", "steps": [event("start"), select("box-c"), event("confirm")], "expect": expect_replace(consumed=["box-c"], created=6, area=6 * 1.0, bounds=bbox([c[0], c[1]]))})
    leg_a, leg_b = 4.0, 5.0
    tangent = min(leg_a, leg_b) / 2
    radius = tangent * math.tan(math.pi / 4)
    arc = radius * math.pi / 2
    cases.append({"interaction": "edit.fillet", "steps": [event("start"), select("w-a"), select("w-b")], "expect": expect_replace(consumed=BARS["w-a"] + BARS["w-b"], wires=1, length=(leg_a - tangent) + arc + (leg_b - tangent), tolerance=2e-3, bounds=[[0, 0, 0], [4, 5, 0]])})
    chamfer = math.hypot(tangent, tangent)
    cases.append({"interaction": "edit.chamfer", "steps": [event("start"), select("w-a"), select("w-b")], "expect": expect_replace(consumed=BARS["w-a"] + BARS["w-b"], created=3, bars=3, wires=1, length=(leg_a - tangent) + chamfer + (leg_b - tangent), bounds=[[0, 0, 0], [4, 5, 0]])})
    area_one, area_two, height = 16.0, 4.0, 3.0
    prismatoid = height / 3 * (area_one + area_two + math.sqrt(area_one * area_two))
    cases.append({"interaction": "surface.loft", "steps": [event("start"), select("w-sq1", "w-sq2"), event("confirm"), event("confirm"), event("dialog.ok")], "expect": expect_replace(consumed=[], created=1, typology="spatial.shape.surface.loft", volume=prismatoid, bounds=[[0, 0, 0], [4, 4, 3]], volumeBy="mesh", tolerance=1e-4)})
    cases.append({"interaction": "surface.sweep1", "steps": [event("start"), select("w-rail"), select("w-sec"), event("confirm"), event("confirm"), event("dialog.ok")], "expect": expect_replace(consumed=[], created=1, typology="spatial.shape.surface.sweep1", volume=1.0 * 1.0 * 5.0, bounds=[[0, 0, 0], [1, 1, 5]], volumeBy="mesh", tolerance=1e-4)})
    cases.append({"interaction": "surface.sweep2", "steps": [event("start"), select("w-rail"), select("w-rail2"), select("w-sec"), event("confirm"), event("dialog.ok")], "expect": expect_replace(consumed=[], created=1, typology="spatial.shape.surface.sweep2", volume=1.0 * 1.0 * 5.0, size=[1, 1, 5], volumeBy="mesh", tolerance=1e-4)})
    cases.append({"interaction": "surface.networkSrf", "steps": [event("start"), select("n1", "n2", "n3", "n4"), event("confirm"), event("dialog.ok")], "expect": expect_replace(consumed=[], created=1, typology="spatial.shape.surface.network-srf", area=9.0, bounds=[[0, 0, 0], [3, 3, 0]], tolerance=1e-4)})
    plane = next(item for item in OBJECTS if item["id"] == "plane-1")
    plane_area = plane["extent"][0] * plane["extent"][1]
    offset = 2.0
    cases.append({"interaction": "feature.offsetSurface", "steps": [select("plane-1"), event("set.distance", value=offset)], "expect": expect_replace(consumed=[], created=1, typology="spatial.shape.feature.offset-surface", area=plane_area, bounds=[[0, 0, plane["origin"][2] + offset], [4, 4, plane["origin"][2] + offset]], tolerance=1e-4)})
    rect = WIRES["w-rect"]
    depth = 4.0
    cases.append({"interaction": "feature.extrudeWire", "steps": [select("w-rect"), event("set.distance", value=depth)], "expect": expect_replace(consumed=[], created=1, typology="spatial.shape.feature.extrude-wire", volume=3.0 * 2.0 * depth, bounds=[[0, 0, 0], [3, 2, depth]], tolerance=1e-6)})
    cut_z = next(item for item in OBJECTS if item["id"] == "plane-1")["origin"][2]
    union_prelude = {"interaction": "solid.booleanUnion", "steps": [event("start"), select("box-a", "box-b"), event("confirm")]}
    extrude_prelude = {"interaction": "feature.extrudeWire", "steps": [select("w-rect"), event("set.distance", value=depth)]}
    loft_prelude = {"interaction": "surface.loft", "steps": [event("start"), select("w-sq1", "w-sq2"), event("confirm"), event("confirm"), event("dialog.ok")]}
    split_steps = [event("start"), select("$created.0"), event("confirm"), select("plane-1"), event("confirm")]
    union_volume = volume(a) + volume(b) - volume(shared)
    cases.append({"interaction": "edit.split", "prelude": [union_prelude], "steps": split_steps, "expect": expect_replace(created=2, volume=union_volume, bounds=bbox([a[0], a[1], b[0], b[1]]))})
    cases.append({"interaction": "edit.split", "prelude": [extrude_prelude], "steps": split_steps, "expect": expect_replace(created=2, volume=3.0 * 2.0 * depth, bounds=[[0, 0, 0], [3, 2, depth]], tolerance=1e-6)})
    cases.append({"interaction": "edit.split", "prelude": [loft_prelude], "steps": split_steps, "expect": expect_replace(created=2, volume=prismatoid, bounds=[[0, 0, 0], [4, 4, 3]], volumeBy="mesh", tolerance=1e-4)})
    trim_steps = [event("start"), select("plane-1"), event("confirm"), select("$created.0"), event("confirm")]
    cases.append({"interaction": "edit.trim", "prelude": [extrude_prelude], "steps": trim_steps, "expect": expect_replace(created=1, volume=3.0 * 2.0 * (depth - cut_z), bounds=[[0, 0, cut_z], [3, 2, depth]], tolerance=1e-6)})
    side = lambda z: 4.0 - 2.0 * z / 3.0
    upper_loft = sum(side(cut_z + (index + 0.5) * (height - cut_z) / 20000) ** 2 for index in range(20000)) * (height - cut_z) / 20000
    cases.append({"interaction": "edit.trim", "prelude": [loft_prelude], "steps": trim_steps, "expect": expect_replace(created=1, volume=upper_loft, bounds=[[0.0, 0.0, cut_z], [4, 4, height]], volumeBy="mesh", tolerance=1e-4)})
    line, lift = WIRES["w-a"], 2.0
    cases.append({"interaction": "surface.extrudeCrv", "steps": [event("start"), select("w-a"), event("confirm"), event("set.distance", value=lift)], "expect": expect_replace(consumed=[], created=1, typology="spatial.shape.surface.extrude-crv", area=polyline_length(line) * lift, bounds=[[0, 0, 0], [3, 0, lift]], tolerance=1e-4)})
    hit = [1, 1, 2]
    cases.append({"interaction": "entity.createAnchor", "steps": [select("box-a"), event("pointer.down", point=hit)], "expect": expect_replace(consumed=[], created=1, typology="spatial.shape.entity.anchor", objects=[{"typology": "spatial.shape.entity.anchor", "origin": hit, "extent": [0.1, 0.1, 0.1]}])})
    far_corner = [b[1][axis] for axis in range(3)]
    cases.append({"interaction": "measure.distance", "steps": [select("box-a#0"), select("box-b#7")], "expect": {"outcomes": ["measured"], "quantity": "distance", "value": math.dist(a[0], far_corner)}})
    cases.append({"interaction": "measure.area", "steps": [select("plane-1")], "expect": {"outcomes": ["measured"], "quantity": "area", "value": plane_area}})
    return cases


P1, P2, P3 = [1.5, 1, 0], [3, 2, 0], [4.5, 3, 0]
TRANSFORMS = {"transform.move": "move", "transform.copy": "copy", "transform.mirror": "copy", "transform.rotate": "rotate", "transform.scale1d": "scale", "transform.scale3d": "scale"}


def regular_polygon_length(radius, segments):
    return segments * 2 * radius * math.sin(math.pi / segments)


def recorded_expect(interaction):
    """What the generic driver's recorded script (picks P1 P2 P3, entry 2) must commit, by the interaction's meaning."""
    radius = math.dist(P1, P2)
    objects = lambda typology, origin, extent: [{"typology": typology, "origin": origin, "extent": extent}]
    if interaction in TRANSFORMS:
        return {"outcomes": [TRANSFORMS[interaction]]}
    if interaction == "primitive.box":
        return {"outcomes": ["objects"], "created": 1, "objects": objects(SOLID_PRIMITIVE, P1, [P2[0] - P1[0], P2[1] - P1[1], 2])}
    if interaction == "solid.sphere":
        return {"outcomes": ["objects"], "created": 1, "objects": objects("spatial.shape.solid.sphere", P1, [2 * radius] * 3)}
    if interaction == "solid.cylinder":
        return {"outcomes": ["objects"], "created": 1, "objects": objects(CYLINDER, P1, [2 * radius, 2 * radius, 2])}
    if interaction == "surface.plane":
        return {"outcomes": ["objects"], "created": 1, "objects": objects(PLANE, P1, [P2[0] - P1[0], P2[1] - P1[1], 0.02])}
    if interaction in ("curve.line", "curve.construct"):
        outcomes = ["objects", "delegated"] if interaction == "curve.construct" else ["objects"]
        return {"outcomes": outcomes, "created": 1, "bars": 1, "wires": 1, "length": radius}
    if interaction == "curve.polyline":
        return {"outcomes": ["objects"], "created": 3, "bars": 3, "wires": 1, "length": radius + math.dist(P2, P3) + math.dist(P3, P1)}
    if interaction == "curve.circle":
        return {"outcomes": ["objects"], "created": 32, "bars": 32, "wires": 1, "length": regular_polygon_length(radius, 32)}
    if interaction == "curve.arc":
        return {"outcomes": ["objects"], "created": 2, "bars": 2, "wires": 1, "length": 4 * radius * math.sin(math.radians(0.5))}
    if interaction in ("curve.controlPointCurve", "curve.interpolateCurve"):
        return {"outcomes": ["objects"], "created": 2, "bars": 2, "wires": 1, "length": math.dist(P1, P2) + math.dist(P2, P3)}
    if interaction == "surface.construct":
        return {"outcomes": ["objects", "delegated"], "created": 1, "objects": objects(PLANE, P1, [P2[0] - P1[0], P2[1] - P1[1], 0.02])}
    if interaction == "energy.energy.constructBasePlate":
        flat = [P2[0] - P1[0], P2[1] - P1[1]]
        return {"outcomes": ["objects", "delegated", "objects"], "created": 2, "objects": objects(PLANE, P1, flat + [0.02]) + objects("energy.energy.baseplate", P1, flat + [0.25])}
    return {"outcomes": ["objects"], "created": 1}


def build(recorded):
    cases = hand_cases()
    handled = {case["interaction"] for case in cases}
    for row in recorded:
        if row["interaction"] not in handled:
            cases.append({"interaction": row["interaction"], "steps": row["steps"], "expect": recorded_expect(row["interaction"])})
    return {"schema": "cad.interaction-commits/1", "scene": SCENE, "cases": cases}


def main(argv):
    if argv[:1] == ["--write"]:
        recorded = json.load(open(argv[1])) if len(argv) > 1 else []
        FIXTURE.write_text(json.dumps(build(recorded), indent=1, ensure_ascii=False) + "\n")
        return 0
    fixture = json.loads(FIXTURE.read_text())
    recorded = [{"interaction": case["interaction"], "steps": case["steps"]} for case in fixture["cases"]]
    expected = build(recorded)
    if fixture != expected:
        for ours, theirs in zip(expected["cases"], fixture["cases"]):
            if ours != theirs:
                print("fixture differs from the oracle:", ours["interaction"])
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
