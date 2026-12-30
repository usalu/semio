"""〰️ Measures the pipes of finished houses, not their construction: kinks, tightness and evenness of every bend, a constant diameter, and what each end meets (`python3 pipes.py <house.json>…`, stdlib only)."""
import json
import math
import sys

import shell
import ties

TOUCH = 0.03
"""📏️ Largest gap between an end and what holds it, metres."""


def turned(p, transform):
    """🔄️ A point after the rotation (quaternion x, y, z, w) and the shift of a solid."""
    x, y, z = p
    qx, qy, qz, qw = (transform or {}).get("rotation") or (0, 0, 0, 1)
    tx, ty, tz = 2 * (qy * z - qz * y), 2 * (qz * x - qx * z), 2 * (qx * y - qy * x)
    mx, my, mz = (transform or {}).get("translation") or (0, 0, 0)
    return x + qw * tx + qy * tz - qz * ty + mx, y + qw * ty + qz * tx - qx * tz + my, z + qw * tz + qx * ty - qy * tx + mz


def corners(solid):
    """🧊️ Points that bound a solid in the frame of its bone."""
    if solid["kind"] == "box":
        a, b, c = (v / 2 for v in solid["size"])
        raw = [(x, y, z) for x in (-a, a) for y in (-b, b) for z in (-c, c)]
    elif solid["kind"] == "extrude":
        place = {"xy": lambda u, v, w: (u, v, w), "yz": lambda u, v, w: (w, u, v), "zx": lambda u, v, w: (v, w, u)}[solid["plane"]]
        raw = [place(*p, w) for p in solid["profile"] for w in (solid["from"], solid["to"])]
    elif solid["kind"] == "loft":
        raw = [tuple(c + d for c, d in zip(s["at"], (e, e, e))) for s in solid["sections"] for e in (-s["rx"], s["rx"])]
    elif solid["kind"] == "polyhedron":
        raw = solid.get("vertices") or solid.get("points") or []
    else:
        return []
    return [turned(p, solid.get("transform")) for p in raw]


def bends(line):
    """⤴️ The bends of a centre line, each as (turn, radius) at its points; a straight piece longer than twice its neighbour ends a bend, and the radius goes by the shorter piece."""
    out, last = [], None
    for a, b, c in zip(line, line[1:], line[2:]):
        u, v = math.dist(a, b), math.dist(b, c)
        turn = math.acos(max(-1.0, min(1.0, sum((q - p) * (s - q) for p, q, s in zip(a, b, c)) / (u * v))))
        if turn < 1e-3:
            last = None
            continue
        if last is None or u > 2 * v:
            out.append([])
        out[-1].append((turn, min(u, v) / turn))
        last = None if v > 2 * u else turn
    return out


def gap(point, asset, own, bone):
    """🤝️ The solid nearest to the end of a pipe and its distance, metres, measured to the bounds of the solid."""
    lean = math.radians(next(b for b in asset["rig"]["bones"] if b["id"] == bone).get("angleDeg", 0))
    x, y, z = point
    here = tuple(p + o for p, o in zip((x * math.cos(lean) - y * math.sin(lean), x * math.sin(lean) + y * math.cos(lean), z), ties.origin(asset, bone)))
    best = (9.9, "nothing")
    for s in asset["volumes"]["50"]["body"]:
        if s["id"] == own or not (found := corners(s)):
            continue
        at = ties.origin(asset, s["bone"])
        for n in range((s.get("repeat") or {}).get("count", 1)):
            step = [n * v for v in (s.get("repeat") or {}).get("translation", (0, 0, 0))]
            low, high = ([f(p[k] for p in found) + at[k] + step[k] for k in range(3)] for f in (min, max))
            best = min(best, (round(math.dist(here, [min(max(h, a), b) for h, a, b in zip(here, low, high)]), 4), s["id"]))
    return best


def pipes(body):
    """〰️ The bent pipes among the solids of a scale: capped lofts of one round section with at least three pieces; the thin handrails of the stairs, held by brackets, are left out."""
    return [s for s in body if s["kind"] == "loft" and len(s["sections"]) > 3 and "steel" in s["material"] and "handrail" not in s["id"] and max(p["rx"] for p in s["sections"]) < 0.3 and "plate" not in s["id"]]


def measure(asset, scale, solid):
    """📐️ One pipe: line of the table and its faults."""
    parts = solid["sections"]
    line = [turned(p["at"], solid.get("transform")) for p in parts]
    line = [p for n, p in enumerate(line) if n == 0 or math.dist(p, line[n - 1]) > 1e-6]
    d = 2 * parts[0]["rx"]
    found = bends(line)
    inner = [[r for _, r in b[1:-1]] or [r for _, r in b] for b in found]
    sharp = max((t for b in found for t, _ in b), default=0)
    tight = min((r for b in inner for r in b), default=math.inf)
    faults = [] if scale in ("200", "500") else shell.pipe_faults(line, d)
    if max(max(p["rx"], p["ry"]) for p in parts) - min(min(p["rx"], p["ry"]) for p in parts) > 1e-3:
        faults.append("diameter changes")
    ends = [gap(line[k], asset, solid["id"], solid["bone"]) for k in (0, -1)] if scale == "50" else []
    faults += [f"end {g:.3f} m from {name}" for g, name in ends if g > TOUCH + d / 2]
    return dict(bends=len(found), sharp=math.degrees(sharp), tight=tight / d, radii=[(round(min(b), 2), round(max(b), 2)) for b in inner], ends=ends, faults=faults)


if __name__ == "__main__":
    bad = 0
    for file in sys.argv[1:]:
        asset = json.load(open(file, encoding="utf-8"))["asset"]
        for scale in ("50", "100", "200", "500"):
            for solid in pipes(asset["volumes"][scale]["body"]):
                m = measure(asset, scale, solid)
                bad += len(m["faults"])
                print(asset["id"], "1:" + scale, solid["id"], f"{m['bends']} bends, sharpest {m['sharp']:.1f} deg, tightest {m['tight']:.1f} d", m["radii"][:6], m["ends"], m["faults"] or "ok")
    print("faults", bad)
    sys.exit(1 if bad else 0)
