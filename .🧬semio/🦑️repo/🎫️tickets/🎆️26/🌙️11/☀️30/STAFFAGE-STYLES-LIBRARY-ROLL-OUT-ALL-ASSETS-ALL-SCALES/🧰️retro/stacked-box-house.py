"""📚 Stacked box house in retro: three ochre-yellow boxes fanned 15 degrees each over a burnt-orange slope, smooth flat colour with a few chosen windows, teal glass at their ends, cream terraces, the skewed larch veranda and the pool, and the one petrol pipe that runs round the roof terrace and rises in one bend to the box above."""
import math
import sys

from retro_h_house import House, band, bent, decisions, soft

SLUG = "stacked-box-house"
NOTES = {"en": "Handcrafted retro rendition: a mid-century print of the three turned yellow boxes, every plate, wall, chosen window, rail and the one pipe set by hand per scale on the rig of the house.", "de": "Handgefertigte Retro-Wiedergabe: ein Druck der Jahrhundertmitte der drei gedrehten gelben Kästen, jede Platte, Wand, jedes gewählte Fenster, Geländer und das eine Rohr je Massstab von Hand auf das Rig des Hauses gesetzt."}
CELLAR = [(-7, -2), (7, -2), (7, 4), (-7, 4)]
GROUND = [(-7, -5), (7, -5), (7, 4), (-7, 4)]
MIDDLE = [(-4.085, -2.797), (12.432, 1.629), (10.869, 7.463), (-5.648, 3.037)]
TOP = [(-5.754, -5.268), (8.622, 3.032), (5.617, 8.237), (-8.759, -0.063)]


def strip(box, edge, s0, s1, off, t):
    """📏 A strip along one edge of a turned box: from s0 to s1 metres along the edge (s1 at or below zero counts from its end), off metres outside the face (negative inside), t thick."""
    p, q = box[edge], box[(edge + 1) % 4]
    length = math.hypot(q[0] - p[0], q[1] - p[1])
    e = ((q[0] - p[0]) / length, (q[1] - p[1]) / length)
    n = (e[1], -e[0])
    s1 = length + s1 if s1 <= 0 else s1
    at = lambda a, b: (round(p[0] + e[0] * a + n[0] * b, 4), round(p[1] + e[1] * a + n[1] * b, 4))
    return [at(s0, off), at(s1, off), at(s1, off + t), at(s0, off + t)]


def side(box, edge):
    """📐 The foot of one edge of a turned box, from its first to its last corner."""
    return box[edge], box[(edge + 1) % 4]


def faces(box, edge):
    """👁️ The elevations that see the face on one edge of a turned box: the elevation looks from the valley, the front from the east."""
    p, q = box[edge], box[(edge + 1) % 4]
    return tuple(v for v, shown in (("elevation", q[0] - p[0] > 1), ("front", q[1] - p[1] > 1)) if shown)


def inset(box, d):
    """🔲 The outline of a turned box moved in by d on all sides."""
    return [strip(box, i, d, -d, -d, 0)[0] for i in range(4)]


