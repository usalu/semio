"""🐍️ Independent oracle: recomputes every non-error case of the function fixture with Python's `math`, `cmath` and `operator` modules, and checks that every refused case names an unknown kind or function."""
import cmath
import json
import math
import operator
import pathlib

KINDS = {"path", "const", "vector", "if", "list", "object", "sequence", "var", "call", "binop", "abs", "distance", "fold", "all", "any", "exists"}


def real(v):
    if isinstance(v, bool) or not isinstance(v, (int, float)) or not math.isfinite(v):
        raise TypeError("not a number")
    return v


def vector(v):
    if not isinstance(v, list) or len(v) != 3:
        raise TypeError("not a vector")
    return [real(x) for x in v]


def sequence(v):
    if not isinstance(v, list):
        raise TypeError("not a list")
    return v


def index(v):
    if real(v) < 0 or v != int(v):
        raise TypeError("not an index")
    return int(v)


def nearest(value):
    return int(math.copysign(int(abs(value) + 0.5), value))


def plan(v):
    return complex(v[0], v[1])


def outline(points):
    ring = [p for i, p in enumerate(points) if math.dist(p, points[i - 1]) > 1e-6]
    pairs = list(zip(ring, ring[1:] + ring[:1]))
    normal = [math.fsum((a[(k + 1) % 3] - b[(k + 1) % 3]) * (a[(k + 2) % 3] + b[(k + 2) % 3]) for a, b in pairs) for k in range(3)]
    return ring, pairs, normal


def segments_cross(a, b, c, d):
    r, s, q = b - a, d - c, c - a
    denominator = (r.conjugate() * s).imag
    if abs(denominator) <= 1e-12:
        return False
    t, u = (q.conjugate() * s).imag / denominator, (q.conjugate() * r).imag / denominator
    return 1e-9 < t < 1 - 1e-9 and 1e-9 < u < 1 - 1e-9


def defect(points):
    ring, pairs, normal = outline(polygon(points))
    if len(ring) < 3:
        return ""
    if math.hypot(*normal) <= 1e-9:
        edges = [[y - x for x, y in zip(ring[0], p)] for p in ring[1:]]
        normal = max(([a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] for a in edges for b in edges), key=lambda n: math.hypot(*n))
    size = math.hypot(*normal)
    if size <= 1e-9:
        return ""
    centre = [math.fsum(column) / len(ring) for column in zip(*ring)]
    if any(abs(math.fsum((x - c) * n for x, c, n in zip(p, centre, normal))) / size > 1e-4 for p in ring):
        return "nonPlanar"
    axis = max(range(3), key=lambda k: abs(normal[k]))
    flat = [complex(p[(axis + 1) % 3], p[(axis + 2) % 3]) for p in ring]
    n = len(flat)
    crossing = any(segments_cross(flat[i], flat[(i + 1) % n], flat[j], flat[(j + 1) % n]) for i in range(n) for j in range(i + 2, n - (i == 0)))
    return "selfIntersecting" if crossing else ""


def area_of(points):
    if defect(points):
        raise ValueError("no area")
    return math.hypot(*outline(polygon(points))[2]) / 2


def turn(v, angle):
    z = plan(v) * cmath.exp(1j * angle)
    return [z.real, z.imag, v[2]]


def fraction(p, a, b):
    d = [y - x for x, y in zip(a, b)]
    t = math.fsum((q - x) * e for q, x, e in zip(p, a, d)) / math.fsum(e * e for e in d)
    return sorted((0.0, t, 1.0))[1]


def blend(a, b, t):
    return [(1 - t) * x + t * y for x, y in zip(a, b)]


def polygon(points):
    out = [vector(p) for p in sequence(points)]
    if len(out) < 3:
        raise ValueError("not a polygon")
    return out


def fan(points):
    a = plan(points[0])
    return [(a, plan(b), plan(c), ((plan(b) - a).conjugate() * (plan(c) - a)).imag / 2) for b, c in zip(points[1:], points[2:])]


def centroid(points):
    triangles = fan(points)
    area = math.fsum(t[3] for t in triangles)
    z = sum((a + b + c) / 3 * w for a, b, c, w in triangles) / area
    return [z.real, z.imag, math.fsum(p[2] for p in points) / len(points)]


def clamp(v, low, high):
    if real(low) > real(high):
        raise ValueError("inverted")
    return sorted((low, real(v), high))[1]


def snap_to(v, step):
    if real(step) <= 0:
        raise ValueError("step")
    return nearest(real(v) / step) * step


