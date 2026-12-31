#!/usr/bin/env python3
"""🏀 Author script of the staffage house `street-court-house` (Street House with Rooftop Court): `plan.py` holds every hand-chosen number, room, opening and piece of furniture, `model.py` builds the solids of each scale from it, `drawings.py` derives every plan, section and elevation from those very solids, `kernel.py` is the geometry underneath; this file adds materials, rig, loads, the thermal model and the building block and writes the asset document `🔣️.json` next to itself.

World frame of the asset: x ahead (north, the street side), y up, z left (west); the right side (-z) is east. Run: `python3 author-street-court-house.py`.
"""
import json
import os
import sys

sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

from kernel import ORG, PENS, R, T, box, render
from plan import *
from model import build
from drawings import drawings_of
import shear
import stability
import ties
import visible

SLUG = "street-court-house"
HATCHES = {
    50: [("concrete", "Reinforced concrete", "Stahlbeton", "stipple", 0, 1.0), ("insulation", "EPS core", "EPS-Kern", "cross", 45, 1.2), ("soil", "Ground", "Erdreich", "lines", 45, 1.6), ("timber", "Timber", "Holz", "lines", 0, 0.8)],
    100: [("concrete", "Reinforced concrete", "Stahlbeton", "stipple", 0, 0.8), ("insulation", "EPS core", "EPS-Kern", "cross", 45, 0.9), ("soil", "Ground", "Erdreich", "lines", 45, 1.2), ("timber", "Timber", "Holz", "lines", 0, 0.6)],
    200: [], 500: [],
}


