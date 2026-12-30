"""🪟️ Proof of real openings of the aquarell houses at one scale (default 1:50): rays square through every pane and outer door.

Usage: python3 openings-check.py [--scale 50] [--rendition <draft file>] [--all] <slug> …
A ray from outside through the middle (and four points round it) of each pane must meet the pane before any other solid; with pane and frame away it must run 0.35 m
behind the wall face and 0.3 m behind the pane without a solid, and then end on an inner surface that is neither `skin` nor the ink of the wall outside; the pane
stands at least 0.08 m behind the wall face (1:50, 1:100). `--all` prints every opening, otherwise only the failing ones.
"""
import json
import os
import re
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
T2 = os.path.dirname(HERE)
sys.path.insert(0, T2)
import engine

STAFFAGE = os.path.normpath(os.path.join(T2, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage"))

THROUGH = {  # windows of a loggia wall: one looks through the open loggia onto its far wall, not into a room
    "garden-veranda-house": ("bench-window",),
    "slope-cantilever-house": ("west-window-7", "east-window-6", "west-window-6+1", "east-window-5+1"),
    "courtyard-pool-house": ("eye-a", "eye-b", "east-eye"),
    "stacked-box-house": ("mid-w4", "mid-n4"),
    "street-court-house": ("east-13", "west-14"),
    "hillside-badminton-house": ("east-1", "east-5", "west-1", "west-6"),
    "corner-football-house": ("street-6", "garden-1", "garden-7", "garden-6+1"),
    "twin-cantilever-house": ("loggia-window", "desk+1"),
}


def matrix(q):
    x, y, z, w = q
    return np.array([[1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)], [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)], [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)]])


def faces(s):
    """🧊️ The flat faces of a box or an extrusion as lists of rings (outer first) in the frame of the solid."""
    if s["kind"] == "box":
        a, b, c = (np.array(s["size"]) / 2)
        out = []
        for axis in range(3):
            u, v = [i for i in range(3) if i != axis]
            half = (a, b, c)
            for sign in (-1, 1):
                ring = []
                for p, q in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
                    point = [0, 0, 0]
                    point[axis], point[u], point[v] = sign * half[axis], p * half[u], q * half[v]
                    ring.append(point)
                out.append([ring])
        return out
    if s["kind"] != "extrude":
        return []
    put = {"xy": lambda p, t: (p[0], p[1], t), "yz": lambda p, t: (t, p[0], p[1]), "zx": lambda p, t: (p[1], t, p[0])}[s["plane"]]
    rings = [s["profile"]] + s.get("holes", [])
    out = [[[put(p, t) for p in ring] for ring in rings] for t in (s["from"], s["to"])]
    for ring in rings:
        for p, q in zip(ring, ring[1:] + ring[:1]):
            out.append([[put(p, s["from"]), put(q, s["from"]), put(q, s["to"]), put(p, s["to"])]])
    return out


class Solid:
    def __init__(self, s, frames, nth=0):
        self.s, self.id = s, s["id"] + (f"+{nth}" if nth else "")
        t = s.get("transform", {})
        r, o = matrix(t.get("rotation", [0, 0, 0, 1])), np.array(t.get("translation", [0, 0, 0]), float) + nth * np.array(s.get("repeat", {}).get("translation", [0, 0, 0]), float)
        f = frames[s["bone"]]
        b = np.array([f["u"], f["v"], f["w"]], float).T
        self.faces = []
        for rings in faces(s):
            world = [(np.array(ring, float) @ r.T + o) @ b.T + np.array(f["o"], float) for ring in rings]
            p = world[0]
            n = sum(np.cross(p[i] - p[0], p[i + 1] - p[0]) for i in range(1, len(p) - 1))
            size = np.linalg.norm(n)
            if size > 1e-9:
                n /= size
                e = np.cross(n, [0, 1, 0]) if abs(n[1]) < 0.9 else np.array([1.0, 0, 0])
                e /= np.linalg.norm(e)
                g = np.cross(n, e)
                self.faces.append((n, p[0] @ n, e, g, [np.stack([ring @ e, ring @ g], 1) for ring in world], size / 2, p))
        points = np.concatenate([face[6] for face in self.faces]) if self.faces else np.zeros((1, 3))
        self.lo, self.hi = points.min(0), points.max(0)

    def hits(self, a, d, reach):
        """🎯️ The distances at which a ray crosses the faces of the solid."""
        end = a + d * reach
        if not self.faces or (np.minimum(a, end) > self.hi + 1e-6).any() or (np.maximum(a, end) < self.lo - 1e-6).any():
            return []
        out = []
        for n, k, e, g, rings, _, _ in self.faces:
            slope = d @ n
            if abs(slope) < 1e-9:
                continue
            t = (k - a @ n) / slope
            if not 0 <= t <= reach:
                continue
            p = a + d * t
            u, v, odd = p @ e, p @ g, False
            for ring in rings:
                for (ax, ay), (bx, by) in zip(ring, np.roll(ring, -1, 0)):
                    if (ay > v) != (by > v) and u < ax + (v - ay) * (bx - ax) / (by - ay):
                        odd = not odd
            if odd:
                out.append(t)
        return out


def first(solids, a, d, reach, skip):
    best = (reach, None)
    for solid in solids:
        if skip(solid):
            continue
        for t in solid.hits(a, d, reach):
            if t < best[0]:
                best = (t, solid)
    return best


