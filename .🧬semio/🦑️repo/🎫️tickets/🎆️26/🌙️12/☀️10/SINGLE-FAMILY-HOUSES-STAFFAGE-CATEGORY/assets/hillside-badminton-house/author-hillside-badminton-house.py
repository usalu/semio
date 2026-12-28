"""🏔️ Author script of the staffage house `hillside-badminton-house`: states every hand-chosen number of the house as a named
parameter, derives walls, solids, drawings, labels and the machine-readable layout from the same numbers and writes `🔣️.json` next to itself.

Run: `python3 author-hillside-badminton-house.py`. World frame: x ahead (east), y up, z left (north, uphill); the valley is at -z.
The plan frame of drawings and layout is (x, z - ZC).

@see ../../design.md
@see ../../perfection/brief.md
"""
import json, math, os

HERE = os.path.dirname(os.path.abspath(__file__))
SLUG = "hillside-badminton-house"

SLOPE = 0.40
X_PLOT = (-11.0, 11.0)
Z_PLOT = (-10.0, 25.6)
Z_STREET = -6.0
XO = 4.5
WALL = 0.40
XI = XO - WALL
RC = 0.22
XS = XI + RC
CLEAR = 2.6
FIN = 0.15
LOGGIA = 2.0
GLAZ = 0.16
ZB = 17.5
ZI = ZB - WALL
STOREYS = [
    dict(id="cellar", ffl=0.10, zf=9.0, zb=ZB, en="Entrance floor", de="Eingangsgeschoss"),
    dict(id="ground-floor", ffl=3.10, zf=6.0, zb=ZB, en="Ground floor", de="Erdgeschoss"),
    dict(id="upper-floor", ffl=6.10, zf=3.0, zb=ZB, en="First floor", de="1. Obergeschoss"),
    dict(id="top-floor", ffl=9.10, zf=-3.0, zb=ZB, en="Second floor", de="2. Obergeschoss"),
]
SHORT = {"cellar": "cellar", "ground-floor": "ground", "upper-floor": "upper", "top-floor": "top"}
ROOF_RC = (11.70, 12.00)
ROOF_TOP = 12.25
PARAPET_TOP = 12.60
PARAPET_T = 0.30
COPING = 0.03
PART = 0.15
SP = PART / 2
S0 = 13.76
RISERS = 18
RISE = 3.0 / RISERS
GOING = 0.28
Z_LAND = S0 + 8 * GOING
SX = (1.9, 2.95, 3.05, XI)
STAIR = (SX[0], XI, S0, ZI)
LIFT = (SP, 1.75, S0 + PART, 15.66)
HS = (12.41, 12.56)
HW = (-1.55, -1.4)
ZONE = 6.2
BS = (15.3, 15.45)
DOOR_H = 2.1
WIN = 0.5
WIN_SILL = 1.5
WIN_STEP = 1.5
WIN_GRID = {"east": 0.5, "west": 1.0}
WIN_CLEAR = 0.1
COURT_Z = (-2.6, 13.6)
COURT_C = 5.5
COURT_L, COURT_W = 13.4, 6.1
ARCH_Z = [COURT_Z[0] + 2.7 * k for k in range(7)]
ARCH_R = 0.07
ARCH_FOOT = 4.35
ARCH_RISE = 4.9
ARCH_N = 2.6
NET_DOOR = (-0.5, 0.5, 2.1)
NET_IN = 0.09
VER_Z = (ZB, 22.6)
VER_X = (-XO, XO)
VER_TOP = 9.04
WING_X = 8.2
WING_Z = (21.2, 22.6)
RS_RISERS = 18
RS_RISE = (ROOF_TOP - VER_TOP) / RS_RISERS
RS_Z0 = WING_Z[0] + 0.3
RS_Z1 = RS_Z0 - (RS_RISERS - 1) * GOING
RS_X = (XO, XO + 1.1)
RS_GATE = (RS_Z1 - 1.1, RS_Z1)
PATH_X = (7.0, WING_X)
PATH_FLIGHTS, PATH_N, PATH_LAND = 4, 15, 1.2
PATH_RISE = VER_TOP / (PATH_FLIGHTS * PATH_N)
PATH_GOING = (WING_Z[0] - (PATH_FLIGHTS - 1) * PATH_LAND) / (PATH_FLIGHTS * (PATH_N - 1))
ZC = 8.5
CROP = 3.0
MINT = {50: 0.02, 100: 0.03, 200: 0.07, 500: 0.2}

MATERIALS = [
    ("concrete", "Reinforced concrete C30/37, fair-faced", "Stahlbeton C30/37, Sichtbeton", "#b9b7b0", None, 0.72, 2400, 2.3, 1000),
    ("insulation", "Mineral wool insulation", "Mineralwolldämmung", "#e6d28a", None, 0.9, 100, 0.035, 1030),
    ("cladding", "White render on insulation", "Weisser Putz auf Dämmung", "#efece4", None, 0.93, 1600, 0.6, 1000),
    ("finish", "Screed and floor finish", "Estrich und Bodenbelag", "#c9b694", None, 0.8, 2000, 1.4, 1000),
    ("masonry", "Lightweight masonry partition, plastered", "Leichte Mauerwerkstrennwand, verputzt", "#ebe8e1", None, 0.9, 1400, 0.5, 1000),
    ("glass", "Triple glazing unit 4-16-4-16-4, argon, low-e (U 0.6)", "Dreifachverglasung 4-16-4-16-4, Argon, Low-E (U 0,6)", "#9fc3cc", 0.35, 0.6, 650, 0.03, 750),
    ("safety-glass", "Laminated safety glass of the railings", "Verbundsicherheitsglas der Geländer", "#b5d6d8", 0.25, 0.7, 2500, 1.0, 750),
    ("frame", "Aluminium window frame, thermally broken, anthracite", "Aluminium-Fensterrahmen, thermisch getrennt, anthrazit", "#3a3f43", None, 0.35, 700, 1.5, 880),
    ("coping", "Aluminium coping and sills", "Aluminium-Abdeckungen und Fensterbänke", "#a7abad", None, 0.66, 2700, 160, 900),
    ("steel", "Galvanised steel (stairs, handrails), equivalent density of the hollow parts", "Verzinkter Stahl (Treppen, Handläufe), Ersatzdichte der Hohlteile", "#8d9296", None, 0.55, 1100, 50, 450),
    ("white-steel", "White enamelled steel (appliances)", "Weiss emaillierter Stahl (Geräte)", "#f2f2ee", None, 0.92, 300, 50, 450),
    ("unit", "Casing of the heat pump and the tank", "Gehäuse von Wärmepumpe und Speicher", "#6f767b", None, 0.45, 400, 50, 450),
    ("emerald-steel", "Steel pipe CHS 139.7 x 5 S355, coated emerald green RAL 6001 (equivalent density of the tube)", "Stahlrohr RO 139,7 x 5 S355, smaragdgrün RAL 6001 beschichtet (Ersatzdichte des Rohrs)", "#366735", None, 0.4, 1085, 50, 450),
    ("net", "Knotless polypropylene ball net, anthracite, 45 mm mesh", "Knotenloses Polypropylen-Ballfangnetz, anthrazit, Masche 45 mm", "#2f3437", 0.9, 0.3, 30, 0.2, 1900),
    ("larch", "Larch, untreated", "Lärche, unbehandelt", "#c08a56", None, 0.62, 600, 0.13, 1600),
    ("soil", "Ground, compacted moraine", "Erdreich, verdichtete Moräne", "#8a7560", None, 0.55, 1900, 2.0, 1000),
    ("lawn", "Topsoil with lawn", "Oberboden mit Rasen", "#7f9f5a", None, 0.7, 1500, 1.2, 1500),
    ("gravel", "Gravel bed", "Kiesbett", "#bdb5a4", None, 0.74, 1700, 0.9, 900),
    ("paving", "Concrete pavers", "Betonpflaster", "#c4c0b6", None, 0.78, 2200, 1.6, 1000),
    ("asphalt", "Asphalt", "Asphalt", "#55585b", None, 0.42, 2300, 0.7, 920),
    ("sports-floor", "Acrylic sports floor on elastic layer, green", "Acryl-Sportbelag auf Elastikschicht, grün", "#4c8f74", None, 0.6, 1300, 0.4, 1400),
    ("fitout", "Oak furniture and joinery", "Möbel und Schreinerarbeit in Eiche", "#b88a5b", None, 0.7, 500, 0.2, 1500),
    ("door-leaf", "White door leaf and frame", "Weisses Türblatt mit Zarge", "#f1efe9", None, 0.92, 500, 0.2, 1500),
    ("ceramic", "Sanitary ceramic", "Sanitärkeramik", "#f7f7f4", None, 0.96, 1200, 1.0, 900),
    ("fabric", "Upholstery and bed linen", "Polster und Bettwäsche", "#d9d4c8", None, 0.84, 120, 0.06, 1300),
    ("stone", "Natural stone worktop", "Naturstein-Arbeitsplatte", "#d3ccbd", None, 0.82, 2600, 2.8, 900),
    ("line-paint", "Court line paint, white", "Spielfeld-Linienfarbe, weiss", "#ffffff", None, 0.97, 1300, 0.4, 1400),
]
MAT_TONE = {m[0]: m[5] for m in MATERIALS}
DENS = {m[0]: m[6] for m in MATERIALS if m[0] not in ("soil", "lawn", "gravel", "paving", "asphalt")}
HATCH = {"concrete": "concrete", "insulation": "insulation", "soil": "soil", "larch": "timber"}


def T(en, de):
    return {"en": en, "de": de}


LAY = 0.3
BASE = 0.35
Y_BASE = -BASE
Y_DATUM = Y_BASE - 0.5
LEAN = (LAY * SLOPE / (1 + SLOPE ** 2), LAY / (1 + SLOPE ** 2))
BOX_SOFFIT = STOREYS[1]["ffl"] - 0.52
RW_Z = STOREYS[1]["zf"]


def terrain_y(z):
    return max(0.0, SLOPE * z)


def r6(v):
    return round(v + 0.0, 6)


def gi(s):
    """🪟️ The inner face of the valley front of a storey."""
    return s["zf"] + (LOGGIA + GLAZ if s["id"] != "cellar" else WALL)


def R(x0, x1, z0, z1):
    return [(x0, z0), (x1, z0), (x1, z1), (x0, z1)]


def area(p):
    return abs(sum(p[k][0] * p[(k + 1) % len(p)][1] - p[(k + 1) % len(p)][0] * p[k][1] for k in range(len(p)))) / 2


def rooms(sid):
    """🚪️ The rooms of a storey: (id, en, de, use, outline of the clear inner faces counter-clockwise in (x, z), ensuite of)."""
    lift = ("lift", "Lift", "Aufzug", "corridor", R(LIFT[0], LIFT[1], LIFT[2], LIFT[3]), None)
    back = [(-XI, BS[1]), (-SP, BS[1]), (-SP, LIFT[3] + PART), (LIFT[1], LIFT[3] + PART), (LIFT[1], ZI), (-XI, ZI)]
    hall = [(HW[1], HS[1]), (XI, HS[1]), (XI, S0), (-SP, S0), (-SP, BS[0]), (HW[1], BS[0])]
    wet = R(-XI, HW[0], HS[1], BS[0])
    if sid == "cellar":
        return [("entrance", "Entrance hall", "Eingangshalle", "entrance", [(SP, 11.35), (1.425, 11.35), (1.425, 9.4), (XI, 9.4), (XI, S0), (SP, S0)], None),
                ("wc", "WC", "WC", "wc", R(SP, 1.275, 9.4, 11.2), None), lift,
                ("garage", "Garage", "Garage", "garage", R(-XI, -SP, 9.4, 15.05), None),
                ("technical", "Technical room", "Technikraum", "technical", [(-XI, 15.2), (-SP, 15.2)] + back[2:], None)]
    s = next(q for q in STOREYS if q["id"] == sid); g = gi(s); log = ("loggia", "Loggia", "Loggia", "loggia", R(-XI, XI, s["zf"] + 0.07, s["zf"] + LOGGIA), None)
    if sid == "ground-floor":
        return [("child-room", "Child's room", "Kinderzimmer", "bedroom", R(-XI, -SP, g, HS[0]), None), ("guest-room", "Guest room", "Gästezimmer", "guest", R(SP, XI, g, HS[0]), None),
                ("hall", "Corridor", "Flur", "corridor", hall, None), ("bath", "Shower room", "Duschbad", "bathroom", wet, None), lift,
                ("storage", "Storage", "Abstellraum", "storage", back, None), log]
    if sid == "upper-floor":
        corridor = [(SP, 10.05), (1.275, 10.05), (1.275, HS[1])] + hall[1:] + [(HW[1], HS[1]), (SP, HS[1])]
        return [("master-bedroom", "Parents' room", "Elternzimmer", "bedroom", R(-XI, -SP, g, HS[0]), None), ("child-room", "Child's room", "Kinderzimmer", "bedroom", R(SP, XI, g, 9.9), None),
                ("hall", "Corridor", "Flur", "corridor", corridor, None), ("bath", "Bathroom", "Bad", "bathroom", R(1.425, XI, 10.05, HS[0]), None),
                ("master-bath", "Parents' bathroom", "Elternbad", "bathroom", wet, "master-bedroom"), lift, ("laundry", "Laundry", "Waschküche", "laundry", back, None), log]
    return [("living", "Living", "Wohnen", "living", R(-XI, XI, g, ZONE), None), ("kitchen", "Cooking", "Kochen", "kitchen", R(-XI, 0.0, ZONE, HS[0]), None),
            ("dining", "Dining", "Essen", "dining", R(0.0, XI, ZONE, HS[0]), None), ("hall", "Corridor", "Flur", "corridor", hall[:4] + [(-SP, ZI), (HW[1], ZI)], None),
            ("pantry", "Pantry", "Vorratsraum", "pantry", wet, None), ("wc", "WC", "WC", "wc", R(-XI, HW[0], BS[1], ZI), None), lift,
            ("storage", "Storage", "Abstellraum", "storage", R(LIFT[0], LIFT[1], LIFT[3] + PART, ZI), None), log,
            ("veranda", "Veranda", "Veranda", "terrace", [(VER_X[0], VER_Z[0]), (VER_X[1], VER_Z[0]), (VER_X[1], WING_Z[0]), (WING_X, WING_Z[0]), (WING_X, VER_Z[1]), (VER_X[0], VER_Z[1])], None)]


def partitions(sid):
    """🧱️ The interior walls of a storey: (id, axis, a0, a1, face t0, thickness, material, openings). An opening is (a0, a1, kind, hinge, side, room on the
    minus side, room on the plus side, head height): a door leaf hangs at `hinge` and swings to `side` (+1 towards the larger coordinate across the wall)."""
    c, m = "concrete", "masonry"
    D = lambda a0, a1, hinge, side, lo, hi: (a0, a1, "door", hinge, side, lo, hi, DOOR_H)
    hall = "entrance" if sid == "cellar" else "hall"
    core = [("lift-south", "x", SP, LIFT[1], S0, PART, c, [(0.46, 1.36, "sliding", None, 0, hall, "lift", DOOR_H)]), ("lift-north", "x", SP, LIFT[1], LIFT[3], PART, c, []),
            ("stair-west", "z", S0, ZI, LIFT[1], PART, c, []), ("stair-mid", "z", S0, Z_LAND, SX[1], 0.1, c, [])]
    if sid == "cellar":
        return core + [("spine", "z", 9.4, LIFT[3] + PART, -SP, PART, c, [D(12.4, 13.3, "end", -1, "garage", "entrance")]),
                       ("wc-east", "z", 9.4, 11.35, 1.275, PART, m, []), ("wc-north", "x", SP, 1.275, 11.2, PART, m, [D(0.3, 1.1, "start", 1, "wc", "entrance")]),
                       ("garage-north", "x", -XI, -SP, 15.05, PART, m, [D(-1.3, -0.4, "end", 1, "garage", "technical")]), ("stair-cheek", "x", SX[0], SX[1], S0, 0.1, c, [])]
    s = next(q for q in STOREYS if q["id"] == sid); g = gi(s)
    lw = ("lift-west", "z", S0, LIFT[3] + PART, -SP, PART, c, [])
    if sid == "ground-floor":
        return core + [lw, ("spine", "z", g, HS[0], -SP, PART, c, []),
                       ("hall-south", "x", -XI, XI, HS[0], PART, m, [D(-1.3, -0.4, "end", -1, "child-room", "hall"), D(0.4, 1.3, "start", -1, "guest-room", "hall")]),
                       ("hall-west", "z", HS[1], BS[0], HW[0], PART, m, [D(13.95, 14.75, "start", -1, "bath", "hall")]),
                       ("back-south", "x", -XI, -SP, BS[0], PART, m, [D(-1.3, -0.4, "end", 1, "hall", "storage")])]
    if sid == "upper-floor":
        return core + [lw, ("spine", "z", g, HS[0], -SP, PART, c, [D(10.3, 11.2, "end", -1, "master-bedroom", "hall")]),
                       ("child-north", "x", SP, XI, 9.9, PART, m, [D(0.2, 1.1, "start", -1, "child-room", "hall")]),
                       ("corridor-east", "z", 10.05, HS[0], 1.275, PART, m, [D(10.2, 11.0, "start", 1, "hall", "bath")]),
                       ("hall-south-west", "x", -XI, SP, HS[0], PART, m, [D(-3.0, -2.2, "end", 1, "master-bedroom", "master-bath")]), ("hall-south-east", "x", 1.275, XI, HS[0], PART, m, []),
                       ("hall-west", "z", HS[1], BS[0], HW[0], PART, m, []),
                       ("back-south", "x", -XI, -SP, BS[0], PART, m, [D(-1.3, -0.4, "end", 1, "hall", "laundry")])]
    return core + [("hall-south", "x", -XI, XI, HS[0], PART, m, [D(-3.1, -2.3, "end", 1, "kitchen", "pantry"), (0.1, 1.7, "passage", None, 0, "dining", "hall", 2.3)]),
                   ("hall-west", "z", HS[1], ZI, HW[0], PART, m, [D(15.9, 16.7, "start", -1, "wc", "hall")]), ("pantry-north", "x", -XI, HW[0], BS[0], PART, m, []),
                   ("spine", "z", S0, ZI, -SP, PART, c, [D(16.0, 16.8, "start", 1, "hall", "storage")])]


ENTRANCE = (2.15, 3.25, 2.3)
SIDELIGHT = (3.25, 4.0)
GARAGE_DOOR = (-3.85, -0.25, 2.3)
GARDEN_DOOR = (-1.3, -0.3, 2.1)
NORTH_WIN = (-3.25,)
HEAT_PUMP = (-4.0, -2.9, 16.5, 16.95)
REVEAL = 0.03


def fixtures(sid):
    """🛋️ The furniture and equipment of a storey at real sizes: (id, kind, room, x0, z0, x1, z1, corner radius, tall against the wall)."""
    F = lambda id, kind, room, x0, z0, x1, z1, r=0.0, tall=False: (id, kind, room, x0, z0, x1, z1, r, tall)
    if sid == "cellar":
        return [F("wardrobe", "wardrobe", "entrance", 3.5, 10.7, XI, 12.6, tall=True), F("bench", "bench", "entrance", 1.5, 9.4, 2.05, 9.85),
                F("toilet", "toilet", "wc", 0.475, 9.4, 0.875, 10.0, 0.12), F("basin", "basin", "wc", SP, 10.45, 0.475, 10.95, 0.05),
                F("car", "car", "garage", -3.25, 9.75, -1.4, 14.45, 0.3), F("bicycles", "other", "garage", -0.85, 9.6, -0.15, 11.5), F("shelf", "shelf", "garage", -XI, 14.65, -2.0, 15.05),
                F("heat-pump", "heat-pump", "technical", -4.0, 16.3, -3.2, 17.0), F("tank", "tank", "technical", -3.0, 16.3, -2.3, 17.0, 0.35), F("manifold", "shelf", "technical", 0.3, 16.6, 1.7, 17.05)]
    if sid == "ground-floor":
        return [F("child-bed", "bed", "child-room", -XI, 9.2, -2.1, 10.1), F("child-wardrobe", "wardrobe", "child-room", -XI, 11.81, -2.1, HS[0], tall=True), F("child-desk", "desk", "child-room", -0.775, 10.05, -SP, 11.45),
                F("child-chair", "chair", "child-room", -1.3, 10.5, -0.85, 10.95, 0.05),
                F("guest-bed", "bed", "guest-room", 2.1, 9.0, XI, 10.8), F("guest-wardrobe", "wardrobe", "guest-room", 2.1, 11.81, XI, HS[0], tall=True), F("guest-desk", "desk", "guest-room", SP, 8.5, 0.775, 9.9),
                F("guest-chair", "chair", "guest-room", 0.85, 8.95, 1.3, 9.4, 0.05),
                F("shower", "shower", "bath", -XI, 14.3, -3.1, BS[0], tall=True), F("toilet", "toilet", "bath", -XI, 13.2, -3.5, 13.6, 0.12), F("basin", "basin", "bath", -2.7, HS[1], -1.9, 13.06, 0.05),
                F("shelves", "shelf", "storage", -XI, 16.5, -1.0, ZI), F("shelves-niche", "shelf", "storage", 0.3, 16.6, 1.7, ZI)]
    if sid == "upper-floor":
        return [F("master-bed", "bed", "master-bedroom", -XI, 6.6, -2.1, 8.4), F("master-wardrobe", "wardrobe", "master-bedroom", -XI, 9.6, -3.5, 12.3, tall=True),
                F("master-wardrobe-spine", "wardrobe", "master-bedroom", -0.675, 7.9, -SP, 9.9), F("master-armchair", "armchair", "master-bedroom", -1.3, 5.5, -0.4, 6.4, 0.15),
                F("child-bed", "bed", "child-room", 2.1, 6.4, XI, 7.3), F("child-wardrobe", "wardrobe", "child-room", 2.1, 9.3, XI, 9.9, tall=True), F("child-desk", "desk", "child-room", SP, 6.0, 0.775, 7.4),
                F("child-chair", "chair", "child-room", 0.85, 6.45, 1.3, 6.9, 0.05),
                F("bathtub", "bath", "bath", 3.3, 10.61, XI, HS[0], 0.1), F("toilet", "toilet", "bath", 2.2, 11.81, 2.6, HS[0], 0.12), F("basin", "basin", "bath", 2.3, 10.05, 3.2, 10.55, 0.05),
                F("master-shower", "shower", "master-bath", -2.55, 13.9, HW[0], BS[0]), F("master-toilet", "toilet", "master-bath", -XI, 14.5, -3.5, 14.9, 0.12), F("master-basin", "basin", "master-bath", -XI, 12.9, -3.6, 14.1, 0.05),
                F("washer", "washer", "laundry", -XI, 16.5, -3.45, ZI, 0.03), F("dryer", "washer", "laundry", -3.4, 16.5, -2.75, ZI, 0.03), F("worktop", "shelf", "laundry", -2.6, 16.5, -1.0, ZI), F("linen", "shelf", "laundry", 0.3, 16.6, 1.7, ZI)]
    out = [F("sofa", "sofa", "living", -1.4, 2.8, 1.4, 3.7, 0.12), F("sofa-return", "sofa", "living", 1.4, 1.2, 2.3, 3.7, 0.12), F("coffee-table", "other", "living", -0.6, 1.4, 0.6, 2.1, 0.05),
           F("armchair-1", "armchair", "living", -2.7, 0.9, -1.8, 1.8, 0.15), F("armchair-2", "armchair", "living", -2.7, 2.2, -1.8, 3.1, 0.15), F("sideboard", "shelf", "living", 3.6, 0.3, XI, 2.5),
           F("kitchen-run", "kitchen-run", "kitchen", -XI, 6.4, -3.5, 10.9), F("kitchen-tall-units", "wardrobe", "kitchen", -XI, 10.9, -3.5, 12.3, tall=True), F("kitchen-island", "island", "kitchen", -2.4, 7.4, -1.5, 10.0),
           F("dining-table", "table", "dining", 1.5, 7.6, 2.5, 10.0), F("dining-sideboard", "shelf", "dining", 3.6, 10.5, XI, 12.2),
           F("pantry-shelves-west", "shelf", "pantry", -XI, 12.7, -3.6, 14.2, tall=True), F("pantry-shelves-east", "shelf", "pantry", -2.05, 13.6, HW[0], 15.2),
           F("toilet", "toilet", "wc", -2.9, BS[1], -2.5, 16.05, 0.12), F("basin", "basin", "wc", -XI, 16.0, -3.65, 16.6, 0.05), F("store-shelves", "shelf", "storage", 1.25, 15.95, LIFT[1], 17.0),
           F("loggia-chair-1", "armchair", "loggia", -2.2, -2.5, -1.4, -1.7, 0.15), F("loggia-chair-2", "armchair", "loggia", 1.4, -2.5, 2.2, -1.7, 0.15),
           F("veranda-table", "table", "veranda", -3.2, 19.6, -1.2, 20.5), F("veranda-bench-1", "bench", "veranda", -3.2, 19.0, -1.2, 19.4), F("veranda-bench-2", "bench", "veranda", -3.2, 20.7, -1.2, 21.1)]
    for k in range(4):
        out.append(F(f"chair-west-{k + 1}", "chair", "dining", 1.0, 7.75 + 0.57 * k, 1.45, 8.2 + 0.57 * k, 0.05)); out.append(F(f"chair-east-{k + 1}", "chair", "dining", 2.55, 7.75 + 0.57 * k, 3.0, 8.2 + 0.57 * k, 0.05))
    return out


def path_risers():
    """🪜️ The risers of the garden stair as (z, height above it): four flights of fifteen risers with three landings on the slope."""
    out = []; z = 0.0
    for f in range(PATH_FLIGHTS):
        for k in range(PATH_N):
            out.append((z, PATH_RISE * (f * PATH_N + k + 1))); z += PATH_GOING if k < PATH_N - 1 else PATH_LAND
    return out

def B(E, id, x0, x1, y0, y1, z0, z1, mat, rg, role="body", bone="house", holes=None, hn=None, **fl):
    if x1 < x0: x0, x1 = x1, x0
    if z1 < z0: z0, z1 = z1, z0
    e = dict(t="box", id=id, x0=x0, x1=x1, y0=y0, y1=y1, z0=z0, z1=z1, mat=mat, rg=rg, role=role, bone=bone, holes=holes or [], hn=hn, fl=fl)
    E.append(e)
    return e


def PZY(E, id, x0, x1, prof, mat, rg, role="body", bone="house", holes=None, **fl):
    """📐️ A profile (z, y) pushed along x, with optional rectangular holes (z0, z1, y0, y1) through it."""
    prof = [p for k, p in enumerate(prof) if math.dist(p, prof[k - 1]) > 1e-6]
    zs = [p[0] for p in prof]; ys = [p[1] for p in prof]
    e = dict(t="pzy", id=id, x0=x0, x1=x1, prof=prof, y0=min(ys), y1=max(ys), z0=min(zs), z1=max(zs), mat=mat, rg=rg, role=role, bone=bone, holes=holes or [], hn="x" if holes else None, fl=fl)
    E.append(e)
    return e


def PXY(E, id, z0, z1, prof, mat, rg, role="body", bone="house", holes=None, **fl):
    xs = [p[0] for p in prof]; ys = [p[1] for p in prof]
    e = dict(t="pxy", id=id, z0=z0, z1=z1, prof=prof, y0=min(ys), y1=max(ys), x0=min(xs), x1=max(xs), mat=mat, rg=rg, role=role, bone=bone, holes=holes or [], hn="z" if holes else None, fl=fl)
    E.append(e)
    return e

def arch_y_at_x(x, d=0.0):
    """🌈️ The height of the arch line above x: a superellipse of exponent ARCH_N over the half span ARCH_FOOT, risen ARCH_RISE above the parapet; d sets it inwards (the net hangs inside the pipes)."""
    u = abs(x) / (ARCH_FOOT - d)
    return None if u >= 1 else PARAPET_TOP + (ARCH_RISE - d) * (1 - u ** ARCH_N) ** (1 / ARCH_N)


def arch_x_at_y(y, d=0.0):
    v = (y - PARAPET_TOP) / (ARCH_RISE - d)
    return (ARCH_FOOT - d) * (1 - min(max(v, 0.0), 1.0) ** ARCH_N) ** (1 / ARCH_N)


