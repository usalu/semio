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


def cut_at_x(points, x):
    """The two runs of a polyline crossing the plane `x` once, the crossing found by linear interpolation."""
    for index, (a, b) in enumerate(zip(points, points[1:])):
        if (a[0] - x) * (b[0] - x) < 0:
            t = (x - a[0]) / (b[0] - a[0])
            crossing = [a[axis] + (b[axis] - a[axis]) * t for axis in range(3)]
            crossing = [int(value) if value == int(value) else value for value in crossing]
            return points[: index + 1] + [crossing], [crossing] + points[index + 1 :]
    raise ValueError("the polyline does not cross the plane")


def expect_curves(consumed, curves, **fields):
    """A wire edit: one exact curve per run. `ends`, `closed`, `degree` and `controlPoints` describe the first one."""
    first = curves[0]
    return expect_replace(consumed=consumed, created=len(curves), wires=len(curves), length=sum(polyline_length(curve) for curve in curves), ends=[first[0], first[-1]], closed=False, degree=1, controlPoints=first, **fields)


def hand_cases():
    cases = []
    a, b, c, d = BOXES["box-a"], BOXES["box-b"], BOXES["box-c"], BOXES["box-d"]
    shared = overlap(a, b)
    union_volume = volume(a) + volume(b) - volume(shared)
    cases.append({"interaction": "solid.booleanUnion", "steps": [event("start"), select("box-a", "box-b"), event("confirm")], "expect": expect_replace(consumed=["box-a", "box-b"], created=1, typology="spatial.shape.solid.boolean-union", volume=union_volume, bounds=bbox([a[0], a[1], b[0], b[1]]))})
    cases.append({"interaction": "solid.booleanIntersection", "steps": [event("start"), select("box-a"), event("confirm"), select("box-b"), event("confirm")], "expect": expect_replace(consumed=["box-a", "box-b"], created=1, typology="spatial.shape.solid.boolean-intersection", volume=volume(shared), bounds=bbox([shared[0], shared[1]]))})
    cases.append({"interaction": "solid.booleanDifference", "steps": [event("start"), select("box-a"), event("confirm"), select("box-b"), event("confirm")], "expect": expect_replace(consumed=["box-a", "box-b"], created=1, typology="spatial.shape.solid.boolean-difference", volume=volume(a) - volume(shared), bounds=bbox([a[0], a[1]]))})
    cases.append({"interaction": "solid.booleanDifference", "steps": [event("start"), select("box-a"), event("confirm"), select("box-a", "box-b"), event("confirm")], "expect": expect_replace(consumed=["box-a", "box-b"], created=1, typology="spatial.shape.solid.boolean-difference", volume=volume(a) - volume(shared), bounds=bbox([a[0], a[1]]))})
    cases.append({"interaction": "solid.booleanIntersection", "steps": [event("start"), select("box-a"), event("confirm"), select("box-a", "box-b"), event("confirm")], "expect": expect_replace(consumed=["box-a", "box-b"], created=1, typology="spatial.shape.solid.boolean-intersection", volume=volume(shared), bounds=bbox([shared[0], shared[1]]))})
    cylinder_above_box = math.pi * 1.0 ** 2 * (4 - d[1][2])
    cases.append({"interaction": "solid.booleanDifference", "steps": [event("start"), select("cyl-a"), event("confirm"), select("box-d"), event("confirm")], "expect": expect_replace(consumed=["cyl-a", "box-d"], created=1, typology="spatial.shape.solid.boolean-difference", volume=cylinder_above_box, tolerance=1e-3)})
    half = volume(a) / 2
    cases.append({"interaction": "edit.split", "steps": [event("start"), select("box-a"), event("confirm"), select("plane-1"), event("confirm")], "expect": expect_replace(consumed=["box-a"], created=2, volume=2 * half, bounds=bbox([a[0], a[1]]))})
    before, after = cut_at_x(WIRES["w-c"], WIRES["w-cut2"][0][0])
    cases.append({"interaction": "edit.split", "steps": [event("start"), select("w-c"), event("confirm"), select("w-cut2"), event("confirm")], "expect": expect_curves(["w-c"], [before, after])})
    cases.append({"interaction": "edit.trim", "steps": [event("start"), select("w-cut2"), event("confirm"), select("w-c"), event("confirm")], "expect": expect_curves(["w-c"], [after], bounds=bbox(after))})
    joined = [[0, 0, 0], [2, 0, 0], [2, 2, 0], [0, 2, 0]]
    cases.append({"interaction": "edit.join", "steps": [event("start"), select("j1", "j2", "j3"), event("confirm")], "expect": expect_curves(["j1", "j2", "j3"], [joined], bounds=bbox(joined))})
    cases.append({"interaction": "edit.explode", "steps": [event("start"), select("w-c"), event("confirm")], "expect": expect_curves(["w-c"], [list(pair) for pair in zip(WIRES["w-c"], WIRES["w-c"][1:])])})
    cases.append({"interaction": "edit.explode", "steps": [event("start"), select("box-c"), event("confirm")], "expect": expect_replace(consumed=["box-c"], created=6, area=6 * 1.0, bounds=bbox([c[0], c[1]]))})
    leg_a, leg_b = 4.0, 5.0
    tangent = min(polyline_length(WIRES["w-a"]), polyline_length(WIRES["w-b"])) / 2
    radius = tangent * math.tan(math.pi / 4)
    arc = radius * math.pi / 2
    ends = [WIRES["w-a"][0], WIRES["w-b"][-1]]
    cases.append({"interaction": "edit.fillet", "steps": [event("start"), select("w-a"), select("w-b"), event("confirm")], "expect": expect_replace(consumed=["w-a", "w-b"], created=1, wires=1, length=(leg_a - tangent) + arc + (leg_b - tangent), ends=ends, closed=False, bounds=[[0, 0, 0], [4, 5, 0]])})
    chamfer = math.hypot(tangent, tangent)
    chamfered = [ends[0], [leg_a - tangent, 0, 0], [leg_a, tangent, 0], ends[1]]
    cases.append({"interaction": "edit.chamfer", "steps": [event("start"), select("w-a"), select("w-b"), event("confirm")], "expect": expect_curves(["w-a", "w-b"], [chamfered], bounds=[[0, 0, 0], [4, 5, 0]])})
    assert math.isclose(polyline_length(chamfered), (leg_a - tangent) + chamfer + (leg_b - tangent))
    area_one, area_two, height = 16.0, 4.0, 3.0
    prismatoid = height / 3 * (area_one + area_two + math.sqrt(area_one * area_two))
    cases.append({"interaction": "surface.loft", "steps": [event("start"), select(*BARS["w-sq1"], *BARS["w-sq2"]), event("confirm"), event("confirm"), event("dialog.ok")], "expect": expect_replace(consumed=[], created=1, typology="spatial.shape.surface.loft", volume=prismatoid, bounds=[[0, 0, 0], [4, 4, 3]], tolerance=1e-4)})
    cases.append({"interaction": "surface.sweep1", "steps": [event("start"), select("w-rail"), select("w-sec"), event("confirm"), event("confirm"), event("dialog.ok")], "expect": expect_replace(consumed=[], created=1, typology="spatial.shape.surface.sweep1", volume=1.0 * 1.0 * 5.0, bounds=[[0, 0, 0], [1, 1, 5]], tolerance=1e-4)})
    cases.append({"interaction": "surface.sweep2", "steps": [event("start"), select("w-rail"), select("w-rail2"), select("w-sec"), event("confirm"), event("dialog.ok")], "expect": expect_replace(consumed=[], created=1, typology="spatial.shape.surface.sweep2", volume=1.0 * 1.0 * 5.0, size=[1, 1, 5], tolerance=1e-4)})
    cases.append({"interaction": "surface.networkSrf", "steps": [event("start"), select("n1", "n2", "n3", "n4"), event("confirm"), event("dialog.ok")], "expect": expect_replace(consumed=[], created=1, typology="spatial.shape.surface.network-srf", area=9.0, bounds=[[0, 0, 0], [3, 3, 0]], tolerance=1e-4)})
    plane = next(item for item in OBJECTS if item["id"] == "plane-1")
    plane_area = plane["extent"][0] * plane["extent"][1]
    offset = 2.0
    cases.append({"interaction": "feature.offsetSurface", "steps": [select("plane-1"), event("set.distance", value=offset), event("confirm")], "expect": expect_replace(consumed=[], created=1, typology="spatial.shape.feature.offset-surface", area=plane_area, bounds=[[0, 0, plane["origin"][2] + offset], [4, 4, plane["origin"][2] + offset]], tolerance=1e-4)})
    rect = WIRES["w-rect"]
    depth = 4.0
    cases.append({"interaction": "feature.extrudeWire", "steps": [select("w-rect"), event("set.distance", value=depth), event("confirm")], "expect": expect_replace(consumed=[], created=1, typology="spatial.shape.feature.extrude-wire", volume=3.0 * 2.0 * depth, bounds=[[0, 0, 0], [3, 2, depth]], tolerance=1e-6)})
    cut_z = next(item for item in OBJECTS if item["id"] == "plane-1")["origin"][2]
    union_prelude = {"interaction": "solid.booleanUnion", "steps": [event("start"), select("box-a", "box-b"), event("confirm")]}
    extrude_prelude = {"interaction": "feature.extrudeWire", "steps": [select("w-rect"), event("set.distance", value=depth), event("confirm")]}
    loft_prelude = {"interaction": "surface.loft", "steps": [event("start"), select(*BARS["w-sq1"], *BARS["w-sq2"]), event("confirm"), event("confirm"), event("dialog.ok")]}
    split_steps = [event("start"), select("$created.0"), event("confirm"), select("plane-1"), event("confirm")]
    union_volume = volume(a) + volume(b) - volume(shared)
    cases.append({"interaction": "edit.split", "prelude": [union_prelude], "steps": split_steps, "expect": expect_replace(created=2, volume=union_volume, bounds=bbox([a[0], a[1], b[0], b[1]]))})
    cases.append({"interaction": "edit.split", "prelude": [extrude_prelude], "steps": split_steps, "expect": expect_replace(created=2, volume=3.0 * 2.0 * depth, bounds=[[0, 0, 0], [3, 2, depth]], tolerance=1e-6)})
    cases.append({"interaction": "edit.split", "prelude": [loft_prelude], "steps": split_steps, "expect": expect_replace(created=2, volume=prismatoid, bounds=[[0, 0, 0], [4, 4, 3]], tolerance=1e-4)})
    trim_steps = [event("start"), select("plane-1"), event("confirm"), select("$created.0"), event("confirm")]
    cases.append({"interaction": "edit.trim", "prelude": [extrude_prelude], "steps": trim_steps, "expect": expect_replace(created=1, volume=3.0 * 2.0 * (depth - cut_z), bounds=[[0, 0, cut_z], [3, 2, depth]], tolerance=1e-6)})
    side = lambda z: 4.0 - 2.0 * z / 3.0
    upper_loft = sum(side(cut_z + (index + 0.5) * (height - cut_z) / 20000) ** 2 for index in range(20000)) * (height - cut_z) / 20000
    cases.append({"interaction": "edit.trim", "prelude": [loft_prelude], "steps": trim_steps, "expect": expect_replace(created=1, volume=upper_loft, bounds=[[cut_z / 3.0, cut_z / 3.0, cut_z], [cut_z / 3.0 + side(cut_z), cut_z / 3.0 + side(cut_z), height]], tolerance=1e-4)})
    line, lift = WIRES["w-a"], 2.0
    cases.append({"interaction": "surface.extrudeCrv", "steps": [event("start"), select("w-a"), event("confirm"), event("set.distance", value=lift)], "expect": expect_replace(consumed=[], created=1, typology="spatial.shape.surface.extrude-crv", area=polyline_length(line) * lift, bounds=[[0, 0, 0], [3, 0, lift]], tolerance=1e-4)})
    hit = [1, 1, 2]
    cases.append({"interaction": "entity.createAnchor", "steps": [select("box-a"), event("pointer.down", point=hit)], "expect": expect_replace(consumed=[], created=1, typology="spatial.shape.entity.anchor", objects=[{"typology": "spatial.shape.entity.anchor", "origin": hit, "extent": [0.1, 0.1, 0.1]}])})
    far_corner = [b[1][axis] for axis in range(3)]
    cases.append({"interaction": "measure.distance", "steps": [select("box-a#0"), select("box-b#7"), event("confirm")], "expect": {"outcomes": ["measured"], "quantity": "distance", "value": math.dist(a[0], far_corner)}})
    cases.append({"interaction": "measure.area", "steps": [select("plane-1"), event("confirm")], "expect": {"outcomes": ["measured"], "quantity": "area", "value": plane_area}})
    cases.append({"interaction": "measure.volume", "steps": [select("box-d"), event("confirm")], "expect": {"outcomes": ["measured"], "quantity": "volume", "value": volume(d)}})
    cylinder = next(item for item in OBJECTS if item["id"] == "cyl-a")["extent"]
    cases.append({"interaction": "measure.volume", "steps": [select("cyl-a"), event("confirm")], "expect": {"outcomes": ["measured"], "quantity": "volume", "value": math.pi * (cylinder[0] / 2) ** 2 * cylinder[2], "tolerance": 1e-4}})
    cases.extend(box_cases())
    cases.extend(energy_structure_cases())
    return cases


