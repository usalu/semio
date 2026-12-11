"""🔺️ Oracle of the polygon union: shapely `unary_union` (GEOS) builds the union of every vector and answers its number of rings and its area, without sharing code with the owned union or with polygon-clipping.

The bead masses are generated here with the same linear congruential generator as the subject and shapely's own convex hull.

@see https://shapely.readthedocs.io/en/stable/manual.html#shapely.ops.unary_union
@see ./🥒️.feature
"""
import json
import math
from pathlib import Path

from shapely.geometry import MultiPoint, Polygon
from shapely.ops import unary_union

from semio_repo_test import Adapter, Outcome

ROOT = Path(__file__).resolve().parent.parent.parent
VECTORS = json.loads((ROOT / "🧫️fixtures/🔺️polygon-union/🔣️.json").read_text(encoding="utf-8"))
CASES = VECTORS["cases"]
SLIVERS = VECTORS["slivers"]


def significant(value, digits):
    return 0 if value < 1e-6 else float(f"{value:.{digits}g}")


def union_of(polygons):
    return unary_union([Polygon(ring).buffer(0) for ring in polygons])


def ring_count(union):
    if union.is_empty:
        return 0
    parts = list(union.geoms) if hasattr(union, "geoms") else [union]
    return sum(1 + len(part.interiors) for part in parts)


def case_row(case):
    union = union_of(case["polygons"])
    return {"rings": ring_count(union), "area": significant(union.area, 5)}


def sliver_row(sliver):
    return {"rings": sliver["rings"], "area": significant(union_of(sliver["polygons"]).area, 5)}


def group(cases, slivers):
    return lambda ctx: Outcome([case_row(CASES[i]) for i in cases] + [sliver_row(SLIVERS[i]) for i in slivers])


def duplicate_points(ctx):
    union = union_of([[(0, 0), (1, 0), (1, 0), (1, 1), (0, 1), (0, 0)]])
    return Outcome({"rings": ring_count(union), "area": significant(union.area, 8)})


def no_area(ctx):
    return Outcome({"rings": ring_count(union_of([[(0, 0), (1, 0), (2, 0)]]))})


def bead_mass(step, seed, ellipsoids):
    state = [seed]

    def random():
        state[0] = (state[0] * 1664525 + 1013904223) % 4294967296
        return state[0] / 4294967296

    tilt = math.radians(random() * 90)
    turn = math.radians(random() * 180)
    bodies = []
    for _ in range(ellipsoids):
        rx, ry, rz = (0.1 + random() * 0.4 for _ in range(3))
        centre = [(random() - 0.5) * 0.8 for _ in range(3)]
        rings = []
        latitude = -90 + step
        while latitude < 90 - 1e-9:
            a = math.radians(latitude)
            ring = []
            for i in range(48):
                t = 2 * math.pi * i / 48
                x = rz * math.sin(a) + centre[0]
                y = ry * math.cos(a) * math.sin(t) + centre[1]
                z = rx * math.cos(a) * math.cos(t) + centre[2]
                x2 = x * math.cos(turn) - z * math.sin(turn)
                z2 = x * math.sin(turn) + z * math.cos(turn)
                ring.append((x2, y * math.cos(tilt) - z2 * math.sin(tilt)))
            rings.append(ring)
            latitude += step
        for i in range(len(rings) - 1):
            bodies.append(list(MultiPoint(rings[i] + rings[i + 1]).convex_hull.exterior.coords))
    return bodies


def bead_masses(ctx):
    rows = []
    for step in (4, 2, 13):
        for seed in range(1, 9):
            union = union_of(bead_mass(step, seed * 7919, 2 + (seed % 6)))
            rows.append({"area": significant(union.area, 7), "bounds": [float(f"{value:.8f}") for value in union.bounds]})
    return Outcome(rows)


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("agave-profiles", group([0, 1, 2, 6, 7, 8], []))
        .oracle("frost-sag-leaf", group([3], []))
        .oracle("thin-slivers", group([], [0, 1, 2]))
        .oracle("nanometre-coincident-edges", group([], [3, 4, 5, 6]))
        .oracle("non-parallel-overlaps", group([], [7, 8, 9, 10]))
        .oracle("micrometre-resolution", group([], [11, 12, 13, 14, 15, 16]))
        .oracle("near-vertical-prisms", group([4, 5], [17]))
        .oracle("duplicate-points", duplicate_points)
        .oracle("no-area", no_area)
        .oracle("bead-masses", bead_masses)
    )