def arch_line(n, d=0.0):
    """🌈️ The arch line as n + 1 points at equal distances along the curve, from the east foot over the crown to the west foot."""
    m = 2000; e = 2 / ARCH_N; fine = []
    for k in range(m + 1):
        t = math.pi * k / m; c, q = math.cos(t), math.sin(t)
        fine.append((math.copysign(abs(c) ** e, c) * (ARCH_FOOT - d), PARAPET_TOP + (ARCH_RISE - d) * abs(q) ** e))
    acc = [0.0]
    for k in range(m): acc.append(acc[-1] + math.dist(fine[k], fine[k + 1]))
    out = []; j = 0
    for k in range(n + 1):
        t = acc[-1] * k / n
        while j < m - 1 and acc[j + 1] < t: j += 1
        f = (t - acc[j]) / (acc[j + 1] - acc[j]); out.append((fine[j][0] + f * (fine[j + 1][0] - fine[j][0]), fine[j][1] + f * (fine[j + 1][1] - fine[j][1])))
    out[0] = (ARCH_FOOT - d, PARAPET_TOP); out[-1] = (-(ARCH_FOOT - d), PARAPET_TOP); out[n // 2] = (0.0, PARAPET_TOP + ARCH_RISE - d) if n % 2 == 0 else out[n // 2]
    return out


def arch_band(n, half):
    pts = arch_line(n); out = []; inn = []
    for k, (x, y) in enumerate(pts):
        a = pts[max(k - 1, 0)]; b = pts[min(k + 1, n)]
        tx, ty = b[0] - a[0], b[1] - a[1]; l = math.hypot(tx, ty)
        nx, ny = ty / l, -tx / l
        out.append((x + nx * half, y + ny * half)); inn.append((x - nx * half, y - ny * half))
    return out + inn[::-1]


def arch_tangent(x):
    """📐️ The unit tangent (x, y) of the arch line above x."""
    h = 1e-4; x = min(max(x, -ARCH_FOOT + 2 * h), ARCH_FOOT - 2 * h); dy = arch_y_at_x(x + h) - arch_y_at_x(x - h); l = math.hypot(2 * h, dy)
    return 2 * h / l, dy / l


def ARCH(E, id, z, n, r=ARCH_R, mat="emerald-steel", d=0.0, **fl):
    """🎋️ One arch of the court enclosure as a round bar of radius r along the arch line at z: a pipe, or a strand of the net set inwards by d."""
    e = dict(t="arch", id=id, z=z, n=n, r=r, d=d, x0=-ARCH_FOOT - r, x1=ARCH_FOOT + r, y0=PARAPET_TOP, y1=PARAPET_TOP + ARCH_RISE + r,
             z0=z - r, z1=z + r, mat=mat, rg="court-fence", role="body" if mat != "net" else "texture", bone="house", fl=fl)
    E.append(e)
    return e


def PLATE(E, id, pts, mat, ends=(), **fl):
    """⛰️ A layer of the thickness LAY lying on the slope over the plan polygon pts (x, z): one seamless solid, turned about the x axis, so its ends across the slope stand
    square to it. Where it runs uphill against something upright (`ends`: x0, x1, z) its end would lean into it, so the polygon stops short there and a wedge closes it."""
    xs = [p[0] for p in pts]; zs = [p[1] for p in pts]
    e = dict(t="plate", id=id, pts=pts, x0=min(xs), x1=max(xs), z0=min(zs), z1=max(zs), y0=SLOPE * min(zs) - LAY, y1=SLOPE * max(zs), mat=mat, rg="terrain", role="ground", bone="site", fl=fl, only3d=True)
    E.append(e)
    for k, (x0, x1, z) in enumerate(ends):
        ze = z - LEAN[0]
        PZY(E, f"{id}-end-{k + 1}", x0, x1, [(ze, SLOPE * ze), (z, SLOPE * z), (z, SLOPE * ze - LEAN[1])], mat, "terrain", role="ground", bone="site", **fl)["only3d"] = True
    return e


def wall(E, id, axis, a0, a1, t0, layers, rg, doors=(), wins=(), glass_t=0.05, frames=False):
    """🧱️ A wall run along `axis` from a0 to a1 whose layers (thickness, material, y0, y1, extra length at the start, at the end) follow each other from the face t0
    (a negative thickness runs towards the smaller coordinate): every layer is one solid, doors (a0, a1, threshold, head) are notches of its outline, or holes
    where the layer starts below the threshold, and windows (a0, a1, y0, y1) holes with a glass unit, at 1:50 in a frame with a sill plate."""
    assert not (doors and wins), id
    t = t0
    for (th, mat, y0, y1, e0, e1) in layers:
        tn = t + th; nm = f"{id}-{mat}" if len(layers) > 1 else id; b0, b1 = a0 - e0, a1 + e1; lo, hi = min(t, tn), max(t, tn)
        holes = list(wins) + [(d0, d1, f, h) for (d0, d1, f, h) in doors if f > y0 + 1e-9]
        notch = [d for d in doors if d[2] <= y0 + 1e-9]
        if notch:
            assert not holes, id
            prof = [(b0, y0)]
            for (d0, d1, f, h) in sorted(notch): prof += [(d0, y0), (d0, h), (d1, h), (d1, y0)]
            prof += [(b1, y0), (b1, y1), (b0, y1)]
            if axis == "z": PZY(E, nm, lo, hi, prof, mat, rg)
            else: PXY(E, nm, lo, hi, prof, mat, rg)
        elif axis == "z": B(E, nm, lo, hi, y0, y1, b0, b1, mat, rg, holes=holes, hn="x" if holes else None)
        else: B(E, nm, b0, b1, y0, y1, lo, hi, mat, rg, holes=holes, hn="z" if holes else None)
        t = tn
    window_units(E, id, axis, (t0 + t) / 2, t, wins, glass_t, frames)


def window_units(E, id, axis, mid, face, wins, glass_t, frames):
    """🪟️ The glass unit of every window (a0, a1, y0, y1) of a wall in its middle plane `mid`, at 1:50 in a frame with a sill plate towards the outer `face`."""
    bx = lambda nm, t0, t1, y0, y1, a0, a1, mat, **kw: B(E, nm, t0, t1, y0, y1, a0, a1, mat, "glazing", **kw) if axis == "z" else B(E, nm, a0, a1, y0, y1, t0, t1, mat, "glazing", **kw)
    for k, (w0, w1, y0, y1) in enumerate(wins):
        f = 0.04 if frames else 0.0; s0, s1 = (mid + 0.035, face + 0.02) if face > mid else (face - 0.02, mid - 0.035); nm = f"{id}-window-{k + 1}"
        if frames:
            bx(f"{nm}-frame", mid - 0.035, mid + 0.035, y0, y1, w0, w1, "frame", holes=[(w0 + f, w1 - f, y0 + f, y1 - f)], hn="x" if axis == "z" else "z")
            bx(f"{nm}-sill", s0, s1, y0, y0 + 0.02, w0, w1, "coping")
        bx(nm, mid - glass_t / 2, mid + glass_t / 2, y0 + f, y1 - f, w0 + f, w1 - f, "glass", role="glazing")


def layers_for(scale):
    """🧅️ The layers of an outer wall from the inside out: the visible face is always the render."""
    if scale in (50, 100): return [(RC, "concrete"), (0.14, "insulation"), (0.04, "cladding")]
    return [(WALL - MINT[scale], "concrete"), (MINT[scale], "cladding")]


def wall_abutments(s, side):
    """🧷️ The z intervals where something meets the inside face of a bridge wall at the height of its tiny windows: partition ends, tall furniture and the stair."""
    out = [(S0, ZI)] if side == "east" else []
    for (pid, axis, a0, a1, t0, th, mat, ops) in partitions(s["id"]):
        if axis == "x" and abs(a1 - XI if side == "east" else a0 + XI) < 1e-9: out.append((t0, t0 + th))
    for (fid, kind, room, x0, z0, x1, z1, r, tall) in fixtures(s["id"]):
        if tall and abs(x1 - XI if side == "east" else x0 + XI) < 1e-9: out.append((z0, z1))
    return out


def window_axes(s, side):
    """📏️ The axes z of the 1.5 m grid of a bridge wall where a tiny window of the storey s lies behind the glazed front and above the terrain."""
    out = []; y0 = s["ffl"] + WIN_SILL
    if s["id"] == "cellar": return out
    k = math.ceil((s["zf"] + LOGGIA + 0.46 - WIN_GRID[side]) / WIN_STEP - 1e-9)
    while True:
        z = r6(WIN_GRID[side] + WIN_STEP * k); k += 1
        if not (z + WIN < ZI - 0.2 and SLOPE * (z + WIN) < y0 - 0.3): return out
        out.append(z)


def tiny_windows(s, side):
    """🪟️ The tiny windows of a bridge wall as (z0, z1, y0, y1): the axes of the grid without those where something meets the wall on any storey that has the axis, so that
    no pane is crossed by a wall end, a stair or tall furniture and every row leaves out the same axes; a row of one window is no row and is left out."""
    y0 = s["ffl"] + WIN_SILL; rows = {q["id"]: window_axes(q, side) for q in STOREYS}
    hit = lambda z, q: any(z < b + WIN_CLEAR - 1e-9 and z + WIN > a - WIN_CLEAR + 1e-9 for (a, b) in wall_abutments(q, side))
    free = [z for z in rows[s["id"]] if not any(z in rows[q["id"]] and hit(z, q) for q in STOREYS)]
    return [(z, r6(z + WIN), y0, y0 + WIN) for z in free] if len(free) > 1 else []


def support_z(i):
    return STOREYS[i - 1]["zf"] if i > 0 else None


def sash(E, scale, id, x0, x1, y0, y1, z0, bone="house"):
    """🪟️ One glazed leaf in the plane z0: at 1:50 a frame of four members around the glass unit, coarser the unit alone."""
    z1 = z0 + 0.08
    if scale == 50:
        f = 0.06
        B(E, f"{id}-frame", x0, x1, y0, y1, z0, z1, "frame", "glazing", bone=bone, holes=[(x0 + f, x1 - f, y0 + f, y1 - f)], hn="z")
        B(E, f"{id}-glass", x0 + f, x1 - f, y0 + f, y1 - f, z0 + 0.016, z0 + 0.064, "glass", "glazing", role="glazing", bone=bone)
    else:
        B(E, f"{id}-glass", x0, x1, y0, y1, z0, z1, "glass", "glazing", role="glazing", bone=bone)


def glazed_front(E, scale, s):
    """🏞️ The valley front of a storey behind its loggia: a fixed and a sliding leaf per room on two tracks; the living room has two sliding leaves that meet in the middle."""
    sid = SHORT[s["id"]]; g = s["zf"] + LOGGIA; y0 = s["ffl"]; y1 = s["ffl"] + CLEAR; top = s["id"] == "top-floor"; m = 0.0 if top else SP
    if scale == 50:
        B(E, f"{sid}-front-sill", -XI, XI, y0, y0 + 0.07, g, g + GLAZ, "frame", "glazing")
        B(E, f"{sid}-front-head", -XI, XI, y1 - 0.07, y1, g, g + GLAZ, "frame", "glazing")
        y0 += 0.07; y1 -= 0.07
    if not top and scale != 500: B(E, f"{sid}-front-mullion", -SP, SP, y0, y1, g, g + GLAZ, "frame", "glazing")
    sash(E, scale, f"{sid}-front-pane-1", -XI, -2.05, y0, y1, g)
    sash(E, scale, f"{sid}-front-pane-2", -2.11, -m, y0, y1, g + 0.08, bone="slide-top" if top else "house")
    sash(E, scale, f"{sid}-front-pane-3", m, 2.11, y0, y1, g + 0.08)
    sash(E, scale, f"{sid}-front-pane-4", 2.05, XI, y0, y1, g)


def flight(z0, y0, d, landed):
    """🪜️ The outline (z, y) of one flight of eight treads from (z0, y0) towards d: a slab 0.2 m under the pitch line that springs from a slab edge, or stands on the floor (`landed`)."""
    pts = [(z0, y0)] if landed else [(z0, y0 - 0.2)]
    for k in range(1, 9): pts += [(z0 + d * GOING * (k - 1), y0 + RISE * k), (z0 + d * GOING * k, y0 + RISE * k)]
    pts.append((z0 + d * 8 * GOING, y0 + 8 * RISE - 0.2))
    if landed: pts.append((z0 + d * 0.2 * GOING / RISE, y0))
    return pts


def skin_levels(scale):
    """🧥️ Per storey the height range (underside, top) of the outer layers of its walls: from the soffit of its slab to the soffit of the storey above, at the top to the parapet."""
    base = [s["ffl"] - (BASE + STOREYS[0]["ffl"] if i == 0 else 0.52) for i, s in enumerate(STOREYS)]
    return list(zip(base, base[1:] + [PARAPET_TOP - (COPING if scale <= 100 else 0.0)]))


def gate_sill(scale):
    return ROOF_TOP - max(COPING, MINT[scale])


def ring(x, z0, z1, t, gap):
    """⭕️ The plan polygon of a band of width t inside the rectangle (-x..x, z0..z1), open at the east side between gap[0] and gap[1]."""
    return [(-x, z0), (x, z0), (x, gap[0]), (x - t, gap[0]), (x - t, z0 + t), (-x + t, z0 + t), (-x + t, z1 - t), (x - t, z1 - t), (x - t, gap[1]), (x, gap[1]), (x, z1), (-x, z1)]


def shell(E, scale):
    """🏠️ The four storey boxes: slab and bridge walls of concrete per storey, the insulation and the render of each long side as one skin over all storeys with the tiny
    windows, the hill-side wall, the larch front of the entrance floor between the retaining walls, the loggias with glazing and glass railing, and the render that
    returns around every wall end, slab edge and soffit of the valley fronts."""
    L = layers_for(scale); gt = 0.05 if scale == 50 else 0.08; rc = L[0][0]; cap = L[-1][0]; xs = XI + rc; zn = ZI + rc; out = WALL - rc; lev = skin_levels(scale)
    for i, s in enumerate(STOREYS):
        sid = SHORT[s["id"]]; ffl = s["ffl"]; zf = s["zf"]; y1 = ffl + CLEAR; zq = zf + (cap if i else 0.0)
        rc0 = ffl - (0.45 if i == 0 else 0.40); wy0 = ffl - FIN if scale == 50 else ffl; base, top = lev[i]
        holes = [(STAIR[0], STAIR[1], STAIR[2], STAIR[3]), (LIFT[0], LIFT[1], LIFT[2], LIFT[3])] if i > 0 else []
        B(E, f"{sid}-slab", -xs, xs, rc0, wy0, zq, zn, "concrete", "soffit" if i else "wall-north", holes=holes, hn="y" if holes else None)
        if scale == 50:
            z0 = zf + (WALL if i == 0 else cap)
            if i: PLAN(E, f"{sid}-floor-finish", [(-XI, z0), (XI, z0), (XI, S0), (SX[0], S0), (SX[0], ZI), (-XI, ZI)], wy0, ffl, "finish", "interior", role="body", bone="house", voids=[R(LIFT[0], LIFT[1], LIFT[2], LIFT[3])])
            else: B(E, f"{sid}-floor-finish", -XI, XI, wy0, ffl, z0, ZI, "finish", "interior")
        else: B(E, f"{sid}-floor", -XI, XI, ffl - 0.01, ffl, zf + (WALL if i == 0 else cap), ZI, "finish", "interior").update(only2d=True, planonly=True)
        for nm, sx in (("east", 1), ("west", -1)):
            wins = tiny_windows(s, nm); xa, xb = sorted((sx * XI, sx * xs))
            B(E, f"{sid}-wall-{nm}", xa, xb, wy0, y1, zf + (out if i == 0 else cap), zn, "concrete", f"wall-{nm}", holes=wins, hn="x" if wins else None)
            if i:
                xa, xb = sorted((sx * XI, sx * (XO - cap)))
                B(E, f"{sid}-wall-{nm}-return", xa, xb, ffl, top, zf, zf + cap, "cladding", f"wall-{nm}")
        if i: B(E, f"{sid}-fascia", -(XO - cap), XO - cap, base, ffl, zf, zf + cap, "cladding", "soffit")
        ys = lambda k: (wy0, y1) if k == 0 else (base, top)
        if i == 0:
            doors = [(GARAGE_DOOR[0], GARAGE_DOOR[1], ffl, ffl + GARAGE_DOOR[2]), (ENTRANCE[0], SIDELIGHT[1], ffl, ffl + ENTRANCE[2])]
            south = [(-th, "larch" if k == len(L) - 1 else mat, *ys(k), 0.0 if k == 0 else WALL, 0.0 if k == 0 else WALL) for k, (th, mat) in enumerate(L)]
            wall(E, f"{sid}-wall-south", "x", -XI, XI, zf + WALL, south, "wall-south", doors=doors)
        north = []; ext = 0.0
        for k, (th, mat) in enumerate(L):
            north.append((th, mat, *ys(k), ext, ext)); ext += th
        if i == 3:
            t = ZI; d0, d1, dh = GARDEN_DOOR[0], GARDEN_DOOR[1], ffl + GARDEN_DOOR[2]; wins = [(x, x + WIN, ffl + WIN_SILL, ffl + WIN_SILL + WIN) for x in NORTH_WIN]
            for k, (th, mat, ya, yb, e0, e1) in enumerate(north):
                a0, a1 = -XI - e0, XI + e1; low = ya < ffl - 1e-9
                prof = [(a0, ya), (a1, ya), (a1, yb), (a0, yb)] if low else [(a0, ya), (d0, ya), (d0, dh), (d1, dh), (d1, ya), (a1, ya), (a1, yb), (a0, yb)]
                q = REVEAL if mat == "insulation" else 0.0
                PXY(E, f"{sid}-wall-north" + (f"-{mat}" if k else ""), t, t + th, prof, mat, "wall-north", holes=([(d0 - q, d1 + q, ffl, dh + q)] if low else []) + [(a - q, b + q, c - q, d + q) for (a, b, c, d) in wins])["faces"] = [(a0, ya, a1, yb)]
                if q:
                    PXY(E, f"{sid}-wall-north-door-reveal", t, t + th, [(d0 - q, ffl), (d0, ffl), (d0, dh), (d1, dh), (d1, ffl), (d1 + q, ffl), (d1 + q, dh + q), (d0 - q, dh + q)], "cladding", "wall-north")
                    for j, (a, b, c, d) in enumerate(wins): B(E, f"{sid}-wall-north-reveal-{j + 1}", a - q, b + q, c - q, d + q, t, t + th, "cladding", "wall-north", holes=[(a, b, c, d)], hn="z")
                t += th
            window_units(E, f"{sid}-wall-north", "x", ZI + WALL / 2, ZB, wins, gt, scale == 50)
        else:
            wall(E, f"{sid}-wall-north", "x", -XI, XI, ZI, north, "wall-north")
        if i > 0:
            glazed_front(E, scale, s)
            rt = max(0.02, MINT[scale])
            B(E, f"{sid}-loggia-railing", -XI, XI, ffl + (0.1 if scale == 50 else 0.0), ffl + 1.1, zf + 0.1, zf + 0.1 + rt, "safety-glass", "railings", role="glazing")
            if scale == 50: B(E, f"{sid}-loggia-railing-shoe", -XI, XI, ffl, ffl + 0.1, zf + 0.07, zf + 0.15, "frame", "railings")
            zs = support_z(i)
            if scale in (50, 100): B(E, f"{sid}-soffit-insulation", -xs, xs, rc0 - 0.08, rc0, zq, zs, "insulation", "soffit")
            B(E, f"{sid}-soffit", -(XO - cap), XO - cap, base, rc0 - (0.08 if scale in (50, 100) else 0.0), zq, zs, "cladding", "soffit")
    for nm, sx in (("east", 1), ("west", -1)):
        wins = [w for s in STOREYS for w in tiny_windows(s, nm)]; t = sx * xs
        for k, (th, mat) in enumerate(L[1:]):
            last = k == len(L) - 2; z1 = ZB - (0.0 if last else cap); z0 = [s["zf"] + (out if i == 0 else 0.0 if last else cap) for i, s in enumerate(STOREYS)]
            prof = [(z0[0], lev[0][0]), (z1, lev[0][0]), (z1, lev[3][1])]
            if sx > 0: prof += [(RS_GATE[1], lev[3][1]), (RS_GATE[1], gate_sill(scale)), (RS_GATE[0], gate_sill(scale)), (RS_GATE[0], lev[3][1])]
            for i in (3, 2, 1): prof += [(z0[i], lev[i][1]), (z0[i], lev[i][0])]
            prof.append((z0[0], lev[0][1]))
            xa, xb = sorted((t, t + sx * th)); t += sx * th
            PZY(E, f"skin-{nm}-{mat}", xa, xb, prof, mat, f"wall-{nm}", holes=wins if last else [(a - REVEAL, b + REVEAL, c - REVEAL, d + REVEAL) for (a, b, c, d) in wins])["faces"] = [(z0[i], lev[i][0], z1, lev[i][1]) for i in range(4)]
            if not last:
                for j, (a, b, c, d) in enumerate(wins): B(E, f"skin-{nm}-reveal-{j + 1}", xa, xb, c - REVEAL, d + REVEAL, a - REVEAL, b + REVEAL, "cladding", f"wall-{nm}", holes=[(a, b, c, d)], hn="x")
        for s in STOREYS:
            window_units(E, f"{SHORT[s['id']]}-wall-{nm}", "z", sx * (XI + WALL / 2), sx * XO, tiny_windows(s, nm), gt, scale == 50)
    front(E, scale, gt)
    f = STOREYS[3]["ffl"]
    sash(E, scale, "garden-door", GARDEN_DOOR[0], GARDEN_DOOR[1], f, f + GARDEN_DOOR[2], ZI + (0.14 if scale in (50, 100) else 0.16))
    roof(E, scale)


def front(E, scale, gt):
    """🚪️ The doors of the entrance floor in its larch front: a sectional garage door of larch boards and the entrance, a larch leaf beside a fixed light in one frame."""
    f = STOREYS[0]["ffl"]; zm = STOREYS[0]["zf"] + WALL / 2; g0, g1, gh = GARAGE_DOOR; e0, e1, eh = ENTRANCE; l0, l1 = SIDELIGHT
    if scale == 50:
        n = 5; h = gh / n; d = 0.05
        for k in range(n): B(E, f"garage-door-panel-{k + 1}", g0, g1, f + k * h + 0.005, f + (k + 1) * h - 0.005, zm - gt / 2, zm + gt / 2 - 0.02, "larch", "wall-south").update(edge=True, leaf=True)
        B(E, "garage-door-lining", g0, g1, f, f + gh, zm + gt / 2 - 0.02, zm + gt / 2, "larch", "wall-south")["leaf"] = True
        B(E, "entrance-door-frame", e0, l1, f, f + eh, zm - 0.04, zm + 0.04, "frame", "wall-south", holes=[(e0 + d, e1 - d / 2, f + 0.02, f + eh - d), (l0 + d / 2, l1 - d, f + d, f + eh - d)], hn="z")
        B(E, "entrance-door", e0 + d, e1 - d / 2, f + 0.02, f + eh - d, zm - 0.025, zm + 0.025, "larch", "wall-south").update(leaf=True, edge=True)
        B(E, "entrance-sidelight", l0 + d / 2, l1 - d, f + d, f + eh - d, zm - 0.024, zm + 0.024, "glass", "glazing", role="glazing")
    else:
        B(E, "garage-door", g0, g1, f, f + gh, zm - gt / 2, zm + gt / 2, "larch", "wall-south")["leaf"] = True
        B(E, "entrance-door", e0, e1, f, f + eh, zm - gt / 2 - 0.01, zm + gt / 2 + 0.01, "larch", "wall-south")["leaf"] = True
        B(E, "entrance-sidelight", l0, l1, f, f + eh, zm - gt / 2, zm + gt / 2, "glass", "glazing", role="glazing")


def roof(E, scale):
    """🏸️ The flat roof: slab, insulation, sports floor and pavers inside one parapet ring with its coping and a glass guard all round; the stair from the garden lands
    at a gate in the east side, the lift ends in its overrun."""
    L = layers_for(scale); rc = L[0][0]; cap = L[-1][0]; xs = XI + rc; zn = ZI + rc; zq = -3.0 + cap
    xi = XO - PARAPET_T; zi = ZB - PARAPET_T; pt = PARAPET_TOP - (COPING if scale <= 100 else 0.0); sill = gate_sill(scale)
    B(E, "roof-slab", -xs, xs, ROOF_RC[0], ROOF_RC[1], zq, zn, "concrete", "roof")
    B(E, "roof-fascia", -XI, XI, ROOF_RC[0], pt, -3.0, zq, "cladding", "roof")
    B(E, "roof-insulation", -xi, xi, ROOF_RC[1], ROOF_TOP - 0.05, -3.0 + PARAPET_T, zi, "insulation", "roof")
    B(E, "court-floor", -xi, xi, ROOF_TOP - 0.05, ROOF_TOP, -3.0 + PARAPET_T, COURT_Z[1], "sports-floor", "roof")
    B(E, "roof-pavers", -xi, xi, ROOF_TOP - 0.05, ROOF_TOP, COURT_Z[1], zi, "paving", "roof")["edge"] = True
    p = [(-xs, zq), (xs, zq), (xs, RS_GATE[0]), (xi, RS_GATE[0]), (xi, -3.0 + PARAPET_T), (-xi, -3.0 + PARAPET_T), (-xi, zi), (xi, zi), (xi, RS_GATE[1]), (xs, RS_GATE[1]), (xs, zn), (-xs, zn)]
    PLAN(E, "parapet", p, ROOF_RC[1], pt, "concrete", "roof", role="body", bone="house")
    B(E, "roof-gate-threshold", xi, xs, ROOF_RC[1], sill, RS_GATE[0], RS_GATE[1], "concrete", "roof")
    B(E, "roof-gate-sill", xi, XO, sill, ROOF_TOP, RS_GATE[0], RS_GATE[1], "coping", "roof")
    if scale <= 100: PLAN(E, "coping", ring(XO, -3.0, ZB, PARAPET_T, RS_GATE), pt, PARAPET_TOP, "coping", "roof", role="body", bone="house")
    B(E, "lift-overrun", -SP, SX[0], ROOF_TOP, ROOF_TOP + 0.6, S0, LIFT[3] + PART, "cladding", "roof")["edge"] = True
    B(E, "heat-pump", HEAT_PUMP[0], HEAT_PUMP[1], ROOF_TOP, ROOF_TOP + 0.9, HEAT_PUMP[2], HEAT_PUMP[3], "unit", "heat-pump")
    rt = max(0.02, MINT[scale]); g = xi + 0.01 + rt
    PLAN(E, "roof-railing", ring(g, -3.0 + PARAPET_T - 0.01 - rt, zi + 0.01 + rt, rt, RS_GATE), PARAPET_TOP, ROOF_TOP + 1.05, "safety-glass", "railings", role="glazing", bone="house")
    if scale in (50, 100): B(E, "roof-gate", g - rt, g, sill + 0.05, ROOF_TOP + 1.05, RS_GATE[0] + 0.02, RS_GATE[1] - (0.02 if scale == 50 else 0.0), "safety-glass", "railings", role="glazing")
    if scale == 50:
        for k, yh in enumerate((PARAPET_TOP + 0.08, ROOF_TOP + 0.87)): B(E, f"roof-gate-hinge-{k + 1}", g - rt, g, yh, yh + 0.1, RS_GATE[1] - 0.02, RS_GATE[1], "steel", "railings")


def interior(E, scale):
    """🚪️ Partitions with their door leaves and frames, the dog-leg stair with landings, handrails and the guard of its well, the lift doors and the built-in fit-out."""
    for i, s in enumerate(STOREYS):
        sid = SHORT[s["id"]]; ffl = s["ffl"]
        for (pid, axis, a0, a1, t0, th, mat, ops) in partitions(s["id"]):
            y0, y1 = ffl, ffl + CLEAR
            if pid == "stair-mid": y0, y1 = (ffl - 0.4 if i else ffl), (ffl + 1.0 if i == 3 else ffl + CLEAR)
            if pid == "stair-cheek": y1 = ffl + 2.4
            wall(E, f"{sid}-{pid}", axis, a0, a1, t0, [(th, mat, y0, y1, 0.0, 0.0)], "interior", doors=[(o[0], o[1], y0, ffl + o[7]) for o in ops])
            if scale == 200: continue
            for k, o in enumerate(o for o in ops if o[2] != "passage"):
                m = t0 + th / 2; f = 0.04 if scale == 50 and o[2] == "door" else 0.0; lt = 0.04 if o[2] == "door" else 0.05; did = f"{sid}-{pid}-door-{k + 1}"
                bx = lambda nm, u0, u1, v0, v1, w0, w1, mat_: (B(E, nm, w0, w1, v0, v1, u0, u1, mat_, "interior") if axis == "z" else B(E, nm, u0, u1, v0, v1, w0, w1, mat_, "interior"))
                bx(did, o[0] + f, o[1] - f, ffl, ffl + o[7] - f, m - lt / 2, m + lt / 2, "door-leaf" if o[2] == "door" else "steel")["leaf"] = True
                if f:
                    bx(f"{did}-jamb-a", o[0], o[0] + f, ffl, ffl + o[7], t0 - 0.01, t0 + th + 0.01, "door-leaf")
                    bx(f"{did}-jamb-b", o[1] - f, o[1], ffl, ffl + o[7], t0 - 0.01, t0 + th + 0.01, "door-leaf")
                    bx(f"{did}-head", o[0] + f, o[1] - f, ffl + o[7] - f, ffl + o[7], t0 - 0.01, t0 + th + 0.01, "door-leaf")["leaf"] = True
        if i < 3:
            land = ffl + 9 * RISE
            PZY(E, f"{sid}-stair-flight-1", SX[2], SX[3], flight(S0, ffl, 1, i == 0), "concrete", "interior")["stair"] = True
            B(E, f"{sid}-stair-landing", SX[0], SX[3], land - 0.2 - RISE, land, Z_LAND, ZI, "concrete", "interior")["stair"] = True
            PZY(E, f"{sid}-stair-flight-2", SX[0], SX[1], flight(Z_LAND, land, -1, False), "concrete", "interior")["stair"] = True
            if scale == 50:
                PZY(E, f"{sid}-stair-handrail-1", XI - 0.04, XI, [(S0, ffl + RISE + 0.9), (Z_LAND, land + 0.9), (Z_LAND, land + 0.94), (S0, ffl + RISE + 0.94)], "steel", "interior")["stair"] = True
                PZY(E, f"{sid}-stair-handrail-2", SX[1] - 0.04, SX[1], [(Z_LAND, land + RISE + 0.9), (S0, ffl + 3.0 + 0.9), (S0, ffl + 3.0 + 0.94), (Z_LAND, land + RISE + 0.94)], "steel", "interior")["stair"] = True
    f = STOREYS[3]["ffl"]; rt = max(0.02, MINT[scale])
    B(E, "stair-guard", SX[2], SX[3], f, f + 1.0, S0, S0 + rt, "safety-glass", "interior", role="glazing")
    if scale == 50:
        for q in STOREYS: furnish(E, q)
    elif scale == 100:
        for q in STOREYS:
            for (id, kind, room, x0, z0, x1, z1, r, tall) in fixtures(q["id"]):
                if kind in ("kitchen-run", "island", "heat-pump", "tank") or id == "kitchen-tall-units": B(E, f"{SHORT[q['id']]}-{id}", x0, x1, q["ffl"], q["ffl"] + FURN_H.get(kind, 2.2), z0, z1, FURN_MAT.get(kind, "fitout"), "interior")["furn"] = True


FURN_H = {"wardrobe": 2.2, "shelf": 0.9, "desk": 0.74, "table": 0.74, "kitchen-run": 0.92, "island": 0.92, "washer": 0.85, "heat-pump": 1.4, "tank": 1.8, "bench": 0.45, "other": 0.4}
FURN_MAT = {"toilet": "ceramic", "basin": "ceramic", "bath": "ceramic", "shower": "ceramic", "washer": "white-steel", "heat-pump": "unit", "tank": "unit", "bed": "fabric", "sofa": "fabric", "armchair": "fabric"}


def furnish(E, s):
    """🛋️ The furniture of a storey at 1:50 as plain bodies exactly where the plan draws it: beds with mattress and pillows, tables and desks on legs, chairs with a back, sofas
    with back and arms, cupboards, the sanitary ware; a parked car and bicycles are no furniture and stay marks of the plan."""
    sid = SHORT[s["id"]]; rs = {q[0]: q[4] for q in rooms(s["id"])}
    def P(nm, x0, x1, y0, y1, z0, z1, mat, **kw):
        if x1 - x0 > 1e-6 and y1 - y0 > 1e-6 and z1 - z0 > 1e-6: B(E, f"{sid}-{nm}", x0, x1, f + y0, f + y1, z0, z1, mat, "veranda" if room == "veranda" else "interior", **kw)["furn"] = True
    for (id, kind, room, x0, z0, x1, z1, r, tall) in fixtures(s["id"]):
        if kind == "car" or id == "bicycles": continue
        f = VER_TOP if room == "veranda" else s["ffl"]
        cx, cz = (x0 + x1) / 2, (z0 + z1) / 2; lx = x1 - x0 >= z1 - z0; on = lambda p: not inside(p, rs[room]); mat = FURN_MAT.get(kind, "fitout")
        side = "w" if on((x0 - 0.05, cz)) else "e" if on((x1 + 0.05, cz)) else "s" if on((cx, z0 - 0.05)) else "n" if on((cx, z1 + 0.05)) else ("w" if lx else "s")
        band = lambda d: {"w": (x0, x0 + d, z0, z1), "e": (x1 - d, x1, z0, z1), "s": (x0, x1, z0, z0 + d), "n": (x0, x1, z1 - d, z1)}[side]
        legs = lambda h, d=0.05, i=0.04: [P(f"{id}-leg-{j + 1}", xa, xa + d, 0.0, h, za, za + d, "fitout") for j, (xa, za) in enumerate(((x0 + i, z0 + i), (x1 - i - d, z0 + i), (x0 + i, z1 - i - d), (x1 - i - d, z1 - i - d)))]
        if kind == "bed":
            head = side if (side in "we") == lx else ("w" if lx else "s"); n = 2 if min(x1 - x0, z1 - z0) > 1.3 else 1
            P(f"{id}-frame", x0, x1, 0.0, 0.3, z0, z1, "fitout"); P(f"{id}-mattress", x0 + 0.03, x1 - 0.03, 0.3, 0.5, z0 + 0.03, z1 - 0.03, "fabric")
            for j in range(n):
                if head in "we":
                    xa = x0 + 0.1 if head == "w" else x1 - 0.6; wz = (z1 - z0) / n; P(f"{id}-pillow-{j + 1}", xa, xa + 0.5, 0.5, 0.62, z0 + j * wz + 0.1, z0 + (j + 1) * wz - 0.1, "fabric")
                else:
                    za = z0 + 0.1 if head == "s" else z1 - 0.6; wx = (x1 - x0) / n; P(f"{id}-pillow-{j + 1}", x0 + j * wx + 0.1, x0 + (j + 1) * wx - 0.1, 0.5, 0.62, za, za + 0.5, "fabric")
        elif kind in ("desk", "table") or id == "coffee-table":
            h = 0.4 if id == "coffee-table" else 0.74; P(f"{id}-top", x0, x1, h - 0.04, h, z0, z1, "fitout"); legs(h - 0.04)
        elif kind == "chair":
            P(f"{id}-seat", x0, x1, 0.41, 0.45, z0, z1, "fitout"); legs(0.41, 0.03, 0.02)
            t = min((q for q in fixtures(s["id"]) if q[1] in ("table", "desk") and q[2] == room), key=lambda q: math.hypot((q[3] + q[5]) / 2 - cx, (q[4] + q[6]) / 2 - cz))
            dx, dz = cx - (t[3] + t[5]) / 2, cz - (t[4] + t[6]) / 2; far = ("e" if dx > 0 else "w") if abs(dx) >= abs(dz) else ("n" if dz > 0 else "s")
            b = {"w": (x0, x0 + 0.04, z0, z1), "e": (x1 - 0.04, x1, z0, z1), "s": (x0, x1, z0, z0 + 0.04), "n": (x0, x1, z1 - 0.04, z1)}[far]
            P(f"{id}-back", b[0], b[1], 0.45, 0.85, b[2], b[3], "fitout")
        elif kind in ("sofa", "armchair"):
            b = band(0.2); P(f"{id}-base", x0, x1, 0.0, 0.42, z0, z1, "fabric"); P(f"{id}-back", b[0], b[1], 0.42, 0.8, b[2], b[3], "fabric")
        elif kind == "bench":
            P(f"{id}-seat", x0, x1, 0.4, 0.45, z0, z1, "fitout"); legs(0.4)
        elif kind == "toilet":
            b = band(0.18); P(f"{id}-cistern", b[0], b[1], 0.0, 1.1, b[2], b[3], "ceramic")
            i = {"w": (x0 + 0.18, x1, z0 + 0.03, z1 - 0.03), "e": (x0, x1 - 0.18, z0 + 0.03, z1 - 0.03), "s": (x0 + 0.03, x1 - 0.03, z0 + 0.18, z1), "n": (x0 + 0.03, x1 - 0.03, z0, z1 - 0.18)}[side]; P(f"{id}-bowl", i[0], i[1], 0.0, 0.42, i[2], i[3], "ceramic")
        elif kind == "basin":
            P(f"{id}-vanity", x0, x1, 0.25, 0.8, z0, z1, "fitout"); P(f"{id}-top", x0, x1, 0.8, 0.86, z0, z1, "ceramic")
        elif kind == "bath":
            P(f"{id}-tub", x0, x1, 0.0, 0.1, z0, z1, "ceramic"); P(f"{id}-rim", x0, x1, 0.1, 0.58, z0, z1, "ceramic", holes=[(x0 + 0.07, x1 - 0.07, z0 + 0.07, z1 - 0.07)], hn="y")
        elif kind == "shower":
            P(f"{id}-tray", x0, x1, 0.0, 0.04, z0, z1, "ceramic")
        elif kind == "kitchen-run":
            P(f"{id}-units", x0, x1, 0.0, 0.88, z0, z1, "fitout"); P(f"{id}-worktop", x0, x1, 0.88, 0.92, z0, z1, "stone")
        elif kind == "island":
            P(f"{id}-units", x0 + 0.03, x1 - 0.03, 0.0, 0.88, z0 + 0.03, z1 - 0.03, "fitout"); P(f"{id}-worktop", x0, x1, 0.88, 0.92, z0, z1, "stone")
        else:
            P(id, x0, x1, 0.0, 2.2 if (tall or kind == "wardrobe") else FURN_H.get(kind, 0.9), z0, z1, mat)


def PLAN(E, id, pts, y0, y1, mat, rg, role="ground", bone="site", voids=(), **fl):
    """🗺️ A plate between the heights y0 and y1 over the plan polygon pts (x, z) without its voids."""
    xs = [p[0] for p in pts]; zs = [p[1] for p in pts]
    e = dict(t="plan", id=id, pts=pts, voids=list(voids), x0=min(xs), x1=max(xs), y0=y0, y1=y1, z0=min(zs), z1=max(zs), mat=mat, rg=rg, role=role, bone=bone, fl=fl)
    E.append(e)
    return e


NET_STEP = {50: 0.75, 100: 1.5}


def net_lines(scale):
    """🕸️ The strands of the ball net as lines: `long` the points (x, y) of the strands that run along the court over the arches, `hoops` the z of the strands that follow
    the arch between two pipes, and per gable (`south`, `north`) the upright strands (x, y0, y1) and the level strands (y, x0, x1); the north gable leaves the door free."""
    m = {50: 20, 100: 10, 200: 5}[scale]; h = {50: 3, 100: 1, 200: 0}[scale]
    out = dict(long=arch_line(m, NET_IN)[1:-1], hoops=[ARCH_Z[j] + (ARCH_Z[1] - ARCH_Z[0]) * (q + 1) / (h + 1) for j in range(6) for q in range(h)])
    xi = XO - PARAPET_T; step = NET_STEP.get(scale)
    for nm in ("south", "north"):
        up = []; lev = []; door = nm == "north"; dy = ROOF_TOP + NET_DOOR[2]
        if step:
            n = int(xi / step - 1e-9)
            for k in range(-n, n + 1):
                x = k * step
                if door and NET_DOOR[0] < x < NET_DOOR[1]: up.append((x, dy, arch_y_at_x(x, NET_IN)))
                else: up.append((x, ROOF_TOP, arch_y_at_x(x, NET_IN)))
            for j in range(int((ARCH_RISE - NET_IN - 0.05) / step - 1e-9) + 1):
                y = PARAPET_TOP + 0.05 + j * step; x1 = arch_x_at_y(y, NET_IN); x0 = -x1
                if door and y < dy: lev += [(y, x0, NET_DOOR[0]), (y, NET_DOOR[1], x1)]
                else: lev.append((y, x0, x1))
        out[nm] = dict(up=up, level=lev)
    return out


def court(E, scale):
    """🏸️ The badminton court under seven emerald pipe arches on base plates, enclosed by a ball net of strands along the court, hoops between the pipes and two gables; a door frame in the north gable."""
    y = ROOF_TOP; n = {50: 32, 100: 24, 200: 16, 500: 12}[scale]
    for k, z in enumerate(ARCH_Z):
        ARCH(E, f"court-arch-{k + 1}", z, n)
    if scale == 500: return
    st = MINT[scale]; net = dict(texture=True, slender=True); N = net_lines(scale)
    if scale in (50, 100):
        for k, z in enumerate(ARCH_Z):
            for nm, sx in (("west", -1), ("east", 1)):
                B(E, f"court-arch-{k + 1}-base-{nm}", sx * ARCH_FOOT - 0.1, sx * ARCH_FOOT + 0.1, PARAPET_TOP, PARAPET_TOP + st, z - 0.13, z + 0.13, "emerald-steel", "court-fence")
                if scale == 50:
                    for j, (dx, dz) in enumerate(((-0.075, -0.105), (0.075, -0.105), (-0.075, 0.105), (0.075, 0.105))):
                        B(E, f"court-arch-{k + 1}-bolt-{nm}-{j + 1}", sx * ARCH_FOOT + dx - 0.012, sx * ARCH_FOOT + dx + 0.012, PARAPET_TOP + st, PARAPET_TOP + st + 0.02, z + dz - 0.012, z + dz + 0.012, "steel", "court-fence")
    for k, (x, yy) in enumerate(N["long"]):
        B(E, f"court-net-strand-{k + 1:02d}", x - st / 2, x + st / 2, yy - st / 2, yy + st / 2, COURT_Z[0], COURT_Z[1], "net", "court-fence", role="texture", **net)
    for k, z in enumerate(N["hoops"]):
        ARCH(E, f"court-net-hoop-{k + 1:02d}", z, n, r=st / 2, mat="net", d=NET_IN, **net)
    for nm, zc in (("south", COURT_Z[0]), ("north", COURT_Z[1])):
        for k, (x, y0, y1) in enumerate(N[nm]["up"]):
            B(E, f"court-net-{nm}-upright-{k + 1:02d}", x - st / 2, x + st / 2, y0, y1, zc - st / 2, zc + st / 2, "net", "court-fence", role="texture", **net)
        for k, (yy, x0, x1) in enumerate(N[nm]["level"]):
            B(E, f"court-net-{nm}-level-{k + 1:02d}", x0, x1, yy - st / 2, yy + st / 2, zc - st / 2, zc + st / 2, "net", "court-fence", role="texture", **net)
    d = max(0.05, st); zc = COURT_Z[1]
    if scale == 200:
        for nm, x0, x1, y0 in (("post-west", NET_DOOR[0] - d, NET_DOOR[0], y), ("post-east", NET_DOOR[1], NET_DOOR[1] + d, y), ("head", NET_DOOR[0], NET_DOOR[1], y + NET_DOOR[2])):
            B(E, f"court-door-{nm}", x0, x1, y0, y + NET_DOOR[2] + d, zc - d / 2, zc + d / 2, "emerald-steel", "court-fence")
        B(E, "court-gate-net", NET_DOOR[0], NET_DOOR[1], y, y + NET_DOOR[2], zc - 0.005, zc + 0.005, "net", "court-fence", role="texture", sheet=True, texture=True)
    if scale in (50, 100):
        B(E, "court-door-post-west", NET_DOOR[0] - d, NET_DOOR[0], y, y + NET_DOOR[2] + d, zc - d / 2, zc + d / 2, "emerald-steel", "court-fence")
        B(E, "court-door-post-east", NET_DOOR[1], NET_DOOR[1] + d, y, y + NET_DOOR[2] + d, zc - d / 2, zc + d / 2, "emerald-steel", "court-fence")
        B(E, "court-door-head", NET_DOOR[0], NET_DOOR[1], y + NET_DOOR[2], y + NET_DOOR[2] + d, zc - d / 2, zc + d / 2, "emerald-steel", "court-fence")
        g = 0.03; gx = (NET_DOOR[0], NET_DOOR[1]); gy = (y + 0.05, y + NET_DOOR[2] - 0.01)
        for nm, x0, x1, y0, y1 in (("hinge", gx[0], gx[0] + g, *gy), ("lock", gx[1] - g, gx[1], *gy), ("bottom", gx[0] + g, gx[1] - g, gy[0], gy[0] + g), ("top", gx[0] + g, gx[1] - g, gy[1] - g, gy[1])):
            B(E, f"court-gate-{nm}", x0, x1, y0, y1, zc - g / 2, zc + g / 2, "emerald-steel", "court-fence")
        B(E, "court-gate-net", gx[0] + g, gx[1] - g, gy[0] + g, gy[1] - g, zc - 0.005, zc + 0.005, "net", "court-fence", role="texture", sheet=True, texture=True)
        xn = XO - PARAPET_T; b = 0.04
        for nm, sx in (("west", -1), ("east", 1)):
            B(E, f"court-rail-{nm}", sx * (ARCH_FOOT - NET_IN) - b / 2, sx * (ARCH_FOOT - NET_IN) + b / 2, PARAPET_TOP, PARAPET_TOP + b, COURT_Z[0], COURT_Z[1], "emerald-steel", "court-fence")
        B(E, "court-rail-south", -xn, xn, y, y + b, COURT_Z[0] - b / 2, COURT_Z[0] + b / 2, "emerald-steel", "court-fence")
        B(E, "court-rail-north-west", -xn, NET_DOOR[0] - d, y, y + b, zc - b / 2, zc + b / 2, "emerald-steel", "court-fence")
        B(E, "court-rail-north-east", NET_DOOR[1] + d, xn, y, y + b, zc - b / 2, zc + b / 2, "emerald-steel", "court-fence")
    pt = 0.04 if scale != 200 else 0.07
    for nm, sx in (("west", -1), ("east", 1)):
        B(E, f"badminton-post-{nm}", sx * 3.05 - pt / 2, sx * 3.05 + pt / 2, y, y + 1.55, COURT_C - pt / 2, COURT_C + pt / 2, "steel", "court-fence")
    B(E, "badminton-net", -3.05, 3.05, y + 0.79, y + 1.55, COURT_C - 0.01, COURT_C + 0.01, "net", "court-fence", role="texture", sheet=True, texture=True)
    if scale in (50, 100):
        w = 0.04 if scale == 50 else 0.05; t = 0.008 if scale == 50 else 0.015
        hl, hw = COURT_L / 2, COURT_W / 2
        def zline(nm, x, za, zb): B(E, f"court-line-{nm}", x - w / 2, x + w / 2, y, y + t, za, zb, "line-paint", "roof", role="texture", texture=True)
        def xline(nm, z, xa, xb): B(E, f"court-line-{nm}", xa, xb, y, y + t, z - w / 2, z + w / 2, "line-paint", "roof", role="texture", texture=True)
        zline("side-west", -hw + w / 2, COURT_C - hl, COURT_C + hl); zline("side-east", hw - w / 2, COURT_C - hl, COURT_C + hl)
        zline("singles-west", -hw + 0.46 - w / 2, COURT_C - hl + w, COURT_C + hl - w); zline("singles-east", hw - 0.46 + w / 2, COURT_C - hl + w, COURT_C + hl - w)
        for nm, sg in (("south", -1), ("north", 1)):
            xline(f"base-{nm}", COURT_C + sg * (hl - w / 2), -hw + w, hw - w)
            xline(f"long-service-{nm}", COURT_C + sg * (hl - 0.76 - w / 2), -hw + w, hw - w)
            xline(f"short-service-{nm}", COURT_C + sg * (1.98 + w / 2), -hw + w, hw - w)
            za, zb = sorted((COURT_C + sg * (1.98 + w), COURT_C + sg * (hl - w)))
            zline(f"centre-{nm}", 0.0, za, zb)


VER_BEAMS = (19.2, 20.9)
VER_POSTS = (-4.38, -2.2, 0.0, 2.2, 4.38)


def stair_y(z):
    """🪜️ The pitch line of the court stair through the tread noses."""
    return VER_TOP + RS_RISE + (RS_Z0 - z) * RS_RISE / GOING


def veranda(E, scale):
    """🪵️ The larch veranda that bridges from the garden door to the slope: boards on joists, beams and posts on pad footings, glass railings where the deck stands above the
    ground, and the steel stair that climbs from the landing of the garden stair along the east side to the gate of the roof."""
    f = VER_TOP; x0, x1 = VER_X; z0, z1 = VER_Z; rt = max(0.02, MINT[scale]); zj = 22.1
    if scale in (50, 100):
        bt = 0.028 if scale == 50 else 0.03
        if scale == 50:
            for k in range(34):
                B(E, f"veranda-board-{k + 1:02d}", x0, x1, f - bt, f, z0 + 0.006 + 0.15 * k, z0 + 0.144 + 0.15 * k, "larch", "veranda")["noplan"] = True
            B(E, "veranda-deck-plan", x0, x1, f - bt, f, z0, z1, "larch", "veranda").update(only2d=True, planonly=True)
        else: B(E, "veranda-deck", x0, x1, f - bt, f, z0, z1, "larch", "veranda")
        n = 16 if scale == 50 else 8; w = 0.06 if scale == 50 else 0.08
        for k in range(n):
            xa = x0 + 0.05 + k * (x1 - x0 - 0.1 - w) / (n - 1)
            B(E, f"veranda-joist-{k + 1:02d}", xa, xa + w, f - bt - 0.16, f - bt, z0, zj, "larch", "veranda")
        yb = f - bt - 0.16
        for k, zb in enumerate(VER_BEAMS):
            B(E, f"veranda-beam-{k + 1}", x0, x1, yb - 0.2, yb, zb - 0.05, zb + 0.05, "larch", "veranda")
            for j, x in enumerate(VER_POSTS):
                yp = SLOPE * (zb + PAD) + 0.02
                B(E, f"veranda-post-{k + 1}-{j + 1}", x - 0.06, x + 0.06, yp, yb - 0.2, zb - 0.06, zb + 0.06, "larch", "veranda")
                B(E, f"veranda-footing-{k + 1}-{j + 1}", max(x - PAD, x0), min(x + PAD, x1), SLOPE * (zb - PAD) - 0.5, yp, zb - PAD, zb + PAD, "concrete", "veranda")
    else:
        B(E, "veranda-deck", x0, x1, f - 0.2, f, z0, z1, "larch", "veranda")
        if scale == 200:
            for j, x in enumerate((-4.3, 0.0, 4.3)):
                B(E, f"veranda-post-1-{j + 1}", x - 0.1, x + 0.1, SLOPE * 19.1 - 0.15, f - 0.2, 19.1, 19.3, "larch", "veranda")
    if scale != 500:
        B(E, "veranda-railing-west", x0 + 0.04, x0 + 0.04 + rt, f, f + 1.0, z0, WING_Z[0], "safety-glass", "railings", role="glazing")
        B(E, "veranda-railing-east", x1 - 0.04 - rt, x1 - 0.04, f, f + 1.0, z0, WING_Z[0], "safety-glass", "railings", role="glazing")
    xa, xb = RS_X; top = ROOF_TOP; za, zb = RS_Z0, RS_Z1; g0 = RS_GATE[0]
    sw = MINT[scale] if scale >= 200 else 0.02; tt = max(0.04, sw); every = 3 if scale == 500 else 1
    for nm, x in (("wall", xa), ("free", xb - sw)):
        PZY(E, f"court-stair-stringer-{nm}", x, x + sw, [(za + 0.1, f), (za + 0.1, f + RS_RISE), (zb, top), (g0, top), (g0, top - 0.25), (zb, top - 0.25), (za - 0.25, f)], "steel", "court-stair")
    for k in range(every, RS_RISERS, every):
        B(E, f"court-stair-tread-{k:02d}", xa + sw, xb - sw, f + RS_RISE * k - tt, f + RS_RISE * k, za - GOING * k - 0.02, za - GOING * (k - every), "steel", "court-stair")["edge"] = "plan"
    B(E, "court-stair-landing", xa + sw, xb - sw, top - tt, top, g0, zb - 0.02, "steel", "court-stair")["edge"] = "plan"
    if scale == 500: return
    for nm, z in (("a", g0), ("b", zb - 0.08)) if scale <= 100 else ():
        B(E, f"court-stair-bracket-{nm}", xa + sw, xb - sw, top - 0.24, top - tt, z, z + 0.08, "steel", "court-stair")
    if scale == 50:
        zt = RS_Z0 - (PARAPET_TOP - 1.0 - f - RS_RISE) * GOING / RS_RISE
        PZY(E, "court-stair-handrail", xa, xa + 0.04, [(ZB - 0.05, stair_y(ZB - 0.05) + 0.9), (zt, stair_y(zt) + 0.9), (zt, stair_y(zt) + 0.94), (ZB - 0.05, stair_y(ZB - 0.05) + 0.94)], "steel", "court-stair")
    PZY(E, "court-stair-railing", xb - rt, xb, [(za, f + RS_RISE), (zb, top), (g0, top), (g0, top + 1.0), (zb, top + 1.0), (za, f + RS_RISE + 1.0)], "safety-glass", "railings", role="glazing")
    xd = xa + (0.02 if scale in (50, 100) else 0.0)
    PZY(E, "court-stair-railing-deck", xd, xd + rt, [(za, f + RS_RISE), (ZB, stair_y(ZB)), (ZB, stair_y(ZB) + 1.0), (za, f + RS_RISE + 1.0)], "safety-glass", "railings", role="glazing")
    B(E, "court-stair-railing-end", xa, xb - rt, top, top + 1.0, g0, g0 + rt, "safety-glass", "railings", role="glazing")


ZN = Z_PLOT[1] - LEAN[0]
SPLASH = (XO + 0.4, STOREYS[1]["zf"], ZB)
LAWN = [(X_PLOT[0], 0.0), (-XO, 0.0), (-XO, SPLASH[1]), (-SPLASH[0], SPLASH[1]), (-SPLASH[0], ZB), (-XO, ZB), (-XO, VER_Z[1]), (WING_X, VER_Z[1]), (WING_X, 0.0), (X_PLOT[1], 0.0), (X_PLOT[1], ZN), (X_PLOT[0], ZN)]
LAWN_ISLAND = [(XO, 0.0), (PATH_X[0], 0.0), (PATH_X[0], WING_Z[0] - LEAN[0]), (XO, WING_Z[0] - LEAN[0]), (XO, ZB), (SPLASH[0], ZB), (SPLASH[0], SPLASH[1]), (XO, SPLASH[1])]
SLOPE_STRIPS = [("lawn", "west", X_PLOT[0], -SPLASH[0], 0.0, Z_PLOT[1]), ("lawn", "west-front", -SPLASH[0], -XO, 0.0, SPLASH[1]), ("lawn", "west-back", -SPLASH[0], -XO, ZB, Z_PLOT[1]), ("lawn", "north", -XO, WING_X, VER_Z[1], Z_PLOT[1]),
                ("lawn", "east", WING_X, X_PLOT[1], 0.0, Z_PLOT[1]), ("lawn", "island", SPLASH[0], PATH_X[0], 0.0, WING_Z[0]), ("lawn", "island-front", XO, SPLASH[0], 0.0, SPLASH[1]), ("lawn", "island-back", XO, SPLASH[0], ZB, WING_Z[0]),
                ("gravel", "splash-west", -SPLASH[0], -XO, SPLASH[1], ZB), ("gravel", "splash-east", XO, SPLASH[0], SPLASH[1], ZB), ("gravel", "veranda-bed", VER_X[0], VER_X[1], VER_Z[0], VER_Z[1])]
DRIVE = (GARAGE_DOOR[0] - 0.1, GARAGE_DOOR[1] + 0.1)
WALK = (1.8, XI)
BRANCH = -1.3
PAVING = [(DRIVE[0], Z_STREET), (DRIVE[1], Z_STREET), (DRIVE[1], 0.0), (WALK[0], 0.0), (WALK[0], Z_STREET), (WALK[1], Z_STREET), (WALK[1], BRANCH), (WING_X, BRANCH), (WING_X, 0.0), (XI, 0.0), (XI, 9.0), (-XI, 9.0), (-XI, 0.0), (DRIVE[0], 0.0)]
FRONT_LAWN_EAST = [(WALK[1], Z_STREET), (X_PLOT[1], Z_STREET), (X_PLOT[1], 0.0), (WING_X, 0.0), (WING_X, BRANCH), (WALK[1], BRANCH)]
PAD = 0.2


def slope_band(za, zb, lip=False):
    """⛰️ The profile (z, y) of a layer of the thickness LAY on the slope from za to zb with upright ends."""
    return [(za, SLOPE * za - LAY), (zb, SLOPE * zb - LAY), (zb, SLOPE * zb), (za, SLOPE * za)]


def flights():
    """🪜️ The flights of the garden stair as (z of the first riser, level below it, z of the last riser, level above it)."""
    r = path_risers(); out = []
    for f in range(PATH_FLIGHTS):
        a = r[f * PATH_N]; b = r[(f + 1) * PATH_N - 1]; out.append((a[0], a[1] - PATH_RISE, b[0], b[1]))
    return out


def terrain(E, scale):
    """⛰️ The site model: street, the forecourt cut into the hill between the two retaining walls that carry on the walls of the house, driveway and entrance path between front
    lawns, the slope under one seamless lawn with gravel strips along the house, the garden stair with its handrail from the forecourt to the landing beside the veranda."""
    z0, z1 = Z_PLOT; g = dict(role="ground", bone="site"); top = SLOPE * z1 - LAY; rt = max(0.02, MINT[scale]); lean = (0.0, LAY) if scale == 500 else LEAN
    lip0 = [(lean[0], -lean[1])] + ([(0.0, 0.0)] if lean[0] else []); wt = lambda z: 0.2 + (BOX_SOFFIT - 0.2) * z / RW_Z
    B(E, "terrain-street", X_PLOT[0], X_PLOT[1], -LAY, 0.0, z0, Z_STREET, "asphalt", "terrain", sectionFaces=["-u", "+u", "-w"], **g)
    B(E, "terrain-front-lawn-west", X_PLOT[0], DRIVE[0], -LAY, 0.0, Z_STREET, 0.0, "lawn", "terrain", sectionFaces=["-u"], **g)
    B(E, "terrain-front-lawn-middle", DRIVE[1], WALK[0], -LAY, 0.0, Z_STREET, 0.0, "lawn", "terrain", **g)
    PLAN(E, "terrain-front-lawn-east", FRONT_LAWN_EAST, -LAY, 0.0, "lawn", "terrain", sectionFaces=["+u"])
    PLAN(E, "terrain-paving", PAVING, -LAY, 0.0, "paving", "terrain")["edge"] = True
    for nm, xa, xb, f in (("west", X_PLOT[0], -XO, "-u"), ("east", XO, X_PLOT[1], "+u")):
        PZY(E, f"terrain-hill-{nm}", xa, xb, [(z0, Y_DATUM), (z1, Y_DATUM), (z1, top)] + lip0 + [(0.0, -LAY), (z0, -LAY)], "soil", "terrain", sectionFaces=[f, "-v", "-w", "+w"], **g)
    PZY(E, "terrain-pit", -XO, XO, [(z0, Y_DATUM), (z1, Y_DATUM), (z1, top), (ZB + lean[0], SLOPE * ZB - lean[1]), (ZB, SLOPE * ZB - (0.0 if lean[0] else LAY)), (ZB, Y_BASE), (9.0, Y_BASE), (9.0, -LAY), (z0, -LAY)], "soil", "terrain", sectionFaces=["-v", "-w", "+w"], **g)
    for nm, sx in (("west", -1), ("east", 1)):
        xa, xb = sorted((sx * XI, sx * XO))
        PZY(E, f"retaining-wall-{nm}", xa, xb, [(0.0, -LAY), (9.0, -LAY), (9.0, BOX_SOFFIT), (RW_Z, BOX_SOFFIT), (0.0, 0.2)], "concrete", "site-walls", bone="site")
        ga, gb = sorted((sx * XI, sx * (XI + rt)))
        PZY(E, f"retaining-wall-guard-{nm}", ga, gb, [(0.0, wt(0.0)), (RW_Z, wt(RW_Z)), (RW_Z, wt(RW_Z) + 1.05), (0.0, wt(0.0) + 1.05)], "safety-glass", "railings", role="glazing", bone="site")
    ze = WING_Z[0]
    if scale == 500:
        for (mat, nm, xa, xb, za, zb) in SLOPE_STRIPS: PZY(E, f"terrain-{mat}-{nm}", xa, xb, slope_band(za, zb), mat, "terrain", **g)
    else:
        PLATE(E, "terrain-lawn", LAWN, "lawn", ends=[(X_PLOT[0], X_PLOT[1], z1)])
        PLATE(E, "terrain-lawn-island", LAWN_ISLAND, "lawn", ends=[(XO, PATH_X[0], ze)])
        for (mat, nm, xa, xb, za, zb) in SLOPE_STRIPS:
            if mat == "gravel": PLATE(E, f"terrain-{mat}-{nm}", R(xa, xb, za, zb), mat)
            PZY(E, f"terrain-{mat}-{nm}-2d", xa, xb, slope_band(za, zb), mat, "terrain", **g)["only2d"] = True
    if scale in (50, 100):
        pts = [(LEAN[0], -LEAN[1])]; y = 0.0
        for (z, yn) in path_risers(): pts += [(z, y), (z, yn)]; y = yn
        PZY(E, "garden-stair-path", PATH_X[0], PATH_X[1], pts[:-1] + [(ze, SLOPE * ze - LAY)], "paving", "terrain", **g).update(edge=True, onhill=True)
        PZY(E, "garage-ramp", GARAGE_DOOR[0], GARAGE_DOOR[1], [(8.2, 0.0), (9.0, 0.0), (9.0, STOREYS[0]["ffl"])], "paving", "terrain", **g)["edge"] = True
        B(E, "entrance-step", ENTRANCE[0] - 0.35, XI, 0.0, STOREYS[0]["ffl"], 8.0, 9.0, "paving", "terrain", **g)["edge"] = True
        x = PATH_X[0] + 0.06; h = 0.04
        for k, (za, ya, zb, yb) in enumerate(flights()):
            PZY(E, f"garden-stair-handrail-{k + 1}", x, x + h, [(za, ya + 0.95), (zb, yb + 0.95), (zb, yb + 0.95 + h), (za, ya + 0.95 + h)], "steel", "site-walls", bone="site")
            B(E, f"garden-stair-post-{k + 1}-foot", x, x + h, ya + PATH_RISE, ya + 0.95, za, za + h, "steel", "site-walls", bone="site")
            B(E, f"garden-stair-post-{k + 1}-head", x, x + h, yb, yb + 0.95, zb - h, zb, "steel", "site-walls", bone="site")
    else:
        PZY(E, "garden-stair-path", PATH_X[0], PATH_X[1], lip0 + [(0.0, PATH_RISE), (ze, VER_TOP - PATH_RISE), (ze, SLOPE * ze - LAY)], "paving", "terrain", **g).update(edge=True, onhill=True)
    PZY(E, "garden-stair-landing", XO, WING_X, [(ze, SLOPE * ze - LAY), (WING_Z[1] + lean[0], SLOPE * WING_Z[1] - lean[1]), (WING_Z[1], VER_TOP), (ze, VER_TOP)], "paving", "terrain", **g).update(edge=True, onhill=True)


TERRAIN_SOLIDS = ["terrain-street", "terrain-front-lawn-west", "terrain-front-lawn-middle", "terrain-front-lawn-east", "terrain-paving", "terrain-hill-west", "terrain-hill-east", "terrain-pit", "garden-stair-path", "garden-stair-landing"]


def massing(E):
    """🧱️ The house at 1:500: per storey a slab, two bridge walls with their render and the tiny windows, the hill-side wall and the recessed glazing."""
    t = MINT[500]; lev = skin_levels(500)
    for i, s in enumerate(STOREYS):
        sid = SHORT[s["id"]]; ffl = s["ffl"]; zf = s["zf"]; base, top = lev[i]
        B(E, f"{sid}-slab", -XI, XI, ffl - (0.45 if i == 0 else 0.40), ffl, zf + (t if i else 0.0), ZI, "concrete", "soffit" if i else "wall-north")
        if i: B(E, f"{sid}-fascia", -XI, XI, base, ffl, zf, zf + t, "cladding", "soffit")
        for nm, sx in (("east", 1), ("west", -1)):
            xa, xb = sorted((sx * XI, sx * (XO - t))); wins = tiny_windows(s, nm)
            B(E, f"{sid}-wall-{nm}", xa, xb, base, top, zf, ZB, "concrete", f"wall-{nm}", holes=wins, hn="x" if wins else None)
            xa, xb = sorted((sx * (XO - t), sx * XO))
            B(E, f"{sid}-wall-{nm}-render", xa, xb, base, top, zf, ZB, "cladding", f"wall-{nm}", holes=wins, hn="x" if wins else None)
            for k, w in enumerate(wins):
                xa, xb = sorted((sx * (XI + 0.1), sx * (XI + 0.3)))
                B(E, f"{sid}-wall-{nm}-window-{k}", xa, xb, w[2], w[3], w[0], w[1], "glass", "glazing", role="glazing")
        g = zf + (LOGGIA if i else 0.2)
        B(E, f"{sid}-wall-north", -XI, XI, ffl, top, ZI, ZB, "cladding" if i == 3 else "concrete", "wall-north")
        B(E, f"{sid}-front-glass" if i else "garage-door", -XI, XI, ffl, ffl + CLEAR, g, g + 0.2, "glass" if i else "larch", "glazing" if i else "wall-south", role="glazing" if i else "body")
        if i:
            B(E, f"{sid}-loggia-railing", -XI, XI, ffl, ffl + 1.1, zf, zf + 0.2, "safety-glass", "railings", role="glazing")
    xi = XO - PARAPET_T
    B(E, "roof-slab", -XI, XI, ROOF_RC[0], ROOF_TOP - 0.2, -3.0 + t, ZI, "concrete", "roof")
    B(E, "roof-fascia", -XI, XI, ROOF_RC[0], PARAPET_TOP, -3.0, -3.0 + t, "cladding", "roof")
    B(E, "court-floor", -XI, XI, ROOF_TOP - 0.2, ROOF_TOP, -3.0 + t, COURT_Z[1], "sports-floor", "roof")
    B(E, "roof-pavers", -XI, XI, ROOF_TOP - 0.2, ROOF_TOP, COURT_Z[1], ZI, "paving", "roof")
    B(E, "lift-overrun", -SP, SX[0], ROOF_TOP, ROOF_TOP + 0.6, S0, LIFT[3] + PART, "cladding", "roof")["edge"] = True
    PLAN(E, "roof-railing", ring(XI, -3.0 + t, ZI, t, RS_GATE), PARAPET_TOP, ROOF_TOP + 1.05, "safety-glass", "railings", role="glazing", bone="house")
    B(E, "heat-pump", HEAT_PUMP[0], HEAT_PUMP[1], ROOF_TOP, ROOF_TOP + 0.9, HEAT_PUMP[2], HEAT_PUMP[3], "unit", "heat-pump")


def interior_thermal(E, scale):
    """🌡️ The interior of a coarser scale as a few thermal-only room bodies per storey (the fit-out the envelope encloses)."""
    d = {100: 0.3, 200: 0.4, 500: 0.6}[scale]
    for i, s in enumerate(STOREYS):
        n = {100: 8, 200: 3, 500: 3}[scale]; z0 = gi(s) + d; z1 = ZI - d; w = (z1 - z0 - (n - 1) * d) / n
        for k in range(n):
            B(E, f"{SHORT[s['id']]}-interior-{k + 1}", -XI + d, XI - d, s["ffl"] + d, s["ffl"] + CLEAR - d, z0 + k * (w + d), z0 + k * (w + d) + w, "finish", "interior")["thonly"] = True


def build(scale):
    E = []
    if scale != 50: interior_thermal(E, scale)
    terrain(E, scale)
    if scale == 500: massing(E)
    else:
        shell(E, scale); interior(E, scale)
    court(E, scale); veranda(E, scale)
    ids = set()
    for e in E:
        e.setdefault("thonly", False); e.setdefault("holes", []); e.setdefault("hn", None)
        if e["thonly"]: e["tone"] = 0.8; continue
        assert e["id"] not in ids, e["id"]
        ids.add(e["id"])
        e["tone"] = MAT_TONE[e["mat"]]
    return E


ORIGIN = {"site": (0.0, 0.0, ZC), "house": (-4.5, -0.1, 12.0), "slide-top": (-2.11, 9.1, -0.92)}

def loc(bone, x, y, z):
    o = ORIGIN[bone]
    return [r6(x - o[0]), r6(y - o[1]), r6(z - o[2])]


def untwisted(pts):
    """🌀 One rotation per station of a round pipe, [x, y, z, w]: the section stands across the centre line (central difference, as the loft does on its own) and its x axis is carried from station to station without turning about the pipe, so that the tube is not wrung to a waist where the centre line passes the bone axis (the apex of an arch)."""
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
        out.append([r6(v / L) for v in q])
    return out

def spans(prof, c, ax):
    """📏️ The intervals of the other coordinate where the line `ax = c` lies inside the polygon."""
    hits = []
    n = len(prof)
    for k in range(n):
        a, b = prof[k], prof[(k + 1) % n]
        u0, u1 = a[ax], b[ax]
        if (u0 <= c < u1) or (u1 <= c < u0):
            t = (c - u0) / (u1 - u0); hits.append(a[1 - ax] + t * (b[1 - ax] - a[1 - ax]))
    hits.sort()
    return [(hits[k], hits[k + 1]) for k in range(0, len(hits) - 1, 2) if hits[k + 1] - hits[k] > 1e-9]


def slab_range(prof, a, b, ax):
    """📐️ The extent of the other coordinate of the polygon inside the slab a <= ax <= b."""
    vals = [p[1 - ax] for p in prof if a + 1e-9 < p[ax] < b - 1e-9]
    for c in (a + 1e-7, b - 1e-7):
        for s in spans(prof, c, ax): vals += [s[0], s[1]]
    return (min(vals), max(vals)) if vals else None


def rect(x0, y0, x1, y1):
    return dict(kind="rect", x=r6(min(x0, x1)), y=r6(min(y0, y1)), w=r6(abs(x1 - x0)), h=r6(abs(y1 - y0)))


def poly(pts, closed=True):
    return dict(kind="poly", points=[[r6(p[0]), r6(p[1])] for p in pts], closed=closed)


def poly_holes(pts, holes):
    """🕳️ A polygon with rectangular holes (a0, a1, b0, b1) as one path; without holes a plain polygon."""
    if not holes: return poly(pts)
    d = "M " + " L ".join(f"{r6(a)} {r6(b)}" for (a, b) in pts) + " Z"
    for (a0, a1, b0, b1) in holes: d += f" M {r6(a0)} {r6(b0)} L {r6(a1)} {r6(b0)} L {r6(a1)} {r6(b1)} L {r6(a0)} {r6(b1)} Z"
    return dict(kind="path", d=d)


def path_rect_holes(x0, y0, x1, y1, holes):
    d = f"M {r6(x0)} {r6(y0)} L {r6(x1)} {r6(y0)} L {r6(x1)} {r6(y1)} L {r6(x0)} {r6(y1)} Z"
    for (a0, a1, b0, b1) in holes: d += f" M {r6(a0)} {r6(b0)} L {r6(a1)} {r6(b0)} L {r6(a1)} {r6(b1)} L {r6(a0)} {r6(b1)} Z"
    return dict(kind="path", d=d)


def subtract(iv, cuts):
    out = [iv]
    for (c0, c1) in cuts:
        nxt = []
        for (a, b) in out:
            if c1 <= a or c0 >= b: nxt.append((a, b)); continue
            if c0 > a: nxt.append((a, c0))
            if c1 < b: nxt.append((c1, b))
        out = nxt
    return out


def cut_shapes(e, mode, c):
    """✂️ The cut faces of an element: mode `plan` cuts at height c (coordinates x, z), `front` at x = c (z, y), `elev` at z = c (x, y)."""
    out = []
    if e["t"] == "box":
        ax = {"plan": ("y0", "y1"), "front": ("x0", "x1"), "elev": ("z0", "z1")}[mode]
        if not (e[ax[0]] + 1e-9 < c < e[ax[1]] - 1e-9): return out
        n = {"plan": "y", "front": "x", "elev": "z"}[mode]
        u, v = {"plan": (("x0", "x1"), ("z0", "z1")), "front": (("z0", "z1"), ("y0", "y1")), "elev": (("x0", "x1"), ("y0", "y1"))}[mode]
        U = (e[u[0]], e[u[1]]); V = (e[v[0]], e[v[1]])
        hn = e["hn"]
        if not e["holes"]: return [rect(U[0], V[0], U[1], V[1])]
        if hn == n: return [path_rect_holes(U[0], V[0], U[1], V[1], e["holes"])]
        axes = {"x": ("z", "y"), "z": ("x", "y"), "y": ("x", "z")}[hn]
        ncoord = n
        if ncoord == axes[0]:
            cuts = [(h[2], h[3]) for h in e["holes"] if h[0] < c < h[1]]; along = axes[1]
        else:
            cuts = [(h[0], h[1]) for h in e["holes"] if h[2] < c < h[3]]; along = axes[0]
        uname = u[0][0]; vname = v[0][0]
        if along == uname:
            return [rect(a, V[0], b, V[1]) for (a, b) in subtract(U, cuts)]
        return [rect(U[0], a, U[1], b) for (a, b) in subtract(V, cuts)]
    if e["t"] == "pzy":
        if mode == "front":
            return [poly_holes(e["prof"], e["holes"])] if e["x0"] + 1e-9 < c < e["x1"] - 1e-9 else []
        if mode == "elev": return [rect(e["x0"], a, e["x1"], b) for iv in spans(e["prof"], c, 0) for (a, b) in subtract(iv, [(h[2], h[3]) for h in e["holes"] if h[0] < c < h[1]])]
        return [rect(e["x0"], a, e["x1"], b) for iv in spans(e["prof"], c, 1) for (a, b) in subtract(iv, [(h[0], h[1]) for h in e["holes"] if h[2] < c < h[3]])]
    if e["t"] == "pxy":
        if mode == "elev":
            return [poly_holes(e["prof"], e["holes"])] if e["z0"] + 1e-9 < c < e["z1"] - 1e-9 else []
        if mode == "front": return [rect(e["z0"], a, e["z1"], b) for iv in spans(e["prof"], c, 0) for (a, b) in subtract(iv, [(h[2], h[3]) for h in e["holes"] if h[0] < c < h[1]])]
        return [rect(a, e["z0"], b, e["z1"]) for iv in spans(e["prof"], c, 1) for (a, b) in subtract(iv, [(h[0], h[1]) for h in e["holes"] if h[2] < c < h[3]])]
    if e["t"] == "plan":
        if mode == "plan": return [poly(e["pts"])] if e["y0"] + 1e-9 < c < e["y1"] - 1e-9 else []
        ax = 0 if mode == "front" else 1; gaps = [g for v in e["voids"] for g in spans(v, c, ax)]
        return [rect(a, e["y0"], b, e["y1"]) for iv in spans(e["pts"], c, ax) for (a, b) in subtract(iv, gaps)]
    if e["t"] == "arch":
        if mode == "front":
            y = arch_y_at_x(c)
            if y is None: return []
            return [dict(kind="ellipse", cx=r6(e["z"]), cy=r6(y), rx=ARCH_R, ry=r6(ARCH_R / max(abs(arch_tangent(c)[0]), 0.2)))]
        if mode == "plan":
            if not (PARAPET_TOP < c < PARAPET_TOP + ARCH_RISE): return []
            x = arch_x_at_y(c)
            return [dict(kind="ellipse", cx=r6(sx * x), cy=r6(e["z"]), rx=r6(ARCH_R / max(abs(arch_tangent(x)[1]), 0.2)), ry=ARCH_R) for sx in (1, -1)]
    return out


def view_pieces(e, mode, facing, c):
    """👁️ The visible faces of an element beyond the cut c as (depth key, geometry, bbox or None); a larger key is nearer."""
    out = []
    t = e["t"]
    if e.get("thonly"): return out
    pk = lambda top: (-900 + top / 1000 if e.get("onhill") else -1000 + top / 1000) if e["role"] == "ground" else top
    if mode == "plan":
        if t == "box":
            if c is not None and e["y1"] > c - 1e-9: return out
            g = path_rect_holes(e["x0"], e["z0"], e["x1"], e["z1"], e["holes"]) if e["holes"] and e["hn"] == "y" else rect(e["x0"], e["z0"], e["x1"], e["z1"])
            out.append((pk(e["y1"]), g, (e["x0"], e["z0"], e["x1"], e["z1"]) if g["kind"] == "rect" else None))
        elif t in ("pzy", "pxy"):
            ax = 0
            us = sorted(set([p[0] for p in e["prof"]] + ([v for sp in spans(e["prof"], c, 1) for v in sp] if c is not None else [])))
            for k in range(len(us) - 1):
                rg = slab_range(e["prof"], us[k], us[k + 1], 0)
                if not rg: continue
                top = rg[1]
                if c is not None and top > c - 1e-9: continue
                bb = (e["x0"], us[k], e["x1"], us[k + 1]) if t == "pzy" else (us[k], e["z0"], us[k + 1], e["z1"])
                out.append((pk(top), rect(*bb), bb))
        elif t == "plan":
            if c is None or e["y1"] <= c - 1e-9: out.append((pk(e["y1"]), poly(e["pts"]), None))
        elif t == "arch":
            if c is not None: return out
            bb = (e["x0"], e["z0"], e["x1"], e["z1"]); out.append((e["y1"], rect(*bb), bb))
        return out
    if e["mat"] == "line-paint": return out
    along = "z" if mode == "elev" else "x"
    lo, hi = e[along + "0"], e[along + "1"]
    towards_plus = (mode == "elev") == (facing == "forward")
    if c is not None:
        if towards_plus and hi <= c + 1e-9: return out
        if not towards_plus and lo >= c - 1e-9: return out
        if lo < c - 1e-9 < hi - 2e-9 and t == "box":
            if e["holes"] and e["hn"] == "y":
                j = 2 if mode == "elev" else 0; far = max(h[j + 1] for h in e["holes"]) if towards_plus else min(h[j] for h in e["holes"])
                if (far > c) == towards_plus:
                    bb = ((e["x0"], e["y0"], e["x1"], e["y1"]) if mode == "elev" else (e["z0"], e["y0"], e["z1"], e["y1"])); out.append(((-far if towards_plus else far), rect(*bb), bb))
            return out
        if t in ("pzy",) and mode == "front" and lo < c < hi: return out
        if t in ("pxy",) and mode == "elev" and lo < c < hi: return out
    key = (lambda near: 1000.0) if (e.get("onhill") and (mode == "elev") == towards_plus) else (lambda near: -near) if towards_plus else (lambda near: near)
    near = (max(lo, c) if c is not None else lo) if towards_plus else (min(hi, c) if c is not None else hi)
    if t == "plan":
        bb = ((e["z0"], e["y0"], e["z1"], e["y1"]) if mode == "front" else (e["x0"], e["y0"], e["x1"], e["y1"])); out.append((key(near), rect(*bb), bb))
    elif t == "box":
        U = (e["x0"], e["x1"]) if mode == "elev" else (e["z0"], e["z1"])
        if e["holes"] and e["hn"] == along:
            out.append((key(near), path_rect_holes(U[0], e["y0"], U[1], e["y1"], e["holes"]), None))
        else:
            bb = (U[0], e["y0"], U[1], e["y1"]); out.append((key(near), rect(*bb), bb))
    elif (t == "pzy" and mode == "front") or (t == "pxy" and mode == "elev"):
        out.append((key(near), poly_holes(e["prof"], e.get("holes")), None))
    elif t in ("pzy", "pxy"):
        us = sorted(set(p[0] for p in e["prof"]))
        W = (e["x0"], e["x1"]) if t == "pzy" else (e["z0"], e["z1"])
        for k in range(len(us) - 1):
            a, b = us[k], us[k + 1]
            if c is not None:
                if towards_plus:
                    if b <= c + 1e-9: continue
                    a = max(a, c)
                else:
                    if a >= c - 1e-9: continue
                    b = min(b, c)
            rg = slab_range(e["prof"], a, b, 0)
            if not rg or rg[1] - rg[0] < 1e-9: continue
            bb = (W[0], rg[0], W[1], rg[1]); out.append((key(a if towards_plus else b), rect(*bb), bb))
    elif t == "arch":
        if mode == "elev": out.append((key(near), poly(arch_band(e["n"], e["r"])), None))
        else:
            crown = [(e["z"] + e["r"] * math.cos(math.pi * k / 8), e["y1"] - e["r"] + e["r"] * math.sin(math.pi * k / 8)) for k in range(9)]
            out.append((key(near), poly([(e["z0"], e["y0"]), (e["z1"], e["y0"])] + crown), (e["z0"], e["y0"], e["z1"], e["y1"])))
    return out


def bbox_of(g):
    if g["kind"] == "rect": return (g["x"], g["y"], g["x"] + g["w"], g["y"] + g["h"])
    if g["kind"] == "poly":
        xs = [p[0] for p in g["points"]]; ys = [p[1] for p in g["points"]]; return (min(xs), min(ys), max(xs), max(ys))
    if g["kind"] == "ellipse": return (g["cx"] - g["rx"], g["cy"] - g["ry"], g["cx"] + g["rx"], g["cy"] + g["ry"])
    return None


def covered(bb, faces):
    """🙈️ Whether the rectangle bb lies inside the union of the rectangles `faces`."""
    near = [o for o in faces if o[0] < bb[2] - 1e-9 and o[2] > bb[0] + 1e-9 and o[1] < bb[3] - 1e-9 and o[3] > bb[1] + 1e-9]
    if any(o[0] <= bb[0] + 1e-9 and o[1] <= bb[1] + 1e-9 and o[2] >= bb[2] - 1e-9 and o[3] >= bb[3] - 1e-9 for o in near): return True
    us = sorted(set([bb[0], bb[2]] + [u for o in near for u in (o[0], o[2]) if bb[0] < u < bb[2]]))
    vs = sorted(set([bb[1], bb[3]] + [v for o in near for v in (o[1], o[3]) if bb[1] < v < bb[3]]))
    return bool(near) and all(any(o[0] <= (u0 + u1) / 2 <= o[2] and o[1] <= (v0 + v1) / 2 <= o[3] for o in near) for u0, u1 in zip(us, us[1:]) if u1 - u0 > 1e-9 for v0, v1 in zip(vs, vs[1:]) if v1 - v0 > 1e-9)


def crop_shapes(shapes, win):
    """🪟️ The shapes of a plan inside its frame: rectangles and polygons are clipped, what lies outside is dropped."""
    out = []
    for sh in shapes:
        k = sh["kind"]
        if k == "rect":
            x0, y0, x1, y1 = max(sh["x"], win[0]), max(sh["y"], win[1]), min(sh["x"] + sh["w"], win[2]), min(sh["y"] + sh["h"], win[3])
            if x1 - x0 < 1e-6 or y1 - y0 < 1e-6: continue
            sh.update(rect(x0, y0, x1, y1))
        elif k == "poly":
            pts = clip_poly([tuple(p) for p in sh["points"]], win)
            if len(pts) < 3: continue
            sh["points"] = [[r6(p[0]), r6(p[1])] for p in pts]
        elif k == "ellipse" and not (win[0] <= sh["cx"] <= win[2] and win[1] <= sh["cy"] <= win[3]): continue
        out.append(sh)
    return out


def draw(E, mode, facing="forward", c=None, std=False, hatch=True, poche=None, skip=lambda e: False, site_c=None, crop=None, ground=True):
    """🖊️ One drawing of the element list: the cut faces at c (heavy, hatched, `cut`) over the painter-sorted faces beyond it. A face
    in front hides what its rectangle covers; a wall pierced by tiny windows hides, together with the faces in front, what lies behind it, except the
    panes set in its own thickness. A thermal region that is hidden altogether keeps one face, behind a pierced wall a plain one whose edges cross no pane."""
    items = []
    E = [e for e in E if not (skip(e) or e.get("only3d") or e["id"].startswith("court-net") or e.get("noplan" if mode == "plan" and not std else "planonly"))]
    for n, e in enumerate(E):
        if e["fl"].get("texture") and std: continue
        for (k, g, bb) in ([] if (not ground and e["role"] == "ground") else view_pieces(e, mode, facing, site_c if (site_c is not None and e["bone"] == "site") else c)):
            items.append([k, n, e, g, bb, False])
        if site_c is not None and e["bone"] == "site":
            for g in cut_shapes(e, mode, site_c): items.append([1e6, n, e, g, None, True])
    items.sort(key=lambda it: (it[0], it[1]))
    keep = []
    solid_after = []
    pierced_after = []
    culled = []
    along = {"elev": "z", "front": "x"}.get(mode); across = {"elev": "x", "front": "z"}.get(mode)
    inside = lambda bb, o: o[0] <= bb[0] + 1e-9 and o[1] <= bb[1] + 1e-9 and o[2] >= bb[2] - 1e-9 and o[3] >= bb[3] - 1e-9
    for it in reversed(items):
        e = it[2]
        faces = [] if not (along and not it[5] and e["holes"] and e["hn"] == along) else e.get("faces") or [(e[across + "0"], e["y0"], e[across + "1"], e["y1"])]
        face = faces[0] if len(faces) == 1 else None
        bb = it[4] or bbox_of(it[3]) or face
        own = lambda o: (e["role"] == "glazing" or e["mat"] == "frame" or e.get("leaf")) and e[along + "0"] < o[5] + WALL and e[along + "1"] > o[4] - WALL
        pierced = [o for o in pierced_after if not own(o)]
        hidden = bb is not None and (any(inside(bb, o) for o in solid_after) or (any(o[0] < bb[2] and o[2] > bb[0] and o[1] < bb[3] and o[3] > bb[1] for o in pierced) and covered(bb, solid_after + pierced)))
        if not hidden: keep.append(it)
        else: culled.append(it + [face])
        if it[4] and e["role"] != "glazing" and not e["fl"].get("texture"): solid_after.append(it[4])
        else: pierced_after += [f + (e[along + "0"], e[along + "1"]) for f in faces]
    have = set(it[2]["rg"] for it in keep)
    panes = [bbox_of(it[3]) for it in keep if it[2]["role"] == "glazing" and it[3]["kind"] == "rect"]
    clear = lambda it: all((inside(p, b) and (it[6] or it[3]["kind"] == "rect")) or b[0] >= p[2] - 1e-9 or b[2] <= p[0] + 1e-9 or b[1] >= p[3] - 1e-9 or b[3] <= p[1] + 1e-9 for b in [it[4] or bbox_of(it[3]) or it[6]] for p in panes)
    for rg in sorted(set(it[2]["rg"] for it in culled) - have, key=[it[2]["rg"] for it in culled].index):
        shown = [it for it in culled if it[2]["rg"] == rg]
        it = next((c for c in shown if clear(c)), shown[0]) if pierced_after else shown[0]
        keep.append(it[:3] + [rect(*it[6]) if it[6] else it[3]] + it[4:6])
    keep.sort(key=lambda it: (-it[0], -it[1]))
    keep.reverse()
    shapes = []
    used = {}
    def add(e, g, z, cut, face=False):
        base = e["id"] + ("-cut" if cut else ""); used[base] = used.get(base, 0) + 1
        sid = base if used[base] == 1 else f"{base}-{used[base]}"
        role = e["role"] if (std or cut or e["role"] in ("ground", "glazing", "texture")) else "texture" if e.get("furn") else "detail"
        if (std or (mode != "plan" and not cut)) and role == "ground": role = "detail"
        if cut and e["role"] not in ("ground", "glazing"): role = "body"
        if face and e["mat"] in HATCH: sh_hatch = HATCH[e["mat"]]
        else: sh_hatch = None
        sh = dict(id=sid, bone=e["bone"], role=role, z=z, filled=not e["fl"].get("texture") or e["mat"] == "line-paint", tone=e["tone"], region=e["rg"], material=e["mat"])
        if cut and e["role"] == "ground":
            sh["hatch"] = "soil"; sh["tone"] = 0.86
        elif cut:
            sh["cut"] = True
            if e["rg"] == "interior": del sh["region"]
            if poche is not None and e["role"] not in ("glazing",): sh["tone"] = poche if e["mat"] in ("concrete", "masonry") else sh["tone"]
            elif hatch and e["mat"] in HATCH: sh["hatch"] = HATCH[e["mat"]]
        elif e.get("edge") in (True, mode):
            del sh["region"]
            if sh["role"] == "ground": sh["penMm"] = 0.13
        if sh_hatch: sh["hatch"] = sh_hatch
        sh.update(g)
        if mode != "plan" and not cut and e["rg"] == "glazing" and e["role"] == "glazing" and g["kind"] == "rect":
            back = dict(sh, id=sid + "-back", role="detail", z=z - 1, tone=0.9); del back["region"]
            if mode == "elev" and e["bone"] != "site": shift(back, -ORIGIN[e["bone"]][0], -ORIGIN[e["bone"]][1])
            shapes.append(back)
        if mode == "elev" and e["bone"] != "site":
            o = ORIGIN[e["bone"]]
            shift(sh, -o[0], -o[1])
        shapes.append(sh)
    z = 0
    for it in keep:
        z += 2; add(it[2], it[3], z, False, it[5])
    if c is not None:
        for e in E:
            if e.get("thonly"): continue
            for g in cut_shapes(e, mode, c):
                z += 1; add(e, g, z, True)
    if crop: shapes = crop_shapes(shapes, crop)
    return zshift(merge_ground(shapes), mode)


def zshift(shapes, mode):
    for sh in shapes:
        if mode == "plan": shift(sh, 0, -ZC)
        elif mode == "front": shift(sh, -ZC, 0)
    return shapes


def shift(sh, dx, dy):
    k = sh["kind"]
    if k == "text": sh["x"] = r6(sh["x"] + dx); sh["y"] = r6(sh["y"] + dy)
    elif k == "rect": sh["x"] = r6(sh["x"] + dx); sh["y"] = r6(sh["y"] + dy)
    elif k == "poly": sh["points"] = [[r6(p[0] + dx), r6(p[1] + dy)] for p in sh["points"]]
    elif k == "ellipse": sh["cx"] = r6(sh["cx"] + dx); sh["cy"] = r6(sh["cy"] + dy)
    elif k == "path":
        tok = sh["d"].split(); out = []; i = 0
        while i < len(tok):
            if tok[i] in ("M", "L"): out += [tok[i], str(r6(float(tok[i + 1]) + dx)), str(r6(float(tok[i + 2]) + dy))]; i += 3
            elif tok[i] == "A": out += tok[i:i + 6] + [str(r6(float(tok[i + 6]) + dx)), str(r6(float(tok[i + 7]) + dy))]; i += 8
            else: out.append(tok[i]); i += 1
        sh["d"] = " ".join(out)

def solid(e):
    b = e["bone"]; o = ORIGIN[b]
    s = dict(id=e["id"], kind=None, bone=b, material=e["mat"], role=e["role"], tone=e["tone"])
    if e["t"] == "box" and not e["holes"]:
        s["kind"] = "box"; s["size"] = [r6(e["x1"] - e["x0"]), r6(e["y1"] - e["y0"]), r6(e["z1"] - e["z0"])]
        s["transform"] = {"translation": loc(b, (e["x0"] + e["x1"]) / 2, (e["y0"] + e["y1"]) / 2, (e["z0"] + e["z1"]) / 2)}
    elif e["t"] == "box":
        s["kind"] = "extrude"
        if e["hn"] == "x":
            Q = lambda z0, z1, y0, y1: [[r6(y0 - o[1]), r6(z0 - o[2])], [r6(y1 - o[1]), r6(z0 - o[2])], [r6(y1 - o[1]), r6(z1 - o[2])], [r6(y0 - o[1]), r6(z1 - o[2])]]
            s["profile"] = Q(e["z0"], e["z1"], e["y0"], e["y1"]); s["holes"] = [Q(*h) for h in e["holes"]]; s["plane"] = "yz"; s["from"] = r6(e["x0"] - o[0]); s["to"] = r6(e["x1"] - o[0])
        elif e["hn"] == "z":
            Q = lambda x0, x1, y0, y1: [[r6(x0 - o[0]), r6(y0 - o[1])], [r6(x1 - o[0]), r6(y0 - o[1])], [r6(x1 - o[0]), r6(y1 - o[1])], [r6(x0 - o[0]), r6(y1 - o[1])]]
            s["profile"] = Q(e["x0"], e["x1"], e["y0"], e["y1"]); s["holes"] = [Q(*h) for h in e["holes"]]; s["plane"] = "xy"; s["from"] = r6(e["z0"] - o[2]); s["to"] = r6(e["z1"] - o[2])
        else:
            Q = lambda x0, x1, z0, z1: [[r6(z0 - o[2]), r6(x0 - o[0])], [r6(z1 - o[2]), r6(x0 - o[0])], [r6(z1 - o[2]), r6(x1 - o[0])], [r6(z0 - o[2]), r6(x1 - o[0])]]
            s["profile"] = Q(e["x0"], e["x1"], e["z0"], e["z1"]); s["holes"] = [Q(*h) for h in e["holes"]]; s["plane"] = "zx"; s["from"] = r6(e["y0"] - o[1]); s["to"] = r6(e["y1"] - o[1])
    elif e["t"] == "pzy":
        s["kind"] = "extrude"; s["profile"] = [[r6(y - o[1]), r6(z - o[2])] for (z, y) in e["prof"]]; s["plane"] = "yz"; s["from"] = r6(e["x0"] - o[0]); s["to"] = r6(e["x1"] - o[0])
        if e["holes"]: s["holes"] = [[[r6(y0 - o[1]), r6(z0 - o[2])], [r6(y1 - o[1]), r6(z0 - o[2])], [r6(y1 - o[1]), r6(z1 - o[2])], [r6(y0 - o[1]), r6(z1 - o[2])]] for (z0, z1, y0, y1) in e["holes"]]
    elif e["t"] == "pxy":
        s["kind"] = "extrude"; s["profile"] = [[r6(x - o[0]), r6(y - o[1])] for (x, y) in e["prof"]]; s["plane"] = "xy"; s["from"] = r6(e["z0"] - o[2]); s["to"] = r6(e["z1"] - o[2])
        if e["holes"]: s["holes"] = [[[r6(x0 - o[0]), r6(y0 - o[1])], [r6(x1 - o[0]), r6(y0 - o[1])], [r6(x1 - o[0]), r6(y1 - o[1])], [r6(x0 - o[0]), r6(y1 - o[1])]] for (x0, x1, y0, y1) in e["holes"]]
    elif e["t"] == "plan":
        s["kind"] = "extrude"; s["profile"] = [[r6(z - o[2]), r6(x - o[0])] for (x, z) in e["pts"]]; s["plane"] = "zx"; s["from"] = r6(e["y0"] - o[1]); s["to"] = r6(e["y1"] - o[1])
        if e["voids"]: s["holes"] = [[[r6(z - o[2]), r6(x - o[0])] for (x, z) in v] for v in e["voids"]]
    elif e["t"] == "plate":
        a = math.atan(SLOPE); c = math.cos(a)
        s["kind"] = "extrude"; s["profile"] = [[r6(z / c), r6(x)] for (x, z) in e["pts"]]; s["plane"] = "zx"; s["from"] = r6(-LAY * c); s["to"] = 0.0
        s["transform"] = {"rotation": [r6(-math.sin(a / 2)), 0.0, 0.0, r6(math.cos(a / 2))], "translation": loc(b, 0.0, 0.0, 0.0)}
    elif e["t"] == "arch":
        line = arch_line(e["n"], e["d"])
        s["kind"] = "loft"; s["sections"] = [dict(at=loc(b, x, y, e["z"]), rx=e["r"], ry=e["r"], rotation=q) for (x, y), q in zip(line, untwisted([(x, y, e["z"]) for (x, y) in line]))]; s["capStart"] = True; s["capEnd"] = True
    s.update(e["fl"])
    return s


def volume(e):
    if e["t"] == "box": return (e["x1"] - e["x0"]) * (e["y1"] - e["y0"]) * (e["z1"] - e["z0"]) - sum((h[1] - h[0]) * (h[3] - h[2]) for h in e["holes"]) * {"x": e["x1"] - e["x0"], "y": e["y1"] - e["y0"], "z": e["z1"] - e["z0"], None: 0}[e["hn"]]
    if e["t"] in ("pzy", "pxy"): return (area(e["prof"]) - sum((h[1] - h[0]) * (h[3] - h[2]) for h in e["holes"])) * ((e["x1"] - e["x0"]) if e["t"] == "pzy" else (e["z1"] - e["z0"]))
    if e["t"] == "plan": return (area(e["pts"]) - sum(area(v) for v in e["voids"])) * (e["y1"] - e["y0"])
    if e["t"] == "plate": return area(e["pts"]) * LAY
    if e["t"] == "arch":
        l = arch_line(64, e["d"]); return math.pi * e["r"] ** 2 * sum(math.dist(l[k], l[k + 1]) for k in range(64))
    return 0.0

GLYPH = 0.52
NAME_MM = 2.5
OUTDOOR_MM = 2.2
TEXT_FIGURE_MM = 1.8
TEXT_MM = NAME_MM
NORTH_MM = 8.0
CHAIN_FIRST_MM = 10.0
CHAIN_PITCH_MM = 7.0
TICK_MM = 1.5
DATUM_FFL = STOREYS[1]["ffl"]
SEC_A_X = 3.5
SEC_B_Z = 15.2
SEC_C_Z = 1.75
WIN_X = (-XO - CROP, WING_X + 0.5)
STOREYS[0].update(en="Entrance floor", de="Eingangsgeschoss")


def window_of(s):
    """🖼️ The frame of a floor plan (x0, z0, x1, z1): the storey with about 3 m of its surroundings; the roof plan and the top storey include the veranda."""
    top = s is None or s["id"] == "top-floor"
    return (WIN_X[0], (s["zf"] if s else -3.0) - CROP, WIN_X[1], (VER_Z[1] if top else ZB) + CROP)


def clip_poly(pts, win):
    """✂️ The polygon inside the window (Sutherland-Hodgman)."""
    for ax, lim, keep in ((0, win[0], 1), (0, win[2], -1), (1, win[1], 1), (1, win[3], -1)):
        out = []
        for k, a in enumerate(pts):
            b = pts[(k + 1) % len(pts)]; ia = (a[ax] - lim) * keep >= -1e-9; ib = (b[ax] - lim) * keep >= -1e-9
            if ia: out.append(a)
            if ia != ib:
                t = (lim - a[ax]) / (b[ax] - a[ax]); out.append((a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])))
        pts = out
        if not pts: break
    return pts


