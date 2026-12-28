"""🗺️ The design of `corner-football-house` as numbers: levels, outlines, rooms, interior walls, openings, furniture and stairs of both storeys. Walls, solids, drawings, labels and the layout block are all generated from this file.

Frame: plan x to the right (west, towards the corner street), z up the page (south, towards the pool garden); north is -z (the side street), east is -x (the rear garden).
@see author-corner-football-house.py"""
import math
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "shell"))
import shell
from kernel import Face, area, rect

ANGLE = 75.0
K = 1.0 / math.tan(math.radians(ANGLE))
SIN = math.sin(math.radians(ANGLE))
HALF, WALL = 7.6, shell.WALL
ZI = HALF - WALL
SK = WALL / SIN
RELIEF, SKIN, CORE, LINING = 0.03, 0.03 + shell.OUTER, WALL - shell.INNER, 0.03
PANE_T, FRAME_AT, FRAME_T = 0.048, 0.15, 0.07
PART, SPINE = 0.15, 0.125
Y_DATUM, Y_SOIL_TOP, Y_FOUND, Y_TERRACE = -2.15, -0.30, -1.0, 0.13
Y_GF, Y_GF_CEIL, Y_SOFFIT = 0.15, 2.95, 2.75
Y_US, Y_US_CEIL = 3.40, 6.20
Y_ROOF, Y_PARAPET, Y_FENCE = 6.75, 7.85, 10.75
Y_UNDER = Y_SOFFIT + shell.OUTER
FLOOR = {part: (a, b) for part, a, b in shell.slab(Y_GF_CEIL, Y_US)}
ROOF = {part: (a, b) for part, a, b in shell.slab(Y_US_CEIL, Y_ROOF, True)}
BASE = {part: (a, b) for part, a, b in shell.slab(Y_SOIL_TOP, Y_GF)}
COPING_T, Y_NOSE_RAIL = 0.02, 7.85
US_LEN, CANT = 28.4, 8.0
X_GF_FRONT, X_GF_REAR = US_LEN - CANT, 5.0
X_GLASS, X_EAST_GLASS, X_TERRACE = 25.2, 2.0, 19.5
RAIL = 0.10
PITCH = (1.3, 21.3, -6.0, 6.0)
FENCE_X = (0.2, 22.4)
RIBS, GATE = 7, (-5.6, -4.4)
PIPE_R, RAIL_R = 0.05715, 0.03015
STAIR = dict(x0=15.6, risers=19, going=0.29, z=(-1.225, -SPINE), width=1.1, well=14.5)
ROOF_STAIR = dict(x0=21.75, risers=19, going=0.27, z=(-ZI, -6.2), width=1.0)
SWING, SWING_ROPE = (23.0, 4.2), 2.25
POOL_O, POOL_W = (8.6, 13.0, 9.9, 12.7), (8.8, 12.8, 10.1, 12.5)
POOL_FLOOR, POOL_DEPTH, POOL_LEVEL = -1.65, -1.45, 0.03
TERRACE_Z = 13.6
SITE_X0, SITE_Z0, SITE_Z1 = -6.0, -15.6, 18.6
KERB_Z, KERB_X = -12.1, 34.4
STREET_W, KERB_W, STREET_DROP = 3.5, 0.15, 0.03
DINING = (9.0, 12.8)
SLIDE = ((DINING[0] + DINING[1]) / 2, 0.9)
PLAY_Z, PLAY_X = -1.75, 16.4
STEP = (-2.4, 0.1, 1.4)
PAD, BED_X = (20.4, 25.6, 2.4, 6.0), 26.2
LOUNGERS = ((5.8, 7.8, 10.3, 11.0), (5.8, 7.8, 11.5, 12.2))
CAR = (22.4, 27.0, -6.3, -4.4)
SPLASH = 0.4
SEC_A, SEC_B, SEC_C = -0.7, 11.7, 22.6
FOOTING = 3.0
D = 2.1


def xg(z):
    return X_GF_FRONT - (z + HALF) * K


def xn(z):
    return US_LEN - (z + HALF) * K


def xa(z):
    return X_GLASS - (z + HALF) * K


def xk(z):
    return KERB_X - (z + HALF) * K


def xo(z):
    return KERB_X + STREET_W / SIN - (z + HALF) * K


def gi(z):
    return xg(z) - SK


def xr(z):
    return xn(z) - RAIL / SIN