def cross(a, b):
    a, b = vector(a), vector(b)
    return [a[(i + 1) % 3] * b[(i + 2) % 3] - a[(i + 2) % 3] * b[(i + 1) % 3] for i in range(3)]


def normalize(v):
    length = math.hypot(*vector(v))
    return [x / length for x in v]


def angle_between_points(a, b):
    d = plan(vector(b)) - plan(vector(a))
    if abs(d) <= 1e-9:
        raise ValueError("coincident")
    return cmath.phase(d)


def overlapping(openings, start, end, sill, head):
    if not isinstance(openings, list) or any(not {"from", "to", "sill", "head"} <= o.keys() for o in openings):
        return None
    shared = lambda a, b, c, d: max(0.0, min(b, d) - max(a, c))
    return any(shared(o["from"], o["to"], start, end) > 1e-6 and shared(o["sill"], o["head"], sill, head) > 1e-6 for o in openings)


def total(values):
    if not isinstance(values, list) or not all(isinstance(v, (int, float)) and not isinstance(v, bool) for v in values):
        return None
    return math.fsum(values)


def is_real(v):
    return isinstance(v, (int, float)) and not isinstance(v, bool)


def free_starts(openings, length, width, sill, head):
    """Brute force: test the middle of every segment between two boundaries, join the free ones, then check every millimetre."""
    if not all(map(is_real, (length, width, sill, head))) or not isinstance(openings, list):
        return None
    if not all(isinstance(o, dict) and all(is_real(o.get(k)) for k in ("from", "to", "sill", "head")) for o in openings):
        return None
    top = length - width
    if top < -1e-6:
        return []
    top = max(top, 0.0)
    level = [o for o in openings if min(head, o["head"]) - max(sill, o["sill"]) > 1e-6]

    def free(start):
        return all(min(start + width, o["to"]) - max(start, o["from"]) <= 1e-9 for o in level)

    marks = []
    for mark in sorted([0.0, top] + [m for o in level for m in (o["from"] - width, o["to"]) if 0 < m < top]):
        if not marks or mark - marks[-1] > 1e-9:
            marks.append(mark)
    found = []
    for i, mark in enumerate(marks):
        if not free(mark):
            continue
        if found and free((found[-1][1] + mark) / 2) and found[-1][1] == marks[i - 1]:
            found[-1][1] = mark
        else:
            found.append([mark, mark])
    for i in range(int(top * 1000) + 1):
        start = i / 1000
        if any(abs(start - m) < 2e-6 for m in marks):
            continue
        assert free(start) == any(low <= start <= high for low, high in found), (openings, width, start, found)
    return found


def closest_interval(intervals, value):
    if not isinstance(intervals, list) or not is_real(value) or not all(isinstance(i, list) and len(i) == 2 and all(map(is_real, i)) for i in intervals):
        return None
    best = None
    for low, high in sorted(intervals):
        away = abs(min(max(value, low), high) - value)
        if best is None or away < best[0] - 1e-9:
            best = (away, [low, high])
    return best and best[1]


def basis(knots, i, degree, u):
    """The Cox-de Boor recursion, the last non-empty span being closed at the upper end of the domain."""
    if degree == 0:
        end = knots[-degree - 1]
        return 1.0 if knots[i] <= u < knots[i + 1] or (u == end == knots[i + 1] > knots[i]) else 0.0
    out = 0.0
    if knots[i + degree] > knots[i]:
        out += (u - knots[i]) / (knots[i + degree] - knots[i]) * basis(knots, i, degree - 1, u)
    if knots[i + degree + 1] > knots[i + 1]:
        out += (knots[i + degree + 1] - u) / (knots[i + degree + 1] - knots[i + 1]) * basis(knots, i + 1, degree - 1, u)
    return out


def curve(knots, controls, degree, count):
    low, high = knots[degree], knots[len(controls)]
    out = []
    for step in range(count):
        u = low + (high - low) * step / (count - 1)
        if u == high and knots[0] == low:
            out.append([float(x) for x in controls[-1]])
            continue
        weights = [basis(knots, i, degree, u) for i in range(len(controls))]
        out.append([math.fsum(w * p[axis] for w, p in zip(weights, controls)) for axis in range(3)])
    return out


def samples(count):
    if not is_real(count) or count != int(count) or not 2 <= count <= 256:
        raise ValueError("count")
    return int(count)


def control_spline(points, degree, closed, count):
    n = len(sequence(points))
    points = [vector(p) for p in points]
    if not isinstance(closed, bool) or degree not in (1, 2, 3, 4, 5) or n < max(degree + 1, 3 if closed else 2):
        raise ValueError("spline")
    p = int(degree)
    if closed:
        return curve([i - p for i in range(n + 2 * p + 1)], [points[i % n] for i in range(n + p)], p, samples(count))
    inner = [i / (n - p) for i in range(1, n - p)]
    return curve([0] * (p + 1) + inner + [1] * (p + 1), points, p, samples(count))


