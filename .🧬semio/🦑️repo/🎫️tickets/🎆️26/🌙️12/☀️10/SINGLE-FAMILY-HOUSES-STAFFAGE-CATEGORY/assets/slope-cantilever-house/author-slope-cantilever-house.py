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
from kernel import AX, PROFILE, Field, Prism, area, centroid, clip, part_volume, rnd
import drawings as D
import shear
import stability
import ties
import visible

SCALES = (50, 100, 200, 500)
FEATURE = {50: 0.0075, 100: 0.015, 200: 0.03, 500: 0.075}
ORIGIN = {"site": (0, 0, 0), "house": (0, 0, 0), "pool-water": (0, 0, 0), "cantilever": (0, (M.Y_SOFFIT + M.Y_PARAPET) / 2, 0)}
AXIS_NAME = {"x": "u", "y": "v", "z": "w"}


def T(en, de):
    """🌍️ A bilingual text."""
    return {"en": en, "de": de}


def pipe_frame():
    """🔴️ Foot, angle and length of the pipe bone and the length of the pipe: the bone rises from the base plate at 45 degrees away from the house, an axis the arc is nowhere parallel to, so that its sections never lose their bearing; its length is the rise of the pipe."""
    points, length = M.pipe_axis(41)
    foot, top = points[0], points[-1]
    return foot, 45.0, top[1] - foot[1], length


PIPE_FOOT, PIPE_ANGLE, PIPE_LENGTH, PIPE_ARC = pipe_frame()


def pipe_local(p):
    """📍️ A world point in the frame of the pipe bone."""
    a = math.radians(PIPE_ANGLE)
    dx, dy = p[0] - PIPE_FOOT[0], p[1] - PIPE_FOOT[1]
    return [rnd(dx * math.cos(a) + dy * math.sin(a)), rnd(-dx * math.sin(a) + dy * math.cos(a)), rnd(p[2] - PIPE_FOOT[2])]


def pipe_solids(scale):
    """⭕️ The pipe at one scale: one tube from its base plate, plumb at the foot and level under the head plate."""
    axis = M.pipe_axis(M.PIPE_SECTIONS[scale])[0]
    return [{"id": "red-pipe", "kind": "loft", "bone": "pipe", "material": "red-steel", "role": "body", "tone": 0.38, "sections": [{"at": pipe_local(p), "rx": M.PIPE_D / 2, "ry": M.PIPE_D / 2} for p in axis], "capStart": True, "capEnd": True}]


SWING_LENGTH = M.Y_UNDER - M.SWING_SEAT_Y
PANEL_X = M.X_GLASS - 0.025 - 0.075
PANEL_W, PANEL_H = 1.3, M.Y_CEILING - M.Y_UPPER


def moving_solids(scale):
    """🎠️ The solids of the bones that move: swing and sliding glass panels, in their bone frames."""
    level = SCALES.index(scale)
    out = []
    rope = 0.006
    seat_t = 0.03 if level < 3 else 0.08
    if level < 3:
        for name, w in (("a", 0.22), ("b", -0.22)):
            out.append({"id": f"swing-rope-{name}", "kind": "capsule", "bone": "swing-seat", "material": "rope", "role": "detail", "tone": 0.7, "p0": [0 if level < 2 else -M.SKIN, 0, w], "p1": [rnd(SWING_LENGTH - seat_t), 0, w], "r0": rope, "r1": rope, "slender": True})
    else:
        out.append({"id": "swing-rope-a", "kind": "capsule", "bone": "swing-seat", "material": "rope", "role": "detail", "tone": 0.7, "p0": [-M.SKIN, 0, 0], "p1": [rnd(SWING_LENGTH - seat_t), 0, 0], "r0": rope, "r1": rope, "slender": True})
    out.append({"id": "swing-seat", "kind": "box", "bone": "swing-seat", "material": "oak", "role": "body", "tone": 0.62, "size": [seat_t, 0.2 if level < 3 else 0.24, 0.5], "transform": {"translation": [rnd(SWING_LENGTH - seat_t / 2), 0, 0]}})
    for side, sign in (("east", 1), ("west", -1)):
        bone = f"glazing-panel-{side}"
        centre = sign * PANEL_W / 2
        solid = {"id": f"{bone}-glass", "kind": "box", "bone": bone, "material": "glass", "role": "glazing", "tone": 0.32, "size": [PANEL_W - (0.0 if level <= 1 else 0.01 * level), PANEL_H, 0.048 if level < 3 else 0.06], "transform": {"translation": [centre, PANEL_H / 2, 0]}}
        if level == 3:
            solid["sheet"] = True
        out.append(solid)
    return out


def body_list(scale, things):
    """🧊️ The body list of one scale."""
    return [t.solid(ORIGIN[t.bone]) for t in things] + pipe_solids(scale) + moving_solids(scale)


REGION_FACE = {"roof": "+y", "wall-north": "-x", "wall-south": "+x", "wall-west": "-z", "wall-east": "+z", "soffit": "-y", "terrain": "+y", "pool-water": "+y"}
HEAT_PUMP = next(((x0, x1), (M.Y_CELLAR, M.Y_CELLAR + 1.9), (z0, z1)) for id, kind, room, (x0, x1, z0, z1) in M.FIXTURES["cellar"] if kind == "heat-pump")


def thermal_list(scale, prisms):
    """🌡️ The thermal list of one scale: the outer skins by reference, the hidden heat pump as its own solid; of the terrain block only the ground surface counts (plot edges and datum are section cuts), from 1:100 the pool coping and from 1:200 the paving are part of the terrain they lie on."""
    out = []
    faces = ["-u", "+u", "-v", "+v", "-w", "+w"]
    for p in prisms:
        if p.region is None or (scale >= 100 and p.id.startswith("pool-coping")) or (scale >= 200 and p.mat == "paving"):
            continue
        item = {"id": "thermal-" + p.id, "of": p.id, "region": p.region}
        if isinstance(p, Field):
            item["sectionFaces"] = ["-u", "+u", "-v", "-w", "+w"]
        elif p.face:
            keep = p.face[0] + AXIS_NAME[p.face[1]]
            item["sectionFaces"] = [f for f in faces if f != keep]
        out.append(item)
    for bone in ("glazing-panel-east", "glazing-panel-west"):
        out.append({"id": f"thermal-{bone}", "of": f"{bone}-glass", "region": "glazing"})
    (x0, x1), (y0, y1), (z0, z1) = HEAT_PUMP
    grow = FEATURE[scale] - FEATURE[50]
    out.append({"id": "thermal-heat-pump", "kind": "box", "bone": "house", "material": "steel", "role": "detail", "tone": 0.3, "size": [rnd(x1 - x0 + grow), rnd(y1 - y0), rnd(z1 - z0 + grow)], "transform": {"translation": [rnd((x0 + x1) / 2), rnd((y0 + y1) / 2), rnd((z0 + z1) / 2)]}, "region": "heat-pump"})
    return out


