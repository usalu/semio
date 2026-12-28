"""🎨 Courtyard pool house in aquarell: a U left almost bare paper, tall hexagons laid on its walls in the palest ochre, larch decks stepping down to an L of ultramarine water, one arm reaching over the pool end with its loggia, and one crimson stroke as the railing of the roof terrace that bows down on both sides of its gate."""
import sys
from h_kit import *

PALETTE = {
    "skin": ("skin", "paper", 0.95), "mark": ("skin", "yellow-ochre-pale", 0.8), "shade": ("skin", "neutral-tint-pale", 0.75), "foot": ("skin", "neutral-tint-pale", 0.7), "cool": ("concrete", "shadow-blue", 0.7), "deep": ("concrete", "neutral-tint", 0.45),
    "stone": ("concrete", "neutral-tint-pale", 0.7), "rim": ("aluminium", "paper", 0.95), "roof": ("roof-gravel", "neutral-tint-pale", 0.8), "paving": ("paving", "paper", 0.92),
    "glass": ("glass", "ultramarine-pale", 0.75), "glint": ("glass", "ultramarine", 0.5), "plate": ("safety-glass", "ultramarine-pale", 0.9),
    "larch": ("larch", "burnt-sienna-pale", 0.75), "larch-d": ("larch", "burnt-sienna", 0.5), "oak": ("oak", "burnt-sienna", 0.5), "pipe": ("magenta-steel", "alizarin", 0.6), "steel": ("appliance", "neutral-tint", 0.45),
    "lawn": ("lawn", "sap-green-pale", 0.8), "lawn-d": ("lawn", "sap-green", 0.55), "soil": ("soil", "burnt-sienna-pale", 0.7), "soil-d": ("soil", "sepia", 0.3), "water": ("water", "ultramarine", 0.6), "coping": ("stone", "paper", 0.9),
    "room": ("plaster", "sepia", 0.35), "floor": ("screed", "burnt-sienna-pale", 0.7),
}
NOTES = ("Painted by hand for the aquarell style on the rig of the courtyard pool house; the realistic model was only read for the site block, the levels, the outline of the U with its canopy and its cantilevered arm, the chosen windows, decks, pool, outer stair and the course of the magenta railing.",
         "Von Hand für den Aquarell-Stil auf dem Rig des Hofhauses mit Pool gemalt; das realistische Modell wurde nur für den Geländeblock, die Höhen, den Umriss des U mit seinem Vordach und seinem auskragenden Arm, die gewählten Fenster, Decks, Pool, Aussentreppe und den Verlauf des magentafarbenen Geländers gelesen.")
WEST = [(1.1, 2.7, 1.8, 3.3), (4.8, 6.4, 1.8, 3.3), (7.55, 8.95, 2.4, 3.3), (9.95, 11.35, 2.4, 3.3)]
NORTH = [(-7.15, -6.35, 0.9, 3.3), (-5.55, -2.75, 1.85, 3.3), (-0.55, 0.55, 0.9, 3.3), (1.95, 2.75, 2.4, 3.3), (4.35, 9.95, 1.85, 3.3)]
EAST = [(1.0, 3.0, 1.8, 3.3), (4.05, 6.65, 0.9, 3.3), (7.3, 9.1, 0.9, 3.3), (18.45, 19.05, 1.7, 2.3)]
COURT = [(8.0, 11.0, 0.9, 3.3), (12.5, 15.5, 0.9, 3.3)]
EYES = [(18.15, 18.75, 1.7, 2.3), (19.45, 19.85, 2.2, 2.8)]
END = [(-10.65, -6.85, 0.9, 3.3)]
hexagon = lambda x, y, w, h: [(x, y - h / 2), (x + w / 2, y - 0.26 * h), (x + 0.49 * w, y + 0.25 * h), (x + 0.02 * w, y + h / 2), (x - w / 2, y + 0.26 * h), (x - 0.49 * w, y - 0.25 * h)]


