"""🧊️ Oracle of the house model rules: shapely (GEOS) cuts the sections and footprints of the boxes of every vector, numpy holds them and scipy joins the touching ones; no code is shared with the owned rays and walker.

The rules are restated over boxes: an opening is closed where the section of the opaque boxes at a height leaves a run thicker than a leaf across it; a wall is missing where a line out of a room edge meets no run of a wall's thickness; a floor or roof is missing where a sample point has no box at or above it; a stair lacks a tread where no box top lies at a whole rise, and headroom where a box starts less than 2 m over a tread; a guard is missing where the floor of an upper room or stair well ends over more than 1 m and no box reaches 1 m above it down to 0.12 m; a body top with 0.6 m of free width that lies within 1 m of terrain, a room floor or another such top at most 0.3 m away is walked onto unless a box rising 1 m above that stands between or the layout has furniture there, and its edges over more than 1 m need the same guard.

@see https://shapely.readthedocs.io/en/stable/manual.html
@see https://docs.scipy.org/doc/scipy/reference/generated/scipy.sparse.csgraph.connected_components.html
@see ./🥒️.feature
"""
import json
from pathlib import Path

import numpy as np
from scipy.sparse import csr_matrix
from scipy.sparse.csgraph import connected_components
from shapely.geometry import LineString, Point, Polygon, box as rectangle
from shapely.ops import unary_union

from semio_repo_test import Adapter, Outcome

ROOT = Path(__file__).resolve().parent.parent.parent
FIXTURE = json.loads((ROOT / "🧫️fixtures/🏠️house-model/🔣️.json").read_text(encoding="utf-8"))
HOUSE = FIXTURE["house"]
CATALOG = ROOT / "🗂️catalog" / "🏠️houses"
OPEN_AIR = {"loggia", "terrace"}


class Box:
    def __init__(self, raw):
        self.id, self.role = raw["id"], raw["role"]
        low, high = np.array(raw["min"], float), np.array(raw["max"], float)
        self.low, self.high = low, high
        (self.x0, self.h0, self.y0), (self.x1, self.h1, self.y1) = low, high
        self.foot = rectangle(self.x0, self.y0, self.x1, self.y1)
        self.glazing, self.ground = raw["role"] == "glazing", raw["role"] == "ground"


def section(boxes, height):
    return unary_union([b.foot for b in boxes if b.h0 < height < b.h1])


def thickest(area, start, end):
    cut = area.intersection(LineString([start, end]))
    return max((part.length for part in getattr(cut, "geoms", [cut])), default=0.0)


def frame(line):
    a, b = np.array(line[0], float), np.array(line[1], float)
    length = float(np.linalg.norm(b - a))
    u = (b - a) / length
    return a, u, np.array([-u[1], u[0]]), length


def closed_openings(boxes, storeys):
    for storey in storeys:
        rooms = {r["id"]: Polygon(r["outline"]) for r in storey["layout"]["rooms"]}
        for opening in storey["layout"]["openings"]:
            a, u, n, length = frame(opening["line"])
            walked = opening["kind"] != "window"
            sill, head = opening["sillM"], opening["headM"]
            heights = [sill + 0.1, sill + 0.45, sill + 0.9, sill + 1.45, head - 0.15] if walked else [sill + s * (head - sill) for s in (0.2, 0.35, 0.5, 0.65, 0.8)]
            opaque = [b for b in boxes if not b.glazing]
            blocked = total = 0
            for height in heights:
                area = section(opaque, storey["floorLevelM"] + height)
                row = 0
                for share in (0.15, 0.3, 0.5, 0.7, 0.85):
                    middle = a + u * length * share
                    total += 1
                    if thickest(area, middle - n * 0.6, middle + n * 0.6) > 0.11:
                        blocked += 1
                        row += 1
                if walked and row == 5:
                    return True
            if blocked / total >= 0.4:
                return True
    return False


