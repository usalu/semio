"""🕹️ Independent simulator and checker of one CAD `spatial.interaction` asset (standard library only, `python3 -I`).

Simulate: simulate-interaction.py <interaction.json> [--scene scene.json] [--script events.json]
Check:    simulate-interaction.py --check <file or folder> [<file or folder> …]

events.json: a list of {"event": name, "payload": …}, [name, payload], {"event": "key", "key": "c"} or {"event": "type", "value": 2.5}.
A pointer event is pointer.move, pointer.down, press or release: ["press", [x,y,z]] or {"event": "release", "point": [x,y,z], "unitsPerPixel": 0.01, "shift": true, "ctrl": …, "alt": …, "meta": …}.
There is no exact kernel here: the live `result` of a commit is never computed. A script or figure row provides it with
{"event": "result", "value": {…}}; until then it is {"status": "computing", "progress": 0}.
A selection target is an object id, a component id (`<object>.edge.<n>`) or {"object", "kind": "edge"|"face"|"object", "at": point on it}.
scene.json:  {"grid": 0.1, "objects": [{"id", "typology", "origin": [x,y,z], "extent": [x,y,z], "yaw": 0} | {"id", "typology", "points": [[x,y,z], …]} | {"id", "typology", "pieces": [...]}]}
pieces:      {"kind": "line", "from", "to"} | {"kind": "arc", "center", "normal", "from", "sweep"} | {"kind": "spline", "degree", "knots", "controls", "weights"}
--check also validates each file against the interaction schema (node, ajv) and runs the figure table (interaction-spec fixtures 🔢️figures) for every checked asset.
@see interaction-richness-contract.md
"""
import copy
import functools
import importlib.util
import json
import math
import pathlib
import re
import subprocess
import sys
import zlib

QUANTITIES = {"length": (2, " m"), "angle": (1, "°"), "area": (2, " m²"), "volume": (2, " m³"), "count": (0, ""), "slope": (1, " %"), "ratio": (2, ""), "energy": (0, " kWh"), "plain": (2, "")}
TONES = ("neutral", "good", "warning", "error")
SNAP_KINDS = ("endpoint", "midpoint", "edge", "center", "grid", "none")
EPS = 1e-9
GAUSS = ((0.1834346424956498, 0.362683783378362), (0.525532409916329, 0.3137066458778873), (0.7966664774136267, 0.2223810344533745), (0.9602898564975363, 0.1012285362903763))
MERGE = 1e-6
FLATNESS = 1e-4
MODIFIERS = ("shift", "ctrl", "alt", "meta")
EVENT_FIELDS = ("point", "position", "value", "targets", "revision", "unitsPerPixel") + MODIFIERS
POINTER_EVENTS = ("pointer.move", "pointer.down", "press", "release")
RELEASES = ("click",)
POINTER_PRESS = "pointerPress"
DRAG_PIXELS, PLAIN_PIXEL, SNAP_PIXELS, SNAP_LIMIT = 5.0, 0.01, 12.0, 8.0
SMALLEST_SIZE = 1e-6
CYLINDERS = ("building.building.column", "structure.structure.reinforcedconcretecolumn", "aec.building.column", "spatial.shape.solid.cylinder")
SPHERES = ("spatial.shape.solid.sphere", "spatial.shape.entity.anchor")
LANGS = ("en", "de")
TERMS = ("native", "reuse")
PLACEHOLDER = re.compile(r"\{([A-Za-z_][A-Za-z0-9_]*)\}")


#region 🔖️Values
def is_num(v):
    return isinstance(v, (int, float)) and not isinstance(v, bool) and math.isfinite(v)


def num(v):
    return float(v) if is_num(v) else None


def finite(v):
    if isinstance(v, float) and not math.isfinite(v):
        return None
    if isinstance(v, list) and any(isinstance(x, float) and not math.isfinite(x) for x in v):
        return None
    return v


def vec(v):
    return [float(x) for x in v] if isinstance(v, list) and len(v) == 3 and all(is_num(x) for x in v) else None


def point_list(v, least):
    if not isinstance(v, list) or len(v) < least:
        return None
    out = [vec(p) for p in v]
    return None if any(p is None for p in out) else out


def truthy(v):
    if v is None:
        return False
    if isinstance(v, bool):
        return v
    if isinstance(v, (int, float)):
        return v != 0
    return len(v) > 0


def equal(a, b):
    if isinstance(a, bool) or isinstance(b, bool):
        return isinstance(a, bool) and isinstance(b, bool) and a == b
    if isinstance(a, (int, float)) and isinstance(b, (int, float)):
        return a == b
    if type(a) is not type(b):
        return False
    if isinstance(a, list):
        return len(a) == len(b) and all(equal(x, y) for x, y in zip(a, b))
    if isinstance(a, dict):
        return a.keys() == b.keys() and all(equal(a[k], b[k]) for k in a)
    return a == b


def add(a, b):
    return [x + y for x, y in zip(a, b)]


def sub(a, b):
    return [x - y for x, y in zip(a, b)]


def scale(a, s):
    return [x * s for x in a]


def dot(a, b):
    return sum(x * y for x, y in zip(a, b))


def cross(a, b):
    return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]


def norm(a):
    return math.sqrt(dot(a, a))


def unit(a):
    length = norm(a)
    return None if length <= EPS else scale(a, 1.0 / length)


def rotate_z(v, angle):
    c, s = math.cos(angle), math.sin(angle)
    return [v[0] * c - v[1] * s, v[0] * s + v[1] * c, v[2]]


def parameter_on_segment(p, a, b):
    d = sub(b, a)
    squared = dot(d, d)
    return None if squared <= EPS * EPS else min(1.0, max(0.0, dot(sub(p, a), d) / squared))


def project_on_segment(p, a, b):
    t = parameter_on_segment(p, a, b)
    return None if t is None else add(a, scale(sub(b, a), t))


def round_half_away(v):
    return math.copysign(math.floor(abs(v) + 0.5), v)


def shoelace(points):
    return 0.5 * sum(points[i][0] * points[(i + 1) % len(points)][1] - points[(i + 1) % len(points)][0] * points[i][1] for i in range(len(points)))


def area_vector(points):
    total = [0.0, 0.0, 0.0]
    for i in range(1, len(points) - 1):
        total = add(total, cross(sub(points[i], points[0]), sub(points[i + 1], points[0])))
    return total


def crosses(a, b, c, d):
    side = lambda p, q, r: (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0])
    return side(a, b, c) * side(a, b, d) < -EPS * EPS and side(c, d, a) * side(c, d, b) < -EPS * EPS


def polygon_defect(points):
    ring = [p for i, p in enumerate(points) if norm(sub(p, points[i - 1])) > MERGE]
    if len(ring) < 3:
        return ""
    normal = area_vector(ring)
    if norm(normal) <= EPS:
        arm = max((sub(p, ring[0]) for p in ring), key=norm)
        normal = max((cross(arm, sub(p, ring[0])) for p in ring), key=norm)
    if norm(normal) <= EPS:
        return ""
    normal = unit(normal)
    centre = [sum(p[i] for p in ring) / len(ring) for i in range(3)]
    if any(abs(dot(sub(p, centre), normal)) > FLATNESS for p in ring):
        return "nonPlanar"
    drop = max(range(3), key=lambda i: abs(normal[i]))
    flat = [[p[i] for i in range(3) if i != drop] for p in ring]
    n = len(flat)
    for i in range(n):
        for j in range(i + 2, n - (i == 0)):
            if crosses(flat[i], flat[(i + 1) % n], flat[j], flat[(j + 1) % n]):
                return "selfIntersecting"
    return ""


def polygon_area(points):
    return None if polygon_defect(points) else norm(area_vector(points)) / 2


def polygon_perimeter(points):
    return sum(norm(sub(points[(i + 1) % len(points)], points[i])) for i in range(len(points)))


def polygon_centroid(points):
    signed = shoelace(points)
    if abs(signed) <= EPS:
        return None
    cx = cy = 0.0
    for i, a in enumerate(points):
        b = points[(i + 1) % len(points)]
        w = a[0] * b[1] - b[0] * a[1]
        cx += (a[0] + b[0]) * w
        cy += (a[1] + b[1]) * w
    return [cx / (6 * signed), cy / (6 * signed), sum(p[2] for p in points) / len(points)]


def index_of(v):
    return int(v) if is_num(v) and v >= 0 and v == int(v) else None


def part_corners(part):
    origin, extent, yaw, rise = part["origin"], part["extent"], part.get("yaw", 0.0), part.get("rise", 0.0)
    start, end = part.get("mitre") or (0.0, 0.0)
    if part.get("shape") == "cylinder":
        half = extent[0] / 2
        centre = add(origin, rotate_z([half, extent[1] / 2, 0.0], yaw))
        return [add(centre, [x, y, w]) for w in (0.0, extent[2]) for x, y in ((-half, -half), (half, -half), (half, half), (-half, half))]
    out = []
    for w in (0.0, extent[2]):
        for u, v in ((0.0, 0.0), (extent[0], 0.0), (extent[0] + end, extent[1]), (start, extent[1])):
            out.append(add(origin, add(rotate_z([u, v, 0.0], yaw), [0.0, 0.0, w + rise * v / extent[1]])))
    return out


def part_volume(part):
    start, end = part.get("mitre") or (0.0, 0.0)
    return (part["extent"][0] + (end - start) / 2) * part["extent"][1] * part["extent"][2] * (math.pi / 4 if part.get("shape") == "cylinder" else 1.0)


def scene_box(obj):
    """The part form of a box object of the scene."""
    return {"origin": [float(v) for v in obj["origin"]], "extent": [float(v) for v in obj["extent"]], "yaw": float(obj.get("yaw", 0.0)), "rise": float(obj.get("rise", 0.0)), "mitre": [float(v) for v in obj.get("mitre") or (0, 0)], **({"shape": obj["shape"]} if obj.get("shape") else {})}


def overlaps(recorded, start, end, sill, head):
    """Whether the rectangle overlaps a recorded opening by more than 1e-6 in both directions; touching is not."""
    met = False
    for row in recorded:
        sides = [num(row.get(key)) if isinstance(row, dict) else None for key in ("from", "to", "sill", "head")]
        if None in sides:
            return None
        met |= min(end, sides[1]) - max(start, sides[0]) > SMALLEST_SIZE and min(head, sides[3]) - max(sill, sides[2]) > SMALLEST_SIZE
    return met


def free_intervals(openings, length, width, sill, head):
    """The ascending intervals of run starts at which a run of width fits beside the openings it shares a height with."""
    blocks = []
    for row in openings:
        sides = [num(row.get(key)) if isinstance(row, dict) else None for key in ("from", "to", "sill", "head")]
        if None in sides:
            return None
        if min(head, sides[3]) - max(sill, sides[2]) > SMALLEST_SIZE and sides[1] - (sides[0] - width) > SMALLEST_SIZE:
            blocks.append((sides[0] - width, sides[1]))
    top = length - width
    if top < -SMALLEST_SIZE:
        return []
    top, cursor, free = max(top, 0.0), 0.0, []
    for start, end in sorted(blocks) + [(math.inf, math.inf)]:
        if start >= cursor - SMALLEST_SIZE and cursor <= top + SMALLEST_SIZE:
            low = min(cursor, top)
            free.append([low, max(low, min(start, top))])
        cursor = max(cursor, end)
    return free


def nearest_interval(intervals, value):
    """The interval closest to value; equally near (within 1e-9) takes the lower one."""
    if not all(isinstance(i, list) and len(i) == 2 and all(is_num(x) for x in i) for i in intervals):
        return None
    away = [max(low - value, value - high, 0.0) for low, high in intervals]
    return min((i for i, d in zip(intervals, away) if d <= min(away) + 1e-9), default=None, key=lambda i: i[0])


def recorded_in_metres(host_object, length, height):
    """The openings a host element records in fractions of its length and height, as scene.host returns them."""
    return [{"from": o["from"] * length, "to": o["to"] * length, "sill": o["sill"] * height, "head": o["head"] * height} for o in host_object.get("openings", [])]


def overlaps_recorded(host_object, openings):
    """Whether a new opening box overlaps one its host records or an earlier one of the same request, which the app refuses."""
    start, end, _, height, _ = axis_of(host_object)
    length = math.hypot(end[0] - start[0], end[1] - start[1])
    if not (length > SMALLEST_SIZE and height > SMALLEST_SIZE):
        return False
    recorded = recorded_in_metres(host_object, length, height)
    for opening in openings:
        corners = part_corners(opening)
        along = [((c[0] - start[0]) * (end[0] - start[0]) + (c[1] - start[1]) * (end[1] - start[1])) / length for c in corners]
        rise = [c[2] - start[2] for c in corners]
        clamp = lambda value, top: min(max(value, 0.0), top)
        new = {"from": clamp(min(along), length), "to": clamp(max(along), length), "sill": clamp(min(rise), height), "head": clamp(max(rise), height)}
        if overlaps(recorded, new["from"], new["to"], new["sill"], new["head"]):
            return True
        recorded.append(new)
    return False


def raised(parts, height):
    """Parts with their third extents replaced by the common height; None when the height is unusable."""
    value = num(height)
    if parts is None or value is None or value <= SMALLEST_SIZE:
        return None
    return [{**part, "extent": [part["extent"][0], part["extent"][1], value]} for part in parts]


def mitred_ends(part):
    """The local x ranges of the oblique end faces of a part."""
    width = part["extent"][0]
    return [(min(at, at + shift), max(at, at + shift)) for at, shift in zip((0.0, width), part.get("mitre") or (0.0, 0.0)) if abs(shift) > SMALLEST_SIZE]


def opening_reaches_mitre(host_object, openings):
    """Whether an opening's local x range overlaps a mitred end of its host, which the app refuses."""
    host_part = scene_box(host_object)
    local = lambda corner: rotate_z(sub(corner, host_part["origin"]), -host_part["yaw"])[0]
    for opening in openings:
        xs = [local(corner) for corner in part_corners(opening)]
        if any(min(xs) < far - SMALLEST_SIZE and max(xs) > near + SMALLEST_SIZE for near, far in mitred_ends(host_part)):
            return True
    return False
#endregion 🔖️Values


#region 🔖️Functions
def spline_value(knots, controls, degree, u):
    """De Boor's triangle: the point of the B-spline at u; the upper end belongs to the last span."""
    span = next((i for i in range(len(controls) - 1, degree - 1, -1) if knots[i] <= u), degree)
    row = [list(controls[span - degree + j]) for j in range(degree + 1)]
    for level in range(1, degree + 1):
        for j in range(degree, level - 1, -1):
            i = span - degree + j
            share = (u - knots[i]) / (knots[i + degree - level + 1] - knots[i])
            row[j] = [(1 - share) * a + share * b for a, b in zip(row[j - 1], row[j])]
    return row[degree]


def spline_basis(knots, degree, count, u):
    """The values at u of the count basis functions: each is the spline over a unit control vector."""
    return [spline_value(knots, [[1.0 if i == j else 0.0] for i in range(count)], degree, u)[0] for j in range(count)]


def open_knots(count, degree):
    inner = count - degree - 1
    return [0.0] * (degree + 1) + [i / (inner + 1) for i in range(1, inner + 1)] + [1.0] * (degree + 1)


def periodic_knots(count, degree):
    return [float(i - degree) for i in range(count + 2 * degree + 1)]


def solved(matrix, values):
    """Gaussian elimination with partial pivoting for several right-hand columns at once."""
    n = len(matrix)
    rows = [list(row) + list(value) for row, value in zip(matrix, values)]
    for col in range(n):
        pivot = max(range(col, n), key=lambda i: abs(rows[i][col]))
        if abs(rows[pivot][col]) < 1e-12:
            return None
        rows[col], rows[pivot] = rows[pivot], rows[col]
        for i in range(n):
            if i != col and rows[i][col]:
                factor = rows[i][col] / rows[col][col]
                rows[i] = [a - factor * b for a, b in zip(rows[i], rows[col])]
    return [[x / row[i] for x in row[n:]] for i, row in enumerate(rows)]


def sample_count(count):
    return int(count) if count == int(count) and 2 <= count <= 256 else None


def sampled_spline(knots, controls, degree, count):
    low, high = knots[degree], knots[len(controls)]
    return [spline_value(knots, controls, degree, low + (high - low) * i / (count - 1)) for i in range(count)]


def bspline_points(points, degree, closed, count):
    """The curve `curve.controlPoint` builds, at count parameters spread evenly over its domain."""
    count = sample_count(count)
    if count is None or degree != int(degree) or not 1 <= degree <= 5 or len(points) < max(int(degree) + 1, 3 if closed else 2):
        return None
    degree = int(degree)
    controls = points + points[:degree] if closed else points
    knots = periodic_knots(len(points), degree) if closed else open_knots(len(points), degree)
    return sampled_spline(knots, controls, degree, count)


def interpolated_points(points, closed, count):
    """The curve `curve.interpolate` builds (centripetal, degree min(n - 1, 3)), at count evenly spread parameters."""
    count, n = sample_count(count), len(points)
    if count is None or n < (3 if closed else 2):
        return None
    chords = [math.dist(points[i], points[(i + 1) % n]) for i in range(n if closed else n - 1)]
    if min(chords) <= 1e-9:
        return None
    steps = [math.sqrt(c) for c in chords]
    stretch = (n if closed else 1) / math.fsum(steps)
    params = [math.fsum(steps[:i]) * stretch for i in range(n)]
    degree = min(n - 1, 3)
    if closed:
        knots = periodic_knots(n, degree)
        matrix = []
        for u in params:
            wrapped = spline_basis(knots, degree, n + degree, u)
            matrix.append([math.fsum(wrapped[i] for i in range(j, n + degree, n)) for j in range(n)])
    else:
        knots = [0.0] * (degree + 1) + [math.fsum(params[j:j + degree]) / degree for j in range(1, n - degree)] + [1.0] * (degree + 1)
        matrix = [spline_basis(knots, degree, n, u) for u in params]
    controls = solved(matrix, points)
    if controls is None:
        return None
    return sampled_spline(knots, controls + controls[:degree] if closed else controls, degree, count)


