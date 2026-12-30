"""📐 The realistic body of a house read as world boxes, for placing washes by hand: `python3 h_survey.py <slug> <scale> [word …]` prints per solid bone, material, kind and x / y / z extent (metres), outlines of extrusions with their holes, stations of pipes; words filter by id."""
import json, math, os, sys
from board import CATALOG, frames_of

slug, scale, words = sys.argv[1], sys.argv[2], sys.argv[3:]
asset = json.load(open(os.path.join(CATALOG, "🏠️houses", slug, "🔣️.json"), encoding="utf-8"))["asset"]
bones = frames_of("🏠️houses/" + slug)["bones"]


rest = frames_of("🏠️houses/" + slug)["ruler"][scale]["rest"]
print("body at rest without ground:", "  ".join(f"{a} {rest['min'][i]:.2f}..{rest['max'][i]:.2f}" for a, i in (("x", 2), ("y", 1), ("z", 0))))


def spin(q, p):
    x, y, z, w = q
    t = [2 * (y * p[2] - z * p[1]), 2 * (z * p[0] - x * p[2]), 2 * (x * p[1] - y * p[0])]
    return [p[0] + w * t[0] + y * t[2] - z * t[1], p[1] + w * t[1] + z * t[0] - x * t[2], p[2] + w * t[2] + x * t[1] - y * t[0]]


def world(solid, p):
    move = solid.get("transform") or {}
    p = [a * b for a, b in zip(p, move.get("scale", (1, 1, 1)))]
    p = [a + b for a, b in zip(spin(move.get("rotation", (0, 0, 0, 1)), p), move.get("translation", (0, 0, 0)))]
    frame = bones[solid["bone"]]["frame"]
    return [frame["o"][k] + sum(p[i] * frame[axis][k] for i, axis in enumerate("uvw")) for k in range(3)]


def points(solid):
    kind = solid["kind"]
    if kind == "box":
        h = [s / 2 for s in solid["size"]]
        return [[a * h[0], b * h[1], c * h[2]] for a in (-1, 1) for b in (-1, 1) for c in (-1, 1)]
    if kind == "extrude":
        lift = {"xy": lambda a, b, t: [a, b, t], "yz": lambda a, b, t: [t, a, b], "zx": lambda a, b, t: [b, t, a]}[solid["plane"]]
        return [lift(*q[:2], t) for t in (solid["from"], solid["to"]) for q in solid["profile"]]
    if kind == "loft": return [[s["at"][0], s["at"][1], s["at"][2]] for s in solid["sections"]]
    if kind == "capsule": return [solid["p0"], solid["p1"]]
    if kind == "ellipsoid":
        h = solid["radii"]
        return [[a * h[0], b * h[1], c * h[2]] for a in (-1, 1) for b in (-1, 1) for c in (-1, 1)]
    if kind == "revolve": return [solid.get("origin", [0, 0, 0])]
    return [solid.get("origin", [0, 0, 0])]


for solid in asset["volumes"][scale]["body"]:
    if words and not any(w in solid["id"] for w in words): continue
    q = [world(solid, p) for p in points(solid)]
    box = "  ".join(f"{a} {min(p[k] for p in q):.2f}..{max(p[k] for p in q):.2f}" for k, a in enumerate("xyz"))
    print(f"{solid['id']} [{solid['bone']}/{solid.get('material')}/{solid['kind']}{'/ground' if solid['role'] == 'ground' else ''}] {box}")
    if words or len(solid.get("profile", [])) > 4 and solid["kind"] == "extrude":
        n = len(solid.get("profile", []))
        if n and n <= 24: print("     outline", " ".join(f"({p[0]:.2f},{p[1]:.2f},{p[2]:.2f})" for p in q[:n]))
        for hole in solid.get("holes") or []:
            h = [world(solid, p) for p in points({**solid, "profile": hole})[:len(hole)]]
            if len(h) <= 12 or words: print("     hole", "  ".join(f"{a} {min(p[k] for p in h):.2f}..{max(p[k] for p in h):.2f}" for k, a in enumerate("xyz")))
    if solid["kind"] == "loft" and "pipe" in solid["id"]: print("     stations", len(q), " ".join(f"({p[0]:.2f},{p[1]:.2f},{p[2]:.2f})" for p in q[:: max(1, len(q) // 24)]), "r", solid["sections"][0]["rx"])
