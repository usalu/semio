"""🎹 Used pyramid metronome on an upright piano with tuning fork and folding stand in aquarell at 1:50, 1:100, 1:200 and 1:500: the black piano stays a pale neutral wash with one dark pool under the keyboard, the walnut pyramid is the only warm accent, the plated stand a set of pale ultramarine brush lines. Every number is placed by hand."""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, ALL, FLAT, text, soft, stroke, slab, cut
from garden import Garden

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🪑️objects/used-metronome-and-tuner-kit", "floor"
PL, LW, WC, BW, PS, SR = "piano-lacquer", "lacquer-worn", "walnut-case", "brass-works", "plated-steel", "steel-rubbed"
FP = (F_, P_)
INK = {"black": (PL, "neutral-tint-pale", .85), "black2": (PL, "neutral-tint", .62), "black3": (PL, "sepia", .5), "gleam": (PL, "shadow-blue", .7), "bare": (PL, "paper", .95), "worn": (LW, "paper", .95),
       "walnut": (WC, "burnt-sienna-pale", .9), "walnut2": (WC, "burnt-sienna", .68), "walnut3": (WC, "sepia", .5), "wpaper": (WC, "paper", .95),
       "brass": (BW, "yellow-ochre-pale", .9), "brass2": (BW, "yellow-ochre", .72), "gb": (BW, "graphite", .35),
       "steel": (PS, "ultramarine-pale", .88), "steel2": (PS, "neutral-tint", .62), "gs": (PS, "graphite", .35), "rub": (SR, "paper", .95), "gp": (PL, "graphite", .35)}
NOTES = text("Used pyramid metronome on the top of an upright piano, with a tuning fork beside it and a folding music stand set up to the right, painted wet: the black lacquer is a pale neutral wash that keeps its light at the upper left and pools in neutral tint and sepia under the keyboard, the walnut pyramid is the one warm accent in burnt sienna with ochre brass behind its cover, the plated stand is drawn in pale ultramarine brush lines with neutral collars. The rubbed pendulum rod, the chipped plinth corner, the matt patch on the piano top and the worn key slip and ledges are bare paper.",
             "Gebrauchtes Pyramidenmetronom auf dem Deckel eines Klaviers, daneben eine Stimmgabel und rechts ein aufgestelltes Klappnotenpult, nass gemalt: der schwarze Lack ist eine helle neutrale Lavierung, die ihr Licht oben links behält und sich unter der Klaviatur in Neutraltinte und Sepia sammelt, die Nussbaumpyramide ist der einzige warme Akzent in gebrannter Siena mit ockerfarbenem Messing hinter dem Deckel, das verchromte Pult steht in hellen ultramarinen Pinsellinien mit neutralen Muffen. Der blank geriebene Pendelstab, die abgestossene Sockelecke, die matte Stelle auf dem Klavierdeckel, die abgegriffene Schlossleiste und die Pultleisten sind blankes Papier.")


def curve(points, steps=4):
    """🪢 The outline the brush draws through placed points, corners `K` kept, as a polygon for the model."""
    count, out = len(points), []

    def handle(i, sign, length):
        p = points[i % count]
        if len(p) > 2: return p[:2]
        a, b = points[(i - 1) % count], points[(i + 1) % count]
        chord = ((b[0] - a[0]) ** 2 + (b[1] - a[1]) ** 2) ** .5 or 1
        return tuple(p[k] + sign * (b[k] - a[k]) / chord * length / 3 for k in (0, 1))

    for i in range(count):
        a, d = points[i], points[(i + 1) % count]
        length = ((d[0] - a[0]) ** 2 + (d[1] - a[1]) ** 2) ** .5
        b, c = handle(i, 1, length), handle(i + 1, -1, length)
        straight = len(a) > 2 and len(d) > 2
        for t in ([0] if straight else [j / steps for j in range(steps)]):
            out.append(tuple((1 - t) ** 3 * a[k] + 3 * (1 - t) ** 2 * t * b[k] + 3 * (1 - t) * t * t * c[k] + t ** 3 * d[k] for k in (0, 1)))
    return out


def face(p, id, view, ink, points, lo, hi, bone="piano", role="texture"):
    """✂️ A hand-drawn outline of one view pushed through a thickness across that view (world coordinates on the piano, bone coordinates elsewhere)."""
    material, swatch, tone = INK[ink]
    outline = curve(points)
    if view != E_: outline = [(b, a) for a, b in outline]
    p.add(cut(id, bone, material, swatch, outline, {E_: "xy", F_: "yz", P_: "zx"}[view], lo, hi, role=role, tone=tone))


def lay(p, id, view, ink, points, z, bone="piano", line=False, **more):
    """💧 A flat wash in world coordinates of one view, with the pencil only when `line`."""
    _, swatch, tone = INK[ink]
    p.s.wash(view, id, bone, points, swatch, tone, z, role="body" if line else "texture", **more)


def touch(p, id, view, ink, points, z, lo, hi):
    """🌊 A second wash on a flat face of the piano, the same contour in the drawing and proud of the model."""
    lay(p, id, view, ink, points, z)
    face(p, f"{id}-{view}", view, ink, points, lo, hi)


def V(p, id, bone, ink, z, sections, line=False, views=ALL, solid=True):
    """🏺 A body rising along the v axis of its bone: (u, v, w, half u, half w[, exponent])."""
    material, swatch, tone = INK[ink]
    role = "body" if line else "texture"
    if views: p._loft(id, bone, sections, FLAT, swatch, tone, z, role, views)
    if solid: p.add(soft(id, bone, material, swatch, sections, rot=FLAT, role=role, tone=tone))


def T(p, id, bone, ink, z, points, line=False, views=ALL, role="body", solid=True):
    """🖌️ One brush line in the frame of its bone: (u, v, w, radius)."""
    material, swatch, tone = INK[ink]
    p.tube(id, bone, [(*q[:3], q[3], q[3]) for q in points], swatch, material, tone, z, line=line, views=views, tips=False, role=role, solid=solid)


def S(p, id, bone, ink, z, sections, line=False, views=ALL):
    """🫓 A sheet or a touch on it along the u axis of its leaf: (up, across, normal, half across, half thick[, exponent])."""
    material, swatch, tone = INK[ink]
    p.soft(id, bone, sections, swatch, material, tone, z, line=line, views=views, flow=0 if line else 3)


def hide(p, view, *ids):
    """🙈 Takes the far twin out of the view where two equal washes would double."""
    p.s.views[view] = [shape for shape in p.s.views[view] if shape["id"] not in ids]


def pen(p, mm):
    """✏️ Gives every open pencil stroke its own pen in paper millimetres, so none falls under 0.1 mm."""
    for shapes in p.s.views.values():
        for shape in shapes:
            if shape["role"] == "detail": shape["penMm"] = mm


