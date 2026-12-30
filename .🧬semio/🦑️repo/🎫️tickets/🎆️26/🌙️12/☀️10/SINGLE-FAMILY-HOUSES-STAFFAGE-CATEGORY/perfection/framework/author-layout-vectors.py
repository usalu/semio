"""🏗️ Writes the fixture of the house layout rules: one good two-storey house and one violation per code."""
import copy, json, math
from pathlib import Path

ROOT = next(p for p in Path(__file__).resolve().parents if (p / "CLAUDE.md").is_file())
OUT = ROOT / "🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/🏠️house-layout/🔣️.json"

def rect(x0, y0, x1, y1):
    return [[x0, y0], [x1, y0], [x1, y1], [x0, y1]]

def area(ring):
    return abs(sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(ring, ring[1:] + ring[:1]))) / 2

def room(id, en, de, use, ring, **more):
    return {"id": id, "title": {"en": en, "de": de}, "use": use, "outline": ring, "areaM2": round(area(ring), 2), **more}

def opening(id, kind, a, b, line, head=2.1, sill=0, hinge=None, into=None):
    out = {"id": id, "kind": kind, "between": [a, b], "line": line, "headM": head, "sillM": sill}
    if hinge:
        out["swing"] = {"hinge": hinge, "into": into}
    return out

def fixture(id, kind, room, *box):
    return {"id": id, "kind": kind, "room": room, "outline": rect(*box)}

ground = {
    "rooms": [
        room("hall", "Entrance hall", "Eingangshalle", "entrance", rect(0, 0, 4.6, 4)),
        room("wc", "Guest WC", "Gäste-WC", "wc", rect(0, 4.2, 1.6, 6.2)),
        room("living", "Living room", "Wohnzimmer", "living", rect(4.8, 0, 12.4, 5)),
        room("kitchen", "Kitchen", "Küche", "kitchen", rect(4.8, 5.2, 8.4, 8.4)),
        room("dining", "Dining room", "Esszimmer", "dining", rect(8.4, 5.2, 11.4, 8.4)),
    ],
    "openings": [
        opening("front-door", "door", "hall", "outside", [[0.6, 0], [1.7, 0]], 2.2, hinge="start", into="hall"),
        opening("wc-door", "door", "wc", "hall", [[0.3, 4.2], [1.1, 4.2]], hinge="start", into="hall"),
        opening("living-door", "door", "hall", "living", [[4.8, 0.25], [4.8, 1.15]], hinge="start", into="living"),
        opening("living-dining", "passage", "living", "dining", [[8.6, 5.1], [11.2, 5.1]], 2.4),
        opening("kitchen-dining", "passage", "kitchen", "dining", [[8.4, 5.2], [8.4, 8.4]], 2.4),
        opening("living-glazing", "sliding", "living", "outside", [[6.5, 0], [10.5, 0]], 2.3),
    ],
    "fixtures": [
        fixture("toilet-ground", "toilet", "wc", 0.6, 5.6, 1.0, 6.2),
        fixture("basin-ground", "basin", "wc", 1.15, 4.6, 1.6, 5.2),
        fixture("sofa", "sofa", "living", 6, 3.6, 8.4, 4.5),
        fixture("run", "kitchen-run", "kitchen", 4.8, 7.8, 8.2, 8.4),
        fixture("dining-table", "table", "dining", 9, 6.4, 10.8, 7.3),
        fixture("dining-chair", "chair", "dining", 9.2, 6.1, 9.7, 6.6),
    ],
}
upper = {
    "rooms": [
        room("landing", "Landing", "Treppenflur", "corridor", rect(2.4, 0, 5.8, 4)),
        room("study", "Study", "Arbeitszimmer", "study", rect(-0.1, 0, 2.2, 4)),
        room("bath", "Bathroom", "Bad", "bathroom", rect(4.6, 4.2, 7, 6.8)),
        room("bedroom", "Bedroom", "Schlafzimmer", "bedroom", rect(6, 0, 10.2, 4)),
        room("dressing", "Dressing room", "Ankleide", "dressing", rect(10.4, 0, 11.8, 4), ensuiteOf="bedroom"),
    ],
    "openings": [
        opening("study-door", "door", "study", "landing", [[2.2, 0.2], [2.2, 1.1]], hinge="start", into="study"),
        opening("bedroom-door", "door", "landing", "bedroom", [[6, 0.2], [6, 1.1]], hinge="start", into="bedroom"),
        opening("bath-door", "door", "landing", "bath", [[4.75, 4.2], [5.65, 4.2]], hinge="start", into="bath"),
        opening("dressing-door", "door", "bedroom", "dressing", [[10.4, 0.3], [10.4, 1.2]], hinge="start", into="dressing"),
        opening("study-window", "window", "study", "outside", [[0.4, 0], [1.6, 0]], 2.2, 0.9),
        opening("bedroom-window", "window", "bedroom", "outside", [[7, 0], [9.4, 0]], 2.2, 0.9),
    ],
    "fixtures": [
        fixture("toilet-upper", "toilet", "bath", 6.4, 5.4, 7, 5.8),
        fixture("basin-upper", "basin", "bath", 6.55, 4.4, 7, 5.0),
        fixture("tub", "bath", "bath", 4.6, 6, 6.4, 6.8),
        fixture("bed", "bed", "bedroom", 7.5, 2, 9.3, 4),
        fixture("bedroom-wardrobe", "wardrobe", "bedroom", 6, 2, 6.6, 3.9),
        fixture("dressing-wardrobe", "wardrobe", "dressing", 11.2, 1.5, 11.8, 3.5),
    ],
}

