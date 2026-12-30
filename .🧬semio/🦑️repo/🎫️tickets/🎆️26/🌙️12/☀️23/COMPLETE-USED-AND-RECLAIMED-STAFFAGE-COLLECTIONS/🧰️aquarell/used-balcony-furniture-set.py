"""🪴 Used folding balcony set in aquarell at 1:50, 1:100, 1:200 and 1:500: greyed slats as pale neutral brush strokes with bare paper between them, the sheltered main frames in the warm sienna the wood once had, the two replacement boards in fresh ochre, rust running from the scissor bolts. Every board and leg is a soft body in the frame of its bone, so the scissors open in every view. Every number is placed by hand."""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, ALL, flowing, soft, text
from c_kit import IDENT
from garden import Garden

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🪑️objects/used-balcony-furniture-set", "ground"
OLD, NEW, ZN = "hardwood-weathered", "hardwood-oiled", "steel-galvanised"
FP, EF, EP = (F_, P_), (E_, F_), (E_, P_)
INK = {"grey": (OLD, "neutral-tint-pale", .88), "grey2": (OLD, "neutral-tint", .64), "warm": (OLD, "burnt-sienna-pale", .88), "warm2": (OLD, "burnt-sienna", .66), "core": (OLD, "sepia", .5), "moss": (OLD, "sap-green", .66),
       "fresh": (NEW, "yellow-ochre-pale", .92), "fresh2": (NEW, "yellow-ochre", .68), "bolt": (ZN, "neutral-tint", .55), "rust": (ZN, "burnt-sienna", .64), "paper": (OLD, "paper", .95), "g": (OLD, "graphite", .35)}
NOTES = text("Folding balcony set for two, greyed by years outdoors, painted wet: slats as pale neutral brush strokes with bare paper between them, the sheltered main frames in the pale sienna the wood once had, the two replacement boards in fresh ochre, "
             "rust running from the scissor bolts, a broken corner on the far table slat. Table and chairs are three whole figures on their own bones, so they open one after the other.",
             "Klappbares Balkonset für zwei, von Jahren im Freien vergraut, nass gemalt: Latten als helle neutrale Pinselstriche mit blankem Papier dazwischen, die geschützten Hauptrahmen im hellen Siena, das das Holz einmal hatte, die zwei Ersatzbretter in frischem Ocker, "
             "Rost, der von den Scherenbolzen läuft, eine abgebrochene Ecke an der äussersten Tischlatte. Tisch und Stühle sind drei ganze Figuren an eigenen Knochen und öffnen sich nacheinander.")
CHAIRS = (("chair-b", -1), ("chair-a", 1))
SIDES = (("l", 1), ("r", -1))


def order(p, bone, u, v, near, lift=0.0):
    """🪜 Paint order at rest: nearer to the right in the side view, further ahead of the leaning stack in front and plan."""
    x, y, _ = p.world(bone, (u, v, 0))
    reach = 50 + 100 * (x * .9816 + y * .1908) + lift
    return (round(50 - 100 * near + lift, 3), round(reach, 3), round(reach, 3))