def s50(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.74, 0), (-.3, .006), (.4, .003), (1.0, .005), (1.4, 0), (1.43, -.014), (1.1, -.028), (.3, -.031), (-.4, -.027), (-.7, -.016)])
    lay(p, "case", E_, "black", [(-.724, .002, K), (-.3, 0), (.2, .003), (.724, 0, K), (.721, .4), (.726, .8), (.723, 1.187, K), (.3, 1.184), (-.3, 1.188), (-.723, 1.186, K), (-.726, .7), (-.721, .3)], 1, line=True)
    touch(p, "panel-shade", E_, "black2", [(.02, .135), (.3, .13), (.655, .134, K), (.662, .36), (.658, .594, K), (.35, .59), (-.05, .595), (-.5, .588), (-.2, .562), (.2, .545), (.43, .47), (.47, .33), (.36, .2), (.17, .16)], 1.2, -.079, -.069)
    touch(p, "panel-core", E_, "black3", [(.47, .143), (.646, .143, K), (.65, .4), (.622, .33), (.575, .215)], 1.3, -.084, -.078)
    touch(p, "upper-shade", E_, "black2", [(.24, .772), (.688, .77, K), (.692, .95), (.688, 1.15), (.655, 1.1), (.622, .95), (.52, .84), (.38, .795)], 1.2, -.079, -.069)
    touch(p, "lid-cast", E_, "gleam", [(-.52, 1.168), (-.1, 1.158), (.3, 1.155), (.7, 1.158, K), (.7, 1.184, K), (.1, 1.185), (-.4, 1.184)], 1.25, -.076, -.069)
    s.pencil(E_, "upper-frame", "piano", [(-.622, .832, K), (-.2, .826), (.25, .831), (.619, .828, K), (.623, .98), (.618, 1.128, K), (.1, 1.131), (-.35, 1.126), (-.62, 1.13, K), (-.624, .97)], 1.5, closed=True)
    s.pencil(E_, "lower-frame", "piano", [(.3, .176), (-.2, .181), (-.62, .178, K), (-.623, .35), (-.619, .541, K), (-.2, .538), (.1, .541)], 1.5)
    s.pencil(E_, "toe-line", "piano", [(-.67, .121), (-.2, .118), (.3, .122), (.668, .119)], 1.5)
    s.pencil(E_, "scratch", "piano", [(-.52, .93), (-.43, .965), (-.34, .972)], 1.5)
    for i, x in ((1, -.07), (2, .07)):
        lay(p, f"pedal-{i}", E_, "brass2", [(x - .022, .047, K), (x, .045), (x + .023, .048, K), (x + .021, .065), (x, .068), (x - .021, .065)], 2)
    lay(p, "leg-1", E_, "black", [(-.725, 0, K), (-.675, .001, K), (-.673, .3), (-.676, .6, K), (-.725, .601, K), (-.727, .3)], 3, line=True)
    lay(p, "leg-2", E_, "black", [(.675, 0, K), (.725, .001, K), (.727, .3), (.724, .6, K), (.675, .601, K), (.673, .3)], 3, line=True)
    touch(p, "leg-touch-2", E_, "black2", [(.697, .012, K), (.72, .012, K), (.721, .3), (.719, .585, K), (.703, .5), (.706, .25)], 3.1, -.286, -.279)
    touch(p, "leg-touch-1", E_, "black2", [(-.697, .012, K), (-.68, .012, K), (-.679, .25), (-.682, .46), (-.69, .3)], 3.1, -.286, -.279)
    shelf = [(-.725, .6, K), (-.2, .598), (.3, .601), (.725, .599, K), (.726, .7), (.724, .742), (.712, .76, K), (.2, .762), (-.3, .759), (-.713, .761, K), (-.725, .742), (-.727, .67)]
    lay(p, "shelf-paper", E_, "bare", shelf, 3.9)
    lay(p, "shelf", E_, "black", shelf, 4, line=True)
    touch(p, "keybed-shade", E_, "black2", [(-.3, .628), (.0, .634), (.4, .632), (.69, .634, K), (.69, .603, K), (.2, .604), (-.2, .606), (-.45, .61)], 4.1, -.286, -.279)
    lay(p, "fall-shade", E_, "black2", [(.22, .645), (.688, .645, K), (.69, .752, K), (.64, .735), (.58, .69), (.42, .665)], 4.1)
    touch(p, "slip-wear", E_, "worn", [(-.42, .607), (-.1, .604), (.2, .607), (.4, .61), (.38, .63), (.1, .629), (-.2, .632), (-.4, .629)], 4.2, -.2885, -.281)
    s.pencil(E_, "cheek-1", "piano", [(-.695, .604), (-.693, .68), (-.696, .757)], 4.3)
    s.pencil(E_, "cheek-2", "piano", [(.695, .604), (.697, .68), (.694, .757)], 4.3)
    s.pencil(E_, "fall-edge", "piano", [(-.69, .654), (-.2, .657), (.2, .652)], 4.3)
    lay(p, "lid", E_, "black", [(-.735, 1.184, K), (-.2, 1.187), (.3, 1.184), (.735, 1.186, K), (.736, 1.209, K), (.2, 1.211), (-.3, 1.208), (-.735, 1.21, K)], 5, line=True)
    lay(p, "lid-end", E_, "black2", [(.3, 1.19), (.728, 1.189, K), (.728, 1.205, K), (.5, 1.203)], 5.1)

    s.ground(F_, "ground", ROOT, [(-.29, 0), (-.05, .005), (.2, .003), (.31, 0), (.38, -.012), (.2, -.028), (-.1, -.03), (-.26, -.018)])
    lay(p, "leg-1", F_, "black", [(-.28, 0, K), (-.23, .001, K), (-.228, .3), (-.231, .603, K), (-.28, .602, K), (-.282, .3)], 1, line=True)
    lay(p, "pedal-1", F_, "brass2", [(-.172, .046, K), (-.12, .045), (-.068, .047, K), (-.069, .066, K), (-.13, .067), (-.171, .062)], .8)
    lay(p, "case", F_, "black", [(-.07, 0, K), (-.072, .3), (-.07, .599, K), (-.18, .598), (-.28, .601, K), (-.281, .69), (-.279, .74), (-.262, .761, K), (-.17, .762), (-.07, .76, K), (-.072, .95), (-.07, 1.187, K), (.1, 1.185), (.29, 1.187, K), (.292, .6), (.289, 0, K), (.1, .002)], 2, line=True)
    touch(p, "side-shade", F_, "black2", [(.05, .014), (.2, .012), (.281, .015, K), (.284, .5), (.281, .9), (.279, 1.16), (.262, 1.0), (.243, .72), (.225, .45), (.18, .22), (.11, .09)], 2.1, .722, .733)
    touch(p, "side-core", F_, "black3", [(.185, .022), (.274, .022, K), (.276, .36), (.256, .25), (.228, .11)], 2.2, .731, .737)
    touch(p, "arm-shade", F_, "black2", [(-.262, .608), (-.17, .606), (-.078, .608), (-.08, .66), (-.13, .637), (-.2, .627)], 2.1, .722, .733)
    lay(p, "leg-shade", F_, "black2", [(-.25, .01, K), (-.235, .01, K), (-.234, .3), (-.236, .59, K), (-.254, .57), (-.246, .3)], 1.1)
    s.pencil(F_, "side-frame", "piano", [(-.02, .5), (-.022, .8), (-.02, 1.121, K), (.1, 1.118), (.238, 1.122, K), (.241, .95)], 2.4)
    s.pencil(F_, "arm-line", "piano", [(-.25, .612), (-.248, .68), (-.236, .735), (-.15, .74)], 2.4)
    lay(p, "lid", F_, "black", [(-.085, 1.184, K), (.1, 1.187), (.3, 1.185, K), (.301, 1.209, K), (.1, 1.211), (-.085, 1.209, K)], 3, line=True)
    lay(p, "lid-end", F_, "black2", [(.1, 1.19), (.294, 1.19, K), (.294, 1.204, K), (.2, 1.202)], 3.1)

    s.ground(P_, "ground", ROOT, [(-.6, -.285), (.0, -.292), (.728, -.286), (.75, -.1), (.755, .22), (.81, .1), (.8, -.2), (.76, -.33), (.3, -.345), (-.3, -.335)])
    lay(p, "shelf", P_, "black", [(-.725, -.279, K), (-.2, -.281), (.3, -.278), (.725, -.28, K), (.727, -.17), (.724, -.08, K), (0, -.078), (-.725, -.08, K), (-.727, -.18)], 1, line=True)
    touch(p, "shelf-pool", P_, "black2", [(-.1, -.268), (.3, -.27), (.688, -.268, K), (.689, -.11), (.655, -.15), (.6, -.21), (.4, -.235), (.1, -.246)], 1.1, .652, .659)
    lay(p, "lid-cast-plan", P_, "black2", [(-.68, -.1), (-.2, -.107), (.3, -.112), (.68, -.12, K), (.68, -.088, K), (-.68, -.088, K)], 1.15)
    s.pencil(P_, "cheek-1", "piano", [(-.695, -.276), (-.697, -.18), (-.694, -.09)], 1.3)
    s.pencil(P_, "cheek-2", "piano", [(.695, -.276), (.693, -.18), (.696, -.09)], 1.3)
    lay(p, "lid", P_, "black", [(-.735, -.085, K), (-.2, -.087), (.3, -.084), (.735, -.086, K), (.737, .1), (.734, .3, K), (.2, .302), (-.3, .299), (-.735, .3, K), (-.737, .1)], 3, line=True)
    touch(p, "lid-shade", P_, "black2", [(.02, -.07, K), (.35, -.075), (.722, -.073, K), (.724, .08), (.721, .285, K), (.69, .2), (.655, .07), (.56, -.01), (.35, -.045)], 3.1, 1.208, 1.2135)
    touch(p, "lid-gleam", P_, "gleam", [(-.02, .262, K), (.17, .235), (.36, .178), (.55, .1, K), (.4, .176), (.2, .25)], 3.1, 1.208, 1.2125)
    s.pencil(P_, "hinge", "piano", [(-.72, .1), (-.55, .098), (-.39, .101)], 3.3)
    s.pencil(P_, "hinge-2", "piano", [(-.05, .099), (.3, .102), (.72, .098)], 3.3)
    touch(p, "top-wear", P_, "worn", [(-.378, .022), (-.3, .018), (-.212, .024), (-.208, .11), (-.214, .19), (-.3, .2), (-.374, .194), (-.382, .1)], 3.2, 1.208, 1.212)

    p.add(cut("case", "piano", PL, "neutral-tint-pale", [(0, -.07), (.6, -.072), (1.187, -.07), (1.187, .29), (.6, .291), (0, .289)], "yz", -.724, .724, tone=.85),
          cut("cheek-1", "piano", PL, "neutral-tint-pale", [(.6, -.068), (.6, -.28), (.742, -.279), (.761, -.262), (.761, -.068)], "yz", -.725, -.695, tone=.85),
          cut("cheek-2", "piano", PL, "neutral-tint-pale", [(.6, -.068), (.6, -.28), (.742, -.279), (.761, -.262), (.761, -.068)], "yz", .695, .725, tone=.85),
          cut("fallboard", "piano", PL, "neutral-tint-pale", [(.6, -.068), (.6, -.28), (.636, -.28), (.655, -.272), (.7, -.2), (.746, -.105), (.752, -.068)], "yz", -.696, .696, tone=.85),
          cut("fall-touch", "piano", PL, "neutral-tint", [(.652, -.276), (.7, -.205), (.69, -.17), (.64, -.24)], "yz", .3, .692, role="texture", tone=.62),
          slab("lid", "piano", PL, "neutral-tint-pale", (1.47, .026, .385), (0, 1.197, .1075), tone=.85, round=.005),
          slab("toe-rail", "piano", PL, "neutral-tint-pale", (1.38, .118, .02), (0, .06, -.077), tone=.85, round=.004),
          slab("leg-1", "piano", PL, "neutral-tint-pale", (.05, .604, .05), (-.7, .302, -.255), tone=.85, round=.005),
          slab("leg-2", "piano", PL, "neutral-tint-pale", (.05, .604, .05), (.7, .302, -.255), tone=.85, round=.005),
          slab("pedal-1", "piano", BW, "yellow-ochre", (.042, .018, .1), (-.07, .056, -.12), role="texture", tone=.72, round=.006),
          slab("pedal-2", "piano", BW, "yellow-ochre", (.042, .018, .1), (.07, .056, -.12), role="texture", tone=.72, round=.006))
    for i, y in ((1, .83), (2, 1.129)):
        p.add(stroke(f"frame-h{i}", "piano", PL, "graphite", (-.62, y, -.07), (.619, y, -.07), .0025, .0025, role="detail", tone=.35))
    for i, x in ((1, -.622), (2, .62)):
        p.add(stroke(f"frame-v{i}", "piano", PL, "graphite", (x, .83, -.07), (x, 1.129, -.07), .0025, .0025, role="detail", tone=.35))

    face(p, "back-shade", E_, "black2", [(-.71, .015, K), (-.1, .018), (.3, .03, K), (-.12, .075), (-.42, .16), (-.58, .36), (-.65, .72), (-.7, 1.12, K)], .286, .297)
    m = "metronome"
    lay(p, "plinth", E_, "walnut", [(-.358, 1.21, K), (-.3, 1.209), (-.242, 1.21, K), (-.243, 1.226, K), (-.3, 1.227), (-.357, 1.225, K)], 10, m, line=True)
    lay(p, "shell", E_, "walnut", [(-.352, 1.225, K), (-.3, 1.224), (-.248, 1.225, K), (-.261, 1.31), (-.2745, 1.392, K), (-.277, 1.405, K), (-.289, 1.425, K), (-.311, 1.4255, K), (-.323, 1.405, K), (-.3255, 1.39, K), (-.339, 1.31)], 10.1, m, line=True)
    lay(p, "cap-touch", E_, "walnut2", [(-.303, 1.394), (-.28, 1.393), (-.281, 1.404), (-.292, 1.42), (-.301, 1.415)], 10.2, m)
    lay(p, "niche", E_, "brass", [(-.342, 1.229, K), (-.258, 1.229, K), (-.28, 1.386, K), (-.32, 1.386, K)], 10.3, m)
    lay(p, "niche-shade", E_, "brass2", [(-.29, 1.233), (-.263, 1.232, K), (-.27, 1.29), (-.281, 1.36), (-.284, 1.3)], 10.4, m)
    for i, (y, h) in enumerate(((1.285, .024), (1.32, .018), (1.355, .012))):
        s.pencil(E_, f"mark-{i}", m, [(-.3 - h, y), (-.3 + h, y + .001)], 10.5)
    T(p, "key-shaft", m, "brass2", (9.9, 13, 10.6), [(.04, .06, .012, .005), (.063, .06, .012, .005)])
    V(p, "key-wing", m, "brass2", (10, 13.1, 10.7), [(.067, .047, .012, .006, .008), (.067, .06, .012, .0075, .014), (.067, .073, .012, .006, .008)])
    lay(p, "plinth", F_, "walnut", [(.0475, 1.21, K), (.105, 1.209), (.1625, 1.21, K), (.162, 1.226, K), (.105, 1.227), (.048, 1.225, K)], 10, m, line=True)
    lay(p, "shell", F_, "walnut", [(.053, 1.225, K), (.105, 1.224), (.157, 1.225, K), (.144, 1.31), (.13, 1.392, K), (.128, 1.405, K), (.116, 1.425, K), (.094, 1.4255, K), (.082, 1.405, K), (.08, 1.39, K), (.066, 1.31)], 10.1, m, line=True)
    lay(p, "shell-touch", F_, "walnut2", [(.115, 1.232), (.15, 1.231, K), (.139, 1.3), (.125, 1.392), (.121, 1.41), (.116, 1.36), (.123, 1.29)], 10.2, m)
    lay(p, "plinth", P_, "walnut", [(-.3575, .0475, K), (-.257, .0475, K), (-.2425, .062, K), (-.242, .11), (-.2425, .1625, K), (-.3, .163), (-.3575, .1625, K), (-.358, .1)], 10, m, line=True)
    lay(p, "chip", P_, "wpaper", [(-.262, .044, K), (-.24, .066, K), (-.249, .068, K), (-.264, .054, K)], 10.05, m)
    lay(p, "shell-touch", P_, "walnut2", [(-.274, .084), (-.249, .066, K), (-.248, .11), (-.249, .156, K), (-.275, .131), (-.277, .108)], 10.2, m)
    lay(p, "shell", P_, "walnut", [(-.325, .08, K), (-.275, .08, K), (-.274, .105), (-.275, .13, K), (-.325, .13, K), (-.326, .105)], 10.3, m, line=True)
    lay(p, "cap-touch", P_, "walnut2", [(-.303, .093), (-.279, .084, K), (-.279, .124), (-.289, .116), (-.291, .1)], 10.4, m)
    p.add(cut("plinth", m, WC, "burnt-sienna-pale", [(-.0575, -.0575), (-.0575, .0435), (-.0435, .0575), (.0575, .0575), (.0575, -.0575)], "zx", 0, .0155, tone=.9))
    V(p, "wall-1", m, "walnut", 0, [(-.0495, .0145, 0, .003, .052, 10), (-.0355, .1, 0, .003, .038, 10), (-.022, .181, 0, .003, .0245, 10)], line=True, views=())
    V(p, "wall-2", m, "walnut", 0, [(.0495, .0145, 0, .003, .052, 10), (.0355, .1, 0, .003, .038, 10), (.022, .181, 0, .003, .0245, 10)], line=True, views=())
    V(p, "wall-touch", m, "walnut2", 0, [(.0515, .02, .022, .003, .026), (.0385, .095, .017, .003, .018), (.0285, .16, .012, .003, .009)], views=())
    V(p, "wall-back", m, "walnut", 0, [(0, .0145, .049, .05, .003, 10), (0, .1, .035, .036, .003, 10), (0, .181, .0215, .0225, .003, 10)], line=True, views=())
    V(p, "crown", m, "walnut", 0, [(0, .178, 0, .025, .025, 8), (0, .195, 0, .0225, .0225, 8)], line=True, views=())
    V(p, "cap", m, "walnut2", 0, [(0, .195, 0, .0235, .0235, 8), (0, .206, 0, .017, .017, 8), (0, .215, 0, .011, .011, 8)], views=())
    p.add(cut("niche", m, BW, "yellow-ochre-pale", [(-.043, .017), (.043, .017), (.0205, .176), (-.0205, .176)], "xy", -.004, .001, tone=.9),
          cut("niche-shade", m, BW, "yellow-ochre", [(.012, .019), (.04, .019), (.0215, .16), (.015, .1)], "xy", -.0065, -.003, role="texture", tone=.72))
    T(p, "rod", "pendulum", "steel2", (11, 11, 8), [(-.006, 0, 0, .0045), (.112, 0, 0, .0045)])
    T(p, "rod-wear", "pendulum", "rub", (11.1, 11.1, 8.1), [(.074, 0, -.0025, .0036), (.104, 0, -.0025, .0036)])
    material, swatch, tone = INK["brass2"]
    p.soft("weight", "weight", [(-.01, 0, -.001, .015, .0065, 6), (.01, 0, -.001, .0105, .0065, 6)], swatch, material, tone, (11.2, 11.2, 8.2), line=False, flow=0)
    lid = [(0, .003, .001, .0505, .0035, 10), (.0004, .08, .001, .0368, .0035, 10), (0, .167, .001, .0232, .0035, 10)]
    V(p, "cover-paper", "cover", "wpaper", (11.9, 9, 10.85), lid, views=(E_,), solid=False)
    V(p, "cover", "cover", "walnut", (12, 10.8, 10.9), lid, line=True)
    V(p, "cover-touch", "cover", "walnut2", (12.1, 10.7, 10.95), [(.02, .008, -.002, .024, .003), (.0225, .045, -.002, .0165, .0035), (.0215, .09, -.002, .0095, .0035), (.0165, .13, -.002, .0055, .003)])
    for view in FP: hide(p, view, "rod", "rod-wear", "weight")
    p.dab("cover-notch", "cover", "walnut3", (12.2, 10.6, 10.96), (-.3, 1.374, .0755), (.007, .007, .003))
    hide(p, F_, "cover-notch"), hide(p, P_, "cover-notch")

    T(p, "fork-stem", "fork", "steel2", (9, 9, 9), [(0, .003, 0, .005), (.05, .003, 0, .005)])
    for i, w in ((1, -.0115), (2, .0115)):
        T(p, f"fork-tine-{i}", "fork", "steel2", (9.1 - .05 * i, 9.1, 9.1), [(.036, .003, w * .2, .005), (.049, .003, w, .005), (.12, .003, w, .005)])
    stand(p, .0112, .0078, .0076, .262)
    T(p, "lower-shade", "stand", "steel2", (32.2, 62.2, 32.2), [(.0045, .13, -.0035, .0068), (.0055, .25, -.0035, .0085), (.0045, .43, -.0035, .0055)])
    V(p, "hub", "stand", "steel2", (34, 66, 34), [(0, .086, 0, .017, .017), (0, .105, 0, .0215, .0215), (0, .125, 0, .016, .016)])
    V(p, "collar", "stand", "steel2", (34.1, 64, 35), [(0, .598, 0, .0145, .0145), (0, .617, 0, .0165, .0165), (0, .636, 0, .0145, .0145)])
    T(p, "screw", "stand", "steel2", (33.9, 64.1, 35.1), [(.012, .617, 0, .006), (.03, .617, 0, .0065), (.041, .618, 0, .0055)])
    V(p, "head", "desk", "steel2", (36, 60, 36), [(0, -.03, -.004, .0135, .012, 5), (0, .014, -.004, .0165, .015, 5)])
    V(p, "spine", "desk", "steel2", (37, 59, 37), [(0, .01, -.02, .0145, .0065, 6), (.0005, .13, -.02, .015, .0065, 6), (0, .25, -.02, .0145, .0065, 6)])
    for bone, g, f in (("leaf-l", 1, 50), ("leaf-r", -1, 70)):
        z = lambda e: (38 + e, f + e, 40 + e)
        S(p, f"{bone}-plate", bone, "steel", z(0), [(.002, g * .1175, 0, .1175, .0062, 10), (.12, g * .1165, .0005, .1165, .0062, 10), (.248, g * .1175, 0, .1175, .0062, 10)], line=True)
        S(p, f"{bone}-touch", bone, "steel2", z(.2), [(.014, -.158, 0, .07, .0085), (.06, -.185, 0, .044, .009), (.13, -.206, 0, .024, .009), (.2, -.219, 0, .011, .0085)] if g < 0 else [(.014, .05, 0, .042, .0085), (.06, .028, 0, .022, .009), (.12, .017, 0, .012, .0085)])
        for k, v in ((1, .075), (2, .155)):
            T(p, f"{bone}-slot-{k}", bone, "gs", z(.3), [(.075, g * v, -.0075, .0028), (.2, g * v + .001, -.0075, .0028)], line=True, role="detail")
        S(p, f"{bone}-ledge", bone, "steel", (42, f + .5, 39), [(-.004, g * .1175, -.018, .1175, .018, 10), (.008, g * .1175, -.018, .1175, .018, 10)], line=True)
        S(p, f"{bone}-wear", bone, "rub", (42.1, f + .6, 39.1), [(.008, g * .115, -.021, .08, .0085), (.0125, g * .118, -.021, .085, .009)])
    hide(p, E_, "leg-2-line")
    pen(p, .15)


