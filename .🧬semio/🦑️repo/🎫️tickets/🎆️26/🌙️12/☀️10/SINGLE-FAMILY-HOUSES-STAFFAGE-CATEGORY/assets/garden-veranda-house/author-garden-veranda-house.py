#!/usr/bin/env python3
"""🏡 Author script of the staffage house `garden-veranda-house`: states every hand-chosen number of the house as a named parameter, holds the plan (rooms, partitions, openings, furniture) once and derives walls, solids, drawings, labels and the layout block from it; writes the asset document `🔣️.json` next to itself.

Run: python3 author-garden-veranda-house.py
"""
import json, math, os

HERE = os.path.dirname(os.path.abspath(__file__))

# ───────────────────────── parameters (metres, house-local: lx along the bar towards east, lz towards north, y up) ─────────────────────────
PLOT_X = (-17.0, 17.0)          # world x of the plot (34 m)
PLOT_Z = (-16.0, 16.0)          # world z of the plot (32 m)
HX, HZ = -9.5, 2.4              # world position of the house-local origin (lx = 0, lz = 0)
FOUND = -0.8                    # underside of every foundation (frost depth)
DATUM = FOUND - 0.5             # bottom of the slim site plate
TOPSOIL = 0.15                  # lawn, gravel and paving layer
BAR_L, BAR_W = 19.0, 6.5        # day bar along lx, lz 0..6.5
WING_L, WING_W = 12.4, 6.5      # night wing lx 0..6.5, lz -12.4..0
CANT = 5.0                      # cantilever of the bar
CX = BAR_L - CANT               # lx where the cantilever starts (14.0)
PLINTH_IN = 0.5                 # plinth set back behind the facade
SLAB_BOT, SLAB_TOP = 0.55, 0.80 # reinforced-concrete floor slab
FFL = 1.00                      # finished floor level (drawings: ±0.00)
CEIL = 3.70                     # underside of the roof slab (clear height 2.70)
ROOF_RC = 3.95                  # top of the roof slab
ROOF_INS = 4.11                 # top of the roof insulation
ROOF_TOP = 4.15                 # top of the roof finish
PARAPET = 4.65                  # top of the parapet of the gravel roof
UPSTAND = 4.30                  # top of the low upstand under the pipe railing of the roof terrace
GUARD = 5.30                    # top of the raised north parapet of the roof terrace (1.15 m)
SOFFIT = 0.04                   # rendered board under the floating floor
LINING = 0.02                   # render return in the reveals
COPING = 0.02                   # sheet coping on every parapet, 20 mm proud of both faces
T_RENDER, T_INS, T_RC = 0.04, 0.16, 0.20
T_WALL = T_RENDER + T_INS + T_RC
T_PART = 0.12                   # partitions
HEAD = 3.40                     # head of every opening of the facades (2.40 above the floor)
DOOR_H = 2.10                   # interior doors
TW = 10.3                       # lx of the west edge of the roof terrace
GATE = (10.82, 11.86)           # doorway in the raised north parapet at the head of the roof stair (1.00 m clear between its rendered jambs)
LOGGIA = 1.5                    # the glass front of the cantilever stands this far behind its east face
GLASS_X = BAR_L - LOGGIA        # lx of the glass front (17.5)
RAIL_H = 1.10                   # glass-plate railing of the loggia above the finished floor
TINY = [(14.6, 15.1), (15.6, 16.1), (16.6, 17.1), (17.6, 18.1)]   # tiny windows 0.5 x 0.5 m in both bridge walls of the cantilever
TINY_Y = (HEAD - 0.5, HEAD)
PIPE_D = 0.1683                 # CHS 168.3 x 10, EN 10210
PIPE_Y = 5.15                   # centre line of the handrail run
PIPE_R = 0.60                   # bend radius of the handrail corners
PIPE_X = BAR_L - T_WALL / 2     # lx of the arc and of the east handrail (18.8)
PIPE_ZT = BAR_W - T_WALL        # lz where the rising quarter circle of radius PIPE_Y turns into the east handrail (6.1)
GUARD_END = PIPE_X - PIPE_D / 2   # east end of the raised north parapet with its rendered end: the pipe passes it flush
PIPE_ZS = T_WALL / 2            # lz of the south handrail
PIPE_XW = TW + T_WALL / 2       # lx of the west handrail
DECK_TOP = 0.98
DECK_W = 3.0
TIER = 0.9                      # depth of the seating step round the open edges of the veranda
TIER_TOP = DECK_TOP / 2         # its top: two seat heights of 0.49 m from deck to garden
STAIR_E = (-2.4, -0.6)          # lz of the steps in the seating step at the east end of the veranda
STAIR_S = (7.1, 8.9)            # lx of the steps in the seating step at its south end
SPLASH = 0.4                    # gravel strip along walls, steps and timber
BOARD_W, BOARD_T, BOARD_GAP = 0.143, 0.028, 0.007
RISE_OUT, GOING_OUT = DECK_TOP / 6, 0.30    # outside steps: 6 risers of 163 mm, going 300 mm
N_RISE, GOING = 18, 0.28                    # roof stair: 18 risers, going 280 mm
RISE = (ROOF_TOP - DECK_TOP) / N_RISE       # 176 mm
PODIUM = (3.9, 5.9, BAR_W, BAR_W + 1.4)     # entrance podium lx0, lx1, lz0, lz1
STAIR_X0 = 5.9                              # first riser of the roof stair
STAIR_X1 = STAIR_X0 + (N_RISE - 1) * GOING  # last riser (10.66)
STAIR_X2 = STAIR_X1 + 1.2                   # end of the head landing
STAIR_W, STAIR_B = 1.0, 0.02                # clear width and glass guard
CANOPY = (3.8, 6.0, 3.46, 3.60)             # canopy over the entrance: lx0, lx1, y0, y1
HP_X, HP_Z = (-0.55, -0.10), (0.75, 1.85)   # outdoor unit of the heat pump at the west wall of the technical room

FEATURE = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}

def T(en, de):
    return {"en": en, "de": de}

def r5(v):
    return round(v + 0.0, 5)

def R(x0, x1, z0, z1):
    return [(x0, z0), (x1, z0), (x1, z1), (x0, z1)]

def area(p):
    return abs(sum(p[i][0] * p[(i + 1) % len(p)][1] - p[(i + 1) % len(p)][0] * p[i][1] for i in range(len(p)))) / 2

# ───────────────────────── the plan (house-local metres): rooms, partitions, doors, openings, furniture ─────────────────────────
XI, XE, ZI, ZN, ZS = T_WALL, WING_W - T_WALL, T_WALL, BAR_W - T_WALL, -WING_L + T_WALL   # clear inner faces: 0.4, 6.1, 0.4, 6.1, -12.0
XC = 4.85                       # west face of the corridor (1.25 m clear)
XR = XC - T_PART                # east face of the rooms of the wing (4.73)
XH = 3.52                       # west face of the hall
XK = XE + T_PART                # west face of the kitchen (6.22)
XD, XL = 10.2, 13.4             # kitchen | dining | living
ZM = -7.98                      # north face of the master suite
XB = 2.2                        # east face of the master bath
DECK = [(WING_W, 0), (CX, 0), (CX, -DECK_W), (WING_W + DECK_W, -DECK_W), (WING_W + DECK_W, -WING_L), (WING_W, -WING_L)]
ROOMS = [  # id, en, de, short en, short de, use, clear outline, label (lx, lz), ensuite of
    ("hall", "Entrance hall", "Eingangshalle", "Entry", "Eingang", "entrance", R(XH, XE, 2.2, ZN), (4.85, 3.6), None),
    ("study", "Study", "Arbeitszimmer", "Study", "Arbeiten", "study", R(XI, XH - T_PART, 3.3, ZN), (2.4, 5.1), None),
    ("technical", "Technical room", "Technikraum", "Plant", "Technik", "technical", R(XI, XH - T_PART, ZI, 3.18), (1.95, 1.85), None),
    ("wc", "WC", "WC", "WC", "WC", "wc", R(XH, XR, ZI, 2.08), (4.33, 1.75), None),
    ("corridor", "Corridor", "Flur", "Hall", "Flur", "corridor", R(XC, XE, ZM + T_PART, 2.2), (5.475, -1.6), None),
    ("kitchen", "Kitchen", "Kochen", "Kitchen", "Kochen", "kitchen", R(XK, XD, ZI, ZN), (7.4, 2.0), None),
    ("dining", "Dining", "Essen", "Dining", "Essen", "dining", R(XD, XL, ZI, ZN), (11.8, 4.85), None),
    ("living", "Living", "Wohnen", "Living", "Wohnen", "living", R(XL, GLASS_X - 0.03, ZI, ZN), (14.6, 5.3), None),
    ("loggia", "Loggia", "Loggia", "Loggia", "Loggia", "loggia", R(GLASS_X + 0.03, BAR_L - 0.21, ZI, ZN), (18.16, 1.7), None),
    ("child-1", "Child's room 1", "Kinderzimmer 1", "Child 1", "Kind 1", "bedroom", R(XI, XR, -2.62, 0.28), (2.75, -1.3), None),
    ("child-2", "Child's room 2", "Kinderzimmer 2", "Child 2", "Kind 2", "bedroom", R(XI, XR, -5.64, -2.74), (2.75, -4.6), None),
    ("bath", "Bathroom", "Bad", "Bath", "Bad", "bathroom", R(XI, XR, -7.86, -5.76), (2.9, -6.75), None),
    ("master", "Master bedroom", "Elternzimmer", "Master", "Eltern", "bedroom", R(XB + T_PART, XE, ZS, ZM), (3.75, -11.45), None),
    ("master-bath", "Master bath", "Elternbad", "Bath", "Bad", "bathroom", R(XI, XB, ZS, ZM), (1.3, -9.25), "master"),
    ("veranda", "Veranda", "Veranda", "Veranda", "Veranda", "terrace", DECK[::-1], (8.0, -6.0), None),
]
ROOM = {r[0]: r for r in ROOMS}
LABEL_200 = {"hall": (4.8, 4.2), "study": (2.0, 5.0), "technical": (1.9, 2.0), "wc": (4.12, 1.0), "corridor": (5.475, -1.6), "kitchen": (7.3, 2.0), "dining": (11.8, 5.0), "living": (14.5, 5.0), "child-1": (2.5, -1.0), "child-2": (2.5, -4.75), "bath": (2.5, -6.6), "master": (4.2, -9.8), "master-bath": (1.3, -9.8), "veranda": (8.0, -7.0)}   # where the 1:200 plan letters a room; the loggia is too narrow for its name there
LABEL_100 = {}   # where the 1:100 plan letters a room off its 1:50 place
BARE_200 = ("wc", "corridor", "master-bath")   # rooms too small for an area figure at 1:200
PARTS = [  # partitions: id, lx0, lx1, lz0, lz1
    ("hall-west", XH - T_PART, XH, ZI, ZN), ("study-south", XI, XH - T_PART, 3.18, 3.3), ("wc-north", XH, XC, 2.08, 2.2), ("corridor-west", XR, XC, ZM + T_PART, 2.08),
    ("wing-north", XI, XR, 0.28, ZI), ("children", XI, XR, -2.74, -2.62), ("bath-north", XI, XR, -5.76, -5.64), ("master-north", XI, XE, ZM, ZM + T_PART),
    ("master-bath-east", XB, XB + T_PART, ZS, ZM), ("hall-east", XE, XK, ZI, ZN),
]
DOORS = [  # id, kind, rooms a and b, axis of its line, lx or lz of the wall centre, clear width from p0 to p1, hinge end, room it swings into, clear height, partition
    ("door-study", "door", "hall", "study", "z", XH - T_PART / 2, 3.45, 4.35, "start", "study", DOOR_H, "hall-west"),
    ("door-technical", "door", "hall", "technical", "z", XH - T_PART / 2, 2.25, 3.15, "end", "technical", DOOR_H, "hall-west"),
    ("door-wc", "sliding", "corridor", "wc", "z", XR + T_PART / 2, 1.18, 1.98, None, None, DOOR_H, "corridor-west"),
    ("door-child-1", "door", "corridor", "child-1", "z", XR + T_PART / 2, -0.72, 0.18, "end", "child-1", DOOR_H, "corridor-west"),
    ("door-child-2", "door", "corridor", "child-2", "z", XR + T_PART / 2, -3.74, -2.84, "end", "child-2", DOOR_H, "corridor-west"),
    ("door-bath", "door", "corridor", "bath", "z", XR + T_PART / 2, -7.5, -6.7, "start", "bath", DOOR_H, "corridor-west"),
    ("door-master", "door", "corridor", "master", "x", ZM + T_PART / 2, 4.95, 5.85, "end", "master", DOOR_H, "master-north"),
    ("door-master-bath", "door", "master", "master-bath", "z", XB + T_PART / 2, -11.92, -11.12, "start", "master-bath", DOOR_H, "master-bath-east"),
    ("passage-hall-kitchen", "passage", "hall", "kitchen", "z", XE + T_PART / 2, 2.3, 3.6, None, None, HEAD - FFL, "hall-east"),
    ("passage-hall-corridor", "passage", "hall", "corridor", "x", 2.2, XC, XE, None, None, CEIL - FFL, None),
    ("passage-kitchen-dining", "passage", "kitchen", "dining", "z", XD, ZI, ZN, None, None, CEIL - FFL, None),
    ("passage-dining-living", "passage", "dining", "living", "z", XL, ZI, ZN, None, None, CEIL - FFL, None),
    ("door-entrance", "door", "outside", "hall", "x", BAR_W - T_WALL / 2, 4.2, 5.3, "start", "hall", HEAD - FFL, None),
    ("door-veranda", "door", "veranda", "corridor", "z", WING_W - T_WALL / 2, -4.45, -3.55, "end", "corridor", HEAD - FFL, None),
    ("sliding-dining", "sliding", "veranda", "dining", "x", T_WALL / 2, XD, 13.0, None, None, HEAD - FFL, None),
    ("sliding-loggia", "sliding", "living", "loggia", "z", GLASS_X, 2.3, 4.2, None, None, CEIL - FFL, None),
    ("steps-east", "passage", "veranda", "outside", "z", CX, *STAIR_E, None, None, CEIL - FFL, None),
    ("steps-south", "passage", "veranda", "outside", "x", -WING_L, *STAIR_S, None, None, CEIL - FFL, None),
]
# openings of the facades: run -> [(pos0, pos1, sill, head, kind, room inside, what lies outside)]
OPENINGS = {
    "s-wing": [(2.9, 5.5, FFL, HEAD, "window", "master", "outside")],
    "e-wing": [(-11.3, -9.7, FFL, HEAD, "window", "master", "veranda"), (-7.5, -5.5, FFL, HEAD, "window", "corridor", "veranda"), (-4.5, -3.5, FFL, HEAD, "glazed-door", "corridor", "veranda"), (-2.5, -0.5, FFL, HEAD, "window", "corridor", "veranda")],
    "s-bar": [(7.4, 13.0, FFL, HEAD, "slider", "kitchen", "veranda")] + [(a, b, *TINY_Y, "window", "living" if b < GLASS_X else "loggia", "outside") for a, b in TINY],
    "e-tip": [(T_WALL, BAR_W - T_WALL, FFL, CEIL, "loggia", "loggia", "outside")],
    "n-bar": [(1.0, 2.8, 1.9, HEAD, "window", "study", "outside"), (4.2, 5.3, FFL, HEAD, "door", "hall", "outside"), (5.3, 5.8, FFL, HEAD, "window", "hall", "outside")] + [(a, b, *TINY_Y, "window", "living" if b < GLASS_X else "loggia", "outside") for a, b in TINY],
    "w": [(-10.4, -9.2, 2.5, HEAD, "window", "master-bath", "outside"), (-7.4, -6.2, 2.5, HEAD, "window", "bath", "outside"), (-5.09, -3.29, 1.9, HEAD, "window", "child-2", "outside"), (-2.07, -0.27, 1.9, HEAD, "window", "child-1", "outside"),
          (1.2, 2.4, 2.5, HEAD, "window", "technical", "outside"), (3.8, 5.6, 1.9, HEAD, "window", "study", "outside")],
}
SLIDER_SPLIT = XD               # the glazing of the south wall: fixed leaf in front of the kitchen, sliding leaf in front of the dining table
FIXTURES = [  # id, kind, room, lx0, lx1, lz0, lz1
    ("hall-wardrobe", "wardrobe", "hall", XH, XH + 0.6, 4.7, ZN), ("hall-bench", "bench", "hall", XE - 0.4, XE, 4.1, 5.5),
    ("study-desk", "desk", "study", 0.5, 1.2, 3.9, 5.5), ("study-chair", "chair", "study", 1.3, 1.75, 4.5, 4.95), ("study-shelf", "shelf", "study", 0.45, 2.3, 3.3, 3.65),
    ("heat-pump-indoor", "heat-pump", "technical", 0.45, 1.15, 0.45, 1.05), ("buffer-tank", "tank", "technical", 1.35, 2.15, 0.45, 1.25), ("washer", "washer", "technical", 2.7, 3.3, 0.45, 1.05), ("technical-shelf", "shelf", "technical", XI, 0.75, 1.6, 3.1),
    ("wc-toilet", "toilet", "wc", 3.93, 4.33, ZI, 1.0), ("wc-basin", "basin", "wc", XH, XH + 0.35, 1.3, 1.75),
    ("kitchen-run", "kitchen-run", "kitchen", XK + 0.6, 10.0, 5.5, ZN), ("kitchen-tall-units", "kitchen-run", "kitchen", XK, XK + 0.6, 4.1, ZN), ("kitchen-island", "island", "kitchen", 7.85, 9.85, 3.55, 4.45),
    ("dining-table", "table", "dining", 11.3, 12.25, 1.6, 3.8), ("dining-sideboard", "shelf", "dining", 10.6, 13.0, 5.65, ZN),
    *[(f"dining-chair-{k + 1}", "chair", "dining", x, x + 0.45, 1.75 + 0.725 * (k % 3), 2.2 + 0.725 * (k % 3)) for k, x in enumerate((10.8, 10.8, 10.8, 12.3, 12.3, 12.3))],
    ("sofa", "sofa", "living", 13.7, 14.6, 1.9, 4.5), ("armchair-north", "armchair", "living", 15.6, 16.4, 4.7, 5.5), ("armchair-south", "armchair", "living", 15.6, 16.4, 0.9, 1.7), ("coffee-table", "table", "living", 15.3, 16.0, 2.7, 3.7),
    ("child-1-bed", "bed", "child-1", 1.5, 3.5, -0.62, 0.28), ("child-1-wardrobe", "wardrobe", "child-1", 2.7, 4.5, -2.62, -2.02), ("child-1-desk", "desk", "child-1", XI, 1.0, -2.5, -1.2), ("child-1-chair", "chair", "child-1", 1.1, 1.55, -2.1, -1.65),
    ("child-2-bed", "bed", "child-2", 1.5, 3.5, -3.64, -2.74), ("child-2-wardrobe", "wardrobe", "child-2", 2.7, 4.5, -5.64, -5.04), ("child-2-desk", "desk", "child-2", XI, 1.0, -5.52, -4.22), ("child-2-chair", "chair", "child-2", 1.1, 1.55, -5.1, -4.65),
    ("bath-tub", "bath", "bath", XI, 2.2, -6.56, -5.76), ("bath-shower", "shower", "bath", XI, 1.3, -7.86, -6.96), ("bath-toilet", "toilet", "bath", 2.6, 3.0, -7.86, -7.26), ("bath-basin", "basin", "bath", 2.5, 3.7, -6.26, -5.76),
    ("master-bed", "bed", "master", XB + T_PART, XB + T_PART + 2.0, -11.0, -9.2), ("master-wardrobe", "wardrobe", "master", XB + T_PART, 4.72, -8.58, ZM), ("master-armchair", "armchair", "master", 5.2, 6.0, -11.9, -11.1),
    ("master-shower", "shower", "master-bath", XI, XB, -8.88, ZM), ("master-basin", "basin", "master-bath", XI, XI + 0.5, -10.8, -9.6), ("master-toilet", "toilet", "master-bath", XI, XI + 0.4, ZS, ZS + 0.6),
    ("veranda-table", "table", "veranda", 11.0, 13.0, -2.1, -1.2), *[(f"veranda-chair-{k + 1}", "chair", "veranda", 11.2 + 0.65 * (k % 3), 11.65 + 0.65 * (k % 3), -1.15 if k < 3 else -2.6, -0.7 if k < 3 else -2.15) for k in range(6)],
    ("loggia-bench", "bench", "loggia", GLASS_X + 0.2, GLASS_X + 0.65, 4.3, 5.9),
]

# ───────────────────────── bones (world rest origins; every bone lies along +x) ─────────────────────────
BONES = {
    "site": (0.0, 0.0, 0.0),
    "house": (HX + 0.5, 0.675, HZ + 6.2),
    "cantilever": (HX + CX, 0.675, HZ + 6.2),
    "slider": (HX + SLIDER_SPLIT, FFL, HZ + 0.165),
    "loggia-slider": (HX + GLASS_X - 0.048, FFL, HZ + T_WALL + (BAR_W - 2 * T_WALL) / 3),
}

# ───────────────────────── materials ─────────────────────────
MATS = {  # id: en, de, emissivity, solar absorptivity, density, conductivity, specific heat, E modulus, reference, tone, colour, opacity
    "concrete": ("Reinforced concrete C30/37, fair-faced", "Stahlbeton C30/37, Sichtbeton", 0.9, 0.6, 2500, 2.3, 1000, 33e9, "en-1992-1-1", 0.66, "#b9b7b0", None),
    "insulation": ("Mineral wool insulation 035", "Mineralwolledämmung 035", 0.9, 0.6, 60, 0.035, 1030, None, "en-iso-10456", 0.93, "#e6d28a", None),
    "render": ("White mineral render on the insulation", "Weisser mineralischer Putz auf der Dämmung", 0.9, 0.3, 1800, 0.87, 1000, None, "en-iso-10456", 0.95, "#efece4", None),
    "glass": ("Triple glazing 4/18/4/18/4, argon, low-e", "Dreifachverglasung 4/18/4/18/4, Argon, Low-E", 0.84, 0.15, 625, 0.03, 800, 70e9, "en-673", 0.42, "#9fc3cc", 0.35),
    "rail-glass": ("Laminated safety glass 2 x 10 mm of the guards", "Verbundsicherheitsglas 2 x 10 mm der Brüstungen", 0.84, 0.1, 2500, 1.0, 750, 70e9, "en-16612", 0.8, "#b5d6d8", 0.25),
    "frame": ("Aluminium window frame, thermally broken, anthracite", "Aluminium-Fensterrahmen, thermisch getrennt, anthrazit", 0.8, 0.4, 2700, 160, 880, 70e9, "en-iso-10077-2", 0.3, "#3a3f43", None),
    "larch": ("Larch, untreated", "Lärche, unbehandelt", 0.9, 0.6, 600, 0.13, 1600, 11e9, "en-338", 0.74, "#c08a56", None),
    "pipe-steel": ("Steel S355 circular hollow section, coated traffic yellow RAL 1023", "Stahl S355 Rundhohlprofil, verkehrsgelb RAL 1023 beschichtet", 0.9, 0.5, 7850, 50, 480, 210e9, "en-10210-2", 0.86, "#f0ca00", None),
    "steel": ("Galvanised steel plates, bolts and handrail", "Verzinkte Stahlplatten, Schrauben und Handlauf", 0.6, 0.5, 7850, 50, 480, 210e9, "en-10210-2", 0.35, "#8d9296", None),
    "screed": ("Floor build-up: screed on impact-sound and thermal insulation", "Bodenaufbau: Estrich auf Trittschall- und Wärmedämmung", 0.9, 0.6, 1100, 0.08, 1000, None, "en-iso-10456", 0.82, "#c9b694", None),
    "roof-finish": ("Roof finish: gravel on the membrane", "Dachbelag: Kies auf der Abdichtung", 0.9, 0.65, 1900, 1.4, 1000, None, "en-iso-10456", 0.6, "#a9a79f", None),
    "gypsum": ("Plasterboard partition on studs", "Gipskarton-Ständerwand", 0.9, 0.4, 700, 0.25, 1000, None, "en-iso-10456", 0.9, "#ebe8e1", None),
    "soil": ("Soil of the site", "Erdreich des Grundstücks", 0.93, 0.8, 1800, 1.5, 1200, None, "en-iso-13370", 0.5, "#8a7560", None),
    "lawn": ("Lawn on topsoil", "Rasen auf Oberboden", 0.95, 0.75, 1500, 1.0, 1500, None, "en-iso-13370", 0.7, "#7f9f5a", None),
    "gravel": ("Gravel bed", "Kiesbett", 0.92, 0.6, 1700, 0.7, 900, None, "en-iso-10456", 0.78, "#bdb5a4", None),
    "paving": ("Concrete paving slabs", "Betonplattenbelag", 0.9, 0.65, 2300, 1.6, 1000, None, "en-iso-10456", 0.84, "#c4c0b6", None),
    "door-leaf": ("White lacquered door leaf and lining", "Weiss lackiertes Türblatt mit Zarge", 0.9, 0.3, 700, 0.15, 1600, None, "en-iso-10456", 0.92, "#f1efe9", None),
    "coping": ("Aluminium sheet of copings, sills and thresholds, natural anodised", "Aluminiumblech der Mauerabdeckungen, Fensterbänke und Schwellen, natur eloxiert", 0.8, 0.4, 2700, 160, 880, None, "en-iso-10077-2", 0.72, "#a7abad", None),
    "unit-steel": ("Powder-coated steel casing of heat pump, tank and appliances", "Pulverbeschichtetes Stahlgehäuse von Wärmepumpe, Speicher und Geräten", 0.9, 0.5, 400, 50, 480, None, "vdi-4645", 0.5, "#6f767b", None),
    "oak": ("Oak of furniture and fitted joinery", "Eiche der Möbel und Einbauten", 0.9, 0.5, 700, 0.18, 1600, None, "en-iso-10456", 0.7, "#b88a5b", None),
    "ceramic": ("Sanitary ceramic", "Sanitärkeramik", 0.9, 0.3, 2300, 1.3, 840, None, "en-iso-10456", 0.96, "#f7f7f4", None),
    "textile": ("Upholstery and bedding", "Polster und Bettzeug", 0.9, 0.4, 150, 0.06, 1300, None, "en-iso-10456", 0.9, "#ebe8e1", None),
}
HATCH_OF = {"concrete": "concrete", "insulation": "insulation", "soil": "soil", "lawn": "soil", "gravel": "soil", "paving": "concrete", "larch": "timber", "screed": "screed", "roof-finish": "screed"}

