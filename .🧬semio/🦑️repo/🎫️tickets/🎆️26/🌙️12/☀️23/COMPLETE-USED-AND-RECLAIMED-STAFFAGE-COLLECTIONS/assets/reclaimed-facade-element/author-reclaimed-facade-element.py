#!/usr/bin/env python3
"""🏢️ Authors the staffage asset `reclaimed-facade-element`: a dismantled unitised aluminium curtain-wall element 1.35 x 3.5 m upright in a steel transport stillage.

Every number of the document is chosen here by hand and written once to `🔣️.json` next to this file; run `python3 author-reclaimed-facade-element.py`.

@see ../../brief.md — the contract of this completion wave
@see ../../reports/reclaimed-facade-element.md — reference table and measurements
"""
import json
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "🔣️.json")
TAGS = json.load(open(os.path.join(HERE, "..", "..", "tags.json"), encoding="utf-8"))

W, H = 1.35, 3.5
FR = 0.04
TR0, TR1 = 1.06, 1.12
Z_OUT, Z_CB, Z_BB, Z_IN = -0.075, -0.061, -0.033, 0.075
REB = 0.015
PANE, CAV = 0.006, 0.016
SHEET, WOOL, TRAY = 0.003, 0.1, 0.0015
Z_WOOL1 = Z_CB + SHEET + WOOL
Z_TRAY1 = Z_WOOL1 + TRAY
SPACER = 0.012
FIN = 0.008
BR_X0, BR_T = 0.012, 0.016
BR_Y0, BR_Y1, BR_ARM, BR_LUG = 3.20, 3.38, 3.32, 3.27
BR_Z1, BR_LEG, BR_NOTCH = 0.195, 0.115, 0.175
BOLT_Z, BOLT_R, BOLT_Y0, BOLT_Y1 = 0.145, 0.006, 3.30, 3.41
LIFT_Y, LIFT_Z = H - 0.06, 0.02
GASKET_R = 0.006
HEAD_G = (0.20, 0.95)
LOOSE_G = ((0.034, 3.42), (0.09, 3.07))
LOOSE_R, LOOSE_Z = 0.005, -0.079
DAM_Y = (H - 0.03, H - 0.01)

RUN_X = (0.03, 1.32)
RUN_W, RUN_H = 0.08, 0.08
ZB0, ZB1 = -0.25, 0.95
BEAM_Z = (-0.035, 0.91)
PAD_H, PAD_Z0, PAD_Z1 = 0.08, -0.172, 0.078
HB = RUN_H + PAD_H
LEAN = 4.0
TAN = math.tan(math.radians(LEAN))
COS = math.cos(math.radians(LEAN))
SIN = math.sin(math.radians(LEAN))
POST, POST_TOP = 0.06, 2.60
RUB_T, RUB_W, RUB_Y0, RUB_Y1 = 0.01, 0.05, 0.45, 2.55
RAIL = 0.06
BRACE_Y0, BRACE_Y1, BRACE_Z0, BRACE_Z1 = 1.85, 1.95, 0.86, 0.93
TRAVEL, LIFT = 4.0, 1.2
QP, CPE_D, CPE_A = 800.0, 0.8, -1.2

RHO_AL, RHO_GLASS, RHO_ST, RHO_WOOL, RHO_PA, RHO_EPDM = 2700.0, 2500.0, 7850.0, 70.0, 1450.0, 1150.0
A_MULLION, A_TRANSOM, A_MID = 1.0e-3, 1.0e-3, 1.3e-3
I_MULLION = (0.04 * 0.108 ** 3 - 0.035 * 0.103 ** 3) / 12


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


def rect_pts(x0, y0, x1, y1):
    """⬛️ Counter-clockwise corners of an axis-aligned rectangle."""
    return [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]


def area(points):
    """📐️ Signed area of a polygon (shoelace)."""
    return 0.5 * sum(points[i][0] * points[(i + 1) % len(points)][1] - points[(i + 1) % len(points)][0] * points[i][1] for i in range(len(points)))


def perimeter(points):
    """🧵️ Length of a closed polygon."""
    return sum(math.dist(points[i], points[(i + 1) % len(points)]) for i in range(len(points)))


def ring_area(outer, holes, t):
    """🧮️ Total surface of a plate with holes: both faces and every edge."""
    return 2 * (abs(area(outer)) - sum(abs(area(h)) for h in holes)) + (perimeter(outer) + sum(perimeter(h) for h in holes)) * t


FULL = rect_pts(0, 0, W, H)
SP = rect_pts(FR, FR, W - FR, TR0)
VI = rect_pts(FR, TR1, W - FR, H - FR)
IGU = rect_pts(FR - REB, TR1 - REB, W - FR + REB, H - FR + REB)
SHEET_R = rect_pts(FR - REB, FR - REB, W - FR + REB, TR0 + REB)
BREAK_OUT = rect_pts(0.006, 0.006, W - 0.006, H - 0.006)
BREAK_SP = rect_pts(FR - REB - 0.003, FR - REB - 0.003, W - FR + REB + 0.003, TR0 + REB + 0.003)
BREAK_VI = rect_pts(FR - REB - 0.003, TR1 - REB - 0.003, W - FR + REB + 0.003, H - FR + REB + 0.003)
IGU_IN = rect_pts(IGU[0][0] + SPACER, IGU[0][1] + SPACER, IGU[2][0] - SPACER, IGU[2][1] - SPACER)
WIDE = 0.075
SP5 = rect_pts(WIDE, WIDE, W - WIDE, 1.05)
VI5 = rect_pts(WIDE, 1.13, W - WIDE, H - WIDE)
BRACKET = [(0.075, BR_Y0), (BR_LEG, BR_Y0), (BR_LEG, BR_ARM), (BR_NOTCH, BR_ARM), (BR_NOTCH, BR_LUG), (BR_Z1, BR_LUG), (BR_Z1, BR_Y1), (0.075, BR_Y1)]
BRACKET_MID = [(0.075, BR_Y0), (BR_LEG, BR_Y0), (BR_LEG, BR_ARM), (BR_Z1, BR_ARM), (BR_Z1, BR_Y1), (0.075, BR_Y1)]

A_GLASS = abs(area(IGU))
A_SHEET = abs(area(SHEET_R))
A_SP, A_VI = abs(area(SP)), abs(area(VI))
BRACKET_KG = abs(area(BRACKET)) * BR_T * RHO_AL + 0.06
PARTS = [
    ("mullions", 2 * H * A_MULLION * RHO_AL, W / 2, H / 2, 0.01),
    ("sill-transom", (W - 2 * FR) * A_TRANSOM * RHO_AL, W / 2, FR / 2, 0.01),
    ("mid-transom", (W - 2 * FR) * A_MID * RHO_AL, W / 2, (TR0 + TR1) / 2, 0.01),
    ("head-transom", (W - 2 * FR) * A_TRANSOM * RHO_AL, W / 2, H - FR / 2, 0.01),
    ("thermal-breaks", (2 * H + 3 * (W - 2 * FR)) * 1.12e-4 * RHO_PA, W / 2, H / 2, (Z_CB + Z_BB) / 2),
    ("glass-panes", 2 * A_GLASS * PANE * RHO_GLASS, W / 2, (TR1 + H - FR) / 2, (Z_CB + Z_BB) / 2),
    ("edge-seal", perimeter(IGU) * 0.3, W / 2, (TR1 + H - FR) / 2, (Z_CB + Z_BB) / 2),
    ("spandrel-sheet", A_SHEET * SHEET * RHO_AL, W / 2, (FR + TR0) / 2, Z_CB + SHEET / 2),
    ("spandrel-wool", A_SP * WOOL * RHO_WOOL, W / 2, (FR + TR0) / 2, Z_CB + SHEET + WOOL / 2),
    ("spandrel-tray", A_SP * TRAY * RHO_ST, W / 2, (FR + TR0) / 2, Z_WOOL1),
    ("glazing-gaskets", 2 * (perimeter(SP) + perimeter(VI)) * 0.08, W / 2, H / 2, (Z_CB + Z_BB) / 2),
    ("hook-brackets", 2 * BRACKET_KG, W / 2, 3.31, 0.12),
]
MASS = sum(p[1] for p in PARTS)
X_COM = sum(p[1] * p[2] for p in PARTS) / MASS
Y_COM = sum(p[1] * p[3] for p in PARTS) / MASS
ZC = sum(p[1] * p[4] for p in PARTS) / MASS
PY0 = H / 2
HANG = math.degrees(math.atan2((LIFT_Z - Z_IN) - (ZC - Z_IN), LIFT_Y - Y_COM))


def u(px):
    """📏️ Element coordinate along the width to bone-local u."""
    return r(px)


def v(py):
    """📏️ Element height from its bottom edge to bone-local v."""
    return r(py - PY0)


def w(pz):
    """📏️ Rest world z of the element to bone-local w."""
    return r(pz - ZC)


def uv(points):
    """🔁️ Element points to bone-local (u, v)."""
    return [[u(p[0]), v(p[1])] for p in points]


def stored(py, pz):
    """🧭️ World (y, z) of an element point in the stored pose, leaning about its inner bottom edge."""
    dz = pz - Z_IN
    return HB + py * COS - dz * SIN, Z_IN + dz * COS + py * SIN


def z_f(y):
    """📐️ World z of the inner element face at height y in the stored pose."""
    return Z_IN + (y - HB) * TAN


def z_p(y):
    """📐️ World z of the front face of a stillage post behind its rubber strip."""
    return z_f(y) + RUB_T / COS


def z_b(y):
    """📐️ World z of the back face of a stillage post."""
    return z_p(y) + POST / COS


HEIGHT = max(stored(H, Z_OUT)[0], stored(H + 2 * GASKET_R, 0.01)[0])
Z_RAIL = (z_p(POST_TOP) + z_b(POST_TOP)) / 2
POST_ZY = [(z_p(RUN_H), RUN_H), (z_b(RUN_H), RUN_H), (z_b(POST_TOP), POST_TOP), (z_p(POST_TOP), POST_TOP)]
POST_MERGED = [(z_f(RUN_H), RUN_H), (z_b(RUN_H), RUN_H), (z_b(POST_TOP), POST_TOP), (z_f(POST_TOP), POST_TOP)]
RUBBER_ZY = [(z_f(RUB_Y0), RUB_Y0), (z_p(RUB_Y0), RUB_Y0), (z_p(RUB_Y1), RUB_Y1), (z_f(RUB_Y1), RUB_Y1)]
BRACE_ZY = [(z_b(BRACE_Y0), BRACE_Y0), (BRACE_Z0, RUN_H), (BRACE_Z1, RUN_H), (z_b(BRACE_Y1), BRACE_Y1)]
SIDE_ZY = [(ZB0, 0.0), (ZB1, 0.0), (ZB1, RUN_H), (BRACE_Z1, RUN_H), (z_b(BRACE_Y1), BRACE_Y1), (z_b(POST_TOP), POST_TOP), (z_f(POST_TOP), POST_TOP), (z_f(RUN_H), RUN_H), (ZB0, RUN_H)]
SIDE_HOLE = [(z_b(RUN_H), RUN_H), (BRACE_Z0, RUN_H), (z_b(BRACE_Y0), BRACE_Y0)]
BEAM_X0, BEAM_X1 = RUN_X[0] + RUN_W / 2, RUN_X[1] - RUN_W / 2
PAIR_X = RUN_X[1] - RUN_X[0]

WIND_VI = (H - (TR0 + TR1) / 2) * W
WIND_SP = (TR0 + TR1) / 2 * W
U_GLASS = 1 / (0.13 + 2 * PANE / 1.0 + 0.745 + 0.04)
U_SPANDREL = 1 / (0.13 + TRAY / 50 + WOOL / 0.04 + SHEET / 160 + 0.04)

AREA = {
    "vision-glass": A_GLASS,
    "glass-room-face": A_VI,
    "spandrel-face": A_SHEET,
    "spandrel-tray-face": A_SP,
    "frame-outer": ring_area(FULL, [SP, VI], Z_CB - Z_OUT),
    "thermal-break": ring_area(BREAK_OUT, [BREAK_SP, BREAK_VI], Z_BB - Z_CB),
    "frame-inner": ring_area(FULL, [SP, VI], Z_IN - Z_BB) + 2 * H * FIN,
    "old-brackets": 2 * (2 * abs(area(BRACKET)) + perimeter(BRACKET) * BR_T) + 2 * 2 * math.pi * BOLT_R * (BOLT_Y1 - BOLT_Y0),
    "gasket-remnants": 2 * math.pi * GASKET_R * (HEAD_G[1] - HEAD_G[0] + 2 * GASKET_R) + 2 * math.pi * LOOSE_R * (math.dist(*LOOSE_G) + 2 * LOOSE_R),
    "stillage-frame": 2 * (4 * RUN_W * (ZB1 - ZB0) + 2 * RUN_W * RUN_H) + 2 * 4 * RUN_W * (BEAM_X1 - BEAM_X0) + 2 * 4 * POST * (POST_TOP - RUN_H) + 2 * 2 * (abs(area(BRACE_ZY)) + 0.07 * 2.0) + 4 * RAIL * W + 2 * RAIL * RAIL,
    "rubber-pads": 2 * (2 * (RUB_W + RUB_T) * (RUB_Y1 - RUB_Y0) / COS + 2 * RUB_W * RUB_T),
    "pad-timber": 2 * (2 * RUN_W * PAD_H + 2 * (RUN_W + PAD_H) * (PAD_Z1 - PAD_Z0)),
}