def storey(id, en, de, level, layout):
    return {"id": id, "title": {"en": en, "de": de}, "floorLevelM": level, "heightM": 2.7, "belowGrade": False, "layout": layout}

building = {
    "site": {"terrain": "plain", "access": "street", "slopePercent": 0, "terrainSolids": ["ground"]},
    "storeys": [storey("ground-floor", "Ground floor", "Erdgeschoss", 0, ground), storey("upper-floor", "Upper floor", "Obergeschoss", 3, upper)],
    "cantilevers": [],
    "pipes": [],
    "features": [],
    "stairs": [{"id": "stair", "from": {"storey": "ground-floor", "room": "hall"}, "to": {"storey": "upper-floor", "room": "landing"}, "outline": rect(2.4, 1.4, 4.6, 4), "widthM": 1.0, "risers": 17, "riseM": 0.176471, "goingM": 0.27, "well": rect(2.4, 1.4, 4.6, 4)}],
    "grossFloorAreaM2": 190,
}

def drawings(denominator, turn=lambda p: p):
    out = []
    for s in building["storeys"]:
        geometry = []
        for r in s["layout"]["rooms"]:
            xs = [p[0] for p in r["outline"]]
            ys = [p[1] for p in r["outline"]]
            x, y = (min(xs) + max(xs)) / 2, (min(ys) + max(ys)) / 2
            for part, text, dy in (("name", r["title"], 0.15), ("area", {"en": f'{r["areaM2"]:.1f} m²', "de": f'{r["areaM2"]:.1f} m²'.replace(".", ",")}, -0.15)):
                at = turn([x, y + dy])
                geometry.append({"kind": "text", "id": f'{r["id"]}-{part}', "x": at[0], "y": at[1], "text": text, "anchor": "middle"})
        out.append({"id": f'{s["id"]}-plan', "kind": "floor-plan", "title": s["title"], "viewpoint": "plan", "facing": "forward", "storey": s["id"], "geometry": geometry})
    return out

def house(turn=lambda p: p):
    return {"category": "houses", "building": building, "representations": {str(d): {"status": "authored", "denominator": d, "drawings": drawings(d, turn)} for d in (50, 100)}}

