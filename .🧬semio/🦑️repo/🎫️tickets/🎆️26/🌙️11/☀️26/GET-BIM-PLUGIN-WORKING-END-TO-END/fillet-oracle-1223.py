"""🪃️ Independent check of the fillet fixture: the centre is the meeting of the two lines offset by the radius towards each other, the touches are its feet on the lines, the bulge is the sagitta over half the chord. Shapely (buffer-free, only intersection and projection) is used when installed, plain vector algebra otherwise. Run: python3 -I fillet-oracle-1223.py <fixture.json>"""
import json, math, sys

try:
    from shapely.geometry import LineString, Point
except ImportError:
    LineString = None

def unit(v):
    n = math.hypot(*v)
    return (v[0] / n, v[1] / n)

def meet(p, d, q, e):
    if LineString:
        hit = LineString([(p[0] - 100 * d[0], p[1] - 100 * d[1]), (p[0] + 100 * d[0], p[1] + 100 * d[1])]).intersection(LineString([(q[0] - 100 * e[0], q[1] - 100 * e[1]), (q[0] + 100 * e[0], q[1] + 100 * e[1])]))
        return (hit.x, hit.y)
    det = d[0] * e[1] - d[1] * e[0]
    t = ((q[0] - p[0]) * e[1] - (q[1] - p[1]) * e[0]) / det
    return (p[0] + t * d[0], p[1] + t * d[1])

def foot(c, p, d):
    if LineString:
        line = LineString([(p[0] - 100 * d[0], p[1] - 100 * d[1]), (p[0] + 100 * d[0], p[1] + 100 * d[1])])
        hit = line.interpolate(line.project(Point(c)))
        return (hit.x, hit.y)
    t = (c[0] - p[0]) * d[0] + (c[1] - p[1]) * d[1]
    return (p[0] + t * d[0], p[1] + t * d[1])

def fillet(case):
    (a0, a1), (b0, b1) = case["members"]
    d, e = unit((a1[0] - a0[0], a1[1] - a0[1])), unit((b1[0] - b0[0], b1[1] - b0[1]))
    if abs(d[0] * e[1] - d[1] * e[0]) < 1e-9:
        return {"code": "bim.fillet.parallel"}
    x = meet(a0, d, b0, e)
    out = []
    for (p0, p1), dirn, press in zip(case["members"], (d, e), case["press"]):
        s = math.copysign(1, (press[0] - x[0]) * dirn[0] + (press[1] - x[1]) * dirn[1])
        u = (dirn[0] * s, dirn[1] * s)
        far = max((p0, p1), key=lambda p: (p[0] - x[0]) * u[0] + (p[1] - x[1]) * u[1])
        out.append((u, far, far is p1, (far[0] - x[0]) * u[0] + (far[1] - x[1]) * u[1]))
    (u, fa, ea, ra), (v, fb, eb, rb) = out
    half = math.acos(u[0] * v[0] + u[1] * v[1]) / 2
    r = case["radius"]
    largest = (min(ra, rb) - 1e-3) * math.tan(half)
    if r > largest:
        return {"code": "bim.fillet.radius", "largest": largest}
    normals = []
    for own, other in ((u, v), (v, u)):
        n = (-own[1], own[0])
        normals.append(n if n[0] * other[0] + n[1] * other[1] > 0 else (-n[0], -n[1]))
    centre = meet((x[0] + r * normals[0][0], x[1] + r * normals[0][1]), u, (x[0] + r * normals[1][0], x[1] + r * normals[1][1]), v)
    ta, tb = foot(centre, x, u), foot(centre, x, v)
    start, end = (tb, ta) if ea else (ta, tb)
    chord = (end[0] - start[0], end[1] - start[1])
    length = math.hypot(*chord)
    left = unit((-chord[1], chord[0]))
    mid = ((start[0] + end[0]) / 2, (start[1] + end[1]) / 2)
    away = unit((mid[0] - centre[0], mid[1] - centre[1]))
    apex = (centre[0] + r * away[0], centre[1] + r * away[1])
    sagitta = (apex[0] - mid[0]) * left[0] + (apex[1] - mid[1]) * left[1]
    bulge = -sagitta / (length / 2)
    after = [[list(t), far] if moved_start else [far, list(t)] for t, far, moved_start in ((ta, fa, ea), (tb, fb, eb))]
    return {"after": after, "arc": {"start": list(start), "end": list(end), "bulge": bulge}}

def close(a, b):
    if isinstance(a, dict):
        return all(close(a[k], b[k]) for k in a)
    if isinstance(a, (list, tuple)):
        return len(a) == len(b) and all(map(close, a, b))
    return a == b if isinstance(a, str) else abs(a - b) < 1e-8

failed = 0
for case in json.load(open(sys.argv[1], encoding="utf-8"))["fillets"]:
    found = fillet(case)
    expected = {key: case[key] for key in ("after", "arc", "code", "largest") if key in case}
    if not close(expected, found):
        failed += 1
        print("MISMATCH", case["name"], expected, found)
print("shapely" if LineString else "plain", "failed", failed)
sys.exit(1 if failed else 0)
