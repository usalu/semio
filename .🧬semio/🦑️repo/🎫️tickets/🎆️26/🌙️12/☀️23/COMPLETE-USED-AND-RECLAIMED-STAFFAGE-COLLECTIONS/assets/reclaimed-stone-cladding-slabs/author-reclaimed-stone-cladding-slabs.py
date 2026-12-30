#!/usr/bin/env python3
"""🪨️ Authors the staffage asset `reclaimed-stone-cladding-slabs`: ten travertine facade slabs 60 x 90 x 3 cm on edge in a timber A-rack, one of them lifted out and reinstalled on four anchors.

Every number of the document is chosen here by hand and written once to `🔣️.json` next to this file; run `python3 author-reclaimed-stone-cladding-slabs.py`.

@see ../../brief.md — the asset contract of this ticket
@see ../../reports/reclaimed-stone-cladding-slabs.md — reference table and measurements
"""
import json
import math
import os

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "🔣️.json")

LS, HS, TS = 0.9, 0.6, 0.03
GAP = 0.012
PITCH = TS + GAP
LEAN = 8.0
SIN, COS, TAN = math.sin(math.radians(LEAN)), math.cos(math.radians(LEAN)), math.tan(math.radians(LEAN))
ZP = (0.78 - 0.10 + 0.06 * SIN) / COS * SIN + 0.06 * COS
N_A, N_B = 4, 5
TRESTLES = (0.10, 0.80)
SLEEPER_H, SLEEPER_HALF, SLEEPER_W = 0.08, 0.48, 0.10
YP = 0.10
POST_T, POST_W, POST_TOP = 0.06, 0.08, 0.78
SEAT = 0.27
RIDGE_H, RIDGE_HALF, RIDGE_X0, RIDGE_X1 = 0.06, 0.07, 0.05, 0.85
RAIL_Z0, RAIL_Z1, RAIL_X0, RAIL_X1 = 0.36, 0.42, 0.15, 0.75
LATH_W, LATH_H, LATH_U = 0.024, 0.6, (0.2, 0.7)
SLOT_U, SLOT_HALF, SLOT_DEPTH, SLOT_W = (0.18, 0.72), 0.04, 0.03, 0.008
CHIP_U, CHIP_V = 0.03, 0.022
HOLE_R = 0.007
HOLES = ((0.33, 0.07), (0.57, 0.07), (0.33, -0.07), (0.57, -0.07))
RHO_STONE, RHO_WOOD = 2400.0, 450.0
WA = -(N_A * PITCH - GAP) / 2
WB = (N_B * PITCH - GAP) / 2
W_SLAB = -(N_A * PITCH + TS / 2)
TRAVEL, HOIST_LIFT, HOIST_WALL = 1.5, 0.85, 0.6
QP, CPE_SUCTION, CPE_PRESSURE = 650.0, -1.4, 1.0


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


def rect_pts(x0, y0, x1, y1):
    """⬛️ Counter-clockwise corners of an axis-aligned rectangle."""
    return [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]


def side_a(v, w):
    """↖️ World (z, y) of a point of the lean frame of side A (seat plane v = 0, post face w = 0, outwards is -w)."""
    return (-ZP + v * SIN + w * COS, YP + v * COS - w * SIN)


def mirror(points):
    """🪞️ The (z, y) outline mirrored to side B, kept counter-clockwise."""
    return [(-z, y) for (z, y) in reversed(points)]


OA = side_a(0, WA)
OB = (-side_a(0, -WB)[0], side_a(0, -WB)[1])
PIVOT = side_a(0, W_SLAB)
SLAB_O = side_a(HS / 2, W_SLAB)

V_FOOT = (SLEEPER_H - YP) / COS
V_TOP = (POST_TOP - YP) / COS
V_FOOT_IN = (SLEEPER_H - YP + POST_T * SIN) / COS
V_TOP_IN = (POST_TOP - YP + POST_T * SIN) / COS
POST_A = [side_a(V_FOOT, 0), side_a(V_FOOT_IN, POST_T), side_a(V_TOP_IN, POST_T), side_a(V_TOP, 0)]
POST_B = mirror(POST_A)
SEAT_END = side_a(0, -SEAT)
WEDGE_A = [(SEAT_END[0], SLEEPER_H), POST_A[0], side_a(0, 0), SEAT_END]
WEDGE_B = mirror(WEDGE_A)
VOID_TOP = 0.74
VOID_Z0 = -POST_A[1][0]
VOID_Z1 = -(POST_A[1][0] + (VOID_TOP - SLEEPER_H) * TAN)
VOID = [(-VOID_Z0, SLEEPER_H), (VOID_Z0, SLEEPER_H), (VOID_Z1, VOID_TOP), (-VOID_Z1, VOID_TOP)]
ZE, YE = -SEAT_END[0], SEAT_END[1]
ZT = -POST_A[3][0]
RING_STEP = [(-SLEEPER_HALF, 0), (SLEEPER_HALF, 0), (SLEEPER_HALF, SLEEPER_H), (ZE, SLEEPER_H), (ZE, YE), (ZP, YP), (ZT, POST_TOP), (-ZT, POST_TOP), (-ZP, YP), (-ZE, YE), (-ZE, SLEEPER_H), (-SLEEPER_HALF, SLEEPER_H)]
RING_SLOPE = [(-SLEEPER_HALF, 0), (SLEEPER_HALF, 0), (SLEEPER_HALF, SLEEPER_H), (ZE, YE), (ZP, YP), (ZT, POST_TOP), (-ZT, POST_TOP), (-ZP, YP), (-ZE, YE), (-SLEEPER_HALF, SLEEPER_H)]
HEIGHT = POST_TOP + RIDGE_H
RIDGE_500 = 0.075


def slab_outline(v0, chip, slots):
    """🪨️ The outline of one slab in its (u, v) plane from the bottom edge `v0`: plain, with the chipped top corner, with the four anchor slots of the middle layer."""
    v1 = v0 + HS
    out = [(0.0, v0)]
    if slots:
        for uc in SLOT_U:
            out += [(uc - SLOT_HALF, v0), (uc - SLOT_HALF, v0 + SLOT_DEPTH), (uc + SLOT_HALF, v0 + SLOT_DEPTH), (uc + SLOT_HALF, v0)]
    out.append((LS, v0))
    out += [(LS, v1 - CHIP_V), (LS - CHIP_U, v1)] if chip else [(LS, v1)]
    if slots:
        for uc in reversed(SLOT_U):
            out += [(uc + SLOT_HALF, v1), (uc + SLOT_HALF, v1 - SLOT_DEPTH), (uc - SLOT_HALF, v1 - SLOT_DEPTH), (uc - SLOT_HALF, v1)]
    out.append((0.0, v1))
    return out


def circle(cx, cy, rr, n=12):
    """⭕️ A regular polygon for a drill hole."""
    return [(cx + rr * math.cos(2 * math.pi * k / n), cy + rr * math.sin(2 * math.pi * k / n)) for k in range(n)]


HOLE_AREA = abs(area(circle(0, 0, HOLE_R)))
A_PLAIN = LS * HS
A_CHIP = CHIP_U * CHIP_V / 2
A_SLOTS = 4 * 2 * SLOT_HALF * SLOT_DEPTH
V_STOCK = A_PLAIN * TS - A_SLOTS * SLOT_W
V_SLAB = (A_PLAIN - A_CHIP - 4 * HOLE_AREA) * TS - A_SLOTS * SLOT_W
M_STOCK = RHO_STONE * V_STOCK
M_SLAB = RHO_STONE * V_SLAB
M_LATH = RHO_WOOD * LATH_W * LATH_H * GAP
V_RACK = 2 * SLEEPER_W * SLEEPER_H * 2 * SLEEPER_HALF + 4 * abs(area(WEDGE_A)) * SLEEPER_W + 4 * abs(area(POST_A)) * POST_W + (RIDGE_X1 - RIDGE_X0) * RIDGE_H * 2 * RIDGE_HALF + 2 * (RAIL_X1 - RAIL_X0) * SLEEPER_H * (RAIL_Z1 - RAIL_Z0)
M_RACK = RHO_WOOD * V_RACK
M_STOCK_ALL = (N_A + N_B) * M_STOCK + 16 * M_LATH
SLAB_COM_U = LS / 2 - A_CHIP * (LS - CHIP_U / 3 - LS / 2) / (A_PLAIN - A_CHIP)
SLAB_COM_V = -A_CHIP * (HS / 2 - CHIP_V / 3) / (A_PLAIN - A_CHIP)
SEC_A = HS * TS
SEC_I = HS * TS ** 3 / 12
WIND_SUCTION = QP * CPE_SUCTION * LS * HS
WIND_PRESSURE = QP * CPE_PRESSURE * LS * HS

AREA_FACE = A_PLAIN - A_CHIP - 4 * HOLE_AREA + (2 * (LS + HS)) * 0.011
AREA_BACK = A_PLAIN - A_CHIP - 4 * HOLE_AREA + (2 * (LS + HS)) * 0.019 + 4 * (2 * SLOT_DEPTH + 2 * SLOT_HALF) * SLOT_W + 4 * 2 * math.pi * HOLE_R * TS
TA, TB = N_A * PITCH - GAP, N_B * PITCH - GAP
AREA_STOCK = sum(2 * LS * HS + 2 * LS * t + 2 * HS * t for t in (TA, TB))
AREA_RACK = 2.22
DELTA_STONE = math.sqrt(2.0 * 86400 / (math.pi * RHO_STONE * 1000))

MATERIALS = [
    {"id": "travertine-weathered", "title": T("Travertine, honed face weathered and soiled by forty years on a facade", "Travertin, geschliffene Sichtfläche nach vierzig Jahren an der Fassade verwittert und verschmutzt"), "emissivity": 0.93, "solarAbsorptivity": 0.6, "densityKgM3": RHO_STONE, "conductivityWmK": 2.0, "specificHeatJKgK": 1000, "elasticModulusPa": 50e9, "strengthPa": 10e6, "source": "authored-estimate", "reference": "siegesmund-stone-in-architecture"},
    {"id": "travertine-sawn", "title": T("Travertine, sawn back and edges, light and clean", "Travertin, gesägte Rückseite und Kanten, hell und sauber"), "emissivity": 0.92, "solarAbsorptivity": 0.42, "densityKgM3": RHO_STONE, "conductivityWmK": 2.0, "specificHeatJKgK": 1000, "elasticModulusPa": 50e9, "strengthPa": 10e6, "source": "authored-estimate", "reference": "siegesmund-stone-in-architecture"},
    {"id": "rack-softwood", "title": T("Weathered softwood C24 of the rack and the spacer laths", "Verwittertes Nadelholz C24 des Bocks und der Abstandsleisten"), "emissivity": 0.9, "solarAbsorptivity": 0.7, "densityKgM3": RHO_WOOD, "conductivityWmK": 0.13, "specificHeatJKgK": 1600, "elasticModulusPa": 11e9, "strengthPa": 24e6, "source": "literature", "reference": "en-338"},
]

