"""🍄 A cherry wedge with fat cream roundels like a toadstool sticks its askew nose 8 m over a street corner and wears a grass-green football pitch under seven sky-blue hoops."""
import math
import sys
from house_kit import House, soft

NORTH, SOUTH, EAST = ("z", -7.6, -1), ("z", 7.6, 1), ("x", 5.0, -1)
SLANT = 105.0  # the plot corner turns the west fronts by 15 degrees

# windows: (name, from, to, sill, head, coarsest scale that draws it), each one for a bed, a bath, a stair, a desk or a seat
WINDOWS = dict(
    north=(("child-1", 3.1, 3.7, 4.34, 4.94, 500), ("bath", 8.3, 9.7, 4.34, 5.6, 500), ("laundry", 12.7, 13.3, 4.34, 4.94, 100), ("wc-upper", 13.9, 14.5, 5.0, 5.6, 200), ("play", 17.1, 18.5, 4.34, 5.6, 500), ("terrace", 22.7, 23.3, 5.0, 5.6, 500),
           ("shower", 9.5, 10.9, 1.7, 2.3, 200), ("wc", 13.9, 14.5, 1.7, 2.3, 100), ("office", 17.1, 18.5, 1.1, 2.3, 200)),
    south=(("loggia-east", 0.62, 1.22, 4.34, 4.94, 100), ("child-3", 3.0, 3.6, 4.34, 4.94, 500), ("corridor", 7.0, 7.6, 4.34, 4.94, 200), ("void", 9.8, 12.0, 3.68, 5.6, 500), ("master-bath", 14.5, 15.3, 4.34, 5.6, 200), ("master", 19.0, 19.6, 4.34, 4.94, 500), ("loggia-master", 22.2, 22.8, 4.34, 4.94, 200)))

# the field of roundels: radius, step along the wall, rows (height, shift) of the upper storey, rows of the ground storey
DOTS = {50: (0.5, 1.9, ((3.42, 0.0), (4.62, 0.95), (5.82, 0.0), (7.02, 0.95)), ((0.85, 0.95), (2.1, 0.0))), 100: (0.68, 2.9, ((3.6, 0.0), (5.3, 1.45), (6.95, 0.0)), ((1.5, 1.45),)),
        200: (0.88, 4.6, ((4.0, 0.0), (6.6, 2.3)), ()), 500: (1.35, 7.4, ((4.5, 0.0), (6.1, 3.7)), ())}


