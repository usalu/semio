"""🛠️ Oracle of the modelling tools (solids, arrays, curves, surfaces): the scripted steps and the closed-form measure every
commit must produce, computed with the Python standard library only. OpenCASCADE checks the same table through
`🔮️opencascade.mjs` beside this file.

`python3 -I 🐍️oracle.py` checks `🔣️.json`, `--write` rewrites it.
"""
import json
import math
import pathlib
import sys

FIXTURE = pathlib.Path(__file__).with_name("🔣️.json")
PI, TAU = math.pi, math.tau

BOX = {"id": "box-a", "typology": "spatial.shape.primitive.box", "origin": [0, 0, 0], "extent": [4, 3, 2]}
PLANE = {"id": "plane-1", "typology": "spatial.shape.surface.plane", "origin": [0, 0, 1], "extent": [4, 4, 0.02]}


def ring(*points):
    return [list(point) for point in points] + [list(points[0])]


WIRES = {
    "square": ring((0, 0, 0), (4, 0, 0), (4, 4, 0), (0, 4, 0)),
    "inner": ring((1, 1, 0), (3, 1, 0), (3, 3, 0), (1, 3, 0)),
    "profile": ring((1, 0, 0), (2, 0, 0), (2, 0, 1), (1, 0, 1)),
    "riser": [[1, 0, 0], [1, 0, 2]],
    "slant": [[1, 0, 0], [2, 0, 1]],
    "rail": [[0, 0, 0], [0, 0, 5]],
    "corner": [[0, 0, 0], [4, 0, 0], [4, 3, 0]],
    "cutline": [[2, -1, 0], [2, 5, 0]],
    "notched": ring((0, 0, 0), (6, 0, 0), (6, 4, 0), (3.5, 4, 0), (3.5, 1, 0), (2.5, 1, 0), (2.5, 4, 0), (0, 4, 0)),
}


BEZIER = [[0, 0, 0], [1, 2, 0], [3, 2, 0], [4, 0, 0]]


def bezier_offset_length(distance, steps=20000):
    """The length of the left offset of the Bezier arch: its own length minus the distance times its signed turning."""
    def speed(t):
        d = [3 * ((1 - t) ** 2 * (BEZIER[1][k] - BEZIER[0][k]) + 2 * (1 - t) * t * (BEZIER[2][k] - BEZIER[1][k]) + t**2 * (BEZIER[3][k] - BEZIER[2][k])) for k in (0, 1)]
        return math.hypot(*d)

    h = 1 / steps
    length = h / 3 * sum((1 if i in (0, steps) else 4 if i % 2 else 2) * speed(i * h) for i in range(steps + 1))
    turning = math.atan2(-2, 1) - math.atan2(2, 1)
    return length - distance * turning


NOTCHED_ARC = {"id": "notched-arc", "pieces": [
    {"from": [0, 0, 0], "to": [4, 0, 0]},
    {"from": [4, 0, 0], "to": [4, 2, 0]},
    {"from": [4, 2, 0], "to": [3, 2, 0]},
    {"center": [2, 2.75, 0], "normal": [0, 0, -1], "from": [3, 2, 0], "sweep": 2 * math.atan2(1, 0.75)},
    {"from": [1, 2, 0], "to": [0, 2, 0]},
    {"from": [0, 2, 0], "to": [0, 0, 0]},
]}


def notched_arc_offset_length(reach):
    """The outward offset of the rectangle with that shallow arc in its top, further than the arc can be mitred with its
    neighbours (beyond 1) and up to its radius (1.25): the four corners stay sharp, the two ends of the notch are turned
    about, and the notch arc keeps what is left of its radius."""
    half_turn = math.atan2(1, 0.75)
    return 10 + 8 * reach + 2.5 * half_turn


