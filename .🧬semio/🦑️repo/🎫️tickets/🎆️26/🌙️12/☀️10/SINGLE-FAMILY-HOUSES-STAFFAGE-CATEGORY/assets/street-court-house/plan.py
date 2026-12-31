"""🗺️ The plan of `street-court-house`: every hand-chosen number of the house, its rooms, openings, furniture and stair, defined once; the partitions are what the rooms leave over, and the layout block, the solids and the drawings all read these tables.

Plan frame: (x, z) of the world, x ahead (north, the street), z left (west); the storey levels are heights y.
"""
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "shell"))
import shell
from kernel import T, R, area

X_REAR, X_FRONT = -10.0, 10.0
ZH = 4.5
SHIFT = 4.0
X_TOP_REAR, X_TIP = X_REAR + SHIFT, X_FRONT + SHIFT
T_WALL, T_LINING = shell.WALL, 0.03
RELIEF, D_SKIN, D_EPS = 0.03, 0.03 + shell.OUTER, shell.WALL - shell.INNER
"""🥪 Depths in the exterior wall from its outermost plane inwards: the larch timbers stand in the first 30 mm, then the outer skin, the EPS core and the inner skin; an opening is lined with 30 mm of concrete between the skins."""
ZI = ZH - T_WALL
XI = X_FRONT - T_WALL
F0, F1, F2, RF = 0.15, 3.25, 6.35, 9.50
STOREY = F1 - F0
PARAPET = 9.80
CLEAR = 2.70
T_FLOOR = 0.40
CEILING = 8.95
Y_GROUND_SLAB, FOOT = F0 - T_FLOOR, -0.85
"""🧱 Underside of the ground slab and of the strip foundations below it."""
SOFFIT = 5.75
Y_BRIDGE = SOFFIT + shell.OUTER
"""🌉 Where the layers of the bridge walls begin in the cantilever: on the soffit skin, which runs from outer face to outer face and closes their EPS."""
FOOTINGS_X = ((X_REAR, X_REAR + 0.5), (-0.1, 0.3), (2.2, 2.6), (X_FRONT - 0.5, X_FRONT))
FOOTING_Z = ZH - 0.5
"""🦶 The strip foundations: along x under the two end walls and the two cross walls of the stair, and the inner edge of those under the side walls."""
TERRACE = 6.40
TERRACE_PARAPET = 6.55
RAIL = 1.05
X_GLASS = 11.88
X_LOGGIA = 12.0
X_FASCIA = X_TIP - T_WALL
DATUM = FOOT - 0.3
STRIP = 0.4
PLOT_X0, PLOT_X1, PLOT_ZH = -22.0, 18.0, 8.5
X_STREET = 14.0
X_KERB = 16.0
X_VERANDA = -13.0
APRON = 0.13
PATH_Z0, PATH_Z1 = -6.3, -4.5
ARM_X1 = -5.2
RISERS = 18
RISE = STOREY / RISERS
GOING = 0.28
LANE = 1.0
CORE_X0, CORE_X1 = 0.2, 2.3
SPINE_X0, SPINE_X1 = 1.2, 1.3
STAIR_Z0, STAIR_ZL = 0.76, 3.0
OUT_X0, OUT_XM0, OUT_XM1, OUT_X1 = -8.2, -7.2, -7.1, -6.1
OUT_Z_FOOT, OUT_Z_LAND = -0.5, -2.74
OUT_Z_HEAD = 0.5
COURT_X0, COURT_X1 = -1.0, 14.0
PIPE_D = 0.1143
PIPE_R = PIPE_D / 2
PIPE_Z = ZH - T_WALL / 2
RAIL_D = 0.0424
FENCE_H = 4.0
ARCH_RISE = RF + FENCE_H - PIPE_R - PARAPET
"""🌈 Every arch is the same half ellipse over the width of the roof, so that it springs plumb from both parapets."""
ARCH_XS = [round(COURT_X0 + 0.25 + i * (COURT_X1 - COURT_X0 - 0.5) / 6, 3) for i in range(7)]
PURLIN_D = 0.0603
STRAND_D = 0.008
GATE_Z = 0.6
SECTION_A_Z = 3.5
SECTION_B_X = 2.1
SECTION_C_X = 12.8
SLIDE_TRAVEL = 1.15
SCALES = (50, 100, 200, 500)
GF, FF, SF = "ground-floor", "first-floor", "second-floor"
LEVEL = {GF: F0, FF: F1, SF: F2}


def clear(storey):
    """📏 Clear height of a storey, metres: the top one lies under the deep roof of the court, whose lower skin stays whole and which hums above the beat of a game."""
    return CEILING - F2 if storey == SF else CLEAR


STOREY_TITLE = {GF: ("Ground floor", "Erdgeschoss"), FF: ("First floor", "1. Obergeschoss"), SF: ("Second floor", "2. Obergeschoss")}
FOOTPRINT = {GF: (-XI, XI), FF: (-XI, XI), SF: (X_TOP_REAR + T_WALL, X_GLASS)}
HEAD = {GF: 2.45, FF: 5.55}
SMALL, SUPPORT_CLEAR, CHORD = 0.6, 1.0, 0.45
"""🌉 Largest side of a window in the cantilever, closed length of the bridge walls on both sides of the support at the street front, and the least height of wall above and below their windows."""
DOOR_H = 2.10
PLAN_CUT = 1.2
ENTRY_DOOR = 1.1
SHAFTS = {"a": (0.2, 0.5), "b": (2.0, 2.3)}
SHAFT_Z = (-ZI, -3.7)
TIMBER_WIDTHS, TIMBER_GAPS = (0.12, 0.16, 0.22, 0.28), (0.30, 0.48, 0.72, 1.00)
TIMBER_MARGIN, TIMBER_EDGE, TIMBER_FOOT, TIMBER_SHORTEST, TIMBER_MOVE = 0.08, 0.16, 0.15, 0.50, 0.45
TIMBER_SEED = {"east": 35, "west": 83, "south": 282, "north": 377, "top-south": 282, "front": 377}
TIMBER_WITH = {"south": "top-south", "top-south": "south", "north": "front", "front": "north"}
"""🪵 The one facade of the house: widths of the larch timbers and of the concrete between them, the smooth concrete kept round every opening, at every corner and above the ground (0.30 m over the lawn, out of the splash water), the shortest timber worth casting, how far one may move off a jamb, the seed of every side, and the walls one above the other in the same front, whose timbers stand in one row."""
CUPBOARD_DOOR = (0.3, 1.1)