# ───────────────────────── elements ─────────────────────────
class El:
    """🧱 One prismatic part in world metres: the polygon `prof` in the two axes after `axis` (x: (y, z), y: (z, x), z: (x, y)) pushed from `a0` to `a1` along `axis`."""
    def __init__(s, id, axis, prof, a0, a1, mat, bone="house", role="body", region=None, layer=None, tone=None, holes=None, rep=None, sheet=False, faces=None, glass=False, note=None):
        s.id, s.axis, s.prof, s.a0, s.a1, s.mat, s.bone, s.role = id, axis, [tuple(p) for p in prof], min(a0, a1), max(a0, a1), mat, bone, role
        s.region, s.layer, s.holes, s.rep, s.sheet, s.faces, s.glass = region, layer, holes or [], rep, sheet, faces, glass
        s.tone = MATS[mat][9] if tone is None else tone
        s.pipe = None
    def copies(s):
        if not s.rep:
            return [s]
        n, (dx, dy, dz) = s.rep
        out = []
        for k in range(n):
            c = El(s.id, s.axis, s.prof, s.a0, s.a1, s.mat, s.bone, s.role, s.region, s.layer, s.tone, s.holes, None, s.sheet, s.faces, s.glass)
            c.shift(dx * k, dy * k, dz * k)
            c.k = k
            out.append(c)
        return out
    def shift(s, dx, dy, dz):
        d = {"x": dx, "y": dy, "z": dz}
        o = {"x": (dy, dz), "y": (dz, dx), "z": (dx, dy)}[s.axis]
        s.prof = [(a + o[0], b + o[1]) for a, b in s.prof]
        s.holes = [[(a + o[0], b + o[1]) for a, b in h] for h in s.holes]
        s.a0 += d[s.axis]; s.a1 += d[s.axis]
    def box(s):
        a = [p[0] for p in s.prof]; b = [p[1] for p in s.prof]
        e = {"x": {"x": (s.a0, s.a1), "y": (min(a), max(a)), "z": (min(b), max(b))},
             "y": {"y": (s.a0, s.a1), "z": (min(a), max(a)), "x": (min(b), max(b))},
             "z": {"z": (s.a0, s.a1), "x": (min(a), max(a)), "y": (min(b), max(b))}}[s.axis]
        return e
    def isrect(s):
        if len(s.prof) != 4 or s.holes:
            return False
        xs = sorted(set(round(p[0], 9) for p in s.prof)); ys = sorted(set(round(p[1], 9) for p in s.prof))
        return len(xs) == 2 and len(ys) == 2
    def area(s):
        def A(p):
            return abs(sum(p[i][0] * p[(i + 1) % len(p)][1] - p[(i + 1) % len(p)][0] * p[i][1] for i in range(len(p)))) / 2
        return A(s.prof) - sum(A(h) for h in s.holes)
    def beyond(s, x):
        if s.axis == "x":
            return (s.a1 - x) / (s.a1 - s.a0)
        i = 1 if s.axis == "y" else 0
        return (area(clip_half(s.prof, i, x, True)) - sum(area(clip_half(h, i, x, True)) for h in s.holes)) / s.area()
def BX(id, x0, x1, y0, y1, z0, z1, mat, **kw):
    """📦 A box given by its world extents."""
    return El(id, "y", [(z0, x0), (z1, x0), (z1, x1), (z0, x1)], y0, y1, mat, **kw)

def LB(id, lx0, lx1, y0, y1, lz0, lz1, mat, **kw):
    """🏠 A box given in house-local plan coordinates."""
    return BX(id, lx0 + HX, lx1 + HX, y0, y1, lz0 + HZ, lz1 + HZ, mat, **kw)

def LP(id, pts, y0, y1, mat, holes=None, **kw):
    """🔷 A vertical prism over a house-local plan polygon [(lx, lz), ...]."""
    f = lambda q: [(lz + HZ, lx + HX) for lx, lz in q]
    return El(id, "y", f(pts), y0, y1, mat, holes=[f(h) for h in (holes or [])], **kw)

def untwisted(pts):
    """🌀 One rotation per station of a round pipe, [x, y, z, w]: the section stands across the centre line (central difference, as the loft does on its own) and its x axis is carried from station to station without turning about the pipe, so that no stretch of the tube is wrung to a waist where the centre line passes the bone axis."""
    out, x = [], None
    for k in range(len(pts)):
        a, b = pts[max(k - 1, 0)], pts[min(k + 1, len(pts) - 1)]
        L = math.dist(a, b)
        t = [(b[i] - a[i]) / L for i in range(3)]
        if x is None:
            x = [1 - t[0] * t[0], -t[1] * t[0], -t[2] * t[0]]
            if math.hypot(*x) < 1e-6:
                x = [-t[0] * t[2], -t[1] * t[2], 1 - t[2] * t[2]]
        d = sum(x[i] * t[i] for i in range(3))
        x = [x[i] - d * t[i] for i in range(3)]
        L = math.hypot(*x)
        x = [v / L for v in x]
        y = [t[1] * x[2] - t[2] * x[1], t[2] * x[0] - t[0] * x[2], t[0] * x[1] - t[1] * x[0]]
        m = [[x[0], y[0], t[0]], [x[1], y[1], t[1]], [x[2], y[2], t[2]]]
        tr = m[0][0] + m[1][1] + m[2][2]
        if tr > 0:
            q = [m[2][1] - m[1][2], m[0][2] - m[2][0], m[1][0] - m[0][1], 1 + tr]
        elif m[0][0] > m[1][1] and m[0][0] > m[2][2]:
            q = [1 + m[0][0] - m[1][1] - m[2][2], m[0][1] + m[1][0], m[0][2] + m[2][0], m[2][1] - m[1][2]]
        elif m[1][1] > m[2][2]:
            q = [m[0][1] + m[1][0], 1 + m[1][1] - m[0][0] - m[2][2], m[1][2] + m[2][1], m[0][2] - m[2][0]]
        else:
            q = [m[0][2] + m[2][0], m[1][2] + m[2][1], 1 + m[2][2] - m[0][0] - m[1][1], m[1][0] - m[0][1]]
        L = math.sqrt(sum(v * v for v in q))
        out.append([round(v / L + 0.0, 6) for v in q])
    return out

def solid_of(e):
    """🧊 The volume solid of an element in the rest frame of its bone."""
    ox, oy, oz = BONES[e.bone]
    s = {"id": e.id, "bone": e.bone, "material": e.mat, "role": e.role, "tone": e.tone}
    if e.pipe is not None:
        s["kind"] = "loft"
        s["sections"] = [{"at": [r5(x - ox), r5(y - oy), r5(z - oz)], "rx": r5(e.pipe[1]), "ry": r5(e.pipe[1]), "rotation": q} for (x, y, z), q in zip(e.pipe[0], untwisted(e.pipe[0]))]
        s["capStart"] = True; s["capEnd"] = True
        return s
    if e.isrect():
        b = e.box()
        s["kind"] = "box"
        s["size"] = [r5(b[k][1] - b[k][0]) for k in "xyz"]
        s["transform"] = {"translation": [r5((b["x"][0] + b["x"][1]) / 2 - ox), r5((b["y"][0] + b["y"][1]) / 2 - oy), r5((b["z"][0] + b["z"][1]) / 2 - oz)]}
    else:
        off = {"x": (oy, oz, ox), "y": (oz, ox, oy), "z": (ox, oy, oz)}[e.axis]
        s["kind"] = "extrude"
        s["profile"] = [[r5(a - off[0]), r5(b - off[1])] for a, b in e.prof]
        if e.holes:
            s["holes"] = [[[r5(a - off[0]), r5(b - off[1])] for a, b in h] for h in e.holes]
        s["plane"] = {"x": "yz", "y": "zx", "z": "xy"}[e.axis]
        s["from"] = r5(e.a0 - off[2]); s["to"] = r5(e.a1 - off[2])
    if e.rep:
        s["repeat"] = {"count": e.rep[0], "translation": [r5(v) for v in e.rep[1]]}
    if e.sheet:
        s["sheet"] = True
    if e.faces:
        s["sectionFaces"] = e.faces
    return s

# ───────────────────────── the house, scale by scale ─────────────────────────
HO = [(0, -WING_L), (WING_W, -WING_L), (WING_W, 0), (BAR_L, 0), (BAR_L, BAR_W), (0, BAR_W)]
RUN_NAMES = [("s-wing", "wall-south"), ("e-wing", "wall-east"), ("s-bar", "wall-south"), ("e-tip", "wall-east"), ("n-bar", "wall-north"), ("w", "wall-west")]
MASS_END = {"n-bar": BAR_L - T_WALL, "e-tip": BAR_W}   # at 1:200 and 1:500 the east wall owns the north-east corner, whose top lies under the pipe
TOP_CUTS = {"s-bar": [TW], "n-bar": [TW, *GATE, GUARD_END]}
STEPS_OUT = 5 * GOING_OUT
PLOT_L = (PLOT_X[0] - HX, PLOT_X[1] - HX, PLOT_Z[0] - HZ, PLOT_Z[1] - HZ)
FOOT = (PIPE_X, PIPE_ZT + PIPE_Y)   # where the pipe stands in the front garden (lx, lz)
# footprints as rectangles (lx0, lz0, lx1, lz1); their unions are the solids of the ground
PLOT_B = (PLOT_L[0], PLOT_L[2], PLOT_L[1], PLOT_L[3])
HOUSE_B = [(0.0, -WING_L, WING_W, 0.0), (0.0, 0.0, BAR_L, BAR_W)]
PLINTH_B = [(PLINTH_IN, -WING_L + PLINTH_IN, WING_W, PLINTH_IN), (PLINTH_IN, 0.0, CX - PLINTH_IN, BAR_W - PLINTH_IN), (PODIUM[0], BAR_W - PLINTH_IN, STAIR_X0 + 0.45, BAR_W)]
DECK_B = [(WING_W, -DECK_W, CX, 0.0), (WING_W, -WING_L, WING_W + DECK_W, -DECK_W)]
TIER_B = [(WING_W, -DECK_W - TIER, CX + TIER, 0.0), (WING_W, -WING_L - TIER, WING_W + DECK_W + TIER, -DECK_W)]
ENTRY_B = [(PODIUM[0], PODIUM[2], PODIUM[1], PODIUM[3]), (PODIUM[0], PODIUM[3], PODIUM[1], PODIUM[3] + STEPS_OUT), (STAIR_X0, BAR_W, STAIR_X0 + 0.45, BAR_W + STAIR_W)]
LOW_B = [(CX + TIER, STAIR_E[0], CX + TIER + 2 * GOING_OUT, STAIR_E[1]), (STAIR_S[0], -WING_L - TIER - 2 * GOING_OUT, STAIR_S[1], -WING_L - TIER)]
PAD_B = (HP_X[0] - 0.1, HP_Z[0] - 0.1, 0.0, HP_Z[1] + 0.1)
PATH_B = (PODIUM[0], PODIUM[3] + STEPS_OUT, PODIUM[1], PLOT_L[3])
FOOTING_B = (FOOT[0] - 0.45, FOOT[1] - 0.45, FOOT[0] + 0.45, FOOT[1] + 0.45)
BASE_B = PLINTH_B + DECK_B + TIER_B + ENTRY_B
WEST_NORTH = [(-99.0, -99.0, WING_W, 99.0), (-99.0, 0.0, 99.0, 99.0)]   # what lies behind the inner faces of the L

def grown(b, d):
    return (b[0] - d, b[1] - d, b[2] + d, b[3] + d)

def one(rings):
    assert len(rings) == 1, len(rings)
    return rings[0]

def site():
    """🌱 The ground of the plot as one outline with holes per surface: foundations, soil, gravel, lawn."""
    green = [grown(b, SPLASH) for b in HOUSE_B + DECK_B + TIER_B + ENTRY_B + LOW_B + [PAD_B, (STAIR_X0, BAR_W, STAIR_X2, BAR_W + STAIR_W)]]
    return {"base": one(rings_of(BASE_B)), "soil": one(rings_of([PLOT_B], BASE_B + [FOOTING_B])), "gravel": one(rings_of(green, BASE_B + [PATH_B])),
            "lawn": one(rings_of([PLOT_B], green + BASE_B + [PATH_B, FOOTING_B])), "tier": one(rings_of(TIER_B, DECK_B)), "veranda": one(rings_of(TIER_B)), "deck": one(rings_of(DECK_B)), "plinth": one(rings_of(PLINTH_B)),
            "soffit": rings_of(HOUSE_B, PLINTH_B), "deck-fascia": one(rings_of([grown(b, BOARD_T) for b in DECK_B], DECK_B + WEST_NORTH)), "tier-fascia": one(rings_of([grown(b, BOARD_T) for b in TIER_B], TIER_B + WEST_NORTH))}

def inset(d):
    """📐 The house outline moved inwards by d."""
    return [(d, -WING_L + d), (WING_W - d, -WING_L + d), (WING_W - d, d), (BAR_L - d, d), (BAR_L - d, BAR_W - d), (d, BAR_W - d)]

def runs():
    """🧭 The six wall runs of the outline: axis of the run, its outer face, the inward sign, both ends with their convexity, the thermal region."""
    out, n = {}, len(HO)
    convex = lambda j: (HO[j][0] - HO[j - 1][0]) * (HO[(j + 1) % n][1] - HO[j][1]) - (HO[j][1] - HO[j - 1][1]) * (HO[(j + 1) % n][0] - HO[j][0]) > 0
    for i, (name, region) in enumerate(RUN_NAMES):
        P, Q = HO[i], HO[(i + 1) % n]
        k = 0 if P[1] == Q[1] else 1
        d = 1 if Q[k] > P[k] else -1
        out[name] = ("xz"[k], P[1 - k], d if k == 0 else -d, sorted(((P[k], convex(i)), (Q[k], convex((i + 1) % n)))), region)
    return out

RUNS = runs()

def run_range(run, a, b):
    """↔️ The extent of the layer [a, b] of a run: runs along x own the outer corners, runs along z the re-entrant one, so the layers butt without overlap."""
    axis, _, _, ((p0, c0), (p1, c1)), _ = RUNS[run]
    s, g = (a, b) if axis == "x" else (b, a)
    return p0 + (s if c0 else -g), p1 - (s if c1 else -g)

GATE_TOP = ROOF_TOP - 0.02   # top of the wall under the sheet threshold of the gate

def run_top(run, pos):
    if run == "e-tip":
        return UPSTAND
    if run == "s-bar":
        return PARAPET if pos < TW else UPSTAND
    if run == "n-bar":
        return PARAPET if pos < TW else GATE_TOP if GATE[0] < pos < GATE[1] else GUARD if pos < GUARD_END else UPSTAND
    return PARAPET

def rings_of(boxes, minus=()):
    """🧩 The union of axis-parallel rectangles (x0, y0, x1, y1) without the rectangles of `minus`, as outlines with their holes: [(outer, [hole, ...])]."""
    xs = sorted({round(v, 6) for b in [*boxes, *minus] for v in (b[0], b[2])})
    ys = sorted({round(v, 6) for b in [*boxes, *minus] for v in (b[1], b[3])})
    within = lambda bs, x, y: any(b[0] - 1e-6 <= x <= b[2] + 1e-6 and b[1] - 1e-6 <= y <= b[3] + 1e-6 for b in bs)
    full = {(i, j) for i in range(len(xs) - 1) for j in range(len(ys) - 1) if within(boxes, (xs[i] + xs[i + 1]) / 2, (ys[j] + ys[j + 1]) / 2) and not within(minus, (xs[i] + xs[i + 1]) / 2, (ys[j] + ys[j + 1]) / 2)}
    edges = {}
    for i, j in full:
        for a, b, n in (((i, j), (i + 1, j), (i, j - 1)), ((i + 1, j), (i + 1, j + 1), (i + 1, j)), ((i + 1, j + 1), (i, j + 1), (i, j + 1)), ((i, j + 1), (i, j), (i - 1, j))):
            if n not in full:
                edges.setdefault(a, []).append(b)
    rings = []
    while edges:
        start = next(iter(edges))
        ring, at = [start], start
        while True:
            nxt = edges[at].pop()
            if not edges[at]:
                del edges[at]
            if nxt == start:
                break
            ring.append(nxt)
            at = nxt
        pts = [(xs[i], ys[j]) for i, j in ring]
        slim = [q for k, q in enumerate(pts) if not ((pts[k - 1][0] == q[0] == pts[(k + 1) % len(pts)][0]) or (pts[k - 1][1] == q[1] == pts[(k + 1) % len(pts)][1]))]
        rings.append((sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(slim, slim[1:] + slim[:1])) / 2, slim))
    outers = [r for a, r in rings if a > 0]
    holes = [r for a, r in rings if a < 0]
    return [(outer, [h for h in holes if inside(((h[0][0] + h[1][0]) / 2, (h[0][1] + h[1][1]) / 2), outer)]) for outer in outers]

def upright(out, id, along, boxes, c0, c1, mat, **kw):
    """🧱 Upright plates over the union of the rectangles (pos0, y0, pos1, y1) of a wall elevation, c0..c1 thick: one solid with its openings as holes per connected piece; along x the positions are lx, along z they are lz."""
    for n, (outer, holes) in enumerate(rings_of(boxes)):
        f = (lambda q: [(p + HX, y) for p, y in q]) if along == "x" else (lambda q: [(y, p + HZ) for p, y in q])
        o = HZ if along == "x" else HX
        out.append(El(id + (f"-{n + 1}" if n else ""), "z" if along == "x" else "x", f(outer), c0 + o, c1 + o, mat, holes=[f(h) for h in holes], **kw))

def wall_layer(out, run, name, a, b, mat, yb, yt, openings, layer=None):
    """🧱 One layer [a, b] (from the outer face inwards) of one wall run between yb and yt (None: the top of the run) as one plate with its openings as holes."""
    axis, face, sign, _, region = RUNS[run]
    p0, p1 = run_range(run, a, b)
    p1 = MASS_END.get(run, p1) if name == "wall" else p1
    cuts = sorted({p0, p1, *[c for o in openings for c in o[:2] if p0 < c < p1], *[c for c in TOP_CUTS.get(run, ()) if yt is None and p0 < c < p1]})
    boxes = []
    for q0, q1 in zip(cuts, cuts[1:]):
        mid = (q0 + q1) / 2
        top = run_top(run, mid) if yt is None else yt
        o = next((o for o in openings if o[0] < mid < o[1]), None)
        boxes += [(q0, y0, q1, y1) for y0, y1 in ([(yb, top)] if o is None else [(yb, min(o[2], top)), (max(o[3], yb), top)]) if y1 - y0 > 1e-6]
    upright(out, f"{run}-{name}", axis, boxes, *sorted((face + sign * a, face + sign * b)), mat, region=region, layer=layer)

def window(out, scale, run, i, o):
    """🪟 Frame, glass, sill and the rendered reveal (or the infill of the scale) of one opening of a facade."""
    axis, face, sign, _, wall = RUNS[run]
    p0, p1, sill, head, kind = o[:5]
    home = "cantilever" if run == "e-tip" or axis == "x" and p0 >= CX else "house"
    w = f"{run}-o{i}"
    def slab(id, q0, q1, a, b, mat, y0=sill, y1=head, frame=None, bone=home, tone=None, glass=False, region="glazing", sides=4):
        d0, d1 = sorted((face + sign * a, face + sign * b))
        if frame is None:
            ext = (q0, q1, y0, y1, d0, d1) if axis == "x" else (d0, d1, y0, y1, q0, q1)
            out.append(LB(id, *ext, mat, bone=bone, region=region, role="glazing" if glass else "body", tone=tone, glass=glass))
        else:
            upright(out, id, axis, [(q0, y1 - frame, q1, y1), (q0, y0, q0 + frame, y1), (q1 - frame, y0, q1, y1), (q0, y0, q1, y0 + frame)][:sides], d0, d1, mat, bone=bone, region=region)
    front = {"slider": 0.06, "loggia": T_WALL}.get(kind, 0.10)
    floor = sill < FFL + 0.01
    step = 0.02 if floor else 0.03
    if scale == 50:
        slab(f"{w}-reveal", p0, p1, T_RENDER, front, "render", sill + step, head, frame=LINING, region=wall, sides=3)
    if scale == 50 or scale == 100 and not floor:
        slab(f"{w}-sill", p0, p1, 0.0 if floor else -0.03, front, "coping", sill, sill + step, region=wall if kind == "loggia" else "glazing")
    if kind == "loggia":
        return
    if scale == 500:
        if kind == "door":
            slab(f"{w}-door", p0, p1, 0.15, 0.40, "larch", tone=0.5)
        elif kind == "slider":
            slab(f"{w}-fixed-glass", p0, SLIDER_SPLIT - 0.1, 0.15, 0.40, "glass", tone=0.3, glass=True)
            slab(f"{w}-slide-glass", SLIDER_SPLIT - 0.1, p1, 0.15, 0.40, "glass", bone="slider", tone=0.3, glass=True)
        else:
            slab(f"{w}-glass", p0, p1, 0.15, 0.40, "glass", tone=0.3, glass=True)
        return
    fw = 0.07
    if kind == "door":
        if scale == 200:
            slab(f"{w}-door", p0, p1, 0.10, 0.18, "larch", tone=0.5)
        else:
            slab(f"{w}-frame", p0, p1, 0.10, 0.20, "frame", frame=fw)
            slab(f"{w}-door", p0 + fw, p1 - fw, 0.12, 0.18, "larch", sill + fw, head - fw, tone=0.5)
        return
    parts = [("fixed", p0, SLIDER_SPLIT + (0.1 if scale == 200 else fw), 0.06, 0.13, home), ("slide", SLIDER_SPLIT, p1, 0.13, 0.20, "slider")] if kind == "slider" else [("", p0, p1, 0.10, 0.20, home)]
    for tag, q0, q1, a, b, bn in parts:
        t = f"{w}-{tag}" if tag else w
        if scale == 200:
            slab(f"{t}-glass", q0, q1, a, b, "glass", bone=bn, glass=True)
        else:
            slab(f"{t}-frame", q0, q1, a, b, "frame", frame=fw, bone=bn)
            c = (a + b) / 2
            slab(f"{t}-glass", q0 + fw, q1 - fw, c - 0.024, c + 0.024, "glass", sill + fw, head - fw, bone=bn, glass=True)

