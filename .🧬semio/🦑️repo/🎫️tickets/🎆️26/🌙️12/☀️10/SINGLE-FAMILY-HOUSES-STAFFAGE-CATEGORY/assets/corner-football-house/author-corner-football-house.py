#!/usr/bin/env python3
"""🏟️ Authors the staffage asset `corner-football-house` (Corner House with Football Roof): the numbers of the design live in `plan.py`, the solids of the four scales in `model.py`, the drawing set and the layout in `drawings.py`; this script adds the physical model, the thermal regions, the rig, poses and clips and writes the asset document next to itself.

Run: python3 author-corner-football-house.py [--stats]

Frame: world x ahead (west, towards the corner street), y up, z left (south, towards the pool garden); plan x to the right, z up the page; north is -z, so the north arrow points down the page.
@see plan.py
@see model.py
@see drawings.py
"""
import json
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from kernel import PENS, T, area, bbox, clip, rect, solid, volume, vp
from drawings import STOREYS, drawings, elevation, layout, stairs, top_view
from model import TERRAIN_IDS, THERMAL_MERGED, build
from plan import *
import shear
import stability
import ties
import visible

DENSITY = {"glass-fibre": 2000, "frame": 700, "oak": 700, "door": 600, "ceramic": 2300, "unit": 600, "safety-glass": 2500, "asphalt": 2300, "stone": 2600, "epdm": 900, "line-paint": 1200, "net": 30, **shell.DENSITY, "glass": 625, "screed": 2000, "timber": 500, "steel": 7850, "steel-turquoise": 1320, "steel-white": 1500, "roof-turf": 1200, "roof-gravel": 1800, "partition": 1000, "aluminium": 700, "rope": 1100, "paving": 2300, "soil": 1800, "lawn": 1500, "gravel": 1800, "water": 1000}
XF = xg(0.0)
BEAM_H = Y_PARAPET - Y_SOFFIT
BEAM_A, BEAM_I = shell.stiffness(BEAM_H)
STIFF = 0.35
LIVE_FLOOR, LIVE_LOGGIA, LIVE_COURT, SNOW, WIND = 2000.0, 4000.0, 5000.0, 1000.0, 600.0
WIDTH = 2 * HALF
CHORD = (8, 25)
"""🔩️ Bars in the upper chord of each bridge wall over the west support, half in each skin: count and diameter in mm."""

ROOF_SPAN = VOID[1][0] - 6.65
ROOF_LOAD = 1.35 * 9.81 * (2 * shell.INNER * DENSITY["concrete"] + 0.35 * DENSITY["eps"] + shell.ROOF_FINISH * DENSITY["roof-turf"]) + 1.5 * LIVE_COURT
ROOF_STEEL = ROOF_LOAD * ROOF_SPAN ** 2 / 8 / (ROOF["over"][0] - ROOF["under"][0]) / 435e6 * 1e4
"""⚽️ Largest clear span of the roof, its design load in N/m2 and the steel its lower skin needs in cm2/m."""


def support_moments(m):
    """📐️ Characteristic moments of both bridge walls together over the west support from permanent and imposed load, Nm."""
    return m["west-cantilever"] * 9.81 * CANT / 2, cantilever_load() * CANT ** 2 / 2


def cantilever_load():
    return (LIVE_COURT + (LIVE_FLOOR * (CANT - 3.2) + LIVE_LOGGIA * 3.2) / CANT) * WIDTH


def daylight():
    """☀️ Net glass of every habitable room in the layout against a tenth of its floor; the frames are 50 mm wide."""
    for storey in (G, U):
        lay = layout(storey)
        for r in lay["rooms"]:
            glass = sum((math.dist(*o["line"]) - 0.1) * (o["headM"] - o["sillM"] - 0.1) for o in lay["openings"] if r["id"] in o["between"] and (o["kind"] in ("window", "sliding") and ("outside" in o["between"] or o["id"].startswith("glazing"))))
            assert r["use"] not in ("bedroom", "guest", "study", "kitchen", "dining", "living", "hobby") or glass >= r["areaM2"] / 10, (r["id"], glass, r["areaM2"])


def masses(els):
    """⚖️ Mass of the house per structural bone from the 1:50 solids: every solid is cut at the two support lines, a pipe is shared by its extent along x."""
    out = {"east-overhang": 0.0, "house": 0.0, "west-cantilever": 0.0, "swing-seat": 0.0}
    for e in els:
        if e.bone in ("site", "pool-water") or e.furn:
            continue
        rho = DENSITY[e.mat]
        if e.bone == "swing-seat":
            out["swing-seat"] += volume(e) * rho
            continue
        x0, x1, _, y1, z0, z1 = bbox(e)
        west = xg((z0 + z1) / 2)
        if y1 <= Y_SOFFIT + 1e-6:
            parts = {"house": volume(e)}
        elif e.kind == "pipe" or e.rep or x1 - x0 < 1e-6:
            share = lambda a, b: volume(e) * max(0.0, min(x1, b) - max(x0, a)) / (x1 - x0)
            parts = {"east-overhang": share(-1e3, X_GF_REAR), "house": share(X_GF_REAR, west), "west-cantilever": share(west, 1e3)}
        else:
            cut = lambda part, c, keep: part and clip(part, "x", c, keep)
            size = lambda part: volume(part) if part else 0.0
            parts = {"east-overhang": size(cut(e, X_GF_REAR, -1)), "house": size(cut(cut(e, X_GF_REAR, 1), west, -1)), "west-cantilever": size(cut(e, west, 1))}
        for k, v in parts.items():
            out[k] += v * rho
    return out


def struct_solids(sc, els):
    """The load path as solids per bone: the two bridge walls with floor and roof slab over the east overhang, the back span and the west cantilever, the two bearing walls of the ground floor and their strip foundations."""
    st = []
    t = shell.INNER
    walls = [(f"{nm}-{skin}", *sorted((sign * a, sign * (a + t)))) for nm, sign in (("north", -1), ("south", 1)) for skin, a in (("inner", ZI), ("outer", HALF - SKIN))]
    zi, zo = ZI, HALF - RELIEF
    zones = (("east-overhang", lambda z: 0.0, lambda z: X_GF_REAR), ("house", lambda z: X_GF_REAR, xg), ("west-cantilever", xg, lambda z: xn(max(-ZI, min(ZI, z)))))

    def add(e, member, part, anchor=None):
        s = solid(e)
        s.update(member=member, part=part)
        if anchor:
            s["anchor"] = anchor
        st.append(s)

    y0, y1 = {50: (Y_SOFFIT, Y_PARAPET), 100: (Y_SOFFIT, Y_PARAPET), 200: (Y_GF_CEIL, Y_ROOF), 500: (Y_SOFFIT, Y_ROOF)}[sc]
    for bone, f0, f1 in zones:
        if sc <= 100:
            for nm, z0, z1 in walls:
                add(vp(f"beam-{bone}-{nm}", [(f0(z0), z0), (f1(z0), z0), (f1(z1), z1), (f0(z1), z1)], y0, y1, "concrete", 0.6), bone, "member")
            roof = (("roof-lower-skin", ROOF["under"]), ("roof-upper-skin", ROOF["over"])) if sc == 50 else (("roof", (ROOF["under"][0], ROOF["over"][1])),)
            for nm, level in (("floor-lower-skin", FLOOR["under"] if bone == "house" else (Y_SOFFIT, Y_UNDER)), ("floor-upper-skin", FLOOR["over"]), *roof):
                add(vp(f"{nm}-{bone}", [(f0(-ZI), -ZI), (f1(-ZI), -ZI), (f1(ZI), ZI), (f0(ZI), ZI)], *level, "concrete", 0.7), bone, "member")
        else:
            add(vp(f"girder-{bone}", [(f0(-zi), -zo), (f1(-zo), -zo), (f1(zo), zo), (f0(zi), zo)], y0, y1, "concrete", 0.6), bone, "member")
    wb = {50: Y_SOIL_TOP, 100: Y_GF, 200: Y_SOIL_TOP, 500: Y_GF}[sc]
    skins = (("outer", RELIEF, SKIN), ("inner", CORE, WALL)) if sc <= 100 else (("wall", 0.0, WALL),)
    for nm, ta, tb in skins:
        add(vp(f"bearing-wall-east-{nm}", rect(X_GF_REAR + ta, X_GF_REAR + tb, -ZI, ZI), wb, Y_SOFFIT, "concrete", 0.6), "house", "member")
        add(vp(f"bearing-wall-west-{nm}", [(xg(-ZI) - tb / SIN, -ZI), (xg(-ZI) - ta / SIN, -ZI), (xg(ZI) - ta / SIN, ZI), (xg(ZI) - tb / SIN, ZI)], wb, Y_SOFFIT, "concrete", 0.6), "house", "member")
        for side, sign in (("north", -1), ("south", 1)):
            za, zb = sorted((sign * (HALF - ta), sign * (HALF - tb)))
            add(vp(f"ground-wall-{side}-{nm}", [(X_GF_REAR + WALL, za), (xg(za) - SK, za), (xg(zb) - SK, zb), (X_GF_REAR + WALL, zb)], wb, Y_SOFFIT, "concrete", 0.6), "house", "member")
    if sc <= 100:
        for nm, x0, tip, y0, y1 in (("ground", GX, gi, Y_GF, Y_GF_CEIL), ("upper", VOID[1][0], xr, Y_US, Y_US_CEIL)):
            for side, za in (("north", -SPINE), ("south", SPINE - t)):
                add(vp(f"spine-{nm}-{side}", [(x0, za), (tip(za), za), (tip(za + t), za + t), (x0, za + t)], y0, y1, "concrete", 0.6), "house", "member")
    ft = Y_FOUND + {50: 0.5, 100: 0.5, 200: 0.6, 500: 0.7}[sc]
    fw = FOOTING if sc <= 100 else FOOTING - 0.2 if sc == 200 else FOOTING + 0.2
    add(vp("support-east", rect(X_GF_REAR + 0.35 - fw / 2, X_GF_REAR + 0.35 + fw / 2, -HALF, HALF), Y_FOUND, ft, "concrete", 0.5), "house", "support", "foundation-east")
    q = [(xg(-HALF) - 0.35 - fw / 2, -HALF), (xg(-HALF) - 0.35 + fw / 2, -HALF), (xg(HALF) - 0.35 + fw / 2, HALF), (xg(HALF) - 0.35 - fw / 2, HALF)]
    add(vp("support-west", q, Y_FOUND, ft, "concrete", 0.5), "house", "support", "foundation-west")
    for nm, x in (("east", lambda z: X_GF_REAR), ("west", lambda z: xg(z) - SK)):
        add(vp(f"stem-{nm}", [(x(-HALF), -HALF), (x(-HALF) + SK, -HALF), (x(HALF) + SK, HALF), (x(HALF), HALF)], ft, wb, "concrete", 0.55), "house", "member")
    st.append({"id": "member-site", "of": "terrain-soil", "member": "site", "part": "member"})
    st.append({"id": "member-pool-water", "of": "pool-water", "member": "pool-water", "part": "member"})
    if sc <= 100:
        dining = next(n for n, o in enumerate(openings("south"), 1) if o[5] == "dining")
        st += [{"id": f"joint-dining-{part}", "of": f"south-{part}-{dining}", "member": "house", "part": "joint"} for part in ("frame", "lining")]
    st.append({"id": "member-sliding-door", "of": "sliding-door-leaf", "member": "sliding-door", "part": "member"})
    ids = {e.id for e in els}
    for s in ("north", "south"):
        st.append({"id": f"member-swing-rope-{s}", "of": f"swing-rope-{s}", "member": "swing-seat", "part": "member"})
        if f"swing-hanger-{s}" in ids:
            st.append({"id": f"joint-swing-hanger-{s}", "of": f"swing-hanger-{s}", "member": "west-cantilever", "part": "joint"})
    st.append({"id": "member-swing-seat", "of": "swing-seat", "member": "swing-seat", "part": "member"})
    return st