SUPPORTS = {
    "foundation-north-west": (-7.7, M.Y_CELLAR_BASE, -2.7), "foundation-north-east": (-7.7, M.Y_CELLAR_BASE, 2.7), "foundation-south-west": (-0.3, M.Y_CELLAR_BASE, -2.7), "foundation-south-east": (-0.3, M.Y_CELLAR_BASE, 2.7),
    "foundation-bar-east": (-4.0, M.Y_GROUND_SLAB, 11.7),
}
"""🦶️ The supports: the four corners of the cellar under the box and the strip foundation under the east end wall of the bar, at its middle."""


def structure_list(scale, prisms, masses):
    """🏗️ The structure list of one scale: concrete members by reference, joints, footings and mass markers."""
    out = []
    f = FEATURE[scale]
    for p in prisms:
        if isinstance(p, Prism) and (p.mat in ("concrete", "skin") and "-rib-" not in p.id or p.flags.get("structural")) and p.bone == "house":
            out.append({"id": "member-" + p.id, "of": p.id, "member": "house", "part": "member"})
    depth = M.Y_PARAPET - M.Y_SOFFIT
    t = M.shell.INNER
    for side, z in (("west-inner", M.IZ0 - t / 2), ("west-outer", M.Z_BOX[0] + M.SKIN - t / 2), ("east-inner", M.IZ1 + t / 2), ("east-outer", M.Z_BOX[1] - M.SKIN + t / 2)):
        out.append({"id": f"member-bridge-wall-{side}", "kind": "box", "bone": "cantilever", "material": "concrete", "role": "body", "tone": 0.74, "size": [CANT_LEN, depth, t], "transform": {"translation": [CANT_LEN / 2, 0, rnd(z)]}, "member": "cantilever", "part": "member", **({"sheet": True} if scale == 500 else {})})
    for name, y0, y1 in (("floor-under", *((M.Y_UNDER, M.Y_SOFFIT) if scale <= 100 else (M.Y_SOFFIT, M.Y_SOFFIT + t))), ("floor-over", M.Y_UPPER - M.shell.FLOOR_FINISH - t, M.Y_UPPER - M.shell.FLOOR_FINISH), ("roof-under", M.Y_CEILING, M.Y_CEILING + t), ("roof-over", M.Y_ROOF - M.shell.ROOF_FINISH - t, M.Y_ROOF - M.shell.ROOF_FINISH)):
        out.append({"id": f"member-cantilever-{name}", "kind": "box", "bone": "cantilever", "material": "concrete", "role": "body", "tone": 0.74, "size": [CANT_LEN, rnd(y1 - y0), M.IZ1 - M.IZ0], "transform": {"translation": [CANT_LEN / 2, rnd((y0 + y1) / 2 - ORIGIN["cantilever"][1]), 0]}, "member": "cantilever", "part": "member", **({"sheet": True} if scale == 500 else {})})
    out.append({"id": "member-red-pipe", "of": "red-pipe", "member": "pipe", "part": "member"})
    if scale < 500:
        out.append({"id": "joint-pipe-head", "of": "pipe-head-plate", "member": "pipe", "part": "joint"})
    else:
        top = M.pipe_axis(3)[0][-1]
        out.append({"id": "joint-pipe-head", "kind": "box", "bone": "house", "material": "steel", "role": "detail", "tone": 0.3, "size": [0.6, 0.3, 0.4], "transform": {"translation": [rnd(top[0] + 0.2), rnd(M.Y_SOFFIT - 0.15), rnd(top[2])]}, "member": "pipe", "part": "joint"})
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


def halves(p):
    """✂️ A prism of the house split at the downhill wall (x = 0): (volume, centre) of the part the lower storeys carry and of the part the cantilever carries."""
    tip = part_volume(p, 0.0)
    back = p.volume() - tip
    c = p.com()
    if AX[p.ax] == 0:
        return (back, [(p.lo + min(p.hi, 0.0)) / 2, c[1], c[2]]), (tip, [(max(p.lo, 0.0) + p.hi) / 2, c[1], c[2]])
    i, j = PROFILE[p.ax]
    index = 0 if i == 0 else 1
    def centre(lo, hi):
        ring = clip(p.poly, index, lo, hi)
        if len(ring) < 3 or abs(area(ring)) < 1e-9:
            return c
        q = centroid(ring)
        out = [0, 0, 0]
        out[i], out[j], out[AX[p.ax]] = q[0], q[1], (p.lo + p.hi) / 2
        return out
    return (back, centre(-1e9, 0.0)), (tip, centre(0.0, 1e9))


def masses_of(prisms):
    """⚖️ Mass and centre of mass per bone from the prisms of the finest scale: the house is weighed in two parts, what stands on the lower storeys and what cantilevers beyond the downhill wall; furniture is part of the imposed loads and is not weighed."""
    sums = {bone: [0.0, [0.0, 0.0, 0.0]] for bone in ("house", "cantilever", "pool-water")}
    for p in prisms:
        if not isinstance(p, Prism) or p.bone not in sums or p.flags.get("furniture"):
            continue
        parts = zip(("house", "cantilever"), halves(p)) if p.bone == "house" else [(p.bone, (p.volume(), p.com()))]
        for bone, (volume, c) in parts:
            m = volume * M.DENSITY[p.mat]
            sums[bone][0] += m
            sums[bone][1] = [sums[bone][1][i] + m * c[i] for i in range(3)]
    return {bone: (kg, [v / kg for v in moment]) for bone, (kg, moment) in sums.items()}


def region_areas(prisms):
    """📐️ Outer area per thermal region from the prisms of the finest scale; the terrain counts the whole ground surface of its block (lawn, the beds of house and pool) and the paving that lies in it."""
    areas = {}
    for p in prisms:
        if p.region is None:
            continue
        if isinstance(p, Field):
            a = p.surface() - sum((b - a) * (d - c) for (a, b), (c, d) in M.PAVED)
        elif p.face:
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