REFERENCES = [
    {"id": "din-18516-3", "citation": "DIN 18516-3:2018-03 Cladding for external walls, ventilated at rear, Part 3: Natural stone, requirements, design (slabs at least 30 mm thick, fixing of each slab at four points by anchor dowels in the edges, two of them load-bearing and two restraining, dowel axis at least 2.5 slab thicknesses from the corner)."},
    {"id": "din-en-1469", "citation": "DIN EN 1469:2015-05 Natural stone products, slabs for cladding, requirements (dimensions, tolerances and declared properties of cladding slabs)."},
    {"id": "din-en-12372", "citation": "DIN EN 12372:2007-02 Natural stone test methods, determination of flexural strength under concentrated load (the test behind the flexural strength of a slab)."},
    {"id": "siegesmund-stone-in-architecture", "citation": "Siegesmund, S.; Snethlage, R. (eds.): Stone in Architecture. Properties, Durability. 5th ed., Berlin: Springer, 2014 (travertine: apparent density about 2.4 to 2.5 t/m3, flexural strength about 8 to 15 MPa, modulus of elasticity about 40 to 60 GPa; typical ranges, the values here are rounded estimates inside them)."},
    {"id": "en-iso-10456", "citation": "EN ISO 10456:2007 Building materials and products, hygrothermal properties, Table 3 (limestone, hard 2200 kg/m3: 1.7 W/mK; extra hard 2600 kg/m3: 2.3 W/mK; natural stone 1000 J/kgK; softwood 450 kg/m3, 0.13 W/mK, 1600 J/kgK)."},
    {"id": "en-iso-13786", "citation": "EN ISO 13786:2017 Thermal performance of building components, dynamic thermal characteristics: periodic penetration depth delta = sqrt(lambda T / (pi rho c))."},
    {"id": "ashrae-fundamentals", "citation": "ASHRAE Handbook Fundamentals (2021), Chapter 33 physical properties of materials: emissivity and solar absorptance of building surfaces (light stone about 0.4, weathered and soiled surfaces absorb more than new ones; typical rounded values, not table look-ups)."},
    {"id": "en-1991-1-4", "citation": "EN 1991-1-4:2005 Eurocode 1, Part 1-4 wind actions, Table 7.1 external pressure coefficients of vertical walls for loaded areas up to 1 m2 (cpe,1 zone A -1.4, zone D +1.0)."},
    {"id": "din-en-1991-1-4-na", "citation": "DIN EN 1991-1-4/NA:2010-12 German National Annex, Table NA.B.3: wind zone 2, inland, building height up to 10 m, peak velocity pressure qp = 0.65 kN/m2."},
    {"id": "en-338", "citation": "EN 338:2016 Structural timber, strength classes (C24: bending strength 24 MPa, mean modulus of elasticity 11 GPa, mean density 420 kg/m3)."},
    {"id": "din-iso-128-50", "citation": "DIN ISO 128-50:2002 Technical drawings, general principles of presentation, part 50: basic conventions for areas on sections and cuts (hatching)."},
    {"id": "din-1356-1", "citation": "DIN 1356-1:1995 Building drawings, part 1: types of drawings, contents and basic principles of presentation (scales, line groups)."},
]

