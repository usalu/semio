"""🎨 Hillside badminton house in aquarell: three dark basalt boxes stepping out of a steep lawn over the street, painted in lying strokes with the pale first wash left open between them, and on the roof a green court under seven green arches."""
import sys
from h_kit import *

PALETTE = {
    "skin": ("skin", "neutral-tint", 0.6), "mark": ("skin", "neutral-tint-pale", 0.8), "shade": ("skin", "sepia", 0.4), "cool": ("concrete", "shadow-blue", 0.6), "rim": ("coping", "paper", 0.95),
    "stone": ("concrete", "neutral-tint-pale", 0.7), "paving": ("paving", "paper", 0.92), "pavers": ("paving", "neutral-tint-pale", 0.85), "court": ("sports-floor", "sap-green", 0.6), "chalk": ("line-paint", "paper", 0.97),
    "glass": ("glass", "ultramarine-pale", 0.75), "glint": ("glass", "ultramarine", 0.5), "plate": ("safety-glass", "ultramarine-pale", 0.9),
    "larch": ("larch", "burnt-sienna-pale", 0.75), "larch-d": ("larch", "burnt-sienna", 0.5), "pipe": ("emerald-steel", "sap-green", 0.6), "steel": ("steel", "neutral-tint", 0.45), "unit": ("unit", "neutral-tint", 0.45), "net": ("net", "paper", 0.9),
    "lawn": ("lawn", "sap-green-pale", 0.8), "lawn-d": ("lawn", "sap-green", 0.55), "soil": ("soil", "burnt-sienna-pale", 0.7), "soil-d": ("soil", "sepia", 0.3), "street": ("asphalt", "neutral-tint", 0.4),
    "room": ("drywall", "sepia", 0.35), "floor": ("finish", "burnt-sienna-pale", 0.7),
}
NOTES = ("Painted by hand for the aquarell style on the rig of the hillside badminton house; the realistic model was only read for the slope, the levels, the outlines of the stepped boxes, the lying ribs, the chosen windows, veranda, stairs, court and its green arches.",
         "Von Hand für den Aquarell-Stil auf dem Rig des Hanghauses mit Badmintonfeld gemalt; das realistische Modell wurde nur für den Hang, die Höhen, die Umrisse der gestuften Kästen, die liegenden Rippen, die gewählten Fenster, Veranda, Treppen, Spielfeld und seine grünen Bögen gelesen.")
EAST = [(-1.9, -1.3, 3.9, 4.5), (-0.1, 0.7, 6.9, 8.1), (2.61, 3.41, 7.5, 8.1), (4.36, 4.96, 6.9, 8.1), (-10.9, -10.3, 9.9, 10.5), (-7.4, -6.8, 10.2, 10.8), (-0.9, 1.5, 9.8, 11.1), (4.36, 4.96, 9.9, 11.1)]
WEST = [(-4.9, -4.3, 6.9, 7.5), (-1.2, -0.8, 7.3, 7.7), (0.1, 0.9, 6.9, 8.1), (5.9, 6.5, 7.5, 8.1), (7.35, 7.95, 7.5, 8.1), (-10.9, -10.3, 9.9, 10.5), (-7.4, -6.8, 9.9, 10.5), (-2.1, 0.9, 10.15, 11.15)]
HILL = [(-1.3, -0.3, 9.1, 11.2), (-3.12, -2.52, 10.5, 11.1)]
SIDE = [(0.5, -0.35), (9.0, -0.35), (9.0, 12.6), (-11.5, 12.6), (-11.5, 8.58), (-5.5, 8.58), (-5.5, 5.58), (-2.5, 5.58), (-2.5, 2.58), (0.5, 2.58)]
ARCHES = [-11.1 + 2.7 * i for i in range(7)]
hill = lambda z: 0.4 * (z + 8.5)


def lying(front, back, y0, y1, openings, L, beat=0):
    """🪵 The open joints between the lying ribs of one wall: hand-set uneven steps upward, every joint broken into strokes of uneven length and lifted off before a window; `front(y)` is where the wall begins at a height."""
    rise, open_, run = ((0.36, 0.52, 0.3, 0.44, 0.6), (0.09, 0.14, 0.08, 0.11), (3.3, 2.1, 4.4, 2.7, 1.7)) if L == 3 else ((0.78, 1.05, 0.68), (0.17, 0.22, 0.15), (4.2, 2.8, 5.4))
    out, y, i = [], y0, beat
    while y + open_[i % len(open_)] < y1:
        h = open_[i % len(open_)]
        a = max(front(y - 0.09), front(y + h + 0.09)) + 0.18 + 0.12 * (i % 3)
        k = i
        while a < back - 0.5:
            c = min(a + run[k % len(run)], back - 0.16 - 0.1 * (i % 2))
            parts = [(a, c)]
            for o in openings:
                if y + h + 0.07 > o[2] and y - 0.07 < o[3]: parts = [s for p0, p1 in parts for s in ((p0, min(p1, o[0] - 0.09)), (max(p0, o[1] + 0.09), p1)) if s[1] - s[0] > 0.3]
            out += [[(p0, y), (p1, y + 0.012), (p1 - 0.01, y + h), (p0 + 0.01, y + h - 0.01)] for p0, p1 in parts]
            a, k = c + (0.3 if L == 3 else 0.45), k + 1
        y += rise[i % len(rise)]
        i += 1
    return out