def union_path(rects):
    """🧩️ The outline of the union of rectangles (x0, y0, x1, y1) as one path: touching pieces of one material become one region without seams."""
    xs = sorted(set(r6(v) for r in rects for v in (r[0], r[2]))); ys = sorted(set(r6(v) for r in rects for v in (r[1], r[3])))
    full = set()
    for r in rects:
        for i in range(len(xs) - 1):
            if xs[i] < r[0] - 1e-7 or xs[i + 1] > r[2] + 1e-7: continue
            for j in range(len(ys) - 1):
                if ys[j] >= r[1] - 1e-7 and ys[j + 1] <= r[3] + 1e-7: full.add((i, j))
    nxt = {}
    for (i, j) in full:
        for other, a, b in (((i, j - 1), (i, j), (i + 1, j)), ((i + 1, j), (i + 1, j), (i + 1, j + 1)), ((i, j + 1), (i + 1, j + 1), (i, j + 1)), ((i - 1, j), (i, j + 1), (i, j))):
            if other not in full: nxt.setdefault(a, []).append(b)
    d = []
    while nxt:
        start = next(iter(nxt)); loop = [start]; p = start
        while True:
            q = nxt[p].pop()
            if not nxt[p]: del nxt[p]
            if q == start: break
            loop.append(q); p = q
        loop = [p for k, p in enumerate(loop) if not ((loop[k - 1][0] == p[0] == loop[(k + 1) % len(loop)][0]) or (loop[k - 1][1] == p[1] == loop[(k + 1) % len(loop)][1]))]
        d.append("M " + " L ".join(f"{xs[i]} {ys[j]}" for (i, j) in loop) + " Z")
    return dict(kind="path", d=" ".join(d))


