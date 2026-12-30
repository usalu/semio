#!/usr/bin/env python3
"""🪟️ Authors the staffage asset `reclaimed-steel-window`: a dismantled factory window of rolled T-section glazing bars 2.0 x 2.5 m with a centre-pivot vent, standing in an L-shaped window rack.

Every number of the document is chosen here by hand and written once to `🔣️.json` next to this file; run `python3 author-reclaimed-steel-window.py`.

@see ../../brief.md — the contract of this completion wave
@see ../../reports/reclaimed-steel-window.md — reference table, measurements and notes for the style modellers
"""
import json
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "🔣️.json")
TAGS = os.path.join(HERE, "..", "..", "tags.json")

W_, H = 2.0, 2.5
Z_OUT, Z_IN = -0.0225, 0.0175
ZF0, ZG = 0.013, 0.009
XV = (0.5, 1.0, 1.5)
YH = (0.5, 1.0, 1.5, 2.0)
T35 = {"b": 0.035, "h": 0.035, "t": 0.0045, "rf": 0.004, "kgm": 2.33, "a": 2.97e-4}
T30 = {"b": 0.030, "h": 0.030, "t": 0.004, "rf": 0.003, "kgm": 1.77, "a": 2.26e-4}
L40 = {"b": 0.040, "t": 0.005, "rf": 0.006, "kgm": 2.97, "a": 3.79e-4}
L30 = {"b": 0.030, "t": 0.004, "rf": 0.005, "kgm": 1.78, "a": 2.27e-4}
GLASS_T = 0.004
PANE = 0.488
PANE_IN = 0.006
VX0, VX1, VY0, VY1 = 0.508, 1.492, 1.008, 1.992
PY = 1.5
ZP = -0.002
VZ_OUT, VZ_IN = -0.017, 0.013
VZG = 0.005
VPANE = 0.480
VPX = (0.515, 1.005)
VPY = (1.015, 1.505)
MISSING = (3, 0)
VENT_BAYS = ((1, 2), (2, 2), (1, 3), (2, 3))
LUG_Y = (0.35, 1.25, 2.15)
LUG_L, LUG_H, LUG_T, LUG_CUT = 0.09, 0.04, 0.008, 0.05
LUG_Z0, LUG_Z1 = -0.010, -0.002
PUTTY = 0.010
RHO_ST, RHO_GL, RHO_PUTTY = 7850.0, 2500.0, 2000.0
LATCH_PY, LATCH_Z0, LATCH_Z1 = 1.030, 0.0185, 0.0265
LATCH_LEN, LATCH_TAIL, LATCH_W = 0.085, 0.012, 0.018
KNOB_R = 0.009
PIN_R = 0.008

XT = (0.45, 1.55)
RUN_H, RUN_W, RUN_Z0, RUN_Z1 = 0.08, 0.08, -0.20, 0.80
BEARER_H, BEARER_X, BEARER_Z0 = 0.08, 0.10, -0.19
HB = RUN_H + BEARER_H
LEAN = 5.0
TAN = math.tan(math.radians(LEAN))
COS = math.cos(math.radians(LEAN))
SIN = math.sin(math.radians(LEAN))
POST, POST_TOP = 0.05, 2.15
D_POST = POST / COS
STRUT_Z = (0.70, 0.745)
STRUT_Y = (1.455, 1.50)
TIE_Z = (-0.10, 0.65)
RAIL_TOP = 1.60
TW5 = 0.10
TRAVEL = 3.5
LIFT = 1.0
VENT_OPEN = 30.0
QP, CPE_D, CPE_A = 650.0, 0.8, -1.2
FEATURE = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}


def with_source_statement(provenance):
    """🪶️ The provenance with the statement in its notes that the cited documents were not opened."""
    notes = provenance.get("notes")
    if notes and "general knowledge" in notes["en"]:
        return provenance
    return {**provenance, "notes": {language: f"{notes[language]} {sentence}" if notes else sentence for language, sentence in (("en", "Standards and literature are cited from general knowledge; the documents were not opened for this model."), ("de", "Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet."))}}


def T(en, de):
    """🗣️ A bilingual text, English first."""
    return {"en": en, "de": de}


def r(x, n=5):
    """🎯️ A number rounded for the document."""
    return round(x + 0.0, n)


def area(points):
    """📐️ Signed area of a polygon (shoelace)."""
    return 0.5 * sum(points[i][0] * points[(i + 1) % len(points)][1] - points[(i + 1) % len(points)][0] * points[i][1] for i in range(len(points)))


def centroid(points):
    """⚖️ Centroid of a simple polygon."""
    a = area(points)
    n = len(points)
    cx = sum((points[i][0] + points[(i + 1) % n][0]) * (points[i][0] * points[(i + 1) % n][1] - points[(i + 1) % n][0] * points[i][1]) for i in range(n)) / (6 * a)
    cy = sum((points[i][1] + points[(i + 1) % n][1]) * (points[i][0] * points[(i + 1) % n][1] - points[(i + 1) % n][0] * points[i][1]) for i in range(n)) / (6 * a)
    return cx, cy


def perimeter(points):
    """🧵️ Perimeter of a polygon."""
    return sum(math.dist(points[i], points[(i + 1) % len(points)]) for i in range(len(points)))


def rect_pts(x0, y0, x1, y1):
    """⬛️ Counter-clockwise corners of an axis-aligned rectangle."""
    return [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]


def t_prof(c, sec, zback, hand=None, fillet=True):
    """🇹️ The rolled T section as (z, t) points: flange of width b at the room side `zback`, web towards the outside, about the axis `c`; `hand` keeps the flange on one side only (`neg` or `pos`), `fillet` adds the root radius as two chords."""
    zf1, zf0, zw = zback, zback - sec["t"], zback - sec["h"]
    hf, hw, rf = sec["b"] / 2, sec["t"] / 2, sec["rf"] if fillet else 0.0
    k = 0.29 * rf

    def root(sgn):
        if not fillet:
            return [(zf0, c + sgn * hw)]
        return [(zf0, c + sgn * (hw + rf)), (zf0 - k, c + sgn * (hw + k)), (zf0 - rf, c + sgn * hw)]

    if hand is None:
        return [(zf1, c - hf), (zf1, c + hf), (zf0, c + hf)] + root(1) + [(zw, c + hw), (zw, c - hw)] + list(reversed(root(-1))) + [(zf0, c - hf)]
    sgn = -1 if hand == "neg" else 1
    pts = [(zf1, c + sgn * hf), (zf1, c - sgn * hw), (zw, c - sgn * hw), (zw, c + sgn * hw)] + list(reversed(root(sgn))) + [(zf0, c + sgn * hf)]
    return pts


def l_prof(edge, sgn, sec, zout, zin, fillet=True):
    """🇱️ The rolled equal angle as (z, t) points: one leg across the depth at the outer `edge`, the other in the window plane at the room side, pointing along `sgn`."""
    t, b, rf = sec["t"], sec["b"], sec["rf"] if fillet else 0.0
    k = 0.29 * rf
    root = [(zin - t, edge + sgn * (t + rf)), (zin - t - k, edge + sgn * (t + k)), (zin - t - rf, edge + sgn * t)] if fillet else [(zin - t, edge + sgn * t)]
    return [(zout, edge), (zin, edge), (zin, edge + sgn * b), (zin - t, edge + sgn * b)] + root + [(zout, edge + sgn * t)]


FIXED_BARS = [
    ("bar-v05-lower", "v", 0.5, 0.005, 1.5, None),
    ("bar-v05-vent", "v", 0.5, 1.5, 2.0, "neg"),
    ("bar-v05-upper", "v", 0.5, 2.0, 2.495, None),
    ("bar-v10-lower", "v", 1.0, 0.005, 1.0, None),
    ("bar-v10-upper", "v", 1.0, 2.0, 2.495, None),
    ("bar-v15-lower", "v", 1.5, 0.005, 1.5, None),
    ("bar-v15-vent", "v", 1.5, 1.5, 2.0, "pos"),
    ("bar-v15-upper", "v", 1.5, 2.0, 2.495, None),
    ("bar-h05", "h", 0.5, 0.005, 1.995, None),
    ("bar-h10", "h", 1.0, 0.005, 1.995, None),
    ("bar-h15-left", "h", 1.5, 0.005, 0.5, None),
    ("bar-h15-right", "h", 1.5, 1.5, 1.995, None),
    ("bar-h20-left", "h", 2.0, 0.005, 0.5, None),
    ("bar-h20-vent", "h", 2.0, 0.5, 1.5, "pos"),
    ("bar-h20-right", "h", 2.0, 1.5, 1.995, None),
]
BARS_PLAIN = [
    ("bar-v05", "v", 0.5, 0.005, 2.495),
    ("bar-v10-lower", "v", 1.0, 0.005, 1.0),
    ("bar-v10-upper", "v", 1.0, 2.0, 2.495),
    ("bar-v15", "v", 1.5, 0.005, 2.495),
    ("bar-h05", "h", 0.5, 0.005, 1.995),
    ("bar-h10", "h", 1.0, 0.005, 1.995),
    ("bar-h15-left", "h", 1.5, 0.005, 0.5),
    ("bar-h15-right", "h", 1.5, 1.5, 1.995),
    ("bar-h20", "h", 2.0, 0.005, 1.995),
]
FRAME = [("frame-sill", "h", 0.0, 1), ("frame-head", "h", H, -1), ("frame-jamb-left", "v", 0.0, 1), ("frame-jamb-right", "v", W_, -1)]
VENT_FRAME = [("vent-rail-bottom", "h", VY0, 1), ("vent-rail-top", "h", VY1, -1), ("vent-stile-left", "v", VX0, 1), ("vent-stile-right", "v", VX1, -1)]
VENT_BARS = [("vent-bar-upright", "v", 1.0, VY0 + 0.004, VY1 - 0.004), ("vent-bar-pivot", "h", PY, VX0 + 0.004, VX1 - 0.004)]

FT, BT = L40["t"], T35["t"] / 2
PUTTY_H = [
    (0.0, 1, FT, 0.006, 0.62), (0.0, 1, FT, 0.80, 1.494), (0.0, 1, FT, 1.56, 1.68),
    (0.5, 1, BT, 0.006, 1.994),
    (1.0, 1, BT, 0.006, 0.494), (1.0, 1, BT, 1.506, 1.90),
    (1.5, 1, BT, 0.10, 0.494), (1.5, 1, BT, 1.506, 1.994),
    (2.0, 1, BT, 0.006, 1.994),
    (0.5, -1, BT, 0.006, 1.494),
    (1.0, -1, BT, 0.006, 1.20), (1.0, -1, BT, 1.35, 1.994),
    (1.5, -1, BT, 0.006, 0.494), (1.5, -1, BT, 1.506, 1.994),
    (2.0, -1, BT, 0.006, 0.494), (2.0, -1, BT, 1.506, 1.994),
    (H, -1, FT, 0.006, 0.90), (H, -1, FT, 1.05, 1.994),
]
PUTTY_V = [
    (0.0, 1, FT, 0.006, 1.70), (0.0, 1, FT, 1.85, 2.494),
    (0.5, 1, BT, 0.006, 0.994), (0.5, 1, BT, 2.006, 2.494),
    (1.0, 1, BT, 0.006, 0.994), (1.0, 1, BT, 2.006, 2.494),
    (1.5, 1, BT, 0.506, 0.994), (1.5, 1, BT, 1.006, 2.494),
    (0.5, -1, BT, 0.006, 1.30), (0.5, -1, BT, 1.42, 2.494),
    (1.0, -1, BT, 0.006, 0.994), (1.0, -1, BT, 2.006, 2.494),
    (1.5, -1, BT, 0.006, 0.994), (1.5, -1, BT, 2.006, 2.494),
    (W_, -1, FT, 0.30, 0.42), (W_, -1, FT, 0.506, 2.494),
]
VFT, VBT = L30["t"], T30["t"] / 2
VENT_PUTTY_H = [(VY0, 1, VFT, VX0 + 0.004, VX1 - 0.004), (PY, -1, VBT, VX0 + 0.004, VX1 - 0.004), (PY, 1, VBT, VX0 + 0.004, VX1 - 0.004), (VY1, -1, VFT, VX0 + 0.004, VX1 - 0.004)]
VENT_PUTTY_V = [(VX0, 1, VFT, VY0 + 0.004, VY1 - 0.004), (1.0, -1, VBT, VY0 + 0.004, VY1 - 0.004), (1.0, 1, VBT, VY0 + 0.004, VY1 - 0.004), (VX1, -1, VFT, VY0 + 0.004, VY1 - 0.004)]
STOP_T, STOP_W = 0.008, 0.02
STOPS = [("stop-left", 0.498, 1.5, 0.518, 1.985), ("stop-right", 1.482, 1.5, 1.502, 1.985), ("stop-top", 0.498, 1.985, 1.502, 2.005)]
PUTTY_100_H = [(1.5, 1, BT, 0.02, 0.48), (1.5, 1, BT, 1.52, 1.98), (2.0, -1, BT, 0.02, 0.48), (2.0, -1, BT, 1.52, 1.98), (0.0, 1, FT, 0.02, 1.48), (0.5, 1, BT, 0.02, 1.98), (2.0, 1, BT, 0.02, 1.98), (1.0, -1, BT, 0.02, 1.98), (H, -1, FT, 0.02, 1.98), (0.5, -1, BT, 0.02, 1.48)]
PUTTY_100_V = [(0.5, 1, BT, 0.02, 0.98), (1.5, -1, BT, 0.02, 0.98), (0.5, 1, BT, 2.02, 2.48), (1.5, -1, BT, 2.02, 2.48), (0.0, 1, FT, 0.02, 2.48), (0.5, -1, BT, 0.02, 2.48), (1.5, 1, BT, 0.52, 2.48), (W_, -1, FT, 0.52, 2.48), (1.0, 1, BT, 0.02, 0.98), (1.0, -1, BT, 0.02, 0.98)]
VENT_PUTTY_100 = [(VY0, 1, VFT, VX0 + 0.01, VX1 - 0.01), (PY, 1, VBT, VX0 + 0.01, VX1 - 0.01), (VY1, -1, VFT, VX0 + 0.01, VX1 - 0.01)]
PUTTY_200_H = [(0.0, 1, 0.04, 0.05, 1.45), (2.0, 1, 0.0175, 0.05, 1.95), (H, -1, 0.04, 0.05, 1.95)]
PUTTY_200_V = [(0.0, 1, 0.04, 0.05, 2.45), (W_, -1, 0.04, 0.55, 2.45)]
PUTTY_500_H = [(0.0, 1, 0.075, 0.1, 1.4), (H, -1, 0.075, 0.1, 1.9)]
PUTTY_500_V = [(0.0, 1, 0.075, 0.1, 2.4)]


def fixed_bays():
    """🔲️ The glazed fixed bays as (column, row), without the vent and without the missing pane."""
    return [(i, j) for j in range(5) for i in range(4) if (i, j) not in VENT_BAYS and (i, j) != MISSING]


class Group:
    """🧮️ A mass accumulator of one bone: total and first moments in window coordinates."""

    def __init__(self):
        self.m, self.mx, self.my, self.mz, self.rows = 0.0, 0.0, 0.0, 0.0, {}

    def add(self, name, m, x, y, z):
        """➕️ Adds a mass at a point."""
        self.m += m
        self.mx += m * x
        self.my += m * y
        self.mz += m * z
        self.rows[name] = self.rows.get(name, 0.0) + m

    def com(self):
        """🎯️ The centre of mass."""
        return self.mx / self.m, self.my / self.m, self.mz / self.m


G_WIN, G_VENT, G_LATCH = Group(), Group(), Group()
STEEL_AREA = 0.0
PUTTY_AREA = 0.0
GLASS_AREA = 0.0


def add_bar(group, name, orient, prof, a0, a1):
    """🏋️ Adds a rolled bar of a (z, t) profile running from a0 to a1 to a mass group and to the steel surface."""
    global STEEL_AREA
    a = abs(area(prof))
    cz, ct = centroid(prof)
    mid = (a0 + a1) / 2
    x, y = (ct, mid) if orient == "v" else (mid, ct)
    group.add(name, RHO_ST * a * (a1 - a0), x, y, cz)
    STEEL_AREA += perimeter(prof) * (a1 - a0) + 2 * a


for id_, orient, c, sgn in FRAME:
    add_bar(G_WIN, "frame L 40 x 40 x 5", orient, l_prof(c, sgn, L40, Z_OUT, Z_IN), 0.0, W_ if orient == "h" else H)
for id_, orient, c, a0, a1, hand in FIXED_BARS:
    add_bar(G_WIN, "glazing bars T 35", orient, t_prof(c, T35, Z_IN, hand), a0, a1)
for id_, orient, c, sgn in VENT_FRAME:
    add_bar(G_VENT, "vent frame L 30 x 30 x 4", orient, l_prof(c, sgn, L30, VZ_OUT, VZ_IN), VX0 if orient == "h" else VY0, VX1 if orient == "h" else VY1)
for id_, orient, c, a0, a1 in VENT_BARS:
    add_bar(G_VENT, "vent bars T 30", orient, t_prof(c, T30, VZ_IN), a0, a1)
for i, j in fixed_bays():
    G_WIN.add("sheet glass 4 mm", RHO_GL * PANE * PANE * GLASS_T, 0.5 * i + 0.25, 0.5 * j + 0.25, ZG + GLASS_T / 2)
    GLASS_AREA += 2 * PANE * PANE + 4 * PANE * GLASS_T
for px in VPX:
    for py in VPY:
        G_VENT.add("sheet glass 4 mm", RHO_GL * VPANE * VPANE * GLASS_T, px + VPANE / 2, py + VPANE / 2, VZG + GLASS_T / 2)
        GLASS_AREA += 2 * VPANE * VPANE + 4 * VPANE * GLASS_T
PUTTY_SEC = PUTTY * PUTTY / 2
PUTTY_PERI = 2 * PUTTY + PUTTY * math.sqrt(2)
for yb, s, t, x0, x1 in PUTTY_H:
    G_WIN.add("putty remnants", RHO_PUTTY * PUTTY_SEC * (x1 - x0), (x0 + x1) / 2, yb + s * (t + PUTTY / 3), ZG - PUTTY / 3)
    PUTTY_AREA += PUTTY_PERI * (x1 - x0) + 2 * PUTTY_SEC
for xb, s, t, y0, y1 in PUTTY_V:
    G_WIN.add("putty remnants", RHO_PUTTY * PUTTY_SEC * (y1 - y0), xb + s * (t + PUTTY / 3), (y0 + y1) / 2, ZG - PUTTY / 3)
    PUTTY_AREA += PUTTY_PERI * (y1 - y0) + 2 * PUTTY_SEC
for yb, s, t, x0, x1 in VENT_PUTTY_H:
    G_VENT.add("putty", RHO_PUTTY * PUTTY_SEC * (x1 - x0), (x0 + x1) / 2, yb + s * (t + PUTTY / 3), VZG - PUTTY / 3)
    PUTTY_AREA += PUTTY_PERI * (x1 - x0) + 2 * PUTTY_SEC
