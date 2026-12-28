"""🎨 Garden veranda house in aquarell: a reed green L on a flat lawn, rhombi laid on its walls with a loaded brush, the bar reaching out over the grass with three chosen windows and a loggia, a larch veranda in two steps in the inner corner and one yellow pipe that rises beside the tip and runs round the roof terrace."""
import sys
from h_kit import *

PALETTE = {
    "skin": ("skin", "sap-green-pale", 0.75), "mark": ("skin", "sap-green", 0.5), "shade": ("skin", "sap-green", 0.55), "cool": ("concrete", "shadow-blue", 0.7),
    "stone": ("concrete", "neutral-tint-pale", 0.7), "rim": ("coping", "paper", 0.95), "roof": ("roof-finish", "neutral-tint-pale", 0.8), "terrace": ("paving", "yellow-ochre-pale", 0.92),
    "glass": ("glass", "ultramarine-pale", 0.75), "glint": ("glass", "ultramarine", 0.5), "plate": ("rail-glass", "ultramarine-pale", 0.9),
    "larch": ("larch", "burnt-sienna-pale", 0.75), "larch-d": ("larch", "burnt-sienna", 0.5), "pipe": ("pipe-steel", "yellow-ochre", 0.6),
    "lawn": ("lawn", "sap-green-pale", 0.8), "lawn-d": ("lawn", "sap-green", 0.55), "soil": ("soil", "burnt-sienna-pale", 0.7), "soil-d": ("soil", "sepia", 0.3),
    "paving": ("paving", "paper", 0.92), "steel": ("unit-steel", "neutral-tint", 0.45),
    "room": ("gypsum", "sepia", 0.35), "floor": ("screed", "yellow-ochre-pale", 0.8),
}
NOTES = ("Painted by hand for the aquarell style on the rig of the garden veranda house; the realistic model was only read for the site block, the levels, the outlines of bar, wing, cantilever and veranda, the chosen windows, the stair to the roof terrace and the course of the yellow pipe.",
         "Von Hand für den Aquarell-Stil auf dem Rig des Gartenhauses mit Veranda gemalt; das realistische Modell wurde nur für den Geländeblock, die Höhen, die Umrisse von Riegel, Flügel, Auskragung und Veranda, die gewählten Fenster, die Treppe zur Dachterrasse und den Verlauf des gelben Rohrs gelesen.")
SOUTH_WING, SOUTH_BAR = [(-6.55, -3.95, 1.0, 3.4)], [(-2.0, 3.5, 1.0, 3.4), (5.95, 6.55, 2.2, 2.6), (8.2, 8.8, 1.6, 2.2)]
EAST_WING = [(-8.6, -7.0, 1.0, 3.4), (-5.05, -3.05, 1.0, 3.4), (-2.05, -1.05, 1.0, 3.4), (-0.05, 1.95, 1.0, 3.4)]
NORTH = [(-8.2, -6.8, 1.8, 3.4), (-5.3, -4.2, 1.0, 3.4), (-4.2, -3.7, 1.0, 3.4), (6.95, 7.55, 1.6, 2.2)]
WEST = [(-7.2, -6.4, 2.2, 3.4), (-4.2, -3.4, 2.2, 3.4), (-3.0, -1.6, 1.8, 3.4), (0.0, 1.4, 1.8, 3.4), (3.8, 4.6, 2.2, 3.4), (6.5, 7.9, 1.8, 3.4)]


def rhombi(a0, a1, y0, y1, openings, L, bare=()):
    """♦️ Rhombi of one wall in offset rows, whole figures only, never on an opening; `bare` names (row, place) pairs left out by hand where the light eats the pigment."""
    w, h, dx, dy = (0.42, 0.74, 0.76, 0.56) if L == 3 else (0.56, 0.94, 1.0, 0.7)
    nudge = (0.02, -0.03, 0.01, 0.03, -0.02)
    rows = int((y1 - y0 - h) / dy + 1e-6) + 1
    foot = y0 + (y1 - y0 - h - (rows - 1) * dy) / 2 + h / 2
    out = []
    for r_ in range(rows):
        odd = r_ % 2
        n_ = int((a1 - a0 - w) / dx + 1e-6) + 1
        first = (a0 + a1) / 2 - (n_ - 1) * dx / 2 + odd * dx / 2
        for i in range(n_ - odd):
            if (r_, i) in bare: continue
            x, y = first + i * dx + nudge[(r_ + 2 * i) % 5] * w, foot + r_ * dy
            if any(x + w / 2 + 0.05 > o[0] and x - w / 2 - 0.05 < o[1] and y + h / 2 + 0.05 > o[2] and y - h / 2 - 0.05 < o[3] for o in openings): continue
            k = 1 + nudge[(3 * r_ + i) % 5]
            out.append([(x - w / 2 * k, y + 0.02 * h), (x, y - h / 2), (x + w / 2, y - 0.01 * h), (x + 0.02 * w, y + h / 2 * k)])
    return out


