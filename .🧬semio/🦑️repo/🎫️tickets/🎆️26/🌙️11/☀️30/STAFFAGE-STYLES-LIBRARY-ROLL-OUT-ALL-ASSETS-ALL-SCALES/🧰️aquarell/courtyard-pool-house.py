"""🎨 Courtyard pool house in aquarell: a single-storey white U around a courtyard with an L-shaped lap pool; the east arm reaches 4 m over the pool end, a larch veranda runs under a canopy on ten bowed magenta pipes, and a magenta rail rings the roof balcony."""
import sys
from h_kit import *

PALETTE = {
    "render": ("insulated-render", "paper", 0.95), "shade": ("insulated-render", "neutral-tint-pale", 0.75), "cool": ("insulated-render", "shadow-blue", 0.7), "deep": ("concrete", "neutral-tint", 0.45),
    "roof": ("roof-insulation", "neutral-tint-pale", 0.8), "glass": ("glass", "ultramarine-pale", 0.75), "glint": ("glass", "ultramarine", 0.5), "plate": ("safety-glass", "ultramarine-pale", 0.9), "light": ("insulated-render", "paper", 0.97),
    "door": ("oak", "sepia", 0.4), "larch": ("larch", "yellow-ochre-pale", 0.8), "larch-d": ("larch", "yellow-ochre", 0.55), "pipe": ("magenta-steel", "alizarin", 0.5), "concrete": ("concrete", "neutral-tint-pale", 0.85),
    "lawn": ("lawn", "sap-green-pale", 0.8), "lawn-d": ("lawn", "sap-green", 0.55), "soil": ("soil", "burnt-sienna-pale", 0.7), "soil-d": ("soil", "sepia", 0.3), "soil-m": ("soil", "burnt-sienna", 0.5),
    "paving": ("paving", "paper", 0.92), "gravel": ("gravel", "neutral-tint-pale", 0.88), "stone": ("stone", "neutral-tint-pale", 0.78), "water": ("water", "ultramarine-pale", 0.7), "wave": ("water", "ultramarine", 0.5), "unit": ("aluminium", "neutral-tint", 0.45),
}
NOTES = ("Painted by hand for the aquarell style on the rig of the courtyard pool house; the realistic model was only read for the plot, the levels, the outline of the U and its cantilevering east arm, the openings, the canopy and veranda, the pool, the roof balcony and the course of the magenta pipes.",
         "Von Hand für den Aquarell-Stil auf dem Rig des Hofhauses mit Pool gemalt; das realistische Modell wurde nur für das Grundstück, die Höhen, den Umriss des U und seines auskragenden Ostarms, die Öffnungen, Vordach und Veranda, den Pool, den Dachbalkon und den Verlauf der magenta Rohre gelesen.")
G = (0.01, 0.008, -0.008, 0.008)
COLUMNS = ((8.25, 4.25, 0.28, 0.28), (8.25, 6.4, 0.4, 0), (8.25, 8.6, 0.4, 0), (8.25, 10.75, 0.28, -0.28), (10.55, 4.25, 0, 0.4), (12.95, 4.25, 0, 0.4), (15.25, 4.25, 0, 0.4), (10.55, 10.75, 0, -0.4), (12.95, 10.75, 0, -0.4), (15.25, 10.75, 0, -0.4))
WEST_EYES, EAST_EYES, TIP_EYES = (7.2, 8.4, 9.6, 10.8, 12.0), (7.2, 8.4, 9.6, 10.8, 12.0, 13.9, 15.1), (16.0, 16.7, 17.4, 18.1, 18.8)
RAIL = ((11.65, 17.85), (11.65, 12.9), (11.72, 12.72), (11.9, 12.65), (15.5, 12.65), (19.1, 12.65), (19.28, 12.72), (19.35, 12.9), (19.35, 15.3), (19.35, 17.6), (19.28, 17.78), (19.1, 17.85), (15.5, 17.85), (12.75, 17.85))
POSTS = ((12.75, 17.85, 0, 1), (14.4, 17.85, 0, 1), (16.05, 17.85, 0, 1), (17.7, 17.85, 0, 1), (19.1, 17.85, 0, 1), (19.35, 16.43, 1, 0), (19.35, 15.25, 1, 0), (19.35, 14.08, 1, 0), (19.1, 12.65, 0, -1), (17.7, 12.65, 0, -1), (16.05, 12.65, 0, -1), (14.4, 12.65, 0, -1), (12.75, 12.65, 0, -1), (11.65, 12.9, -1, 0), (11.65, 14.55, -1, 0), (11.65, 16.2, -1, 0), (11.65, 17.85, -1, 0))
# ✂️ The generalisation named by hand (ceiling of the houses: 75 % of the 1:50 sheet at 1:100, 60 % at 1:200, 40 % at 1:500, per view and for the solids): what each coarser scale leaves out on top of the cuts written into `paint`.
LEFT_OUT = {
    100: {F_: "court-glint bed-glint bed-light loggia-glint loggia-line soil-deep soil-drop rail-post-0[678]", P_: "water-light stair-tread-?", "model": "rail-post-?[02468] canopy-entrance west-shade heat-pump water-deep path balcony-plate-* bridge-soffit wc-glass bath-glass kitchen-glass hall-glass loggia-railing door tip-east-eye-[24] east-eye-[246]"},
    200: {F_: "soil-drop rail-post-04 west-shade canopy-shade balcony-plate", P_: "lawn-drop canopy-entrance balcony-shade", "model": "rail-post-0[12468] west-court-glass-? east-court-glass-? deck-west canopy-entrance west-shade water-deep path balcony-plate-* bridge-soffit wc-glass bath-glass kitchen-glass hall-glass loggia-railing door tip-east-eye-[24] east-eye-[246] column-?[02468]"},
    500: {F_: "canopy-shade stair west-plinth coping loggia-railing canopy deck column-07", P_: "lawn-drop roof-shade", "model": "bath-glass hall-glass kitchen-glass door tip-east-eye-* east-eye-[24] west-eye-2 canopy-west canopy-east coping-end deck-west deck-east study-court-glass"},
}