def box_expect(origin, extent):
    return {"outcomes": ["objects"], "created": 1, "objects": [{"typology": SOLID_PRIMITIVE, "origin": origin, "extent": extent}]}


def box_cases():
    """Every box sub-mode that commits: the footprint arithmetic is closed-form per mode, written out here independently."""
    down = lambda x, y: event("pointer.down", point=[x, y, 0])
    start = lambda *modes: [event("start")] + [event(mode) for mode in modes]
    sign = lambda value: -1 if value < 0 else 1
    cases = [{"interaction": "primitive.box", "steps": start("mode.diagonal") + [event("pointer.down", point=[1.5, 1, 0]), event("pointer.down", point=[3, 2, 0]), event("set.height", value=2), event("confirm")], "expect": box_expect([1.5, 1, 0], [1.5, 1, 2])}]
    for anchor, tip in (([1, 1], [4, 2]), ([1, 1], [-1, 2.5])):
        side = max(abs(tip[0] - anchor[0]), abs(tip[1] - anchor[1]))
        far = [anchor[0] + side * sign(tip[0] - anchor[0]), anchor[1] + side * sign(tip[1] - anchor[1])]
        cases.append({"interaction": "primitive.box", "steps": start() + [down(*anchor), event("mode.cube"), event("pointer.move", point=[tip[0], tip[1], 0]), down(*tip)], "expect": box_expect([min(anchor[0], far[0]), min(anchor[1], far[1]), 0], [side, side, side])})
    a, b = [0, 0], [2, 3]
    side = max(b[0] - a[0], b[1] - a[1])
    cases.append({"interaction": "primitive.box", "steps": start("mode.diagonal") + [down(*a), event("mode.cube"), down(*b)], "expect": box_expect([0, 0, 0], [side, side, side])})
    center = [5, 5]
    for tip, height in (([7, 6], 2), ([4, 3.5], 1.5)):
        half = [abs(tip[0] - center[0]), abs(tip[1] - center[1])]
        cases.append({"interaction": "primitive.box", "steps": start("mode.center") + [down(*center), event("pointer.move", point=[tip[0], tip[1], 0]), down(*tip), event("set.height", value=height), event("confirm")], "expect": box_expect([center[0] - half[0], center[1] - half[1], 0], [2 * half[0], 2 * half[1], height])})
    tip = [7, 6]
    half = max(abs(tip[0] - center[0]), abs(tip[1] - center[1]))
    cases.append({"interaction": "primitive.box", "steps": start("mode.center") + [down(*center), event("mode.cube"), down(*tip)], "expect": box_expect([center[0] - half, center[1] - half, 0], [2 * half] * 3)})
    for drag, base in ((2.5, 0), (-2.5, -2.5)):
        cases.append({"interaction": "primitive.box", "steps": start() + [down(1, 1), down(5, 4), event("pointer.move", point=[5, 4, drag]), event("confirm")], "expect": box_expect([1, 1, base], [4, 3, 2.5])})
    cases.append({"interaction": "solid.cylinder", "steps": start() + [down(0, 0), down(2, 0), event("pointer.move", point=[2, 0, -3]), event("pointer.down", point=[2, 0, -3])], "expect": {"outcomes": ["objects"], "created": 1, "objects": [{"typology": CYLINDER, "origin": [0, 0, -3], "extent": [4, 4, 3]}]}})
    cases.extend(oriented_box_cases())
    cases.extend(area_cases())
    cases.extend(building_cases())
    return cases


