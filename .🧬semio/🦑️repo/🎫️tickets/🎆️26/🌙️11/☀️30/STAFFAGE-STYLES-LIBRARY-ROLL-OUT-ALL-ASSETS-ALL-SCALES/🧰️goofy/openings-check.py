"""🪟 Looks through every opening of goofy houses with rays, from the written file alone: `python3 openings-check.py [--scale 50] <slug>…`

For every leaf (a glazing or door solid that stands in a wall or closes a loggia; guards, rooflights and glints are no leaves) a ray runs through its middle from outside. The leaf counts as open when (1) nothing but glass stands before it, (2) it stands at least 0.08 m behind the wall face beside it, where there is a wall, and (3) without glass the ray meets no body of the house for 0.35 m behind that wall face never an outer skin first, and no terrain lies in the room (three heights). Prints `openings N, blocked 0` and one line per blocked leaf.
"""
import json
import math
import os
import re
import sys

import numpy as np

np.seterr(all="ignore")

import board
from board import engine

FIGURE = re.compile(r"rib-|timber-|rhomb|comb-|roundel-")
NOT = re.compile(r"guard|rail|glint|rooflight|balcony-glass|deck-glass|terrace-glass|stair-house|roof-|seat|step|knob|canopy|curb|swing")
LEAF = re.compile(r"glass|window|door|slider|gate|pane|fixed|glazing-panel|light")


def turn(q, v):
    x, y, z, w = q
    t = 2 * np.cross([x, y, z], v)
    return v + w * t + np.cross([x, y, z], t)


def mesh(solid):
    """Triangles of one solid in the frame of its bone."""
    if solid["kind"] == "loft":
        rings = []
        path = np.array([s["at"] for s in solid["sections"]], float)
        for k, s in enumerate(solid["sections"]):
            a = np.linspace(0, 2 * math.pi, 48, endpoint=False)
            e = 2 / s.get("exponent", 2)
            u, v = s["rx"] * np.sign(np.cos(a)) * abs(np.cos(a)) ** e, s["ry"] * np.sign(np.sin(a)) * abs(np.sin(a)) ** e
            if "rotation" in s:
                x, y = turn(s["rotation"], np.array([1.0, 0, 0])), turn(s["rotation"], np.array([0, 1.0, 0]))
            else:
                t = path[min(k + 1, len(path) - 1)] - path[max(k - 1, 0)]
                t = t / np.linalg.norm(t)
                x = np.array([1.0, 0, 0]) - t[0] * t
                x = np.array([0, 0, 1.0]) - t[2] * t if np.linalg.norm(x) < 1e-3 else x
                x = x / np.linalg.norm(x)
                y = np.cross(t, x)
            rings.append(path[k] + np.outer(u, x) + np.outer(v, y))
        out = []
        for a, b in zip(rings, rings[1:]):
            a1, b1 = np.roll(a, -1, 0), np.roll(b, -1, 0)
            out += [np.stack([a, a1, b1], 1), np.stack([a, b1, b], 1)]
        for r in (rings[0], rings[-1]):
            out.append(np.stack([np.repeat(r.mean(0)[None], len(r), 0), r, np.roll(r, -1, 0)], 1))
        return np.concatenate(out)
    if solid["kind"] == "ellipsoid":
        a, b = np.meshgrid(np.linspace(0, 2 * math.pi, 17), np.linspace(0, math.pi, 9))
        g = np.stack([np.sin(b) * np.cos(a), np.cos(b), np.sin(b) * np.sin(a)], -1) * np.array(solid["radii"])
        place = solid.get("transform", {})
        if "rotation" in place:
            g = np.array([[turn(place["rotation"], p) for p in row] for row in g])
        g = g + np.array(place.get("translation", [0, 0, 0]))
        q = [g[:-1, :-1], g[1:, :-1], g[1:, 1:], g[:-1, 1:]]
        return np.concatenate([np.stack([q[0], q[1], q[2]], 2).reshape(-1, 3, 3), np.stack([q[0], q[2], q[3]], 2).reshape(-1, 3, 3)])
    return np.zeros((0, 3, 3))


def hits(tris, o, d):
    """Distances at which a ray from o along d meets the triangles."""
    e1, e2 = tris[:, 1] - tris[:, 0], tris[:, 2] - tris[:, 0]
    p = np.cross(d, e2)
    det = (e1 * p).sum(1)
    ok = abs(det) > 1e-14
    inv = np.where(ok, 1 / np.where(ok, det, 1), 0)
    s = o - tris[:, 0]
    u = (s * p).sum(1) * inv
    q = np.cross(s, e1)
    v = (q @ d) * inv
    t = (e2 * q).sum(1) * inv
    return np.sort(t[ok & (u >= -1e-9) & (v >= -1e-9) & (u + v <= 1 + 1e-9) & (t > 0)])