def missing_walls(boxes, storeys, stairs):
    solid = [b for b in boxes if not b.glazing and not b.ground]
    for storey in storeys:
        layout = storey["layout"]
        spaces = [Polygon(r["outline"]) for r in layout["rooms"] if r["use"] not in OPEN_AIR]
        flights = [Polygon(s["outline"]) for s in stairs if storey["id"] in (s["from"]["storey"], s["to"]["storey"])]
        for ring in spaces:
            points = list(ring.exterior.coords)
            for a, b in zip(points, points[1:]):
                a, b = np.array(a), np.array(b)
                length = float(np.linalg.norm(b - a))
                u = (b - a) / length
                n = np.array([u[1], -u[0]])
                for s in np.arange(0.1, length - 0.05, 0.2):
                    p = a + u * s
                    if any(other is not ring and other.contains(Point(*(p + n * d))) for other in spaces + flights for d in (0.02, 0.2, 0.5)):
                        continue
                    for height in np.arange(0.15, storey["heightM"] - 0.25, 0.35):
                        held = False
                        for opening in layout["openings"]:
                            start, along, across, width = frame(opening["line"])
                            station, offset = float((p - start) @ along), float((p - start) @ across)
                            held |= abs(along @ n) < 0.2 and abs(offset) <= 0.65 and -0.12 < station < width + 0.12 and opening["sillM"] - 0.1 < height < opening["headM"] + 0.1
                        if not held and thickest(section(solid, storey["floorLevelM"] + height), p - n * 0.03, p + n * 0.6) <= 0.06:
                            return True
    return False


def holds(boxes, points):
    out = np.zeros(len(points), bool)
    for b in boxes:
        out |= np.all((points >= b.low) & (points <= b.high), axis=1)
    return out


def samples(polygon, inset=0.12, step=0.35):
    x0, y0, x1, y1 = polygon.bounds
    return [(x, y) for x in np.arange(x0 + inset + 0.0013, x1 - inset, step) for y in np.arange(y0 + inset + 0.0017, y1 - inset, step) if polygon.contains(Point(x, y))]


def surfaces(boxes, storeys, stairs):
    codes = set()
    for storey in storeys:
        wells = [Polygon(s["well"]) for s in stairs if s["to"]["storey"] == storey["id"]]
        level = storey["floorLevelM"]
        for room in storey["layout"]["rooms"]:
            points = [p for p in samples(Polygon(room["outline"])) if not any(w.buffer(0.05).contains(Point(p)) for w in wells)]
            if not points:
                continue
            under = holds(boxes, np.array([(x, level - 0.015, y) for x, y in points]))
            if (~under).sum() >= 2:
                codes.add("house-model-floor")
            if room["use"] not in OPEN_AIR:
                over = [any(not b.ground and b.h0 >= level + 1.9 and b.foot.contains(Point(p)) for b in boxes) for p in points]
                if len(over) - sum(over) >= 2:
                    codes.add("house-model-ceiling")
    return codes


def broken_stairs(boxes, storeys, stairs):
    levels = {s["id"]: s["floorLevelM"] for s in storeys}
    for stair in stairs:
        lower, upper = levels[stair["from"]["storey"]], levels[stair["to"]["storey"]]
        rise = (upper - lower) / stair["risers"]
        flight = Polygon(stair["outline"])
        for k in range(1, stair["risers"]):
            treads = [b.foot.intersection(flight) for b in boxes if abs(b.h1 - (lower + k * rise)) <= 0.01]
            tread = unary_union(treads) if treads else Polygon()
            if tread.area < 0.3 * stair["goingM"] * stair["widthM"]:
                return True
            inner = tread.intersection(flight.buffer(-0.15))
            if any(lower + k * rise + 0.01 < b.h0 < lower + k * rise + 1.995 and b.foot.intersection(inner).area > 0.5 * inner.area for b in boxes):
                return True
    return False


