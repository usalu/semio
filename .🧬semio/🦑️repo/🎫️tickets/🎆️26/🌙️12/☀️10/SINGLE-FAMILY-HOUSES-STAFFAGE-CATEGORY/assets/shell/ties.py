"""🪜️ Sets the lattice girders of `stability.py` into the floors and roofs of a finished house document at 1:50: glass-fibre zigzags between the two skins across the span, clipped to the outline and the openings of each EPS core, equal neighbours as one repeated solid, and cut in the sections, in site coordinates, where one girder lies in every section plane that runs along the girders (python3, stdlib only).

@see ./stability.py
"""
import math
from collections import namedtuple

import stability

EDGE, SHORTEST = 0.02, 0.6
"""✂️ How far a girder stays off the edge of its core, and the shortest one worth setting, metres."""

MATERIAL = {"id": "glass-fibre", "title": {"en": "Glass-fibre reinforced plastic, ties between the two skins", "de": "Glasfaserverstärkter Kunststoff, Verbinder zwischen den beiden Schalen"}, "colour": "#dfe3c8", "emissivity": 0.9, "solarAbsorptivity": 0.5, "densityKgM3": 2000, "conductivityWmK": 0.7, "specificHeatJKgK": 900, "source": "literature"}

Field = namedtuple("Field", "core along span strip under", defaults=(None, None, None))
"""🌾️ The girders of one core: its solid, their direction (`x`, `z` or the angle from x towards z in degrees), and for an angular plan the part of the core they fill, as intervals along and across them in the frame of its bone; `under` is the solid below the core the girders stand on where it does not lie below all of it: a lower skin, or a second EPS layer they run through."""

Run = namedtuple("Run", "station start end along")
"""➖️ One girder in plan: its place across the direction, its two ends along it, and the angle of the direction in radians."""

FIELDS = {
    "corner-football-house": [Field(core, "z", under=under) for core, unders in (("us-slab-core-north", ("us-slab-under", "soffit-east-eps", "soffit-west-eps")), ("us-slab-core-east", ("us-slab-under", "soffit-east-eps")), ("us-slab-core-west", ("us-slab-under", "soffit-west-eps"))) for under in unders],
    "slope-cantilever-house": [Field("ground-slab-core", "z"), Field("ground-slab-bar-core", "x"), Field("upper-slab-core", "z"), Field("cantilever-slab-core", "z"), Field("bar-roof-core", "x"), Field("box-roof-core", "z")],
    "twin-cantilever-house": [Field(core, "x") for core in ("floor-upper-eps-back-span", "floor-upper-eps-street", "floor-upper-eps-garden", "roof-upper-core", "roof-ground-east-core", "roof-ground-west-core")],
    "garden-veranda-house": [Field(core, *part) for core in ("floor-core", "roof-core") for part in (("z", (-2.85, 2.85)), ("x", (0.4, 6.1), (-15.25, -2.9)))],
    "courtyard-pool-house": [Field(core, *part) for core in ("floor-core", "roof-core") for part in (("x", (0.4, 7.1), None), ("z", None, (7.3, 16.5)))] + [Field("cantilever-floor-core", "z"), Field("cantilever-roof-core", "z")],
    "stacked-box-house": [Field("ground-floor-eps-west", "z"), Field("ground-floor-eps-east", "z"), Field("middle-floor-eps-back", 105), Field("middle-floor-eps-cantilever", 105), Field("middle-terrace-0-eps", 105), Field("top-floor-eps-back", 120), Field("top-floor-eps-cantilever", 120), Field("top-roof-0-eps", 120)],
    "street-court-house": [Field(core, "z") for core in ("first-floor-core", "second-floor-core", "terrace-roof-core", "cantilever-floor-core", "roof-core", "cantilever-roof-core")],
    "hillside-badminton-house": [Field(core, "x") for core in ("ground-slab-core", "ground-slab-core-cantilever", "upper-slab-core", "upper-slab-core-cantilever", "top-slab-core", "top-slab-core-cantilever", "roof-slab-core")],
}
"""🗺️ The suspended floors and roofs of the houses; slabs on the ground and the strips of the stacked house that concrete webs already divide need no girders. The corner house sets the girders of its roof with the pitch itself."""