MATERIALS = [
    ("skin", "Outer skin: 60 mm reinforced concrete C30/37 with light grey pigment, irregular larch timbers cast into it, one light mesh, over the support of the bridge walls {bars} bars of {diameter} mm per wall in the upper chord, half in each skin", "Aussenschale: 60 mm Stahlbeton C30/37, hellgrau pigmentiert, mit eingegossenen unregelmässigen Lärchenhölzern, eine leichte Matte, über dem Auflager der Brückenwände je Wand {bars} Stäbe {diameter} mm im Obergurt, je zur Hälfte in jeder Schale", 0.93, 0.55, 2400, 2.3, 1000, 33e9, "en-1992-1-1", "#c9c6bd", None),
    ("concrete", "Inner skins and solid parts: fair-faced concrete C30/37, one light mesh per skin, {bars} bars of {diameter} mm per bridge wall in the upper chord over the support, half in each skin", "Innenschalen und massive Teile: Sichtbeton C30/37, eine leichte Matte je Schale, {bars} Stäbe {diameter} mm je Brückenwand im Obergurt über dem Auflager, je zur Hälfte in jeder Schale", 0.93, 0.6, 2400, 2.3, 1000, 33e9, "en-1992-1-1", "#b9b7b0", None),
    ("eps", "Expanded polystyrene EPS 150, core of every wall, floor and roof", "Expandiertes Polystyrol EPS 150, Kern jeder Wand, jeder Decke und jedes Dachs", 0.9, 0.3, 25, 0.034, 1450, None, "en-iso-10456", "#f3f3ee", None),
    ("larch", "Larch: timbers cast into the outer skin of all storeys and standing 30 mm out of it, veranda and loggia decking", "Lärche: in die Aussenschale aller Geschosse eingegossene Hölzer, die 30 mm vor ihr stehen, Dielen von Veranda und Loggia", 0.9, 0.6, 590, 0.13, 1600, 11e9, "en-338", "#c08a56", None),
    ("glass", "Triple glazing 4-16-4-16-4, argon, low-e", "Dreifachverglasung 4-16-4-16-4, Argon, Low-E", 0.84, 0.15, 640, 0.03, 750, 70e9, "en-iso-10077-1", "#9fc3cc", 0.35),
    ("rail-glass", "Laminated safety glass of railings, guards and the backboard", "Verbundsicherheitsglas der Geländer, Brüstungen und des Korbbretts", 0.84, 0.1, 2500, 1.0, 750, 70e9, "en-iso-10456", "#b5d6d8", 0.25),
    ("frame", "Anthracite aluminium: thermally broken frames, sills and the garage door", "Aluminium anthrazit: thermisch getrennte Rahmen, Fensterbänke und Garagentor", 0.85, 0.7, 2700, 160, 880, 70e9, "en-iso-10077-1", "#3a3f43", None),
    ("coping", "Aluminium copings of the parapets", "Attikaabdeckungen aus Aluminium", 0.8, 0.4, 2700, 160, 880, 70e9, "en-iso-10456", "#a7abad", None),
    ("door", "Front door, oak", "Haustür, Eiche", 0.9, 0.6, 450, 0.13, 1600, None, "en-iso-10456", "#b88a5b", None),
    ("door-white", "Interior door leaves and frames, white", "Innentürblätter und Zargen, weiss", 0.9, 0.3, 450, 0.13, 1600, None, "en-iso-10456", "#f1efe9", None),
    ("screed", "Floor finish 70 mm on the upper skin: cement screed on an impact-sound mat", "Bodenaufbau 70 mm auf der oberen Schale: Zementestrich auf Trittschallmatte", 0.9, 0.6, 1400, 1.4, 1000, None, "en-iso-10456", "#c9b694", None),
    ("plasterboard", "Plasterboard partition on metal studs", "Gipskarton-Ständerwand", 0.9, 0.4, 400, 0.25, 1000, None, "en-iso-10456", "#ebe8e1", None),
    ("court-surface", "EPDM sports surface on drainage screed", "EPDM-Sportbelag auf Drainestrich", 0.92, 0.75, 1200, 0.25, 1500, None, "en-14877", "#b5563f", None),
    ("line-paint", "Line paint of the court markings", "Linienfarbe der Spielfeldmarkierung", 0.9, 0.2, 1300, 0.25, 1500, None, "en-14877", "#ffffff", None),
    ("fitout", "Joinery and furniture, oak", "Schreinerarbeiten und Möbel, Eiche", 0.9, 0.5, 250, 0.14, 1600, None, "en-iso-10456", "#b88a5b", None),
    ("ceramic", "Sanitary ware", "Sanitärkeramik", 0.9, 0.2, 400, 1.0, 840, None, "en-iso-10456", "#f7f7f4", None),
    ("pipe-steel", "Steel pipe S355, sky blue RAL 5015", "Stahlrohr S355, himmelblau RAL 5015", 0.9, 0.8, 7850, 50, 450, 210e9, "en-10210-2", "#2271b3", None),
    ("steel", "Galvanised steel: outer stair, base plates, hoop", "Verzinkter Stahl: Aussentreppe, Fussplatten, Korbanlage", 0.3, 0.6, 7850, 50, 450, 210e9, "en-10210-2", "#8d9296", None),
    ("net", "Knotless polyamide ball-stop and safety net, mesh 45 mm", "Knotenloses Polyamid-Ballfang- und Schutznetz, Masche 45 mm", 0.9, 0.3, 15, 0.25, 1700, None, "en-1263-1", "#2f3437", 0.9),
    ("casing", "Powder-coated steel casings of the heat pump and appliances", "Pulverbeschichtete Stahlgehäuse von Wärmepumpe und Geräten", 0.85, 0.5, 180, 50, 450, None, "ecodesign-813-2013", "#6f767b", None),
    ("soil", "Compacted subsoil", "Gewachsener Boden", 0.93, 0.8, 1800, 1.5, 1000, None, "en-iso-13370", "#8a7560", None),
    ("gravel", "Gravel: sub-base and splash strip", "Kies: Tragschicht und Spritzschutzstreifen", 0.9, 0.7, 1900, 2.0, 1000, None, "en-iso-13370", "#bdb5a4", None),
    ("lawn", "Lawn on topsoil", "Rasen auf Oberboden", 0.95, 0.75, 1500, 1.2, 1200, None, "en-iso-13370", "#7f9f5a", None),
    ("paving", "Concrete pavers: path, forecourt, roof terrace and roof deck", "Betonplatten: Weg, Vorplatz, Dachterrasse und Dachbelag", 0.9, 0.65, 2200, 1.6, 1000, None, "en-iso-13370", "#c4c0b6", None),
    ("asphalt", "Asphalt carriageway with kerb", "Asphaltfahrbahn mit Bordstein", 0.93, 0.9, 2300, 0.7, 1000, None, "en-iso-13370", "#55585b", None),
]
DENSITY = {m[0]: m[5] for m in MATERIALS}
REFERENCES = [
    ("en-1991-1-1", "EN 1991-1-1:2002 Eurocode 1, Part 1-1: densities, self-weight, imposed loads for buildings (category A floors 2.0 kN/m², balconies 4.0 kN/m², category C4 areas for physical activities 5.0 kN/m²)."),
    ("en-1991-1-3", "EN 1991-1-3:2003 Eurocode 1, Part 1-3: snow loads (illustrative lowland value 1.0 kN/m² on the flat roof)."),
    ("en-1991-1-4", "EN 1991-1-4:2005 Eurocode 1, Part 1-4: wind actions (illustrative peak velocity pressure 0.6 kN/m²)."),
    ("en-1992-1-1", "EN 1992-1-1:2004 Eurocode 2, Part 1-1: C30/37, E_cm 33 GPa; mean tensile strength 2.9 N/mm² (3.1); deflection limit span/250 under quasi-permanent loads (7.4.1); deep beams (5.3.1, 9.7)."),
    ("en-10210-2", "EN 10210-2:2019 Hot finished steel structural hollow sections: CHS 114.3 x 5 (A 17.2 cm², I 257 cm⁴, 13.5 kg/m), CHS 60.3 x 4 (5.55 kg/m), CHS 42.4 x 3 for the handrails, S355."),
    ("en-iso-6946", "EN ISO 6946:2017 Building components, thermal resistance and thermal transmittance, calculation methods (surface resistances 0.13 and 0.04 m²K/W)."),
    ("en-iso-10456", "EN ISO 10456:2007 Building materials and products, tabulated design values of hygrothermal properties."),
    ("en-iso-10077-1", "EN ISO 10077-1:2017 Thermal performance of windows: triple glazing with two low-e coatings and argon, U_g about 0.6 W/m²K."),
    ("en-iso-13370", "EN ISO 13370:2017 Thermal performance of buildings, heat transfer via the ground (ground conductivities)."),
    ("en-iso-13786", "EN ISO 13786:2017 Thermal performance of building components, dynamic thermal characteristics (areal heat capacity)."),
    ("din-18065", "DIN 18065:2020 Stairs in buildings: rise at most 0.19 m (here 0.172), going at least 0.26 m (here 0.28), step rule 2R + G = 0.59 to 0.65 m, clear width 1.00 m."),
    ("din-1356-1", "DIN 1356-1:1995 Building drawings, types of drawings, contents and basic principles of presentation (scales, line groups, symbols for doors, windows and stairs)."),
    ("fiba-rules", "FIBA Official Basketball Rules 2022 and FIBA 3x3 rules: court width 15 m, free-throw line 5.80 m from the end line, restricted area 4.90 m wide, ring at 3.05 m; the roof court is a recreational half-court of 15 m length on the 9 m wide roof with a reduced arc."),
    ("en-1263-1", "EN 1263-1:2014 Temporary works equipment, safety nets, safety requirements and test methods (net as fall protection of the court edge)."),
    ("en-14877", "EN 14877:2013 Synthetic surfaces for outdoor sports areas."),
    ("en-338", "EN 338:2016 Structural timber, strength classes (larch C24, mean density 590 kg/m³ for decking)."),
    ("ecodesign-813-2013", "Commission Regulation (EU) No 813/2013, ecodesign of space heaters: air-to-water heat pump of about 9 kW heating capacity with about 2.8 kW electrical input at the design point (catalogue-typical)."),
    ("neufert", "Neufert, Bauentwurfslehre, 42nd edition 2019: room sizes of dwellings, door 0.90 x 2.10 m, storey heights, kitchen and bathroom fittings."),
]
REGIONS = [
    ("wall-north", "North facade (street)", "Nordfassade (Strasse)", "wall", "vertical-plate", 0.5, "walls", 0.0),
    ("wall-south", "South facade (garden)", "Südfassade (Garten)", "wall", "vertical-plate", 0.5, "walls", 1.0),
    ("wall-east", "East facade", "Ostfassade", "wall", "vertical-plate", 0.5, "walls", 0.5),
    ("wall-west", "West facade", "Westfassade", "wall", "vertical-plate", 0.5, "walls", 0.3),
    ("glazing", "Triple glazing of windows, sliding doors and the loggia front", "Dreifachverglasung von Fenstern, Schiebetüren und Loggiafront", "glazing", "vertical-plate", 0.5, "glass", 0.4),
    ("roof", "Flat roofs: court and roof terrace", "Flachdächer: Sportfeld und Dachterrasse", "surface", "horizontal-plate-up", 1.0, "roof", 1.0),
    ("cantilever-soffit", "Floor of the cantilever: soffit skin and loggia deck", "Boden der Auskragung: Untersichtsschale und Loggiaboden", "surface", "horizontal-plate-down", 0.05, "soffit", 0.0),
    ("terrain", "Terrain: lawn, paving and street", "Gelände: Rasen, Belag und Strasse", "surface", "horizontal-plate-up", 0.9, None, 0.7),
    ("heat-pump", "Air-to-water heat pump, outdoor unit on the roof", "Luft-Wasser-Wärmepumpe, Aussengerät auf dem Dach", "surface", "vertical-plate", 0.8, None, 0.8),
]
LAYERS = {
    "walls": [("inner-skin", "Inner concrete skin 60 mm", "Innere Betonschale 60 mm", "masonry", "concrete", 0.06, 0.026, 144000), ("eps", "EPS core 250 mm behind the 30 mm relief", "EPS-Kern 250 mm hinter dem 30-mm-Relief", "insulation", "eps", 0.25, 7.353, 9060), ("outer-skin", "Outer concrete skin 60 mm with larch timbers", "Äussere Betonschale 60 mm mit Lärchenhölzern", "shell", "skin", 0.06, 0.026, 144000)],
    "roof": [("roof-under", "Lower concrete skin 60 mm", "Untere Betonschale 60 mm", "masonry", "concrete", 0.06, 0.026, 144000), ("roof-eps", "EPS core 350 mm, 250 mm under the terrace", "EPS-Kern 350 mm, 250 mm unter der Terrasse", "insulation", "eps", 0.35, 10.294, 12690), ("roof-over", "Upper concrete skin 60 mm", "Obere Betonschale 60 mm", "masonry", "concrete", 0.06, 0.026, 144000), ("roof-surface", "Membrane with sports surface or pavers 80 mm", "Abdichtung mit Sportbelag oder Platten 80 mm", "shell", "court-surface", 0.08, 0.32, 144000)],
    "soffit": [("soffit-over", "Upper concrete skin 60 mm", "Obere Betonschale 60 mm", "masonry", "concrete", 0.06, 0.026, 144000), ("soffit-eps", "EPS core 410 mm", "EPS-Kern 410 mm", "insulation", "eps", 0.41, 12.06, 14860), ("soffit-skin", "Outer faces: pigmented soffit skin 60 mm, larch deck of the loggia", "Äussere Flächen: pigmentierte Untersichtsschale 60 mm, Lärchendeck der Loggia", "shell", "skin", 0.06, 0.026, 144000)],
    "glass": [("glass-unit", "Triple glazing unit 48 mm", "Dreifachglas 48 mm", "glass", "glass", 0.05, 1.5, 30000)],
}


AREAS = {"wall-north": 78, "wall-south": 84, "wall-east": 205, "wall-west": 204, "glazing": 150, "roof": 200, "cantilever-soffit": 57, "terrain": 510, "heat-pump": 3.6}
"""📐 The outer surface of each thermal region in m² as the solids carry it: facades with their reveals, parapets, the part below the terrain and the fascia of the loggia, windows with their frames, the roofs, the floor of the cantilever with the loggia deck, the plot around the house and the casing of the heat pump."""
SUN = {r[0]: r[7] for r in REGIONS}


