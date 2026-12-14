"""🎨 Slope cantilever house in aquarell: a low bar dug into a 25 % slope carries a long box that shoots 10 m out over the hill, with a row of tiny windows, a glazed loggia front, a swing under it, a pool beside it and one curved red pipe from the slope to its tip."""
import math, sys
from h_kit import *

PALETTE = {
    "render": ("concrete", "paper", 0.95), "shade": ("concrete", "neutral-tint-pale", 0.75), "cool": ("concrete", "shadow-blue", 0.7), "deep": ("concrete", "neutral-tint", 0.45),
    "roof": ("concrete", "neutral-tint-pale", 0.8), "glass": ("glass", "ultramarine-pale", 0.75), "glint": ("glass", "ultramarine", 0.5), "plate": ("glass", "ultramarine-pale", 0.9), "light": ("concrete", "paper", 0.97),
    "door": ("oak", "sepia", 0.4), "oak": ("oak", "yellow-ochre", 0.55), "rope": ("steel", "sepia", 0.3), "pipe": ("red-steel", "alizarin", 0.5),
    "lawn": ("lawn", "sap-green-pale", 0.8), "lawn-d": ("lawn", "sap-green", 0.55), "soil": ("soil", "burnt-sienna-pale", 0.7), "soil-d": ("soil", "sepia", 0.3), "soil-m": ("soil", "burnt-sienna", 0.5),
    "paving": ("paving", "paper", 0.92), "stone": ("paving", "neutral-tint-pale", 0.8), "water": ("water", "ultramarine-pale", 0.7), "wave": ("water", "ultramarine", 0.5),
}
NOTES = ("Painted by hand for the aquarell style on the rig of the slope cantilever house; the realistic model was only read for the slope and its terrace, the levels, the outlines of bar and box, the openings, the pool, the swing and the course of the red pipe.",
         "Von Hand für den Aquarell-Stil auf dem Rig des Hanghauses mit Auskragung gemalt; das realistische Modell wurde nur für den Hang und seine Terrasse, die Höhen, die Umrisse von Riegel und Kasten, die Öffnungen, den Pool, die Schaukel und den Verlauf des roten Rohrs gelesen.")
LOCAL = ((-0.38, -0.2, -0.22), (0.04, 0.02, 0.02), (0.49, 0.21, 0.25), (0.96, 0.36, 0.47), (1.45, 0.47, 0.66), (1.95, 0.55, 0.84), (2.47, 0.58, 0.99), (2.99, 0.58, 1.13), (3.51, 0.54, 1.24), (4.04, 0.46, 1.32), (4.56, 0.34, 1.38), (5.07, 0.19, 1.42), (5.58, 0.0, 1.43))
C, S = math.cos(math.radians(112.68)), math.sin(math.radians(112.68))
PIPE = [(11.6503 + u * C - v * S, -2.1955 + u * S + v * C, -1.0335 + w) for u, v, w in LOCAL]
EYES = [-7.0 + 1.25 * i for i in range(14)]
G = (0.01, 0.008, -0.008, 0.008)
SOUTH = (("hall-glass", -2.2, -0.2), ("bed-glass", 3.3, 6.1), ("master-glass", 6.9, 10.3))
# ✂️ The generalisation named by hand (ceiling of the houses: 75 % of the 1:50 sheet at 1:100, 60 % at 1:200, 40 % at 1:500, per view and for the solids): what each coarser scale leaves out on top of the cuts written into `paint`.
LEFT_OUT = {
    100: {F_: "hall-glass-glint bed-glass-glint master-glass-glint front-glint front-light panel-line water-fall soil-drop", P_: "lawn-contour-? water-light", "model": "rope-b shade-box shade-bar bar-cast roof-shade soffit water-deep path study-glass door eye-n-?[02468]"},
    200: {F_: "rope-b soil-drop cast-tower shade-bar slope-shade door loggia-railing", P_: "bank-up bar-cast path", "model": "rope-b shade-box shade-bar bar-cast roof-shade soffit water-deep path study-glass door eye-[sn]-?[02468] bar-roof soil-cellar loggia-railing", E_: "eye-?[02468]"},
    500: {F_: "bank-west bank-east door cast-tower", P_: "water-deep bar-cast roof-shade bar-roof box-roof bridge-roof", "model": "eye-n-* soil-cellar roof-shade"},
}


