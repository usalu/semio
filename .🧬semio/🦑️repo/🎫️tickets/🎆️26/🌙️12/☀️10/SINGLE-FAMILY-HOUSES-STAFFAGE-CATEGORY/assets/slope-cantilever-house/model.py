"""🏠️ The slope cantilever house as hand-chosen numbers: levels, walls, the layout of every storey (rooms, openings, furniture, stairs) and the solids of each drawing scale built from them (python3, stdlib only).

World frame: x ahead = downhill = south, y up (0 = terrace at the entrance), z left = east. Metres. The plan frame of the layout is (x, z).
"""
import math
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "shell"))
import shell
from kernel import Field, Prism, Sheet, area, rect, union

SLOPE = 0.25
"""⛰️ Fall of the natural terrain along +x (25 %)."""

X_PLOT, Z_PLOT, Y_DATUM = (-11.0, 14.0), (-7.0, 15.6), -3.85
"""🗺️ The plot along x and z and the flat datum under the site model, 0.5 m below the cellar slab."""

X_BOX, Z_BOX = (-8.0, 10.0), (-3.0, 3.0)
"""📦️ The upper storey: a 6 x 18 m box, 8 m back span and 10 m cantilever beyond x = 0."""

X_BAR, Z_BAR = (-8.0, 0.0), (-3.0, 12.0)
"""🧱️ The lower storey: an 8 x 15 m bar across the slope."""

Y_CELLAR, Y_GROUND, Y_UPPER = -3.05, 0.15, 3.35
"""🪜️ Finished floor levels of cellar, ground floor and upper floor: two equal storey rises of 3.20 m."""

Y_CELLAR_BASE, Y_GROUND_SLAB, Y_SOFFIT, Y_BAR_ROOF, Y_BAR_PARAPET = -3.35, -0.25, 2.95, 3.40, 3.70
"""📏️ Underside of the cellar slab, underside of the ground slab, soffit of the upper floor slab, bar roof surface and bar parapet."""

Y_CEILING, Y_ROOF, Y_PARAPET, COPING = 6.05, 6.50, 6.65, 0.03
"""🏔️ Upper ceiling, box roof surface, box parapet (top of the bridge walls) and the thickness of the metal coping on every parapet."""

RELIEF, SKIN = 0.03, 0.03 + shell.OUTER
"""🪵️ Depth of the upright ribs cast between irregular planks in the form, and the outer skin with its ribs, from the outermost plane inwards."""

T_WALL, T_INS, T_SITE, T_PART, T_STAIR_WALL, T_LINING, T_FASCIA = shell.WALL, shell.WALL - shell.INNER, 0.25, 0.10, 0.15, 0.03, 0.31
"""🧱️ Exterior wall (60 mm skin of pigmented concrete with 30 mm ribs, 250 mm EPS, 60 mm inner skin), outer face to inner skin, solid walls of the garden, partition, the wall along the stair, the concrete lining of the openings between the skins and the parapet over the glazed front."""

Y_UNDER = Y_SOFFIT - shell.OUTER
"""🎨️ The visible underside of the cantilever: the lower skin, which closes the EPS of slab and walls from below."""

IX0, IX1, IZ0, IZ1, IZ_BAR, Z_SPINE = X_BOX[0] + T_WALL, -T_WALL, Z_BOX[0] + T_WALL, Z_BOX[1] - T_WALL, Z_BAR[1] - T_WALL, Z_BOX[1]
"""📐️ Inner faces: north, south (lower storeys), west, east of the box, east of the bar, and the bar side of the spine wall that carries the east bridge wall."""

X_GLASS, X_RAIL = 7.6, 9.9
"""🪟️ Outer face of the glazed front of the main bedroom and of the glass railing of the loggia."""

BEAM_WINDOWS = {
    "west": [
        ("bath", -7.0, 0.4, 0.4, 1.4), ("corridor", -4.55, 0.4, 0.6, 1.2), ("corridor", -3.05, 0.4, 0.6, 1.2), ("corridor", 1.55, 0.4, 0.4, 1.4), ("master", 4.35, 0.4, 0.4, 1.4), ("master", 6.6, 0.6, 0.6, 0.8), ("loggia", 8.8, 0.6, 0.6, 0.8),
    ],
    "east": [
        ("child-1", -5.2, 1.2, 1.2, 0.9), ("child-2", -2.2, 1.2, 1.2, 0.9), ("master-bath", 2.4, 0.4, 0.4, 1.4), ("master", 4.3, 0.6, 0.4, 0.9), ("master", 6.6, 0.6, 0.6, 0.8), ("loggia", 8.8, 0.6, 0.6, 0.8),
    ],
}
"""🔲️ The windows of the two bridge walls, each chosen for its room: room, centre along x, width, height, sill over the floor. Over the bath above eye level; two along the stair, where one climbs past them; one at the end of the corridor; at the pillow of the bed, beside the armchair and beside the loungers low enough to look out sitting. The children's windows stand in the back span over the bar roof. The wall stays closed within a metre of the support at x = 0, where the beam carries its greatest moment and shear."""

SMALL = 0.6
"""🔲️ Largest side of a window in the cantilever."""

SUPPORT_CLEAR = 1.0
"""🌉️ Closed length of the bridge walls on both sides of the support."""

STAIR_Z, STAIR_HEAD, RISERS, GOING = (-2.6, -1.6), -1.6, 18, 0.27
"""🪜️ The stair strip along the west wall: both flights rise southwards to x = STAIR_HEAD, one above the other."""

RISE = (Y_UPPER - Y_GROUND) / RISERS
STAIR_FOOT = STAIR_HEAD - GOING * (RISERS - 1)
WELL = (STAIR_FOOT + 4 * GOING, STAIR_HEAD)
"""🕳️ The opening in the slab above a flight: it begins over the fourth riser, where 2.09 m of headroom remain."""

POOL_X, POOL_Z, POOL_DEPTH, POOL_WALL, WATER_Y = (2.75, 5.75), (4.0, 11.0), 1.42, 0.25, -0.02
"""🏊️ Water of the infinity pool in plan, floor depth below the terrace, shell thickness and water level."""

EDGE_X, TROUGH_X, PAVING_T = 6.0, 6.5, 0.12
"""🌿️ Downhill edge of the level terrace (retaining wall and weir of the pool), outer face of the catch trough below the weir, thickness of the paving."""

TERRACE_Z, PATH_X, SIDE_FOOT = (-5.6, 14.6), (2.4, 3.6), 0.45
"""🌿️ The level terrace across the slope between its two side walls, the access path that arrives from the west along the contour of the terrace level, and the depth of the side wall foundations below the lower ground."""

STEPS_Z, STEPS_N, STEPS_RISE, STEPS_GOING, STEPS_LANDING = (-5.0, -3.8), 11, 0.155, 0.32, 1.0
STEPS_FOOT = 6.0 + STEPS_GOING * STEPS_N
STEPS_END = STEPS_FOOT + STEPS_LANDING
LOWER_Y = -STEPS_RISE * STEPS_N
"""🪜️ Garden steps: eleven risers down from the terrace edge to a level landing of 1.0 m, and the level of that landing, of the lower path and of the lower seat."""

PAVED = [((Z_PLOT[0], -3.0), (2.4, 3.6)), ((-3.0, 12.0), (0.0, 2.5)), ((-3.0, 3.0), (2.5, 3.6)), ((-5.0, -3.8), (3.6, 5.75)), ((3.0, 3.75), (2.5, 5.75)), ((11.25, 12.0), (2.5, 5.75)), ((12.0, 13.75), (0.25, 5.75))]
"""🧱️ The paved fields of the terrace as (z range, x range), none overlapping another: access path from the west, the strip along the house, forecourt under the cantilever, the path to the garden steps, pool surround and sun deck."""

LOWER_PAVED = [((-3.8, 4.0), (STEPS_FOOT, STEPS_END)), ((4.0, 7.0), (STEPS_FOOT - 0.5, STEPS_END + 0.5))]
"""🪨️ The lower path from the landing of the garden steps along the contour and the lower seat below the weir of the pool, as (z range, x range)."""

GRAVEL_BED = ((-3.0, 3.0), (3.6, 5.75))
"""🪨️ The bed of round gravel under the cantilever, the fall surface of the swing, as (z range, x range)."""

STRIP = 0.4
"""🪨️ Width of the gravel splash strip along the walls that stand in the slope."""

ROOF_GUARD, ROOF_GUARD_END = 0.57, -6.0
"""🛡️ The glass guard on the uphill parapet of the bar, where the lawn meets the roof: height of the plate over the coping (its top stands 1.55 m over the lawn and 0.90 m over the roof) and the x its return along the east end runs to, from where the parapet itself stands 1.48 m and more over the slope."""

ROOFLIGHT = ((-6.05, -4.85), (4.0, 6.4))
"""🔆️ The rooflight over the kitchen island at the dug-in back of the bar, as (x range, z range)."""