def masses(parts):
    """⚖️ Mass and centre of mass (world x, y) of every bone; what a solid of the house carries beyond the street facade belongs to the cantilever."""
    out = {}

    def put(bone, m, x, y):
        t = out.setdefault(bone, [0.0, 0.0, 0.0])
        t[0] += m
        t[1] += m * x
        t[2] += m * y

    for p in parts:
        if p.bone == "site":
            continue
        m = p.volume() * DENSITY[p.mat]
        x, y, _ = p.centroid()
        ahead = p.volume(ahead_of=X_FRONT) * DENSITY[p.mat] if p.bone == "house" and p.rng("x")[1] > X_FRONT + 1e-6 else 0.0
        if ahead:
            put("cantilever", ahead, (X_FRONT + p.rng("x")[1]) / 2, (max(p.rng("y")[0], SOFFIT) + p.rng("y")[1]) / 2)
            put("house", m - ahead, (p.rng("x")[0] + X_FRONT) / 2, y)
        else:
            put(p.bone, m, x, y)
    return {b: (t[0], t[1] / t[0], t[2] / t[0]) for b, t in out.items()}


def demand(mass):
    """🔩 What the cantilever asks of its two bridge walls over the support: characteristic moments (Nm) from self-weight and imposed loads, the extreme fibre stress of the uncracked skins (N/mm²) and the bars in the upper chord of each wall."""
    depth = PARAPET - SOFFIT
    kg, cx, _ = mass["cantilever"]
    permanent = kg * 9.81 * (cx - X_FRONT)
    loads = [l["distributed"] for l in next(p for p in poses() if p["id"] == "live-load")["loads"]]
    imposed = sum(-d["wyNPerM"] * (d["toM"] ** 2 - d["fromM"] ** 2) / 2 for d in loads if d["bone"] == "cantilever")
    bars, diameter, need = shell.chord(permanent, imposed, depth)
    inertia = shell.stiffness(depth)[1]
    return {"permanent": permanent, "imposed": imposed, "stress": round((permanent + imposed) * depth / 2 / inertia / 1e6, 1), "own": round(permanent * depth / 2 / inertia / 1e6, 1), "bars": bars, "diameter": diameter, "need": need}


def rig(mass):
    """🦴 The rig: the site, the house on it, the cantilever as a bridge-wall member, the court fence and the sliding door."""
    def bone(id, parent, en, de, length, joint=None, section=None, uniform=False):
        ox, oy = ORG[id]
        px, py = ORG[parent] if parent else (0.0, 0.0)
        b = {"id": id, "parent": parent, "title": T(en, de), "x": R(ox - px), "y": R(oy - py), "angleDeg": 0, "lengthM": length, "joint": joint or {"type": "fixed"}}
        if id in mass:
            kg, cx, cy = mass[id]
            b["mass"] = {"kg": round(kg, 1), "comX": R(cx - ox), "comY": R(cy - oy), "distribution": "uniform" if uniform else "point", "source": "authored-estimate", "reference": "en-1991-1-1"}
        if section:
            b["section"] = section
        return b

    depth = PARAPET - SOFFIT
    a, i = shell.stiffness(depth)
    wall_section = {"areaM2": R(a), "secondMomentM4": R(i), "extremeFibreM": R(depth / 2), "material": "concrete", "title": T("Two storey-high bridge walls, each two concrete skins 60 x 4050 mm on an EPS core", "Zwei geschosshohe Brückenwände aus je zwei Betonschalen 60 x 4050 mm auf einem EPS-Kern")}
    return {"kind": "structural", "root": "site", "bones": [
        bone("site", None, "Site (fixed root: plot, terrain and street edge)", "Grundstück (feste Wurzel: Parzelle, Gelände und Strassenrand)", 18.0),
        bone("house", "site", "House on its strip foundations", "Haus auf seinen Streifenfundamenten", 20.0),
        bone("cantilever", "house", "Cantilever of the top storey: two bridge walls with floor and roof slab", "Auskragung des obersten Geschosses: zwei Brückenwände mit Boden- und Dachplatte", SHIFT, section=wall_section, uniform=True),
        bone("court-fence", "house", "Court fence: seven curved pipes, purlins and net", "Platzzaun: sieben gebogene Rohre, Pfetten und Netz", 15.0, uniform=True),
        bone("sliding-door", "house", "Sliding glass door of the dining room", "Glasschiebetür des Esszimmers", 1.7, joint={"type": "prismatic", "axisDeg": 0, "minM": -SLIDE_TRAVEL, "maxM": 0}),
    ]}


def anchors():
    """📍 The supports under the strip foundations and the load points."""
    hx = ORG["house"][0]
    return [
        {"id": "foundation-south", "bone": "house", "x": R(-9.75 - hx), "y": FOOT, "z": 0, "kind": "support", "title": T("Strip foundation under the south wall (fixed laterally and against rotation)", "Streifenfundament unter der Südwand (seitlich und drehfest eingespannt)"), "support": "fixed", "footprintLengthM": 0.5, "footprintWidthM": 9.0},
        {"id": "foundation-north", "bone": "house", "x": R(9.75 - hx), "y": FOOT, "z": 0, "kind": "support", "title": T("Strip foundation under the north wall (roller)", "Streifenfundament unter der Nordwand (Rollenlager)"), "support": "roller", "normalDeg": 90, "footprintLengthM": 0.5, "footprintWidthM": 9.0},
        {"id": "cantilever-tip", "bone": "cantilever", "x": SHIFT, "y": 0, "z": 0, "kind": "load", "title": T("Tip of the cantilever", "Spitze der Auskragung")},
        {"id": "court-centre", "bone": "court-fence", "x": 7.5, "y": R(RF - PARAPET), "z": 0, "kind": "load", "title": T("Centre of the court", "Mitte des Sportfelds")},
    ]


def thermal_model():
    """🌡️ The thermal model: conditioned envelope regions with their layers, passive terrain and the heat pump with its nameplate."""
    regions = []
    for id, en, de, kind, shape, sky, layers, sun in REGIONS:
        r = {"id": id, "title": T(en, de), "kind": kind, "model": "conditioned" if layers else "passive", "material": {"walls": "skin", "glass": "glass", "roof": "court-surface", "soffit": "skin", None: "lawn" if id == "terrain" else "casing"}[layers], "areaM2": AREAS[id], "characteristicLengthM": {"terrain": 17.0, "heat-pump": 0.95, "roof": 9.0, "cantilever-soffit": 4.0, "glazing": 2.4}.get(id, 9.8), "geometry": shape, "skyViewFactor": sky,
             "layers": [{"id": lid, "title": T(len_, lde), "kind": lk, "material": lm, "thicknessM": th, "resistanceM2KW": res, "heatCapacityJM2K": cap, "source": "literature", "reference": "en-iso-10456"} for lid, len_, lde, lk, lm, th, res, cap in (LAYERS[layers] if layers else [])],
             "heatCapacityJM2K": {"glass": 30000, None: 300000 if id == "terrain" else 8000}.get(layers, 72000), "source": "authored-estimate", "reference": "en-iso-6946"}
        if layers:
            r["conditioned"] = {"interiorTempC": 21, "interiorFilmM2KW": 0.13 if layers in ("walls", "glass") else 0.10 if layers == "roof" else 0.17}
        if id == "heat-pump":
            r["ratedPowerW"] = 2800
            r["ratedPowerBasis"] = "electrical-input"
            r["reference"] = "ecodesign-813-2013"
        if id == "cantilever-soffit":
            r["ratedPowerW"] = 600
            r["ratedPowerBasis"] = "electrical-input"
        regions.append(r)
    return {
        "environment": {"airTempC": 5, "meanRadiantTempC": 5, "skyTempC": -8, "groundTempC": 8, "relativeHumidity": 0.7, "windMS": 2, "windDirectionDeg": 90, "solarWM2": 450, "diffuseFraction": 0.25, "pressurePa": 101325},
        "passengers": [], "operating": [], "regions": regions, "emitters": [],
        "assumptions": [
            T("Envelope regions are conditioned elements with an interior at 21 degC: walls U about 0.13 W/(m²K) (R_si 0.13 + 0.026 + 7.353 + 0.026 + R_se 0.04), roofs U about 0.09 (terrace 0.13), the cantilever floor U about 0.08, triple glazing U about 0.6 W/(m²K) (R 1.5 plus surface films). Engineering estimates in the sense of EN ISO 6946, not an energy certificate.", "Hüllflächen sind konditionierte Bauteile mit 21 °C Innenraum: Wände U etwa 0,13 W/(m²K) (R_si 0,13 + 0,026 + 7,353 + 0,026 + R_se 0,04), Dächer U etwa 0,09 (Terrasse 0,13), der Boden der Auskragung U etwa 0,08, Dreifachverglasung U etwa 0,6 W/(m²K) (R 1,5 plus Übergangswiderstände). Ingenieurschätzungen im Sinn der EN ISO 6946, kein Energieausweis."),
            T("The nameplate power is the electrical input of the air-to-water heat pump (2.8 kW, outdoor unit on the roof behind the court) and 0.6 kW of installed lighting, stated on the cantilever floor whose soffit carries the forecourt downlights; both are authored estimates from catalogue-typical values.", "Die Nennleistung ist die elektrische Aufnahme der Luft-Wasser-Wärmepumpe (2,8 kW, Aussengerät auf dem Dach hinter dem Sportfeld) und 0,6 kW installierte Beleuchtung, angegeben am Boden der Auskragung, dessen Untersicht die Vorplatzleuchten trägt; beides Schätzwerte nach katalogüblichen Angaben."),
            T("The terrain is a passive surface of lawn, paving and asphalt; its cut faces at the plot boundary and its base are section faces and exchange no heat.", "Das Gelände ist eine passive Fläche aus Rasen, Belag und Asphalt; seine Schnittflächen an der Parzellengrenze und seine Basis sind Schnittflächen und tauschen keine Wärme aus."),
        ],
    }


