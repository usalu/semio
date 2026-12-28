"""🗺️ Oracle of the house layout rules: python-jsonschema judges the building block of every vector and shapely (GEOS) measures it, without sharing code with ajv or with the TypeScript implementation.

The patches are applied here with their own code; rooms are shapely polygons, the widest clear width is `maximum_inscribed_circle`, a door sweep is a sector built with `buffer` and clipped to its quadrant.

@see https://shapely.readthedocs.io/en/stable/reference/shapely.maximum_inscribed_circle.html
@see ./🥒️.feature
"""
import copy
import json
import math
from pathlib import Path

import shapely
from jsonschema import Draft7Validator
from shapely.geometry import LineString, Point, Polygon

from semio_repo_test import Adapter, Outcome

ROOT = Path(__file__).resolve().parent.parent.parent
SCHEMA = json.loads((ROOT / "🧬️schema/🔣️.json").read_text(encoding="utf-8"))
FIXTURE = json.loads((ROOT / "🧫️fixtures/🏠️house-layout/🔣️.json").read_text(encoding="utf-8"))
PRIVATE = {"bedroom", "guest", "bathroom", "wc"}
OPEN_AIR = {"loggia", "terrace"}
CIRCULATION = {"entrance", "corridor", "gallery"}


def step(node, segment):
    if isinstance(node, list):
        if segment == "-":
            return len(node)
        if segment.startswith("id="):
            return next(index for index, item in enumerate(node) if item["id"] == segment[3:])
        return int(segment)
    return segment


def patched(document, operations):
    root = copy.deepcopy(document)
    for operation in operations:
        segments = operation["path"].split("/")[1:]
        node = root
        for segment in segments[:-1]:
            node = node[step(node, segment)]
        key = step(node, segments[-1])
        value = copy.deepcopy(operation.get("value"))
        if operation["op"] == "remove":
            node.pop(key)
        elif operation["op"] == "add" and isinstance(node, list):
            node.insert(key, value)
        else:
            node[key] = value
    return root


def conforms(building):
    return not list(Draft7Validator({"$ref": "#/$defs/Building", "$defs": SCHEMA["$defs"]}).iter_errors(building))


def vector_verdicts(ctx):
    return Outcome([
        {"name": vector["name"], "schemaValid": conforms(patched(FIXTURE["house"], vector["patch"])["building"]), "codes": sorted(set(vector["expectCodes"]))}
        for vector in FIXTURE["vectors"]
    ])


def code_vocabulary(ctx):
    return Outcome(sorted({code for vector in FIXTURE["vectors"] for code in vector["expectCodes"]}))


def rounded(value, digits):
    scaled = math.floor(value * 10 ** digits + 0.5) / 10 ** digits
    return int(scaled) if scaled == int(scaled) else scaled


def width_of(ring):
    circle = shapely.maximum_inscribed_circle(ring, 0.001)
    return 2 * circle.length


def shared_length(first, second):
    total = 0.0
    sides = lambda ring: [LineString(pair) for pair in zip(ring.exterior.coords, ring.exterior.coords[1:])]
    for a in sides(first):
        (x0, y0), (x1, y1) = a.coords
        ux, uy = (x1 - x0) / a.length, (y1 - y0) / a.length
        for b in sides(second):
            (p0, q0), (p1, q1) = b.coords
            vx, vy = (p1 - p0) / b.length, (q1 - q0) / b.length
            if ux * vx + uy * vy > 0 or abs(ux * vy - uy * vx) > 0.05 or abs(ux * (q0 - y0) - uy * (p0 - x0)) > 0.35:
                continue
            stations = sorted(ux * (x - x0) + uy * (y - y0) for x, y in b.coords)
            total += max(0.0, min(a.length, stations[1]) - max(0.0, stations[0]))
    return total


def reached(building, rooms, restricted):
    links = {}
    entry_storeys = [s["id"] for s in building["storeys"] if any(r["use"] in ("entrance", "garage") for r in s["layout"]["rooms"])]
    entry_storeys = entry_storeys or [next(s["id"] for s in building["storeys"] if not s["belowGrade"])]

    def link(a, b):
        links.setdefault(a, []).append(b)
        links.setdefault(b, []).append(a)

    for storey in building["storeys"]:
        for opening in storey["layout"]["openings"]:
            if opening["kind"] == "window" or ("outside" in opening["between"] and storey["id"] not in entry_storeys):
                continue
            link(*[side if side == "outside" else f'{storey["id"]}/{side}' for side in opening["between"]])
    for stair in building.get("stairs", []):
        link(*[f'{end["storey"]}/{end["room"]}' for end in (stair["from"], stair["to"])])
    found, seen, queue = set(), set(), [("outside", "")]
    while queue:
        at, owner = queue.pop()
        room = rooms.get(at)
        bound = ""
        if restricted and room is not None:
            bound = owner or (f'{at.split("/")[0]}/{room.get("ensuiteOf", room["id"])}' if room["use"] in PRIVATE else "")
        for following in links.get(at, []):
            target = rooms.get(following)
            if target is None:
                continue
            ensuite = "ensuiteOf" in target and bound == f'{following.split("/")[0]}/{target["ensuiteOf"]}'
            if bound and target["use"] not in OPEN_AIR and not ensuite:
                continue
            if (following, bound) not in seen:
                seen.add((following, bound))
                found.add(following)
                queue.append((following, bound))
    return sorted(found)


