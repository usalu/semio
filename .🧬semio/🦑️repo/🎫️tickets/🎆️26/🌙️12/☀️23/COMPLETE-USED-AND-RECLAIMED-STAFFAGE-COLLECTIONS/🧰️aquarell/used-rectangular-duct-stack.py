"""🌬️ Aquarell sheet of the used rectangular duct stack: three open zinc ducts as pale blue bands with a ladder of flange frames, the bend with its dark mouth, ochre pallet, rust and sealant as traces."""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, FLAT, CROSS, text, soft, stroke, blob, cut, slab
from c_kit import arc
from garden import Garden

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH = "🧱️components/used-rectangular-duct-stack"
G, Z, W, A = "galvanised-steel", "zinc-plated-steel", "softwood", "sealant"
BLUE, GREY, PALE, COOL, PAPER = "ultramarine-pale", "neutral-tint", "neutral-tint-pale", "shadow-blue", "paper"
OCHRE, OCHRE2, RUST, SEPIA = "yellow-ochre-pale", "yellow-ochre", "burnt-sienna", "sepia"
D1, D2, D3, RED, BEND, PAL, TA, TB = "duct-1", "duct-2", "duct-3", "reducer", "bend", "pallet", "trapeze-a", "trapeze-b"
CX, CZ = 1.42, -0.25
NOTES = text("Three used galvanised ducts on a pallet painted wet: pale ultramarine panels in swayed pencil, a neutral touch low on the shadow side of each, the open flange frames as a ladder of bare paper, the mouth of the bend pooled dark behind its vanes, sienna at the cut rods, sealant as sepia dashes.",
             "Drei gebrauchte verzinkte Luftkanäle auf einer Palette, nass gemalt: helle Ultramarintafeln in geschwungenem Bleistift, je ein Neutraltupfer unten auf der Schattenseite,"
             " die offenen Flanschrahmen als Leiter aus blankem Papier, der Mund des Bogens dunkel hinter seinen Leitblechen, Siena an den abgetrennten Stangen, Dichtmasse als Sepiastriche.")


def quad(x0, x1, y0, y1, bow=(0, 0, 0, 0), at=.5):
    """▱ A hand-bowed four-corner wash: how far the bottom, right, top and left edges sway."""
    m, h = x0 + (x1 - x0) * at, y0 + (y1 - y0) * (1 - at)
    return [(x0, y0, K), (m, y0 + bow[0]), (x1, y0, K), (x1 + bow[1], h), (x1, y1, K), (m, y1 + bow[2]), (x0, y1, K), (x0 + bow[3], h)]


def smooth(points, steps=4):
    """🌊 The closed brush contour as a polygon for the model; `K` points stay corners."""
    out, n = [], len(points)
    for i in range(n):
        a, b, c, d = (points[(i + k) % n] for k in (-1, 0, 1, 2))
        out.append(b[:2])
        if len(b) > 2 and len(c) > 2: continue
        a, d = b if len(b) > 2 else a, c if len(c) > 2 else d
        for k in range(1, steps):
            t = k / steps
            out.append(tuple(.5 * (2 * b[j] + (c[j] - a[j]) * t + (2 * a[j] - 5 * b[j] + 4 * c[j] - d[j]) * t * t + (3 * b[j] - a[j] - 3 * c[j] + d[j]) * t ** 3) for j in (0, 1)))
    return out


def plate(p, i, bone, mat, sw, view, points, lo, hi, holes=(), role="body", tone=.85):
    """✂️ The contour of one view pushed through a thickness in the world: E_ along z, F_ along x, P_ along y."""
    o = p.s.bones[bone]["frame"]["o"]
    place = {E_: lambda q: (q[0] - o[0], q[1] - o[1]), F_: lambda q: (q[1] - o[1], q[0] - o[2]), P_: lambda q: (q[1] - o[2], q[0] - o[0])}[view]
    base = {E_: o[2], F_: o[0], P_: o[1]}[view]

    def turned(ring, sign):
        ring = [place(q) for q in ring]
        area = sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(ring, ring[1:] + ring[:1]))
        return ring if area * sign > 0 else ring[::-1]
    extra = {"holes": [[[round(c, 5) for c in q] for q in turned(smooth(h), -1)] for h in holes]} if holes else {}
    p.add(cut(i, bone, mat, sw, turned(smooth(points), 1), {E_: "xy", F_: "yz", P_: "zx"}[view], lo - base, hi - base, role=role, tone=tone, **extra))


def along(p, i, bone, mat, sw, *sections, role="body", tone=.85):
    """➡️ A soft panel running ahead: world sections (x, y, z, half z, half y, exponent)."""
    p.add(soft(i, bone, mat, sw, [(*p.local(bone, q[:3]), *q[3:]) for q in sections], rot=CROSS, role=role, tone=tone))


def up(p, i, bone, mat, sw, *sections, role="body", tone=.85):
    """⬆️ A soft block rising: world sections (x, y, z, half x, half z, exponent)."""
    p.add(soft(i, bone, mat, sw, [(*p.local(bone, q[:3]), *q[3:]) for q in sections], rot=FLAT, role=role, tone=tone))


def rod(p, i, bone, mat, sw, a, b, r, role="body", tone=.6):
    p.add(stroke(i, bone, mat, sw, p.local(bone, a), p.local(bone, b), r, r, role=role, tone=tone))


def bead(p, i, bone, mat, sw, at, radii, role="texture", tone=.6):
    p.add(blob(i, bone, mat, sw, p.local(bone, at), radii, role=role, tone=tone))


def curved(p, i, outer, inner, y0, y1, sw, role="body", tone=.85, steps=3):
    """🌙 A wall of the bend between two freehand arcs of (angle, radius)."""
    plate(p, i, BEND, G, sw, P_, [(*q, K) if k in (0, len(outer) - 1) else q for k, q in enumerate(arc(CX, CZ, outer))] + [(*q, K) if k in (0, len(inner) - 1) else q for k, q in enumerate(arc(CX, CZ, inner))], y0, y1, role=role, tone=tone)


def hem(p, path):
    """🌘 The turn-away of the bend seen from behind: one brush line of (angle, radius, height, half width) low round the outer wall."""
    points = [(x, y, z, q) for (x, z), (_, _, y, q) in zip(arc(CX, CZ, [w[:2] for w in path]), path)]
    p.tube("wall-shade", BEND, [(*p.local(BEND, w[:3]), w[3], w[3]) for w in points], GREY, G, .62, 0, line=False, views=(), tips=False)