def partition(out, scale, id, x0, x1, z0, z1):
    """🚪 One partition with its doorways as notches, and the leaf and lining of every door in it."""
    along = "x" if x1 - x0 > z1 - z0 else "z"
    p0, p1, c0, c1 = (x0, x1, z0, z1) if along == "x" else (z0, z1, x0, x1)
    doors = [d for d in DOORS if d[11] == id]
    f = 0.04 if scale == 50 else 0.0
    lined = lambda d: f if d[1] == "door" else 0.0
    cuts = sorted({p0, p1, *[v for d in doors for v in (d[6] - lined(d), d[7] + lined(d))]})
    boxes = []
    for q0, q1 in zip(cuts, cuts[1:]):
        d = next((d for d in doors if d[6] - lined(d) < (q0 + q1) / 2 < d[7] + lined(d)), None)
        y0 = FFL if d is None else FFL + d[10] + lined(d)
        if CEIL - y0 > 1e-6:
            boxes.append((q0, y0, q1, CEIL))
    upright(out, f"partition-{id}", along, boxes, c0, c1, "gypsum")
    for d in doors:
        if d[1] == "sliding" and scale <= 100:
            upright(out, f"{d[0]}-leaf", along, [(d[6] - 0.05, FFL, d[7] + 0.05, FFL + d[10] + 0.05)], c0 - 0.04, c0, "door-leaf")
        if d[1] != "door" or scale > 100:
            continue
        h, m = FFL + d[10], (c0 + c1) / 2
        upright(out, f"{d[0]}-leaf", along, [(d[6], FFL, d[7], h)], m - 0.02, m + 0.02, "door-leaf")
        if scale == 50:
            upright(out, f"{d[0]}-lining", along, [(d[6] - f, FFL, d[6], h + f), (d[7], FFL, d[7] + f, h + f), (d[6], h, d[7], h + f)], c0, c1, "door-leaf", tone=0.8)

def steps_profile(x0, direction, top, n, going, rise, bottom=0.0, first=0.0):
    """🪜 The stepped side profile [(x, y)] of a solid flight of n treads falling from `top` at x0 in `direction` (+1/-1) down to `bottom`; the first tread starts `first` behind x0."""
    pts = [(x0 - direction * first, bottom)]
    for k in range(n):
        pts += [(x0 + direction * (k * going if k else -first), top - (k + 1) * rise), (x0 + direction * (k + 1) * going, top - (k + 1) * rise)]
    return pts + [(x0 + direction * n * going, bottom)]

def arc_xz(cx, cz, r, a0, a1, n):
    return [(cx + r * math.cos(math.radians(a0 + (a1 - a0) * k / n)), cz + r * math.sin(math.radians(a0 + (a1 - a0) * k / n))) for k in range(n + 1)]

def rail_plan(n):
    """➰ The plan of the handrail [(lx, lz)]: along the east edge to the south, round the south-east corner, along the south edge to the west, round the south-west corner and along the kerb back to the north parapet."""
    e = [(PIPE_X, PIPE_ZT)] + arc_xz(PIPE_X - PIPE_R, PIPE_ZS + PIPE_R, PIPE_R, 0, -90, n)
    s = arc_xz(PIPE_XW + PIPE_R, PIPE_ZS + PIPE_R, PIPE_R, -90, -180, n)
    return e, s, [(PIPE_XW, PIPE_ZS + PIPE_R), (PIPE_XW, BAR_W - T_WALL - (0.02 if n > 3 else 0.0))]

def pipe_path(na, nb):
    """➰ The centre line of the yellow pipe in world metres as runs that share their end points: one quarter circle of 5.15 m radius from its foot plate in the front garden up over the north-east corner of the cantilever, where it turns level into the east handrail; the south-east bend, the south handrail, the south-west bend and the west handrail to the wall plate on the north parapet."""
    a0 = math.asin(0.02 / PIPE_Y)
    e, s, w = rail_plan(nb)
    q = lambda i: a0 + (math.pi / 2 - a0) * i / na
    runs = [[(PIPE_X, PIPE_Y * math.sin(q(i)), PIPE_ZT + PIPE_Y * math.cos(q(i))) for i in range(na + 1)], [(x, PIPE_Y, z) for x, z in e], [(e[-1][0], PIPE_Y, e[-1][1])] + [(x, PIPE_Y, z) for x, z in s], [(x, PIPE_Y, z) for x, z in w]]
    return [[(x + HX, y, z + HZ) for x, y, z in r] for r in runs]

def roof_stair(mass):
    """🪜 Side profiles [(lx, y)] of the roof stair along the north face: the folded flight with its pier and head landing, the glass guard on its outer side and the handrail on the wall."""
    soffit, pitch = ROOF_TOP - 0.2, GOING / RISE
    xs = STAIR_X0 + 0.45 + (soffit - DECK_TOP) * pitch
    flight = [(STAIR_X0, FOUND), (STAIR_X0, DECK_TOP)]
    if not mass:
        for k in range(1, N_RISE + 1):
            flight += [(STAIR_X0 + (k - 1) * GOING, DECK_TOP + k * RISE)] + ([(STAIR_X0 + k * GOING, DECK_TOP + k * RISE)] if k < N_RISE else [])
    else:
        flight += [(STAIR_X1, ROOF_TOP)]
    flight += [(STAIR_X2, ROOF_TOP), (STAIR_X2, soffit), (xs, soffit), (STAIR_X0 + 0.45, DECK_TOP), (STAIR_X0 + 0.45, FOUND)]
    low = ROOF_TOP - 0.12
    guard = [(STAIR_X0, DECK_TOP), (STAIR_X0 + 0.3, DECK_TOP), (STAIR_X0 + 0.3 + (low - DECK_TOP) * pitch, low), (STAIR_X2 + STAIR_B, low), (STAIR_X2 + STAIR_B, PIPE_Y), (STAIR_X1, PIPE_Y), (STAIR_X0, DECK_TOP + RISE + 1.0)]
    y0 = DECK_TOP + RISE + 0.9
    rail = [(STAIR_X0, y0), (STAIR_X1, y0 + (N_RISE - 1) * RISE), (STAIR_X1, y0 + (N_RISE - 1) * RISE + 0.05), (STAIR_X0, y0 + 0.05)]
    return flight, guard, rail

FURN_H = {"wardrobe": 2.2, "shelf": 2.0, "washer": 0.85, "heat-pump": 1.8, "tank": 1.8, "kitchen-run": 0.9, "island": 0.9, "bath": 0.55, "toilet": 0.4, "desk": 0.74, "table": 0.74, "basin": 0.85, "shower": 0.03}
FURN_LOW = {"dining-sideboard": 0.8, "coffee-table": 0.4, "kitchen-tall-units": 2.2}
FACES_TO = {"sofa": "e", "armchair-north": "s", "armchair-south": "n", "master-armchair": "w", "hall-bench": "w", "loggia-bench": "e", "study-chair": "w", "child-1-chair": "w", "child-2-chair": "w"}

def back_of(f):
    """🪑 The strip (lx0, lx1, lz0, lz1) of the back of a seat, 0.12 m deep (0.2 m for upholstery), on the side it turns away from; a dining chair faces its table."""
    id, kind, room, x0, x1, z0, z1 = f
    to = FACES_TO.get(id)
    if to is None:
        t = next(g for g in FIXTURES if g[1] == "table" and g[2] == room)
        dx, dz = (t[3] + t[4]) / 2 - (x0 + x1) / 2, (t[5] + t[6]) / 2 - (z0 + z1) / 2
        to = ("e" if dx > 0 else "w") if abs(dx) > abs(dz) else ("n" if dz > 0 else "s")
    d = 0.2 if kind in ("sofa", "armchair") else 0.12 if kind == "bench" else 0.05
    return {"e": (x0, x0 + d, z0, z1), "w": (x1 - d, x1, z0, z1), "n": (x0, x1, z0, z0 + d), "s": (x0, x1, z1 - d, z1)}[to]

def furniture(out, fine):
    """🛋️ Every piece of furniture and every fitting of the plan as solids on its floor, where the floor plan draws it; at 1:100 tables, desks and chairs are blocks without legs."""
    for f in FIXTURES:
        id, kind, room, x0, x1, z0, z1 = f
        y = DECK_TOP if room == "veranda" else FFL
        bone = "site" if room == "veranda" else "cantilever" if x0 >= CX else "house"
        h = FURN_LOW.get(id, FURN_H.get(kind, 0.45))
        def box(tag, a0, a1, b0, b1, c0, c1, mat, **kw):
            e = LB(f"furn-{id}" + (f"-{tag}" if tag else ""), a0, a1, y + b0, y + b1, c0, c1, mat, bone=bone, role="detail", **kw)
            e.furn = True
            out.append(e)
        def legs(d=0.05, top=h - 0.04, m=0.04):
            for n, zz in enumerate((z0 + m, z1 - m - d)):
                box(f"legs-{n + 1}", x0 + m, x0 + m + d, 0.0, top, zz, zz + d, "oak", rep=(2, (x1 - x0 - 2 * m - d, 0, 0)))
        if kind == "bed":
            along_x = x1 - x0 >= z1 - z0
            box("frame", x0, x1, 0.0, 0.3, z0, z1, "oak")
            box("mattress", x0 + 0.03, x1 - 0.03, 0.3, 0.5, z0 + 0.03, z1 - 0.03, "textile")
            S = min(x1 - x0, z1 - z0)
            for k in range(2 if S >= 1.4 else 1):
                v0, v1 = 0.08 + k * S / 2, (S / 2 if S >= 1.4 else S) - 0.08 + k * S / 2
                box(f"pillow-{k + 1}", *((x0 + 0.08, x0 + 0.5) if along_x else (x0 + v0, x0 + v1)), 0.5, 0.6, *((z0 + v0, z0 + v1) if along_x else (z0 + 0.08, z0 + 0.5)), "textile")
        elif kind in ("desk", "table"):
            box("top", x0, x1, h - 0.04 if fine else 0.0, h, z0, z1, "oak")
            if fine:
                legs()
        elif kind == "chair":
            box("seat", x0, x1, 0.41 if fine else 0.0, 0.45, z0, z1, "oak")
            if fine:
                legs(0.04, 0.41, 0.0)
            b = back_of(f)
            box("back", b[0], b[1], 0.45, 0.85, b[2], b[3], "oak")
        elif kind in ("sofa", "armchair"):
            b = back_of(f)
            box("seat", x0, x1, 0.0, 0.42, z0, z1, "textile")
            box("back", b[0], b[1], 0.42, 0.8, b[2], b[3], "textile")
        elif kind == "bench":
            box("seat", x0, x1, 0.0, 0.45, z0, z1, "oak")
        elif kind in ("kitchen-run", "island") and h < 1.0:
            box("base", x0, x1, 0.0, h - 0.04, z0, z1, "oak")
            box("worktop", x0, x1, h - 0.04, h, z0, z1, "ceramic")
        elif kind == "basin":
            box("vanity", x0, x1, 0.0, h - 0.05, z0, z1, "oak")
            box("bowl", x0, x1, h - 0.05, h, z0, z1, "ceramic")
        else:
            box("", x0, x1, 0.0, h, z0, z1, "ceramic" if kind in ("toilet", "bath", "shower") else "unit-steel" if kind in ("washer", "heat-pump", "tank") else "oak")

def scene(scale):
    """🏗️ Every part of the house and its site at one scale, in world metres."""
    global GATE_TOP, GUARD_END
    E = []
    fine, mid, coarse, mass = scale == 50, scale == 100, scale == 200, scale == 500
    detail = fine or mid
    GATE_TOP = ROOF_TOP - (0.02 if detail else 0.0)
    GUARD_END = PIPE_X - PIPE_D / 2 - (LINING if fine else 0.0)
    TOP_CUTS["n-bar"] = [TW, *GATE, GUARD_END]
    G = dict(bone="site", role="ground", region="terrain")
    S = dict(bone="site")
    FACES = ["-u", "+u", "-v", "-w", "+w"]
    SIDES = ["-u", "+u", "-w", "+w"]
    Z = site()
    box_of = lambda b: R(b[0], b[2], b[1], b[3])
    E.append(LP("terrain-soil", Z["soil"][0], DATUM, -TOPSOIL, "soil", holes=Z["soil"][1], faces=FACES, **G))
    E.append(LP("terrain-bed", Z["base"][0], DATUM, FOUND, "soil", faces=["-v"], **G))
    E.append(LP("terrain-bed-pipe", box_of(FOOTING_B), DATUM, FOUND, "soil", faces=["-v"], **G))
    E.append(LP("terrain-lawn", Z["lawn"][0], -TOPSOIL, 0.0, "lawn", holes=Z["lawn"][1], faces=SIDES, **G))
    E.append(LP("terrain-gravel", Z["gravel"][0], -TOPSOIL, 0.0, "gravel", holes=Z["gravel"][1], **G))
    E.append(LP("terrain-paving", box_of(PATH_B), -TOPSOIL, 0.0, "paving", faces=["+w"], **G))
    si = 0.2 if detail else T_WALL
    E.append(LP("plinth", Z["plinth"][0], FOUND, SLAB_BOT, "concrete", region="plinth", tone=0.55))
    if detail:
        E.append(LP("floor-slab", inset(si), SLAB_BOT, SLAB_TOP, "concrete", region="soffit", layer="slab"))
        E.append(LP("floor-build-up", inset(T_WALL), SLAB_TOP, FFL, "screed", region="soffit", layer="build-up"))
    else:
        E.append(LP("floor-slab", inset(si), SLAB_BOT, FFL, "concrete", region="soffit"))
    if fine:
        for n, (outer, holes) in enumerate(Z["soffit"]):
            E.append(LP(f"soffit-render-{n + 1}", outer, SLAB_BOT - SOFFIT, SLAB_BOT, "render", holes=holes))
    for run, ops in OPENINGS.items():
        if fine:
            wall_layer(E, run, "render", 0.0, T_RENDER, "render", SLAB_BOT, None, ops, "render")
            wall_layer(E, run, "insulation", T_RENDER, T_RENDER + T_INS, "insulation", SLAB_BOT, None, ops, "insulation")
            wall_layer(E, run, "rc", T_RENDER + T_INS, T_WALL, "concrete", SLAB_TOP, CEIL, ops, "rc")
            wall_layer(E, run, "parapet", T_RENDER + T_INS, T_WALL, "render", ROOF_RC, None, [], "rc")
        elif mid:
            wall_layer(E, run, "insulation", 0.0, T_RENDER + T_INS, "render", SLAB_BOT, None, ops)
            wall_layer(E, run, "rc", T_RENDER + T_INS, T_WALL, "concrete", SLAB_TOP, CEIL, ops)
            wall_layer(E, run, "parapet", T_RENDER + T_INS, T_WALL, "render", ROOF_RC, None, [])
        else:
            wall_layer(E, run, "wall", 0.0, T_WALL, "render", SLAB_BOT, None, ops)
        for i, o in enumerate(ops):
            window(E, scale, run, i + 1, o)
    gt = 0.25 if mass else 0.10 if coarse else 0.048
    gw = (BAR_W - 2 * T_WALL) / 3
    for n in range(3):
        gx = GLASS_X - (gt if n == 1 else 0.0)
        E.append(LB(f"front-glass-{n + 1}", gx - gt / 2, gx + gt / 2, FFL, CEIL, T_WALL + n * gw - (0.05 if n == 1 and detail else 0.0), T_WALL + (n + 1) * gw + (0.05 if n == 1 and detail else 0.0), "glass", bone="loggia-slider" if n == 1 else "cantilever", region="glazing", role="glazing", tone=0.3 if mass else None, glass=True))
    lr = LINING if fine else 0.0
    E.append(LB("loggia-railing", BAR_L - 0.21, BAR_L - 0.19, FFL + lr, FFL + RAIL_H, T_WALL + lr, BAR_W - T_WALL - lr, "rail-glass", bone="cantilever", sheet=True, role="glazing", glass=True))
    E[-1].clear = True
    kerb = TW + T_WALL
    main = [(T_WALL, -WING_L + T_WALL), (WING_W - T_WALL, -WING_L + T_WALL), (WING_W - T_WALL, T_WALL), (TW, T_WALL), (TW, BAR_W - T_WALL), (T_WALL, BAR_W - T_WALL)]
    terrace = (kerb, BAR_L - T_WALL, T_WALL, BAR_W - T_WALL)
    R_ = dict(region="roof")
    if detail:
        E.append(LP("roof-slab", inset(si), CEIL, ROOF_RC, "concrete", layer="slab", **R_))
        if fine:
            E.append(LP("roof-insulation", main, ROOF_RC, ROOF_INS, "insulation", layer="insulation", **R_))
            E.append(LB("terrace-insulation", terrace[0], terrace[1], ROOF_RC, ROOF_INS, terrace[2], terrace[3], "insulation", layer="insulation", **R_))
        y = ROOF_INS if fine else ROOF_RC
        E.append(LP("roof-finish", main, y, ROOF_TOP, "roof-finish", layer="finish" if fine else None, **R_))
        E.append(LB("terrace-finish", terrace[0], terrace[1], y, ROOF_TOP, terrace[2], terrace[3], "paving", layer="finish" if fine else None, **R_))
        E.append(LB("terrace-kerb", TW, kerb, ROOF_RC, UPSTAND, T_WALL, BAR_W - T_WALL, "render", **R_))
        w2 = T_WALL / 2 + COPING
        cap = LINING if fine else 0.0
        E.append(LP("coping-parapet", thick([(TW, BAR_W - T_WALL / 2), (T_WALL / 2, BAR_W - T_WALL / 2), (T_WALL / 2, -WING_L + T_WALL / 2), (WING_W - T_WALL / 2, -WING_L + T_WALL / 2), (WING_W - T_WALL / 2, T_WALL / 2), (TW, T_WALL / 2)], w2), PARAPET, PARAPET + COPING, "coping"))
        E.append(LP("coping-terrace", thick([(PIPE_XW, BAR_W - T_WALL), (PIPE_XW, T_WALL / 2), (PIPE_X, T_WALL / 2), (PIPE_X, BAR_W - T_WALL / 2), (GUARD_END + cap, BAR_W - T_WALL / 2)], w2), UPSTAND, UPSTAND + COPING, "coping", bone="cantilever"))
        E.append(LB("coping-guard-west", TW - cap - COPING, GATE[0] + cap + COPING, GUARD, GUARD + COPING, BAR_W - T_WALL - COPING, BAR_W + COPING, "coping"))
        E.append(LB("coping-guard-east", GATE[1] - cap - COPING, GUARD_END + cap + COPING, GUARD, GUARD + COPING, BAR_W - T_WALL - COPING, BAR_W + COPING, "coping"))
        E.append(LB("gate-threshold", GATE[0] + cap, GATE[1] - cap, ROOF_TOP - 0.02, ROOF_TOP, BAR_W - T_WALL, BAR_W, "coping"))
        if fine:
            N_ = dict(region="wall-north")
            E.append(LB("cap-parapet-south", TW, TW + cap, UPSTAND + COPING, PARAPET, 0.0, T_WALL, "render", region="wall-south"))
            E.append(LB("cap-guard-west", TW - cap, TW, PARAPET + COPING, GUARD, BAR_W - T_WALL, BAR_W, "render", **N_))
            E.append(LB("cap-gate-west", GATE[0], GATE[0] + cap, ROOF_TOP - 0.02, GUARD, BAR_W - T_WALL, BAR_W, "render", **N_))
            E.append(LB("cap-gate-east", GATE[1] - cap, GATE[1], ROOF_TOP - 0.02, GUARD, BAR_W - T_WALL, BAR_W, "render", **N_))
            E.append(LB("cap-guard-east", GUARD_END, GUARD_END + cap, UPSTAND + COPING, GUARD, BAR_W - T_WALL, BAR_W, "render", bone="cantilever", **N_))
    else:
        E.append(LP("roof-slab", inset(si), CEIL, ROOF_RC, "concrete", **R_))
        E.append(LP("roof-finish", main, ROOF_RC, ROOF_TOP, "roof-finish", **R_))
        E.append(LB("terrace-finish", terrace[0], terrace[1], ROOF_RC, ROOF_TOP, terrace[2], terrace[3], "paving", **R_))
        E.append(LB("terrace-kerb", TW, kerb, ROOF_RC, UPSTAND, T_WALL, BAR_W - T_WALL, "render", **R_))
    if not mass:
        for p in PARTS:
            partition(E, scale, *p)
    if detail:
        furniture(E, fine)
    flight, guard, rail = roof_stair(mass)
    wz = lambda q: [(x + HX, y) for x, y in q]
    E.append(LB("entrance-podium", PODIUM[0], PODIUM[1], FOUND, DECK_TOP, PODIUM[2], PODIUM[3], "concrete", tone=0.8, **S))
    zs = PODIUM[3] + HZ
    steps = [(zs, FOUND), (zs, DECK_TOP), (zs + STEPS_OUT, RISE_OUT), (zs + STEPS_OUT, FOUND)] if mass else steps_profile(zs, +1, DECK_TOP, 5, GOING_OUT, RISE_OUT, FOUND)
    E.append(El("entrance-steps", "x", [(y, z) for z, y in steps], PODIUM[0] + HX, PODIUM[1] + HX, "concrete", tone=0.8, **S))
    E.append(LB("entrance-canopy", CANOPY[0], CANOPY[1], CANOPY[2], CANOPY[3], BAR_W, PODIUM[3], "concrete", tone=0.9))
    E.append(El("terrace-stair", "z", wz(flight), BAR_W + HZ, BAR_W + STAIR_W + HZ, "concrete", tone=0.85))
    E[-1].whole = scale >= 200
    E.append(El("terrace-stair-guard", "z", wz(guard), BAR_W + STAIR_W + HZ, BAR_W + STAIR_W + STAIR_B + HZ, "rail-glass", sheet=True, role="glazing", glass=True))
    E[-1].clear = True
    E.append(LB("terrace-stair-end", STAIR_X2, STAIR_X2 + STAIR_B, ROOF_TOP - 0.12, PIPE_Y, BAR_W, BAR_W + STAIR_W, "rail-glass", sheet=True, role="glazing", glass=True))
    E[-1].clear = True
    if detail:
        E.append(El("terrace-stair-handrail", "z", wz(rail), BAR_W + HZ, BAR_W + 0.05 + HZ, "steel"))
    y_b, y_j = DECK_TOP - BOARD_T, DECK_TOP - BOARD_T - 0.16
    y_t = TIER_TOP - BOARD_T
    pitch = BOARD_W + BOARD_GAP
    bar_l, wing_l = CX - WING_W, WING_L - DECK_W
    L = dict(bone="site")
    tier = lambda id, y0, y1, mat, **kw: E.append(LP(id, Z["tier"][0], y0, y1, mat, holes=Z["tier"][1], **kw))
    if detail:
        E.append(LP("veranda-base", Z["deck"][0], FOUND, y_j, "concrete", tone=0.6, **L))
        tier("veranda-tier-base", FOUND, y_t, "concrete", tone=0.6, **L)
        E.append(LP("deck-fascia", Z["deck-fascia"][0], TIER_TOP, DECK_TOP, "larch", tone=0.6, **L))
        E.append(LP("tier-fascia", Z["tier-fascia"][0], 0.0, TIER_TOP, "larch", tone=0.6, **L))
    else:
        E.append(LP("veranda-base", Z["veranda"][0], FOUND, 0.0, "concrete", tone=0.6, **L))
    if fine:
        nj, mj, nt = round(bar_l / 0.52) + 1, round(wing_l / 0.52) + 1, round(TIER / pitch)
        E.append(LB("deck-boards-bar", WING_W, CX, y_b, DECK_TOP, -DECK_W, -DECK_W + BOARD_W, "larch", rep=(20, (0, 0, pitch)), **L))
        E.append(LB("deck-boards-wing", WING_W, WING_W + BOARD_W, y_b, DECK_TOP, -WING_L, -DECK_W, "larch", rep=(20, (pitch, 0, 0)), **L))
        E.append(LB("deck-joists-bar", WING_W + 0.05, WING_W + 0.11, y_j, y_b, -DECK_W, 0.0, "larch", rep=(nj, ((bar_l - 0.16) / (nj - 1), 0, 0)), tone=0.6, **L))
        E.append(LB("deck-joists-wing", WING_W, WING_W + DECK_W, y_j, y_b, -WING_L + 0.05, -WING_L + 0.11, "larch", rep=(mj, (0, 0, (wing_l - 0.16) / (mj - 1))), tone=0.6, **L))
        E.append(LB("tier-boards-east", CX, CX + BOARD_W, y_t, TIER_TOP, -DECK_W - TIER, 0.0, "larch", rep=(nt, (pitch, 0, 0)), **L))
        E.append(LB("tier-boards-bar", WING_W + DECK_W, CX, y_t, TIER_TOP, -DECK_W - TIER, -DECK_W - TIER + BOARD_W, "larch", rep=(nt, (0, 0, pitch)), **L))
        E.append(LB("tier-boards-wing", WING_W + DECK_W, WING_W + DECK_W + BOARD_W, y_t, TIER_TOP, -WING_L, -DECK_W - TIER, "larch", rep=(nt, (pitch, 0, 0)), **L))
        E.append(LB("tier-boards-south", WING_W, WING_W + DECK_W + TIER, y_t, TIER_TOP, -WING_L - TIER, -WING_L - TIER + BOARD_W, "larch", rep=(nt, (0, 0, pitch)), **L))
    elif mid:
        E.append(LP("deck", DECK, y_j, DECK_TOP, "larch", **L))
        tier("veranda-tier", y_t, TIER_TOP, "larch", **L)
    else:
        E.append(LP("deck", DECK, 0.0, DECK_TOP, "larch", **L))
        tier("veranda-tier", 0.0, TIER_TOP, "larch", **L)
    f0 = BOARD_T if detail else 0.0
    ex, sz = CX + HX, -WING_L + HZ
    up = steps_profile(0.0, +1, DECK_TOP, 2, GOING_OUT, RISE_OUT, TIER_TOP, -f0)
    low = steps_profile(TIER, +1, TIER_TOP, 2, GOING_OUT, RISE_OUT, 0.0, -f0)
    if mass:
        up, low = None, [(TIER, 0.0), (TIER, TIER_TOP / 2), (TIER + GOING_OUT, TIER_TOP / 2), (TIER + GOING_OUT, 0.0)]
    for tag, prof in (("upper", up), ("lower", low))[1 if mass else 0:]:
        E.append(El(f"steps-east-{tag}", "z", [(ex + x, y) for x, y in prof], STAIR_E[0] + HZ, STAIR_E[1] + HZ, "larch", **L))
        E.append(El(f"steps-south-{tag}", "x", [(y, sz - x) for x, y in prof], STAIR_S[0] + HX, STAIR_S[1] + HX, "larch", **L))
    p = El("yellow-pipe", "y", [(0, 0), (1, 0), (1, 1)], 0, 1, "pipe-steel", bone="cantilever", region="pipe")
    na, nb = {50: (24, 6), 100: (16, 4), 200: (10, 3), 500: (6, 2)}[scale]
    p.runs = pipe_path(na, nb)
    if mass:
        p.runs = [p.runs[0], p.runs[1] + p.runs[2][1:] + p.runs[3][1:]]
    p.pipe = ([q for n, r in enumerate(p.runs) for q in r[1 if n else 0:]], PIPE_D / 2)
    E.append(p)
    e, s, w = rail_plan(nb)
    gy, gt = (UPSTAND + (COPING if detail else 0.0), PIPE_Y - PIPE_D / 2 + 0.0002), 0.05 if mass else max(0.01, FEATURE[scale] / 2)
    for tag, line, t in (("east", e[:2], 0.01), ("south-east", e[1:], gt), ("south", [e[-1], s[0]], 0.01), ("south-west", s, gt), ("west", [s[-1], w[1]], 0.01)):
        E.append(LP(f"rail-glass-{tag}", thick(line, t), *gy, "rail-glass", bone="cantilever", sheet="-" not in tag, role="glazing", glass=True))
    saddle = math.sqrt(PIPE_Y ** 2 - T_WALL ** 2) - PIPE_D / 2 + 0.02
    E.append(LB("pipe-saddle", PIPE_X - (0.075 if mass else 0.015), PIPE_X + (0.075 if mass else 0.015), UPSTAND + (COPING if detail else 0.0), GUARD if mass else saddle, PIPE_ZT, BAR_W, "steel", bone="cantilever"))
    E.append(LP("pipe-footing", box_of(FOOTING_B), FOUND, 0.0, "concrete", tone=0.6, **S))
    if detail:
        E.append(LB("pipe-wall-plate", PIPE_XW - 0.11, PIPE_XW + 0.11, PIPE_Y - 0.11, PIPE_Y + 0.11, BAR_W - T_WALL - 0.02, BAR_W - T_WALL, "steel", bone="cantilever"))
        E.append(LB("pipe-foot-plate", FOOT[0] - 0.2, FOOT[0] + 0.2, 0.0, 0.02 if fine else 0.04, FOOT[1] - 0.2, FOOT[1] + 0.2, "steel", **S))
    if fine:
        for n, z in enumerate((FOOT[1] - 0.16, FOOT[1] + 0.13)):
            E.append(LB(f"pipe-foot-bolts-{n + 1}", FOOT[0] - 0.16, FOOT[0] - 0.13, 0.02, 0.05, z, z + 0.03, "steel", rep=(2, (0.29, 0, 0)), **S))
    if detail:
        E.append(LB("heat-pump-pad", PAD_B[0], PAD_B[2], 0.0, 0.10, PAD_B[1], PAD_B[3], "concrete", tone=0.7, **S))
    E.append(LB("heat-pump-unit", HP_X[0], HP_X[1], 0.10 if detail else 0.0, 1.0 if mass else 1.05, HP_Z[0], HP_Z[1], "unit-steel", bone="site", region="heat-pump"))
    ids = [e.id for e in E]
    assert len(ids) == len(set(ids)), [i for i in ids if ids.count(i) > 1]
    return E

