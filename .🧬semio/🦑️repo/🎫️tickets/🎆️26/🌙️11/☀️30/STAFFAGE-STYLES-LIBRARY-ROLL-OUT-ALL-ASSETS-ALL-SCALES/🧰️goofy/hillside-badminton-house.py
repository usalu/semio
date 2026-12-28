"""🪵 Three cocoa storeys ringed with fat lying ink ribs lean 3, 6 and 12 m out of a steep green hill over a dug-in forecourt; on top a cherry badminton court under a tunnel of seven emerald hoops. Every number is typed by hand (site metres: across x, up y, along the hill z)."""
import math
import sys

from board import n
from house_kit import ARC, House, soft

FALL, NORMAL = (0.0, 0.371391, 0.928477), (0.0, 0.928477, -0.371391)


class Hill(House):
    """🪨 A house on a cut hill: `first` names per view the parts painted before everything else, because the view cannot see them (stones on a cut face seen edge-on, the soil roll under the lawn in plan)."""

    def __init__(self, slug, scale):
        super().__init__(slug, scale)
        self.first = {}

    def paint(self, view, *ids):
        head = [i for i in ids if i in self.first.get(view, ())]
        super().paint(view, *head, *[i for i in ids if i not in head])


def slope(k, id, sw, mat, rows, t, c=0.4, e=8):
    """⛰️ One skin lying on the 40 % hill, lofted across it: rows of (across, from, to) in metres up the fall line from the foot of the hill (z -8.5, y 0), `t` thick below the surface, its two outer ends rounded by `c`. Its paint box is the nearest strip only, so the plan paints the skin after the soil it lies on."""
    q = k.rotation("site", NORMAL, FALL)
    mid = lambda x, a, b: (x, FALL[1] * (a + b) / 2 - NORMAL[1] * t / 2, -8.5 + FALL[2] * (a + b) / 2 - NORMAL[2] * t / 2)
    (x0, a0, b0), (x1, a1, b1) = rows[0], rows[-1]
    rows = [(x0 + c * d, a0 + c * s, b0 - c * s) for d, s in ARC[:3]] + [(x0 + c, a0, b0)] + list(rows[1:-1]) + [(x1 - c, a1, b1)] + [(x1 - c * d, a1 + c * s, b1 - c * s) for d, s in reversed(ARC[:3])]
    k._both(id, "site", sw, mat, "ground", [{"at": k.point("site", mid(x, a, b)), "rx": n(t / 2), "ry": n((b - a) / 2), "exponent": e, "rotation": q} for x, a, b in rows], None, None)
    a, b = min(r[1] for r in rows), max(r[2] for r in rows)
    k._keep(id, (x1 - 2.5, FALL[1] * a - t, -8.5 + FALL[2] * a), (x1, FALL[1] * b, -8.5 + FALL[2] * b), None)


def band(z0, z1, x0, x1, a, b, c, ends=(1, 1)):
    """🩹 Wedge rows of a plate between z0 and z1 whose up-span runs from a (low, high) to b (low, high): only the up-span is rounded at the ends, so a thin plate keeps its thickness."""
    y = lambda z, i: a[i] + (b[i] - a[i]) * (z - z0) / (z1 - z0)
    row = lambda z, s: (z, x0, x1, y(z, 0) + c * s, y(z, 1) - c * s)
    head = [row(z0 + c * d, s) for d, s in ARC] if ends[0] else [row(z0, 0)]
    tail = [row(z1 - c * d, s) for d, s in reversed(ARC)] if ends[1] else [row(z1, 0)]
    return head + tail


def stair(k, xs, edges, tops, cap, gap, c):
    """🪜 The garden stair as terrain, where no contour is drawn: one cocoa stepped bed whose underside lies in the hill (one tread between each pair of `edges` up the hill, at the heights `tops`) and one cream tread of thickness `cap` per step, set back by `gap` from the next riser, so treads and risers part by colour."""
    under = lambda z: 0.4 * (z + 8.5) - 0.45
    rows = []
    for j, top in enumerate(tops):
        rows += [(edges[j] + 0.02, xs[0], xs[1], under(edges[j]), top - cap), (edges[j + 1] - 0.02, xs[0], xs[1], under(edges[j + 1]), top - cap)]
    k.wedge("garden-stair", "site", "shade", "paving", soft(rows, c), e=8, role="ground")
    for j, top in enumerate(tops):
        k.wedge("garden-stair-tread-%d" % (j + 1), "site", "cream", "paving", soft([(edges[j] - 0.03, xs[0] + 0.08, xs[1] - 0.08, top - cap, top), (edges[j + 1] - gap, xs[0] + 0.08, xs[1] - 0.08, top - cap, top)], c), e=6, role="ground", near={"e": 30})


EAST, WEST, HILL, PIT = ("x", 4.5, 1), ("x", -4.5, -1), ("z", 9.0, 1), ("z", 0.5, -1)
FRONT = ((2.6, -2.5), (5.6, -5.5), (8.6, -11.5))

# lying ribs of irregular height, one list for the whole house so that every rib turns the corners at its height: (middle, height)
COURSES = {50: ((3.05, 0.4), (4.2, 0.5), (5.2, 0.34), (6.15, 0.46), (6.95, 0.26), (7.7, 0.5), (8.5, 0.32), (9.2, 0.5), (10.0, 0.28), (10.75, 0.46), (11.55, 0.32), (12.08, 0.24)),
           100: ((3.2, 0.5), (4.95, 0.55), (6.25, 0.5), (7.55, 0.62), (8.55, 0.42), (9.4, 0.5), (10.5, 0.62), (11.8, 0.5)), 200: ((5.05, 0.7), (6.2, 0.66), (8.65, 0.8), (11.8, 0.6)), 500: ((5.9, 1.0), (8.75, 1.15), (11.75, 0.95))}

# windows of the long walls, each for one place of its room: (name, from, to, sill, head, coarsest scale that draws it)
WINDOWS = dict(east=(("ground-loggia", -1.9, -1.3, 3.9, 4.5, 500), ("child", -0.1, 0.7, 6.9, 8.1, 500), ("bath", 2.61, 3.41, 7.5, 8.1, 100), ("corridor", 4.36, 4.96, 6.9, 8.1, 200),
                     ("loggia", -10.9, -10.3, 9.9, 10.5, 500), ("sideboard", -7.4, -6.8, 10.2, 10.8, 200), ("dining", -0.9, 1.5, 9.8, 11.1, 500), ("corridor-top", 4.36, 4.96, 9.9, 11.1, 200)),
               west=(("upper-loggia", -4.9, -4.3, 6.9, 7.5, 500), ("headboard", -1.2, -0.8, 7.3, 7.7, 100), ("parents", 0.1, 0.9, 6.9, 8.1, 500), ("parents-bath", 5.9, 6.5, 7.5, 8.1, 200), ("laundry", 7.35, 7.95, 7.5, 8.1, 100),
                     ("loggia", -10.9, -10.3, 9.9, 10.5, 500), ("armchair", -7.4, -6.8, 9.9, 10.5, 200), ("kitchen", -2.1, 0.9, 10.15, 11.15, 500)))