PLACE_INTERACTIONS = ["Railing", "Door", "Wall", "Window", "Beam"]
PAIRS = (((1.5, 1, 0), (3, 2, 0)), ((3, 4, 0), (0.5, 1, 0)), ((1, 1, 0), (1.6, 1.45, 0)), ((2, 2, 0), (2, 2.4, 0)))


def framed(typology, a, b):
    """The local frame of a plan run from `a` to `b`: a box placer taking offsets along, across (left positive) and up, plus the run length."""
    length = math.hypot(b[0] - a[0], b[1] - a[1])
    along = ((b[0] - a[0]) / length, (b[1] - a[1]) / length)

    def box(x, y, z, dx, dy, dz):
        return {"typology": typology, "origin": [a[0] + along[0] * x - along[1] * y, a[1] + along[1] * x + along[0] * y, a[2] + z], "extent": [dx, dy, dz], "yaw": math.atan2(along[1], along[0])}

    return box, length


def objects_case(interaction, steps, objects):
    """A building tool's parts carry exact topology, which only a replacement consuming nothing can hold."""
    return {"interaction": interaction, "steps": steps, "expect": {"outcomes": ["replace"], "created": len(objects), "objects": objects}}


def picked(p1, p2):
    return [event("start"), event("pointer.down", point=list(p1)), event("pointer.down", point=list(p2))]


