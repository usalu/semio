"""🧱️ Finds insulation that lies open: every stretch of the outline of a cut EPS core in the plans and sections of a finished house that no other cut layer covers (`python3 closed.py <house.json>…`)."""
import json
import sys

from shapely import affinity
from shapely.geometry import LineString
from shapely.ops import linemerge, unary_union

import visible

REACH, SHORTEST = 0.012, 0.05
"""📏️ How far a covering layer may stand off, and the shortest open stretch that counts, metres."""
SOFT = ("soil", "lawn", "gravel", "roof-gravel", "eps", "insulation", "glass-fibre", "paving", "membrane")
"""🌱️ What does not close a core."""


def open_edges(asset, drawing):
    """🕳️ The open stretches of a drawing as (length, x, y, x, y), the longest first."""
    cores, cover = [], []
    for s in drawing["geometry"]:
        area = visible.region(s) if s.get("cut") and "z" in s else None
        if area is None:
            continue
        if drawing["viewpoint"] == "elevation":
            area = affinity.translate(area, *visible.shift(asset, s["bone"]))
        if s.get("material") in ("eps", "insulation"):
            cores.append(area)
        elif s.get("material") not in SOFT:
            cover.append(area)
    if not cores:
        return []
    core = unary_union([c.buffer(REACH / 2, join_style=2) for c in cores]).buffer(-REACH / 2, join_style=2)
    left = core.boundary.difference(unary_union(cover).buffer(REACH, join_style=2))
    lines = linemerge(left) if left.geom_type == "MultiLineString" else left
    found = [g for g in getattr(lines, "geoms", [lines]) if isinstance(g, LineString) and g.length >= SHORTEST]
    return sorted(((round(g.length, 3), *(round(v, 2) for v in (*g.coords[0], *g.coords[-1]))) for g in found), reverse=True)


def main(files):
    """🔎️ Prints the open stretches of every house and tells whether there are none."""
    total = 0
    for file in files:
        asset = json.load(open(file, encoding="utf-8"))["asset"]
        for drawing in asset["representations"]["50"]["drawings"]:
            if drawing["kind"] not in ("floor-plan", "section"):
                continue
            found = open_edges(asset, drawing)
            total += len(found)
            if found:
                print(asset["id"], drawing["id"], len(found), found[:9])
    print("open stretches", total)
    return total


if __name__ == "__main__":
    sys.exit(1 if main(sys.argv[1:]) else 0)
