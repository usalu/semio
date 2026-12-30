"""🌀 Reclaimed wrought-iron balcony railing on its timber A-rest in aquarell at 1:50, 1:100, 1:200 and 1:500: every C-scroll one dark round stroke of the pointed brush without a line, fewer and bolder at every coarser scale, pale balusters between them, the worn handrail a pale band in pencil, the timber rest in ochre. Every number is placed by hand."""
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, text
from garden import Garden
from ra33_joinery import pool

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🧱️components/reclaimed-balcony-railing", "rest"
IP, HI, IC, SR, SB = "wrought-iron-painted", "handrail-iron", "wrought-iron-cut", "softwood-rest", "softwood-bearer"
INK = {"iron": (IP, "neutral-tint-pale", .85), "ink": (IP, "neutral-tint", .6), "core": (IP, "sepia", .5), "rust": (IP, "burnt-sienna", .65), "flake": (IP, "paper", .95),
       "hand": (HI, "neutral-tint-pale", .9), "worn": (HI, "shadow-blue", .75), "hand2": (HI, "neutral-tint", .6),
       "bare": (IC, "shadow-blue", .75), "lead": (IC, "neutral-tint", .55), "cut-rust": (IC, "burnt-sienna", .65),
       "wood": (SR, "yellow-ochre-pale", .9), "wood2": (SR, "yellow-ochre", .7), "bear": (SB, "burnt-sienna-pale", .85), "bear2": (SB, "burnt-sienna", .65), "bear3": (SB, "sepia", .5)}
NOTES = text("Reclaimed wrought-iron balcony railing leaning on its timber A-rest, painted wet: the C-scrolls and the rings of the frieze are dark neutral strokes of the pointed brush without a pencil line, the balusters, stiles and rails pale neutral strokes between them, the worn handrail a pale band in a swaying pencil contour with a cool blue crown, rust runs in sienna under the collars, the cut lugs bare blue; the rest stands in pale ochre with a full ochre touch low on the shadow side, the bearers in sienna. Drawn by hand for each scale on the rig of the realistic asset; no geometry is taken over.",
             "Gebrauchtes schmiedeeisernes Balkongeländer, an seinen hölzernen A-Bock gelehnt, nass gemalt: die C-Schnörkel und die Ringe des Frieses sind dunkle neutrale Striche des spitzen Pinsels ohne Bleistiftlinie, Stäbe, Pfosten und Gurte helle neutrale Striche dazwischen, der abgegriffene Handlauf ein helles Band in schwankender Bleistiftkontur mit kühl blauem Scheitel, Rostläufe in Siena unter den Bunden, die abgetrennten Laschen blank blau; der Bock steht in hellem Ocker mit einem vollen Ockertupfer unten auf der Schattenseite, die Lagerhölzer in Siena. Für jeden Massstab von Hand auf dem Rig des realistischen Assets gezeichnet; keine Geometrie ist übernommen.")
SWAY = (0.004, -0.003, 0.005, 0.0, -0.004, 0.002, -0.005, 0.003, 0.001, -0.002)
ZP = -0.245


def line(p, id, bone, ink, z, points, role="texture"):
    """🖌️ One brush line through world points (x, y, z, half width[, half depth])."""
    material, swatch, tone = INK[ink]
    p.tube(id, bone, [(*p.local(bone, q[:3]), q[3], q[-1]) for q in points], swatch, material, tone, z, role=role, tips=False)


def scroll(c, sg, yl, yu, off, radii, widths, step, i, depth=None):
    """🌀 One C-scroll: its back stands `off` beside the bay axis `c`, both ends curl away from it through one hand-chosen radius and brush width per point, `step` degrees apart."""
    b, d = SWAY[i % 10], SWAY[(i + 3) % 10]
    ex = c + sg * (off + radii[0])
    curl = lambda cy, up, lean: [(ex + lean + sg * r * math.cos(math.radians(180 - k * step)), cy + up * r * math.sin(math.radians(180 - k * step)), ZP, w, depth or w) for k, (r, w) in enumerate(zip(radii, widths))]
    return [*reversed(curl(yl + d, -1, b * .5)), (c + sg * off + b, (yl + yu) / 2 + 6 * d, ZP, widths[0], depth or widths[0]), *curl(yu - b, 1, d * .5)]


def loop(cx, cy, radii, w, start=0.0):
    """⭕ A freehand ring of the frieze: one hand-chosen radius per point."""
    points = [(cx + r * math.cos(math.radians(start + 360 * k / len(radii))), cy + r * math.sin(math.radians(start + 360 * k / len(radii))), ZP, w) for k, r in enumerate(radii)]
    return points + [points[0]]


def hide(p, view, *ids):
    """🙈 Takes bodies out of the one view in which an equal one covers them completely."""
    p.s.views[view] = [shape for shape in p.s.views[view] if shape["id"] not in ids]


def bearer(p, n, half, exponent, bow, z=2, half_x=None):
    """🪵 One bearer timber under the rest, a stroke of the flat brush along z."""
    material, swatch, tone = INK["bear"]
    p.tube(f"bearer-{n}", f"bearer-{n}", [(bow, half, -.45, half_x or half, half, exponent), (-bow, half + .002, -.02, half_x or half, half + .002, exponent), (bow, half, .45, half_x or half, half, exponent)], swatch, material, tone, z, tips=False)


