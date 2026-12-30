#!/usr/bin/env python3
"""🪟️ Authors the staffage asset `reclaimed-glazing-rack`: ten reclaimed double insulating glass units 1.2 x 2.0 m (4/16/4) leaning at 5 degrees on both sides of a steel A-frame glass rack.

Every number of the document is chosen here by hand and written once to `🔣️.json` next to this file; run `python3 author-reclaimed-glazing-rack.py`.

@see ../../brief.md — the asset contract of this ticket
@see ../../reports/reclaimed-glazing-rack.md — reference table and measurements
"""
import json
import math
import os

from texts import DECISIONS_2D, DECISIONS_3D, TEXT

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "🔣️.json")

LEAN = 5.0
S5, C5 = math.sin(math.radians(LEAN)), math.cos(math.radians(LEAN))
GW, GH = 1.2, 2.0
PANE, CAV = 0.004, 0.016
UNIT = PANE + CAV + PANE
FOAM = 0.002
PITCH = UNIT + FOAM
BAND = 0.012
STRAP_T, STRAP_W = 0.003, 0.05
STRAP_U = (0.725, 1.425)
N_FRONT, N_BACK = 4, 5
D_FRONT = N_FRONT * UNIT + (N_FRONT - 1) * FOAM
D_BACK = N_BACK * UNIT + (N_BACK - 1) * FOAM
HERO_D0 = D_FRONT + STRAP_T
HERO_D1 = HERO_D0 + UNIT
RUB = 0.015
TUBE = 0.05
POST_BACK = -(RUB + TUBE)
POST_TOP = 1.80
SEAT_T = 0.05
SEAT_D = 0.135
SEAT_U0 = -(RUB + SEAT_T)
RUN_L, RUN_H, RUN_T = 1.10, 0.10, 0.05
XC = RUN_L / 2
TZ = 0.60
ZO = TZ + TUBE / 2
ZI = TZ - TUBE / 2
RAIL = 0.04
RAIL_U = (0.5, 1.5)
TIE_U = (0.90, 1.75)
BASE_TUBE = 0.06
RUN_END_D = 0.145
RUN_IN_D = -0.075
CXF = RUN_L - SEAT_U0 * S5 - RUN_END_D * C5
CY = RUN_H - SEAT_U0 * C5 - RUN_END_D * S5
HC = CXF - XC
RHO_GLASS, RHO_SEAL, RHO_FOAM, RHO_RUBBER, RHO_SIL = 2500.0, 1330.0, 30.0, 1150.0, 1100.0
BEAD = 0.008
BEADS = {"edge": (0.35, 1.55, -0.588), "top": (-0.5, 0.1, 1.988)}
TRAVEL, LIFT_X, LIFT_Y, SILL = 2.4, 0.5, 0.45, 0.08
QP, CPE_D, CPE_A = 650.0, 0.8, -1.2
BLOCK_T, BLOCK_L, BLOCK_Z = 0.005, 0.12, 0.45
FR_W = SILL - BLOCK_T
FR_LIP = 0.018
FR_BEAD = 0.022
FR_D = FR_BEAD + UNIT + FR_BEAD
FR_RB = GW / 2 + BLOCK_T
FR_HW = FR_RB + FR_W
FR_H = GH + 2 * SILL
FR_X0 = RUN_L
RHO_TIMBER, RHO_BLOCK = 520.0, 910.0
PLATE_SHARE = GW ** 4 / (GH ** 4 + GW ** 4)
FEATURE = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}


class Comma(float):
    """🇩🇪️ A number that formats with a decimal comma."""

    def __format__(self, spec):
        return float.__format__(self, spec).replace(".", ",")


def T(key, **values):
    """🗣️ A bilingual text of the text table, English first, with the numbers of this script filled in."""
    en, de = TEXT[key]
    return {"en": en.format(**values), "de": de.format(**{k: Comma(v) for k, v in values.items()})}


def r(x, n=5):
    """🎯️ A number rounded for the document."""
    return round(x + 0.0, n)


def W(s, u, d):
    """🧭️ World point of a side frame: `s` +1 front (ahead), -1 back; `u` up the leaning glass from the seat, `d` outwards from the rubber face."""
    return (XC + s * HC - s * u * S5 + s * d * C5, CY + u * C5 + d * S5)


def wr(s, u0, u1, d0, d1):
    """⬛️ World corners of a rectangle of a side frame."""
    return [W(s, u0, d0), W(s, u1, d0), W(s, u1, d1), W(s, u0, d1)]


def lr(s, u0, u1, d0, d1):
    """⬛️ Bone-local corners (u, v) of the same rectangle on the pack bone of that side (v = -s d)."""
    return [(u0, -s * d0), (u1, -s * d0), (u1, -s * d1), (u0, -s * d1)]


def hr(u0, u1, t0, t1):
    """⬛️ Bone-local corners on the lifted unit: `t` is the depth from its rack-side face outwards."""
    return [(u0, -t0), (u1, -t0), (u1, -t1), (u0, -t1)]


def ccw(points):
    """🔄️ The polygon in counter-clockwise order."""
    a = sum(points[i][0] * points[(i + 1) % len(points)][1] - points[(i + 1) % len(points)][0] * points[i][1] for i in range(len(points)))
    return list(points) if a > 0 else list(reversed(points))


RUNNER = [(0.0, 0.0), (RUN_L, 0.0), (RUN_L, RUN_H), W(1, SEAT_U0, RUN_IN_D), W(-1, SEAT_U0, RUN_IN_D), (0.0, RUN_H)]
Y_FLAT = RUNNER[3][1]


def tie(u0, u1, d=POST_BACK):
    """➖️ A cross tie between the two posts of a trestle from height u0 to u1 on the post axis."""
    return [W(-1, u0, d), W(1, u0, d), W(1, u1, d), W(-1, u1, d)]


HEAD_Y = (W(1, TIE_U[1], POST_BACK)[1] + W(1, POST_TOP, POST_BACK)[1]) / 2
HEIGHT = W(1, GH, HERO_D1)[1]
PIVOT = W(1, 0.0, HERO_D0)

KGM = {"shs50": 4.25, "shs40": 3.30, "rhs100": 8.59, "rhs150": 11.7, "shs60": 5.19}
TIE_LEN = [abs(W(1, u, POST_BACK)[0] - W(-1, u, POST_BACK)[0]) for u in (TIE_U[0] + 0.025, TIE_U[1] + 0.025)]
STEEL_PARTS = [
    ("posts", 4, POST_TOP - SEAT_U0, KGM["shs50"], XC, (CY + (POST_TOP + SEAT_U0) / 2 * C5)),
    ("runners", 2, RUN_L, KGM["rhs100"], XC, 0.045),
    ("seats", 2, 2 * ZO, KGM["rhs150"], XC, W(1, SEAT_U0 + SEAT_T / 2, SEAT_D / 2)[1]),
    ("rails-low", 2, 2 * ZI, KGM["shs40"], XC, W(1, RAIL_U[0], -0.035)[1]),
    ("rails-high", 2, 2 * ZI, KGM["shs40"], XC, W(1, RAIL_U[1], -0.035)[1]),
    ("mid-ties", 2, TIE_LEN[0], KGM["shs50"], XC, W(1, TIE_U[0] + 0.025, 0)[1]),
    ("head-ties", 2, TIE_LEN[1], KGM["shs50"], XC, HEAD_Y),
    ("top-tube", 1, 2 * ZI, KGM["shs50"], XC, HEAD_Y),
    ("base-tube", 1, 2 * ZI, KGM["shs60"], XC, BASE_TUBE / 2),
]
RUBBER_VOL = 2 * SEAT_D * RUB * 2 * ZO + 4 * POST_TOP * RUB * TUBE + 4 * 2 * ZI * RUB * RAIL
STRAP_KG = 1.3
M_STEEL = sum(n * length * kgm for _, n, length, kgm, _, _ in STEEL_PARTS)
M_RUBBER = RUBBER_VOL * RHO_RUBBER
M_RACK = M_STEEL + M_RUBBER + 4 * STRAP_KG
Y_RACK = (sum(n * length * kgm * y for _, n, length, kgm, _, y in STEEL_PARTS) + M_RUBBER * 0.75 + 4 * STRAP_KG * W(1, 1.1, 0)[1]) / M_RACK
SEAL_VOL = (GW * GH - (GW - 2 * BAND) * (GH - 2 * BAND)) * CAV
M_GLASS = 2 * GW * GH * PANE * RHO_GLASS
M_SEAL = SEAL_VOL * RHO_SEAL
M_UNIT_PLAIN = M_GLASS + M_SEAL
M_BEADS = sum(BEAD * BEAD * (b[1] - b[0]) * RHO_SIL for b in BEADS.values())
M_HERO = M_UNIT_PLAIN + M_BEADS
M_FOAM = GW * GH * FOAM * RHO_FOAM
FR_CORE_VOL = (2 * FR_HW * FR_H - 2 * FR_RB * (FR_H - 2 * FR_W)) * FR_D
FR_LIP_VOL = 2 * (2 * FR_RB * (FR_H - 2 * FR_W) - 2 * (FR_RB - FR_LIP) * (FR_H - 2 * FR_W - 2 * FR_LIP)) * FR_BEAD
M_BLOCKS = 2 * BLOCK_L * BLOCK_T * UNIT * RHO_BLOCK
M_FRAME = (FR_CORE_VOL + FR_LIP_VOL) * RHO_TIMBER + M_BLOCKS
FR_X1 = PIVOT[0] + TRAVEL + FR_BEAD + UNIT
M_FRONT = N_FRONT * M_UNIT_PLAIN + (N_FRONT - 1) * M_FOAM
M_BACK = N_BACK * M_UNIT_PLAIN + (N_BACK - 1) * M_FOAM
MASS = M_RACK + M_HERO + M_FRONT + M_BACK + M_FRAME

SEC_A = 2 * GW * PANE
SEC_I = 2 * GW * PANE ** 3 / 12
A_UNIT_GLASS = 2 * GW * GH + 2 * 2 * (GW + GH) * PANE
A_UNIT_SEAL = 2 * (GW + GH) * CAV + sum(3 * BEAD * (b[1] - b[0]) + 2 * BEAD * BEAD for b in BEADS.values())
A_PACK_GLASS = 4 * GW * GH + 2 * (N_FRONT + N_BACK) * 2 * (GW + GH) * PANE
A_PACK_SEAL = (N_FRONT + N_BACK) * 2 * (GW + GH) * CAV
A_RUBBER = 2 * (2 * SEAT_D * 2 * ZO + 2 * RUB * 2 * ZO + 2 * SEAT_D * RUB) + 4 * (2 * POST_TOP * TUBE + 2 * POST_TOP * RUB + 2 * TUBE * RUB) + 4 * (2 * 2 * ZI * RAIL + 2 * 2 * ZI * RUB)
A_STRAPS = 0.0
for depth in (D_FRONT, D_BACK):
    per = 2 * (2 * (ZO + STRAP_T) + depth - POST_BACK + 2 * STRAP_T)
    A_STRAPS += 2 * (2 * per * STRAP_W + 2 * per * STRAP_T)