MATERIALS = [
    {"id": "anodised-aluminium", "title": T("Anodised aluminium EN AW-6060 T66 of the outer caps, weathered and soiled", "Eloxiertes Aluminium EN AW-6060 T66 der äußeren Deckschalen, bewittert und verschmutzt"), "emissivity": 0.8, "solarAbsorptivity": 0.45, "densityKgM3": RHO_AL, "conductivityWmK": 160, "specificHeatJKgK": 900, "elasticModulusPa": 70e9, "strengthPa": 160e6, "source": "authored-estimate", "reference": "ashrae-fundamentals"},
    {"id": "inner-aluminium", "title": T("Anodised aluminium EN AW-6060 T66 of the inner hollow profiles, room side, clean", "Eloxiertes Aluminium EN AW-6060 T66 der inneren Hohlprofile, Raumseite, sauber"), "emissivity": 0.8, "solarAbsorptivity": 0.35, "densityKgM3": RHO_AL, "conductivityWmK": 160, "specificHeatJKgK": 900, "elasticModulusPa": 70e9, "strengthPa": 160e6, "source": "literature", "reference": "en-755-2"},
    {"id": "polyamide", "title": T("Glass-fibre reinforced polyamide PA 66 GF 25 of the thermal break", "Glasfaserverstärktes Polyamid PA 66 GF 25 der thermischen Trennung"), "emissivity": 0.9, "solarAbsorptivity": 0.9, "densityKgM3": RHO_PA, "conductivityWmK": 0.3, "specificHeatJKgK": 1600, "elasticModulusPa": 4.5e9, "source": "literature", "reference": "en-iso-10077-2"},
    {"id": "float-glass", "title": T("Soda-lime float glass of the insulating unit", "Kalk-Natron-Floatglas der Isolierglaseinheit"), "emissivity": 0.837, "solarAbsorptivity": 0.12, "densityKgM3": RHO_GLASS, "conductivityWmK": 1.0, "specificHeatJKgK": 720, "elasticModulusPa": 70e9, "source": "literature", "reference": "en-572-1"},
    {"id": "argon-cavity", "title": T("Argon-filled cavity 16 mm with low-e coating (equivalent conductivity)", "Argongefüllter Scheibenzwischenraum 16 mm mit Low-E-Schicht (äquivalente Leitfähigkeit)"), "emissivity": 0.84, "solarAbsorptivity": 0.08, "conductivityWmK": r(CAV / 0.745, 5), "source": "authored-estimate", "reference": "en-iso-10077-1"},
    {"id": "edge-seal", "title": T("Aluminium spacer bar with butyl and polysulfide seal, yellowed", "Aluminium-Abstandhalter mit Butyl- und Polysulfiddichtung, vergilbt"), "emissivity": 0.9, "solarAbsorptivity": 0.85, "densityKgM3": 1500, "conductivityWmK": 0.4, "specificHeatJKgK": 1000, "source": "authored-estimate", "reference": "en-iso-10077-2"},
    {"id": "coated-aluminium-sheet", "title": T("Powder-coated aluminium sheet 3 mm of the spandrel, chalked and scratched", "Pulverbeschichtetes Aluminiumblech 3 mm des Brüstungsfelds, ausgekreidet und zerkratzt"), "emissivity": 0.9, "solarAbsorptivity": 0.6, "densityKgM3": RHO_AL, "conductivityWmK": 160, "specificHeatJKgK": 900, "source": "authored-estimate", "reference": "ashrae-fundamentals"},
    {"id": "mineral-wool", "title": T("Mineral wool board of the spandrel, aged", "Mineralwolleplatte des Brüstungsfelds, gealtert"), "emissivity": 0.9, "solarAbsorptivity": 0.6, "densityKgM3": RHO_WOOL, "conductivityWmK": 0.04, "specificHeatJKgK": 1030, "source": "authored-estimate", "reference": "en-iso-10456"},
    {"id": "galvanised-steel", "title": T("Galvanised steel sheet 1.5 mm of the inner tray, dulled", "Verzinktes Stahlblech 1,5 mm der Innenwanne, matt geworden"), "emissivity": 0.28, "solarAbsorptivity": 0.65, "densityKgM3": RHO_ST, "conductivityWmK": 50, "specificHeatJKgK": 450, "source": "authored-estimate", "reference": "ashrae-fundamentals"},
    {"id": "bracket-aluminium", "title": T("Mill-finish aluminium extrusion of the hook brackets, oxidised and scored", "Pressblankes Aluminium-Strangpressprofil der Einhängekonsolen, oxidiert und verschrammt"), "emissivity": 0.2, "solarAbsorptivity": 0.4, "densityKgM3": RHO_AL, "conductivityWmK": 160, "specificHeatJKgK": 900, "elasticModulusPa": 70e9, "strengthPa": 160e6, "source": "authored-estimate", "reference": "ashrae-fundamentals"},
    {"id": "epdm", "title": T("EPDM gasket, hardened", "EPDM-Dichtung, verhärtet"), "emissivity": 0.9, "solarAbsorptivity": 0.9, "densityKgM3": RHO_EPDM, "conductivityWmK": 0.25, "specificHeatJKgK": 1000, "source": "literature", "reference": "en-iso-10077-2"},
    {"id": "stillage-steel", "title": T("Painted structural steel S235 hollow sections of the stillage, chipped", "Lackierte Baustahl-Hohlprofile S235 des Transportgestells, abgeplatzt"), "emissivity": 0.9, "solarAbsorptivity": 0.65, "densityKgM3": RHO_ST, "conductivityWmK": 50, "specificHeatJKgK": 450, "elasticModulusPa": 210e9, "strengthPa": 235e6, "source": "literature", "reference": "en-10219-1"},
    {"id": "rubber-strip", "title": T("Rubber protection strip on the stillage posts", "Gummischutzstreifen an den Gestellpfosten"), "emissivity": 0.92, "solarAbsorptivity": 0.9, "densityKgM3": RHO_EPDM, "conductivityWmK": 0.25, "specificHeatJKgK": 1000, "source": "literature", "reference": "en-iso-10077-2"},
    {"id": "pad-softwood", "title": T("Weathered softwood squared timber", "Verwittertes Nadelholz-Kantholz"), "emissivity": 0.9, "solarAbsorptivity": 0.7, "densityKgM3": 450, "conductivityWmK": 0.13, "specificHeatJKgK": 1600, "source": "literature", "reference": "en-iso-10456"},
]

REFERENCES = [
    {"id": "en-13830", "citation": "EN 13830:2015+A1:2020 Curtain walling, product standard (unitised and stick construction, resistance to wind load, self-weight on brackets, thermal transmittance U_cw)."},
    {"id": "en-iso-12631", "citation": "EN ISO 12631:2017 Thermal performance of curtain walling, calculation of thermal transmittance (component method: glazing, frames, spandrel panels, linear transmittances)."},
    {"id": "en-iso-10077-1", "citation": "EN ISO 10077-1:2017 Thermal performance of windows, doors and shutters, part 1: U_g about 1.1 W/m2K for double glazing 6-16-6 with argon and one low-e coating; the cavity resistance 0.745 m2K/W follows from it."},
    {"id": "en-iso-10077-2", "citation": "EN ISO 10077-2:2017 Thermal performance of windows, doors and shutters, part 2: numerical method for frames, Annex with material data (aluminium alloy 160 W/mK, polyamide 6.6 with 25 % glass fibre 0.30 W/mK, EPDM 0.25 W/mK); thermally broken aluminium frames U_f about 1.8 to 2.8 W/m2K."},
    {"id": "en-14024", "citation": "EN 14024:2004 Metal profiles with thermal barrier, mechanical performance (polyamide strips rolled into aluminium half shells)."},
    {"id": "en-755-2", "citation": "EN 755-2:2016 Aluminium and aluminium alloys, extruded rod/bar, tube and profiles, part 2: mechanical properties (EN AW-6060 T66: Rp0.2 at least 160 MPa up to 3 mm wall); density 2700 kg/m3 and E = 70 GPa after EN 1999-1-1."},
    {"id": "en-572-1", "citation": "EN 572-1:2012+A1:2016 Glass in building, basic soda-lime silicate glass products, part 1 (density 2500 kg/m3, E 70 GPa, specific heat 720 J/kgK, conductivity 1.0 W/mK, emissivity 0.837)."},
    {"id": "en-1279-1", "citation": "EN 1279-1:2018 Glass in building, insulating glass units, part 1: generalities and system description (spacer, primary and secondary seal)."},
    {"id": "en-iso-10456", "citation": "EN ISO 10456:2007 Building materials and products, hygrothermal properties (mineral wool 0.035 to 0.040 W/mK, 1030 J/kgK; softwood 450 kg/m3, 0.13 W/mK, 1600 J/kgK; steel 50 W/mK, 450 J/kgK)."},
    {"id": "en-iso-6946", "citation": "EN ISO 6946:2017 Building components and building elements, thermal resistance and thermal transmittance (R_si 0.13 and R_se 0.04 m2K/W for horizontal heat flow)."},
    {"id": "ashrae-fundamentals", "citation": "ASHRAE Handbook Fundamentals (2021), Chapter 33 physical properties of materials: emissivity and solar absorptance of metal and coated surfaces (anodised aluminium about 0.8, oxidised mill aluminium 0.1 to 0.3, weathered galvanised steel about 0.28; soiled and chalked surfaces absorb more than new ones; typical rounded values, not table look-ups)."},
    {"id": "en-1991-1-4", "citation": "EN 1991-1-4:2005 Eurocode 1, Part 1-4 wind actions, Table 7.1 external pressure coefficients of vertical walls (cpe,10 zone D +0.8, zone A -1.2)."},
    {"id": "din-en-1991-1-4-na", "citation": "DIN EN 1991-1-4/NA:2010-12 German National Annex, Table NA.B.3: wind zone 2, inland, building height 10 to 18 m, peak velocity pressure qp = 0.80 kN/m2."},
    {"id": "en-10219-1", "citation": "EN 10219-1:2006 Cold formed welded structural hollow sections of non-alloy and fine grain steels (S235JRH: yield strength 235 MPa, E = 210 GPa); square sections 80 x 80 x 4 and 60 x 60 x 3 mm."},
    {"id": "system-catalogues", "citation": "Dimensions typical of unitised aluminium curtain walls, authored from general knowledge without opening a data sheet: split mullions of two half profiles about 40 mm wide and 150 mm deep with about 2.5 mm walls, stack joint at head and sill, hook brackets at the mullion heads on slab-edge anchors, spandrel panels of coated aluminium sheet, mineral wool and a steel tray, steel stillages with rubber-lined posts for upright transport."},
    {"id": "din-1356-1", "citation": "DIN 1356-1:1995 Building drawings, part 1: types of drawings, contents and basic principles of presentation (scales, line groups)."},
]