def s200(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(.1, 0.0), (.9, .012), (1.7, 0.0), (2.3, .01), (2.42, -.04), (1.5, -.1), (.7, -.085), (.14, -.1)])
    s.ground(F_, "ground", ROOT, [(-.6, 0.0), (0.0, .012), (.62, 0.0), (.68, -.05), (.1, -.1), (-.56, -.08)])
    s.ground(P_, "ground", ROOT, [(.3, -.5), (1.2, -.52), (2.2, -.5), (2.5, -.3), (2.56, .1), (2.66, -.3), (2.5, -.62), (1.4, -.66), (.5, -.62)])
    for k, (n, x) in enumerate((("a", .4), ("b", 2.0))):
        w = SWAY[k + 2]
        bearer(p, n, .05, 5, w * .6)
        line(p, f"bearer-touch-{n}", f"bearer-{n}", "bear2", 2.1, [(x + .042, .03, -.44, .016, .02), (x + .044, .034, -.3, .02, .026), (x + .042, .03, -.12, .014, .018)])
        p.cloud(f"leg-near-{n}", "rest", "wood", 1, (x, .1, -.186, .045, .034, 5), (x + w, .62, -.093, .046, .035, 5), (x, 1.135, -.002, .044, .03, 5))
        p.cloud(f"leg-far-{n}", "rest", "wood", .9, (x, .1, .186, .045, .034, 5), (x - w, .62, .093, .046, .035, 5), (x, 1.13, .002, .044, .03, 5))
        p.cloud(f"leg-touch-{n}", "rest", "wood2", 1.1, (x + .03, .13, -.215, .008, .012), (x + .026, .25, -.196, .018, .022), (x + .027 + w, .45, -.16, .016, .02), (x + .032, .6, -.132, .006, .01))
    p.cloud("back-rail", "rest", "wood", .8, (1.2, .1, .232, .9, .016, 6), (1.204, .15, .223, .9, .016, 6), (1.2, .2, .214, .9, .016, 6))
    pool(p, {"bearer-touch-a", "bearer-touch-b", "leg-touch-a", "leg-touch-b", "back-rail"})
    hide(p, E_, "leg-far-a", "leg-far-b")
    p.cloud("bottom-rail", "panel", "iron", 4, (1.2, .1, ZP, 1.2, .03, 8), (1.204, .13, ZP, 1.2, .032, 8), (1.2, .16, ZP, 1.2, .03, 8))
    for name, x, w in (("l", .04, .003), ("r", 2.36, -.004)):
        p.cloud(f"stile-{name}", "infill", "iron", 4.1, (x, .16, ZP, .03, .03, 6), (x + w, .6, ZP, .031, .03, 6), (x, 1.04, ZP, .03, .03, 6))
    for k, x in enumerate((.51, .97, 1.43, 1.89)):
        p.cloud(f"baluster-{k}", "infill", "iron", 4.1, (x, .16, ZP, .025, .025), (x + SWAY[k], .6, ZP, .026, .025), (x, 1.04, ZP, .025, .025))
    p.cloud("handrail", "frieze", "hand", 6, (1.2, 1.04, ZP, 1.2, .034, 8), (1.197, 1.07, ZP, 1.2, .037, 8), (1.2, 1.1, ZP, 1.19, .034, 8))
    p.dab("worn", "frieze", "worn", 6.2, (1.3, 1.094, ZP), (.42, .012, .03))
    names = {"bottom-rail", "stile-l", "stile-r", "worn", "rust"}
    for k in range(10):
        p.dab(f"bead-{k}", "frieze", "ink", 5.2, (.165 + k * .23 + SWAY[k], .987 + SWAY[(k + 4) % 10] * .6, ZP), (.046 + SWAY[(k + 2) % 10], .046, .02))
        names.add(f"bead-{k}")
    for k, c in enumerate((.28, .74, 1.2, 1.66, 2.12)):
        for j, sg in enumerate((-1, 1)):
            i = 2 * k + j
            line(p, f"scroll-{i}", "infill", "ink", 5, scroll(c, sg, .272, .822, .032, (.07, .071, .069, .067, .063, .058, .052), (.03, .03, .031, .03, .03, .029, .03), 45, i))
        names.add(f"baluster-{k}")
    p.dab("rust", "panel", "rust", 6.3, (1.78, .135, ZP - .03), (.13, .03, .014))
    pool(p, names)
    hide(p, F_, *[f"scroll-{i}" for i in range(1, 10)], *[f"bead-{k}" for k in range(1, 10)], "baluster-1", "baluster-2", "baluster-3", "stile-r")