A_RACK = 4.62
A_FRAME = 2.38
WIND_P = -QP * CPE_D * GW * PLATE_SHARE
WIND_S = -QP * CPE_A * GW * PLATE_SHARE
R_CAV = 0.17
U_G = 1 / (0.13 + 2 * PANE / 1.0 + R_CAV + 0.04)
NUM = dict(frame=M_FRAME, fl=FR_H, fw=2 * FR_HW, lean=LEAN, mass=MASS, rack=M_RACK, steel=M_STEEL, unit=M_HERO, plain=M_UNIT_PLAIN, front=M_FRONT, back=M_BACK, height=HEIGHT, travel=TRAVEL, lifty=LIFT_Y, liftx=LIFT_X, sill=SILL * 1000, ug=U_G, share=PLATE_SHARE * 100, wp=abs(WIND_P), ws=abs(WIND_S), qd=QP * CPE_D / 1000, qa=-QP * CPE_A / 1000, seci=SEC_I * 1e8, mp=abs(WIND_P) * GH ** 2 / 8, sp=abs(WIND_S) * GH ** 2 / 8 * (PANE / 2) / SEC_I / 1e6)

MATERIALS = [
    {"id": "float-glass", "title": T("m-glass"), "emissivity": 0.837, "solarAbsorptivity": 0.12, "densityKgM3": RHO_GLASS, "conductivityWmK": 1.0, "specificHeatJKgK": 750, "elasticModulusPa": 70e9, "strengthPa": 45e6, "source": "literature", "reference": "en-572-1"},
    {"id": "cavity-air", "title": T("m-cavity"), "emissivity": 0.837, "solarAbsorptivity": 0.0, "conductivityWmK": r(CAV / R_CAV, 4), "source": "literature", "reference": "en-iso-6946"},
    {"id": "edge-seal", "title": T("m-seal"), "emissivity": 0.92, "solarAbsorptivity": 0.9, "densityKgM3": RHO_SEAL, "conductivityWmK": 0.4, "specificHeatJKgK": 1000, "source": "authored-estimate", "reference": "en-iso-10456"},
    {"id": "sealant-remnant", "title": T("m-remnant"), "emissivity": 0.92, "solarAbsorptivity": 0.75, "densityKgM3": RHO_SIL, "conductivityWmK": 0.35, "specificHeatJKgK": 1000, "source": "authored-estimate", "reference": "en-iso-10456"},
    {"id": "interleaf-foam", "title": T("m-foam"), "emissivity": 0.9, "solarAbsorptivity": 0.3, "densityKgM3": RHO_FOAM, "conductivityWmK": 0.05, "specificHeatJKgK": 2300, "source": "authored-estimate", "reference": "en-iso-10456"},
    {"id": "rack-steel", "title": T("m-steel"), "emissivity": 0.9, "solarAbsorptivity": 0.7, "densityKgM3": 7850, "conductivityWmK": 50, "specificHeatJKgK": 450, "elasticModulusPa": 210e9, "strengthPa": 235e6, "source": "literature", "reference": "en-10025-2"},
    {"id": "epdm-rubber", "title": T("m-rubber"), "emissivity": 0.93, "solarAbsorptivity": 0.9, "densityKgM3": RHO_RUBBER, "conductivityWmK": 0.25, "specificHeatJKgK": 1000, "source": "literature", "reference": "en-iso-10456"},
    {"id": "frame-timber", "title": T("m-timber"), "emissivity": 0.9, "solarAbsorptivity": 0.45, "densityKgM3": RHO_TIMBER, "conductivityWmK": 0.13, "specificHeatJKgK": 1600, "elasticModulusPa": 11e9, "strengthPa": 24e6, "source": "literature", "reference": "en-338"},
    {"id": "setting-block", "title": T("m-block"), "emissivity": 0.9, "solarAbsorptivity": 0.8, "densityKgM3": RHO_BLOCK, "conductivityWmK": 0.22, "specificHeatJKgK": 1800, "source": "authored-estimate", "reference": "en-iso-10456"},
    {"id": "strap-polyester", "title": T("m-strap"), "emissivity": 0.9, "solarAbsorptivity": 0.6, "densityKgM3": 1380, "conductivityWmK": 0.25, "specificHeatJKgK": 1300, "source": "authored-estimate", "reference": "en-12195-2"},
]

REFERENCES = [{"id": key[4:], "citation": TEXT[key][0]} for key in TEXT if key.startswith("ref-")]

BONES = [
    {"id": "rack", "parent": None, "title": T("b-rack", **NUM), "x": 0, "y": 0, "angleDeg": 0, "lengthM": RUN_L, "joint": {"type": "fixed"}, "mass": {"kg": r(M_RACK, 3), "comX": r(XC, 4), "comY": r(Y_RACK, 4), "distribution": "uniform", "source": "authored-estimate", "reference": "en-10219-2"}},
    {"id": "pack-front", "parent": "rack", "title": T("b-pack-front", **NUM), "x": r(XC + HC), "y": r(CY), "angleDeg": 90 + LEAN, "lengthM": GH, "joint": {"type": "fixed"}, "mass": {"kg": r(M_FRONT, 3), "comX": GH / 2, "comY": r(-D_FRONT / 2), "distribution": "uniform", "source": "authored-estimate", "reference": "en-572-1"}},
    {"id": "pack-back", "parent": "rack", "title": T("b-pack-back", **NUM), "x": r(XC - HC), "y": r(CY), "angleDeg": 90 - LEAN, "lengthM": GH, "joint": {"type": "fixed"}, "mass": {"kg": r(M_BACK, 3), "comX": GH / 2, "comY": r(D_BACK / 2), "distribution": "uniform", "source": "authored-estimate", "reference": "en-572-1"}},
    {"id": "strap-front", "parent": "rack", "title": T("b-strap-front"), "x": r(XC + HC), "y": r(CY), "angleDeg": 90 + LEAN, "lengthM": 0.05, "joint": {"type": "fixed"}},
    {"id": "strap-back", "parent": "rack", "title": T("b-strap-back"), "x": r(XC - HC), "y": r(CY), "angleDeg": 90 - LEAN, "lengthM": 0.05, "joint": {"type": "fixed"}},
    {"id": "travel", "parent": "rack", "title": T("b-travel"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": 3.0}},
    {"id": "hoist", "parent": "travel", "title": T("b-hoist"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 90, "minM": -0.1, "maxM": 1.0}},
    {"id": "unit", "parent": "hoist", "title": T("b-unit", **NUM), "x": r(PIVOT[0]), "y": r(PIVOT[1]), "angleDeg": 90 + LEAN, "lengthM": GH, "joint": {"type": "revolute", "minDeg": -LEAN, "maxDeg": 0},
     "mass": {"kg": r(M_HERO, 3), "comX": GH / 2, "comY": r(-UNIT / 2), "distribution": "uniform", "source": "authored-estimate", "reference": "en-572-1"},
     "section": {"areaM2": r(SEC_A, 6), "secondMomentM4": r(SEC_I, 12), "extremeFibreM": PANE / 2, "material": "float-glass", "title": T("b-unit-section")}},
    {"id": "frame-travel", "parent": "rack", "title": T("b-frame-travel"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": 3.0}},
    {"id": "frame", "parent": "frame-travel", "title": T("b-frame", **NUM), "x": FR_X0, "y": 0, "angleDeg": 0, "lengthM": FR_H, "joint": {"type": "revolute", "minDeg": 0, "maxDeg": 90},
     "mass": {"kg": r(M_FRAME, 3), "comX": FR_H / 2, "comY": FR_D / 2, "distribution": "uniform", "source": "authored-estimate", "reference": "en-338"}},
]

FEET = [("front-right", RUN_L - 0.05, -TZ), ("front-left", RUN_L - 0.05, TZ), ("back-right", 0.05, -TZ), ("back-left", 0.05, TZ)]
PADS = [("a", 1.0, -0.3), ("b", 1.0, 0.3), ("c", 1.5, -0.3), ("d", 1.5, 0.3)]
ANCHORS = [{"id": f"foot-{n}", "bone": "rack", "x": x, "y": 0, "z": z, "kind": "contact", "title": T(f"a-foot-{n}"), "support": "contact", "normalDeg": 90, "footprintLengthM": 0.1, "footprintWidthM": RUN_T, "frictionCoefficient": 0.5} for n, x, z in FEET]
ANCHORS += [{"id": f"suction-pad-{n}", "bone": "unit", "x": u, "y": -UNIT, "z": z, "kind": "support", "title": T(f"a-pad-{n}"), "support": "pin"} for n, u, z in PADS]
ANCHORS += [{"id": f"setting-block-{n}", "bone": "unit", "x": 0, "y": -UNIT / 2, "z": z, "kind": "contact", "title": T(f"a-block-{n}"), "support": "contact", "normalDeg": 90, "footprintLengthM": UNIT, "footprintWidthM": BLOCK_L, "frictionCoefficient": 0.5} for n, z in (("a", -BLOCK_Z), ("b", BLOCK_Z))]
ANCHORS += [{"id": f"rebate-{n}", "bone": "unit", "x": u, "y": -UNIT / 2, "z": 0, "kind": "support", "title": T(f"a-rebate-{n}"), "support": "roller", "normalDeg": 0} for n, u in (("bottom", 0.008), ("top", GH - 0.008))]

FR_ZA = FR_HW - FR_W / 2
for n, z in (("right", -FR_ZA), ("left", FR_ZA)):
    ANCHORS.append({"id": f"frame-foot-{n}", "bone": "frame", "x": 0, "y": 0, "z": r(z), "kind": "contact", "title": T(f"a-frame-foot-{n}"), "support": "contact", "normalDeg": 90, "footprintLengthM": FR_D, "footprintWidthM": FR_W, "frictionCoefficient": 0.5})
    ANCHORS.append({"id": f"frame-rest-{n}", "bone": "frame", "x": FR_H, "y": 0, "z": r(z), "kind": "contact", "title": T(f"a-frame-rest-{n}"), "support": "contact", "normalDeg": 90, "footprintLengthM": FR_W, "footprintWidthM": FR_W, "frictionCoefficient": 0.5})
    ANCHORS.append({"id": f"frame-fixing-{n}", "bone": "frame", "x": r(FR_H - FR_W / 2), "y": FR_D / 2, "z": r(z), "kind": "support", "title": T(f"a-frame-fixing-{n}"), "support": "roller", "normalDeg": 0})

FOOT_IDS = [f"foot-{n}" for n, _, _ in FEET]
LAID_IDS = ["frame-foot-right", "frame-foot-left", "frame-rest-right", "frame-rest-left"]
FIXED_IDS = ["frame-foot-right", "frame-foot-left", "frame-fixing-right", "frame-fixing-left"]
PAD_IDS = [f"suction-pad-{n}" for n, _, _ in PADS]
SET_IDS = ["setting-block-a", "setting-block-b", "rebate-bottom", "rebate-top"]


def binding(**over):
    """🌡️ The thermal binding of a pose: every region with its yard default, overrides by region id."""
    base = {
        "unit-glass": {"exposedFraction": 0.5, "sunlitFraction": 0.35},
        "unit-edge-seal": {"exposedFraction": 0.9, "sunlitFraction": 0.2},
        "pack-glass": {"exposedFraction": 0.75, "sunlitFraction": 0.2},
        "pack-edge-seal": {"exposedFraction": 0.9, "sunlitFraction": 0.2},
        "rack-frame": {"exposedFraction": 0.9, "sunlitFraction": 0.2},
        "rubber-pads": {"exposedFraction": 0.35, "sunlitFraction": 0.05},
        "straps": {"exposedFraction": 0.5, "sunlitFraction": 0.3},
        "glazing-frame": {"exposedFraction": 0.7, "sunlitFraction": 0.3, "contact": {"fraction": 0.3, "tempC": 14}},
    }
    for key, value in over.items():
        base[key.replace("_", "-")] = value
    return {"regions": base, "emitters": {}}


LIFTED_T = dict(unit_glass={"exposedFraction": 1, "sunlitFraction": 0.4}, unit_edge_seal={"exposedFraction": 1, "sunlitFraction": 0.3}, pack_glass={"exposedFraction": 1, "sunlitFraction": 0.3})
SET_T = dict(unit_glass={"exposedFraction": 0.5, "sunlitFraction": 0.35, "contact": {"fraction": 0.5, "tempC": 20}}, unit_edge_seal={"exposedFraction": 0, "sunlitFraction": 0, "contact": {"fraction": 1, "tempC": 12}}, pack_glass={"exposedFraction": 1, "sunlitFraction": 0.3}, glazing_frame={"exposedFraction": 0.6, "sunlitFraction": 0.3, "contact": {"fraction": 0.4, "tempC": 15}})
STORED_B = {}
LIFTED_B = {"travel": {"dx": LIFT_X}, "hoist": {"dy": LIFT_Y}, "unit": {"angleDeg": -LEAN}}
SET_B = {"travel": {"dx": TRAVEL}, "hoist": {"dy": r(SILL - PIVOT[1])}, "unit": {"angleDeg": -LEAN}, "frame-travel": {"dx": r(FR_X1 - FR_X0)}, "frame": {"angleDeg": 90}}


def wind(id_, w):
    """🌬️ The share of the wind that the pane carries over its height, as a line load across the plumb unit."""
    return {"id": id_, "kind": "wind", "title": T(f"l-{id_}", **NUM), "fxN": 0, "fyN": 0, "distributed": {"bone": "unit", "fromM": 0, "toM": GH, "wxNPerM": r(w, 2), "wyNPerM": 0}, "source": "literature", "reference": "en-1991-1-4"}


def pose(id_, bones, contacts, thermal, loads=()):
    """🧍️ A named pose."""
    return {"id": id_, "title": T(f"p-{id_}"), "description": T(f"p-{id_}-d", **NUM), "bones": bones, "ground": "authored", "contacts": contacts, "thermal": thermal, "loads": list(loads)}


POSES = [
    pose("stored", STORED_B, FOOT_IDS + LAID_IDS, binding()),
    pose("lifted", LIFTED_B, FOOT_IDS + LAID_IDS + PAD_IDS, binding(**LIFTED_T)),
    pose("reinstalled", SET_B, FOOT_IDS + FIXED_IDS + SET_IDS, binding(**SET_T)),
    pose("reinstalled-wind-pressure", SET_B, FOOT_IDS + FIXED_IDS + SET_IDS, binding(**SET_T), [wind("wind-pressure", WIND_P)]),
    pose("reinstalled-wind-suction", SET_B, FOOT_IDS + FIXED_IDS + SET_IDS, binding(**SET_T), [wind("wind-suction", WIND_S)]),
]


def spans(ids, a, b):
    """🦶️ Contact spans of several anchors over one interval."""
    return [{"anchor": i, "fromS": a, "toS": b} for i in ids]


CLIPS = [
    {"id": "lift", "title": T("c-lift"), "description": T("c-lift-d", **NUM), "durationS": 10, "fps": 25, "loop": False, "rootMotion": "none", "keys": [
        {"t": 0, "pose": "stored", "ease": "smooth"},
        {"t": 2, "pose": "stored", "ease": "smooth"},
        {"t": 4, "pose": "stored", "ease": "smooth", "bones": {"unit": {"angleDeg": -LEAN}}},
        {"t": 6, "pose": "lifted", "ease": "smooth", "bones": {"travel": {"dx": 0.06}, "hoist": {"dy": 0.12}}},
        {"t": 10, "pose": "lifted", "ease": "smooth"}],
     "contacts": spans(FOOT_IDS + LAID_IDS, 0, 10) + spans(PAD_IDS, 2, 10),
     "phases": [{"id": "attach", "fromS": 0, "toS": 2, "title": T("c-lift-attach")}, {"id": "upright", "fromS": 2, "toS": 4, "title": T("c-lift-upright")}, {"id": "hoist", "fromS": 4, "toS": 10, "title": T("c-lift-hoist")}],
     "events": [{"t": 2, "kind": "contact-on", "title": T("c-lift-on"), "target": "suction-pad-a"}, {"t": 4.1, "kind": "motion", "title": T("c-lift-off")}], "tracks": []},
    {"id": "wind-gust", "title": T("c-gust"), "description": T("c-gust-d", **NUM), "durationS": 6, "fps": 25, "loop": False, "rootMotion": "none", "keys": [{"t": 0, "pose": "reinstalled-wind-suction", "ease": "smooth"}, {"t": 6, "pose": "reinstalled-wind-suction", "ease": "smooth"}],
     "contacts": spans(FOOT_IDS + FIXED_IDS + SET_IDS, 0, 6), "phases": [{"id": "gust", "fromS": 0, "toS": 6, "title": T("c-gust-phase")}], "events": [{"t": 3, "kind": "load-on", "title": T("c-gust-peak")}],
     "tracks": [{"target": "load:wind-suction", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 3, "v": 1}, {"t": 6, "v": 0}]}]},
    {"id": "sun-passing", "title": T("c-sun"), "description": T("c-sun-d"), "durationS": 12, "fps": 25, "loop": True, "rootMotion": "none", "keys": [{"t": 0, "pose": "reinstalled", "ease": "smooth"}, {"t": 12, "pose": "reinstalled", "ease": "smooth"}],
     "contacts": spans(FOOT_IDS + FIXED_IDS + SET_IDS, 0, 12), "phases": [{"id": "day", "fromS": 0, "toS": 12, "title": T("c-sun-phase")}], "events": [{"t": 6, "kind": "thermal", "title": T("c-sun-noon")}],
     "tracks": [{"target": "region:unit-glass:sunlitFraction", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 6, "v": 0.5}, {"t": 12, "v": 0}]}]},
]