def turned(degrees):
    c, s = math.cos(math.radians(degrees)), math.sin(math.radians(degrees))
    return lambda p: [round(c * p[0] - s * p[1], 6), round(s * p[0] + c * p[1], 6)]

def rotated(degrees):
    turn = turned(degrees)
    b = copy.deepcopy(building)
    for s in b["storeys"]:
        for item in s["layout"]["rooms"] + s["layout"]["fixtures"]:
            item["outline"] = [turn(p) for p in item["outline"]]
        for item in s["layout"]["openings"]:
            item["line"] = [turn(p) for p in item["line"]]
    for stair in b["stairs"]:
        stair["outline"] = [turn(p) for p in stair["outline"]]
        stair["well"] = [turn(p) for p in stair["well"]]
    return [{"op": "replace", "path": "/building", "value": b}, {"op": "replace", "path": "/representations/50/drawings", "value": drawings(50, turn)}, {"op": "replace", "path": "/representations/100/drawings", "value": drawings(100, turn)}]

G, U = "/building/storeys/0/layout", "/building/storeys/1/layout"

def replace(path, value):
    return {"op": "replace", "path": path, "value": value}

def remove(path):
    return {"op": "remove", "path": path}

def add(path, value):
    return {"op": "add", "path": path, "value": value}

def centred(path, a, b):
    return replace(f"{path}/line", [a, b])