def ai(z):
    return xa(z) - 0.07 / SIN


XN_N, XN_S = xn(-ZI), xn(ZI)
GF = [(X_GF_REAR, -HALF), (X_GF_FRONT, -HALF), (xg(HALF), HALF), (X_GF_REAR, HALF)]
US = [(0.0, -HALF), (xn(-HALF), -HALF), (xn(HALF), HALF), (0.0, HALF)]
SITE = [(SITE_X0, SITE_Z0), (xo(SITE_Z0), SITE_Z0), (xo(SITE_Z1), SITE_Z1), (SITE_X0, SITE_Z1)]
GX = X_GF_REAR + WALL
G, U = "ground-floor", "upper-floor"
LEVEL = {G: Y_GF, U: Y_US}

ROOMS = [
    (G, "kitchen", "kitchen", "Kitchen", "Kochen", rect(GX, 8.0, SPINE, ZI), None),
    (G, "dining", "dining", "Dining", "Essen", rect(8.0, 12.9, SPINE, ZI), None),
    (G, "living", "living", "Living", "Wohnen", [(12.9, SPINE), (gi(SPINE), SPINE), (gi(ZI), ZI), (12.9, ZI)], None),
    (G, "hall", "entrance", "Entrance hall", "Eingangshalle", [(13.65, -4.1), (gi(-4.1), -4.1), (gi(-SPINE), -SPINE), (15.6, -SPINE), (15.6, -1.325), (13.65, -1.325)], None),
    (G, "corridor", "corridor", "Corridor", "Flur", [(GX, -2.75), (13.65, -2.75), (13.65, -1.325), (10.38, -1.325), (10.38, -SPINE), (8.15, -SPINE), (8.15, -1.4), (GX, -1.4)], None),
    (G, "cloakroom", "storage", "Cloakroom", "Garderobe", rect(13.65, 15.9, -5.6, -4.25), None),
    (G, "wc", "wc", "WC", "WC", rect(13.65, 15.9, -ZI, -5.75), None),
    (G, "office", "study", "Office", "Büro", [(16.05, -ZI), (gi(-ZI), -ZI), (gi(-4.25), -4.25), (16.05, -4.25)], None),
    (G, "technical", "technical", "Plant room", "Technikraum", rect(11.25, 13.5, -ZI, -2.9), None),
    (G, "guest", "guest", "Guest room", "Gästezimmer", rect(GX, 9.0, -ZI, -2.9), None),
    (G, "shower", "bathroom", "Shower room", "Duschbad", rect(9.15, 11.1, -ZI, -2.9), None),
    (G, "pantry", "pantry", "Pantry", "Vorratsraum", rect(GX, 8.0, -1.25, -SPINE), None),
    (U, "loggia-east", "loggia", "Loggia", "Loggia", rect(RAIL, X_EAST_GLASS, -ZI, ZI), None),
    (U, "child-1", "bedroom", "Child's room 1", "Kinderzimmer 1", rect(2.05, 6.45, -ZI, -2.5), None),
    (U, "child-2", "bedroom", "Child's room 2", "Kinderzimmer 2", rect(2.05, 6.45, -2.35, 2.35), None),
    (U, "child-3", "bedroom", "Child's room 3", "Kinderzimmer 3", rect(2.05, 6.45, 2.5, ZI), None),
    (U, "corridor-upper", "corridor", "Corridor", "Flur", rect(6.65, 7.85, -5.0, ZI), None),
    (U, "linen", "storage", "Linen", "Wäsche", rect(6.65, 7.85, -ZI, -5.15), None),
    (U, "bath", "bathroom", "Bathroom", "Bad", rect(8.0, 11.1, -ZI, -2.9), None),
    (U, "laundry", "laundry", "Laundry", "Waschküche", rect(11.25, 13.5, -ZI, -2.9), None),
    (U, "wc-upper", "wc", "WC", "WC", rect(13.65, 14.8, -ZI, -5.1), None),
    (U, "lobby-upper", "storage", "Lobby", "Vorraum", rect(13.65, 14.8, -4.95, -2.9), None),
    (U, "play", "hobby", "Playroom", "Spielzimmer", [(14.95, -ZI), (X_TERRACE, -ZI), (X_TERRACE, PLAY_Z), (PLAY_X, PLAY_Z), (PLAY_X, -2.9), (14.95, -2.9)], None),
    (U, "gallery", "gallery", "Gallery", "Galerie", [(7.85, -2.75), (PLAY_X - PART, -2.75), (PLAY_X - PART, PLAY_Z + PART), (X_TERRACE, PLAY_Z + PART), (X_TERRACE, -SPINE), (14.6, -SPINE), (14.6, -1.325), (10.38, -1.325), (10.38, -SPINE), (7.85, -SPINE)], None),
    (U, "terrace", "terrace", "Terrace", "Terrasse", [(X_TERRACE + PART, -ZI), (xr(-ZI), -ZI), (xr(-SPINE), -SPINE), (X_TERRACE + PART, -SPINE)], None),
    (U, "master", "bedroom", "Master bedroom", "Elternzimmer", [(17.15, SPINE), (ai(SPINE), SPINE), (ai(ZI), ZI), (17.15, ZI)], None),
    (U, "dressing", "dressing", "Dressing room", "Ankleide", rect(14.05, 17.0, SPINE, 4.35), "master"),
    (U, "master-bath", "bathroom", "Master bath", "Elternbad", rect(14.05, 17.0, 4.5, ZI), "master"),
    (U, "loggia-master", "loggia", "Loggia", "Loggia", [(xa(SPINE), SPINE), (xr(SPINE), SPINE), (xr(ZI), ZI), (xa(ZI), ZI)], None),
]
VOID = rect(8.0, 13.85, SPINE, ZI)
LABEL_AT = {"shower": (10.3, -5.55), "hall": (16.2, -2.9), "corridor": (8.6, -2.05), "gallery": (9.1, -2.0), "corridor-upper": (7.25, 1.5), "living": (14.9, 1.6), "dining": (10.2, 6.3), "kitchen": (6.9, 5.6), "terrace": (23.9, -3.4), "master": (20.2, 2.2), "loggia-east": (1.05, 0.0), "loggia-master": (23.6, 3.6), "guest": (7.3, -4.3), "cloakroom": (14.875, -4.9), "wc": (14.8, -6.1), "office": (17.6, -5.4), "child-1": (3.6, -4.6), "child-2": (3.6, 0.3), "child-3": (3.6, 4.6), "play": (17.2, -4.9), "bath": (9.4, -4.2), "laundry": (12.4, -5.2), "technical": (12.4, -4.5), "dressing": (15.7, 2.6), "master-bath": (15.45, 6.0), "pantry": (6.7, -0.99), "lobby-upper": (14.26, -3.16), "wc-upper": (14.225, -6.0), "linen": (7.25, -6.2)}
LETTERED_AT = {(100, "technical"): (12.75, -4.5), (100, "pantry"): (6.7, -0.985), (100, "shower"): (10.3, -5.8), (100, "wc-upper"): (14.125, -6.0), (100, "lobby-upper"): (14.26, -3.21)}