def facade_area(fac, region):
    """📐️ Area of the outer skins of a region above the ground, without openings."""
    flat = lambda ring: [(s, max(y, 0.0)) for s, y in ring]
    return sum(abs(area(flat(f["ring"]))) - sum(abs(area(g)) for g in f["gaps"]) - sum((o[1] - o[0]) * (o[3] - o[2]) for o in f["ops"]) for f in fac if f["region"] == region)


def glazing_area(fac):
    return sum((o[1] - o[0]) * (o[3] - o[2]) for f in fac for o in f["ops"] if o[4] in ("win", "fixed", "gdoor", "pair", "panels"))


REF = {
    "en-1991-1-1": "EN 1991-1-1:2002 Eurocode 1, Part 1-1: densities, self-weight and imposed loads (category A floors 2.0 kN/m2, balconies 4.0 kN/m2, category C4 areas for physical activities 5.0 kN/m2; reinforced concrete 25 kN/m3).",
    "en-1991-1-3": "EN 1991-1-3:2003 Eurocode 1, Part 1-3: snow loads (illustrative lowland value 1.0 kN/m2 on a flat roof).",
    "en-1991-1-4": "EN 1991-1-4:2005 Eurocode 1, Part 1-4: wind actions (illustrative peak velocity pressure 0.6 kN/m2).",
    "en-1992-1-1": "EN 1992-1-1:2004 Eurocode 2, Part 1-1: C30/37, E_cm = 33 GPa; deflection limit span/250 under quasi-permanent load (7.4.1); deep beams and wall beams.",
    "en-10210-2": "EN 10210-2:2006 Hot finished structural hollow sections: CHS 114.3 x 5.0 (13.5 kg/m), CHS 60.3 x 3.2 (4.51 kg/m), S355.",
    "en-iso-6946": "EN ISO 6946:2017 Building components, thermal resistance and thermal transmittance (surface resistances 0.13 and 0.04 m2K/W; layered walls and roofs).",
    "en-673": "EN 673:2011 Glass in building, determination of thermal transmittance: triple glazing 4-18-4-18-4 with argon and two low-e coatings, U_g about 0.6 W/m2K.",
    "din-18065": "DIN 18065:2020 Stairs in buildings: rise at most 190 mm, going at least 260 mm, step rule 2R + G = 590 to 650 mm, clear width 1.0 m in dwellings.",
    "fa-pitch-sizes": "The Football Association: Guide to pitch and goalpost dimensions; small-sided five-a-side pitches from 25 x 16 m down to compact courts, futsal goals 3 x 2 m; here a compact 20 x 12 m court.",
    "en-15288-1": "EN 15288-1:2018 Swimming pools, safety requirements for design (pool steps, surrounds); plunge pool 4.0 x 2.4 m, 1.5 m deep.",
    "ral-5018": "RAL 5018 Turquoise blue, RAL Classic colour collection.",
    "en-1176-2": "EN 1176-2:2017 Playground equipment, swings: ground clearance of the seat at rest at least 350 mm, here 470 mm.",
    "heat-pump-catalogues": "Manufacturers' catalogues of brine-to-water heat pumps of 10 to 12 kW heating capacity: electrical input 2.5 to 3.5 kW; pool filter pumps 0.55 to 0.75 kW.",
}


def material(id, en, de, colour, eps, sol, rho, lam, cp, E=None, ref="en-iso-6946", opacity=None):
    m = {"id": id, "title": T(en, de), "colour": colour, **({"opacity": opacity} if opacity else {}), "emissivity": eps, "solarAbsorptivity": sol, "densityKgM3": rho, "conductivityWmK": lam, "specificHeatJKgK": cp}
    if E:
        m["elasticModulusPa"] = E
    m.update(source="literature", reference=ref)
    return m