# ───────────────────────── projection of the scene into the drawings ─────────────────────────
VIEW_AXES = {"elevation": ("z", "x", "y", -1), "front": ("x", "z", "y", +1), "plan": ("y", "x", "z", +1)}
PROF_AXES = {"x": ("y", "z"), "y": ("z", "x"), "z": ("x", "y")}

def clip_half(poly, i, c, keep_ge):
    """✂️ Sutherland-Hodgman clip of a polygon against the half plane coordinate i >= c (or <= c)."""
    inside = (lambda p: p[i] >= c - 1e-12) if keep_ge else (lambda p: p[i] <= c + 1e-12)
    out = []
    for k in range(len(poly)):
        a, b = poly[k], poly[(k + 1) % len(poly)]
        if inside(a):
            out.append(a)
        if inside(a) != inside(b):
            t = (c - a[i]) / (b[i] - a[i])
            out.append(tuple(a[j] + t * (b[j] - a[j]) for j in range(2)))
    return out

def crossings(rings, i, c):
    """📏 The intervals of the other coordinate in which the line coordinate i = c runs inside the rings (even-odd)."""
    v = []
    for poly in rings:
        for k in range(len(poly)):
            a, b = poly[k], poly[(k + 1) % len(poly)]
            if (a[i] <= c) != (b[i] <= c):
                t = (c - a[i]) / (b[i] - a[i])
                v.append(a[1 - i] + t * (b[1 - i] - a[1 - i]))
    v.sort()
    return [(v[k], v[k + 1]) for k in range(0, len(v) - 1, 2) if v[k + 1] - v[k] > 1e-6]

def rect(x0, x1, y0, y1):
    return [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]

def thick(pts, r, b0=0.0, b1=0.0, n=8, elbow=False):
    """〰️ The outline of a polyline of half width r (mitred joins); each end is flat (a cut) or bulges by `b0`, `b1`: the half ellipse of an end face that is turned towards the viewer, or the half circle of radius r that closes a joint between two runs of one pipe."""
    P = [pts[0]]
    for p in pts[1:]:
        if math.hypot(p[0] - P[-1][0], p[1] - P[-1][1]) > 1e-4:
            P.append(p)
    if len(P) < 2:
        return None
    left, right = [], []
    for k, p in enumerate(P):
        a = P[k - 1] if k > 0 else None
        b = P[k + 1] if k < len(P) - 1 else None
        dirs = []
        for u, v in ((a, p), (p, b)):
            if u is not None and v is not None:
                L = math.hypot(v[0] - u[0], v[1] - u[1])
                dirs.append(((v[0] - u[0]) / L, (v[1] - u[1]) / L))
        if elbow and len(dirs) == 2 and dirs[0][0] * dirs[1][0] + dirs[0][1] * dirs[1][1] < 0.5:
            turn = dirs[0][0] * dirs[1][1] - dirs[0][1] * dirs[1][0]
            a0, a1 = (math.atan2(d[0], -d[1]) if turn < 0 else math.atan2(-d[0], d[1]) for d in dirs)
            a1 += (2 * math.pi if a1 < a0 and turn > 0 else -2 * math.pi if a1 > a0 and turn < 0 else 0.0)
            arc = [(p[0] + r * math.cos(a0 + (a1 - a0) * k / n), p[1] + r * math.sin(a0 + (a1 - a0) * k / n)) for k in range(n + 1)]
            hx, hy = dirs[1][0] - dirs[0][0], dirs[1][1] - dirs[0][1]
            hl = math.hypot(hx, hy)
            inner = (p[0] + hx / hl * r * 2 / hl, p[1] + hy / hl * r * 2 / hl)
            left.extend(arc if turn < 0 else [inner]); right.extend([inner] if turn < 0 else arc)
            continue
        nx = sum(-d[1] for d in dirs); ny = sum(d[0] for d in dirs)
        L = math.hypot(nx, ny)
        if L < 1e-9:
            nx, ny, L = -dirs[0][1], dirs[0][0], 1.0
        nx, ny = nx / L, ny / L
        m = r / max(0.3, nx * -dirs[0][1] + ny * dirs[0][0])
        left.append((p[0] + nx * m, p[1] + ny * m)); right.append((p[0] - nx * m, p[1] - ny * m))
    def cap(c, o, g, bulge):
        L = math.hypot(g[0] - o[0], g[1] - o[1])
        t = ((g[0] - o[0]) / L, (g[1] - o[1]) / L)
        return [(c[0] - t[1] * r * math.cos(math.pi * k / n) + t[0] * bulge * math.sin(math.pi * k / n), c[1] + t[0] * r * math.cos(math.pi * k / n) + t[1] * bulge * math.sin(math.pi * k / n)) for k in range(1, n)] if bulge > 1e-6 else []
    return left + cap(P[-1], P[-2], P[-1], b1) + right[::-1] + cap(P[0], P[1], P[0], b0)

def inside(pt, poly):
    x, y = pt
    c = False
    for k in range(len(poly)):
        a, b = poly[k], poly[(k + 1) % len(poly)]
        if (a[1] > y) != (b[1] > y) and x < a[0] + (y - a[1]) * (b[0] - a[0]) / (b[1] - a[1]):
            c = not c
    return c

def refine(values, step):
    """🪜 Sorted breakpoints with further ones in between so that no gap is wider than the step."""
    out = []
    for a, b in zip(values, values[1:]):
        n = max(1, math.ceil((b - a) / step))
        out.extend(a + (b - a) * k / n for k in range(n))
    return out + values[-1:]

SHELL = ("concrete", "insulation", "render", "screed", "roof-finish", "paving", "coping")   # materials of the cut envelope that share one heavy outline

def poche(pieces):
    """⬛ The cut pieces of one material and bone as one closed figure: the rectangles a section plane cuts out of walls, slabs and layers are united, so the poché of a material has no seam where two parts meet."""
    out, groups = [], {}
    for p in pieces:
        xs, ys = sorted({round(q[0], 6) for q in p["pts"]}), sorted({round(q[1], 6) for q in p["pts"]})
        if p["cut"] and len(p["pts"]) == 4 and len(xs) == 2 and len(ys) == 2 and not p["holes"] and p["el"].pipe is None and not p["el"].glass:
            groups.setdefault((p["el"].mat, p["el"].bone), []).append((p, (xs[0], ys[0], xs[1], ys[1])))
        else:
            out.append(p)
    shell = [b for (mat, bone), ps in groups.items() if mat in SHELL for p, b in ps if p["el"].role != "ground"]
    for (mat, bone), ps in groups.items():
        for n, (outer, holes) in enumerate(rings_of([b for _, b in ps])):
            own = [p for p, b in ps if inside(((b[0] + b[2]) / 2, (b[1] + b[3]) / 2), outer)]
            out.append({"el": own[0]["el"], "pts": outer, "holes": holes, "cut": True, "key": own[0]["key"], "tag": f"cut-{mat}-{bone}-{n + 1}", "shell": mat in SHELL and own[0]["el"].role != "ground"})
    return out, rings_of(shell) if shell else []

def project(E, view, facing="forward", cut=None, ground_cut=False, every_region=False, shell=None):
    """🎞️ The parts of a scene as painted pieces of one drawing, far to near: dicts with el, pts, holes, cut, key, tag; `shell` receives the outlines of the cut envelope."""
    d, ax, ay, sign = VIEW_AXES[view]
    if facing == "reverse":
        sign = -sign
    keep_ge = sign < 0
    pieces = []
    for e0 in E:
        for e in e0.copies():
            k = getattr(e, "k", None)
            tag = e.id if k is None else f"{e.id}-{k + 1}"
            if e0.pipe is not None:
                r = e0.pipe[1]
                for n, run in enumerate(e0.runs):
                    idx = "xyz".index(d)
                    parts, cur = [], []
                    for a, b in zip(run, run[1:]):
                        ia = cut is None or (a[idx] >= cut if keep_ge else a[idx] <= cut)
                        ib = cut is None or (b[idx] >= cut if keep_ge else b[idx] <= cut)
                        if ia and ib:
                            cur = cur or [a]
                            cur.append(b)
                        else:
                            if ia != ib:
                                t = (cut - a[idx]) / (b[idx] - a[idx])
                                m = tuple(a[j] + t * (b[j] - a[j]) for j in range(3))
                                cur = (cur or [a]) + [m] if ia else [m, b]
                                mm = ("xyz".index(ax), "xyz".index(ay))
                                c8 = [(m[mm[0]] + r * math.cos(math.radians(22.5 + 45 * q)), m[mm[1]] + r * math.sin(math.radians(22.5 + 45 * q))) for q in range(8)]
                                pieces.append({"el": e0, "pts": c8, "holes": [], "cut": True, "key": 1e9, "tag": f"{tag}-cut-{sum(1 for q in pieces if q['el'] is e0 and q['cut']) + 1}"})
                                if ia:
                                    parts.append(cur); cur = []
                            elif cur:
                                parts.append(cur); cur = []
                    if cur:
                        parts.append(cur)
                    for m, part in enumerate(parts):
                        mm = ("xyz".index(ax), "xyz".index(ay))
                        towards = lambda a, b: r * abs(b[idx] - a[idx]) / math.dist(a, b)
                        b0 = 0.0 if part[0] is not run[0] else r if n else towards(part[0], part[1])
                        b1 = 0.0 if part[-1] is not run[-1] else r if n < len(e0.runs) - 1 else towards(part[-2], part[-1])
                        pl = thick([(p[mm[0]], p[mm[1]]) for p in part], r, b0, b1, elbow=True)
                        if pl is None:
                            c0 = part[0]
                            pl = [(c0[mm[0]] + r * math.cos(math.radians(22.5 + 45 * q)), c0[mm[1]] + r * math.sin(math.radians(22.5 + 45 * q))) for q in range(8)]
                        near = (max if sign > 0 else min)(p[idx] for p in part)
                        pieces.append({"el": e0, "pts": pl, "holes": [], "cut": False, "key": sign * near, "tag": f"{tag}-run-{n + 1}" + (f"-{m + 1}" if len(parts) > 1 else "")})
                continue
            b = e.box()
            lo, hi = b[d]
            straddle = False
            if cut is not None:
                if keep_ge:
                    if hi <= cut + 1e-9:
                        continue
                    straddle = lo < cut - 1e-9
                else:
                    if lo >= cut - 1e-9:
                        continue
                    straddle = hi > cut + 1e-9
            if straddle and getattr(e0, "furn", False):
                continue
            near = cut if straddle else (hi if sign > 0 else lo)
            key = sign * near
            cut_key = key
            far = e.glass and (e.sheet or e.mat == "rail-glass") and not getattr(e0, "clear", False)
            if far:
                key = -1e9 + 1
            names = PROF_AXES[e.axis]
            if e.axis == d:
                m = (names.index(ax), names.index(ay))
                f = lambda ring: [(q[m[0]], q[m[1]]) for q in ring]
                pieces.append({"el": e, "pts": f(e.prof), "holes": [f(h) for h in e.holes], "cut": straddle, "key": cut_key if straddle else key, "tag": tag})
            else:
                i = names.index(d)
                o = names[1 - i]
                poly = clip_half(e.prof, i, cut, keep_ge) if straddle else e.prof
                if (far or getattr(e, "whole", False)) and len(poly) >= 3:
                    poly = rect(min(q[0] for q in poly), max(q[0] for q in poly), min(q[1] for q in poly), max(q[1] for q in poly))
                if len(poly) >= 3:
                    stops = sorted({round(q[1 - i], 9) for q in poly})
                    bands = []
                    for oa, ob in zip(stops, stops[1:]):
                        mid = (oa + ob) / 2
                        hits = [qa[i] + (mid - qa[1 - i]) * (qb[i] - qa[i]) / (qb[1 - i] - qa[1 - i]) for qa, qb in zip(poly, poly[1:] + poly[:1]) if (qa[1 - i] > mid) != (qb[1 - i] > mid)]
                        if not hits:
                            continue
                        near_band = round(max(hits) if sign > 0 else min(hits), 6)
                        if bands and abs(bands[-1][2] - near_band) < 1e-6 and abs(bands[-1][1] - oa) < 1e-9:
                            bands[-1][1] = ob
                        else:
                            bands.append([oa, ob, near_band])
                    for n, (oa, ob, near_band) in enumerate(bands):
                        R = rect(oa, ob, e.a0, e.a1) if o == ax else rect(e.a0, e.a1, oa, ob)
                        pieces.append({"el": e, "pts": R, "holes": [], "cut": False, "key": -1e9 + 1 if far else sign * near_band - (1e-6 if straddle else 0), "tag": tag if len(bands) == 1 else f"{tag}-face-{n + 1}"})
                if straddle:
                    for n, (u0, u1) in enumerate(crossings([e.prof] + e.holes, i, cut)):
                        R = rect(u0, u1, e.a0, e.a1) if o == ax else rect(e.a0, e.a1, u0, u1)
                        pieces.append({"el": e, "pts": R, "holes": [], "cut": True, "key": cut_key, "tag": f"{tag}-cut-{n + 1}"})
    pieces, outline = poche(pieces)
    if shell is not None:
        shell.extend(outline)
    if ground_cut:
        for p in pieces:
            if p["el"].role == "ground" and view != "plan":
                p["cut"] = True
    pieces.sort(key=lambda p: p["key"])
    def bbox(pts):
        return (min(q[0] for q in pts), min(q[1] for q in pts), max(q[0] for q in pts), max(q[1] for q in pts))
    boxes = [bbox(p["pts"]) for p in pieces]
    opaque = [not (p["el"].glass and p["el"].sheet) for p in pieces]
    keep = []
    for n, p in enumerate(pieces):
        x0, y0, x1, y1 = boxes[n]
        hidden = True
        cand = [m for m in range(n + 1, len(pieces)) if opaque[m] and pieces[m]["key"] > p["key"] + 1e-9 and boxes[m][0] < x1 and boxes[m][2] > x0 and boxes[m][1] < y1 and boxes[m][3] > y0]
        if not cand:
            hidden = False
        else:
            cand.sort(key=lambda m: -(boxes[m][2] - boxes[m][0]) * (boxes[m][3] - boxes[m][1]))
            xs = sorted({x0, x1} | {v for m in cand for v in (boxes[m][0], boxes[m][2]) if x0 < v < x1})
            ys = sorted({y0, y1} | {v for m in cand for v in (boxes[m][1], boxes[m][3]) if y0 < v < y1})
            if len(p["pts"]) != 4 or any(len(pieces[m]["pts"]) != 4 or pieces[m]["holes"] for m in cand):
                xs = refine(xs, 0.05)
                ys = refine(ys, 0.05)
            for xa, xb in zip(xs, xs[1:]):
                for ya, yb in zip(ys, ys[1:]):
                    pt = ((xa + xb) / 2, (ya + yb) / 2)
                    if len(p["pts"]) != 4 and not inside(pt, p["pts"]):
                        continue
                    if not any(boxes[m][0] <= pt[0] <= boxes[m][2] and boxes[m][1] <= pt[1] <= boxes[m][3] and inside(pt, pieces[m]["pts"]) and not any(inside(pt, h) for h in pieces[m]["holes"]) for m in cand):
                        hidden = False
                        break
                if not hidden:
                    break
        if not hidden:
            keep.append(p)
        p["hidden"] = hidden
    if every_region:
        drawn = {p["el"].region for p in keep}
        for region in sorted({p["el"].region for p in pieces if p["el"].region} - drawn):
            keep.append(max((p for p in pieces if p["el"].region == region), key=lambda p: p["key"]))
        keep.sort(key=lambda p: p["key"])
    return keep

CUT_PEN = {50: 0.5, 100: 0.35, 200: 0.25, 500: 0.18}
FINE = ("deck-", "tier-", "steps-", "coping-", "furn-", "cap-", "pipe-foot-bolts")   # parts drawn with the fine pen: boards, treads, sheet metal

def shapes_of(pieces, view, scale, prefix="", regions=True):
    """✏️ The shapes of painted pieces in the frame of their bone (side elevation: bone-local; front and plan: rest coordinates): a cut part carries the hatch of its material up to 1:100 and is solid black from 1:200 on, a partition stays white, a piece with a `pen` is stroked with it."""
    out = []
    for n, p in enumerate(pieces):
        e = p["el"]
        ox, oy, _ = BONES[e.bone] if view == "elevation" else (0.0, 0.0, 0.0)
        s = {"id": prefix + p["tag"], "bone": e.bone, "role": "glazing" if (e.glass and not p["cut"]) else "detail" if e.id.startswith(FINE) and not p["cut"] else "body", "z": n + 1, "filled": True, "tone": e.tone}
        if e.region and (regions or not (p["cut"] or e.id in ("terrain-paving", "terrain-gravel"))):
            s["region"] = e.region
        s["material"] = e.mat
        if getattr(e, "clear", False) and not p["cut"]:
            s["filled"] = False
        if p.get("pen") and s["role"] == "body" and not p["cut"]:
            s["penMm"] = p["pen"]
        if p["cut"]:
            ground = e.role == "ground"
            s["cut"] = True
            s["penMm"] = PENS[scale]["detail"] if p.get("shell") else PENS[scale]["body"] if e.mat == "gypsum" else CUT_PEN[scale]
            h = HATCH_OF.get(e.mat) or ("insulation" if scale == 100 and e.id.endswith("-insulation") else None)
            if h and scale != 500 and (ground or scale < 200):
                s["hatch"] = h
            s["tone"] = 0.97 if ground or scale < 200 and (h or e.mat == "gypsum") else 0.1 if scale >= 200 else min(e.tone, 0.45)
            if e.glass:
                s["role"] = "body"
                s["penMm"] = PENS[scale]["detail"]
        pts = [(r5(x - ox), r5(y - oy)) for x, y in p["pts"]]
        xs = sorted(set(q[0] for q in pts)); ys = sorted(set(q[1] for q in pts))
        if len(pts) == 4 and len(xs) == 2 and len(ys) == 2 and not p["holes"]:
            least = 0.0002 * scale if scale >= 200 and not regions else 0.0
            x, y, w, h = xs[0], ys[0], xs[1] - xs[0], ys[1] - ys[0]
            if w < least:
                x, w = x - (least - w) / 2, least
            if h < least:
                y, h = y - (least - h) / 2, least
            s.update({"kind": "rect", "x": r5(x), "y": r5(y), "w": r5(w), "h": r5(h)})
        elif p["holes"]:
            d = ""
            for ring in [pts] + [[(r5(x - ox), r5(y - oy)) for x, y in h] for h in p["holes"]]:
                d += "M " + " L ".join(f"{x} {y}" for x, y in ring) + " Z "
            s.update({"kind": "path", "d": d.strip()})
        else:
            s.update({"kind": "poly", "points": [list(q) for q in pts], "closed": True})
        if e.glass and not e.sheet and not p["cut"]:
            back = {**s, "id": s["id"] + "-interior", "role": "body", "tone": 0.3}
            if e.bone in ("slider", "loggia-slider"):
                hx, hy, _ = BONES["house"] if view == "elevation" else (0.0, 0.0, 0.0)
                rest = [(r5(x - hx), r5(y - hy)) for x, y in p["pts"]]
                back.update({"bone": "house", "kind": "poly", "points": [list(q) for q in rest], "closed": True})
                for k in ("x", "y", "w", "h", "d"):
                    back.pop(k, None)
            out.append(back)
        out.append(s)
    for n, s in enumerate(out):
        s["z"] = n + 1
    return out

def shell_shapes(rings, scale, z):
    """⬛ The closed heavy outline of the cut envelope: walls, slabs and their layers as one figure per connected piece."""
    out = []
    for n, (outer, holes) in enumerate(rings):
        d = " ".join("M " + " L ".join(f"{r5(x)} {r5(y)}" for x, y in ring) + " Z" for ring in [outer] + holes)
        out.append({"id": f"cut-outline-{n + 1}", "bone": "site", "role": "body", "z": z + n, "filled": False, "tone": 0.1, "kind": "path", "d": d, "penMm": CUT_PEN[scale]})
    return out

