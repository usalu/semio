"""🎨 Slope cantilever house in aquarell: a sand ochre box with upright strokes on its walls shooting ten metres out over a falling lawn, few small windows where a room asks for one, a glazed day bar behind the terrace and its pool, and one crimson stroke that springs from the grass to the tip."""
import sys
from h_kit import *

PALETTE = {
    "skin": ("skin", "yellow-ochre-pale", 0.75), "mark": ("skin", "yellow-ochre", 0.5), "shade": ("skin", "burnt-sienna", 0.4), "rim": ("aluminium", "paper", 0.95), "cool": ("concrete", "shadow-blue", 0.6),
    "stone": ("concrete", "neutral-tint-pale", 0.7), "roof": ("roof-gravel", "neutral-tint-pale", 0.8), "paving": ("paving", "paper", 0.92),
    "glass": ("glass", "ultramarine-pale", 0.75), "glint": ("glass", "ultramarine", 0.5), "plate": ("safety-glass", "ultramarine-pale", 0.9), "oak": ("oak", "burnt-sienna", 0.5), "rope": ("rope", "graphite", 0.4),
    "pipe": ("red-steel", "alizarin", 0.6), "steel": ("steel", "neutral-tint", 0.45), "lawn": ("lawn", "sap-green-pale", 0.8), "lawn-d": ("lawn", "sap-green", 0.55),
    "soil": ("soil", "burnt-sienna-pale", 0.7), "soil-d": ("soil", "sepia", 0.3), "water": ("water", "ultramarine", 0.6),
    "room": ("drywall", "sepia", 0.35), "floor": ("screed", "burnt-sienna-pale", 0.7),
}
NOTES = ("Painted by hand for the aquarell style on the rig of the slope cantilever house; the realistic model was only read for the slope, the levels, the outlines of box and bar, the chosen windows, terrace, pool, garden steps, swing and the arc of the red pipe.",
         "Von Hand für den Aquarell-Stil auf dem Rig des Hauses am Hang mit Auskragung gemalt; das realistische Modell wurde nur für den Hang, die Höhen, die Umrisse von Kasten und Riegel, die gewählten Fenster, Terrasse, Pool, Gartentreppe, Schaukel und den Bogen des roten Rohrs gelesen.")
WEST = [(-7.2, -6.8, 4.75, 5.15), (-4.75, -4.35, 4.55, 5.15), (-3.25, -2.85, 4.55, 5.15), (1.35, 1.75, 4.75, 5.15), (4.15, 4.55, 4.75, 5.15), (6.3, 6.9, 4.15, 4.75), (8.5, 9.1, 4.15, 4.75)]
EAST = [(-5.8, -4.6, 4.25, 5.45), (-2.8, -1.6, 4.25, 5.45), (2.2, 2.6, 4.75, 5.15), (4.0, 4.6, 4.25, 4.65), (6.3, 6.9, 4.15, 4.75), (8.5, 9.1, 4.15, 4.75)]
SOUTH = [(3.25, 6.8, 0.15, 2.55), (7.2, 11.2, 0.15, 2.55)]
ARC = [(12.8, -2.33), (12.78, -1.81), (12.73, -1.33), (12.65, -0.85), (12.53, -0.38), (12.39, 0.06), (12.21, 0.49), (12.01, 0.88), (11.77, 1.25), (11.52, 1.58), (11.24, 1.88), (10.95, 2.13), (10.64, 2.34), (10.32, 2.51), (9.98, 2.63), (9.64, 2.7), (9.3, 2.72), (8.9, 2.72)]
hill = lambda x: 0.65 - 0.25 * x


def strokes(a0, a1, foot, top, openings, L, beat=0):
    """🪵 The upright grooves between the ribs of one wall: hand-set irregular steps, every groove one stroke from foot to top, lifted off the paper where a window sits."""
    steps, wide = ((0.33, 0.47, 0.29, 0.62, 0.38, 0.54, 0.31, 0.7, 0.42, 0.35, 0.58), (0.09, 0.13, 0.08, 0.11, 0.15)) if L == 3 else ((0.72, 1.05, 0.64, 1.2, 0.85, 0.95), (0.17, 0.24, 0.19))
    ends = (0.0, 0.05, 0.02, 0.09, 0.03)
    out, x, i = [], a0 + 0.55 * steps[beat % len(steps)], beat
    while x < a1 - wide[i % len(wide)] - 0.15:
        w = wide[i % len(wide)]
        low, high = (foot(x) if callable(foot) else foot) + 0.14 + ends[i % 5], top - 0.38 - ends[(i + 2) % 5]
        cuts = [o for o in openings if x + w + 0.04 > o[0] and x - 0.04 < o[1]]
        spans = [(low, high)]
        for o in cuts: spans = [s for a, b in spans for s in ((a, min(b, o[2] - 0.08)), (max(a, o[3] + 0.08), b)) if s[1] - s[0] > 0.3]
        out += [[(x, a), (x + w, a + 0.01), (x + w - 0.01, b), (x + 0.01, b - 0.015)] for a, b in spans]
        x += steps[i % len(steps)] + w * 0.4
        i += 1
    return out