def binding(scale=1.0, **over):
    """☀️ The thermal binding of a pose: every region exposed, sunlit by its orientation."""
    return {"regions": {r: {"exposedFraction": 1, "sunlitFraction": round(over.get(r, SUN[r]) * scale, 3)} for r in SUN}, "emitters": {}}


def load(id, kind, en, de, bone, a, b, wy, ref, wz=None):
    """🏋️ A distributed load along a bone."""
    d = {"bone": bone, "fromM": a, "toM": b, "wxNPerM": 0, "wyNPerM": wy}
    if wz is not None:
        d["wzNPerM"] = wz
    return {"id": id, "kind": kind, "title": T(en, de), "fxN": 0, "fyN": 0, "distributed": d, "source": "literature", "reference": ref}


def poses():
    """🧍 The poses: self-weight, live load, snow, wind and the open sliding door."""
    w = 2 * ZI
    live = [
        load("imposed-floors", "imposed", "Imposed load 2.0 kN/m² on the first and second floor", "Nutzlast 2,0 kN/m² auf dem ersten und zweiten Obergeschoss", "house", 0.4, 19.6, -2000 * w * 2, "en-1991-1-1"),
        load("imposed-court", "imposed", "Imposed load 5.0 kN/m² on the roof court over the house", "Nutzlast 5,0 kN/m² auf dem Dachsportfeld über dem Haus", "house", 9.0, 20.0, -5000 * w, "en-1991-1-1"),
        load("imposed-court-cantilever", "imposed", "Imposed load 5.0 kN/m² on the roof court over the cantilever", "Nutzlast 5,0 kN/m² auf dem Dachsportfeld über der Auskragung", "cantilever", 0.0, SHIFT, -5000 * w, "en-1991-1-1"),
        load("imposed-bedroom-cantilever", "imposed", "Imposed load 2.0 kN/m² on the bedroom floor of the cantilever", "Nutzlast 2,0 kN/m² auf dem Schlafzimmerboden der Auskragung", "cantilever", 0.0, 2.0, -2000 * w, "en-1991-1-1"),
        load("imposed-loggia", "imposed", "Imposed load 4.0 kN/m² on the loggia", "Nutzlast 4,0 kN/m² auf der Loggia", "cantilever", 2.0, 3.6, -4000 * w, "en-1991-1-1"),
    ]
    snow = [
        load("snow-roof", "snow", "Snow 1.0 kN/m² on the roofs over the house", "Schnee 1,0 kN/m² auf den Dächern über dem Haus", "house", 0.0, 20.0, -1000 * 2 * ZH, "en-1991-1-3"),
        load("snow-cantilever", "snow", "Snow 1.0 kN/m² on the roof of the cantilever", "Schnee 1,0 kN/m² auf dem Dach der Auskragung", "cantilever", 0.0, SHIFT, -1000 * 2 * ZH, "en-1991-1-3"),
    ]
    wind = [
        load("wind-house", "wind", "Wind 0.6 kN/m² on the east facade of the house", "Wind 0,6 kN/m² auf die Ostfassade des Hauses", "house", 0.0, 20.0, 0, "en-1991-1-4", wz=600 * PARAPET),
        load("wind-cantilever", "wind", "Wind 0.6 kN/m² on the east wall of the cantilever", "Wind 0,6 kN/m² auf die Ostwand der Auskragung", "cantilever", 0.0, SHIFT, 0, "en-1991-1-4", wz=600 * (PARAPET - SOFFIT)),
    ]

    def pose(id, en, de, den, dde, loads=(), bones=None, thermal=None):
        return {"id": id, "title": T(en, de), "description": T(den, dde), "bones": bones or {}, "ground": "authored", "contacts": [], "thermal": thermal or binding(), "loads": list(loads)}

    return [
        pose("self-weight", "Self-weight", "Eigengewicht", "The house under its own weight; all glazing closed.", "Das Haus unter Eigengewicht; alle Verglasungen geschlossen."),
        pose("live-load", "Imposed loads", "Nutzlasten", "Category A imposed loads on the floors (2.0 kN/m²), 4.0 kN/m² on the loggia and 5.0 kN/m² (category C4) on the roof court.", "Nutzlasten der Kategorie A auf den Decken (2,0 kN/m²), 4,0 kN/m² auf der Loggia und 5,0 kN/m² (Kategorie C4) auf dem Dachsportfeld.", live),
        pose("snow", "Snow", "Schnee", "Illustrative lowland snow load of 1.0 kN/m² on all flat roofs; overcast sky.", "Beispielhafte Schneelast des Flachlands von 1,0 kN/m² auf allen Flachdächern; bedeckter Himmel.", snow, thermal=binding(0.0)),
        pose("wind", "Wind", "Wind", "Illustrative peak velocity pressure of 0.6 kN/m² on the east facade.", "Beispielhafter Böengeschwindigkeitsdruck von 0,6 kN/m² auf die Ostfassade.", wind),
        pose("glazing-open", "Sliding door open", "Schiebetür offen", f"The glass sliding door of the dining room has slid {SLIDE_TRAVEL:.2f} m behind its fixed light; the dining table opens to the east arm of the veranda.", f"Die Glasschiebetür des Esszimmers ist {str(round(SLIDE_TRAVEL, 2)).replace('.', ',')} m hinter ihr Festfeld geschoben; der Esstisch öffnet sich zum Ostarm der Veranda.", bones={"sliding-door": {"dx": -SLIDE_TRAVEL}}),
    ]


