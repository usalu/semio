"""🐍️ Independent oracle: recomputes every scene.snap and scene.host case in the complex plane."""
import cmath
import json
import math
import pathlib

RANKS = ("endpoint", "intersection", "midpoint", "center", "edge")


ROUND = {"building.building.column": "cylinder", "structure.structure.reinforcedconcretecolumn": "cylinder", "aec.building.column": "cylinder", "spatial.shape.solid.cylinder": "cylinder", "spatial.shape.solid.sphere": "sphere", "spatial.shape.entity.anchor": "sphere"}


def framed(obj):
    """The same solid framed at its minimum corner: a cylinder's origin lies at the base of its axis, a sphere's at its centre."""
    body = ROUND.get(obj.get("typology"))
    if body is None or "points" in obj:
        return obj
    w, d, h = obj["extent"]
    radius = max(w, d) / 2 if body == "cylinder" else max(w, d, h) / 2
    z = complex(obj["origin"][0], obj["origin"][1]) - complex(radius, radius) * cmath.exp(1j * obj.get("yaw", 0))
    low = obj["origin"][2] - (radius if body == "sphere" else 0)
    return {**obj, "origin": [z.real, z.imag, low], "extent": [2 * radius, 2 * radius, h if body == "cylinder" else 2 * radius]}


def corner(obj, x, y):
    o = obj["origin"]
    z = complex(o[0], o[1]) + complex(x, y) * cmath.exp(1j * obj.get("yaw", 0))
    return (z, o[2])


def axis(obj):
    w, d, height = obj["extent"]
    if d > w:
        return corner(obj, w / 2, 0), corner(obj, w / 2, d), w, height
    return corner(obj, 0, d / 2), corner(obj, w, d / 2), d, height


def between(a, b, t):
    return (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t)


def span(a, b):
    return math.hypot(abs(a[0] - b[0]), a[1] - b[1])


def foot(p, a, b):
    d, dz = b[0] - a[0], b[1] - a[1]
    t = (((p[0] - a[0]) * d.conjugate()).real + (p[1] - a[1]) * dz) / (abs(d) ** 2 + dz * dz)
    return min(1.0, max(0.0, t))


def features(obj):
    if "points" in obj:
        points = [(complex(p[0], p[1]), p[2]) for p in obj["points"]]
        segments = list(zip(points, points[1:]))
        return {"endpoint": points, "midpoint": [between(a, b, 0.5) for a, b in segments], "center": []}, segments
    w, d, _ = obj["extent"]
    ring = [corner(obj, x, y) for x, y in ((0, 0), (w, 0), (w, d), (0, d))]
    edges = list(zip(ring, ring[1:] + ring[:1]))
    start, end = axis(obj)[:2]
    return {"endpoint": ring + [start, end], "midpoint": [between(a, b, 0.5) for a, b in edges], "center": [between(ring[0], ring[2], 0.5)]}, edges + [(start, end)]


def crossing(first, second):
    (a, az), (b, bz), (c, cz), (d, dz) = *first, *second
    u, v, w = [b.real - a.real, b.imag - a.imag, bz - az], [d.real - c.real, d.imag - c.imag, dz - cz], [a.real - c.real, a.imag - c.imag, az - cz]
    dot = lambda x, y: sum(i * j for i, j in zip(x, y))
    denominator = dot(u, u) * dot(v, v) - dot(u, v) ** 2
    if denominator <= 1e-9 * dot(u, u) * dot(v, v):
        return []
    s = (dot(u, v) * dot(v, w) - dot(v, v) * dot(u, w)) / denominator
    t = (dot(u, u) * dot(v, w) - dot(u, v) * dot(u, w)) / denominator
    if not (-1e-6 <= s <= 1 + 1e-6 and -1e-6 <= t <= 1 + 1e-6) or math.dist([w[i] + s * u[i] for i in range(3)], [t * v[i] for i in range(3)]) > 1e-6:
        return []
    return [between(first[0], first[1], s)]


def xyz(p):
    return [p[0].real, p[0].imag, p[1]]