BONES = [
    {"id": "rack", "parent": None, "title": T(f"Timber A-rack of the component exchange, softwood 100 x 80, 80 x 60 and 140 x 60 mm (yard equipment, stays on the ground; about {M_RACK:.0f} kg, not counted in the component mass)", f"Holz-A-Bock der Bauteilbörse, Nadelholz 100 x 80, 80 x 60 und 140 x 60 mm (Hofausrüstung, bleibt am Boden; etwa {M_RACK:.0f} kg, nicht in der Bauteilmasse gezählt)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": LS, "joint": {"type": "fixed"}},
    {"id": "stack-a", "parent": "rack", "title": T(f"Four stock slabs with their spacer laths on the near side, leaning {LEAN:.0f} degrees (stay in the rack, about {N_A * M_STOCK:.0f} kg, not counted)", f"Vier Lagerplatten mit ihren Abstandsleisten auf der vorderen Seite, {LEAN:.0f} Grad geneigt (bleiben im Bock, etwa {N_A * M_STOCK:.0f} kg, nicht gezählt)"), "x": 0, "y": r(OA[1]), "z": r(OA[0]), "angleDeg": 0, "twistDeg": -LEAN, "lengthM": LS, "joint": {"type": "fixed"}},
    {"id": "stack-b", "parent": "rack", "title": T(f"Five stock slabs with their spacer laths on the far side, leaning {LEAN:.0f} degrees (stay in the rack, about {N_B * M_STOCK:.0f} kg, not counted)", f"Fünf Lagerplatten mit ihren Abstandsleisten auf der hinteren Seite, {LEAN:.0f} Grad geneigt (bleiben im Bock, etwa {N_B * M_STOCK:.0f} kg, nicht gezählt)"), "x": 0, "y": r(OB[1]), "z": r(OB[0]), "angleDeg": 0, "twistDeg": LEAN, "lengthM": LS, "joint": {"type": "fixed"}},
    {"id": "travel", "parent": "rack", "title": T("Travel carrier (massless, moves the slab along the yard to the wall)", "Fahrträger (masselos, verfährt die Platte über den Hof zur Wand)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": 2.0}},
    {"id": "hoist", "parent": "travel", "title": T("Hoist carrier of the slab clamp (massless, lifts and lowers the slab)", "Hubträger der Plattenzange (masselos, hebt und senkt die Platte)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": 0, "joint": {"type": "prismatic", "axisDeg": 90, "minM": 0, "maxM": 1.2}},
    {"id": "pivot", "parent": "hoist", "title": T(f"Tilt axis along the bottom edge of the slab (rests leaning {LEAN:.0f} degrees in the rack, plumb on the clamp and on the wall)", f"Kippachse entlang der Unterkante der Platte (ruht {LEAN:.0f} Grad geneigt im Bock, lotrecht an der Zange und an der Wand)"), "x": 0, "y": r(PIVOT[1]), "z": r(PIVOT[0]), "angleDeg": 0, "twistDeg": -LEAN, "lengthM": 0, "joint": {"type": "revolute", "minDeg": 0, "maxDeg": 0, "twistMinDeg": 0, "twistMaxDeg": LEAN}},
    {"id": "slab", "parent": "pivot", "title": T("Travertine cladding slab 900 x 600 x 30 mm, the outermost of the near side", "Travertin-Fassadenplatte 900 x 600 x 30 mm, die äußerste der vorderen Seite"), "x": 0, "y": HS / 2, "angleDeg": 0, "lengthM": LS, "joint": {"type": "fixed"},
     "mass": {"kg": r(M_SLAB, 3), "comX": r(SLAB_COM_U, 4), "comY": r(SLAB_COM_V, 4), "distribution": "uniform", "source": "authored-estimate", "reference": "siegesmund-stone-in-architecture"},
     "section": {"areaM2": r(SEC_A, 6), "secondMomentM4": r(SEC_I, 9), "extremeFibreM": TS / 2, "material": "travertine-weathered", "title": T("Slab 600 x 30 mm, bending across its thickness", "Platte 600 x 30 mm, Biegung über die Dicke")}},
]

ANCHORS = [
    {"id": "seat-a", "bone": "slab", "x": TRESTLES[0], "y": -HS / 2, "z": 0, "kind": "contact", "title": T("Bottom edge on the seat wedge of the left trestle", "Unterkante auf dem Sitzkeil des linken Bocks"), "support": "contact", "normalDeg": 90, "tiltDeg": LEAN, "footprintLengthM": SLEEPER_W, "footprintWidthM": TS, "frictionCoefficient": 0.5},
    {"id": "seat-b", "bone": "slab", "x": TRESTLES[1], "y": -HS / 2, "z": 0, "kind": "contact", "title": T("Bottom edge on the seat wedge of the right trestle", "Unterkante auf dem Sitzkeil des rechten Bocks"), "support": "contact", "normalDeg": 90, "tiltDeg": LEAN, "footprintLengthM": SLEEPER_W, "footprintWidthM": TS, "frictionCoefficient": 0.5},
    {"id": "lean-a", "bone": "slab", "x": r(LATH_U[0] + LATH_W / 2), "y": 0, "z": TS / 2, "kind": "contact", "title": T("Back leaning on the left spacer lath", "Rückseite an der linken Abstandsleiste angelehnt"), "support": "contact", "normalDeg": 90, "tiltDeg": -(90 - LEAN), "footprintLengthM": LATH_W, "footprintWidthM": LATH_H, "frictionCoefficient": 0.4},
    {"id": "lean-b", "bone": "slab", "x": r(LATH_U[1] + LATH_W / 2), "y": 0, "z": TS / 2, "kind": "contact", "title": T("Back leaning on the right spacer lath", "Rückseite an der rechten Abstandsleiste angelehnt"), "support": "contact", "normalDeg": 90, "tiltDeg": -(90 - LEAN), "footprintLengthM": LATH_W, "footprintWidthM": LATH_H, "frictionCoefficient": 0.4},
    {"id": "clamp-grip", "bone": "slab", "x": LS / 2, "y": HS / 2, "z": 0, "kind": "support", "title": T("Grip of the scissor slab clamp at the middle of the top edge", "Griff der Scheren-Plattenzange in der Mitte der Oberkante"), "support": "pin"},
    {"id": "bearing-anchor-a", "bone": "slab", "x": SLOT_U[0], "y": -HS / 2, "z": 0, "kind": "support", "title": T("Left load-bearing anchor in the bottom edge slot", "Linker Traganker im Schlitz der Unterkante"), "support": "pin"},
    {"id": "bearing-anchor-b", "bone": "slab", "x": SLOT_U[1], "y": -HS / 2, "z": 0, "kind": "support", "title": T("Right load-bearing anchor in the bottom edge slot", "Rechter Traganker im Schlitz der Unterkante"), "support": "pin"},
    {"id": "restraint-anchor-a", "bone": "slab", "x": SLOT_U[0], "y": HS / 2, "z": 0, "kind": "support", "title": T("Left restraint anchor in the top edge slot (holds across the wall only)", "Linker Halteanker im Schlitz der Oberkante (hält nur quer zur Wand)"), "support": "roller", "normalDeg": 90, "tiltDeg": 90},
    {"id": "restraint-anchor-b", "bone": "slab", "x": SLOT_U[1], "y": HS / 2, "z": 0, "kind": "support", "title": T("Right restraint anchor in the top edge slot (holds across the wall only)", "Rechter Halteanker im Schlitz der Oberkante (hält nur quer zur Wand)"), "support": "roller", "normalDeg": 90, "tiltDeg": 90},
    {"id": "wind-resultant", "bone": "slab", "x": LS / 2, "y": 0, "z": -TS / 2, "kind": "load", "title": T("Wind resultant at the centre of the weathered face", "Windresultierende in der Mitte der Sichtfläche")},
]

REGION_IDS = ["weathered-face", "sawn-back", "stock-slabs", "rack-timber"]


def binding(**over):
    """🌡️ The thermal binding of a pose: every region, defaults of the yard, overrides by region id."""
    base = {
        "weathered-face": {"exposedFraction": 1, "sunlitFraction": 0.6},
        "sawn-back": {"exposedFraction": 0.9, "sunlitFraction": 0},
        "stock-slabs": {"exposedFraction": 0.9, "sunlitFraction": 0.3},
        "rack-timber": {"exposedFraction": 0.85, "sunlitFraction": 0.2},
    }
    for key, value in over.items():
        base[key.replace("_", "-")] = value
    return {"regions": base, "emitters": {}}


LIFTED_THERMAL = dict(weathered_face={"exposedFraction": 1, "sunlitFraction": 0.7}, sawn_back={"exposedFraction": 1, "sunlitFraction": 0.1}, stock_slabs={"exposedFraction": 1, "sunlitFraction": 0.45})
WALL_THERMAL = dict(weathered_face={"exposedFraction": 1, "sunlitFraction": 0.7}, sawn_back={"exposedFraction": 1, "sunlitFraction": 0}, stock_slabs={"exposedFraction": 1, "sunlitFraction": 0.45})
WALL_BONES = {"travel": {"dx": TRAVEL}, "hoist": {"dy": HOIST_WALL}, "pivot": {"twistDeg": LEAN}}
LIFTED_BONES = {"hoist": {"dy": HOIST_LIFT}, "pivot": {"twistDeg": LEAN}}
STORED_CONTACTS = ["seat-a", "seat-b", "lean-a", "lean-b"]
WALL_CONTACTS = ["bearing-anchor-a", "bearing-anchor-b", "restraint-anchor-a", "restraint-anchor-b"]
POSES = [
    {"id": "stored", "title": T("Stored on edge in the A-rack", "Hochkant im A-Bock gelagert"), "description": T(f"Ten slabs stand on their long edges on the inclined seat wedges of the timber A-rack and lean {LEAN:.0f} degrees against its posts, four and the offered one on the near side, five on the far side, each pair kept apart by two softwood laths; the offered slab is the outermost of the near side with its soiled face outwards.", f"Zehn Platten stehen auf ihren Längskanten auf den geneigten Sitzkeilen des Holz-A-Bocks und lehnen {LEAN:.0f} Grad an seinen Pfosten, vier und die angebotene auf der vorderen, fünf auf der hinteren Seite, je zwei durch zwei Nadelholzleisten getrennt; die angebotene Platte ist die äußerste der vorderen Seite, die verschmutzte Sichtfläche nach außen."), "bones": {}, "ground": "authored", "contacts": STORED_CONTACTS, "thermal": binding(), "loads": []},
    {"id": "lifted", "title": T("Lifted on the slab clamp", "An der Plattenzange angehoben"), "description": T(f"A scissor slab clamp grips the middle of the top edge, stands the slab plumb and hoists it {HOIST_LIFT} m out of the rack; rack, laths and the nine stock slabs stay where they are.", f"Eine Scheren-Plattenzange greift die Mitte der Oberkante, stellt die Platte lotrecht und hebt sie {HOIST_LIFT} m aus dem Bock; Bock, Leisten und die neun Lagerplatten bleiben, wo sie sind."), "bones": LIFTED_BONES, "ground": "authored", "contacts": ["clamp-grip"], "thermal": binding(**LIFTED_THERMAL), "loads": []},
    {"id": "reinstalled", "title": T("Reinstalled on four anchors", "Auf vier Ankern wieder eingebaut"), "description": T(f"The slab hangs plumb in front of a new wall {TRAVEL} m along the yard: two load-bearing anchors in the slots of its bottom edge carry its {M_SLAB:.1f} kg, two restraint anchors in the slots of its top edge hold it across the wall; the cavity behind it is ventilated.", f"Die Platte hängt {TRAVEL} m weiter lotrecht vor einer neuen Wand: zwei Traganker in den Schlitzen ihrer Unterkante tragen ihre {M_SLAB:.1f} kg, zwei Halteanker in den Schlitzen ihrer Oberkante halten sie quer zur Wand; der Luftraum dahinter ist hinterlüftet."), "bones": WALL_BONES, "ground": "authored", "contacts": WALL_CONTACTS, "thermal": binding(**WALL_THERMAL), "loads": []},
    {"id": "reinstalled-wind-suction", "title": T("Reinstalled under wind suction", "Wieder eingebaut unter Windsog"), "description": T(f"Wind suction {-QP * CPE_SUCTION / 1000:.2f} kN/m2 (qp {QP / 1000:.2f} kN/m2, cpe,1 -1.4 in the edge zone A) pulls the 0.54 m2 face outwards with {-WIND_SUCTION:.0f} N; the four anchors hold it across the wall.", f"Windsog {-QP * CPE_SUCTION / 1000:.2f} kN/m2 (qp {QP / 1000:.2f} kN/m2, cpe,1 -1,4 im Randbereich A) zieht die 0,54 m2 große Fläche mit {-WIND_SUCTION:.0f} N nach außen; die vier Anker halten sie quer zur Wand."), "bones": WALL_BONES, "ground": "authored", "contacts": WALL_CONTACTS, "thermal": binding(**WALL_THERMAL), "loads": [
        {"id": "wind-suction", "kind": "wind", "title": T(f"Wind suction on the face, {-WIND_SUCTION:.0f} N", f"Windsog auf die Fläche, {-WIND_SUCTION:.0f} N"), "anchor": "wind-resultant", "fxN": 0, "fyN": 0, "fzN": r(WIND_SUCTION, 1), "source": "literature", "reference": "en-1991-1-4"}]},
    {"id": "reinstalled-wind-pressure", "title": T("Reinstalled under wind pressure", "Wieder eingebaut unter Winddruck"), "description": T(f"Wind pressure {QP * CPE_PRESSURE / 1000:.2f} kN/m2 (cpe,1 +1.0, zone D) presses the face against its anchors with {WIND_PRESSURE:.0f} N.", f"Winddruck {QP * CPE_PRESSURE / 1000:.2f} kN/m2 (cpe,1 +1,0, Bereich D) drückt die Fläche mit {WIND_PRESSURE:.0f} N gegen ihre Anker."), "bones": WALL_BONES, "ground": "authored", "contacts": WALL_CONTACTS, "thermal": binding(**WALL_THERMAL), "loads": [
        {"id": "wind-pressure", "kind": "wind", "title": T(f"Wind pressure on the face, {WIND_PRESSURE:.0f} N", f"Winddruck auf die Fläche, {WIND_PRESSURE:.0f} N"), "anchor": "wind-resultant", "fxN": 0, "fyN": 0, "fzN": r(WIND_PRESSURE, 1), "source": "literature", "reference": "en-1991-1-4"}]},
]

CLIPS = [
    {"id": "lift", "title": T("Lift out of the rack", "Aus dem Bock heben"), "description": T(f"The clamp takes the slab at its top edge, stands it plumb on its bottom edge off the spacer laths and hoists it {HOIST_LIFT} m; rack, laths and stock slabs stay.", f"Die Zange fasst die Platte an der Oberkante, stellt sie auf ihrer Unterkante lotrecht von den Abstandsleisten weg und hebt sie {HOIST_LIFT} m; Bock, Leisten und Lagerplatten bleiben."), "durationS": 8, "fps": 25, "loop": False, "rootMotion": "none", "keys": [
        {"t": 0, "pose": "stored", "ease": "smooth"},
        {"t": 2.5, "pose": "stored", "ease": "smooth", "bones": {"pivot": {"twistDeg": LEAN}}},
        {"t": 8, "pose": "lifted", "ease": "smooth"}],
        "contacts": [{"anchor": "seat-a", "fromS": 0, "toS": 2.5}, {"anchor": "seat-b", "fromS": 0, "toS": 2.5}, {"anchor": "lean-a", "fromS": 0, "toS": 1}, {"anchor": "lean-b", "fromS": 0, "toS": 1}, {"anchor": "clamp-grip", "fromS": 1, "toS": 8}],
        "phases": [{"id": "upright", "fromS": 0, "toS": 2.5, "title": T("Stand plumb", "Lotrecht stellen")}, {"id": "hoist", "fromS": 2.5, "toS": 8, "title": T("Hoist", "Heben")}],
        "events": [{"t": 1, "kind": "contact-off", "title": T("Slab leaves the spacer laths", "Platte verlässt die Abstandsleisten"), "target": "lean-a"}, {"t": 2.5, "kind": "contact-off", "title": T("Slab leaves the seat wedges", "Platte verlässt die Sitzkeile"), "target": "seat-a"}], "tracks": []},
    {"id": "wind-gust", "title": T("Wind suction gust on the reinstalled slab", "Windsogböe an der wieder eingebauten Platte"), "description": T("The suction at the building edge rises to its design value and falls again; the four anchors take the outward pull.", "Der Sog an der Gebäudeecke steigt auf seinen Bemessungswert und fällt wieder; die vier Anker nehmen den Zug nach außen auf."), "durationS": 6, "fps": 25, "loop": False, "rootMotion": "none", "keys": [{"t": 0, "pose": "reinstalled-wind-suction", "ease": "smooth"}, {"t": 6, "pose": "reinstalled-wind-suction", "ease": "smooth"}],
        "contacts": [{"anchor": a, "fromS": 0, "toS": 6} for a in WALL_CONTACTS],
        "phases": [{"id": "gust", "fromS": 0, "toS": 6, "title": T("Gust", "Böe")}], "events": [{"t": 3, "kind": "load-on", "title": T("Peak suction", "Sogspitze")}],
        "tracks": [{"target": "load:wind-suction", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 3, "v": 1}, {"t": 6, "v": 0}]}]},
    {"id": "sun-passing", "title": T("Sun passes over the reinstalled slab", "Die Sonne zieht über die wieder eingebaute Platte"), "description": T("Over a looped day the sunlit share of the weathered face rises from shade to full sun and falls again while the back stays in the shade of the ventilated cavity.", "Über einen geschlossenen Tag steigt der besonnte Anteil der Sichtfläche vom Schatten zur vollen Sonne und fällt wieder, während die Rückseite im Schatten des Hinterlüftungsraums bleibt."), "durationS": 12, "fps": 25, "loop": True, "rootMotion": "none", "keys": [{"t": 0, "pose": "reinstalled", "ease": "smooth"}, {"t": 12, "pose": "reinstalled", "ease": "smooth"}],
        "contacts": [{"anchor": a, "fromS": 0, "toS": 12} for a in WALL_CONTACTS],
        "phases": [{"id": "day", "fromS": 0, "toS": 12, "title": T("Day", "Tag")}], "events": [{"t": 6, "kind": "thermal", "title": T("Face in full sun", "Fläche in voller Sonne")}],
        "tracks": [{"target": "region:weathered-face:sunlitFraction", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 6, "v": 1}, {"t": 12, "v": 0}]}]},
]