def check(slug, scale):
    bones = board.frames_of("🏠️houses/" + slug)["bones"]
    with open(engine.rendition("🏠️houses/" + slug, "goofy")[1], encoding="utf8") as file:
        solids = json.load(file)["rendition"]["volumes"][scale]["body"]
    vec = lambda v: np.array([v["x"], v["y"], v["z"]] if isinstance(v, dict) else v, float)
    world = {}
    for s in solids:
        b = bones[s["bone"]]
        t = mesh(s)
        world[s["id"]] = vec(b["o"]) + t[..., 0:1] * vec(b["u"]) + t[..., 1:2] * vec(b["v"]) + t[..., 2:3] * vec(b["w"]) if len(t) else t
    glass = {s["id"] for s in solids if s["role"] == "glazing"}
    leaves = [s for s in solids if LEAF.search(s["id"]) and not NOT.search(s["id"]) and s["kind"] == "loft" and (s["role"] == "glazing" or re.search("door|gate", s["id"]))]
    others = [s for s in solids if s["id"] not in glass and s not in leaves and s["role"] != "ground"]
    ground = [s for s in solids if s["role"] == "ground"]
    figures = [s for s in solids if FIGURE.match(s["id"])]
    blocked, set_back = [], []
    for leaf in leaves:
        tris = world[leaf["id"]]
        points = tris.reshape(-1, 3)
        mid = (points.min(0) + points.max(0)) / 2
        flat = points[:, [0, 2]] - mid[[0, 2]]
        axis = np.linalg.eigh(flat.T @ flat)[1][:, 0]
        along = np.array([-axis[1], 0, axis[0]])
        half = abs(points @ along - mid @ along).max()
        tall = (points[:, 1].max() - points[:, 1].min()) / 2
        reasons = []
        for sign in (1, -1):
            out = np.array([axis[0], 0, axis[1]]) * sign
            origin = mid + out * 1.6 + along * 0.011 + np.array([0, 0.013, 0])
            front = hits(tris, origin, -out)
            if not len(front):
                reasons.append("the ray misses the leaf")
                continue
            first = min(((h[0], s["id"], s["material"]) for s in others for h in [hits(world[s["id"]], origin, -out)] if len(h)), default=(99, "", ""))
            faces = []
            for side in (-1, 1):
                for reach in (0.06, 0.16, 0.3):
                    near = min((h[0] for s in others if s["material"] in ("skin", "concrete") and not re.search("rib|timber|roundel|comb|rhomb|room|fin", s["id"]) for h in [hits(world[s["id"]], origin + along * side * (half + reach), -out)] if len(h)), default=None)
                    if near is not None and abs(near - front[0]) < 0.45:
                        faces.append(near)
            back = front[0] - min(faces) if faces else None
            wall = min(faces) if faces else front[0]
            if first[0] < front[0]:
                reasons.append("behind " + first[1])
            elif back is not None and back < 0.079:
                reasons.append("only %.3f m behind the wall face" % back)
            elif first[0] < wall + 0.35:
                reasons.append("%s %.2f m behind the wall face" % (first[1], first[0] - wall))
            elif first[2] == "skin" and "room" not in first[1] and first[0] < 90:
                reasons.append("one looks at the outer skin of " + first[1])
            elif (soil := [g["id"] for rise in (-0.7, 0.0, 0.7) for g in ground for h in [hits(world[g["id"]], origin + np.array([0, rise * tall, 0]), -out)] if len(h) and front[0] < h[0] < wall + 2.5 and h[0] < min((i[0] for o in others for i in [hits(world[o["id"]], origin + np.array([0, rise * tall, 0]), -out)] if len(i)), default=99)]):
                reasons.append("one looks at %s in the room" % soil[0])
            else:
                reasons = None
                set_back.append(back)
                break
        low, high = points.min(0) + 0.1, points.max(0) - 0.1
        for f in figures:
            b = world[f["id"]].reshape(-1, 3)
            flat_on = np.ptp(b[:, [0, 2]] @ axis)
            if flat_on > 0.45:
                continue
            if f["kind"] == "ellipsoid":
                c, r = (b.min(0) + b.max(0)) / 2, (b.max(0) - b.min(0)) / 2
                near = np.clip(c, low, high)
                crosses = abs((c - mid) @ np.array([axis[0], 0, axis[1]])) < 0.5 and np.linalg.norm((near - c)[[0, 1, 2]] * (r > 0.3)) < r.max() - 0.01
            else:
                crosses = bool((np.minimum(b.max(0), high) - np.maximum(b.min(0), low) > np.where(high - low < 0.25, -0.35, 0.0)).all())
            if crosses:
                reasons = (reasons or []) + [f["id"] + " runs across it"]
        if reasons:
            blocked.append((leaf["id"], reasons))
    real = [b for b in set_back if b is not None]
    print("%s 1:%s openings %d, blocked %d (set back %s m)" % (slug, scale, len(leaves), len(blocked), "%.2f to %.2f" % (min(real), max(real)) if real else "-"))
    for id, why in blocked:
        print("  blocked", id, "|", " / ".join(why))
    return len(blocked)


if __name__ == "__main__":
    args = sys.argv[1:]
    scales = ["50"]
    if args[0] == "--scale":
        scales, args = args[1].split(","), args[2:]
    sys.exit(1 if sum(check(slug, scale) for slug in args for scale in scales) else 0)