def clips():
    """🎞️ The clips: a day of sun, the sliding door opening and the live load ramping on the court."""
    def clip(id, en, de, den, dde, dur, keys, phases, events, tracks, loop=False):
        return {"id": id, "title": T(en, de), "description": T(den, dde), "durationS": dur, "fps": 30, "loop": loop, "rootMotion": "none", "keys": keys, "contacts": [], "phases": phases, "events": events, "tracks": tracks}

    day = {"wall-east": [0, 0.9, 0.5, 0, 0], "roof": [0, 0.6, 1, 0.6, 0], "wall-south": [0, 0.3, 1, 0.3, 0], "wall-west": [0, 0, 0.3, 0.9, 0], "glazing": [0, 0.5, 0.4, 0.5, 0], "terrain": [0, 0.4, 0.7, 0.4, 0], "heat-pump": [0, 0.7, 0.8, 0.3, 0]}
    return [
        clip("sun-and-shade", "Sun and shade", "Sonne und Schatten", "A day of sun moves over the house: the east facade in the morning, roof and garden front at noon, the west facade in the evening; the north front and the soffit of the cantilever stay in shade.", "Ein Sonnentag wandert über das Haus: morgens die Ostfassade, mittags Dach und Gartenfront, abends die Westfassade; Nordfront und Untersicht der Auskragung bleiben im Schatten.", 12,
             [{"t": 0, "pose": "self-weight", "ease": "smooth"}, {"t": 12, "pose": "self-weight", "ease": "smooth"}], [{"id": "morning", "fromS": 0, "toS": 4, "title": T("Morning", "Morgen")}, {"id": "noon", "fromS": 4, "toS": 8, "title": T("Noon", "Mittag")}, {"id": "evening", "fromS": 8, "toS": 12, "title": T("Evening", "Abend")}],
             [{"t": 6, "kind": "thermal", "title": T("Solar noon", "Sonnenhöchststand")}], [{"target": f"region:{r}:sunlitFraction", "ease": "smooth", "keys": [{"t": 3 * i, "v": v} for i, v in enumerate(vs)]} for r, vs in day.items()], True),
        clip("doors-open", "Sliding door opens", "Schiebetür öffnet", "The glass sliding door of the dining room slides open along its track, holds and closes again.", "Die Glasschiebetür des Esszimmers gleitet in ihrer Schiene auf, hält und schliesst wieder.", 8,
             [{"t": 0, "pose": "self-weight", "ease": "smooth"}, {"t": 3, "pose": "glazing-open", "ease": "smooth"}, {"t": 5, "pose": "glazing-open", "ease": "smooth"}, {"t": 8, "pose": "self-weight", "ease": "smooth"}], [{"id": "opening", "fromS": 0, "toS": 3, "title": T("Opening", "Öffnen")}, {"id": "open", "fromS": 3, "toS": 5, "title": T("Open", "Offen")}, {"id": "closing", "fromS": 5, "toS": 8, "title": T("Closing", "Schliessen")}],
             [{"t": 3, "kind": "motion", "title": T("Door fully open", "Tür ganz offen")}], []),
        clip("load-ramp", "Load ramp on the court", "Lastaufbau auf dem Sportfeld", "The imposed loads rise smoothly from zero to their full value and hold: the hogging moment over the support of the cantilever grows with the crowd on the court.", "Die Nutzlasten steigen weich von null auf ihren vollen Wert und halten: Das Stützmoment über dem Auflager der Auskragung wächst mit den Menschen auf dem Sportfeld.", 6,
             [{"t": 0, "pose": "live-load", "ease": "smooth"}, {"t": 6, "pose": "live-load", "ease": "smooth"}], [{"id": "ramp", "fromS": 0, "toS": 4, "title": T("Ramp", "Aufbau")}, {"id": "hold", "fromS": 4, "toS": 6, "title": T("Hold", "Halten")}],
             [{"t": 4, "kind": "load-on", "title": T("Imposed loads at full value", "Nutzlasten vollständig")}], [{"target": f"load:{l}", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 4, "v": 1}, {"t": 6, "v": 1}]} for l in ("imposed-floors", "imposed-court", "imposed-court-cantilever", "imposed-bedroom-cantilever", "imposed-loggia")]),
    ]


def volume_of(parts, s, mass):
    """🧊 The three solid lists of a scale: the body, the thermal model made spatial and the structural idealisation."""
    parts = [p for p in parts if p.solidify]
    body = [p.solid() for p in parts]
    thermal = []
    for p in parts:
        if p.region and p.thermal:
            t = {"id": "th-" + p.id, "of": p.id, "region": p.region}
            if p.cls == "terrain":
                t["sectionFaces"] = ["-u", "+u", "-w", "+w", "-v"]
            if p.layer:
                t["layer"] = p.layer
            thermal.append(t)
    structure = [{"id": "member-" + p.id, "of": p.id, "member": p.bone, "part": "member"} for p in parts if p.struct or p.id in ("sliding-door-glass", "terrain-soil")]
    k = {50: 0.0, 100: 0.02, 200: 0.05, 500: 0.1}[s]
    own = lambda solid, **labels: {**solid.solid(), **labels}
    for side, z0, z1 in (("east", -ZH + RELIEF, -ZI), ("west", ZI, ZH - RELIEF)):
        structure.append(own(box(f"joint-cantilever-root-{side}", X_FRONT - 0.1 - k, X_FRONT + 0.1 + k, SOFFIT + 0.2, PARAPET - 0.05, z0, z1, axis="x", bone="cantilever", tone=0.2), member="cantilever", part="joint"))
    for name, x in (("south", -9.75), ("north", 9.75)):
        structure.append(own(box(f"support-foundation-{name}", x - 0.25 - k, x + 0.25 + k, FOOT, FOOT + 0.25, -ZH, ZH, axis="y", tone=0.62), member="house", part="support", anchor=f"foundation-{name}"))
    r = {50: 0.2, 100: 0.25, 200: 0.3, 500: 0.4}[s]
    for b in ("house", "cantilever"):
        kg, cx, cy = mass[b]
        ox, oy = ORG[b]
        structure.append({"id": f"mass-{b}", "kind": "ellipsoid", "bone": b, "material": "concrete", "role": "detail", "tone": 0.4, "radii": [r, r, r], "transform": {"translation": [R(cx - ox), R(cy - oy), 0]}, "member": b, "part": "mass"})
    return {"status": "authored", "denominator": s, "body": body, "thermal": thermal, "structure": structure, "decisions": VOLUME_DECISIONS[s]}


