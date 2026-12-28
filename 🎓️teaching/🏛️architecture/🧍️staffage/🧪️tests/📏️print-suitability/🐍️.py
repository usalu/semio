"""📏️ Oracle of the print suitability: shapely builds the inked paper geometry of the rectangles and of the slit shape and measures exact distances and widths.

Every outline is grown by half its pen (mitre joins); a gap is the distance between two inked areas (zero when they touch or overlap), a feature the smaller extent of a filled
rectangle plus its pen, a negative-space sliver the diameter of the largest circle inside the white part the convex hull adds to the inked silhouette. The profile values and the
required geometry of a representation are read from the catalog document and from the schema.

@see https://shapely.readthedocs.io/en/stable/manual.html#shapely.distance
@see https://shapely.readthedocs.io/en/stable/reference/shapely.maximum_inscribed_circle.html
@see ./🥒️.feature
"""
import json
from itertools import combinations
from pathlib import Path

import shapely
from shapely.geometry import Polygon, box

from semio_repo_test import Adapter, Outcome

ROOT = Path(__file__).resolve().parent.parent.parent
PROFILES = json.loads((ROOT / "🗂️catalog/🖨️print-profiles/🔣️.json").read_text(encoding="utf-8"))
PROFILE = next(profile for profile in PROFILES["profiles"] if profile["id"] == PROFILES["defaultProfile"])
SCHEMA = json.loads((ROOT / "🧬️schema/🔣️.json").read_text(encoding="utf-8"))
JOIN = 1e-9
PENS = {
    500: {"body": 0.18, "detail": 0.13},
    200: {"body": 0.25, "detail": 0.13},
    100: {"body": 0.35, "detail": 0.18},
    50: {"body": 0.5, "detail": 0.25},
}
DEFAULT = [("figure", "body", 0.0, 0.25, 1.8), ("detail", "detail", 0.0, 0.25, 0.5)]


def rect(identifier, x, w, h=0.5, role="body", pen=None):
    return {"id": identifier, "role": role, "x": x, "w": w, "h": h, "pen": pen}


def ink(shape, denominator):
    scale = 1000 / denominator
    pen = shape["pen"] if shape["pen"] is not None else PENS[denominator][shape["role"]]
    half = pen / 2
    return box(shape["x"] * scale - half, -half, (shape["x"] + shape["w"]) * scale + half, shape["h"] * scale + half), pen


def violations(shapes, denominator, hatch=None):
    """📐️ Every stroke, hatch, feature and gap violation of a list of rectangles, sorted by check and shape names."""
    scale = 1000 / denominator
    found = []
    inked = {}
    for shape in shapes:
        polygon, pen = ink(shape, denominator)
        inked[shape["id"]] = polygon
        if pen < PROFILE["minStrokeMm"] - 1e-9:
            found.append(("stroke", [shape["id"]], pen))
        if shape.get("hatch"):
            if hatch["penMm"] < PROFILE["minStrokeMm"] - 1e-9:
                found.append(("stroke", [shape["id"]], hatch["penMm"]))
            if hatch["spacingMm"] < PROFILE["minHatchSpacingMm"] - 1e-9:
                found.append(("hatch", [shape["id"]], hatch["spacingMm"]))
        width = min(shape["w"], shape["h"]) * scale + pen
        if width < PROFILE["minFeatureMm"] - 1e-9:
            found.append(("feature", [shape["id"]], width))
    for (first, a), (second, b) in combinations(inked.items(), 2):
        distance = shapely.distance(a, b)
        if JOIN < distance < PROFILE["minGapMm"]:
            found.append(("gap", [first, second], distance))
    return sorted(found, key=lambda item: (item[0], item[1]))


def names(found, check=None):
    return [item[1] for item in found if check is None or item[0] == check]


def the_well_separated(ctx):
    rows = []
    for denominator in [500, 200, 100, 50]:
        found = violations([rect("a", 0, 0.25, 1.8), rect("b", 0.5, 0.25), rect("c", 1, 0.25, 0.5, "detail")], denominator)
        rows.append({"denominator": denominator, "violations": names(found), "suitable": not found})
    return Outcome(rows)


def shared_boundary(ctx):
    edge = json.loads((ROOT / "🧫️fixtures/🕳️valid-range-coverage/🔣️.json").read_text(encoding="utf-8"))["sharedBoundary"]
    drawings = []
    for drawing in edge["drawings"]:
        found = violations([rect(drawing["id"], 0, drawing["widthM"], 0.5, "body", edge["penMm"])], edge["denominator"])
        feature = [item for item in found if item[0] == "feature"]
        drawings.append({"id": drawing["id"], "features": names(feature), "measuredMm": round(feature[0][2], 6)})
    coarse = edge["drawings"][1]
    replaced = violations([rect(coarse["id"], 0, coarse["widthM"], 0.5, "body", edge["penMm"])], edge["denominator"])
    return Outcome({"drawings": drawings, "replaced": names(replaced, "feature")})


def touching(ctx):
    return Outcome({
        "touching": names(violations([rect("a", 0, 0.25), rect("b", 0.25, 0.25)], 50), "gap"),
        "overlapping": names(violations([rect("a", 0, 0.25), rect("b", 0.2575, 0.25)], 50), "gap"),
    })