def stand(p, r, q, l, reach):
    """🎼 The lower tube, the upper tube and the three legs of the fine scales, each one brush line on its own bone."""
    T(p, "lower", "stand", "steel", (32, 62, 32), [(0, .085, 0, r), (.0012, .35, .0006, r), (0, .62, 0, r)])
    T(p, "upper", "upper", "steel", (31.5, 61, 33), [(0, -.3, 0, q), (0, .18, 0, q)])
    for i, z in ((1, (33, 65, 30)), (2, (30, 63, 30.1)), (3, (33.5, 63.1, 30.2))):
        T(p, f"leg-{i}-line", f"leg-{i}", "steel", z, [(0, 0, 0, l), (reach * .5, .0015, 0, l), (reach, 0, 0, l)])


def s100(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.75, 0), (-.2, .009), (.5, .004), (1.38, 0), (1.45, -.022), (1.0, -.046), (.2, -.051), (-.5, -.042)])
    lay(p, "case", E_, "black", [(-.723, 0, K), (.0, .004), (.725, 0, K), (.72, .5), (.725, 1.19, K), (.1, 1.184), (-.724, 1.19, K), (-.72, .6)], 1, line=True)
    touch(p, "panel-shade", E_, "black2", [(-.02, .03), (.35, .022), (.662, .03, K), (.668, .3), (.66, .59, K), (.1, .585), (-.55, .592), (-.2, .55), (.25, .53), (.45, .42), (.42, .22), (.22, .09)], 1.2, -.092, -.068)
    touch(p, "panel-core", E_, "black3", [(.44, .045), (.645, .045, K), (.65, .37), (.61, .28), (.56, .14)], 1.3, -.1, -.09)
    touch(p, "upper-shade", E_, "black2", [(.18, .775), (.69, .772, K), (.697, .97), (.69, 1.165), (.64, 1.08), (.605, .93), (.46, .83)], 1.2, -.082, -.068)
    s.pencil(E_, "upper-frame", "piano", [(.2, 1.134), (-.3, 1.129), (-.62, 1.133, K), (-.625, .98), (-.618, .829, K), (-.2, .824), (.12, .83)], 1.5)
    lay(p, "pedals", E_, "brass2", [(-.095, .04, K), (0, .036), (.095, .042, K), (.092, .07), (.0, .073), (-.094, .068)], 2)
    lay(p, "leg-1", E_, "black", [(-.725, 0, K), (-.672, 0, K), (-.669, .3), (-.673, .6, K), (-.725, .6, K), (-.728, .3)], 3, line=True)
    lay(p, "leg-2", E_, "black", [(.672, 0, K), (.725, 0, K), (.728, .3), (.725, .6, K), (.672, .6, K), (.668, .3)], 3, line=True)
    touch(p, "leg-touch", E_, "black2", [(.69, .015, K), (.718, .015, K), (.719, .3), (.716, .58, K), (.695, .45), (.7, .2)], 3.1, -.291, -.279)
    shelf = [(-.725, .597, K), (0, .602), (.725, .598, K), (.728, .69), (.715, .762, K), (.1, .758), (-.717, .763, K), (-.729, .68)]
    lay(p, "shelf-paper", E_, "bare", shelf, 3.9)
    lay(p, "shelf", E_, "black", shelf, 4, line=True)
    touch(p, "shelf-shade", E_, "black2", [(-.38, .611), (.1, .607), (.688, .609, K), (.69, .73), (.63, .69), (.45, .655), (.1, .643), (-.2, .638)], 4.1, -.293, -.279)
    touch(p, "slip-wear", E_, "worn", [(-.41, .612), (-.1, .607), (.1, .612), (.08, .64), (-.15, .642), (-.4, .638)], 4.2, -.296, -.281)
    lay(p, "lid", E_, "black", [(-.735, 1.18, K), (.0, 1.184), (.735, 1.181, K), (.736, 1.21, K), (.1, 1.212), (-.736, 1.209, K)], 5, line=True)

    s.ground(F_, "ground", ROOT, [(-.3, 0), (0, .008), (.31, 0), (.41, -.02), (.1, -.05), (-.2, -.04)])
    lay(p, "leg-1", F_, "black", [(-.28, 0, K), (-.225, 0, K), (-.222, .3), (-.226, .603, K), (-.28, .603, K), (-.283, .3)], 1, line=True)
    lay(p, "case", F_, "black", [(-.071, 0, K), (-.074, .3), (-.07, .598, K), (-.28, .602, K), (-.282, .69), (-.268, .761, K), (-.07, .76, K), (-.074, .98), (-.07, 1.187, K), (.291, 1.186, K), (.294, .6), (.29, 0, K), (.1, .005)], 2, line=True)
    touch(p, "side-shade", F_, "black2", [(.03, .02), (.17, .016), (.281, .022, K), (.285, .6), (.279, 1.15), (.252, .92), (.225, .55), (.17, .24), (.09, .1)], 2.1, .718, .738)
    touch(p, "side-core", F_, "black3", [(.17, .03), (.271, .032, K), (.273, .36), (.245, .21)], 2.2, .735, .745)
    touch(p, "arm-shade", F_, "black2", [(-.262, .61), (-.08, .609), (-.081, .68), (-.16, .646)], 2.1, .718, .736)
    s.pencil(F_, "side-frame", "piano", [(-.02, .7), (-.023, .95), (-.02, 1.122, K), (.1, 1.117), (.21, 1.122)], 2.4)
    lay(p, "lid", F_, "black", [(-.085, 1.181, K), (.1, 1.185), (.3, 1.181, K), (.301, 1.21, K), (-.085, 1.21, K)], 3, line=True)

    s.ground(P_, "ground", ROOT, [(-.6, -.29), (0, -.3), (.735, -.29), (.755, .2), (.85, .06), (.83, -.25), (.6, -.36), (0, -.365)])
    lay(p, "shelf", P_, "black", [(-.725, -.28, K), (0, -.284), (.725, -.28, K), (.728, -.17), (.724, -.075, K), (-.724, -.075, K), (-.728, -.18)], 1, line=True)
    touch(p, "shelf-pool", P_, "black2", [(-.15, -.264), (.3, -.27), (.685, -.265, K), (.69, -.1, K), (.62, -.15), (.45, -.21), (.1, -.232)], 1.1, .67, .687)
    s.pencil(P_, "fold", "piano", [(-.69, -.105), (-.2, -.109), (.25, -.105)], 1.3)
    lay(p, "lid", P_, "black", [(-.735, -.085, K), (0, -.089), (.735, -.085, K), (.739, .1), (.734, .3, K), (.1, .304), (-.735, .299, K), (-.739, .1)], 3, line=True)
    touch(p, "lid-shade", P_, "black2", [(.0, -.066, K), (.35, -.072), (.717, -.068, K), (.721, .1), (.715, .28, K), (.67, .17), (.61, .04), (.36, -.03)], 3.1, 1.206, 1.219)
    touch(p, "lid-gleam", P_, "gleam", [(-.03, .25, K), (.17, .212), (.36, .15), (.53, .09, K), (.4, .165), (.18, .24)], 3.1, 1.206, 1.217)
    s.pencil(P_, "hinge", "piano", [(-.05, .098), (.3, .103), (.72, .097)], 3.3)
    touch(p, "top-wear", P_, "worn", [(-.39, .02), (-.3, .012), (-.2, .022), (-.2, .195), (-.3, .205), (-.388, .197)], 3.2, 1.206, 1.214)

    p.add(cut("case", "piano", PL, "neutral-tint-pale", [(0, -.07), (.6, -.074), (1.187, -.07), (1.187, .29), (.6, .293), (0, .29)], "yz", -.723, .723, tone=.85),
          cut("arm-1", "piano", PL, "neutral-tint-pale", [(.6, -.066), (.6, -.28), (.735, -.281), (.761, -.264), (.761, -.066)], "yz", -.725, -.688, tone=.85),
          cut("arm-2", "piano", PL, "neutral-tint-pale", [(.6, -.066), (.6, -.28), (.735, -.281), (.761, -.264), (.761, -.066)], "yz", .688, .725, tone=.85),
          cut("keyboard", "piano", PL, "neutral-tint-pale", [(.6, -.066), (.6, -.28), (.655, -.279), (.7, -.2), (.748, -.1), (.748, -.066)], "yz", -.69, .69, tone=.85),
          cut("keyboard-touch", "piano", PL, "neutral-tint", [(.655, -.288), (.708, -.205), (.69, -.17), (.635, -.24)], "yz", .22, .686, role="texture", tone=.62),
          slab("lid", "piano", PL, "neutral-tint-pale", (1.47, .03, .386), (0, 1.195, .107), tone=.85, round=.008),
          slab("leg-1", "piano", PL, "neutral-tint-pale", (.053, .604, .055), (-.6985, .302, -.2525), tone=.85, round=.008),
          slab("leg-2", "piano", PL, "neutral-tint-pale", (.053, .604, .055), (.6985, .302, -.2525), tone=.85, round=.008),
          slab("pedal-1", "piano", BW, "yellow-ochre", (.046, .03, .1), (-.07, .055, -.12), role="texture", tone=.72, round=.01),
          slab("pedal-2", "piano", BW, "yellow-ochre", (.046, .03, .1), (.07, .055, -.12), role="texture", tone=.72, round=.01))

    face(p, "back-shade", E_, "black2", [(-.7, .025, K), (-.05, .03), (.24, .045, K), (-.2, .12), (-.47, .27), (-.6, .55), (-.69, 1.06, K)], .284, .302)
    m = "metronome"
    V(p, "body", m, "walnut", 10, [(0, 0, 0, .0585, .0585, 8), (0, .02, 0, .058, .058, 8), (.0005, .024, 0, .052, .052, 8), (-.001, .11, 0, .038, .038, 8), (0, .196, 0, .0235, .0235, 8), (0, .217, 0, .012, .012, 6)], line=True)
    V(p, "body-touch", m, "walnut2", (10.1, 10.6, 10.1), [(.036, .028, .018, .022, .028), (.0275, .08, .0145, .0215, .021), (.0175, .14, .009, .018, .0145), (.011, .19, .004, .013, .01)], views=(E_, F_))
    V(p, "body-touch", m, "walnut2", 10.1, [(.036, .028, -.014, .022, .03), (.026, .1, -.012, .02, .022), (.016, .17, -.006, .016, .014)], views=(P_,), solid=False)
    V(p, "cap", m, "walnut2", 10.7, [(.002, .19, 0, .0235, .0245, 6), (.001, .206, 0, .018, .018, 5), (0, .218, 0, .011, .011, 5)])
    lid = [(0, .004, -.006, .05, .008, 8), (.001, .085, -.006, .037, .008, 8), (0, .166, -.006, .024, .008, 8)]
    V(p, "cover-paper", "cover", "wpaper", 11.9, lid, views=(E_,), solid=False)
    V(p, "cover", "cover", "walnut", (12, 10.8, 10.4), lid, line=True)
    V(p, "cover-touch", "cover", "walnut2", (12.1, 10.75, 10.3), [(.02, .012, -.009, .024, .0085), (.0215, .055, -.009, .0165, .009), (.017, .11, -.009, .01, .0085)])
    T(p, "fork", "fork", "steel2", (9, 9, 9), [(0, .007, 0, .009), (.045, .007, 0, .0095), (.06, .007, 0, .014), (.12, .007, 0, .013)])

    stand(p, .0165, .0135, .0135, .247)
    T(p, "lower-shade", "stand", "steel2", (32.2, 62.2, 32.2), [(.006, .16, -.005, .0125), (.0075, .27, -.005, .0145), (.006, .41, -.005, .0105)])
    V(p, "hub", "stand", "steel2", (34, 66, 34), [(0, .08, 0, .023, .023), (0, .105, 0, .028, .028), (0, .13, 0, .022, .022)])
    V(p, "collar", "stand", "steel2", (34.1, 64, 35), [(0, .592, 0, .021, .021), (0, .617, 0, .0235, .0235), (0, .642, 0, .02, .02)])
    V(p, "spine", "desk", "steel2", (37, 59, 37), [(0, -.03, -.014, .018, .018, 5), (.001, .05, -.02, .018, .013, 5), (0, .252, -.02, .0165, .012, 5)])
    for bone, g, f in (("leaf-l", 1, 50), ("leaf-r", -1, 70)):
        S(p, f"{bone}-plate", bone, "steel", (38, f, 40), [(.004, g * .117, 0, .1165, .0115, 8), (.12, g * .1155, .001, .115, .0115, 8), (.246, g * .117, 0, .1165, .0115, 8)], line=True)
        S(p, f"{bone}-ledge", bone, "steel", (42, f + .5, 39), [(-.008, g * .117, -.021, .1165, .021, 8), (.018, g * .117, -.021, .1165, .021, 8)], line=True)
        S(p, f"{bone}-wear", bone, "rub", (42.1, f + .6, 39.1), [(.018, g * .115, -.024, .072, .013), (.0235, g * .117, -.024, .078, .0135)], views=(P_,))
    S(p, "leaf-r-touch", "leaf-r", "steel2", (38.2, 70.2, 40.2), [(.03, -.155, 0, .07, .018), (.09, -.18, 0, .046, .019), (.17, -.203, 0, .023, .018)])
    S(p, "leaf-l-touch", "leaf-l", "steel2", (38.2, 50.2, 40.2), [(.03, .052, 0, .042, .018), (.1, .03, 0, .02, .018)])
    hide(p, E_, "leg-2-line")
    pen(p, .14)