WALLS = [
    (G, "gf-spine", (GX, None, -SPINE, SPINE), "shell", None, "gi"),
    (G, "gf-band", (GX, 13.5, -2.9, -2.75), "partition", None, None),
    (G, "gf-hall-east", (13.5, 13.65, -ZI, -2.75), "partition", None, None),
    (G, "gf-hall-north", (13.65, 19.0, -4.25, -4.1), "partition", None, "gi"),
    (G, "gf-wc-south", (13.65, 15.9, -5.75, -5.6), "partition", None, None),
    (G, "gf-cloak-west", (15.9, 16.05, -ZI, -4.25), "partition", None, None),
    (G, "gf-guest-west", (9.0, 9.15, -ZI, -2.9), "partition", None, None),
    (G, "gf-technical-east", (11.1, 11.25, -ZI, -2.9), "partition", None, None),
    (G, "gf-pantry-north", (GX, 8.15, -1.4, -1.25), "partition", None, None),
    (G, "gf-pantry-west", (8.0, 8.15, -1.25, -SPINE), "partition", None, None),
    (G, "gf-stair-wall", (10.38, 13.65, -1.325, -1.225), "partition", None, None),
    (U, "us-spine", (13.85, None, -SPINE, SPINE), "shell", None, "xr"),
    (U, "us-void-rail-north", (8.0, 13.85, -SPINE, SPINE), "partition", 1.0, None),
    (U, "us-void-rail-east", (7.85, 8.0, -SPINE, ZI), "partition", 1.0, None),
    (U, "us-rooms-wall", (6.45, 6.65, -ZI, ZI), "shell", None, None),
    (U, "us-child-wall-1", (X_EAST_GLASS + 0.05, 6.45, -2.5, -2.35), "partition", None, None),
    (U, "us-child-wall-2", (X_EAST_GLASS + 0.05, 6.45, 2.35, 2.5), "partition", None, None),
    (U, "us-linen-wall", (6.65, 7.85, -5.15, -5.0), "partition", None, None),
    (U, "us-bath-east", (7.85, 8.0, -ZI, -2.75), "partition", None, None),
    (U, "us-band", (8.0, PLAY_X, -2.9, -2.75), "partition", None, None),
    (U, "us-play-jog", (PLAY_X - PART, PLAY_X, -2.75, PLAY_Z + PART), "partition", None, None),
    (U, "us-play-south", (PLAY_X, X_TERRACE, PLAY_Z, PLAY_Z + PART), "partition", None, None),
    (U, "us-bath-west", (11.1, 11.25, -ZI, -2.9), "partition", None, None),
    (U, "us-laundry-west", (13.5, 13.65, -ZI, -2.9), "partition", None, None),
    (U, "us-wc-north", (13.65, 14.8, -5.1, -4.95), "partition", None, None),
    (U, "us-study-east", (14.8, 14.95, -ZI, -2.9), "partition", None, None),
    (U, "us-master-wall", (17.0, 17.15, SPINE, ZI), "partition", None, None),
    (U, "us-dressing-wall", (14.05, 17.0, 4.35, 4.5), "partition", None, None),
    (U, "us-void-west", (13.85, 14.05, SPINE, ZI), "shell", None, None),
    (U, "us-well-rail", (10.38, 14.6, -1.325, -1.225), "partition", 1.0, None),
    (U, "us-well-end", (14.5, 14.6, -1.225, -SPINE), "partition", 1.0, None),
]

