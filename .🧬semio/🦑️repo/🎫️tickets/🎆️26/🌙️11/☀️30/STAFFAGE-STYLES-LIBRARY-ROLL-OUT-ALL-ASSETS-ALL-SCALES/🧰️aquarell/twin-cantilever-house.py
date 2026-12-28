"""🎨 Twin cantilever house in aquarell: a long blue-grey bar crossing a low one and leaving it at both ends, its windows reserved as bare paper at the places chosen for the rooms, a larch veranda, a lap pool, a swing under the long cantilever and one sienna stroke as the railing of the roof."""
import sys
from h_kit import *

PALETTE = {
    "skin": ("skin", "shadow-blue", 0.75), "shade": ("skin", "ultramarine", 0.45), "deep": ("skin", "neutral-tint", 0.45), "rim": ("aluminium", "paper", 0.95),
    "roof": ("roofing", "neutral-tint-pale", 0.8), "pavers": ("pavers", "neutral-tint-pale", 0.85), "stone": ("paving", "neutral-tint-pale", 0.7), "path": ("paving", "paper", 0.92),
    "glass": ("glass", "paper", 0.95), "glint": ("glass", "ultramarine", 0.5), "plate": ("safety-glass", "paper", 0.9),
    "larch": ("larch", "burnt-sienna-pale", 0.75), "larch-d": ("larch", "burnt-sienna", 0.5), "pipe": ("steel-pure-orange", "burnt-sienna", 0.6), "door": ("frame", "neutral-tint", 0.4),
    "lawn": ("lawn", "sap-green-pale", 0.8), "lawn-d": ("lawn", "sap-green", 0.55), "soil": ("soil", "burnt-sienna-pale", 0.7), "soil-d": ("soil", "sepia", 0.3),
    "street": ("asphalt", "neutral-tint", 0.4), "water": ("water", "ultramarine", 0.6), "coping": ("stone", "paper", 0.9), "rope": ("rope", "graphite", 0.4), "unit": ("unit", "neutral-tint", 0.45),
    "room": ("plasterboard", "sepia", 0.35), "floor": ("screed", "yellow-ochre-pale", 0.8),
}
NOTES = ("Painted by hand for the aquarell style on the rig of the twin cantilever house; the realistic model was only read for the site block, the levels, the outlines of the two bars, the chosen windows, veranda, pool, swing and the course of the orange pipe.",
         "Von Hand für den Aquarell-Stil auf dem Rig des Hauses mit zwei Auskragungen gemalt; das realistische Modell wurde nur für den Geländeblock, die Höhen, die Umrisse der beiden Riegel, die gewählten Fenster, Veranda, Pool, Schaukel und den Verlauf des orangen Rohrs gelesen.")
WEST = {"desk": (-11.6, -11.0, 4.3, 4.9), "stair-high": (-6.3, -5.7, 5.0, 5.6), "stair-low": (-3.9, -3.3, 4.3, 4.9), "terrace-door": (-1.7, -0.1, 3.4, 5.9), "bed": (4.9, 5.5, 4.5, 4.9), "loggia-window": (8.3, 8.9, 4.3, 4.9)}
EAST = {"bed-child": (-10.9, -10.3, 4.3, 4.9), "hallway": (-7.4, -7.0, 4.3, 4.9), "bathroom": (-5.8, -4.8, 4.55, 5.65), "terrace-door-e": (-3.1, -1.5, 3.4, 5.9), "bath": (0.2, 1.2, 4.55, 5.65), "armchair": (6.6, 7.2, 4.3, 4.9)}