def layer(id_, kind, material, t, res, cap, source="literature", ref="en-iso-10456"):
    """🧅️ One thermal layer."""
    return {"id": id_, "title": T(f"y-{id_}"), "kind": kind, "material": material, "thicknessM": t, "resistanceM2KW": r(res, 5), "heatCapacityJM2K": r(cap, 1), "source": source, "reference": ref}


L_CAV = layer("cavity", "air-gap", "cavity-air", CAV, R_CAV, 0, "literature", "en-iso-6946")
L_PANE = layer("pane", "glass", "float-glass", PANE, PANE / 1.0, PANE * RHO_GLASS * 750)
L_FOAM = layer("interleaf", "polymer", "interleaf-foam", FOAM, FOAM / 0.05, FOAM * RHO_FOAM * 2300, "authored-estimate")
HC_PANE = PANE * RHO_GLASS * 750


def region(id_, kind, material, area, length, geometry, sky, layers, cap, ref, **extra):
    """🌡️ One passive thermal region."""
    out = {"id": id_, "title": T(f"r-{id_}"), "kind": kind, "model": "passive", "material": material, "areaM2": r(area, 4), "characteristicLengthM": length, "geometry": geometry, "skyViewFactor": sky, "layers": layers, "heatCapacityJM2K": r(cap, 0), "source": "authored-estimate", "reference": ref}
    out.update(extra)
    return out


REGIONS = [
    region("unit-glass", "glazing", "float-glass", A_UNIT_GLASS, GH, "vertical-plate", 0.45, [L_CAV, L_PANE], HC_PANE, "en-673"),
    region("unit-edge-seal", "surface", "edge-seal", A_UNIT_SEAL, CAV, "vertical-plate", 0.4, [], 0.006 * RHO_SEAL * 1000, "en-iso-10456"),
    region("pack-glass", "glazing", "float-glass", A_PACK_GLASS, GH, "vertical-plate", 0.4, [L_FOAM, L_CAV, L_PANE], HC_PANE, "en-673"),
    region("pack-edge-seal", "surface", "edge-seal", A_PACK_SEAL, CAV, "vertical-plate", 0.4, [], 0.006 * RHO_SEAL * 1000, "en-iso-10456"),
    region("rack-frame", "surface", "rack-steel", A_RACK, TUBE, "vertical-plate", 0.4, [], 0.003 * 7850 * 450, "en-iso-10456", ratedPowerW=0, ratedPowerBasis="passive"),
    region("rubber-pads", "surface", "epdm-rubber", A_RUBBER, RUB, "vertical-plate", 0.2, [], RUB * RHO_RUBBER * 1000, "en-iso-10456"),
    region("straps", "surface", "strap-polyester", A_STRAPS, STRAP_W, "vertical-plate", 0.4, [], STRAP_T * 1380 * 1300, "en-12195-2"),
    region("glazing-frame", "surface", "frame-timber", A_FRAME, FR_W, "vertical-plate", 0.4, [], 0.02 * RHO_TIMBER * 1600, "en-iso-10456"),
]

THERMAL = {
    "environment": {"airTempC": 15, "meanRadiantTempC": 15, "skyTempC": 2, "groundTempC": 14, "relativeHumidity": 0.65, "windMS": 2, "windDirectionDeg": 90, "solarWM2": 600, "diffuseFraction": 0.25, "pressurePa": 101325},
    "passengers": [], "operating": [], "regions": REGIONS, "emitters": [],
    "assumptions": [T("t-1", **NUM), T("t-2", **NUM), T("t-3", **NUM), T("t-4", **NUM), T("t-5", **NUM)],
}
STRUCTURE = {"gravityMS2": 9.81, "dynamics": "quasi-static", "supports": [], "clinical": False, "assumptions": [T("s-1", **NUM), T("s-2", **NUM), T("s-3", **NUM), T("s-4", **NUM), T("s-5", **NUM)]}

PENS = {
    50: {"body": 0.35, "detail": 0.18, "texture": 0.1, "glazing": 0.13, "ground": 0.5},
    100: {"body": 0.25, "detail": 0.13, "texture": 0.1, "glazing": 0.1, "ground": 0.35},
    200: {"body": 0.18, "detail": 0.1, "texture": None, "glazing": 0.1, "ground": 0.25},
    500: {"body": 0.13, "detail": 0.1, "texture": None, "glazing": 0.1, "ground": 0.18},
}
GLASS = {"material": "float-glass"}
STEEL = {"region": "rack-frame", "material": "rack-steel"}
RUBBER = {"region": "rubber-pads", "material": "epdm-rubber"}
STRAP = {"region": "straps", "material": "strap-polyester"}
TIMBER = {"region": "glazing-frame", "material": "frame-timber"}
T_GLASS, T_FACE, T_SEAL, T_STEEL, T_RUBBER, T_STRAP, T_TIMBER, T_RUST = 0.9, 0.86, 0.3, 0.42, 0.18, 0.55, 0.72, 0.24


def pts(points):
    """🔢️ Rounded point pairs."""
    return [[r(p[0]), r(p[1])] for p in points]


def poly(points, closed=True):
    """🔷️ A poly geometry."""
    return {"kind": "poly", "points": pts(points), "closed": closed}