OPENINGS = [
    (G, "passage-hall-living", "passage", "hall", "living", "x", 0.0, 16.3, 17.35, 2.4, None),
    (G, "passage-hall-corridor", "passage", "corridor", "hall", "z", 13.65, -2.75, -1.325, 2.6, None),
    (G, "passage-kitchen-dining", "passage", "kitchen", "dining", "z", 8.0, SPINE, ZI, 2.8, None),
    (G, "passage-dining-living", "passage", "dining", "living", "z", 12.9, SPINE, ZI, 2.8, None),
    (G, "passage-hall-cloakroom", "passage", "hall", "cloakroom", "x", -4.175, 14.35, 15.35, 2.2, None),
    (G, "door-wc", "sliding", "cloakroom", "wc", "x", -5.675, 14.6, 15.4, D, None),
    (G, "door-office", "door", "hall", "office", "x", -4.175, 16.4, 17.3, D, ("start", "office")),
    (G, "door-technical", "door", "corridor", "technical", "x", -2.825, 12.3, 13.2, D, ("end", "technical")),
    (G, "door-shower", "door", "corridor", "shower", "x", -2.825, 9.6, 10.4, D, ("start", "shower")),
    (G, "door-guest", "door", "corridor", "guest", "x", -2.825, 8.0, 8.9, D, ("end", "guest")),
    (G, "door-pantry", "sliding", "corridor", "pantry", "x", -1.325, 6.3, 7.1, D, None),
    (G, "door-dining", "door", "corridor", "dining", "x", 0.0, 8.9, 9.8, D, ("start", "dining")),
    (U, "door-child-1", "door", "corridor-upper", "child-1", "z", 6.55, -4.3, -3.4, D, ("end", "child-1")),
    (U, "door-child-2", "door", "corridor-upper", "child-2", "z", 6.55, -1.65, -0.75, D, ("end", "child-2")),
    (U, "door-child-3", "door", "corridor-upper", "child-3", "z", 6.55, 3.4, 4.3, D, ("start", "child-3")),
    (U, "door-linen", "sliding", "corridor-upper", "linen", "x", -5.075, 6.85, 7.65, D, None),
    (U, "passage-corridor-gallery", "passage", "corridor-upper", "gallery", "z", 7.85, -2.75, -SPINE, 2.8, None),
    (U, "door-bath", "door", "gallery", "bath", "x", -2.825, 8.4, 9.3, D, ("start", "bath")),
    (U, "door-laundry", "door", "gallery", "laundry", "x", -2.825, 11.9, 12.8, D, ("start", "laundry")),
    (U, "door-lobby", "sliding", "gallery", "lobby-upper", "x", -2.825, 13.85, 14.65, D, None),
    (U, "door-wc-upper", "sliding", "lobby-upper", "wc-upper", "x", -5.025, 13.85, 14.65, D, None),
    (U, "door-play", "door", "gallery", "play", "x", -2.825, 15.2, 16.1, D, ("start", "play")),
    (U, "door-terrace", "door", "gallery", "terrace", "z", X_TERRACE + PART / 2, -1.5, -0.6, D, ("end", "gallery")),
    (U, "door-suite", "door", "gallery", "dressing", "x", 0.0, 15.5, 16.4, D, ("start", "dressing")),
    (U, "door-dressing", "door", "master", "dressing", "z", 17.075, 1.2, 2.0, D, ("start", "master")),
    (U, "door-master-bath", "door", "master", "master-bath", "z", 17.075, 5.5, 6.3, D, ("start", "master-bath")),
]
GLAZING = [
    (U, "glazing-child-1", "child-1", "loggia-east", "z", X_EAST_GLASS, -ZI, -2.5, -4.85, True),
    (U, "glazing-child-2", "child-2", "loggia-east", "z", X_EAST_GLASS, -2.35, 2.35, 0.0, False),
    (U, "glazing-child-3", "child-3", "loggia-east", "z", X_EAST_GLASS, 2.5, ZI, 4.85, False),
    (U, "glazing-play", "play", "terrace", "z", X_TERRACE, -ZI, PLAY_Z, -4.5, True),
    (U, "glazing-master", "master", "loggia-master", "skew", None, SPINE, ZI, 3.6, False),
]