def switch(v):
    return v if isinstance(v, bool) else None


def positions(v):
    out = [vec(p) for p in v] if isinstance(v, list) else [None]
    return None if any(p is None for p in out) else out


def typed(function, *kinds):
    def run(args):
        values = [kind(a) for kind, a in zip(kinds, args)]
        return None if any(v is None for v in values) else function(*values)

    return (len(kinds), len(kinds), run)


def variadic(function):
    def run(args):
        values = [num(a) for a in args]
        return None if any(v is None for v in values) else function(values)

    return (1, None, run)


def listed(v):
    return v if isinstance(v, list) else None


def three(v):
    return point_list(v, 3)


FUNCTIONS = {
    "sqrt": typed(lambda v: math.sqrt(v) if v >= 0 else None, num),
    "sin": typed(math.sin, num),
    "cos": typed(math.cos, num),
    "tan": typed(math.tan, num),
    "atan2": typed(math.atan2, num, num),
    "round": typed(round_half_away, num),
    "floor": typed(lambda v: float(math.floor(v)), num),
    "ceil": typed(lambda v: float(math.ceil(v)), num),
    "sign": typed(lambda v: 0.0 if v == 0 else math.copysign(1.0, v), num),
    "min": variadic(min),
    "max": variadic(max),
    "clamp": typed(lambda v, low, high: None if low > high else min(high, max(low, v)), num, num, num),
    "radians": typed(math.radians, num),
    "degrees": typed(math.degrees, num),
    "snapTo": typed(lambda v, step: None if step <= 0 else round_half_away(v / step) * step, num, num),
    "add": typed(add, vec, vec),
    "sub": typed(sub, vec, vec),
    "scale": typed(scale, vec, num),
    "dot": typed(dot, vec, vec),
    "cross": typed(cross, vec, vec),
    "length": typed(norm, vec),
    "normalize": typed(unit, vec),
    "distance": typed(lambda a, b: norm(sub(a, b)), vec, vec),
    "midpoint": typed(lambda a, b: scale(add(a, b), 0.5), vec, vec),
    "lerp": typed(lambda a, b, t: add(a, scale(sub(b, a), t)), vec, vec, num),
    "component": typed(lambda v, i: v[i] if i < 3 else None, vec, index_of),
    "rotateZ": typed(rotate_z, vec, num),
    "perpendicular2d": typed(lambda v: [-v[1], v[0], 0.0], vec),
    "projectOnSegment": typed(project_on_segment, vec, vec, vec),
    "parameterOnSegment": typed(parameter_on_segment, vec, vec, vec),
    "angle2d": typed(lambda a, b: None if math.hypot(b[0] - a[0], b[1] - a[1]) <= EPS else math.atan2(b[1] - a[1], b[0] - a[0]), vec, vec),
    "sum": typed(lambda values: math.fsum(values) if all(is_num(v) for v in values) else None, listed),
    "flatten": typed(lambda values: [x for v in values for x in (v if isinstance(v, list) else [v])], listed),
    "field": (2, 2, lambda args: args[0].get(args[1]) if isinstance(args[0], dict) and isinstance(args[1], str) else None),
    "count": typed(len, listed),
    "item": typed(lambda values, i: values[i] if i < len(values) else None, listed, index_of),
    "last": typed(lambda values: values[-1] if values else None, listed),
    "polygonArea": typed(polygon_area, three),
    "polygonDefect": typed(polygon_defect, three),
    "polygonPerimeter": typed(polygon_perimeter, three),
    "polygonCentroid": typed(polygon_centroid, three),
    "freeIntervals": typed(free_intervals, listed, num, num, num, num),
    "nearestInterval": typed(nearest_interval, listed, num),
    "bsplinePoints": typed(bspline_points, positions, num, switch, num),
    "interpolatedPoints": typed(interpolated_points, positions, switch, num),
    "overlaps": typed(overlaps, listed, num, num, num, num),
}

EXPR_FIELDS = {
    "path": (("root",), ("segments",)),
    "const": (("value",), ()),
    "var": (("name",), ()),
    "let": (("bindings", "in"), ()),
    "exists": (("target",), ()),
    "notEmpty": (("target",), ()),
    "all": (("args",), ()),
    "any": (("args",), ()),
    "not": (("arg",), ()),
    "abs": (("arg",), ()),
    "distance": (("a", "b"), ()),
    "kernel.call": (("function",), ("args",)),
    "binop": (("operation", "left", "right"), ()),
    "fold": (("operation", "args"), ()),
    "vector": (("x", "y", "z"), ()),
    "if": (("condition", "then", "else"), ()),
    "list": (("items",), ()),
    "object": (("fields",), ()),
    "sequence": (("count", "index", "item"), ()),
    "call": (("function", "args"), ()),
    "definition": (("name",), ()),
}
BINOPS = ("==", "!=", ">", "<", ">=", "<=", "+", "-", "*", "/")
#endregion 🔖️Functions


#region 🔖️Evaluator
def walk_path(root, segments):
    current = root
    for segment in segments:
        if segment["kind"] == "field" and isinstance(current, dict) and segment["name"] in current:
            current = current[segment["name"]]
        elif segment["kind"] == "index" and isinstance(current, list) and segment["index"] < len(current):
            current = current[segment["index"]]
        else:
            return False, None
    return True, current


def lookup(target, context, event, result=None):
    root = {"context": context, "event": event, "params": None, "result": result}[target["root"]]
    if root is None:
        return False, None
    return walk_path(root, target.get("segments", []))


class Pass:
    def __init__(self, spec=None):
        self.table = {d["name"]: d["value"] for d in (spec or {}).get("definitions", [])}
        self.cache, self.nodes, self.result = {}, 0, None


def references(node):
    if isinstance(node, list):
        for child in node:
            yield from references(child)
    elif isinstance(node, dict):
        if node.get("kind") == "definition":
            yield node.get("name")
        elif node.get("kind") != "const":
            for child in node.values():
                yield from references(child)


def definition_errors(spec):
    rows = spec.get("definitions", [])
    names = [d.get("name") for d in rows]
    out, earlier = [], set()
    for i, row in enumerate(rows):
        at = f"definitions[{i}] ({row.get('name')})"
        if row.get("name") in earlier:
            out.append((at, f"duplicate definition {row.get('name')!r}"))
        for name in references(row.get("value")):
            if name not in earlier:
                out.append((at, f"definition {name!r} is {'used before it is listed' if name in names else 'unknown'}"))
        earlier.add(row.get("name"))
    for key, value in spec.items():
        if key != "definitions":
            out += [(key, f"unknown definition {name!r}") for name in sorted(set(references(value)) - earlier, key=str)]
    return out


def evaluate(expr, context, event=None, variables=None, run=None):
    variables = variables or {}
    run = run or Pass()
    run.nodes += 1

    def ev(e, v=variables):
        return evaluate(e, context, event, v, run)

    kind = expr["kind"]
    if kind == "definition":
        name = expr["name"]
        if name not in run.cache:
            run.cache[name] = evaluate(run.table[name], context, event, {}, run)
        return run.cache[name]
    if kind == "path":
        return lookup(expr, context, event, run.result)[1]
    if kind == "const":
        return expr["value"]
    if kind == "var":
        return variables.get(expr["name"])
    if kind == "let":
        scope = dict(variables)
        for binding in expr["bindings"]:
            scope[binding["name"]] = ev(binding["value"], scope)
        return ev(expr["in"], scope)
    if kind == "exists":
        return lookup(expr["target"], context, event, run.result)[1] is not None
    if kind == "notEmpty":
        found, value = lookup(expr["target"], context, event, run.result)
        return found and value is not None and (not isinstance(value, (str, list, dict)) or len(value) > 0)
    if kind == "all":
        return all(truthy(ev(a)) for a in expr["args"])
    if kind == "any":
        return any(truthy(ev(a)) for a in expr["args"])
    if kind == "not":
        return not truthy(ev(expr["arg"]))
    if kind == "abs":
        v = num(ev(expr["arg"]))
        return None if v is None else abs(v)
    if kind == "distance":
        a, b = vec(ev(expr["a"])), vec(ev(expr["b"]))
        return None if a is None or b is None else norm(sub(a, b))
    if kind == "kernel.call":
        return None
    if kind == "binop":
        op, a, b = expr["operation"], ev(expr["left"]), ev(expr["right"])
        if op == "==":
            return equal(a, b)
        if op == "!=":
            return not equal(a, b)
        a, b = num(a), num(b)
        if a is None or b is None:
            return False if op in (">", "<", ">=", "<=") else None
        if op in (">", "<", ">=", "<="):
            return {">": a > b, "<": a < b, ">=": a >= b, "<=": a <= b}[op]
        if op == "/":
            return None if b == 0 else finite(a / b)
        return finite({"+": a + b, "-": a - b, "*": a * b}[op])
    if kind == "fold":
        values = [num(ev(a)) for a in expr["args"]]
        if not values or any(v is None for v in values):
            return None
        return {"min": min, "max": max}[expr["operation"]](values)
    if kind == "vector":
        values = [num(ev(expr[axis])) for axis in ("x", "y", "z")]
        return None if any(v is None for v in values) else values
    if kind == "if":
        return ev(expr["then"] if truthy(ev(expr["condition"])) else expr["else"])
    if kind == "list":
        return [ev(e) for e in expr["items"]]
    if kind == "object":
        return {name: ev(e) for name, e in expr["fields"].items()}
    if kind == "sequence":
        count = num(ev(expr["count"]))
        if count is None:
            return None
        return [ev(expr["item"], {**variables, expr["index"]: i}) for i in range(max(0, min(256, math.floor(count))))]
    if kind == "call":
        low, high, function = FUNCTIONS[expr["function"]]
        args = [ev(a) for a in expr["args"]]
        if len(args) < low or (high is not None and len(args) > high):
            return None
        try:
            return finite(function(args))
        except (OverflowError, ValueError):
            return None
    raise KeyError(f"unknown expression kind {kind!r}")
#endregion 🔖️Evaluator


#region 🔖️Scene
def box_corners(origin, extent, yaw):
    return [add(origin, rotate_z([x, y, 0.0], yaw)) for x, y in ((0, 0), (extent[0], 0), (extent[0], extent[1]), (0, extent[1]))]


def axis_of(obj):
    origin, extent, yaw = [float(v) for v in obj["origin"]], [float(v) for v in obj["extent"]], float(obj.get("yaw", 0.0))
    if obj.get("shape") == "cylinder":
        centre = add(origin, rotate_z([extent[0] / 2, extent[1] / 2, 0], yaw))
        return centre, centre, extent[0], extent[2], yaw
    mitre = [float(v) for v in obj.get("mitre") or (0, 0)]
    if any(mitre):
        start = add(origin, rotate_z([mitre[0] / 2, extent[1] / 2, 0], yaw))
        return start, add(origin, rotate_z([extent[0] + mitre[1] / 2, extent[1] / 2, 0], yaw)), extent[1], extent[2], yaw
    if extent[1] > extent[0]:
        start = add(origin, rotate_z([extent[0] / 2, 0, 0], yaw))
        return start, add(origin, rotate_z([extent[0] / 2, extent[1], 0], yaw)), extent[0], extent[2], yaw + math.pi / 2
    start = add(origin, rotate_z([0, extent[1] / 2, 0], yaw))
    return start, add(origin, rotate_z([extent[0], extent[1] / 2, 0], yaw)), extent[1], extent[2], yaw


def snap_candidates(obj):
    if "solid" in obj:
        model = solid_model(obj)
        segments = [(model.V[a], model.V[b]) for a, b in model.E]
        return list(model.V), [scale(add(a, b), 0.5) for a, b in segments], [], segments
    if "points" in obj:
        points = [[float(v) for v in p] for p in obj["points"]]
        segments = list(zip(points, points[1:]))
        return points, [scale(add(a, b), 0.5) for a, b in segments], [], segments
    if obj.get("shape") == "cylinder":
        corners = part_corners(scene_box(obj))
        centres = [scale(add(corners[0], corners[2]), 0.5), scale(add(corners[4], corners[6]), 0.5)]
        return [], [], centres, []
    corners = box_corners([float(v) for v in obj["origin"]], [float(v) for v in obj["extent"]], float(obj.get("yaw", 0.0)))
    edges = [(corners[i], corners[(i + 1) % 4]) for i in range(4)]
    start, end = axis_of(obj)[:2]
    return corners + [start, end], [scale(add(a, b), 0.5) for a, b in edges], [scale(add(corners[0], corners[2]), 0.5)], edges + [(start, end)]


def snap(scene, point, tolerance):
    point, tolerance = vec(point), num(tolerance)
    if point is None or tolerance is None or tolerance < 0:
        return None
    found = {"endpoint": [], "midpoint": [], "center": [], "edge": []}
    for order, obj in enumerate(scene.get("objects", [])):
        ends, mids, centers, segments = snap_candidates(obj)
        nearest = [project_on_segment(point, a, b) for a, b in segments]
        for kind, candidates in (("endpoint", ends), ("midpoint", mids), ("center", centers), ("edge", [p for p in nearest if p is not None])):
            for candidate in candidates:
                d = norm(sub(candidate, point))
                if d <= tolerance + EPS:
                    found[kind].append((d, order, candidate, obj["id"]))
    for kind in ("endpoint", "midpoint", "center", "edge"):
        if found[kind]:
            best = min(found[kind], key=lambda row: (round(row[0], 9), row[1]))
            return {"point": best[2], "kind": kind, "id": best[3]}
    grid = num(scene.get("grid"))
    if grid is not None and grid > 0:
        on_grid = [round_half_away(point[0] / grid) * grid, round_half_away(point[1] / grid) * grid, point[2]]
        if norm(sub(on_grid, point)) <= tolerance + EPS:
            return {"point": on_grid, "kind": "grid", "id": None}
    return {"point": point, "kind": "none", "id": None}


def footprint_gap(point, start, end, thickness):
    length = math.hypot(end[0] - start[0], end[1] - start[1])
    cos, sin = (end[0] - start[0]) / length, (end[1] - start[1]) / length
    x, y = point[0] - start[0], point[1] - start[1]
    along = x * cos + y * sin
    return math.hypot(max(0.0, -along, along - length), max(0.0, abs(y * cos - x * sin) - thickness / 2))


def host(scene, point, typologies, tolerance, footprint=False, below=None, above=None):
    point, tolerance = vec(point), num(tolerance)
    if point is None or tolerance is None:
        return None
    best = None
    for obj in scene.get("objects", []):
        if obj.get("typology") not in typologies or "points" in obj:
            continue
        start, end, thickness, height, yaw = axis_of(obj)
        flat = [point[0], point[1], start[2]]
        round_part = obj.get("shape") == "cylinder"
        parameter = 0.0 if round_part else parameter_on_segment(flat, start, end)
        if parameter is None:
            continue
        on_axis = add(start, scale(sub(end, start), parameter))
        d = norm(sub(on_axis, flat)) if not footprint else max(0.0, norm(sub(start, flat)) - thickness / 2) if round_part else footprint_gap(flat, start, end, thickness)
        if above is not None and start[2] < above - EPS:
            continue
        over = below is not None and start[2] > below + EPS
        level = start[2] if above is not None or over else 0 if below is None else -start[2]
        key = (over, round(level / EPS), round(d / EPS))
        if d <= tolerance + EPS and (best is None or key < best[0]):
            best = (key, {"id": obj["id"], "typology": obj["typology"], "start": start, "end": end, "thickness": thickness, "height": height, "base": start[2], "parameter": parameter, "point": on_axis, "yaw": yaw, "openings": recorded_in_metres(obj, math.hypot(end[0] - start[0], end[1] - start[1]), height)})
    return None if best is None else best[1]
def close_points(a, b):
    return norm(sub(a, b)) <= MERGE


def pieces_of(obj):
    """The exact pieces of a curve object: its "pieces", else the straight runs between its "points"."""
    if "pieces" in obj:
        return obj["pieces"]
    points = [[float(v) for v in p] for p in obj.get("points", [])]
    return [{"kind": "line", "from": a, "to": b} for a, b in zip(points, points[1:]) if not close_points(a, b)]


def spline_at(piece, u):
    """Point and derivative of a rational B-spline by de Boor's algorithm in homogeneous coordinates."""
    degree, knots = piece["degree"], piece["knots"]
    controls = [[c[0] * w, c[1] * w, c[2] * w, w] for c, w in zip(piece["controls"], piece.get("weights") or [1.0] * len(piece["controls"]))]
    span = next((k for k in range(len(controls) - 1, degree - 1, -1) if knots[k] <= u and knots[k] < knots[k + 1]), degree)

    def boor(points, degree, knots, span):
        row = [points[span - degree + j] for j in range(degree + 1)]
        for r in range(1, degree + 1):
            for j in range(degree, r - 1, -1):
                i = span - degree + j
                width = knots[i + degree - r + 1] - knots[i]
                a = 0.0 if width == 0 else (u - knots[i]) / width
                row[j] = [(1 - a) * x + a * y for x, y in zip(row[j - 1], row[j])]
        return row[degree]

    value = boor(controls, degree, knots, span)
    slopes = []
    for i in range(len(controls) - 1):
        width = knots[i + degree + 1] - knots[i + 1]
        slopes.append([0.0 if width == 0 else degree * (b - a) / width for a, b in zip(controls[i], controls[i + 1])])
    slope = boor(slopes, degree - 1, knots[1:-1], span - 1)
    point = [value[i] / value[3] for i in range(3)]
    return point, [(slope[i] - slope[3] * point[i]) / value[3] for i in range(3)]


