"""🔢️ Recomputes the figure table from geometry and building rules alone and compares it with the fixture beside this file.

python3 -I 🐍️oracle.py [--check]  check
python3 -I 🐍️oracle.py --write    regenerate the fixture; refused while the JSON holds rows this file lacks
@see interaction-formula-review.md
"""
import importlib.util
import json
import math
import pathlib
import sys
from math import atan2, ceil, cos, degrees, pi, radians, sin, sqrt

TOLERANCE = 1e-3
CASES = []


class S:
    """🕹️ The events one case plays on the tool whose file name ends with `name`."""

    def __init__(self, name, objects=(), grid=0.0001):
        self.name, self.scene, self.events = name, {"grid": grid, "objects": list(objects)}, []

    def __call__(self, event, payload=None):
        self.events.append([event] if payload is None else [event, payload])
        return self

    def reach(self, state):
        """🧭️ Confirms until the tool is in `state`, so that a new step on the way cannot silently shift later events."""
        return self("confirm", {"until": state})

    def move(self, *p):
        return self("pointer.move", list(p))

    def click(self, *p):
        return self.move(*p)("pointer.down", list(p))


def table(tool, case, session, figures, tolerances={}):
    exact = lambda v: v if v is None or isinstance(v, (str, dict)) else round(float(v), 9)
    CASES.append({"tool": session.name, "name": case, "scene": session.scene, "events": list(session.events), "figures": {name: [exact(value), tolerances.get(name, TOLERANCE)] for name, value in figures.items()}})


def azimuth(east, north):
    return atan2(east, north) % (2 * pi)


def ground_transmittance(b, u=0.3, wall=0.3, ground=2.0):
    """🌍️ ISO 13370 slab on ground: B' the characteristic dimension, u the slab's own transmittance."""
    depth = wall + ground / u
    return 2 * ground / (pi * b + depth) * math.log(pi * b / depth + 1) if depth < b else ground / (0.457 * b + depth)


def ring(points):
    total = [0.0, 0.0, 0.0]
    for a, b in zip(points, points[1:] + points[:1]):
        total = [total[0] + a[1] * b[2] - a[2] * b[1], total[1] + a[2] * b[0] - a[0] * b[2], total[2] + a[0] * b[1] - a[1] * b[0]]
    return sqrt(sum(v * v for v in total)) / 2


def offset(points, d):
    """📐️ The counter-clockwise polygon moved outward by d: the intersections of its shifted edge lines."""
    lines = []
    for a, b in zip(points, points[1:] + points[:1]):
        dx, dy = b[0] - a[0], b[1] - a[1]
        length = math.hypot(dx, dy)
        lines.append(((a[0] + d * dy / length, a[1] - d * dx / length), (dx, dy)))
    out = []
    for (p, r), (q, s) in zip(lines[-1:] + lines[:-1], lines):
        t = ((q[0] - p[0]) * s[1] - (q[1] - p[1]) * s[0]) / (r[0] * s[1] - r[1] * s[0])
        out.append((p[0] + t * r[0], p[1] + t * r[1], 0))
    return out


def turned(yaw, *points):
    return [[p[0] * cos(yaw) - p[1] * sin(yaw), p[0] * sin(yaw) + p[1] * cos(yaw), p[2]] for p in points]


def picked(tool, *objects):
    session = S(tool, objects)
    session("selection.changed", [objects[0]["id"]])
    if tool in CONFIRMS_PICK:
        session("confirm")
    return session


def curve(name, points):
    return {"id": name, "typology": "curve.line", "points": points}


SIDES = {"placeWall": ("centred", "right", "left"), "placeConcreteWall": ("centred", "left", "right")}
CONFIRMS_PICK = ("🔃️rotate", "↕️scale1d", "🪗️scale3d", "📋️copy", "🪞️mirror", "🚀️extrudeCrv")


# region 🔖️Walls
for tool, height, justify_event in (("placeWall", 3.0, "mode.justification"), ("placeConcreteWall", 2.75, "justify.next")):
    for repeat in (0, 1, 2):
        for order in (1, -1):
            w = S(tool)
            for _ in range(repeat):
                w(justify_event)
            w("set.thickness", 0.3)
            if tool == "placeWall":
                w("set.height", height)
            for p in [(0, 0, 0), (4, 0, 0), (4, 3, 0), (0, 3, 0)][::order]:
                w.click(*p)
            w("close")
            if tool == "placeConcreteWall":
                w("set.height", height)
            side = SIDES[tool][repeat]
            d = 0.15 if side == "centred" else 0.3 if (side == "right") == (order == 1) else 0.0
            outer, inner = (4 + 2 * d, 3 + 2 * d), (4 - 2 * (0.3 - d), 3 - 2 * (0.3 - d))
            figures = {"volume": (outer[0] * outer[1] - inner[0] * inner[1]) * height}
            if tool == "placeConcreteWall":
                figures["formwork"] = 2 * (sum(outer) + sum(inner)) * height
            table(tool, f"closed 4x3 t0.3, justification pressed {repeat} times (wall {side} of the line), {'counter-clockwise' if order == 1 else 'clockwise'}", w, figures)
CORNERED = {"45 and 90 degree corners": [(0, 0, 0), (4, 0, 0), (0, 4, 0)], "120 degree corners": [(2 * cos(k * pi / 3), 2 * sin(k * pi / 3), 0) for k in range(6)]}
for tool, height, justify_event in (("placeWall", 3.0, "mode.justification"), ("placeConcreteWall", 2.75, "justify.next")):
    for corners, points in CORNERED.items():
        for repeat in (0, 1, 2):
            w = S(tool)
            for _ in range(repeat):
                w(justify_event)
            w("set.thickness", 0.3)
            if tool == "placeWall":
                w("set.height", height)
            for p in points:
                w.click(*p)
            w("close")
            if tool == "placeConcreteWall":
                w("set.height", height)
            side = SIDES[tool][repeat]
            d = 0.15 if side == "centred" else 0.3 if side == "right" else 0.0
            figures = {"volume": (ring(offset(points, d)) - ring(offset(points, d - 0.3))) * height}
            table(tool, f"closed run with {corners}, wall {side} of the line", w, figures)
for L, t, h in ((5, 0.3, 2.75), (12, 0.12, 4.0)):
    w = S("placeConcreteWall")("set.thickness", t)
    w.click(0, 0, 0).click(0, -L, 0).reach("pouring")("set.height", h)
    table("placeConcreteWall", f"single {L} t{t}", w, {"volume": L * t * h, "formwork": 2 * L * h + 2 * t * h, "weight": L * t * h * 2.5, "slenderness": h / t})
PATH = [(0, 0, 0), (4, 0, 0), (4, 3, 0), (8, 3, 0)]
for case, repour, height in (("poured at the default height, then retyped", (("set.height", 4.0), ("set.height", 2.5)), 2.5), ("height dragged twice after pouring", (("pointer.move", [0, 0, 2.0]), ("pointer.move", [8, 3, 3.5])), 3.5)):
    w = S("placeConcreteWall")("set.thickness", 0.3)
    for p in PATH:
        w.click(*p)
    w.reach("pouring")
    for event, payload in repour:
        w(event, payload)
    run = sum(math.dist(a, b) for a, b in zip(PATH, PATH[1:]))
    table("placeConcreteWall", f"three segments, {case}: every preview part has the pour height", w, {"volume:placed": run * 0.3 * height, "volume": run * 0.3 * height})
    w("pointer.down", [8, 3, height])
    table("placeConcreteWall", f"three segments, {case}: the committed preview keeps it", w, {"volume:result": run * 0.3 * height, "state": "committed"})
# endregion 🔖️Walls

# region 🔖️Railing and ceiling
for spacing, points in ((1.5, [(0, 0, 0), (3, 0, 0)]), (1.0, [(0, 0, 0), (0, -7.3, 0), (-2, -7.3, 0)])):
    r = S("placeRailing")("mode.infill")("set.spacing", spacing)("set.height", 1.0)
    for p in points:
        r.click(*p)
    r("confirm")
    lengths = [math.dist(a, b) for a, b in zip(points, points[1:])]
    bays = [ceil(x / spacing - 1e-9) for x in lengths]
    built = (sum(lengths) - 0.07 * sum(bays)) * 0.75
    case = f"L={sum(lengths)} s={spacing}"
    table("placeRailing", case, r, {"total": sum(lengths), "posts": sum(bays) + 1})
    table("placeRailing", case + ": panel area of the built panels", r, {"panels": built})
