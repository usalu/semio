"""🧊️ Oracle of the solid placements: shapely rotates the rectangle profile (0.45 m along the bone, 0.05 m to its side) by the world angle of the bone and builds the mirrored, circular, elliptic (`lateralScale`) and rectangular solids.

It answers the three scenarios with its own extents: whether they lie within the tolerance of the hand-computed vectors, the ratios of the elliptic solids and the extents themselves.

@see https://shapely.readthedocs.io/en/stable/manual.html#affine-transformations
@see ./🥒️.feature
"""
import json
from pathlib import Path

from shapely import affinity
from shapely.geometry import Point, box
from shapely.ops import unary_union

from semio_repo_test import Adapter, Outcome

DATA = json.loads((Path(__file__).resolve().parent.parent.parent / "🧫️fixtures" / "🧊️solid-placements" / "🔣️.json").read_text(encoding="utf-8"))
EDGES = ("minX", "maxX", "minY", "maxY")
VIEWS = ("front", "plan")


def extent(g):
    minx, miny, maxx, maxy = g.bounds
    return {"minX": minx, "maxX": maxx, "minY": miny, "maxY": maxy}


def solid(view, shape, profile):
    s = shape["solid"]
    minx, miny, maxx, maxy = profile.bounds
    if s["kind"] == "extruded":
        return box(s["z0"], miny, s["z1"], maxy) if view == "front" else box(minx, s["z0"], maxx, s["z1"])
    lateral = s.get("lateralScale", 1)
    if view == "plan":
        reach = max(abs(minx - s["axisX"]), abs(maxx - s["axisX"]))
        return affinity.scale(Point(s["axisX"], s.get("axisZ", 0)).buffer(reach, 256), yfact=lateral, origin=(s["axisX"], s.get("axisZ", 0)))
    moved = affinity.scale(affinity.translate(profile, -s["axisX"], 0), xfact=lateral, origin=(0, 0))
    return unary_union([moved, affinity.scale(moved, xfact=-1, origin=(0, 0))]) if s.get("mirror") else moved


def extents(pose):
    angle = DATA["bones"]["thigh-l"]["worldAngleDeg"][pose]
    profile = affinity.rotate(box(0, 0, 0.45, 0.05), angle, origin=(0, 0))
    return {view: {shape["id"]: extent(solid(view, shape, profile)) for shape in DATA["shapes"][view]} for view in VIEWS}


def tolerance(shape_id):
    return DATA["ovalToleranceM"] if shape_id.endswith("crown") else DATA["toleranceM"]


def hand_computed_vectors(ctx):
    rows = []
    for case in DATA["cases"]:
        found = extents(case["pose"])
        for view in VIEWS:
            for shape_id, expected in case[view].items():
                rows.append({"pose": case["pose"], "view": view, "id": shape_id, "withinTolerance": all(abs(found[view][shape_id][edge] - expected[edge]) <= tolerance(shape_id) for edge in EDGES)})
    return Outcome(rows)


def elliptic_revolution(ctx):
    rows = []
    for case in DATA["cases"]:
        f = extents(case["pose"])
        width = lambda e: e["maxX"] - e["minX"]
        depth = lambda e: e["maxY"] - e["minY"]
        rows.append({
            "pose": case["pose"],
            "frontWidthRatio": round(width(f["front"]["oval"]) / width(f["front"]["canopy"]), 3),
            "halfDistanceRatio": round(f["front"]["oval-half"]["minX"] / f["front"]["half"]["minX"], 3),
            "planSideReachRatio": round(depth(f["plan"]["oval-crown"]) / depth(f["plan"]["crown"]), 3),
        })
    return Outcome(rows)


def shapely_extents(ctx):
    return Outcome({case["pose"]: extents(case["pose"]) for case in DATA["cases"]})


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("hand-computed-vectors", hand_computed_vectors)
        .oracle("elliptic-revolution", elliptic_revolution)
        .oracle("shapely-extents", shapely_extents)
    )
