"""🎨 Street court house in aquarell: a light grey concrete block with irregular larch timbers running up its walls, the top storey pushed out over the street with a glazed loggia, and on its roof a crimson court under seven ultramarine arches."""
import sys
from h_kit import *

PALETTE = {
    "skin": ("skin", "neutral-tint-pale", 0.75), "mark": ("larch", "burnt-sienna", 0.5), "shade": ("skin", "neutral-tint", 0.5), "cool": ("skin", "shadow-blue", 0.6), "rim": ("coping", "paper", 0.95),
    "glass": ("glass", "ultramarine-pale", 0.75), "glint": ("glass", "ultramarine", 0.5), "plate": ("rail-glass", "ultramarine-pale", 0.9), "pavers": ("paving", "neutral-tint-pale", 0.85), "paving": ("paving", "paper", 0.92),
    "larch": ("larch", "burnt-sienna-pale", 0.75), "court": ("court-surface", "alizarin", 0.55), "chalk": ("line-paint", "paper", 0.97), "pipe": ("pipe-steel", "ultramarine", 0.6), "net": ("net", "shadow-blue", 0.8),
    "door": ("door", "burnt-sienna", 0.5), "gate": ("frame", "neutral-tint", 0.45), "steel": ("steel", "neutral-tint", 0.45),
    "lawn": ("lawn", "sap-green-pale", 0.8), "lawn-d": ("lawn", "sap-green", 0.55), "soil": ("soil", "burnt-sienna-pale", 0.7), "soil-d": ("soil", "sepia", 0.3), "street": ("asphalt", "neutral-tint", 0.4),
    "room": ("plasterboard", "sepia", 0.35), "floor": ("screed", "yellow-ochre-pale", 0.8),
}
NOTES = ("Painted by hand for the aquarell style on the rig of the street court house; the realistic model was only read for the plot, the levels, the outlines of the lower block and of the pushed-out top storey, the timbers of the facade, the chosen windows, the court and its blue arches.",
         "Von Hand für den Aquarell-Stil auf dem Rig des Strassenhauses mit Spielfeld gemalt; das realistische Modell wurde nur für das Grundstück, die Höhen, die Umrisse des unteren Blocks und des vorgeschobenen obersten Geschosses, die Hölzer der Fassade, die gewählten Fenster, das Spielfeld und seine blauen Bögen gelesen.")
EAST = [(-8.3, -5.9, 0.15, 2.45), (-3.5, -1.1, 1.25, 2.45), (6.45, 8.85, 1.55, 2.45), (-8.3, -5.9, 4.15, 5.55), (-3.5, -1.1, 4.65, 5.55), (0.85, 1.65, 4.65, 5.55), (3.9, 4.7, 4.65, 5.55), (6.45, 8.85, 4.15, 5.55), (-3.3, -1.3, 7.25, 8.6), (0.85, 1.65, 7.7, 8.6), (3.45, 5.15, 7.45, 8.6), (8.25, 8.85, 7.25, 7.85), (12.4, 13.0, 7.1, 7.7)]
WEST = [(-8.3, -5.9, 0.15, 2.45), (-3.5, -1.1, 0.15, 2.45), (0.85, 1.65, 2.6, 4.4), (5.0, 5.8, 1.55, 2.45), (6.7, 9.1, 1.05, 2.45), (-8.3, -5.9, 4.15, 5.55), (-3.5, -1.1, 4.15, 5.55), (5.0, 5.8, 4.65, 5.55), (6.7, 9.1, 4.15, 5.55), (-3.3, -1.3, 7.25, 8.6), (0.85, 1.65, 5.7, 7.5), (5.0, 5.8, 7.7, 8.6), (7.6, 8.2, 7.45, 8.05), (12.4, 13.0, 7.1, 7.7)]
STREET = [(-3.9, -1.3, 0.15, 2.45), (1.3, 3.9, 0.15, 2.45), (-3.9, -1.3, 4.15, 5.55), (1.3, 3.9, 4.15, 5.55)]
GARDEN = [(-3.7, -0.7, 0.15, 2.45), (0.7, 3.7, 0.15, 2.45), (-3.7, -0.7, 4.15, 5.55), (0.7, 3.7, 4.15, 5.55)]
WALL = [(-10.0, -0.25), (10.0, -0.25), (10.0, 5.75), (14.0, 5.75), (14.0, 9.8), (-6.0, 9.8), (-6.0, 6.55), (-10.0, 6.55)]
ARCHES = [-0.75 + 14.5 / 6 * i for i in range(7)]
half = lambda n: [(4.3 * math.sin(math.radians(a)), 9.8 + 3.64 * math.cos(math.radians(a))) for a in [-90 + 180 * k / n for k in range(n + 1)]]


