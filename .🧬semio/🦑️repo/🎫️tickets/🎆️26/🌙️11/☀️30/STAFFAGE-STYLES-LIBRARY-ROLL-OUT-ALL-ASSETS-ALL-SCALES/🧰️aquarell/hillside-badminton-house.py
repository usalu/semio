"""🎨 Hillside badminton house in aquarell: four white boxes step into a 40 % slope, each reaching further over the valley with glazed loggias and rows of tiny windows; on the roof a badminton court under seven lopsided emerald arches with a net."""
import sys
from h_kit import *

PALETTE = {
    "render": ("concrete", "paper", 0.95), "shade": ("concrete", "neutral-tint-pale", 0.75), "cool": ("concrete", "shadow-blue", 0.7), "deep": ("concrete", "neutral-tint", 0.45), "wall": ("concrete", "neutral-tint-pale", 0.85),
    "roof": ("concrete", "neutral-tint-pale", 0.8), "court": ("sports-floor", "yellow-ochre-pale", 0.8), "court-d": ("sports-floor", "yellow-ochre", 0.6), "glass": ("glass", "ultramarine-pale", 0.75), "glint": ("glass", "ultramarine", 0.5), "plate": ("glass", "ultramarine-pale", 0.9), "light": ("concrete", "paper", 0.97),
    "door": ("frame", "neutral-tint-pale", 0.7), "larch": ("larch", "yellow-ochre-pale", 0.8), "steel": ("steel", "neutral-tint", 0.45), "pipe": ("emerald-steel", "sap-green", 0.45), "net": ("net", "shadow-blue", 0.9),
    "lawn": ("soil", "sap-green-pale", 0.8), "lawn-d": ("soil", "sap-green", 0.55), "soil": ("soil", "burnt-sienna-pale", 0.7), "soil-d": ("soil", "sepia", 0.3), "soil-m": ("soil", "burnt-sienna", 0.5),
    "paving": ("paving", "paper", 0.92), "asphalt": ("asphalt", "neutral-tint", 0.4),
}
NOTES = ("Painted by hand for the aquarell style on the rig of the hillside badminton house; the realistic model was only read for the slope, the forecourt cut and its retaining walls, the levels and lengths of the four boxes, the openings, the roof court, its stair and veranda and the course of the seven green arches. The fixed cantilever bones are turned towards the valley, so their parts are bound to the house bone they are rigid with; the sliding panes are on their own bones.",
         "Von Hand für den Aquarell-Stil auf dem Rig des Hanghauses mit Badmintonfeld gemalt; das realistische Modell wurde nur für den Hang, den Vorplatzeinschnitt und seine Stützmauern, die Höhen und Längen der vier Kästen, die Öffnungen, das Dachspielfeld, seine Treppe und Veranda und den Verlauf der sieben grünen Bögen gelesen. Die festen Auskragungsknochen sind zum Tal gedreht, ihre Teile sind daher an den Hausknochen gebunden, mit dem sie starr verbunden sind; die Schiebescheiben sitzen an ihren eigenen Knochen.")