MATERIALS = [
    material("concrete", f"Inner skins and solid parts: fair-faced concrete C30/37, one light mesh Q188A in each skin, Q335A in the skins of the two bridge walls, over the west support of the bridge walls {CHORD[0]} bars of {CHORD[1]} mm per wall in the upper chord, half in each skin, and in the lower skin of the roof bars of 10 mm every 150 mm", f"Innenschalen und massive Teile: Sichtbeton C30/37, eine leichte Matte Q188A je Schale, Q335A in den Schalen der beiden Brückenwände, über dem westlichen Auflager der Brückenwände je Wand {CHORD[0]} Stäbe {CHORD[1]} mm im Obergurt, je Schale die Hälfte, und in der unteren Schale des Dachs Stäbe 10 mm alle 150 mm", "#b9b7b0", 0.93, 0.65, 2400, 2.3, 1000, 33e9, "en-1992-1-1"),
    material("skin", "Outer skin: 60 mm reinforced concrete pigmented pale terracotta, roundels pressed 30 mm into it by the form", "Aussenschale: 60 mm Stahlbeton, blass terrakotta pigmentiert, Rundfelder von der Schalung 30 mm tief eingedrückt", "#d6b3a0", 0.93, 0.6, 2400, 2.3, 1000, 33e9, "en-1992-1-1"),
    material("eps", "Expanded polystyrene EPS 150, core of every wall, floor and roof", "Expandiertes Polystyrol EPS 150, Kern jeder Wand, Decke und des Dachs", "#f3f3ee", 0.9, 0.3, 25, 0.034, 1450),
    material("glass-fibre", "Glass-fibre reinforced plastic, ties between the two skins", "Glasfaserverstärkter Kunststoff, Verbinder zwischen den beiden Schalen", "#dfe3c8", 0.9, 0.5, 2000, 0.7, 900),
    material("partition", "Lightweight partition wall", "Leichte Trennwand", "#ebe8e1", 0.9, 0.4, 1000, 0.4, 1000),
    material("screed", "Floor screed with finish", "Estrich mit Belag", "#c9b694", 0.9, 0.6, 2000, 1.4, 1000),
    material("glass", "Triple glazing unit 4-18-4-18-4", "Dreifach-Isolierverglasung 4-18-4-18-4", "#9fc3cc", 0.84, 0.12, 625, 0.032, 750, 70e9, "en-673", 0.35),
    material("safety-glass", "Laminated safety glass of the railings", "Verbundsicherheitsglas der Geländer", "#b5d6d8", 0.84, 0.12, 2500, 1.0, 750, 70e9, "en-673", 0.25),
    material("frame", "Window frame, aluminium, anthracite", "Fensterrahmen, Aluminium, anthrazit", "#3a3f43", 0.9, 0.85, 700, 3.0, 880, 70e9),
    material("timber", "Larch timber", "Lärchenholz", "#c08a56", 0.9, 0.6, 500, 0.13, 1600, 11e9),
    material("oak", "Oak furniture and joinery", "Möbel und Einbauten in Eiche", "#b88a5b", 0.9, 0.6, 700, 0.18, 1600, 12e9),
    material("door", "White door leaf and lining", "Weisses Türblatt mit Zarge", "#f1efe9", 0.9, 0.25, 600, 0.14, 1600),
    material("ceramic", "Sanitary ceramic", "Sanitärkeramik", "#f7f7f4", 0.9, 0.2, 2300, 1.3, 840),
    material("unit", "Casing of appliances and heat pump", "Gehäuse von Geräten und Wärmepumpe", "#6f767b", 0.9, 0.7, 600, 50, 480, None, "heat-pump-catalogues"),
    material("steel", "Structural steel S355, galvanised", "Baustahl S355, verzinkt", "#8d9296", 0.3, 0.5, 7850, 50, 480, 210e9, "en-10210-2"),
    material("steel-turquoise", "Steel tube S355, coated turquoise blue RAL 5018", "Stahlrohr S355, türkisblau RAL 5018 beschichtet", "#058b8c", 0.9, 0.55, 7850, 50, 480, 210e9, "ral-5018"),
    material("steel-white", "Steel tube, coated white", "Stahlrohr, weiss beschichtet", "#f2f2ee", 0.9, 0.25, 7850, 50, 480, 210e9, "en-10210-2"),
    material("aluminium", "Aluminium sheet, anodised", "Aluminiumblech, eloxiert", "#a7abad", 0.8, 0.4, 2700, 160, 880, 70e9),
    material("net", "Knotless polypropylene ball-stop net, mesh 100 mm", "Knotenloses Ballfangnetz aus Polypropylen, Masche 100 mm", "#2f3437", 0.9, 0.5, 30, 0.2, 1900, opacity=0.9),
    material("rope", "Polyester rope 16 mm", "Polyesterseil 16 mm", "#c9b98f", 0.9, 0.5, 1100, 0.2, 1300),
    material("roof-turf", "Artificial turf on shock pad and membrane", "Kunstrasen auf Elastikschicht und Abdichtung", "#4f8a4a", 0.95, 0.75, 1200, 0.4, 1400),
    material("line-paint", "White line paint of the pitch", "Weisse Linienfarbe des Spielfelds", "#ffffff", 0.9, 0.2, 1200, 0.4, 1400),
    material("epdm", "EPDM play surface under the swing", "EPDM-Fallschutzbelag unter der Schaukel", "#b5563f", 0.93, 0.7, 900, 0.25, 1400, None, "en-1176-2"),
    material("soil", "Subsoil", "Baugrund", "#8a7560", 0.94, 0.7, 1800, 1.5, 1200),
    material("lawn", "Lawn on topsoil", "Rasen auf Oberboden", "#7f9f5a", 0.96, 0.75, 1500, 1.0, 1500),
    material("gravel", "Gravel surface", "Kiesbelag", "#bdb5a4", 0.92, 0.6, 1800, 0.7, 900),
    material("paving", "Concrete pavers", "Betonpflaster", "#c4c0b6", 0.93, 0.65, 2300, 1.6, 900),
    material("stone", "Natural stone: kerb, pool coping and entrance step", "Naturstein: Randstein, Poolabdeckung und Eingangsstufe", "#d3ccbd", 0.93, 0.6, 2600, 2.8, 900),
    material("asphalt", "Asphalt of the streets", "Asphalt der Strassen", "#55585b", 0.93, 0.9, 2300, 0.7, 920),
    material("water", "Pool water", "Beckenwasser", "#4fa9bf", 0.96, 0.9, 1000, 0.6, 4180, opacity=0.75),
]


def layer(id, en, de, kind, mat, t, resistance, capacity, ref="en-iso-6946"):
    return {"id": id, "title": T(en, de), "kind": kind, "material": mat, "thicknessM": t, "resistanceM2KW": round(resistance, 3), "heatCapacityJM2K": capacity, "source": "literature", "reference": ref}


WALL_LAYERS = [layer("build-up", "Wall 400 mm: concrete skin 60 with 30 mm relief, EPS 250, concrete skin 60 (U 0.13 W/m2K)", "Wand 400 mm: Betonschale 60 mit 30 mm Relief, EPS 250, Betonschale 60 (U 0,13 W/m2K)", "insulation", "eps", WALL, 0.15 / 2.3 + 0.25 / 0.034, 369000)]
ROOF_LAYERS = [layer("build-up", "Roof 550 mm: concrete skin 60, EPS 350, concrete skin 60, membrane, shock pad and turf 80 (U 0.09 W/m2K)", "Dach 550 mm: Betonschale 60, EPS 350, Betonschale 60, Abdichtung, Elastikschicht und Rasen 80 (U 0,09 W/m2K)", "insulation", "roof-turf", 0.55, 0.12 / 2.3 + 0.35 / 0.034 + 0.2, 432000)]
SOFFIT_LAYERS = [layer("build-up", "Floor over the open air 650 mm: concrete skin 60, EPS 460, concrete skin 60, finish 70 (U 0.07 W/m2K)", "Decke über Aussenluft 650 mm: Betonschale 60, EPS 460, Betonschale 60, Belag 70 (U 0,07 W/m2K)", "insulation", "eps", 0.65, 0.12 / 2.3 + 0.46 / 0.034 + 0.05, 443000)]
GLASS_LAYERS = [layer("unit", "Triple glazing unit 48 mm", "Dreifachverglasung 48 mm", "glass", "glass", PANE_T, PANE_T / 0.032, 22500, "en-673")]



def regions(area_of):
    def reg(id, en, de, kind, model, mat, geo, sky, layers, cap, length, ref="en-iso-6946", **kw):
        r = {"id": id, "title": T(en, de), "kind": kind, "model": model, "material": mat, "areaM2": round(area_of[id], 2), "characteristicLengthM": length, "geometry": geo, "skyViewFactor": sky, "layers": layers, "heatCapacityJM2K": cap}
        r.update(kw)
        r.update(source="authored-estimate", reference=ref)
        return r

    cond = {"conditioned": {"interiorTempC": 21, "interiorFilmM2KW": 0.13}}
    wc = sum(l["heatCapacityJM2K"] for l in WALL_LAYERS)
    return [
        reg("roof", "Roof with the football pitch", "Dach mit dem Fussballfeld", "surface", "conditioned", "roof-turf", "horizontal-plate-up", 0.9, ROOF_LAYERS, sum(l["heatCapacityJM2K"] for l in ROOF_LAYERS), 15.0, **cond),
        reg("wall-north", "North walls (side street, bridge wall)", "Nordwände (Seitenstrasse, Brückenwand)", "wall", "conditioned", "skin", "vertical-plate", 0.5, WALL_LAYERS, wc, 5.0, **cond),
        reg("wall-south", "South walls (pool garden, bridge wall)", "Südwände (Poolgarten, Brückenwand)", "wall", "conditioned", "skin", "vertical-plate", 0.5, WALL_LAYERS, wc, 5.0, **cond),
        reg("wall-east", "East walls (rear garden)", "Ostwände (hinterer Garten)", "wall", "conditioned", "skin", "vertical-plate", 0.5, WALL_LAYERS, wc, 5.0, **cond),
        reg("wall-west", "West walls (entrance wall and slanted end of the upper storey)", "Westwände (Eingangswand und schräges Ende des Obergeschosses)", "wall", "conditioned", "skin", "vertical-plate", 0.5, WALL_LAYERS, wc, 3.0, **cond),
        reg("glazing", "Triple glazing (U about 0.6 W/m2K)", "Dreifachverglasung (U etwa 0,6 W/m2K)", "glazing", "conditioned", "glass", "vertical-plate", 0.5, GLASS_LAYERS, GLASS_LAYERS[0]["heatCapacityJM2K"], 2.5, "en-673", **cond),
        reg("soffit", "Exposed floor of the upper storey: the pigmented soffits of cantilever and east overhang", "Freiliegende Decke des Obergeschosses: die pigmentierten Untersichten von Auskragung und Ostüberstand", "surface", "conditioned", "skin", "horizontal-plate-down", 0.0, SOFFIT_LAYERS, sum(l["heatCapacityJM2K"] for l in SOFFIT_LAYERS), 8.0, **cond),
        reg("terrain", "Terrain: lawn, driveway, terraces and streets", "Gelände: Rasen, Zufahrt, Terrassen und Strassen", "surface", "passive", "lawn", "horizontal-plate-up", 0.85, [], 300000, 30.0),
        reg("pool-water", "Plunge pool water, heated to 26 degC", "Wasser des Tauchbeckens, auf 26 °C beheizt", "water", "fixed", "water", "horizontal-plate-up", 0.8, [], 4180000, 3.0, "en-15288-1", fixed={"surfaceTempC": 26}),
        reg("heat-pump", "Brine heat pump in the plant room (electrical input 3 kW)", "Sole-Wärmepumpe im Technikraum (elektrische Aufnahme 3 kW)", "surface", "operating", "steel", "vertical-plate", 0.0, [], 4000, 1.8, "heat-pump-catalogues", operating={"key": "heat-pump", "heatW": 250}, ratedPowerW=3000, ratedPowerBasis="electrical-input"),
        reg("pool-pump", "Pool filter pump in the plant room (0.75 kW)", "Pool-Filterpumpe im Technikraum (0,75 kW)", "surface", "operating", "steel", "vertical-plate", 0.0, [], 4000, 0.5, "heat-pump-catalogues", operating={"key": "pool-pump", "heatW": 150}, ratedPowerW=750, ratedPowerBasis="electrical-input"),
        reg("lighting", "LED light channel under the cantilever (house lighting 1.2 kW in total)", "LED-Lichtkanal unter der Auskragung (Hausbeleuchtung gesamt 1,2 kW)", "lamp", "operating", "aluminium", "horizontal-plate-down", 0.0, [], 2000, 0.1, "heat-pump-catalogues", operating={"key": "lighting", "heatW": 120}, ratedPowerW=1200, ratedPowerBasis="electrical-input"),
    ]