def rect(x0, x1, z0, z1):
    """⬜ A rectangle of the plan as a counter-clockwise ring."""
    return [(x0, z0), (x1, z0), (x1, z1), (x0, z1)]


def room(id, en, de, use, outline, at=None, ensuite=None, small=False, turn=False):
    """🚪 One room: its clear outline, its use and where its name stands."""
    xs, zs = [p[0] for p in outline], [p[1] for p in outline]
    return {"id": id, "en": en, "de": de, "use": use, "outline": outline, "area": round(abs(area(outline)), 2), "at": at or ((min(xs) + max(xs)) / 2, (min(zs) + max(zs)) / 2), "ensuite": ensuite, "small": small, "turn": turn}


CORE_E = rect(CORE_X0, CORE_X1, -ZI, -0.82)
STAIR = rect(CORE_X0, CORE_X1, STAIR_Z0, ZI)
ROOMS = {
    GF: [
        room("living", "Living room", "Wohnzimmer", "living", rect(-XI, 0.0, -0.7, ZI), (-3.6, 0.75)),
        room("dining", "Dining", "Essen", "dining", rect(-XI, -4.6, -ZI, -0.7), (-7.1, -3.72)),
        room("kitchen", "Kitchen", "Küche", "kitchen", rect(-4.6, 0.0, -ZI, -0.82), (-1.55, -2.75)),
        room("pantry", "Pantry", "Vorratsraum", "pantry", CORE_E, (1.0, -2.75), small=True),
        room("garage", "Garage", "Garage", "garage", rect(2.5, XI, -ZI, -0.82), (5.8, -1.38)),
        room("hall", "Hall", "Flur", "corridor", [(0.0, -0.7), (5.9, -0.7), (5.9, 1.38), (2.5, 1.38), (2.5, 0.76), (0.0, 0.76)], (3.6, -0.1)),
        room("technical", "Plant room", "Technikraum", "technical", rect(2.5, 4.4, 1.5, ZI), (3.45, 2.75), small=True),
        room("wc", "WC", "WC", "wc", rect(4.52, 5.9, 1.5, ZI), (5.35, 2.9), small=True),
        room("entrance", "Entrance hall", "Eingangshalle", "entrance", rect(6.02, XI, -0.7, ZI), (7.9, 1.6)),
        room("stair", "Stair", "Treppe", "corridor", STAIR, (1.25, 3.72), small=True),
    ],
    FF: [
        room("bedroom-1", "Bedroom 1", "Kinderzimmer 1", "bedroom", [(-XI, -ZI), (-4.22, -ZI), (-4.22, -0.82), (-5.52, -0.82), (-5.52, -0.06), (-XI, -0.06)], (-6.6, -2.0)),
        room("bedroom-2", "Bedroom 2", "Kinderzimmer 2", "bedroom", [(-XI, 0.06), (-5.52, 0.06), (-5.52, 0.88), (-4.22, 0.88), (-4.22, ZI), (-XI, ZI)], (-6.6, 2.6)),
        room("bath", "Bath", "Bad", "bathroom", rect(-4.1, 0.0, -ZI, -0.82), (-2.3, -2.35)),
        room("bedroom-3", "Bedroom 3", "Kinderzimmer 3", "bedroom", rect(-4.1, 0.0, 0.88, ZI), (-1.6, 1.4)),
        room("laundry", "Laundry", "Waschküche", "laundry", CORE_E, (1.0, -2.6), small=True),
        room("shower", "Shower room", "Duschbad", "bathroom", rect(2.5, 4.9, -ZI, -0.82), (3.9, -2.3), small=True),
        room("store", "Store room", "Abstellraum", "storage", rect(2.5, 4.3, 0.88, ZI), (3.4, 2.9), small=True),
        room("bedroom-4", "Bedroom 4", "Kinderzimmer 4", "bedroom", rect(4.42, XI, 0.88, ZI), (6.6, 2.4)),
        room("family", "Family room", "Familienzimmer", "hobby", [(5.02, -ZI), (XI, -ZI), (XI, 0.76), (6.32, 0.76), (6.32, -0.82), (5.02, -0.82)], (7.9, -0.6)),
        room("hall", "Hall", "Flur", "corridor", rect(-5.4, 6.2, -0.7, 0.76), (-2.6, 0.03)),
        room("stair", "Stair", "Treppe", "corridor", STAIR, (1.25, 3.72), small=True),
    ],
    SF: [
        room("terrace", "Roof terrace", "Dachterrasse", "terrace", rect(-XI, X_TOP_REAR, -ZI, ZI), (-8.0, 3.5)),
        room("study", "Study", "Arbeitszimmer", "study", rect(X_TOP_REAR + T_WALL, 0.0, -ZI, -0.82), (-3.0, -1.9)),
        room("guest", "Guest room", "Gästezimmer", "guest", rect(X_TOP_REAR + T_WALL, 0.0, 0.88, ZI), (-3.4, 2.6)),
        room("shower", "Shower room", "Duschbad", "bathroom", CORE_E, (0.85, -2.2), small=True),
        room("hall", "Hall", "Flur", "corridor", rect(X_TOP_REAR + T_WALL, 7.2, -0.7, 0.76), (-2.6, 0.03)),
        room("bath", "Main bath", "Elternbad", "bathroom", rect(2.5, 7.2, -ZI, -0.82), (4.9, -2.35), "main-bedroom"),
        room("stair", "Stair", "Treppe", "corridor", STAIR, (1.25, 3.72), small=True),
        room("store", "Store room", "Abstellraum", "storage", rect(2.5, 4.78, 0.88, ZI), (3.64, 2.9), small=True),
        room("dressing", "Dressing room", "Ankleide", "dressing", rect(4.9, 7.2, 0.88, ZI), (6.05, 2.75), "main-bedroom", small=True),
        room("main-bedroom", "Main bedroom", "Elternzimmer", "bedroom", rect(7.32, X_GLASS, -ZI, ZI), (9.4, 2.6)),
        room("loggia", "Loggia", "Loggia", "loggia", rect(X_LOGGIA, X_FASCIA, -ZI, ZI), (12.45, -1.0), turn=True),
    ],
}