def snap(scene, point, tolerance):
    if tolerance is None or len(point) != 3:
        return None
    p = (complex(point[0], point[1]), point[2])
    hits, drawn = [], []
    for order, obj in enumerate(scene["objects"]):
        named, segments = features(obj)
        drawn += [(order, obj["id"], segment) for segment in segments]
        named["edge"] = [between(a, b, foot(p, a, b)) for a, b in segments]
        for kind in named:
            rank = RANKS.index(kind)
            hits += [(rank, round(span(p, q), 9), order, xyz(q), kind, obj["id"]) for q in named[kind] if span(p, q) <= tolerance + 1e-9]
    for index, (order, name, first) in enumerate(drawn):
        for _, _, second in drawn[index + 1:]:
            hits += [(RANKS.index("intersection"), round(span(p, q), 9), order, xyz(q), "intersection", name) for q in crossing(first, second) if span(p, q) <= tolerance + 1e-9]
    if hits:
        best = min(hits, key=lambda h: h[:3])
        return {"point": best[3], "kind": best[4], "id": best[5]}
    grid = scene.get("grid")
    if grid:
        on = [math.floor(point[0] / grid + 0.5) * grid, math.floor(point[1] / grid + 0.5) * grid, point[2]]
        if math.dist(on, point) <= tolerance:
            return {"point": on, "kind": "grid", "id": None}
    return {"point": point, "kind": "none", "id": None}


def rectangle_gap(point, start, end, thickness):
    length = abs(end[0] - start[0])
    local = (complex(point[0], point[1]) - start[0]) / ((end[0] - start[0]) / length)
    return abs(complex(max(-local.real, 0.0, local.real - length), max(abs(local.imag) - thickness / 2, 0.0)))


def host(scene, point, typologies, tolerance, by=None, below=None, above=None):
    if tolerance is None:
        return None
    hits = []
    for order, obj in enumerate(scene["objects"]):
        if "points" in obj or obj["typology"] not in typologies:
            continue
        start, end, thickness, height = axis(obj)
        p = (complex(point[0], point[1]), start[1])
        t = foot(p, start, end)
        on = between(start, end, t)
        gap = rectangle_gap(point, start, end, thickness) if by == "footprint" else span(p, on)
        base = start[1]
        if above is not None and base < above - 1e-9:
            continue
        level = (0, base) if above is not None else (0, 0) if below is None else (0, -base) if base <= below + 1e-9 else (1, base)
        if gap <= tolerance + 1e-9:
            found = {"id": obj["id"], "typology": obj["typology"], "start": xyz(start), "end": xyz(end), "thickness": thickness, "height": height, "base": start[1], "parameter": t, "point": xyz(on), "yaw": cmath.phase(end[0] - start[0])}
            length = abs(end[0] - start[0])
            found["openings"] = [{"from": o["from"] * length, "to": o["to"] * length, "sill": o["sill"] * height, "head": o["head"] * height} for o in obj.get("openings", [])]
            hits.append(((level, round(gap, 9), order), found))
    return min(hits, key=lambda hit: hit[0])[1] if hits else None


def close(a, b, tolerance):
    if isinstance(a, dict):
        return isinstance(b, dict) and a.keys() == b.keys() and all(close(a[k], b[k], tolerance) for k in a)
    if isinstance(a, list):
        return isinstance(b, list) and len(a) == len(b) and all(close(x, y, tolerance) for x, y in zip(a, b))
    if isinstance(a, (int, float)):
        return isinstance(b, (int, float)) and math.isclose(a, b, rel_tol=tolerance, abs_tol=tolerance)
    return a == b


def main():
    fixture = json.loads((pathlib.Path(__file__).parent / "🔣️.json").read_text(encoding="utf8"))
    for case in fixture["cases"]:
        effect, scene = case["effect"], fixture["scenes"][case["scene"]]
        scene = {**scene, "objects": [framed(obj) for obj in scene["objects"]]}
        point, tolerance = effect["point"]["value"], effect["tolerance"]["value"]
        got = snap(scene, point, tolerance) if effect["mutation"] == "scene.snap" else host(scene, point, effect["typologies"], tolerance, effect.get("by"), *(effect[k]["value"] if k in effect else None for k in ("below", "above")))
        axis = case.get("pointerAxis")
        if axis and got:
            (o, d), p = (axis["origin"], axis["direction"]), got["point"]
            share = sum((p[i] - o[i]) * d[i] for i in range(3)) / sum(v * v for v in d)
            got = {**got, "point": [o[i] + share * d[i] for i in range(3)]}
        assert close(case["expect"]["result"], got, fixture["tolerance"]), (case["name"], got)
    print(f"{len(fixture['cases'])} cases agree")


if __name__ == "__main__":
    main()
