"""🎨 Corner football house in aquarell: a pale terracotta tube with roundels on its walls lying across a corner plot, cut off slantwise towards the street and open at both ends, a green pitch as its whole roof and seven flat ultramarine arches over it."""
import sys
from h_kit import *

PALETTE = {
    "skin": ("skin", "burnt-sienna-pale", 0.75), "mark": ("skin", "alizarin-pale", 0.7), "shade": ("skin", "burnt-sienna", 0.45), "cool": ("concrete", "shadow-blue", 0.6), "deep": ("skin", "sepia", 0.3), "rim": ("aluminium", "paper", 0.95),
    "stone": ("concrete", "neutral-tint-pale", 0.7), "paving": ("paving", "paper", 0.92), "turf": ("roof-turf", "sap-green", 0.6), "chalk": ("line-paint", "paper", 0.97), "goal": ("steel-white", "paper", 0.97),
    "glass": ("glass", "ultramarine-pale", 0.75), "glint": ("glass", "ultramarine", 0.5), "plate": ("safety-glass", "ultramarine-pale", 0.9), "door": ("oak", "burnt-sienna", 0.5), "timber": ("timber", "yellow-ochre", 0.55), "rope": ("rope", "graphite", 0.4),
    "pipe": ("steel-turquoise", "ultramarine", 0.6), "net": ("net", "shadow-blue", 0.8), "pad": ("epdm", "alizarin", 0.55), "water": ("water", "ultramarine", 0.6),
    "lawn": ("lawn", "sap-green-pale", 0.8), "lawn-d": ("lawn", "sap-green", 0.55), "soil": ("soil", "burnt-sienna-pale", 0.7), "soil-d": ("soil", "sepia", 0.3), "street": ("asphalt", "neutral-tint", 0.4),
    "room": ("partition", "sepia", 0.35), "floor": ("screed", "yellow-ochre-pale", 0.8),
}
NOTES = ("Painted by hand for the aquarell style on the rig of the corner football house; the realistic model was only read for the corner plot, the levels, the outlines of ground floor and slanted tube, the roundels, the chosen windows, terrace, pool, swing, pitch and its turquoise arches.",
         "Von Hand für den Aquarell-Stil auf dem Rig des Eckhauses mit Fussballfeld gemalt; das realistische Modell wurde nur für das Eckgrundstück, die Höhen, die Umrisse von Erdgeschoss und schräg geschnittener Röhre, die Rondelle, die gewählten Fenster, Terrasse, Pool, Schaukel, Spielfeld und seine türkisen Bögen gelesen.")
STREET = [(3.1, 3.7, 4.34, 4.94), (8.3, 9.7, 4.34, 5.6), (12.7, 13.3, 4.34, 4.94), (13.9, 14.5, 5.0, 5.6), (17.1, 18.5, 4.34, 5.6), (22.7, 23.3, 5.0, 5.6), (9.5, 10.9, 1.7, 2.3), (13.9, 14.5, 1.7, 2.3), (17.1, 18.5, 1.1, 2.3)]
GARDEN = [(0.6, 1.2, 4.34, 4.94), (3.0, 3.6, 4.34, 4.94), (7.0, 7.6, 4.34, 4.94), (9.8, 12.0, 3.68, 5.6), (14.5, 15.3, 4.34, 5.6), (19.0, 19.6, 4.34, 4.94), (22.2, 22.8, 4.34, 4.94), (6.6, 8.0, 0.15, 2.55), (9.0, 12.8, 0.15, 2.55), (13.8, 15.2, 0.15, 2.55)]
CHILD = [(-5.5, -4.1, 1.1, 2.55), (-2.45, -1.55, 0.15, 2.55), (1.3, 3.5, 1.1, 2.55), (4.9, 6.3, 0.15, 2.55)]
ENTRANCE = [(-6.44, -5.13, 0.15, 2.55), (-3.63, -2.32, 0.15, 2.55), (-1.49, -0.48, 0.15, 2.55), (2.36, 5.28, 0.15, 2.55)]
SLANT = (20.4, -7.6, 15)
ARCHES = [0.2 + 3.7 * i for i in range(7)]
side = lambda x1, g: [(5.0, -0.3), (g, -0.3), (g, 2.75), (x1, 2.75), (x1, 7.85), (0.0, 7.85), (0.0, 2.75), (5.0, 2.75)]
edge_x = lambda z, x0: x0 - (z + 7.6) * 4.07 / 15.2
roundel = lambda x, y, w, h: [(x + w / 2 * math.cos(math.radians(a)), y + h / 2 * math.sin(math.radians(a))) for a in range(15, 375, 30)]