FIXTURES = [
    (G, "kitchen-run", "kitchen-run", "kitchen", (GX, 6.0, SPINE, 4.325)),
    (G, "kitchen-island", "island", "kitchen", (7.0, 7.9, 1.2, 3.6)),
    (G, "dining-table", "table", "dining", (10.4, 11.4, 2.4, 5.4)),
    *[(G, f"dining-chair-{k + 1}", "chair", "dining", (x, x + 0.45, z, z + 0.45)) for k, (x, z) in enumerate([(9.85, 2.55 + 0.75 * i) for i in range(4)] + [(11.5, 2.55 + 0.75 * i) for i in range(4)] + [(10.675, 1.85), (10.675, 5.5)])],
    (G, "dining-sideboard", "shelf", "dining", (10.2, 12.2, SPINE, 0.575)),
    (G, "living-sofa", "sofa", "living", (12.9, 13.8, 3.0, 5.8)),
    (G, "living-sofa-return", "sofa", "living", (13.8, 15.6, 2.1, 3.0)),
    (G, "living-table", "other", "living", (14.4, 15.3, 3.8, 4.9)),
    (G, "living-armchair", "armchair", "living", (15.3, 16.1, 5.6, 6.4)),
    (G, "living-shelf", "shelf", "living", (14.45, 16.2, SPINE, 0.475)),
    (G, "shaft-parents", "other", "living", (14.05, 14.45, SPINE, 0.425)),
    (G, "hall-bench", "bench", "hall", (17.4, 18.7, -4.1, -3.65)),
    (G, "hall-console", "shelf", "hall", (13.65, 14.0, -4.0, -2.9)),
    (G, "wc-toilet", "toilet", "wc", (13.75, 14.15, -ZI, -6.6)),
    (G, "wc-basin", "basin", "wc", (15.1, 15.7, -ZI, -6.75)),
    (G, "shaft-wc", "other", "wc", (14.5, 14.8, -ZI, -6.8)),
    (G, "cloakroom-wardrobe", "wardrobe", "cloakroom", (13.65, 14.25, -5.6, -4.25)),
    (G, "cloakroom-shelf", "shelf", "cloakroom", (15.5, 15.9, -5.6, -4.25)),
    (G, "office-desk", "desk", "office", (17.0, 18.6, -ZI, -6.4)),
    (G, "office-shelf", "shelf", "office", (16.05, 16.4, -7.1, -4.7)),
    (G, "heat-pump", "heat-pump", "technical", (11.3, 12.0, -7.15, -6.55)),
    (G, "technical-tank", "tank", "technical", (12.6, 13.4, -7.1, -6.3)),
    (G, "pool-pump", "other", "technical", (12.8, 13.4, -5.6, -5.2)),
    (G, "technical-shelf", "shelf", "technical", (11.25, 11.65, -5.8, -3.6)),
    (G, "shaft-north", "other", "technical", (11.25, 11.55, -3.3, -2.9)),
    (G, "guest-bed", "bed", "guest", (6.6, 8.2, -ZI, -5.2)),
    (G, "guest-wardrobe", "wardrobe", "guest", (GX, 6.6, -3.5, -2.9)),
    (G, "guest-desk", "desk", "guest", (6.75, 7.95, -3.5, -2.9)),
    (G, "shower-tray", "shower", "shower", (10.1, 11.1, -ZI, -6.2)),
    (G, "shower-toilet", "toilet", "shower", (9.4, 9.8, -ZI, -6.6)),
    (G, "shower-basin", "basin", "shower", (9.15, 9.6, -5.5, -4.9)),
    (G, "shower-shelf", "shelf", "shower", (10.7, 11.1, -4.6, -3.2)),
    (G, "pantry-shelf", "shelf", "pantry", (GX, 8.0, -0.5, -SPINE)),
    *[f for n, (za, zb, bed, desk, ward) in enumerate([(-ZI, -2.5, (-ZI, -6.3), (-3.2, -2.5), (-6.5, -4.7)), (-2.35, 2.35, (-2.35, -1.45), (1.65, 2.35), (0.75, 2.35)), (2.5, ZI, (6.3, ZI), (2.5, 3.2), (4.65, 6.25))], 1) for f in ((U, f"child-{n}-bed", "bed", f"child-{n}", (3.1, 5.1, *bed)), (U, f"child-{n}-desk", "desk", f"child-{n}", (2.6, 4.0, *desk)), (U, f"child-{n}-wardrobe", "wardrobe", f"child-{n}", (5.85, 6.45, *ward)))],
    (U, "linen-shelf", "shelf", "linen", (6.65, 7.85, -ZI, -6.8)),
    (U, "bath-tub", "bath", "bath", (8.1, 9.9, -ZI, -6.4)),
    (U, "bath-shower", "shower", "bath", (10.1, 11.1, -ZI, -6.0)),
    (U, "bath-toilet", "toilet", "bath", (10.5, 11.1, -5.3, -4.9)),
    (U, "bath-basin", "basin", "bath", (8.0, 8.5, -5.9, -4.5)),
    (U, "laundry-washer", "washer", "laundry", (11.3, 11.9, -ZI, -6.6)),
    (U, "laundry-dryer", "washer", "laundry", (11.95, 12.55, -ZI, -6.6)),
    (U, "laundry-sink", "basin", "laundry", (12.7, 13.3, -ZI, -6.75)),
    (U, "laundry-shelf", "shelf", "laundry", (11.25, 11.65, -6.2, -4.0)),
    (U, "shaft-north-upper", "other", "laundry", (11.25, 11.55, -3.3, -2.9)),
    (U, "wc-upper-toilet", "toilet", "wc-upper", (13.75, 14.15, -ZI, -6.6)),
    (U, "wc-upper-basin", "basin", "wc-upper", (14.45, 14.8, -6.2, -5.75)),
    (U, "shaft-wc-upper", "other", "wc-upper", (14.5, 14.8, -ZI, -6.8)),
    (U, "lobby-cupboard", "shelf", "lobby-upper", (13.65, 14.0, -4.7, -3.3)),
    (U, "play-table", "desk", "play", (16.9, 18.7, -ZI, -6.4)),
    (U, "play-shelf", "shelf", "play", (14.95, 15.3, -7.1, -4.0)),
    (U, "play-sofa", "sofa", "play", (16.7, 18.7, -2.65, PLAY_Z)),
    (U, "gallery-armchair", "armchair", "gallery", (8.2, 9.0, -1.0, -0.2)),
    (U, "gallery-shelf", "shelf", "gallery", (17.0, 18.6, -0.425, -SPINE)),
    (U, "corridor-seat", "bench", "corridor-upper", (6.65, 7.85, 6.6, ZI)),
    (U, "corridor-shelf", "shelf", "corridor-upper", (7.55, 7.85, 4.6, 6.5)),
    (U, "master-bed", "bed", "master", (17.15, 19.15, 2.7, 4.5)),
    (U, "master-sofa", "sofa", "master", (18.4, 20.2, 6.3, ZI)),
    (U, "master-armchair", "armchair", "master", (20.4, 21.2, 0.5, 1.3)),
    (U, "shaft-parents-upper", "other", "dressing", (14.05, 14.45, SPINE, 0.425)),
    (U, "dressing-wardrobe", "wardrobe", "dressing", (14.65, 17.0, 3.75, 4.35)),
    (U, "dressing-wardrobe-east", "wardrobe", "dressing", (14.05, 14.65, 0.425, 4.35)),
    (U, "master-tub", "bath", "master-bath", (14.1, 15.9, 6.4, ZI)),
    (U, "master-shower", "shower", "master-bath", (14.05, 15.05, 4.5, 5.45)),
    (U, "master-toilet", "toilet", "master-bath", (15.4, 15.8, 4.5, 5.1)),
    (U, "master-basin", "basin", "master-bath", (14.05, 14.55, 5.5, 6.35)),
    (U, "loggia-bench", "bench", "loggia-east", (0.2, 1.6, 6.75, ZI)),
    (U, "loggia-lounger", "other", "loggia-master", (21.75, 23.55, 6.4, 7.1)),
    (U, "terrace-bench", "bench", "terrace", (20.0, 21.6, -0.6, -SPINE)),
    (U, "roof-stair", "other", "terrace", (ROOF_STAIR["x0"], ROOF_STAIR["x0"] + 18 * ROOF_STAIR["going"], -ZI, -6.2)),
]
LOW = {"dining-sideboard": 0.85, "hall-console": 0.9, "gallery-shelf": 0.9, "corridor-shelf": 0.9, "living-shelf": 0.5}