def path(rings):
    """〰️ A path geometry of closed rings (even-odd)."""
    return {"kind": "path", "d": " ".join("M " + " L ".join(f"{r(p[0])} {r(p[1])}" for p in ring) + " Z" for ring in rings)}


def ext(z0, z1):
    """🌀️ A lateral extruded solid hint between two rest world z positions."""
    return {"kind": "extruded", "sweep": "w", "z0": r(z0), "z1": r(z1)}


class Sheet:
    """📄️ The three views of one scale while they are drawn."""

    def __init__(self):
        self.views = {"elevation": [], "front": [], "plan": []}

    def add(self, view, id_, bone, role, order, tone, geom, filled=True, pen=None, solid=None, **bind):
        """✏️ One shape in one view."""
        s = {"id": id_, "bone": bone, "role": role, "z": order, "filled": filled, "tone": tone}
        s.update(bind)
        if pen is not None:
            s["penMm"] = pen
        if solid is not None:
            s["solid"] = solid
        s.update(geom)
        self.views[view].append(s)

    def prism(self, id_, bone, role, tone, points, z0, z1, orders, views="efp", pen=None, rings=None, **bind):
        """🧱️ A prismatic part: its side profile in the elevation and the same profile swept laterally in front and plan."""
        geom = path([points] + rings) if rings else poly(points)
        for key, view in (("e", "elevation"), ("f", "front"), ("p", "plan")):
            if key in views:
                self.add(view, id_, bone, role, orders[key], tone, geom, pen=pen, solid=None if key == "e" else ext(z0, z1), **bind)

    def stroke(self, view, id_, bone, role, order, points, pen=None, closed=False, tone=0.3, **bind):
        """〰️ An open or closed unfilled line."""
        self.add(view, id_, bone, role, order, tone, poly(points, closed), filled=False, pen=pen, **bind)


def yw(s, u, d):
    """📏️ World height of a point of a side frame."""
    return W(s, u, d)[1]


def O(e, f, p):
    """🔢️ Painting orders of a part in elevation, front and plan."""
    return {"e": e, "f": f, "p": p}


def trestle_pair(sheet, id_, role, tone, points, orders, views="efp", rings=None, zs=(ZI, ZO), **bind):
    """👯️ A part of both trestles: one elevation shape with its openings, right and left copies in front and plan as the sweep of the outline alone, because an opening of the side profile is none from ahead or from above."""
    if "e" in views:
        sheet.prism(id_, "rack", role, tone, points, -zs[1], -zs[0], orders, "e", rings=rings, **bind)
    for name, z0, z1 in (("right", -zs[1], -zs[0]), ("left", zs[0], zs[1])):
        sheet.prism(f"{id_}-{name}", "rack", role, tone, points, z0, z1, orders, views.replace("e", ""), **bind)


def frame_rect(u0, u1, v1=FR_D):
    """⬛️ Bone-local corners (u, v) of a rectangle of the glazing frame: `u` from the sill edge to the head, `v` through the depth from the bead face."""
    return [(u0, 0.0), (u1, 0.0), (u1, v1), (u0, v1)]


FO = {"e": 8, "f": 8, "p": 8}
LO = {"e": 0, "f": 8.4, "p": 8.4}


def frame_members(g, through, hw0, hw1, face, depth=FR_D):
    """🖼️ The four members of the glazing frame in front view and plan and its jamb face in the side elevation; `through` names the pair that runs through (sill and head, or the jambs)."""
    g.prism("frame-side", "frame", "body", T_TIMBER, frame_rect(0, FR_H, depth), -hw0, -hw1, FO, "e", **TIMBER)
    cross = (-hw0, hw0) if through == "rails" else (-hw1, hw1)
    upright = (face, FR_H - face) if through == "rails" else (0, FR_H)
    for name, u0, u1 in (("sill", 0, face), ("head", FR_H - face, FR_H)):
        g.prism(f"frame-{name}", "frame", "body", T_TIMBER, frame_rect(u0, u1, depth), cross[0], cross[1], FO, "fp", **TIMBER)
    for name, z0, z1 in (("right", -hw0, -hw1), ("left", hw1, hw0)):
        g.prism(f"frame-jamb-{name}", "frame", "body", T_TIMBER, frame_rect(upright[0], upright[1], depth), z0, z1, FO, "fp", **TIMBER)


def frame_lip(g, pen):
    """🖼️ Stop and bead as the lip round the opening in front view and plan: it closes the 5 mm joint between glass and frame, which the stop covers from behind."""
    for name, u0, u1 in (("sill", FR_W, FR_W + FR_LIP), ("head", FR_H - FR_W - FR_LIP, FR_H - FR_W)):
        g.prism(f"frame-lip-{name}", "frame", "body", 0.62, frame_rect(u0, u1), -FR_RB, FR_RB, LO, "fp", pen=pen, **TIMBER)
    for name, z0, z1 in (("right", -FR_RB, -FR_RB + FR_LIP), ("left", FR_RB - FR_LIP, FR_RB)):
        g.prism(f"frame-lip-{name}", "frame", "body", 0.62, frame_rect(FR_W + FR_LIP, FR_H - FR_W - FR_LIP), z0, z1, LO, "fp", pen=pen, **TIMBER)


def frame50(g):
    """🖼️ The glazing frame at 1:50: sill and head run through, the jambs stand between them, stop and bead show as the lip round the opening, the joints as lines on the jamb face."""
    frame_members(g, "rails", FR_HW, FR_RB, FR_W)
    for k, u in enumerate((FR_W, FR_H - FR_W)):
        g.stroke("elevation", f"frame-joint-{k + 1}", "frame", "detail", 8.2, [(u, 0), (u, FR_D)], region="glazing-frame")
    g.stroke("elevation", "frame-bead-edge", "frame", "texture", 8.2, [(FR_W, FR_BEAD), (FR_H - FR_W, FR_BEAD)], region="glazing-frame")
    frame_lip(g, 0.13)


def rust50(g):
    """🟤️ Chipped paint and rust on the rack at 1:50: filled and outlined rust patches where water stands (runner ends, joints, the front of the seat, the top tube) and outlined chips where glass and straps knock the edges."""
    def patch(view, id_, order, points):
        g.add(view, f"rust-{id_}", "rack", "texture", order, T_RUST, poly(points), pen=0.1, **STEEL)
        g.stroke(view, f"rust-{id_}-edge", "rack", "texture", order + 0.05, points, closed=True, region="rack-frame")

    def chip(view, id_, order, points):
        g.stroke(view, f"chip-{id_}", "rack", "texture", order, points, closed=True, region="rack-frame")

    pb = POST_BACK
    y0, y1 = yw(1, TIE_U[0], pb), yw(1, POST_TOP, pb)
    patch("elevation", "runner-front", 3.4, [(1.012, 0), (1.1, 0), (1.1, 0.038), (1.078, 0.05), (1.06, 0.026), (1.035, 0.03), (1.02, 0.012)])
    patch("elevation", "runner-back", 3.4, [(0, 0), (0.072, 0), (0.06, 0.018), (0.036, 0.022), (0.022, 0.044), (0, 0.052)])
    patch("elevation", "mid-tie", 3.4, [(0.5, y0), (0.6, y0), (0.585, y0 + 0.014), (0.55, y0 + 0.02), (0.515, y0 + 0.01)])
    patch("elevation", "head-tie", 3.4, [(0.4, y1), (0.47, y1), (0.455, y1 - 0.015), (0.42, y1 - 0.02)])
    chip("elevation", "runner-top", 3.4, [(0.42, Y_FLAT), (0.5, Y_FLAT), (0.488, Y_FLAT - 0.016), (0.455, Y_FLAT - 0.022), (0.43, Y_FLAT - 0.012)])
    chip("elevation", "post-front", 3.4, [W(1, 1.52, pb), W(1, 1.64, pb), W(1, 1.615, pb + 0.02), W(1, 1.57, pb + 0.027), W(1, 1.535, pb + 0.014)])
    chip("elevation", "post-back-low", 3.4, [W(-1, 0.34, pb), W(-1, 0.44, pb), W(-1, 0.425, pb + 0.022), W(-1, 0.38, pb + 0.028), W(-1, 0.35, pb + 0.012)])
    chip("elevation", "post-back-high", 3.4, [W(-1, 1.2, pb), W(-1, 1.27, pb), W(-1, 1.255, pb + 0.018), W(-1, 1.215, pb + 0.022)])
    patch("front", "seat-right", 3.5, [(-0.43, 0.088), (-0.3, 0.088), (-0.315, 0.104), (-0.36, 0.112), (-0.41, 0.1)])
    patch("front", "seat-left", 3.5, [(0.18, 0.088), (0.27, 0.088), (0.262, 0.1), (0.22, 0.106), (0.19, 0.097)])
    patch("front", "post-left", 3.5, [(0.603, 0.62), (0.624, 0.62), (0.624, 0.71), (0.612, 0.7), (0.605, 0.66)])
    patch("front", "post-right", 3.5, [(-0.624, 1.21), (-0.603, 1.21), (-0.607, 1.27), (-0.624, 1.3)])
    chip("front", "seat-edge-left", 3.5, [(0.44, 0.134), (0.53, 0.134), (0.515, 0.12), (0.47, 0.115), (0.45, 0.124)])
    chip("front", "seat-edge-mid", 3.5, [(-0.12, 0.134), (-0.05, 0.134), (-0.06, 0.122), (-0.1, 0.118)])
    x0, x1 = XC - TUBE / 2, XC + TUBE / 2
    patch("plan", "top-tube-right", 4.6, [(x0, -0.33), (x0 + 0.023, -0.33), (x0 + 0.027, -0.27), (x0 + 0.013, -0.24), (x0, -0.25)])
    patch("plan", "top-tube-left", 4.6, [(x0 + 0.005, 0.42), (x1, 0.42), (x1, 0.47), (x0 + 0.025, 0.48), (x0 + 0.009, 0.45)])
    chip("plan", "top-tube-mid", 4.6, [(x1, 0.1), (x1, 0.19), (x1 - 0.015, 0.17), (x1 - 0.02, 0.13)])
    patch("plan", "head-tie-left", 4.6, [(0.37, 0.578), (0.43, 0.578), (0.42, 0.6), (0.39, 0.612), (0.37, 0.6)])
    patch("plan", "head-tie-right", 4.6, [(0.66, -0.62), (0.73, -0.62), (0.725, -0.6), (0.69, -0.592), (0.665, -0.606)])


def loose_unit(g, pen, **bind):
    """🪟️ The broad face of the loose unit from ahead as an opaque body, because it stands in front of the rack in every pose and hides straps, posts and base tube behind it, and its glazing in plan."""
    geom = hr(0, GH, 0, UNIT)
    g.prism("unit-glass", "unit", "body", T_FACE, geom, -GW / 2, GW / 2, O(0, 5.5, 0), "f", pen=pen, **bind)
    g.prism("unit-glass", "unit", "glazing", T_GLASS, geom, -GW / 2, GW / 2, O(0, 0, 6), "p", pen=None if pen > 0.18 else pen, **bind)


STRAP_RUNS = ("back", "front", "right", "left")