for size, mode in (((4.85, 3.0), "corner"), ((4.85, 3.0), "centred"), ((3.6, 2.4), "centred")):
    c = S("placeCeiling")
    c.click(0, 0, 0).click(size[0], size[1], 0)
    if mode == "corner":
        c("grid.next")
    rest = size[0] - 0.6 * math.floor(size[0] / 0.6 + 1e-9)
    border = 0.6 if rest < 1e-6 else rest if mode == "corner" else (rest + 0.6) / 2
    case = f"{size} {mode}"
    table("placeCeiling", case, c, {"area": size[0] * size[1], "trim": 2 * sum(size), "border-x": border})


def level_slab(identity, base, thickness=0.3):
    """🧱️ A 10 m x 12 m slab whose long axis runs 5 m east of the origin, far from the rooms and columns placed there."""
    return {"id": identity, "typology": "building.building.slab", "origin": [-2, -8, base], "extent": [10, 12, thickness], "yaw": 0}


STACK = (level_slab("level2", 6.0), level_slab("floor", -0.2, 0.2), level_slab("level1", 3.0))
for case, objects, figures in (
    ("storey from a slab whose long axis is 5 m away from the click", (level_slab("level1", 3.0),), ("storey", "floor-depth", "plenum")),
    ("two slabs above and a floor slab below: the lowest one above the ceiling", STACK, ("storey", "plenum")),
):
    c = S("placeCeiling", objects)
    c.click(0, 0, 0).click(4, 3, 0)
    lowest = min((o for o in objects if o["origin"][2] > 0), key=lambda o: o["origin"][2])
    base, depth = lowest["origin"][2], lowest["extent"][2]
    expected = {"storey": base + depth, "floor-depth": depth, "plenum": base + depth - depth - 2.5 - 0.04}
    table("placeCeiling", case, c, {name: expected[name] for name in figures})
# endregion 🔖️Railing and ceiling

# region 🔖️Openings, beam, slab, roof, stair
for length, t, h, yaw in ((5, 0.3, 2.75, 0.0), (3, 0.115, 2.5, pi / 2)):
    host = [{"id": "w", "typology": "building.building.wall", "origin": [sin(yaw) * t / 2, -cos(yaw) * t / 2, 0], "extent": [length, t, h], "yaw": yaw}]
    d = S("placeDoor", host).move(length / 2 * cos(yaw), length / 2 * sin(yaw), 0)
    table("placeDoor", f"wall {length} yaw {yaw:.2f}", d, {"width": 1.135, "clear": 1.135 - 2 * 0.06, "height": 2.135, "lintel": h - 2.135, "wall": length})
    w = S("placeWindow", host).move(length / 2 * cos(yaw), length / 2 * sin(yaw), 0)
    table("placeWindow", f"wall {length} yaw {yaw:.2f}", w, {"width": 1.2, "height": 1.25, "sill": 0.9, "head": 2.15, "ratio": 1.5 / (length * h), "wall": length})
for end in ((6, 0, 0), (0, -4.2, 0)):
    b = S("placeBeam")
    b.click(0, 0, 0).move(*end)
    span = math.hypot(*end[:2])
    table("placeBeam", f"span {span}", b, {"span": span, "ratio": span / 0.5, "volume": 0.3 * 0.5 * span, "mass": 0.3 * 0.5 * span * 2500, "headroom": 3.0 - 0.5})
for side, presses, length in (("left", 2, 7.0 - 0.3), ("right", 1, 7.0 + 0.3)):
    wall = S("placeWall")("set.thickness", 0.3)("set.height", 3.0)
    for _ in range(presses):
        wall("mode.justification")
    wall.click(0, 0, 0).click(4, 0, 0).click(4, 3, 0)("confirm")
    table("placeWall", f"open 4+3 corner, wall {side} of the line: mitred centre line", wall, {"volume": length * 0.3 * 3.0})
columns = [{"id": name, "typology": "building.building.column", "origin": [x - 0.15, -0.15, 3.0], "extent": [0.3, 0.3, 3.0], "yaw": 0.0} for name, x in (("a", 0.0), ("b", 6.0))]
upper = S("placeBeam", columns, 0.0).click(0, 0, 0).click(6, 0, 0)
table("placeBeam", "upper storey on columns: clear height above their base", upper, {"floor-level": 3.0, "headroom": 3.0 - 0.5})
deck = [{"id": "s", "typology": "building.building.slab", "origin": [-1.0, -2.0, 2.8], "extent": [8.0, 4.0, 0.2], "yaw": 0.0}]
over = S("placeBeam", deck, 0.0).click(0, 0, 0).click(6, 0, 0)
table("placeBeam", "free clicks over an upper slab: level and top follow the slab", over, {"floor-level": 3.0, "headroom": 3.0 - 0.5, "floor-assumed": None})
table("placeBeam", "free clicks with nothing under the pointer: the assumed ground is named", S("placeBeam").click(0, 0, 0).click(6, 0, 0), {"floor-level": None, "floor-assumed": 0.0, "headroom": 3.0 - 0.5})
slab = lambda name, top, x=-1.0: {"id": name, "typology": "building.building.slab", "origin": [x, -2.0, top - 0.2], "extent": [8.0, 4.0, 0.2], "yaw": 0.0}
for case, scene, level in (("ground and upper slab overlap: the highest under the beam wins", [slab("upper", 3.0), slab("ground", 0.0)], 0.0), ("a higher slab beside the pointer is not under it", [slab("far", 2.0, 30.0), slab("ground", 0.0)], 0.0)):
    table("placeBeam", case, S("placeBeam", scene, 0.0).click(0, 0, 0).click(6, 0, 0), {"floor-level": level, "headroom": 3.0 - 0.5 - level})
typed = S("placeBeam", [slab("roof", 6.0), slab("ground", 0.0), slab("middle", 3.0)], 0.0).move(0, 0, 0)("set.elevation", 6.0).click(0, 0, 0).click(6, 0, 0)
table("placeBeam", "typed top 6.0 over three slabs: the top stays, the level is the slab under the beam", typed, {"floor-level": 3.0, "headroom": 6.0 - 0.5 - 3.0})
stacked = [{"id": f"{x}-{z}", "typology": "building.building.column", "origin": [x - 0.15, -0.15, z], "extent": [0.3, 0.3, 3.0], "yaw": 0.0} for z in (3.0, 0.0) for x in (0.0, 6.0)]
table("placeBeam", "stacked columns: the storey whose columns start under the beam", S("placeBeam", stacked, 0.0).click(0, 0, 0).click(6, 0, 0), {"floor-level": 0.0, "headroom": 3.0 - 0.5})
s = S("placeSlab")("mode.next")
s.click(1, 1, 0).click(1 + 4 * cos(0.5), 1 + 4 * sin(0.5), 0).move(1 - 3 * sin(0.5), 1 + 3 * cos(0.5), 0)
table("placeSlab", "rotated 4x3", s, {"area": 12, "perimeter": 14, "volume": 2.4, "weight": 6, "slenderness": 15})
s = S("placeSlab")("mode.next")
s.click(0, 0, 0).click(4, 0, 3).move(0, 3, 0)
table("placeSlab", "second edge point 3 m higher", s, {"area": 12, "dimension:length": 4, "dimension:width": 3})
for size, form, pitch, overhang in (((10, 6), "gable", 40, 0.5), ((6, 10), "shed", 10, 0.0)):
    r = S("placeRoof")
    r.click(0, 0, 0).click(size[0], size[1], 0)("form." + form)("set.eave", 3).move(2, 2, 3.5)("pointer.down", [2, 2, 3.5])("set.pitch", pitch)("set.overhang", overhang)
    run = min(size) / 2 if form == "gable" else min(size)
    plan = (size[0] + 2 * overhang) * (size[1] + 2 * overhang)
    table("placeRoof", f"{form} {size}", r, {"plan": plan, "area": plan / cos(radians(pitch)), "volume": plan * 0.25, "ridge": 3 + run * math.tan(radians(pitch)) + 0.25, "eave-edge": 3 - overhang * math.tan(radians(pitch))})
for rise, end, half in ((2.8, (4.6, 0, 0), False), (2.8, (4.35, 0, 0), False), (3.6, (0, -3, 0), True), (1.0, (-0.9, 0, 0), False)):
    st = S("placeStair")
    st.click(0, 0, 0)
    if half:
        st("mode.next")
    st("set.rise", rise).click(*end).move(end[0] or 1.2, end[1] or 1.2, 0)
    n = ceil(rise / 0.18 - 1e-6)
    treads = n / 2 - 1 if half else n - 1
    comfort = min(0.32, max(0.23, 0.63 - 2 * rise / n))
    drawn = math.hypot(*end[:2])
    going = comfort if drawn < 0.3 or abs(drawn - treads * comfort) < 0.3 else drawn / treads
    table("placeStair", f"rise {rise} half={half}", st, {"steps": n, "riser": rise / n, "going": going, "rule": 2 * rise / n + going, "angle:pitch": degrees(atan2(rise / n, going))})