def merge_ground(shapes):
    """🌱️ Replaces the rectangles of one terrain material (cut or seen) of a drawing by their union, drawn in the place of the farthest."""
    groups = {}
    for n, sh in enumerate(shapes):
        if sh.get("region") == "terrain" and sh["kind"] == "rect": groups.setdefault((sh["material"], bool(sh.get("cut"))), []).append(n)
    drop = set()
    for (mat, cut), idx in groups.items():
        if len(idx) < 2: continue
        first = shapes[idx[0]]; g = union_path([(shapes[n]["x"], shapes[n]["y"], shapes[n]["x"] + shapes[n]["w"], shapes[n]["y"] + shapes[n]["h"]) for n in idx])
        for k in ("kind", "x", "y", "w", "h"): first.pop(k, None)
        first.update(g); drop |= set(idx[1:])
    return [sh for n, sh in enumerate(shapes) if n not in drop]


def stroke(id, pts, z=9000, role="texture", pen=None, closed=False, bone="site", filled=False, tone=0.0, material=None, hatch=None):
    s = dict(id=id, bone=bone, role=role, z=z, filled=filled, tone=tone)
    if material: s["material"] = material
    if hatch: s["hatch"] = hatch
    if pen: s["penMm"] = pen
    s.update(poly(pts, closed))
    return s


