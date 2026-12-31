"""🔮️ Independent oracle of the scene fixture: axis-parallel rectangles worked out from the raw JSON alone."""

import cmath
import json
import math
import pathlib
import sys

fixture = json.loads((pathlib.Path(__file__).parent.parent / "🧫️fixtures" / "🔣️.json").read_text(encoding="utf-8"))
document = fixture["document"]
parts = {part["id"]: part for part in document["parts"]}


def size(part):
    points = [part["outline"]["start"]] + [segment["Line"]["to"] for segment in part["outline"]["segments"]]
    return max(x for x, _ in points), max(y for _, y in points)


def box(placement):
    width, height = size(parts[placement["partId"]])
    x, y = placement["pose"]["x"], placement["pose"]["y"]
    return (x, y, x + width, y + height)


def key(placement):
    return f"{placement['partId']}#{placement['copy']}"


placed = document["placements"]
stock = document["stock"][0]["outline"]["Rectangle"]
unplaced = [f"{p['id']}#{c}" for p in document["parts"] for c in range(p["quantity"]) if f"{p['id']}#{c}" not in {key(q) for q in placed}]
material = sum((b[2] - b[0]) * (b[3] - b[1]) for b in map(box, placed))
figures = {"placed": len(placed), "unplaced": unplaced, "usedStock": 1, "utilisation": material / (stock["width"] * stock["height"]), "usedLength": max(box(p)[2] for p in placed)}
overlapping = [[key(a), key(b)] for i, a in enumerate(placed) for b in placed[i + 1 :] if min(box(a)[2], box(b)[2]) > max(box(a)[0], box(b)[0]) and min(box(a)[3], box(b)[3]) > max(box(a)[1], box(b)[1])]


def hit(point):
    found = [p for p in placed if box(p)[0] < point[0] < box(p)[2] and box(p)[1] < point[1] < box(p)[3]]
    return key(min(found, key=lambda p: (box(p)[2] - box(p)[0]) * (box(p)[3] - box(p)[1]))) if found else None


def turn(case):
    pivot, start, end = (complex(*case[name]) for name in ("pivot", "from", "to"))
    return math.degrees(cmath.phase((end - pivot) / (start - pivot)))


def snap(case):
    """🧲️ Single copies take the nearest multiple of their part's step, groups a multiple of fifteen degrees."""
    if len(case["keys"]) > 1:
        return round(case["degrees"] / 15) * 15
    placement = next(p for p in placed if key(p) == case["keys"][0])
    step = parts[placement["partId"]]["orientation"]["Step"]["degrees"]
    wanted = placement["pose"]["angle"] + case["degrees"]
    return (round(wanted / step) * step - placement["pose"]["angle"]) % 360


failed = []
preview = fixture["preview"]
hole = preview["hole"]
hole_points = [hole["start"]] + [segment["Line"]["to"] for segment in hole["segments"]]
if preview["key"] != key(placed[0]) or preview["rings"] != 2 or preview["faultLabel"] != "!" or preview["holeStart"] != [hole_points[0][0] + placed[0]["pose"]["x"], hole_points[0][1] + placed[0]["pose"]["y"]] or not all(0 < x < size(parts[placed[0]["partId"]])[0] and 0 < y < size(parts[placed[0]["partId"]])[1] for x, y in hole_points):
    failed.append(("preview", preview))
for case in fixture["turns"]:
    if not math.isclose(turn(case), case["degrees"], abs_tol=1e-9):
        failed.append(("turn", case, turn(case)))
for case in fixture["snaps"]:
    if snap(case) != case["snapped"]:
        failed.append(("snap", case, snap(case)))
chosen = [p for p in placed if key(p) in fixture["handle"]["selected"]]
left, bottom = min(box(p)[0] for p in chosen), min(box(p)[1] for p in chosen)
right, top = max(box(p)[2] for p in chosen), max(box(p)[3] for p in chosen)
if [(left + right) / 2, (bottom + top) / 2] != fixture["handle"]["pivot"] or [(left + right) / 2, top] != fixture["handle"]["top"]:
    failed.append(("handle", left, bottom, right, top))
drop = fixture["drop"]
width, height = size(parts[drop["part"]])
if drop["key"] != unplaced[0] or drop["pose"] != [drop["at"][0] - width / 2, drop["at"][1] - height / 2, 0]:
    failed.append(("drop", unplaced))
if figures != fixture["figures"]:
    failed.append(("figures", figures))
if overlapping != fixture["overlapping"]:
    failed.append(("overlapping", overlapping))
for case in fixture["hits"]:
    if hit(case["point"]) != case["key"]:
        failed.append(("hit", case["point"], hit(case["point"])))
print("oracle agrees" if not failed else failed)
sys.exit(1 if failed else 0)