def through_spline(points, closed, count):
    n = len(sequence(points))
    points = [vector(p) for p in points]
    loop = points + points[:1] if closed else points
    if not isinstance(closed, bool) or n < (3 if closed else 2) or any(math.dist(a, b) <= 1e-9 for a, b in zip(loop, loop[1:])):
        raise ValueError("spline")
    steps = [math.dist(a, b) ** 0.5 for a, b in zip(loop, loop[1:])]
    params = [(n if closed else 1) * math.fsum(steps[:i]) / math.fsum(steps) for i in range(n)]
    p = min(n - 1, 3)
    if closed:
        knots = [i - p for i in range(n + 2 * p + 1)]
    else:
        knots = [0.0] * (p + 1) + [math.fsum(params[j:j + p]) / p for j in range(1, n - p)] + [1.0] * (p + 1)
    matrix = []
    for row, u in enumerate(params):
        if not closed and row == n - 1:
            matrix.append([0.0] * (n - 1) + [1.0])
            continue
        weights = [0.0] * n
        for i in range(n + p if closed else n):
            weights[i % n] += basis(knots, i, p, u)
        matrix.append(weights)
    system = [matrix[i] + points[i] for i in range(n)]
    for col in range(n):
        best = max(range(col, n), key=lambda i: abs(system[i][col]))
        system[col], system[best] = system[best], system[col]
        system[col] = [x / system[col][col] for x in system[col]]
        for i in range(n):
            if i != col:
                system[i] = [a - system[i][col] * b for a, b in zip(system[i], system[col])]
    controls = [row[n:] for row in system]
    for u, point, weights in zip(params, points, matrix):
        assert math.dist([math.fsum(w * c[axis] for w, c in zip(weights, controls)) for axis in range(3)], point) < 1e-9, "the curve misses a point"
    return curve(knots, [controls[i % n] for i in range(n + p)] if closed else controls, p, samples(count))


FUNCTIONS = {
    "sqrt": lambda v: math.sqrt(real(v)),
    "sin": lambda v: math.sin(real(v)),
    "cos": lambda v: math.cos(real(v)),
    "tan": lambda v: math.tan(real(v)),
    "atan2": lambda y, x: cmath.phase(complex(real(x), real(y))),
    "round": lambda v: nearest(real(v)),
    "floor": lambda v: math.floor(real(v)),
    "ceil": lambda v: math.ceil(real(v)),
    "sign": lambda v: (real(v) > 0) - (v < 0),
    "min": lambda *v: min(map(real, v)),
    "max": lambda *v: max(map(real, v)),
    "clamp": clamp,
    "radians": lambda v: real(v) * math.pi / 180,
    "degrees": lambda v: real(v) * 180 / math.pi,
    "snapTo": snap_to,
    "add": lambda a, b: list(map(operator.add, vector(a), vector(b))),
    "sub": lambda a, b: list(map(operator.sub, vector(a), vector(b))),
    "scale": lambda v, s: [x * real(s) for x in vector(v)],
    "dot": lambda a, b: math.fsum(map(operator.mul, vector(a), vector(b))),
    "cross": cross,
    "length": lambda v: math.hypot(*vector(v)),
    "normalize": normalize,
    "distance": lambda a, b: math.dist(vector(a), vector(b)),
    "midpoint": lambda a, b: blend(vector(a), vector(b), 0.5),
    "lerp": lambda a, b, t: blend(vector(a), vector(b), real(t)),
    "component": lambda v, i: vector(v)[index(i)],
    "rotateZ": lambda v, angle: turn(vector(v), real(angle)),
    "perpendicular2d": lambda v: [-vector(v)[1], v[0], 0],
    "projectOnSegment": lambda p, a, b: blend(vector(a), vector(b), fraction(vector(p), a, b)),
    "parameterOnSegment": lambda p, a, b: fraction(vector(p), vector(a), vector(b)),
    "angle2d": angle_between_points,
    "count": lambda v: len(sequence(v)),
    "item": lambda v, i: sequence(v)[index(i)],
    "last": lambda v: sequence(v)[-1],
    "sum": total,
    "freeIntervals": free_starts,
    "nearestInterval": closest_interval,
    "bsplinePoints": control_spline,
    "interpolatedPoints": through_spline,
    "field": lambda value, key: value.get(key) if isinstance(value, dict) else None,
    "flatten": lambda v: sum((x if isinstance(x, list) else [x] for x in sequence(v)), []),
    "polygonArea": area_of,
    "polygonDefect": defect,
    "overlaps": overlapping,
    "polygonPerimeter": lambda p: math.fsum(math.dist(a, b) for a, b in zip(polygon(p), p[1:] + p[:1])),
    "polygonCentroid": lambda p: centroid(polygon(p)),
}


