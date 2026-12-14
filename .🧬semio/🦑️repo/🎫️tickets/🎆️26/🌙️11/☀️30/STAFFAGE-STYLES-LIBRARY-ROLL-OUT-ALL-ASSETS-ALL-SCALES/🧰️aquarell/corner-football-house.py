"""🎨 Corner football house in aquarell: a white upper storey follows the 75 degree street corner and reaches 8 m over carport and entrance with two rows of tiny windows; the whole roof is a football pitch in a cage of curved turquoise pipes with a net, a swing hangs under the cantilever and a plunge pool lies in the side garden."""
import math, sys
from h_kit import *

PALETTE = {
    "render": ("render", "paper", 0.95), "shade": ("render", "neutral-tint-pale", 0.75), "cool": ("render", "shadow-blue", 0.7), "deep": ("concrete", "neutral-tint", 0.45), "concrete": ("concrete", "neutral-tint-pale", 0.85),
    "roof": ("roof-gravel", "neutral-tint-pale", 0.8), "turf": ("roof-turf", "sap-green", 0.6), "turf-d": ("roof-turf", "sap-green", 0.45), "glass": ("glass", "ultramarine-pale", 0.75), "glint": ("glass", "ultramarine", 0.5), "plate": ("glass", "ultramarine-pale", 0.9), "light": ("render", "paper", 0.97),
    "door": ("timber", "sepia", 0.4), "timber": ("timber", "yellow-ochre", 0.55), "rope": ("rope", "sepia", 0.3), "pipe": ("steel-turquoise", "ultramarine", 0.45), "net": ("net", "shadow-blue", 0.9), "goal": ("steel-white", "paper", 0.97),
    "lawn": ("lawn", "sap-green-pale", 0.8), "lawn-d": ("lawn", "sap-green", 0.55), "soil": ("soil", "burnt-sienna-pale", 0.7), "soil-d": ("soil", "sepia", 0.3), "soil-m": ("soil", "burnt-sienna", 0.5),
    "paving": ("paving", "paper", 0.92), "asphalt": ("paving", "neutral-tint", 0.4), "gravel": ("gravel", "neutral-tint-pale", 0.88), "water": ("water", "ultramarine-pale", 0.7), "wave": ("water", "ultramarine", 0.5),
}
NOTES = ("Painted by hand for the aquarell style on the rig of the corner football house; the realistic model was only read for the plot and its street corner, the levels, the outlines of ground storey, annex and upper storey, the openings, the roof pitch, its goals and cage, the spiral stair, the swing and the pool. The palette of the style has no turquoise: the pipes are painted in ultramarine, its nearest pigment.",
         "Von Hand für den Aquarell-Stil auf dem Rig des Eckhauses mit Fussballfeld gemalt; das realistische Modell wurde nur für das Grundstück und seine Strassenecke, die Höhen, die Umrisse von Erdgeschoss, Anbau und Obergeschoss, die Öffnungen, das Dachspielfeld, seine Tore und den Käfig, die Wendeltreppe, die Schaukel und den Pool gelesen. Die Palette des Stils kennt kein Türkis: Die Rohre sind in Ultramarin gemalt, dem nächsten Pigment.")
ARCH = ((0.0, -7.4), (0.75, -7.25), (1.32, -6.95), (1.78, -6.38), (2.15, -5.61), (2.45, -4.62), (2.67, -3.43), (2.8, -2.0), (2.84, 0.0), (2.8, 2.0), (2.67, 3.43), (2.45, 4.62), (2.15, 5.61), (1.78, 6.38), (1.32, 6.95), (0.75, 7.25), (0.0, 7.4))
G = (0.01, 0.008, -0.008, 0.008)
SKEW = 3.97 / 15.2
nose = lambda z, x=28.4: x - (z + 7.6) * SKEW
# ✂️ The generalisation named by hand (ceiling of the houses: 75 % of the 1:50 sheet at 1:100, 60 % at 1:200, 40 % at 1:500, per view and for the solids): what each coarser scale leaves out on top of the cuts written into `paint`.
LEFT_OUT = {
    100: {E_: "eye-[12]-?[02468]", F_: "living-glint living-mullion front-glint front-light soil-deep annex-shade fin rope-east wall-end-west wall-end-east", P_: "lawn-east water-light pitch-circle pitch-box-north pitch-box-south purlin-west purlin-east ridge", "model": "eye-[sn]-[12]-?[02468]"},
    200: {E_: "soffit-north soil-drop", F_: "annex-shade rope-east wall-end-west wall-end-east soil-drop", P_: "roof-railing goal-north goal-south annex-cast lawn-drop", "model": "eye-n-[12]-?[37] parapet-west parapet-east parapet-north fin rope-east roof-railing loggia-railing"},
    500: {F_: "wall-end-west wall-end-east door cast-storey loggia-railing roof-railing rib-4", P_: "lawn-drop annex-cast water-deep pitch-shade coping annex-roof terrace"},
}