def free(span, low, high, openings, gap):
    """✂️ The pieces of a lying rib between `low` and `high` that no opening (from, to, sill, head) interrupts."""
    pieces = [span]
    for a, b, y0, y1 in openings:
        if y1 + gap > low and y0 - gap < high:
            pieces = [q for p0, p1 in pieces for q in ((p0, min(p1, a - gap)), (max(p0, b + gap), p1)) if q[1] - q[0] > 0.7]
    return pieces


def house(k):
    """🏠 Everything above the entrance floor: three storeys, ribs, windows, loggias, roof, court, hoops, veranda, stair to the court."""
    P, bar, blob, pane, pick = k.pillow, k.bar, k.blob, k.pane, k.pick
    scale = (50, 100, 200, 500)[k.i]
    rich, toy, mid, far = scale == 50, scale <= 100, scale <= 200, scale == 500

    # the swollen loggia windows of 1:500 move off the round corner
    windows = {side: [(name, a + 0.28, b + 0.28, *rest) if far and "loggia" in name else (name, a, b, *rest) for name, a, b, *rest in row] for side, row in WINDOWS.items()}

    # three storeys in two flush planes; up to 1:100 each ends in a loggia of floor, head and two bridge walls
    tops = (5.7, 8.7, 12.45)
    for j, (name, glass) in enumerate((("ground", -0.45), ("upper", -3.45), ("top", -9.45))):
        lo, front = FRONT[j]
        hi, bone = tops[j], name + "-cantilever"
        if toy:
            k.wedge(name + "-box", "house", "shade", "skin", soft([(glass, -4.5, 4.5, lo, hi), (9.0, -4.5, 4.5, lo, hi)], 0.3, start=False), e=14)
            P(name + "-loggia-floor", bone, "shade", "skin", (-4.4, 4.4), (lo, lo + 0.55), (front, glass + 0.1), along="z", ends=(1, 0), e=6)
            P(name + "-loggia-head", bone, "shade", "skin", (-4.4, 4.4), (lo + 3.05, hi), (front, glass + 0.1), along="z", ends=(1, 0), e=6)
            k.wedge(name + "-bridge-wall-west", bone, "shade", "skin", band(front, glass + 0.1, -4.5, -4.08, (lo, hi), (lo, hi), 0.12, ends=(1, 0)), e=8)
            k.wedge(name + "-bridge-wall-east", bone, "shade", "skin", band(front, glass + 0.1, 4.08, 4.5, (lo, hi), (lo, hi), 0.12, ends=(1, 0)), e=8)
            P(name + "-loggia-railing", bone, "sky", "safety-glass", (-4.06, 4.06), (lo + 0.55, lo + 1.6), (front + 0.1, front + 0.28), along="z", e=8, role="glazing")
        else:
            k.wedge(name + "-box", bone, "shade", "skin", soft([(front, -4.5, 4.5, lo, hi), (9.0, -4.5, 4.5, lo, hi)], 0.35), e=12)
        z = glass if toy else front
        d = pick(0.12, 0.14, 0.18, 0.28)
        cuts = pick((-4.05, -2.05, 0.0, 2.05, 4.05), (-4.05, -2.05, 0.0, 4.05), (-4.0, -2.05, 0.0, 4.0), (-4.0, -2.05, 0.0, 4.0)) if name == "top" or rich else (-4.05, 0.0, 4.05) if toy else (-4.0, 4.0)
        for n_, (x0, x1) in enumerate(zip(cuts, cuts[1:])):
            leaf = name == "top" and n_ == 1
            pane("%s-front-pane-%d" % (name, n_ + 1), "slide-top" if leaf else bone, ("z", z, -1), (x0, x1), (lo + 0.6, lo + 3.0), proud=d * 2.1 if leaf else d, sunk=-0.02 if leaf and not far else 0.12)
        if toy:
            k.hollow(name + "-box", (-4.5, 4.5), (glass, 9.0), (lo, hi), glazed="s", floor=lo + 0.54, ceiling=lo + 3.06, soffit=True, depth=1.05 if name == "ground" else None)
            k.plate(name + "-bridge-wall-west", (-4.5, glass + 0.1), (-4.5, front), (lo, hi), thick=0.42)
            k.plate(name + "-bridge-wall-east", (4.5, front), (4.5, glass + 0.1), (lo, hi), thick=0.42)
        else:
            k.hollow(name + "-box", (-4.5, 4.5), (front, 9.0), (lo, hi), floor=lo + 0.54, ceiling=lo + 3.06, soffit=True, depth=1.05 if name == "ground" else None)
    if rich:
        for name, z, y, x in (("ground", -1.6, 3.1, 2.6), ("upper", -4.6, 6.1, -2.9), ("top-west", -10.5, 9.1, -2.2), ("top-east", -10.5, 9.1, 1.9)):
            P("chair-" + name, name.split("-")[0] + "-cantilever", "cherry", "larch", (x - 0.45, x + 0.45), (y, y + 0.62), (z - 0.42, z + 0.42), e=4)

    # the lying ribs run round the house, stop beside the openings and end where the hill takes the wall
    g = pick(0.0, 0.05, 0.14, 0.32)
    for side, face in (("east", EAST), ("west", WEST)):
        row = [(a - (g if b - a < 0.7 else 0), b + (g if b - a < 0.7 else 0), y0 - (g if b - a < 0.7 else 0), y1 + (g if b - a < 0.7 else 0)) for _, a, b, y0, y1, last in windows[side] if scale <= last]
        for j, (y, h) in enumerate(COURSES[scale]):
            start = [front for lo, front in FRONT if y > lo][-1] + pick(0.12, 0.12, 0.35, 0.5)
            end = min(8.8, (y - h / 2) / 0.4 - 8.5 + 0.35)
            for m, (z0, z1) in enumerate(free((start, end), y - h / 2, y + h / 2, row, pick(0.12, 0.14, 0.16, 0.2))):
                k.rib("rib-%s-%d-%d" % (side, j + 1, m + 1), "house", "ink", "skin", face, "s", (y - h / 2, y + h / 2), (z0, z1), c=0.12)
    if toy:
        for j, (y, h) in enumerate(COURSES[scale]):
            if y > 9.3:
                for m, (x0, x1) in enumerate(free((-4.25, 4.25), y - h / 2, y + h / 2, ((-1.35, -0.25, 9.1, 11.3), (-3.12, -2.52, 10.5, 11.1)), 0.14)):
                    k.rib("rib-hill-%d-%d" % (j + 1, m + 1), "house", "ink", "skin", HILL, "s", (y - h / 2, y + h / 2), (x0, x1), c=0.12)

    # the chosen windows, painted onto the wall between the ribs
    for side, face in (("east", EAST), ("west", WEST)):
        for name, a, b, y0, y1, last in windows[side]:
            if scale <= last:
                d = g if b - a < 0.7 else 0.0
                bone = "%s-cantilever" % ("ground" if name.startswith("ground") else "upper" if name.startswith("upper") else "top") if "loggia" in name else "house"
                pane("window-%s-%s" % (name, side), bone, face, (a - d, b + d), (y0 - d, y1 + d), proud=pick(0.12, 0.14, 0.18, 0.28), sunk=0.55 if toy and "loggia" in name else 0.14, e=4)
    if mid:
        pane("garden-door", "house", HILL, (-1.3, -0.3), (9.1, 11.2))
    if toy:
        pane("window-wc", "house", HILL, (-3.14, -2.5), (10.48, 11.12), e=4)

    # the roof: a fat cream coping, the cherry court with its lines, glass guard all round, lift overrun and heat pump
    top = pick(12.8, 12.8, 12.85, 12.95)
    k.wedge("coping", "house", "cream", "coping", soft([(-11.72, -4.72, 4.72, 12.3, top), (9.2, -4.72, 4.72, 12.3, top)], 0.3), e=9)
    k.wedge("court", "house", "cherry", "sports-floor", soft([(-11.2, -4.0, 4.0, 12.5, top + 0.08), (5.1, -4.0, 4.0, 12.5, top + 0.08)], 0.2), e=12)
    y, w = top + 0.08, pick(0.05, 0.07, 0.12, 0.2)
    lines = (("west", (-3.03, -9.7), (-3.03, 3.7)), ("east", (3.03, -9.7), (3.03, 3.7)), ("base-south", (-3.03, -9.7), (3.03, -9.7)), ("base-north", (-3.03, 3.7), (3.03, 3.7)), ("service-south", (-3.03, -5.0), (3.03, -5.0)), ("service-north", (-3.03, -1.0), (3.03, -1.0)), ("centre-south", (0, -9.7), (0, -5.0)), ("centre-north", (0, -1.0), (0, 3.7)))
    for name, a, b in lines[:pick(8, 4, 2, 2)]:
        bar("court-line-" + name, "house", "cream", "line-paint", (a[0], y, a[1]), (b[0], y, b[1]), w, role="detail")
    if mid:
        k.wedge("roof-deck", "house", "shade", "paving", soft([(5.3, -4.1, 4.1, 12.5, top + 0.06), (8.7, -4.1, 4.1, 12.5, top + 0.06)], 0.2), e=10)
        P("lift-overrun", "house", "shade", "skin", (-0.08, 1.9), (12.6, 13.5), (5.5, 7.4), e=6)
        P("heat-pump", "house", "sky", "unit", (-4.0, -2.8), (12.8, 13.75), (7.55, 8.55), e=4)
    if toy:
        t = pick(0.08, 0.1, 0, 0)
        for name, x in (("west", -4.13), ("east", 4.13)):
            k.wedge("roof-guard-" + name, "house", "sky", "safety-glass", band(-11.2, 8.6 if name == "west" else 7.0, x - t, x + t, (top, 13.45), (top, 13.45), 0.15), role="glazing", e=6)
        for name, z in (("south", -11.25), ("north", 8.65)):
            P("roof-guard-" + name, "house", "sky", "safety-glass", (-4.1, 4.1), (top, 13.45), (z - t, z + t), along="x", e=8, role="glazing")
    if rich:
        blob("heat-pump-fan", "house", "ink", "unit", (-3.4, 13.3, 7.55), (0.32, 0.32, 0.06))

    # seven equal emerald hoops: a plumb foot, half a circle, a plumb foot; five straight purlins, the net as ink cords, both gables open
    r, crown, base = pick(0.12, 0.15, 0.2, 0.3), 17.5, 13.2
    n_ = pick(7, 7, 5, 4)
    for j in range(n_):
        k.arch("court-arch-%d" % (j + 1), "house", "grass", "emerald-steel", (0.0, top - 0.1, -11.05 + 16.15 * j / (n_ - 1)), crown, 4.3, r, axis="x", plumb=base - top + 0.1)
    turn = lambda deg: (4.3 * math.cos(math.radians(deg)), base + 4.3 * math.sin(math.radians(deg)))
    for j, deg in enumerate(pick((90, 50, 130, 12, 168), (90, 50, 130, 12, 168), (90, 40, 140), (90,))):
        bar("purlin-%d" % (j + 1), "house", "grass", "emerald-steel", (*turn(deg), -11.05), (*turn(deg), 5.1), pick(0.06, 0.08, 0.11, 0.16))
    for j, deg in enumerate(pick((31, 70, 110, 149), (), (), ())):
        bar("net-cord-%d" % (j + 1), "house", "ink", "net", (*turn(deg), -11.05), (*turn(deg), 5.1), 0.035, role="texture")
    if rich:
        for j in range(6):
            z = -11.05 + 16.15 * (j + 0.5) / 6
            k.pipe("net-hoop-%d" % (j + 1), "house", "ink", "net", [(*turn(180 - 9 * m), z) for m in range(21)], 0.03, steps=1, role="texture")

    # the badminton net across the middle: two posts, the cream tape, a mesh hanging from it
    p, h = pick(0.07, 0.09, 0.12, 0.18), pick(14.0, 14.0, 14.1, 14.3)
    for name, x in (("west", -3.1), ("east", 3.1)):
        bar("badminton-post-" + name, "house", "ink", "steel", (x, y, -3.0), (x, h, -3.0), p)
        if toy:
            blob("badminton-knob-" + name, "house", "sunflower", "steel", (x, h + 0.12, -3.0), (0.13, 0.13, 0.13))
    bar("badminton-tape", "house", "cream", "net", (-3.05, h - 0.12, -3.0), (3.05, h - 0.12, -3.0), pick(0.07, 0.09, 0.13, 0.22), role="texture")
    if mid:
        bar("badminton-mesh-foot", "house", "ink", "net", (-3.05, 13.2, -3.0), (3.05, 13.2, -3.0), pick(0.03, 0.045, 0.06, 0), role="texture")
    for j in range(pick(8, 5, 0, 0)):
        x = -3.05 + 6.1 * (j + 1) / pick(9, 6, 1, 1)
        bar("badminton-mesh-%d" % (j + 1), "house", "ink", "net", (x, 13.2, -3.0), (x, h - 0.15, -3.0), pick(0.025, 0.04, 0, 0), role="texture")

    # the two straight handrails of the garden stair, each one line from the first step to the landing
    if toy:
        rail = lambda z: 1.05 + 0.4212 * (z + 8.5)
        for name, x in (("west", 7.06), ("east", 8.1)):
            bar("garden-handrail-" + name, "site", "ink", "steel", (x, rail(-8.4), -8.4), (x, rail(12.6), 12.6), pick(0.055, 0.07, 0, 0), near={"e": 30})
            for j, z in enumerate(pick((-8.35, -4.3, -0.2, 3.9, 8.0, 12.5), (-8.3, 2.1, 12.5), (), ())):
                bar("garden-post-%s-%d" % (name, j + 1), "site", "ink", "steel", (x, rail(z) - 0.85, z), (x, rail(z), z), pick(0.05, 0.065, 0, 0), near={"e": 30})

    # uphill garden exit: the sunflower larch deck on cocoa posts, glass at its sides, table and benches
    P("veranda", "house", "sunflower", "larch", (-4.5, 4.5), (pick(8.75, 8.75, 8.7, 8.55), 9.1), (8.95, 14.1), e=8)
    if toy:
        for j, (x, z, foot) in enumerate(((-4.2, 10.65, 7.5), (4.2, 10.65, 7.5), (-4.2, 12.45, 8.2), (4.2, 12.45, 8.2))):
            bar("veranda-post-%d" % (j + 1), "house", "shade", "larch", (x, foot, z), (x, 8.8, z), pick(0.1, 0.13, 0, 0))
        k.wedge("veranda-guard-west", "house", "sky", "safety-glass", band(9.1, 12.7, -4.48, -4.34, (9.05, 10.05), (9.05, 10.05), 0.15, ends=(0, 1)), role="glazing", e=6)
    if rich:
        bar("veranda-table-leg", "house", "ink", "larch", (-1.9, 9.1, 11.5), (-1.9, 9.8, 11.5), 0.09)
        P("veranda-table", "house", "cream", "larch", (-2.8, -1.0), (9.76, 9.96), (11.0, 12.0), e=4)
        P("veranda-bench-south", "house", "cherry", "larch", (-2.7, -1.1), (9.1, 9.5), (10.3, 10.65), e=4, soft=0.1)
        P("veranda-bench-north", "house", "cherry", "larch", (-2.7, -1.1), (9.1, 9.5), (12.35, 12.7), e=4, soft=0.1)

    # the stair to the court: fat cream treads on one ink stringer, one bent handrail on the open side
    n_ = pick(6, 4, 3, 3)
    for j in range(n_):
        z, s = 12.6 - 3.9 * j / (n_ - 1), pick(0.33, 0.5, 0.65, 0.75)
        P("court-stair-tread-%d" % (j + 1), "house", "cream", "steel", (4.62, 5.8), (9.4 + 2.55 * j / (n_ - 1), 9.65 + 2.55 * j / (n_ - 1) + pick(0, 0.05, 0.1, 0.2)), (z - s, z + s), soft=0.1)
    P("court-stair-landing", "house", "cream", "steel", (4.55, 5.8), (12.3, 12.6), (6.9, 8.5), soft=0.1, e=6)
    bar("court-stair-stringer", "house", "ink", "steel", (5.2, 9.06, 13.0), (5.2, 12.2, 8.3), pick(0.09, 0.11, 0.15, 0.2))
    if mid:
        k.line("court-stair-handrail", "house", "ink", "steel", [(5.78, 9.5, 12.95), (5.78, 10.45, 12.95), (5.78, 13.5, 8.3), (5.78, 13.5, 7.0)], 0.35, pick(0.055, 0.07, 0.1, 0))