def paint(scale):
    p = House("courtyard-pool-house", scale, PALETTE)
    p.brush, at, grain = True, p.at, "granulation" if scale <= 100 else None
    p.terrain += ("courtyard", "coping", "water", "wave", "cellar")
    k, r = 4 - p.level, (0.16, 0.09, 0.06, 0.05)[p.level]
    bone = lambda name, other: name if name in p.s.bones else other
    eye = 0.2 if at(1) else 0.32
    def eyes(view, name, xs, depth, part):
        for i, x in enumerate(xs if at(1) else xs[::2]):
            p.rect(view, f"{name}-{i + 1}", part, "glass" if at(3) else "glint", x - eye, 2.6 - eye + 0.01 * (i % 3), x + eye, 2.6 + eye + 0.01 * (i % 3), (0.008, 0.006, 0.008, 0.006), depth, "glazing")
            if at(3): p.touch(view, f"{name}-{i + 1}-deep", part, "glint", [(x - 0.08, 2.42), (x + 0.18, 2.42, K), (x + 0.18, 2.72), (x + 0.04, 2.56)], depth + 0.01)
    # ---- side elevation, the long west arm (z = -3 face), the east arm's cantilever behind
    p.rect(E_, "soil", "site", "soil", -7, -3.5, 25, 0, ((0.02, -0.02, 0.015, -0.01), (0.04, -0.03), (-0.05, 0.04, -0.04), (0.04, -0.03)), 8, hatch=grain)
    d = 0.1 + 0.05 * k
    p.touch(E_, "lawn", "site", "lawn-d", [(-7, 0.0, K), (4, 0.012), (15, -0.008), (25, 0.0, K), (25, -d, K), (9, -d - 0.02), (-7, -d, K)], 8.1)
    if at(1): p.touch(E_, "soil-drop", "site", "soil-d", [(19, -3.46), (25, -3.46, K), (25, -2.2), (23.4, -2.7), (21.2, -3.2)], 8.2)
    if at(2): p.touch(E_, "soil-deep", "site", "soil-m", [(-7, -3.47, K), (-7, -2.4), (1, -2.25), (9, -2.5), (17, -2.3), (25, -2.45), (25, -3.47, K)], 8.05)
    p.rect(E_, "bridge", "east-cantilever", "render", 15.5, 0.34, 19.5, 4.45, ((0.012, -0.01), (0.012, -0.01), (0.01, -0.01), 0), -12.5)
    eyes(E_, "tip-eye", TIP_EYES, -12.49, "east-cantilever")
    p.touch(E_, "coping", "site", "stone", [(15.5, 0.0, K), (19.3, 0.0, K), (19.3, 0.08 + 0.03 * k, K), (15.5, 0.08 + 0.03 * k, K)], -5.7)
    if at(1):
        p.touch(E_, "bridge-soffit", "east-cantilever", "deep", [(15.5, 0.35, K), (19.47, 0.35, K), (19.4, 0.5), (17.5, 0.53), (15.5, 0.5, K)], -12.48)
        p.touch(E_, "bridge-shade", "east-cantilever", "shade", [(18.8, 0.55), (19.48, 0.55, K), (19.48, 4.4, K), (19.0, 4.3), (18.9, 2.4)], -12.48)
        p.rect(E_, "balcony-plate", "house", "plate", 11.65, 4.45, 19.35, 5.15, (0.01, 0.006, 0, 0.006), -12.6, "glazing")
    else: p.touch(E_, "drop", "east-cantilever", "shade", [(15.6, 0.4, K), (19.45, 0.4, K), (19.45, 4.2, K), (18.7, 3.8), (18.4, 1.1), (15.7, 0.8, K)], -12.48)
    p.rect(E_, "plinth", "house", "deep", 0.15, 0.0, 15.35, 0.52, (0, 0, 0, 0), 2.9, "texture")
    p.rect(E_, "west-arm", "house", "render", 0, 0.5, 15.5, 4.45, ((0.02, -0.015, 0.012, -0.01), (0.012, -0.01), (0.008, -0.008), (0.012, -0.01)), 3)
    p.rect(E_, "west-glass", "house", "glass", 2.4, 2.4, 4.8, 3.2, G, 3.01, "glazing")
    p.rect(E_, "bath-glass", "house", "glass", 13.0, 1.5, 14.6, 3.2, G, 3.01, "glazing")
    eyes(E_, "west-eye", WEST_EYES, 3.01, "house")
    p.wash(E_, "steps", "site", "concrete", [(-2.7, 0, K), (-2.7, 0.3, K), (-1.8, 0.3, K), (-1.8, 0.6, K), (-0.9, 0.6, K), (-0.9, 0.9, K), (0, 0.9, K), (0, 0, K)] if at(2) else [(-2.7, 0, K), (-0.9, 0.9, K), (0, 0.9, K), (0, 0, K)], 1.0, curve=False)
    if at(1):
        p.touch(E_, "west-shade", "house", "shade", [(14.8, 0.55), (15.48, 0.55, K), (15.48, 4.4, K), (15.0, 4.3), (14.9, 2.4)], 3.02)
        p.rect(E_, "canopy", "house", "concrete", -1.5, 3.25, 0.0, 3.4 + 0.02 * k, (0.006, 0, 0, 0.006), 1.0)
    if at(2):
        p.rect(E_, "heat-pump", "site", "unit", -0.8, 0.0, -0.25, 1.0, (0.008, 0, 0, 0.008), 2.5, "texture")
        p.touch(E_, "west-glint", "house", "glint", [(3.8, 2.44, K), (4.76, 2.44, K), (4.76, 3.0, K), (4.3, 2.7)], 3.02)
        p.touch(E_, "bath-glint", "house", "glint", [(13.9, 1.54, K), (14.56, 1.54, K), (14.56, 2.9, K), (14.3, 2.2)], 3.02)
    if at(3):
        p.line(E_, "parapet-line", "house", [(0.1, 4.16), (7.5, 4.17), (15.4, 4.16)], 3.03)
        p.wash(E_, "west-light", "house", "light", [(0.5, 3.2), (1.0, 4.0), (1.4, 4.0), (0.9, 3.1)], 3.03, role="detail")
        p.line(E_, "lawn-blade-a", "site", [(-5.2, 0.0), (-5.12, 0.12)], 8.3)
        p.line(E_, "lawn-blade-b", "site", [(22.6, 0.0), (22.7, 0.13)], 8.3)
    p.cast(E_, "ground-dash", "site", [(15.6, 0.0), (17.6, 0.012 * k), (20.0, 0.0), (19.6, -0.045 * k), (16.2, -0.045 * k)])
    # ---- front, from the open side of the court (x = 19.5 tip nearest)
    p.rect(F_, "soil", "site", "soil", -8, -3.5, 24, 0, ((0.02, -0.02, 0.015, -0.01), (0.04, -0.03), (0.04, -0.05, 0.04), (0.03, -0.04)), 25, hatch=grain)
    p.touch(F_, "lawn", "site", "lawn-d", [(-8, 0.0, K), (2, 0.012), (14, -0.008), (24, 0.0, K), (24, -d, K), (8, -d - 0.02), (-8, -d, K)], 25.1)
    if at(1): p.touch(F_, "soil-drop", "site", "soil-d", [(18, -3.46), (24, -3.46, K), (24, -2.2), (22.4, -2.7), (20.2, -3.2)], 25.2)
    if at(2): p.touch(F_, "soil-deep", "site", "soil-m", [(-8, -3.47, K), (-8, -2.35), (0, -2.5), (8, -2.25), (16, -2.45), (24, -2.3), (24, -3.47, K)], 25.05)
    p.rect(F_, "bar", "house", "render", 2.5, 0.5, 12.5, 4.45, ((0.012, -0.01), 0, 0, 0), 6.5)
    p.rect(F_, "court-glass", "house", "glass", 3.0, 0.9, 12.0, 3.5, G, 6.51, "glazing")
    p.touch(F_, "canopy-shade", "house", "cool", [(2.53, 3.6, K), (12.47, 3.6, K), (12.47, 2.3, K), (9.0, 2.75), (5.0, 2.9), (2.53, 3.0, K)], 6.52)
    if at(2): p.touch(F_, "court-glint", "house", "glint", [(8.0, 0.94, K), (11.96, 0.94, K), (11.96, 2.2, K), (10.6, 1.5)], 6.515)
    p.rect(F_, "canopy", "house", "larch-d", 2.5, 3.62, 12.5, 3.92, (0.006, 0, 0.006, 0), 8.5, "texture")
    p.rect(F_, "deck", "site", "larch", 2.5, 0.0, 12.5, 0.87, ((0.008, -0.008), 0, 0, 0), 8.5)
    if at(2):
        for i, y in enumerate((0.29, 0.58)): p.line(F_, f"deck-step-{i + 1}", "site", [(4.6, y), (7.5, y + 0.006), (10.4, y)], 8.51)
    for i, (x, z, bx, bz) in enumerate(COLUMNS):
        if at(1) or i in (1, 2, 6, 9):
            p.pipe(f"column-{i + 1:02d}", "house", "pipe", [(x, 0.85, z, r), (x + 0.7 * bx, 1.55, z + 0.7 * bz, r), (x + bx, 2.25, z + bz, r * 1.05), (x + 0.7 * bx, 2.94, z + 0.7 * bz, r), (x, 3.64, z, r)], views=(F_, P_) if i in (1, 2, 6, 9) else (P_,))
    p.rect(F_, "west-arm", "house", "render", -3, 0.5, 2.5, 4.45, ((0.012, -0.01), 0, 0, (0.012, -0.01)), 15.5)
    p.rect(F_, "west-plinth", "house", "deep", -2.9, 0.0, 2.4, 0.52, (0, 0, 0, 0), 15.4, "texture")
    p.rect(F_, "bed-glass", "house", "glass", -1.8, 0.9, 1.4, 3.5, G, 15.51, "glazing")
    if at(1): p.touch(F_, "west-shade", "house", "shade", [(1.85, 0.55), (2.48, 0.55, K), (2.48, 4.4, K), (2.05, 4.3), (1.95, 2.4)], 15.52)
    if at(2):
        p.touch(F_, "bed-glint", "house", "glint", [(-0.2, 0.94, K), (1.36, 0.94, K), (1.36, 3.2, K), (0.9, 2.5), (0.3, 1.5)], 15.52)
        p.wash(F_, "bed-light", "house", "light", [(-1.6, 2.2), (-1.25, 3.3), (-1.0, 3.3), (-1.35, 2.1)], 15.53, role="detail")
    p.rect(F_, "stair", "house", "concrete", 18.0, 0.0, 19.0, 4.3, (0.006, 0.008, 0, 0), 11.4)
    p.rect(F_, "coping", "site", "stone", 5.7, 0.0, 17.5, 0.08 + 0.03 * k, (0.004, 0, 0, 0), 19.3)
    p.rect(F_, "bridge", "east-cantilever", "render", 12.5, 0.34, 18, 4.45, ((0.012, -0.01), (0.012, -0.01), (0.01, -0.01), (0.01, -0.012)), 19.5)
    p.rect(F_, "loggia-shade", "east-cantilever", "deep", 12.8, 0.9, 17.7, 3.7, (0.008, 0.008, 0.008, 0.008), 19.505, "texture")
    if at(1):
        p.rect(F_, "loggia-glass", "east-cantilever", "glass", 12.8, 0.9, 15.3, 3.65, G, 19.51, "glazing")
        p.rect(F_, "loggia-slider", bone("loggia-slider", "east-cantilever"), "glass", 15.2, 0.9, 17.7, 3.65, G, 19.52, "glazing")
    else: p.rect(F_, "loggia-glass", "east-cantilever", "glass", 12.8, 0.9, 17.7, 3.65, G, 19.51, "glazing")
    p.rect(F_, "loggia-railing", "east-cantilever", "plate", 12.8, 0.9, 17.7, 2.0, (0.01, 0, 0, 0), 19.53, "glazing")
    if at(1): p.rect(F_, "balcony-plate", "house", "plate", 12.65, 4.45, 17.85, 5.15, (0.01, 0.006, 0, 0.006), 19.3, "glazing")
    if at(2):
        p.touch(F_, "loggia-glint", "east-cantilever", "glint", [(16.4, 2.05, K), (17.66, 2.05, K), (17.66, 3.5, K), (17.2, 2.9)], 19.525)
        p.line(F_, "loggia-line", "east-cantilever", [(15.25, 2.02), (15.26, 2.8), (15.25, 3.65)], 19.54)
    p.cast(F_, "ground-dash", "site", [(12.3, 0.0), (15.0, 0.012 * k), (18.4, 0.0), (17.9, -0.045 * k), (12.9, -0.045 * k)])
    # ---- plan (x to the right: the court opens to the right; z up)
    p.rect(P_, "lawn", "site", "lawn", -7, -8, 25, 24, ((0.04, -0.04, 0.03, -0.03), (0.04, -0.04, 0.03), (0.04, -0.04, 0.04), (0.03, -0.04, 0.03)), -1)
    p.touch(P_, "lawn-drop", "site", "lawn-d", [(12, -7.95), (24.95, -7.95, K), (24.95, 6), (23.2, 0), (20, -4.5), (16, -7.0)], -0.99)
    if at(2): p.touch(P_, "lawn-far", "site", "lawn-d", [(-6.2, 14.0), (-3.0, 20.5), (-1.6, 15.0), (-3.6, 11.5)], -0.99)
    p.cast(P_, "ground-house", "site", [(0, -3, K), (1.5, -4.8), (17.0, -4.8), (17.4, -3.2), (17.4, 1.0), (15.5, 2.5, K), (15.5, -3, K)])
    p.cast(P_, "ground-bridge", "site", [(15.5, 12.5, K), (17.0, 10.8), (21.0, 10.8), (21.4, 12.0), (21.4, 16.4), (19.5, 18, K), (19.5, 12.5, K)])
    p.rect(P_, "steps", "site", "concrete", -2.7, -1, 0, 1, (0.006, 0, 0.006, 0.006), 0.9)
    if at(1):
        p.rect(P_, "path", "site", "paving", -7, -1, -2.7, 1, (0.008, 0, 0.008, 0), 0.0)
        p.rect(P_, "canopy-entrance", "house", "concrete", -1.5, -1, 0, 1, (0.006, 0, 0.006, 0.006), 3.4)
    p.wash(P_, "courtyard", "site", "gravel", [(8.5, 4.5, K), (15.5, 4.5, K), (15.5, 10.5, K), (8.5, 10.5, K)], 0.0, curve=False)
    p.wash(P_, "coping", "site", "stone", [(9.7, 5.7, K), (19.3, 5.7, K), (19.3, 17.5, K), (16.0, 17.5, K), (16.0, 9.3, K), (9.7, 9.3, K)], 0.08, curve=False)
    p.wash(P_, "water", "pool-water", "water", [(10, 6, K), (14.5, 5.99), (19, 6, K), (19.01, 11.5), (19, 17.2, K), (16.3, 17.2, K), (16.3, 9, K), (10, 9, K)], 0.09, role="glazing")
    p.touch(P_, "water-deep", "pool-water", "wave", [(13.5, 6.05), (18.95, 6.05, K), (18.95, 11.8), (18.2, 8.6), (16.4, 7.0)], 0.1)
    if at(2):
        p.touch(P_, "wave-a", "pool-water", "wave", [(10.8, 8.2), (11.8, 8.45), (12.8, 8.2), (11.8, 8.3)], 0.1)
        p.wash(P_, "water-light", "pool-water", "light", [(10.6, 6.6), (11.8, 7.4), (13.0, 7.3), (11.8, 6.5)], 0.11, role="detail")
        p.rect(P_, "heat-pump", "site", "unit", -0.8, -2.5, -0.25, -1.3, (0.006, 0.006, 0.006, 0.006), 1.0, "texture")
    U = [(0, -3, K), (15.5, -3, K), (15.5, 2.5, K), (6.5, 2.5, K), (6.5, 12.5, K), (15.5, 12.5, K), (15.5, 18, K), (0, 18, K)]
    p.wash(P_, "canopy", "house", "larch", [(6.5, 2.5, K), (15.5, 2.5, K), (15.5, 4.5, K), (8.5, 4.5, K), (8.5, 10.5, K), (15.5, 10.5, K), (15.5, 12.5, K), (6.5, 12.5, K)], 3.92, curve=False)
    p.wash(P_, "roof", "house", "render", U, 4.45, curve=False)
    p.rect(P_, "bridge", "east-cantilever", "render", 15.5, 12.5, 19.5, 18, ((0.01, -0.01), (0.012, -0.01), (0.01, -0.01), 0), 4.45)
    p.touch(P_, "roof-field", "house", "roof", [(0.4, -2.6, K), (15.1, -2.6, K), (15.1, 2.1, K), (6.1, 2.1, K), (6.1, 12.9, K), (11.3, 12.9, K), (11.3, 17.6, K), (0.4, 17.6, K)], 4.46, hatch=grain)
    p.touch(P_, "roof-shade", "house", "shade", [(9.0, -2.55), (15.05, -2.55, K), (15.05, 1.2), (13.2, -0.8), (11.0, -2.0)], 4.47)
    p.touch(P_, "balcony", "house", "concrete", [(11.9, 12.9, K), (19.1, 12.9, K), (19.1, 17.6, K), (11.9, 17.6, K)], 4.46)
    if at(1):
        p.rect(P_, "stair", "house", "concrete", 4.82, 18, 12.6, 19, (0.006, 0.006, 0.006, 0.006), 4.3)
        p.touch(P_, "balcony-shade", "house", "cool", [(16.5, 12.95), (19.05, 12.95, K), (19.05, 16.0), (18.2, 14.2)], 4.47)
    if at(2):
        for i, x in enumerate((6.0, 7.3, 8.6, 9.9) if at(3) else (6.6, 9.0)): p.line(P_, f"stair-tread-{i + 1}", "house", [(x, 18.05), (x + 0.006, 18.5), (x, 18.95)], 4.31)
    if at(3):
        p.wash(P_, "roof-light", "house", "light", [(1.0, 8.2), (1.7, 11.0), (3.2, 11.2), (2.5, 8.4)], 4.48, role="detail")
        p.line(P_, "parapet-line", "house", [(0.4, 17.6), (0.41, 7.0), (0.4, -2.6, K), (8.0, -2.61), (15.1, -2.6)], 4.48)
        for i, x in enumerate((9.5, 10.5, 11.5, 12.5, 13.5, 14.5)): p.line(P_, f"canopy-board-{i + 1}", "house", [(x, 2.6), (x + 0.006, 3.5), (x, 4.4)], 3.93)
    w = max(r * 0.8, 0.045)
    p.pipe("rail", "house", "pipe", [(x, 5.26, z, w) for x, z in (RAIL if at(1) else RAIL[::2] + RAIL[-1:])], views=(P_,))
    for view, a0, a1, depth in ((E_, 11.65, 19.35, -12.61), (F_, 12.65, 17.85, 19.31)):
        if at(1): p.rect(view, "rail", "house", "pipe", a0, 5.26 - w, a1, 5.26 + w, (0.006, 0, -0.006, 0), depth)
        else: p.wash(view, "rail", "house", "pipe", [(a0 - w, 4.43, K), (a0 - w, 5.26 + w, K), (a1 + w, 5.26 + w, K), (a1 + w, 4.43, K), (a1 - w, 4.43, K), (a1 - w, 5.26 - w, K), (a0 + w, 5.26 - w, K), (a0 + w, 4.43, K)], depth, curve=False)
    if at(1):
        for i, (x, z, bx, bz) in enumerate(POSTS if at(2) else POSTS[::2]):
            p.pipe(f"rail-post-{i + 1:02d}", "house", "pipe", [(x, 4.43, z, w), (x + 0.1 * bx, 4.84, z + 0.1 * bz, w), (x, 5.26, z, w)], views=(E_,) if bz == -1 else (F_,) if bx == 1 else ())
    else:
        for i, (x, z) in enumerate(((11.65, 17.85), (19.35, 17.85), (19.35, 12.65), (11.65, 12.65))): p.pipe(f"rail-post-{i + 1:02d}", "house", "pipe", [(x, 4.43, z, w), (x, 4.84, z, w), (x, 5.26, z, w)], views=())
    # ---- the model
    e = (0.12, 0.08, 0.05, 0.05)[p.level]
    p.lump("soil", "site", "soil", (-7, 25), (-3.5, -0.15), (-8, 24), role="ground", ease=e)
    p.lump("lawn", "site", "lawn", (-7, 25), (-0.15, 0), (-8, 24), role="ground", ease=0.03)
    p.lid("courtyard", "site", "gravel", (8.5, 15.5), (4.5, 10.5), 0.0, proud=0.02, thick=0.06, solid="ground")
    p.lid("coping-court", "site", "stone", (9.7, 19.3), (5.7, 9.3), 0.08, proud=0.0, thick=0.1, solid="ground")
    p.lid("coping-end", "site", "stone", (16.0, 19.3), (9.25, 17.5), 0.08, proud=0.0, thick=0.1, solid="ground")
    p.lid("water-court", "pool-water", "water", (10, 19), (6, 9), 0.08, proud=0.03, thick=0.08, solid="ground")
    p.lid("water-end", "pool-water", "water", (16.3, 19), (8.95, 17.2), 0.08, proud=0.03, thick=0.08, solid="ground")
    if at(1):
        p.lid("water-deep", "pool-water", "wave", (14.0, 18.9), (6.1, 8.0), 0.11, proud=0.015, thick=0.04, solid="ground")
        p.lid("path", "site", "paving", (-7, -2.7), (-1, 1), 0.0, proud=0.02, thick=0.06, solid="ground")
    p.lump("cellar", "house", "deep", (0, 15.5), (-2.4, 0.5), (-3, 2.5), role="body", ease=e)
    p.lump("plinth-bar", "house", "deep", (0.1, 6.4), (-0.8, 0.5), (2.45, 17.9), role="body", ease=0.04)
    p.lump("plinth-east", "house", "deep", (6.35, 15.4), (-0.8, 0.5), (12.6, 17.9), role="body", ease=0.04)
    p.lump("west-arm", "house", "render", (0, 15.5), (0.5, 4.45), (-3, 2.5), role="body", ease=e)
    p.lump("bar", "house", "render", (0, 6.5), (0.5, 4.45), (2.45, 18), role="body", ease=e)
    p.lump("east-arm", "house", "render", (6.45, 15.55 if at(1) else 19.5), (0.5 if at(1) else 0.34, 4.45), (12.5, 18), role="body", ease=e)
    thick, proud = (0.2, 0.12, 0.08, 0.08)[p.level], (0.1, 0.05, 0.03, 0.03)[p.level]
    p.lump("steps", "site", "concrete", (-2.7, 0), (0, 0.9 if not at(2) else 0.3), (-1, 1), role="body", ease=0.03)
    if at(1):
        p.lump("bridge-floor", "east-cantilever", "render", (15.5, 19.5), (0.34, 0.9), (12.5, 18), role="body", ease=0.04)
        p.lump("bridge-roof", "east-cantilever", "render", (15.5, 19.5), (3.7, 4.45), (12.5, 18), role="body", ease=0.04)
        p.lump("bridge-court", "east-cantilever", "render", (15.5, 19.5), (0.85, 3.75), (12.5, 12.8), role="body", ease=0.03)
        p.lump("bridge-east", "east-cantilever", "render", (15.5, 19.5), (0.85, 3.75), (17.7, 18), role="body", ease=0.03)
        p.pane("loggia-glass", "east-cantilever", "glass", "e", 12.8, 15.3, 0.9, 3.7, 17.8, proud=0.03, thick=0.08)
        p.pane("loggia-slider", bone("loggia-slider", "east-cantilever"), "glass", "e", 15.2, 17.7, 0.9, 3.7, 17.87, proud=0.03, thick=0.06)
        p.pane("loggia-railing", "east-cantilever", "plate", "e", 12.8, 17.7, 0.9, 2.0, 19.4, proud=0.0, thick=0.05)
        p.lump("bridge-soffit", "east-cantilever", "deep", (15.56, 19.44), (0.29, 0.35), (12.56, 17.94), ease=0.02)
        p.lump("stair", "house", "concrete", (4.82, 12.6), (0, 4.3), (18.0, 19.0), role="body", ease=0.04)
        p.lump("canopy-entrance", "house", "concrete", (-1.5, 0.05), (3.25, 3.4 + 0.02 * k), (-1, 1), role="body", ease=0.02)
        p.pane("balcony-plate-east", "house", "plate", "n", 11.65, 19.35, 4.45, 5.15, 17.85, proud=0.0, thick=0.04)
        p.pane("balcony-plate-court", "house", "plate", "s", 11.65, 19.35, 4.45, 5.15, 12.65, proud=0.0, thick=0.04)
        p.pane("balcony-plate-tip", "house", "plate", "e", 12.65, 17.85, 4.45, 5.15, 19.35, proud=0.0, thick=0.04)
        p.pane("west-shade", "house", "shade", "s", 14.8, 15.47, 0.55, 4.4, -3.0, proud=0.02, thick=0.06, solid="texture")
    else: p.pane("loggia-glass", "east-cantilever", "glass", "e", 12.8, 17.7, 0.9, 3.7, 19.5, proud=proud, thick=thick)
    if at(2):
        p.lump("steps-2", "site", "concrete", (-1.8, 0), (0.25, 0.6), (-1, 1), role="body", ease=0.03)
        p.lump("steps-3", "site", "concrete", (-0.9, 0), (0.55, 0.9), (-1, 1), role="body", ease=0.03)
        p.lump("heat-pump", "site", "unit", (-0.8, -0.25), (0, 1.0), (-2.5, -1.3), role="body", ease=0.04)
    p.lump("canopy-bar", "house", "larch", (6.45, 8.5), (3.62, 3.92), (2.5, 12.5), role="body", ease=0.03)
    p.lump("canopy-west", "house", "larch", (8.45, 15.5), (3.62, 3.92), (2.45, 4.5), role="body", ease=0.03)
    p.lump("canopy-east", "house", "larch", (8.45, 15.5), (3.62, 3.92), (10.5, 12.55), role="body", ease=0.03)
    p.lump("deck-bar", "site", "larch", (6.45, 8.5), (0, 0.87), (2.5, 12.5), role="body", ease=0.03)
    p.lump("deck-west", "site", "larch", (8.45, 15.5), (0, 0.87), (2.45, 4.5), role="body", ease=0.03)
    p.lump("deck-east", "site", "larch", (8.45, 15.5), (0, 0.87), (10.5, 12.55), role="body", ease=0.03)
    p.lid("roof-west", "house", "roof", (0.4, 15.1), (-2.6, 2.1), 4.45, proud=0.02, thick=0.08)
    p.lid("roof-bar", "house", "roof", (0.4, 6.1), (2.0, 17.6), 4.45, proud=0.02, thick=0.08)
    p.lid("roof-east", "house", "roof", (6.0, 11.3), (12.9, 17.6), 4.45, proud=0.02, thick=0.08)
    p.lid("balcony", "house", "concrete", (11.9, 19.1), (12.9, 17.6), 4.45, proud=0.03, thick=0.08)
    p.pane("west-glass", "house", "glass", "s", 2.4, 4.8, 2.4, 3.2, -3.0, proud=proud, thick=thick)
    p.pane("bath-glass", "house", "glass", "s", 13.0, 14.6, 1.5, 3.2, -3.0, proud=proud, thick=thick)
    p.pane("bed-glass", "house", "glass", "e", -1.8, 1.4, 0.9, 3.5, 15.5, proud=proud, thick=thick)
    p.pane("court-glass", "house", "glass", "e", 3.0, 12.0, 0.9, 3.5, 6.5, proud=proud, thick=thick)
    p.pane("east-glass", "house", "glass", "n", 1.2, 3.8, 1.8, 3.2, 18.0, proud=proud, thick=thick)
    p.pane("hall-glass", "house", "glass", "w", 3.5, 7.5, 1.95, 3.2, 0.0, proud=proud, thick=thick)
    p.pane("kitchen-glass", "house", "glass", "w", 9.0, 15.0, 1.8, 3.2, 0.0, proud=proud, thick=thick)
    p.pane("door", "house", "door", "w", -0.5, 0.5, 0.9, 3.1, 0.0, proud=proud, thick=thick, solid="body")
    p.pane("bed-court-glass", "house", "glass", "n", 6.7, 8.25, 0.9, 3.5, 2.5, proud=proud, thick=thick)
    p.pane("bed-slider", "bed-slider", "glass", "n", 8.15, 9.7, 0.9, 3.5, 2.5, proud=proud + 0.04, thick=thick)
    p.pane("study-court-glass", "house", "glass", "s", 7.0, 8.55, 0.9, 3.5, 12.5, proud=proud, thick=thick)
    p.pane("study-slider", "study-slider", "glass", "s", 8.45, 10.0, 0.9, 3.5, 12.5, proud=proud + 0.04, thick=thick)
    if at(1):
        p.pane("west-court-glass-2", "house", "glass", "n", 10.5, 11.7, 1.8, 3.2, 2.5, proud=proud, thick=thick)
        p.pane("west-court-glass-3", "house", "glass", "n", 12.7, 14.7, 0.9, 3.5, 2.5, proud=proud, thick=thick)
        p.pane("east-court-glass-2", "house", "glass", "s", 11.0, 12.2, 1.8, 3.2, 12.5, proud=proud, thick=thick)
        p.pane("wc-glass", "house", "glass", "w", 1.3, 1.9, 2.4, 3.0, 0.0, proud=proud, thick=thick)
    for name, xs, face, z, part in (("west-eye", WEST_EYES, "s", -3.0, "house"), ("east-eye", EAST_EYES, "n", 18.0, "house"), ("tip-eye", TIP_EYES, "s", 12.5, "east-cantilever"), ("tip-east-eye", TIP_EYES, "n", 18.0, "east-cantilever")):
        for i, x in enumerate(xs if at(1) else xs[::2]): p.pane(f"{name}-{i + 1}", part, "glint", face, x - eye, x + eye, 2.6 - eye, 2.6 + eye, z, proud=proud, thick=thick)
    rich = at(2)
    p.leave(LEFT_OUT.get(scale, {}))
    p.finish(
        {"essence": ("A low white U of bare paper inside a light pencil line around a pale gravel court; the pool is an L of ultramarine in a stone ring that runs out of the court and under the east arm, which hovers 4 m over the water with a dark touch below, a row of tiny blue windows on its side and an ultramarine pane in a shaded loggia at its tip. Under the ochre canopy the veranda is an ochre band, and the ten bowed pipes are alizarin brush lines; the same alizarin rings the roof balcony as one thin rail. The plot is a sienna block with a green lawn edge.", "Ein niedriges weisses U aus blankem Papier in leichter Bleistiftlinie um einen hellen Kieshof; der Pool ist ein L in Ultramarin in einem Steinring, das aus dem Hof hinaus und unter den Ostarm läuft, der 4 m über dem Wasser schwebt, mit dunklem Tupfer darunter, einer Reihe winziger blauer Fenster an der Seite und einer Ultramarinscheibe in einer verschatteten Loggia an der Spitze. Unter dem ockerfarbenen Vordach ist die Veranda ein Ockerband, und die zehn gebogenen Rohre sind Alizarin-Pinselstriche; dasselbe Alizarin umringt den Dachbalkon als dünner Handlauf. Das Grundstück ist ein Siena-Block mit grünem Rasenrand."),
         "proportions": (f"Plot 32 x 32 m; U 15.5 x 21 m, 4.45 m high on a 0.5 m plinth; east arm 4 m over the pool; court 9 x 10 m; pool legs 3.6 and 3.3 m wide; pipes painted {round(2 * r, 2)} m thick; tiny windows painted " + ("0.4 m." if at(1) else "0.64 m, every second one."), f"Grundstück 32 x 32 m; U 15,5 x 21 m, 4,45 m hoch auf 0,5 m Sockel; Ostarm 4 m über dem Pool; Hof 9 x 10 m; Poolschenkel 3,6 und 3,3 m breit; Rohre {str(round(2 * r, 2)).replace('.', ',')} m dick gemalt; winzige Fenster " + ("0,4 m gemalt." if at(1) else "0,64 m gemalt, jedes zweite.")),
         "simplified": ("Wall build-ups are one wash; frames are single pencil strokes; the canopy is one ochre field, the veranda one band with two step lines; the rail is one stroke with bowed posts; the roofs are granulated fields." if rich else "Each mass is one wash; glass is one pad per opening; canopy and veranda are one field each; the rail is one stroke.", "Wandaufbauten sind eine Lavierung; Rahmen sind einzelne Bleistiftstriche; das Vordach ist ein Ockerfeld, die Veranda ein Band mit zwei Stufenlinien; der Handlauf ist ein Strich mit gebogenen Pfosten; die Dächer sind granulierte Felder." if rich else "Jede Masse ist eine Lavierung; Glas ist ein Feld je Öffnung; Vordach und Veranda sind je ein Feld; der Handlauf ist ein Strich."),
         "omitted": ("Glazing frames, the court-side windows of the arms (seen in none of the three views), cellar, pool steps, interior." if rich else "Frames, the court-side windows of the arms, cellar, heat pump" + ("." if at(1) else ", rail posts, six of the ten pipes, entrance steps, the stair treads."), "Verglasungsrahmen, die hofseitigen Fenster der Arme (in keiner der drei Ansichten sichtbar), Keller, Pooltreppe, Innenräume." if rich else "Rahmen, die hofseitigen Fenster der Arme, Keller, Wärmepumpe" + ("." if at(1) else ", Geländerpfosten, sechs der zehn Rohre, Eingangsstufen, die Treppenstufen."))},
        {"essence": ("Three soft white blocks form the U on a recessed dark plinth, the cellar a dark body under the west arm; the east arm " + ("ends in an open frame over the pool with fixed pane, sliding pane on its bone and railing plate" if at(1) else "runs out over the pool in one piece with one pane at the tip") + "; the canopy and the veranda are ochre slabs along the three court faces, between them the bowed alizarin pipes; panes stand proud on all faces; the pool is two blue lids in stone rings, the balcony a pale lid inside the alizarin rail.", "Drei weiche weisse Blöcke bilden das U auf einem zurückgesetzten dunklen Sockel, der Keller ein dunkler Körper unter dem Westarm; der Ostarm " + ("endet in einem offenen Rahmen über dem Pool mit fester Scheibe, Schiebescheibe an ihrem Knochen und Brüstungsplatte" if at(1) else "läuft in einem Stück über den Pool hinaus mit einer Scheibe an der Spitze") + "; Vordach und Veranda sind Ockerplatten entlang der drei Hofseiten, dazwischen die gebogenen Alizarinrohre; Scheiben stehen an allen Seiten vor; der Pool besteht aus zwei blauen Deckeln in Steinringen, der Balkon ist ein heller Deckel im Alizarin-Handlauf."),
         "proportions": (f"As the drawing of this scale; panes {thick} m thick and {proud} m proud; pipes {round(2 * r, 2)} m thick.", f"Wie die Zeichnung dieses Massstabs; Scheiben {thick} m dick und {proud} m vorstehend; Rohre {round(2 * r, 2)} m dick.".replace("0.", "0,")),
         "simplified": ("The pool is lids, not a basin; the veranda is three slabs without steps; roofs are lids.", "Der Pool besteht aus Deckeln, nicht aus einem Becken; die Veranda besteht aus drei Platten ohne Stufen; Dächer sind Deckel."),
         "omitted": ("Graphite strokes as bodies, frames, pool basin, interior.", "Graphitstriche als Körper, Rahmen, Poolbecken, Innenräume.")},
        NOTES)


if __name__ == "__main__":
    for scale in sys.argv[1:] or ["50", "100", "200", "500"]: paint(int(scale))