def open_guards(boxes, storeys, stairs):
    for storey in storeys[1:]:
        level = storey["floorLevelM"]
        rooms = [Polygon(r["outline"]) for r in storey["layout"]["rooms"]]
        wells = [Polygon(s["well"]) for s in stairs if s["to"]["storey"] == storey["id"]]
        floor = unary_union([b.foot for b in boxes if abs(b.h1 - level) < 0.01])
        for ring in [r.exterior for r in rooms] + [w.exterior for w in wells]:
            points = list(ring.coords)
            for a, b in zip(points, points[1:]):
                a, b = np.array(a), np.array(b)
                length = float(np.linalg.norm(b - a))
                u = (b - a) / length
                for s in np.arange(0.15, length - 0.1, 0.1):
                    p = a + u * s
                    for n in (np.array([u[1], -u[0]]), np.array([-u[1], u[0]])):
                        inside, beyond = p - n * 0.15, p + n * 0.15
                        if not floor.contains(Point(*inside)) or any(floor.contains(Point(*(p + n * d))) for d in (0.15, 0.25)):
                            continue
                        if any(x.h1 > level - 1 and x.h0 < level + 1 and x.foot.contains(Point(*beyond)) for x in boxes):
                            continue
                        probe = LineString([inside, beyond])
                        near = [x for x in boxes if x.foot.intersects(probe)]
                        top = any(x.h0 <= level + 1.0 <= x.h1 or level + 0.98 <= x.h1 <= level + 1.3 for x in near)
                        low = any(x.h0 <= level + 0.125 and x.h1 > level + 0.005 for x in near)
                        if not (top and low):
                            return True
    return False


def steps_across(top, area, guard):
    for part in getattr(top, "geoms", [top]):
        if part.buffer(-0.29).is_empty:
            continue
        ring = part.exterior
        for s in np.arange(0.05, ring.length, 0.1):
            p, ahead = np.array(ring.interpolate(s).coords[0]), np.array(ring.interpolate(s + 0.01).coords[0])
            u = (ahead - p) / max(float(np.linalg.norm(ahead - p)), 1e-9)
            for n in (np.array([u[1], -u[0]]), np.array([-u[1], u[0]])):
                for d in (0.05, 0.15, 0.25):
                    q = p + n * d
                    if area.buffer(1e-6).covers(Point(*q)) and not part.covers(Point(*q)) and not guard.intersects(LineString([p - n * 0.02, q])):
                        return True
    return False


def walkable_tops(boxes, storeys):
    free = {}
    for b in boxes:
        over = [o.foot for o in boxes if o is not b and o.h0 < b.h1 + 1.7 and o.h1 > b.h1 + 1e-6]
        free[b] = b.foot.difference(unary_union(over))
    fixtures = [(s["floorLevelM"], Polygon(f["outline"])) for s in storeys for f in s["layout"]["fixtures"]]
    reached = [(b.h1, free[b]) for b in boxes if b.ground] + [(s["floorLevelM"], Polygon(r["outline"])) for s in storeys for r in s["layout"]["rooms"]]
    open_tops = [b for b in boxes if b.role == "body" and not free[b].buffer(-0.29).is_empty and not any(level < b.h1 <= level + 1.2 and f.buffer(1e-6).covers(b.foot) for level, f in fixtures)]
    climbed = []
    grown = True
    while grown:
        grown = False
        for b in list(open_tops):
            for level, area in reached:
                if not abs(b.h1 - level) <= 1.0 + 1e-6 or area.distance(free[b]) > 0.3:
                    continue
                rise = [o.foot for o in boxes if o is not b and o.h0 < max(level, b.h1) + 1.3 and o.h1 >= max(level + 0.98, b.h1 + 0.005)]
                if not steps_across(free[b], area, unary_union(rise)):
                    continue
                reached.append((b.h1, free[b]))
                climbed.append((b.h1, free[b]))
                open_tops.remove(b)
                grown = True
                break
    return climbed


