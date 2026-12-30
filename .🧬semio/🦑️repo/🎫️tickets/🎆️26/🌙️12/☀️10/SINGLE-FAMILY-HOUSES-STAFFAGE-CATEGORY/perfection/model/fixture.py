"""🧱️ Writes the vectors of the house model rules: a small two-storey house of boxes and one broken twin per rule."""
import json, sys
from pathlib import Path

RISE, GOING = 3 / 17, 0.28


def box(id, material, role, x0, x1, h0, h1, y0, y1):
    return {"id": id, "material": material, "role": role, "min": [x0, round(h0, 4), y0], "max": [x1, round(h1, 4), y1]}


def wall(id, x0, x1, h0, h1, y0, y1):
    return box(id, "concrete", "body", x0, x1, h0, h1, y0, y1)


def glass(id, x0, x1, h0, h1, y0, y1, material="glass"):
    return box(id, material, "glazing", x0, x1, h0, h1, y0, y1)


solids = [
    box("terrain", "soil", "ground", -3, 11, -1, -0.3, -3, 7),
    wall("ground-slab", -0.3, 6.3, -0.3, 0, -0.3, 4.3),
    wall("south-west", -0.3, 1, 0, 5.7, -0.3, 0), wall("south-east", 2, 6.3, 0, 5.7, -0.3, 0), wall("south-lintel", 1, 2, 2.2, 5.7, -0.3, 0),
    box("front-door-leaf", "oak", "body", 1, 2, 0, 2.2, -0.2, -0.15),
    wall("north", -0.3, 6.3, 0, 5.7, 4, 4.3), wall("west", -0.3, 0, 0, 5.7, 0, 4),
    wall("east-south", 6, 6.3, 0, 5.7, 0, 1), wall("east-north", 6, 6.3, 0, 5.7, 3, 4),
    wall("east-sill", 6, 6.3, 0, 0.9, 1, 2.5), wall("east-head", 6, 6.3, 2.2, 3, 1, 2.5), wall("east-pier", 6, 6.3, 0, 3, 2.5, 3), wall("east-top", 6, 6.3, 5.3, 5.7, 1, 3),
    glass("window-pane", 6.1, 6.14, 0.9, 2.2, 1, 2.5), glass("slider-pane", 6.12, 6.16, 3, 5.3, 1, 3),
    wall("floor-south", 0, 6, 2.7, 3, 0, 3), wall("floor-west", 0, 1.02, 2.7, 3, 3, 4), wall("floor-east", 5.5, 6, 2.7, 3, 3, 4),
    wall("roof", -0.3, 6.3, 5.7, 6, -0.3, 4.3),
    wall("loggia-slab", 6.3, 8, 2.7, 3, -0.3, 4.3),
    glass("loggia-guard-south", 6.3, 8, 3, 4.05, -0.02, 0, "safety-glass"), glass("loggia-guard-north", 6.3, 8, 3, 4.05, 4, 4.02, "safety-glass"), glass("loggia-guard-east", 7.98, 8, 3, 4.05, 0, 4, "safety-glass"),
    glass("well-guard-south", 1.02, 5.5, 3, 4.05, 2.98, 3, "safety-glass"), glass("well-guard-east", 5.5, 5.52, 3, 4.05, 3, 4, "safety-glass"),
]
for k in range(1, 17):
    x0, x1 = round(5.5 - GOING * k, 4), round(5.5 - GOING * (k - 1), 4)
    solids += [wall(f"tread-{k}", x0, x1, 0, k * RISE, 3, 4), glass(f"stair-guard-{k}", x0, x1, k * RISE, k * RISE + 1.05, 2.98, 3, "safety-glass")]


def ring(x0, y0, x1, y1):
    return [[x0, y0], [x1, y0], [x1, y1], [x0, y1]]


def room(id, use, outline):
    return {"id": id, "title": {"en": id, "de": id}, "use": use, "outline": outline, "areaM2": 0}


def opening(id, kind, between, line, head, sill=0):
    return {"id": id, "kind": kind, "between": between, "line": line, "headM": head, "sillM": sill}


