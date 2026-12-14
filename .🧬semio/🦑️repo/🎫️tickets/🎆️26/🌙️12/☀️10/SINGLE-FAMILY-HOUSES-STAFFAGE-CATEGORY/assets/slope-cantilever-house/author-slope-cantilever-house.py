#!/usr/bin/env python3
"""✍️ Author script of the staffage asset `slope-cantilever-house`: writes `🔣️.json` next to itself (python3, stdlib only).

The hand-chosen numbers live in `model.py`, the prism geometry in `kernel.py`, the drawing set in `drawings.py`.
"""
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import model as M
from kernel import AX, PROFILE, VIEW, area, nearest, project, rect, rings_shape, rnd, shift
import drawings as D

SCALES = (50, 100, 200, 500)
FEATURE = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}
ORIGIN = {"site": (0, 0, 0), "house": (0, 0, 0), "pool-water": (0, 0, 0), "cantilever": (0, 4.9, 0)}
AXIS_NAME = {"x": "u", "y": "v", "z": "w"}


def T(en, de):
    """🌍️ A bilingual text."""
    return {"en": en, "de": de}


def pipe_frame():
    """🔴️ Foot, angle and length of the pipe bone: from the point where the pipe leaves the slope to its top, in the side elevation."""
    points, radius, theta = M.pipe_axis(41)
    foot = min(points, key=lambda p: abs(p[1] - M.terrain_y(p[0])))
    top = points[-1]
    return foot, math.degrees(math.atan2(top[1] - foot[1], top[0] - foot[0])), math.hypot(top[0] - foot[0], top[1] - foot[1]), radius * theta


PIPE_FOOT, PIPE_ANGLE, PIPE_LENGTH, PIPE_ARC = pipe_frame()


def pipe_local(p):
    """📍️ A world point in the frame of the pipe bone."""
    a = math.radians(PIPE_ANGLE)
    dx, dy = p[0] - PIPE_FOOT[0], p[1] - PIPE_FOOT[1]
    return [rnd(dx * math.cos(a) + dy * math.sin(a)), rnd(-dx * math.sin(a) + dy * math.cos(a)), rnd(p[2] - PIPE_FOOT[2])]


def pipe_sections(scale):
    """⭕️ The loft sections of the pipe at one scale."""
    count = {50: 25, 100: 17, 200: 11, 500: 7}[scale]
    return [{"at": pipe_local(p), "rx": M.PIPE_D / 2, "ry": M.PIPE_D / 2} for p in M.pipe_axis(count)[0]]


SWING_LENGTH = M.Y_SOFFIT - M.SWING_SEAT_Y
PANEL_X = M.X_GLASS - 0.035 - 0.075
PANEL_W, PANEL_H = 1.3, M.Y_CEILING - M.Y_UPPER


def moving_solids(scale):
    """🎠️ The solids of the bones that move: swing and sliding glass panels, in their bone frames."""
    level = SCALES.index(scale)
    out = []
    rope = 0.006
    seat_t = 0.03 if level < 3 else 0.08
    if level < 3:
        for name, w in (("a", 0.22), ("b", -0.22)):
            out.append({"id": f"swing-rope-{name}", "kind": "capsule", "bone": "swing-seat", "material": "steel", "role": "detail", "tone": 0.3, "p0": [0, 0, w], "p1": [rnd(SWING_LENGTH - seat_t), 0, w], "r0": rope, "r1": rope, "slender": True})
    else:
        out.append({"id": "swing-rope-a", "kind": "capsule", "bone": "swing-seat", "material": "steel", "role": "detail", "tone": 0.3, "p0": [0, 0, 0], "p1": [rnd(SWING_LENGTH - seat_t), 0, 0], "r0": rope, "r1": rope, "slender": True})
    out.append({"id": "swing-seat", "kind": "box", "bone": "swing-seat", "material": "oak", "role": "body", "tone": 0.62, "size": [seat_t, 0.2 if level < 3 else 0.24, 0.5], "transform": {"translation": [rnd(SWING_LENGTH - seat_t / 2), 0, 0]}})
    for side, sign in (("east", 1), ("west", -1)):
        bone = f"glazing-panel-{side}"
        centre = sign * PANEL_W / 2
        solid = {"id": f"{bone}-glass", "kind": "box", "bone": bone, "material": "glass", "role": "glazing", "tone": 0.32, "size": [PANEL_W - (0.0 if level <= 1 else 0.01 * level), PANEL_H, 0.048 if level < 3 else 0.06], "transform": {"translation": [centre, PANEL_H / 2, 0]}}
        if level == 3:
            solid["sheet"] = True
        out.append(solid)
    return out


def body_list(scale, prisms):
    """🧊️ The body list of one scale."""
    out = [p.solid(ORIGIN[p.bone]) for p in prisms]
    out.append({"id": "red-pipe", "kind": "loft", "bone": "pipe", "material": "red-steel", "role": "body", "tone": 0.38, "sections": pipe_sections(scale), "capStart": True, "capEnd": True})
    return out + moving_solids(scale)


REGION_FACE = {"roof": "+y", "wall-north": "-x", "wall-south": "+x", "wall-west": "-z", "wall-east": "+z", "soffit": "-y", "terrain": "+y", "pool-water": "+y"}
HEAT_PUMP = ((-7.3, -6.5), (M.Y_CELLAR, M.Y_CELLAR + 1.9), (1.6, 2.4))


def thermal_list(scale, prisms):
    """🌡️ The thermal list of one scale: the outer skins by reference, the hidden heat pump as its own solid."""
    out = []
    faces = ["-u", "+u", "-v", "+v", "-w", "+w"]
    for p in prisms:
        if p.region is None:
            continue
        item = {"id": "thermal-" + p.id, "of": p.id, "region": p.region}
        if p.face:
            keep = p.face[0] + AXIS_NAME[p.face[1]]
            item["sectionFaces"] = [f for f in faces if f != keep]
        out.append(item)
    for bone in ("glazing-panel-east", "glazing-panel-west"):
        out.append({"id": f"thermal-{bone}", "of": f"{bone}-glass", "region": "glazing"})
    (x0, x1), (y0, y1), (z0, z1) = HEAT_PUMP
    grow = FEATURE[scale] - FEATURE[50]
    out.append({"id": "thermal-heat-pump", "kind": "box", "bone": "house", "material": "steel", "role": "detail", "tone": 0.3, "size": [rnd(x1 - x0 + grow), rnd(y1 - y0), rnd(z1 - z0 + grow)], "transform": {"translation": [rnd((x0 + x1) / 2), rnd((y0 + y1) / 2), rnd((z0 + z1) / 2)]}, "region": "heat-pump"})
    return out


SUPPORTS = {"foundation-north-west": (-7.7, M.Y_CELLAR_BASE, -2.7), "foundation-north-east": (-7.7, M.Y_CELLAR_BASE, 2.7), "foundation-south-west": (-0.3, M.Y_CELLAR_BASE, -2.7), "foundation-south-east": (-0.3, M.Y_CELLAR_BASE, 2.7)}