def strap_drawing(g, sb, s, pen):
    """➰️ The two straps of a side as the bands they are, drawn from their own four runs in every view, so that a run seen from its end stays 3 mm thin: the side runs in the elevation, the run across the glass from ahead (the back side behind everything), and from above the runs round the pack over the glass with the run behind the posts under them."""
    def band(view, name, order, runs):
        g.add(view, f"{sb}-{name}", sb, "body", order, T_STRAP, {"kind": "body", "of": [f"{sb}-{run}" for run in runs]}, pen=pen, **STRAP)
    band("elevation", "bands", 6, STRAP_RUNS)
    band("front", "bands", 5 if s == 1 else 0.2, STRAP_RUNS)
    band("plan", "bands", 5.5, STRAP_RUNS[1:])
    band("plan", "band-behind", 3.3, STRAP_RUNS[:1])


def draw50():
    """🖊️ The drawing of 1:50: every tube, rubber profile, unit edge, strap and trace."""
    g = Sheet()
    trestle_pair(g, "runner", "body", 0.36, RUNNER, O(1, 1, 1), **STEEL)
    g.add("plan", "base-tube", "rack", "body", 0.8, T_STEEL, {"kind": "rect", "x": r(XC - BASE_TUBE / 2), "y": -ZI, "w": BASE_TUBE, "h": 2 * ZI}, **STEEL)
    g.add("plan", "top-tube", "rack", "body", 4.2, T_STEEL, {"kind": "rect", "x": r(XC - TUBE / 2), "y": -ZI, "w": TUBE, "h": 2 * ZI}, **STEEL)
    g.add("front", "base-tube", "rack", "body", 0.8, T_STEEL, {"kind": "rect", "x": -ZI, "y": 0, "w": 2 * ZI, "h": BASE_TUBE}, **STEEL)
    trestle_pair(g, "mid-tie", "body", T_STEEL, tie(TIE_U[0], TIE_U[0] + TUBE), O(2, 2, 3), "ep", **STEEL)
    trestle_pair(g, "head-tie", "body", T_STEEL, tie(TIE_U[1], POST_TOP), O(2, 2, 4), "ep", **STEEL)
    for s, n in ((1, "front"), (-1, "back")):
        fr = "efp" if s == 1 else "ep"
        g.prism(f"seat-{n}", "rack", "body", T_STEEL, wr(s, SEAT_U0, -RUB, -RUB, SEAT_D), -ZO, ZO, O(2, 3.2, 2), fr, **STEEL)
        g.prism(f"seat-rubber-{n}", "rack", "body", T_RUBBER, wr(s, -RUB, 0, 0, SEAT_D), -ZO, ZO, O(2.2, 3.4, 2.2), fr, pen=0.13, **RUBBER)
        trestle_pair(g, f"post-{n}", "body", T_STEEL, wr(s, SEAT_U0, POST_TOP, POST_BACK, -RUB), O(3, 1.5, 3.5), fr, **STEEL)
        trestle_pair(g, f"post-rubber-{n}", "body", T_RUBBER, wr(s, 0, POST_TOP, -RUB, 0), O(3.2, 1.6, 3.6), fr, pen=0.13, **RUBBER)
        for k, u in enumerate(RAIL_U):
            g.prism(f"rail-{n}-{k + 1}", "rack", "body", T_STEEL, wr(s, u - RAIL / 2, u + RAIL / 2, POST_BACK + 0.01, -RUB), -ZI, ZI, O(0, 0, 3.2), "p", **STEEL)
        bone, count, depth = (("pack-front", N_FRONT, D_FRONT) if s == 1 else ("pack-back", N_BACK, D_BACK))
        g.prism(f"{bone}-glass", bone, "glazing", T_GLASS, lr(s, 0, GH, 0, depth), -GW / 2, GW / 2, O(4, 3, 5), fr, region="pack-glass", **GLASS)
        for k in range(count):
            d0 = k * PITCH + PANE
            g.prism(f"{bone}-seal-{k + 1}", bone, "body", T_SEAL, lr(s, 0, GH, d0, d0 + CAV), -GW / 2, GW / 2, O(4.5, 0, 0), "e", pen=0.1, region="pack-edge-seal", material="edge-seal")
            g.prism(f"{bone}-top-seal-{k + 1}", bone, "body", T_SEAL, lr(s, GH - BAND, GH, d0, d0 + CAV), -GW / 2, GW / 2, O(0, 0, 7), "p", pen=0.1, region="pack-edge-seal", material="edge-seal")
        sb = "strap-front" if s == 1 else "strap-back"
        strap_drawing(g, sb, s, 0.18)
    g.prism("unit-glass", "unit", "glazing", T_GLASS, hr(0, GH, 0, UNIT), -GW / 2, GW / 2, O(5, 0, 0), "e", region="unit-glass", **GLASS)
    loose_unit(g, 0.25, region="unit-glass", **GLASS)
    g.prism("unit-seal", "unit", "body", T_SEAL, hr(0, GH, PANE, PANE + CAV), -GW / 2, GW / 2, O(5.5, 0, 0), "e", pen=0.1, region="unit-edge-seal", material="edge-seal")
    g.prism("unit-top-seal", "unit", "body", T_SEAL, hr(GH - BAND, GH, PANE, PANE + CAV), -GW / 2, GW / 2, O(0, 0, 7), "p", pen=0.1, region="unit-edge-seal", material="edge-seal")
    e0, e1, ez = BEADS["edge"]
    t0, t1, tu = BEADS["top"]
    g.stroke("elevation", "sealant-remnant-edge", "unit", "detail", 7, [(e0, -UNIT - BEAD / 2), (e1, -UNIT - BEAD / 2)], region="unit-edge-seal")
    ya, yb = yw(1, 0, HERO_D1), yw(1, GH, HERO_D1)
    ins = BAND / 2
    g.stroke("front", "unit-spacer", "unit", "detail", 6, [(-GW / 2 + ins, ya + ins), (GW / 2 - ins, ya + ins), (GW / 2 - ins, yb - ins), (-GW / 2 + ins, yb - ins)], closed=True, region="unit-edge-seal")
    g.stroke("front", "sealant-remnant-edge", "unit", "detail", 7, [(ez, yw(1, e0, HERO_D1)), (ez, yw(1, e1, HERO_D1))], region="unit-edge-seal")
    g.stroke("front", "sealant-remnant-top", "unit", "detail", 7, [(t0, yw(1, tu, HERO_D1)), (t1, yw(1, tu, HERO_D1))], region="unit-edge-seal")
    g.stroke("front", "old-rebate-line-left", "unit", "texture", 7.2, [(0.582, ya + 0.05), (0.580, ya + 0.6), (0.583, ya + 1.2), (0.581, yb - 0.06)], region="unit-glass")
    g.stroke("front", "old-rebate-line-bottom", "unit", "texture", 7.2, [(-0.56, ya + 0.02), (-0.1, ya + 0.021), (0.3, ya + 0.019), (0.57, ya + 0.02)], region="unit-glass")
    g.stroke("front", "label-trace", "unit", "texture", 7.2, [(-0.5, ya + 0.1), (-0.38, ya + 0.1), (-0.38, ya + 0.18), (-0.5, ya + 0.18)], closed=True, region="unit-glass")
    g.stroke("front", "pad-mark-low", "unit", "texture", 7.2, [(-0.36, ya + 0.94), (-0.33, ya + 1.0), (-0.3, ya + 1.06)], region="unit-glass")
    g.stroke("front", "scratch", "unit", "texture", 7.2, [(0.12, ya + 1.32), (0.2, ya + 1.26), (0.33, ya + 1.21)], region="unit-glass")
    rust50(g)
    frame50(g)
    return g.views


def draw100():
    """🖊️ The drawing of 1:100: posts and seats with their rubber, units as blocks, the loose unit as a line of its own thickness."""
    g = Sheet()
    trestle_pair(g, "runner", "body", 0.36, RUNNER, O(1, 1, 1), **STEEL)
    g.add("plan", "base-tube", "rack", "body", 0.8, T_STEEL, {"kind": "rect", "x": r(XC - BASE_TUBE / 2), "y": -ZI, "w": BASE_TUBE, "h": 2 * ZI}, **STEEL)
    g.add("plan", "top-tube", "rack", "body", 4.2, T_STEEL, {"kind": "rect", "x": r(XC - TUBE / 2), "y": -ZI, "w": TUBE, "h": 2 * ZI}, **STEEL)
    g.add("front", "base-tube", "rack", "body", 0.8, T_STEEL, {"kind": "rect", "x": -ZI, "y": 0, "w": 2 * ZI, "h": BASE_TUBE}, **STEEL)
    trestle_pair(g, "mid-tie", "body", T_STEEL, tie(TIE_U[0], TIE_U[0] + TUBE), O(2, 2, 3), "ep", **STEEL)
    trestle_pair(g, "head-tie", "body", T_STEEL, tie(TIE_U[1], POST_TOP), O(2, 2, 4), "ep", **STEEL)
    for s, n in ((1, "front"), (-1, "back")):
        fr = "efp" if s == 1 else "ep"
        g.prism(f"seat-{n}", "rack", "body", T_STEEL, wr(s, SEAT_U0, 0, -RUB, SEAT_D), -ZO, ZO, O(2, 3.2, 2), fr, regions=["rack-frame", "rubber-pads"], material="rack-steel")
        trestle_pair(g, f"post-{n}", "body", T_STEEL, wr(s, SEAT_U0, POST_TOP, POST_BACK, 0), O(3, 1.5, 3.5), fr, regions=["rack-frame", "rubber-pads"], material="rack-steel")
        for k, u in enumerate(RAIL_U):
            g.prism(f"rail-{n}-{k + 1}", "rack", "body", T_STEEL, wr(s, u - RAIL / 2, u + RAIL / 2, POST_BACK + 0.01, 0), -ZI, ZI, O(0, 0, 3.2), "p", regions=["rack-frame", "rubber-pads"], material="rack-steel")
        bone, count, depth = (("pack-front", N_FRONT, D_FRONT) if s == 1 else ("pack-back", N_BACK, D_BACK))
        g.prism(f"{bone}-glass", bone, "glazing", T_GLASS, lr(s, 0, GH, 0, depth), -GW / 2, GW / 2, O(4, 3, 5), fr, regions=["pack-glass", "pack-edge-seal"], **GLASS)
        for k in range(1, count):
            d = k * PITCH - FOAM / 2
            g.stroke("elevation", f"{bone}-joint-{k}", bone, "glazing", 4.5, [(0, -s * d), (GH, -s * d)], region="pack-edge-seal")
        sb = "strap-front" if s == 1 else "strap-back"
        strap_drawing(g, sb, s, 0.13)
    g.stroke("elevation", "unit-edge", "unit", "glazing", 5, [(0, -UNIT / 2), (GH, -UNIT / 2)], pen=0.24, tone=T_SEAL, regions=["unit-glass", "unit-edge-seal"])
    loose_unit(g, 0.18, regions=["unit-glass", "unit-edge-seal"], **GLASS)
    frame_members(g, "rails", FR_HW, FR_RB, FR_W)
    frame_lip(g, 0.1)
    e0, e1, ez = BEADS["edge"]
    g.stroke("elevation", "sealant-remnant-edge", "unit", "texture", 7, [(e0, -UNIT - BEAD / 2), (e1, -UNIT - BEAD / 2)], region="unit-edge-seal")
    ya, yb = yw(1, 0, HERO_D1), yw(1, GH, HERO_D1)
    g.stroke("front", "unit-spacer", "unit", "detail", 6, [(-GW / 2 + 0.01, ya + 0.01), (GW / 2 - 0.01, ya + 0.01), (GW / 2 - 0.01, yb - 0.01), (-GW / 2 + 0.01, yb - 0.01)], closed=True, region="unit-edge-seal")
    g.stroke("front", "sealant-remnant-edge", "unit", "texture", 7, [(ez, yw(1, e0, HERO_D1)), (ez, yw(1, e1, HERO_D1))], region="unit-edge-seal")
    return g.views