# endregion 🔖️Openings, beam, slab, roof, stair

# region 🔖️Columns and foundations
for b, d, h in ((0.3, 0.5, 4.0), (0.6, 0.6, 3.0)):
    c = S("placeColumn")("set.width", b)("set.depth", d)("set.height", h).move(2, 1, 0)
    table("placeColumn", f"{b}x{d}x{h}", c, {"volume": b * d * h, "section": b * d, "slenderness": h * sqrt(12) / min(b, d)})
for side, slab, h, ratio, steps in ((0.4, 0.25, 3.0, 3.0, 2), (1.5, 0.4, 6.0, 4.0, 3)):
    m = S("placeMushroomColumn")("set.width", side)("set.slab", slab)("set.height", h)
    m.click(0, 0, 0)
    if steps == 3:
        m("capital.more")
    m("set.ratio", ratio)
    cap, depth = side * ratio, 0.45
    volume = side**2 * (h - depth) + sum((side + (cap - side) * i / steps) ** 2 * depth / steps for i in range(1, steps + 1))
    table("placeMushroomColumn", f"shaft {side} ratio {ratio}", m, {"volume": volume, "capital": cap, "spread": (cap - side) / 2 / depth, "control": 4 * cap + 4 * pi * (slab - 0.04), "slenderness": (h - depth) * sqrt(12) / side})
f = S("placeFoundation")
f.click(0, 0, 0).move(-1.2, 0.75, 0)
table("placeFoundation", "pad 2.4", f, {"area": 5.76, "volume": 5.76 * 0.5, "excavation": 5.76 * 1.0, "load": 5.76 * 200})
f = S("placeFoundation")("mode.next")
for p in [(0, 0, 0), (10, 0, 0), (10, 8, 0), (0, 8, 0), (0, 0, 0)]:
    f.click(*p)
f.move(5, 0, 0)
table("placeFoundation", "strip loop 10x8", f, {"length": 36, "area": 36 * 0.6, "volume": 36 * 0.6 * 0.4, "load": 36 * 0.6 * 200, "line-load": 0.6 * 200})
for case, objects in (
    ("height to a slab whose long axis is 5 m away from the click", (level_slab("level1", 3.0),)),
    ("two slabs above and a floor slab below: height to the lower one", (STACK[0], STACK[1], level_slab("level1", 3.5))),
):
    c = S("placeColumn", objects).move(0, 0, 0)
    table("placeColumn", case, c, {"height": min(o["origin"][2] for o in objects if o["origin"][2] > 0)})
for diameter, height in ((0.4, 3.0), (0.25, 4.5)):
    c = S("placeColumn")("set.diameter", diameter)("set.height", height).move(2, 1, 0)
    area = pi * diameter**2 / 4
    table("placeColumn", f"round d{diameter} h{height}", c, {"diameter": diameter, "section": area, "volume": area * height, "slenderness": height / (diameter / 4), "volume:preview": area * height})
    c("pointer.down", [2, 1, 0])
    table("placeColumn", f"round d{diameter} h{height} commits the cylinder", c, {"volume:result": area * height, "state": "committed"})
for steps, shape, width, depth in ((1, "rectangular", 0.3, 0.5), (2, "round", 0.3, 0.3), (3, "square", 0.3, 0.3)):
    c = S("placeColumn")("set.height", 3.0)
    for _ in range(steps):
        c("mode.section")
    c.move(2, 1, 0)
    area = pi * width**2 / 4 if shape == "round" else width * depth
    table("placeColumn", f"section stepped {steps} times: {shape}", c, {"section": area, "volume": area * 3.0, "slenderness": 3.0 / (width / 4) if shape == "round" else 3.0 * sqrt(12) / min(width, depth)})
c = S("placeColumn")("set.diameter", 0.4)("set.height", 3.0)("mode.grid").click(0, 0, 0).move(10, 5, 0)
table("placeColumn", "round grid of 3 x 2 columns", c, {"count": 6, "volume": 6 * pi * 0.4**2 / 4 * 3.0, "volume:preview": 6 * pi * 0.4**2 / 4 * 3.0})
# endregion 🔖️Columns and foundations

# region 🔖️Energy
for p1, storeys in (((10, 6, 0), 2), ((-5, -12, 0), 1), ((40, 20, 0), 5)):
    hull = S("constructHull")
    hull.click(0, 0, 0).click(*p1)
    for _ in range(storeys - 1):
        hull("mode.more")
    l, w = abs(p1[0]), abs(p1[1])
    envelope = 2 * (l + w) * 3 * storeys + 2 * l * w
    table("constructHull", f"{l}x{w}x{storeys}", hull, {"footprint": l * w, "gfa": l * w * storeys, "envelope": envelope, "volume": l * w * 3 * storeys, "compactness": envelope / (l * w * 3 * storeys)})
for yaw_deg in (0, 30):
    outline = turned(radians(yaw_deg), [0, 0, 0], [10, 0, 0], [10, 4, 0], [0, 4, 0], [0, 0, 0])
    face = [{"id": "c", "typology": "surface.planar", "points": outline}]
    for tool, figure, value in (("constructHull", "footprint", 40), ("constructRoof", "area", 40), ("constructBasePlate", "area", 40), ("constructOneWayRe-72a083", "span", 4), ("constructSolidEle-105046", "volume", 40), ("constructSurfaceE-7da86f", "dimension:dim-u", 10)):
        t = S(tool, face, 0.001)("mode.surface")("selection.changed", ["c"])
        refused = yaw_deg != 0
        table(tool, f"picked 10x4 rectangle turned {yaw_deg} deg" + (": refused, no figure from the bounding box" if refused else ""), t, {figure: None if refused else value})
for p1, pitch, form, flip, faces in (((10, 6, 3), 30, 1, False, (0, -1)), ((10, 6, 3), 40, 2, True, (-1, 0))):
    r = S("constructRoof")
    r.click(0, 0, 3).click(*p1)
    for _ in range(form):
        r("mode.form")
    if flip:
        r("mode.ridge")
    r("set.pitch", pitch)
    plan = p1[0] * p1[1]
    across = p1[0] if flip else p1[1]
    rise = across / (2 if form == 2 else 1) * math.tan(radians(pitch))
    facing = {"gable-east-west": azimuth(*faces), "slope-west": None} if form == 2 else {"slope-south": azimuth(*faces)}
    table("constructRoof", f"form{form} pitch{pitch}", r, {"plan": plan, "area": plan / cos(radians(pitch)), "rise": rise, **facing})
    r.reach("roof_fabric")
    table("constructRoof", f"form{form} fabric", r, {"heatLoss": 0.2 * plan / cos(radians(pitch)), "peakLoss": 0.2 * plan / cos(radians(pitch)) * 30})
for a, b, height in (((0, 0, 0), (8, 0, 0), 3.5), ((0, 0, 0), (0, 5, 0), 2.7), ((8, 6, 0), (0, 6, 0), 3.5)):
    w = S("constructExternalWall")
    w.click(*a).click(*b)("set.height", height).reach("wall_fabric")
    length = math.dist(a, b)
    outward = ((b[1] - a[1]) / length, -(b[0] - a[0]) / length)
    side = min((("north", (0, 1)), ("east", (1, 0)), ("south", (0, -1)), ("west", (-1, 0))), key=lambda s: math.dist(s[1], outward))[0]
    table("constructExternalWall", f"{a}->{b}", w, {"length": length, "grossArea": length * height, "heatLoss": 0.24 * length * height, "peakLoss": 0.24 * length * height * 30, "facade-" + side: azimuth(*outward)})
for l, w, attached in ((12, 8, ()), (12, 8, ("North", "East")), (30, 5, ("South",))):
    p = S("constructBasePlate")
    p.click(0, 0, 0).click(-l, -w, 0)
    for name in attached:
        p("mode.side" + name)
    exposed = 2 * (l + w) - sum(l if n in ("North", "South") else w for n in attached)
    table("constructBasePlate", f"{l}x{w} attached {attached}", p, {"area": l * w, "perimeter": exposed, "bPrime": l * w / (0.5 * exposed), "heatLoss": ground_transmittance(l * w / (0.5 * exposed)) * l * w}, {"heatLoss": 0.05})