def build(scale):
    k = House("corner-football-house", scale)
    k.inner, k.boards = ("ink", "partition"), ("shade", "screed")
    P, bar, blob, pane, pick = k.pillow, k.bar, k.blob, k.pane, k.pick
    rich, toy, mid, far = scale == 50, scale <= 100, scale <= 200, scale == 500
    nose, glass, front = (lambda z: 26.364 - 0.2679 * z), (lambda z: 23.163 - 0.2679 * z), (lambda z: 18.364 - 0.2679 * z)

    def askew(id, bone, sw, mat, x0, s0, s1, y0, y1, w0, w1, e=5, role="glazing", host=None):
        """One plate on a front that follows the street corner (`s` along the front from the left axis, `w` inwards), painted in the front view right after the mass `host` it stands on. Without `w0`, `w1` it is a leaf in a real opening of that front."""
        if w0 is None:
            p, q, r = (k.spot((x0, 0.0), SLANT, s_, w_)[::2] for s_, w_ in ((s0, 0), (s1, 0), (s0, -1)))
            k.leaves.append((id, bone, sw, mat, role, p, q, (r[0] - p[0], r[1] - p[1]), (y0, y1)))
            w0, w1 = k.reveal + k.leaf, k.reveal + 2 * k.leaf
            k.part = "drawn"
        k.turned(id, bone, sw, mat, (x0, 0.0), SLANT, soft([(s0, y0, y1, w0, w1), (s1, y0, y1, w0, w1)], 0.14), e=e, role=role)
        k.part = "both"
        if host:
            k.near[id] = {"f": k.box[host][1][0] - k.box[id][1][0] + 0.05}

    out = pick(0.12, 0.14, 0.18, 0.28)

    # the corner plot between two streets
    k.wedge("soil", "site", "shade", "soil", soft([(-15.6, -6, 40.1, -2.15, -0.4), (18.6, -6, 30.95, -2.15, -0.4)], 0.3), None, e=26, role="ground")
    k.wedge("street", "site", "ink", "asphalt", soft([(-15.6, -6, 40.1, -0.65, -0.13), (18.6, -6, 30.95, -0.65, -0.13)], 0.25), None, e=20, role="ground")
    k.wedge("lawn", "site", "grass", "lawn", soft([(-11.95, -6, 35.4, -0.5, 0), (18.6, -6, 27.2, -0.5, 0)], 0.25), None, e=20, role="ground")
    if mid:
        k.wedge("forecourt", "site", "cream", "gravel", soft([(-7.6, 20.0, 34.1, -0.3, 0.05), (0.1, 18.0, 32.05, -0.3, 0.05)], 0.17), None, e=10, role="ground")
        P("pool-terrace", "site", "cream", "paving", (0, 16.33), (-0.3, 0.05), (7.3, 13.9), e=10, role="ground")
        P("swing-field", "site", "cherry", "epdm", (20.8, 25.2), (-0.3, 0.06), (2.3, 6.2), e=7, role="ground")
    if toy:
        P("covered-terrace", "site", "cream", "paving", (0, 5.2), (-0.3, 0.05), (-7.6, 7.6), e=10, role="ground")
    P("pool-shell", "site", "cream", "concrete", (8.4, 13.2), (-1.45, 0.12), (9.7, 12.9), e=8)
    k.bury("pool-shell")
    P("pool-water", "pool-water", "sky", "water", (8.8, 12.8), (-0.6, 0.18), (10.1, 12.5), e=8, role="ground")

    # ground storey with its askew entrance front
    k.wedge("ground-floor", "house", "cherry", "skin", soft([(-7.6, 5, front(-7.6), 0, 3.0), (7.6, 5, front(7.6), 0, 3.0)], 0.2), e=14)

    # upper storey: two long bridge walls that rise as parapets, between them the core, the slabs and at both ends a loggia
    if toy:
        k.wedge("upper-core-north", "house", "cherry", "skin", [(-7.3, 2.05, 19.55, 2.9, 6.6), (0.1, 2.05, 19.55, 2.9, 6.6)], e=12)
        k.wedge("upper-core-south", "house", "cherry", "skin", [(-0.1, 2.05, glass(0) - 0.05, 2.9, 6.6), (7.3, 2.05, glass(7.3) - 0.05, 2.9, 6.6)], e=12)
        k.wedge("floor-slab", "house", "cherry", "skin", [(-7.35, 0.05, nose(-7.35), 2.76, 3.4), (7.35, 0.05, nose(7.35), 2.76, 3.4)], e=10)
        k.wedge("roof-slab", "house", "cherry", "skin", [(-7.35, 0.05, nose(-7.35), 6.18, 6.85), (7.35, 0.05, nose(7.35), 6.18, 6.85)], e=10)
        P("spine-fin", "west-cantilever", "cherry", "skin", (19.4, 26.15), (3.2, 6.3), (-0.2, 0.18), along="x", ends=(0, 1), e=6)
    else:
        k.wedge("upper-core", "house", "cherry", "skin", [(-7.4, 0.02, nose(-7.4), 2.76, 6.85), (7.4, 0.02, nose(7.4), 2.76, 6.85)], e=12)
    P("bridge-wall-north", "house", "cherry", "skin", (0, 28.4), (2.72, 7.8), (-7.6, -7.12), along="x", e=8, soft=0.15)
    P("bridge-wall-south", "house", "cherry", "skin", (0, 24.34), (2.72, 7.8), (7.12, 7.6), along="x", e=8, soft=0.15)
    P("parapet-east", "house", "cherry", "skin", (0, 0.45), (6.1, 7.8), (-7.4, 7.4), along="z", ends=(0, 0), e=8)

    # fat cream copings; along the nose only a low lip, so that the pitch looks over the street
    lip = pick(8.0, 8.02, 8.08, 8.2)
    P("coping-north", "house", "cream", "aluminium", (-0.15, 28.55), (7.68, lip), (-7.75, -6.98), along="x", e=6, soft=0.15)
    P("coping-south", "house", "cream", "aluminium", (-0.15, 24.5), (7.68, lip), (6.98, 7.75), along="x", e=6, soft=0.15)
    P("coping-east", "house", "cream", "aluminium", (-0.15, 0.6), (7.68, lip), (-7.3, 7.3), along="z", ends=(0, 0), e=6)
    askew("coping-nose", "house", "cream", "aluminium", nose(0), -7.45, 7.45, 6.72, 7.02, -0.1, 0.42, e=6, role="body")

    # the pitch: turf with cream lines and two cream goals
    y = 6.98
    k.wedge("turf", "house", "grass", "roof-turf", [(-7.05, 0.5, nose(-7.05) - 0.45, 6.6, y), (7.05, 0.5, nose(7.05) - 0.45, 6.6, y)], e=14)
    w = pick(0.055, 0.08, 0.13, 0.2)
    if mid:
        for name, a, b in (("north", (1.3, -6.0), (21.3, -6.0)), ("south", (1.3, 6.0), (21.3, 6.0)), ("east", (1.3, -6.0), (1.3, 6.0)), ("west", (21.3, -6.0), (21.3, 6.0))):
            bar("pitch-line-" + name, "house", "cream", "line-paint", (a[0], y, a[1]), (b[0], y, b[1]), w, role="detail")
    bar("pitch-line-half", "house", "cream", "line-paint", (11.3, y, -6.0), (11.3, y, 6.0), w, role="detail")
    if toy:
        k.pipe("pitch-line-circle", "house", "cream", "line-paint", [(11.3 + 1.9 * math.cos(math.pi * j / 12), y, 1.9 * math.sin(math.pi * j / 12)) for j in range(25)], w, steps=1, role="detail")
    if rich:
        for name, x0, x1 in (("east", 1.3, 4.3), ("west", 21.3, 18.3)):
            k.line("pitch-line-box-" + name, "house", "cream", "line-paint", [(x0, y, -3.0), (x1, y, -3.0), (x1, y, 3.0), (x0, y, 3.0)], 0.3, w, role="detail")
    g = pick(0.08, 0.1, 0.14, 0.2)
    for name, x, back in (("east", 1.3, 0.7), ("west", 21.3, 21.95)):
        k.line("goal-" + name, "house", "cream", "steel-white", [(x, y, -1.5), (x, 8.75, -1.5), (x, 8.75, 1.5), (x, y, 1.5)], 0.32, g)
        if rich:
            for side, z in (("north", -1.5), ("south", 1.5)):
                bar("goal-%s-stay-%s" % (name, side), "house", "cream", "steel-white", (x, 8.55, z), (back, y, z), 0.06)

    # seven equal turquoise hoops: half ellipses from parapet to parapet, ridge and two purlins, the net as ink cords
    r = pick(0.12, 0.15, 0.2, 0.3)
    crown, foot = 10.7, lip - 0.1
    rise = lambda z: foot + (crown - foot) * math.sqrt(max(0.0, 1 - (z / 7.36) ** 2))
    for j, x in enumerate(pick(tuple(0.25 + 3.7 * j for j in range(7)), tuple(0.25 + 3.7 * j for j in range(7)), (0.25, 5.8, 11.35, 16.9, 22.45), (0.25, 11.35, 22.45))):
        k.arch("hoop-%d" % j, "house", "sky", "steel-turquoise", (x, foot, 0.0), crown, 7.36, r)
    for j, z in enumerate(pick((0.0, -4.2, 4.2), (0.0, -4.2, 4.2), (0.0, -4.2, 4.2), (0.0,))):
        bar("purlin-%d" % j, "house", "sky", "steel-turquoise", (0.25, rise(z), z), (22.45, rise(z), z), pick(0.07, 0.09, 0.13, 0.2))
    if rich:
        for j, z in enumerate((-6.2, -2.1, 2.1, 6.2)):
            bar("net-cord-%d" % j, "house", "ink", "net", (0.25, rise(z), z), (22.45, rise(z), z), 0.035, role="texture")
        for end, x, low in (("east", 0.25, 7.9), ("west", 22.45, y)):
            for j, z in enumerate((-5.4, -2.7, 0.0, 2.7, 5.4)):
                bar("net-%s-upright-%d" % (end, j), "house", "ink", "net", (x, low, z), (x, rise(z), z), 0.035, role="texture")
            span = 7.36 * math.sqrt(1 - ((9.3 - foot) / (crown - foot)) ** 2)
            bar("net-%s-row" % end, "house", "ink", "net", (x, 9.3, -span), (x, 9.3, span), 0.035, role="texture")

    # the chosen windows of the long walls
    for side, face in (("north", NORTH), ("south", SOUTH)):
        for name, a, b, y0, y1, last in WINDOWS[side]:
            if scale <= last:
                h = pick(0.03, 0.06, 0.16, 0.34) if b - a < 0.7 else 0.0
                pane("window-%s-%s" % (name, side), "house", face, (a - h, b + h), (y0 - h, y1 + h), proud=out, sunk=0.6 if toy and ("loggia" in name or name == "terrace") else 0.14, e=4)
    pane("glass-dining-east", "house", SOUTH, (9.0, 10.35), (0.15, 2.6), proud=out)
    pane("glass-dining-west", "house", SOUTH, (11.45, 12.8), (0.15, 2.6), proud=out)
    pane("sliding-door", "sliding-door", SOUTH, (10.25, 11.55), (0.15, 2.6), proud=pick(0.24, 0.27, 0.34, 0.45), sunk=-0.03)
    if mid:
        pane("glass-kitchen", "house", SOUTH, (6.6, 8.0), (0.15, 2.6), proud=out)
        pane("glass-living", "house", SOUTH, (13.8, 15.2), (0.15, 2.6), proud=out)
        pane("glass-kitchen-east", "house", EAST, (4.9, 6.3), (0.15, 2.6), proud=out)
        pane("glass-sink-east", "house", EAST, (1.3, 3.5), (1.1, 2.6), proud=out)
    if toy:
        pane("garden-door", "house", EAST, (-2.5, -1.5), (0.15, 2.6), "sunflower", "door", role="body")
        pane("glass-guest-east", "house", EAST, (-5.5, -4.1), (1.1, 2.6))

    # the askew entrance front under the nose: sunflower door, hall, office, living room with a view to the swing
    askew("glass-living-west", "house", "sky", "glass", front(0), 2.05, 5.04, 0.15, 2.6, None, None, host="ground-floor")
    if mid:
        askew("door", "house", "sunflower", "timber", front(0), -1.85, -0.68, 0.12, 2.6, None, None, role="body", host="ground-floor")
        askew("glass-hall", "house", "sky", "glass", front(0), -3.95, -2.5, 0.15, 2.6, None, None, host="ground-floor")
        askew("glass-office", "house", "sky", "glass", front(0), -6.75, -5.35, 0.15, 2.6, None, None, host="ground-floor")

    # the open ends: loggia of the children in the east, corner terrace and loggia of the parents behind the askew glass plates
    if toy:
        for j, (z0, z1) in enumerate(((-7.1, -2.43), (-2.41, 2.41), (2.43, 7.1))):
            P("glass-child-%d" % (j + 1), "house", "sky", "glass", (1.9, 2.1), (3.4, 6.2), (z0, z1), along="x", role="glazing")
        P("loggia-railing-east", "east-overhang", "sky", "safety-glass", (0.08, 0.26), (3.4, 4.5), (-7.1, 7.1), along="x", e=10, role="glazing")
        P("glass-play", "house", "sky", "glass", (19.5, 19.7), (3.4, 6.2), (-7.1, -1.75), along="x", role="glazing")
        P("door-terrace", "house", "sunflower", "door", (19.5, 19.7), (3.4, 6.0), (-1.55, -0.45), along="x")
        askew("glass-master-fixed", "house", "sky", "glass", glass(0), 0.22, 3.75, 3.4, 6.2, -0.1, 0.12, host="upper-core-south")
        askew("glass-master-sliding", "house", "sky", "glass", glass(0), 3.77, 7.4, 3.4, 6.2, -0.1, 0.12, host="upper-core-south")
        askew("terrace-railing", "west-cantilever", "sky", "safety-glass", nose(0), -7.4, -0.12, 3.4, 4.5, 0.12, 0.3, e=8)
        askew("loggia-railing", "west-cantilever", "sky", "safety-glass", nose(0), 0.12, 7.4, 3.4, 4.5, 0.12, 0.3, e=8)
        askew("roof-railing", "house", "sky", "safety-glass", nose(0), -7.25, 7.25, 7.0, 7.85, 0.08, 0.24, e=8)
        k.prism("pitch-stair", "house", "cream", "concrete", soft([(21.7, 3.3, 3.75, -7.1, -6.2), (26.4, 5.95, 6.65, -7.1, -6.2)], 0.1), e=6)
    else:
        for j, (z0, z1) in enumerate(((-6.6, 0.02), (-0.02, 6.6))):
            pane("glass-child-%d" % (j + 1), "house", ("x", 0.0, -1), (z0, z1), (3.45, 6.15), e=6)
        askew("glass-terrace", "house", "sky", "glass", nose(0), -6.7, 0.02, 3.45, 6.15, None, None, host="upper-core")
        askew("glass-master", "house", "sky", "glass", nose(0), -0.02, 6.7, 3.45, 6.15, None, None, host="upper-core")
    if rich:
        k.line("stair-guard", "house", "sky", "steel-turquoise", [(26.6, y, -6.05), (26.6, 7.95, -6.05), (22.9, 7.95, -6.05), (22.9, y, -6.05)], 0.25, 0.07)
        P("master-lounger", "west-cantilever", "cream", "oak", (23.2, 24.6), (3.38, 3.85), (4.6, 5.5), e=4)
        for j, z in enumerate((10.3, 11.5)):
            P("lounger-%d" % j, "site", "sunflower", "timber", (5.8, 7.8), (0.03, 0.5), (z, z + 0.75), e=4)
        for j, x in enumerate((9.4, 10.6)):
            z = k.on(SOUTH, back=j == 0)[0]
            bar("glint-%d" % j, "sliding-door" if j else "house", "cream", "glass", (x, 1.5, z), (x + 0.4, 2.1, z), 0.07, role="glazing")
        blob("door-knob", "house", "cherry", "steel", k.spot((front(0), 0.0), SLANT, -1.62, k.reveal, 1.3), (0.08, 0.09, 0.09), near={"f": 1.8})

    # rooms: every wall is a shell with real openings round a dark room; the two bridge walls carry their own windows
    deep = 7.6
    k.hollow("ground-floor", corners=[(5, -deep), (front(-deep), -deep), (front(deep), deep), (5, deep)], ys=(0, 3.0), floor=0.12, ceiling=2.72)
    if toy:
        k.hollow("upper-core-north", (2.0, 19.6), (-deep, 0), (2.9, 6.6), seams="n", glazed="ew", plates="s", floor=3.41, ceiling=6.17)
        k.hollow("upper-core-south", corners=[(2.0, 0), (glass(0), 0), (glass(deep), deep), (2.0, deep)], ys=(2.9, 6.6), seams="s", glazed="ew", plates="n", floor=3.41, ceiling=6.17)
    else:
        k.hollow("upper-core", corners=[(0, -deep), (nose(-deep), -deep), (nose(deep), deep), (0, deep)], ys=(2.76, 6.85), plates="sn", floor=3.4, ceiling=6.2, soffit=True)
    k.plate("bridge-wall-north", (0, -deep), (28.4, -deep), (2.72, 7.8), thick=0.48)
    k.plate("bridge-wall-south", (24.34, deep), (0, deep), (2.72, 7.8), thick=0.48)

    # the roundels pressed into the skin: one staggered field round the house, whole figures only, none under an opening
    rd, step, upper, ground = DOTS[scale]
    low = [("glass-low", 6.6, 8.0, 0.0, 2.6), ("glass-low", 9.0, 12.8, 0.0, 2.6), ("glass-low", 13.8, 15.2, 0.0, 2.6)]
    fits = lambda s, h, row: all(math.hypot(max(a - s, 0, s - b), max(y0 - h, 0, h - y1)) > rd + 0.1 for _, a, b, y0, y1, *_ in row)
    for side, face, end in (("north", NORTH, 28.4), ("south", SOUTH, 24.34)):
        h = pick(0.03, 0.06, 0.16, 0.34)
        row = [(n_, a - (h if b - a < 0.7 else 0), b + (h if b - a < 0.7 else 0), y0 - h, y1 + h) for n_, a, b, y0, y1, last in WINDOWS[side] if scale <= last] + (low if side == "south" else [])
        n = 0
        for rows, x0, x1 in ((upper, 0.15, end - 0.15), (ground, 5.15, (20.2 if side == "north" else 16.2))):
            for at, shift in rows:
                x = x0 + rd + 0.15 + shift
                while x + rd < x1:
                    if fits(x, at, row):
                        n += 1
                        blob("roundel-%s-%d" % (side, n), "house", "cream", "skin", (x, at, face[1]), (rd, rd, pick(0.06, 0.08, 0.12, 0.2)))
                    x += step
    if toy:
        for j, z in enumerate(pick((0.2, -3.25, -6.6, 4.2), (0.1, -3.3), (), ())):
            blob("roundel-east-%d" % j, "house", "cream", "skin", (5.0, 1.7, z), (0.06, pick(0.45, 0.55, 0, 0), pick(0.45, 0.55, 0, 0)))
        for j in range(pick(7, 5, 0, 0)):
            blob("roundel-parapet-%d" % j, "house", "cream", "skin", (0.0, 6.98, (j - pick(3, 2, 0, 0)) * pick(2.0, 2.9, 1, 1)), (0.06, pick(0.45, 0.5, 0, 0), pick(0.45, 0.5, 0, 0)))

    # the swing under the nose
    rope, a, w = pick(0.035, 0.04, 0.05, 0.07), pick(0.1, 0.11, 0.14, 0.2), pick(0.36, 0.38, 0.42, 0.52)
    k.own_bar("swing-rope-north", "swing-seat", "ink", "rope", (0.0, 0.0, -0.23), (2.25, 0.0, -0.23), rope, role="texture")
    k.own_bar("swing-rope-south", "swing-seat", "ink", "rope", (0.0, 0.0, 0.23), (2.25, 0.0, 0.23), rope, role="texture")
    k.own_pillow("swing-seat", "swing-seat", "sunflower", "timber", [(2.3 - a, 0, 0.36 * w, w * 0.85), (2.3 - 0.5 * a, 0, 0.6 * w, w), (2.3 + 0.5 * a, 0, 0.6 * w, w), (2.3 + a, 0, 0.36 * w, w * 0.85)])

    mm = lambda *v: round(2000 * pick(*v))
    k.publish(
        ("A cherry wedge with fat cream roundels like a toadstool follows the 75 degree street corner and sticks its askew nose 8 m over carport, entrance and swing; its long walls have thirteen chosen windows, both ends are open loggias behind glass, and the whole roof is a grass-green football pitch under seven equal sky-blue hoops; a plunge pool lies on the garden terrace.", "Ein kirschroter Keil mit dicken cremefarbenen Rundscheiben wie ein Fliegenpilz folgt der Strassenecke von 75 Grad und streckt seine schräge Nase 8 m über Unterstand, Eingang und Schaukel; seine langen Wände haben dreizehn gewählte Fenster, beide Enden sind offene Loggien hinter Glas, und das ganze Dach ist ein grasgrünes Fussballfeld unter sieben gleichen himmelblauen Bögen; ein Tauchbecken liegt auf der Gartenterrasse."),
        ("Every mass is a soap bar with soft corners; the roundels are swollen from 560 to %d mm, the copings to fat cream rims, the hoops to %d mm." % (mm(0.5, 0.68, 0.88, 1.35), mm(0.12, 0.15, 0.2, 0.3)), "Jede Masse ist ein Seifenstück mit weichen Ecken; die Rundscheiben sind von 560 auf %d mm geschwollen, die Abdeckungen zu dicken cremefarbenen Rändern, die Bögen auf %d mm." % (mm(0.5, 0.68, 0.88, 1.35), mm(0.12, 0.15, 0.2, 0.3))),
        [("The concrete skins and their EPS core are two bridge walls, two slabs and a core; the field of roundels is a coarser staggered field of whole figures that leaves out every opening; the net is four cords and two netted gables.", "Die Betonschalen und ihr EPS-Kern sind zwei Wandscheiben, zwei Platten und ein Kern; das Feld der Rundscheiben ist ein gröberes versetztes Feld aus ganzen Figuren, das jede Öffnung auslässt; das Netz sind vier Schnüre und zwei vernetzte Giebel."),
         ("Three rows of larger roundels; the hoops carry three purlins and no net; goals without stays.", "Drei Reihen grösserer Rundscheiben; die Bögen tragen drei Pfetten und kein Netz; Tore ohne Streben."),
         ("Two rows of giant roundels; the storey is one wedge with two glass bubbles at each end; five hoops.", "Zwei Reihen riesiger Rundscheiben; das Geschoss ist ein Keil mit zwei Glasblasen an jedem Ende; fünf Bögen."),
         ("A handful of giant roundels, the big windows only, three hoops with the ridge, the pitch with its halfway line.", "Eine Handvoll riesiger Rundscheiben, nur die grossen Fenster, drei Bögen mit dem First, das Feld mit seiner Mittellinie.")],
        [("Frames, linings, interior, most roundels, most of the net, the gate of the cage.", "Rahmen, Laibungen, Innenraum, die meisten Rundscheiben, der grösste Teil des Netzes, das Tor des Käfigs."),
         ("Net, penalty areas, goal stays, stair guard, loungers, glints.", "Netz, Strafräume, Torstreben, Treppengeländer, Liegen, Glanzlichter."),
         ("Loggia parts, pitch stair, glass railings, centre circle, the narrow windows of laundry and WC.", "Loggiateile, Platztreppe, Glasbrüstungen, Mittelkreis, die schmalen Fenster von Waschküche und WC."),
         ("Forecourt, terrace, entrance door, side lines, the ground-floor windows except the dining front and the view to the swing.", "Vorplatz, Terrasse, Eingangstür, Seitenlinien, die Erdgeschossfenster ausser der Essfront und dem Blick zur Schaukel.")])


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