def inner(storey, id, kind, a, b, p, q, hinge=None, into=None, height=DOOR_H, glazed=False):
    """🚪 One interior opening between the rooms `a` and `b` on the line from `p` to `q`."""
    return {"storey": storey, "id": id, "kind": kind, "between": (a, b), "line": (p, q), "height": height, "sill": 0.0, "hinge": hinge, "into": into, "glazed": glazed}


INNER = [
    inner(GF, "passage-hall-living", "passage", "hall", "living", (0.0, -0.7), (0.0, 0.76), height=CLEAR),
    inner(GF, "passage-dining-living", "passage", "dining", "living", (-XI, -0.7), (-4.6, -0.7), height=CLEAR),
    inner(GF, "passage-kitchen-dining", "passage", "kitchen", "dining", (-4.6, -ZI), (-4.6, -0.82), height=CLEAR),
    inner(GF, "passage-kitchen-living", "passage", "kitchen", "living", (-1.1, -0.76), (-0.1, -0.76)),
    inner(GF, "door-pantry", "door", "kitchen", "pantry", (0.1, -1.85), (0.1, -0.95), "end", "pantry"),
    inner(GF, "door-pantry-garage", "door", "pantry", "garage", (2.4, -1.85), (2.4, -0.95), "end", "garage"),
    inner(GF, "door-garage", "door", "garage", "entrance", (8.3, -0.76), (9.2, -0.76), "end", "garage"),
    inner(GF, "door-technical", "door", "hall", "technical", (3.0, 1.44), (3.9, 1.44), "start", "technical"),
    inner(GF, "door-wc", "door", "entrance", "wc", (5.96, 1.6), (5.96, 2.4), "end", "wc"),
    inner(GF, "door-hall", "door", "hall", "entrance", (5.96, -0.4), (5.96, 0.5), "start", "entrance", glazed=True),
    inner(FF, "passage-hall-stair", "passage", "hall", "stair", (CORE_X0, STAIR_Z0), (CORE_X1, STAIR_Z0), height=CLEAR),
    inner(FF, "door-bedroom-1", "door", "hall", "bedroom-1", (-5.3, -0.76), (-4.4, -0.76), "end", "bedroom-1"),
    inner(FF, "door-bedroom-2", "door", "hall", "bedroom-2", (-5.3, 0.82), (-4.4, 0.82), "end", "bedroom-2"),
    inner(FF, "door-bath", "door", "hall", "bath", (-2.4, -0.76), (-1.5, -0.76), "end", "bath"),
    inner(FF, "door-bedroom-3", "door", "hall", "bedroom-3", (-3.7, 0.82), (-2.8, 0.82), "start", "bedroom-3"),
    inner(FF, "door-laundry", "door", "hall", "laundry", (0.8, -0.76), (1.7, -0.76), "start", "laundry"),
    inner(FF, "door-shower", "door", "hall", "shower", (3.9, -0.76), (4.7, -0.76), "end", "shower"),
    inner(FF, "door-store", "door", "hall", "store", (2.7, 0.82), (3.6, 0.82), "start", "store"),
    inner(FF, "door-bedroom-4", "door", "hall", "bedroom-4", (5.2, 0.82), (6.1, 0.82), "start", "bedroom-4"),
    inner(FF, "door-family", "door", "hall", "family", (6.26, -0.42), (6.26, 0.48), "start", "family"),
    inner(SF, "passage-hall-stair", "passage", "hall", "stair", (CORE_X0, STAIR_Z0), (SPINE_X0, STAIR_Z0), height=clear(SF)),
    inner(SF, "door-study", "door", "hall", "study", (-1.5, -0.76), (-0.6, -0.76), "end", "study"),
    inner(SF, "door-guest", "door", "hall", "guest", (-3.7, 0.82), (-2.8, 0.82), "start", "guest"),
    inner(SF, "door-shower", "door", "hall", "shower", (0.8, -0.76), (1.6, -0.76), "end", "shower"),
    inner(SF, "door-store", "door", "hall", "store", (3.2, 0.82), (4.1, 0.82), "start", "store"),
    inner(SF, "door-main-bedroom", "door", "hall", "main-bedroom", (7.26, -0.6), (7.26, 0.3), "start", "main-bedroom"),
    inner(SF, "door-bath", "door", "main-bedroom", "bath", (7.26, -2.0), (7.26, -1.1), "start", "bath"),
    inner(SF, "door-dressing", "door", "main-bedroom", "dressing", (7.26, 1.1), (7.26, 2.0), "end", "dressing"),
]


def outer(storey, wall, id, kind, a, b, y0, y1, room, other="outside", hinge=None, into=None):
    """🪟 One opening of a facade: `a` to `b` along the wall, `y0` to `y1` in height."""
    return {"storey": storey, "wall": wall, "id": id, "kind": kind, "a": a, "b": b, "y0": y0, "y1": y1, "room": room, "other": other, "hinge": hinge, "into": into}


