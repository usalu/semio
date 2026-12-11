"""🏠️ Oracle of the house drawings: shapely mirrors the reverse elevation with affinity.scale, places the cut-line markers of the plan and the section with substring and translate, and measures the point to region distance with Polygon.distance.

The drawing numbers come from the hand-made box house of the fixture (6 m by 4 m, 3 m high, 1:100). Paper millimetres, y down, relative to the model origin.

@see https://shapely.readthedocs.io/en/stable/manual.html#shapely.affinity.scale
@see https://shapely.readthedocs.io/en/stable/manual.html#shapely.geometry.base.BaseGeometry.distance
@see ./🥒️.feature
"""
import json
import math
from pathlib import Path

from shapely import affinity
from shapely.geometry import LineString, Point, Polygon, box
from shapely.ops import substring

from semio_repo_test import Adapter, Outcome

ROOT = Path(__file__).resolve().parents[2]
DATA = json.loads((ROOT / "🧫️fixtures" / "🏠️house-drawings" / "🔣️.json").read_text(encoding="utf8"))
REACH, END, ARROW = 6.0, 4.0, 5.0
K = DATA["denominator"] / 10.0
FLIP = {"start": "end", "middle": "middle", "end": "start"}


def r3(value):
    return round(value, 3) + 0.0


def coords(g):
    return [[p[0], p[1]] for p in g.coords]


def flat(pairs):
    return [r3(v) for pair in pairs for v in pair]


def mirrored_elevation(ctx):
    house = DATA["house"]
    mirrored = affinity.scale(box(0, 0, house["widthM"], house["heightM"]), xfact=-K, yfact=-K, origin=(0, 0))
    text = DATA["mirrored"]["text"]
    point = affinity.scale(Point(1, 1), xfact=-K, yfact=-K, origin=(0, 0))
    return Outcome({"bounds": [r3(v) for v in mirrored.bounds], "text": {"at": [r3(point.x), r3(point.y)], "anchor": FLIP[text["forwardAnchor"]]}})


def place(marker):
    b = marker["boundsM"]
    k = marker["k"]
    if marker["viewpoint"] == "elevation":
        line = LineString([(b["minX"] * k - REACH, -marker["plane"] * k), (b["maxX"] * k + REACH, -marker["plane"] * k)])
        direction = (0.0, -ARROW)
    else:
        line = LineString([(b["minX"] * k - REACH, -marker["plane"] * k), (b["maxX"] * k + REACH, -marker["plane"] * k)])
        direction = (0.0, ARROW)
    ends = [substring(line, 0, END), substring(line, line.length - END, line.length)]
    tips = [affinity.translate(Point(line.coords[i]), *direction) for i in (0, 1)]
    return {"line": flat(coords(line)), "ends": [flat(coords(e)) for e in ends], "tips": flat([[t.x, t.y] for t in tips]), "letters": marker["letters"]}


def rotated_text(ctx):
    data = DATA["rotated"]
    w = data["widthMm"]
    mirrored = {"ground-plan": False, "south": True}
    span = {"start": (0.0, w), "middle": (-w / 2, w / 2), "end": (-w, 0.0)}
    placed = []
    for p in data["placements"]:
        theta = math.radians(p["rotationDeg"])
        anchor = Point(p["x"] * K, p["y"] * K)
        d = (math.cos(theta), math.sin(theta))
        a, b = span[p["anchor"]]
        baseline = LineString([(anchor.x + a * d[0], anchor.y + a * d[1]), (anchor.x + b * d[0], anchor.y + b * d[1])])
        if mirrored[p["drawing"]]:
            baseline = affinity.scale(baseline, xfact=-1, yfact=1, origin=(0, 0))
            anchor = affinity.scale(anchor, xfact=-1, yfact=1, origin=(0, 0))
        (x0, y0), (x1, y1) = baseline.coords
        angle = math.degrees(math.atan2(y1 - y0, x1 - x0))
        if angle > 90 + 1e-9 or angle <= -90 + 1e-9:
            (x0, y0), (x1, y1) = (x1, y1), (x0, y0)
            angle = math.degrees(math.atan2(y1 - y0, x1 - x0))
        at_start, at_end = anchor.distance(Point(x0, y0)) < 1e-9, anchor.distance(Point(x1, y1)) < 1e-9
        placed.append({"id": p["id"], "rotationDeg": r3(angle), "anchor": "start" if at_start else "end" if at_end else "middle", "at": [r3(anchor.x), r3(-anchor.y)]})
    boxes = []
    size = data["sizeMm"]
    for e in data["extents"]:
        a, b = span[e["anchor"]]
        rotated = affinity.rotate(box(a, -0.25 * size, b, 0.8 * size), e["rotationDeg"], origin=(0, 0))
        x0, y0, x1, y1 = rotated.bounds
        boxes.append({"name": e["name"], "box": [r3(x0), r3(-y1), r3(x1), r3(-y0)]})
    return Outcome({"placed": placed, "boxes": boxes})


def hosted_markers(ctx):
    return Outcome({m["id"]: place(m) for m in DATA["markers"]})


def cut_pen(ctx):
    pens = DATA["pensMm"]
    return Outcome({"cut": max(pens["body"], pens["ground"]), "uncut": pens["body"]})


def cut_distance(ctx):
    region = Polygon([tuple(p) for p in DATA["distances"]["groups"][0][0]])
    return Outcome([r3(region.distance(Point(p))) for p in DATA["distances"]["points"]])


def cut_rule(ctx):
    rule = DATA["cutRule"]
    w, _, d = rule["boxM"]
    volume = box(-w / 2, -d / 2, w / 2, d / 2)
    mm = 1000.0 / rule["denominator"]
    out = []
    for case in rule["cases"]:
        drawn = affinity.translate(volume, xoff=case["shiftM"]) if case["cut"] else None
        outside = max(volume.distance(Point(p)) for p in drawn.exterior.coords) * mm if drawn is not None else 0.0
        out.append({"name": case["name"], "agrees": drawn is not None and outside <= 1.0 + 1e-9, "outsideMm": r3(outside)})
    return Outcome(out)


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("mirrored-elevation", mirrored_elevation)
        .oracle("rotated-text", rotated_text)
        .oracle("hosted-markers", hosted_markers)
        .oracle("cut-pen", cut_pen)
        .oracle("cut-rule", cut_rule)
        .oracle("cut-distance", cut_distance)
    )