for yaw, count, side, az in ((0.0, 3, "south", pi), (pi / 2, 1, "east", pi / 2), (pi, 2, "north", 0.0)):
    wall = [{"id": "w", "typology": "building.building.wall", "origin": [sin(yaw) * 0.1, -cos(yaw) * 0.1, 0], "extent": [8, 0.2, 2.7], "yaw": yaw}]
    w = S("constructWindows", wall, 0.001)
    w.click(cos(yaw), sin(yaw), 1)
    for event, value in (("set.width", 1.5), ("set.height", 1.4), ("set.count", count), ("set.offset", 0.5), ("set.spacing", 2.0), ("set.uvalue", 1.1), ("set.gvalue", 0.5)):
        w(event, value)
    area = count * 1.5 * 1.4
    table("constructWindows", f"yaw {yaw:.2f} n={count}", w, {"glazedArea": area, "wallArea": 21.6, "wwr": area / 21.6, "heatLoss": 1.1 * area, "peakLoss": 33 * area, "solarAperture": 0.5 * 0.7 * area, "facade-" + side: az})
gable = S("constructRoof")
gable.click(0, 0, 0).click(10, 6, 0)("mode.form")("mode.form")
table("constructRoof", "gable 10 x 6, ridge along X: slopes face north and south", gable, {"gable-north-south": azimuth(0, -1), "gable-east-west": None, "slope-south": None})
# endregion 🔖️Energy

# region 🔖️Reinforced concrete
for b, d, h, rho in ((0.3, 0.3, 3.0, 2.0), (0.25, 0.6, 5.0, 0.2), (3, 3, 60, 4)):
    c = S("constructReinforc-411bd6")
    c.click(0, 0, 0)("set.width", b)("set.depth", d).reach("column_height")("set.height", h).reach("column_reinforcement")("set.ratio", rho)
    table("constructReinforc-column", f"{b}x{d}x{h}", c, {"sectionArea": b * d, "volume": b * d * h, "selfWeight": 25 * b * d * h, "slenderness": h * sqrt(12) / min(b, d), "steelArea": rho * b * d * 100, "steelMass": rho / 100 * b * d * h * 7850})
for case, events, area, slender, h, rho in (
    ("square: the typed width sets both sides", (("set.width", 0.4),), 0.4 * 0.4, sqrt(12) / 0.4, 3.0, 2.0),
    ("s once: rectangular keeps the side as depth", (("mode.section", None), ("set.width", 0.5)), 0.5 * 0.3, sqrt(12) / 0.3, 3.0, 1.5),
    ("s twice: round with the side as diameter", (("mode.section", None), ("mode.section", None)), pi * 0.3**2 / 4, 4 / 0.3, 3.0, 2.0),
    ("round: typed diameter", (("set.diameter", 0.5),), pi * 0.5**2 / 4, 4 / 0.5, 4.0, 1.0),
    ("s three times: square again", (("mode.section", None),) * 3, 0.3 * 0.3, sqrt(12) / 0.3, 3.0, 2.0),
    ("round, then a typed depth is rectangular", (("set.diameter", 0.5), ("set.depth", 0.25)), 0.5 * 0.25, sqrt(12) / 0.25, 3.0, 2.0),
):
    c = S("constructReinforc-411bd6").click(0, 0, 0)
    for event, value in events:
        c(event, value)
    c.reach("column_height")("set.height", h).reach("column_reinforcement")("set.ratio", rho)
    table("constructReinforc-411bd6", case, c, {"sectionArea": area, "volume": area * h, "volume:preview": area * h, "slenderness": h * slender, "steelMass": rho / 100 * area * h * 7850})
for length, t, h, rho in ((5, 0.2, 2.75, 0.4), (12, 0.35, 6.0, 4)):
    w = S("constructReinforc-e8fc67")
    w.click(0, 0, 0).click(0, -length, 0)("set.thickness", t).reach("wall_height")("set.height", h).reach("wall_bars")("set.ratio", rho)
    table("constructReinforc-innerwall", f"{length} t{t}", w, {"volume": length * t * h, "selfWeight": 25 * length * t * h, "slenderness": h / t, "steelArea": rho * t * 100, "steelMass": rho / 100 * length * t * h * 7850})
for length, t, ins, h in ((6, 0.25, 0.16, 3.0), (4, 0.12, 0.0, 2.8)):
    w = S("constructReinforc-c38891")
    w.click(0, 0, 0).click(length, 0, 0)("set.height", h)("set.thickness", t)("set.insulation", ins)("set.ratio", 1.5)
    u = 1 / (0.17 + t / 2.3 + ins / 0.035)
    table("constructReinforc-outerwall", f"{length} t{t} ins{ins}", w, {"faceArea": length * h, "uValue": u, "heatLoss": u * length * h, "volume": length * t * h, "selfWeight": 25 * length * t * h, "facade-south": pi})
for p1, supports, h, rho, k in (((4, 9, 0), 0, 0.2, 0.5, 1.0), ((-9, -4, 0), 3, 0.25, 0.13, 0.4), ((2, 6, 0), 2, 0.07, 1, 1.5)):
    s = S("constructOneWayRe-72a083")
    s.click(0, 0, 0).click(*p1)
    for _ in range(supports):
        s("mode.support")
    s.reach("slab_depth")("set.height", h)
    span, across = sorted((abs(p1[0]), abs(p1[1])))
    load = 1.35 * (25 * h + 1.5) + 1.5 * 2.0
    moment = load * span**2 / {0.4: 2, 1.0: 8, 1.5: 12}[k]
    case = f"span {span} h {h} support {supports}"
    table("constructOneWay", case, s, {"span": span, "across": across, "limit": 20 * k, "effective": h - 0.035, "ld": span / (h - 0.035), "volume": span * across * h, "load": load, "moment": moment})
    s.reach("slab_bars")("set.ratio", rho)
    table("constructOneWay", case, s, {"steelArea": rho * h * 100, "steelMass": rho / 100 * span * across * h * 7850})
core = S("constructReinforc-c38891")
core.click(0, 0, 0).click(6, 0, 0)("set.height", 3)("set.thickness", 0.25)("set.ratio", 1.5)
table("constructReinforc-c38891", "main bars 1.5 % in a 0.25 m core, 6 m x 3 m", core, {"steelArea": 1.5 * 0.25 * 100, "steelMass": 1.5 / 100 * 6 * 3 * 0.25 * 7850})
for presses, name, divisor, limit in ((1, "end span, propped cantilever q l^2/8, limit 26", 8, 26), (2, "interior span, fixed ends q l^2/12, limit 30", 12, 30)):
    slab = S("constructOneWayRe-72a083")
    slab.click(0, 0, 0).click(4, 9, 0)
    for _ in range(presses):
        slab("mode.support")
    slab.reach("slab_depth")("set.height", 0.2)
    table("constructOneWayRe-72a083", name, slab, {"limit": limit, "moment": (1.35 * (25 * 0.2 + 1.5) + 1.5 * 2.0) * 4**2 / divisor})
# endregion 🔖️Reinforced concrete

# region 🔖️FEM
for end, n, order in (((6, 0, 0), 4, 1), ((0, 3, 4), 1, 2), ((0, -40, 0), 64, 2)):
    line = S("constructLineElem-0d404b")
    line.click(0, 0, 0).click(*end)("set.divisions", n)
    if order == 2:
        line("mode.order")
    length = math.hypot(*end)
    table("constructLineElem", f"L={length} n={n} order{order}", line, {"length": length, "elementLength": length / n, "nodes": order * n + 1, "dofs": 6 * (order * n + 1)})
for p1, u, v, order in (((6, 4, 0), 6, 4, 1), ((10, 1, 0), 2, 8, 2), ((-32, -8, 0), 16, 16, 2)):
    s = S("constructSurfaceE-7da86f")
    s.click(0, 0, 0).click(*p1)("set.divisions", u)("mode.axis")("set.divisions", v)
    if order == 2:
        s("mode.order")
    a, b = abs(p1[0]), abs(p1[1])
    nodes = (u + 1) * (v + 1) + (order - 1) * (u * (v + 1) + v * (u + 1))
    table("constructSurfaceE", f"{a}x{b} {u}x{v} order{order}", s, {"elements": u * v, "sizeU": a / u, "sizeV": b / v, "aspect": max(a / u, b / v) / min(a / u, b / v), "nodes": nodes, "dofs": 6 * nodes})
for p1, h, nx, order in (((6, 4, 0), 1.0, 2, 1), ((-10, -0.5, 0), 3, 8, 2)):
    s = S("constructSolidEle-105046")
    s.click(0, 0, 0).click(*p1)("set.height", h).reach("solid_divisions")("set.divisions", nx)
    if order == 2:
        s("mode.order")
    ny, nz = 2, 2
    nodes = (nx + 1) * (ny + 1) * (nz + 1) + (order - 1) * (nx * (ny + 1) * (nz + 1) + ny * (nx + 1) * (nz + 1) + nz * (nx + 1) * (ny + 1))
    sizes = (abs(p1[0]) / nx, abs(p1[1]) / ny, h / nz)
    table("constructSolidEle-105046", f"{p1[:2]} h{h} order{order}", s, {"elements": nx * ny * nz, "nodes": nodes, "dofs": 3 * nodes, "aspect": max(sizes) / min(sizes), "volume": abs(p1[0] * p1[1]) * h})