def lines(id, segs, z=9000, role="texture", dash=None):
    """〰️ Several straight lines as one unfilled path; `dash` (dash, gap) breaks each line into dashes."""
    d = []
    for (a, b) in segs:
        L = math.dist(a, b)
        if L < 1e-9: continue
        if not dash: d.append(f"M {r6(a[0])} {r6(a[1])} L {r6(b[0])} {r6(b[1])}"); continue
        n = max(1, round((L + dash[1]) / (dash[0] + dash[1]))); step = (L + dash[1]) / n; on = step - dash[1]
        for k in range(n):
            t0, t1 = k * step / L, min(1.0, (k * step + on) / L)
            d.append(f"M {r6(a[0] + t0 * (b[0] - a[0]))} {r6(a[1] + t0 * (b[1] - a[1]))} L {r6(a[0] + t1 * (b[0] - a[0]))} {r6(a[1] + t1 * (b[1] - a[1]))}")
    return dict(id=id, bone="site", role=role, z=z, filled=False, tone=0.0, kind="path", d=" ".join(d))


def txt(id, x, y, en, de=None, anchor="middle", size=None, weight=None, rot=None):
    """🔤️ A text of a drawing; a figure without a German form swaps the decimal point for a comma."""
    t = dict(id=f"text-{id}", kind="text", x=r6(x), y=r6(y), text=T(en, en.replace(".", ",") if de is None else de), anchor=anchor)
    if size: t["sizeMm"] = size
    if weight: t["weight"] = weight
    if rot: t["rotationDeg"] = rot
    return t


def level_text(y):
    """🎚️ A level relative to the finished floor of the ground floor (±0.00)."""
    v = round(y - DATUM_FFL, 2)
    return "±0.00" if abs(v) < 0.005 else f"{v:+.2f}".replace("-", "−")


def north_arrow(scale, x, z):
    """🧭️ The north arrow, the same on every sheet: a circle of 8 mm, one dart-shaped needle through its centre with one half filled and the letter N outside the circle at the tip; north is up."""
    u = scale / 1000.0; r = NORTH_MM / 2 * u; w = 0.5 * r; tip, notch, barb = (x, z + r), (x, z - 0.55 * r), z - 0.85 * r
    ring = [(x + r * math.cos(2 * math.pi * i / 32), z + r * math.sin(2 * math.pi * i / 32)) for i in range(32)]
    return [stroke("north-arrow-ring", ring, closed=True, pen=0.18), stroke("north-arrow-needle", [tip, (x + w, barb), notch, (x - w, barb)], closed=True, pen=0.13),
            stroke("north-arrow-half", [tip, (x + w, barb), notch], closed=True, filled=True, tone=0.1, pen=0.13, role="detail"), txt("north", x, z + r + 1.0 * u, "N", "N", weight="bold", size=NAME_MM)]


def chain(id, pts, off, horizontal, scale, avoid=()):
    """↔️ A dimension chain: the line at `off` with a 45 degree tick of 1.5 mm at every station and the figure of every bay in metres. A figure that does not fit its bay is left
    out when the bay is a wall or frame thickness (under 0.5 m) and stands raised otherwise; the figures of a vertical chain are turned, clear of the lines in `avoid`."""
    out = []; u = scale / 1000.0; tick = TICK_MM / 2 / math.sqrt(2) * u; w = 5 * GLYPH * TEXT_FIGURE_MM * u; gap = 0.5 * u; pts = sorted(set(r6(p) for p in pts)); high = False
    for i in range(len(pts) - 1):
        a, b = pts[i], pts[i + 1]; fits = b - a >= w + 2 * tick
        if not fits and b - a < 0.5: high = False; continue
        if horizontal:
            high = not fits and not high
            out.append(txt(f"{id}-{i}", (a + b) / 2, off + (3.2 if high else 0.8) * u, f"{b - a:.2f}", size=TEXT_FIGURE_MM))
        elif fits:
            y = (a + b) / 2
            for v in sorted(avoid):
                if y - w / 2 - gap < v < y + w / 2 + gap: y = v + w / 2 + gap if v + w + 2 * gap < b - tick else v - w / 2 - gap
            out.append(txt(f"{id}-{i}", off - 0.8 * u, y, f"{b - a:.2f}", size=TEXT_FIGURE_MM, rot=90))
    if horizontal:
        out.append(stroke(f"{id}-line", [(pts[0], off), (pts[-1], off)]))
        out.append(lines(f"{id}-ticks", [((p - tick, off - tick), (p + tick, off + tick)) for p in pts]))
    else:
        out.append(stroke(f"{id}-line", [(off, pts[0]), (off, pts[-1])]))
        out.append(lines(f"{id}-ticks", [((off - tick, p - tick), (off + tick, p + tick)) for p in pts]))
    return out


def level_mark(id, scale, u0, y, side=1):
    """🔻️ A level mark of a section or elevation: a line from u0 towards `side` with a triangle standing on it and the figure behind the triangle."""
    k = side * scale / 1000.0
    return [txt(id, u0 + 9.0 * k, y + 0.6 * abs(k), level_text(y), anchor="start" if side > 0 else "end", size=TEXT_FIGURE_MM),
            stroke(f"{id}-line", [(u0, y), (u0 + 8.0 * k, y)]), stroke(f"{id}-triangle", [(u0 + 2.0 * k, y + 2.4 * abs(k)), (u0 + 3.4 * k, y), (u0 + 4.8 * k, y + 2.4 * abs(k))], closed=True)]


def plan_level(id, scale, x, z, y):
    """🔻️ The level mark of a plan: a small triangle standing on its tip with the level beside it."""
    u = scale / 1000.0
    return [stroke(f"{id}-triangle", [(x - 1.2 * u, z + 1.8 * u), (x, z), (x + 1.2 * u, z + 1.8 * u)], closed=True), txt(id, x + 2.0 * u, z, level_text(y), anchor="start", size=TEXT_FIGURE_MM)]


def outer_openings(sid):
    """🚪️ The openings of the outer walls of a storey in the form of `partitions`: entrance and garage door, garden door, the glazed valley front and the tiny windows."""
    s = next(q for q in STOREYS if q["id"] == sid); out = []
    if sid == "cellar":
        out.append(("wall-south", "x", -XI, XI, s["zf"], WALL, "concrete", [(ENTRANCE[0], ENTRANCE[1], "door", "start", 1, "outside", "entrance", ENTRANCE[2]), (SIDELIGHT[0], SIDELIGHT[1], "window", None, 0, "outside", "entrance", ENTRANCE[2]), (GARAGE_DOOR[0], GARAGE_DOOR[1], "sliding", None, 0, "outside", "garage", GARAGE_DOOR[2])]))
    else:
        a, b = {"ground-floor": ("child-room", "guest-room"), "upper-floor": ("master-bedroom", "child-room"), "top-floor": ("living", "living")}[sid]; m = 0.0 if a == b else SP
        out.append(("front", "x", -XI, XI, s["zf"] + LOGGIA, GLAZ, "glass", [(-XI, -2.05, "window", None, 0, "loggia", a, CLEAR), (-2.05, -m, "sliding", None, 0, "loggia", a, CLEAR), (m, 2.05, "sliding", None, 0, "loggia", b, CLEAR), (2.05, XI, "window", None, 0, "loggia", b, CLEAR)]))
    if sid == "top-floor":
        out.append(("wall-north", "x", -XI, XI, ZI, WALL, "concrete", [(GARDEN_DOOR[0], GARDEN_DOOR[1], "door", "start", -1, "hall", "veranda", GARDEN_DOOR[2])]))
        out.append(("zone-living", "x", -XI, XI, ZONE, 0.0, None, [(-XI, 0.0, "passage", None, 0, "living", "kitchen", CLEAR), (0.0, XI, "passage", None, 0, "living", "dining", CLEAR)]))
        out.append(("zone-dining", "z", ZONE, HS[0], 0.0, 0.0, None, [(ZONE, HS[0], "passage", None, 0, "kitchen", "dining", CLEAR)]))
    return out


def inside(p, ring):
    x, y = p; c = False
    for k, a in enumerate(ring):
        b = ring[(k + 1) % len(ring)]
        if (a[1] > y) != (b[1] > y) and x < a[0] + (y - a[1]) * (b[0] - a[0]) / (b[1] - a[1]): c = not c
    return c


def layout(s):
    """🗺️ The machine-readable plan of a storey in the plan frame (x, z - ZC), from the same numbers as walls and drawings."""
    sid = s["id"]; P = lambda x, z: [r6(x), r6(z - ZC)]; rs = rooms(sid); ops = []
    for (pid, axis, a0, a1, t0, th, mat, oo) in partitions(sid) + outer_openings(sid):
        for k, (o0, o1, kind, hinge, side, lo, hi, head) in enumerate(oo):
            m = t0 + th / 2; line = [P(o0, m), P(o1, m)] if axis == "x" else [P(m, o0), P(m, o1)]
            o = dict(id=f"{kind}-{pid}-{k + 1}", kind=kind, between=[lo, hi], line=line, headM=head)
            if kind == "door": o["swing"] = dict(hinge=hinge, into=hi if side > 0 else lo)
            ops.append(o)
    for side, sx in (("east", 1), ("west", -1)):
        for k, (z0, z1, y0, y1) in enumerate(tiny_windows(s, side)):
            room = next((q[0] for q in rs if inside((sx * (XI - 0.02), (z0 + z1) / 2), q[4])), None)
            if room: ops.append(dict(id=f"window-{side}-{k + 1}", kind="window", between=[room, "outside"], line=[P(sx * (XI + WALL / 2), z0), P(sx * (XI + WALL / 2), z1)], headM=r6(y1 - s["ffl"]), sillM=r6(y0 - s["ffl"])))
    if sid == "top-floor":
        for x in NORTH_WIN:
            room, id = "wc", "window-north"; ops.append(dict(id=id, kind="window", between=[room, "outside"], line=[P(x, ZI + WALL / 2), P(x + WIN, ZI + WALL / 2)], headM=WIN_SILL + WIN, sillM=WIN_SILL))
    return dict(rooms=[dict(id=id, title=T(en, de), use=use, outline=[P(*p) for p in ring], areaM2=round(area(ring), 1), **(dict(ensuiteOf=ens) if ens else {})) for (id, en, de, use, ring, ens) in rs],
                openings=ops, fixtures=[dict(id=id, kind=kind, room=room, outline=[P(*p) for p in R(x0, x1, z0, z1)]) for (id, kind, room, x0, z0, x1, z1, r, tall) in fixtures(sid)])