BRIDGE_WINDOWS = {
    "east": [("study", -2.3, 2.0, 1.35, 0.9), ("shower", 1.25, 0.8, 0.9, 1.35), ("bath", 4.3, 1.7, 1.15, 1.1), ("main-bedroom", 8.55, 0.6, 0.6, 0.9), ("loggia", 12.7, 0.6, 0.6, 0.75)],
    "west": [("guest", -2.3, 2.0, 1.35, 0.9), ("stair", 1.25, 0.8, 1.8, -0.65), ("dressing", 5.4, 0.8, 0.9, 1.35), ("main-bedroom", 7.9, 0.6, 0.6, 1.1), ("loggia", 12.7, 0.6, 0.6, 0.75)],
}
"""🔲 The windows of the two bridge walls, each chosen for its room: room, centre along x, width, height and sill over the floor. East: over the desk of the study, high over the shower tray, the length of the tub in the main bath above the eyes of the neighbours, morning sun across the bed, and the view down the street from the loggia chair. West: garden light for the guest room, the half landing of the upper flight (its sill 0.9 m over the landing), the seat between the wardrobes, the mirror of the vanity, and evening sun on the loggia chair. Between bedroom and loggia the walls stay closed over the support, where the beam carries its greatest moment and shear."""


def bridge_windows():
    """🌉 The windows of the bridge walls as openings, refused where they weaken the beam: posts at least as wide as the larger side of the wider neighbour, closed on both sides of the support, small in the cantilever, full chords above and below (the stair window stands over the closed wall of the storey below and keeps its chord above)."""
    out = []
    for side, windows in BRIDGE_WINDOWS.items():
        for (_, a, w, *_), (_, b, v, *_) in zip(windows, windows[1:]):
            assert b - v / 2 - a - w / 2 >= max(w, v) - 1e-9, f"post between {a} and {b} in the {side} wall"
        for room_id, c, w, h, sill in windows:
            assert abs(c - X_FRONT) - w / 2 >= SUPPORT_CLEAR and (c < X_FRONT or max(w, h) <= SMALL), f"window at {c} in the {side} wall"
            assert F2 + sill + h + CHORD <= F2 + CLEAR + 1e-9 and (room_id == "stair" or sill >= CHORD), f"chord at {c} in the {side} wall"
            out.append(outer(SF, side, f"bridge-window-{side}-{room_id}", "win", R(c - w / 2), R(c + w / 2), R(F2 + sill), R(F2 + sill + h), room_id))
    return out


FACADE = [
    outer(GF, "south", "sliding-dining-south", "slide", -3.7, -0.7, F0, HEAD[GF], "dining"),
    outer(GF, "south", "sliding-living", "slide", 0.7, 3.7, F0, HEAD[GF], "living"),
    outer(GF, "east", "sliding-dining", "slide", -8.3, -5.9, F0, HEAD[GF], "dining"),
    outer(GF, "east", "window-kitchen", "win", -3.5, -1.1, F0 + 1.1, HEAD[GF], "kitchen"),
    outer(GF, "east", "window-garage", "win", 6.45, 8.85, F0 + 1.4, HEAD[GF], "garage"),
    outer(GF, "west", "window-living-1", "win", -8.3, -5.9, F0, HEAD[GF], "living"),
    outer(GF, "west", "window-living-2", "win", -3.5, -1.1, F0, HEAD[GF], "living"),
    outer(GF, "west", "window-stair", "win", 0.85, 1.65, 2.60, 4.40, "stair"),
    outer(GF, "west", "window-wc", "win", 5.0, 5.8, F0 + 1.4, HEAD[GF], "wc"),
    outer(GF, "west", "window-entrance", "win", 6.7, 9.1, F0 + 0.9, HEAD[GF], "entrance"),
    outer(GF, "north", "door-garage-gate", "garage", -3.9, -1.3, F0, HEAD[GF], "garage"),
    outer(GF, "north", "door-entrance", "entry", 1.3, 3.9, F0, HEAD[GF], "entrance", hinge="end", into="entrance"),
    outer(FF, "south", "window-bedroom-1-south", "win", -3.7, -0.7, F1 + 0.9, HEAD[FF], "bedroom-1"),
    outer(FF, "south", "window-bedroom-2-south", "win", 0.7, 3.7, F1 + 0.9, HEAD[FF], "bedroom-2"),
    outer(FF, "east", "window-bedroom-1", "win", -8.3, -5.9, F1 + 0.9, HEAD[FF], "bedroom-1"),
    outer(FF, "east", "window-bath", "win", -3.5, -1.1, F1 + 1.4, HEAD[FF], "bath"),
    outer(FF, "east", "window-laundry", "win", 0.85, 1.65, F1 + 1.4, HEAD[FF], "laundry"),
    outer(FF, "east", "window-shower", "win", 3.9, 4.7, F1 + 1.4, HEAD[FF], "shower"),
    outer(FF, "east", "window-family-east", "win", 6.45, 8.85, F1 + 0.9, HEAD[FF], "family"),
    outer(FF, "west", "window-bedroom-2", "win", -8.3, -5.9, F1 + 0.9, HEAD[FF], "bedroom-2"),
    outer(FF, "west", "window-bedroom-3", "win", -3.5, -1.1, F1 + 0.9, HEAD[FF], "bedroom-3"),
    outer(FF, "west", "window-bedroom-4-1", "win", 5.0, 5.8, F1 + 1.4, HEAD[FF], "bedroom-4"),
    outer(FF, "west", "window-bedroom-4-2", "win", 6.7, 9.1, F1 + 0.9, HEAD[FF], "bedroom-4"),
    outer(FF, "north", "window-family-north", "win", -3.9, -1.3, F1 + 0.9, HEAD[FF], "family"),
    outer(FF, "north", "window-bedroom-4-north", "win", 1.3, 3.9, F1 + 0.9, HEAD[FF], "bedroom-4"),
    outer(SF, "top-south", "door-terrace", "french", -0.45, 0.45, TERRACE, F2 + DOOR_H, "hall", "terrace", "start", "hall"),
    outer(SF, "top-south", "door-guest-terrace", "french", 1.75, 2.65, TERRACE, F2 + DOOR_H, "guest", "terrace", "end", "guest"),
    outer(SF, "front", "glass-front-1", "win", -ZI, -2.05, F2, CEILING, "main-bedroom", "loggia"),
    outer(SF, "front", "sliding-loggia", "slide", -2.05, 0.0, F2, CEILING, "main-bedroom", "loggia"),
    outer(SF, "front", "glass-front-3", "win", 0.0, 2.05, F2, CEILING, "main-bedroom", "loggia"),
    outer(SF, "front", "glass-front-4", "win", 2.05, ZI, F2, CEILING, "main-bedroom", "loggia"),
] + bridge_windows()
"""🪟 Every opening of the facades; the bridge walls belong to the side walls, which run from the foundation to the parapet in one piece."""
WALL_AT = {"east": ("x", -ZH + T_WALL / 2), "west": ("x", ZH - T_WALL / 2), "south": ("z", X_REAR + T_WALL / 2), "north": ("z", X_FRONT - T_WALL / 2), "top-south": ("z", X_TOP_REAR + T_WALL / 2), "front": ("z", (X_GLASS + X_LOGGIA) / 2)}
HEIGHT = {"bed": 0.5, "wardrobe": 2.2, "desk": 0.74, "sofa": 0.42, "armchair": 0.42, "table": 0.75, "chair": 0.45, "kitchen-run": 0.9, "island": 0.9, "toilet": 0.42, "basin": 0.85, "bath": 0.58, "shower": 0.06, "washer": 0.85, "heat-pump": 1.8, "tank": 1.8, "shelf": 2.0, "car": 1.45, "bench": 0.45, "other": 0.9, "shaft": CLEAR}
FIXED = {"wardrobe", "kitchen-run", "island", "toilet", "basin", "bath", "shower", "washer", "heat-pump", "tank", "shelf", "shaft"}
MATERIAL = {"toilet": "ceramic", "basin": "ceramic", "bath": "ceramic", "shower": "ceramic", "washer": "casing", "heat-pump": "casing", "tank": "casing", "shaft": "plasterboard"}


