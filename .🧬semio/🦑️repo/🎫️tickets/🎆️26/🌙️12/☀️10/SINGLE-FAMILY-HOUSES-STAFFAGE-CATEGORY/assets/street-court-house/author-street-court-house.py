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

SLUG = "street-court-house"
HATCHES = {
    50: [("concrete", "Reinforced concrete", "Stahlbeton", "stipple", 0, 1.0), ("insulation", "Insulation", "Dämmung", "cross", 45, 1.2), ("soil", "Ground", "Erdreich", "lines", 45, 1.6), ("timber", "Timber", "Holz", "lines", 0, 0.8)],
    100: [("concrete", "Reinforced concrete", "Stahlbeton", "stipple", 0, 0.8), ("insulation", "Insulation", "Dämmung", "cross", 45, 0.9), ("soil", "Ground", "Erdreich", "lines", 45, 1.2), ("timber", "Timber", "Holz", "lines", 0, 0.6)],
    200: [], 500: [],
}


MATERIALS = [
    ("concrete", "Reinforced concrete C30/37", "Stahlbeton C30/37", 0.9, 0.6, 2500, 2.3, 1000, 33e9, "en-1992-1-1", "#b9b7b0", None),
    ("mineral-wool", "Mineral wool 035", "Mineralwolle 035", 0.9, 0.5, 100, 0.035, 840, None, "en-iso-10456", "#e6d28a", None),
    ("xps", "Extruded polystyrene under the raft", "XPS unter der Bodenplatte", 0.9, 0.5, 35, 0.036, 1450, None, "en-iso-10456", "#e6d28a", None),
    ("render", "White mineral render on a carrier board, ventilated", "Weisser mineralischer Putz auf Trägerplatte, hinterlüftet", 0.9, 0.3, 1800, 0.8, 1000, None, "en-iso-10456", "#efece4", None),
    ("larch", "Larch: facade boards of the top storey, decking and substructure", "Lärche: Fassadenschalung des obersten Geschosses, Dielen und Unterkonstruktion", 0.9, 0.6, 590, 0.13, 1600, 11e9, "en-338", "#c08a56", None),
    ("glass", "Triple glazing 4-16-4-16-4, argon, low-e", "Dreifachverglasung 4-16-4-16-4, Argon, Low-E", 0.84, 0.15, 640, 0.03, 750, 70e9, "en-iso-10077-1", "#9fc3cc", 0.35),
    ("rail-glass", "Laminated safety glass of railings, guards and the backboard", "Verbundsicherheitsglas der Geländer, Brüstungen und des Korbbretts", 0.84, 0.1, 2500, 1.0, 750, 70e9, "en-iso-10456", "#b5d6d8", 0.25),
    ("frame", "Anthracite aluminium: thermally broken frames, sills, reveal linings and the garage door", "Aluminium anthrazit: thermisch getrennte Rahmen, Fensterbänke, Leibungsbleche und Garagentor", 0.85, 0.7, 2700, 160, 880, 70e9, "en-iso-10077-1", "#3a3f43", None),
    ("coping", "Aluminium copings of the parapets", "Attikaabdeckungen aus Aluminium", 0.8, 0.4, 2700, 160, 880, 70e9, "en-iso-10456", "#a7abad", None),
    ("door", "Front door, oak", "Haustür, Eiche", 0.9, 0.6, 450, 0.13, 1600, None, "en-iso-10456", "#b88a5b", None),
    ("door-white", "Interior door leaves and frames, white", "Innentürblätter und Zargen, weiss", 0.9, 0.3, 450, 0.13, 1600, None, "en-iso-10456", "#f1efe9", None),
    ("screed", "Cement screed on impact-sound insulation with the floor finish", "Zementestrich auf Trittschalldämmung mit Bodenbelag", 0.9, 0.6, 1400, 1.4, 1000, None, "en-iso-10456", "#c9b694", None),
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
    ("en-1992-1-1", "EN 1992-1-1:2004 Eurocode 2, Part 1-1: C30/37, E_cm 33 GPa; deflection limit span/250 under quasi-permanent loads (7.4.1); deep beams (5.3.1, 9.7)."),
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
    ("cantilever-soffit", "Floor of the cantilever: exposed soffit and loggia deck", "Boden der Auskragung: freie Untersicht und Loggiaboden", "surface", "horizontal-plate-down", 0.05, "soffit", 0.0),
    ("terrain", "Terrain: lawn, paving and street", "Gelände: Rasen, Belag und Strasse", "surface", "horizontal-plate-up", 0.9, None, 0.7),
    ("heat-pump", "Air-to-water heat pump, outdoor unit on the roof", "Luft-Wasser-Wärmepumpe, Aussengerät auf dem Dach", "surface", "vertical-plate", 0.8, None, 0.8),
]
LAYERS = {
    "walls": [("core", "Concrete wall 200 mm", "Betonwand 200 mm", "masonry", "concrete", 0.20, 0.087, 500000), ("insulation", "Mineral wool 160 mm", "Mineralwolle 160 mm", "insulation", "mineral-wool", 0.16, 4.571, 13440), ("cladding", "Facade skin 40 mm", "Fassadenhaut 40 mm", "shell", "render", 0.04, 0.05, 72000)],
    "roof": [("roof-slab", "Concrete slab 250 mm", "Betondecke 250 mm", "masonry", "concrete", 0.25, 0.109, 625000), ("roof-insulation", "Insulation 160 mm", "Dämmung 160 mm", "insulation", "mineral-wool", 0.16, 4.571, 13440), ("roof-surface", "Sports surface or pavers 40 mm", "Sportbelag oder Platten 40 mm", "shell", "court-surface", 0.04, 0.16, 72000)],
    "soffit": [("soffit-slab", "Concrete slab 250 mm", "Betondecke 250 mm", "masonry", "concrete", 0.25, 0.109, 625000), ("soffit-insulation", "Mineral wool 160 mm", "Mineralwolle 160 mm", "insulation", "mineral-wool", 0.16, 4.571, 13440), ("soffit-cladding", "Outer lining: soffit panel 40 mm, larch deck of the loggia", "Äussere Bekleidung: Untersichtsplatte 40 mm, Lärchendeck der Loggia", "shell", "render", 0.04, 0.05, 72000)],
    "glass": [("glass-unit", "Triple glazing unit 48 mm", "Dreifachglas 48 mm", "glass", "glass", 0.05, 1.5, 30000)],
}