def exact():
    """The exact axis-aligned bounds of parametric and computed round bodies, from a few millimetres to hundreds of metres."""
    body = lambda name, kind, origin, extent: {"id": name, "typology": f"spatial.shape.solid.{kind}", "origin": origin, "extent": extent}
    objects = [body("post", "cylinder", [10, 10, 0], [4, 4, 3]), body("ball", "sphere", [-10, 0, 2], [3, 3, 3])]
    stand = lambda name, of, bounds: {"name": name, "of": of, "bounds": bounds}
    build = lambda name, action, params, bounds: {"name": name, "action": action, "params": params, "bounds": bounds}
    torus = lambda center, ring, tube: build("torus", "solid.torus", {"center": center, "radius": ring, "tubeRadius": tube}, [[center[0] - ring - tube, center[1] - ring - tube, center[2] - tube], [center[0] + ring + tube, center[1] + ring + tube, center[2] + tube]])
    return {
        "scene": {"objects": objects, "wires": [], "splines": []},
        "cases": [
            stand("a cylinder stands on its origin", "post", [[8, 8, 0], [12, 12, 3]]),
            stand("a sphere lies about its origin", "ball", [[-11.5, -1.5, 0.5], [-8.5, 1.5, 3.5]]),
            build("a grown cylinder", "solid.offset", {"targets": ["post"], "distance": 0.5}, [[7.5, 7.5, -0.5], [12.5, 12.5, 3.5]]),
            build("a shrunk sphere", "solid.offset", {"targets": ["ball"], "distance": -0.5}, [[-11, -1, 1], [-9, 1, 3]]),
            {**torus([0, 0, 0], 0.004, 0.001), "name": "a ring of a few millimetres"},
            {**torus([300, 200, 5], 150, 2), "name": "a ring of hundreds of metres"},
        ],
    }


def select(*ids):
    return {"select": list(ids)}


def event(name, point=None, value=None):
    step = {"event": name}
    if point is not None:
        step["point"] = list(point)
    if value is not None:
        step["value"] = value
    return step


def down(*point):
    return event("pointer.down", point)


def typed(field, value):
    return event(f"set.{field}", value=value)


GO = event("confirm")


def arc_length(a, b, steps=20000):
    """The perimeter of an ellipse by Simpson's rule."""
    f = lambda t: math.hypot(a * math.sin(t), b * math.cos(t))
    h = TAU / steps
    return h / 3 * sum((1 if i in (0, steps) else 4 if i % 2 else 2) * f(i * h) for i in range(steps + 1))


def case(name, interaction, steps, **expect):
    expect.setdefault("outcome", "replace")
    return {"name": name, "interaction": interaction, "steps": steps, "expect": expect}