VOLUME_DECISIONS = {
    50: [T("Body for a 7.5 mm feature: every exterior wall is a 60 mm pigmented concrete skin, 250 mm EPS and a 60 mm inner concrete skin, each side wall one solid per layer from the foundation to the parapet and from the garden to the tip of the cantilever; the larch timbers stand 30 mm out of the outer skin (the cleats that hold them in the concrete are left out); floors and roofs are the same shell under their finish, the soffit of the cantilever is a pigmented skin from outer face to outer face; every opening is lined with 30 mm of concrete that ties the skins and has its frame, pane and sill, every interior door its frame and leaf; partitions are what the rooms of the layout leave over; the dog-leg stair has its spine wall, guard, pipe handrails on brackets and a cupboard under its upper flight, the outer stair to the court is steel: grating treads between flat stringers, a landing on two posts, glass guards and handrails; two service shafts stand stacked in the east wet rooms; furniture and sanitary ware stand where the plans draw them; parapets carry copings, the terrace, the roof beside the court and the loggia glass railings; the veranda is boards on joists (one board and one joist repeated); the seven arches (one half ellipse repeated) spring plumb from base plates bolted into both skins of the parapets and carry three purlins and the net as a typified mesh of 8 mm strands at 0.6 m (the hoops of one bay repeated from bay to bay); the lines of the court are painted; the net ends on the parapets and the court floor; in the south gable one bent pipe frames the gate, whose leaf is a curtain of the same net.", "Körper für 7,5 mm Mindestmaß: Jede Aussenwand ist eine pigmentierte Betonschale von 60 mm, 250 mm EPS und eine innere Betonschale von 60 mm, jede Seitenwand je Schicht ein Körper vom Fundament bis zur Attika und vom Garten bis zur Spitze der Auskragung; die Lärchenhölzer stehen 30 mm vor der Aussenschale (die Leisten, die sie im Beton halten, sind weggelassen); Decken und Dächer sind dieselbe Schale unter ihrem Belag, die Untersicht der Auskragung ist eine pigmentierte Schale von Aussenfläche zu Aussenfläche; jede Öffnung ist mit 30 mm Beton ausgekleidet, der die Schalen verbindet, und hat Rahmen, Scheibe und Fensterbank, jede Innentür Zarge und Blatt; Trennwände sind, was die Räume des Layouts übrig lassen; die zweiläufige Treppe hat Wange, Brüstung, Rohrhandläufe auf Konsolen und einen Schrank unter ihrem oberen Lauf, die Aussentreppe zum Sportfeld ist aus Stahl: Gitterroststufen zwischen Flachstahlwangen, ein Podest auf zwei Stützen, Glasbrüstungen und Handläufe; zwei Installationsschächte stehen gestapelt in den östlichen Nassräumen; Möbel und Sanitär stehen, wo die Grundrisse sie zeichnen; Attiken tragen Abdeckungen, Terrasse, Dach neben dem Sportfeld und Loggia Glasgeländer; die Veranda besteht aus Dielen auf Lagerhölzern (eine Diele und ein Lagerholz wiederholt); die sieben Bögen (eine halbe Ellipse wiederholt) steigen lotrecht aus Fussplatten auf, die in beide Schalen der Attiken geschraubt sind, und tragen drei Pfetten und das Netz als typisierte Masche aus 8-mm-Litzen im Abstand von 0,6 m (die Reifen eines Feldes von Feld zu Feld wiederholt); die Linien des Spielfelds sind aufgemalt; das Netz endet auf den Attiken und dem Spielfeldboden; im Südgiebel rahmt ein gebogenes Rohr das Tor, dessen Flügel ein Vorhang aus demselben Netz ist."),
         T("Thermal: the envelope regions are the body layers themselves, nested per layer; structure: the concrete skins of walls, floors and roofs, the foundations and the stairs, the pipes, the two bridge-wall joints at the root of the cantilever and the strip foundations of the two end walls as supports.", "Thermisch: Die Hüllregionen sind die Körperschichten selbst, je Schicht verschachtelt; Tragwerk: die Betonschalen von Wänden, Decken und Dächern, die Fundamente und die Treppen, die Rohre, die beiden Brückenwandgelenke an der Wurzel der Auskragung und die Streifenfundamente der zwei Stirnwände als Auflager.")],
    100: [T("Body for a 15 mm feature: walls, floors and roofs stay EPS between two concrete skins, the outer one with its larch timbers, windows as a pane in their concrete lining, doors with frame and leaf, fixed furniture only, the veranda as one deck, the outer stair with treads and stringers, the net as strands at 1.2 m, the gate frame, the hoop as post, arm and board; pipes, handrails and strands keep their true diameter.", "Körper für 15 mm Mindestmaß: Wände, Decken und Dächer bleiben EPS zwischen zwei Betonschalen, die äussere mit ihren Lärchenhölzern, Fenster als Scheibe in ihrer Betonauskleidung, Türen mit Zarge und Blatt, nur feste Einbauten, die Veranda als ein Deck, die Aussentreppe mit Stufen und Wangen, das Netz als Litzen im Abstand von 1,2 m, der Torrahmen, der Korb als Pfosten, Arm und Brett; Rohre, Handläufe und Litzen behalten ihren wahren Durchmesser."),
          T("Thermal and structure follow the body solids of this scale; the wall regions keep their three layers.", "Thermik und Tragwerk folgen den Körpern dieses Maßstabs; die Wandregionen behalten ihre drei Schichten.")],
    200: [T("Body for a 30 mm feature: solid 400 mm walls in the colour of their outer skin with recessed panes, without the timbers, slabs with their finishes, all partitions with door openings, the stairs with their handrails, the veranda as one deck, each flight of the outer stair as one stepped prism, pipes and purlins with the net as strands at 2.4 m, the gate frame, the hoop as post, arm and board; furniture, frames, sills and copings are left out.", "Körper für 30 mm Mindestmaß: massive Wände von 400 mm in der Farbe ihrer Aussenschale mit zurückgesetzten Scheiben, ohne die Hölzer, Decken mit ihren Belägen, alle Trennwände mit Türöffnungen, die Treppen mit ihren Handläufen, die Veranda als ein Deck, jeder Lauf der Aussentreppe als ein gestuftes Prisma, Rohre und Pfetten mit dem Netz als Litzen im Abstand von 2,4 m, der Torrahmen, der Korb als Pfosten, Arm und Brett; Möbel, Rahmen, Fensterbänke und Attikaabdeckungen entfallen."),
          T("Thermal and structure follow the body solids of this scale.", "Thermik und Tragwerk folgen den Körpern dieses Maßstabs.")],
    500: [T("Body for a 75 mm feature: the massing of the two shifted volumes as wall shells with the large openings as recessed glass, slabs, the concrete cross walls of the stair core, the stair flights, the veranda as one plate, the seven pipes, three purlins with a few strands of the net, the gate frame and the hoop as post, arm and board; small windows, timbers, light partitions, handrails and guards are left out.", "Körper für 75 mm Mindestmaß: die Masse der zwei verschobenen Volumen als Wandschalen mit den grossen Öffnungen als zurückgesetztes Glas, Decken, die Betonquerwände des Treppenkerns, die Treppenläufe, die Veranda als eine Platte, die sieben Rohre, drei Pfetten mit wenigen Litzen des Netzes, der Torrahmen und der Korb als Pfosten, Arm und Brett; kleine Fenster, Hölzer, leichte Trennwände, Handläufe und Brüstungen entfallen."),
          T("Thermal and structure follow the body solids of this scale.", "Thermik und Tragwerk folgen den Körpern dieses Maßstabs.")],
}


def rep_decisions(s):
    """📝 The design decisions of the representation of a scale."""
    what = {50: ("EPS core and concrete skins of walls, floors and roofs, larch timbers, window linings, frames and sills, door frames, boards and furniture", "EPS-Kern und Betonschalen von Wänden, Decken und Dächern, Lärchenhölzer, Fensterauskleidungen, Rahmen und Fensterbänke, Türzargen, Dielen und Möbel"), 100: ("EPS core and concrete skins, larch timbers, panes, doors, fixed furniture", "EPS-Kern und Betonschalen, Lärchenhölzer, Scheiben, Türen, feste Einbauten"), 200: ("solid walls as poché, glazing, partitions and stairs", "massive Wände als Poché, Verglasung, Trennwände und Treppen"), 500: ("the two shifted volumes, large glazing, the stair core, veranda, pipes and net", "die zwei verschobenen Volumen, grosse Verglasung, Treppenkern, Veranda, Rohre und Netz")}[s]
    return {
        "silhouette": T(f"True orthographic views of the 1:{s} body: the side elevation from the east, the street front from the north and the roof plan, each shape the projection of one solid, painted from far to near. The top storey stands 4 m out over the forecourt; the seven sky-blue pipes arch over the court.", f"Wahre orthogonale Ansichten des Körpers 1:{s}: die Seitenansicht von Osten, die Strassenfront von Norden und die Dachaufsicht, jede Form die Projektion eines Körpers, von hinten nach vorn gemalt. Das oberste Geschoss steht 4 m über dem Vorplatz; die sieben himmelblauen Rohre wölben sich über das Sportfeld."),
        "retained": T(f"Retained at this scale: {what[0]}; the terrain with lawn, gravel strip, side path, forecourt and street edge.", f"In diesem Maßstab erhalten: {what[1]}; das Gelände mit Rasen, Kiesstreifen, Seitenweg, Vorplatz und Strassenrand."),
        "merged": T("Layers and parts below the smallest feature of the scale are merged into their carrier (see the decisions of the volume of this scale). The two windows of the stair light its half landings and therefore stand in the layout of two storeys each.", "Schichten und Teile unter dem Mindestmaß des Maßstabs sind in ihren Träger eingegangen (siehe die Entscheidungen des Volumens dieses Maßstabs). Die zwei Fenster der Treppe belichten ihre Zwischenpodeste und stehen darum im Layout von je zwei Geschossen."),
        "omitted": T("Parts wholly hidden behind one nearer part are not drawn; floor plans leave out the door leaves (drawn as swings) and everything more than half a metre below their floor except the stair; reinforcement, services and loose objects are never modelled.", "Teile, die ganz hinter einem näheren Teil liegen, werden nicht gezeichnet; Grundrisse lassen die Türblätter (als Aufschlag gezeichnet) und alles weg, was mehr als einen halben Meter unter ihrem Boden liegt, ausser der Treppe; Bewehrung, Haustechnik und lose Gegenstände sind nie modelliert."),
        "thinElements": T("The net is a typified mesh of 8 mm strands, drawn as hairlines; glass railings and guards are sheets at their true 16 to 20 mm; the pipes are drawn at their true 114 mm, the handrails at 42 mm.", "Das Netz ist eine typisierte Masche aus 8-mm-Litzen, als Haarlinien gezeichnet; Glasgeländer und Brüstungen sind Scheiben in wahren 16 bis 20 mm; die Rohre sind in wahren 114 mm gezeichnet, die Handläufe in 42 mm."),
        "hatching": T("Cut concrete skins are stippled, their EPS core cross-hatched, ground and timber lined in the plans and sections of 1:50 and 1:100; at 1:200 and 1:500 cut elements are a solid black poché. A stair flight is never hatched in a plan: it is drawn up to its break line, dashed above it.", "Geschnittene Betonschalen sind gepunktet, ihr EPS-Kern kreuzschraffiert, Erdreich und Holz liniert in den Grundrissen und Schnitten 1:50 und 1:100; bei 1:200 und 1:500 sind geschnittene Bauteile ein schwarzes Vollton-Poché. Ein Treppenlauf ist im Grundriss nie schraffiert: Er ist bis zu seiner Bruchlinie gezeichnet, darüber gestrichelt."),
        "styles": T("All storeys have one facade: light grey concrete with irregular upright larch timbers cast into it; the pipes and handrails sky blue, the outer stair galvanised steel, the court red EPDM; in an elevation a face that stands back is drawn in a thinner pen and a lower tone.", "Alle Geschosse haben eine Fassade: hellgrauer Beton mit eingegossenen, unregelmässigen stehenden Lärchenhölzern; Rohre und Handläufe himmelblau, die Aussentreppe verzinkter Stahl, das Sportfeld rotes EPDM; in einer Ansicht ist eine zurückliegende Fläche mit dünnerem Stift und tieferem Ton gezeichnet."),
        "overlays": T("Thermal overlays colour the facades by orientation, the glazing, the roofs, the soffit of the cantilever and the terrain; structural overlays show the bridge-wall cantilever with its hogging moment at the support.", "Thermik-Überlagerungen färben die Fassaden nach Himmelsrichtung, die Verglasung, die Dächer, die Untersicht der Auskragung und das Gelände; Statik-Überlagerungen zeigen die Brückenwand-Auskragung mit ihrem Stützmoment am Auflager."),
    }