def build(s):
    L = {50: 3, 100: 2, 200: 1, 500: 0}[s]
    h = House(SLUG, s)
    dark = "brown-black"
    glass = {3: 0.02, 2: 0.03, 1: 0.05, 0: 0.08}[L]
    S, HO = "site", "house"
    seen = lambda *views: ("elevation", "front", "plan") if L == 3 else views
    skin = dict(sw="mustard-flat", mat="skin", role="detail")
    hill = dict(sw="burnt-orange-flat", mat="lawn", role3="ground")
    stone = dict(sw="cream", mat="concrete", role="detail", role3="ground")
    paved = dict(sw="cream", mat="paving", role="detail", role3="ground")
    guard = dict(sw="cream", mat="glass", role="detail")

    # ── the slope in burnt orange, dark on its cut faces ──
    h.cross("hill-front", S, [(-21, -5.35), (-2, -5.35), (-2, -3.05), (-16.33, -3.05), (-21, -3.75)], -15, 17, **hill)
    bank = [(-2, -5.35), (4, -5.35), (4, 0.0), (-2, -3.05)]
    h.cross("hill-bank-west", S, bank, -15, -10.2, views=seen("elevation", "plan"), **hill)
    h.cross("hill-bank-east", S, bank, 7, 17, **hill)
    if L == 3:
        h.box("hill-under", S, (-10.2, 7), (-5.35, -3.15), (-2, 4), dark, "soil", role3="ground", views=())
    h.cross("hill-back", S, [(4, -5.35), (14, -5.35), (14, 1.5), (6.6, 0.39), (6.6, 0.0), (4, 0.0)], -15, 17, **hill)
    turf = {3: 0.25, 2: 0.3, 1: 0.4, 0: 0.6}[L]
    h.cross("cut-east", S, [(-21, -5.35), (14, -5.35), (14, 1.5 - turf), (6.6, 0.3 - turf), (4, -turf), (-2, -3.05 - turf), (-16.33, -3.05 - turf), (-21, -3.75 - turf)], 17, 17.03, dark, "soil", role3="ground", views=("front",))
    h.again("cut-east", 2, (-32.03, 0, 0))
    h.box("cut-valley", S, (-15, 17), (-5.35, -3.75 - turf), (-21.03, -21), dark, "soil", role3="ground", views=("elevation",))
    if L >= 1:
        h.box("cut-hill", S, (-15, 17), (-5.35, 1.5 - turf), (14, 14.03), dark, "soil", role3="ground", views=())

    # ── forecourt on the hill side, kitchen terrace on its wall, garden stair ──
    h.plate("forecourt", S, [(-15, 4), (-10.2, 4), (-10.2, -2), (-7, -2), (-7, 4), (17, 4), (17, 6.5), (-15, 6.5)], 0.0, 0.03, views=seen("plan"), layer=2, **paved)
    h.box("forecourt-kerb", S, (-15, 17), (0.0, 0.39), (6.45, 6.6), "cream", "concrete", role="detail", views=seen("plan") if L else (), layer=2)
    h.box("kitchen-terrace", S, (-10.2, -7), (-3.85, 0.0), (-2, 4), views=seen("elevation"), **stone)
    if L >= 2:
        h.plate("kitchen-guard", S, band([(-7, -1.9), (-10.1, -1.9), (-10.1, 4)], -glass), 0.0, 1.05, views=seen("elevation", "plan"), **guard)
    n = {3: 14, 2: 7, 1: 4, 0: 0}[L]
    flight = [q for k in range(n) for q in ((-2 + k * 6 / n, -3.05 + (k + 1) * 3.05 / n), (-2 + (k + 1) * 6 / n, -3.05 + (k + 1) * 3.05 / n))] if n else [(-2, -2.85), (4, 0.2)]
    h.cross("garden-stair", S, [(-2, -3.3)] + flight + [(4, -0.3)], 8.65, 10.15, layer={"front": 3, "plan": 3}, **stone)
    if L >= 1:
        rail = [(-2.0, -2.02), (3.7, 0.77), (3.7, 0.85), (-2.0, -1.94)]
        h.cross("garden-stair-rail", S, rail, 10.04, 10.12, dark, "steel", views=("front", "plan"), layer=4)
    if L == 3:
        for i, z in enumerate((-1.9, 0.85, 3.6)):
            y = -2.98 + (z + 1.9) * 0.508
            h.box(f"garden-stair-post-{i + 1}", S, (10.05, 10.11), (y, y + 1.05), (z - 0.03, z + 0.03), dark, "steel", views=("front",), layer=4)
    if L >= 1:
        h.box("heat-pump", S, (11, 12.2), (0.0, 1.1), (5.9, 6.4), dark, "steel-grey", views=seen("plan"), layer=2)

    if L == 3:
        for i, x in enumerate((-10, -5, 0, 5, 10)):
            h.mark("plan", f"forecourt-joint-{i + 1}", S, [(x - 0.04, 4.0), (x + 0.04, 4.0), (x + 0.04, 6.45), (x - 0.04, 6.45)], dark, "forecourt")

    # ── garden terrace: paving, pool, skewed larch veranda ──
    k = (1, 2, 3, 4)[L]
    h.plate("terrace", S, [(-7.6, -13.7), (7.6, -13.7), (7.6, -4.4), (10.15, -4.4), (10.15, -2), (-7.6, -2)], -3.05, -3.0, layer=1, views=seen("plan"), **paved)
    h.plate("pool-shell", S, soft(-6.75, 3.75, -12.75, -8.25, 0.5, n=k), -4.85, -2.96, dark, "concrete", layer=2, views=("plan",) if L >= 2 else ())
    h.plate("pool-water", "pool-water", soft(-6.5, 3.5, -12.5, -8.5, 0.3, n=k), -3.0, -2.92, "teal", "water", role="glazing", role3="ground", layer=3, views=seen("plan"))
    if L >= 2:
        for i, (x, z) in enumerate(((-5.2, -10.9), (-1.6, -9.6), (1.2, -11.2))[: 3 if L == 3 else 1]):
            h.mark("plan", f"pool-wave-{i + 1}", "pool-water", [(x, z), (x + 0.9, z + 0.22), (x + 1.8, z), (x + 0.9, z + 0.09)], "cream", "pool-water")
    h.plate("veranda", S, [(-7, -2), (-7, -8), (7, -4.25), (7, -2)], -2.9 if L >= 2 else -3.0, -2.75, dark if L == 0 else "mustard-flat", "larch", layer=4, views=("elevation", "front", "plan") if L else ("elevation", "plan"), **({"hatch": "rule"} if L == 3 else {}))
    if L >= 2:
        h.plate("veranda-base", S, [(-6.9, -2), (-6.9, -7.8), (6.9, -4.1), (6.9, -2)], -3.0, -2.9, dark, "larch", layer=3, views=seen("elevation", "front"))
        h.plate("veranda-step", S, [(-6.44, -8.16), (6.59, -4.67), (6.5, -4.33), (-6.53, -7.82)], -3.0, -2.9, dark, "larch", layer=5, views=("plan", "elevation"))

    # ── panes on the turned faces: in the body a dark frame and the pane in their opening, in the drawings strips along the edge of their box ──
    def pane(id, box, edge, s0, s1, y0, y1, big=False, colour="teal-flat", mat="triple-glazing", grow=0.0, only=None):
        s0, s1, y0, y1 = s0 - grow, s1 + grow, y0 - grow, y1 + grow
        t, views, f = (0.03 if L >= 1 else 0.06), faces(box, edge) if only is None else only, 0.07 if big else 0.06
        role = "glazing" if colour.startswith("teal") else "body"
        h.turned_pane(id, HO, side(box, edge), s0, s1, y0, y1, colour, mat, role, frame=f if L == 3 or (L == 2 and big) else None)
        if not views:
            return
        if L == 3 or (L == 2 and big):
            h.plate(id + "-frame", HO, strip(box, edge, s0, s1, 0, t), y0, y1, dark, "frame", views=views, d3=False, layer=2)
            h.plate(id, HO, strip(box, edge, s0 + f, s1 - f, t, t), y0 + f, y1 - f, colour, mat, role=role, views=views, d3=False, layer=3)
        else:
            h.plate(id, HO, strip(box, edge, s0, s1, 0, t), y0, y1, colour, mat, role=role, views=views, d3=False, layer=3)

    small = {3: 0.0, 2: 0.0, 1: 0.05, 0: 0.15}[L]

    # ── garden level under the bottom box ──
    h.box("cellar", HO, (-7, 7), (-3.15, -0.25), (-2, 4), views=seen("elevation", "front"), d3=False, **skin)
    h.box("cellar-room-drawn", HO, (-6.1, -1.9), (-2.75, -0.45), (-2.02, -2.01), "burnt-orange-flat", "partition", views=("elevation",), d3=False, layer=1)
    h.turned_pane("cellar-glass", HO, side(CELLAR, 0), 0.9, 2.35, -2.75, -0.45, "teal-flat", "triple-glazing", frame=0.07 if L >= 2 else None)
    for id in ("cellar-glass-frame", "cellar-glass") if L >= 2 else ("cellar-glass",):
        h.again(id, 2, (2.75, 0, 0))
    h.cuts[side(CELLAR, 0)].append((0.9, 5.1, -2.75, -0.45))
    if L >= 2:
        h.side("cellar-glass-frame", HO, [(-6.1, -2.75), (-1.9, -2.75), (-1.9, -0.45), (-6.1, -0.45)], -2.05, -2.02, dark, "frame", views=("elevation",), d3=False, layer=2, holes=[[(-6.03, -2.68), (-1.97, -2.68), (-1.97, -0.52), (-6.03, -0.52)]])
    if L >= 1:
        for i, (a, b) in enumerate(((-6.1, -4.65), (-3.35, -1.9))):
            f = 0.07 if L >= 2 else 0.0
            h.box(f"cellar-glass-{i + 1}", HO, (a + (0 if i else f), b - (f if i else 0)), (-2.75 + f, -0.45 - f), (-2.06, -2.05), "teal-flat", "triple-glazing", role="glazing", views=("elevation",), d3=False, layer=3)
    else:
        h.stripes("elevation", "cellar-glass", HO, [[(a, -2.75), (b, -2.75), (b, -0.45), (a, -0.45)] for a, b in ((-6.1, -4.65), (-3.35, -1.9))], "teal-flat", (-2.06, -2.05), role="glazing", layer=3)
    h.box("slider-glass", "slider", (-4.73, -3.27), (-2.75, -0.45), (-1.81, -1.75), "teal-flat", "triple-glazing", role="glazing", views=())
    h.box("slider-glass", "slider", (-4.73, -3.27), (-2.68, -0.52) if L >= 2 else (-2.75, -0.45), (-2.14, -2.08), "teal-flat", "triple-glazing", role="glazing", views=("elevation",), d3=False, layer=4)
    if L == 3:
        leaf = lambda k: [(-4.73 + k, -2.68 + k), (-3.27 - k, -2.68 + k), (-3.27 - k, -0.52 - k), (-4.73 + k, -0.52 - k)]
        h.side("slider-frame", "slider", leaf(0), -2.16, -2.14, dark, "frame", views=("elevation",), d3=False, layer=5, holes=[leaf(0.06)])
        h.side("slider-frame", "slider", [(-4.73, -2.75), (-3.27, -2.75), (-3.27, -0.45), (-4.73, -0.45)], -1.83, -1.75, dark, "frame", views=(), holes=[[(-4.67, -2.69), (-3.33, -2.69), (-3.33, -0.51), (-4.67, -0.51)]])
    if L >= 1:
        pane("cellar-door", CELLAR, 0, 8.65, 9.65, -2.75, -0.45, colour="cream", mat="joinery")
        pane("cellar-laundry", CELLAR, 0, 11.5, 13.1, -1.85, -0.45)
    if L >= 2:
        pane("cellar-wc", CELLAR, 0, 6.3, 7.0, -1.55, -0.45)

    # ── bottom box: closed walls, the valley side all glass, its roof the terrace ──
    h.box("ground-box", HO, (-7, 7), (-0.25, 3.35), (-5, 4), d3=False, **skin)
    if L >= 1:
        h.box("ground-shadow", HO, (-6.95, 6.95), (-0.33, -0.25), (-4.95, -2.0), dark, "skin", views=("elevation", "front"))
    h.plate("ground-terrace", HO, inset(GROUND, 0.4), 3.35, 3.38, "cream", "pavers", role="detail", views=("plan",), layer=1)
    pane("ground-glass-dining", GROUND, 0, 0.5, 5.65, 0.15, 2.65, big=True)
    pane("ground-glass-living", GROUND, 0, 6.05, 13.5, 0.15, 2.65, big=True)
    if L >= 2:
        for i, x in enumerate((-4.78, -3.07, 0.9, 2.77, 4.63) if L == 3 else (-3.92, 2.77)):
            h.box(f"ground-mullion-{i + 1}", HO, (x - 0.04, x + 0.04), (0.22, 2.58), (-5.09, -5.06), dark, "frame", views=("elevation",), d3=False, layer=4)
            h.box(f"ground-mullion-{i + 1}", HO, (x - 0.04, x + 0.04), (0.2, 2.6), (-4.91, -4.83), dark, "frame", views=())
    pane("window-living-east", GROUND, 1, 1.0, 1.6, 0.95, 1.55, grow=small)
    if L >= 1:
        pane("window-kitchen", GROUND, 2, 10.3, 12.7, 1.2, 2.35, big=True)
    pane("door-hall", GROUND, 2, 2.5, 3.6, 0.15, 2.35, colour="burnt-orange-flat", mat="joinery")
    if L >= 1:
        pane("window-wc", GROUND, 2, 0.6, 1.2, 1.35, 2.35)
        pane("door-kitchen", GROUND, 3, 2.4, 3.3, 0.15, 2.35)
        pane("window-dining-west", GROUND, 3, 7.4, 8.0, 0.95, 1.55, grow=small)

    # ── middle box, turned 15 degrees, flying 5 m east as two bridge walls with the loggia at its end ──
    h.plate("middle-floor", HO, MIDDLE, 2.85, 3.25, views=("elevation", "front"), d3=L >= 1, **skin)
    h.plate("middle-wall-south", HO, strip(MIDDLE, 0, 0, 0, -0.4, 0.4), 3.25, 5.95, views=("elevation", "front"), d3=False, **skin)
    h.plate("middle-wall-north", HO, strip(MIDDLE, 2, 0, 0, -0.4, 0.4), 3.25, 5.95, views=("front",), d3=False, **skin)
    h.plate("middle-wall-west", HO, strip(MIDDLE, 3, 0.4, -0.4, -0.4, 0.4), 3.25, 5.95, views=("elevation",), d3=False, **skin)
    h.plate("middle-roof", HO, MIDDLE, 5.95, 6.45, layer={"plan": 4}, d3=L >= 1, **skin)
    h.plate("middle-terrace", HO, inset(MIDDLE, 0.4), 6.45, 6.48, "cream", "pavers", role="detail", views=("plan",), layer=5)
    h.plate("loggia-glass", HO, strip(MIDDLE, 1, 0.4, -0.4, -1.75, 0.05 if L else 0.08), 3.25, 5.95, "teal-flat", "triple-glazing", role="glazing", views=("front",), layer=1)
    if L >= 2:
        for i, at in enumerate((2.3, 4.45)):
            h.plate(f"loggia-fin-{i + 1}", HO, strip(MIDDLE, 1, at, at + 0.08, -1.7, 0.05), 3.25, 5.95, dark, "frame", views=("front",), layer=2)
    h.plate("loggia-railing", HO, strip(MIDDLE, 1, 0.4, -0.4, -0.3, glass), 3.25, 4.3, views=("front",), layer=3, **guard)
    pane("window-west", MIDDLE, 3, 2.41, 5.21, 3.25, 5.75, big=True, only=())
    pane("door-terrace", MIDDLE, 0, 7.1, 8.1, 3.25, 5.55, big=True, only=None if L else ("elevation",))
    if L >= 1:
        pane("window-shower", MIDDLE, 0, 9.25, 9.85, 4.45, 5.35)
    pane("window-child-1", MIDDLE, 0, 1.05, 1.65, 4.15, 4.75, grow=small)
    pane("window-child-2", MIDDLE, 0, 13.8, 14.4, 4.35, 4.75, grow=small)
    pane("window-loggia", MIDDLE, 0, 15.85, 16.45, 4.05, 4.65, grow=small)
    if L >= 1:
        pane("window-bath", MIDDLE, 2, 7.3, 7.9, 4.45, 5.35)
    if L >= 1:
        pane("window-loggia-north", MIDDLE, 2, 0.65, 1.25, 4.05, 4.65, grow=small)
        pane("window-child-2-north", MIDDLE, 2, 2.6, 3.2, 4.15, 4.75, grow=small)
        pane("window-child-1-north", MIDDLE, 2, 15.4, 16.0, 4.35, 4.75, grow=small)

    # ── top box, turned 30 degrees, flying 4.1 m west ──
    h.plate("top-box", HO, TOP, 5.95, 9.7, layer={"plan": 8}, d3=False, **skin)
    h.plate("top-roof", HO, inset(TOP, 0.4), 9.7, 9.73, "cream", "roof-gravel", role="detail", views=("plan",), layer=9)
    pane("window-master-west", TOP, 3, 0.81, 5.21, 6.35, 8.85, big=True)
    pane("window-guest-east", TOP, 1, 0.8, 5.2, 6.35, 8.85, big=True)
    if L >= 2:
        h.plate("guest-mullion", HO, strip(TOP, 1, 3.7, 3.78, 0.06, 0.03), 6.42, 8.78, dark, "frame", views=("front",), d3=False, layer=4)
        h.turned("guest-mullion", HO, side(TOP, 1), "wall", [(3.7, 6.4), (3.78, 6.4), (3.78, 8.8), (3.7, 8.8)], 0.09, 0.17, dark, "frame")
    if L == 3:
        h.turned("master-mullion", HO, side(TOP, 3), "wall", [(2.97, 6.4), (3.05, 6.4), (3.05, 8.8), (2.97, 8.8)], 0.09, 0.17, dark, "frame")
    pane("window-stair", TOP, 0, 10.6, 12.0, 7.25, 8.65, big=True)
    pane("window-master", TOP, 0, 1.65, 2.25, 7.15, 7.75, grow=small)
    pane("window-top-bath", TOP, 0, 5.1, 5.7, 7.55, 8.15, grow=small)
    if L >= 1:
        pane("window-master-north", TOP, 2, 10.2, 11.2, 7.25, 8.45, big=True)
    if L >= 1:
        pane("window-guest-north", TOP, 2, 1.6, 2.2, 7.45, 7.85, grow=small)
    if L == 3:
        for i, (x, z) in enumerate(((3.6, 1.2), (-3.9, -1.2))):
            h.mark("plan", f"roof-drain-{i + 1}", HO, [(x - 0.14, z), (x, z - 0.14), (x + 0.14, z), (x, z + 0.14)], dark, "top-roof")
        for id, box, y, k in (("ground", GROUND, 3.35, 2), ("middle", MIDDLE, 6.45, 6), ("top", TOP, 9.7, 10)):
            h.plate(f"coping-{id}", HO, box, y, y + 0.05, dark, "aluminium", layer={"plan": k, "elevation": 0, "front": 0}, holes=[inset(box, 0.12)])

    # ── glass guards of the two roof terraces, and the one pipe: along the east and the valley edge, up in one bend to the box above ──
    n = {3: 12, 2: 8, 1: 5, 0: 3}[L]
    if L >= 1:
        valley = [(x, z) for x, _, z in bent([(-6.8, 0, -4.8), (6.8, 0, -4.8), (6.8, 0, 0.1)], 1.2, n)]
        h.plate("ground-guard", HO, band(valley, glass), 3.4, 4.32, layer={"plan": 3, "front": 5, "elevation": 5}, **guard)
        h.plate("ground-guard-west", HO, band([(-6.8, -4.75), (-6.8, 3.8), (-2.76, 3.8)], glass), 3.4, 4.32, views=("plan", "elevation"), layer={"plan": 3, "elevation": 4}, **guard)
        h.plate("middle-guard", HO, band([(1.41, -1.1), (12.19, 1.79), (10.72, 7.22), (6.77, 6.16)], glass), 6.5, 7.58, layer={"plan": 7, "front": 5}, **guard)
    line = bent([(-5.34, 5.95, -4.8), (-5.34, 4.4, -4.8), (6.8, 4.4, -4.8), (6.8, 4.4, 0.1)], 1.2, n)
    h.tube("pipe", HO, line, (0.16, 0.13, 0.11, 0.1)[L], "teal-flat", "violet-steel", layer={"plan": 3, "front": 6, "elevation": 6})
    if L >= 1:
        h.post("entrance-column", HO, 6.8, 6.17, [(0.0, 0.15), (2.85, 0.15)], dark, "concrete", views=seen("front"))

    # ── the body of the boxes: walls with their openings round lamp-lit rooms, each ending on a burnt-orange heart ──
    yellow, lit = ("mustard-flat", "skin"), ("burnt-orange-flat", "partition")
    long, wide = [math.hypot(q[0] - p[0], q[1] - p[1]) for box in (MIDDLE, TOP) for p, q in (side(box, 0), side(box, 1))][0::2], [math.hypot(q[0] - p[0], q[1] - p[1]) for box in (MIDDLE, TOP) for p, q in (side(box, 0), side(box, 1))][1::2]
    h.turned_wall("cellar-wall", HO, side(CELLAR, 0), 0, 14, -3.15, -0.25, *yellow)
    h.plate("cellar-core", HO, [(-7, -1.6), (-6.6, -1.6), (-6.6, -0.5), (6.6, -0.5), (6.6, -1.6), (7, -1.6), (7, 4), (-7, 4)], -3.15, -0.25, views=(), **skin)
    if L == 3:
        h.box("cellar-room-floor", HO, (-6.6, 6.6), (-3.15, -2.78), (-1.6, -0.7), "cream", "screed", role="detail", views=())
        h.box("cellar-room", HO, (-6.6, 6.6), (-3.15, -0.25), (-0.7, -0.5), *lit, role="detail", views=())
    elif L >= 1:
        h.cross("cellar-room", HO, [(-1.6, -3.15), (-0.5, -3.15), (-0.5, -0.25), (-0.7, -0.25), (-0.7, -2.78), (-1.6, -2.78)], -6.6, 6.6, *lit, role="detail", views=())
    h.turned_wall("ground-wall-valley", HO, side(GROUND, 0), 0, 14, -0.25, 3.35, *yellow)
    h.turned_wall("ground-wall-east", HO, side(GROUND, 1), 0.4, 8.6, -0.25, 3.35, *yellow)
    h.turned_wall("ground-wall-hill", HO, side(GROUND, 2), 0, 14, -0.25, 3.35, *yellow)
    if L >= 1:
        h.turned_wall("ground-wall-west", HO, side(GROUND, 3), 0.4, 8.6, -0.25, 3.35, *yellow)
        h.box("ground-room", HO, (-5.9, 5.9), (-0.25, 3.35), (-4.1, 2.9), *lit, role="detail", views=())
    else:
        h.turned("ground-wall-west", HO, side(GROUND, 3), "run", [(0, -0.25), (13.6, -0.25), (13.6, 0.12), (0.4, 0.12), (0.4, 3.35), (0, 3.35)], 0.4, 8.6, *yellow)
        h.cross("ground-room", HO, [(-0.7, -3.15), (-0.5, -3.15), (-0.5, -0.25), (2.9, -0.25), (2.9, 3.35), (-4.1, 3.35), (-4.1, -0.1), (-0.7, -0.1)], -5.9, 5.9, *lit, role="detail", views=())
    if L == 3:
        h.box("ground-room-floor", HO, (-6.6, 6.6), (-0.25, 0.12), (-4.6, 3.6), "cream", "screed", role="detail", views=())
        h.turned("middle-room-floor", HO, side(MIDDLE, 0), "wall", [(0.4, 3.25), (15.3, 3.25), (15.3, 3.28), (0.4, 3.28)], 0.4, wide[0] - 0.4, "cream", "screed")
        h.turned("top-room-floor", HO, side(TOP, 0), "wall", [(0.4, 6.32), (long[1] - 0.4, 6.32), (long[1] - 0.4, 6.35), (0.4, 6.35)], 0.4, wide[1] - 0.4, "cream", "screed")
    h.turned_wall("middle-wall-south", HO, side(MIDDLE, 0), 0, long[0], 3.25, 5.95, *yellow)
    h.turned_wall("middle-wall-west", HO, side(MIDDLE, 3), 0.4, wide[0] - 0.4, 3.25, 5.95, *yellow)
    if L >= 1:
        h.turned_wall("middle-wall-north", HO, side(MIDDLE, 2), 0, long[0], 3.25, 5.95, *yellow)
    else:
        h.turned("middle-shell", HO, side(MIDDLE, 2), "run", [(0, 2.85), (wide[0], 2.85), (wide[0], 3.25), (0.4, 3.25), (0.4, 5.95), (wide[0], 5.95), (wide[0], 6.45), (0, 6.45)], 0, long[0], *yellow)
    h.turned("middle-room", HO, side(MIDDLE, 0), "wall", [(1.0, 3.25), (14.95, 3.25), (14.95, 5.95), (1.0, 5.95)], 0.9, wide[0] - 0.9, *lit)
    h.turned_wall("top-wall-valley", HO, side(TOP, 0), 0, long[1], 5.95, 9.7, *yellow)
    h.turned_wall("top-wall-east", HO, side(TOP, 1), 0.4, wide[1] - (0.4 if L else 0), 5.95, 9.7, *yellow)
    h.turned_wall("top-wall-west", HO, side(TOP, 3), 0.4 if L else 0, wide[1] - 0.4, 5.95, 9.7, *yellow)
    if L >= 1:
        h.turned_wall("top-wall-hill", HO, side(TOP, 2), 0, long[1], 5.95, 9.7, *yellow)
        h.turned("top-floor", HO, side(TOP, 0), "wall", [(0.4, 5.95), (long[1] - 0.4, 5.95), (long[1] - 0.4, 6.32), (0.4, 6.32)], 0.4, wide[1] - 0.4, *yellow)
    else:
        h.turned("top-wall-hill", HO, side(TOP, 2), "run", [(0, 5.95), (wide[1] - 0.4, 5.95), (wide[1] - 0.4, 6.32), (0.4, 6.32), (0.4, 9.7), (0, 9.7)], 0.4, long[1] - 0.4, *yellow)
    h.turned("top-room", HO, side(TOP, 0), "wall", [(1.2, 6.32), (15.4, 6.32), (15.4, 9.7), (1.2, 9.7)], 0.9, wide[1] - 0.9, *lit)

    # ── glints of the print ──
    if L >= 2:
        h.mark("elevation", "glint-dining", HO, [(-5.9, 2.5), (-5.2, 2.5), (-6.35, 0.9), (-6.35, 1.7)], "cream", "ground-glass-dining")
        h.mark("elevation", "glint-living", HO, [(-0.2, 2.5), (0.6, 2.5), (-0.8, 0.6), (-0.8, 1.5)], "cream", "ground-glass-living")

    en = {3: "full print", 2: "poster", 1: "stencil", 0: "pictogram"}[L]
    de = {3: "Volldruck", 2: "Plakat", 1: "Schablone", 0: "Piktogramm"}[L]
    proportions = {
        3: ("True sizes and true turns of 15 degrees per box; the pool corners are cut round, the pipe is drawn 200 mm thick.", "Wahre Masse und wahre Drehung von 15 Grad je Kasten; die Beckenecken sind rund geschnitten, das Rohr ist 200 mm stark gezeichnet."),
        2: ("As 1:50; the pipe 220 mm, guard glass 30 mm thick.", "Wie 1:50; das Rohr 220 mm, Brüstungsglas 30 mm stark."),
        1: ("As 1:100; the pipe 260 mm, guard glass 50 mm thick, small windows 0.7 m wide.", "Wie 1:100; das Rohr 260 mm, Brüstungsglas 50 mm stark, kleine Fenster 0,7 m breit."),
        0: ("As 1:200; the pipe 320 mm, panes at least 60 mm thick, small windows 0.9 m wide.", "Wie 1:200; das Rohr 320 mm, Scheiben mindestens 60 mm stark, kleine Fenster 0,9 m breit."),
    }[L]
    simplified = {
        3: ("The smooth ochre-yellow concrete is one flat mustard without any drawing; the bottom and the top box are single blocks with their panes set back in dark frames in cut openings, the middle one an open tube for its loggia; the slope is printed in burnt orange so that the yellow boxes stand out, dark on its cut faces.", "Der glatte ockergelbe Beton ist ein flaches Senfgelb ohne jede Zeichnung; der untere und der obere Kasten sind einzelne Blöcke mit Scheiben in dunklen Rahmen, zurückgesetzt in geschnittenen Öffnungen, der mittlere für seine Loggia eine offene Röhre; der Hang ist gebranntorange gedruckt, damit die gelben Kästen hervortreten, dunkel an seinen Schnittflächen."),
        2: ("Against 1:50: the small windows lose their frames, two mullions instead of five in the valley glass, seven garden steps, one water glint instead of three, the board ruling and the rail posts are gone.", "Gegenüber 1:50: die kleinen Fenster verlieren ihre Rahmen, zwei statt fünf Pfosten im Talglas, sieben Gartenstufen, ein statt drei Wasserglanzlichter, Dielenraster und Geländerpfosten entfallen."),
        1: ("Against 1:100: frames merge into their panes, four garden steps.", "Gegenüber 1:100: Rahmen gehen in den Scheiben auf, vier Gartenstufen."),
        0: ("Against 1:200: the garden stair is a ramp, the veranda one dark plate, the pipe runs free without its glass.", "Gegenüber 1:200: die Gartentreppe ist eine Rampe, die Veranda eine dunkle Platte, das Rohr läuft frei ohne sein Glas."),
    }[L]
    omitted = {
        3: ("The furnished interior (behind every opening lies an empty room that ends on a burnt-orange, lamp-lit heart), layers of the walls, sills, joists of the veranda, gravel strip, brackets of the handrail, footings.", "Der möblierte Innenraum (hinter jeder Öffnung liegt ein leerer Raum, der auf einem gebranntorangen, erleuchteten Kern endet), Wandschichten, Fensterbänke, Balken der Veranda, Kiesstreifen, Konsolen des Handlaufs, Fundamente."),
        2: ("As 1:50.", "Wie 1:50."),
        1: ("As 1:100, and the window of the lower bathroom, the guard of the kitchen terrace, the mullions, the pool rim, the veranda step, all glints.", "Wie 1:100, dazu das Fenster des unteren Bades, die Brüstung der Küchenterrasse, die Pfosten, der Beckenrand, die Verandastufe, alle Glanzlichter."),
        0: ("As 1:200, and the glass guards of the roof terraces, all north windows, the shower window, the entrance column, the garden door and laundry window, the heat pump, the kerb, the shadow under the bottom box.", "Wie 1:200, dazu die Glasbrüstungen der Dachterrassen, alle Nordfenster, das Duschfenster, die Eingangsstütze, Gartentür und Waschküchenfenster, die Wärmepumpe, der Randstein, der Schatten unter dem unteren Kasten."),
    }[L]
    d = decisions(
        (f"Retro {en}: three smooth ochre-yellow boxes stacked like books on a burnt-orange slope, each turned 15 degrees against the one below, open glass at their ends and a few small windows in their long walls, each placed for its room, cream roof terraces, the larch veranda cut on the skew beside the pool, and one petrol pipe that guards the terrace edge and rises in one bend to the underside of the top box.", f"Retro-{de}: drei glatte ockergelbe Kästen wie Bücher auf einem gebranntorangen Hang gestapelt, jeder um 15 Grad gegen den unteren gedreht, offenes Glas an ihren Enden und wenige kleine Fenster in ihren Längswänden, jedes für seinen Raum gesetzt, cremefarbene Dachterrassen, die schräg geschnittene Lärchenveranda neben dem Becken und ein petrolfarbenes Rohr, das den Terrassenrand sichert und in einem Bogen zur Unterseite des oberen Kastens aufsteigt."),
        proportions, simplified, omitted)
    h.write(d, d, NOTES if s == 50 else None)


if __name__ == "__main__":
    for s in [int(a) for a in sys.argv[1:]] or (50, 100, 200, 500):
        build(s)