def paint(scale):
    """🖌️ One scale of the house."""
    p = House("street-court-house", scale, PALETTE)
    L = p.level
    p.brush = True
    g = (6, 2.6, 1.6, 1)[L]
    b = 0.012 * g
    hatch = "granulation" if L >= 2 else None
    least = (1.2, 0.8, 0.6, 0.0)[L]
    r = (0.12, 0.09, 0.065, 0.058)[L]
    steps, widths = ((0.62, 0.95, 0.48, 1.1, 0.72, 0.55, 0.85), (0.16, 0.26, 0.13, 0.22, 0.28)) if L == 3 else ((1.15, 1.6, 0.95, 1.4), (0.3, 0.42, 0.34))
    timbers = lambda a0, a1, foot, top, o, beat=0: upright(a0, a1, foot, top, o, steps, widths, beat, margin=(0.3, 0.42), ends=(0.0, 0.0, 0.0, 0.0, 0.0))
    twin = {("e", 3): (7, (14.75, 0, 0)), ("e", 5): (9, (0, 3.05, 0)), ("w", 0): (1, (4.8, 0, 0)), ("w", 5): (6, (4.8, 0, 0)), ("w", 2): (10, (0, 3.1, 0)), ("w", 7): (11, (0, 3.05, 0)), ("g", 0): (1, (0, 0, 4.4)), ("g", 2): (3, (0, 0, 4.4))} if L < 3 else {}  # equal openings of one wall share one pane set twice
    if L == 0: twin = {k: v for k, v in twin.items() if k not in (("e", 5), ("w", 7))}
    twice = lambda wall, i: (2, twin[wall, i][1]) if (wall, i) in twin else None
    second = lambda wall, i: any(k[0] == wall and v[0] == i for k, v in twin.items())
    small = lambda o: o[1] - o[0] < 1.0 and o[3] - o[2] < 1.0

    p.lay(E_, "soil", "site", "soil", -22, -1.15, 18, 0, 30, sway=((0.02, -0.02, 0.015), (0.03, -0.02), (-0.04, 0.03, -0.03), (0.03, -0.02)), hatch=hatch)
    p.touch(E_, "lawn", "site", "lawn-d", [(-22, 0.0, K), (-8, b), (4, -b / 2), (14, 0.0, K), (14, -0.2 - b, K), (2, -0.2 - 2 * b), (-9, -0.17 - b), (-22, -0.2 - b, K)], 30.1)
    p.touch(E_, "street", "site", "street", [(14, 0.0, K), (16, 0.0, K), (18, -0.12, K), (18, -0.4 - b, K), (14, -0.4 - b, K)], 30.1)
    if L >= 1: p.touch(E_, "soil-drop", "site", "soil-d", [(8.0, -1.1), (17.9, -1.1, K), (17.9, -0.7), (14.4, -0.85), (11.0, -1.0)], 30.2)
    if L >= 1:
        p.lay(E_, "terrace-guard", "house", "plate", -9.8, 6.55, -6.0, 7.45, 4.2, role="glazing")
        p.lay(E_, "roof-guard", "house", "plate", -5.8, 9.8, -0.8, 10.55, 4.2, role="glazing")
        p.form(E_, "roof-stair", "house", "steel", [(-8.2, 6.5, K), (-8.2, 7.95, K), (-7.1, 7.95, K), (-6.0, 9.5, K), (-6.0, 7.8, K), (-7.1, 6.5, K)], 2.0, role="texture")
    p.many(E_, "arches", "court-fence", "pipe", [[(x - r, 9.8), (x + r, 9.8), (x + r, 13.5), (x - r, 13.5)] for x in ARCHES], 4.25)
    p.many(E_, "purlins", "court-fence", "pipe", [[(-0.75, y - 0.6 * r), (13.75, y - 0.6 * r), (13.75, y + 0.6 * r), (-0.75, y + 0.6 * r)] for y in (12.41, 13.44)], 4.26)
    if L >= 2: p.lay(E_, "net", "court-fence", "net", -0.75, 9.8, 13.75, 13.4, 4.1, role="texture")
    if L >= 1: p.many(E_, "hoop", "house", "steel", [[(13.4, 9.8), (13.6, 9.8), (13.6, 12.6), (12.2, 12.6), (12.2, 12.42), (13.4, 12.42)], [(12.12, 12.2), (12.26, 12.2), (12.26, 13.1), (12.12, 13.1)]], 0.1)
    p.form(E_, "wall", "house", "skin", [(-10.0, 0.0, K), (-10.0 - b / 2, 3.0), (-10.0, 6.55, K), (-6.0, 6.55, K), (-6.0, 9.8, K), (4.0, 9.8 + b), (14.0, 9.8, K), (14.0, 5.75, K), (12.0, 5.75 - b / 2), (10.0, 5.75, K), (10.0, 0.0, K)], 4.5, cover=L >= 1)
    if L >= 2: p.facade("skin-east", "house", "skin", "s", -4.5, WALL, (), timbers(-9.9, -6.0, 0.0, 6.55, EAST) + timbers(-6.0, 10.0, 0.0, 9.8, EAST, 2) + timbers(10.0, 13.9, 5.75, 9.8, EAST, 4), thick=0.04)
    for i, o in enumerate(EAST):
        if L == 0 and small(o) and i not in (5, 12): continue
        if L and i == 0:
            p.window("east-1", "house", "s", -8.3, -7.1, 0.15, 2.45, -4.5)
            p.window("east-1-slide", "sliding-door", "s", -7.1, -5.9, 0.15, 2.45, -4.5, back=1, glint=L == 3)
            continue
        p.window(f"east-{i + 1}", "sliding-door" if i == 0 else "house", "s", *o, -4.5, ink="glint" if small(o) else "glass", glint=L == 3 and not small(o) and i not in (2, 4) or L == 2 and i in (0, 7), least=least, again=twice("e", i), model=not second("e", i))
    p.touch(E_, "wall-shade", "house", "shade", [(10.05, 5.78, K), (13.97, 5.78, K), (13.97, 9.7, K), (13.72, 9.3), (13.65, 7.2), (13.2, 6.2), (10.05, 6.02, K)], 4.56)
    p.touch(E_, "corner-shade", "house", "shade", [(9.7, 0.03, K), (9.97, 0.03, K), (9.97, 5.6, K), (9.76, 5.2), (9.66, 2.4)], 4.56)
    if L >= 2: p.line(E_, "coping", "house", [(-5.95, 9.66), (4.0, 9.67), (13.95, 9.66)], 4.57)
    p.lay(E_, "veranda", "house", "larch", -13, 0.0, -5.2, 0.17, 6.3)
    p.cast(E_, "ground-dash", "site", [(9.8, 0.0), (12.0, b), (14.6, 0.0), (14.0, -0.05 - 2 * b), (10.4, -0.05 - 2 * b)])

    p.lay(F_, "soil", "site", "soil", -8.5, -1.15, 8.5, 0, 30, sway=((0.02, -0.02, 0.015), (0.03, -0.02), (-0.04, 0.03, -0.03), (0.03, -0.02)), hatch=hatch)
    p.touch(F_, "street", "site", "street", [(-8.5, 0.0, K), (0.0, b), (8.5, 0.0, K), (8.5, -0.24 - b, K), (1.0, -0.22 - 2 * b), (-8.5, -0.24 - b, K)], 30.1)
    arch = half((10, 14, 20, 26)[L])
    p.pipe("arch", "court-fence", "pipe", [(ARCHES[0], y, z, r) for z, y in arch], views=(F_,), again=(7, (14.5 / 6, 0, 0)))
    if L >= 1: p.form(F_, "net", "court-fence", "net", [(-4.2, 9.8, K)] + [(z * 0.98, 9.8 + (y - 9.8) * 0.98) for z, y in arch[1:-1]] + [(4.2, 9.8, K)], 0.1, role="texture")
    if L >= 1: p.many(F_, "hoop", "house", "steel", [[(-0.07, 9.8), (0.07, 9.8), (0.07, 12.4), (-0.07, 12.4)], [(-0.6, 12.25), (0.6, 12.25), (0.6, 13.1), (-0.6, 13.1)]], 12.0)
    if L >= 1: p.lay(F_, "veranda", "house", "larch", -6.3, 0.0, -4.5, 0.17, 6.0)
    p.lay(F_, "street-wall", "house", "skin", -4.5, 0.0, 4.5, 5.8, 10.0)
    if L >= 2: p.facade("skin-street", "house", "skin", "e", 10.0, box2(-4.46, -0.25, 4.46, 5.75), (), timbers(-4.4, 4.4, 0.0, 5.75, STREET, 1), thick=0.04)
    p.window("gate", "house", "e", *STREET[0], 10.0, ink="gate", solid="body")
    p.window("entrance-door", "house", "e", 1.3, 2.4, 0.15, 2.45, 10.0, ink="door", solid="body")
    p.window("sidelight", "house", "e", 2.4, 3.9, 0.15, 2.45, 10.0)
    p.window("family", "house", "e", *STREET[2], 10.0, glint=L == 3, again=(2, (0, 0, 5.2)) if L < 3 else None)
    p.window("bedroom-4", "house", "e", *STREET[3], 10.0, glint=L >= 2, model=L == 3)
    p.touch(F_, "under", "house", "shade", [(-4.47, 5.73, K), (4.47, 5.73, K), (4.47, 3.2), (4.1, 4.4), (1.5, 4.95), (-4.47, 5.15, K)], 10.1)
    p.lay(F_, "street-front", "house", "skin", -4.5, 5.75, 4.5, 9.8, 14.0, cover=True)
    p.window("loggia", "house", "e", -4.1, 4.1, 6.35, 8.95, 14.01, model=False, glint=L >= 1)
    if L >= 1:
        p.touch(F_, "loggia-cool", "house", "glint", [(-4.08, 9.03, K), (4.08, 9.03, K), (4.08, 8.6), (0.6, 8.75), (-3.5, 8.55), (-3.8, 7.6), (-4.08, 7.5, K)], 14.1)
        p.lay(F_, "loggia-railing", "house", "plate", -4.1, 6.35, 4.1, 7.4, 14.11, role="body" if L >= 2 else "glazing")
    if L == 3:
        for i, z in enumerate((-2.05, 0.0, 2.05)): p.line(F_, f"mullion-{i + 1}", "house", [(z, 7.42), (z + 0.01, 8.2), (z, 9.04)], 14.12)
    if L >= 2: p.many(F_, "front-timbers", "house", "mark", [[(z, 9.2), (z + w, 9.2), (z + w, 9.62), (z, 9.62)] for z, w in ((-3.6, 0.2), (-2.5, 0.28), (-1.5, 0.16), (0.1, 0.26), (1.4, 0.18), (2.3, 0.28), (3.6, 0.2))], 14.05)
    p.touch(F_, "front-shade", "house", "shade", [(-4.45, 5.78, K), (4.47, 5.78, K), (4.47, 9.7, K), (4.2, 9.3), (4.2, 6.8), (3.9, 6.1), (-4.45, 6.0, K)], 14.13)
    p.cast(F_, "ground-dash", "site", [(-4.9, 0.0), (0.0, b), (5.2, 0.0), (4.6, -0.05 - 2 * b), (-4.2, -0.05 - 2 * b)])

    p.lay(P_, "lawn", "site", "lawn", -22, -8.5, 14, 8.5, 0, sway=((0.03, -0.03, 0.02), (-0.03, 0.03), (0.03, -0.03, 0.03), (0.03, -0.02)))
    p.lay(P_, "street", "site", "street", 14, -8.5, 18, 8.5, 0.01, role="texture")
    p.touch(P_, "lawn-drop", "site", "lawn-d", [(-21.9, -8.4, K), (-9.0, -8.4, K), (-13.6, -7.4), (-18.0, -6.4), (-21.9, -3.4, K)], 0.01)
    if L >= 1: p.touch(P_, "lawn-top", "site", "lawn-d", [(-20.6, 4.6), (-18.8, 7.4), (-15.4, 7.8), (-16.4, 5.4), (-18.8, 3.8)], 0.01)
    p.form(P_, "forecourt", "site", "paving", [(-5.2, -6.3, K), (14, -6.3, K), (14, 4.9, K), (9.97, 4.9, K), (9.97, -4.47, K), (-5.2, -4.47, K)], 0.02)
    p.form(P_, "veranda", "house", "larch", [(-13, 4.5, K), (-13, -6.3, K), (-5.2, -6.3, K), (-5.2, -4.5, K), (-10, -4.5, K), (-10, 4.5, K)], 0.15)
    for i, x in enumerate((-12.5, -12.0, -11.5, -11.0, -10.5) if L == 3 else (-12.0, -11.0) if L == 2 else ()): p.line(P_, f"board-{i + 1}", "house", [(x, -6.2), (x + 0.008, 0.0), (x, 4.4)], 0.16)
    p.cast(P_, "ground-pool", "site", [(14.0, 4.5, K), (15.4, 3.4), (15.5, -4.2), (14.6, -6.0), (-4.6, -6.2), (-6.0, -4.5, K), (14.0, -4.5, K)])
    p.lay(P_, "terrace", "house", "rim", -10, -4.5, -6, 4.5, 6.55)
    p.lay(P_, "terrace-floor", "house", "pavers", -9.6, -4.1, -6.0, 4.1, 6.56, role="glazing")
    if L >= 1: p.form(P_, "roof-stair", "house", "steel", [(-8.2, -0.5, K), (-8.2, -4.1, K), (-6.0, -4.1, K), (-6.0, 0.5, K), (-7.1, 0.5, K), (-7.1, -0.5, K)], 8.0, role="texture")
    p.lay(P_, "roof", "house", "rim", -6, -4.5, 14, 4.5, 9.8)
    p.lay(P_, "roof-deck", "house", "pavers", -5.6, -4.1, -1.0, 4.1, 9.81, role="glazing")
    p.lay(P_, "court", "house", "court", -1.0, -4.1, 13.6, 4.1, 9.81, role="texture")
    if L >= 1:
        w = 0.05 if L == 3 else 0.08 if L == 2 else 0.14
        p.many(P_, "court-lines", "house", "chalk", [[(-0.4, -3.95), (13.4, -3.95), (13.4, 3.95), (-0.4, 3.95), (-0.4, 3.95 - w), (13.4 - w, 3.95 - w), (13.4 - w, -3.95 + w), (-0.4, -3.95 + w)], [(-0.4, -3.95), (-0.4 + w, -3.95), (-0.4 + w, 3.95), (-0.4, 3.95)], [(7.6, -2.45), (13.4, -2.45), (13.4, -2.45 + w), (7.6 + w, -2.45 + w), (7.6 + w, 2.45 - w), (13.4, 2.45 - w), (13.4, 2.45), (7.6, 2.45)], [(7.6 + (1.82 + d) * math.cos(math.radians(a)), (1.82 + d) * math.sin(math.radians(a))) for d, turn_ in ((0.0, range(90, 271, 20)), (-w, range(270, 89, -20))) for a in turn_]], 9.82, role="glazing")
        p.touch(P_, "court-shade", "house", "shade", [(3.0, -4.07, K), (13.57, -4.07, K), (13.57, 1.4), (12.6, -1.6), (8.8, -3.0)], 9.825)
    p.many(P_, "arches", "court-fence", "pipe", [[(x - r, -4.36), (x + r, -4.36), (x + r, 4.36), (x - r, 4.36)] for x in ARCHES], 13.4)
    p.many(P_, "purlins", "court-fence", "pipe", [[(-0.75, z - 0.6 * r), (13.75, z - 0.6 * r), (13.75, z + 0.6 * r), (-0.75, z + 0.6 * r)] for z in (-3.0, 0.0, 3.0)], 13.41)
    if L >= 2: p.lay(P_, "roof-guard", "house", "glint", -5.83, 4.27, -0.8, 4.33, 10.55, role="glazing")

    p.cube("soil", "site", "soil", (-22, 18), (-1.15, -0.25), (-8.5, 8.5), role="ground")
    p.cube("lawn", "site", "lawn", (-22, 14.02), (-0.25, 0.0), (-8.5, 8.5), role="ground", r=0.03)
    p.cube("street", "site", "street", (14, 18), (-0.25, -0.01), (-8.5, 8.5), role="ground", r=0.03)
    p.push("forecourt", "site", "paving", "plan", [(-5.2, -6.3), (14, -6.3), (14, 4.9), (9.9, 4.9), (9.9, -4.4), (-5.2, -4.4)], -0.1, 0.02 if L < 2 else 0.05, role="ground")
    p.push("veranda", "house", "larch", "plan", [(-13, 4.5), (-13, -6.3), (-5.2, -6.3), (-5.2, -4.48), (-9.98, -4.48), (-9.98, 4.5)], -0.02, 0.15)
    t = 0.04 if L >= 2 else 0.0
    core, over = ("mark", 0.0) if L >= 2 else ("skin", 0.05)
    head = 9.42 if L >= 2 else 9.05
    walls = [(-10 + t, -0.85), (10 - t, -0.85), (10 - t, 5.75), (14 - t, 5.75), (14 - t, head), (-6 + t, head), (-6 + t, 6.25), (-10 + t, 6.25)]
    q = 4.1 if L else 4.05
    for name, face, at in (("east", "s", -4.5 + t), ("west", "n", 4.5 - t)): p.facade("wall-" + name, "house", core, face, at, walls, thick=4.5 - t - q, draw=False, role="body")
    for name, face, at, y0, y1 in (("street", "e", 10 - t, -0.85, 5.75), ("garden", "w", -10 + t, -0.85, 6.25), ("garden-top", "w", -6 + t, 6.2, head)): p.facade("wall-" + name, "house", core, face, at, box2(-q, y0, q, y1), thick=0.35, draw=False)
    p.push("top-slab", "house", core, "plan", [(-5.7, -q), (14 - t, -q), (14 - t, q), (1.95, q), (1.95, 3.5), (0.55, 3.5), (0.55, q), (-5.7, q)], 5.75, 6.35)
    if L >= 2: p.cube("loggia-head", "house", core, (11.5, 14 - t), (8.95, 9.42), (-q, q), r=0.0)
    if L == 3: p.push("top-floor", "house", "floor", "plan", [(-5.6, -q), (11.8, -q), (11.8, q), (1.95, q), (1.95, 3.5), (0.55, 3.5), (0.55, q), (-5.6, q)], 6.3, 6.37, role="texture")
    end = (11.1, 11.25, 11.4, 11.4)[L]
    p.push("rooms", "house", "room", "side", [(-8.8, 0.05), (8.8, 0.05), (8.8, 6.3), (end, 6.3), (end, 9.42), (-4.8, 9.42), (-4.8, 6.3), (-8.8, 6.3)], -3.6, 3.6, role="detail")
    if L: p.cube("rooms-floor", "house", "floor", (-9.67, 9.67), (-0.05, 0.15), (-q, q), role="texture", r=0.0)
    p.push("parapet", "house", "rim" if t else "skin", "plan", box2(-6 + t, -4.5 + t, 14 - t, 4.5 - t), head, 9.8, holes=(box2(-5.6, -4.1, 13.6, 4.1),))
    p.push("terrace-parapet", "house", "rim" if t else "skin", "plan", [(-10 + t, -4.5 + t), (-6.0, -4.5 + t), (-6.0, -4.1), (-9.6, -4.1), (-9.6, 4.1), (-6.0, 4.1), (-6.0, 4.5 - t), (-10 + t, 4.5 - t)], 6.25, 6.55)
    p.cube("terrace-floor", "house", "pavers", (-9.62, -5.9), (6.2, 6.4), (-4.12, 4.12), role="texture", r=0.0)
    lift = (9.4, 9.52)
    p.cube("roof-deck", "house", "pavers", (-5.62, -1.0), lift, (-4.12, 4.12), role="texture", r=0.0)
    p.cube("court", "house", "court", (-1.0, 13.62), lift, (-4.12, 4.12), role="texture", r=0.0)
    if L >= 1:
        w = 0.07 if L >= 2 else 0.14
        p.push("court-line", "house", "chalk", "plan", box2(-0.4, -3.95, 13.4, 3.95), lift[1] - 0.02, lift[1] + 0.012, holes=(box2(-0.4 + w, -3.95 + w, 13.4 - w, 3.95 - w),), role="detail")
        circle = [(7.6 + d * math.cos(math.radians(a)), d * math.sin(math.radians(a))) for d, turn_ in ((1.82, range(90, 271, 15)), (1.82 - w, range(270, 89, -15))) for a in turn_]
        p.push("court-key", "house", "chalk", "plan", [(13.35, 2.45), (7.6, 2.45)] + circle[:13] + [(7.6, -2.45), (13.35, -2.45), (13.35, -2.45 + w), (7.6 + w, -2.45 + w), (7.6 + w, -1.82 + w)] + circle[13:][1:-1] + [(7.6 + w, 1.82 - w), (7.6 + w, 2.45 - w), (13.35, 2.45 - w)], lift[1] - 0.02, lift[1] + 0.014, role="detail")
        p.push("hoop", "house", "steel", "side", [(13.45, 9.45), (13.57, 9.45), (13.57, 12.55), (12.24, 12.55), (12.24, 12.43), (13.45, 12.43)], -0.06, 0.06, role="detail")
        p.cube("backboard", "house", "plate", (12.18, 12.25), (12.25, 13.15), (-0.6, 0.6), role="detail", r=0.02)
        guard = lambda q, y0, y1, id: p.push(id, "house", "plate", "plan", band([(x, 0, z) for x, z in q], 0.025), y0, y1, role="glazing")
        guard([(-6.0, -4.3), (-9.8, -4.3), (-9.8, 4.3), (-6.0, 4.3)], 6.5, 7.45, "terrace-guard")
        guard([(-0.85, -4.3), (-5.8, -4.3), (-5.8, -0.5)], 9.75, 10.55, "roof-guard-a")
        guard([(-5.8, 0.5), (-5.8, 4.3), (-0.85, 4.3)], 9.75, 10.55, "roof-guard-b")
        p.cube("loggia-railing", "house", "plate", (13.67, 13.73), (6.33, 7.4), (-4.1, 4.1), role="glazing", r=0.01)
        n = {3: 8, 2: 5, 1: 3}[L]
        for name, x0, y0, y1, za, zb in (("lower", -8.2, 6.4, 7.92, -0.5, -2.8), ("upper", -7.1, 7.92, 9.5, -2.8, -0.5)):
            treads = [q for k in range(n) for q in ((za + (zb - za) * k / n, y0 + (y1 - y0) * (k + 1) / n), (za + (zb - za) * (k + 1) / n, y0 + (y1 - y0) * (k + 1) / n))]
            p.push("roof-stair-" + name, "house", "steel", "front", [(za, y0 - 0.02)] + treads + [(zb, y1 - 0.3)], x0, x0 + 1.0)
        p.cube("roof-stair-landing", "house", "steel", (-8.2, -6.0), (7.84, 7.95), (-4.08, -2.78), r=0.01)
    if L >= 2:
        p.cube("soffit", "house", "skin", (9.98, 14.0), (5.71, 5.76), (-4.5, 4.5), r=0.0)
        p.facade("skin-west", "house", "skin", "n", 4.5, WALL, (), timbers(-9.9, -6.0, 0.0, 6.55, WEST, 1) + timbers(-6.0, 10.0, 0.0, 9.8, WEST, 4) + timbers(10.0, 13.9, 5.75, 9.8, WEST, 0), thick=0.04)
        p.facade("skin-garden", "house", "skin", "w", -10.0, box2(-4.46, -0.25, 4.46, 6.55), (), timbers(-4.4, 4.4, 0.0, 6.55, GARDEN, 3), thick=0.04)
        p.facade("skin-garden-top", "house", "skin", "w", -6.0, box2(-4.46, 6.25, 4.46, 9.8), (), timbers(-4.4, 4.4, 6.4, 9.8, [(-0.45, 0.45, 6.45, 8.45), (1.75, 2.65, 6.45, 8.45)], 2), thick=0.04)
        p.facade("loggia-frame", "house", "skin", "e", 14.0, box2(-4.46, 5.75, 4.46, 9.8), [(-4.1, 4.1, 6.35, 8.95)], [[(z, 9.18), (z + w_, 9.18), (z + w_, 9.4), (z, 9.4)] for z, w_ in ((-3.6, 0.2), (-2.5, 0.28), (-1.5, 0.16), (0.1, 0.26), (1.4, 0.18), (2.3, 0.28), (3.6, 0.2))], thick=0.04, draw=False)
    for i, o in enumerate(WEST):
        if L == 0 and small(o) and i != 13: continue
        p.window(f"west-{i + 1}", "house", "n", *o, 4.5, ink="glint" if small(o) else "glass", least=least, again=twice("w", i), model=not second("w", i))
    for i, o in enumerate(GARDEN): p.window(f"garden-{i + 1}", "house", "w", *o, -10.0, glint=L == 3, again=twice("g", i), model=not second("g", i))
    p.window("terrace-door", "house", "w", -0.45, 0.45, 6.4, 8.45, -6.0, again=(2, (0, 0, 2.2)) if L < 3 else None)
    if L == 3: p.window("guest-door", "house", "w", 1.75, 2.65, 6.4, 8.45, -6.0)
    p.window("loggia", "house", "e", -4.1, 4.1, 6.35, 8.95, 11.95, draw=False, glint=L >= 2)
    p.cube("purlins", "court-fence", "pipe", (-0.75, 13.75), (12.37, 12.45) if L >= 2 else (12.35, 12.47), (-3.04, -2.96) if L >= 2 else (-3.06, -2.94), r=0.03, again=(2, (0.0, 0.0, 6.0)))
    p.cube("ridge", "court-fence", "pipe", (-0.75, 13.75), (13.4, 13.48) if L >= 2 else (13.36, 13.48), (-0.04, 0.04) if L >= 2 else (-0.06, 0.06), r=0.03)

    if L == 2: p.leave({"model": "*-glint roof-stair-landing backboard", E_: "corner-shade coping soil-drop net *-glint", F_: "bedroom-4-glint loggia-glint veranda", P_: "lawn-top roof-guard board-2"})
    if L == 1: p.leave({"model": "backboard roof-stair-* court-key terrace-guard", E_: "corner-shade soil-drop roof-stair hoop terrace-guard roof-guard wall-paper", F_: "hoop loggia-glint loggia-cool veranda net", P_: "lawn-top roof-stair purlins court-shade"})
    if L == 0: p.leave({"model": "terrace-door west-14 entrance-door east-3 east-6 east-11 forecourt", E_: "ground-dash corner-shade east-3 east-6 east-11 purlins", F_: "ground-dash street-front-paper sidelight under", P_: "lawn-drop purlins forecourt ground-pool"})
    p.tell(
        (("A light grey town house in watercolour: one pale neutral wash for the wall in its stepped outline, and up it, in uneven rhythm, the larch timbers as broad strokes of burnt sienna that stop short of every window; the panes are flat blue, the few small ones full ultramarine; the top storey steps out over the street with a dark edge of shade under it, and on the roof lies a crimson court under seven thin ultramarine arches and a breath of blue for the net.", "Ein hellgraues Stadthaus in Aquarell: eine helle neutrale Lavierung für die Wand in ihrem gestuften Umriss, und daran hinauf in ungleichem Rhythmus die Lärchenhölzer als breite Striche gebrannter Siena, die vor jedem Fenster absetzen; die Scheiben sind flaches Blau, die wenigen kleinen volles Ultramarin; das oberste Geschoss tritt mit einer dunklen Schattenkante über die Strasse hinaus, und auf dem Dach liegt ein karminrotes Feld unter sieben dünnen Bögen in Ultramarin und einem Hauch Blau für das Netz."),
         ("The same stepped wall with a wider brush: half as many timbers, each broader, the windows at their places, the shade under the top storey, court and arches.", "Dieselbe gestufte Wand mit breiterem Pinsel: halb so viele Hölzer, jedes breiter, die Fenster an ihren Orten, der Schatten unter dem obersten Geschoss, Spielfeld und Bögen."),
         ("One grey wash for the stepped wall, the windows as blue touches at their places, one shade under the flight, the crimson court, the blue arches.", "Eine graue Lavierung für die gestufte Wand, die Fenster als blaue Tupfer an ihren Orten, ein Schatten unter dem Vorsprung, das karminrote Feld, die blauen Bögen."),
         ("A grey blot stepping out over the street, its larger windows, the crimson court and the row of blue arches on its back.", "Ein grauer Fleck, der über die Strasse hinaustritt, seine grösseren Fenster, das karminrote Feld und die Reihe blauer Bögen auf seinem Rücken.")),
        (("Two larch coloured cores, the upper pushed four metres out, with a grey plate of concrete on every wall in which the timbers and the windows are cut out, so the larch lies flush in the concrete; the loggia is open behind its frame; the court carries its white lines and hoop; the arches are one smooth curve set down seven times.", "Zwei lärchenfarbene Kerne, der obere vier Meter vorgeschoben, mit einer grauen Betonplatte an jeder Wand, aus der Hölzer und Fenster geschnitten sind, so dass die Lärche bündig im Beton liegt; die Loggia ist hinter ihrem Rahmen offen; das Feld trägt seine weissen Linien und den Korb; die Bögen sind eine glatte Kurve, siebenmal gesetzt."),
         ("The same cores and plates with fewer and broader timbers, the open loggia, the court with its lines, the seven arches.", "Dieselben Kerne und Platten mit weniger und breiteren Hölzern, die offene Loggia, das Feld mit seinen Linien, die sieben Bögen."),
         ("Two smooth grey blocks, the open loggia, the panes at their places, the court and the seven arches.", "Zwei glatte graue Blöcke, die offene Loggia, die Scheiben an ihren Orten, das Feld und die sieben Bögen."),
         ("The two blocks, the larger panes, the court and its arches.", "Die zwei Blöcke, die grösseren Scheiben, das Feld und seine Bögen.")),
        (f"Site block 40 x 17 m; lower block 20 x 9 m to 6.55 m, top storey 20 x 9 m from 5.75 to 9.8 m shifted 4 m to the street; court 14.6 x 8.2 m; arches 8.6 m wide and 3.64 m high, painted {2 * r:.2f} m thick; edges sway by 1 to 2 % of the form.", f"Geländeblock 40 x 17 m; unterer Block 20 x 9 m bis 6,55 m, oberstes Geschoss 20 x 9 m von 5,75 bis 9,8 m, 4 m zur Strasse verschoben; Feld 14,6 x 8,2 m; Bögen 8,6 m breit und 3,64 m hoch, {f'{2 * r:.2f}'.replace('.', ',')} m dick gemalt; Kanten schwanken um 1 bis 2 % der Form."),
        (("Furniture and interior, window frames, the cords of the net in the model, handrails of the outer stair, heat pump, gravel strip.", "Möbel und Innenausbau, Fensterrahmen, die Schnüre des Netzes im Modell, Handläufe der Aussentreppe, Wärmepumpe, Kiesstreifen."),
         ("As 1:50, and the mullions of the loggia, most boards of the veranda, the reflections of the model.", "Wie 1:50, dazu die Sprossen der Loggia, die meisten Dielen der Veranda, die Spiegelungen des Modells."),
         ("As 1:100, and the timbers, all pencil lines, the net over the side elevation.", "Wie 1:100, dazu die Hölzer, alle Bleistiftlinien, das Netz über der Seitenansicht."),
         ("As 1:200, and the lines of the court, the hoop, the glass plates, the outer stair, the small windows but one on each side.", "Wie 1:200, dazu die Linien des Felds, der Korb, die Glasplatten, die Aussentreppe, die kleinen Fenster bis auf eines je Seite.")),
        NOTES, marks=("The larch timbers are upright strokes " + ("0.13 to 0.28" if L == 3 else "0.3 to 0.42") + " m wide at uneven steps over all storeys, lifted 80 mm before every window.", "Die Lärchenhölzer sind aufrechte Striche von " + ("0,13 bis 0,28" if L == 3 else "0,3 bis 0,42") + " m Breite in ungleichen Schritten über alle Geschosse, 80 mm vor jedem Fenster abgesetzt."))


if __name__ == "__main__":
    for scale in sys.argv[1:] or ["50", "100", "200", "500"]:
        paint(int(scale))