def s200(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.76, 0), (0, .014), (.7, .003), (1.38, 0), (1.48, -.045), (.8, -.1), (0, -.095), (-.6, -.07)])
    lay(p, "case", E_, "black", [(-.723, 0, K), (0, .008), (.724, 0, K), (.716, .6), (.727, 1.209, K), (0, 1.2), (-.725, 1.21, K), (-.716, .55)], 1, line=True)
    touch(p, "under-shade", E_, "black2", [(.17, .055, K), (.4, .04), (.665, .05, K), (.675, .32), (.665, .585, K), (.1, .575), (-.62, .59, K), (-.2, .535), (.28, .49), (.47, .33), (.42, .15)], 1.2, -.112, -.066)
    touch(p, "upper-shade", E_, "black2", [(.3, .8), (.68, .79, K), (.69, 1.0), (.675, 1.16), (.61, 1.02), (.5, .88)], 1.2, -.105, -.066)
    lay(p, "pedals", E_, "brass2", [(-.105, .035, K), (0, .028), (.105, .038, K), (.1, .088), (0, .093), (-.102, .085)], 2)
    face(p, "pedals", E_, "brass2", [(-.105, .035, K), (.105, .038, K), (.1, .088, K), (-.102, .085, K)], -.12, -.066)
    lay(p, "shelf", E_, "black2", [(-.66, .604), (0, .596), (.72, .6, K), (.722, .752, K), (.45, .72), (.1, .69), (-.3, .665)], 4)

    s.ground(F_, "ground", ROOT, [(-.3, 0), (0, .012), (.31, 0), (.44, -.04), (.1, -.1), (-.22, -.075)])
    lay(p, "case", F_, "black", [(-.07, 0, K), (-.076, .3), (-.072, .595, K), (-.21, .598, K), (-.214, .3), (-.21, 0, K), (-.28, 0, K), (-.284, .4), (-.279, .755, K), (-.072, .765, K), (-.078, 1.0), (-.07, 1.21, K), (.29, 1.208, K), (.295, .6), (.289, 0, K), (.1, .008)], 2, line=True)
    touch(p, "side-shade", F_, "black2", [(.02, .05), (.15, .035), (.268, .05, K), (.274, .6), (.262, 1.12), (.225, .85), (.19, .5), (.11, .2)], 2.1, .71, .752)

    s.ground(P_, "ground", ROOT, [(-.6, -.3), (0, -.315), (.75, -.3), (.77, .2), (.9, .03), (.88, -.28), (.6, -.41), (-.1, -.41)])
    lay(p, "shelf", P_, "black2", [(-.724, -.279, K), (-.3, -.283), (.3, -.277), (.722, -.28, K), (.724, -.075, K), (-.72, -.075, K)], 1)
    lay(p, "case", P_, "black", [(-.725, -.08, K), (0, -.088), (.725, -.08, K), (.731, .1), (.724, .29, K), (0, .296), (-.725, .289, K), (-.731, .1)], 3, line=True)
    touch(p, "lid-shade", P_, "black2", [(.02, -.052, K), (.4, -.06), (.695, -.052, K), (.702, .1), (.69, .26, K), (.62, .12), (.42, .005)], 3.1, 1.2, 1.23)

    p.add(cut("case", "piano", PL, "neutral-tint-pale", [(0, -.07), (.6, -.076), (1.209, -.072), (1.209, .289), (.6, .294), (0, .289)], "yz", -.724, .724, tone=.85),
          cut("shelf", "piano", PL, "neutral-tint-pale", [(.598, -.06), (.598, -.255), (.68, -.258), (.76, -.185), (.765, -.06)], "yz", -.724, .724, tone=.85),
          cut("shelf-touch", "piano", PL, "neutral-tint", [(.612, -.284), (.675, -.286), (.784, -.19), (.77, -.12), (.64, -.2)], "yz", .02, .69, role="texture", tone=.62),
          slab("leg-1", "piano", PL, "neutral-tint-pale", (.07, .61, .07), (-.69, .305, -.245), tone=.85, round=.014),
          slab("leg-2", "piano", PL, "neutral-tint", (.07, .61, .07), (.69, .305, -.245), role="texture", tone=.62, round=.014))

    face(p, "back-shade", E_, "black2", [(-.69, .04, K), (.12, .05, K), (-.22, .16), (-.5, .42), (-.68, .98, K)], .28, .306)
    m = "metronome"
    V(p, "body", m, "walnut", 10, [(0, 0, 0, .066, .066, 6), (.001, .035, 0, .062, .062, 6), (-.001, .12, 0, .042, .042, 6), (0, .222, 0, .021, .021, 5)], line=True)
    V(p, "body-touch", m, "walnut2", 10.5, [(.04, .02, .02, .04, .036), (.034, .08, .015, .034, .029), (.024, .15, .01, .025, .021), (.012, .216, .004, .019, .015)], views=(E_, F_))
    V(p, "body-touch", m, "walnut2", 10.5, [(.038, .02, -.018, .036, .036), (.026, .13, -.013, .026, .024)], views=(P_,), solid=False)

    T(p, "lower", "stand", "steel", (32, 62, 32), [(0, .075, 0, .029), (.003, .35, .001, .028), (0, .62, 0, .029)])
    T(p, "upper", "upper", "steel2", (31.5, 61, 33), [(0, -.29, 0, .023), (0, .17, 0, .023)])
    for i, z in ((1, (33, 65, 30)), (2, (30, 63, 30.1)), (3, (33.5, 63.1, 30.2))):
        T(p, f"leg-{i}-line", f"leg-{i}", "steel", z, [(-.01, .006, 0, .028), (.13, .012, 0, .026), (.26, .012, 0, .0215)])
    V(p, "head", "desk", "steel2", (36, 60, 36), [(0, -.045, -.004, .031, .031, 4), (0, .03, -.01, .034, .033, 4)])
    for bone, g, f in (("leaf-l", 1, 50), ("leaf-r", -1, 70)):
        S(p, f"{bone}-plate", bone, "steel", (38, f, 40), [(-.002, g * .112, 0, .124, .023, 6), (.12, g * .11, .002, .121, .023, 6), (.244, g * .112, 0, .124, .023, 6)], line=True)
    S(p, "leaf-r-touch", "leaf-r", "steel2", (38.2, 70.2, 40.2), [(.045, -.135, 0, .085, .037), (.11, -.165, 0, .055, .039), (.19, -.19, 0, .03, .036)])
    hide(p, E_, "leg-2-line")