def outline(core):
    """📐️ Outline and openings of a core in plan as (x, z), and its two heights, in the frame of its bone."""
    if core["kind"] == "box":
        (w, h, d), (x, y, z) = core["size"], core["transform"]["translation"]
        return [[(x - w / 2, z - d / 2), (x + w / 2, z - d / 2), (x + w / 2, z + d / 2), (x - w / 2, z + d / 2)]], y - h / 2, y + h / 2
    return [[(x, z) for z, x in ring] for ring in [core["profile"], *(core.get("holes") or [])]], core["from"], core["to"]


def angle(along):
    """🧭️ The angle of a direction from x towards z in radians."""
    return math.radians({"x": 0, "z": 90}.get(along, along))


def turned(solid, a):
    """🔄️ Outline and openings of a solid in plan as (along, across) a direction."""
    return [[(x * math.cos(a) + z * math.sin(a), z * math.cos(a) - x * math.sin(a)) for x, z in ring] for ring in outline(solid)[0]]


def runs(core, along, every, thickness, span, strip, planes, under=None):
    """➖️ The girders of one field: a row at the distance `every`, through one of the `planes` (places of the section planes across the direction) if there is one, each clipped to the core, and to the solid `under` it, on both of its faces."""
    a = angle(along)
    layers = [turned(solid, a) for solid in (core, under) if solid]
    low, high = max(min(t for _, t in rings[0]) for rings in layers), min(max(t for _, t in rings[0]) for rings in layers)
    if strip:
        side = -1 if along == "z" else 1
        ends = sorted(side * v for v in strip)
        low, high = max(low, ends[0]), min(high, ends[1])
    margin = EDGE + thickness / 2
    inside = [p for p in planes if low + margin <= p <= high - margin]
    first = inside[0] - math.floor((inside[0] - low - margin) / every) * every if inside else (low + high) / 2 - math.floor((high - low - 2 * margin) / every / 2) * every
    out = []
    for n in range(math.floor((high - margin - first) / every + 1e-9) + 1):
        t = first + n * every
        free = None
        for rings, face in ((rings, face) for rings in layers for face in (t - thickness / 2, t + thickness / 2)):
            hits = sorted(p[0] + (q[0] - p[0]) * (face - p[1]) / (q[1] - p[1]) for ring in rings for p, q in zip(ring, ring[1:] + ring[:1]) if (p[1] > face) != (q[1] > face))
            parts = list(zip(hits[::2], hits[1::2]))
            free = parts if free is None else [(max(u, p), min(v, q)) for u, v in free for p, q in parts if min(v, q) > max(u, p)]
        for u, v in free:
            u, v = (max(u, span[0]), min(v, span[1])) if span else (u, v)
            if v - u - 2 * EDGE >= SHORTEST:
                out.append(Run(round(t, 6), round(u + EDGE, 6), round(v - EDGE, 6), a))
    return out


def solids(name, core, found, thickness):
    """🧊️ The girders of a core as solids on its bone; a row of equal girders at equal distances is one solid with a repeat."""
    _, low, high = outline(core)
    rows = []
    for run in sorted(found, key=lambda r: (r.start, r.end, r.station)):
        row = rows[-1] if rows else None
        if row and row[0][1:3] == run[1:3] and (len(row) == 1 or abs(run.station - row[-1].station - row[1].station + row[0].station) < 1e-6):
            row.append(run)
        else:
            rows.append([run])
    out = []
    for n, row in enumerate(rows, 1):
        run, a = row[0], row[0].along
        band = stability.lattice(run.start, run.end, low, high, thickness)
        solid = {"id": f"tie-{name}-{n}", "bone": core["bone"], "material": "glass-fibre", "role": "body", "tone": 0.35, "kind": "extrude", "plane": "xy", "profile": [[round(u, 4), round(v, 4)] for u, v in band], "from": round(run.station - thickness / 2, 4), "to": round(run.station + thickness / 2, 4)}
        if a:
            solid["transform"] = {"rotation": [0, round(-math.sin(a / 2), 9), 0, round(math.cos(a / 2), 9)], "translation": [0, 0, 0]}
        if len(row) > 1:
            step = row[1].station - run.station
            solid["repeat"] = {"count": len(row), "translation": [round(-step * math.sin(a), 6), 0, round(step * math.cos(a), 6)]}
        out.append(solid)
    return out