# endregion 🔖️FEM

# region 🔖️Shapes
for corner, cursor_height in (((4, 3, 0), 2.5), ((-5, -3, 0), -2.0)):
    b = S("📦️box")
    b.click(0, 0, 0).click(*corner).move(corner[0], corner[1], cursor_height)
    w, d, h = abs(corner[0]), abs(corner[1]), abs(cursor_height)
    table("box", f"{w}x{d} dragged to {cursor_height}", b, {"area": w * d, "height": h, "volume": w * d * h, "surface": 2 * (w * d + w * h + d * h)})
b = S("📦️box")
b.click(0, 0, 0).click(4, 3, 0)("set.height", -2.5)
table("box", "4x3 with typed height -2.5", b, {"height": 2.5, "volume": 4 * 3 * 2.5, "dimension:height": 2.5})
s = S("🖊️line")
s.click(0, 0, 0).move(0, -2, 0)
table("line", "segment heading 270 degrees", s, {"angle": radians(270), "angle:angle": 270})
p = S("📈️polyline")
p.click(0, 0, 0).click(4, 4, 0).click(4, 0, 0).move(0, 4, 0)
table("polyline", "outline that would cross itself has no area", p, {"area": None})
square = [[0, 0, 0], [4, 0, 0], [4, 4, 0], [0, 4, 0], [0, 0, 0]]
for tool, curves, picks, confirms in (
    ("🎢️loft", {"a": square, "b": [[x / 2 + 1, y / 2 + 1, 3] for x, y, _ in square]}, (("a", "b"),), 3),
    ("🌀️sweep1", {"r": [[0, 0, 0], [0, 0, 5]], "c": square}, (("r",), ("c",)), 3),
    ("🌪️sweep2", {"r": [[0, 0, 0], [0, 0, 5]], "q": [[4, 0, 0], [4, 0, 5]], "c": square}, (("r",), ("q",), ("c",)), 2),
    ("🕸️networkSrf", {str(i): square[i : i + 2] for i in range(4)}, (("0", "1", "2", "3"),), 2),
):
    s = S(tool, [{"id": name, "typology": "curve.polyline", "points": points} for name, points in curves.items()])
    for names in picks:
        s("selection.changed", list(names))
    for _ in range(confirms):
        s("confirm")
    table(tool, "finishes with confirm (Enter) alone", s, {"state": "committed"})
for radius in (2.0, 0.25):
    s = S("🌐️sphere")
    s.click(0, 0, 0).move(radius, 0, 0)
    table("sphere", f"r={radius}", s, {"surface": 4 * pi * radius**2, "volume": 4 / 3 * pi * radius**3, "diameter": 2 * radius})
    c = S("⭕️circle")
    c.click(1, 1, 0).move(1, 1 - radius, 0)
    table("circle", f"r={radius}", c, {"circumference": 2 * pi * radius, "area": pi * radius**2, "diameter": 2 * radius})
for radius, height in ((2, 3), (0.5, -4)):
    c = S("🥫️cylinder")
    c.click(0, 0, 0).click(radius, 0, 0).move(0, 0, height)
    table("cylinder", f"r={radius} h={height}", c, {"base": pi * radius**2, "volume": pi * radius**2 * abs(height), "lateral": 2 * pi * radius * abs(height), "total": 2 * pi * radius * (radius + abs(height))})
for cursor, sweep, radius in (((0, -2, 0), 270, 2), ((0, 2, 0), 90, 2)):
    a = S("🌙️arc")
    a.click(0, 0, 0).click(radius, 0, 0).move(*cursor)
    table("arc", f"ccw sweep {sweep}", a, {"angle": radians(sweep), "length": radians(sweep) * radius, "angle:angle": sweep})
for points in ([(0, 0, 0), (4, 0, 0), (4, 3, 0), (0, 3, 0)], [(0, 0, 0), (0, 3, 0), (4, 3, 0), (4, 0, 0)], [(0, 0, 0), (3, 0, 0), (3, 0, 4)]):
    p = S("📈️polyline")
    for q in points:
        p.click(*q)
    p.move(*points[0])
    table("polyline", str(points), p, {"perimeter": sum(math.dist(a, b) for a, b in zip(points, points[1:] + points[:1])), "area": ring([list(q) for q in points])})


for target, angle in (((0, 5, 0), 90), ((-5, 0, 0), 180), ((0, -5, 0), -90)):
    box = {"id": "b", "typology": "spatial.solid.box", "origin": [0, 0, 0], "extent": [4, 2, 3], "yaw": 0.0}
    r = picked("🔃️rotate", box)
    r.click(0, 0, 0).click(5, 0, 0).move(*target)
    table("rotate", f"to {angle}", r, {"angle": radians(angle), "angle:sweep": abs(angle)})
for tool, volume in (("↕️scale1d", 72), ("🪗️scale3d", 648)):
    s = picked(tool, box)
    s.click(0, 0, 0).click(2, 0, 0).move(6, 0, 0)
    table(tool[2:], "factor 3", s, {"factor": 3, "reference": 2, "target": 6})
    table(tool, "factor 3: volume of the ghost", s, {"volume:ghosts": volume})
for count in (1, 3):
    c = picked("📋️copy", box)
    c.click(0, 0, 0)("set.count", count).move(6, 0, 0)
    table("copy", f"n={count}", c, {"distance": 6, "copies": count, "reach": 6 * count})
for a, b, offset in (((6, 0, 0), (6, 5, 0), 8), ((0, 0, 0), (1, 1, 0), sqrt(2))):
    m = picked("🪞️mirror", box)
    m.click(*a).move(*b)
    table("mirror", f"{a}{b}", m, {"offset": offset})
for tool in ("🍥️fillet", "🪓️chamfer"):
    for corner, l1, l2 in ((90, 4, 4), (30, 4, 4), (150, 4, 4), (30, 10, 1)):
        a = radians(corner)
        s = S(tool, (curve("a", [[0, 0, 0], [l1, 0, 0]]), curve("b", [[0, 0, 0], [l2 * cos(a), l2 * sin(a), 0]])))
        s("selection.changed", ["a"])("selection.changed", ["b"])
        short = min(l1, l2)
        largest = short * math.tan(a / 2) if "fillet" in tool else short
        table(tool, f"corner {corner} legs {l1}/{l2}", s, {"limit": largest})
        s("confirm")
        table(tool, f"corner {corner} legs {l1}/{l2}: the default is half the shorter curve, at most the limit, and commits", s, {"state": "committed"})
for target, angle in (((4, 0, 0), 0), ((3, 0, 1), 45), ((2, 0, 3), 90)):
    e = picked("🚀️extrudeCrv", curve("c", [[0, 0, 0], [4, 0, 0]]))
    e("mode.direction").click(*target).move(target[0] + (target[0] - 2), 0, target[2] * 2)
    distance = 2 * math.dist(target, (2, 0, 0))
    table("🚀️extrudeCrv", f"direction {angle} deg to curve", e, {"area": 4 * distance * sin(radians(angle))})
for outline, volume, plan in (([[0, 0, 0], [4, 0, 0], [4, 3, 0], [0, 3, 0], [0, 0, 0]], 24, True), ([[0, 0, 0], [4, 0, 0], [4, 0, 3], [0, 0, 3], [0, 0, 0]], 0, False)):
    case = "horizontal 4x3" if plan else "upright 4x3 profile, +Z"
    e = picked("🧱️extrudeWire", {"id": "w", "typology": "curve.polyline", "points": outline})
    e("set.distance", 2)
    table("🧱️extrudeWire", case + ": swept volume", e, {"volume": volume})
    o = picked("🧭️offsetSurface", {"id": "w", "typology": "surface.planar", "points": outline})
    o("set.distance", 2)
    if plan:
        table("🧭️offsetSurface", case, o, {"area": 12})
def drawn(tool, identity, outline, typology="curve.polyline"):
    session = S(tool, [{"id": identity, "points": outline, "typology": typology}])
    session("selection.changed", [identity])
    if tool in CONFIRMS_PICK:
        session("confirm")
    return session