def paint(scale):
    p = House("slope-cantilever-house", scale, PALETTE)
    p.brush, at, grain = True, p.at, "granulation" if scale <= 100 else None
    p.terrain += ("terrace", "bank", "pool", "water", "wave", "coping")
    p.floor = -9.0
    k, r = 4 - p.level, (0.25, 0.18, 0.15, 0.14)[p.level]
    bone = lambda name, other: name if name in p.s.bones else other
    # ---- side elevation, the long section of the hill (from z = -8)
    p.wash(E_, "soil", "site", "soil", [(-12, -4.5, K), (2, -4.52), (16, -4.5, K), (16, -3.25, K), (11, -2.0), (6, -0.75, K), (6, 0, K), (3, 0.01), (0, 0, K), (0, 0.75, K), (-4, 1.76), (-8, 2.75), (-12, 3.75, K)], 8, hatch=grain)
    d = 0.1 + 0.05 * k
    p.touch(E_, "lawn", "site", "lawn-d", [(-12, 3.75, K), (-8, 2.75), (-4, 1.76), (0, 0.75, K), (0, 0.75 - d, K), (-4, 1.76 - d), (-8, 2.75 - d), (-12, 3.75 - d, K)], 8.1)
    p.touch(E_, "lawn-down", "site", "lawn-d", [(6, -0.75, K), (11, -2.0), (16, -3.25, K), (16, -3.25 - d, K), (11, -2.0 - d), (6, -0.75 - d, K)], 8.1)
    p.touch(E_, "terrace", "site", "stone", [(0, 0, K), (3, 0.01), (6, 0, K), (6, -0.06 - 0.03 * k, K), (0, -0.06 - 0.03 * k, K)], 8.1)
    if at(1): p.touch(E_, "soil-drop", "site", "soil-d", [(9.5, -4.46), (16, -4.46, K), (16, -3.7), (14.2, -4.0), (12.0, -4.3)], 8.2)
    if at(2): p.touch(E_, "soil-deep", "site", "soil-m", [(-12, -4.47, K), (-12, -3.4), (-6, -3.7), (0, -3.95), (6, -4.1), (10, -4.3), (13, -4.47, K)], 8.05)
    if at(3):
        p.line(E_, "lawn-blade-a", "site", [(-10.4, 3.36), (-10.3, 3.5)], 8.3)
        p.line(E_, "lawn-blade-b", "site", [(13.2, -2.55), (13.3, -2.42)], 8.3)
        p.line(E_, "lawn-blade-c", "site", [(8.4, -1.35), (8.5, -1.22)], 8.3)
    p.rect(E_, "tower", "house", "render", -8, 0, 0, 3.0, (0, (0.012, -0.01), 0, 0), 3)
    p.rect(E_, "box", "house", "render", -8, 2.95, 0.02, 6.65, ((0.015, -0.012, 0.012), 0, 0, (0.012, -0.01)), 3)
    p.rect(E_, "bridge", "cantilever", "render", 0, 2.95, 10, 6.65, ((0.012, -0.015, 0.012), (0.012, -0.01), (0.012, -0.01, 0.012), 0), 3)
    for i, x in enumerate(EYES):
        if at(1) or i % 2 == 0:
            h = 0.2 if at(1) else 0.32
            p.rect(E_, f"eye-{i + 1:02d}", "house" if i < 6 else "cantilever", "glass" if at(3) else "glint", x - h, 4.95 - h + 0.01 * (i % 3), x + h, 4.95 + h + 0.01 * (i % 3), (0.008, 0.006, 0.008, 0.006), 3.01, "glazing")
            if at(3): p.touch(E_, f"eye-{i + 1:02d}-deep", "house" if i < 6 else "cantilever", "glint", [(x - 0.08, 4.77), (x + 0.18, 4.77, K), (x + 0.18, 5.07), (x + 0.04, 4.91)], 3.02)
    if at(1):
        p.touch(E_, "soffit", "cantilever", "deep", [(0.0, 2.96, K), (9.97, 2.96, K), (9.9, 3.12), (5.0, 3.15), (0.0, 3.12, K)], 3.03)
        p.touch(E_, "shade-box", "cantilever", "shade", [(9.25, 3.15), (9.98, 3.15, K), (9.98, 6.6, K), (9.5, 6.5), (9.4, 4.8)], 3.03)
    else: p.touch(E_, "drop", "cantilever", "shade", [(0.1, 3.0, K), (9.95, 3.0, K), (9.95, 6.4, K), (9.0, 6.0), (8.6, 3.8), (0.2, 3.5, K)], 3.03)
    if at(3):
        p.line(E_, "roof-line", "house", [(-7.9, 6.07), (1.0, 6.08), (9.9, 6.07)], 3.04)
        p.wash(E_, "box-light", "house", "light", [(-7.5, 5.6), (-7.0, 6.4), (-6.6, 6.4), (-7.1, 5.5)], 3.04, role="detail")
    p.pipe("pipe", bone("pipe", "site"), "pipe", [(x, y, z, r) for x, y, z in (PIPE if at(2) else PIPE[::2] if at(1) else PIPE[::3])])
    if at(1):
        w = 0.012 * k
        p.pipe("rope-a", bone("swing-seat", "cantilever"), "rope", [(4.0, 2.95, 0.95, w), (4.004, 1.7, 0.95, w), (4.0, 0.5, 0.95, w)], views=(E_, F_))
        p.pipe("rope-b", bone("swing-seat", "cantilever"), "rope", [(4.0, 2.95, 1.45, w), (4.004, 1.7, 1.45, w), (4.0, 0.5, 1.45, w)], views=(F_,))
        s = 0.05 if at(2) else 0.08
        p.pipe("seat", bone("swing-seat", "cantilever"), "oak", [(4.0, 0.5, 0.93, s), (4.0, 0.502, 1.2, s * 1.1), (4.0, 0.5, 1.47, s)], views=(F_,))
        p.touch(E_, "seat", bone("swing-seat", "cantilever"), "oak", [(3.86, 0.45, K), (3.86, 0.55, K), (4.14, 0.55, K), (4.14, 0.45, K)], -0.9)
    p.cast(E_, "ground-dash", "site", [(6.3, -0.83), (9.0, -1.5 + 0.012 * k), (12.4, -2.35), (11.8, -2.2 - 0.045 * k), (7.0, -1.0 - 0.045 * k)])
    # ---- front, from below (x = 16): bar face, tower and the tip of the box above
    p.rect(F_, "slope-far", "site", "lawn", -8, 0, 15, 3.75, ((0.02, -0.02, 0.015), (0.02, -0.02), 0, (0.02, -0.02)), -8)
    p.touch(F_, "bank-west", "site", "lawn-d", [(-8, 0.0, K), (-3, 0.0, K), (-3, 2.4), (-5.5, 2.6), (-8, 2.7, K)], -0.1)
    p.touch(F_, "bank-east", "site", "lawn-d", [(11, 0.0, K), (15, 0.0, K), (15, 2.7, K), (13, 2.6), (11, 2.4)], -0.1)
    p.rect(F_, "slope", "site", "lawn", -8, -3.3, 15, -0.72, (0, (0.02, -0.02), 0, (0.02, -0.02)), 6.5)
    if at(1): p.touch(F_, "slope-shade", "site", "lawn-d", [(-8, -3.25, K), (15, -3.25, K), (15, -1.6), (9, -2.5), (0, -2.75), (-8, -2.6, K)], 6.6)
    p.rect(F_, "terrace", "site", "stone", -8, -0.75, 15, 0.0, (0.006, 0, 0.006, 0), 6)
    if at(1): p.rect(F_, "water", "pool-water", "water", 3.8, -0.6, 10.5, -0.02, (0.006, 0.006, 0.006, 0.006), 6.01, "glazing")
    if at(2): p.touch(F_, "water-fall", "pool-water", "wave", [(7.0, -0.56), (10.46, -0.56, K), (10.46, -0.1), (9.2, -0.35)], 6.02)
    p.rect(F_, "soil", "site", "soil", -8, -4.5, 15, -3.25, (0, (0.02, -0.02), (0.03, -0.03, 0.03), (0.02, -0.02)), 16, hatch=grain)
    if at(1): p.touch(F_, "soil-drop", "site", "soil-d", [(9.5, -4.46), (15, -4.46, K), (15, -3.8), (13.4, -4.05), (11.5, -4.3)], 16.1)
    p.rect(F_, "bar", "house", "render", 3, 0, 11, 3.7, ((0.015, -0.012), (0.012, -0.01), 0, 0), 0)
    p.rect(F_, "tower", "house", "render", -3, 0, 3, 3.0, (0, 0, 0, (0.012, -0.01)), 0)
    for name, z0, z1 in SOUTH:
        p.rect(F_, name, "house", "glass", z0, 0.15, z1, 2.55, G, 0.01, "glazing")
        if at(2): p.touch(F_, name + "-glint", "house", "glint", [(z0 + 0.55 * (z1 - z0), 0.19, K), (z1 - 0.04, 0.19, K), (z1 - 0.04, 2.3, K), (z1 - 0.3 * (z1 - z0), 1.3)], 0.02)
    p.rect(F_, "door", "house", "door", 0.3, 0.15, 1.3, 2.25, (0.006, 0.006, 0, 0.006), 0.01, "texture")
    p.touch(F_, "cast-tower", "house", "cool", [(-2.97, 2.93, K), (2.97, 2.93, K), (4.6, 2.6) if at(1) else (2.97, 2.5), (4.3, 1.2) if at(1) else (2.97, 2.0, K), (1.0, 1.75), (-2.97, 2.1, K)], 0.03)
    if at(1): p.touch(F_, "shade-bar", "house", "shade", [(10.35, 0.03, K), (10.98, 0.03, K), (10.98, 3.65, K), (10.55, 3.55), (10.45, 1.8)], 0.03)
    if at(3):
        p.line(F_, "bar-parapet", "house", [(3.1, 3.41), (7.0, 3.42), (10.9, 3.41)], 0.04)
        p.wash(F_, "master-light", "house", "light", [(7.1, 1.3), (7.45, 2.4), (7.7, 2.4), (7.35, 1.2)], 0.04, role="detail")
    p.rect(F_, "bridge", "cantilever", "render", -3, 2.95, 3, 6.65, ((0.012, -0.01), (0.012, -0.01), (0.01, -0.01), (0.01, -0.012)), 10)
    p.rect(F_, "loggia-shade", "cantilever", "deep", -2.6, 3.35, 2.6, 6.05, (0.008, 0.008, 0.008, 0.008), 10.005, "texture")
    if at(1):
        p.rect(F_, "front-glass-west", "cantilever", "glass", -2.6, 3.35, -1.3, 6.0, G, 10.01, "glazing")
        p.rect(F_, "front-glass-east", "cantilever", "glass", 1.3, 3.35, 2.6, 6.0, G, 10.01, "glazing")
        p.rect(F_, "panel-west", bone("glazing-panel-west", "cantilever"), "glass", -1.27, 3.35, 0.0, 6.0, G, 10.02, "glazing")
        p.rect(F_, "panel-east", bone("glazing-panel-east", "cantilever"), "glass", 0.0, 3.35, 1.27, 6.0, G, 10.02, "glazing")
    else: p.rect(F_, "front-glass", "cantilever", "glass", -2.6, 3.35, 2.6, 6.0, G, 10.01, "glazing")
    p.rect(F_, "loggia-railing", "cantilever", "plate", -2.6, 3.35, 2.6, 4.45, (0.01, 0, 0, 0), 10.03, "glazing")
    if at(2):
        p.touch(F_, "front-glint", "cantilever", "glint", [(1.5, 4.5, K), (2.56, 4.5, K), (2.56, 5.9, K), (2.2, 5.4)], 10.025)
        p.wash(F_, "front-light", "cantilever", "light", [(-2.4, 4.9), (-2.05, 5.9), (-1.8, 5.9), (-2.15, 4.8)], 10.04, role="detail")
        p.line(F_, "panel-line", "cantilever", [(0.0, 4.47), (0.01, 5.2), (0.0, 6.0)], 10.04)
    p.cast(F_, "ground-dash", "site", [(-3.2, 0.0), (0.0, 0.012 * k), (3.4, 0.0), (2.9, -0.045 * k), (-2.6, -0.045 * k)])
    # ---- plan (x downhill to the right)
    p.rect(P_, "lawn", "site", "lawn", -12, -8, 16, 15, ((0.04, -0.04, 0.03), (0.04, -0.04, 0.03), (0.04, -0.04, 0.04), (0.03, -0.04)), -5)
    p.touch(P_, "slope-down", "site", "lawn-d", [(9.0, -7.95), (15.95, -7.95, K), (15.95, 14.95, K), (12.0, 14.95), (13.5, 6.0), (12.5, -2.0)], -4.9)
    p.wash(P_, "terrace", "site", "paving", [(0, -3.0, K), (6, -3.0, K), (6, 11.3, K), (0, 11.3, K)], 0.0, curve=False)
    if at(1):
        p.rect(P_, "path", "site", "paving", 0.6, -8.0, 2.1, -3.0, (0, 0.008, 0, 0.008), 0.0)
        p.touch(P_, "bank-up", "site", "lawn-d", [(-11.95, -7.95, K), (-10.0, -7.95), (-10.6, 3.0), (-10.0, 14.95), (-11.95, 14.95, K)], -4.9)
    p.cast(P_, "ground-box", "site", [(0, -3, K), (1.6, -4.9), (11.4, -4.9), (12.4, -3.6), (12.4, 1.2), (10, 3, K), (10, -3, K)])
    p.rect(P_, "coping", "site", "stone", 2.25, 3.55, 6.0, 10.75, (0.008, 0.008, 0.008, 0.008), 0.01)
    p.rect(P_, "water", "pool-water", "water", 2.5, 3.8, 5.75 if at(1) else 6.0, 10.5, (0.008, (0.008, -0.008), 0.008, (0.008, -0.008)), 0.02, "glazing")
    p.touch(P_, "water-deep", "pool-water", "wave", [(4.2, 3.85), (5.7, 3.85, K), (5.7, 9.0), (5.1, 6.5), (4.6, 4.8)], 0.03)
    if at(2):
        p.touch(P_, "wave-a", "pool-water", "wave", [(3.0, 8.4), (3.25, 9.2), (3.0, 10.0), (3.1, 9.2)], 0.03)
        p.wash(P_, "water-light", "pool-water", "light", [(2.9, 4.4), (3.5, 5.8), (3.9, 5.6), (3.3, 4.2)], 0.04, role="detail")
        for i, x in enumerate((-10.0, 8.5, 11.0, 13.5) if at(3) else (-10.0, 11.0)): p.line(P_, f"lawn-contour-{i + 1}", "site", [(x, -7.6), (x + 0.3, 0.0), (x - 0.2, 7.0), (x + 0.1, 14.6)], -4.8)
    p.rect(P_, "bar", "house", "render", -8, 3, 0, 11, ((0.012, -0.01), 0, (0.012, -0.01), (0.012, -0.01)), 3.7)
    p.touch(P_, "bar-roof", "house", "roof", [(-7.6, 3.0, K), (-0.4, 3.0, K), (-0.4, 10.6, K), (-7.6, 10.6, K)], 3.71, hatch=grain)
    p.touch(P_, "bar-cast", "house", "cool", [(-7.97, 3.02, K), (-0.03, 3.02, K), (-0.03, 4.4), (-4.0, 4.7), (-7.97, 4.5, K)], 3.72)
    p.rect(P_, "box", "house", "render", -8, -3, 0.02, 3, ((0.012, -0.01), 0, (0.012, -0.01), (0.012, -0.01)), 6.65)
    p.rect(P_, "bridge", "cantilever", "render", 0, -3, 10, 3, ((0.012, -0.012, 0.01), (0.012, -0.01), (0.01, -0.012, 0.012), 0), 6.65)
    p.touch(P_, "box-roof", "house", "roof", [(-7.6, -2.6, K), (0.02, -2.6, K), (0.02, 2.6, K), (-7.6, 2.6, K)], 6.66, hatch=grain)
    p.touch(P_, "bridge-roof", "cantilever", "roof", [(0, -2.6, K), (9.75, -2.6, K), (9.75, 2.6, K), (0, 2.6, K)], 6.66, hatch=grain)
    p.touch(P_, "roof-shade", "cantilever", "shade", [(3.0, -2.55), (9.7, -2.55, K), (9.7, 0.5), (8.0, -1.2), (5.5, -2.1)], 6.67)
    if at(3):
        p.wash(P_, "roof-light", "house", "light", [(-7.0, 0.3), (-6.3, 2.0), (-5.0, 2.1), (-5.7, 0.4)], 6.68, role="detail")
        p.line(P_, "parapet-line", "house", [(-7.6, -2.6), (-7.59, 0.0), (-7.6, 2.6, K), (1.0, 2.61), (9.75, 2.6)], 6.68)
    # ---- the model
    e = (0.12, 0.08, 0.05, 0.05)[p.level]
    p.rings("slope-up", "site", "lawn", [(-10, -4.5, 3.5, 1.9, 11.4), (-10, -4.3, 3.5, 2.0, 11.5), (-10, 2.75, 3.5, 2.0, 11.5), (-11, 3.25, 3.5, 1.0, 11.5), (-11.9, 3.7, 3.5, 0.1, 11.4)], role="ground")
    for name, z in (("slope-west", -5.5), ("slope-east", 13.0)):
        h = 2.5 if z < 0 else 2.0
        p.rings(name, "site", "lawn", [(-4, -4.5, z, 3.9, h - 0.1), (-4, -4.3, z, 4.0, h), (-4, 0.75, z, 4.0, h), (-6, 1.75, z, 2.0, h), (-7.9, 2.7, z, 0.1, h - 0.1)], role="ground")
    p.lump("soil", "site", "soil", (-8, 0), (-4.5, -0.25), (3.05, 11), role="ground", ease=e)
    p.lump("soil-cellar", "site", "soil", (-8, 0), (-4.5, -3.15), (-3, 3.05), role="ground", ease=e)
    p.lump("terrace", "site", "lawn", (0, 6), (-4.5, -0.02), (-8, 15), role="ground", ease=e)
    p.rings("slope-down", "site", "lawn", [(11, -4.5, 3.5, 4.9, 11.4), (11, -4.3, 3.5, 5.0, 11.5), (11, -3.25, 3.5, 5.0, 11.5), (8.5, -2.0, 3.5, 2.5, 11.5), (6.1, -0.8, 3.5, 0.1, 11.4)], role="ground")
    p.lid("terrace-paving", "site", "paving", (0, 6), (-3.0, 11.3), 0.0, proud=0.02, thick=0.08, solid="ground")
    if at(1): p.lid("path", "site", "paving", (0.6, 2.1), (-7.95, -3.0), 0.0, proud=0.02, thick=0.08, solid="ground")
    p.lid("water", "pool-water", "water", (2.5, 5.9), (3.8, 10.5), 0.0, proud=0.05, thick=0.1, solid="ground")
    if at(1): p.lid("water-deep", "pool-water", "wave", (4.2, 5.7), (3.9, 8.5), 0.05, proud=0.015, thick=0.04, solid="ground")
    p.lump("bar", "house", "render", (-8, 0), (-0.25, 3.7), (3.0, 11), role="body", ease=e)
    p.lump("tower", "house", "render", (-8, 0), (-3.15, 3.0), (-3, 3.02), role="body", ease=e)
    p.lump("box", "house", "render", (-8, 7.5 if at(1) else 10), (2.95, 6.65), (-3, 3), role="body", ease=e, swell=(0.0, 0.015))
    thick, proud = (0.2, 0.12, 0.08, 0.08)[p.level], (0.1, 0.05, 0.03, 0.03)[p.level]
    if at(1):
        p.lump("loggia-floor", "cantilever", "render", (7.4, 10), (2.95, 3.35), (-3, 3), role="body", ease=0.03)
        p.lump("loggia-roof", "cantilever", "render", (7.4, 10), (6.05, 6.65), (-3, 3), role="body", ease=0.03)
        p.lump("loggia-west", "cantilever", "render", (7.4, 10), (3.3, 6.1), (-3, -2.6), role="body", ease=0.03)
        p.lump("loggia-east", "cantilever", "render", (7.4, 10), (3.3, 6.1), (2.6, 3), role="body", ease=0.03)
        p.pane("front-glass-west", "cantilever", "glass", "e", -2.6, -1.3, 3.35, 6.05, 7.56, proud=0.03, thick=0.08)
        p.pane("front-glass-east", "cantilever", "glass", "e", 1.3, 2.6, 3.35, 6.05, 7.56, proud=0.03, thick=0.08)
        p.pane("panel-west", bone("glazing-panel-west", "cantilever"), "glass", "e", -1.27, 0.0, 3.35, 6.05, 7.49, proud=0.03, thick=0.06)
        p.pane("panel-east", bone("glazing-panel-east", "cantilever"), "glass", "e", 0.0, 1.27, 3.35, 6.05, 7.49, proud=0.03, thick=0.06)
        p.pane("loggia-railing", "cantilever", "plate", "e", -2.6, 2.6, 3.35, 4.45, 9.9, proud=0.0, thick=0.05)
        p.lump("soffit", "cantilever", "deep", (0.06, 9.94), (2.9, 2.96), (-2.94, 2.94), ease=0.02)
        p.pane("shade-box", "cantilever", "shade", "s", 9.3, 9.97, 3.0, 6.6, -3.0, proud=0.02, thick=0.06, solid="texture")
        p.pane("shade-bar", "house", "shade", "e", 10.35, 10.97, 0.05, 3.65, 0.0, proud=0.02, thick=0.06, solid="texture")
        p.pane("study-glass", "house", "glass", "w", -0.2, 1.4, 4.25, 5.55, -8.0, proud=proud, thick=thick)
        p.lid("bar-cast", "house", "cool", (-7.9, -0.1), (3.05, 4.5), 3.72, proud=0.012, thick=0.05)
    else: p.pane("front-glass", "cantilever", "glass", "e", -2.6, 2.6, 3.35, 6.05, 10.0, proud=proud, thick=thick)
    p.lid("bar-roof", "house", "roof", (-7.6, -0.4), (3.05, 10.6), 3.7, proud=0.02, thick=0.08)
    p.lid("box-roof", "house", "roof", (-7.6, 9.75), (-2.6, 2.6), 6.65, proud=0.02, thick=0.08)
    p.lid("roof-shade", "cantilever", "shade", (4.0, 9.7), (-2.55, -0.6), 6.67, proud=0.02, thick=0.05)
    for name, z0, z1 in SOUTH: p.pane(name, "house", "glass", "e", z0, z1, 0.15, 2.55, 0.0, proud=proud, thick=thick)
    p.pane("door", "house", "door", "e", 0.3, 1.3, 0.15, 2.25, 0.0, proud=proud, thick=thick, solid="body")
    for i, x in enumerate(EYES):
        if at(1) or i % 2 == 0:
            h = 0.2 if at(1) else 0.32
            for face, z in (("s", -3.0), ("n", 3.0)): p.pane(f"eye-{face}-{i + 1:02d}", "house" if i < 6 else "cantilever", "glint", face, x - h, x + h, 4.95 - h, 4.95 + h, z, proud=proud, thick=thick)
    rich = at(2)
    p.leave(LEFT_OUT.get(scale, {}))
    p.finish(
        {"essence": ("The hill is a sienna section with a green edge that steps down to a pale terrace and falls on; a white box of bare paper in a light pencil line lies on a low white bar and shoots 10 m out over the slope, a dark touch under it and a cool blue shadow on the bar. The bridge wall keeps its row of small deep-blue touches, the tip is an ultramarine pane in a shaded loggia behind a pale railing plate; under the box hang two sepia threads with an ochre seat, beside the bar lies the pool as a blue pad, and one alizarin brush line bends from the slope up to the tip.", "Der Hang ist ein Siena-Schnitt mit grünem Rand, der zu einer hellen Terrasse abstuft und weiter fällt; ein weisser Kasten aus blankem Papier in leichter Bleistiftlinie liegt auf einem niedrigen weissen Riegel und schiesst 10 m über den Hang hinaus, ein dunkler Tupfer darunter und ein kühler blauer Schatten auf dem Riegel. Die Brückenwand behält ihre Reihe kleiner tiefblauer Tupfer, die Spitze ist eine Ultramarinscheibe in einer verschatteten Loggia hinter einer hellen Brüstungsplatte; unter dem Kasten hängen zwei Sepiafäden mit Ockersitz, neben dem Riegel liegt der Pool als blaues Feld, und ein Alizarin-Pinselstrich biegt sich vom Hang zur Spitze hinauf."),
         "proportions": (f"Plot 28 x 23 m, 25 % slope, terrace 6 m deep; bar 8 x 14 m to 3.7 m; box 6 x 18 m from 2.95 to 6.65 m, 10 m of it free; pipe painted {round(2 * r, 2)} m thick; bridge windows painted " + ("0.4 m." if at(1) else "0.64 m, every second one."), f"Grundstück 28 x 23 m, 25 % Gefälle, Terrasse 6 m tief; Riegel 8 x 14 m bis 3,7 m; Kasten 6 x 18 m von 2,95 bis 6,65 m, davon 10 m frei; Rohr {str(round(2 * r, 2)).replace('.', ',')} m dick gemalt; Brückenfenster " + ("0,4 m gemalt." if at(1) else "0,64 m gemalt, jedes zweite.")),
         "simplified": ("Wall build-ups are one wash; frames are single pencil strokes; the slope is one section wash and one green edge, in the plan two greens with contour strokes; the pool is a pad with one deep touch." if rich else "Each mass is one wash; glass is one pad per opening; the slope is one section and one green edge; the pool is one pad.", "Wandaufbauten sind eine Lavierung; Rahmen sind einzelne Bleistiftstriche; der Hang ist eine Schnittlavierung und ein grüner Rand, im Grundriss zwei Grün mit Höhenstrichen; der Pool ist ein Feld mit einem tiefen Tupfer." if rich else "Jede Masse ist eine Lavierung; Glas ist ein Feld je Öffnung; der Hang ist ein Schnitt und ein grüner Rand; der Pool ist ein Feld."),
         "omitted": ("Glazing frames, pool steps and gutter, cellar, interior, the study window (north face, in none of the three views)." if rich else "Frames, pool steps and gutter, cellar, the study window" + ("." if at(1) else ", the swing, the path, the sliding panels as separate panes."), "Verglasungsrahmen, Pooltreppe und Rinne, Keller, Innenräume, das Studierfenster (Nordseite, in keiner der drei Ansichten)." if rich else "Rahmen, Pooltreppe und Rinne, Keller, das Studierfenster" + ("." if at(1) else ", die Schaukel, der Weg, die Schiebeflügel als eigene Scheiben."))},
        {"essence": ("The hill is built of soft wedges around a soil block: up-slope, two side banks, the flat terrace and the down-slope; on it the low bar, the tower and the long box" + (", its tip an open loggia frame with fixed panes, two sliding panels on their bones and the railing plate" if at(1) else " closed with one pane at the tip") + "; the bridge windows are deep blue pads on both sides, the pool a blue lid, the pipe one soft red loop" + (", the swing two threads and a seat on its bone." if at(1) else "."), "Der Hang ist aus weichen Keilen um einen Erdblock gebaut: Oberhang, zwei Seitenböschungen, die ebene Terrasse und der Unterhang; darauf der niedrige Riegel, der Turm und der lange Kasten" + (", seine Spitze ein offener Loggiarahmen mit festen Scheiben, zwei Schiebeflügeln an ihren Knochen und der Brüstungsplatte" if at(1) else ", an der Spitze mit einer Scheibe geschlossen") + "; die Brückenfenster sind tiefblaue Felder auf beiden Seiten, der Pool ein blauer Deckel, das Rohr eine weiche rote Schlaufe" + (", die Schaukel zwei Fäden und ein Sitz an ihrem Knochen." if at(1) else ".")),
         "proportions": (f"As the drawing of this scale; panes {thick} m thick and {proud} m proud; pipe {round(2 * r, 2)} m thick.", f"Wie die Zeichnung dieses Massstabs; Scheiben {thick} m dick und {proud} m vorstehend; Rohr {round(2 * r, 2)} m dick.".replace("0.", "0,")),
         "simplified": ("The slope wedges are lofts of a few level rings; roofs are lids; the pool is a lid, not a basin.", "Die Hangkeile sind Lofts aus wenigen Höhenringen; Dächer sind Deckel; der Pool ist ein Deckel, kein Becken."),
         "omitted": ("Graphite strokes as bodies, frames, cellar, pool steps and gutter.", "Graphitstriche als Körper, Rahmen, Keller, Pooltreppe und Rinne.")},
        NOTES)


if __name__ == "__main__":
    for scale in sys.argv[1:] or ["50", "100", "200", "500"]: paint(int(scale))