def s500(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.05, 0.0), (1.2, .03), (2.5, 0.0), (2.6, -.13), (1.3, -.2), (0.0, -.16)])
    s.ground(F_, "ground", ROOT, [(-.7, 0.0), (0.0, .03), (.75, 0.0), (.8, -.13), (.05, -.2), (-.66, -.15)])
    s.ground(P_, "ground", ROOT, [(.4, -.52), (2.3, -.5), (2.62, .0), (2.85, -.45), (2.4, -.8), (.7, -.76)])
    for k, (n, x) in enumerate((("a", .4), ("b", 2.0))):
        bearer(p, n, .05, 4, SWAY[k] * .8, half_x=.075)
        p.cloud(f"leg-near-{n}", "rest", "wood", 1, (x, .1, -.18, .075, .04, 4), (x + SWAY[k + 4], .6, -.095, .077, .04, 4), (x, 1.135, -.004, .072, .034, 4))
        p.cloud(f"leg-far-{n}", "rest", "wood", .9, (x, .1, .18, .075, .04, 4), (x, .6, .095, .077, .04, 4), (x, 1.13, .004, .072, .034, 4))
    p.cloud("leg-touch", "rest", "wood2", 1.1, (2.05, .14, -.225, .01, .014), (2.04, .3, -.2, .032, .03), (2.045, .5, -.162, .03, .028), (2.055, .66, -.13, .008, .012))
    p.cloud("bottom-rail", "panel", "iron", 4, (1.2, .1, ZP, 1.2, .038, 6), (1.206, .14, ZP, 1.2, .04, 6), (1.2, .18, ZP, 1.2, .038, 6))
    for name, x, w in (("l", .05, .004), ("r", 2.35, -.005)):
        p.cloud(f"stile-{name}", "infill", "iron", 4.1, (x, .18, ZP, .05, .038, 5), (x + w, .6, ZP, .052, .038, 5), (x, .95, ZP, .05, .038, 5))
    p.cloud("top-band", "frieze", "hand", 6, (1.2, .95, ZP, 1.2, .038, 6), (1.195, 1.03, ZP, 1.2, .04, 6), (1.2, 1.1, ZP, 1.19, .038, 6))
    for k, c in enumerate((.46, 1.2, 1.94)):
        for j, sg in enumerate((-1, 1)):
            i = 2 * k + j
            line(p, f"scroll-{i}", "infill", "ink", 5, scroll(c, sg, .36, .772, .06, (.11, .112, .109, .105, .099, .09), (.055, .055, .056, .055, .054, .055), 45, i + 5, .038))
    p.dab("drop", "panel", "rust", 6.3, (1.85, .15, ZP - .045), (.17, .045, .02))
    pool(p, {"bearer-a", "bearer-b", "leg-near-a", "leg-near-b", "leg-far-a", "leg-far-b", "leg-touch", "bottom-rail", "stile-l", "stile-r", "drop"})
    hide(p, E_, "leg-far-a", "leg-far-b")
    hide(p, F_, *[f"scroll-{i}" for i in range(1, 6)], "stile-r", "leg-near-b", "leg-far-b", "bearer-b")


def s100(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(.18, 0.0), (.8, .01), (1.5, 0.0), (2.22, .008), (2.3, -.03), (1.6, -.05), (.9, -.04), (.2, -.05)])
    s.ground(F_, "ground", ROOT, [(-.55, 0.0), (0.0, .01), (.56, 0.0), (.6, -.03), (.05, -.05), (-.52, -.04)])
    s.ground(P_, "ground", ROOT, [(.36, -.47), (1.2, -.48), (2.1, -.47), (2.3, -.3), (2.36, .2), (2.44, -.3), (2.3, -.56), (1.3, -.58), (.5, -.55)])
    for k, (n, x) in enumerate((("a", .4), ("b", 2.0))):
        w = SWAY[k + 6]
        bearer(p, n, .05, 6, w * .5)
        line(p, f"bearer-touch-{n}", f"bearer-{n}", "bear2", 2.1, [(x + .044, .025, -.445, .01, .016), (x + .046, .03, -.36, .014, .024), (x + .046, .032, -.2, .013, .022), (x + .044, .028, -.08, .008, .012)])
        p.cloud(f"leg-near-{n}", "rest", "wood", 1, (x, .1, -.189, .04, .031, 5), (x + w, .45, -.125, .041, .031, 5), (x - w * .5, .8, -.061, .0405, .031, 5), (x, 1.135, -.004, .04, .027, 5))
        p.cloud(f"leg-far-{n}", "rest", "wood", .9, (x, .1, .189, .04, .031, 5), (x - w, .45, .125, .041, .031, 5), (x, .8, .061, .0405, .031, 5), (x, 1.13, .004, .04, .027, 5))
        p.cloud(f"leg-touch-{n}", "rest", "wood2", 1.1, (x + .032, .13, -.21, .005, .008), (x + .027, .24, -.19, .015, .019), (x + .028 + w, .42, -.156, .014, .018), (x + .033, .58, -.126, .005, .008))
        p.cloud(f"tie-{n}", "rest", "wood", 1.2, ((.346, 2.054)[k], .45, 0, .013, .146, 8), ((.347, 2.053)[k], .5, .002, .013, .137, 8), ((.346, 2.054)[k], .55, 0, .013, .128, 8))
    p.dab("end-grain", "bearer-b", "bear3", 2.2, (2.005, .052, -.452), (.02, .018, .005))
    p.cloud("back-rail-upper", "rest", "wood", .8, (1.2, .883, .066, .9, .012, 8), (1.204, .93, .056, .9, .012, 8), (1.2, .98, .045, .9, .012, 8))
    p.cloud("back-rail-lower", "rest", "wood", .8, (1.2, .1, .232, .9, .012, 8), (1.197, .15, .222, .9, .012, 8), (1.2, .198, .211, .9, .012, 8))
    s.pencil(F_, "leg-grain-near", ROOT, [(-.172, .2), (-.12, .47), (-.074, .74)], 1.3)
    s.pencil(F_, "leg-grain-far", ROOT, [(.15, .3), (.112, .52), (.08, .7)], 1.3)
    s.pencil(P_, "bearer-grain", ROOT, [(.385, -.4), (.39, -.2), (.384, -.02)], 2.3)
    names = {"bearer-touch-a", "bearer-touch-b", "leg-touch-a", "leg-touch-b", "end-grain", "bottom-rail", "frieze-rail", "stile-l", "stile-r", "worn"}
    p.cloud("bottom-rail", "panel", "iron", 4, (1.2, .1, ZP, 1.17, .02, 8), (1.203, .115, ZP, 1.17, .021, 8), (1.2, .13, ZP, 1.17, .02, 8))
    p.cloud("frieze-rail", "frieze", "iron", 4, (1.2, .94, ZP, 1.17, .02, 8), (1.197, .954, ZP, 1.17, .021, 8), (1.2, .968, ZP, 1.17, .02, 8))
    for name, x, w in (("l", .04, .002), ("r", 2.36, -.003)):
        p.cloud(f"stile-{name}", "infill", "iron", 4.1, (x, .13, ZP, .015, .015, 6), (x + w, .6, ZP, .0155, .015, 6), (x, 1.07, ZP, .015, .015, 6))
    for k in range(9):
        x = .2744 + k * .2314
        p.cloud(f"baluster-{k}", "infill", "iron", 4.1, (x, .13, ZP, .015, .015), (x + SWAY[k] * .6, .55, ZP, .0155, .015), (x, .94, ZP, .015, .015))
        names.add(f"baluster-{k}")
    p.cloud("handrail", "frieze", "hand", 6, (1.2, 1.07, ZP, 1.17, .023, 6), (1.198, 1.086, ZP, 1.17, .025, 5), (1.2, 1.1, ZP, 1.165, .02, 4))
    p.dab("worn", "frieze", "worn", 6.2, (1.32, 1.096, ZP), (.36, .007, .02))
    s.pencil(E_, "moulding", "frieze", [(.3, 1.084), (.9, 1.087), (1.6, 1.083), (2.1, 1.086)], 6.4)
    for k in range(20):
        line(p, f"ring-{k}", "frieze", "ink", 5.2, loop(.1075 + k * .115, 1.019 + SWAY[k % 10] * .4, [(.04, .041, .039, .04, .041, .04, .039, .041)[(j + k) % 8] for j in range(8)], .013, 20 * k))
    for k in range(10):
        c = .1587 + k * .2314
        for j, sg in enumerate((-1, 1)):
            i = 2 * k + j
            line(p, f"scroll-{i}", "infill", "ink", 5, scroll(c, sg, .196, .866, .017, ((.034, .035, .034, .033, .031, .029, .026), (.0335, .0345, .0345, .0325, .031, .0285, .026))[j], (.015, .015, .0155, .015, .015, .0145, .015), 45, i + k))
        p.dab(f"collar-{k}", "infill", "core", 5.4, (c + SWAY[k] * .5, .53 + SWAY[(k + 5) % 10] * 2, ZP), (.03, .017, .017))
        names.add(f"collar-{k}")
    for k, (x, y) in enumerate(((.39, .465), (1.316, .47), (2.01, .46))):
        p.dab(f"rust-{k}", "infill", "rust", 5.5, (x, y, ZP - .014), (.012, .045, .006))
        names.add(f"rust-{k}")
    for k, (x, y) in enumerate(((.014, .114), (2.386, .114), (.014, 1.078), (2.386, 1.078))):
        p.dab(f"lug-{k}", "panel" if k < 2 else "frieze", "bare", 4.3, (x, y, ZP), (.016, .014, .02))
        names.add(f"lug-{k}")
    pool(p, names)
    hide(p, E_, "leg-far-a", "leg-far-b")
    hide(p, F_, *[f"scroll-{i}" for i in range(1, 20)], *[f"ring-{k}" for k in range(1, 20)], *[f"baluster-{k}" for k in range(1, 9)], *[f"collar-{k}" for k in range(1, 10)], "stile-r", "rust-1", "rust-2", "lug-1", "lug-3")