def paint(scale):
    """🖌️ One scale of the house."""
    p = House("twin-cantilever-house", scale, PALETTE)
    L = p.level
    p.brush = True
    g = (6, 2.6, 1.6, 1)[L]
    b = 0.012 * g
    hatch = "granulation" if L >= 2 else None
    least = (1.2, 0.8, 0.6, 0.0)[L]

    p.lay(E_, "soil", "site", "soil", -6, -2.25, 22, 0, 30, sway=((0.02, -0.02, 0.015), (0.03, -0.02), (-0.04, 0.03, -0.03), (0.03, -0.02)), hatch=hatch)
    p.touch(E_, "lawn", "site", "lawn-d", [(-6, 0.0, K), (4, b), (13, -b / 2), (22, 0.0, K), (22, -0.18 - b, K), (11, -0.17 - 2 * b), (1, -0.15 - b), (-6, -0.18 - b, K)], 30.1)
    p.touch(E_, "street", "site", "street", [(-6, -0.18, K), (22, -0.18, K), (22, -0.4 - b, K), (9, -0.38 - 2 * b), (-6, -0.42 - b, K)], 30.2)
    if L >= 1: p.touch(E_, "soil-drop", "site", "soil-d", [(14.5, -2.2), (21.95, -2.2, K), (21.95, -1.1), (19.6, -1.6), (17.0, -2.0)], 30.3)
    if L >= 1:
        p.lay(E_, "stair-glass", "house", "plate", 8.5, 6.8, 10.6, 8.9, 6.0, role="body")
        if L >= 2: p.touch(E_, "stair-glint", "house", "glint", [(9.6, 6.9, K), (10.55, 6.9, K), (10.55, 8.7, K), (10.3, 8.0), (10.0, 7.4)], 6.01)
    p.lay(E_, "stair-roof", "house", "roof", 8.4, 8.9 if L else 6.8, 10.7, 9.1, 6.1)
    p.lay(E_, "bar", "house", "skin", 0, 0, 16, 3.75, 5.5)
    if L >= 1:
        p.lay(E_, "terrace-glass-e", "house", "plate", 0.2, 3.77, 4.0, 4.5, 5.4, role="body")
        p.lay(E_, "terrace-glass-w", "house", "plate", 11.0, 3.77, 15.8, 4.5, 5.4, role="body")
    p.window("service-door", "house", "s", 1.5, 2.5, 0.3, 2.7, -5.5, ink="door", solid="body")
    p.window("clerestory", "house", "s", 11.9, 14.7, 1.9, 2.7, -5.5, glint=L >= 2)
    p.touch(E_, "bar-shade", "house", "shade", [(14.9, 0.05, K), (15.97, 0.05, K), (15.97, 3.7, K), (15.5, 3.5), (15.35, 1.6)], 5.56)
    p.lay(E_, "entrance", "house", "skin", 4, 0, 11, 2.9, 8.5, cover=True)
    p.touch(E_, "under-street", "house", "shade", [(4.03, 2.83, K), (10.97, 2.83, K), (10.97, 0.6), (10.75, 1.9), (9.0, 2.35), (4.03, 2.45, K)], 8.54)
    p.window("bath-window", "house", "s", 5.0, 5.8, 1.9, 2.7, -8.5, least=least)
    p.window("front-door", "house", "s", 7.0, 8.0, 0.3, 2.7, -8.5, ink="door", solid="body")
    p.window("sidelight", "house", "s", 8.2, 10.0, 0.3, 2.7, -8.5, glint=L >= 1)
    if L >= 2: p.lay(E_, "podium", "site", "stone", 6.25, 0.0, 8.75, 0.28, 9.4)
    p.lay(E_, "upper", "house", "skin", 4, 2.85, 11, 6.85, 12.5, cover=True)
    p.window("child-1", "house", "s", 5.0, 6.8, 4.3, 5.9, -12.5, glint=L >= 1, again=(2, (3.2, 0, 0)) if L < 3 else None)
    p.window("child-2", "house", "s", 8.2, 10.0, 4.3, 5.9, -12.5, glint=L >= 2, model=L == 3)
    p.touch(E_, "upper-shade", "house", "shade", [(4.05, 2.88, K), (10.97, 2.88, K), (10.97, 6.75, K), (10.6, 6.4), (10.55, 4.0), (10.2, 3.3), (4.1, 3.1, K)], 12.56)
    if L == 3:
        p.lay(E_, "heat-pump", "site", "unit", -1.05, 0.1, -0.5, 1.0, 4.9, role="texture")
        p.line(E_, "upper-coping", "house", [(4.03, 6.72), (7.5, 6.73), (10.97, 6.72)], 12.57)
        p.line(E_, "bar-coping-e", "house", [(0.03, 3.62), (3.97, 3.62)], 5.57)
        p.line(E_, "bar-coping-w", "house", [(11.03, 3.62), (15.97, 3.62)], 5.57)
    p.cast(E_, "ground-dash", "site", [(3.6, 0.0), (7.5, b), (11.4, 0.0), (10.9, -0.05 - 2 * b), (4.2, -0.05 - 2 * b)])

    p.lay(F_, "soil", "site", "soil", -17.5, -2.25, 17.5, 0, 30, sway=((0.02, -0.02, 0.015), (0.03, -0.02), (-0.04, 0.03, -0.03), (0.03, -0.02)), hatch=hatch)
    p.touch(F_, "lawn", "site", "lawn-d", [(-15, 0.0, K), (0, b), (9, -b / 2), (17.5, 0.0, K), (17.5, -0.2 - b, K), (2, -0.18 - 2 * b), (-15, -0.2 - b, K)], 30.1)
    p.touch(F_, "street", "site", "street", [(-17.5, -0.1, K), (-16.5, -0.1, K), (-16.5, -0.38, K), (-17.5, -0.38, K)], 30.1)
    if L >= 1: p.lay(F_, "stair-glass", "house", "plate", -6.0, 6.8, -0.5, 8.9, 10.5, role="body")
    if L >= 2: p.touch(F_, "stair-glint", "house", "glint", [(-2.7, 6.9, K), (-0.55, 6.9, K), (-0.55, 8.7, K), (-1.2, 8.0), (-1.9, 7.3)], 10.51)
    p.lay(F_, "stair-roof", "house", "roof", -6.1, 8.9 if L else 6.8, -0.4, 9.1, 10.55)
    if L >= 1: p.lay(F_, "balcony-glass", "house", "plate", -0.6, 6.88, 9.3, 7.5, 10.7, role="body")
    p.lay(F_, "entrance", "house", "skin", -8.5, 0, -5.4, 2.9, 10.8)
    p.lay(F_, "under", "house", "deep", -8.5, 0.02, -5.5, 2.83, 10.81, role="texture")
    p.lay(F_, "upper", "house", "skin", -12.5, 2.85, 9.5, 6.85, 11.0, cover=True)
    p.touch(F_, "upper-shade", "house", "shade", [(-12.45, 2.87, K), (9.47, 2.87, K), (9.47, 6.7, K), (9.2, 6.3), (9.1, 4.0), (8.0, 3.18), (0.0, 3.1), (-12.4, 3.08, K)], 11.02)
    for name, o in WEST.items():
        if L or name != "loggia-window": p.window(name, "house", "e", *o, 11.0, least=least, glint=L == 3 and name == "terrace-door", again=(2, (0, 0, 19.9)) if name == "desk" and L in (1, 2) else None, model=name != "loggia-window" or L == 3)
    p.lay(F_, "bar-end", "house", "skin", -5.5, 0, 2.5, 3.75, 16.0, cover=True)
    if L >= 1: p.lay(F_, "terrace-glass", "house", "plate", -5.3, 3.77, 2.3, 4.5, 15.8, role="body")
    p.window("living-west", "house", "e", -3.1, 1.3, 0.3, 2.7, 16.0, glint=L >= 1)
    p.touch(F_, "bar-shade", "house", "shade", [(1.75, 0.05, K), (2.47, 0.05, K), (2.47, 3.7, K), (2.1, 3.4), (2.0, 1.4)], 16.05)
    p.lay(F_, "veranda", "site", "larch", 2.5, 0.0, 7.9, 0.28, 15.9)
    p.lay(F_, "pool-deck", "site", "larch-d", 7.9, 0.0, 10.3, 0.16, 15.9, role="texture")
    p.lay(F_, "coping", "site", "coping", 10.3, 0.0, 14.5, 0.18, 15.9)
    if L >= 1:
        p.touch(F_, "rope", "swing-seat", "rope", [(5.86, 0.79, K), (5.86, 2.87, K), (5.94, 2.87, K), (5.94, 0.79, K)], 5.6)
        p.lay(F_, "seat", "swing-seat", "larch-d", 5.65, 0.7, 6.15, 0.82, 5.61, role="texture")
    if L >= 2: p.lay(F_, "bench", "site", "larch-d", 7.9, 0.14, 8.4, 0.59, 3.9, role="texture")
    if L >= 2: p.lay(F_, "podium", "site", "stone", -9.75, 0.0, -8.5, 0.28, 8.7)
    if L == 3: p.line(F_, "upper-coping", "house", [(-12.45, 6.72), (-1.0, 6.73), (9.45, 6.72)], 11.03)
    if L == 3: p.line(F_, "bar-coping", "house", [(-5.45, 3.62), (2.45, 3.62)], 16.03)
    p.cast(F_, "ground-dash", "site", [(3.0, 0.0), (6.0, b), (10.2, 0.0), (9.6, -0.05 - 2 * b), (4.0, -0.05 - 2 * b)])

    p.lay(P_, "lawn", "site", "lawn", -6, -15.0 if L else -16.0, 22, 17.5, 0, sway=((0.03, -0.03, 0.02), (-0.03, 0.03), (0.03, -0.03, 0.03), (0.03, -0.02)))
    p.lay(P_, "street", "site", "street", -6, -17.5, 22, -16.5 if L else -16.0, 0.01, role="texture")
    if L >= 1: p.lay(P_, "sidewalk", "site", "path", -6, -16.5, 22, -15.0, 0.01)
    if L >= 1:
        p.form(P_, "drive", "site", "path", [(1.2, -5.5, K), (1.2, -10.1, K), (4.0, -10.1, K), (4.0, -12.5, K), (6.65, -12.5, K), (6.65, -15.0, K), (8.35, -15.0, K), (8.35, -12.5, K), (11.0, -12.5, K), (11.0, -15.0, K), (14.0, -15.0, K), (14.0, -8.9, K), (11.0, -8.9, K), (11.0, -5.5, K)], 0.02)
    p.touch(P_, "lawn-drop", "site", "lawn-d", [(15.4, 14.2), (18.6, 11.6), (21.9, 10.6, K), (21.9, 17.4, K), (9.0, 17.4, K), (11.4, 16.0)] if L else [(16.0, 14.0), (21.8, 10.6, K), (21.8, 17.3, K), (9.0, 17.3, K)], 0.01)
    if L >= 2: p.touch(P_, "lawn-east", "site", "lawn-d", [(-5.0, 6.0), (-3.0, 8.5), (-2.2, 5.0), (-3.8, 2.6)], 0.01)
    p.cast(P_, "ground-pool", "site", [(11.0, 9.5, K), (12.4, 8.4), (12.4, 3.4), (17.2, 1.8), (17.2, -5.2), (12.6, -6.4), (12.6, -11.9), (11.0, -12.5, K), (11.0, -5.5, K), (16.0, -5.5, K), (16.0, 2.5, K), (11.0, 2.5, K)])
    p.form(P_, "veranda", "site", "larch", [(0.0, 2.5, K), (16.0, 2.5, K), (16.0, 5.7, K), (11.0, 5.7, K), (11.0, 7.9, K), (4.0, 7.9, K), (4.0, 5.7, K), (0.0, 5.7, K)], 0.28)
    p.lay(P_, "pool-deck", "site", "larch-d", 1.7, 7.9, 14.3, 10.3, 0.14, role="texture")
    p.lay(P_, "coping", "site", "coping", 1.7, 10.3, 14.3, 14.5, 0.15)
    p.lay(P_, "water", "pool-water", "water", 2.0, 10.6, 14.0, 14.2, 0.16, role="texture")
    if L >= 1: p.form(P_, "water-light", "pool-water", "coping", [(2.6, 13.9), (6.2, 13.95), (9.5, 13.6), (6.0, 13.45), (2.8, 13.2)], 0.17, role="glazing")
    for i, z in enumerate((3.0, 3.5, 4.0, 4.5, 5.0) if L == 3 else (3.4, 4.5) if L == 2 else ()): p.line(P_, f"board-{i + 1}", "site", [(11.1, z), (13.5, z + 0.008), (15.9, z)], 0.3)
    for i, z in enumerate((3.0, 3.5, 4.0, 4.5, 5.0) if L == 3 else (3.4, 4.5) if L == 2 else ()): p.line(P_, f"board-e-{i + 1}", "site", [(0.1, z), (2.0, z + 0.008), (3.9, z)], 0.3)
    if L >= 2: p.lay(P_, "bench", "site", "larch-d", 1.7, 7.9, 3.9, 8.4, 0.59, role="texture")
    if L == 3: p.lay(P_, "heat-pump", "site", "unit", -1.05, -4.8, -0.5, -3.6, 1.0, role="texture")
    p.lay(P_, "bar", "house", "rim", 0, -5.5, 16, 2.5, 3.75)
    p.lay(P_, "terrace-e", "house", "pavers", 0.4, -5.1, 4.0, 2.1, 3.76, role="glazing")
    p.lay(P_, "terrace-w", "house", "pavers", 11.0, -5.1, 15.6, 2.1, 3.76, role="glazing")
    if L >= 1: p.touch(P_, "terrace-shade", "house", "shade", [(11.02, 2.05, K), (12.0, 2.05), (12.3, 0.0), (11.9, -2.6), (12.2, -5.0), (11.02, -5.08, K)], 3.77)
    p.lay(P_, "upper", "house", "rim", 4, -12.5, 11, 9.5, 6.85, cover=True)
    p.lay(P_, "roof", "house", "roof", 4.4, -12.1, 10.6, -6.0, 6.86, role="glazing")
    p.lay(P_, "terrace", "house", "larch", 4.4, -6.0, 10.6, 9.1, 6.86, role="glazing")
    if L >= 1: p.touch(P_, "terrace-tone", "house", "larch-d", [(9.9, 9.05), (10.57, 9.05, K), (10.57, -0.4, K), (8.6, -0.45, K), (9.4, 0.8), (10.0, 4.2)], 6.87)
    p.lay(P_, "stair-roof", "house", "rim", 8.4, -6.1, 10.7, -0.4, 9.1, cover=True)
    if L >= 1: p.touch(P_, "stair-shade", "house", "shade", [(9.7, -6.0), (10.65, -6.0, K), (10.65, -1.0), (10.3, -2.6), (10.1, -4.6)], 9.11)
    for i, z in enumerate((-4.6, -3.0, -1.4, 0.4, 2.0, 3.6, 5.2, 6.8, 8.2) if L == 3 else (-3.0, 0.8, 4.4, 7.6) if L == 2 else ()): p.line(P_, f"roof-board-{i + 1}", "house", [(4.5, z), (6.2, z + 0.008), (8.3 if z < 0 else 10.5, z)], 6.88)
    r = (0.12, 0.1, 0.085, 0.07)[L]
    line = bent([(4.2, 6.85, -6.73), (4.2, 7.58, -6.73), (4.2, 7.58, 9.3), (10.8, 7.58, 9.3), (10.8, 7.58, -1.33), (10.8, 6.85, -1.33)], 0.725, r, (3, 5, 7, 9)[L])
    p.pipe("pipe", "house", "pipe", line)
    if L == 3:
        for i, x in enumerate((4.93, 7.5, 10.07)): p.line(E_, f"post-{i + 1}", "house", [(x, 6.87), (x, 7.52)], -9.2)
        for i, z in enumerate((-0.6, 2.46, 5.51, 8.57)): p.line(F_, f"post-{i + 1}", "house", [(z, 6.87), (z, 7.52)], 10.75)

    p.cube("soil", "site", "soil", (-6, 22), (-2.25, -0.2), (-17.5, 17.5), role="ground")
    p.cube("lawn", "site", "lawn", (-6, 22), (-0.2, 0), (-15.0 if L >= 2 else -16.5, 17.5), role="ground", r=0.03)
    p.cube("street", "site", "street", (-6, 22), (-0.2, -0.1), (-17.5, -16.45), role="ground", r=0.03)
    p.cube("sidewalk", "site", "path", (-6, 22), (-0.2, 0.02), (-16.5, -15.0), role="ground", r=0.03)
    if L >= 1: p.push("drive", "site", "path", "plan", [(1.2, -5.5), (1.2, -10.1), (4.0, -10.1), (4.0, -12.5), (6.65, -12.5), (6.65, -15.0), (8.35, -15.0), (8.35, -12.5), (11.0, -12.5), (11.0, -15.0), (14.0, -15.0), (14.0, -8.9), (11.0, -8.9), (11.0, -5.5)], -0.1, 0.02, role="ground")
    p.cube("pool-shell", "site", "stone", (1.72, 14.28), (-2.2, -0.05), (10.32, 14.48), role="ground")
    p.push("coping", "site", "coping", "plan", box2(1.7, 10.3, 14.3, 14.5), -0.05, 0.14, holes=(box2(2.0, 10.6, 14.0, 14.2),), role="ground")
    p.cube("water", "pool-water", "water", (1.98, 14.02), (-0.06, 0.05), (10.58, 14.22), role="ground", r=0.01)
    p.push("veranda", "site", "larch", "plan", [(0.0, 2.48), (16.0, 2.48), (16.0, 5.7), (11.0, 5.7), (11.0, 7.9), (4.0, 7.9), (4.0, 5.7), (0.0, 5.7)], 0.0, 0.28, soft_=0.03)
    p.cube("pool-deck", "site", "larch-d", (1.7, 14.3), (0.0, 0.14), (7.9, 10.3), r=0.02)
    if L >= 2:
        p.cube("step", "site", "larch-d", (0.0, 16.0), (0.0, 0.14), (5.6, 6.05), r=0.02)
        p.cube("bench", "site", "larch-d", (1.7, 3.9), (0.14, 0.59), (7.92, 8.4))
        p.cube("heat-pump", "site", "unit", (-1.05, -0.5), (0.0, 1.0), (-4.8, -3.6))
        p.cube("podium-step", "site", "stone", (6.25, 8.75), (0.0, 0.14), (-9.75, -9.35), r=0.02)
    if L >= 1: p.cube("podium", "site", "stone", (6.25, 8.75), (0.0, 0.28), (-9.4, -8.45), r=0.02)
    low = -0.35 if L >= 2 else -0.05
    p.shell("ground", "house", "skin", [(0, -5.5), (4, -5.5), (4, -8.5), (11, -8.5), (11, -5.5), (16, -5.5), (16, 2.5), (0, 2.5)], (low, 3.4 if L >= 2 else 3.75), tops={1: 2.9, 2: 2.9, 3: 2.9} if L >= 2 else None, room=(0.28, 2.86), deep=1.2, floor=0.3)
    if L >= 2:
        for name, a, c, d in (("e", 0.0, 0.4, 4.0), ("w", 16.0, 15.6, 11.0)): p.push("parapet-" + name, "house", "skin", "plan", [(a, -5.5), (d, -5.5), (d, -5.1), (c, -5.1), (c, 2.1), (d, 2.1), (d, 2.5), (a, 2.5)], 3.4, 3.75)
    p.cube("terraces", "house", "pavers", (0.25, 15.75), (3.3, 3.39), (-5.25, 2.25), role="texture", r=0.0)
    p.shell("upper", "house", "skin", box2(4, -12.5, 11, 9.5), (2.85, 6.5), thick=0.4, open=(2,))
    if L < 3: p.cube("upper-slabs", "house", "skin", (4.38, 10.62), (2.85, 3.25), (-12.12, 9.5), r=0.0, again=(2, (0, 3.25, 0)))
    else:
        for name, y0, y1 in (("floor", 2.85, 3.25), ("ceiling", 6.1, 6.5)): p.cube("upper-slab-" + name, "house", "skin", (4.38, 10.62), (y0, y1), (-12.12, 9.5), r=0.0)
    end = 7.3 if L >= 2 else 7.16
    p.push("upper-room", "house", "room", "plan", [(7.4, -12.1), (7.6, -12.1), (7.6, -11.2), (9.6, -11.2), (9.6, 5.9), (10.6, 5.9), (10.6, 6.1), (6.35, 6.1), (6.35, end), (6.15, end), (6.15, 6.1), (4.4, 6.1), (4.4, 5.9), (5.4, 5.9), (5.4, -11.2), (7.4, -11.2)], 3.38, 6.12, role="detail")
    p.cube("upper-floor", "house", "floor", (4.38, 10.62), (3.2, 3.4), (-12.12, 9.48), role="texture", r=0.0)
    p.push("parapet", "house", "skin", "plan", box2(4, -12.5, 11, 9.5), 6.5, 6.85, holes=(box2(4.4, -12.1, 10.6, 9.1),))
    p.cube("roof", "house", "roof", (4.38, 10.62), (6.45, 6.56), (-12.12, -6.0), role="texture", r=0.01)
    p.cube("terrace", "house", "larch", (4.38, 10.62), (6.45, 6.57), (-6.0, 9.12), role="texture", r=0.01)
    p.cube("under-garden", "house", "shade", (4.1, 10.9), (2.81, 2.87), (2.55, 9.4), role="texture", r=0.01)
    p.cube("under-street", "house", "shade", (4.1, 10.9), (2.81, 2.87), (-12.4, -8.55), role="texture", r=0.01)
    if L: p.cube("stair-glass", "house", "plate", (8.5, 10.6), (6.5, 8.92), (-6.0, -0.5), role="glazing", r=0.02)
    p.cube("stair-roof", "house", "rim", (8.4, 10.7), (8.9 if L else 6.5, 9.1), (-6.1, -0.4), r=0.04)
    if L >= 1:
        ground = lambda q: [(x, 0, z) for x, z in q]
        p.push("balcony-glass", "house", "plate", "plan", band(bent(ground([(4.2, -5.9), (4.2, 9.3), (10.8, 9.3), (10.8, -0.55)]), 0.725, 0.03, 5), 0.025), 6.84, 7.52, role="glazing")
        p.push("terrace-glass-e", "house", "plate", "plan", band(ground([(4.0, 2.3), (0.2, 2.3), (0.2, -5.3), (4.0, -5.3)]), 0.025), 3.74, 4.5, role="glazing")
        p.push("terrace-glass-w", "house", "plate", "plan", band(ground([(11.0, 2.3), (15.8, 2.3), (15.8, -5.3), (11.0, -5.3)]), 0.025), 3.74, 4.5, role="glazing")
        p.cube("loggia-railing", "house", "plate", (4.4, 10.6), (3.38, 4.5), (9.37, 9.43), role="glazing", r=0.01)
        p.cube("seat", "swing-seat", "larch-d", (5.05, 5.75), (0.72, 0.8), (5.72, 6.08), r=0.02)
        p.cube("ropes", "swing-seat", "rope", (5.17, 5.21) if L == 3 else (5.16, 5.22), (0.78, 2.85), (5.88, 5.92) if L == 3 else (5.87, 5.93), role="detail", r=0.01, again=(2, (0.42, 0.0, 0.0)))
    if L == 3:
        p.cube("posts-e", "house", "pipe", (4.17, 4.23), (6.8, 7.55), (-6.03, -5.97), role="detail", r=0.02, again=(6, (0, 0, 2.914)))
        p.cube("posts-w", "house", "pipe", (10.77, 10.83), (6.8, 7.55), (-0.63, -0.57), role="detail", r=0.02, again=(4, (0, 0, 3.057)))
        p.cube("posts-tip", "house", "pipe", (4.9, 4.96), (6.8, 7.55), (9.27, 9.33), role="detail", r=0.02, again=(3, (2.57, 0, 0)))
    for name, bone, x0, x1 in (("a", "house", 4.4, 6.45), ("b", "loggia-door", 6.45, 8.55), ("c", "house", 8.55, 10.6)) if L >= 2 else (("a", "house", 4.4, 6.45), ("b", "loggia-door", 6.45, 8.55)): p.window("front-glass-" + name, bone, "n", x0, x1, 3.4, 6.1, 7.7, back=name != "b", glint=L >= 2 and name != "b", again=(2, (4.15, 0, 0)) if name == "a" and L < 2 else None)
    for name, bone, x0, x1 in (("kitchen", "house", 1.0, 4.0), ("dining-a", "house", 4.4, 7.5), ("dining-b", "sliding-door", 7.5, 10.6), ("living", "house", 11.0, 15.0)) if L else (("kitchen", "house", 1.0, 7.5), ("dining-b", "sliding-door", 7.5, 10.6), ("living", "house", 11.0, 15.0)): p.window(name, bone, "n", x0, x1, 0.3, 2.7, 2.5, back=name == "dining-a", glint=L >= 2)
    p.window("kitchen-window", "house", "w", -2.3, 0.9, 1.2, 2.7, 0.0, glint=L >= 2)
    for name, o in EAST.items():
        if L == 3 or L and name != "armchair" or name in ("bathroom", "terrace-door-e"): p.window(name, "house", "w", *o, 4.0, least=least, again=(2, (0, 0, 17.5)) if name == "bed-child" and L < 3 else None)

    if L == 2: p.leave({"model": "*-glint under-street hallway bench heat-pump podium-step", E_: "stair-glint podium child-2-glint", F_: "stair-glint bench podium"})
    if L == 1: p.leave({"model": "*-glint bath-window service-door hallway stair-low bath podium sidewalk terrace-glass-? loggia-railing", E_: "soil-drop *-glint terrace-glass-?", F_: "*-glint terrace-glass stair-low balcony-glass entrance bar-shade"})
    if L == 0: p.leave({"model": "service-door clerestory bath-window stair-low terrace-door bed sidewalk pool-shell under-street kitchen-window bathroom pool-deck front-door", E_: "service-door clerestory bath-window bar-shade front-door street", F_: "entrance stair-low terrace-door bar-shade pool-deck street bed"})
    p.tell(
        (("Two bars of one blue-grey in watercolour: a pale shadow blue wash for the low bar and the long one that crosses it and flies out on both ends; the windows are the paper itself, small squares where bed, desk, stair and armchair ask for one, large panes with one slanted ultramarine reflection; a full ultramarine edge under the bridge carries it, the veranda is burnt sienna, the pool one ultramarine wash with a light left bare, the railing of the roof one sienna stroke with four equal bends.", "Zwei Riegel in einem Blaugrau als Aquarell: eine helle schattenblaue Lavierung für den niedrigen Riegel und den langen, der ihn kreuzt und an beiden Enden hinausfliegt; die Fenster sind das Papier selbst, kleine Quadrate, wo Bett, Schreibtisch, Treppe und Sessel eines verlangen, grosse Scheiben mit einer schrägen Spiegelung in Ultramarin; ein Rand in vollem Ultramarin unter der Brücke trägt sie, die Veranda ist gebrannte Siena, der Pool eine Lavierung Ultramarin mit einem ausgesparten Licht, das Geländer des Dachs ein Strich Siena mit vier gleichen Bögen."),
         ("The same two bars with a wetter brush: the chosen windows as paper squares not under 0.6 m, one reflection per large pane, the ultramarine edge under the bridge, veranda and pool, the sienna stroke on the roof.", "Dieselben zwei Riegel mit nasserem Pinsel: die gewählten Fenster als Papierquadrate nicht unter 0,6 m, eine Spiegelung je grosser Scheibe, der Rand in Ultramarin unter der Brücke, Veranda und Pool, der Strich Siena auf dem Dach."),
         ("One blue wash per bar, the windows as paper lights at their places, one shade under the long bar, the sienna of veranda and railing, the blue field of the pool.", "Eine blaue Lavierung je Riegel, die Fenster als Papierlichter an ihren Orten, ein Schatten unter dem langen Riegel, das Siena von Veranda und Geländer, das blaue Feld des Pools."),
         ("A cross of two pale blue blots, the long one flying out at both ends over its shade, a few paper lights, the pool and one sienna stroke on the roof.", "Ein Kreuz aus zwei hellblauen Flecken, der lange fliegt an beiden Enden über seinem Schatten hinaus, wenige Papierlichter, der Pool und ein Strich Siena auf dem Dach.")),
        (("Smooth blue blocks: the low bar with two sunk terraces, the long bar through it with an open loggia frame at the garden end, a glass stair house on its roof, a second wash of ultramarine under both cantilevers; the railing is one smooth body on slender posts with a thin glass plate under it; the swing hangs on its own bone.", "Glatte blaue Blöcke: der niedrige Riegel mit zwei eingesenkten Terrassen, der lange Riegel durch ihn hindurch mit offenem Loggiarahmen am Gartenende, ein gläsernes Treppenhaus auf seinem Dach, eine zweite Lavierung Ultramarin unter beiden Auskragungen; das Geländer ist ein glatter Körper auf schlanken Pfosten mit einer dünnen Glasplatte darunter; die Schaukel hängt an ihrem eigenen Knochen."),
         ("The same blocks with the loggia frame, the sunk terraces and the smooth railing, without posts.", "Dieselben Blöcke mit Loggiarahmen, eingesenkten Terrassen und dem glatten Geländer, ohne Pfosten."),
         ("The two bars, the loggia frame, the panes at their places, the railing as one line, veranda and pool.", "Die zwei Riegel, der Loggiarahmen, die Scheiben an ihren Orten, das Geländer als eine Linie, Veranda und Pool."),
         ("The two crossing bars, the large panes, the railing, veranda and pool.", "Die zwei gekreuzten Riegel, die grossen Scheiben, das Geländer, Veranda und Pool.")),
        (f"Site block 28 x 35 m; low bar 16 x 8 m to 3.75 m, long bar 7 x 22 m from 2.85 to 6.85 m with 7 m of cantilever to the garden and 4 m to the street; small windows 0.4 to 0.6 m; pipe painted {2 * r:.2f} m thick at 7.58 m; edges sway by 1 to 2 % of the form.", f"Geländeblock 28 x 35 m; niedriger Riegel 16 x 8 m bis 3,75 m, langer Riegel 7 x 22 m von 2,85 bis 6,85 m mit 7 m Auskragung zum Garten und 4 m zur Strasse; kleine Fenster 0,4 bis 0,6 m; Rohr {f'{2 * r:.2f}'.replace('.', ',')} m dick gemalt auf 7,58 m; Kanten schwanken um 1 bis 2 % der Form."),
        (("Furniture and interior, window frames, joints of the deck in the model, gravel strip, pool steps, hatch of the stair.", "Möbel und Innenausbau, Fensterrahmen, Fugen des Decks im Modell, Kiesstreifen, Poolstufen, Türe des Treppenhauses."),
         ("As 1:50, and the posts of the railing, the heat pump, the lines of the copings, most deck boards.", "Wie 1:50, dazu die Pfosten des Geländers, die Wärmepumpe, die Linien der Abdeckungen, die meisten Dielen."),
         ("As 1:100, and all pencil lines, the bench, the reflections, the podium in the drawing.", "Wie 1:100, dazu alle Bleistiftlinien, die Bank, die Spiegelungen, das Podest in der Zeichnung."),
         ("As 1:200, and the glass plates of the railings, the swing, the sidewalk of the drawing, the light of the water, the smallest windows.", "Wie 1:200, dazu die Glasplatten der Geländer, die Schaukel, der Gehweg der Zeichnung, das Licht des Wassers, die kleinsten Fenster.")),
        NOTES)


if __name__ == "__main__":
    for scale in sys.argv[1:] or ["50", "100", "200", "500"]:
        paint(int(scale))