PIPE_D, PIPE_FOOT, PIPE_TOP, PIPE_TAIL = 0.273, (12.8, -1.8), (9.3, -1.8), 0.4
"""🔴️ The signal-red pipe: outer diameter, foot (x, z) on its footing in the slope, the point (x, z) where its arc meets the soffit at the cantilever tip and the level run under the head plate."""

PIPE_SECTIONS = {50: 33, 100: 25, 200: 17, 500: 17}
"""⭕️ Sections of the arc of the pipe in the model of each scale; its saddle under the soffit follows the same polygon."""

FOOTING, PLATE = 0.9, 0.64
"""🦶️ Side of the square footing of the pipe and of its base plate."""

SWING_X, SWING_Z, SWING_SEAT_Y = 4.7, 0.0, 0.5
"""🎠️ Swing pivot under the soffit, over the gravel bed on the axis of the box, and seat height over the terrace; the swing moves across the slope."""

SEED = {"west-wall": 11, "east-wall": 23, "north-wall": 37, "south-wall": 41, "east-end-wall": 53}
"""🎲️ Seed of the irregular ribs per wall."""

TONE = {"concrete": 0.74, "skin": 0.86, "eps": 0.97, "glass": 0.32, "safety-glass": 0.4, "soil": 0.58, "lawn": 0.8, "paving": 0.86, "water": 0.5, "red-steel": 0.38, "oak": 0.62, "screed": 0.82, "roof-gravel": 0.7, "gravel": 0.76, "drywall": 0.93, "steel": 0.3, "aluminium": 0.45, "frame": 0.25, "appliance": 0.4, "rope": 0.7, "ceramic": 0.92}
"""🎨️ Grey tone of every material."""

DENSITY = {"concrete": 2400, "skin": 2400, "eps": 25, "glass": 1125, "safety-glass": 2500, "soil": 1800, "lawn": 1800, "paving": 2300, "water": 1000, "red-steel": 7850, "oak": 700, "screed": 1400, "roof-gravel": 1700, "gravel": 1700, "drywall": 300, "steel": 7850, "aluminium": 900, "frame": 900, "appliance": 400, "rope": 1100, "ceramic": 400}
"""⚖️ Density in kg/m3 used for the masses (glass: 18 mm of glass in a 40 mm triple unit; drywall, frames, appliances and sanitary ceramics: hollow constructions)."""

FURNITURE = {
    "bed": (0.0, 0.45, "oak", True), "wardrobe": (0.0, 2.2, "oak", True), "desk": (0.0, 0.75, "oak", False), "sofa": (0.0, 0.45, "oak", True), "armchair": (0.0, 0.45, "oak", False), "table": (0.0, 0.75, "oak", True), "chair": (0.0, 0.45, "oak", False),
    "kitchen-run": (0.0, 0.9, "oak", True), "island": (0.0, 0.9, "oak", True), "toilet": (0.0, 0.4, "ceramic", False), "basin": (0.7, 0.9, "ceramic", False), "bath": (0.0, 0.55, "ceramic", True), "shower": (0.0, 0.05, "ceramic", False),
    "washer": (0.0, 0.85, "appliance", False), "heat-pump": (0.0, 1.9, "appliance", True), "tank": (0.0, 1.9, "appliance", True), "shelf": (0.0, 2.0, "oak", False), "bench": (0.0, 0.45, "oak", False), "other": (0.0, 0.35, "oak", False),
}
"""🪑️ Furniture and equipment as solids by kind: underside and top over the floor, material, and whether the piece stays at 1:100."""

STOREYS = ("cellar", "ground-floor", "upper-floor")
FLOOR = {"cellar": Y_CELLAR, "ground-floor": Y_GROUND, "upper-floor": Y_UPPER}
CEILING = {"cellar": Y_GROUND_SLAB, "ground-floor": Y_SOFFIT, "upper-floor": Y_CEILING}
"""🛗️ Finished floor and underside of the slab above per storey."""

WALLS = {
    "west": ("x", Z_BOX[0], T_WALL), "east": ("x", IZ1, T_WALL), "east-end": ("x", IZ_BAR, T_WALL), "spine": ("x", IZ1, T_WALL), "north": ("z", X_BOX[0], T_WALL), "south": ("z", IX1, T_WALL), "front": ("z", X_GLASS - 0.05, 0.05),
    "c-stair": ("x", STAIR_Z[1], T_STAIR_WALL, STAIR_FOOT, STAIR_HEAD + 0.1, "concrete"), "c-stair-end": ("z", STAIR_HEAD, 0.1, IZ0, STAIR_Z[1], "concrete"), "c-rooms": ("z", -3.9, T_PART, -1.45, IZ1, "drywall"),
    "g-stair": ("x", STAIR_Z[1], T_STAIR_WALL, STAIR_FOOT, STAIR_HEAD, "concrete"), "g-corridor": ("x", -0.35, T_PART, IX0, -3.6, "drywall"), "g-hall": ("z", -3.7, T_PART, -0.25, IZ1, "drywall"), "g-laundry": ("z", -5.4, T_PART, -0.25, IZ1, "drywall"), "g-wc": ("x", 1.15, T_PART, -5.3, -3.7, "drywall"),
    "u-bath": ("z", WELL[0] - 0.1, T_PART, IZ0, -0.45, "drywall"), "u-spine": ("x", -0.45, T_PART, IX0, 0.7, "drywall"), "u-children": ("z", -3.5, T_PART, -0.35, IZ1, "drywall"), "u-suite": ("z", 0.7, T_PART, -1.5, IZ1, "drywall"), "u-dressing": ("x", -1.5, T_PART, 0.8, 3.2, "drywall"), "u-master-bath": ("x", 0.5, T_PART, 0.8, 3.2, "drywall"), "u-master": ("z", 3.2, T_PART, IZ0, IZ1, "drywall"),
}
"""🧱️ Every wall that carries an opening or divides rooms: the axis it runs along, its low face on the other axis and its thickness; partitions also their span and material. `x` walls run along x at a z, `z` walls along z at an x; openings give their clear width along that axis."""

PARTITIONS = {"cellar": ("c-stair", "c-stair-end", "c-rooms"), "ground-floor": ("g-stair", "g-corridor", "g-hall", "g-laundry", "g-wc"), "upper-floor": ("u-bath", "u-spine", "u-children", "u-suite", "u-dressing", "u-master-bath", "u-master")}
"""🚧️ The partitions of each storey."""


def R(x0, x1, z0, z1):
    """⬛️ A rectangular room outline in plan, counter-clockwise."""
    return [(x0, z0), (x1, z0), (x1, z1), (x0, z1)]


ROOMS = {
    "cellar": [
        ("storage", "Storeroom", "Keller", "storage", [(IX0, IZ0), (STAIR_FOOT, IZ0), (STAIR_FOOT, -1.45), (-3.9, -1.45), (-3.9, IZ1), (IX0, IZ1)], (-5.8, 0.9)),
        ("technical", "Technical room", "Technikraum", "technical", [(-3.8, -1.45), (STAIR_HEAD + 0.1, -1.45), (STAIR_HEAD + 0.1, IZ0), (IX1, IZ0), (IX1, IZ1), (-3.8, IZ1)], (-2.95, 0.3)),
    ],
    "ground-floor": [
        ("entrance", "Entrance hall", "Eingangshalle", "entrance", [(-3.6, -1.45), (STAIR_HEAD, -1.45), (STAIR_HEAD, IZ0), (IX1, IZ0), (IX1, IZ1), (-3.6, IZ1)], (-1.15, -0.85)),
        ("corridor", "Corridor", "Flur", "corridor", [(IX0, IZ0), (STAIR_FOOT, IZ0), (STAIR_FOOT, -1.45), (-3.6, -1.45), (-3.6, -0.35), (IX0, -0.35)], (-5.3, -0.82)),
        ("wc", "WC", "WC", "wc", R(-5.3, -3.7, -0.25, 1.15), (-4.15, 0.2)),
        ("laundry", "Laundry", "Waschküche", "laundry", R(IX0, -5.4, -0.25, IZ1), (-6.3, 1.35)),
        ("pantry", "Pantry", "Vorrat", "pantry", R(-5.3, -3.7, 1.25, IZ1), (-4.55, 2.05)),
        ("kitchen", "Kitchen", "Kochen", "kitchen", R(IX0, -4.2, Z_SPINE, 7.0), (-6.45, 3.5)),
        ("dining", "Dining", "Essen", "dining", R(-4.2, IX1, Z_SPINE, 7.0), (-3.35, 3.6)),
        ("living", "Living", "Wohnen", "living", R(IX0, IX1, 7.0, IZ_BAR), (-4.0, 8.6)),
    ],
    "upper-floor": [
        ("bath", "Bath", "Bad", "bathroom", R(IX0, WELL[0] - 0.1, IZ0, -0.45), (-6.1, -1.25)),
        ("child-1", "Child's room 1", "Kinderzimmer 1", "bedroom", R(IX0, -3.5, -0.35, IZ1), (-5.2, 1.15)),
        ("child-2", "Child's room 2", "Kinderzimmer 2", "bedroom", R(-3.4, 0.7, -0.35, IZ1), (-1.1, 1.3)),
        ("corridor", "Corridor", "Flur", "corridor", [(WELL[0], IZ0), (3.2, IZ0), (3.2, -1.5), (0.7, -1.5), (0.7, -0.45), (WELL[0], -0.45)], (-0.45, -1.35)),
        ("dressing", "Dressing room", "Ankleide", "dressing", R(0.8, 3.2, -1.4, 0.5), (2.3, -0.2), "master"),
        ("master-bath", "Master bath", "Elternbad", "bathroom", R(0.8, 3.2, 0.6, IZ1), (2.05, 1.05), "master"),
        ("master", "Master bedroom", "Elternzimmer", "bedroom", R(3.3, X_GLASS - 0.05, IZ0, IZ1), (6.05, 0.1)),
        ("loggia", "Loggia", "Loggia", "loggia", R(X_GLASS, X_RAIL - 0.02, IZ0, IZ1), (8.75, 0.1)),
    ],
}
"""🚪️ The rooms of each storey: id, name in English and German, use, clear outline in plan (x, z), anchor of the label and the bedroom an ensuite room belongs to."""