def check(slug, scale, file, everything):
    frames = json.load(open(engine.facts("aquarell", "🏠️houses/" + slug)))["bones"]
    frames = {bone: entry["frame"] for bone, entry in frames.items()}
    body = json.load(open(file))["rendition"]["volumes"][scale]["body"]
    solids = [Solid(s, frames, nth) for s in body for nth in range(s.get("repeat", {}).get("count", 1))]
    pane = lambda x: x.s["role"] == "glazing" and x.s["material"] in ("triple-glazing", "glass") and not re.search("rail|guard|gate|terrace-glass|rooflight|stair-house", x.id)
    leaf = lambda x: ("door" in x.id or x.id in ("garage", "gate")) and not any(k in x.id for k in ("frame", "stroke", "plank", "handle", "glint", "shadow", "post", "head", "wall", "joint")) and x.s["role"] in ("detail", "body") and x.s["material"] != "skin"
    air = lambda x: x.s["material"] == "water" or x.s["role"] == "glazing" and not pane(x) or x.s["role"] == "ground" or not x.faces
    openings, blocked = 0, 0
    for own in solids:
        if not own.faces or not (pane(own) or leaf(own)):
            continue
        front = max(own.faces, key=lambda face: face[5])
        n, middle = front[0], (own.lo + own.hi) / 2
        thick = max(abs((p - middle) @ n) for face in own.faces for p in face[6])
        thing = lambda x: x is own or pane(x) or leaf(x) or re.search("glint|mullion|plank|stroke|handle|gate-joint", x.id) or air(x)
        free = [first(solids, middle + d * thick, d, 30, thing)[0] for d in (n, -n)]
        out = n if free[0] >= free[1] else -n
        e, g = front[2], front[3]
        us, vs = [p @ e for face in own.faces for p in face[6]], [p @ g for face in own.faces for p in face[6]]
        half = ((max(us) - min(us)) / 2, (max(vs) - min(vs)) / 2)
        track = max(0.07, 2 * thick)  # the neighbour leaf of a sliding pair runs on the next track
        faults, behind = [], []
        walls = []
        for du, dv in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            start = middle + e * du * (half[0] + 0.14) + g * dv * (half[1] + 0.14) + out * (thick + 0.8)
            t, wall = first(solids, start, -out, 0.95, lambda x: air(x) or pane(x) or leaf(x) or len(x.hits(start, -out, 60)) % 2)
            if wall:
                walls.append((0.8 - t, wall))
        faced = sorted((w for w in walls if w[1].s["material"] in ("skin", "concrete", "larch")), key=lambda w: w[0])
        inset = faced[len(faced) // 2][0] if faced else None
        for fu, fv in ((0, 0), (0.6, 0.6), (-0.6, 0.6), (0.6, -0.6), (-0.6, -0.6)):
            point = middle + e * fu * half[0] + g * fv * half[1]
            t, hit = first(solids, point + out * (thick + 0.8), -out, 0.8 + 2 * thick, lambda x: air(x) or re.search("glint|mullion|plank|stroke|handle|gate-joint", x.id) or x is own)
            if hit and t < 0.8 - 1e-4:
                faults.append(f"covered by {hit.id}")
            t, hit = first(solids, point + out * thick, -out, 30, thing)
            behind.append((t, hit))
            need = max(0.35 - (inset or 0), 0.3 + 2 * thick)
            if t < need:
                faults.append(f"{hit.id} {t:.2f} m behind the pane")
            elif hit and own.id not in THROUGH.get(slug, ()) and (hit.s["material"] == "skin" or faced and hit.s["swatch"] == faced[0][1].s["swatch"] and hit.s["swatch"] != "black"):
                faults.append(f"one looks on {hit.id} ({hit.s['material']}, {hit.s['swatch']})")
        sides = sum(first(solids, middle, d, h + 0.2, lambda x: pane(x) or leaf(x) or air(x))[1] is not None or any(other is not own and pane(other) and other.hits(middle + out * o, d, h + 0.2) for other in solids for o in (-track, 0, track)) for d, h in ((e, half[0]), (-e, half[0]), (g, half[1]), (-g, half[1])))
        if inset is None and sides < 3:
            faults.append("no wall round it")
        elif inset is not None and scale in ("50", "100") and inset < 0.079:
            faults.append(f"pane only {inset:.2f} m behind the wall face")
        openings += 1
        blocked += bool(faults)
        if faults or everything:
            t, hit = behind[0]
            print(f"   {own.id}: {'; '.join(dict.fromkeys(faults)) or 'free'} | inset {round(inset, 3) if inset is not None else chr(8212)}, room {t:.2f} m to {hit.id if hit else 'the sky'}")
    print(f"{slug} 1:{scale}: openings {openings}, blocked {blocked}")
    return blocked


def main():
    args, scale, draft, everything, slugs = sys.argv[1:], "50", None, False, []
    while args:
        a = args.pop(0)
        if a == "--scale":
            scale = args.pop(0)
        elif a == "--rendition":
            draft = args.pop(0)
        elif a == "--all":
            everything = True
        else:
            slugs.append(a if a.endswith("-house") else a + "-house")
    sys.exit(bool(sum(check(slug, scale, draft or os.path.join(STAFFAGE, "🗂️catalog/🏠️houses", slug, "🎭️styles/aquarell/🔣️.json"), everything) for slug in slugs)))


main()