for xb, s, t, y0, y1 in VENT_PUTTY_V:
    G_VENT.add("putty", RHO_PUTTY * PUTTY_SEC * (y1 - y0), xb + s * (t + PUTTY / 3), (y0 + y1) / 2, VZG - PUTTY / 3)
    PUTTY_AREA += PUTTY_PERI * (y1 - y0) + 2 * PUTTY_SEC
LUGS = [("left", k, -1, LUG_CUT if k == 0 else LUG_L) for k in range(3)] + [("right", k, 1, LUG_L) for k in range(3)]
for side, k, sgn, length in LUGS:
    G_WIN.add("wall lugs 40 x 8", RHO_ST * length * LUG_H * LUG_T, (0.0 if sgn < 0 else W_) + sgn * length / 2, LUG_Y[k], (LUG_Z0 + LUG_Z1) / 2)
    STEEL_AREA += 2 * (length * LUG_H + length * LUG_T + LUG_H * LUG_T)
for id_, x0, y0, x1, y1 in STOPS:
    G_WIN.add("weather stops 20 x 8", RHO_ST * (x1 - x0) * (y1 - y0) * STOP_T, (x0 + x1) / 2, (y0 + y1) / 2, -0.0175 - STOP_T / 2)
for x in (VX0, VX1):
    G_VENT.add("pivot pins", RHO_ST * math.pi * PIN_R ** 2 * 0.018, x, PY, ZP)
    STEEL_AREA += 2 * math.pi * PIN_R * 0.018
LEVER_VOL = (LATCH_LEN + LATCH_TAIL) * LATCH_W * (LATCH_Z1 - LATCH_Z0)
KNOB_VOL = 4 / 3 * math.pi * KNOB_R ** 3
STUD_VOL = math.pi * 0.006 ** 2 * (LATCH_Z1 - VZ_IN)
G_LATCH.add("latch", RHO_ST * (LEVER_VOL + KNOB_VOL + STUD_VOL), 1.0, LATCH_PY - 0.035, (LATCH_Z0 + LATCH_Z1) / 2)
STEEL_AREA += 2 * ((LATCH_LEN + LATCH_TAIL) * LATCH_W + (LATCH_LEN + LATCH_TAIL + LATCH_W) * (LATCH_Z1 - LATCH_Z0)) + 4 * math.pi * KNOB_R ** 2

MASS_WIN, MASS_VENT, MASS_LATCH = G_WIN.m, G_VENT.m, G_LATCH.m
MASS = MASS_WIN + MASS_VENT + MASS_LATCH
WX, WY, WZ = G_WIN.com()
VCX, VCY, VCZ = G_VENT.com()
X_COM = (G_WIN.mx + G_VENT.mx + G_LATCH.mx) / MASS
Y_COM = (G_WIN.my + G_VENT.my + G_LATCH.my) / MASS
Z_COM = (G_WIN.mz + G_VENT.mz + G_LATCH.mz) / MASS
ZC = r(WZ, 4)
PY0 = H / 2
ZCL = (Z_OUT + Z_IN) / 2
HANG = math.degrees(math.atan2((ZCL - Z_IN) - (Z_COM - Z_IN), H - Y_COM))


def u(px):
    """📏️ Window coordinate along the sill to bone-local u."""
    return r(px)


def v(py):
    """📐 Height above the sill to bone-local v of the window bone."""
    return r(py - PY0)


def w(pz):
    """↔️ Rest world z to bone-local w of the window bone."""
    return r(pz - ZC)


def uv(points):
    """🔁️ Window points to bone-local (u, v) of the window bone."""
    return [[u(p[0]), v(p[1])] for p in points]


def va(px):
    """🅰️ Window x to vent-local u (from the left edge of the vent)."""
    return r(px - VX0)


def vb(py):
    """🅱️ Window y to vent-local v (from the pivot axis)."""
    return r(py - PY)


def vc(pz):
    """©️ Rest world z to vent-local w (from the pivot axis)."""
    return r(pz - ZP)


def vab(points):
    """🔂️ Window points to vent-local (u, v)."""
    return [[va(p[0]), vb(p[1])] for p in points]


WIN = (u, v, w)
VENT = (va, vb, vc)


def zf(y):
    """🧗️ World z of the post face the leaning window touches, at height y."""
    return Z_IN + (y - HB) * TAN


def zr(y):
    """🧱️ World z of the rear face of a rack post at height y."""
    return zf(y) + D_POST


Z_RAIL = zf(RAIL_TOP - POST / 2) + D_POST / 2
BEARER_Z1 = zf(RUN_H)
SEC_AREA = 4 * T35["a"] + 2 * L40["a"]
SEC_I = T35["a"] * (2 * 0.75 ** 2 + 2 * 0.25 ** 2) + L40["a"] * 2 * 1.25 ** 2
VSEC_AREA = 2 * L30["a"] + T30["a"]
VSEC_I = 2 * L30["a"] * 0.48 ** 2
BEARER_AREA = 2 * 2 * (BEARER_X * BEARER_H + BEARER_X * (BEARER_Z1 - BEARER_Z0) + BEARER_H * (BEARER_Z1 - BEARER_Z0))
RACK_AREA = 2.52
STEEL_REGION = 3.9
PUTTY_REGION = PUTTY_AREA
GLASS_REGION = GLASS_AREA

MATERIALS = [
    {"id": "sheet-glass", "title": T("Drawn sheet glass 4 mm, single glazing, dusty and scratched", "Gezogenes Fensterglas 4 mm, Einfachverglasung, verstaubt und verkratzt"), "emissivity": 0.84, "solarAbsorptivity": 0.12, "densityKgM3": RHO_GL, "conductivityWmK": 1.0, "specificHeatJKgK": 750, "elasticModulusPa": 70e9, "strengthPa": 45e6, "source": "literature", "reference": "en-572-1"},
    {"id": "rusted-window-steel", "title": T("Rolled window steel (about St 37) with remnants of oil paint and a rust film", "Gewalzter Fensterstahl (etwa St 37) mit Ölfarbresten und Rostfilm"), "emissivity": 0.85, "solarAbsorptivity": 0.78, "densityKgM3": RHO_ST, "conductivityWmK": 50, "specificHeatJKgK": 450, "elasticModulusPa": 210e9, "strengthPa": 235e6, "source": "authored-estimate", "reference": "en-10025-2"},
    {"id": "linseed-putty", "title": T("Linseed oil putty, hardened, cracked and partly fallen out", "Leinölkitt, ausgehärtet, gerissen und teilweise ausgebrochen"), "emissivity": 0.9, "solarAbsorptivity": 0.6, "densityKgM3": RHO_PUTTY, "conductivityWmK": 0.7, "specificHeatJKgK": 1000, "source": "authored-estimate"},
    {"id": "rack-steel", "title": T("Painted hollow sections S235 of the window rack", "Lackierte Hohlprofile S235 des Fensterbocks"), "emissivity": 0.9, "solarAbsorptivity": 0.65, "densityKgM3": RHO_ST, "conductivityWmK": 50, "specificHeatJKgK": 450, "elasticModulusPa": 210e9, "strengthPa": 235e6, "source": "literature", "reference": "en-10025-2"},
    {"id": "bearer-softwood", "title": T("Weathered softwood squared timber", "Verwittertes Nadelholz-Kantholz"), "emissivity": 0.9, "solarAbsorptivity": 0.7, "densityKgM3": 450, "conductivityWmK": 0.13, "specificHeatJKgK": 1600, "source": "literature", "reference": "en-iso-10456"},
]

REFERENCES = [
    {"id": "din-1024", "citation": "DIN 1024:1982-03 Hot rolled round-edged T-bars (successor DIN EN 10055:1995): T 30: 30 x 30 x 4 mm, 2.26 cm2, 1.77 kg/m; T 35: 35 x 35 x 4.5 mm, 2.97 cm2, 2.33 kg/m, root radius equal to the web thickness."},
    {"id": "din-1028", "citation": "DIN 1028:1994-03 Hot rolled equal-leg round-edged angles (successor DIN EN 10056-1:1998): L 30 x 30 x 4: 2.27 cm2, 1.78 kg/m; L 40 x 40 x 5: 3.79 cm2, 2.97 kg/m."},
    {"id": "en-572-1", "citation": "EN 572-1:2012+A1:2016 Glass in building, basic soda-lime silicate glass products, part 1: definitions and general physical and mechanical properties (density 2500 kg/m3, Young's modulus 70 GPa, characteristic bending strength 45 N/mm2)."},
    {"id": "en-673", "citation": "EN 673:2011 Glass in building, determination of thermal transmittance (U value), calculation method: corrected emissivity of uncoated soda-lime glass 0.837; R_si 0.13 and R_se 0.04 m2K/W."},
    {"id": "en-iso-10456", "citation": "EN ISO 10456:2007 Building materials and products, hygrothermal properties, Table 3 (soda-lime glass 1.0 W/mK, 750 J/kgK; steel 50 W/mK, 450 J/kgK, 7800 kg/m3; softwood 450 kg/m3, 0.13 W/mK, 1600 J/kgK)."},
    {"id": "en-10025-2", "citation": "EN 10025-2:2019 Hot rolled products of structural steels, non-alloy structural steels (S235, the former St 37: yield strength 235 MPa, E = 210 GPa)."},
    {"id": "en-1991-1-4", "citation": "EN 1991-1-4:2005 Eurocode 1, Part 1-4 wind actions, Table 7.1 external pressure coefficients of vertical walls (cpe,10 zone D +0.8, zone A -1.2)."},
    {"id": "din-en-1991-1-4-na", "citation": "DIN EN 1991-1-4/NA:2010-12 German National Annex, Table NA.B.3: wind zone 2, inland, building height up to 10 m, peak velocity pressure qp = 0.65 kN/m2."},
    {"id": "ashrae-fundamentals", "citation": "ASHRAE Handbook Fundamentals (2021), Chapter 33 physical properties of materials: emissivity and solar absorptance of building surfaces (oxidised and painted steel 0.8 to 0.9; typical rounded values, not table look-ups)."},
    {"id": "historic-england-windows", "citation": "Historic England (2017): Traditional Windows, their care, repair and upgrading. Swindon: Historic England (metal windows of hot-rolled steel sections, putty glazing, fixing lugs built into the masonry, pivoted ventilators)."},
    {"id": "din-1356-1", "citation": "DIN 1356-1:1995 Building drawings, part 1: types of drawings, contents and basic principles of presentation (scales, line groups)."},
]