def wall_cases():
    """A `0.2 x 2.7` wall bar per segment, centred on the picked line."""
    cases = []
    for p1, p2 in PAIRS:
        box, length = framed("building.building.wall", p1, p2)
        cases.append(objects_case("building.building.placeWall", picked(p1, p2) + [event("confirm")], [box(0, -0.1, 0, length, 0.2, 2.7)]))
    return cases


def beam_cases():
    """A `0.3 x 0.5` beam centred on the picked line, hanging below its `3.0` top elevation."""
    cases = []
    for p1, p2 in PAIRS:
        box, length = framed("building.building.beam", p1, p2)
        cases.append(objects_case("building.building.placeBeam", picked(p1, p2), [box(0, -0.15, 2.5, length, 0.3, 0.5)]))
    return cases


def railing_objects(p1, p2, height, spacing, infill):
    """One open railing run: posts every `length / bays`, a handrail on top, then balusters (clear gap at most `0.12`), one panel per bay or two rails, and the post that ends the run."""
    box, length = framed("building.building.railing", p1, p2)
    bays = max(math.ceil(length / spacing - 1e-9), 1)
    bay = length / bays
    parts = [box(index * bay - 0.025, -0.025, 0, 0.05, 0.05, height - 0.05) for index in range(bays)]
    parts.append(box(0, -0.03, height - 0.05, length, 0.06, 0.05))
    if infill == "panel":
        parts += [box(index * bay + 0.035, -0.006, 0.1, bay - 0.07, 0.012, height - 0.25) for index in range(bays)]
    elif infill == "rails":
        parts += [box(0, -0.015, (index + 1) * height / 3, length, 0.03, 0.03) for index in range(2)]
    else:
        parts.append(box(0, -0.015, 0.08, length, 0.03, 0.02))
        clear = bay - 0.05
        bars = max(math.ceil((clear - 0.12) / 0.14 - 1e-9), 0)
        gap = (clear - bars * 0.02) / (bars + 1)
        parts += [box(index * bay + 0.025 + (bar + 1) * gap + bar * 0.02, -0.01, 0.1, 0.02, 0.02, height - 0.15) for index in range(bays) for bar in range(bars)]
    parts.append(box(length - 0.025, -0.025, 0, 0.05, 0.05, height - 0.05))
    return parts


def railing_cases():
    cases = []
    rows = ((PAIRS[0], [], 1.0, "balusters"), (PAIRS[1], ["mode.infill"], 1.0, "panel"), (((20, 1, 0), (20.3, 1.2, 0)), ["mode.infill", "mode.infill"], 1.0, "rails"), (PAIRS[3], ["mode.use", "mode.use"], 1.1, "balusters"))
    for (p1, p2), modes, height, infill in rows:
        steps = [event("start")] + [event(mode) for mode in modes] + picked(p1, p2)[1:] + [event("confirm")]
        cases.append(objects_case("building.building.placeRailing", steps, railing_objects(p1, p2, height, 1.5, infill)))
    return cases


HOST_WALL = [{"interaction": "building.building.placeWall", "steps": picked((0, 0, 0), (5, 0, 0)) + [event("confirm")]}]
HOST_BOUNDS = [[0, -0.1, 0], [5, 0.1, 2.7]]


def hosted_case(interaction, steps):
    """A door or window cut into the `5 m` host wall: the host is replaced and nothing reaches beyond the wall's own bounds."""
    return {"interaction": interaction, "prelude": HOST_WALL, "steps": steps, "expect": {"outcomes": ["replace"], "bounds": HOST_BOUNDS}}


def door_cases():
    aim = [event("start"), event("pointer.move", point=[2.5, 0, 0])]
    place = [event("pointer.down", point=[2.5, 0, 0]), event("confirm")]
    scripts = (aim + place, [*aim, event("set.offset", value=1.2), event("confirm")], [*aim, event("mode.width"), event("mode.hinge"), event("mode.swing"), *place], [event("start"), event("pointer.move", point=[0.1, 0, 0]), event("confirm")])
    return [hosted_case("building.building.placeDoor", steps) for steps in scripts]