def representation_of(parts, s):
    """🗺️ The representation of a scale: pens, hatches, the three standard views and the drawing set."""
    band = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}[s]
    return {"status": "authored", "denominator": s, "validRange": {"minDenominator": band[0], "maxDenominator": band[1]}, "pens": PENS[s],
            "hatches": [{"id": id, "title": T(en, de), "pattern": pat, "angleDeg": ang, "spacingMm": sp, "penMm": 0.1} for id, en, de, pat, ang, sp in HATCHES[s]],
            "geometry": {v: render(parts, v, s) for v in ("elevation", "front", "plan")}, "drawings": drawings_of(parts, s), "decisions": rep_decisions(s)}


def document():
    """📄 The whole asset document."""
    models = {s: build(s) for s in SCALES}
    mass = masses(models[50])
    daylight()
    need, (a, i) = demand(mass), shell.stiffness(PARAPET - SOFFIT)
    de = lambda v, n: f"{v:.{n}f}".replace(".", ",")
    tag = lambda id, en, de: {"id": id, "title": T(en, de)}
    total = round(sum(round(m[0], 1) for m in mass.values()), 1)
    asset = {
        "id": SLUG, "category": "houses", "title": T("Street House with Rooftop Court", "Stadthaus mit Dachsportfeld"),
        "summary": T(f"A three-storey single-family house of {net_area():.0f} m² on a 9 x 20 m footprint on a narrow street plot: the top storey is shifted 4 m towards the street and cantilevers over the forecourt, the front door and the garage door on two storey-high bridge walls, behind a fully glazed front and a loggia. One facade covers all three storeys: light grey concrete with thick, irregular upright larch timbers cast into it. Every wall, floor and roof is an EPS core between two thin concrete skins that carry the load; the few windows of the bridge walls are placed for desk, tub, stair, bed and loggia chair, none near the support. The ground floor holds entrance, garage and an open living, dining and kitchen wing to the garden, the first floor four children's rooms and a family room, the top floor guest room, study and the parents' suite behind the glass front; one dog-leg stair between two cross walls joins them. The flat roof is a basketball half-court of 15 x 9 m fenced by seven equal sky-blue pipe arches (CHS 114.3) that spring plumb from the parapets, rise 4 m over the court and carry a safety net; a light steel stair with glass guards and sky-blue handrails climbs to it from the roof terrace behind the top storey, and a larch veranda one step above the lawn follows the garden front and turns to the dining room. Modelled with its plot, side path, forecourt and street edge, floor plans, sections and elevations at four scales.", f"Ein dreigeschossiges Einfamilienhaus mit {net_area():.0f} m² auf 9 x 20 m Grundfläche auf einer schmalen Strassenparzelle: Das oberste Geschoss ist 4 m zur Strasse verschoben und kragt auf zwei geschosshohen Brückenwänden hinter einer vollverglasten Front und einer Loggia über Vorplatz, Haustür und Garagentor aus. Eine Fassade gilt für alle drei Geschosse: hellgrauer Beton mit dicken, unregelmässigen stehenden Lärchenhölzern, die in ihn eingegossen sind. Jede Wand, jede Decke und jedes Dach ist ein EPS-Kern zwischen zwei dünnen tragenden Betonschalen; die wenigen Fenster der Brückenwände sitzen für Schreibtisch, Wanne, Treppe, Bett und Loggiasessel, keines nahe dem Auflager. Das Erdgeschoss fasst Eingang, Garage und einen offenen Wohn-, Ess- und Küchenflügel zum Garten, das erste Obergeschoss vier Kinderzimmer und ein Familienzimmer, das oberste Geschoss Gästezimmer, Arbeitszimmer und die Elternsuite hinter der Glasfront; eine zweiläufige Treppe zwischen zwei Querwänden verbindet sie. Das Flachdach ist ein Basketball-Halbfeld von 15 x 9 m, eingefasst von sieben gleichen himmelblauen Rohrbögen (Rundrohr 114,3), die lotrecht aus den Attiken steigen, 4 m über das Spielfeld reichen und ein Schutznetz tragen; von der Dachterrasse hinter dem Obergeschoss steigt eine leichte Stahltreppe mit Glasbrüstungen und himmelblauen Handläufen hinauf, und eine Lärchenveranda eine Stufe über dem Rasen folgt der Gartenfront und biegt zum Esszimmer ab. Modelliert mit Parzelle, Seitenweg, Vorplatz und Strassenrand, Grundrissen, Schnitten und Ansichten in vier Maßstäben."),
        "tags": [tag("house", "house", "Haus"), tag("single-family", "single-family", "Einfamilienhaus"), tag("street-plot", "street plot", "Strassenparzelle"), tag("plain-site", "plain site", "ebenes Grundstück"), tag("cantilever", "cantilever", "Auskragung"), tag("bridge-wall", "bridge wall", "Brückenwand"), tag("flat-roof", "flat roof", "Flachdach"), tag("rooftop-court", "rooftop court", "Dachsportfeld"), tag("basketball", "basketball", "Basketball"), tag("curved-pipes", "curved pipes", "gebogene Rohre"), tag("loggia", "loggia", "Loggia"), tag("veranda", "veranda", "Veranda"), tag("garage", "garage", "Garage"), tag("triple-glazing", "triple glazing", "Dreifachverglasung")],
        "provenance": {"author": "Semio staffage house authors (02)", "method": "handcrafted", "created": "2026-12-10", "references": [{"id": id, "citation": c} for id, c in REFERENCES], "notes": T(f"Every number is a named parameter of the author scripts next to the candidate; rooms, openings and furniture are defined once in the plan, and the solids, the drawings and the layout block are derived from it. The dimensions are those of the site model, the house on its site plate of 40 x 17 m and {RF + FENCE_H - DATUM:.2f} m from the underside of the plate to the crown of the pipes; in the three standard views the terrain is drawn with the ground pen.", f"Jede Zahl ist ein benannter Parameter der Autorenskripte neben dem Kandidaten; Räume, Öffnungen und Möbel sind einmal im Plan definiert, und Körper, Zeichnungen und der Layout-Block sind daraus abgeleitet. Die Abmessungen sind jene des Geländemodells, des Hauses auf seiner Geländeplatte von 40 x 17 m und {f'{RF + FENCE_H - DATUM:.2f}'.replace('.', ',')} m von der Unterkante der Platte bis zum Scheitel der Rohre; in den drei Standardansichten ist das Gelände mit dem Geländestift gezeichnet.")},
        "dimensions": {"heightM": R(RF + FENCE_H - DATUM), "widthM": R(PLOT_X1 - PLOT_X0), "depthM": R(2 * PLOT_ZH), "massKg": total},
        "materials": [dict({"id": id, "title": T(en.format(**need), german.format(**need)), "emissivity": em, "solarAbsorptivity": ab, "densityKgM3": rho, "conductivityWmK": lam, "specificHeatJKgK": cp, "colour": colour, "source": "literature", "reference": ref}, **({"elasticModulusPa": e} if e else {}), **({"opacity": opacity} if opacity else {})) for id, en, german, em, ab, rho, lam, cp, e, ref, colour, opacity in MATERIALS],
        "rig": rig(mass), "anchors": anchors(),
        "representations": {str(s): representation_of(models[s], s) for s in SCALES},
        "symbols": [], "poses": poses(), "clips": clips(), "thermal": thermal_model(),
        "structure": {"gravityMS2": 9.81, "dynamics": "quasi-static", "supports": ["foundation-south", "foundation-north"], "assumptions": [
            T(f"Every wall, floor and roof is an EPS core between two 60 mm reinforced concrete skins that carry all loads, one light mesh Q188A in each. The top storey is a box of two storey-high bridge walls (each two skins 60 x 4050 mm with the parapet) tied by floor, soffit and roof; both skins of each run down through the storeys below to the strip foundations, so the box rests on them over 16 m and cantilevers 4 m over the forecourt. The cantilever bone carries the mass of everything beyond the north facade, uniformly along its 4 m, with the section of the four skins (A {a:.3f} m², I {i:.3f} m⁴, E 33 GPa, uncracked, windows neglected); it is clamped at its root, so the result shows the hogging moment over the support and the tip deflection by Euler-Bernoulli bending (shear of the deep walls is neglected). The moments at the support, {need['permanent'] / 1e3:.0f} kNm from self-weight and {need['imposed'] / 1e3:.0f} kNm from imposed loads, give {need['stress']} N/mm² in the extreme fibre and ask for {need['need']} cm² of B500B per wall: {need['bars']} bars of {need['diameter']} mm in the upper chord, half in each skin. Floors span two ways between side walls, end walls and the two cross walls of the stair; only floor and roof between the stair and the glass front span the 8.2 m from side to side and take bars of 10 mm at 100 mm in their lower skin. Every partition but the cross walls is a light stud wall that the floor carries.",
              f"Jede Wand, jede Decke und jedes Dach ist ein EPS-Kern zwischen zwei 60-mm-Stahlbetonschalen, die alle Lasten tragen, in jeder eine leichte Matte Q188A. Das oberste Geschoss ist ein Kasten aus zwei geschosshohen Brückenwänden (je zwei Schalen 60 x 4050 mm mit der Attika), die Boden, Untersicht und Dach verbinden; beide Schalen jeder Wand laufen durch die Geschosse darunter bis auf die Streifenfundamente, sodass der Kasten auf 16 m aufliegt und 4 m über den Vorplatz auskragt. Der Knochen der Auskragung trägt die Masse von allem jenseits der Nordfassade gleichmässig auf seinen 4 m, mit dem Querschnitt der vier Schalen (A {de(a, 3)} m², I {de(i, 3)} m⁴, E 33 GPa, ungerissen, Fenster vernachlässigt); er ist an seiner Wurzel eingespannt, sodass das Ergebnis das Stützmoment über dem Auflager und die Durchbiegung der Spitze nach Euler-Bernoulli zeigt (der Schub der hohen Wände ist vernachlässigt). Die Momente am Auflager, {need['permanent'] / 1e3:.0f} kNm aus Eigengewicht und {need['imposed'] / 1e3:.0f} kNm aus Nutzlasten, ergeben {de(need['stress'], 1)} N/mm² in der Randfaser und verlangen je Wand {de(need['need'], 1)} cm² B500B: {need['bars']} Stäbe {need['diameter']} mm im Obergurt, je zur Hälfte in jeder Schale. Die Decken spannen zweiachsig zwischen Seitenwänden, Stirnwänden und den zwei Querwänden der Treppe; nur Boden und Dach zwischen Treppe und Glasfront spannen die 8,2 m von Seite zu Seite und haben in ihrer unteren Schale Stäbe 10 mm im Abstand von 100 mm. Jede Trennwand ausser den Querwänden ist eine leichte Ständerwand, die die Decke trägt."),
            T("The house is a rigid block on its strip foundations; the soil pressure is represented by the strips of the two end walls 19.5 m apart (the south one fixed, the north one a roller). Imposed, snow and wind loads are line loads along the bones from the stated area loads times the loaded width; they are illustrative values guided by EN 1991, not a code verification.", "Das Haus ist ein starrer Block auf seinen Streifenfundamenten; die Sohlpressung ist durch die Streifen der zwei Stirnwände im Abstand von 19,5 m dargestellt (der südliche eingespannt, der nördliche ein Rollenlager). Nutz-, Schnee- und Windlasten sind Linienlasten entlang der Knochen aus den genannten Flächenlasten mal Lastbreite; es sind beispielhafte Werte nach dem Vorbild der EN 1991, kein Normnachweis."),
        ], "clinical": False},
        "volumes": {str(s): volume_of(models[s], s, mass) for s in SCALES},
        "presentation": {"defaultPose": "self-weight", "defaultClip": "sun-and-shade", "defaultScale": 100},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "building": {
            "site": {"terrain": "plain", "access": "street", "slopePercent": 0, "terrainSolids": [p.id for p in models[50] if p.cls == "terrain"]},
            "storeys": [{"id": id, "title": T(*STOREY_TITLE[id]), "floorLevelM": f, "heightM": clear(id), "belowGrade": False, "layout": layout(id)} for id, f in LEVEL.items()],
            "stairs": stairs(),
            "cantilevers": [{"id": "street-cantilever", "storey": SF, "spanM": SHIFT, "structure": "bridge-wall", "roof": "court"}],
            "pipes": [{"id": "court-pipes", "role": "court-fence", "colour": T("sky blue", "Himmelblau"), "ral": "RAL 5015", "outerDiameterM": PIPE_D}],
            "features": ["veranda", "loggia", "rooftop-court"],
            "court": {"sport": "basketball", "lengthM": COURT_X1 - COURT_X0, "widthM": 2 * ZH, "fenceHeightM": FENCE_H},
            "grossFloorAreaM2": 540,
        },
        "completion": "authored",
    }
    return {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}, models, mass


