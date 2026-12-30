"""🚪️ Independent check of the door laws in the model crate's cases: opening areas by the
shoelace formula in the wall plane, planes by plain vector algebra.

python3 -I <this file> <repository root>
"""

import json
import math
import pathlib
import sys

CASES = json.loads((pathlib.Path(sys.argv[1]) / "✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🔋️model/🚪️door/🧪️tests/🧫️fixtures/🔣️.json").read_text())
MATERIALS, PANES, GASES = {1}, {5}, set()
CONSTRUCTIONS = {2: [1], 6: [5], 8: [1, 5]}


def sub(a, b):
    return [x - y for x, y in zip(a, b)]


def dot(a, b):
    return sum(x * y for x, y in zip(a, b))


def cross(a, b):
    return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]


def unit(a):
    length = math.sqrt(dot(a, a))
    return [x / length for x in a] if length > 1e-9 else None


def area_vector(ring):
    total = [0.0, 0.0, 0.0]
    for index in range(1, len(ring) - 1):
        total = [t + c / 2 for t, c in zip(total, cross(sub(ring[index], ring[0]), sub(ring[index + 1], ring[0])))]
    return total


def construction_valid(layers):
    if any(layer in PANES | GASES for layer in layers):
        return len(layers) % 2 == 1 and len(layers) < 8 and all(layer in (PANES if i % 2 == 0 else GASES) for i, layer in enumerate(layers))
    return bool(layers) and all(layer in MATERIALS for layer in layers)


def refusals(case, wall):
    hosts = {surface["id"] for surface in case["surfaces"]}
    windows = case.get("fenestrations", [])
    taken, found = hosts | {window["id"] for window in windows}, []
    normal = unit(area_vector(wall))
    for door in case["doors"]:
        if door["id"] in taken:
            rule = "duplicateDoor"
        elif door["surface_id"] not in hosts:
            rule = "doorHost"
        elif not (door["area_m2"] > 0 and door["height_m"] > 0 and door["sill_height_m"] >= 0):
            rule = "doorProperties"
        elif not construction_valid(CONSTRUCTIONS.get(door["construction_id"], [])):
            rule = "doorConstruction"
        elif door["vertices_m"] and (len(door["vertices_m"]) < 3 or any(abs(dot(sub(p, wall[0]), normal)) > CASES["planeToleranceMeters"] for p in door["vertices_m"])):
            rule = "doorPolygon"
        else:
            rule = None
        taken.add(door["id"])
        if rule:
            found.append([rule, door["id"]])
    doors = {door["surface_id"] for door in case["doors"]}
    apertures = case["doors"] + windows
    openings = {surface: sum(row["area_m2"] for row in apertures if row["surface_id"] == surface) for surface in hosts}
    for surface in case["surfaces"]:
        identifier = surface["id"]
        if identifier in doors and openings[identifier] > math.sqrt(dot(area_vector(wall), area_vector(wall))) + CASES["areaToleranceSquareMeters"]:
            found.append(["openingArea", identifier])
        partner = surface["boundary"].get("Interzone") if isinstance(surface["boundary"], dict) else None
        if partner and identifier < partner and (identifier in doors or partner in doors) and openings[identifier] and openings.get(partner):
            found.append(["openingPair", identifier])
    return found


problems = [case["name"] for case in CASES["rules"] if refusals(case, CASES["wall"]) != case["refusals"]]
print(f"{len(CASES['rules'])} cases, {len(problems)} problems {problems}")
sys.exit(1 if problems else 0)