FACES = {
    "north": Face((0.0, -HALF), (1.0, 0.0), (0.0, 1.0)),
    "south": Face((0.0, HALF), (1.0, 0.0), (0.0, -1.0)),
    "east": Face((X_GF_REAR, 0.0), (0.0, 1.0), (1.0, 0.0)),
    "west": Face((xg(0.0), 0.0), (-K * SIN, SIN), (-SIN, -K * SIN)),
    "tail": Face((0.0, 0.0), (0.0, 1.0), (1.0, 0.0)),
    "nose": Face((xn(0.0), 0.0), (-K * SIN, SIN), (-SIN, -K * SIN)),
}
"""🧭️ The six facade planes: the two long bridge walls with the ground storey walls under them, the two cross walls of the ground storey, and the two open ends of the upper storey. Stations run along x, z or, on the slanted planes, along the wall from its middle."""

ROUNDEL, PITCH_UV, ROW_Y, FIGURES = 0.56, (0.8, 0.66), 5.30, {"north": (14.2, 35, 17), "south": (12.1, 30, 17), "east": (0.0, 18, 17), "tail": (0.0, 18, 17), "west": (0.0, 19, 17), "nose": (0.0, 19, 17)}
"""💠️ The roundels pressed into the form: diameter, pitch along and up, height of the row all facades share, and per facade the axis of the field, its columns and its rows."""