def character(k):
    """1:50, the character: every part."""
    P, bar, blob = k.pillow, k.bar, k.blob

    # the hill is one slope: two cocoa flanks, the strip of the house between them, one roll across the uphill end, the flat strip of the street; a green skin hangs over the cut faces, stones stick in them
    k.wedge("soil-street", "site", "shade", "soil", soft([(-18.5, -11, 11, -0.85, -0.3), (-8.4, -11, 11, -0.85, -0.3)], 0.2, end=False), e=12, role="ground")
    k.wedge("soil-west", "site", "shade", "soil", [(-8.5, -11, -4.3, -0.85, -0.3), (16.5, -11, -4.3, -0.85, 9.66)], e=12, role="ground")
    k.wedge("soil-east", "site", "shade", "soil", [(-8.5, 4.3, 11, -0.85, -0.3), (16.5, 4.3, 11, -0.85, 9.66)], e=12, role="ground")
    k.wedge("soil-forecourt", "site", "shade", "soil", [(-8.5, -4.5, 4.5, -0.85, -0.3), (9.2, -4.5, 4.5, -0.85, -0.3)], e=12, role="ground")
    k.wedge("soil-core", "site", "shade", "soil", [(9.0, -4.5, 4.5, -0.85, 6.7), (16.5, -4.5, 4.5, -0.85, 9.66)], e=12, role="ground")
    k.wedge("soil-cap", "site", "shade", "soil", soft([(16.4, -11, 11, -0.85, 9.62), (17.1, -11, 11, -0.85, 9.9)], 0.3, start=False), e=12, role="ground")
    slope(k, "hill-lawn", "grass", "lawn", [(-11.15, -0.1, 27.45), (-4.52, -0.1, 27.45), (-4.5, 9.9, 27.45), (4.5, 9.9, 27.45), (4.52, -0.1, 27.45), (11.15, -0.1, 27.45)], 0.5)
    blob("stone-east-1", "site", "cream", "soil", (11.0, 0.35, -3.6), (0.05, 0.3, 0.55), role="ground")
    blob("stone-east-2", "site", "cream", "soil", (11.0, 1.9, 4.6), (0.05, 0.42, 0.7), role="ground")
    blob("stone-east-3", "site", "cream", "soil", (11.0, 0.6, 9.2), (0.05, 0.28, 0.4), role="ground")
    blob("stone-east-4", "site", "cream", "soil", (11.0, 4.6, 11.8), (0.05, 0.5, 0.45), role="ground")
    blob("stone-west-1", "site", "cream", "soil", (-11.0, 0.5, -1.0), (0.05, 0.34, 0.6), role="ground")
    blob("stone-west-2", "site", "cream", "soil", (-11.0, 2.6, 7.4), (0.05, 0.45, 0.6), role="ground")
    blob("stone-west-3", "site", "cream", "soil", (-11.0, 1.0, 13.3), (0.05, 0.4, 0.75), role="ground")
    blob("stone-north-1", "site", "cream", "soil", (-5.5, 3.0, 17.1), (0.7, 0.4, 0.05), role="ground")
    blob("stone-north-2", "site", "cream", "soil", (3.2, 6.0, 17.1), (0.5, 0.5, 0.05), role="ground")
    blob("stone-north-3", "site", "cream", "soil", (6.8, 1.6, 17.1), (0.6, 0.3, 0.05), role="ground")
    stones = ("stone-east-1", "stone-east-2", "stone-east-3", "stone-east-4", "stone-west-1", "stone-west-2", "stone-west-3", "stone-north-1", "stone-north-2", "stone-north-3")
    k.back = {"e": ("soil-west", "soil-east", "soil-core", "soil-cap", "hill-lawn")}
    k.first = {"e": stones, "f": stones[4:] + ("forecourt",), "p": stones + ("soil-cap",)}
    k.wedge("forecourt", "site", "cream", "paving", soft([(-14.5, -4.0, 4.0, -0.3, 0.03), (0.55, -4.0, 4.0, -0.3, 0.03)], 0.14), e=8, role="ground")
    P("front-lawn-west", "site", "grass", "lawn", (-11, -3.7), (-0.3, 0.0), (-14.5, -8.3), e=8, role="ground")
    P("front-lawn-east", "site", "grass", "lawn", (3.7, 11), (-0.3, 0.0), (-14.5, -8.3), e=8, role="ground")
    P("front-lawn-middle", "site", "grass", "lawn", (-0.15, 1.8), (-0.3, 0.07), (-14.4, -8.9), e=5, role="ground")
    P("front-path", "site", "cream", "paving", (3.7, 8.2), (-0.3, 0.03), (-9.9, -8.45), e=6, role="ground")
    k.prism("street", "site", "ink", "asphalt", soft([(-11, -0.45, 0.0, -18.5, -14.5), (11, -0.45, 0.0, -18.5, -14.5)], 0.2), e=8, role="ground")
    P("entrance-step", "site", "shade", "paving", (1.85, 3.45), (-0.05, 0.16), (-0.4, 0.5), e=6, role="ground")

    # garden stair up the east side: one cocoa stepped bed with a cream tread on each of its twenty steps, the fifth of each flight is the landing; ink handrails on posts
    stair(k, (6.87, 8.28), (-8.5, -7.57, -6.69, -5.81, -4.93, -2.85, -1.97, -1.09, -0.21, 0.67, 2.75, 3.63, 4.51, 5.39, 6.27, 8.35, 9.23, 10.11, 10.99, 11.87, 12.8), (0.59, 1.03, 1.47, 1.91, 2.35, 2.8, 3.25, 3.7, 4.15, 4.6, 5.05, 5.5, 5.95, 6.4, 6.85, 7.3, 7.75, 8.2, 8.65, 9.1), 0.08, 0.14, 0.1)
    P("garden-stair-landing", "site", "cream", "paving", (4.5, 8.2), (8.3, 9.1), (12.7, 14.1), e=6, role="ground")

    # the forecourt is a cocoa pit: two fat retaining walls rise with the hill to the soffit of the first box, glass stands on them
    k.wedge("retaining-wall-west", "site", "shade", "concrete", soft([(-8.6, -4.55, -3.95, -0.3, 0.55), (-2.5, -4.55, -3.95, -0.3, 2.6), (0.6, -4.55, -3.95, -0.3, 2.6)], 0.25, end=False), e=8)
    k.wedge("retaining-wall-east", "site", "shade", "concrete", soft([(-8.6, 3.95, 4.55, -0.3, 0.55), (-2.5, 3.95, 4.55, -0.3, 2.6), (0.6, 3.95, 4.55, -0.3, 2.6)], 0.25, end=False), e=8)
    k.wedge("retaining-guard-west", "site", "sky", "safety-glass", band(-6.4, -2.6, -4.33, -4.17, (1.2, 2.3), (2.5, 3.6), 0.3), role="glazing")
    k.wedge("retaining-guard-east", "site", "sky", "safety-glass", band(-6.4, -2.6, 4.17, 4.33, (1.2, 2.3), (2.5, 3.6), 0.3), role="glazing")

    # the dug-in entrance floor: cocoa front, sunflower garage door with two joints, cherry entrance leaf with knob, fixed light
    P("cellar", "house", "shade", "skin", (-4.5, 4.5), (-0.3, 2.7), (0.5, 9.0), e=6)
    k.hollow("cellar", (-4.5, 4.5), (0.5, 9.0), (-0.3, 2.7), floor=0.07, ceiling=2.55)
    k.pane("garage-door", "house", PIT, (-3.75, -0.25), (0.1, 2.4), "sunflower", "larch", role="body")
    z, rank = k.on(PIT)
    bar("garage-joint-1", "house", "shade", "larch", (-3.45, 0.87, z), (-0.55, 0.87, z), 0.035, near=rank)
    bar("garage-joint-2", "house", "shade", "larch", (-3.45, 1.63, z), (-0.55, 1.63, z), 0.035, near=rank)
    k.pane("entrance-door", "house", PIT, (2.1, 3.15), (0.12, 2.4), "cherry", "larch", role="body")
    blob("entrance-knob", "house", "sunflower", "steel", (2.36, 1.15, z), (0.09, 0.09, 0.07), near=rank)
    k.pane("entrance-light", "house", PIT, (3.22, 3.8), (0.2, 2.3))
    house(k)