def window_cases():
    aim = [event("start"), event("pointer.move", point=[2.5, 0, 0])]
    place = [event("pointer.down", point=[2.5, 0, 0]), event("confirm")]
    scripts = (aim + place, [*aim, event("pointer.down", point=[2.5, 0, 0]), event("set.sill", value=0.6), event("confirm")], [*aim, event("mode.morePanes"), event("mode.height"), *place], [*aim, event("set.offset", value=0.5), event("confirm")])
    return [hosted_case("building.building.placeWindow", steps) for steps in scripts]


LINEAR_CASES = {"building.building.placeRailing": railing_cases, "building.building.placeDoor": door_cases, "building.building.placeWall": wall_cases, "building.building.placeWindow": window_cases, "building.building.placeBeam": beam_cases}


def building_cases():
    """Every `aec.building` two-point and hosted placement."""
    return [case for name in PLACE_INTERACTIONS for case in LINEAR_CASES[f"building.building.place{name}"]()]


RUNS = (PAIRS[0], PAIRS[1], ((1, 8, 0), (1.6, 8.8, 0)), ((4, 8, 0), (4, 8.6, 0)))
RECTS = (*RUNS[:3], ((4, 8, 0), (4.6, 8.6, 0)))


def block(typology, origin, extent, yaw=None):
    part = {"typology": typology, "origin": list(origin), "extent": list(extent)}
    return part if yaw is None else {**part, "yaw": yaw}


def corner(p1, p2):
    return [min(p1[0], p2[0]), min(p1[1], p2[1]), p1[2]], abs(p2[0] - p1[0]), abs(p2[1] - p1[1])


def downs(*points):
    return [event("mode.2points")] + [event("pointer.down", point=list(point)) for point in points]


def confirms(count):
    return [event("confirm")] * count


def wall_tool_cases(interaction, typology, thickness, before, after):
    """A wall bar centred on the picked baseline, `2 m` high."""
    cases = []
    for p1, p2 in RUNS:
        box, length = framed(typology, p1, p2)
        cases.append(objects_case(interaction, downs(p1, p2) + confirms(before) + [event("set.height", value=2.0)] + confirms(after), [box(0, -thickness / 2, 0, length, thickness, 2.0)]))
    return cases


def energy_structure_cases():
    """The `aec.building.energy`, reinforced concrete and finite element tools, each from the closed-form geometry of its element."""
    cases = []
    for p1, p2 in RECTS:
        low, width, depth = corner(p1, p2)
        cases.append(objects_case("energy.energy.constructHull", downs(p1, p2) + [event("set.height", value=2.0), event("confirm")], [block("energy.energy.hull", low, [width, depth, 2.0])]))
        cases.append(objects_case("energy.energy.constructRoof", downs(p1, p2) + confirms(2), [block("energy.energy.roof", low, [width, depth, 0.25])]))
        cases.append(objects_case("energy.energy.constructBasePlate", [event("mode.rectangle")] + downs(p1, p2)[1:] + confirms(1), [block("energy.energy.baseplate", low, [width, depth, 0.25])]))
        cases.append(objects_case("structure.structure.constructOneWayReinforcedConcreteSlab", downs(p1, p2) + confirms(1) + [event("set.height", value=0.25)] + confirms(2), [block("structure.structure.onewayreinforcedconcreteslab", low, [width, depth, 0.25])]))
        du, dv = width / 2, depth / 2
        cases.append(objects_case("structure.surfacefem.constructSurfaceElement", downs(p1, p2) + [event("set.divisions", value=2), event("mode.axis"), event("set.divisions", value=2)] + confirms(1),
                                  [block("structure.surfacefem.surfaceelement", [low[0] + i * du, low[1] + j * dv, low[2]], [du, dv, 0.2], 0) for j in range(2) for i in range(2)]))
        cases.append(objects_case("structure.solidfem.constructSolidElement", downs(p1, p2) + [event("set.height", value=2.0)] + confirms(2),
                                  [block("structure.solidfem.solidelement", [low[0] + i * du, low[1] + j * dv, low[2] + k], [du, dv, 1.0], 0) for k in range(2) for j in range(2) for i in range(2)]))
    plane = next(item for item in OBJECTS if item["id"] == "plane-1")
    cases.append(objects_case("energy.energy.constructBasePlate", [event("mode.surface"), select("plane-1"), event("confirm")], [block("energy.energy.baseplate", plane["origin"], [plane["extent"][0], plane["extent"][1], 0.25])]))
    cases.extend(wall_tool_cases("energy.energy.constructExternalWall", "energy.energy.externalwall", 0.2, 0, 2))
    cases.extend(wall_tool_cases("structure.structure.constructReinforcedConcreteInternalWall", "structure.structure.reinforcedconcreteinternalwall", 0.2, 1, 2))
    cases.extend(wall_tool_cases("structure.structure.constructReinforcedConcreteExternalWall", "structure.structure.reinforcedconcreteexternalwall", 0.25, 0, 2))
    for p1, p2 in RUNS:
        cases.append(objects_case("structure.structure.constructReinforcedConcreteColumn", downs(p1) + confirms(1) + [event("set.height", value=2.0)] + confirms(2),
                                  [block("structure.structure.reinforcedconcretecolumn", [p1[0] - 0.15, p1[1] - 0.15, p1[2]], [0.3, 0.3, 2.0], 0)]))
        box, length = framed("structure.linefem.lineelement", p1, p2)
        cases.append(objects_case("structure.linefem.constructLineElement", downs(p1, p2) + confirms(3), [box(index * length / 4, -0.1, -0.1, length / 4, 0.2, 0.2) for index in range(4)]))
    aim = [event("pointer.move", point=[2.5, 0, 0]), event("pointer.down", point=[2.5, 0, 0])]
    span = [event("mode.2points"), event("pointer.move", point=[1, 0, 0]), event("pointer.down", point=[1, 0, 0]), event("pointer.move", point=[3, 0, 0]), event("pointer.down", point=[3, 0, 0])]
    for steps in (aim + confirms(1), [*aim, event("set.offset", value=0.5), *confirms(1)], [*aim, event("set.offset", value=0.5), event("set.count", value=2), event("set.spacing", value=2.0), event("confirm")], span + confirms(1)):
        cases.append(hosted_case("energy.energy.constructWindows", steps))
    return cases