LOW_ROW, HIGH_ROW, BOTH_ROWS = (4.34, 4.94), (5.0, 5.6), (4.34, 5.6)
"""📏️ Heights of the windows in the bridge walls: the place of one roundel for somebody who lies or sits, one above eye level, and both."""

OPS = {
    "north": [
        ("child-1", 3.4, 0.6, *LOW_ROW, "win"), ("bath", 9.0, 1.4, *BOTH_ROWS, "win"), ("laundry", 13.0, 0.6, *LOW_ROW, "win"), ("wc-upper", 14.2, 0.6, *HIGH_ROW, "win"), ("play", 17.8, 1.4, *BOTH_ROWS, "win"), ("terrace", 23.0, 0.6, *HIGH_ROW, "fixed"),
        ("shower", 10.2, 1.4, 1.7, 2.3, "win"), ("wc", 14.2, 0.6, 1.7, 2.3, "win"), ("office", 17.8, 1.4, 1.1, 2.3, "win"),
    ],
    "south": [
        ("loggia-east", 0.9, 0.6, *LOW_ROW, "fixed"), ("child-3", 3.3, 0.6, *LOW_ROW, "win"), ("corridor-upper", 7.3, 0.6, *LOW_ROW, "win"), ("void", 10.9, 2.2, 3.68, 5.6, "win"), ("master-bath", 14.9, 0.8, *BOTH_ROWS, "win"), ("master", 19.3, 0.6, *LOW_ROW, "win"), ("loggia-master", 22.5, 0.6, *LOW_ROW, "fixed"),
        ("kitchen", 7.3, 1.4, Y_GF, 2.55, "pair"), ("dining", 10.9, 3.8, Y_GF, 2.55, "panels"), ("living", 14.5, 1.4, Y_GF, 2.55, "pair"),
    ],
    "east": [("kitchen", 5.6, 1.4, Y_GF, 2.55, "pair"), ("kitchen", 2.4, 2.2, 1.1, 2.55, "win"), ("corridor", -2.0, 0.9, Y_GF, 2.55, "gdoor"), ("guest", -4.8, 1.4, 1.1, 2.55, "win")],
    "west": [("hall", -1.2, 1.1, Y_GF, 2.55, "door"), ("hall", -3.2, 1.4, Y_GF, 2.55, "win"), ("office", -6.0, 1.4, Y_GF, 2.55, "win"), ("living", 3.6, 3.0, Y_GF, 2.55, "win")],
    "tail": [], "nose": [],
}
"""🪟️ Every opening of the facades, chosen for its room: room, axis, width, sill and head as levels, kind. Upstairs: at the pillows of two children, over the tub, at the laundry sink, over a toilet, at the play desk, beside the climbing pitch stair, at the bench of the loggia, at the window seat, high in the dining hall, over the parents' tub, at their sofa and at the lounger."""

