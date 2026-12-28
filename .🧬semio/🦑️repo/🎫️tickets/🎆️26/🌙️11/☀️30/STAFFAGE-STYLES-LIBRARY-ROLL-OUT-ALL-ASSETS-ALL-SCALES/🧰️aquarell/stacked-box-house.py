"""🎨 Stacked box house in aquarell: three smooth boxes in one full yellow ochre laid over each other on a green slope, each turned fifteen degrees against the one below, a few chosen windows in blue, a larch veranda and a pool at their foot, and one dark violet stroke that runs round the lower roof and bends up under the top box."""
import sys
from h_kit import *

PALETTE = {
    "skin": ("skin", "yellow-ochre", 0.7), "shade": ("skin", "burnt-sienna", 0.45), "deep": ("skin", "sepia", 0.35), "rim": ("aluminium", "yellow-ochre-pale", 0.95), "cool": ("concrete", "shadow-blue", 0.6),
    "stone": ("concrete", "neutral-tint-pale", 0.7), "pavers": ("pavers", "paper", 0.9), "roof": ("roof-gravel", "neutral-tint-pale", 0.8), "paving": ("paving", "paper", 0.92),
    "glass": ("triple-glazing", "ultramarine-pale", 0.75), "glint": ("triple-glazing", "ultramarine", 0.5), "plate": ("glass", "ultramarine-pale", 0.9), "door": ("frame", "neutral-tint", 0.4),
    "larch": ("larch", "burnt-sienna-pale", 0.75), "larch-d": ("larch", "burnt-sienna", 0.5), "pipe": ("violet-steel", "ultramarine", 0.5), "steel": ("steel", "neutral-tint", 0.45), "unit": ("steel-grey", "neutral-tint", 0.45),
    "lawn": ("lawn", "sap-green-pale", 0.8), "lawn-d": ("lawn", "sap-green", 0.55), "soil": ("soil", "burnt-sienna-pale", 0.7), "soil-d": ("soil", "sepia", 0.3), "water": ("water", "ultramarine", 0.6),
    "room": ("partition", "sepia", 0.35), "floor": ("screed", "burnt-sienna-pale", 0.7),
}
NOTES = ("Painted by hand for the aquarell style on the rig of the stacked box house; the realistic model was only read for the slope, the levels, the outlines and turns of the three boxes, the chosen windows, veranda, pool, garden stair and the course of the violet pipe.",
         "Von Hand für den Aquarell-Stil auf dem Rig des Hauses aus gestapelten Kästen gemalt; das realistische Modell wurde nur für den Hang, die Höhen, die Umrisse und Drehungen der drei Kästen, die gewählten Fenster, Veranda, Pool, Gartentreppe und den Verlauf des violetten Rohrs gelesen.")
MIDDLE, TOP = (-4.09, -2.8, 15), (-5.75, -5.27, 30)
M_X, M_Z, T_X, T_Z = (-4.09, 13.01), (-2.8, 3.25), (-5.75, 10.85), (-5.27, 0.75)
LAND = [(-21, -3.9), (-16.33, -3.05), (-2.0, -3.05), (4.0, 0.0), (6.5, 0.0), (6.5, 0.39), (14, 1.5)]


def along(turn, point, axis=0):
    """📐 Where a world plan point lies along (0) or across (1) a turned box."""
    cx, cz, deg = turn
    a = math.radians(deg)
    dx, dz = point[0] - cx, point[1] - cz
    return cx + dx * math.cos(a) + dz * math.sin(a) if axis == 0 else cz - dx * math.sin(a) + dz * math.cos(a)