def toy(k):
    """1:100, the toy: all masses, repeated things about two thirds."""
    P, bar, blob = k.pillow, k.bar, k.blob

    k.wedge("soil-street", "site", "shade", "soil", soft([(-18.5, -11, 11, -0.85, -0.3), (-8.4, -11, 11, -0.85, -0.3)], 0.3, end=False), e=12, role="ground")
    k.wedge("soil-west", "site", "shade", "soil", [(-8.5, -11, -4.3, -0.85, -0.3), (16.4, -11, -4.3, -0.85, 9.62)], e=12, role="ground")
    k.wedge("soil-east", "site", "shade", "soil", [(-8.5, 4.3, 11, -0.85, -0.3), (16.4, 4.3, 11, -0.85, 9.62)], e=12, role="ground")
    k.wedge("soil-forecourt", "site", "shade", "soil", [(-8.5, -4.5, 4.5, -0.85, -0.3), (9.2, -4.5, 4.5, -0.85, -0.3)], e=12, role="ground")
    k.wedge("soil-core", "site", "shade", "soil", [(9.0, -4.5, 4.5, -0.85, 6.7), (16.4, -4.5, 4.5, -0.85, 9.62)], e=12, role="ground")
    k.wedge("soil-cap", "site", "shade", "soil", soft([(16.3, -11, 11, -0.85, 9.58), (17.1, -11, 11, -0.85, 9.9)], 0.4, start=False), e=12, role="ground")
    slope(k, "hill-lawn", "grass", "lawn", [(-11.18, -0.1, 27.45), (-4.52, -0.1, 27.45), (-4.5, 9.9, 27.45), (4.5, 9.9, 27.45), (4.52, -0.1, 27.45), (11.18, -0.1, 27.45)], 0.55)
    blob("stone-east-1", "site", "cream", "soil", (11.0, 0.4, -3.4), (0.06, 0.34, 0.65), role="ground")
    blob("stone-east-2", "site", "cream", "soil", (11.0, 2.0, 5.0), (0.06, 0.5, 0.8), role="ground")
    blob("stone-west-1", "site", "cream", "soil", (-11.0, 0.55, -1.0), (0.06, 0.4, 0.7), role="ground")
    blob("stone-west-2", "site", "cream", "soil", (-11.0, 2.6, 7.6), (0.06, 0.52, 0.7), role="ground")
    blob("stone-north-1", "site", "cream", "soil", (-5.2, 3.2, 17.1), (0.8, 0.48, 0.06), role="ground")
    blob("stone-north-2", "site", "cream", "soil", (3.6, 6.0, 17.1), (0.6, 0.55, 0.06), role="ground")
    stones = ("stone-east-1", "stone-east-2", "stone-west-1", "stone-west-2", "stone-north-1", "stone-north-2")
    k.back = {"e": ("soil-west", "soil-east", "soil-core", "soil-cap", "hill-lawn")}
    k.first = {"e": stones, "f": stones[2:] + ("forecourt",), "p": stones + ("soil-cap",)}
    k.wedge("forecourt", "site", "cream", "paving", soft([(-14.5, -4.0, 4.0, -0.3, 0.04), (0.55, -4.0, 4.0, -0.3, 0.04)], 0.15), e=8, role="ground")
    P("front-lawn-west", "site", "grass", "lawn", (-11, -3.7), (-0.3, 0.0), (-14.5, -8.3), e=8, role="ground")
    P("front-lawn-east", "site", "grass", "lawn", (3.7, 11), (-0.3, 0.0), (-14.5, -8.3), e=8, role="ground")
    P("front-lawn-middle", "site", "grass", "lawn", (-0.15, 1.8), (-0.3, 0.1), (-14.4, -8.9), e=5, role="ground")
    P("front-path", "site", "cream", "paving", (3.7, 8.2), (-0.3, 0.04), (-9.9, -8.45), e=6, role="ground")
    k.prism("street", "site", "ink", "asphalt", soft([(-11, -0.45, 0.0, -18.5, -14.5), (11, -0.45, 0.0, -18.5, -14.5)], 0.3), e=8, role="ground")

    # garden stair: one cocoa stepped bed, three cream treads per flight, the third is the landing
    stair(k, (6.85, 8.3), (-8.5, -6.98, -5.52, -2.85, -1.38, 0.08, 2.75, 4.22, 5.68, 8.35, 9.82, 11.28, 12.8), (0.88, 1.62, 2.35, 3.1, 3.85, 4.6, 5.35, 6.1, 6.85, 7.6, 8.35, 9.1), 0.11, 0.2, 0.14)
    P("garden-stair-landing", "site", "cream", "paving", (4.5, 8.2), (8.3, 9.1), (12.7, 14.1), e=6, role="ground")

    k.wedge("retaining-wall-west", "site", "shade", "concrete", soft([(-8.6, -4.55, -3.95, -0.3, 0.55), (-2.5, -4.55, -3.95, -0.3, 2.6), (0.6, -4.55, -3.95, -0.3, 2.6)], 0.25, end=False), e=8)
    k.wedge("retaining-wall-east", "site", "shade", "concrete", soft([(-8.6, 3.95, 4.55, -0.3, 0.55), (-2.5, 3.95, 4.55, -0.3, 2.6), (0.6, 3.95, 4.55, -0.3, 2.6)], 0.25, end=False), e=8)
    k.wedge("retaining-guard-west", "site", "sky", "safety-glass", band(-6.4, -2.6, -4.35, -4.15, (1.2, 2.3), (2.5, 3.6), 0.3), role="glazing")
    k.wedge("retaining-guard-east", "site", "sky", "safety-glass", band(-6.4, -2.6, 4.15, 4.35, (1.2, 2.3), (2.5, 3.6), 0.3), role="glazing")

    P("cellar", "house", "shade", "skin", (-4.5, 4.5), (-0.3, 2.7), (0.5, 9.0), e=6)
    k.hollow("cellar", (-4.5, 4.5), (0.5, 9.0), (-0.3, 2.7), floor=0.07, ceiling=2.55)
    k.pane("garage-door", "house", PIT, (-3.75, -0.25), (0.1, 2.4), "sunflower", "larch", role="body")
    k.pane("entrance-door", "house", PIT, (2.1, 3.15), (0.12, 2.4), "cherry", "larch", role="body")
    k.pane("entrance-light", "house", PIT, (3.22, 3.8), (0.2, 2.3))
    house(k)