if __name__ == "__main__":
    doc, models, mass = document()
    doc["asset"]["structure"]["assumptions"].append(stability.note(SLUG))
    shear.set_note(doc, "street-court-house")
    ties.set_ties(doc, "street-court-house")
    visible.keep_visible(doc)
    with open(os.path.join(HERE, "🔣️.json"), "w", encoding="utf-8") as f:
        json.dump(doc, f, ensure_ascii=False, separators=(",", ":"))
    for s in SCALES:
        rep = doc["asset"]["representations"][str(s)]
        vol = doc["asset"]["volumes"][str(s)]
        print(f"1:{s} body {len(vol['body'])} thermal {len(vol['thermal'])} structure {len(vol['structure'])} shapes {[len(rep['geometry'][v]) for v in ('elevation', 'front', 'plan')]} drawings {len(rep['drawings'])}")
    for b, (kg, cx, cy) in mass.items():
        print(f"mass {b}: {kg:.0f} kg at x {cx:.2f} y {cy:.2f}")
    print("cantilever", {k: round(v, 1) for k, v in demand(mass).items()})
    print("daylight", {f"{s}/{r}": v for (s, r), v in daylight().items() if v})
    print("net area", net_area(), "bytes", os.path.getsize(os.path.join(HERE, "🔣️.json")))