AREAS = {"wall-north": 78, "wall-south": 84, "wall-east": 205, "wall-west": 204, "glazing": 150, "roof": 200, "cantilever-soffit": 47, "terrain": 510, "heat-pump": 3.6}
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
    wall_section = {"areaM2": R(2 * T_CORE * depth), "secondMomentM4": R(2 * T_CORE * depth ** 3 / 12), "extremeFibreM": R(depth / 2), "material": "concrete", "title": T("Two storey-high bridge walls 200 x 4050 mm", "Zwei geschosshohe Brückenwände 200 x 4050 mm")}
    return {"kind": "structural", "root": "site", "bones": [
        bone("site", None, "Site (fixed root: plot, terrain and street edge)", "Grundstück (feste Wurzel: Parzelle, Gelände und Strassenrand)", 18.0),
        bone("house", "site", "House on its raft foundation", "Haus auf seiner Bodenplatte", 20.0),
        bone("cantilever", "house", "Cantilever of the top storey: two bridge walls with floor and roof slab", "Auskragung des obersten Geschosses: zwei Brückenwände mit Boden- und Dachplatte", SHIFT, section=wall_section, uniform=True),
        bone("court-fence", "house", "Court fence: seven curved pipes, purlins and net", "Platzzaun: sieben gebogene Rohre, Pfetten und Netz", 15.0, uniform=True),
        bone("sliding-door", "house", "Sliding glass door of the dining room", "Glasschiebetür des Esszimmers", 1.7, joint={"type": "prismatic", "axisDeg": 0, "minM": -SLIDE_TRAVEL, "maxM": 0}),
    ]}