def moving_ids(scale):
    """🎠️ The solids of every moving bone at one scale."""
    return {bone: [s["id"] for s in moving_solids(scale) if s["bone"] == bone] for bone in ("swing-seat", "glazing-panel-east", "glazing-panel-west")}


PENS = {50: {"body": 0.35, "detail": 0.18, "texture": 0.1, "glazing": 0.13, "ground": 0.5}, 100: {"body": 0.25, "detail": 0.13, "texture": 0.1, "glazing": 0.1, "ground": 0.35}, 200: {"body": 0.18, "detail": 0.1, "texture": 0.1, "glazing": 0.1, "ground": 0.25}, 500: {"body": 0.13, "detail": 0.1, "texture": 0.1, "glazing": 0.1, "ground": 0.18}}
RANGE = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}


def representation(scale, prisms):
    """🗺️ The authored representation of one scale."""
    name = f"1:{scale}"
    drawn = D.Set(scale, prisms, moving_ids(scale))
    detail = {
        50: T("walls as an EPS core between two concrete skins, the outer one with its cast ribs, window frames with sills, door frames and leaves, copings, every tread with its handrail, the pool with coping, steps and catch trough", "Wände als EPS-Kern zwischen zwei Betonschalen, die äussere mit ihren gegossenen Rippen, Fensterrahmen mit Fensterbänken, Türzargen und Türblätter, Mauerabdeckungen, jede Stufe mit Handlauf, der Pool mit Randstein, Stufen und Auffangrinne"),
        100: T("walls as structural concrete and insulation, glazing as plain panes, door leaves, copings, the stair with every step", "Wände als Tragbeton und Dämmung, Verglasung als glatte Scheiben, Türblätter, Mauerabdeckungen, die Treppe mit jeder Stufe"),
        200: T("walls as one solid plate of 0.40 m, stairs as ramps, partitions with their door openings", "Wände als eine massive Platte von 0,40 m, Treppen als Rampen, Trennwände mit ihren Türöffnungen"),
        500: T("a massing of plates and slabs with the large openings and the small windows of the bridge walls as recessed panes, the pipe as one stroke of its true diameter on its footing", "eine Baumasse aus Scheiben und Platten mit den grossen Öffnungen und den kleinen Fenstern der Brückenwände als zurückgesetzte Scheiben, das Rohr als ein Strich in wahrem Durchmesser auf seinem Fundament"),
    }[scale]
    decisions = {
        "silhouette": T(f"At {name} the house reads as the long upper box that shoots 10 m out over the falling slope above the low bar across the hill, on its cut site block: side elevation from the west, front elevation from the south (downhill), plan from above with the plot.", f"Bei {name} liest sich das Haus als langer oberer Kasten, der 10 m über den fallenden Hang auskragt, über dem niedrigen Riegel quer zum Hang, auf seinem geschnittenen Geländeblock: Seitenansicht von Westen, Vorderansicht von Süden (talseits), Grundriss von oben mit dem Grundstück."),
        "retained": T(f"Retained: {detail['en']}; the terrain as one block with terrace, pool and the red pipe.", f"Beibehalten: {detail['de']}; das Gelände als ein Block mit Terrasse, Pool und dem roten Rohr."),
        "merged": T("Every element is the projection of the solid of the same id of this scale's body; what a section or floor plan cuts is merged into one poché per material, so no seam shows between two solids of the same wall.", "Jedes Element ist die Projektion des Körpers gleicher Kennung im Modell dieses Massstabs; was ein Schnitt oder Grundriss schneidet, ist je Material zu einer Schnittfläche vereint, sodass zwischen zwei Körpern derselben Wand keine Fuge erscheint."),
        "omitted": T("Interior parts hidden behind the envelope are left to the floor plans and sections of the drawing set, where stairs, door swings and furniture are drawn as plan symbols.", "Innenteile hinter der Hülle bleiben den Grundrissen und Schnitten des Plansatzes überlassen, wo Treppen, Türaufschläge und Möblierung als Plansymbole gezeichnet sind."),
        "thinElements": T("Glass railing, swing ropes and glass panes keep their true thickness; the ropes are drawn as strokes.", "Glasgeländer, Schaukelseile und Scheiben behalten ihre wahre Stärke; die Seile sind als Striche gezeichnet."),
        "hatching": T("Hatches mark cut material in the sections and floor plans only: concrete stippled, insulation diagonal, ground dotted.", "Schraffuren bezeichnen nur geschnittenes Material in Schnitten und Grundrissen: Beton gepunktet, Dämmung diagonal, Erdreich gestreut."),
        "styles": T("Realistic style: grey tones per material, the pipe darker as the one coloured part (signal red RAL 3001).", "Realistischer Stil: Grautöne je Material, das Rohr dunkler als einziges farbiges Teil (Signalrot RAL 3001)."),
        "overlays": T("Thermal regions follow the envelope (roof, four wall orientations, glazing, soffit, terrain, pool water); the structural views colour the cantilever, the pipe and the swing.", "Die thermischen Regionen folgen der Hülle (Dach, vier Wandorientierungen, Verglasung, Untersicht, Gelände, Poolwasser); die Tragwerksansichten färben Auskragung, Rohr und Schaukel."),
    }
    return {"status": "authored", "denominator": scale, "validRange": {"minDenominator": RANGE[scale][0], "maxDenominator": RANGE[scale][1]}, "pens": PENS[scale], "hatches": D.hatches(scale), "geometry": {viewpoint: drawn.standard(viewpoint) for viewpoint in ("elevation", "front", "plan")}, "drawings": drawn.all(), "decisions": decisions}


