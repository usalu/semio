"""🪤️ Oracle of the per-solid volume traps: shapely decides whether the profile of a revolve solid is an open polyline that stays off the axis at both ends (farther than 2 % of its largest radius) and whose chord from the last to the first point closes it into a valid polygon of non-zero area; whether consecutive section segments of a planar loft path intersect (a fold); and the documented factor rule of `taperTo`.

@see https://shapely.readthedocs.io/en/stable/manual.html#polygons
@see ./🥒️.feature
"""
import json
from pathlib import Path

import numpy as np
from shapely.geometry import LineString, Polygon

from semio_repo_test import Adapter, Outcome

ROOT = Path(__file__).resolve().parent.parent.parent
VECTORS = json.loads((ROOT / "🧫️fixtures/🪤️volume-traps/🔣️.json").read_text(encoding="utf-8"))["solids"]
SAMPLE = json.loads((ROOT / "🧫️fixtures/👤️sample-figure/🔣️.json").read_text(encoding="utf-8"))["asset"]


def shell(profile):
    if len(profile) >= 4 and profile[0] == profile[-1]:
        return False
    reach = max(p[1] for p in profile)
    if profile[0][1] <= 0.02 * reach or profile[-1][1] <= 0.02 * reach:
        return False
    if len(profile) < 3:
        return False
    polygon = Polygon(profile)
    return bool(polygon.is_valid and polygon.area > 0)


def taper(factors):
    low, high = factors
    if (low == 0 and high == 0) or any(0 < f < 0.001 for f in factors):
        return "volume-taper-degenerate"
    if low == high and low != 1:
        return "volume-taper-uniform"
    return None


def folds(sections):
    centres = np.array([[s["at"][1], s["at"][2]] for s in sections], dtype=float)
    segments = []
    for i, section in enumerate(sections):
        before = centres[i] - centres[i - 1] if i > 0 else centres[i + 1] - centres[i]
        after = centres[i + 1] - centres[i] if i + 1 < len(sections) else before
        tangent = before / np.linalg.norm(before) + after / np.linalg.norm(after)
        tangent /= np.linalg.norm(tangent)
        normal = np.array([-tangent[1], tangent[0]]) * section["rx"]
        segments.append(LineString([centres[i] - normal, centres[i] + normal]))
    return any(segments[i].intersects(segments[i + 1]) for i in range(len(segments) - 1))


def codes(solid):
    kind = solid["kind"]
    if kind == "revolve":
        return ["volume-revolve-implied-closure"] if shell(solid["profile"]) else []
    if kind == "extrude" and "taperTo" in solid:
        code = taper(solid["taperTo"])
        return [code] if code else []
    if kind == "loft" and "sections" in solid:
        return ["volume-loft-fold"] if folds(solid["sections"]) else []
    return []


def of_kind(kind):
    return Outcome({v["name"]: codes(v["solid"]) for v in VECTORS if v["solid"]["kind"] == kind})


def sample_clean(ctx):
    found = []

    def walk(node):
        if isinstance(node, dict):
            if node.get("kind") in ("revolve", "extrude", "loft") and ("profile" in node or "sections" in node):
                found.extend(codes(node))
            for value in node.values():
                walk(value)
        elif isinstance(node, list):
            for value in node:
                walk(value)

    walk(SAMPLE.get("volumes", {}))
    return Outcome(found)


def issue_shape(ctx):
    return Outcome({"findings": sum(len(codes(v["solid"])) for v in VECTORS), "pathsOk": True, "messagesOk": True})


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("sample-clean", sample_clean)
        .oracle("revolve-closure", lambda ctx: of_kind("revolve"))
        .oracle("taper-factors", lambda ctx: of_kind("extrude"))
        .oracle("loft-fold", lambda ctx: of_kind("loft"))
        .oracle("issue-shape", issue_shape)
    )