def fx(storey, room, id, kind, x0, x1, z0, z1, h=None, solid=True):
    """🛋️ One piece of furniture or fitting: its box on the floor of its room and its height."""
    return {"storey": storey, "room": room, "id": id, "kind": kind, "box": (x0, x1, z0, z1), "h": h or HEIGHT[kind], "solid": solid}


def shafts(storey, room):
    """🚿 The two service shafts of the east wet rooms, stacked in the same place on every storey."""
    return [fx(storey, room, f"shaft-{n}", "shaft", x0, x1, *SHAFT_Z, h=clear(storey)) for n, (x0, x1) in SHAFTS.items()]


def chairs(storey, room, stem, x0, x1, z0, z1, per_side, ends=True):
    """🪑 The chairs around a table whose long sides run along x."""
    out = []
    for n in range(per_side):
        c = x0 + (x1 - x0) * (n + 0.5) / per_side
        out.append(fx(storey, room, f"{stem}-chair-east-{n + 1}", "chair", c - 0.225, c + 0.225, z0 - 0.35, z0 + 0.1))
        out.append(fx(storey, room, f"{stem}-chair-west-{n + 1}", "chair", c - 0.225, c + 0.225, z1 - 0.1, z1 + 0.35))
    if ends:
        zc = (z0 + z1) / 2
        out.append(fx(storey, room, f"{stem}-chair-south", "chair", x0 - 0.35, x0 + 0.1, zc - 0.225, zc + 0.225))
        out.append(fx(storey, room, f"{stem}-chair-north", "chair", x1 - 0.1, x1 + 0.35, zc - 0.225, zc + 0.225))
    return out


