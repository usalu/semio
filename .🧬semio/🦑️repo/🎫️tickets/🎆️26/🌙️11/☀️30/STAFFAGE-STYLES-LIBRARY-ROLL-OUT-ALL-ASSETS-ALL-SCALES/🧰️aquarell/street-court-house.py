"""🎨 Street court house in aquarell: two white storeys carry a dark top storey that slides 4 m over the forecourt as a bridge with tiny windows and a glazed loggia; on the roof a basketball half-court under seven cobalt-blue pipe arches and a net."""
import sys
from h_kit import *

PALETTE = {
    "render": ("concrete", "paper", 0.95), "shade": ("concrete", "neutral-tint-pale", 0.75), "cool": ("concrete", "shadow-blue", 0.7), "deep": ("mineral-wool", "sepia", 0.3),
    "top": ("cladding", "neutral-tint", 0.5), "top-d": ("cladding", "sepia", 0.35), "roof": ("screed", "neutral-tint-pale", 0.8), "court": ("court-surface", "alizarin-pale", 0.75), "court-d": ("court-surface", "alizarin", 0.55),
    "glass": ("glass", "ultramarine-pale", 0.75), "glint": ("glass", "ultramarine", 0.5), "plate": ("glass", "ultramarine-pale", 0.9), "light": ("concrete", "paper", 0.97),
    "door": ("door", "sepia", 0.35), "larch": ("larch", "yellow-ochre-pale", 0.8), "larch-d": ("larch", "yellow-ochre", 0.55), "pipe": ("pipe-steel", "ultramarine", 0.45), "net": ("net", "shadow-blue", 0.9),
    "lawn": ("lawn", "sap-green-pale", 0.8), "lawn-d": ("lawn", "sap-green", 0.55), "soil": ("soil", "burnt-sienna-pale", 0.7), "soil-d": ("soil", "sepia", 0.3), "soil-m": ("soil", "burnt-sienna", 0.5),
    "paving": ("paving", "paper", 0.92), "gravel": ("gravel", "neutral-tint-pale", 0.85), "asphalt": ("asphalt", "neutral-tint", 0.4), "unit": ("casing", "neutral-tint", 0.45),
}
NOTES = ("Painted by hand for the aquarell style on the rig of the street court house; the realistic model was only read for the plot, the levels, the outlines of the two light storeys, the dark top storey and its bridge, the openings, the veranda, the roof court, its hoop and the course of the seven blue pipes.",
         "Von Hand für den Aquarell-Stil auf dem Rig des Strassenhofhauses gemalt; das realistische Modell wurde nur für das Grundstück, die Höhen, die Umrisse der zwei hellen Geschosse, des dunklen Obergeschosses und seiner Brücke, die Öffnungen, die Veranda, das Dachspielfeld, seinen Korb und den Verlauf der sieben blauen Rohre gelesen.")
ARCH = ((0.0, -4.3), (0.75, -4.12), (1.44, -3.79), (2.61, -2.82), (3.38, -1.5), (3.64, 0.0), (3.38, 1.5), (2.61, 2.82), (1.44, 3.79), (0.75, 4.12), (0.0, 4.3))
SOUTH = (("fixed-glass", -7.5, -5.6, 0.15, 2.45, 1), ("kitchen-glass", 1.2, 3.6, 1.05, 2.35, 0), ("bed-glass-1", -8.6, -6.2, 4.15, 5.65, 0), ("bed-glass-2", -0.4, 2.0, 4.15, 5.65, 0), ("bed-glass-3", 3.8, 5.2, 4.15, 5.65, 1), ("bed-glass-4", 7.0, 8.6, 4.15, 5.65, 0))
NORTH = (("west-glass-1", -8.8, -6.6, 0.65, 2.45), ("stair-glass", -3.75, -2.65, 1.2, 5.2), ("west-glass-3", 1.0, 2.6, 1.05, 2.35), ("west-glass-4", 6.8, 8.6, 1.05, 2.35), ("west-glass-5", -8.8, -6.8, 4.15, 5.65), ("west-glass-6", 1.0, 3.4, 4.15, 5.65), ("stair-glass-top", -3.75, -2.65, 7.15, 8.65))
G = (0.01, 0.008, -0.008, 0.008)
# ✂️ The generalisation named by hand (ceiling of the houses: 75 % of the 1:50 sheet at 1:100, 60 % at 1:200, 40 % at 1:500, per view and for the solids): what each coarser scale leaves out on top of the cuts written into `paint`.
LEFT_OUT = {
    100: {E_: "fixed-glass-glint bed-glass-3-glint slide-mullion storey-line", F_: "door-line loggia-light loggia-mullion-?", P_: "board-? court-key court-arc purlin-ridge", "model": "purlin-* shade-lower shade-top terrace-cast heat-pump hoop-arm hoop-board veranda-step-upper paving-side stair-glass-top eye-n-? terrace-plate-*"},
    200: {E_: "eye-?-deep soil-drop", F_: "soil-drop shade-lower", "model": "shade-lower shade-top paving-side stair-glass-top eye-n-? terrace-plate-* soffit south-glass-2 hoop-post hatch-glass stair-glass terrace-glass veranda-glass west-glass-[46] net-gable-south net-gable-north"},
    500: {E_: "drop kitchen-glass", F_: "hall-glass cast-bridge paving loggia-railing door", P_: "terrace-cast", "model": "eye-n-? west-glass-[346] veranda-glass terrace-glass"},
}