SUN = {"roof": 1.0, "wall-north": 0.0, "wall-south": 0.7, "wall-east": 0.0, "wall-west": 0.4, "glazing": 0.5, "soffit": 0.0, "terrain": 0.7, "pool-water": 0.9, "heat-pump": 0.0, "pool-pump": 0.0, "lighting": 0.0}


def binding(light=0):
    return {"regions": {k: {"exposedFraction": 1, "sunlitFraction": SUN[k]} for k in SUN}, "emitters": {}, "operating": {"heat-pump": 1, "pool-pump": 1, "lighting": light}}


def dist(id, en, de, kind, bone, a, b, w, ref):
    return {"id": id, "kind": kind, "title": T(en, de), "fxN": 0, "fyN": 0, "distributed": {"bone": bone, "fromM": a, "toM": b, "wxNPerM": 0, "wyNPerM": -round(w)}, "source": "literature", "reference": ref}


def poses():
    lc = cantilever_load()
    lb = (LIVE_COURT + LIVE_FLOOR) * WIDTH
    L = XF - X_GF_REAR
    run = SLIDE[1]

    def pose(id, en, de, den, dde, bones=None, loads=None, light=0):
        return {"id": id, "title": T(en, de), "description": T(den, dde), "bones": bones or {}, "ground": "authored", "contacts": [], "thermal": binding(light), "loads": loads or []}

    live = [dist("live-cantilever", "Imposed load on the cantilever: court 5.0, floor 2.0, loggia and terrace 4.0 kN/m2", "Nutzlast auf der Auskragung: Spielfeld 5,0, Geschoss 2,0, Loggia und Terrasse 4,0 kN/m2", "live", "west-cantilever", 0, CANT, lc, "en-1991-1-1"), dist("live-back-span", "Imposed load on the back span: court 5.0 and floor 2.0 kN/m2", "Nutzlast auf dem Rückfeld: Spielfeld 5,0 und Geschoss 2,0 kN/m2", "live", "house", 0, L, lb, "en-1991-1-1"), dist("live-overhang", "Imposed load on the east overhang", "Nutzlast auf dem Ostüberstand", "live", "east-overhang", 0, X_GF_REAR, lb, "en-1991-1-1")]
    snow = [dist(f"snow-{k}", "Snow 1.0 kN/m2 on the roof", "Schnee 1,0 kN/m2 auf dem Dach", "snow", b, 0, l, SNOW * WIDTH, "en-1991-1-3") for k, b, l in (("cantilever", "west-cantilever", CANT), ("back-span", "house", L), ("overhang", "east-overhang", X_GF_REAR))]
    wind = [
        {"id": "wind-upper", "kind": "wind", "title": T("Wind 0.6 kN/m2 on the open west front of the upper storey", "Wind 0,6 kN/m2 auf die offene Westfront des Obergeschosses"), "anchor": "wind-upper", "fxN": -round(WIND * WIDTH * (Y_PARAPET - Y_SOFFIT)), "fyN": 0, "source": "literature", "reference": "en-1991-1-4"},
        {"id": "wind-ground", "kind": "wind", "title": T("Wind 0.6 kN/m2 on the entrance wall", "Wind 0,6 kN/m2 auf die Eingangswand"), "anchor": "wind-ground", "fxN": -round(WIND * WIDTH * Y_SOFFIT), "fyN": 0, "source": "literature", "reference": "en-1991-1-4"},
    ]
    return [
        pose("self-weight", "Self-weight", "Eigengewicht", "The house under its own weight; sliding glazing closed, swing at rest.", "Das Haus unter Eigengewicht; Schiebeverglasung geschlossen, Schaukel in Ruhe."),
        pose("live-load", "Imposed load", "Nutzlast", "Imposed loads of EN 1991-1-1: 2.0 kN/m2 on the floors, 4.0 kN/m2 on loggias and terrace and 5.0 kN/m2 on the rooftop pitch, over the full 15.2 m width.", "Nutzlasten nach EN 1991-1-1: 2,0 kN/m2 auf den Geschossen, 4,0 kN/m2 auf Loggien und Terrasse und 5,0 kN/m2 auf dem Spielfeld, über die volle Breite von 15,2 m.", loads=live),
        pose("snow", "Snow", "Schnee", "Illustrative lowland snow load of 1.0 kN/m2 on the flat roof.", "Beispielhafte Flachland-Schneelast von 1,0 kN/m2 auf dem Flachdach.", loads=snow),
        pose("wind", "Wind", "Wind", "Illustrative peak velocity pressure of 0.6 kN/m2 from the west on the open front of the upper storey and the entrance wall.", "Beispielhafter Böengeschwindigkeitsdruck von 0,6 kN/m2 aus Westen auf die offene Front des Obergeschosses und die Eingangswand.", loads=wind),
        pose("glazing-open", "Sliding glazing open", "Schiebeverglasung offen", f"The sliding leaf of the dining room glazing has run {run:.1f} m along its track in front of the fixed leaf; light channel on.", f"Der Schiebeflügel der Esszimmerverglasung ist {run:.1f} m in seiner Schiene vor den festen Flügel gefahren; Lichtkanal an.".replace(".", ",", 1), bones={"sliding-door": {"dx": -(run)}}, light=1),
        pose("swing-out", "Swing at its turning point", "Schaukel im Umkehrpunkt", "The swing under the cantilever at 25 degrees from the vertical.", "Die Schaukel unter der Auskragung bei 25 Grad aus der Lotrechten.", bones={"swing-seat": {"angleDeg": 25}}),
    ]