BONES = [
    {"id": "rack", "parent": None, "title": T("L-shaped window rack of the component exchange, hollow sections S235 (yard equipment, stays on the ground; about 45 kg, not counted in the component mass)", "L-förmiger Fensterbock der Bauteilbörse, Hohlprofile S235 (Hofausrüstung, bleibt am Boden; etwa 45 kg, nicht in der Bauteilmasse gezählt)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": W_, "joint": {"type": "fixed"}},
    {"id": "bearer-a", "parent": "rack", "title": T("Squared-timber bearer on the left runner (stays on the rack)", "Kantholzauflager auf der linken Kufe (bleibt auf dem Bock)"), "x": r(XT[0] - BEARER_X / 2), "y": RUN_H, "angleDeg": 0, "lengthM": BEARER_X, "joint": {"type": "fixed"}},
    {"id": "bearer-b", "parent": "rack", "title": T("Squared-timber bearer on the right runner (stays on the rack)", "Kantholzauflager auf der rechten Kufe (bleibt auf dem Bock)"), "x": r(XT[1] - BEARER_X / 2), "y": RUN_H, "angleDeg": 0, "lengthM": BEARER_X, "joint": {"type": "fixed"}},
    {"id": "travel", "parent": "rack", "title": T("Travel carrier (massless, moves the window from the rack to the wall opening)", "Fahrträger (masselos, bewegt das Fenster vom Bock zur Maueröffnung)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": TRAVEL}},
    {"id": "hoist", "parent": "travel", "title": T("Sling carrier of the hoist (massless, lifts and lowers the window)", "Anschlagträger des Hebezeugs (masselos, hebt und senkt das Fenster)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 90, "minM": -HB, "maxM": 1.5}},
    {"id": "pivot", "parent": "hoist", "title": T("Tilt axis along the inner bottom edge of the frame (lean against the rack posts, out of plumb when hanging)", "Kippachse entlang der inneren Unterkante des Rahmens (Anlehnen an die Bockpfosten, Schiefhang beim Heben)"), "x": 0, "y": HB, "z": Z_IN, "angleDeg": 0, "lengthM": 0, "joint": {"type": "revolute", "minDeg": 0, "maxDeg": 0, "twistMinDeg": -LEAN, "twistMaxDeg": 1.0}},
    {"id": "window", "parent": "pivot", "title": T("Fixed light: frame of L 40 x 40 x 5 and glazing bars T 35 with 4 mm sheet glass (bone in the plane of its centre of mass)", "Festverglasung: Rahmen aus L 40 x 40 x 5 und Sprossen T 35 mit 4 mm Fensterglas (Knochen in der Ebene ihres Schwerpunkts)"), "x": 0, "y": PY0, "z": r(ZC - Z_IN), "angleDeg": 0, "lengthM": W_, "joint": {"type": "fixed"}, "mass": {"kg": r(MASS_WIN, 2), "comX": r(WX, 4), "comY": r(WY - PY0, 4), "distribution": "uniform", "source": "authored-estimate", "reference": "din-1024"}, "section": {"areaM2": r(SEC_AREA, 6), "secondMomentM4": r(SEC_I, 6), "extremeFibreM": 1.25, "material": "rusted-window-steel", "title": T("Sill and head angle L 40 x 40 x 5 and four transoms T 35 acting together across the height", "Sohl- und Sturzwinkel L 40 x 40 x 5 und vier Quersprossen T 35 gemeinsam über die Höhe")}},
    {"id": "vent", "parent": "window", "title": T("Centre-pivot vent 0.98 x 0.98 m of L 30 x 30 x 4 with a cross of T 30 and four panes; the top swings inwards", "Schwingflügel 0,98 x 0,98 m aus L 30 x 30 x 4 mit Sprossenkreuz T 30 und vier Scheiben; die Oberkante schwingt nach innen"), "x": VX0, "y": v(PY), "z": r(ZP - ZC), "angleDeg": 0, "lengthM": r(VX1 - VX0), "joint": {"type": "revolute", "minDeg": 0, "maxDeg": 0, "twistMinDeg": -35, "twistMaxDeg": 0}, "mass": {"kg": r(MASS_VENT, 2), "comX": va(VCX), "comY": vb(VCY), "distribution": "uniform", "source": "authored-estimate", "reference": "din-1028"}, "section": {"areaM2": r(VSEC_AREA, 6), "secondMomentM4": r(VSEC_I, 6), "extremeFibreM": 0.492, "material": "rusted-window-steel", "title": T("Top and bottom rail L 30 x 30 x 4 and the pivot bar T 30", "Ober- und Unterschenkel L 30 x 30 x 4 und die Drehsprosse T 30")}},
    {"id": "latch", "parent": "vent", "title": T("Turn latch on the bottom rail of the vent: hangs behind the transom when shut, turned level to release", "Vorreiber am unteren Flügelschenkel: hängt geschlossen hinter der Quersprosse, zum Öffnen waagerecht gedreht"), "x": va(1.0), "y": vb(LATCH_PY), "z": vc((LATCH_Z0 + LATCH_Z1) / 2), "angleDeg": -90, "lengthM": LATCH_LEN, "joint": {"type": "revolute", "minDeg": 0, "maxDeg": 90}, "mass": {"kg": r(MASS_LATCH, 3), "comX": 0.035, "comY": 0, "distribution": "point", "source": "authored-estimate"}},
]

ANCHORS = [
    {"id": "bearer-contact-a", "bone": "window", "x": XT[0], "y": v(0.0), "z": w(0.0), "kind": "contact", "title": T("Sill angle on the left bearer", "Sohlwinkel auf dem linken Kantholz"), "support": "contact", "normalDeg": 90, "footprintLengthM": BEARER_X, "footprintWidthM": 0.04, "frictionCoefficient": 0.5},
    {"id": "bearer-contact-b", "bone": "window", "x": XT[1], "y": v(0.0), "z": w(0.0), "kind": "contact", "title": T("Sill angle on the right bearer", "Sohlwinkel auf dem rechten Kantholz"), "support": "contact", "normalDeg": 90, "footprintLengthM": BEARER_X, "footprintWidthM": 0.04, "frictionCoefficient": 0.5},
    {"id": "rack-lean-a", "bone": "window", "x": XT[0], "y": v(1.85), "z": w(Z_IN), "kind": "contact", "title": T("Room side of the frame leaning on the left rack post", "Raumseite des Rahmens am linken Bockpfosten angelehnt"), "support": "contact", "normalDeg": 90, "tiltDeg": r(-(90 - LEAN), 3), "footprintLengthM": POST, "footprintWidthM": 0.035, "frictionCoefficient": 0.4},
    {"id": "rack-lean-b", "bone": "window", "x": XT[1], "y": v(1.85), "z": w(Z_IN), "kind": "contact", "title": T("Room side of the frame leaning on the right rack post", "Raumseite des Rahmens am rechten Bockpfosten angelehnt"), "support": "contact", "normalDeg": 90, "tiltDeg": r(-(90 - LEAN), 3), "footprintLengthM": POST, "footprintWidthM": 0.035, "frictionCoefficient": 0.4},
    {"id": "clamp-a", "bone": "window", "x": 0.5, "y": v(H), "z": w(ZCL), "kind": "support", "title": T("Left screw clamp on the head angle, on the two-leg sling", "Linke Schraubklemme am Sturzwinkel, am Zweistranggehänge"), "support": "pin"},
    {"id": "clamp-b", "bone": "window", "x": 1.5, "y": v(H), "z": w(ZCL), "kind": "support", "title": T("Right screw clamp on the head angle, on the two-leg sling", "Rechte Schraubklemme am Sturzwinkel, am Zweistranggehänge"), "support": "pin"},
    {"id": "sill-bed-a", "bone": "window", "x": 0.5, "y": v(0.0), "z": w(ZCL), "kind": "contact", "title": T("Mortar bed under the left half of the sill angle", "Mörtelbett unter der linken Hälfte des Sohlwinkels"), "support": "contact", "normalDeg": 90, "footprintLengthM": 1.0, "footprintWidthM": 0.04, "frictionCoefficient": 0.6},
    {"id": "sill-bed-b", "bone": "window", "x": 1.5, "y": v(0.0), "z": w(ZCL), "kind": "contact", "title": T("Mortar bed under the right half of the sill angle", "Mörtelbett unter der rechten Hälfte des Sohlwinkels"), "support": "contact", "normalDeg": 90, "footprintLengthM": 1.0, "footprintWidthM": 0.04, "frictionCoefficient": 0.6},
    {"id": "lug-tie-a", "bone": "window", "x": r(-LUG_L / 2), "y": v(LUG_Y[2]), "z": w((LUG_Z0 + LUG_Z1) / 2), "kind": "support", "title": T("Upper left wall lug in its mortar joint (holds the frame across the wall)", "Obere linke Mauerpratze in ihrer Mörtelfuge (hält den Rahmen quer zur Wand)"), "support": "roller", "normalDeg": 90, "tiltDeg": 90},
    {"id": "lug-tie-b", "bone": "window", "x": r(W_ + LUG_L / 2), "y": v(LUG_Y[2]), "z": w((LUG_Z0 + LUG_Z1) / 2), "kind": "support", "title": T("Upper right wall lug in its mortar joint (holds the frame across the wall)", "Obere rechte Mauerpratze in ihrer Mörtelfuge (hält den Rahmen quer zur Wand)"), "support": "roller", "normalDeg": 90, "tiltDeg": 90},
    {"id": "wind-resultant-a", "bone": "window", "x": 0.5, "y": v(H / 2), "z": w(Z_OUT), "kind": "load", "title": T("Wind resultant on the left half of the glazing", "Windresultierende auf der linken Hälfte der Verglasung")},
    {"id": "wind-resultant-b", "bone": "window", "x": 1.5, "y": v(H / 2), "z": w(Z_OUT), "kind": "load", "title": T("Wind resultant on the right half of the glazing", "Windresultierende auf der rechten Hälfte der Verglasung")},
]


def binding(**over):
    """🌡️ The thermal binding of a pose: every region with its yard default, overrides by region id."""
    base = {
        "glass-panes": {"exposedFraction": 1, "sunlitFraction": 0.35},
        "steel-bars": {"exposedFraction": 1, "sunlitFraction": 0.3},
        "putty-remnants": {"exposedFraction": 1, "sunlitFraction": 0.5},
        "rack-frame": {"exposedFraction": 1, "sunlitFraction": 0.3},
        "bearer-timber": {"exposedFraction": 0.7, "sunlitFraction": 0.1},
    }
    for key, value in over.items():
        base[key.replace("_", "-")] = value
    return {"regions": base, "emitters": {}}


REINSTALLED_THERMAL = dict(
    glass_panes={"exposedFraction": 0.5, "sunlitFraction": 0.45, "contact": {"fraction": 0.5, "tempC": 20}},
    steel_bars={"exposedFraction": 0.4, "sunlitFraction": 0.3, "contact": {"fraction": 0.55, "tempC": 20}},
    putty_remnants={"exposedFraction": 1, "sunlitFraction": 0.6},
)
WIND_P = QP * CPE_D * W_ * H / 2
WIND_S = QP * CPE_A * W_ * H / 2
STORED_BONES = {"pivot": {"twistDeg": -LEAN}}
LIFTED_BONES = {"hoist": {"dy": LIFT}, "pivot": {"twistDeg": r(HANG, 3)}}
REINSTALLED_BONES = {"travel": {"dx": TRAVEL}, "hoist": {"dy": -HB}}
OPEN_BONES = {"travel": {"dx": TRAVEL}, "hoist": {"dy": -HB}, "vent": {"twistDeg": -VENT_OPEN}, "latch": {"angleDeg": 90}}
REINSTALLED_CONTACTS = ["sill-bed-a", "sill-bed-b", "lug-tie-a", "lug-tie-b"]


def wind(id_, title, anchor, f):
    """🌬️ One wind resultant across the wall."""
    return {"id": id_, "kind": "wind", "title": title, "anchor": anchor, "fxN": 0, "fyN": 0, "fzN": r(f, 1), "source": "literature", "reference": "en-1991-1-4"}


POSES = [
    {"id": "stored", "title": T("Stored in the window rack", "Im Fensterbock gelagert"), "description": T(f"The dismantled window stands with its sill angle on two squared-timber bearers on the runners of the L-shaped rack and leans {LEAN:.0f} degrees with its room side against the two posts, putty side outwards, vent latched, as the component exchange keeps it.", f"Das ausgebaute Fenster steht mit seinem Sohlwinkel auf zwei Kanthölzern auf den Kufen des L-förmigen Bocks und lehnt sich um {LEAN:.0f} Grad mit seiner Raumseite an die beiden Pfosten, die Kittseite nach außen, der Flügel verriegelt, so wie die Bauteilbörse es lagert."), "bones": STORED_BONES, "ground": "authored", "contacts": ["bearer-contact-a", "bearer-contact-b", "rack-lean-a", "rack-lean-b"], "thermal": binding(), "loads": []},
    {"id": "lifted", "title": T("Lifted on two clamps", "An zwei Klemmen angehoben"), "description": T(f"A two-leg sling with two screw clamps on the head angle hangs the {MASS:.0f} kg window {LIFT:.1f} m above the bearers; it hangs {abs(HANG):.1f} degrees out of plumb until its centre of mass is below the clamps. Rack and bearers stay on the ground.", f"Ein Zweistranggehänge mit zwei Schraubklemmen am Sturzwinkel hängt das {MASS:.0f} kg schwere Fenster {LIFT:.1f} m über die Kanthölzer; es hängt {abs(HANG):.1f} Grad schief, bis sein Schwerpunkt unter den Klemmen liegt. Bock und Kanthölzer bleiben am Boden."), "bones": LIFTED_BONES, "ground": "authored", "contacts": ["clamp-a", "clamp-b"], "thermal": binding(), "loads": []},
    {"id": "reinstalled", "title": T("Reinstalled in a masonry opening", "In eine Maueröffnung wieder eingebaut"), "description": T(f"The window is set {TRAVEL} m along the yard plumb on a mortar bed in its new masonry opening; the wall lugs are bedded in the joints of the reveal, the vent is shut. The room behind it is at 20 degC.", f"Das Fenster ist {TRAVEL} m weiter lotrecht auf ein Mörtelbett in seine neue Maueröffnung gesetzt; die Mauerpratzen sind in die Fugen der Leibung eingemörtelt, der Flügel ist geschlossen. Der Raum dahinter hat 20 °C."), "bones": REINSTALLED_BONES, "ground": "authored", "contacts": REINSTALLED_CONTACTS, "thermal": binding(**REINSTALLED_THERMAL), "loads": []},
    {"id": "reinstalled-vent-open", "title": T("Reinstalled with the vent open", "Wieder eingebaut mit offenem Flügel"), "description": T(f"The latch is turned level and the centre-pivot vent is swung {VENT_OPEN:.0f} degrees about its horizontal axis: the top comes into the room, the bottom goes out, so that rain runs off outside while warm air leaves at the top.", f"Der Vorreiber ist waagerecht gedreht und der Schwingflügel um {VENT_OPEN:.0f} Grad um seine waagerechte Achse geschwenkt: die Oberkante kommt in den Raum, die Unterkante geht nach außen, sodass Regen außen abläuft und warme Luft oben entweicht."), "bones": OPEN_BONES, "ground": "authored", "contacts": REINSTALLED_CONTACTS, "thermal": binding(**REINSTALLED_THERMAL), "loads": []},
    {"id": "reinstalled-wind-pressure", "title": T("Reinstalled under wind pressure", "Wieder eingebaut unter Winddruck"), "description": T(f"Wind pressure {QP * CPE_D / 1000:.2f} kN/m2 (qp {QP / 1000:.2f} kN/m2, cpe +0.8) on the 2.0 x 2.5 m glazing; the panes pass it to the glazing bars, the bars to the frame, the frame to the mortar bed and the wall lugs.", f"Winddruck {QP * CPE_D / 1000:.2f} kN/m2 (qp {QP / 1000:.2f} kN/m2, cpe +0,8) auf die Verglasung 2,0 x 2,5 m; die Scheiben geben ihn an die Sprossen ab, die Sprossen an den Rahmen, der Rahmen an Mörtelbett und Mauerpratzen."), "bones": REINSTALLED_BONES, "ground": "authored", "contacts": REINSTALLED_CONTACTS, "thermal": binding(**REINSTALLED_THERMAL), "loads": [
        wind("wind-pressure-a", T(f"Wind pressure on the left half, {WIND_P / 1000:.2f} kN", f"Winddruck auf die linke Hälfte, {WIND_P / 1000:.2f} kN"), "wind-resultant-a", WIND_P),
        wind("wind-pressure-b", T(f"Wind pressure on the right half, {WIND_P / 1000:.2f} kN", f"Winddruck auf die rechte Hälfte, {WIND_P / 1000:.2f} kN"), "wind-resultant-b", WIND_P)]},
    {"id": "reinstalled-wind-suction", "title": T("Reinstalled under wind suction at the building edge", "Wieder eingebaut unter Windsog an der Gebäudeecke"), "description": T(f"Wind suction {-QP * CPE_A / 1000:.2f} kN/m2 (cpe -1.2, edge zone A) pulls the glazing outwards against the putty; the wall lugs and the friction of the bed hold the frame.", f"Windsog {-QP * CPE_A / 1000:.2f} kN/m2 (cpe -1,2, Randbereich A) zieht die Verglasung nach außen gegen den Kitt; Mauerpratzen und Reibung des Betts halten den Rahmen."), "bones": REINSTALLED_BONES, "ground": "authored", "contacts": REINSTALLED_CONTACTS, "thermal": binding(**REINSTALLED_THERMAL), "loads": [
        wind("wind-suction-a", T(f"Wind suction on the left half, {-WIND_S / 1000:.2f} kN", f"Windsog auf die linke Hälfte, {-WIND_S / 1000:.2f} kN"), "wind-resultant-a", WIND_S),
        wind("wind-suction-b", T(f"Wind suction on the right half, {-WIND_S / 1000:.2f} kN", f"Windsog auf die rechte Hälfte, {-WIND_S / 1000:.2f} kN"), "wind-resultant-b", WIND_S)]},
]

CLIPS = [
    {"id": "lift", "title": T("Lift out of the rack", "Aus dem Bock heben"), "description": T(f"The hoist takes the load at the two clamps, pulls the window upright off the rack posts while its sill still rests on the bearers, lets it settle {abs(HANG):.1f} degrees out of plumb as it leaves them and lifts it {LIFT:.1f} m; rack and bearers stay where they are.", f"Das Hebezeug nimmt die Last an den beiden Klemmen auf, zieht das Fenster von den Bockpfosten aufrecht, während seine Sohle noch auf den Kanthölzern ruht, lässt es beim Abheben {abs(HANG):.1f} Grad schief einpendeln und hebt es {LIFT:.1f} m an; Bock und Kanthölzer bleiben stehen."), "durationS": 8, "fps": 25, "loop": False, "rootMotion": "none", "keys": [
        {"t": 0, "pose": "stored", "ease": "smooth"},
        {"t": 2.5, "pose": "stored", "ease": "smooth", "bones": {"pivot": {"twistDeg": 0}}},
        {"t": 3.5, "pose": "lifted", "ease": "smooth", "bones": {"hoist": {"dy": 0.05}}},
        {"t": 8, "pose": "lifted", "ease": "smooth"}],
        "contacts": [{"anchor": "bearer-contact-a", "fromS": 0, "toS": 3.5}, {"anchor": "bearer-contact-b", "fromS": 0, "toS": 3.5}, {"anchor": "rack-lean-a", "fromS": 0, "toS": 1}, {"anchor": "rack-lean-b", "fromS": 0, "toS": 1}, {"anchor": "clamp-a", "fromS": 1, "toS": 8}, {"anchor": "clamp-b", "fromS": 1, "toS": 8}],
        "phases": [{"id": "upright", "fromS": 0, "toS": 2.5, "title": T("Pull upright", "Aufrichten")}, {"id": "lift-off", "fromS": 2.5, "toS": 3.5, "title": T("Lift off the bearers", "Von den Kanthölzern abheben")}, {"id": "hoist", "fromS": 3.5, "toS": 8, "title": T("Hoist", "Heben")}],
        "events": [{"t": 1, "kind": "contact-off", "title": T("Frame leaves the rack posts", "Rahmen verlässt die Bockpfosten"), "target": "rack-lean-a"}, {"t": 3.5, "kind": "contact-off", "title": T("Sill leaves the bearers", "Sohle verlässt die Kanthölzer"), "target": "bearer-contact-a"}], "tracks": []},
    {"id": "vent-cycle", "title": T("Open and shut the pivot vent", "Schwingflügel öffnen und schließen"), "description": T(f"In the reinstalled window the latch is turned level, the vent swings {VENT_OPEN:.0f} degrees about its centre axis, stays open, swings back and is latched again.", f"Im wieder eingebauten Fenster wird der Vorreiber waagerecht gedreht, der Flügel schwenkt {VENT_OPEN:.0f} Grad um seine Mittelachse, bleibt offen, schwenkt zurück und wird wieder verriegelt."), "durationS": 10, "fps": 25, "loop": True, "rootMotion": "none", "keys": [
        {"t": 0, "pose": "reinstalled", "ease": "smooth"},
        {"t": 1.5, "pose": "reinstalled", "ease": "smooth", "bones": {"latch": {"angleDeg": 90}}},
        {"t": 4, "pose": "reinstalled-vent-open", "ease": "smooth"},
        {"t": 6, "pose": "reinstalled-vent-open", "ease": "smooth"},
        {"t": 8.5, "pose": "reinstalled", "ease": "smooth", "bones": {"latch": {"angleDeg": 90}}},
        {"t": 10, "pose": "reinstalled", "ease": "smooth"}],
        "contacts": [{"anchor": a, "fromS": 0, "toS": 10} for a in REINSTALLED_CONTACTS],
        "phases": [{"id": "unlatch", "fromS": 0, "toS": 1.5, "title": T("Unlatch", "Entriegeln")}, {"id": "open", "fromS": 1.5, "toS": 4, "title": T("Swing open", "Aufschwenken")}, {"id": "air", "fromS": 4, "toS": 6, "title": T("Ventilate", "Lüften")}, {"id": "shut", "fromS": 6, "toS": 8.5, "title": T("Swing shut", "Zuschwenken")}, {"id": "latch", "fromS": 8.5, "toS": 10, "title": T("Latch", "Verriegeln")}],
        "events": [{"t": 1.5, "kind": "motion", "title": T("Latch released", "Vorreiber gelöst")}, {"t": 4, "kind": "motion", "title": T("Vent fully open", "Flügel ganz offen")}, {"t": 8.5, "kind": "motion", "title": T("Vent shut", "Flügel geschlossen")}], "tracks": []},
    {"id": "wind-gust", "title": T("Wind suction gust on the reinstalled window", "Windsogböe am wieder eingebauten Fenster"), "description": T("The suction at the building edge rises to its design value and falls again; the wall lugs take the outward pull.", "Der Sog an der Gebäudeecke steigt auf seinen Bemessungswert und fällt wieder; die Mauerpratzen nehmen den Zug nach außen auf."), "durationS": 6, "fps": 25, "loop": False, "rootMotion": "none", "keys": [{"t": 0, "pose": "reinstalled-wind-suction", "ease": "smooth"}, {"t": 6, "pose": "reinstalled-wind-suction", "ease": "smooth"}],
        "contacts": [{"anchor": a, "fromS": 0, "toS": 6} for a in REINSTALLED_CONTACTS],
        "phases": [{"id": "gust", "fromS": 0, "toS": 6, "title": T("Gust", "Böe")}], "events": [{"t": 3, "kind": "load-on", "title": T("Peak suction", "Sogspitze")}],
        "tracks": [{"target": "load:wind-suction-a", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 3, "v": 1}, {"t": 6, "v": 0}]}, {"target": "load:wind-suction-b", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 3, "v": 1}, {"t": 6, "v": 0}]}]},
]

U_GLASS = 1 / (0.13 + GLASS_T / 1.0 + 0.04)


def region(id_, title, kind, material, a, length, capacity, source="authored-estimate", reference=None, sky=0.5):
    """🧾️ One passive thermal region."""
    out = {"id": id_, "title": title, "kind": kind, "model": "passive", "material": material, "areaM2": r(a, 3), "characteristicLengthM": length, "geometry": "vertical-plate", "skyViewFactor": sky, "layers": [], "heatCapacityJM2K": r(capacity, 0), "source": source}
    if reference:
        out["reference"] = reference
    return out


REGIONS = [
    region("glass-panes", T("Eighteen panes of 4 mm sheet glass, both faces", "Achtzehn Scheiben aus 4 mm Fensterglas, beide Seiten"), "glazing", "sheet-glass", GLASS_REGION, PANE, GLASS_T / 2 * RHO_GL * 750, "authored-estimate", "en-iso-10456"),
    region("steel-bars", T("Frame, glazing bars, vent, wall lugs and latch of rolled steel with paint remnants and rust", "Rahmen, Sprossen, Flügel, Mauerpratzen und Vorreiber aus Walzstahl mit Farbresten und Rost"), "surface", "rusted-window-steel", STEEL_REGION, T35["b"], T35["t"] / 2 * RHO_ST * 450, "authored-estimate", "en-iso-10456"),
    region("putty-remnants", T("Remaining fillets of hardened linseed oil putty on the outside of the panes", "Verbliebene Kittfasen aus ausgehärtetem Leinölkitt auf der Außenseite der Scheiben"), "surface", "linseed-putty", PUTTY_REGION, PUTTY, PUTTY_SEC / PUTTY_PERI * RHO_PUTTY * 1000),
    region("rack-frame", T("Painted hollow sections of the window rack", "Lackierte Hohlprofile des Fensterbocks"), "surface", "rack-steel", RACK_AREA, POST, 0.003 * RHO_ST * 450, "authored-estimate", "en-iso-10456"),
    region("bearer-timber", T("Squared-timber bearers", "Kanthölzer"), "surface", "bearer-softwood", BEARER_AREA, BEARER_H, 0.02 * 450 * 1600, "authored-estimate", "en-iso-10456", 0.4),
]
REGIONS[4]["geometry"] = "horizontal-plate-up"

THERMAL = {
    "environment": {"airTempC": 15, "meanRadiantTempC": 15, "skyTempC": 2, "groundTempC": 14, "relativeHumidity": 0.65, "windMS": 2, "windDirectionDeg": 90, "solarWM2": 600, "diffuseFraction": 0.25, "pressurePa": 101325},
    "passengers": [], "operating": [], "regions": REGIONS, "emitters": [],
    "assumptions": [
        T("Reference case: a mild sunny day in the yard, air 15 degC, sky 2 degC, wind 2 m/s, sun 600 W/m2; all values are authored estimates. The window is a passive element: it draws no power and releases no heat.", "Referenzfall: ein milder sonniger Tag auf dem Hof, Luft 15 °C, Himmel 2 °C, Wind 2 m/s, Sonne 600 W/m2; alle Werte sind Schätzwerte. Das Fenster ist ein passives Bauteil: es nimmt keine Leistung auf und gibt keine Wärme ab."),
        T(f"Single glazing of 4 mm sheet glass has U = {U_GLASS:.1f} W/(m2 K) over R_si + d/lambda + R_se (EN 673); the steel bars are unbroken thermal bridges at about the same value. Every region is a single layer; `areaM2` is the whole outer surface of the parts (both faces of the glass, all faces of the rolled sections).", f"Die Einfachverglasung aus 4 mm Fensterglas hat U = {U_GLASS:.1f} W/(m2 K) aus R_si + d/lambda + R_se (EN 673); die Stahlsprossen sind ungetrennte Wärmebrücken mit etwa demselben Wert. Jede Region ist einschichtig; `areaM2` ist die gesamte äußere Oberfläche der Teile (beide Seiten des Glases, alle Flächen der Walzprofile)."),
        T("Dusty old glass absorbs 0.12 of the sun (clean 4 mm float about 0.08), rusted steel with dark paint remnants 0.78 (new primed steel about 0.6), grey hardened putty 0.6; heat is stored through half the thickness of glass and web because both faces exchange.", "Verstaubtes altes Glas absorbiert 0,12 der Sonne (sauberes 4-mm-Floatglas etwa 0,08), angerosteter Stahl mit dunklen Farbresten 0,78 (neuer grundierter Stahl etwa 0,6), grauer ausgehärteter Kitt 0,6; Wärme wird über die halbe Dicke von Glas und Steg gespeichert, weil beide Seiten austauschen."),
        T("In the reinstalled poses half of the glass area (the room face) is bound as a contact with the 20 degC room air, the steel faces the room with a little more than half of its surface and sits with the frame edge and the lugs in the masonry; the putty lies outside. Rack and bearers stay in the yard.", "In den Einbauposen ist die Hälfte der Glasfläche (die Raumseite) als Kontakt mit der 20 °C warmen Raumluft gebunden, der Stahl liegt mit etwas mehr als der Hälfte seiner Oberfläche raumseitig und sitzt mit Rahmenkante und Pratzen im Mauerwerk; der Kitt liegt außen. Bock und Kanthölzer bleiben auf dem Hof."),
    ],
}