# ───────────────────────── annotations of the architectural drawings (world metres, bone site) ─────────────────────────
def W(lx, lz):
    return (lx + HX, lz + HZ)

def ann(id, pts, role="texture", closed=False, filled=False, tone=0.1, pen=None, z=9000, material=None):
    s = {"id": id, "bone": "site", "role": role, "z": z, "filled": filled, "tone": tone, "kind": "poly", "points": [[r5(x), r5(y)] for x, y in pts], "closed": closed}
    if pen is not None:
        s["penMm"] = pen
    if material:
        s["material"] = material
    return s

def path(id, d, role="texture", pen=None, z=9000):
    s = {"id": id, "bone": "site", "role": role, "z": z, "filled": False, "tone": 0.1, "kind": "path", "d": d}
    if pen:
        s["penMm"] = pen
    return s

def ring(id, cx, cy, rx, ry, z=8001):
    return {"id": id, "bone": "site", "role": "texture", "z": z, "filled": False, "tone": 0.1, "kind": "ellipse", "cx": r5(cx), "cy": r5(cy), "rx": r5(rx), "ry": r5(ry)}

def dashed(id, pts, dash=0.2, gap=0.12, z=8300):
    """➖ A dashed polyline as one path: what lies above the cut plane of a floor plan."""
    d = []
    for (ax, ay), (bx, by) in zip(pts, pts[1:]):
        L = math.hypot(bx - ax, by - ay)
        n = max(1, round((L + gap) / (dash + gap)))
        step = (L + gap) / n
        for k in range(n):
            t0, t1 = k * step / L, min(1.0, (k * step + step - gap) / L)
            d.append(f"M {r5(ax + (bx - ax) * t0)} {r5(ay + (by - ay) * t0)} L {r5(ax + (bx - ax) * t1)} {r5(ay + (by - ay) * t1)}")
    return path(id, " ".join(d), z=z)

def arc(cx, cy, r, a0, a1, n=8):
    return [(cx + r * math.cos(math.radians(a0 + (a1 - a0) * k / n)), cy + r * math.sin(math.radians(a0 + (a1 - a0) * k / n))) for k in range(n + 1)]

def label(id, en, de, x, y, size, anchor="middle", weight=None, turn=0):
    """🔤 A text of the drawing in both languages: anchor (x, y) on the baseline in metres, size is the paper height in millimetres, turn the counter-clockwise rotation about the anchor in degrees."""
    t = {"kind": "text", "id": id, "x": r5(x), "y": r5(y), "text": T(en, de), "sizeMm": size, "anchor": anchor}
    if weight:
        t["weight"] = weight
    if turn:
        t["rotationDeg"] = turn
    return t

def figure(v, signed=False):
    """🔢 A length or level in metres with two decimals as text of both languages (decimal point, decimal comma; a level carries its sign, the minus is the true minus sign)."""
    en = ("±0.00" if signed and abs(v) < 5e-3 else f"{v:+.2f}" if signed else f"{v:.2f}").replace("-", "−")
    return en, en.replace(".", ",")

NAME_EN, NAME_DE = "Garden Veranda House", "Gartenhaus mit Veranda"
NAME_MM, YARD_MM, FIG_MM = 2.5, 2.2, 1.8   # paper heights of the lettering: room names; terrace and garden names; areas, dimension figures and levels
NORTH_MM, TICK_MM, CHAIN_FIRST_MM, CHAIN_PITCH_MM = 8.0, 1.5, 10.0, 7.0
SECTION_A_Z = HZ + 3.0     # longitudinal section through hall, kitchen, dining, living and loggia (world z)
SECTION_B_X = HX + 8.5     # cross section through kitchen, roof stair and veranda (world x)
SECTION_C_X = HX + 15.85   # cross section through the cantilever with its tiny windows, the roof terrace and the pipe handrail (world x)
SECTION_D_Z = HZ - 4.0     # cross section of the night wing through a child's room, the corridor and the veranda (world z)
BUILT = (HP_X[0] - 0.1, -WING_L - TIER - 2 * GOING_OUT, BAR_L, FOOTING_B[3])   # the outermost drawn elements of a plan: lx0, lz0, lx1, lz1
AROUND = 3.0               # garden shown around them in a floor plan

def mm(scale, v):
    return v * scale / 1000

def door_geometry(d):
    """🚪 Hinge, closed end and open tip of a hinged door in house-local metres."""
    id, kind, a, b, axis, c, p0, p1, hinge, into = d[:10]
    h, e = (p0, p1) if hinge == "start" else (p1, p0)
    o = ROOM[into][6]
    side = 1 if sum(q[1 if axis == "x" else 0] for q in o) / len(o) > c else -1
    w, f = abs(p1 - p0), c + side * (T_WALL if d[11] is None else T_PART) / 2
    return ((h, f), (e, f), (h, f + side * w)) if axis == "x" else ((f, h), (f, e), (f + side * w, h))

FIXTURE_MAT = {"toilet": "ceramic", "basin": "ceramic", "bath": "ceramic", "shower": "ceramic", "washer": "unit-steel", "heat-pump": "unit-steel", "tank": "unit-steel", "sofa": "textile", "armchair": "textile"}