BEAM = {"north": (X_GF_REAR, xg(-HALF)), "south": (X_GF_REAR, xg(HALF))}
SMALL, SUPPORT_CLEAR, CHORD = 0.6, 1.0, 0.45


def openings(name, upper=None):
    """🔲️ The openings of a facade as (start, end, sill, head, kind, room); `upper` keeps those above or below the soffit."""
    return [(round(c - w / 2, 4), round(c + w / 2, 4), ya, yb, kind, r) for r, c, w, ya, yb, kind in OPS[name] if upper is None or (ya > Y_SOFFIT) == upper]


def beam_faults():
    """🌉️ What weakens a bridge wall: a window beside a support, a large one in a cantilever, a missing chord or a post narrower than the larger window beside it."""
    out = []
    for name, supports in BEAM.items():
        windows = sorted(openings(name, True))
        for a, b, ya, yb, _, r in windows:
            out += [f"{r}: support" for s in supports if a - SUPPORT_CLEAR < s - 1e-6 < s < b + SUPPORT_CLEAR - 1e-6]
            out += [f"{r}: size"] if not supports[0] < a < supports[1] and max(b - a, yb - ya) > SMALL + 1e-6 else []
            out += [f"{r}: chord"] if min(ya - Y_SOFFIT, Y_PARAPET - yb) < CHORD else []
        out += [f"{o[5]}: post" for n, o in zip(windows, windows[1:]) if o[0] - n[1] < max(n[1] - n[0], o[1] - o[0]) - 1e-6]
    return out


def roundels(name, ring, holes):
    """💠️ The roundels of one facade as rings: whole figures inside `ring`, clear of the openings, on one field per facade whose rows run round the whole house."""
    axis, columns, rows = FIGURES[name]
    u, v = (columns + 0.25) * PITCH_UV[0] / 2, (rows + 0.25) * PITCH_UV[1] / 2
    stops = sorted({q[0] for q in ring})
    beyond = [p for a, b in zip(stops, stops[1:]) for low, high in shell.crossing(ring, (a + b) / 2) for p in ((a, b, -99.0, low), (a, b, high, 99.0))]
    return shell.ornament(rect(axis - u, axis + u, ROW_Y - v, ROW_Y + v), beyond + [(a, b, c, d) for a, b, c, d, *_ in holes], PITCH_UV, (ROUNDEL, ROUNDEL), margin=0.07, sides=16)


assert not beam_faults(), beam_faults()


def room(id):
    return next(r for r in ROOMS if r[1] == id)


def centroid(poly):
    a = area(poly)
    cx = sum((p[0] + q[0]) * (p[0] * q[1] - q[0] * p[1]) for p, q in zip(poly, poly[1:] + poly[:1])) / (6 * a)
    cz = sum((p[1] + q[1]) * (p[0] * q[1] - q[0] * p[1]) for p, q in zip(poly, poly[1:] + poly[:1])) / (6 * a)
    return cx, cz


def opening_line(o):
    axis, c, a, b = o[5], o[6], o[7], o[8]
    return [(a, c), (b, c)] if axis == "x" else [(c, a), (c, b)]


def stair_run(s):
    return (s["risers"] - 1) * s["going"]
