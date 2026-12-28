"""🏠️ Oracle of the house drawings: shapely mirrors the reverse elevation with affinity.scale, places the cut-line markers of the plan and the section with substring and translate, and measures the point to region distance with Polygon.distance. A section turned about the vertical axis is the intersection of its turned cut line with the footprint (the cut) and with the extent of the plan (the marker), projected on the line with LineString.project.

The drawing numbers come from the hand-made box house of the fixture (6 m by 4 m, 3 m high, 1:100). Paper millimetres, y down, relative to the model origin.

@see https://shapely.readthedocs.io/en/stable/manual.html#shapely.affinity.scale
@see https://shapely.readthedocs.io/en/stable/manual.html#shapely.geometry.base.BaseGeometry.distance
@see ./🥒️.feature
"""
import json
import math
from pathlib import Path

import jsonschema
from shapely import affinity
from shapely.geometry import LineString, Point, Polygon, box
from shapely.ops import substring, unary_union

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


TURNED = DATA["turned"]
FAR = 100.0


def turned_line():
    theta = math.radians(TURNED["angleDeg"])
    along, across = (math.cos(theta), math.sin(theta)), (-math.sin(theta), math.cos(theta))
    foot = (TURNED["plane"] * across[0], TURNED["plane"] * across[1])
    return LineString([(foot[0] - FAR * along[0], foot[1] - FAR * along[1]), (foot[0] + FAR * along[0], foot[1] + FAR * along[1])]), foot, along, across


def spans(line, region):
    pieces = line.intersection(region)
    parts = [pieces] if pieces.geom_type == "LineString" else list(pieces.geoms)
    return sorted(sorted(line.project(Point(p)) - FAR for p in part.coords) for part in parts)


def turned_faces():
    line = turned_line()[0]
    footprint = unary_union([box(b["x"][0], b["z"][0], b["x"][1], b["z"][1]) for b in TURNED["boxesM"]])
    return [box(a, 0, b, TURNED["heightM"]) for a, b in spans(line, footprint)]


def turned_cut(ctx):
    faces = turned_faces()
    return Outcome({"rects": [[r3(v) for v in face.bounds] for face in faces], "areaM2": r3(sum(face.area for face in faces))})


def turned_marker(ctx):
    line, foot, along, across = turned_line()
    b = TURNED["planBoundsM"]
    k = 1000.0 / TURNED["denominator"]
    (start, stop), = spans(line, box(b["minX"], b["minY"], b["maxX"], b["maxY"]))
    paper = LineString([((foot[0] + s * along[0]) * k, -(foot[1] + s * along[1]) * k) for s in (start, stop)])
    step = (along[0], -along[1])
    extended = LineString([(paper.coords[0][0] - REACH * step[0], paper.coords[0][1] - REACH * step[1]), (paper.coords[1][0] + REACH * step[0], paper.coords[1][1] + REACH * step[1])])
    ends = [substring(extended, 0, END), substring(extended, extended.length - END, extended.length)]
    tips = [affinity.translate(Point(extended.coords[i]), across[0] * ARROW, -across[1] * ARROW) for i in (0, 1)]
    beyond = REACH + 1.5 + 0.5 * TURNED["letterMm"]
    letters = [affinity.translate(Point(paper.coords[i]), sign * beyond * step[0], sign * beyond * step[1] + 0.35 * TURNED["letterMm"]) for i, sign in ((0, -1), (1, 1))]
    return Outcome({"line": flat(coords(extended)), "ends": [flat(coords(e)) for e in ends], "tips": flat([[t.x, t.y] for t in tips]), "letters": [{"text": TURNED["label"][0], "anchor": "middle", "at": [r3(p.x), r3(p.y)]} for p in letters]})


def turned_cut_rule(ctx):
    region = unary_union(turned_faces())
    mm = 1000.0 / TURNED["denominator"]
    out = []
    for case in TURNED["rule"]:
        drawn = [box(a + case["shiftM"], 0, b + case["shiftM"], TURNED["heightM"]) for a, b in TURNED["drawnM" if case["turned"] else "unturnedM"]]
        outside = max(region.distance(Point(p)) for face in drawn for p in face.exterior.coords) * mm
        out.append({"name": case["name"], "agrees": outside <= 1.0 + 1e-9, "outsideMm": r3(outside)})
    return Outcome(out)


def paper_mask(ctx):
    case = DATA["paperMask"]
    mm = 1000 / case["denominator"]
    f, m = case["field"], case["mask"]
    field = box(f["x"] * mm, f["y"] * mm, (f["x"] + f["w"]) * mm, (f["y"] + f["h"]) * mm)
    mask = box(m["x"] * mm, m["y"] * mm, (m["x"] + m["w"]) * mm, (m["y"] + m["h"]) * mm)
    spacing = case["hatch"]["spacingMm"]
    lines = [LineString([(field.bounds[0], field.bounds[1] + (i + 0.5) * spacing), (field.bounds[2], field.bounds[1] + (i + 0.5) * spacing)]) for i in range(int((field.bounds[3] - field.bounds[1]) / spacing))]
    kept = sum(line.difference(mask).length for line in lines) / sum(line.length for line in lines)
    outline = field.exterior.difference(mask).length
    schema = json.loads((ROOT / "🧬️schema" / "🔣️.json").read_text(encoding="utf8"))
    valid = jsonschema.Draft7Validator({"$ref": "#/$defs/Shape", "$defs": schema["$defs"]}).is_valid(m)
    views = [{"view": view, "paper": True, "stroked": False, "hatchKept": round(kept, 2), "outlineMm": round(outline) if view == "light-line" else 0} for view in ["light-line", "light-solid"]]
    return Outcome({"schema": valid, "views": views, "printFindings": 0, "inDrawing": [], "inView": ["representations.100.geometry.plan"], "unfilled": ["representations.100.drawings[0].geometry"]})


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("paper-mask", paper_mask)
        .oracle("mirrored-elevation", mirrored_elevation)
        .oracle("rotated-text", rotated_text)
        .oracle("hosted-markers", hosted_markers)
        .oracle("cut-pen", cut_pen)
        .oracle("cut-rule", cut_rule)
        .oracle("cut-distance", cut_distance)
        .oracle("turned-cut", turned_cut)
        .oracle("turned-marker", turned_marker)
        .oracle("turned-cut-rule", turned_cut_rule)
    )