STRUCTURE = {"gravityMS2": 9.81, "dynamics": "quasi-static", "supports": [], "clinical": False, "assumptions": [
    T(f"Each pose names its own supports as contacts: stored, the sill angle on the two bearers (friction 0.5) and the room side against the two rack posts (unilateral, normal {LEAN:.0f} degrees off the horizontal); lifted, two screw clamps on the head angle as pins of a two-leg sling; reinstalled, the mortar bed in two halves (friction 0.6) and the two upper wall lugs that hold the frame across the wall.", f"Jede Pose nennt ihre eigenen Auflager als Kontakte: gelagert der Sohlwinkel auf den beiden Kanthölzern (Reibung 0,5) und die Raumseite an den beiden Bockpfosten (einseitig, Normale {LEAN:.0f} Grad gegen die Waagerechte); angehoben zwei Schraubklemmen am Sturzwinkel als Gelenke eines Zweistranggehänges; wieder eingebaut das Mörtelbett in zwei Hälften (Reibung 0,6) und die beiden oberen Mauerpratzen, die den Rahmen quer zur Wand halten."),
    T("The rack and the bearers are yard equipment, not part of the reclaimed component: they carry no segment mass and every pose shows the load path of the window alone. The rack weighs about 45 kg, each bearer about 0.7 kg.", "Bock und Kanthölzer sind Hofausrüstung, nicht Teil des gebrauchten Bauteils: sie tragen keine Segmentmasse, und jede Pose zeigt den Lastpfad des Fensters allein. Der Bock wiegt etwa 45 kg, jedes Kantholz etwa 0,7 kg."),
    T(f"Mass {MASS:.1f} kg from section x density: fixed light {MASS_WIN:.1f} kg (frame L 40 x 40 x 5, glazing bars T 35, fourteen panes of 4 mm glass at 2500 kg/m3, putty, six lugs), vent {MASS_VENT:.1f} kg (L 30 x 30 x 4, T 30, four panes), latch {MASS_LATCH:.2f} kg; steel 7850 kg/m3. The vent is balanced about its pivot axis.", f"Masse {MASS:.1f} kg aus Querschnitt x Dichte: Festverglasung {MASS_WIN:.1f} kg (Rahmen L 40 x 40 x 5, Sprossen T 35, vierzehn Scheiben aus 4 mm Glas mit 2500 kg/m3, Kitt, sechs Pratzen), Flügel {MASS_VENT:.1f} kg (L 30 x 30 x 4, T 30, vier Scheiben), Vorreiber {MASS_LATCH:.2f} kg; Stahl 7850 kg/m3. Der Flügel ist um seine Drehachse ausgewogen."),
    T(f"The member section of the window bone is the cut beside the vent: sill and head angle and the four transoms acting together across the height (A = {SEC_AREA * 1e4:.1f} cm2, I = {SEC_I * 1e8:.0f} cm4 from the parallel-axis terms alone), an upper bound of the frame action of the welded grid; a single T 35 has I = 3.10 cm4 about its own axis and carries the wind over 0.5 m to the crossings. Steel of the period is taken as S235 (E 210 GPa).", f"Der Stabquerschnitt des Fensterknochens ist der Schnitt neben dem Flügel: Sohl- und Sturzwinkel und die vier Quersprossen gemeinsam über die Höhe (A = {SEC_AREA * 1e4:.1f} cm2, I = {SEC_I * 1e8:.0f} cm4 allein aus den Steiner-Anteilen), eine obere Schranke der Rahmenwirkung des verschweißten Gitters; eine einzelne T 35 hat I = 3,10 cm4 um ihre eigene Achse und trägt den Wind über 0,5 m zu den Kreuzungen. Der Stahl der Bauzeit wird als S235 angesetzt (E 210 GPa)."),
    T("Wind on the reinstalled window after EN 1991-1-4 with qp = 0.65 kN/m2 (DIN NA wind zone 2, inland, up to 10 m): pressure cpe +0.8, suction cpe -1.2 at the building edge, each applied as two resultants at mid-height of the two halves of the 5.0 m2 glazing (authored estimate, not a code check).", "Wind auf das wieder eingebaute Fenster nach EN 1991-1-4 mit qp = 0,65 kN/m2 (DIN NA Windzone 2, Binnenland, bis 10 m): Druck cpe +0,8, Sog cpe -1,2 am Gebäuderand, jeweils als zwei Resultierende in halber Höhe der beiden Hälften der 5,0 m2 großen Verglasung (Schätzwert, kein Normnachweis)."),
]}


def shape(id_, bone, role, z, filled, tone, geom, region=None, regions=None, material=None, hatch=None, pen=None, solid=None):
    """✏️ A shape of a representation with its role, order, fill, tone and binding."""
    s = {"id": id_, "bone": bone, "role": role, "z": z, "filled": filled, "tone": tone}
    if region is not None:
        s["region"] = region
    if regions is not None:
        s["regions"] = regions
    if material is not None:
        s["material"] = material
    if hatch is not None:
        s["hatch"] = hatch
    if pen is not None:
        s["penMm"] = pen
    if solid is not None:
        s["solid"] = solid
    s.update(geom)
    return s


def rect(x0, y0, x1, y1):
    """▭️ A rect geometry from two corners."""
    return {"kind": "rect", "x": r(min(x0, x1)), "y": r(min(y0, y1)), "w": r(abs(x1 - x0)), "h": r(abs(y1 - y0))}


def poly(points, closed=True):
    """🔷️ A poly geometry."""
    return {"kind": "poly", "points": [[r(p[0]), r(p[1])] for p in points], "closed": closed}


def path(rings):
    """〰️ A path geometry of closed rings (even-odd)."""
    return {"kind": "path", "d": " ".join("M " + " L ".join(f"{r(p[0])} {r(p[1])}" for p in ring) + " Z" for ring in rings)}


def ext(z0, z1):
    """🌀️ A lateral extruded solid hint between two rest world z positions."""
    return {"kind": "extruded", "sweep": "w", "z0": r(z0), "z1": r(z1)}


def ellipse(cx, cy, rr):
    """⭕️ A circle geometry."""
    return {"kind": "ellipse", "cx": r(cx), "cy": r(cy), "rx": rr, "ry": rr}


def wrect(x0, y0, x1, y1):
    """🪟 A rect in window coordinates as bone-local rect of the window bone."""
    return rect(u(x0), v(y0), u(x1), v(y1))


def vrect(x0, y0, x1, y1):
    """🚪️ A rect in window coordinates as bone-local rect of the vent bone."""
    return rect(va(x0), vb(y0), va(x1), vb(y1))


def solid(id_, bone, material, tone, kind, role="body", **fields):
    """🧊️ A volume solid of a bone in its rest frame."""
    s = {"id": id_, "kind": kind, "bone": bone, "material": material, "role": role, "tone": tone}
    s.update(fields)
    return s


def box(id_, bone, material, tone, size, at, **extra):
    """📦️ A centred box."""
    return solid(id_, bone, material, tone, "box", size=[r(s_) for s_ in size], transform={"translation": [r(a) for a in at]}, **extra)


def bar(id_, bone, frame, material, tone, orient, prof, a0, a1, **extra):
    """🧱 A rolled bar: a (z, t) profile swept along the window height (`v`) or along the sill (`h`)."""
    fu, fv, fw = frame
    if orient == "v":
        return solid(id_, bone, material, tone, "extrude", profile=[[fw(z), fu(t)] for z, t in prof], plane="zx", **{"from": fv(a0), "to": fv(a1)}, **extra)
    return solid(id_, bone, material, tone, "extrude", profile=[[fv(t), fw(z)] for z, t in prof], plane="yz", **{"from": fu(a0), "to": fu(a1)}, **extra)


def plate(id_, bone, frame, material, tone, outer, holes, z0, z1, **extra):
    """🟫️ A plate: an outline with holes in the window plane, extruded across the depth."""
    fu, fv, fw = frame
    fields = {"profile": [[fu(p[0]), fv(p[1])] for p in outer], "plane": "xy", "from": fw(z0), "to": fw(z1)}
    if holes:
        fields["holes"] = [[[fu(p[0]), fv(p[1])] for p in h] for h in holes]
    return solid(id_, bone, material, tone, "extrude", **fields, **extra)


def fillet_h(id_, bone, frame, yb, s, t, x0, x1, zg, **extra):
    """📏 A putty fillet along a horizontal bar: a right triangle of 10 mm legs on the glass and on the web."""
    prof = [(zg, yb + s * t), (zg, yb + s * (t + PUTTY)), (zg - PUTTY, yb + s * t)]
    return bar(id_, bone, frame, "linseed-putty", 0.78, "h", prof, x0, x1, **extra)


def fillet_v(id_, bone, frame, xb, s, t, y0, y1, zg, **extra):
    """📐️ A putty fillet along an upright bar."""
    prof = [(zg, xb + s * t), (zg, xb + s * (t + PUTTY)), (zg - PUTTY, xb + s * t)]
    return bar(id_, bone, frame, "linseed-putty", 0.78, "v", prof, y0, y1, **extra)


def yz_prism(id_, zy_points, x0, x1, tone=0.34, holes=None, repeat=None):
    """🔺️ A rack part: an outline in the (lateral, height) plane extruded along the rack."""
    fields = {"profile": [[r(y), r(z)] for (z, y) in zy_points], "plane": "yz", "from": r(x0), "to": r(x1)}
    if holes:
        fields["holes"] = [[[r(y), r(z)] for (z, y) in h] for h in holes]
    if repeat:
        fields["repeat"] = repeat
    return solid(id_, "rack", "rack-steel", tone, "extrude", **fields)


def ref(id_, of, **label):
    """🔗️ A thermal or structural solid that reuses a body solid of the same scale."""
    s = {"id": id_, "of": of}
    s.update(label)
    return s


ST = {"region": "steel-bars", "material": "rusted-window-steel"}
RK = {"region": "rack-frame", "material": "rack-steel"}
GL = {"region": "glass-panes", "material": "sheet-glass"}
BW = {"region": "bearer-timber", "material": "bearer-softwood"}
STEEL, GLASS = "rusted-window-steel", "sheet-glass"
FULL = rect_pts(0.0, 0.0, W_, H)
VFULL = rect_pts(VX0, VY0, VX1, VY1)
PAIR = {"count": 2, "translation": [r(XT[1] - XT[0]), 0, 0]}
POST_ZY = [(zf(RUN_H), RUN_H), (zf(POST_TOP), POST_TOP), (zr(POST_TOP), POST_TOP), (zr(RUN_H), RUN_H)]
STRUT_ZY = [(STRUT_Z[0], RUN_H), (STRUT_Z[1], RUN_H), (zr(STRUT_Y[1]), STRUT_Y[1]), (zr(STRUT_Y[0]), STRUT_Y[0])]
FRAME_ZY = [(zf(RUN_H), RUN_H), (zf(POST_TOP), POST_TOP), (zr(POST_TOP), POST_TOP), (zr(STRUT_Y[1]), STRUT_Y[1]), (STRUT_Z[1], RUN_H), (STRUT_Z[0], RUN_H), (zr(STRUT_Y[0]), STRUT_Y[0]), (zr(RUN_H), RUN_H)]
TRESTLE_ZY = [(RUN_Z0, 0.0), (RUN_Z1, 0.0), (RUN_Z1, RUN_H), (STRUT_Z[1], RUN_H), (zr(STRUT_Y[1]), STRUT_Y[1]), (zr(POST_TOP), POST_TOP), (zf(POST_TOP), POST_TOP), (zf(RUN_H), RUN_H), (RUN_Z0, RUN_H)]
TRESTLE_HOLE = [(zr(RUN_H + 0.004) + 0.001, RUN_H + 0.004), (STRUT_Z[0] - 0.003, RUN_H + 0.004), (zr(STRUT_Y[0] - 0.02) + 0.001, STRUT_Y[0] - 0.02)]
P5 = 0.075
D5 = P5 / COS
TRESTLE_500_ZY = [(RUN_Z0, 0.0), (RUN_Z1, 0.0), (RUN_Z1, RUN_H), (0.76, RUN_H), (zf(1.56) + D5, 1.56), (zf(POST_TOP) + D5, POST_TOP), (zf(POST_TOP), POST_TOP), (zf(RUN_H), RUN_H), (RUN_Z0, RUN_H)]
TRESTLE_500_HOLE = [(zf(RUN_H + 0.01) + D5 + 0.002, RUN_H + 0.01), (0.67, RUN_H + 0.01), (zf(1.38) + D5 + 0.002, 1.38)]
Z_RAIL_5 = zf(RAIL_TOP - P5 / 2) + D5 / 2
W5_OUT = Z_IN - P5


def bay_holes(band, half):
    """🕳️ The openings of the fixed grid in window coordinates for a frame band and a half bar width: fourteen glazed bays, the empty bay and the vent opening."""
    holes = []
    for j in range(5):
        for i in range(4):
            if (i, j) in VENT_BAYS:
                continue
            x0 = band if i == 0 else 0.5 * i + half
            x1 = W_ - band if i == 3 else 0.5 * (i + 1) - half
            y0 = band if j == 0 else 0.5 * j + half
            y1 = H - band if j == 4 else 0.5 * (j + 1) - half
            holes.append(rect_pts(x0, y0, x1, y1))
    holes.append(rect_pts(0.5 + half, 1.0 + half, 1.5 - half, 2.0 - half))
    return holes


def vent_holes(band, half):
    """🔳️ The four pane openings of the vent in window coordinates."""
    xs = [(VX0 + band, 1.0 - half), (1.0 + half, VX1 - band)]
    ys = [(VY0 + band, PY - half), (PY + half, VY1 - band)]
    return [rect_pts(x0, y0, x1, y1) for (y0, y1) in ys for (x0, x1) in xs]


def lug_outline(sgn, k, length):
    """🐟️ A wall lug in window coordinates: flat 40 x 8 with a fishtail end, the lower left one flame-cut short."""
    x0 = 0.0 if sgn < 0 else W_
    y = LUG_Y[k]
    if length < LUG_L:
        return [(x0, y - 0.02), (x0, y + 0.02), (x0 + sgn * 0.044, y + 0.02), (x0 + sgn * 0.05, y + 0.006), (x0 + sgn * 0.041, y - 0.02)]
    return [(x0, y - 0.02), (x0, y + 0.02), (x0 + sgn * length, y + 0.02), (x0 + sgn * (length - 0.018), y), (x0 + sgn * length, y - 0.02)]


def lug_rect(sgn, k, length):
    """🔩️ The bounding rectangle of a wall lug in window coordinates."""
    x0 = 0.0 if sgn < 0 else W_
    return rect_pts(min(x0, x0 + sgn * length), LUG_Y[k] - LUG_H / 2, max(x0, x0 + sgn * length), LUG_Y[k] + LUG_H / 2)


def bar_rect(orient, c, a0, a1, half, hand=None):
    """➖️ The rectangle a bar covers in the window plane."""
    lo = c - half if hand != "pos" else c - T35["t"] / 2
    hi = c + half if hand != "neg" else c + T35["t"] / 2
    return (lo, a0, hi, a1) if orient == "v" else (a0, lo, a1, hi)


PENS = {
    50: {"body": 0.35, "detail": 0.18, "texture": 0.1, "glazing": 0.13, "ground": 0.5},
    100: {"body": 0.25, "detail": 0.13, "texture": 0.1, "glazing": 0.1, "ground": 0.35},
    200: {"body": 0.18, "detail": 0.1, "texture": None, "glazing": 0.1, "ground": 0.25},
    500: {"body": 0.13, "detail": None, "texture": None, "glazing": 0.1, "ground": 0.18},
}


def rack_elevation_fine():
    """🪜️ The rack seen from the putty side at 1:50 and 1:100: posts, runner ends, mid rail and base tie."""
    out = [shape("top-rail", "rack", "body", 0.2, True, 0.36, rect(XT[0] + POST / 2, RAIL_TOP - POST, XT[1] - POST / 2, RAIL_TOP), **RK),
           shape("base-tie", "rack", "body", 0.3, True, 0.32, rect(XT[0] + RUN_W / 2, 0, XT[1] - RUN_W / 2, POST), **RK)]
    for k, xt in zip("ab", XT):
        out.append(shape(f"post-{k}", "rack", "body", 0.1, True, 0.36, rect(xt - POST / 2, RUN_H, xt + POST / 2, POST_TOP), **RK))
        out.append(shape(f"runner-{k}", "rack", "body", 0.3, True, 0.3, rect(xt - RUN_W / 2, 0, xt + RUN_W / 2, RUN_H), **RK))
    return out


def rack_elevation_coarse(rail, tw=RUN_W):
    """🪧️ The rack seen from the putty side at 1:200 and 1:500: each trestle one upright, the rail and the tie."""
    out = [shape("top-rail", "rack", "body", 0.2, True, 0.34, rect(XT[0] + RUN_W / 2, RAIL_TOP - rail, XT[1] - RUN_W / 2, RAIL_TOP), **RK),
           shape("base-tie", "rack", "body", 0.3, True, 0.32, rect(XT[0] + RUN_W / 2, 0, XT[1] - RUN_W / 2, rail), **RK)]
    for k, xt in zip("ab", XT):
        out.append(shape(f"trestle-{k}", "rack", "body", 0.1, True, 0.34, rect(xt - tw / 2, 0, xt + tw / 2, POST_TOP), **RK))
    return out


def bearers_2d(view, tone=0.55, grain=False):
    """🪵️ The two squared-timber bearers in one view."""
    out = []
    for k, xt in zip("ab", XT):
        g = {"elevation": rect(0, 0, BEARER_X, BEARER_H), "front": rect(BEARER_Z0, RUN_H, BEARER_Z1, HB), "plan": rect(xt - BEARER_X / 2, BEARER_Z0, xt + BEARER_X / 2, BEARER_Z1)}[view]
        out.append(shape(f"bearer-{k}", f"bearer-{k}", "body", 1.5, True, tone, g, **BW))
        if grain:
            out.append(shape(f"bearer-rings-{k}", f"bearer-{k}", "texture", 1.6, False, 0.3, poly([(0.015, 0.02), (0.05, 0.058), (0.085, 0.02)], closed=False), region="bearer-timber"))
    return out