def fixture_shapes(f, scale):
    """🛋️ One piece of furniture or one fitting in the floor plan, in the thinnest pen: its outline in its material and, down to 1:100, the symbol of its kind (pillows, backs, bowls, hobs)."""
    id, kind, room, x0, x1, z0, z1 = f
    a, b = W(x0, z0), W(x1, z1)
    out = [ann(f"fixture-{id}", [a, (b[0], a[1]), b, (a[0], b[1])], closed=True, filled=True, tone=0.97, z=8000, material=FIXTURE_MAT.get(kind, "oak"))]
    if scale > 100:
        return out
    lx, lz = x1 - x0, z1 - z0
    along_x = lx >= lz
    def at(u, v):
        return (a[0] + u, a[1] + v) if along_x else (a[0] + v, a[1] + u)
    L, S = max(lx, lz), min(lx, lz)
    box = lambda n, u0, u1, v0, v1: ann(f"fixture-{id}-{n}", [at(u0, v0), at(u1, v0), at(u1, v1), at(u0, v1)], closed=True, z=8001)
    line = lambda n, u0, v0, u1, v1: ann(f"fixture-{id}-{n}", [at(u0, v0), at(u1, v1)], z=8001)
    oval = lambda n, u, v, ru, rv: ring(f"fixture-{id}-{n}", *at(u, v), *((ru, rv) if along_x else (rv, ru)))
    if kind == "bed":
        out += [box(f"pillow-{k + 1}", 0.08, 0.5, 0.08 + k * S / 2, (S / 2 if S >= 1.4 else S) - 0.08 + k * S / 2) for k in range(2 if S >= 1.4 else 1)] + [line("cover", 0.65, 0, 0.65, S)]
    elif kind in ("wardrobe", "shelf"):
        out += [line("rail", 0, S / 2, L, S / 2)] if kind == "wardrobe" else [line("diagonal", 0, 0, L, S)]
    elif kind in ("sofa", "armchair", "bench", "chair"):
        q = back_of(f)
        out.append(ann(f"fixture-{id}-back", [W(q[0], q[2]), W(q[1], q[2]), W(q[1], q[3]), W(q[0], q[3])], closed=True, z=8001))
    elif kind == "kitchen-run":
        out += [box("sink", 1.0, 1.55, 0.1, S - 0.1), oval("sink-bowl", 1.275, S / 2, 0.2, 0.15)] if L > 3 else [line("tall-1", 0, 0, L, S), line("tall-2", 0, S, L, 0)]
    elif kind == "island":
        out += [oval(f"hob-{k + 1}", 0.55 + 0.4 * (k % 2), 0.28 + 0.34 * (k // 2), 0.11, 0.11) for k in range(4)]
    elif kind == "toilet":
        out += [box("cistern", 0, 0.16, 0, S), oval("bowl", 0.16 + (L - 0.16) / 2, S / 2, (L - 0.16) / 2 - 0.02, S / 2 - 0.04)]
    elif kind == "basin":
        out += [oval(f"bowl-{k + 1}", L / 4 + k * L / 2 if L >= 1.0 else L / 2, S / 2, min(0.2, L / 2 - 0.05), min(0.16, S / 2 - 0.05)) for k in range(2 if L >= 1.0 else 1)]
    elif kind == "bath":
        out += [box("tub", 0.07, L - 0.07, 0.07, S - 0.07), oval("drain", 0.3, S / 2, 0.03, 0.03)]
    elif kind == "shower":
        out += [line("fall-1", 0, 0, L, S), line("fall-2", 0, S, L, 0), oval("drain", L / 2, S / 2, 0.05, 0.05)]
    elif kind in ("washer", "tank"):
        out += [oval("drum", L / 2, S / 2, min(L, S) / 2 - 0.08, min(L, S) / 2 - 0.08)]
    elif kind == "heat-pump":
        out += [line("unit-1", 0, 0, L, S), line("unit-2", 0, S, L, 0)]
    return out

def chain(id, axis, at, stops, scale, avoid=(), reverse=False, out_sign=1):
    """📏 A dimension chain: base line, 45 degree ticks of 1.5 mm at the stops and the lengths in metres along each field, 1.8 mm high, on the side of the line away from the house (out_sign: +1 towards +z or +x, -1 the other way; vertical figures are turned by 90 degrees, and placed for the mirrored paper of a reverse drawing with reverse); a figure wider than its field stands on the other side of the line, a figure steps aside of the section lines listed in avoid without leaving its field."""
    out = []
    ordered = sorted(set(round(s, 4) for s in stops))
    h, t, off = mm(scale, FIG_MM), mm(scale, TICK_MM) * 0.354, mm(scale, 0.7)
    flip = False
    for n, (p, q) in enumerate(zip(ordered, ordered[1:])):
        en, de = figure(q - p)
        width = len(en) * 0.6 * h
        half = width / 2 + mm(scale, 0.6)
        mid = (p + q) / 2
        for cut in avoid:
            if abs(mid - cut) < half:
                gap = width + mm(scale, 0.8)
                mid = cut - half if cut - 2 * half > p else cut + half if cut + 2 * half < q else (p + cut) / 2 if cut - p >= max(gap, q - cut) else (cut + q) / 2 if q - cut >= gap else mid
        narrow = q - p < width + mm(scale, 1.2)
        flip = narrow and not flip
        side = -out_sign if flip else out_sign
        if axis == "x":
            out.append(label(f"{id}-figure-{n + 1}", en, de, mid, at + (off if side > 0 else -off - h), FIG_MM))
        else:
            left = (side < 0) != reverse
            out.append(label(f"{id}-figure-{n + 1}", en, de, at - off if left else at + off + h, mid, FIG_MM, turn=90))
    a, b = min(stops), max(stops)
    out.append(ann(f"{id}-line", [(a, at), (b, at)] if axis == "x" else [(at, a), (at, b)]))
    e = mm(scale, 1.2)
    for n, s in enumerate(ordered):
        out.append(ann(f"{id}-tick-{n + 1}", [(s - t, at - t), (s + t, at + t)] if axis == "x" else [(at - t, s - t), (at + t, s + t)], pen=0.25))
        out.append(ann(f"{id}-ext-{n + 1}", [(s, at - e), (s, at + e)] if axis == "x" else [(at - e, s), (at + e, s)]))
    return out

def plate(id, x, y, w, h):
    """⬜ A text mask that keeps the lines of a texture clear of a text centred on (x, y): filled in the paper tone, never stroked."""
    return [{**ann(id, [(x - w / 2, y - h / 2), (x + w / 2, y - h / 2), (x + w / 2, y + h / 2), (x - w / 2, y + h / 2)], role="texture", closed=True, filled=True, tone=0.97, z=8050), "mask": True}]

def north_arrow(cx, cz, scale):
    """🧭 The north arrow, the same on every sheet: a circle of 8 mm, one dart-shaped needle through its centre with its west half filled, and the letter N outside the circle at the tip."""
    r = mm(scale, NORTH_MM / 2)
    tip, notch, barb, w = (cx, cz + r), (cx, cz - 0.55 * r), cz - 0.85 * r, 0.5 * r
    return [ring("north-circle", cx, cz, r, r, z=9000), ann("north-needle", [tip, (cx + w, barb), notch, (cx - w, barb)], closed=True, pen=0.13), ann("north-half", [tip, (cx - w, barb), notch], closed=True, filled=True, tone=0.1, pen=0.13, z=9001),
            label("north-letter", "N", "N", cx, cz + r + mm(scale, 1.0), NAME_MM)]

def walking(id, scale, a, b, text=True, z=8202):
    """🚶 The walking line of a stair: from a dot at the lowest riser at a to an arrow at the highest riser at b, always pointing up, with "up" at the dot."""
    L = math.hypot(b[0] - a[0], b[1] - a[1])
    u = ((b[0] - a[0]) / L, (b[1] - a[1]) / L)
    hd, hw = mm(scale, 2.0), mm(scale, 0.6)
    out = [ann(f"{id}-line", [a, b], z=z), ann(f"{id}-head", [b, (b[0] - hd * u[0] - hw * u[1], b[1] - hd * u[1] + hw * u[0]), (b[0] - hd * u[0] + hw * u[1], b[1] - hd * u[1] - hw * u[0])], closed=True, filled=True, tone=0.1, z=z),
           ann(f"{id}-start", arc(*a, mm(scale, 0.5), 0, 360, 8), closed=True, filled=True, tone=0.1, z=z)]
    if text and scale <= 100:
        n = (-u[1], u[0])
        out.append(label(f"{id}-up", "up", "auf", a[0] + n[0] * mm(scale, 3.2) + u[0] * mm(scale, 2.5), a[1] + n[1] * mm(scale, 3.2) + u[1] * mm(scale, 2.5) - mm(scale, 0.9), FIG_MM))
    return out

def slide_arrow(id, scale, a, b):
    L = math.hypot(b[0] - a[0], b[1] - a[1])
    u = ((b[0] - a[0]) / L, (b[1] - a[1]) / L)
    hd, hw = mm(scale, 2.0), mm(scale, 0.6)
    return [ann(f"{id}-line", [a, b], z=8203), ann(f"{id}-head", [b, (b[0] - hd * u[0] - hw * u[1], b[1] - hd * u[1] + hw * u[0]), (b[0] - hd * u[0] + hw * u[1], b[1] - hd * u[1] - hw * u[0])], closed=True, filled=True, tone=0.1, z=8203)]

def stair_plan(scale, cut):
    """🪜 The stairs in a plan. The roof stair: below the cut plane of the floor plan in full lines up to its one break line, above it dashed, seen whole in the roof plan, with its glass guard, the handrail on the wall and the walking line; the steps of the entrance and of the veranda with their walking lines."""
    out = []
    z0, z1, z2 = BAR_W, BAR_W + STAIR_W, BAR_W + STAIR_W + STAIR_B
    zm = (z0 + z1) / 2
    step = 2 if scale == 200 else 1
    if cut:
        k_cut = math.ceil((FFL + 1.0 - DECK_TOP) / RISE)
        xb = STAIR_X0 + (k_cut - 0.5) * GOING
        for k in range(0, k_cut, step):
            out.append(ann(f"stair-riser-{k + 1}", [W(STAIR_X0 + k * GOING, z0), W(STAIR_X0 + k * GOING, z1)], z=8200))
        out.append(ann("stair-guard", [W(xb + 0.1, z1), W(STAIR_X0, z1), W(STAIR_X0, z2), W(xb + 0.11, z2)], role="detail", z=8200))
        out.append(ann("stair-handrail", [W(STAIR_X0, z0 + 0.05), W(xb - 0.1, z0 + 0.05)], z=8200))
        out.append(ann("stair-break", [W(xb - 0.1, z0), W(xb + 0.1, z2)], pen=0.25, z=8201))
        if scale <= 100:
            for k in range(k_cut + 1, N_RISE):
                out.append(dashed(f"stair-riser-{k + 1}", [W(STAIR_X0 + k * GOING, z0), W(STAIR_X0 + k * GOING, z1)], z=8200))
        out.append(dashed("stair-above", [W(xb + 0.3, z1), W(STAIR_X2, z1), W(STAIR_X2, z0)], z=8200))
        out.append(dashed("canopy-above", [W(CANOPY[0], BAR_W), W(CANOPY[0], PODIUM[3]), W(CANOPY[1], PODIUM[3]), W(CANOPY[1], BAR_W)], z=8200))
        zc = PIPE_ZT + math.sqrt(PIPE_Y ** 2 - (FFL + 1.0) ** 2)
        for n, dx in enumerate((-PIPE_D / 2, PIPE_D / 2)):
            out.append(dashed(f"pipe-above-{n + 1}", [W(PIPE_X + dx, BAR_W), W(PIPE_X + dx, zc)], z=8200))
    out += walking("stair-walk", scale, W(STAIR_X0, zm), W(STAIR_X1, zm))
    out += walking("entrance-walk", scale, W((PODIUM[0] + PODIUM[1]) / 2, PODIUM[3] + STEPS_OUT), W((PODIUM[0] + PODIUM[1]) / 2, PODIUM[3]))
    out += walking("steps-east-walk", scale, W(CX + TIER + 2 * GOING_OUT, sum(STAIR_E) / 2), W(CX + BOARD_T, sum(STAIR_E) / 2), text=False)
    out += walking("steps-south-walk", scale, W(sum(STAIR_S) / 2, -WING_L - TIER - 2 * GOING_OUT), W(sum(STAIR_S) / 2, -WING_L - BOARD_T), text=False)
    return out

X_AXES = [0.0, XH - T_PART / 2, XE + T_PART / 2, GLASS_X, BAR_L]                                      # outer faces and partition axes across the bar
Z_AXES = [-WING_L, ZM + T_PART / 2, -5.70, -2.68, 0.34, 3.24, BAR_W]                                  # and along the west side

def margins(scale):
    """📐 Where the outer annotations of a plan stand: three chains per side, the first 10 mm from the outermost drawn element and 7 mm apart (west x, south z, east x, north z), and the centre of the north arrow at the top right of the sheet."""
    at = lambda base, sign: [base + sign * mm(scale, CHAIN_FIRST_MM + n * CHAIN_PITCH_MM) for n in range(3)]
    w, s, e, n = at(HX + BUILT[0], -1), at(HZ + BUILT[1], -1), at(HX + BUILT[2], 1), at(HZ + BUILT[3], 1)
    return w, s, e, n, (e[2] - mm(scale, NORTH_MM / 2), n[2] + mm(scale, NORTH_MM))

def plan_chains(scale, floor):
    """📐 The dimension chains of a plan: openings, then partition axes, then the overall sizes, north and west; openings and overall sizes south and east (openings and partitions in the floor plans down to 1:100, the two outer chains north and west at 1:200)."""
    out, cuts_x, cuts_z = [], (SECTION_B_X, SECTION_C_X), (SECTION_A_Z, SECTION_D_Z)
    wx = lambda v: [HX + q for q in v]
    wz = lambda v: [HZ + q for q in v]
    of = lambda run: [v for o in OPENINGS[run] for v in o[:2]]
    w, s, e, n, _ = margins(scale)
    fine = floor and scale <= 100
    rows_n = [wx([0, BAR_L] + of("n-bar")), wx(X_AXES), wx([0, WING_W, CX, BAR_L])] if fine else [wx(X_AXES), wx([0, WING_W, CX, BAR_L])] if floor else [wx([0, WING_W, TW, CX, BAR_L])]
    rows_w = [wz([-WING_L, BAR_W] + of("w")), wz(Z_AXES), wz([-WING_L, 0, BAR_W])] if fine else [wz(Z_AXES), wz([-WING_L, 0, BAR_W])] if floor else [wz([-WING_L, 0, BAR_W])]
    for k, stops in enumerate(rows_n):
        out += chain(f"dim-north-{k + 1}", "x", n[k], stops, scale, avoid=cuts_x)
    for k, stops in enumerate(rows_w):
        out += chain(f"dim-west-{k + 1}", "z", w[k], stops, scale, avoid=cuts_z, out_sign=-1)
    if fine:
        out += chain("dim-south-1", "x", s[0], wx([0, WING_W, BAR_L, SLIDER_SPLIT, CX, GLASS_X] + of("s-wing") + [v for o in OPENINGS["s-bar"][:1] for v in o[:2]]), scale, avoid=cuts_x, out_sign=-1)
        out += chain("dim-south-2", "x", s[1], wx([0, WING_W, WING_W + DECK_W, CX, BAR_L]), scale, avoid=cuts_x, out_sign=-1)
        out += chain("dim-east-1", "z", e[0], wz([-WING_L, 0, T_WALL, BAR_W - T_WALL, BAR_W] + of("e-wing")), scale, avoid=cuts_z)
        out += chain("dim-east-2", "z", e[1], wz([-WING_L, -DECK_W, 0, BAR_W]), scale, avoid=cuts_z)
    return out

def plan_level(id, scale, x, z, y):
    """🔻 The level mark of a plan: a small triangle standing on its tip with the height above the finished floor beside it."""
    u = mm(scale, 1.0)
    return [ann(f"{id}-tri", [(x - 1.2 * u, z + 1.8 * u), (x, z), (x + 1.2 * u, z + 1.8 * u)], closed=True, pen=0.13, z=8204), label(f"{id}-figure", *figure(y - FFL, True), x + 2.0 * u, z, FIG_MM, "start")]

def frame_masks(scale):
    """⬜ Four paper masks over the edge of the cropped garden, so that the surroundings of a plan end without a frame line."""
    w = mm(scale, 6.0)
    x0, z0, x1, z1 = (HX + BUILT[0] - AROUND, HZ + BUILT[1] - AROUND, HX + BUILT[2] + AROUND, HZ + min(BUILT[3] + AROUND, PLOT_L[3]))
    bands = {"west": (x0 - w, x0 + w / 3, z0 - w, z1 + w), "east": (x1 - w / 3, x1 + w, z0 - w, z1 + w), "south": (x0 - w, x1 + w, z0 - w, z0 + w / 3), "north": (x0 - w, x1 + w, z1 - w / 3, z1 + w)}
    return [{**ann(f"garden-edge-mask-{name}", [(b[0], b[2]), (b[1], b[2]), (b[1], b[3]), (b[0], b[3])], role="detail", closed=True, filled=True, tone=1.0, z=7990), "mask": True} for name, b in bands.items()]

def room_labels(scale):
    """🔤 Room names (2.5 mm) with the area (1.8 mm) directly below, horizontal, where neither furniture nor a section line lies; terrace and garden names 2.2 mm."""
    out = []
    gap = mm(scale, FIG_MM + 1.0)
    for id, en, de, short_en, short_de, use, outline, (lx, lz), _ in ROOMS:
        if scale == 200 and id not in LABEL_200:
            continue
        x, z = W(*(LABEL_200[id] if scale == 200 else LABEL_100.get(id, (lx, lz)) if scale == 100 else (lx, lz)))
        size = YARD_MM if use == "terrace" else NAME_MM
        a = f"{area(outline):.1f} m²"
        out.append(label(f"room-{id}-name", short_en if scale == 200 else en, short_de if scale == 200 else de, x, z, size))
        if scale < 200 or id not in BARE_200:
            out.append(label(f"room-{id}-area", a, a.replace(".", ","), x, z - gap, FIG_MM))
        if use == "terrace":
            out += plate(f"room-{id}-plate", x, z - gap / 2 + mm(scale, 1.0), mm(scale, 16), mm(scale, 8.5))
    out.append(label("garden-name", "Garden", "Garten", *W(13.0, -8.0), YARD_MM))
    return out

def plan_annotations(scale, floor):
    out = frame_masks(scale)
    if floor:
        for f in FIXTURES if scale <= 100 else ():
            out += fixture_shapes(f, scale)
        for d in DOORS:
            if d[1] == "door" and scale <= 100:
                h, e, o = (W(*q) for q in door_geometry(d))
                r = math.dist(h, e)
                ccw = (e[0] - h[0]) * (o[1] - h[1]) - (e[1] - h[1]) * (o[0] - h[0]) > 0
                out.append(ann(f"{d[0]}-leaf", [h, o], role="detail", z=8100))
                out.append(path(f"{d[0]}-swing", f"M {r5(e[0])} {r5(e[1])} A {r5(r)} {r5(r)} 0 0 {1 if ccw else 0} {r5(o[0])} {r5(o[1])}", z=8100))
            if d[1] == "sliding" and d[11] and scale <= 100:
                out.append(ann(f"{d[0]}-leaf", [W(XR - 0.04, d[6] - 0.85), W(XR, d[6] - 0.85), W(XR, d[6] - 0.05), W(XR - 0.04, d[6] - 0.05)], role="detail", closed=True, filled=True, tone=0.97, z=8100, material="door-leaf"))
                out += slide_arrow(f"{d[0]}-direction", scale, W(XR - 0.15, d[6] - 0.75), W(XR - 0.15, d[6] - 0.1))
        out += slide_arrow("slider-direction", scale, W(12.8, ZI + 0.25), W(10.6, ZI + 0.25))
        out += slide_arrow("loggia-slider-direction", scale, W(GLASS_X - 0.25, 2.5), W(GLASS_X - 0.25, 4.0))
        out += stair_plan(scale, True)
        if scale <= 100:
            for run, ops in OPENINGS.items():
                axis, face, sign, _, _ = RUNS[run]
                for i, (p0, p1, sill, head, kind, _, _) in enumerate(ops):
                    if sill > FFL + 1.0:
                        a, b = face, face + sign * T_WALL
                        q = [(p0, a), (p0, b), (p1, b), (p1, a), (p0, a)]
                        out.append(dashed(f"high-window-{run}-{i + 1}", [W(*p) if axis == "x" else W(p[1], p[0]) for p in q], 0.12, 0.08, z=8300))
        out += plan_level("level-ffl", scale, *W(4.6, 4.35), FFL) + plan_level("level-veranda", scale, *W(7.4, -8.2), DECK_TOP) + plate("level-veranda-plate", HX + 7.4 + mm(scale, 4.5), HZ - 8.2 + mm(scale, 0.9), mm(scale, 13), mm(scale, 4))
        out += room_labels(scale)
    else:
        out += stair_plan(scale, False)
        if scale <= 100:
            x0, x1, z0, z1 = TW + T_WALL, BAR_L - T_WALL, T_WALL, BAR_W - T_WALL
            clear = ((14.6 - mm(scale, 16), 3.2 - mm(scale, 5), 14.6 + mm(scale, 16), 3.2 + mm(scale, 12)), (13.0 - mm(scale, 2), 2.0 - mm(scale, 2), 13.15 + mm(scale, 11), 2.1 + mm(scale, 3.5)))
            spans = lambda lo, hi, gaps: [(a, b) for a, b in zip([lo] + [g[1] for g in gaps], [g[0] for g in gaps] + [hi]) if b - a > 1e-6]
            for k in range(int((x1 - x0) / 0.6 - 1e-6)):
                x = x0 + 0.6 * (k + 1)
                out += [ann(f"paving-joint-x-{k + 1}-{m + 1}", [W(x, a), W(x, b)], z=8000) for m, (a, b) in enumerate(spans(z0, z1, sorted((c[1], c[3]) for c in clear if c[0] < x < c[2])))]
            for k in range(int((z1 - z0) / 0.6 - 1e-6)):
                z = z0 + 0.6 * (k + 1)
                out += [ann(f"paving-joint-z-{k + 1}-{m + 1}", [W(a, z), W(b, z)], z=8000) for m, (a, b) in enumerate(spans(x0, x1, sorted((c[0], c[2]) for c in clear if c[1] < z < c[3])))]
            for n, (lx, lz, ax, az) in enumerate(((0.9, -11.4, 3.2, -9.6), (0.9, 5.6, 3.2, 4.2), (11.2, 0.9, 13.0, 2.0))):
                out += [ring(f"roof-outlet-{n + 1}", *W(lx, lz), 0.1, 0.1, z=8301), ring(f"roof-outlet-{n + 1}-pipe", *W(lx, lz), 0.04, 0.04, z=8301)]
                out += slide_arrow(f"roof-fall-{n + 1}", scale, W(ax, az), W(lx + 0.25 * (ax - lx) / math.hypot(ax - lx, az - lz), lz + 0.25 * (az - lz) / math.hypot(ax - lx, az - lz)))
                out.append(label(f"roof-fall-figure-{n + 1}", "1.5 %", "1,5 %", *W(ax + 0.15, az + 0.1), FIG_MM, "start"))
        for n, (id, en, de, lx, lz, a) in enumerate((("terrace", "Roof terrace", "Dachterrasse", 14.6, 3.2, (BAR_L - 2 * T_WALL - TW) * (BAR_W - 2 * T_WALL)), ("gravel", "Gravel roof", "Kiesdach", 3.3, -7.5, None))):
            x, z = W(lx, lz)
            out.append(label(f"roof-{id}-name", en, de, x, z + mm(scale, 6.0), YARD_MM))
            if a and scale <= 100:
                out.append(label(f"roof-{id}-area", f"{a:.1f} m²", f"{a:.1f} m²".replace(".", ","), x, z + mm(scale, 3.2), FIG_MM))
            out += plan_level(f"level-roof-{n + 1}", scale, x - mm(scale, 5.0), z - mm(scale, 2.0), ROOF_TOP)
    out += plan_chains(scale, floor)
    out += north_arrow(*margins(scale)[4], scale)
    return out

VIEW_BOX = {"elevation": (HX + BUILT[0], HX + BUILT[2]), "front": (HZ + BUILT[1], HZ + BUILT[3])}   # what a section or elevation shows of the house along its paper axis

def view_span(view, scale):
    """↔️ The stretch of ground a section or an elevation shows: the house with a margin for the level marks on one side and the height chains on the other."""
    lo, hi = VIEW_BOX[view]
    return lo - 1.5 - mm(scale, 30), hi + 1.5 + mm(scale, 30)

def ground_notes(view, scale):
    """🌱 The ground of an elevation: one heavy line on the flat garden, a thin lawn edge and a hatched strip of soil of 0.4 m below it."""
    lo, hi = view_span(view, scale)
    box = lambda y0, y1: [(lo, y0), (hi, y0), (hi, y1), (lo, y1)]
    strip = {**ann("ground-strip", box(-0.4, -0.05), role="ground", closed=True, filled=True, tone=0.7, pen=0.1, z=8000, material="soil"), **({"hatch": "soil"} if scale <= 200 else {})}
    return [strip, ann("ground-lawn", box(-0.05, 0.0), role="ground", closed=True, filled=True, tone=0.7, pen=0.1, z=8000, material="lawn"), ann("ground-line", [(lo, 0.0), (hi, 0.0)], role="ground", pen=PENS[scale]["ground"], tone=0.0, z=8001)]

def level_marks(view, levels, scale, reverse=False, chains=True):
    """📶 Level marks beside a section or elevation (a line with a small triangle standing on it and the figure above it; ±0.00 is the finished ground floor; marks closer than 3 mm are spread with a leader) and, on the other side, the chain of the storey heights with the overall height from the garden to the top of the raised parapet; a reverse drawing flips them together with its geometry."""
    out = []
    lo, hi = view_span(view, scale)
    k = mm(scale, 20)
    x = lo + 1.3 * k
    at, least = [], mm(scale, 4.0)
    for y in sorted(levels):
        at.append(max(y, at[-1] + least) if at else y)
    for n, (y, ys) in enumerate(zip(sorted(levels), at)):
        if ys != y:
            out.append(ann(f"level-leader-{n + 1}", [(x + 0.3 * k, y), (x, ys)]))
            out.append(ann(f"level-true-{n + 1}", [(x + 0.3 * k, y), (x + 0.75 * k, y)]))
        out.append(ann(f"level-line-{n + 1}", [(x, ys), (x - 1.1 * k, ys)], pen=0.13))
        out.append(ann(f"level-{n + 1}", [(x - 0.15 * k, ys + 0.18 * k), (x - 0.3 * k, ys), (x - 0.45 * k, ys + 0.18 * k)], closed=True, pen=0.13))
        out.append(label(f"level-figure-{n + 1}", *figure(y - FFL, True), x - 0.525 * k, ys + mm(scale, 0.6), FIG_MM, "end"))
    if chains:
        if scale <= 200:
            out += chain("dim-heights", "z", hi - mm(scale, 14), [0.0, FFL, ROOF_TOP, GUARD + COPING] if scale <= 100 else [0.0, FFL, GUARD + COPING], scale, reverse=reverse)
        out += chain("dim-height-overall", "z", hi - mm(scale, 7), [0.0, GUARD + COPING], scale, reverse=reverse)
    return out

ZONES = [  # rooms named in the schematic floor plan of 1:500: (id, en, de, label lx, label lz)
    ("hall", "Entry", "Eingang", 3.3, 3.6), ("kitchen", "Kitchen", "Kochen", 8.9, 4.3), ("dining", "Dining", "Essen", 11.8, 1.7), ("living", "Living", "Wohnen", 15.4, 4.3),
    ("children", "Children", "Kinder", 3.25, -2.6), ("bath", "Baths", "Bäder", 3.25, -6.9), ("master", "Master", "Eltern", 3.25, -10.4),
]

def schematic_plan_annotations():
    """🗺️ The lettering of the schematic floor plan of 1:500: zone names, the floor level, the overall dimensions north and west, and north."""
    w, s, e, n, north = margins(500)
    out = frame_masks(500) + plan_level("level-ffl", 500, *W(1.2, 0.9), FFL)
    for id, en, de, lx, lz in ZONES:
        out.append(label(f"room-{id}-name", en, de, *W(lx, lz), NAME_MM))
    out.append(label("room-veranda-name", "Veranda", "Veranda", *W(10.3, -2.0), YARD_MM))
    out += chain("dim-north-1", "x", n[0], [HX, HX + WING_W, HX + CX, HX + BAR_L], 500)
    out += chain("dim-west-1", "z", w[0], [HZ - WING_L, HZ, HZ + BAR_W], 500, out_sign=-1)
    out += north_arrow(*north, 500)
    return out

def site_annotations():
    u = mm(500, 1.0)
    out = [ann("plot-boundary", [(PLOT_X[0] + 0.05, PLOT_Z[0] + 0.05), (PLOT_X[1] - 0.05, PLOT_Z[0] + 0.05), (PLOT_X[1] - 0.05, PLOT_Z[1] - 0.05), (PLOT_X[0] + 0.05, PLOT_Z[1] - 0.05)], role="detail", closed=True, pen=0.25)]
    out += north_arrow(PLOT_X[1] + 12 * u, PLOT_Z[1] - 6 * u, 500)
    out.append(label("house-name", NAME_EN, NAME_DE, *W(14.5, -8.5), NAME_MM, weight="bold"))
    px = HX + (PATH_B[0] + PATH_B[2]) / 2
    out += slide_arrow("access-arrow", 500, (px, PLOT_Z[1] + 5 * u), (px, PLOT_Z[1] + 0.6 * u))
    out.append(label("access-name", "Access", "Zugang", px + 2 * u, PLOT_Z[1] + 2 * u, FIG_MM, "start"))
    out += chain("dim-plot-south", "x", PLOT_Z[0] - CHAIN_FIRST_MM * u, [PLOT_X[0], HX, HX + BAR_L, PLOT_X[1]], 500, out_sign=-1)
    out += chain("dim-plot-west", "z", PLOT_X[0] - CHAIN_FIRST_MM * u, [PLOT_Z[0], HZ - WING_L, HZ + BAR_W, PLOT_Z[1]], 500, out_sign=-1)
    for n, (x, z) in enumerate(((PLOT_X[0] + 5.5, PLOT_Z[0] + 4), (PLOT_X[1] - 8.5, PLOT_Z[0] + 4), (PLOT_X[0] + 5.5, PLOT_Z[1] - 3))):
        out += plan_level(f"spot-level-{n + 1}", 500, x, z, 0.0)
    return out

def plan_scene(E, floor, crop=True):
    """🔍 What a floor or roof plan shows: the house with its veranda, steps and paths and three metres of the garden around it (lawn, gravel and the path as filled surfaces); the floor plan draws furniture, door leaves and the roof stair by hand."""
    out = []
    x0, z0, x1, z1 = BUILT[0] - AROUND, BUILT[1] - AROUND, BUILT[2] + AROUND, min(BUILT[3] + AROUND, PLOT_L[3])
    for e in E:
        if e.id.startswith(("terrain-soil", "terrain-bed")) or (floor and (e.id.startswith(("terrace-stair", "furn-")) or e.id.endswith(("-leaf", "-door")))):
            continue
        if crop and e.role == "ground":
            poly = e.prof
            for i, c, ge in ((1, x0 + HX, True), (1, x1 + HX, False), (0, z0 + HZ, True), (0, z1 + HZ, False)):
                poly = clip_half(poly, i, c, ge)
            e = El(e.id, "y", poly, e.a0, e.a1, e.mat, bone="site", role="ground", region="terrain", holes=e.holes)
        out.append(e)
    return out

TITLES = {"ground-floor-plan": ("Ground floor plan", "Grundriss Erdgeschoss"), "roof-plan": ("Roof plan", "Dachaufsicht"), "site-plan": ("Site plan", "Lageplan"), "section-a": ("Section A-A", "Schnitt A-A"), "section-b": ("Section B-B", "Schnitt B-B"), "section-c": ("Section C-C", "Schnitt C-C"), "section-d": ("Section D-D", "Schnitt D-D"),
          "elevation-south": ("South elevation (garden)", "Ansicht Süd (Garten)"), "elevation-north": ("North elevation (street)", "Ansicht Nord (Strasse)"), "elevation-east": ("East elevation", "Ansicht Ost"), "elevation-west": ("West elevation", "Ansicht West")}

def drawings(E, scale):
    """🗂️ The architectural drawing set of one scale."""
    D = []
    def add(id, kind, view, facing="forward", cut=None, label=None, storey=None, extra=(), parts=E):
        upright_view = view != "plan"
        lo, hi = view_span(view, scale) if upright_view else (0, 0)
        if kind == "elevation":
            parts = [e for e in parts if e.role != "ground"]
        shell = []
        pieces = project(parts, view, facing, cut, ground_cut=upright_view, shell=shell)
        if upright_view:
            kept = []
            for p in pieces:
                ground = p["el"].role == "ground"
                pts = p["pts"] if kind == "section" and not ground else clip_half(p["pts"], 1, 0.0, True) if not ground else clip_half(clip_half(p["pts"], 0, lo, True), 0, hi, False)
                if len(pts) >= 3 and abs(sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(pts, pts[1:] + pts[:1]))) > 1e-6:
                    kept.append({**p, "pts": pts})
            pieces = kept
            seen = [p["key"] for p in pieces if not p["cut"] and p["key"] > -1e8]
            near = max(seen) if seen else 0.0
            for p in pieces:
                d = near - p["key"]
                p["pen"] = (PENS[scale]["body"] if d < 0.6 and kind == "elevation" else (PENS[scale]["body"] + PENS[scale]["detail"]) / 2 if d < 5.0 else PENS[scale]["detail"])
        d = {"id": id, "kind": kind, "title": T(*TITLES[id]), "viewpoint": view, "facing": facing}
        if cut is not None:
            d["section"] = {"plane": r5(cut), "label": label, "retained": "far"}
        if storey:
            d["storey"] = storey
        g = shapes_of(pieces, view, scale, regions=False)
        d["geometry"] = g + shell_shapes(shell, scale, len(g) + 1) + list(extra)
        D.append(d)
    lv = [0.0, FFL, ROOF_TOP, GUARD] if scale != 500 else [FFL, GUARD]
    marks = lambda view, reverse=False, ground=False: (ground_notes(view, scale) if ground else []) + level_marks(view, lv, scale, reverse)
    floor = dict(cut=FFL + 1.0, label=T("Ground floor", "Erdgeschoss"), storey="ground-floor", parts=plan_scene(E, True))
    if scale == 500:
        add("site-plan", "site-plan", "plan", extra=site_annotations(), parts=plan_scene(E, False, crop=False))
        add("ground-floor-plan", "floor-plan", "plan", extra=schematic_plan_annotations(), **floor)
    else:
        add("ground-floor-plan", "floor-plan", "plan", extra=plan_annotations(scale, True), **floor)
        add("roof-plan", "roof-plan", "plan", extra=plan_annotations(scale, False), parts=plan_scene(E, False))
    add("section-a", "section", "elevation", cut=SECTION_A_Z, label=T("A-A", "A-A"), extra=marks("elevation"))
    if scale != 500:
        add("section-b", "section", "front", cut=SECTION_B_X, label=T("B-B", "B-B"), extra=marks("front"))
        add("section-c", "section", "front", cut=SECTION_C_X, label=T("C-C", "C-C"), extra=marks("front"))
        add("section-d", "section", "elevation", cut=SECTION_D_Z, label=T("D-D", "D-D"), extra=marks("elevation"))
    add("elevation-south", "elevation", "elevation", extra=marks("elevation", ground=True))
    add("elevation-north", "elevation", "elevation", "reverse", extra=marks("elevation", True, ground=True))
    add("elevation-east", "elevation", "front", extra=marks("front", ground=True))
    add("elevation-west", "elevation", "front", "reverse", extra=marks("front", True, ground=True))
    return D

# ───────────────────────── the layout block of the building: the same plan, machine-readable, in the frame of the plan viewpoint ─────────────────────────
def layout():
    w = lambda q: [[r5(x + HX), r5(z + HZ)] for x, z in q]
    rooms = []
    for id, en, de, _, _, use, outline, _, ensuite in ROOMS:
        rooms.append({"id": id, "title": T(en, de), "use": use, "outline": w(outline), "areaM2": round(area(outline), 2), **({"ensuiteOf": ensuite} if ensuite else {})})
    line = lambda axis, c, p0, p1: w([(p0, c), (p1, c)] if axis == "x" else [(c, p0), (c, p1)])
    openings = []
    for id, kind, a, b, axis, c, p0, p1, hinge, into, h, _ in DOORS:
        openings.append({"id": id, "kind": kind, "between": [a, b], "line": line(axis, c, p0, p1), "headM": r5(h), "sillM": 0, **({"swing": {"hinge": hinge, "into": into}} if kind == "door" else {})})
    glass = lambda id, room, other, axis, c, p0, p1, sill, head: openings.append({"id": id, "kind": "window", "between": [room, other], "line": line(axis, c, p0, p1), "headM": r5(head - FFL), "sillM": r5(sill - FFL)})
    for run, ops in OPENINGS.items():
        axis, face, sign, _, _ = RUNS[run]
        for i, (p0, p1, sill, head, kind, room, other) in enumerate(ops):
            if kind == "window":
                glass(f"window-{run}-{i + 1}", room, other, axis, face + sign * T_WALL / 2, p0, p1, sill, head)
            elif kind == "slider":
                glass(f"window-{run}-{i + 1}", room, other, axis, face + sign * T_WALL / 2, p0, SLIDER_SPLIT, sill, head)
    gw = (BAR_W - 2 * T_WALL) / 3
    for n in (0, 2):
        glass(f"window-glass-front-{n + 1}", "living", "loggia", "z", GLASS_X, T_WALL + n * gw, T_WALL + (n + 1) * gw, FFL, CEIL)
    fixtures = [{"id": id, "kind": kind, "room": room, "outline": w(R(x0, x1, z0, z1))} for id, kind, room, x0, x1, z0, z1 in FIXTURES]
    return {"rooms": rooms, "openings": openings, "fixtures": fixtures}

# ───────────────────────── physics: masses, thermal regions, loads ─────────────────────────
PLINTH_FILL = 0.30               # share of the plinth envelope that is concrete (footings, upstand walls, ground slab)
PIPE_KG_M = 39.0                 # CHS 168.3 x 10, EN 10210-2
PIPE_A, PIPE_I = 49.7e-4, 1564e-8
WALL_BEAM_A, WALL_BEAM_I, WALL_BEAM_C = 0.2 * 3.6, 0.2 * 3.6 ** 3 / 12, 1.8
# outer surfaces of the thermal regions as the validator measures them on the model (measure-garden-veranda-house.ts, 1:50 and 1:100)
AREAS = {"roof": 195.0, "wall-north": 117.0, "wall-east": 78.0, "wall-south": 92.0, "wall-west": 96.0, "glazing": 85.0, "soffit": 215.0, "plinth": 223.1, "terrain": 952.0, "heat-pump": 3.9, "pipe": 13.3}
SUN = {"roof": 1.0, "wall-north": 0.0, "wall-east": 0.2, "wall-south": 0.9, "wall-west": 0.1, "glazing": 0.5, "soffit": 0.0, "plinth": 0.1, "terrain": 0.8, "heat-pump": 0.0, "pipe": 0.6}

def masses():
    """⚖️ Mass and centre of mass of every bone from the parts of 1:50: what lies beyond the plinth edge of the bar belongs to the cantilever, the site furniture to the house."""
    m, c, xc = {}, {}, HX + CX
    def put(b, kg, cen):
        m[b] = m.get(b, 0.0) + kg
        c[b] = [c.get(b, [0, 0, 0])[i] + kg * cen[i] for i in range(3)]
    for e0 in scene(50):
        if e0.role == "ground":
            continue
        if e0.pipe is not None:
            pts = e0.pipe[0]
            put("cantilever", sum(math.dist(a, b) for a, b in zip(pts, pts[1:])) * PIPE_KG_M, [sum(p[i] for p in pts) / len(pts) for i in range(3)])
            continue
        rho = MATS[e0.mat][4] * (PLINTH_FILL if e0.id in ("plinth", "veranda-base", "veranda-tier-base") else 1.0)
        for e in e0.copies():
            b, kg = e.box(), e.area() * (e.a1 - e.a0) * rho
            cen = [(b[k][0] + b[k][1]) / 2 for k in "xyz"]
            if e.bone in ("slider", "loggia-slider"):
                put(e.bone, kg, cen)
            elif e.bone == "site" or b["x"][1] <= xc + 1e-9:
                put("house", kg, cen)
            elif b["x"][0] >= xc - 1e-9:
                put("cantilever", kg, cen)
            else:
                f = e.beyond(xc)
                put("house", kg * (1 - f), [(b["x"][0] + xc) / 2, cen[1], cen[2]])
                put("cantilever", kg * f, [(xc + b["x"][1]) / 2, cen[1], cen[2]])
    return {b: (round(m[b], 1), [c[b][i] / m[b] for i in range(3)]) for b in m}

def regions():
    cond = {"interiorTempC": 20, "interiorFilmM2KW": 0.13}
    L = lambda id, en, de, kind, mat, t, lam, cap, ref: {"id": id, "title": T(en, de), "kind": kind, "material": mat, "thicknessM": t, "resistanceM2KW": round(t / lam, 4), "heatCapacityJM2K": cap, "source": "literature", "reference": ref}
    wall_layers = lambda: [{"id": "build-up", "title": T("Wall build-up 400 mm: concrete 200, mineral wool 160, render 40", "Wandaufbau 400 mm: Beton 200, Mineralwolle 160, Putz 40"), "kind": "masonry", "material": "render", "thicknessM": 0.40, "resistanceM2KW": round(0.20 / 2.3 + 0.16 / 0.035 + 0.04 / 0.87, 4), "heatCapacityJM2K": 581900, "source": "literature", "reference": "en-iso-10456"}]
    R = []
    for o, en, de in (("north", "North walls", "Nordwände"), ("east", "East walls", "Ostwände"), ("south", "South walls", "Südwände"), ("west", "West walls", "Westwände")):
        R.append({"id": f"wall-{o}", "title": T(f"{en} with parapets (U 0.20 W/m²K)", f"{de} mit Attiken (U 0,20 W/m²K)"), "kind": "wall", "model": "conditioned", "material": "render", "areaM2": AREAS[f"wall-{o}"], "characteristicLengthM": 3.6, "geometry": "vertical-plate", "skyViewFactor": 0.5, "layers": wall_layers(), "heatCapacityJM2K": 72000, "conditioned": cond, "source": "literature", "reference": "en-iso-6946"})
    R.append({"id": "roof", "title": T("Flat roof with roof terrace (U 0.20 W/m²K)", "Flachdach mit Dachterrasse (U 0,20 W/m²K)"), "kind": "surface", "model": "conditioned", "material": "roof-finish", "areaM2": AREAS["roof"], "characteristicLengthM": 6.5, "geometry": "horizontal-plate-up", "skyViewFactor": 1.0, "layers": [L("slab", "Reinforced-concrete roof slab 250 mm", "Stahlbeton-Dachdecke 250 mm", "masonry", "concrete", 0.25, 2.3, 625000, "en-iso-10456"), L("insulation", "Roof insulation 160 mm", "Dachdämmung 160 mm", "insulation", "insulation", 0.16, 0.035, 9900, "en-iso-10456"), L("finish", "Gravel 40 mm (pavers on the terrace)", "Kies 40 mm (Platten auf der Terrasse)", "shell", "roof-finish", 0.04, 1.4, 76000, "en-iso-10456")], "heatCapacityJM2K": 76000, "conditioned": cond, "source": "literature", "reference": "en-iso-6946"})
    R.append({"id": "glazing", "title": T("Triple glazing with frames, sills and entrance door (U_g 0.6 W/m²K)", "Dreifachverglasung mit Rahmen, Fensterbänken und Haustür (U_g 0,6 W/m²K)"), "kind": "glazing", "model": "conditioned", "material": "glass", "areaM2": AREAS["glazing"], "characteristicLengthM": 2.4, "geometry": "vertical-plate", "skyViewFactor": 0.5, "layers": [{"id": "unit", "title": T("Triple glazing unit 48 mm, argon, two low-e coatings", "Dreifach-Isolierglas 48 mm, Argon, zwei Low-E-Schichten"), "kind": "glass", "material": "glass", "thicknessM": 0.048, "resistanceM2KW": 1.497, "heatCapacityJM2K": 22500, "source": "literature", "reference": "en-673"}], "heatCapacityJM2K": 22500, "conditioned": cond, "source": "literature", "reference": "en-673"})
    R.append({"id": "soffit", "title": T("Floor slab with the exposed soffit of the cantilever, LED lighting of the house fed from here", "Bodenplatte mit der freien Untersicht der Auskragung, LED-Beleuchtung des Hauses hier gespeist"), "kind": "surface", "model": "conditioned", "material": "concrete", "areaM2": AREAS["soffit"], "characteristicLengthM": 5.0, "geometry": "horizontal-plate-down", "skyViewFactor": 0.0, "layers": [L("build-up", "Screed on 130 mm insulation, 200 mm", "Estrich auf 130 mm Dämmung, 200 mm", "insulation", "screed", 0.20, 0.08, 140000, "en-iso-10456"), L("slab", "Reinforced-concrete floor slab 250 mm", "Stahlbeton-Bodenplatte 250 mm", "masonry", "concrete", 0.25, 2.3, 625000, "en-iso-10456")], "heatCapacityJM2K": 625000, "conditioned": cond, "ratedPowerW": 600, "ratedPowerBasis": "electrical-input", "source": "authored-estimate", "reference": "en-iso-6946"})
    R.append({"id": "plinth", "title": T("Recessed concrete plinth", "Zurückgesetzter Betonsockel"), "kind": "wall", "model": "passive", "material": "concrete", "areaM2": AREAS["plinth"], "characteristicLengthM": 0.55, "geometry": "vertical-plate", "skyViewFactor": 0.2, "layers": [], "heatCapacityJM2K": 500000, "source": "authored-estimate", "reference": "en-iso-13370"})
    R.append({"id": "terrain", "title": T("Garden: lawn, gravel strip along walls and veranda and under the cantilever, paved path to the entrance", "Garten: Rasen, Kiesstreifen entlang der Wände und der Veranda und unter der Auskragung, Plattenweg zum Eingang"), "kind": "surface", "model": "passive", "material": "lawn", "areaM2": AREAS["terrain"], "characteristicLengthM": 28.0, "geometry": "horizontal-plate-up", "skyViewFactor": 0.9, "layers": [], "heatCapacityJM2K": 450000, "source": "authored-estimate", "reference": "en-iso-13370"})
    R.append({"id": "heat-pump", "title": T("Air-to-water heat pump, outdoor unit (2.8 kW electrical input)", "Luft-Wasser-Wärmepumpe, Ausseneinheit (2,8 kW elektrische Aufnahme)"), "kind": "surface", "model": "passive", "material": "unit-steel", "areaM2": AREAS["heat-pump"], "characteristicLengthM": 0.95, "geometry": "vertical-plate", "skyViewFactor": 0.4, "layers": [], "heatCapacityJM2K": 8000, "ratedPowerW": 2800, "ratedPowerBasis": "electrical-input", "source": "authored-estimate", "reference": "vdi-4645"})
    R.append({"id": "pipe", "title": T("Yellow steel pipe: column of the cantilever and handrail of the roof terrace", "Gelbes Stahlrohr: Stütze der Auskragung und Handlauf der Dachterrasse"), "kind": "surface", "model": "passive", "material": "pipe-steel", "areaM2": AREAS["pipe"], "characteristicLengthM": PIPE_D, "geometry": "vertical-plate", "skyViewFactor": 0.6, "layers": [], "heatCapacityJM2K": 35000, "source": "authored-estimate", "reference": "en-10210-2"})
    return R

def binding(scale_sun=1.0):
    return {"regions": {k: {"exposedFraction": 1, "sunlitFraction": round(v * scale_sun, 3)} for k, v in SUN.items()}, "emitters": {}}

def dist_load(id, kind, en, de, bone, to, w, ref):
    return {"id": id, "kind": kind, "title": T(en, de), "fxN": 0, "fyN": 0, "distributed": {"bone": bone, "fromM": 0, "toM": to, "wxNPerM": 0, "wyNPerM": w}, "source": "literature", "reference": ref}

def poses():
    P = []
    def pose(id, en, de, den, dde, bones=None, loads=()):
        P.append({"id": id, "title": T(en, de), "description": T(den, dde), "bones": bones or {}, "ground": "authored", "contacts": [], "thermal": binding(), "loads": list(loads)})
    pose("self-weight", "Self-weight", "Eigengewicht", "The house under its own weight, glazing closed, winter sun from the south.", "Das Haus unter Eigengewicht, Verglasung geschlossen, Wintersonne von Süden.")
    pose("live-load", "Imposed load", "Nutzlast", "EN 1991-1-1: 2.0 kN/m² on the floor (category A) and 4.0 kN/m² on the roof terrace over the cantilever, as line loads on the 6.1 m wide bar.", "EN 1991-1-1: 2,0 kN/m² auf dem Boden (Kategorie A) und 4,0 kN/m² auf der Dachterrasse über der Auskragung, als Linienlasten auf dem 6,1 m breiten Riegel.",
         loads=[dist_load("live-floor", "live", "Imposed floor load 2.0 kN/m² x 6.1 m", "Nutzlast Boden 2,0 kN/m² x 6,1 m", "house", CX - 0.5, -12200, "en-1991-1-1"), dist_load("live-cantilever", "live", "Imposed load on the cantilever: floor 2.0 and roof terrace 4.0 kN/m² x 6.1 m", "Nutzlast auf der Auskragung: Boden 2,0 und Dachterrasse 4,0 kN/m² x 6,1 m", "cantilever", 4.8, -36600, "en-1991-1-1")])
    pose("snow", "Snow", "Schnee", "EN 1991-1-3, illustrative lowland value of 1.0 kN/m² on the flat roof of the 6.5 m wide bar.", "EN 1991-1-3, beispielhafter Flachlandwert von 1,0 kN/m² auf dem Flachdach des 6,5 m breiten Riegels.",
         loads=[dist_load("snow-roof", "snow", "Snow 1.0 kN/m² x 6.5 m", "Schnee 1,0 kN/m² x 6,5 m", "house", CX - 0.5, -6500, "en-1991-1-3"), dist_load("snow-cantilever", "snow", "Snow on the cantilever 1.0 kN/m² x 6.5 m", "Schnee auf der Auskragung 1,0 kN/m² x 6,5 m", "cantilever", 4.8, -6500, "en-1991-1-3")])
    pose("wind", "Wind", "Wind", "EN 1991-1-4, illustrative peak pressure of 0.6 kN/m² on the 6.5 x 4.1 m tip facade, as one force at the cantilever tip.", "EN 1991-1-4, beispielhafter Spitzendruck von 0,6 kN/m² auf die 6,5 x 4,1 m grosse Stirnfassade, als eine Kraft an der Kragspitze.",
         loads=[{"id": "wind-tip", "kind": "wind", "title": T("Wind on the tip facade 16 kN", "Wind auf die Stirnfassade 16 kN"), "anchor": "tip-facade", "fxN": -16000, "fyN": 0, "source": "illustrative", "reference": "en-1991-1-4"}])
    pose("glazing-open", "Glazing open", "Verglasung offen", "The sliding leaf of the dining area stands open in front of the fixed leaf of the kitchen and the middle leaf of the glass front has slid in front of the north one, so living room and loggia are one.", "Der Schiebeflügel des Essplatzes steht offen vor dem Festflügel der Küche und der mittlere Flügel der Glasfront ist vor den nördlichen gefahren, Wohnraum und Loggia sind eins.", bones={"slider": {"dx": -SLIDE}, "loggia-slider": {"dz": (BAR_W - 2 * T_WALL) / 3}})
    return P

def clips():
    sun = lambda rid, vals: {"target": f"region:{rid}:sunlitFraction", "ease": "smooth", "keys": [{"t": t, "v": v} for t, v in zip((0, 3, 6, 9, 12), vals)]}
    return [
        {"id": "sun-and-shade", "title": T("Sun and shade", "Sonne und Schatten"), "description": T("One day of sun over the house: the east walls in the morning, roof, south walls and garden at noon, the west walls in the evening; soffit and north walls stay in the shade.", "Ein Sonnentag über dem Haus: die Ostwände am Morgen, Dach, Südwände und Garten am Mittag, die Westwände am Abend; Untersicht und Nordwände bleiben im Schatten."), "durationS": 12, "fps": 30, "loop": True, "rootMotion": "none", "keys": [{"t": 0, "pose": "self-weight", "ease": "smooth"}, {"t": 12, "pose": "self-weight", "ease": "smooth"}], "contacts": [],
         "phases": [{"id": "morning", "fromS": 0, "toS": 4, "title": T("Morning", "Morgen")}, {"id": "noon", "fromS": 4, "toS": 8, "title": T("Noon", "Mittag")}, {"id": "evening", "fromS": 8, "toS": 12, "title": T("Evening", "Abend")}], "events": [{"t": 6, "kind": "thermal", "title": T("Solar noon", "Sonnenhöchststand")}],
         "tracks": [sun("roof", (1.0, 0.6, 1.0, 0.6, 1.0)), sun("wall-east", (0.2, 0.9, 0.3, 0.0, 0.2)), sun("wall-south", (0.9, 0.4, 1.0, 0.4, 0.9)), sun("wall-west", (0.1, 0.0, 0.3, 0.9, 0.1)), sun("glazing", (0.5, 0.6, 0.7, 0.4, 0.5)), sun("terrain", (0.8, 0.5, 0.9, 0.5, 0.8))]},
        {"id": "doors-open", "title": T("Sliding glazing opens", "Schiebeverglasung öffnet"), "description": T("The sliding leaf of the south glazing runs in its track in front of the fixed leaf and the middle leaf of the glass front slides open to the loggia.", "Der Schiebeflügel der Südverglasung läuft in seiner Schiene vor den Festflügel und der mittlere Flügel der Glasfront öffnet zur Loggia."), "durationS": 6, "fps": 30, "loop": False, "rootMotion": "none", "keys": [{"t": 0, "pose": "self-weight", "ease": "smooth"}, {"t": 5, "pose": "glazing-open", "ease": "smooth"}, {"t": 6, "pose": "glazing-open", "ease": "smooth"}], "contacts": [],
         "phases": [{"id": "slide", "fromS": 0, "toS": 5, "title": T("Slide", "Schieben")}, {"id": "open", "fromS": 5, "toS": 6, "title": T("Open", "Offen")}], "events": [{"t": 5, "kind": "motion", "title": T("Glazing fully open", "Verglasung ganz offen")}], "tracks": []},
        {"id": "load-ramp", "title": T("Load ramp on the cantilever", "Lastaufbau auf der Auskragung"), "description": T("The imposed load on floor and roof terrace rises smoothly to its full value and holds.", "Die Nutzlast auf Boden und Dachterrasse steigt weich auf ihren vollen Wert und hält."), "durationS": 6, "fps": 30, "loop": False, "rootMotion": "none", "keys": [{"t": 0, "pose": "live-load", "ease": "smooth"}, {"t": 6, "pose": "live-load", "ease": "smooth"}], "contacts": [],
         "phases": [{"id": "ramp", "fromS": 0, "toS": 4, "title": T("Ramp", "Aufbau")}, {"id": "hold", "fromS": 4, "toS": 6, "title": T("Hold", "Halten")}], "events": [{"t": 4, "kind": "load-on", "title": T("Imposed load at full value", "Nutzlast vollständig")}],
         "tracks": [{"target": "load:live-floor", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 4, "v": 1}, {"t": 6, "v": 1}]}, {"target": "load:live-cantilever", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 4, "v": 1}, {"t": 6, "v": 1}]}]},
    ]