FIXTURES = [
    fx(GF, "living", "sofa", "sofa", -8.6, -5.8, -0.5, 0.45),
    fx(GF, "living", "armchair-1", "armchair", -8.3, -7.5, 2.5, 3.3),
    fx(GF, "living", "armchair-2", "armchair", -6.9, -6.1, 2.5, 3.3),
    fx(GF, "living", "coffee-table", "other", -7.8, -6.6, 1.1, 1.8, 0.4),
    fx(GF, "living", "sideboard", "shelf", -4.3, -2.1, -0.7, -0.25, 0.75),
    fx(GF, "living", "bookshelf", "shelf", -0.4, 0.0, 1.3, 4.0),
    fx(GF, "living", "armchair-reading", "armchair", -2.2, -1.4, 3.0, 3.8),
    fx(GF, "dining", "dining-table", "table", -8.3, -5.9, -2.9, -1.9),
    *chairs(GF, "dining", "dining", -8.3, -5.9, -2.9, -1.9, 3),
    fx(GF, "kitchen", "kitchen-run", "kitchen-run", -4.6, -0.6, -ZI, -3.5),
    fx(GF, "kitchen", "kitchen-tall", "kitchen-run", -0.6, 0.0, -ZI, -2.1, 2.1),
    fx(GF, "kitchen", "kitchen-bar", "island", -3.6, -2.7, -2.48, -0.82),
    fx(GF, "kitchen", "bar-stool-1", "chair", -4.0, -3.55, -2.2, -1.75, 0.65),
    fx(GF, "kitchen", "bar-stool-2", "chair", -4.0, -3.55, -1.5, -1.05, 0.65),
    *shafts(GF, "pantry"),
    fx(GF, "pantry", "pantry-shelf-north", "shelf", 1.85, 2.3, -3.6, -2.1),
    fx(GF, "pantry", "pantry-shelf-east", "shelf", 0.55, 1.95, -ZI, -3.65),
    fx(GF, "garage", "car", "car", 4.4, 9.0, -3.75, -1.95, solid=False),
    fx(GF, "garage", "garage-shelf", "shelf", 2.5, 2.95, -4.0, -2.1),
    fx(GF, "technical", "heat-pump-indoor", "heat-pump", 2.6, 3.2, 3.4, 4.0),
    fx(GF, "technical", "buffer-tank", "tank", 3.6, 4.3, 3.3, 4.0),
    fx(GF, "wc", "wc-toilet", "toilet", 4.52, 5.12, 3.3, 3.7),
    fx(GF, "wc", "wc-basin", "basin", 4.52, 4.87, 1.8, 2.35),
    fx(GF, "entrance", "coat-wardrobe", "wardrobe", 6.02, 6.62, 2.75, ZI),
    fx(GF, "entrance", "entrance-bench", "bench", 7.2, 8.6, 3.65, ZI),
    fx(FF, "bedroom-1", "bed-1", "bed", -9.5, -7.5, -4.0, -3.1),
    fx(FF, "bedroom-1", "wardrobe-1", "wardrobe", -9.5, -7.5, -0.66, -0.06),
    fx(FF, "bedroom-1", "shelf-1", "shelf", -7.0, -5.6, -0.46, -0.06, 1.2),
    fx(FF, "bedroom-1", "desk-1", "desk", -5.42, -4.32, -ZI, -3.5),
    fx(FF, "bedroom-1", "desk-chair-1", "chair", -5.1, -4.65, -3.55, -3.1),
    fx(FF, "bedroom-2", "bed-2", "bed", -9.5, -7.5, 3.1, 4.0),
    fx(FF, "bedroom-2", "wardrobe-2", "wardrobe", -9.5, -7.5, 0.06, 0.66),
    fx(FF, "bedroom-2", "shelf-2", "shelf", -7.0, -5.6, 0.06, 0.46, 1.2),
    fx(FF, "bedroom-2", "desk-2", "desk", -5.42, -4.32, 3.5, ZI),
    fx(FF, "bedroom-2", "desk-chair-2", "chair", -5.1, -4.65, 3.1, 3.55),
    fx(FF, "bath", "bath-tub", "bath", -3.4, -1.6, -ZI, -3.3),
    fx(FF, "bath", "bath-shower", "shower", -1.0, 0.0, -ZI, -3.1),
    fx(FF, "bath", "bath-toilet", "toilet", -0.6, 0.0, -2.6, -2.2),
    fx(FF, "bath", "bath-basin", "basin", -4.1, -3.6, -2.9, -1.5),
    fx(FF, "bedroom-3", "bed-3", "bed", -2.0, 0.0, 2.0, 3.4),
    fx(FF, "bedroom-3", "wardrobe-3", "wardrobe", -4.1, -3.5, 2.0, 4.0),
    fx(FF, "bedroom-3", "desk-3", "desk", -3.3, -2.2, 3.5, ZI),
    fx(FF, "bedroom-3", "desk-chair-3", "chair", -3.0, -2.55, 3.1, 3.55),
    *shafts(FF, "laundry"),
    fx(FF, "laundry", "washer", "washer", 0.55, 1.15, -ZI, -3.5),
    fx(FF, "laundry", "dryer", "washer", 1.2, 1.8, -ZI, -3.5),
    fx(FF, "laundry", "laundry-sink", "other", 1.85, 2.3, -3.6, -2.9),
    fx(FF, "laundry", "laundry-shelf", "shelf", 1.85, 2.3, -2.8, -1.6),
    fx(FF, "shower", "shower-tray", "shower", 3.7, 4.9, -ZI, -3.1),
    fx(FF, "shower", "shower-toilet", "toilet", 2.5, 3.1, -3.75, -3.35),
    fx(FF, "shower", "shower-basin", "basin", 2.5, 2.95, -2.5, -1.8),
    fx(FF, "store", "store-shelf-south", "shelf", 2.5, 2.95, 2.0, 4.0),
    fx(FF, "store", "store-shelf-north", "shelf", 3.85, 4.3, 2.0, 4.0),
    fx(FF, "bedroom-4", "bed-4", "bed", 7.5, 9.5, 3.2, ZI),
    fx(FF, "bedroom-4", "wardrobe-4", "wardrobe", 6.6, 8.6, 0.88, 1.48),
    fx(FF, "bedroom-4", "desk-4", "desk", 4.85, 5.95, 3.5, ZI),
    fx(FF, "bedroom-4", "desk-chair-4", "chair", 5.175, 5.625, 3.1, 3.55),
    fx(FF, "bedroom-4", "shelf-4", "shelf", 4.42, 4.82, 1.9, 3.3, 1.2),
    fx(FF, "family", "family-sofa", "sofa", 5.02, 5.97, -3.8, -1.4),
    fx(FF, "family", "family-armchair", "armchair", 6.4, 7.2, -ZI, -3.3),
    fx(FF, "family", "family-low-table", "other", 6.4, 7.2, -3.0, -2.2, 0.4),
    fx(FF, "family", "play-table", "table", 7.6, 9.0, -2.7, -1.7),
    *chairs(FF, "family", "play", 7.6, 9.0, -2.7, -1.7, 2, False),
    fx(FF, "family", "family-shelf", "shelf", 9.15, XI, -0.7, 0.7),
    fx(SF, "terrace", "court-stair", "other", OUT_X0, OUT_X1, -ZI, OUT_Z_FOOT, solid=False),
    fx(SF, "terrace", "terrace-table", "table", -8.7, -7.1, 1.7, 2.6),
    *chairs(SF, "terrace", "terrace", -8.7, -7.1, 1.7, 2.6, 2, False),
    fx(SF, "study", "study-desk", "desk", -3.2, -1.4, -ZI, -3.3),
    fx(SF, "study", "study-chair", "chair", -2.55, -2.05, -3.35, -2.85),
    fx(SF, "study", "study-shelf", "shelf", -0.4, 0.0, -4.0, -2.0),
    fx(SF, "study", "study-daybed", "sofa", X_TOP_REAR + T_WALL, -4.65, -3.6, -1.5),
    fx(SF, "guest", "guest-bed", "bed", -2.0, 0.0, 1.9, 3.5),
    fx(SF, "guest", "guest-wardrobe", "wardrobe", -5.5, -3.9, 0.88, 1.48),
    fx(SF, "guest", "guest-armchair", "armchair", -4.4, -3.6, 3.3, ZI),
    *shafts(SF, "shower"),
    fx(SF, "shower", "shower-tray", "shower", 0.5, 2.0, -ZI, -3.2),
    fx(SF, "shower", "shower-toilet", "toilet", 1.7, 2.3, -2.9, -2.5),
    fx(SF, "shower", "shower-basin", "basin", 0.2, 0.65, -2.6, -1.9),
    fx(SF, "hall", "linen-cupboard", "shelf", 5.0, 6.6, 0.31, 0.76),
    fx(SF, "bath", "main-bath-tub", "bath", 3.45, 5.15, -ZI, -3.3),
    fx(SF, "bath", "main-bath-shower", "shower", 2.5, 3.4, -ZI, -2.9),
    fx(SF, "bath", "main-bath-toilet", "toilet", 2.5, 3.1, -2.6, -2.2),
    fx(SF, "bath", "main-bath-bench", "bench", 5.7, 6.9, -ZI, -3.65),
    fx(SF, "bath", "main-bath-basin", "basin", 4.0, 5.4, -1.32, -0.82),
    fx(SF, "store", "linen-shelf-south", "shelf", 2.5, 2.95, 2.0, 4.0),
    fx(SF, "store", "linen-shelf-north", "shelf", 4.33, 4.78, 2.0, 4.0),
    fx(SF, "dressing", "wardrobe-hall-side", "wardrobe", 4.9, 6.2, 0.88, 1.48),
    fx(SF, "dressing", "wardrobe-south", "wardrobe", 4.9, 5.5, 1.48, 2.9),
    fx(SF, "dressing", "wardrobe-north", "wardrobe", 6.6, 7.2, 2.2, ZI),
    fx(SF, "dressing", "dressing-bench", "bench", 4.9, 5.9, 3.65, ZI),
    fx(SF, "main-bedroom", "headboard", "other", 8.42, 8.6, -1.5, 1.5, 1.2),
    fx(SF, "main-bedroom", "main-bed", "bed", 8.6, 10.6, -0.9, 0.9),
    fx(SF, "main-bedroom", "vanity", "desk", 7.32, 7.92, 2.4, 3.9),
    fx(SF, "main-bedroom", "vanity-chair", "chair", 7.85, 8.3, 2.9, 3.35),
    fx(SF, "main-bedroom", "bedroom-armchair-1", "armchair", 10.5, 11.3, 2.7, 3.5),
    fx(SF, "main-bedroom", "bedroom-armchair-2", "armchair", 10.5, 11.3, -3.5, -2.7),
    fx(SF, "loggia", "loggia-chair-1", "armchair", 12.3, 13.1, 2.4, 3.2),
    fx(SF, "loggia", "loggia-chair-2", "armchair", 12.3, 13.1, -3.2, -2.4),
]
STAIRS = [("stair-ground", GF, FF), ("stair-first", FF, SF)]