def s50(p):
    s = p.s
    s.wash(E_, "skid", PAL, quad(.15, 1.35, 0, .024, (.002, 0, -.003, .002)), OCHRE, .9, 1)
    for i, (a, b, t) in enumerate(((.15, .296, .003), (.677, .822, -.003), (1.204, 1.35, .002))):
        s.wash(E_, "block-%d" % i, PAL, quad(a, b, .022, .1, (0, t, .001, -t)), OCHRE, .9, 1.2)
    s.glaze(E_, "block-touch-0", PAL, [(.225, .028), (.288, .026, K), (.29, .09, K), (.268, .062)], OCHRE2, .7, 1.4)
    s.glaze(E_, "block-touch-1", PAL, [(.735, .027), (.814, .026, K), (.815, .078), (.785, .05)], OCHRE2, .7, 1.4)
    s.glaze(E_, "block-touch-2", PAL, [(1.25, .027), (1.342, .026, K), (1.343, .095, K), (1.31, .07), (1.285, .045)], OCHRE2, .7, 1.4)
    s.glaze(E_, "block-core", PAL, [(1.31, .03), (1.34, .03, K), (1.341, .06), (1.326, .046)], SEPIA, .5, 1.5)
    s.wash(E_, "deck", PAL, quad(.15, 1.35, .1, .144, (-.003, .002, .002, -.003), .4), OCHRE, .9, 1.6)
    s.glaze(E_, "deck-touch", PAL, [(.55, .106), (1.0, .104), (1.34, .105, K), (1.342, .138, K), (1.2, .122), (.85, .12)], OCHRE2, .7, 1.7)
    s.pencil(E_, "deck-grain", PAL, [(.22, .124), (.42, .127), (.6, .123)], 1.8)
    for i, (b, x) in enumerate(((TA, .4), (TB, 1.1))):
        s.wash(E_, "rail-%d" % i, b, quad(x - .022, x + .022, .142, .167, (0, .001, .001, 0)), GREY, .65, 2)
    s.wash(E_, "d1", D1, quad(.012, 1.488, .165, .465, (.004, -.003, -.005, .002), .45), BLUE, .85, 3)
    s.wash(E_, "d2", D2, quad(.012, 1.488, .525, .825, (-.004, .002, .004, .003), .6), BLUE, .85, 3)
    s.wash(E_, "d3", D3, quad(.012, 1.488, .885, 1.185, (.005, .002, -.004, -.002), .4), BLUE, .85, 3)
    s.glaze(E_, "d1-label", D1, [(.2, .3), (.33, .294), (.44, .302), (.436, .36), (.44, .398), (.3, .404), (.203, .396), (.207, .35)], PAPER, .9, 3.2)
    s.pencil(E_, "d1-label-edge", D1, [(.205, .392), (.2, .3), (.3, .296)], 3.3)
    s.glaze(E_, "d1-dust", D1, [(.08, .176), (.3, .172), (.62, .177), (.56, .2), (.4, .191), (.24, .212), (.12, .196)], PALE, .8, 3.3)
    d1 = [(.42, .18), (.75, .172), (1.2, .174), (1.44, .18), (1.3, .215), (1.12, .25), (.9, .262), (.68, .235), (.52, .2)]
    d2 = [(.33, .54), (.8, .533), (1.2, .531), (1.466, .537, K), (1.47, .65), (1.44, .755), (1.36, .66), (1.2, .59), (.95, .558), (.6, .557)]
    d3 = [(1.17, 1.177), (1.466, 1.174, K), (1.471, 1.03), (1.466, .9, K), (1.28, .896), (1.36, .93), (1.41, 1.0), (1.405, 1.08), (1.33, 1.145)]
    s.glaze(E_, "d1-touch", D1, d1, GREY, .62, 3.4)
    s.glaze(E_, "d2-touch", D2, d2, GREY, .62, 3.4)
    s.glaze(E_, "d3-touch", D3, d3, GREY, .62, 3.4)
    s.glaze(E_, "d1-cool", D1, [(.78, .18), (1.27, .18), (1.12, .212), (.92, .224)], COOL, .75, 3.5)
    s.glaze(E_, "d2-cool", D2, [(1.05, .54), (1.46, .542, K), (1.463, .63), (1.3, .57)], COOL, .75, 3.5)
    s.glaze(E_, "d3-cool", D3, [(.03, 1.178, K), (.5, 1.18), (1.05, 1.178), (.9, 1.15), (.45, 1.163), (.032, 1.14)], COOL, .75, 3.5)
    s.glaze(E_, "d3-light", D3, [(.13, 1.04), (.25, 1.1), (.42, 1.115), (.5, 1.07), (.38, 1.02), (.22, 1.0)], PAPER, .8, 3.3)
    for b, y, u, v in ((D1, .165, .006, -.004), (D2, .525, -.005, .006), (D3, .885, .004, .005)):
        s.pencil(E_, b + "-break-a", b, [(.04, y + .285), (.75, y + .15 + u), (1.46, y + .018)], 3.6)
        s.pencil(E_, b + "-break-b", b, [(.04, y + .016), (.75, y + .15 + v), (1.46, y + .284)], 3.6)
    patch = quad(.85, 1.15, .575, .775, (.003, -.003, -.002, .003))
    s.glaze(E_, "patch-under", D2, patch, PAPER, .95, 3.7)
    s.wash(E_, "patch", D2, patch, PALE, .85, 3.8)
    s.glaze(E_, "patch-touch", D2, [(1.03, .585), (1.142, .584, K), (1.143, .7), (1.11, .64)], GREY, .6, 3.9)
    for i, (x, y) in enumerate(((.868, .758), (1.13, .757), (.87, .594), (1.0, .759))):
        s.glaze(E_, "rivet-%d" % i, D2, [(x - .009, y), (x, y - .009), (x + .009, y), (x, y + .009)], SEPIA, .5, 4)
    s.glaze(E_, "patch-rust", D2, [(1.12, .757), (1.139, .757), (1.142, .69), (1.133, .62), (1.124, .69)], RUST, .6, 3.95)
    s.glaze(E_, "patch-rust-low", D2, [(.86, .592), (.879, .592), (.877, .545), (.869, .53), (.862, .55)], RUST, .6, 3.95)
    for b, y, u in ((D1, .135, .002), (D2, .495, -.002), (D3, .855, .002)):
        s.wash(E_, b + "-rim-rear", b, quad(0, .019, y, y + .36, (0, u, 0, u)), BLUE, .9, 4.2)
        s.wash(E_, b + "-rim-front", b, quad(1.481, 1.5, y, y + .36, (0, -u, 0, -u)), BLUE, .9, 4.2)
        s.glaze(E_, b + "-rim-touch", b, [(1.485, y + .01, K), (1.4985, y + .008, K), (1.498, y + .3), (1.489, y + .2)], GREY, .65, 4.3)
    s.wash(E_, "red", RED, quad(.076, .545, 1.215, 1.515, (.003, 0, -.004, .002)), BLUE, .85, 5)
    red = [(.27, 1.228), (.4, 1.223), (.534, 1.226, K), (.537, 1.36), (.53, 1.49), (.485, 1.4), (.42, 1.3), (.35, 1.255)]
    s.glaze(E_, "red-touch", RED, red, GREY, .62, 5.1)
    s.pencil(E_, "red-break-a", RED, [(.09, 1.5), (.31, 1.37), (.53, 1.23)], 5.2)
    s.pencil(E_, "red-break-b", RED, [(.09, 1.23), (.31, 1.36), (.53, 1.502)], 5.2)
    s.wash(E_, "red-rim-large", RED, quad(.06, .079, 1.185, 1.545, (0, .002, 0, .002)), BLUE, .9, 5.3)
    s.wash(E_, "red-rim-small", RED, quad(.541, .56, 1.185, 1.545, (0, -.002, 0, -.002)), BLUE, .9, 5.3)
    s.glaze(E_, "red-rim-touch", RED, [(.545, 1.195, K), (.558, 1.193, K), (.5575, 1.48), (.549, 1.36)], GREY, .65, 5.4)
    s.wash(E_, "neck", BEND, quad(1.34, 1.455, 1.215, 1.515, (.002, 0, -.002, 0)), BLUE, .85, 5)
    s.glaze(E_, "neck-touch", BEND, [(1.4, 1.224), (1.447, 1.222, K), (1.449, 1.45), (1.43, 1.36)], GREY, .62, 5.1)
    s.wash(E_, "throat", BEND, quad(.712, 1.328, 1.208, 1.522), PALE, .9, 5, role="texture")
    s.glaze(E_, "throat-dark", BEND, [(.722, 1.218, K), (.95, 1.222), (1.06, 1.27), (1.13, 1.39), (1.24, 1.45), (1.316, 1.47), (1.318, 1.514, K), (1.0, 1.51), (.722, 1.512, K), (.726, 1.36)], GREY, .7, 5.1)
    s.glaze(E_, "throat-core", BEND, [(.728, 1.31), (.79, 1.3), (.835, 1.41), (.93, 1.475), (.98, 1.505), (.73, 1.506, K)], SEPIA, .5, 5.2)
    for i, (x, d) in enumerate(((1.2, .003), (1.06, -.004), (.9, .003))):
        s.wash(E_, "vane-%d" % i, BEND, quad(x - .01, x + .01, 1.214, 1.516, (0, d, 0, d)), PAPER, .95, 5.3)
    s.wash(E_, "mouth-side", BEND, quad(.69, 1.35, 1.185, 1.545, (.003, .002, -.003, -.002)), BLUE, .9, 5.5, holes=[quad(.721, 1.319, 1.216, 1.514, (-.002, .002, .003, -.002))])
    s.glaze(E_, "mouth-side-touch", BEND, [(.95, 1.19), (1.344, 1.19, K), (1.345, 1.46), (1.332, 1.51), (1.325, 1.35), (1.323, 1.21, K), (1.1, 1.207)], GREY, .62, 5.6)
    s.glaze(E_, "seal-side", BEND, [(.81, 1.527), (.95, 1.522), (1.09, 1.526), (1.08, 1.538), (.96, 1.535), (.83, 1.54)], SEPIA, .5, 5.7)
    s.wash(E_, "bend-rim", BEND, quad(1.452, 1.47, 1.185, 1.545, (0, -.002, 0, -.002)), BLUE, .9, 5.6)
    for i, (b, x, d) in enumerate(((TA, .4, .003), (TB, 1.1, -.004))):
        s.wash(E_, "rod-%d" % i, b, [(x - .008, .165, K), (x + .008, .165, K), (x + .008 + d, .4), (x + .008, .612, K), (x - .008, .615, K), (x - .008 + d, .4)], GREY, .7, 7, role="texture")
        s.glaze(E_, "nut-%d" % i, b, [(x - .015, .168, K), (x + .015, .167, K), (x + .014, .184, K), (x - .014, .185, K)], SEPIA, .5, 7.1)
        s.glaze(E_, "cut-%d" % i, b, [(x - .009, .616), (x + .009, .614), (x + .011, .575), (x + .001, .545), (x - .009, .58)], RUST, .7, 7.2)
    for i, (a, b, t) in enumerate(((-.4, -.3, .003), (-.0725, .0725, -.003), (.3, .4, .002))):
        s.wash(F_, "foot-%d" % i, PAL, quad(a, b, 0, .1, (.001, t, 0, -t)), OCHRE, .9, 1)
        s.glaze(F_, "foot-touch-%d" % i, PAL, [(a + .045, .006), (b - .006, .005, K), (b - .006, .092, K), (b - .026, .06), (b - .04, .03)], OCHRE2, .7, 1.1)
        s.pencil(F_, "foot-line-%d" % i, PAL, [(a + .004, .023), ((a + b) / 2, .024), (b - .004, .022)], 1.2)
    s.glaze(F_, "foot-core", PAL, [(.365, .03), (.393, .03, K), (.393, .075), (.38, .055)], SEPIA, .5, 1.3)
    s.wash(F_, "deck-end", PAL, quad(-.4, .4, .1, .144, (.002, .002, -.002, -.002)), OCHRE, .9, 1.5)
    s.glaze(F_, "deck-end-touch", PAL, [(-.1, .105), (.393, .104, K), (.394, .138, K), (.25, .124), (.05, .12)], OCHRE2, .7, 1.6)
    for i, (a, b) in enumerate(((-.4, -.322), (.322, .4))):
        s.wash(F_, "rail-end-%d" % i, TB, quad(a, b, .142, .167, (0, 0, .001, 0)), GREY, .65, 2)
    for i, (w, d) in enumerate(((-.36, .003), (.36, -.003))):
        s.wash(F_, "rod-f-%d" % i, TB, [(w - .008, .165, K), (w + .008, .165, K), (w + .008 + d, .4), (w + .008, .612, K), (w - .008, .615, K), (w - .008 + d, .4)], GREY, .7, 2.2, role="texture")
        s.glaze(F_, "nut-f-%d" % i, TB, [(w - .015, .168, K), (w + .015, .167, K), (w + .014, .184, K), (w - .014, .185, K)], SEPIA, .5, 2.3)
        s.glaze(F_, "cut-f-%d" % i, TB, [(w - .009, .616), (w + .009, .614), (w + .011, .58), (w, .55), (w - .009, .585)], RUST, .7, 2.4)
    s.wash(F_, "red-behind", RED, quad(-.33, -.298, 1.187, 1.543, (0, 0, 0, .002)), BLUE, .9, 3)
    s.wash(F_, "heel", BEND, quad(-.29, -.175, 1.212, 1.518, (.002, 0, -.002, 0)), BLUE, .85, 3.4)
    s.wash(F_, "side-rim", BEND, quad(-.304, -.286, 1.185, 1.545, (0, .002, 0, .002)), BLUE, .9, 3.5)
    s.wash(F_, "mouth", BEND, quad(-.158, .458, 1.208, 1.522), PALE, .9, 3.4, role="texture")
    s.glaze(F_, "mouth-dark", BEND, [(-.146, 1.222, K), (-.02, 1.225), (.03, 1.31), (.1, 1.4), (.25, 1.44), (.446, 1.455), (.447, 1.512, K), (.1, 1.51), (-.146, 1.512, K), (-.142, 1.36)], GREY, .7, 3.5)
    s.glaze(F_, "mouth-core", BEND, [(-.142, 1.35), (-.09, 1.36), (-.05, 1.44), (.05, 1.48), (.1, 1.505), (-.14, 1.506, K)], SEPIA, .5, 3.6)
    s.wash(F_, "leaf-0", BEND, quad(-.04, -.02, 1.214, 1.516, (0, .003, 0, .003)), PAPER, .95, 3.7)
    s.wash(F_, "leaf-1", BEND, [(.1, 1.214, K), (.12, 1.215), (.143, 1.217, K), (.137, 1.3), (.15, 1.38), (.14, 1.45), (.146, 1.516, K), (.12, 1.514), (.1, 1.516, K), (.106, 1.36)], PAPER, .95, 3.7)
    s.glaze(F_, "leaf-bent", BEND, [(.128, 1.22), (.142, 1.22, K), (.135, 1.3), (.147, 1.38), (.137, 1.45), (.143, 1.51, K), (.13, 1.505), (.123, 1.36)], COOL, .8, 3.8)
    s.wash(F_, "leaf-2", BEND, quad(.26, .28, 1.214, 1.516, (0, -.003, 0, -.003)), PAPER, .95, 3.7)
    ring = quad(-.18, .48, 1.185, 1.545, (.002, -.002, -.003, .002))
    hole = quad(-.149, .449, 1.216, 1.514, (.003, -.002, -.002, .003))
    s.wash(F_, "mouth-ring", BEND, ring, BLUE, .9, 4, holes=[hole])
    s.glaze(F_, "mouth-ring-touch", BEND, [(.1, 1.19), (.474, 1.19, K), (.475, 1.42), (.462, 1.5), (.455, 1.35), (.453, 1.21, K), (.25, 1.207)], GREY, .62, 4.1)
    s.glaze(F_, "seal-front-0", BEND, [(.02, 1.526), (.18, 1.522), (.33, 1.527), (.31, 1.539), (.17, 1.535), (.04, 1.54)], SEPIA, .5, 4.2)
    s.glaze(F_, "seal-front-1", BEND, [(-.1, 1.191), (-.02, 1.19), (.06, 1.193), (.04, 1.205), (-.08, 1.204)], SEPIA, .5, 4.2)
    frames = {D1: (quad(-.33, .33, .135, .495, (.003, -.002, -.002, .003)), quad(-.299, .299, .166, .464, (-.002, .003, .004, -.003))),
              D2: (quad(-.33, .33, .495, .855, (-.002, .002, .003, -.002), .4), quad(-.299, .299, .526, .824, (.004, -.002, -.003, .003), .6)),
              D3: (quad(-.33, .33, .855, 1.215, (.002, .002, -.003, .002), .6), quad(-.299, .299, .886, 1.184, (-.003, -.003, .003, -.002), .4))}
    legs = {D1: [(-.12, .14), (.324, .14, K), (.325, .4), (.31, .47), (.304, .3), (.303, .16, K), (.1, .158)],
            D2: [(-.28, .501), (.1, .5), (.324, .5, K), (.325, .69), (.312, .74), (.304, .62), (.303, .521, K), (.0, .518)],
            D3: [(.04, .861), (.324, .86, K), (.325, 1.15), (.312, 1.2), (.304, 1.05), (.303, .88, K), (.2, .877)]}
    skies = {D1: [(-.294, .455, K), (.1, .457), (.27, .455), (.05, .43), (-.2, .41), (-.27, .3), (-.292, .24)],
             D2: [(-.294, .815, K), (-.05, .817), (.12, .814), (-.1, .79), (-.235, .755), (-.275, .64), (-.293, .57)],
             D3: [(-.294, 1.175, K), (.0, 1.177), (.29, 1.174, K), (.22, 1.14), (-.05, 1.15), (-.22, 1.12), (-.27, 1.02), (-.293, .95)]}
    for z, b in ((5, D1), (5.4, D3), (5.8, D2)):
        outer, inner = frames[b]
        s.glaze(F_, b + "-sky", b, skies[b], COOL, .8, z - .3)
        s.wash(F_, b + "-frame-under", b, outer, PAPER, .95, z - .1, role="texture", holes=[inner])
        s.wash(F_, b + "-frame", b, outer, BLUE, .9, z, holes=[inner])
        s.glaze(F_, b + "-frame-touch", b, legs[b], GREY, .62, z + .1)
    for i, (b, y, a, c) in enumerate(((D1, .481, -.25, .02), (D1, .15, .1, .27), (D2, .509, -.31, -.12), (D3, 1.2, -.05, .28))):
        s.glaze(F_, "seal-%d" % i, b, [(a, y - .005), ((a + c) / 2, y - .008), (c, y - .004), (c - .02, y + .007), ((a + c) / 2, y + .004), (a + .02, y + .008)], SEPIA, .5, 6.2)
        p.add(slab("seal-%d" % i, b, A, SEPIA, (.006, .013, c - a), p.local(b, (1.504, y, (a + c) / 2)), role="texture", tone=.5, round=.002))
    s.wash(P_, "deck-right", PAL, quad(.15, 1.35, -.4, -.3, (.003, .002, 0, -.002)), OCHRE, .9, 1)
    s.wash(P_, "deck-left", PAL, quad(.15, 1.35, .3, .4, (0, -.002, -.003, .002)), OCHRE, .9, 1)
    s.glaze(P_, "deck-right-touch", PAL, [(.6, -.394), (1.0, -.396), (1.343, -.394, K), (1.344, -.335), (1.2, -.36), (.9, -.375)], OCHRE2, .7, 1.1)
    s.glaze(P_, "deck-left-touch", PAL, [(1.2, .335), (1.343, .332, K), (1.344, .39), (1.3, .37)], OCHRE2, .7, 1.1)
    s.pencil(P_, "grain-0", PAL, [(.18, -.37), (.45, -.374), (.62, -.368)], 1.2)
    s.pencil(P_, "grain-1", PAL, [(.5, .37), (.75, .366), (.98, .371)], 1.2)
    for i, (b, x) in enumerate(((TA, .4), (TB, 1.1))):
        s.wash(P_, "rail-%d" % i, b, quad(x - .021, x + .021, -.4, .4, (0, .002, 0, .002)), GREY, .65, 2)
        for j, w in enumerate((-.36, .36)):
            s.glaze(P_, "rod-p-%d-%d" % (i, j), b, [(x - .012, w), (x, w - .012), (x + .012, w), (x, w + .012)], RUST, .8, 2.2)
    low = quad(.0, 1.5, -.3, .3, (.003, -.002, -.004, .002))
    s.wash(P_, "d2-top", D2, low, BLUE, .85, 3)
    s.glaze(P_, "d2-top-touch", D2, [(.8, -.29), (1.2, -.292), (1.47, -.288, K), (1.473, -.05), (1.42, .02), (1.33, -.12), (1.1, -.22)], GREY, .62, 3.1)
    s.wash(P_, "d2-top-rear", D2, quad(0, .019, -.33, .33, (0, .002, 0, .002)), BLUE, .9, 3.2)
    s.wash(P_, "d2-top-front", D2, quad(1.481, 1.5, -.33, .33, (0, -.002, 0, -.002)), BLUE, .9, 3.2)
    for k in range(3):
        s.glaze(P_, "d3-top-under-%d" % k, D3, quad(.0, 1.5, -.33, .33), PAPER, .95, 4 + k / 10)
    s.wash(P_, "d3-top", D3, quad(.0, 1.5, -.3, .3, (-.003, .002, .003, -.002), .4), BLUE, .85, 4.4)
    top3 = [(.36, -.288), (.6, -.291), (.9, -.29), (.83, -.23), (.74, -.1), (.68, .06), (.63, .02), (.62, -.12), (.52, -.22)]
    s.glaze(P_, "d3-top-touch", D3, top3, GREY, .62, 4.5)
    s.glaze(P_, "d3-top-dust", D3, [(.6, .2), (.72, .13), (.78, .22), (.86, .28), (.7, .285), (.61, .27)], PALE, .85, 4.5)
    s.wash(P_, "d3-top-rear", D3, quad(0, .019, -.33, .33, (0, .002, 0, .002)), BLUE, .9, 4.6)
    s.wash(P_, "d3-top-front", D3, quad(1.481, 1.5, -.33, .33, (0, -.002, 0, -.002)), BLUE, .9, 4.6)
    trap = [(.066, -.3, K), (.31, -.247), (.555, -.2, K), (.552, .02), (.555, .2, K), (.31, .253), (.066, .3, K), (.069, 0)]
    s.glaze(P_, "red-top-under", RED, trap, PAPER, .95, 5)
    s.wash(P_, "red-top", RED, trap, BLUE, .85, 5.1)
    redtop = [(.2, -.255), (.36, -.225), (.538, -.19, K), (.54, -.02), (.52, .1), (.47, -.04), (.4, -.14), (.3, -.205)]
    s.glaze(P_, "red-top-touch", RED, redtop, GREY, .62, 5.2)
    s.pencil(P_, "red-top-a", RED, [(.08, .28), (.31, .01), (.545, -.185)], 5.3)
    s.pencil(P_, "red-top-b", RED, [(.08, -.28), (.31, -.008), (.545, .188)], 5.3)
    s.wash(P_, "red-top-large", RED, quad(.06, .079, -.33, .33, (0, .002, 0, .002)), BLUE, .9, 5.4)
    s.wash(P_, "red-top-small", RED, quad(.541, .56, -.23, .23, (0, -.002, 0, -.002)), BLUE, .9, 5.4)
    cheek = [(1.465, .45, K), (1.42, .45)] + arc(CX, CZ, [(102, .698), (115, .703), (128, .699), (141, .702), (154, .698), (167, .701)]) + [(.72, -.25), (.72, -.297, K), (1.02, -.3), (1.32, -.297, K), (1.32, -.25)] + arc(CX, CZ, [(157, .102), (135, .1), (112, .101)]) + [(1.42, -.15), (1.465, -.15, K), (1.463, .15)]
    for k in range(2):
        s.glaze(P_, "cheek-under-%d" % k, BEND, cheek, PAPER, .95, 6 + k / 10)
    s.wash(P_, "cheek", BEND, cheek, BLUE, .85, 6.3)
    crescent = arc(CX, CZ, [(91, .35), (106, .31), (122, .3), (140, .27), (158, .31), (175, .4)]) + [(1.0, -.29), (1.31, -.289, K)] + arc(CX, CZ, [(168, .112), (146, .113), (124, .112), (100, .113)]) + [(1.452, -.138, K), (1.454, .04)]
    s.glaze(P_, "cheek-touch", BEND, crescent, GREY, .62, 6.4)
    s.glaze(P_, "cheek-cool", BEND, arc(CX, CZ, [(100, .688), (118, .69), (134, .687), (150, .69), (140, .645), (122, .63), (106, .655)]), COOL, .75, 6.4)
    s.glaze(P_, "cheek-light", BEND, arc(CX, CZ, [(150, .55), (163, .59), (172, .54), (165, .46), (154, .48)]), PAPER, .8, 6.4)
    for k, w in enumerate(([(94, .222), (120, .218), (150, .221), (176, .219)], [(93, .362), (115, .357), (145, .362), (177, .36)], [(95, .519), (118, .523), (148, .518), (175, .521)])):
        s.pencil(P_, "vane-line-%d" % k, BEND, arc(CX, CZ, w), 6.5)
    s.wash(P_, "cheek-front", BEND, quad(1.451, 1.47, -.18, .48, (0, -.002, 0, -.002)), BLUE, .9, 6.6)
    s.wash(P_, "cheek-side", BEND, quad(.69, 1.35, -.304, -.285, (.002, 0, .002, 0)), BLUE, .9, 6.6)
    s.ground(E_, "ground", "floor", [(-.12, 0), (.5, .008), (1.35, 0), (1.72, -.01), (1.3, -.03), (.4, -.027), (-.05, -.022)])
    s.ground(F_, "ground", "floor", [(-.55, 0), (0, .008), (.52, 0), (.72, -.012), (.2, -.03), (-.42, -.025)])
    s.ground(P_, "ground", "floor", [(1.05, -.43), (1.36, -.42), (1.53, -.2), (1.68, -.36), (1.56, -.52), (1.2, -.54)])
    for i, (a, b) in enumerate(((-.4, -.255), (-.214, -.114), (-.0725, .0725), (.114, .214), (.255, .4))):
        w, h = (a + b) / 2, (b - a) / 2
        along(p, "board-%d" % i, PAL, W, OCHRE if i != 3 else OCHRE2, (.15, .133, w, h, .011, 8), (.7, .131 + .001 * (i % 2), w + .002, h - .002, .011, 8), (1.35, .133, w, h, .011, 8))
    for i, x in enumerate((.2225, .75, 1.2775)):
        up(p, "cross-%d" % i, PAL, W, OCHRE2, (x, .101, 0, .0725, .396, 10), (x + .002, .121, 0, .071, .395, 10), role="texture", tone=.7)
        for j, (w, h) in enumerate(((-.35, .05), (0, .0725), (.35, .05))):
            up(p, "block-%d-%d" % (i, j), PAL, W, OCHRE, (x, .02, w, .0725, h, 8), (x + .002, .06, w - .001, .071, h - .002, 8), (x, .1, w, .0725, h, 8))
    for i, (w, h) in enumerate(((-.35, .05), (0, .0725), (.35, .05))):
        along(p, "skid-%d" % i, PAL, W, OCHRE, (.15, .011, w, h, .011, 8), (.7, .0115, w - .002, h - .002, .011, 8), (1.35, .011, w, h, .011, 8))
    plate(p, "block-shade-0", PAL, W, OCHRE2, E_, [(.225, .028), (.288, .026, K), (.29, .09, K), (.268, .062)], -.404, -.396, role="texture", tone=.7)
    plate(p, "block-shade-1", PAL, W, OCHRE2, E_, [(.735, .027), (.814, .026, K), (.815, .078), (.785, .05)], -.404, -.396, role="texture", tone=.7)
    plate(p, "block-shade-2", PAL, W, OCHRE2, E_, [(1.25, .027), (1.342, .026, K), (1.343, .095, K), (1.31, .07), (1.285, .045)], -.404, -.396, role="texture", tone=.7)
    for b, x in ((TA, .4), (TB, 1.1)):
        p.add(slab(b + "-rail", b, Z, GREY, (.041, .021, .8), p.local(b, (x, .1545, 0)), tone=.65, round=.004))
        for side, w in (("right", -.36), ("left", .36)):
            rod(p, "%s-rod-%s" % (b, side), b, Z, GREY, (x, .165, w), (x + .003, .607, w), .008)
            bead(p, "%s-nut-%s" % (b, side), b, Z, SEPIA, (x, .175, w), (.015, .01, .015), tone=.5)
            bead(p, "%s-cut-%s" % (b, side), b, Z, RUST, (x + .003, .6, w), (.0115, .016, .0115), tone=.7)
    shells = {D1: (.165, (.003, -.004)), D2: (.525, (-.004, .003)), D3: (.885, (.004, .002))}
    for b, (y, (u, v)) in shells.items():
        along(p, b + "-floor", b, G, BLUE, (.004, y + .006, 0, .299, .006, 10), (.7, y + .006, 0, .297, .006, 10), (1.496, y + .006, 0, .299, .006, 10))
        along(p, b + "-roof", b, G, BLUE, (.004, y + .294, 0, .299, .006, 10), (.8, y + .292, 0, .298, .007, 10), (1.496, y + .294, 0, .299, .006, 10))
        along(p, b + "-right", b, G, BLUE, (.004, y + .15, -.294, .006, .15, 10), (.6, y + .15 + u, -.292 + u, .006, .147, 10), (1.1, y + .15, -.294, .006, .148, 10), (1.496, y + .15, -.294, .006, .15, 10))
        along(p, b + "-left", b, G, BLUE, (.004, y + .15, .294, .006, .15, 10), (.8, y + .15 + v, .292 + v / 2, .006, .147, 10), (1.496, y + .15, .294, .006, .15, 10))
        plate(p, b + "-frame-rear", b, G, BLUE, F_, frames[b][0], 0, .018, holes=[frames[b][1]], tone=.9)
        plate(p, b + "-frame-front", b, G, BLUE, F_, frames[b][0], 1.482, 1.5, holes=[frames[b][1]], tone=.9)
        plate(p, b + "-legs", b, G, GREY, F_, legs[b], 1.498, 1.504, role="texture", tone=.62)
    plate(p, "d1-shade", D1, G, GREY, E_, d1, -.308, -.298, role="texture", tone=.62)
    plate(p, "d2-shade", D2, G, GREY, E_, d2, -.308, -.298, role="texture", tone=.62)
    plate(p, "d3-shade", D3, G, GREY, E_, d3, -.308, -.298, role="texture", tone=.62)
    plate(p, "d1-shade-left", D1, G, GREY, E_, [(.03, .18, K), (.4, .175), (.62, .182), (.42, .22), (.2, .29), (.032, .41)], .298, .306, role="texture", tone=.62)
    plate(p, "d2-shade-left", D2, G, GREY, E_, [(.03, .54, K), (.6, .534), (1.05, .54), (.7, .57), (.3, .61), (.033, .7)], .298, .306, role="texture", tone=.62)
    plate(p, "d3-shade-left", D3, G, GREY, E_, [(.03, .9, K), (.3, .895), (.5, .902), (.33, .96), (.16, 1.07), (.032, 1.15)], .298, .306, role="texture", tone=.62)
    plate(p, "d1-label", D1, G, PAPER, E_, [(.2, .3), (.33, .294), (.44, .302), (.436, .36), (.44, .398), (.3, .404), (.203, .396), (.207, .35)], -.304, -.298, role="texture", tone=.9)
    plate(p, "d3-roof-shade", D3, G, GREY, P_, top3, 1.183, 1.191, role="texture", tone=.62)
    plate(p, "patch", D2, G, PALE, E_, patch, -.315, -.298, tone=.85)
    plate(p, "patch-shade", D2, G, GREY, E_, [(1.03, .585), (1.142, .584, K), (1.143, .7), (1.11, .64)], -.319, -.313, role="texture")
    bead(p, "patch-rust", D2, G, RUST, (1.131, .7, -.316), (.012, .062, .006))
    bead(p, "patch-rust-low", D2, G, RUST, (.869, .565, -.313), (.012, .036, .007))
    plate(p, "red-floor", RED, G, BLUE, P_, trap, 1.215, 1.227)
    plate(p, "red-roof", RED, G, BLUE, P_, trap, 1.503, 1.515)
    along(p, "red-right", RED, G, BLUE, (.066, 1.365, -.293, .007, .15, 10), (.31, 1.366, -.24, .007, .147, 10), (.555, 1.365, -.194, .007, .15, 10))
    along(p, "red-left", RED, G, BLUE, (.066, 1.365, .293, .007, .15, 10), (.31, 1.363, .246, .007, .147, 10), (.555, 1.365, .194, .007, .15, 10))
    along(p, "red-shade", RED, G, GREY, (.25, 1.236, -.262, .006, .008, 6), (.36, 1.252, -.241, .007, .025, 6), (.45, 1.295, -.221, .007, .07, 6), (.51, 1.34, -.209, .007, .115, 6), (.538, 1.36, -.205, .006, .13, 6), role="texture", tone=.62)
    plate(p, "red-roof-shade", RED, G, GREY, P_, redtop, 1.513, 1.521, role="texture", tone=.62)
    plate(p, "red-ring-large", RED, G, BLUE, F_, quad(-.33, .33, 1.185, 1.545, (.002, -.002, -.002, .002)), .06, .078, holes=[quad(-.299, .299, 1.216, 1.514, (.002, 0, -.003, .002))], tone=.9)
    plate(p, "red-ring-small", RED, G, BLUE, F_, quad(-.23, .23, 1.185, 1.545, (.002, -.002, -.002, .002)), .542, .56, holes=[quad(-.199, .199, 1.216, 1.514, (.002, 0, -.003, .002))], tone=.9)
    plate(p, "cheek-low", BEND, G, BLUE, P_, cheek, 1.215, 1.227)
    plate(p, "cheek-high", BEND, G, BLUE, P_, cheek, 1.503, 1.515)
    curved(p, "wall-out", [(87, .7), (102, .698), (115, .703), (128, .699), (141, .702), (154, .698), (167, .701), (183, .7)], [(183, .688), (167, .689), (154, .686), (141, .69), (128, .687), (115, .691), (102, .686), (87, .688)], 1.22, 1.51, BLUE)
    curved(p, "wall-in", [(70, .112), (112, .113), (135, .112), (157, .114), (200, .112)], [(200, .1), (157, .102), (135, .1), (112, .101), (70, .1)], 1.22, 1.51, BLUE)
    curved(p, "wall-dark", [(96, .686), (115, .688), (130, .685), (150, .686), (172, .686)], [(172, .67), (150, .668), (130, .671), (115, .67), (96, .672)], 1.24, 1.5, GREY, role="texture", tone=.7)
    hem(p, [(100, .7, 1.232, .006), (112, .699, 1.25, .018), (128, .698, 1.268, .034), (145, .7, 1.258, .026), (166, .7, 1.236, .007)])
    curved(p, "vane-a", [(90, .226), (120, .225), (150, .227), (180, .226)], [(180, .214), (150, .214), (120, .213), (90, .214)], 1.226, 1.504, PAPER, tone=.95)
    curved(p, "vane-b", [(88, .402), (97, .372), (115, .364), (145, .367), (180, .366)], [(180, .354), (145, .355), (115, .352), (97, .359), (88, .389)], 1.226, 1.504, PAPER, tone=.95)
    curved(p, "vane-c", [(90, .526), (118, .528), (148, .525), (180, .526)], [(180, .514), (148, .512), (118, .516), (90, .514)], 1.226, 1.504, PAPER, tone=.95)
    plate(p, "bend-ring-front", BEND, G, BLUE, F_, ring, 1.452, 1.47, holes=[hole], tone=.9)
    plate(p, "bend-ring-side", BEND, G, BLUE, E_, quad(.69, 1.35, 1.185, 1.545, (.003, .002, -.003, -.002)), -.303, -.285, holes=[quad(.721, 1.319, 1.216, 1.514, (-.002, .002, .003, -.002))], tone=.9)
    plate(p, "bend-legs-front", BEND, G, GREY, F_, [(.1, 1.19), (.474, 1.19, K), (.475, 1.42), (.462, 1.5), (.455, 1.35), (.453, 1.21, K), (.25, 1.207)], 1.468, 1.475, role="texture", tone=.62)
    plate(p, "bend-legs-side", BEND, G, GREY, E_, [(.95, 1.19), (1.344, 1.19, K), (1.345, 1.46), (1.332, 1.51), (1.325, 1.35), (1.323, 1.21, K), (1.1, 1.207)], -.309, -.301, role="texture", tone=.62)
    plate(p, "cheek-shade", BEND, G, GREY, P_, crescent, 1.513, 1.521, role="texture", tone=.62)
    p.add(slab("seal-side", BEND, A, SEPIA, (.27, .013, .006), p.local(BEND, (.95, 1.53, -.305)), role="texture", tone=.5, round=.002))
    p.add(slab("seal-front-0", BEND, A, SEPIA, (.006, .013, .3), p.local(BEND, (1.473, 1.531, .175)), role="texture", tone=.5, round=.002))
    p.add(slab("seal-front-1", BEND, A, SEPIA, (.006, .012, .15), p.local(BEND, (1.473, 1.198, -.02)), role="texture", tone=.5, round=.002))