ARCH = ((4.35, 12.45), (4.24, 14.0), (3.9, 15.45), (3.37, 16.69), (2.67, 17.65), (1.87, 18.25), (1.0, 18.45), (-0.38, 18.25), (-1.67, 17.65), (-2.78, 16.69), (-3.63, 15.45), (-4.17, 14.0), (-4.35, 12.45))
ARCHES = (-11.0, -8.1, -5.2, -2.3, 0.6, 3.5, 6.4)
BOXES = (("ground", 2.7, 5.7, -2.5, -0.4, -2.4, 9.0), ("upper", 5.7, 8.7, -5.5, -3.4, -5.4, 12.0), ("top", 8.7, 11.7, -11.5, -9.4, -11.4, 12.0))
PANES = ((-4.1, -2.14), (-2.11, -0.12), (0.06, 2.05), (2.11, 4.07))
EAST = {"ground": ((1.25,), (1.25,), (1.25,), ()), "upper": ((-1.75, -0.25, 1.25, 2.75, 7.25, 8.75), (-1.75, 1.25, 8.0), (-1.0, 8.0), (-1.0, 8.0)), "top": (tuple(-7.75 + 1.5 * i for i in range(13)), tuple(-7.75 + 3.0 * i for i in range(7)), tuple(-7.75 + 4.5 * i for i in range(5)), (-7.0, -1.25, 4.5, 10.25))}
WEST = {"ground": ((1.05,), (1.05,), (1.05,), ()), "upper": ((-1.95, -0.45, 1.05, 2.55, 4.05, 7.05, 8.55), (-1.95, 2.55, 7.8), (-0.45, 7.8), (-0.45, 7.8)), "top": ((-7.95, -6.45, -4.95, -3.45, -1.95, -0.45, 2.55, 4.05, 5.55, 8.55, 10.05), (-7.95, -3.45, 4.05, 9.3), (-7.95, -2.7, 4.05, 9.3), (-7.95, -2.7, 4.05, 9.3))}
SILL = {"ground": 4.85, "upper": 7.85, "top": 10.85}
HILL = [(-18.5, -2), (18.5, -2), (18.5, 10.8), (-8.5, 0), (-14.5, 0), (-14.5, -0.2), (-18.5, -0.2)]
G = (0.01, 0.008, -0.008, 0.008)
# ✂️ The generalisation named by hand (ceiling of the houses: 75 % of the 1:50 sheet at 1:100, 60 % at 1:200, 40 % at 1:500, per view and for the solids): what each coarser scale leaves out on top of the cuts written into `paint`.
LEFT_OUT = {
    100: {E_: "garage-line-? ground-glint upper-glint top-glint ground-light upper-light top-light slope-contour-?", F_: "soil-deep top-shade", P_: "heat-pump", "model": "heat-pump court-shade parapet-*"},
    200: {F_: "soil-drop top-shade", "model": "parapet-* forecourt-paving garden-path garden-glass stair ground-railing upper-railing top-railing"},
    500: {E_: "cast-garage ground-railing upper-railing top-railing", P_: "slope-shade", "model": "parapet forecourt-paving"},
}


