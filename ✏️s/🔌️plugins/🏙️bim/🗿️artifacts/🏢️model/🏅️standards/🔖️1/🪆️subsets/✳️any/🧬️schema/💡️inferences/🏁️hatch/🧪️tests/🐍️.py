"""🔮️ Oracle of the hatch fill: lays every dash over the whole bounding box, then cuts it with the polygon.

Cuts with Shapely when it is importable, else with its own segment/edge intersection and ray casting. Checks the
library against the schema and every fixture expectation; `--write` records the expectations. Run with `python3 -I`.
"""

import json
import math
import sys
from pathlib import Path

try:
    from shapely.geometry import LineString, Point, Polygon
except ImportError:
    LineString = None

HERE = Path(__file__).resolve().parent
EPS = 1e-9


def check(value, schema, root, path):
    if "$ref" in schema:
        return check(value, root["$defs"][schema["$ref"].rsplit("/", 1)[1]], root, path)
    if "enum" in schema:
        assert value in schema["enum"], path
    kinds = {"object": dict, "array": list, "string": str, "number": (int, float), "boolean": bool}
    if "type" in schema:
        assert isinstance(value, kinds[schema["type"]]), path
    if isinstance(value, dict):
        properties = schema.get("properties", {})
        assert set(schema.get("required", [])) <= set(value) <= set(properties), path
        for key, item in value.items():
            check(item, properties[key], root, f"{path}.{key}")
    if isinstance(value, list):
        assert schema.get("minItems", 0) <= len(value) <= schema.get("maxItems", len(value)), path
        for i, item in enumerate(value):
            check(item, schema["items"], root, f"{path}[{i}]")
    if isinstance(value, str):
        assert len(value) >= schema.get("minLength", 0), path
    if "exclusiveMinimum" in schema:
        assert value > schema["exclusiveMinimum"], path


def turn(p, degrees):
    a = math.radians(degrees)
    return (p[0] * math.cos(a) - p[1] * math.sin(a), p[0] * math.sin(a) + p[1] * math.cos(a))


def edges(rings):
    return [(ring[i - 1], ring[i]) for ring in rings for i in range(len(ring))]


def inside(p, rings):
    for a, b in edges(rings):
        dx, dy = b[0] - a[0], b[1] - a[1]
        t = max(0.0, min(1.0, ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (dx * dx + dy * dy)))
        if math.hypot(a[0] + t * dx - p[0], a[1] + t * dy - p[1]) <= 1e-11:
            return True
    hits = sum(
        1
        for a, b in edges(rings)
        if (a[0] > p[0]) != (b[0] > p[0]) and a[1] + (p[0] - a[0]) / (b[0] - a[0]) * (b[1] - a[1]) > p[1]
    )
    return hits % 2 == 1


def even_odd(rings):
    region = Polygon()
    for ring in rings:
        region = region.symmetric_difference(Polygon(ring))
    return region


def cut(a, b, rings):
    """Lengths of the connected pieces of segment ab inside the rings."""
    if LineString is not None:
        hit = LineString([a, b]).intersection(even_odd(rings))
        return [g.length for g in getattr(hit, "geoms", [hit]) if g.length > EPS]
    rx, ry = b[0] - a[0], b[1] - a[1]
    cuts = {0.0, 1.0}
    for c, d in edges(rings):
        sx, sy = d[0] - c[0], d[1] - c[1]
        cross = rx * sy - ry * sx
        if abs(cross) > 1e-15:
            t = ((c[0] - a[0]) * sy - (c[1] - a[1]) * sx) / cross
            u = ((c[0] - a[0]) * ry - (c[1] - a[1]) * rx) / cross
            if 0 <= t <= 1 and -EPS <= u <= 1 + EPS:
                cuts.add(t)
    ordered = sorted(cuts)
    pieces, run = [], 0.0
    for lo, hi in zip(ordered, ordered[1:]):
        mid = (lo + hi) / 2
        if inside((a[0] + mid * rx, a[1] + mid * ry), rings):
            run += (hi - lo) * math.hypot(rx, ry)
        else:
            pieces.append(run)
            run = 0.0
    pieces.append(run)
    return [p for p in pieces if p > EPS]


def fill(pattern, rings, placement):
    scale, origin = placement["scale"], placement["origin"]
    local = [[turn(((x - origin[0]) / scale, (y - origin[1]) / scale), -placement["angle"]) for x, y in ring] for ring in rings]
    count, total = 0, 0.0
    for family in [] if pattern["solid"] else pattern["families"]:
        u = turn((1.0, 0.0), family["angle"])
        n = (-u[1], u[0])
        o = family["origin"]
        rel = [(x - o[0], y - o[1]) for ring in local for x, y in ring]
        ts = [x * n[0] + y * n[1] for x, y in rel]
        ss = [x * u[0] + y * u[1] for x, y in rel]
        if not rel:
            continue
        lo, hi = min(ss) - 1.0, max(ss) + 1.0
        spacing, dashes = family["spacing"], family["dashes"]
        period = sum(abs(d) for d in dashes)
        for k in range(math.floor(min(ts) / spacing) - 1, math.ceil(max(ts) / spacing) + 2):
            t = k * spacing + EPS

            def at(s):
                return (o[0] + s * u[0] + t * n[0], o[1] + s * u[1] + t * n[1])

            strokes = []
            if not dashes:
                strokes.append((lo, hi))
            else:
                start = k * family["shift"]
                m = math.floor((lo - start) / period) - 1
                while start + m * period <= hi:
                    s = start + m * period
                    for d in dashes:
                        if d >= 0:
                            strokes.append((s, s + d))
                        s += abs(d)
                    m += 1
            for s0, s1 in strokes:
                if s0 == s1:
                    count += 1 if inside(at(s0), local) else 0
                    continue
                for piece in cut(at(s0), at(s1), local):
                    count += 1
                    total += piece * scale
    return count, total


def main():
    root = HERE.parent
    schema = json.loads((root / "🔣️.json").read_text("utf-8"))
    library = json.loads((root / "📚️library" / "🔣️.json").read_text("utf-8"))
    check(library, schema, schema, "library")
    patterns = {p["id"]: p for p in library["patterns"]}
    path = HERE / "🧫️fixtures" / "🔣️.json"
    fixtures = json.loads(path.read_text("utf-8"))
    failures = 0
    for case in fixtures["cases"]:
        count, total = fill(patterns[case["pattern"]], case["rings"], case["placement"])
        capped = count > case["cap"]
        actual = {"segments": min(count, case["cap"]), "length": None if capped else round(total, 9), "capped": capped}
        if "--write" in sys.argv:
            case["expected"] = actual
            continue
        expected = case["expected"]
        same = expected["segments"] == actual["segments"] and expected["capped"] == actual["capped"]
        if same and not capped:
            same = abs(expected["length"] - total) <= 1e-6 * max(total, 1.0)
        if not same:
            failures += 1
            print(f"FAIL {case['id']}: expected {expected}, got {actual}")
    if "--write" in sys.argv:
        path.write_text(json.dumps(fixtures, indent=1, ensure_ascii=False) + "\n", "utf-8")
    print(f"{'shapely' if LineString else 'stdlib (Shapely missing)'}: {len(fixtures['cases'])} cases, {failures} failures")
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()