def structure_list(scale, prisms, masses):
    """🏗️ The structure list of one scale: concrete members by reference, joints, footings and mass markers."""
    out = []
    f = FEATURE[scale]
    for p in prisms:
        if p.mat == "concrete" and p.bone in ("house", "cantilever") and "garden" not in p.id:
            out.append({"id": "member-" + p.id, "of": p.id, "member": p.bone, "part": "member"})
    out.append({"id": "member-red-pipe", "of": "red-pipe", "member": "pipe", "part": "member"})
    out.append({"id": "member-swing-rope", "of": "swing-rope-a", "member": "swing-seat", "part": "member"})
    out.append({"id": "joint-cantilever-root", "kind": "box", "bone": "cantilever", "material": "concrete", "role": "body", "tone": 0.4, "size": [rnd(0.3 + 4 * f), rnd(0.3 + 4 * f), 5.9], "transform": {"translation": [0, 0, 0]}, "member": "cantilever", "part": "joint"})
    out.append({"id": "joint-swing-pivot", "kind": "box", "bone": "swing-seat", "material": "steel", "role": "body", "tone": 0.3, "size": [rnd(0.06 + 2 * f), rnd(0.06 + 2 * f), 0.5], "transform": {"translation": [rnd(-0.03 - f), 0, 0]}, "member": "swing-seat", "part": "joint"})
    for anchor, (x, y, z) in SUPPORTS.items():
        out.append({"id": "support-" + anchor, "kind": "box", "bone": "house", "material": "concrete", "role": "body", "tone": 0.5, "size": [rnd(1.0 + 4 * f), 0.3, rnd(1.0 + 4 * f)], "transform": {"translation": [x, rnd(y - 0.05), z]}, "member": "house", "part": "support", "anchor": anchor})
    for bone in ("house", "cantilever", "pool-water"):
        kg, com = masses[bone]
        origin = ORIGIN[bone]
        out.append({"id": "mass-" + bone, "kind": "ellipsoid", "bone": bone, "material": "steel", "role": "detail", "tone": 0.2, "radii": [rnd(0.15 + 2 * f)] * 3, "transform": {"translation": [rnd(com[i] - origin[i]) for i in range(3)]}, "member": bone, "part": "mass"})
    return out


def masses_of(prisms):
    """⚖️ Mass and centre of mass per bone from the prisms of the finest scale."""
    out = {}
    for bone in ("house", "cantilever", "pool-water"):
        kg, moment = 0.0, [0.0, 0.0, 0.0]
        for p in prisms:
            if p.bone != bone:
                continue
            m = p.volume() * M.DENSITY[p.mat]
            c = p.com()
            kg += m
            moment = [moment[i] + m * c[i] for i in range(3)]
        out[bone] = (kg, [v / kg for v in moment])
    return out


def region_areas(prisms):
    """📐️ Outer area per thermal region from the prisms of the finest scale."""
    areas = {}
    for p in prisms:
        if p.region is None:
            continue
        if p.face:
            a = p.face_area(p.face)
        else:
            perimeter = sum(math.dist(p.poly[n], p.poly[(n + 1) % len(p.poly)]) for n in range(len(p.poly)))
            a = 2 * area(p.poly) + perimeter * (p.hi - p.lo)
        areas[p.region] = areas.get(p.region, 0.0) + a
    w, h = PANEL_W, PANEL_H
    areas["glazing"] += 2 * (2 * w * h + 2 * (w + h) * 0.048)
    (x0, x1), (y0, y1), (z0, z1) = HEAT_PUMP
    dx, dy, dz = x1 - x0, y1 - y0, z1 - z0
    areas["heat-pump"] = 2 * (dx * dy + dy * dz + dx * dz)
    return areas


def standard_views(scale, prisms):
    """🖼️ The three standard views of one scale: side elevation from the west, front elevation from the south, roof plan with the site."""
    geometry = {}
    moving = [("swing", "swing-seat", [s["id"] for s in moving_solids(scale) if s["bone"] == "swing-seat"], (M.SWING_X, M.SWING_SEAT_Y, M.SWING_Z), "oak", "body", 0.62, None)]
    for side, sign in (("east", 1), ("west", -1)):
        bone = f"glazing-panel-{side}"
        moving.append((bone, bone, [s["id"] for s in moving_solids(scale) if s["bone"] == bone], (PANEL_X, M.Y_UPPER + 1, sign * 0.65), "glass", "glazing", 0.32, "glazing"))
    top = M.pipe_axis(3)[0]
    for viewpoint in ("elevation", "front", "plan"):
        px, py, v = VIEW[viewpoint]
        items = []
        for p in prisms:
            if p.inside:
                continue
            rings = project(p, viewpoint)
            if rings is None:
                continue
            origin = ORIGIN[p.bone]
            geo = rings_shape(rings)
            if viewpoint == "elevation":
                geo = shift(geo, origin[0], origin[1])
            shape = {"id": p.id, "bone": p.bone, "role": "body" if p.role == "ground" else p.role, "z": 0, "filled": True, "tone": p.tone, "material": p.mat, **geo}
            if p.region:
                shape["region"] = p.region
            items.append((nearest(p, viewpoint, "forward"), shape))
        sign = 1 if viewpoint != "elevation" else -1
        for id, bone, of, at, mat, role, tone, region in moving:
            shape = {"id": id, "bone": bone, "role": role, "z": 0, "filled": True, "tone": tone, "material": mat, "kind": "body", "of": of}
            if region:
                shape["region"] = region
            items.append((sign * at[v], shape))
        items.append((1e6 if viewpoint == "front" else sign * max(sign * p[v] for p in top), {"id": "red-pipe", "bone": "pipe", "role": "body", "z": 0, "filled": True, "tone": 0.38, "material": "red-steel", "kind": "loft", "sections": pipe_sections(scale)}))
        items.sort(key=lambda item: item[0])
        shapes = []
        for n, (_, shape) in enumerate(items):
            shape["z"] = n + 1
            shapes.append(shape)
        geometry[viewpoint] = shapes
    return geometry


PENS = {50: {"body": 0.35, "detail": 0.18, "texture": 0.1, "glazing": 0.13, "ground": 0.5}, 100: {"body": 0.25, "detail": 0.13, "texture": 0.1, "glazing": 0.1, "ground": 0.35}, 200: {"body": 0.18, "detail": 0.1, "texture": 0.1, "glazing": 0.1, "ground": 0.25}, 500: {"body": 0.13, "detail": 0.1, "texture": 0.1, "glazing": 0.1, "ground": 0.18}}
RANGE = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}