def cuts(core, found, thickness, normal, place):
    """🔪️ What a section plane (`normal` x or z, at `place` in the frame of the bone) cuts of the girders, as rings of (the other plan axis, height): the whole zigzag of a girder in the plane, one short piece of every girder it crosses."""
    _, low, high = outline(core)
    out = []
    for run in found:
        along, across = (math.cos(run.along), math.sin(run.along)), (-math.sin(run.along), math.cos(run.along))
        k = 0 if normal == "x" else 1
        band = stability.lattice(run.start, run.end, low, high, thickness)
        if abs(along[k]) < 1e-6:
            if abs(run.station * across[k] - place) <= thickness / 2:
                out.append([(u * along[1 - k], v) for u, v in band])
            continue
        s = (place - run.station * across[k]) / along[k]
        if not run.start < s < run.end:
            continue
        half = len(band) // 2
        floor = next(p[1] + (q[1] - p[1]) * (s - p[0]) / (q[0] - p[0]) for p, q in zip(band[:half], band[1:half]) if p[0] <= s <= q[0])
        rise = band[-1][1] - band[0][1]
        mid, wide = s * along[1 - k] + run.station * across[1 - k], thickness / abs(along[k]) / 2
        out.append([(mid - wide, floor), (mid + wide, floor), (mid + wide, floor + rise), (mid - wide, floor + rise)])
    return out


def origin(asset, bone):
    """📍️ The place of a bone at rest in the model."""
    bones = {b["id"]: b for b in asset["rig"]["bones"]}
    x = y = z = 0.0
    while bone:
        b = bones[bone]
        x, y, z, bone = x + b["x"], y + b["y"], z + b.get("z", 0.0), b["parent"]
    return x, y, z


def set_ties(document, house):
    """🪜️ Adds the girders of a house to its model and its sections at 1:50 and the material they need."""
    asset = document["asset"]
    plate = next(p for p in stability.PLATES if p.house == house)
    every, thickness = stability.girder(plate.load * plate.span / 2, plate.arm)
    body, drawings = asset["volumes"]["50"]["body"], [d for d in asset["representations"]["50"]["drawings"] if d["kind"] == "section"]
    named, count = {s["id"]: s for s in body}, {}
    for field in FIELDS[house]:
        core, under = named[field.core], named.get(field.under)
        if under and under["material"] == "eps":
            core = {**core, "from": outline(under)[1]}
        ox, oy, oz = origin(asset, core["bone"])
        a = angle(field.along)
        places = [(("z", d["section"]["plane"] - oz) if d["viewpoint"] == "elevation" else ("x", d["section"]["plane"] - ox), d) for d in drawings]
        planes = [p * (math.cos(a) if axis == "z" else -math.sin(a)) for (axis, p), _ in places if abs(math.sin(a) if axis == "z" else math.cos(a)) < 1e-6]
        found = runs(core, field.along, every, thickness, field.span, field.strip, planes, under)
        assert found, (house, field.core)
        count[field.core] = count.get(field.core, 0) + 1
        name = field.core.replace("-core", "").replace("-eps", "").replace("roof", "deck") + (f"-{count[field.core]}" if count[field.core] > 1 else "")
        body += solids(name, core, found, thickness)
        for (axis, place), d in places:
            move = (ox if axis == "z" else oz, oy)
            top = max(s["z"] for s in d["geometry"] if s.get("cut") and s.get("material") in ("eps", "insulation"))
            for n, ring in enumerate(cuts(core, found, thickness, axis, place), 1):
                d["geometry"].append({"id": f"tie-{name}-{n}", "bone": "site", "role": "body", "z": round(top + 0.5, 3), "filled": True, "tone": 0.47, "material": "glass-fibre", "penMm": 0.18, "kind": "poly", "points": [[round(u + move[0], 4), round(v + move[1], 4)] for u, v in ring], "closed": True})
    if not any(m["id"] == MATERIAL["id"] for m in asset["materials"]):
        asset["materials"].append(MATERIAL)
    return document