def clips():
    period = round(2 * math.pi * math.sqrt(SWING_ROPE / 9.81), 2)

    def clip(id, en, de, den, dde, dur, loop, keys, phases, events, tracks):
        return {"id": id, "title": T(en, de), "description": T(den, dde), "durationS": dur, "fps": 30, "loop": loop, "rootMotion": "none", "keys": keys, "contacts": [], "phases": phases, "events": events, "tracks": tracks}

    day = {"roof": [0.2, 1, 1, 1, 0.2], "wall-east": [0.9, 0.7, 0.1, 0, 0], "wall-south": [0.2, 0.6, 0.9, 0.6, 0.2], "wall-west": [0, 0, 0.1, 0.7, 0.9], "glazing": [0.5, 0.4, 0.3, 0.5, 0.6], "terrain": [0.3, 0.7, 0.9, 0.7, 0.3], "pool-water": [0.3, 0.8, 1.0, 0.8, 0.3]}
    return [
        clip("sun-and-shade", "Sun and shade over a day", "Sonne und Schatten über einen Tag", "The sun travels from the east over the south to the west: the children's rooms behind the east loggia have it in the morning, the pool garden and the living rooms at noon, the master bedroom and the pitch terrace in the evening.", "Die Sonne wandert von Osten über Süden nach Westen: die Kinderzimmer hinter der Ostloggia haben sie am Morgen, Poolgarten und Wohnräume am Mittag, Elternzimmer und Spielfeldterrasse am Abend.", 12, False, [{"t": 0, "pose": "self-weight", "ease": "linear"}, {"t": 12, "pose": "self-weight", "ease": "linear"}], [{"id": "morning", "fromS": 0, "toS": 4, "title": T("Morning", "Morgen")}, {"id": "noon", "fromS": 4, "toS": 8, "title": T("Noon", "Mittag")}, {"id": "evening", "fromS": 8, "toS": 12, "title": T("Evening", "Abend")}], [{"t": 6, "kind": "thermal", "title": T("Solar noon", "Sonnenhöchststand")}], [{"target": f"region:{k}:sunlitFraction", "ease": "smooth", "keys": [{"t": 3 * i, "v": v} for i, v in enumerate(vs)]} for k, vs in day.items()]),
        clip("swing", "Swing", "Schaukeln", f"The swing is a pendulum of {SWING_ROPE} m: one period of {period} s between plus and minus 25 degrees.", f"Die Schaukel ist ein Pendel von {SWING_ROPE} m: eine Periode von {period} s zwischen plus und minus 25 Grad.", period, True, [{"t": 0, "pose": "swing-out", "ease": "smooth"}, {"t": round(period / 2, 3), "pose": "swing-out", "ease": "smooth", "bones": {"swing-seat": {"angleDeg": -25}}}, {"t": period, "pose": "swing-out", "ease": "smooth"}], [{"id": "back", "fromS": 0, "toS": round(period / 2, 3), "title": T("Backward", "Zurück")}, {"id": "forth", "fromS": round(period / 2, 3), "toS": period, "title": T("Forward", "Vor")}], [{"t": round(period / 4, 3), "kind": "motion", "title": T("Through the vertical", "Durch die Lotrechte")}], []),
        clip("doors-open", "Sliding glazing opens", "Schiebeverglasung öffnet", "The sliding leaf of the dining room glazing runs in its track to the pool terrace.", "Der Schiebeflügel der Esszimmerverglasung fährt in seiner Schiene zur Poolterrasse auf.", 5, False, [{"t": 0, "pose": "self-weight", "ease": "smooth"}, {"t": 4, "pose": "glazing-open", "ease": "smooth"}, {"t": 5, "pose": "glazing-open", "ease": "smooth"}], [{"id": "slide", "fromS": 0, "toS": 4, "title": T("Slide", "Schieben")}, {"id": "open", "fromS": 4, "toS": 5, "title": T("Open", "Offen")}], [{"t": 4, "kind": "motion", "title": T("Fully open", "Ganz offen")}], []),
        clip("load-ramp", "Imposed load ramps up", "Nutzlast baut sich auf", "The imposed load on the cantilever, the back span and the overhang rises smoothly from zero to its full value and holds.", "Die Nutzlast auf Auskragung, Rückfeld und Überstand steigt weich von null auf den vollen Wert und hält.", 6, False, [{"t": 0, "pose": "live-load", "ease": "smooth"}, {"t": 6, "pose": "live-load", "ease": "smooth"}], [{"id": "ramp", "fromS": 0, "toS": 4, "title": T("Ramp", "Aufbau")}, {"id": "hold", "fromS": 4, "toS": 6, "title": T("Hold", "Halten")}], [{"t": 4, "kind": "load-on", "title": T("Full imposed load", "Volle Nutzlast")}], [{"target": f"load:{k}", "ease": "smooth", "keys": [{"t": 0, "v": 0}, {"t": 4, "v": 1}, {"t": 6, "v": 1}]} for k in ("live-cantilever", "live-back-span", "live-overhang")]),
    ]


def rig(m):
    L = XF - X_GF_REAR
    run = SLIDE[1]
    sec = {"areaM2": round(BEAM_A, 3), "secondMomentM4": round(BEAM_I * STIFF, 3), "extremeFibreM": round((Y_PARAPET - Y_SOFFIT) / 2, 3), "material": "concrete", "title": T("Two bridge walls of two 60 mm skins each, 5.1 m deep, C30/37, 35 % of the gross stiffness for cracking, creep and the windows", "Zwei Brückenwände aus je zwei 60-mm-Schalen, 5,1 m hoch, C30/37, 35 % der Bruttosteifigkeit für Rissbildung, Kriechen und die Fenster")}

    def mass(kg, l):
        return {"kg": round(kg), "comX": round(l / 2, 3), "comY": 0, "distribution": "uniform", "source": "authored-estimate", "reference": "en-1991-1-1"}

    fixed = {"type": "fixed"}
    return {"kind": "structural", "root": "site", "bones": [
        {"id": "site", "parent": None, "title": T("Site: terrain, streets and pool (fixed root, not part of the mass)", "Grundstück: Gelände, Strassen und Pool (feste Wurzel, nicht Teil der Masse)"), "x": 0, "y": 0, "angleDeg": 0, "lengthM": round(xo(SITE_Z0), 3), "joint": fixed},
        {"id": "house", "parent": "site", "title": T("House: ground floor and the back span of the wall beams between the two bearing walls", "Haus: Erdgeschoss und das Rückfeld der Wandträger zwischen den beiden tragenden Wänden"), "x": X_GF_REAR, "y": 4.85, "angleDeg": 0, "lengthM": round(L, 3), "joint": fixed, "mass": mass(m["house"], L), "section": sec},
        {"id": "west-cantilever", "parent": "house", "title": T("West cantilever of 8 m over carport and entrance", "Westauskragung von 8 m über Carport und Eingang"), "x": round(L, 3), "y": 0, "angleDeg": 0, "lengthM": CANT, "joint": fixed, "mass": mass(m["west-cantilever"], CANT), "section": sec},
        {"id": "east-overhang", "parent": "house", "title": T("East overhang of 5 m over the covered garden terrace", "Ostüberstand von 5 m über der gedeckten Gartenterrasse"), "x": 0, "y": 0, "angleDeg": 180, "lengthM": X_GF_REAR, "joint": fixed, "mass": mass(m["east-overhang"], X_GF_REAR), "section": sec},
        {"id": "swing-seat", "parent": "west-cantilever", "title": T("Swing: pendulum under the cantilever", "Schaukel: Pendel unter der Auskragung"), "x": round(SWING[0] - XF, 3), "y": round(Y_SOFFIT - 4.85, 3), "z": SWING[1], "angleDeg": -90, "lengthM": SWING_ROPE, "joint": {"type": "revolute", "minDeg": -40, "maxDeg": 40}, "mass": {"kg": round(m["swing-seat"], 1), "comX": 2.2, "comY": 0, "distribution": "point", "source": "authored-estimate", "reference": "en-1176-2"}},
        {"id": "sliding-door", "parent": "house", "title": T("Sliding leaf of the dining room glazing", "Schiebeflügel der Esszimmerverglasung"), "x": round(SLIDE[0] - X_GF_REAR, 3), "y": round(Y_GF - 4.85, 3), "z": round(HALF - FRAME_AT, 3), "angleDeg": 0, "lengthM": 0.95, "joint": {"type": "prismatic", "axisDeg": 0, "minM": -round(run, 3), "maxM": 0}},
        {"id": "pool-water", "parent": "site", "title": T("Pool water", "Beckenwasser"), "x": POOL_W[0], "y": POOL_LEVEL, "z": POOL_W[2], "angleDeg": 0, "lengthM": POOL_W[1] - POOL_W[0], "joint": fixed},
    ]}


ANCHORS = [
    {"id": "foundation-east", "bone": "house", "x": 0.35, "y": round(Y_FOUND - 4.85, 3), "kind": "support", "title": T("Strip foundation under the east bearing wall, pin", "Streifenfundament unter der östlichen tragenden Wand, Festlager"), "support": "pin", "footprintLengthM": FOOTING, "footprintWidthM": WIDTH},
    {"id": "foundation-west", "bone": "house", "x": round(XF - X_GF_REAR - 0.35, 3), "y": round(Y_FOUND - 4.85, 3), "kind": "support", "title": T("Strip foundation under the entrance wall, roller", "Streifenfundament unter der Eingangswand, Rollenlager"), "support": "roller", "normalDeg": 90, "footprintLengthM": FOOTING, "footprintWidthM": WIDTH},
    {"id": "wind-upper", "bone": "west-cantilever", "x": CANT, "y": 0.45, "kind": "load", "title": T("Wind resultant on the west front of the upper storey", "Windresultierende auf der Westfront des Obergeschosses")},
    {"id": "wind-ground", "bone": "house", "x": round(XF - X_GF_REAR, 3), "y": round(Y_SOFFIT / 2 - 4.85, 3), "kind": "load", "title": T("Wind resultant on the entrance wall", "Windresultierende auf der Eingangswand")},
]

