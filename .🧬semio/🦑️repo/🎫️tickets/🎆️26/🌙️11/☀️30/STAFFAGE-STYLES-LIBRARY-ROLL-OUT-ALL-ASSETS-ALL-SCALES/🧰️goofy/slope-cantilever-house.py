"""👖 A cocoa box in wide cream corduroy under a sunflower lid shoots 10 m out of a green hill, propped by one cherry hose that rises plumb from its footing and bends in a quarter ellipse to the tip, with a swing and an infinity pool."""
import math
import sys
from house_kit import House, soft

BRIDGE_WEST, BRIDGE_EAST, UPHILL = ("z", -3.0, -1), ("z", 3.0, 1), ("x", -8.0, -1)
TERRACE, GABLE, TIP = ("x", 0.0, 1), ("z", 12.0, 1), ("x", 10.0, 1)

# upright ribs between irregular planks, per wall and scale: (middle along the wall, width); typed so that every window stands between two ribs
RIBS = {
    50: dict(west=((-7.62, 0.36), (-6.35, 0.5), (-5.72, 0.3), (-5.15, 0.46), (-3.8, 0.52), (-2.35, 0.42), (-1.7, 0.3), (-1.15, 0.44), (-0.45, 0.34), (0.45, 0.44), (0.98, 0.26), (2.2, 0.48), (2.85, 0.3), (3.5, 0.5), (5.05, 0.5), (5.72, 0.34), (7.4, 0.5), (8.05, 0.3), (9.52, 0.34)),
             east=((-7.45, 0.46), (-6.75, 0.3), (-6.2, 0.4), (-4.05, 0.5), (-3.35, 0.32), (-1.05, 0.44), (-0.42, 0.28), (0.5, 0.46), (1.1, 0.28), (1.72, 0.44), (3.05, 0.5), (3.6, 0.26), (5.1, 0.46), (5.75, 0.32), (7.4, 0.48), (8.05, 0.3), (9.52, 0.34)),
             uphill=((-2.45, 0.46), (-0.55, 0.42), (0.1, 0.3), (0.75, 0.5), (1.5, 0.34), (2.3, 0.46)), base=((-2.62, 0.3), (-2.05, 0.46), (-1.5, 0.28), (1.75, 0.44), (2.35, 0.3)), bar=((7.0, 0.32), (11.58, 0.4)), gable=((-7.4, 0.4), (-6.6, 0.5), (-5.8, 0.3), (-5.0, 0.48), (-4.1, 0.4), (-0.5, 0.42))),
    100: dict(west=((-7.62, 0.4), (-6.1, 0.62), (-5.2, 0.42), (-3.8, 0.56), (-2.2, 0.62), (-1.2, 0.46), (0.55, 0.6), (2.45, 0.62), (3.4, 0.46), (5.45, 0.62), (7.7, 0.62), (9.52, 0.4)),
              east=((-7.3, 0.6), (-6.3, 0.42), (-3.7, 0.6), (-0.8, 0.6), (0.85, 0.62), (3.3, 0.6), (5.45, 0.62), (7.7, 0.62), (9.52, 0.4)),
              uphill=((-2.45, 0.5), (-0.2, 0.6), (1.0, 0.46), (2.25, 0.6)), base=((-2.3, 0.56), (2.1, 0.56)), bar=(), gable=((-7.2, 0.56), (-5.6, 0.62), (-4.2, 0.46))),
    200: dict(west=((-6.0, 0.8), (-3.8, 0.62), (-1.6, 0.8), (0.45, 0.62), (2.9, 0.8), (5.45, 0.7), (7.7, 0.62)), east=((-7.0, 0.8), (-3.7, 0.62), (0.7, 0.8), (3.2, 0.7), (5.45, 0.7), (7.7, 0.62)), uphill=((0.6, 0.8),), base=(), bar=(), gable=()),
    500: dict(west=((-5.2, 1.3), (-2.4, 1.3), (0.9, 1.3), (6.2, 1.2)), east=((-3.7, 0.8), (2.5, 1.3), (6.2, 1.2)), uphill=(), base=(), bar=(), gable=()),
}