vectors = [
    ("the good two-storey house", [], True, []),
    ("the good house turned by 30 degrees", rotated(30), True, []),
    ("the good house turned by 137 degrees", rotated(137), True, []),
    ("door lines in the middle of their walls", [centred(f"{G}/openings/id=wc-door", [0.3, 4.1], [1.1, 4.1]), centred(f"{G}/openings/id=living-door", [4.7, 0.25], [4.7, 1.15]), centred(f"{U}/openings/id=bath-door", [4.75, 4.1], [5.65, 4.1]), centred(f"{U}/openings/id=dressing-door", [10.3, 0.3], [10.3, 1.2])], True, []),
    ("no stair joins the storeys", [replace("/building/stairs", [])], True, ["house-layout-required", "house-room-unreachable", "house-bathroom-access"]),
    ("an opening names an unknown room", [add(f"{U}/openings/-", {"id": "ghost", "kind": "window", "between": ["attic", "outside"], "line": [[3, 0], [4, 0]], "headM": 2.2, "sillM": 0.9})], True, ["house-layout-reference"]),
    ("a stated area beside its outline", [replace(f"{G}/rooms/id=kitchen/areaM2", 11.6), replace("/representations/50/drawings/id=ground-floor-plan/geometry/id=kitchen-area/text", {"en": "11.6 m²", "de": "11,6 m²"}), replace("/representations/100/drawings/id=ground-floor-plan/geometry/id=kitchen-area/text", {"en": "11.6 m²", "de": "11,6 m²"})], True, ["house-room-area"]),
    ("the wc reaches into the hall", [replace(f"{G}/rooms/id=wc", room("wc", "Guest WC", "Gäste-WC", "wc", rect(0, 3.8, 1.6, 6.2))), replace("/representations/50/drawings/id=ground-floor-plan/geometry/id=wc-area/text", {"en": "3.8 m²", "de": "3,8 m²"}), replace("/representations/100/drawings/id=ground-floor-plan/geometry/id=wc-area/text", {"en": "3.8 m²", "de": "3,8 m²"}), centred(f"{G}/openings/id=wc-door", [0.3, 3.9], [1.1, 3.9])], True, ["house-room-overlap"]),
    ("a study narrower than 2.3 m", [replace(f"{U}/rooms/id=study", room("study", "Study", "Arbeitszimmer", "study", rect(0.1, 0, 2.2, 4))), replace("/representations/50/drawings/id=upper-floor-plan/geometry/id=study-area/text", {"en": "8.4 m²", "de": "8,4 m²"}), replace("/representations/100/drawings/id=upper-floor-plan/geometry/id=study-area/text", {"en": "8.4 m²", "de": "8,4 m²"})], True, ["house-room-size"]),
    ("a study without a door", [remove(f"{U}/openings/id=study-door")], True, ["house-room-unreachable"]),
    ("a dressing room behind the bedroom that is no ensuite", [remove(f"{U}/rooms/id=dressing/ensuiteOf")], True, ["house-room-through"]),
    ("the only bathroom belongs to the bedroom", [add(f"{U}/rooms/id=bath/ensuiteOf", "bedroom")], True, ["house-bathroom-access"]),
    ("a study with a slit of a window", [centred(f"{U}/openings/id=study-window", [0.4, 0], [0.9, 0])], True, ["house-room-daylight"]),
    ("a window a metre outside the wall", [centred(f"{U}/openings/id=study-window", [0.4, -1], [1.6, -1])], True, ["house-opening-position"]),
    ("a window that states its own height as its head", [replace(f"{U}/openings/id=study-window/sillM", 1.4), replace(f"{U}/openings/id=study-window/headM", 0.4)], True, ["house-opening-height", "house-room-daylight"]),
    ("a window 0.15 m high", [add(f"{U}/openings/-", opening("slot", "window", "study", "outside", [[0.4, 0], [1.6, 0]], 1.55, 1.4))], True, ["house-opening-height"]),
    ("a window that reaches above the storey", [replace(f"{U}/openings/id=study-window/headM", 2.9)], True, ["house-opening-height"]),
    ("a door 1.9 m high", [replace(f"{U}/openings/id=study-door/headM", 1.9)], True, ["house-opening-height"]),
    ("a sliding door with a sill", [replace(f"{G}/openings/id=living-glazing/sillM", 0.4)], True, ["house-opening-height"]),
    ("a door of 0.7 m", [centred(f"{U}/openings/id=study-door", [2.2, 0.2], [2.2, 0.9])], True, ["house-door-width"]),
    ("a sofa in the swing of the living room door", [replace(f"{G}/fixtures/id=sofa/outline", rect(5, 0.2, 5.9, 2.6))], True, ["house-door-swing"]),
    ("a wc without a toilet", [remove(f"{G}/fixtures/id=toilet-ground")], True, ["house-fixture-room"]),
    ("a shelf in front of the toilet", [add(f"{G}/fixtures/-", fixture("shelf", "shelf", "wc", 0.6, 5.1, 1.0, 5.4))], True, ["house-fixture-clearance"]),
    ("a stair with a going of 0.2 m", [replace("/building/stairs/id=stair/goingM", 0.2)], True, ["house-stair"]),
    ("a second gallery in place of the study", [replace(f"{U}/rooms/id=study/use", "gallery")], True, ["house-circulation-share"]),
    ("a floor plan without an area text", [remove("/representations/50/drawings/id=upper-floor-plan/geometry/id=bath-area")], True, ["house-layout-drawing"]),
    ("a room title printed outside its room", [replace("/representations/100/drawings/id=upper-floor-plan/geometry/id=bath-name/x", 20)], True, ["house-layout-drawing"]),
    ("an unknown room use", [replace(f"{U}/rooms/id=study/use", "cinema")], False, []),
    ("an unknown member of a layout", [add(f"{U}/walls", [])], False, []),
]
fixtures = {
    "description": "Vectors of the house layout rules. `house` is a good two-storey house (building block and the floor plans at 1:50 and 1:100 reduced to their texts), each vector patches it; `expectCodes` are the layout codes of the owned validator with `house-layout-required` switched on, `schemaValid` the verdict of the `Building` definition of the schema.",
    "house": house(),
    "vectors": [{"name": n, "patch": p, "schemaValid": v, "expectCodes": c} for n, p, v, c in vectors],
}
OUT.write_text(json.dumps(fixtures, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
print(len(vectors), "vectors")
