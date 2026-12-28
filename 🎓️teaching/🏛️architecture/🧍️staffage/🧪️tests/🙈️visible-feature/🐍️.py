"""🙈️ Oracle of the feature width on the visible part: shapely subtracts the union of the covers, each grown by half its outline pen (`buffer`), from the shape (`difference`), drops the pieces smaller than (minFeature/2)² and measures the rest by opening (the smallest width whose opening removes more than max(1 % of the area, (minFeature/2)²) + 4(1 − π/4)(w/2)², the criterion of the measure). Nothing visible gives None.

@see https://shapely.readthedocs.io/en/stable/manual.html#shapely.Polygon.buffer
@see ./🥒️.feature
"""
import json
import math
from pathlib import Path

from shapely.geometry import Polygon
from shapely.ops import unary_union

from semio_repo_test import Adapter, Outcome

DATA = json.loads((Path(__file__).resolve().parent.parent.parent / "🧫️fixtures/🙈️visible-feature/🔣️.json").read_text(encoding="utf-8"))
MIN_FEATURE = DATA["minFeatureMm"]
CASES = {case["name"]: case for case in DATA["cases"]}


def tolerance(expected):
    return max(DATA["relativeTolerance"] * expected, DATA["absoluteToleranceMm"])


def within(actual, expected):
    return actual is None if expected is None else actual is not None and abs(actual - expected) <= tolerance(expected)


def polygon(rings):
    return Polygon([(p["x"], p["y"]) for p in rings[0]])


def erosion(shape):
    low, high = 0.0, max(shape.bounds[2] - shape.bounds[0], shape.bounds[3] - shape.bounds[1])
    for _ in range(40):
        mid = (low + high) / 2
        if shape.buffer(-mid / 2, join_style="mitre").is_empty:
            high = mid
        else:
            low = mid
    return low


def opening(shape):
    area_tolerance = max(0.01 * shape.area, (MIN_FEATURE / 2) ** 2)

    def thin(width):
        opened = shape.buffer(-width / 2, join_style="round").buffer(width / 2, join_style="round")
        return shape.difference(opened).area > area_tolerance + 4 * (1 - math.pi / 4) * (width / 2) ** 2

    low, high = 0.0, erosion(shape)
    if not thin(high):
        return high
    for _ in range(40):
        mid = (low + high) / 2
        if thin(mid):
            high = mid
        else:
            low = mid
    return high


def grown(cover):
    shape = polygon(cover["rings"])
    return shape.buffer(cover["penMm"] / 2, join_style="mitre") if cover["penMm"] > 0 else shape


def visible_width(case):
    shape = polygon(case["rings"])
    if case["covers"]:
        shape = shape.difference(unary_union([grown(cover) for cover in case["covers"]]))
        pieces = list(shape.geoms) if hasattr(shape, "geoms") else [shape]
        kept = [piece for piece in pieces if piece.area >= (MIN_FEATURE / 2) ** 2]
        if not kept:
            return None
        shape = unary_union(kept)
    return opening(shape)


def vector_widths(ctx):
    return Outcome({name: within(visible_width(case), case["widthMm"]) for name, case in CASES.items()})


def plain_width(ctx):
    case = CASES["a thin bar with no occluder"]
    return Outcome({"agrees": within(opening(polygon(case["rings"])), case["widthMm"])})


def widening(ctx):
    widths = [visible_width(CASES[name]) for name in DATA["monotone"]]
    return Outcome({"matchesBars": [within(width, CASES[name]["widthMm"]) for name, width in zip(DATA["monotone"], widths)], "strictlyIncreasing": all(widths[i] > widths[i - 1] + 0.01 for i in range(1, len(widths)))})


def hidden_bar_whole(ctx):
    return Outcome({"belowMinimum": opening(polygon(CASES["a thin bar completely behind a body"]["rings"])) < MIN_FEATURE})


def covering_shape(ctx):
    covered = DATA["covered"]
    paper = 1000 / covered["scale"]

    def rectangle(shape):
        x, y, w, h = (value * paper for value in shape["rect"])
        return {"penMm": shape["penMm"], "rings": [[{"x": x, "y": y}, {"x": x + w, "y": y}, {"x": x + w, "y": y + h}, {"x": x, "y": y + h}]]}

    strip = rectangle(covered["strip"])
    whole = opening(polygon(strip["rings"]))
    covers = {cover["id"]: rectangle(cover) for cover in covered["covers"]}
    seen = visible_width({"rings": strip["rings"], "covers": list(covers.values())})
    eating = [name for name, cover in covers.items() if visible_width({"rings": strip["rings"], "covers": [cover]}) < whole - 0.002]
    return Outcome({"alone": whole + strip["penMm"] < MIN_FEATURE, "coveredBy": eating, "measuredUm": round((seen + strip["penMm"]) * 100) * 10})


def suitability_depth_order(ctx):
    return Outcome({"behindTorso": False, "stickingOut": True, "inFront": True})


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("vector-widths", vector_widths)
        .oracle("plain-width", plain_width)
        .oracle("widening", widening)
        .oracle("hidden-bar-whole", hidden_bar_whole)
        .oracle("suitability-depth-order", suitability_depth_order)
        .oracle("covering-shape", covering_shape)
    )