def representation(scale, prisms):
    """🗺️ The authored representation of one scale."""
    name = f"1:{scale}"
    detail = {
        50: T("walls in two layers (insulation with render, concrete), window frames, stair treads, pool coping and the paving fields", "Wände in zwei Schichten (Dämmung mit Putz, Beton), Fensterrahmen, Stufen, Beckenrand und Belagsfelder"),
        100: T("walls as structural concrete and insulation, glazing as plain panes, the stair in doubled steps", "Wände als Tragbeton und Dämmung, Verglasung als glatte Scheiben, die Treppe in doppelten Stufen"),
        200: T("walls as one solid plate of 0.40 m, stairs as ramps, the main partitions only", "Wände als eine massive Platte von 0,40 m, Treppen als Rampen, nur die Haupttrennwände"),
        500: T("a massing of plates and slabs with the large openings and the rows of tiny windows as recessed panes, the pipe as one stroke of its true diameter", "eine Baumasse aus Scheiben und Platten mit den grossen Öffnungen und den Reihen kleiner Fenster als zurückgesetzte Scheiben, das Rohr als ein Strich in wahrem Durchmesser"),
    }[scale]
    decisions = {
        "silhouette": T(f"At {name} the house reads as the long upper box that shoots 10 m out over the falling slope above the low bar across the hill, on its cut site block: side elevation from the west, front elevation from the south (downhill), plan from above with the plot.", f"Bei {name} liest sich das Haus als langer oberer Kasten, der 10 m über den fallenden Hang auskragt, über dem niedrigen Riegel quer zum Hang, auf seinem geschnittenen Geländeblock: Seitenansicht von Westen, Vorderansicht von Süden (talseits), Grundriss von oben mit dem Grundstück."),
        "retained": T(f"Retained: {detail['en']}; the terrain block with terrace, pool and the red pipe.", f"Beibehalten: {detail['de']}; der Geländeblock mit Terrasse, Pool und dem roten Rohr."),
        "merged": T("Every element is the projection of the solid of the same id of this scale's body, so drawing and model are one definition.", "Jedes Element ist die Projektion des Körpers gleicher Kennung im Modell dieses Massstabs, Zeichnung und Modell sind eine Definition."),
        "omitted": T("Interior parts hidden behind the envelope are left to the floor plans and sections of the drawing set.", "Innenteile hinter der Hülle bleiben den Grundrissen und Schnitten des Plansatzes überlassen."),
        "thinElements": T("Glass railing, swing ropes and glass panes keep their true thickness; the ropes are drawn as strokes.", "Glasgeländer, Schaukelseile und Scheiben behalten ihre wahre Stärke; die Seile sind als Striche gezeichnet."),
        "hatching": T("Hatches mark cut material in the sections and floor plans only: concrete stippled, insulation diagonal, ground dotted.", "Schraffuren bezeichnen nur geschnittenes Material in Schnitten und Grundrissen: Beton gepunktet, Dämmung diagonal, Erdreich gestreut."),
        "styles": T("Realistic style: grey tones per material, the pipe darker as the one coloured part (signal red RAL 3001).", "Realistischer Stil: Grautöne je Material, das Rohr dunkler als einziges farbiges Teil (Signalrot RAL 3001)."),
        "overlays": T("Thermal regions follow the envelope (roof, four wall orientations, glazing, soffit, terrain, pool water); the structural views colour the cantilever, the pipe and the swing.", "Die thermischen Regionen folgen der Hülle (Dach, vier Wandorientierungen, Verglasung, Untersicht, Gelände, Poolwasser); die Tragwerksansichten färben Auskragung, Rohr und Schaukel."),
    }
    return {"status": "authored", "denominator": scale, "validRange": {"minDenominator": RANGE[scale][0], "maxDenominator": RANGE[scale][1]}, "pens": PENS[scale], "hatches": D.hatches(scale), "geometry": standard_views(scale, prisms), "drawings": D.drawing_set(scale, prisms, M.pipe_axis(41)[0], {bone: [s["id"] for s in moving_solids(scale) if s["bone"] == bone] for bone in ("swing-seat", "glazing-panel-east", "glazing-panel-west")}), "decisions": decisions}


def volume(scale, prisms, masses):
    """🧊️ The authored volume of one scale."""
    decisions = {
        50: [T("Smallest feature 7.5 mm: exterior walls are 150 mm insulation outside 250 mm concrete, floors and roofs a concrete slab with its build-up, glazing a 48 mm triple unit in 70 mm frames (the glass front of the cantilever frameless), both flights with every tread, the pool with coping, steps and overflow gutter, the terrace with its paving and lawn fields.", "Kleinstes Merkmal 7,5 mm: Aussenwände sind 150 mm Dämmung vor 250 mm Beton, Decken und Dächer eine Betonplatte mit Aufbau, Verglasung ein 48-mm-Dreifachglas in 70-mm-Rahmen (die Glasfront der Auskragung rahmenlos), beide Treppenläufe mit jeder Stufe, der Pool mit Randstein, Stufen und Überlaufrinne, die Terrasse mit Belags- und Rasenfeldern.")],
        100: [T("Smallest feature 15 mm: walls stay two layers, slabs and roofs are one plate, panes have no frames, the flights have half as many steps, doors and fittings are left out, the terrace paving is one field.", "Kleinstes Merkmal 15 mm: Wände bleiben zweischichtig, Decken und Dächer sind eine Platte, Scheiben haben keine Rahmen, die Läufe halb so viele Stufen, Türen und Einbauten entfallen, der Terrassenbelag ist ein Feld.")],
        200: [T("Smallest feature 30 mm: walls are one 0.40 m plate, flights are wedges, partitions are 0.20 m plates without doors, the terrace is one block, the pool a shell with floor and water.", "Kleinstes Merkmal 30 mm: Wände sind eine 0,40-m-Platte, Läufe sind Keile, Trennwände 0,20-m-Platten ohne Türen, die Terrasse ist ein Block, der Pool eine Schale mit Boden und Wasser.")],
        500: [T("Smallest feature 75 mm: the house is a shell of plates and slabs without interior, the tiny 400 mm windows carry 100 mm glass blocks and the large openings one recessed pane each, the pool is a block under its water, the pipe keeps its true 273 mm in seven sections, the swing is one rope and a seat.", "Kleinstes Merkmal 75 mm: Das Haus ist eine Schale aus Scheiben und Platten ohne Inneres, die kleinen 400-mm-Fenster tragen 100-mm-Glaskörper und die grossen Öffnungen je eine zurückgesetzte Scheibe, der Pool ist ein Block unter seinem Wasser, das Rohr behält seine wahren 273 mm in sieben Schnitten, die Schaukel ist ein Seil und ein Sitz.")],
    }[scale]
    return {"status": "authored", "denominator": scale, "body": body_list(scale, prisms), "thermal": thermal_list(scale, prisms), "structure": structure_list(scale, prisms, masses), "decisions": decisions}