def cases():
    top, sides = "box-a.face:+z", [f"box-a.face:{side}" for side in ("+x", "-x", "+y", "-y")]
    taper = math.tan(math.radians(10))
    axis = [down(0, 0, 0), down(0, 0, 1)]
    return [
        case("shell with the top open", "solid.shell", [select(top), GO, typed("thickness", 0.2)], volume=24 - 3.6 * 2.6 * 1.8, count=1),
        case("closed shell", "solid.shell", [select("box-a"), GO, typed("thickness", 0.2)], volume=24 - 3.6 * 2.6 * 1.6, count=1),
        case("solid grown", "solid.offset", [select("box-a"), GO, typed("distance", 0.5)], volume=5 * 4 * 3, count=1),
        case("solid shrunk", "solid.offset", [select("box-a"), GO, typed("distance", -0.5)], volume=3 * 2 * 1, count=1),
        case("solid consumed", "solid.offset", [select("box-a"), GO, typed("distance", -2)], outcome="rejected"),
        case("draft of four sides", "solid.draft", [select(*sides), GO, down(0, 0, 0), typed("angle", 10)], volume=24 - 28 * taper + 32 * taper**2 / 3, count=1),
        case("revolve a face", "solid.revolve", [select("profile"), GO, *axis, typed("angle", 360)], volume=3 * PI, count=1),
        case("revolve a face a quarter", "solid.revolve", [select("profile"), GO, *axis, typed("angle", 90)], volume=3 * PI / 4, count=1),
        case("revolve a line into a cylinder", "solid.revolve", [select("riser"), GO, *axis, GO], area=4 * PI, count=1),
        case("revolve a slant into a cone", "solid.revolve", [select("slant"), GO, *axis, GO], area=3 * PI * math.sqrt(2), count=1),
        case("revolve a wide arc into a dome", "solid.revolve", [select("meridian"), GO, *axis, GO], area=2 * TAU * 20**2, count=1),
        case("pipe along a line", "solid.pipe", [select("rail"), GO, typed("radius", 0.5)], volume=PI * 0.25 * 5, count=1),
        case("cone", "solid.cone", [down(10, 0, 0), typed("radius", 1), typed("height", 3), GO], volume=PI, count=1),
        case("truncated cone", "solid.cone", [down(10, 0, 0), typed("radius", 2), typed("height", 3), typed("topRadius", 1)], volume=7 * PI, count=1),
        case("torus", "solid.torus", [down(10, 10, 0), typed("radius", 3), typed("tubeRadius", 1)], volume=6 * PI**2, count=1),
        case("square pyramid", "solid.pyramid", [down(10, 0, 0), down(12, 0, 0), typed("height", 3)], volume=8, count=1),
        case("hexagonal prism", "solid.prism", [down(10, 0, 0), down(11, 0, 0), typed("height", 2)], volume=3 * math.sqrt(3), count=1),
        case("tube", "solid.tube", [down(10, 0, 0), typed("radius", 2), typed("inner", 1), typed("height", 3)], volume=9 * PI, count=1),
        case("linear array", "transform.arrayLinear", [select("box-a"), GO, down(20, 0, 0), down(25, 0, 0)], outcome="copy", count=2),
        case("polar array", "transform.arrayPolar", [select("box-a"), GO, down(-5, -5, 0), GO], count=3),
        case("grid array", "transform.arrayGrid", [select("box-a"), GO, down(20, 20, 0), down(25, 24, 0)], count=5),
        case("rectangle", "curve.rectangle", [down(10, 10, 0), down(14, 13, 0)], outcome="objects", length=14, count=1),
        case("rectangle from its centre", "curve.rectangleCentre", [down(10, 10, 0), down(12, 11, 0)], outcome="objects", length=12, count=1),
        case("rectangle by three points", "curve.rectangle3Points", [down(10, 10, 0), down(13, 14, 0), down(6, 13, 0)], outcome="objects", length=20, count=1),
        case("hexagon", "curve.polygon", [down(10, 10, 0), down(12, 10, 0)], outcome="objects", length=12, count=1),
        case("ellipse", "curve.ellipse", [down(10, 10, 0), down(13, 10, 0), typed("radius", 1)], outcome="objects", length=arc_length(3, 1), count=1),
        case("slot", "curve.slot", [down(10, 10, 0), down(14, 10, 0), typed("radius", 1)], outcome="objects", length=8 + TAU, count=1),
        case("helix", "curve.helix", [down(10, 10, 0), typed("radius", 1), typed("rise", 2), GO], outcome="objects", length=3 * math.hypot(TAU, 2), count=1, tolerance=1e-3),
        case("offset inward", "curve.offset", [select("square"), GO, typed("distance", 0.5)], outcome="objects", length=12, count=1),
        case("offset outward sharp", "curve.offset", [select("square"), GO, typed("distance", -0.5)], outcome="objects", length=20, count=1),
        case("offset outward round", "curve.offset", [select("square"), GO, event("corner.round"), typed("distance", -0.5)], outcome="objects", length=16 + PI, count=1),
        case("offset outward chamfered", "curve.offset", [select("square"), GO, event("corner.chamfer"), typed("distance", -0.5)], outcome="objects", length=16 + 2 * math.sqrt(2), count=1),
        case("offset to both sides", "curve.offset", [select("corner"), GO, event("toggle.bothSides"), typed("distance", 0.5)], outcome="objects", length=6 + 8, count=2),
        case("offset falls apart into two", "curve.offset", [select("notched"), GO, typed("distance", 0.75)], outcome="objects", length=14, count=2),
        case("offset of a spline", "curve.offset", [select("arch"), GO, typed("distance", 0.5)], outcome="objects", length=bezier_offset_length(0.5), count=1, tolerance=2e-3),
        case("offset past a collapsing arc", "curve.offset", [select("notched-arc"), GO, typed("distance", -1.25)], outcome="objects", length=notched_arc_offset_length(1.25), count=1),
        case("offset beyond the mitre of an arc", "curve.offset", [select("notched-arc"), GO, typed("distance", -1.1)], outcome="objects", length=notched_arc_offset_length(1.1), count=1),
        case("offset too far", "curve.offset", [select("square"), GO, typed("distance", 2.5)], outcome="rejected"),
        case("surface with a hole", "surface.planar", [select("square", "inner"), GO, GO], area=12, count=1),
        case("trim by a line", "surface.trim", [select("plane-1"), GO, select("cutline"), GO, down(3, 1, 1)], area=8, count=1),
        case("trim a hole out", "surface.trim", [select("plane-1"), GO, select("inner"), GO, down(0.5, 0.5, 1)], area=12, count=1),
        case("trim to the inside", "surface.trim", [select("plane-1"), GO, select("inner"), GO, down(2, 2, 1)], area=4, count=1),
    ]


def square(x, y, z, side):
    return ring((x, y, z), (x + side, y, z), (x + side, y + side, z), (x, y + side, z))