def elevation_50():
    """🖼️ The putty side at 1:50: frame angle, every glazing bar with its web line, fourteen panes and the empty bay, the putty remnants, the lugs with their mortar crust, the vent with pins and latch."""
    out = rack_elevation_fine() + bearers_2d("elevation", grain=True)
    out.append(shape("frame", "window", "body", 2.0, True, 0.3, path([uv(FULL), uv(rect_pts(L40["b"], L40["b"], W_ - L40["b"], H - L40["b"]))]), **ST))
    for id_, orient, c, a0, a1, hand in FIXED_BARS:
        out.append(shape(id_, "window", "body", 2.2, True, 0.3, wrect(*bar_rect(orient, c, a0, a1, T35["b"] / 2, hand)), **ST))
    out.append(shape("panes", "window", "glazing", 2.1, True, 0.9, path([uv(rect_pts(0.5 * i + PANE_IN, 0.5 * j + PANE_IN, 0.5 * i + PANE_IN + PANE, 0.5 * j + PANE_IN + PANE)) for i, j in fixed_bays()]), **GL))
    for n, (yb, s, t, x0, x1) in enumerate(PUTTY_H):
        y = yb + s * (t + PUTTY / 2)
        out.append(shape(f"putty-h-{n + 1}", "window", "detail", 2.5, False, 0.8, poly(uv([(x0, y), (x1, y)]), closed=False), region="putty-remnants", pen=0.2))
    for n, (xb, s, t, y0, y1) in enumerate(PUTTY_V):
        x = xb + s * (t + PUTTY / 2)
        out.append(shape(f"putty-v-{n + 1}", "window", "detail", 2.5, False, 0.8, poly(uv([(x, y0), (x, y1)]), closed=False), region="putty-remnants", pen=0.2))
    for n, c in enumerate(XV):
        spans = [(0.02, 2.48)] if c != 1.0 else [(0.02, 1.0), (2.0, 2.48)]
        for m, (y0, y1) in enumerate(spans):
            out.append(shape(f"web-v-{n + 1}-{m + 1}", "window", "texture", 2.6, False, 0.15, poly(uv([(c, y0), (c, y1)]), closed=False), region="steel-bars"))
    for n, c in enumerate(YH):
        spans = [(0.02, 1.98)] if c != 1.5 else [(0.02, 0.5), (1.5, 1.98)]
        for m, (x0, x1) in enumerate(spans):
            out.append(shape(f"web-h-{n + 1}-{m + 1}", "window", "texture", 2.6, False, 0.15, poly(uv([(x0, c), (x1, c)]), closed=False), region="steel-bars"))
    out.append(shape("pane-crack", "window", "texture", 2.7, False, 0.35, poly(uv([(0.07, 2.494), (0.16, 2.33), (0.13, 2.24), (0.27, 2.10), (0.494, 2.05)]), closed=False), region="glass-panes"))
    out.append(shape("pane-crack-branch", "window", "texture", 2.7, False, 0.35, poly(uv([(0.13, 2.24), (0.006, 2.17)]), closed=False), region="glass-panes"))
    out.append(shape("empty-bay-shards", "window", "texture", 2.7, False, 0.35, poly(uv([(1.53, 0.012), (1.56, 0.05), (1.60, 0.02), (1.66, 0.06), (1.70, 0.012)]), closed=False), region="glass-panes"))
    for side, k, sgn, length in LUGS:
        out.append(shape(f"lug-{side}-{k + 1}", "window", "body", 2.3, True, 0.26, poly(uv(lug_outline(sgn, k, length))), **ST))
    for n, (side, k, sgn) in enumerate((("left", 1, -1), ("right", 0, 1), ("right", 2, 1))):
        x0 = 0.0 if sgn < 0 else W_
        y = LUG_Y[k]
        out.append(shape(f"mortar-crust-{n + 1}", "window", "texture", 2.8, False, 0.55, poly(uv([(x0 + sgn * 0.02, y - 0.012), (x0 + sgn * 0.035, y + 0.01), (x0 + sgn * 0.05, y - 0.008), (x0 + sgn * 0.066, y + 0.012)]), closed=False), region="steel-bars"))
    out.append(shape("flame-cut-edge", "window", "texture", 2.8, False, 0.15, poly(uv([(-0.044, 0.37), (-0.05, 0.356), (-0.041, 0.33)]), closed=False), region="steel-bars"))
    out.append(shape("latch-lever", "latch", "body", 2.05, True, 0.2, rect(-LATCH_TAIL, -LATCH_W / 2, LATCH_LEN, LATCH_W / 2), solid=ext(LATCH_Z0, LATCH_Z1), **ST))
    for id_, orient, c, sgn in VENT_FRAME:
        b = L30["b"]
        g = (VX0, min(c, c + sgn * b), VX1, max(c, c + sgn * b)) if orient == "h" else (min(c, c + sgn * b), VY0, max(c, c + sgn * b), VY1)
        out.append(shape(id_, "vent", "body", 3.0, True, 0.27, vrect(*g), **ST))
    for id_, x0, y0, x1, y1 in STOPS:
        out.append(shape(id_, "window", "body", 3.6, True, 0.28, wrect(x0, y0, x1, y1), **ST))
    out.append(shape("vent-bar-upright", "vent", "body", 3.1, True, 0.27, vrect(1.0 - 0.015, VY0, 1.0 + 0.015, VY1), **ST))
    out.append(shape("vent-bar-pivot", "vent", "body", 3.1, True, 0.27, vrect(VX0, PY - 0.015, VX1, PY + 0.015), **ST))
    out.append(shape("vent-panes", "vent", "glazing", 2.9, True, 0.9, path([vab(rect_pts(px, py, px + VPANE, py + VPANE)) for py in VPY for px in VPX]), **GL))
    for n, (yb, s, t, x0, x1) in enumerate(VENT_PUTTY_H):
        y = yb + s * (t + PUTTY / 2)
        out.append(shape(f"vent-putty-h-{n + 1}", "vent", "detail", 3.3, False, 0.8, poly(vab([(x0, y), (x1, y)]), closed=False), region="putty-remnants", pen=0.2))
    for n, (xb, s, t, y0, y1) in enumerate(VENT_PUTTY_V):
        x = xb + s * (t + PUTTY / 2)
        out.append(shape(f"vent-putty-v-{n + 1}", "vent", "detail", 3.3, False, 0.8, poly(vab([(x, y0), (x, y1)]), closed=False), region="putty-remnants", pen=0.2))
    for k, x in zip(("left", "right"), (VX0, VX1)):
        out.append(shape(f"pivot-pin-{k}", "vent", "body", 3.5, True, 0.15, ellipse(va(x), 0, PIN_R), **ST))
    return out


def front_50():
    """🧍 The rack side at 1:50: runner, leaning post, strut and rail end, the bearer, the 40 mm frame edge with the near lugs, the vent and the latch behind it."""
    out = [shape("runner", "rack", "body", 0.3, True, 0.3, rect(RUN_Z0, 0, RUN_Z1, RUN_H), **RK),
           shape("post", "rack", "body", 0.2, True, 0.36, poly(POST_ZY), **RK),
           shape("strut", "rack", "body", 0.15, True, 0.34, poly(STRUT_ZY), **RK),
           shape("rail-end", "rack", "body", 0.25, True, 0.3, rect(Z_RAIL - POST / 2, RAIL_TOP - POST, Z_RAIL + POST / 2, RAIL_TOP), **RK)]
    out += bearers_2d("front")
    out.append(shape("vent-edge", "vent", "body", 1.8, True, 0.27, poly(vab(VFULL)), solid=ext(VZ_OUT, VZ_IN), **ST))
    out.append(shape("latch-lever", "latch", "body", 1.9, True, 0.2, rect(-LATCH_TAIL, -LATCH_W / 2, LATCH_LEN, LATCH_W / 2), solid=ext(LATCH_Z0, LATCH_Z1), **ST))
    out.append(shape("latch-knob", "latch", "body", 1.9, True, 0.2, rect(0.078 - KNOB_R, -KNOB_R, 0.078 + KNOB_R, KNOB_R), solid=ext(LATCH_Z1, LATCH_Z1 + 2 * KNOB_R), **ST))
    out.append(shape("frame-edge", "window", "body", 2.0, True, 0.3, poly(uv(FULL)), solid=ext(Z_OUT, Z_IN), **ST))
    out.append(shape("rebate-leg", "window", "detail", 2.2, False, 0.15, poly(uv(FULL)), solid=ext(Z_IN - L40["t"], Z_IN), region="steel-bars"))
    for k in range(3):
        out.append(shape(f"lug-right-{k + 1}", "window", "body", 2.4, True, 0.22, poly(uv(lug_rect(1, k, LUG_L))), solid=ext(LUG_Z0, LUG_Z1), **ST))
    return out


def plan_50():
    """🗺️ The top view at 1:50: runners, posts, struts, rail and ties of the rack, the bearers, the leaning frame with its head angle, the lugs, vent and latch."""
    out = [shape("top-rail", "rack", "body", 0.6, True, 0.36, rect(XT[0] + POST / 2, Z_RAIL - POST / 2, XT[1] - POST / 2, Z_RAIL + POST / 2), **RK)]
    for k, xt in zip("ab", XT):
        out.append(shape(f"runner-{k}", "rack", "body", 0.2, True, 0.3, rect(xt - RUN_W / 2, RUN_Z0, xt + RUN_W / 2, RUN_Z1), **RK))
        out.append(shape(f"strut-{k}", "rack", "body", 0.4, True, 0.34, rect(xt - 0.02, zr(STRUT_Y[0]), xt + 0.02, STRUT_Z[1]), **RK))
        out.append(shape(f"post-{k}", "rack", "body", 0.5, True, 0.36, rect(xt - POST / 2, zf(RUN_H), xt + POST / 2, zr(POST_TOP)), **RK))
    for id_, zt in (("base-tie-front", TIE_Z[0]), ("base-tie-rear", TIE_Z[1])):
        out.append(shape(id_, "rack", "body", 0.3, True, 0.32, rect(XT[0] + RUN_W / 2, zt - POST / 2, XT[1] - RUN_W / 2, zt + POST / 2), **RK))
    out += bearers_2d("plan")
    out.append(shape("vent-plan", "vent", "body", 1.8, True, 0.27, poly(vab(VFULL)), solid=ext(VZ_OUT, VZ_IN), **ST))
    out.append(shape("latch-lever", "latch", "body", 1.9, True, 0.2, rect(-LATCH_TAIL, -LATCH_W / 2, LATCH_LEN, LATCH_W / 2), solid=ext(LATCH_Z0, LATCH_Z1), **ST))
    out.append(shape("latch-knob", "latch", "body", 1.9, True, 0.2, rect(0.078 - KNOB_R, -KNOB_R, 0.078 + KNOB_R, KNOB_R), solid=ext(LATCH_Z1, LATCH_Z1 + 2 * KNOB_R), **ST))
    out.append(shape("frame-plan", "window", "body", 2.0, True, 0.3, poly(uv(FULL)), solid=ext(Z_OUT, Z_IN), **ST))
    out.append(shape("head-angle", "window", "detail", 2.2, False, 0.15, poly(uv(rect_pts(0.0, H - L40["t"], W_, H))), solid=ext(Z_OUT, Z_IN), region="steel-bars"))
    for side, k, sgn, length in LUGS:
        out.append(shape(f"lug-{side}-{k + 1}", "window", "body", 2.4, True, 0.22, poly(uv(lug_rect(sgn, k, length))), solid=ext(LUG_Z0, LUG_Z1), **ST))
    return out


def rack_body_50():
    """🏗️ The rack at 1:50: two runners, two leaning posts with their struts, the mid rail and two base ties, each its own hollow section."""
    out = []
    for k, xt in zip("ab", XT):
        out.append(box(f"runner-{k}", "rack", "rack-steel", 0.3, [RUN_W, RUN_H, RUN_Z1 - RUN_Z0], [xt, RUN_H / 2, (RUN_Z0 + RUN_Z1) / 2]))
        out.append(yz_prism(f"post-{k}", POST_ZY, xt - POST / 2, xt + POST / 2, 0.36))
        out.append(yz_prism(f"strut-{k}", STRUT_ZY, xt - 0.02, xt + 0.02))
    out.append(box("top-rail", "rack", "rack-steel", 0.36, [XT[1] - XT[0] - POST, POST, POST], [(XT[0] + XT[1]) / 2, RAIL_TOP - POST / 2, Z_RAIL]))
    for id_, zt in (("base-tie-front", TIE_Z[0]), ("base-tie-rear", TIE_Z[1])):
        out.append(box(id_, "rack", "rack-steel", 0.32, [XT[1] - XT[0] - RUN_W, POST, POST], [(XT[0] + XT[1]) / 2, POST / 2, zt]))
    return out


def bearer_body():
    """🌲️ The two squared-timber bearers 80 x 100 mm on their own bones, in front of the post feet."""
    return [box(f"bearer-{k}", f"bearer-{k}", "bearer-softwood", 0.55, [BEARER_X, BEARER_H, BEARER_Z1 - BEARER_Z0], [BEARER_X / 2, BEARER_H / 2, (BEARER_Z0 + BEARER_Z1) / 2]) for k in "ab"]


def glass_rows(tone=0.88):
    """🔍️ The fourteen fixed panes as five rows of 488 x 488 x 4 mm sheets."""
    out = []
    for j, (i0, count, step) in enumerate(((0, 3, 0.5), (0, 4, 0.5), (0, 2, 1.5), (0, 2, 1.5), (0, 4, 0.5))):
        at = [0.5 * i0 + 0.25, v(0.5 * j + 0.25), w(ZG + GLASS_T / 2)]
        out.append(solid(f"glass-row-{j + 1}", "window", GLASS, tone, "box", role="glazing", size=[PANE, PANE, GLASS_T], transform={"translation": [r(a) for a in at]}, repeat={"count": count, "translation": [step, 0, 0]}, sheet=True))
    return out


def vent_glass(tone=0.88):
    """🔎️ The four vent panes as two rows of 480 x 480 x 4 mm sheets."""
    return [solid(f"vent-glass-{name}", "vent", GLASS, tone, "box", role="glazing", size=[VPANE, VPANE, GLASS_T], transform={"translation": [va(VPX[0] + VPANE / 2), vb(py + VPANE / 2), vc(VZG + GLASS_T / 2)]}, repeat={"count": 2, "translation": [r(VPX[1] - VPX[0]), 0, 0]}, sheet=True) for name, py in zip(("lower", "upper"), VPY)]


def body_50():
    """🧰️ The body at 1:50: every rolled section with its root radius, every pane, every putty remnant, the lugs, the vent with its pins and the latch."""
    out = rack_body_50() + bearer_body()
    for id_, orient, c, sgn in FRAME:
        out.append(bar(id_, "window", WIN, STEEL, 0.3, orient, l_prof(c, sgn, L40, Z_OUT, Z_IN), 0.0, W_ if orient == "h" else H))
    for id_, orient, c, a0, a1, hand in FIXED_BARS:
        out.append(bar(id_, "window", WIN, STEEL, 0.3, orient, t_prof(c, T35, Z_IN, hand), a0, a1))
    out += glass_rows()
    for n, (yb, s, t, x0, x1) in enumerate(PUTTY_H):
        out.append(fillet_h(f"putty-h-{n + 1}", "window", WIN, yb, s, t, x0, x1, ZG))
    for n, (xb, s, t, y0, y1) in enumerate(PUTTY_V):
        out.append(fillet_v(f"putty-v-{n + 1}", "window", WIN, xb, s, t, y0, y1, ZG))
    for side, k, sgn, length in LUGS:
        out.append(plate(f"lug-{side}-{k + 1}", "window", WIN, STEEL, 0.26, lug_outline(sgn, k, length), None, LUG_Z0, LUG_Z1))
    for id_, x0, y0, x1, y1 in STOPS:
        out.append(box(id_, "window", STEEL, 0.28, [x1 - x0, y1 - y0, STOP_T], [(x0 + x1) / 2, v((y0 + y1) / 2), w(-0.0175 - STOP_T / 2)]))
    for id_, orient, c, sgn in VENT_FRAME:
        out.append(bar(id_, "vent", VENT, STEEL, 0.27, orient, l_prof(c, sgn, L30, VZ_OUT, VZ_IN), VX0 if orient == "h" else VY0, VX1 if orient == "h" else VY1))
    for id_, orient, c, a0, a1 in VENT_BARS:
        out.append(bar(id_, "vent", VENT, STEEL, 0.27, orient, t_prof(c, T30, VZ_IN), a0, a1))
    out += vent_glass()
    for n, (yb, s, t, x0, x1) in enumerate(VENT_PUTTY_H):
        out.append(fillet_h(f"vent-putty-h-{n + 1}", "vent", VENT, yb, s, t, x0, x1, VZG))
    for n, (xb, s, t, y0, y1) in enumerate(VENT_PUTTY_V):
        out.append(fillet_v(f"vent-putty-v-{n + 1}", "vent", VENT, xb, s, t, y0, y1, VZG))
    out.append(solid("pivot-pin-left", "vent", STEEL, 0.15, "revolve", profile=[[0, PIN_R], [0.018, PIN_R]], axis=[1, 0, 0], origin=[-0.014, 0, 0]))
    out.append(solid("pivot-pin-right", "vent", STEEL, 0.15, "revolve", profile=[[0, PIN_R], [0.018, PIN_R]], axis=[1, 0, 0], origin=[r(VX1 - VX0 - 0.004), 0, 0]))
    half = (LATCH_Z1 - LATCH_Z0) / 2
    out.append(box("latch-lever", "latch", STEEL, 0.2, [LATCH_LEN + LATCH_TAIL, LATCH_W, 2 * half], [(LATCH_LEN - LATCH_TAIL) / 2, 0, 0]))
    out.append(solid("latch-stud", "latch", STEEL, 0.2, "revolve", profile=[[0, 0.006], [r(LATCH_Z1 - VZ_IN), 0.006]], axis=[0, 0, 1], origin=[0, 0, r(VZ_IN - (LATCH_Z0 + LATCH_Z1) / 2)]))
    out.append(solid("latch-knob", "latch", STEEL, 0.2, "ellipsoid", radii=[KNOB_R, KNOB_R, KNOB_R], transform={"translation": [0.078, 0, r(half + KNOB_R)]}))
    return out


def lean_joint(sc):
    """🦿️ The tilt joint along the inner bottom edge of the frame as a slender rod of the smallest feature."""
    rr = {50: 0.004, 100: 0.0075, 200: 0.015, 500: 0.0375}[sc]
    return solid("st-tilt-joint", "window", STEEL, 0.4, "capsule", p0=[0.1, v(rr), w(Z_IN - rr)], p1=[W_ - 0.1, v(rr), w(Z_IN - rr)], r0=rr, r1=rr, slender=True, member="window", part="joint")


def is_steel(i):
    """🧲️ Whether a body solid id is a steel part of the window."""
    return i.startswith(("frame-", "bar-", "stop-", "lug", "vent-rail", "vent-stile", "vent-bar", "pivot-pin", "latch", "window-grid", "vent-grid", "vent-leaf"))


def is_rack(i):
    """🛷️ Whether a body solid id is a part of the rack."""
    return i.startswith(("runner", "post", "strut", "top-rail", "base-tie", "trestle"))