HC_HALF = TS / 2 * RHO_STONE * 1000
HC_STOCK = (N_A + N_B) * M_STOCK * 1000 / AREA_STOCK
REGIONS = [
    {"id": "weathered-face", "title": T("Weathered and soiled face of the offered slab with its edges to mid thickness", "Verwitterte und verschmutzte Sichtfläche der angebotenen Platte mit ihren Kanten bis zur halben Dicke"), "kind": "wall", "model": "passive", "material": "travertine-weathered", "areaM2": r(AREA_FACE, 3), "characteristicLengthM": HS, "geometry": "vertical-plate", "skyViewFactor": 0.5, "layers": [], "heatCapacityJM2K": r(HC_HALF, 0), "source": "authored-estimate", "reference": "en-iso-10456"},
    {"id": "sawn-back", "title": T("Sawn back of the offered slab with the anchor slots and the rest of its edges", "Gesägte Rückseite der angebotenen Platte mit den Ankerschlitzen und dem Rest ihrer Kanten"), "kind": "wall", "model": "passive", "material": "travertine-sawn", "areaM2": r(AREA_BACK, 3), "characteristicLengthM": HS, "geometry": "vertical-plate", "skyViewFactor": 0.2, "layers": [], "heatCapacityJM2K": r(HC_HALF, 0), "source": "authored-estimate", "reference": "en-iso-10456"},
    {"id": "stock-slabs", "title": T("Envelope of the two packs of stock slabs with their laths and still air gaps", "Hülle der beiden Pakete der Lagerplatten mit ihren Leisten und ruhenden Luftspalten"), "kind": "surface", "model": "passive", "material": "travertine-weathered", "areaM2": r(AREA_STOCK, 3), "characteristicLengthM": HS, "geometry": "vertical-plate", "skyViewFactor": 0.4, "layers": [], "heatCapacityJM2K": r(HC_STOCK, 0), "source": "authored-estimate", "reference": "en-iso-13786"},
    {"id": "rack-timber", "title": T("Weathered softwood of the A-rack", "Verwittertes Nadelholz des A-Bocks"), "kind": "surface", "model": "passive", "material": "rack-softwood", "areaM2": AREA_RACK, "characteristicLengthM": SLEEPER_H, "geometry": "vertical-plate", "skyViewFactor": 0.3, "layers": [], "heatCapacityJM2K": r(0.03 * RHO_WOOD * 1600, 0), "source": "authored-estimate", "reference": "en-iso-10456"},
]

THERMAL = {
    "environment": {"airTempC": 15, "meanRadiantTempC": 15, "skyTempC": 2, "groundTempC": 14, "relativeHumidity": 0.65, "windMS": 2, "windDirectionDeg": 90, "solarWM2": 600, "diffuseFraction": 0.25, "pressurePa": 101325},
    "passengers": [], "operating": [], "regions": REGIONS, "emitters": [], "minimumAirPassageM": GAP,
    "assumptions": [
        T("Reference case: a mild sunny day in the yard, air 15 degC, sky 2 degC, wind 2 m/s, sun 600 W/m2; all values are authored estimates. The slabs and the rack are passive: they draw no power and release no heat.", "Referenzfall: ein milder sonniger Tag auf dem Hof, Luft 15 °C, Himmel 2 °C, Wind 2 m/s, Sonne 600 W/m2; alle Werte sind Schätzwerte. Platten und Bock sind passiv: sie nehmen keine Leistung auf und geben keine Wärme ab."),
        T(f"The face that looked at the weather for about forty years is soiled and absorbs 0.60 of the sun, the sawn back and edges 0.42 (clean light travertine about 0.4); conductivity 2.0 W/mK lies between hard (1.7) and extra hard limestone (2.3) of EN ISO 10456 for 2400 kg/m3. Each face of the 30 mm slab stores heat in half its thickness ({HC_HALF / 1000:.0f} kJ/(m2 K)); the daily penetration depth of {DELTA_STONE * 1000:.0f} mm (EN ISO 13786) is far larger than the slab.", f"Die Fläche, die etwa vierzig Jahre dem Wetter zugewandt war, ist verschmutzt und absorbiert 0,60 der Sonne, die gesägte Rückseite und die Kanten 0,42 (sauberer heller Travertin etwa 0,4); die Wärmeleitfähigkeit 2,0 W/mK liegt zwischen hartem (1,7) und extra hartem Kalkstein (2,3) der EN ISO 10456 für 2400 kg/m3. Jede Fläche der 30-mm-Platte speichert Wärme in ihrer halben Dicke ({HC_HALF / 1000:.0f} kJ/(m2 K)); die tägliche Eindringtiefe von {DELTA_STONE * 1000:.0f} mm (EN ISO 13786) ist weit größer als die Platte."),
        T(f"The nine stock slabs exchange heat as two packs: the {GAP * 1000:.0f} mm gaps between them are shaded, nearly still air, so the region is the envelope of each pack ({AREA_STOCK:.2f} m2) with the heat capacity of all its stone spread over it ({HC_STOCK / 1000:.0f} kJ/(m2 K)); the faces inside the packs are not exchange surfaces.", f"Die neun Lagerplatten tauschen Wärme als zwei Pakete: die {GAP * 1000:.0f} mm breiten Spalte zwischen ihnen sind beschattete, nahezu ruhende Luft, daher ist die Region die Hülle jedes Pakets ({AREA_STOCK:.2f} m2) mit der darauf verteilten Wärmekapazität des ganzen Steins ({HC_STOCK / 1000:.0f} kJ/(m2 K)); die Flächen im Inneren der Pakete sind keine Austauschflächen."),
        T("In the reinstalled poses the back looks into the ventilated cavity of the cladding (DIN 18516-3): it is exposed to the cavity air and never sunlit; the stock in the rack then lacks its outermost slab and takes more sun.", "In den Einbauposen blickt die Rückseite in den Hinterlüftungsraum der Bekleidung (DIN 18516-3): sie ist der Luft des Luftraums ausgesetzt und nie besonnt; dem Lager im Bock fehlt dann seine äußerste Platte, es erhält mehr Sonne."),
    ],
}