def O(id, kind, a, b, wall, lo, hi, height, sill=0.0, swing=None):
    """🕳️ One opening: `lo` to `hi` is its clear width along the wall, `swing` = (hinge end, room it opens into, side of the wall as a sign on the axis across it)."""
    return {"id": id, "kind": kind, "between": (a, b), "wall": wall, "lo": lo, "hi": hi, "height": height, "sill": sill, "swing": swing}


def beam_openings():
    """🔲️ The windows of the bridge walls as openings of the upper floor, refused where they weaken the beam."""
    out = []
    for side, windows in BEAM_WINDOWS.items():
        for (_, a, w, *_a), (_, b, v, *_b) in zip(windows, windows[1:]):
            assert b - v / 2 - a - w / 2 >= max(w, v), f"post between {a} and {b} in the {side} wall"
        for n, (room, c, w, h, sill) in enumerate(windows):
            assert abs(c) - w / 2 >= SUPPORT_CLEAR and (c < 0 or max(w, h) <= SMALL), f"window at {c} in the {side} wall"
            out.append(O(f"beam-window-{side}-{n + 1}", "window", room, "outside", side, round(c - w / 2, 4), round(c + w / 2, 4), h, sill))
    return out


OPENINGS = {
    "cellar": [
        O("door-technical", "door", "storage", "technical", "c-rooms", -0.2, 0.7, 2.1, swing=("start", "storage", -1)),
    ],
    "ground-floor": [
        O("entrance-door", "door", "outside", "entrance", "south", 0.2, 1.3, 2.4, swing=("start", "entrance", -1)),
        O("window-entrance", "window", "entrance", "outside", "south", -1.2, -0.1, 2.4),
        O("passage-hall", "passage", "entrance", "corridor", ("z", -3.6, 0.0), -1.45, -0.35, 2.8),
        O("passage-dining", "passage", "entrance", "dining", "spine", -2.6, -1.0, 2.4),
        O("door-wc", "sliding", "corridor", "wc", "g-corridor", -4.8, -4.0, 2.1),
        O("door-laundry", "door", "corridor", "laundry", "g-corridor", -7.2, -6.4, 2.1, swing=("end", "laundry", 1)),
        O("door-pantry", "sliding", "kitchen", "pantry", "spine", -5.1, -4.3, 2.1),
        O("passage-kitchen-dining", "passage", "kitchen", "dining", ("z", -4.2, 0.0), Z_SPINE, 7.0, 2.8),
        O("passage-kitchen-living", "passage", "kitchen", "living", ("x", 7.0, 0.0), IX0, -4.2, 2.8),
        O("passage-dining-living", "passage", "dining", "living", ("x", 7.0, 0.0), -4.2, IX1, 2.8),
        O("window-dining", "window", "dining", "outside", "south", 3.25, 5.025, 2.4),
        O("sliding-dining", "sliding", "dining", "outside", "south", 5.025, 6.8, 2.4),
        O("sliding-living", "sliding", "living", "outside", "south", 7.2, 9.2, 2.4),
        O("window-living", "window", "living", "outside", "south", 9.2, 11.2, 2.4),
        O("window-living-east", "window", "living", "outside", "east-end", -3.4, -1.0, 1.0, 1.4),
    ],
    "upper-floor": [
        O("door-bath", "door", "corridor", "bath", "u-bath", -1.45, -0.55, 2.1, swing=("end", "bath", -1)),
        O("door-child-1", "door", "corridor", "child-1", "u-spine", -4.5, -3.6, 2.1, swing=("end", "child-1", 1)),
        O("door-child-2", "door", "corridor", "child-2", "u-spine", -1.3, -0.4, 2.1, swing=("start", "child-2", 1)),
        O("door-master", "door", "corridor", "master", "u-master", -2.5, -1.6, 2.1, swing=("start", "master", 1)),
        O("sliding-dressing", "sliding", "master", "dressing", "u-master", -1.3, -0.4, 2.1),
        O("door-master-bath", "sliding", "dressing", "master-bath", "u-master-bath", 2.3, 3.1, 2.1),
        O("window-bath", "window", "bath", "outside", "north", -1.9, -1.1, 1.0, 1.4),
        O("window-master-west", "window", "master", "loggia", "front", IZ0, -1.3, 2.7),
        O("glazing-panel-west", "sliding", "master", "loggia", "front", -1.3, 0.0, 2.7),
        O("glazing-panel-east", "sliding", "master", "loggia", "front", 0.0, 1.3, 2.7),
        O("window-master-east", "window", "master", "loggia", "front", 1.3, IZ1, 2.7),
    ] + beam_openings(),
}
"""🚪️ The openings of each storey; walls, door leaves, glazing, door swings of the plans and the layout block are all made from this table."""

FIXTURES = {
    "cellar": [
        ("shelf-north", "shelf", "storage", (-7.6, -7.1, -1.2, 2.4)), ("shelf-east", "shelf", "storage", (-6.6, -4.4, 2.1, 2.6)), ("workbench", "desk", "storage", (-5.9, -4.1, -1.45, -0.75)),
        ("buffer-tank", "tank", "technical", (-1.35, -0.55, -2.45, -1.65)), ("heat-pump", "heat-pump", "technical", (-1.0, -0.4, 0.0, 1.1)), ("pool-filter", "other", "technical", (-1.2, -0.4, 1.6, 2.4)), ("shelf-technical", "shelf", "technical", (-3.4, -1.8, 2.1, 2.6)),
    ],
    "ground-floor": [
        ("coat-wardrobe", "wardrobe", "entrance", (-3.6, -3.0, 0.3, 2.5)), ("hall-bench", "bench", "entrance", (-0.85, -0.4, 1.5, 2.5)),
        ("wc-toilet", "toilet", "wc", (-5.15, -4.75, 0.55, 1.15)), ("wc-basin", "basin", "wc", (-4.05, -3.7, 0.65, 1.1)),
        ("washer", "washer", "laundry", (-7.6, -7.0, 0.7, 1.3)), ("dryer", "washer", "laundry", (-7.6, -7.0, 1.3, 1.9)), ("laundry-sink", "basin", "laundry", (-7.6, -7.1, 2.0, 2.6)), ("laundry-shelf", "shelf", "laundry", (-6.4, -5.4, 2.2, 2.6)),
        ("pantry-shelf-west", "shelf", "pantry", (-5.3, -4.05, 1.25, 1.55)), ("pantry-shelf-south", "shelf", "pantry", (-4.05, -3.7, 1.25, 2.6)),
        ("kitchen-run", "kitchen-run", "kitchen", (-7.6, -7.0, Z_SPINE, 7.0)), ("kitchen-island", "island", "kitchen", (-5.9, -5.0, 4.0, 6.4)),
        ("dining-table", "table", "dining", (-2.5, -1.5, 4.3, 6.7)),
        *[(f"dining-chair-{n + 1}", "chair", "dining", (x, x + 0.45, 4.45 + 0.825 * (n % 3), 4.9 + 0.825 * (n % 3))) for n, x in enumerate((-3.0, -3.0, -3.0, -1.45, -1.45, -1.45))],
        ("sofa", "sofa", "living", (-3.7, -1.1, 10.7, 11.6)), ("armchair-1", "armchair", "living", (-3.4, -2.6, 8.0, 8.8)), ("armchair-2", "armchair", "living", (-2.1, -1.3, 8.0, 8.8)), ("coffee-table", "table", "living", (-3.0, -1.8, 9.35, 10.05)),
        ("bookshelf", "shelf", "living", (-7.6, -7.2, 7.6, 11.0)), ("reading-sofa", "sofa", "living", (-6.3, -5.4, 8.2, 10.4)),
    ],
    "upper-floor": [
        ("bathtub", "bath", "bath", (-7.6, -6.8, -2.6, -0.8)), ("bath-basin", "basin", "bath", (-6.6, -6.0, -2.6, -2.15)), ("bath-toilet", "toilet", "bath", (-5.85, -5.45, -2.6, -2.0)),
        ("child-1-bed", "bed", "child-1", (-7.6, -6.7, 0.6, 2.6)), ("child-1-wardrobe", "wardrobe", "child-1", (-7.6, -5.8, -0.35, 0.25)), ("child-1-desk", "desk", "child-1", (-5.9, -4.5, 1.9, 2.6)),
        ("child-2-bed", "bed", "child-2", (-0.2, 0.7, 0.6, 2.6)), ("child-2-wardrobe", "wardrobe", "child-2", (-3.3, -1.5, -0.35, 0.25)), ("child-2-desk", "desk", "child-2", (-2.9, -1.5, 1.9, 2.6)),
        ("dressing-wardrobe-north", "wardrobe", "dressing", (0.8, 1.4, -1.4, 0.5)), ("dressing-wardrobe-west", "wardrobe", "dressing", (1.4, 2.3, -1.4, -0.8)),
        ("master-shower", "shower", "master-bath", (0.8, 2.1, 1.7, 2.6)), ("master-toilet", "toilet", "master-bath", (0.8, 1.4, 0.85, 1.25)), ("master-basin", "basin", "master-bath", (2.7, 3.2, 1.5, 2.6)),
        ("master-bed", "bed", "master", (3.3, 5.3, 0.2, 2.0)), ("master-armchair", "armchair", "master", (6.2, 7.0, -2.2, -1.4)),
        ("loggia-lounger-1", "other", "loggia", (7.9, 9.7, -2.2, -1.5)), ("loggia-lounger-2", "other", "loggia", (7.9, 9.7, -1.2, -0.5)),
    ],
}
"""🛋️ Furniture and equipment per storey: id, kind, room and footprint (x0, x1, z0, z1) at real sizes."""