def thermal_common(body, putty):
    """♨️ The thermal list of a scale from its body: glass, steel, rack and bearers by reference, the putty by reference or as its own slender fillets."""
    ids = [s["id"] for s in body]
    out = [ref(f"th-{i}", i, region="glass-panes") for i in ids if "glass" in i]
    out += [ref(f"th-{i}", i, region="steel-bars") for i in ids if is_steel(i)]
    out += [ref(f"th-{i}", i, region="putty-remnants") for i in ids if "putty" in i]
    for s in putty:
        s["region"] = "putty-remnants"
        s["slender"] = True
        out.append(s)
    out += [ref(f"th-{i}", i, region="rack-frame") for i in ids if is_rack(i)]
    out += [ref(f"th-{i}", i, region="bearer-timber") for i in ids if i.startswith("bearer-")]
    return out


def thermal_50(body):
    """🔥️ The thermal list at 1:50: every body solid is the surface of its region."""
    return thermal_common(body, [])


def structure_50(body):
    """🦴️ The structural list at 1:50: frame angles and glazing bars are the members of the window, the vent frame and cross of the vent, the pins its joints; rack and bearers by reference."""
    ids = [s["id"] for s in body]
    out = [ref(f"st-{i}", i, member="window", part="member") for i in ids if i.startswith(("frame-", "bar-"))]
    out += [ref(f"st-{i}", i, member="vent", part="member") for i in ids if i.startswith(("vent-rail", "vent-stile", "vent-bar"))]
    out += [ref(f"st-{i}", i, member="vent", part="joint") for i in ids if i.startswith("pivot-pin")]
    out.append(lean_joint(50))
    out += [ref(f"st-{i}", i, member="rack", part="member") for i in ids if is_rack(i)]
    out += [ref(f"st-{i}", i, member=i, part="member") for i in ids if i.startswith("bearer-")]
    return out


def elevation_100():
    """🖼 The putty side at 1:100: frame, nine bars, panes, ten putty lines, six lugs, the vent with its cross and the latch."""
    out = rack_elevation_fine() + bearers_2d("elevation")
    out.append(shape("frame", "window", "body", 2.0, True, 0.3, path([uv(FULL), uv(rect_pts(0.04, 0.04, W_ - 0.04, H - 0.04))]), **ST))
    for id_, orient, c, a0, a1 in BARS_PLAIN:
        out.append(shape(id_, "window", "body", 2.2, True, 0.3, wrect(*bar_rect(orient, c, a0, a1, 0.0175)), **ST))
    out.append(shape("panes", "window", "glazing", 2.1, True, 0.9, path([uv(rect_pts(0.5 * i + PANE_IN, 0.5 * j + PANE_IN, 0.5 * i + PANE_IN + PANE, 0.5 * j + PANE_IN + PANE)) for i, j in fixed_bays()]), **GL))
    for n, (yb, s, t, x0, x1) in enumerate(PUTTY_100_H):
        y = yb + s * (t + PUTTY / 2)
        out.append(shape(f"putty-line-{n + 1}", "window", "texture", 2.5, False, 0.8, poly(uv([(x0, y), (x1, y)]), closed=False), region="putty-remnants"))
    out.append(shape("pane-crack", "window", "texture", 2.7, False, 0.35, poly(uv([(0.07, 2.494), (0.14, 2.26), (0.494, 2.05)]), closed=False), region="glass-panes"))
    out.append(shape("lug-left-cut", "window", "body", 2.3, True, 0.26, wrect(-LUG_CUT, LUG_Y[0] - 0.02, 0.0, LUG_Y[0] + 0.02), **ST))
    for k in (1, 2):
        out.append(shape(f"lug-left-{k + 1}", "window", "body", 2.3, True, 0.26, wrect(-LUG_L, LUG_Y[k] - 0.02, 0.0, LUG_Y[k] + 0.02), **ST))
    for k in range(3):
        out.append(shape(f"lug-right-{k + 1}", "window", "body", 2.3, True, 0.26, wrect(W_, LUG_Y[k] - 0.02, W_ + LUG_L, LUG_Y[k] + 0.02), **ST))
    out.append(shape("latch-lever", "latch", "body", 2.05, True, 0.2, rect(-LATCH_TAIL, -0.01, LATCH_LEN, 0.01), solid=ext(VZ_IN, VZ_IN + 0.015), **ST))
    out.append(shape("vent-frame", "vent", "body", 3.0, True, 0.27, path([vab(VFULL), vab(rect_pts(VX0 + 0.03, VY0 + 0.03, VX1 - 0.03, VY1 - 0.03))]), **ST))
    out.append(shape("vent-bar-upright", "vent", "body", 3.1, True, 0.27, vrect(1.0 - 0.015, VY0 + 0.03, 1.0 + 0.015, VY1 - 0.03), **ST))
    out.append(shape("vent-bar-pivot", "vent", "body", 3.1, True, 0.27, vrect(VX0 + 0.03, PY - 0.015, VX1 - 0.03, PY + 0.015), **ST))
    out.append(shape("vent-panes", "vent", "glazing", 2.9, True, 0.9, path([vab(rect_pts(px, py, px + VPANE, py + VPANE)) for py in VPY for px in VPX]), **GL))
    return out


def front_100():
    """🧍‍♂️ The rack side at 1:100: the runner, the bent frame of post and strut, the rail end, bearer, frame edge, lugs, vent and latch."""
    out = [shape("runner", "rack", "body", 0.3, True, 0.3, rect(RUN_Z0, 0, RUN_Z1, RUN_H), **RK),
           shape("trestle-frame", "rack", "body", 0.2, True, 0.35, poly(FRAME_ZY), **RK),
           shape("rail-end", "rack", "body", 0.25, True, 0.3, rect(Z_RAIL - POST / 2, RAIL_TOP - POST, Z_RAIL + POST / 2, RAIL_TOP), **RK)]
    out += bearers_2d("front")
    out.append(shape("vent-edge", "vent", "body", 1.8, True, 0.27, poly(vab(VFULL)), solid=ext(VZ_OUT, VZ_IN), **ST))
    out.append(shape("latch-lever", "latch", "body", 1.9, True, 0.2, rect(-LATCH_TAIL, -0.01, LATCH_LEN, 0.01), solid=ext(VZ_IN, VZ_IN + 0.015), **ST))
    out.append(shape("frame-edge", "window", "body", 2.0, True, 0.3, poly(uv(FULL)), solid=ext(Z_OUT, Z_IN), **ST))
    for k in range(3):
        out.append(shape(f"lug-right-{k + 1}", "window", "body", 2.4, True, 0.22, poly(uv(lug_rect(1, k, LUG_L))), solid=ext(-0.0135, 0.0015), **ST))
    return out


def plan_100():
    """🗺 The top view at 1:100: runners, trestle frames, rail and ties, bearers, the leaning frame, lugs, vent and latch."""
    out = [shape("top-rail", "rack", "body", 0.6, True, 0.36, rect(XT[0] + POST / 2, Z_RAIL - POST / 2, XT[1] - POST / 2, Z_RAIL + POST / 2), **RK)]
    for k, xt in zip("ab", XT):
        out.append(shape(f"runner-{k}", "rack", "body", 0.2, True, 0.3, rect(xt - RUN_W / 2, RUN_Z0, xt + RUN_W / 2, RUN_Z1), **RK))
        out.append(shape(f"trestle-frame-{k}", "rack", "body", 0.5, True, 0.35, rect(xt - POST / 2, zf(RUN_H), xt + POST / 2, STRUT_Z[1]), **RK))
    for id_, zt in (("base-tie-front", TIE_Z[0]), ("base-tie-rear", TIE_Z[1])):
        out.append(shape(id_, "rack", "body", 0.3, True, 0.32, rect(XT[0] + RUN_W / 2, zt - POST / 2, XT[1] - RUN_W / 2, zt + POST / 2), **RK))
    out += bearers_2d("plan")
    out.append(shape("vent-plan", "vent", "body", 1.8, True, 0.27, poly(vab(VFULL)), solid=ext(VZ_OUT, VZ_IN), **ST))
    out.append(shape("latch-lever", "latch", "body", 1.9, True, 0.2, rect(-LATCH_TAIL, -0.01, LATCH_LEN, 0.01), solid=ext(VZ_IN, VZ_IN + 0.015), **ST))
    out.append(shape("frame-plan", "window", "body", 2.0, True, 0.3, poly(uv(FULL)), solid=ext(Z_OUT, Z_IN), **ST))
    out.append(shape("lug-left-cut", "window", "body", 2.4, True, 0.22, poly(uv(lug_rect(-1, 0, LUG_CUT))), solid=ext(-0.0135, 0.0015), **ST))
    for k in (1, 2):
        out.append(shape(f"lug-left-{k + 1}", "window", "body", 2.4, True, 0.22, poly(uv(lug_rect(-1, k, LUG_L))), solid=ext(-0.0135, 0.0015), **ST))
    for k in range(3):
        out.append(shape(f"lug-right-{k + 1}", "window", "body", 2.4, True, 0.22, poly(uv(lug_rect(1, k, LUG_L))), solid=ext(-0.0135, 0.0015), **ST))
    return out


def body_100():
    """🧰 The body at 1:100: plain L and T sections without root radii, bars running through, lugs 15 mm thick, the latch one block, the rack as runners and bent frames."""
    out = [box("runners", "rack", "rack-steel", 0.3, [RUN_W, RUN_H, RUN_Z1 - RUN_Z0], [XT[0], RUN_H / 2, (RUN_Z0 + RUN_Z1) / 2], repeat=PAIR),
           yz_prism("trestle-frames", FRAME_ZY, XT[0] - POST / 2, XT[0] + POST / 2, 0.35, repeat=PAIR),
           box("top-rail", "rack", "rack-steel", 0.36, [XT[1] - XT[0] - POST, POST, POST], [(XT[0] + XT[1]) / 2, RAIL_TOP - POST / 2, Z_RAIL]),
           box("base-ties", "rack", "rack-steel", 0.32, [XT[1] - XT[0] - RUN_W, POST, POST], [(XT[0] + XT[1]) / 2, POST / 2, TIE_Z[0]], repeat={"count": 2, "translation": [0, 0, r(TIE_Z[1] - TIE_Z[0])]})]
    out += bearer_body()
    for id_, orient, c, sgn in FRAME:
        out.append(bar(id_, "window", WIN, STEEL, 0.3, orient, l_prof(c, sgn, L40, Z_OUT, Z_IN, fillet=False), 0.0, W_ if orient == "h" else H))
    for id_, orient, c, a0, a1 in BARS_PLAIN:
        out.append(bar(id_, "window", WIN, STEEL, 0.3, orient, t_prof(c, T35, Z_IN, fillet=False), a0, a1))
    out += glass_rows(0.9)
    lz = (-0.0135 + 0.0015) / 2
    out.append(box("lug-left-cut", "window", STEEL, 0.26, [LUG_CUT, LUG_H, 0.015], [-LUG_CUT / 2, v(LUG_Y[0]), w(lz)]))
    out.append(box("lugs-left", "window", STEEL, 0.26, [LUG_L, LUG_H, 0.015], [-LUG_L / 2, v(LUG_Y[1]), w(lz)], repeat={"count": 2, "translation": [0, r(LUG_Y[2] - LUG_Y[1]), 0]}))
    out.append(box("lugs-right", "window", STEEL, 0.26, [LUG_L, LUG_H, 0.015], [W_ + LUG_L / 2, v(LUG_Y[0]), w(lz)], repeat={"count": 3, "translation": [0, r(LUG_Y[1] - LUG_Y[0]), 0]}))
    for id_, orient, c, sgn in VENT_FRAME:
        out.append(bar(id_, "vent", VENT, STEEL, 0.27, orient, l_prof(c, sgn, L30, VZ_OUT, VZ_IN, fillet=False), VX0 if orient == "h" else VY0, VX1 if orient == "h" else VY1))
    for id_, orient, c, a0, a1 in VENT_BARS:
        out.append(bar(id_, "vent", VENT, STEEL, 0.27, orient, t_prof(c, T30, VZ_IN, fillet=False), a0, a1))
    out += vent_glass(0.9)
    out.append(box("latch-block", "latch", STEEL, 0.2, [LATCH_LEN + LATCH_TAIL, 0.02, 0.015], [(LATCH_LEN - LATCH_TAIL) / 2, 0, r(VZ_IN + 0.0075 - (LATCH_Z0 + LATCH_Z1) / 2)]))
    return out


def pivot_joints(sc):
    """📍️ The two pivots of the vent as joint solids of the smallest feature on the pivot axis."""
    rr = FEATURE[sc] / 2
    length = max(0.03, 2.2 * FEATURE[sc])
    return [solid(f"st-pivot-{k}", "vent", STEEL, 0.4, "revolve", profile=[[0, rr], [length, rr]], axis=[1, 0, 0], origin=[x0, 0, 0], member="vent", part="joint") for k, x0 in (("left", -0.012), ("right", r(VX1 - VX0 + 0.012 - length)))]


def thermal_100(body):
    """🔥 The thermal list at 1:100: body solids by reference and the putty as twenty-three long slender fillets of their true 10 mm section."""
    putty = [fillet_h(f"th-putty-h-{n + 1}", "window", WIN, yb, s, t, x0, x1, ZG) for n, (yb, s, t, x0, x1) in enumerate(PUTTY_100_H)]
    putty += [fillet_v(f"th-putty-v-{n + 1}", "window", WIN, xb, s, t, y0, y1, ZG) for n, (xb, s, t, y0, y1) in enumerate(PUTTY_100_V)]
    putty += [fillet_h(f"th-vent-putty-{n + 1}", "vent", VENT, yb, s, t, x0, x1, VZG) for n, (yb, s, t, x0, x1) in enumerate(VENT_PUTTY_100)]
    return thermal_common(body, putty)


def structure_100(body):
    """🦴 The structural list at 1:100: frame and bars, vent frame and cross by reference, two pivot joints, the tilt joint, rack and bearers."""
    ids = [s["id"] for s in body]
    out = [ref(f"st-{i}", i, member="window", part="member") for i in ids if i.startswith(("frame-", "bar-"))]
    out += [ref(f"st-{i}", i, member="vent", part="member") for i in ids if i.startswith(("vent-rail", "vent-stile", "vent-bar"))]
    out += pivot_joints(100)
    out.append(lean_joint(100))
    out += [ref(f"st-{i}", i, member="rack", part="member") for i in ids if is_rack(i)]
    out += [ref(f"st-{i}", i, member=i, part="member") for i in ids if i.startswith("bearer-")]
    return out


GLASS_200 = [rect_pts(0.02, 0.02, W_ - 0.02, H - 0.02), rect_pts(0.5 + 0.0175, 1.0 + 0.0175, 1.5 - 0.0175, 2.0 - 0.0175), rect_pts(1.51, 0.03, 1.97, 0.49)]
GLASS_500 = [rect_pts(0.04, 0.04, W_ - 0.04, H - 0.04), rect_pts(0.53, 1.03, 1.47, 1.97), rect_pts(1.53, 0.07, 1.93, 0.47)]


def trestle_coarse_2d(view, outline, hole, rail, zrail, tw=RUN_W):
    """🪜 The rack at 1:200 and 1:500 in front or plan: each trestle one outline with its opening, the rail and the ties."""
    if view == "front":
        return [shape("trestle", "rack", "body", 0.2, True, 0.34, path([outline, hole]), **RK),
                shape("rail-end", "rack", "body", 0.25, True, 0.3, rect(zrail - rail / 2, RAIL_TOP - rail, zrail + rail / 2, RAIL_TOP), **RK)]
    out = [shape("top-rail", "rack", "body", 0.6, True, 0.36, rect(XT[0] + RUN_W / 2, zrail - rail / 2, XT[1] - RUN_W / 2, zrail + rail / 2), **RK)]
    for k, xt in zip("ab", XT):
        out.append(shape(f"trestle-{k}", "rack", "body", 0.3, True, 0.33, rect(xt - tw / 2, RUN_Z0, xt + tw / 2, RUN_Z1), **RK))
    for id_, zt in (("base-tie-front", TIE_Z[0]), ("base-tie-rear", TIE_Z[1])):
        out.append(shape(id_, "rack", "body", 0.25, True, 0.32, rect(XT[0] + RUN_W / 2, zt - rail / 2, XT[1] - RUN_W / 2, zt + rail / 2), **RK))
    return out


MERGED = ["steel-bars", "putty-remnants"]


def elevation_200():
    """🖼️‍ The putty side at 1:200: the grid of frame and bars as one shape over the glass sheet, the vent grid, six lugs."""
    out = rack_elevation_coarse(POST) + bearers_2d("elevation", 0.5)
    out.append(shape("glass-field", "window", "glazing", 1.9, True, 0.9, path([uv(p) for p in GLASS_200]), **GL))
    out.append(shape("window-grid", "window", "body", 2.2, True, 0.3, path([uv(FULL)] + [uv(h) for h in bay_holes(0.04, 0.0175)]), regions=MERGED, material=STEEL))
    for side, sgn in (("left", -1), ("right", 1)):
        for k in range(3):
            out.append(shape(f"lug-{side}-{k + 1}", "window", "body", 2.3, True, 0.26, poly(uv(lug_rect(sgn, k, LUG_L))), **ST))
    out.append(shape("vent-glass", "vent", "glazing", 2.9, True, 0.9, vrect(0.515, 1.015, 1.485, 1.985), **GL))
    out.append(shape("vent-grid", "vent", "body", 3.0, True, 0.27, path([vab(VFULL)] + [vab(h) for h in vent_holes(0.03, 0.015)]), **ST))
    return out


def front_200():
    """🧍‍♀️ The rack side at 1:200: the trestle with its opening, rail end, bearer, the frame edge with lugs and the vent behind it."""
    out = trestle_coarse_2d("front", TRESTLE_ZY, TRESTLE_HOLE, POST, Z_RAIL) + bearers_2d("front", 0.5)
    out.append(shape("vent-edge", "vent", "body", 1.8, True, 0.27, poly(vab(VFULL)), solid=ext(VZ_OUT, VZ_IN), **ST))
    out.append(shape("frame-edge", "window", "body", 2.0, True, 0.3, poly(uv(FULL)), solid=ext(Z_OUT, Z_IN), regions=MERGED, material=STEEL))
    for k in range(3):
        out.append(shape(f"lug-right-{k + 1}", "window", "body", 2.4, True, 0.22, poly(uv(lug_rect(1, k, LUG_L))), solid=ext(-0.021, 0.009), **ST))
    return out


def plan_200():
    """🗺️‍ The top view at 1:200: trestles, rail, ties, bearers, the leaning frame with lugs and the vent."""
    out = trestle_coarse_2d("plan", TRESTLE_ZY, TRESTLE_HOLE, POST, Z_RAIL) + bearers_2d("plan", 0.5)
    out.append(shape("vent-plan", "vent", "body", 1.8, True, 0.27, poly(vab(VFULL)), solid=ext(VZ_OUT, VZ_IN), **ST))
    out.append(shape("frame-plan", "window", "body", 2.0, True, 0.3, poly(uv(FULL)), solid=ext(Z_OUT, Z_IN), regions=MERGED, material=STEEL))
    for side, x0, x1 in (("left", -LUG_L, 0.0), ("right", W_, W_ + LUG_L)):
        out.append(shape(f"lugs-{side}", "window", "body", 2.4, True, 0.22, poly(uv(rect_pts(x0, LUG_Y[0] - LUG_H / 2, x1, LUG_Y[2] + LUG_H / 2))), solid=ext(-0.021, 0.009), **ST))
    return out