floor = [[0, 0, 0], [4, 0, 0], [4, 3, 0], [0, 3, 0], [0, 0, 0]]
dragged = drawn("🧱️extrudeWire", "w", floor)
dragged("pointer.down", [0, 0, 0]).move(0, 0, -2)
table("🧱️extrudeWire", "horizontal 4x3 dragged 2 m down: swept volume", dragged, {"distance": 2, "volume": 4 * 3 * 2})
dragged("pointer.down", [0, 0, -2])
table("🧱️extrudeWire", "horizontal 4x3 dragged 2 m down commits", dragged, {"state": "committed"})
rise = 3 * sin(radians(45))
for name, outline, volume in (
    ("upright profile turned 30 degrees in plan", turned(radians(30), [0, 0, 0], [4, 0, 0], [4, 0, 3], [0, 0, 3], [0, 0, 0]), 0),
    ("profile tilted 45 degrees", [[0, 0, 0], [4, 0, 0], [4, rise, rise], [0, rise, rise], [0, 0, 0]], 4 * 3 * 2 * cos(radians(45))),
):
    swept = drawn("🧱️extrudeWire", "w", outline)
    swept("set.distance", 2)
    table("🧱️extrudeWire", name + ": swept volume", swept, {"volume": volume})
down = drawn("🚀️extrudeCrv", "c", [[0, 0, 0], [4, 0, 0]], "curve.line")
down.move(2, 0, -3)
table("🚀️extrudeCrv", "dragged 3 m down: a positive height and the area", down, {"area": 4 * 3, "dimension:height": 3, "distance": 3})
down("pointer.down", [2, 0, -3])
table("🚀️extrudeCrv", "dragged 3 m down commits", down, {"state": "committed"})
square = drawn("🚀️extrudeCrv", "c", [[0, 0, 0], [4, 0, 0]], "curve.line")
square.click(6, 0, 0)
table("🚀️extrudeCrv", "pointer square to the direction does not commit", square, {"state": "extrusion_distance"})
face = drawn("🧭️offsetSurface", "w", floor, "surface.planar")
face("pointer.down", [0, 0, 0]).move(0, 0, -1.5)
table("🧭️offsetSurface", "dragged 1.5 m down: a positive distance", face, {"distance": 1.5})
# endregion 🔖️Shapes



# region 🔖️Existing openings
def holed_wall(length, *holes, thickness=0.3, height=2.75):
    """🕳️ A wall along +X whose openings are given in metres (from, to, sill, head) and recorded in fractions."""
    record = [{"from": a / length, "to": b / length, "sill": c / height, "head": d / height} for a, b, c, d in holes]
    return {"id": "w", "typology": "building.building.wall", "origin": [0, -thickness / 2, 0], "extent": [length, thickness, height], "yaw": 0.0, "openings": record}


def free_start(length, width, wanted, holes, sill, head):
    """🧭️ The free run start nearest to `wanted`: the complement of the blocked intervals, or `wanted` when none is left."""
    free = [(0.0, length - width)]
    for a, b, low, high in holes:
        if min(head, high) - max(sill, low) <= 1e-6:
            continue
        cut = (a - width, b)
        free = [piece for start, end in free for piece in ((start, min(end, cut[0])), (max(start, cut[1]), end)) if piece[1] - piece[0] >= -1e-9]
    near = [min(max(wanted, start), end) for start, end in free]
    return min(near, key=lambda at: abs(at - wanted)) if near else wanted


def neighbour_gaps(start, width, holes, sill, head):
    """📏️ The clear distance to the nearest opening before and after the run, `None` without one or when touching."""
    level = [(a, b) for a, b, low, high in holes if min(head, high) - max(sill, low) > 1e-6]
    before = [start - b for a, b in level if b <= start + 1e-6]
    after = [a - start - width for a, b in level if a >= start + width - 1e-6]
    return [min(gaps) if gaps and min(gaps) > 1e-6 else None for gaps in (before, after)]


DOOR, WINDOW = (1.135, 0.0, 2.135), (1.2, 0.9, 2.15)
for tool, (width, sill, head), case, length, holes, pointer in (
    ("placeDoor", DOOR, "slides to the free side before an existing opening", 6.0, [(2.4, 3.6, 0.0, 2.2)], 2.8),
    ("placeDoor", DOOR, "slides to the free side after an existing opening", 6.0, [(2.4, 3.6, 0.0, 2.2)], 3.2),
    ("placeDoor", DOOR, "keeps a free spot beside an existing opening", 6.0, [(0.2, 1.2, 0.0, 2.2)], 4.0),
    ("placeDoor", DOOR, "slides past a cluster of openings", 9.0, [(2.0, 3.0, 0.0, 2.2), (3.0, 4.0, 0.0, 2.2), (4.4, 5.4, 0.0, 2.2)], 3.4),
    ("placeDoor", DOOR, "stands between two openings", 7.0, [(0.2, 1.2, 0.0, 2.2), (5.0, 6.2, 0.9, 2.15)], 3.0),
    ("placeWindow", WINDOW, "slides off a door opening", 6.0, [(2.4, 3.6, 0.0, 2.135)], 3.2),
    ("placeWindow", WINDOW, "stays above an opening below the sill", 6.0, [(2.4, 3.6, 0.0, 0.8)], 3.0),
):
    d = S(tool, [holed_wall(length, *holes)]).move(pointer, 0, 0)
    start = free_start(length, width, min(max(pointer - width / 2, 0), length - width), holes, sill, head)
    before, after = neighbour_gaps(start, width, holes, sill, head)
    table(tool, case, d, {"dimension:to-start": start, "dimension:to-end": length - start - width, "dimension:gap-before": before, "dimension:gap-after": after})
for tool, event in (("placeDoor", "set.offset"), ("placeWindow", "set.offset")):
    d = S(tool, [holed_wall(6.0, (2.4, 3.6, 0.0, 2.2))]).move(1.0, 0, 0)(event, 2.0).click(2.6, 0.5, 0)
    table(tool, "a typed distance into an existing opening is refused", d, {"state": "orient" if tool == "placeDoor" else "sill"})
d = S("placeDoor", [holed_wall(2.4, (0.8, 1.6, 0.0, 2.2))]).click(1.2, 0, 0)
table("placeDoor", "no free position left on the wall", d, {"state": "aim", "dimension:to-start": 1.2 - 1.135 / 2})
w = S("placeWindow", [holed_wall(6.0, (2.4, 3.6, 0.0, 0.8))]).click(3.0, 0, 0)("set.sill", 0.5)("confirm")
table("placeWindow", "a sill lowered into an existing opening is refused", w, {"state": "sill"})
h = S("placeWall")("set.thickness", 0.3)
h.click(0, 0, 0).click(4, 0, 0).click(4, 3, 0)("set.height", 4.2)("confirm")
table("placeWall", "a height typed after the points raises every segment", h, {"volume": 7.0 * 0.3 * 4.2})
host = holed_wall(8.0, (3.0, 4.0, 0.0, 2.2), thickness=0.3, height=2.7)
host["typology"] = "energy.energy.externalwall"
for case, pointer, events, state in (
    ("a window on an existing opening is refused", 3.5, (), "opening_layout"),
    ("a window beside an existing opening commits", 6.0, (), "committed"),
    ("a second window reaching into an existing opening is refused", 1.0, (("set.count", 2), ("set.spacing", 2.0)), "opening_layout"),
    ("two windows on both sides of an existing opening commit", 1.0, (("set.count", 2), ("set.spacing", 4.0)), "committed"),
):
    w = S("constructWindows", [host]).click(pointer, 0, 0)
    for event, value in events:
        w(event, value)
    count = dict(events).get("set.count", 1)
    table("constructWindows", case + ": ratio counts the existing opening", w, {"existingArea": 1.0 * 2.2, "wwr": (count * 1.2 * 1.2 + 1.0 * 2.2) / (8.0 * 2.7)})
    w("confirm")
    table("constructWindows", case, w, {"state": state})
# endregion 🔖️Existing openings


# region 🔖️Curve corners
def corner_rule():
    """📐️ The independent oracle of the shared curve fillet and chamfer rule."""
    root = next(p for p in pathlib.Path(__file__).resolve().parents if p.name == "📐️cad" and (p / "🏅️standards").is_dir())
    path = root / "🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction/🧪️tests/🌐️languages/📐️curve-corners/🐍️.py"
    loaded = importlib.util.spec_from_file_location("curve_corners", path)
    module = importlib.util.module_from_spec(loaded)
    loaded.loader.exec_module(module)
    return module