def spans(piece):
    degree, knots = piece["degree"], piece["knots"]
    low, high = knots[degree], knots[len(knots) - degree - 1]
    return [(max(a, low), min(b, high)) for a, b in zip(knots, knots[1:]) if min(b, high) - max(a, low) > 1e-12]


def piece_point(piece, u):
    if piece["kind"] == "line":
        return add(piece["from"], scale(sub(piece["to"], piece["from"]), u))
    if piece["kind"] == "arc":
        axis, arm, angle = unit(piece["normal"]), sub(piece["from"], piece["center"]), piece["sweep"] * u
        turned = add(scale(arm, math.cos(angle)), scale(cross(axis, arm), math.sin(angle)))
        return add(piece["center"], add(turned, scale(axis, dot(axis, arm) * (1 - math.cos(angle)))))
    degree, knots = piece["degree"], piece["knots"]
    low, high = knots[degree], knots[len(knots) - degree - 1]
    return spline_at(piece, low + (high - low) * u)[0]


def quadrature(function, a, b):
    middle, half = (a + b) / 2, (b - a) / 2
    total = None
    for node, weight in GAUSS:
        for at in (middle - half * node, middle + half * node):
            value = scale(function(at), weight * half)
            total = value if total is None else add(total, value)
    return total


def piece_length(piece):
    if piece["kind"] == "line":
        return norm(sub(piece["to"], piece["from"]))
    if piece["kind"] == "arc":
        return norm(sub(piece["from"], piece["center"])) * piece["sweep"]
    speed = lambda u: [norm(spline_at(piece, u)[1]), 0.0, 0.0]

    def adaptive(a, b, whole, depth):
        middle = (a + b) / 2
        left, right = quadrature(speed, a, middle)[0], quadrature(speed, middle, b)[0]
        if depth >= 24 or abs(left + right - whole) <= 1e-11:
            return left + right
        return adaptive(a, middle, left, depth + 1) + adaptive(middle, b, right, depth + 1)

    return sum(adaptive(a, b, quadrature(speed, a, b)[0], 0) for a, b in spans(piece))


def samples(piece):
    if piece["kind"] == "line":
        return [list(piece["from"]), list(piece["to"])]
    steps = max(2, math.ceil(piece["sweep"] / math.tau * 64)) if piece["kind"] == "arc" else max(1, len(piece["knots"]) - 2 * piece["degree"] - 1) * 16
    return [piece_point(piece, step / steps) for step in range(steps + 1)]


def sampled(pieces):
    return [point for index, piece in enumerate(pieces) for point in samples(piece)[1 if index else 0:]]


def swept(piece, origin):
    arm = lambda point: sub(point, origin)
    if piece["kind"] == "line":
        return cross(arm(piece["from"]), sub(piece["to"], piece["from"]))
    if piece["kind"] == "arc":
        radius = norm(sub(piece["from"], piece["center"]))
        return add(cross(arm(piece["center"]), sub(piece_point(piece, 1), piece["from"])), scale(unit(piece["normal"]), radius * radius * piece["sweep"]))
    weights = piece.get("weights") or [1.0]
    slices = 1 if all(abs(a - b) <= 1e-12 for a, b in zip(weights, weights[1:])) else 4

    def moment(u):
        point, slope = spline_at(piece, u)
        return cross(arm(point), slope)

    total = [0.0, 0.0, 0.0]
    for a, b in spans(piece):
        width = (b - a) / slices
        for index in range(slices):
            total = add(total, quadrature(moment, a + width * index, a + width * (index + 1)))
    return total


def enclosed_plane(pieces):
    """Area and unit normal (right hand along the walking direction) of a closed planar curve, by Green's theorem over its exact pieces, as the brep engine computes it."""
    if not pieces:
        return None
    ends = [(piece_point(p, 0), piece_point(p, 1)) for p in pieces]
    if not close_points(ends[-1][1], ends[0][0]) or any(not close_points(a[1], b[0]) for a, b in zip(ends, ends[1:])):
        return None
    base = ends[0][0]
    doubled = [0.0, 0.0, 0.0]
    for piece in pieces:
        doubled = add(doubled, swept(piece, base))
    normal = unit(doubled)
    if normal is None:
        return None
    level = lambda point: abs(dot(sub(point, base), normal)) <= MERGE
    for piece in pieces:
        if piece["kind"] == "line":
            flat = level(piece["from"]) and level(piece["to"])
        elif piece["kind"] == "arc":
            flat = level(piece["center"]) and level(piece["from"]) and norm(cross(unit(piece["normal"]), normal)) <= MERGE
        else:
            flat = all(level(c) for c in piece["controls"])
        if not flat:
            return None
    area = norm(doubled) / 2
    return (area, normal) if area > MERGE * MERGE else None


def body_of(obj):
    """The body the app holds for a scene object: the one named by `body`, else the kernel primitive of its typology."""
    if obj.get("shape") == "cylinder":
        return "cylinder"
    return obj.get("body") or ("cylinder" if obj.get("typology") in CYLINDERS else "sphere" if obj.get("typology") in SPHERES else "box")


def cornered(obj):
    """The object with `origin` at its minimum corner: a cylinder's origin is the base of its axis, a sphere's its centre, a box's already that corner."""
    body = body_of(obj)
    if body == "box" or obj.get("cornered") or obj.get("shape") or "points" in obj or "pieces" in obj or "origin" not in obj:
        return obj
    extent = [float(v) for v in obj["extent"]]
    radius = max(extent[:2] if body == "cylinder" else extent) / 2
    low = rotate_z([-radius, -radius, 0.0 if body == "cylinder" else -radius], float(obj.get("yaw", 0.0)))
    return {**obj, "origin": add([float(v) for v in obj["origin"]], low), "extent": [2 * radius, 2 * radius, extent[2] if body == "cylinder" else 2 * radius], "body": body, "cornered": True}


def outlined(scene):
    """The scene with every curve given by exact pieces also carrying the points the app samples from them."""
    return {**scene, "objects": [{**o, "points": sampled(o["pieces"])} if "pieces" in o else cornered(o) for o in scene.get("objects", [])]}


def scene_curves(scene):
    """Whole curves by the id of each of their segments: consecutive entries of one `object` chain while each starts where the last ends."""
    out, open_chains = {}, {}
    for obj in scene.get("objects", []):
        points = [[float(v) for v in p] for p in obj.get("points", [])]
        if len(points) < 2:
            continue
        curve = open_chains.get(obj.get("object"))
        if curve is None or not close_points(curve["points"][-1], points[0]):
            curve = {"ids": [], "points": points[:1], "length": 0.0}
            if "object" in obj:
                open_chains[obj["object"]] = curve
        curve["ids"].append(obj["id"])
        curve["points"] += points[1:]
        curve["length"] += sum(piece_length(piece) for piece in pieces_of(obj))
        out[obj["id"]] = curve
    return out


def wires(scene, selection):
    if not isinstance(selection, list):
        return None
    of_segment, picked, curves = scene_curves(scene), [], {}
    for target in selection:
        curve = of_segment.get(target_id(target))
        if curve is not None and curve["ids"][0] not in curves:
            picked.append(target_id(target))
            curves[curve["ids"][0]] = {**curve, "picked": target_id(target)}
    members = {row["picked"]: row["ids"] for row in curves.values()}
    lengths = {row["picked"]: row["length"] for row in curves.values()}
    curves = {row["picked"]: row["points"] for row in curves.values()}
    ids = picked
    vertices, ends = [], {}
    for ident in ids:
        pair = []
        for point in (curves[ident][0], curves[ident][-1]):
            found = next((i for i, v in enumerate(vertices) if close_points(v, point)), None)
            if found is None:
                found = len(vertices)
                vertices.append(point)
            pair.append(found)
        ends[ident] = pair
    out, left = [], list(ids)
    while left:
        group, reached = [left[0]], set(ends[left[0]])
        while True:
            more = [i for i in left if i not in group and reached & set(ends[i])]
            if not more:
                break
            group += more
            reached |= {v for i in more for v in ends[i]}
        group.sort(key=ids.index)
        left = [i for i in left if i not in group]
        degree = {v: sum(ends[i].count(v) for i in group) for v in reached}
        row = {"id": group[0], "edges": [e for i in group for e in members[i]], "closed": all(d == 2 for d in degree.values()), "length": sum(lengths[i] for i in group), "start": None, "end": None}
        if all(d <= 2 for d in degree.values()):
            loose = [(i, v) for i in group for v in ends[i] if degree[v] == 1]
            at = loose[0][1] if loose else ends[group[0]][0]
            row["start"], walked, edges = vertices[at], [], []
            while len(walked) < len(group):
                step = next(i for i in group if i not in walked and at in ends[i])
                walked.append(step)
                edges += members[step] if ends[step][0] == at else members[step][::-1]
                at = ends[step][1] if ends[step][0] == at else ends[step][0]
            row["edges"], row["end"] = edges, vertices[at]
        out.append(row)
    return out


def solid_volume(body, extent):
    """The volume of a cylinder, a sphere, else a box body of this extent."""
    if body == "cylinder":
        return math.pi * (max(extent[0], extent[1]) / 2) ** 2 * extent[2]
    if body == "sphere":
        return math.pi / 6 * max(extent) ** 3
    return extent[0] * extent[1] * extent[2]


def selection_record(obj):
    if "solid" in obj:
        model = solid_model(obj)
        return {"id": obj["id"], "kind": "solid", "min": [min(p[i] for p in model.V) for i in range(3)], "max": [max(p[i] for p in model.V) for i in range(3)]}
    if "points" in obj or "pieces" in obj:
        pieces = pieces_of(obj)
        points = sampled(pieces) if pieces else [[float(v) for v in p] for p in obj["points"]]
        record = {"id": obj["id"], "kind": "vertex" if len(points) == 1 else "wire", "min": [min(p[i] for p in points) for i in range(3)], "max": [max(p[i] for p in points) for i in range(3)]}
        if len(points) == 1:
            record["point"] = points[0]
            return record
        record["length"] = sum(piece_length(p) for p in pieces)
        enclosed = enclosed_plane(pieces)
        if enclosed is not None:
            record["area"], record["normal"] = enclosed
        if len(points) == 2:
            record.update({"kind": "edge", "start": points[0], "end": points[1], "direction": unit(sub(points[1], points[0]))})
        return record
    extent = [float(v) for v in obj["extent"]]
    corners = part_corners(scene_box(obj))
    typology = obj.get("typology", "")
    surface = ".surface." in typology
    record = {"id": obj["id"], "kind": "face" if surface else "solid", "min": [min(p[i] for p in corners) for i in range(3)], "max": [max(p[i] for p in corners) for i in range(3)]}
    if typology == "spatial.shape.surface.plane":
        record["area"] = extent[0] * extent[1]
        record["normal"] = [0.0, 0.0, math.copysign(1.0, extent[0] * extent[1])]
    elif not surface and "meshUrl" not in obj:
        record["volume"] = part_volume(scene_box(obj)) if obj.get("mitre") else solid_volume(body_of(obj), extent)
    return record
#endregion 🔖️Scene


#region 🔖️EdgeBlends
BLEND_SHAPES = ("fillet", "chamfer")
COMPONENT = re.compile(r"(.+)\.(edge|face)\.(\d+)")
BLEND_REFUSALS = {
    "pick-solid-edges": ("pick edges of a solid, or a flat face without openings", "wähle Kanten eines Körpers oder eine ebene Fläche ohne Öffnungen"),
    "edges-one-solid": ("all edges must belong to one solid", "alle Kanten müssen zum selben Körper gehören"),
    "no-edges": ("pick at least one edge", "wähle mindestens eine Kante"),
    "edge-gone": ("a picked edge is no longer part of the solid", "eine gewählte Kante gehört nicht mehr zum Körper"),
    "radius-too-large": ("the size must be at most {subject}", "das Maß darf höchstens {subject} sein"),
    "edge-curved": ("only straight edges and full circles can be blended yet", "bisher lassen sich nur gerade Kanten und volle Kreise runden oder fasen"),
    "face-curved": ("only edges between flat faces, or of a cylinder standing square to one, can be blended yet", "bisher lassen sich nur Kanten zwischen ebenen Flächen oder an einem senkrecht stehenden Zylinder runden oder fasen"),
    "faces-flat": ("the two faces of this edge are level with each other", "die beiden Flächen dieser Kante liegen in einer Ebene"),
    "corner-mixed": ("a corner with inward and outward edges cannot be blended yet", "eine Ecke mit inneren und äußeren Kanten lässt sich noch nicht runden oder fasen"),
    "corner-unequal": ("these two edges meet at different angles: add the third edge or drop one", "diese beiden Kanten treffen unter verschiedenen Winkeln zusammen: nimm die dritte Kante dazu oder eine weg"),
    "corner-skewed": ("this corner is too skewed to blend all three edges", "diese Ecke ist zu schief, um alle drei Kanten zu runden oder zu fasen"),
    "corner-crowded": ("more than three edges meet at a corner", "in einer Ecke treffen mehr als drei Kanten zusammen"),
}