def paint(scale):
    """🖌️ One scale of the house."""
    p = House("slope-cantilever-house", scale, PALETTE)
    L = p.level
    p.brush = True
    g = (6, 2.6, 1.6, 1)[L]
    b = 0.012 * g
    hatch = "granulation" if L >= 2 else None
    least = (1.2, 0.8, 0.6, 0.0)[L]

    p.lay(E_, "bar", "house", "skin", -8, 2.4, 0.0, 3.7, -3.2)
    p.lay(E_, "south-wall", "house", "cool", -0.3, 0.0, 0.0, 2.95, 2.9, role="texture")
    west = [(-8.0, 2.4, K), (-8.0, 6.65, K), (1.0, 6.65 + b), (10.0, 6.65, K), (10.0 + b / 2, 4.8), (10.0, 2.95, K), (5.0, 2.95 - b), (0.0, 2.95, K), (0.0, 0.4, K)]
    p.form(E_, "west-wall", "house", "skin", west, 3.0, cover=True)
    west_, east_ = grown(WEST, least), grown(EAST, least)
    if L >= 2: p.facade("skin-west", "house", "skin", "s", -3.0, [(-8.0, -0.3), (0.0, -0.3), (0.0, 2.95), (10.0, 2.95), (10.0, 6.65), (-8.0, 6.65)], (), strokes(-7.9, 0.0, lambda x: max(hill(x) + 0.1, 0.2), 6.65, west_, L) + strokes(0.0, 9.85, 2.95, 6.65, west_, L, 3))
    for i, o in enumerate(WEST):
        if L or i in (0, 2, 4, 6): p.window(f"west-window-{i + 1}", "house", "s", *o, -3.0, ink="glint", least=least, again=(2, (2.2, 0, 0)) if i == 5 and L in (1, 2) else None, model=i != 6 or L in (0, 3))
    p.touch(E_, "shade-tip", "house", "shade", [(0.1, 2.98, K), (9.95, 2.98, K), (9.95, 6.5, K), (9.72, 6.1), (9.65, 4.2), (9.1, 3.35), (5.0, 3.16), (0.1, 3.14, K)] if L else [(0.1, 3.0, K), (9.9, 3.0, K), (9.9, 6.4, K), (9.3, 5.9), (9.2, 3.8), (0.1, 3.35, K)], 3.06)
    if L == 3: p.line(E_, "west-coping", "house", [(-7.95, 6.53), (1.0, 6.54), (9.95, 6.53)], 3.07)
    if L >= 1:
        p.touch(E_, "rope", "house", "rope", [(4.66, 0.52, K), (4.66, 2.98, K), (4.74, 2.98, K), (4.74, 0.52, K)], 0.5)
        p.lay(E_, "seat", "house", "oak", 4.42, 0.44, 4.98, 0.56, 0.51, role="texture")
    r = (0.2, 0.17, 0.145, 0.1365)[L]
    line = [(x, y, -1.8, r) for x, y in (ARC if L >= 2 else ARC[::2] + ARC[-1:] if L else ARC[::3] + ARC[-1:])]
    p.pipe("pipe", "pipe", "pipe", line)
    if L >= 1:
        p.form(E_, "terrace-wall", "site", "stone", [(0.0, 0.0, K), (0.0, 0.9, K), (0.3, 0.9, K), (2.4, 0.38, K), (2.6, 0.0, K), (6.0, 0.0, K), (6.0, -1.0, K)], 5.6, cover=L >= 2)
        p.form(E_, "steps", "site", "stone", [(6.0, -0.15, K)] + [q for k in range(8) for q in ((6.0 + 0.44 * k + 0.44, -0.15 - 0.195 * k, K), (6.44 + 0.44 * k, -0.345 - 0.195 * k, K))] + [(9.6, -1.85, K), (6.0, -0.95, K)] if L >= 2 else [(6.0, -0.15, K), (9.5, -1.7, K), (9.6, -1.85, K), (6.0, -0.95, K)], 5.0, curve=False)
        if L >= 2:
            p.line(E_, "handrail", "site", [(5.88, 0.0), (5.88, 1.0, K), (7.8, 0.07), (9.74, -0.88, K), (9.74, -1.7)], 5.01)
    p.form(E_, "soil", "site", "soil", [(-11, 3.4, K), (-4.5, hill(-4.5) + b), (2.0, hill(2.0)), (8.0, hill(8.0) - b), (14, -2.85, K), (14 + b / 2, -3.3), (14, -3.85, K), (6.5, -3.85 - b), (-1.0, -3.85 + b), (-11, -3.85, K), (-11 - b / 2, -1.0)], 7.0, cover=True, hatch=hatch)
    p.touch(E_, "lawn", "site", "lawn-d", [(-11, 3.4, K), (-3.0, hill(-3.0) + b), (6.0, hill(6.0) - b / 2), (14, -2.85, K), (14, -3.02 - b, K), (6.0, hill(6.0) - 0.19 - b), (-3.0, hill(-3.0) - 0.17 - 1.5 * b), (-11, 3.22 - b, K)], 7.1)
    if L >= 1: p.touch(E_, "soil-drop", "site", "soil-d", [(4.0, -3.8), (13.9, -3.8, K), (13.9, -3.15), (11.4, -3.05), (8.0, -3.45)], 7.2)
    p.cast(E_, "ground-dash", "site", [(1.0, hill(1.0)), (6.0, hill(6.0) + b), (13.2, hill(13.2)), (12.6, hill(12.6) - 0.05 - 2 * b), (4.0, hill(4.0) - 0.05 - 2 * b)])

    p.lay(F_, "hill", "site", "lawn", -7, -2.4, 15.6, 3.4, -11)
    if L >= 1: p.touch(F_, "hill-shade", "site", "lawn-d", [(12.6, 3.0), (15.5, 3.3, K), (15.5, 0.0), (14.4, 0.6), (13.2, 1.6)], -10.9)
    p.lay(F_, "bar", "house", "skin", 3.0, -0.1, 12.0, 3.7, 0.0)
    if L >= 2: p.facade("skin-south", "house", "skin", "e", 0.0, box2(3.0, -0.25, 11.95, 3.7), (), strokes(3.0, 11.9, 0.0, 3.7, SOUTH, L, 5))
    for name, z0, z1 in (("dining", 3.25, 6.8), ("living", 7.2, 11.2)): p.window(name, "house", "e", z0, z1, 0.15, 2.55, 0.0, glint=L >= 1)
    if L >= 2:
        for name, z in (("dining", 5.03), ("living", 9.2)): p.line(F_, name + "-mullion", "house", [(z, 0.16), (z + 0.01, 1.3), (z, 2.54)], 0.05)
    p.touch(F_, "bar-shade", "house", "shade", [(11.55, 0.0, K), (11.97, 0.0, K), (11.97, 3.62, K), (11.72, 3.4), (11.65, 1.6)], 0.06)
    p.lay(F_, "entrance-wall", "house", "mark", -3.0, 0.0, 3.0, 3.0, 0.05, role="body", cover=True)
    p.window("entrance-window", "house", "e", -1.2, -0.1, 0.15, 2.55, 0.08, model=False)
    p.window("entrance-door", "house", "e", 0.2, 1.3, 0.15, 2.55, 0.08, ink="oak", model=False)
    if L >= 1: p.touch(F_, "entrance-cool", "house", "cool", [(-2.97, 2.95, K), (2.97, 2.95, K), (2.97, 1.4), (2.5, 2.2), (0.0, 2.45), (-2.97, 2.2, K)], 0.12)
    if L >= 1:
        p.touch(F_, "rope", "swing-seat", "rope", [(-0.04, 0.52, K), (-0.04, 2.98, K), (0.04, 2.98, K), (0.04, 0.52, K)], 4.7)
        p.lay(F_, "seat", "swing-seat", "oak", -0.25, 0.44, 0.25, 0.56, 4.71, role="texture")
    p.form(F_, "terrace-wall", "site", "stone", [(-5.6, -0.95, K), (-5.6, 0.9, K), (-5.35, 0.9, K), (-5.35, 0.0, K), (4.0, 0.0 + b / 2), (14.35, 0.0, K), (14.35, 0.9, K), (14.6, 0.9, K), (14.6, -0.95, K)], 6.0, cover=True)
    p.lay(F_, "pool-edge", "pool-water", "water", 3.9, -0.8, 11.1, -0.02, 6.4, role="texture")
    p.lay(F_, "slope", "site", "lawn", -7, -2.85, 15.6, -0.88, 7.0, cover=True)
    if L >= 1: p.touch(F_, "slope-drop", "site", "lawn-d", [(3.0, -2.8), (15.5, -2.8, K), (15.5, -1.1), (13.6, -1.5), (9.6, -2.3)], 7.1)
    p.form(F_, "steps", "site", "stone", [(-5.0, -1.75, K), (-5.0, -0.12, K), (-3.8, -0.12, K), (-3.8, -1.75, K)], 9.0, curve=False)
    for i, y in enumerate((-0.35, -0.55, -0.74, -0.94, -1.13, -1.33, -1.52) if L == 3 else (-0.6, -1.1) if L == 2 else ()): p.line(F_, f"tread-{i + 1}", "site", [(-4.97, y), (-4.4, y + 0.006), (-3.83, y)], 9.1)
    if L >= 1: p.lay(F_, "path", "site", "paving", -3.8, -1.86, 7.0, -1.68, 9.5)
    p.form(F_, "box", "house", "skin", [(-3.0, 2.95, K), (-3.0, 6.65, K), (0.0, 6.65 + b), (3.0, 6.65, K), (3.0 + b / 2, 4.8), (3.0, 2.95, K), (0.0, 2.95 - b)], 10.0, cover=True)
    p.window("master", "house", "e", -2.6, 2.6, 3.35, 6.05, 10.01, model=False)
    p.window("master-b", "glazing-panel-west", "e", -1.3, 0.0, 3.35, 6.05, 10.02, model=False, glint=L >= 1)
    p.window("master-c", "glazing-panel-east", "e", 0.0, 1.3, 3.35, 6.05, 10.02, model=False, glint=L >= 1)
    if L >= 1:
        p.touch(F_, "loggia-cool", "house", "glint", [(-2.58, 6.03, K), (2.58, 6.03, K), (2.58, 5.68), (0.0, 5.75), (-2.25, 5.6), (-2.4, 4.6), (-2.58, 4.5, K)], 10.1)
        p.lay(F_, "railing", "house", "plate", -2.6, 3.35, 2.6, 4.45, 10.11, role="body" if L >= 2 else "glazing")
    p.touch(F_, "box-shade", "house", "shade", [(-2.95, 2.97, K), (2.97, 2.97, K), (2.97, 6.55, K), (2.74, 6.3), (2.76, 4.3), (2.62, 3.22), (-2.95, 3.16, K)], 10.12)
    p.lay(F_, "soil", "site", "soil", -7, -3.85, 15.6, -2.85, 14.0, sway=((0.02, -0.02, 0.015), (0.03, -0.02), (-0.04, 0.03, -0.03), (0.03, -0.02)), hatch=hatch)
    if L >= 1: p.touch(F_, "soil-drop", "site", "soil-d", [(8.0, -3.8), (15.5, -3.8, K), (15.5, -3.2), (12.4, -3.5)], 14.1)
    p.cast(F_, "ground-dash", "site", [(-3.4, -2.3), (0.0, -2.3 + b), (4.0, -2.3), (3.0, -2.4 - 2 * b), (-2.0, -2.4 - 2 * b)])

    p.lay(P_, "lawn", "site", "lawn", -11, -7, 14, 15.6, 0, sway=((0.03, -0.03, 0.02), (-0.03, 0.03), (0.03, -0.03, 0.03), (0.03, -0.02)))
    p.touch(P_, "lawn-drop", "site", "lawn-d", [(9.0, -6.9, K), (13.9, -6.9, K), (13.9, 1.0, K), (12.9, -2.0), (11.6, -4.6)], 0.01)
    if L >= 1: p.touch(P_, "lawn-top", "site", "lawn-d", [(-10.7, 15.4, K), (-10.7, 6.0), (-9.6, 9.5), (-8.4, 13.4), (-3.0, 15.0), (1.5, 15.45, K)], 0.01)
    if L >= 2:
        for i, (x, q) in enumerate(((7.6, 0.06), (13.0, -0.06)) if L == 3 else ((7.6, 0.06),)): p.line(P_, f"contour-{i + 1}", "site", [(x, 4.6 if i else 0.0), (x + q, 7.5), (x, 12.0), (x + 0.1, 15.4)], 0.02)
    p.form(P_, "terrace", "site", "paving", [(2.4, -7.0, K), (2.4, -3.0, K), (0.0, -3.0, K), (0.0, 12.0, K), (0.25, 13.75, K), (5.75, 13.75, K), (5.75, -5.0, K), (3.6, -5.0, K), (3.6, -7.0, K)], 0.05)
    p.form(P_, "terrace-wall", "site", "stone", [(5.72, -5.6, K), (6.0, -5.6, K), (6.0, 14.6, K), (0.0, 14.6, K), (0.0, 14.32, K), (5.72, 14.32, K)], 0.06, role="texture")
    p.lay(P_, "water", "pool-water", "water", 2.75, 4.0, 5.95, 11.0, 0.1, role="texture")
    if L >= 1:
        p.form(P_, "water-light", "pool-water", "paving", [(3.0, 10.7), (3.5, 10.6), (3.6, 7.6), (3.3, 5.8), (3.0, 7.4)], 0.11, role="glazing")
        p.lay(P_, "trough", "pool-water", "water", 6.02, 3.9, 6.4, 11.1, 0.0, role="texture")
        p.form(P_, "path", "site", "paving", [(9.52, -3.8, K), (9.52, 4.0, K), (9.02, 4.0, K), (9.02, 7.0, K), (11.02, 7.0, K), (11.02, 4.0, K), (10.52, 4.0, K), (10.52, -3.8, K)], 0.03)
    p.lay(P_, "steps", "site", "stone", 6.0, -5.0, 9.52 if L else 10.5, -3.8, 0.04)
    for i, x in enumerate((6.44, 6.88, 7.32, 7.76, 8.2, 8.64, 9.08) if L == 3 else (7.0, 8.2) if L == 2 else ()): p.line(P_, f"tread-{i + 1}", "site", [(x, -4.97), (x + 0.006, -4.4), (x, -3.83)], 0.07)
    p.cast(P_, "ground-pool", "site", [(10.0, 3.0, K), (11.2, 2.0), (11.3, -2.6), (10.4, -3.9), (1.4, -4.1), (0.0, -3.0, K), (10.0, -3.0, K)])
    p.lay(P_, "bar", "house", "rim", -8, 2.9, 0, 12, 3.7)
    p.lay(P_, "bar-roof", "house", "roof", -7.6, 3.0, -0.4, 11.6, 3.71, role="glazing")
    if L >= 1: p.touch(P_, "bar-roof-shade", "house", "cool", [(-7.55, 3.02, K), (-0.42, 3.02, K), (-0.42, 3.9), (-3.0, 4.3), (-6.0, 4.0), (-7.55, 4.4, K)], 3.72)
    if L >= 2: p.lay(P_, "rooflight", "house", "glass", -6.17, 3.88 + 0.6, -4.73, 6.52 + 0.6, 3.75, role="glazing")
    p.lay(P_, "box", "house", "rim", -8, -3, 10, 3, 6.65, cover=True)
    p.lay(P_, "box-roof", "house", "roof", -7.6, -2.6, 9.7, 2.6, 6.66, role="glazing")
    if L >= 1: p.touch(P_, "box-roof-shade", "house", "cool", [(-3.0, -2.57, K), (9.67, -2.57, K), (9.67, 1.4), (9.0, -0.6), (6.4, -1.8), (1.0, -2.1)], 6.67)
    if L == 3: p.form(P_, "roof-light", "house", "rim", [(-7.0, 0.6), (-6.4, 2.2), (-3.0, 2.3), (-3.8, 1.2), (-5.6, 0.7)], 6.68, role="glazing")

    slope = lambda x0, x1, low: [(x0, hill(x0)), (x1, hill(x1)), (x1, low), (x0, low)]
    p.push("soil", "site", "soil", "side", [(-11, 3.3), (-7.9, 2.525), (-7.9, -0.28), (-0.06, -0.28), (-0.06, -0.14), (2.68, -0.14), (14, hill(14) - 0.12), (14, -3.85), (-11, -3.85)], -7, 15.6, role="ground")
    p.push("soil-side", "site", "soil", "side", [(-8.0, 2.55), (-0.06, 0.55), (-0.06, -0.3), (-8.0, -0.3)], -7.0, -3.0, role="ground", again=(2, (0, 0, 18.6)))
    for name, z0, z1 in (("west", -7.0, -5.6), ("east", 14.6, 15.6))[:2 if L else 1]: p.push("lawn-" + name, "site", "lawn", "side", [(-11, 3.4), (14, -2.85), (14, -2.97), (2.6, -0.12), (-0.05, -0.12), (-0.05, 0.55), (-11, 3.28)], z0, z1, role="ground", again=None if L else (2, (0, 0, 21.2)))
    p.push("lawn-top", "site", "lawn", "side", [(-11, 3.4), (-7.9, 2.625), (-7.9, 2.505), (-11, 3.28)], -3.01, 12.01, role="ground")
    p.push("lawn-side", "site", "lawn", "side", [(-11, 3.4), (-0.05, 0.6625), (-0.05, 0.54), (-11, 3.28)], -5.61, -3.0, role="ground", again=(2, (0, 0, 17.61)))
    p.push("lawn-low", "site", "lawn", "side", [(5.9, hill(5.9)), (14, -2.85), (14, -2.97), (5.9, hill(5.9) - 0.12)], -5.61, 14.61, role="ground")
    p.push("terrace-lawn", "site", "lawn", "side", [(-0.05, -0.03), (5.9, -0.03), (5.9, -1.1), (2.6, -0.16), (-0.05, -0.16)], -5.6, 14.6, role="ground")
    p.push("terrace", "site", "paving", "plan", [(2.4, -6.98), (2.4, -3.0), (0.0, -3.0), (0.0, 12.0), (0.25, 12.0), (0.25, 13.75), (5.75, 13.75), (5.75, 11.0), (2.75, 11.0), (2.75, 4.0), (5.75, 4.0), (5.75, 3.0), (3.6, 3.0), (3.6, -3.8), (5.75, -3.8), (5.75, -5.0), (3.6, -5.0), (3.6, -6.98)], -0.12, 0.0, role="ground")
    p.cube("water", "pool-water", "water", (2.75, 5.97), (-0.12, -0.02), (4.0, 11.0), role="ground", r=0.01)
    p.cube("terrace-wall", "site", "stone", (5.75, 6.0), (-1.3, -0.03), (-5.6, 14.6), role="ground", r=0.02)
    for name, z0, z1 in (("west", -5.6, -5.35), ("east", 14.35, 14.6)): p.push("side-wall-" + name, "site", "stone", "side", [(0.0, -0.4), (0.0, 0.9), (0.3, 0.9), (2.45, 0.37), (2.45, 0.0), (6.0, 0.0), (6.0, -1.3)], z0, z1, role="ground")
    p.cube("trough", "site", "stone", (6.0, 6.5), (-1.25, -0.75), (3.75, 11.25), role="ground", r=0.02)
    p.cube("trough-water", "pool-water", "water", (6.0, 6.38), (-0.9, -0.73), (3.9, 11.1), role="ground", r=0.01)
    n = (4, 5, 8, 8)[L]
    treads = [(5.95, -0.15)] + [q for k in range(n) for q in ((6.0 + 3.52 * (k + 1) / n, -0.15 - 1.56 * k / n), (6.0 + 3.52 * (k + 1) / n, -0.15 - 1.56 * (k + 1) / n))] + [(10.52, -1.71), (10.52, -2.3), (5.95, -1.3)]
    p.push("steps", "site", "stone", "side", treads, -5.0, -3.8, role="body" if L else "ground")
    p.push("path", "site", "paving", "plan", [(9.52, -3.82), (9.52, 4.0), (9.02, 4.0), (9.02, 7.0), (11.02, 7.0), (11.02, 4.0), (10.52, 4.0), (10.52, -3.82)], -2.1, -1.7, role="ground")
    t = 0.05 if L >= 2 else 0.0
    core, over = ("mark", 0.0) if L >= 2 else ("skin", 0.05)
    p.shell("ground", "house", core, box2(-8 + t, -3 + t, -t, 12 - t), (-3.35, 3.35 if L else 3.7), thick=0.45 - t, room=(0.12, 2.98), deep=1.2, floor=0.15 if L >= 2 else None)
    p.window("entrance-window", "house", "e", -1.2, -0.1, 0.15, 2.55, -t, draw=False)
    p.window("entrance-door", "house", "e", 0.2, 1.3, 0.15, 2.55, -t, ink="oak", draw=False, solid="body")
    p.shell("box", "house", core, box2(-8 + t, -3 + t, 10 - t, 3 - t), (2.95, 6.35), thick=0.4 - t, open=(1,))
    if L < 3: p.cube("box-slabs", "house", core, (-7.62, 10 - t), (2.95, 3.35), (-2.62, 2.62), r=0.0, again=(2, (0, 3.1, 0)))
    else:
        for name, y0, y1 in (("floor", 2.95, 3.35), ("ceiling", 6.05, 6.35)): p.cube("box-slab-" + name, "house", core, (-7.62, 10 - t), (y0, y1), (-2.62, 2.62), r=0.0)
    end = (6.6, 6.7, 6.9, 6.9)[L]
    p.push("box-room", "house", "room", "plan", [(-6.8, -2.25), (5.6, -2.25), (5.6, -2.61), (5.75, -2.61), (5.75, -2.25), (end, -2.25), (end, 2.0), (7.0, 2.0), (7.0, 2.15), (end, 2.15), (end, 2.25), (5.75, 2.25), (5.75, 2.61), (5.6, 2.61), (5.6, 2.25), (-7.5, 2.25), (-7.5, -0.9), (-6.8, -0.9)], 3.34, 6.06, role="detail")
    if L: p.cube("box-floor", "house", "floor", (-7.62, 7.45), (3.28, 3.37), (-2.62, 2.62), role="texture", r=0.0)
    if L >= 2: p.push("loggia-frame", "house", "skin", "front", box2(-3 + t, 2.95, 3 - t, 6.62), 9.95, 10.0, holes=(box2(-2.6, 3.35, 2.6, 6.05),))
    p.push("parapet", "house", "rim" if t else "skin", "plan", box2(-8 + t, -3 + t, 10 - t, 3 - t), 6.35, 6.65, holes=(box2(-7.6, -2.6, 9.7, 2.6),))
    p.cube("box-roof", "house", "roof", (-7.62, 9.72), (6.3, 6.46), (-2.62, 2.62), role="texture", r=0.0)
    p.push("bar-parapet", "house", "rim" if t else "skin", "plan", box2(-8 + t, 2.96, -t, 12 - t), 3.35, 3.7, holes=(box2(-7.6, 3.0, -0.4, 11.6),))
    p.cube("bar-roof", "house", "roof", (-7.62, -0.38), (3.3, 3.44) if L else (3.65, 3.75), (2.98, 11.62), role="texture", r=0.0)
    if L >= 2:
        p.facade("skin-east", "house", "skin", "n", 3.0, [(-8.0, 3.7), (0.0, 3.7), (0.0, 2.95), (10.0, 2.95), (10.0, 6.65), (-8.0, 6.65)], (), strokes(-7.9, 0.0, 3.7, 6.65, east_, L, 2) + strokes(0.0, 9.85, 2.95, 6.65, east_, L, 6))
        p.facade("skin-bar-east", "house", "skin", "n", 12.0, box2(-8.0, -0.25, 0.0, 3.7), (), strokes(-7.9, -0.1, lambda x: max(hill(x) + 0.1, 0.2), 3.7, [(-3.4, -1.0, 1.55, 2.55)], L, 1))
        p.facade("skin-north", "house", "skin", "w", -8.0, box2(-2.95, 2.0, 2.95, 6.65), (), strokes(-2.9, 2.9, 2.7, 6.65, [(-1.9, -1.1, 4.75, 5.75)], L, 4))
        p.facade("skin-bar-north", "house", "skin", "w", -8.0, box2(2.95, 2.0, 11.95, 3.7), (), strokes(3.1, 11.85, 2.7, 3.7, [], L, 7))
        if L == 3: p.window("bath-window", "house", "w", -1.9, -1.1, 4.75, 5.75, -8.0)
        p.cube("rooflight", "house", "glass", (-6.17, -4.73), (3.4, 3.7), (3.88, 6.52), role="glazing", r=0.03)
        p.cube("handrail", "site", "steel", (5.86, 5.9), (-0.05, 1.0), (-4.96, -4.92), role="detail", r=0.005, again=(3, (1.93, -0.94, 0.0)))
        p.push("handrail-top", "site", "steel", "side", [(5.8, 0.98), (9.82, -0.97), (9.82, -0.91), (5.8, 1.04)], -4.97, -4.91, role="detail")
        p.cube("pipe-foot", "site", "stone", (12.4, 13.2), (-2.9, -2.31), (-2.2, -1.4), role="ground", r=0.02)
    if L >= 1:
        p.cube("railing", "house", "plate", (9.86, 9.92), (3.33, 4.45), (-2.6, 2.6), role="glazing", r=0.01)
        if L != 2: p.window("living-east", "house", "n", -3.4, -1.0, 1.55, 2.55, 12.0)
        p.cube("seat", "swing-seat", "oak", (4.4, 5.0), (0.46, 0.54), (-0.18, 0.18), r=0.02)
        p.cube("ropes", "swing-seat", "rope", (4.46, 4.5), (0.52, 2.97), (-0.02, 0.02), role="detail", r=0.01, again=(2, (0.44, 0.0, 0.0)))
        p.push("roof-guard", "house", "plate", "plan", band([(-6.0, 0, 11.94), (-7.94, 0, 11.94), (-7.94, 0, 3.0)], 0.03), 3.65, 4.3, role="glazing")
    for i, o in enumerate(EAST):
        if L == 3 or L and i != 5: p.window(f"east-window-{i + 1}", "house", "n", *o, 3.0, ink="glint" if i > 1 else "glass", least=least, again=(2, (2.2, 0, 0)) if i == 4 and L < 3 else None)
    for name, bone, z0, z1 in (("master", "house", -2.6, -1.3), ("master-b", "glazing-panel-west", -1.3, 0.0), ("master-c", "glazing-panel-east", 0.0, 1.3)): p.window(name, bone, "e", z0, z1, 3.35, 6.05, 7.5, draw=False, back=name != "master", glint=L >= 2 and name != "master", again=(2, (0, 0, 3.9)) if name == "master" else None)
    if L == 2: p.leave({"model": "*-glint handrail handrail-top pipe-foot rooflight roof-guard trough trough-water side-wall-* entrance-window", E_: "west-wall-paper handrail soil-drop bar terrace-wall-paper south-wall", F_: "hill-shade entrance-cool tread-? soil-drop slope-drop entrance-wall-paper", P_: "trough"})
    if L == 1: p.leave({"model": "*-glint trough trough-water side-wall-* roof-guard living-east railing east-window-3 entrance-window entrance-door path", E_: "terrace-wall bar south-wall soil-drop steps west-wall-paper west-window-3", F_: "hill-shade entrance-cool soil-drop slope-drop entrance-wall-paper *-glint loggia-cool railing bar-shade", P_: "trough"})
    if L == 0: p.leave({"model": "trough trough-water side-wall-* entrance-window entrance-door path bar-parapet west-window-5 terrace-wall", E_: "bar south-wall west-wall-paper west-window-5", F_: "entrance-wall-paper entrance-door entrance-window bar-shade steps ground-dash", P_: "terrace-wall"})
    p.tell(
        (("A sand ochre box over a green slope in watercolour: the first wash is pale yellow ochre, the ribs of the skin are upright strokes of the full pigment set down in an irregular rhythm and lifted where a window sits; seven small windows in full ultramarine, each at the height its room asks for, stand far apart; a sienna edge of shade under ten metres of cantilever; the day bar lies behind it with its blue panes, the pool is one ultramarine field at the lip of the terrace, and one crimson arc springs from the lawn to the tip.", "Ein sandockerfarbener Kasten über einem grünen Hang in Aquarell: Die erste Lavierung ist heller gelber Ocker, die Rippen der Haut sind aufrechte Striche in vollem Pigment, in unregelmässigem Rhythmus gesetzt und abgehoben, wo ein Fenster sitzt; sieben kleine Fenster in vollem Ultramarin stehen weit auseinander, jedes auf der Höhe, die sein Raum verlangt; ein Schattenrand in Siena unter zehn Metern Auskragung; der Tagesriegel liegt dahinter mit seinen blauen Scheiben, der Pool ist ein Ultramarinfeld an der Kante der Terrasse, und ein karminroter Bogen springt vom Rasen zur Spitze."),
         ("The same box with a wider brush: half as many upright strokes, the seven chosen windows not under 0.6 m, one reflection in each pair of large panes, the shade under the cantilever, pool and crimson arc.", "Derselbe Kasten mit breiterem Pinsel: halb so viele aufrechte Striche, die sieben gewählten Fenster nicht unter 0,6 m, eine Spiegelung je Paar grosser Scheiben, der Schatten unter der Auskragung, Pool und karminroter Bogen."),
         ("One ochre wash for the box, one for the bar, the windows as blue touches at their places, the sienna shade under the flight, the slope, the pool, the crimson arc.", "Eine Ockerlavierung für den Kasten, eine für den Riegel, die Fenster als blaue Tupfer an ihren Orten, der Schatten in Siena unter dem Flug, der Hang, der Pool, der karminrote Bogen."),
         ("An ochre blot flying out over a green slope, four blue touches in its side, its shade, and the crimson arc under the tip.", "Ein Ockerfleck, der über einen grünen Hang hinausfliegt, vier blaue Tupfer in seiner Seite, sein Schatten und der karminrote Bogen unter der Spitze.")),
        (("The slope is one wedge cut open for the terrace; the box and the bar are ochre cores with a pale skin plate on every wall, in which the grooves between the ribs are cut as upright slots; the box ends in an open loggia frame with its glass set back; the red pipe is one smooth arc.", "Der Hang ist ein Keil, für die Terrasse aufgeschnitten; Kasten und Riegel sind Ockerkerne mit einer hellen Hautplatte an jeder Wand, in die die Rillen zwischen den Rippen als aufrechte Schlitze geschnitten sind; der Kasten endet in einem offenen Loggiarahmen mit zurückgesetzter Verglasung; das rote Rohr ist ein glatter Bogen."),
         ("The same wedge, cores and skin plates with fewer and wider slots, the loggia frame, pool, steps and arc.", "Derselbe Keil, dieselben Kerne und Hautplatten mit weniger und breiteren Schlitzen, der Loggiarahmen, Pool, Treppe und Bogen."),
         ("Smooth ochre blocks on the cut slope, the loggia frame, the panes at their places, the pool and the arc.", "Glatte Ockerblöcke auf dem aufgeschnittenen Hang, der Loggiarahmen, die Scheiben an ihren Orten, der Pool und der Bogen."),
         ("Box and bar on the slope, the open tip, the largest panes, the pool and the arc.", "Kasten und Riegel auf dem Hang, die offene Spitze, die grössten Scheiben, der Pool und der Bogen.")),
        (f"Site block 25 x 22.6 m falling 25 %; box 18 x 6 m from 2.95 to 6.65 m with 10 m of cantilever, bar 8 x 9 m to 3.7 m, terrace at 0.0 m; bridge windows 0.4 to 0.6 m; pipe painted {2 * r:.2f} m thick; edges sway by 1 to 2 % of the form.", f"Geländeblock 25 x 22,6 m mit 25 % Gefälle; Kasten 18 x 6 m von 2,95 bis 6,65 m mit 10 m Auskragung, Riegel 8 x 9 m bis 3,7 m, Terrasse auf 0,0 m; Brückenfenster 0,4 bis 0,6 m; Rohr {f'{2 * r:.2f}'.replace('.', ',')} m dick gemalt; Kanten schwanken um 1 bis 2 % der Form."),
        (("Furniture and interior, window frames, gravel strip, bolts and plates of the pipe, steps inside the pool.", "Möbel und Innenausbau, Fensterrahmen, Kiesstreifen, Schrauben und Platten des Rohrs, Stufen im Pool."),
         ("As 1:50, and the coping line, the light of the roof, most treads.", "Wie 1:50, dazu die Linie der Abdeckung, das Licht des Dachs, die meisten Stufen."),
         ("As 1:100, and the grooves, the rooflight, the handrail, the contour, all treads of the drawing.", "Wie 1:100, dazu die Rillen, das Oberlicht, der Handlauf, die Höhenlinie, alle Stufen der Zeichnung."),
         ("As 1:200, and every second bridge window, the swing, the railings, the path, the light of the water.", "Wie 1:200, dazu jedes zweite Brückenfenster, die Schaukel, die Brüstungen, der Weg, das Licht des Wassers.")),
        NOTES, marks=("The ribs are read by the grooves between them: upright strokes " + ("0.08 to 0.15" if L == 3 else "0.17 to 0.24") + " m wide at irregular steps from foot to top.", "Die Rippen liest man an den Rillen dazwischen: aufrechte Striche von " + ("0,08 bis 0,15" if L == 3 else "0,17 bis 0,24") + " m Breite in unregelmässigen Schritten vom Fuss bis oben."))


if __name__ == "__main__":
    for scale in sys.argv[1:] or ["50", "100", "200", "500"]:
        paint(int(scale))