HATCHES = {
    50: [("concrete", "Reinforced concrete", "Stahlbeton", "lines", 45, 1.6, 0.1), ("eps", "EPS core", "EPS-Kern", "cross", 45, 1.2, 0.1), ("soil", "Ground", "Erdreich", "stipple", 0, 1.5, 0.1), ("timber", "Timber", "Holz", "lines", 0, 0.8, 0.1), ("gravel", "Gravel", "Kies", "dots", 0, 1.2, 0.1), ("partition", "Lightweight wall", "Leichtwand", "lines", 135, 1.0, 0.1)],
    100: [("eps", "EPS core", "EPS-Kern", "cross", 45, 0.9, 0.1), ("soil", "Ground", "Erdreich", "stipple", 0, 1.5, 0.1), ("timber", "Timber", "Holz", "lines", 0, 0.8, 0.1), ("gravel", "Gravel", "Kies", "dots", 0, 1.2, 0.1), ("partition", "Lightweight wall", "Leichtwand", "lines", 135, 0.8, 0.1), ("concrete", "Reinforced concrete", "Stahlbeton", "lines", 45, 1.0, 0.1)],
    200: [],
    500: [],
}
REP_DECISIONS = {
    50: ("1:50: walls, floors and roof as an EPS core between two concrete skins, the outer one with every roundel, every opening lined in concrete with a slim frame and pane in the middle of the wall, door linings and leaves, every tread of both stairs with a sloped soffit, handrail, guard and copings, the goals with stays, arches in 48 pieces, the net as cords and hoops.", "1:50: Wände, Decken und Dach als EPS-Kern zwischen zwei Betonschalen, die äussere mit jedem Rundfeld, jede Öffnung mit Beton ausgekleidet, schlanker Rahmen und Scheibe in Wandmitte, Türzargen und Türblätter, jede Stufe beider Treppen mit schräger Untersicht, Handlauf, Geländer und Abdeckungen, Tore mit Streben, Bögen aus 48 Stücken, das Netz als Seile und Ringe."),
    100: ("1:100: the same layers of walls, floors and roof with every roundel, linings, frames and panes, stepped stairs, handrail, copings, goals, arches in 36 pieces; door leaves are left out.", "1:100: dieselben Schichten von Wänden, Decken und Dach mit jedem Rundfeld, Auskleidungen, Rahmen und Scheiben, gestufte Treppen, Handlauf, Abdeckungen, Tore, Bögen aus 36 Stücken; Türblätter entfallen."),
    200: ("1:200: walls, floors and roof as one solid each without roundels, frames and panes, stairs as ramps, goals as three tubes, arches in 36 pieces.", "1:200: Wände, Decken und Dach als je ein Körper ohne Rundfelder, Rahmen und Scheiben, Treppen als Rampen, Tore als drei Rohre, Bögen aus 36 Stücken."),
    500: ("1:500: massing of the two storeys with the openings as panes in the wall, the seven arches as single strokes, no goals, no stairs, no interior.", "1:500: Massenmodell der zwei Geschosse mit den Öffnungen als Scheiben in der Wand, die sieben Bögen als Einzelstriche, keine Tore, keine Treppen, kein Inneres."),
}


def rep_decisions(sc):
    en, de = REP_DECISIONS[sc]
    return {
        "silhouette": T(en, de),
        "retained": T("The tube of the upper storey with its two long bridge walls, the 75 degree nose and the 8 m cantilever, both open ends with their set-back glass fronts, the ground floor between the two bearing walls, the parapet, the cage of seven turquoise arches, the roof stair in the corner terrace, and the site block with both streets, kerb, driveway, lawns, terraces and pool.", "Die Röhre des Obergeschosses mit den zwei langen Brückenwänden, der 75-Grad-Nase und 8 m Auskragung, beide offenen Enden mit ihren zurückgesetzten Glasfronten, das Erdgeschoss zwischen den zwei tragenden Wänden, die Attika, der Käfig aus sieben türkisen Bögen, die Dachtreppe in der Eckterrasse und der Geländeblock mit beiden Strassen, Randstein, Zufahrt, Rasen, Terrassen und Pool."),
        "merged": T("An outer wall is one outline per facade with its roundels and openings on top; in plans and sections the roundels are left out of the cut; cut faces of one material are merged into closed outlines; in the floor plans the terrain is cropped 3 m around the house.", "Eine Aussenwand ist je Fassade ein Umriss mit ihren Rundfeldern und Öffnungen darauf; in Grundrissen und Schnitten fehlen die Rundfelder im Schnitt; Schnittflächen eines Materials sind zu geschlossenen Umrissen vereint; in den Grundrissen ist das Gelände 3 m um das Haus beschnitten."),
        "omitted": T("Interior walls, slabs and the main stair are left out of the outside views; gutters, fixings, door hardware and the single meshes of the net are not modelled.", "Innenwände, Decken und Haupttreppe fehlen in den Aussenansichten; Rinnen, Befestigungen, Beschläge und die einzelnen Netzmaschen sind nicht modelliert."),
        "thinElements": T("Ropes, the cords of the net, glass railings and the pipes below the printable width are single strokes or outlines at the minimum pen.", "Seile, Netzschnüre, Glasgeländer und die Rohre unter der druckbaren Breite sind Einzelstriche oder Umrisse im Mindeststift."),
        "hatching": T("Cut concrete is hatched at 45 degrees, the EPS core cross-hatched, ground stippled, timber lined and partitions lined at 135 degrees at 1:50 and 1:100; 1:200 and 1:500 use a solid dark poché.", "Geschnittener Beton ist unter 45 Grad schraffiert, der EPS-Kern kreuzschraffiert, Erdreich gepunktet, Holz liniert und Leichtwände unter 135 Grad liniert bei 1:50 und 1:100; 1:200 und 1:500 nutzen eine volle dunkle Schnittfläche."),
        "styles": T("Realistic style; every shape and solid names its material, whose colour paints it: pale terracotta concrete, anthracite frames, oak, turf green, and turquoise blue RAL 5018 for arches, handrail and stair guard.", "Realistischer Stil; jede Fläche und jeder Körper nennt sein Material, dessen Farbe ihn färbt: blass terrakottafarbener Beton, anthrazitfarbene Rahmen, Eiche, Rasengrün und Türkisblau RAL 5018 für Bögen, Handlauf und Treppengeländer."),
        "overlays": T("Plans carry room names with areas, door swings as quarter circles, stairs with risers, break line and arrow, furniture, dimension chains on two sides, the north arrow, the section markers and the outline of the storey above; sections and elevations carry level marks at ground, finished floors, roof, parapet and fence top and height chains.", "Grundrisse tragen Raumnamen mit Flächen, Türschläge als Viertelkreise, Treppen mit Stufen, Bruchlinie und Pfeil, Möblierung, Massketten an zwei Seiten, Nordpfeil, Schnittmarken und den Umriss des Geschosses darüber; Schnitte und Ansichten tragen Höhenkoten an Gelände, Fertigböden, Dach, Attika und Zaunoberkante sowie Höhenketten."),
    }


VOL_DECISIONS = {
    50: ("Body for a 7.5 mm feature: every facade as four layers (30 mm relief with the roundels sunk through it, 60 mm outer skin, 250 mm EPS, 60 mm inner skin); the two long faces are one solid per layer from the foundation to the parapet, their ends and the corners at the slanted planes mitred layer by layer; floors and roof as skins, EPS and finish with concrete edges round the wells; 30 mm linings, frames and panes, 19 + 19 stair steps, door linings and leaves, arches of 114.3 mm in 48 pieces, net cords.", "Body für 7,5 mm: jede Fassade aus vier Schichten (30 mm Relief mit durchgehend vertieften Rundfeldern, 60 mm Aussenschale, 250 mm EPS, 60 mm Innenschale); die zwei Langseiten sind je Schicht ein Körper vom Fundament bis zur Attika, ihre Enden und die Ecken an den schrägen Ebenen Schicht für Schicht auf Gehrung; Decken und Dach als Schalen, EPS und Belag mit Betonrändern um die Öffnungen; 30-mm-Auskleidungen, Rahmen und Scheiben, 19 + 19 Stufen, Türzargen und Türblätter, Bögen 114,3 mm aus 48 Stücken, Netzseile."),
    100: ("Body for a 15 mm feature: the same layers with the roundels, linings, frames and panes, stepped stairs, no door leaves, arches in 36 pieces.", "Body für 15 mm: dieselben Schichten mit den Rundfeldern, Auskleidungen, Rahmen und Scheiben, gestufte Treppen, keine Türblätter, Bögen aus 36 Stücken."),
    200: ("Body for a 30 mm feature: one solid per wall and slab without roundels, ramp stairs, plain goals, arches in 36 pieces.", "Body für 30 mm: ein Körper je Wand und Decke ohne Rundfelder, Rampentreppen, schlichte Tore, Bögen aus 36 Stücken."),
    500: ("Body for a 75 mm feature: massing with single-layer walls and panes; arches in 16 pieces.", "Body für 75 mm: Massenmodell mit einschichtigen Wänden und Scheiben; Bögen aus 16 Stücken."),
}
FACES = ["-u", "+u", "-v", "+v", "-w", "+w"]
OUTER = {"wall-north": "-w", "wall-south": "+w", "wall-east": "-u", "wall-west": "+u", "roof": "+v", "soffit": "-v"}
INNER = {"pool-water": ["-u", "+u", "-w", "+w", "-v"], **{k: [f for f in FACES if f != v] for k, v in OUTER.items()}}
AREA_OVERRIDE = {}