def anchors():
    """📍 The supports under the raft and the load points."""
    hx = ORG["house"][0]
    return [
        {"id": "foundation-south", "bone": "house", "x": R(-9.5 - hx), "y": XPS_BOTTOM, "z": 0, "kind": "support", "title": T("Raft foundation, south strip resultant (fixed laterally and against rotation)", "Bodenplatte, Resultierende des Südstreifens (seitlich und drehfest eingespannt)"), "support": "fixed", "footprintLengthM": 0.6, "footprintWidthM": 8.6},
        {"id": "foundation-north", "bone": "house", "x": R(9.5 - hx), "y": XPS_BOTTOM, "z": 0, "kind": "support", "title": T("Raft foundation, north strip resultant (roller)", "Bodenplatte, Resultierende des Nordstreifens (Rollenlager)"), "support": "roller", "normalDeg": 90, "footprintLengthM": 0.6, "footprintWidthM": 8.6},
        {"id": "cantilever-tip", "bone": "cantilever", "x": SHIFT, "y": 0, "z": 0, "kind": "load", "title": T("Tip of the cantilever", "Spitze der Auskragung")},
        {"id": "court-centre", "bone": "court-fence", "x": 7.5, "y": R(RF - PARAPET), "z": 0, "kind": "load", "title": T("Centre of the court", "Mitte des Sportfelds")},
    ]