def open_climbed(boxes, storeys):
    tops = walkable_tops(boxes, storeys)
    for level, area in tops:
        for part in getattr(area, "geoms", [area]):
            if part.buffer(-0.29).is_empty:
                continue
            points = list(part.exterior.coords)
            for a, b in zip(points, points[1:]):
                a, b = np.array(a), np.array(b)
                length = float(np.linalg.norm(b - a))
                if length < 0.3:
                    continue
                u = (b - a) / length
                for s in np.arange(0.15, length - 0.1, 0.1):
                    p = a + u * s
                    for n in (np.array([u[1], -u[0]]), np.array([-u[1], u[0]])):
                        beyond = p + n * 0.15
                        if part.contains(Point(*beyond)) or any(x.h1 > level - 1 and x.h0 < level + 1 and x.foot.contains(Point(*beyond)) for x in boxes):
                            continue
                        probe = LineString([p - n * 0.15, beyond])
                        if not any(x.h0 <= level + 1.0 <= x.h1 or level + 0.98 <= x.h1 <= level + 1.3 for x in boxes if x.foot.intersects(probe)):
                            return True
    return False


def floating(boxes):
    n = len(boxes)
    low = np.array([b.low for b in boxes])
    high = np.array([b.high for b in boxes])
    touch = np.array([[np.linalg.norm(np.maximum(0, np.maximum(low[i] - high[j], low[j] - high[i]))) <= 0.002 for j in range(n)] for i in range(n)])
    _, label = connected_components(csr_matrix(touch), directed=False)
    grounded = {label[i] for i, b in enumerate(boxes) if b.ground or b.h0 <= 0.002}
    return any(label[i] not in grounded for i, b in enumerate(boxes) if b.role in ("body", "detail"))


def wrong_plans(vector, storeys):
    for plan in HOUSE["plans"]:
        storey = next(s for s in storeys if s["id"] == plan["storey"])
        walls = [Polygon(r) for r in plan["walls"] + vector["addWalls"]]
        openings = storey["layout"]["openings"]
        for opening in openings:
            if opening["sillM"] >= plan["cutM"] - 0.05 or opening["headM"] <= plan["cutM"] + 0.05:
                continue
            a, u, n, length = frame(opening["line"])
            struck = sum(any(w.contains(Point(*(a + u * length * share + n * side))) for side in (-0.01, 0.01) for w in walls) for share in (0.25, 0.5, 0.75))
            if struck >= 2:
                return True
        for pane in plan["panes"]:
            if pane["cut"] and not any(LineString(o["line"]).distance(Polygon(pane["ring"])) <= 0.6 for o in openings):
                return True
    return False


def codes(vector):
    boxes = [Box(raw) for raw in FIXTURE["solids"] if raw["id"] not in vector["drop"]] + [Box(raw) for raw in vector["add"]]
    storeys = json.loads(json.dumps(HOUSE["storeys"]))
    for storey in storeys:
        storey["layout"]["openings"] = [o for o in storey["layout"]["openings"] if o["id"] not in vector["dropOpenings"]]
    stairs = HOUSE["stairs"]
    found = surfaces(boxes, storeys, stairs)
    checks = {
        "house-model-opening": lambda: closed_openings(boxes, storeys),
        "house-model-wall": lambda: missing_walls(boxes, storeys, stairs),
        "house-model-stair": lambda: broken_stairs(boxes, storeys, stairs),
        "house-model-guard": lambda: open_guards(boxes, storeys, stairs) or open_climbed(boxes, storeys),
        "house-model-support": lambda: floating(boxes),
        "house-model-drawing": lambda: wrong_plans(vector, storeys),
    }
    return sorted(found | {code for code, broken in checks.items() if broken()})


def vector_verdicts(ctx):
    return Outcome([{"name": vector["name"], "codes": codes(vector)} for vector in FIXTURE["vectors"]])


def code_vocabulary(ctx):
    return Outcome(sorted({code for vector in FIXTURE["vectors"] for code in vector["expectCodes"]}))


def catalog_houses(ctx):
    return Outcome([{"id": folder.name, "issues": []} for folder in sorted(CATALOG.iterdir()) if folder.is_dir()])


def adapter() -> Adapter:
    return Adapter("python").oracle("vector-verdicts", vector_verdicts).oracle("code-vocabulary", code_vocabulary).oracle("catalog-houses", catalog_houses)