BONES = [
    {"id": "stillage", "parent": None, "title": T("Steel transport stillage of the component exchange, hollow sections S235 (yard equipment, stays on the ground; about 85 kg, not counted in the component mass)", "Stahl-Transportgestell der Bauteilbörse, Hohlprofile S235 (Hofausrüstung, bleibt am Boden; etwa 85 kg, nicht in der Bauteilmasse gezählt)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": W, "joint": {"type": "fixed"}},
    {"id": "pad-a", "parent": "stillage", "title": T("Squared-timber pad under the left mullion (stays on the stillage)", "Kantholzunterlage unter dem linken Pfosten (bleibt auf dem Gestell)"), "x": r(RUN_X[0] - RUN_W / 2), "y": RUN_H, "angleDeg": 0, "lengthM": RUN_W, "joint": {"type": "fixed"}},
    {"id": "pad-b", "parent": "stillage", "title": T("Squared-timber pad under the right mullion (stays on the stillage)", "Kantholzunterlage unter dem rechten Pfosten (bleibt auf dem Gestell)"), "x": r(RUN_X[1] - RUN_W / 2), "y": RUN_H, "angleDeg": 0, "lengthM": RUN_W, "joint": {"type": "fixed"}},
    {"id": "travel", "parent": "stillage", "title": T("Crane travel carrier (massless, moves the element along the yard)", "Kranfahrt-Träger (masselos, verfährt das Element über den Hof)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": TRAVEL}},
    {"id": "hoist", "parent": "travel", "title": T("Spreader carrier of the crane hook (massless, lifts and lowers the element)", "Traversenträger des Kranhakens (masselos, hebt und senkt das Element)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 90, "minM": -HB, "maxM": 2.0}},
    {"id": "pivot", "parent": "hoist", "title": T("Tilt axis along the inner bottom edge of the element (lean against the stillage posts, out of plumb when hanging)", "Kippachse entlang der inneren Unterkante des Elements (Anlehnen an die Gestellpfosten, Schiefhang an der Traverse)"), "x": 0, "y": HB, "z": Z_IN, "angleDeg": 0, "lengthM": 0, "joint": {"type": "revolute", "minDeg": 0, "maxDeg": 0, "twistMinDeg": -LEAN, "twistMaxDeg": 3.0}},
    {"id": "element", "parent": "pivot", "title": T("Unitised curtain-wall element 1.35 x 3.50 m, frame depth 150 mm (bone in the plane of its centre of mass)", "Elementfassaden-Element 1,35 x 3,50 m, Rahmentiefe 150 mm (Knochen in der Ebene seines Schwerpunkts)"), "x": 0, "y": PY0, "z": r(ZC - Z_IN), "angleDeg": 0, "lengthM": W, "joint": {"type": "fixed"}, "mass": {"kg": r(MASS, 2), "comX": r(X_COM, 4), "comY": r(Y_COM - PY0, 4), "distribution": "uniform", "source": "authored-estimate", "reference": "system-catalogues"}, "section": {"areaM2": r(2 * A_MULLION, 6), "secondMomentM4": r(2 * I_MULLION, 9), "extremeFibreM": 0.054, "material": "inner-aluminium", "title": T("Two half mullions, each a hollow box 40 x 108 mm with 2.5 mm walls behind the thermal break", "Zwei Halbpfosten, je ein Hohlkasten 40 x 108 mm mit 2,5 mm Wandung hinter der thermischen Trennung")}},
]

BR_XC = (BR_X0 + BR_T / 2, W - BR_X0 - BR_T / 2)
ANCHORS = [
    {"id": "pad-contact-a", "bone": "element", "x": RUN_X[0], "y": v(0.0), "z": w(Z_IN), "kind": "contact", "title": T("Inner bottom edge on the left timber pad", "Innere Unterkante auf der linken Kantholzunterlage"), "support": "contact", "normalDeg": 90, "footprintLengthM": RUN_W, "footprintWidthM": 0.04, "frictionCoefficient": 0.5},
    {"id": "pad-contact-b", "bone": "element", "x": RUN_X[1], "y": v(0.0), "z": w(Z_IN), "kind": "contact", "title": T("Inner bottom edge on the right timber pad", "Innere Unterkante auf der rechten Kantholzunterlage"), "support": "contact", "normalDeg": 90, "footprintLengthM": RUN_W, "footprintWidthM": 0.04, "frictionCoefficient": 0.5},
    {"id": "post-lean-a", "bone": "element", "x": FR / 2, "y": v(2.3), "z": w(Z_IN), "kind": "contact", "title": T("Left mullion leaning on the rubber strip of the left post", "Linker Pfosten am Gummistreifen des linken Gestellpfostens angelehnt"), "support": "contact", "normalDeg": 90, "tiltDeg": r(-(90 - LEAN), 3), "footprintLengthM": FR, "footprintWidthM": 0.3, "frictionCoefficient": 0.6},
    {"id": "post-lean-b", "bone": "element", "x": W - FR / 2, "y": v(2.3), "z": w(Z_IN), "kind": "contact", "title": T("Right mullion leaning on the rubber strip of the right post", "Rechter Pfosten am Gummistreifen des rechten Gestellpfostens angelehnt"), "support": "contact", "normalDeg": 90, "tiltDeg": r(-(90 - LEAN), 3), "footprintLengthM": FR, "footprintWidthM": 0.3, "frictionCoefficient": 0.6},
    {"id": "lifting-point-a", "bone": "element", "x": FR / 2, "y": v(LIFT_Y), "z": w(LIFT_Z), "kind": "support", "title": T("Lifting hole in the left mullion head on the shackle of the spreader", "Hebebohrung im linken Pfostenkopf am Schäkel der Traverse"), "support": "pin"},
    {"id": "lifting-point-b", "bone": "element", "x": W - FR / 2, "y": v(LIFT_Y), "z": w(LIFT_Z), "kind": "support", "title": T("Lifting hole in the right mullion head on the shackle of the spreader", "Hebebohrung im rechten Pfostenkopf am Schäkel der Traverse"), "support": "pin"},
    {"id": "bracket-hook-a", "bone": "element", "x": BR_XC[0], "y": v(BR_ARM), "z": w(BOLT_Z), "kind": "support", "title": T("Left hook bracket hung on the slab-edge anchor (carries the self-weight)", "Linke Einhängekonsole am Deckenrandanker eingehängt (trägt das Eigengewicht)"), "support": "pin"},
    {"id": "bracket-hook-b", "bone": "element", "x": BR_XC[1], "y": v(BR_ARM), "z": w(BOLT_Z), "kind": "support", "title": T("Right hook bracket hung on the slab-edge anchor (carries the self-weight)", "Rechte Einhängekonsole am Deckenrandanker eingehängt (trägt das Eigengewicht)"), "support": "pin"},
    {"id": "stack-joint-a", "bone": "element", "x": FR / 2, "y": v(0.0), "z": w(0.0), "kind": "support", "title": T("Left mullion foot guided in the stack joint of the element below (holds across the facade)", "Linker Pfostenfuß im Elementstoß des unteren Elements geführt (hält quer zur Fassade)"), "support": "roller", "normalDeg": 90, "tiltDeg": 90},
    {"id": "stack-joint-b", "bone": "element", "x": W - FR / 2, "y": v(0.0), "z": w(0.0), "kind": "support", "title": T("Right mullion foot guided in the stack joint of the element below (holds across the facade)", "Rechter Pfostenfuß im Elementstoß des unteren Elements geführt (hält quer zur Fassade)"), "support": "roller", "normalDeg": 90, "tiltDeg": 90},
    {"id": "wind-resultant-vision", "bone": "element", "x": W / 2, "y": v((TR1 + H) / 2), "z": w(Z_OUT), "kind": "load", "title": T("Wind resultant on the vision pane", "Windresultierende auf der Sichtscheibe")},
    {"id": "wind-resultant-spandrel", "bone": "element", "x": W / 2, "y": v(TR0 / 2), "z": w(Z_OUT), "kind": "load", "title": T("Wind resultant on the spandrel panel", "Windresultierende auf dem Brüstungsfeld")},
]

REGION_IDS = list(AREA)


def binding(**over):
    """🌡️ The thermal binding of a pose: every region, defaults of the yard, overrides by region id."""
    base = {
        "vision-glass": {"exposedFraction": 1, "sunlitFraction": 0.6},
        "glass-room-face": {"exposedFraction": 1, "sunlitFraction": 0.05},
        "spandrel-face": {"exposedFraction": 1, "sunlitFraction": 0.6},
        "spandrel-tray-face": {"exposedFraction": 1, "sunlitFraction": 0.05},
        "frame-outer": {"exposedFraction": 0.7, "sunlitFraction": 0.5},
        "thermal-break": {"exposedFraction": 0.15, "sunlitFraction": 0.05},
        "frame-inner": {"exposedFraction": 0.9, "sunlitFraction": 0.1},
        "old-brackets": {"exposedFraction": 0.9, "sunlitFraction": 0.2},
        "gasket-remnants": {"exposedFraction": 0.8, "sunlitFraction": 0.5},
        "stillage-frame": {"exposedFraction": 0.95, "sunlitFraction": 0.4},
        "rubber-pads": {"exposedFraction": 0.6, "sunlitFraction": 0.1},
        "pad-timber": {"exposedFraction": 0.7, "sunlitFraction": 0.1},
    }
    for key, value in over.items():
        base[key.replace("_", "-")] = value
    return {"regions": base, "emitters": {}}


ROOM = {"exposedFraction": 0, "sunlitFraction": 0, "contact": {"fraction": 1, "tempC": 20}}
REINSTALLED_THERMAL = dict(
    vision_glass={"exposedFraction": 1, "sunlitFraction": 0.7},
    spandrel_face={"exposedFraction": 1, "sunlitFraction": 0.7},
    glass_room_face=ROOM, spandrel_tray_face=ROOM, frame_inner=ROOM, old_brackets=ROOM,
    frame_outer={"exposedFraction": 0.6, "sunlitFraction": 0.6},
    thermal_break={"exposedFraction": 0, "sunlitFraction": 0, "contact": {"fraction": 1, "tempC": 12}},
    gasket_remnants={"exposedFraction": 0.5, "sunlitFraction": 0.5},
)

P_VI, P_SP = QP * CPE_D * WIND_VI, QP * CPE_D * WIND_SP
S_VI, S_SP = QP * CPE_A * WIND_VI, QP * CPE_A * WIND_SP
REINSTALLED_BONES = {"travel": {"dx": TRAVEL}, "hoist": {"dy": -HB}}
STORED_BONES = {"pivot": {"twistDeg": -LEAN}}
LIFTED_BONES = {"hoist": {"dy": LIFT}, "pivot": {"twistDeg": r(HANG, 3)}}
STORED_CONTACTS = ["pad-contact-a", "pad-contact-b", "post-lean-a", "post-lean-b"]
REINSTALLED_CONTACTS = ["bracket-hook-a", "bracket-hook-b", "stack-joint-a", "stack-joint-b"]


def wind(id_, title, anchor, force):
    """💨️ One wind resultant across the facade plane."""
    return {"id": id_, "kind": "wind", "title": title, "anchor": anchor, "fxN": 0, "fyN": 0, "fzN": r(force, 1), "source": "literature", "reference": "en-1991-1-4"}


POSES = [
    {"id": "stored", "title": T("Stored upright in the stillage", "Aufrecht im Transportgestell gelagert"), "description": T(f"The dismantled element stands with its inner bottom edge on two squared-timber pads on the runners of the steel stillage and leans {LEAN:.0f} degrees with both mullions against the rubber strips of the posts, glass and spandrel sheet outwards, as the component exchange keeps it.", f"Das ausgebaute Element steht mit seiner inneren Unterkante auf zwei Kantholzunterlagen auf den Kufen des Stahlgestells und lehnt sich um {LEAN:.0f} Grad mit beiden Pfosten an die Gummistreifen der Gestellpfosten, Glas und Brüstungsblech nach außen, so wie die Bauteilbörse es lagert."), "bones": STORED_BONES, "ground": "authored", "contacts": STORED_CONTACTS, "thermal": binding(), "loads": []},
    {"id": "lifted", "title": T("Lifted on the spreader", "An der Traverse angehoben"), "description": T(f"A spreader beam with two shackles in the lifting holes of the mullion heads hangs the element {LIFT} m above the pads; because the holes lie behind the plane of the heavy glass, it hangs {HANG:.1f} degrees out of plumb until its centre of mass is below them. Stillage and pads stay on the ground.", f"Eine Traverse mit zwei Schäkeln in den Hebebohrungen der Pfostenköpfe hängt das Element {LIFT} m über die Unterlagen; weil die Bohrungen hinter der Ebene des schweren Glases liegen, hängt es {HANG:.1f} Grad schief, bis sein Schwerpunkt unter ihnen liegt. Gestell und Unterlagen bleiben am Boden."), "bones": LIFTED_BONES, "ground": "authored", "contacts": ["lifting-point-a", "lifting-point-b"], "thermal": binding(frame_inner={"exposedFraction": 1, "sunlitFraction": 0.1}, rubber_pads={"exposedFraction": 1, "sunlitFraction": 0.3}), "loads": []},
    {"id": "reinstalled", "title": T("Reinstalled on the floor slabs", "An den Geschossdecken wieder eingebaut"), "description": T(f"{TRAVEL:.0f} m along the yard the element hangs plumb with its two old hook brackets on the anchors of the upper slab edge and is guided at the foot in the stack joint of the element below; its self-weight goes up into the brackets. The room behind it is at 20 degC.", f"{TRAVEL:.0f} m weiter hängt das Element lotrecht mit seinen beiden alten Einhängekonsolen in den Ankern des oberen Deckenrands und ist am Fuß im Elementstoß des unteren Elements geführt; sein Eigengewicht geht nach oben in die Konsolen. Der Raum dahinter hat 20 °C."), "bones": REINSTALLED_BONES, "ground": "authored", "contacts": REINSTALLED_CONTACTS, "thermal": binding(**REINSTALLED_THERMAL), "loads": []},
    {"id": "reinstalled-wind-pressure", "title": T("Reinstalled under wind pressure", "Wieder eingebaut unter Winddruck"), "description": T(f"Wind pressure {QP * CPE_D / 1000:.2f} kN/m2 (qp {QP / 1000:.2f} kN/m2, cpe +0.8) on the 1.35 x 3.50 m face; the two mullions span from the stack joint to the hook brackets and pass it to the slabs.", f"Winddruck {QP * CPE_D / 1000:.2f} kN/m2 (qp {QP / 1000:.2f} kN/m2, cpe +0,8) auf die Fläche 1,35 x 3,50 m; die beiden Pfosten spannen vom Elementstoß zu den Einhängekonsolen und geben ihn an die Decken ab."), "bones": REINSTALLED_BONES, "ground": "authored", "contacts": REINSTALLED_CONTACTS, "thermal": binding(**REINSTALLED_THERMAL), "loads": [
        wind("wind-pressure-vision", T(f"Wind pressure on the vision pane, {P_VI / 1000:.2f} kN", f"Winddruck auf die Sichtscheibe, {P_VI / 1000:.2f} kN"), "wind-resultant-vision", P_VI),
        wind("wind-pressure-spandrel", T(f"Wind pressure on the spandrel, {P_SP / 1000:.2f} kN", f"Winddruck auf das Brüstungsfeld, {P_SP / 1000:.2f} kN"), "wind-resultant-spandrel", P_SP)]},
    {"id": "reinstalled-wind-suction", "title": T("Reinstalled under wind suction at the building edge", "Wieder eingebaut unter Windsog an der Gebäudeecke"), "description": T(f"Wind suction {-QP * CPE_A / 1000:.2f} kN/m2 (cpe -1.2, edge zone A) pulls the face outwards; hook brackets and stack joint hold it.", f"Windsog {-QP * CPE_A / 1000:.2f} kN/m2 (cpe -1,2, Randbereich A) zieht die Fläche nach außen; Einhängekonsolen und Elementstoß halten sie."), "bones": REINSTALLED_BONES, "ground": "authored", "contacts": REINSTALLED_CONTACTS, "thermal": binding(**REINSTALLED_THERMAL), "loads": [
        wind("wind-suction-vision", T(f"Wind suction on the vision pane, {-S_VI / 1000:.2f} kN", f"Windsog auf die Sichtscheibe, {-S_VI / 1000:.2f} kN"), "wind-resultant-vision", S_VI),
        wind("wind-suction-spandrel", T(f"Wind suction on the spandrel, {-S_SP / 1000:.2f} kN", f"Windsog auf das Brüstungsfeld, {-S_SP / 1000:.2f} kN"), "wind-resultant-spandrel", S_SP)]},
]

CLIPS = [
    {"id": "lift", "title": T("Lift out of the stillage", "Aus dem Gestell heben"), "description": T(f"The spreader takes the load at the two mullion heads, pulls the element upright off the rubber strips while its inner bottom edge still rests on the pads, lets it swing {HANG:.1f} degrees out of plumb as it leaves them and hoists it {LIFT} m; stillage and pads stay where they are.", f"Die Traverse nimmt die Last an den beiden Pfostenköpfen auf, zieht das Element von den Gummistreifen aufrecht, während seine innere Unterkante noch auf den Unterlagen ruht, lässt es beim Abheben {HANG:.1f} Grad schief pendeln und hebt es {LIFT} m an; Gestell und Unterlagen bleiben stehen."), "durationS": 10, "fps": 25, "loop": False, "rootMotion": "none", "keys": [
        {"t": 0, "pose": "stored", "ease": "smooth"},
        {"t": 3, "pose": "stored", "ease": "smooth", "bones": {"pivot": {"twistDeg": 0}}},
        {"t": 4.5, "pose": "lifted", "ease": "smooth", "bones": {"hoist": {"dy": 0.1}}},
        {"t": 10, "pose": "lifted", "ease": "smooth"}],
        "contacts": [{"anchor": "pad-contact-a", "fromS": 0, "toS": 4.5}, {"anchor": "pad-contact-b", "fromS": 0, "toS": 4.5}, {"anchor": "post-lean-a", "fromS": 0, "toS": 1}, {"anchor": "post-lean-b", "fromS": 0, "toS": 1}, {"anchor": "lifting-point-a", "fromS": 1, "toS": 10}, {"anchor": "lifting-point-b", "fromS": 1, "toS": 10}],
        "phases": [{"id": "upright", "fromS": 0, "toS": 3, "title": T("Pull upright", "Aufrichten")}, {"id": "lift-off", "fromS": 3, "toS": 4.5, "title": T("Lift off the pads", "Von den Unterlagen abheben")}, {"id": "hoist", "fromS": 4.5, "toS": 10, "title": T("Hoist", "Heben")}],
        "events": [{"t": 1, "kind": "contact-off", "title": T("Element leaves the rubber strips", "Element verlässt die Gummistreifen"), "target": "post-lean-a"}, {"t": 4.5, "kind": "contact-off", "title": T("Element leaves the pads", "Element verlässt die Unterlagen"), "target": "pad-contact-a"}], "tracks": []},
    {"id": "wind-gust", "title": T("Wind suction gust on the reinstalled element", "Windsogböe am wieder eingebauten Element"), "description": T("The suction at the building edge rises to its design value and falls again; the hook brackets and the stack joint take the outward pull.", "Der Sog an der Gebäudeecke steigt auf seinen Bemessungswert und fällt wieder; Einhängekonsolen und Elementstoß nehmen den Zug nach außen auf."), "durationS": 6, "fps": 25, "loop": False, "rootMotion": "none", "keys": [{"t": 0, "pose": "reinstalled-wind-suction", "ease": "smooth"}, {"t": 6, "pose": "reinstalled-wind-suction", "ease": "smooth"}],
        "contacts": [{"anchor": a, "fromS": 0, "toS": 6} for a in REINSTALLED_CONTACTS],
        "phases": [{"id": "gust", "fromS": 0, "toS": 6, "title": T("Gust", "Böe")}], "events": [{"t": 3, "kind": "load-on", "title": T("Peak suction", "Sogspitze")}],
        "tracks": [{"target": "load:wind-suction-vision", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 3, "v": 1}, {"t": 6, "v": 0}]}, {"target": "load:wind-suction-spandrel", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 3, "v": 1}, {"t": 6, "v": 0}]}]},
    {"id": "sun-passing", "title": T("Sun passes over the reinstalled facade", "Die Sonne zieht über die wieder eingebaute Fassade"), "description": T("Over a looped day the sunlit share of glass, spandrel sheet and caps rises from shade to full sun and falls again while the room side stays at 20 degC.", "Über einen geschlossenen Tag steigt der besonnte Anteil von Glas, Brüstungsblech und Deckschalen vom Schatten zur vollen Sonne und fällt wieder, während die Raumseite bei 20 °C bleibt."), "durationS": 12, "fps": 25, "loop": True, "rootMotion": "none", "keys": [{"t": 0, "pose": "reinstalled", "ease": "smooth"}, {"t": 12, "pose": "reinstalled", "ease": "smooth"}],
        "contacts": [{"anchor": a, "fromS": 0, "toS": 12} for a in REINSTALLED_CONTACTS],
        "phases": [{"id": "day", "fromS": 0, "toS": 12, "title": T("Day", "Tag")}], "events": [{"t": 6, "kind": "thermal", "title": T("Face in full sun", "Fläche in voller Sonne")}],
        "tracks": [{"target": f"region:{region}:sunlitFraction", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 6, "v": 1}, {"t": 12, "v": 0}]} for region in ("vision-glass", "spandrel-face", "frame-outer")]},
]


def layer(id_, title, kind, material, t, k, rho, c, source="literature", ref="en-iso-10456", resistance=None):
    """🧅️ One thermal layer with its resistance and heat capacity from thickness and material."""
    return {"id": id_, "title": title, "kind": kind, "material": material, "thicknessM": t, "resistanceM2KW": r(t / k if resistance is None else resistance, 6), "heatCapacityJM2K": r(t * rho * c, 1), "source": source, "reference": ref}


def region(id_, title, kind, material, length, geometry, sky, capacity, layers=(), source="authored-estimate", ref="ashrae-fundamentals"):
    """🌡️ One passive thermal region with the area of its modelled surface."""
    return {"id": id_, "title": title, "kind": kind, "model": "passive", "material": material, "areaM2": r(AREA[id_], 4), "characteristicLengthM": length, "geometry": geometry, "skyViewFactor": sky, "layers": list(layers), "heatCapacityJM2K": r(capacity, 0), "source": source, "reference": ref}


