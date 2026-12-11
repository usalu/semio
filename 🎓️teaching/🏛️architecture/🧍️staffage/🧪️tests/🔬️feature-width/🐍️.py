"""🔬️ Oracle of the minimum feature width: shapely erodes (`erosion`: twice the largest inscribed radius, found by bisection on the buffer) or opens (`opening`: the smallest width whose opening removes more than max(1 % of the area, (minFeature/2)²) + 4(1 − π/4)(w/2)², the criterion of the measure) every shape.

@see https://shapely.readthedocs.io/en/stable/manual.html#object.buffer
@see ./🥒️.feature
"""
import json
import math
from pathlib import Path

from shapely.geometry import Polygon

from semio_repo_test import Adapter, Outcome

ROOT = Path(__file__).resolve().parent.parent.parent
VECTORS = json.loads((ROOT / "🧫️fixtures/🔬️feature-width/🔣️.json").read_text(encoding="utf-8"))
MIN_FEATURE = VECTORS["minFeatureMm"]


def tolerance(expected):
    return max(VECTORS["relativeTolerance"] * expected, VECTORS["absoluteToleranceMm"])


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
    area = shape.area
    allowed = max(0.01 * area, (MIN_FEATURE / 2) ** 2)

    def thin(width):
        opened = shape.buffer(-width / 2, join_style="round").buffer(width / 2, join_style="round")
        return shape.difference(opened).area > allowed + 4 * (1 - math.pi / 4) * (width / 2) ** 2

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


def measured(case):
    return (erosion if case["oracle"] == "erosion" else opening)(polygon(case["rings"]))


def by_name(name):
    return next(case for case in VECTORS["cases"] if case["name"] == name)


def verdicts(cases):
    return [{"name": case["name"], "withinTolerance": abs(measured(case) - case["widthMm"]) <= tolerance(case["widthMm"])} for case in cases]


def small_shapes(ctx):
    return Outcome(verdicts([case for case in VECTORS["cases"] if case["oracle"] == "erosion"]))


def thin_finger(ctx):
    return Outcome(verdicts([case for case in VECTORS["cases"] if case["oracle"] == "opening"]))


def widths_grow(ctx):
    widths = [measured(by_name(name)) for name in VECTORS["monotone"]]
    return Outcome([{"name": name, "increasing": index == 0 or widths[index] > widths[index - 1] + 0.01} for index, name in enumerate(VECTORS["monotone"])])


def scratch_reuse(ctx):
    cases = VECTORS["cases"][:8]
    first = [measured(case) for case in cases]
    reversed_ = [measured(case) for case in reversed(cases)][::-1]
    fresh = [measured(case) for case in cases]
    return Outcome({"reversedEqualsFirst": reversed_ == first, "freshEqualsFirst": fresh == first})


def suitability_follows(ctx):
    profiles = json.loads((ROOT / "🗂️catalog/🖨️print-profiles/🔣️.json").read_text(encoding="utf-8"))
    profile = next(candidate for candidate in profiles["profiles"] if candidate["id"] == profiles["defaultProfile"])
    sample = json.loads((ROOT / "🧫️fixtures/👤️sample-figure/🔣️.json").read_text(encoding="utf-8"))["asset"]
    before = any(shape["id"] == "sliver" for shape in sample["representations"]["100"]["geometry"]["elevation"])
    scale = 1000 / 100
    sliver = Polygon([(0, 0), (0.2 * scale, 0), (0.2 * scale, 0.0003 * scale), (0, 0.0003 * scale)])
    return Outcome({"firstFlagsSliver": before, "secondFlagsSliver": erosion(sliver) < profile["minFeatureMm"]})


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("small-shapes", small_shapes)
        .oracle("thin-finger", thin_finger)
        .oracle("widths-grow", widths_grow)
        .oracle("scratch-reuse", scratch_reuse)
        .oracle("suitability-follows", suitability_follows)
    )