POST_200 = -0.07
HEAD_200 = POST_TOP - 0.07
Z200 = (0.60, 0.67)


def trestle_200():
    """🅰️ The outline and the opening of one trestle at 1:200: runner, seats and 70 mm posts and head in one piece."""
    half = [(RUN_L, 0.0), (RUN_L, RUN_H), W(1, SEAT_U0, SEAT_D), W(1, 0, SEAT_D), W(1, 0, 0), W(1, POST_TOP, 0)]
    outline = [(0.0, 0.0)] + half + [(RUN_L - x, y) for x, y in reversed(half[1:])]
    a = (Y_FLAT - CY - POST_200 * S5) / C5
    hole = [W(1, a, POST_200), W(1, HEAD_200, POST_200), W(-1, HEAD_200, POST_200), W(-1, a, POST_200)]
    return outline, hole


def draw200():
    """🖊️ The drawing of 1:200: trestles in one piece with widened posts, packs as masses, the loose unit and the straps as lines."""
    g = Sheet()
    outline, hole = trestle_200()
    both = {"regions": ["rack-frame", "rubber-pads"], "material": "rack-steel"}
    trestle_pair(g, "trestle", "body", T_STEEL, outline, O(1, 1, 1), rings=[hole], zs=Z200, **both)
    g.stroke("plan", "top-tube", "rack", "detail", 4.2, [(XC, -Z200[0]), (XC, Z200[0])], pen=0.25, tone=T_STEEL, region="rack-frame")
    g.stroke("plan", "base-tube", "rack", "detail", 0.8, [(XC, -Z200[0]), (XC, Z200[0])], pen=0.3, tone=T_STEEL, region="rack-frame")
    g.add("front", "base-tube", "rack", "body", 0.8, T_STEEL, {"kind": "rect", "x": -Z200[0], "y": 0, "w": 2 * Z200[0], "h": BASE_TUBE}, **STEEL)
    for s, n in ((1, "front"), (-1, "back")):
        fr = "efp" if s == 1 else "ep"
        g.prism(f"seat-{n}", "rack", "body", T_STEEL, wr(s, SEAT_U0, 0, -RUB, SEAT_D), -Z200[0], Z200[0], O(0, 3.2, 2), fr.replace("e", ""), **both)
        bone, depth = (("pack-front", D_FRONT) if s == 1 else ("pack-back", D_BACK))
        g.prism(f"{bone}-glass", bone, "glazing", T_GLASS, lr(s, 0, GH, 0, depth), -GW / 2, GW / 2, O(4, 3, 5), fr, regions=["pack-glass", "pack-edge-seal"], **GLASS)
        sb = "strap-front" if s == 1 else "strap-back"
        for k, u in enumerate(STRAP_U):
            uc = u + STRAP_W / 2
            g.stroke("elevation", f"{sb}-{k + 1}", sb, "detail", 6, [(uc, -s * POST_BACK), (uc, -s * (depth + STRAP_T))], pen=0.25, tone=T_STRAP, region="straps")
    g.stroke("elevation", "unit-edge", "unit", "glazing", 5, [(0, -UNIT / 2), (GH, -UNIT / 2)], pen=0.12, tone=T_SEAL, regions=["unit-glass", "unit-edge-seal"])
    loose_unit(g, 0.18, regions=["unit-glass", "unit-edge-seal"], **GLASS)
    frame_members(g, "jambs", FR_HW, FR_RB, FR_W)
    return g.views


SEAT_500 = 0.075
Z500 = (0.60, 0.685)
FR_500 = 0.08
POST_500 = -0.075
TUBE_500 = 0.075
HEAD_500 = 0.08


def trestle_500():
    """🅰️ The outline and the opening of one trestle at 1:500: runner, 75 mm seats, 75 mm posts and an 80 mm head in one piece."""
    half = [(RUN_L, 0.0), W(1, -SEAT_500, SEAT_D), W(1, 0, SEAT_D), W(1, 0, 0), W(1, POST_TOP, 0)]
    outline = [(0.0, 0.0)] + half + [(RUN_L - x, y) for x, y in reversed(half[1:])]
    a = (Y_FLAT - CY - POST_500 * S5) / C5
    top = POST_TOP - HEAD_500
    hole = [W(1, a, POST_500), W(1, top, POST_500), W(-1, top, POST_500), W(-1, a, POST_500)]
    return outline, hole


def draw500():
    """🖊️ The drawing of 1:500: each trestle one widened A with its opening, the packs two dark leaning masses, the loose unit a line; faces in front and plan."""
    g = Sheet()
    outline, hole = trestle_500()
    both = {"regions": ["rack-frame", "rubber-pads"], "material": "rack-steel"}
    g.add("elevation", "trestle", "rack", "body", 1, T_STEEL, path([outline, hole]), **both)
    for name, z0, z1 in (("right", -Z500[1], -Z500[0]), ("left", Z500[0], Z500[1])):
        g.prism(f"trestle-{name}", "rack", "body", T_STEEL, outline, z0, z1, O(1, 1, 1), "fp", **both)
    g.add("plan", "base-tube", "rack", "body", 0.8, T_STEEL, {"kind": "rect", "x": r(XC - TUBE_500 / 2), "y": -Z500[0], "w": TUBE_500, "h": 2 * Z500[0]}, **both)
    g.add("front", "base-tube", "rack", "body", 0.8, T_STEEL, {"kind": "rect", "x": -Z500[0], "y": 0, "w": 2 * Z500[0], "h": TUBE_500}, **both)
    g.prism("seat-front", "rack", "body", T_STEEL, wr(1, -SEAT_500, 0, -RUB, SEAT_D), -ZO, ZO, O(0, 3.2, 2), "fp", pen=0.19, **both)
    g.prism("seat-back", "rack", "body", T_STEEL, wr(-1, -SEAT_500, 0, -RUB, SEAT_D), -ZO, ZO, O(0, 2, 2), "p", **both)
    for s, bone, depth in ((1, "pack-front", D_FRONT), (-1, "pack-back", D_BACK)):
        g.prism(f"{bone}-glass", bone, "glazing", T_SEAL, lr(s, 0, GH, 0, depth), -GW / 2, GW / 2, O(4, 3, 5), "e", pen=0.1, regions=["pack-glass", "pack-edge-seal", "straps"], **GLASS)
        g.prism(f"{bone}-glass", bone, "glazing", T_GLASS, lr(s, 0, GH, 0, depth), -GW / 2, GW / 2, O(4, 3, 5), "fp" if s == 1 else "p", regions=["pack-glass", "pack-edge-seal", "straps"], **GLASS)
    g.stroke("elevation", "unit-edge", "unit", "glazing", 5, [(0, -UNIT / 2), (GH, -UNIT / 2)], pen=0.1, tone=T_SEAL, regions=["unit-glass", "unit-edge-seal"])
    loose_unit(g, 0.18, regions=["unit-glass", "unit-edge-seal"], **GLASS)
    frame_members(g, "jambs", FR_HW, GW / 2, FR_500, FR_500)
    return g.views


DRAW = {50: draw50, 100: draw100, 200: draw200, 500: draw500}


def solid(id_, bone, material, tone, kind, role="body", **fields):
    """🧊️ A volume solid of a bone in its rest frame."""
    s = {"id": id_, "kind": kind, "bone": bone, "material": material, "role": role, "tone": tone}
    s.update(fields)
    return s


def box(id_, bone, material, tone, size, at, **extra):
    """📦️ A centred box."""
    return solid(id_, bone, material, tone, "box", size=[r(abs(x)) for x in size], transform={"translation": [r(a) for a in at]}, **extra)


def lbox(id_, bone, s, material, tone, u0, u1, d0, d1, w0, w1, **extra):
    """📦️ A box of a pack bone from its side-frame ranges."""
    return box(id_, bone, material, tone, [u1 - u0, d1 - d0, w1 - w0], [(u0 + u1) / 2, -s * (d0 + d1) / 2, (w0 + w1) / 2], **extra)


def prism(id_, material, tone, points, z0, z1, holes=None, bone="rack", **extra):
    """🔺️ An outline of the side elevation extruded laterally."""
    fields = {"profile": pts(ccw(points)), "plane": "xy", "from": r(z0), "to": r(z1)}
    if holes:
        fields["holes"] = [pts(ccw(h)) for h in holes]
    fields.update(extra)
    return solid(id_, bone, material, tone, "extrude", **fields)


def ring_zx(id_, bone, s, material, tone, d0, d1, band, **extra):
    """🔲️ The edge seal of one unit: a frame in the glass plane, as deep as the cavity."""
    outer = [(-GW / 2, 0), (GW / 2, 0), (GW / 2, GH), (-GW / 2, GH)]
    inner = [(-GW / 2 + band, band), (GW / 2 - band, band), (GW / 2 - band, GH - band), (-GW / 2 + band, GH - band)]
    v0, v1 = sorted((-s * d0, -s * d1))
    return solid(id_, bone, material, tone, "extrude", profile=pts(ccw(outer)), holes=[pts(ccw(inner))], plane="zx", **{"from": r(v0), "to": r(v1)}, **extra)


def strap_bands(bone, s, depth, count=2, prefix="", side=ZO, **extra):
    """➰️ A lashing strap around a pack and its two posts as its four runs: behind the posts, in front of the glass and along both sides, which lie at the outer face `side` of the trestles."""
    zo = side + STRAP_T
    runs = (("back", POST_BACK - STRAP_T, POST_BACK, -zo, zo), ("front", depth, depth + STRAP_T, -zo, zo), ("right", POST_BACK, depth, -zo, -side), ("left", POST_BACK, depth, side, zo))
    if count > 1:
        extra = dict(extra, repeat={"count": count, "translation": [STRAP_U[1] - STRAP_U[0], 0, 0]})
    return [lbox(f"{prefix}{bone}-{name}", bone, s, "strap-polyester", T_STRAP, STRAP_U[0], STRAP_U[0] + STRAP_W, d0, d1, w0, w1, slender=True, **extra) for name, d0, d1, w0, w1 in runs]


PAIR = {"count": 2, "translation": [0, 0, r(2 * TZ)]}


def pair(zs):
    """👯️ Repeat of the right trestle of a coarse scale as the left one."""
    return {"count": 2, "translation": [0, 0, r(zs[0] + zs[1])]}


SIDES = ((1, "front", "pack-front", N_FRONT, D_FRONT, "strap-front"), (-1, "back", "pack-back", N_BACK, D_BACK, "strap-back"))


def ring(id_, material, tone, hw0, u0, u1, hw1, a0, a1, v0, v1, **extra):
    """🖼️ A rectangular ring of the glazing frame in its own plane: outer half width and extent along the bone, half width and extent of the opening, range through the depth."""
    outer = [(-hw0, u0), (hw0, u0), (hw0, u1), (-hw0, u1)]
    inner = [(-hw1, a0), (hw1, a0), (hw1, a1), (-hw1, a1)]
    return solid(id_, "frame", material, tone, "extrude", profile=pts(ccw(outer)), holes=[pts(ccw(inner))], plane="zx", **{"from": r(v0), "to": r(v1)}, **extra)


