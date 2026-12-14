"""🎨 Twin cantilever house in aquarell: a long bridge box laid across a low bar, reaching 4 m over the entrance and 7 m over the veranda, with a swing under it, a pool beside it and one orange pipe round the roof balcony."""
import sys
from h_kit import *

PALETTE = {
    "render": ("render", "paper", 0.95), "shade": ("render", "neutral-tint-pale", 0.75), "cool": ("render", "shadow-blue", 0.7), "deep": ("mineral-wool", "neutral-tint", 0.45),
    "roof": ("roofing", "neutral-tint-pale", 0.8), "glass": ("glass", "ultramarine-pale", 0.75), "glint": ("glass", "ultramarine", 0.5), "plate": ("safety-glass", "ultramarine-pale", 0.9),
    "door": ("frame", "neutral-tint", 0.45), "larch": ("larch", "yellow-ochre-pale", 0.8), "larch-d": ("larch", "yellow-ochre", 0.55), "pipe": ("steel-pure-orange", "burnt-sienna", 0.5),
    "rope": ("rope", "sepia", 0.3), "lawn": ("lawn", "sap-green-pale", 0.8), "lawn-d": ("lawn", "sap-green", 0.55), "soil": ("soil", "burnt-sienna-pale", 0.7), "soil-d": ("soil", "sepia", 0.3), "soil-m": ("soil", "burnt-sienna", 0.5),
    "paving": ("paving", "paper", 0.92), "asphalt": ("asphalt", "neutral-tint", 0.4), "stone": ("stone", "neutral-tint-pale", 0.75), "water": ("water", "ultramarine-pale", 0.7), "wave": ("water", "ultramarine", 0.5),
    "unit": ("unit", "neutral-tint", 0.45), "light": ("render", "paper", 0.97),
}
NOTES = ("Painted by hand for the aquarell style on the rig of the twin cantilever house; the realistic model was only read for the site block, the levels, the outlines of ground bar, entrance block and upper bar, the openings, the pool, the veranda, the swing and the course of the orange pipe.",
         "Von Hand für den Aquarell-Stil auf dem Rig des Hauses mit Doppelauskragung gemalt; das realistische Modell wurde nur für den Geländeblock, die Höhen, die Umrisse von Erdgeschossriegel, Eingangsblock und oberem Riegel, die Öffnungen, den Pool, die Veranda, die Schaukel und den Verlauf des orangen Rohrs gelesen.")
EYES = (-11.3, -9.7, -8.1, -6.5, -4.9, -3.3, -1.7, -0.1, 1.5, 3.1, 4.7, 6.3)
PIPE = {3: [(4.2, 6.82, 2.8, 0.07), (4.2, 7.1, 2.85, 0.072), (4.2, 7.37, 3.01, 0.074), (4.2, 7.54, 3.3, 0.074), (4.2, 7.58, 3.6, 0.072), (4.2, 7.59, 6.0, 0.074), (4.2, 7.58, 8.4, 0.072), (4.3, 7.58, 8.81, 0.072), (4.57, 7.58, 9.13, 0.074), (4.96, 7.58, 9.29, 0.074), (5.2, 7.58, 9.3, 0.072), (7.5, 7.59, 9.3, 0.074), (9.8, 7.58, 9.3, 0.072), (10.18, 7.58, 9.26, 0.072), (10.54, 7.58, 9.04, 0.074), (10.76, 7.58, 8.68, 0.074), (10.8, 7.58, 8.3, 0.072), (10.8, 7.59, 6.0, 0.074), (10.8, 7.58, 3.6, 0.072), (10.8, 7.54, 3.3, 0.074), (10.8, 7.37, 3.01, 0.074), (10.8, 7.1, 2.85, 0.072), (10.8, 6.82, 2.8, 0.07)],
        1: [(4.2, 6.82, 2.8, 0.075), (4.2, 7.3, 2.95, 0.08), (4.2, 7.56, 3.5, 0.08), (4.2, 7.58, 8.3, 0.078), (4.45, 7.58, 9.02, 0.078), (5.2, 7.58, 9.3, 0.08), (9.8, 7.58, 9.3, 0.078), (10.55, 7.58, 9.02, 0.078), (10.8, 7.58, 8.3, 0.08), (10.8, 7.56, 3.5, 0.08), (10.8, 7.3, 2.95, 0.078), (10.8, 6.82, 2.8, 0.075)],
        0: [(4.2, 6.82, 2.8, 0.1), (4.2, 7.4, 3.1, 0.1), (4.2, 7.56, 8.2, 0.1), (4.8, 7.56, 9.25, 0.1), (10.2, 7.56, 9.25, 0.1), (10.8, 7.56, 8.2, 0.1), (10.8, 7.4, 3.1, 0.1), (10.8, 6.82, 2.8, 0.1)]}
# ✂️ The generalisation named by hand (ceiling of the houses: 75 % of the 1:50 sheet at 1:100, 60 % at 1:200, 40 % at 1:500, per view and for the solids): what each coarser scale leaves out on top of the cuts written into `paint`.
LEFT_OUT = {
    100: {E_: "bed-mullion", P_: "water-light", "model": "bed-glint-w west-glint roof-cast deck-cast terrace-shade shade-bar-west step-east step-west step-pool podium tech-glass heat-pump hatch balcony-plate-* eye-east-?[02468]"},
    200: {F_: "soil-drop west-glint", "model": "terrace-shade shade-bar-west step-pool hatch balcony-plate-* eye-east-?[02468] terrace-plate-* shade-bar shade-upper loggia-railing soffit-street soffit-garden water-deep rope-b door bath-glass"},
}