def thermal_model():
    """🌡️ The thermal model: conditioned envelope regions with their layers, passive terrain and the heat pump with its nameplate."""
    regions = []
    for id, en, de, kind, shape, sky, layers, sun in REGIONS:
        r = {"id": id, "title": T(en, de), "kind": kind, "model": "conditioned" if layers else "passive", "material": {"walls": "render", "glass": "glass", "roof": "court-surface", "soffit": "larch", None: "lawn" if id == "terrain" else "casing"}[layers], "areaM2": AREAS[id], "characteristicLengthM": {"terrain": 17.0, "heat-pump": 0.95, "roof": 9.0, "cantilever-soffit": 4.0, "glazing": 2.4}.get(id, 9.8), "geometry": shape, "skyViewFactor": sky,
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
            T("Envelope regions are conditioned elements with an interior at 21 degC: walls U about 0.21 W/(m²K) (R_si 0.13 + 0.087 + 4.571 + 0.05 + R_se 0.04), roofs U about 0.20, the cantilever floor U about 0.20, triple glazing U about 0.6 W/(m²K) (R 1.5 plus surface films). Engineering estimates in the sense of EN ISO 6946, not an energy certificate.", "Hüllflächen sind konditionierte Bauteile mit 21 °C Innenraum: Wände U etwa 0,21 W/(m²K) (R_si 0,13 + 0,087 + 4,571 + 0,05 + R_se 0,04), Dächer U etwa 0,20, der Boden der Auskragung U etwa 0,20, Dreifachverglasung U etwa 0,6 W/(m²K) (R 1,5 plus Übergangswiderstände). Ingenieurschätzungen im Sinn der EN ISO 6946, kein Energieausweis."),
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
    for side, z0, z1 in (("east", -ZH + T_CLAD + T_INS, -ZI), ("west", ZI, ZH - T_CLAD - T_INS)):
        structure.append(own(box(f"joint-cantilever-root-{side}", X_FRONT - 0.1 - k, X_FRONT + 0.1 + k, SOFFIT + 0.2, PARAPET - 0.05, z0, z1, axis="x", bone="cantilever", tone=0.2), member="cantilever", part="joint"))
    for name, x in (("south", -9.5), ("north", 9.5)):
        structure.append(own(box(f"support-foundation-{name}", x - 0.3 - k, x + 0.3 + k, XPS_BOTTOM, RAFT_BOTTOM + 0.1, -4.3, 4.3, axis="y", tone=0.62), member="house", part="support", anchor=f"foundation-{name}"))
    r = {50: 0.2, 100: 0.25, 200: 0.3, 500: 0.4}[s]
    for b in ("house", "cantilever"):
        kg, cx, cy = mass[b]
        ox, oy = ORG[b]
        structure.append({"id": f"mass-{b}", "kind": "ellipsoid", "bone": b, "material": "concrete", "role": "detail", "tone": 0.4, "radii": [r, r, r], "transform": {"translation": [R(cx - ox), R(cy - oy), 0]}, "member": b, "part": "mass"})
    return {"status": "authored", "denominator": s, "body": body, "thermal": thermal, "structure": structure, "decisions": VOLUME_DECISIONS[s]}


VOLUME_DECISIONS = {
    50: [T("Body for a 7.5 mm feature: every exterior wall is three layers (200 mm concrete, 160 mm mineral wool, 40 mm facade skin), each side wall of the top storey one solid per layer from the rear to the tip of the cantilever, the row of tiny windows one filling repeated eleven times; every window has its reveal lining, frame, pane and sill, every interior door its frame and leaf; partitions are what the rooms of the layout leave over; the dog-leg stair has its spine wall, guard, pipe handrails on brackets and a cupboard under its upper flight, the outer stair to the court is steel: grating treads between flat stringers, a landing on two posts, glass guards and handrails; two service shafts stand stacked in the east wet rooms; furniture and sanitary ware stand where the plans draw them; parapets carry copings, the terrace, the roof beside the court and the loggia glass railings; the veranda is boards on joists (one board and one joist repeated); the seven curved pipes (one arch repeated) stand on bolted base plates and carry three purlins and the net as a typified mesh of 8 mm strands at 0.6 m (the hoops of one bay repeated from bay to bay); the lines of the court are painted; the net ends in bottom rails on the parapets and the court floor and has a framed gate with its leaf in the south gable.", "Körper für 7,5 mm Mindestmaß: Jede Aussenwand hat drei Schichten (200 mm Beton, 160 mm Mineralwolle, 40 mm Fassadenhaut), jede Seitenwand des obersten Geschosses ist je Schicht ein Körper von hinten bis zur Spitze der Auskragung, die Reihe der kleinen Fenster eine elfmal wiederholte Füllung; jedes Fenster hat Leibungsblech, Rahmen, Scheibe und Fensterbank, jede Innentür Zarge und Blatt; Trennwände sind, was die Räume des Layouts übrig lassen; die zweiläufige Treppe hat Wange, Brüstung, Rohrhandläufe auf Konsolen und einen Schrank unter ihrem oberen Lauf, die Aussentreppe zum Sportfeld ist aus Stahl: Gitterroststufen zwischen Flachstahlwangen, ein Podest auf zwei Stützen, Glasbrüstungen und Handläufe; zwei Installationsschächte stehen gestapelt in den östlichen Nassräumen; Möbel und Sanitär stehen, wo die Grundrisse sie zeichnen; Attiken tragen Abdeckungen, Terrasse, Dach neben dem Sportfeld und Loggia Glasgeländer; die Veranda besteht aus Dielen auf Lagerhölzern (eine Diele und ein Lagerholz wiederholt); die sieben gebogenen Rohre (ein Bogen wiederholt) stehen auf verschraubten Fussplatten und tragen drei Pfetten und das Netz als typisierte Masche aus 8-mm-Litzen im Abstand von 0,6 m (die Reifen eines Feldes von Feld zu Feld wiederholt); die Linien des Spielfelds sind aufgemalt; das Netz endet in Fussrohren auf den Attiken und dem Spielfeldboden und hat im Südgiebel ein gerahmtes Tor mit Flügel."),
         T("Thermal: the envelope regions are the body layers themselves, nested per layer; structure: the concrete walls, slabs and stairs, the pipes, the two bridge-wall joints at the root of the cantilever and the two strips of the raft as supports.", "Thermisch: Die Hüllregionen sind die Körperschichten selbst, je Schicht verschachtelt; Tragwerk: die Betonwände, Decken und Treppen, die Rohre, die beiden Brückenwandgelenke an der Wurzel der Auskragung und die zwei Streifen der Bodenplatte als Auflager.")],
    100: [T("Body for a 15 mm feature: walls as structural wall plus one insulated skin in the material one sees, windows as a pane in their reveal, doors with frame and leaf, fixed furniture only, the veranda as one deck, the outer stair with treads and stringers, the net as strands at 1.2 m between its bottom rails, the gate with frame and leaf, the hoop as post, arm and board; pipes, handrails and strands keep their true diameter.", "Körper für 15 mm Mindestmaß: Wände als Tragwand plus eine gedämmte Haut im sichtbaren Material, Fenster als Scheibe in ihrer Leibung, Türen mit Zarge und Blatt, nur feste Einbauten, die Veranda als ein Deck, die Aussentreppe mit Stufen und Wangen, das Netz als Litzen im Abstand von 1,2 m zwischen seinen Fussrohren, das Tor mit Rahmen und Flügel, der Korb als Pfosten, Arm und Brett; Rohre, Handläufe und Litzen behalten ihren wahren Durchmesser."),
          T("Thermal and structure follow the body solids of this scale; the wall regions are two shells each.", "Thermik und Tragwerk folgen den Körpern dieses Maßstabs; die Wandregionen sind je zwei Schalen.")],
    200: [T("Body for a 30 mm feature: solid 400 mm walls in the colour of their skin with recessed panes, slabs with their finishes, all partitions with door openings, the stairs with their handrails, the veranda as one deck, each flight of the outer stair as one stepped prism, pipes, purlins and bottom rails with the net as strands at 2.4 m, the gate frame, the hoop as post, arm and board; furniture, frames, sills and copings are left out.", "Körper für 30 mm Mindestmaß: massive Wände von 400 mm in der Farbe ihrer Haut mit zurückgesetzten Scheiben, Decken mit ihren Belägen, alle Trennwände mit Türöffnungen, die Treppen mit ihren Handläufen, die Veranda als ein Deck, jeder Lauf der Aussentreppe als ein gestuftes Prisma, Rohre, Pfetten und Fussrohre mit dem Netz als Litzen im Abstand von 2,4 m, der Torrahmen, der Korb als Pfosten, Arm und Brett; Möbel, Rahmen, Fensterbänke und Attikaabdeckungen entfallen."),
          T("Thermal and structure follow the body solids of this scale.", "Thermik und Tragwerk folgen den Körpern dieses Maßstabs.")],
    500: [T("Body for a 75 mm feature: the massing of the two shifted volumes as wall shells with the large openings as recessed glass, slabs, the concrete cross walls of the stair core, the stair flights, the veranda as one plate, the seven pipes, three purlins and the bottom rails with a few strands of the net, the gate frame and the hoop as post, arm and board; tiny windows, light partitions, handrails and guards are left out.", "Körper für 75 mm Mindestmaß: die Masse der zwei verschobenen Volumen als Wandschalen mit den grossen Öffnungen als zurückgesetztes Glas, Decken, die Betonquerwände des Treppenkerns, die Treppenläufe, die Veranda als eine Platte, die sieben Rohre, drei Pfetten und die Fussrohre mit wenigen Litzen des Netzes, der Torrahmen und der Korb als Pfosten, Arm und Brett; kleine Fenster, leichte Trennwände, Handläufe und Brüstungen entfallen."),
          T("Thermal and structure follow the body solids of this scale.", "Thermik und Tragwerk folgen den Körpern dieses Maßstabs.")],
}


def rep_decisions(s):
    """📝 The design decisions of the representation of a scale."""
    what = {50: ("every layer of the walls, window linings, frames and sills, door frames, boards and furniture", "jede Wandschicht, Leibungsbleche, Rahmen und Fensterbänke, Türzargen, Dielen und Möbel"), 100: ("structural wall and insulated skin, panes, doors, fixed furniture", "Tragwand und gedämmte Haut, Scheiben, Türen, feste Einbauten"), 200: ("solid walls as poché, glazing, partitions and stairs", "massive Wände als Poché, Verglasung, Trennwände und Treppen"), 500: ("the two shifted volumes, large glazing, the stair core, veranda, pipes and net", "die zwei verschobenen Volumen, grosse Verglasung, Treppenkern, Veranda, Rohre und Netz")}[s]
    return {
        "silhouette": T(f"True orthographic views of the 1:{s} body: the side elevation from the east, the street front from the north and the roof plan, each shape the projection of one solid, painted from far to near. The top storey stands 4 m out over the forecourt; the seven sky-blue pipes arch over the court.", f"Wahre orthogonale Ansichten des Körpers 1:{s}: die Seitenansicht von Osten, die Strassenfront von Norden und die Dachaufsicht, jede Form die Projektion eines Körpers, von hinten nach vorn gemalt. Das oberste Geschoss steht 4 m über dem Vorplatz; die sieben himmelblauen Rohre wölben sich über das Sportfeld."),
        "retained": T(f"Retained at this scale: {what[0]}; the terrain with lawn, gravel strip, side path, forecourt and street edge.", f"In diesem Maßstab erhalten: {what[1]}; das Gelände mit Rasen, Kiesstreifen, Seitenweg, Vorplatz und Strassenrand."),
        "merged": T("Layers and parts below the smallest feature of the scale are merged into their carrier (see the decisions of the volume of this scale). Five panes have no opening in the layout because no room lies behind them: the window of the stair lights the half landing between ground and first floor, the first two tiny windows of the west bridge wall light the stair well, and the last tiny window of each bridge wall opens the side of the loggia, outside to outside.", "Schichten und Teile unter dem Mindestmaß des Maßstabs sind in ihren Träger eingegangen (siehe die Entscheidungen des Volumens dieses Maßstabs). Fünf Scheiben haben keine Öffnung im Layout, weil kein Raum dahinter liegt: Das Treppenfenster belichtet das Zwischenpodest zwischen Erd- und Obergeschoss, die ersten zwei kleinen Fenster der westlichen Brückenwand belichten das Treppenauge, und das letzte kleine Fenster jeder Brückenwand öffnet die Seite der Loggia von aussen nach aussen."),
        "omitted": T("Parts wholly hidden behind one nearer part are not drawn; floor plans leave out the door leaves (drawn as swings) and everything more than half a metre below their floor except the stair; reinforcement, services and loose objects are never modelled.", "Teile, die ganz hinter einem näheren Teil liegen, werden nicht gezeichnet; Grundrisse lassen die Türblätter (als Aufschlag gezeichnet) und alles weg, was mehr als einen halben Meter unter ihrem Boden liegt, ausser der Treppe; Bewehrung, Haustechnik und lose Gegenstände sind nie modelliert."),
        "thinElements": T("The net is a typified mesh of 8 mm strands, drawn as hairlines; glass railings and guards are sheets at their true 16 to 20 mm; the pipes are drawn at their true 114 mm, the handrails at 42 mm.", "Das Netz ist eine typisierte Masche aus 8-mm-Litzen, als Haarlinien gezeichnet; Glasgeländer und Brüstungen sind Scheiben in wahren 16 bis 20 mm; die Rohre sind in wahren 114 mm gezeichnet, die Handläufe in 42 mm."),
        "hatching": T("Cut concrete is stippled, insulation cross-hatched, ground and timber lined in the plans and sections of 1:50 and 1:100; at 1:200 and 1:500 cut elements are a solid black poché. A stair flight is never hatched in a plan: it is drawn up to its break line, dashed above it.", "Geschnittener Beton ist gepunktet, Dämmung kreuzschraffiert, Erdreich und Holz liniert in den Grundrissen und Schnitten 1:50 und 1:100; bei 1:200 und 1:500 sind geschnittene Bauteile ein schwarzes Vollton-Poché. Ein Treppenlauf ist im Grundriss nie schraffiert: Er ist bis zu seiner Bruchlinie gezeichnet, darüber gestrichelt."),
        "styles": T("The lower volume is white render, the cantilevered top storey larch boards, the pipes and handrails sky blue, the outer stair galvanised steel, the court red EPDM; in an elevation a face that stands back is drawn in a thinner pen and a lower tone.", "Das untere Volumen ist weisser Putz, das auskragende Obergeschoss Lärchenschalung, Rohre und Handläufe himmelblau, die Aussentreppe verzinkter Stahl, das Sportfeld rotes EPDM; in einer Ansicht ist eine zurückliegende Fläche mit dünnerem Stift und tieferem Ton gezeichnet."),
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
    tag = lambda id, en, de: {"id": id, "title": T(en, de)}
    total = round(sum(round(m[0], 1) for m in mass.values()), 1)
    asset = {
        "id": SLUG, "category": "houses", "title": T("Street House with Rooftop Court", "Stadthaus mit Dachsportfeld"),
        "summary": T(f"A three-storey single-family house of {net_area():.0f} m² on a 9 x 20 m footprint on a narrow street plot: two storeys in white render carry a larch-clad top storey that is shifted 4 m towards the street and cantilevers over the forecourt, the front door and the garage door as two storey-high concrete bridge walls with a row of tiny windows, a fully glazed front and a loggia. The ground floor holds entrance, garage and an open living, dining and kitchen wing to the garden, the first floor four children's rooms and a family room, the top floor guest room, study and the parents' suite behind the glass front; one dog-leg stair between two concrete cross walls joins them. The flat roof is a basketball half-court of 15 x 9 m fenced by seven curved sky-blue pipes (CHS 114.3) that arch 4 m high and carry a safety net; a light steel stair with glass guards and sky-blue handrails climbs to it from the roof terrace behind the top storey, and a larch veranda one step above the lawn follows the garden front and turns to the dining room. Modelled with its plot, side path, forecourt and street edge, floor plans, sections and elevations at four scales.", f"Ein dreigeschossiges Einfamilienhaus mit {net_area():.0f} m² auf 9 x 20 m Grundfläche auf einer schmalen Strassenparzelle: Zwei weiss verputzte Geschosse tragen ein mit Lärche verschaltes Obergeschoss, das 4 m zur Strasse verschoben ist und als zwei geschosshohe Beton-Brückenwände mit einer Reihe kleiner Fenster, einer vollverglasten Front und einer Loggia über Vorplatz, Haustür und Garagentor auskragt. Das Erdgeschoss fasst Eingang, Garage und einen offenen Wohn-, Ess- und Küchenflügel zum Garten, das erste Obergeschoss vier Kinderzimmer und ein Familienzimmer, das oberste Geschoss Gästezimmer, Arbeitszimmer und die Elternsuite hinter der Glasfront; eine zweiläufige Treppe zwischen zwei Betonquerwänden verbindet sie. Das Flachdach ist ein Basketball-Halbfeld von 15 x 9 m, eingefasst von sieben gebogenen himmelblauen Rohren (Rundrohr 114,3), die sich 4 m hoch wölben und ein Schutznetz tragen; von der Dachterrasse hinter dem Obergeschoss steigt eine leichte Stahltreppe mit Glasbrüstungen und himmelblauen Handläufen hinauf, und eine Lärchenveranda eine Stufe über dem Rasen folgt der Gartenfront und biegt zum Esszimmer ab. Modelliert mit Parzelle, Seitenweg, Vorplatz und Strassenrand, Grundrissen, Schnitten und Ansichten in vier Maßstäben."),
        "tags": [tag("house", "house", "Haus"), tag("single-family", "single-family", "Einfamilienhaus"), tag("street-plot", "street plot", "Strassenparzelle"), tag("plain-site", "plain site", "ebenes Grundstück"), tag("cantilever", "cantilever", "Auskragung"), tag("bridge-wall", "bridge wall", "Brückenwand"), tag("flat-roof", "flat roof", "Flachdach"), tag("rooftop-court", "rooftop court", "Dachsportfeld"), tag("basketball", "basketball", "Basketball"), tag("curved-pipes", "curved pipes", "gebogene Rohre"), tag("loggia", "loggia", "Loggia"), tag("veranda", "veranda", "Veranda"), tag("garage", "garage", "Garage"), tag("triple-glazing", "triple glazing", "Dreifachverglasung")],
        "provenance": {"author": "Semio staffage house authors (02)", "method": "handcrafted", "created": "2026-12-10", "references": [{"id": id, "citation": c} for id, c in REFERENCES], "notes": T("Every number is a named parameter of the author scripts next to the candidate; rooms, openings and furniture are defined once in the plan, and the solids, the drawings and the layout block are derived from it. The dimensions are those of the site model, the house on its site plate of 40 x 17 m and 14.55 m from the underside of the plate to the crown of the pipes; in the three standard views the terrain is drawn with the ground pen.", "Jede Zahl ist ein benannter Parameter der Autorenskripte neben dem Kandidaten; Räume, Öffnungen und Möbel sind einmal im Plan definiert, und Körper, Zeichnungen und der Layout-Block sind daraus abgeleitet. Die Abmessungen sind jene des Geländemodells, des Hauses auf seiner Geländeplatte von 40 x 17 m und 14,55 m von der Unterkante der Platte bis zum Scheitel der Rohre; in den drei Standardansichten ist das Gelände mit dem Geländestift gezeichnet.")},
        "dimensions": {"heightM": R(RF + FENCE_H - DATUM), "widthM": R(PLOT_X1 - PLOT_X0), "depthM": R(2 * PLOT_ZH), "massKg": total},
        "materials": [dict({"id": id, "title": T(en, de), "emissivity": em, "solarAbsorptivity": ab, "densityKgM3": rho, "conductivityWmK": lam, "specificHeatJKgK": cp, "colour": colour, "source": "literature", "reference": ref}, **({"elasticModulusPa": e} if e else {}), **({"opacity": opacity} if opacity else {})) for id, en, de, em, ab, rho, lam, cp, e, ref, colour, opacity in MATERIALS],
        "rig": rig(mass), "anchors": anchors(),
        "representations": {str(s): representation_of(models[s], s) for s in SCALES},
        "symbols": [], "poses": poses(), "clips": clips(), "thermal": thermal_model(),
        "structure": {"gravityMS2": 9.81, "dynamics": "quasi-static", "supports": ["foundation-south", "foundation-north"], "assumptions": [
            T("The top storey is a box of two storey-high reinforced concrete bridge walls (200 mm, 4.05 m deep with the parapet) tied by the floor and roof slabs; it rests on the side walls of the lower volume over 16 m and cantilevers 4 m over the forecourt. The 250 mm floor slabs are post-tensioned and span 8.2 m from side wall to side wall, with the two concrete cross walls of the stair core as intermediate supports on every storey; every other partition is a light stud wall that the slab carries, so no wall above an open room needs a beam. The cantilever bone carries the mass of everything beyond the north facade, uniformly along its 4 m, with the section of the two walls (A 1.62 m², I 2.214 m⁴, E 33 GPa); it is clamped at its root, so the result shows the hogging moment over the support and the tip deflection by Euler-Bernoulli bending (shear deformation of the deep wall is neglected and would roughly double the tiny value).", "Das oberste Geschoss ist ein Kasten aus zwei geschosshohen Stahlbeton-Brückenwänden (200 mm, mit Attika 4,05 m hoch), die Boden- und Dachplatte verbinden; es liegt auf 16 m auf den Seitenwänden des unteren Volumens und kragt 4 m über den Vorplatz aus. Die 250 mm starken Decken sind vorgespannt und spannen 8,2 m von Seitenwand zu Seitenwand, mit den zwei Betonquerwänden des Treppenkerns als Zwischenauflager in jedem Geschoss; jede andere Trennwand ist eine leichte Ständerwand, die die Decke trägt, sodass keine Wand über einem offenen Raum einen Träger braucht. Der Knochen der Auskragung trägt die Masse von allem jenseits der Nordfassade gleichmässig auf seinen 4 m, mit dem Querschnitt der zwei Wände (A 1,62 m², I 2,214 m⁴, E 33 GPa); er ist an seiner Wurzel eingespannt, sodass das Ergebnis das Stützmoment über dem Auflager und die Durchbiegung der Spitze nach Euler-Bernoulli zeigt (die Schubverformung der hohen Wand ist vernachlässigt und würde den winzigen Wert etwa verdoppeln)."),
            T("The house is a rigid block on its raft; the raft pressure is represented by two strip resultants 19 m apart (the south one fixed, the north one a roller). Imposed, snow and wind loads are line loads along the bones from the stated area loads times the loaded width; they are illustrative values guided by EN 1991, not a code verification.", "Das Haus ist ein starrer Block auf seiner Bodenplatte; die Sohlpressung ist durch zwei Streifenresultierende im Abstand von 19 m dargestellt (die südliche eingespannt, die nördliche ein Rollenlager). Nutz-, Schnee- und Windlasten sind Linienlasten entlang der Knochen aus den genannten Flächenlasten mal Lastbreite; es sind beispielhafte Werte nach dem Vorbild der EN 1991, kein Normnachweis."),
        ], "clinical": False},
        "volumes": {str(s): volume_of(models[s], s, mass) for s in SCALES},
        "presentation": {"defaultPose": "self-weight", "defaultClip": "sun-and-shade", "defaultScale": 100},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "building": {
            "site": {"terrain": "plain", "access": "street", "slopePercent": 0, "terrainSolids": [p.id for p in models[50] if p.cls == "terrain"]},
            "storeys": [{"id": id, "title": T(*STOREY_TITLE[id]), "floorLevelM": f, "heightM": CLEAR, "belowGrade": False, "layout": layout(id)} for id, f in LEVEL.items()],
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
    with open(os.path.join(HERE, "🔣️.json"), "w", encoding="utf-8") as f:
        json.dump(doc, f, ensure_ascii=False, separators=(",", ":"))
    for s in SCALES:
        rep = doc["asset"]["representations"][str(s)]
        vol = doc["asset"]["volumes"][str(s)]
        print(f"1:{s} body {len(vol['body'])} thermal {len(vol['thermal'])} structure {len(vol['structure'])} shapes {[len(rep['geometry'][v]) for v in ('elevation', 'front', 'plan')]} drawings {len(rep['drawings'])}")
    for b, (kg, cx, cy) in mass.items():
        print(f"mass {b}: {kg:.0f} kg at x {cx:.2f} y {cy:.2f}")
    print("net area", net_area(), "bytes", os.path.getsize(os.path.join(HERE, "🔣️.json")))