def paint(scale):
    """🖌️ One scale of the house."""
    p = House("corner-football-house", scale, PALETTE)
    L = p.level
    p.brush = True
    g = (6, 2.6, 1.6, 1)[L]
    b = 0.012 * g
    hatch = "granulation" if L >= 2 else None
    least = (1.2, 0.8, 0.6, 0.0)[L]
    r = (0.13, 0.1, 0.07, 0.058)[L]
    size, step = ((0.62, 0.62), (0.98, 0.76)) if L == 3 else ((0.95, 0.95), (1.5, 1.12))
    dots = lambda a0, a1, y0, y1, o, bare=(): lattice(a0, a1, y0, y1, o, size, step, roundel, bare, 0.07)
    tiny = lambda o: o[1] - o[0] < 0.7 and o[3] - o[2] < 0.7
    n = (10, 14, 20, 26)[L]
    arch = [(-7.4 * math.cos(math.radians(180 * k / n)), 7.85 + 2.84 * math.sin(math.radians(180 * k / n))) for k in range(n + 1)]
    twin = {("s", 2): (3, (1.2, 0.66, 0)), ("s", 1): (4, (8.8, 0, 0)), ("n", 0): (1, (2.4, 0, 0)), ("n", 5): (6, (3.2, 0, 0)), ("n", 7): (9, (7.2, 0, 0))} if L < 3 else {}  # equal openings of one wall share one pane set twice
    if L == 0: twin = {k: v for k, v in twin.items() if k in (("s", 1), ("n", 7))}
    twice = lambda wall, i: (2, twin[wall, i][1]) if (wall, i) in twin else None
    second = lambda wall, i: any(k[0] == wall and v[0] == i for k, v in twin.items())

    # elevation from the long street
    p.lay(E_, "soil", "site", "soil", -6, -2.15, 40.17, 0, 30, sway=((0.02, -0.02, 0.015), (0.03, -0.02), (-0.04, 0.03, -0.03), (0.03, -0.02)), hatch=hatch)
    p.touch(E_, "street", "site", "street", [(-6, 0.0, K), (10, b), (26, -b / 2), (40.17, 0.0, K), (40.17, -0.3 - b, K), (18, -0.28 - 2 * b), (-6, -0.32 - b, K)], 30.1)
    if L >= 1: p.touch(E_, "soil-drop", "site", "soil-d", [(26.0, -2.1), (40.0, -2.1, K), (40.0, -1.3), (36.0, -1.6), (31.0, -1.95)], 30.2)
    p.many(E_, "arches", "house", "pipe", [[(x - r, 7.85), (x + r, 7.85), (x + r, 10.75), (x - r, 10.75)] for x in ARCHES], 7.4)
    p.many(E_, "purlins", "house", "pipe", [[(0.2, y - 0.6 * r), (22.4, y - 0.6 * r), (22.4, y + 0.6 * r), (0.2, y + 0.6 * r)] for y in (10.19, 10.69)], 7.41)
    if L >= 2: p.lay(E_, "net", "house", "net", 0.2, 7.85, 22.4, 10.65, 5.0, role="texture")
    if L >= 1: p.many(E_, "goals", "house", "goal", [[(x - 0.06, 7.85), (x + 0.06, 7.85), (x + 0.06, 8.77), (x - 0.06, 8.77)] for x in (1.3, 21.3)], 5.1)
    if L >= 1:
        p.touch(E_, "rope", "house", "rope", [(22.96, 0.5, K), (22.96, 2.8, K), (23.04, 2.8, K), (23.04, 0.5, K)], -4.0)
        p.lay(E_, "seat", "house", "timber", 22.82, 0.42, 23.18, 0.54, -3.9, role="texture")
    p.form(E_, "wall", "house", "skin", [(0.0, 2.75, K), (0.0 - b / 2, 5.0), (0.0, 7.85, K), (14.0, 7.85 + b), (28.4, 7.85, K), (28.4, 2.75, K), (24.0, 2.75 - b / 2), (20.4, 2.75, K), (20.4, 0.0, K), (5.0, 0.0, K), (5.0, 2.75, K)], 7.6, cover=L >= 1)
    if L >= 2: p.facade("skin-street", "house", "skin", "s", -7.6, side(28.4, 20.4), (), dots(0.1, 28.3, 2.85, 7.5, STREET, ((5, 0), (5, 1), (5, 2), (4, 0)) if L == 3 else ((3, 0),)) + dots(5.1, 20.3, 0.1, 2.75, STREET, ()))
    for i, o in enumerate(STREET):
        if L == 0 and tiny(o) and i not in (0, 5): continue
        p.window(f"street-{i + 1}", "house", "s", *o, -7.6, ink="glint" if tiny(o) else "glass", glint=L == 3 and not tiny(o) and i != 6 or L == 2 and i == 1, least=least, again=twice("s", i), model=not second("s", i))
    p.touch(E_, "nose-shade", "house", "shade", [(20.45, 2.78, K), (28.37, 2.78, K), (28.37, 7.75, K), (28.1, 7.2), (28.0, 4.6), (27.4, 3.25), (20.45, 3.02, K)], 7.66)
    p.touch(E_, "tail-shade", "house", "shade", [(0.05, 2.78, K), (4.97, 2.78, K), (4.97, 3.0), (2.4, 3.04), (0.05, 2.98, K)], 7.66)
    if L >= 1: p.touch(E_, "corner-shade", "house", "shade", [(20.05, 0.03, K), (20.37, 0.03, K), (20.37, 2.7, K), (20.14, 2.4), (20.08, 1.2)], 7.66)
    if L >= 2: p.line(E_, "coping", "house", [(0.05, 7.71), (14.0, 7.72), (28.35, 7.71)], 7.67)
    p.cast(E_, "ground-dash", "site", [(20.2, 0.0), (24.0, b), (29.2, 0.0), (28.4, -0.05 - 2 * b), (21.0, -0.05 - 2 * b)])

    # front from the short street
    p.lay(F_, "soil", "site", "soil", -15.6, -2.15, 18.6, 0, 40, sway=((0.02, -0.02, 0.015), (0.03, -0.02), (-0.04, 0.03, -0.03), (0.03, -0.02)), hatch=hatch)
    p.touch(F_, "street", "site", "street", [(-15.6, 0.0, K), (0.0, b), (18.6, 0.0, K), (18.6, -0.3 - b, K), (2.0, -0.28 - 2 * b), (-15.6, -0.32 - b, K)], 40.1)
    if L >= 1: p.touch(F_, "soil-drop", "site", "soil-d", [(6.0, -2.1), (18.5, -2.1, K), (18.5, -1.3), (15.0, -1.7), (10.4, -1.95)], 40.2)
    p.pipe("arch", "house", "pipe", [(ARCHES[0], y, z, r) for z, y in arch], views=(F_,), again=(7, (3.7, 0, 0)))
    if L >= 1: p.form(F_, "net", "house", "net", [(-7.2, 7.85, K)] + [(z * 0.98, 7.85 + (y - 7.85) * 0.97) for z, y in arch[1:-1]] + [(7.2, 7.85, K)], 0.1, role="texture")
    if L >= 1: p.many(F_, "goal", "house", "goal", [[(-1.54, 7.0), (-1.46, 7.0), (-1.46, 8.67), (1.46, 8.67), (1.46, 7.0), (1.54, 7.0), (1.54, 8.75), (-1.54, 8.75)]], 21.3, role="glazing")
    p.lay(F_, "entrance-wall", "house", "skin", -7.6, 0.0, 7.6, 2.8, 20.0)
    if L >= 2: p.many(F_, "entrance-roundels", "house", "mark", dots(-7.5, 7.5, 0.1, 2.7, [(-6.6, -5.1, 0.0, 2.7), (-3.9, -2.4, 0.0, 2.7), (-1.8, -0.6, 0.0, 2.7), (1.9, 5.0, 0.0, 2.7)]), 20.05)
    for name, z0, z1, ink in (("pane-3", -6.48, -5.21, "glass"), ("pane-2", -3.77, -2.5, "glass"), ("entrance-door", -1.7, -0.72, "door"), ("kitchen", 2.02, 4.84, "glass")): p.rect(F_, name, "house", ink, z0, 0.15, z1, 2.55, (0.005, 0.004, 0.005, 0.004), 20.1, "glazing")
    p.touch(F_, "under", "house", "deep", [(-7.55, 2.74, K), (7.55, 2.74, K), (7.55, 1.5), (7.1, 2.15), (2.0, 2.4), (-7.55, 2.45, K)], 20.2)
    if L >= 1:
        p.many(F_, "ropes", "swing-seat", "rope", [[(z - 0.03, 0.48), (z + 0.03, 0.48), (z + 0.03, 2.76), (z - 0.03, 2.76)] for z in (3.98, 4.42)], 23.0)
        p.lay(F_, "seat", "swing-seat", "timber", 3.88, 0.42, 4.52, 0.54, 23.1, role="texture")
    p.lay(F_, "nose", "house", "skin", -7.6, 2.75, 7.6, 6.75, 28.0, cover=True)
    p.lay(F_, "roof-glass", "house", "plate", -7.4, 6.78, 7.4, 7.85, 27.9, role="glazing")
    p.window("play", "house", "e", -7.2, -0.12, 3.4, 6.2, 28.01, model=False, glint=L >= 1)
    p.window("master", "house", "e", 0.12, 7.2, 3.4, 6.2, 28.01, model=False, glint=L >= 1)
    if L >= 1:
        p.touch(F_, "loggia-cool", "house", "glint", [(-7.18, 6.18, K), (7.18, 6.18, K), (7.18, 5.7), (3.0, 5.85), (-3.0, 5.75), (-6.4, 5.55), (-6.9, 4.7), (-7.18, 4.6, K)], 28.1)
        p.lay(F_, "loggia-railing", "house", "plate", -7.2, 3.4, 7.2, 4.5, 28.11, role="body" if L >= 2 else "glazing")
    if L == 3:
        for i, z in enumerate((-4.5, -1.6, 3.6)): p.line(F_, f"mullion-{i + 1}", "house", [(z, 4.52), (z + 0.01, 5.4), (z, 6.18)], 28.12)
    p.touch(F_, "nose-shade", "house", "shade", [(-7.55, 2.78, K), (7.57, 2.78, K), (7.57, 6.65, K), (7.32, 6.3), (7.34, 3.9), (6.9, 3.12), (-7.55, 3.0, K)], 28.13)
    p.cast(F_, "ground-dash", "site", [(-7.9, 0.0), (0.0, b), (8.3, 0.0), (7.4, -0.05 - 2 * b), (-7.0, -0.05 - 2 * b)])

    # plan
    q = lambda pts: [(*c, K) for c in pts]
    p.form(P_, "lawn", "site", "lawn", q([(-6, -12.0), (35.4, -12.0), (27.3, 18.6), (-6, 18.6)]), 0)
    p.form(P_, "street", "site", "street", q([(-6, -15.6), (40.17, -15.6), (31.0, 18.6), (27.38, 18.6), (35.61, -12.1), (-6, -12.1)]), 0.01, role="texture")
    p.touch(P_, "lawn-drop", "site", "lawn-d", [(18.0, -11.9, K), (35.2, -11.9, K), (34.2, -8.2, K), (28.0, -8.6), (22.0, -10.6)], 0.012)
    if L >= 2: p.touch(P_, "lawn-north", "site", "lawn-d", [(-5.0, 12.0), (-3.4, 17.2), (-1.6, 17.6), (-2.0, 13.4), (-3.6, 9.6)], 0.012)
    p.form(P_, "terrace", "site", "paving", q([(0, -7.6), (5, -7.6), (5, 7.6), (16.33, 7.6), (16.33, 13.6), (0, 13.6)]), 0.13)
    if L >= 1: p.form(P_, "forecourt", "site", "paving", q([(20.41, -7.6), (34.24, -7.6), (32.18, 0.1), (18.34, 0.1)]), 0.02)
    p.lay(P_, "pad", "site", "pad", 20.4, 2.4, 25.6, 6.0, 0.03, role="texture")
    p.lay(P_, "water", "pool-water", "water", 8.8, 10.1, 12.8, 12.5, 0.14, role="texture")
    if L >= 1: p.many(P_, "loungers", "site", "timber", [box2(5.8, 10.3, 7.8, 11.0), box2(5.8, 11.5, 7.8, 12.2)], 0.48)
    if L >= 2: p.form(P_, "water-light", "pool-water", "paving", [(9.1, 12.2), (10.4, 12.25), (11.6, 12.0), (10.4, 11.85), (9.2, 11.7)], 0.15, role="glazing")
    p.cast(P_, "ground-pool", "site", [(28.4, -7.6, K), (30.0, -8.6), (29.2, -9.4), (1.4, -9.3), (0.0, -7.6, K)])
    p.form(P_, "roof", "house", "rim", q([(0, -7.6), (28.4, -7.6), (24.33, 7.6), (0, 7.6)]), 7.85)
    p.form(P_, "turf", "house", "turf", q([(0.4, -7.2), (27.9, -7.2), (24.05, 7.2), (0.4, 7.2)]), 7.86, role="texture")
    if L >= 1: p.lay(P_, "roof-stair", "house", "stone", 22.83, -7.2, 26.61, -6.2, 7.87, role="glazing")
    if L >= 1:
        w = 0.07 if L == 3 else 0.1 if L == 2 else 0.18
        frame = lambda x0, z0, x1, z1: [box2(x0, z0, x1, z0 + w), box2(x0, z1 - w, x1, z1), box2(x0, z0 + w, x0 + w, z1 - w), box2(x1 - w, z0 + w, x1, z1 - w)]
        p.many(P_, "pitch-lines", "house", "chalk", frame(1.38, -5.92, 21.22, 5.92) + [box2(11.3 - w / 2, -5.85, 11.3 + w / 2, 5.85), box2(1.45, -3.0, 4.3, -3.0 + w), box2(1.45, 3.0 - w, 4.3, 3.0), box2(4.3 - w, -2.9, 4.3, 2.9), box2(18.3, -3.0, 21.15, -3.0 + w), box2(18.3, 3.0 - w, 21.15, 3.0), box2(18.3, -2.9, 18.3 + w, 2.9)], 7.88, role="glazing")
        p.touch(P_, "turf-shade", "house", "deep", [(6.0, -7.17, K), (22.7, -7.17, K), (22.0, -6.4), (15.0, -6.5), (10.0, -6.8)], 7.875)
    p.many(P_, "arches", "house", "pipe", [[(x - r, -7.45), (x + r, -7.45), (x + r, 7.45), (x - r, 7.45)] for x in ARCHES], 10.69)
    p.many(P_, "purlins", "house", "pipe", [[(0.2, z - 0.6 * r), (22.4, z - 0.6 * r), (22.4, z + 0.6 * r), (0.2, z + 0.6 * r)] for z in (-4.18, 0.0, 4.18)], 10.7)

    # model
    site = [(-6, -15.6), (40.17, -15.6), (31.0, 18.6), (-6, 18.6)]
    p.push("soil", "site", "soil", "plan", site, -2.15, -0.28, role="ground")
    p.push("street", "site", "street", "plan", site, -0.3, -0.05, role="ground")
    p.push("lawn", "site", "lawn", "plan", [(-6, -12.0), (35.4, -12.0), (27.3, 18.6), (-6, 18.6)], -0.2, 0.0, role="ground")
    p.push("terrace", "site", "paving", "plan", [(0, -7.55), (5, -7.55), (5, 7.55), (16.33, 7.55), (16.33, 13.6), (0, 13.6)], -0.2, 0.13, role="ground")
    p.push("forecourt", "site", "paving", "plan", [(20.38, -7.6), (34.24, -7.6), (32.18, 0.1), (18.34, 0.1)], -0.2, 0.02, role="ground")
    p.cube("pad", "site", "pad", (20.4, 25.6), (-0.2, 0.03), (2.4, 6.0), role="ground", r=0.0)
    p.cube("pool", "site", "stone", (8.6, 13.0), (-1.65, 0.17), (9.9, 12.7), r=0.02)
    p.cube("water", "pool-water", "water", (8.8, 12.8), (0.05, 0.19), (10.1, 12.5), role="ground", r=0.0)
    t = 0.05 if L >= 2 else 0.0
    core = "mark" if L >= 2 else "skin"
    s15 = t / math.cos(math.radians(15))
    ground = [(5 + t, -7.6 + t), (20.4 - s15 - 0.013, -7.6 + t), (16.33 - s15 + 0.013, 7.6 - t), (5 + t, 7.6 - t)]
    p.shell("ground", "house", core, ground, (-0.95, 2.78), room=(0.05, 2.78), deep=[0.75, 1.15, 1.15, 1.15], floor=0.15 if L else None)
    tube = lambda d, x0=0.0, back=0.0: [(x0, -7.6 + d), (edge_x(-7.6 + d, 28.4) - back, -7.6 + d), (edge_x(7.6 - d, 28.4) - back, 7.6 - d), (x0, 7.6 - d)]
    if L == 3:
        p.push("floor", "house", "skin", "plan", tube(t), 2.75, 3.4)
        p.push("ceiling", "house", "skin", "plan", tube(t), 6.2, 6.72, holes=(box2(22.83, -7.15, 26.61, -6.2),))
    else: p.push("floor-and-ceiling", "house", "skin", "plan", tube(t), 2.75, 3.35, again=(2, (0, 3.37, 0)))
    for name, face, at, x1 in (("street", "s", -7.6 + t, 28.4), ("garden", "n", 7.6 - t, 24.33)): p.facade("wall-" + name, "house", core, face, at, box2(0.0, 2.75, x1 - 0.02, 7.45 if L >= 2 else 7.85), thick=0.4 - t, draw=False, role="body")
    p.facade("wall-tail", "house", core, "w", 2.1, box2(-7.3, 3.3, 7.3, 6.3), thick=0.35, draw=False, role="body")
    p.facade("wall-play", "house", core, "e", 19.55, box2(-7.3, 3.3, 0.1, 6.3), thick=0.35, draw=False, role="body")
    p.push("tube-room", "house", "room", "plan", [(3.0, -6.8), (18.7, -6.8), (18.7, 0.2), (edge_x(0.2, 28.4) - 4.0, 0.2), (edge_x(6.8, 28.4) - 4.0, 6.8), (3.0, 6.8)], 3.38, 6.22, role="detail")
    if L == 3: p.push("tube-floor", "house", "floor", "plan", [(2.4, -7.18), (19.25, -7.18), (19.25, 0.0), (edge_x(0.0, 28.4) - 3.4, 0.0), (edge_x(7.18, 28.4) - 3.4, 7.18), (2.4, 7.18)], 3.34, 3.42, role="texture")
    if L >= 2:
        for name, x1, z0, z1 in (("street", 28.4, -7.6 + t, -7.2), ("garden", 24.33, 7.2, 7.6 - t)): p.cube("parapet-" + name, "house", "rim" if t else "skin", (0.0, x1 - 0.02), (7.42, 7.85), (z0, z1), r=0.0)
    p.cube("parapet-tail", "house", "mark" if L == 3 else "skin", (0.03 if L == 3 else 0.0, 0.4), (6.2, 7.85 if L < 3 else 7.42), (-7.6 + t, 7.6 - t), r=0.0 if t else 0.02)
    if L == 3: p.cube("parapet-tail-rim", "house", "rim", (0.03, 0.4), (7.4, 7.85), (-7.6 + t, 7.6 - t), r=0.0)
    if L: p.push("spine", "house", "skin", "plan", [(19.5, -0.13), (26.2, -0.13), (26.2, 0.13), (19.5, 0.13)], 3.38, 6.22)
    p.push("turf", "house", "turf", "plan", [(0.38, -7.22), (27.85, -7.22), (24.0, 7.22), (0.38, 7.22)], 6.68, 6.78, holes=(box2(22.83, -7.15, 26.61, -6.2),) if L == 3 else (), role="texture")
    if L >= 1:
        w = 0.09 if L >= 2 else 0.18
        half_ = lambda s_: [(11.3 + s_ * (9.92 - w), -5.92 + w), (11.3 + s_ * (9.92 - w), -3.0), (11.3 + s_ * (7.0 - w), -3.0), (11.3 + s_ * (7.0 - w), 3.0), (11.3 + s_ * (9.92 - w), 3.0), (11.3 + s_ * (9.92 - w), 5.92 - w), (11.3 + s_ * w / 2, 5.92 - w), (11.3 + s_ * w / 2, -5.92 + w)]
        p.push("pitch-lines", "house", "chalk", "plan", box2(1.38, -5.92, 21.22, 5.92), 6.76, 6.8, holes=(half_(-1), half_(1), box2(1.38 + w, -3.0 + w, 4.3 - w, 3.0 - w), box2(18.3 + w, -3.0 + w, 21.22 - w, 3.0 - w)), role="detail")
        p.push("goals", "house", "goal", "front", [(-1.55, 6.75), (-1.45, 6.75), (-1.45, 8.66), (1.45, 8.66), (1.45, 6.75), (1.55, 6.75), (1.55, 8.76), (-1.55, 8.76)], 1.25, 1.35, role="detail", again=(2, (20.0, 0, 0)))
        m = 14
        if L < 3: p.cube("roof-stair", "house", "stone", (22.83, 26.61), (6.7, 6.8), (-7.15, -6.2), r=0.0)
        else: p.push("roof-stair", "house", "stone", "side", [(21.75, 3.38)] + [c for k in range(m) for c in ((21.75 + 4.86 * k / m, 3.4 + 3.33 * (k + 1) / m), (21.75 + 4.86 * (k + 1) / m, 3.4 + 3.33 * (k + 1) / m))] + [(26.61, 6.3), (22.2, 3.38)], -7.18, -6.2)
        rail = lambda back, z0, z1: band([(edge_x(z0, 28.4) - back, 0, z0), (edge_x(z1, 28.4) - back, 0, z1)], 0.025)
        p.push("nose-railings", "house", "plate", "plan", rail(0.25, -7.15, 7.15), 3.34, 4.48, role="glazing", again=(2, (0, 3.37, 0)))
        p.cube("tail-railing", "house", "plate", (0.06, 0.12), (3.38, 4.5), (-7.2, 7.2), role="glazing", r=0.01)
        p.cube("seat", "swing-seat", "timber", (22.82, 23.18), (0.44, 0.52), (3.88, 4.52), r=0.02)
        p.cube("ropes", "swing-seat", "rope", (22.98, 23.02), (0.5, 2.77), (3.96, 4.0), role="detail", r=0.01, again=(2, (0, 0, 0.44)))
        p.cube("loungers", "site", "timber", (5.8, 7.8), (0.1, 0.48), (10.3, 11.0), r=0.03, again=(2, (0, 0, 1.2)))
    if L == 3:
        p.pipe("stair-guard", "house", "pipe", bent([(22.77, 6.75, -7.1), (22.77, 7.75, -7.1), (22.77, 7.75, -6.14), (26.61, 7.75, -6.14), (26.61, 6.78, -6.14)], 0.25, 0.03, 5), views=())
    if L >= 2:
        p.facade("skin-garden", "house", "skin", "n", 7.6, side(24.33, 16.33), (), dots(0.1, 24.2, 2.85, 7.5, GARDEN) + dots(5.1, 16.2, 0.1, 2.75, GARDEN))
        p.facade("skin-child", "house", "skin", "w", 5.0, box2(-7.5, -0.3, 7.5, 2.75), (), dots(-7.5, 7.5, 0.1, 2.7, CHILD))
        with p.turned(*SLANT): p.facade("skin-entrance", "house", "skin", "e", 20.4, box2(-7.55, -0.3, 8.08, 2.75), (), dots(-7.5, 8.05, 0.1, 2.7, ENTRANCE), draw=False)
        p.facade("skin-tail", "house", "skin", "w", 0.0, box2(-7.55, 6.2, 7.55, 7.85), (), dots(-7.5, 7.5, 6.76, 7.42, ()), thick=0.03) if L == 3 else None
    for i, o in enumerate(GARDEN):
        if L == 0 and tiny(o) and i not in (0, 5): continue
        p.window(f"garden-{i + 1}", "sliding-door" if i == 8 and not L else "house", "n", *(o if i != 8 or not L else (9.0, 10.9, 0.15, 2.55)), 7.6, back=i == 8 and L > 0, ink="glint" if tiny(o) else "glass", glint=L == 3 and i in (3, 8), least=least, again=twice("n", i), model=not second("n", i))
    if L: p.window("garden-9-slide", "sliding-door", "n", 10.9, 12.8, 0.15, 2.55, 7.6, glint=L == 3)
    for i, o in enumerate(CHILD): p.window(f"east-{i + 1}", "house", "w", *o, 5.0)
    with p.turned(*SLANT):
        for name, i, ink in (("pane-3", 0, "glass"), ("pane-2", 1, "glass"), ("entrance-door", 2, "door"), ("kitchen", 3, "glass")): p.window(name, "house", "e", *ENTRANCE[i], 20.4, draw=False, model=L == 3 or i != 1, again=(2, (0, 0, 2.81)) if L < 3 and i == 0 else None, ink=ink, solid="body" if ink == "door" else "glazing")
    for k in range(3 if L == 3 else 1): p.window(f"children-{k + 1}", "house", "w", -7.2 + 4.85 * k, -2.5 + 4.85 * k, 3.4, 6.2, 2.1, again=(3, (0, 0, 4.85)) if L < 3 else None)
    p.window("play", "house", "e", -7.2, -0.12, 3.4, 6.2, 19.55, draw=False, glint=L >= 2)
    p.push("master", "house", "glass", "plan", band([(edge_x(0.12, 28.4) - 3.32, 0, 0.12), (edge_x(7.2, 28.4) - 3.32, 0, 7.2)], 0.05), 3.4, 6.2, role="glazing")
    p.cube("purlins", "house", "pipe", (0.2, 22.4), (10.19 - 0.6 * r, 10.19 + 0.6 * r), (-4.18 - 0.6 * r, -4.18 + 0.6 * r), r=0.02, again=(2, (0, 0, 8.36)))
    p.cube("ridge", "house", "pipe", (0.2, 22.4), (10.69 - 0.6 * r, 10.69 + 0.6 * r), (-0.6 * r, 0.6 * r), r=0.02)

    if L == 2: p.leave({"model": "*-glint tail-railing loungers", E_: "net soil-drop corner-shade coping street-2-glint tail-shade", F_: "soil-drop *-glint nose-paper seat", P_: "lawn-north water-light turf-shade lawn-drop loungers"})
    if L == 1: p.leave({"model": "tail-railing loungers roof-stair nose-railings goals street-7 east-1 east-3 garden-5", E_: "soil-drop corner-shade tail-shade goals wall-paper street-7", F_: "soil-drop *-glint nose-paper seat ropes goal loggia-cool", P_: "lawn-drop loungers turf-shade purlins roof-stair pad"})
    if L == 0: p.leave({"model": "forecourt street-7 street-6 garden-5 garden-6 east-? pane-3 pad", E_: "ground-dash purlins street-7", F_: "ground-dash nose-paper pane-3 pane-2 under", P_: "ground-pool lawn-drop pad purlins"})
    p.tell(
        (("A pale terracotta house in watercolour: a long tube of burnt sienna wash lying on a shorter foot, its walls set with rose roundels in staggered rows, each one round touch of the brush, and here and there a small ultramarine window in the place of one; both ends reach out over a sienna edge of shade, the street end cut slantwise and all blue glass; on top the whole roof is a sap green pitch with paper lines under seven flat ultramarine arches and a breath of blue for the net.", "Ein hell terrakottafarbenes Haus in Aquarell: eine lange Röhre aus einer Lavierung gebrannter Siena auf einem kürzeren Fuss, die Wände mit rosa Rondellen in versetzten Reihen besetzt, jedes ein runder Tupfer des Pinsels, und hier und da ein kleines Fenster in Ultramarin an der Stelle eines solchen; beide Enden ragen über eine Schattenkante in Siena hinaus, das Strassenende schräg geschnitten und ganz aus blauem Glas; obenauf ist das ganze Dach ein saftgrünes Spielfeld mit Papierlinien unter sieben flachen Bögen in Ultramarin und einem Hauch Blau für das Netz."),
         ("The same tube with a wider brush: fewer and larger roundels, the chosen windows, the shade under both ends, the green pitch and the blue arches.", "Dieselbe Röhre mit breiterem Pinsel: weniger und grössere Rondelle, die gewählten Fenster, der Schatten unter beiden Enden, das grüne Spielfeld und die blauen Bögen."),
         ("One terracotta wash for the tube and its foot, the windows as blue touches at their places, a shade under each end, pitch and arches.", "Eine terrakottafarbene Lavierung für die Röhre und ihren Fuss, die Fenster als blaue Tupfer an ihren Orten, ein Schatten unter jedem Ende, Spielfeld und Bögen."),
         ("A terracotta blot lying over its foot, a few blue touches, the green pitch on its back and the row of blue arches.", "Ein terrakottafarbener Fleck, der über seinem Fuss liegt, wenige blaue Tupfer, das grüne Spielfeld auf seinem Rücken und die Reihe blauer Bögen.")),
        (("The foot and the tube are rose cores with a pale terracotta plate of skin on every closed wall, out of which roundels and windows are cut; the tube is open at both ends between floor, ceiling and side walls, its glass set back, the street end slanted by 15 degrees; the arches are one smooth curve set down seven times, joined by three straight purlins.", "Fuss und Röhre sind rosa Kerne mit einer hell terrakottafarbenen Hautplatte an jeder geschlossenen Wand, aus der Rondelle und Fenster geschnitten sind; die Röhre ist an beiden Enden zwischen Boden, Decke und Seitenwänden offen, ihr Glas zurückgesetzt, das Strassenende um 15 Grad schräg; die Bögen sind eine glatte Kurve, siebenmal gesetzt, verbunden durch drei gerade Pfetten."),
         ("The same cores and plates with fewer and larger roundels, the open ends, the pitch with its lines and goals, the seven arches.", "Dieselben Kerne und Platten mit weniger und grösseren Rondellen, die offenen Enden, das Spielfeld mit Linien und Toren, die sieben Bögen."),
         ("The smooth terracotta tube on its foot, open at both ends, the panes at their places, the pitch and the arches.", "Die glatte terrakottafarbene Röhre auf ihrem Fuss, an beiden Enden offen, die Scheiben an ihren Orten, das Spielfeld und die Bögen."),
         ("Tube, foot, the largest panes, pitch and arches.", "Röhre, Fuss, die grössten Scheiben, Spielfeld und Bögen.")),
        (f"Corner plot 46 x 34 m cut at 75 degrees; tube 28.4 m long on the street side and 24.3 m on the garden side, 15.2 m wide, from 2.75 to 7.85 m, cantilever 8 m to the street and 5 m to the east; pitch 20 x 12 m; arches 14.8 m wide and 2.84 m high, painted {2 * r:.2f} m thick; edges sway by 1 to 2 % of the form.", f"Eckgrundstück 46 x 34 m, unter 75 Grad geschnitten; Röhre auf der Strassenseite 28,4 m und auf der Gartenseite 24,3 m lang, 15,2 m breit, von 2,75 bis 7,85 m, Auskragung 8 m zur Strasse und 5 m nach Osten; Spielfeld 20 x 12 m; Bögen 14,8 m breit und 2,84 m hoch, {f'{2 * r:.2f}'.replace('.', ',')} m dick gemalt; Kanten schwanken um 1 bis 2 % der Form."),
        (("Furniture and interior, window frames, the cords of the net in the model, the gate of the cage, kerb and gravel strips.", "Möbel und Innenausbau, Fensterrahmen, die Schnüre des Netzes im Modell, das Tor des Käfigs, Bordstein und Kiesstreifen."),
         ("As 1:50, and the guard of the pitch stair, the mullions of the loggia, the roundels of the east parapet.", "Wie 1:50, dazu das Geländer der Spielfeldtreppe, die Sprossen der Loggia, die Rondelle der östlichen Brüstung."),
         ("As 1:100, and the roundels, all pencil lines, the net over the side elevation, the light of the water.", "Wie 1:100, dazu die Rondelle, alle Bleistiftlinien, das Netz über der Seitenansicht, das Licht des Wassers."),
         ("As 1:200, and the lines and goals of the pitch, the glass plates, the swing, the loungers, most small windows.", "Wie 1:200, dazu Linien und Tore des Spielfelds, die Glasplatten, die Schaukel, die Liegen, die meisten kleinen Fenster.")),
        NOTES, marks=("The roundel ornament is laid as staggered rows of round touches " + ("0.62" if L == 3 else "0.95") + " m across, whole figures only, none on an opening; the slanted front stays smooth.", "Das Rondellornament liegt als versetzte Reihen runder Tupfer von " + ("0,62" if L == 3 else "0,95") + " m Durchmesser, nur ganze Figuren, keine auf einer Öffnung; die schräge Front bleibt glatt."))


if __name__ == "__main__":
    for scale in sys.argv[1:] or ["50", "100", "200", "500"]:
        paint(int(scale))