def volume(scale, prisms, masses):
    """🧊️ The authored volume of one scale."""
    decisions = {
        50: [T("Smallest feature 7.5 mm: the terrain is one polyhedron; exterior walls are 250 mm EPS between two 60 mm concrete skins, the outer one pigmented and with 30 mm ribs cast between irregular planks, the openings lined with concrete that ties the skins together; the walls run through from the cellar to the parapet without a joint; floors and roofs are the same shell, EPS between two concrete skins under finish or gravel, parapets with a 30 mm metal coping; glazing a 48 mm triple unit in 60 mm frames with a sill (the glass front of the cantilever frameless); interior doors with frame and leaf, the furniture of the layout as plain blocks at true size, both flights with every tread and a handrail, a glass balustrade at the stair well; the pool with coping, steps and catch trough; the pipe on its base plate with four anchor bolts on a footing, under a steel saddle at the soffit; garden steps with a handrail, gravel splash strips along the buried walls.", "Kleinstes Merkmal 7,5 mm: Das Gelände ist ein Polyeder; Aussenwände sind 250 mm EPS zwischen zwei 60-mm-Betonschalen, die äussere pigmentiert und mit 30-mm-Rippen, zwischen unregelmässigen Bohlen gegossen, die Öffnungen mit Beton ausgekleidet, der die Schalen verbindet; die Wände laufen fugenlos vom Keller bis zur Brüstung; Decken und Dächer sind dieselbe Schale, EPS zwischen zwei Betonschalen unter Belag oder Kies, Brüstungen mit 30 mm Blechabdeckung; Verglasung ein 48-mm-Dreifachglas in 60-mm-Rahmen mit Fensterbank (die Glasfront der Auskragung rahmenlos); Innentüren mit Zarge und Blatt, die Möblierung des Grundrisses als schlichte Blöcke in wahrer Grösse, beide Treppenläufe mit jeder Stufe und Handlauf, ein Glasgeländer am Treppenauge; der Pool mit Randstein, Stufen und Auffangrinne; das Rohr auf seiner Fussplatte mit vier Ankern auf einem Fundament, unter einem Stahlsattel an der Untersicht; Gartentreppe mit Handlauf, Kiesstreifen als Spritzschutz entlang der eingegrabenen Wände.")],
        100: [T("Smallest feature 15 mm: walls and slabs stay EPS between two concrete skins, the outer one with its ribs, roofs keep their gravel build-up, panes have no frames, doors are plain leaves, the flights keep every step, copings, handrails and the large furniture (beds, wardrobes, sofas, tables, kitchen, bathtub) stay.", "Kleinstes Merkmal 15 mm: Wände und Decken bleiben EPS zwischen zwei Betonschalen, die äussere mit ihren Rippen, Dächer behalten ihren Kiesaufbau, Scheiben haben keine Rahmen, Türen sind glatte Blätter, die Läufe behalten jede Stufe, Abdeckungen, Handläufe und die grossen Möbel (Betten, Schränke, Sofas, Tische, Küche, Badewanne) bleiben.")],
        200: [T("Smallest feature 30 mm: walls are one 0.40 m plate, flights are wedges, partitions are plates with their door openings, the pool a shell with floor, water and trough.", "Kleinstes Merkmal 30 mm: Wände sind eine 0,40-m-Platte, Läufe sind Keile, Trennwände Platten mit ihren Türöffnungen, der Pool eine Schale mit Boden, Wasser und Rinne.")],
        500: [T("Smallest feature 75 mm: the house is a shell of plates and slabs without interior, the small windows carry 100 mm glass blocks and the large openings one recessed pane each, the pool is a block under its water, the pipe keeps its true 273 mm in seven sections on its footing, the swing is one rope and a seat.", "Kleinstes Merkmal 75 mm: Das Haus ist eine Schale aus Scheiben und Platten ohne Inneres, die kleinen Fenster tragen 100-mm-Glaskörper und die grossen Öffnungen je eine zurückgesetzte Scheibe, der Pool ist ein Block unter seinem Wasser, das Rohr behält seine wahren 273 mm in sieben Schnitten auf seinem Fundament, die Schaukel ist ein Seil und ein Sitz.")],
    }[scale]
    return {"status": "authored", "denominator": scale, "body": body_list(scale, prisms), "thermal": thermal_list(scale, prisms), "structure": structure_list(scale, prisms, masses), "decisions": decisions}