def far():
    """Results far from the origin: each commit's object stands at the low corner of the bounds listed."""
    box = lambda name, origin: {"id": name, "typology": "spatial.shape.primitive.box", "origin": origin, "extent": [2, 2, 2]}
    wires = {"sq": square(500, -700, 10, 4), "low": square(300, 300, 10, 2), "high": square(300, 300, 13, 2), "section": square(900, 900, 0, 1), "path": [[900, 900, 0], [900, 900, 5]]}
    far_case = lambda name, action, bounds, params, context=None: {"name": name, "action": action, "params": params, "context": context or {}, "bounds": bounds}
    edges = lambda name: {"edges": [name]}
    return {
        "scene": {"objects": [box("a", [1000, 2000, 50]), box("b", [1001, 2001, 51])], "wires": [{"id": name, "points": points} for name, points in wires.items()], "splines": []},
        "cases": [
            far_case("union", "solid.union", [[1000, 2000, 50], [1003, 2003, 53]], {"targets": ["a", "b"]}),
            far_case("extruded curve", "command.finish", [[500, -700, 10], [504, -696, 13]], {"resultKind": "extrusion"}, {"curves": ["sq"], "distance": 3, "direction": [0, 0, 1]}),
            far_case("loft", "surface.loft", [[300, 300, 10], [302, 302, 13]], {"sections": [edges("low"), edges("high")], "closed": False, "ruled": True}),
            far_case("sweep", "surface.sweep1", [[900, 900, 0], [901, 901, 5]], {"rail": edges("path"), "sections": [edges("section")]}),
            far_case("polyline", "curve.polyline", [[7000, 8000, 1], [7004, 8003, 1]], {}, {"points": [[7000, 8000, 1], [7004, 8000, 1], [7004, 8003, 1]]}),
        ],
    }


TILTED = {"id": "tilted", "origin": [10, 20, 30], "xAxis": [1, 0, 0], "yAxis": [0, math.cos(math.radians(30)), math.sin(math.radians(30))]}


def world(point):
    """A point of the tilted construction plane's frame in the world."""
    origin, x, y = TILTED["origin"], TILTED["xAxis"], TILTED["yAxis"]
    normal = [x[1] * y[2] - x[2] * y[1], x[2] * y[0] - x[0] * y[2], x[0] * y[1] - x[1] * y[0]]
    return [origin[k] + x[k] * point[0] + y[k] * point[1] + normal[k] * point[2] for k in range(3)]


def boxed(points):
    placed = [world(point) for point in points]
    return [[min(point[k] for point in placed) for k in range(3)], [max(point[k] for point in placed) for k in range(3)]]


def corners(x0, y0, z0, x1, y1, z1):
    return [(x, y, z) for x in (x0, x1) for y in (y0, y1) for z in (z0, z1)]


def rim(x, y, z, radius, count=2880):
    return [(x + radius * math.cos(TAU * i / count), y + radius * math.sin(TAU * i / count), z) for i in range(count)]


def regular(x, y, z, radius, sides):
    return rim(x, y, z, radius, sides)