def s50(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(.2, 0.0), (.6, .006), (1.1, 0.0), (1.7, .007), (2.2, .001), (2.26, -.018), (1.8, -.03), (1.2, -.024), (.7, -.03), (.22, -.028)])
    s.ground(F_, "ground", ROOT, [(-.52, 0.0), (-.2, .006), (.2, 0.0), (.53, .004), (.56, -.018), (.1, -.03), (-.3, -.024), (-.5, -.028)])
    s.ground(P_, "ground", ROOT, [(.4, -.46), (1.0, -.465), (1.7, -.46), (2.1, -.462), (2.2, -.3), (2.24, .2), (2.3, -.3), (2.2, -.52), (1.6, -.53), (.9, -.52), (.5, -.525)])
    names = {"bottom-rail", "frieze-rail", "top-rail", "stile-l", "stile-r", "worn", "hand-shade", "back-touch"}
    for k, (n, x) in enumerate((("a", .4), ("b", 2.0))):
        w = SWAY[k + 1]
        bearer(p, n, .05, 8, w * .4)
        line(p, f"bearer-touch-{n}", f"bearer-{n}", "bear2", 2.1, [(x + .046, .02, -.447, .006, .012), (x + .047, .026, -.39, .01, .02), (x + .048, .03, -.28, .011, .024), (x + .047, .028, -.16, .01, .02), (x + .046, .022, -.07, .005, .01)])
        p.dab(f"end-grain-{n}", f"bearer-{n}", "bear3", 2.2, (x + .004 - w, .05 + w, -.452), (.017 + w, .015, .004))
        s.pencil(P_, f"bearer-grain-{n}", ROOT, [(x - .016, -.42), (x - .012, -.3), (x - .017, -.26)], 2.3)
        s.pencil(F_, f"bearer-grain-{n}", ROOT, [(-.4 + k * .42, .036 + w), (-.2 + k * .42, .04), (-.02 + k * .42, .034 - w)], 2.3)
        p.cloud(f"leg-near-{n}", "rest", "wood", 1, (x, .1, -.189, .04, .031, 6), (x + w, .45, -.125, .0405, .031, 6), (x - w * .6, .8, -.061, .04, .0315, 6), (x, 1.135, -.004, .04, .027, 6))
        p.cloud(f"leg-far-{n}", "rest", "wood", .9, (x, .1, .189, .04, .031, 6), (x - w, .45, .125, .0405, .031, 6), (x + w * .6, .8, .061, .04, .0315, 6), (x, 1.13, .004, .04, .027, 6))
        p.cloud(f"leg-touch-{n}", "rest", "wood2", 1.1, (x + .034, .125, -.207, .004, .008), (x + .03, .22, -.19, .012, .016), (x + .031 + w, .36 + k * .1, -.163 + k * .018, .011, .015), (x + .034, .52 + k * .14, -.134 + k * .026, .004, .008))
        p.cloud(f"tie-{n}", "rest", "wood", 1.2, ((.348, 2.052)[k], .45, 0, .012, .146, 10), ((.349, 2.051)[k], .5, .002, .012, .137, 10), ((.348, 2.052)[k], .55, 0, .012, .128, 10))
        names |= {f"bearer-touch-{n}", f"end-grain-{n}", f"leg-touch-{n}"}
    p.cloud("back-rail-upper", "rest", "wood", .8, (1.2, .883, .066, .9, .012, 10), (1.203, .93, .056, .9, .012, 10), (1.2, .98, .045, .9, .012, 10))
    p.cloud("back-rail-lower", "rest", "wood", .8, (1.2, .1, .232, .9, .012, 10), (1.198, .15, .222, .9, .012, 10), (1.2, .198, .211, .9, .012, 10))
    p.cloud("back-touch", "rest", "wood2", .85, (1.75, .11, .247, .2, .004), (1.72, .135, .242, .3, .005), (1.76, .16, .236, .16, .004))
    s.pencil(F_, "leg-grain-near", ROOT, [(-.176, .18), (-.14, .36), (-.108, .56), (-.07, .76)], 1.3)
    s.pencil(F_, "leg-grain-far", ROOT, [(.158, .26), (.13, .42), (.096, .62)], 1.3)
    s.pencil(F_, "tie-grain", ROOT, [(-.1, .5), (0.0, .504), (.09, .498)], 1.3)
    s.pencil(P_, "back-rail-grain", ROOT, [(.5, .224), (.9, .227), (1.3, .223)], 1.3)
    p.add(board.stroke("leg-check", "rest", SR, "graphite", (.358, .3, -.19), (.36, .62, -.125), .003, .003, role="detail", tone=.35), board.stroke("leg-check-b", "rest", SR, "graphite", (2.042, .5, .15), (2.04, .8, .092), .003, .003, role="detail", tone=.35))
    p.cloud("bottom-rail", "panel", "iron", 4, (1.2, .1, ZP, 1.17, .02, 10), (1.203, .108, ZP, 1.17, .0205, 10), (1.2, .116, ZP, 1.17, .02, 10))
    p.cloud("frieze-rail", "frieze", "iron", 4, (1.2, .945, ZP, 1.17, .02, 10), (1.198, .953, ZP, 1.17, .0205, 10), (1.2, .961, ZP, 1.17, .02, 10))
    p.cloud("top-rail", "frieze", "iron", 4, (1.2, 1.066, ZP, 1.17, .02, 10), (1.2, 1.073, ZP, 1.17, .0205, 10), (1.2, 1.08, ZP, 1.17, .02, 10))
    for name, x, w in (("l", .04, .002), ("r", 2.36, -.002)):
        p.cloud(f"stile-{name}", "infill", "iron", 4.1, (x, .116, ZP, .01, .01, 6), (x + w, .4, ZP, .0105, .01, 6), (x - w, .75, ZP, .01, .0105, 6), (x, 1.066, ZP, .01, .01, 6))
    for k, (x, y) in enumerate(((.04, .62), (2.361, .37), (.041, .3))):
        p.dab(f"flake-{k}", "infill", "flake", 4.3, (x, y, ZP - .009), (.008, .03 - k * .006, .004))
        p.dab(f"flake-rust-{k}", "infill", "rust", 4.4, (x + .002, y - .012, ZP - .012), (.005, .009, .003))
        names |= {f"flake-{k}", f"flake-rust-{k}"}
    for k in range(9):
        x = .2744 + k * .2314
        p.cloud(f"baluster-{k}", "infill", "iron", 4.1, (x, .116, ZP, .0075, .0075), (x + SWAY[k] * .5, .4, ZP, .0078, .0075), (x - SWAY[k] * .4, .7, ZP, .0075, .0075), (x, .945, ZP, .0075, .0075))
        names.add(f"baluster-{k}")
        for part, y in (("upper", .88), ("lower", .18)):
            p.dab(f"collar-{part}-{k}", "infill", "core", 5.4, (x + SWAY[(k + 2) % 10] * .3, y + SWAY[(k + 6) % 10], ZP), (.021, .011, .013))
            names.add(f"collar-{part}-{k}")
    p.cloud("handrail", "frieze", "hand", 6, (1.2, 1.08, ZP, 1.17, .022, 6), (1.198, 1.09, ZP, 1.17, .025, 4), (1.2, 1.1, ZP, 1.166, .017, 3))
    p.dab("worn", "frieze", "worn", 6.2, (1.3, 1.098, ZP), (.34, .004, .014))
    p.dab("hand-shade", "frieze", "hand2", 6.2, (1.98, 1.084, ZP - .021), (.3, .005, .006))
    s.pencil(E_, "moulding", "frieze", [(.14, 1.088), (.7, 1.09), (1.3, 1.087), (1.9, 1.09), (2.28, 1.088)], 6.4)
    s.pencil(E_, "wear-0", "frieze", [(1.05, 1.096), (1.2, 1.098), (1.34, 1.095)], 6.4)
    s.pencil(E_, "wear-1", "frieze", [(1.46, 1.094), (1.56, 1.097), (1.64, 1.094)], 6.4)
    for k in range(20):
        line(p, f"ring-{k}", "frieze", "ink", 5.2, loop(.1075 + k * .115, 1.0135 + SWAY[k % 10] * .3, [(.049, .05, .0485, .05, .051, .049, .05, .0485, .05, .0495, .051, .049)[(j + 5 * k) % 12] for j in range(12)], .0062, 17 * k))
    A = (.05, .0478, .0455, .043, .0408, .0385, .036, .0338, .0315, .029, .0268, .0245, .0222)
    B = (.0495, .0478, .046, .0435, .041, .0383, .036, .034, .0313, .029, .0265, .0245, .0225)
    W = (.0078, .0078, .0077, .0076, .0076, .0075, .0074, .0074, .0073, .0072, .0074, .0078, .0085)
    for k in range(10):
        c = .1587 + k * .2314
        for j, sg in enumerate((-1, 1)):
            i = 2 * k + j
            line(p, f"scroll-{i}", "infill", "ink", 5, scroll(c, sg, .18, .88, .009, (A, B)[(k + j) % 2], W, 30, i, .008))
        p.dab(f"collar-centre-{k}", "infill", "core", 5.4, (c + SWAY[k] * .3, .53 + SWAY[(k + 5) % 10] * 3, ZP), (.014, .011, .013))
        names.add(f"collar-centre-{k}")
    for k, (x, y, h) in enumerate(((.276, .125, .04), (.74, .81, .05), (1.2, .46, .06), (1.433, .13, .03), (1.895, .82, .045), (2.126, .455, .05))):
        p.dab(f"rust-{k}", "infill", "rust", 5.5, (x, y, ZP - .011), (.006, h, .004))
        names.add(f"rust-{k}")
    for k, (x, y) in enumerate(((.014, .108), (2.386, .108), (.014, 1.073), (2.386, 1.073))):
        p.dab(f"lug-{k}", "panel" if k < 2 else "frieze", "bare", 4.3, (x, y, ZP), (.016, .008, .02))
        names.add(f"lug-{k}")
    for k, x in enumerate((.02, 2.382)):
        p.dab(f"lead-{k}", "panel", "lead", 4.4, (x, .113, ZP), (.01, .009, .024))
        names.add(f"lead-{k}")
    p.dab("lug-rust", "frieze", "cut-rust", 4.5, (2.39, 1.064, ZP - .01), (.006, .012, .006))
    names.add("lug-rust")
    pool(p, names)
    hide(p, E_, "leg-far-a", "leg-far-b")
    hide(p, F_, *[f"scroll-{i}" for i in range(1, 20)], *[f"ring-{k}" for k in range(1, 20)], *[f"baluster-{k}" for k in range(1, 9)], *[f"collar-{part}-{k}" for part in ("upper", "lower", "centre") for k in range(1, 10)], "stile-r", *[f"rust-{k}" for k in range(1, 6)], "lug-1", "lug-3", "lead-1", "flake-1", "flake-rust-1")