def paint(scale):
    """🖌️ One scale of the house."""
    p = House("stacked-box-house", scale, PALETTE)
    L = p.level
    p.brush = True
    g = (6, 2.6, 1.6, 1)[L]
    b = 0.012 * g
    hatch = "granulation" if L >= 2 else None
    least = (1.2, 0.8, 0.6, 0.0)[L]

    def seen(id, turn, face, a0, a1, y0, y1, at, ranks, bone="house", ink="glass", glint=False, small=False, solid="glazing"):
        """🪟 A window on a wall of a turned box: a pane in the model and a foreshortened touch in every view that sees the wall (`ranks`: view to depth)."""
        if small: ca, cy, h = (a0 + a1) / 2, (y0 + y1) / 2, least / 2; a0, a1, y0, y1 = min(a0, ca - h), max(a1, ca + h), min(y0, cy - h), max(y1, cy + h)
        with p.turned(*turn):
            p.window(id, bone, face, a0, a1, y0, y1, at, ink=ink, glint=glint, draw=False, solid=solid)
            ends = [p.spot(a, at) if face in "sn" else p.spot(at, a) for a in (a0, a1)]
        for view, depth in ranks.items():
            u0, u1 = sorted(q[0 if view == E_ else 1] for q in ends)
            p.rect(view, id, bone, ink, u0, y0, u1, y1, (0.006, 0.005, 0.006, 0.005), depth, "glazing")
            if glint and u1 - u0 > 0.9: p.touch(view, id + "-glint", bone, "glint", [(u0 + 0.56 * (u1 - u0), y0 + 0.05, K), (u1 - 0.04, y0 + 0.05, K), (u1 - 0.04, y1 - 0.15, K), (u0 + 0.84 * (u1 - u0), y0 + 0.6 * (y1 - y0)), (u0 + 0.7 * (u1 - u0), y0 + 0.28 * (y1 - y0))], depth + 1e-4)

    # elevation from the valley
    p.lay(E_, "hill", "site", "lawn", -15, 0.0, 17, 1.5, -14)
    p.lay(E_, "path", "site", "paving", -15, -0.12, 17, 0.1, -6.4)
    p.lay(E_, "bank", "site", "lawn", -15, -3.05 if L else -3.95, 17, 0.0, -4, cover=True)
    if L >= 1: p.touch(E_, "bank-shade", "site", "lawn-d", [(10.8, -3.0, K), (16.95, -3.0, K), (16.95, -0.5), (15.4, -1.2), (13.2, -2.3)], -3.9)
    if L >= 1: p.lay(E_, "heat-pump", "site", "unit", 11.0, 0.0, 12.2, 1.1, -5.9, role="texture")
    if L >= 1:
        p.lay(E_, "garden-stair", "site", "stone", 8.65, -3.05, 10.15, 0.0, 1.9)
        for i, y in enumerate((-2.6, -2.15, -1.7, -1.25, -0.8, -0.35) if L == 3 else (-2.2, -1.1) if L == 2 else ()): p.line(E_, f"tread-{i + 1}", "site", [(8.8, y), (9.4, y + 0.008), (10.0, y)], 1.95)
    p.lay(E_, "kitchen-terrace", "site", "stone", -10.2, -3.05, -7.0, 0.0, 2.0)
    if L >= 1: p.lay(E_, "kitchen-guard", "site", "plate", -10.1, 0.0, -7.0, 1.05, 1.9, role="glazing")
    with p.turned(*TOP): (x0, _), (x1, _), (x2, _) = p.spot(T_X[0], T_Z[1]), p.spot(T_X[0], T_Z[0]), p.spot(T_X[1], T_Z[0])
    p.lay(E_, "top-end", "house", "skin", x0, 5.95, x1, 9.72, 2.0)
    p.touch(E_, "top-end-tone", "house", "shade", [(x0 + 0.05, 5.98, K), (x1, 5.98, K), (x1, 9.6, K), (x0 + 0.05, 9.6, K)], 2.001)
    p.lay(E_, "top", "house", "skin", x1, 5.95, x2, 9.72, 2.01)
    top_s = [("top-w1", (-4.43, -4.27), (-3.91, -3.97), 7.15, 7.75), ("top-w2", (-1.44, -2.54), (-0.92, -2.24), 7.55, 8.15), ("top-w3", (3.33, 0.21), (4.54, 0.91), 7.25, 8.65)]
    for id, a, c, y0, y1 in top_s: seen(id, TOP, "s", along(TOP, a), along(TOP, c), y0, y1, T_Z[0], {E_: 2.02, **({F_: 5.02} if L >= 2 else {})}, ink="glint" if y1 - y0 < 1 else "glass", small=y1 - y0 < 1, glint=L >= 2)
    seen("master", TOP, "w", -4.85 + 0.03, -0.45 + 0.8, 6.35, 8.85, T_X[0], {E_: 2.03}, glint=L >= 1)
    p.touch(E_, "top-shade", "house", "shade", [(x1 + 0.1, 5.98, K), (x2 - 0.03, 5.98, K), (x2 - 0.03, 9.6, K), (x2 - 0.5, 9.2), (x2 - 0.65, 7.4), (3.0, 6.75), (x1 + 0.1, 6.35, K)], 2.04)
    with p.turned(*MIDDLE): (m0, _), (m1, _), (m2, _) = p.spot(M_X[0], M_Z[1]), p.spot(M_X[0], M_Z[0]), p.spot(M_X[1], M_Z[0])
    if L >= 1: p.lay(E_, "middle-guard", "house", "plate", 1.4, 6.45, 12.2, 7.5, 2.3, role="glazing")
    p.lay(E_, "middle-end", "house", "skin", m0, 2.85, m1, 5.95, 2.5, cover=True)
    p.form(E_, "middle", "house", "skin", [(m1, 2.85, K), (m1, 5.95, K), (0.8, 5.95, K), (0.8, 6.45, K), (6.0, 6.45 + b), (m2, 6.45, K), (m2, 2.85, K), (6.0, 2.85 - b)], 2.51, cover=True)
    mid_s = [("mid-w1", (-3.12, -2.33), (-2.54, -2.18), 4.15, 4.75), ("mid-door", (2.72, -0.77), (3.69, -0.51), 3.25, 5.55), ("mid-w2", (4.8, -0.21), (5.38, -0.05), 4.45, 5.35), ("mid-w3", (9.19, 0.97), (9.77, 1.12), 4.35, 4.75), ("mid-w4", (11.17, 1.5), (11.75, 1.65), 4.05, 4.65)]
    for id, a, c, y0, y1 in mid_s: seen(id, MIDDLE, "s", along(MIDDLE, a), along(MIDDLE, c), y0, y1, M_Z[0], {E_: 2.52}, ink="glass" if id == "mid-door" else "glint", small=id != "mid-door")
    p.touch(E_, "middle-shade", "house", "shade", [(7.1, 2.88, K), (m2 - 0.03, 2.88, K), (m2 - 0.03, 6.35, K), (m2 - 0.4, 6.0), (m2 - 0.5, 4.2), (10.2, 3.35), (7.1, 3.2, K)], 2.53)
    p.touch(E_, "middle-cast", "house", "deep", [(-4.05, 5.92, K), (0.75, 5.92, K), (0.75, 5.72), (-1.6, 5.6), (-4.05, 5.5, K)], 2.53)
    p.lay(E_, "cellar", "house", "skin", -7, -3.05, 7, -0.2, 2.6)
    p.touch(E_, "cellar-tone", "house", "shade", [(-6.97, -0.22, K), (6.97, -0.22, K), (6.97, -3.0, K), (6.5, -2.4), (5.6, -1.2), (0.0, -0.95), (-6.97, -0.8, K)], 2.62)
    for id, bone, x0_, x1_, y0, ink in (("hobby", "house", -6.1, -1.9, -2.75, "glass"), ("hobby-slide", "slider", -4.7, -3.3, -2.75, "glass"), ("cellar-door", "house", 1.65, 2.65, -2.75, "door"), ("laundry", "house", 4.5, 6.1, -1.85, "glass")): p.rect(E_, id, bone, ink, x0_, y0, x1_, -0.45, (0.005, 0.004, 0.005, 0.004), 2.65 if id != "hobby-slide" else 2.66, "glazing" if id != "hobby-slide" else "body")
    if L >= 1: p.lay(E_, "ground-guard", "house", "plate", -6.8, 3.36, 6.8, 4.32, 4.7, role="glazing")
    r = (0.12, 0.1, 0.09, 0.085)[L]
    p.pipe("pipe", "house", "pipe", bent([(-5.34, 5.95, -4.8), (-5.34, 4.4, -4.8, 1.2), (6.8, 4.4, -4.8, 1.2), (6.8, 4.4, 0.35)], 1.2, r, (4, 6, 8, 10)[L]))
    p.lay(E_, "ground", "house", "skin", -7, -0.25, 7, 3.4, 5.0, cover=True)
    p.window("dining", "house", "s", -6.5, -1.35, 0.15, 2.65, -5.0, glint=L >= 1)
    p.window("living", "house", "s", -0.95, 6.5, 0.15, 2.65, -5.0, glint=L >= 1)
    if L >= 2:
        for i, x in enumerate((-4.8, -3.1, 0.95, 2.8, 4.65) if L == 3 else (-3.9, 2.8)): p.line(E_, f"mullion-{i + 1}", "house", [(x, 0.16), (x + 0.01, 1.4), (x, 2.64)], 5.05)
    p.touch(E_, "ground-shade", "house", "shade", [(-6.95, -0.23, K), (6.97, -0.23, K), (6.97, 3.3, K), (6.74, 3.0), (6.72, 0.6), (5.8, 0.06), (-6.95, 0.0, K)], 5.06)
    p.lay(E_, "deck", "site", "larch", -7, -3.05, 7, -2.75, 8.0)
    p.form(E_, "valley", "site", "lawn", [(-15, -3.05, K), (1.0, -3.05 + b), (17, -3.05, K), (17, -3.95, K), (-15, -3.95, K)], 16.4)
    p.lay(E_, "soil", "site", "soil", -15, -5.35, 17, -3.9, 21, sway=((0.02, -0.02, 0.015), (0.03, -0.02), (-0.04, 0.03, -0.03), (0.03, -0.02)), hatch=hatch)
    p.touch(E_, "lawn", "site", "lawn-d", [(-15, -3.9, K), (0.0, -3.9 + b), (17, -3.9, K), (17, -4.05 - b, K), (3.0, -4.08 - 2 * b), (-15, -4.06 - b, K)], 21.1)
    if L >= 1: p.touch(E_, "soil-drop", "site", "soil-d", [(9.6, -5.3), (16.9, -5.3, K), (16.9, -4.5), (14.4, -4.8), (12.0, -5.1)], 21.2)
    p.cast(E_, "ground-dash", "site", [(-7.6, -3.05), (0.0, -3.05 + b), (8.6, -3.05), (7.8, -3.1 - 2 * b), (-6.6, -3.1 - 2 * b)])

    # front from the east
    p.lay(F_, "top-side", "house", "skin", -5.27, 5.95, 3.03, 9.72, 5.0)
    p.touch(F_, "top-side-tone", "house", "shade", [(-5.2, 5.98, K), (3.0, 5.98, K), (3.0, 7.0), (0.0, 6.6), (-5.2, 6.35, K)], 5.01)
    p.lay(F_, "top-front", "house", "skin", 3.03, 5.95, 8.24, 9.72, 6.0)
    seen("guest", TOP, "e", T_Z[0] + 0.5, T_Z[1] - 0.5, 6.35, 8.85, T_X[1], {F_: 6.01}, glint=L >= 1)
    p.touch(F_, "top-shade", "house", "shade", [(7.92, 6.0, K), (8.2, 6.0, K), (8.2, 9.6, K), (8.0, 9.2), (7.9, 7.6)], 6.02)
    p.lay(F_, "ground-end", "house", "skin", -5.0, -0.25, 4.0, 3.4, 7.0, cover=True)
    p.window("ground-e", "house", "e", -4.0, -3.4, 0.95, 1.55, 7.0, ink="glint", least=least)
    p.touch(F_, "ground-tone", "house", "shade", [(-4.95, -0.23, K), (3.97, -0.23, K), (3.97, 2.8, K), (2.6, 2.4), (1.6, 0.9), (-1.4, 0.2), (-4.95, 0.05, K)], 7.05)
    p.lay(F_, "cellar-end", "house", "shade", -2.0, -3.05, 3.9, -0.25, 6.9, role="texture")
    if L >= 1: p.lay(F_, "ground-guard", "house", "plate", -4.8, 3.4, 0.2, 4.32, 6.8, role="glazing")
    if L >= 1: p.lay(F_, "column", "house", "stone", 6.02, 0.0, 6.32, 2.9, 6.9)
    p.lay(F_, "middle-side", "house", "skin", -2.8, 2.85, 1.63, 6.45, 12.4, cover=True)
    if L >= 1: p.touch(F_, "middle-side-tone", "house", "shade", [(-2.75, 2.88, K), (1.6, 2.88, K), (1.6, 6.4, K), (0.9, 5.2), (0.4, 3.7), (-2.75, 3.2, K)], 12.41)
    p.lay(F_, "middle-front", "house", "skin", 1.63, 2.85, 7.46, 6.45, 12.5, cover=True)
    with p.turned(*MIDDLE): (_, z0), (_, z1) = p.spot(13.01, M_Z[0] + 0.4), p.spot(13.01, M_Z[1] - 0.4)
    p.rect(F_, "loggia-glass", "house", "glass", z0, 3.25, z1, 5.95, (0.005, 0.004, 0.005, 0.004), 12.51, "glazing")
    if L >= 1:
        p.touch(F_, "loggia-cool", "house", "glint", [(z0 + 0.02, 5.93, K), (z1 - 0.02, 5.93, K), (z1 - 0.02, 5.5), (4.4, 5.6), (z0 + 0.5, 5.45), (z0 + 0.25, 4.6), (z0 + 0.02, 4.5, K)], 12.52)
        p.lay(F_, "loggia-railing", "house", "plate", z0, 3.25, z1, 4.3, 12.53, role="body" if L >= 2 else "glazing")
        p.lay(F_, "middle-guard", "house", "plate", -1.1, 6.45, 7.2, 7.5, 5.5, role="glazing")
    p.touch(F_, "middle-shade", "house", "shade", [(1.7, 2.88, K), (7.42, 2.88, K), (7.42, 6.35, K), (7.16, 6.0), (7.14, 3.6), (6.9, 3.12), (1.7, 3.08, K)], 12.54)
    p.lay(F_, "deck", "site", "larch", -8.16, -3.05, -2.0, -2.75, 7.1)
    if L >= 2: p.lay(F_, "heat-pump", "site", "unit", 5.9, 0.0, 6.4, 1.1, 12.2, role="texture")
    if L >= 2: p.line(F_, "handrail", "site", [(-2.0, -3.0), (-2.0, -2.0, K), (0.8, -0.65), (3.68, 0.75, K), (3.68, 0.0)], 12.0)
    land = [(*q, K) for q in LAND]
    p.form(F_, "soil", "site", "soil", land + [(14, -5.35, K), (-3.0, -5.35 - b), (-21, -5.35, K)], 17, cover=True, hatch=hatch)
    p.touch(F_, "lawn", "site", "lawn-d", land + [(14, 1.32 - b, K), (6.6, 0.22 - b, K), (6.3, -0.17 - b, K), (4.05, -0.17 - b, K), (-1.95, -3.22 - b, K), (-9.0, -3.23 - 1.6 * b), (-16.3, -3.22 - b, K), (-21, -4.07 - b, K)], 17.1)
    if L >= 1: p.touch(F_, "soil-drop", "site", "soil-d", [(4.0, -5.3), (13.9, -5.3, K), (13.9, -3.2), (11.4, -4.0), (8.0, -4.8)], 17.2)
    p.cast(F_, "ground-dash", "site", [(-8.4, -3.05), (-5.0, -3.05 + b), (-1.8, -3.05), (-2.4, -3.1 - 2 * b), (-7.4, -3.1 - 2 * b)])

    # plan
    def flat(turn, X, Z, d=0.0):
        with p.turned(*turn): return [(*p.spot(x, z), K) for x, z in box2(X[0] + d, Z[0] + d, X[1] - d, Z[1] - d)]
    p.lay(P_, "lawn", "site", "lawn", -15, -21, 17, 14, -9, sway=((0.03, -0.03, 0.02), (-0.03, 0.03), (0.03, -0.03, 0.03), (0.03, -0.02)))
    p.touch(P_, "lawn-drop", "site", "lawn-d", [(6.0, -20.9, K), (16.9, -20.9, K), (16.9, -9.0, K), (14.6, -14.6), (11.0, -18.4)], -8.9)
    if L >= 1: p.touch(P_, "lawn-bank", "site", "lawn-d", [(-14.9, 3.9, K), (-10.4, 3.9, K), (-10.4, 1.6), (-12.4, 1.0), (-14.9, 0.4, K)], -8.9)
    p.form(P_, "path", "site", "paving", [(-15, 4, K), (-10, 4, K), (-10, -1.8, K), (-7, -1.8, K), (-7, 4, K), (17, 4, K), (17, 6.5, K), (-15, 6.5, K)], 0.02)
    p.form(P_, "terrace", "site", "paving", [(-7.6, -13.7, K), (7.6, -13.7, K), (7.6, -4.4, K), (10.15, -4.4, K), (10.15, -2.0, K), (-7.6, -2.0, K)], -3.0)
    p.lay(P_, "water", "pool-water", "water", -6.5, -12.5, 3.5, -8.5, -2.9, role="texture")
    if L >= 1: p.form(P_, "water-light", "pool-water", "paving", [(-6.0, -8.8), (-2.6, -8.75), (0.8, -9.1), (-2.4, -9.3), (-5.8, -9.5)], -2.8, role="glazing")
    p.form(P_, "deck", "site", "larch", [(-7, -2, K), (-7, -4.6, K), (7, -8.0, K), (7, -2, K)], -2.7)
    for i, x in enumerate((-5.0, -3.0, -1.0, 1.0, 3.0, 5.0) if L == 3 else (-2.0, 3.0) if L == 2 else ()): p.line(P_, f"board-{i + 1}", "site", [(x, -5.05 - (x + 7) * 0.2 - 0.02), (x, -4.99)] if x > -4 else [(x, -5.0), (x, -4.95)], -2.6)
    p.lay(P_, "garden-stair", "site", "stone", 8.65, -2.0, 10.15, 4.0, 0.1)
    for i, z in enumerate((-1.2, -0.3, 0.6, 1.5, 2.4, 3.3) if L == 3 else (0.0, 2.0) if L == 2 else ()): p.line(P_, f"tread-{i + 1}", "site", [(8.8, z), (9.4, z + 0.008), (10.0, z)], 0.11)
    p.cast(P_, "ground-pool", "site", [(7.0, -5.0, K), (8.6, -4.0), (8.8, 0.0), (13.4, 1.2), (12.6, 5.4), (10.9, 7.5, K), (7.0, 4.0, K)])
    p.lay(P_, "ground", "house", "rim", -7, -5, 7, 4, 3.4)
    p.form(P_, "ground-terrace", "house", "pavers", [(-6.6, 3.6, K), (-6.6, -4.6, K), (5.5, -4.6, K), (6.3, -4.25), (6.6, -3.5, K), (6.6, 3.6, K)], 3.41, role="glazing")
    if L >= 1: p.touch(P_, "ground-cast", "house", "cool", [(-5.0, -4.5, K), (2.0, -1.6), (6.55, 0.2, K), (6.55, -0.8), (3.4, -2.4), (0.4, -3.6), (-2.4, -4.55, K)], 3.42)
    p.form(P_, "middle", "house", "rim", flat(MIDDLE, M_X, M_Z), 6.45, cover=True)
    p.form(P_, "middle-terrace", "house", "pavers", flat(MIDDLE, M_X, M_Z, 0.4), 6.46, role="glazing")
    if L >= 1: p.touch(P_, "middle-cast", "house", "cool", [(3.0, -0.35), (8.4, 2.6), (9.6, 3.5), (8.7, 5.6), (7.4, 5.9), (9.0, 3.4)], 6.47)
    p.form(P_, "top", "house", "rim", flat(TOP, T_X, T_Z), 9.72, cover=True)
    p.form(P_, "top-roof", "house", "roof", flat(TOP, T_X, T_Z, 0.4), 9.73, role="glazing")
    if L >= 1:
        with p.turned(*TOP): p.touch(P_, "top-shade", "house", "cool", [(*p.spot(x, z), *k) for x, z, *k in ((-1.0, -4.84, K), (10.4, -4.84, K), (10.4, -0.6, K), (9.5, -2.4), (6.4, -3.8), (2.0, -4.2))], 9.74)
    if L == 3:
        with p.turned(*TOP): p.form(P_, "top-light", "house", "rim", [p.spot(x, z) for x, z in ((-4.8, -1.4), (-4.0, 0.0), (-0.4, 0.1), (-1.4, -1.0), (-3.4, -1.7))], 9.75, role="glazing")
    if L >= 1: p.lay(P_, "heat-pump", "site", "unit", 11.0, 5.9, 12.2, 6.4, 1.1, role="texture")

    # model
    low = [(z, y - 0.15) for z, y in LAND]
    p.push("soil", "site", "soil", "front", low + [(14, -5.35), (-21, -5.35)], -15, 17, role="ground")
    p.push("lawn", "site", "lawn", "front", LAND[:3] + ([(4.0, 0.0), (4.0, -0.16)] if L else [(4.0, 0.0), (4.0, -0.16), (6.5, -0.16), (6.5, 0.39), (14, 1.5), (14, 1.3), (6.7, 0.2), (6.7, -0.32), (4.0, -0.32)]) + [(-2.0, -3.21), (-16.33, -3.21), (-21, -4.06)], -15, 17, role="ground")
    if L: p.push("hill", "site", "lawn", "front", [(6.6, 0.4), (14, 1.5), (14, 1.3), (6.6, 0.2)], -15, 17, role="ground")
    p.cube("path", "site", "paving", (-15, 17), (-0.16, 0.0), (3.98, 6.52), role="ground" if L else "body", r=0.0)
    if L: p.cube("kerb", "site", "stone", (-15, 17), (-0.16, 0.4), (6.48, 6.62), r=0.01)
    p.push("terrace", "site", "paving", "plan", [(-7.6, -13.7), (7.6, -13.7), (7.6, -4.4), (10.15, -4.4), (10.15, -1.9), (-7.6, -1.9)], -3.2, -3.02, holes=(box2(-6.5, -12.5, 3.5, -8.5),), role="ground" if L else "body")
    if L: p.cube("pool", "site", "stone", (-6.75, 3.75), (-4.85, -3.12), (-12.75, -8.25), r=0.02)
    p.cube("water", "pool-water", "water", (-6.52, 3.52), (-3.2, -3.03), (-12.52, -8.48), role="ground", r=0.0)
    p.push("deck", "site", "larch", "plan", [(-7, -1.98), (-7, -4.33), (7, -8.0), (7, -1.98)], -3.05, -2.75, soft_=0.02)
    p.push("deck-step", "site", "larch-d", "plan", [(-6.6, -4.3), (-6.53, -4.62), (6.6, -8.16), (6.6, -7.8)], -3.05, -2.9)
    n = {3: 14, 2: 9, 1: 5, 0: 1}[L]
    steps = [(-2.0, -3.05)] + [q for k in range(n) for q in ((-2.0 + 6.0 * k / n, -3.05 + 3.05 * (k + 1) / n), (-2.0 + 6.0 * (k + 1) / n, -3.05 + 3.05 * (k + 1) / n))] if n > 1 else [(-2.0, -3.05), (3.9, 0.02)]
    p.push("garden-stair", "site", "stone", "front", steps + [(4.0, -0.4), (-1.9, -3.4)], 8.65, 10.15)
    p.push("kitchen-terrace", "site", "stone", "front", [(-2.0, -3.2), (-2.0, 0.0), (4.02, 0.0), (4.02, -3.2)], -10.2, -6.98)
    if L >= 1:
        p.push("kitchen-guard", "site", "plate", "plan", band([(-7.0, 0, -1.9), (-10.1, 0, -1.9), (-10.1, 0, 4.0)], 0.03), -0.02, 1.05, role="glazing")
        p.cube("heat-pump", "site", "unit", (11.0, 12.2), (-0.02, 1.1), (5.9, 6.4))
        p.cube("column", "house", "stone", (6.65, 6.95), (-0.4, 2.87), (6.02, 6.32), r=0.09)
        p.push("ground-guard", "house", "plate", "plan", band(bent([(-3.0, 0, 3.8), (-6.8, 0, 3.8), (-6.8, 0, -4.8), (6.8, 0, -4.8, 1.2), (6.8, 0, 0.1)], 0.05, 0.03, 6), 0.025), 3.36, 4.32, role="glazing")
    if L == 3:
        p.cube("handrail-posts", "site", "steel", (10.05, 10.09), (-3.0, -2.05), (-1.9, -1.86), role="detail", r=0.005, again=(3, (0.0, 1.38, 2.72)))
        p.push("handrail", "site", "steel", "front", [(-2.0, -2.12), (3.68, 0.77), (3.68, 0.83), (-2.0, -2.06)], 10.04, 10.1, role="detail")
    p.shell("cellar", "house", "skin", box2(-7, -2, 7, 4), (-3.55 if L >= 2 else -3.2 if L else -4.7, -0.2))
    near = (-1.27, -1.32, -1.38, -1.4)[L]
    p.cube("cellar-room", "house", "room", (-6.6, 6.6), (-2.9, -0.2), (near, 3.6), role="detail", r=0.0)
    if L: p.cube("cellar-floor", "house", "floor", (-6.72, 6.72), (-3.0, -2.74), (-1.72 if L >= 2 else -1.62, near + 0.05), role="texture", r=0.0)
    p.shell("ground", "house", "skin", box2(-7, -5, 7, 4), (-0.25, 3.0 if L else 3.4), floor=0.15 if L == 3 else None)
    p.push("ground-room", "house", "room", "plan", [(-5.9, -4.25), (5.9, -4.25), (5.9, -1.0), (6.65, -1.0), (6.65, 2.9), (-5.9, 2.9)], 0.0, 2.9, role="detail")
    p.cube("ground-slab", "house", "skin", (-6.72, 6.72), (-0.25, 0.05 if L == 3 else 0.14), (-4.72, 3.72), r=0.0)
    if L >= 1: p.push("ground-parapet", "house", "skin", "plan", box2(-7, -5, 7, 4), 3.0, 3.4, holes=([(-6.6, 3.6), (-6.6, -4.6), (5.86, -4.6), (6.31, -4.31), (6.6, -3.86), (6.6, 3.6)],))
    p.cube("ground-terrace", "house", "pavers", (-6.62, 6.62), (2.95, 3.06) if L else (3.38, 3.44), (-4.62, 3.62), role="texture", r=0.0)
    p.cube("ground-soffit", "house", "shade", (-6.9, 6.9), (-0.29, -0.22), (-4.9, -2.02), role="texture", r=0.01)
    with p.turned(*MIDDLE):
        p.shell("middle", "house", "skin", box2(M_X[0], M_Z[0], M_X[1], M_Z[1]), (2.85, 5.93), thick=0.4, open=(1,))
        p.cube("middle-slab", "house", "skin", (M_X[0] + 0.38, M_X[1]), (2.85, 3.25), (M_Z[0] + 0.38, M_Z[1] - 0.38), r=0.0)
        if L == 3: p.cube("middle-floor", "house", "floor", (M_X[0] + 0.38, 11.4), (3.2, 3.27), (M_Z[0] + 0.38, M_Z[1] - 0.38), role="texture", r=0.0)
        p.push("middle-room", "house", "room", "plan", [(M_X[0] + 0.9, -2.0), (10.55, -2.0), (10.55, -2.41), (10.7, -2.41), (10.7, 2.86), (10.55, 2.86), (10.55, 2.45), (M_X[0] + 0.9, 2.45)], 3.22, 5.95, role="detail")
        p.push("middle-parapet", "house", "skin", "plan", box2(M_X[0], M_Z[0], M_X[1], M_Z[1]), 5.93, 6.45, holes=(box2(M_X[0] + 0.4, M_Z[0] + 0.4, M_X[1] - 0.4, M_Z[1] - 0.4),))
        p.cube("middle-terrace", "house", "pavers", (M_X[0] + 0.38, M_X[1] - 0.38), (5.93, 6.07), (M_Z[0] + 0.38, M_Z[1] - 0.38), role="texture", r=0.0)
        p.cube("middle-soffit", "house", "shade", (8.2, M_X[1] - 0.1), (2.81, 2.88), (M_Z[0] + 0.1, M_Z[1] - 0.1), role="texture", r=0.01)
        for name, z0, z1 in (("loggia-valley", -2.4, -0.16), ("loggia-slide", -0.16, 1.84), ("loggia-hill", 1.84, 2.85)) if L == 3 else (("loggia", -2.4, 2.85),): p.window(name, "house", "e", z0, z1, 3.25, 5.93, 11.46, draw=False, back=name == "loggia-slide", glint=name == "loggia-slide" or L == 2)
        if L >= 1:
            p.cube("loggia-railing", "house", "plate", (M_X[1] - 0.13, M_X[1] - 0.07), (3.23, 4.3), (M_Z[0] + 0.4, M_Z[1] - 0.4), role="glazing", r=0.01)
            p.push("middle-guard", "house", "plate", "plan", band([(1.9, 0, M_Z[0] + 0.2), (M_X[1] - 0.2, 0, M_Z[0] + 0.2), (M_X[1] - 0.2, 0, M_Z[1] - 0.2), (8.6, 0, M_Z[1] - 0.2)], 0.025), 6.44, 7.55, role="glazing")
        p.window("child-1", "house", "w", M_Z[0] + 0.7, M_Z[0] + 3.5, 3.25, 5.75, M_X[0], draw=False)
    mid_n = [("mid-n1", (-4.53, 3.13), (-3.95, 3.28), 4.35, 4.75), ("mid-n2", (3.29, 5.22), (3.87, 5.38), 4.45, 5.35), ("mid-n3", (7.83, 6.44), (8.41, 6.6), 4.15, 4.75), ("mid-n4", (9.71, 6.95), (10.29, 7.1), 4.05, 4.65)]
    for id, a, c, y0, y1 in mid_n: seen(id, MIDDLE, "n", along(MIDDLE, a), along(MIDDLE, c), y0, y1, M_Z[1], {}, ink="glint", small=True)
    with p.turned(*TOP):
        p.shell("top", "house", "skin", box2(T_X[0], T_Z[0], T_X[1], T_Z[1]), (5.95, 9.35 if L == 3 else 9.72), thick=0.3, room=(6.3, 9.32), deep=1.1, floor=6.36 if L == 3 else None)
        p.cube("top-slab", "house", "skin", (T_X[0] + 0.28, T_X[1] - 0.28), (5.95, 6.3 if L == 3 else 6.35), (T_Z[0] + 0.28, T_Z[1] - 0.28), r=0.0)
        if L == 3: p.push("top-parapet", "house", "skin", "plan", box2(T_X[0], T_Z[0], T_X[1], T_Z[1]), 9.35, 9.73, holes=(box2(T_X[0] + 0.4, T_Z[0] + 0.4, T_X[1] - 0.4, T_Z[1] - 0.4),))
        p.cube("top-roof", "house", "roof", (T_X[0] + 0.38, T_X[1] - 0.38), (9.3, 9.45) if L else (9.7, 9.77), (T_Z[0] + 0.38, T_Z[1] - 0.38), role="texture", r=0.0)
        p.cube("top-soffit", "house", "shade", (T_X[0] + 0.1, 0.4), (5.91, 5.98), (T_Z[0] + 0.1, T_Z[1] - 0.1), role="texture", r=0.01)
    seen("top-n1", TOP, "n", along(TOP, (-3.98, 2.46)), along(TOP, (-3.12, 2.96)), 7.25, 8.45, T_Z[1], {})
    seen("top-n2", TOP, "n", along(TOP, (3.81, 6.96)), along(TOP, (4.33, 7.26)), 7.45, 7.85, T_Z[1], {}, ink="glint", small=True)
    for id, bone, x0_, x1_, y0, ink in (("hobby", "house", -6.1, -1.9, -2.75, "glass"), ("hobby-slide", "slider", -4.7, -3.3, -2.75, "glass"), ("cellar-wc", "house", -0.7, 0.0, -1.55, "glass"), ("cellar-door", "house", 1.65, 2.65, -2.75, "door"), ("laundry", "house", 4.5, 6.1, -1.85, "glass")): p.window(id, bone, "s", x0_, x1_ if id != "hobby" or not L else -4.7, y0, -0.45, -2.0, ink=ink, draw=False, back=id == "hobby" and L > 0, again=(2, (2.8, 0, 0)) if id == "hobby" and L else None, solid="body" if ink == "door" else "glazing")
    p.window("kitchen", "house", "n", -5.7, -3.3, 1.2, 2.35, 4.0)
    p.window("door", "house", "n", 3.4, 4.5, 0.15, 2.35, 4.0, ink="door", solid="body")
    p.window("wc", "house", "n", 5.8, 6.4, 1.35, 2.35, 4.0, ink="glint", least=least)
    p.window("kitchen-door", "house", "w", 0.7, 1.6, 0.15, 2.35, -7.0)
    p.window("dining-w", "house", "w", -4.0, -3.4, 0.95, 1.55, -7.0, ink="glint", least=least)

    if L == 2: p.leave({"model": "*-glint deck-step kitchen-guard cellar-wc wc dining-w kitchen-door ground-soffit middle-soffit heat-pump", E_: "tread-? mullion-? soil-drop bank-shade kitchen-guard heat-pump top-w3-glint", F_: "handrail heat-pump soil-drop top-w? guest-glint top-side-tone ground-end-paper"})
    if L == 1: p.leave({"model": "*-glint deck-step kitchen-guard cellar-wc wc dining-w kitchen-door *-soffit heat-pump column laundry cellar-door loggia-railing mid-n? child-1 top-n2 middle-guard", E_: "path heat-pump bank-shade kitchen-guard soil-drop *-glint cellar-door laundry garden-stair middle-cast top-end-tone cellar-tone", F_: "top-side-tone middle-side-tone guest-glint top-shade column soil-drop ground-guard loggia-railing loggia-cool", P_: "heat-pump lawn-bank"})
    if L == 0: p.leave({"model": "deck-step cellar-wc wc dining-w kitchen-door garden-stair *-soffit laundry mid-n? child-1 top-n? cellar-door mid-w1 mid-w4 mid-door ground-e hobby-slide door kitchen top-w2 top-w1", E_: "ground-dash path top-end-tone middle-end-paper middle-cast cellar-tone hobby-slide cellar-door laundry top-w2 top-w1 mid-w1 mid-w4 mid-door valley bank-paper kitchen-terrace", F_: "ground-dash top-side-tone top-shade cellar-end ground-end-paper soil-paper deck ground-tone", P_: "garden-stair lawn-drop ground-pool"})
    p.tell(
        (("Three boxes of one full yellow ochre in watercolour, laid over each other and turned step by step so that their edges fan out over the green slope; the walls are smooth, one wash each, with a sienna shade where a box looks into the valley and a dark touch where the next one lies on it; the great front of the lowest box is two flat blue fields, the boxes above have a few small windows in full ultramarine, no two alike in place; one stroke of deep blue violet runs round the lower roof, turns once and bends up under the top box.", "Drei Kästen in einem vollen gelben Ocker als Aquarell, übereinandergelegt und Schritt für Schritt gedreht, so dass ihre Kanten über dem grünen Hang auffächern; die Wände sind glatt, je eine Lavierung, mit einem Schatten in Siena, wo ein Kasten ins Tal schaut, und einem dunklen Tupfer, wo der nächste aufliegt; die grosse Front des untersten Kastens sind zwei flache blaue Felder, die Kästen darüber haben wenige kleine Fenster in vollem Ultramarin, keine zwei am gleichen Ort; ein Strich in tiefem Blauviolett läuft um das untere Dach, biegt einmal ab und steigt unter den obersten Kasten hinauf."),
         ("The same three turned boxes with a wetter brush: one ochre wash per wall, the chosen windows not under 0.6 m, one reflection per great pane, the sienna shades, the violet stroke with its bends.", "Dieselben drei gedrehten Kästen mit nasserem Pinsel: eine Ockerlavierung je Wand, die gewählten Fenster nicht unter 0,6 m, eine Spiegelung je grosser Scheibe, die Schatten in Siena, der violette Strich mit seinen Bögen."),
         ("One ochre wash per box, each a little further round, the blue front below, the small windows as touches, one shade per box, the violet stroke, the slope, deck and pool.", "Eine Ockerlavierung je Kasten, jeder ein Stück weiter gedreht, die blaue Front unten, die kleinen Fenster als Tupfer, ein Schatten je Kasten, der violette Strich, Hang, Deck und Pool."),
         ("Three ochre blots fanned out over a green slope, a blue band in the lowest, a few touches above, the violet stroke between them.", "Drei Ockerflecken, aufgefächert über einem grünen Hang, ein blaues Band im untersten, wenige Tupfer darüber, dazwischen der violette Strich.")),
        (("Three smooth ochre blocks turned by 0, 15 and 30 degrees with sunk roofs, the middle one ending in an open loggia frame, a sienna wash under every part that flies out; the slope is one section pushed through the plot; the violet pipe is one smooth body on the edge of the lower roof terrace over a bent glass plate.", "Drei glatte Ockerblöcke, um 0, 15 und 30 Grad gedreht, mit eingesenkten Dächern, der mittlere endet in einem offenen Loggiarahmen, eine Lavierung Siena unter jedem Teil, der hinausfliegt; der Hang ist ein Schnitt, durch das Grundstück geschoben; das violette Rohr ist ein glatter Körper am Rand der unteren Dachterrasse über einer gebogenen Glasplatte."),
         ("The same blocks with their sunk roofs, the loggia frame, guards and pipe, the stair in fewer steps.", "Dieselben Blöcke mit eingesenkten Dächern, Loggiarahmen, Geländern und Rohr, die Treppe in weniger Stufen."),
         ("The three turned blocks, the panes at their places, the pipe, the slope with deck and pool.", "Die drei gedrehten Blöcke, die Scheiben an ihren Orten, das Rohr, der Hang mit Deck und Pool."),
         ("The three turned blocks with their largest panes, the pipe, deck and pool.", "Die drei gedrehten Blöcke mit ihren grössten Scheiben, das Rohr, Deck und Pool.")),
        (f"Site block 32 x 35 m falling to the valley; ground box 14 x 9 m from -0.25 to 3.4 m, middle box 17.1 x 6 m to 6.45 m with 5 m of cantilever, top box 16.6 x 6 m to 9.7 m with 4.1 m; small windows 0.4 to 0.6 m high; pipe painted {2 * r:.2f} m thick at 4.4 m with bends of 1.2 m radius; edges sway by 1 to 2 % of the form.", f"Geländeblock 32 x 35 m, zum Tal fallend; Erdgeschosskasten 14 x 9 m von -0,25 bis 3,4 m, mittlerer Kasten 17,1 x 6 m bis 6,45 m mit 5 m Auskragung, oberster Kasten 16,6 x 6 m bis 9,7 m mit 4,1 m; kleine Fenster 0,4 bis 0,6 m hoch; Rohr {f'{2 * r:.2f}'.replace('.', ',')} m dick gemalt auf 4,4 m mit Bögen von 1,2 m Radius; Kanten schwanken um 1 bis 2 % der Form."),
        (("Furniture and interior, window frames, joists of the deck, gravel strips, steps of the pool, footings.", "Möbel und Innenausbau, Fensterrahmen, Balken des Decks, Kiesstreifen, Stufen des Pools, Fundamente."),
         ("As 1:50, and the handrail of the garden stair as a body, the light of the roof, most mullions, boards and treads.", "Wie 1:50, dazu der Handlauf der Gartentreppe als Körper, das Licht des Dachs, die meisten Sprossen, Dielen und Stufen."),
         ("As 1:100, and all pencil lines, the reflections, the foreshortened windows of the front.", "Wie 1:100, dazu alle Bleistiftlinien, die Spiegelungen, die verkürzten Fenster der Vorderansicht."),
         ("As 1:200, and the glass plates of the guards, the garden stair of the drawing, the column, the light of the water, the smallest windows.", "Wie 1:200, dazu die Glasplatten der Geländer, die Gartentreppe der Zeichnung, die Stütze, das Licht des Wassers, die kleinsten Fenster.")),
        NOTES)


if __name__ == "__main__":
    for scale in sys.argv[1:] or ["50", "100", "200", "500"]:
        paint(int(scale))