def paint(scale):
    p = House("street-court-house", scale, PALETTE)
    p.brush, at, grain = True, p.at, "granulation" if scale <= 100 else None
    p.terrain += ("paving", "garden")
    k, r = 4 - p.level, (0.2, 0.11, 0.08, 0.07)[p.level]
    arches = [(-0.75 + 14.5 * i / 6) for i in range(7)] if at(1) else [-0.75, 4.08, 8.92, 13.75]
    # ---- side elevation, from the south-east (z = -4.5 face)
    p.wash(E_, "soil", "site", "soil", [(-22, -2, K), (-2, -2.02), (18, -2, K), (18, -0.12, K), (16.15, -0.12, K), (16, 0, K), (2, 0.01), (-13, 0, K), (-13, -0.3, K), (-17.5, -0.29), (-22, -0.3, K)], 8.5, hatch=grain)
    p.touch(E_, "lawn", "site", "lawn-d", [(-13, 0.0, K), (0, 0.012), (10, 0.0, K), (10, -0.08 - 0.04 * k, K), (-2, -0.1 - 0.04 * k), (-13, -0.08 - 0.04 * k, K)], 8.6)
    p.touch(E_, "garden", "site", "lawn-d", [(-22, -0.3, K), (-17.5, -0.29), (-13, -0.3, K), (-13, -0.4 - 0.04 * k, K), (-17.5, -0.42 - 0.04 * k), (-22, -0.4 - 0.04 * k, K)], 8.6)
    if at(1):
        p.touch(E_, "street", "site", "asphalt", [(16.15, -0.12, K), (18, -0.12, K), (18, -0.3 - 0.03 * k, K), (16.1, -0.3 - 0.03 * k, K)], 8.6)
        p.touch(E_, "soil-drop", "site", "soil-d", [(12.5, -1.97), (18, -1.97, K), (18, -1.1), (16.4, -1.45), (14.4, -1.8)], 8.7)
    if at(3): p.touch(E_, "soil-deep", "site", "soil-m", [(-22, -1.98, K), (-22, -1.45), (-12, -1.35), (-2, -1.5), (8, -1.38), (18, -1.48), (18, -1.98, K)], 8.55)
    p.wash(E_, "veranda", "house", "larch", [(-13.6, -0.3, K), (-13.6, -0.15, K), (-13.3, -0.15, K), (-13.3, 0.0, K), (-13.0, 0.0, K), (-13, 0.15, K), (-10, 0.15, K), (-10, -0.3, K)] if at(2) else [(-13.6, -0.3, K), (-13.6, 0.0, K), (-13, 0.16 + 0.03 * k, K), (-10, 0.16 + 0.03 * k, K), (-10, -0.3, K)], 4.5, curve=False)
    p.rect(E_, "lower", "house", "render", -10, 0, 10, 5.95, ((0.02, -0.015, 0.012, -0.01), (0.012, -0.01), 0, (0.012, -0.01)), 4.5)
    p.rect(E_, "terrace-parapet", "house", "render", -10, 5.9, -6, 6.55, ((0.01, -0.008), 0, 0, 0.006), 4.5)
    if at(1): p.rect(E_, "terrace-plate", "house", "plate", -9.8, 6.55, -6, 7.45, (0.01, 0, 0, 0.008), 4.3, "glazing")
    p.rect(E_, "top", "house", "top", -6, 5.95, 10, 9.8, ((0.015, -0.012, 0.012), 0, (0.01, -0.01), (0.012, -0.01)), 4.5, hatch=grain)
    p.rect(E_, "bridge", "cantilever", "top", 10, 5.75, 14, 9.8, ((0.012, -0.01), (0.012, -0.01), (0.01, -0.008), 0), 4.5, hatch=grain)
    for i, x in enumerate((10.5, 11.3, 12.4, 13.2) if at(1) else (10.9, 12.8)):
        h = 0.2 if at(1) else 0.32
        p.rect(E_, f"eye-{i + 1}", "cantilever", "light" if at(1) else "glass", x - h, 7.35 - h, x + h, 7.35 + h, (0.006, 0.006, 0.006, 0.006), 4.51, "glazing")
        if at(1): p.touch(E_, f"eye-{i + 1}-deep", "cantilever", "glass", [(x - h + 0.04, 7.35 - h + 0.04, K), (x + h - 0.04, 7.35 - h + 0.04, K), (x + h - 0.04, 7.35 + h - 0.04, K), (x - h + 0.04, 7.35 + h - 0.04, K)], 4.52)
    for name, x0, x1, y0, y1, glint in SOUTH:
        p.rect(E_, name, "house", "glass", x0, y0, x1, y1, G, 4.51, "glazing")
        if at(2) and (glint or at(3)): p.touch(E_, name + "-glint", "house", "glint", [(x0 + 0.55 * (x1 - x0), y0 + 0.04, K), (x1 - 0.04, y0 + 0.04, K), (x1 - 0.04, y1 - 0.3, K), (x1 - 0.3 * (x1 - x0), y0 + 0.5 * (y1 - y0))], 4.52)
    p.rect(E_, "slide-glass", "sliding-door", "glass", -5.65, 0.15, -3.7, 2.45, G, 4.52, "glazing")
    if at(1):
        p.touch(E_, "shade-lower", "house", "shade", [(9.3, 0.03, K), (9.98, 0.03, K), (9.98, 5.9, K), (9.5, 5.8), (9.4, 2.9)], 4.53)
        p.touch(E_, "shade-top", "cantilever", "top-d", [(13.3, 5.8, K), (13.98, 5.8, K), (13.98, 9.75, K), (13.5, 9.6), (13.4, 7.6)], 4.53)
        p.touch(E_, "soffit", "cantilever", "deep", [(10.0, 5.76, K), (13.97, 5.76, K), (13.9, 5.92), (12.0, 5.95), (10.0, 5.92, K)], 4.54)
    else: p.touch(E_, "drop", "cantilever", "top-d", [(10.1, 5.8, K), (13.95, 5.8, K), (13.95, 9.6, K), (13.2, 9.2), (13.0, 6.6), (10.2, 6.3, K)], 4.53)
    if at(2):
        p.rect(E_, "heat-pump", "house", "unit", -3.3, 9.8, -2.2, 10.45, (0.008, 0.008, 0, 0.008), 3.6, "texture")
        p.line(E_, "slide-mullion", "house", [(-5.6, 0.15), (-5.59, 1.3), (-5.6, 2.45)], 4.55)
        p.line(E_, "storey-line", "house", [(-9.9, 3.05), (-3.0, 3.06), (4.0, 3.045), (9.9, 3.05)], 4.55)
    if at(3):
        p.wash(E_, "fixed-light", "house", "light", [(-7.3, 1.3), (-6.95, 2.3), (-6.7, 2.3), (-7.05, 1.2)], 4.56, role="detail")
        p.line(E_, "roof-line", "house", [(-5.9, 9.5), (2.0, 9.51), (9.9, 9.5)], 4.55)
        p.line(E_, "parapet-line", "house", [(-9.9, 5.97), (-8.0, 5.98), (-6.1, 5.97)], 4.55)
        p.line(E_, "lawn-blade-a", "site", [(-19.2, -0.3), (-19.12, -0.18)], 8.8)
        p.line(E_, "lawn-blade-b", "site", [(-15.6, -0.3), (-15.5, -0.17)], 8.8)
        p.rect(E_, "hatch-glass", "house", "plate", -4.62, 9.8, -1.04, 9.9, (0.004, 0, 0, 0), 1.9, "glazing")
    p.wash(E_, "net", "court-fence", "net", [(-0.75, 9.8, K), (-0.76, 12.0), (-0.6, 13.1), (0.2, 13.44), (6.5, 13.46), (12.8, 13.44), (13.6, 13.1), (13.76, 12.0), (13.75, 9.8, K)], 4.3, role="glazing")
    for i, x in enumerate(arches): p.rect(E_, f"arch-{i + 1}", "court-fence", "pipe", x - r, 9.8, x + r, 13.5, (0, 0.006, 0, -0.006), 4.31 + 0.001 * i)
    if at(1): p.rect(E_, "hoop-post", "house", "unit", -0.5 - r / 2, 9.8, -0.5 + r / 2, 12.55, (0, 0, 0, 0), 0.1, "texture")
    if at(2): p.rect(E_, "hoop-board", "house", "plate", -0.5, 12.25, 0.34, 13.15, (0.004, 0.004, 0.004, 0.004), 0.11, "glazing")
    p.cast(E_, "ground-dash", "site", [(9.8, 0.0), (12.0, 0.012 * k), (14.6, 0.0), (14.2, -0.045 * k), (10.4, -0.045 * k)])
    # ---- front, from the street (x = 14 face); garden side wall behind
    p.rect(F_, "soil", "site", "soil", -8.5, -2, 8.5, -0.12, ((0.01, -0.01), (0.03, -0.03), (0.03, -0.04, 0.03), (0.03, -0.03)), 18, hatch=grain)
    p.touch(F_, "street", "site", "asphalt", [(-8.5, -0.12, K), (0, -0.11), (8.5, -0.12, K), (8.5, -0.3 - 0.03 * k, K), (0, -0.31 - 0.03 * k), (-8.5, -0.3 - 0.03 * k, K)], 18.1)
    p.rect(F_, "paving", "site", "paving", -8.5, -0.12, 8.5, 0.0, (0.004, 0, 0, 0), 14)
    if at(1): p.touch(F_, "soil-drop", "site", "soil-d", [(4.6, -1.97), (8.5, -1.97, K), (8.5, -1.1), (7.4, -1.45), (6.0, -1.8)], 18.2)
    if at(3): p.touch(F_, "soil-deep", "site", "soil-m", [(-8.5, -1.98, K), (-8.5, -1.42), (-3, -1.5), (3, -1.36), (8.5, -1.46), (8.5, -1.98, K)], 18.05)
    p.rect(F_, "lower", "house", "render", -4.5, 0, 4.5, 5.95, (0, (0.012, -0.01), 0, (0.01, -0.012)), 10)
    p.pane("door", "house", "door", "e", 1.5, 2.6, 0.15, 2.4, 10.0, sway=(0.006, 0.006, 0, 0.006), role="texture", solid="body", thick=0.08)
    p.pane("hall-glass", "house", "glass", "e", -3.5, -0.5, 4.15, 5.35, 10.0, sway=G)
    p.touch(F_, "cast-bridge", "house", "cool", [(-4.47, 5.72, K), (4.47, 5.72, K), (4.47, 3.6 if at(1) else 4.2, K), (1.5, 4.3 if at(1) else 4.7), (-2.0, 4.6 if at(1) else 4.95), (-4.47, 4.75 if at(1) else 5.1, K)], 10.02)
    if at(1): p.touch(F_, "shade-lower", "house", "shade", [(3.85, 0.03, K), (4.48, 0.03, K), (4.48, 5.7, K), (4.05, 5.6), (3.95, 2.8)], 10.03)
    p.rect(F_, "bridge", "cantilever", "top", -4.5, 5.75, 4.5, 9.8, ((0.012, -0.01), (0.012, -0.01), (0.01, -0.01), (0.01, -0.012)), 14, hatch=grain)
    p.rect(F_, "loggia-glass", "cantilever", "glass", -4.1, 6.35, 4.1, 9.05, (0.012, 0.008, -0.008, 0.01), 14.01, "glazing")
    p.touch(F_, "loggia-shade", "cantilever", "glint", [(-4.06, 9.02, K), (4.06, 9.02, K), (4.06, 7.3, K), (2.6, 8.1), (0.0, 8.45), (-4.06, 8.6, K)], 14.02)
    p.rect(F_, "loggia-railing", "cantilever", "plate", -4.1, 6.35, 4.1, 7.4, (0.01, 0, 0, 0), 14.03, "glazing")
    if at(2):
        for i, z in enumerate((-1.37, 1.37)): p.line(F_, f"loggia-mullion-{i + 1}", "cantilever", [(z, 7.42), (z + 0.01, 8.2), (z, 9.03)], 14.04)
        p.wash(F_, "loggia-light", "cantilever", "light", [(-3.7, 7.6), (-3.3, 8.8), (-3.0, 8.8), (-3.4, 7.5)], 14.04, role="detail")
        p.line(F_, "door-line", "house", [(1.5, 0.15), (1.51, 2.4, K), (2.6, 2.41)], 10.04)
    if at(3):
        p.touch(F_, "hall-glint", "house", "glint", [(-1.9, 4.19, K), (-0.54, 4.19, K), (-0.54, 5.1, K), (-1.0, 4.7)], 10.04)
        p.line(F_, "storey-line", "house", [(-4.4, 3.05), (0.0, 3.06), (4.4, 3.05)], 10.04)
    p.wash(F_, "net", "court-fence", "net", [(z, 9.8 + h, K) if h == 0 else (z, 9.8 + h) for h, z in ARCH], 13.7, role="glazing")
    for i, x in enumerate(arches): p.pipe(f"arch-{i + 1}", "court-fence", "pipe", [(x, 9.8 + h, z * 1.012, r) for h, z in (ARCH if at(1) else ARCH[::2])], views=(F_,) if x == arches[-1] else ())
    if at(2): p.rect(F_, "hoop-board", "house", "plate", -0.6, 12.25, 0.6, 13.15, (0.004, 0.004, 0.004, 0.004), 13.71, "glazing")
    p.cast(F_, "ground-dash", "site", [(-4.6, 0.0), (0.0, 0.012 * k), (4.9, 0.0), (4.4, -0.045 * k), (-4.0, -0.045 * k)])
    # ---- plan
    p.rect(P_, "lawn", "site", "lawn", -22, -8.5, 18, 8.5, ((0.04, -0.04, 0.03, -0.03), (0.03, -0.03), (0.04, -0.04, 0.04), (0.03, -0.03)), 0)
    p.touch(P_, "garden", "site", "lawn-d", [(-22, -8.45, K), (-13, -8.45, K), (-13, 8.45, K), (-22, 8.45, K)] if not at(2) else [(-21.95, -8.45, K), (-13, -8.45, K), (-13.05, -2.0), (-14.5, 3.0), (-17.0, 6.0), (-21.95, 8.0, K)], 0.01)
    p.touch(P_, "street", "site", "asphalt", [(16, -8.45, K), (17.95, -8.45, K), (17.96, 0), (17.95, 8.45, K), (16, 8.45, K)], 0.02)
    p.wash(P_, "paving", "site", "paving", [(-13, -6.3, K), (10, -6.3, K), (10, -8.5, K), (16, -8.5, K), (16.01, 0), (16, 8.5, K), (10, 8.5, K), (10, -4.5, K), (-13, -4.5, K)], 0.03, curve=False)
    if at(2): p.touch(P_, "garden-east", "site", "lawn-d", [(-9.0, -8.4), (-2.0, -8.4), (-3.0, -7.2), (-7.0, -6.9)], 0.01)
    p.cast(P_, "ground-court", "site", [(-10, -4.5, K), (-8.8, -6.0), (14.6, -6.0), (15.7, -4.8), (15.7, 3.0), (14, 4.5, K), (14, -4.5, K)])
    p.rect(P_, "veranda", "house", "larch", -13.6 if not at(2) else -13.0, -4.5, -10, 4.5, (0.01, 0, 0.01, (0.012, -0.01)), 0.15)
    if at(2):
        p.rect(P_, "veranda-step", "house", "larch", -13.6, -4.5, -13.0, 4.5, (0, 0, 0, 0.008), 0.0)
        for i, x in enumerate((-12.4, -11.8, -11.2, -10.6) if at(3) else (-12.0, -11.0)): p.line(P_, f"board-{i + 1}", "house", [(x, -4.4), (x + 0.008, 0.0), (x, 4.4)], 0.16)
    p.rect(P_, "terrace-parapet", "house", "render", -10, -4.5, -6, 4.5, ((0.012, -0.01), 0, (0.01, -0.012), (0.012, -0.01)), 6.55)
    p.touch(P_, "terrace", "house", "roof", [(-9.6, -4.1, K), (-6.0, -4.1, K), (-6.0, 4.1, K), (-9.6, 4.1, K)], 6.56, hatch=grain)
    p.touch(P_, "terrace-cast", "house", "cool", [(-7.3, -4.05), (-6.02, -4.05, K), (-6.02, 4.05, K), (-6.9, 4.05), (-7.1, 0.0)], 6.57)
    p.rect(P_, "top", "house", "top", -6, -4.5, 10, 4.5, ((0.012, -0.01, 0.012), 0, (0.012, -0.01, 0.01), (0.012, -0.01)), 9.8, hatch=grain)
    p.rect(P_, "bridge", "cantilever", "top", 10, -4.5, 14, 4.5, ((0.01, -0.01), (0.012, -0.01), (0.01, -0.01), 0), 9.8, hatch=grain)
    p.touch(P_, "court", "house", "court", [(-5.6, -4.1, K), (4.0, -4.11), (13.6, -4.1, K), (13.6, 4.1, K), (4.0, 4.11), (-5.6, 4.1, K)], 9.81)
    p.touch(P_, "court-shade", "house", "court-d", [(6.0, -4.05), (13.55, -4.05, K), (13.55, 2.5), (12.2, -1.0), (9.5, -3.2)], 9.82)
    if at(1):
        p.rect(P_, "hatch-glass", "house", "plate", -4.62, 1.88, -1.04, 4.2, (0.006, 0.006, 0.006, 0.006), 9.85, "glazing")
        p.rect(P_, "hoop-post", "house", "unit", -0.5 - r / 2, -r / 2, 0.3, r / 2, (0, 0, 0, 0), 12.55, "texture")
    if at(2):
        p.rect(P_, "heat-pump", "house", "unit", -3.3, -3.6, -2.2, -3.1, (0.006, 0.006, 0.006, 0.006), 10.45, "texture")
        p.rect(P_, "hoop-board", "house", "plate", 0.3, -0.6, 0.38, 0.6, (0, 0.004, 0, 0.004), 13.15, "glazing")
        p.line(P_, "court-key", "house", [(-0.7, -1.8), (5.0, -1.79), (5.1, 0.0), (5.0, 1.79), (-0.7, 1.8)], 9.83)
        p.line(P_, "court-arc", "house", [(-0.7, -4.0), (2.5, -3.9), (5.6, -2.9), (6.9, 0.0), (5.6, 2.9), (2.5, 3.9), (-0.7, 4.0)], 9.83)
        for i, z in enumerate((-4.3, 4.3)): p.rect(P_, f"terrace-plate-{i + 1}", "house", "glint", -9.8, z - 0.04, -6, z + 0.04, (0.004, 0, 0.004, 0), 7.45, "glazing")
    if at(3):
        p.wash(P_, "court-light", "house", "light", [(-4.6, 0.4), (-3.9, 3.0), (-2.4, 3.2), (-3.1, 0.6)], 9.84, role="detail")
        p.line(P_, "parapet-line", "house", [(-5.6, -4.1), (-5.59, 0.0), (-5.6, 4.1, K), (4.0, 4.11), (13.6, 4.1)], 9.84)
        p.rect(P_, "terrace-plate-3", "house", "glint", -9.84, -4.3, -9.76, 4.3, (0, 0.004, 0, 0.004), 7.45, "glazing")
    for i, x in enumerate(arches): p.rect(P_, f"arch-{i + 1}", "court-fence", "pipe", x - r, -4.36, x + r, 4.36, (0, 0.006, 0, -0.006), 13.44)
    if at(2):
        for name, h, z in (("purlin-ridge", 3.64, 0.0), ("purlin-east", 2.45, -3.0), ("purlin-west", 2.45, 3.0)):
            p.pipe(name, "court-fence", "pipe", [(-0.75, 9.8 + h, z, 0.035), (6.5, 9.81 + h, z, 0.038), (13.75, 9.8 + h, z, 0.035)], views=(P_,) if z else (E_, P_))
    # ---- the model
    e = (0.12, 0.08, 0.05, 0.05)[p.level]
    p.lump("soil", "site", "soil", (-22, 18), (-2, -0.42), (-8.5, 8.5), role="ground", ease=e)
    p.lump("garden", "site", "lawn-d", (-22, -13), (-0.42, -0.3), (-8.5, 8.5), role="ground", ease=0.03)
    p.lump("lawn", "site", "lawn", (-13, 14), (-0.42, 0), (-8.5, 8.5), role="ground", ease=0.03)
    p.lump("street", "site", "asphalt", (14, 18), (-0.42, -0.12), (-8.5, 8.5), role="ground", ease=0.03)
    p.lid("paving", "site", "paving", (10, 14), (-8.45, 8.45), 0.0, proud=0.02, thick=0.08, solid="ground")
    if at(1): p.lid("paving-side", "site", "paving", (-13, 10), (-6.3, -4.5), 0.0, proud=0.02, thick=0.08, solid="ground")
    p.lump("veranda", "house", "larch", (-13, -10), (0, 0.15 if at(2) else 0.16 + 0.03 * k), (-4.5, 4.5), role="body", ease=0.03)
    p.lump("veranda-step", "house", "larch", (-13.6, -12.9), (-0.3, -0.15 if at(2) else 0.0), (-4.5, 4.5), role="body", ease=0.03)
    if at(2): p.lump("veranda-step-upper", "house", "larch", (-13.3, -12.9), (-0.3, 0.0), (-4.5, 4.5), role="body", ease=0.03)
    p.lump("lower", "house", "render", (-10, 10), (-0.55, 5.95), (-4.5, 4.5), role="body", ease=e, swell=(0.0, 0.02))
    if at(1):
        for name, X, Z in (("terrace-parapet-south", (-10, -9.6), (-4.5, 4.5)), ("terrace-parapet-east", (-9.65, -5.95), (-4.5, -4.1)), ("terrace-parapet-west", (-9.65, -5.95), (4.1, 4.5))): p.lump(name, "house", "render", X, (5.9, 6.55), Z, role="body", ease=0.03)
        p.lid("terrace", "house", "roof", (-9.6, -6.0), (-4.1, 4.1), 5.95, proud=0.25, thick=0.3)
        p.pane("terrace-plate-east", "house", "plate", "s", -9.8, -6, 6.55, 7.45, -4.3, proud=0.0, thick=0.05)
        p.pane("terrace-plate-west", "house", "plate", "n", -9.8, -6, 6.55, 7.45, 4.3, proud=0.0, thick=0.05)
        p.pane("terrace-plate-south", "house", "plate", "w", -4.3, 4.3, 6.55, 7.45, -9.8, proud=0.0, thick=0.05)
    else: p.lump("terrace-parapet", "house", "render", (-10, -5.95), (5.9, 6.55), (-4.5, 4.5), role="body", ease=0.03)
    p.lump("top", "house", "top", (-6, 10.05 if at(1) else 14), (5.95 if at(1) else 5.75, 9.8), (-4.5, 4.5), role="body", ease=e)
    thick, proud = (0.2, 0.12, 0.08, 0.08)[p.level], (0.1, 0.05, 0.03, 0.03)[p.level]
    if at(1):
        p.lump("bridge-floor", "cantilever", "top", (10, 14), (5.75, 6.35), (-4.5, 4.5), role="body", ease=0.04)
        p.lump("bridge-roof", "cantilever", "top", (10, 14), (9.05, 9.8), (-4.5, 4.5), role="body", ease=0.04)
        p.lump("bridge-wall-east", "cantilever", "top", (10, 14), (6.3, 9.1), (-4.5, -4.1), role="body", ease=0.03)
        p.lump("bridge-wall-west", "cantilever", "top", (10, 14), (6.3, 9.1), (4.1, 4.5), role="body", ease=0.03)
        p.pane("loggia-glass", "cantilever", "glass", "e", -4.1, 4.1, 6.35, 9.05, 11.94, proud=0.03, thick=0.08)
        p.pane("loggia-railing", "cantilever", "plate", "e", -4.1, 4.1, 6.35, 7.4, 13.8, proud=0.0, thick=0.05)
        p.lump("soffit", "cantilever", "deep", (10.06, 13.94), (5.7, 5.76), (-4.44, 4.44), ease=0.02)
        p.pane("shade-lower", "house", "shade", "s", 9.3, 9.97, 0.05, 5.9, -4.5, proud=0.02, thick=0.06, solid="texture")
        p.pane("shade-top", "cantilever", "top-d", "s", 13.3, 13.97, 5.8, 9.75, -4.5, proud=0.02, thick=0.06, solid="texture")
    else: p.pane("loggia-glass", "cantilever", "glass", "e", -4.1, 4.1, 6.35, 9.05, 14.0, proud=proud, thick=thick)
    for i, x in enumerate((10.5, 11.3, 12.4, 13.2) if at(1) else (10.9, 12.8)):
        h = 0.2 if at(1) else 0.32
        for face, z in (("s", -4.5), ("n", 4.5)): p.pane(f"eye-{face}-{i + 1}", "cantilever", "glass", face, x - h, x + h, 7.35 - h, 7.35 + h, z, proud=proud, thick=thick)
    for name, x0, x1, y0, y1, _ in SOUTH: p.pane(name, "house", "glass", "s", x0, x1, y0, y1, -4.5, proud=proud, thick=thick)
    p.pane("slide-glass", "sliding-door", "glass", "s", -5.65, -3.7, 0.15, 2.45, -4.5, proud=proud + 0.04, thick=thick)
    for name, x0, x1, y0, y1 in NORTH:
        if at(1) or x1 - x0 > 1.5: p.pane(name, "house", "glass", "n", x0, x1, y0, y1, 4.5, proud=proud, thick=thick)
    p.pane("veranda-glass", "house", "glass", "w", -3.7, 3.7, 0.15, 2.6, -10.0, proud=proud, thick=thick)
    p.pane("terrace-glass", "house", "glass", "w", -3.6, 1.5, 6.4, 8.75, -6.0, proud=proud, thick=thick)
    if at(1):
        p.pane("south-glass-1", "house", "glass", "w", -3.4, -1.0, 4.15, 5.65, -10.0, proud=proud, thick=thick)
        p.pane("south-glass-2", "house", "glass", "w", 1.0, 3.4, 4.15, 5.65, -10.0, proud=proud, thick=thick)
        p.lid("hatch-glass", "house", "plate", (-4.62, -1.04), (1.88, 4.2), 9.8, proud=0.08, thick=0.12, solid="glazing")
        p.lump("hoop-post", "house", "unit", (-0.5 - r / 2, -0.5 + r / 2), (9.8, 12.55), (-r / 2, r / 2), role="body", ease=0.02)
        for name, x in (("net-gable-south", -0.75), ("net-gable-north", 13.75)):
            p.rings(name, "court-fence", "net", [(x, 9.8 + h, 0.0, 0.012, 4.3 * (1 - (h / 3.64) ** 2) ** 0.5) for h in (0.0, 0.6, 1.2, 1.8, 2.3, 2.75, 3.1, 3.35, 3.52, 3.6)], role="glazing")
    p.lid("court", "house", "court", (-5.6, 13.6), (-4.1, 4.1), 9.8, proud=0.02, thick=0.08)
    p.lid("court-shade", "house", "court-d", (8.0, 13.55), (-4.05, -1.0), 9.82, proud=0.02, thick=0.05)
    if at(2):
        p.lump("hoop-arm", "house", "unit", (-0.5, 0.3), (12.43, 12.55), (-0.05, 0.05), role="body", ease=0.02)
        p.pane("hoop-board", "house", "plate", "e", -0.6, 0.6, 12.25, 13.15, 0.3, proud=0.03, thick=0.06)
        p.lump("heat-pump", "house", "unit", (-3.3, -2.2), (9.8, 10.45), (-3.6, -3.1), role="body", ease=0.04)
        p.lid("terrace-cast", "house", "cool", (-7.2, -6.02), (-4.05, 4.05), 6.21, proud=0.012, thick=0.04)
    rich = at(2)
    p.leave(LEFT_OUT.get(scale, {}))
    p.finish(
        {"essence": ("Two storeys of bare paper inside a light pencil line carry a dark storey in granulating neutral tint that slides 4 m over the forecourt; a cool blue shadow lies under the bridge, its side wall keeps the row of tiny pale windows, its street front is one ultramarine pane behind a pale railing plate. On the roof the half-court is a rose field under a pale blue veil, held by cobalt strokes of the pipe arches; the veranda is yellow ochre, the plot a sienna block with green edges, a pale forecourt and a grey street.", "Zwei Geschosse aus blankem Papier in leichter Bleistiftlinie tragen ein dunkles Geschoss in granulierendem Neutralgrau, das 4 m über den Vorplatz gleitet; ein kühler blauer Schatten liegt unter der Brücke, ihre Seitenwand behält die Reihe winziger heller Fenster, ihre Strassenfront ist eine Ultramarinscheibe hinter einer hellen Brüstungsplatte. Auf dem Dach ist das Halbfeld ein rosa Feld unter einem blassblauen Schleier, gehalten von den Kobaltstrichen der Rohrbögen; die Veranda ist gelber Ocker, das Grundstück ein Siena-Block mit grünen Rändern, hellem Vorplatz und grauer Strasse."),
         "proportions": (f"Plot 40 x 17 m with a 0.3 m garden step; house 20 x 9 m, light storeys to 5.95 m, dark storey to 9.8 m and 4 m over the forecourt; arches 3.64 m high, {len(arches)} of them, painted {round(2 * r, 2)} m thick; bridge windows painted " + ("0.4 m." if at(1) else "0.64 m, two per side."), f"Grundstück 40 x 17 m mit 0,3 m Gartenstufe; Haus 20 x 9 m, helle Geschosse bis 5,95 m, dunkles Geschoss bis 9,8 m und 4 m über dem Vorplatz; Bögen 3,64 m hoch, {len(arches)} Stück, {str(round(2 * r, 2)).replace('.', ',')} m dick gemalt; Brückenfenster " + ("0,4 m gemalt." if at(1) else "0,64 m gemalt, zwei je Seite.")),
         "simplified": ("Wall build-ups are one wash; frames are single pencil strokes; the net is one veil per view and none in the plan; court markings are two graphite lines; the arches are straight strokes in elevation and plan." if rich else "Each mass is one wash; glass is one pad per opening; the net is one veil; the arches are straight strokes; the veranda and its steps are one field.", "Wandaufbauten sind eine Lavierung; Rahmen sind einzelne Bleistiftstriche; das Netz ist ein Schleier je Ansicht und keiner im Grundriss; Spielfeldlinien sind zwei Graphitlinien; die Bögen sind gerade Striche in Ansicht und Grundriss." if rich else "Jede Masse ist eine Lavierung; Glas ist ein Feld je Öffnung; das Netz ist ein Schleier; die Bögen sind gerade Striche; Veranda und Stufen sind ein Feld."),
         "omitted": ("Glazing frames, base plates, net meshes, the hoop ring, interior." if rich else "Frames, purlins, net meshes, court markings, heat pump" + (", the hoop ring." if at(1) else ", the hoop, terrace railing, three of the seven arches."), "Verglasungsrahmen, Fussplatten, Netzmaschen, der Korbring, Innenräume." if rich else "Rahmen, Pfetten, Netzmaschen, Spielfeldlinien, Wärmepumpe" + (", der Korbring." if at(1) else ", der Korb, Terrassengeländer, drei der sieben Bögen."))},
        {"essence": ("Soft blocks: the long light block, on it the dark storey" + (", its street end an open loggia frame with the glass front set back behind the railing plate" if at(1) else " running out over the forecourt in one piece") + "; panes stand proud of the walls on all four sides; the court is a thin rose lid, the arches are soft blue loops across it" + (", the net two pale gable veils" if at(1) else "") + "; the plot is a soft block with a lower garden step and street.", "Weiche Blöcke: der lange helle Block, darauf das dunkle Geschoss" + (", sein Strassenende ein offener Loggiarahmen mit hinter der Brüstungsplatte zurückgesetzter Glasfront" if at(1) else ", das in einem Stück über den Vorplatz hinausläuft") + "; Scheiben stehen an allen vier Seiten vor den Wänden; das Spielfeld ist ein dünner rosa Deckel, die Bögen sind weiche blaue Schlaufen darüber" + (", das Netz zwei blasse Giebelschleier" if at(1) else "") + "; das Grundstück ist ein weicher Block mit tieferer Gartenstufe und Strasse."),
         "proportions": (f"As the drawing of this scale; panes {thick} m thick and {proud} m proud; arches {round(2 * r, 2)} m thick.", f"Wie die Zeichnung dieses Massstabs; Scheiben {thick} m dick und {proud} m vorstehend; Bögen {round(2 * r, 2)} m dick.".replace("0.", "0,")),
         "simplified": ("The barrel of the net is left open so that the arches read; the gables are thin veils; the terrace is a lid between parapet bodies." if at(1) else "The bridge is closed with one pane on its front; the terrace parapet is one body; no net.", "Die Tonne des Netzes bleibt offen, damit die Bögen lesbar sind; die Giebel sind dünne Schleier; die Terrasse ist ein Deckel zwischen Brüstungskörpern." if at(1) else "Die Brücke ist geschlossen mit einer Scheibe an der Front; die Terrassenbrüstung ist ein Körper; kein Netz."),
         "omitted": ("Graphite strokes as bodies, the net barrel, frames, base plates, the hoop ring.", "Graphitstriche als Körper, die Netztonne, Rahmen, Fussplatten, der Korbring.")},
        NOTES)


if __name__ == "__main__":
    for scale in sys.argv[1:] or ["50", "100", "200", "500"]: paint(int(scale))