def s500(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.8, 0), (.2, .03), (1.4, 0), (1.3, -.17), (.1, -.2)])
    lay(p, "case", E_, "black", [(-.72, 0, K), (0, .02), (.722, 0, K), (.708, .6), (.725, 1.212, K), (0, 1.195), (-.726, 1.208, K), (-.708, .6)], 1, line=True)
    touch(p, "drop", E_, "black2", [(-.45, .67, K), (.05, .58), (.36, .42), (.47, .1, K), (.65, .1, K), (.655, .72, K), (.1, .73)], 1.2, -.15, -.06)
    s.ground(F_, "ground", ROOT, [(-.32, 0), (.05, .025), (.33, 0), (.46, -.09), (.05, -.2), (-.25, -.15)])
    lay(p, "case", F_, "black", [(-.07, 0, K), (-.075, .59, K), (-.175, .59, K), (-.175, 0, K), (-.28, 0, K), (-.284, .4), (-.278, .775, K), (-.075, .78, K), (-.07, 1.21, K), (.29, 1.208, K), (.297, .6), (.288, 0, K)], 2, line=True)
    touch(p, "side-drop", F_, "black2", [(.04, .1), (.245, .09, K), (.255, .6), (.235, .95), (.16, .5)], 2.1, .7, .77)
    s.ground(P_, "ground", ROOT, [(-.5, -.3), (.74, -.31), (.78, .2), (.95, -.1), (.7, -.48), (-.1, -.47)])
    lay(p, "case", P_, "black", [(-.724, -.28, K), (0, -.27), (.725, -.28, K), (.735, 0), (.722, .29, K), (0, .3), (-.725, .288, K), (-.735, 0)], 1, line=True)
    touch(p, "lid-drop", P_, "black2", [(-.1, -.06, K), (.3, -.075), (.66, -.06, K), (.672, .24, K), (.56, .1), (.3, .02)], 1.2, 1.18, 1.255)
    p.add(cut("case", "piano", PL, "neutral-tint-pale", [(0, -.07), (.6, -.08), (1.209, -.072), (1.209, .289), (.6, .296), (0, .289)], "yz", -.722, .722, tone=.85),
          cut("shelf", "piano", PL, "neutral-tint-pale", [(.59, -.05), (.59, -.24), (.69, -.243), (.78, -.17), (.78, -.05)], "yz", -.722, .722, tone=.85),
          cut("shelf-touch", "piano", PL, "neutral-tint", [(.6, -.287), (.705, -.29), (.825, -.17), (.805, -.1), (.64, -.18)], "yz", 0, .66, role="texture", tone=.62),
          slab("leg-1", "piano", PL, "neutral-tint-pale", (.105, .61, .105), (-.67, .305, -.2275), tone=.85, round=.025),
          slab("leg-2", "piano", PL, "neutral-tint-pale", (.105, .61, .105), (.67, .305, -.2275), tone=.85, round=.025))
    face(p, "back-drop", E_, "black2", [(-.66, .08, K), (0, .1, K), (-.32, .3), (-.64, .85, K)], .275, .312)
    V(p, "metronome", "metronome", "walnut", 10, [(0, -.005, 0, .085, .085, 4), (.002, .1, 0, .06, .06, 4), (0, .238, 0, .034, .034, 4)])
    V(p, "metronome-drop", "metronome", "walnut2", 10.5, [(.055, .02, .03, .053, .05), (.042, .12, .021, .047, .038), (.022, .23, .008, .035, .027)], views=(E_, F_))
    V(p, "metronome-drop", "metronome", "walnut2", 10.5, [(.045, .02, -.03, .05, .045), (.034, .15, -.02, .036, .032)], views=(P_,), solid=False)
    T(p, "lower", "stand", "steel", (32, 62, 32), [(0, .06, 0, .052), (0, .62, 0, .05)])
    T(p, "upper", "upper", "steel2", (31.5, 61, 33), [(0, -.28, 0, .04), (0, .17, 0, .04)])
    for i, z in ((1, (33, 65, 30)), (2, (30, 63, 30.1)), (3, (33.5, 63.1, 30.2))):
        T(p, f"leg-{i}-line", f"leg-{i}", "steel", z, [(-.01, .02, 0, .05), (.252, .032, 0, .036)])
    for bone, g, f in (("leaf-l", 1, 50), ("leaf-r", -1, 70)):
        S(p, f"{bone}-plate", bone, "steel", (38, f, 40), [(-.01, g * .108, 0, .126, .048, 4), (.12, g * .106, 0, .128, .048, 4), (.25, g * .108, 0, .124, .048, 4)])
    S(p, "leaf-r-drop", "leaf-r", "steel2", (38.2, 70.2, 40.2), [(.05, -.12, 0, .1, .07), (.13, -.15, 0, .07, .075), (.2, -.17, 0, .045, .07)])
    hide(p, E_, "leg-2-line")