def materials():
    """🧱️ The materials of the asset."""
    def mat(id, en, de, emissivity, absorptivity, density, conductivity, heat, reference, modulus=None, strength=None, source="literature"):
        out = {"id": id, "title": T(en, de), "emissivity": emissivity, "solarAbsorptivity": absorptivity, "densityKgM3": density, "conductivityWmK": conductivity, "specificHeatJKgK": heat}
        if modulus:
            out["elasticModulusPa"] = modulus
        if strength:
            out["strengthPa"] = strength
        return {**out, "source": source, "reference": reference}
    return [
        mat("concrete", "Reinforced concrete C30/37", "Stahlbeton C30/37", 0.93, 0.65, 2500, 2.3, 1000, "en-1992-1-1", 33e9, 30e6),
        mat("insulation", "Mineral wool facade insulation with white mineral render", "Mineralwolle-Fassadendämmung mit weissem mineralischem Putz", 0.9, 0.3, 120, 0.035, 1030, "en-iso-6946"),
        mat("glass", "Triple glazing unit 4-16-4-16-4, argon, two low-e coatings", "Dreifach-Isolierglas 4-16-4-16-4, Argon, zwei Low-E-Schichten", 0.84, 0.12, 2500, 1.0, 750, "en-673", 70e9),
        mat("red-steel", "Steel S355 circular hollow section, coated signal red RAL 3001", "Stahl S355 Rundhohlprofil, signalrot RAL 3001 beschichtet", 0.9, 0.75, 7850, 50, 460, "en-10210-2", 210e9, 355e6),
        mat("steel", "Galvanised steel (ropes, cabinet)", "Verzinkter Stahl (Seile, Gehäuse)", 0.28, 0.5, 7850, 50, 460, "en-10210-2", 210e9, 235e6),
        mat("aluminium", "Anodised aluminium window frame, thermally broken", "Eloxierter Aluminium-Fensterrahmen, thermisch getrennt", 0.8, 0.45, 2700, 160, 880, "en-673", 70e9),
        mat("oak", "Oak, oiled", "Eiche, geölt", 0.9, 0.6, 700, 0.18, 1600, "en-iso-6946", 11e9),
        mat("screed", "Floor build-up: impact insulation, heating screed and finish", "Bodenaufbau: Trittschalldämmung, Heizestrich und Belag", 0.9, 0.6, 1400, 0.8, 1000, "en-iso-6946"),
        mat("gravel", "Flat roof build-up: insulation, membrane and gravel ballast", "Flachdachaufbau: Dämmung, Abdichtung und Kiesschüttung", 0.92, 0.55, 1700, 0.7, 900, "en-iso-6946"),
        mat("drywall", "Metal stud partition with gypsum board", "Metallständerwand mit Gipsplatten", 0.9, 0.3, 300, 0.25, 1000, "en-iso-6946"),
        mat("soil", "Soil", "Erdreich", 0.94, 0.75, 1800, 1.5, 1000, "en-iso-13370"),
        mat("lawn", "Lawn on topsoil", "Rasen auf Oberboden", 0.96, 0.75, 1800, 1.2, 1100, "en-iso-13370"),
        mat("paving", "Light natural stone paving", "Heller Natursteinbelag", 0.92, 0.45, 2300, 1.7, 900, "en-iso-13370"),
        mat("water", "Pool water", "Poolwasser", 0.96, 0.9, 1000, 0.6, 4186, "en-iso-13370"),
    ]


def references():
    """📚️ The sources of the asset."""
    return [
        {"id": "en-1991-1-1", "citation": "EN 1991-1-1:2002 Eurocode 1, densities, self-weight, imposed loads for buildings: category A floors 2.0 kN/m2, balconies 4.0 kN/m2."},
        {"id": "en-1991-1-3", "citation": "EN 1991-1-3:2003 Eurocode 1, snow loads (1.0 kN/m2 on the roof, illustrative lowland value)."},
        {"id": "en-1991-1-4", "citation": "EN 1991-1-4:2005 Eurocode 1, wind actions (0.6 kN/m2 peak velocity pressure, illustrative)."},
        {"id": "en-1992-1-1", "citation": "EN 1992-1-1:2004 Eurocode 2, design of concrete structures: C30/37, E_cm 33 GPa, deep beams and wall beams, deflection limit span/250."},
        {"id": "en-10210-2", "citation": "EN 10210-2:2019 Hot finished steel structural hollow sections: CHS 273 x 12.5, A 102 cm2, I 8697 cm4, 80.3 kg/m."},
        {"id": "en-iso-6946", "citation": "EN ISO 6946:2017 Building components, thermal resistance and thermal transmittance (surface resistances 0.13, 0.10, 0.17 and 0.04 m2K/W)."},
        {"id": "en-iso-13370", "citation": "EN ISO 13370:2017 Thermal performance of buildings, heat transfer via the ground."},
        {"id": "en-673", "citation": "EN 673:2011 Glass in building, thermal transmittance: triple glazing with argon and two low-e coatings U_g 0.6 W/m2K."},
        {"id": "din-18065", "citation": "DIN 18065:2020 Stairs in buildings: rise at most 0.19 m, going at least 0.26 m, 2R + G = 0.59 to 0.65 m, width at least 0.80 m in dwellings."},
        {"id": "neufert", "citation": "Neufert, Architects' Data, 5th edition 2019: room sizes of dwellings, door sizes 0.9 x 2.1 m, private pools, swings."},
        {"id": "en-14511", "citation": "EN 14511:2018 Heat pumps, rating: a brine-water unit of 12 kW heating capacity draws about 3 kW electrical input at B0/W35."},
    ]