def s100(p):
    s = p.s
    for i, (a, b, t) in enumerate(((.15, .3, .004), (.675, .825, -.004), (1.2, 1.35, .003))):
        s.wash(E_, "block-%d" % i, PAL, quad(a, b, 0, .102, (.001, t, 0, -t)), OCHRE, .9, 1)
        s.glaze(E_, "block-touch-%d" % i, PAL, [(b - .09 + .01 * i, .008), (b - .01, .007, K), (b - .01, .09, K), (b - .04, .055)], OCHRE2, .7, 1.1)
    s.wash(E_, "deck", PAL, quad(.15, 1.35, .1, .144, (-.004, .003, .002, -.003), .4), OCHRE, .9, 1.4)
    s.glaze(E_, "deck-touch", PAL, [(.7, .106), (1.338, .105, K), (1.34, .138, K), (1.0, .126)], OCHRE2, .7, 1.5)
    s.wash(E_, "d1", D1, quad(.015, 1.485, .165, .462, (.005, -.004, -.006, .003), .4), BLUE, .85, 3)
    s.wash(E_, "d2", D2, quad(.015, 1.485, .528, .822, (-.004, .003, .005, .003), .6), BLUE, .85, 3)
    s.wash(E_, "d3", D3, quad(.015, 1.485, .888, 1.185, (.005, .003, -.005, -.003), .45), BLUE, .85, 3)
    d1 = [(.5, .185), (1.0, .178), (1.42, .184), (1.25, .235), (1.0, .268), (.75, .24)]
    d2 = [(.45, .546), (1.0, .541), (1.455, .545, K), (1.458, .7), (1.42, .775), (1.33, .66), (1.1, .59), (.8, .578)]
    d3 = [(1.08, 1.168), (1.455, 1.166, K), (1.46, 1.02), (1.455, .905, K), (1.23, .9), (1.34, .95), (1.385, 1.04), (1.33, 1.12)]
    for b, q in ((D1, d1), (D2, d2), (D3, d3)):
        s.glaze(E_, b + "-touch", b, q, GREY, .62, 3.4)
        plate(p, b + "-shade", b, G, GREY, E_, q, -.316, -.296, role="texture", tone=.62)
    s.glaze(E_, "d3-cool", D3, [(1.28, 1.157), (1.445, 1.154, K), (1.446, 1.02), (1.41, 1.1)], COOL, .75, 3.5)
    s.pencil(E_, "d1-break", D1, [(.06, .44), (.7, .32), (1.4, .185)], 3.6)
    s.pencil(E_, "d2-break", D2, [(.06, .55), (.7, .67), (1.42, .8)], 3.6)
    s.pencil(E_, "d3-break", D3, [(.06, 1.16), (.75, 1.03), (1.42, .91)], 3.6)
    patch = quad(.85, 1.15, .575, .775, (.004, -.004, -.003, .003))
    s.glaze(E_, "patch-under", D2, patch, PAPER, .95, 3.7)
    s.wash(E_, "patch", D2, patch, PALE, .8, 3.8)
    s.glaze(E_, "patch-rust", D2, [(1.1, .77), (1.135, .765), (1.14, .68), (1.12, .6), (1.105, .69)], RUST, .6, 3.9)
    for b, y, u in ((D1, .135, .003), (D2, .495, -.003), (D3, .855, .003)):
        s.wash(E_, b + "-rim-rear", b, quad(0, .032, y, y + .36, (0, u, 0, u)), BLUE, .95, 4.2, role="texture")
        s.wash(E_, b + "-rim-front", b, quad(1.468, 1.5, y, y + .36, (0, -u, 0, -u)), GREY, .5, 4.2, role="texture")
    s.wash(E_, "red", RED, quad(.06, .56, 1.2, 1.53, (.004, -.003, -.005, .003)), BLUE, .85, 5)
    s.glaze(E_, "red-touch", RED, [(.3, 1.222), (.54, 1.216, K), (.544, 1.44), (.52, 1.5), (.46, 1.36), (.39, 1.26)], GREY, .62, 5.1)
    s.wash(E_, "red-rim-large", RED, quad(.06, .092, 1.185, 1.545, (0, .003, 0, .003)), BLUE, .95, 5.3, role="texture")
    s.wash(E_, "red-rim-small", RED, quad(.528, .56, 1.185, 1.545, (0, -.003, 0, -.003)), BLUE, .95, 5.3, role="texture")
    s.wash(E_, "neck", BEND, quad(1.33, 1.47, 1.19, 1.54, (.003, -.003, -.003, 0)), BLUE, .85, 5)
    s.wash(E_, "throat", BEND, quad(.712, 1.328, 1.208, 1.522), PALE, .9, 5, role="texture")
    s.glaze(E_, "throat-dark", BEND, [(.725, 1.222, K), (.95, 1.226), (1.07, 1.3), (1.16, 1.42), (1.31, 1.46), (1.314, 1.51, K), (1.0, 1.506), (.725, 1.51, K)], GREY, .7, 5.1)
    s.glaze(E_, "throat-core", BEND, [(.73, 1.32), (.8, 1.32), (.86, 1.43), (.96, 1.5), (.735, 1.503, K)], SEPIA, .5, 5.2)
    for i, (x, d) in enumerate(((1.2, .004), (1.05, -.005), (.89, .004))):
        s.wash(E_, "vane-%d" % i, BEND, quad(x - .015, x + .015, 1.218, 1.512, (0, d, 0, d)), PAPER, .95, 5.3, role="texture")
    gate = quad(.69, 1.35, 1.185, 1.545, (.004, .003, -.004, -.003))
    sidehole = quad(.728, 1.312, 1.222, 1.508, (-.003, .003, .004, -.003))
    s.wash(E_, "mouth-side", BEND, gate, BLUE, .9, 5.5, holes=[sidehole])
    s.glaze(E_, "mouth-side-touch", BEND, [(1.0, 1.191), (1.343, 1.191, K), (1.344, 1.48), (1.33, 1.5), (1.32, 1.35), (1.317, 1.214, K), (1.15, 1.211)], GREY, .62, 5.6)
    for i, (b, x, d) in enumerate(((TA, .4, .004), (TB, 1.1, -.005))):
        s.wash(E_, "rod-%d" % i, b, [(x - .028, .13, K), (x + .028, .13, K), (x + .026, .17), (x + .014, .19), (x + .014 + d, .4), (x + .013, .612, K), (x - .013, .615, K), (x - .014 + d, .4), (x - .014, .19), (x - .026, .17)], GREY, .7, 7, role="texture")
        s.glaze(E_, "cut-%d" % i, b, [(x - .016, .618), (x + .016, .616), (x + .017, .57), (x, .54), (x - .015, .575)], RUST, .75, 7.2)
    for i, (a, b, t) in enumerate(((-.4, -.3, .003), (-.0725, .0725, -.004), (.3, .4, .003))):
        s.wash(F_, "foot-%d" % i, PAL, quad(a, b, 0, .102, (.001, t, 0, -t)), OCHRE, .9, 1)
        s.glaze(F_, "foot-touch-%d" % i, PAL, [(a + .05, .008), (b - .008, .007, K), (b - .008, .09, K), (b - .035, .055)], OCHRE2, .7, 1.1)
    s.wash(F_, "deck-end", PAL, quad(-.4, .4, .1, .144, (.003, .002, -.002, -.002)), OCHRE, .9, 1.5)
    for i, (w, d, e) in enumerate(((-.365, .004, -1), (.365, -.004, 1))):
        s.wash(F_, "hang-f-%d" % i, TB, [(w - .035, .13, K), (w + .035, .13, K), (w + .033, .168, K), (w + .014, .172), (w + .014 + d, .4), (w + .013, .612, K), (w - .013, .615, K), (w - .014 + d, .4), (w - .014, .172), (w - .033, .168, K)], GREY, .7, 2, role="texture")
        s.glaze(F_, "cut-f-%d" % i, TB, [(w - .016, .618), (w + .016, .616), (w + .017, .575), (w, .545), (w - .015, .58)], RUST, .75, 2.2)
    s.wash(F_, "heel", BEND, quad(-.33, -.17, 1.19, 1.54, (.003, 0, -.003, .003)), BLUE, .85, 3)
    s.pencil(F_, "heel-line", BEND, [(-.297, 1.2), (-.294, 1.36), (-.298, 1.53)], 3.2)
    s.wash(F_, "mouth", BEND, quad(-.158, .458, 1.208, 1.522), PALE, .9, 3.4, role="texture")
    s.glaze(F_, "mouth-dark", BEND, [(-.142, 1.226, K), (.0, 1.232), (.06, 1.34), (.18, 1.42), (.44, 1.44), (.442, 1.506, K), (.1, 1.503), (-.142, 1.506, K)], GREY, .7, 3.5)
    s.glaze(F_, "mouth-core", BEND, [(-.138, 1.36), (-.08, 1.37), (-.02, 1.46), (.09, 1.498), (-.136, 1.5, K)], SEPIA, .5, 3.6)
    for i, (w, h, d) in enumerate(((-.03, .015, .004), (.12, .021, -.005), (.27, .015, .004))):
        s.wash(F_, "leaf-%d" % i, BEND, quad(w - h, w + h, 1.218, 1.512, (0, d, 0, d)), PAPER, .95, 3.7, role="texture")
    ring, hole = quad(-.18, .48, 1.185, 1.545, (.003, -.003, -.004, .003)), quad(-.143, .443, 1.222, 1.508, (.004, -.003, -.003, .004))
    s.wash(F_, "mouth-ring", BEND, ring, BLUE, .9, 4, holes=[hole])
    s.glaze(F_, "mouth-ring-touch", BEND, [(.15, 1.191), (.473, 1.191, K), (.474, 1.46), (.46, 1.5), (.45, 1.35), (.447, 1.214, K), (.3, 1.211)], GREY, .62, 4.1)
    s.glaze(F_, "seal", BEND, [(-.02, 1.524), (.15, 1.519), (.33, 1.524), (.3, 1.54), (.15, 1.536), (.01, 1.542)], SEPIA, .5, 4.2)
    frames = {D1: (quad(-.33, .33, .135, .495, (.004, -.003, -.003, .004)), quad(-.292, .292, .173, .457, (-.003, .004, .005, -.004))),
              D2: (quad(-.33, .33, .495, .855, (-.003, .003, .004, -.003), .4), quad(-.292, .292, .533, .817, (.005, -.003, -.004, .004), .6)),
              D3: (quad(-.33, .33, .855, 1.215, (.003, .003, -.004, .003), .6), quad(-.292, .292, .893, 1.177, (-.004, -.004, .004, -.003), .4))}
    legs = {D1: [(-.05, .142), (.322, .142, K), (.323, .4), (.308, .46), (.299, .3), (.297, .165, K), (.15, .163)],
            D2: [(-.25, .502), (.322, .502, K), (.323, .7), (.308, .76), (.299, .62), (.297, .525, K), (.0, .523)],
            D3: [(.1, .862), (.322, .862, K), (.323, 1.14), (.308, 1.195), (.299, 1.03), (.297, .885, K), (.22, .883)]}
    skies = {D1: [(-.285, .448, K), (.2, .45), (-.05, .415), (-.23, .37), (-.283, .24)],
             D2: [(-.285, .808, K), (.02, .81), (-.17, .77), (-.255, .69), (-.283, .6)],
             D3: [(-.285, 1.168, K), (.28, 1.168, K), (.0, 1.13), (-.22, 1.09), (-.283, .97)]}
    for z, b in ((5, D1), (5.4, D3), (5.8, D2)):
        outer, inner = frames[b]
        s.glaze(F_, b + "-sky", b, skies[b], COOL, .8, z - .3)
        s.wash(F_, b + "-frame-under", b, outer, PAPER, .95, z - .1, role="texture", holes=[inner])
        s.wash(F_, b + "-frame", b, outer, BLUE, .9, z, holes=[inner])
        s.glaze(F_, b + "-frame-touch", b, legs[b], GREY, .62, z + .1)
        plate(p, b + "-frame-rear", b, G, BLUE, F_, outer, 0, .03, holes=[inner], tone=.9)
        plate(p, b + "-frame-front", b, G, BLUE, F_, outer, 1.47, 1.5, holes=[inner], tone=.9)
        plate(p, b + "-legs", b, G, GREY, F_, legs[b], 1.496, 1.508, role="texture", tone=.62)
    s.wash(P_, "deck-right", PAL, quad(.15, 1.35, -.4, -.3, (.004, .002, 0, -.002)), OCHRE, .9, 1)
    s.wash(P_, "deck-left", PAL, quad(.15, 1.35, .3, .4, (0, -.002, -.004, .002)), OCHRE, .9, 1)
    s.glaze(P_, "deck-right-touch", PAL, [(.75, -.392), (1.338, -.391, K), (1.34, -.34), (1.05, -.37)], OCHRE2, .7, 1.1)
    for i, (b, x) in enumerate(((TA, .4), (TB, 1.1))):
        s.wash(P_, "rail-%d" % i, b, quad(x - .025, x + .025, -.4, .4, (0, .003, 0, .003)), GREY, .7, 2, role="texture")
        s.glaze(E_, "rail-%d" % i, b, quad(x - .016, x + .016, .138, .163), PAPER, .95, .5)
    s.wash(P_, "d2-top", D2, quad(0, 1.5, -.33, .33, (.004, -.003, -.005, .003)), BLUE, .85, 3)
    s.glaze(P_, "d2-top-touch", D2, [(.9, -.31), (1.455, -.308, K), (1.46, -.04), (1.4, .02), (1.3, -.14), (1.12, -.24)], GREY, .62, 3.1)
    for k in range(3):
        s.glaze(P_, "d3-top-under-%d" % k, D3, quad(0, 1.5, -.33, .33), PAPER, .95, 4 + k / 10)
    s.wash(P_, "d3-top", D3, quad(0, 1.5, -.33, .33, (-.004, .003, .004, -.003), .4), BLUE, .85, 4.4)
    top3 = [(.38, -.31), (.9, -.315), (.8, -.2), (.71, -.02), (.63, .06), (.6, -.1), (.5, -.23)]
    s.glaze(P_, "d3-top-touch", D3, top3, GREY, .62, 4.5)
    s.wash(P_, "d3-top-front", D3, quad(1.468, 1.5, -.33, .33, (0, -.003, 0, -.003)), GREY, .5, 4.6, role="texture")
    trap = [(.066, -.3, K), (.31, -.246), (.554, -.2, K), (.55, .02), (.554, .2, K), (.31, .254), (.066, .3, K), (.07, 0)]
    s.glaze(P_, "red-top-under", RED, trap, PAPER, .95, 5)
    s.wash(P_, "red-top", RED, trap, BLUE, .85, 5.1)
    redtop = [(.24, -.24), (.53, -.185, K), (.533, .06), (.48, -.03), (.38, -.15)]
    s.glaze(P_, "red-top-touch", RED, redtop, GREY, .62, 5.2)
    s.wash(P_, "red-top-large", RED, quad(.06, .092, -.33, .33, (0, .003, 0, .003)), BLUE, .95, 5.4, role="texture")
    s.wash(P_, "red-top-small", RED, quad(.528, .56, -.23, .23, (0, -.003, 0, -.003)), BLUE, .95, 5.4, role="texture")
    cheek = [(1.465, .45, K), (1.42, .45)] + arc(CX, CZ, [(108, .697), (126, .704), (144, .698), (162, .702)]) + [(.72, -.25), (.72, -.295, K), (1.02, -.299), (1.32, -.295, K), (1.32, -.25)] + arc(CX, CZ, [(150, .103), (120, .1)]) + [(1.42, -.15), (1.465, -.15, K), (1.462, .15)]
    for k in range(2):
        s.glaze(P_, "cheek-under-%d" % k, BEND, cheek, PAPER, .95, 6 + k / 10)
    s.wash(P_, "cheek", BEND, cheek, BLUE, .85, 6.3)
    crescent = arc(CX, CZ, [(92, .37), (115, .32), (138, .28), (160, .33), (174, .43)]) + [(1.3, -.284, K)] + arc(CX, CZ, [(155, .122), (118, .12)]) + [(1.45, -.13, K), (1.452, .05)]
    s.glaze(P_, "cheek-touch", BEND, crescent, GREY, .62, 6.4)
    s.pencil(P_, "vane-line-0", BEND, arc(CX, CZ, [(95, .36), (120, .356), (150, .362), (175, .359)]), 6.5)
    s.pencil(P_, "vane-line-1", BEND, arc(CX, CZ, [(97, .519), (120, .524), (150, .518), (173, .521)]), 6.5)
    s.wash(P_, "cheek-front", BEND, quad(1.438, 1.47, -.18, .48, (0, -.003, 0, -.003)), BLUE, .95, 6.6, role="texture")
    s.wash(P_, "cheek-side", BEND, quad(.69, 1.35, -.316, -.284, (.003, 0, .003, 0)), BLUE, .95, 6.6, role="texture")
    s.ground(E_, "ground", "floor", [(-.14, 0), (.6, .01), (1.6, 0), (1.72, -.03), (.7, -.05), (-.06, -.04)])
    s.ground(F_, "ground", "floor", [(-.58, 0), (0, .01), (.68, 0), (.74, -.03), (.1, -.05), (-.48, -.04)])
    s.ground(P_, "ground", "floor", [(1.05, -.44), (1.37, -.42), (1.55, -.2), (1.72, -.4), (1.55, -.58), (1.2, -.57)])
    up(p, "deck", PAL, W, OCHRE, (.75, .101, 0, .598, .398, 14), (.752, .123, .002, .596, .396, 14), (.75, .144, 0, .6, .4, 14))
    for i, x in enumerate((.225, .75, 1.275)):
        for j, (w, h) in enumerate(((-.35, .05), (0, .0725), (.35, .05))):
            up(p, "block-%d-%d" % (i, j), PAL, W, OCHRE, (x, 0, w, .074, h, 8), (x + .003, .05, w - .002, .071, h - .002, 8), (x, .103, w, .074, h, 8))
        plate(p, "block-shade-%d" % i, PAL, W, OCHRE2, E_, [(x - .015 + .01 * i, .008), (x + .065, .007, K), (x + .065, .09, K), (x + .035, .055)], -.409, -.39, role="texture", tone=.7)
    plate(p, "deck-shade", PAL, W, OCHRE2, E_, [(.7, .106), (1.338, .105, K), (1.34, .138, K), (1.0, .126)], -.408, -.39, role="texture", tone=.7)
    for b, x in ((TA, .4), (TB, 1.1)):
        p.add(slab(b + "-rail", b, Z, GREY, (.052, .034, .8), p.local(b, (x, .151, 0)), tone=.7, round=.008))
        for side, w in (("right", -.365), ("left", .365)):
            rod(p, "%s-rod-%s" % (b, side), b, Z, GREY, (x, .165, w), (x + .003, .602, w), .014)
            bead(p, "%s-cut-%s" % (b, side), b, Z, RUST, (x + .003, .592, w), (.018, .026, .018), tone=.75)
    for b, y, u in ((D1, .165, .004), (D2, .525, -.005), (D3, .885, .004)):
        along(p, b + "-floor", b, G, BLUE, (.005, y + .011, 0, .299, .01, 10), (.7, y + .011, 0, .297, .01, 10), (1.495, y + .011, 0, .299, .01, 10))
        along(p, b + "-roof", b, G, BLUE, (.005, y + .289, 0, .299, .01, 10), (.8, y + .287, 0, .297, .01, 10), (1.495, y + .289, 0, .299, .01, 10))
        along(p, b + "-right", b, G, BLUE, (.005, y + .15, -.29, .01, .149, 10), (.7, y + .15 + u, -.288, .01, .145, 10), (1.495, y + .15, -.29, .01, .149, 10))
        along(p, b + "-left", b, G, BLUE, (.005, y + .15, .29, .01, .149, 10), (.8, y + .15 - u, .288, .01, .145, 10), (1.495, y + .15, .29, .01, .149, 10))
    plate(p, "d2-shade-left", D2, G, GREY, E_, [(.04, .545, K), (.7, .54), (1.0, .55), (.6, .59), (.25, .65), (.042, .76)], .296, .312, role="texture", tone=.62)
    plate(p, "d3-shade-left", D3, G, GREY, E_, [(.04, .905, K), (.4, .902), (.6, .912), (.3, .99), (.042, 1.13)], .296, .312, role="texture", tone=.62)
    plate(p, "d3-roof-shade", D3, G, GREY, P_, [(.38, -.285), (.9, -.288), (.8, -.2), (.71, -.02), (.63, .06), (.6, -.1), (.5, -.23)], 1.182, 1.197, role="texture", tone=.62)
    plate(p, "patch", D2, G, PALE, E_, patch, -.324, -.296, tone=.8)
    bead(p, "patch-rust", D2, G, RUST, (1.12, .685, -.324), (.018, .075, .008))
    plate(p, "red-floor", RED, G, BLUE, P_, trap, 1.215, 1.236)
    plate(p, "red-roof", RED, G, BLUE, P_, trap, 1.494, 1.515)
    along(p, "red-right", RED, G, BLUE, (.066, 1.365, -.289, .011, .15, 10), (.31, 1.366, -.236, .011, .146, 10), (.555, 1.365, -.189, .011, .15, 10))
    along(p, "red-left", RED, G, BLUE, (.066, 1.365, .289, .011, .15, 10), (.31, 1.363, .243, .011, .146, 10), (.555, 1.365, .189, .011, .15, 10))
    along(p, "red-shade", RED, G, GREY, (.28, 1.24, -.258, .01, .012, 6), (.38, 1.262, -.238, .011, .035, 6), (.47, 1.325, -.219, .011, .1, 6), (.526, 1.355, -.208, .01, .13, 6), role="texture", tone=.62)
    plate(p, "red-roof-shade", RED, G, GREY, P_, redtop, 1.512, 1.525, role="texture", tone=.62)
    plate(p, "red-ring-large", RED, G, BLUE, F_, quad(-.33, .33, 1.185, 1.545, (.003, -.003, -.003, .003)), .06, .09, holes=[quad(-.292, .292, 1.222, 1.508, (.003, 0, -.004, .003))], tone=.9)
    plate(p, "red-ring-small", RED, G, BLUE, F_, quad(-.23, .23, 1.185, 1.545, (.003, -.003, -.003, .003)), .53, .56, holes=[quad(-.192, .192, 1.222, 1.508, (.003, 0, -.004, .003))], tone=.9)
    plate(p, "cheek-low", BEND, G, BLUE, P_, cheek, 1.215, 1.236)
    plate(p, "cheek-high", BEND, G, BLUE, P_, cheek, 1.494, 1.515)
    curved(p, "wall-out", [(87, .7), (108, .697), (126, .704), (144, .698), (162, .702), (183, .7)], [(183, .68), (162, .682), (144, .678), (126, .683), (108, .677), (87, .68)], 1.22, 1.51, BLUE)
    curved(p, "wall-in", [(70, .12), (120, .121), (150, .122), (200, .12)], [(200, .1), (150, .103), (120, .1), (70, .1)], 1.22, 1.51, BLUE)
    curved(p, "wall-dark", [(98, .68), (125, .683), (150, .678), (170, .68)], [(170, .658), (150, .656), (125, .66), (98, .657)], 1.245, 1.49, GREY, role="texture", tone=.7)
    hem(p, [(102, .698, 1.24, .01), (122, .694, 1.27, .042), (146, .697, 1.262, .034), (168, .7, 1.24, .01)])
    curved(p, "vane-a", [(91, .23), (120, .229), (150, .231), (179, .23)], [(179, .21), (150, .21), (120, .209), (91, .21)], 1.23, 1.5, PAPER, tone=.95)
    curved(p, "vane-b", [(90, .385), (105, .372), (145, .371), (179, .37)], [(179, .35), (145, .351), (105, .351), (90, .362)], 1.23, 1.5, PAPER, tone=.95)
    curved(p, "vane-c", [(91, .53), (118, .532), (148, .529), (179, .53)], [(179, .51), (148, .508), (118, .512), (91, .51)], 1.23, 1.5, PAPER, tone=.95)
    plate(p, "bend-ring-front", BEND, G, BLUE, F_, ring, 1.44, 1.47, holes=[hole], tone=.9)
    plate(p, "bend-ring-side", BEND, G, BLUE, E_, gate, -.314, -.284, holes=[sidehole], tone=.9)
    plate(p, "bend-legs-front", BEND, G, GREY, F_, [(.15, 1.191), (.473, 1.191, K), (.474, 1.46), (.46, 1.5), (.45, 1.35), (.447, 1.214, K), (.3, 1.211)], 1.466, 1.479, role="texture", tone=.62)
    plate(p, "bend-legs-side", BEND, G, GREY, E_, [(1.0, 1.191), (1.343, 1.191, K), (1.344, 1.48), (1.33, 1.5), (1.32, 1.35), (1.317, 1.214, K), (1.15, 1.211)], -.324, -.311, role="texture", tone=.62)
    plate(p, "cheek-shade", BEND, G, GREY, P_, crescent, 1.512, 1.525, role="texture", tone=.62)
    p.add(slab("seal", BEND, A, SEPIA, (.01, .018, .34), p.local(BEND, (1.474, 1.53, .155)), role="texture", tone=.5, round=.004))