def area_cases():
    """Slab, ceiling, roof, stair, foundation, column and concrete placements: every expected box is written out here from the
    picked points and the typed values, independently of the statecharts. A rectangular column section is a box like any
    other part, so its origin is the minimum corner."""
    down = lambda x, y: event("pointer.down", point=[x, y, 0])
    typed = lambda field, value: event(f"set.{field}", value=value)
    start = lambda *steps: [event("start"), *steps]
    confirm = event("confirm")

    def case(interaction, typology, steps, *boxes):
        objects = [{"typology": typology, "origin": origin, "extent": extent, **({"yaw": yaw} if yaw else {}), **({"mitre": mitre[0]} if mitre else {})} for origin, extent, yaw, *mitre in boxes]
        return objects_case(interaction, steps, objects)

    slab = lambda steps, *boxes: case("building.building.placeSlab", "building.building.slab", steps, *boxes)
    ceiling = lambda steps, *boxes: case("building.building.placeCeiling", "building.building.ceiling", steps, *boxes)
    roof = lambda steps, *boxes: case("building.building.placeRoof", "building.building.roof", steps, *boxes)
    stair = lambda steps, *boxes: case("building.building.placeStair", "building.building.stair", steps, *boxes)
    footing = lambda steps, *boxes: case("building.building.placeFoundation", "building.building.foundation", steps, *boxes)
    column = lambda steps, *boxes: case("building.building.placeColumn", "building.building.column", steps, *boxes)
    mushroom = lambda steps, *boxes: case("building.mushroomcolumn.placeMushroomColumn", "building.mushroomcolumn", steps, *boxes)
    wall = lambda steps, *boxes: case("building.wall.placeConcreteWall", "building.wall", steps, *boxes)

    riser, comfortable = 3.0 / 17, 0.63 - 2 * 3.0 / 17
    straight = [([20 + index * 0.375, 0, index * riser], [0.375, 1.0, riser], 0) for index in range(16)]
    lower = [([20 + index * comfortable, 0, index * riser], [comfortable, 1.0, riser], 0) for index in range(8)]
    landing = ([20 + 8 * comfortable, 0, 8 * riser], [1.0, 2.0, riser], 0)
    upper = [([20 + (7 - index) * comfortable, 1.0, (9 + index) * riser], [comfortable, 1.0, riser], 0) for index in range(7)]
    grid = [([19.85 + 6 * column_index, 4 * row_index - 0.15, 0], [0.3, 0.3, 3.0], 0) for row_index in range(3) for column_index in range(3)]
    span = math.hypot(4, 3)

    return [
        slab(start(down(20, 1), down(23, 3)), ([20, 1, -0.2], [3, 2, 0.2], 0)),
        slab(start(event("reference.toggle"), typed("thickness", 0.25), down(23, 3), down(20, 1)), ([20, 1, 0], [3, 2, 0.25], 0)),
        slab(start(event("mode.threePoint"), down(20, 0), down(23, 4), down(18.4, 1.2)), ([20, 0, -0.2], [5, 2, 0.2], math.atan2(4, 3))),
        ceiling(start(down(20, 1), down(23, 3), down(21, 2)), ([20, 1, 2.5], [3, 2, 0.04], 0)),
        ceiling(start(down(20, 1), down(23, 3), typed("height", 2.7), confirm), ([20, 1, 2.7], [3, 2, 0.04], 0)),
        roof(start(event("form.flat"), down(20, 1), down(26, 5), confirm), ([19.6, 0.6, 3.0], [6.8, 4.8, 0.25], 0)),
        roof(start(event("form.flat"), down(20, 1), down(26, 5), typed("overhang", 0.5), typed("eave", 4), confirm), ([19.5, 0.5, 4.0], [7.0, 5.0, 0.25], 0)),
        stair(start(down(20, 0), down(26, 0), confirm), *straight),
        stair(start(event("mode.halfTurn"), down(20, 0), down(22.4, 0), confirm), *lower, landing, *upper),
        footing(start(down(20, 0), down(21, 1)), ([19, -1, -1.0], [2, 2, 0.5], 0)),
        footing(start(event("mode.strip"), down(20, 0), down(25, 0), down(25, 4), confirm), ([20, -0.3, -1.0], [5, 0.6, 0.4], 0), ([25.3, 0, -1.0], [4, 0.6, 0.4], math.pi / 2)),
        footing(start(event("mode.raft"), down(20, 0), down(28, 6)), ([19.7, -0.3, -1.0], [8.6, 6.6, 0.3], 0)),
        column(start(down(20, 1)), ([19.85, 0.85, 0], [0.3, 0.3, 3.0], 0)),
        column(start(event("mode.grid"), down(20, 0), down(32, 8)), *grid),
        mushroom(start(down(20, 0), down(20, 0)), ([19.8, -0.2, 0], [0.4, 0.4, 2.55], 0), ([19.6, -0.4, 2.55], [0.8, 0.8, 0.225], 0), ([19.4, -0.6, 2.775], [1.2, 1.2, 0.225], 0)),
        wall(start(down(20, 0), down(24, 3), confirm, confirm), ([20.06, -0.08, 0], [span, 0.2, 3.0], math.atan2(3, 4))),
        wall(start(event("justify.next"), down(20, 0), down(25, 0), down(25, 4), confirm, typed("height", 3.2), confirm), ([20, 0, 0], [5, 0.2, 3.2], 0, [0, -0.2]), ([25, 0, 0], [4, 0.2, 3.2], math.pi / 2, [0.2, 0])),
        wall(start(event("justify.next"), typed("thickness", 0.3), down(20, 0), down(24, 0), down(24, 3), down(20, 3), event("close"), typed("height", 2.75), confirm),
             ([20, 0, 0], [4, 0.3, 2.75], 0, [0.3, -0.3]), ([24, 0, 0], [3, 0.3, 2.75], math.pi / 2, [0.3, -0.3]), ([24, 3, 0], [4, 0.3, 2.75], math.pi, [0.3, -0.3]), ([20, 3, 0], [3, 0.3, 2.75], -math.pi / 2, [0.3, -0.3])),
    ]