rule = corner_rule()
CORNER_TOOLS = {"fillet": ("🍥️fillet", "set.radius"), "chamfer": ("🪓️chamfer", "set.distance")}
for case in rule.build()["cases"]:
    tool, entry = CORNER_TOOLS[case["kind"]]
    s = S(tool, [curve("a", case["first"]), curve("b", case["second"])])
    s("selection.changed", ["a"])("selection.changed", ["b"])(entry, case["size"])
    refusal = case["expect"].get("refusal")
    figures = {} if refusal == "corner-unreached" else {"limit": case["expect"].get("largest")}
    if refusal is None:
        found = rule.corner([p[:2] for p in case["first"]], [p[:2] for p in case["second"]])
        reach = min(found[5], found[6])
        figures = {"limit": reach * (math.tan(found[7] / 2) if case["kind"] == "fillet" else 1), "length": case["expect"]["length"]}
        table(tool, f"{case['name']}: resulting length", s, figures)
    elif refusal == "corner-too-large":
        found = rule.corner([p[:2] for p in case["first"]], [p[:2] for p in case["second"]])
        table(tool, f"{case['name']}: permitted range", s, {"limit": min(found[5], found[6]) * (math.tan(found[7] / 2) if case["kind"] == "fillet" else 1)})
    s("confirm")
    table(tool, f"{case['name']}: {'commits' if refusal is None else 'is refused'}", s, {"state": "committed" if refusal is None else "set_radius" if case["kind"] == "fillet" else "set_distance"})
default_radius = 4 * math.tan(radians(15))
s = S("🍥️fillet", [curve("a", [[0, 0, 0], [4, 0, 0]]), curve("b", [[0, 0, 0], [4 * cos(radians(30)), 2, 0]])])
s("selection.changed", ["a"])("selection.changed", ["b"])
table("🍥️fillet", "30 degrees: an empty radius is clamped to 4 tan 15, so the arc alone remains", s, {"length": default_radius * radians(150)})
for tool, kind in (("🪓️chamfer", "chamfer"), ("🍥️fillet", "fillet")):
    s = S(tool, [curve("a", [[100, 0, 0], [103, 0, 0]]), curve("b", [[104, 1, 0], [104, 4, 0]])])
    s("selection.changed", ["a"])("selection.changed", ["b"])
    table(tool, "gap: an empty size is half the shorter curve, the legs reach the corner", s, {"length": rule.expected([(100, 0), (103, 0)], [(104, 1), (104, 4)], kind, 1.5)["length"]})
# endregion 🔖️Curve corners


# region 🔖️Solid edges
CUBOID = {"id": "block", "typology": "spatial.shape.primitive.box", "origin": [0, 0, 0], "extent": [4, 3, 2], "yaw": 0.0}
ELL = {"id": "ell", "typology": "spatial.shape.solid.derived", "solid": {"kind": "prism", "outline": [[0, 0], [4, 0], [4, 2], [2, 2], [2, 4], [0, 4]], "height": 1}}
SHORTEST = 1e-4


def on(name, kind, *at):
    return {"object": name, "kind": kind, "at": list(at)}


for tool, size in (("🍥️fillet", "radius"), ("🪓️chamfer", "distance")):
    front, top = on("block", "edge", 2, 0, 2), on("block", "face", 2, 1.5, 2)
    one = {"edges": 1, "length": 4, "inward": None, "limit": min(3, 2) - SHORTEST}
    picking = lambda *picks, objects=(CUBOID,): S(tool, objects)("selection.changed", list(picks))
    sizing = lambda: picking(front)("confirm")
    state = f"set_edge_{size}"
    table(tool, "solid: one edge of a block", picking(front), one)
    table(tool, "solid: the top face stands for its four edges", picking(top), {"edges": 4, "length": 2 * (4 + 3), "inward": None, "limit": min(4 / 2, 3 / 2, 2) - SHORTEST})
    table(tool, "solid: the inward edge of an L prism", picking(on("ell", "edge", 2, 2, 0.5), objects=(ELL,)), {"edges": 1, "length": 1, "inward": 1, "limit": 2 - SHORTEST})
    table(tool, "solid: edges of two bodies are refused and confirm stays", picking(front, on("ell", "edge", 2, 2, 0.5), objects=(CUBOID, ELL))("confirm"), {"state": f"select_first_curve_to_{tool[2:]}", "limit": None})
    table(tool, "solid: confirm starts at a tenth of a metre", sizing(), {"state": state, size: 0.1, "limit": one["limit"], "edges": 1, "length": 4, "dimension:reach": 0.1})
    table(tool, "solid: a drag into the top face sizes the blend", sizing().move(2, 0.7, 2), {"state": state, size: 0.7, "dimension:reach": 0.7})
    table(tool, "solid: a drag beyond the solid stops at the largest size", sizing().move(2, 9, 2), {"state": state, size: one["limit"]}, {size: 1e-6})
    table(tool, "solid: a click applies the dragged size", sizing().click(2, 0.35, 2), {"state": "committed"})
    table(tool, "solid: a typed size beyond the largest stays in the state", sizing()(f"set.{size}", 5).move(2, 0.5, 2)("confirm").click(2, 0.5, 2), {"state": state, size: 5, "limit": one["limit"], "dimension:reach": 5})
    table(tool, "solid: a typed size commits with confirm", sizing()(f"set.{size}", 0.75)("confirm"), {"state": "committed"})
    table(tool, "solid: undo keeps the picked edges", sizing()("undo.pick"), {"state": f"select_first_curve_to_{tool[2:]}", **one})
    table(tool, "solid: two confirms commit the top face", picking(top)("confirm")("confirm"), {"state": "committed"})
# endregion 🔖️Solid edges


# region 🔖️Press, drag and release
def gesture(tool, start, end, released=True, **held):
    """🤏️ Press at `start`, move to `end` and, with `released`, let go there, one screen pixel covering a centimetre."""
    pointer = lambda point: {"point": list(point), "unitsPerPixel": 0.01, **held}
    session = S(tool)("press", pointer(start))("pointer.move", pointer(end))
    return session("release", pointer(end)) if released else session


def tap(tool, start):
    """👆️ A press let go three pixels away: a plain click."""
    session = S(tool)("press", {"point": list(start), "unitsPerPixel": 0.01})
    return session("release", {"point": [start[0] + 0.03, start[1], start[2]], "unitsPerPixel": 0.01})


length = math.dist((0, 0), (4, 3))
table("placeWall", "one drag draws a 4-3-5 segment and the tool stays open", gesture("placeWall", (0, 0, 0), (4, 3, 0)), {"state": "drawing", "total": length, "segments": 1, "volume": length * 0.2 * 2.7})
table("placeWall", "Shift held during the drag: the segment runs at 0 degrees", gesture("placeWall", (0, 0, 0), (4, 0.7, 0), shift=True), {"state": "drawing", "total": 4.0, "volume": 4 * 0.2 * 2.7})
table("placeWall", "Shift held during the drag: the segment runs at 270 degrees", gesture("placeWall", (0, 0, 0), (0.7, -3, 0), shift=True), {"state": "drawing", "total": 3.0, "volume": 3 * 0.2 * 2.7})
table("placeWall", "a short press and release is only the first click", tap("placeWall", (0, 0, 0)), {"state": "drawing", "total": 0.0})
run = math.dist((0.3, 0.4), (4.3, 3.4))
table("line", "a drag shows the length before letting go", gesture("🖊️line", (0.3, 0.4, 0), (4.3, 3.4, 0), False), {"state": "end_of_line", "length": run, "angle": atan2(3, 4), "dimension:length": run})
table("line", "letting go after the drag commits the line", gesture("🖊️line", (0.3, 0.4, 0), (4.3, 3.4, 0)), {"state": "committed"})
table("line", "Shift held during the drag: the line keeps its length at 0 degrees", gesture("🖊️line", (0, 0, 0), (4, 1, 0), False, shift=True), {"length": math.hypot(4, 1), "angle": 0.0, "dy": 0.0})
table("line", "a short press and release stays at the first point", tap("🖊️line", (0.3, 0.4, 0)), {"state": "end_of_line"})
table("plane", "a drag shows the rectangle before letting go", gesture("✈️plane", (0, 0, 0), (3, 2, 0), False), {"state": "other_corner_or_length", "width": 3, "depth": 2, "area": 6, "perimeter": 10})
table("plane", "letting go after the drag commits the rectangle", gesture("✈️plane", (0, 0, 0), (3, 2, 0)), {"state": "committed"})
table("plane", "Shift held during the drag: a square with the larger side, to the left and up", gesture("✈️plane", (0, 0, 0), (-3, 2, 0), False, shift=True), {"width": 3, "depth": 3, "area": 9, "perimeter": 12})
table("plane", "Shift drag along one axis still commits a square", gesture("✈️plane", (0, 0, 0), (3, 0, 0), shift=True), {"state": "committed"})
table("plane", "a short press and release stays at the first corner", tap("✈️plane", (0, 0, 0)), {"state": "other_corner_or_length"})
table("box", "one drag draws the footprint, the height follows", gesture("📦️box", (0, 0, 0), (3, 2, 0)), {"state": "first_corner_height", "area": 6, "height": 0.25, "volume": 6 * 0.25})
table("box", "Shift held during the drag: a square footprint in the direction of the drag", gesture("📦️box", (0, 0, 0), (3, -2, 0), shift=True), {"state": "first_corner_height", "area": 9, "dimension:width": 3, "dimension:depth": 3, "volume": 9 * 0.25})
table("box", "a short press and release stays at the first corner", tap("📦️box", (0, 0, 0)), {"state": "first_corner_other_or_length"})
table("placeSlab", "a drag shows the slab before letting go", gesture("placeSlab", (0, 0, 0), (6, 4, 0), False), {"state": "sizing", "area": 24, "perimeter": 20, "volume": 24 * 0.2})
table("placeSlab", "letting go after the drag commits the slab", gesture("placeSlab", (0, 0, 0), (6, 4, 0)), {"state": "committed"})
table("placeSlab", "Shift held during the drag: a square slab with the larger side", gesture("placeSlab", (0, 0, 0), (-6, 4, 0), False, shift=True), {"area": 36, "perimeter": 24, "dimension:length": 6, "dimension:width": 6})
table("placeSlab", "a short press and release stays at the first corner", tap("placeSlab", (0, 0, 0)), {"state": "sizing"})
# endregion 🔖️Press, drag and release