def s200(p):
    s = p.s
    s.wash(E_, "pallet", PAL, [(.15, 0, K), (.31, 0, K), (.312, .06, K), (.67, .058, K), (.672, 0, K), (.83, 0, K), (.828, .058, K), (1.19, .06, K), (1.19, 0, K), (1.35, 0, K), (1.353, .08), (1.35, .144, K), (.7, .148), (.15, .144, K), (.146, .07)], OCHRE, .9, 1)
    s.glaze(E_, "pallet-touch", PAL, [(.85, .075), (1.215, .07), (1.215, .015, K), (1.335, .015, K), (1.337, .13, K), (1.1, .118)], OCHRE2, .7, 1.1)
    s.wash(E_, "d1", D1, quad(.03, 1.47, .178, .452, (.008, -.004, -.009, .004), .4), BLUE, .85, 3)
    s.wash(E_, "d2", D2, quad(.03, 1.47, .54, .81, (-.007, .005, .008, .004), .6), BLUE, .85, 3)
    s.wash(E_, "d3", D3, quad(.03, 1.47, .9, 1.175, (.008, .004, -.007, -.004), .45), BLUE, .85, 3)
    d1 = [(.47, .205), (1.0, .198), (1.41, .21), (1.2, .275), (.85, .292)]
    d2 = [(.6, .562), (1.43, .56, K), (1.434, .77), (1.33, .68), (1.05, .612)]
    d3 = [(1.0, 1.15), (1.43, 1.148, K), (1.435, .925, K), (1.3, .945), (1.345, 1.05), (1.24, 1.11)]
    for b, q in ((D1, d1), (D2, d2), (D3, d3)):
        s.glaze(E_, b + "-touch", b, q, GREY, .62, 3.4)
        plate(p, b + "-shade", b, G, GREY, E_, q, -.328, -.29, role="texture", tone=.62)
    for b, y, u in ((D1, .135, .004), (D2, .495, -.004), (D3, .855, .004)):
        s.wash(E_, b + "-rim-rear", b, quad(0, .06, y, y + .36, (0, u, 0, u)), BLUE, .95, 4.2, role="texture")
        s.wash(E_, b + "-rim-front", b, quad(1.44, 1.5, y, y + .36, (0, -u, 0, -u)), GREY, .45, 4.2, role="texture")
    s.wash(E_, "red", RED, quad(.06, .56, 1.19, 1.54, (.006, -.005, -.008, .005)), BLUE, .85, 5)
    s.glaze(E_, "red-touch", RED, [(.3, 1.215), (.535, 1.21, K), (.538, 1.46), (.47, 1.38), (.4, 1.27)], GREY, .62, 5.1)
    gate = quad(.69, 1.35, 1.185, 1.545, (.005, .004, -.006, -.004))
    sidehole = quad(.75, 1.29, 1.245, 1.485, (-.004, .004, .005, -.004))
    s.wash(E_, "neck", BEND, quad(1.34, 1.47, 1.19, 1.54, (0, -.004, 0, 0)), BLUE, .95, 4.9, role="texture")
    s.wash(E_, "throat", BEND, quad(.735, 1.305, 1.23, 1.5), PALE, .9, 5, role="texture")
    s.glaze(E_, "throat-dark", BEND, [(.752, 1.25, K), (.98, 1.252), (1.09, 1.35), (1.288, 1.4), (1.288, 1.482, K), (.752, 1.482, K)], GREY, .75, 5.1)
    s.wash(E_, "mouth-side", BEND, gate, BLUE, .9, 5.5, holes=[sidehole])
    for i, (b, x, d) in enumerate(((TA, .4, .006), (TB, 1.1, -.007))):
        s.wash(E_, "hang-%d" % i, b, [(x - .045, .1, K), (x + .045, .1, K), (x + .04, .165), (x + .024, .2), (x + .024 + d, .42), (x + .022, .61, K), (x - .022, .615, K), (x - .024 + d, .42), (x - .024, .2), (x - .04, .165)], GREY, .7, 7, role="texture")
    s.wash(F_, "pallet", PAL, [(-.4, 0, K), (-.29, 0, K), (-.29, .06, K), (-.08, .058, K), (-.08, 0, K), (.08, 0, K), (.08, .058, K), (.29, .06, K), (.29, 0, K), (.4, 0, K), (.403, .08), (.4, .144, K), (0, .147), (-.4, .144, K), (-.403, .07)], OCHRE, .9, 1)
    s.glaze(F_, "pallet-touch", PAL, [(.05, .08), (.31, .075), (.312, .012, K), (.388, .012, K), (.39, .13, K), (.25, .12)], OCHRE2, .7, 1.1)
    s.wash(F_, "hang-f", TB, [(-.4, .11, K), (0, .108), (.4, .11, K), (.4, .168, K), (.386, .19), (.39, .42), (.386, .61, K), (.338, .615, K), (.342, .4), (.338, .172, K), (0, .17), (-.338, .172, K), (-.334, .4), (-.338, .615, K), (-.386, .61, K), (-.382, .42), (-.386, .19), (-.4, .168, K)], GREY, .7, 2, role="texture")
    ring, hole = quad(-.18, .48, 1.185, 1.545, (.004, -.004, -.006, .004)), quad(-.12, .42, 1.245, 1.485, (.005, -.004, -.004, .005))
    s.wash(F_, "heel", BEND, quad(-.33, -.17, 1.19, 1.54, (0, 0, 0, .005)), BLUE, .95, 3, role="texture")
    s.wash(F_, "mouth", BEND, quad(-.135, .435, 1.23, 1.5), PALE, .9, 3.4, role="texture")
    s.glaze(F_, "mouth-dark", BEND, [(-.118, 1.25, K), (.07, 1.252), (.15, 1.36), (.418, 1.41), (.418, 1.482, K), (-.118, 1.482, K)], GREY, .75, 3.5)
    s.wash(F_, "mouth-ring", BEND, ring, BLUE, .9, 4, holes=[hole])
    frames = {D1: (quad(-.33, .33, .135, .495, (.005, -.004, -.004, .005)), quad(-.27, .27, .195, .435, (-.004, .005, .006, -.005))),
              D2: (quad(-.33, .33, .495, .855, (-.004, .004, .005, -.004), .4), quad(-.27, .27, .555, .795, (.006, -.004, -.005, .005), .6)),
              D3: (quad(-.33, .33, .855, 1.215, (.004, .004, -.005, .004), .6), quad(-.27, .27, .915, 1.155, (-.005, -.005, .005, -.004), .4))}
    legs = {D1: [(0, .147), (.316, .147, K), (.317, .4), (.29, .44), (.283, .3), (.28, .182, K), (.12, .18)],
            D2: [(-.2, .507), (.316, .507, K), (.317, .72), (.29, .77), (.283, .64), (.28, .542, K), (.05, .54)],
            D3: [(.1, .867), (.316, .867, K), (.317, 1.12), (.29, 1.17), (.283, 1.02), (.28, .902, K), (.2, .9)]}
    for z, b in ((5, D1), (5.4, D3), (5.8, D2)):
        outer, inner = frames[b]
        s.wash(F_, b + "-frame-under", b, outer, PAPER, .95, z - .1, role="texture", holes=[inner])
        s.wash(F_, b + "-frame", b, outer, BLUE, .9, z, holes=[inner])
        s.glaze(F_, b + "-frame-touch", b, legs[b], GREY, .62, z + .1)
        plate(p, b + "-frame-rear", b, G, BLUE, F_, outer, 0, .055, holes=[inner], tone=.9)
        plate(p, b + "-frame-front", b, G, BLUE, F_, outer, 1.445, 1.5, holes=[inner], tone=.9)
        plate(p, b + "-legs", b, G, GREY, F_, legs[b], 1.49, 1.518, role="texture", tone=.62)
    s.wash(P_, "pallet-top", PAL, quad(.15, 1.35, -.4, .4, (.005, -.004, -.006, .004)), OCHRE, .9, 1)
    for i, (b, x) in enumerate(((TA, .4), (TB, 1.1))):
        s.wash(P_, "rail-%d" % i, b, quad(x - .032, x + .032, -.4, .4, (0, .004, 0, .004)), GREY, .7, 2, role="texture")
        s.glaze(E_, "rail-%d" % i, b, quad(x - .025, x + .025, .115, .155), PAPER, .95, .5)
    s.wash(P_, "d2-top", D2, quad(0, 1.5, -.33, .33, (.006, -.004, -.007, .004)), BLUE, .85, 3)
    s.glaze(P_, "d2-top-touch", D2, [(.8, -.3), (1.46, -.297, K), (1.463, .05), (1.35, -.08), (1.12, -.21)], GREY, .62, 3.1)
    for k in range(3):
        s.glaze(P_, "d3-top-under-%d" % k, D3, quad(0, 1.5, -.33, .33), PAPER, .95, 4 + k / 10)
    s.wash(P_, "d3-top", D3, quad(0, 1.5, -.33, .33, (-.006, .004, .007, -.004), .4), BLUE, .85, 4.4)
    s.glaze(P_, "d3-top-touch", D3, [(.42, -.3), (.88, -.305), (.78, -.16), (.67, .05), (.6, -.05), (.54, -.2)], GREY, .62, 4.5)
    trap = [(.06, -.33, K), (.31, -.272), (.56, -.23, K), (.554, .02), (.56, .23, K), (.31, .284), (.06, .33, K), (.066, 0)]
    s.glaze(P_, "red-top-under", RED, trap, PAPER, .95, 5)
    s.wash(P_, "red-top", RED, trap, BLUE, .85, 5.1)
    redtop = [(.24, -.255), (.525, -.2, K), (.53, .06), (.44, -.07)]
    s.glaze(P_, "red-top-touch", RED, redtop, GREY, .62, 5.2)
    cheek = [(1.47, .48, K), (1.42, .478)] + arc(CX, CZ, [(112, .726), (135, .733), (158, .727)]) + [(.69, -.25), (.69, -.31, K), (1.35, -.31, K)] + arc(CX, CZ, [(150, .076), (120, .075)]) + [(1.47, -.18, K), (1.465, .15)]
    for k in range(2):
        s.glaze(P_, "cheek-under-%d" % k, BEND, cheek, PAPER, .95, 6 + k / 10)
    s.wash(P_, "cheek", BEND, cheek, BLUE, .85, 6.3)
    crescent = arc(CX, CZ, [(93, .4), (125, .33), (155, .34), (173, .46)]) + [(1.31, -.285, K)] + arc(CX, CZ, [(150, .13), (118, .13)]) + [(1.445, -.12, K)]
    s.glaze(P_, "cheek-touch", BEND, crescent, GREY, .62, 6.4)
    s.ground(E_, "ground", "floor", [(-.18, 0), (.6, .015), (1.65, 0), (1.75, -.05), (.7, -.1), (-.08, -.08)])
    s.ground(F_, "ground", "floor", [(-.62, 0), (0, .015), (.72, 0), (.8, -.05), (.1, -.1), (-.5, -.08)])
    s.ground(P_, "ground", "floor", [(1.05, -.45), (1.38, -.42), (1.58, -.2), (1.78, -.42), (1.58, -.64), (1.2, -.62)])
    up(p, "deck", PAL, W, OCHRE, (.75, .06, 0, .597, .397, 14), (.754, .1, .002, .595, .395, 14), (.75, .144, 0, .6, .4, 14))
    for j, (w, h) in enumerate(((-.345, .055), (0, .08), (.345, .055))):
        for i, x in enumerate((.23, .75, 1.27)):
            up(p, "leg-%d-%d" % (i, j), PAL, W, OCHRE, (x, 0, w, .08, h, 8), (x + .003, .062, w, .079, h, 8))
    plate(p, "pallet-shade", PAL, W, OCHRE2, E_, [(.85, .075), (1.215, .07), (1.215, .015, K), (1.335, .015, K), (1.337, .13, K), (1.1, .118)], -.418, -.38, role="texture", tone=.7)
    for b, x in ((TA, .4), (TB, 1.1)):
        p.add(slab(b + "-rail", b, Z, GREY, (.08, .058, .8), p.local(b, (x, .139, 0)), tone=.7, round=.014))
        for side, w in (("right", -.362), ("left", .362)):
            rod(p, "%s-rod-%s" % (b, side), b, Z, GREY, (x, .16, w), (x + .004, .592, w), .023)
    tubes = {D1: (quad(-.3, .3, .178, .452, (.006, -.004, -.006, .004)), quad(-.265, .265, .213, .417, (.004, 0, -.004, 0))),
             D2: (quad(-.3, .3, .54, .81, (-.005, .004, .006, -.004)), quad(-.265, .265, .575, .775, (.004, 0, -.004, 0))),
             D3: (quad(-.3, .3, .9, 1.185, (.005, .004, -.003, .004)), quad(-.265, .265, .935, 1.15, (.004, 0, -.004, 0)))}
    for b, (outer, inner) in tubes.items():
        plate(p, b + "-shell", b, G, BLUE, F_, outer, .01, 1.49, holes=[inner])
    plate(p, "d3-shade-left", D3, G, GREY, E_, [(.07, .92, K), (.6, .92), (.4, .99), (.075, 1.12)], .29, .325, role="texture", tone=.62)
    plate(p, "d3-roof-shade", D3, G, GREY, P_, [(.42, -.28), (.88, -.285), (.78, -.16), (.67, .05), (.6, -.05), (.54, -.2)], 1.18, 1.21, role="texture", tone=.62)
    plate(p, "red-floor", RED, G, BLUE, P_, trap, 1.187, 1.232)
    plate(p, "red-roof", RED, G, BLUE, P_, trap, 1.498, 1.543)
    along(p, "red-right", RED, G, BLUE, (.062, 1.365, -.307, .021, .175, 10), (.31, 1.368, -.252, .021, .17, 10), (.558, 1.365, -.208, .021, .175, 10))
    along(p, "red-left", RED, G, BLUE, (.062, 1.365, .307, .021, .175, 10), (.31, 1.362, .262, .021, .17, 10), (.558, 1.365, .208, .021, .175, 10))
    along(p, "red-shade", RED, G, GREY, (.27, 1.23, -.283, .018, .02, 6), (.4, 1.275, -.258, .02, .06, 6), (.49, 1.34, -.242, .02, .125, 6), (.535, 1.345, -.235, .018, .13, 6), role="texture", tone=.62)
    plate(p, "red-roof-shade", RED, G, GREY, P_, redtop, 1.535, 1.562, role="texture", tone=.62)
    plate(p, "cheek-low", BEND, G, BLUE, P_, cheek, 1.187, 1.232)
    plate(p, "cheek-high", BEND, G, BLUE, P_, cheek, 1.498, 1.543)
    curved(p, "wall-out", [(86, .73), (112, .726), (135, .733), (158, .727), (184, .73)], [(184, .688), (158, .686), (135, .69), (112, .685), (86, .688)], 1.2, 1.53, BLUE)
    curved(p, "wall-in", [(65, .117), (120, .118), (150, .119), (205, .117)], [(205, .078), (150, .076), (120, .075), (65, .078)], 1.2, 1.53, BLUE)
    curved(p, "wall-dark", [(98, .688), (125, .69), (150, .686), (172, .688)], [(172, .645), (150, .642), (125, .648), (98, .644)], 1.235, 1.495, GREY, role="texture", tone=.7)
    plate(p, "bend-ring-front", BEND, G, BLUE, F_, ring, 1.415, 1.47, holes=[hole], tone=.9)
    plate(p, "bend-ring-side", BEND, G, BLUE, E_, gate, -.325, -.27, holes=[sidehole], tone=.9)
    plate(p, "bend-legs-front", BEND, G, GREY, F_, [(.12, 1.197), (.466, 1.197, K), (.467, 1.44), (.44, 1.49), (.433, 1.35), (.43, 1.232, K), (.27, 1.23)], 1.462, 1.488, role="texture", tone=.62)
    plate(p, "cheek-shade", BEND, G, GREY, P_, crescent, 1.535, 1.562, role="texture", tone=.62)