def tilted():
    """Every kind built on a tilted construction plane: the points are picked in the plane's frame, the bounds are world."""
    on = lambda name, bounds, **how: {"name": name, "bounds": bounds, **how}
    tool = lambda name, interaction, steps, points: on(name, boxed(points), interaction=interaction, steps=steps)
    act = lambda name, action, params, points, context=None: on(name, boxed(points), action=action, params=params, context=context or {})
    sphere = [[centre - 1 for centre in world((5, 5, 0))], [centre + 1 for centre in world((5, 5, 0))]]
    torus = [(10 + (3 + math.cos(v)) * math.cos(u), 10 + (3 + math.cos(v)) * math.sin(u), math.sin(v)) for u in (TAU * i / 720 for i in range(720)) for v in (TAU * j / 360 for j in range(360))]
    centre = {"center": [10, 0, 0]}
    return {
        "plane": TILTED,
        "cases": [
            act("box", "primitive.createBoxFromCorners", {"cornerA": [1, 1, 0], "cornerB": [3, 4, 0], "height": 2}, corners(1, 1, 0, 3, 4, 2)),
            act("cylinder", "command.finish", {"resultKind": "cylinder"}, rim(5, 5, 0, 1) + rim(5, 5, 3, 1), {"points": {"base": [5, 5, 0]}, "radius": 1, "height": 3}),
            on("sphere", sphere, action="command.finish", params={"resultKind": "sphere"}, context={"points": {"center": [5, 5, 0]}, "radius": 1}),
            act("circle", "command.finish", {"resultKind": "circle"}, rim(5, 5, 0, 2), {"points": {"center": [5, 5, 0]}, "radius": 2}),
            act("line", "curve.line", {"p0": [0, 0, 0], "p1": [3, 4, 0]}, [(0, 0, 0), (3, 4, 0)]),
            tool("cone", "solid.cone", [down(10, 0, 0), typed("radius", 1), typed("height", 3), GO], rim(10, 0, 0, 1) + [(10, 0, 3)]),
            tool("torus", "solid.torus", [down(10, 10, 0), typed("radius", 3), typed("tubeRadius", 1)], torus),
            tool("tube", "solid.tube", [down(10, 0, 0), typed("radius", 2), typed("inner", 1), typed("height", 3)], rim(10, 0, 0, 2) + rim(10, 0, 3, 2)),
            tool("pyramid", "solid.pyramid", [down(10, 0, 0), down(12, 0, 0), typed("height", 3)], regular(10, 0, 0, 2, 4) + [(10, 0, 3)]),
            tool("prism", "solid.prism", [down(10, 0, 0), down(11, 0, 0), typed("height", 2)], regular(10, 0, 0, 1, 6) + regular(10, 0, 2, 1, 6)),
            tool("rectangle", "curve.rectangle", [down(10, 10, 0), down(14, 13, 0)], [(10, 10, 0), (14, 10, 0), (14, 13, 0), (10, 13, 0)]),
            tool("polygon", "curve.polygon", [down(10, 10, 0), down(12, 10, 0)], regular(10, 10, 0, 2, 6)),
            tool("ellipse", "curve.ellipse", [down(10, 10, 0), down(13, 10, 0), typed("radius", 1)], [(10 + 3 * math.cos(TAU * i / 2880), 10 + math.sin(TAU * i / 2880), 0) for i in range(2880)]),
            tool("slot", "curve.slot", [down(10, 10, 0), down(14, 10, 0), typed("radius", 1)], rim(10, 10, 0, 1) + rim(14, 10, 0, 1)),
        ],
    }


def parameters():
    """One parameter of a created object changed: the tool case that built it (or a primitive), the edit and what it gives."""
    edit = lambda built, key, value, **expect: {"built": built, "key": key, "value": value, "expect": expect}
    return [
        edit("cone", "radius", 2, volume=4 * PI),
        edit("truncated cone", "topRadius", 1.5, volume=PI * (4 + 3 + 2.25)),
        edit("torus", "tubeRadius", 0.5, volume=1.5 * PI**2),
        edit("tube", "innerRadius", 1.5, volume=PI * (4 - 2.25) * 3),
        edit("tube", "innerRadius", 3, refused="bore-too-wide"),
        edit("square pyramid", "height", 6, volume=16),
        edit("hexagonal prism", "sides", 4, volume=4),
        edit("hexagonal prism", "sides", 2.5, refused="side-count"),
        edit("box", "width", 6, extent=[6, 3, 2]),
        edit("box", "depth", 0, refused="zero-size"),
        edit("cylinder", "radius", 2, extent=[4, 4, 3]),
        edit("cylinder", "height", -1, refused="zero-height"),
        edit("sphere", "radius", 3, extent=[6, 6, 6]),
    ]


def fixture():
    return {"scene": {"objects": [BOX, PLANE], "wires": [{"id": name, "points": points} for name, points in WIRES.items()], "splines": [{"id": "arch", "degree": 3, "knots": [0, 0, 0, 0, 1, 1, 1, 1], "controls": BEZIER}], "arcs": [{"id": "meridian", "center": [0, 0, 0], "normal": [0, -1, 0], "from": [0, 0, -20], "sweep": PI}], "chains": [NOTCHED_ARC]}, "cases": cases(), "far": far(), "tilted": tilted(), "parameters": parameters(), "exact": exact()}


def rounded(value):
    if isinstance(value, float):
        return round(value, 9)
    if isinstance(value, list):
        return [rounded(item) for item in value]
    if isinstance(value, dict):
        return {key: rounded(item) for key, item in value.items()}
    return value


if __name__ == "__main__":
    text = json.dumps(rounded(fixture()), ensure_ascii=False, indent=1) + "\n"
    if "--write" in sys.argv:
        FIXTURE.write_text(text, encoding="utf8")
    elif FIXTURE.read_text(encoding="utf8") != text:
        sys.exit("the fixture differs from the oracle: run with --write")
    print(f"{len(cases())} cases agree with {FIXTURE.name}")