def wall_of(opening):
    """🧱️ The wall an opening sits in: (axis it runs along, low face, thickness)."""
    wall = opening["wall"]
    return (WALLS[wall] if isinstance(wall, str) else wall)[:3]


def line_of(opening):
    """📏️ The clear width of an opening as a line in plan on the axis of its wall."""
    run, at, t = wall_of(opening)
    c = at + t / 2
    return [(opening["lo"], c), (opening["hi"], c)] if run == "x" else [(c, opening["lo"]), (c, opening["hi"])]


def swing_of(opening):
    """🚪️ Hinge, closed end and open end of a door leaf in plan, on the face of the wall the leaf opens from."""
    run, at, t = wall_of(opening)
    hinge, _, side = opening["swing"]
    h, e = (opening["lo"], opening["hi"]) if hinge == "start" else (opening["hi"], opening["lo"])
    face = at + (t if side > 0 else 0)
    width = abs(e - h)
    if run == "x":
        return (h, face), (e, face), (h, face + side * width)
    return (face, h), (face, e), (face + side * width, h)


def layout(storey):
    """🗺️ The layout block of one storey."""
    T = lambda en, de: {"en": en, "de": de}
    rooms = []
    for id, en, de, use, outline, _, *ensuite in ROOMS[storey]:
        room = {"id": id, "title": T(en, de), "use": use, "outline": [[round(x, 4), round(z, 4)] for x, z in outline], "areaM2": round(area(outline), 2)}
        if ensuite:
            room["ensuiteOf"] = ensuite[0]
        rooms.append(room)
    openings = []
    for o in OPENINGS[storey]:
        item = {"id": o["id"], "kind": o["kind"], "between": list(o["between"]), "line": [[round(v, 4) for v in p] for p in line_of(o)], "headM": round(o["sill"] + o["height"], 4), "sillM": o["sill"]}
        if o["swing"]:
            item["swing"] = {"hinge": o["swing"][0], "into": o["swing"][1]}
        openings.append(item)
    fixtures = [{"id": id, "kind": kind, "room": room, "outline": [[x0, z0], [x1, z0], [x1, z1], [x0, z1]]} for id, kind, room, (x0, x1, z0, z1) in FIXTURES[storey]]
    return {"rooms": rooms, "openings": openings, "fixtures": fixtures}


def stairs():
    """🪜️ The two flights of the stair as the layout block states them: one above the other, the same footprint and well on every storey."""
    outline = [[round(x, 4), z] for x, z in R(STAIR_FOOT, STAIR_HEAD, *STAIR_Z)]
    well = [[round(x, 4), z] for x, z in R(WELL[0], WELL[1], *STAIR_Z)]
    flight = lambda id, a, ra, b, rb: {"id": id, "from": {"storey": a, "room": ra}, "to": {"storey": b, "room": rb}, "outline": outline, "widthM": STAIR_Z[1] - STAIR_Z[0], "risers": RISERS, "riseM": round(RISE, 4), "goingM": GOING, "well": well}
    return [flight("stair-cellar", "cellar", "storage", "ground-floor", "entrance"), flight("stair-upper", "ground-floor", "corridor", "upper-floor", "corridor")]


def terrain_y(x):
    """⛰️ Natural terrain level at x."""
    return -SLOPE * (x - 3.0)


def stair_profile(y0):
    """🪜️ Side profile (x, y) of a flight from STAIR_FOOT at level y0 up to STAIR_HEAD one storey higher: seventeen treads, the eighteenth riser is the edge of the slab above, which the sloped soffit meets flush with its underside."""
    top = [(STAIR_FOOT, y0)]
    for n in range(RISERS - 1):
        top += [(STAIR_FOOT + GOING * n, y0 + RISE * (n + 1)), (STAIR_FOOT + GOING * (n + 1), y0 + RISE * (n + 1))]
    depth = Y_UPPER - Y_SOFFIT - RISE
    return top + [(STAIR_HEAD, y0 + Y_UPPER - Y_GROUND - RISE - depth), (STAIR_FOOT + depth * GOING / RISE, y0)]


def ground_y(x, z):
    """🌱️ The finished ground one stands on at a point in plan outside the house: terrace, access path, lower path and seat, else the natural slope."""
    paved = lambda fields: any(a < z < b and c < x < d for (a, b), (c, d) in fields)
    if 0 < x < EDGE_X and (TERRACE_Z[0] < z < TERRACE_Z[1] or paved(PAVED)):
        return 0.0
    if paved(LOWER_PAVED) or (STEPS_Z[0] < z < STEPS_Z[1] and STEPS_FOOT < x < STEPS_END):
        return LOWER_Y
    return terrain_y(x)


FOOT_TOP = terrain_y(PIPE_FOOT[0] - FOOTING / 2)
"""🦶️ Level top of the footing of the pipe: flush with the slope at its uphill edge."""


def pipe_axis(count):
    """🔴️ Centre line of the pipe as (x, y, z) from foot to top and its length: it leaves the base plate plumb, sweeps in one quarter of an ellipse up to the soffit at the cantilever tip, which it meets level, and runs on level under its head plate."""
    (fx, fz), (tx, tz) = PIPE_FOOT, PIPE_TOP
    y0, y1 = FOOT_TOP + 0.03, Y_UNDER - 0.03 - PIPE_D / 2
    points = [(fx + (tx - fx) * (1 - math.cos(a)), y0 + (y1 - y0) * math.sin(a), fz + (tz - fz) * (1 - math.cos(a))) for a in (math.pi / 2 * n / (count - 1) for n in range(count))]
    reach = math.hypot(tx - fx, tz - fz)
    points += [(tx + (tx - fx) / reach * PIPE_TAIL * n / 4, y1, tz + (tz - fz) / reach * PIPE_TAIL * n / 4) for n in (1, 2, 3, 4)]
    return points, sum(math.dist(a, b) for a, b in zip(points, points[1:]))


def in_pool(x, z):
    """🏊️ Whether a point in plan lies in the pit of the pool shell."""
    return POOL_X[0] - POOL_WALL < x < EDGE_X and POOL_Z[0] - POOL_WALL < z < POOL_Z[1] + POOL_WALL


LAWN = 0.1
"""🌱️ Thickness of the lawn with its topsoil on the soil."""