def truth(v):
    return v is not None and v != 0 and v != "" and v != [] and v != {}


def defined(value):
    values = value if isinstance(value, list) else [value]
    if any(isinstance(x, float) and not math.isfinite(x) for x in values):
        return None
    return value


def binop(operation, a, b):
    if operation in ("==", "!="):
        return (a == b) == (operation == "==")
    compare = {">": operator.gt, "<": operator.lt, ">=": operator.ge, "<=": operator.le}
    try:
        real(a), real(b)
    except TypeError:
        return False if operation in compare else None
    if operation in compare:
        return compare[operation](a, b)
    if operation == "/" and b == 0:
        return None
    return {"+": operator.add, "-": operator.sub, "*": operator.mul, "/": operator.truediv}[operation](a, b)


def evaluate(expr, context, event, variables):
    def ev(e, v=variables):
        return evaluate(e, context, event, v)

    kind = expr["kind"]
    try:
        if kind == "const":
            return expr["value"]
        if kind == "var":
            return variables[expr["name"]]
        if kind == "exists":
            current = {"context": context, "event": event}[expr["target"]["root"]]
            for s in expr["target"]["segments"]:
                key = s["name"] if s["kind"] == "field" else s["index"]
                current = current.get(key) if isinstance(current, dict) else current[key] if isinstance(current, list) and isinstance(key, int) and key < len(current) else None
            return current is not None
        if kind == "path":
            current = {"context": context, "event": event}[expr["root"]]
            for s in expr["segments"]:
                current = current[s["name"] if s["kind"] == "field" else s["index"]]
            return current
        if kind == "vector":
            return vector([ev(expr["x"]), ev(expr["y"]), ev(expr["z"])])
        if kind == "if":
            return ev(expr["then"] if truth(ev(expr["condition"])) else expr["else"])
        if kind == "list":
            return list(map(ev, expr["items"]))
        if kind == "object":
            return {k: ev(e) for k, e in expr["fields"].items()}
        if kind == "sequence":
            count = max(0, min(256, math.floor(real(ev(expr["count"])))))
            return [ev(expr["item"], dict(variables, **{expr["index"]: i})) for i in range(count)]
        if kind == "call":
            return defined(FUNCTIONS[expr["function"]](*map(ev, expr["args"])))
        if kind == "binop":
            return binop(expr["operation"], ev(expr["left"]), ev(expr["right"]))
        if kind in ("all", "any"):
            return {"all": all, "any": any}[kind](truth(ev(a)) for a in expr["args"])
        if kind == "abs":
            return abs(real(ev(expr["arg"])))
        if kind == "distance":
            return math.dist(vector(ev(expr["a"])), vector(ev(expr["b"])))
        if kind == "fold":
            return FUNCTIONS[expr["operation"]](*map(ev, expr["args"]))
    except (TypeError, ValueError, KeyError, IndexError, ZeroDivisionError, OverflowError):
        return None
    raise AssertionError(kind)


def close(a, b, tolerance):
    if a is None or b is None or isinstance(a, (str, bool)):
        return type(a) is type(b) and a == b
    if isinstance(a, list):
        return isinstance(b, list) and len(a) == len(b) and all(close(x, y, tolerance) for x, y in zip(a, b))
    if isinstance(a, dict):
        return isinstance(b, dict) and a.keys() == b.keys() and all(close(a[k], b[k], tolerance) for k in a)
    return not isinstance(b, (str, bool)) and math.isclose(a, b, rel_tol=tolerance, abs_tol=tolerance)


def main():
    fixture = json.loads((pathlib.Path(__file__).parent / "🔣️.json").read_text(encoding="utf8"))
    for case in fixture["cases"]:
        expr, expect = case["expr"], case["expect"]
        if expect.get("decodeError"):
            assert expr["kind"] not in KINDS or (expr["kind"] == "call" and expr["function"] not in FUNCTIONS), case["name"]
            continue
        got = evaluate(expr, case.get("context", {}), case.get("event"), {})
        assert close(expect["value"], got, fixture["tolerance"]), (case["name"], got)
    print(f"{len(fixture['cases'])} cases agree")


if __name__ == "__main__":
    main()