def pictogram(k):
    """1:200, the pictogram: main masses, one of each repeated kind swollen."""
    P, bar, blob = k.pillow, k.bar, k.blob

    k.wedge("soil-street", "site", "shade", "soil", soft([(-18.5, -11, 11, -0.85, -0.3), (-8.4, -11, 11, -0.85, -0.3)], 0.4, end=False), e=12, role="ground")
    k.wedge("soil-west", "site", "shade", "soil", [(-8.5, -11, -4.3, -0.85, -0.3), (16.3, -11, -4.3, -0.85, 9.58)], e=12, role="ground")
    k.wedge("soil-east", "site", "shade", "soil", [(-8.5, 4.3, 11, -0.85, -0.3), (16.3, 4.3, 11, -0.85, 9.58)], e=12, role="ground")
    k.wedge("soil-forecourt", "site", "shade", "soil", [(-8.5, -4.5, 4.5, -0.85, -0.3), (9.2, -4.5, 4.5, -0.85, -0.3)], e=12, role="ground")
    k.wedge("soil-core", "site", "shade", "soil", [(9.0, -4.5, 4.5, -0.85, 6.7), (16.3, -4.5, 4.5, -0.85, 9.58)], e=12, role="ground")
    k.wedge("soil-cap", "site", "shade", "soil", soft([(16.2, -11, 11, -0.85, 9.54), (17.1, -11, 11, -0.85, 9.9)], 0.5, start=False), e=12, role="ground")
    slope(k, "hill-lawn", "grass", "lawn", [(-11.22, -0.1, 27.45), (-4.52, -0.1, 27.45), (-4.5, 9.9, 27.45), (4.5, 9.9, 27.45), (4.52, -0.1, 27.45), (11.22, -0.1, 27.45)], 0.6)
    blob("stone-east-2", "site", "cream", "soil", (11.0, 1.9, 4.4), (0.08, 0.65, 1.05), role="ground")
    blob("stone-west-2", "site", "cream", "soil", (-11.0, 2.4, 7.4), (0.08, 0.7, 0.95), role="ground")
    k.back = {"e": ("soil-west", "soil-east", "soil-core", "soil-cap", "hill-lawn")}
    k.first = {"e": ("stone-east-2", "stone-west-2"), "f": ("stone-west-2", "forecourt"), "p": ("stone-east-2", "stone-west-2", "soil-cap")}
    k.wedge("forecourt", "site", "cream", "paving", soft([(-14.5, -4.0, 4.0, -0.3, 0.05), (0.55, -4.0, 4.0, -0.3, 0.05)], 0.15), e=8, role="ground")
    P("front-lawn-west", "site", "grass", "lawn", (-11, -3.7), (-0.3, 0.0), (-14.5, -8.3), e=8, role="ground")
    P("front-lawn-east", "site", "grass", "lawn", (3.7, 11), (-0.3, 0.0), (-14.5, -8.3), e=8, role="ground")
    P("front-lawn-middle", "site", "grass", "lawn", (-0.2, 1.85), (-0.3, 0.14), (-14.4, -8.9), e=5, role="ground")
    k.prism("street", "site", "ink", "asphalt", soft([(-11, -0.45, 0.0, -18.5, -14.5), (11, -0.45, 0.0, -18.5, -14.5)], 0.4), e=8, role="ground")

    # garden stair: one cocoa stepped bed with eight cream treads, a short one and a landing per flight; no handrail, as the realistic model of this scale
    stair(k, (6.8, 8.35), (-8.5, -6.35, -2.95, -0.75, 2.65, 4.85, 8.25, 10.45, 12.8), (1.25, 2.35, 3.47, 4.6, 5.72, 6.85, 7.97, 9.1), 0.17, 0.3, 0.2)
    P("garden-stair-landing", "site", "cream", "paving", (4.5, 8.25), (8.3, 9.1), (12.7, 14.1), e=6, role="ground")

    k.wedge("retaining-wall-west", "site", "shade", "concrete", soft([(-8.6, -4.55, -3.95, -0.3, 0.6), (-2.5, -4.55, -3.95, -0.3, 2.6), (0.6, -4.55, -3.95, -0.3, 2.6)], 0.25, end=False), e=8)
    k.wedge("retaining-wall-east", "site", "shade", "concrete", soft([(-8.6, 3.95, 4.55, -0.3, 0.6), (-2.5, 3.95, 4.55, -0.3, 2.6), (0.6, 3.95, 4.55, -0.3, 2.6)], 0.25, end=False), e=8)
    k.wedge("retaining-guard-west", "site", "sky", "safety-glass", band(-6.4, -2.6, -4.37, -4.13, (1.2, 2.35), (2.5, 3.65), 0.35), role="glazing")
    k.wedge("retaining-guard-east", "site", "sky", "safety-glass", band(-6.4, -2.6, 4.13, 4.37, (1.2, 2.35), (2.5, 3.65), 0.35), role="glazing")

    P("cellar", "house", "shade", "skin", (-4.5, 4.5), (-0.3, 2.7), (0.5, 9.0), e=6)
    k.hollow("cellar", (-4.5, 4.5), (0.5, 9.0), (-0.3, 2.7), floor=0.07, ceiling=2.55)
    k.pane("garage-door", "house", PIT, (-3.8, -0.2), (0.1, 2.42), "sunflower", "larch", role="body")
    k.pane("entrance-door", "house", PIT, (2.05, 3.3), (0.1, 2.42), "cherry", "larch", role="body")
    house(k)