def body_200():
    """🧰️‍ The body at 1:200: frame and bars as one grid of solid 40 and 35 mm members, the glass one sheet with the vent opening and the empty bay, the vent one grid with its sheet, lugs 30 mm thick, each trestle one extrusion."""
    out = [yz_prism("trestles", TRESTLE_ZY, XT[0] - RUN_W / 2, XT[0] + RUN_W / 2, holes=[TRESTLE_HOLE], repeat=PAIR),
           box("top-rail", "rack", "rack-steel", 0.36, [XT[1] - XT[0] - RUN_W, POST, POST], [(XT[0] + XT[1]) / 2, RAIL_TOP - POST / 2, Z_RAIL]),
           box("base-ties", "rack", "rack-steel", 0.32, [XT[1] - XT[0] - RUN_W, POST, POST], [(XT[0] + XT[1]) / 2, POST / 2, TIE_Z[0]], repeat={"count": 2, "translation": [0, 0, r(TIE_Z[1] - TIE_Z[0])]})]
    out += bearer_body()
    out.append(plate("window-grid", "window", WIN, STEEL, 0.3, FULL, bay_holes(0.04, 0.0175), Z_OUT, Z_IN))
    out.append(plate("glass-field", "window", WIN, GLASS, 0.9, GLASS_200[0], GLASS_200[1:], ZG, ZF0, role="glazing", sheet=True))
    for side, x in (("left", -LUG_L / 2), ("right", W_ + LUG_L / 2)):
        out.append(box(f"lugs-{side}", "window", STEEL, 0.26, [LUG_L, LUG_H, 0.03], [x, v(LUG_Y[0]), w(-0.006)], repeat={"count": 3, "translation": [0, r(LUG_Y[1] - LUG_Y[0]), 0]}))
    out.append(plate("vent-grid", "vent", VENT, STEEL, 0.27, VFULL, vent_holes(0.03, 0.015), VZ_OUT, VZ_IN))
    out.append(plate("vent-glass", "vent", VENT, GLASS, 0.9, rect_pts(0.515, 1.015, 1.485, 1.985), None, VZG, VZG + GLASS_T, role="glazing", sheet=True))
    return out


def thermal_200(body):
    """🔥️‍ The thermal list at 1:200: grids, sheets, lugs, rack and bearers by reference, the putty as five slender fillets in the outer bays."""
    putty = [fillet_h(f"th-putty-h-{n + 1}", "window", WIN, yb, s, t, x0, x1, ZG) for n, (yb, s, t, x0, x1) in enumerate(PUTTY_200_H)]
    putty += [fillet_v(f"th-putty-v-{n + 1}", "window", WIN, xb, s, t, y0, y1, ZG) for n, (xb, s, t, y0, y1) in enumerate(PUTTY_200_V)]
    return thermal_common(body, putty)


def structure_coarse(sc, body):
    """🦴️‍ The structural list at 1:200 and 1:500: the grid is the member of the window, the vent grid of the vent, pivots and tilt joint, rack and bearers."""
    ids = [s["id"] for s in body]
    out = [ref("st-window-grid", "window-grid", member="window", part="member")]
    out += [ref(f"st-{i}", i, member="vent", part="member") for i in ids if i in ("vent-grid", "vent-leaf")]
    out += pivot_joints(sc)
    out.append(lean_joint(sc))
    out += [ref(f"st-{i}", i, member="rack", part="member") for i in ids if is_rack(i)]
    out += [ref(f"st-{i}", i, member=i, part="member") for i in ids if i.startswith("bearer-")]
    return out


LUG5 = 0.075


def elevation_500():
    """🖼️‍🖼️ The putty side at 1:500: the grid widened to 75 mm members over the glass, the vent as one leaf frame, six lug blocks."""
    out = rack_elevation_coarse(P5, TW5) + bearers_2d("elevation", 0.5)
    out.append(shape("glass-field", "window", "glazing", 1.9, True, 0.9, path([uv(p) for p in GLASS_500]), **GL))
    out.append(shape("window-grid", "window", "body", 2.2, True, 0.3, path([uv(FULL)] + [uv(h) for h in bay_holes(P5, P5 / 2)]), regions=MERGED, material=STEEL))
    for side, sgn in (("left", -1), ("right", 1)):
        for k in range(3):
            x0 = 0.0 if sgn < 0 else W_
            out.append(shape(f"lug-{side}-{k + 1}", "window", "body", 2.3, True, 0.26, wrect(min(x0, x0 + sgn * LUG_L), LUG_Y[k] - LUG5 / 2, max(x0, x0 + sgn * LUG_L), LUG_Y[k] + LUG5 / 2), **ST))
    out.append(shape("vent-glass", "vent", "glazing", 2.9, True, 0.9, vrect(0.53, 1.03, 1.47, 1.97), **GL))
    out.append(shape("vent-leaf", "vent", "body", 3.0, True, 0.27, path([vab(VFULL), vab(rect_pts(VX0 + P5, VY0 + P5, VX1 - P5, VY1 - P5))]), **ST))
    return out


def lug5_rect(sgn, k):
    """🧱️‍ A lug block of 1:500 in window coordinates."""
    x0 = 0.0 if sgn < 0 else W_
    return rect_pts(min(x0, x0 + sgn * LUG_L), LUG_Y[k] - LUG5 / 2, max(x0, x0 + sgn * LUG_L), LUG_Y[k] + LUG5 / 2)


def front_500():
    """🧍️‍ The rack side at 1:500: the trestle with 75 mm members, the frame edge as a 75 mm strip with the vent in it."""
    out = trestle_coarse_2d("front", TRESTLE_500_ZY, TRESTLE_500_HOLE, P5, Z_RAIL_5, TW5) + bearers_2d("front", 0.5)
    out.append(shape("vent-edge", "vent", "body", 1.8, True, 0.27, poly(vab(VFULL)), solid=ext(W5_OUT, Z_IN), **ST))
    out.append(shape("frame-edge", "window", "body", 2.0, True, 0.3, poly(uv(FULL)), solid=ext(W5_OUT, Z_IN), regions=MERGED, material=STEEL))
    for k in range(3):
        out.append(shape(f"lug-right-{k + 1}", "window", "body", 2.4, True, 0.22, poly(uv(lug5_rect(1, k))), solid=ext(W5_OUT, Z_IN), **ST))
    return out


def plan_500():
    """🗺️‍🗺️ The top view at 1:500: trestles, rail, ties, bearers, the leaning 75 mm strip with the lug blocks and the vent."""
    out = trestle_coarse_2d("plan", TRESTLE_500_ZY, TRESTLE_500_HOLE, P5, Z_RAIL_5, TW5) + bearers_2d("plan", 0.5)
    out.append(shape("vent-plan", "vent", "body", 1.8, True, 0.27, poly(vab(VFULL)), solid=ext(W5_OUT, Z_IN), **ST))
    out.append(shape("frame-plan", "window", "body", 2.0, True, 0.3, poly(uv(FULL)), solid=ext(W5_OUT, Z_IN), regions=MERGED, material=STEEL))
    for side, x0, x1 in (("left", -LUG_L, 0.0), ("right", W_, W_ + LUG_L)):
        out.append(shape(f"lugs-{side}", "window", "body", 2.4, True, 0.22, poly(uv(rect_pts(x0, LUG_Y[0] - LUG5 / 2, x1, LUG_Y[2] + LUG5 / 2))), solid=ext(W5_OUT, Z_IN), **ST))
    return out


def body_500():
    """🧰️‍🧰️ The body at 1:500: the grid widened to 75 mm members and 75 mm depth, the glass sheet in its middle, the vent one leaf frame with its sheet, lug blocks, trestles of 75 mm members."""
    zmid = (W5_OUT + Z_IN) / 2
    out = [yz_prism("trestles", TRESTLE_500_ZY, XT[0] - TW5 / 2, XT[0] + TW5 / 2, holes=[TRESTLE_500_HOLE], repeat=PAIR),
           box("top-rail", "rack", "rack-steel", 0.36, [XT[1] - XT[0] - RUN_W, P5, P5], [(XT[0] + XT[1]) / 2, RAIL_TOP - P5 / 2, Z_RAIL_5]),
           box("base-ties", "rack", "rack-steel", 0.32, [XT[1] - XT[0] - RUN_W, P5, P5], [(XT[0] + XT[1]) / 2, P5 / 2, TIE_Z[0]], repeat={"count": 2, "translation": [0, 0, r(TIE_Z[1] - TIE_Z[0])]})]
    out += bearer_body()
    out.append(plate("window-grid", "window", WIN, STEEL, 0.3, FULL, bay_holes(P5, P5 / 2), W5_OUT, Z_IN))
    out.append(plate("glass-field", "window", WIN, GLASS, 0.9, GLASS_500[0], GLASS_500[1:], zmid - GLASS_T / 2, zmid + GLASS_T / 2, role="glazing", sheet=True))
    for side, x in (("left", -LUG_L / 2), ("right", W_ + LUG_L / 2)):
        out.append(box(f"lugs-{side}", "window", STEEL, 0.26, [LUG_L, LUG5, P5], [x, v(LUG_Y[0]), w(zmid)], repeat={"count": 3, "translation": [0, r(LUG_Y[1] - LUG_Y[0]), 0]}))
    out.append(plate("vent-leaf", "vent", VENT, STEEL, 0.27, VFULL, [rect_pts(VX0 + P5, VY0 + P5, VX1 - P5, VY1 - P5)], W5_OUT, Z_IN))
    out.append(plate("vent-glass", "vent", VENT, GLASS, 0.9, rect_pts(0.53, 1.03, 1.47, 1.97), None, zmid - GLASS_T / 2, zmid + GLASS_T / 2, role="glazing", sheet=True))
    return out


def thermal_500(body):
    """🔥️‍🔥️ The thermal list at 1:500: body solids by reference and three slender putty fillets in front of the glass sheet."""
    zg = (W5_OUT + Z_IN) / 2 - GLASS_T / 2
    putty = [fillet_h(f"th-putty-h-{n + 1}", "window", WIN, yb, s, t, x0, x1, zg) for n, (yb, s, t, x0, x1) in enumerate(PUTTY_500_H)]
    putty += [fillet_v(f"th-putty-v-{n + 1}", "window", WIN, xb, s, t, y0, y1, zg) for n, (xb, s, t, y0, y1) in enumerate(PUTTY_500_V)]
    return thermal_common(body, putty)


VOLUME_DECISIONS = {
    50: [T("Body: the frame of four angles L 40 x 40 x 5 and fifteen pieces of glazing bar T 35 x 35 x 4.5 as extrusions of their rolled sections with the root radius (two chords), the flange on the room side, the web towards the putty; around the upper half of the vent opening the flange is notched away on the vent side so that the leaf can swing inwards. Fourteen panes 488 x 488 x 4 mm as declared sheets, the bay at the bottom right is empty; thirty-four putty remnants as 10 mm fillets where they survive, six wall lugs 40 x 8 with fishtail ends, the lower left one flame-cut to 50 mm.", "Körper: der Rahmen aus vier Winkeln L 40 x 40 x 5 und fünfzehn Stücke Sprosseneisen T 35 x 35 x 4,5 als Extrusionen ihrer Walzprofile mit Ausrundung (zwei Sehnen), der Flansch raumseitig, der Steg zum Kitt; um die obere Hälfte der Flügelöffnung ist der Flansch flügelseitig ausgeklinkt, damit der Flügel nach innen schwenken kann. Vierzehn Scheiben 488 x 488 x 4 mm als erklärte Platten, das Feld unten rechts ist leer; vierunddreißig Kittreste als 10-mm-Fasen, wo sie erhalten sind, sechs Mauerpratzen 40 x 8 mit Schwalbenschwanz, die untere linke auf 50 mm abgebrannt."),
         T("Vent: four angles L 30 x 30 x 4, a cross of T 30, four panes 480 x 480 mm with complete putty, two 16 mm pivot pins through the webs of the uprights; the latch is a 97 x 18 x 8 mm lever on a 12 mm stud with an 18 mm knob on its own bone. Rack: two runners 80 x 80, two posts 50 x 50 leaning 5 degrees, two struts, mid rail and two base ties; the bearers on their own bones. Thermal: every body solid is the surface of its region. Structure: angles and bars are the members, the pins the joints of the vent, an 8 mm rod along the inner bottom edge the tilt joint. Three weather stops of flat 20 x 8 on the outside of the web tips close the notched upper half of the vent opening; the stay and the weld seams are below 7.5 mm and left out.", "Flügel: vier Winkel L 30 x 30 x 4, ein Sprossenkreuz T 30, vier Scheiben 480 x 480 mm mit vollständigem Kitt, zwei 16-mm-Drehzapfen durch die Stege der senkrechten Sprossen; der Vorreiber ist ein Hebel 97 x 18 x 8 mm auf einem 12-mm-Bolzen mit 18-mm-Knopf an eigenem Knochen. Bock: zwei Kufen 80 x 80, zwei Pfosten 50 x 50 mit 5 Grad Neigung, zwei Streben, Mittelholm und zwei Fußstreben; die Kanthölzer an eigenen Knochen. Thermik: jeder Körper ist die Oberfläche seiner Region. Tragwerk: Winkel und Sprossen sind die Stäbe, die Zapfen die Gelenke des Flügels, ein 8-mm-Stab entlang der inneren Unterkante das Kippgelenk. Drei Anschlagleisten aus Flachstahl 20 x 8 außen auf den Stegspitzen schließen die ausgeklinkte obere Hälfte der Flügelöffnung; Feststeller und Schweißnähte liegen unter 7,5 mm und entfallen.")],
    100: [T("Body: angles and T bars as plain sections without root radius, the uprights at 0.5 and 1.5 m and the transoms at 0.5, 1.0 and 2.0 m run through in one piece (nine bars instead of fifteen, the notched flange is not distinguished); the panes stay sheets; the lugs are 15 mm thick blocks, the short flame-cut one kept; the latch is one 97 x 20 x 15 mm block against the vent rail; putty, weather stops and pivot pins are below 15 mm and leave the body. Rack: runners, one bent frame of post and strut per trestle, rail and ties.", "Körper: Winkel und T-Sprossen als einfache Profile ohne Ausrundung, die senkrechten Sprossen bei 0,5 und 1,5 m und die Quersprossen bei 0,5, 1,0 und 2,0 m laufen in einem Stück durch (neun statt fünfzehn Stäbe, der ausgeklinkte Flansch wird nicht unterschieden); die Scheiben bleiben Platten; die Pratzen sind 15 mm dicke Blöcke, die kurze abgebrannte bleibt; der Vorreiber ist ein Block 97 x 20 x 15 mm am Flügelschenkel; Kitt, Anschlagleisten und Drehzapfen liegen unter 15 mm und verlassen den Körper. Bock: Kufen, je Bock ein geknickter Rahmen aus Pfosten und Strebe, Holm und Streben."),
          T("Thermal: body solids by reference; the putty region keeps twenty-three long slender fillets of the true 10 mm section, merged along whole bars. Structure: the same members, two 15 mm pivot joints, the tilt joint.", "Thermik: Körper als Verweise; die Kittregion behält dreiundzwanzig lange schlanke Fasen mit dem wahren 10-mm-Querschnitt, entlang ganzer Sprossen zusammengefasst. Tragwerk: dieselben Stäbe, zwei 15-mm-Drehgelenke, das Kippgelenk.")],
    200: [T("Body: frame and bars are one grid of solid members (frame band 40 mm, bars 35 mm, 40 mm deep) with fifteen bay openings and the vent opening; the glass is one 4 mm sheet behind it with the vent opening and the empty bay cut out; the vent is one grid of 30 mm members with four openings and its own sheet; lugs are 90 x 40 x 30 mm blocks, all six alike; the latch is left out. Each trestle is one 80 mm wide extrusion of runner, post and strut with the triangular opening.", "Körper: Rahmen und Sprossen sind ein Gitter aus vollen Stäben (Rahmenband 40 mm, Sprossen 35 mm, 40 mm tief) mit fünfzehn Feldöffnungen und der Flügelöffnung; das Glas ist eine 4-mm-Platte dahinter mit ausgeschnittener Flügelöffnung und leerem Feld; der Flügel ist ein Gitter aus 30-mm-Stäben mit vier Öffnungen und eigener Platte; die Pratzen sind Blöcke 90 x 40 x 30 mm, alle sechs gleich; der Vorreiber entfällt. Jeder Bock ist eine 80 mm breite Extrusion aus Kufe, Pfosten und Strebe mit der dreieckigen Öffnung."),
          T("Thermal: grids, sheets, lugs, rack and bearers by reference, five slender putty fillets in the outer bays. Structure: the grid is the member of the window and the vent grid of the vent (the glass is not referenced), 30 mm pivot joints, the tilt joint.", "Thermik: Gitter, Platten, Pratzen, Bock und Kanthölzer als Verweise, fünf schlanke Kittfasen in den Randfeldern. Tragwerk: das Gitter ist der Stab des Fensters und das Flügelgitter der des Flügels (das Glas wird nicht referenziert), 30-mm-Drehgelenke, das Kippgelenk.")],
    500: [T("Body, widened for print: frame band and bars are drawn 75 mm wide instead of 40 and 35 mm and the grid is 75 mm deep instead of 40 mm (room face kept, widened towards the putty side), so that every member prints at 1:1000; the bays shrink from 465 to 425 mm. The glass is one sheet in the middle of the depth with the vent opening and the empty bay; the vent is one leaf frame of 75 mm band without its cross; the lugs are 90 x 75 x 75 mm blocks; posts, struts, rail and ties of the rack are 75 mm instead of 50 mm, the runners keep their 80 mm.", "Körper, für den Druck verbreitert: Rahmenband und Sprossen sind 75 mm breit statt 40 und 35 mm gezeichnet und das Gitter ist 75 mm tief statt 40 mm (Raumseite gehalten, zur Kittseite verbreitert), damit jeder Stab bei 1:1000 druckbar ist; die Felder schrumpfen von 465 auf 425 mm. Das Glas ist eine Platte in der Mitte der Tiefe mit Flügelöffnung und leerem Feld; der Flügel ist ein Flügelrahmen mit 75-mm-Band ohne sein Sprossenkreuz; die Pratzen sind Blöcke 90 x 75 x 75 mm; Pfosten, Streben, Holm und Fußstreben des Bocks messen 75 statt 50 mm, die Kufen behalten ihre 80 mm."),
          T("Thermal: body solids by reference, three slender putty fillets in front of the sheet. Structure: grid and leaf frame as members, 75 mm pivot joints, the tilt joint. Minimal: a further merge would lose the pane grid, the vent or the empty bay that identify the object.", "Thermik: Körper als Verweise, drei schlanke Kittfasen vor der Platte. Tragwerk: Gitter und Flügelrahmen als Stäbe, 75-mm-Drehgelenke, das Kippgelenk. Minimal: eine weitere Zusammenfassung verlöre das Scheibenraster, den Flügel oder das leere Feld, die das Objekt kenntlich machen.")],
}

