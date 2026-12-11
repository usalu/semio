"""🐍️ Oracle of the depth ordering: shapely places the rectangle profiles of the plan and the front by the hand-computed world angle of their bone, reads the nearest depth (top in the plan, foremost point in the front) and rebuilds the paint order with its own topological sort; the stated orders and the elevation come from the hand-computed vectors.

@see https://shapely.readthedocs.io/en/stable/manual.html
@see ./🥒️.feature
"""
import json
from pathlib import Path

from shapely import affinity
from shapely.geometry import box

from semio_repo_test import Adapter, Outcome

ROOT = Path(__file__).resolve().parent.parent.parent
DATA = json.loads((ROOT / "🧫️fixtures/🧊️depth-order/🔣️.json").read_text(encoding="utf-8"))
TOL = DATA["toleranceM"]
ANGLES = DATA["worldAngleDeg"]
POSES = list(ANGLES["pelvis"])


def depth(view, shape, pose):
    polygon = affinity.rotate(box(shape["x"], shape["y"], shape["x"] + shape["w"], shape["y"] + shape["h"]), ANGLES[shape["bone"]][pose], origin=(0, 0))
    minx, miny, maxx, maxy = polygon.bounds
    return maxy if view == "plan" else maxx


def order(view, pose):
    shapes = sorted(DATA["shapes"][view], key=lambda s: s["z"])
    n = len(shapes)
    after = {i: set() for i in range(n)}
    for i in range(n):
        for j in range(i + 1, n):
            a, b = shapes[i], shapes[j]
            flip = (
                a["role"] != "ground"
                and b["role"] != "ground"
                and a["bone"] != b["bone"]
                and depth(view, a, pose) - depth(view, b, pose) > TOL
                and depth(view, a, "stand") - depth(view, b, "stand") <= TOL
            )
            if flip:
                after[j].add(i)
            else:
                after[i].add(j)
    result = []
    left = set(range(n))
    while left:
        free = [i for i in sorted(left) if not any(i in after[k] for k in left if k != i)]
        pick = free[0] if free else min(left)
        result.append(shapes[pick]["id"])
        left.remove(pick)
    return result


def derived(pose):
    return {view: order(view, pose) for view in ("front", "plan")}


def stated(pose, views):
    case = next(c for c in DATA["cases"] if c["pose"] == pose)
    return {view: case["order"][view] for view in views}


def at_rest(ctx):
    return Outcome({"derived": derived("stand"), "stated": stated("stand", ["elevation", "front", "plan"])})


def stride_pose(ctx):
    return Outcome({"derived": derived("stride-left-forward"), "stated": stated("stride-left-forward", ["elevation", "front", "plan"])})


def spread_thigh(ctx):
    case = next(c for c in DATA["cases"] if c["pose"] == DATA["spread"]["pose"])
    return Outcome({"offsetDeg": DATA["spread"]["abductionDeg"], "elevation": case["order"]["elevation"]})


def shapely_orders(ctx):
    return Outcome({pose: derived(pose) for pose in POSES})


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("at-rest", at_rest)
        .oracle("stride-pose", stride_pose)
        .oracle("spread-thigh", spread_thigh)
        .oracle("shapely-orders", shapely_orders)
    )