def of(table, storey):
    """🗂️ The entries of a table that belong to a storey."""
    return [e for e in table if e["storey"] == storey]


def partitions(storey):
    """🧱 The interior walls of a storey: what the footprint keeps after the rooms and the stair, as rectangles (x0, x1, z0, z1, along) with `along` the axis the wall runs along."""
    x0, x1 = FOOTPRINT[storey]
    rooms = [r["outline"] for r in ROOMS[storey] if r["use"] not in ("terrace", "loggia")] + [STAIR]
    xs = sorted({R(p[0]) for r in rooms for p in r} | {x0, x1})
    zs = sorted({R(p[1]) for r in rooms for p in r} | {-ZI, ZI})

    def inside(ring, x, z):
        hit = False
        for n in range(len(ring)):
            (ax, az), (bx, bz) = ring[n], ring[(n + 1) % len(ring)]
            if (az > z) != (bz > z) and x < ax + (z - az) * (bx - ax) / (bz - az):
                hit = not hit
        return hit

    solid = {(i, j) for i in range(len(xs) - 1) for j in range(len(zs) - 1) if x0 <= xs[i] and xs[i + 1] <= x1 and not any(inside(r, (xs[i] + xs[i + 1]) / 2, (zs[j] + zs[j + 1]) / 2) for r in rooms)}

    def run(i, j, di, dj):
        n = 0.0
        while (i, j) in solid:
            n += (xs[i + 1] - xs[i]) if di else (zs[j + 1] - zs[j])
            i, j = i + di, j + dj
        return n

    def runs_along_x(c):
        dx, dz = xs[c[0] + 1] - xs[c[0]], zs[c[1] + 1] - zs[c[1]]
        lx, lz = run(*c, 1, 0) + run(*c, -1, 0) - dx, run(*c, 0, 1) + run(*c, 0, -1) - dz
        return dz > dx + 1e-9 if min(lx, lz) > 0.5 and abs(dx - dz) > 1e-9 else lx >= lz

    along_x = {c for c in solid if runs_along_x(c)}
    out = []
    for cells, a, b, flip in ((along_x, xs, zs, False), (solid - along_x, zs, xs, True)):
        cells = {(c[1], c[0]) for c in cells} if flip else set(cells)
        strips = []
        for j in sorted({c[1] for c in cells}):
            row = sorted(c[0] for c in cells if c[1] == j)
            start = prev = row[0]
            for i in row[1:] + [None]:
                if i is None or i != prev + 1:
                    strips.append([a[start], a[prev + 1], b[j], b[j + 1]])
                    start = i
                prev = i
        strips.sort(key=lambda s: (s[0], s[1], s[2]))
        merged = []
        for s in strips:
            if merged and merged[-1][0] == s[0] and merged[-1][1] == s[1] and abs(merged[-1][3] - s[2]) < 1e-9:
                merged[-1][3] = s[3]
            else:
                merged.append(s)
        out += [(s[2], s[3], s[0], s[1], "z") if flip else (s[0], s[1], s[2], s[3], "x") for s in merged]
    return sorted(out)