def site(level, whole=False):
    """⛰️ The terrain of one scale: the soil as one solid under the natural slope with the pit of the house, the level terrace between its walls with their trenches, the pool pit, the beds of paths, gravel and garden steps, the lower path and seat and the pit of the pipe footing, and the lawn as one thin layer per connected patch on it; `whole` gives soil and lawn as the one ground the drawings cut."""
    (tz0, tz1), (fx, fz), half = TERRACE_Z, PIPE_FOOT, FOOTING / 2
    xs = sorted({X_PLOT[0], X_BOX[0] - STRIP, X_BOX[0], 0.0, T_SITE, PATH_X[0], POOL_X[0] - POOL_WALL, 3.0, PATH_X[1], EDGE_X - T_SITE, EDGE_X, TROUGH_X, STEPS_FOOT - 0.5, STEPS_FOOT, 3.0 - (LOWER_Y - PAVING_T) / SLOPE, 3.0 - (LOWER_Y - PAVING_T + LAWN) / SLOPE, STEPS_END, STEPS_END + 0.5, fx - half, fx + half, X_PLOT[1]})
    zs = sorted({Z_PLOT[0], tz0, tz0 + T_SITE, STEPS_Z[0], STEPS_Z[1], Z_BOX[0] - STRIP, Z_BOX[0], fz - half, fz + half, Z_BOX[1], POOL_Z[0] - POOL_WALL, 4.0, 7.0, POOL_Z[1] + POOL_WALL, Z_BAR[1], Z_BAR[1] + STRIP, 13.75, tz1 - T_SITE, tz1, Z_PLOT[1]})
    within = lambda fields, x, z: any(a < z < b and c < x < d for (a, b), (c, d) in fields)
    grass = {}
    def top(x, z):
        xm, zm = (x[0] + x[1]) / 2, (z[0] + z[1]) / 2
        flat = lambda h: (h, h)
        def natural(drop=0.0):
            if not drop:
                grass[(xm, zm)] = True
            return (terrain_y(x[0]) - drop, terrain_y(x[1]) - drop)
        if X_BOX[0] < xm < 0 and Z_BOX[0] < zm < Z_BAR[1]:
            return flat(Y_CELLAR_BASE if zm < Z_BOX[1] else Y_GROUND_SLAB)
        if xm < 0:
            strip = X_BOX[0] - STRIP < xm and Z_BOX[0] - STRIP < zm < Z_BAR[1] + STRIP
            return natural(0.1 if strip and level <= 1 else 0.0)
        if xm < EDGE_X:
            if within(PAVED, xm, zm) and not xm > EDGE_X - T_SITE:
                return flat(-PAVING_T)
            if not tz0 < zm < tz1:
                return natural()
            if in_pool(xm, zm):
                return flat(-POOL_DEPTH - POOL_WALL)
            if xm < T_SITE:
                return flat(-PAVING_T)
            if xm > EDGE_X - T_SITE:
                return flat(-1.2)
            if zm < tz0 + T_SITE or zm > tz1 - T_SITE:
                return (min(terrain_y(x[0]), 0.0) - SIDE_FOOT, min(terrain_y(x[1]), 0.0) - SIDE_FOOT)
            if within([GRAVEL_BED], xm, zm) and level <= 1:
                return flat(-0.1)
            grass[(xm, zm)] = True
            return flat(0.0)
        if xm < TROUGH_X and POOL_Z[0] - POOL_WALL < zm < POOL_Z[1] + POOL_WALL and level <= 2:
            return flat(-1.25)
        if xm < STEPS_END and STEPS_Z[0] < zm < STEPS_Z[1]:
            return natural(0.45)
        if within(LOWER_PAVED, xm, zm):
            return flat(LOWER_Y - PAVING_T)
        if abs(xm - fx) < half and abs(zm - fz) < half:
            return flat(FOOT_TOP - 1.0)
        return natural()
    def soil(x, z):
        h0, h1 = top(x, z)
        return (h0 - LAWN, h1 - LAWN) if grass.get(((x[0] + x[1]) / 2, (z[0] + z[1]) / 2)) else (h0, h1)
    if whole:
        return Field("terrain", xs, zs, top, Y_DATUM, "lawn", TONE["lawn"])
    field = Field("terrain", xs, zs, soil, Y_DATUM, "soil", TONE["soil"])
    tops = {(i, j): top((xs[i], xs[i + 1]), (zs[j], zs[j + 1])) for i in range(len(xs) - 1) for j in range(len(zs) - 1) if grass.get(((xs[i] + xs[i + 1]) / 2, (zs[j] + zs[j + 1]) / 2))}
    patches, left = [], set(tops)
    while left:
        patch, front = set(), [min(left)]
        while front:
            cell = front.pop()
            if cell in left:
                left.discard(cell)
                patch.add(cell)
                front += [(cell[0] + di, cell[1] + dj) for di, dj in ((1, 0), (-1, 0), (0, 1), (0, -1))]
        patches.append(patch)
    patches.sort(key=lambda patch: (-len(patch), min(patch)))
    return [field] + [Sheet("lawn" if n == 0 else f"lawn-{n + 1}", xs, zs, {cell: tops[cell] for cell in patch}, LAWN, "lawn", TONE["lawn"]) for n, patch in enumerate(patches)]


