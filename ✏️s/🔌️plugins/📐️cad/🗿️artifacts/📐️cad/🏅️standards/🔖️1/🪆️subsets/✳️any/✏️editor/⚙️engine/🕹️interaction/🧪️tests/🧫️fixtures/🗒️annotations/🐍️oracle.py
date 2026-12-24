"""🗒️ Independent second implementation of annotation anchoring, following and measuring; writes `🔣️.json` beside it."""
import json
import math
import pathlib

STANDING = {"id": "box", "typology": "spatial.shape.primitive.box", "origin": [1.0, 2.0, 0.0], "extent": [2.0, 4.0, 3.0]}
MOVES = [
    {"name": "moved", "origin": [5.0, -1.0, 2.0], "yaw": 0.0, "scale": [1.0, 1.0, 1.0]},
    {"name": "turned", "origin": [1.0, 2.0, 0.0], "yaw": math.pi / 2.0, "scale": [1.0, 1.0, 1.0]},
    {"name": "resized", "origin": [1.0, 2.0, 0.0], "yaw": 0.0, "scale": [2.0, 0.5, 3.0]},
]
PICKS = [[3.0, 6.0, 3.0], [1.0, 2.0, 0.0], [2.0, 4.0, 1.5]]


def place(fraction, move):
    local = [fraction[axis] * STANDING["extent"][axis] * move["scale"][axis] for axis in range(3)]
    cosine, sine = math.cos(move["yaw"]), math.sin(move["yaw"])
    turned = [local[0] * cosine - local[1] * sine, local[0] * sine + local[1] * cosine, local[2]]
    return [move["origin"][axis] + turned[axis] for axis in range(3)]


def fraction_of(point):
    return [(point[axis] - STANDING["origin"][axis]) / STANDING["extent"][axis] for axis in range(3)]


anchors = []
for pick in PICKS:
    fraction = fraction_of(pick)
    anchors.append({"pick": pick, "objectId": "box", "fraction": fraction, "follows": [dict(move, position=place(fraction, move)) for move in MOVES]})
anchors.append({"pick": [20.0, 0.0, 0.0], "objectId": "", "fraction": [0.0, 0.0, 0.0], "follows": [dict(move, position=[20.0, 0.0, 0.0]) for move in MOVES]})

a, b, vertex = [0.0, 0.0, 0.0], [3.0, 4.0, 0.0], [0.0, 0.0, 0.0]
values = [
    {"kind": "linear", "points": [a, b], "axis": [1.0, 0.0, 0.0], "value": abs(b[0] - a[0])},
    {"kind": "aligned", "points": [a, b], "axis": [0.0, 0.0, 0.0], "value": math.dist(a, b)},
    {"kind": "angular", "points": [vertex, [3.0, 0.0, 0.0], [0.0, 0.0, 4.0]], "axis": [0.0, 0.0, 0.0], "value": math.pi / 2.0},
    {"kind": "radial", "points": [a, b], "axis": [0.0, 0.0, 0.0], "value": math.dist(a, b)},
]
pathlib.Path(__file__).with_name("🔣️.json").write_text(json.dumps({"schema": "cad.annotation-anchors/1", "object": STANDING, "anchors": anchors, "values": values}, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
