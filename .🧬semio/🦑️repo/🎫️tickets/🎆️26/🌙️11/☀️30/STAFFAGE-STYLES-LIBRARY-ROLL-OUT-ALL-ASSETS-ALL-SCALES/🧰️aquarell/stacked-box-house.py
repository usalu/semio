"""🎨 Stacked box house in aquarell: three white boxes stacked on a gentle slope, each turned 15 degrees against the one below; the lowest reaches over a larch veranda, the middle one shoots east as a bridge with tiny windows and a loggia, the top one west, propped by one violet pipe that first is the balcony railing; a pool lies before the veranda."""
import math, sys
from h_kit import *

PALETTE = {
    "render": ("render", "paper", 0.95), "shade": ("render", "neutral-tint-pale", 0.75), "cool": ("render", "shadow-blue", 0.7), "deep": ("concrete", "neutral-tint", 0.45), "wall": ("concrete", "neutral-tint-pale", 0.85),
    "roof": ("render", "neutral-tint-pale", 0.8), "glass": ("triple-glazing", "ultramarine-pale", 0.75), "glint": ("triple-glazing", "ultramarine", 0.5), "plate": ("glass", "ultramarine-pale", 0.9), "light": ("render", "paper", 0.97),
    "larch": ("larch", "yellow-ochre-pale", 0.8), "larch-d": ("larch", "yellow-ochre", 0.55), "pipe": ("violet-steel", "ultramarine", 0.4), "unit": ("steel-grey", "neutral-tint", 0.45),
    "lawn": ("lawn", "sap-green-pale", 0.8), "lawn-d": ("lawn", "sap-green", 0.55), "soil": ("lawn", "burnt-sienna-pale", 0.7), "soil-d": ("lawn", "sepia", 0.3), "soil-m": ("lawn", "burnt-sienna", 0.5),
    "paving": ("paving", "paper", 0.92), "water": ("water", "ultramarine-pale", 0.7), "wave": ("water", "ultramarine", 0.5),
}
NOTES = ("Painted by hand for the aquarell style on the rig of the stacked box house; the realistic model was only read for the slope, the garden terrace and its retaining walls, the levels and turned outlines of the three boxes, the openings, the veranda, the pool and the course of the violet pipe. The palette of the style has no violet: the pipe is painted in deep ultramarine, its nearest pigment. The fixed cantilever and column bones are turned, so their parts are bound to the house bone they are rigid with; the sliding pane is on its own bone.",
         "Von Hand für den Aquarell-Stil auf dem Rig des Hauses aus gestapelten Kästen gemalt; das realistische Modell wurde nur für den Hang, die Gartenterrasse und ihre Stützmauern, die Höhen und gedrehten Umrisse der drei Kästen, die Öffnungen, die Veranda, den Pool und den Verlauf des violetten Rohrs gelesen. Die Palette des Stils kennt kein Violett: Das Rohr ist in tiefem Ultramarin gemalt, dem nächsten Pigment. Die festen Auskragungs- und Stützenknochen sind gedreht, ihre Teile sind daher an den Hausknochen gebunden, mit dem sie starr verbunden sind; die Schiebescheibe sitzt an ihrem eigenen Knochen.")
M = [(-3.42, -3.17), (12.51, 1.1), (10.83, 7.37), (-5.11, 3.1)]
T = [(-6.23, -5.85), (6.76, 1.65), (3.76, 6.85), (-9.23, -0.65)]
RAIL = [(6.85, 3.17, -0.9), (6.85, 3.69, -1.04), (6.85, 4.06, -1.42), (6.85, 4.2, -1.93), (6.82, 4.2, -3.26), (6.62, 4.2, -3.62), (6.26, 4.2, -3.82), (0.0, 4.21, -3.85), (-6.05, 4.2, -3.85), (-6.45, 4.2, -3.74), (-6.74, 4.2, -3.45), (-6.85, 4.2, -3.05)]
COLUMN = [(-6.85, 4.2, -3.05), (-6.85, 4.2, -2.9), (-6.87, 4.21, -2.68), (-6.98, 4.33, -2.3), (-7.17, 4.54, -1.99), (-7.38, 4.86, -1.75), (-7.57, 5.25, -1.59), (-7.68, 5.73, -1.51), (-7.7, 6.0, -1.5)]
RAIL_EAST = [(7.26, 6.27, -0.16), (7.55, 7.0, -0.08), (8.25, 7.3, 0.11), (11.92, 7.3, 1.2), (12.15, 7.3, 1.77), (10.85, 7.3, 6.61), (10.37, 7.3, 6.98), (5.59, 7.3, 5.81), (4.88, 7.0, 5.63), (4.59, 6.27, 5.55)]
RAIL_WEST = [(-6.85, 4.2, -1.57), (-6.82, 4.2, 3.26), (-6.62, 4.2, 3.62), (-6.26, 4.2, 3.82), (-2.9, 4.2, 3.85), (-2.38, 4.06, 3.85), (-2.01, 3.69, 3.85), (-1.87, 3.17, 3.85)]
TINY = (8.45, 9.1, 9.8, 10.5, 11.55)
G = (0.01, 0.008, -0.008, 0.008)
ground = lambda z: -0.6 + 0.15 * z
# ✂️ The generalisation named by hand (ceiling of the houses: 75 % of the 1:50 sheet at 1:100, 60 % at 1:200, 40 % at 1:500, per view and for the solids): what each coarser scale leaves out on top of the cuts written into `paint`.
LEFT_OUT = {
    100: {E_: "ground-glint-? middle-corner top-corner soil-deep soil-drop cast-middle balcony-plate-east middle-glass-3 pipe-post", F_: "top-corner top-glint loggia-glint loggia-light middle-corner soil-deep", P_: "board-?", "model": "heat-pump pipe-post rail-west balcony-plate-side eye-north-? middle-north-glass-? top-north-glass-? ground-north-glass-? balcony-plate"},
    200: {E_: "soil-drop cast-middle balcony-plate-east middle-glass-3 pipe-post shade-middle shade-ground shade-top rail-east top-glass-2 balcony-plate", F_: "soil-drop balcony-plate balcony-plate-east rail-east", P_: "lawn-drop water-deep", "model": "pipe-post balcony-plate-side eye-north-? middle-north-glass-? top-north-glass-? ground-north-glass-? balcony-plate rail-east loggia-railing middle-glass-3 top-glass-2 wall-retaining-back-west wall-retaining-back-east terrace"},
    500: {E_: "slope-west slope-east cast-cellar middle-glass-2 top-glass-3 wall-retaining-west wall-retaining-east drop-middle", F_: "cast-top loggia-railing loggia-shade", P_: "lawn-drop water-deep cast-middle cast-top top-shade ground-roof middle-roof top-roof coping", "model": "wall-retaining-back-west wall-retaining-back-east terrace loggia-railing top-glass-3 middle-glass-2 soil ground-roof middle-roof top-roof cellar-glass-1 middle-end-glass top-end-glass top-end-glass-east"},
}