SHEETS = [
    (50, s50,
     [("The black upright is one quiet pale wash with its light at the upper left, a dark hook of neutral tint under the keyboard, a small sepia core and pencil panel frames; on it the small walnut pyramid in burnt sienna, its cover a leaf of its own over the ochre niche with rod and weight; beside it the stand as pale ultramarine brush lines with neutral collars and two pencilled sheets.",
       "Das schwarze Klavier ist eine ruhige helle Lavierung mit Licht oben links, einem dunklen Haken aus Neutraltinte unter der Klaviatur, kleinem Sepiakern und Füllungsrahmen in Bleistift; darauf die kleine Nussbaumpyramide in gebrannter Siena, ihr Deckel ein eigenes Blatt über der ockerfarbenen Nische mit Stab und Gewicht; daneben das Pult als helle ultramarine Pinsellinien mit neutralen Muffen und zwei Blechen in Bleistift."),
      ("All at true size: piano 1.45 x 1.21 m, pyramid 115 x 215 mm, desk 0.50 x 0.25 m. Painted wider than built: pendulum rod 9 mm, stand tubes 16 to 22 mm, legs 15 mm, sheets and ledges 12 mm, fork prongs 10 mm.",
       "Alles in wahrer Grösse: Klavier 1,45 x 1,21 m, Pyramide 115 x 215 mm, Pult 0,50 x 0,25 m. Breiter gemalt als gebaut: Pendelstab 9 mm, Pultrohre 16 bis 22 mm, Beine 15 mm, Bleche und Leisten 12 mm, Gabelzinken 10 mm."),
      ("The scale is three pencil strokes on the ochre plate, the panels are frames of one stroke, fallboard and keybed one band with the worn key slip as bare paper.",
       "Die Skala sind drei Bleistiftstriche auf der ockerfarbenen Platte, die Füllungen Rahmen aus einem Strich, Klappe und Stuhlboden ein Band mit der abgegriffenen Schlossleiste als blankem Papier."),
      ("Keys, action, the pivot boss, the other scale marks, bottom board; the rear leg line is left out of the side view, where it would double the wash.",
       "Tasten, Mechanik, die Lagerwarze, die übrigen Skalenstriche, der Unterboden; die hintere Beinlinie fehlt in der Seitenansicht, wo sie die Lavierung verdoppeln würde.")],
     [("A closed soft-edged piano case with cheeks, sloping fallboard and free legs; the pyramid is a hollow shell of three thin walls with crown, cap and chipped plinth, the brass plate, rod and weight inside and the cover in front; the stand is made of round brush-line lofts and thin pillow sheets.",
       "Ein geschlossener Klavierkorpus mit weichen Kanten, Wangen, schräger Klappe und freien Beinen; die Pyramide ist eine hohle Schale aus drei dünnen Wänden mit Krone, Kappe und abgestossenem Sockel, innen Messingplatte, Stab und Gewicht, davor der Deckel; das Pult besteht aus runden Pinsellinien und dünnen Kissenblechen."),
      ("As the 1:50 drawing; the second touches follow its contours and stand 3 to 10 mm proud.", "Wie die Zeichnung 1:50; die zweiten Tupfer folgen ihren Konturen und stehen 3 bis 10 mm vor."),
      ("The piano case is one block without an inside, since it never opens.", "Der Klavierkorpus ist ein Block ohne Innenraum, da er sich nie öffnet."),
      ("Scale marks, lower panel frame, scratches, ground wash.", "Skalenstriche, unterer Füllungsrahmen, Kratzer, Bodenlavierung.")]),
    (100, s100,
     [("One wash per form: case, keyboard band, lid and two legs in pale neutral with one dark hook and one sepia corner; the pyramid is one soft body with a sienna shadow side, its cover a separate leaf; the stand five brush lines with two dark collars and two sheets.",
       "Eine Lavierung je Form: Korpus, Klaviaturband, Deckel und zwei Beine in hellem Neutralton mit einem dunklen Haken und einer Sepiaecke; die Pyramide ist ein weicher Körper mit sienafarbener Schattenseite, ihr Deckel ein eigenes Blatt; das Pult fünf Pinsellinien mit zwei dunklen Muffen und zwei Blechen."),
      ("Stand tubes and legs are painted 27 to 33 mm wide, sheets 23 mm thick, the fork is one stroke of 18 to 28 mm; the pyramid keeps its size.", "Pultrohre und Beine sind 27 bis 33 mm breit gemalt, die Bleche 23 mm dick, die Gabel ist ein Strich von 18 bis 28 mm; die Pyramide behält ihre Grösse."),
      ("Plinth, shell and cap are one contour, both pedals one ochre stroke, head and spine of the desk one body.", "Sockel, Schale und Kappe sind eine Kontur, beide Pedale ein ockerfarbener Strich, Pultkopf und Mittelsteg ein Körper."),
      ("Pendulum, weight, scale and key, the clamp screw, desk slots, lower panel frame, the plinth chip.", "Pendel, Gewicht, Skala und Schlüssel, die Klemmschraube, Pultschlitze, unterer Füllungsrahmen, die Sockelecke.")],
     [("Soft blocks for the piano, one tapering loft for the pyramid with its sienna flank and the leaning cover, round lofts for the stand.", "Weiche Blöcke für das Klavier, ein sich verjüngender Loft für die Pyramide mit sienafarbener Flanke und angelehntem Deckel, runde Lofts für das Pult."),
      ("As the 1:100 drawing; second touches stand 7 to 24 mm proud.", "Wie die Zeichnung 1:100; zweite Tupfer stehen 7 bis 24 mm vor."),
      ("The pyramid is closed: its works are not visible at this scale.", "Die Pyramide ist geschlossen: ihr Werk ist in diesem Massstab nicht sichtbar."),
      ("Pendulum, weight, key, clamp screw, slots, pencil frames, ground wash.", "Pendel, Gewicht, Schlüssel, Klemmschraube, Schlitze, Bleistiftrahmen, Bodenlavierung.")]),
    (200, s200,
     [("The piano is one pencilled mass with a loose dark touch under the keyboard and one at the upper right; the pyramid one warm point on it, the stand a few thick pale strokes under two sheets with one dark wedge.",
       "Das Klavier ist eine Masse in Bleistift mit einem losen dunklen Tupfer unter der Klaviatur und einem oben rechts; die Pyramide ein warmer Punkt darauf, das Pult wenige dicke helle Striche unter zwei Blechen mit einem dunklen Keil."),
      ("The pyramid grows to 132 x 222 mm, stand tubes to 46 to 58 mm, legs taper from 56 to 43 mm, sheets are 46 mm thick, piano legs 70 mm.", "Die Pyramide wächst auf 132 x 222 mm, die Pultrohre auf 46 bis 58 mm, die Beine laufen von 56 auf 43 mm, die Bleche sind 46 mm dick, die Klavierbeine 70 mm."),
      ("The keyboard is one dark brush band, the lid belongs to the case, the ledges to the sheets.", "Die Klaviatur ist ein dunkles Pinselband, der Deckel gehört zum Korpus, die Leisten zu den Blechen."),
      ("Cover, fork, hub, collar, frames, every trace of use and every open pencil stroke.", "Metronomdeckel, Gabel, Nabe, Muffe, Rahmen, jede Gebrauchsspur und jeder offene Bleistiftstrich.")],
     [("Case, keyboard block and two legs, the right one in shade; a soft pyramid with a sienna flank; the stand as thick round strokes on its own bones.", "Korpus, Klaviaturblock und zwei Beine, das rechte im Schatten; eine weiche Pyramide mit sienafarbener Flanke; das Pult als dicke runde Striche auf eigenen Knochen."),
      ("As the 1:200 drawing; second touches stand 14 to 40 mm proud.", "Wie die Zeichnung 1:200; zweite Tupfer stehen 14 bis 40 mm vor."),
      ("The keyboard is a bevelled block, each leg one tapering loft.", "Die Klaviatur ist ein abgeschrägter Block, jedes Bein ein verjüngter Loft."),
      ("Cover, fork, hub, collar, ledges, ground wash.", "Metronomdeckel, Gabel, Nabe, Muffe, Leisten, Bodenlavierung.")]),
    (500, s500,
     [("A pale neutral blot with one dark drop, a warm sienna point on its left third, and a small pale stand with a dark drop to the right: only the piano carries the pencil.",
       "Ein heller neutraler Fleck mit einem dunklen Tropfen, ein warmer Sienapunkt auf dem linken Drittel und rechts ein kleines helles Pult mit dunklem Tropfen: nur das Klavier trägt den Bleistift."),
      ("The pyramid is enlarged to 170 x 238 mm (0.34 mm on paper) so that the title object stays visible; stand strokes are 72 to 104 mm wide, sheets 96 mm thick, piano legs 105 mm.", "Die Pyramide ist auf 170 x 238 mm vergrössert (0,34 mm auf dem Papier), damit der Titelgegenstand sichtbar bleibt; die Pultstriche sind 72 bis 104 mm breit, die Bleche 96 mm dick, die Klavierbeine 105 mm."),
      ("Case, keyboard and lid are one mass; tube, legs and sheets are separate strokes only because each moves on its own.", "Korpus, Klaviatur und Deckel sind eine Masse; Rohr, Beine und Bleche sind nur deshalb eigene Striche, weil sich jedes für sich bewegt."),
      ("Pedals, cover, fork, desk head, all traces of use.", "Pedale, Metronomdeckel, Gabel, Pultkopf, alle Gebrauchsspuren.")],
     [("A block with a keyboard step on two legs, a blunt pyramid with a sienna flank and a stubby stand with two thick sheets.", "Ein Block mit Klaviaturstufe auf zwei Beinen, eine stumpfe Pyramide mit sienafarbener Flanke und ein gedrungenes Pult mit zwei dicken Blechen."),
      ("As the 1:500 drawing; the drops stand 20 to 90 mm proud.", "Wie die Zeichnung 1:500; die Tropfen stehen 20 bis 90 mm vor."),
      ("Every stroke is one loft of two or three sections.", "Jeder Strich ist ein Loft aus zwei oder drei Schnitten."),
      ("Pedals, cover, fork, desk head, ground wash.", "Pedale, Metronomdeckel, Gabel, Pultkopf, Bodenlavierung.")]),
]
for scale, artist, drawn, modelled in SHEETS:
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