def confetti(k):
    """1:500, the confetti: three bars with cocoa mouths on one hill, a cherry court under four hoops, two stairs of giant steps."""
    P, bar, blob = k.pillow, k.bar, k.blob

    k.wedge("soil-street", "site", "shade", "soil", soft([(-18.5, -11, 11, -0.85, -0.3), (-8.4, -11, 11, -0.85, -0.3)], 0.5, end=False), e=12, role="ground")
    k.wedge("soil-west", "site", "shade", "soil", [(-8.5, -11, -4.3, -0.85, -0.3), (16.2, -11, -4.3, -0.85, 9.5)], e=12, role="ground")
    k.wedge("soil-east", "site", "shade", "soil", [(-8.5, 4.3, 11, -0.85, -0.3), (16.2, 4.3, 11, -0.85, 9.5)], e=12, role="ground")
    k.wedge("soil-forecourt", "site", "shade", "soil", [(-8.5, -4.5, 4.5, -0.85, -0.3), (9.2, -4.5, 4.5, -0.85, -0.3)], e=12, role="ground")
    k.wedge("soil-core", "site", "shade", "soil", [(9.0, -4.5, 4.5, -0.85, 6.7), (16.2, -4.5, 4.5, -0.85, 9.5)], e=12, role="ground")
    k.wedge("soil-cap", "site", "shade", "soil", soft([(16.1, -11, 11, -0.85, 9.46), (17.1, -11, 11, -0.85, 9.85)], 0.6, start=False), e=12, role="ground")
    slope(k, "hill-lawn", "grass", "lawn", [(-11.3, -0.1, 27.4), (-4.52, -0.1, 27.4), (-4.5, 9.9, 27.4), (4.5, 9.9, 27.4), (4.52, -0.1, 27.4), (11.3, -0.1, 27.4)], 0.7)
    k.back = {"e": ("soil-west", "soil-east", "soil-core", "soil-cap", "hill-lawn")}
    k.first = {"f": ("forecourt",), "p": ("soil-cap",)}
    k.wedge("forecourt", "site", "cream", "paving", soft([(-14.5, -4.0, 4.0, -0.3, 0.08), (0.55, -4.0, 4.0, -0.3, 0.08)], 0.17), e=8, role="ground")
    P("front-lawn-west", "site", "grass", "lawn", (-11, -3.7), (-0.3, 0.0), (-14.5, -8.3), e=8, role="ground")
    P("front-lawn-east", "site", "grass", "lawn", (3.7, 11), (-0.3, 0.0), (-14.5, -8.3), e=8, role="ground")
    k.prism("street", "site", "ink", "asphalt", soft([(-11, -0.45, 0.0, -18.5, -14.5), (11, -0.45, 0.0, -18.5, -14.5)], 0.5), e=8, role="ground")

    # garden stair: one cocoa bed of five giant steps with cream treads, the top one runs on as the landing
    stair(k, (6.7, 8.5), (-8.5, -4.3, 0.0, 4.3, 8.6, 14.0), (1.9, 3.7, 5.5, 7.3, 9.15), 0.3, 0.55, 0.28)

    k.wedge("retaining-wall-west", "site", "shade", "concrete", soft([(-8.6, -4.6, -3.9, -0.3, 0.7), (-2.5, -4.6, -3.9, -0.3, 2.6), (0.6, -4.6, -3.9, -0.3, 2.6)], 0.3, end=False), e=8)
    k.wedge("retaining-wall-east", "site", "shade", "concrete", soft([(-8.6, 3.9, 4.6, -0.3, 0.7), (-2.5, 3.9, 4.6, -0.3, 2.6), (0.6, 3.9, 4.6, -0.3, 2.6)], 0.3, end=False), e=8)
    P("cellar", "house", "shade", "skin", (-4.5, 4.5), (-0.3, 2.7), (0.5, 9.0), e=6)
    k.hollow("cellar", (-4.5, 4.5), (0.5, 9.0), (-0.3, 2.7), floor=0.07, ceiling=2.55)
    k.pane("garage-door", "house", PIT, (-3.8, -0.1), (0.1, 2.45), "sunflower", "larch", role="body")
    k.pane("entrance-door", "house", PIT, (1.9, 3.5), (0.1, 2.45), "cherry", "larch", role="body")
    house(k)