def s500(p):
    s = p.s
    s.wash(E_, "pallet", PAL, quad(.15, 1.35, 0, .15, (.012, .01, -.006, -.008)), OCHRE2, .6, 1, role="texture")
    s.wash(E_, "d1", D1, quad(.0, 1.5, .15, .475, (.014, -.012, -.01, .01), .4), BLUE, .9, 3, role="texture")
    s.wash(E_, "d2", D2, quad(.0, 1.5, .51, .835, (-.01, .01, .012, .012), .6), BLUE, .9, 3, role="texture")
    s.wash(E_, "d3", D3, quad(.0, 1.5, .87, 1.2, (.012, .01, -.012, -.01), .45), BLUE, .9, 3)
    low1 = [(.5, .2), (1.0, .19), (1.41, .21), (1.15, .325), (.8, .335)]
    low2 = [(.8, .55), (1.43, .545, K), (1.435, .79), (1.17, .69)]
    low3 = [(.92, 1.14), (1.42, 1.135, K), (1.425, .92, K), (1.26, .96), (1.23, 1.05)]
    for b, q in ((D1, low1), (D2, low2), (D3, low3)):
        s.glaze(E_, b + "-touch", b, q, GREY, .6, 3.4)
        plate(p, b + "-shade", b, G, GREY, E_, q, -.365, -.3, role="texture", tone=.6)
    s.wash(E_, "red", RED, quad(.06, .56, 1.2, 1.54, (.0, -.012, -.014, .01)), BLUE, .95, 5, role="texture")
    s.wash(E_, "bend", BEND, quad(.69, 1.47, 1.2, 1.54, (.0, -.01, -.012, .01)), BLUE, .95, 5, role="texture")
    s.glaze(E_, "bend-mouth", BEND, [(.76, 1.32), (.95, 1.252), (1.24, 1.257), (1.3, 1.36), (1.25, 1.47), (1.0, 1.492), (.8, 1.46)], GREY, .75, 5.2)
    for i, (b, x, d) in enumerate(((TA, .4, .008), (TB, 1.1, -.008))):
        s.wash(E_, "hang-%d" % i, b, [(x - .07, .08, K), (x + .07, .08, K), (x + .06, .16), (x + .038, .2), (x + .038 + d, .42), (x + .036, .61, K), (x - .036, .615, K), (x - .038 + d, .42), (x - .038, .2), (x - .06, .16)], GREY, .65, 7, role="texture")
    s.wash(F_, "pallet", PAL, quad(-.4, .4, 0, .15, (.012, .008, -.006, -.008)), OCHRE2, .6, 1, role="texture")
    s.wash(F_, "hang-f", TB, [(-.4, .08, K), (0, .078), (.4, .08, K), (.402, .4), (.4, .61, K), (.328, .615, K), (.334, .4), (.328, .155, K), (0, .157), (-.328, .155, K), (-.324, .4), (-.328, .615, K), (-.4, .61, K), (-.396, .4)], GREY, .65, 2, role="texture")
    s.wash(F_, "bend", BEND, quad(-.33, .48, 1.2, 1.54, (0, -.01, -.012, .01)), BLUE, .95, 3, role="texture")
    s.glaze(F_, "bend-mouth", BEND, [(-.09, 1.32), (.09, 1.252), (.36, 1.257), (.42, 1.36), (.37, 1.47), (.15, 1.492), (-.05, 1.46)], GREY, .75, 3.2)
    frames = {D1: (quad(-.33, .33, .15, .49, (.01, -.008, -.008, .01)), quad(-.24, .24, .235, .41, (-.006, .008, .008, -.006))),
              D2: (quad(-.33, .33, .5, .85, (-.008, .008, .01, -.008), .4), quad(-.24, .24, .588, .765, (.008, -.006, -.008, .008), .6)),
              D3: (quad(-.33, .33, .86, 1.21, (.008, .008, -.01, .008), .6), quad(-.24, .24, .948, 1.125, (-.008, -.008, .008, -.006), .4))}
    for z, b in ((5, D1), (5.4, D3), (5.8, D2)):
        outer, inner = frames[b]
        s.wash(F_, b + "-frame-under", b, outer, PAPER, .95, z - .1, role="texture", holes=[inner])
        s.wash(F_, b + "-frame", b, outer, BLUE, .95, z, role="texture", holes=[inner])
        plate(p, b + "-shell", b, G, BLUE, F_, outer, 0, 1.5, holes=[inner], tone=.9)
    drop = [(-.05, .51), (.315, .51, K), (.317, .77), (.262, .8), (.25, .578, K), (.1, .572)]
    s.glaze(F_, "d2-drop", D2, drop, GREY, .6, 5.9)
    plate(p, "d2-drop", D2, G, GREY, F_, drop, 1.47, 1.535, role="texture", tone=.6)
    s.wash(P_, "pallet-top", PAL, quad(.15, 1.35, -.41, .41, (.008, -.006, -.008, .006)), OCHRE2, .6, 1, role="texture")
    for i, (b, x) in enumerate(((TA, .4), (TB, 1.1))):
        s.wash(P_, "rail-%d" % i, b, quad(x - .055, x + .055, -.4, .4, (0, .006, 0, .006)), GREY, .65, 2, role="texture")
        s.glaze(E_, "rail-%d" % i, b, quad(x - .04, x + .04, .095, .145), PAPER, .95, .5)
    s.wash(P_, "d2-top", D2, quad(0, 1.5, -.33, .33, (.012, -.01, -.012, .01)), BLUE, .9, 3, role="texture")
    s.glaze(P_, "d2-top-touch", D2, [(.8, -.27), (1.42, -.265, K), (1.425, .1), (1.2, -.08)], GREY, .6, 3.1)
    for k in range(3):
        s.glaze(P_, "d3-top-under-%d" % k, D3, quad(0, 1.5, -.33, .33), PAPER, .95, 4 + k / 10)
    s.wash(P_, "d3-top", D3, quad(0, 1.5, -.33, .33, (-.012, .01, .012, -.01), .4), BLUE, .75, 4.4)
    trap = [(.06, -.33, K), (.31, -.27), (.56, -.23, K), (.55, .02), (.56, .23, K), (.31, .29), (.06, .33, K), (.072, 0)]
    s.glaze(P_, "red-top", RED, trap, BLUE, .9, 5.1)
    cheek = [(1.47, .48, K), (1.4, .478)] + arc(CX, CZ, [(118, .724), (148, .735)]) + [(.69, -.24), (.69, -.32, K), (1.35, -.32, K), (1.36, -.22), (1.47, -.18, K)]
    s.glaze(P_, "cheek-under", BEND, cheek, PAPER, .95, 6)
    s.glaze(P_, "cheek", BEND, cheek, BLUE, .95, 6.3)
    crescent = arc(CX, CZ, [(95, .44), (133, .36), (170, .48)]) + [(1.3, -.27, K), (1.33, -.17), (1.43, -.1, K)]
    s.glaze(P_, "cheek-touch", BEND, crescent, GREY, .65, 6.4)
    s.ground(E_, "ground", "floor", [(-.25, 0), (.7, .03), (1.75, 0), (1.4, -.2), (-.05, -.17)])
    s.ground(F_, "ground", "floor", [(-.68, 0), (0, .03), (.82, 0), (.5, -.2), (-.45, -.17)])
    s.ground(P_, "ground", "floor", [(1.05, -.48), (1.45, -.44), (1.8, -.45), (1.6, -.7), (1.15, -.68)])
    up(p, "pallet", PAL, W, OCHRE2, (.75, 0, 0, .595, .395, 10), (.758, .07, .004, .592, .392, 10), (.75, .15, 0, .6, .4, 10), tone=.6)
    for b, x in ((TA, .4), (TB, 1.1)):
        p.add(slab(b + "-rail", b, Z, GREY, (.13, .085, .8), p.local(b, (x, .1225, 0)), tone=.65, round=.02))
        for side, w in (("right", -.364), ("left", .364)):
            rod(p, "%s-rod-%s" % (b, side), b, Z, GREY, (x, .13, w), (x + .005, .578, w), .036)
    plate(p, "red", RED, G, BLUE, P_, trap, 1.2, 1.54, tone=.9)
    plate(p, "bend", BEND, G, BLUE, P_, cheek, 1.2, 1.54, tone=.9)
    plate(p, "bend-shade", BEND, G, GREY, P_, crescent, 1.52, 1.575, role="texture", tone=.65)
    plate(p, "bend-mouth-side", BEND, G, GREY, E_, [(.76, 1.32), (.95, 1.252), (1.24, 1.257), (1.3, 1.36), (1.25, 1.47), (1.0, 1.492), (.8, 1.46)], -.345, -.28, role="texture", tone=.75)
    plate(p, "bend-mouth-front", BEND, G, GREY, F_, [(-.09, 1.32), (.09, 1.252), (.36, 1.257), (.42, 1.36), (.37, 1.47), (.15, 1.492), (-.05, 1.46)], 1.43, 1.495, role="texture", tone=.75)