def area_table(els, fac):
    a = {r: facade_area(fac, r) for r in ("wall-north", "wall-south", "wall-east", "wall-west")}
    a["wall-west"] += sum((o[1] - o[0]) * (o[3] - o[2]) for f in fac for o in f["ops"] if o[4] == "door")
    roof = next(e for e in els if e.id == "roof-turf")
    lc = bbox(next(e for e in els if e.id == "light-channel"))
    box = lambda l, w, h: 2 * (l * w + l * h + w * h)
    a.update(roof=abs(area(roof.poly)), glazing=glazing_area(fac), soffit=abs(area(US)) - abs(area(GF)), terrain=abs(area(SITE)), lighting=box(lc[1] - lc[0], lc[3] - lc[2], lc[5] - lc[4]), **{"pool-water": (POOL_W[1] - POOL_W[0]) * (POOL_W[3] - POOL_W[2]), "heat-pump": box(0.7, 0.6, 1.8), "pool-pump": box(0.6, 0.4, 0.4)})
    a.update(AREA_OVERRIDE)
    return a


def document():
    built = {sc: build(sc) for sc in (50, 100, 200, 500)}
    els50, fac50 = built[50]
    m = masses(els50)
    assert shell.chord(*support_moments(m), BEAM_H)[:2] == CHORD, shell.chord(*support_moments(m), BEAM_H)
    daylight()
    areas = area_table(els50, fac50)
    reps, vols = {}, {}
    ranges = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
    for sc, (els, fac) in built.items():
        reps[str(sc)] = {
            "status": "authored", "denominator": sc, "validRange": {"minDenominator": ranges[sc][0], "maxDenominator": ranges[sc][1]}, "pens": PENS[sc],
            "hatches": [{"id": i, "title": T(en, de), "pattern": p, "angleDeg": a, "spacingMm": s, "penMm": w} for i, en, de, p, a, s, w in HATCHES[sc]],
            "geometry": {"elevation": elevation(els, fac, "E", "forward", sc).out(), "front": elevation(els, fac, "F", "forward", sc).out(), "plan": top_view(els, sc).out()},
            "drawings": drawings(els, fac, sc), "decisions": rep_decisions(sc),
        }
        th = []
        for e in els:
            if e.th and e.id not in THERMAL_MERGED[sc]:
                t = {"id": "th-" + e.id, "of": e.id, "region": e.th[0]}
                if e.th[1]:
                    t["layer"] = e.th[1]
                inner = e.faces or INNER.get(e.wall or e.th[0])
                if inner:
                    t["sectionFaces"] = inner
                th.append(t)
        vols[str(sc)] = {"status": "authored", "denominator": sc, "body": [solid(e) for e in els], "thermal": th, "structure": struct_solids(sc, els), "decisions": [T(*VOL_DECISIONS[sc]), T("Thermal: every envelope solid is referenced into its region (roof, four wall orientations, glazing, soffit, terrain, pool water, plant); structure: the two bridge walls as two skins each with the skins of floor and roof per bone (east overhang, back span, west cantilever), the spine wall, the two bearing walls and the two strip foundations as supports.", "Thermik: jeder Hüllkörper ist seiner Region zugewiesen (Dach, vier Wandrichtungen, Verglasung, Untersicht, Gelände, Poolwasser, Technik); Tragwerk: die zwei Brückenwände aus je zwei Schalen mit den Schalen von Decke und Dach je Knochen (Ostüberstand, Rückfeld, Westauskragung), die Mittelwand, die zwei tragenden Wände und die zwei Streifenfundamente als Auflager.")]}
    xs = [p[0] for p in SITE]
    level = lambda en, de: [{"v": 0, "title": T("Off", "Aus")}, {"v": 1, "title": T(en, de)}]
    gfa = abs(area(GF)) + abs(area(US))
    asset = {
        "id": "corner-football-house", "category": "houses",
        "title": T("Corner House with Football Roof", "Eckhaus mit Fussballdach"),
        "summary": T("A two-storey single-family house on a street corner: every wall, floor and roof a thick EPS core between two thin reinforced concrete skins, the outer one pigmented pale terracotta with roundels pressed 30 mm into it round the whole house. Its polygonal upper storey follows the 75 degree plot corner and cantilevers 8 m as a bridge of two long walls over carport and entrance; thirteen windows in them are each placed for a bed, desk, bath, stair or seat, and both ends of this tube are open and glazed, to a loggia for three children's rooms in the east and to the master bedroom and a corner terrace in the west. The whole roof is a five-a-side football pitch of 20 x 12 m under seven identical turquoise arches with a net, reached by a stair from the terrace; a swing hangs under the cantilever over a play surface, and in the south a glass wall and a high window light the double-height dining hall, which opens to the raised terrace with the plunge pool.", "Ein zweigeschossiges Einfamilienhaus an einer Strassenecke: jede Wand, jede Decke und das Dach ein dicker EPS-Kern zwischen zwei dünnen Stahlbetonschalen, die äussere blass terrakotta pigmentiert und rund um das ganze Haus mit 30 mm tief eingedrückten Rundfeldern. Das polygonale Obergeschoss folgt der 75-Grad-Grundstücksecke und kragt als Brücke aus zwei langen Wänden 8 m über Carport und Eingang aus; dreizehn Fenster darin sind je für ein Bett, einen Schreibtisch, ein Bad, eine Treppe oder einen Sitzplatz gesetzt, und beide Enden dieser Röhre sind offen und verglast, im Osten zu einer Loggia vor drei Kinderzimmern, im Westen zum Elternzimmer und einer Eckterrasse. Das ganze Dach ist ein Kleinfeld-Fussballplatz von 20 x 12 m unter sieben gleichen türkisen Bögen mit Netz, erreichbar über eine Treppe von der Terrasse; unter der Auskragung hängt eine Schaukel über einem Fallschutzbelag, und im Süden belichten eine Glaswand und ein hohes Fenster die zweigeschossige Esshalle, die sich zur erhöhten Terrasse mit dem Tauchbecken öffnet."),
        "tags": [{"id": i, "title": T(en, de)} for i, en, de in (("house", "house", "Haus"), ("single-family", "single family", "Einfamilienhaus"), ("plain", "plain site", "ebenes Grundstück"), ("street-corner", "street corner", "Strassenecke"), ("cantilever", "cantilever", "Auskragung"), ("bridge-wall", "bridge wall", "Brückenwand"), ("flat-roof", "flat roof", "Flachdach"), ("rooftop-court", "rooftop court", "Sportfeld auf dem Dach"), ("football", "football", "Fussball"), ("pipes", "curved pipes", "geschwungene Rohre"), ("pool", "pool", "Pool"), ("swing", "swing", "Schaukel"), ("loggia", "loggia", "Loggia"), ("carport", "carport", "Carport"))],
        "provenance": {"author": "Semio staffage house authors (07)", "method": "handcrafted", "created": "2026-12-10", "references": [{"id": k, "citation": v} for k, v in REF.items()], "notes": T(f"Site block {round(max(xs) - min(xs), 2)} x {round(SITE_Z1 - SITE_Z0, 2)} m down to {Y_DATUM} m; y = 0 is the finished ground at the entrance, the ground floor lies at +0.15 m, the upper floor at +3.40 m, the pitch at +6.75 m. North is -z: the side street runs along the north, the cantilever points west (+x) to the corner street, the pool garden lies in the south (+z), the rear garden in the east. Dimensions and mass: the dimensions are those of the whole site model; the mass is the house without terrain and pool water.", f"Geländeblock {round(max(xs) - min(xs), 2)} x {round(SITE_Z1 - SITE_Z0, 2)} m bis {Y_DATUM} m; y = 0 ist das fertige Gelände am Eingang, das Erdgeschoss liegt auf +0,15 m, das Obergeschoss auf +3,40 m, das Spielfeld auf +6,75 m. Norden ist -z: die Seitenstrasse verläuft im Norden, die Auskragung zeigt nach Westen (+x) zur Eckstrasse, der Poolgarten liegt im Süden (+z), der hintere Garten im Osten. Abmessungen und Masse: die Abmessungen gelten für das ganze Geländemodell; die Masse ist das Haus ohne Gelände und Poolwasser.")},
        "dimensions": {"heightM": round(Y_FENCE - Y_DATUM, 3), "widthM": round(max(xs) - min(xs), 3), "depthM": round(SITE_Z1 - SITE_Z0, 3), "massKg": round(sum(round(v, 1) if k == "swing-seat" else round(v) for k, v in m.items()), 1)},
        "materials": MATERIALS, "rig": rig(m), "anchors": ANCHORS, "representations": reps, "symbols": [], "poses": poses(), "clips": clips(),
        "thermal": {
            "environment": {"airTempC": 24, "meanRadiantTempC": 26, "skyTempC": 8, "groundTempC": 18, "relativeHumidity": 0.5, "windMS": 2, "windDirectionDeg": 0, "solarWM2": 800, "diffuseFraction": 0.2, "pressurePa": 101325},
            "passengers": [],
            "operating": [{"id": "heat-pump", "title": T("Heat pump", "Wärmepumpe"), "levels": level("Rated", "Nennlast")}, {"id": "pool-pump", "title": T("Pool pump", "Poolpumpe"), "levels": level("Running", "In Betrieb")}, {"id": "lighting", "title": T("Lighting", "Beleuchtung"), "levels": level("On", "An")}],
            "regions": regions(areas), "emitters": [],
            "assumptions": [T("Walls, roof, soffit and glazing are conditioned elements with 21 degC inside: walls 250 mm EPS between two concrete skins (U about 0.13 W/m2K), roof 350 mm EPS (U about 0.09), floor over the open air 460 mm EPS (U about 0.07), triple glazing U about 0.6 W/m2K (EN 673).", "Wände, Dach, Untersicht und Verglasung sind konditionierte Bauteile mit 21 °C innen: Wände 250 mm EPS zwischen zwei Betonschalen (U etwa 0,13 W/m2K), Dach 350 mm EPS (U etwa 0,09), Decke über Aussenluft 460 mm EPS (U etwa 0,07), Dreifachverglasung U etwa 0,6 W/m2K (EN 673)."), T("Installed power: brine heat pump 3.0 kW electrical input (about 11 kW heat), pool filter pump 0.75 kW, lighting 1.2 kW, all estimates from manufacturers' catalogues; the casing heat of the machines is 5 to 20 % of their input. The pool is held at 26 degC.", "Installierte Leistung: Sole-Wärmepumpe 3,0 kW elektrische Aufnahme (etwa 11 kW Wärme), Pool-Filterpumpe 0,75 kW, Beleuchtung 1,2 kW, alles Schätzwerte nach Herstellerkatalogen; die Gehäusewärme der Maschinen beträgt 5 bis 20 % ihrer Aufnahme. Der Pool wird auf 26 °C gehalten.")],
        },
        "structure": {"gravityMS2": 9.81, "dynamics": "quasi-static", "supports": ["foundation-east", "foundation-west"], "clinical": False, "assumptions": [
            T(f"The upper storey is a bridge: two side walls from the soffit to the top of the parapet, {BEAM_H:.1f} m deep, each two reinforced concrete skins of 60 mm on an EPS core, gross I = {BEAM_I:.2f} m4, of which {STIFF * 100:.0f} % ({BEAM_I * STIFF:.2f} m4) is used with E = 33 GPa for cracking, creep and the windows. No window is wider than 0.6 m in the cantilevers, chords of at least 0.45 m stay above and below, and the walls are closed for 1.0 m on both sides of each support. They rest on the east bearing wall (x = {X_GF_REAR:.1f} m, pin) and the skew entrance wall (x = {XF:.2f} m on the centre line, roller) and in the back span with both skins on the skins of the ground storey walls; the back span of {XF - X_GF_REAR:.2f} m is {(XF - X_GF_REAR) / CANT:.2f} times the 8 m cantilever, the east overhang is {X_GF_REAR:.0f} m. Over the west support {CHORD[0]} bars of {CHORD[1]} mm per wall lie in the upper chord, half in each skin.", f"Das Obergeschoss ist eine Brücke: zwei Seitenwände von der Untersicht bis Oberkante Attika, {BEAM_H:.1f} m hoch, je zwei Stahlbetonschalen von 60 mm auf einem EPS-Kern, Brutto-I = {BEAM_I:.2f} m4, davon werden {STIFF * 100:.0f} % ({BEAM_I * STIFF:.2f} m4) mit E = 33 GPa für Rissbildung, Kriechen und die Fenster angesetzt. In den Auskragungen ist kein Fenster breiter als 0,6 m, darüber und darunter bleiben Gurte von mindestens 0,45 m, und beidseits jedes Auflagers sind die Wände auf 1,0 m geschlossen. Sie liegen auf der östlichen tragenden Wand (x = {X_GF_REAR:.1f} m, Festlager) und der schrägen Eingangswand (x = {XF:.2f} m in der Mittelachse, Rollenlager) und im Rückfeld mit beiden Schalen auf den Schalen der Erdgeschosswände; das Rückfeld von {XF - X_GF_REAR:.2f} m ist das {(XF - X_GF_REAR) / CANT:.2f}-Fache der 8-m-Auskragung, der Ostüberstand misst {X_GF_REAR:.0f} m. Über dem westlichen Auflager liegen je Wand {CHORD[0]} Stäbe {CHORD[1]} mm im Obergurt, je Schale die Hälfte."),
            T(f"The roof with the pitch and the upper floor are plates of two 60 mm skins on EPS. The roof is {Y_ROOF - Y_US_CEIL:.2f} m deep, {ROOF['over'][1] - ROOF['under'][0]:.2f} m of it structure, and spans at most {ROOF_SPAN:.1f} m clear: from the bridge walls to the storey-high spine wall in the middle (x = {VOID[1][0]:.2f} m to the west end), and over the dining hall between two cross walls that themselves span as wall beams, one behind the children's rooms from bridge wall to spine wall to bridge wall, one between hall and master bath from spine wall to bridge wall. With 5 kN/m2 on the pitch its lower skin needs {ROOF_STEEL:.1f} cm2/m, more than the mesh gives: bars of 10 mm every 150 mm.", f"Das Dach mit dem Spielfeld und die obere Decke sind Platten aus zwei 60-mm-Schalen auf EPS. Das Dach ist {Y_ROOF - Y_US_CEIL:.2f} m dick, davon {ROOF['over'][1] - ROOF['under'][0]:.2f} m Tragwerk, und spannt licht höchstens {ROOF_SPAN:.1f} m: von den Brückenwänden zur geschosshohen Mittelwand (x = {VOID[1][0]:.2f} m bis zum Westende) und über der Esshalle zwischen zwei Querwänden, die selbst als Wandträger spannen, eine hinter den Kinderzimmern von Brückenwand über Mittelwand zu Brückenwand, eine zwischen Halle und Elternbad von der Mittelwand zur Brückenwand. Mit 5 kN/m2 auf dem Spielfeld braucht seine untere Schale {ROOF_STEEL:.1f} cm2/m, mehr als die Matte gibt: Stäbe 10 mm alle 150 mm."),
            stability.note("corner-football-house"),
            T("Masses are the volumes of the 1:50 solids times their densities, shared between the bones by their extent along x and spread uniformly along each bone; terrain, pool shell and water belong to the site and carry no mass in the model. The skew support line is taken at its centre-line position.", "Die Massen sind die Volumen der 1:50-Körper mal ihre Dichten, nach ihrer Ausdehnung in x auf die Knochen verteilt und gleichmässig längs jedes Knochens angesetzt; Gelände, Poolschale und Wasser gehören zum Grundstück und tragen im Modell keine Masse. Die schräge Auflagerlinie wird an ihrer Lage in der Mittelachse angesetzt."),
        ]},
        "volumes": vols,
        "presentation": {"defaultPose": "self-weight", "defaultClip": "sun-and-shade", "defaultScale": 100},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "building": {
            "site": {"terrain": "plain", "access": "street", "slopePercent": 0, "terrainSolids": TERRAIN_IDS},
            "storeys": [{"id": i, "title": T(en, de), "floorLevelM": lvl, "heightM": round(h, 3), "belowGrade": False, "layout": layout(i)} for i, en, de, lvl, h in STOREYS],
            "stairs": stairs(),
            "cantilevers": [{"id": "west-cantilever", "storey": "upper-floor", "spanM": CANT, "structure": "bridge-wall", "roof": "court"}, {"id": "east-overhang", "storey": "upper-floor", "spanM": X_GF_REAR, "structure": "bridge-wall", "roof": "court"}],
            "pipes": [{"id": "turquoise-pipe", "role": "court-fence", "colour": T("turquoise blue", "Türkisblau"), "ral": "RAL 5018", "outerDiameterM": round(2 * PIPE_R, 4)}],
            "features": ["pool", "swing", "loggia", "rooftop-court"],
            "court": {"sport": "football", "lengthM": PITCH[1] - PITCH[0], "widthM": PITCH[3] - PITCH[2], "fenceHeightM": round(Y_FENCE - Y_ROOF, 3)},
            "grossFloorAreaM2": round(gfa),
        },
        "completion": "authored",
    }
    return {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset}, built, m, areas


if __name__ == "__main__":
    here = os.path.dirname(os.path.abspath(__file__))
    doc, built, m, areas = document()
    shear.set_note(doc, "corner-football-house")
    ties.set_ties(doc, "corner-football-house")
    visible.keep_visible(doc)
    with open(os.path.join(here, "🔣️.json"), "w", encoding="utf-8") as f:
        json.dump(doc, f, ensure_ascii=False, separators=(",", ":"))
        f.write("\n")
    if "--stats" in sys.argv:
        for sc, (els, fac) in built.items():
            r = doc["asset"]["representations"][str(sc)]
            print(sc, "solids", len(els), "thermal", len(doc["asset"]["volumes"][str(sc)]["thermal"]), "structure", len(doc["asset"]["volumes"][str(sc)]["structure"]), "views", [len(r["geometry"][k]) for k in ("elevation", "front", "plan")], "drawings", [(d["id"], len(d["geometry"])) for d in r["drawings"]])
        print("moments", support_moments(m), shell.chord(*support_moments(m), BEAM_H), "roof", ROOF_SPAN, ROOF_STEEL)
        print("mass", {k: round(v) for k, v in m.items()}, "areas", {k: round(v, 1) for k, v in areas.items()})