HC_AL = 0.0025 * RHO_AL * 900
REGIONS = [
    region("vision-glass", T("Outer face of the vision pane, insulating glass 6-16-6", "Außenfläche der Sichtscheibe, Isolierglas 6-16-6"), "glazing", "float-glass", H - FR - TR1, "vertical-plate", 0.5, PANE * RHO_GLASS * 720, [
        layer("pane-in", T("Inner pane, float glass 6 mm with low-e coating", "Innenscheibe, Floatglas 6 mm mit Low-E-Schicht"), "glass", "float-glass", PANE, 1.0, RHO_GLASS, 720, ref="en-572-1"),
        layer("cavity", T("Argon cavity 16 mm", "Argon-Scheibenzwischenraum 16 mm"), "air-gap", "argon-cavity", CAV, 1.0, 1.7, 520, "authored-estimate", "en-iso-10077-1", resistance=0.745),
        layer("pane-out", T("Outer pane, float glass 6 mm", "Außenscheibe, Floatglas 6 mm"), "glass", "float-glass", PANE, 1.0, RHO_GLASS, 720, ref="en-572-1")], "literature", "en-iso-10077-1"),
    region("glass-room-face", T("Room face of the inner pane with sticker and adhesive-tape residue", "Raumseite der Innenscheibe mit Aufkleber- und Klebebandresten"), "glazing", "float-glass", H - FR - TR1, "vertical-plate", 0.4, PANE * RHO_GLASS * 720, source="literature", ref="en-572-1"),
    region("spandrel-face", T("Outer aluminium sheet of the spandrel panel, sandwich of three layers", "Äußeres Aluminiumblech des Brüstungsfelds, Sandwich aus drei Schichten"), "wall", "coated-aluminium-sheet", TR0 - FR, "vertical-plate", 0.5, SHEET * RHO_AL * 900, [
        layer("steel-tray", T("Inner tray, galvanised steel 1.5 mm", "Innenwanne, verzinkter Stahl 1,5 mm"), "metal", "galvanised-steel", TRAY, 50, RHO_ST, 450),
        layer("wool", T("Mineral wool 100 mm, aged", "Mineralwolle 100 mm, gealtert"), "insulation", "mineral-wool", WOOL, 0.04, RHO_WOOL, 1030, "authored-estimate"),
        layer("outer-sheet", T("Outer sheet, coated aluminium 3 mm", "Außenblech, beschichtetes Aluminium 3 mm"), "metal", "coated-aluminium-sheet", SHEET, 160, RHO_AL, 900, ref="en-iso-10077-2")]),
    region("spandrel-tray-face", T("Room face of the galvanised spandrel tray", "Raumseite der verzinkten Brüstungswanne"), "wall", "galvanised-steel", TR0 - FR, "vertical-plate", 0.4, TRAY * RHO_ST * 450),
    region("frame-outer", T("Outer caps of mullions and transoms, weathered anodising with sealant residue", "Äußere Deckschalen von Pfosten und Riegeln, bewitterte Eloxalschicht mit Dichtstoffresten"), "surface", "anodised-aluminium", FR, "vertical-plate", 0.5, HC_AL),
    region("thermal-break", T("Polyamide thermal break between cap and inner profile", "Thermische Trennung aus Polyamid zwischen Deckschale und Innenprofil"), "surface", "polyamide", Z_BB - Z_CB, "vertical-plate", 0.2, 0.002 * RHO_PA * 1600, source="literature", ref="en-iso-10077-2"),
    region("frame-inner", T("Inner hollow profiles of mullions and transoms with the interlock leg", "Innere Hohlprofile von Pfosten und Riegeln mit dem Kopplungssteg"), "surface", "inner-aluminium", Z_IN - Z_BB, "vertical-plate", 0.4, HC_AL, source="literature", ref="en-iso-10077-2"),
    region("old-brackets", T("Old hook brackets with jacking bolts at the mullion heads", "Alte Einhängekonsolen mit Justierschrauben an den Pfostenköpfen"), "surface", "bracket-aluminium", BR_Y1 - BR_Y0, "vertical-plate", 0.4, BR_T / 2 * RHO_AL * 900),
    region("gasket-remnants", T("Loose EPDM gasket remnants of the stack joint and the glazing rebate", "Lose EPDM-Dichtungsreste des Elementstoßes und des Glasfalzes"), "surface", "epdm", 2 * GASKET_R, "cylinder", 0.5, GASKET_R / 2 * RHO_EPDM * 1000, source="literature", ref="en-iso-10077-2"),
    region("stillage-frame", T("Painted hollow sections of the stillage", "Lackierte Hohlprofile des Transportgestells"), "surface", "stillage-steel", RUN_W, "vertical-plate", 0.5, 0.004 * RHO_ST * 450, ref="en-iso-10456"),
    region("rubber-pads", T("Rubber strips on the stillage posts", "Gummistreifen an den Gestellpfosten"), "surface", "rubber-strip", RUB_W, "vertical-plate", 0.3, RUB_T * RHO_EPDM * 1000, ref="en-iso-10077-2"),
    region("pad-timber", T("Squared-timber pads", "Kantholzunterlagen"), "surface", "pad-softwood", PAD_H, "horizontal-plate-up", 0.4, 0.02 * 450 * 1600, ref="en-iso-10456"),
]

THERMAL = {
    "environment": {"airTempC": 15, "meanRadiantTempC": 15, "skyTempC": 2, "groundTempC": 14, "relativeHumidity": 0.65, "windMS": 2, "windDirectionDeg": 90, "solarWM2": 600, "diffuseFraction": 0.25, "pressurePa": 101325},
    "passengers": [], "operating": [], "regions": REGIONS, "emitters": [],
    "assumptions": [
        T("Reference case: a mild sunny day in the yard, air 15 degC, sky 2 degC, wind 2 m/s, sun 600 W/m2; all values are authored estimates. The element is a passive component: it draws no power and releases no heat.", "Referenzfall: ein milder sonniger Tag auf dem Hof, Luft 15 °C, Himmel 2 °C, Wind 2 m/s, Sonne 600 W/m2; alle Werte sind Schätzwerte. Das Element ist ein passives Bauteil: es nimmt keine Leistung auf und gibt keine Wärme ab."),
        T(f"The insulating glass 6-16-6 with argon and one low-e coating has U_g = {U_GLASS:.2f} W/(m2 K) (cavity resistance 0.745 m2K/W after EN ISO 10077-1); the spandrel of 3 mm aluminium sheet, 100 mm aged mineral wool at 0.040 W/mK and a 1.5 mm steel tray has U = {U_SPANDREL:.2f} W/(m2 K) over R_si + sum d/lambda + R_se (EN ISO 6946). Whether the argon is still in the unit after dismantling is not known; the reuse test of the component exchange decides that.", f"Das Isolierglas 6-16-6 mit Argon und einer Low-E-Schicht hat U_g = {U_GLASS:.2f} W/(m2 K) (Zwischenraumwiderstand 0,745 m2K/W nach EN ISO 10077-1); das Brüstungsfeld aus 3 mm Aluminiumblech, 100 mm gealterter Mineralwolle mit 0,040 W/mK und einer 1,5-mm-Stahlwanne hat U = {U_SPANDREL:.2f} W/(m2 K) aus R_si + Summe d/lambda + R_se (EN ISO 6946). Ob das Argon nach dem Ausbau noch in der Einheit ist, ist nicht bekannt; das entscheidet die Wiederverwendungsprüfung der Bauteilbörse."),
        T("The frame is three regions in series: the weathered outer caps, the polyamide thermal break (0.30 W/mK, U_f of such profiles about 2.2 W/(m2 K) after EN ISO 10077-2) and the inner hollow profiles. The weathered and soiled anodising absorbs 0.45 of the sun (new about 0.35), the chalked spandrel coating 0.6, the oxidised mill-finish brackets emit only 0.2.", "Der Rahmen besteht aus drei Regionen in Reihe: den bewitterten äußeren Deckschalen, der thermischen Trennung aus Polyamid (0,30 W/mK, U_f solcher Profile etwa 2,2 W/(m2 K) nach EN ISO 10077-2) und den inneren Hohlprofilen. Die bewitterte, verschmutzte Eloxalschicht absorbiert 0,45 der Sonne (neu etwa 0,35), die ausgekreidete Brüstungsbeschichtung 0,6, die oxidierten pressblanken Konsolen emittieren nur 0,2."),
        T("In the reinstalled poses the room faces of glass and tray, the inner profiles and the brackets are bound as contacts with the 20 degC room air (exposed 0, contact 1); the thermal break lies in the closed stack and mullion joints at about 12 degC.", "In den Einbauposen sind die Raumseiten von Glas und Wanne, die Innenprofile und die Konsolen als Kontakt mit der 20 °C warmen Raumluft gebunden (frei 0, Kontakt 1); die thermische Trennung liegt in den geschlossenen Element- und Pfostenfugen bei etwa 12 °C."),
    ],
}