house = {
    "storeys": [
        {"id": "ground-floor", "floorLevelM": 0, "heightM": 2.7, "layout": {"rooms": [room("hall", "entrance", ring(0, 0, 6, 4))], "fixtures": [], "openings": [
            opening("front-door", "door", ["hall", "outside"], [[1, -0.15], [2, -0.15]], 2.2),
            opening("window-east", "window", ["hall", "outside"], [[6.15, 1], [6.15, 2.5]], 2.2, 0.9)]}},
        {"id": "upper-floor", "floorLevelM": 3, "heightM": 2.7, "layout": {"rooms": [room("bedroom", "bedroom", ring(0, 0, 6, 4)), room("loggia", "loggia", ring(6.3, 0, 8, 4))], "fixtures": [], "openings": [
            opening("slider", "sliding", ["bedroom", "loggia"], [[6.15, 1], [6.15, 3]], 2.3)]}},
    ],
    "stairs": [{"id": "stair", "from": {"storey": "ground-floor", "room": "hall"}, "to": {"storey": "upper-floor", "room": "bedroom"}, "outline": ring(1.02, 3, 5.5, 4), "well": ring(1.02, 3, 5.5, 4), "widthM": 1, "risers": 17, "riseM": round(RISE, 4), "goingM": GOING}],
    "pipes": [],
    "plans": [{"id": "ground-floor-plan", "storey": "ground-floor", "cutM": 1,
               "walls": [ring(-0.3, -0.3, 1, 0), ring(2, -0.3, 6.3, 0), ring(-0.3, 4, 6.3, 4.3), ring(-0.3, 0, 0, 4), ring(6, 0, 6.3, 1), ring(6, 2.5, 6.3, 4)],
               "panes": [{"id": "window-pane", "ring": ring(6.1, 1, 6.14, 2.5), "cut": True}]}],
}


def vector(name, expect, drop=(), add=(), openings=(), walls=()):
    return {"name": name, "drop": list(drop), "add": list(add), "dropOpenings": list(openings), "addWalls": list(walls), "expectCodes": expect}


vectors = [
    vector("good", []),
    vector("window-walled-up", ["house-model-opening"], add=[wall("blind", 6, 6.3, 0.9, 2.2, 1, 2.5)]),
    vector("window-missing-from-layout", ["house-model-drawing", "house-model-wall"], openings=["window-east"]),
    vector("floor-hole", ["house-model-floor"], drop=["ground-slab"], add=[wall("slab-a", -0.3, 1, -0.3, 0, -0.3, 4.3), wall("slab-b", 3, 6.3, -0.3, 0, -0.3, 4.3), wall("slab-c", 1, 3, -0.3, 0, -0.3, 1), wall("slab-d", 1, 3, -0.3, 0, 2.5, 4.3)]),
    vector("roof-hole", ["house-model-ceiling"], drop=["roof"], add=[wall("roof-a", -0.3, 1, 5.7, 6, -0.3, 4.3), wall("roof-b", 3, 6.3, 5.7, 6, -0.3, 4.3), wall("roof-c", 1, 3, 5.7, 6, -0.3, 1), wall("roof-d", 1, 3, 5.7, 6, 2.5, 4.3)]),
    vector("tread-missing", ["house-model-stair"], drop=["tread-3", "stair-guard-3"]),
    vector("beam-over-stair", ["house-model-stair"], add=[wall("beam", 3, 3.2, 2.3, 2.5, 3, 4)]),
    vector("guard-missing", ["house-model-guard"], drop=["loggia-guard-east"]),
    vector("guard-low", ["house-model-guard"], drop=["loggia-guard-east"], add=[glass("low", 7.98, 8, 3, 3.7, 0, 4, "safety-glass")]),
    vector("guard-gap", ["house-model-guard"], drop=["loggia-guard-east"], add=[glass("raised", 7.98, 8, 3.3, 4.05, 0, 4, "safety-glass")]),
    vector("floating-box", ["house-model-support"], add=[wall("shelf", 3, 4, 1, 1.2, 1, 2)]),
    vector("plan-wall-across-door", ["house-model-drawing"], walls=[ring(0.9, -0.3, 2.1, 0)]),
]
document = {"description": "Vectors of the house model rules: a two-storey house of boxes (`min` and `max` are [x, height, y of the plan] in metres) with its layout, stair and ground floor plan; each vector drops and adds solids, openings or drawn walls; `expectCodes` are exactly the model codes it must give.", "house": house, "solids": solids, "vectors": vectors}
Path(sys.argv[1]).write_text(json.dumps(document, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