def stairs():
    ring = [[r6(x), r6(z - ZC)] for (x, z) in R(STAIR[0], STAIR[1], STAIR[2], STAIR[3])]
    return [dict(id=f"stair-{SHORT[a['id']]}", **{"from": dict(storey=a["id"], room="entrance" if a["id"] == "cellar" else "hall"), "to": dict(storey=b["id"], room="hall")}, outline=ring, widthM=r6(SX[1] - SX[0]),
                 risers=RISERS, riseM=round(RISE, 4), goingM=GOING, well=ring) for a, b in zip(STOREYS, STOREYS[1:])]


def door_symbols(s):
    """🚪️ Every hinged door of a storey as its open leaf and an exact quarter circle from the hinge."""
    out = []
    for (pid, axis, a0, a1, t0, th, mat, oo) in partitions(s["id"]) + outer_openings(s["id"]):
        for k, (o0, o1, kind, hinge, side, lo, hi, head) in enumerate(oo):
            if kind != "door": continue
            h, o = (o0, o1) if hinge == "start" else (o1, o0); w = abs(o1 - o0); t = t0 + th if side > 0 else t0
            P, Q, O = ((h, t), (h, t + side * w), (o, t)) if axis == "x" else ((t, h), (t + side * w, h), (t, o))
            cross = (Q[0] - P[0]) * (O[1] - P[1]) - (Q[1] - P[1]) * (O[0] - P[0]); id = f"door-{pid}-{k + 1}"
            out.append(stroke(f"{id}-leaf", [P, Q], role="detail"))
            out.append(dict(id=f"{id}-swing", bone="site", role="detail", z=9000, filled=False, tone=0.0, kind="path", d=f"M {r6(Q[0])} {r6(Q[1])} A {r6(w)} {r6(w)} 0 0 {1 if cross > 0 else 0} {r6(O[0])} {r6(O[1])}"))
    return out


def swing_boxes(s):
    out = []
    for (pid, axis, a0, a1, t0, th, mat, oo) in partitions(s["id"]) + outer_openings(s["id"]):
        for (o0, o1, kind, hinge, side, lo, hi, head) in oo:
            if kind != "door": continue
            w = o1 - o0; t = t0 + th if side > 0 else t0; c0, c1 = sorted((t, t + side * w))
            out.append((o0, c0, o1, c1) if axis == "x" else (c0, o0, c1, o1))
    return out


def walking_line(id, scale, pts, label=True):
    """🚶️ The walking line of a stair: a dot at the lowest riser, the line, an arrow at the highest riser, always pointing up, and "up" at the dot."""
    u = scale / 1000.0; a = 1.2 * u; (px, pz), (qx, qz) = pts[-2], pts[-1]; l = math.hypot(qx - px, qz - pz); dx, dz = (qx - px) / l, (qz - pz) / l
    out = [stroke(f"{id}-line", pts, role="detail"), stroke(f"{id}-head", [(qx - 2 * a * dx - a * dz, qz - 2 * a * dz + a * dx), (qx, qz), (qx - 2 * a * dx + a * dz, qz - 2 * a * dz - a * dx)], role="detail"),
           dict(id=f"{id}-foot", bone="site", role="detail", z=9000, filled=True, tone=0.0, kind="ellipse", cx=r6(pts[0][0]), cy=r6(pts[0][1]), rx=r6(0.6 * u), ry=r6(0.6 * u))]
    if label:
        (ax, az), (bx, bz) = pts[0], pts[1]; l = math.hypot(bx - ax, bz - az)
        out.append(txt(f"{id}-up", ax - (bx - ax) / l * 2.6 * u, az - (bz - az) / l * 2.6 * u - 0.7 * u, "up", "auf", size=TEXT_FIGURE_MM))
    return out


def stair_symbols(scale, s):
    """🪜️ The dog-leg stair in the plan of a storey: the treads below the cut solid with one diagonal break line, the flight above the cut dashed, the walking line from a dot at
    the lowest riser to an arrow at the highest, the handrails, the lift car with its sliding door; on the top floor the foot of the court stair beside the veranda."""
    i = STOREYS.index(s); up = i < 3; down = i > 0; k = scale / 50.0; out = []; e0, e1, w0, w1 = SX[2], SX[3], SX[0], SX[1]; ec, wc = (e0 + e1) / 2, (w0 + w1) / 2
    riser = lambda n: S0 + n * GOING; zb = (riser(4) + 0.14, riser(6) + 0.14); zl = (Z_LAND + ZI) / 2; below = []; above = []
    for n in range(9):
        if up: (above if n >= 6 else below).append(((e0, riser(n)), (e1, riser(n))))
        if down: below.append(((w0, riser(n)), (w1, riser(n))))
        elif up: above.append(((w0, riser(n)), (w1, riser(n))))
    out.append(lines("stair-treads", below, role="detail"))
    if above: out.append(lines("stair-above", above, role="texture", dash=(0.12 * k, 0.08 * k)))
    if up: out.append(lines("stair-handrails", [((XI - 0.05, S0), (XI - 0.05, zb[1]))], role="texture"))
    c0, c1, c2, c3 = LIFT[0] + 0.1, LIFT[1] - 0.1, LIFT[2] + 0.05, LIFT[3] - 0.32; zd = S0 + PART / 2
    out += [fitting("lift-car", c0, c2, c1, c3), fitting("lift-counterweight", c0 + 0.3, LIFT[3] - 0.24, c1 - 0.3, LIFT[3] - 0.08), lines("lift-door", [((0.46, zd), (1.36, zd))], role="detail")] + slide_arrow("lift-door", scale, 0.6, 1.2, zd - 0.1 * k, True)
    if up: out.append(lines("stair-break", [((e0, zb[0]), (e1, zb[1]))], role="detail"))
    if up and down:
        out += walking_line("stair-walk", scale, [(ec, S0 + 0.05), (ec, riser(4))])
        out += walking_line("stair-arrival", scale, [(wc, riser(8) - 0.05), (wc, S0 + 0.02)], label=False)
    elif up: out += walking_line("stair-walk", scale, [(ec, S0 + 0.05), (ec, riser(4))])
    else: out += walking_line("stair-arrival", scale, [(ec, S0 + 0.3), (ec, zl), (wc, zl), (wc, S0 + 0.02)], label=False)
    if i == 3:
        f = VER_TOP; n = int((s["ffl"] + 1.0 - f) / RS_RISE); zc = RS_Z0 - GOING * n; xm = (RS_X[0] + RS_X[1]) / 2
        out.append(lines("court-stair-treads", [((RS_X[0], RS_Z0 - GOING * j), (RS_X[1], RS_Z0 - GOING * j)) for j in range(n + 1)] + [((x, RS_Z0), (x, zc - 0.1)) for x in RS_X], role="detail"))
        out.append(lines("court-stair-break", [((RS_X[0], zc - 0.2), (RS_X[1], zc + 0.1))], role="detail"))
        out.append(lines("court-stair-above", [((RS_X[0], RS_Z0 - GOING * j), (RS_X[1], RS_Z0 - GOING * j)) for j in range(n + 1, RS_RISERS)] + [((RS_X[1], zc - 0.1), (RS_X[1], RS_GATE[0])), ((RS_X[1], RS_GATE[0]), (RS_X[0], RS_GATE[0]))], dash=(0.12 * k, 0.08 * k)))
        out += walking_line("court-stair-walk", scale, [(xm, RS_Z0 - 0.05), (xm, zc + 0.25)])
    return out


def slide_arrow(id, scale, a0, a1, t, horizontal):
    """↔️ The arrow of a sliding leaf beside its track, from a0 towards a1."""
    u = scale / 1000.0; h = 1.0 * u; d = 1 if a1 > a0 else -1; P = (lambda a, b: (a, b)) if horizontal else (lambda a, b: (b, a))
    return [stroke(f"{id}-slide", [P(a0, t), P(a1, t)]), stroke(f"{id}-slide-head", [P(a1 - d * 2 * h, t - h), P(a1, t), P(a1 - d * 2 * h, t + h)])]


def opening_symbols(scale, s):
    """🪟️ What the plan adds to the cut openings: the tiny windows above the cut plane as dashed panes between their jambs, the arrows of the sliding leaves of the glazed
    fronts and the overhead track of the sectional garage door (dashed)."""
    k = scale / 50.0; out = []; dash = (0.08 * k, 0.05 * k); segs = []; jambs = []
    for side, sx in (("east", 1), ("west", -1)):
        for (z0, z1, y0, y1) in tiny_windows(s, side):
            segs += [((sx * (XI + WALL / 2), z0), (sx * (XI + WALL / 2), z1))]; jambs += [((sx * XI, z), (sx * XO, z)) for z in (z0, z1)]
    if s["id"] == "top-floor":
        for x in NORTH_WIN: segs.append(((x, ZI + WALL / 2), (x + WIN, ZI + WALL / 2))); jambs += [((v, ZI), (v, ZB)) for v in (x, x + WIN)]
    if segs: out += [lines("high-windows", segs, dash=dash, role="detail"), lines("high-window-jambs", jambs, dash=dash)]
    if s["id"] == "cellar":
        g0, g1 = GARAGE_DOOR[0], GARAGE_DOOR[1]; z = s["zf"] + WALL
        out.append(lines("garage-door-track", [((g0, z), (g0, z + 2.4)), ((g1, z), (g1, z + 2.4)), ((g0, z + 2.4), (g1, z + 2.4))], dash=(0.12 * k, 0.08 * k)))
        out.append(lines("garage-door", [((g0, z - WALL / 2), (g1, z - WALL / 2))], role="detail"))
    else:
        z = s["zf"] + LOGGIA + GLAZ + 0.12 * k; m = 0.0 if s["id"] == "top-floor" else SP
        out += slide_arrow("front-west", scale, -m - 0.3, -m - 1.5, z, True) + slide_arrow("front-east", scale, m + 0.3, m + 1.5, z, True)
    return out


def fitting(id, x0, z0, x1, z1, r=0.0, mat=None):
    s = dict(id=id, bone="site", role="texture", z=8000, filled=bool(mat), tone=MAT_TONE.get(mat, 0.0))
    if mat: s["material"] = mat
    s.update(rect(x0, z0, x1, z1))
    if r: s["r"] = min(r, abs(x1 - x0) / 2, abs(z1 - z0) / 2)
    return s