SHEETS = [
    (50, s50,
     [("Three pale ultramarine bands between slim flange rims, each with its own neutral touch, a low swell, a long sweep and the cast shadow of the bend; from ahead three open frames on each other as a ladder of bare paper, on top the bend whose dark mouth sets off three paper-white vanes, the middle one bent.",
       "Drei helle Ultramarinbänder zwischen schmalen Flanschkanten, jedes mit eigenem Neutraltupfer: flache Welle, langer Schwung und Schlagschatten des Bogens; von vorn drei offene Rahmen übereinander als Leiter aus blankem Papier, darauf der Bogen, dessen dunkler Mund drei papierweisse Leitbleche hervorhebt, das mittlere verbogen."),
      ("Flange rims 19 mm, vanes 20 mm, rods 16 mm and rail ends 44 mm wide in the drawing; every other part at its size.",
       "Flanschkanten 19 mm, Leitbleche 20 mm, Stangen 16 mm und Schienenenden 44 mm breit gezeichnet; alles andere in seiner Größe."),
      ("Cross-breaking as two pencil strokes per panel, deck and cross boards one band in the views from the side, sealant as sepia dashes, the ghost of the label as a paper patch.",
       "Kreuzkantung als zwei Bleistiftstriche je Tafel, Deck- und Querbretter von der Seite ein Band, Dichtmasse als Sepiastriche, der Etikettenschatten als Papierfleck."),
      ("Corner pieces, lock seams, thread, lips of the channel; the lowest section in plan, which stays covered in every pose.",
       "Eckwinkel, Falze, Gewinde, Lippen der Schiene; das unterste Kanalstück im Grundriss, das in jeder Stellung verdeckt bleibt.")],
     [("Each section is four thin soft panels between two frames cut from the drawn contours, open from end to end; the bend has two cheeks, two curved walls, a dark inner skin and three vanes.",
       "Jedes Kanalstück besteht aus vier dünnen weichen Tafeln zwischen zwei Rahmen aus den gezeichneten Konturen, von Ende zu Ende offen; der Bogen hat zwei Wangen, zwei gebogene Wände, eine dunkle Innenhaut und drei Leitbleche."),
      ("Sheet 12 mm, frames 18 mm deep, neutral touches 4 to 8 mm proud, rods 16 mm.", "Blech 12 mm, Rahmen 18 mm tief, Neutraltupfer 4 bis 8 mm vorstehend, Stangen 16 mm."),
      ("Touches are thin plates cut from the glazes, rust and nuts small drops, sealant flat strips.", "Tupfer sind dünne Platten aus den Lasuren, Rost und Muttern kleine Tropfen, Dichtmasse flache Streifen."),
      ("Pencil strokes, cool glazes, dust, ground wash.", "Bleistiftstriche, kühle Lasuren, Staub, Bodenlavierung.")]),
    (100, s100,
     [("The same ladder with fewer touches: one sweep per band, one pencil diagonal, dark front rims, three wide vane strokes in the dark mouth, rust on the patch and the cut rods.",
       "Dieselbe Leiter mit weniger Tupfern: ein Schwung je Band, eine Bleistiftdiagonale, dunkle Vorderkanten, drei breite Leitblechstriche im dunklen Mund, Rost am Flickblech und an den abgetrennten Stangen."),
      ("Rims 32 mm without a line, frames 38 mm, vanes 30 mm (the bent one 42 mm), rods 28 mm.", "Kanten 32 mm ohne Linie, Rahmen 38 mm, Leitbleche 30 mm (das verbogene 42 mm), Stangen 28 mm."),
      ("Skid and block are one foot, rod and rail end one brush figure, one sealant dash stands for six.", "Kufe und Klotz sind ein Fuß, Stange und Schienenende eine Pinselfigur, ein Dichtmassestrich steht für sechs."),
      ("Label ghost, dust, nuts, rivets, grain, reducer behind the bend as a part of its own from ahead.", "Etikettenschatten, Staub, Muttern, Nieten, Maserung, der Übergang hinter dem Bogen als eigenes Teil von vorn.")],
     [("Open sections of four 20 mm panels, deck as one slab on nine feet, bend with inner skin and three vanes.", "Offene Kanalstücke aus vier 20-mm-Tafeln, Deck als eine Platte auf neun Füßen, Bogen mit Innenhaut und drei Leitblechen."),
      ("Frames 30 mm deep, touches 8 to 16 mm proud, rods 28 mm.", "Rahmen 30 mm tief, Tupfer 8 bis 16 mm vorstehend, Stangen 28 mm."),
      ("The bent vane swings out over its first third only.", "Das verbogene Leitblech schwingt nur im ersten Drittel aus."),
      ("Nuts, rivets, all sealant strips but one, pencil strokes.", "Muttern, Nieten, alle Dichtmassestreifen bis auf einen, Bleistiftstriche.")]),
    (200, s200,
     [("One wash per part that moves: three blue bands with a light gap between them, a trapezoid and a quarter ring on top, one loose touch each; the mouths of the bend are single dark drops.",
       "Eine Lavierung je beweglichem Teil: drei blaue Bänder mit heller Fuge dazwischen, darauf ein Trapez und ein Viertelring, je ein loser Tupfer; die Münder des Bogens sind einzelne dunkle Tropfen."),
      ("Bands lowered to 275 mm so that the gaps stay open at 90 mm, frames and rims 60 mm, rods 48 mm.", "Bänder auf 275 mm verringert, damit die Fugen 90 mm offen bleiben, Rahmen und Kanten 60 mm, Stangen 48 mm."),
      ("Pallet one contour with three feet, each hanger one U-shaped stroke from ahead.", "Palette eine Kontur mit drei Füßen, jede Abhängung von vorn ein U-förmiger Strich."),
      ("Vanes, patch plate, rust, sealant and all pencil strokes.", "Leitbleche, Flickblech, Rost, Dichtmasse und alle Bleistiftstriche.")],
     [("Each section is one hollow tube with two frames, bend and reducer are open shells of 40 to 45 mm.", "Jedes Kanalstück ist ein hohles Rohr mit zwei Rahmen, Bogen und Übergang sind offene Schalen von 40 bis 45 mm."),
      ("Touches 18 to 28 mm proud, frames 55 mm deep, rods 46 mm.", "Tupfer 18 bis 28 mm vorstehend, Rahmen 55 mm tief, Stangen 46 mm."),
      ("Fittings reach their flange outline without frames of their own on the reducer.", "Die Formstücke reichen bis zum Flanschumriss, der Übergang ohne eigene Rahmen."),
      ("Vanes, patch, every trace of use, ground wash.", "Leitbleche, Flickblech, alle Gebrauchsspuren, Bodenlavierung.")]),
    (500, s500,
     [("Three pale blots on an ochre dash with dark drops low at the front, above them the two fittings; from ahead still the ladder of three openings.",
       "Drei helle Flecken auf einem Ockerstrich mit dunklen Tropfen unten vorn, darüber die zwei Formstücke; von vorn noch die Leiter aus drei Öffnungen."),
      ("Bands 325 to 330 mm, frame bars 90 mm, rods 72 mm (thinner than a wash, because the hangers travel alone).", "Bänder 325 bis 330 mm, Rahmenbalken 90 mm, Stangen 72 mm (dünner als eine Lavierung, weil die Abhängungen allein wandern)."),
      ("Only the top section carries the pencil, rail and rods are one figure.", "Nur das oberste Kanalstück trägt den Bleistift, Schiene und Stangen sind eine Figur."),
      ("Rims, feet of the pallet, every trace of use.", "Kanten, Füße der Palette, alle Gebrauchsspuren.")],
     [("Three open tubes with walls of 90 mm, the reducer a wedge, the bend a quarter ring with a dark drop at each mouth.", "Drei offene Rohre mit 90-mm-Wänden, der Übergang ein Keil, der Bogen ein Viertelring mit einem dunklen Tropfen an jedem Mund."),
      ("Drops 25 to 35 mm proud, rods 72 mm, rails 130 x 85 mm.", "Tropfen 25 bis 35 mm vorstehend, Stangen 72 mm, Schienen 130 x 85 mm."),
      ("Bend and reducer are solid at this scale.", "Bogen und Übergang sind in diesem Maßstab voll."),
      ("Frames, feet, inner skins, ground wash.", "Rahmen, Füße, Innenhäute, Bodenlavierung.")])]
for scale, artist, drawn, modelled in SHEETS:
    page = Garden(PATH, scale, {})
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