STRUCTURE = {"gravityMS2": 9.81, "dynamics": "quasi-static", "supports": [], "clinical": False, "assumptions": [
    T(f"Each pose names its own supports as contacts: stored, the inner bottom edge on the two timber pads (friction 0.5) and the two mullions against the rubber strips of the posts (unilateral, normal {LEAN:.0f} degrees off the horizontal); lifted, the two lifting holes in the mullion heads as pins of the spreader; reinstalled, the two hook brackets as pins on the slab-edge anchors and the two mullion feet as rollers across the facade in the stack joint.", f"Jede Pose nennt ihre eigenen Auflager als Kontakte: gelagert die innere Unterkante auf den beiden Kantholzunterlagen (Reibung 0,5) und die beiden Pfosten an den Gummistreifen der Gestellpfosten (einseitig, Normale {LEAN:.0f} Grad gegen die Waagerechte); angehoben die beiden Hebebohrungen in den Pfostenköpfen als Gelenke der Traverse; wieder eingebaut die beiden Einhängekonsolen als Gelenke auf den Deckenrandankern und die beiden Pfostenfüße als Rollenlager quer zur Fassade im Elementstoß."),
    T("The stillage and the pads are yard equipment, not part of the reclaimed component: the archive solves one rigid body per pose, so they carry no segment mass and every pose shows the load path of the element alone. Their own masses (stillage about 85 kg, pads about 0.7 kg each) stay on the ground in every pose.", "Gestell und Unterlagen sind Hofausrüstung, nicht Teil des gebrauchten Bauteils: das Archiv löst je Pose einen starren Körper, daher tragen sie keine Segmentmasse, und jede Pose zeigt den Lastpfad des Elements allein. Ihre eigenen Massen (Gestell etwa 85 kg, Unterlagen je etwa 0,7 kg) bleiben in jeder Pose am Boden."),
    T(f"Element mass {MASS:.1f} kg from section x density: " + ", ".join(f"{name} {kg:.1f} kg" for name, kg, *_ in PARTS) + f"; aluminium 2700, glass 2500, steel 7850, mineral wool 70 kg/m3. The profiles are counted with their real hollow sections (half mullion and perimeter transoms 1000 mm2, middle transom 1300 mm2), not with the solid bars of the model; the two EPDM end dams in the mullion heads (0.17 kg together) are not counted. Centre of mass {Y_COM:.2f} m above the foot and {-ZC * 1000:.0f} mm in front of the frame centre plane, towards the glass.", f"Elementmasse {MASS:.1f} kg aus Querschnitt x Dichte (Profile {sum(p[1] for p in PARTS[:4]):.1f} kg, Glas {PARTS[5][1]:.1f} kg, Brüstungsfeld {sum(p[1] for p in PARTS[7:10]):.1f} kg, Trennstege, Randverbund, Dichtungen und Konsolen {PARTS[4][1] + PARTS[6][1] + PARTS[10][1] + PARTS[11][1]:.1f} kg); Aluminium 2700, Glas 2500, Stahl 7850, Mineralwolle 70 kg/m3. Die Profile sind mit ihren echten Hohlquerschnitten gezählt (Halbpfosten und Randriegel 1000 mm2, Mittelriegel 1300 mm2), nicht mit den Vollstäben des Modells; die beiden EPDM-Formteile in den Pfostenköpfen (zusammen 0,17 kg) sind nicht gezählt. Schwerpunkt {Y_COM:.2f} m über dem Fuß und {-ZC * 1000:.0f} mm vor der Rahmenmittelebene, zum Glas hin."),
    T(f"The member section is the pair of half mullions, each a hollow box 40 x 108 mm with 2.5 mm walls (A = 2 x 1000 mm2 with legs, I = 2 x {I_MULLION * 1e8:.1f} cm4 of the boxes alone about the facade axis); the caps beyond the polyamide break are not counted as composite (EN 14024). They span {BR_ARM:.2f} m from the stack joint to the hook brackets; EN AW-6060 T66, Rp0.2 160 MPa, E 70 GPa.", f"Der Stabquerschnitt ist das Paar der Halbpfosten, je ein Hohlkasten 40 x 108 mm mit 2,5 mm Wandung (A = 2 x 1000 mm2 mit Stegen, I = 2 x {I_MULLION * 1e8:.1f} cm4 der Kästen allein um die Fassadenachse); die Deckschalen jenseits der Polyamidtrennung sind nicht als Verbund angesetzt (EN 14024). Sie spannen {BR_ARM:.2f} m vom Elementstoß zu den Einhängekonsolen; EN AW-6060 T66, Rp0,2 160 MPa, E 70 GPa."),
    T(f"Wind on the reinstalled element after EN 1991-1-4 with qp = 0.80 kN/m2 (DIN NA wind zone 2, inland, 10 to 18 m): pressure cpe +0.8, suction cpe -1.2 at the building edge, each applied as two resultants at the centres of the vision pane ({WIND_VI:.2f} m2) and the spandrel ({WIND_SP:.2f} m2) (authored estimate, not a code check).", f"Wind auf das wieder eingebaute Element nach EN 1991-1-4 mit qp = 0,80 kN/m2 (DIN NA Windzone 2, Binnenland, 10 bis 18 m): Druck cpe +0,8, Sog cpe -1,2 am Gebäuderand, jeweils als zwei Resultierende in den Mitten von Sichtscheibe ({WIND_VI:.2f} m2) und Brüstungsfeld ({WIND_SP:.2f} m2) (Schätzwert, kein Normnachweis)."),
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
    """⬛️ A rect geometry from two corners."""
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


def line(points):
    """➖️ An open stroke through element points, in bone-local coordinates."""
    return poly(uv(points), closed=False)


def rest(points):
    """🧍️ Element (z, y) points to the rest world coordinates of the front view."""
    return [(p[0], HB + p[1]) for p in points]


PENS = {
    50: {"body": 0.35, "detail": 0.18, "texture": 0.1, "glazing": 0.13, "ground": 0.5},
    100: {"body": 0.25, "detail": 0.13, "texture": 0.1, "glazing": 0.1, "ground": 0.35},
    200: {"body": 0.18, "detail": 0.1, "texture": None, "glazing": 0.1, "ground": 0.25},
    500: {"body": 0.13, "detail": None, "texture": None, "glazing": None, "ground": 0.18},
}
FRAME_REGIONS = ["frame-outer", "thermal-break", "frame-inner"]
GLASS_REGIONS = ["vision-glass", "glass-room-face"]
SPANDREL_REGIONS = ["spandrel-face", "spandrel-tray-face"]
AL, ALI, ST = "anodised-aluminium", "inner-aluminium", "stillage-steel"
OPENINGS = {50: (SP, VI), 100: (SP, VI), 200: (SP, VI), 500: (SP5, VI5)}


def inset(sc, role="detail"):
    """📏️ Half a pen of a scale in metres: strokes along an edge keep their centre line inside the body."""
    return PENS[sc][role] * sc / 2000


def element_elevation(sc):
    """🏢️ The element in the side elevation at a scale: inner profiles as back cell, spandrel sheet, glass, the caps with both daylight openings, gaskets and the traces of use."""
    sp, vi = OPENINGS[sc]
    out = []
    if sc <= 100:
        out.append(shape("inner-profiles", "element", "body", 0.5, True, 0.5, path([uv(FULL), uv(sp), uv(vi)]), region="frame-inner", material=ALI))
        out.append(shape("caps", "element", "body", 2, True, 0.4, path([uv(FULL), uv(sp), uv(vi)]), regions=["frame-outer", "thermal-break"], material=AL))
    else:
        out.append(shape("frame", "element", "body", 2, True, 0.4, path([uv(FULL), uv(sp), uv(vi)]), regions=FRAME_REGIONS, material=AL))
    out.append(shape("spandrel-sheet", "element", "body", 1.5, True, 0.62, poly(uv(sp if sc >= 200 else SHEET_R)), regions=SPANDREL_REGIONS, material="coated-aluminium-sheet"))
    out.append(shape("glass", "element", "glazing" if sc <= 200 else "body", 1.5, True, 0.15, poly(uv(vi if sc >= 200 else IGU)), regions=GLASS_REGIONS, material="float-glass"))
    if sc == 50:
        out.append(shape("interlock-leg", "element", "body", 2, True, 0.45, rect(W, v(0), W + FIN, v(H)), region="frame-inner", material=ALI))
    for k, xc in zip("ab", BR_XC):
        half = {50: BR_T / 2, 100: BR_T / 2, 200: 0.015, 500: 0.0375}[sc]
        xm = xc if sc <= 100 else (half if k == "a" else W - half)
        out.append(shape(f"hook-bracket-{k}", "element", "body", 0.6, True, 0.3, rect(xm - half, v(BR_Y0), xm + half, v(BR_Y1)), region="old-brackets", material="bracket-aluminium"))
    if sc <= 200:
        out.append(shape("gasket-head", "element", "detail", 3, False, 0.15, line([(HEAD_G[0], H + GASKET_R), (HEAD_G[1], H + GASKET_R)]), region="gasket-remnants", material="epdm"))
    if sc <= 100:
        out.append(shape("gasket-loose", "element", "detail", 3.4, False, 0.15, line(LOOSE_G), region="gasket-remnants", material="epdm"))
        e = inset(sc)
        for id_, o in (("glazing-gasket", vi), ("spandrel-gasket", sp)):
            out.append(shape(id_, "element", "detail", 3, False, 0.2, poly(uv(rect_pts(o[0][0] + e, o[0][1] + e, o[2][0] - e, o[2][1] - e))), region="frame-outer"))
        for k, (y0, y1) in enumerate(((0, FR), (TR0, TR1), (H - FR, H))):
            for side, x in (("left", FR), ("right", W - FR)):
                out.append(shape(f"cap-joint-{side}-{k + 1}", "element", "detail", 3, False, 0.3, line([(x, y0 + e), (x, y1 - e)]), region="frame-outer"))
        out.append(shape("reflex-a", "element", "glazing", 3, False, 0.3, line([(0.33, 1.72), (0.78, 2.62)]), region="vision-glass"))
    if sc == 50:
        out.append(shape("reflex-b", "element", "glazing", 3, False, 0.3, line([(0.47, 1.66), (0.80, 2.32)]), region="vision-glass"))
        out.append(shape("tape-residue", "element", "texture", 3.1, False, 0.35, poly(uv([(0.14, 3.2), (0.36, 3.2), (0.36, 3.29), (0.14, 3.29)])), region="glass-room-face"))
        out.append(shape("sealant-residue-left", "element", "texture", 3.2, False, 0.3, line([(0.006, 0.4), (0.006, 1.9)]), region="frame-outer"))
        out.append(shape("sealant-residue-right", "element", "texture", 3.2, False, 0.3, line([(W - 0.006, 1.5), (W - 0.006, 3.3)]), region="frame-outer"))
        for k, x in enumerate((0.3, 1.05)):
            out.append(shape(f"blind-fixing-hole-{k + 1}", "element", "detail", 3.3, False, 0.3, ellipse(x, v((TR0 + TR1) / 2), 0.008), region="frame-outer"))
        out.append(shape("scratch-a", "element", "texture", 3.2, False, 0.4, line([(0.22, 0.78), (0.52, 0.66), (0.83, 0.61)]), region="spandrel-face"))
        out.append(shape("scratch-b", "element", "texture", 3.2, False, 0.4, line([(0.92, 0.33), (1.14, 0.22)]), region="spandrel-face"))
        out.append(shape("dent", "element", "texture", 3.2, False, 0.4, poly(uv([(0.50, 0.30), (0.58, 0.27), (0.65, 0.31), (0.62, 0.38), (0.53, 0.38)])), region="spandrel-face"))
        for k, x in enumerate((0.36, 0.71, 0.99)):
            out.append(shape(f"run-off-streak-{k + 1}", "element", "texture", 3.2, False, 0.45, line([(x, TR0 - 0.005), (x + 0.004, TR0 - 0.1 - 0.05 * k)]), region="spandrel-face"))
        out.append(shape("foil-remnant", "element", "texture", 3.2, False, 0.35, line([(0.008, 3.33), (0.03, 3.36), (0.012, 3.4), (0.032, 3.44)]), region="frame-outer"))
    for s in out:
        s["solid"] = elevation_depth(s["id"], sc)
    return out


def elevation_depth(id_, sc):
    """📐️ The depth span of an elevation shape of the element, so that the leaning and hanging poses project it truly."""
    if id_ == "inner-profiles":
        return ext(Z_BB, Z_IN)
    if id_ == "caps":
        return ext(Z_OUT, Z_CB if sc == 50 else Z_BB)
    if id_ == "frame":
        return ext(Z_OUT, Z_IN)
    if id_ == "spandrel-sheet":
        return ext(Z_CB, Z_CB + SHEET if sc == 50 else Z_TRAY1)
    if id_ == "glass":
        return ext(Z_CB, Z_BB)
    if id_ == "interlock-leg":
        return ext(0.0, FIN)
    if id_.startswith("hook-bracket"):
        return ext(Z_IN, BR_Z1)
    if id_ == "gasket-head":
        return ext(0.01 - GASKET_R, 0.01 + GASKET_R)
    if id_ == "gasket-loose":
        return ext(LOOSE_Z - LOOSE_R, LOOSE_Z + LOOSE_R)
    if id_ == "tape-residue":
        return ext(Z_BB, Z_BB + 0.001)
    if id_.startswith("reflex"):
        return ext(Z_CB - 0.001, Z_CB)
    return ext(Z_OUT - 0.001, Z_OUT)


def element_front(sc):
    """🏢️ The element in the front elevation: the side of the right mullion with cap, thermal break and inner profile as lateral solids, the hook bracket, the lifting hole and the loose gasket."""
    full = uv(FULL)
    out = []
    if sc == 50:
        out.append(shape("cap-edge", "element", "body", 2.0, True, 0.4, poly(full), region="frame-outer", material=AL, solid=ext(Z_OUT, Z_CB)))
        out.append(shape("break-edge", "element", "body", 2.1, True, 0.15, poly(uv(BREAK_OUT)), region="thermal-break", material="polyamide", solid=ext(Z_CB, Z_BB)))
        out.append(shape("profile-edge", "element", "body", 2.2, True, 0.5, poly(full), region="frame-inner", material=ALI, solid=ext(Z_BB, Z_IN)))
        out.append(shape("interlock-leg", "element", "body", 2.4, True, 0.42, poly(uv(rect_pts(W, 0, W + FIN, H))), region="frame-inner", material=ALI, solid=ext(0.0, FIN)))
    elif sc == 100:
        out.append(shape("cap-edge", "element", "body", 2.0, True, 0.38, poly(full), regions=["frame-outer", "thermal-break"], material=AL, solid=ext(Z_OUT, Z_BB)))
        out.append(shape("profile-edge", "element", "body", 2.2, True, 0.5, poly(full), region="frame-inner", material=ALI, solid=ext(Z_BB, Z_IN)))
    else:
        out.append(shape("frame-edge", "element", "body", 2.0, True, 0.42, poly(full), regions=FRAME_REGIONS + (GLASS_REGIONS + SPANDREL_REGIONS if sc == 500 else []), material=AL, solid=ext(Z_OUT, Z_IN)))
    if sc <= 100:
        out.append(shape("hook-bracket", "element", "body", 3, True, 0.3, poly(rest(BRACKET if sc == 50 else BRACKET_MID)), region="old-brackets", material="bracket-aluminium"))
    else:
        half = 0.015 if sc == 200 else 0.0375
        out.append(shape("hook-bracket", "element", "body", 3, True, 0.3, poly(uv(rect_pts(W - 2 * half, BR_Y0, W, BR_Y1))), region="old-brackets", material="bracket-aluminium", solid=ext(Z_IN, BR_Z1)))
    if sc == 50:
        out.append(shape("jacking-bolt", "element", "body", 3.1, True, 0.25, poly(rest(rect_pts(BOLT_Z - BOLT_R, BOLT_Y0, BOLT_Z + BOLT_R, BOLT_Y1))), region="old-brackets", material="bracket-aluminium"))
        out.append(shape("lifting-hole", "element", "detail", 3.2, False, 0.2, ellipse(LIFT_Z, HB + LIFT_Y, 0.011), region="frame-inner"))
        out.append(shape("shackle-wear", "element", "texture", 3.2, False, 0.3, poly(rest([(LIFT_Z - 0.018, LIFT_Y + 0.016), (LIFT_Z, LIFT_Y + 0.026), (LIFT_Z + 0.018, LIFT_Y + 0.016)]), closed=False), region="frame-inner"))
        for k, y in enumerate((BR_Y0 + 0.03, BR_Y0 + 0.09)):
            out.append(shape(f"bracket-screw-{k + 1}", "element", "texture", 3.2, False, 0.2, ellipse(0.095, HB + y, 0.005), region="old-brackets"))
    if sc <= 100:
        out.append(shape("gasket-loose", "element", "detail", 3.4, False, 0.15, poly(rest([(LOOSE_Z, LOOSE_G[0][1]), (LOOSE_Z, LOOSE_G[1][1])]), closed=False), region="gasket-remnants", material="epdm"))
    return out


def element_plan(sc):
    """🏢️ The element from above: the leaning frame as a lateral solid with its head profile, the glass and the sheet seen on the leaning face, the hook brackets."""
    sp, vi = OPENINGS[sc]
    top = uv(rect_pts(0.0, H - 0.02, W, H))
    out = [shape("element-plan", "element", "body", 2, True, 0.42, poly(uv(FULL)), material=AL, solid=ext(Z_OUT, Z_IN), **({"regions": FRAME_REGIONS} if sc >= 200 else {"region": "frame-outer"}))]
    if sc == 50:
        out.append(shape("spandrel-sheet", "element", "body", 2.5, True, 0.62, poly(uv(sp)), regions=SPANDREL_REGIONS, material="coated-aluminium-sheet", solid=ext(Z_CB, Z_BB)))
        out.append(shape("glass", "element", "glazing", 2.5, True, 0.15, poly(uv(vi)), regions=GLASS_REGIONS, material="float-glass", solid=ext(Z_CB, Z_BB)))
        out.append(shape("head-break", "element", "body", 3, True, 0.15, poly(top), region="thermal-break", material="polyamide", solid=ext(Z_CB, Z_BB)))
        out.append(shape("head-profile", "element", "body", 3, True, 0.5, poly(top), region="frame-inner", material=ALI, solid=ext(Z_BB, Z_IN)))
        for k, x0 in zip("ab", (0.0, W - FR)):
            out.append(shape(f"mullion-end-dam-{k}", "element", "detail", 3.2, True, 0.12, poly(uv(rect_pts(x0 + WALL, DAM_Y[0], x0 + FR - WALL, DAM_Y[1]))), region="frame-inner", material="epdm", solid=ext(Z_BB + WALL, Z_IN - WALL)))
            g0 = 0.022 if k == "a" else W - FR
            out.append(shape(f"gasket-line-{k}", "element", "detail", 3.3, True, 0.1, poly(uv(rect_pts(g0, H - 0.02, g0 + 0.018, H))), region="frame-outer", material="epdm", solid=ext(CAP_F, Z_CB)))
    elif sc == 100:
        out.append(shape("head-profile", "element", "body", 3, True, 0.5, poly(top), regions=["thermal-break", "frame-inner"], material=ALI, solid=ext(Z_BB, Z_IN)))
    for k, xc in zip("ab", BR_XC):
        half = {50: BR_T / 2, 100: BR_T / 2, 200: 0.015, 500: 0.0375}[sc]
        xm = xc if sc <= 100 else (half if k == "a" else W - half)
        out.append(shape(f"hook-bracket-{k}", "element", "body", 4, True, 0.3, poly(uv(rect_pts(xm - half, BR_Y0, xm + half, BR_Y1))), region="old-brackets", material="bracket-aluminium", solid=ext(Z_IN, BR_Z1)))
    return out


def pads_2d(sc, view):
    """🪵️ The two squared-timber pads in one view."""
    out = []
    for k, xr in zip("ab", RUN_X):
        g = {"elevation": rect(0, 0, RUN_W, PAD_H), "front": rect(PAD_Z0, RUN_H, PAD_Z1, HB), "plan": rect(xr - RUN_W / 2, PAD_Z0, xr + RUN_W / 2, PAD_Z1)}[view]
        out.append(shape(f"pad-{k}", f"pad-{k}", "body", 1.5, True, 0.6, g, region="pad-timber", material="pad-softwood"))
        if view == "elevation" and sc <= 100:
            out.append(shape(f"pad-grain-{k}", f"pad-{k}", "texture", 1.6, False, 0.3, poly([(0.012, 0.024), (0.04, 0.058), (0.068, 0.024)], closed=False), region="pad-timber"))
    return out


def stillage_2d(sc, view):
    """🏗️ The stillage in one view at a scale: runners, cross beams, leaning posts with rubber strips, back braces and top rail; posts and strips merge from 1:100, each side frame is one shape from 1:200."""
    st = {"region": "stillage-frame", "material": ST}
    both = {"regions": ["stillage-frame", "rubber-pads"], "material": ST}
    rail = RAIL if sc < 500 else 0.08
    out = []
    if view == "elevation":
        out.append(shape("top-rail", "stillage", "body", 0.2, True, 0.33, rect(0, POST_TOP, W, POST_TOP + rail), **st))
        for k, xr in zip("ab", RUN_X):
            if sc <= 100:
                out.append(shape(f"post-{k}", "stillage", "body", 0.1, True, 0.35, rect(xr - POST / 2, RUN_H, xr + POST / 2, POST_TOP), **(st if sc == 50 else both)))
                out.append(shape(f"runner-{k}", "stillage", "body", 0.3, True, 0.3, rect(xr - RUN_W / 2, 0, xr + RUN_W / 2, RUN_H), **st))
                if sc == 50:
                    out.append(shape(f"rubber-strip-{k}", "stillage", "body", 0.15, True, 0.12, rect(xr - RUB_W / 2, RUB_Y0, xr + RUB_W / 2, RUB_Y1), region="rubber-pads", material="rubber-strip"))
            else:
                out.append(shape(f"side-frame-{k}", "stillage", "body", 0.1, True, 0.32, rect(xr - RUN_W / 2, 0, xr + RUN_W / 2, POST_TOP), **both))
        out.append(shape("cross-beam", "stillage", "body", 0.4, True, 0.3, rect(BEAM_X0, 0, BEAM_X1, RUN_H), **st))
    elif view == "front":
        if sc <= 100:
            out.append(shape("runner", "stillage", "body", 0.3, True, 0.3, rect(ZB0, 0, ZB1, RUN_H), **st))
            out.append(shape("brace", "stillage", "body", 0.2, True, 0.33, poly(BRACE_ZY), **st))
            if sc == 50:
                out.append(shape("post", "stillage", "body", 0.25, True, 0.35, poly(POST_ZY), **st))
                out.append(shape("rubber-strip", "stillage", "body", 0.26, True, 0.12, poly(RUBBER_ZY), region="rubber-pads", material="rubber-strip"))
            else:
                out.append(shape("post", "stillage", "body", 0.25, True, 0.35, poly(POST_MERGED), **both))
        elif sc == 200:
            out.append(shape("side-frame", "stillage", "body", 0.2, True, 0.32, path([SIDE_ZY, SIDE_HOLE]), **both))
        else:
            out.append(shape("side-frame", "stillage", "body", 0.2, True, 0.32, poly(SIDE_ZY), **both))
        out.append(shape("top-rail-end", "stillage", "body", 0.28, True, 0.3, rect(Z_RAIL - rail / 2, POST_TOP, Z_RAIL + rail / 2, POST_TOP + rail), **st))
    else:
        out.append(shape("top-rail", "stillage", "body", 0.6, True, 0.33, rect(0, Z_RAIL - rail / 2, W, Z_RAIL + rail / 2), **st))
        for k, xr in zip("ab", RUN_X):
            if sc <= 100:
                out.append(shape(f"runner-{k}", "stillage", "body", 0.2, True, 0.3, rect(xr - RUN_W / 2, ZB0, xr + RUN_W / 2, ZB1), **st))
                out.append(shape(f"brace-{k}", "stillage", "body", 0.4, True, 0.33, rect(xr - POST / 2, z_b(BRACE_Y0), xr + POST / 2, BRACE_Z1), **st))
                front = z_p(RUN_H) if sc == 50 else z_f(RUN_H)
                out.append(shape(f"post-{k}", "stillage", "body", 0.5, True, 0.35, rect(xr - POST / 2, front, xr + POST / 2, z_b(POST_TOP)), **(st if sc == 50 else both)))
                if sc == 50:
                    out.append(shape(f"rubber-strip-{k}", "stillage", "body", 0.45, True, 0.12, rect(xr - RUB_W / 2, z_f(RUB_Y0), xr + RUB_W / 2, z_p(RUB_Y1)), region="rubber-pads", material="rubber-strip"))
            else:
                out.append(shape(f"side-frame-{k}", "stillage", "body", 0.5, True, 0.32, rect(xr - RUN_W / 2, ZB0, xr + RUN_W / 2, ZB1), **both))
        for id_, (z0, z1) in (("sole-beam", beam_span(sc, 0)), ("cross-beam-rear", beam_span(sc, 1))):
            out.append(shape(id_, "stillage", "body", 0.3, True, 0.3, rect(BEAM_X0, z0, BEAM_X1, z1), **st))
    return out


def beam_span(sc, k):
    """📏️ The lateral span of the sole beam under the element foot (0) or of the rear cross beam (1)."""
    return BEAM_Z[k] - RUN_W / 2, BEAM_Z[k] + RUN_W / 2


def geometry(sc):
    """🗺️ The three views of one scale."""
    return {
        "elevation": stillage_2d(sc, "elevation") + pads_2d(sc, "elevation") + element_elevation(sc),
        "front": stillage_2d(sc, "front") + pads_2d(sc, "front") + element_front(sc),
        "plan": stillage_2d(sc, "plan") + pads_2d(sc, "plan") + element_plan(sc),
    }


def solid(id_, bone, material, tone, kind, role="body", **fields):
    """🧊️ A volume solid of a bone in its rest frame."""
    s = {"id": id_, "kind": kind, "bone": bone, "material": material, "role": role, "tone": tone}
    s.update(fields)
    return s


def plate(id_, material, tone, outer, holes, z0, z1, **extra):
    """🟫️ An element part: an outline with holes in the (u, v) plane, extruded across the depth."""
    fields = {"profile": uv(outer), "plane": "xy", "from": w(z0), "to": w(z1)}
    if holes:
        fields["holes"] = [uv(h) for h in holes]
    fields.update(extra)
    return solid(id_, "element", material, tone, "extrude", **fields)


def box(id_, bone, material, tone, size, at, **extra):
    """📦️ A centred box."""
    return solid(id_, bone, material, tone, "box", size=[r(s_) for s_ in size], transform={"translation": [r(a) for a in at]}, **extra)


def yz_prism(id_, bone, material, tone, zy_points, x0, x1, holes=None, **extra):
    """🔺️ An outline in the (height, lateral) plane extruded along the width."""
    fields = {"profile": [[r(y), r(z)] for (z, y) in zy_points], "plane": "yz", "from": r(x0), "to": r(x1)}
    if holes:
        fields["holes"] = [[[r(y), r(z)] for (z, y) in h] for h in holes]
    fields.update(extra)
    return solid(id_, bone, material, tone, "extrude", **fields)


CAP_F, WALL = -0.067, 0.0025
CAP_T = [(Z_OUT, 0.0), (Z_OUT, FR), (CAP_F, FR), (CAP_F, 0.022), (Z_CB, 0.022), (Z_CB, 0.006), (CAP_F, 0.006), (CAP_F, 0.0)]
CAP_MID = [(Z_OUT, TR0), (Z_OUT, TR1), (CAP_F, TR1), (CAP_F, TR1 - 0.018), (Z_CB, TR1 - 0.018), (Z_CB, TR0 + 0.018), (CAP_F, TR0 + 0.018), (CAP_F, TR0)]


def flipped(points, about):
    """🪞️ A section mirrored across the member axis, kept in the same winding."""
    return [(z, about - c) for (z, c) in reversed(points)]


def box_section(c0, c1):
    """🔲️ The hollow inner profile 108 mm deep with 2.5 mm walls between two coordinates across the member: outline and bore."""
    return rect_pts(Z_BB, c0, Z_IN, c1), rect_pts(Z_BB + WALL, c0 + WALL, Z_IN - WALL, c1 - WALL)


def upright(id_, material, tone, zx_points, y0, y1, holes=None, **extra):
    """🧍️ A true section in the (depth, width) plane extruded up an element mullion."""
    fields = {"profile": [[w(z), u(x)] for (z, x) in zx_points], "plane": "zx", "from": v(y0), "to": v(y1)}
    if holes:
        fields["holes"] = [[[w(z), u(x)] for (z, x) in h] for h in holes]
    fields.update(extra)
    return solid(id_, "element", material, tone, "extrude", **fields)


def across(id_, material, tone, zy_points, holes=None, **extra):
    """↔️ A true section in the (depth, height) plane extruded along an element transom between the mullions."""
    return yz_prism(id_, "element", material, tone, local(zy_points), u(FR), u(W - FR), holes=[local(h) for h in holes] if holes else None, **extra)


def frame_sections():
    """🏗️ The frame of 1:50 as extruded sections: T-shaped outer caps whose web meets the thermal break and leaves the gasket recess at the glass, hollow inner boxes, and the outer glazing gaskets in the recess."""
    twice = {"count": 2, "translation": [r(W - FR), 0, 0]}
    out = [
        upright("caps", AL, 0.4, CAP_T, 0, H),
        upright("caps-right", AL, 0.4, flipped(CAP_T, W), 0, H),
        across("cap-sill", AL, 0.4, CAP_T),
        across("cap-middle", AL, 0.4, CAP_MID),
        across("cap-head", AL, 0.4, flipped(CAP_T, H)),
        plate("thermal-break", "polyamide", 0.15, BREAK_OUT, [BREAK_SP, BREAK_VI], Z_CB, Z_BB),
    ]
    outer, bore = box_section(0.0, FR)
    out.append(upright("mullion-profiles", ALI, 0.5, outer, 0, H, holes=[bore], repeat=twice))
    bore_of_mullion = bore
    for id_, (c0, c1) in (("sill-transom", (0.0, FR)), ("middle-transom", (TR0, TR1)), ("head-transom", (H - FR, H))):
        outer, bore = box_section(c0, c1)
        out.append(across(id_, ALI, 0.5, outer, holes=[bore]))
    out.append(upright("mullion-end-dams", "epdm", 0.12, bore_of_mullion, DAM_Y[0], DAM_Y[1], role="detail", repeat=twice))
    recess = dict(role="detail", slender=True)
    out.append(upright("glazing-gaskets", "epdm", 0.12, rect_pts(CAP_F, 0.022, Z_CB, FR), 0.022, H - 0.022, repeat={"count": 2, "translation": [r(W - FR - 0.022), 0, 0]}, **recess))
    out.append(across("glazing-gaskets-sill-head", "epdm", 0.12, rect_pts(CAP_F, 0.022, Z_CB, FR), repeat={"count": 2, "translation": [0, r(H - FR - 0.022), 0]}, **recess))
    out.append(across("glazing-gaskets-middle", "epdm", 0.12, rect_pts(CAP_F, TR0, Z_CB, TR0 + 0.018), repeat={"count": 2, "translation": [0, r(TR1 - TR0 - 0.018), 0]}, **recess))
    return out


def local(zy_points):
    """🔁️ Element (z, y) points to the bone-local (w, v) of the element."""
    return [(w(z), v(y)) for (z, y) in zy_points]


PAIR = {"count": 2, "translation": [r(PAIR_X), 0, 0]}
FEATURE = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}


def stillage_solids(sc):
    """🏗️ The stillage of a scale: hollow-section runners, cross beams, leaning posts, rubber strips, braces and rail at 1:50; posts take their strips in from 1:100; each side frame is one extrusion from 1:200."""
    steel, t = ST, 0.34
    rail = RAIL if sc < 500 else 0.08
    out = [box("top-rail", "stillage", steel, t, [W, rail, rail], [W / 2, POST_TOP + rail / 2, Z_RAIL])]
    beams = box("cross-beams", "stillage", steel, 0.3, [BEAM_X1 - BEAM_X0, RUN_H, RUN_W], [(BEAM_X0 + BEAM_X1) / 2, RUN_H / 2, BEAM_Z[0]], repeat={"count": 2, "translation": [0, 0, r(BEAM_Z[1] - BEAM_Z[0])]})
    x0 = RUN_X[0] - POST / 2
    if sc <= 100:
        out.append(box("runners", "stillage", steel, 0.3, [RUN_W, RUN_H, ZB1 - ZB0], [RUN_X[0], RUN_H / 2, (ZB0 + ZB1) / 2], repeat=PAIR))
        out.append(beams)
        out.append(yz_prism("posts", "stillage", steel, t, POST_ZY if sc == 50 else POST_MERGED, x0, x0 + POST, repeat=PAIR))
        if sc == 50:
            out.append(yz_prism("rubber-strips", "stillage", "rubber-strip", 0.12, RUBBER_ZY, RUN_X[0] - RUB_W / 2, RUN_X[0] + RUB_W / 2, repeat=PAIR))
        out.append(yz_prism("braces", "stillage", steel, t, BRACE_ZY, x0, x0 + POST, repeat=PAIR))
    else:
        out.append(yz_prism("side-frames", "stillage", steel, t, SIDE_ZY, RUN_X[0] - RUN_W / 2, RUN_X[0] + RUN_W / 2, holes=[SIDE_HOLE] if sc == 200 else None, repeat=PAIR))
        out.append(beams)
    return out


def pad_solids():
    """🪵️ The two squared-timber pads on their own bones."""
    return [box(f"pad-{k}", f"pad-{k}", "pad-softwood", 0.6, [RUN_W, PAD_H, PAD_Z1 - PAD_Z0], [RUN_W / 2, PAD_H / 2, (PAD_Z0 + PAD_Z1) / 2]) for k in "ab"]


def gasket_head():
    """➰️ The loose stack-joint gasket lying on the head transom."""
    return solid("gasket-head", "element", "epdm", 0.15, "capsule", role="detail", p0=[u(HEAD_G[0]), v(H + GASKET_R), w(0.01)], p1=[u(HEAD_G[1]), v(H + GASKET_R), w(0.01)], r0=GASKET_R, r1=GASKET_R, slender=True)


def gasket_loose():
    """➰️ The glazing gasket pulled out of the rebate, hanging in front of the left cap."""
    return solid("gasket-loose", "element", "epdm", 0.15, "capsule", role="detail", p0=[u(LOOSE_G[0][0]), v(LOOSE_G[0][1]), w(LOOSE_Z)], p1=[u(LOOSE_G[1][0]), v(LOOSE_G[1][1]), w(LOOSE_Z)], r0=LOOSE_R, r1=LOOSE_R, slender=True)


def bracket_blocks(sc):
    """🪝️ The hook brackets of 1:200 and 1:500 as blocks of their outline, as wide as the smallest feature."""
    t = FEATURE[sc]
    return box("hook-brackets", "element", "bracket-aluminium", 0.3, [t, BR_Y1 - BR_Y0, BR_Z1 - Z_IN], [u(t / 2), v((BR_Y0 + BR_Y1) / 2), w((Z_IN + BR_Z1) / 2)], repeat={"count": 2, "translation": [r(W - t), 0, 0]})


def element_solids(sc):
    """🏢️ The element body of a scale: caps, thermal break, inner profiles, insulating glass, spandrel sandwich, brackets and gaskets, generalised towards 1:500."""
    gl, sh = "float-glass", "coated-aluminium-sheet"
    if sc == 50:
        return frame_sections() + [
            plate("interlock-leg", ALI, 0.45, rect_pts(W, 0, W + FIN, H), [], 0.0, FIN),
            plate("pane-out", gl, 0.15, IGU, [], Z_CB, Z_CB + PANE, role="glazing", sheet=True),
            plate("spacer", "edge-seal", 0.25, IGU, [IGU_IN], Z_CB + PANE, Z_BB - PANE),
            plate("pane-in", gl, 0.15, IGU, [], Z_BB - PANE, Z_BB, role="glazing", sheet=True),
            plate("spandrel-sheet", sh, 0.62, SHEET_R, [], Z_CB, Z_CB + SHEET, sheet=True),
            plate("spandrel-wool", "mineral-wool", 0.85, SP, [], Z_CB + SHEET, Z_WOOL1),
            plate("spandrel-tray", "galvanised-steel", 0.55, SP, [], Z_WOOL1, Z_TRAY1, sheet=True),
            yz_prism("hook-brackets", "element", "bracket-aluminium", 0.3, local(BRACKET), u(BR_X0), u(BR_X0 + BR_T), repeat={"count": 2, "translation": [r(W - 2 * BR_X0 - BR_T), 0, 0]}),
            solid("jacking-bolts", "element", "bracket-aluminium", 0.25, "capsule", p0=[u(BR_XC[0]), v(BOLT_Y0), w(BOLT_Z)], p1=[u(BR_XC[0]), v(BOLT_Y1 - BOLT_R), w(BOLT_Z)], r0=BOLT_R, r1=BOLT_R, repeat={"count": 2, "translation": [r(BR_XC[1] - BR_XC[0]), 0, 0]}),
            gasket_head(), gasket_loose(),
        ]
    if sc == 100:
        return [
            plate("caps", AL, 0.4, FULL, [SP, VI], Z_OUT, Z_BB),
            plate("inner-profiles", ALI, 0.5, FULL, [SP, VI], Z_BB, Z_IN),
            plate("insulating-glass", gl, 0.15, IGU, [], Z_CB, Z_BB, role="glazing"),
            plate("spandrel-panel", sh, 0.62, SP, [], Z_CB, Z_TRAY1),
            yz_prism("hook-brackets", "element", "bracket-aluminium", 0.3, local(BRACKET_MID), u(BR_X0), u(BR_X0 + BR_T), repeat={"count": 2, "translation": [r(W - 2 * BR_X0 - BR_T), 0, 0]}),
            gasket_head(), gasket_loose(),
        ]
    sp, vi = OPENINGS[sc]
    out = [
        plate("frame", AL, 0.4, FULL, [sp, vi], Z_OUT, Z_IN),
        plate("insulating-glass", gl, 0.15, vi, [], Z_CB, Z_BB, role="glazing" if sc == 200 else "body", sheet=True),
        plate("spandrel-panel", sh, 0.62, sp, [], Z_CB, Z_TRAY1),
        bracket_blocks(sc),
    ]
    if sc == 200:
        out.append(gasket_head())
    return out


def ref(id_, of, **label):
    """🔗️ A thermal or structural solid that reuses a body solid of the same scale."""
    s = {"id": id_, "of": of}
    s.update(label)
    return s


EDGES = ["-u", "+u", "-v", "+v"]


def zone(id_, material, outline, z1, region_):
    """🩹️ The room-side surface zone of the inner pane or the tray, as thick as that sheet: only its room face counts."""
    return plate(id_, material, 0.7, outline, [], z1 - (PANE if material == "float-glass" else TRAY), z1, sheet=True, region=region_, sectionFaces=["-w"] + EDGES)


def bars(id_, material, x0, x1, z0, z1, region_, y0=0.0, y1=H):
    """📏️ Two upright bars at their true section along both mullions, kept slender where the scale merges the frame."""
    return plate(id_, material, 0.4, rect_pts(x0, y0, x1, y1), [], z0, z1, slender=True, region=region_, repeat={"count": 2, "translation": [r(W - x0 - x1), 0, 0]})


def thermal_solids(sc, body):
    """🌡️ The thermal list of a scale: glass and spandrel as nested layers at 1:50 and as one plate each from 1:100, their room-face zones, the three frame regions, brackets, gaskets, stillage, strips and pads."""
    ids = [s["id"] for s in body]
    sp, vi = OPENINGS[sc]
    out = []
    if sc == 50:
        out += [ref("th-pane-in", "pane-in", region="vision-glass", layer="pane-in"), ref("th-spacer", "spacer", region="vision-glass", layer="cavity"),
                plate("th-cavity", "argon-cavity", 0.9, IGU_IN, [], Z_CB + PANE, Z_BB - PANE, region="vision-glass", layer="cavity"),
                ref("th-pane-out", "pane-out", region="vision-glass", layer="pane-out", sectionFaces=EDGES),
                ref("th-spandrel-tray", "spandrel-tray", region="spandrel-face", layer="steel-tray"), ref("th-spandrel-wool", "spandrel-wool", region="spandrel-face", layer="wool"),
                ref("th-spandrel-sheet", "spandrel-sheet", region="spandrel-face", layer="outer-sheet", sectionFaces=EDGES),
                ref("th-thermal-break", "thermal-break", region="thermal-break"), ref("th-interlock-leg", "interlock-leg", region="frame-inner")]
        out += [ref(f"th-{i}", i, region="frame-outer") for i in ("caps", "caps-right", "cap-sill", "cap-middle", "cap-head")]
        inner = {"region": "frame-inner"}
        out += [plate("th-mullion-profiles", ALI, 0.5, rect_pts(0, 0, FR, H), [], Z_BB, Z_IN, repeat={"count": 2, "translation": [r(W - FR), 0, 0]}) | inner,
                plate("th-sill-transom", ALI, 0.5, rect_pts(FR, 0, W - FR, FR), [], Z_BB, Z_IN) | inner,
                plate("th-middle-transom", ALI, 0.5, rect_pts(FR, TR0, W - FR, TR1), [], Z_BB, Z_IN) | inner,
                plate("th-head-transom", ALI, 0.5, rect_pts(FR, H - FR, W - FR, H), [], Z_BB, Z_IN) | inner]
        out += [zone("th-glass-room-face", "float-glass", VI, Z_BB, "glass-room-face"), zone("th-tray-room-face", "galvanised-steel", SP, Z_TRAY1, "spandrel-tray-face")]
    else:
        out += [ref("th-insulating-glass", "insulating-glass", region="vision-glass", sectionFaces=["+w"] + EDGES), ref("th-spandrel-panel", "spandrel-panel", region="spandrel-face", sectionFaces=["+w"] + EDGES),
                zone("th-glass-room-face", "float-glass", vi, Z_BB, "glass-room-face"), zone("th-tray-room-face", "galvanised-steel", sp, Z_TRAY1, "spandrel-tray-face")]
        if sc == 100:
            out += [ref("th-caps", "caps", region="frame-outer", sectionFaces=["+w"]), ref("th-inner-profiles", "inner-profiles", region="frame-inner"),
                    plate("th-thermal-break", "polyamide", 0.15, BREAK_OUT, [BREAK_SP, BREAK_VI], Z_CB, Z_BB, region="thermal-break")]
        elif sc == 200:
            out += [plate("th-caps", AL, 0.4, FULL, [sp, vi], Z_OUT, Z_BB, region="frame-outer", sectionFaces=["+w"]), plate("th-inner-profiles", ALI, 0.5, FULL, [sp, vi], Z_BB, Z_IN, region="frame-inner", sectionFaces=["-w"]),
                    bars("th-thermal-break", "polyamide", 0.006, 0.022, Z_CB, Z_BB, "thermal-break", 0.006, H - 0.006),
                    plate("th-thermal-break-middle", "polyamide", 0.15, rect_pts(0.022, TR0 + 0.018, W - 0.022, TR1 - 0.018), [], Z_CB, Z_BB, slender=True, region="thermal-break")]
        else:
            out += [ref("th-frame", "frame", region="frame-inner"), bars("th-caps", AL, 0.0, FR, Z_OUT, Z_CB, "frame-outer"),
                    bars("th-thermal-break", "polyamide", 0.006, 0.022, Z_CB, Z_BB, "thermal-break", 0.006, H - 0.006)]
    out += [ref(f"th-{i}", i, region="old-brackets") for i in ids if i.startswith(("hook-", "jacking-"))]
    if "gasket-head" in ids:
        out += [ref(f"th-{i}", i, region="gasket-remnants") for i in ids if i.startswith("gasket-")]
    else:
        out.append(gasket_head() | {"id": "th-gasket-head", "region": "gasket-remnants"})
    out += [ref(f"th-{i}", i, region="stillage-frame") for i in ids if i.startswith(("top-rail", "runners", "cross-beams", "posts", "braces", "side-frames"))]
    if sc == 50:
        out.append(ref("th-rubber-strips", "rubber-strips", region="rubber-pads"))
    else:
        out.append(yz_prism("th-rubber-strips", "stillage", "rubber-strip", 0.12, RUBBER_ZY, RUN_X[0] - RUB_W / 2, RUN_X[0] + RUB_W / 2, repeat=PAIR, slender=True, region="rubber-pads"))
    out += [ref(f"th-{i}", i, region="pad-timber") for i in ids if i.startswith("pad-")]
    return out


def structure_solids(sc, body):
    """🏗️ The structural list of a scale: the inner mullion and transom profiles (never the glass or the caps), the hook brackets, the tilt joint along the inner bottom edge, the mass at the centre of mass, the stillage and the pads."""
    ids = [s["id"] for s in body]
    f = FEATURE[sc]
    el = {"member": "element", "part": "member"}
    out = []
    if sc == 50:
        out += [ref(f"st-{i}", i, **el) for i in ("mullion-profiles", "sill-transom", "middle-transom", "head-transom")]
    elif sc == 100:
        out.append(ref("st-inner-profiles", "inner-profiles", **el))
    elif sc == 200:
        out.append(plate("st-mullions", ALI, 0.5, rect_pts(0, 0, FR, H), [], Z_BB, Z_IN, repeat={"count": 2, "translation": [r(W - FR), 0, 0]}) | el)
        out.append(plate("st-head-transom", ALI, 0.5, rect_pts(FR, H - FR, W - FR, H), [], Z_BB, Z_IN) | el)
    else:
        out.append(plate("st-mullions", ALI, 0.5, rect_pts(0, 0, FR, H), [], Z_BB, Z_IN, slender=True, repeat={"count": 2, "translation": [r(W - FR), 0, 0]}) | el)
    out += [ref(f"st-{i}", i, **el) for i in ids if i.startswith("hook-")]
    jr = {50: 0.01, 100: 0.012, 200: 0.018, 500: 0.04}[sc]
    out.append(solid("st-tilt-joint", "element", ALI, 0.4, "capsule", p0=[jr, v(jr), w(Z_IN - jr)], p1=[W - jr, v(jr), w(Z_IN - jr)], r0=jr, r1=jr, member="element", part="joint"))
    mr = {50: 0.008, 100: 0.01, 200: 0.016, 500: 0.0375}[sc]
    out.append(solid("st-mass", "element", "float-glass", 0.3, "ellipsoid", radii=[r(2 * mr), r(2 * mr), r(mr)], transform={"translation": [u(X_COM), v(Y_COM), 0.0]}, member="element", part="mass"))
    out += [ref(f"st-{i}", i, member="stillage", part="member") for i in ids if i.startswith(("top-rail", "runners", "cross-beams", "posts", "braces", "side-frames"))]
    out += [ref(f"st-{i}", i, member=i, part="member") for i in ids if i.startswith("pad-")]
    return out


VOLUME_DECISIONS = {
    50: [T("Body: the frame as extruded sections: each half mullion and each transom has a T-shaped outer cap (8 mm face plate 40 or 60 mm wide, 16 mm web 6 mm deep that meets the thermal break and leaves the gasket recess at the glass), the polyamide thermal break 16 mm wide in the 28 mm glazing rebate, a hollow inner box 40 x 108 mm (60 mm at the middle transom) with 2.5 mm walls, open at the mullion feet and closed 10 mm below each mullion head by the 20 mm EPDM end dam of the stack joint, and the outer EPDM glazing gasket 18 x 6 mm in the recess as a true slender strip; mullions run through, transoms are butted between them; the 8 mm interlock leg on the right mullion; the insulating glass as two 6 mm panes on a 12 mm spacer frame with the open 16 mm cavity; the spandrel as 3 mm sheet, 100 mm mineral wool and 1.5 mm tray; the two 16 mm hook brackets with their notch and 12 mm jacking bolts; the loose stack-joint gasket on the head and the glazing gasket hanging out of the left rebate as true 12 and 10 mm cords.", "Körper: der Rahmen als extrudierte Querschnitte: jeder Halbpfosten und jeder Riegel hat eine T-förmige Deckschale (8-mm-Ansichtsplatte mit 40 oder 60 mm Breite, 16-mm-Steg von 6 mm Tiefe, der an die thermische Trennung anschließt und am Glas die Dichtungsnut frei lässt), die Polyamidtrennung 16 mm breit im 28-mm-Glasfalz, einen inneren Hohlkasten 40 x 108 mm (60 mm am Mittelriegel) mit 2,5 mm Wandung, an den Pfostenfüßen offen und 10 mm unter jedem Pfostenkopf durch das 20 mm dicke EPDM-Formteil des Elementstoßes verschlossen, und die äußere EPDM-Glasdichtung 18 x 6 mm in der Nut als echten schlanken Streifen; die Pfosten laufen durch, die Riegel sind dazwischen gestoßen; der 8-mm-Kopplungssteg am rechten Pfosten; das Isolierglas als zwei 6-mm-Scheiben auf einem 12-mm-Abstandhalterrahmen mit dem offenen 16-mm-Zwischenraum; das Brüstungsfeld als 3-mm-Blech, 100 mm Mineralwolle und 1,5-mm-Wanne; die beiden 16-mm-Einhängekonsolen mit Ausklinkung und 12-mm-Justierschrauben; die lose Elementstoßdichtung auf dem Kopf und die aus dem linken Falz hängende Glasdichtung als echte 12- und 10-mm-Schnüre."),
         T("Stillage: two 80 mm runners, the sole beam under the element foot and the rear cross beam, two 60 mm posts leaning 4 degrees with 10 mm rubber strips, two back braces and the top rail on the stillage bone; the pads on their own bones. Thermal: glass and spandrel as nested layers innermost first, their room faces as zones of the sheet thickness, caps (by reference), break and inner profiles (as closed bars of their outline, because the bores of the boxes exchange no heat with the yard air) as three regions. Structure: the hollow inner boxes and brackets by reference, the tilt joint along the inner bottom edge, the mass marker at the centre of mass inside the glass plane, stillage and pads; the glass, the spandrel and the caps carry nothing.", "Gestell: zwei 80-mm-Kufen, der Sohlträger unter dem Elementfuß und der hintere Querträger, zwei um 4 Grad geneigte 60-mm-Pfosten mit 10-mm-Gummistreifen, zwei Rückstreben und der Kopfholm am Gestellknochen; die Unterlagen an eigenen Knochen. Thermik: Glas und Brüstung als verschachtelte Schichten von innen nach außen, ihre Raumseiten als Zonen in Blechdicke, Deckschalen (als Verweise), Trennung und Innenprofile (als geschlossene Stäbe ihres Umrisses, weil die Kammern der Kästen keine Wärme mit der Hofluft tauschen) als drei Regionen. Tragwerk: die inneren Hohlkästen und Konsolen als Verweise, das Kippgelenk an der inneren Unterkante, die Massenmarke im Schwerpunkt in der Glasebene, Gestell und Unterlagen; Glas, Brüstung und Deckschalen tragen nichts.")],
    100: [T("Body: the 14 mm cap is under the 15 mm feature and merges with the rebate zone into one 42 mm outer ring; the inner profiles are one ring; the insulating glass is one 28 mm unit, the spandrel one 104.5 mm panel; the brackets lose their notch and bolts (12 mm), the 8 mm interlock leg is left out; both gasket cords stay. Stillage: each post takes its rubber strip in (70 mm).", "Körper: die 14-mm-Deckschale liegt unter dem Merkmal von 15 mm und geht mit der Falzzone in einem 42-mm-Außenring auf; die Innenprofile sind ein Ring; das Isolierglas ist eine 28-mm-Einheit, das Brüstungsfeld eine 104,5-mm-Platte; die Konsolen verlieren Ausklinkung und Schrauben (12 mm), der 8-mm-Kopplungssteg entfällt; beide Dichtungsschnüre bleiben. Gestell: jeder Pfosten nimmt seinen Gummistreifen auf (70 mm)."),
          T("Thermal: glass and spandrel are one plate each whose outer face is the region (room faces as zones), the break is its own ring inside the outer ring, the rubber strips stay as true slender strips. Structure: the inner ring, brackets, joint, mass, stillage and pads.", "Thermik: Glas und Brüstung sind je eine Platte, deren Außenfläche die Region ist (Raumseiten als Zonen), die Trennung ist ein eigener Ring im Außenring, die Gummistreifen bleiben als echte schlanke Streifen. Tragwerk: Innenring, Konsolen, Gelenk, Masse, Gestell und Unterlagen.")],
    200: [T("Body: caps, break and inner profiles are one frame ring 150 mm deep with 40 mm members; the 28 mm glass stays a declared sheet in the daylight opening, the spandrel a panel; the brackets are blocks 30 mm wide of their outline; only the head gasket stays as a cord. Stillage: runner, post, strip and brace of each side are one 80 mm extrusion with the triangular opening.", "Körper: Deckschalen, Trennung und Innenprofile sind ein Rahmenring von 150 mm Tiefe mit 40-mm-Stäben; das 28-mm-Glas bleibt als deklarierte Scheibe in der Lichtöffnung, die Brüstung eine Platte; die Konsolen sind 30 mm breite Blöcke ihres Umrisses; nur die Kopfdichtung bleibt als Schnur. Gestell: Kufe, Pfosten, Streifen und Strebe jeder Seite sind eine 80-mm-Extrusion mit der dreieckigen Öffnung."),
          T("Thermal: the outer 42 mm and the inner 108 mm of the frame are two own rings, the break three true slender bars along the mullions and the middle transom. Structure: the mullions and the head transom between the brackets as own bars at their 40 x 108 mm section (the merged frame ring is not the member; sill and middle transom only brace and are left out).", "Thermik: die äußeren 42 mm und die inneren 108 mm des Rahmens sind zwei eigene Ringe, die Trennung drei echte schlanke Stäbe entlang der Pfosten und des Mittelriegels. Tragwerk: die Pfosten und der Kopfriegel zwischen den Konsolen als eigene Stäbe mit ihrem Querschnitt 40 x 108 mm (der zusammengefasste Rahmenring ist nicht der Stab; Fuß- und Mittelriegel steifen nur aus und entfallen).")],
    500: [T("Body: the 40 mm frame members are under the 75 mm feature and are widened to 75 mm inwards (middle transom 80 mm), so the daylight openings shrink by 35 mm per side while the outline 1.35 x 3.50 m stays true; glass sheet and spandrel panel fill them; the brackets are blocks 75 mm wide; the gasket cords are left out of the body. Stillage: each side frame is one solid 80 mm plate without the opening, the top rail is widened from 60 to 80 mm.", "Körper: die 40-mm-Rahmenstäbe liegen unter dem Merkmal von 75 mm und sind nach innen auf 75 mm verbreitert (Mittelriegel 80 mm), die Lichtöffnungen schrumpfen also um 35 mm je Seite, während der Umriss 1,35 x 3,50 m wahr bleibt; Glasscheibe und Brüstungsplatte füllen sie; die Konsolen sind 75 mm breite Blöcke; die Dichtungsschnüre entfallen im Körper. Gestell: jeder Seitenrahmen ist eine volle 80-mm-Platte ohne Öffnung, der Kopfholm ist von 60 auf 80 mm verbreitert."),
          T("Thermal: the frame ring carries the inner profiles, caps and break are true slender bars along the mullions, the head gasket stays as a true cord. Structure: the two mullions at their true 40 x 108 mm section as slender bars, bracket blocks, joint, mass, stillage and pads. Minimal: no further merge keeps glass, spandrel, brackets and stillage apart.", "Thermik: der Rahmenring trägt die Innenprofile, Deckschalen und Trennung sind echte schlanke Stäbe entlang der Pfosten, die Kopfdichtung bleibt als echte Schnur. Tragwerk: die beiden Pfosten mit ihrem echten Querschnitt 40 x 108 mm als schlanke Stäbe, Konsolenblöcke, Gelenk, Masse, Gestell und Unterlagen. Minimal: keine weitere Zusammenfassung hält Glas, Brüstung, Konsolen und Gestell auseinander.")],
}


def volume(sc):
    """🧊️ The authored volume of one scale."""
    body = stillage_solids(sc) + pad_solids() + element_solids(sc)
    return {"status": "authored", "denominator": sc, "body": body, "thermal": thermal_solids(sc, body), "structure": structure_solids(sc, body), "decisions": VOLUME_DECISIONS[sc]}


REP_DECISIONS = {
    50: {
        "silhouette": T("Side elevation of the outer face 1.35 x 3.50 m (27 x 70 mm on paper) leaning 4 degrees in the stillage: 40 mm caps around the spandrel sheet below and the vision pane above the 60 mm middle transom, the top rail and the posts of the stillage showing through the glass, runners, cross beam and pads below. Front elevation: the side of the right mullion with cap, thermal break and inner profile (14 / 28 / 108 mm), the hook bracket at its head, leaning on the rubber strip of the post with the back brace. Plan: the leaning element with its head profile and, at both mullion heads, the cut section (cap web, gasket line at the glass, the bore of the hollow box with its dark end dam) over runners, cross beams, posts and braces.", "Seitenansicht der Außenfläche 1,35 x 3,50 m (27 x 70 mm auf dem Papier) mit 4 Grad Neigung im Gestell: 40-mm-Deckschalen um das Brüstungsblech unten und die Sichtscheibe über dem 60-mm-Mittelriegel, Kopfholm und Pfosten des Gestells scheinen durch das Glas, darunter Kufen, Querträger und Unterlagen. Vorderansicht: die Seite des rechten Pfostens mit Deckschale, thermischer Trennung und Innenprofil (14 / 28 / 108 mm), die Einhängekonsole an seinem Kopf, angelehnt an den Gummistreifen des Gestellpfostens mit der Rückstrebe. Draufsicht: das geneigte Element mit seinem Kopfprofil und an beiden Pfostenköpfen dem Querschnitt (Deckschalensteg, Dichtungslinie am Glas, die Kammer des Hohlkastens mit ihrem dunklen Formteil) über Kufen, Querträgern, Pfosten und Streben."),
        "retained": T("The traces of use: the loose stack-joint gasket on the head, the glazing gasket hanging out of the left rebate, sealant residue along both mullion edges, two fixing holes of a removed blind in the middle transom, scratches, a dent and run-off streaks on the spandrel sheet, tape residue on the glass, a foil remnant, the lifting hole with shackle wear and the bracket screws in the front view; the butt joints of the caps and the glazing gaskets.", "Die Gebrauchsspuren: die lose Elementstoßdichtung auf dem Kopf, die aus dem linken Falz hängende Glasdichtung, Dichtstoffreste entlang beider Pfostenkanten, zwei Befestigungslöcher eines entfernten Sonnenschutzes im Mittelriegel, Kratzer, eine Delle und Ablaufspuren auf dem Brüstungsblech, Klebebandreste auf dem Glas, ein Folienrest, die Hebebohrung mit Schäkelabrieb und die Konsolenschrauben in der Vorderansicht; die Stöße der Deckschalen und die Glasdichtungen."),
        "merged": T("The inner profiles are the hidden back cell of the caps; the hook brackets are drawn behind the mullions; room faces of glass and tray share the cell of their outer face.", "Die Innenprofile sind die verdeckte Rückzelle der Deckschalen; die Einhängekonsolen sind hinter den Pfosten gezeichnet; die Raumseiten von Glas und Wanne teilen die Zelle ihrer Außenfläche."),
        "omitted": T("Screw channels, inner webs and the inner gasket grooves of the hollow profiles (under 7.5 mm), the room-face zones of the thermal model, the mineral wool behind the sheet, any type plate.", "Schraubkanäle, Innenstege und die inneren Dichtungsnuten der Hohlprofile (unter 7,5 mm), die Raumseitenzonen des Thermikmodells, die Mineralwolle hinter dem Blech, jedes Typenschild."),
        "thinElements": T("The gasket cords (12 and 10 mm) are strokes of 0.18 mm, the interlock leg (8 mm, 0.16 mm) and the jacking bolt (12 mm) are filled shapes at true size; strokes along edges sit half a pen inside the body.", "Die Dichtungsschnüre (12 und 10 mm) sind Striche mit 0,18 mm, der Kopplungssteg (8 mm, 0,16 mm) und die Justierschraube (12 mm) sind gefüllte Formen in wahrer Größe; Striche entlang von Kanten liegen eine halbe Feder im Körper."),
        "hatching": T("No hatch: nothing is cut; glass, sheet, aluminium, rubber and timber read by tone.", "Keine Schraffur: nichts ist geschnitten; Glas, Blech, Aluminium, Gummi und Holz lesen sich über den Tonwert."),
        "styles": T("Outline 0.35 mm, details 0.18 mm, texture 0.1 mm, glazing 0.13 mm; glass dark, sheet light, aluminium mid grey, rubber black, timber warm grey.", "Kontur 0,35 mm, Details 0,18 mm, Textur 0,1 mm, Verglasung 0,13 mm; Glas dunkel, Blech hell, Aluminium mittelgrau, Gummi schwarz, Holz warmgrau."),
        "overlays": T("Every thermal region has a cell: glass and sheet with their room faces, caps with the break, inner profiles (back cell and front view), brackets, gaskets (strokes), stillage, rubber strips and pads.", "Jede thermische Region hat eine Zelle: Glas und Blech mit ihren Raumseiten, Deckschalen mit der Trennung, Innenprofile (Rückzelle und Vorderansicht), Konsolen, Dichtungen (Striche), Gestell, Gummistreifen und Unterlagen."),
    },
    100: {
        "silhouette": T("The outer face 13.5 x 35 mm on paper with caps, sheet and glass; front: outer zone 42 mm and inner profile 108 mm of the mullion side with the bracket as a plain hook, post and rubber strip as one 70 mm bar; plan: leaning element with one head band over the stillage.", "Die Außenfläche 13,5 x 35 mm auf dem Papier mit Deckschalen, Blech und Glas; Vorderansicht: Außenzone 42 mm und Innenprofil 108 mm der Pfostenseite mit der Konsole als einfachem Haken, Pfosten und Gummistreifen als ein 70-mm-Stab; Draufsicht: geneigtes Element mit einem Kopfband über dem Gestell."),
        "retained": T("Both gasket cords, the glazing gaskets, the cap joints, one reflex on the glass, the pad grain.", "Beide Dichtungsschnüre, die Glasdichtungen, die Deckschalenstöße, ein Reflex auf dem Glas, die Maserung der Unterlagen."),
        "merged": T("Cap and thermal break are one outer zone; post and rubber strip are one bar; the head is one band in the plan.", "Deckschale und thermische Trennung sind eine Außenzone; Pfosten und Gummistreifen sind ein Stab; der Kopf ist in der Draufsicht ein Band."),
        "omitted": T("Interlock leg, jacking bolts and bracket notch, sealant, holes, scratches, dent, streaks, tape and foil.", "Kopplungssteg, Justierschrauben und Konsolenausklinkung, Dichtstoff, Löcher, Kratzer, Delle, Ablaufspuren, Klebeband und Folie."),
        "thinElements": T("Gasket cords as strokes of 0.13 mm (13 mm); the 16 mm brackets stay filled at true size.", "Dichtungsschnüre als Striche mit 0,13 mm (13 mm); die 16-mm-Konsolen bleiben gefüllt in wahrer Größe."),
        "hatching": T("No hatch.", "Keine Schraffur."),
        "styles": T("Outline 0.25 mm, details 0.13 mm, texture and glazing 0.1 mm.", "Kontur 0,25 mm, Details 0,13 mm, Textur und Verglasung 0,1 mm."),
        "overlays": T("Regions as at 1:50; post cells also carry the rubber strips.", "Regionen wie bei 1:50; die Pfostenzellen tragen auch die Gummistreifen."),
    },
    200: {
        "silhouette": T("The outer face 6.75 x 17.5 mm on paper as one frame ring with the sheet and glass cells; each side frame of the stillage seen from outside as one 80 mm post; front: the 150 mm frame edge with the bracket block against the side frame with its triangular opening; plan: frame, glass and sheet on the leaning face, brackets, side frames, beams, rail.", "Die Außenfläche 6,75 x 17,5 mm auf dem Papier als ein Rahmenring mit den Zellen von Blech und Glas; jeder Seitenrahmen des Gestells von außen als ein 80-mm-Pfosten; Vorderansicht: die 150-mm-Rahmenkante mit dem Konsolenblock vor dem Seitenrahmen mit seiner dreieckigen Öffnung; Draufsicht: Rahmen, Glas und Blech auf der geneigten Fläche, Konsolen, Seitenrahmen, Träger, Holm."),
        "retained": T("Frame, middle transom, glass, sheet, brackets as blocks, the head gasket as a stroke.", "Rahmen, Mittelriegel, Glas, Blech, Konsolen als Blöcke, die Kopfdichtung als Strich."),
        "merged": T("Caps, break and inner profiles are one frame cell; runner, post, strip and brace are one side frame.", "Deckschalen, Trennung und Innenprofile sind eine Rahmenzelle; Kufe, Pfosten, Streifen und Strebe sind ein Seitenrahmen."),
        "omitted": T("The loose glazing gasket, gasket lines, cap joints, reflexes, pad grain and every trace below 30 mm.", "Die lose Glasdichtung, Dichtungslinien, Deckschalenstöße, Reflexe, Maserung und jede Spur unter 30 mm."),
        "thinElements": T("The 40 mm frame members are 0.2 mm on paper and stay true; the head gasket is a 0.1 mm stroke.", "Die 40-mm-Rahmenstäbe messen 0,2 mm auf dem Papier und bleiben wahr; die Kopfdichtung ist ein Strich mit 0,1 mm."),
        "hatching": T("No hatch.", "Keine Schraffur."),
        "styles": T("Outline 0.18 mm, details and glazing 0.1 mm.", "Kontur 0,18 mm, Details und Verglasung 0,1 mm."),
        "overlays": T("Overlays colour the frame cell with the area-weighted value of caps, break and inner profiles (labelled merged).", "Überlagerungen färben die Rahmenzelle mit dem flächengewichteten Wert von Deckschalen, Trennung und Innenprofilen (als zusammengefasst gekennzeichnet)."),
    },
    500: {
        "silhouette": T("The element 2.7 x 7 mm on paper: the true outline 1.35 x 3.50 m with frame members widened from 40 to 75 mm (0.15 mm) and the middle transom to 80 mm, the dark glass cell above the light sheet cell; two 80 mm side-frame posts, the cross beam and the pads; front: the 150 mm edge with the bracket block against the solid side frame; plan: the leaning element over side frames, beams and rail.", "Das Element 2,7 x 7 mm auf dem Papier: der wahre Umriss 1,35 x 3,50 m mit von 40 auf 75 mm (0,15 mm) verbreiterten Rahmenstäben und dem Mittelriegel mit 80 mm, die dunkle Glaszelle über der hellen Blechzelle; zwei 80-mm-Seitenrahmenpfosten, der Querträger und die Unterlagen; Vorderansicht: die 150-mm-Kante mit dem Konsolenblock vor dem vollen Seitenrahmen; Draufsicht: das geneigte Element über Seitenrahmen, Trägern und Holm."),
        "retained": T("Outline, the division into glass and spandrel, the bracket blocks, the stillage with rail and pads at 80 mm (at least 0.2 mm with the pen at 1:1000).", "Umriss, die Teilung in Glas und Brüstung, die Konsolenblöcke, das Gestell mit Holm und Unterlagen mit 80 mm (mit der Feder bei 1:1000 mindestens 0,2 mm)."),
        "merged": T("The whole frame is one cell; each side frame is a filled plate; the gasket region is carried by the frame cell.", "Der ganze Rahmen ist eine Zelle; jeder Seitenrahmen ist eine gefüllte Platte; die Dichtungsregion trägt die Rahmenzelle."),
        "omitted": T("Every stroke, every trace of use, the gasket cords and the opening of the side frames.", "Jeder Strich, jede Gebrauchsspur, die Dichtungsschnüre und die Öffnung der Seitenrahmen."),
        "thinElements": T("Widened for print: frame members 40 to 75 mm, middle transom 60 to 80 mm, top rail 60 to 80 mm, bracket blocks 16 to 75 mm.", "Für den Druck verbreitert: Rahmenstäbe 40 auf 75 mm, Mittelriegel 60 auf 80 mm, Kopfholm 60 auf 80 mm, Konsolenblöcke 16 auf 75 mm."),
        "hatching": T("No hatch.", "Keine Schraffur."),
        "styles": T("Outline 0.13 mm; the glass is a dark body cell.", "Kontur 0,13 mm; das Glas ist eine dunkle Körperzelle."),
        "overlays": T("Overlays colour three cells: frame (with break, inner profiles and gaskets), glass and sheet with their room faces.", "Überlagerungen färben drei Zellen: Rahmen (mit Trennung, Innenprofilen und Dichtungen), Glas und Blech mit ihren Raumseiten."),
    },
}

RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}