def frame_lips():
    """🖼️ The fixed stop behind the glass and the glazing bead in front of it, each a ring round the opening."""
    a, b = FR_W, FR_H - FR_W
    return [ring("glazing-frame-stop", "frame-timber", 0.62, FR_RB, a, b, FR_RB - FR_LIP, a + FR_LIP, b - FR_LIP, FR_BEAD + UNIT, FR_D),
            ring("glazing-frame-bead", "frame-timber", 0.62, FR_RB, a, b, FR_RB - FR_LIP, a + FR_LIP, b - FR_LIP, 0, FR_BEAD)]


def frame_body(sc):
    """🖼️ The glazing frame of one scale: four members with stop, bead and setting blocks at 1:50, one core ring with stop and bead at 1:100, one ring at 1:200, one widened ring at 1:500."""
    if sc == 500:
        return [ring("glazing-frame", "frame-timber", T_TIMBER, FR_HW, 0, FR_H, GW / 2, SILL, SILL + GH, 0, FR_500)]
    if sc == 200:
        return [ring("glazing-frame", "frame-timber", T_TIMBER, FR_HW, 0, FR_H, FR_RB, FR_W, FR_H - FR_W, 0, FR_D)]
    if sc == 100:
        return [ring("glazing-frame-core", "frame-timber", T_TIMBER, FR_HW, 0, FR_H, FR_RB, FR_W, FR_H - FR_W, 0, FR_D)] + frame_lips()
    za = FR_HW - FR_W / 2
    return [box("glazing-frame-sill", "frame", "frame-timber", T_TIMBER, [FR_W, FR_D, 2 * FR_HW], [FR_W / 2, FR_D / 2, 0]),
            box("glazing-frame-head", "frame", "frame-timber", T_TIMBER, [FR_W, FR_D, 2 * FR_HW], [FR_H - FR_W / 2, FR_D / 2, 0]),
            box("glazing-frame-jambs", "frame", "frame-timber", T_TIMBER, [FR_H - 2 * FR_W, FR_D, FR_W], [FR_H / 2, FR_D / 2, -za], repeat={"count": 2, "translation": [0, 0, r(2 * za)]}),
            *frame_lips(),
            box("setting-blocks", "frame", "setting-block", 0.3, [BLOCK_T, UNIT, BLOCK_L], [FR_W + BLOCK_T / 2, FR_BEAD + UNIT / 2, -BLOCK_Z], role="detail", slender=True, repeat={"count": 2, "translation": [0, 0, 2 * BLOCK_Z]})]


def step(s, n, pitch=PITCH):
    """🔁️ Repeat of the units of a pack outwards."""
    return {"count": n, "translation": [0, r(-s * pitch), 0]}


def rail_step(s):
    """🔁️ Repeat of the two back rails up a side."""
    return {"count": 2, "translation": [r(-s * (RAIL_U[1] - RAIL_U[0]) * S5), r((RAIL_U[1] - RAIL_U[0]) * C5), 0]}


def body50():
    """🧊️ The body of 1:50: every tube, rubber profile, pane, edge seal, interleaf and strap."""
    out = [prism("runners", "rack-steel", 0.36, RUNNER, -ZO, -ZI, repeat=PAIR),
           prism("mid-ties", "rack-steel", T_STEEL, tie(TIE_U[0], TIE_U[0] + TUBE), -ZO, -ZI, repeat=PAIR),
           prism("head-ties", "rack-steel", T_STEEL, tie(TIE_U[1], POST_TOP), -ZO, -ZI, repeat=PAIR),
           box("top-tube", "rack", "rack-steel", T_STEEL, [TUBE, TUBE, 2 * ZI], [XC, HEAD_Y, 0]),
           box("base-tube", "rack", "rack-steel", T_STEEL, [BASE_TUBE, BASE_TUBE, 2 * ZI], [XC, BASE_TUBE / 2, 0])]
    for s, n, bone, count, depth, sb in SIDES:
        out += [prism(f"posts-{n}", "rack-steel", T_STEEL, wr(s, SEAT_U0, POST_TOP, POST_BACK, -RUB), -ZO, -ZI, repeat=PAIR),
                prism(f"post-rubbers-{n}", "epdm-rubber", T_RUBBER, wr(s, 0, POST_TOP, -RUB, 0), -ZO, -ZI, repeat=PAIR),
                prism(f"seat-{n}", "rack-steel", T_STEEL, wr(s, SEAT_U0, -RUB, -RUB, SEAT_D), -ZO, ZO),
                prism(f"seat-rubber-{n}", "epdm-rubber", T_RUBBER, wr(s, -RUB, 0, 0, SEAT_D), -ZO, ZO),
                prism(f"rails-{n}", "rack-steel", T_STEEL, wr(s, RAIL_U[0] - RAIL / 2, RAIL_U[0] + RAIL / 2, POST_BACK + 0.01, -RUB), -ZI, ZI, repeat=rail_step(s)),
                prism(f"rail-rubbers-{n}", "epdm-rubber", T_RUBBER, wr(s, RAIL_U[0] - RAIL / 2, RAIL_U[0] + RAIL / 2, -RUB, 0), -ZI, ZI, repeat=rail_step(s)),
                lbox(f"{bone}-panes-inner", bone, s, "float-glass", T_GLASS, 0, GH, 0, PANE, -GW / 2, GW / 2, role="glazing", sheet=True, repeat=step(s, count)),
                lbox(f"{bone}-panes-outer", bone, s, "float-glass", T_GLASS, 0, GH, PANE + CAV, UNIT, -GW / 2, GW / 2, role="glazing", sheet=True, repeat=step(s, count)),
                ring_zx(f"{bone}-seals", bone, s, "edge-seal", T_SEAL, PANE, PANE + CAV, BAND, repeat=step(s, count)),
                lbox(f"{bone}-interleaves", bone, s, "interleaf-foam", 0.95, 0, GH, UNIT, PITCH, -GW / 2, GW / 2, sheet=True, repeat=step(s, count - 1)),
                *strap_bands(sb, s, depth)]
    e0, e1, ez = BEADS["edge"]
    t0, t1, tu = BEADS["top"]
    out += [box("unit-pane-inner", "unit", "float-glass", T_GLASS, [GH, PANE, GW], [GH / 2, -PANE / 2, 0], role="glazing", sheet=True),
            box("unit-pane-outer", "unit", "float-glass", T_GLASS, [GH, PANE, GW], [GH / 2, -UNIT + PANE / 2, 0], role="glazing", sheet=True),
            ring_zx("unit-seal", "unit", 1, "edge-seal", T_SEAL, PANE, PANE + CAV, BAND),
            box("sealant-remnant-edge", "unit", "sealant-remnant", 0.6, [e1 - e0, BEAD, BEAD], [(e0 + e1) / 2, -UNIT - BEAD / 2, ez], role="detail", slender=True),
            box("sealant-remnant-top", "unit", "sealant-remnant", 0.6, [BEAD, BEAD, t1 - t0], [tu, -UNIT - BEAD / 2, (t0 + t1) / 2], role="detail", slender=True)]
    return out + frame_body(50)


def body100():
    """🧊️ The body of 1:100: posts, seats and rails with their rubber in one piece each, every unit one block."""
    out = [prism("runners", "rack-steel", 0.36, RUNNER, -ZO, -ZI, repeat=PAIR),
           prism("mid-ties", "rack-steel", T_STEEL, tie(TIE_U[0], TIE_U[0] + TUBE), -ZO, -ZI, repeat=PAIR),
           prism("head-ties", "rack-steel", T_STEEL, tie(TIE_U[1], POST_TOP), -ZO, -ZI, repeat=PAIR),
           box("top-tube", "rack", "rack-steel", T_STEEL, [TUBE, TUBE, 2 * ZI], [XC, HEAD_Y, 0]),
           box("base-tube", "rack", "rack-steel", T_STEEL, [BASE_TUBE, BASE_TUBE, 2 * ZI], [XC, BASE_TUBE / 2, 0])]
    for s, n, bone, count, depth, sb in SIDES:
        out += [prism(f"posts-{n}", "rack-steel", T_STEEL, wr(s, SEAT_U0, POST_TOP, POST_BACK, 0), -ZO, -ZI, repeat=PAIR),
                prism(f"seat-{n}", "rack-steel", T_STEEL, wr(s, SEAT_U0, 0, -RUB, SEAT_D), -ZO, ZO),
                prism(f"rails-{n}", "rack-steel", T_STEEL, wr(s, RAIL_U[0] - RAIL / 2, RAIL_U[0] + RAIL / 2, POST_BACK + 0.01, 0), -ZI, ZI, repeat=rail_step(s)),
                lbox(f"{bone}-units", bone, s, "float-glass", T_GLASS, 0, GH, 0, UNIT, -GW / 2, GW / 2, role="glazing", repeat=step(s, count)),
                *strap_bands(sb, s, depth)]
    e0, e1, ez = BEADS["edge"]
    out += [box("unit-block", "unit", "float-glass", T_GLASS, [GH, UNIT, GW], [GH / 2, -UNIT / 2, 0], role="glazing"),
            box("sealant-remnant-edge", "unit", "sealant-remnant", 0.6, [e1 - e0, BEAD, BEAD], [(e0 + e1) / 2, -UNIT - BEAD / 2, ez], role="detail", slender=True)]
    return out + frame_body(100)


def body200():
    """🧊️ The body of 1:200: each trestle one piece, seats, two tubes, each pack one mass, the loose unit a sheet."""
    outline, hole = trestle_200()
    out = [prism("trestles", "rack-steel", T_STEEL, outline, -Z200[1], -Z200[0], holes=[hole], repeat=pair(Z200)),
           box("top-tube", "rack", "rack-steel", T_STEEL, [TUBE, TUBE, 2 * Z200[0]], [XC, HEAD_Y, 0]),
           box("base-tube", "rack", "rack-steel", T_STEEL, [BASE_TUBE, BASE_TUBE, 2 * Z200[0]], [XC, BASE_TUBE / 2, 0])]
    for s, n, bone, count, depth, sb in SIDES:
        out += [prism(f"seat-{n}", "rack-steel", T_STEEL, wr(s, SEAT_U0, 0, -RUB, SEAT_D), -Z200[0], Z200[0]),
                lbox(f"{bone}-mass", bone, s, "float-glass", T_GLASS, 0, GH, 0, depth, -GW / 2, GW / 2, role="glazing"),
                *strap_bands(sb, s, depth, side=Z200[1])]
    out.append(box("unit-sheet", "unit", "float-glass", T_GLASS, [GH, UNIT, GW], [GH / 2, -UNIT / 2, 0], role="glazing", sheet=True))
    return out + frame_body(200)


def body500():
    """🧊️ The body of 1:500: each trestle one widened piece, two seats, two pack masses and the loose unit as a sheet."""
    outline, hole = trestle_500()
    out = [prism("trestles", "rack-steel", T_STEEL, outline, -Z500[1], -Z500[0], holes=[hole], repeat=pair(Z500))]
    for s, n, bone, count, depth, sb in SIDES:
        out += [prism(f"seat-{n}", "rack-steel", T_STEEL, wr(s, -SEAT_500, 0, -RUB, SEAT_D), -ZO, ZO),
                lbox(f"{bone}-mass", bone, s, "float-glass", T_GLASS, 0, GH, 0, depth, -GW / 2, GW / 2, role="glazing")]
    out.append(box("unit-sheet", "unit", "float-glass", T_GLASS, [GH, UNIT, GW], [GH / 2, -UNIT / 2, 0], role="glazing", sheet=True))
    out.append(box("base-tube", "rack", "rack-steel", T_STEEL, [TUBE_500, TUBE_500, 2 * Z500[0]], [XC, TUBE_500 / 2, 0]))
    return out + frame_body(500)