REP_DECISIONS = {
    50: {
        "silhouette": T("Side elevation of the putty side 2.00 x 2.50 m (40 x 50 mm on paper) leaning 5 degrees in the rack: frame angle, three upright and four transverse glazing bars, fourteen panes and one empty bay through which the rack post shows, the vent of 2 x 2 panes in the middle with its own frame, three wall lugs on each jamb. Front elevation: the 40 mm frame edge against the leaning post of the L-shaped rack with strut and runner. Plan: the leaning frame over runners, posts, struts, rail and ties.", "Seitenansicht der Kittseite 2,00 x 2,50 m (40 x 50 mm auf dem Papier) mit 5 Grad Neigung im Bock: Rahmenwinkel, drei senkrechte und vier waagerechte Sprossen, vierzehn Scheiben und ein leeres Feld, durch das der Bockpfosten zu sehen ist, der Flügel aus 2 x 2 Scheiben in der Mitte mit eigenem Rahmen, je drei Mauerpratzen an den Seiten. Vorderansicht: die 40 mm tiefe Rahmenkante am geneigten Pfosten des L-förmigen Bocks mit Strebe und Kufe. Draufsicht: der geneigte Rahmen über Kufen, Pfosten, Streben, Holm und Fußstreben."),
        "retained": T("Every putty remnant as a light stroke beside its bar and the gaps where the putty fell out, the web line of every bar, the crack with its branch in the top left pane, the shards left in the empty bay, the fishtail ends of the lugs with mortar crust on three of them, the flame-cut edge of the short lug, the pivot pins and the latch lever.", "Jeder Kittrest als heller Strich neben seiner Sprosse und die Lücken, wo der Kitt ausgebrochen ist, die Steglinie jeder Sprosse, der Sprung mit seinem Ast in der Scheibe oben links, die Scherben im leeren Feld, die Schwalbenschwänze der Pratzen mit Mörtelkruste an dreien, die Brennkante der kurzen Pratze, die Drehzapfen und der Vorreiberhebel."),
        "merged": T("The flange of each bar seen through the glass is one filled strip of 35 mm with the web line on it; the panes of the fixed light are one glazing cell, those of the vent another.", "Der durch das Glas sichtbare Flansch jeder Sprosse ist ein gefüllter Streifen von 35 mm mit der Steglinie darauf; die Scheiben der Festverglasung sind eine Glaszelle, die des Flügels eine zweite."),
        "omitted": T("Weld seams, the stay, rust as a pattern (it is the tone of the steel).", "Schweißnähte, der Feststeller, Rost als Muster (er ist der Tonwert des Stahls)."),
        "thinElements": T("Putty strokes are 0.2 mm (10 mm), web lines 0.1 mm (5 mm for the 4.5 mm web); lugs (40 mm, 0.8 mm) and the latch (18 mm, 0.36 mm) are filled shapes at true size; the 20 mm weather stops (0.4 mm) cover the clearance of the vent beside the notched flange.", "Kittstriche messen 0,2 mm (10 mm), Steglinien 0,1 mm (5 mm für den 4,5-mm-Steg); Pratzen (40 mm, 0,8 mm) und Vorreiber (18 mm, 0,36 mm) sind gefüllte Formen in wahrer Größe; die 20-mm-Anschlagleisten (0,4 mm) decken die Luft des Flügels neben dem ausgeklinkten Flansch."),
        "hatching": T("No hatch: steel dark, glass light, putty as light strokes.", "Keine Schraffur: Stahl dunkel, Glas hell, Kitt als helle Striche."),
        "styles": T("Outline 0.35 mm, details 0.18 mm, texture 0.1 mm, glazing 0.13 mm; window steel darker than the painted rack, timber warm grey.", "Kontur 0,35 mm, Details 0,18 mm, Textur 0,1 mm, Verglasung 0,13 mm; Fensterstahl dunkler als der lackierte Bock, Holz warmgrau."),
        "overlays": T("Each thermal region has its own cells: glass (two glazing cells), steel (frame, bars, lugs, vent, latch), putty (strokes), rack and bearers.", "Jede thermische Region hat eigene Zellen: Glas (zwei Glaszellen), Stahl (Rahmen, Sprossen, Pratzen, Flügel, Vorreiber), Kitt (Striche), Bock und Kanthölzer."),
    },
    100: {
        "silhouette": T("The window 20 x 25 mm on paper with frame, nine bars of 0.35 mm, the panes, the empty bay, the vent frame with its cross and six lugs; front: the 0.4 mm frame edge against the bent trestle frame on its runner; plan: the leaning frame over runners, trestle frames, rail and ties.", "Das Fenster 20 x 25 mm auf dem Papier mit Rahmen, neun Sprossen von 0,35 mm, den Scheiben, dem leeren Feld, dem Flügelrahmen mit Sprossenkreuz und sechs Pratzen; Vorderansicht: die 0,4 mm breite Rahmenkante am geknickten Bockrahmen auf seiner Kufe; Draufsicht: der geneigte Rahmen über Kufen, Bockrahmen, Holm und Fußstreben."),
        "retained": T("The empty bay, the crack as one bent line, ten putty lines along the bars, the short flame-cut lug, the latch.", "Das leere Feld, der Sprung als eine geknickte Linie, zehn Kittlinien entlang der Sprossen, die kurze abgebrannte Pratze, der Vorreiber."),
        "merged": T("Bars run through in one piece; post and strut of a trestle are one frame; the vent frame is one ring.", "Sprossen laufen in einem Stück durch; Pfosten und Strebe eines Bocks sind ein Rahmen; der Flügelrahmen ist ein Ring."),
        "omitted": T("Web lines, the upright putty, shards, mortar crust, fishtails, pivot pins, the notched flange.", "Steglinien, der senkrechte Kitt, Scherben, Mörtelkruste, Schwalbenschwänze, Drehzapfen, der ausgeklinkte Flansch."),
        "thinElements": T("Bars 0.35 mm and lugs 0.4 mm stay filled at true size; the latch is drawn 20 mm (0.2 mm) wide.", "Sprossen 0,35 mm und Pratzen 0,4 mm bleiben gefüllt in wahrer Größe; der Vorreiber ist 20 mm (0,2 mm) breit gezeichnet."),
        "hatching": T("No hatch.", "Keine Schraffur."),
        "styles": T("Outline 0.25 mm, details 0.13 mm, texture 0.1 mm, glazing 0.1 mm.", "Kontur 0,25 mm, Details 0,13 mm, Textur 0,1 mm, Verglasung 0,1 mm."),
        "overlays": T("Regions as at 1:50; the putty is drawn by its ten lines.", "Regionen wie bei 1:50; den Kitt zeichnen seine zehn Linien."),
    },
    200: {
        "silhouette": T("The window 10 x 12.5 mm on paper as one grid shape (frame band 0.2 mm, bars 0.175 mm) over the glass sheet, the vent as a second grid on it, six lug blocks; each trestle one upright from the side, one outline with its triangular opening from the front.", "Das Fenster 10 x 12,5 mm auf dem Papier als eine Gitterform (Rahmenband 0,2 mm, Sprossen 0,175 mm) über der Glasplatte, der Flügel als zweites Gitter darauf, sechs Pratzenblöcke; jeder Bock von der Seite ein Pfosten, von vorn ein Umriss mit seiner dreieckigen Öffnung."),
        "retained": T("The pane grid, the empty bay (the glass sheet is cut out there), the vent with its cross, the lugs.", "Das Scheibenraster, das leere Feld (die Glasplatte ist dort ausgeschnitten), der Flügel mit Sprossenkreuz, die Pratzen."),
        "merged": T("Frame and bars are one grid cell that also carries the putty; all panes are one glass cell; runner, post and strut are one trestle.", "Rahmen und Sprossen sind eine Gitterzelle, die auch den Kitt trägt; alle Scheiben sind eine Glaszelle; Kufe, Pfosten und Strebe sind ein Bock."),
        "omitted": T("Putty lines, crack, the flame-cut lug as a short one, the latch.", "Kittlinien, Sprung, die abgebrannte Pratze als kurze, der Vorreiber."),
        "thinElements": T("Bars of 35 mm are 0.175 mm and, with the 0.18 mm pen, still print at 1:350; lugs are 0.45 x 0.2 mm.", "Sprossen von 35 mm messen 0,175 mm und sind mit der 0,18-mm-Feder auch bei 1:350 druckbar; Pratzen messen 0,45 x 0,2 mm."),
        "hatching": T("No hatch.", "Keine Schraffur."),
        "styles": T("Outline 0.18 mm, details 0.1 mm, glazing 0.1 mm.", "Kontur 0,18 mm, Details 0,1 mm, Verglasung 0,1 mm."),
        "overlays": T("The grid cell is coloured with the area-weighted value of steel and putty (labelled merged); glass, rack and bearers have their own cells.", "Die Gitterzelle wird mit dem flächengewichteten Wert von Stahl und Kitt gefärbt (als zusammengefasst gekennzeichnet); Glas, Bock und Kanthölzer haben eigene Zellen."),
    },
    500: {
        "silhouette": T("The window 4 x 5 mm on paper: a grid of 0.15 mm members with bays of 0.85 mm over the glass, the vent as a 2 x 2 mm leaf frame in its middle, six lug blocks; the frame edge is a 0.15 mm strip against the trestle in the front view and in the plan.", "Das Fenster 4 x 5 mm auf dem Papier: ein Gitter aus 0,15-mm-Stäben mit Feldern von 0,85 mm über dem Glas, der Flügel als Flügelrahmen 2 x 2 mm in seiner Mitte, sechs Pratzenblöcke; die Rahmenkante ist in Vorderansicht und Draufsicht ein 0,15-mm-Streifen am Bock."),
        "retained": T("The 4 x 5 pane grid, the empty bay, the vent, the lugs that give the full width of 2.18 m.", "Das Scheibenraster 4 x 5, das leere Feld, der Flügel, die Pratzen, die die volle Breite von 2,18 m geben."),
        "merged": T("Frame, bars and putty are one grid cell; the cross of the vent merges into its leaf frame.", "Rahmen, Sprossen und Kitt sind eine Gitterzelle; das Sprossenkreuz des Flügels geht in seinem Flügelrahmen auf."),
        "omitted": T("Every stroke and every trace of use below 75 mm.", "Jeder Strich und jede Gebrauchsspur unter 75 mm."),
        "thinElements": T("Widened for print: members 75 mm instead of 35 to 40 mm in the elevation, the frame depth 75 instead of 40 mm in front and plan, lugs 75 instead of 40 mm high, rack members 75 instead of 50 mm; with the 0.13 mm pen each prints 0.2 mm at 1:1000.", "Für den Druck verbreitert: Stäbe 75 mm statt 35 bis 40 mm in der Ansicht, die Rahmentiefe 75 statt 40 mm in Vorderansicht und Draufsicht, Pratzen 75 statt 40 mm hoch, Bockstäbe 75 statt 50 mm; mit der 0,13-mm-Feder druckt jeder bei 1:1000 mit 0,2 mm."),
        "hatching": T("No hatch.", "Keine Schraffur."),
        "styles": T("Outline 0.13 mm, glazing 0.1 mm.", "Kontur 0,13 mm, Verglasung 0,1 mm."),
        "overlays": T("As at 1:200: grid cell merged from steel and putty, glass, rack and bearers on their own.", "Wie bei 1:200: Gitterzelle aus Stahl und Kitt zusammengefasst, Glas, Bock und Kanthölzer für sich."),
    },
}

RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
GEOMETRY = {
    50: lambda: {"elevation": elevation_50(), "front": front_50(), "plan": plan_50()},
    100: lambda: {"elevation": elevation_100(), "front": front_100(), "plan": plan_100()},
    200: lambda: {"elevation": elevation_200(), "front": front_200(), "plan": plan_200()},
    500: lambda: {"elevation": elevation_500(), "front": front_500(), "plan": plan_500()},
}
BODIES = {50: body_50, 100: body_100, 200: body_200, 500: body_500}
THERMALS = {50: thermal_50, 100: thermal_100, 200: thermal_200, 500: thermal_500}
STRUCTURES = {50: structure_50, 100: structure_100, 200: lambda b: structure_coarse(200, b), 500: lambda b: structure_coarse(500, b)}


def representation(sc):
    """🖨️ The authored representation of one scale."""
    lo, hi = RANGES[sc]
    return {"status": "authored", "denominator": sc, "validRange": {"minDenominator": lo, "maxDenominator": hi}, "pens": PENS[sc], "hatches": [], "geometry": GEOMETRY[sc](), "decisions": REP_DECISIONS[sc]}


def volume(sc):
    """🧊 The authored volume of one scale."""
    body = BODIES[sc]()
    return {"status": "authored", "denominator": sc, "body": body, "thermal": THERMALS[sc](body), "structure": STRUCTURES[sc](body), "decisions": VOLUME_DECISIONS[sc]}


def height_stored():
    """📏️ Height of the stored pose: the outer top edge of the leaning frame."""
    return HB + H * COS + (Z_IN - Z_OUT) * SIN


def tags(ids, fresh):
    """🏷️ Tag objects: titles of existing ids from the shared table of the ticket, new ids with their handwritten titles."""
    with open(TAGS, encoding="utf-8") as handle:
        table = json.load(handle)
    return [{"id": i, "title": fresh[i] if i in fresh else table[i]} for i in ids]


NEW_TAGS = {
    "steel-window": T("steel window", "Stahlfenster"),
    "glazing-bar": T("glazing bar", "Sprosse"),
    "pivot-vent": T("pivot vent", "Schwingflügel"),
    "putty": T("putty", "Kitt"),
    "single-glazing": T("single glazing", "Einfachverglasung"),
    "window-rack": T("window rack", "Fensterbock"),
}

ASSET = {
    "id": "reclaimed-steel-window",
    "category": "components",
    "title": T("Reclaimed Industrial Steel Window", "Gebrauchtes Industriestahlfenster"),
    "summary": T(f"A dismantled factory window of 2.00 x 2.50 m: a frame of rolled angles L 40 x 40 x 5 and glazing bars T 35 that divide it into 4 x 5 panes of 4 mm sheet glass, with a centre-pivot vent of 2 x 2 panes in the middle, {MASS:.0f} kg, standing on two squared-timber bearers and leaning 5 degrees in the L-shaped window rack of a component exchange. Its use shows in the putty that has partly fallen out, one empty bay and one cracked pane, the rust film under remnants of paint, and the six wall lugs with mortar crust, one of them flame-cut, by which it is bedded again in a masonry opening.", f"Ein ausgebautes Fabrikfenster von 2,00 x 2,50 m: ein Rahmen aus Walzwinkeln L 40 x 40 x 5 und Sprossen T 35, die es in 4 x 5 Scheiben aus 4 mm Fensterglas teilen, mit einem Schwingflügel aus 2 x 2 Scheiben in der Mitte, {MASS:.0f} kg, auf zwei Kanthölzern stehend und mit 5 Grad Neigung in den L-förmigen Fensterbock einer Bauteilbörse gelehnt. Sein Gebrauch zeigt sich am teilweise ausgebrochenen Kitt, einem leeren Feld und einer gesprungenen Scheibe, dem Rostfilm unter Farbresten und den sechs Mauerpratzen mit Mörtelkruste, eine davon abgebrannt, mit denen es wieder in eine Maueröffnung eingemörtelt wird."),
    "tags": tags(["component", "reclaimed", "steel", "window", "steel-window", "glass", "single-glazing", "glazing-bar", "pivot-vent", "putty", "rust", "industrial", "facade", "window-rack"], NEW_TAGS),
    "provenance": with_source_statement({"author": "Semio staffage component authors", "method": "handcrafted", "created": "2026-12-23", "references": REFERENCES, "notes": T("Typical industrial steel window of the first half of the 20th century: rolled T bars and angles after the German section tables, panes of about 0.5 x 0.5 m in putty on the outside, one pivoted ventilator, fixing lugs for the masonry. Overall size, pane division, section sizes, vent position and every trace of use are authored estimates of the typical product; nothing is measured, no maker is meant.", "Typisches Industriestahlfenster der ersten Hälfte des 20. Jahrhunderts: gewalzte T-Sprossen und Winkel nach den deutschen Profiltabellen, Scheiben von etwa 0,5 x 0,5 m außen in Kitt, ein Schwingflügel, Pratzen für das Mauerwerk. Gesamtgröße, Scheibenteilung, Profilgrößen, Flügellage und jede Gebrauchsspur sind Schätzwerte des typischen Erzeugnisses; nichts ist gemessen, kein Hersteller ist gemeint.")}),
    "dimensions": {"heightM": r(height_stored(), 3), "widthM": r(W_ + 2 * LUG_L, 3), "depthM": r(RUN_Z1 - RUN_Z0, 3), "massKg": r(r(MASS_WIN, 2) + r(MASS_VENT, 2) + r(MASS_LATCH, 3), 3)},
    "materials": MATERIALS,
    "rig": {"kind": "structural", "root": "rack", "bones": BONES},
    "anchors": ANCHORS,
    "representations": {str(sc): representation(sc) for sc in (50, 100, 200, 500)},
    "symbols": [],
    "poses": POSES,
    "clips": CLIPS,
    "thermal": THERMAL,
    "structure": STRUCTURE,
    "volumes": {str(sc): volume(sc) for sc in (50, 100, 200, 500)},
    "presentation": {"defaultPose": "stored", "defaultClip": "lift", "defaultScale": 50},
    "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
    "completion": "authored",
}

if __name__ == "__main__":
    with open(OUT, "w", encoding="utf-8") as handle:
        json.dump({"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": ASSET}, handle, ensure_ascii=False, indent=1)
        handle.write("\n")
    print(f"[DEBUG] wrote {OUT}")
    print(f"[DEBUG] mass {MASS:.2f} kg (window {MASS_WIN:.2f}, vent {MASS_VENT:.2f}, latch {MASS_LATCH:.3f}); com ({X_COM:.4f}, {Y_COM:.4f}, {Z_COM:.4f}); hang {HANG:.3f} deg; height {height_stored():.3f} m")
    print(f"[DEBUG] areas by hand: glass {GLASS_AREA:.3f}, steel {STEEL_AREA:.3f}, putty {PUTTY_AREA:.3f}, bearers {BEARER_AREA:.3f} m2")
    for name, sec, f in (("T35", T35, lambda: t_prof(0, T35, 0)), ("T30", T30, lambda: t_prof(0, T30, 0)), ("L40x5", L40, lambda: l_prof(0, 1, L40, -0.04, 0)), ("L30x4", L30, lambda: l_prof(0, 1, L30, -0.03, 0))):
        a = abs(area(f()))
        print(f"[DEBUG] section {name}: model {a * 1e4:.3f} cm2, table {sec['a'] * 1e4:.2f} cm2, {100 * (a / sec['a'] - 1):+.1f} %; model {a * RHO_ST:.3f} kg/m, table {sec['kgm']} kg/m")
    for group, name in ((G_WIN, "window"), (G_VENT, "vent"), (G_LATCH, "latch")):
        for key, m in group.rows.items():
            print(f"[DEBUG] {name}: {key} {m:.2f} kg")
