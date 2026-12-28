"""📍️ Oracle of the worst point of a silhouette gate: shapely densifies the outlines of the drawing and of the body and takes the point of either farthest from the other.

@see https://shapely.readthedocs.io/en/stable/reference/shapely.segmentize.html
@see ./🥒️.feature
"""
import json
from pathlib import Path

import shapely
from shapely.geometry import Polygon

from semio_repo_test import Adapter, Outcome

ROOT = Path(__file__).resolve().parents[2]
DATA = json.loads((ROOT / "🧫️fixtures" / "📍️silhouette-worst-point" / "🔣️.json").read_text(encoding="utf8"))


def worst_point(ctx):
    out = []
    for case in DATA["cases"]:
        rims = {side: Polygon(case[side]).exterior for side in ("drawing", "body")}
        found = []
        for side, other in (("drawing", "body"), ("body", "drawing")):
            for x, y in shapely.segmentize(rims[side], DATA["cellM"]).coords:
                found.append((rims[other].distance(shapely.Point(x, y)), x, y, side))
        distance, x, y, side = max(found, key=lambda item: item[0])
        out.append({"name": case["name"], "xM": round(x, 1), "yM": round(y, 1), "distanceM": round(distance, 2), "side": side})
    return Outcome(out)


def adapter() -> Adapter:
    return Adapter("python").oracle("worst-point-of-a-fin-and-a-notch", worst_point)