ESSENCE = ("Three cocoa storeys ringed with fat lying ink ribs step out of a steep green hill and lean 3, 6 and 12 m over a dug-in forecourt with a sunflower garage door and a cherry entrance; each ends in a glass loggia between its bridge walls, the few windows sit where somebody eats, cooks, bathes or reads; the roof is a cherry badminton court with its net under seven equal emerald hoops with open gables, reached by a cream stair from the sunflower larch veranda at the uphill garden exit; a garden stair of swollen steps with two straight handrails climbs the east side.", "Drei kakaobraune Geschosse, umringt von dicken liegenden tintenschwarzen Rippen, treten aus einem steilen grünen Hang und ragen 3, 6 und 12 m über einen eingegrabenen Vorplatz mit sonnenblumengelbem Garagentor und kirschrotem Eingang; jedes endet in einer Glasloggia zwischen seinen Wandscheiben, die wenigen Fenster sitzen, wo jemand isst, kocht, badet oder liest; das Dach ist ein kirschroter Badmintonplatz mit seinem Netz unter sieben gleichen smaragdgrünen Bögen mit offenen Giebeln, erreicht über eine cremefarbene Treppe von der sonnenblumengelben Lärchenveranda am oberen Gartenausgang; eine Gartentreppe aus geschwollenen Stufen mit zwei geraden Handläufen steigt an der Ostseite hinauf.")
RIBS = {50: 500, 100: 620, 200: 800, 500: 1150}
HOOPS = {50: 240, 100: 300, 200: 400, 500: 600}
PROPORTIONS = {s: ("Every mass is a soap bar with soft corners; the ribs are swollen to at most %d mm, the hoops to %d mm; the garden stair has few giant steps." % (RIBS[s], HOOPS[s]), "Jede Masse ist ein Seifenstück mit weichen Ecken; die Rippen sind auf höchstens %d mm geschwollen, die Bögen auf %d mm; die Gartentreppe hat wenige Riesenstufen." % (RIBS[s], HOOPS[s])) for s in RIBS}
SIMPLIFIED = [("The concrete skins and their EPS core are one bar per storey; the ribs of irregular height are twelve fat courses at one height round the house that stop beside every window; each loggia is a floor, a head, two bridge walls, four panes and a glass plate; the ball net is four cords and six thin hoops.", "Die Betonschalen und ihr EPS-Kern sind ein Riegel je Geschoss; die Rippen unregelmässiger Höhe sind zwölf dicke Lagen auf einer Höhe rund ums Haus, die neben jedem Fenster enden; jede Loggia ist ein Boden, ein Sturz, zwei Wandscheiben, vier Scheiben und eine Glasplatte; das Ballnetz sind vier Schnüre und sechs dünne Bögen."),
              ("Eight fatter courses of ribs; two wide panes per front, three on top with the sliding leaf; the hoops carry five purlins and no net.", "Acht dickere Rippenlagen; zwei breite Scheiben je Front, zuoberst drei mit dem Schiebeflügel; die Bögen tragen fünf Pfetten und kein Netz."),
              ("Four broad courses; each storey is one bar with one glass bubble at its tip; five hoops with three purlins.", "Vier breite Lagen; jedes Geschoss ist ein Riegel mit einer Glasblase an der Spitze; fünf Bögen mit drei Pfetten."),
              ("Three giant stripes, three windows per storey side at most, four hoops with the ridge.", "Drei Riesenstreifen, höchstens drei Fenster je Geschossseite, vier Bögen mit dem First.")]