STRUCTURE = {"gravityMS2": 9.81, "dynamics": "quasi-static", "supports": [], "clinical": False, "assumptions": [
    T(f"Each pose names its own supports as contacts: stored, the bottom edge on the two seat wedges (normal {LEAN:.0f} degrees off the vertical, friction 0.5) and the back on the two spacer laths (unilateral, friction 0.4); lifted, the grip of the slab clamp as a pin; reinstalled, two load-bearing anchors in the bottom edge as pins and two restraint anchors in the top edge that hold across the wall only.", f"Jede Pose nennt ihre eigenen Auflager als Kontakte: gelagert die Unterkante auf den beiden Sitzkeilen (Normale {LEAN:.0f} Grad aus der Lotrechten, Reibung 0,5) und die Rückseite an den beiden Abstandsleisten (einseitig, Reibung 0,4); angehoben der Griff der Plattenzange als Gelenk; eingebaut zwei Traganker in der Unterkante als Gelenke und zwei Halteanker in der Oberkante, die nur quer zur Wand halten."),
    T(f"The archive solves one rigid body per pose, so only the offered slab carries a segment mass and every pose shows its load path alone. The rack (about {M_RACK:.0f} kg of softwood at 450 kg/m3), the nine stock slabs ({M_STOCK:.2f} kg each) and the sixteen laths ({M_LATH * 1000:.0f} g each), together about {M_RACK + M_STOCK_ALL:.0f} kg, stay on the ground in every pose and are not counted in the component mass.", f"Das Archiv löst je Pose einen starren Körper, daher trägt nur die angebotene Platte eine Segmentmasse, und jede Pose zeigt allein ihren Lastpfad. Der Bock (etwa {M_RACK:.0f} kg Nadelholz mit 450 kg/m3), die neun Lagerplatten (je {M_STOCK:.2f} kg) und die sechzehn Leisten (je {M_LATH * 1000:.0f} g), zusammen etwa {M_RACK + M_STOCK_ALL:.0f} kg, bleiben in jeder Pose am Boden und zählen nicht zur Bauteilmasse."),
    T(f"Slab mass {M_SLAB:.2f} kg from volume x density: 900 x 600 x 30 mm less the chipped corner, the four anchor slots of 80 x 30 x 8 mm and the four 14 mm drill holes, at 2400 kg/m3 (travertine 2.4 to 2.5 t/m3); spread uniformly along the slab. Section 600 x 30 mm (A = {SEC_A * 1e4:.0f} cm2, I = {SEC_I * 1e8:.1f} cm4), modulus 50 GPa and flexural strength 10 MPa are rounded estimates inside the ranges of the literature, not test values of DIN EN 12372.", f"Plattenmasse {M_SLAB:.2f} kg aus Volumen x Dichte: 900 x 600 x 30 mm abzüglich der abgeplatzten Ecke, der vier Ankerschlitze 80 x 30 x 8 mm und der vier 14-mm-Bohrlöcher, mit 2400 kg/m3 (Travertin 2,4 bis 2,5 t/m3); gleichmäßig über die Platte verteilt. Querschnitt 600 x 30 mm (A = {SEC_A * 1e4:.0f} cm2, I = {SEC_I * 1e8:.1f} cm4), E-Modul 50 GPa und Biegefestigkeit 10 MPa sind gerundete Schätzwerte innerhalb der Literaturbereiche, keine Prüfwerte nach DIN EN 12372."),
    T(f"The anchor slots sit 180 mm from the corners (at least 2.5 slab thicknesses = 75 mm, DIN 18516-3). Wind on the reinstalled slab after EN 1991-1-4 with qp = 0.65 kN/m2 (DIN NA wind zone 2, inland, up to 10 m) and the coefficients for loaded areas up to 1 m2: suction cpe,1 -1.4 in the edge zone A ({-WIND_SUCTION:.0f} N), pressure cpe,1 +1.0 ({WIND_PRESSURE:.0f} N), each as one resultant at the centre of the face (authored estimate, not a code check).", f"Die Ankerschlitze sitzen 180 mm von den Ecken (mindestens 2,5 Plattendicken = 75 mm, DIN 18516-3). Wind auf die wieder eingebaute Platte nach EN 1991-1-4 mit qp = 0,65 kN/m2 (DIN NA Windzone 2, Binnenland, bis 10 m) und den Beiwerten für Lasteinzugsflächen bis 1 m2: Sog cpe,1 -1,4 im Randbereich A ({-WIND_SUCTION:.0f} N), Druck cpe,1 +1,0 ({WIND_PRESSURE:.0f} N), jeweils als eine Resultierende in der Mitte der Fläche (Schätzwert, kein Normnachweis)."),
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


def ellipse(cx, cy, rr):
    """⭕️ A circle geometry."""
    return {"kind": "ellipse", "cx": r(cx), "cy": r(cy), "rx": rr, "ry": rr}


ORIGIN_Z = {"stack-a": OA[0], "stack-b": OB[0], "slab": SLAB_O[0]}


def ext(bone, w0, w1):
    """🌀️ A lateral extruded solid hint between two bone-local w positions, stated as rest world z."""
    return {"kind": "extruded", "sweep": "w", "z0": r(ORIGIN_Z[bone] + min(w0, w1)), "z1": r(ORIGIN_Z[bone] + max(w0, w1))}


def stock_w(bone, k):
    """📏️ Bone-local w range of stock slab k of a pack, counted from the post."""
    return (-WA - k * PITCH - TS, -WA - k * PITCH) if bone == "stack-a" else (-WB + k * PITCH, -WB + k * PITCH + TS)


def gap_w(bone, g):
    """📏️ Bone-local w range of the lath gap g of a pack, counted from the post."""
    return (-WA - (g + 1) * PITCH, -WA - g * PITCH - TS) if bone == "stack-a" else (-WB + g * PITCH + TS, -WB + (g + 1) * PITCH)


SLAB_W = {50: (-TS / 2, TS / 2), 100: (-TS / 2, TS / 2 + GAP), 200: (-TS / 2, TS / 2 + GAP), 500: (TS / 2 + GAP - 0.075, TS / 2 + GAP)}
PACKS = (("stack-a", N_A, TA), ("stack-b", N_B, TB))
STONE = {"material": "travertine-weathered"}
WOOD = {"region": "rack-timber", "material": "rack-softwood"}
BOTH = ["weathered-face", "sawn-back"]
PLAIN = rect_pts(0, 0, LS, HS)
PENS = {
    50: {"body": 0.35, "detail": 0.18, "texture": 0.1, "glazing": None, "ground": 0.5},
    100: {"body": 0.25, "detail": 0.13, "texture": 0.1, "glazing": None, "ground": 0.35},
    200: {"body": 0.18, "detail": 0.1, "texture": None, "glazing": None, "ground": 0.25},
    500: {"body": 0.13, "detail": None, "texture": None, "glazing": None, "ground": 0.18},
}
HATCHES = {
    50: [{"id": "travertine-bedding", "title": T("Travertine, bedding and pores along the slab", "Travertin, Lager und Poren längs der Platte"), "pattern": "lines", "angleDeg": 0, "spacingMm": 0.9, "penMm": 0.1}],
    100: [{"id": "travertine-bedding", "title": T("Travertine, bedding along the slab", "Travertin, Lager längs der Platte"), "pattern": "lines", "angleDeg": 0, "spacingMm": 0.7, "penMm": 0.1}],
    200: [],
    500: [],
}


def slab_face(sc):
    """🪨️ The outline of the offered slab in its own frame at a scale: chipped corner down to 1:100."""
    return slab_outline(-HS / 2, sc <= 100, False)


def rack_2d(sc, view):
    """🪜️ The timber A-rack in one view at a scale: sleepers, seat wedges, posts, ridge and base rails at 1:50, merged trestles from 1:100."""
    out = []
    ridge_y0 = HEIGHT - RIDGE_500 if sc == 500 else POST_TOP
    if view == "elevation":
        for k, xt in zip("ab", TRESTLES):
            if sc == 50:
                out.append(shape(f"post-{k}", "rack", "body", 0.2, True, 0.5, rect(xt - POST_W / 2, SLEEPER_H, xt + POST_W / 2, POST_TOP), **WOOD))
                out.append(shape(f"seat-wedge-{k}", "rack", "body", 0.3, True, 0.55, rect(xt - SLEEPER_W / 2, SLEEPER_H, xt + SLEEPER_W / 2, YE), **WOOD))
                out.append(shape(f"sleeper-{k}", "rack", "body", 0.4, True, 0.5, rect(xt - SLEEPER_W / 2, 0, xt + SLEEPER_W / 2, SLEEPER_H), **WOOD))
                out.append(shape(f"sleeper-end-grain-{k}", "rack", "texture", 0.45, False, 0.3, poly([(xt - 0.03, 0.02), (xt, 0.058), (xt + 0.03, 0.02)], closed=False), region="rack-timber"))
            else:
                out.append(shape(f"trestle-{k}", "rack", "body", 0.2, True, 0.5, rect(xt - SLEEPER_W / 2, 0, xt + SLEEPER_W / 2, POST_TOP), **WOOD))
        out.append(shape("ridge", "rack", "body", 0.5, True, 0.52, rect(RIDGE_X0, ridge_y0, RIDGE_X1, HEIGHT), **WOOD))
        if sc <= 200:
            out.append(shape("base-rail", "rack", "body", 0.35, True, 0.48, rect(RAIL_X0, 0, RAIL_X1, SLEEPER_H), **WOOD))
    elif view == "front":
        if sc == 50:
            out.append(shape("sleeper", "rack", "body", 0.2, True, 0.5, rect(-SLEEPER_HALF, 0, SLEEPER_HALF, SLEEPER_H), **WOOD))
            out.append(shape("seat-wedge-near", "rack", "body", 0.3, True, 0.55, poly(WEDGE_A), **WOOD))
            out.append(shape("seat-wedge-far", "rack", "body", 0.3, True, 0.55, poly(WEDGE_B), **WOOD))
            out.append(shape("post-near", "rack", "body", 0.25, True, 0.5, poly(POST_A), **WOOD))
            out.append(shape("post-far", "rack", "body", 0.25, True, 0.5, poly(POST_B), **WOOD))
        elif sc == 100:
            out.append(shape("trestle", "rack", "body", 0.2, True, 0.5, path([RING_STEP, VOID]), **WOOD))
        elif sc == 200:
            out.append(shape("trestle", "rack", "body", 0.2, True, 0.5, path([RING_SLOPE, VOID]), **WOOD))
        else:
            out.append(shape("trestle", "rack", "body", 0.2, True, 0.5, poly(RING_SLOPE), **WOOD))
        out.append(shape("ridge-end", "rack", "body", 0.4, True, 0.52, rect(-RIDGE_HALF, ridge_y0, RIDGE_HALF, HEIGHT), **WOOD))
    else:
        for k, xt in zip("ab", TRESTLES):
            if sc == 50:
                out.append(shape(f"sleeper-{k}", "rack", "body", 0.2, True, 0.5, rect(xt - SLEEPER_W / 2, -SLEEPER_HALF, xt + SLEEPER_W / 2, SLEEPER_HALF), **WOOD))
                out.append(shape(f"seat-wedge-near-{k}", "rack", "body", 0.3, True, 0.55, rect(xt - SLEEPER_W / 2, -ZE, xt + SLEEPER_W / 2, POST_A[0][0]), **WOOD))
                out.append(shape(f"seat-wedge-far-{k}", "rack", "body", 0.3, True, 0.55, rect(xt - SLEEPER_W / 2, -POST_A[0][0], xt + SLEEPER_W / 2, ZE), **WOOD))
                out.append(shape(f"post-near-{k}", "rack", "body", 0.35, True, 0.5, rect(xt - POST_W / 2, POST_A[0][0], xt + POST_W / 2, POST_A[2][0]), **WOOD))
                out.append(shape(f"post-far-{k}", "rack", "body", 0.35, True, 0.5, rect(xt - POST_W / 2, -POST_A[2][0], xt + POST_W / 2, -POST_A[0][0]), **WOOD))
            else:
                out.append(shape(f"trestle-{k}", "rack", "body", 0.2, True, 0.5, rect(xt - SLEEPER_W / 2, -SLEEPER_HALF, xt + SLEEPER_W / 2, SLEEPER_HALF), **WOOD))
        out.append(shape("ridge", "rack", "body", 0.6, True, 0.52, rect(RIDGE_X0, -RIDGE_HALF, RIDGE_X1, RIDGE_HALF), **WOOD))
        if sc <= 200:
            out.append(shape("base-rail-near", "rack", "body", 0.25, True, 0.48, rect(RAIL_X0, -RAIL_Z1, RAIL_X1, -RAIL_Z0), **WOOD))
            out.append(shape("base-rail-far", "rack", "body", 0.25, True, 0.48, rect(RAIL_X0, RAIL_Z0, RAIL_X1, RAIL_Z1), **WOOD))
    return out


def joint_line(bone, w):
    """📏️ World (z, y) of the foot and the top of a joint between two slabs of a pack at bone-local w."""
    o = OA if bone == "stack-a" else OB
    sg = 1 if bone == "stack-a" else -1
    return (o[0] + w * COS, o[1] - sg * w * SIN), (o[0] + sg * HS * SIN + w * COS, o[1] + HS * COS - sg * w * SIN)


def packs_2d(sc, view):
    """📚️ The two packs of stock slabs in one view at a scale: every slab with its laths and slots at 1:50, every slab at 1:100, one block per pack from 1:200 and in every side elevation."""
    out = []
    for bone, n, t in PACKS:
        side = bone[-1]
        order = 1.0 if bone == "stack-b" else 2.0
        if view == "elevation" or sc >= 100:
            out.append(shape(f"stock-{side}", bone, "body", order, True, 0.72, poly(PLAIN), region="stock-slabs", solid=ext(bone, -t / 2, t / 2), hatch="travertine-bedding" if sc <= 100 and view == "elevation" else None, **STONE))
            if view == "elevation" and sc == 50 and bone == "stack-a":
                for j, u0 in enumerate(LATH_U):
                    out.append(shape(f"spacer-lath-{j + 1}", bone, "body", 2.4, True, 0.58, poly(rect_pts(u0, 0, u0 + LATH_W, LATH_H)), region="stock-slabs", material="rack-softwood", solid=ext(bone, *gap_w(bone, N_A - 1))))
            if sc == 100 and view != "elevation":
                for k in range(1, n):
                    wj = (-WA - k * PITCH + GAP / 2) if bone == "stack-a" else (-WB + k * PITCH - GAP / 2)
                    a, b = joint_line(bone, wj)
                    pts = [a, b] if view == "front" else [(0.0, b[0]), (LS, b[0])]
                    out.append(shape(f"slab-joint-{side}-{k}", "rack", "detail", order + 0.3, False, 0.25, poly(pts, closed=False), region="stock-slabs"))
            continue
        for k in range(n):
            out.append(shape(f"stock-{side}-{k + 1}", bone, "body", order, True, (0.7 + 0.08 * (k % 2)) if view == "plan" else 0.78, poly(PLAIN), region="stock-slabs", solid=ext(bone, *stock_w(bone, k)), **STONE))
        if sc == 50 and view == "front":
            gaps = n if bone == "stack-a" else n - 1
            for g in range(gaps):
                out.append(shape(f"spacer-lath-{side}-{g + 1}", bone, "body", order + 0.1, True, 0.58, poly(rect_pts(LATH_U[1], 0, LATH_U[1] + LATH_W, LATH_H)), region="stock-slabs", material="rack-softwood", solid=ext(bone, *gap_w(bone, g))))
        if sc == 50 and view == "plan":
            for k in range(n):
                if k == 0:
                    continue
                zt = joint_line(bone, (-WA - k * PITCH + GAP / 2) if bone == "stack-a" else (-WB + k * PITCH - GAP / 2))[1][0]
                out.append(shape(f"slab-joint-{side}-{k}", "rack", "detail", order + 0.3, False, 0.25, poly([(0.0, zt), (LS, zt)], closed=False), region="stock-slabs"))
            for k in range(n):
                w0, w1 = stock_w(bone, k)
                wc = (w0 + w1) / 2
                for j, uc in enumerate(SLOT_U):
                    out.append(shape(f"anchor-slot-{side}-{k + 1}-{j + 1}", bone, "detail", order + 0.2, True, 0.25, poly(rect_pts(uc - SLOT_HALF, HS - SLOT_DEPTH, uc + SLOT_HALF, HS)), region="stock-slabs", solid=ext(bone, wc - SLOT_W / 2, wc + SLOT_W / 2)))
    return out


def slab_2d(sc, view):
    """🪨️ The offered slab in one view at a scale: soiled face with the sign ghost, drill holes and streaks in the side elevation, its edge in front and plan."""
    w0, w1 = SLAB_W[sc]
    face = slab_face(sc)
    hint = ext("slab", w0, w1)
    if view != "elevation":
        out = [shape("slab-edge", "slab", "body", 3, True, 0.7, poly(face), regions=BOTH, solid=hint, **STONE)]
        if sc == 50 and view == "plan":
            for j, uc in enumerate(SLOT_U):
                out.append(shape(f"anchor-slot-{j + 1}", "slab", "detail", 3.2, True, 0.25, poly(rect_pts(uc - SLOT_HALF, HS / 2 - SLOT_DEPTH, uc + SLOT_HALF, HS / 2)), region="sawn-back", solid=ext("slab", -SLOT_W / 2, SLOT_W / 2)))
        return out
    out = [
        shape("slab-back", "slab", "body", 2.8, True, 0.82, poly(face), region="sawn-back", material="travertine-sawn", solid=hint),
        shape("slab-face", "slab", "body", 3, True, 0.66 if sc <= 100 else 0.68, poly(face), region="weathered-face", hatch="travertine-bedding" if sc <= 100 else None, solid=hint, **STONE),
    ]
    if sc <= 100:
        out.append(shape("sign-ghost", "slab", "texture", 3.1, True, 0.8, rect(0.30, -0.10, 0.60, 0.10), region="weathered-face"))
        for j, (hu, hv) in enumerate(HOLES):
            out.append(shape(f"drill-hole-{j + 1}", "slab", "detail", 3.3, False, 0.2, ellipse(hu, hv, HOLE_R), region="weathered-face"))
    if sc == 50:
        streaks = [[(0.105, 0.29), (0.11, 0.12), (0.102, -0.02)], [(0.245, 0.29), (0.25, 0.17)], [(0.66, 0.29), (0.668, 0.08), (0.66, -0.12), (0.664, -0.21)], [(0.80, 0.29), (0.795, 0.14)], [(0.455, -0.11), (0.45, -0.27)]]
        for j, pts in enumerate(streaks):
            out.append(shape(f"soiling-streak-{j + 1}", "slab", "texture", 3.2, False, 0.35, poly(pts, closed=False), region="weathered-face"))
        out.append(shape("chip-fracture", "slab", "texture", 3.2, False, 0.3, poly([(LS - CHIP_U - 0.012, HS / 2 - 0.004), (LS - 0.014, HS / 2 - CHIP_V + 0.004), (LS - 0.004, HS / 2 - CHIP_V - 0.012)], closed=False), region="weathered-face"))
    if sc == 100:
        for j, pts in enumerate([[(0.108, 0.285), (0.104, 0.0)], [(0.664, 0.285), (0.662, -0.2)]]):
            out.append(shape(f"soiling-streak-{j + 1}", "slab", "texture", 3.2, False, 0.35, poly(pts, closed=False), region="weathered-face"))
    return out


def geometry(sc):
    """🗺️ The three views of one scale."""
    return {view: rack_2d(sc, view) + packs_2d(sc, view) + slab_2d(sc, view) for view in ("elevation", "front", "plan")}


def solid(id_, bone, material, tone, kind, role="body", **fields):
    """🧊️ A volume solid of a bone in its rest frame."""
    s = {"id": id_, "kind": kind, "bone": bone, "material": material, "role": role, "tone": tone}
    s.update(fields)
    return s


def plate(id_, bone, material, tone, outer, w0, w1, holes=None, **extra):
    """🟫️ A plate: an outline in the (u, v) plane of its bone extruded across the thickness."""
    fields = {"profile": [[r(p[0]), r(p[1])] for p in outer], "plane": "xy", "from": r(min(w0, w1)), "to": r(max(w0, w1))}
    if holes:
        fields["holes"] = [[[r(p[0]), r(p[1])] for p in h] for h in holes]
    fields.update(extra)
    return solid(id_, bone, material, tone, "extrude", **fields)


def box(id_, bone, material, tone, size, at, **extra):
    """📦️ A centred box."""
    return solid(id_, bone, material, tone, "box", size=[r(s_) for s_ in size], transform={"translation": [r(a) for a in at]}, **extra)


def prism(id_, zy_points, x0, x1, tone=0.5, holes=None, repeat=None):
    """🔺️ A rack part: an outline in the (lateral, height) plane extruded along the rack."""
    fields = {"profile": [[r(y), r(z)] for (z, y) in zy_points], "plane": "yz", "from": r(x0), "to": r(x1)}
    if holes:
        fields["holes"] = [[[r(y), r(z)] for (z, y) in h] for h in holes]
    if repeat:
        fields["repeat"] = repeat
    return solid(id_, "rack", "rack-softwood", tone, "extrude", **fields)


PAIR = {"count": 2, "translation": [r(TRESTLES[1] - TRESTLES[0]), 0, 0]}


def rack_solids(sc):
    """🪜️ The rack of a scale: sleepers, wedges, posts, ridge and rails at 1:50; one trestle outline with its void from 1:100, solid at 1:500."""
    xt = TRESTLES[0]
    ridge_h = RIDGE_500 if sc == 500 else RIDGE_H
    ridge = box("ridge", "rack", "rack-softwood", 0.52, [RIDGE_X1 - RIDGE_X0, ridge_h, 2 * RIDGE_HALF], [(RIDGE_X0 + RIDGE_X1) / 2, HEIGHT - ridge_h / 2, 0])
    rails = box("base-rails", "rack", "rack-softwood", 0.48, [RAIL_X1 - RAIL_X0, SLEEPER_H, RAIL_Z1 - RAIL_Z0], [(RAIL_X0 + RAIL_X1) / 2, SLEEPER_H / 2, -(RAIL_Z0 + RAIL_Z1) / 2], repeat={"count": 2, "translation": [0, 0, r(RAIL_Z0 + RAIL_Z1)]})
    if sc == 50:
        return [
            box("sleepers", "rack", "rack-softwood", 0.5, [SLEEPER_W, SLEEPER_H, 2 * SLEEPER_HALF], [xt, SLEEPER_H / 2, 0], repeat=PAIR),
            prism("seat-wedges-near", WEDGE_A, xt - SLEEPER_W / 2, xt + SLEEPER_W / 2, 0.55, repeat=PAIR),
            prism("seat-wedges-far", WEDGE_B, xt - SLEEPER_W / 2, xt + SLEEPER_W / 2, 0.55, repeat=PAIR),
            prism("posts-near", POST_A, xt - POST_W / 2, xt + POST_W / 2, repeat=PAIR),
            prism("posts-far", POST_B, xt - POST_W / 2, xt + POST_W / 2, repeat=PAIR),
            ridge, rails]
    if sc == 100:
        return [prism("trestles", RING_STEP, xt - SLEEPER_W / 2, xt + SLEEPER_W / 2, holes=[VOID], repeat=PAIR), ridge, rails]
    if sc == 200:
        return [prism("trestles", RING_SLOPE, xt - SLEEPER_W / 2, xt + SLEEPER_W / 2, holes=[VOID], repeat=PAIR), ridge, rails]
    return [prism("trestles", RING_SLOPE, xt - SLEEPER_W / 2, xt + SLEEPER_W / 2, repeat=PAIR), ridge]


def pack_solids(sc):
    """📚️ The stock packs of a scale: three layers per slab with the slots and the laths at 1:50, plain plates at 1:100, one block per pack from 1:200."""
    out = []
    for bone, n, t in PACKS:
        side = bone[-1]
        sign = -1 if bone == "stack-a" else 1
        step = {"count": n, "translation": [0, 0, r(sign * PITCH)]}
        w0, w1 = stock_w(bone, 0)
        back, front = (w1, w0) if bone == "stack-a" else (w0, w1)
        if sc == 50:
            out.append(plate(f"stock-{side}-back", bone, "travertine-sawn", 0.8, PLAIN, back, back + sign * 0.011, repeat=step))
            out.append(plate(f"stock-{side}-core", bone, "travertine-sawn", 0.8, slab_outline(0, False, True), back + sign * 0.011, back + sign * 0.019, repeat=step))
            out.append(plate(f"stock-{side}-face", bone, "travertine-weathered", 0.72, PLAIN, back + sign * 0.019, front, repeat=step))
            gaps = n if bone == "stack-a" else n - 1
            g0, g1 = gap_w(bone, 0)
            for j, u0 in enumerate(LATH_U):
                out.append(box(f"laths-{side}-{j + 1}", bone, "rack-softwood", 0.58, [LATH_W, LATH_H, GAP], [u0 + LATH_W / 2, LATH_H / 2, (g0 + g1) / 2], repeat={"count": gaps, "translation": [0, 0, r(sign * PITCH)]}))
        else:
            out.append(box(f"stock-{side}", bone, "travertine-weathered", 0.72, [LS, HS, t], [LS / 2, HS / 2, 0]))
    return out


def slab_solids(sc):
    """🪨️ The offered slab of a scale: three layers with slots, drill holes and chip at 1:50, one chipped plate at 1:100, a plate closed over the lath gap at 1:200, widened to the smallest feature at 1:500."""
    if sc == 50:
        holes = [circle(hu, hv, HOLE_R) for hu, hv in HOLES]
        return [
            plate("slab-face", "slab", "travertine-weathered", 0.66, slab_outline(-HS / 2, True, False), -TS / 2, -0.004, holes=holes),
            plate("slab-core", "slab", "travertine-sawn", 0.8, slab_outline(-HS / 2, True, True), -0.004, 0.004, holes=holes),
            plate("slab-back", "slab", "travertine-sawn", 0.82, slab_outline(-HS / 2, True, False), 0.004, TS / 2, holes=holes)]
    return [plate("slab-plate", "slab", "travertine-weathered", 0.68, slab_face(sc), *SLAB_W[sc])]


def ref(id_, of, **label):
    """🔗️ A thermal or structural solid that reuses a body solid of the same scale."""
    s = {"id": id_, "of": of}
    s.update(label)
    return s


RACK_IDS = ("sleepers", "seat-wedges", "posts", "ridge", "base-rails", "trestles")


def thermal_solids(sc, body):
    """🌡️ The thermal list of a scale: the two faces of the offered slab, the envelopes of the stock packs and the rack timber."""
    ids = [s["id"] for s in body]
    out = []
    if sc == 50:
        out += [ref("th-slab-face", "slab-face", region="weathered-face", sectionFaces=["+w"]), ref("th-slab-core", "slab-core", region="sawn-back", sectionFaces=["-w"]), ref("th-slab-back", "slab-back", region="sawn-back")]
    elif sc == 100:
        out += [plate("th-slab-face", "slab", "travertine-weathered", 0.66, slab_face(sc), -TS / 2, 0, region="weathered-face", sectionFaces=["+w"]), plate("th-slab-back", "slab", "travertine-sawn", 0.82, slab_face(sc), 0, TS / 2, region="sawn-back", sectionFaces=["-w"])]
    elif sc == 200:
        mid = (SLAB_W[200][0] + SLAB_W[200][1]) / 2
        out += [plate("th-slab-face", "slab", "travertine-weathered", 0.66, slab_face(sc), SLAB_W[200][0], mid, region="weathered-face", sectionFaces=["+w"], sheet=True), plate("th-slab-back", "slab", "travertine-sawn", 0.82, slab_face(sc), mid, SLAB_W[200][1], region="sawn-back", sectionFaces=["-w"], sheet=True)]
    else:
        out += [ref("th-slab-face", "slab-plate", region="weathered-face", sectionFaces=["+w", "-u", "+u", "-v", "+v"]), ref("th-slab-back", "slab-plate", region="sawn-back", sectionFaces=["-w"])]
    for bone, n, t in PACKS:
        side = bone[-1]
        if sc == 50:
            out.append(box(f"th-stock-{side}", bone, "travertine-weathered", 0.72, [LS, HS, t], [LS / 2, HS / 2, 0], region="stock-slabs"))
        else:
            out.append(ref(f"th-stock-{side}", f"stock-{side}", region="stock-slabs"))
    out += [ref(f"th-{i}", i, region="rack-timber") for i in ids if i.startswith(RACK_IDS)]
    return out


JOINT_R = {50: 0.015, 100: 0.02, 200: 0.03, 500: 0.04}


def structure_solids(sc, body):
    """🏗️ The structural list of a scale: the offered slab at its true 30 mm section, its tilt joint along the bottom edge, the stock slabs and the rack members that carry them."""
    ids = [s["id"] for s in body]
    out = []
    if sc == 50:
        out += [ref(f"st-slab-{layer}", f"slab-{layer}", member="slab", part="member") for layer in ("face", "core", "back")]

    else:
        extra = {"sheet": True} if sc == 500 else {}
        out.append(plate("st-slab", "slab", "travertine-weathered", 0.68, slab_outline(-HS / 2, False, False), -TS / 2, TS / 2, member="slab", part="member", **extra))
    rj = JOINT_R[sc]
    out.append(solid("st-tilt-joint", "slab", "travertine-weathered", 0.4, "capsule", p0=[0.05 + rj, r(-HS / 2 + rj), 0], p1=[LS - 0.05 - rj, r(-HS / 2 + rj), 0], r0=rj, r1=rj, member="slab", part="joint"))
    for bone, n, t in PACKS:
        side = bone[-1]
        if sc == 50:
            w0, w1 = stock_w(bone, 0)
            out.append(plate(f"st-stock-{side}", bone, "travertine-weathered", 0.74, PLAIN, w0, w1, repeat={"count": n, "translation": [0, 0, r((-1 if bone == "stack-a" else 1) * PITCH)]}, member=bone, part="member"))
        else:
            out.append(ref(f"st-stock-{side}", f"stock-{side}", member=bone, part="member"))
    out += [ref(f"st-{i}", i, member="rack", part="member") for i in ids if i.startswith(RACK_IDS)]
    return out


VOLUME_DECISIONS = {
    50: [T("Body: every slab is three layers across its 30 mm (11 mm face, 8 mm core, 11 mm back) so that the four anchor slots of 80 x 30 x 8 mm are real notches of the core in the long edges; the offered slab also has its chipped top corner (30 x 22 mm) and the four 14 mm drill holes of a removed sign. Nine stock slabs as repeats at a pitch of 42 mm, sixteen spacer laths 24 x 12 x 600 mm standing on the seats.", "Körper: jede Platte besteht über ihre 30 mm aus drei Lagen (11 mm Sichtlage, 8 mm Kern, 11 mm Rücklage), damit die vier Ankerschlitze 80 x 30 x 8 mm echte Kerben des Kerns in den Längskanten sind; die angebotene Platte hat zudem ihre abgeplatzte obere Ecke (30 x 22 mm) und die vier 14-mm-Bohrlöcher eines entfernten Schilds. Neun Lagerplatten als Wiederholungen im Abstand von 42 mm, sechzehn Abstandsleisten 24 x 12 x 600 mm auf den Sitzen stehend."),
         T("Rack: two sleepers 100 x 80 mm, four seat wedges inclined 8 degrees, four posts 80 x 60 mm leaning 8 degrees, the ridge 140 x 60 mm and two base rails 60 x 80 mm, all on the rack bone. Thermal: the face layer is the weathered face, core and back layer the sawn back (their glued interface is a section face), the stock packs are two envelope boxes, the rack timber by reference. Structure: the three layers of the slab by reference (the slotted slab is the member), its tilt joint along the bottom edge, the stock slabs as plain plates, the rack members by reference; the slab mass is spread uniformly, so there is no mass marker.", "Bock: zwei Schwellen 100 x 80 mm, vier um 8 Grad geneigte Sitzkeile, vier um 8 Grad geneigte Pfosten 80 x 60 mm, der First 140 x 60 mm und zwei Fußriegel 60 x 80 mm, alle am Bock-Knochen. Thermik: die Sichtlage ist die verwitterte Fläche, Kern und Rücklage die gesägte Rückseite (ihre verklebte Grenzfläche ist eine Schnittfläche), die Lagerpakete sind zwei Hüllquader, das Bockholz per Verweis. Tragwerk: die drei Lagen der Platte per Verweis (die geschlitzte Platte ist der Stab), ihr Kippgelenk entlang der Unterkante, die Lagerplatten als glatte Scheiben, die Bockstäbe per Verweis; die Plattenmasse ist gleichmäßig verteilt, daher gibt es keine Massenmarke.")],
    100: [T("Body: each stock pack is one block with its laths and 12 mm gaps inside (a gap is 0.08 mm on paper at 1:150 and cannot print; the drawing marks every joint by a stroke), the offered slab is 42 mm thick, closed over the lath gap behind it, and keeps its chipped corner; the 8 mm slots and the 14 mm drill holes are under the 15 mm feature: the slots are left out, the holes are drawn as small circles only. Each trestle is one outline of sleeper, wedges and posts with the void between the posts, 100 mm deep.", "Körper: jedes Lagerpaket ist ein Block mit seinen Leisten und 12-mm-Spalten im Inneren (ein Spalt misst bei 1:150 0,08 mm auf dem Papier und ist nicht druckbar; die Zeichnung markiert jede Fuge durch einen Strich), die angebotene Platte ist 42 mm dick, über den Leistenspalt hinter ihr geschlossen, und behält ihre abgeplatzte Ecke; die 8-mm-Schlitze und die 14-mm-Bohrlöcher liegen unter dem Merkmal von 15 mm: die Schlitze entfallen, die Löcher werden nur als kleine Kreise gezeichnet. Jeder Bock ist ein Umriss aus Schwelle, Keilen und Pfosten mit der Öffnung zwischen den Pfosten, 100 mm tief."),
          T("Thermal: the offered slab is two half plates of 15 mm, one per face, the pack blocks and the rack by reference. Structure: the slab at its true 30 mm section with a 40 mm joint bar, the pack blocks and the rack by reference.", "Thermik: die angebotene Platte besteht aus zwei Halbscheiben von 15 mm, eine je Fläche, Paketblöcke und Bock per Verweis. Tragwerk: die Platte mit ihrem wahren 30-mm-Querschnitt mit einem 40-mm-Gelenkstab, Paketblöcke und Bock per Verweis.")],
    200: [T("Body: the pack blocks and the 42 mm slab as at 1:100, the slab without the chip (22 mm, under the 30 mm feature). The trestle outline loses the step of the wedges and keeps the void.", "Körper: die Paketblöcke und die 42-mm-Platte wie bei 1:100, die Platte ohne die Abplatzung (22 mm, unter dem Merkmal von 30 mm). Der Bockumriss verliert die Stufe der Keile und behält die Öffnung."),
          T("Thermal: two half plates of 21 mm as declared sheets for the faces of the slab, the pack blocks and the rack by reference. Structure: the slab at its true 30 mm section inside the widened body with a 60 mm joint bar, pack blocks and rack by reference.", "Thermik: zwei Halbscheiben von 21 mm als erklärte Bleche für die Flächen der Platte, Paketblöcke und Bock per Verweis. Tragwerk: die Platte mit ihrem wahren 30-mm-Querschnitt im verbreiterten Körper mit einem 60-mm-Gelenkstab, Paketblöcke und Bock per Verweis.")],
    500: [T("Body: the offered slab is widened from 30 mm to the smallest feature of 75 mm (0.15 mm on paper), outwards by 33 mm and inwards by the 12 mm lath gap; the ridge is widened from 60 to 75 mm downwards, the trestles are solid outlines without the void, the base rails (60 mm) are left out. The packs stay blocks.", "Körper: die angebotene Platte ist von 30 mm auf das kleinste Merkmal von 75 mm (0,15 mm auf dem Papier) verbreitert, um 33 mm nach außen und um den 12-mm-Leistenspalt nach innen; der First ist von 60 auf 75 mm nach unten verbreitert, die Böcke sind volle Umrisse ohne Öffnung, die Fußriegel (60 mm) entfallen. Die Pakete bleiben Blöcke."),
          T("Thermal: the widened slab plate carries both faces by reference, the pack blocks and the rack by reference. Structure: the slab at its true 30 mm section as a declared sheet inside the widened body with an 80 mm joint bar. Minimal: no further merge keeps the slab, the two packs and the rack apart.", "Thermik: die verbreiterte Plattenscheibe trägt beide Flächen per Verweis, Paketblöcke und Bock per Verweis. Tragwerk: die Platte mit ihrem wahren 30-mm-Querschnitt als erklärtes Blech im verbreiterten Körper mit einem 80-mm-Gelenkstab. Minimal: keine weitere Zusammenfassung hält Platte, beide Pakete und Bock auseinander.")],
}


def volume(sc):
    """🧊️ The authored volume of one scale."""
    body = rack_solids(sc) + pack_solids(sc) + slab_solids(sc)
    return {"status": "authored", "denominator": sc, "body": body, "thermal": thermal_solids(sc, body), "structure": structure_solids(sc, body), "decisions": VOLUME_DECISIONS[sc]}


REP_DECISIONS = {
    50: {
        "silhouette": T("Side elevation: the soiled face of the offered slab 900 x 600 mm (18 x 12 mm on paper) leaning 8 degrees on the near side of the rack, over the two sleepers with their seat wedges, the base rail and the ridge above. Front elevation: the A of the two posts on the sleeper with five slab edges leaning on each side, the laths in the gaps. Plan: the top edges of the ten leaning slabs on both sides of the ridge over the sleepers and rails.", "Seitenansicht: die verschmutzte Sichtfläche der angebotenen Platte 900 x 600 mm (18 x 12 mm auf dem Papier), 8 Grad geneigt auf der vorderen Seite des Bocks, über den beiden Schwellen mit ihren Sitzkeilen, dem Fußriegel und dem First darüber. Vorderansicht: das A der beiden Pfosten auf der Schwelle mit je fünf angelehnten Plattenkanten, die Leisten in den Spalten. Draufsicht: die Oberkanten der zehn geneigten Platten beidseits des Firsts über Schwellen und Riegeln."),
        "retained": T("The chipped top corner with its fracture line, the four drill holes and the clean ghost of the removed sign, five soiling streaks below the old joints, the anchor slots in the top edges of all ten slabs and a stroke at every joint between two stock slabs in the plan, the spacer laths, the end grain of the sleepers.", "Die abgeplatzte obere Ecke mit ihrer Bruchlinie, die vier Bohrlöcher und der saubere Schatten des entfernten Schilds, fünf Schmutzläufer unter den alten Fugen, die Ankerschlitze in den Oberkanten aller zehn Platten und ein Strich an jeder Fuge zwischen zwei Lagerplatten in der Draufsicht, die Abstandsleisten, das Hirnholz der Schwellen."),
        "merged": T("The sawn back is drawn as the hidden back cell of the slab; in the side elevation each stock pack is one cell behind the offered slab, so it shows when the slab is lifted.", "Die gesägte Rückseite ist als verdeckte Rückzelle der Platte gezeichnet; in der Seitenansicht ist jedes Lagerpaket eine Zelle hinter der angebotenen Platte, damit es beim Anheben erscheint."),
        "omitted": T("Single pores of the travertine (hatch instead), the slots of the bottom edges, the nails of the rack.", "Einzelne Poren des Travertins (stattdessen Schraffur), die Schlitze der Unterkanten, die Nägel des Bocks."),
        "thinElements": T("Slab edges are 0.6 mm and the lath gaps 0.24 mm wide on paper at true size; the slots (1.6 x 0.16 mm) are filled dark cells.", "Plattenkanten sind auf dem Papier 0,6 mm und die Leistenspalte 0,24 mm breit in wahrer Größe; die Schlitze (1,6 x 0,16 mm) sind dunkel gefüllte Zellen."),
        "hatching": T("Horizontal lines of 0.9 mm for the bedding of the travertine on the faces (DIN ISO 128-50); timber by tone.", "Waagerechte Linien mit 0,9 mm für das Lager des Travertins auf den Flächen (DIN ISO 128-50); Holz über den Tonwert."),
        "styles": T("Outline 0.35 mm, details 0.18 mm, texture 0.1 mm; stone light, the soiled face a step darker, timber mid grey.", "Kontur 0,35 mm, Details 0,18 mm, Textur 0,1 mm; Stein hell, die verschmutzte Fläche eine Stufe dunkler, Holz mittelgrau."),
        "overlays": T("Each thermal region has its own cell: weathered face, sawn back (back cell), the stock packs with their laths, the rack timber.", "Jede thermische Region hat ihre eigene Zelle: Sichtfläche, gesägte Rückseite (Rückzelle), die Lagerpakete mit ihren Leisten, das Bockholz."),
    },
    100: {
        "silhouette": T("The slab face 9 x 6 mm on paper with the chipped corner over two trestle posts, rail and ridge; front: one A-shaped trestle outline with its void, each pack as one cell with a stroke at every joint between two slabs and the offered slab as its own strip; plan: the two packs with their joint strokes and the slab strip over trestles, ridge and rails.", "Die Plattenfläche 9 x 6 mm auf dem Papier mit der abgeplatzten Ecke über zwei Bockpfosten, Riegel und First; Vorderansicht: ein A-förmiger Bockumriss mit seiner Öffnung, jedes Paket als eine Zelle mit einem Strich an jeder Fuge zwischen zwei Platten und die angebotene Platte als eigener Streifen; Draufsicht: die beiden Pakete mit ihren Fugenstrichen und der Plattenstreifen über Böcken, First und Riegeln."),
        "retained": T("The chipped corner, the sign ghost with its four drill holes as small circles, two soiling streaks.", "Die abgeplatzte Ecke, der Schildschatten mit seinen vier Bohrlöchern als kleine Kreise, zwei Schmutzläufer."),
        "merged": T("Sleeper, wedges and posts of a trestle are one outline in the front view and one bar in elevation and plan.", "Schwelle, Keile und Pfosten eines Bocks sind in der Vorderansicht ein Umriss und in Seitenansicht und Draufsicht ein Balken."),
        "omitted": T("The spacer laths, the anchor slots, the fracture line, the end grain.", "Die Abstandsleisten, die Ankerschlitze, die Bruchlinie, das Hirnholz."),
        "thinElements": T("The 12 mm gaps (0.08 mm at 1:150) cannot print as gaps: each is one stroke on its centre line, and the offered slab is 42 mm wide, closed over the lath gap behind it, in the drawing and in the 3D model.", "Die 12-mm-Spalte (0,08 mm bei 1:150) sind als Spalte nicht druckbar: jeder ist ein Strich auf seiner Mittellinie, und die angebotene Platte ist 42 mm breit, über den Leistenspalt hinter ihr geschlossen, in der Zeichnung und im 3D-Modell."),
        "hatching": T("Bedding lines of 0.7 mm on the faces.", "Lagerlinien mit 0,7 mm auf den Flächen."),
        "styles": T("Outline 0.25 mm, details 0.13 mm, texture 0.1 mm.", "Kontur 0,25 mm, Details 0,13 mm, Textur 0,1 mm."),
        "overlays": T("Regions as at 1:50.", "Regionen wie bei 1:50."),
    },
    200: {
        "silhouette": T("The slab face 4.5 x 3 mm on paper as a plain rectangle; front: the trestle outline with the two pack blocks and the offered slab as a strip of 0.21 mm closed against its pack; plan: two pack bands and the slab strip beside the ridge.", "Die Plattenfläche 4,5 x 3 mm auf dem Papier als glattes Rechteck; Vorderansicht: der Bockumriss mit den beiden Paketblöcken und der angebotenen Platte als Streifen von 0,21 mm, am Paket anliegend; Draufsicht: zwei Paketbänder und der Plattenstreifen neben dem First."),
        "retained": T("The lean of slabs and posts, the void of the trestle, ridge and rails, the offered slab apart from its pack by its own tone.", "Die Neigung von Platten und Pfosten, die Öffnung des Bocks, First und Riegel, die angebotene Platte über ihren eigenen Tonwert vom Paket abgesetzt."),
        "merged": T("The stock slabs of each side are one block; the wedges merge into the sloped trestle outline.", "Die Lagerplatten jeder Seite sind ein Block; die Keile gehen im geneigten Bockumriss auf."),
        "omitted": T("Chip, drill holes, sign ghost, streaks, laths and gaps, the hatch.", "Abplatzung, Bohrlöcher, Schildschatten, Schmutzläufer, Leisten und Spalte, die Schraffur."),
        "thinElements": T("The offered slab is widened from 30 to 42 mm by the lath gap behind it.", "Die angebotene Platte ist um den Leistenspalt hinter ihr von 30 auf 42 mm verbreitert."),
        "hatching": T("No hatch: the faces read by their tone.", "Keine Schraffur: die Flächen lesen sich über ihren Tonwert."),
        "styles": T("Outline 0.18 mm, details 0.1 mm.", "Kontur 0,18 mm, Details 0,1 mm."),
        "overlays": T("Regions as at 1:50; front and plan colour the slab strip with both of its faces.", "Regionen wie bei 1:50; Vorderansicht und Draufsicht färben den Plattenstreifen mit seinen beiden Flächen."),
    },
    500: {
        "silhouette": T("1.8 x 1.7 mm on paper: the slab face over two trestle posts under the ridge; front: the solid A of the trestle with two pack blocks and the slab strip; plan: the two trestles, the ridge, two pack bands and the slab strip.", "1,8 x 1,7 mm auf dem Papier: die Plattenfläche über zwei Bockpfosten unter dem First; Vorderansicht: das volle A des Bocks mit zwei Paketblöcken und dem Plattenstreifen; Draufsicht: die beiden Böcke, der First, zwei Paketbänder und der Plattenstreifen."),
        "retained": T("The A of the rack, the lean, the two packs and the offered slab as its own strip.", "Das A des Bocks, die Neigung, die beiden Pakete und die angebotene Platte als eigener Streifen."),
        "merged": T("Trestles are filled outlines; the ridge takes the post tops in.", "Böcke sind gefüllte Umrisse; der First nimmt die Pfostenköpfe auf."),
        "omitted": T("Every stroke and trace of use, the void of the trestles, the base rails.", "Jeder Strich und jede Gebrauchsspur, die Öffnung der Böcke, die Fußriegel."),
        "thinElements": T("The offered slab is widened from 30 to 75 mm (0.15 mm on paper, 0.2 mm with the pen at 1:1000), the ridge from 60 to 75 mm.", "Die angebotene Platte ist von 30 auf 75 mm verbreitert (0,15 mm auf dem Papier, mit der Feder 0,2 mm bei 1:1000), der First von 60 auf 75 mm."),
        "hatching": T("No hatch.", "Keine Schraffur."),
        "styles": T("Outline 0.13 mm.", "Kontur 0,13 mm."),
        "overlays": T("Regions as at 1:200.", "Regionen wie bei 1:200."),
    },
}

RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
TAGS = [("component", "component", "Bauteil"), ("reclaimed", "reclaimed", "wiederverwendet"), ("natural-stone", "natural stone", "Naturstein"), ("travertine", "travertine", "Travertin"), ("cladding", "cladding", "Bekleidung"), ("facade", "facade", "Fassade"), ("slab", "slab", "Platte"), ("a-frame-rack", "A-frame rack", "A-Rahmen-Regal")]


def representation(sc):
    """🖨️ The authored representation of one scale."""
    lo, hi = RANGES[sc]
    return {"status": "authored", "denominator": sc, "validRange": {"minDenominator": lo, "maxDenominator": hi}, "pens": PENS[sc], "hatches": HATCHES[sc], "geometry": geometry(sc), "decisions": REP_DECISIONS[sc]}


ASSET = {
    "id": "reclaimed-stone-cladding-slabs",
    "category": "components",
    "title": T("Reclaimed Stone Cladding Slabs", "Gebrauchte Natursteinplatten"),
    "summary": T(f"Ten dismantled travertine facade slabs of 900 x 600 x 30 mm stand on their long edges in a timber A-rack of a component exchange, leaning 8 degrees on both sides with softwood laths between them; the outermost, {M_SLAB:.1f} kg, is the offered one. Its use shows in the soiled face with the clean ghost and the four drill holes of a removed sign, in the chipped corner and in the four anchor slots sawn into its long edges, by which it is hung again on two load-bearing and two restraint anchors under wind.", f"Zehn ausgebaute Travertin-Fassadenplatten von 900 x 600 x 30 mm stehen auf ihren Längskanten in einem Holz-A-Bock einer Bauteilbörse, beidseits 8 Grad geneigt mit Nadelholzleisten dazwischen; die äußerste, {M_SLAB:.1f} kg, ist die angebotene. Ihr Gebrauch zeigt sich an der verschmutzten Sichtfläche mit dem sauberen Schatten und den vier Bohrlöchern eines entfernten Schilds, an der abgeplatzten Ecke und an den vier in ihre Längskanten gesägten Ankerschlitzen, an denen sie auf zwei Trag- und zwei Halteankern unter Wind wieder aufgehängt wird."),
    "tags": [{"id": i, "title": T(en, de)} for i, en, de in TAGS],
    "provenance": with_source_statement({"author": "Semio staffage component authors", "method": "handcrafted", "created": "2026-12-23", "references": REFERENCES, "notes": T("Ventilated natural stone cladding of the 1970s and 1980s after DIN 18516-3: slabs 900 x 600 x 30 mm on four anchors in sawn edge slots 180 mm from the corners. Slab format, slot size, rack and lath dimensions are authored estimates of the typical product and of a joiner-made yard rack; material values are rounded from the cited literature, nothing is measured.", "Hinterlüftete Natursteinbekleidung der 1970er und 1980er Jahre nach DIN 18516-3: Platten 900 x 600 x 30 mm auf vier Ankern in gesägten Kantenschlitzen 180 mm von den Ecken. Plattenformat, Schlitzgröße, Bock- und Leistenmaße sind Schätzwerte des typischen Produkts und eines vom Zimmerer gebauten Hofbocks; Stoffwerte sind aus der zitierten Literatur gerundet, nichts ist gemessen.")}),
    "dimensions": {"heightM": r(HEIGHT, 3), "widthM": LS, "depthM": 2 * SLEEPER_HALF, "massKg": r(M_SLAB, 3)},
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
    print(f"[DEBUG] wrote {OUT}: slab {M_SLAB:.3f} kg, stock slab {M_STOCK:.3f} kg, rack {M_RACK:.2f} kg, stock all {M_STOCK_ALL:.1f} kg, areas face {AREA_FACE:.4f} back {AREA_BACK:.4f} stock {AREA_STOCK:.4f}, seat end ({ZE:.4f}, {YE:.4f}), post top z {ZT:.4f}, slab origin {SLAB_O}")