def thermal_model(areas):
    """🌡️ The thermal model: envelope regions, terrain, pool and the hidden heat pump."""
    def layer(id, en, de, kind, material, resistance, capacity, reference):
        return {"id": id, "title": T(en, de), "kind": kind, "material": material, "resistanceM2KW": resistance, "heatCapacityJM2K": capacity, "source": "literature", "reference": reference}
    interior = {"interiorTempC": 21, "interiorFilmM2KW": 0.13}
    wall_layer = lambda: [layer("wall-build-up", "250 mm concrete, 150 mm mineral wool, render (U 0.22 W/m2K)", "250 mm Beton, 150 mm Mineralwolle, Putz (U 0,22 W/m2K)", "insulation", "insulation", 4.38, 20000, "en-iso-6946")]
    def region(id, en, de, kind, model, material, length, geometry, sky, layers, capacity, reference, **extra):
        return {"id": id, "title": T(en, de), "kind": kind, "model": model, "material": material, "areaM2": round(areas[id], 2), "characteristicLengthM": length, "geometry": geometry, "skyViewFactor": sky, "layers": layers, "heatCapacityJM2K": capacity, **extra, "source": "authored-estimate", "reference": reference}
    regions = [
        region("roof", "Flat roofs with gravel", "Flachdächer mit Kies", "surface", "conditioned", "gravel", 6.0, "horizontal-plate-up", 1.0, [layer("roof-build-up", "220 mm concrete, 200 mm insulation, membrane, gravel (U 0.16 W/m2K)", "220 mm Beton, 200 mm Dämmung, Abdichtung, Kies (U 0,16 W/m2K)", "insulation", "gravel", 6.1, 60000, "en-iso-6946")], 60000, "en-iso-6946", conditioned={"interiorTempC": 21, "interiorFilmM2KW": 0.10}),
        region("wall-north", "North walls (uphill)", "Nordwände (bergseits)", "wall", "conditioned", "insulation", 3.9, "vertical-plate", 0.5, wall_layer(), 20000, "en-iso-6946", conditioned=interior),
        region("wall-south", "South walls (downhill)", "Südwände (talseits)", "wall", "conditioned", "insulation", 3.0, "vertical-plate", 0.5, wall_layer(), 20000, "en-iso-6946", conditioned=interior),
        region("wall-west", "West wall with the bridge wall", "Westwand mit der Brückenwand", "wall", "conditioned", "insulation", 3.9, "vertical-plate", 0.5, wall_layer(), 20000, "en-iso-6946", conditioned=interior),
        region("wall-east", "East walls with the bridge wall", "Ostwände mit der Brückenwand", "wall", "conditioned", "insulation", 3.9, "vertical-plate", 0.5, wall_layer(), 20000, "en-iso-6946", conditioned=interior),
        region("glazing", "Triple glazing (U 0.6 W/m2K)", "Dreifachverglasung (U 0,6 W/m2K)", "glazing", "conditioned", "glass", 2.7, "vertical-plate", 0.5, [layer("triple-unit", "Triple unit 4-16-4-16-4 argon", "Dreifachglas 4-16-4-16-4 Argon", "glass", "glass", 1.5, 22500, "en-673")], 22500, "en-673", conditioned=interior),
        region("soffit", "Cantilever soffit with recessed LED downlights", "Untersicht der Auskragung mit eingelassenen LED-Leuchten", "wall", "conditioned", "concrete", 5.2, "horizontal-plate-down", 0.0, [layer("soffit-build-up", "250 mm concrete under 150 mm floor build-up with insulation (U 0.25 W/m2K)", "250 mm Beton unter 150 mm Bodenaufbau mit Dämmung (U 0,25 W/m2K)", "insulation", "concrete", 3.79, 300000, "en-iso-6946")], 300000, "en-iso-6946", conditioned={"interiorTempC": 21, "interiorFilmM2KW": 0.17}, ratedPowerW=400, ratedPowerBasis="electrical-input"),
        region("terrain", "Terrain: lawn and paving", "Gelände: Rasen und Belag", "surface", "passive", "lawn", 20.0, "horizontal-plate-up", 0.9, [], 400000, "en-iso-13370"),
        region("pool-water", "Pool water with its circulation pump", "Poolwasser mit seiner Umwälzpumpe", "water", "passive", "water", 3.25, "horizontal-plate-up", 0.9, [], 5860000, "en-iso-13370", ratedPowerW=750, ratedPowerBasis="electrical-input"),
        region("heat-pump", "Brine-water heat pump in the cellar", "Sole-Wasser-Wärmepumpe im Keller", "engine", "operating", "steel", 1.9, "vertical-plate", 0.0, [], 8000, "en-14511", operating={"key": "heat-pump", "heatW": 250}, ratedPowerW=3000, ratedPowerBasis="electrical-input", hidden=T("The heat pump stands in the technical room of the cellar, behind the cellar walls and below the terrain.", "Die Wärmepumpe steht im Technikraum des Kellers, hinter den Kellerwänden und unter dem Gelände.")),
    ]
    return {
        "environment": {"airTempC": 0, "meanRadiantTempC": 0, "skyTempC": -12, "groundTempC": 4, "relativeHumidity": 0.8, "windMS": 3, "windDirectionDeg": 90, "solarWM2": 400, "diffuseFraction": 0.25, "pressurePa": 101325},
        "passengers": [],
        "operating": [{"id": "heat-pump", "title": T("Heat pump", "Wärmepumpe"), "levels": [{"v": 0, "title": T("Off", "Aus")}, {"v": 1, "title": T("Rated", "Nennbetrieb")}]}],
        "regions": regions,
        "emitters": [],
        "assumptions": [
            T("Winter reference case: air 0 degC, sky -12 degC, ground 4 degC, wind 3 m/s from the west, 400 W/m2 normal irradiance; interior 21 degC.", "Winter-Referenzfall: Luft 0 °C, Himmel -12 °C, Erdreich 4 °C, Wind 3 m/s aus Westen, 400 W/m2 Normalstrahlung; Innenraum 21 °C."),
            T("Each envelope region is one composite layer with the resistance of its build-up; the areas are the outer faces of the 1:50 model. Total installed power: heat pump 3.0 kW electrical input, pool pump 0.75 kW, lighting of the soffit 0.4 kW (authored estimates).", "Jede Hüllregion ist eine zusammengesetzte Schicht mit dem Widerstand ihres Aufbaus; die Flächen sind die Aussenflächen des 1:50-Modells. Installierte Leistung: Wärmepumpe 3,0 kW elektrisch, Poolpumpe 0,75 kW, Beleuchtung der Untersicht 0,4 kW (Schätzwerte)."),
        ],
    }


SUN = {"roof": 1.0, "wall-north": 0.0, "wall-south": 1.0, "wall-west": 0.3, "wall-east": 0.3, "glazing": 0.8, "soffit": 0.0, "terrain": 0.8, "pool-water": 1.0, "heat-pump": 0.0}
"""☀️ Sunlit share of every region at noon."""


def binding(sun=None):
    """🌬️ The thermal binding of a pose."""
    sun = sun or SUN
    return {"operating": {"heat-pump": 1}, "regions": {id: {"exposedFraction": 0.0 if id == "heat-pump" else 1.0, "sunlitFraction": share} for id, share in sun.items()}, "emitters": {}}


CANT_LEN = M.X_BOX[1]
WIDTH_IN = M.Z_BOX[1] - M.Z_BOX[0] - 2 * M.T_WALL
LIVE_FLOOR = 2000 * WIDTH_IN
LIVE_LOGGIA = 4000 * WIDTH_IN
SNOW = 1000 * (M.Z_BOX[1] - M.Z_BOX[0])
WIND = 600 * (M.Y_PARAPET - M.Y_SOFFIT)


def poses():
    """🧍️ The named poses: load cases, open glazing, swing out."""
    def pose(id, en, de, den, dde, bones=None, loads=None):
        return {"id": id, "title": T(en, de), "description": T(den, dde), "bones": bones or {}, "ground": "authored", "contacts": [], "thermal": binding(), "loads": loads or []}
    def line(id, kind, en, de, a, b, wy, reference, wz=None):
        d = {"bone": "cantilever", "fromM": a, "toM": b, "wxNPerM": 0, "wyNPerM": wy}
        if wz is not None:
            d["wzNPerM"] = wz
        return {"id": id, "kind": kind, "title": T(en, de), "fxN": 0, "fyN": 0, "distributed": d, "source": "literature", "reference": reference}
    def point(id, kind, en, de, anchor, fy, reference, source="literature"):
        return {"id": id, "kind": kind, "title": T(en, de), "anchor": anchor, "fxN": 0, "fyN": fy, "source": source, "reference": reference}
    live = [
        line("live-floor", "live", "Imposed load on the cantilever floor, 2.0 kN/m2", "Nutzlast auf dem Boden der Auskragung, 2,0 kN/m2", 0, M.X_GLASS, -LIVE_FLOOR, "en-1991-1-1"),
        line("live-loggia", "live", "Imposed load on the loggia, 4.0 kN/m2", "Nutzlast auf der Loggia, 4,0 kN/m2", M.X_GLASS, CANT_LEN, -LIVE_LOGGIA, "en-1991-1-1"),
        point("live-back-span", "live", "Imposed load on the back span floor, 2.0 kN/m2", "Nutzlast auf dem Boden des Rückfelds, 2,0 kN/m2", "back-span-centre", -2000 * WIDTH_IN * 8, "en-1991-1-1"),
        point("live-ground-floor", "live", "Imposed load on the ground floor, 2.0 kN/m2", "Nutzlast im Erdgeschoss, 2,0 kN/m2", "bar-centre", -2000 * 7.2 * 13.2, "en-1991-1-1"),
    ]
    snow = [
        line("snow-cantilever", "snow", "Snow on the cantilever roof, 1.0 kN/m2", "Schnee auf dem Dach der Auskragung, 1,0 kN/m2", 0, CANT_LEN, -SNOW, "en-1991-1-3"),
        point("snow-back-span", "snow", "Snow on the back span roof", "Schnee auf dem Dach des Rückfelds", "back-span-centre", -SNOW * 8, "en-1991-1-3"),
        point("snow-bar", "snow", "Snow on the bar roof", "Schnee auf dem Riegeldach", "bar-centre", -1000 * 8 * 8, "en-1991-1-3"),
    ]
    wind = [line("wind-west", "wind", "Wind from the west on the bridge wall, 0.6 kN/m2", "Wind von Westen auf die Brückenwand, 0,6 kN/m2", 0, CANT_LEN, 0, "en-1991-1-4", wz=WIND)]
    child = [point("child-on-swing", "occupant", "Child on the swing, 40 kg", "Kind auf der Schaukel, 40 kg", "swing-seat-centre", -392, "neufert", "authored-estimate")]
    return [
        pose("self-weight", "Self-weight", "Eigengewicht", "The house under its own weight: the bridge walls carry the 10 m cantilever back over the downhill wall of the lower storey.", "Das Haus unter Eigengewicht: Die Brückenwände tragen die 10-m-Auskragung über die Talwand des Untergeschosses zurück."),
        pose("live-load", "Live load", "Nutzlast", "Imposed loads of category A on the floors and 4.0 kN/m2 on the loggia at the cantilever tip.", "Nutzlasten der Kategorie A auf den Böden und 4,0 kN/m2 auf der Loggia an der Kragspitze.", loads=live),
        pose("snow", "Snow", "Schnee", "1.0 kN/m2 of snow on the flat roofs.", "1,0 kN/m2 Schnee auf den Flachdächern.", loads=snow),
        pose("wind", "Wind from the west", "Wind von Westen", "0.6 kN/m2 peak pressure on the west bridge wall bends the cantilever sideways.", "0,6 kN/m2 Spitzendruck auf die westliche Brückenwand biegt die Auskragung seitlich.", loads=wind),
        pose("glazing-open", "Glazing open", "Verglasung offen", "The two middle panels of the glazed front slide behind the fixed outer panels and open the living room to the loggia.", "Die beiden mittleren Flügel der Glasfront gleiten hinter die festen äusseren Flügel und öffnen den Wohnraum zur Loggia.", bones={"glazing-panel-east": {"dx": 1.25}, "glazing-panel-west": {"dx": -1.25}}),
        pose("swing-out", "Swing out", "Schaukel ausgelenkt", "The swing under the cantilever at 25 degrees with a child on the seat.", "Die Schaukel unter der Auskragung bei 25 Grad mit einem Kind auf dem Sitz.", bones={"swing-seat": {"angleDeg": 25}}, loads=child),
    ]