def oriented_box_cases():
    """Three-point (frame of the first edge), vertical-first and typed length/width boxes; geometry in complex numbers."""
    point = lambda z, level=0: [z.real, z.imag, level]
    cases = []
    p0, p1 = complex(0, 0), complex(4, 3)
    unit = (p1 - p0) / abs(p1 - p0)
    for along, across, height in ((3.0, 2.0, 2.0), (1.0, -1.5, 2.0)):
        pick = p0 + along * unit + across * 1j * unit
        origin = p0 + min(across, 0) * 1j * unit
        cases.append({"interaction": "primitive.box", "steps": [event("start"), event("mode.threePoint"), event("pointer.down", point=point(p0)), event("pointer.move", point=point(p1)), event("pointer.down", point=point(p1)), event("pointer.move", point=point(pick)), event("pointer.down", point=point(pick)), event("set.height", value=height), event("confirm")], "expect": {"outcomes": ["objects"], "created": 1, "objects": [{"typology": SOLID_PRIMITIVE, "origin": point(origin), "extent": [abs(p1 - p0), abs(across), height], "yaw": math.atan2(p1.imag - p0.imag, p1.real - p0.real)}]}})
    base, peak_levels = (1, 1), (3, -2)
    for level in peak_levels:
        far = (-1, 0) if level < 0 else (4, 3)
        steps = [event("start"), event("mode.vertical"), event("pointer.down", point=[*base, 0]), event("pointer.move", point=[*base, level]), event("pointer.down", point=[*base, level]), event("pointer.move", point=[*far, 0]), event("pointer.down", point=[*far, 0]), event("confirm")]
        low = [min(base[0], far[0]), min(base[1], far[1]), min(0, level)]
        cases.append({"interaction": "primitive.box", "steps": steps, "expect": box_expect(low, [abs(far[0] - base[0]), abs(far[1] - base[1]), abs(level)])})
    for length, width in ((4.0, 2.5), (-4.0, 2.5)):
        steps = [event("start"), event("pointer.down", point=[1, 1, 0]), event("mode.length"), event("set.footprint", payload={"length": length, "width": width}), event("set.height", value=3), event("confirm")]
        cases.append({"interaction": "primitive.box", "steps": steps, "expect": box_expect([min(1, 1 + length), 1, 0], [abs(length), width, 3])})
    return cases


P1, P2, P3 = [1.5, 1, 0], [3, 2, 0], [4.5, 3, 0]
TRANSFORMS = {"transform.move": "move", "transform.copy": "copy", "transform.mirror": "replace", "transform.rotate": "rotate", "transform.scale1d": "replace", "transform.scale3d": "scale"}


def regular_polygon_length(radius, segments):
    return segments * 2 * radius * math.sin(math.pi / segments)


def straight_length(points):
    """A B-spline whose points lie in order on one line is that line's segment from the first to the last."""
    ax, ay = points[-1][0] - points[0][0], points[-1][1] - points[0][1]
    assert all(abs(ax * (point[1] - points[0][1]) - ay * (point[0] - points[0][0])) < 1e-12 for point in points), "the closed form needs collinear points"
    return math.dist(points[0], points[-1])


def curve_expect(outcomes, length, ends, closed=False, **shape):
    """One exact curve object, described by its geometry and never by how it is drawn."""
    return {"outcomes": outcomes, "created": 1, "wires": 1, "length": length, "ends": ends, "closed": closed, **shape}