def build(scale):
    k = House("slope-cantilever-house", scale)
    k.inner, k.boards = ("ink", "drywall"), ("shade", "screed")
    P, bar, blob, pane, pick = k.pillow, k.bar, k.blob, k.pane, k.pick
    rich, toy, mid, far = scale == 50, scale <= 100, scale <= 200, scale == 500

    # the hill: 25 % slope falling ahead, cut by the entrance terrace
    k.hill("soil", "site", "shade", "soil", [(-11, -3.85, 2.95), (-8, -3.85, 2.3), (-0.3, -3.85, 0.4), (0.3, -3.85, -0.4), (5.8, -3.85, -0.4), (6.4, -3.85, -1.3), (14, -3.85, -3.2)], (-7, 15.6), e=26)
    k.hill("hill-lawn", "site", "grass", "lawn", [(-11, 2.75, 3.5), (-8, 2.0, 2.75), (-0.3, 0.0, 0.8), (0.3, -0.6, 0.0)], (-7, 15.6), e=26)
    k.hill("lawn", "site", "grass", "lawn", [(0.3, -0.6, 0.0), (5.8, -0.6, 0.0), (6.4, -1.4, -0.75), (14, -3.5, -2.75)], (-7, 15.6), e=26)
    k.back = {"f": ("soil", "hill-lawn")}
    k.sunk = ("pool-water", "pool-shell")
    P("terrace", "site", "cream", "paving", (0.1, 2.6), (-0.2, 0.12), (-3, 12), e=12, ends=(0, 0), role="ground")
    P("pool-deck", "site", "cream", "paving", (2.3, 6.0), (-0.2, 0.12), (3.0, 12), e=12, ends=(0, 0), role="ground")
    if toy:
        P("path", "site", "cream", "paving", (2.4, 3.6), (-0.2, 0.12), (-6.9, -2.8), ends=(0, 0), role="ground")
        P("sun-deck", "site", "cream", "paving", (0.3, 5.75), (-0.2, 0.12), (11.9, 13.75), ends=(0, 0), role="ground")
    if rich:
        P("garden-wall-west", "site", "cream", "concrete", (-0.05, 0.4), (0, 0.95), (-5.6, -3), role="ground")
        P("garden-wall-east", "site", "cream", "concrete", (-0.05, 0.4), (0, 0.95), (12, 14.6), role="ground")
        P("steps-path", "site", "cream", "paving", (3.5, 6.0), (-0.2, 0.12), (-5.0, -3.8), ends=(0, 0), role="ground")
        P("lower-path", "site", "cream", "paving", (9.5, 10.55), (-1.95, -1.68), (-3.8, 4.0), ends=(0, 0), role="ground")
        P("lower-seat", "site", "cream", "paving", (9.0, 11.05), (-1.95, -1.68), (4.0, 7.0), ends=(0, 0), role="ground")
        P("swing-bed", "site", "cream", "gravel", (3.6, 5.7), (-0.2, 0.12), (-1.6, 1.6), role="ground")
        for n, (x, y) in enumerate((((5.9, 6.95), (-1.3, -0.4)), ((6.8, 7.83), (-1.5, -0.83)), ((7.68, 8.71), (-1.75, -1.25)), ((8.56, 10.55), (-2.3, -1.68)))):
            P(f"garden-step-{n + 1}", "site", "cream", "concrete", x, y, (-5.0, -3.8), role="ground")

    # infinity pool at the terrace edge
    if mid:
        P("pool-shell", "site", "cream", "concrete", (2.45, 6.1), (-1.67, 0.04), (3.7, 11.3))
    P("pool-water", "pool-water", "sky", "water", (2.75, 5.9), (-1.3, 0.16), (4.0, 11.0), e=10, soft=0.3, ends=(1, 0), role="ground")
    if rich:
        P("pool-gutter", "site", "cream", "concrete", (5.9, 6.75), (-1.3, -0.6), (3.75, 11.25))

    # living bar across the hill, the dug-in base of the box, and the box: 8 m back span, 10 m in the air, all in one cocoa skin
    lo, hi = 2.9, 6.55
    k.wedge("bar", "house", "shade", "skin", soft([(2.6, -8, 0, -0.25, 3.6), (12, -8, 0, -0.25, 3.6)], 0.45, start=False), e=9)
    P("base", "house", "shade", "skin", (-8, 0), (-3.35, 3.0), (-3, 3), e=9)
    k.prism("box", "house", "shade", "skin", soft([(-8, lo, hi, -3, 3), (0, lo, hi, -3, 3)], 0.45, end=False), e=9)
    if toy:
        k.prism("nose", "cantilever", "shade", "skin", [(0, lo + 0.05, hi - 0.05, -2.8, 2.8), (7.45, lo + 0.05, hi - 0.05, -2.8, 2.8)], e=9)
        P("bridge-wall-west", "cantilever", "shade", "skin", (0, 10), (lo, hi), (-3, -2.6), along="x", ends=(0, 1), e=6)
        P("bridge-wall-east", "cantilever", "shade", "skin", (0, 10), (lo, hi), (2.6, 3), along="x", ends=(0, 1), e=6)
        P("loggia-floor", "cantilever", "shade", "skin", (7.35, 10), (lo, 3.36), (-2.95, 2.95), along="x", ends=(0, 1), e=6)
        P("loggia-head", "cantilever", "shade", "skin", (7.35, 10), (6.05, hi), (-2.95, 2.95), along="x", ends=(0, 1), e=6)
    else:
        k.prism("nose", "cantilever", "shade", "skin", soft([(0, lo, hi, -3, 3), (10, lo, hi, -3, 3)], 0.45, start=False), e=9)

    # sunflower lids with a cream gravel filling
    top = pick(6.9, 6.9, 6.95, 7.05)
    k.wedge("bar-rim", "house", "sunflower", "aluminium", soft([(2.9, -8.2, 0.2, 3.35, pick(3.85, 3.85, 3.9, 4.0)), (12.2, -8.2, 0.2, 3.35, pick(3.85, 3.85, 3.9, 4.0))], 0.3, start=False), e=8)
    k.prism("box-rim", "house", "sunflower", "aluminium", soft([(-8.2, 6.35, top, -3.2, 3.2), (0, 6.35, top, -3.2, 3.2)], 0.3, end=False), e=8)
    k.prism("nose-rim", "cantilever", "sunflower", "aluminium", soft([(0, 6.35, top, -3.2, 3.2), (10.2, 6.35, top, -3.2, 3.2)], 0.3, start=False), e=8)
    if mid:
        k.wedge("bar-roof", "house", "cream", "roof-gravel", soft([(2.95, -7.65, -0.35, 3.45, 3.95), (11.65, -7.65, -0.35, 3.45, 3.95)], 0.3, start=False), e=8)
        k.prism("box-roof", "house", "cream", "roof-gravel", soft([(-7.65, 6.45, top + 0.08, -2.65, 2.65), (0, 6.45, top + 0.08, -2.65, 2.65)], 0.3, end=False), e=8)
        k.prism("nose-roof", "cantilever", "cream", "roof-gravel", soft([(0, 6.45, top + 0.08, -2.65, 2.65), (9.65, 6.45, top + 0.08, -2.65, 2.65)], 0.3, start=False), e=8)
        P("rooflight", "house", "sky", "glass", (-6.2, -4.7), (3.8, pick(4.12, 4.12, 4.2, 4.2)), (3.9, 6.5), e=6, role="glazing")

    # the corduroy: upright cream ribs, in the west and on the gable down into the hill
    ribs = RIBS[scale]
    hill = lambda x: min(2.0, max(0.05, -0.25 * x)) - 0.05
    for side, face in (("west", BRIDGE_WEST), ("east", BRIDGE_EAST)):
        for j, (x, w) in enumerate(ribs[side]):
            low = 3.05 if x > 0 else hill(x) if side == "west" else 3.8
            k.rib("rib-%s-%d" % (side, j), "cantilever" if x > 0 else "house", "cream", "skin", face, "y", (x - w / 2, x + w / 2), (low, 6.42))
    for j, (z, w) in enumerate(ribs["uphill"]):
        k.rib("rib-uphill-%d" % j, "house", "cream", "skin", UPHILL, "y", (z - w / 2, z + w / 2), (2.4, 6.42))
    for j, (z, w) in enumerate(ribs["base"]):
        k.rib("rib-base-%d" % j, "house", "cream", "skin", TERRACE, "y", (z - w / 2, z + w / 2), (0.1, 2.85))
    for j, (z, w) in enumerate(ribs["bar"]):
        k.rib("rib-bar-%d" % j, "house", "cream", "skin", TERRACE, "y", (z - w / 2, z + w / 2), (0.1, 3.4))
    for j, (x, w) in enumerate(ribs["gable"]):
        k.rib("rib-gable-%d" % j, "house", "cream", "skin", GABLE, "y", (x - w / 2, x + w / 2), (hill(x), 3.4))

    # windows of the bridge walls: bath, corridor, bedside, armchair and lounger, each at its place
    g, out = pick(0.03, 0.06, 0.15, 0.3), pick(0.12, 0.14, 0.18, 0.28)
    for side, face, row in (("west", BRIDGE_WEST, (("bath", -7.2, -6.8, 4.75, 5.15, 200), ("corridor-1", -4.75, -4.35, 4.55, 5.15, 200), ("corridor-2", -3.25, -2.85, 4.55, 5.15, 100), ("corridor-3", 1.35, 1.75, 4.75, 5.15, 200), ("bed", 4.15, 4.55, 4.75, 5.15, 500), ("armchair", 6.3, 6.9, 4.15, 4.75, 200), ("lounger", 8.5, 9.1, 4.15, 4.75, 500))),
                            ("east", BRIDGE_EAST, (("child-1", -5.8, -4.6, 4.25, 5.45, 500), ("child-2", -2.8, -1.6, 4.25, 5.45, 500), ("bath", 2.2, 2.6, 4.75, 5.15, 100), ("bed", 4.0, 4.6, 4.25, 4.65, 500), ("armchair", 6.3, 6.9, 4.15, 4.75, 200), ("lounger", 8.5, 9.1, 4.15, 4.75, 500)))):
        for name, a, b, y0, y1, last in row:
            if scale <= last:
                d = 0.0 if "child" in name else g
                pane("window-%s-%s" % (name, side), "cantilever" if a > 0 else "house", face, (a - d, b + d), (y0 - d, y1 + d), proud=out, sunk=0.55 if toy and name == "lounger" else 0.14, e=4)
    if mid:
        pane("window-bath-uphill", "house", UPHILL, (-1.95, -1.05), (4.7, 5.8))
        pane("window-living-east", "house", GABLE, (-3.4, -1.0), (1.5, 2.6))

    # fully glazed front behind the loggia: two fixed panes, two sliding leaves, a glass plate before the lounger
    t, h = pick(0.12, 0.13, 0.16, 0.22), 1.35
    if toy:
        P("front-glass-west", "cantilever", "sky", "glass", (7.42, 7.64), (3.36, 6.05), (-2.6, -1.3), along="x", role="glazing")
        P("front-glass-east", "cantilever", "sky", "glass", (7.42, 7.64), (3.36, 6.05), (1.3, 2.6), along="x", role="glazing")
        k.wedge("roof-guard-north", "house", "sky", "safety-glass", soft([(3.3, -8.02, -7.86, 3.8, 4.4), (11.9, -8.02, -7.86, 3.8, 4.4)], 0.12), e=6, role="glazing")
        P("loggia-railing", "cantilever", "sky", "safety-glass", (9.7, 9.9), (3.36, 4.45), (-2.58, 2.58), along="x", e=6, role="glazing")
        k.void("room-loggia", "cantilever", "f", (7.45, -1.3), (7.45, 1.3), (3.38, 6.0))
        k.own_pillow("glazing-panel-east", "glazing-panel-east", "sky", "glass", [(0.04, h, h - 0.15, t * 0.6), (0.2, h, h, t), (1.12, h, h, t), (1.28, h, h - 0.15, t * 0.6)], e=4, role="glazing")
        k.own_pillow("glazing-panel-west", "glazing-panel-west", "sky", "glass", [(-1.28, h, h - 0.15, t * 0.6), (-1.12, h, h, t), (-0.2, h, h, t), (-0.04, h, h - 0.15, t * 0.6)], e=4, role="glazing")
    else:
        wide = 2.5 if far else 1.33
        if not far:
            pane("front-glass-west", "cantilever", TIP, (-2.55, -1.32), (3.5, 6.0))
            pane("front-glass-east", "cantilever", TIP, (1.32, 2.55), (3.5, 6.0))
        pane("glazing-panel-east", "glazing-panel-east", TIP, (0.02, wide), (3.5, 6.0))
        pane("glazing-panel-west", "glazing-panel-west", TIP, (-wide, -0.02), (3.5, 6.0))
    if rich:
        P("lounger", "cantilever", "cherry", "oak", (7.95, 9.5), (3.3, 3.75), (-1.9, -0.9), e=4)

    # terrace front: dining and living glass of the bar, light and door of the entrance under the box
    if mid:
        pane("glass-dining", "house", TERRACE, (3.25, 6.8), (0.15, 2.6))
        pane("glass-living", "house", TERRACE, (7.2, 11.2), (0.15, 2.6))
        pane("door", "house", TERRACE, (0.2, 1.35), (0.15, 2.6), "cherry", "oak", role="body")
    if toy:
        pane("glass-hall", "house", TERRACE, (-1.2, 0.1), (0.15, 2.6))

    # rooms: every wall is a shell with real openings round a dark room
    west, east, all_ = (-7, -2.62), (11.62, 15.6), (-7, 15.6)
    if mid:
        k.dig("soil", ("valley", [(0.3, -3.85, -0.4), (5.8, -3.85, -0.4), (6.4, -3.85, -1.3), (14, -3.85, -3.2)], all_), ("", [(-11, -3.85, 2.95), (-7.62, -3.85, 2.206)], all_), *((name, [(-7.62, -3.85, 2.206), (-0.3, -3.85, 0.4), (0.3, -3.85, -0.4)], zs) for name, zs in (("west", west), ("east", east))))
        k.dig("hill-lawn", ("", [(-11, 2.75, 3.5), (-8, 2.0, 2.75), (-7.62, 1.901, 2.654)], all_), *((name, [(-7.62, 1.901, 2.654), (-0.3, 0.0, 0.8), (0.3, -0.6, 0.0)], zs) for name, zs in (("west", west), ("east", east))))
    k.hollow("bar", (-8, 0), (3, 12), (-0.25, 3.6), seams="s", floor=0.12)
    k.hollow("base", (-8, 0), (-3, 3), (-3.35, 3.0), seams="n", floor=0.12, ceiling=2.7)
    k.hollow("box", (-8, 0), (-3, 3), (lo, hi), seams="e", floor=3.36)
    if toy:
        k.hollow("nose", (0, 7.45), (-3, 3), (lo, hi), seams="w", glazed="e", plates="sn", floor=3.36, soffit=True)
        k.plate("bridge-wall-west", (0, -3), (10, -3), (lo, hi))
        k.plate("bridge-wall-east", (10, 3), (0, 3), (lo, hi))
    else:
        k.hollow("nose", (0, 10), (-3, 3), (lo, hi), seams="w", floor=3.36, soffit=True)

    # the swing under the soffit over the lawn of the forecourt
    rope = pick(0.03, 0.035, 0.045, 0.07)
    k.own_bar("swing-rope-a", "swing-seat", "ink", "rope", (0.0, 0.0, 0.0 if far else 0.22), (2.38, 0.0, 0.0 if far else 0.22), rope)
    if not far:
        k.own_bar("swing-rope-b", "swing-seat", "ink", "rope", (0.0, 0.0, -0.22), (2.38, 0.0, -0.22), rope)
    a, w = pick(0.1, 0.11, 0.14, 0.2), pick(0.34, 0.36, 0.4, 0.5)
    k.own_pillow("swing-seat", "swing-seat", "sunflower", "oak", [(2.42 - a, 0, 0.36 * w, w * 0.85), (2.42 - 0.5 * a, 0, 0.6 * w, w), (2.42 + 0.5 * a, 0, 0.6 * w, w), (2.42 + a, 0, 0.36 * w, w * 0.85)])

    # the one signal-red pipe: plumb out of the slope, one quarter of an ellipse up to the soffit at the tip
    r = pick(0.2, 0.23, 0.28, 0.38)
    y1, y2, n = -2.4, 2.92 - r, 12
    k.pipe("pipe", "pipe", "cherry", "red-steel", [(8.9 + 3.9 * math.cos(math.pi / 2 * j / n), y1 + (y2 - y1) * math.sin(math.pi / 2 * j / n), -1.8) for j in range(n + 1)], r, steps=1, near={"f": 8})
    if toy:
        P("pipe-footing", "site", "cream", "concrete", (12.25, 13.35), (-3.3, -2.28), (-2.35, -1.25), role="ground")
    if rich:
        x, rank = k.on(TERRACE)
        blob("door-knob", "house", "sunflower", "steel", (x, 1.35, 0.42), (0.08, 0.09, 0.09), near=rank)
        for j, z in enumerate((7.7, 3.8)):
            bar("glint-%d" % j, "house", "cream", "glass", (x, 1.5, z), (x, 2.1, z + 0.4), 0.07, role="glazing", near=rank)

    mm = lambda *v: round(2000 * pick(*v))
    k.publish(
        ("A cocoa box in wide cream corduroy under a fat sunflower lid lies on a living bar dug into a green hill and shoots 10 m out over the slope; its few small windows sit where somebody bathes, sleeps or lounges, one cherry hose rises plumb from the slope and bends in a quarter ellipse under the tip, a swing hangs before the entrance and a pool brims over at the terrace edge.", "Eine kakaobraune Kiste in breitem cremefarbenem Cord unter dickem sonnenblumengelbem Deckel liegt auf einem in den grünen Hang gegrabenen Wohnriegel und schiesst 10 m über den Hang hinaus; ihre wenigen kleinen Fenster sitzen, wo jemand badet, schläft oder liegt, ein kirschroter Schlauch steigt lotrecht aus dem Hang und biegt als Viertelellipse unter die Spitze, eine Schaukel hängt vor dem Eingang und ein Becken läuft an der Terrassenkante über."),
        ("Every mass is a soap bar with soft corners; the ribs are swollen to fat corduroy of up to %d mm, the pipe to %d mm; the hill is one green skin on a cocoa body." % (pick(520, 620, 800, 1300), mm(0.2, 0.23, 0.28, 0.38)), "Jede Masse ist ein Seifenstück mit weichen Ecken; die Rippen sind zu dickem Cord bis %d mm geschwollen, das Rohr auf %d mm; der Hang ist eine grüne Haut auf kakaobraunem Körper." % (pick(520, 620, 800, 1300), mm(0.2, 0.23, 0.28, 0.38))),
        [("The concrete skins and their EPS core are one bar per volume; the fine ribs between irregular planks are few fat ribs of uneven width that stop beside every window; the loggia is a floor, a head, two bridge walls, two fixed panes, two sliding leaves and a glass plate.", "Die Betonschalen und ihr EPS-Kern sind ein Riegel je Volumen; die feinen Rippen zwischen unregelmässigen Brettern sind wenige dicke Rippen ungleicher Breite, die neben jedem Fenster enden; die Loggia ist ein Boden, ein Sturz, zwei Wandscheiben, zwei feste Scheiben, zwei Schiebeflügel und eine Glasplatte."),
         ("About two thirds of the ribs, each fatter; the garden stair is dropped.", "Etwa zwei Drittel der Rippen, jede dicker; die Gartentreppe entfällt."),
         ("Seven ribs per bridge wall at most; the nose is one bar with the four panes at its tip.", "Höchstens sieben Rippen je Wandscheibe; die Nase ist ein Riegel mit den vier Scheiben an der Spitze."),
         ("Four broad stripes and two windows per bridge wall; the two sliding leaves are the whole glass front; the pool is its water; the swing hangs on one rope.", "Vier breite Streifen und zwei Fenster je Wandscheibe; die zwei Schiebeflügel sind die ganze Glasfront; das Becken ist sein Wasser; die Schaukel hängt an einem Seil.")],
        [("Frames, cellar, stairs, partitions, furniture except one lounger.", "Rahmen, Keller, Treppen, Trennwände, Möbel bis auf eine Liege."),
         ("Glints, lounger, garden walls, garden steps and their paths, pool gutter.", "Glanzlichter, Liege, Gartenmauern, Gartentreppe mit ihren Wegen, Überlaufrinne."),
         ("Path, sun deck, entrance light, loggia parts, roof guard, ribs of base and gable.", "Weg, Sonnendeck, Eingangslicht, Loggiateile, Dachbrüstung, Rippen von Sockel und Giebel."),
         ("Pool shell, fixed panes, glazing and rooflight of the living bar, gravel fields, the windows of corridor and bath.", "Beckenschale, feste Scheiben, Verglasung und Oberlicht des Wohnriegels, Kiesfelder, die Fenster von Flur und Bad.")])


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