def zones(storey, polygons):
    layout = storey["layout"]
    rooms = {r["id"]: r for r in layout["rooms"] if r["use"] not in OPEN_AIR}
    groups = [{key} for key in rooms]
    for opening in layout["openings"]:
        a, b = opening["between"]
        if opening["kind"] != "passage" or a not in rooms or b not in rooms:
            continue
        if LineString(opening["line"]).length >= 0.5 * shared_length(polygons[a], polygons[b]) - 0.005:
            joined = [g for g in groups if a in g or b in g]
            groups = [g for g in groups if g not in joined] + [set().union(*joined)]
    outdoors = {"outside"} | {r["id"] for r in layout["rooms"] if r["use"] in OPEN_AIR}
    out = []
    for group in groups:
        glazed = 0.0
        for opening in layout["openings"]:
            a, b = opening["between"]
            if not ((a in group and b in outdoors) or (b in group and a in outdoors)):
                continue
            if opening["kind"] in ("window", "sliding") or (opening["kind"] == "door" and "outside" not in opening["between"]):
                glazed += LineString(opening["line"]).length * max(0.0, opening["headM"] - opening.get("sillM", 0))
        out.append({"rooms": sorted(f'{storey["id"]}/{key}' for key in group), "floorM2": rounded(sum(polygons[key].area for key in group), 2), "glazedM2": rounded(glazed, 2)})
    return out


def sweep(opening, room):
    start, end = opening["line"] if opening["swing"]["hinge"] == "start" else opening["line"][::-1]
    radius = math.dist(start, end)
    boundary = room.exterior
    hinge = boundary.interpolate(boundary.project(Point(start)))
    closed = boundary.interpolate(boundary.project(Point(end)))
    length = math.dist((hinge.x, hinge.y), (closed.x, closed.y))
    ux, uy = (closed.x - hinge.x) / length, (closed.y - hinge.y) / length
    nx, ny = -uy, ux
    if not room.contains(Point(hinge.x + ux * radius / 2 + nx * 0.05, hinge.y + uy * radius / 2 + ny * 0.05)):
        nx, ny = uy, -ux
    reach = 2 * radius
    quadrant = Polygon([(hinge.x, hinge.y), (hinge.x + ux * reach, hinge.y + uy * reach), (hinge.x + (ux + nx) * reach, hinge.y + (uy + ny) * reach), (hinge.x + nx * reach, hinge.y + ny * reach)])
    return hinge.buffer(radius, quad_segs=16).intersection(quadrant)


def measure(asset):
    building = asset["building"]
    rows, overlaps, rooms, areas, sweeps, daylight, heights = [], [], {}, [], [], [], []
    for storey in building["storeys"]:
        layout = storey["layout"]
        polygons = {r["id"]: Polygon(r["outline"]) for r in layout["rooms"]}
        keys = list(polygons)
        for room in layout["rooms"]:
            key = f'{storey["id"]}/{room["id"]}'
            rooms[key] = room
            rows.append({"room": key, "areaM2": rounded(polygons[room["id"]].area, 3), "widthM": rounded(width_of(polygons[room["id"]]), 1)})
            if not storey["belowGrade"] and room["use"] not in OPEN_AIR and room["use"] != "garage":
                areas.append((room["use"], polygons[room["id"]].area))
        for index, a in enumerate(keys):
            for b in keys[index + 1:]:
                shared = polygons[a].intersection(polygons[b]).area
                if shared > 0.02:
                    overlaps.append({"rooms": [f'{storey["id"]}/{a}', f'{storey["id"]}/{b}'], "areaM2": rounded(shared, 3)})
        daylight += zones(storey, polygons)
        for opening in layout["openings"]:
            clear = opening["headM"] - opening.get("sillM", 0)
            if clear < (0.2 if opening["kind"] == "window" else 2.0) - 0.001 or opening["headM"] > storey["heightM"] + 0.001:
                heights.append({"opening": f'{storey["id"]}/{opening["id"]}', "clearM": rounded(clear, 3), "headM": opening["headM"]})
        for opening in layout["openings"]:
            if opening["kind"] != "door" or "swing" not in opening or opening["swing"]["into"] not in polygons:
                continue
            into = polygons[opening["swing"]["into"]]
            leaf = sweep(opening, into)
            covered = sum(leaf.intersection(Polygon(f["outline"])).area for f in layout["fixtures"] if f["room"] == opening["swing"]["into"])
            sweeps.append({"door": f'{storey["id"]}/{opening["id"]}', "outsideRoomM2": rounded(leaf.difference(into).area, 2), "onFixturesM2": rounded(covered, 2)})
    return {
        "rooms": rows,
        "overlaps": overlaps,
        "reached": reached(building, rooms, False),
        "free": reached(building, rooms, True),
        "zones": sorted(daylight, key=lambda zone: zone["rooms"][0]),
        "circulationShare": rounded(sum(area for use, area in areas if use in CIRCULATION) / sum(area for _, area in areas), 4),
        "heights": heights,
        "sweeps": sweeps,
    }


def measures(ctx):
    return Outcome([{"name": vector["name"], **measure(patched(FIXTURE["house"], vector["patch"]))} for vector in FIXTURE["vectors"] if vector["schemaValid"]])


def adapter() -> Adapter:
    return Adapter("python").oracle("vector-verdicts", vector_verdicts).oracle("code-vocabulary", code_vocabulary).oracle("measures", measures)