def across(p, id, bone, ink, rows, line=False, views=ALL, solid=True, lift=0.0, flow=3):
    """🖌️ A brush stroke across its bone, from right to left: rows (across, along, off the face, half width, half thickness[, exponent])."""
    material, swatch, tone = p.palette[ink]
    sections = [(u, v, w, a, b, *rest) for w, u, v, a, b, *rest in flowing(rows, flow)]
    middle = rows[len(rows) // 2]
    if views: p._loft(id, bone, sections, IDENT, swatch, tone, order(p, bone, middle[1], middle[2], min(row[0] for row in rows), lift), "body" if line else "texture", views)
    if solid: p.solids.append(soft(id, bone, material, swatch, sections, role="body" if line else "texture", tone=tone, rot=IDENT))


def touch(p, id, bone, ink, rows, **more):
    """💧 A second touch across its bone with both ends rounded like a loaded brush tip."""
    (w0, u0, v0, a0, b0), (w1, u1, v1, a1, b1) = rows[0], rows[-1]
    start = [(w0 - a0 * t, u0, v0, a0 * k, b0 * (.6 + .4 * k)) for t, k in ((1, .2), (.72, .68), (.36, .92))]
    end = [(w1 + a1 * t, u1, v1, a1 * k, b1 * (.6 + .4 * k)) for t, k in ((.36, .92), (.72, .68), (1, .2))]
    body = [(w, u, v, a, b) for w, u, v, a, b in flowing(rows, 5)]
    across(p, id, bone, ink, start + body + end, flow=0, **more)


def along(p, id, bone, ink, rows, line=False, views=ALL, solid=True, lift=0.0, cap=None, near=None):
    """🦵 A brush stroke along its bone: rows (along, off the face, across, half depth, half width[, exponent])."""
    material, swatch, tone = p.palette[ink]
    middle = rows[len(rows) // 2]
    p.soft(id, bone, rows, swatch, material, tone, order(p, bone, middle[0], middle[1], middle[2] - middle[4] if near is None else near, lift), line=line, views=views, solid=solid, cap=cap)


def pen(p, id, bone, points, r, lift, views):
    """✏️ A graphite stroke that follows its bone in the drawing and in the model."""
    material, swatch, tone = p.palette["g"]
    p.tube(id, bone, [(*q, r, r) for q in points], swatch, material, tone, order(p, bone, *points[0], lift), views=views, role="detail", tips=False)


def bare(p, id, bone, rows):
    """📄 Two layers of bare paper under a slatted field: the lights between the slats stay clean and hide what lies behind."""
    for name in (id, id + "-2"): across(p, name, bone, "paper", rows, views=FP, solid=False, lift=-1.2)


def legs(p, id, bone, ink, w, half, rows, line=True):
    """🦿 The left and the right leg of a frame; the side view shows only the near right one, which covers the left."""
    for side, s in SIDES: along(p, f"{id}-{side}", bone, ink, [(u, v, s * w, d, half * k, 4) for u, v, d, k in rows], line=line, views=ALL if side == "r" else FP)


def flank(p, id, bone, ink, w, half, rows, lift=.6):
    """🌘 A second touch on the outer face of both legs of a frame, seen from the side."""
    for side, s in SIDES: along(p, f"{id}-{side}", bone, ink, [(u, v, s * w, d, half) for u, v, d in rows], views=(E_,) if side == "r" else (), lift=lift, near=-w)


def grounds(p, e, f, table, chair):
    """🌫️ The wash travels with the furniture: under the table in the side view and in plan, under chair B in plan, at the fixed floor marker in the front view, where all three stand behind one another."""
    for view, id, bone, points in ((E_, "ground", "table-slide", e), (F_, "ground", ROOT, f), (P_, "ground", "table-slide", table), (P_, "ground-chair-b", "chair-b-slide", chair)): p.s.ground(view, id, bone, points)


def s50(p):
    T, L, X = "table-top", "table-legs", "table-cross"
    bare(p, "table-paper", T, [(-.29, .22, -.0265, .292, .004, 8), (.255, .22, -.0265, .292, .004, 8), (.292, .2, -.0265, .27, .004, 8)])
    v, t = -.0265, .0085
    across(p, "table-slat-0", T, "grey", [(-.298, .4765, v, .0405, t, 5), (-.1, .4775, v, .0425, t, 5), (.1, .4755, v, .042, t, 5), (.255, .477, v, .0415, t, 5), (.279, .464, v, .028, t, 5), (.299, .452, v, .0165, t, 5)], line=True)
    across(p, "table-slat-1", T, "grey", [(-.3, .372, v, .0395, t, 5), (-.12, .3735, v, .041, t, 5), (.14, .3705, v, .039, t, 5), (.297, .372, v, .0405, t, 5)], line=True)
    across(p, "table-slat-2", T, "grey", [(-.296, .2705, v, .041, t, 5), (-.05, .269, v, .0395, t, 5), (.17, .272, v, .041, t, 5), (.3, .2705, v, .0395, t, 5)], line=True)
    across(p, "table-slat-3", T, "fresh", [(-.3, .169, v, .041, t, 5), (-.15, .1705, v, .0415, t, 5), (.1, .1685, v, .042, t, 5), (.3, .17, v, .041, t, 5)], line=True)
    across(p, "table-slat-4", T, "grey", [(-.299, .068, v, .0395, t, 5), (.02, .0695, v, .041, t, 5), (.2, .067, v, .04, t, 5), (.296, .0685, v, .0405, t, 5)], line=True)
    across(p, "table-slat-5", T, "grey", [(-.297, -.038, v, .0405, t, 5), (-.12, -.0365, v, .042, t, 5), (.12, -.039, v, .0405, t, 5), (.299, -.0375, v, .042, t, 5)], line=True)
    low, top, d = -.0165, -.0365, .0045
    for i, ink, rows in ((0, "grey2", [(-.09, .492, .004), (.0, .487, .014), (.11, .484, .024), (.175, .487, .019), (.194, .489, .012)]), (1, "grey2", [(-.01, .388, .004), (.07, .384, .013), (.15, .38, .02), (.19, .381, .012)]),
                         (2, "warm", [(-.19, .292, .006), (-.09, .29, .009), (.06, .287, .013), (.15, .284, .012), (.19, .283, .007)]), (3, "fresh2", [(.03, .188, .004), (.11, .182, .015), (.175, .179, .019), (.196, .18, .011)]),
                         (4, "grey2", [(.1, .085, .003), (.16, .08, .011), (.196, .079, .008)])):
        touch(p, f"under-touch-{i}", T, ink, [(w, u, low, a, d) for w, u, a in rows], views=(F_,), lift=.5)
    for i, ink, rows in ((5, "grey2", [(-.278, -.05, .012), (-.2, -.052, .021), (-.05, -.057, .014), (.075, -.062, .004)]), (4, "warm", [(-.275, .052, .01), (-.15, .05, .015), (.05, .047, .011), (.22, .05, .005)]),
                         (3, "fresh2", [(-.278, .158, .012), (-.2, .154, .019), (-.09, .149, .012), (.03, .143, .004)]), (2, "grey2", [(-.276, .258, .012), (-.23, .255, .017), (-.13, .248, .004)]),
                         (1, "grey2", [(-.274, .36, .01), (-.24, .356, .013), (-.18, .351, .004)]), (0, "core", [(.238, .505, .004), (.262, .489, .007), (.284, .467, .007), (.293, .454, .004)])):
        touch(p, f"top-touch-{i}", T, ink, [(w, u, top, a, d) for w, u, a in rows], views=(P_,), lift=.5)
    material, swatch, tone = p.palette["warm2"]
    p.tube("pot-ring", T, [(u, -.0355, w, .0052, .0052) for u, w in ((.245, .125), (.227, .146), (.2, .154), (.17, .145), (.15, .121), (.146, .09), (.156, .06), (.18, .04), (.208, .038), (.234, .052))], swatch, material, tone, order(p, T, .2, -.034, 0, .7), line=False, views=(P_,), tips=False)
    pen(p, "grain-1", T, [(.366, -.036, .29), (.37, -.036, .21), (.367, -.036, .13)], .0017, .8, (P_,))
    pen(p, "grain-4", T, [(.074, -.036, .285), (.071, -.036, .2), (.075, -.036, .06)], .0017, .8, (P_,))
    pen(p, "grain-under", T, [(.262, -.0165, -.2), (.266, -.0165, -.08), (.262, -.0165, .02)], .0017, .8, (F_,))
    for side, s in SIDES: along(p, f"cleat-{side}", T, "grey", [(-.056, -.007, s * .275, .0085, .0125, 4), (.08, -.0075, s * .2755, .0115, .014, 4), (.3, -.0068, s * .2745, .0112, .0135, 4), (.496, -.007, s * .275, .0085, .0125, 4)], views=ALL if side == "r" else FP, near=-.2)
    along(p, "rack", T, "grey2", [(.244, -.002, 0, .013, .017, 5), (.275, .005, .001, .0235, .02, 5), (.38, .0055, -.001, .0245, .0205, 5), (.466, .005, 0, .0235, .019, 5)])
    p.dot("rack-notch", T, (.42, .0265, 0), .0105, "sepia", OLD, .5, order(p, T, .42, .0265, 0, .6), views=(F_,))
    across(p, "rail-c", L, "warm", [(-.26, .117, .0275, .0175, .01, 4), (-.05, .1185, .0275, .0185, .0105, 4), (.26, .1165, .0275, .0178, .01, 4)], line=True)
    touch(p, "rail-c-touch", L, "warm2", [(.03, .11, .0275, .003, .013), (.12, .111, .0275, .0085, .0145), (.225, .11, .0275, .0092, .0145), (.246, .111, .0275, .006, .013)], views=(F_,), lift=.6)
    touch(p, "rail-d-moss", X, "moss", [(-.2, -.333, -.004, .006, .0095), (-.17, -.332, -.004, .0092, .0105), (-.12, -.3305, -.004, .0065, .0095), (-.08, -.33, -.004, .003, .008)], lift=.8, views=FP)
    touch(p, "rail-d-touch", X, "grey2", [(.04, -.35, 0, .003, .013), (.12, -.3505, 0, .0078, .0145), (.19, -.35, 0, .007, .0135)], lift=.6, views=(F_,))
    legs(p, "leg-c", L, "warm", .25, .0102, [(-.008, .0125, .0045, .7), (.004, .0075, .0105, .9), (.018, .001, .0168, 1), (.22, .0025, .0175, 1), (.454, 0, .0185, 1), (.68, -.0025, .0172, 1), (.848, 0, .0175, 1)])
    flank(p, "leg-c-touch", L, "warm2", .2595, .0045, [(.012, -.002, .007), (.06, -.006, .0095), (.13, -.0085, .007), (.2, -.0105, .0025)])
    across(p, "rail-d", X, "grey", [(-.219, -.3455, 0, .0178, .0105, 4), (.04, -.3435, 0, .0185, .0105, 4), (.219, -.345, 0, .0175, .0105, 4)], line=True)
    across(p, "dowel", X, "grey", [(-.219, .3665, 0, .0122, .0122), (.0, .3675, 0, .013, .013), (.219, .3665, 0, .0122, .0122)], line=True)
    legs(p, "leg-d", X, "grey", .2288, .0098, [(-.4602, -.0125, .0045, .7), (-.448, -.0075, .0105, .9), (-.434, -.001, .0168, 1), (-.2, -.0025, .0175, 1), (0, 0, .0185, 1), (.2, .002, .0172, 1), (.3665, 0, .0172, 1)])
    flank(p, "leg-d-touch", X, "grey2", .238, .0045, [(-.438, -.004, .007), (-.38, -.0075, .009), (-.3, -.0095, .006), (-.24, -.011, .0025)])
    for side, s in SIDES:
        views = ALL if side == "r" else FP
        p.dot(f"table-bolt-x-{side}", L, (.4538, 0, s * .263), .0095, "neutral-tint", ZN, .55, order(p, L, .454, 0, -.27, .9), views=views)
        p.dot(f"table-bolt-top-{side}", L, (.8481, 0, s * .291), .009, "neutral-tint", ZN, .55, order(p, L, .848, 0, -.297, .9), views=views)
    flank(p, "table-rust", L, "rust", .2605, .004, [(.31, .003, .002), (.335, .003, .004), (.37, .002, .0062), (.408, 0, .0095), (.436, .002, .0085)], lift=.7)
    for c, m in CHAIRS:
        B, G, S = f"{c}-back", f"{c}-legs", f"{c}-seat"
        a, near = (.0015, 1) if m > 0 else (-.0015, -1)
        bare(p, f"{c}-seat-paper", S, [(-.151, .135, -.018 * m, .174, .0035, 8), (.151, .135, -.018 * m, .174, .0035, 8)])
        v, t = -.018 * m, .0076
        for j, u, h, e0, e1 in ((0, -.0172, .0272, .157, .155), (1, .061, .0258, .154, .158), (2, .1352, .0262, .158, .156), (3, .209, .0256, .155, .1575), (4, .2874, .0268, .1575, .154)):
            across(p, f"{c}-seat-slat-{j}", S, "grey", [(-e0, u, v, h - .0008, t, 5), (-.05, u + a, v, h, t, 5), (.06, u - a, v, h - .0006, t, 5), (e1, u, v, h, t, 5)], line=True)
            p.s.views[F_][-1]["role"] = "texture"
        for j, rows in ((((0, [(-.141, -.026, .009), (-.09, -.027, .0145), (.0, -.03, .01), (.075, -.033, .003)]), (1, [(-.141, .052, .009), (-.09, .05, .0135), (-.01, .046, .003)]), (2, [(-.141, .127, .009), (-.1, .124, .011), (-.045, .12, .003)]), (3, [(-.141, .2, .007), (-.1, .197, .003)]))) if m > 0
                         else (((4, [(-.141, .296, .009), (-.08, .298, .0142), (.02, .302, .009), (.085, .304, .003)]), (3, [(-.141, .217, .009), (-.1, .219, .0132), (-.02, .223, .003)]), (2, [(-.141, .143, .009), (-.11, .145, .0108), (-.06, .148, .003)]), (1, [(-.141, .069, .007), (-.105, .072, .003)])))):
            touch(p, f"{c}-seat-touch-{j}", S, "grey2", [(w, u, -.0275 * m, h, .004) for w, u, h in rows], views=(P_,), lift=.5)
        for side, s in SIDES: along(p, f"{c}-seat-rail-{side}", S, "grey", [(-.037, 0, s * .148, .009, .0085, 4), (.13, .001 * m, s * .1475, .0112, .0094, 4), (.309, 0, s * .148, .009, .0085, 4)], views=ALL if side == "r" else FP)
        across(p, f"{c}-front-rail", B, "warm", [(-.2, .1065, -.025 * m, .0172, .0078, 4), (.03, .1085, -.025 * m, .0182, .0082, 4), (.2, .107, -.025 * m, .0174, .0078, 4)], line=True)
        for n, u, h, ink in ((0, .9208, .0192, "grey" if m > 0 else "fresh"), (1, .8572, .0205, "grey")):
            across(p, f"{c}-back-paper-{n}", B, "paper", [(-.176, u, 0, h - .002, .003, 6), (.176, u, 0, h - .002, .003, 6)], views=FP, solid=False, lift=-.3)
            across(p, f"{c}-back-slat-{n}", B, ink, [(-.18, u, 0, h - .001, .0072, 5), (-.06, u + .0015, 0, h + .0008, .0074, 5), (.08, u - .0012, 0, h, .0074, 5), (.18, u, 0, h - .0006, .0072, 5)], line=True)
        for n, ink, rows in ((0, "grey2" if m > 0 else "fresh2", [(.01, .914, .003), (.08, .915, .0085), (.15, .915, .0115), (.166, .916, .007)]), (1, "grey2", [(-.05, .847, .003), (.05, .8485, .0095), (.14, .85, .0125), (.166, .851, .008)])):
            touch(p, f"{c}-back-touch-{n}", B, ink, [(w, u, 0, h, .0112) for w, u, h in rows], views=(F_,), lift=.5)
        across(p, f"{c}-rear-rail", G, "grey", [(-.159, -.344, 0, .0142, .0098, 4), (.02, -.3425, 0, .0152, .0102, 4), (.159, -.3438, 0, .0145, .0098, 4)], line=True)
        legs(p, f"{c}-leg", G, "grey", .1688, .0098, [(-.4595, .0105 * m, .0042, .7), (-.447, .006 * m, .009, .9), (-.431, .001 * m, .0136, 1), (-.2, -.0015, .0142, 1), (0, 0, .0152, 1), (.156, 0, .0138, 1)])
        flank(p, f"{c}-leg-touch", G, "grey2", .178, .0042, [(-.432, -.003, .0055), (-.38, -.0055, .0075), (-.31, -.0068, .0055), (-.25, -.008, .0024)])
        legs(p, f"{c}-stile", B, "warm", .19, .0102, [(-.0075, -.0122 * m, .0045, .7), (.004, -.007 * m, .0105, .9), (.018, -.001 * m, .0168, 1), (.2, .002, .0174, 1), (.36, 0, .0184, 1), (.62, -.002, .0172, 1), (.95, 0, .0175, 1)])
        flank(p, f"{c}-stile-touch", B, "warm2", .1995, .0045, [(.014, -.003, .0068), (.06, -.0062, .009), (.13, -.0085, .0066), (.21, -.0105, .0024)])
        flank(p, f"{c}-stile-shade", B, "warm2", .1995, .0045, [(.6, -.0108, .0024), (.7, -.0085, .0062), (.8, -.0075, .0075), (.885, -.0085, .003)])
        flank(p, f"{c}-rust", B, "rust", .2005, .004, [(.245, .0025, .002), (.28, .0015, .0058), (.314, 0, .009), (.339, .002, .0085)], lift=.7)
        for side, s in SIDES:
            views = ALL if side == "r" else FP
            p.dot(f"{c}-bolt-x-{side}", B, (.3561, 0, s * .203), .0092, "neutral-tint", ZN, .55, order(p, B, .356, 0, -.21, .9), views=views)
            p.dot(f"{c}-pin-{side}", S, (.1653, 0, s * .2015), .0075, "neutral-tint", ZN, .55, order(p, S, .1653, 0, -.207, .9), views=views)
    pen(p, "chair-a-check", "chair-a-seat", [(.137, -.0265, -.152), (.14, -.0265, -.06), (.135, -.0265, .02)], .0016, .8, (P_,))
    pen(p, "chair-a-grain", "chair-a-back", [(.862, -.0088, -.165), (.859, -.0088, -.09), (.862, -.0088, -.02)], .0016, .8, (F_,))
    pen(p, "chair-b-grain", "chair-b-seat", [(.063, .0265, .15), (.059, .0265, .06), (.062, .0265, -.03)], .0016, .8, (P_,))
    grounds(p, [(.08, .008), (.3, .014), (.56, .008), (.72, -.004), (.42, -.022), (.12, -.012)], [(-.31, 0), (0, .006), (.32, 0), (.43, -.013), (.06, -.03), (-.27, -.02)],
            [(.2, -.288), (.34, -.296), (.5, -.29), (.64, -.306), (.6, -.35), (.44, -.372), (.26, -.355)], [(.33, -.2), (.5, -.19), (.64, -.205), (.67, -.24), (.6, -.272), (.45, -.268), (.35, -.25)])


def s100(p):
    T, L, X = "table-top", "table-legs", "table-cross"
    v, t = -.0235, .0112
    bare(p, "table-paper", T, [(-.285, .22, v, .285, .006, 8), (.25, .22, v, .285, .006, 8), (.284, .195, v, .258, .006, 8)])
    across(p, "table-board-0", T, "grey", [(-.297, .465, v, .053, t, 5), (0, .468, v, .0555, t, 5), (.238, .4645, v, .0545, t, 5), (.3, .441, v, .03, t, 5)], line=True)
    across(p, "table-board-1", T, "grey", [(-.301, .303, v, .054, t, 5), (.05, .2995, v, .056, t, 5), (.298, .3025, v, .0535, t, 5)], line=True)
    across(p, "table-board-2", T, "fresh", [(-.298, .138, v, .056, t, 5), (-.04, .1405, v, .0545, t, 5), (.301, .137, v, .056, t, 5)], line=True)
    across(p, "table-board-3", T, "grey", [(-.3, -.024, v, .054, t, 5), (.03, -.0275, v, .0555, t, 5), (.297, -.0245, v, .054, t, 5)], line=True)
    for i, ink, rows in ((0, "grey2", [(-.1, .489, .006), (.03, .482, .024), (.12, .477, .03), (.168, .48, .021)]), (1, "grey2", [(.03, .328, .006), (.11, .318, .022), (.155, .313, .025), (.176, .315, .016)]), (2, "fresh2", [(.075, .16, .006), (.13, .153, .018), (.176, .151, .017)])):
        touch(p, f"under-touch-{i}", T, ink, [(w, u, -.0115, a, .008) for w, u, a in rows], views=(F_,), lift=.5)
    for i, ink, rows in ((3, "grey2", [(-.266, -.039, .02), (-.17, -.043, .031), (.0, -.052, .017), (.1, -.058, .006)]), (2, "fresh2", [(-.266, .121, .019), (-.18, .118, .029), (-.06, .108, .006)]), (1, "grey2", [(-.268, .288, .017), (-.22, .284, .021), (-.13, .275, .006)])):
        touch(p, f"top-touch-{i}", T, ink, [(w, u, -.0355, a, .008) for w, u, a in rows], views=(P_,), lift=.5)
    material, swatch, tone = p.palette["warm2"]
    p.tube("pot-ring", T, [(u, -.036, w, .0085, .0085) for u, w in ((.334, .16), (.313, .176), (.286, .179), (.263, .165), (.25, .141), (.25, .113), (.264, .089), (.289, .077), (.315, .08))], swatch, material, tone, order(p, T, .3, -.034, 0, .7), line=False, views=(P_,), tips=False)
    for side, s in SIDES: along(p, f"cleat-{side}", T, "grey", [(-.05, -.003, s * .279, .01, .014, 4), (.22, -.0035, s * .28, .012, .015, 4), (.49, -.003, s * .279, .01, .014, 4)], views=ALL if side == "r" else FP, near=-.2)
    along(p, "rack", T, "grey2", [(.25, .004, 0, .02, .02, 4), (.35, .006, .002, .0235, .0245, 4), (.45, .005, 0, .021, .021, 4)])
    across(p, "rail-c", L, "warm", [(-.258, .118, .031, .02, .0135, 4), (.03, .121, .031, .0215, .014, 4), (.258, .1175, .031, .02, .0135, 4)])
    touch(p, "rail-c-touch", L, "warm2", [(.05, .11, .031, .005, .018), (.15, .111, .031, .013, .0205), (.235, .11, .031, .01, .018)], views=(F_,), lift=.6)
    touch(p, "rail-d-moss", X, "moss", [(-.18, -.331, -.005, .009, .015), (-.14, -.329, -.005, .013, .0165), (-.07, -.327, -.005, .005, .012)], lift=.8, views=FP)
    legs(p, "leg-c", L, "warm", .255, .0148, [(-.005, .01, .0075, .75), (.014, .002, .018, 1), (.25, .003, .0192, 1), (.5, -.002, .0202, 1), (.846, 0, .019, 1)])
    flank(p, "leg-c-touch", L, "warm2", .27, .0085, [(.016, -.003, .009), (.09, -.007, .0125), (.2, -.0115, .004)])
    across(p, "rail-d", X, "grey", [(-.21, -.345, 0, .02, .0135, 4), (-.02, -.342, 0, .0212, .014, 4), (.21, -.3455, 0, .02, .0135, 4)])
    across(p, "dowel", X, "grey", [(-.21, .3665, 0, .0155, .0155), (0, .368, 0, .0168, .0168), (.21, .3665, 0, .0155, .0155)])
    legs(p, "leg-d", X, "grey", .2232, .0148, [(-.456, -.01, .0075, .75), (-.438, -.002, .018, 1), (-.18, -.003, .0192, 1), (.1, .002, .0198, 1), (.3645, 0, .0185, 1)])
    flank(p, "leg-d-touch", X, "grey2", .238, .0085, [(-.436, -.003, .009), (-.36, -.007, .012), (-.26, -.0115, .004)])
    for side, s in SIDES: p.dot(f"table-bolt-{side}", L, (.4538, 0, s * .274), .0155, "neutral-tint", ZN, .55, order(p, L, .454, 0, -.285, .9), views=ALL if side == "r" else FP)
    flank(p, "table-rust", L, "rust", .272, .0075, [(.31, .004, .0045), (.38, .001, .012), (.43, .003, .011)], lift=.7)
    for c, m in CHAIRS:
        B, G, S = f"{c}-back", f"{c}-legs", f"{c}-seat"
        v, t = -.0085 * m, .0135
        bare(p, f"{c}-seat-paper", S, [(-.132, .135, v, .17, .006, 8), (.132, .135, v, .17, .006, 8)])
        for j, u, h, bow in ((0, .0, .0435, .002), (1, .135, .0445, -.0025), (2, .2705, .043, .002)):
            across(p, f"{c}-seat-board-{j}", S, "grey", [(-.139, u, v, h, t, 5), (.02 * m, u + bow, v, h + .0012, t, 5), (.139, u - .001, v, h - .001, t, 5)], line=True)
            p.s.views[F_][-1]["role"] = "texture"
        for j, rows in ((((0, [(-.116, -.013, .015), (-.05, -.017, .023), (.07, -.025, .005)]), (1, [(-.116, .123, .015), (-.07, .119, .019), (.0, .113, .005)]))) if m > 0 else (((2, [(-.116, .284, .015), (-.04, .287, .022), (.075, .295, .005)]), (1, [(-.116, .148, .015), (-.08, .151, .018), (-.01, .158, .005)])))):
            touch(p, f"{c}-seat-touch-{j}", S, "grey2", [(w, u, -.024 * m, h, .008) for w, u, h in rows], views=(P_,), lift=.5)
        across(p, f"{c}-front-rail", B, "warm", [(-.196, .108, -.028 * m, .019, .0115, 4), (.02, .1105, -.028 * m, .0205, .012, 4), (.196, .1075, -.028 * m, .019, .0115, 4)])
        across(p, f"{c}-back-paper", B, "paper", [(-.176, .889, 0, .048, .006, 6), (.176, .889, 0, .048, .006, 6)], views=FP, solid=False, lift=-.3)
        if m > 0:
            across(p, f"{c}-back-board", B, "grey", [(-.181, .8885, 0, .0505, .0112, 5), (.02, .8905, 0, .0525, .0115, 5), (.181, .8875, 0, .0505, .0112, 5)], line=True)
            touch(p, f"{c}-back-touch", B, "grey2", [(-.04, .86, 0, .006, .017), (.06, .868, 0, .02, .018), (.135, .873, 0, .028, .018), (.155, .876, 0, .018, .017)], views=(F_,), lift=.5)
        else:
            across(p, f"{c}-back-new", B, "fresh", [(-.181, .917, 0, .0255, .0112, 5), (-.03, .9195, 0, .0265, .0115, 5), (.181, .9165, 0, .0255, .0112, 5)], line=True)
            across(p, f"{c}-back-old", B, "grey", [(-.18, .857, 0, .0185, .0108, 5), (.04, .8555, 0, .02, .011, 5), (.18, .8575, 0, .0185, .0108, 5)])
            touch(p, f"{c}-back-touch", B, "fresh2", [(.0, .908, 0, .005, .017), (.09, .91, 0, .014, .018), (.16, .912, 0, .013, .017)], views=(F_,), lift=.5)
        across(p, f"{c}-rear-rail", G, "grey", [(-.15, -.342, 0, .0185, .013, 4), (.0, -.3395, 0, .0195, .0135, 4), (.15, -.3425, 0, .0185, .013, 4)])
        legs(p, f"{c}-leg", G, "grey", .1562, .0146, [(-.454, .0085 * m, .007, .75), (-.436, .002 * m, .0155, 1), (-.18, -.002, .0165, 1), (.154, 0, .0158, 1)])
        legs(p, f"{c}-stile", B, "warm", .1878, .0148, [(-.004, -.0098 * m, .0075, .75), (.014, -.002 * m, .018, 1), (.3, .0025, .0195, 1), (.62, -.0025, .0188, 1), (.948, 0, .0188, 1)])
        flank(p, f"{c}-stile-touch", B, "warm2", .2025, .0085, [(.016, -.003, .009), (.09, -.007, .0122), (.21, -.0112, .004)])
        for side, s in SIDES: p.dot(f"{c}-bolt-{side}", B, (.3561, 0, s * .2065), .0152, "neutral-tint", ZN, .55, order(p, B, .356, 0, -.218, .9), views=ALL if side == "r" else FP)
        flank(p, f"{c}-rust", B, "rust", .2045, .0075, [(.225, .004, .0042), (.29, .001, .0112), (.333, .003, .0105)], lift=.7)
    pen(p, "grain-board", T, [(.455, -.0355, -.24), (.451, -.0355, -.1), (.456, -.0355, .06)], .0028, .8, (P_,))
    grounds(p, [(.07, .008), (.3, .018), (.58, .008), (.76, -.012), (.44, -.042), (.12, -.026)], [(-.33, 0), (0, .01), (.33, 0), (.48, -.022), (.07, -.05), (-.28, -.034)],
            [(.2, -.288), (.42, -.296), (.66, -.3), (.64, -.36), (.44, -.39), (.24, -.37)], [(.33, -.195), (.5, -.185), (.68, -.2), (.7, -.25), (.52, -.28), (.36, -.262)])


def s200(p):
    T, L, X = "table-top", "table-legs", "table-cross"
    v = -.0155
    bare(p, "table-paper", T, [(-.28, .22, v, .28, .01, 8), (.28, .22, v, .28, .01, 8)])
    across(p, "table-board", T, "grey", [(-.299, .22, v, .294, .0175, 6), (-.02, .2205, v, .3, .0185, 6), (.27, .218, v, .296, .0178, 6), (.301, .205, v, .27, .0165, 6)], line=True)
    across(p, "table-new", T, "fresh2", [(-.284, .163, v, .027, .026, 4), (-.08, .17, v, .034, .027, 4), (.12, .164, v, .031, .027, 4), (.284, .17, v, .026, .026, 4)], views=FP, lift=.6)
    touch(p, "under-touch", T, "grey2", [(-.16, .445, .003, .011, .014), (-.06, .43, .004, .038, .015), (.05, .4, .004, .066, .015), (.115, .392, .003, .058, .014)], views=(F_,), lift=.5)
    touch(p, "top-touch", T, "grey2", [(-.222, .026, -.035, .056, .014), (-.14, .014, -.036, .066, .015), (.0, -.018, -.036, .04, .015), (.12, -.04, -.035, .012, .014)], views=(P_,), lift=.5)
    across(p, "rail-c", L, "warm", [(-.25, .122, .035, .029, .018, 4), (.02, .126, .035, .031, .019, 4), (.25, .121, .035, .029, .018, 4)])
    legs(p, "leg-c", L, "warm", .264, .029, [(.012, .003, .02, .85), (.05, .001, .0265, 1), (.42, .004, .0285, 1), (.832, 0, .027, 1)], line=False)
    flank(p, "leg-c-touch", L, "warm2", .2925, .015, [(.02, -.002, .012), (.13, -.004, .0175), (.29, -.009, .006)])
    across(p, "dowel", X, "grey", [(-.195, .36, 0, .021, .021), (0, .3625, 0, .0225, .0225), (.195, .36, 0, .021, .021)])
    legs(p, "leg-d", X, "grey", .213, .027, [(-.438, -.003, .02, .85), (-.4, -.001, .0265, 1), (-.02, -.003, .028, 1), (.35, 0, .026, 1)], line=False)
    for side, s in SIDES: p.dot(f"table-rust-{side}", L, (.42, 0, s * .2935), .034, "burnt-sienna", ZN, .64, order(p, L, .42, 0, -.3, .9), views=(E_,) if side == "r" else (), squash=(.7, .5))
    for c, m in CHAIRS:
        B, G, S = f"{c}-back", f"{c}-legs", f"{c}-seat"
        bare(p, f"{c}-seat-paper", S, [(-.118, .135, -.006 * m, .165, .009, 8), (.118, .135, -.006 * m, .165, .009, 8)])
        across(p, f"{c}-seat-board", S, "grey", [(-.129, .134, -.006 * m, .1765, .0175, 6), (.01 * m, .137, -.006 * m, .181, .0182, 6), (.129, .1335, -.006 * m, .177, .0175, 6)], line=True)
        rows = [(-.062, .062, .052), (-.0, .046, .056), (.07, .02, .02)] if m > 0 else [(-.064, .212, .05), (.005, .228, .056), (.075, .256, .018)]
        touch(p, f"{c}-seat-touch", S, "grey2", [(w, u, -.025 * m, h, .014) for w, u, h in rows], views=(P_,), lift=.5)
        across(p, f"{c}-back-board", B, "grey", [(-.184, .888, 0, .052, .0165, 5), (.02 * m, .8915, 0, .0545, .0172, 5), (.184, .887, 0, .052, .0165, 5)], line=True)
        rows = [(-.03, .862, .012), (.07, .872, .028), (.146, .876, .026)] if m > 0 else [(-.152, .914, .022), (-.02, .92, .027), (.152, .915, .022)]
        touch(p, f"{c}-back-touch", B, "grey2" if m > 0 else "fresh2", [(w, u, 0, h, .026) for w, u, h in rows], views=FP, lift=.5)
        across(p, f"{c}-front-rail", B, "warm", [(-.185, .114, -.031 * m, .028, .0165, 4), (.01, .118, -.031 * m, .0305, .017, 4), (.185, .1135, -.031 * m, .028, .0165, 4)])
        legs(p, f"{c}-leg", G, "grey", .142, .0255, [(-.432, .002 * m, .0185, .85), (-.39, 0, .0245, 1), (-.1, -.002, .026, 1), (.142, 0, .0245, 1)], line=False)
        legs(p, f"{c}-stile", B, "warm", .187, .027, [(.012, -.003 * m, .02, .85), (.05, -.001 * m, .0262, 1), (.45, .003, .028, 1), (.938, 0, .0265, 1)], line=False)
        flank(p, f"{c}-stile-touch", B, "warm2", .2145, .015, [(.02, -.002, .012), (.13, -.004, .0172), (.29, -.009, .006)])
    grounds(p, [(.04, .008), (.3, .026), (.6, .008), (.82, -.037), (.44, -.092), (.1, -.062)], [(-.35, 0), (0, .018), (.36, 0), (.58, -.045), (.08, -.1), (-.3, -.07)],
            [(.2, -.29), (.44, -.3), (.7, -.3), (.68, -.4), (.42, -.44), (.22, -.4)], [(.34, -.18), (.52, -.17), (.72, -.19), (.74, -.26), (.52, -.285), (.36, -.26)])


def s500(p):
    T, L, X = "table-top", "table-legs", "table-cross"
    v = -.0175
    bare(p, "table-paper", T, [(-.27, .22, v, .27, .014, 6), (.27, .22, v, .27, .014, 6)])
    across(p, "table-board", T, "grey", [(-.298, .22, v, .288, .021, 5), (.03, .2215, v, .3, .0225, 5), (.3, .217, v, .284, .0205, 5)], line=True)
    across(p, "table-new", T, "fresh2", [(-.27, .15, v, .045, .036, 3), (.02, .162, v, .058, .038, 3), (.27, .152, v, .046, .036, 3)], views=FP, lift=.6)
    touch(p, "under-touch", T, "grey2", [(-.09, .43, .008, .026, .026), (.02, .4, .01, .07, .028), (.095, .39, .008, .05, .026)], views=(F_,), lift=.5)
    touch(p, "top-touch", T, "grey2", [(-.212, .02, -.043, .06, .026), (-.09, .0, -.045, .072, .028), (.08, -.03, -.043, .026, .026)], views=(P_,), lift=.5)
    legs(p, "leg-c", L, "warm", .247, .053, [(.028, 0, .036, .9), (.4, .004, .044, 1), (.825, 0, .04, 1)], line=False)
    legs(p, "leg-d", X, "grey", .222, .05, [(-.422, 0, .036, .9), (-.05, -.004, .043, 1), (.34, 0, .039, 1)], line=False)
    for c, m in CHAIRS:
        B, G, S = f"{c}-back", f"{c}-legs", f"{c}-seat"
        across(p, f"{c}-seat-board", S, "grey", [(-.13, .133, -.006 * m, .172, .023, 5), (.01, .137, -.006 * m, .18, .0245, 5), (.13, .1335, -.006 * m, .173, .023, 5)])
        touch(p, f"{c}-seat-touch", S, "grey2", [(-.056, .07 if m > 0 else .2, -.032 * m, .062, .026), (.012, .05 if m > 0 else .222, -.034 * m, .07, .028), (.09, .02 if m > 0 else .25, -.032 * m, .024, .026)], views=(P_,), lift=.5)
        across(p, f"{c}-back-board", B, "grey" if m > 0 else "fresh2", [(-.195, .892, 0, .064, .022, 5), (.01 * m, .897, 0, .069, .0235, 5), (.195, .891, 0, .064, .022, 5)])
        legs(p, f"{c}-leg", G, "grey", .132, .048, [(-.415, 0, .034, .9), (-.1, -.003, .04, 1), (.136, 0, .036, 1)], line=False)
        legs(p, f"{c}-stile", B, "warm", .152, .05, [(.028, 0, .035, .9), (.45, .004, .042, 1), (.925, 0, .038, 1)], line=False)
    grounds(p, [(0, .008), (.3, .043), (.64, .008), (.96, -.08), (.44, -.19), (.06, -.12)], [(-.4, 0), (0, .035), (.42, 0), (.72, -.09), (.1, -.2), (-.34, -.13)],
            [(.2, -.3), (.78, -.3), (.72, -.46), (.4, -.5), (.2, -.42)], [(.36, -.17), (.78, -.18), (.74, -.285), (.4, -.27)])


SHEETS = [
    (50, s50,
     [("Board by board: six table slats, five seat slats and two back slats per chair as pale neutral strokes with bare paper between them, a darker touch that crosses them as one loose shade, the main frames in pale sienna with a full sienna foot, the locking frames in grey, the fourth table slat and the top slat of chair B in fresh ochre, the broken corner with its sepia edge, bolts with rust runs, the ring of a flowerpot, moss on the foot rail.",
       "Brett für Brett: sechs Tischlatten, je Stuhl fünf Sitz- und zwei Lehnenlatten als helle neutrale Striche mit blankem Papier dazwischen, ein dunklerer Tupfer, der sie als ein lockerer Schatten quert, die Hauptrahmen in hellem Siena mit vollem Siena am Fuss, die einrastenden Rahmen in Grau, die vierte Tischlatte und die obere Latte von Stuhl B in frischem Ocker, die abgebrochene Ecke mit Sepiakante, Bolzen mit Rostfahnen, der Ring eines Blumentopfs, Moos an der Fussleiste."),
      ("Boards and legs at true size; the joints between the slats are opened from 6 to about 20 mm so that they stay bare paper.", "Bretter und Beine in wahrer Grösse; die Fugen zwischen den Latten sind von 6 auf etwa 20 mm geöffnet, damit sie blankes Papier bleiben."),
      ("The left legs are left out of the side view, which the right ones cover; the seat slats carry no pencil in the front view, where the open seat is seen edge-on; the cleat of the table lies under the leg in the side view, so that bolt and rust stay clear.", "Die linken Beine fehlen in der Seitenansicht, die die rechten verdecken; die Sitzlatten haben in der Vorderansicht keinen Bleistift, weil der offene Sitz dort von der Kante gesehen wird; die Einschubleiste des Tischs liegt in der Seitenansicht unter dem Bein, damit Bolzen und Rost klar bleiben."),
      ("Hinge bolts of the chairs, grooves of the seat pins.", "Scharnierbolzen der Stühle, Nuten der Sitzzapfen.")],
     [("Every board and leg a soft body on its own bone, second touches as thin lenses 3 to 5 mm proud of both faces of the table, of the seats, backs and legs, rust as a lens below each scissor bolt, the pot ring as one thin stroke.", "Jedes Brett und jedes Bein ein weicher Körper an seinem Knochen, zweite Tupfer als dünne Linsen, 3 bis 5 mm vor beiden Tischseiten, den Sitzen, Lehnen und Beinen, Rost als Linse unter jedem Scherenbolzen, der Topfring als ein dünner Strich."),
      ("Slats 15 to 17 mm thick, legs 20 by 35 mm, joints about 20 mm.", "Latten 15 bis 17 mm dick, Beine 20 auf 35 mm, Fugen etwa 20 mm."),
      ("Leg feet are rounded toes instead of level cuts; the rack is one block with its notch as a dark dot.", "Die Füsse sind gerundete Spitzen statt waagrechter Schnitte; die Rastleiste ist ein Block mit der Kerbe als dunklem Punkt."),
      ("Ground wash, paper under the slats.", "Bodenlavierung, Papier unter den Latten.")]),
    (100, s100,
     [("Fewer, wider strokes: the table as four boards with the broken corner and one fresh ochre board, each seat as three boards, the back of chair A as one board, that of chair B with its fresh upper half; frames without a line, bolts as dots with one rust run, the pot ring, moss.", "Weniger, breitere Striche: der Tisch als vier Bretter mit der abgebrochenen Ecke und einem frischen Ockerbrett, jeder Sitz als drei Bretter, die Lehne von Stuhl A als ein Brett, die von Stuhl B mit frischer oberer Hälfte; Rahmen in der Fläche, Bolzen als Punkte mit einer Rostfahne, Topfring, Moos."),
      ("Table boards 110 mm and seat boards 88 mm with 50 mm of paper between them; legs painted 30 mm wide instead of 20 mm.", "Tischbretter 110 mm und Sitzbretter 88 mm mit 50 mm Papier dazwischen; Beine 30 mm breit gemalt statt 20 mm."),
      ("Six slats become four, five become three; seat rails merge into the seat.", "Aus sechs Latten werden vier, aus fünf drei; die Sitzleisten gehen im Sitz auf."),
      ("Hinge bolts, seat pins, checks, all but one grain stroke.", "Scharnierbolzen, Sitzzapfen, Risse, alle Maserstriche bis auf einen.")],
     [("Boards 22 to 27 mm thick with lenses 8 mm proud, legs, rails and dowel as soft bars, bolts, rust, ring and moss as touches of their own.", "Bretter 22 bis 27 mm dick mit 8 mm vorstehenden Linsen, Beine, Leisten und Rundstab als weiche Stäbe, Bolzen, Rost, Ring und Moos als eigene Tupfer."),
      ("Legs 30 by 38 mm, rails 40 mm.", "Beine 30 auf 38 mm, Leisten 40 mm."),
      ("The seat is 40 mm narrower so that the wider legs pass it.", "Der Sitz ist 40 mm schmaler, damit die breiteren Beine an ihm vorbeigehen."),
      ("Ground wash, paper under the boards.", "Bodenlavierung, Papier unter den Brettern.")]),
    (200, s200,
     [("One wash per mass: table top, two seats and two backs in pencil, each with one loose dark touch; the fresh table board and the fresh slat of chair B as ochre strokes; frames as line-less strokes, warm and grey, so that each scissor reads as an X.", "Eine Lavierung je Masse: Tischplatte, zwei Sitze und zwei Lehnen mit Bleistift, jede mit einem lockeren dunklen Tupfer; das frische Tischbrett und die frische Latte von Stuhl B als Ockerstriche; die Rahmen als Striche ohne Linie, warm und grau, damit jede Schere als X lesbar ist."),
      ("Legs painted 55 mm wide, the ochre board 65 mm.", "Beine 55 mm breit gemalt, das Ockerbrett 65 mm."),
      ("Slats merge into one board; the broken corner is only a slanted end.", "Die Latten gehen in einem Brett auf; die abgebrochene Ecke ist nur noch ein schräges Ende."),
      ("Joints, bolts, ring, moss, rear rails, pencil strokes.", "Fugen, Bolzen, Ring, Moos, hintere Leisten, Bleistiftstriche.")],
     [("Table top, seats and backs as pillows with lenses 14 to 20 mm proud, the ochre board on both faces, legs, front rails and dowel as soft bars, one rust drop per table scissor.", "Tischplatte, Sitze und Lehnen als Kissen mit 14 bis 20 mm vorstehenden Linsen, das Ockerbrett auf beiden Seiten, Beine, vordere Leisten und Rundstab als weiche Stäbe, ein Rosttropfen je Tischschere."),
      ("Boards 35 mm, legs 55 mm.", "Bretter 35 mm, Beine 55 mm."),
      ("The legs of a pair overlap by a few mm at the side.", "Die Beine eines Paars überlappen seitlich um einige mm."),
      ("Ground wash, paper under the boards.", "Bodenlavierung, Papier unter den Brettern.")]),
    (500, s500,
     [("The sign of the set: the table top as the one shape in pencil with its ochre board and a dark drop, the crossed legs as broad pale strokes, two seats and two backs without a line, the back of chair B ochre.", "Das Zeichen des Sets: die Tischplatte als einzige Form in Bleistift mit Ockerbrett und dunklem Tropfen, die gekreuzten Beine als breite helle Striche, zwei Sitze und zwei Lehnen ohne Linie, die Lehne von Stuhl B ocker."),
      ("Legs painted 100 mm wide, back boards 135 mm high.", "Beine 100 mm breit gemalt, Lehnenbretter 135 mm hoch."),
      ("The whole back of chair B stands for its one fresh slat; the paired legs of a side nearly merge.", "Die ganze Lehne von Stuhl B steht für ihre eine frische Latte; die Beinpaare einer Seite gehen fast ineinander auf."),
      ("Rails, dowel, rust, broken corner, pencil strokes.", "Leisten, Rundstab, Rost, abgebrochene Ecke, Bleistiftstriche.")],
     [("Table top, two seats and two backs as pillows, the drops and the ochre board as lenses about 15 to 30 mm proud, twelve legs on their bones, open between them.", "Tischplatte, zwei Sitze und zwei Lehnen als Kissen, Tropfen und Ockerbrett als Linsen, etwa 15 bis 30 mm vorstehend, zwölf Beine an ihren Knochen, dazwischen offen."),
      ("Boards 45 mm, legs 100 by 85 mm.", "Bretter 45 mm, Beine 100 auf 85 mm."),
      ("Crossing legs share part of their width and pass through each other.", "Gekreuzte Beine teilen einen Teil ihrer Breite und gehen durcheinander."),
      ("Ground wash, paper under the board.", "Bodenlavierung, Papier unter dem Brett.")]),
]
only = [int(a) for a in sys.argv[1:]]
for scale, artist, drawn, modelled in SHEETS:
    if only and scale not in only: continue
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