def paint(scale):
    p = House("twin-cantilever-house", scale, PALETTE)
    p.brush, at, grain = True, p.at, "granulation" if scale <= 100 else None
    p.terrain += ("coping", "water", "wave")
    # ---- side elevation, from the street (north)
    p.rect(E_, "soil", "site", "soil", -6, -3, 22, 0, ((0.02, -0.02, 0.015, -0.01), (0.04, -0.03), (-0.05, 0.04, -0.04), (0.04, -0.03)), 17.5, hatch=grain)
    p.touch(E_, "lawn", "site", "lawn-d", [(-6, 0.0, K), (2, 0.012), (12, -0.008), (22, 0.0, K), (22, -0.1 - 0.05 * (3 - p.level), K), (10, -0.12 - 0.05 * (3 - p.level)), (-6, -0.1 - 0.05 * (3 - p.level), K)], 17.6)
    if at(1): p.touch(E_, "soil-drop", "site", "soil-d", [(16.5, -2.96), (22, -2.96, K), (22, -1.8), (20.6, -2.2), (18.6, -2.7)], 17.7)
    if at(3): p.touch(E_, "soil-deep", "site", "soil-m", [(-6, -2.97, K), (-6, -2.1), (1, -1.95), (8, -2.2), (15, -2.0), (22, -2.15), (22, -2.97, K)], 17.55)
    if at(1): p.rect(E_, "terrace-plate", "house", "plate", 4.4, 6.85, 10.6, 7.65, (0.01, 0.008, 0, 0.008), 5.5, "glazing")
    p.rect(E_, "bar", "house", "render", 0, 0, 16, 3.75, ((0.02, -0.015, 0.012, -0.01), (0.012, -0.01), 0, (0.012, -0.01)), 5.5)
    if at(1):
        p.rect(E_, "bath-glass", "house", "glass", 1.2, 1.9, 2.8, 2.6, (0.01, 0.008, 0.008, 0.008), 5.51, "glazing")
        p.rect(E_, "clerestory", "house", "glass", 11.8, 1.9, 15.0, 2.6, (0.01, 0.008, 0.008, 0.008), 5.51, "glazing")
        p.touch(E_, "shade-bar", "house", "shade", [(15.3, 0.03, K), (15.98, 0.03, K), (15.98, 3.7, K), (15.5, 3.6), (15.4, 1.8)], 5.52)
    if at(2): p.touch(E_, "clerestory-deep", "house", "glint", [(13.6, 1.93), (14.96, 1.93, K), (14.96, 2.5), (14.3, 2.2)], 5.53)
    if at(3): p.line(E_, "parapet-line", "house", [(0.1, 3.26), (2.0, 3.27), (3.9, 3.26)], 5.53)
    if at(3): p.line(E_, "parapet-line-w", "house", [(11.1, 3.26), (13.5, 3.27), (15.9, 3.26)], 5.53)
    if at(2): p.rect(E_, "heat-pump", "house", "unit", 3.1, 0.1, 3.55, 1.0, (0.008, 0, 0, 0.008), 7.5, "texture")
    p.rect(E_, "entrance", "house", "render", 4, 0, 11, 3.0, (0, (0.012, -0.01), 0, (0.012, -0.01)), 8.5)
    if at(1):
        p.rect(E_, "door", "house", "door", 5.4, 0.3, 6.4, 2.4, (0.008, 0.008, 0, 0.008), 8.51, "texture")
        p.touch(E_, "cast-entrance", "house", "cool", [(4.03, 2.98, K), (10.97, 2.98, K), (10.97, 1.1, K), (9.2, 1.45), (6.5, 1.75), (4.03, 1.9, K)], 8.52)
    if at(2):
        p.rect(E_, "tech-glass", "house", "glass", 8.4, 1.9, 9.6, 2.6, (0.008, 0.008, 0.008, 0.008), 8.51, "glazing")
        p.wash(E_, "podium", "site", "stone", [(5.0, 0.0, K), (5.0, 0.14, K), (5.2, 0.14, K), (5.2, 0.28, K), (6.8, 0.28, K), (6.8, 0.0, K)], 10.05, curve=False)
    p.rect(E_, "upper", "house", "render", 4, 2.85, 11, 6.85, ((0.015, -0.012), (0.012, -0.01), (0.012, -0.01), (0.01, -0.012)), 12.5)
    if at(1):
        p.rect(E_, "bed-glass-e", "house", "glass", 4.6, 3.4, 7.3, 5.9, (0.012, 0.008, -0.008, 0.01), 12.51, "glazing")
        p.rect(E_, "bed-glass-w", "house", "glass", 7.7, 3.4, 10.4, 5.9, (0.012, 0.01, -0.008, 0.008), 12.51, "glazing")
        p.touch(E_, "bed-glint-w", "house", "glint", [(9.0, 3.44, K), (10.36, 3.44, K), (10.36, 5.7, K), (10.0, 5.0), (9.5, 4.1)], 12.52)
        p.touch(E_, "shade-upper", "house", "shade", [(4.03, 2.88, K), (10.98, 2.88, K), (10.98, 6.8, K), (10.6, 6.7), (10.52, 4.5), (10.45, 3.3), (4.03, 3.25, K)], 12.53)
    else:
        p.rect(E_, "bed-glass", "house", "glass", 4.6, 3.4, 10.4, 5.9, (0.01, 0.008, -0.008, 0.01), 12.51, "glazing")
        p.touch(E_, "drop", "house", "shade", [(4.1, 2.9, K), (10.95, 2.9, K), (10.95, 6.6, K), (10.3, 6.2), (10.0, 3.6), (4.2, 3.4, K)], 12.53)
    if at(2):
        p.touch(E_, "bed-glint-e", "house", "glint", [(5.9, 3.44, K), (7.26, 3.44, K), (7.26, 5.7, K), (6.9, 5.0), (6.4, 4.1)], 12.52)
        p.touch(E_, "soffit", "house", "deep", [(4.03, 2.86, K), (10.97, 2.86, K), (10.9, 3.0), (7.5, 3.02), (4.05, 2.98, K)], 12.54)
        p.line(E_, "bed-mullion", "house", [(7.5, 3.3), (7.51, 4.6), (7.5, 6.0)], 12.55)
    if at(3):
        p.wash(E_, "bed-light-e", "house", "light", [(4.75, 4.6), (5.1, 5.75), (5.35, 5.75), (5.0, 4.5)], 12.55, role="detail")
        p.wash(E_, "bed-light-w", "house", "light", [(7.85, 4.6), (8.2, 5.75), (8.45, 5.75), (8.1, 4.5)], 12.55, role="detail")
        p.line(E_, "roof-line", "house", [(4.1, 6.12), (7.4, 6.13), (10.9, 6.12)], 12.55)
        p.line(E_, "lawn-blade-a", "site", [(-3.2, 0.0), (-3.12, 0.12)], 17.8)
        p.line(E_, "lawn-blade-b", "site", [(19.6, 0.0), (19.7, 0.13)], 17.8)
    p.cast(E_, "ground-dash", "site", [(3.6, 0.0), (7.5, 0.012 * (4 - p.level)), (11.6, 0.0), (11.2, -0.045 * (4 - p.level)), (4.4, -0.045 * (4 - p.level))])
    # ---- front, from the west (+x): street on the left, garden on the right
    p.rect(F_, "soil", "site", "soil", -17.5, -3, 17.5, 0, ((0.02, -0.02, 0.015, -0.01), (0.04, -0.03), (0.04, -0.05, 0.04), (0.03, -0.04)), 22, hatch=grain)
    p.touch(F_, "lawn", "site", "lawn-d", [(-15, 0.0, K), (-5, 0.012), (6, -0.008), (17.5, 0.0, K), (17.5, -0.1 - 0.05 * (3 - p.level), K), (4, -0.12 - 0.05 * (3 - p.level)), (-15, -0.1 - 0.05 * (3 - p.level), K)], 22.1)
    if at(1):
        p.touch(F_, "street", "site", "asphalt", [(-17.5, -0.12, K), (-16.5, -0.12, K), (-16.5, 0.0, K), (-15.0, 0.0, K), (-15.0, -0.3, K), (-17.5, -0.35, K)], 22.1)
        p.touch(F_, "soil-drop", "site", "soil-d", [(11, -2.96), (17.5, -2.96, K), (17.5, -1.8), (15.8, -2.2), (13.4, -2.7)], 22.2)
    if at(3): p.touch(F_, "soil-deep", "site", "soil-m", [(-17.5, -2.97, K), (-17.5, -2.05), (-9, -2.2), (0, -1.95), (9, -2.15), (17.5, -2.0), (17.5, -2.97, K)], 22.05)
    p.rect(F_, "upper", "house", "render", -12.5, 2.85, 9.5, 6.85, ((0.02, -0.015, 0.012, -0.012, 0.015), (0.012, -0.01), (0.012, -0.012, 0.01), (0.01, -0.012)), 11)
    for i, z in enumerate(EYES):
        if at(1) or i % 2 == 0:
            grow = 0.2 if at(1) else 0.32
            p.rect(F_, f"eye-{i + 1:02d}", "house", "glass" if at(3) else "glint", z - grow, 4.9 - grow + 0.01 * (i % 3), z + grow, 4.9 + grow + 0.01 * (i % 3), (0.008, 0.006, 0.008, 0.006), 11.01, "glazing")
            if at(3): p.touch(F_, f"eye-{i + 1:02d}-deep", "house", "glint", [(z - 0.08, 4.72), (z + 0.18, 4.72, K), (z + 0.18, 5.02), (z + 0.04, 4.86)], 11.02)
    if at(1):
        p.touch(F_, "soffit-street", "house", "deep", [(-12.47, 2.86, K), (-8.5, 2.86, K), (-8.5, 3.02, K), (-10.5, 3.04), (-12.45, 3.0, K)], 11.03)
        p.touch(F_, "soffit-garden", "house", "deep", [(2.5, 2.86, K), (9.47, 2.86, K), (9.45, 3.0, K), (6.0, 3.04), (2.5, 3.02, K)], 11.03)
        p.touch(F_, "shade-upper", "house", "shade", [(8.75, 3.05), (9.48, 3.05, K), (9.48, 6.8, K), (9.0, 6.7), (8.9, 4.8)], 11.03)
        p.rect(F_, "terrace-plate", "house", "plate", -5.5, 6.85, 2.7, 7.65, (0.01, 0.008, 0, 0.008), 10.8, "glazing")
        p.rect(F_, "balcony-plate", "house", "plate", 3.7, 6.85, 9.1, 7.51, (0.01, 0.008, 0, 0.008), 10.8, "glazing")
    else:
        p.touch(F_, "drop", "house", "shade", [(2.6, 2.9, K), (9.45, 2.9, K), (9.45, 6.6, K), (8.6, 6.2), (8.3, 3.7), (2.7, 3.4, K)], 11.03)
    if at(3): p.line(F_, "roof-line", "house", [(-12.4, 6.12), (-4.0, 6.13), (3.0, 6.115), (9.4, 6.12)], 11.04)
    p.rect(F_, "entrance", "house", "render", -8.5, 0, -5.5, 3.0, (0, 0, 0, (0.012, -0.01)), 11.1)
    if at(1): p.touch(F_, "cast-entrance", "house", "cool", [(-8.47, 2.83, K), (-5.5, 2.83, K), (-5.5, 1.7, K), (-7.0, 2.0), (-8.47, 2.2, K)], 11.11)
    p.rect(F_, "bar", "house", "render", -5.5, 0, 2.5, 3.75, ((0.015, -0.012), (0.012, -0.01), 0, (0.01, -0.012)), 16)
    p.rect(F_, "west-glass", "house", "glass", -3.5, 0.3, 0.5, 2.7, (0.012, 0.008, -0.008, 0.01), 16.01, "glazing")
    if at(1):
        p.touch(F_, "west-glint", "house", "glint", [(-1.4, 0.34, K), (0.46, 0.34, K), (0.46, 2.5, K), (0.0, 1.9), (-0.7, 0.9)], 16.02)
        p.touch(F_, "shade-bar", "house", "shade", [(1.85, 0.03, K), (2.48, 0.03, K), (2.48, 3.7, K), (2.05, 3.6), (1.95, 1.8)], 16.02)
    p.rect(F_, "pool-box", "site", "larch-d", 10.8, 0.0, 11.6, 0.6, (0.006, 0.006, 0, 0.006), 15.6, "texture")
    if at(2):
        p.line(F_, "west-mullion", "house", [(-1.5, 0.3), (-1.49, 1.5), (-1.5, 2.7)], 16.03)
        p.rect(F_, "step-west", "site", "larch", 5.7, 0.0, 6.05, 0.14, (0.004, 0.004, 0, 0), 16, "texture")
        p.touch(F_, "coping", "site", "stone", [(10.25, 0.0, K), (10.25, 0.06, K), (14.55, 0.06, K), (14.55, 0.0, K)], 14.35)
    if at(3):
        p.wash(F_, "west-light", "house", "light", [(-3.3, 1.5), (-2.95, 2.55), (-2.7, 2.55), (-3.05, 1.4)], 16.03, role="detail")
        p.line(F_, "parapet-line", "house", [(-5.4, 3.26), (-1.5, 3.27), (2.4, 3.26)], 16.03)
        p.line(F_, "lawn-blade-a", "site", [(-13.4, 0.0), (-13.32, 0.12)], 22.3)
        p.line(F_, "lawn-blade-b", "site", [(16.2, 0.0), (16.28, 0.13)], 22.3)
    p.wash(F_, "deck", "site", "larch", [(2.5, 0.0, K), (2.5, 0.28, K), (6.0, 0.29), (9.8, 0.28, K), (10.25, 0.14, K), (10.25, 0.0, K)] if at(1) else [(2.5, 0.0, K), (2.5, 0.4, K), (6.0, 0.42), (10.25, 0.4, K), (10.25, 0.0, K)], 16)
    p.cast(F_, "ground-dash", "site", [(-12.9, 0.0), (-10.5, 0.012 * (4 - p.level)), (-8.6, 0.0), (-9.0, -0.045 * (4 - p.level)), (-12.3, -0.045 * (4 - p.level))])
    p.cast(F_, "ground-dash-garden", "site", [(2.6, 0.0), (6.0, 0.012 * (4 - p.level)), (9.9, 0.0), (9.4, -0.045 * (4 - p.level)), (3.4, -0.045 * (4 - p.level))])
    # ---- plan
    p.rect(P_, "lawn", "site", "lawn", -6, -17.5, 22, 17.5, ((0.04, -0.04, 0.03, -0.03), (-0.04, 0.04, -0.03, 0.04), (0.04, -0.04, 0.04), (0.04, -0.03, 0.04)), 0)
    p.touch(P_, "lawn-drop", "site", "lawn-d", [(10, -14.9), (21.9, -14.9, K), (21.9, -4), (20.4, -8), (17.5, -11.5), (14, -13.8)], 0.01)
    p.touch(P_, "street", "site", "asphalt", [(-6, -17.45, K), (-6, -16.5, K), (8, -16.52), (22, -16.5, K), (22, -17.45, K)], 0.02)
    if at(1):
        p.touch(P_, "street-walk", "site", "paving", [(-6, -16.5, K), (-6, -15.0, K), (8, -15.02), (22, -15.0, K), (22, -16.5, K)], 0.02)
        p.touch(P_, "path", "site", "paving", [(5.2, -15.0, K), (5.2, -8.5, K), (6.6, -8.5, K), (6.6, -15.0, K)], 0.03)
    if at(3):
        p.touch(P_, "lawn-east", "site", "lawn-d", [(-5.2, 6.0), (-2.4, 9.2), (-1.0, 5.0), (-3.0, 2.5)], 0.01)
        p.touch(P_, "lawn-south", "site", "lawn-d", [(15.0, 15.4), (19.5, 16.8), (20.6, 14.0), (17.0, 13.4)], 0.01)
    p.cast(P_, "ground-pool", "site", [(0, -5.5, K), (3.9, -5.5), (4.0, -12.5, K), (11.0, -12.5, K), (12.9, -11.6), (13.0, -6.6), (16.2, -6.5), (17.5, -5.0), (17.6, 1.6), (16.0, 2.5, K), (12.9, 2.6), (13.0, 8.2), (11.0, 9.5, K), (11.0, -5.5, K), (11.0, -8.5), (4.0, -8.5), (4.0, -6.6), (0.4, -6.5)])
    p.rect(P_, "coping", "site", "stone", 1.65, 10.25, 14.35, 14.55, ((0.012, -0.01), 0.01, (-0.01, 0.012), 0.01), 0.04)
    p.rect(P_, "water", "pool-water", "water", 2.0, 10.6, 14.0, 14.2, ((0.01, -0.01), 0.008, (0.01, -0.008), 0.008), 0.05, "glazing")
    p.touch(P_, "water-deep", "pool-water", "wave", [(7.0, 10.65), (13.95, 10.65, K), (13.95, 13.4), (12.0, 11.9), (9.5, 11.1)], 0.06)
    p.rect(P_, "pool-box", "site", "larch-d", 14.8, 10.8, 15.6, 11.6, (0.006, 0.006, 0.006, 0.006), 0.6, "texture")
    if at(2):
        p.touch(P_, "wave-a", "pool-water", "wave", [(3.0, 13.2), (4.6, 13.45), (6.2, 13.2), (4.6, 13.3)], 0.06)
        p.wash(P_, "water-light", "pool-water", "light", [(2.6, 11.6), (4.0, 12.4), (5.6, 12.3), (4.2, 11.4)], 0.07, role="detail")
        p.rect(P_, "heat-pump", "house", "unit", 3.1, -7.5, 3.55, -6.4, (0.006, 0, 0.006, 0.006), 1.0, "texture")
        p.rect(P_, "podium", "site", "stone", 5.0, -10.05, 6.8, -8.5, (0, 0.008, 0.008, 0.008), 0.28)
    if at(3):
        p.touch(P_, "wave-b", "pool-water", "wave", [(8.0, 13.5), (9.4, 13.75), (11.0, 13.5), (9.4, 13.6)], 0.06)
        p.line(P_, "coping-line", "site", [(1.9, 10.45), (8.0, 10.46), (14.1, 10.45)], 0.07)
    p.wash(P_, "deck", "site", "larch", [(0, 2.5, K), (16, 2.5, K), (16.012, 4.1), (16, 5.7, K), (13.5, 5.71), (11, 5.7, K), (11, 9.8, K), (7.5, 9.812), (4, 9.8, K), (4, 5.7, K), (2.0, 5.71), (0, 5.7, K), (-0.012, 4.1)], 0.28)
    if at(1): p.touch(P_, "deck-cast", "site", "larch-d", [(11.0, 2.55, K), (12.7, 2.6), (12.8, 5.65), (11.0, 5.68, K)], 0.29)
    if at(2):
        p.rect(P_, "step-east", "site", "larch", 0, 5.7, 4, 6.05, (0, 0, 0.006, 0), 0.14)
        p.rect(P_, "step-west", "site", "larch", 11, 5.7, 16, 6.05, (0, 0, 0.006, 0), 0.14)
        p.rect(P_, "step-pool", "site", "larch", 4, 9.8, 11, 10.25, (0, 0, 0.006, 0), 0.14)
        for i, z in enumerate((3.3, 4.1, 4.9) if not at(3) else (2.9, 3.3, 3.7, 4.1, 4.5, 4.9, 5.3)):
            p.line(P_, f"board-{i + 1}", "site", [(0.1 if i % 2 else 11.2, z), (13.0, z + 0.008), (15.9, z)], 0.3)
    p.rect(P_, "bar", "house", "render", 0, -5.5, 16, 2.5, ((0.015, -0.012, 0.012), (0.012, -0.01), (0.012, -0.012, 0.01), (0.01, -0.012)), 3.75)
    if at(1):
        p.touch(P_, "roof-east", "house", "roof", [(0.4, -5.1, K), (0.4, 2.1, K), (4.0, 2.1, K), (4.0, -5.1, K)], 3.76, hatch=grain)
        p.touch(P_, "roof-west", "house", "roof", [(11.0, -5.1, K), (11.0, 2.1, K), (15.6, 2.1, K), (15.6, -5.1, K)], 3.76, hatch=grain)
        p.touch(P_, "roof-cast", "house", "shade", [(11.0, 2.05, K), (12.9, 2.0), (13.0, -5.05), (11.0, -5.05, K)], 3.77)
    p.rect(P_, "upper", "house", "render", 4, -12.5, 11, 9.5, ((0.012, -0.01), (0.015, -0.012, 0.012, -0.01), (0.01, -0.012), (0.012, -0.015, 0.01, -0.012)), 6.85)
    p.touch(P_, "terrace", "house", "roof", [(4.4, -12.1, K), (4.4, 9.1, K), (10.6, 9.1, K), (10.6, -12.1, K)], 6.86, hatch=grain)
    p.touch(P_, "terrace-shade", "house", "shade", [(8.4, -12.05), (10.55, -12.05, K), (10.55, 7.0), (9.9, 0.0), (9.2, -7.0)], 6.87)
    if at(1): p.rect(P_, "hatch", "house", "plate", 4.4, -3.15, 5.55, 0.91, (0.006, 0.006, 0.006, 0.006), 6.88, "glazing")
    if at(2):
        p.rect(P_, "terrace-plate-e", "house", "glint", 4.16, -5.5, 4.24, 2.7, (0, 0.004, 0, 0.004), 7.65, "glazing")
        p.rect(P_, "terrace-plate-w", "house", "glint", 10.76, -5.5, 10.84, 2.7, (0, 0.004, 0, 0.004), 7.65, "glazing")
        p.rect(P_, "terrace-plate-end", "house", "glint", 4.4, -5.54, 10.6, -5.46, (0.004, 0, 0.004, 0), 7.65, "glazing")
    if at(3):
        p.wash(P_, "terrace-light", "house", "light", [(4.8, 4.2), (5.4, 7.4), (6.8, 7.6), (6.2, 4.4)], 6.88, role="detail")
        p.line(P_, "parapet-line", "house", [(4.4, -12.1), (4.41, -2.0), (4.4, 9.1, K), (7.5, 9.11), (10.6, 9.1)], 6.89)
        p.touch(P_, "hatch-glint", "house", "glint", [(4.9, -3.1), (5.5, -3.1, K), (5.5, -1.2), (5.2, -2.2)], 6.89)
    p.pipe("pipe", "house", "pipe", PIPE[3 if at(2) else p.level])
    if "swing-seat" in p.s.bones and at(1):
        for name, x in (("rope-a", 7.29), ("rope-b", 7.71)):
            p.pipe(name, "swing-seat", "rope", [(x, 2.85, 7.0, 0.012 * (4 - p.level)), (x + 0.004, 1.7, 7.0, 0.012 * (4 - p.level)), (x, 0.55, 7.0, 0.012 * (4 - p.level))], views=(F_,) if x > 7.5 else ())
        p.pipe("seat", "swing-seat", "larch-d", [(7.24, 0.55, 7.0, 0.05 if at(2) else 0.08), (7.5, 0.552, 7.0, 0.055 if at(2) else 0.085), (7.76, 0.55, 7.0, 0.05 if at(2) else 0.08)], views=())
        p.touch(F_, "seat", "swing-seat", "larch-d", [(6.75, 0.5, K), (6.75, 0.6, K), (7.25, 0.6, K), (7.25, 0.5, K)], 7.8)
    # ---- the model
    e = (0.12, 0.08, 0.05, 0.05)[p.level]
    p.lump("soil", "site", "soil", (-6, 22), (-3, -0.1), (-17.5, 17.5), role="ground", ease=e)
    p.lump("lawn", "site", "lawn", (-6, 22), (-0.1, 0), (-15.0, 17.5), role="ground", ease=0.03)
    p.lump("street", "site", "asphalt", (-6, 22), (-0.3, -0.06), (-17.5, -15.0), role="ground", ease=0.03)
    p.lump("coping", "site", "stone", (1.65, 14.35), (-0.05, 0.05), (10.25, 14.55), role="ground", ease=0.03)
    p.lid("water", "pool-water", "water", (2.0, 14.0), (10.6, 14.2), 0.05, proud=0.02, thick=0.1, solid="ground")
    if at(1): p.lid("water-deep", "pool-water", "wave", (8.5, 13.9), (10.7, 12.4), 0.07, proud=0.015, thick=0.04, solid="ground")
    p.lump("bar", "house", "render", (0, 16), (0, 3.75), (-5.5, 2.5), role="body", ease=e, swell=(0.02, 0.02))
    p.lump("entrance", "house", "render", (4, 11), (0, 3.0), (-8.5, -5.4), role="body", ease=e)
    p.lump("upper", "house", "render", (4, 11), (2.85, 6.85), (-12.5, 7.95 if at(1) else 9.5), role="body", ease=e, swell=(0.02, 0.0))
    if at(1):
        p.lump("loggia-floor", "house", "render", (4, 11), (2.85, 3.3), (7.9, 9.5), role="body", ease=0.03)
        p.lump("loggia-roof", "house", "render", (4, 11), (6.1, 6.85), (7.9, 9.5), role="body", ease=0.03)
        p.lump("loggia-east", "house", "render", (4, 4.4), (3.27, 6.13), (7.9, 9.5), role="body", ease=0.03)
        p.lump("loggia-west", "house", "render", (10.6, 11), (3.27, 6.13), (7.9, 9.5), role="body", ease=0.03)
        p.pane("loggia-railing", "house", "plate", "n", 4.4, 10.6, 3.3, 4.4, 9.4, proud=0.0, thick=0.05)
        p.pane("loggia-glass-e", "house", "glass", "n", 4.4, 6.45, 3.3, 6.1, 7.95, proud=0.03, thick=0.08)
        p.pane("loggia-glass-door", "loggia-door", "glass", "n", 6.45, 8.55, 3.3, 6.1, 7.95, proud=0.06, thick=0.08)
        p.pane("loggia-glass-w", "house", "glass", "n", 8.55, 10.6, 3.3, 6.1, 7.95, proud=0.03, thick=0.08)
        p.lid("roof-east", "house", "roof", (0.4, 4.0), (-5.1, 2.1), 3.75, proud=0.02, thick=0.08)
        p.lid("roof-west", "house", "roof", (11.0, 15.6), (-5.1, 2.1), 3.75, proud=0.02, thick=0.08)
        p.lump("soffit-street", "house", "deep", (4.06, 10.94), (2.8, 2.86), (-12.44, -8.56), ease=0.02)
        p.lump("soffit-garden", "house", "deep", (4.06, 10.94), (2.8, 2.86), (2.56, 9.44), ease=0.02)
        p.pane("shade-upper", "house", "shade", "s", 10.45, 10.97, 2.9, 6.8, -12.5, proud=0.02, thick=0.06, solid="texture")
        p.pane("shade-bar", "house", "shade", "s", 15.3, 15.97, 0.05, 3.7, -5.5, proud=0.02, thick=0.06, solid="texture")
        p.pane("shade-bar-west", "house", "shade", "e", 1.9, 2.47, 0.05, 3.7, 16.0, proud=0.02, thick=0.06, solid="texture")
        p.pane("terrace-plate-e", "house", "plate", "w", -5.5, 2.7, 6.85, 7.65, 4.2, proud=0.0, thick=0.05)
        p.pane("terrace-plate-w", "house", "plate", "e", -5.5, 2.7, 6.85, 7.65, 10.8, proud=0.0, thick=0.05)
        p.pane("terrace-plate-end", "house", "plate", "s", 4.4, 10.6, 6.85, 7.65, -5.5, proud=0.0, thick=0.05)
        p.pane("balcony-plate-e", "house", "plate", "w", 3.7, 9.1, 6.85, 7.5, 4.2, proud=0.0, thick=0.05)
        p.pane("balcony-plate-w", "house", "plate", "e", 3.7, 9.1, 6.85, 7.5, 10.8, proud=0.0, thick=0.05)
        p.pane("balcony-plate-tip", "house", "plate", "n", 4.4, 10.6, 6.85, 7.5, 9.3, proud=0.0, thick=0.05)
        p.lid("hatch", "house", "plate", (4.4, 5.55), (-3.15, 0.91), 6.85, proud=0.05, thick=0.12, solid="glazing")
        p.pane("door", "house", "door", "s", 5.4, 6.4, 0.3, 2.4, -8.5, proud=0.03, thick=0.08, solid="body")
        p.pane("bath-glass", "house", "glass", "s", 1.2, 2.8, 1.9, 2.6, -5.5, proud=0.03, thick=0.08)
        p.pane("clerestory", "house", "glass", "s", 11.8, 15.0, 1.9, 2.6, -5.5, proud=0.03, thick=0.08)
        p.pane("office-glass", "house", "glass", "n", 0.9, 3.5, 0.3, 2.7, 2.5, proud=0.03, thick=0.08)
        p.pane("dining-glass", "house", "glass", "n", 5.0, 7.5, 0.3, 2.7, 2.5, proud=0.03, thick=0.08)
        p.pane("slide-glass", "sliding-door", "glass", "n", 7.5, 10.0, 0.3, 2.7, 2.5, proud=0.06, thick=0.08)
        p.pane("living-glass", "house", "glass", "n", 11.6, 15.2, 0.3, 2.7, 2.5, proud=0.03, thick=0.08)
        p.pane("office-window", "house", "glass", "w", -0.9, 1.3, 1.2, 2.6, 0.0, proud=0.03, thick=0.08)
    p.lid("terrace", "house", "roof", (4.4, 10.6), (-12.1, 9.1), 6.85, proud=0.02, thick=0.08)
    p.lid("terrace-shade", "house", "shade", (9.0, 10.55), (-12.0, 6.0), 6.87, proud=0.02, thick=0.06)
    thick, proud = (0.2, 0.12, 0.08, 0.08)[p.level], (0.1, 0.05, 0.03, 0.03)[p.level]
    if at(1):
        p.pane("bed-glass-e", "house", "glass", "s", 4.6, 7.3, 3.4, 5.9, -12.5, proud=proud, thick=thick)
        p.pane("bed-glass-w", "house", "glass", "s", 7.7, 10.4, 3.4, 5.9, -12.5, proud=proud, thick=thick)
    else: p.pane("bed-glass", "house", "glass", "s", 4.6, 10.4, 3.4, 5.9, -12.5, proud=proud, thick=thick)
    p.pane("west-glass", "house", "glass", "e", -3.5, 0.5, 0.3, 2.7, 16.0, proud=proud, thick=thick)
    for i, z in enumerate(EYES):
        if at(1) or i % 2 == 0:
            grow = 0.2 if at(1) else 0.32
            p.pane(f"eye-{i + 1:02d}", "house", "glint", "e", z - grow, z + grow, 4.9 - grow, 4.9 + grow, 11.0, proud=proud, thick=thick)
            if at(1): p.pane(f"eye-east-{i + 1:02d}", "house", "glint", "w", z - grow, z + grow, 4.9 - grow, 4.9 + grow, 4.0, proud=proud, thick=thick)
    p.lump("deck-strip", "site", "larch", (0, 16), (0, 0.28 if at(1) else 0.4), (2.5, 5.7), role="body", ease=0.03)
    p.lump("deck-tongue", "site", "larch", (4, 11), (0, 0.28 if at(1) else 0.4), (5.6, 9.8 if at(1) else 10.25), role="body", ease=0.03)
    if at(1): p.lump("step-pool", "site", "larch", (4, 11), (0, 0.14), (9.7, 10.25), role="body", ease=0.02)
    p.lump("pool-box", "site", "larch-d", (14.8, 15.6), (0, 0.6), (10.8, 11.6), role="body", ease=0.03)
    if at(2):
        p.lump("step-east", "site", "larch", (0, 4), (0, 0.14), (5.6, 6.05), role="body", ease=0.02)
        p.lump("step-west", "site", "larch", (11, 16), (0, 0.14), (5.6, 6.05), role="body", ease=0.02)
        p.lid("deck-cast", "site", "larch-d", (11.0, 12.7), (2.6, 5.65), 0.28, proud=0.012, thick=0.05)
        p.lump("heat-pump", "house", "unit", (3.1, 3.55), (0.1, 1.0), (-7.5, -6.4), role="body", ease=0.04)
        p.lump("podium", "site", "stone", (5.0, 6.8), (0, 0.28), (-10.05, -8.5), role="body", ease=0.03)
        p.pane("tech-glass", "house", "glass", "s", 8.4, 9.6, 1.9, 2.6, -8.5, proud=0.03, thick=0.08)
        p.pane("bed-glint-w", "house", "glint", "s", 9.1, 10.35, 3.45, 5.3, -12.53, proud=0.02, thick=0.04, solid="texture")
        p.pane("west-glint", "house", "glint", "e", -1.2, 0.45, 0.35, 2.2, 16.03, proud=0.02, thick=0.04, solid="texture")
        p.lid("roof-cast", "house", "shade", (11.0, 12.9), (-5.05, 2.05), 3.77, proud=0.02, thick=0.06)
    rich = at(2)
    p.leave(LEFT_OUT.get(scale, {}))
    p.finish(
        {"essence": ("A white bridge box laid across a low white bar, in watercolour: bare paper inside a light pencil line, a grey second wash on the west ends and a dark touch under both cantilevers, a cool blue shadow where the bridge crosses the entrance block. The street end is two pale ultramarine panes, the bridge wall a row of small deep-blue touches; the pool is a blue pad in a pale stone ring, the veranda a field of yellow ochre, the swing two sepia threads with an ochre seat, the pipe one loop of burnt sienna over the roof balcony; the site is a sienna block with a green lawn edge and a grey street.", "Ein weisser Brückenkasten quer über einem niedrigen weissen Riegel, im Aquarell: blankes Papier in leichter Bleistiftlinie, eine graue zweite Lavierung an den Westenden und ein dunkler Tupfer unter beiden Auskragungen, ein kühler blauer Schatten, wo die Brücke den Eingangsblock kreuzt. Das Strassenende sind zwei helle Ultramarinscheiben, die Brückenwand eine Reihe kleiner tiefblauer Tupfer; der Pool ist ein blaues Feld in hellem Steinring, die Veranda ein Feld in gelbem Ocker, die Schaukel zwei Sepiafäden mit Ockersitz, das Rohr eine Schlaufe gebrannter Siena über dem Dachbalkon; das Grundstück ist ein Siena-Block mit grünem Rasenrand und grauer Strasse."),
         "proportions": ("Site block 28 x 35 x 3 m; ground bar 16 x 8 m, 3.75 m high; upper bar 7 x 22 m from 2.85 to 6.85 m, cantilevers 4 m (street) and 7 m (garden); pipe 0.14 to 0.2 m thick; bridge windows painted " + ("0.4 m." if scale <= 200 else "0.64 m, every second one."), "Geländeblock 28 x 35 x 3 m; Erdgeschossriegel 16 x 8 m, 3,75 m hoch; oberer Riegel 7 x 22 m von 2,85 bis 6,85 m, Auskragungen 4 m (Strasse) und 7 m (Garten); Rohr 0,14 bis 0,2 m dick; Brückenfenster " + ("0,4 m gemalt." if scale <= 200 else "0,64 m gemalt, jedes zweite.")),
         "simplified": ("Wall build-ups are one wash; frames are single pencil strokes; the roofs are granulated fields with one shade; deck boards are a few graphite lines." if rich else "Each mass is one wash; the shade of each bar is one touch; glass is one pad per opening; the deck is one field.", "Wandaufbauten sind eine Lavierung; Rahmen sind einzelne Bleistiftstriche; die Dächer sind granulierte Felder mit einem Schatten; Deckbretter sind wenige Graphitlinien." if rich else "Jede Masse ist eine Lavierung; der Schatten jedes Riegels ist ein Tupfer; Glas ist ein Feld je Öffnung; das Deck ist ein Feld."),
         "omitted": ("Railing posts, glazing frames, the column under the bridge, the loggia front (it faces the garden and shows in none of the three views)." if rich else "Railing posts, frames, mullions, steps, heat pump, pool box, the loggia front (seen in none of the three views)" + ("." if scale == 200 else ", the swing, railing plates."), "Geländerpfosten, Verglasungsrahmen, die Stütze unter der Brücke, die Loggiafront (sie liegt zum Garten und erscheint in keiner der drei Ansichten)." if rich else "Geländerpfosten, Rahmen, Sprossen, Stufen, Wärmepumpe, Poolkiste, die Loggiafront (in keiner der drei Ansichten sichtbar)" + ("." if scale == 200 else ", die Schaukel, Brüstungsgläser."))},
        {"essence": (("Soft blocks in paper white: the low bar, the entrance block and the bridge box across them, its garden end an open loggia frame with the glass front set back behind the railing plate" if scale <= 200 else "Soft blocks in paper white: the low bar, the entrance block and the bridge box across them, closed at both ends") + "; panes stand proud of the walls, the bridge windows are deep blue pads; the roofs carry thin field and shade bodies, the soffits a dark body; the pool is a blue lid in a stone ring just proud of the lawn; the pipe is one soft loop.", ("Weiche Blöcke in Papierweiss: der niedrige Riegel, der Eingangsblock und der Brückenkasten quer darüber, sein Gartenende ein offener Loggiarahmen mit hinter der Brüstungsplatte zurückgesetzter Glasfront" if scale <= 200 else "Weiche Blöcke in Papierweiss: der niedrige Riegel, der Eingangsblock und der Brückenkasten quer darüber, an beiden Enden geschlossen") + "; Scheiben stehen vor den Wänden, die Brückenfenster sind tiefblaue Felder; die Dächer tragen dünne Feld- und Schattenkörper, die Untersichten einen dunklen Körper; der Pool ist ein blauer Deckel in einem Steinring knapp über dem Rasen; das Rohr ist eine weiche Schlaufe."),
         "proportions": (f"As the drawing of this scale; panes {thick} m thick and {proud} m proud; the water lid lies 0.07 m above the lawn so that it shows.", f"Wie die Zeichnung dieses Massstabs; Scheiben {thick} m dick und {proud} m vorstehend; der Wasserdeckel liegt 0,07 m über dem Rasen, damit er sichtbar ist.".replace("0.", "0,")),
         "simplified": ("Roofs are lids without parapet relief; the pool is a lid, not a basin; steps are single soft slabs.", "Dächer sind Deckel ohne Attikarelief; der Pool ist ein Deckel, kein Becken; Stufen sind einzelne weiche Platten."),
         "omitted": ("Graphite strokes as bodies, railing posts, frames, the column under the bridge.", "Graphitstriche als Körper, Geländerpfosten, Rahmen, die Stütze unter der Brücke.")},
        NOTES)


if __name__ == "__main__":
    for scale in sys.argv[1:] or ["50", "100", "200", "500"]: paint(int(scale))