# ───────────────────────── representations and volumes ─────────────────────────
PENS = {50: {"body": 0.35, "detail": 0.18, "texture": 0.1, "glazing": 0.13, "ground": 0.5}, 100: {"body": 0.25, "detail": 0.13, "texture": 0.1, "glazing": 0.1, "ground": 0.35},
        200: {"body": 0.18, "detail": 0.1, "texture": 0.1, "glazing": 0.1, "ground": 0.25}, 500: {"body": 0.13, "detail": 0.1, "texture": 0.1, "glazing": 0.1, "ground": 0.18}}
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}

def hatches(scale):
    if scale == 500:
        return []
    k = {50: 1.0, 100: 0.8, 200: 0.65}[scale]
    H = lambda id, en, de, pattern, angle, spacing: {"id": id, "title": T(en, de), "pattern": pattern, "angleDeg": angle, "spacingMm": round(spacing * k, 2), "penMm": 0.1}
    return [H("concrete", "Reinforced concrete, cut", "Stahlbeton, geschnitten", "lines", 45, 1.2), H("insulation", "Insulation, cut", "Dämmung, geschnitten", "cross", 45, 1.4), H("soil", "Ground, cut", "Erdreich, geschnitten", "lines", 135, 2.0),
            H("timber", "Timber, cut", "Holz, geschnitten", "lines", 0, 0.8), H("screed", "Screed and roof finish, cut", "Estrich und Dachbelag, geschnitten", "dots", 0, 1.0), H("gypsum", "Light partition, cut", "Leichte Trennwand, geschnitten", "lines", 135, 0.7)]

DEC = {
    50: ("three wall layers (render, mineral wool, concrete) as one plate per wall with its openings, the rendered reveals, soffit board and parapet ends that cover every insulation face, three roof layers, the kerb of the roof terrace, sheet copings, sills and thresholds, floor slab and build-up, window frames with glass, the entrance door with frame, the eight tiny windows of the two wall beams, the glass front with its sliding leaf and the glass-plate railing of the loggia, every partition with door leaves and linings, every piece of furniture and every fitting of the plan, the veranda with every larch board and joist on its concrete substructure, the seating step round its open edges with boards and fascias and the two flights of steps in it, the entrance podium with steps and canopy, the roof stair with every riser, its glass guard and wall handrail, the pipe with footing, foot plate, bolts, saddle plate and wall plate, the curved glass under the handrail",
         "drei Wandschichten (Putz, Mineralwolle, Beton) als je eine Scheibe pro Wand mit ihren Öffnungen, die verputzten Laibungen, die Untersichtplatte und die Attikaenden, die jede Dämmfläche decken, drei Dachschichten, der Randbalken der Dachterrasse, Blechabdeckungen, Fensterbänke und Schwellen, Bodenplatte und Bodenaufbau, Fensterrahmen mit Glas, die Haustür mit Rahmen, die acht kleinen Fenster der zwei Wandscheiben, die Glasfront mit ihrem Schiebeflügel und die Glasbrüstung der Loggia, jede Trennwand mit Türblättern und Zargen, jedes Möbel und jeder Einbau des Grundrisses, die Veranda mit jedem Lärchenbrett und Balken auf ihrem Betonunterbau, die Sitzstufe um ihre offenen Ränder mit Brettern und Blenden und die zwei Treppenläufe darin, das Eingangspodest mit Stufen und Vordach, die Dachtreppe mit jeder Stufe, ihrer Glasbrüstung und dem Wandhandlauf, das Rohr mit Fundament, Fussplatte, Schrauben, Sattelblech und Wandplatte, das gebogene Glas unter dem Handlauf"),
    100: ("two wall layers (insulated render shell and concrete) as one plate per wall, roof slab and one roof build-up, kerb and copings, window frames with glass and sills, the tiny windows of the wall beams, the glass front and the glass-plate railing of the loggia, partitions with door leaves, furniture and fittings, the veranda as one board-and-joist plate on its concrete substructure with the seating step, its fascias and steps, podium, steps, canopy and the stepped roof stair with its glass guard and handrail, the pipe with footing, foot plate, saddle plate and wall plate and the glass under the handrail",
          "zwei Wandschichten (gedämmte Putzschale und Beton) als je eine Scheibe pro Wand, Dachdecke und ein Dachaufbau, Randbalken und Abdeckungen, Fensterrahmen mit Glas und Fensterbänken, die kleinen Fenster der Wandscheiben, die Glasfront und die Glasbrüstung der Loggia, Trennwände mit Türblättern, Möbel und Einbauten, die Veranda als eine Platte aus Brettern und Balken auf ihrem Betonunterbau mit der Sitzstufe, ihren Blenden und Treppen, Podest, Stufen, Vordach und die gestufte Dachtreppe mit Glasbrüstung und Handlauf, das Rohr mit Fundament, Fussplatte, Sattelblech und Wandplatte und das Glas unter dem Handlauf"),
    200: ("solid walls of full thickness as one plate per wall, one roof plate with the two finishes and the kerb, one floor plate, windows as glass panels without frames, the tiny windows of the wall beams, the glass front and the railing plate of the loggia, partitions with open doorways, the veranda and its seating step as two larch blocks on one foundation with the steps, podium, canopy and the stepped roof stair with its glass guard, the pipe with footing and saddle plate and the glass under the handrail",
          "massive Wände in voller Dicke als je eine Scheibe pro Wand, eine Dachplatte mit den zwei Belägen und dem Randbalken, eine Bodenplatte, Fenster als Glasfelder ohne Rahmen, die kleinen Fenster der Wandscheiben, die Glasfront und die Brüstungsplatte der Loggia, Trennwände mit offenen Türöffnungen, die Veranda und ihre Sitzstufe als zwei Lärchenblöcke auf einem Fundament mit den Treppen, Podest, Vordach und die gestufte Dachtreppe mit ihrer Glasbrüstung, das Rohr mit Fundament und Sattelblech und das Glas unter dem Handlauf"),
    500: ("the massing: solid walls with the openings as dark recesses 150 mm behind the facade, one roof plate with its parapets, the raised north parapet and the kerb of the roof terrace, the open loggia with its glass front and railing plate, the veranda and its seating step as two blocks with the steps, the roof stair as a ramp with its glass guard, podium and canopy, the pipe as one stroke of its true 168 mm with footing, saddle plate and the glass under it, the slim site plate",
          "die Baumasse: massive Wände mit den Öffnungen als dunkle Rücksprünge 150 mm hinter der Fassade, eine Dachplatte mit Attiken, die erhöhte Nordattika und der Randbalken der Dachterrasse, die offene Loggia mit Glasfront und Brüstungsplatte, die Veranda und ihre Sitzstufe als zwei Blöcke mit den Treppen, die Dachtreppe als Rampe mit Glasbrüstung, Podest und Vordach, das Rohr als ein Strich seiner wahren 168 mm mit Fundament, Sattelblech und dem Glas darunter, die schlanke Geländeplatte"),
}

def decisions(scale):
    en, de = DEC[scale]
    return {
        "silhouette": T(f"True orthographic views of the 1:{scale} model, painted far to near: the L-shaped bungalow on its recessed plinth, the day bar cantilevering 5 m over the lawn between two wall beams and ending in a glazed loggia, the night wing to the south, the larch veranda along both inner faces with its seating step, the roof stair along the north face, the yellow pipe rising in one quarter circle from the front garden over the north-east corner and running round the roof terrace, on the flat garden plot cut as a slim site plate.", f"Wahre orthogonale Ansichten des Modells 1:{scale}, von hinten nach vorn gemalt: der L-förmige Bungalow auf zurückgesetztem Sockel, der Tagesriegel, der zwischen zwei Wandscheiben 5 m über den Rasen auskragt und in einer verglasten Loggia endet, der Schlaftrakt nach Süden, die Lärchenveranda entlang beider Innenseiten mit ihrer Sitzstufe, die Dachtreppe an der Nordfassade, das gelbe Rohr, das in einem Viertelkreis aus dem Vorgarten über die nordöstliche Ecke steigt und die Dachterrasse umläuft, auf dem ebenen, als schlanke Geländeplatte geschnittenen Gartengrundstück."),
        "retained": T(f"Retained at this scale: {en}.", f"In diesem Massstab erhalten: {de}."),
        "merged": T("Every wall layer is one plate with its openings as holes; parts hidden completely behind nearer parts are not drawn; every drawn piece is one prismatic part of the model, so drawing and model are one definition." if scale == 50 else "Layers and small parts are merged as stated under retained; parts hidden completely behind nearer parts are not drawn.", "Jede Wandschicht ist eine Scheibe mit ihren Öffnungen als Löchern; vollständig hinter näheren Teilen verborgene Teile sind nicht gezeichnet; jedes gezeichnete Stück ist ein prismatisches Teil des Modells, Zeichnung und Modell sind eine Definition." if scale == 50 else "Schichten und Kleinteile sind wie unter Erhaltenes genannt zusammengefasst; vollständig hinter näheren Teilen verborgene Teile sind nicht gezeichnet."),
        "omitted": T("Membranes, sealants, fixings, gutters and the interior finishes; in the floor plans the furniture is drawn as symbols, the roof stair around its break line and the garden cropped three metres around the house; the elevations show the ground as a line with a hatched strip, nothing below it.", "Abdichtungen, Fugen, Befestigungen, Rinnen und der Innenausbau; in den Grundrissen sind die Möbel als Symbole, die Dachtreppe um ihre Bruchlinie gezeichnet und der Garten drei Meter um das Haus beschnitten; die Ansichten zeigen das Gelände als Linie mit schraffiertem Streifen, nichts darunter."),
        "thinElements": T("The 20 mm glass plates of the railings keep their true thickness as declared sheets; the pipe keeps its true diameter of 168.3 mm at every scale.", "Die 20 mm starken Glasplatten der Brüstungen behalten als deklarierte Platten ihre wahre Dicke; das Rohr behält in jedem Massstab seinen wahren Durchmesser von 168,3 mm."),
        "hatching": T("The cut envelope carries one closed outline in the heaviest pen; inside it concrete and insulation carry their hatches, partitions stay white; the cut ground carries the soil hatch." if scale <= 100 else "Cut walls and slabs are solid black; the cut ground carries the soil hatch." if scale == 200 else "No hatches at 1:500: cut walls and slabs are solid black.", "Die geschnittene Hülle trägt einen geschlossenen Umriss im schwersten Stift; darin tragen Beton und Dämmung ihre Schraffur, Trennwände bleiben weiss; das geschnittene Erdreich trägt die Erdschraffur." if scale <= 100 else "Geschnittene Wände und Decken sind schwarz gefüllt; das geschnittene Erdreich trägt die Erdschraffur." if scale == 200 else "Keine Schraffuren bei 1:500: geschnittene Wände und Decken sind schwarz gefüllt."),
        "styles": T("Realistic style in the colours of the materials: white render, fair-faced concrete, light glass in anthracite frames, larch, oak furniture, green lawn, the pipe in traffic yellow RAL 1023.", "Realistischer Stil in den Farben der Materialien: weisser Putz, Sichtbeton, helles Glas in anthrazitfarbenen Rahmen, Lärche, Eichenmöbel, grüner Rasen, das Rohr in Verkehrsgelb RAL 1023."),
        "overlays": T("Thermal regions are bound to the envelope parts (roof, walls per orientation, glazing, soffit, plinth, terrain, heat pump); the structural views read the floor slab and the north wall beam of the back span and of the cantilever.", "Thermische Regionen sind an die Hüllteile gebunden (Dach, Wände je Orientierung, Verglasung, Untersicht, Sockel, Gelände, Wärmepumpe); die Tragwerksansichten lesen Bodenplatte und Nordwandscheibe von Rückspannfeld und Auskragung."),
    }

def representation(scale, E):
    g = {v: shapes_of(project(E, v, every_region=True), v, scale) for v in ("elevation", "front", "plan")}
    return {"status": "authored", "denominator": scale, "validRange": {"minDenominator": RANGES[scale][0], "maxDenominator": RANGES[scale][1]}, "pens": PENS[scale], "hatches": hatches(scale), "geometry": g, "drawings": drawings(E, scale), "decisions": decisions(scale)}