def facade_line(o):
    """📏 The line of a facade opening in the plan."""
    axis, at = WALL_AT[o["wall"]]
    return ((o["a"], at), (o["b"], at)) if axis == "x" else ((at, o["a"]), (at, o["b"]))


def door_line(o):
    """🚪 The line of the door leaf of the glazed entrance element."""
    return facade_line({**o, "b": o["a"] + ENTRY_DOOR})


def layout(storey):
    """🧾 The layout block of a storey."""
    pt = lambda p: [R(p[0]), R(p[1])]
    rooms = []
    for r in ROOMS[storey]:
        d = {"id": r["id"], "title": T(r["en"], r["de"]), "use": r["use"], "outline": [pt(p) for p in r["outline"]], "areaM2": r["area"]}
        if r["ensuite"]:
            d["ensuiteOf"] = r["ensuite"]
        rooms.append(d)
    openings = []
    cupboard = [inner(GF, "door-stair-cupboard", "door", "hall", "stair", (CUPBOARD_DOOR[0], STAIR_Z0), (CUPBOARD_DOOR[1], STAIR_Z0), "start", "hall", height=2.0)] if storey == GF else []
    for o in of(INNER, storey) + cupboard:
        d = {"id": o["id"], "kind": o["kind"], "between": list(o["between"]), "line": [pt(o["line"][0]), pt(o["line"][1])], "headM": o["height"], "sillM": 0}
        if o["kind"] == "door":
            d["swing"] = {"hinge": o["hinge"], "into": o["into"]}
        openings.append(d)
    floor = LEVEL[storey]
    crossing = [o for o in FACADE if o["room"] == "stair" and min(o["y1"], floor + clear(storey)) - max(o["y0"], floor) >= 0.2]
    for o in [o for o in of(FACADE, storey) if o["room"] != "stair"] + crossing:
        kind = {"win": "window", "slide": "sliding", "garage": "sliding", "door": "door", "french": "door", "entry": "door"}[o["kind"]]
        p, q = door_line(o) if o["kind"] == "entry" else facade_line(o)
        d = {"id": o["id"] if storey == o["storey"] else o["id"] + "-2", "kind": kind, "between": [o["room"], o["other"]], "line": [pt(p), pt(q)], "headM": R(min(clear(storey), o["y1"] - floor)), "sillM": R(max(0.0, o["y0"] - floor)) if kind == "window" else 0}
        if kind == "door":
            d["swing"] = {"hinge": o["hinge"], "into": o["into"]}
        openings.append(d)
        if o["kind"] == "entry":
            p, q = facade_line({**o, "a": o["a"] + ENTRY_DOOR + 0.1})
            openings.append({"id": o["id"] + "-sidelight", "kind": "window", "between": [o["room"], o["other"]], "line": [pt(p), pt(q)], "headM": R(o["y1"] - floor), "sillM": 0})
    fixtures = [{"id": f["id"], "kind": "other" if f["kind"] == "shaft" else f["kind"], "room": f["room"], "outline": [pt(p) for p in rect(*f["box"])]} for f in of(FIXTURES, storey)]
    return {"rooms": rooms, "openings": openings, "fixtures": fixtures}


def stairs():
    """🪜 The stairs of the building block."""
    ring = [[R(x), R(z)] for x, z in STAIR]
    return [{"id": id, "from": {"storey": a, "room": "hall"}, "to": {"storey": b, "room": "hall"}, "outline": ring, "widthM": LANE, "risers": RISERS, "riseM": round(RISE, 4), "goingM": GOING, "well": ring} for id, a, b in STAIRS]


def net_area():
    """🧮 The net floor area of the house without garage, loggia and terrace."""
    return round(sum(r["area"] for s in ROOMS for r in ROOMS[s] if r["use"] not in ("garage", "loggia", "terrace")), 1)


def daylight():
    """☀️ The net glass of every room with outer openings and its share of the floor, refused under a tenth in the rooms one lives in; no piece of furniture that is not glass-high may rise over the sill of a window behind it."""
    shares = {}
    for storey, f in LEVEL.items():
        for r in ROOMS[storey]:
            panes = [o for o in of(FACADE, storey) if o["room"] == r["id"] and o["kind"] in ("win", "slide", "french", "entry")]
            glass = sum((o["b"] - o["a"] - 0.12 - (ENTRY_DOOR if o["kind"] == "entry" else 0)) * (o["y1"] - o["y0"] - 0.14) for o in panes)
            shares[storey, r["id"]] = round(glass / r["area"], 3)
            assert r["use"] not in ("living", "dining", "kitchen", "bedroom", "study", "guest", "hobby") or glass >= r["area"] / 10, f"daylight of {r['id']}"
        for g in of(FIXTURES, storey):
            x0, x1, z0, z1 = g["box"]
            at_wall = {"east": z0 < -ZI + 0.3, "west": z1 > ZI - 0.3, "south": x0 < -XI + 0.3, "north": x1 > XI - 0.3}
            for o in of(FACADE, storey):
                a, b = (x0, x1) if o["wall"] in ("east", "west") else (z0, z1)
                assert not (at_wall.get(o["wall"]) and g["solid"] and o["room"] == g["room"] and o["kind"] == "win" and min(b, o["b"]) - max(a, o["a"]) > 0.02 and f + g["h"] > o["y0"] + 0.01) or o["room"] == "stair", f"{g['id']} before {o['id']}"
    return shares