def paint(scale):
    p = House("stacked-box-house", scale, PALETTE)
    p.brush, at, grain = True, p.at, "granulation" if scale <= 100 else None
    p.terrain += ("terrace", "garden", "coping", "water", "wave", "hill", "pool")
    k, r = 4 - p.level, (0.2, 0.13, 0.1, 0.09)[p.level]
    eye = 0.2 if at(1) else 0.32
    # ---- elevation, from the valley
    p.rect(E_, "slope-far", "site", "lawn", -15, -3.6, 17, 1.5, ((0.03, -0.03, 0.02), (0.02, -0.02), 0, (0.02, -0.02)), -14)
    p.touch(E_, "slope-west", "site", "lawn-d", [(-15, -3.55, K), (-10.25, -3.55, K), (-10.25, -1.0), (-12.5, -0.4), (-15, -0.2, K)], -13.9)
    p.touch(E_, "slope-east", "site", "lawn-d", [(10.25, -3.55, K), (17, -3.55, K), (17, -0.2, K), (13.5, -0.4), (10.25, -1.0)], -13.9)
    p.rect(E_, "soil", "site", "soil", -15, -6, 17, -3.6, (0, (0.03, -0.03), (0.04, -0.04, 0.03), (0.03, -0.03)), 20, hatch=grain)
    p.touch(E_, "lawn", "site", "lawn-d", [(-15, -3.6, K), (1, -3.59), (17, -3.6, K), (17, -3.7 - 0.05 * k, K), (1, -3.72 - 0.05 * k), (-15, -3.7 - 0.05 * k, K)], 20.1)
    if at(1): p.touch(E_, "soil-drop", "site", "soil-d", [(11, -5.96), (17, -5.96, K), (17, -4.9), (15.4, -5.3), (13.2, -5.7)], 20.2)
    if at(2): p.touch(E_, "soil-deep", "site", "soil-m", [(-15, -5.97, K), (-15, -5.2), (-5, -5.05), (5, -5.3), (17, -5.1), (17, -5.97, K)], 20.05)
    for name, x0, x1 in (("wall-retaining-west", -10.25, -7.0), ("wall-retaining-east", 7.0, 10.25)): p.rect(E_, name, "site", "wall", x0, -3.15, x1, -0.71, (0.008, 0, 0, 0), 0.9)
    p.rect(E_, "cellar", "house", "render", -7, -3.15, 7, -0.25, (0, 0, 0, 0), 1)
    for i, (x0, x1, part) in enumerate(((-5.9, -3.4, "house"), (-3.33, -0.67, "slider"), (-0.6, 1.9, "house")) if at(1) else ((-5.9, -3.4, "house"), (-3.33, 1.9, "slider"))): p.rect(E_, f"cellar-glass-{i + 1}", part, "glass", x0, -2.75, x1, -0.3, G, 1.01 + 0.005 * (part == "slider"), "glazing")
    p.touch(E_, "cast-cellar", "house", "cool", [(-6.97, -0.28, K), (6.97, -0.28, K), (6.97, -1.9 if at(1) else -1.3, K), (2.5, -1.4 if at(1) else -1.0), (-3.0, -1.15 if at(1) else -0.85), (-6.97, -1.0 if at(1) else -0.75, K)], 1.02)
    p.wash(E_, "veranda", "site", "larch", [(-7, -3.05, K), (7, -3.05, K), (7, -2.75 + 0.02 * k, K), (0, -2.74 + 0.02 * k), (-7, -2.75 + 0.02 * k, K)], 7)
    p.wash(E_, "middle", "house", "render", [(-5.11, 2.85, K), (12.51, 2.85, K), (12.52, 4.6), (12.51, 6.35, K), (3.7, 6.362), (-5.11, 6.35, K), (-5.12, 4.6)], 3.17)
    for i, (x0, x1, y0, y1) in enumerate(((-2.1, -1.0, 4.2, 5.5), (4.7, 5.8, 4.2, 5.5), (6.7, 7.4, 4.7, 5.5))):
        if at(1) or i < 2: p.rect(E_, f"middle-glass-{i + 1}", "house", "glass", x0, y0, x1, y1, G, 3.18, "glazing")
    for i, x in enumerate(TINY if at(1) else (8.6, 9.9, 11.3)): p.rect(E_, f"eye-{i + 1}", "house", "glint", x - eye, 5.0 - eye + 0.01 * (i % 3), x + eye, 5.0 + eye + 0.01 * (i % 3), (0.008, 0.006, 0.008, 0.006), 3.18, "glazing")
    p.rect(E_, "middle-end-glass", "house", "glass", -4.9, 3.3, -3.55, 5.7, G, 3.18, "glazing")
    p.reserve(E_, "ground-paper", "house", [(-7, -0.45), (7, -0.45), (7, 3.25), (-7, 3.25)], 3.99)
    p.rect(E_, "ground", "house", "render", -7, -0.45, 7, 3.25, ((0.015, -0.012, 0.012), (0.012, -0.01), (0.012, -0.01), (0.012, -0.01)), 4)
    for i, (x0, x1) in enumerate(((-6.4, -3.3), (-3.2, 0.0), (0.0, 3.2), (3.3, 6.4)) if at(2) else ((-6.4, 6.4),)):
        p.rect(E_, f"ground-glass-{i + 1}", "house", "glass", x0 + 0.02, 0.2, x1 - 0.02, 2.75, G, 4.01, "glazing")
        if at(2) and i % 2: p.touch(E_, f"ground-glint-{i + 1}", "house", "glint", [(x0 + 1.6, 0.24, K), (x1 - 0.06, 0.24, K), (x1 - 0.06, 2.4, K), (x1 - 0.6, 1.6)], 4.02)
    p.reserve(E_, "top-paper", "house", [(-9.23, 5.95), (6.76, 5.95), (6.76, 9.85), (-9.23, 9.85)], 5.84)
    p.wash(E_, "top", "house", "render", [(-9.23, 5.95, K), (6.76, 5.95, K), (6.77, 7.9), (6.76, 9.85, K), (-1.2, 9.862), (-9.23, 9.85, K), (-9.24, 7.9)], 5.85)
    for i, (x0, x1, y0, y1) in enumerate(((-4.6, -3.6, 7.3, 8.6), (-1.2, -0.6, 7.8, 8.6), (4.7, 5.7, 7.3, 8.6))):
        if at(1) or i != 1: p.rect(E_, f"top-glass-{i + 1}", "house", "glass", x0, y0, x1, y1, G, 5.86, "glazing")
    p.rect(E_, "top-end-glass", "house", "glass", -8.9, 6.4, -6.4, 8.8, G, 5.86, "glazing")
    if at(1):
        p.touch(E_, "soffit-ground", "house", "deep", [(-6.97, -0.44, K), (6.97, -0.44, K), (6.9, -0.28), (0.0, -0.25), (-6.9, -0.28)], 4.02)
        p.touch(E_, "soffit-middle", "house", "deep", [(7.03, 2.66, K), (12.48, 2.86, K), (12.4, 3.0), (9.5, 3.02), (7.03, 2.98, K)], 3.19)
        p.touch(E_, "soffit-top", "house", "deep", [(-9.2, 5.96, K), (-5.15, 5.96, K), (-5.15, 6.12, K), (-7.2, 6.15), (-9.12, 6.1)], 5.87)
        p.touch(E_, "shade-middle", "house", "shade", [(11.8, 3.05), (12.49, 3.05, K), (12.49, 6.3, K), (12.0, 6.2), (11.9, 4.6)], 3.19)
        p.touch(E_, "shade-ground", "house", "shade", [(6.35, -0.25), (6.98, -0.25, K), (6.98, 3.2, K), (6.55, 3.1), (6.45, 1.4)], 4.02)
        p.touch(E_, "shade-top", "house", "shade", [(6.1, 6.1), (6.74, 6.1, K), (6.74, 9.8, K), (6.3, 9.7), (6.2, 7.9)], 5.87)
        p.touch(E_, "cast-middle", "house", "cool", [(-5.08, 6.33, K), (6.7, 6.33, K), (6.7, 5.75, K), (1.0, 5.95), (-5.08, 6.05, K)], 3.2)
        p.rect(E_, "balcony-plate", "house", "plate", -6.8, 3.25, 6.8, 4.1, (0.008, 0.006, 0, 0.006), 3.84, "glazing")
        p.rect(E_, "balcony-plate-east", "house", "plate", 7.3, 6.35, 12.1, 7.2, (0.008, 0.006, 0, 0.006), 0.2, "glazing")
    else:
        p.touch(E_, "drop-middle", "house", "shade", [(7.1, 2.9, K), (12.45, 2.9, K), (12.45, 6.1, K), (11.6, 5.7), (11.2, 3.6), (7.2, 3.3, K)], 3.19)
        p.touch(E_, "drop-top", "house", "shade", [(-9.15, 6.0, K), (-5.2, 6.0, K), (-5.3, 6.4), (-8.2, 6.6), (-8.6, 9.0), (-9.15, 9.6, K)], 5.87)
    if at(2):
        p.line(E_, "middle-corner", "house", [(-3.42, 2.9), (-3.41, 4.6), (-3.42, 6.3)], 3.2)
        p.line(E_, "top-corner", "house", [(-6.23, 6.0), (-6.22, 7.9), (-6.23, 9.8)], 5.88)
    if at(3):
        p.line(E_, "top-roof-line", "house", [(-9.1, 9.07), (-1.0, 9.08), (6.7, 9.07)], 5.88)
        p.wash(E_, "top-light", "house", "light", [(1.0, 8.6), (1.5, 9.6), (1.9, 9.6), (1.4, 8.5)], 5.88, role="detail")
        p.wash(E_, "ground-light", "house", "light", [(-6.2, 1.5), (-5.85, 2.6), (-5.6, 2.6), (-5.95, 1.4)], 4.03, role="detail")
        p.line(E_, "lawn-blade-a", "site", [(-13.2, -3.6), (-13.12, -3.48)], 20.3)
        p.line(E_, "lawn-blade-b", "site", [(14.6, -3.6), (14.7, -3.47)], 20.3)
    p.pipe("pipe-rail", "house", "pipe", [(x, y, z, r) for x, y, z in (RAIL if at(1) else RAIL[::3] + RAIL[-1:])])
    p.pipe("pipe-column", "house", "pipe", [(x, y, z, r) for x, y, z in (COLUMN if at(1) else COLUMN[::2])], views=(E_, P_))
    p.depth[F_]["pipe-rail"] = 12.6
    if at(1):
        p.pipe("pipe-post", "house", "pipe", [(-6.85, 3.25, -2.9, r), (-6.85, 3.8, -2.9, r), (-6.85, 4.2, -2.9, r)], views=(E_,))
        p.pipe("rail-east", "house", "pipe", [(x, y, z, r * 0.6) for x, y, z in RAIL_EAST])
        p.depth[F_]["rail-east"] = 12.7
        p.depth[E_]["rail-east"] = 0.21
    if at(2): p.pipe("rail-west", "house", "pipe", [(x, y, z, r * 0.6) for x, y, z in RAIL_WEST], views=(P_,))
    p.cast(E_, "ground-dash", "site", [(-7.3, -3.05), (0.0, -3.05 + 0.012 * k), (7.6, -3.05), (7.1, -3.05 - 0.045 * k), (-6.7, -3.05 - 0.045 * k)])
    # ---- front, from the east: the section of the slope with the boxes above it
    p.rect(F_, "ground", "house", "render", -4, -0.45, 4, 3.25, ((0.012, -0.01), (0.012, -0.01), (0.01, -0.01), (0.01, -0.012)), 7)
    if at(1): p.touch(F_, "soffit-ground", "house", "deep", [(-3.97, -0.44, K), (-1.0, -0.44, K), (-1.0, -0.28, K), (-2.5, -0.25), (-3.9, -0.28)], 7.01)
    p.wash(F_, "top", "house", "render", [(-5.85, 5.95, K), (6.85, 5.95, K), (6.86, 7.9), (6.85, 9.85, K), (0.5, 9.862), (-5.85, 9.85, K), (-5.86, 7.9)], 6.76)
    for i, (z0, z1) in enumerate(((2.1, 3.5), (3.5, 4.9), (4.9, 6.3)) if at(1) else ((2.1, 6.3),)): p.rect(F_, f"top-end-glass-{i + 1}", "house", "glass", z0 + 0.02, 6.4, z1 - 0.02, 8.8, G, 6.77, "glazing")
    if at(2):
        p.line(F_, "top-corner", "house", [(1.65, 6.0), (1.66, 7.9), (1.65, 9.8)], 6.78)
        p.touch(F_, "top-glint", "house", "glint", [(4.6, 6.44, K), (6.26, 6.44, K), (6.26, 8.5, K), (5.6, 7.6)], 6.78)
    p.reserve(F_, "middle-paper", "house", [(-3.17, 2.85), (7.37, 2.85), (7.37, 6.35), (-3.17, 6.35)], 12.5)
    p.wash(F_, "middle", "house", "render", [(-3.17, 2.85, K), (7.37, 2.85, K), (7.38, 4.6), (7.37, 6.35, K), (2.1, 6.362), (-3.17, 6.35, K), (-3.18, 4.6)], 12.51)
    p.rect(F_, "loggia-shade", "house", "deep", 1.45, 3.25, 6.95, 5.95, (0.008, 0.008, 0.008, 0.008), 12.515, "texture")
    p.rect(F_, "loggia-glass", "house", "glass", 1.5, 3.25, 6.9, 5.9, G, 12.52, "glazing")
    p.rect(F_, "loggia-railing", "house", "plate", 1.45, 3.25, 6.95, 4.25, (0.01, 0, 0, 0), 12.53, "glazing")
    p.touch(F_, "cast-top", "house", "cool", [(-3.14, 6.33, K), (7.34, 6.33, K), (7.34, 6.05, K), (2.0, 5.98), (-3.14, 5.7, K)] if at(1) else [(-3.14, 6.33, K), (1.0, 6.33, K), (1.0, 5.9), (-3.14, 5.6, K)], 12.54)
    if at(1):
        p.touch(F_, "soffit-middle", "house", "deep", [(-0.3, 2.86, K), (7.34, 2.86, K), (7.3, 3.0), (3.5, 3.03), (-0.3, 3.0, K)], 12.54)
        p.rect(F_, "balcony-plate-east", "house", "plate", -0.1, 6.35, 6.9, 7.2, (0.008, 0.006, 0, 0.006), 12.55, "glazing")
        p.rect(F_, "balcony-plate", "house", "plate", -3.8, 3.25, -0.6, 4.1, (0.008, 0.006, 0, 0.006), 12.56, "glazing")
    if at(2):
        p.line(F_, "middle-corner", "house", [(1.1, 2.9), (1.11, 4.6), (1.1, 6.3)], 12.55)
        p.touch(F_, "loggia-glint", "house", "glint", [(5.2, 4.3, K), (6.86, 4.3, K), (6.86, 5.75, K), (6.2, 5.2)], 12.525)
        p.wash(F_, "loggia-light", "house", "light", [(1.8, 4.7), (2.15, 5.75), (2.4, 5.75), (2.05, 4.6)], 12.56, role="detail")
        p.rect(F_, "heat-pump", "site", "unit", 4.9, 0.14, 5.4, 1.0, (0.008, 0.008, 0, 0.008), 10.2, "texture")
    p.wash(F_, "soil", "site", "soil", [(-20, -6, K), (-3, -6.02), (14, -6, K), (14, 1.5, K), (9.5, 0.83), (5.5, 0.23, K), (5.5, 0.0, K), (4, 0.0, K), (-8, -1.8), (-20, -3.6, K)], 17, hatch=grain)
    d = 0.1 + 0.05 * k
    p.touch(F_, "lawn", "site", "lawn-d", [(-20, -3.6, K), (-8, -1.8), (4, 0.0, K), (4, -d, K), (-8, -1.8 - d), (-20, -3.6 - d, K)], 17.1)
    p.touch(F_, "lawn-back", "site", "lawn-d", [(5.5, 0.23, K), (9.5, 0.83), (14, 1.5, K), (14, 1.5 - d, K), (9.5, 0.83 - d), (5.5, 0.23 - d, K)], 17.1)
    p.touch(F_, "terrace-path", "site", "paving", [(4, 0.0, K), (5.5, 0.0, K), (5.5, -0.06 - 0.03 * k, K), (4, -0.06 - 0.03 * k, K)], 17.1)
    if at(1): p.touch(F_, "soil-drop", "site", "soil-d", [(8, -5.96), (14, -5.96, K), (14, -4.6), (12.4, -5.2), (10.2, -5.7)], 17.2)
    if at(2): p.touch(F_, "soil-deep", "site", "soil-m", [(-20, -5.97, K), (-20, -5.3), (-10, -5.0), (0, -4.6), (8, -4.4), (14, -4.2), (14, -5.97, K)], 17.05)
    if at(3):
        p.line(F_, "lawn-blade-a", "site", [(-14.0, -2.7), (-13.95, -2.57)], 17.3)
        p.line(F_, "lawn-blade-b", "site", [(10.6, 1.0), (10.65, 1.13)], 17.3)
    # ---- plan (valley at the bottom)
    p.rect(P_, "lawn", "site", "lawn", -15, -20, 17, 14, ((0.04, -0.04, 0.03), (0.04, -0.04, 0.03), (0.03, -0.03, 0.03), (0.04, -0.03, 0.04)), -7)
    p.touch(P_, "lawn-drop", "site", "lawn-d", [(2, -19.95), (16.95, -19.95, K), (16.95, -8), (15.2, -13), (11.5, -17.0), (7, -19.2)], -6.9)
    if at(2): p.touch(P_, "lawn-back", "site", "lawn-d", [(-14.0, 6.5), (-11.0, 12.4), (-8.6, 8.0), (-11.0, 4.6)], -6.9)
    p.wash(P_, "terrace", "site", "paving", [(-7.6, -12.7, K), (7.6, -12.7, K), (7.6, -1.0, K), (-7.6, -1.0, K)], -3.05, curve=False)
    for name, x0, x1, z0, z1 in (("wall-retaining-west", -10.25, -10.0, -16.33, -0.75), ("wall-retaining-east", 10.0, 10.25, -16.33, -0.75), ("wall-retaining-back-west", -10.0, -7.0, -1.0, -0.75), ("wall-retaining-back-east", 7.0, 10.0, -1.0, -0.75)): p.rect(P_, name, "site", "wall", x0, z0, x1, z1, (0, 0, 0, 0), -0.71)
    p.rect(P_, "terrace-path", "site", "paving", -7.0, 4.0, 17.0, 5.5, (0.008, 0, 0.008, 0), 0.0)
    p.cast(P_, "ground-house", "site", [(7, -4, K), (8.6, -5.6), (9.0, -4.4), (9.0, -0.6), (7, -0.4, K)])
    p.rect(P_, "coping", "site", "paving", -6.75, -11.75, 3.75, -7.25, (0.008, 0.008, 0.008, 0.008), -3.04)
    p.rect(P_, "water", "pool-water", "water", -6.5, -11.5, 3.5, -7.5, ((0.008, -0.008), 0.008, (0.008, -0.008), 0.008), -3.03, "glazing")
    p.touch(P_, "water-deep", "pool-water", "wave", [(-1.5, -11.45), (3.45, -11.45, K), (3.45, -8.4), (2.2, -10.0), (0.4, -11.0)], -3.02)
    if at(2):
        p.touch(P_, "wave-a", "pool-water", "wave", [(-5.6, -8.4), (-4.4, -8.15), (-3.2, -8.4), (-4.4, -8.3)], -3.02)
        p.wash(P_, "water-light", "pool-water", "light", [(-5.8, -10.6), (-4.6, -9.8), (-3.4, -9.9), (-4.6, -10.7)], -3.01, role="detail")
        p.rect(P_, "heat-pump", "site", "unit", 9.0, 4.9, 10.2, 5.4, (0.006, 0.006, 0.006, 0.006), 1.0, "texture")
    p.wash(P_, "veranda", "site", "larch", [(-7, -7, K), (0, -5.13), (7, -3.25, K), (7, -1, K), (-7, -1, K)], -2.75)
    if at(2):
        for i, x in enumerate((-5.6, -4.2, -2.8, -1.4, 0.0, 1.4, 2.8, 4.2, 5.6) if at(3) else (-4.0, 0.0, 4.0)): p.line(P_, f"board-{i + 1}", "site", [(x, -6.55 + 0.268 * (x + 7) * 0.98), (x + 0.006, -3.0), (x, -1.1)], -2.74)
    p.rect(P_, "ground", "house", "render", -7, -4, 7, 4, ((0.012, -0.01, 0.012), (0.012, -0.01), (0.012, -0.01, 0.01), (0.012, -0.01)), 3.25)
    p.touch(P_, "ground-roof", "house", "roof", [(-6.6, -3.6, K), (6.6, -3.6, K), (6.6, 3.6, K), (-6.6, 3.6, K)], 3.26, hatch=grain)
    p.touch(P_, "cast-middle", "house", "cool", [(-3.42, -3.17, K), (6.6, -0.5, K), (6.6, -1.6), (2.0, -3.3), (-1.5, -3.55)], 3.27)
    p.reserve(P_, "middle-paper", "house", M, 6.34)
    p.wash(P_, "middle", "house", "render", [(x, z, K) for x, z in M], 6.35, curve=False)
    inset = lambda box, t: [(x + t * (cx - x) / math.hypot(cx - x, cz - z), z + t * (cz - z) / math.hypot(cx - x, cz - z), K) for (x, z) in box for cx, cz in [(sum(q[0] for q in box) / 4, sum(q[1] for q in box) / 4)]]
    p.touch(P_, "middle-roof", "house", "roof", inset(M, 0.55), 6.36, hatch=grain)
    p.touch(P_, "cast-top", "house", "cool", [(-3.3, -2.6, K), (6.4, 2.0), (6.9, 1.1), (1.0, -2.3), (-2.6, -3.0)], 6.37)
    p.reserve(P_, "top-paper", "house", T, 9.84)
    p.wash(P_, "top", "house", "render", [(x, z, K) for x, z in T], 9.85, curve=False)
    p.touch(P_, "top-roof", "house", "roof", inset(T, 0.55), 9.86, hatch=grain)
    p.touch(P_, "top-shade", "house", "shade", [(-0.5, -2.0), (5.9, 1.7), (5.2, 2.9), (2.6, 0.9)], 9.87)
    if at(3):
        p.wash(P_, "top-light", "house", "light", [(-7.6, -0.6), (-6.2, 1.2), (-5.0, 1.0), (-6.4, -0.9)], 9.88, role="detail")
        p.line(P_, "top-parapet", "house", [(x, z, K) for x, z, _ in inset(T, 0.5)], 9.89, closed=True)
    # ---- the model
    e = 0.2 if at(2) else 0.1
    p.section("hill-west", "site", "lawn", [(-20, -6), (14, -6), (14, 1.5), (-20, -3.6)], (-15, -10.25), role="ground", radius=e)
    p.section("hill-east", "site", "lawn", [(-20, -6), (14, -6), (14, 1.5), (5.5, 0.23), (5.5, 0.0), (4, 0.0), (-20, -3.6)], (10.25, 17), role="ground", radius=0.05)
    p.section("garden", "site", "lawn", [(-20, -6), (-1, -6), (-1, -3.15), (-16.33, -3.15), (-20, -3.6)], (-10.25, 10.25), role="ground", radius=0.05)
    p.section("hill-back-west", "site", "lawn", [(-1, -6), (14, -6), (14, 1.5), (-1, -0.75)], (-10.25, -7), role="ground", radius=0.05)
    p.section("hill-back-east", "site", "lawn", [(-1, -6), (14, -6), (14, 1.5), (5.5, 0.23), (5.5, 0.0), (4, 0.0), (-1, -0.75)], (7, 10.25), role="ground", radius=0.05)
    p.section("hill-back", "site", "lawn", [(4, -6), (14, -6), (14, 1.5), (5.5, 0.23), (5.5, 0.0), (4, 0.0)], (-7, 7), role="ground", radius=0)
    p.lump("soil", "site", "soil", (-7, 7), (-6, -3.15), (-1, 4), role="ground", ease=0.05)
    p.lid("terrace", "site", "paving", (-7.6, 7.6), (-12.7, -1.0), -3.15, proud=0.1, thick=0.12, solid="ground")
    p.lid("water", "pool-water", "water", (-6.5, 3.5), (-11.5, -7.5), -3.05, proud=0.05, thick=0.1, solid="ground")
    p.lump("pool", "site", "wall", (-6.75, 3.75), (-4.85, -3.04), (-11.75, -7.25), role="body", ease=0.04)
    for name, X in (("wall-retaining-west", (-10.25, -10.0)), ("wall-retaining-east", (10.0, 10.25))): p.section(name, "site", "wall", [(-16.33, -3.45), (-0.75, -3.45), (-0.75, -0.6), (-16.33, -2.95)], X, radius=0)
    for name, X in (("wall-retaining-back-west", (-10.0, -7.0)), ("wall-retaining-back-east", (7.0, 10.0))): p.lump(name, "site", "wall", X, (-3.15, -0.6), (-1.0, -0.75), role="body", ease=0.02)
    p.prism("veranda", "site", "larch", [(-7, -7), (7, -3.25), (7, -1), (-7, -1)], (-3.05, -2.75 + 0.02 * k), radius=0.03)
    p.lump("cellar", "house", "render", (-7, 7), (-3.15, -0.25), (-1, 4), role="body", ease=0.05)
    p.lump("ground", "house", "render", (-7, 7), (-0.45, 3.25), (-4, 4), role="body", ease=0.08)
    p.prism("middle", "house", "render", M, (2.85, 6.35), radius=0.1)
    p.prism("top", "house", "render", T, (5.95, 9.85), radius=0.1)
    p.lid("ground-roof", "house", "roof", (-6.6, 6.6), (-3.6, 3.6), 3.25, proud=0.02, thick=0.06)
    p.prism("middle-roof", "house", "roof", [(x, z) for x, z, _ in inset(M, 0.55)], (6.3, 6.37), role="texture", radius=0.03)
    p.prism("top-roof", "house", "roof", [(x, z) for x, z, _ in inset(T, 0.55)], (9.8, 9.87), role="texture", radius=0.03)
    thick, proud = (0.2, 0.12, 0.08, 0.08)[p.level], (0.1, 0.05, 0.03, 0.03)[p.level]
    def onwall(id, ink, P, Q, a0, a1, Y, bone="house", role="glazing", out=None, t=None):
        length = math.hypot(Q[0] - P[0], Q[1] - P[1]); u = ((Q[0] - P[0]) / length, (Q[1] - P[1]) / length); nrm = (u[1], -u[0])
        out, t = proud if out is None else out, thick if t is None else t
        at_ = lambda a, o: (P[0] + u[0] * a + nrm[0] * o, P[1] + u[1] * a + nrm[1] * o)
        p.prism(id, bone, ink, [at_(a0, out - t), at_(a1, out - t), at_(a1, out), at_(a0, out)], Y, role=role, radius=0)
    for i, (x0, x1, part) in enumerate(((-5.9, -3.4, "house"), (-3.33, -0.67, "slider"), (-0.6, 1.9, "house")) if at(1) else ((-5.9, -3.4, "house"), (-3.33, 1.9, "slider"))): p.pane(f"cellar-glass-{i + 1}", part, "glass", "s", x0, x1, -2.75, -0.3, -1.0, proud=proud + (0.04 if part == "slider" else 0), thick=thick)
    for i, (x0, x1) in enumerate(((-6.4, -3.3), (-3.2, 0.0), (0.0, 3.2), (3.3, 6.4)) if at(2) else ((-6.4, 6.4),)): p.pane(f"ground-glass-{i + 1}", "house", "glass", "s", x0 + 0.02, x1 - 0.02, 0.2, 2.75, -4.0, proud=proud, thick=thick)
    ms, ts = lambda x: (x + 3.42) / 0.9659, lambda x: (x + 6.23) / 0.866
    for i, (x0, x1, y0, y1) in enumerate(((-2.1, -1.0, 4.2, 5.5), (4.7, 5.8, 4.2, 5.5), (6.7, 7.4, 4.7, 5.5))):
        if at(1) or i < 2: onwall(f"middle-glass-{i + 1}", "glass", M[0], M[1], ms(x0), ms(x1), (y0, y1))
    for i, x in enumerate(TINY if at(1) else (8.6, 9.9, 11.3)):
        onwall(f"eye-{i + 1}", "glint", M[0], M[1], ms(x - eye), ms(x + eye), (5.0 - eye, 5.0 + eye))
        if at(1): onwall(f"eye-north-{i + 1}", "glint", M[2], M[3], (10.83 - (x - 1.65) - eye) / 0.9659, (10.83 - (x - 1.65) + eye) / 0.9659, (5.0 - eye, 5.0 + eye))
    onwall("loggia-glass", "glass", M[1], M[2], 0.35, 6.15, (3.25, 5.95))
    onwall("loggia-railing", "plate", M[1], M[2], 0.3, 6.2, (3.25, 4.25), out=proud + 0.06, t=0.05)
    onwall("middle-end-glass", "glass", M[3], M[0], 0.5, 6.0, (3.3, 5.7))
    for i, (x0, x1, y0, y1) in enumerate(((-4.6, -3.6, 7.3, 8.6), (-1.2, -0.6, 7.8, 8.6), (4.7, 5.7, 7.3, 8.6))):
        if at(1) or i != 1: onwall(f"top-glass-{i + 1}", "glass", T[0], T[1], ts(x0), ts(x1), (y0, y1))
    onwall("top-end-glass-east", "glass", T[1], T[2], 0.4, 5.6, (6.4, 8.8))
    onwall("top-end-glass", "glass", T[3], T[0], 0.4, 5.6, (6.4, 8.8))
    if at(1):
        for i, (x0, x1) in enumerate(((-3.7, -2.6), (3.7, 4.7))): onwall(f"middle-north-glass-{i + 1}", "glass", M[2], M[3], (10.83 - x1) / 0.9659, (10.83 - x0) / 0.9659, (4.2, 5.5))
        for i, (x0, x1) in enumerate(((-7.5, -6.5), (-1.8, -0.8))): onwall(f"top-north-glass-{i + 1}", "glass", T[2], T[3], (3.76 - x1) / 0.866, (3.76 - x0) / 0.866, (7.3, 8.6))
        for i, (x0, x1, y0, y1) in enumerate(((-5.4, -2.6, 1.2, 2.3), (5.3, 6.1, 1.6, 2.3))): p.pane(f"ground-north-glass-{i + 1}", "house", "glass", "n", x0, x1, y0, y1, 4.0, proud=proud, thick=thick)
        p.pane("balcony-plate", "house", "plate", "s", -6.8, 6.8, 3.25, 4.1, -3.85, proud=0.0, thick=0.04)
        p.pane("balcony-plate-side", "house", "plate", "e", -3.8, -0.6, 3.25, 4.1, 6.85, proud=0.0, thick=0.04)
    if at(2): p.lump("heat-pump", "site", "unit", (9.0, 10.2), (0.0, 1.0), (4.9, 5.4), role="body", ease=0.04)
    rich = at(2)
    p.leave(LEFT_OUT.get(scale, {}))
    p.finish(
        {"essence": ("Three white boxes of bare paper inside a light pencil line, stacked and each turned against the one below: the lowest hangs over an ochre veranda with a cool blue shadow on the glass under it, the middle one shoots east as a bridge with a few panes and a row of small deep-blue touches, the top one west. Dark touches lie under the three overhangs, grey second washes on the east ends. One deep ultramarine brush line runs as the railing along the first roof and bends up under the top box as its prop; a thinner one rings the east balcony. The pool is a blue pad before the veranda; the slope is a sienna section with a green edge.", "Drei weisse Kästen aus blankem Papier in leichter Bleistiftlinie, gestapelt und jeder gegen den unteren gedreht: Der unterste hängt über einer Ockerveranda mit kühlem blauem Schatten auf dem Glas darunter, der mittlere schiesst als Brücke mit wenigen Scheiben und einer Reihe kleiner tiefblauer Tupfer nach Osten, der oberste nach Westen. Dunkle Tupfer liegen unter den drei Auskragungen, graue zweite Lavierungen an den Ostenden. Ein tiefer Ultramarin-Pinselstrich läuft als Geländer am ersten Dach entlang und biegt sich unter dem obersten Kasten als dessen Stütze hoch; ein dünnerer umringt den Ostbalkon. Der Pool ist ein blaues Feld vor der Veranda; der Hang ist ein Siena-Schnitt mit grünem Rand."),
         "proportions": (f"Plot 32 x 34 m on a 15 % slope with a level garden terrace 3.15 m below the entrance; boxes 14 x 8, 16.5 x 6.5 and 15 x 6 m, 3.5 to 3.9 m high, turned 0, 15 and 30 degrees; reaches 3 m (valley), 4.8 m (east) and 4.3 m (west); pipe painted {round(2 * r, 2)} m thick; tiny windows painted " + ("0.4 m." if at(1) else "0.64 m, three of five."), f"Grundstück 32 x 34 m an 15 % Gefälle mit ebener Gartenterrasse 3,15 m unter dem Eingang; Kästen 14 x 8, 16,5 x 6,5 und 15 x 6 m, 3,5 bis 3,9 m hoch, um 0, 15 und 30 Grad gedreht; Auskragungen 3 m (Tal), 4,8 m (Ost) und 4,3 m (West); Rohr {str(round(2 * r, 2)).replace('.', ',')} m dick gemalt; winzige Fenster " + ("0,4 m gemalt." if at(1) else "0,64 m gemalt, drei von fünf.")),
         "simplified": ("Wall build-ups are one wash; the turned boxes are drawn as their outline with one pencil stroke at the visible corner; frames are left to the wash edge; the slope is one section wash with a green edge; violet is painted in deep ultramarine." if rich else "Each box is one wash in its turned outline; glass is one pad per opening; the slope is one section with a green edge; violet is painted in deep ultramarine.", "Wandaufbauten sind eine Lavierung; die gedrehten Kästen sind als Umriss mit einem Bleistiftstrich an der sichtbaren Ecke gezeichnet; Rahmen bleiben dem Lavierungsrand überlassen; der Hang ist eine Schnittlavierung mit grünem Rand; Violett ist in tiefem Ultramarin gemalt." if rich else "Jeder Kasten ist eine Lavierung in seinem gedrehten Umriss; Glas ist ein Feld je Öffnung; der Hang ist ein Schnitt mit grünem Rand; Violett ist in tiefem Ultramarin gemalt."),
         "omitted": ("Glazing frames, balcony glass posts, the windows of the foreshortened walls in the front view, the north faces (seen in none of the three views), stair, interior." if rich else "Frames, the windows of foreshortened walls, the north faces, heat pump" + ("." if at(1) else ", the thin balcony rails, railing plates."), "Verglasungsrahmen, Pfosten der Balkongläser, die Fenster der verkürzten Wände in der Frontansicht, die Nordseiten (in keiner der drei Ansichten sichtbar), Treppe, Innenräume." if rich else "Rahmen, die Fenster verkürzter Wände, die Nordseiten, Wärmepumpe" + ("." if at(1) else ", die dünnen Balkongeländer, Brüstungsplatten."))},
        {"essence": ("The slope is built of soft long wedges around the level garden cut with its retaining walls; in the cut the cellar box and the larch veranda as a slanted slab, the pool a dark shell with a blue lid; on it the ground box and the two turned prisms of the middle and top box, panes standing proud on their slanted faces, the loggia a pane with a railing plate before it; the violet pipe is one soft blue loop from railing to prop" + (", with the thinner rails of the balconies." if at(1) else "."), "Der Hang ist aus weichen langen Keilen um den ebenen Garteneinschnitt mit seinen Stützmauern gebaut; im Einschnitt der Kellerkasten und die Lärchenveranda als schräge Platte, der Pool eine dunkle Schale mit blauem Deckel; darauf der Erdgeschosskasten und die zwei gedrehten Prismen des mittleren und oberen Kastens, Scheiben stehen an ihren schrägen Flächen vor, die Loggia ist eine Scheibe mit Brüstungsplatte davor; das violette Rohr ist eine weiche blaue Schlaufe vom Geländer zur Stütze" + (", mit den dünneren Geländern der Balkone." if at(1) else ".")),
         "proportions": (f"As the drawing of this scale; panes {thick} m thick and {proud} m proud; pipe {round(2 * r, 2)} m thick.", f"Wie die Zeichnung dieses Massstabs; Scheiben {thick} m dick und {proud} m vorstehend; Rohr {round(2 * r, 2)} m dick.".replace("0.", "0,")),
         "simplified": ("The boxes are closed prisms: the loggia is not hollowed; roofs are thin slabs; the pool is a shell with a lid.", "Die Kästen sind geschlossene Prismen: Die Loggia ist nicht ausgehöhlt; Dächer sind dünne Platten; der Pool ist eine Schale mit Deckel."),
         "omitted": ("Graphite strokes as bodies, frames, balcony glass on the upper roofs, stair, interior.", "Graphitstriche als Körper, Rahmen, Balkongläser auf den oberen Dächern, Treppe, Innenräume.")},
        NOTES)


if __name__ == "__main__":
    for scale in sys.argv[1:] or ["50", "100", "200", "500"]: paint(int(scale))