OMITTED = [("Frames, linings, interior, most of the ribs and of the net, joists, footings.", "Rahmen, Laibungen, Innenraum, die meisten Rippen und der grösste Teil des Netzes, Balken, Fundamente."),
           ("Net, chairs, table and benches, fan, half of the court lines, most posts of the handrails.", "Netz, Stühle, Tisch und Bänke, Ventilator, die Hälfte der Spielfeldlinien, die meisten Pfosten der Handläufe."),
           ("Loggia parts, roof guard, handrails of the garden stair, veranda posts, the ribs of the uphill wall, the windows of bath, laundry, WC and headboard.", "Loggiateile, Dachbrüstung, Handläufe der Gartentreppe, Verandapfosten, die Rippen der Bergwand, die Fenster von Bad, Waschküche, WC und Kopfteil."),
           ("Lift overrun, heat pump, garden door, every handrail, the corridor windows.", "Liftaufbau, Wärmepumpe, Gartentür, alle Handläufe, die Flurfenster.")]


def build(scale):
    k = Hill("hillside-badminton-house", scale)
    k.inner, k.boards = ("ink", "drywall"), ("shade", "finish")
    {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    k.publish(ESSENCE, PROPORTIONS[scale], SIMPLIFIED, OMITTED)


for value in sys.argv[1:] or (50, 100, 200, 500):
    build(int(value))
