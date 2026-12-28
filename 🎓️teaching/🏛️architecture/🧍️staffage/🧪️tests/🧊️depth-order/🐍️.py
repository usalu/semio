"""🐍️ Oracle of the depth ordering: shapely places the rectangle profiles of the plan and the front by the hand-computed world angle of their bone, reads the nearest depth (top in the plan, foremost point in the front) and rebuilds the paint order with its own topological sort; the stated orders and the elevation come from the hand-computed vectors. For a turned group shapely rotates and moves the profiles, clips each pair to the strip they share and compares the nearest
points there.

@see https://shapely.readthedocs.io/en/stable/manual.html
@see ./🥒️.feature
"""
import json
import math
from graphlib import TopologicalSorter
from pathlib import Path

from shapely import affinity
from shapely.geometry import LineString, MultiPoint, Point, box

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


GROUP = DATA["turned"]
TURN_DEG = 30
REST_FRAMES = {"pelvis": ((0, 1), (-1, 0)), "thigh-l": ((0, -1), (1, 0))}


def placed(shape, pose):
    (ux, uy), (vx, vy) = REST_FRAMES[shape["bone"]]
    corners = [(x * ux + y * vx, x * uy + y * vy) for x in (shape["x"], shape["x"] + shape["w"]) for y in (shape["y"], shape["y"] + shape["h"])]
    turned = affinity.rotate(MultiPoint(corners).convex_hull, GROUP["rootDeg"][pose], origin=(0, 0))
    shift = GROUP["rootShiftM"].get(pose, [0, 0])
    return affinity.translate(turned, shift[0], shift[1])


def covering(view, first, second, pose):
    axis = 0 if view == "plan" else 1
    a, b = placed(first, pose), placed(second, pose)
    low = max(a.bounds[axis], b.bounds[axis])
    high = min(a.bounds[axis + 2], b.bounds[axis + 2])
    if high - low <= 1e-9:
        return 0
    strip = box(low, -10, high, 10) if view == "plan" else box(-10, low, 10, high)
    near = 3 if view == "plan" else 2
    difference = a.intersection(strip).bounds[near] - b.intersection(strip).bounds[near]
    return 1 if difference > 1e-4 else -1


def turned_order(view, pose):
    shapes = sorted(GROUP["shapes"][view], key=lambda s: s["z"])
    turned = view != "elevation" and math.cos(math.radians(GROUP["rootDeg"][pose])) < math.cos(math.radians(TURN_DEG))
    if not turned:
        return [s["id"] for s in shapes]
    after = TopologicalSorter()
    for i, first in enumerate(shapes):
        after.add(first["id"])
        for second in shapes[i + 1 :]:
            side = covering(view, first, second, pose)
            if side == 1:
                after.add(first["id"], second["id"])
            elif side == -1:
                after.add(second["id"], first["id"])
    return list(after.static_order())


def turned_group(ctx):
    views = ("elevation", "front", "plan")
    return Outcome({"derived": {pose: {view: turned_order(view, pose) for view in views} for pose in GROUP["rootDeg"]}, "stated": GROUP["order"]})


def strokes_section(shape, pose):
    z0, z1 = shape["solid"]["z0"], shape["solid"]["z1"]
    us = [shape["x"], shape["x"] + shape["w"]] if shape["kind"] == "rect" else [p[0] for p in shape["points"]]
    ws = [shape["y"], shape["y"] + shape["h"]] if shape["kind"] == "rect" else [p[1] for p in shape["points"]]
    corners = [(-v, u, w) for u, w in zip(us, ws) for v in (z0, z1)] if shape["kind"] == "poly" else [(-v, u, w) for u in us for v in (z0, z1) for w in ws]
    angle = math.radians(GROUP["rootDeg"][pose])
    shift = GROUP["rootShiftM"].get(pose, [0, 0])
    return [(x * math.cos(angle) - y * math.sin(angle) + shift[0], x * math.sin(angle) + y * math.cos(angle) + shift[1], w) for x, y, w in corners]


def extent(shape, view, pose):
    flat = [(w, y) if view == "front" else (x, w) for x, y, w in strokes_section(shape, pose)]
    hull = MultiPoint(flat).convex_hull
    turned = math.cos(math.radians(GROUP["rootDeg"][pose])) < math.cos(math.radians(TURN_DEG))
    return None if not turned and hull.area < 1e-9 else [round(value * 1000) for value in hull.bounds]


def stroke_over_pane(stroke, pane, pose):
    section = MultiPoint([(x, y) for x, y, _ in strokes_section(pane, pose)]).convex_hull
    z0, z1 = stroke["solid"]["z0"], stroke["solid"]["z1"]
    (ua, _), (ub, _) = stroke["points"]
    angle = GROUP["rootDeg"][pose]
    shift = GROUP["rootShiftM"].get(pose, [0, 0])
    ends = [affinity.translate(affinity.rotate(LineString([(-v, ua), (-v, ub)]) if ua != ub else Point(-v, ua), angle, origin=(0, 0)), shift[0], shift[1]) for v in (z0, z1)]
    near = max(ends, key=lambda end: end.centroid.x)
    samples = [near.interpolate((k + 0.5) / 200, normalized=True) for k in range(200)] if near.geom_type == "LineString" else [near]
    over = under = 0
    for sample in samples:
        ray = section.intersection(LineString([(-2, sample.y), (2, sample.y)]))
        if ray.is_empty:
            continue
        if sample.x >= ray.bounds[2] - 1e-4:
            over += 1
        else:
            under += 1
    return None if abs(over - under) * 3 <= over + under else over > under


def strokes_on_a_pane(ctx):
    group = DATA["strokes"]
    order, extents = {}, {}
    for pose in group["order"]:
        shapes = sorted(group["shapes"]["front"], key=lambda s: s["z"])
        turned = math.cos(math.radians(GROUP["rootDeg"][pose])) < math.cos(math.radians(TURN_DEG))
        pane = next(s for s in shapes if s["id"] == "pane")
        after = TopologicalSorter()
        for i, first in enumerate(shapes):
            after.add(first["id"])
            for second in shapes[i + 1 :]:
                side = None
                if turned and pane in (first, second):
                    stroke = second if first is pane else first
                    over = stroke_over_pane(stroke, pane, pose)
                    side = None if over is None else over == (stroke is second)
                if side is False:
                    after.add(first["id"], second["id"])
                else:
                    after.add(second["id"], first["id"])
        extents[pose] = {view: {s["id"]: extent(s, view, pose) for s in group["shapes"][view]} for view in ("front", "plan")}
        order[pose] = {"front": [i for i in after.static_order() if extents[pose]["front"][i] is not None]}
    assert order == {pose: {"front": [i for i in stated["front"] if extents[pose]["front"][i] is not None]} for pose, stated in group["order"].items()}
    return Outcome({"order": order, "extents": extents})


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
        .oracle("turned-group", turned_group)
        .oracle("strokes-on-a-pane", strokes_on_a_pane)
    )