def furniture(s):
    """🛋️ The furniture of a storey as plan symbols at real size, filled in its material: the outline of every fixture of the layout with the few lines that tell what it is;
    a parked car and the bicycles are dashed marks."""
    out = []; rs = {q[0]: q[4] for q in rooms(s["id"])}; el = lambda id, cx, cz, rx, rz, mat=None: dict(id=id, bone="site", role="texture", z=8001, filled=bool(mat), tone=MAT_TONE.get(mat, 0.0), kind="ellipse", cx=r6(cx), cy=r6(cz), rx=r6(rx), ry=r6(rz), **(dict(material=mat) if mat else {}))
    for (id, kind, room, x0, z0, x1, z1, r, tall) in fixtures(s["id"]):
        ring = rs[room]; cx, cz = (x0 + x1) / 2, (z0 + z1) / 2; lx = x1 - x0 >= z1 - z0; mat = FURN_MAT.get(kind, "fitout")
        if kind == "car" or id == "bicycles":
            out.append(lines(f"fit-{id}", [((x0, z0), (x1, z0)), ((x1, z0), (x1, z1)), ((x1, z1), (x0, z1)), ((x0, z1), (x0, z0))], z=8000, dash=(0.15, 0.1))); continue
        out.append(fitting(f"fit-{id}", x0, z0, x1, z1, r, mat))
        on = lambda p: not inside(p, ring)
        wall_ = "w" if on((x0 - 0.05, cz)) else "e" if on((x1 + 0.05, cz)) else "s" if on((cx, z0 - 0.05)) else "n" if on((cx, z1 + 0.05)) else ("w" if lx else "s")
        def band(d):
            return {"w": (x0, z0, x0 + d, z1), "e": (x1 - d, z0, x1, z1), "s": (x0, z0, x1, z0 + d), "n": (x0, z1 - d, x1, z1)}[wall_]
        if kind == "bed":
            head = wall_ if (wall_ in "we") == lx else ("w" if lx else "s"); n = 2 if min(x1 - x0, z1 - z0) > 1.3 else 1
            for j in range(n):
                if head in "we":
                    xa = x0 + 0.1 if head == "w" else x1 - 0.6; wz = (z1 - z0) / n; out.append(fitting(f"fit-{id}-pillow-{j + 1}", xa, z0 + j * wz + 0.1, xa + 0.5, z0 + (j + 1) * wz - 0.1, 0.06))
                else:
                    za = z0 + 0.1 if head == "s" else z1 - 0.6; wx = (x1 - x0) / n; out.append(fitting(f"fit-{id}-pillow-{j + 1}", x0 + j * wx + 0.1, za, x0 + (j + 1) * wx - 0.1, za + 0.5, 0.06))
            fold = (x0 + 0.75 if head == "w" else x1 - 0.75) if head in "we" else (z0 + 0.75 if head == "s" else z1 - 0.75)
            out.append(stroke(f"fit-{id}-fold", [(fold, z0), (fold, z1)] if head in "we" else [(x0, fold), (x1, fold)], z=8001))
        elif kind in ("wardrobe", "shelf"):
            out.append(stroke(f"fit-{id}-mark", [(x0, z0), (x1, z1)], z=8001))
            if kind == "wardrobe": out.append(stroke(f"fit-{id}-mark-2", [(x0, z1), (x1, z0)], z=8001))
        elif kind == "toilet":
            b = band(0.18); c = fitting(f"fit-{id}-cistern", *b); c["z"] = 8001; out.append(c)
            out.append(el(f"fit-{id}-bowl", cx + {"w": 0.08, "e": -0.08}.get(wall_, 0.0), cz + {"s": 0.08, "n": -0.08}.get(wall_, 0.0), (x1 - x0) / 2 - (0.1 if wall_ in "we" else 0.04), (z1 - z0) / 2 - (0.1 if wall_ in "sn" else 0.04)))
        elif kind == "basin":
            n = 2 if max(x1 - x0, z1 - z0) > 1.1 else 1
            for j in range(n):
                out.append(el(f"fit-{id}-bowl-{j + 1}", cx if not lx else x0 + (j + 0.5) * (x1 - x0) / n, cz if lx else z0 + (j + 0.5) * (z1 - z0) / n, 0.2 if lx else 0.14, 0.14 if lx else 0.2, "ceramic"))
        elif kind == "bath":
            c = fitting(f"fit-{id}-inner", x0 + 0.07, z0 + 0.07, x1 - 0.07, z1 - 0.07, 0.25); c["z"] = 8001; out.append(c)
        elif kind == "shower": out.append(lines(f"fit-{id}-fall", [((x0, z0), (x1, z1)), ((x0, z1), (x1, z0))], z=8001))
        elif kind == "washer": out.append(el(f"fit-{id}-drum", cx, cz, 0.2, 0.2))
        elif kind == "tank": out.append(el(f"fit-{id}-shell", cx, cz, (x1 - x0) / 2 - 0.05, (z1 - z0) / 2 - 0.05))
        elif kind in ("sofa", "armchair"):
            b = band(0.2); c = fitting(f"fit-{id}-back", *b, 0.05); c["z"] = 8001; out.append(c)
        elif kind == "kitchen-run":
            c = fitting(f"fit-{id}-sink", x0 + 0.1, z0 + 0.9, x1 - 0.1, z0 + 1.7, 0.05); c["z"] = 8001; out.append(c)
        elif kind == "island":
            for j in range(4): out.append(el(f"fit-{id}-hob-{j + 1}", cx - 0.2 + 0.4 * (j % 2), cz - 0.2 + 0.4 * (j // 2), 0.11, 0.11))
    return out


def obstacle_boxes(shapes):
    """🚧️ The boxes of annotation shapes a text must stay clear of."""
    out = []
    for g in shapes:
        if g["kind"] == "path" and g["id"] != "garage-door-track":
            v = [float(t) for t in g["d"].split() if t not in ("M", "L", "A", "Z")]
            if " A " in g["d"]: continue
            xs = v[0::2]; ys = v[1::2]; out.append((min(xs), min(ys), max(xs), max(ys)))
        elif g["id"] == "garage-door-track":
            v = [float(t) for t in g["d"].split() if t not in ("M", "L")]
            out += [(min(v[i], v[i + 2]), min(v[i + 1], v[i + 3]), max(v[i], v[i + 2]), max(v[i + 1], v[i + 3])) for i in range(0, len(v), 4)]
        elif g["kind"] != "text":
            x0, z0, x1, z1 = bbox_of(g)
            out += [(x0, z0, x1, z0), (x0, z1, x1, z1), (x0, z0, x0, z1), (x1, z0, x1, z1)] if g["id"] == "lift-car" else [(x0, z0, x1, z1)]
    return out


def label_rect(ring):
    """📦️ The largest rectangle with sides on the coordinates of the outline that lies inside a room."""
    xs = sorted(set(p[0] for p in ring)); zs = sorted(set(p[1] for p in ring)); best = None
    for a in range(len(xs)):
        for b in range(a + 1, len(xs)):
            for c in range(len(zs)):
                for d in range(c + 1, len(zs)):
                    if all(inside(((xs[i] + xs[i + 1]) / 2, (zs[j] + zs[j + 1]) / 2), ring) for i in range(a, b) for j in range(c, d)):
                        q = (xs[b] - xs[a]) * (zs[d] - zs[c])
                        if best is None or q > best[0]: best = (q, xs[a], xs[b], zs[c], zs[d])
    return best[1:]


LABEL_HITS = []
LETTERED_AT = {(100, "top-floor", "storage"): ((0.66, 16.89), (0.945, 16.61))}   # name and area apart: above the door swing and beside it


def room_labels(scale, s, obstacles):
    """🏷️ The room names with their areas in a floor plan as two texts each, placed in the free spot of the room nearest to its centre, clear of walls, fittings, door swings
    and section lines; at 1:200 every room carries its number and a legend beside the plan gives the names."""
    out = []; u = scale / 1000.0; n = STOREYS.index(s); g = 0.07; win = window_of(s)
    obstacles = obstacles + [(-XO, SEC_B_Z - 0.02, XO, SEC_B_Z + 0.02), (-XO, SEC_C_Z - 0.02, XO, SEC_C_Z + 0.02), (SEC_A_X - 0.02, -99, SEC_A_X + 0.02, 99)]
    for k, (id, en, de, use, ring, ens) in enumerate(rooms(s["id"])):
        x0, x1, z0, z1 = label_rect(ring); ar = f"{round(area(ring), 1):.1f} m²"; number = f"{n - 1 if n else 'U'}.{k + 1:02d}"
        size = OUTDOOR_MM if use in ("terrace", "loggia") else NAME_MM; line = size * u
        if scale == 200:
            out.append(txt(f"legend-{k + 1}", win[2] + 0.9, min(SEC_B_Z - 1.0, win[3] - 9.4) - 3.2 * u * k, f"{number} {en}", f"{number} {de}", anchor="start", size=TEXT_FIGURE_MM))
            en = de = number
        if (scale, s["id"], id) in LETTERED_AT:
            name_at, area_at = LETTERED_AT[(scale, s["id"], id)]
            out.append(txt(f"room-{k + 1}-name", *name_at, en, de, size=TEXT_FIGURE_MM)); out.append(txt(f"room-{k + 1}-area", *area_at, ar, size=TEXT_FIGURE_MM))
            continue
        for size, turned in ((size, False), (TEXT_FIGURE_MM, False), (size, True), (TEXT_FIGURE_MM, True)):
            line = size * u
            w = max(len(en), len(de), len(ar) * TEXT_FIGURE_MM / size) * GLYPH * line; h = line + 1.6 * TEXT_FIGURE_MM * u; m = 0.04 + 0.2 * line
            sx, sz = (h, w) if turned else (w, h)
            best = None
            nx = max(1, int(((x1 - x0) - 2 * m - sx) / 0.05) + 1); nz = max(1, int(((z1 - z0) - 2 * m - sz) / 0.05) + 1)
            for i in range(nx):
                for j in range(nz):
                    bx = x0 + m + i * 0.05 if nx > 1 else (x0 + x1 - sx) / 2; bz = z0 + m + j * 0.05 if nz > 1 else (z0 + z1 - sz) / 2
                    hit = sum(max(0.0, min(bx + sx, o[2] + g) - max(bx, o[0] - g)) * max(0.0, min(bz + sz, o[3] + g) - max(bz, o[1] - g)) for o in obstacles)
                    d = (bx + sx / 2 - (x0 + x1) / 2) ** 2 + (bz + sz / 2 - (z0 + z1) / 2) ** 2
                    if best is None or (hit, d) < best[0]: best = ((hit, d), bx, bz)
            (hit, _), bx, bz = best
            if hit == 0 and sx <= x1 - x0 - 2 * m and sz <= z1 - z0 - 2 * m: break
        LABEL_HITS.append((scale, s["id"], id, round(hit, 3), round(min(x1 - x0 - sx, z1 - z0 - sz), 2)))
        if turned:
            name_at, area_at, rot = (bx + 0.76 * line, bz + sz / 2), (bx + sx - 0.2 * TEXT_FIGURE_MM * u, bz + sz / 2), 90
        else:
            name_at, area_at, rot = (bx + sx / 2, bz + 1.5 * TEXT_FIGURE_MM * u), (bx + sx / 2, bz + 0.15 * TEXT_FIGURE_MM * u), None
        out.append(txt(f"room-{k + 1}-name", *name_at, en, de, size=size, rot=rot)); out.append(txt(f"room-{k + 1}-area", *area_at, ar, size=TEXT_FIGURE_MM, rot=rot))
    return out


def deck_lines(scale, holes):
    """🪵️ The board joints of the veranda in a plan as fine lines that stop at furniture, stair and label."""
    step = 0.3 * scale / 50.0; g = 0.08 * scale / 50.0; segs = []
    for k in range(1, int((VER_Z[1] - VER_Z[0]) / step - 1e-9) + 1):
        z = VER_Z[0] + k * step
        segs += [((a, z), (b, z)) for a, b in subtract((VER_X[0], VER_X[1]), [(h[0] - g, h[2] + g) for h in holes if h[1] - g < z < h[3] + g])]
    return lines("veranda-boards", segs)


def lawn_spans(z):
    """🌿️ The x intervals of the open slope at z: without forecourt, house, veranda, garden stair and its landing."""
    if z <= 0: return []
    if z < WING_Z[0]: return [(X_PLOT[0], -XO), (XO, PATH_X[0]), (PATH_X[1], X_PLOT[1])]
    if z < VER_Z[1]: return [(X_PLOT[0], -XO), (WING_X, X_PLOT[1])]
    return [(X_PLOT[0], X_PLOT[1])]


def contours(c, win=None):
    """〽️ The contour lines of the slope every metre of level below the height c, inside the window."""
    segs = []
    for n in range(-3, 8):
        y = DATUM_FFL + n; z = y / SLOPE
        if c is not None and y >= c: continue
        for (a, b) in lawn_spans(z):
            if win: a, b = max(a, win[0]), min(b, win[2])
            if b - a > 1e-6 and (win is None or win[1] <= z <= win[3]): segs.append(((a, z), (b, z)))
    return [lines("contours", segs)] if segs else []


def frame_masks(scale, win):
    """⬜️ Four paper masks over the edge of the cropped ground, so that the surroundings of a plan end without a frame line."""
    w = 0.3 * scale / 50.0; x0, z0, x1, z1 = win
    bands = dict(west=(x0 - w, z0 - w, x0 + w / 3, z1 + w), east=(x1 - w / 3, z0 - w, x1 + w, z1 + w), south=(x0 - w, z0 - w, x1 + w, z0 + w / 3), north=(x0 - w, z1 - w / 3, x1 + w, z1 + w))
    return [dict(id=f"ground-edge-mask-{nm}", bone="site", role="detail", z=8980, filled=True, tone=1.0, mask=True, **rect(*b)) for nm, b in bands.items()]


def plan_annotations(scale, s, site=False):
    """📐️ What a plan carries besides its walls: the north arrow at its upper right corner, the caption with the level, a level mark, and outside the frame the dimension chains on
    two sides, 10 mm from the drawing and 7 mm apart: openings nearest, then partitions, the overall size outside."""
    k = scale / 50.0; u = scale / 1000.0; out = []; win = window_of(s); zf = s["zf"] if s else -3.0
    if site:
        out += north_arrow(scale, X_PLOT[1] - NORTH_MM * u, Z_PLOT[1] + NORTH_MM * u) + contours(None)
        out.append(stroke("plot-boundary", [(X_PLOT[0] + 0.5, Z_STREET), (X_PLOT[1] - 0.5, Z_STREET), (X_PLOT[1] - 0.5, Z_PLOT[1] - 0.5), (X_PLOT[0] + 0.5, Z_PLOT[1] - 0.5)], closed=True, role="detail"))
        out.append(stroke("street-axis", [(X_PLOT[0], -8.0), (X_PLOT[1], -8.0)]))
        out += [txt("street", -7.0, -8.6, "Street", "Strasse", size=OUTDOOR_MM), txt("garden", -7.8, 12.0, "Garden", "Garten", size=OUTDOOR_MM),
                txt("level-street", 7.0, -8.6, level_text(0.0), size=TEXT_FIGURE_MM), txt("level-garden", -7.8, 23.0, level_text(terrain_y(23.5)), size=TEXT_FIGURE_MM)]
        out += chain("dim-plot-x", [X_PLOT[0], -XO, XO, X_PLOT[1]], Z_PLOT[0] - CHAIN_FIRST_MM * u, True, scale) + chain("dim-plot-z", [Z_PLOT[0], Z_STREET, -3.0, ZB, VER_Z[1], Z_PLOT[1]], X_PLOT[0] - CHAIN_FIRST_MM * u, False, scale)
        return out + [txt("name", 0.0, Z_PLOT[0] - 14.0 * u, "Hillside House with Badminton Roof", "Hanghaus mit Badmintondach", weight="bold", size=OUTDOOR_MM)]
    out += north_arrow(scale, win[2] - NORTH_MM * u, win[3] + NORTH_MM * u)
    if scale == 500:
        return out + [txt("level", 0.0, win[1] - 6.0 * u, f"{s['en']} {level_text(s['ffl'])}", f"{s['de']} {level_text(s['ffl']).replace('.', ',')}", weight="bold", size=OUTDOOR_MM)]
    zc = [win[1] - (CHAIN_FIRST_MM + CHAIN_PITCH_MM * j) * u for j in range(3)]; xc = [win[0] - (CHAIN_FIRST_MM + CHAIN_PITCH_MM * j) * u for j in range(3)]; cuts = (SEC_B_Z, SEC_C_Z)
    if s:
        out.append(txt("level", 0.0, zc[2] - 7.0 * u, f"{s['en']} FFL {level_text(s['ffl'])}", f"{s['de']} OKFF {level_text(s['ffl']).replace('.', ',')}", weight="bold", size=OUTDOOR_MM))
        out += plan_level("level-mark", scale, 0.25, S0 - 1.15, s["ffl"])
        xo = [-XO, -XI, XI, XO] + [v for (pid, axis, a0, a1, t0, th, mat, oo) in outer_openings(s["id"])[:1] for o in oo for v in o[:2]]
        xp = [-XO, -XI, XI, XO] + [v for (pid, axis, a0, a1, t0, th, mat, oo) in partitions(s["id"]) if axis == "z" and a1 - a0 > 2.0 for v in (t0, t0 + th)]
        zp = [zf, gi(s), ZI, ZB] + ([zf + LOGGIA] if s["id"] != "cellar" else []) + [v for (pid, axis, a0, a1, t0, th, mat, oo) in partitions(s["id"]) if axis == "x" and abs(a0 + XI) < 1e-9 for v in (t0, t0 + th)]
        zo = [zf, ZB] + [v for w in tiny_windows(s, "west") for v in w[:2]]
        out += chain("dim-openings-x", xo, zc[0], True, scale)
        if scale != 200: out += chain("dim-partitions-x", xp, zc[1], True, scale)
        out += chain("dim-outer-x", [-XO, XO], zc[2 if scale != 200 else 1], True, scale)
        n = 0
        if len(zo) > 2 and scale != 200: out += chain("dim-windows-z", zo, xc[0], False, scale, cuts); n = 1
        out += chain("dim-rooms-z", zp, xc[n], False, scale, cuts) + chain("dim-outer-z", [zf, ZB], xc[n + 1], False, scale, cuts)
    else:
        xi = XO - PARAPET_T; zi = ZB - PARAPET_T; over = (-SP, S0, SX[0], LIFT[3] + PART); hp = (HEAT_PUMP[0], HEAT_PUMP[2], HEAT_PUMP[1], HEAT_PUMP[3])
        out += [txt("level", 0.0, zc[1] - 7.0 * u, f"Roof {level_text(ROOF_TOP)}", f"Dach {level_text(ROOF_TOP).replace('.', ',')}", weight="bold", size=OUTDOOR_MM),
                txt("court", 0.0, COURT_C + 2.6, "Badminton court", "Badmintonfeld", size=OUTDOOR_MM), txt("court-size", 0.0, COURT_C + 2.6 - 3.0 * u, "13.40 x 6.10 m", "13,40 x 6,10 m", size=TEXT_FIGURE_MM),
                txt("terrace", -2.2, COURT_Z[1] + 1.5, "Roof terrace", "Dachterrasse", size=OUTDOOR_MM),
                lines("net-outline", [((-xi, COURT_Z[0]), (xi, COURT_Z[0])), ((-xi, COURT_Z[1]), (NET_DOOR[0], COURT_Z[1])), ((NET_DOOR[1], COURT_Z[1]), (xi, COURT_Z[1]))], dash=(0.15 * k, 0.1 * k))]
        clear = lambda p, q: not any(b[0] < (p[0] + q[0]) / 2 < b[2] and b[1] < (p[1] + q[1]) / 2 < b[3] for b in (over, hp, (-3.6, COURT_Z[1] + 1.2, -0.8, COURT_Z[1] + 2.2)))
        zj = [COURT_Z[1] + 0.6 * j for j in range(1, int((zi - COURT_Z[1]) / 0.6) + 1)]; xj = [-xi + 0.6 * j for j in range(1, int(2 * xi / 0.6))]
        xs = sorted({-xi, xi, over[0], over[2], hp[0], hp[2], -3.6, -0.8}); zs = sorted({COURT_Z[1], zi, over[1], over[3], hp[1], hp[3], COURT_Z[1] + 1.2, COURT_Z[1] + 2.2})
        segs = [(p, q) for z in zj for xa, xb in zip(xs, xs[1:]) for (p, q) in [((xa, z), (xb, z))] if clear(p, q)] + [(p, q) for x in xj for za, zb in zip(zs, zs[1:]) for (p, q) in [((x, za), (x, zb))] if clear(p, q)]
        xm = (RS_X[0] + RS_X[1]) / 2
        out += [lines("roof-paver-joints", segs), lines("court-stair-treads", [((RS_X[0], RS_Z0 - GOING * j), (RS_X[1], RS_Z0 - GOING * j)) for j in range(RS_RISERS)], role="detail")] + walking_line("court-stair-walk", scale, [(xm, RS_Z0 - 0.05), (xm, RS_Z1 - 0.4)])
        out += chain("dim-court-x", [-XO, -COURT_W / 2, COURT_W / 2, XO], zc[0], True, scale) + chain("dim-outer-x", [-XO, XO], zc[1], True, scale)
        out += chain("dim-court-z", [-3.0, COURT_C - COURT_L / 2, COURT_C + COURT_L / 2, COURT_Z[1], ZB, VER_Z[1]], xc[0], False, scale, cuts) + chain("dim-outer-z", [-3.0, ZB], xc[1], False, scale, cuts)
    return out


def ground_profile(mode, facing):
    """⛰️ The ground line of an elevation (u, y): the street level in the valley front, the slope in the side views, the lawn above the veranda in the hill-side view."""
    if mode == "elev": return [(X_PLOT[0], 0.0), (X_PLOT[1], 0.0)] if facing == "forward" else [(X_PLOT[0], SLOPE * NORTH_CUT), (X_PLOT[1], SLOPE * NORTH_CUT)]
    return [(Z_PLOT[0], 0.0), (0.0, 0.0), (Z_PLOT[1], SLOPE * Z_PLOT[1])]


NORTH_CUT = VER_Z[1] + 0.4


def ground_notes(scale, mode, facing):
    """🌱️ The ground of an elevation: a paper mask over everything below the terrain, a strip of soil of 0.4 m with its hatch under a thin edge of lawn, one heavy ground line
    on top; behind the valley front the hill as a pale face, in the side views what lies in the ground (entrance floor, forecourt) dashed."""
    line = ground_profile(mode, facing); k = scale / 50.0; out = []; down = lambda d: [(a, b - d) for (a, b) in reversed(line)]
    out.append(dict(id="ground-mask", bone="site", role="detail", z=8900, filled=True, tone=1.0, mask=True, **poly(line + [(line[-1][0], Y_DATUM - 2.0), (line[0][0], Y_DATUM - 2.0)])))
    if mode == "elev" and facing == "forward":
        top = SLOPE * Z_PLOT[1]
        for nm, xa, xb in (("west", X_PLOT[0], -XO), ("east", XO, X_PLOT[1])):
            out.append(stroke(f"hill-{nm}", [(xa, 0.0), (xb, 0.0), (xb, top), (xa, top)], z=-10, role="texture", closed=True, filled=True, tone=0.62, material="lawn"))
        r = path_risers(); pts = [(PATH_X[0], 0.0), (PATH_X[1], 0.0), (PATH_X[1], VER_TOP), (PATH_X[0], VER_TOP)]
        out.append(stroke("garden-stair", pts, z=-9, role="texture", closed=True, filled=True, tone=0.78, material="paving"))
        if scale <= 100: out.append(lines("garden-stair-risers", [((PATH_X[0], y), (PATH_X[1], y)) for (z, y) in r[::(1 if scale == 50 else 3)]], z=-8))
        out.append(stroke("landing", [(XO, SLOPE * WING_Z[0]), (WING_X, SLOPE * WING_Z[0]), (WING_X, VER_TOP), (XO, VER_TOP)], z=-9, role="texture", closed=True, filled=True, tone=0.78, material="paving"))
    elif mode == "front":
            lev = skin_levels(scale); seg = [((9.0, Y_BASE), (ZB, Y_BASE)), ((ZB, Y_BASE), (ZB, SLOPE * ZB)), ((9.0, Y_BASE), (9.0, lev[1][0])), ((lev[1][0] / SLOPE, lev[1][0]), (ZB, lev[1][0])), ((lev[2][0] / SLOPE, lev[2][0]), (ZB, lev[2][0])), ((0.0, 0.0), (9.0, 0.0))]
            out.append(lines("in-the-ground", seg, z=8950, dash=(0.25 * k, 0.15 * k)))
            if facing == "forward":
                pts = [(0.0, 0.0)]; y = 0.0
                for (z, yn) in path_risers()[::(1 if scale <= 100 else 3)]: pts += [(z, y), (z, yn)]; y = yn
                out.append(stroke("garden-stair", pts + [(WING_Z[0], VER_TOP), (WING_Z[1], VER_TOP), (WING_Z[1], SLOPE * WING_Z[1])], z=8955, role="texture", closed=True, filled=True, tone=0.78, material="paving"))
    if scale <= 100:
        out.append(stroke("ground-strip", line + down(0.4), z=8960, role="ground", pen=0.1, closed=True, filled=True, tone=0.7, material="soil", hatch="soil"))
        out.append(stroke("ground-lawn", line + down(0.08), z=8961, role="ground", pen=0.1, closed=True, filled=True, tone=0.7, material="lawn"))
    out.append(stroke("ground-line", line, z=8962, role="ground"))
    return out


def section_annotations(scale, mode, top=PARAPET_TOP + ARCH_RISE + 1.2):
    """📏️ The lettering of a section: the levels of the floors and the roof on one side, the chain of the storey heights on the other and, above the figure at `top`, the chain
    of the cantilevers or of the width."""
    k = scale / 50.0; u = scale / 1000.0; out = []; hs = [0.0] + [s["ffl"] for s in STOREYS] + [ROOF_TOP, PARAPET_TOP]; avoid = [q["ffl"] + 1.0 for q in STOREYS]
    for id, y in [(SHORT[s["id"]], s["ffl"]) for s in STOREYS] + [("roof", ROOF_TOP)]:
        out += level_mark(f"level-{id}", scale, *((Z_PLOT[0] - 0.4 - 26 * u, y, -1) if mode == "front" else (X_PLOT[1] + 0.4 + 26 * u, y, 1)))
    if mode == "front":
        out.append(lines("terrain-natural", [((0.0, 0.0), (ZB, SLOPE * ZB))], dash=(0.5 * k, 0.25 * k)))
        out += chain("dim-height", hs, Z_PLOT[1] + CHAIN_FIRST_MM * u, False, scale, avoid)
        out += chain("dim-cantilevers", [-3.0, 3.0, 6.0, 9.0, ZB, VER_Z[1]], top, True, scale)
    else:
        out += chain("dim-height", hs, X_PLOT[0] - CHAIN_FIRST_MM * u, False, scale, avoid)
        out += chain("dim-width", [-XO, -XI, XI, XO], top, True, scale)
    return out


def elevation_annotations(scale, mode, facing="forward"):
    """🔡️ The lettering of an elevation: its ground, the level of every storey and of the roof on one side, on the other the heights from the street to the parapet and to the crown of the arches."""
    u = scale / 1000.0; out = ground_notes(scale, mode, facing); lo, hi = (Z_PLOT if mode == "front" else X_PLOT); crown = round(PARAPET_TOP + ARCH_RISE + ARCH_R, 2)
    for id, y in [(SHORT[s["id"]], s["ffl"]) for s in STOREYS] + [("roof", ROOF_TOP)]:
        if mode == "elev" and facing == "reverse" and y < SLOPE * NORTH_CUT: continue
        out += level_mark(f"level-{id}", scale, lo - 0.4, y, -1)
    if scale != 500: out += chain("dim-height", [0.0, PARAPET_TOP, crown], hi + CHAIN_FIRST_MM * u, False, scale)
    out += chain("dim-height-total", [0.0, crown], hi + (CHAIN_FIRST_MM + (CHAIN_PITCH_MM if scale != 500 else 0)) * u, False, scale)
    return out


def net_strokes(scale, mode, gable="south", half=1):
    """🕸️ The ball net of a drawing as fine lines: in a view along the court the strands of one gable, in a side view the strands along the court and the hoops between the pipes."""
    if scale == 500: return []
    N = net_lines(scale); segs = []
    if mode == "elev":
        segs += [((x, y0), (x, y1)) for (x, y0, y1) in N[gable]["up"]] + [((x0, y), (x1, y)) for (y, x0, x1) in N[gable]["level"]]
    else:
        segs += [((COURT_Z[0], y), (COURT_Z[1], y)) for (x, y) in N["long"] if x * half >= -1e-9]
        segs += [((z, PARAPET_TOP), (z, PARAPET_TOP + ARCH_RISE)) for z in N["hoops"]]
    return [lines(f"court-net-{mode}", segs, z=8500)] if segs else []


def path_lines(scale, c=None, win=None):
    """🪜 The garden stair in a plan as strokes (its faces merge with the paving): the risers visible below the cut height c, inside the window."""
    step = {50: 1, 100: 1, 200: 3, 500: 5}[scale]; x1 = min(PATH_X[1], win[2]) if win else PATH_X[1]
    segs = [((PATH_X[0], z), (x1, z)) for k, (z, y) in enumerate(path_risers()) if k % step == 0 and (c is None or y < c) and (win is None or win[1] <= z <= win[3])]
    return [lines("garden-stair-risers", segs)] if segs else []


def court_lines_2d(scale):
    hl, hw = COURT_L / 2, COURT_W / 2; c = COURT_C; segs = []
    out = [stroke("court-outline", [(-hw, c - hl), (hw, c - hl), (hw, c + hl), (-hw, c + hl)], closed=True, z=7000)]
    segs += [((-hw + 0.46, c - hl), (-hw + 0.46, c + hl)), ((hw - 0.46, c - hl), (hw - 0.46, c + hl)), ((-3.05, c), (3.05, c))]
    for sg in (-1, 1):
        segs += [((-hw, c + sg * (hl - 0.76)), (hw, c + sg * (hl - 0.76))), ((-hw, c + sg * 1.98), (hw, c + sg * 1.98)), ((0, c + sg * 1.98), (0, c + sg * hl))]
    return out + [lines("court-lines", segs, z=7000)]


PENS = {50: dict(body=0.5, detail=0.25, texture=0.13, glazing=0.18, ground=0.5), 100: dict(body=0.35, detail=0.18, texture=0.1, glazing=0.13, ground=0.35),
        200: dict(body=0.25, detail=0.13, texture=0.1, glazing=0.1, ground=0.25), 500: dict(body=0.18, detail=0.1, texture=0.1, glazing=0.1, ground=0.18)}
RANGE = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}


def hatches(scale):
    return [dict(id="concrete", title=T("Reinforced concrete", "Stahlbeton"), pattern="lines", angleDeg=45, spacingMm=1.2, penMm=0.1),
            dict(id="insulation", title=T("Insulation", "Dämmung"), pattern="cross", angleDeg=45, spacingMm=0.8, penMm=0.1),
            dict(id="soil", title=T("Ground", "Erdreich"), pattern="stipple", angleDeg=0, spacingMm=1.4, penMm=0.1),
            dict(id="timber", title=T("Timber", "Holz"), pattern="lines", angleDeg=0, spacingMm=0.6, penMm=0.1)]


def drawings(E, scale):
    D = []
    poche = 0.0 if scale >= 200 else None
    def dr(id, kind, en, de, vp, facing, geom, section=None, storey=None, extra=None):
        assert len(en) <= 28 and len(de) <= 28, (en, de)
        d = dict(id=id, kind=kind, title=T(en, de), viewpoint=vp, facing=facing)
        if section: d["section"] = section
        if storey: d["storey"] = storey
        d["geometry"] = geom + zshift(extra or [], {"plan": "plan", "front": "front", "elevation": "elev"}[vp])
        D.append(d)
    furn = lambda e: e.get("furn"); rail = lambda e: e["id"].startswith(("garden-stair-handrail", "garden-stair-post"))
    for s in STOREYS:
        h = s["ffl"] + 1.0; win = window_of(s); symbolic = lambda e: e.get("leaf") or e.get("stair") or e.get("furn") or (s["id"] == "top-floor" and e["rg"] == "court-stair")
        g = draw(E, "plan", c=h, poche=poche, skip=symbolic, crop=win)
        x = plan_annotations(scale, s) + contours(h, win) + path_lines(scale, h, win) + frame_masks(scale, win)
        if scale != 500:
            fit = door_symbols(s) + stair_symbols(scale, s) + (furniture(s) if scale != 200 else [])
            openings = opening_symbols(scale, s)
            x += openings + fit + room_labels(scale, s, obstacle_boxes(fit + [g for g in openings if g["id"] == "garage-door-track"]) + swing_boxes(s) + [(SX[0], S0 - 1.0, SX[3], ZI)])
            if s["id"] == "top-floor":
                tw = 1.2 * scale / 50.0; th = 0.15 * scale / 50.0
                x.append(deck_lines(scale, [b for b in obstacle_boxes(fit) if b and b[1] > ZB - 0.01 and b[2] < XO + 0.01] + [(t["x"] - tw, t["y"] - th, t["x"] + tw, t["y"] + 2.5 * th) for t in x if t["id"].startswith("text-room-") and t["y"] > ZB]))
        dr(f"{s['id']}-plan", "floor-plan", f"{s['en']} plan", f"Grundriss {s['de']}", "plan", "forward", g, dict(plane=r6(h), label=T(s["en"], s["de"]), retained="far"), s["id"], extra=x)
    if scale != 500:
        win = window_of(None)
        dr("roof-plan", "roof-plan", "Roof plan", "Dachaufsicht", "plan", "forward", draw(E, "plan", crop=win), extra=court_lines_2d(scale) + plan_annotations(scale, None) + contours(None, win) + path_lines(scale, None, win) + frame_masks(scale, win) + [deck_lines(scale, [])])
        dr("section-a", "section", "Section A-A", "Schnitt A-A", "front", "forward",
           draw(E, "front", c=SEC_A_X, poche=poche, ground=False), dict(plane=SEC_A_X, label=T("A-A", "A-A"), retained="far"), extra=section_annotations(scale, "front") + net_strokes(scale, "front", half=-1))
        dr("section-b", "section", "Section B-B", "Schnitt B-B", "elevation", "forward",
           draw(E, "elev", c=SEC_B_Z, poche=poche, ground=False, skip=rail), dict(plane=r6(SEC_B_Z - ZC), label=T("B-B", "B-B"), retained="far"), extra=section_annotations(scale, "elev", PARAPET_TOP + 2.6))
        dr("section-c", "section", "Section C-C", "Schnitt C-C", "elevation", "forward",
           draw(E, "elev", c=SEC_C_Z, poche=poche, ground=False, skip=rail), dict(plane=r6(SEC_C_Z - ZC), label=T("C-C", "C-C"), retained="far"), extra=section_annotations(scale, "elev") + net_strokes(scale, "elev", "north"))
    else:
        dr("site-plan", "site-plan", "Site plan", "Lageplan", "plan", "forward", draw(E, "plan"), extra=plan_annotations(scale, None, site=True) + path_lines(scale))
        dr("section-a", "section", "Section A-A", "Schnitt A-A", "front", "forward",
           draw(E, "front", c=SEC_A_X, poche=poche, ground=False), dict(plane=SEC_A_X, label=T("A-A", "A-A"), retained="far"), extra=[g for q in STOREYS + [dict(id="roof", ffl=ROOF_TOP)] for g in level_mark(f"level-{SHORT.get(q['id'], 'roof')}", scale, Z_PLOT[0] - 0.4, q["ffl"], -1)])
    dr("south-elevation", "elevation", "South elevation (valley)", "Ansicht Süd (Tal)", "elevation", "forward", draw(E, "elev", ground=False, skip=furn), extra=elevation_annotations(scale, "elev") + net_strokes(scale, "elev", "south"))
    dr("north-elevation", "elevation", "North elevation (hill)", "Ansicht Nord (Hang)", "elevation", "reverse", draw(E, "elev", facing="reverse", ground=False, skip=furn), extra=elevation_annotations(scale, "elev", "reverse") + net_strokes(scale, "elev", "north"))
    dr("east-elevation", "elevation", "East elevation", "Ansicht Ost", "front", "forward", draw(E, "front", ground=False, skip=furn), extra=elevation_annotations(scale, "front") + net_strokes(scale, "front", half=1))
    dr("west-elevation", "elevation", "West elevation", "Ansicht West", "front", "reverse", draw(E, "front", facing="reverse", ground=False, skip=furn), extra=elevation_annotations(scale, "front", "reverse") + net_strokes(scale, "front", half=-1))
    return D


def decisions(scale):
    d = {50: ("every wall layer, window frame, door leaf, board, tread and net strand", "jede Wandschicht, jeder Fensterrahmen, jedes Türblatt, Brett, jede Stufe und jeder Netzstrang"), 100: ("structural wall and insulation, panes, door leaves, typified joists, a wider net mesh", "Tragwand und Dämmung, Scheiben, Türblätter, typisierte Balken, weitere Netzmaschen"),
         200: ("solid walls and slabs, panes, the deck as one plate, the net as its strands along the court", "massive Wände und Decken, Scheiben, das Deck als eine Platte, das Netz als Längsstränge"), 500: ("storey masses with recessed glazing, the arches as strokes", "Geschossmassen mit zurückgesetzter Verglasung, die Bögen als Striche")}[scale]
    return dict(
        silhouette=T(f"Four boxes stepping out of a 40 % slope, each 3 m (the top one 6 m) further over the valley, under seven emerald arches; at 1:{scale}: {d[0]}. The side elevation is the valley front seen from the south, the front elevation the east side, the plan the roof.",
                     f"Vier Boxen treten aus einem 40-%-Hang, jede 3 m (die oberste 6 m) weiter über das Tal, unter sieben smaragdgrünen Bögen; in 1:{scale}: {d[1]}. Die Seitenansicht ist die Talfront von Süden, die Vorderansicht die Ostseite, der Grundriss die Dachaufsicht."),
        retained=T("Storey boxes, cantilevers, loggias with glass railings, tiny windows of the bridge walls, stair and lift core, court arches with the ball net, veranda, roof stair, terrain with forecourt cut and garden stair.", "Geschossboxen, Auskragungen, Loggien mit Glasgeländern, kleine Fenster der Brückenwände, Treppen- und Aufzugskern, Bögen des Spielfelds mit Ballfangnetz, Veranda, Dachtreppe, Gelände mit Vorplatz-Einschnitt und Gartentreppe."),
        merged=T(d[0], d[1]),
        omitted=T("The painted court lines are drawn in the roof plan only; furniture and open door leaves are drawn in the floor plans only; the plans show the stair as a symbol with break line and arrows.", "Die Spielfeldlinien sind nur in der Dachaufsicht gezeichnet; Möbel und offene Türblätter stehen nur in den Grundrissen; die Grundrisse zeigen die Treppe als Symbol mit Bruchlinie und Pfeilen."),
        thinElements=T("Glass railings, panes, the deck and the net strands keep at least the printable thickness of this scale; the arches keep their real 140 mm.", "Glasgeländer, Scheiben, Deck und Netzstränge behalten mindestens die druckbare Dicke dieses Massstabs; die Bögen behalten ihre echten 140 mm."),
        hatching=T("Cut concrete with a 45 degree hatch, insulation crossed, ground stippled, timber lined; at 1:200 the cut walls are a solid poché.", "Geschnittener Beton mit 45-Grad-Schraffur, Dämmung gekreuzt, Erdreich gepunktet, Holz liniert; in 1:200 sind die geschnittenen Wände ein volles Poché."),
        styles=T("Realistic style only.", "Nur der realistische Stil."),
        overlays=T("The drawing set adds dimension chains with their figures in metres, level marks relative to the finished floor of the ground floor (±0.00), room names with areas, contour lines every metre, the north arrow and section markers.", "Der Plansatz ergänzt Massketten mit Masszahlen in Metern, Höhenkoten bezogen auf den Fertigfussboden des Erdgeschosses (±0,00), Raumnamen mit Flächen, Höhenlinien im Meterabstand, Nordpfeil und Schnittmarken."))


def representation(E, scale):
    return dict(status="authored", denominator=scale, validRange=dict(minDenominator=RANGE[scale][0], maxDenominator=RANGE[scale][1]), pens=PENS[scale], hatches=hatches(scale),
                geometry=dict(elevation=draw(E, "elev", std=True) + zshift(net_strokes(scale, "elev", "south"), "elev"), front=draw(E, "front", std=True) + zshift(net_strokes(scale, "front"), "front"),
                              plan=draw(E, "plan", std=True) + zshift(path_lines(scale), "plan")),
                drawings=drawings(E, scale), decisions=decisions(scale))


REGIONS = ["roof", "wall-south", "wall-east", "wall-west", "wall-north", "glazing", "soffit", "railings", "court-fence", "veranda", "court-stair", "site-walls", "heat-pump", "terrain", "interior"]
AREA = {r: 1.0 for r in REGIONS}
AREA_FILE = os.path.join(HERE, "areas.json")
if os.path.exists(AREA_FILE): AREA.update(json.load(open(AREA_FILE)))


def cant_bone(e):
    """🌉️ The share of an element that hangs in the three cantilevers: {bone: fraction}."""
    if e["bone"] != "house": return {}
    yc = (e["y0"] + e["y1"]) / 2; out = {}
    zones = [("ground-cantilever", 2.5, 5.7, 9.0), ("upper-cantilever", 5.5, 8.7, 6.0), ("top-cantilever", 8.5, 99.0, 3.0)]
    for (b, ya, yb, zs) in zones:
        if ya <= yc < yb and e["z0"] < zs:
            if b == "upper-cantilever" and yc >= 8.5: continue
            if b == "ground-cantilever" and yc >= 5.5: continue
            out[b] = (min(e["z1"], zs) - e["z0"]) / max(e["z1"] - e["z0"], 1e-9)
    return out


def masses(E):
    m = {"house": 0.0, "ground-cantilever": 0.0, "upper-cantilever": 0.0, "top-cantilever": 0.0}
    com = {"house": [0.0, 0.0, 0.0]}
    for e in E:
        if e["bone"] == "site" or e["mat"] not in DENS or e["thonly"]: continue
        kg = volume(e) * DENS[e["mat"]]
        fr = cant_bone(e) if e["bone"] == "house" else {}
        rest = 1.0
        for b, f in fr.items(): m[b] += kg * f; rest -= f
        m["house"] += kg * rest
        for i, k in enumerate(("x", "y", "z")): com["house"][i] += kg * rest * (e[k + "0"] + e[k + "1"]) / 2
    com["house"] = [c / m["house"] for c in com["house"]]
    return m, com


E_C = 33e9
SEC = dict(areaM2=1.32, secondMomentM4=0.99, extremeFibreM=1.5, material="concrete", title=T("Two bridge walls 220 x 3000 mm, C30/37", "Zwei Brückenwände 220 x 3000 mm, C30/37"))
CANT = [("ground-cantilever", "ground-floor", 4.4, 9.0, 3.0), ("upper-cantilever", "upper-floor", 7.4, 6.0, 3.0), ("top-cantilever", "top-floor", 10.4, 3.0, 6.0)]
LIVE = {"ground-cantilever": 2000 * 7 + 4000 * 2, "upper-cantilever": 2000 * 7 + 4000 * 2, "top-cantilever": 2000 * 9 + 5000 * 9}


def materials():
    """🎨️ Every material with its daylight colour of the family palette and the properties the thermal and structural models read."""
    extra = {"concrete": dict(elasticModulusPa=E_C, strengthPa=30e6), "glass": dict(elasticModulusPa=70e9), "safety-glass": dict(elasticModulusPa=70e9), "steel": dict(elasticModulusPa=210e9, strengthPa=355e6),
             "emerald-steel": dict(elasticModulusPa=210e9, strengthPa=355e6), "larch": dict(elasticModulusPa=11e9, strengthPa=24e6)}
    eps = {"steel": 0.3, "coping": 0.3, "glass": 0.84, "safety-glass": 0.84}
    return [dict(id=id, title=T(en, de), emissivity=eps.get(id, 0.9), solarAbsorptivity=round(1 - 0.75 * tone, 2), densityKgM3=rho, conductivityWmK=k, specificHeatJKgK=cp, colour=colour, **(dict(opacity=op) if op else {}), **extra.get(id, {}),
                 source="literature", reference="en-iso-10456") for (id, en, de, colour, op, tone, rho, k, cp) in MATERIALS]


def regions():
    def lay(id, en, de, kind, mat, r, c): return dict(id=id, title=T(en, de), kind=kind, material=mat, resistanceM2KW=r, heatCapacityJM2K=c, source="literature", reference="en-iso-6946")
    wall_l = [lay("structure", "Concrete 220 mm", "Beton 220 mm", "masonry", "concrete", 0.096, 528000), lay("insulation", "Mineral wool 140 mm", "Mineralwolle 140 mm", "insulation", "insulation", 4.0, 14400), lay("cladding", "Cladding 40 mm", "Bekleidung 40 mm", "shell", "cladding", 0.067, 64000)]
    roof_l = [lay("structure", "Concrete 250 mm", "Beton 250 mm", "masonry", "concrete", 0.109, 600000), lay("insulation", "Insulation 170 mm", "Dämmung 170 mm", "insulation", "insulation", 4.86, 17500), lay("surface", "Sports floor 30 mm", "Sportbelag 30 mm", "shell", "sports-floor", 0.075, 54600)]
    soffit_l = [lay("structure", "Concrete 250 mm", "Beton 250 mm", "masonry", "concrete", 0.109, 600000), lay("insulation", "Mineral wool 100 mm", "Mineralwolle 100 mm", "insulation", "insulation", 2.86, 10300), lay("cladding", "Cladding 20 mm", "Bekleidung 20 mm", "shell", "cladding", 0.033, 32000)]
    glass_l = [lay("unit", "Triple glazing, U 0.6", "Dreifachverglasung, U 0,6", "glass", "glass", 1.497, 22500)]
    cond = dict(interiorTempC=20, interiorFilmM2KW=0.13)
    def reg(id, en, de, kind, model, mat, L, geom, sky, layers, cap, **kw):
        d = dict(id=id, title=T(en, de), kind=kind, model=model, material=mat, areaM2=AREA[id], characteristicLengthM=L, geometry=geom, skyViewFactor=sky, layers=layers, heatCapacityJM2K=cap)
        if model == "conditioned": d["conditioned"] = cond
        d.update(kw); d["source"] = "authored-estimate"; d["reference"] = "en-iso-6946"
        return d
    return [
        reg("roof", "Flat roof with the badminton court and parapets", "Flachdach mit Badmintonfeld und Attika", "surface", "conditioned", "sports-floor", 9.0, "horizontal-plate-up", 0.95, roof_l, 672000),
        reg("wall-south", "Front of the entrance floor with garage and entrance door", "Front des Eingangsgeschosses mit Garagentor und Eingangstür", "wall", "conditioned", "cladding", 2.8, "vertical-plate", 0.4, wall_l, 606000),
        reg("wall-east", "East bridge walls", "Brückenwände Ost", "wall", "conditioned", "cladding", 3.0, "vertical-plate", 0.5, wall_l, 606000),
        reg("wall-west", "West bridge walls", "Brückenwände West", "wall", "conditioned", "cladding", 3.0, "vertical-plate", 0.5, wall_l, 606000),
        reg("wall-north", "Hill-side walls", "Hangseitige Wände", "wall", "conditioned", "cladding", 3.0, "vertical-plate", 0.4, wall_l, 606000),
        reg("glazing", "Triple glazing of the valley fronts, garden door and tiny windows", "Dreifachverglasung der Talfronten, Gartentür und kleinen Fenster", "glazing", "conditioned", "glass", 2.6, "vertical-plate", 0.5, glass_l, 22500),
        reg("soffit", "Exposed undersides of the three cantilevers", "Freie Untersichten der drei Auskragungen", "wall", "conditioned", "cladding", 6.0, "horizontal-plate-down", 0.0, soffit_l, 642000),
        reg("railings", "Glass-plate railings of the loggias, the veranda, the roof and the roof stair", "Glasgeländer der Loggien, der Veranda, des Dachs und der Dachtreppe", "glazing", "passive", "safety-glass", 1.1, "vertical-plate", 0.5, [], 50000),
        reg("court-fence", "Emerald arches with ball net and the court lighting", "Smaragdgrüne Bögen mit Ballfangnetz und Spielfeldbeleuchtung", "surface", "passive", "emerald-steel", 0.14, "cylinder", 0.9, [], 30000, ratedPowerW=600, ratedPowerBasis="electrical-input"),
        reg("veranda", "Larch veranda", "Lärchenveranda", "surface", "passive", "larch", 2.1, "horizontal-plate-up", 0.8, [], 27000),
        reg("court-stair", "Steel stair from the garden landing to the roof", "Stahltreppe vom Gartenpodest zum Dach", "surface", "passive", "steel", 1.0, "vertical-plate", 0.6, [], 40000),
        reg("site-walls", "Retaining walls of the forecourt with the handrail of the garden stair", "Stützmauern des Vorplatzes mit dem Handlauf der Gartentreppe", "wall", "passive", "concrete", 3.0, "vertical-plate", 0.4, [], 900000),
        reg("heat-pump", "Air-source heat pump, outdoor unit on the roof terrace (3 kW electrical input)", "Luft-Wasser-Wärmepumpe, Ausseneinheit auf der Dachterrasse (3 kW elektrische Aufnahme)", "surface", "passive", "unit", 0.9, "vertical-plate", 0.4, [], 20000, ratedPowerW=3000, ratedPowerBasis="electrical-input"),
        reg("terrain", "Terrain: slope, lawn, forecourt, street and garden stair", "Gelände: Hang, Rasen, Vorplatz, Strasse und Gartentreppe", "surface", "passive", "lawn", 20.0, "horizontal-plate-up", 0.9, [], 1500000),
        reg("interior", "Interior: floors, partitions, stairs and fit-out", "Innenausbau: Böden, Trennwände, Treppen und Einbauten", "surface", "passive", "finish", 3.0, "vertical-plate", 0.0, [], 300000,
            hidden=T("Inside the closed envelope; seen through the glazing only.", "Im geschlossenen Gebäude; nur durch die Verglasung sichtbar.")),
    ]


SUN = {"roof": 1, "wall-south": 0.3, "wall-east": 0.5, "wall-west": 0, "wall-north": 0, "glazing": 0.7, "soffit": 0, "railings": 1, "court-fence": 1, "veranda": 0.6, "court-stair": 0.5, "site-walls": 0.3, "heat-pump": 0, "terrain": 0.8, "interior": 0}


def binding(sun=1.0):
    return dict(regions={r: dict(exposedFraction=0 if r == "interior" else 1, sunlitFraction=round(SUN[r] * sun, 3)) for r in REGIONS}, emitters={})


def asset():
    VOL = {s: build(s) for s in (50, 100, 200, 500)}
    m, com = masses(VOL[50])
    for b in m: m[b] = round(m[b], 0)
    total = sum(m.values())
    oh = ORIGIN["house"]
    bones = [
        dict(id="site", parent=None, title=T("Site (fixed root: terrain, street, forecourt)", "Grundstück (feste Wurzel: Gelände, Strasse, Vorplatz)"), x=0, y=0, angleDeg=0, lengthM=11.0, joint=dict(type="fixed")),
        dict(id="house", parent="site", title=T("House on its raft in the hill", "Haus auf seiner Bodenplatte im Hang"), x=oh[0], y=oh[1], z=r6(oh[2] - ZC), angleDeg=0, lengthM=9.0, joint=dict(type="fixed"),
             mass=dict(kg=m["house"], comX=r6(com["house"][0] - oh[0]), comY=r6(com["house"][1] - oh[1]), distribution="point", source="authored-estimate", reference="en-1991-1-1"), section=SEC),
    ]
    for (b, st, y, zs, L) in CANT:
        bones.append(dict(id=b, parent="house", title=T(f"Cantilever of the {STOREYS_EN[st]} (bridge walls, {L:.0f} m)", f"Auskragung {dict(STOREYS_DE)[st]} (Brückenwände, {L:.0f} m)"), x=r6(4.21 - oh[0]), y=r6(y - oh[1]), z=r6(zs - oh[2]), angleDeg=0, abductionDeg=-90, lengthM=L,
                          joint=dict(type="fixed"), mass=dict(kg=m[b], comX=L / 2, comY=0, distribution="uniform", source="authored-estimate", reference="en-1991-1-1"), section=SEC))
    o = ORIGIN["slide-top"]
    bones.append(dict(id="slide-top", surfaceOnly=True, parent="house", title=T("Sliding glass leaf of the living room", "Schiebeflügel des Wohnzimmers"), x=r6(o[0] - oh[0]), y=r6(o[1] - oh[1]), z=r6(o[2] - oh[2]), angleDeg=0, lengthM=2.11, joint=dict(type="prismatic", axisDeg=0, minM=-1.95, maxM=0.0)))
    anchors = [dict(id="foundation", bone="house", x=4.5, y=-0.25, z=0.0, kind="support", title=T("Raft and strip foundations in the hill, fixed", "Bodenplatte und Streifenfundamente im Hang, eingespannt"), support="fixed"),
               dict(id="roof-centre", bone="house", x=4.5, y=r6(ROOF_TOP - oh[1]), z=r6(10.0 - oh[2]), kind="load", title=T("Centre of the roof behind the cantilever", "Dachmitte hinter der Auskragung")),
               dict(id="valley-face", bone="house", x=4.5, y=r6(10.4 - oh[1]), z=r6(-3.0 - oh[2]), kind="load", title=T("Valley face of the second floor", "Talfassade des 2. Obergeschosses"))]
    for (b, st, y, zs, L) in CANT:
        anchors.append(dict(id=f"{b}-tip", bone=b, x=L, y=0, z=0, kind="load", title=T(f"Tip of the {b.replace('-', ' ')}", f"Spitze: {b}")))

    def dist(id, b, L, w, kind, en, de, ref):
        return dict(id=id, kind=kind, title=T(en, de), fxN=0, fyN=0, distributed=dict(bone=b, fromM=0, toM=L, wxNPerM=0, wyNPerM=-w), source="literature", reference=ref)
    live = [dist(f"live-{b}", b, L, LIVE[b], "live", f"Imposed load on the {b.replace('-', ' ')}: {LIVE[b] / 1000:.0f} kN/m", f"Nutzlast auf {b}: {LIVE[b] / 1000:.0f} kN/m", "en-1991-1-1") for (b, st, y, zs, L) in CANT]
    live.append(dict(id="live-house", kind="live", title=T("Imposed load on the floors and the court behind the cantilevers", "Nutzlast auf Geschossdecken und Spielfeld hinter den Auskragungen"), anchor="roof-centre", fxN=0, fyN=-1.6e6, source="literature", reference="en-1991-1-1"))
    snow = [dist("snow-top-cantilever", "top-cantilever", 6.0, 9000, "snow", "Snow 1.0 kN/m² on the cantilevering roof", "Schnee 1,0 kN/m² auf dem auskragenden Dach", "en-1991-1-3"),
            dict(id="snow-roof", kind="snow", title=T("Snow 1.0 kN/m² on the roof behind the cantilever", "Schnee 1,0 kN/m² auf dem Dach hinter der Auskragung"), anchor="roof-centre", fxN=0, fyN=-157500, source="literature", reference="en-1991-1-3")]
    wind = [dict(id="wind-valley-face", kind="wind", title=T("Wind 0.6 kN/m² on the valley faces (93 m²), towards the hill", "Wind 0,6 kN/m² auf die Talfassaden (93 m²), hangwärts"), anchor="valley-face", fxN=0, fyN=0, fzN=55800, source="literature", reference="en-1991-1-4")]

    def pose(id, en, de, den, dde, bones=None, loads=None, sun=1.0):
        return dict(id=id, title=T(en, de), description=T(den, dde), bones=bones or {}, ground="authored", contacts=[], thermal=binding(sun), loads=loads or [])
    poses = [
        pose("self-weight", "Self-weight", "Eigengewicht", "The house under its own weight, glazing closed, midday sun.", "Das Haus unter Eigengewicht, Verglasung geschlossen, Mittagssonne."),
        pose("live-load", "Live load", "Nutzlast", "EN 1991-1-1: 2.0 kN/m² on the floors, 4.0 kN/m² on the loggias, 5.0 kN/m² on the roof court.", "EN 1991-1-1: 2,0 kN/m² auf den Decken, 4,0 kN/m² auf den Loggien, 5,0 kN/m² auf dem Dachspielfeld.", loads=live),
        pose("snow", "Snow", "Schnee", "EN 1991-1-3, illustrative lowland value 1.0 kN/m² on the roof.", "EN 1991-1-3, illustrativer Flachlandwert 1,0 kN/m² auf dem Dach.", loads=snow, sun=0.2),
        pose("wind", "Wind from the valley", "Wind vom Tal", "EN 1991-1-4, illustrative peak pressure 0.6 kN/m² on the valley faces.", "EN 1991-1-4, illustrativer Spitzendruck 0,6 kN/m² auf die Talfassaden.", loads=wind, sun=0.5),
        pose("glazing-open", "Glazing open", "Verglasung offen", "The sliding leaf of the living room stands open to the loggia.", "Der Schiebeflügel des Wohnzimmers steht zur Loggia offen.", bones={"slide-top": dict(dx=-1.95)}),
    ]
    sun_track = lambda r, vals: dict(target=f"region:{r}:sunlitFraction", ease="smooth", keys=[dict(t=t, v=v) for t, v in zip((0, 6, 12, 18, 24), vals)])
    clips = [
        dict(id="sun-and-shade", title=T("Sun and shade", "Sonne und Schatten"), description=T("A day of sun over the house: east wall in the morning, valley glazing at noon, west wall in the evening.", "Ein Sonnentag über dem Haus: Ostwand am Morgen, Talverglasung am Mittag, Westwand am Abend."),
             durationS=24, fps=30, loop=True, rootMotion="none", keys=[dict(t=0, pose="self-weight", ease="smooth"), dict(t=24, pose="self-weight", ease="smooth")], contacts=[],
             phases=[dict(id="morning", fromS=0, toS=8, title=T("Morning", "Morgen")), dict(id="noon", fromS=8, toS=16, title=T("Noon", "Mittag")), dict(id="evening", fromS=16, toS=24, title=T("Evening", "Abend"))],
             events=[dict(t=12, kind="thermal", title=T("Solar noon", "Sonnenhöchststand"))],
             tracks=[sun_track("wall-east", (0, 0.9, 0.3, 0, 0)), sun_track("wall-west", (0, 0, 0.3, 0.9, 0)), sun_track("glazing", (0, 0.4, 0.8, 0.4, 0)), sun_track("roof", (0, 0.7, 1, 0.7, 0)), sun_track("terrain", (0, 0.6, 0.9, 0.6, 0)), sun_track("court-fence", (0, 0.8, 1, 0.8, 0))]),
        dict(id="doors-open", title=T("Glazing opens", "Verglasung öffnet"), description=T("The sliding leaf of the living room slides open in its track and closes again.", "Der Schiebeflügel des Wohnzimmers fährt in seiner Schiene auf und wieder zu."),
             durationS=8, fps=30, loop=True, rootMotion="none", keys=[dict(t=0, pose="self-weight", ease="smooth"), dict(t=3, pose="glazing-open", ease="smooth"), dict(t=5, pose="glazing-open", ease="smooth"), dict(t=8, pose="self-weight", ease="smooth")], contacts=[],
             phases=[dict(id="open", fromS=0, toS=3, title=T("Open", "Öffnen")), dict(id="hold", fromS=3, toS=5, title=T("Hold", "Halten")), dict(id="close", fromS=5, toS=8, title=T("Close", "Schliessen"))],
             events=[dict(t=3, kind="motion", title=T("Leaf fully open", "Flügel ganz offen"))], tracks=[]),
        dict(id="load-ramp", title=T("Load ramp", "Lastaufbau"), description=T("The live load on floors, loggias and court rises from zero to its full value and holds.", "Die Nutzlast auf Decken, Loggien und Spielfeld steigt von null auf den vollen Wert und hält."),
             durationS=6, fps=30, loop=False, rootMotion="none", keys=[dict(t=0, pose="live-load", ease="smooth"), dict(t=6, pose="live-load", ease="smooth")], contacts=[],
             phases=[dict(id="ramp", fromS=0, toS=4, title=T("Ramp", "Aufbau")), dict(id="hold", fromS=4, toS=6, title=T("Hold", "Halten"))], events=[dict(t=4, kind="load-on", title=T("Live load at full value", "Nutzlast vollständig"))],
             tracks=[dict(target=f"load:{l['id']}", ease="smooth", keys=[dict(t=0, v=0), dict(t=4, v=1), dict(t=6, v=1)]) for l in live]),
    ]
    volumes = {}; reps = {}
    for sc, E in VOL.items():
        E3 = [e for e in E if not e.get("only2d")]
        body = [solid(e) for e in E3 if not e["thonly"]]
        thermal = [dict(solid(e), id=f"th-{e['id']}", region=e["rg"]) if e["rg"] == "interior" else dict(id=f"th-{e['id']}", of=e["id"], region=e["rg"]) for e in E3 if sc == 50 or e["rg"] != "interior" or e["thonly"]]
        st = []
        for e in E:
            if e["mat"] != "concrete" or e["bone"] != "house": continue
            east = "-wall-east" in e["id"]; west = "-wall-west" in e["id"] or "-wall-north" in e["id"]; slab = e["id"].endswith("-slab") and e["id"] not in ("cellar-slab", "roof-slab")
            if not (east or west or slab): continue
            mem = "house"
            for (b, stn, y, zs, L) in CANT:
                if e["id"].startswith(SHORT[stn] + "-wall-east") or e["id"] == SHORT[stn] + "-slab": mem = b
            st.append(dict(id=f"member-{e['id']}", of=e["id"], member=mem, part="member"))
        st.append(dict(id="support-foundation", of="cellar-slab", member="house", part="support", anchor="foundation"))
        st.append(dict(id="member-site", of="terrain-pit", member="site", part="member"))
        volumes[str(sc)] = dict(status="authored", denominator=sc, body=body, thermal=thermal, structure=st, decisions=[decisions(sc)["merged"], decisions(sc)["thinElements"]] + ([T("Minimal: the structure is the same at 1:50, 1:100 and 1:200, because it already holds nothing but the two bridge walls and the floor slab of each storey, the raft and the hill; none of them can be left out without opening the load path.", "Minimal: Das Tragwerk ist in 1:50, 1:100 und 1:200 dasselbe, weil es schon nur die zwei Brückenwände und die Decke jedes Geschosses, die Bodenplatte und den Hang enthält; keines davon kann entfallen, ohne den Lastpfad zu öffnen.")] if sc in (100, 200) else []))
        reps[str(sc)] = representation(E, sc)
    top = PARAPET_TOP + ARCH_RISE + ARCH_R
    gfa = sum(9.0 * (s["zb"] - s["zf"]) for s in STOREYS)
    tg = lambda id, en, de: dict(id=id, title=T(en, de))
    a = dict(
        id=SLUG, category="houses", title=T("Hillside House with Badminton Roof", "Hanghaus mit Badmintondach"),
        summary=T("A house of four storeys on a 40 % slope, entered from the street at the bottom: the entrance floor holds hall, lift, guest WC, garage and technical room; the ground floor a child's room, a guest room and a shower room; the first floor the parents' room with its own bathroom, a second child's room, the family bathroom and the laundry; the second floor living, cooking and dining with pantry and WC, and the garden exit uphill onto a larch veranda. One dog-leg stair and the lift connect all four floors in the same place. Four 9 m wide boxes step into the hill and each reaches 3 m (the top one 6 m) further over the valley as storey-high bridge walls with rows of tiny windows; the valley fronts are loggias with triple glazing and glass railings. The flat roof carries a badminton court (13.4 x 6.1 m plus run-out) under seven emerald-green arches of 139.7 mm pipe, 4.9 m high, that carry a ball net inside a glass guard; a steel stair climbs from the landing of the garden stair beside the veranda to the gate of the roof. The shower room of the ground floor and the WC of the entrance floor lie against the hill without daylight and are ventilated mechanically. Terrain, the forecourt between the two retaining walls that carry on the walls of the house, the larch front of the entrance floor and the garden stair with its landings and handrail are part of the model, with floor plans, sections and elevations at every scale.",
                  "Ein Haus mit vier Geschossen an einem 40-%-Hang, unten von der Strasse erschlossen: das Eingangsgeschoss mit Halle, Aufzug, Gäste-WC, Garage und Technikraum; das Erdgeschoss mit einem Kinderzimmer, einem Gästezimmer und einem Duschbad; das 1. Obergeschoss mit Elternzimmer samt eigenem Bad, zweitem Kinderzimmer, Familienbad und Waschküche; das 2. Obergeschoss mit Wohnen, Kochen und Essen, Vorratsraum und WC und dem hangseitigen Gartenausgang auf eine Lärchenveranda. Eine zweiläufige Treppe und der Aufzug verbinden alle vier Geschosse an derselben Stelle. Vier 9 m breite Boxen treten in den Hang und ragen als geschosshohe Brückenwände mit Reihen kleiner Fenster je 3 m (die oberste 6 m) weiter über das Tal; die Talfronten sind Loggien mit Dreifachverglasung und Glasgeländern. Das Flachdach trägt ein Badmintonfeld (13,4 x 6,1 m plus Auslauf) unter sieben smaragdgrünen, 4,9 m hohen Bögen aus 139,7-mm-Rohr, die ein Ballfangnetz innerhalb eines Glasgeländers tragen; eine Stahltreppe steigt vom Podest der Gartentreppe neben der Veranda zum Tor des Dachs. Das Duschbad des Erdgeschosses und das WC des Eingangsgeschosses liegen ohne Tageslicht am Hang und werden mechanisch gelüftet. Gelände, der Vorplatz zwischen den zwei Stützmauern, die die Hauswände fortsetzen, die Lärchenfront des Eingangsgeschosses und die Gartentreppe mit Podesten und Handlauf gehören zum Modell, mit Grundrissen, Schnitten und Ansichten in jedem Massstab."),
        tags=[tg("house", "house", "Haus"), tg("single-family", "single-family", "Einfamilienhaus"), tg("hillside", "hillside", "Hanglage"), tg("slope", "slope", "Hang"), tg("street-access", "street access", "Strassenzugang"), tg("cantilever", "cantilever", "Auskragung"),
              tg("bridge-wall", "bridge wall", "Brückenwand"), tg("flat-roof", "flat roof", "Flachdach"), tg("rooftop-court", "rooftop court", "Dachspielfeld"), tg("badminton", "badminton", "Badminton"), tg("loggia", "loggia", "Loggia"), tg("veranda", "veranda", "Veranda"),
              tg("emerald-pipes", "emerald pipes", "smaragdgrüne Rohre"), tg("triple-glazing", "triple glazing", "Dreifachverglasung"), tg("conditioned", "conditioned", "klimatisiert")],
        provenance=dict(author="Semio staffage house authors (05)", method="handcrafted", created="2026-12-10", notes=dict(en="The dimensions are those of the site model: the house together with its 22 x 35.6 m terrain block of the 40 % slope, from the underside of the block to the crown of the court arches.", de="Die Abmessungen sind die des Geländemodells: das Haus samt seinem 22 x 35,6 m grossen Geländeblock des 40-%-Hangs, von der Blockunterseite bis zum Scheitel der Spielfeldbögen."), references=[
            dict(id="en-1991-1-1", citation="EN 1991-1-1:2002 Actions on structures, densities, self-weight, imposed loads for buildings (category A floors 2.0 kN/m2, balconies 4.0 kN/m2, C4 5.0 kN/m2)."),
            dict(id="en-1991-1-3", citation="EN 1991-1-3:2003 Snow loads (illustrative lowland value 1.0 kN/m2)."),
            dict(id="en-1991-1-4", citation="EN 1991-1-4:2005 Wind actions (illustrative peak velocity pressure 0.6 kN/m2)."),
            dict(id="en-1992-1-1", citation="EN 1992-1-1:2004 Design of concrete structures (C30/37, E_cm 33 GPa; deflection limit span/250)."),
            dict(id="en-10210-2", citation="EN 10210-2:2006 Hot finished structural hollow sections, CHS 139.7 x 5: A 21.2 cm2, I 481 cm4, 16.6 kg/m."),
            dict(id="en-iso-6946", citation="EN ISO 6946:2017 Building components, thermal resistance and thermal transmittance."),
            dict(id="en-iso-10456", citation="EN ISO 10456:2007 Building materials and products, tabulated design values."),
            dict(id="en-iso-10077-1", citation="EN ISO 10077-1:2017 Thermal performance of windows: triple glazing with two low-e coatings and argon, U_g about 0.6 W/m2K."),
            dict(id="bwf-laws", citation="Badminton World Federation, Laws of Badminton, law 1: court 13.40 x 6.10 m, net 1.55 m at the posts, short service line 1.98 m from the net."),
            dict(id="din-18065", citation="DIN 18065:2020 Stairs in buildings: rise at most 190 mm, going at least 260 mm, 2 R + G = 590 to 650 mm.")]),
        dimensions=dict(heightM=r6(top - Y_DATUM), widthM=X_PLOT[1] - X_PLOT[0], depthM=Z_PLOT[1] - Z_PLOT[0], massKg=total),
        materials=materials(), rig=dict(kind="structural", root="site", bones=bones), volumes=volumes, anchors=anchors, representations=reps, symbols=[], poses=poses, clips=clips,
        thermal=dict(environment=dict(airTempC=0, meanRadiantTempC=0, skyTempC=-12, groundTempC=4, relativeHumidity=0.8, windMS=3, windDirectionDeg=90, solarWM2=500, diffuseFraction=0.25, pressurePa=101325),
                     passengers=[], operating=[], regions=regions(), emitters=[],
                     assumptions=[T("Winter reference day: air 0 degC, sky -12 degC, wind 3 m/s from the valley, 500 W/m2 normal irradiance; interior 20 degC with R_si 0.13 m2K/W.", "Winter-Referenztag: Luft 0 °C, Himmel -12 °C, Wind 3 m/s vom Tal, 500 W/m2 Normalstrahlung; Innenraum 20 °C mit R_si 0,13 m2K/W."),
                                  T("Walls U about 0.23, roof 0.19, cantilever soffits 0.31, triple glazing 0.6 W/m2K; earth-touching walls are counted with the terrain. The heat pump counts its electrical input (3 kW), the court lighting 0.6 kW.", "Wände U etwa 0,23, Dach 0,19, Untersichten der Auskragungen 0,31, Dreifachverglasung 0,6 W/m2K; erdberührte Wände zählen zum Gelände. Die Wärmepumpe zählt mit ihrer elektrischen Aufnahme (3 kW), die Spielfeldbeleuchtung mit 0,6 kW.")]),
        structure=dict(gravityMS2=9.81, dynamics="quasi-static", supports=["foundation"], assumptions=[
            T("Each storey box is a pair of storey-high reinforced-concrete bridge walls (220 mm, C30/37) that cantilever 3, 3 and 6 m beyond the front of the box below and back-span 8.5, 14.5 and 17.5 m into the hill; the tiny windows keep the walls working as deep beams. The boxes are fixed to the raft and strip foundations in the hill. The three cantilevers are members of their own with the mass of everything that hangs in them.",
              "Jede Geschossbox ist ein Paar geschosshoher Stahlbeton-Brückenwände (220 mm, C30/37), die 3, 3 und 6 m über die Front der Box darunter auskragen und 8,5, 14,5 und 17,5 m in den Hang zurückspannen; die kleinen Fenster erhalten die Scheibenwirkung. Die Boxen sind in Bodenplatte und Streifenfundamenten im Hang eingespannt. Die drei Auskragungen sind eigene Stäbe mit der Masse von allem, was in ihnen hängt.")], clinical=False),
        presentation=dict(defaultPose="self-weight", defaultClip="sun-and-shade", defaultScale=200),
        exports=["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        building=dict(site=dict(terrain="slope", access="street", slopePercent=40, terrainSolids=TERRAIN_SOLIDS),
                      storeys=[dict(id=s["id"], title=T(s["en"], s["de"]), floorLevelM=s["ffl"], heightM=CLEAR, belowGrade=(s["id"] == "cellar"), layout=layout(s)) for s in STOREYS], stairs=stairs(),
                      cantilevers=[dict(id=b, storey=st, spanM=L, structure="bridge-wall", roof="court" if b == "top-cantilever" else "plain") for (b, st, y, zs, L) in CANT],
                      pipes=[dict(id="court-arches", role="court-fence", colour=T("emerald green", "Smaragdgrün"), ral="RAL 6001", outerDiameterM=0.1397)],
                      features=["cellar", "veranda", "loggia", "rooftop-court"], court=dict(sport="badminton", lengthM=COURT_L, widthM=COURT_W, fenceHeightM=r6(PARAPET_TOP + ARCH_RISE - ROOF_TOP)), grossFloorAreaM2=round(gfa, 1)),
        completion="authored")
    return a, VOL, m


STOREYS_DE = [(s["id"], s["de"]) for s in STOREYS]
STOREYS_EN = {s["id"]: s["en"].lower() for s in STOREYS}


def main():
    a, VOL, m = asset()
    doc = {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": a}
    with open(os.path.join(HERE, "🔣️.json"), "w") as f: json.dump(doc, f, ensure_ascii=False, separators=(",", ":"))
    gen = os.path.join(HERE, "🗑️generated"); os.makedirs(gen, exist_ok=True)
    stats = dict(masses=m, solids={str(s): len(E) for s, E in VOL.items()}, shapes={k: {v: len(r["geometry"][v]) for v in ("elevation", "front", "plan")} for k, r in a["representations"].items()},
                 drawings={k: [(d["id"], len(d["geometry"])) for d in r["drawings"]] for k, r in a["representations"].items()})
    for (b, st, y, zs, L) in CANT:
        w = m[b] * 9.81 / L; wl = w + LIVE[b]
        stats[b] = dict(deadKNm=round(w / 1000, 1), serviceKNm=round(wl / 1000, 1), supportMomentKNm=round(wl * L * L / 2 / 1000, 0), tipDeflectionMm=round(wl * L ** 4 / (8 * E_C * SEC["secondMomentM4"]) * 1000, 2), limitMm=round(L / 250 * 1000, 1))
    stats["labelHits"] = [h for h in LABEL_HITS if h[3] > 0 or h[4] < 0.2]
    json.dump(stats, open(os.path.join(gen, "stats.json"), "w"), indent=1)
    print(json.dumps(stats)[:3000])


if __name__ == "__main__":
    main()