def recorded_expect(interaction):
    """What the generic driver's recorded script (picks P1 P2 P3, entry 2) must commit, by the interaction's meaning."""
    radius = math.dist(P1, P2)
    objects = lambda typology, origin, extent: [{"typology": typology, "origin": origin, "extent": extent}]
    if interaction == "transform.scale1d":
        return {"outcomes": ["replace"], "consumed": ["box-a", "box-b"], "created": 2, "volume": 2 * sum(math.prod(item["extent"]) for item in OBJECTS if item["id"] in ("box-a", "box-b")), "tolerance": 1e-4}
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
        return curve_expect(["objects", "delegated"] if interaction == "curve.construct" else ["objects"], radius, [P1, P2], degree=1, controlPoints=[P1, P2])
    if interaction == "curve.polyline":
        return curve_expect(["objects"], radius + math.dist(P2, P3) + math.dist(P3, P1), [P1, P1], closed=True, degree=1, controlPoints=[P1, P2, P3])
    if interaction == "curve.circle":
        return curve_expect(["objects"], math.tau * radius, [P2, P2], closed=True, degree=2)
    if interaction == "curve.arc":
        sweep = math.radians(2)
        along = [P2[axis] - P1[axis] for axis in range(3)]
        tip = [P1[0] + along[0] * math.cos(sweep) - along[1] * math.sin(sweep), P1[1] + along[0] * math.sin(sweep) + along[1] * math.cos(sweep), P1[2]]
        return curve_expect(["objects"], radius * sweep, [P2, tip], degree=2)
    if interaction == "curve.controlPointCurve":
        points = [P1, P2, P3]
        return curve_expect(["objects"], straight_length(points), [P1, P3], degree=min(3, len(points) - 1), controlPoints=points)
    if interaction == "curve.interpolateCurve":
        return curve_expect(["objects"], straight_length([P1, P2, P3]), [P1, P3])
    if interaction == "surface.construct":
        return {"outcomes": ["objects", "delegated"], "created": 1, "objects": objects(PLANE, P1, [P2[0] - P1[0], P2[1] - P1[1], 0.02])}
    return {"outcomes": ["objects"], "created": 1}


def annotation_cases():
    """The dimensions, notes and work planes of picked points, each value from vector geometry."""
    origin, along, away = [20, 0, 0], [23, 4, 0], [21, 8, 0]
    east, north = [23, 0, 0], [20, 4, 0]
    first, second = ([point[axis] - origin[axis] for axis in range(3)] for point in (east, north))
    angle = math.acos(sum(a * b for a, b in zip(first, second)) / (math.hypot(*first) * math.hypot(*second)))
    picks = lambda *points: [event("pointer.down", point=point) for point in points]
    measured = lambda outcome, quantity, value: {"outcomes": [outcome], "quantity": quantity, "value": value}
    kept = lambda value: measured("annotated", "annotation", value)
    corners = [event("pointer.down", point=[20, 0, 0]), event("pointer.down", point=[20, 1, 0]), event("pointer.down", point=[20, 0, 1])]
    u, v = ([corners[index]["point"][axis] - origin[axis] for axis in range(3)] for index in (1, 2))
    normal = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]
    return [
        {"interaction": "annotate.linear", "steps": picks(origin, along, away), "expect": kept(abs(along[0] - origin[0]))},
        {"interaction": "annotate.aligned", "steps": picks(origin, along, away), "expect": kept(math.dist(origin, along))},
        {"interaction": "annotate.angular", "steps": picks(origin, east, north), "expect": kept(angle)},
        {"interaction": "annotate.radial", "steps": picks(origin, along), "expect": kept(math.dist(origin, along))},
        {"interaction": "annotate.note", "steps": picks(origin) + [event("set.text", payload="Check")], "expect": {"outcomes": ["annotated"]}},
        {"interaction": "measure.angle", "steps": picks(origin, east, north) + [event("confirm")], "expect": measured("measured", "angle", angle)},
        {"interaction": "measure.angle", "steps": picks(origin, east, north) + [event("keep.dimension")], "expect": kept(angle)},
        {"interaction": "measure.distance", "steps": [select("box-a#0"), select("box-b#7"), event("keep.dimension")], "expect": kept(math.dist(BOXES["box-a"][0], BOXES["box-b"][1]))},
        {"interaction": "plane.threePoints", "steps": corners, "expect": measured("plane", "planeNormalZ", normal[2] / math.hypot(*normal))},
        {"interaction": "plane.fromFace", "steps": [select("plane-1")], "expect": measured("plane", "planeNormalZ", 1)},
    ]


def agrees(ours, theirs):
    """Equal up to the last digits, which differ between Python versions' `math.dist`."""
    if isinstance(ours, dict) and isinstance(theirs, dict):
        return ours.keys() == theirs.keys() and all(agrees(ours[key], theirs[key]) for key in ours)
    if isinstance(ours, list) and isinstance(theirs, list):
        return len(ours) == len(theirs) and all(map(agrees, ours, theirs))
    if isinstance(ours, (int, float)) and isinstance(theirs, (int, float)):
        return math.isclose(ours, theirs, rel_tol=1e-9, abs_tol=1e-9)
    return ours == theirs


def build(recorded):
    cases, annotations = hand_cases(), annotation_cases()
    handled = {case["interaction"] for case in cases + annotations}
    for row in recorded:
        if row["interaction"] not in handled:
            cases.append({"interaction": row["interaction"], "steps": row["steps"], "expect": recorded_expect(row["interaction"])})
    return {"schema": "cad.interaction-commits/1", "scene": SCENE, "cases": cases + annotations}


def main(argv):
    if argv[:1] == ["--write"]:
        recorded = json.load(open(argv[1])) if len(argv) > 1 else []
        FIXTURE.write_text(json.dumps(build(recorded), indent=1, ensure_ascii=False) + "\n")
        return 0
    fixture = json.loads(FIXTURE.read_text())
    recorded = [{"interaction": case["interaction"], "steps": case["steps"]} for case in fixture["cases"]]
    expected = build(recorded)
    if not agrees(expected, fixture):
        if len(expected["cases"]) != len(fixture["cases"]) or expected["scene"] != fixture["scene"]:
            print(f"the fixture has {len(fixture['cases'])} cases, the oracle {len(expected['cases'])}; scenes equal: {expected['scene'] == fixture['scene']}")
        for ours, theirs in zip(expected["cases"], fixture["cases"]):
            if not agrees(ours, theirs):
                print("fixture differs from the oracle:", ours["interaction"])
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
