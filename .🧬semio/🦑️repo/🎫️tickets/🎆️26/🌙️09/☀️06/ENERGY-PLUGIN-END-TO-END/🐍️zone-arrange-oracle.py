"""Independent expectations for arranging zones; writes the language-neutral fixture given as argv[1]."""
import json, math, sys

FOOT = [(0, 0), (5, 0), (5, 4), (0, 4)]
HEIGHT = 3.0
WINDOW = [(1, 0, 0.9), (3, 0, 0.9), (3, 0, 2.1), (1, 0, 2.1)]

def prism():
    faces = []
    for i, a in enumerate(FOOT):
        b = FOOT[(i + 1) % len(FOOT)]
        faces.append(("wall", [(*a, 0), (*b, 0), (*b, HEIGHT), (*a, HEIGHT)]))
    faces.append(("floor", [(*p, 0) for p in FOOT]))
    faces.append(("roof", [(*p, HEIGHT) for p in FOOT]))
    return [{"kind": k, "ring": r, "window": WINDOW if i == 0 else None} for i, (k, r) in enumerate(faces)]

def moved(zone, f):
    return [{"kind": x["kind"], "ring": [f(p) for p in x["ring"]], "window": x["window"] and [f(p) for p in x["window"]]} for x in zone]

def shift(dx, dy, dz):
    return lambda p: (p[0] + dx, p[1] + dy, p[2] + dz)

def mirror_x(at):
    return lambda p: (2 * at - p[0], p[1], p[2])

def turn(deg, cx, cy):
    c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    return lambda p: (cx + (p[0] - cx) * c - (p[1] - cy) * s, cy + (p[0] - cx) * s + (p[1] - cy) * c, p[2])

def key(ring):
    return sorted([[round(v, 3) + 0.0 for v in p] for p in ring])

def box(ring):
    return [(min(p[a] for p in ring), max(p[a] for p in ring)) for a in range(3)]

def area(ring):
    sides = [hi - lo for lo, hi in box(ring) if hi - lo > 1e-6]
    return sides[0] * sides[1]

def overlap(a, b):
    ba, bb = box(a), box(b)
    flat = [i for i in range(3) if ba[i][1] - ba[i][0] < 1e-6 and bb[i][1] - bb[i][0] < 1e-6 and abs(ba[i][0] - bb[i][0]) < 1e-6]
    if not flat:
        return 0.0
    out = 1.0
    for i in range(3):
        if i != flat[0]:
            out *= max(0.0, min(ba[i][1], bb[i][1]) - max(ba[i][0], bb[i][0]))
    return out

def expect(zones):
    faces = [(z, f) for z, zone in enumerate(zones) for f in zone]
    shared = [0.0] * len(faces)
    pairs = 0
    for i, (za, a) in enumerate(faces):
        for j in range(i + 1, len(faces)):
            zb, b = faces[j]
            common = overlap(a["ring"], b["ring"]) if za != zb else 0.0
            if common > 1e-6:
                assert not a["window"] and not b["window"]
                pairs += 1
                shared[i] += common
                shared[j] += common
    areas = {"interzone": 0.0, "ground": 0.0, "outdoor": 0.0}
    for s, (_, f) in zip(shared, faces):
        areas["interzone"] += s
        rest = area(f["ring"]) - s
        grounded = f["kind"] == "floor" and abs(f["ring"][0][2]) < 1e-6
        areas["ground" if grounded else "outdoor"] += rest
    return {"zones": len(zones), "pairs": pairs, "areasM2": {k: round(v, 6) for k, v in areas.items()},
            "corners": sorted({tuple(p) for _, f in faces for p in key(f["ring"])}),
            "windows": sorted(key(f["window"]) for _, f in faces if f["window"])}

base = prism()
copies = lambda f: [base, moved(base, f)]
cases = [
    ("copy apart", {"kind": "copy", "offset": [0, 10, 0]}, copies(shift(0, 10, 0))),
    ("array touching", {"kind": "array", "count": 2, "offset": [5, 0, 0]}, [base, moved(base, shift(5, 0, 0)), moved(base, shift(10, 0, 0))]),
    ("copy partly touching", {"kind": "copy", "offset": [5, 2, 0]}, copies(shift(5, 2, 0))),
    ("mirror at the east wall", {"kind": "mirror", "from": [5, 0], "to": [5, 1], "inPlace": False}, copies(mirror_x(5))),
    ("rotate half a turn", {"kind": "rotate", "degrees": 180, "pivot": [5, 2], "inPlace": False}, copies(turn(180, 5, 2))),
    ("rotate in place", {"kind": "rotate", "degrees": 90, "pivot": [0, 0], "inPlace": True}, [moved(base, turn(90, 0, 0))]),
    ("two storeys above", {"kind": "storeys", "count": 2, "height": 0}, [base, moved(base, shift(0, 0, 3)), moved(base, shift(0, 0, 6))]),
]
refusals = [
    ("no copies", {"kind": "array", "count": 0, "offset": [5, 0, 0]}, "energy.arrange.count-out-of-range"),
    ("no offset", {"kind": "copy", "offset": [0, 0, 0]}, "energy.arrange.zero-offset"),
    ("overlapping copy", {"kind": "copy", "offset": [1, 0, 0]}, "energy.gesture.zone-overlaps"),
    ("point as mirror line", {"kind": "mirror", "from": [1, 1], "to": [1, 1], "inPlace": False}, "energy.arrange.bad-mirror-line"),
    ("full turn", {"kind": "rotate", "degrees": 360, "pivot": None, "inPlace": False}, "energy.arrange.bad-angle"),
    ("too high a count", {"kind": "storeys", "count": 101, "height": 3}, "energy.arrange.count-out-of-range"),
]
fixture = {
    "source": "zone-arrange-oracle.py",
    "base": {"footprint": FOOT, "height": HEIGHT, "window": {"offset": 1, "width": 2, "height": 1.2, "sill": 0.9}},
    "cases": [{"name": n, "arrangement": a, "expected": expect(z)} for n, a, z in cases],
    "refusals": [{"name": n, "arrangement": a, "code": c} for n, a, c in refusals],
}
with open(sys.argv[1], "w", encoding="utf-8") as out:
    json.dump(fixture, out, indent=1, ensure_ascii=False)
    out.write("\n")
for case in fixture["cases"]:
    print(case["name"], case["expected"]["zones"], case["expected"]["pairs"], case["expected"]["areasM2"])