SHEETS = [
    (50, s50,
     [("The railing as it leans in the yard, painted wet: twenty C-scrolls, each one dark neutral stroke of the pointed brush that curls in at both ends and swells where the brush is lifted, twenty rings in the frieze, pale balusters, stiles and rails between them without a pencil line; the worn handrail is a pale band in pencil with a cool blue crown, sepia collars sit where the curls meet the balusters and where two backs meet, sienna rust runs under six of them; the rest stands in pale ochre with a full ochre touch low on the right, the bearers in sienna with a sepia core in the end grain.",
       "Das Geländer, wie es im Hof lehnt, nass gemalt: zwanzig C-Schnörkel, jeder ein dunkler neutraler Strich des spitzen Pinsels, der sich an beiden Enden einrollt und dort anschwillt, wo der Pinsel abhebt, zwanzig Ringe im Fries, helle Stäbe, Pfosten und Gurte dazwischen ohne Bleistiftlinie; der abgegriffene Handlauf ist ein helles Band in Bleistift mit kühl blauem Scheitel, Bunde in Sepia sitzen, wo die Schnecken die Stäbe treffen und wo zwei Rücken sich berühren, unter sechs davon laufen Rostfahnen in Siena; der Bock steht in hellem Ocker mit einem vollen Ockertupfer unten rechts, die Lagerhölzer in Siena mit einem Sepiakern im Hirnholz."),
      ("Envelope 2.40 x 0.90 x 1.135 m. Scrolls are painted 15 mm wide instead of 8 mm and 0.76 m high instead of 0.70 m, with one turn at 28 mm pitch instead of 1.25 turns; balusters 15 mm instead of 14 mm, rings 12 mm instead of 10 mm, rails 16 mm instead of 8 and 10 mm.",
       "Hülle 2,40 x 0,90 x 1,135 m. Die Schnörkel sind 15 mm breit gemalt statt 8 mm und 0,76 m hoch statt 0,70 m, mit einer Windung bei 28 mm Steigung statt 1,25 Windungen; Stäbe 15 mm statt 14 mm, Ringe 12 mm statt 10 mm, Gurte 16 mm statt 8 und 10 mm."),
      ("Each scroll is one stroke through 27 points; the collars are round sepia touches; the lug stubs are four bare blue touches, the lead two neutral dots; the moulding of the handrail is one pencil line with two wear strokes.",
       "Jeder Schnörkel ist ein Strich durch 27 Punkte; die Bunde sind runde Sepiatupfer; die Laschenstummel sind vier blanke blaue Tupfer, das Blei zwei neutrale Punkte; das Profil des Handlaufs ist eine Bleistiftlinie mit zwei Abriebstrichen."),
      ("Rivet heads, the oblique cut of the lugs, and in the end view every scroll, ring and baluster behind the first.",
       "Nietköpfe, der schräge Schnitt der Laschen und in der Stirnansicht jeder Schnörkel, Ring und Stab hinter dem ersten.")],
     [("One hundred and twenty-three bodies: every scroll a round rod curled through its points, every ring a closed rod, soft balusters, stiles and rails, a pillow handrail; collars, rust runs, flakes, the blue crown and the ochre and sienna touches are bodies of their own.",
       "Hundertdreiundzwanzig Körper: jeder Schnörkel ein runder, durch seine Punkte gerollter Stab, jeder Ring ein geschlossener Stab, weiche Stäbe, Pfosten und Gurte, ein Kissen als Handlauf; Bunde, Rostfahnen, Abplatzer, der blaue Scheitel und die Tupfer in Ocker und Siena sind eigene Körper."),
      ("As the 1:50 drawing; scrolls 15 x 16 mm, second-touch bodies stand 4 to 10 mm proud, the two checks of the legs are graphite strokes of 6 mm.",
       "Wie die Zeichnung 1:50; Schnörkel 15 x 16 mm, die Körper der zweiten Lavierung stehen 4 bis 10 mm vor, die zwei Risse der Beine sind Graphitstriche von 6 mm."),
      ("The flat iron of the scrolls is a round rod; legs are sheared pillows that meet at the apex.",
       "Das Flacheisen der Schnörkel ist ein runder Stab; die Beine sind gescherte Kissen, die sich am First treffen."),
      ("Open pencil strokes and the ground wash (paint on the paper).", "Offene Bleistiftstriche und die Bodenlavierung (Farbe auf dem Papier).")]),
    (100, s100,
     [("Half the size, a bigger brush: still twenty scrolls, but each curl is now a hook of three quarters of a turn, twice as broad; twenty rings as closed strokes, ten sepia collars where the backs meet, pale balusters; the handrail keeps its pencil and its blue crown, three rust runs and four bare lugs remain.",
       "Halbe Grösse, grösserer Pinsel: noch immer zwanzig Schnörkel, aber jede Schnecke ist jetzt ein Haken von drei Vierteln einer Windung, doppelt so breit; zwanzig Ringe als geschlossene Striche, zehn Sepiabunde, wo die Rücken sich treffen, helle Stäbe; der Handlauf behält Bleistift und blauen Scheitel, drei Rostfahnen und vier blanke Laschen bleiben."),
      ("Envelope 2.40 x 0.90 x 1.135 m. Scrolls, balusters and stiles are painted 30 mm wide (0.3 mm on paper), rings 26 mm, the rails 30 mm; handrail and top rail are one band of 30 mm.",
       "Hülle 2,40 x 0,90 x 1,135 m. Schnörkel, Stäbe und Pfosten sind 30 mm breit gemalt (0,3 mm auf dem Papier), Ringe 26 mm, die Gurte 30 mm; Handlauf und Obergurt sind ein Band von 30 mm."),
      ("The volutes are hooks through seven points; the collars at the balusters go into the hooks; three pencil strokes stand for the grain, one for the moulding.",
       "Die Schnecken sind Haken durch sieben Punkte; die Bunde an den Stäben gehen in den Haken auf; drei Bleistiftstriche stehen für die Maserung, einer für das Profil."),
      ("Lead remnants, paint flakes, the dark underside of the handrail, the end grain of bearer A, the touch on the back rail.",
       "Bleireste, Farbabplatzer, die dunkle Unterseite des Handlaufs, das Hirnholz von Lagerholz A, der Tupfer auf der Rückenlatte.")],
     [("Eighty-seven soft bodies: twenty hooked rods, twenty closed rings, nine balusters, pillow rails and handrail, the rest of two sheared leg pairs with ties and back rails; collars, rust, lugs and the ochre and sienna touches are bodies of their own.",
       "Siebenundachtzig weiche Körper: zwanzig Hakenstäbe, zwanzig geschlossene Ringe, neun Stäbe, Kissen als Gurte und Handlauf, der Bock aus zwei gescherten Beinpaaren mit Zangen und Rückenlatten; Bunde, Rost, Laschen und die Tupfer in Ocker und Siena sind eigene Körper."),
      ("As the 1:100 drawing; scrolls 30 mm round, second-touch bodies stand 8 to 14 mm proud.",
       "Wie die Zeichnung 1:100; Schnörkel 30 mm rund, die Körper der zweiten Lavierung stehen 8 bis 14 mm vor."),
      ("Handrail and top rail are one pillow; the lugs are four small ellipsoids.", "Handlauf und Obergurt sind ein Kissen; die Laschen sind vier kleine Ellipsoide."),
      ("Open pencil strokes and the ground wash (paint on the paper).", "Offene Bleistiftstriche und die Bodenlavierung (Farbe auf dem Papier).")]),
    (200, s200,
     [("Ten scrolls instead of twenty, each a bold round stroke of 60 mm with a hooked curl at both ends, two back to back in five wide bays between four pale balusters; the ring frieze is a row of ten dark beads under the pale pencilled handrail with its blue crown; one sienna bloom on the bottom rail, the rest two ochre legs on sienna bearers.",
       "Zehn Schnörkel statt zwanzig, jeder ein kräftiger runder Strich von 60 mm mit einem Haken an beiden Enden, je zwei Rücken an Rücken in fünf breiten Feldern zwischen vier hellen Stäben; der Ringfries ist eine Reihe von zehn dunklen Perlen unter dem hellen Handlauf in Bleistift mit blauem Scheitel; eine Sienablüte am Untergurt, der Bock zwei Ockerbeine auf Lagerhölzern in Siena."),
      ("Envelope 2.40 x 0.90 x 1.135 m. Scrolls and stiles are painted 60 mm wide (0.3 mm on paper), balusters 50 mm, the bays 460 mm instead of 231 mm, handrail and bottom rail 60 mm, the beads 90 mm.",
       "Hülle 2,40 x 0,90 x 1,135 m. Schnörkel und Pfosten sind 60 mm breit gemalt (0,3 mm auf dem Papier), Stäbe 50 mm, die Felder 460 mm statt 231 mm, Handlauf und Untergurt 60 mm, die Perlen 90 mm."),
      ("Ten bays become five, twenty rings ten beads; frieze rail, top rail and handrail are one band; the rails run to the ends and take the lugs in; the two back rails are one pale board.",
       "Aus zehn Feldern werden fünf, aus zwanzig Ringen zehn Perlen; Friesgurt, Obergurt und Handlauf sind ein Band; die Gurte laufen bis an die Enden und nehmen die Laschen auf; die zwei Rückenlatten sind ein helles Brett."),
      ("Collars, lugs, lead, flakes, ties, the upper back rail, every pencil detail.", "Bunde, Laschen, Blei, Abplatzer, Zangen, die obere Rückenlatte, jedes Bleistiftdetail.")],
     [("Forty-one soft bodies: ten hooked rods of 60 mm, ten beads, four balusters, two stiles, pillow rails, two sheared leg pairs on two bearers; rust bloom, blue crown and the ochre and sienna touches are bodies of their own.",
       "Einundvierzig weiche Körper: zehn Hakenstäbe von 60 mm, zehn Perlen, vier Stäbe, zwei Pfosten, Kissen als Gurte, zwei gescherte Beinpaare auf zwei Lagerhölzern; Rostblüte, blauer Scheitel und die Tupfer in Ocker und Siena sind eigene Körper."),
      ("As the 1:200 drawing; the panel is 60 to 74 mm thick, second-touch bodies stand 15 to 30 mm proud.", "Wie die Zeichnung 1:200; das Feld ist 60 bis 74 mm dick, die Körper der zweiten Lavierung stehen 15 bis 30 mm vor."),
      ("The beads are flat ellipsoids without a hole.", "Die Perlen sind flache Ellipsoide ohne Loch."),
      ("The ground wash (paint on the paper).", "Die Bodenlavierung (Farbe auf dem Papier).")]),
    (500, s500,
     [("The sign of the railing, five millimetres long on the paper: six fat C-strokes, two back to back in three bays, between a pale pencilled top band and a pale bottom rail, on two ochre trestles without a line; one sienna drop low on the right, on a blue dash.",
       "Das Zeichen des Geländers, fünf Millimeter lang auf dem Papier: sechs fette C-Striche, je zwei Rücken an Rücken in drei Feldern, zwischen einem hellen Oberband in Bleistift und einem hellen Untergurt, auf zwei Ockerböcken ohne Linie; ein Sienatropfen unten rechts, auf einem blauen Strich."),
      ("Envelope 2.40 x 0.90 x 1.135 m. Scrolls are painted 110 mm wide in bays of 740 mm, the top band 150 mm, stiles 100 mm, the bottom rail 80 mm, legs and bearers 150 mm.",
       "Hülle 2,40 x 0,90 x 1,135 m. Die Schnörkel sind 110 mm breit gemalt in Feldern von 740 mm, das Oberband 150 mm, Pfosten 100 mm, der Untergurt 80 mm, Beine und Lagerhölzer 150 mm."),
      ("Only the top band carries the pencil; handrail, frieze and rings are that one band; the scrolls stay as the sign of the object although the realistic drawing drops them here; the balusters go into the backs of the scrolls.",
       "Nur das Oberband trägt den Bleistift; Handlauf, Fries und Ringe sind dieses eine Band; die Schnörkel bleiben als Zeichen des Objekts, obwohl die realistische Zeichnung sie hier weglässt; die Stäbe gehen in den Rücken der Schnörkel auf."),
      ("Balusters, rings, collars, lugs, back rails, ties, the blue crown.", "Stäbe, Ringe, Bunde, Laschen, Rückenlatten, Zangen, der blaue Scheitel.")],
     [("Eighteen soft bodies: six fat hooked rods, top band, bottom rail and two stiles, two sheared leg pairs on two bearers, one ochre lens on the right leg and one sienna drop on the bottom rail.",
       "Achtzehn weiche Körper: sechs fette Hakenstäbe, Oberband, Untergurt und zwei Pfosten, zwei gescherte Beinpaare auf zwei Lagerhölzern, eine Ockerlinse am rechten Bein und ein Sienatropfen am Untergurt."),
      ("As the 1:500 drawing; the panel is 76 mm thick, the drop stands 27 mm proud, the lens 30 mm.", "Wie die Zeichnung 1:500; das Feld ist 76 mm dick, der Tropfen steht 27 mm vor, die Linse 30 mm."),
      ("Legs are three sections each, the scrolls rods through thirteen points.", "Die Beine sind je drei Schnitte, die Schnörkel Stäbe durch dreizehn Punkte."),
      ("The ground dash (paint on the paper).", "Der Bodenstrich (Farbe auf dem Papier).")]),
]
only = [int(a) for a in sys.argv[1:]]
for scale, artist, drawn, modelled in SHEETS:
    if only and scale not in only: continue
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