def paint(scale):
    p = House("corner-football-house", scale, PALETTE)
    p.brush, at, grain = True, p.at, "granulation" if scale <= 100 else None
    p.terrain += ("forecourt", "terrace", "coping", "water", "wave", "kerb", "pool")
    k, r = 4 - p.level, (0.2, 0.11, 0.08, 0.07)[p.level]
    bone = lambda name, other: name if name in p.s.bones else other
    ribs = [0.2 + 22.6 * i / 6 for i in range(7)] if at(1) else [0.2, 7.73, 15.27, 22.8]
    eye, step = (0.2, 1) if at(2) else (0.2, 2) if at(1) else (0.32, 4)
    # ---- side elevation, along the west street (z = -7.6 face)
    p.rect(E_, "soil", "site", "soil", -9, -3, 40.57, -0.15, ((0.02, -0.02, 0.015, -0.01), (0.04, -0.03), (-0.05, 0.04, -0.04), (0.04, -0.03)), 17.1, hatch=grain)
    p.touch(E_, "street", "site", "asphalt", [(-9, -0.15, K), (15, -0.14), (40.57, -0.15, K), (40.57, -0.3 - 0.03 * k, K), (15, -0.31 - 0.03 * k), (-9, -0.3 - 0.03 * k, K)], 17.2)
    p.rect(E_, "lawn", "site", "lawn-d", -9, -0.15, 35.62, 0.0, ((0.006, -0.006), 0, 0, 0), 13.3, "texture")
    if at(1): p.touch(E_, "soil-drop", "site", "soil-d", [(33, -2.96), (40.57, -2.96, K), (40.57, -1.8), (38.6, -2.2), (35.8, -2.7)], 17.3)
    if at(2): p.touch(E_, "soil-deep", "site", "soil-m", [(-9, -2.97, K), (-9, -2.1), (3, -1.95), (15, -2.2), (27, -2.0), (40.57, -2.15), (40.57, -2.97, K)], 17.15)
    p.rect(E_, "ground-storey", "house", "render", 3, 0, 20.4, 2.95, (0, (0.012, -0.01), 0, (0.012, -0.01)), 7.6)
    for name, x0, x1, y0, y1 in (("west-glass-1", 4.3, 6.7, 1.05, 2.45), ("west-glass-2", 8.35, 9.15, 1.75, 2.35), ("west-glass-3", 14.35, 16.75, 1.05, 2.45)):
        if at(1) or x1 - x0 > 1: p.rect(E_, name, "house", "glass", x0, y0, x1, y1, G, 7.61, "glazing")
        if at(2) and x1 - x0 > 1: p.touch(E_, name + "-glint", "house", "glint", [(x0 + 1.3, y0 + 0.04, K), (x1 - 0.04, y0 + 0.04, K), (x1 - 0.04, y1 - 0.3, K), (x1 - 0.7, y0 + 0.7)], 7.62)
    p.touch(E_, "cast-storey", "house", "cool", [(3.03, 2.93, K), (20.37, 2.93, K), (20.37, 1.7 if at(1) else 2.2, K), (14, 2.3 if at(1) else 2.5), (8, 2.45 if at(1) else 2.6), (3.03, 2.5 if at(1) else 2.65, K)], 7.63)
    p.rect(E_, "upper", "house", "render", 0, 2.75, 20.42, 7.85, ((0.02, -0.015, 0.012, -0.01), 0, (0.012, -0.01), (0.012, -0.01)), 7.6)
    p.rect(E_, "bridge", "south-cantilever", "render", 20.4, 2.75, 28.4, 7.85, ((0.012, -0.01), (0.012, -0.01), (0.012, -0.01), 0), 7.6)
    for row, y in enumerate((4.6, 5.5)):
        for i in range(0, 20, step):
            x = 1.8 + 1.2 * i
            if x < 25.5: p.rect(E_, f"eye-{row + 1}-{i + 1:02d}", "house" if x < 20.4 else "south-cantilever", "glint", x - eye, y - eye + 0.01 * (i % 3), x + eye, y + eye + 0.01 * (i % 3), (0.008, 0.006, 0.008, 0.006), 7.61, "glazing")
    if at(1):
        p.touch(E_, "soffit", "south-cantilever", "deep", [(20.4, 2.76, K), (28.37, 2.76, K), (28.3, 2.92), (24.0, 2.95), (20.4, 2.92, K)], 7.62)
        p.touch(E_, "soffit-north", "house", "deep", [(0.03, 2.76, K), (3.0, 2.76, K), (3.0, 2.92, K), (1.5, 2.95), (0.1, 2.92)], 7.62)
        p.touch(E_, "shade-bridge", "south-cantilever", "shade", [(27.65, 2.95), (28.38, 2.95, K), (28.38, 7.8, K), (27.9, 7.7), (27.8, 5.2)], 7.62)
    else: p.touch(E_, "drop", "south-cantilever", "shade", [(20.5, 2.8, K), (28.35, 2.8, K), (28.35, 7.5, K), (27.3, 7.0), (26.9, 3.7), (20.6, 3.3, K)], 7.62)
    if at(3):
        p.line(E_, "parapet-line", "house", [(0.1, 6.77), (14.0, 6.78), (28.3, 6.77)], 7.63)
        p.wash(E_, "upper-light", "house", "light", [(0.5, 6.0), (1.0, 7.5), (1.4, 7.5), (0.9, 5.9)], 7.63, role="detail")
        p.line(E_, "lawn-blade-a", "site", [(-6.2, 0.0), (-6.12, 0.12)], 13.4)
        p.line(E_, "lawn-blade-b", "site", [(31.6, 0.0), (31.7, 0.13)], 13.4)
    p.wash(E_, "net", "house", "net", [(0.2, 7.85, K), (0.19, 9.6), (0.4, 10.4), (1.2, 10.69), (11.5, 10.71), (21.8, 10.69), (22.6, 10.4), (22.81, 9.6), (22.8, 7.85, K)], 7.4, role="glazing")
    for i, x in enumerate(ribs): p.rect(E_, f"rib-{i + 1}", "house", "pipe", x - r, 7.85, x + r, 10.75, (0, 0.006, 0, -0.006), 7.41 + 0.001 * i)
    p.cast(E_, "ground-dash", "site", [(20.2, 0.0), (24.5, 0.012 * k), (29.0, 0.0), (28.6, -0.045 * k), (20.8, -0.045 * k)])
    # ---- front, from the corner street (the nose of the upper storey nearest)
    p.rect(F_, "soil", "site", "soil", -17.1, -3, 19.6, -0.15, ((0.02, -0.02, 0.015), (0.04, -0.03), (0.04, -0.05, 0.04), (0.03, -0.04)), 40.57, hatch=grain)
    p.touch(F_, "street", "site", "asphalt", [(-17.1, -0.15, K), (0, -0.14), (19.6, -0.15, K), (19.6, -0.3 - 0.03 * k, K), (0, -0.31 - 0.03 * k), (-17.1, -0.3 - 0.03 * k, K)], 40.6)
    p.rect(F_, "lawn", "site", "lawn-d", -13.3, -0.15, 19.6, 0.0, ((0.006, -0.006), 0, 0, 0), 35.6, "texture")
    if at(1): p.touch(F_, "soil-drop", "site", "soil-d", [(13, -2.96), (19.6, -2.96, K), (19.6, -1.8), (17.9, -2.2), (15.5, -2.7)], 40.7)
    if at(2): p.touch(F_, "soil-deep", "site", "soil-m", [(-17.1, -2.97, K), (-17.1, -2.05), (-8, -2.2), (1, -1.95), (10, -2.15), (19.6, -2.0), (19.6, -2.97, K)], 40.58)
    p.rect(F_, "annex", "house", "render", 7.6, 0, 11.6, 3.7, ((0.01, -0.01), (0.012, -0.01), 0, 0), 16.33)
    p.rect(F_, "annex-glass", "house", "glass", 8.8, 1.05, 10.0, 2.45, G, 16.34, "glazing")
    if at(1): p.touch(F_, "annex-shade", "house", "shade", [(11.0, 0.05), (11.58, 0.05, K), (11.58, 3.65, K), (11.2, 3.55), (11.1, 1.8)], 16.35)
    p.rect(F_, "ground-storey", "house", "render", -7.6, 0, 7.6, 2.95, (0, (0.012, -0.01), 0, (0.012, -0.01)), 16.4)
    p.rect(F_, "door", "house", "door", -1.95, 0.15, -0.85, 2.35, (0.006, 0.006, 0, 0.006), 16.41, "texture")
    p.rect(F_, "living-glass", "house", "glass", 1.2, 0.15, 6.2, 2.55, G, 16.41, "glazing")
    if at(1): p.rect(F_, "hall-glass", "house", "glass", -0.7, 0.15, -0.3, 2.35, (0.006, 0.006, 0.006, 0.006), 16.41, "glazing")
    p.touch(F_, "cast-storey", "house", "cool", [(-7.57, 2.93, K), (7.57, 2.93, K), (7.57, 1.3 if at(1) else 1.9, K), (2.5, 1.75 if at(1) else 2.2), (-3.0, 2.0 if at(1) else 2.4), (-7.57, 2.15 if at(1) else 2.5, K)], 16.43)
    if at(2):
        p.touch(F_, "living-glint", "house", "glint", [(4.0, 0.19, K), (6.16, 0.19, K), (6.16, 2.2, K), (5.4, 1.5), (4.6, 0.7)], 16.42)
        p.line(F_, "living-mullion", "house", [(3.7, 0.15), (3.71, 1.3), (3.7, 2.55)], 16.44)
    p.rect(F_, "bridge", "south-cantilever", "render", -7.6, 2.75, 7.6, 6.75, ((0.015, -0.012, 0.012), 0, (0.012, -0.01, 0.01), 0), 28.4)
    p.rect(F_, "loggia-shade", "south-cantilever", "deep", -7.2, 3.4, 7.2, 6.2, (0.008, 0.008, 0.008, 0.008), 28.405, "texture")
    for i in range(6 if at(2) else 2):
        z0, z1 = ((-7.2, -4.84, -2.48, 0.12, 2.48, 4.84)[i], (-4.84, -2.48, -0.12, 2.48, 4.84, 7.2)[i]) if at(2) else ((-7.2, 0.12)[i], (-0.12, 7.2)[i])
        p.rect(F_, f"front-glass-{i + 1}", "south-cantilever", "glass", z0 + 0.03, 3.4, z1 - 0.03, 6.15, G, 28.41, "glazing")
    p.rect(F_, "loggia-railing", "south-cantilever", "plate", -7.2, 3.4, 7.2, 4.5, (0.01, 0, 0, 0), 28.43, "glazing")
    p.rect(F_, "roof-railing", "south-cantilever", "plate", -7.2, 6.75, 7.2, 7.85, (0.01, 0.006, 0, 0.006), 28.43, "glazing")
    for name, z in (("wall-end-west", -7.4), ("wall-end-east", 7.4)): p.rect(F_, name, "south-cantilever", "render", z - 0.2, 6.7, z + 0.2, 7.85, (0.006, 0, 0, 0), 28.4)
    if at(2):
        p.touch(F_, "front-glint", "south-cantilever", "glint", [(5.2, 4.55, K), (7.16, 4.55, K), (7.16, 6.0, K), (6.4, 5.5)], 28.42)
        p.wash(F_, "front-light", "south-cantilever", "light", [(-4.5, 4.9), (-4.15, 5.95), (-3.9, 5.95), (-4.25, 4.8)], 28.44, role="detail")
        p.rect(F_, "fin", "south-cantilever", "render", -0.12, 3.4, 0.12, 6.2, (0, 0, 0, 0), 28.42)
    p.wash(F_, "net", "house", "net", [(z, 7.85 + h, K) if h == 0 else (z, 7.85 + h) for h, z in ARCH], 22.7, role="glazing")
    for i, x in enumerate(ribs): p.pipe(f"rib-{i + 1}", "house", "pipe", [(x, 7.85 + h, z * 1.008, r) for h, z in (ARCH if at(2) else ARCH[::2])], views=(F_,) if x == ribs[-1] else ())
    p.pipe("spiral-column", "south-cantilever", "pipe", [(26.05, 3.4, -5.6, r), (26.06, 5.6, -5.6, r), (26.05, 7.25, -5.6, r), (26.14, 7.46, -5.63, r), (26.39, 7.64, -5.73, r), (26.78, 7.76, -5.86, r), (27.22, 7.8, -6.03, r)] if at(1) else [(26.05, 3.4, -5.6, r), (26.06, 5.6, -5.6, r), (26.05, 7.8, -5.6, r)], views=(F_,))
    p.depth[F_]["spiral-column"] = 28.42
    hoop = [(26.06 + 1.25 * math.cos(math.radians(a)), 7.8, -5.6 + 1.25 * math.sin(math.radians(a)), r * 0.8) for a in range(-20, 250, 30 if at(1) else 45)]
    p.pipe("spiral-hoop", "south-cantilever", "pipe", hoop, views=(P_,))
    if at(1):
        w = 0.012 * k
        p.pipe("rope-west", bone("swing-seat", "south-cantilever"), "rope", [(22.0, 2.75, 3.28, w), (22.004, 1.6, 3.28, w), (22.0, 0.5, 3.28, w)], views=(E_, F_))
        p.pipe("rope-east", bone("swing-seat", "south-cantilever"), "rope", [(22.0, 2.75, 3.72, w), (22.004, 1.6, 3.72, w), (22.0, 0.5, 3.72, w)], views=(F_,))
        s = 0.05 if at(2) else 0.08
        p.pipe("seat", bone("swing-seat", "south-cantilever"), "timber", [(22.0, 0.5, 3.23, s), (22.0, 0.502, 3.5, s * 1.1), (22.0, 0.5, 3.77, s)], views=(F_,))
        p.touch(E_, "seat", bone("swing-seat", "south-cantilever"), "timber", [(21.86, 0.45, K), (21.86, 0.55, K), (22.14, 0.55, K), (22.14, 0.45, K)], -3.2)
    p.cast(F_, "ground-dash", "site", [(-7.9, 0.0), (0.0, 0.012 * k), (8.2, 0.0), (7.6, -0.045 * k), (-7.2, -0.045 * k)])
    # ---- plan (x to the right, the corner street on the right and at the bottom)
    p.wash(P_, "street", "site", "asphalt", [(-9, -17.1, K), (15, -17.14), (40.57, -17.1, K), (35.6, 1.3), (30.74, 19.6, K), (26.6, 19.6, K), (31.0, 3.2), (35.4, -13.1, K), (13, -13.13), (-9, -13.1, K)], -1)
    p.wash(P_, "lawn", "site", "lawn", [(-9, -13.3, K), (13, -13.33), (35.62, -13.3, K), (31.2, 3.2), (26.8, 19.6, K), (9, 19.63), (-9, 19.6, K), (-9.03, 3.0)], -0.5)
    p.touch(P_, "lawn-drop", "site", "lawn-d", [(18, -13.25), (35.5, -13.25, K), (33.6, -6.0), (30, -9.5), (24, -12.2)], -0.49)
    p.touch(P_, "forecourt", "site", "gravel", [(20.5, -7.6, K), (34.09, -7.6, K), (31.5, 2.0, K), (17.9, 2.0, K)], -0.4)
    p.touch(P_, "terrace", "site", "paving", [(3, 7.6, K), (9.6, 7.6, K), (9.6, 12.6, K), (3, 12.6, K)], -0.4)
    if at(2): p.touch(P_, "lawn-east", "site", "lawn-d", [(-7.6, 9.0), (-4.2, 15.5), (-2.0, 11.0), (-4.4, 7.2)], -0.49)
    p.cast(P_, "ground-house", "site", [(0, -7.6, K), (1.8, -9.6), (29.6, -9.6), (30.4, -8.0), (27.0, 5.5), (24.43, 7.6, K), (28.4, -7.6, K)])
    p.rect(P_, "coping", "site", "paving", 4.3, 8.8, 8.7, 11.6, (0.008, 0.008, 0.008, 0.008), 0.0)
    p.rect(P_, "water", "pool-water", "water", 4.5, 9.0, 8.5, 11.4, (0.008, 0.008, 0.008, 0.008), 0.01, "glazing")
    p.touch(P_, "water-deep", "pool-water", "wave", [(6.6, 9.05), (8.45, 9.05, K), (8.45, 10.8), (7.8, 9.9)], 0.02)
    if at(2): p.wash(P_, "water-light", "pool-water", "light", [(4.8, 9.9), (5.4, 10.8), (6.0, 10.7), (5.4, 9.8)], 0.03, role="detail")
    p.rect(P_, "annex", "house", "render", 9.6, 7.5, 16.33, 11.6, (0, (0.012, -0.01), (0.01, -0.01), (0.012, -0.01)), 3.7)
    p.touch(P_, "annex-roof", "house", "roof", [(10.0, 7.6, K), (15.93, 7.6, K), (15.93, 11.2, K), (10.0, 11.2, K)], 3.71, hatch=grain)
    p.touch(P_, "annex-cast", "house", "cool", [(10.02, 7.62, K), (15.9, 7.62, K), (15.9, 8.8), (13.0, 9.1), (10.02, 8.9, K)], 3.72)
    p.wash(P_, "upper", "house", "render", [(0, -7.6, K), (10, -7.61), (20.4, -7.6, K), (20.4 - 15.2 * SKEW, 7.6, K), (8, 7.61), (0, 7.6, K), (-0.01, 0.0)], 7.85)
    p.wash(P_, "bridge", "south-cantilever", "render", [(20.4, -7.6, K), (28.4, -7.6, K), (nose(0), 0.0), (nose(7.6), 7.6, K), (20.4 - 15.2 * SKEW, 7.6, K)], 7.85)
    p.touch(P_, "pitch", "house", "turf", [(0.4, -7.2, K), (11.5, -7.21), (22.8, -7.2, K), (22.8, 7.2, K), (11.5, 7.21), (0.4, 7.2, K)], 7.86, hatch=grain)
    p.touch(P_, "pitch-shade", "house", "turf-d", [(12, -7.15), (22.75, -7.15, K), (22.75, 2.0), (20.5, -2.5), (17.0, -5.6)], 7.87)
    p.touch(P_, "roof-terrace", "south-cantilever", "turf", [(22.9, -7.2, K), (nose(-7.2, 27.9), -7.2, K), (nose(7.2, 27.9), 7.2, K), (22.9, 7.2, K)], 7.86)
    if at(1):
        for name, x in (("goal-north", 1.6), ("goal-south", 21.6)): p.rect(P_, name, "house", "goal", x - 0.5 if x < 5 else x, -1.5, x if x < 5 else x + 0.5, 1.5, (0.004, 0.004, 0.004, 0.004), 8.71)
        p.touch(P_, "roof-railing", "south-cantilever", "glint", [(nose(-7.2, 28.22), -7.2, K), (nose(-7.2, 28.34), -7.2, K), (nose(7.2, 28.34), 7.2, K), (nose(7.2, 28.22), 7.2, K)], 7.88)
    if at(2):
        p.wash(P_, "pitch-halfway", "house", "light", [(11.55, -7.1, K), (11.67, -7.1, K), (11.67, 7.1, K), (11.55, 7.1, K)], 7.88, role="detail", curve=False)
        p.line(P_, "pitch-circle", "house", [(11.6 + 2.2 * math.cos(math.radians(a)), 2.2 * math.sin(math.radians(a))) for a in range(0, 360, 30)], 7.89, closed=True)
        for name, x0, x1 in (("pitch-box-north", 0.5, 3.6), ("pitch-box-south", 22.7, 19.6)): p.line(P_, name, "house", [(x0, -3.2), (x1, -3.19, K), (x1, 3.19, K), (x0, 3.2)], 7.89)
    if at(3):
        p.wash(P_, "pitch-light", "house", "light", [(3.2, 3.2), (4.0, 5.8), (5.6, 6.0), (4.8, 3.4)], 7.88, role="detail")
        p.line(P_, "parapet-line", "house", [(0.4, 7.2), (0.41, 0.0), (0.4, -7.2, K), (14.0, -7.21), (27.8, -7.2)], 7.9)
    for i, x in enumerate(ribs): p.rect(P_, f"rib-{i + 1}", "house", "pipe", x - r, -7.45, x + r, 7.45, (0, 0.006, 0, -0.006), 10.69)
    if at(2):
        for name, h, z in (("ridge", 2.84, 0.0), ("purlin-west", 2.15, -5.61), ("purlin-east", 2.15, 5.61)):
            p.pipe(name, "house", "pipe", [(0.2, 7.85 + h, z, 0.04), (11.5, 7.86 + h, z, 0.042), (22.8, 7.85 + h, z, 0.04)], views=(P_,) if z else (E_, P_))
    # ---- the model
    e = 0.3 if at(2) else 0.15
    p.prism("soil", "site", "soil", [(-9, -17.1), (40.57, -17.1), (30.74, 19.6), (-9, 19.6)], (-3, -0.3), role="ground", radius=e)
    p.prism("street", "site", "asphalt", [(-9, -17.1), (40.57, -17.1), (30.74, 19.6), (26.8, 19.6), (35.62, -13.3), (-9, -13.3)], (-0.3, -0.15), role="ground", radius=0.05)
    p.prism("lawn", "site", "lawn", [(-9, -13.3), (35.62, -13.3), (26.8, 19.6), (-9, 19.6)], (-0.3, 0.0), role="ground", radius=0.05)
    p.prism("forecourt", "site", "gravel", [(20.5, -7.6), (34.09, -7.6), (31.5, 2.0), (17.9, 2.0)], (-0.04, 0.02), role="ground", radius=0.03)
    p.lid("terrace", "site", "paving", (3, 9.6), (7.6, 12.6), 0.0, proud=0.02, thick=0.06, solid="ground")
    p.lump("pool", "site", "concrete", (4.3, 8.7), (-1.65, 0.03), (8.8, 11.6), role="body", ease=0.04)
    p.lid("water", "pool-water", "water", (4.5, 8.5), (9.0, 11.4), 0.03, proud=0.03, thick=0.08, solid="ground")
    p.prism("ground-storey", "house", "render", [(3, -7.6), (20.4, -7.6), (20.4 - 15.2 * SKEW, 7.6), (3, 7.6)], (-0.3, 2.95), radius=0.1)
    p.lump("annex", "house", "render", (9.6, 16.33), (-0.3, 3.7), (7.5, 11.6), role="body", ease=0.06)
    p.lid("annex-roof", "house", "roof", (10.0, 15.93), (7.6, 11.2), 3.7, proud=0.02, thick=0.08)
    thick, proud = (0.2, 0.12, 0.08, 0.08)[p.level], (0.1, 0.05, 0.03, 0.03)[p.level]
    skew = lambda id, part, ink, z0, z1, Y, x0, t, role: p.prism(id, part, ink, [(nose(z0, x0) - t, z0), (nose(z0, x0), z0), (nose(z1, x0), z1), (nose(z1, x0) - t, z1)], Y, role=role, radius=0)
    if at(1):
        p.prism("upper-floor", "house", "render", [(0, -7.6), (28.4, -7.6), (nose(7.6), 7.6), (0, 7.6)], (2.75, 3.4), radius=0.08)
        p.prism("upper", "house", "render", [(0, -7.6), (nose(-7.6, 25.2), -7.6), (nose(7.6, 25.2), 7.6), (0, 7.6)], (3.35, 6.75), radius=0.08)
        p.prism("nose-roof", "south-cantilever", "render", [(nose(-7.6, 25.0), -7.6), (28.4, -7.6), (nose(7.6), 7.6), (nose(7.6, 25.0), 7.6)], (6.2, 6.75), radius=0.05)
        p.lump("nose-wall-west", "south-cantilever", "render", (nose(-7.6, 25.0), 28.38), (3.35, 7.85), (-7.6, -7.2), role="body", ease=0.03)
        p.lump("nose-wall-east", "south-cantilever", "render", (nose(7.6, 25.0), nose(7.6) - 0.02), (3.35, 7.85), (7.2, 7.6), role="body", ease=0.03)
        p.lump("parapet-west", "house", "render", (0, nose(-7.6, 25.1)), (6.7, 7.85), (-7.6, -7.2), role="body", ease=0.03)
        p.lump("parapet-east", "house", "render", (0, nose(7.6, 25.1)), (6.7, 7.85), (7.2, 7.6), role="body", ease=0.03)
        p.lump("parapet-north", "house", "render", (0, 0.4), (6.7, 7.85), (-7.25, 7.25), role="body", ease=0.03)
        skew("front-glass-west", "south-cantilever", "glass", -7.2, -0.12, (3.4, 6.2), 25.09 + 0.4 * SKEW, 0.08, "glazing")
        skew("front-glass-east", "south-cantilever", "glass", 0.12, 7.2, (3.4, 6.2), 25.09 + 0.4 * SKEW, 0.08, "glazing")
        skew("loggia-railing", "south-cantilever", "plate", -7.2, 7.2, (3.4, 4.5), 28.25, 0.05, "glazing")
        skew("roof-railing", "south-cantilever", "plate", -7.2, 7.2, (6.75, 7.85), 28.25, 0.05, "glazing")
        p.lump("fin", "south-cantilever", "render", (23.2, 26.3), (3.4, 6.2), (-0.12, 0.12), role="body", ease=0.02)
        for name, x in (("goal-north", 1.6), ("goal-south", 21.6)):
            p.pipe(name, "house", "goal", [(x, 6.75, -1.5, 0.05), (x, 8.2, -1.5, 0.05), (x, 8.66, -1.4, 0.05), (x, 8.71, 0.0, 0.05), (x, 8.66, 1.4, 0.05), (x, 8.2, 1.5, 0.05), (x, 6.75, 1.5, 0.05)], views=())
    else:
        p.prism("upper", "house", "render", [(0, -7.6), (28.4, -7.6), (nose(7.6), 7.6), (0, 7.6)], (2.75, 7.85), radius=0.08)
        skew("front-glass", "south-cantilever", "glass", -7.2, 7.2, (3.4, 6.2), 28.4 + proud, thick, "glazing")
    p.prism("pitch", "house", "turf", [(0.4, -7.2), (22.8, -7.2), (22.8, 7.2), (0.4, 7.2)], (6.7, 6.79) if at(1) else (7.8, 7.89), role="texture", radius=0.03)
    p.prism("roof-terrace", "south-cantilever", "turf", [(22.85, -7.2), (nose(-7.2, 27.9), -7.2), (nose(7.2, 27.9), 7.2), (22.85, 7.2)], (6.7, 6.78) if at(1) else (7.8, 7.88), role="texture", radius=0.03)
    for name, x0, x1, y0, y1 in (("west-glass-1", 4.3, 6.7, 1.05, 2.45), ("west-glass-2", 8.35, 9.15, 1.75, 2.35), ("west-glass-3", 14.35, 16.75, 1.05, 2.45)):
        if at(1) or x1 - x0 > 1: p.pane(name, "house", "glass", "s", x0, x1, y0, y1, -7.6, proud=proud, thick=thick)
    skew("door", "house", "door", -1.95, -0.85, (0.15, 2.35), 20.4 + proud, thick, "body")
    skew("living-glass", "house", "glass", 1.2, 6.2, (0.15, 2.55), 20.4 + proud, thick, "glazing")
    p.pane("annex-glass", "house", "glass", "e", 8.8, 10.0, 1.05, 2.45, 16.33, proud=proud, thick=thick)
    p.pane("pool-glass", "house", "glass", "n", 6.35, 8.9, 0.15, 2.55, 7.6, proud=proud, thick=thick)
    p.pane("slide-glass", "sliding-door", "glass", "n", 3.9, 6.45, 0.15, 2.55, 7.6, proud=proud + 0.04, thick=thick)
    for name, z0, z1, y0, y1, x in (("north-glass-1", -6.6, -3.3, 3.4, 6.0, 0.0), ("north-glass-2", -2.2, -0.5, 3.4, 6.0, 0.0), ("north-glass-3", 1.2, 6.2, 3.4, 6.0, 0.0), ("garden-glass-1", -6.3, -4.3, 1.05, 2.45, 3.0), ("garden-glass-2", -2.4, -1.4, 0.15, 2.35, 3.0), ("garden-glass-3", 1.2, 6.2, 0.15, 2.55, 3.0)):
        if at(1) or z1 - z0 > 3: p.pane(name, "house", "glass", "w", z0, z1, y0, y1, x, proud=proud, thick=thick)
    for row, y in enumerate((4.6, 5.5)):
        for i in range(0, 20, step):
            x = 1.8 + 1.2 * i
            if x < 25.5: p.pane(f"eye-s-{row + 1}-{i + 1:02d}", "house" if x < 20.4 else "south-cantilever", "glint", "s", x - eye, x + eye, y - eye, y + eye, -7.6, proud=proud, thick=thick)
            if x < 20.6: p.pane(f"eye-n-{row + 1}-{i + 1:02d}", "house", "glint", "n", x - eye, x + eye, y - eye, y + eye, 7.6, proud=proud, thick=thick)
    rich = at(2)
    p.leave(LEFT_OUT.get(scale, {}))
    p.finish(
        {"essence": ("A long white storey of bare paper inside a light pencil line lies on a shorter white storey and follows the street corner with a slanted nose; it reaches 8 m over carport and entrance, a cool blue shadow on the wall below, a dark touch under it, and its long side carries two rows of small deep-blue touches. The nose is a shaded loggia with ultramarine panes behind a pale railing plate, one ultramarine pipe rising through it to a hoop on the roof; the roof is a sap-green pitch under a pale blue veil held by ultramarine arches. Two sepia threads with an ochre seat hang under the bridge; the pool is a blue pad in the side garden; the plot is a sienna block with a grey street round the corner.", "Ein langes weisses Geschoss aus blankem Papier in leichter Bleistiftlinie liegt auf einem kürzeren weissen Geschoss und folgt der Strassenecke mit schräger Nase; es reicht 8 m über Carport und Eingang, ein kühler blauer Schatten auf der Wand darunter, ein dunkler Tupfer unter ihm, und seine Längsseite trägt zwei Reihen kleiner tiefblauer Tupfer. Die Nase ist eine verschattete Loggia mit Ultramarinscheiben hinter einer hellen Brüstungsplatte, ein Ultramarinrohr steigt durch sie zu einem Ring auf dem Dach; das Dach ist ein saftgrünes Spielfeld unter einem blassblauen Schleier, gehalten von Ultramarinbögen. Zwei Sepiafäden mit Ockersitz hängen unter der Brücke; der Pool ist ein blaues Feld im Seitengarten; das Grundstück ist ein Siena-Block mit grauer Strasse um die Ecke."),
         "proportions": (f"Plot 49.6 x 36.7 m with a 75 degree corner; ground storey 17.4 x 15.2 m to 2.95 m; upper storey 28.4 x 15.2 m from 2.75 to 7.85 m, 8 m free; pitch 22.4 x 14.4 m; arches 2.84 m high, {len(ribs)} of them, painted {round(2 * r, 2)} m thick; tiny windows painted " + ("0.4 m, two rows of twenty." if at(2) else "0.4 m, every second one." if at(1) else "0.64 m, every fourth one."), f"Grundstück 49,6 x 36,7 m mit 75-Grad-Ecke; Erdgeschoss 17,4 x 15,2 m bis 2,95 m; Obergeschoss 28,4 x 15,2 m von 2,75 bis 7,85 m, 8 m frei; Spielfeld 22,4 x 14,4 m; Bögen 2,84 m hoch, {len(ribs)} Stück, {str(round(2 * r, 2)).replace('.', ',')} m dick gemalt; winzige Fenster " + ("0,4 m gemalt, zwei Reihen zu zwanzig." if at(2) else "0,4 m gemalt, jedes zweite." if at(1) else "0,64 m gemalt, jedes vierte.")),
         "simplified": ("Wall build-ups are one wash; frames are single pencil strokes; the net is one veil in elevation and front and none in the plan; pitch markings are a paper stroke and graphite lines; the arches are straight strokes in elevation and plan; turquoise is painted in ultramarine." if rich else "Each mass is one wash; glass is one pad per opening; the net is one veil; the arches are straight strokes; turquoise is painted in ultramarine.", "Wandaufbauten sind eine Lavierung; Rahmen sind einzelne Bleistiftstriche; das Netz ist ein Schleier in Ansicht und Front und keiner im Grundriss; Spielfeldlinien sind ein Papierstrich und Graphitlinien; die Bögen sind gerade Striche in Ansicht und Grundriss; Türkis ist in Ultramarin gemalt." if rich else "Jede Masse ist eine Lavierung; Glas ist ein Feld je Öffnung; das Netz ist ein Schleier; die Bögen sind gerade Striche; Türkis ist in Ultramarin gemalt."),
         "omitted": ("Glazing frames, spiral treads, goal nets, light channel, the east face (seen in none of the three views), interior." if rich else "Frames, spiral treads, purlins, pitch markings, the east face" + ("." if at(1) else ", goals, the swing, three of the seven arches."), "Verglasungsrahmen, Wendelstufen, Tornetze, Lichtkanal, die Ostseite (in keiner der drei Ansichten sichtbar), Innenräume." if rich else "Rahmen, Wendelstufen, Pfetten, Spielfeldlinien, die Ostseite" + ("." if at(1) else ", Tore, die Schaukel, drei der sieben Bögen."))},
        {"essence": ("Soft prisms with the slanted corner: the ground storey, the annex and the long upper storey" + (", its nose an open loggia with slanted glass front, fin, railing plates below and on the roof" if at(1) else " closed with one slanted pane at the nose") + "; tiny blue pads in two rows on both long sides; the pitch is a thin green slab between the parapets, the arches are soft blue loops over it, the spiral stair one blue pipe with its hoop; the pool is a dark shell with a blue lid; the plot is a slanted block with street, kerb lawn and forecourt.", "Weiche Prismen mit der schrägen Ecke: das Erdgeschoss, der Anbau und das lange Obergeschoss" + (", seine Nase eine offene Loggia mit schräger Glasfront, Scheibe, Brüstungsplatten unten und auf dem Dach" if at(1) else ", an der Nase mit einer schrägen Scheibe geschlossen") + "; winzige blaue Felder in zwei Reihen an beiden Längsseiten; das Spielfeld ist eine dünne grüne Platte zwischen den Brüstungen, die Bögen sind weiche blaue Schlaufen darüber, die Wendeltreppe ein blaues Rohr mit seinem Ring; der Pool ist eine dunkle Schale mit blauem Deckel; das Grundstück ist ein schräger Block mit Strasse, Rasen und Vorplatz."),
         "proportions": (f"As the drawing of this scale; panes {thick} m thick and {proud} m proud; arches {round(2 * r, 2)} m thick.", f"Wie die Zeichnung dieses Massstabs; Scheiben {thick} m dick und {proud} m vorstehend; Bögen {round(2 * r, 2)} m dick.".replace("0.", "0,")),
         "simplified": ("No net body, so that the arches read; the pool is a shell with a lid; roofs are slabs.", "Kein Netzkörper, damit die Bögen lesbar sind; der Pool ist eine Schale mit Deckel; Dächer sind Platten."),
         "omitted": ("Graphite strokes as bodies, the net, frames, spiral treads, purlins, interior.", "Graphitstriche als Körper, das Netz, Rahmen, Wendelstufen, Pfetten, Innenräume.")},
        NOTES)


if __name__ == "__main__":
    for scale in sys.argv[1:] or ["50", "100", "200", "500"]: paint(int(scale))
