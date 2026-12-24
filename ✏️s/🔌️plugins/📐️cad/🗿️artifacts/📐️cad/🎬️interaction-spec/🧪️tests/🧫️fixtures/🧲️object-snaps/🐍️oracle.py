"""🐍️ Independent oracle: recomputes every object snap in the complex plane."""
import cmath
import json
import math
import pathlib

RANKS = ("endpoint", "intersection", "midpoint", "center", "quadrant", "perpendicular", "tangent", "edge", "nearest")


def flat(p):
    return complex(p[0], p[1])


def foot(p, a, b):
    t = ((p - a) * (b - a).conjugate()).real / abs(b - a) ** 2
    return t, a + (b - a) * t


def clamped(p, a, b):
    return a + (b - a) * min(1.0, max(0.0, foot(p, a, b)[0]))


def covered(arc, q):
    turn = math.degrees(cmath.phase(q - flat(arc["center"]))) - arc["start"]
    return turn % 360 <= arc["sweep"] + 1e-7 or turn % 360 >= 360 - 1e-7


def on_circle(arc, angle):
    return flat(arc["center"]) + cmath.rect(arc["radius"], angle)


def line_line(a, b):
    d, e = a[1] - a[0], b[1] - b[0]
    cross = (d.conjugate() * e).imag
    if abs(cross) < 1e-12:
        return []
    s = ((b[0] - a[0]).conjugate() * e).imag / cross
    t = ((b[0] - a[0]).conjugate() * d).imag / cross
    return [a[0] + d * s] if -1e-9 <= s <= 1 + 1e-9 and -1e-9 <= t <= 1 + 1e-9 else []


def line_arc(line, arc):
    a, d, c = line[0], line[1] - line[0], flat(arc["center"])
    qa, qb, qc = abs(d) ** 2, 2 * ((a - c).conjugate() * d).real, abs(a - c) ** 2 - arc["radius"] ** 2
    root = qb * qb - 4 * qa * qc
    if root < 0:
        return []
    stops = [(-qb + sign * math.sqrt(root)) / (2 * qa) for sign in (1, -1)]
    return [a + d * s for s in stops if -1e-9 <= s <= 1 + 1e-9 and covered(arc, a + d * s)]


def arc_arc(a, b):
    c, o = flat(a["center"]), flat(b["center"])
    gap = abs(o - c)
    if gap == 0 or gap > a["radius"] + b["radius"] or gap < abs(a["radius"] - b["radius"]):
        return []
    spread = math.acos((gap ** 2 + a["radius"] ** 2 - b["radius"] ** 2) / (2 * gap * a["radius"]))
    points = [on_circle(a, cmath.phase(o - c) + sign * spread) for sign in (1, -1)]
    return [q for q in points if covered(a, q) and covered(b, q)]


def candidates(objects, p, source):
    for order, obj in enumerate(objects):
        if "line" in obj:
            a, b = map(flat, obj["line"])
            yield "endpoint", a, order
            yield "endpoint", b, order
            yield "midpoint", (a + b) / 2, order
            yield "edge", clamped(p, a, b), order
            if source is not None:
                t, q = foot(source, a, b)
                if 0 < t < 1 and abs(q - source) > 1e-6:
                    yield "perpendicular", q, order
        else:
            arc, c = obj["arc"], flat(obj["arc"]["center"])
            start, sweep = math.radians(arc["start"]), math.radians(arc["sweep"])
            yield "endpoint", on_circle(arc, start), order
            yield "endpoint", on_circle(arc, start + sweep), order
            yield "midpoint", on_circle(arc, start + sweep / 2), order
            yield "center", c, order
            for quarter in range(4):
                q = on_circle(arc, quarter * math.pi / 2)
                if covered(arc, q):
                    yield "quadrant", q, order
            q = on_circle(arc, cmath.phase(p - c))
            if covered(arc, q):
                yield "nearest", q, order
            if source is not None:
                base = cmath.phase(source - c)
                for q in (on_circle(arc, base), on_circle(arc, base + math.pi)):
                    if covered(arc, q):
                        yield "perpendicular", q, order
                if abs(source - c) > arc["radius"]:
                    spread = math.acos(arc["radius"] / abs(source - c))
                    for q in (on_circle(arc, base + spread), on_circle(arc, base - spread)):
                        if covered(arc, q):
                            yield "tangent", q, order
        for other_order, other in enumerate(objects[order + 1:], order + 1):
            if "line" in obj and "line" in other:
                cuts = line_line(list(map(flat, obj["line"])), list(map(flat, other["line"])))
            elif "line" in obj:
                cuts = line_arc(list(map(flat, obj["line"])), other["arc"])
            elif "line" in other:
                cuts = line_arc(list(map(flat, other["line"])), obj["arc"])
            else:
                cuts = arc_arc(obj["arc"], other["arc"])
            for q in cuts:
                yield "intersection", q, order


def snap(objects, case, reach):
    p, off = flat(case["point"]), case.get("off", [])
    source = flat(case["from"]) if "from" in case else None
    hits = [(RANKS.index(kind), round(abs(q - p), 9), order, kind, q) for kind, q, order in candidates(objects, p, source) if kind not in off and abs(q - p) <= reach + 1e-9]
    if not hits:
        return {"point": case["point"], "kind": "none", "id": None}
    _, _, order, kind, q = min(hits, key=lambda hit: hit[:3])
    return {"point": [q.real, q.imag, 0], "kind": kind, "id": objects[order]["id"]}


def main():
    fixture = json.loads((pathlib.Path(__file__).parent / "🔣️.json").read_text(encoding="utf8"))
    wrong = []
    for case in fixture["cases"]:
        want, got = case["expect"], snap(fixture["objects"], case, fixture["reach"])
        if (got["kind"], got["id"]) != (want["kind"], want["id"]) or math.dist(got["point"], want["point"]) > fixture["tolerance"]:
            wrong.append((case["name"], got))
    assert not wrong, wrong
    print(f"{len(fixture['cases'])} cases agree")


if __name__ == "__main__":
    main()