def zero_gap(ctx):
    joins = []
    for denominator in [20, 25, 30, 40, 50, 60, 75, 100, 125, 150, 200, 250, 300, 500]:
        for first in [0.25, 0.3, 0.1, 0.7]:
            second = first + (0.5 * denominator) / 1000
            joins.append({"denominator": denominator, "first": first, "gaps": names(violations([rect("a", 0, first, 0.5, "body", 0.5), rect("b", second, 0.25, 0.5, "body", 0.5)], denominator), "gap")})
    reported = []
    for denominator in [20, 50, 100, 500]:
        second = 0.25 + ((0.5 + 0.02) * denominator) / 1000
        gaps = [item for item in violations([rect("a", 0, 0.25, 0.5, "body", 0.5), rect("b", second, 0.25, 0.5, "body", 0.5)], denominator) if item[0] == "gap"]
        reported.append({"denominator": denominator, "gaps": names(gaps), "measuredMm": round(gaps[0][2], 6)})
    return Outcome({"joins": joins, "reported": reported})


def white_gap(ctx):
    gap = next(item for item in violations([rect("a", 0, 0.25), rect("b", 0.38, 0.25, 0.5, "detail")], 500) if item[0] == "gap")
    return Outcome({"shapes": sorted(gap[1]), "measuredMm": round(gap[2], 3), "requiredMm": PROFILE["minGapMm"], "located": True})


def slit_width(points, denominator, pen):
    outline = Polygon([(x * 1000 / denominator, y * 1000 / denominator) for x, y in points])
    silhouette = outline.buffer(pen / 2, join_style=2)
    white = [piece for piece in shapely.get_parts(silhouette.convex_hull.difference(silhouette))]
    narrowest = min(white, key=lambda piece: shapely.minimum_clearance(piece)) if white else None
    if narrowest is None:
        return None
    circle = shapely.maximum_inscribed_circle(narrowest, tolerance=1e-4)
    return {"widthMm": shapely.length(circle) * 2, "xMm": narrowest.centroid.x}


def sliver(ctx):
    narrow = slit_width([[0, 0], [0.3, 0], [0.3, 0.5], [0.166, 0.5], [0.166, 0.05], [0.134, 0.05], [0.134, 0.5], [0, 0.5]], 50, 0.5)
    wide = slit_width([[0, 0], [0.3, 0], [0.3, 0.5], [0.2, 0.5], [0.2, 0.05], [0.1, 0.05], [0.1, 0.5], [0, 0.5]], 50, 0.5)
    return Outcome({"belowMinimum": bool(narrow["widthMm"] < PROFILE["minGapMm"]), "xMm": round(float(narrow["xMm"])), "wide": [] if wide["widthMm"] >= PROFILE["minGapMm"] else [["negative-space"]]})


def thin(ctx):
    shapes = [dict(rect("sliver", 0, 0.05, 1), pen=0.05), dict(rect("hatched", 1, 0.5, 0.5), pen=0.05, hatch="h")]
    found = violations(shapes, 500, hatch={"spacingMm": 0.2, "penMm": 0.1})
    feature = next(item for item in found if item[0] == "feature")
    hatch = next(item for item in found if item[0] == "hatch")
    return Outcome({"checks": sorted({item[0] for item in found}), "featureMm": round(feature[2], 3), "hatchMm": hatch[2], "minStrokeMm": min(item[2] for item in found if item[0] == "stroke")})


def drawing_at_rest(ctx):
    vectors = json.loads((ROOT / "🧫️fixtures/🏛️drawing-print/🔣️.json").read_text(encoding="utf-8"))
    scale = 1000 / vectors["denominator"]
    half = vectors["penMm"] / 2

    def slivers(drawing, dx):
        placed = [(r, box((r["x"] + (dx if r["bone"] == "leaf" else 0)) * scale, r["y"] * scale, (r["x"] + r["w"] + (dx if r["bone"] == "leaf" else 0)) * scale, (r["y"] + r["h"]) * scale)) for r in drawing["rects"]]
        found = []
        for shape, polygon in placed:
            cover = shapely.union_all([other.buffer(half, join_style=2) for above, other in placed if above["z"] > shape["z"]])
            visible = polygon.difference(cover)
            left, bottom, right, top = visible.bounds
            if min(right - left, top - bottom) + vectors["penMm"] < PROFILE["minFeatureMm"]:
                found.append([shape["id"]])
        return found

    rest = [slivers(drawing, 0.0) for drawing in vectors["drawings"]]
    posed = [slivers(drawing, vectors["openDxM"]) for drawing in vectors["drawings"]]
    return Outcome({
        "findings": [{"code": "drawing-feature", "drawing": drawing["id"], "shapes": shapes} for drawing, found in zip(vectors["drawings"], rest) for shapes in found],
        "drawn": [not found for found in rest],
        "allPoses": [[[shape] for shape in sorted({s for found in (a + b) for s in found})] for a, b in zip(rest, posed)],
    })


def stripped(ctx):
    required = SCHEMA["$defs"]["AuthoredRepresentation"]["properties"]["geometry"]["required"]
    return Outcome({"refuses": "front" in required and "plan" in required})


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("well-separated-shapes-pass", the_well_separated)
        .oracle("shared-print-boundary", shared_boundary)
        .oracle("touching-and-overlapping-ink-joins", touching)
        .oracle("zero-ink-gap-is-a-join", zero_gap)
        .oracle("white-gap-between-shapes", white_gap)
        .oracle("negative-space-sliver", sliver)
        .oracle("thin-parts-pens-and-hatches", thin)
        .oracle("drawing-measured-at-rest", drawing_at_rest)
        .oracle("stripped-geometry-is-refused", stripped)
    )