def paint(scale):
    """🖌️ One scale of the house."""
    p = House("courtyard-pool-house", scale, PALETTE)
    L = p.level
    p.brush = True
    g = (6, 2.6, 1.6, 1)[L]
    b = 0.012 * g
    hatch = "granulation" if L >= 2 else None
    least = (1.2, 0.8, 0.6, 0.0)[L]
    size, step = ((0.42, 0.76), (0.62, 0.68)) if L == 3 else ((0.62, 1.12), (0.92, 0.98))
    hexes = lambda a0, a1, y0, y1, o, bare=(): lattice(a0, a1, y0, y1, o, size, step, hexagon, bare, 0.06)

    p.lay(E_, "soil", "site", "soil", -7, -2.9, 26, 0, 30, sway=((0.02, -0.02, 0.015), (0.03, -0.02), (-0.04, 0.03, -0.03), (0.03, -0.02)), hatch=hatch)
    p.touch(E_, "lawn", "site", "lawn-d", [(-7, 0.0, K), (4, b), (15, -b / 2), (26, 0.0, K), (26, -0.15 - b, K), (13, -0.17 - 2 * b), (2, -0.14 - b), (-7, -0.16 - b, K)], 30.1)
    if L >= 1: p.touch(E_, "soil-drop", "site", "soil-d", [(18.0, -2.85), (25.9, -2.85, K), (25.9, -1.9), (23.6, -2.3), (21.0, -2.65)], 30.2)
    p.lay(E_, "arm-east", "house", "skin", 16.4, 0.34, 20.5, 4.45, -5.75)
    if L >= 1: p.touch(E_, "cool-under", "house", "cool", [(16.6, 0.02, K), (16.6, 0.33, K), (20.4, 0.33, K), (18.6, 0.12)], -5.7)
    for name, o in zip(("eye-a", "eye-b"), EYES): p.window(name, "house", "s", *o, 5.75, ink="glint", least=least)
    p.touch(E_, "arm-shade", "house", "shade", [(16.55, 0.37, K), (20.46, 0.37, K), (20.46, 4.4, K), (20.1, 4.0), (20.02, 1.4), (18.4, 0.85), (16.55, 0.8, K)], -5.66)
    if L >= 1: p.lay(E_, "guard", "house", "plate", 11.45, 4.46, 20.35, 5.3, -6.0, role="glazing")
    p.lay(E_, "arm-west", "house", "skin", 0, 0.34, 16.5, 4.45, 11.75, cover=True)
    p.lay(E_, "foot", "house", "foot", 0, 0, 16.5, 0.34, 11.74, role="texture")
    if L >= 2: p.facade("skin-west", "house", "skin", "s", -11.75, box2(0, 0.34, 16.5, 4.45), (), hexes(0.1, 16.2, 0.4, 4.1, WEST, ((4, 0), (4, 1), (3, 0)) if L == 3 else ((2, 0),)))
    for i, o in enumerate(WEST): p.window(f"west-{i + 1}", "house", "s", *o, -11.75, glint=L >= 2 and i < 2 or L == 3, again=(2, (3.7, 0, 0)) if i == 0 and L < 3 else (2, (2.4, 0, 0)) if i == 2 and L in (1, 2) else None, model=L == 3 or i in (0, 2) or i == 3 and L == 0)
    p.touch(E_, "west-shade", "house", "shade", [(15.6, 0.37, K), (16.47, 0.37, K), (16.47, 4.4, K), (16.1, 4.1), (15.98, 2.2)], 11.82)
    if L == 3: p.line(E_, "west-coping", "house", [(0.04, 4.32), (8.0, 4.33), (16.46, 4.32)], 11.83)
    p.form(E_, "entrance-steps", "site", "stone", [(0.0, 0.0, K)] + [q for k in range(5) for q in ((-2.7 + 0.3 * k, 0.18 * k, K), (-2.7 + 0.3 * k, 0.18 * (k + 1), K))] + [(0.0, 0.9, K)] if L >= 2 else [(0.0, 0.0, K), (-2.7, 0.0, K), (-1.5, 0.9, K), (0.0, 0.9, K)], 1.0, curve=False)
    if L >= 2: p.lay(E_, "canopy", "house", "skin", -1.6, 3.4, 0.0, 3.62, 1.2)
    if L == 3: p.lay(E_, "breakfast-steps", "site", "larch", 16.6, 0.0, 16.9, 0.05, -14, role="texture")
    p.cast(E_, "ground-dash", "site", [(16.4, 0.0), (18.4, b), (21.2, 0.0), (20.7, -0.05 - 2 * b), (17.0, -0.05 - 2 * b)])

    p.lay(F_, "soil", "site", "soil", -16.75, -2.9, 16.75, 0, 30, sway=((0.02, -0.02, 0.015), (0.03, -0.02), (-0.04, 0.03, -0.03), (0.03, -0.02)), hatch=hatch)
    p.touch(F_, "lawn", "site", "lawn-d", [(-16.75, 0.0, K), (-3, b), (6, -b / 2), (16.75, 0.0, K), (16.75, -0.15 - b, K), (2, -0.17 - 2 * b), (-16.75, -0.15 - b, K)], 30.1)
    p.lay(F_, "court-glass", "house", "glass", -5.75, 0.87, 5.75, 3.7, 7.5, role="glazing")
    if L >= 1: p.touch(F_, "court-deep", "house", "glint", [(-5.72, 3.7, K), (5.72, 3.7, K), (5.72, 3.0), (2.4, 3.2), (-2.6, 3.1), (-5.0, 2.7), (-5.72, 1.8, K)], 7.55)
    p.window("hall-slider", "hall-slider", "e", 0.0, 1.25, 0.9, 3.3, 7.5, glint=L >= 1)
    if L >= 2:
        for i, z in enumerate((-2.2, -1.2, 3.3)): p.line(F_, f"court-mullion-{i + 1}", "house", [(z, 0.9), (z + 0.01, 2.0), (z, 3.3)], 7.6)
    p.lay(F_, "canopy", "house", "skin", -5.75, 3.7, 5.75, 4.45, 9.5)
    p.lay(F_, "deck", "site", "larch", -5.75, 0.0, 5.75, 0.87, 9.6)
    for i, y in enumerate((0.17, 0.35, 0.52, 0.7) if L == 3 else (0.3, 0.6) if L == 2 else ()): p.line(F_, f"deck-step-{i + 1}", "site", [(-3.6, y), (0.0, y + 0.008), (3.6, y)], 9.7)
    if L >= 1: p.lay(F_, "deck-ends", "site", "larch-d", -5.75, 0.0, -3.75, 0.87, 16.4, role="texture")
    p.form(F_, "roof-stair", "house", "stone", [(11.25, 0.0, K), (11.25, 4.2, K), (12.25, 4.2, K), (12.25, 0.0, K)], 15.5)
    if L >= 1: p.lay(F_, "stair-guard", "house", "plate", 11.25, 4.2, 12.26, 5.25, 15.5, role="glazing")
    p.form(F_, "breakfast-deck", "site", "larch", [(11.25, 0.0, K), (11.25, 0.87, K), (13.87, 0.87, K)] + [q for k in range(4) for q in ((13.87 + 0.28 * k, 0.7 - 0.175 * k, K), (14.15 + 0.28 * k, 0.7 - 0.175 * k, K))] + [(14.99, 0.0, K)] if L >= 2 else [(11.25, 0.0, K), (11.25, 0.87, K), (13.87, 0.87, K), (14.99, 0.0, K)], 9.3, curve=False)
    p.lay(F_, "arm-west-end", "house", "skin", -11.75, 0.34, -5.75, 4.45, 16.5, cover=L >= 2)
    p.lay(F_, "foot-west", "house", "foot", -11.75, 0, -5.75, 0.34, 16.49, role="texture")
    if L >= 2: p.facade("skin-end", "house", "skin", "e", 16.5, box2(-11.7, 0.34, -5.8, 4.45), (), hexes(-11.7, -5.8, 0.4, 4.1, END))
    p.window("master-end", "house", "e", *END[0], 16.5, glint=L >= 1)
    p.touch(F_, "west-shade", "house", "shade", [(-6.2, 0.37, K), (-5.77, 0.37, K), (-5.77, 4.4, K), (-6.0, 4.1), (-6.1, 2.2)], 16.6)
    if L >= 1: p.lay(F_, "guard", "house", "plate", 5.9, 4.46, 11.1, 5.3, 20.3, role="glazing")
    p.lay(F_, "loggia", "house", "skin", 5.75, 0.34, 11.25, 4.45, 20.5, cover=True)
    p.window("loggia-glass", "house", "e", 6.05, 10.95, 0.9, 3.7, 20.51, model=False)
    p.window("loggia-slider", "loggia-slider", "e", 8.5, 10.95, 0.9, 3.7, 20.52, model=False, glint=L >= 1)
    if L >= 1:
        p.touch(F_, "loggia-cool", "house", "glint", [(6.07, 3.68, K), (10.93, 3.68, K), (10.93, 3.3), (8.6, 3.4), (6.6, 3.25), (6.3, 2.2), (6.07, 2.1, K)], 20.6)
        p.lay(F_, "railing", "house", "plate", 6.05, 0.9, 10.95, 2.0, 20.61, role="body" if L >= 2 else "glazing")
    p.touch(F_, "loggia-shade", "house", "shade", [(5.8, 0.36, K), (11.22, 0.36, K), (11.22, 4.4, K), (10.99, 4.1), (11.0, 2.0), (10.9, 0.66), (5.8, 0.6, K)], 20.62)
    if L >= 1: p.touch(F_, "loggia-under", "house", "cool", [(5.8, 0.02, K), (5.8, 0.33, K), (11.2, 0.33, K), (11.2, 0.02, K)], 20.4)
    if L == 3: p.line(F_, "end-coping", "house", [(-11.7, 4.32), (-8.0, 4.33), (-5.8, 4.32)], 16.62)
    p.cast(F_, "ground-dash", "site", [(5.2, 0.0), (8.5, b), (12.0, 0.0), (11.4, -0.05 - 2 * b), (6.4, -0.05 - 2 * b)])

    p.lay(P_, "lawn", "site", "lawn", -7, -16.75, 26, 16.75, 0, sway=((0.03, -0.03, 0.02), (-0.03, 0.03), (0.03, -0.03, 0.03), (0.03, -0.02)))
    p.touch(P_, "lawn-drop", "site", "lawn-d", [(13.0, -16.7, K), (25.9, -16.7, K), (25.9, -4.0, K), (24.3, -9.0), (20.4, -14.0)], 0.01)
    if L >= 2: p.touch(P_, "lawn-north", "site", "lawn-d", [(-6.2, 9.0), (-4.2, 13.6), (-2.6, 14.6), (-3.2, 10.6), (-4.8, 7.4)], 0.01)
    if L >= 1: p.lay(P_, "path", "site", "paving", -7, -1.0, 0, 1.0, 0.02)
    p.form(P_, "court", "site", "paving", [(7.5, -5.75, K), (16.5, -5.75, K), (16.5, -7.75, K), (21.0, -7.75, K), (21.0, 11.75, K), (16.5, 11.75, K), (16.5, 5.75, K), (7.5, 5.75, K)], 0.02)
    p.lay(P_, "entrance-steps", "site", "stone", -2.7, -1.0, 0.0, 1.0, 0.9)
    for i, x in enumerate((-2.4, -2.1, -1.8, -1.5) if L == 3 else (-2.1,) if L == 2 else ()): p.line(P_, f"entrance-tread-{i + 1}", "site", [(x, -0.95), (x + 0.006, 0.0), (x, 0.95)], 0.91)
    p.form(P_, "coping", "site", "coping", [(11.6, -1.7, K), (20.2, -1.7, K), (20.2, 10.75, K), (16.9, 10.75, K), (16.9, 1.7, K), (11.6, 1.7, K)], 0.05)
    p.form(P_, "water", "pool-water", "water", [(11.9, -1.4, K), (19.9, -1.4, K), (19.9, 10.45, K), (17.2, 10.45, K), (17.2, 1.4, K), (11.9, 1.4, K)], 0.06, role="texture")
    if L >= 1: p.form(P_, "water-light", "pool-water", "coping", [(12.4, 1.0), (15.4, 1.05), (17.9, 1.4), (17.7, 0.5), (15.0, 0.55), (12.5, 0.45)], 0.07, role="glazing")
    p.form(P_, "deck", "site", "larch", [(7.5, -5.75, K), (16.5, -5.75, K), (16.5, -2.63, K), (10.62, -2.63, K), (10.62, 2.63, K), (16.5, 2.63, K), (16.5, 5.75, K), (7.5, 5.75, K)], 0.87)
    if L >= 2:
        for i, d in enumerate((0.0, 0.28, 0.56, 0.84) if L == 3 else (0.4,)): p.line(P_, f"deck-step-{i + 1}", "site", [(16.45, -3.75 + d, K), (9.5 + d, -3.75 + d, K), (9.5 + d, 3.75 - d, K), (16.45, 3.75 - d, K)], 0.9)
    p.cast(P_, "ground-pool", "site", [(16.5, -5.75, K), (17.7, -6.8), (17.8, -11.4), (16.6, -12.8), (1.2, -12.9), (0.0, -11.75, K), (16.5, -11.75, K)])
    p.form(P_, "breakfast-deck", "site", "larch", [(2.38, 11.2, K), (2.38, 14.99, K), (10.42, 14.99, K), (10.42, 11.2, K)], 0.87)
    if L >= 2:
        for i, d in enumerate((0.0, 0.28, 0.56, 0.84) if L == 3 else (0.4,)): p.line(P_, f"breakfast-step-{i + 1}", "site", [(3.5 - d, 11.3), (3.5 - d, 13.87 + d, K), (9.3 + d, 13.87 + d, K), (9.3 + d, 12.3)], 0.9)
    p.form(P_, "roof", "house", "rim", [(0, -11.75, K), (16.5, -11.75, K), (16.5, -3.75, K), (9.5, -3.75, K), (9.5, 3.75, K), (16.5, 3.75, K), (16.5, 5.75, K), (20.5, 5.75, K), (20.5, 11.25, K), (0, 11.25, K)], 4.45)
    p.form(P_, "gravel", "house", "roof", [(0.4, -11.35, K), (16.1, -11.35, K), (16.1, -4.15, K), (9.1, -4.15, K), (9.1, 4.15, K), (16.1, 4.15, K), (16.1, 5.75, K), (11.3, 5.75, K), (11.3, 10.85, K), (0.4, 10.85, K)], 4.46, role="glazing")
    if L >= 1: p.touch(P_, "gravel-shade", "house", "cool", [(3.0, -11.3, K), (16.07, -11.3, K), (16.07, -4.2, K), (14.6, -6.2), (11.0, -8.6), (6.0, -10.2)], 4.47)
    if L == 3: p.form(P_, "roof-light", "house", "rim", [(1.2, 6.6), (2.0, 9.6), (6.4, 10.0), (4.9, 8.0), (2.6, 6.4)], 4.48, role="glazing")
    p.lay(P_, "balcony", "house", "larch", 11.7, 6.15, 20.1, 10.85, 4.47, role="glazing")
    if L >= 1: p.touch(P_, "balcony-tone", "house", "larch-d", [(12.6, 6.17, K), (20.07, 6.17, K), (20.07, 9.8), (19.4, 7.8), (16.6, 6.9)], 4.48)
    for i, z in enumerate((6.9, 7.7, 8.5, 9.3, 10.1) if L == 3 else (7.8, 9.4) if L == 2 else ()): p.line(P_, f"balcony-board-{i + 1}", "house", [(11.8, z), (16.0, z + 0.008), (20.0, z)], 4.49)
    p.lay(P_, "roof-stair", "house", "stone", 9.3, 11.25, 15.54, 12.25, 4.2)
    for i, x in enumerate((9.9, 10.5, 11.1, 11.7, 12.3, 12.9, 13.5) if L == 3 else (10.8, 12.4) if L == 2 else ()): p.line(P_, f"stair-tread-{i + 1}", "house", [(x, 11.3), (x + 0.006, 11.8), (x, 12.2)], 4.21)
    if L >= 2: p.lay(P_, "canopy", "house", "rim", -1.6, -1.2, 0, 1.2, 3.62)
    if L == 3: p.lay(P_, "heat-pump", "site", "steel", -1.0, 1.75, -0.45, 2.95, 0.85, role="texture")
    r = (0.11, 0.085, 0.06, 0.05)[L]
    p.pipe("pipe", "house", "pipe", bent([(15.09, 4.45, 11.1), (15.09, 5.36, 11.1), (20.35, 5.36, 11.1), (20.35, 5.36, 5.9), (11.45, 5.36, 5.9), (11.45, 5.36, 11.1), (13.89, 5.36, 11.1), (13.89, 4.45, 11.1)], 0.8, r, (4, 5, 7, 9)[L]))

    p.cube("soil", "site", "soil", (-7, 26), (-2.9, -0.15), (-16.75, 16.75), role="ground")
    p.cube("lawn", "site", "lawn", (-7, 26), (-0.15, 0), (-16.75, 16.75), role="ground", r=0.03)
    if L >= 1: p.cube("path", "site", "paving", (-6.95, 0), (-0.1, 0.02), (-1, 1), role="ground", r=0.01)
    p.push("court", "site", "paving", "plan", [(7.5, -5.75), (16.5, -5.75), (16.5, -7.75), (21.0, -7.75), (21.0, 11.75), (16.5, 11.75), (16.5, 5.75), (7.5, 5.75)], -0.1, 0.02, role="ground")
    pool = lambda d: [(11.6 + d, -1.7 + d), (20.2 - d, -1.7 + d), (20.2 - d, 10.75 - d), (16.9 + d, 10.75 - d), (16.9 + d, 1.7 - d), (11.6 + d, 1.7 - d)]
    p.push("coping", "site", "coping", "plan", pool(0.0), 0.0, 0.1, holes=(pool(0.3),))
    p.push("water", "pool-water", "water", "plan", pool(0.28), -0.05, 0.05, role="texture")
    t = 0.05 if L >= 2 else 0.0
    core, over = ("mark", 0.0) if L >= 2 else ("skin", 0.05)
    u = lambda d: [(d, -11.75 + d), (16.5 - d, -11.75 + d), (16.5 - d, -5.75 - d), (7.5, -5.75 - d), (7.5, 5.75 + d), (17.4, 5.75 + d), (17.4, 11.25 - d), (d, 11.25 - d)]
    p.push("foot", "house", "foot", "plan", [(0, -11.75), (16.5, -11.75), (16.5, -5.75), (7.5, -5.75), (7.5, 5.75), (16.5, 5.75), (16.5, 11.25), (0, 11.25)], -2.4, 0.34)
    p.shell("walls", "house", core, [(t, -11.75 + t), (16.5 - t, -11.75 + t), (16.5 - t, -5.75 - t), (7.5, -5.75 - t), (7.5, 5.75 + t), (20.5 - t, 5.75 + t), (20.5 - t, 11.25 - t), (t, 11.25 - t)], (0.34, 4.09 if t else 3.75), thick=0.3 if L >= 2 else 0.35, open=(5,))
    end = (16.5, 16.7, 16.8, 16.8)[L]
    p.push("room", "house", "room", "plan", [(1.15, -10.6), (15.35, -10.6), (15.35, -6.9), (6.4, -6.9), (6.4, 6.5), (15.8, 6.5), (15.8, 6.06), (end, 6.06), (end, 10.94), (15.8, 10.94), (15.8, 10.5), (1.15, 10.5)], 0.32, 3.72, role="detail")
    if L >= 2: p.push("room-floor", "house", "floor", "plan", [(0.3, -11.45), (16.2, -11.45), (16.2, -6.05), (7.2, -6.05), (7.2, 6.05), (17.4, 6.05), (17.4, 10.95), (0.3, 10.95)], 0.78, 0.9, role="texture")
    lid = lambda d: [(d, -11.75 + d), (16.5 - d, -11.75 + d), (16.5 - d, -5.75 - d), (16.5, -5.75 - d), (16.5, -3.75), (9.5, -3.75), (9.5, 3.75), (16.5, 3.75), (16.5, 5.75 + d), (20.5 - d, 5.75 + d), (20.5 - d, 11.25 - d), (d, 11.25 - d)] if d else [(0, -11.75), (16.5, -11.75), (16.5, -3.75), (9.5, -3.75), (9.5, 3.75), (16.5, 3.75), (16.5, 5.75), (20.5, 5.75), (20.5, 11.25), (0, 11.25)]
    p.push("roof-slab", "house", "skin", "plan", lid(t + 0.02 if t else 0), 3.7, 4.1 if L else 4.45)
    if L >= 1: p.push("parapet", "house", "rim", "plan", lid(t), 4.1, 4.45, holes=([(0.4, -11.35), (16.1, -11.35), (16.1, -4.15), (9.1, -4.15), (9.1, 4.15), (16.1, 4.15), (16.1, 5.8), (11.3, 5.8), (11.3, 10.85), (0.4, 10.85)], box2(11.7, 6.15, 20.1, 10.85)))
    top = 4.12 if L else 4.46
    p.push("gravel", "house", "roof", "plan", [(0.42, -11.33), (16.08, -11.33), (16.08, -4.17), (9.08, -4.17), (9.08, 4.17), (16.08, 4.17), (16.08, 5.78), (11.28, 5.78), (11.28, 10.83), (0.42, 10.83)], top - 0.06, top + 0.03, role="texture")
    p.cube("balcony", "house", "larch", (11.72, 20.08), (top - 0.06, top + 0.06), (6.17, 10.83), role="texture", r=0.0)
    p.cube("loggia-floor", "house", core, (17.35, 20.5 - t), (0.34, 0.9), (6.0, 11.0), r=0.0)
    if L >= 2: p.push("loggia-frame", "house", "skin", "front", box2(5.75 + t, 0.34, 11.25 - t, 4.45), 20.45, 20.5, holes=(box2(6.05, 0.9, 10.95, 3.7),))
    p.window("loggia-glass", "house", "e", 6.05, 8.5 if L else 10.95, 0.9, 3.7, 17.4, draw=False, back=1)
    p.window("loggia-slider", "loggia-slider", "e", 8.5, 10.95, 0.9, 3.7, 17.4, draw=False, glint=L >= 2)
    if L >= 1: p.cube("railing", "house", "plate", (20.4, 20.46) if L < 2 else (20.38, 20.44), (0.88, 2.0), (6.05, 10.95), role="glazing", r=0.01)
    if L >= 2:
        east = [(0, 0.34), (20.5, 0.34), (20.5, 4.45), (14.99, 4.45), (14.99, 4.15), (13.99, 4.15), (13.99, 4.45), (0, 4.45)]
        stair = [(9.2, 11.4, 0.8, 3.0), (11.2, 13.4, 1.8, 4.3), (13.2, 15.7, 3.2, 4.5), (15.1, 15.6, 0.0, 4.0)]
        p.facade("skin-east", "house", "skin", "n", 11.25, east, (), hexes(0.1, 20.4, 0.4, 4.1, EAST + stair))
        p.facade("skin-north", "house", "skin", "w", 0.0, box2(-11.7, 0.34, 11.2, 4.45), (), hexes(-11.7, 11.2, 0.4, 4.1, NORTH + [(-1.3, 1.3, 0.0, 3.7)]))
        p.facade("skin-court-east", "house", "skin", "s", 5.75, [(7.5, 0.34), (20.5, 0.34), (20.5, 4.45), (16.5, 4.45), (16.5, 3.7), (7.5, 3.7)], (), hexes(16.75, 20.45, 0.4, 4.1, EYES) + hexes(11.0, 12.5, 0.95, 3.62, ()) + hexes(15.5, 16.5, 0.95, 3.62, ()), draw=False)
        p.facade("skin-court-west", "house", "skin", "n", -5.75, box2(7.5, 0.34, 16.5, 3.7), (), hexes(11.0, 12.5, 0.95, 3.62, ()) + hexes(15.5, 16.45, 0.95, 3.62, ()))
        s_ = p.s.views[E_]
        eyes = hexes(16.75, 20.45, 0.4, 4.1, EYES)
        p.s._stroke(E_, "hexagons-arm", "house", [(*q, K) for q in eyes[0]], "yellow-ochre-pale", 0.8, 0, "texture", True, False, True, None, [[(*q, K) for q in ring_] for ring_ in eyes[1:]])
        p.depth[E_]["hexagons-arm"] = -5.745
        p.push("entrance-canopy", "house", "skin", "plan", box2(-1.6, -1.2, 0.05, 1.2), 3.4, 3.62)
        p.cube("heat-pump", "site", "steel", (-1.0, -0.45), (0, 0.85), (1.75, 2.95))
    for name, bone, x0, x1 in (("a", "house", 8.0, 9.5), ("a-slide", "gallery-slider", 9.5, 11.0), ("b", "house", 12.5, 14.0), ("b-slide", "master-slider", 14.0, 15.5)) if L else (("a", "house", 8.0, 11.0), ("b", "house", 12.5, 15.5)): p.window("court-west-" + name, bone, "n", x0, x1, 0.9, 3.3, -5.75, back=name in ("a", "b") and L > 0, glint=L == 3 and "slide" in name, again=(2, (4.5, 0, 0)) if name == "a" and L < 3 else None, model=name != "b" or L == 3)
    for name, bone, x0, x1 in (("a", "house", 8.0, 9.5), ("a-slide", "living-slider", 9.5, 11.0), ("b", "house", 12.5, 15.5)) if L else (("a", "house", 8.0, 11.0), ("b", "house", 12.5, 15.5)): p.window("court-east-" + name, bone, "s", x0, x1, 0.9, 3.3, 5.75, draw=False, back=name == "a" and L > 0, glint=L >= 2 and name != "a", again=(2, (4.5, 0, 0)) if name == "a" and L == 0 else None, model=name != "b" or L > 0)
    for name, z0, z1 in (("a", -5.4, 0.0), ("b", 1.25, 5.3)) if L else (("a", -5.4, 5.3),): p.window("court-bar-" + name, "house", "e", z0, z1, 0.9, 3.3, 7.5, draw=False, back=L > 0)
    for name, bone, x0, x1, y0 in (("kitchen", "house", 1.0, 3.0, 1.8), ("dining", "house", 4.05, 5.35, 0.9), ("dining-slide", "dining-slider", 5.35, 6.65, 0.9), ("morning", "house", 7.3, 8.2, 0.9), ("morning-slide", "morning-slider", 8.2, 9.1, 0.9)) if L else (("kitchen", "house", 1.0, 3.0, 1.8), ("dining", "house", 4.05, 6.65, 0.9), ("morning", "house", 7.3, 9.1, 0.9)): p.window("east-" + name, bone, "n", x0, x1, y0, 3.3, 11.25, back=name in ("dining", "morning") and L > 0, glint=L == 3 and "slide" in name)
    p.window("east-eye", "house", "n", *EAST[3], 11.25, ink="glint", least=least)
    for i, o in enumerate(NORTH): p.window("north-door" if i == 2 else f"north-{i + 1}", "house", "w", *o, 0.0, ink="oak" if i == 2 else "glass", solid="body" if i == 2 else "glazing", glint=L == 3 and i in (1, 4))
    if L >= 1: p.push("guard", "house", "plate", "plan", band(bent([(15.6, 0, 11.1), (20.35, 0, 11.1), (20.35, 0, 5.9), (11.45, 0, 5.9), (11.45, 0, 11.1), (13.4, 0, 11.1)], 0.8, 0.03, 5), 0.02), 4.44, 5.32, role="glazing")
    n = {3: 4, 2: 2, 1: 1, 0: 0}[L]
    for k in range(n + 1):
        d, y = (1.12 * k / n, 0.87 - 0.7 * k / n if n > 1 else 0.4) if k else (0.0, 0.87)
        inner = [(7.45, -5.73), (16.5, -5.73), (16.5, -3.75 + d), (9.5 + d, -3.75 + d), (9.5 + d, 3.75 - d), (16.5, 3.75 - d), (16.5, 5.73), (7.45, 5.73)]
        p.push("deck" if not k else f"deck-step-{k}", "site", "larch" if k % 2 == 0 else "larch-d", "plan", inner, 0.0, y)
        p.push("breakfast" if not k else f"breakfast-step-{k}", "site", "larch" if k % 2 == 0 else "larch-d", "plan", [(3.5 - d, 11.2), (3.5 - d, 13.87 + d), (9.3 + d, 13.87 + d), (9.3 + d, 12.25 if k else 11.2), (9.3, 12.25), (9.3, 11.2)] if k else [(3.5, 11.2), (3.5, 13.87), (9.3, 13.87), (9.3, 11.2)], 0.0, y)
    m = {3: 12, 2: 8, 1: 5, 0: 1}[L]
    flight = [(9.3, 0.0), (9.3, 0.87)] + [q for k in range(m) for q in ((9.3 + 4.6 * k / m, 0.87 + 3.33 * (k + 1) / m), (9.3 + 4.6 * (k + 1) / m, 0.87 + 3.33 * (k + 1) / m))][(0 if m > 1 else 1):] + [(15.54, 4.2), (15.54, 0.0), (15.2, 0.0), (15.2, 4.0), (13.9, 4.0), (9.65, 0.75), (9.65, 0.0)]
    p.push("roof-stair", "house", "stone", "side", flight, 11.25, 12.25)
    if L >= 1: p.push("stair-guard", "house", "plate", "side", [(9.3, 0.85), (13.9, 4.0), (15.54, 4.0), (15.54, 5.23), (13.88, 5.23), (9.3, 2.08)], 12.23, 12.28, role="glazing")
    p.push("entrance-steps", "site", "stone", "side", [(0.05, 0.0)] + [q for k in range(5) for q in ((-2.7 + 0.3 * k, 0.18 * k), (-2.7 + 0.3 * k, 0.18 * (k + 1)))] + [(0.05, 0.9)] if L >= 2 else [(0.05, 0.0), (-2.7, 0.0), (-1.5, 0.9), (0.05, 0.9)], -1.0, 1.0)

    if L == 2: p.leave({"model": "*-glint heat-pump entrance-canopy stair-guard", E_: "soil-drop cool-under canopy west-2-glint", F_: "hall-slider-glint court-mullion-2 deck-step-? arm-west-end-paper stair-guard deck-ends"})
    if L == 1: p.leave({"model": "*-glint path stair-guard railing", E_: "soil-drop cool-under guard", F_: "hall-slider-glint stair-guard deck-ends loggia-cool loggia-slider-glint foot-west"})
    if L == 0: p.leave({"model": "hall-slider loggia-slider north-1 north-4 eye-b west-4 coping east-eye", E_: "ground-dash eye-b west-shade arm-west-paper west-4 foot", F_: "hall-slider foot-west west-shade ground-dash"})
    p.tell(
        (("An ivory house in watercolour is mostly the paper itself: a U inside a wavering pencil line, its walls covered with tall hexagons in the palest ochre, whole ones only, thinning out towards the light; the windows are flat blue with one reflection each, two small ones in full ultramarine near the end of the arm that reaches over the water; the decks step down in burnt sienna to the L of the pool, and one thin crimson stroke runs round the roof terrace and bows down on both sides of its gate.", "Ein elfenbeinfarbenes Haus in Aquarell ist vor allem das Papier selbst: ein U in einer schwankenden Bleistiftlinie, die Wände mit hohen Sechsecken in hellstem Ocker belegt, nur ganze, zum Licht hin lichter; die Fenster sind flaches Blau mit je einer Spiegelung, zwei kleine in vollem Ultramarin nahe dem Ende des Arms, der über das Wasser reicht; die Decks steigen in gebrannter Siena zum L des Pools hinab, und ein dünner karminroter Strich läuft um die Dachterrasse und neigt sich zu beiden Seiten ihres Durchgangs hinunter."),
         ("The same paper white U with fewer and larger hexagons, one reflection in the large panes, the sienna decks, the blue L of the pool, the crimson stroke.", "Dasselbe papierweisse U mit weniger und grösseren Sechsecken, einer Spiegelung in den grossen Scheiben, den Decks in Siena, dem blauen L des Pools, dem karminroten Strich."),
         ("Bare paper for the U, its windows in flat blue, one grey shade at each end, the sienna deck, the pool, the crimson stroke on the roof.", "Blankes Papier für das U, seine Fenster in flachem Blau, ein grauer Schatten an jedem Ende, das Deck in Siena, der Pool, der karminrote Strich auf dem Dach."),
         ("A white U round a blue L, a sienna touch between them and a crimson ring on the arm that flies out.", "Ein weisses U um ein blaues L, dazwischen ein Tupfer Siena und ein karminroter Ring auf dem Arm, der hinausfliegt.")),
        (("The U is a pale ochre core with a paper white plate of skin on every wall, the hexagons and the windows cut out of it; the roof runs on as a canopy over the deck; the arm ends in an open loggia frame; decks and breakfast terrace go down in four steps; the railing is one smooth body with six equal bends, the glass under it one bent plate.", "Das U ist ein hellockerfarbener Kern mit einer papierweissen Hautplatte an jeder Wand, aus der Sechsecke und Fenster geschnitten sind; das Dach läuft als Vordach über das Deck weiter; der Arm endet in einem offenen Loggiarahmen; Decks und Frühstücksterrasse gehen in vier Stufen hinab; das Geländer ist ein glatter Körper mit sechs gleichen Bögen, das Glas darunter eine gebogene Platte."),
         ("The same core and plates with fewer hexagons, the canopy, the open loggia, the steps to the water and the smooth railing.", "Derselbe Kern und dieselben Platten mit weniger Sechsecken, das Vordach, die offene Loggia, die Stufen zum Wasser und das glatte Geländer."),
         ("A smooth white U with its canopy and open loggia, the panes, decks in two steps, pool and railing.", "Ein glattes weisses U mit Vordach und offener Loggia, die Scheiben, Decks in zwei Stufen, Pool und Geländer."),
         ("The white U with its canopy and open tip, the large panes, one deck, pool and railing.", "Das weisse U mit Vordach und offener Spitze, die grossen Scheiben, ein Deck, Pool und Geländer.")),
        (f"Site block 33 x 33.5 m; U of 20.5 x 23 m, floor at 0.9 m, roof edge at 4.45 m, arm with 4 m of cantilever; pool 8.6 x 12.5 m as an L; railing painted {2 * r:.2f} m thick at 5.36 m with bends of 0.8 m radius; edges sway by 1 to 2 % of the form.", f"Geländeblock 33 x 33,5 m; U von 20,5 x 23 m, Boden auf 0,9 m, Dachrand auf 4,45 m, Arm mit 4 m Auskragung; Pool 8,6 x 12,5 m als L; Geländer {f'{2 * r:.2f}'.replace('.', ',')} m dick gemalt auf 5,36 m mit Bögen von 0,8 m Radius; Kanten schwanken um 1 bis 2 % der Form."),
        (("Furniture and interior, window frames, joists of the decks, gravel strip, handrail of the outer stair, cellar.", "Möbel und Innenausbau, Fensterrahmen, Balken der Decks, Kiesstreifen, Handlauf der Aussentreppe, Keller."),
         ("As 1:50, and the coping lines, the light of the roof, the heat pump of the plan, most boards and treads.", "Wie 1:50, dazu die Linien der Abdeckung, das Licht des Dachs, die Wärmepumpe des Grundrisses, die meisten Dielen und Stufen."),
         ("As 1:100, and the hexagons, the canopy of the entrance, all boards and treads of the drawing.", "Wie 1:100, dazu die Sechsecke, das Vordach des Eingangs, alle Dielen und Stufen der Zeichnung."),
         ("As 1:200, and the glass plates of the railings, the path, the light of the water, the reflections, the smaller side windows.", "Wie 1:200, dazu die Glasplatten der Geländer, der Weg, das Licht des Wassers, die Spiegelungen, die kleineren Seitenfenster.")),
        NOTES, marks=("The hexagon ornament is laid as offset rows of tall hexagons " + ("0.42 x 0.76 m" if L == 3 else "0.62 x 1.12 m") + ", whole figures only, none on an opening.", "Das Sechseckornament liegt als versetzte Reihen hoher Sechsecke " + ("0,42 x 0,76 m" if L == 3 else "0,62 x 1,12 m") + ", nur ganze Figuren, keine auf einer Öffnung."))


if __name__ == "__main__":
    for scale in sys.argv[1:] or ["50", "100", "200", "500"]:
        paint(int(scale))