def representation(sc):
    """🖨️ The authored representation of one scale."""
    lo, hi = RANGES[sc]
    geo = geometry(sc)
    if sc == 500:
        for s in geo["elevation"]:
            if s["id"] == "frame":
                s["regions"] = FRAME_REGIONS + ["gasket-remnants"]
    return {"status": "authored", "denominator": sc, "validRange": {"minDenominator": lo, "maxDenominator": hi}, "pens": PENS[sc], "hatches": [], "geometry": geo, "decisions": REP_DECISIONS[sc]}


NEW_TAGS = {"unitised": T("unitised", "Elementbauweise"), "insulating-glass": T("insulating glass", "Isolierglas"), "thermal-break": T("thermal break", "thermische Trennung")}


def tag(id_):
    """🏷️ A tag with its title from the shared tag list, or a new handwritten one."""
    return {"id": id_, "title": TAGS[id_] if id_ in TAGS else NEW_TAGS[id_]}


ASSET = {
    "id": "reclaimed-facade-element",
    "category": "components",
    "title": T("Reclaimed Aluminium Facade Element", "Gebrauchtes Aluminium-Fassadenelement"),
    "summary": T(f"A dismantled unitised curtain-wall element of 1.35 x 3.50 m and 150 mm frame depth, {MASS:.0f} kg: thermally broken aluminium half mullions and transoms 40 mm wide, an insulating glass vision pane 6-16-6 above a 60 mm middle transom and a spandrel panel of coated aluminium sheet, mineral wool and steel tray below it, standing upright on timber pads in a steel transport stillage and leaning 4 degrees against its rubber-lined posts. Its use shows in the old hook brackets at the mullion heads, loose gasket remnants, sealant residue, blind fixing holes, the scratched and dented spandrel sheet and the lifting holes by which a spreader lifts it to be hung on new floor slabs under wind.", f"Ein ausgebautes Elementfassaden-Element von 1,35 x 3,50 m und 150 mm Rahmentiefe, {MASS:.0f} kg: thermisch getrennte Aluminium-Halbpfosten und -Riegel mit 40 mm Breite, eine Isolierglas-Sichtscheibe 6-16-6 über einem 60-mm-Mittelriegel und darunter ein Brüstungsfeld aus beschichtetem Aluminiumblech, Mineralwolle und Stahlwanne, aufrecht auf Kantholzunterlagen in einem Stahl-Transportgestell stehend und um 4 Grad an dessen gummibelegte Pfosten gelehnt. Sein Gebrauch zeigt sich an den alten Einhängekonsolen an den Pfostenköpfen, losen Dichtungsresten, Dichtstoffresten, Befestigungslöchern eines Sonnenschutzes, dem zerkratzten und verbeulten Brüstungsblech und den Hebebohrungen, an denen eine Traverse es anhebt, um es unter Wind an neue Geschossdecken zu hängen."),
    "tags": [tag(t) for t in ("component", "reclaimed", "facade", "curtain-wall", "unitised", "aluminium", "glazing", "insulating-glass", "spandrel", "mullion", "thermal-break", "mineral-wool", "epdm", "stillage", "dismantled")],
    "provenance": with_source_statement({"author": "Semio staffage component authors", "method": "handcrafted", "created": "2026-12-23", "references": REFERENCES, "notes": T("Unitised curtain-wall element on a 1.35 m module and a 3.50 m storey: frame depth 150 mm in three zones (cap 14 mm, glazing rebate with polyamide break 28 mm, hollow profile 108 mm), face widths 40 and 60 mm, parapet transom at 1.06 m, hook brackets 0.12 m below the head; all dimensions are authored estimates of a typical element of about 1995 to 2010 guided by standards and manufacturer-typical data, nothing is measured and no product is reproduced.", "Elementfassaden-Element im 1,35-m-Raster und 3,50-m-Geschoss: Rahmentiefe 150 mm in drei Zonen (Deckschale 14 mm, Glasfalz mit Polyamidtrennung 28 mm, Hohlprofil 108 mm), Ansichtsbreiten 40 und 60 mm, Brüstungsriegel bei 1,06 m, Einhängekonsolen 0,12 m unter dem Kopf; alle Maße sind Schätzwerte eines typischen Elements von etwa 1995 bis 2010 nach Normen und herstellertypischen Angaben, nichts ist gemessen und kein Produkt ist nachgebildet.")}),
    "dimensions": {"heightM": r(HEIGHT, 3), "widthM": r(RUN_X[1] + RUN_W / 2 - (RUN_X[0] - RUN_W / 2), 3), "depthM": r(ZB1 - ZB0, 3), "massKg": r(MASS, 2)},
    "materials": MATERIALS,
    "rig": {"kind": "structural", "root": "stillage", "bones": BONES},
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
    print(f"[DEBUG] wrote {OUT}: mass {MASS:.2f} kg, com ({X_COM:.4f}, {Y_COM:.4f}, {ZC:.4f}), hang {HANG:.3f} deg, height {HEIGHT:.4f} m")
    print("[DEBUG] parts " + ", ".join(f"{n} {m:.2f}" for n, m, *_ in PARTS))
    print("[DEBUG] areas " + ", ".join(f"{k} {a:.4f}" for k, a in AREA.items()))