def build(scale):
    """🏗️ The prisms of the house and its site at one scale, coarser scales being their own abstraction."""
    level = {50: 0, 100: 1, 200: 2, 500: 3}[scale]
    layered, fine = level <= 1, level == 0
    out = []

    def add(id, ax, poly, lo, hi, mat, **kw):
        kw.setdefault("tone", TONE[mat])
        out.append(Prism(id, ax, poly, lo, hi, mat, **kw))

    def box(id, x, y, z, mat, ax=None, **kw):
        ext = {"x": x[1] - x[0], "y": y[1] - y[0], "z": z[1] - z[0]}
        ax = ax or min(ext, key=ext.get)
        poly = {"z": rect(x[0], x[1], y[0], y[1]), "x": rect(y[0], y[1], z[0], z[1]), "y": rect(z[0], z[1], x[0], x[1])}[ax]
        lo, hi = {"x": x, "y": y, "z": z}[ax]
        add(id, ax, poly, lo, hi, mat, **kw)

    def plate(id, run, lo, hi, outline, mat, holes=(), **kw):
        turn = (lambda ring: ring) if run == "x" else (lambda ring: [(y, h) for h, y in ring])
        add(id, "z" if run == "x" else "x", turn(outline), lo, hi, mat, holes=[turn(h) for h in holes], **kw)

    def holes(wall, *storeys, low=-1e9, high=1e9, kinds=("door", "passage", "sliding", "window")):
        found = []
        for storey in storeys:
            for o in OPENINGS[storey]:
                if o["wall"] == wall and o["kind"] in kinds and low <= o["lo"] and o["hi"] <= high and (level < 3 or o["kind"] == "window" or o["wall"] in ("south", "front")):
                    y = FLOOR[storey] + o["sill"]
                    found.append((o["lo"], o["hi"], y, y + o["height"]))
        merged = []
        for a, b, y0, y1 in sorted(found):
            if merged and abs(merged[-1][1] - a) < 1e-9 and merged[-1][2:] == (y0, y1):
                merged[-1] = (merged[-1][0], b, y0, y1)
            else:
                merged.append((a, b, y0, y1))
        return [rect(*hole) for hole in merged]

    def skin(id, run, outer, inward, face_ring, ins, rc, region, face, openings=(), rc_holes=None, coarse=None, ground=None, through=()):
        rc_holes = openings if rc_holes is None else rc_holes
        if not layered:
            plate(id, run, outer, outer + inward * T_WALL, coarse or face_ring, "skin", rc_holes, region=region, face=face, structural=True)
            return
        a, b = outer + inward * SKIN, outer + inward * T_INS
        base = outer + inward * RELIEF
        us = [p[0] for p in face_ring]
        inset = {min(us): min(us) + (RELIEF if run == "z" else 0), max(us): max(us) - (RELIEF if run == "z" and max(us) != Z_BOX[1] else 0)}
        plate(id + "-skin", run, base, a, [(inset.get(u, u), v) for u, v in face_ring], "skin", openings, region=region, face=face)
        spans = [(h[0][0], h[1][0], h[0][1], h[2][1]) for h in openings]
        for n, (u0, u1, v0, v1) in enumerate(shell.ribs(face_ring, spans, SEED[id])):
            v0 = max(v0, ground(u0) - 0.3) if ground else v0
            if v1 - v0 > 0.25:
                plate(f"{id}-rib-{n + 1}", run, outer, base, rect(u0, u1, v0, v1), "skin")
        rings = ins if isinstance(ins[0], list) else [ins]
        for n, ring in enumerate(rings):
            us = [p[0] for p in ring]
            mine = [h for h in [*openings, *through] if min(us) < h[0][0] < max(us)]
            plate(id + "-eps" + ("" if n == 0 else f"-{n + 1}"), run, a, b, ring, "eps", [rect(h[0][0] - T_LINING, h[1][0] + T_LINING, h[0][1] - T_LINING, h[2][1] + T_LINING) for h in mine])
        for n, h in enumerate(openings):
            (lo, y0), (hi, y1) = h[0], h[2]
            plate(f"{id}-lining-{n + 1}", run, a, b, rect(lo - T_LINING, hi + T_LINING, y0 - T_LINING, y1 + T_LINING), "skin", [rect(lo, hi, y0, y1)])
        plate(id + "-inner-skin", run, b, outer + inward * T_WALL, rc, "concrete", rc_holes)

    bx0, bx1 = X_BOX
    bz0, bz1 = Z_BOX
    rz1 = Z_BAR[1]
    i, w, k = T_INS, T_WALL, SKIN
    zb = Z_SPINE
    cb, sof, par = Y_CELLAR_BASE, Y_SOFFIT, Y_PARAPET
    tip = bx1 - k if layered else bx1
    tz0, tz1 = TERRACE_Z

    ground = dict(bone="site", role="ground")
    out.extend(site(level))
    add("paving", "y", union([[rect(a, b, c, d)] for (a, b), (c, d) in PAVED])[0][0], -PAVING_T, 0, "paving", region="terrain", face="+y", **ground)
    add("lower-paving", "y", union([[rect(a, b, c, d)] for (a, b), (c, d) in LOWER_PAVED])[0][0], LOWER_Y - PAVING_T, LOWER_Y, "paving", **ground)
    if level <= 1:
        box("swing-gravel", GRAVEL_BED[1], (-0.1, 0), GRAVEL_BED[0], "gravel", ax="y", **ground)
        bed = lambda x0, x1: [(x0, terrain_y(x0) - 0.1), (x1, terrain_y(x1) - 0.1), (x1, terrain_y(x1)), (x0, terrain_y(x0))]
        add("gravel-strip-north", "z", bed(bx0 - STRIP, bx0), bz0 - STRIP, rz1 + STRIP, "gravel", **ground)
        add("gravel-strip-west", "z", bed(bx0, 0), bz0 - STRIP, bz0, "gravel", **ground)
        add("gravel-strip-east", "z", bed(bx0, 0), rz1, rz1 + STRIP, "gravel", **ground)
    px0, pz0, pz1 = POOL_X[0] - POOL_WALL, POOL_Z[0] - POOL_WALL, POOL_Z[1] + POOL_WALL
    floor = -POOL_DEPTH
    weir = WATER_Y - 0.01
    box("garden-wall-west", (0, T_SITE), (-PAVING_T, 0.9), (tz0, bz0), "concrete", ax="x", **ground)
    box("garden-wall-east", (0, T_SITE), (-PAVING_T, 0.9), (rz1, tz1), "concrete", ax="x", **ground)
    box("terrace-wall-west", (EDGE_X - T_SITE, EDGE_X), (-1.2, 0), (tz0, pz0), "concrete", ax="x", **ground)
    box("terrace-wall-east", (EDGE_X - T_SITE, EDGE_X), (-1.2, 0), (pz1, tz1), "concrete", ax="x", **ground)
    crest = lambda x: max(0.0, 0.9 * (PATH_X[1] - x) / (PATH_X[1] - T_SITE))
    base = lambda x: min(terrain_y(x), 0.0) - SIDE_FOOT
    def side_wall(id, x0, x1, z0):
        stops = sorted({x for x in (x0, 3.0, PATH_X[1], x1) if x0 <= x <= x1})
        add(id, "z", [(x, base(x)) for x in stops] + [(x, crest(x)) for x in reversed(stops)], z0, z0 + T_SITE, "concrete", **ground)
    side_wall("side-wall-west-uphill", T_SITE, PATH_X[0], tz0)
    side_wall("side-wall-west-downhill", PATH_X[1], EDGE_X - T_SITE, tz0)
    side_wall("side-wall-east", T_SITE, EDGE_X - T_SITE, tz1 - T_SITE)
    end = STEPS_END
    bed = [(end, LOWER_Y), (end, terrain_y(end) - 0.45), (EDGE_X, terrain_y(EDGE_X) - 0.45)]
    if level <= 1:
        count = STEPS_N if fine else STEPS_N // 2
        going, rise = STEPS_GOING * STEPS_N / count, STEPS_RISE * STEPS_N / count
        steps = [p for n in range(1, count + 1) for p in ((EDGE_X + going * (n - 1), -rise * n), (EDGE_X + going * n, -rise * n))]
        tread = lambda x: max(LOWER_Y, -rise * (int((x - EDGE_X) / going) + 1))
    else:
        steps = [(EDGE_X, -STEPS_RISE), (STEPS_FOOT, LOWER_Y)]
        tread = lambda x: max(LOWER_Y, -STEPS_RISE + (LOWER_Y + STEPS_RISE) * (x - EDGE_X) / (STEPS_FOOT - EDGE_X))
    if level <= 2:
        rail = lambda x: 0.9 + LOWER_Y * (x - EDGE_X) / (STEPS_FOOT - EDGE_X)
        z0 = STEPS_Z[0] + 0.04
        add("garden-steps-handrail", "z", [(EDGE_X - 0.2, rail(EDGE_X - 0.2)), (STEPS_FOOT + 0.3, rail(STEPS_FOOT + 0.3)), (STEPS_FOOT + 0.3, rail(STEPS_FOOT + 0.3) + 0.04), (EDGE_X - 0.2, rail(EDGE_X - 0.2) + 0.04)], z0, z0 + 0.04, "steel", bone="site", role="detail")
        for n, x in enumerate((EDGE_X - 0.14, EDGE_X + STEPS_GOING * 5.5 - 0.02, STEPS_FOOT + 0.2)):
            box(f"garden-steps-post-{n + 1}", (x, x + 0.04), (0.0 if x < EDGE_X else tread(x + 0.02), rail(x + 0.02)), (z0, z0 + 0.04), "steel", ax="y", bone="site", role="detail")
    add("garden-steps", "z", steps + bed, STEPS_Z[0], STEPS_Z[1], "concrete", **ground)
    (fx, fz), half = PIPE_FOOT, FOOTING / 2
    box("pipe-footing", (fx - half, fx + half), (FOOT_TOP - 1.0, FOOT_TOP + (0.0 if level <= 1 else 0.03)), (fz - half, fz + half), "concrete", ax="y", **ground)
    if level <= 1:
        box("pipe-base-plate", (fx - PLATE / 2, fx + PLATE / 2), (FOOT_TOP, FOOT_TOP + 0.03), (fz - PLATE / 2, fz + PLATE / 2), "steel", ax="y", bone="site", role="detail")
    for n, (dx, dz) in enumerate(((-1, -1), (1, -1), (1, 1), (-1, 1)) if level <= 1 else ()):
        box(f"pipe-bolt-{n + 1}", (fx + 0.26 * dx - 0.02, fx + 0.26 * dx + 0.02), (FOOT_TOP + 0.03, FOOT_TOP + 0.08), (fz + 0.26 * dz - 0.02, fz + 0.26 * dz + 0.02), "steel", ax="y", bone="site", role="detail")
    if level <= 2:
        add("pool-shell", "y", rect(pz0, pz1, px0, EDGE_X), floor, weir, "concrete", holes=[rect(POOL_Z[0], POOL_Z[1], POOL_X[0], POOL_X[1])], bone="site")
        box("pool-floor", (px0, EDGE_X), (floor - POOL_WALL, floor), (pz0, pz1), "concrete", ax="y", inside=True, bone="site")
        add("pool-water", "y", rect(POOL_Z[0], POOL_Z[1], POOL_X[0], POOL_X[1]), floor, WATER_Y, "water", bone="pool-water", role="ground", region="pool-water", face="+y")
    else:
        box("pool-shell", (px0, EDGE_X), (floor - POOL_WALL, WATER_Y - 0.4), (pz0, pz1), "concrete", ax="y", inside=True, bone="site")
        box("pool-water", (px0, EDGE_X), (WATER_Y - 0.4, WATER_Y), (pz0, pz1), "water", ax="y", bone="pool-water", role="ground", region="pool-water", face="+y")
    if level <= 1:
        add("pool-coping", "y", [(pz0, px0), (pz1, px0), (pz1, EDGE_X), (POOL_Z[1], EDGE_X), (POOL_Z[1], POOL_X[0]), (POOL_Z[0], POOL_X[0]), (POOL_Z[0], EDGE_X), (pz0, EDGE_X)], weir, 0, "paving", region="terrain", face="+y", **ground)
        count, going, rise = (4, 0.3, 0.28) if fine else (2, 0.6, 0.56)
        steps = [(floor, POOL_Z[0])]
        for n in range(count):
            steps += [(floor + rise * (count - n), POOL_Z[0] + going * n), (floor + rise * (count - n), POOL_Z[0] + going * (n + 1))]
        add("pool-steps", "x", steps + [(floor, POOL_Z[0] + going * count)], POOL_X[0], POOL_X[0] + 1.2, "concrete", bone="site", inside=True)
        add("pool-trough", "y", [(pz0, EDGE_X), (pz0 + 0.15, EDGE_X), (pz0 + 0.15, TROUGH_X - 0.12), (pz1 - 0.15, TROUGH_X - 0.12), (pz1 - 0.15, EDGE_X), (pz1, EDGE_X), (pz1, TROUGH_X), (pz0, TROUGH_X)], -1.1, -0.75, "concrete", bone="site")
        box("pool-trough-floor", (EDGE_X, TROUGH_X), (-1.25, -1.1), (pz0, pz1), "concrete", ax="y", bone="site", inside=True)
        box("pool-trough-water", (EDGE_X, TROUGH_X - 0.12), (-1.1, -0.85), (pz0 + 0.15, pz1 - 0.15), "water", ax="y", bone="pool-water", role="ground", region="pool-water", face="+y")
    elif level == 2:
        box("pool-trough", (EDGE_X, TROUGH_X), (-1.25, -0.75), (pz0, pz1), "concrete", ax="y", bone="site")

    roof, bpar, gs = Y_BAR_ROOF, Y_BAR_PARAPET, Y_GROUND_SLAB
    cbs, gss = cb + shell.INNER, gs + shell.INNER
    core = [(bx0 + i, cbs), (-i, cbs), (-i, sof), (tip, sof), (tip, par), (bx0 + i, par)]
    upper = holes("east", "upper-floor")
    spine = holes("spine", "ground-floor")
    north = holes("north", "upper-floor")
    south = holes("south", "ground-floor")
    skin("west-wall", "x", bz0, 1, [(bx0 + k, cb), (-k, cb), (-k, sof), (tip, sof), (tip, par), (bx0 + k, par)], core, core, "wall-west", "-z", holes("west", "upper-floor"), ground=lambda x: ground_y(x, bz0 - 0.1), coarse=[(bx0, cb), (0, cb), (0, sof), (bx1, sof), (bx1, par), (bx0, par)])
    if layered:
        skin("east-wall", "x", bz1, -1, [(bx0 + k, roof), (-k, roof), (-k, sof), (tip, sof), (tip, par), (bx0 + k, par)], core, core, "wall-east", "+z", upper, upper + spine, through=spine)
        plate("spine-outer-skin", "x", bz1 - k, bz1, rect(bx0 + k, -k, cb, roof), "concrete", spine, inside=True)
        for n, h in enumerate(spine):
            plate(f"spine-lining-{n + 1}", "x", bz1 - i, bz1 - k, rect(h[0][0] - T_LINING, h[1][0] + T_LINING, h[0][1] - T_LINING, h[2][1] + T_LINING), "concrete", [h], inside=True)
        hill = lambda x: (lambda u: ground_y(x, u))
        skin("north-wall", "z", bx0, 1, [(bz0, cb), (bz1, cb), (bz1, gs), (rz1, gs), (rz1, bpar), (bz1, bpar), (bz1, par), (bz0, par)], [rect(bz0 + k, bz1 - k, cbs, par), rect(bz1, rz1 - k, gss, bpar)], rect(IZ0, IZ1, cbs, par), "wall-north", "-x", north, ground=hill(bx0 - 0.1))
        plate("north-bar-wall-inner-skin", "z", bx0 + i, bx0 + w, rect(zb, IZ_BAR, gss, bpar), "concrete")
        skin("south-wall", "z", 0, -1, [(bz0, cb), (bz1, cb), (bz1, gs), (rz1, gs), (rz1, bpar), (bz1, bpar), (bz1, sof), (bz0, sof)], [rect(bz0 + k, bz1 - k, cbs, sof), rect(bz1, rz1 - k, gss, bpar)], rect(IZ0, IZ1, cbs, sof), "wall-south", "+x", south, holes("south", "ground-floor", high=bz1), ground=hill(0.1))
        plate("south-bar-wall-inner-skin", "z", -w, -i, rect(zb, IZ_BAR, gss, bpar), "concrete", holes("south", "ground-floor", low=bz1))
        plate("front-skin", "z", tip, bx1, rect(bz0, bz1, sof, par), "skin", [rect(IZ0, IZ1, Y_UPPER, Y_CEILING)], region="wall-south", face="+x")
        add("soffit-skin", "y", rect(bz0, bz1, 0, bx1), Y_UNDER, sof, "skin", region="soffit", face="-y")
    else:
        skin("east-wall", "x", bz1, -1, [(bx0, cb), (0, cb), (0, sof), (bx1, sof), (bx1, par), (bx0, par)], None, None, "wall-east", "+z", (), upper + spine)
        skin("north-wall", "z", bx0, 1, rect(bz0 + w, bz1 - w, cb, par), None, None, "wall-north", "-x", (), north)
        skin("north-bar-wall", "z", bx0, 1, rect(bz1, rz1 - w, gs, bpar), None, None, "wall-north", "-x")
        skin("south-wall", "z", 0, -1, rect(bz0 + w, bz1 - w, cb, sof), None, None, "wall-south", "+x", (), holes("south", "ground-floor", high=bz1))
        skin("south-bar-wall", "z", 0, -1, rect(bz1, rz1 - w, gs, bpar), None, None, "wall-south", "+x", (), holes("south", "ground-floor", low=bz1))
    end_holes = holes("east-end", "ground-floor")
    skin("east-end-wall", "x", rz1, -1, rect(bx0 + k, -k, gs, bpar), rect(bx0 + i, -i, gss, bpar), rect(bx0 + i, -i, gss, bpar), "wall-east", "+z", end_holes, ground=lambda x: ground_y(x, rz1 + 0.1), coarse=rect(bx0, 0, gs, bpar))

    sz0, sz1 = STAIR_Z
    well = lambda x1, e=0.0: [(IZ0, IX0), (IZ1, IX0), (IZ1, x1), (IZ0, x1), (IZ0, WELL[1] + e), (sz1 + e, WELL[1] + e), (sz1 + e, WELL[0] - e), (IZ0, WELL[0] - e)]
    e = shell.INNER
    well_edge = [(IZ0, WELL[0] - e), (sz1 + e, WELL[0] - e), (sz1 + e, WELL[1] + e), (IZ0, WELL[1] + e), (IZ0, WELL[1]), (sz1, WELL[1]), (sz1, WELL[0]), (IZ0, WELL[0])]
    def slab(id, poly, y0, y1, finish="screed", region=None, face=None, top_region=None, inside=True, holes=(), coarse="concrete", open_below=False, core=None, under=None, edge=None):
        if layered:
            for part, a, b in shell.slab(y0, y1, finish == "roof-gravel"):
                if part == "under" and open_below:
                    continue
                a = y0 if part == "core" and open_below else a
                mat = {"core": "eps", "finish": finish}.get(part, "concrete")
                add(f"{id}-{part}", "y", {"core": core, "under": under}.get(part) or poly, a, b, mat, inside=inside, region=top_region if part == "finish" else None, face="+y" if top_region and part == "finish" else None, holes=holes)
                if part == "core" and edge:
                    add(f"{id}-edge", "y", edge, a, b, "concrete", inside=inside)
        else:
            add(id, "y", poly, y0, y1, coarse, structural=True, inside=inside, region=top_region or region, face="+y" if top_region else face, holes=holes)
    (lx0, lx1), (lz0, lz1) = ROOFLIGHT
    light = [rect(lz0, lz1, lx0, lx1)] if level <= 2 else []
    slab("cellar-slab", rect(IZ0, IZ1, IX0, IX1), cb, Y_CELLAR, under=rect(bz0 + k, bz1 - k, bx0 + k, -k))
    slab("ground-slab", well(IX1), Y_GROUND_SLAB, Y_GROUND, core=well(IX1, e), edge=well_edge)
    slab("ground-slab-bar", rect(zb, IZ_BAR, IX0, IX1), Y_GROUND_SLAB, Y_GROUND, under=rect(zb, rz1 - k, bx0 + k, -k))
    if layered:
        slab("upper-slab", well(0.0), sof, Y_UPPER, core=well(0.0, e), edge=well_edge)
        slab("cantilever-slab", rect(IZ0, IZ1, 0.0, tip), sof, Y_UPPER, inside=False, open_below=True)
    else:
        slab("upper-slab", well(tip), sof, Y_UPPER, region="soffit", face="-y", inside=False, coarse="skin")
    slab("bar-roof", rect(zb, IZ_BAR, IX0, IX1), sof, Y_BAR_ROOF, finish="roof-gravel", top_region="roof", inside=False, holes=light, coarse="roof-gravel")
    slab("box-roof", rect(IZ0, IZ1, IX0, bx1 - T_FASCIA), Y_CEILING, Y_ROOF, finish="roof-gravel", top_region="roof", inside=False, coarse="roof-gravel")
    if layered:
        box("roof-fascia-inner-skin", (bx1 - T_FASCIA, bx1 - T_FASCIA + shell.INNER), (Y_CEILING, par), (IZ0, IZ1), "concrete", ax="x")
        box("roof-fascia-eps", (bx1 - T_FASCIA + shell.INNER, tip), (Y_CEILING + shell.OUTER, par), (IZ0, IZ1), "eps", ax="x")
        box("roof-fascia-under", (bx1 - T_FASCIA + shell.INNER, tip), (Y_CEILING, Y_CEILING + shell.OUTER), (IZ0, IZ1), "concrete", ax="x")
    else:
        box("roof-fascia", (bx1 - T_FASCIA, bx1), (Y_CEILING, par), (IZ0, IZ1), "skin", ax="x", region="wall-south", face="+x", structural=True)
    if light:
        add("rooflight-kerb", "y", rect(lz0 - 0.12, lz1 + 0.12, lx0 - 0.12, lx1 + 0.12), Y_BAR_ROOF, Y_BAR_ROOF + 0.25, "aluminium", holes=light)
        add("rooflight", "y", rect(lz0 - 0.12, lz1 + 0.12, lx0 - 0.12, lx1 + 0.12), Y_BAR_ROOF + 0.25, Y_BAR_ROOF + 0.3, "glass", role="glazing", region="glazing")
    if level <= 1:
        e = 0.02
        add("box-coping", "y", rect(bz0 - e, bz1 + e, bx0 - e, bx1 + e), par, par + COPING, "aluminium", holes=[rect(IZ0, IZ1, IX0, bx1 - T_FASCIA)])
        add("bar-coping", "y", [(bz1, bx0 - e), (rz1 + e, bx0 - e), (rz1 + e, e), (bz1, e), (bz1, IX1), (IZ_BAR, IX1), (IZ_BAR, IX0), (bz1, IX0)], Y_BAR_PARAPET, Y_BAR_PARAPET + COPING, "aluminium")

    glass = dict(role="glazing", region="glazing")
    def glaze(o, storey):
        run, at, t = wall_of(o)
        c = at + t / 2 - (0.075 * (1 if at > -1 else -1) if o["kind"] == "sliding" and level <= 1 else 0)
        y0 = FLOOR[storey] + o["sill"]
        y1 = y0 + o["height"]
        frame = 0 if not fine or o["wall"] == "front" else (0.03 if o["height"] <= SMALL else 0.06)
        thick = 0.048 if level <= 2 else 0.1
        if frame:
            plate(o["id"] + "-frame", run, c - 0.035, c + 0.035, rect(o["lo"], o["hi"], y0, y1), "frame", [rect(o["lo"] + frame, o["hi"] - frame, y0 + frame, y1 - frame)])
        plate(o["id"], run, c - thick / 2, c + thick / 2, rect(o["lo"] + frame, o["hi"] - frame, y0 + frame, y1 - frame), "glass", sheet=level == 3 and min(o["hi"] - o["lo"], o["height"]) >= 2.0, **glass)
        if fine and o["sill"] > 0:
            outer, sign = (at, -1) if at < -1 else (at + t, 1)
            depth = sorted((c + sign * 0.035, outer + sign * 0.03))
            add(o["id"] + "-sill", "y", rect(*depth, o["lo"], o["hi"]) if run == "x" else rect(o["lo"], o["hi"], *depth), y0, y0 + 0.02, "aluminium")
    for storey in STOREYS:
        for o in OPENINGS[storey]:
            if o["kind"] in ("window", "sliding") and "outside" in o["between"] or o["id"].startswith("window-master"):
                glaze(o, storey)
    door = next(o for o in OPENINGS["ground-floor"] if o["id"] == "entrance-door")
    c = IX1 + T_WALL / 2
    if fine:
        plate("entrance-door-frame", "z", c - 0.05, c + 0.05, rect(door["lo"], door["hi"], Y_GROUND, Y_GROUND + door["height"]), "frame", [rect(door["lo"] + 0.06, door["hi"] - 0.06, Y_GROUND + 0.02, Y_GROUND + door["height"] - 0.06)])
        plate("entrance-door", "z", c - 0.035, c + 0.035, rect(door["lo"] + 0.06, door["hi"] - 0.06, Y_GROUND + 0.02, Y_GROUND + door["height"] - 0.06), "oak")
    else:
        plate("entrance-door", "z", c - 0.05, c + 0.05, rect(door["lo"], door["hi"], Y_GROUND, Y_GROUND + door["height"]), "oak")
    guard = (Y_BAR_PARAPET + (COPING if level <= 1 else 0), Y_BAR_PARAPET + COPING + ROOF_GUARD)
    plate_t = (0.02, 0.02, 0.04, 0.11)[level]
    box("roof-guard-north", (bx0 + 0.04, bx0 + 0.04 + plate_t), guard, (bz1, rz1 - 0.04 - plate_t), "safety-glass", ax="x", sheet=level <= 1, role="glazing")
    box("roof-guard-east", (bx0 + 0.04, ROOF_GUARD_END), guard, (rz1 - 0.04 - plate_t, rz1 - 0.04), "safety-glass", ax="z", sheet=level <= 1, role="glazing")
    add("loggia-railing", "x", rect(Y_UPPER, Y_UPPER + 1.1, IZ0, IZ1), X_RAIL - 0.02, X_RAIL, "safety-glass", sheet=True, **glass)
    if level <= 2:
        axis = pipe_axis(PIPE_SECTIONS[scale])[0]
        crown = []
        for n in range(len(axis) - 5, 0, -1):
            (ax, ay, _), (bx, by, _) = axis[n - 1], axis[n + 1]
            length = math.hypot(bx - ax, by - ay)
            p = (axis[n][0] + (by - ay) / length * PIPE_D / 2, axis[n][1] - (bx - ax) / length * PIPE_D / 2)
            if p[1] < Y_UNDER - 0.13:
                break
            crown.append(p)
        add("pipe-head-plate", "z", [(axis[-1][0] - 0.1, Y_UNDER - 0.03), (axis[-5][0], Y_UNDER - 0.03)] + crown + [(crown[-1][0], Y_UNDER if layered else sof), (axis[-1][0] - 0.1, Y_UNDER if layered else sof)], PIPE_TOP[1] - 0.15, PIPE_TOP[1] + 0.15, "steel", role="detail")
    inner = dict(inside=True)
    if level <= 2:
        for id, y0 in (("stair-up", Y_GROUND), ("stair-down", Y_CELLAR)):
            if level <= 1:
                add(id, "z", stair_profile(y0), sz0, sz1, "concrete", **inner)
            else:
                depth = Y_UPPER - Y_SOFFIT - RISE
                add(id, "z", [(STAIR_FOOT, y0), (STAIR_HEAD, y0 + Y_UPPER - Y_GROUND), (STAIR_HEAD, y0 + Y_UPPER - Y_GROUND - RISE - depth), (STAIR_FOOT + depth * GOING / RISE, y0)], sz0, sz1, "concrete", **inner)
            if level <= 1:
                a, b = y0 + RISE + 0.9, y0 + Y_UPPER - Y_GROUND + 0.9
                add(id + "-handrail", "z", [(STAIR_FOOT, a), (STAIR_HEAD, b), (STAIR_HEAD, b + 0.05), (STAIR_FOOT, a + 0.05)], sz0, sz0 + 0.04, "steel", role="detail", **inner)
        for storey in STOREYS:
            y0, y1 = FLOOR[storey], CEILING[storey]
            for name in PARTITIONS[storey]:
                run, at, t, a, b, mat = WALLS[name]
                outline = [(a, y0)]
                doors = sorted((o for o in OPENINGS[storey] if o["wall"] == name), key=lambda o: o["lo"])
                for o in doors:
                    outline += [(o["lo"], y0), (o["lo"], y0 + o["height"]), (o["hi"], y0 + o["height"]), (o["hi"], y0)]
                plate("wall-" + name, run, at, at + t, outline + [(b, y0), (b, y1), (a, y1)], mat, **inner)
                for o in doors if level <= 1 else ():
                    m = 0.03 if fine else 0
                    if fine:
                        plate(o["id"] + "-frame", run, at - 0.01, at + t + 0.01, [(o["lo"], y0), (o["lo"] + m, y0), (o["lo"] + m, y0 + o["height"] - m), (o["hi"] - m, y0 + o["height"] - m), (o["hi"] - m, y0), (o["hi"], y0), (o["hi"], y0 + o["height"]), (o["lo"], y0 + o["height"])], "oak", **inner)
                    plate(o["id"], run, at + t / 2 - 0.02, at + t / 2 + 0.02, rect(o["lo"] + m, o["hi"] - m, y0, y0 + o["height"] - m), "oak", **inner)
        if level <= 1:
            pantry = next(o for o in OPENINGS["ground-floor"] if o["id"] == "door-pantry")
            plate("door-pantry", "x", IZ1 - 0.045, IZ1 - 0.005, rect(pantry["lo"] - 0.05, pantry["hi"] + 0.05, Y_GROUND, Y_GROUND + pantry["height"] + 0.05), "oak", **inner)
            box("stair-balustrade", WELL, (Y_UPPER, Y_UPPER + 1.0), (sz1, sz1 + 0.02), "safety-glass", ax="z", sheet=True, inside=True, role="glazing")
            for storey in STOREYS:
                for id, kind, room, (x0, x1, z0, z1) in FIXTURES[storey]:
                    low, high, mat, coarse = FURNITURE[kind]
                    if fine or coarse:
                        box(id, (x0, x1), (FLOOR[storey] + low, FLOOR[storey] + high), (z0, z1), mat, ax="y", inside=room != "loggia", furniture=True)
    return out