@functools.cache
def blend_kernel():
    """🧊️ The reference algorithm of the solid edge blends, loaded from the kernel fixture beside the operation."""
    path = pathlib.Path(__file__).resolve().parents[7] / "🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations/🎨️blend/🧪️tests/🧫️fixtures/🎨️solid-edges/🐍️oracle.py"
    spec = importlib.util.spec_from_file_location("solid_edge_blends", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def blend_reason(code, subject=None):
    return {lang: BLEND_REFUSALS[code][i].format(subject=None if subject is None else format_value(math.floor(subject * 1000 + 1e-6) / 1000, "length", 3, lang)) for i, lang in enumerate(LANGS)}


def solid_model(obj):
    """🧱️ The planar solid of a scene object: its own `solid`, else the prism of a box body; None for anything else."""
    if "solid" in obj:
        return blend_kernel().solid_of(obj["solid"]) if obj["solid"].get("kind") in ("prism", "polyhedron") else None
    if "points" in obj or "pieces" in obj or "extent" not in obj or "meshUrl" in obj or ".surface." in obj.get("typology", "") or body_of(obj) != "box":
        return None
    faces = [[[4, 5, 6, 7]], [[3, 2, 1, 0]], *([[a, (a + 1) % 4, (a + 1) % 4 + 4, a + 4]] for a in range(4))]
    return blend_kernel().polyhedron(part_corners(scene_box(obj)), faces)


def face_area(model, n):
    """📐️ The area of face n without its openings."""
    _, normal, loops = model.F[n]
    total = [0.0, 0.0, 0.0]
    for loop in loops:
        points = [model.V[model.E[e][0 if forward else 1]] for e, forward in loop]
        for a, b in zip(points, points[1:] + points[:1]):
            total = add(total, cross(sub(a, points[0]), sub(b, points[0])))
    return dot(total, normal) / 2


def component_record(obj, model, kind, n):
    """🧩️ The selection record of edge or face n of a solid."""
    head = {"id": f"{obj['id']}.{kind}.{n}", "kind": kind, "owner": obj["id"], "ownerKind": "solid"}
    if kind == "edge":
        points = [list(model.V[v]) for v in model.E[n]]
    else:
        points = [model.V[v] for e, _ in model.F[n][2][0] for v in model.E[e]]
    head["min"], head["max"] = [min(p[i] for p in points) for i in range(3)], [max(p[i] for p in points) for i in range(3)]
    if kind == "edge":
        a, b = points
        return {**head, "start": a, "end": b, "direction": unit(sub(b, a)), "length": norm(sub(b, a))}
    return {**head, "normal": list(model.F[n][1]), "area": face_area(model, n)}


def face_holds(model, n, point):
    """🎯️ Whether the point lies on face n, inside its outer loop and outside its openings."""
    origin, normal, loops = model.F[n]
    if abs(dot(sub(point, origin), normal)) > MERGE:
        return False
    x = unit(sub(model.V[model.E[loops[0][0][0]][1]], model.V[model.E[loops[0][0][0]][0]]))
    y = cross(normal, x)
    u, v = dot(sub(point, origin), x), dot(sub(point, origin), y)
    inside = False
    for loop in loops:
        for e, _ in loop:
            (au, av), (bu, bv) = ((dot(sub(model.V[i], origin), x), dot(sub(model.V[i], origin), y)) for i in model.E[e])
            if (av > v) != (bv > v) and u < au + (v - av) / (bv - av) * (bu - au):
                inside = not inside
    return inside


def picked_record(scene, target):
    """👆️ The selection record of a scripted pick: an object id, a component id, or `{object, kind, at}` with a point on it."""
    objects = {o["id"]: o for o in scene.get("objects", [])}
    if isinstance(target, str):
        if target in objects:
            return selection_record(objects[target])
        found = COMPONENT.fullmatch(target)
        obj = objects.get(found[1]) if found else None
        model = None if obj is None else solid_model(cornered(obj))
        within = model is not None and int(found[3]) < len(model.E if found[2] == "edge" else model.F)
        return component_record(obj, model, found[2], int(found[3])) if within else target
    if not isinstance(target, dict) or "at" not in target:
        return target
    obj = objects[target["object"]]
    if target["kind"] == "object":
        return selection_record(cornered(obj))
    model = solid_model(cornered(obj))
    if model is None:
        return {**selection_record(obj), "owner": obj["id"], "ownerKind": "wire" if "points" in obj or "pieces" in obj else "face"}
    n = blend_kernel().find(model, target["at"]) if target["kind"] == "edge" else next(i for i in range(len(model.F)) if face_holds(model, i, target["at"]))
    return component_record(obj, model, target["kind"], n)


def grip_order(point):
    """🫳️ How grip candidates are ranked, the same for every runtime: by x, then y, then z, whatever the model numbers them."""
    return [round(axis, 6) + 0.0 for axis in point]


def blend_plan(scene, selection, shape):
    """🎨️ The blend of the picked edges of one solid: its record, and the model and analysis when it can be built."""
    if not isinstance(selection, list) or not selection:
        return None, None, None
    ids = [target_id(t) for t in selection]
    objects = {o["id"]: o for o in scene.get("objects", [])}
    found = [COMPONENT.fullmatch(i or "") for i in ids]
    owners = {match[1] for match in found if match}

    def refused(code):
        return {"object": next(iter(owners)) if len(owners) == 1 else None, "edges": ids, "refused": code, "reason": blend_reason(code)}, None, None

    for ident, match in zip(ids, found):
        obj = objects.get(match[1] if match else ident)
        if not match or (obj is not None and solid_model(obj) is None):
            return refused("edge-curved" if match and body_of(obj) != "box" and "points" not in obj else "pick-solid-edges")
    if len(owners) > 1:
        return refused("edges-one-solid")
    obj = objects.get(next(iter(owners)))
    if obj is None:
        return refused("edge-gone")
    kernel, model, edges = blend_kernel(), solid_model(obj), []
    for match in found:
        kind, n = match[2], int(match[3])
        if n >= len(model.E if kind == "edge" else model.F):
            return refused("edge-gone")
        if kind == "face" and len(model.F[n][2]) > 1:
            return refused("pick-solid-edges")
        last = [n] if kind == "edge" else [e for e, _ in model.F[n][2][0]]
        edges += last
    try:
        plan = kernel.analyse(model, edges, shape)
    except kernel.Refused as refusal:
        return refused(str(refusal))
    middle = lambda e: scale(add(*(model.V[v] for v in model.E[e])), 0.5)
    last = max(last, key=lambda e: grip_order(middle(e)))
    patch, (a, b) = plan["patches"][last], model.E[last]
    rates = [scale(sub(sub(t, patch["p"]), scale(patch["axis"], dot(sub(t, patch["p"]), patch["axis"]))), 1 / plan["base"]) for t in patch["t"]]
    steep = [abs(unit(rate)[2]) for rate in rates]
    rate = rates[steep.index(min(steep))] if abs(steep[0] - steep[1]) > EPS else max(rates, key=lambda rate: grip_order(unit(rate)))
    turns = [plan["patches"][e]["s"] for e in plan["sel"]]
    record = {
        "object": obj["id"], "edges": ids, "count": len(plan["sel"]), "length": math.fsum(norm(sub(model.V[model.E[e][1]], model.V[model.E[e][0]])) for e in plan["sel"]),
        "outward": sum(s > 0 for s in turns), "inward": sum(s < 0 for s in turns), "largest": kernel.limit(model, plan),
        "grip": {"origin": scale(add(model.V[a], model.V[b]), 0.5), "direction": unit(rate), "perSize": norm(rate)},
    }
    return record, model, plan


def blend_lines(scene, selection, shape, size):
    """✏️ The two straight border lines of every blended edge at this size; None without a valid blend of this size."""
    record, model, plan = blend_plan(scene, selection, shape)
    if plan is None or num(size) is None or size <= 0 or size > record["largest"] + EPS:
        return None
    return [[add(a, scale(wa, size)), add(b, scale(wb, size))] for _, face, a, wa, b, wb in blend_kernel().rates(model, plan) if face is not None]
#endregion 🔖️EdgeBlends


#region 🔖️NamedActions
def vec3(v):
    return [float(x) for x in v[:3]] if isinstance(v, list) and len(v) >= 3 and all(is_num(x) for x in v[:3]) else None


def target_id(v):
    return v if isinstance(v, str) else v.get("id") if isinstance(v, dict) else None


def sign_step(v):
    return -1.0 if v < 0 else 1.0


def named_point(context, key):
    points = context.get("points")
    return vec3(points.get(key)) if isinstance(points, dict) else None


def add_point(context, payload, params, action):
    field = params.get("field") or "points"
    key = params.get("key")
    if isinstance(key, str):
        if not isinstance(context.get(field), dict):
            context[field] = {}
        context[field][key] = params.get("point")
    else:
        if not isinstance(context.get(field), list):
            context[field] = []
        context[field].append(params.get("point"))


def add_selection(context, payload, params, action):
    field = params.get("field") or "targets"
    targets = params["targets"] if "targets" in params else []
    context[field] = targets


def assign_extrusion(context, payload, params, action):
    origin = vec3(context.get("origin")) or [0.0] * 3
    direction = vec3(context.get("direction")) or [0.0, 0.0, 1.0]
    point = named_point(context, "distancePoint")
    if point is not None:
        context["distance"] = dot(sub(point, origin), direction)


def event_point(payload):
    return vec3(payload.get("point")) if isinstance(payload, dict) else None


def box_point(payload, params):
    return vec3(params.get("point")) if "point" in params else event_point(payload)


def assign_direction(context, payload, params, action):
    origin = vec3(context.get("origin")) or [0.0] * 3
    point = vec3(params.get("point")) or event_point(payload)
    if point is not None and unit(sub(point, origin)) is not None:
        context["direction"] = unit(sub(point, origin))


def constrain_cursor(context, payload, params, action):
    point = vec3(params.get("point")) or event_point(payload)
    if point is None:
        return
    start = named_point(context, "from")
    context["cursor"] = [start[0], start[1], point[2]] if context.get("moveMode") == "vertical" and start else point


def bbox_center(context, payload, params, action):
    field = params.get("field") or "from"
    selected = params["targets"] if "targets" in params else context.get("targets")
    bounds = [(vec3(t.get("min")), vec3(t.get("max"))) for t in (selected if isinstance(selected, list) else []) if isinstance(t, dict)]
    bounds = [(lo, hi) for lo, hi in bounds if lo and hi]
    if bounds:
        low = [min(b[0][i] for b in bounds) for i in range(3)]
        high = [max(b[1][i] for b in bounds) for i in range(3)]
        point = scale(add(low, high), 0.5)
    else:
        point = vec3(context.get("cursor")) or [0.0] * 3
    if isinstance(context.get("points", {}), dict):
        context.setdefault("points", {})[field] = point
    context[field] = point


def undo_pick(context, payload, params, action):
    field = params.get("field") or "points"
    if isinstance(context.get(field), dict):
        for key in params.get("clearKeys") or []:
            context[field].pop(key, None)


def box_footprint(context, payload, params, action):
    anchor = vec3(context.get("origin" if action == "box.snapSquareFootprint" else "rectCenter"))
    point = box_point(payload, params)
    if anchor is None or point is None:
        return
    dx, dy = point[0] - anchor[0], point[1] - anchor[1]
    square = max(abs(dx), abs(dy))
    if action == "box.snapSquareFootprint":
        origin, corner = anchor, [anchor[0] + square * sign_step(dx), anchor[1] + square * sign_step(dy), anchor[2]]
    elif action == "box.rubberSquareFromCenter":
        origin, corner = [anchor[0] - square, anchor[1] - square, anchor[2]], [anchor[0] + square, anchor[1] + square, anchor[2]]
    else:
        origin, corner = [anchor[0] - abs(dx), anchor[1] - abs(dy), anchor[2]], [anchor[0] + abs(dx), anchor[1] + abs(dy), anchor[2]]
    context["origin"], context["corner"] = origin, corner


def box_triplet(context, payload, params, action):
    p0, p1, point = vec3(context.get("p0")), vec3(context.get("p1")), box_point(payload, params)
    if p0 is None or p1 is None or point is None:
        return
    ex, ey = p1[0] - p0[0], p1[1] - p0[1]
    length = math.hypot(ex, ey)
    if length <= EPS:
        return
    ax, ay = -ey / length, ex / length
    width = (point[0] - p0[0]) * ax + (point[1] - p0[1]) * ay
    origin = [p0[0] + min(width, 0) * ax, p0[1] + min(width, 0) * ay, p0[2]]
    context["origin"], context["corner"], context["yaw"] = origin, [origin[0] + length, origin[1] + abs(width), origin[2]], math.atan2(ey, ex)


def box_peak(context, payload, params, action):
    origin = vec3(context.get("origin"))
    if origin is None:
        return
    point = box_point(payload, params)
    z = (point[2] if point else None) if action == "box.peakFromOriginZ" else origin[2] + 0.25
    if z is not None:
        context["peak"] = [origin[0], origin[1], z]


def box_vertical(context, payload, params, action):
    origin, point = vec3(context.get("origin")), box_point(payload, params)
    if origin is None or point is None:
        return
    context["corner"] = [point[0], point[1], origin[2]]
    if action == "box.verticalFinalizeFootprint":
        peak = vec3(context.get("peak"))
        z = peak[2] if peak else origin[2]
        context["origin"] = [origin[0], origin[1], min(origin[2], z)]
        context["height"] = max(abs(z - origin[2]), 0.01)


def box_length_width(context, payload, params, action):
    payload = payload if isinstance(payload, dict) else {}
    sides = (payload.get("length"), payload.get("width"))
    if not all(is_num(s) for s in sides):
        value = payload.get("value")
        sides = tuple(value[:2]) if isinstance(value, list) and len(value) >= 2 else (None, None)
    origin = vec3(context.get("origin"))
    if origin and all(is_num(s) for s in sides):
        context["corner"] = [origin[0] + sides[0], origin[1] + sides[1], origin[2]]


def box_cube(context, payload, params, action):
    origin, corner = vec3(context.get("origin")), vec3(context.get("corner"))
    if origin and corner:
        dx, dy = corner[0] - origin[0], corner[1] - origin[1]
        side = max(abs(dx), abs(dy))
        context["corner"], context["height"] = [origin[0] + side * sign_step(dx), origin[1] + side * sign_step(dy), corner[2]], side


def box_diagonal(context, payload, params, action):
    a, b = vec3(context.get("diagA")), box_point(payload, params)
    if a and b:
        context["origin"], context["corner"] = [min(x, y) for x, y in zip(a, b)], [max(x, y) for x, y in zip(a, b)]


NAMED_ACTIONS = {
    "command.addPoint": (add_point, ()),
    "command.addSelection": (add_selection, ()),
    "command.setSelection": (add_selection, ()),
    "command.assignExtrusionDistance": (assign_extrusion, ("distance",)),
    "command.assignDirectionFromPoint": (assign_direction, ("direction",)),
    "command.constrainMoveCursor": (constrain_cursor, ("cursor",)),
    "command.selectionBboxCenter": (bbox_center, ("points",)),
    "command.undoPick": (undo_pick, ()),
    "box.snapSquareFootprint": (box_footprint, ("origin", "corner")),
    "box.rubberSquareFromCenter": (box_footprint, ("origin", "corner")),
    "box.rubberCornerFromCenter": (box_footprint, ("origin", "corner")),
    "box.tripletRubber": (box_triplet, ("origin", "corner", "yaw")),
    "box.tripletCommit": (box_triplet, ("origin", "corner", "yaw")),
    "box.initPeakAboveOrigin": (box_peak, ("peak",)),
    "box.peakFromOriginZ": (box_peak, ("peak",)),
    "box.verticalRubberCorner": (box_vertical, ("corner",)),
    "box.verticalFinalizeFootprint": (box_vertical, ("corner", "origin", "height")),
    "box.cornerFromLengthWidth": (box_length_width, ("corner",)),
    "box.setCubeHeightFromFootprint": (box_cube, ("corner", "height")),
    "box.aabbFromDiagonalCorners": (box_diagonal, ("origin", "corner")),
}
#endregion 🔖️NamedActions


#region 🔖️Machine
def state_of(spec, name):
    return next((s for s in spec["machine"]["states"] if s["name"] == name), None)


def guard_passes(spec, name, context, event, run=None):
    guard = next((g for g in spec.get("guards", []) if g["name"] == name), None)
    return guard is not None and truthy(evaluate(guard["expr"], context, event, None, run or Pass(spec)))


def field_of(target):
    segments = target.get("segments", [])
    return segments[0]["name"] if target.get("root") == "context" and len(segments) == 1 and segments[0]["kind"] == "field" else None


def load_registry(path):
    roots = [p for p in pathlib.Path(path).resolve().parents if p.name.endswith("modelDefinitions")]
    registry = {}
    for root in roots[:1]:
        for file in sorted(root.glob("*/*interactions/*.json")):
            try:
                spec = json.loads(file.read_text(encoding="utf8"))
                registry[spec["id"]] = spec
            except (ValueError, KeyError):
                pass
    return registry


class Session:
    axis = None
    result = {"status": "computing", "progress": 0}

    def __init__(self, spec, scene, registry):
        self.spec, self.scene, self.registry = spec, outlined(scene), registry
        self.state, self.context, self.frames, self.nodes = spec["machine"]["initial"], {}, [], 0

    def guard(self, name, event):
        run = Pass(self.spec)
        passed = guard_passes(self.spec, name, self.context, event, run)
        self.nodes += run.nodes
        return passed

    def effect(self, effect, payload, raised):
        mutation = effect["mutation"]
        context = self.context
        run = Pass(self.spec)

        def ev(expr):
            return evaluate(expr, context, payload, None, run)

        if mutation == "assign":
            field = field_of(effect["target"])
            if field:
                context[field] = copy.deepcopy(ev(effect["value"]))
        elif mutation == "clear":
            context.pop(field_of(effect["target"]), None)
        elif mutation == "append":
            field = field_of(effect["target"])
            if field:
                value = ev(effect["value"])
                context[field] = (context[field] if isinstance(context.get(field), list) else ([] if field not in context else [])) + [value]
        elif mutation == "raise":
            raised.append(effect["event"])
        elif mutation == "kernel.query":
            params = {k: ev(v) if isinstance(v, dict) and v.get("kind") in EXPR_FIELDS else v for k, v in effect.get("params", {}).items()}
            field = field_of(effect["assignTo"]) if effect.get("assignTo") else None
            if effect.get("query") == "face.resolveIds" and field:
                face = params.get("faceId")
                context[field] = [] if face is None else [target_id(face) or ""]
        elif mutation == "action":
            params = {k: copy.deepcopy(ev(v)) for k, v in effect.get("params", {}).items()}
            if effect["action"] in NAMED_ACTIONS:
                NAMED_ACTIONS[effect["action"]][0](context, payload, params, effect["action"])
        elif mutation == "scene.snap":
            field = field_of(effect["assignTo"])
            if field:
                point, tolerance = vec(ev(effect["point"])), num(ev(effect["tolerance"]))
                held = payload if isinstance(payload, dict) else {}
                if point is None or tolerance is None or tolerance < 0:
                    found = None
                elif held.get("alt") is True:
                    found = {"point": point, "kind": "none", "id": None}
                else:
                    unit_size = num(held.get("unitsPerPixel"))
                    found = snap(self.scene, point, tolerance if unit_size is None else min(unit_size * SNAP_PIXELS, SNAP_LIMIT))
                    if self.axis:
                        found = {**found, "point": on_axis(self.axis, found["point"])}
                context[field] = found
        elif mutation == "scene.host":
            field = field_of(effect["assignTo"])
            if field:
                context[field] = host(self.scene, ev(effect["point"]), effect["typologies"], ev(effect["tolerance"]), effect.get("by") == "footprint", num(ev(effect["below"])) if "below" in effect else None, num(ev(effect["above"])) if "above" in effect else None)
        elif mutation == "scene.wires":
            field = field_of(effect["assignTo"])
            if field:
                context[field] = wires(self.scene, ev(effect["selection"]))
        elif mutation == "scene.edgeBlend":
            field = field_of(effect["assignTo"])
            if field:
                context[field] = blend_plan(self.scene, ev(effect["selection"]), effect["shape"])[0]
        self.nodes += run.nodes

    def apply(self, event, raw=None, depth=0):
        if depth > 8:
            return False
        state = state_of(self.spec, self.state)
        handler = next((h for h in (state or {}).get("on", []) if h["event"] == event), None)
        if handler is None:
            return False
        payload = raw
        if raw is not None and not isinstance(raw, dict):
            payload = {"point": raw} if event in ("pointer.down", "pointer.move") else {"value": raw} if event.startswith("set.") else raw
        axis = drag_axis(self.spec, self.state, self.context)
        if event.startswith("pointer.") and isinstance(payload, dict) and payload.get("revision") is not None and payload["revision"] != pointer_revision(axis):
            return False
        if axis and event.startswith("pointer.") and isinstance(payload, dict):
            key = "point" if "point" in payload else "position"
            if payload.get(key) == []:
                return False
            if vec(payload.get(key)) is not None:
                payload = {**payload, key: on_axis(axis, vec(payload[key]))}
        chosen = next((t for t in handler.get("transitions", []) if not t.get("guard") or self.guard(t["guard"], payload)), None)
        if chosen is None:
            return False
        raised, call_state = [], self.state
        self.axis = axis
        for effect in chosen.get("effects", []):
            self.effect(effect, payload, raised)
        if chosen.get("target"):
            self.state = chosen["target"]
        for name in raised:
            self.apply(name, None, depth + 1)
        called = next((e for e in chosen.get("effects", []) if e["mutation"] == "interaction.call"), None)
        if called and called["interaction"] in self.registry:
            self.frames.append((self.spec, self.state, call_state, self.context))
            self.spec = self.registry[called["interaction"]]
            self.state, self.context = self.spec["machine"]["initial"], {}
            self.apply("start", None, depth + 1)
        return True

    def takes_release(self):
        return any(state.get("release") for state in self.spec["machine"]["states"])

    def click(self, payload):
        """👆️ The pointer moves there and goes down, so a tap without a move still finds its snap."""
        moved = self.apply("pointer.move", copy.deepcopy(payload))
        return self.apply("pointer.down", copy.deepcopy(payload)) or moved

    def press(self, payload):
        """👇️ A click that remembers its place for a drag that may follow."""
        self.context.pop(POINTER_PRESS, None)
        reacted = self.click(payload)
        point = vec((payload or {}).get("point"))
        if point is not None and self.takes_release():
            self.context[POINTER_PRESS] = point
            return True
        return reacted

    def release(self, payload):
        """🤏️ The next click after a drag of more than DRAG_PIXELS screen pixels where the state says so, else nothing."""
        pressed, point = vec(self.context.pop(POINTER_PRESS, None)), vec((payload or {}).get("point"))
        if pressed is None or point is None:
            return False
        unit_size = num((payload or {}).get("unitsPerPixel"))
        unit_size = unit_size if unit_size is not None and unit_size > 0 else PLAIN_PIXEL
        if (state_of(self.spec, self.state) or {}).get("release") != "click" or norm(sub(point, pressed)) <= DRAG_PIXELS * unit_size:
            return False
        return self.click(payload)

    def send(self, event, payload):
        """📨️ One script event: press and release are gestures, everything else is one machine event."""
        if event == "press":
            return self.press(pointer_payload(payload))
        if event == "release":
            return self.release(pointer_payload(payload))
        return self.apply(event, payload)

    def can_commit(self):
        commit = self.spec["commit"]
        state = state_of(self.spec, self.state)
        sources = commit.get("fromStates", [])
        dangling = all(state_of(self.spec, s) is None for s in sources)
        at_final = state is not None and (state.get("final", False) or not state.get("on"))
        if self.state not in sources and not (dangling and at_final):
            return False
        return not commit.get("when") or guard_passes(self.spec, commit["when"], self.context, None)

    def commit_params(self, run=None):
        run = run or Pass(self.spec)
        return {k: evaluate(v, self.context, None, None, run) for k, v in self.spec["commit"]["operation"].get("params", {}).items()}

    def offered(self, kind):
        rows = [r for r in self.spec.get("interaction", {}).get(kind, []) if r["state"] == self.state]
        return [r for r in rows if not r.get("when") or guard_passes(self.spec, r["when"], self.context, None)]

    def numeric_event(self):
        offered = self.offered("scalarEntry")
        if offered:
            return offered[0]["event"]
        withheld = {r["event"] for r in self.spec.get("interaction", {}).get("scalarEntry", []) if r["state"] == self.state}
        for handler in (state_of(self.spec, self.state) or {}).get("on", []):
            if handler["event"].startswith("set.") and handler["event"] not in withheld:
                return handler["event"]
        return None if withheld else "set.height"

    def repeats_after_commit(self):
        repeat = self.spec["commit"].get("repeat", False)
        return repeat if isinstance(repeat, bool) else truthy(evaluate(repeat, self.context, None, None, Pass(self.spec)))

    def restart(self):
        carried = {k: copy.deepcopy(self.context[k]) for k in self.spec["commit"].get("carry", []) if self.context.get(k) is not None}
        self.state, self.context = self.spec["machine"]["initial"], copy.deepcopy(carried)
        self.apply("start")
        self.context.update(carried)

    def return_from_call(self):
        callee_spec, callee_context = self.spec, self.context
        self.spec, self.state, call_state, self.context = self.frames.pop()
        for handler in (state_of(self.spec, call_state) or {}).get("on", []):
            for transition in handler.get("transitions", []):
                for effect in transition.get("effects", []):
                    if effect["mutation"] == "interaction.call" and effect["interaction"] == callee_spec["id"]:
                        for output in effect.get("outputs", []):
                            value = evaluate(output["value"], callee_context, None, None, Pass(callee_spec))
                            if value is not None and field_of(output["target"]):
                                self.context[field_of(output["target"])] = value
                        typology = callee_spec.get("produces", {}).get("typology", "")
                        if ".surface." in typology and self.context.get("faceId") is None:
                            self.context["faceId"] = "committed-surface"
                        if ".curve." in typology and self.context.get("wireId") is None:
                            self.context["wireId"], self.context["wireIds"] = "committed-wire", ["committed-wire"]
                            self.context["curves"] = [{"id": "committed-wire", "kind": "wire"}]
                        return
#endregion 🔖️Machine


#region 🔖️Display
def is_localized(value):
    return isinstance(value, dict) and set(value) == set(LANGS) and all(isinstance(text, str) for text in value.values())


def format_value(value, quantity, precision, lang):
    if is_localized(value):
        return value[lang]
    if isinstance(value, bool):
        return "✓" if value else "✗"
    if isinstance(value, str):
        return value
    default, unit_text = QUANTITIES[quantity]
    shown = math.degrees(value) if quantity == "angle" else value * 100 if quantity == "slope" else value
    text = f"{shown:.{int(default if precision is None else precision)}f}"
    if text.startswith("-") and float(text) == 0:
        text = text[1:]
    return (text.replace(".", ",") if lang == "de" else text) + unit_text


def labels(label, values=None):
    out = {}
    for term in TERMS:
        for lang in LANGS:
            text = label.get(term, {}).get(lang, "")
            out[f"{term}.{lang}"] = PLACEHOLDER.sub(lambda m: format_value(*values[m.group(1)], lang) if values and m.group(1) in values else m.group(0), text)
    return out


def box_parts(value):
    if not isinstance(value, list) or not value:
        return None
    out = []
    for part in value:
        if not isinstance(part, dict):
            return None
        origin, extent, yaw = vec(part.get("origin")), vec(part.get("extent")), num(part.get("yaw", 0.0))
        rise = 0.0 if part.get("rise") is None else num(part["rise"])
        mitre = [0.0, 0.0] if part.get("mitre") is None else part["mitre"]
        if not (isinstance(mitre, list) and len(mitre) == 2 and all(is_num(v) and math.isfinite(v) for v in mitre)):
            return None
        mitre = [float(v) for v in mitre]
        if origin is None or extent is None or yaw is None or rise is None or min(extent) <= SMALLEST_SIZE or extent[0] + mitre[1] - mitre[0] <= SMALLEST_SIZE:
            return None
        shape = part.get("shape") or "box"
        if shape not in ("box", "cylinder") or shape == "cylinder" and (abs(extent[0] - extent[1]) > 1e-6 or rise or any(mitre)):
            return None
        row = {"origin": origin, "extent": extent, "yaw": yaw, **({"rise": rise} if rise else {}), **({"mitre": mitre} if any(mitre) else {}), **({"shape": shape} if shape == "cylinder" else {})}
        row.update({k: part[k] for k in ("typology", "label") if part.get(k) is not None})
        out.append(row)
    return out


def entity_ids(value):
    if isinstance(value, list):
        return [i for i in value if isinstance(i, str) and i] or None
    return value if isinstance(value, str) and value else None


def display_item(item, context, run=None, scene=None):
    kind = item["kind"]
    run = run or Pass()

    def calc(expr):
        return evaluate(expr, context, None, None, run)

    def ev(name):
        return None if item.get(name) is None else calc(item[name])

    out = {"kind": kind, "id": item.get("id")}
    if item.get("role"):
        out["role"] = item["role"]
    tone = ev("tone")
    if tone in TONES:
        out["tone"] = tone
    if kind == "point":
        out["position"] = vec(ev("position"))
    elif kind == "label":
        out["position"] = vec(ev("position"))
        values = {}
        for name, spec in item.get("values", {}).items():
            value = calc(spec["value"])
            if value is None:
                return None
            values[name] = (value, spec["quantity"], spec.get("precision"))
        out["text"] = labels(item["text"], values)
    elif kind == "segment":
        out["from"], out["to"] = vec(ev("from")), vec(ev("to"))
    elif kind == "linear-handle":
        out["axis"], out["origin"] = item.get("axis"), vec(ev("origin"))
    elif kind == "box-preview":
        out["cornerA"], out["cornerB"], out["height"] = vec(ev("cornerA")), vec(ev("cornerB")), ev("height")
        yaw = ev("yaw")
        if yaw is not None:
            out["yaw"] = yaw
    elif kind == "entity-highlight":
        out["geometryEntityKind"], out["entityId"] = item.get("geometryEntityKind"), entity_ids(ev("entityId"))
    elif kind == "preview":
        out["previewKind"] = item.get("previewKind")
        out["params"] = {k: calc(v) for k, v in item.get("params", {}).items()}
    elif kind == "dimension":
        start, end, offset = vec(ev("from")), vec(ev("to")), ev("offset")
        value = ev("value") if "value" in item else None if start is None or end is None else norm(sub(end, start))
        if start is None or end is None or num(value) is None or (num(offset) is None and vec(offset) is None):
            return None
        out.update({"from": start, "to": end, "offset": offset, "value": value, "quantity": item["quantity"]})
        out["text"] = {lang: format_value(value, item["quantity"], item.get("precision"), lang) for lang in LANGS}
    elif kind == "angle":
        center, start = vec(ev("center")), vec(ev("from"))
        sweep = num(ev("sweep")) if "sweep" in item else None
        end = vec(ev("to")) if "sweep" not in item else None if center is None or start is None or sweep is None else add(center, rotate_z(sub(start, center), sweep))
        if center is None or start is None or end is None or (sweep is not None and abs(sweep) > math.tau + 1e-9):
            return None
        a, b = unit(sub(start, center)), unit(sub(end, center))
        if a is None or b is None:
            return None
        value = math.atan2(norm(cross(a, b)), dot(a, b)) if sweep is None else sweep
        if sweep is not None:
            out["sweep"] = sweep
        out.update({"center": center, "from": start, "to": end, "value": value, "text": {lang: format_value(value, "angle", None, lang) for lang in LANGS}})
        if sweep is not None:
            out["text"] = {lang: format_value(abs(value), "angle", None, lang) for lang in LANGS}
    elif kind == "polyline":
        out.update({"points": point_list(ev("points"), 2), "closed": item["closed"], "filled": item["filled"]})
    elif kind == "parts":
        parts = box_parts(ev("parts"))
        out["parts"] = raised(parts, ev("height")) if "height" in item else parts
    elif kind == "readout":
        rows = []
        for row in item["rows"]:
            value = finite(calc(row["value"]))
            if value is None or not (is_num(value) or (row["quantity"] == "plain" and (isinstance(value, (str, bool)) or is_localized(value)))):
                continue
            resolved = {"id": row["id"], "value": value, "quantity": row["quantity"], "label": labels(row["label"])}
            resolved["text"] = {lang: format_value(value, row["quantity"], row.get("precision"), lang) for lang in LANGS}
            shade = None if row.get("tone") is None else calc(row["tone"])
            if shade in TONES:
                resolved["tone"] = shade
            rows.append(resolved)
        if not rows:
            return None
        out["rows"] = rows
    elif kind == "markers":
        rows = ev("items")
        out["items"] = []
        for row in rows if isinstance(rows, list) else []:
            position, value = (vec(row.get("position")), num(row.get("value"))) if isinstance(row, dict) else (None, None)
            if position is not None and value is not None:
                quantity = "count" if value == int(value) else "plain"
                out["items"].append({"position": position, "value": value, "text": {lang: format_value(value, quantity, None, lang) for lang in LANGS}})
        if not out["items"]:
            return None
    elif kind == "result":
        out["status"] = (run.result or {}).get("status")
    elif kind == "blend-outline":
        out["lines"] = blend_lines(scene or {}, ev("selection"), item["shape"], ev("size"))
        if out["lines"] is None:
            return None
    elif kind == "snap":
        out["position"], out["snapKind"] = vec(ev("position")), ev("snapKind")
        if out["snapKind"] not in SNAP_KINDS or out["snapKind"] == "none":
            return None
    if any(out.get(k, 0) is None for k in ("position", "from", "to", "origin", "cornerA", "cornerB", "entityId", "points", "parts")):
        return None
    return out


def drag_axis(spec, state, context):
    """The origin and unit direction of a state's pointerAxis, if it declares a usable one."""
    axis = (state_of(spec, state) or {}).get("pointerAxis")
    if not axis:
        return None
    run = Pass(spec)
    origin, direction = (vec(evaluate(axis[key], context, None, None, run)) for key in ("origin", "direction"))
    return None if origin is None or direction is None or norm(direction) <= EPS else (origin, unit(direction))


def pointer_revision(axis):
    """The stamp a viewport names its pointer events with: 0 on the ground plane, equal for an equal drag axis."""
    return 0 if axis is None else zlib.crc32(repr([side + 0.0 for point in axis for side in point]).encode()) or 1


def on_axis(axis, point):
    origin, direction = axis
    return add(origin, scale(direction, dot(sub(point, origin), direction)))


def display(spec, state, context, run=None, scene=None, result=None):
    run = run or Pass(spec)
    run.result = result
    items = next((s["items"] for s in spec.get("display", {}).get("states", []) if s["state"] == state), [])
    prompted, offered = False, []
    for item in items:
        if item["kind"] == "label" and item.get("role") == "prompt":
            seen = Pass(spec)
            seen.result = result
            if item.get("when") and not guard_passes(spec, item["when"], context, None, seen):
                continue
            if not item.get("values"):
                if prompted:
                    continue
                prompted = True
        offered.append(item)
    return [(item, display_item(item, context, run, scene)) for item in offered]
#endregion 🔖️Display


#region 🔖️CommitParameters
COMMIT_PARAMETERS = {
    "transform.copy": ("targets", "from", "to", "count", "spacing"), "transform.rotate": ("targets", "center", "angle", "keepOriginal"),
    "transform.mirror": ("targets", "start", "end", "keepOriginal"), "transform.scale1d": ("targets", "origin", "axis", "factor"),
    "transform.scale3d": ("targets", "origin", "factor"), "feature.offsetFaces": ("faceIds", "distance", "bothSides"),
    "feature.extrudeWireToSolid": ("wireId", "direction", "distance", "bothSides"), "curve.controlPoint": ("points", "degree", "closed"),
    "curve.interpolate": ("points", "closed"), "surface.loft": ("sections", "closed", "ruled"),
    "surface.sweep1": ("rail", "sections"), "surface.sweep2": ("railA", "railB", "sections"), "surface.network": ("curves",),
    "edit.fillet": ("edges", "radius"), "edit.chamfer": ("edges", "distance"),
    "solid.union": ("targets",), "solid.intersection": ("first", "second"), "solid.difference": ("base", "cutters"),
    "edit.split": ("targets", "cutters"), "edit.trim": ("targets", "cutters"),
}
RESULT_MEMBERS = ("status", "progress", "refused", "reason", "volume", "overlapVolume", "removedVolume", "parts", "length", "removedLength", "volumeChange")
BLEND_ACTIONS = ("edit.fillet", "edit.chamfer")
WIRE_LISTS = {("surface.loft", "sections"): 2, ("surface.sweep1", "sections"): 1, ("surface.sweep2", "sections"): 1, ("surface.network", "curves"): 4}
OPTIONAL_PARAMETERS = ("spacing",)
FLAG_PARAMETERS = ("keepOriginal", "bothSides", "closed", "ruled")
WHOLE_PARAMETERS = {"count": (1, 256), "degree": (1, 5)}
REFUSALS = {
    "missing": ("{name} is missing", "{name} fehlt"),
    "flag": ("{name} must be true or false", "{name} muss wahr oder falsch sein"),
    "whole": ("{name} must be a whole number from {low} to {high}", "{name} muss eine ganze Zahl von {low} bis {high} sein"),
    "vector": ("{name} must be a point or vector", "{name} muss ein Punkt oder Vektor sein"),
    "unit": ("{name} must be a unit vector", "{name} muss ein Einheitsvektor sein"),
    "number": ("{name} must be a number", "{name} muss eine Zahl sein"),
    "positive": ("{name} must be greater than 0", "{name} muss größer als 0 sein"),
    "id": ("{name} must name objects of the document", "{name} muss Objekte des Dokuments benennen"),
    "points": ("the curve needs more points", "die Kurve braucht mehr Punkte"),
    "wires": ("{name} must list at least {low} wire records", "{name} muss mindestens {low} Drahtdatensätze enthalten"),
    "wire": ("{name} must be one wire record", "{name} muss ein Drahtdatensatz sein"),
    "line": ("the mirror line needs two points apart in plan", "die Spiegelachse braucht zwei im Grundriss verschiedene Punkte"),
    "union-needs-two": ("a union needs at least two solids", "eine Vereinigung braucht mindestens zwei Volumenkörper"),
}


def is_wire(value):
    return isinstance(value, dict) and isinstance(value.get("id"), str)


def parameter_value(name, value, action=None):
    if name in FLAG_PARAMETERS:
        return (value, None) if isinstance(value, bool) else (None, "flag")
    if name in WHOLE_PARAMETERS:
        low, high = WHOLE_PARAMETERS[name]
        whole = num(value) is not None and value == int(value) and low <= value <= high
        return (int(value), None) if whole else (None, "whole")
    if name in ("from", "to", "center", "origin", "start", "end", "spacing"):
        return (vec(value), None) if vec(value) is not None else (None, "vector")
    if name in ("axis", "direction"):
        unitary = vec(value) is not None and abs(norm(vec(value)) - 1) <= 1e-6
        return (vec(value), None) if unitary else (None, "unit")
    if name == "radius" or (name == "distance" and action == "edit.chamfer"):
        return (value, None) if num(value) is not None and value > 0 else (None, "positive")
    if name in ("angle", "distance"):
        return (value, None) if num(value) is not None else (None, "number")
    if name == "factor":
        return (value, None) if num(value) is not None and value > 0 else (None, "positive")
    if name == "edges" and (not isinstance(value, list) or not value):
        return None, "no-edges"
    if name in ("targets", "faceIds", "wireId", "edges", "first", "second", "base", "cutters"):
        ids = [target_id(v) for v in ([value] if name == "wireId" else value if isinstance(value, list) else [])]
        return (ids[0] if name == "wireId" else ids, None) if ids and all(isinstance(i, str) and i for i in ids) else (None, "id")
    if name in ("rail", "railA", "railB"):
        return (value["id"], None) if is_wire(value) else (None, "wire")
    if (action, name) in WIRE_LISTS:
        records = isinstance(value, list) and len(value) >= WIRE_LISTS[action, name] and all(is_wire(v) for v in value)
        return ([v["id"] for v in value], None) if records else (None, "wires")
    return (point_list(value, 2), None) if point_list(value, 2) is not None else (None, "points")


def mirrored(point, start, end):
    along = unit([end[0] - start[0], end[1] - start[1], 0.0])
    normal = [-along[1], along[0], 0.0]
    return sub(point, scale(normal, 2 * dot(sub(point, start), normal)))


def moved_point(action, p, point):
    if action == "transform.rotate":
        return add(p["center"], rotate_z(sub(point, p["center"]), p["angle"]))
    if action == "transform.mirror":
        return mirrored(point, p["start"], p["end"])
    if action == "transform.scale1d":
        return add(point, scale(p["axis"], (p["factor"] - 1) * dot(sub(point, p["origin"]), p["axis"])))
    return add(p["origin"], scale(sub(point, p["origin"]), p["factor"]))


def object_points(obj):
    if "solid" in obj:
        return solid_model(obj).V
    if "points" in obj:
        return [[float(v) for v in point] for point in obj["points"]]
    return part_corners(scene_box(obj))


def commit_parameters(action, params, scene=None):
    if action not in COMMIT_PARAMETERS:
        return {}, []
    names = COMMIT_PARAMETERS[action]
    out, refused = {}, [(name, "unknown") for name in params if name not in names]
    for name in names:
        if name not in params:
            if name not in OPTIONAL_PARAMETERS:
                refused.append((name, "missing"))
            continue
        value, problem = parameter_value(name, params[name], action)
        if problem:
            refused.append((name, problem))
        else:
            out[name] = value
    if action.startswith("curve.") and "points" in out and len(out["points"]) < max(out.get("degree", 1) + 1, 3 if out.get("closed") else 2):
        refused.append(("points", "points"))
    if action == "transform.mirror" and "start" in out and "end" in out and math.hypot(out["end"][0] - out["start"][0], out["end"][1] - out["start"][1]) <= EPS:
        refused.append(("start", "line"))
    if action == "solid.union" and "targets" in out and len(set(out["targets"])) < 2:
        refused.append(("targets", "union-needs-two"))
    largest = None
    if action in BLEND_ACTIONS and not refused:
        solids = {o["id"] for o in (scene or {}).get("objects", []) if solid_model(o) is not None}
        if all((match := COMPONENT.fullmatch(i)) and match[1] in solids for i in out["edges"]):
            record = blend_plan(scene, out["edges"], action.removeprefix("edit."))[0]
            if "refused" in record:
                refused.append(("edges", record["refused"]))
            elif out[names[1]] > record["largest"] + EPS:
                largest = record["largest"]
                refused.append((names[1], "radius-too-large"))
    if refused:
        texts = {**REFUSALS, **{code: tuple(blend_reason(code, largest)[lang] for lang in LANGS) for code in BLEND_REFUSALS}, "unknown": ("{name} is no parameter of this action", "{name} ist kein Parameter dieser Aktion")}
        low_high = lambda name: dict(zip(("low", "high"), WHOLE_PARAMETERS.get(name, (WIRE_LISTS.get((action, name), 0), 0))))
        return {}, [{"parameter": name, "en": texts[key][0].format(name=name, **low_high(name)), "de": texts[key][1].format(name=name, **low_high(name))} for name, key in refused]
    if action == "transform.copy":
        spacing = out.get("spacing", sub(out["to"], out["from"]))
        out["offsets"] = [scale(spacing, i) for i in range(1, out["count"] + 1)]
    elif action.startswith("transform."):
        objects = {o["id"]: o for o in (scene or {}).get("objects", [])}
        moved = {i: [moved_point(action, out, point) for point in object_points(objects[i])] for i in out["targets"] if i in objects}
        if moved:
            out["moved"] = moved
    return out, []
#endregion 🔖️CommitParameters


#region 🔖️Simulation
KEY_ALIASES = {"Enter": "f", "Escape": "x", "Backspace": "u"}


def short(value):
    if isinstance(value, float):
        return str(int(value)) if value == int(value) and abs(value) < 1e15 else f"{value:.4f}".rstrip("0")
    if isinstance(value, list):
        return "[" + ",".join(short(v) for v in value) + "]"
    if isinstance(value, dict):
        return "{" + ", ".join(f"{k}: {short(v)}" for k, v in value.items()) + "}"
    return json.dumps(value, ensure_ascii=False)


def describe(item):
    head = f"    {item['kind']} {item.get('id')}" + (f" [{item['tone']}]" if item.get("tone") else "")
    if item["kind"] == "result":
        return f"{head} status {item['status']} (no exact kernel here: the result is what the script provides)"
    if item["kind"] == "label":
        t = item["text"]
        extra = "".join(f" | reuse.{lang}: {t['reuse.' + lang]}" for lang in LANGS if t["reuse." + lang] != t["native." + lang])
        return f"{head} at {short(item['position'])}\n      en: {t['native.en']}\n      de: {t['native.de']}{extra}"
    if item["kind"] == "readout":
        return head + "".join(f"\n      {r['id']}: {r['label']['native.en']} = {r['text']['en']} / {r['label']['native.de']} = {r['text']['de']}" + (f" [{r['tone']}]" if r.get("tone") else "") for r in item["rows"])
    body = {k: v for k, v in item.items() if k not in ("kind", "id", "role", "tone", "text", "params")}
    text = f"  en: {item['text']['en']} / de: {item['text']['de']}" if "text" in item else ""
    return f"{head} {short(body)}{text}"


def show(session):
    run = Pass(session.spec)
    axis = drag_axis(session.spec, session.state, session.context)
    if axis:
        print(f"    pointer-axis origin {short(axis[0])} axis {short(axis[1])}")
    for source, item in display(session.spec, session.state, session.context, run, session.scene, session.result):
        print(describe(item) if item else f"    {source['kind']} {source.get('id')} (hidden)")
    return run.nodes


def show_commit(session, previous):
    operation = session.spec["commit"]["operation"]
    run = Pass(session.spec)
    action, params = operation["action"], session.commit_params(run)
    print(f"  COMMIT {action} ({run.nodes} expression nodes)")
    for name, value in params.items():
        print(f"    {name} = {short(value)}")
    if action not in ("construct.parts", "construct.hosted"):
        resolved, refused = commit_parameters(action, params, session.scene)
        if resolved:
            print(f"    resolved {short(resolved)}")
        for reason in refused:
            print(f"    REFUSED: {reason['en']} / {reason['de']}")
        return not refused
    parts = box_parts(params.get("parts"))
    good = True
    if action == "construct.parts" and parts is not None and params.get("height") is not None:
        parts = raised(parts, params["height"])
        if parts is None:
            print("    REFUSED: invalid-box: height must be a number above 1e-6")
            good = False
    for index, part in enumerate(parts or []):
        if part.get("mitre"):
            print(f"    part {index}: mitre {short(part['mitre'])}, volume {short(part_volume(part))}")
        if part.get("rise"):
            heights = sorted({round(corner[2], 6) for corner in part_corners(part)})
            print(f"    part {index}: rise {short(part['rise'])}, corner heights {short(heights)}, volume {short(part_volume(part))}")
    if action == "construct.parts" and parts is None:
        print("    REFUSED: parts is missing, empty or has a degenerate box")
        good = False
    if action == "construct.hosted":
        openings = box_parts(params.get("openings"))
        hosts = {o["id"] for o in session.scene.get("objects", [])}
        if not isinstance(params.get("hostId"), str) or (session.scene.get("objects") and params["hostId"] not in hosts):
            print("    REFUSED: hostId names no scene object")
            good = False
        host_object = next((o for o in session.scene.get("objects", []) if o["id"] == params.get("hostId")), None)
        if host_object and openings and "extent" in host_object and opening_reaches_mitre(host_object, openings):
            print("    REFUSED: an opening reaches into the mitred end of its host")
            good = False
        if host_object and openings and "extent" in host_object and overlaps_recorded(host_object, openings):
            print("    REFUSED: opening-overlaps")
            good = False
        if openings is None and parts is None:
            print("    REFUSED: neither openings nor parts is a valid box list")
            good = False
    if previous and parts is not None:
        same = any(row is not None and row.get("parts") == parts for item, row in display(session.spec, previous, session.context, result=session.result) if item["kind"] == "parts")
        print(f"    a parts preview of state {previous} equals the committed parts: {'yes' if same else 'NO'}")
        good = good and same
    return good


def context_diff(before, after):
    rows = [f"    {'+' if k not in before else '~'} {k} = {short(v)}" for k, v in after.items() if k not in before or before[k] != v]
    return rows + [f"    - {k}" for k in before if k not in after]


def events_of(session):
    out = []
    for handler in (state_of(session.spec, session.state) or {}).get("on", []):
        keys = [t["key"] for t in handler.get("transitions", []) if t.get("key")]
        out.append(handler["event"] + (f" ({','.join(keys)})" if keys else ""))
    return ", ".join(out)


def pointer_payload(raw):
    """🖱️ A pointer event as a viewport sends it: a point, or a record with the pixel size and the held keys only."""
    if raw is None:
        return None
    record = raw if isinstance(raw, dict) else {"point": raw}
    out = {key: record[key] for key in ("point", "position", "revision") if key in record}
    size = num(record.get("unitsPerPixel"))
    if size is not None and size > 0:
        out["unitsPerPixel"] = size
    return {**out, **{key: True for key in MODIFIERS if record.get(key) is True}}


def parse_step(row):
    if isinstance(row, list):
        return row[0], (row[1] if len(row) > 1 else None), {}
    payload = row.get("payload")
    fields = {key: row[key] for key in EVENT_FIELDS if key in row and key != "value"} if row["event"] in POINTER_EVENTS else {}
    if fields:
        payload = {**(payload if isinstance(payload, dict) else {} if payload is None else {"point": payload}), **fields}
    return row["event"], payload, row


def simulate(path, scene, script):
    spec = json.loads(pathlib.Path(path).read_text(encoding="utf8"))
    broken = definition_errors(spec)
    if broken:
        for at, message in broken:
            print(f"ERROR {at}: {message}")
        return 1
    session = Session(spec, scene, load_registry(path))
    print(f"{spec['id']}  initial state {session.state}")
    steps = [parse_step(r) for r in script]
    if state_of(spec, session.state) and any(h["event"] == "start" for h in state_of(spec, session.state).get("on", [])) and (not steps or steps[0][0] != "start"):
        steps.insert(0, ("start", None, {}))
    committed, ok, costs = None, True, []
    stamp = lambda: pointer_revision(drag_axis(session.spec, session.state, session.context))
    seen = [stamp()]
    for index, (event, payload, row) in enumerate(steps, 1):
        before_state, before_context = session.state, copy.deepcopy(session.context)
        if event == "key":
            wanted = row.get("key", payload)
            find = lambda key: next((h for h in (state_of(session.spec, session.state) or {}).get("on", []) if any(t.get("key") == key for t in h.get("transitions", []))), None)
            handler = find(wanted) or find(KEY_ALIASES.get(wanted))
            event, payload = handler["event"] if handler else f"key {wanted}", None
        if event == "type":
            event, payload = session.numeric_event() or "no typed entry offered", row.get("value", payload)
        if event == "selection.changed" and isinstance(payload, dict):
            payload = {**payload, "targets": [picked_record(scene, t) for t in payload.get("targets", [])]}
        if "seen" in row and event in POINTER_EVENTS:
            point = payload if isinstance(payload, dict) else {"point": payload}
            payload = {**point, "revision": seen[row["seen"]]}
        session.nodes = 0
        if event == "result":
            session.result, handled = row.get("value", payload), True
        else:
            handled = session.send(event, payload)
        event_nodes = session.nodes
        print(f"\nstep {index}: {event} {short(payload) if payload is not None else ''}\n  state {before_state} -> {session.state}" + ("" if handled else "  (ignored: no handler or every guard failed)"))
        for line in context_diff(before_context, session.context):
            print(line)
        print("  display:")
        shown_nodes = show(session)
        print(f"  expression nodes: event {event_nodes}, display {shown_nodes}")
        costs.append((event_nodes, shown_nodes))
        seen.append(stamp())
        fresh = False
        offered = [f"{r.get('event', 'length')} ({r['field']})" for kind in ("scalarEntry", "lengthEntry") for r in session.offered(kind)]
        if offered:
            print(f"  typed entry offered: {', '.join(offered)}")
        previous = before_state if before_state != session.state else None
        while session.can_commit():
            committed, fresh = session.spec["id"], True
            ok = show_commit(session, previous) and ok
            if not session.frames:
                break
            session.return_from_call()
            previous = None
            print(f"  returned to {session.spec['id']} state {session.state}")
        if fresh and committed == spec["id"]:
            if not session.repeats_after_commit():
                break
            session.restart()
            print(f"  repeat: restarted in {session.state} carrying {short({k: session.context[k] for k in spec['commit'].get('carry', []) if k in session.context})} (the commit is its own undo step)")
    print(f"\nfinal state {session.state}; " + (f"committed {committed}" if committed else "no commit"))
    print(f"events accepted in {session.state}: {events_of(session) or '(none)'}")
    if costs:
        print(f"expression nodes: max event {max(c[0] for c in costs)}, max display {max(c[1] for c in costs)}, total {sum(map(sum, costs))}")
    return 0 if ok else 1
#endregion 🔖️Simulation


#region 🔖️Check
MAX_NAME = 28
REPLACED_RESULTS = {"fillet": "edit.fillet", "chamfer": "edit.chamfer", "mirror": "transform.mirror", "curve": "curve.controlPoint", "interpolateCurve": "curve.interpolate", "loftedSurface": "surface.loft", "sweptSurface": "surface.sweep1 or surface.sweep2", "networkSurface": "surface.network", "booleanUnion": "solid.union", "booleanIntersection": "solid.intersection", "booleanDifference": "solid.difference", "split": "edit.split", "trim": "edit.trim"}
KNOWN_ACTIONS = {"solid.shell", "solid.offset", "solid.draft", "solid.revolve", "solid.pipe", "solid.cone", "solid.torus", "solid.pyramid", "solid.prism", "solid.tube", "array.polar", "array.grid", "curve.ring", "curve.ellipse", "curve.slot", "curve.helix", "curve.offset", "surface.planar", "surface.trim", "solid.union", "solid.intersection", "solid.difference", "edit.split", "edit.trim", "edit.fillet", "edit.chamfer", "surface.sweep1", "surface.sweep2", "surface.network", "transform.mirror", "curve.controlPoint", "curve.interpolate", "surface.loft", "primitive.createBoxFromCorners", "command.finish", "curve.line", "curve.polyline", "transform.move", "transform.copy", "transform.rotate", "transform.scale3d", "transform.scale1d", "feature.offsetFaces", "feature.extrudeWireToSolid", "entity.createAnchor", "measure.vertexDistance", "measure.faceArea", "measure.solidVolume", "construct.parts", "construct.hosted", "measure.angle", "annotation.linear", "annotation.aligned", "annotation.angular", "annotation.radial", "annotation.note", "plane.threePoints", "plane.fromFace"}
RESULT_KINDS = {"sphere", "cylinder", "plane", "circle", "arc", "explode", "join", "extrusion"}
MAX_BYTES, MAX_REPEATED = 80 * 1024, 200


def free_variables(node, bound=frozenset()):
    if isinstance(node, list):
        return set().union(*(free_variables(item, bound) for item in node))
    if not isinstance(node, dict) or node.get("kind") == "const":
        return set()
    kind = node.get("kind")
    if kind == "var":
        return set() if node["name"] in bound else {node["name"]}
    if kind == "let":
        found, scope = set(), bound
        for binding in node["bindings"]:
            found |= free_variables(binding["value"], scope)
            scope = scope | {binding["name"]}
        return found | free_variables(node["in"], scope)
    if kind == "sequence":
        return free_variables(node["count"], bound) | free_variables(node["item"], bound | {node["index"]})
    return set().union(*(free_variables(value, bound) for value in node.values()))

TOP_FIELDS = {"schema", "id", "version", "label", "key", "definitions", "produces", "guards", "machine", "display", "interaction", "commit", "requires", "invocation"}
EFFECT_FIELDS = {
    "assign": (("target", "value"), ()), "clear": (("target",), ()), "append": (("target", "value"), ()), "emit": (("event",), ()), "raise": (("event",), ()),
    "openTransaction": ((), ()), "commitTransaction": ((), ()), "rollbackTransaction": ((), ()), "requestPreview": ((), ()), "resolveEditable": ((), ()),
    "kernel.query": ((), ("query", "assignTo", "params")), "setDiagnostic": (("severity", "code", "message"), ()), "clearDiagnostic": (("code",), ()),
    "action": (("action",), ("params", "assignTo")), "interaction.call": (("interaction",), ("outputs",)),
    "scene.snap": (("point", "assignTo", "tolerance"), ()), "scene.host": (("point", "typologies", "tolerance", "assignTo"), ("by", "below", "above")), "scene.wires": (("selection", "assignTo"), ()),
    "scene.edgeBlend": (("selection", "shape", "assignTo"), ()),
}
ITEM_FIELDS = {
    "point": (("position",), ()), "label": (("text", "position"), ("values", "tone", "when")), "segment": (("from", "to"), ()), "linear-handle": (("axis", "origin"), ()),
    "box-preview": (("cornerA", "cornerB", "height"), ("yaw",)), "entity-highlight": (("geometryEntityKind", "entityId"), ()), "curve": ((), ()), "mesh": ((), ()),
    "preview": ((), ("previewKind", "params")), "dimension": (("from", "to", "offset", "quantity"), ("value", "precision", "tone")),
    "angle": (("center", "from", "to"), ("sweep", "tone")), "polyline": (("points", "closed", "filled"), ("tone",)), "parts": (("parts",), ("tone", "height")),
    "readout": (("rows",), ()), "snap": (("position", "snapKind"), ()), "markers": (("items",), ()),
    "blend-outline": (("selection", "shape", "size"), ("tone",)), "result": ((), ()),
}
NAMED_KEYS = ("Enter", "RightClick", "Escape", "Backspace", "Tab", "Space")
ITEM_EXPRS = ("position", "from", "to", "origin", "cornerA", "cornerB", "height", "yaw", "entityId", "offset", "value", "tone", "center", "points", "parts", "snapKind", "items", "sweep", "selection", "size")


class Canon:
    def __init__(self, table):
        self.table, self.ids, self.done = table, {}, {}

    def resolve(self, expr):
        seen = set()
        while isinstance(expr, dict) and expr.get("kind") == "definition" and expr.get("name") in self.table and expr["name"] not in seen:
            seen.add(expr["name"])
            expr = self.table[expr["name"]]
        return expr

    def of(self, node):
        if isinstance(node, dict) and node.get("kind") == "definition" and node.get("name") in self.table:
            name = node["name"]
            if name not in self.done:
                self.done[name] = None
                self.done[name] = self.of(self.table[name])
            return self.done[name]
        if isinstance(node, dict) and node.get("kind") != "const":
            key = ("d", tuple(sorted((k, self.of(v)) for k, v in node.items())))
        elif isinstance(node, list):
            key = ("l", tuple(self.of(v) for v in node))
        else:
            key = ("c", json.dumps(node, sort_keys=True))
        return self.ids.setdefault(key, len(self.ids))

    def branches(self, expr):
        expr = self.resolve(expr)
        if isinstance(expr, dict) and expr.get("kind") == "if":
            return [self.of(expr)] + self.branches(expr.get("then")) + self.branches(expr.get("else"))
        return [self.of(expr)]


class Checker:
    def __init__(self, spec, registry):
        self.spec, self.registry, self.errors, self.warnings = spec, registry, [], []
        self.reads, self.writes, self.used_guards = {}, set(), set()
        self.written = {}
        self.canon = Canon({d["name"]: d["value"] for d in spec.get("definitions", []) if isinstance(d, dict) and "name" in d and "value" in d})

    def error(self, path, message):
        self.errors.append(f"{path}: {message}")

    def warn(self, path, message):
        self.warnings.append(f"{path}: {message}")

    def shape(self, node, path, required, optional, common=()):
        if not isinstance(node, dict):
            self.error(path, "expected an object")
            return False
        for name in required:
            if name not in node:
                self.error(path, f"missing {name!r}")
        for name in node:
            if name not in required and name not in optional and name not in common:
                self.error(f"{path}.{name}", "unknown field")
        return all(name in node for name in required)

    def target(self, node, path, write=False):
        if not self.shape(node, path, ("root",), ("segments",)):
            return
        if node["root"] not in ("context", "event", "params", "result"):
            self.error(path, f"unknown root {node['root']!r}")
        first = (node.get("segments") or [{}])[0]
        if node["root"] == "event" and first.get("kind") == "field" and first.get("name") not in EVENT_FIELDS:
            self.error(path, f"unknown event field {first.get('name')!r} (an event carries {', '.join(EVENT_FIELDS)})")
        for i, segment in enumerate(node.get("segments", [])):
            need = {"field": "name", "index": "index"}.get(segment.get("kind"))
            if need is None or need not in segment:
                self.error(f"{path}.segments[{i}]", "expected a field or index segment")
                return
        if node["root"] == "result":
            names = [segment.get("name") for segment in node.get("segments", [])]
            if not names or names[0] not in RESULT_MEMBERS or names[1:] not in ([], *([[lang] for lang in LANGS] if names[0] == "reason" else [])):
                self.error(path, f"result has the members {', '.join(RESULT_MEMBERS)}")
        if write:
            if field_of(node) is None:
                self.error(path, "a written target must be one context field (the engine ignores anything else)")
            else:
                self.writes.add(field_of(node))
        elif node["root"] == "context" and node.get("segments") and node["segments"][0]["kind"] == "field":
            self.reads.setdefault(node["segments"][0]["name"], path)

    def expr(self, node, path, scope=()):
        if not isinstance(node, dict) or "kind" not in node:
            self.error(path, "expected an expression")
            return
        kind = node["kind"]
        if kind not in EXPR_FIELDS:
            self.error(path, f"unknown expression kind {kind!r}")
            return
        if not self.shape(node, path, *EXPR_FIELDS[kind], common=("kind",)):
            return
        text = json.dumps(node, ensure_ascii=False, separators=(",", ":"))
        if len(text) > MAX_REPEATED:
            self.written.setdefault(text, []).append(path)

        def child(name, extra=()):
            self.expr(node[name], f"{path}.{name}", scope + extra)

        def children(name):
            for i, e in enumerate(node[name]):
                self.expr(e, f"{path}.{name}[{i}]", scope)

        if kind == "path":
            self.target({"root": node["root"], "segments": node.get("segments", [])}, path)
        elif kind == "var" and node["name"] not in scope:
            self.error(path, f"variable {node['name']!r} is not bound" + (" (a definition sees no outer variable)" if path.startswith("definitions[") else ""))
        elif kind == "let":
            bound = scope
            for i, binding in enumerate(node["bindings"]):
                self.expr(binding["value"], f"{path}.bindings[{i}].value", bound)
                bound = bound + (binding["name"],)
            self.expr(node["in"], f"{path}.in", bound)
        elif kind in ("exists", "notEmpty"):
            self.target(node["target"], f"{path}.target")
        elif kind in ("all", "any", "fold"):
            children("args")
            if kind == "fold" and node["operation"] not in ("min", "max"):
                self.error(path, f"unknown fold operation {node['operation']!r}")
        elif kind in ("not", "abs"):
            child("arg")
        elif kind == "distance":
            child("a")
            child("b")
        elif kind == "kernel.call":
            self.warn(path, "kernel.call always evaluates to null")
        elif kind == "binop":
            if node["operation"] not in BINOPS:
                self.error(path, f"unknown operator {node['operation']!r}")
            child("left")
            child("right")
        elif kind == "vector":
            for axis in ("x", "y", "z"):
                child(axis)
        elif kind == "if":
            for name in ("condition", "then", "else"):
                child(name)
        elif kind == "list":
            children("items")
        elif kind == "object":
            for name, e in node["fields"].items():
                self.expr(e, f"{path}.fields.{name}", scope)
        elif kind == "sequence":
            child("count")
            child("item", (node["index"],))
        elif kind == "call":
            children("args")
            if node["function"] not in FUNCTIONS:
                self.error(path, f"unknown function {node['function']!r}")
            else:
                low, high, _ = FUNCTIONS[node["function"]]
                if len(node["args"]) < low or (high is not None and len(node["args"]) > high):
                    self.error(path, f"{node['function']} takes {low if high == low else f'at least {low}'} arguments, got {len(node['args'])}")

    def label(self, node, path):
        if not self.shape(node, path, TERMS, ()):
            return
        for term in TERMS:
            for lang in LANGS:
                if not isinstance(node[term], dict) or not str(node[term].get(lang, "")).strip():
                    self.error(f"{path}.{term}.{lang}", "missing text")

    def quantity(self, node, path):
        if node not in QUANTITIES:
            self.error(path, f"unknown quantity {node!r}")

    def tone(self, node, path):
        self.expr(node, path)
        stack = [node]
        while stack:
            current = self.canon.resolve(stack.pop())
            if not isinstance(current, dict):
                continue
            if current.get("kind") == "const" and current.get("value") not in TONES:
                self.error(path, f"unknown tone {current.get('value')!r}")
            if current.get("kind") == "if":
                stack += [current.get("then"), current.get("else")]

    def effect(self, node, path, state):
        mutation = node.get("mutation")
        if mutation not in EFFECT_FIELDS:
            self.error(path, f"unknown effect {mutation!r}")
            return
        if not self.shape(node, path, *EFFECT_FIELDS[mutation], common=("mutation",)):
            return
        if mutation in ("assign", "append"):
            self.target(node["target"], f"{path}.target", write=True)
            self.expr(node["value"], f"{path}.value")
        elif mutation == "clear":
            self.target(node["target"], f"{path}.target", write=True)
        elif mutation == "raise":
            if not any(h["event"] == node["event"] for s in self.spec["machine"]["states"] for h in s.get("on", [])):
                self.error(path, f"raised event {node['event']!r} is handled in no state")
        elif mutation == "kernel.query" and node.get("assignTo"):
            self.target(node["assignTo"], f"{path}.assignTo", write=True)
        elif mutation == "action":
            for name, e in node.get("params", {}).items():
                self.expr(e, f"{path}.params.{name}")
            if node["action"] not in NAMED_ACTIONS:
                self.error(path, f"unknown action {node['action']!r} (the engine ignores it)")
            else:
                self.writes.update(NAMED_ACTIONS[node["action"]][1])
                if "Selection" in node["action"] and "key" in node.get("params", {}):
                    self.error(f"{path}.params.key", "command.addSelection has no keyed form; assign the field directly")
                value = node.get("params", {}).get("field", {}).get("value")
                if isinstance(value, str):
                    self.writes.add(value)
        elif mutation == "interaction.call":
            if self.registry and node["interaction"] not in self.registry:
                self.error(path, f"unknown interaction {node['interaction']!r}")
            for i, output in enumerate(node.get("outputs", [])):
                self.target(output["target"], f"{path}.outputs[{i}].target", write=True)
                self.expr(output["value"], f"{path}.outputs[{i}].value")
            self.writes.update(("faceId", "wireId", "wireIds", "curves"))
        elif mutation in ("scene.wires", "scene.edgeBlend"):
            self.expr(node["selection"], f"{path}.selection")
            self.target(node["assignTo"], f"{path}.assignTo", write=True)
            if mutation == "scene.edgeBlend" and node["shape"] not in BLEND_SHAPES:
                self.error(f"{path}.shape", f"expected one of {', '.join(BLEND_SHAPES)}")
        elif mutation in ("scene.snap", "scene.host"):
            self.expr(node["point"], f"{path}.point")
            self.expr(node["tolerance"], f"{path}.tolerance")
            if "below" in node:
                self.expr(node["below"], f"{path}.below")
            if "above" in node:
                self.expr(node["above"], f"{path}.above")
                if "below" in node:
                    self.error(f"{path}.above", "give either below or above")
            if node.get("by", "footprint") != "footprint":
                self.error(f"{path}.by", "expected footprint")
            self.target(node["assignTo"], f"{path}.assignTo", write=True)
            if mutation == "scene.host" and not (isinstance(node["typologies"], list) and node["typologies"] and all(isinstance(t, str) for t in node["typologies"])):
                self.error(f"{path}.typologies", "expected a non-empty list of typology strings")

    def item(self, node, path):
        kind = node.get("kind")
        if kind not in ITEM_FIELDS:
            self.error(path, f"unknown display item kind {kind!r}")
            return
        if not self.shape(node, path, *ITEM_FIELDS[kind], common=("kind", "id", "role")):
            return
        if "id" not in node:
            self.error(path, "missing 'id'")
        for name in ITEM_EXPRS:
            if name in node and name != "tone":
                self.expr(node[name], f"{path}.{name}")
        if "tone" in node:
            self.tone(node["tone"], f"{path}.tone")
        if "quantity" in node:
            self.quantity(node["quantity"], f"{path}.quantity")
        for name, e in node.get("params", {}).items():
            self.expr(e, f"{path}.params.{name}")
        if kind == "blend-outline" and node["shape"] not in BLEND_SHAPES:
            self.error(f"{path}.shape", f"expected one of {', '.join(BLEND_SHAPES)}")
        if kind == "polyline" and not all(isinstance(node[k], bool) for k in ("closed", "filled")):
            self.error(path, "closed and filled must be booleans")
        if kind == "label":
            self.label(node["text"], f"{path}.text")
            values = node.get("values", {})
            used = set()
            expected = None
            for term in TERMS:
                for lang in LANGS:
                    found = set(PLACEHOLDER.findall(str(node["text"].get(term, {}).get(lang, ""))))
                    used |= found
                    expected = found if expected is None else expected
                    if found != expected:
                        self.error(f"{path}.text.{term}.{lang}", f"placeholders {sorted(found)} differ from {sorted(expected)} of native.en")
            for name in sorted(used - set(values)):
                self.error(f"{path}.text", f"placeholder {{{name}}} has no value")
            for name, value in values.items():
                if name not in used:
                    self.error(f"{path}.values.{name}", "value is never used in the text")
                if self.shape(value, f"{path}.values.{name}", ("value", "quantity"), ("precision",)):
                    self.expr(value["value"], f"{path}.values.{name}.value")
                    self.quantity(value["quantity"], f"{path}.values.{name}.quantity")
        if kind == "readout":
            if not node["rows"]:
                self.error(f"{path}.rows", "a readout needs rows")
            for i, row in enumerate(node["rows"]):
                at = f"{path}.rows[{i}]"
                if self.shape(row, at, ("id", "label", "value", "quantity"), ("precision", "tone")):
                    self.label(row["label"], f"{at}.label")
                    self.expr(row["value"], f"{at}.value")
                    self.quantity(row["quantity"], f"{at}.quantity")
                    if "tone" in row:
                        self.tone(row["tone"], f"{at}.tone")

    def graph(self):
        states = self.spec["machine"]["states"]
        names = [s["name"] for s in states]
        initial = self.spec["machine"]["initial"]
        for name in sorted({n for n in names if names.count(n) > 1}):
            self.error("machine.states", f"duplicate state {name!r}")
        if initial not in names:
            self.error("machine.initial", f"unknown state {initial!r}")
            return
        targets = {s["name"]: {t["target"] for h in s.get("on", []) for t in h.get("transitions", []) if t.get("target")} for s in states}
        seen, stack = set(), [initial]
        while stack:
            current = stack.pop()
            if current in seen:
                continue
            seen.add(current)
            stack += [t for t in targets.get(current, ()) if t in targets]
        for i, state in enumerate(states):
            name, at = state["name"], f"machine.states[{i}] ({state['name']})"
            if name not in seen:
                self.error(at, "unreachable from the initial state")
            handlers = state.get("on", [])
            if state.get("final") or (name == initial and {h["event"] for h in handlers} <= {"start"}):
                continue
            cancels = [t for h in handlers if h["event"] == "cancel" for t in h.get("transitions", [])]
            if not cancels:
                self.error(at, "no cancel transition")
            if name == initial:
                continue
            predecessors = {p for p, to in targets.items() if name in to and p != name}
            back = any(h["event"] in ("back", "undo.pick") for h in handlers) or any(t.get("target") in predecessors for h in handlers for t in h.get("transitions", []))
            if not back:
                self.error(at, f"no way back one step (a back/undo.pick handler or a transition to {sorted(predecessors)})")

    def commit(self):
        commit = self.spec["commit"]
        if not self.shape(commit, "commit", ("operation",), ("when", "fromStates", "repeat", "carry")):
            return
        carry = commit.get("carry", [])
        if not isinstance(commit.get("repeat", False), bool):
            self.expr(commit["repeat"], "commit.repeat")
        if not isinstance(carry, list) or not all(isinstance(f, str) for f in carry):
            self.error("commit.carry", "expected a list of context field names")
        else:
            if "carry" in commit and not commit.get("repeat"):
                self.error("commit.carry", "carry needs repeat: true")
            for i, field in enumerate(carry):
                if field not in self.writes:
                    self.error(f"commit.carry[{i}]", f"context field {field!r} is never written")
        operation = commit["operation"]
        if not self.shape(operation, "commit.operation", ("action",), ("params", "kind")):
            return
        action, params = operation["action"], operation.get("params", {})
        for name, e in params.items():
            self.expr(e, f"commit.operation.params.{name}")
        if action not in KNOWN_ACTIONS and not action.endswith(("From2PointsAndHeight", "FromSurface")):
            self.error("commit.operation.action", f"unknown commit action {action!r}")
        kind = self.canon.resolve(params["resultKind"]).get("value") if action == "command.finish" and "resultKind" in params else None
        if action == "command.finish" and "resultKind" in params and kind not in RESULT_KINDS and kind not in REPLACED_RESULTS:
            self.error("commit.operation.params.resultKind", "unknown result kind")
        if kind in REPLACED_RESULTS:
            self.error("commit.operation.params.resultKind", f"{kind!r} is removed from command.finish; use the commit action {REPLACED_RESULTS[kind]!r}")
        if action in COMMIT_PARAMETERS:
            names = COMMIT_PARAMETERS[action]
            for name in params:
                if name not in names:
                    self.error(f"commit.operation.params.{name}", f"{action} has no parameter {name!r} (it takes {', '.join(names)})")
            for name in names:
                if name not in params and name not in OPTIONAL_PARAMETERS:
                    self.error("commit.operation.params", f"{action} needs {name!r}")
            for name, e in params.items():
                written = self.canon.resolve(e)
                if name in names and isinstance(written, dict) and written.get("kind") == "const":
                    problem = parameter_value(name, written.get("value"), action)[1]
                    if problem:
                        low, high = WHOLE_PARAMETERS.get(name, (WIRE_LISTS.get((action, name), 0), 0))
                        self.error(f"commit.operation.params.{name}", {**REFUSALS, **BLEND_REFUSALS}[problem][0].format(name=name, low=low, high=high))
        sources = commit.get("fromStates", [])
        dangling = all(state_of(self.spec, name) is None for name in sources)
        for i, name in enumerate(sources):
            if state_of(self.spec, name) is None:
                (self.warn if dangling else self.error)(f"commit.fromStates[{i}]", f"unknown state {name!r}" + (" (the engine then commits in any final state)" if dangling else ""))
        if commit.get("when"):
            self.used_guards.add(commit["when"])
        if action not in ("construct.parts", "construct.hosted"):
            return
        required = ("parts", "typology", "attributes") if action == "construct.parts" else ("hostId", "openings", "parts")
        for name in required:
            if name not in params:
                self.error("commit.operation.params", f"{action} needs {name!r}")
        parts = params.get("parts")
        written = self.canon.resolve(parts)
        if parts is None or (written.get("kind") == "list" and not written.get("items")) or (written.get("kind") == "const" and not written.get("value")):
            return
        accepted = set(self.canon.branches(parts))
        common = lambda expr: None if expr is None else self.canon.of(expr)
        shown = [(d["state"], self.canon.of(item["parts"]), common(item.get("height"))) for d in self.spec.get("display", {}).get("states", []) for item in d["items"] if item.get("kind") == "parts" and "parts" in item]
        previewing = {state for state, value, height in shown if value in accepted and height == common(params.get("height"))}
        finals = set(sources) if not dangling else {s["name"] for s in self.spec["machine"]["states"] if s.get("final") or not s.get("on")}
        for state in self.spec["machine"]["states"]:
            if state["name"] not in finals and state["name"] not in previewing and any(t.get("target") in finals for h in state.get("on", []) for t in h.get("transitions", [])):
                self.error(f"display ({state['name']})", "preview not equal to committed parts: a state that commits needs a 'parts' item with the commit.operation.params.parts expression or one of its if branches")
        if not previewing:
            self.error("display", "no 'parts' item previews the committed parts expression")
        openings = params.get("openings")
        if openings and self.canon.of(openings) not in {value for _, value, _ in shown}:
            self.warn("display", "no 'parts' item previews the committed openings")

    def reads_result(self, node, seen=frozenset()):
        if isinstance(node, list):
            return any(self.reads_result(child, seen) for child in node)
        if not isinstance(node, dict) or node.get("kind") == "const":
            return False
        if node.get("root") == "result":
            return True
        name = node.get("name")
        if node.get("kind") == "definition" and name in self.canon.table and name not in seen:
            return self.reads_result(self.canon.table[name], seen | {name})
        return any(self.reads_result(child, seen) for child in node.values())

    def result_stays_shown(self):
        """🔮️ The live result is for display alone: nothing that moves the machine or builds the commit may read it."""
        commit = self.spec["commit"]
        decisive = {"commit.operation.params": commit["operation"].get("params", {}), "commit.repeat": commit.get("repeat"), "machine": self.spec["machine"]}
        used = [t.get("guard") for s in self.spec["machine"]["states"] for h in s.get("on", []) for t in h.get("transitions", [])]
        used += [commit.get("when")] + [row.get("when") for rows in self.spec.get("interaction", {}).values() if isinstance(rows, list) for row in rows if isinstance(row, dict)]
        decisive.update({f"guard {g['name']}": g["expr"] for g in self.spec.get("guards", []) if g["name"] in used})
        for path, node in decisive.items():
            if self.reads_result(list(node.values()) if path == "commit.operation.params" else node):
                self.error(path, "reads the live result, which only the display may")

    def definitions(self):
        rows = self.spec.get("definitions", [])
        if not isinstance(rows, list) or not all(isinstance(r, dict) for r in rows):
            self.error("definitions", "expected a list of {name, value}")
            return
        for path, message in definition_errors(self.spec):
            self.error(path, message)
        names = {r.get("name") for r in rows}
        for i, row in enumerate(rows):
            at = f"definitions[{i}] ({row.get('name')})"
            name = str(row.get("name", ""))
            if len(name) > MAX_NAME:
                self.error(at, f"the name has {len(name)} characters, the limit is {MAX_NAME}")
            numbered = re.fullmatch(r"(.*?\D)(\d+)", name)
            if numbered and int(numbered[2]) >= 2 and any(numbered[1] + tail in names for tail in [""] + [str(n) for n in range(int(numbered[2]))]):
                self.error(at, f"numbered duplicate of {numbered[1]!r}; say what the value means")
            if self.shape(row, at, ("name", "value"), ()):
                self.expr(row["value"], f"{at}.value")
        used = set()
        stack = [name for key, value in self.spec.items() if key != "definitions" for name in references(value)]
        while stack:
            name = stack.pop()
            if name not in used and name in self.canon.table:
                used.add(name)
                stack += list(references(self.canon.table[name]))
        for i, row in enumerate(rows):
            if row.get("name") not in used:
                self.warn(f"definitions[{i}] ({row.get('name')})", "definition is never used")

    def repeats(self):
        reported = []
        for text, paths in sorted(self.written.items(), key=lambda row: -len(row[0])):
            if len(paths) > 1 and not any(text in longer for longer in reported):
                reported.append(text)
                outer = free_variables(json.loads(text))
                if outer:
                    self.warn(paths[0], f"an expression of {len(text)} characters using outer variables {sorted(outer)} is written {len(paths)} times (also at {paths[1]}); merge the places or define the whole enclosing let or sequence")
                else:
                    self.error(paths[0], f"an expression of {len(text)} characters is written {len(paths)} times (also at {paths[1]}); name it in definitions")

    def run(self):
        spec = self.spec
        for name in ("schema", "id", "version", "label", "machine", "commit"):
            if name not in spec:
                self.error("$", f"missing {name!r}")
        for name in spec:
            if name not in TOP_FIELDS:
                self.error(name, "unknown field")
        if self.errors:
            return
        if spec["schema"] != "spatial.interaction":
            self.error("schema", "expected 'spatial.interaction'")
        self.label(spec["label"], "label")
        self.definitions()
        guards = {}
        for i, guard in enumerate(spec.get("guards", [])):
            if self.shape(guard, f"guards[{i}]", ("name", "expr"), ()):
                guards[guard["name"]] = f"guards[{i}]"
                self.expr(guard["expr"], f"guards[{i}].expr")
        names = {s["name"] for s in spec["machine"]["states"]}
        for i, state in enumerate(spec["machine"]["states"]):
            at = f"machine.states[{i}]"
            self.shape(state, at, ("name",), ("final", "on", "selection", "pointerAxis", "release"))
            if "release" in state:
                if state["release"] not in RELEASES:
                    self.error(f"{at}.release", f"state {state['name']!r}: release must be one of {', '.join(RELEASES)}")
                if not any(h["event"] == "pointer.down" for h in state.get("on", [])):
                    self.error(f"{at}.release", f"state {state['name']!r}: release is the next click, so the state needs a 'pointer.down' handler")
            if "pointerAxis" in state and self.shape(state["pointerAxis"], f"{at}.pointerAxis", ("origin", "direction"), ()):
                for key in ("origin", "direction"):
                    self.expr(state["pointerAxis"][key], f"{at}.pointerAxis.{key}")
            if state.get("selection", {}).get("prompt"):
                self.label(state["selection"]["prompt"], f"{at}.selection.prompt")
            keys, events = {}, set()
            finals = set(spec["commit"].get("fromStates", [])) or {s["name"] for s in spec["machine"]["states"] if s.get("final")}
            committing = {h["event"] for h in state.get("on", []) for t in h.get("transitions", []) if t.get("target") in finals}
            by_hand = "confirm" in committing and not any(e in ("pointer.down", "selection.changed") or e.startswith("set.") for e in committing)
            if by_hand and not any(t.get("key") == "f" for h in state.get("on", []) if h["event"] == "confirm" for t in h.get("transitions", [])):
                self.error(f"{at}.on", f"state {state['name']!r}: only 'confirm' commits here, so it needs the finish key 'f'")
            for j, handler in enumerate(state.get("on", [])):
                where = f"{at}.on[{j}]"
                if not self.shape(handler, where, ("event",), ("transitions",)):
                    continue
                if handler["event"] in events:
                    self.error(where, f"second handler for {handler['event']!r} (only the first runs)")
                events.add(handler["event"])
                for k, transition in enumerate(handler.get("transitions", [])):
                    path = f"{where}.transitions[{k}]"
                    self.shape(transition, path, (), ("target", "guard", "transient", "key", "label", "effects"))
                    if transition.get("target") and transition["target"] not in names:
                        self.error(f"{path}.target", f"unknown state {transition['target']!r}")
                    if transition.get("guard"):
                        self.used_guards.add(transition["guard"])
                        if transition["guard"] not in guards:
                            self.error(f"{path}.guard", f"unknown guard {transition['guard']!r}")
                    if transition.get("label"):
                        self.label(transition["label"], f"{path}.label")
                    key = transition.get("key")
                    if key:
                        if len(key) == 1 and (key.isdigit() or key in "-.,"):
                            self.error(f"{path}.key", f"state {state['name']!r}: key {key!r} of {handler['event']!r} starts a value entry")
                        if len(key) != 1 and key not in NAMED_KEYS:
                            self.warn(f"{path}.key", f"{key!r} is not one key")
                        if keys.setdefault(key, handler["event"]) != handler["event"]:
                            self.error(f"{path}.key", f"state {state['name']!r}: key {key!r} is offered for {keys[key]!r} and {handler['event']!r}")
                    for m, effect in enumerate(transition.get("effects", [])):
                        self.effect(effect, f"{path}.effects[{m}]", state["name"])
        self.graph()
        displayed = set()
        for i, row in enumerate(spec.get("display", {}).get("states", [])):
            at = f"display.states[{i}]"
            displayed.add(row["state"])
            if row["state"] not in names:
                self.error(f"{at}.state", f"unknown state {row['state']!r}")
            ids = set()
            for j, item in enumerate(row["items"]):
                self.item(item, f"{at}.items[{j}] ({item.get('id')})")
                if item.get("id") in ids:
                    self.error(f"{at}.items[{j}]", f"duplicate item id {item.get('id')!r}")
                ids.add(item.get("id"))
                if item.get("kind") == "label" and item.get("when"):
                    self.used_guards.add(item["when"])
                    if item.get("role") != "prompt":
                        self.error(f"{at}.items[{j}].when", "only a prompt label takes 'when'")
                    if item["when"] not in guards:
                        self.error(f"{at}.items[{j}].when", f"unknown guard {item['when']!r}")
            prompts = [item for item in row["items"] if item.get("kind") == "label" and item.get("role") == "prompt"]
            plain = [item for item in prompts if not item.get("values")]
            if any(item.get("when") for item in prompts) and (not plain or plain[-1].get("when")):
                self.error(f"{at}.items", f"state {row['state']!r}: conditional prompts need a last prompt without 'when' and without values")
        for state in spec["machine"]["states"]:
            if not state.get("final") and state["name"] != spec["machine"]["initial"] and state["name"] not in displayed:
                self.warn(f"display ({state['name']})", "state shows nothing")
        for kind in ("lengthEntry", "scalarEntry"):
            for i, row in enumerate(spec.get("interaction", {}).get(kind, [])):
                state = state_of(spec, row["state"])
                if state is None:
                    self.error(f"interaction.{kind}[{i}].state", f"unknown state {row['state']!r}")
                elif kind == "scalarEntry" and not any(h["event"] == row["event"] for h in state.get("on", [])):
                    self.error(f"interaction.{kind}[{i}].event", f"state {row['state']!r} does not handle {row['event']!r}")
                if row.get("when"):
                    self.used_guards.add(row["when"])
                    if row["when"] not in guards:
                        self.error(f"interaction.{kind}[{i}].when", f"unknown guard {row['when']!r}")
                self.writes.add(row["field"])
        self.commit()
        self.result_stays_shown()
        self.repeats()
        for name in guards:
            if name not in self.used_guards:
                self.warn(guards[name], f"guard {name!r} is never used")
        for name, path in sorted(self.reads.items()):
            if name not in self.writes:
                self.warn(path, f"context field {name!r} is read but never written")


def run_figures(spec, registry, case):
    """Plays one row of the figure table and returns the messages of the figures that differ from the expected value."""
    scene = case.get("scene", {})
    session = Session(spec, scene, registry)
    session.apply("start", None)
    for step in case["events"]:
        event, payload, _ = parse_step(step)
        if event == "result":
            session.result = step["value"] if isinstance(step, dict) else payload
            continue
        if event == "selection.changed":
            payload = {"targets": [picked_record(scene, t) for t in payload]}
        if isinstance(payload, dict) and "until" in payload:
            for _ in range(10):
                if session.state == payload["until"]:
                    break
                session.apply(event, None)
            if session.state != payload["until"]:
                return [f"case '{case['name']}': {event} never reaches state {payload['until']}, stays in {session.state}"]
            continue
        session.send(event, payload)
    shown = {}
    for _, item in display(session.spec, session.state, session.context, None, session.scene, session.result):
        if not item:
            continue
        if item["kind"] == "readout":
            shown.update({row["id"]: row["value"] for row in item["rows"]})
        elif item["kind"] in ("dimension", "angle"):
            shown[f"{item['kind']}:{item['id']}"] = math.degrees(item["value"]) if item["kind"] == "angle" else item["value"]
        elif item["kind"] == "parts":
            shown[f"volume:{item['id']}"] = sum(part_volume(part) for part in item["parts"])
    shown["state"] = session.state
    if session.can_commit():
        for name, value in session.commit_params().items():
            shown[f"commit:{name}"] = ",".join(str(target_id(row)) for row in value) if isinstance(value, list) else value
    wrong = []
    for name, (expected, tolerance) in case["figures"].items():
        value = shown.get(name)
        fine = abs(value - expected) <= tolerance if is_num(expected) and is_num(value) else value == expected and type(value) is type(expected)
        if not fine:
            wrong.append(f"figure {name} in case '{case['name']}': expected {short(expected)}, shown {short(value)}")
    return wrong


def figure_table():
    found = list(pathlib.Path(__file__).resolve().parents[7].glob("✏️s/*/*cad/*/*cad/*interaction-spec/🧪️tests/🧫️fixtures/🔢️figures/🔣️.json"))
    return json.loads(found[0].read_text(encoding="utf8"))["cases"] if found else []


def schema_errors(files):
    """What the JSON schema refuses, per file, as ajv decides it (node, the repository's locked validator)."""
    here = pathlib.Path(__file__).resolve()
    command = ["node", str(here.with_name("validate-interaction-schema.mjs")), "--json", *(str(file.resolve()) for file in files)]
    done = subprocess.run(command, cwd=here.parents[7], capture_output=True, text=True, encoding="utf8")
    if done.returncode not in (0, 1):
        raise RuntimeError(f"schema validation did not run: {done.stderr.strip()[-400:]}")
    return {pathlib.Path(name): message for name, message in json.loads(done.stdout).items()}


def check(targets):
    files = []
    for target in map(pathlib.Path, targets):
        files += sorted(target.rglob("*interactions/*.json")) or sorted(target.rglob("*.json")) if target.is_dir() else [target]
    failed, graphs, errors, warnings = 0, {}, 0, 0
    table, compared, used = figure_table(), 0, set()
    refused = schema_errors(files)
    for file in files:
        try:
            spec = json.loads(file.read_text(encoding="utf8"))
            checker = Checker(spec, load_registry(file))
            checker.run()
            if file.resolve() in refused:
                checker.error("$", f"schema: {refused[file.resolve()]}")
            size = len(json.dumps(spec, ensure_ascii=False, separators=(",", ":")).encode())
            if size > MAX_BYTES:
                checker.error("$", f"file is {size} bytes as compact JSON, the budget is {MAX_BYTES}")
            rows = [(index, case) for index, case in enumerate(table) if file.name.endswith(case["tool"] + ".json")]
            for index, case in rows:
                used.add(index)
                compared += len(case["figures"])
                try:
                    messages = run_figures(spec, load_registry(file), case)
                except (ValueError, KeyError, TypeError, AttributeError, IndexError) as problem:
                    messages = [f"case '{case['name']}' cannot run: {type(problem).__name__} {problem}"]
                for message in messages:
                    checker.error("$.figures", message)
            graph = json.dumps([[s["name"], sorted(h["event"] for h in s.get("on", []))] for s in spec["machine"]["states"]])
            graphs.setdefault(graph, []).append(file.name)
        except (ValueError, KeyError, TypeError, AttributeError) as problem:
            print(f"{file}\n  ERROR $: {type(problem).__name__} {problem}")
            failed, errors = failed + 1, errors + 1
            continue
        errors, warnings = errors + len(checker.errors), warnings + len(checker.warnings)
        if checker.errors or checker.warnings:
            print(file.name)
            for line in checker.errors:
                print(f"  ERROR {line}")
            for line in checker.warnings:
                print(f"  warning {line}")
        failed += bool(checker.errors)
    for names in graphs.values():
        if len(names) > 1:
            print(f"warning: {len(names)} files share one state graph: {', '.join(names)}")
            warnings += 1
    unrun = sorted({case["tool"] for index, case in enumerate(table) if index not in used})
    if unrun and any(pathlib.Path(target).is_dir() for target in targets):
        print(f"warning: table cases of these tools ran against no checked file: {', '.join(unrun)}")
        warnings += 1
    print(f"compared {compared} figures in {len(used)} of {len(table)} table cases")
    print(f"checked {len(files)} files: {len(files) - failed} pass, {failed} fail, {errors} errors, {warnings} warnings")
    return 1 if failed or not files else 0
#endregion 🔖️Check


def main(argv):
    if argv[:1] == ["--check"] and len(argv) > 1:
        return check(argv[1:])
    if not argv or argv[0].startswith("-"):
        print(__doc__)
        return 2
    options = dict(zip(argv[1::2], argv[2::2]))
    if set(options) - {"--scene", "--script"} or len(argv) % 2 != 1:
        print(__doc__)
        return 2
    load = lambda name, empty: json.loads(pathlib.Path(options[name]).read_text(encoding="utf8")) if name in options else empty
    return simulate(argv[0], load("--scene", {}), load("--script", []))


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