def paint(scale):
    p = House("hillside-badminton-house", scale, PALETTE)
    p.brush, at, grain = True, p.at, "granulation" if scale <= 100 else None
    p.terrain += ("forecourt", "garden", "hill")
    k, r = 4 - p.level, (0.2, 0.12, 0.09, 0.08)[p.level]
    arches = ARCHES if at(1) else ARCHES[::2]
    eye, rank = (0.25, 0.3, 0.3, 0.4)[k - 1], k - 1
    # ---- elevation, from the valley: the stacked loggia fronts
    p.rect(E_, "slope-far", "site", "lawn", -11, 0, 11, 10.8, ((0.03, -0.03, 0.02), (0.03, -0.03), 0, (0.03, -0.03)), -18.5)
    p.touch(E_, "slope-west", "site", "lawn-d", [(-11, 0.0, K), (-6.5, 0.0, K), (-6.5, 3.4), (-8.0, 4.4), (-11, 5.0, K)], -18.4)
    p.touch(E_, "slope-east", "site", "lawn-d", [(6.5, 0.0, K), (11, 0.0, K), (11, 5.0, K), (9.0, 4.4), (6.5, 3.4)], -18.4)
    if at(1): p.touch(E_, "garden-path", "site", "paving", [(7.0, 0.05, K), (8.2, 0.05, K), (8.2, 9.0, K), (7.0, 9.0, K)], -8.4)
    if at(2):
        for i, y in enumerate((6.4, 8.6) if not at(3) else (5.6, 7.2, 8.8, 10.2)): p.line(E_, f"slope-contour-{i + 1}", "site", [(-10.8, y), (-8.5, y + 0.06), (-6.0, y - 0.03), (-4.7, y)], -18.3)
    p.rect(E_, "soil", "site", "soil", -11, -2, 11, -0.2, (0, (0.03, -0.03), (0.04, -0.04, 0.03), (0.03, -0.03)), 18.5, hatch=grain)
    p.touch(E_, "street", "site", "asphalt", [(-11, -0.2, K), (0, -0.19), (11, -0.2, K), (11, -0.35 - 0.03 * k, K), (0, -0.36 - 0.03 * k), (-11, -0.35 - 0.03 * k, K)], 18.6)
    p.rect(E_, "forecourt", "site", "paving", -6.1, -0.2, 6.1, 0.0, (0.004, 0, 0, 0), 14.5)
    if at(1): p.touch(E_, "soil-drop", "site", "soil-d", [(6, -1.97), (11, -1.97, K), (11, -1.1), (9.6, -1.45), (7.8, -1.8)], 18.7)
    for name, x0, x1 in (("wall-retaining-west", -6.5, -4.5), ("wall-retaining-east", 4.5, 6.5)): p.rect(E_, name, "house", "wall", x0, 0.0, x1, 3.8, (0.008, 0.008, 0, 0.008), -0.3)
    p.rect(E_, "cellar", "house", "render", -4.5, 0, 4.5, 2.75, (0, 0, 0, 0), -0.5)
    p.rect(E_, "garage-door", "house", "door", -4.1, 0.1, 4.1, 2.7, (0.008, 0.008, 0, 0.008), -0.49, "texture")
    p.touch(E_, "cast-garage", "house", "cool", [(-4.47, 2.72, K), (4.47, 2.72, K), (4.47, 1.0 if at(1) else 1.6, K), (1.5, 1.5 if at(1) else 1.9), (-2.0, 1.75 if at(1) else 2.1), (-4.47, 1.9 if at(1) else 2.2, K)], -0.47)
    if at(2):
        for i, y in enumerate((0.75, 1.4, 2.05)): p.line(E_, f"garage-line-{i + 1}", "house", [(-4.0, y), (0.0, y + 0.008), (4.0, y)], -0.48)
        p.rect(E_, "heat-pump", "house", "steel", 4.8, 0.0, 5.9, 0.9, (0.008, 0.008, 0, 0.008), 0.5, "texture")
    for name, y0, y1, zf, zg, zr, zb in BOXES:
        top = y1 + (0.75 if name == "top" else 0.0)
        p.rect(E_, name, "house", "render", -4.5, y0, 4.5, top, ((0.012, -0.01), (0.01, -0.01), (0.01, -0.01), (0.01, -0.01)), -zf)
        p.rect(E_, name + "-loggia", "house", "deep", -4.1, y0 + 0.4, 4.1, y1, (0.006, 0.006, 0.006, 0.006), -zf + 0.005, "texture")
        for i, (x0, x1) in enumerate(PANES if at(2) else ((-4.1, 4.07),)):
            sliding = name == "top" and i == 1 and at(2)
            p.rect(E_, f"{name}-glass-{i + 1}", "slide-top" if sliding else "house", "glass", x0 + 0.02, y0 + 0.4, x1 - 0.02, y1 - 0.05, G, -zf + 0.01 + (0.005 if sliding else 0), "glazing")
        p.rect(E_, name + "-railing", "house", "plate", -4.1, y0 + 0.4, 4.1, y0 + 1.5, (0.01, 0, 0, 0), -zf + 0.03, "glazing")
        if at(2):
            p.touch(E_, name + "-glint", "house", "glint", [(2.6, y0 + 1.55, K), (4.03, y0 + 1.55, K), (4.03, y1 - 0.2, K), (3.5, y0 + 2.3)], -zf + 0.02)
            p.wash(E_, name + "-light", "house", "light", [(-3.8, y0 + 1.9), (-3.45, y1 - 0.15), (-3.2, y1 - 0.15), (-3.55, y0 + 1.8)], -zf + 0.04, role="detail")
        if at(1): p.touch(E_, name + "-shade", "house", "shade", [(4.14, y0 + 0.05), (4.48, y0 + 0.05, K), (4.48, top - 0.05, K), (4.2, top - 0.1), (4.16, y0 + 1.5)], -zf + 0.02)
    if at(3): p.line(E_, "roof-line", "house", [(-4.4, 12.16), (0.0, 12.17), (4.4, 12.16)], 11.6)
    p.wash(E_, "net", "house", "net", [(x, y, K) if y == 12.45 else (x, y) for x, y in ARCH], 10.9, role="glazing")
    for i, z in enumerate(arches): p.pipe(f"arch-{i + 1}", "house", "pipe", [(x * 1.005, y, z, r) for x, y in (ARCH if at(2) else ARCH[::2])], views=(E_,) if i == 0 else ())
    p.cast(E_, "ground-dash", "site", [(-4.8, 0.0), (0.0, 0.012 * k), (5.2, 0.0), (4.7, -0.045 * k), (-4.2, -0.045 * k)])
    # ---- front, from the east: the long section of the hill with the boxes stepping out
    for name, y0, y1, zf, zg, zr, zb in BOXES:
        ye = SILL[name]
        top = y1 + (0.75 if name == "top" else 0.0)
        zi, zt = y0 / 0.4 - 8.5, min(zb, top / 0.4 - 8.5)
        if zi >= zb: p.rect(F_, name, "house", "render", zf, y0, zb, top, ((0.012, -0.01, 0.012), 0, (0.012, -0.01), (0.012, -0.01)), 4.5)
        else: p.wash(F_, name, "house", "render", [(zf, y0, K), (zi, y0 - 0.05, K)] + ([(zb, 0.4 * (zb + 8.5) - 0.05, K), (zb, top, K)] if zt == zb else [(zt, top, K)]) + [((zf + zt) / 2, top + 0.012), (zf, top, K)], 4.5)
        for i, z in enumerate(EAST[name][rank]):
            if ye - eye < 0.4 * (z + eye + 8.5) + 0.15: continue
            p.rect(F_, f"{name}-eye-{i + 1:02d}", "house", "glint", z - eye, ye - eye + 0.01 * (i % 3), z + eye, ye + eye + 0.01 * (i % 3), (0.008, 0.006, 0.008, 0.006), 4.51, "glazing")
        if at(1): p.touch(F_, name + "-soffit", "house", "deep", [(zf + 0.03, y0 + 0.01, K), ((-2.5 if name == "top" else zf + 3), y0 + 0.01, K), ((-2.5 if name == "top" else zf + 3), y0 + 0.17, K), (zf + 1.5, y0 + 0.2), (zf + 0.08, y0 + 0.16)], 4.52)
        if at(2): p.rect(F_, name + "-railing", "house", "glint", zr - 0.04, y0 + 0.4, zr + 0.04, y0 + 1.5, (0, 0, 0, 0), 4.4, "glazing")
    if at(1):
        p.rect(F_, "stair", "house", "steel", 12.0, 9.0, 13.0, 12.15, (0.006, 0.006, 0, 0), 1.66, "texture")
        p.touch(F_, "top-shade", "house", "shade", [(11.3, 8.75), (11.98, 8.75, K), (11.98, 12.4, K), (11.5, 12.3), (11.4, 10.5)], 4.52)
    if at(3):
        p.line(F_, "roof-line", "house", [(-11.4, 12.16), (0.0, 12.17), (11.9, 12.16)], 4.53)
        p.wash(F_, "top-light", "house", "light", [(-11.0, 11.3), (-10.5, 12.2), (-10.1, 12.2), (-10.6, 11.2)], 4.53, role="detail")
    p.wash(F_, "net", "house", "net", [(-11.0, 12.45, K), (-11.02, 17.0), (-10.8, 18.1), (-10.0, 18.45), (-2.3, 18.47), (5.4, 18.45), (6.2, 18.1), (6.42, 17.0), (6.4, 12.45, K)], 4.3, role="glazing")
    for i, z in enumerate(arches): p.rect(F_, f"arch-{i + 1}", "house", "pipe", z - r, 12.45, z + r, 18.5, (0, 0.006, 0, -0.006), 4.35 + 0.001 * i)
    p.wash(F_, "soil", "site", "soil", [(-18.5, -2, K), (0, -2.02), (18.5, -2, K), (18.5, 10.8, K), (5.0, 5.42), (-8.5, 0, K), (-14.5, 0, K), (-14.5, -0.2, K), (-18.5, -0.2, K)], 11, hatch=grain)
    d = 0.12 + 0.06 * k
    p.touch(F_, "lawn", "site", "lawn-d", [(-8.5, 0, K), (5.0, 5.42), (18.5, 10.8, K), (18.5, 10.8 - d, K), (5.0, 5.42 - d), (-8.5, -d, K)], 11.1)
    p.touch(F_, "street", "site", "asphalt", [(-18.5, -0.2, K), (-14.5, -0.2, K), (-14.5, -0.35 - 0.03 * k, K), (-18.5, -0.35 - 0.03 * k, K)], 11.1)
    if at(1): p.touch(F_, "soil-drop", "site", "soil-d", [(11, -1.97), (18.5, -1.97, K), (18.5, -0.6), (16.5, -1.2), (14.0, -1.7)], 11.2)
    if at(2): p.touch(F_, "soil-deep", "site", "soil-m", [(-18.5, -1.98, K), (-18.5, -1.45), (-8, -1.3), (2, -0.9), (10, -0.2), (18.5, 0.6), (18.5, -1.98, K)], 11.05)
    if at(3):
        p.line(F_, "lawn-blade-a", "site", [(0.0, 3.42), (0.05, 3.56)], 11.3)
        p.line(F_, "lawn-blade-b", "site", [(14.0, 9.02), (14.05, 9.16)], 11.3)
    p.cast(F_, "ground-dash", "site", [(-11.8, 0.0), (-10.0, 0.012 * k), (-8.4, 0.0), (-8.8, -0.045 * k), (-11.3, -0.045 * k)])
    # ---- plan (valley at the bottom, hill at the top)
    p.rect(P_, "lawn", "site", "lawn", -11, -18.5, 11, 18.5, ((0.03, -0.03, 0.03), (0.04, -0.04, 0.03, -0.03), (0.03, -0.03, 0.03), (0.04, -0.03, 0.04, -0.04)), -3)
    p.touch(P_, "slope-shade", "site", "lawn-d", [(-10.95, 4.0), (-5.0, 9.0), (5.0, 12.5), (10.95, 9.0), (10.95, 18.45, K), (-10.95, 18.45, K)], -2.9)
    p.touch(P_, "street", "site", "asphalt", [(-11, -18.45, K), (11, -18.45, K), (11, -14.5, K), (0, -14.52), (-11, -14.5, K)], -2.9)
    p.wash(P_, "forecourt", "site", "paving", [(-6.1, -14.5, K), (6.1, -14.5, K), (6.1, 0.5, K), (-6.1, 0.5, K)], 0.0, curve=False)
    p.cast(P_, "ground-house", "site", [(4.5, -11.5, K), (6.4, -13.0), (7.2, -11.8), (7.2, 9.6), (4.5, 12, K)])
    for name, x0, x1, z0, z1 in (("wall-retaining-west", -6.5, -6.1, -8.5, 0.5), ("wall-retaining-east", 6.1, 6.5, -8.5, 0.5)): p.rect(P_, name, "house", "wall", x0, z0, x1, z1, (0, 0.004, 0, 0.004), 3.8)
    if at(1):
        p.rect(P_, "garden-path", "site", "paving", 7.0, -8.5, 8.2, 13.55, (0, 0.008, 0, 0.008), 0.2)
    if at(2):
        for i, z in enumerate((-4.0, 3.0, 10.0, 15.5) if at(3) else (3.0, 12.0)): p.line(P_, f"slope-contour-{i + 1}", "site", [(-10.8, z), (-8.4, z + 0.3), (-6.7, z + 0.1)], -2.8)
        for i, z in enumerate((-6.0, -3.5, -1.0, 1.5, 4.0, 6.5, 9.0, 11.5) if at(3) else (-5.0, 0.0, 5.0, 10.0)): p.line(P_, f"path-tread-{i + 1}", "site", [(7.05, z), (7.6, z + 0.01), (8.15, z)], 0.21)
        p.rect(P_, "heat-pump", "house", "steel", 4.8, -0.5, 5.9, 0.1, (0.006, 0.006, 0.006, 0.006), 0.9, "texture")
    p.rect(P_, "veranda", "house", "larch", -4.5, 12.0, 2.0, 14.1, (0, 0.008, 0.01, 0.008), 9.04)
    if at(1): p.rect(P_, "stair", "house", "steel", -4.2, 12.0, 1.66, 13.0, (0, 0.006, 0.006, 0.006), 12.15, "texture")
    p.rect(P_, "roof", "house", "render", -4.5, -11.5, 4.5, 12, ((0.012, -0.01), (0.012, -0.012, 0.01), (0.01, -0.01), (0.012, -0.01, 0.012)), 12.45)
    p.touch(P_, "court", "house", "court", [(-4.2, -11.2, K), (4.2, -11.2, K), (4.21, -2.4), (4.2, 6.4, K), (-4.2, 6.4, K), (-4.21, -2.4)], 12.46)
    p.touch(P_, "court-shade", "house", "court-d", [(1.2, -11.15), (4.15, -11.15, K), (4.15, -1.0), (3.2, -6.0), (2.2, -9.6)], 12.47)
    p.touch(P_, "roof-pavers", "house", "roof", [(-4.2, 6.5, K), (4.2, 6.5, K), (4.2, 11.7, K), (-4.2, 11.7, K)], 12.46, hatch=grain)
    if at(2):
        p.line(P_, "court-lines", "house", [(-3.05, -9.0, K), (3.05, -9.0, K), (3.05, 4.4, K), (-3.05, 4.4, K)], 12.48, closed=True)
        p.wash(P_, "court-net", "house", "light", [(-3.3, -2.36, K), (3.3, -2.36, K), (3.3, -2.24, K), (-3.3, -2.24, K)], 12.49, role="detail", curve=False)
    if at(3):
        p.line(P_, "court-centre", "house", [(0.0, -9.0), (0.01, -2.3), (0.0, 4.4)], 12.48)
        p.wash(P_, "roof-light", "house", "light", [(-3.6, 7.2), (-3.0, 9.6), (-1.8, 9.8), (-2.4, 7.4)], 12.48, role="detail")
        p.line(P_, "parapet-line", "house", [(-4.2, 11.7), (-4.19, 0.0), (-4.2, -11.2, K), (0.0, -11.21), (4.2, -11.2)], 12.5)
    for i, z in enumerate(arches): p.rect(P_, f"arch-{i + 1}", "house", "pipe", -4.4, z - r, 4.4, z + r, (0.006, 0, -0.006, 0), 18.45)
    # ---- the model
    e = 0.2 if at(2) else 0.1
    for name, X in (("hill-west", (-11, -6.5)), ("hill-east", (6.5, 11))): p.section(name, "site", "lawn", HILL, X, role="ground", radius=e)
    for name, X in (("hill-flank-west", (-6.5, -4.5)), ("hill-flank-east", (4.5, 6.5))): p.section(name, "site", "lawn", [(0.5, -2), (18.5, -2), (18.5, 10.8), (0.5, 3.6)], X, role="ground", radius=0.05)
    p.section("hill-core", "site", "lawn", [(0.5, -2), (18.5, -2), (18.5, 10.8), (12, 8.2), (12, 5.7), (9, 5.7), (9, 2.7), (7.5, 2.7), (7.5, -0.35), (0.5, -0.35)], (-4.5, 4.5), role="ground", radius=0)
    p.lump("forecourt", "site", "soil", (-6.5, 6.5), (-2, -0.2), (-18.5, 0.5), role="ground", ease=0.05)
    p.lid("forecourt-paving", "site", "paving", (-6.1, 6.1), (-14.5, 0.5), 0.0, proud=0.0, thick=0.2, solid="ground")
    p.lid("street", "site", "asphalt", (-6.5, 6.5), (-18.5, -14.5), -0.2, proud=0.02, thick=0.06, solid="ground")
    if at(1): p.section("garden-path", "site", "paving", [(-8.5, -0.1), (13.55, 8.72), (13.55, 9.02), (-8.5, 0.2)], (7.0, 8.2), role="ground", radius=0)
    for name, X in (("wall-retaining-west", (-6.5, -6.1)), ("wall-retaining-east", (6.1, 6.5))): p.section(name, "house", "wall", [(-8.5, -0.2), (0.5, -0.2), (0.5, 3.8), (-8.5, 0.2)], X, radius=0.03)
    for name, X in (("wall-retaining-front-west", (-6.1, -4.5)), ("wall-retaining-front-east", (4.5, 6.1))): p.lump(name, "house", "wall", X, (-0.2, 3.8), (0.1, 0.5), role="body", ease=0.03)
    p.lump("cellar", "house", "render", (-4.5, 4.5), (-0.35, 2.75), (0.5, 7.5), role="body", ease=0.05)
    thick, proud = (0.2, 0.12, 0.08, 0.08)[p.level], (0.1, 0.05, 0.03, 0.03)[p.level]
    p.pane("garage-door", "house", "door", "s", -4.1, 4.1, 0.1, 2.7, 0.5, proud=proud, thick=thick, solid="body")
    for name, y0, y1, zf, zg, zr, zb in BOXES:
        ye = SILL[name]
        if at(1):
            p.lump(name, "house", "render", (-4.5, 4.5), (y0, y1), (zg, zb), role="body", ease=0.06)
            p.lump(name + "-floor", "house", "render", (-4.5, 4.5), (y0, y0 + 0.4), (zf, zg + 0.1), role="body", ease=0.04)
            for side, X in (("west", (-4.5, -4.1)), ("east", (4.1, 4.5))): p.lump(f"{name}-wall-{side}", "house", "render", X, (y0 + 0.35, y1), (zf, zg + 0.1), role="body", ease=0.03)
            for i, (x0, x1) in enumerate(PANES if at(2) else ((-4.1, 4.07),)):
                sliding = name == "top" and i == 1
                p.pane(f"{name}-glass-{i + 1}", "slide-top" if sliding else "house", "glass", "s", x0 + 0.02, x1 - 0.02, y0 + 0.4, y1, zg, proud=0.03 + (0.05 if sliding else 0), thick=0.08)
            p.pane(name + "-railing", "house", "plate", "s", -4.1, 4.1, y0 + 0.4, y0 + 1.5, zr, proud=0.0, thick=0.05)
        else:
            p.lump(name, "house", "render", (-4.5, 4.5), (y0, y1), (zf, zb), role="body", ease=0.06)
            p.pane(name + "-glass-1", "house", "glass", "s", -4.1, 4.07, y0 + 0.4, y1 - 0.05, zf, proud=proud, thick=thick)
        for face, x, row in (("e", 4.5, EAST), ("w", -4.5, WEST)):
            for i, z in enumerate(row[name][rank]): p.pane(f"{name}-eye-{face}-{i + 1:02d}", "house", "glint", face, z - eye, z + eye, ye - eye, ye + eye, x, proud=proud, thick=thick)
    p.lump("roof", "house", "render", (-4.5, 4.5), (11.7, 12.15), (-11.5, 12), role="body", ease=0.05)
    if at(1):
        for name, X, Z in (("parapet-west", (-4.5, -4.2), (-11.5, 12)), ("parapet-east", (4.2, 4.5), (-11.5, 12)), ("parapet-south", (-4.25, 4.25), (-11.5, -11.2)), ("parapet-north", (-4.25, 0.5), (11.7, 12))): p.lump(name, "house", "render", X, (12.1, 12.45), Z, role="body", ease=0.03)
        p.face("stair", "house", "steel", [(-4.2, 9.04), (-3.8, 9.04), (0.56, 11.9), (1.66, 11.9), (1.66, 12.15), (0.56, 12.15)], (12.0, 13.0), radius=0)
        p.pane("garden-glass", "house", "glass", "n", 0.97, 1.91, 9.2, 11.4, 12.0, proud=proud, thick=thick)
        p.pane("garden-slide", "slide-garden", "glass", "n", 0.0, 0.95, 9.2, 11.4, 12.0, proud=proud + 0.04, thick=thick)
    else: p.lump("parapet", "house", "render", (-4.5, 4.5), (12.1, 12.45), (-11.5, -11.2), role="body", ease=0.03)
    p.lid("court", "house", "court", (-4.2, 4.2), (-11.2, 6.4), 12.15, proud=0.1, thick=0.12)
    p.lid("roof-pavers", "house", "roof", (-4.2, 4.2), (6.45, 11.7), 12.15, proud=0.08, thick=0.1)
    p.lump("veranda", "house", "larch", (-4.5, 2.0), (8.84, 9.04), (12.0, 14.1), role="body", ease=0.03)
    if at(2):
        p.lump("heat-pump", "house", "steel", (4.8, 5.9), (0, 0.9), (-0.5, 0.1), role="body", ease=0.04)
        p.lid("court-shade", "house", "court-d", (1.5, 4.15), (-11.1, -4.0), 12.26, proud=0.012, thick=0.04)
    rich = at(2)
    p.leave(LEFT_OUT.get(scale, {}))
    p.finish(
        {"essence": ("Four white boxes of bare paper inside a light pencil line step up a green slope, each reaching further over the valley; from the valley the fronts stack as three shaded loggias with ultramarine panes behind pale railing plates over a grey garage door, a cool blue shadow under each box. From the side the hill is a sienna section with a green edge that buries the backs of the boxes, and the bridge walls carry rows of small deep-blue touches. On the roof the court is an ochre field under a pale veil, held by sap-green strokes of the seven lopsided arches.", "Vier weisse Kästen aus blankem Papier in leichter Bleistiftlinie steigen einen grünen Hang hinauf, jeder reicht weiter über das Tal; vom Tal her stapeln sich die Fronten als drei verschattete Loggien mit Ultramarinscheiben hinter hellen Brüstungsplatten über einem grauen Garagentor, ein kühler blauer Schatten unter jedem Kasten. Von der Seite ist der Hang ein Siena-Schnitt mit grünem Rand, der die Rücken der Kästen begräbt, und die Brückenwände tragen Reihen kleiner tiefblauer Tupfer. Auf dem Dach ist das Spielfeld ein Ockerfeld unter einem blassen Schleier, gehalten von den saftgrünen Strichen der sieben schiefen Bögen."),
         "proportions": (f"Plot 22 x 37 m on a 40 % slope; boxes 9 m wide, 3 m high each, 11.5, 17.5 and 23.5 m long, reaching 3, 3 and 6 m; arches 6 m high with the apex 1 m east of the axis, {len(arches)} of them, painted {round(2 * r, 2)} m thick; tiny windows painted " + ("0.5 m, placed as the walls hold them (east 13, 6 and 1, west 11, 7 and 1)." if rank == 0 else "0.6 m, about every second one, the gaps of the rows kept." if rank < 3 else "0.8 m, four in each top row and two in each upper row."), f"Grundstück 22 x 37 m an 40 % Gefälle; Kästen 9 m breit, je 3 m hoch, 11,5, 17,5 und 23,5 m lang, 3, 3 und 6 m auskragend; Bögen 6 m hoch mit dem Scheitel 1 m östlich der Achse, {len(arches)} Stück, {str(round(2 * r, 2)).replace('.', ',')} m dick gemalt; winzige Fenster " + ("0,5 m gemalt, gesetzt wie in den Wänden (Ost 13, 6 und 1, West 11, 7 und 1)." if rank == 0 else "0,6 m gemalt, etwa jedes zweite, die Lücken der Reihen bleiben." if rank < 3 else "0,8 m gemalt, vier je oberster Reihe und zwei je oberer Reihe.")),
         "simplified": ("Wall build-ups are one wash; each loggia is one dark field with four panes and a plate; the hill is one section wash with a green edge; the net is one veil in elevation and front and none in the plan; the court markings are one graphite outline and a paper stroke for the net." if rich else "Each box is one wash; each loggia is one dark field with glass and a plate; the hill is one section with a green edge; the net is one veil; the arches are straight strokes from the side and above.", "Wandaufbauten sind eine Lavierung; jede Loggia ist ein dunkles Feld mit vier Scheiben und einer Platte; der Hang ist eine Schnittlavierung mit grünem Rand; das Netz ist ein Schleier in Ansicht und Front und keiner im Grundriss; die Spielfeldlinien sind ein Graphitumriss und ein Papierstrich für das Netz." if rich else "Jeder Kasten ist eine Lavierung; jede Loggia ist ein dunkles Feld mit Glas und einer Platte; der Hang ist ein Schnitt mit grünem Rand; das Netz ist ein Schleier; die Bögen sind gerade Striche von der Seite und von oben."),
         "omitted": ("Glazing frames, stair treads and railing, veranda posts, net posts, the uphill garden door (seen in none of the three views), interior." if rich else "Frames, stair treads, veranda posts, court markings, heat pump" + ("." if at(1) else ", the garden path, the roof stair, three of the seven arches."), "Verglasungsrahmen, Treppenstufen und Geländer, Verandapfosten, Netzpfosten, die hangseitige Gartentür (in keiner der drei Ansichten sichtbar), Innenräume." if rich else "Rahmen, Treppenstufen, Verandapfosten, Spielfeldlinien, Wärmepumpe" + ("." if at(1) else ", der Gartenweg, die Dachtreppe, drei der sieben Bögen."))},
        {"essence": ("The hill is two long soft wedges beside a stepped soil core, the forecourt a flat cut between retaining walls; on the core the cellar and the three boxes" + (", each ending in an open loggia frame with panes set back and a railing plate at the edge" if at(1) else " closed with one pane at the valley end") + "; rows of tiny blue pads on both bridge walls; the court is an ochre lid between the parapets, the arches are soft green loops over it" + (", the roof stair a grey ramp beside the larch veranda." if at(1) else "."), "Der Hang besteht aus zwei langen weichen Keilen neben einem gestuften Erdkern, der Vorplatz ist ein ebener Einschnitt zwischen Stützmauern; auf dem Kern der Keller und die drei Kästen" + (", jeder endet in einem offenen Loggiarahmen mit zurückgesetzten Scheiben und einer Brüstungsplatte an der Kante" if at(1) else ", am Talende mit einer Scheibe geschlossen") + "; Reihen winziger blauer Felder an beiden Brückenwänden; das Spielfeld ist ein Ockerdeckel zwischen den Brüstungen, die Bögen sind weiche grüne Schlaufen darüber" + (", die Dachtreppe eine graue Rampe neben der Lärchenveranda." if at(1) else ".")),
         "proportions": (f"As the drawing of this scale; panes {thick} m thick and {proud} m proud; arches {round(2 * r, 2)} m thick.", f"Wie die Zeichnung dieses Massstabs; Scheiben {thick} m dick und {proud} m vorstehend; Bögen {round(2 * r, 2)} m dick.".replace("0.", "0,")),
         "simplified": ("No net body, so that the arches read; the stair is a ramp; the garden path is a ramp on the slope.", "Kein Netzkörper, damit die Bögen lesbar sind; die Treppe ist eine Rampe; der Gartenweg ist eine Rampe auf dem Hang."),
         "omitted": ("Graphite strokes as bodies, the net, frames, treads, posts, interior.", "Graphitstriche als Körper, das Netz, Rahmen, Stufen, Pfosten, Innenräume.")},
        NOTES)


if __name__ == "__main__":
    for scale in sys.argv[1:] or ["50", "100", "200", "500"]: paint(int(scale))