def volume(scale, E, M):
    body = [solid_of(e) for e in E]
    multi = {"roof", "soffit"}
    thermal = []
    for e in E:
        if e.region:
            t = {"id": "th-" + e.id, "of": e.id, "region": e.region}
            if scale == 50 and e.region in multi and e.layer:
                t["layer"] = e.layer
            if e.faces:
                t["sectionFaces"] = e.faces
            thermal.append(t)
    ids = {e.id for e in E}
    def own(id, bone, x0, x1, y0, y1, z0, z1, mat, **kw):
        s = solid_of(LB(id, x0, x1, y0, y1, z0, z1, mat, bone=bone))
        s.update(kw)
        return s
    sw = {50: 0.4, 100: 0.5, 200: 0.7, 500: 1.0}[scale]
    jw = {50: 0.1, 100: 0.15, 200: 0.2, 500: 0.3}[scale]
    r = {50: 0.2, 100: 0.25, 200: 0.35, 500: 0.5}[scale]
    beam = (SLAB_TOP, PARAPET, BAR_W - T_WALL, BAR_W - T_RENDER - T_INS, "concrete")
    gw = (BAR_W - 2 * T_WALL) / 3
    st = [
        {"id": "member-site", "of": "terrain-soil", "member": "site", "part": "member"},
        own("member-house", "house", 0.2, CX, SLAB_BOT, SLAB_TOP, 0.2, BAR_W - 0.2, "concrete", member="house", part="member"),
        own("member-cantilever", "cantilever", CX, BAR_L - 0.2, SLAB_BOT, SLAB_TOP, 0.2, BAR_W - 0.2, "concrete", member="cantilever", part="member"),
        own("member-house-wall", "house", 0.2, CX, *beam, member="house", part="member"),
        own("member-cantilever-wall", "cantilever", CX, BAR_L - 0.2, *beam, member="cantilever", part="member"),
        own("joint-cantilever", "cantilever", CX - jw, CX + jw, SLAB_BOT, SLAB_TOP, T_WALL, BAR_W - T_WALL, "concrete", member="cantilever", part="joint"),
        own("support-foundation-west", "house", 0.5, 0.5 + sw, 0.0, SLAB_BOT, 0.5, 6.0, "concrete", member="house", part="support", anchor="foundation-west"),
        own("support-foundation-east", "house", CX - 0.5 - sw, CX - 0.5, 0.0, SLAB_BOT, 0.5, 6.0, "concrete", member="house", part="support", anchor="foundation-east"),
        own("support-foundation-south", "house", 0.5, 6.0, 0.0, SLAB_BOT, -WING_L + 0.5, -WING_L + 0.5 + sw, "concrete", member="house", part="support", anchor="foundation-south"),
        {"id": "support-pipe", "of": "yellow-pipe", "member": "cantilever", "part": "support", "anchor": "pipe-prop"},
        own("joint-slider-track", "slider", SLIDER_SPLIT, 13.0, SLAB_TOP, FFL, 0.15 if scale == 500 else 0.13, 0.45 + jw / 10, "steel", member="slider", part="joint"),
        own("joint-loggia-track", "loggia-slider", GLASS_X - 0.4, GLASS_X, SLAB_TOP, FFL, T_WALL + gw, BAR_W - T_WALL, "steel", member="loggia-slider", part="joint"),
        {"id": "member-slider", "of": "s-bar-o1-slide-frame" if scale <= 100 else "s-bar-o1-slide-glass", "member": "slider", "part": "member"},
        {"id": "member-loggia-slider", "of": "front-glass-2", "member": "loggia-slider", "part": "member"},
    ]
    for b in ("house", "cantilever"):
        c, (ox, oy, oz) = M[b][1], BONES[b]
        st.append({"id": f"mass-{b}", "kind": "ellipsoid", "bone": b, "material": "concrete", "role": "detail", "tone": 0.4, "radii": [r, r, r], "transform": {"translation": [r5(c[0] - ox), r5(c[1] - oy), r5(c[2] - oz)]}, "member": b, "part": "mass"})
    assert all(s.get("of", next(iter(ids))) in ids for s in st)
    en, de = DEC[scale]
    dec = [T(f"Body at 1:{scale} (smallest feature {FEATURE[scale] * 1000:g} mm): {en}. Every part is an exact prism of the plan and level numbers of the author script; the terrain is a flat site plate of 34 x 32 m, 1.3 m thick (0.5 m below the foundations), with soil, lawn, gravel and paving as one solid each.", f"Body bei 1:{scale} (kleinstes Merkmal {FEATURE[scale] * 1000:g} mm): {de}. Jedes Teil ist ein exaktes Prisma aus den Grundriss- und Höhenzahlen des Autorenskripts; das Gelände ist eine ebene Grundstücksplatte von 34 x 32 m, 1,3 m dick (0,5 m unter den Fundamenten), mit Erdreich, Rasen, Kies und Plattenbelag als je einem Körper."),
           T("Thermal: the envelope parts of the body are the thermal solids of their region (walls per orientation, roof, glazing with frames, sills and door, floor slab with the exposed soffit, plinth, terrain, heat pump); at 1:50 the layered regions name their layers. Structure: floor slab and north wall beam of the back span and of the cantilever are the members, three foundation strips in the plinth and the pipe are the supports, the joint lies where the cantilever starts; the two sliding leaves ride on their tracks.", "Thermik: die Hüllteile des Body sind die thermischen Körper ihrer Region (Wände je Orientierung, Dach, Verglasung mit Rahmen, Fensterbänken und Tür, Bodenplatte mit der freien Untersicht, Sockel, Gelände, Wärmepumpe); bei 1:50 nennen die geschichteten Regionen ihre Schichten. Tragwerk: Bodenplatte und Nordwandscheibe von Rückspannfeld und Auskragung sind die Stäbe, drei Fundamentstreifen im Sockel und das Rohr die Auflager, der Knoten liegt am Beginn der Auskragung; die zwei Schiebeflügel laufen auf ihren Schienen.")]
    if scale == 500:
        dec.append(T("The model is minimal for this scale: massing, recesses, plates, ramps and one pipe.", "Das Modell ist für diesen Massstab minimal: Baumasse, Rücksprünge, Platten, Rampen und ein Rohr."))
    return {"status": "authored", "denominator": scale, "body": body, "thermal": thermal, "structure": st, "decisions": dec}

# ───────────────────────── the document ─────────────────────────
REFS = [
    ("en-1991-1-1", "EN 1991-1-1:2002 Eurocode 1, Part 1-1: densities, self-weight, imposed loads for buildings (category A floors 2.0 kN/m², balconies 4.0 kN/m², reinforced concrete 25 kN/m³)."),
    ("en-1991-1-3", "EN 1991-1-3:2003 Eurocode 1, Part 1-3: snow loads (illustrative lowland value 1.0 kN/m²)."),
    ("en-1991-1-4", "EN 1991-1-4:2005 Eurocode 1, Part 1-4: wind actions (illustrative peak velocity pressure 0.6 kN/m²)."),
    ("en-1992-1-1", "EN 1992-1-1:2004 Eurocode 2, Part 1-1, Table 3.1: C30/37, E_cm = 33 GPa; 7.4.1 deflection limit span/250."),
    ("en-10210-2", "EN 10210-2:2019 Hot finished structural hollow sections, dimensions and sectional properties: CHS 168.3 x 10 (A 49.7 cm², I 1564 cm⁴, 39.0 kg/m), S355."),
    ("en-iso-6946", "EN ISO 6946:2017 Building components, thermal resistance and thermal transmittance (surface resistances R_si 0.13, R_se 0.04 m²K/W)."),
    ("en-iso-10456", "EN ISO 10456:2007 Building materials and products, tabulated design values (concrete 2.3 W/mK, mineral wool 0.035 W/mK, render 0.87 W/mK)."),
    ("en-iso-13370", "EN ISO 13370:2017 Thermal performance of buildings, heat transfer via the ground (soil 1.5 W/mK)."),
    ("en-673", "EN 673:2011 Glass in building, determination of thermal transmittance: triple glazing 4/18/4/18/4 argon with two low-e coatings, U_g 0.6 W/m²K."),
    ("en-iso-10077-2", "EN ISO 10077-2:2017 Thermal performance of windows, doors and shutters, numerical method for frames."),
    ("en-16612", "EN 16612:2019 Glass in building, load resistance of glass panes (laminated safety glass 2 x 10 mm of free-standing barriers)."),
    ("en-338", "EN 338:2016 Structural timber, strength classes (larch C24: mean density about 600 kg/m³ incl. moisture, E 11 GPa)."),
    ("din-18065", "DIN 18065:2020 Stairs in buildings: rise at most 190 mm, going at least 260 mm, step rule 2 R + G = 590 to 650 mm."),
    ("sia-358", "SIA 358:2010 Railings and parapets: guards from a fall height of 1.0 m, height at least 1.0 m."),
    ("vdi-4645", "VDI 4645:2018 Heat pump systems in single- and multi-family houses (air-to-water unit of 8 kW heating capacity, about 2.8 kW electrical input)."),
    ("ral-1023", "RAL 1023 Verkehrsgelb / traffic yellow, RAL Classic colour collection."),
    ("din-1356-1", "DIN 1356-1:1995 Construction drawings, kinds, contents and principles of presentation (floor plans cut 1 m above the floor, section pens, hatches)."),
]

SLIDE = 13.0 - SLIDER_SPLIT - 0.1   # travel of the sliding leaf of the south glazing
LAYOUT_LIVE = '"layout"' in open(os.path.join(HERE, *[".."] * 9, "🎓️teaching", "🏛️architecture", "🧍️staffage", "🧬️schema", "🔣️.json")).read()

def document():
    M = masses()
    scenes = {s: scene(s) for s in (50, 100, 200, 500)}
    hx, hy, hz = BONES["house"]
    total = round(sum(v[0] for v in M.values()), 1)
    sec = {"areaM2": WALL_BEAM_A, "secondMomentM4": round(WALL_BEAM_I, 4), "extremeFibreM": WALL_BEAM_C, "material": "concrete", "title": T("North wall beam, reinforced concrete 200 x 3600 mm", "Nordwand als Wandscheibe, Stahlbeton 200 x 3600 mm")}
    um = lambda b, L, ref: {"kg": M[b][0], "comX": r5(L / 2), "comY": 0, "distribution": "uniform", "source": "authored-estimate", "reference": ref}
    at = lambda b: {"x": r5(BONES[b][0] - hx), "y": r5(BONES[b][1] - hy), "z": r5(BONES[b][2] - hz)}
    bones = [
        {"id": "site", "parent": None, "title": T("Site (fixed root, the garden plot)", "Grundstück (feste Wurzel, das Gartengrundstück)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 17, "joint": {"type": "fixed"}},
        {"id": "house", "parent": "site", "title": T("House on its plinth (back span of the bar, line of the north wall beam in the floor slab)", "Haus auf seinem Sockel (Rückspannfeld des Riegels, Linie der Nordwandscheibe in der Bodenplatte)"), "x": hx, "y": hy, "z": hz, "angleDeg": 0, "lengthM": CX - 0.5, "joint": {"type": "fixed"}, "mass": um("house", CX - 0.5, "en-1991-1-1"), "section": sec},
        {"id": "cantilever", "parent": "house", "title": T("Cantilever of the bar over the lawn", "Auskragung des Riegels über dem Rasen"), "x": CX - 0.5, "y": 0, "angleDeg": 0, "lengthM": 4.8, "joint": {"type": "fixed"}, "mass": um("cantilever", 4.8, "en-1991-1-1"), "section": sec},
        {"id": "slider", "parent": "house", "title": T("Sliding leaf of the south glazing in front of the dining area", "Schiebeflügel der Südverglasung vor dem Essplatz"), **at("slider"), "angleDeg": 0, "lengthM": 13.0 - SLIDER_SPLIT, "joint": {"type": "prismatic", "axisDeg": 180, "minM": 0, "maxM": SLIDE}, "mass": {"kg": M["slider"][0], "comX": (13.0 - SLIDER_SPLIT) / 2, "comY": 1.2, "distribution": "point", "source": "authored-estimate", "reference": "en-673"}},
        {"id": "loggia-slider", "parent": "house", "title": T("Sliding middle leaf of the glass front to the loggia", "Mittlerer Schiebeflügel der Glasfront zur Loggia"), **at("loggia-slider"), "angleDeg": 0, "lengthM": 0.1, "joint": {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": 0, "swayMinM": 0, "swayMaxM": (BAR_W - 2 * T_WALL) / 3}, "mass": {"kg": M["loggia-slider"][0], "comX": 0, "comY": 1.35, "distribution": "point", "source": "authored-estimate", "reference": "en-673"}},
    ]
    anchors = [
        {"id": "foundation-west", "bone": "house", "x": 0.25, "y": 0, "z": -2.95, "kind": "support", "title": T("Strip foundation under the west end of the bar", "Streifenfundament unter dem Westende des Riegels"), "support": "pin"},
        {"id": "foundation-east", "bone": "house", "x": CX - 1.25, "y": 0, "z": -2.95, "kind": "support", "title": T("Strip foundation at the plinth edge where the cantilever starts", "Streifenfundament an der Sockelkante, wo die Auskragung beginnt"), "support": "pin"},
        {"id": "foundation-south", "bone": "house", "x": 2.75, "y": 0, "z": r5(-WING_L + 0.75 - 6.2), "kind": "support", "title": T("Strip foundation under the south end of the night wing", "Streifenfundament unter dem Südende des Schlaftrakts"), "support": "pin"},
        {"id": "pipe-prop", "bone": "cantilever", "x": r5(PIPE_X - CX), "y": r5(UPSTAND + 0.4 - 0.675), "z": r5(BAR_W - T_WALL / 2 - 6.2), "kind": "support", "title": T("The yellow pipe carries the tip of the north wall beam on its saddle plate", "Das gelbe Rohr trägt die Spitze der Nordwandscheibe auf seinem Sattelblech"), "support": "roller"},
        {"id": "tip-facade", "bone": "cantilever", "x": 5.0, "y": 1.6, "kind": "load", "title": T("Centre of the tip facade", "Mitte der Stirnfassade")},
    ]
    mats = []
    for id, (en, de, em, ab, rho, lam, cp, Emod, ref, tone, colour, opacity) in MATS.items():
        m = {"id": id, "title": T(en, de), "emissivity": em, "solarAbsorptivity": ab, "densityKgM3": rho, "conductivityWmK": lam, "specificHeatJKgK": cp, "colour": colour, "source": "literature", "reference": ref}
        if opacity:
            m["opacity"] = opacity
        if Emod:
            m["elasticModulusPa"] = Emod
        mats.append(m)
    tag = lambda id, de: {"id": id, "title": T(id.replace("-", " "), de)}
    asset = {
        "id": "garden-veranda-house", "category": "houses",
        "title": T(NAME_EN, NAME_DE),
        "summary": T("A single-storey L-shaped bungalow of 204 m² on a flat garden plot, entered from the north: a white rendered day bar of 19 x 6.5 m with hall, kitchen, dining and living in a row that floats on a recessed plinth and cantilevers 5 m over the lawn between two storey-high wall beams with a row of four tiny windows each, ending in a loggia behind a frameless glass front and a glass-plate railing; a night wing of 6.5 x 12.4 m with three bedrooms and two bathrooms along a glazed corridor; a larch veranda on a solid substructure that follows both inner faces of the L, with a seating step round its open edges and steps at both ends; a stair along the north face up to the roof terrace; and one traffic-yellow pipe (CHS 168.3 x 10) that rises from the front garden in one quarter circle of 5.15 m radius, carries the north-east corner of the cantilever on a saddle plate and runs on round the roof terrace as its glass-filled railing; flat roofs, triple glazing, heat pump.",
                     "Ein eingeschossiger L-förmiger Bungalow von 204 m² auf einem ebenen Gartengrundstück, von Norden erschlossen: ein weiss verputzter Tagesriegel von 19 x 6,5 m mit Eingangshalle, Kochen, Essen und Wohnen in einer Reihe, der auf einem zurückgesetzten Sockel schwebt und zwischen zwei geschosshohen Wandscheiben mit je einer Reihe von vier winzigen Fenstern 5 m über den Rasen auskragt und in einer Loggia hinter einer rahmenlosen Glasfront und einer Glasplattenbrüstung endet; ein Schlaftrakt von 6,5 x 12,4 m mit drei Schlafzimmern und zwei Bädern an einem verglasten Flur; eine Lärchenveranda auf massivem Unterbau, die beiden Innenseiten des L folgt, mit einer Sitzstufe um ihre offenen Ränder und Treppen an beiden Enden; eine Treppe an der Nordfassade hinauf zur Dachterrasse; und ein verkehrsgelbes Rohr (RHP 168,3 x 10), das in einem Viertelkreis von 5,15 m Radius aus dem Vorgarten steigt, die nordöstliche Ecke der Auskragung auf einem Sattelblech trägt und als glasgefülltes Geländer die Dachterrasse umläuft; Flachdächer, Dreifachverglasung, Wärmepumpe."),
        "tags": [tag("house", "Haus"), tag("single-family", "Einfamilienhaus"), tag("bungalow", "Bungalow"), tag("garden", "Garten"), tag("plain", "Ebene"), tag("cantilever", "Auskragung"), tag("veranda", "Veranda"), tag("roof-terrace", "Dachterrasse"), tag("loggia", "Loggia"), tag("pipe-column", "Rohrstütze"), tag("concrete", "Beton"), tag("flat-roof", "Flachdach")],
        "provenance": {"author": "Semio staffage house authors (03)", "method": "handcrafted", "created": "2026-12-10", "references": [{"id": i, "citation": c} for i, c in REFS],
                       "notes": T("Levels in world metres above the lawn: plinth to 0.55, floor slab 0.55 to 0.80, finished floor 1.00 (the ±0.00 of the drawings), ceiling 3.70, roof finish 4.15, parapet 4.65, handrail axis 5.15, raised north parapet 5.30; site plate cut at -1.30, 0.5 m below the foundations at -0.80. The plan north is +z (up the page), the cantilever points east (+x), the entrance lies in the north face. dimensions.heightM, widthM and depthM are those of the site model, the house together with its 34 m by 32 m site plate from -1.30 to the coping of the raised parapet at 5.32; dimensions.massKg is the house without the soil of the site block; the plinth and the substructure of the veranda count 30 % of their envelopes as concrete. The guest WC, an inner room, is ventilated mechanically; both bathrooms have a high window.",
                                  "Höhen in Weltmetern über dem Rasen: Sockel bis 0,55, Bodenplatte 0,55 bis 0,80, Fertigboden 1,00 (das ±0,00 der Zeichnungen), Decke 3,70, Dachbelag 4,15, Attika 4,65, Handlaufachse 5,15, erhöhte Nordattika 5,30; Geländeplatte bei -1,30 geschnitten, 0,5 m unter den Fundamenten auf -0,80. Plan-Norden ist +z (oben), die Auskragung zeigt nach Osten (+x), der Eingang liegt in der Nordfassade. dimensions.heightM, widthM und depthM sind die des Geländemodells, das Haus samt seiner Geländeplatte von 34 m mal 32 m von -1,30 bis zur Abdeckung der erhöhten Attika auf 5,32; dimensions.massKg ist das Haus ohne das Erdreich des Geländeblocks; der Sockel und der Unterbau der Veranda zählen 30 % ihrer Hülle als Beton. Das Gäste-WC, ein Innenraum, ist mechanisch belüftet; beide Bäder haben ein hochliegendes Fenster.")},
        "dimensions": {"heightM": r5(GUARD + COPING - DATUM), "widthM": PLOT_X[1] - PLOT_X[0], "depthM": PLOT_Z[1] - PLOT_Z[0], "massKg": total},
        "materials": mats,
        "rig": {"kind": "structural", "root": "site", "bones": bones},
        "anchors": anchors,
        "representations": {str(s): representation(s, scenes[s]) for s in (50, 100, 200, 500)},
        "symbols": [],
        "poses": poses(),
        "clips": clips(),
        "thermal": {"environment": {"airTempC": 0, "meanRadiantTempC": 0, "skyTempC": -12, "groundTempC": 4, "relativeHumidity": 0.8, "windMS": 3, "windDirectionDeg": 180, "solarWM2": 400, "diffuseFraction": 0.25, "pressurePa": 101325},
                    "passengers": [], "operating": [], "regions": regions(), "emitters": [],
                    "assumptions": [T("Winter reference case: air 0 °C, clear sky -12 °C, west wind 3 m/s, 400 W/m² on sunlit surfaces; interior 20 °C behind every conditioned element with R_si 0.13 m²K/W.", "Winter-Referenzfall: Luft 0 °C, klarer Himmel -12 °C, Westwind 3 m/s, 400 W/m² auf besonnten Flächen; Innenraum 20 °C hinter jedem konditionierten Bauteil mit R_si 0,13 m²K/W."),
                                    T("Walls and roof U 0.20 W/m²K (160 mm mineral wool 035), floor over the cantilever U 0.36 W/m²K, triple glazing U_g 0.6 W/m²K; nameplates: heat pump 2.8 kW electrical input, LED lighting 0.6 kW.", "Wände und Dach U 0,20 W/m²K (160 mm Mineralwolle 035), Boden über der Auskragung U 0,36 W/m²K, Dreifachverglasung U_g 0,6 W/m²K; Typenschilder: Wärmepumpe 2,8 kW elektrische Aufnahme, LED-Beleuchtung 0,6 kW.")]},
        "structure": {"gravityMS2": 9.81, "dynamics": "quasi-static", "supports": ["foundation-west", "foundation-east", "foundation-south", "pipe-prop"],
                      "assumptions": [T("The house is one rigid body on three strip foundations of the plinth and on the yellow pipe, whose saddle plate carries the north-east corner of the cantilever; the member line is the north wall beam (reinforced concrete 200 x 3600 mm, E 33 GPa) that back-spans 13.5 m over the plinth and cantilevers 4.8 m, the pipe (CHS 168.3 x 10, S355) props its tip.", "Das Haus ist ein starrer Körper auf drei Streifenfundamenten des Sockels und auf dem gelben Rohr, dessen Sattelblech die nordöstliche Ecke der Auskragung trägt; die Stablinie ist die Nordwandscheibe (Stahlbeton 200 x 3600 mm, E 33 GPa), die 13,5 m über dem Sockel rückverankert ist und 4,8 m auskragt, das Rohr (RHP 168,3 x 10, S355) stützt ihre Spitze."),
                                      T("Loads are line loads of the 6.1 m wide bar; the south wall of the cantilever is a second storey-high wall beam with four tiny windows like the north one.", "Lasten sind Linienlasten des 6,1 m breiten Riegels; die Südwand der Auskragung ist eine zweite geschosshohe Wandscheibe mit vier winzigen Fenstern wie die Nordwand.")], "clinical": False},
        "volumes": {str(s): volume(s, scenes[s], M) for s in (50, 100, 200, 500)},
        "presentation": {"defaultPose": "self-weight", "defaultClip": "sun-and-shade", "defaultScale": 100},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "building": {
            "site": {"terrain": "plain", "access": "garden", "slopePercent": 0, "terrainSolids": ["terrain-soil", "terrain-bed", "terrain-bed-pipe", "terrain-lawn", "terrain-gravel", "terrain-paving"]},
            "storeys": [{"id": "ground-floor", "title": T("Ground floor", "Erdgeschoss"), "floorLevelM": FFL, "heightM": CEIL - FFL, "belowGrade": False, **({"layout": layout()} if LAYOUT_LIVE else {})}],
            "cantilevers": [{"id": "east-cantilever", "storey": "ground-floor", "spanM": CANT, "structure": "bridge-wall", "roof": "balcony"}],
            "pipes": [{"id": "yellow-pipe", "role": "column-and-railing", "colour": T("traffic yellow", "Verkehrsgelb"), "ral": "RAL 1023", "outerDiameterM": PIPE_D}],
            "features": ["veranda", "loggia", "roof-balcony"],
            "grossFloorAreaM2": BAR_L * BAR_W + WING_L * WING_W,
        },
        "completion": "authored",
    }
    return {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}

def probe_of(doc):
    """🧪 The copy the validator accepts until the schema knows houses: category components, no building, no drawings, no cut marks."""
    p = json.loads(json.dumps(doc))
    a = p["asset"]
    a["category"] = "components"
    a.pop("building", None)
    for r in a["representations"].values():
        r.pop("drawings", None)
    return p

if __name__ == "__main__":
    doc = document()
    with open(os.path.join(HERE, "🔣️.json"), "w") as f:
        json.dump(doc, f, ensure_ascii=False, separators=(",", ":"))
    os.makedirs(os.path.join(HERE, "🗑️generated"), exist_ok=True)
    with open(os.path.join(HERE, "🗑️generated", "probe.json"), "w") as f:
        json.dump(probe_of(doc), f, ensure_ascii=False, separators=(",", ":"))
    a = doc["asset"]
    print("mass", a["dimensions"]["massKg"], {b["id"]: b.get("mass", {}).get("kg") for b in a["rig"]["bones"]})
    for s in ("50", "100", "200", "500"):
        r, v = a["representations"][s], a["volumes"][s]
        print(s, "body", len(v["body"]), "thermal", len(v["thermal"]), "structure", len(v["structure"]), "views", [len(r["geometry"][k]) for k in ("elevation", "front", "plan")], "drawings", [(d["id"], len(d["geometry"])) for d in r["drawings"]])