def clips():
    """🎞️ The clips: sun and shade, swing, doors open, load ramp."""
    def clip(id, en, de, den, dde, duration, loop, keys, phases, events, tracks):
        return {"id": id, "title": T(en, de), "description": T(den, dde), "durationS": duration, "fps": 30, "loop": loop, "rootMotion": "none", "keys": keys, "contacts": [], "phases": phases, "events": events, "tracks": tracks}
    def track(target, values, duration):
        return {"target": target, "ease": "smooth", "keys": [{"t": round(duration * n / (len(values) - 1), 3), "v": v} for n, v in enumerate(values)]}
    day = 12
    sun = [track("region:wall-east:sunlitFraction", [0.9, 0.5, 0.0, 0.0, 0.9], day), track("region:wall-west:sunlitFraction", [0.0, 0.0, 0.5, 0.9, 0.0], day), track("region:wall-south:sunlitFraction", [0.3, 1.0, 1.0, 0.3, 0.3], day), track("region:glazing:sunlitFraction", [0.3, 0.8, 0.8, 0.3, 0.3], day), track("region:roof:sunlitFraction", [0.6, 1.0, 1.0, 0.6, 0.6], day), track("region:terrain:sunlitFraction", [0.5, 0.8, 0.7, 0.4, 0.5], day), track("region:pool-water:sunlitFraction", [0.2, 1.0, 1.0, 0.6, 0.2], day)]
    period = round(2 * math.pi * math.sqrt(SWING_LENGTH / 9.81), 2)
    return [
        clip("sun-and-shade", "Sun and shade over a day", "Sonne und Schatten über einen Tag", "The sun moves from the east walls over the south front to the west bridge wall; the soffit stays in shade.", "Die Sonne wandert von den Ostwänden über die Südfront zur westlichen Brückenwand; die Untersicht bleibt im Schatten.", day, True, [{"t": 0, "pose": "self-weight", "ease": "smooth"}, {"t": day, "pose": "self-weight", "ease": "smooth"}], [{"id": "morning", "fromS": 0, "toS": 6, "title": T("Morning to noon", "Morgen bis Mittag")}, {"id": "afternoon", "fromS": 6, "toS": day, "title": T("Afternoon to evening", "Nachmittag bis Abend")}], [{"t": 3, "kind": "thermal", "title": T("Noon: south front in full sun", "Mittag: Südfront in voller Sonne")}], sun),
        clip("swing", "Swing", "Schaukeln", f"The swing is a pendulum of {SWING_LENGTH:.2f} m under the soffit with a period of {period} s.", f"Die Schaukel ist ein Pendel von {SWING_LENGTH:.2f} m unter der Untersicht mit einer Periode von {period} s.".replace(".", ",", 2), period, True, [{"t": 0, "pose": "swing-out", "ease": "smooth", "bones": {"swing-seat": {"angleDeg": 25}}}, {"t": round(period / 2, 3), "pose": "swing-out", "ease": "smooth", "bones": {"swing-seat": {"angleDeg": -25}}}, {"t": period, "pose": "swing-out", "ease": "smooth", "bones": {"swing-seat": {"angleDeg": 25}}}], [{"id": "forth", "fromS": 0, "toS": round(period / 2, 3), "title": T("Forth", "Hin")}, {"id": "back", "fromS": round(period / 2, 3), "toS": period, "title": T("Back", "Zurück")}], [{"t": round(period / 4, 3), "kind": "motion", "title": T("Lowest point, highest speed", "Tiefster Punkt, höchste Geschwindigkeit")}], []),
        clip("doors-open", "Sliding glazing opens", "Schiebeverglasung öffnet", "The two middle panels slide 1.25 m in their tracks behind the fixed panels.", "Die beiden mittleren Flügel gleiten 1,25 m in ihren Schienen hinter die festen Flügel.", 6, False, [{"t": 0, "pose": "glazing-open", "ease": "smooth", "bones": {"glazing-panel-east": {"dx": 0}, "glazing-panel-west": {"dx": 0}}}, {"t": 6, "pose": "glazing-open", "ease": "smooth", "bones": {"glazing-panel-east": {"dx": 1.25}, "glazing-panel-west": {"dx": -1.25}}}], [{"id": "slide", "fromS": 0, "toS": 6, "title": T("Slide", "Schieben")}], [{"t": 6, "kind": "motion", "title": T("Fully open", "Ganz offen")}], []),
        clip("load-ramp", "Live load ramps up", "Nutzlast baut sich auf", "The imposed loads grow from nothing to their full value; the hogging moment over the downhill wall grows with them.", "Die Nutzlasten wachsen von null auf ihren vollen Wert; das Stützmoment über der Talwand wächst mit.", 6, False, [{"t": 0, "pose": "live-load", "ease": "smooth"}, {"t": 6, "pose": "live-load", "ease": "smooth"}], [{"id": "ramp", "fromS": 0, "toS": 4, "title": T("Ramp", "Aufbau")}, {"id": "hold", "fromS": 4, "toS": 6, "title": T("Hold", "Halten")}], [{"t": 4, "kind": "load-on", "title": T("Imposed load at full value", "Nutzlast vollständig")}], [track(f"load:{id}", [0, 1, 1], 6) for id in ("live-floor", "live-loggia", "live-back-span", "live-ground-floor")]),
    ]