def paint(scale):
    """🖌️ One scale of the house."""
    p = House("hillside-badminton-house", scale, PALETTE)
    L = p.level
    p.brush = True
    g = (6, 2.6, 1.6, 1)[L]
    b = 0.012 * g
    hatch = "granulation" if L >= 2 else None
    least = (1.2, 0.8, 0.6, 0.0)[L]
    r = (0.13, 0.1, 0.08, 0.07)[L]
    tiny = lambda o: o[1] - o[0] < 0.7 and o[3] - o[2] < 0.7
    n = (10, 14, 20, 26)[L]
    arch = [(-4.3, 12.6)] + [(-4.3 * math.cos(math.radians(180 * k / n)), 13.2 + 4.3 * math.sin(math.radians(180 * k / n))) for k in range(n + 1)] + [(4.3, 12.6)]

    twin = {("e", 3): (7, (0, 3.0, 0)), ("e", 4): (5, (0, 0.3, 3.5)), ("w", 3): (4, (0, 0, 1.45)), ("w", 5): (6, (0, 0, 3.5))} if L in (1, 2) else {}  # equal openings of one wall share one pane set twice
    twice = lambda side, i: (2, twin[side, i][1]) if (side, i) in twin else None
    second = lambda side, i: any(k[0] == side and v[0] == i for k, v in twin.items())

    # elevation from the street
    p.lay(E_, "hill", "site", "lawn", -11, 0.0, 11, 10.24, -17)
    if L >= 1: p.touch(E_, "hill-shade", "site", "lawn-d", [(8.6, 0.1, K), (10.95, 0.1, K), (10.95, 9.0), (10.2, 7.2), (9.6, 3.4)], -16.9)
    if L >= 1: p.touch(E_, "hill-west", "site", "lawn-d", [(-10.95, 0.1, K), (-9.0, 0.1, K), (-9.8, 1.5), (-10.95, 2.6, K)], -16.9)
    p.lay(E_, "garden-stair", "site", "paving", 7.0, 0.0, 8.2, 8.9, 8.4)
    for i, y in enumerate((0.8, 1.6, 2.4, 3.2, 4.0, 4.8, 5.6, 6.4, 7.2, 8.0) if L == 3 else (1.8, 3.6, 5.4, 7.2) if L == 2 else ()): p.line(E_, f"tread-{i + 1}", "site", [(7.05, y), (7.6, y + 0.008), (8.15, y)], 8.41)
    p.lay(E_, "landing", "site", "paving", 4.5, 8.9, 8.2, 9.1, -12.7)
    if L >= 1: p.form(E_, "court-stair", "house", "steel", [(4.52, 9.04, K), (5.6, 9.04, K), (5.6, 13.2, K), (4.52, 13.2, K)], -9, role="texture")
    p.pipe("arch", "house", "pipe", [(x, y, ARCHES[0], r) for x, y in arch], views=(E_,), again=(7, (0, 0, 2.7)))
    if L >= 1: p.form(E_, "net", "house", "cool", [(-4.2, 12.6, K)] + [(x * 0.98, 12.6 + (y - 12.6) * 0.985) for x, y in arch[1:-1]] + [(4.2, 12.6, K)], 10.0, role="texture")
    if L >= 1: p.many(E_, "badminton-net", "house", "steel", [[(-3.08, 12.6), (-3.0, 12.6), (-3.0, 13.8), (-3.08, 13.8)], [(3.0, 12.6), (3.08, 12.6), (3.08, 13.8), (3.0, 13.8)], [(-3.0, 13.7), (3.0, 13.7), (3.0, 13.8), (-3.0, 13.8)]], 10.5)
    p.lay(E_, "entrance", "house", "skin", -4.1, 0.0, 4.1, 2.7, -0.5)
    p.window("garage", "house", "s", -3.85, -0.25, 0.1, 2.4, 0.5, ink="larch-d", solid="body")
    p.window("entrance-door", "house", "s", 2.15, 3.25, 0.1, 2.4, 0.5, ink="larch-d", solid="body")
    p.window("sidelight", "house", "s", 3.25, 4.0, 0.1, 2.4, 0.5)
    p.touch(E_, "entrance-shade", "house", "shade", [(-4.08, 2.55, K), (4.08, 2.55, K), (4.08, 1.2), (3.8, 1.9), (1.0, 2.15), (-4.08, 2.1, K)], -0.4)
    boxes = (("ground", 2.58, 5.62, -2.5, 3.1, 5.5, -0.42), ("upper", 5.58, 8.62, -5.5, 6.1, 8.5, -3.42), ("top", 8.58, 12.6, -11.5, 9.1, 11.7, -9.42))
    for i, (name, y0, y1, z0, h0, h1, zg) in enumerate(boxes):
        d = -z0
        p.lay(E_, name, "house", "skin", -4.5, y0, 4.5, y1, d, cover=True)
        p.window(name + "-glass", "house", "s", -4.1, 4.1, h0, h1, z0 - 0.01, model=False)
        if name == "top": p.window("top-slide", "slide-top", "s", -2.1, 0.0, h0, h1, z0 - 0.02, model=False, glint=L >= 1)
        if L >= 1:
            p.touch(E_, name + "-cool", "house", "glint", [(-4.08, h1 - 0.02, K), (4.08, h1 - 0.02, K), (4.08, h1 - 0.42), (0.5, h1 - 0.3), (-3.5, h1 - 0.48), (-3.82, h1 - 1.3), (-4.08, h1 - 1.4, K)], d + 0.05)
            p.lay(E_, name + "-railing", "house", "plate", -4.1, h0, 4.1, h0 + 1.1, d + 0.06, role="body" if L >= 2 else "glazing")
        if L >= 2: p.many(E_, name + "-ribs", "house", "mark", [[(a, y), (c, y + 0.01), (c, y + h), (a, y + h)] for a, c, y, h in (((-4.3, -1.6, y0 + 0.2, 0.08), (-1.2, 4.1, y0 + 0.22, 0.08)) if name != "top" else ((-4.3, -1.9, 8.78, 0.08), (-1.5, 4.0, 8.8, 0.08), (-4.2, 0.6, 11.92, 0.09), (1.0, 4.3, 11.94, 0.09), (-3.9, -0.8, 12.28, 0.07), (-0.4, 4.1, 12.27, 0.07)))], d + 0.04, role="glazing")
        p.touch(E_, name + "-shade", "house", "shade", [(-4.45, y0 + 0.03, K), (4.47, y0 + 0.03, K), (4.47, y1 - 0.1, K), (4.25, y1 - 0.5), (4.22, y0 + 0.9), (3.9, y0 + 0.24), (-4.45, y0 + 0.16, K)], d + 0.07)
    p.form(E_, "retaining", "site", "stone", [(-4.5, 0.0, K), (-4.5, 2.58, K), (-4.1, 2.58, K), (-4.1, 0.0, K)], 8.5)
    p.form(E_, "retaining-east", "site", "stone", [(4.1, 0.0, K), (4.1, 2.58, K), (4.5, 2.58, K), (4.5, 0.0, K)], 8.5)
    p.lay(E_, "soil", "site", "soil", -11, -0.85, 11, -0.05, 18, sway=((0.012, -0.012, 0.01), (0.01, -0.01), (-0.02, 0.016, -0.02), (0.01, -0.01)), hatch=hatch)
    p.touch(E_, "street", "site", "street", [(-11, 0.0, K), (0.0, b), (11, 0.0, K), (11, -0.3 - b, K), (2.0, -0.29 - 1.5 * b), (-11, -0.3 - b, K)], 18.1)
    p.cast(E_, "ground-dash", "site", [(-4.6, 0.0), (0.0, b), (4.9, 0.0), (4.4, -0.05 - 1.5 * b), (-4.0, -0.05 - 1.5 * b)])

    # front along the slope
    wall = [(-11.5, 8.58, K), (-11.5, 12.6, K), (-1.0, 12.6 + b), (9.0, 12.6, K), (9.0, 6.6, K), (-2.5, 2.0, K), (-2.5, 5.58, K), (-5.5, 5.58, K), (-5.5, 8.58, K)]
    p.many(F_, "arches", "house", "pipe", [[(z - r, 12.6), (z + r, 12.6), (z + r, 17.55), (z - r, 17.55)] for z in ARCHES], 4.3)
    p.many(F_, "purlins", "house", "pipe", [[(-11.1, y - 0.6 * r), (5.1, y - 0.6 * r), (5.1, y + 0.6 * r), (-11.1, y + 0.6 * r)] for y in (13.2, 16.18, 17.42)], 4.31)
    if L >= 2: p.lay(F_, "net", "house", "cool", -11.1, 12.6, 5.1, 17.4, 4.0, role="texture")
    if L >= 1: p.lay(F_, "roof-guard", "house", "plate", 5.1, 12.6, 8.6, 13.3, 4.0, role="glazing")
    if L >= 1: p.lay(F_, "lift", "house", "skin", 5.26, 12.6, 7.31, 12.9, 1.9, role="texture")
    p.form(F_, "wall", "house", "skin", wall, 4.5, cover=L >= 1)
    front = lambda y: -11.5 if y > 8.58 else -5.5 if y > 5.58 else -2.5
    east_, west_, hill_ = grown(EAST, least), grown(WEST, least), grown(HILL, least)
    if L >= 2: p.facade("skin-east", "house", "skin", "e", 4.5, SIDE, (), lying(front, 9.0, 2.85, 12.15, east_, L), role="glazing")
    for i, o in enumerate(EAST):
        if L or i in (1, 4, 6, 7): p.window(f"east-{i + 1}", "house", "e", *o, 4.5, ink="glint" if tiny(o) else "glass", least=least, glint=i == 6 and L >= 1, again=twice("e", i), model=not second("e", i))
    for i, (z0, z1, y0, y1) in enumerate(((-11.45, -5.5, 8.6, 12.5), (-5.45, -2.5, 5.6, 8.5))): p.touch(F_, f"step-shade-{i + 1}", "house", "shade", [(z0, y0, K), (z1, y0, K), (z1, y0 + 0.5), ((z0 + z1) / 2, y0 + 0.24), (z0, y0 + 0.16, K)], 4.56)
    p.touch(F_, "wall-shade", "house", "shade", [(8.4, 7.0), (8.97, 7.0, K), (8.97, 12.5, K), (8.74, 12.1), (8.62, 9.8)], 4.56)
    p.form(F_, "court-stair", "house", "steel", [(13.1, 9.04, K), (13.1, 9.24, K), (8.24, 12.25, K), (7.14, 12.25, K), (7.14, 12.0, K), (8.2, 12.0, K), (12.75, 9.04, K)], 5.6, role="texture")
    if L >= 2: p.form(F_, "court-stair-guard", "house", "plate", [(13.0, 9.24, K), (13.0, 10.2, K), (8.24, 13.25, K), (7.14, 13.25, K), (7.14, 12.25, K), (8.24, 12.25, K)], 5.5, role="glazing")
    p.lay(F_, "veranda", "house", "larch", 9.0, 8.84, 14.1, 9.06, 4.4)
    if L >= 1: p.lay(F_, "veranda-guard", "house", "plate", 9.0, 9.06, 12.7, 10.04, 4.4, role="glazing")
    if L >= 2: p.lay(F_, "veranda-post", "house", "larch-d", 10.6, 7.4, 10.8, 8.84, 4.35, role="texture")
    land = [(-18.5, 0.0, K), (-8.5, 0.0, K), (17.1, 10.24, K)]
    p.form(F_, "soil", "site", "soil", land + [(17.1, -0.85, K), (0.0, -0.85 - b), (-18.5, -0.85, K)], 11, cover=True, hatch=hatch)
    p.touch(F_, "lawn", "site", "lawn-d", land + [(17.1, 10.0 - b, K), (4.0, 4.78 - 1.6 * b), (-8.4, -0.22 - b, K), (-14.5, -0.22 - b, K), (-14.5, 0.0, K)], 11.1)
    p.touch(F_, "street", "site", "street", [(-18.5, 0.0, K), (-14.5, 0.0, K), (-14.5, -0.3 - b, K), (-18.5, -0.3 - b, K)], 11.1)
    if L >= 1: p.touch(F_, "soil-drop", "site", "soil-d", [(8.0, -0.8, K), (17.0, -0.8, K), (17.0, 1.2, K), (14.2, 0.3), (11.0, -0.4)], 11.2)
    if L >= 2: p.many(F_, "stair-rail", "site", "steel", [[(-8.5, 1.05), (12.7, 9.85), (12.7, 9.92), (-8.5, 1.12)]] + [[(z, hill(z)), (z + 0.06, hill(z)), (z + 0.06, hill(z) + 1.08), (z, hill(z) + 1.08)] for z in (-8.4, -4.2, 0.0, 4.2, 8.4, 12.6)], 11.3)
    p.cast(F_, "ground-dash", "site", [(-13.6, 0.0), (-11.0, b), (-8.6, 0.0), (-9.2, -0.05 - 2 * b), (-12.8, -0.05 - 2 * b)])

    # plan
    p.lay(P_, "lawn", "site", "lawn", -11, -14.5, 11, 17.1, 0, sway=((0.03, -0.03, 0.02), (-0.03, 0.03), (0.03, -0.03, 0.03), (0.03, -0.02)))
    p.lay(P_, "street", "site", "street", -11, -18.5, 11, -14.5, 0.01, role="texture")
    p.touch(P_, "lawn-drop", "site", "lawn-d", [(10.9, -14.3, K), (10.9, -3.0, K), (10.0, -6.4), (9.2, -10.0), (8.6, -14.3, K)], 0.01)
    if L >= 1: p.touch(P_, "lawn-west", "site", "lawn-d", [(-10.6, 4.0), (-9.6, 11.0), (-7.2, 15.4), (-6.0, 14.6), (-7.6, 9.4), (-8.8, 4.6)], 0.01)
    p.form(P_, "forecourt", "site", "paving", [(-3.95, -14.5, K), (-0.15, -14.5, K), (-0.15, -8.5, K), (1.8, -8.5, K), (1.8, -14.5, K), (4.1, -14.5, K), (4.1, -9.8, K), (8.2, -9.8, K), (8.2, -8.5, K), (4.1, -8.5, K), (4.1, 0.0, K), (-4.1, 0.0, K), (-4.1, -8.5, K), (-3.95, -8.5, K)], 0.02)
    p.lay(P_, "garden-stair", "site", "paving", 7.0, -8.5, 8.2, 14.2, 0.03)
    for i, z in enumerate((-6.8, -5.1, -3.4, -1.7, 0.0, 1.7, 3.4, 5.1, 6.8, 8.5, 10.2, 11.9) if L == 3 else (-5.0, -1.5, 2.0, 5.5, 9.0) if L == 2 else ()): p.line(P_, f"tread-{i + 1}", "site", [(7.05, z), (7.6, z + 0.008), (8.15, z)], 0.04)
    p.cast(P_, "ground-pool", "site", [(4.5, 9.0, K), (6.0, 7.6), (6.1, -10.4), (5.0, -12.6), (-3.2, -12.7), (-4.5, -11.5, K), (4.5, -11.5, K)])
    p.lay(P_, "veranda", "house", "larch", -4.5, 9.0, 4.5, 14.1, 9.04)
    p.lay(P_, "landing", "house", "stone", 4.5, 12.7, 8.2, 14.2, 9.04)
    for i, z in enumerate((9.8, 10.6, 11.4, 12.2, 13.0) if L == 3 else (10.6, 12.4) if L == 2 else ()): p.line(P_, f"board-{i + 1}", "house", [(-4.4, z), (0.0, z + 0.008), (4.4, z)], 9.05)
    p.lay(P_, "court-stair", "house", "steel", 4.5, 7.14, 5.6, 13.1, 12.25, role="texture")
    p.lay(P_, "roof", "house", "rim", -4.5, -11.5, 4.5, 9.0, 12.6)
    p.lay(P_, "roof-deck", "house", "pavers", -4.1, 5.1, 4.1, 8.6, 12.61, role="glazing")
    p.lay(P_, "court", "house", "court", -4.1, -11.1, 4.1, 5.1, 12.61, role="texture")
    if L >= 1:
        w = 0.05 if L == 3 else 0.08 if L == 2 else 0.14
        frame = lambda x0, z0, x1, z1: [[(x0, z0), (x1, z0), (x1, z0 + w), (x0, z0 + w)], [(x0, z1 - w), (x1, z1 - w), (x1, z1), (x0, z1)], [(x0, z0 + w), (x0 + w, z0 + w), (x0 + w, z1 - w), (x0, z1 - w)], [(x1 - w, z0 + w), (x1, z0 + w), (x1, z1 - w), (x1 - w, z1 - w)]]
        p.many(P_, "court-lines", "house", "chalk", frame(-3.05, -9.7, 3.05, 3.7) + ([[(-3.0, z), (3.0, z), (3.0, z + w), (-3.0, z + w)] for z in (-5.0, -1.05)] + [[(-w / 2, a), (w / 2, a), (w / 2, c), (-w / 2, c)] for a, c in ((-9.6, -5.0), (-1.0, 3.6))] if L >= 2 else []), 12.62, role="glazing")
        p.touch(P_, "court-shade", "house", "shade", [(-1.0, -11.05, K), (4.07, -11.05, K), (4.07, -2.0), (3.5, -6.0), (2.2, -9.4)], 12.63)
    p.lay(P_, "lift", "house", "skin", -0.08, 5.26, 1.9, 7.31, 12.85, role="texture")
    if L == 3: p.lay(P_, "heat-pump", "house", "unit", -4.0, 8.0, -2.9, 8.45, 13.1, role="texture")
    p.many(P_, "arches", "house", "pipe", [[(-4.37, z - r), (4.37, z - r), (4.37, z + r), (-4.37, z + r)] for z in ARCHES], 17.5)
    p.many(P_, "purlins", "house", "pipe", [[(x - 0.6 * r, -11.1), (x + 0.6 * r, -11.1), (x + 0.6 * r, 5.1), (x - 0.6 * r, 5.1)] for x in (-2.98, 0.0, 2.98)], 17.51)

    # model
    both = (2, (15.5, 0, 0))
    p.push("hill", "site", "soil", "front", [(-18.5, -0.85), (17.1, -0.85), (17.1, 9.94), (-8.5, -0.3), (-18.5, -0.3)], -11, -4.5, role="ground", again=both)
    p.push("hill-lawn", "site", "lawn", "front", [(-8.5, 0.0), (17.1, 10.24), (17.1, 9.94), (-8.5, -0.3)], -11, -4.5, role="ground", again=both)
    p.push("pit", "site", "soil", "front", [(-18.5, -0.85), (17.1, -0.85), (17.1, 9.94), (9.0, 6.7), (9.0, -0.3), (-18.5, -0.3)], -4.52, 4.52, role="ground")
    p.push("back-lawn", "site", "lawn", "front", [(8.98, 7.0), (17.1, 10.24), (17.1, 9.94), (8.98, 6.7)], -4.52, 4.52, role="ground")
    p.cube("front-lawn", "site", "lawn", (-11, 11), (-0.3, 0.0), (-14.55, -8.45), role="ground", r=0.02)
    p.cube("street", "site", "street", (-11, 11), (-0.3, -0.01), (-18.5, -14.5), role="ground", r=0.02)
    p.push("forecourt", "site", "paving", "plan", [(-3.95, -14.5), (-0.15, -14.5), (-0.15, -8.5), (1.8, -8.5), (1.8, -14.5), (4.1, -14.5), (4.1, -9.8), (8.2, -9.8), (8.2, -8.45), (4.1, -8.45), (4.1, 0.55), (-4.1, 0.55), (-4.1, -8.45), (-3.95, -8.45)], -0.3, 0.03, role="ground")
    p.push("retaining", "site", "stone", "front", [(-8.5, -0.3), (0.55, -0.3), (0.55, 2.58), (-2.5, 2.58), (-8.5, 0.2)], -4.5, -4.1, again=(2, (8.6, 0, 0)))
    m = {3: 30, 2: 18, 1: 10, 0: 1}[L]
    rise = [(-8.5 + 21.2 * k / m + d * 21.2 / m, 0.14 + 8.8 * (k + 1) / m) for k in range(m) for d in (0, 1)] if m > 1 else [(-8.5, 0.12), (12.7, 8.6)]
    p.push("garden-stair", "site", "paving", "front", [(-8.5, -0.2)] + rise + [(14.2, 9.02), (14.2, 8.5), (12.7, 7.9)], 7.0, 8.2, role="ground")
    p.cube("landing", "site", "paving", (4.5, 7.05), (8.4, 9.02), (12.7, 14.2), role="ground", r=0.02)
    t = 0.05 if L >= 2 else 0.0
    core, over = ("mark", 0.0) if L >= 2 else ("skin", 0.05)
    head = 12.22 if L else 12.6
    side = [(0.86, -0.35), (9 - t, -0.35), (9 - t, head), (-11.5 + t, head), (-11.5 + t, 8.58), (-5.5 + t, 8.58), (-5.5 + t, 5.58), (-2.5 + t, 5.58), (-2.5 + t, 2.58), (0.86, 2.58)]
    for name, face, at in (("east", "e", 4.5 - t), ("west", "w", -4.5 + t)): p.facade("wall-" + name, "house", core, face, at, side, thick=0.4 - t, draw=False, role="body")
    p.facade("wall-hill", "house", core, "n", 9 - t, box2(-4.1, -0.35, 4.1, head), thick=0.35, draw=False, role="body")
    p.facade("wall-foot", "house", "skin", "s", 0.5, box2(-4.5 + t, -0.35, 4.5 - t, 2.6), thick=0.36, draw=False, role="body")
    p.cube("slabs", "house", core, (-4.12, 4.12), (2.58, 3.1), (-2.5 + t, 8.7), r=0.0, again=(2, (0, 3.0, -3.0)))
    p.cube("slab-top", "house", core, (-4.12, 4.12), (8.58, 9.1), (-11.5 + t, 8.7), r=0.0)
    p.cube("slab-roof", "house", core, (-4.12, 4.12), (11.7, head), (-11.5 + t, -9.0), r=0.0)
    low, middle, high = ((0.35, -2.65, -8.5), (0.3, -2.7, -8.65), (0.2, -2.8, -8.75), (0.2, -2.8, -8.8))[L]
    p.push("rooms", "house", "room", "front", [(1.3, 0.05), (8.1, 0.05), (8.1, 12.2), (high, 12.2), (high, 9.08), (middle, 9.08), (middle, 6.08), (low, 6.08), (low, 3.08), (1.3, 3.08)], *((-3.9, 3.9) if L >= 2 else (-3.7, 3.7)), role="detail")
    if L: p.cube("floor-top", "house", "floor", (-4.12, 4.12), (9.04, 9.13), (-9.4, -8.0), role="texture", r=0.0)
    for name, y0, y1, z0, h0, h1, zg in boxes:
        if L >= 2: p.facade(name + "-frame", "house", "skin", "s", z0, box2(-4.5 + t, y0, 4.5 - t, y1), [(-4.1, 4.1, h0, h1)], [[(a, y), (c, y), (c, y + 0.08), (a, y + 0.08)] for a, c, y in (((-4.3, -1.6, y0 + 0.2), (-1.2, 4.1, y0 + 0.22)) if name != "top" else ((-4.3, -1.9, 8.78), (-1.5, 4.0, 8.8), (-4.2, 0.6, 11.92), (1.0, 4.3, 11.94)))], draw=False)
        if name == "ground" or name == "upper" and L == 3: p.window(name + "-glass", "house", "s", -4.1, 4.1, h0, h1 + 0.08, zg, draw=False, again=(2, (0, 3.0, -3.0)) if L < 3 else None)
        if L >= 1: p.cube(name + "-railing", "house", "plate", (-4.1, 4.1), (h0 - 0.02, h0 + 1.1), (z0 + 0.1, z0 + 0.16), role="glazing", r=0.01)
    for name, x0, x1 in (("a", -4.1, -2.1), ("b", 0.0, 4.1)): p.window("top-glass-" + name, "house", "s", x0, x1, 9.1, 11.7, -9.42, draw=False, back=1)
    p.window("top-slide", "slide-top", "s", -2.1, 0.0, 9.1, 11.7, -9.42, draw=False, glint=L >= 2)
    if L >= 1: p.push("parapet", "house", "rim" if t else "skin", "plan", box2(-4.5 + t, -11.5 + t, 4.5 - t, 9.0 - t), 12.2, 12.6, holes=(box2(-4.1, -11.1, 4.1, 8.6),))
    lift = (12.18, 12.3) if L else (12.56, 12.66)
    p.cube("court", "house", "court", (-4.12, 4.12), lift, (-11.12, 5.1), role="texture", r=0.0)
    p.cube("roof-deck", "house", "pavers", (-4.12, 4.12), lift, (5.1, 8.62), role="texture", r=0.0)
    p.cube("lift", "house", "skin", (-0.08, 1.9), (12.1, 12.9), (5.26, 7.31))
    if L >= 1:
        w = 0.07 if L >= 2 else 0.14
        p.push("court-line", "house", "chalk", "plan", box2(-3.05, -9.7, 3.05, 3.7), 12.28, 12.315, holes=[box2(-3.05 + w, -5.0 + w, 3.05 - w, -1.05 - w), box2(-3.05 + w, -9.7 + w, -w / 2, -5.0), box2(w / 2, -9.7 + w, 3.05 - w, -5.0), box2(-3.05 + w, -1.05, -w / 2, 3.7 - w), box2(w / 2, -1.05, 3.05 - w, 3.7 - w)] if L >= 2 else (box2(-3.05 + w, -9.7 + w, 3.05 - w, 3.7 - w),), role="detail")
        p.push("badminton-net", "house", "net", "side", [(-3.08, 12.25), (-3.02, 12.25), (-3.02, 13.0), (3.02, 13.0), (3.02, 12.25), (3.08, 12.25), (3.08, 13.8), (-3.08, 13.8)], -3.03, -2.97, role="detail")
        p.push("roof-guard", "house", "plate", "plan", band([(4.15, 0, 7.14), (4.15, 0, -11.15), (-4.15, 0, -11.15), (-4.15, 0, 8.65), (4.15, 0, 8.65)], 0.02), 12.55, 13.3, role="glazing")
    s_ = {3: 12, 2: 8, 1: 5, 0: 1}[L]
    flight = [q for k in range(s_) for q in ((13.1 - 4.86 * k / s_, 9.04 + 3.21 * (k + 1) / s_), (13.1 - 4.86 * (k + 1) / s_, 9.04 + 3.21 * (k + 1) / s_))] if s_ > 1 else [(13.1, 9.2), (8.24, 12.25)]
    p.push("court-stair", "house", "steel", "front", [(13.1, 9.02)] + flight + [(7.14, 12.25), (7.14, 12.05), (8.2, 12.0), (12.7, 9.02)], 4.5, 5.6)
    if L >= 1: p.push("court-stair-guard", "house", "plate", "front", [(13.0, 9.22), (8.24, 12.25), (7.14, 12.25), (7.14, 13.25), (8.24, 13.25), (13.0, 10.22)], 5.54, 5.6, role="glazing")
    p.cube("veranda", "house", "larch", (-4.5, 4.5), (8.84, 9.04), (8.98, 14.1), r=0.02)
    if L >= 1: p.push("veranda-guard", "house", "plate", "front", box2(9.0, 9.0, 12.7, 10.04), -4.46, -4.4, role="glazing", again=(2, (8.86, 0, 0)))
    if L >= 2:
        p.cube("veranda-posts", "house", "larch-d", (-4.4, -4.2), (7.3, 8.86), (10.6, 10.8), r=0.02, again=(3, (4.3, 0, 0)))
        p.push("retaining-guard", "site", "plate", "front", [(-8.5, 0.18), (-2.5, 2.56), (-2.5, 3.6), (-8.5, 1.2)], -4.17, -4.12, role="glazing", again=(2, (8.29, 0, 0)))
        p.cube("heat-pump", "house", "unit", (-4.0, -2.9), (12.25, 13.15), (8.0, 8.45))
        p.push("stair-rail", "site", "steel", "front", [(-8.5, 1.1), (12.7, 9.9), (12.7, 9.98), (-8.5, 1.18)], 7.02, 7.08, role="detail", again=(2, (1.08, 0, 0)))
        for side, x in (("west", 7.02), ("east", 8.1)): p.cube("stair-posts-" + side, "site", "steel", (x, x + 0.06), (0.05, 1.12), (-8.4, -8.34), role="detail", r=0.01, again=(6, (0, 1.68, 4.2)))
        p.facade("skin-west", "house", "skin", "w", -4.5, SIDE, (), lying(front, 9.0, 2.85, 12.15, west_, L, 2))
        p.facade("skin-north", "house", "skin", "n", 9.0, box2(-4.45, 6.0, 4.45, 12.6), (), lying(lambda y: -4.45, 4.45, 6.9, 12.15, hill_, L, 3))
    for i, o in enumerate(WEST):
        if L or i in (2, 5, 7): p.window(f"west-{i + 1}", "house", "w", *o, -4.5, ink="glint" if tiny(o) else "glass", least=least, again=twice("w", i), model=not second("w", i))
    p.window("garden-door", "house", "n", *HILL[0], 9.0)
    p.window("garden-window", "house", "n", *HILL[1], 9.0, ink="glint", least=least)
    if L >= 1:
        for name, x, y, k in (("low", 4.21, 13.2, 1), ("mid", 2.98, 16.18, 1)): p.cube("purlins-" + name, "house", "pipe", (-x - 0.6 * r, -x + 0.6 * r), (y - 0.6 * r, y + 0.6 * r), (-11.1, 5.1), r=0.02, again=(2, (2 * x, 0, 0)))
    p.cube("ridge", "house", "pipe", (-0.6 * r, 0.6 * r), (17.42 - 0.6 * r, 17.42 + 0.6 * r), (-11.1, 5.1), r=0.02)

    if L == 2: p.leave({"model": "*-glint heat-pump stair-posts-* retaining-guard veranda-guard veranda-posts purlins-low garden-window ground-railing upper-railing court-stair-guard landing sidelight", E_: "hill-west landing top-slide-glint tread-[24] ground-cool upper-cool", F_: "soil-drop net veranda-post lift court-stair-guard east-7-glint roof-guard wall-shade"})
    if L == 1: p.leave({"model": "*-glint landing sidelight garden-window court-stair-guard roof-guard *-railing purlins-low veranda-guard west-1 west-2", E_: "hill-west hill-shade landing top-slide-glint *-cool badminton-net", F_: "soil-drop lift roof-guard east-7-glint wall-shade veranda-guard wall-paper step-shade-2"})
    if L == 0: p.leave({"model": "landing sidelight garden-window garden-door west-3 west-6 lift entrance-door east-2 west-8 ridge", E_: "retaining retaining-east ground-dash landing sidelight entrance-shade top-slide", F_: "ground-dash purlins wall-shade step-shade-2 soil-paper", P_: "lawn-drop"})
    p.tell(
        (("A dark basalt house in watercolour: the pale first wash is left open in uneven lying lines, and between them each rib is one long stroke of neutral tint round the whole house; three boxes step out of the steep lawn, each further over the street than the one below, with a sepia edge under every step and a broad blue loggia in front; the few windows of the long walls are small and stand where a room looks out; on top the green court with its paper lines lies under seven sap green arches.", "Ein dunkles Basalthaus in Aquarell: Die helle erste Lavierung bleibt in ungleichen liegenden Linien offen, und dazwischen ist jede Rippe ein langer Strich Neutraltinte um das ganze Haus; drei Kästen treten aus dem steilen Rasen, jeder weiter über die Strasse als der untere, mit einer Kante Sepia unter jeder Stufe und einer breiten blauen Loggia davor; die wenigen Fenster der langen Wände sind klein und stehen, wo ein Raum hinausschaut; obenauf liegt das grüne Feld mit seinen Papierlinien unter sieben saftgrünen Bögen."),
         ("The same three steps with a wider brush: fewer and broader lying lines, the windows at their places, the blue loggias, the shade under each step, court and arches.", "Dieselben drei Stufen mit breiterem Pinsel: weniger und breitere liegende Linien, die Fenster an ihren Orten, die blauen Loggien, der Schatten unter jeder Stufe, Feld und Bögen."),
         ("One dark wash for the stepped wall on the green slope, the windows as blue touches, three blue loggias one above the other, the court and the green arches.", "Eine dunkle Lavierung für die gestufte Wand am grünen Hang, die Fenster als blaue Tupfer, drei blaue Loggien übereinander, das Feld und die grünen Bögen."),
         ("A dark stepped blot leaning out of a green slope, three blue bands on its front and a row of green arches on its back.", "Ein dunkler gestufter Fleck, der sich aus einem grünen Hang lehnt, drei blaue Bänder an seiner Stirn und eine Reihe grüner Bögen auf seinem Rücken.")),
        (("Three pale cores stepping out of the hill, each with dark plates of skin on its walls in which the joints between the lying ribs and the windows are cut open; every box ends in an open loggia behind its frame; the slope is a wedge on both sides of the forecourt; the arches are one smooth curve set down seven times, joined by five straight purlins.", "Drei helle Kerne treten aus dem Hang, jeder mit dunklen Hautplatten an den Wänden, in die die Fugen zwischen den liegenden Rippen und die Fenster geschnitten sind; jeder Kasten endet in einer offenen Loggia hinter ihrem Rahmen; der Hang ist ein Keil zu beiden Seiten des Vorplatzes; die Bögen sind eine glatte Kurve, siebenmal gesetzt, verbunden durch fünf gerade Pfetten."),
         ("The same cores and plates with fewer and wider joints, the open loggias, court, stairs and arches.", "Dieselben Kerne und Platten mit weniger und breiteren Fugen, die offenen Loggien, Feld, Treppen und Bögen."),
         ("Three smooth dark blocks with their open loggias on the slope, the panes at their places, court and arches.", "Drei glatte dunkle Blöcke mit offenen Loggien am Hang, die Scheiben an ihren Orten, Feld und Bögen."),
         ("The three stepped blocks, their loggias, the court and its arches on the slope.", "Die drei gestuften Blöcke, ihre Loggien, das Feld und seine Bögen am Hang.")),
        (f"Site block 22 x 35.6 m rising 40 %; boxes 9 m wide, 11.5, 14.5 and 20.5 m long, roof edge at 12.6 m, top cantilever 6 m; court 16.2 x 8.2 m; arches 8.6 m wide and 4.9 m high, painted {2 * r:.2f} m thick; edges sway by 1 to 2 % of the form.", f"Geländeblock 22 x 35,6 m mit 40 % Steigung; Kästen 9 m breit, 11,5, 14,5 und 20,5 m lang, Dachrand auf 12,6 m, oberste Auskragung 6 m; Feld 16,2 x 8,2 m; Bögen 8,6 m breit und 4,9 m hoch, {f'{2 * r:.2f}'.replace('.', ',')} m dick gemalt; Kanten schwanken um 1 bis 2 % der Form."),
        (("Furniture and interior, window frames, the cords of the ball net in the model, gravel strips, coping sheets.", "Möbel und Innenausbau, Fensterrahmen, die Schnüre des Ballnetzes im Modell, Kiesstreifen, Abdeckbleche."),
         ("As 1:50, and the handrails and the heat pump, most treads and boards.", "Wie 1:50, dazu Handläufe und Wärmepumpe, die meisten Stufen und Dielen."),
         ("As 1:100, and the lying joints, all pencil lines, the posts of the veranda, the glass on the retaining walls.", "Wie 1:100, dazu die liegenden Fugen, alle Bleistiftlinien, die Pfosten der Veranda, das Glas auf den Stützmauern."),
         ("As 1:200, and the lines and the net of the court, the glass plates, the purlins, half of the small windows.", "Wie 1:200, dazu Linien und Netz des Felds, die Glasplatten, die Pfetten, die Hälfte der kleinen Fenster.")),
        NOTES, marks=("The lying ribs are read by the open joints between them: strokes " + ("0.08 to 0.14" if L == 3 else "0.15 to 0.22") + " m high at uneven steps, broken before every window.", "Die liegenden Rippen liest man an den offenen Fugen dazwischen: Striche von " + ("0,08 bis 0,14" if L == 3 else "0,15 bis 0,22") + " m Höhe in ungleichen Schritten, vor jedem Fenster unterbrochen."))


if __name__ == "__main__":
    for scale in sys.argv[1:] or ["50", "100", "200", "500"]:
        paint(int(scale))