def paint(scale):
    """🖌️ One scale of the house."""
    p = House("garden-veranda-house", scale, PALETTE)
    L = p.level
    p.brush = True
    g = (6, 2.6, 1.6, 1)[L]
    b = 0.012 * g
    hatch = "granulation" if L >= 2 else None
    least = (1.2, 0.8, 0.6, 0.0)[L]
    lap = 0.3 if L == 0 else 0.0

    p.lay(E_, "soil", "site", "soil", -17, -1.3, 17, 0, 30, sway=((0.02, -0.02, 0.015), (0.03, -0.02), (-0.04, 0.03, -0.03), (0.03, -0.02)), hatch=hatch)
    p.touch(E_, "lawn", "site", "lawn-d", [(-17, 0.0, K), (-6, b), (5, -b / 2), (17, 0.0, K), (17, -0.15 - b, K), (3, -0.17 - 2 * b), (-9, -0.14 - b), (-17, -0.16 - b, K)], 30.1)
    if L >= 1: p.touch(E_, "soil-drop", "site", "soil-d", [(10.5, -1.27), (17, -1.27, K), (17, -0.7), (14.8, -0.95), (12.6, -1.15)], 30.2)
    p.lay(E_, "guard-north", "house", "skin", 2.37, 4.25, 9.5, 5.3, -8.5)
    if L >= 2: p.lay(E_, "guard-post", "house", "skin", 0.8, 4.25, 1.31, 5.3, -8.5)
    p.form(E_, "bar", "house", "skin", [(-3.0, 0.49, K), (-3.0, 4.65, K), (-1.1, 4.65 + b), (0.8, 4.65, K), (0.8, 4.3, K), (2.6, 4.3 + b), (4.5, 4.3, K), (4.5, 0.49 - b, K), (4.5, 0.0, K), (-3.0, 0.0, K)], -2.41, cover=True)
    p.lay(E_, "tip", "cantilever", "skin", 4.5, 0.49, 9.5, 4.3, -2.4, cover=L >= 1)
    if L >= 1: p.lay(E_, "rail-plate", "cantilever", "plate", 1.3, 4.32, 9.0, 5.05, -2.6, role="glazing")
    if L >= 2:
        p.facade("skin-bar-south", "house", "skin", "s", 2.4, [(-3.0, 0.49), (4.5, 0.49), (4.5, 4.3), (0.8, 4.3), (0.8, 4.65), (-3.0, 4.65)], (), rhombi(-2.95, 4.5, 1.0, 4.3, SOUTH_BAR, L) if L == 3 else [[(x - 0.27, y), (x, y - 0.47), (x + 0.28, y), (x, y + 0.46)] for x, y in ((-2.5, 1.7), (-2.47, 2.95), (4.02, 1.5), (3.98, 2.75))])
        p.facade("skin-tip-south", "cantilever", "skin", "s", 2.4, box2(4.5, 0.49, 9.5, 4.3), (), rhombi(4.5, 9.45, 0.5, 4.3, SOUTH_BAR, L, bare=((6, 0), (5, 0), (5, 1)) if L == 3 else ()))
    p.window("bar-glass", "house", "s", -2.0, 0.75, 1.0, 3.4, 2.4, back=1, glint=L >= 1)
    p.window("slide-glass", "slider", "s", 0.75, 3.5, 1.0, 3.4, 2.4, glint=L >= 2)
    if L >= 2: p.line(E_, "mullion", "house", [(0.75, 1.0), (0.76, 2.2), (0.75, 3.4)], -2.3)
    p.window("lamp-window", "cantilever", "s", 5.95, 6.55, 2.2, 2.6, 2.4, ink="glint", least=least)
    p.window("bench-window", "cantilever", "s", 8.2, 8.8, 1.6, 2.2, 2.4, ink="glint", least=least)
    p.touch(E_, "shade-tip", "cantilever", "shade", [(4.55, 0.51, K), (9.47, 0.51, K), (9.47, 4.2, K), (9.2, 3.9), (9.12, 2.0), (9.05, 1.0), (7.2, 0.72), (4.6, 0.66, K)] if L else [(4.55, 0.55, K), (9.4, 0.55, K), (9.4, 4.1, K), (8.95, 3.7), (8.8, 1.4), (4.6, 1.0, K)], -2.35)
    if L >= 2: p.touch(E_, "cool-under", "house", "cool", [(4.5, 0.02, K), (4.5, 0.47, K), (6.4, 0.47), (5.2, 0.2)], -2.34)
    if L >= 1:
        p.lay(E_, "deck", "site", "larch", -3.0, 0.49, 4.5, 0.98, 0.6, cover=True)
        p.lay(E_, "tier", "site", "larch-d", 0.0, 0.0, 5.4, 0.49, 1.5, cover=True)
        p.lay(E_, "deck-wing", "site", "larch", -3.0, 0.49, 0.0, 0.98, 10.0, cover=True)
        p.lay(E_, "tier-wing", "site", "larch-d", -3.0, 0.0, 0.9, 0.49, 10.9, cover=True)
        for i, (x0, y0) in enumerate(((4.5, 0.49), (5.4, 0.0))): p.form(E_, f"steps-east-{i + 1}", "site", "larch", [(x0, y0, K), (x0, y0 + 0.33, K), (x0 + 0.3, y0 + 0.33, K), (x0 + 0.3, y0 + 0.165, K), (x0 + 0.6, y0 + 0.165, K), (x0 + 0.6, y0, K)], 1.4, curve=False)
        if L >= 2:
            for i, y in enumerate((0.0, 0.49)): p.lay(E_, f"steps-south-{i + 1}", "site", "larch", -2.4, y, -0.6, y + 0.33, 11.5 - i, role="body")
    else:
        p.form(E_, "deck", "site", "larch", [(-3.0, 0.0, K), (-3.02, 0.98, K), (0.8, 0.98 + b), (4.5, 0.98, K), (6.0, 0.0, K)], 0.6, cover=True)
    if L == 3:
        for i, y in enumerate((0.165, 0.655)): p.line(E_, f"tread-south-{i + 1}", "site", [(-2.36, y), (-1.5, y + 0.008), (-0.64, y)], 11.52)
    p.lay(E_, "wing", "house", "skin", -9.5, 0.49, -3.0, 4.65, 10, cover=True)
    p.lay(E_, "wing-foot", "house", "stone", -9.5, 0.0, -3.0, 0.49, 10, role="texture")
    if L >= 2: p.facade("skin-wing-south", "house", "skin", "s", -10.0, box2(-9.5, 0.49, -3.0, 4.65), (), rhombi(-9.45, -3.05, 0.55, 4.6, SOUTH_WING, L, bare=((6, 0), (6, 1), (5, 0)) if L == 3 else ((3, 0),)))
    p.window("wing-glass", "house", "s", -6.55, -3.95, 1.0, 3.4, -10.0, glint=L >= 1)
    if L >= 1: p.touch(E_, "wing-shade", "house", "shade", [(-3.3, 0.52, K), (-3.02, 0.52, K), (-3.02, 4.6, K), (-3.26, 4.45), (-3.34, 2.4)], 10.06)
    if L == 3:
        p.lay(E_, "heat-pump", "site", "steel", -10.05, 0.0, -9.6, 1.05, -3.15, role="texture")
        p.line(E_, "wing-coping", "house", [(-9.48, 4.52), (-6.0, 4.53), (-3.02, 4.52)], 10.05)
        p.line(E_, "blade-a", "site", [(-13.4, 0.0), (-13.32, 0.12)], 30.3)
        p.line(E_, "blade-b", "site", [(12.0, 0.0), (12.08, 0.13)], 30.3)
    p.cast(E_, "ground-dash", "site", [(4.6, 0.0), (7.0, b), (10.4, 0.0), (9.9, -0.05 - 2 * b), (5.5, -0.05 - 2 * b)])

    p.lay(F_, "soil", "site", "soil", -16, -1.3, 16, 0, 30, sway=((0.02, -0.02, 0.015), (0.03, -0.02), (-0.04, 0.03, -0.03), (0.03, -0.02)), hatch=hatch)
    p.touch(F_, "lawn", "site", "lawn-d", [(-16, 0.0, K), (-3, b), (6, -b / 2), (16, 0.0, K), (16, -0.15 - b, K), (2, -0.17 - 2 * b), (-16, -0.15 - b, K)], 30.1)
    p.lay(F_, "wing-east", "house", "skin", -10.0, 0.49, 2.4, 4.65, -3.0)
    if L >= 2: p.facade("skin-wing-east", "house", "skin", "e", -3.0, box2(-9.95, 0.49, 2.45, 4.65), (), rhombi(-9.95, 2.35, 1.0, 4.6, EAST_WING, L, bare=((5, 0), (5, 1), (4, 0))) if L == 3 else [[(z - 0.27, y), (z, y - 0.46), (z + 0.28, y), (z, y + 0.45)] for z, y in ((-9.3, 1.75), (-9.27, 2.95), (-6.35, 1.7), (-5.72, 2.35), (-6.38, 3.0), (-2.55, 1.75), (-2.52, 2.9), (-0.56, 1.8), (-0.53, 2.95), (-7.5, 4.02), (-6.4, 4.05), (-5.3, 4.02), (-4.2, 4.04), (-3.1, 4.0), (-2.0, 4.03), (-0.9, 4.02), (0.2, 4.04), (1.3, 4.01))])
    p.window("wing-glass-a", "house", "e", -8.6, -7.0, 1.0, 3.4, -3.0)
    p.window("wing-glass-b", "house", "e", -5.05, -3.05, 1.0, 3.4, -3.0, glint=L >= 2, again=(2, (0, 0, 5.0)) if L < 3 else None)
    if L >= 1: p.window("wing-door", "house", "e", -2.05, -1.05, 1.0, 3.4, -3.0, ink="glint" if L < 2 else "glass", glint=L == 3)
    p.window("wing-glass-c", "house", "e", -0.05, 1.95, 1.0, 3.4, -3.0, glint=L >= 2, model=L == 3)
    p.lay(F_, "podium", "site", "stone", 8.9, 0.0, 10.3, 0.98, -3.6)
    p.form(F_, "entrance-steps", "site", "stone", [(10.3, 0.0, K)] + [(z, y, K) for k in range(5) for z, y in ((11.8 - 0.3 * k, 0.164 * k), (11.8 - 0.3 * k, 0.164 * (k + 1)))] + [(10.3, 0.82, K)] if L >= 2 else [(10.3, 0.0, K), (10.3, 0.98, K), (11.8, 0.0, K)], -3.6, curve=False)
    if L >= 2: p.lay(F_, "canopy", "house", "stone", 8.9, 3.46, 10.3, 3.6, -3.5)
    p.lay(F_, "roof-stair", "house", "stone", 8.9, 0.98, 9.9, 4.15, -3.4)
    if L >= 1: p.lay(F_, "stair-guard", "house", "plate", 8.9, 4.15, 9.92, 5.12, -3.4, role="glazing")
    if L >= 1:
        p.lay(F_, "deck", "site", "larch", -10.0, 0.49, 2.4, 0.98, 0.0, cover=True)
        p.lay(F_, "tier", "site", "larch-d", -10.9, 0.0, 2.4, 0.49, 0.9, cover=True)
        for i, (z0, y0) in enumerate(((-10.0, 0.49), (-10.9, 0.0))): p.form(F_, f"steps-south-{i + 1}", "site", "larch", [(z0, y0, K), (z0, y0 + 0.33, K), (z0 - 0.3, y0 + 0.33, K), (z0 - 0.3, y0 + 0.165, K), (z0 - 0.6, y0 + 0.165, K), (z0 - 0.6, y0, K)], 0.95, curve=False)
        if L >= 2:
            for i, (x, y) in enumerate(((6.0, 0.0), (5.1, 0.49))): p.lay(F_, f"steps-east-{i + 1}", "site", "larch", 0.0, y, 1.8, y + 0.33, x)
    else:
        p.form(F_, "deck", "site", "larch", [(-11.5, 0.0, K), (-10.0, 0.98, K), (-4.0, 0.98 + b), (2.4, 0.98, K), (2.4, 0.0, K)], 0.9, cover=True)
    p.lay(F_, "bar-foot", "house", "cool", 2.4, 0.0, 8.9, 0.49, 4.5, role="texture")
    p.form(F_, "tip", "cantilever", "skin", [(2.4, 0.49, K), (2.4, 4.3, K), (5.5, 4.3 + b), (8.5, 4.3, K), (8.5, 5.3, K), (8.9, 5.3, K), (8.9 + b, 3.0), (8.9, 0.49, K), (5.6, 0.49 - b)], 9.5, cover=True)
    p.window("front-glass-a", "cantilever", "e", 2.8, 4.7, 1.0, 3.7, 9.53, model=False)
    p.window("front-glass-b", "loggia-slider", "e", 4.7, 6.6, 1.0, 3.7, 9.52, glint=L >= 2, model=False)
    p.window("front-glass-c", "cantilever", "e", 6.6, 8.5, 1.0, 3.7, 9.53, glint=L >= 1, model=False)
    if L >= 1:
        p.touch(F_, "loggia-cool", "cantilever", "glint", [(2.82, 3.68, K), (8.48, 3.68, K), (8.48, 3.3), (5.9, 3.38), (3.3, 3.25), (3.08, 2.2), (2.82, 2.1, K)], 9.6)
        p.lay(F_, "railing", "cantilever", "plate", 2.8, 1.0, 8.5, 2.1, 9.61, role="body" if L >= 2 else "glazing")
        p.lay(F_, "rail-plate", "cantilever", "plate", 2.9, 4.32, 8.5, 5.05, 9.3, role="glazing")
    p.touch(F_, "shade-tip", "cantilever", "shade", [(2.45, 0.51, K), (8.88, 0.51, K), (8.88, 5.2, K), (8.56, 5.1), (8.6, 2.4), (8.52, 0.84), (5.4, 0.72), (2.5, 0.7, K)], 9.62)
    if L == 3:
        p.line(F_, "mullion-a", "cantilever", [(4.7, 2.12), (4.71, 2.9), (4.7, 3.7)], 9.65)
        p.line(F_, "mullion-b", "cantilever", [(6.6, 2.12), (6.61, 2.9), (6.6, 3.7)], 9.65)
        p.line(F_, "wing-coping", "house", [(-9.95, 4.52), (-4.0, 4.532), (2.3, 4.52)], -2.9)
    p.cast(F_, "ground-dash", "site", [(2.6, 0.0), (5.5, b), (9.6, 0.0), (9.2, -0.05 - 2 * b), (4.0, -0.05 - 2 * b)])

    p.lay(P_, "lawn", "site", "lawn", -17, -16, 17, 16, 0, sway=((0.03, -0.03, 0.02), (-0.03, 0.03), (0.03, -0.03, 0.03), (0.03, -0.02)))
    p.touch(P_, "lawn-drop", "site", "lawn-d", [(1, -15.9, K), (16.9, -15.9, K), (16.9, -4, K), (14.2, -8.5), (9, -13.0)], 0.01)
    if L >= 1: p.lay(P_, "path", "site", "paving", -5.6, 11.8, -3.6, 16, 0.02)
    if L >= 2:
        p.touch(P_, "lawn-west", "site", "lawn-d", [(-16.2, -6.0), (-13.4, -3.2), (-12.0, -6.8), (-14.0, -9.5)], 0.01)
        p.touch(P_, "lawn-north", "site", "lawn-d", [(11.5, 12.2), (13.5, 14.4), (15.4, 12.0), (13.0, 10.2)], 0.01)
    p.lay(P_, "podium", "site", "stone", -5.6, 8.9, -3.6, 11.8, 0.98)
    for i, z in enumerate((10.6, 10.9, 11.2, 11.5) if L == 3 else (10.8, 11.3) if L == 2 else ()): p.line(P_, f"podium-tread-{i + 1}", "site", [(-5.55, z), (-4.6, z + 0.008), (-3.65, z)], 0.99)
    p.cast(P_, "ground-pool", "site", [(9.5, 8.9, K), (10.9, 7.5), (10.9, 1.0), (6.3, 1.0), (6.3, -2.6), (1.9, -2.6), (1.9, -12.2), (-8.1, -11.6), (-9.5, -10.0, K), (-3.0, -10.0, K), (-3.0, 2.4, K), (9.5, 2.4, K)])
    if L == 3: p.lay(P_, "heat-pump", "site", "steel", -10.05, 3.15, -9.6, 4.25, 1.05, role="texture")
    if L >= 1: p.form(P_, "tier", "site", "larch-d", [(-3.0, -10.9, K), (0.9, -10.9, K), (0.9 + b, -6.0), (0.9, -1.5, K), (5.4, -1.5, K), (5.4, 2.4, K), (4.5, 2.4, K), (4.5, -0.6, K), (0.0, -0.6, K), (0.0, -10.0, K), (-3.0, -10.0, K)], 0.49)
    p.form(P_, "deck", "site", "larch", [(-3.0, -10.0, K), (-1.5, -10.0 - b), (0.0, -10.0, K), (0.0 + b, -5.4), (0.0, -0.6, K), (2.2, -0.6 - b), (4.5, -0.6, K), (4.5, 2.4, K), (-3.0, 2.4, K)], 0.98)
    if L >= 1:
        p.touch(P_, "deck-shade", "site", "larch-d", [(-3.0, 2.4, K), (4.5, 2.4, K), (4.48, 1.95), (1.0, 1.85), (-2.35, 1.75), (-2.45, -3.0), (-2.5, -9.95), (-3.0, -10.0, K)], 0.99)
        p.lay(P_, "steps-east", "site", "larch", 5.4, 0.0, 6.0, 1.8, 0.5)
        p.lay(P_, "steps-south", "site", "larch", -2.4, -11.5, -0.6, -10.9, 0.5)
    for i, z in enumerate((-0.2, 0.3, 0.8, 1.3) if L == 3 else (0.4,) if L == 2 else ()): p.line(P_, f"board-bar-{i + 1}", "site", [(0.1, z), (2.2, z + 0.008), (4.45, z)], 1.0)
    for i, x in enumerate((-2.0, -1.5, -1.0, -0.5) if L == 3 else (-1.6, -0.8) if L == 2 else ()): p.line(P_, f"board-wing-{i + 1}", "site", [(x, -9.95), (x + 0.008, -5.0), (x, 1.6 if L == 3 else -0.7)], 1.0)
    p.form(P_, "house", "house", "rim", [(-9.5, -10.0, K), (-6.2, -10.0 - b), (-3.0, -10.0, K), (-3.0 + b, -4.0), (-3.0, 2.4, K), (0.7, 2.4 - b), (4.5, 2.4, K), (4.5, 8.9, K), (-2.5, 8.9 + b), (-9.5, 8.9, K), (-9.5 - b, 0.0)], 4.65)
    p.form(P_, "roof", "house", "roof", [(-9.1, -9.6, K), (-3.4, -9.6, K), (-3.4, 2.8, K), (0.8, 2.8, K), (0.8, 8.5, K), (-9.1, 8.5, K)], 4.66, role="glazing")
    if L >= 1: p.touch(P_, "roof-shade", "house", "cool", [(-5.6, -9.55), (-3.45, -9.55, K), (-3.45, 2.75, K), (0.75, 2.85, K), (0.75, 7.0), (0.1, 4.4), (-1.5, 3.7), (-3.9, 3.5), (-4.3, -2.0), (-4.7, -7.0)], 4.68)
    if L == 3: p.form(P_, "roof-light", "house", "rim", [(-8.5, 5.6), (-7.2, 7.9), (-4.0, 8.0), (-5.1, 6.2), (-7.2, 5.3)], 4.7, role="glazing")
    p.lay(P_, "tip", "cantilever", "rim", 4.5, 2.4, 9.5, 8.9, 4.3)
    p.form(P_, "terrace", "cantilever", "terrace", [(1.2, 8.5, K), (1.2, 4.2), (1.65, 3.2), (2.6, 2.8), (7.7, 2.8), (8.65, 3.2), (9.1, 4.2), (9.1, 8.5, K)], 4.69, role="glazing")
    if L >= 1: p.touch(P_, "terrace-shade", "cantilever", "cool", [(6.1, 2.95), (8.2, 3.1), (9.0, 4.2), (9.05, 7.2), (8.5, 5.2), (7.5, 3.9)], 4.7)
    p.lay(P_, "roof-stair", "house", "stone", -3.6, 8.9, 2.38, 9.92, 4.15)
    if L >= 2: p.lay(P_, "canopy", "house", "stone", -5.7, 8.9, -3.62, 10.3, 3.6)
    for i, x in enumerate((-3.0, -2.4, -1.8, -1.2, -0.6, 0.0, 0.6, 1.2) if L == 3 else (-2.6, -1.3, 0.0, 1.3) if L == 2 else ()): p.line(P_, f"stair-tread-{i + 1}", "house", [(x, 8.95), (x + 0.006, 9.4), (x, 9.85)], 5.16)
    r = (0.12, 0.1, 0.09, 0.085)[L]
    p.pipe("pipe", "cantilever", "pipe", bent([(9.3, 0.0, 10.1), (9.3, 5.15, 10.1), (9.3, 5.15, 2.6), (1.0, 5.15, 2.6), (1.0, 5.15, 8.5)], 1.6, r, (4, 6, 8, 10)[L]))

    p.cube("soil", "site", "soil", (-17, 17), (-1.3, -0.15), (-16, 16), role="ground")
    p.cube("lawn", "site", "lawn", (-17, 17), (-0.15, 0), (-16, 16), role="ground", r=0.03)
    if L >= 1: p.cube("path", "site", "paving", (-5.6, -3.6), (-0.1, 0.02), (11.8, 15.95), role="ground", r=0.01)
    outline = [(-9.5, -10.0), (-3.0, -10.0), (-3.0, 2.4), (4.5, 2.4), (4.5, 8.9), (-9.5, 8.9)]
    p.push("foot", "house", "stone", "plan", outline, -0.8, 0.49, soft_=0.05)
    t = 0.05 if L >= 2 else 0.0  # the skin plates of 1:50 and 1:100 stand on a core in the second pigment
    core, over = ("mark", 0.0) if L >= 2 else ("skin", 0.05)
    p.shell("walls", "house", core, [(-9.5 + t, -10.0 + t), (-3.0 - t, -10.0 + t), (-3.0 - t, 2.4 + t), (4.5, 2.4 + t), (4.5, 8.9 - t), (-9.5 + t, 8.9 - t)], (0.49, 4.35 if L >= 2 else 4.28), tops={2: 4.28}, open=(3,), room=(0.45, 4.22), deep=[1.2, 1.2, 1.2, 0.0, 1.2, 1.2], floor=1.0 if L >= 2 else None)
    p.push("parapet", "house", "rim" if t else "skin", "plan", [(-9.5 + t, -10.0 + t), (-3.0 - t, -10.0 + t), (-3.0 - t, 2.4 + t), (0.8, 2.4 + t), (0.8, 8.9 - t), (-9.5 + t, 8.9 - t)], 4.35 if L >= 2 else 4.28, 4.65, holes=([(-9.1, -9.6), (-3.4, -9.6), (-3.4, 2.8), (0.4, 2.8), (0.4, 8.5), (-9.1, 8.5)],))
    p.push("roof", "house", "roof", "plan", [(-9.12, -9.62), (-3.38, -9.62), (-3.38, 2.78), (0.42, 2.78), (0.42, 8.52), (-9.12, 8.52)], 4.3, 4.4, role="texture")
    p.shell("tip", "cantilever", core, box2(4.5, 2.4 + t, 9.5 - t, 8.9 - t), (0.49, 4.28), thick=0.4 - t, open=(1, 3))
    if L < 3: p.cube("tip-slabs", "cantilever", core, (4.5, 9.5 - t), (0.49, 1.0), (2.78, 8.52), r=0.0, again=(2, (0, 3.21, 0)))
    else:
        for name, y0, y1 in (("floor", 0.49, 1.0), ("ceiling", 3.7, 4.28)): p.cube("tip-slab-" + name, "cantilever", core, (4.5, 9.5 - t), (y0, y1), (2.78, 8.52), r=0.0)
    end = (7.0, 7.2, 7.3, 7.3)[L]
    p.push("tip-room", "cantilever", "room", "plan", [(4.5, 3.15), (end, 3.15), (end, 4.62), (7.5, 4.62), (7.5, 4.76), (end, 4.76), (end, 8.15), (4.5, 8.15)], 0.98, 3.72, role="detail")
    if L: p.cube("tip-floor", "cantilever", "floor", (4.5, 7.9), (0.94, 1.02), (2.78, 8.52), role="texture", r=0.0)
    if L >= 2: p.push("loggia-frame", "cantilever", "skin", "front", [(2.4 + t, 0.49), (8.9 - t, 0.49), (8.9 - t, 4.28), (2.4 + t, 4.28)], 9.45, 9.5, holes=(box2(2.8, 1.0, 8.5, 3.7),))
    p.cube("kerb", "cantilever", "rim" if t else "skin", (0.8, 9.5), (4.2, 4.3), (2.4 + t, 8.9 - t), r=0.0)
    p.push("terrace", "cantilever", "terrace", "plan", [(1.2, 8.5), (1.2, 4.2), (1.65, 3.2), (2.6, 2.8), (7.7, 2.8), (8.65, 3.2), (9.1, 4.2), (9.1, 8.5)], 4.25, 4.34, role="texture", soft_=0.1)
    p.cube("guard-north", "cantilever", "skin", (2.37, 9.5), (4.25, 5.3), (8.5, 8.9))
    if L >= 1:
        p.cube("guard-post", "house", "skin", (0.8, 1.31), (4.25, 5.3), (8.5, 8.9))
        p.push("rail-plate", "cantilever", "plate", "plan", band(bent([(9.3, 0, 8.5), (9.3, 0, 2.6), (1.0, 0, 2.6), (1.0, 0, 8.5)], 1.6, 0.03, 6), 0.03), 4.3, 5.07, role="glazing")
        p.cube("railing", "cantilever", "plate", (9.27, 9.33), (0.98, 2.1), (2.8, 8.5), role="glazing", r=0.01)
    front = 7.95
    for name, bone, z0 in (("a", "cantilever", 2.8), ("b", "loggia-slider", 4.7), ("c", "cantilever", 6.6))[:3 if L == 3 else 2]: p.window("front-glass-" + name, bone, "e", z0 + 0.02, z0 + 1.88, 1.0, 3.7, front, draw=False, back=name != "b", glint=L == 3 and name == "c", again=(2, (0, 0, 3.8)) if name == "a" and L < 3 else None)
    p.window("door", "house", "n", -5.3, -4.2, 1.0, 3.4, 8.9, ink="larch-d", solid="body")
    p.window("chair-window", "cantilever", "n", 6.95, 7.55, 1.6, 2.2, 8.9, ink="glint", least=least)
    if L >= 1:
        p.window("study-window", "house", "n", -8.2, -6.8, 1.8, 3.4, 8.9)
        for i, o in enumerate(WEST): 
            if L == 3 or L == 2 and i not in (1, 4) or i in (2, 3, 5): p.window(f"west-window-{i + 1}", "house", "w", *(o if L != 2 or i != 2 else (-4.2, -1.6, 2.2, 3.4)), -9.5, again=(2, (0, 0, 6.5)) if i == 3 and L < 3 else None, model=L == 3 or i != 5)
    if L >= 2:
        p.window("door-light", "house", "n", -4.2, -3.7, 1.0, 3.4, 8.9)
        p.facade("skin-north", "house", "skin", "n", 8.9, [(-9.5, 0.49), (4.5, 0.49), (4.5, 4.3), (0.8, 4.3), (0.8, 4.65), (-9.5, 4.65)], (), rhombi(-9.45, 4.45, 1.0, 4.25, NORTH + [(-3.7, 2.5, 0.0, 5.0), (-5.7, -3.5, 3.3, 3.7)], L))
        p.facade("skin-tip-north", "cantilever", "skin", "n", 8.9, box2(4.5, 0.49, 9.5, 4.3), (), rhombi(4.55, 9.45, 0.5, 4.3, NORTH, L))
        p.facade("skin-west", "house", "skin", "w", -9.5, box2(-9.95, 0.49, 8.85, 4.65), (), rhombi(-9.95, 8.85, 0.55, 4.6, WEST, L))
        p.cube("canopy", "house", "stone", (-5.7, -3.5), (3.46, 3.6), (8.88, 10.3), r=0.02)
        p.cube("heat-pump", "site", "steel", (-10.05, -9.6), (0.0, 1.05), (3.15, 4.25))
        p.cube("pipe-foot", "site", "stone", (8.95, 9.65), (0.0, 0.05), (9.75, 10.45), r=0.01)
    p.push("deck", "site", "larch", "plan", [(-3.0, 2.42), (4.5, 2.42), (4.5, -0.6), (0.0, -0.6), (0.0, -10.0), (-3.0, -10.0)], 0.0, 0.98, soft_=0.04)
    if L >= 1:
        p.push("tier", "site", "larch-d", "plan", [(-3.0, -9.9), (-3.0, -10.9), (0.9, -10.9), (0.9, -1.5), (5.4, -1.5), (5.4, 2.4), (4.4, 2.4), (4.4, -0.5), (-0.1, -0.5), (-0.1, -9.9)], 0.0, 0.49, soft_=0.04)
        treads = [(4.45, 0.0), (6.0, 0.0), (6.0, 0.165), (5.7, 0.165), (5.7, 0.33), (5.4, 0.33), (5.4, 0.495), (5.1, 0.495), (5.1, 0.655), (4.8, 0.655), (4.8, 0.82), (4.45, 0.82)]
        p.push("steps-east", "site", "larch", "side", treads, 0.0, 1.8)
        p.push("steps-south", "site", "larch", "front", [(-5.5 - x, y) for x, y in treads], -2.4, -0.6)
    else:
        p.push("steps", "site", "larch-d", "plan", [(-3.0, -9.9), (-3.0, -11.5), (0.9, -11.5), (0.9, -1.5), (6.0, -1.5), (6.0, 2.4), (4.4, 2.4), (4.4, -0.5), (-0.1, -0.5), (-0.1, -9.9)], 0.0, 0.49, soft_=0.1)
    n = (0, 3, 5, 5)[L]
    p.push("podium", "site", "stone", "front", [(8.88, 0.0), (11.8, 0.0)] + ([(z, y) for k in range(n) for z, y in ((11.8 - 1.5 * k / n, 0.98 * (k + 1) / (n + 1)), (11.8 - 1.5 * (k + 1) / n, 0.98 * (k + 1) / (n + 1)))] if L else []) + [(10.3, 0.98), (8.88, 0.98)], -5.6, -3.6)
    p.push("roof-stair", "house", "stone", "side", [(-3.6, 0.0), (-3.3, 0.98), (1.5, 4.12), (2.36, 4.15), (2.36, 3.75), (1.6, 3.75), (-3.1, 0.6), (-3.1, 0.0)], 8.88, 9.9)
    p.push("stair-guard", "house", "plate", "side", [(-3.6, 0.98), (-3.3, 0.98), (1.55, 4.03), (2.38, 4.03), (2.38, 5.15), (1.16, 5.15), (-3.6, 2.16)], 9.88, 9.94 if L else 9.98, role="glazing")

    if L == 2: p.leave({"model": "*-glint canopy heat-pump pipe-foot guard-post door-light path stair-guard", E_: "soil-drop mullion cool-under guard-post bar-glass-glint steps-south-1", F_: "canopy wing-glass-b-glint wing-door steps-south-1 steps-east-1 stair-guard loggia-cool"})
    if L == 1: p.leave({"model": "*-glint path railing wing-door stair-guard", E_: "soil-drop steps-east-1 *-glint wing-shade", F_: "stair-guard wing-door steps-south-1 front-glass-c-glint loggia-cool roof-stair"})
    if L == 0: p.leave({"model": "stair-guard door chair-window wing-glass-a terrace", F_: "entrance-steps roof-stair bar-foot wing-glass-a"})
    p.tell(
        (("A reed green house in watercolour: the walls are one pale sap green wash inside a wavering pencil line, and on them the ornament stands as rows of rhombi, each one touch of the loaded brush, thinning out where the light falls; the bar runs out over the lawn on a cool blue shadow, with one low and one wide little window in full ultramarine; the veranda is burnt sienna in two tones for its two levels, the pipe one yellow ochre stroke that rises beside the tip and runs round the terrace.", "Ein schilfgrünes Haus in Aquarell: Die Wände sind eine helle saftgrüne Lavierung in einer schwankenden Bleistiftlinie, darauf steht das Ornament in Reihen von Rhomben, jeder ein Tupfer des vollen Pinsels, die sich im Licht lichten; der Riegel läuft auf einem kühlen blauen Schatten über den Rasen hinaus, mit einem tiefen und einem breiten kleinen Fenster in vollem Ultramarin; die Veranda ist gebrannte Siena in zwei Tönen für ihre zwei Stufen, das Rohr ein Strich gelber Ocker, der neben der Spitze aufsteigt und um die Terrasse läuft."),
         ("The same house with a wetter brush: one green wash per wall with a few large rhombi, the panes with one reflection where they are large, the two chosen windows of the bridge wall, the veranda in two tones, the yellow stroke.", "Dasselbe Haus mit nasserem Pinsel: eine grüne Lavierung je Wand mit wenigen grossen Rhomben, die Scheiben mit einer Spiegelung, wo sie gross sind, die zwei gewählten Fenster der Brückenwand, die Veranda in zwei Tönen, der gelbe Strich."),
         ("One pale green wash per mass: wing, bar and bridge, the large panes, two blue touches in the bridge wall, the sienna angle of the veranda, one shade under the tip, the yellow stroke.", "Eine hellgrüne Lavierung je Masse: Flügel, Riegel und Brücke, die grossen Scheiben, zwei blaue Tupfer in der Brückenwand, der Sienawinkel der Veranda, ein Schatten unter der Spitze, der gelbe Strich."),
         ("A pale green blot of an L that runs out over the lawn, its glass in a few blue touches, the sienna veranda in its corner and one yellow stroke round the roof terrace.", "Ein hellgrüner Fleck in L-Form, der über den Rasen hinausläuft, sein Glas in wenigen blauen Tupfern, die Veranda in Siena in seiner Ecke und ein gelber Strich um die Dachterrasse.")),
        (("Soft green blocks for wing and bar with their parapets, the cantilever a room block that ends in an open loggia frame with the glass front set back in it; one thin body of rhombi per wall; the veranda in two larch levels; the pipe one smooth body with three equal bends.", "Weiche grüne Blöcke für Flügel und Riegel mit ihren Attiken, die Auskragung ein Raumblock, der in einem offenen Loggiarahmen mit zurückgesetzter Glasfront endet; ein dünner Körper aus Rhomben je Wand; die Veranda in zwei Lärchenstufen; das Rohr ein glatter Körper mit drei gleichen Bögen."),
         ("The same blocks with fewer and larger rhombi, the open loggia frame, both veranda levels and the smooth pipe.", "Dieselben Blöcke mit weniger und grösseren Rhomben, dem offenen Loggiarahmen, beiden Verandastufen und dem glatten Rohr."),
         ("Smooth green blocks, the open loggia frame, the large panes, the veranda and the pipe.", "Glatte grüne Blöcke, der offene Loggiarahmen, die grossen Scheiben, die Veranda und das Rohr."),
         ("The green L with its open tip, the large panes, one stepped veranda body and the pipe.", "Das grüne L mit seiner offenen Spitze, die grossen Scheiben, ein gestufter Verandakörper und das Rohr.")),
        (f"Site block 34 x 32 m; floor at 1.0 m, walls to 4.65 m, bar 19 m long with 5 m of cantilever, parapet of the terrace at 4.3 m; loggia opening 5.7 x 2.7 m; pipe painted {2 * r:.2f} m thick with bends of 1.6 m radius; edges sway by 1 to 2 % of the form.", f"Geländeblock 34 x 32 m; Boden auf 1,0 m, Wände bis 4,65 m, Riegel 19 m lang mit 5 m Auskragung, Rand der Terrasse auf 4,3 m; Loggiaöffnung 5,7 x 2,7 m; Rohr {f'{2 * r:.2f}'.replace('.', ',')} m dick gemalt mit Bögen von 1,6 m Radius; Kanten schwanken um 1 bis 2 % der Form."),
        (("Furniture and interior, window frames, joists of the veranda, gravel strip, handrail of the roof stair, base plate and saddle of the pipe in the drawing.", "Möbel und Innenausbau, Fensterrahmen, Balken der Veranda, Kiesstreifen, Handlauf der Dachtreppe, Fussplatte und Sattel des Rohrs in der Zeichnung."),
         ("As 1:50, and the heat pump of the drawing, the paper light of the roof, the coping lines, most boards and treads.", "Wie 1:50, dazu die Wärmepumpe der Zeichnung, das Papierlicht des Dachs, die Linien der Abdeckung, die meisten Dielen und Stufen."),
         ("As 1:100, and the rhombi, the canopy, the small west windows, all boards and treads.", "Wie 1:100, dazu die Rhomben, das Vordach, die kleinen Westfenster, alle Dielen und Stufen."),
         ("As 1:200, and the glass plates of the railings, the west windows, the path, the door of the corridor, the reflections.", "Wie 1:200, dazu die Glasplatten der Brüstungen, die Westfenster, der Weg, die Tür des Flurs, die Spiegelungen.")),
        NOTES, marks=("The rhombus ornament is laid as " + ("offset rows of touches 0.42 x 0.74 m" if L == 3 else "a few touches 0.56 x 0.94 m") + ", whole figures only, none on an opening.", "Das Rhombenornament liegt als " + ("versetzte Reihen von Tupfern 0,42 x 0,74 m" if L == 3 else "wenige Tupfer 0,56 x 0,94 m") + ", nur ganze Figuren, keine auf einer Öffnung."))


if __name__ == "__main__":
    for scale in sys.argv[1:] or ["50", "100", "200", "500"]:
        paint(int(scale))