def rig(masses):
    """🦴️ The rig: site, house, cantilever, swing, glazing track with two sliding panels, pipe, pool water."""
    def bone(id, parent, en, de, x, y, length, joint, **extra):
        return {"id": id, "parent": parent, "title": T(en, de), "x": rnd(x), "y": rnd(y), "angleDeg": extra.pop("angleDeg", 0), "lengthM": rnd(length), "joint": joint, **extra}
    def mass(kg, x, y, distribution, source="authored-estimate", reference="en-1991-1-1"):
        return {"kg": round(kg, 1), "comX": rnd(x), "comY": rnd(y), "distribution": distribution, "source": source, "reference": reference}
    fixed = {"type": "fixed"}
    house_kg, house_com = masses["house"]
    cant_kg, cant_com = masses["cantilever"]
    water_kg, water_com = masses["pool-water"]
    walls = 2 * M.T_RC * (M.Y_PARAPET - M.Y_SOFFIT)
    inertia = 2 * M.T_RC * (M.Y_PARAPET - M.Y_SOFFIT) ** 3 / 12
    pipe_kg = 80.3 * PIPE_ARC
    points = [pipe_local(p) for p in M.pipe_axis(41)[0]]
    return {"kind": "structural", "root": "site", "bones": [
        bone("site", None, "Site: the plot with its terrain (fixed root)", "Grundstück mit seinem Gelände (feste Wurzel)", 0, 0, 0, fixed),
        bone("house", "site", "House: cellar, lower storey and the back span of the upper box", "Haus: Keller, Untergeschoss und das Rückfeld des oberen Kastens", 0, 0, 0, fixed, mass=mass(house_kg, house_com[0], house_com[1], "point")),
        bone("cantilever", "house", "Cantilever: 10 m of the upper box carried by two bridge walls", "Auskragung: 10 m des oberen Kastens, getragen von zwei Brückenwänden", 0, ORIGIN["cantilever"][1], CANT_LEN, fixed, mass=mass(cant_kg, cant_com[0], cant_com[1] - ORIGIN["cantilever"][1], "uniform"), section={"areaM2": round(walls, 4), "secondMomentM4": round(inertia, 4), "extremeFibreM": (M.Y_PARAPET - M.Y_SOFFIT) / 2, "material": "concrete", "title": T("Two storey-high bridge walls 250 x 3700 mm, C30/37", "Zwei geschosshohe Brückenwände 250 x 3700 mm, C30/37")}),
        bone("swing-seat", "cantilever", "Swing: two ropes and a seat under the soffit", "Schaukel: zwei Seile und ein Sitz unter der Untersicht", M.SWING_X, M.Y_SOFFIT - ORIGIN["cantilever"][1], SWING_LENGTH, {"type": "revolute", "minDeg": -40, "maxDeg": 40}, z=M.SWING_Z, angleDeg=-90, mass=mass(9.0, SWING_LENGTH, 0, "point", reference="neufert")),
        bone("glazing-track", "cantilever", "Track of the sliding glazing across the box", "Schiene der Schiebeverglasung quer zum Kasten", PANEL_X, M.Y_UPPER - ORIGIN["cantilever"][1], 0, fixed, abductionDeg=90),
        bone("glazing-panel-east", "glazing-track", "East sliding glass panel", "Östlicher Glasschiebeflügel", 0, 0, 0, {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": 1.25}, mass=mass(175, 0.65, PANEL_H / 2, "point", reference="en-673")),
        bone("glazing-panel-west", "glazing-track", "West sliding glass panel", "Westlicher Glasschiebeflügel", 0, 0, 0, {"type": "prismatic", "axisDeg": 0, "minM": -1.25, "maxM": 0}, mass=mass(175, -0.65, PANEL_H / 2, "point", reference="en-673")),
        bone("pipe", "site", "Signal-red pipe: a curved prop from the slope to the cantilever tip", "Signalrotes Rohr: eine geschwungene Stütze vom Hang zur Kragspitze", PIPE_FOOT[0], PIPE_FOOT[1], PIPE_LENGTH, fixed, z=rnd(PIPE_FOOT[2]), angleDeg=round(PIPE_ANGLE, 3), mass=mass(pipe_kg, sum(p[0] for p in points) / len(points), sum(p[1] for p in points) / len(points), "uniform", "literature", "en-10210-2"), section={"areaM2": 0.01023, "secondMomentM4": 0.00008697, "extremeFibreM": 0.1365, "material": "red-steel", "title": T("CHS 273 x 12.5, S355", "Rundrohr 273 x 12,5, S355")}),
        bone("pool-water", "site", "Pool water", "Poolwasser", 0, 0, 0, fixed, mass=mass(water_kg, water_com[0], water_com[1], "point")),
    ]}, house_kg + cant_kg + water_kg + pipe_kg + 9.0 + 350


def anchors(masses):
    """📍️ Supports at the foundations and the load points."""
    out = []
    names = {"foundation-north-west": ("north-west corner of the cellar", "Nordwestecke des Kellers"), "foundation-north-east": ("north-east corner of the cellar", "Nordostecke des Kellers"), "foundation-south-west": ("south-west corner of the cellar", "Südwestecke des Kellers"), "foundation-south-east": ("south-east corner of the cellar", "Südostecke des Kellers")}
    for id, (x, y, z) in SUPPORTS.items():
        out.append({"id": id, "bone": "house", "x": x, "y": y, "z": z, "kind": "support", "title": T(f"Strip foundation at the {names[id][0]}, pin", f"Streifenfundament an der {names[id][1]}, Festlager"), "support": "pin"})
    out.append({"id": "back-span-centre", "bone": "house", "x": -4.0, "y": M.Y_UPPER, "z": 0, "kind": "load", "title": T("Centre of the back span floor", "Mitte des Rückfeldbodens")})
    out.append({"id": "bar-centre", "bone": "house", "x": -4.0, "y": M.Y_GROUND, "z": 4.0, "kind": "load", "title": T("Centre of the ground floor", "Mitte des Erdgeschosses")})
    out.append({"id": "swing-seat-centre", "bone": "swing-seat", "x": rnd(SWING_LENGTH), "y": 0, "z": 0, "kind": "load", "title": T("Seat of the swing", "Sitz der Schaukel")})
    out.append({"id": "cantilever-tip", "bone": "cantilever", "x": CANT_LEN, "y": 0, "z": 0, "kind": "load", "title": T("Tip of the cantilever", "Spitze der Auskragung")})
    return out


def building():
    """🏠️ The building block."""
    storeys = [
        {"id": "cellar", "title": T("Cellar", "Keller"), "floorLevelM": M.Y_CELLAR, "heightM": 2.6, "belowGrade": True},
        {"id": "ground-floor", "title": T("Ground floor", "Erdgeschoss"), "floorLevelM": M.Y_GROUND, "heightM": 2.8, "belowGrade": False},
        {"id": "upper-floor", "title": T("Upper floor", "Obergeschoss"), "floorLevelM": M.Y_UPPER, "heightM": 2.7, "belowGrade": False},
    ]
    return {
        "site": {"terrain": "slope", "access": "garden", "slopePercent": 25, "terrainSolids": ["terrain-uphill", "terrain-west", "terrain-east", "terrain-terrace", "terrain-downhill", "terrain-under-cellar", "terrain-under-bar", "terrain-under-pool"]},
        "storeys": storeys,
        "cantilevers": [{"id": "slope-cantilever", "storey": "upper-floor", "spanM": 10, "structure": "bridge-wall", "roof": "plain"}],
        "pipes": [{"id": "red-pipe", "role": "column", "colour": T("signal red", "Signalrot"), "ral": "RAL 3001", "outerDiameterM": M.PIPE_D}],
        "features": ["cellar", "pool", "swing", "loggia"],
        "grossFloorAreaM2": 268,
    }


def asset():
    """🏺️ The whole asset."""
    prisms = {scale: M.build(scale) for scale in SCALES}
    masses = masses_of(prisms[50])
    areas = region_areas(prisms[50])
    the_rig, total = rig(masses)
    tags = [("house", "house", "Haus"), ("single-family", "single-family", "Einfamilienhaus"), ("slope", "slope", "Hang"), ("cantilever", "cantilever", "Auskragung"), ("bridge-wall", "bridge wall", "Brückenwand"), ("flat-roof", "flat roof", "Flachdach"), ("loggia", "loggia", "Loggia"), ("glass-railing", "glass railing", "Glasgeländer"), ("infinity-pool", "infinity pool", "Infinity-Pool"), ("swing", "swing", "Schaukel"), ("pipe", "pipe", "Rohr"), ("cellar", "cellar", "Keller"), ("triple-glazing", "triple glazing", "Dreifachverglasung"), ("conditioned", "conditioned", "klimatisiert")]
    return {
        "id": "slope-cantilever-house",
        "category": "houses",
        "title": T("Slope Cantilever House", "Hanghaus mit Auskragung"),
        "summary": T(
            "A modern single-family house on a 25 % slope falling to the south: a low 8 x 14 m bar with the bedrooms lies across the hill, dug in at the back, and carries a 6 x 18 m upper box that shoots 10 m out over the slope. The side walls of the box are storey-high concrete bridge walls with a row of tiny 0.4 x 0.4 m windows, back-spanning 8 m; the front is fully glazed behind a 2.4 m loggia with a frameless glass railing. A swing hangs from the soffit over the entrance terrace, a signal-red pipe of 273 mm rises in an arc from the slope and stands under the tip, and an infinity pool lies along the bar at the terrace edge. Cellar with the heat pump below the back span; 268 m2 gross floor area on a modelled plot of 28 x 23 m, with floor plans, roof plan, sections and elevations at every scale.",
            "Ein modernes Einfamilienhaus an einem nach Süden fallenden Hang von 25 %: Ein niedriger Riegel von 8 x 14 m mit den Schlafzimmern liegt quer zum Hang, hinten eingegraben, und trägt einen oberen Kasten von 6 x 18 m, der 10 m über den Hang auskragt. Die Seitenwände des Kastens sind geschosshohe Brückenwände aus Beton mit einer Reihe kleiner Fenster von 0,4 x 0,4 m und 8 m Rückfeld; die Front ist hinter einer 2,4 m tiefen Loggia mit rahmenlosem Glasgeländer ganz verglast. Unter der Untersicht hängt über der Eingangsterrasse eine Schaukel, ein signalrotes Rohr von 273 mm steigt im Bogen aus dem Hang und steht unter der Spitze, und ein Infinity-Pool liegt entlang des Riegels an der Terrassenkante. Keller mit der Wärmepumpe unter dem Rückfeld; 268 m2 Geschossfläche auf einem modellierten Grundstück von 28 x 23 m, mit Grundrissen, Dachaufsicht, Schnitten und Ansichten in jedem Massstab."),
        "tags": [{"id": id, "title": T(en, de)} for id, en, de in tags],
        "provenance": {"author": "Semio staffage house authors (01)", "method": "handcrafted", "created": "2026-12-10", "references": references(), "notes": T("Written by the author script author-slope-cantilever-house.py of the ticket; every number is a named parameter of model.py. The dimensions are those of the site model: the house with its terrain block of 28 x 23 m.", "Geschrieben vom Autorenskript author-slope-cantilever-house.py des Tickets; jede Zahl ist ein benannter Parameter von model.py. Die Abmessungen sind jene des Geländemodells: das Haus mit seinem Geländeblock von 28 x 23 m.")},
        "dimensions": {"heightM": rnd(M.Y_PARAPET - M.Y_DATUM), "widthM": M.X_PLOT[1] - M.X_PLOT[0], "depthM": M.Z_PLOT[1] - M.Z_PLOT[0], "massKg": round(total, 1)},
        "materials": materials(),
        "rig": the_rig,
        "volumes": {str(scale): volume(scale, prisms[scale], masses) for scale in SCALES},
        "anchors": anchors(masses),
        "representations": {str(scale): representation(scale, prisms[scale]) for scale in SCALES},
        "symbols": [],
        "poses": poses(),
        "clips": clips(),
        "thermal": thermal_model(areas),
        "structure": {"gravityMS2": 9.81, "dynamics": "quasi-static", "supports": list(SUPPORTS), "assumptions": [
            T("The cantilever is one member: two storey-high reinforced concrete bridge walls 250 x 3700 mm (I = 2.11 m4, uncracked, the tiny windows neglected) carry the floor and the roof slab between them and span back 8 m over the lower storey, held down by its weight; the pipe touches the soffit on a sliding pad and carries only itself.", "Die Auskragung ist ein Stab: Zwei geschosshohe Brückenwände aus Stahlbeton 250 x 3700 mm (I = 2,11 m4, ungerissen, die kleinen Fenster vernachlässigt) tragen Boden- und Dachplatte zwischen sich und spannen 8 m über das Untergeschoss zurück, von dessen Gewicht gehalten; das Rohr berührt die Untersicht auf einem Gleitlager und trägt nur sich selbst."),
            T("Four strip foundation points at the corners of the cellar share the load by the equal-stiffness assumption of the solver; the ground slab of the bar rests on grade and is no discrete support, so its weight reaches the cellar corners through the rigid body; the terrain and the pool shell are not weighed, the pool water is.", "Vier Streifenfundamentpunkte an den Kellerecken teilen die Last nach der Annahme gleicher Steifigkeit des Lösers; die Bodenplatte des Riegels liegt auf dem Erdreich und ist kein Einzellager, ihr Gewicht erreicht die Kellerecken über den starren Körper; Gelände und Poolschale werden nicht gewogen, das Poolwasser schon."),
        ], "clinical": False},
        "presentation": {"defaultPose": "self-weight", "defaultClip": "sun-and-shade", "defaultScale": 100},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "building": building(),
        "completion": "authored",
    }


def main():
    """🚀️ Writes the document."""
    document = {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset()}
    with open(os.path.join(HERE, "🔣️.json"), "w", encoding="utf-8") as handle:
        json.dump(document, handle, ensure_ascii=False, indent=1)
        handle.write("\n")
    a = document["asset"]
    print("written", {k: len(v["body"]) for k, v in a["volumes"].items()}, "mass", a["dimensions"]["massKg"], {r["id"]: r["areaM2"] for r in a["thermal"]["regions"]})


if __name__ == "__main__":
    main()