# region 🔖️Live results
def cube(name, origin, size):
    return {"id": name, "typology": "spatial.shape.primitive.box", "origin": origin, "extent": size, "yaw": 0.0}


def joined(*ids):
    return ",".join(ids)


REFUSED = {"status": "refused", "refused": "empty-shape", "reason": {"en": "the operation produced an empty shape", "de": "die Operation ergab eine leere Form"}}
ready = lambda **measures: {"status": "ready", **measures}
ONE, OTHER, APART = cube("a", [0, 0, 0], [2, 2, 2]), cube("b", [1, 1, 1], [2, 2, 2]), cube("far", [6, 0, 0], [1, 1, 1])
OVERLAP = 1 * 1 * 1
RAIL, FENCE = curve("run", [[0, 0, 0], [4, 0, 0]]), curve("cut", [[1, -1, 0], [1, 1, 0]])


def shown(tool, case, operands, commits, measures, members):
    """🔮️ One tool with complete operands: rows while computing, when ready and when refused, then the committed ids."""
    at = operands()
    table(tool, f"{case}: no measure while computing", at, {name: None for name in (*members, "reason")})
    table(tool, f"{case}: the measures of a ready result", operands()("result", ready(**measures)), {**measures, "reason": None})
    table(tool, f"{case}: a refused result shows its reason", operands()("result", REFUSED), {**{name: None for name in members}, "reason": REFUSED["reason"]})
    table(tool, f"{case}: the commit takes the picked objects", operands()("confirm"), {"state": "committed", **{f"commit:{name}": ids for name, ids in commits.items()}})


def pair(tool, first, second, *scene):
    return lambda: S(tool, scene)("selection.changed", first)("confirm")("selection.changed", second)


shown("➕️booleanUnion", "union of two boxes", lambda: S("➕️booleanUnion", [ONE, OTHER])("selection.changed", ["a", "b"]), {"targets": joined("a", "b")}, {"volume": 8 + 8 - OVERLAP, "overlapVolume": OVERLAP, "parts": 1}, ("volume", "overlapVolume", "parts"))
shown("✖️booleanIntersection", "intersection of two boxes", pair("✖️booleanIntersection", ["a"], ["b"], ONE, OTHER), {"first": "a", "second": "b"}, {"volume": OVERLAP, "parts": 1}, ("volume", "parts"))
shown("➖️booleanDifference", "one box less another", pair("➖️booleanDifference", ["a"], ["b"], ONE, OTHER), {"base": "a", "cutters": "b"}, {"volume": 8 - OVERLAP, "removedVolume": OVERLAP, "parts": 1}, ("volume", "removedVolume", "parts"))
shown("✂️split", "split of a line", pair("✂️split", ["run"], ["cut"], RAIL, FENCE), {"targets": "run", "cutters": "cut"}, {"length": 1 + 3, "parts": 2}, ("volume", "length", "parts"))
shown("✏️trim", "trim of a line", pair("✏️trim", ["cut"], ["run"], RAIL, FENCE), {"targets": "run", "cutters": "cut"}, {"length": 4 - 1, "removedLength": 1, "parts": 1}, ("volume", "removedVolume", "length", "removedLength", "parts"))
table("➕️booleanUnion", "one operand: the refusal stays behind the tool's own prompt", S("➕️booleanUnion", [ONE])("selection.changed", ["a"])("result", REFUSED), {"reason": None, "objects": 1})
table("➖️booleanDifference", "the same objects twice: the refusal stays behind the tool's own message", pair("➖️booleanDifference", ["a"], ["a"], ONE)()("result", REFUSED), {"reason": None})
table("➕️booleanUnion", "disjoint boxes stay two parts", S("➕️booleanUnion", [ONE, APART])("selection.changed", ["a", "far"])("result", ready(volume=9, overlapVolume=0, parts=2)), {"volume": 9, "overlapVolume": 0, "parts": 2})

for tool, size, section in (("🍥️fillet", "radius", 0.5 ** 2 * (1 - pi / 4)), ("🪓️chamfer", "distance", 0.5 ** 2 / 2)):
    front = on("block", "edge", 2, 0, 2)
    sizing = lambda: S(tool, (CUBOID,))("selection.changed", [front])("confirm")(f"set.{size}", 0.5)
    blended = {"volume": 24 - 4 * section, "volumeChange": -4 * section, "parts": 1}
    table(tool, "solid: the measures of the blended solid follow", sizing()("result", ready(**blended)), {**blended, "reason": None, size: 0.5})
    table(tool, "solid: a refused blend shows its reason", sizing()("result", REFUSED), {"volume": None, "reason": REFUSED["reason"]})
    table(tool, "solid: a size beyond the largest keeps the tool's own message alone", sizing()(f"set.{size}", 5)("result", REFUSED), {"reason": None})
    table(tool, "solid: the commit takes the radius that was shown", sizing()("confirm"), {"state": "committed", f"commit:{size}": 0.5})
# endregion 🔖️Live results


def rendered():
    dump = lambda v: json.dumps(v, ensure_ascii=False, separators=(", ", ": "))
    head = {"schema": "cad.interaction-spec.figures", "note": "Figures the tools show, expected from geometry and building rules. A figure is a readout row id, dimension:<id>, angle:<id> (degrees, unsigned), volume:<parts id>, commit:<parameter> (a size, or the committed ids joined by commas) or state; value and absolute tolerance. The event [confirm, {until: state}] confirms until the tool is in that state; [result, {…}] is the live result the tool is given, since a simulator has no exact kernel. Run by simulate-interaction.py --check."}
    return "{\n" + "".join(f"  {dump(k)}: {dump(v)},\n" for k, v in head.items()) + '  "cases": [\n' + ",\n".join("    " + dump(case) for case in CASES) + "\n  ]\n}\n"


def json_only(text):
    """🧾️ The rows and figures the fixture holds that this oracle does not compute."""
    computed = {}
    for case in CASES:
        computed.setdefault((case["tool"], case["name"]), set()).update(case["figures"])
    found = []
    for row in json.loads(text)["cases"]:
        key = (row["tool"], row["name"])
        if key not in computed:
            found.append(f"{key[0]}: {key[1]!r}")
        else:
            found.extend(f"{key[0]}: {key[1]!r} figure {name!r}" for name in row["figures"] if name not in computed[key])
    return found


if __name__ == "__main__":
    if sys.argv[1:] not in ([], ["--check"], ["--write"]):
        sys.exit("usage: oracle.py [--check | --write]")
    fixture = pathlib.Path(__file__).with_name("🔣️.json")
    text = fixture.read_text(encoding="utf8") if fixture.exists() else '{"cases": []}'
    lost = json_only(text)
    if lost:
        rows = "".join(f"\n  {row}" for row in lost)
        sys.exit(f"{len(lost)} rows exist only in the JSON; add them to CASES in this oracle (or delete them from the JSON if they are obsolete). Nothing was written:{rows}")
    if sys.argv[1:] == ["--write"]:
        fixture.write_text(rendered(), encoding="utf8")
    elif text != rendered():
        sys.exit("the figure table differs from the recomputed one; run with --write")
    print(f"{sum(len(case['figures']) for case in CASES)} figures in {len(CASES)} cases")