def materials():
    """🧱️ The materials of the asset, each with its colour of the family palette."""
    def mat(id, en, de, colour, emissivity, absorptivity, density, conductivity, heat, reference, modulus=None, strength=None, opacity=None, source="literature"):
        out = {"id": id, "title": T(en, de), "emissivity": emissivity, "solarAbsorptivity": absorptivity, "densityKgM3": density, "conductivityWmK": conductivity, "specificHeatJKgK": heat}
        if modulus:
            out["elasticModulusPa"] = modulus
        if strength:
            out["strengthPa"] = strength
        out["colour"] = colour
        if opacity:
            out["opacity"] = opacity
        return {**out, "source": source, "reference": reference}
    return [
        mat("concrete", "Inner skins and solid parts: fair-faced concrete C30/37, one light mesh, over the support of the bridge walls 8 bars of 20 mm per wall in the upper chord", "Innenschalen und massive Teile: Sichtbeton C30/37, eine leichte Matte, über dem Auflager der Brückenwände je Wand 8 Stäbe 20 mm im Obergurt", "#b9b7b0", 0.93, 0.65, 2400, 2.3, 1000, "en-1992-1-1", 33e9, 30e6),
        mat("skin", "Outer skin: 60 mm reinforced concrete pigmented sand ochre, upright ribs cast between irregular planks", "Aussenschale: 60 mm Stahlbeton, sandocker pigmentiert, senkrechte Rippen zwischen unregelmässigen Bohlen gegossen", "#cbb18f", 0.93, 0.6, 2400, 2.3, 1000, "en-1992-1-1", 33e9, 30e6),
        mat("eps", "Expanded polystyrene EPS 150, core of every wall, floor and roof", "Expandiertes Polystyrol EPS 150, Kern jeder Wand, Decke und jedes Dachs", "#f3f3ee", 0.9, 0.3, 25, 0.034, 1450, "en-iso-6946"),
        mat("glass", "Triple glazing unit 4-16-4-16-4, argon, two low-e coatings", "Dreifach-Isolierglas 4-16-4-16-4, Argon, zwei Low-E-Schichten", "#9fc3cc", 0.84, 0.12, 2500, 1.0, 750, "en-673", 70e9, opacity=0.35),
        mat("safety-glass", "Laminated safety glass 2 x 10 mm (railing, balustrade)", "Verbundsicherheitsglas 2 x 10 mm (Geländer, Brüstung)", "#b5d6d8", 0.84, 0.12, 2500, 1.0, 750, "en-673", 70e9, opacity=0.25),
        mat("red-steel", "Steel S355 circular hollow section, coated signal red RAL 3001", "Stahl S355 Rundhohlprofil, signalrot RAL 3001 beschichtet", "#9b2423", 0.9, 0.75, 7850, 50, 460, "en-10210-2", 210e9, 355e6),
        mat("steel", "Galvanised steel (plates, bolts, handrails)", "Verzinkter Stahl (Platten, Anker, Handläufe)", "#8d9296", 0.28, 0.5, 7850, 50, 460, "en-10210-2", 210e9, 235e6),
        mat("aluminium", "Anodised aluminium (copings, sills, rooflight kerb)", "Eloxiertes Aluminium (Mauerabdeckungen, Fensterbänke, Oberlichtkranz)", "#a7abad", 0.8, 0.45, 2700, 160, 880, "en-673", 70e9),
        mat("frame", "Aluminium window frame, anthracite, thermally broken", "Aluminium-Fensterrahmen, anthrazit, thermisch getrennt", "#3a3f43", 0.9, 0.85, 2700, 160, 880, "en-673", 70e9),
        mat("appliance", "Casings of appliances, heat pump and tank", "Gehäuse von Geräten, Wärmepumpe und Speicher", "#6f767b", 0.9, 0.6, 400, 50, 460, "en-14511"),
        mat("rope", "Hemp rope 12 mm", "Hanfseil 12 mm", "#c9b98f", 0.9, 0.6, 1100, 0.2, 1500, "neufert"),
        mat("oak", "Oak, oiled", "Eiche, geölt", "#b88a5b", 0.9, 0.6, 700, 0.18, 1600, "en-iso-6946", 11e9),
        mat("screed", "Floor build-up: impact insulation, heating screed and finish", "Bodenaufbau: Trittschalldämmung, Heizestrich und Belag", "#c9b694", 0.9, 0.6, 1400, 0.8, 1000, "en-iso-6946"),
        mat("roof-gravel", "Flat roof build-up: insulation, membrane and gravel ballast", "Flachdachaufbau: Dämmung, Abdichtung und Kiesschüttung", "#a9a79f", 0.92, 0.55, 1700, 0.7, 900, "en-iso-6946"),
        mat("gravel", "Round gravel 8/16 (splash strip, fall surface of the swing)", "Rundkies 8/16 (Spritzschutzstreifen, Fallschutz der Schaukel)", "#bdb5a4", 0.92, 0.55, 1700, 0.7, 900, "en-iso-13370"),
        mat("drywall", "Metal stud partition with gypsum board", "Metallständerwand mit Gipsplatten", "#ebe8e1", 0.9, 0.3, 300, 0.25, 1000, "en-iso-6946"),
        mat("ceramic", "Sanitary ceramics", "Sanitärkeramik", "#f7f7f4", 0.9, 0.3, 2300, 1.3, 840, "neufert"),
        mat("soil", "Soil", "Erdreich", "#8a7560", 0.94, 0.75, 1800, 1.5, 1000, "en-iso-13370"),
        mat("lawn", "Lawn on topsoil", "Rasen auf Oberboden", "#7f9f5a", 0.96, 0.75, 1800, 1.2, 1100, "en-iso-13370"),
        mat("paving", "Light natural stone paving", "Heller Natursteinbelag", "#c4c0b6", 0.92, 0.45, 2300, 1.7, 900, "en-iso-13370"),
        mat("water", "Pool water", "Poolwasser", "#4fa9bf", 0.96, 0.9, 1000, 0.6, 4186, "en-iso-13370", opacity=0.75),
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
    wall_layer = lambda: [layer("wall-build-up", "60 mm concrete skin with ribs, 250 mm EPS, 60 mm concrete skin (U 0.13 W/m2K)", "60 mm Betonschale mit Rippen, 250 mm EPS, 60 mm Betonschale (U 0,13 W/m2K)", "insulation", "eps", 7.35, 20000, "en-iso-6946")]
    def region(id, en, de, kind, model, material, length, geometry, sky, layers, capacity, reference, **extra):
        return {"id": id, "title": T(en, de), "kind": kind, "model": model, "material": material, "areaM2": round(areas[id], 2), "characteristicLengthM": length, "geometry": geometry, "skyViewFactor": sky, "layers": layers, "heatCapacityJM2K": capacity, **extra, "source": "authored-estimate", "reference": reference}
    regions = [
        region("roof", "Flat roofs with gravel", "Flachdächer mit Kies", "surface", "conditioned", "roof-gravel", 6.0, "horizontal-plate-up", 1.0, [layer("roof-build-up", "60 mm concrete skin, 250 mm EPS, 60 mm concrete skin, membrane, gravel (U 0.13 W/m2K)", "60 mm Betonschale, 250 mm EPS, 60 mm Betonschale, Abdichtung, Kies (U 0,13 W/m2K)", "insulation", "roof-gravel", 6.1, 60000, "en-iso-6946")], 60000, "en-iso-6946", conditioned={"interiorTempC": 21, "interiorFilmM2KW": 0.10}),
        region("wall-north", "North walls (uphill)", "Nordwände (bergseits)", "wall", "conditioned", "skin", 3.9, "vertical-plate", 0.5, wall_layer(), 20000, "en-iso-6946", conditioned=interior),
        region("wall-south", "South walls (downhill)", "Südwände (talseits)", "wall", "conditioned", "skin", 3.0, "vertical-plate", 0.5, wall_layer(), 20000, "en-iso-6946", conditioned=interior),
        region("wall-west", "West wall with the bridge wall", "Westwand mit der Brückenwand", "wall", "conditioned", "skin", 3.9, "vertical-plate", 0.5, wall_layer(), 20000, "en-iso-6946", conditioned=interior),
        region("wall-east", "East walls with the bridge wall", "Ostwände mit der Brückenwand", "wall", "conditioned", "skin", 3.9, "vertical-plate", 0.5, wall_layer(), 20000, "en-iso-6946", conditioned=interior),
        region("glazing", "Triple glazing (U 0.6 W/m2K)", "Dreifachverglasung (U 0,6 W/m2K)", "glazing", "conditioned", "glass", 2.7, "vertical-plate", 0.5, [layer("triple-unit", "Triple unit 4-16-4-16-4 argon", "Dreifachglas 4-16-4-16-4 Argon", "glass", "glass", 1.5, 22500, "en-673")], 22500, "en-673", conditioned=interior),
        region("soffit", "Cantilever soffit with recessed LED downlights", "Untersicht der Auskragung mit eingelassenen LED-Leuchten", "wall", "conditioned", "skin", 5.2, "horizontal-plate-down", 0.0, [layer("soffit-build-up", "60 mm concrete skin, 270 mm EPS, 60 mm concrete skin, 70 mm floor finish (U 0.12 W/m2K)", "60 mm Betonschale, 270 mm EPS, 60 mm Betonschale, 70 mm Bodenbelag (U 0,12 W/m2K)", "insulation", "eps", 8.0, 300000, "en-iso-6946")], 300000, "en-iso-6946", conditioned={"interiorTempC": 21, "interiorFilmM2KW": 0.17}, ratedPowerW=400, ratedPowerBasis="electrical-input"),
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
        point("live-ground-floor", "live", "Imposed load on the ground floor, 2.0 kN/m2", "Nutzlast im Erdgeschoss, 2,0 kN/m2", "bar-centre", -2000 * 7.2 * 14.2, "en-1991-1-1"),
    ]
    snow = [
        line("snow-cantilever", "snow", "Snow on the cantilever roof, 1.0 kN/m2", "Schnee auf dem Dach der Auskragung, 1,0 kN/m2", 0, CANT_LEN, -SNOW, "en-1991-1-3"),
        point("snow-back-span", "snow", "Snow on the back span roof", "Schnee auf dem Dach des Rückfelds", "back-span-centre", -SNOW * 8, "en-1991-1-3"),
        point("snow-bar", "snow", "Snow on the bar roof", "Schnee auf dem Riegeldach", "bar-centre", -1000 * 8 * 9, "en-1991-1-3"),
    ]
    wind = [line("wind-west", "wind", "Wind from the west on the bridge wall, 0.6 kN/m2", "Wind von Westen auf die Brückenwand, 0,6 kN/m2", 0, CANT_LEN, 0, "en-1991-1-4", wz=WIND)]
    child = [point("child-on-swing", "occupant", "Child on the swing, 40 kg", "Kind auf der Schaukel, 40 kg", "swing-seat-centre", -392, "neufert", "authored-estimate")]
    return [
        pose("self-weight", "Self-weight", "Eigengewicht", "The house under its own weight: the bridge walls carry the 10 m cantilever back over the downhill wall of the lower storeys.", "Das Haus unter Eigengewicht: Die Brückenwände tragen die 10-m-Auskragung über die Talwand des Untergeschosses zurück."),
        pose("live-load", "Live load", "Nutzlast", "Imposed loads of category A on the floors and 4.0 kN/m2 on the loggia at the cantilever tip.", "Nutzlasten der Kategorie A auf den Böden und 4,0 kN/m2 auf der Loggia an der Kragspitze.", loads=live),
        pose("snow", "Snow", "Schnee", "1.0 kN/m2 of snow on the flat roofs.", "1,0 kN/m2 Schnee auf den Flachdächern.", loads=snow),
        pose("wind", "Wind from the west", "Wind von Westen", "0.6 kN/m2 peak pressure on the west bridge wall bends the cantilever sideways.", "0,6 kN/m2 Spitzendruck auf die westliche Brückenwand biegt die Auskragung seitlich.", loads=wind),
        pose("glazing-open", "Glazing open", "Verglasung offen", "The two middle panels of the glazed front slide behind the fixed outer panels and open the main bedroom to the loggia.", "Die beiden mittleren Flügel der Glasfront gleiten hinter die festen äusseren Flügel und öffnen das Elternzimmer zur Loggia.", bones={"glazing-panel-east": {"dx": 1.25}, "glazing-panel-west": {"dx": -1.25}}),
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
    walls, inertia = M.shell.stiffness(M.Y_PARAPET - M.Y_SOFFIT)
    pipe_kg = 80.3 * PIPE_ARC
    points = [pipe_local(p) for p in M.pipe_axis(41)[0]]
    return {"kind": "structural", "root": "site", "bones": [
        bone("site", None, "Site: the plot with its terrain (fixed root)", "Grundstück mit seinem Gelände (feste Wurzel)", 0, 0, 0, fixed),
        bone("house", "site", "House: cellar, ground floor and the back span of the upper box", "Haus: Keller, Erdgeschoss und das Rückfeld des oberen Kastens", 0, 0, 0, fixed, mass=mass(house_kg, house_com[0], house_com[1], "point")),
        bone("cantilever", "house", "Cantilever: 10 m of the upper box carried by two bridge walls", "Auskragung: 10 m des oberen Kastens, getragen von zwei Brückenwänden", 0, ORIGIN["cantilever"][1], CANT_LEN, fixed, mass=mass(cant_kg, cant_com[0], cant_com[1] - ORIGIN["cantilever"][1], "uniform"), section={"areaM2": round(walls, 4), "secondMomentM4": round(inertia, 4), "extremeFibreM": (M.Y_PARAPET - M.Y_SOFFIT) / 2, "material": "concrete", "title": T("Two bridge walls of two 60 mm skins, 3700 mm high, C30/37", "Zwei Brückenwände aus je zwei 60-mm-Schalen, 3700 mm hoch, C30/37")}),
        bone("swing-seat", "cantilever", "Swing: two ropes and a seat under the soffit, swinging across the slope", "Schaukel: zwei Seile und ein Sitz unter der Untersicht, quer zum Hang schwingend", M.SWING_X, M.Y_UNDER - ORIGIN["cantilever"][1], SWING_LENGTH, {"type": "revolute", "minDeg": -40, "maxDeg": 40}, z=M.SWING_Z, angleDeg=-90, twistDeg=90, mass=mass(9.0, SWING_LENGTH, 0, "point", reference="neufert")),
        bone("glazing-track", "cantilever", "Track of the sliding glazing across the box", "Schiene der Schiebeverglasung quer zum Kasten", PANEL_X, M.Y_UPPER - ORIGIN["cantilever"][1], 0, fixed, abductionDeg=90),
        bone("glazing-panel-east", "glazing-track", "East sliding glass panel", "Östlicher Glasschiebeflügel", 0, 0, 0, {"type": "prismatic", "axisDeg": 0, "minM": 0, "maxM": 1.25}, mass=mass(175, 0.65, PANEL_H / 2, "point", reference="en-673")),
        bone("glazing-panel-west", "glazing-track", "West sliding glass panel", "Westlicher Glasschiebeflügel", 0, 0, 0, {"type": "prismatic", "axisDeg": 0, "minM": -1.25, "maxM": 0}, mass=mass(175, -0.65, PANEL_H / 2, "point", reference="en-673")),
        bone("pipe", "site", "Signal-red pipe: a quarter ellipse from its base plate on a footing in the slope to the cantilever tip", "Signalrotes Rohr: eine Viertelellipse von ihrer Fussplatte auf einem Fundament im Hang zur Kragspitze", PIPE_FOOT[0], PIPE_FOOT[1], PIPE_LENGTH, fixed, z=rnd(PIPE_FOOT[2]), angleDeg=round(PIPE_ANGLE, 3), mass=mass(pipe_kg, sum(p[0] for p in points) / len(points), sum(p[1] for p in points) / len(points), "uniform", "literature", "en-10210-2"), section={"areaM2": 0.01023, "secondMomentM4": 0.00008697, "extremeFibreM": 0.1365, "material": "red-steel", "title": T("CHS 273 x 12.5, S355", "Rundrohr 273 x 12,5, S355")}),
        bone("pool-water", "site", "Pool water", "Poolwasser", 0, 0, 0, fixed, mass=mass(water_kg, water_com[0], water_com[1], "point")),
    ]}, house_kg + cant_kg + water_kg + pipe_kg + 9.0 + 350


def anchors(masses):
    """📍️ Supports at the foundations and the load points."""
    out = []
    names = {"foundation-north-west": ("north-west corner of the cellar", "Nordwestecke des Kellers"), "foundation-north-east": ("north-east corner of the cellar", "Nordostecke des Kellers"), "foundation-south-west": ("south-west corner of the cellar", "Südwestecke des Kellers"), "foundation-south-east": ("south-east corner of the cellar", "Südostecke des Kellers"), "foundation-bar-east": ("middle of the east end wall of the bar", "Mitte der östlichen Stirnwand des Riegels")}
    for id, (x, y, z) in SUPPORTS.items():
        out.append({"id": id, "bone": "house", "x": x, "y": y, "z": z, "kind": "support", "title": T(f"Strip foundation at the {names[id][0]}, pin", f"Streifenfundament an der {names[id][1]}, Festlager"), "support": "pin"})
    out.append({"id": "back-span-centre", "bone": "house", "x": -4.0, "y": M.Y_UPPER, "z": 0, "kind": "load", "title": T("Centre of the back span floor", "Mitte des Rückfeldbodens")})
    out.append({"id": "bar-centre", "bone": "house", "x": -4.0, "y": M.Y_GROUND, "z": 7.5, "kind": "load", "title": T("Centre of the ground floor", "Mitte des Erdgeschosses")})
    out.append({"id": "swing-seat-centre", "bone": "swing-seat", "x": rnd(SWING_LENGTH), "y": 0, "z": 0, "kind": "load", "title": T("Seat of the swing", "Sitz der Schaukel")})
    out.append({"id": "cantilever-tip", "bone": "cantilever", "x": CANT_LEN, "y": 0, "z": 0, "kind": "load", "title": T("Tip of the cantilever", "Spitze der Auskragung")})
    return out


def building():
    """🏠️ The building block with the layout of every storey and the stair."""
    storeys = [
        {"id": "cellar", "title": T("Cellar", "Keller"), "floorLevelM": M.Y_CELLAR, "heightM": 2.8, "belowGrade": True},
        {"id": "ground-floor", "title": T("Ground floor", "Erdgeschoss"), "floorLevelM": M.Y_GROUND, "heightM": 2.8, "belowGrade": False},
        {"id": "upper-floor", "title": T("Upper floor", "Obergeschoss"), "floorLevelM": M.Y_UPPER, "heightM": 2.7, "belowGrade": False},
    ]
    return {
        "site": {"terrain": "slope", "access": "garden", "slopePercent": 25, "terrainSolids": ["terrain", "lawn"]},
        "storeys": [{**storey, "layout": M.layout(storey["id"])} for storey in storeys],
        "stairs": M.stairs(),
        "cantilevers": [{"id": "slope-cantilever", "storey": "upper-floor", "spanM": 10, "structure": "bridge-wall", "roof": "plain"}],
        "pipes": [{"id": "red-pipe", "role": "column", "colour": T("signal red", "Signalrot"), "ral": "RAL 3001", "outerDiameterM": M.PIPE_D}],
        "features": ["cellar", "pool", "swing", "loggia"],
        "grossFloorAreaM2": round((M.X_BAR[1] - M.X_BAR[0]) * (M.Z_BOX[1] - M.Z_BOX[0]) + (M.X_BAR[1] - M.X_BAR[0]) * (M.Z_BAR[1] - M.Z_BAR[0]) + (M.X_BOX[1] - M.X_BOX[0]) * (M.Z_BOX[1] - M.Z_BOX[0])),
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
            "A modern single-family house on a 25 % slope falling to the south. The ground floor is the day storey: an 8 x 15 m bar across the hill, dug in at the back, with the entrance hall, guest WC, laundry and pantry under the box and kitchen, dining and living in one room that opens to the terrace and the infinity pool at its edge; the terrace ends 0.75 m above the lawn, under the 1.0 m that would ask for a guard, and garden steps with a handrail lead down to a landing, a path along the contour and a lower seat below the weir of the pool. It carries the night storey: a 6 x 18 m box that shoots 10 m out over the slope, with two children's rooms and a bath over the bar and the main bedroom with dressing room and bath in the cantilever, behind a fully glazed front and a 2.4 m loggia with a frameless glass railing. The side walls of the box are storey-high bridge walls, EPS between two thin concrete skins that carry the load, back-spanning 8 m; their few small windows are placed for the room behind each, with wide posts between them and none near the support; the east one stands on the wall between hall and dining down to the cellar. The entrance lies under the cantilever at the end of the path that arrives from the west along the contour, a swing hangs from the soffit over a bed of gravel beyond the forecourt and moves across the slope, and a signal-red pipe of 273 mm rises plumb from its base plate on a footing in the slope and sweeps in one quarter of an ellipse up to the soffit at the tip. A rooflight over the kitchen island lights the dug-in back of the bar, and a frameless glass guard on its uphill parapet keeps people on the lawn off the roof; the outer skins are concrete pigmented sand ochre with upright ribs cast between irregular planks. Cellar with storeroom and heat pump below the back span; 276 m2 gross floor area.",
            "Ein modernes Einfamilienhaus an einem nach Süden fallenden Hang von 25 %. Das Erdgeschoss ist das Taggeschoss: ein Riegel von 8 x 15 m quer zum Hang, hinten eingegraben, mit Eingangshalle, Gäste-WC, Waschküche und Vorrat unter dem Kasten und Kochen, Essen und Wohnen in einem Raum, der sich zur Terrasse und zum Infinity-Pool an ihrer Kante öffnet; die Terrasse endet 0,75 m über dem Rasen, unter den 1,0 m, ab denen eine Absturzsicherung nötig wäre, und eine Gartentreppe mit Handlauf führt hinunter zu einem Podest, einem Weg entlang der Höhenlinie und einem unteren Sitzplatz unter dem Überlauf des Pools. Es trägt das Nachtgeschoss: einen Kasten von 6 x 18 m, der 10 m über den Hang auskragt, mit zwei Kinderzimmern und einem Bad über dem Riegel und dem Elternzimmer mit Ankleide und Bad in der Auskragung, hinter einer ganz verglasten Front und einer 2,4 m tiefen Loggia mit rahmenlosem Glasgeländer. Die Seitenwände des Kastens sind geschosshohe Brückenwände, EPS zwischen zwei dünnen tragenden Betonschalen, mit 8 m Rückfeld; ihre wenigen kleinen Fenster sitzen passend zum Raum dahinter, mit breiten Pfeilern dazwischen und ohne Öffnung nahe dem Auflager; die östliche steht bis in den Keller auf der Wand zwischen Halle und Essen. Der Eingang liegt unter der Auskragung am Ende des Wegs, der von Westen entlang der Höhenlinie ankommt, unter der Untersicht hängt hinter dem Vorplatz über einem Kiesbett eine Schaukel, die quer zum Hang schwingt, und ein signalrotes Rohr von 273 mm steigt lotrecht von seiner Fussplatte auf einem Fundament im Hang und schwingt in einem Viertel einer Ellipse zur Untersicht an der Spitze. Ein Oberlicht über der Kochinsel belichtet den eingegrabenen Rücken des Riegels, und ein rahmenloses Glasgeländer auf seiner bergseitigen Brüstung hält Menschen auf dem Rasen vom Dach fern; die Aussenschalen sind sandocker pigmentierter Beton mit senkrechten Rippen, zwischen unregelmässigen Bohlen gegossen. Keller mit Abstellraum und Wärmepumpe unter dem Rückfeld; 276 m2 Bruttogeschossfläche."),
        "tags": [{"id": id, "title": T(en, de)} for id, en, de in tags],
        "provenance": {"author": "Semio staffage house authors (01)", "method": "handcrafted", "created": "2026-12-10", "references": references(), "notes": T("Written by the author script author-slope-cantilever-house.py of the ticket; every number is a named parameter of model.py. The dimensions are those of the site model: the house with its terrain block of 25 x 22.6 m.", "Geschrieben vom Autorenskript author-slope-cantilever-house.py des Tickets; jede Zahl ist ein benannter Parameter von model.py. Die Abmessungen sind jene des Geländemodells: das Haus mit seinem Geländeblock von 25 x 22,6 m.")},
        "dimensions": {"heightM": rnd(M.Y_PARAPET + M.COPING - M.Y_DATUM), "widthM": M.X_PLOT[1] - M.X_PLOT[0], "depthM": M.Z_PLOT[1] - M.Z_PLOT[0], "massKg": round(total, 1)},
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
            T("The cantilever is one member: two storey-high bridge walls, each two reinforced concrete skins 60 x 3700 mm on an EPS core (I = 1.01 m4, uncracked, the small windows neglected) carry the floor and the roof slab between them and span back 8 m over the lower storey, held down by its weight; the pipe meets the soffit under a steel saddle on a sliding pad and carries only itself.", "Die Auskragung ist ein Stab: Zwei geschosshohe Brückenwände aus je zwei Stahlbetonschalen 60 x 3700 mm auf einem EPS-Kern (I = 1,01 m4, ungerissen, die kleinen Fenster vernachlässigt) tragen Boden- und Dachplatte zwischen sich und spannen 8 m über das Untergeschoss zurück, von dessen Gewicht gehalten; das Rohr trifft die Untersicht unter einem Stahlsattel auf einem Gleitlager und trägt nur sich selbst."),
            T("Five foundation points share the load by the equal-stiffness assumption of the solver: the four corners of the cellar box, whose weight on the 8 m back span holds the 10 m cantilever down with a factor of 2.2 against tipping over the downhill cellar wall, and the middle of the strip foundation under the east end wall of the bar, which carries the bar roof and takes no part in holding the cantilever; no support is in tension in any load case; the east bridge wall continues as a concrete wall between hall and dining down to the cellar; the terrain, the garden walls and the pool shell are not weighed, the pool water is.", "Fünf Fundamentpunkte teilen die Last nach der Annahme gleicher Steifigkeit des Lösers: die vier Ecken des Kellerkastens, dessen Gewicht auf dem 8 m langen Rückfeld die 10 m weite Auskragung mit 2,2-facher Sicherheit gegen Kippen über die talseitige Kellerwand hält, und die Mitte des Streifenfundaments unter der östlichen Stirnwand des Riegels, das das Riegeldach trägt und am Halten der Auskragung nicht beteiligt ist; kein Auflager erhält in irgendeinem Lastfall Zug; die östliche Brückenwand läuft als Betonwand zwischen Halle und Essen bis in den Keller; Gelände, Gartenmauern und Poolschale werden nicht gewogen, das Poolwasser schon."),
        ], "clinical": False},
        "presentation": {"defaultPose": "self-weight", "defaultClip": "sun-and-shade", "defaultScale": 100, "viewAzimuthDeg": 35},
        "exports": ["svg", "pdf", "dxf", "dwg", "png-sequence", "mp4", "webm", "component", "glb", "fbx", "model", "model-zip"],
        "building": building(),
        "completion": "authored",
    }


def main():
    """🚀️ Writes the document."""
    document = {"$schema": "../../../🧬️schema/🔣️.json#/$defs/AssetDocument", "version": "semio.staffage/v2", "asset": asset()}
    document["asset"]["structure"]["assumptions"].append(stability.note("slope-cantilever-house"))
    shear.set_note(document, "slope-cantilever-house")
    ties.set_ties(document, "slope-cantilever-house")
    visible.keep_visible(document)
    with open(os.path.join(HERE, "🔣️.json"), "w", encoding="utf-8") as handle:
        json.dump(document, handle, ensure_ascii=False, indent=1)
        handle.write("\n")
    a = document["asset"]
    print("written", {k: len(v["body"]) for k, v in a["volumes"].items()}, "mass", a["dimensions"]["massKg"], {r["id"]: r["areaM2"] for r in a["thermal"]["regions"]})


if __name__ == "__main__":
    main()