BODY = {50: body50, 100: body100, 200: body200, 500: body500}
EDGES = ["-u", "+u", "-w", "+w"]
FACES = EDGES + ["-v", "+v"]


def ref(id_, of, **label):
    """🔗️ A thermal or structural solid that reuses a body solid of the same scale."""
    s = {"id": id_, "of": of}
    s.update(label)
    return s


def face(s, outward):
    """🧭️ The section-face name of a pack bone for the outward (True) or rack-side (False) normal of a side."""
    return ("-v" if s == 1 else "+v") if outward else ("+v" if s == 1 else "-v")


def seal_bars(prefix, bone, s, dc, thick, region, **extra):
    """🔲️ Edge seal as four slender bars around depth `dc`, `thick` deep: one unit, or the seals of a whole pack drawn together; only the outward face of a bar is surface, the others are interfaces to glass and cavity."""
    out = []
    for name, size, at, outward in (("bottom", [BAND, thick, GW], [BAND / 2, -s * dc, 0], "-u"), ("top", [BAND, thick, GW], [GH - BAND / 2, -s * dc, 0], "+u"), ("right", [GH - 2 * BAND, thick, BAND], [GH / 2, -s * dc, -GW / 2 + BAND / 2], "-w"), ("left", [GH - 2 * BAND, thick, BAND], [GH / 2, -s * dc, GW / 2 - BAND / 2], "+w")):
        out.append(box(f"{prefix}-{name}", bone, "edge-seal", T_SEAL, size, at, slender=True, region=region, sectionFaces=[f for f in FACES if f != outward], **extra))
    return out


def rubber_strips(sc):
    """⬛️ The rubber faces of posts and seats as thin strips on the trestles of the scale, for the scales whose body merges them into the steel."""
    zs = {100: (ZI, ZO), 200: Z200, 500: Z500}[sc]
    out = []
    for s, n, *_ in SIDES:
        out.append(prism(f"th-post-rubbers-{n}", "epdm-rubber", T_RUBBER, wr(s, 0, POST_TOP, -RUB, 0), -zs[1], -zs[0], repeat=pair(zs), slender=True, region="rubber-pads"))
    return out


def thermal(sc, body):
    """🌡️ The thermal list of a scale."""
    ids = [b["id"] for b in body]
    out = []
    steel = ("runners", "mid-ties", "head-ties", "top-tube", "base-tube", "posts-", "seat-front", "seat-back", "rails-", "trestles", "head")
    for i in ids:
        if i.startswith("glazing-frame") or i == "setting-blocks":
            out.append(ref(f"th-{i}", i, region="glazing-frame"))
        elif "rubber" in i:
            out.append(ref(f"th-{i}", i, region="rubber-pads"))
        elif i.startswith("strap-"):
            out.append(ref(f"th-{i}", i, region="straps"))
        elif i.startswith("sealant-remnant"):
            out.append(ref(f"th-{i}", i, region="unit-edge-seal", sectionFaces=["+v"]))
        elif i.startswith(steel) and "rubber" not in i:
            out.append(ref(f"th-{i}", i, region="rack-frame"))
    if sc == 50:
        out += [ref("th-unit-pane-inner", "unit-pane-inner", region="unit-glass", layer="pane", sectionFaces=["-v"]),
                ref("th-unit-pane-outer", "unit-pane-outer", region="unit-glass", layer="pane", sectionFaces=["+v"]),
                box("th-unit-cavity", "unit", "cavity-air", 0.95, [GH - 2 * BAND, CAV, GW - 2 * BAND], [GH / 2, -UNIT / 2, 0], region="unit-glass", layer="cavity"),
                ref("th-unit-seal", "unit-seal", region="unit-edge-seal", sectionFaces=["-v", "+v"])]
        for s, n, bone, count, depth, sb in SIDES:
            out += [ref(f"th-{bone}-panes-inner", f"{bone}-panes-inner", region="pack-glass", layer="pane", sectionFaces=[face(s, True)]),
                    ref(f"th-{bone}-panes-outer", f"{bone}-panes-outer", region="pack-glass", layer="pane", sectionFaces=[face(s, False)]),
                    lbox(f"th-{bone}-cavities", bone, s, "cavity-air", 0.95, BAND, GH - BAND, PANE, PANE + CAV, -GW / 2 + BAND, GW / 2 - BAND, region="pack-glass", layer="cavity", repeat=step(s, count)),
                    ref(f"th-{bone}-interleaves", f"{bone}-interleaves", region="pack-glass", layer="interleaf"),
                    ref(f"th-{bone}-seals", f"{bone}-seals", region="pack-edge-seal", sectionFaces=["-v", "+v"])]
        return out
    out += rubber_strips(sc)
    if sc == 100:
        out += [prism(f"th-seat-rubber-{n}", "epdm-rubber", T_RUBBER, wr(s, -RUB, 0, 0, SEAT_D), -ZO, ZO, region="rubber-pads") for s, n, *_ in SIDES]
        out.append(ref("th-unit-block", "unit-block", region="unit-glass", sectionFaces=EDGES))
        out += seal_bars("th-unit-seal", "unit", 1, UNIT / 2, CAV, "unit-edge-seal")
        for s, n, bone, count, depth, sb in SIDES:
            out.append(ref(f"th-{bone}-units", f"{bone}-units", region="pack-glass", sectionFaces=EDGES))
            out += seal_bars(f"th-{bone}-seal", bone, s, UNIT / 2, CAV, "pack-edge-seal", repeat=step(s, count))
        return out
    out.append(ref("th-unit-sheet", "unit-sheet", region="unit-glass", sectionFaces=EDGES))
    out += seal_bars("th-unit-seal", "unit", 1, UNIT / 2, CAV, "unit-edge-seal")
    for s, n, bone, count, depth, sb in SIDES:
        out.append(ref(f"th-{bone}-mass", f"{bone}-mass", region="pack-glass", sectionFaces=EDGES))
        out += seal_bars(f"th-{bone}-seal", bone, s, depth / 2, count * CAV, "pack-edge-seal")
        if sc == 500:
            out += strap_bands(sb, s, depth, count=1, prefix="th-", side=Z500[1], region="straps")
    return out


def structure(sc, body):
    """🏗️ The structural list of a scale: the frame, the rubber bearings, the glass that carries itself and the tilt joint of the loose unit."""
    ids = [b["id"] for b in body]
    out = []
    for i in ids:
        if i.startswith("strap-") or i.startswith("sealant") or "interleaves" in i or i.endswith("seals") or i == "unit-seal":
            continue
        member = "frame" if i.startswith("glazing-frame") or i == "setting-blocks" else "unit" if i.startswith("unit-") else "pack-front" if i.startswith("pack-front") else "pack-back" if i.startswith("pack-back") else "rack"
        out.append(ref(f"st-{i}", i, member=member, part="member"))
    rj = {50: 0.006, 100: 0.008, 200: 0.01, 500: 0.012}[sc]
    out.append(solid("st-unit-tilt-joint", "unit", "float-glass", 0.4, "capsule", p0=[rj, -UNIT / 2, -GW / 2 + 0.05], p1=[rj, -UNIT / 2, GW / 2 - 0.05], r0=rj, r1=rj, slender=True, member="unit", part="joint"))
    return out


def volume(sc):
    """🧊️ The authored volume of one scale."""
    body = BODY[sc]()
    return {"status": "authored", "denominator": sc, "body": body, "thermal": thermal(sc, body), "structure": structure(sc, body), "decisions": [{"en": en, "de": de} for en, de in DECISIONS_3D[sc]]}


RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}


def representation(sc):
    """🖨️ The authored representation of one scale."""
    lo, hi = RANGES[sc]
    return {"status": "authored", "denominator": sc, "validRange": {"minDenominator": lo, "maxDenominator": hi}, "pens": PENS[sc], "hatches": [], "geometry": DRAW[sc](), "decisions": {k: {"en": en, "de": de} for k, (en, de) in DECISIONS_2D[sc].items()}}


TAGS = [("component", "component", "Bauteil"), ("reclaimed", "reclaimed", "wiederverwendet"), ("glass", "glass", "Glas"), ("glazing", "glazing", "Verglasung"), ("insulating-glass", "insulating glass", "Isolierglas"), ("window", "window", "Fenster"), ("steel", "steel", "Stahl"), ("a-frame-rack", "A-frame rack", "A-Rahmen-Regal"), ("ratchet-strap", None, None), ("strapped", None, None), ("storage", "storage", "Lagerung"), ("1990s", "1990s", "1990er")]


def tags():
    """🏷️ The tags with the titles of the catalog table; a new id carries its own handwritten title."""
    table = json.load(open(os.path.join(HERE, "..", "..", "tags.json"), encoding="utf-8"))
    return [{"id": i, "title": table[i] if i in table else {"en": en, "de": de}} for i, en, de in TAGS]


ASSET = {
    "id": "reclaimed-glazing-rack",
    "category": "components",
    "title": {"en": "Reclaimed Insulating Glass on an A-Frame", "de": "Gebrauchtes Isolierglas auf dem Glasbock"},
    "summary": T("summary", **NUM),
    "tags": tags(),
    "provenance": {"author": "Semio staffage component authors", "method": "handcrafted", "created": "2026-12-23", "references": REFERENCES, "notes": T("notes", **NUM)},
    "dimensions": {"heightM": r(HEIGHT, 3), "widthM": r(FR_X0 + FR_H, 3), "depthM": r(2 * FR_HW, 3), "massKg": r(M_RACK, 3) + r(M_FRONT, 3) + r(M_BACK, 3) + r(M_HERO, 3) + r(M_FRAME, 3)},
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
ASSET["dimensions"]["massKg"] = r(ASSET["dimensions"]["massKg"], 3)

if __name__ == "__main__":
    with open(OUT, "w", encoding="utf-8") as handle:
        json.dump({"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": ASSET}, handle, ensure_ascii=False, indent=1)
        handle.write("\n")
    print(f"[DEBUG] wrote {OUT}")
    print(f"[DEBUG] mass {MASS:.2f} kg: frame {M_FRAME:.3f}, rack {M_RACK:.2f} (steel {M_STEEL:.2f}, rubber {M_RUBBER:.2f}), unit {M_HERO:.3f}, front {M_FRONT:.2f}, back {M_BACK:.2f}; height {HEIGHT:.4f}; corner ({XC + HC:.5f}, {CY:.5f}); y rack {Y_RACK:.3f}")
    print(f"[DEBUG] areas: unit glass {A_UNIT_GLASS:.4f}, unit seal {A_UNIT_SEAL:.4f}, pack glass {A_PACK_GLASS:.4f}, pack seal {A_PACK_SEAL:.4f}, rubber {A_RUBBER:.4f}, straps {A_STRAPS:.4f}; U_g {U_G:.2f}; wind {WIND_P:.1f} / {WIND_S:.1f} N/m, share {PLATE_SHARE:.4f}")
