"""🌀 Used swirl diffusers in a mesh box in aquarell at 1:50, 1:100, 1:200 and 1:500: white faces reserved as bare paper behind a loose pencil mesh, each with a dark sun of blades, the galvanised box a pale ultramarine line with neutral pools low on the right, rust on the pressed feet, a dark torn duct end over the edge. Every number is placed by hand."""
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, FLAT, text, ring, slab, soft, cut, lathe
from garden import Garden
from ra33_joinery import pool

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🧱️components/used-swirl-diffuser-crate", "floor"
GS, PC, BP, SW, AF = "galvanised-steel", "powder-coated-steel", "black-polystyrene", "softwood", "aluminium-flex"
D1, HR, HF, GRID, DUCT = "diffuser-1", "hangers-rear", "hangers-front", "ceiling-grid", "duct-collar"
INK = {"steel": (GS, "ultramarine-pale", .88), "steel2": (GS, "neutral-tint", .65), "bloom": (GS, "paper", .95), "rust": (GS, "burnt-sienna", .65), "wire": (GS, "graphite", .35),
       "face": (PC, "paper", .95), "face2": (PC, "neutral-tint-pale", .75), "face3": (PC, "shadow-blue", .7),
       "blade": (BP, "neutral-tint", .55), "blade2": (BP, "sepia", .5),
       "board": (SW, "yellow-ochre-pale", .9), "board2": (SW, "yellow-ochre", .7),
       "flex": (AF, "neutral-tint", .6), "flex2": (AF, "sepia", .5)}
NOTES = text("Ten used swirl diffusers in a galvanised mesh box, painted wet: the powder-coated faces are bare paper with a cool grey turn-away, their black blades one sun of neutral tint each with a sepia pool low on the right, the box is a pale ultramarine wash inside a swaying pencil line, the mesh a handful of loose pencil strokes, the plenum boxes pale ultramarine lids with a dark round throat. The missing blade, the torn duct end over the box edge, the rust on the feet, the dust round the blades and the ghost of the label stay as touches of the brush.", "Zehn gebrauchte Drallauslässe in einer verzinkten Gitterbox, nass gemalt: die pulverbeschichteten Frontplatten sind blankes Papier mit einer kühlen grauen Schattenseite, ihre schwarzen Lamellen je eine Sonne aus Neutraltinte mit einem Sepiasee unten rechts, die Box ist eine helle Ultramarin-Lavierung in einer schwankenden Bleistiftlinie, das Gitter eine Handvoll lockerer Bleistiftstriche, die Anschlusskästen helle Ultramarin-Deckel mit dunklem rundem Hals. Die fehlende Lamelle, das zerrissene Rohrende über der Boxkante, der Rost an den Füßen, der Staub um die Lamellen und der Geist des Etiketts bleiben als Pinseltupfer.")


def swap(points):
    """🔁 A drawn outline with its two axes exchanged (plan x, z to z, x; front z, y to y, z)."""
    return [(q[1], q[0], *q[2:]) for q in points]


def flowed(points, steps=3):
    """🌊 The placed points of an outline with soft steps between them; a point marked `K` stays a corner."""
    n, out = len(points), []
    for i in range(n):
        a, b = points[i], points[(i + 1) % n]
        before = a if len(a) > 2 else points[i - 1]
        after = b if len(b) > 2 else points[(i + 2) % n]
        ease = math.hypot(b[0] - a[0], b[1] - a[1])
        for k in range(steps):
            t = k / steps
            h = (2 * t ** 3 - 3 * t * t + 1, t ** 3 - 2 * t * t + t, 3 * t * t - 2 * t ** 3, t ** 3 - t * t)
            ga, gb = (math.hypot(q[0] - p[0], q[1] - p[1]) or 1 for p, q in ((before, b), (a, after)))
            out.append(tuple(h[0] * a[j] + h[1] * ease * (b[j] - before[j]) / ga + h[2] * b[j] + h[3] * ease * (after[j] - a[j]) / gb for j in (0, 1)))
    return out


def isles(s, view, id, bone, rings, ink, z, role="texture", curve=True):
    """💧 Several separate touches of one brush load as one wash."""
    s.wash(view, id, bone, rings[0], INK[ink][1], INK[ink][2], z, role=role, holes=rings[1:], curve=curve)


def press(p, id, bone, ink, plane, outline, lo, hi, role="texture", holes=None, smooth=True):
    """🌘 A thin body cut from a hand-drawn world outline (xy: x, y through z; zx: z, x through y; yz: y, z through x) between two world depths."""
    o = p.s.bones[bone]["frame"]["o"]
    a, b, c = {"xy": (0, 1, 2), "zx": (2, 0, 1), "yz": (1, 2, 0)}[plane]
    laid = lambda path: [(q[0] - o[a], q[1] - o[b]) for q in (flowed(path) if smooth else path)]
    p.add(cut(id, bone, INK[ink][0], INK[ink][1], laid(outline), plane, lo - o[c], hi - o[c], role=role, tone=INK[ink][2], holes=[laid(h) for h in holes] if holes else None))


def box(p, id, bone, ink, size, at, role="body", round=.004):
    """🧱 A softened box at a world point."""
    p.add(slab(id, bone, INK[ink][0], INK[ink][1], size, p.local(bone, at), role=role, tone=INK[ink][2], round=round))


def rise(p, id, bone, ink, *rings, role="body"):
    """🏺 A soft body rising through hand-placed world rings (x, y, z, half x, half z[, exponent])."""
    p.add(soft(id, bone, INK[ink][0], INK[ink][1], [(*p.local(bone, q[:3]), *q[3:]) for q in rings], rot=FLAT, role=role, tone=INK[ink][2]))


def pipe(p, id, bone, ink, x, z, y0, y1, outer, inner, role="body"):
    """⭕ An open upright tube at a world place."""
    p.add(lathe(id, bone, INK[ink][0], INK[ink][1], [[0, inner], [0, outer], [.5 * (y1 - y0), outer * 1.01], [y1 - y0, outer], [y1 - y0, inner], [0, inner]], [0, 1, 0], p.local(bone, (x, y0, z)), role=role, tone=INK[ink][2]))


def sun(cx, cy, count, root, foot, tip, reach, lean, gone=()):
    """☀️ The blades of one diffuser as one star: feet of half width `foot` on the radius `root`, tips of half width `tip` at the hand-chosen radii `reach`, each turned by the hand-chosen degrees `lean`; the blades in `gone` are missing."""
    out = []
    for i in range(count):
        a, r = math.radians(360 / count * i + lean[i % len(lean)]), reach[i % len(reach)]
        for q, w in ((root, -foot),) + (((r, -tip), (r, tip)) if i not in gone else ()) + ((root, foot),):
            out.append((cx + q * math.cos(a) - w * math.sin(a), cy + q * math.sin(a) + w * math.cos(a)))
    return out


def wedge(cx, cy, turn, near, far, foot, tip):
    """🔪 The pooled core of one blade: from radius `near` to `far` at `turn` degrees, half widths `foot` and `tip`."""
    c, d = math.cos(math.radians(turn)), math.sin(math.radians(turn))
    return [(cx + q * c - w * d, cy + q * d + w * c) for q, w in ((near, -foot), (far, -tip), (far, tip), (near, foot))]


def lattice(p, id, plane, uprights, levels, wire, lo, hi):
    """🕸️ One wall of mesh as one thin body: the hand-swayed wires (uprights: across at the foot and at the head; levels: height at both ends), everything between them open."""
    (a0, a1), (b0, b1) = (uprights[0][0], uprights[-1][0]), (levels[0][0], levels[-1][0])
    up = lambda w, y: w[0] + (w[1] - w[0]) * (y - b0) / (b1 - b0)
    level = lambda w, x: w[0] + (w[1] - w[0]) * (x - a0) / (a1 - a0)
    node = lambda u, v, du, dv: (up(u, v[0]) + du, level(v, u[0]) + dv)
    h = wire / 2
    turned = swap if plane == "yz" else list
    outer = [node(uprights[0], levels[0], -h, -h), node(uprights[-1], levels[0], h, -h), node(uprights[-1], levels[-1], h, h), node(uprights[0], levels[-1], -h, h)]
    holes = [[node(u, v, h, h), node(u2, v, -h, h), node(u2, v2, -h, -h), node(u, v2, h, -h)] for u, u2 in zip(uprights, uprights[1:]) for v, v2 in zip(levels, levels[1:])]
    press(p, id, "mesh", "wire", plane, turned(outer), lo, hi, role="detail", holes=[turned(q) for q in holes], smooth=False)


def net(s, view, id, uprights, levels, z):
    """✏️ The same wall of mesh as one set of loose pencil strokes, each bowed a little at the middle."""
    (b0, b1), (a0, a1) = (levels[0][0], levels[-1][0]), (uprights[0][0], uprights[-1][0])
    bow = (.003, -.004, .002, -.002, .004, -.003)
    lines = [[(u[0], b0), (.5 * (u[0] + u[1]) + bow[i % 6], .5 * (b0 + b1)), (u[1], b1)] for i, u in enumerate(uprights[1:-1])]
    lines += [[(a0, v[0]), (.5 * (a0 + a1), .5 * (v[0] + v[1]) + bow[(i + 2) % 6]), (a1, v[1])] for i, v in enumerate(levels[1:-1])]
    s._stroke(view, id, "mesh", lines[0], "graphite", .35, z, "detail", False, True, False, None, lines[1:])


def tail(p, id, ink, points, role="body"):
    """🎗️ A flattened length of duct through world points (x, y, z, half thickness, half width), the width always along x."""
    path = [(*p.local("stack", q[:3]), q[4], q[3]) for q in points]
    p.add(soft(id, "stack", INK[ink][0], INK[ink][1], path, role=role, tone=INK[ink][2], limb=False))


def s50(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.68, 0.0), (-.2, .008), (.4, 0.0), (.72, .005), (.76, -.02), (.1, -.03), (-.66, -.024)])
    s.ground(F_, "ground", ROOT, [(-.46, 0.0), (0.0, .008), (.47, 0.0), (.52, -.02), (0.0, -.03), (-.45, -.024)])
    s.ground(P_, "ground", ROOT, [(-.3, -.43), (.2, -.44), (.63, -.43), (.635, .16), (.69, -.06), (.7, -.46), (.5, -.52), (-.1, -.5)])

    # 🧊 the two lying diffusers, in the elevation behind the mesh of the flap
    for d, bone, a, b in (("u9", "stack", -.5835, -.0165), ("d1", D1, .0165, .5835)):
        m = .5 * (a + b)
        k = 0 if d == "u9" else .4
        side = [(a, .774, K), (m, .777), (b, .774, K), (b + .002, .84), (b, .904, K), (m, .901), (a, .904, K), (a - .002, .84)]
        s.glaze(E_, f"{d}-under", bone, side, "paper", .95, 1.0)
        s.wash(E_, f"{d}-spigot", bone, [(m - .099, .9, K), (m + .099, .9, K), (m + .1, .949, K), (m, .946), (m - .1, .949, K)], *INK["steel"][1:], 1.05)
        s.wash(E_, f"{d}-box", bone, side, *INK["steel"][1:], 1.1)
        s.glaze(E_, f"{d}-box-shade", bone, [(m - .02, .816), (b - .09, .824), (b - .012, .85), (b - .01, .896, K), (b - .07, .872), (m + .06, .846)], *INK["steel2"][1:], 1.2)
        isles(s, E_, f"{d}-lugs", bone, [[(x - .02, .9, K), (x + .02, .9, K), (x + .018, .934, K), (x - .019, .933, K)] for x in (a + .06, b - .06)], "steel2", 1.04)
        front = [(-.2835, .774, K), (0.0, .777), (.2835, .774, K), (.285, .84), (.2835, .904, K), (0.0, .901), (-.2835, .904, K), (-.285, .84)]
        s.glaze(F_, f"{d}-under", bone, front, "paper", .95, 1 + k * 5)
        s.wash(F_, f"{d}-spigot", bone, [(-.099, .9, K), (.099, .9, K), (.1, .949, K), (0.0, .946), (-.1, .949, K)], *INK["steel"][1:], 1.02 + k * 5)
        s.wash(F_, f"{d}-box", bone, front, *INK["steel"][1:], 1.1 + k * 5)
        s.glaze(F_, f"{d}-box-shade", bone, [(.02, .82), (.18, .826), (.27, .85), (.272, .896, K), (.21, .874), (.08, .85)], *INK["steel2"][1:], 1.2 + k * 5)
        lip = [(a - .014, -.2975, K), (m, -.2985), (b + .014, -.2975, K), (b + .015, 0.0), (b + .014, .2975, K), (m, .2985), (a - .014, .2975, K), (a - .015, 0.0)]
        lid = [(a, -.2835, K), (m, -.281), (b, -.2835, K), (b - .002, .02), (b, .2835, K), (m, .281), (a, .2835, K), (a + .002, -.02)]
        s.wash(P_, f"{d}-under", bone, lip, *INK["face"][1:], 3 + k)
        s.glaze(P_, f"{d}-veil", bone, lid, "paper", .95, 3.05 + k)
        s.wash(P_, f"{d}-box", bone, lid, *INK["steel"][1:], 3.1 + k)
        shade = [(m - .1, -.262), (m + .14, -.27), (b - .014, -.27, K), (b - .012, -.02), (b - .03, .12), (b - .055, -.09), (b - .12, -.19), (m, -.225)] if d == "d1" else [(m + .11, -.268), (b - .1, -.272), (b - .014, -.27, K), (b - .013, -.1), (b - .03, .02), (b - .05, -.12), (b - .1, -.21)]
        s.glaze(P_, f"{d}-box-shade", bone, shade, *INK["steel2"][1:], 3.2 + k)
        rise(p, f"{d}-under", bone, "face", (m, .766, 0.0, .2975, .2975, 24), (m, .774, 0.0, .2975, .2975, 24))
        rise(p, f"{d}-box", bone, "steel", (m, .774, 0.0, .2835, .2835, 24), (m + .001, .84, .001, .285, .285, 24), (m, .904, 0.0, .2835, .2835, 24))
        press(p, f"{d}-box-shade", bone, "steel2", "zx", swap(shade), .902, .908)
        press(p, f"{d}-side-shade", bone, "steel2", "xy", [(m - .02, .816), (b - .09, .824), (b - .012, .85), (b - .01, .896, K), (b - .07, .872), (m + .06, .846)], -.289, -.282)
        pipe(p, f"{d}-spigot", bone, "steel", m, 0.0, .9, .949, .099, .086)
        rise(p, f"{d}-bore", bone, "blade", (m, .9, 0.0, .088, .088), (m, .912, 0.0, .088, .088), role="texture")
        for j, (x, z) in enumerate(((a + .06, -.28), (b - .06, -.28), (a + .06, .28), (b - .06, .28))):
            box(p, f"{d}-lug-{j}", bone, "steel2", (.04, .034, .008), (x, .917, z), role="texture", round=.002)
    s.glaze(P_, "d1-throat", D1, ring(.3, 0.0, [.088, .09, .087, .089, .088, .091, .087, .089]), *INK["blade"][1:], 3.7)
    s.glaze(P_, "d1-throat-core", D1, [(.225, .02), (.24, .062), (.29, .08), (.34, .068), (.31, .056), (.26, .03)], *INK["blade2"][1:], 3.72)
    s.wash(P_, "d1-spigot", D1, ring(.3, 0.0, [.1, .101, .099, .1, .101, .1, .099, .1]), *INK["steel"][1:], 3.75, holes=[ring(.3, 0.0, [.084, .083, .085, .084, .083, .084, .085, .083])])
    s.glaze(P_, "d1-wipe", D1, [(.07, .2), (.13, .235), (.2, .228), (.215, .24), (.13, .256), (.06, .222)], *INK["bloom"][1:], 3.62)
    s.pencil(P_, "d1-scratch", D1, [(.08, -.12), (.12, -.17), (.15, -.16), (.17, -.2)], 3.8)
    s.glaze(P_, "u9-wipe", "stack", [(-.54, .13), (-.48, .19), (-.42, .2), (-.41, .214), (-.49, .214), (-.555, .15)], *INK["bloom"][1:], 3.22)
    press(p, "d1-wipe", D1, "bloom", "zx", swap([(.07, .2), (.13, .235), (.2, .228), (.215, .24), (.13, .256), (.06, .222)]), .902, .906)
    press(p, "d1-blades", D1, "blade", "zx", swap(sun(.3, 0.0, 24, .092, .008, .012, (.205, .201, .206), (0, 1, -1, .5))), .7645, .767, holes=[swap(ring(.3, 0.0, [.07, .069, .071, .07, .069, .071, .07, .069]))], smooth=False)

    # 🧻 the cut flexible duct on the left spigot
    s.wash(E_, "u9-remnant", "stack", [(-.402, .915, K), (-.3, .912), (-.198, .915, K), (-.2, .964, K), (-.29, .967), (-.401, .961, K)], *INK["flex"][1:], 1.3, role="texture")
    rag = [(-.352, .93, K), (-.3, .934), (-.246, .93, K), (-.24, .87), (-.238, .806, K), (-.262, .826), (-.268, .79, K), (-.296, .784, K), (-.304, .818), (-.318, .798, K), (-.35, .806, K), (-.356, .87)]
    s.wash(E_, "u9-tail", "stack", rag, *INK["flex"][1:], 1.6, role="texture")
    s.glaze(E_, "u9-tail-core", "stack", [(-.27, .92), (-.246, .915), (-.244, .82), (-.258, .84), (-.268, .87)], *INK["flex2"][1:], 1.65)
    s.wash(F_, "u9-remnant", "stack", [(-.102, .915, K), (.102, .915, K), (.1, .967, K), (-.1, .965, K)], *INK["flex"][1:], 1.3, role="texture")
    s.wash(F_, "u9-tail", "stack", [(-.09, .938, K), (-.2, .93), (-.284, .926), (-.31, .9), (-.314, .85), (-.32, .79, K), (-.3, .788, K), (-.294, .85), (-.286, .904), (-.2, .908), (-.09, .914, K)], *INK["flex"][1:], 1.4, role="texture")
    flap = [(-.36, -.04, K), (-.24, -.036, K), (-.235, -.16), (-.24, -.31, K), (-.262, -.303), (-.27, -.32, K), (-.296, -.322, K), (-.305, -.306), (-.32, -.319, K), (-.352, -.314, K), (-.358, -.16)]
    s.glaze(P_, "u9-throat", "stack", ring(-.3, 0.0, [.088, .09, .087, .089, .088, .091, .087, .089]), *INK["blade"][1:], 3.25)
    s.wash(P_, "u9-tail", "stack", flap, *INK["flex"][1:], 3.28, role="texture")
    s.wash(P_, "u9-remnant", "stack", ring(-.3, 0.0, [.104, .102, .105, .103, .104, .106, .102, .104]), *INK["flex"][1:], 3.3, holes=[ring(-.3, 0.0, [.082, .084, .081, .083, .082, .084, .083, .081])])
    s.glaze(P_, "u9-throat-core", "stack", [(-.375, .02), (-.36, .062), (-.31, .08), (-.26, .068), (-.29, .056), (-.34, .03)], *INK["blade2"][1:], 3.27)
    for k, z in enumerate((-.14, -.185, -.23, -.272)):
        s.pencil(P_, f"u9-rib-{k}", "stack", [(-.35, z), (-.3, z - .006), (-.246, z + .001)], 3.35)
    pipe(p, "u9-remnant", "stack", "flex", -.3, 0.0, .912, .966, .104, .092)
    tail(p, "u9-tail", "flex", [(-.3, .934, -.092, .014, .05), (-.299, .918, -.18, .009, .056), (-.298, .919, -.262, .009, .058), (-.297, .905, -.299, .009, .058), (-.297, .866, -.306, .008, .058), (-.297, .836, -.309, .007, .057)])
    for k, (x, w, end) in enumerate(((-.335, .017, .8), (-.291, .014, .784), (-.254, .014, .806))):
        tail(p, f"u9-tear-{k}", "flex2" if k == 2 else "flex", [(x, .845, -.309, .007, w), (x + .003, .5 * (.845 + end), -.312, .006, w), (x - .002, end, -.316, .004, w * .7)], role="texture")

    # 🔩 hanger rods and duct piece of the right diffuser
    for z, n in ((-.264, "right"), (.264, "left")):
        p.branch(f"hanger-rear-{n}", HR, "steel2", (1.7, 3.3, 4.2), (.082, .922, z, .0075), (.3, .9235, z * 1.004, .0075), (.538, .922, z, .0075))
        p.branch(f"hanger-front-{n}", HF, "steel2", (1.71, 3.31, 4.21), (.518, .922, z * .87, .0075), (.29, .9205, z * .874, .0075), (.062, .922, z * .87, .0075))
    s.wash(E_, "duct-collar", DUCT, [(.198, .776, K), (.402, .776, K), (.403, .83), (.401, .884, K), (.3, .881), (.199, .884, K), (.197, .83)], *INK["flex"][1:], .9)
    s.wash(F_, "duct-collar", DUCT, [(-.102, .776, K), (.102, .776, K), (.103, .83), (.101, .884, K), (0.0, .881), (-.101, .884, K), (-.103, .83)], *INK["flex"][1:], 2.9)
    s.wash(P_, "duct-collar", DUCT, ring(.3, 0.0, [.103, .101, .104, .102, .103, .101, .104, .102]), *INK["flex"][1:], 2.9, holes=[ring(.3, 0.0, [.08, .082, .079, .081, .08, .082, .081, .079])])
    pipe(p, "duct-collar", DUCT, "flex", .3, 0.0, .776, .884, .102, .09)

    # ▫️ the piece of ceiling grid
    s.wash(E_, "ceiling-grid", GRID, [(-.6, .766, K), (0.0, .769), (.6, .766, K), (.601, .804, K), (.1, .801), (-.6, .804, K)], *INK["face"][1:], 2)
    s.glaze(E_, "ceiling-grid-shade", GRID, [(.12, .77), (.592, .772, K), (.593, .784), (.35, .781)], *INK["face2"][1:], 2.1)
    s.wash(F_, "ceiling-grid", GRID, [(-.3, .766, K), (0.0, .769), (.3, .766, K), (.301, .804, K), (0.0, .801), (-.3, .804, K)], *INK["face"][1:], 3.5)
    s.glaze(F_, "ceiling-grid-shade", GRID, [(.04, .77), (.292, .772, K), (.293, .784), (.17, .781)], *INK["face2"][1:], 3.55)
    s.wash(P_, "ceiling-grid", GRID, [(-.6, -.312, K), (0.0, -.314), (.6, -.312, K), (.602, 0.0), (.6, .312, K), (0.0, .314), (-.6, .312, K), (-.602, 0.0)], *INK["face"][1:], 2, holes=[[(-.584, -.284, K), (-.584, .284, K), (-.013, .285, K), (-.012, -.285, K)], [(.013, -.285, K), (.012, .284, K), (.584, .285, K), (.584, -.284, K)]])
    s.glaze(P_, "ceiling-grid-shade", GRID, [(.1, -.309), (.596, -.308, K), (.596, .1), (.588, -.1), (.586, -.292), (.35, -.296)], *INK["face2"][1:], 2.1)
    for k, z in enumerate((-.3, .3)):
        box(p, f"grid-runner-{k}", GRID, "face", (1.2, .038, .024), (0.0, .785, z), round=.004)
    for k, x in enumerate((-.588, 0.0, .588)):
        box(p, f"grid-cross-{k}", GRID, "face", (.024, .036, .58), (x, .784, 0.0), round=.004)

    # 🌞 the two faces behind the near mesh
    faces = [[(-.5975, .17, K), (-.3, .173), (-.004, .17, K), (-.002, .47), (-.004, .765, K), (-.3, .762), (-.5975, .765, K), (-.6, .47)], [(.004, .17, K), (.3, .172), (.5975, .17, K), (.6, .46), (.5975, .765, K), (.3, .763), (.004, .765, K), (.002, .47)]]
    shades = [[(-.4, .19), (-.2, .184), (-.02, .184, K), (-.018, .36), (-.03, .5), (-.05, .36), (-.09, .27), (-.2, .222)], [(.2, .19), (.42, .184), (.584, .184, K), (.587, .42), (.576, .64), (.555, .44), (.52, .29), (.4, .22)]]
    dusts = [[(-.49, .58), (-.42, .68), (-.3, .712), (-.2, .69), (-.27, .682), (-.38, .655), (-.45, .6)], [(.14, .6), (.2, .68), (.31, .706), (.42, .665), (.33, .683), (.22, .662)]]
    reach, lean = (.206, .201, .205, .199, .207, .203, .2), (0, 1.2, -1, .6, -.8, 1)
    suns = [sun(-.3, .4675, 24, .088, .008, .0125, reach, lean, gone=(15,)), sun(.3, .4675, 24, .088, .008, .0125, reach[::-1], lean[::-1])]
    hubs = [ring(-.3, .4675, [.07, .072, .069, .071, .07, .068, .072, .07]), ring(.3, .4675, [.071, .069, .072, .07, .068, .071, .07, .072])]
    dark = ((17, 18, 19, 21, 22), (18, 19, 20, 22, 23))
    for k, d in enumerate(("u1", "u2")):
        s.wash(E_, f"{d}-face", "stack", faces[k], *INK["face"][1:], 3)
        s.glaze(E_, f"{d}-face-shade", "stack", shades[k], *INK["face2"][1:], 3.1)
        s.glaze(E_, f"{d}-face-dust", "stack", dusts[k], *INK["face2"][1:], 3.12)
        isles(s, E_, f"{d}-blades", "stack", [suns[k], hubs[k]], "blade", 3.3, curve=False)
        wells = [wedge(-.3 + .6 * k, .4675, 15 * i, *w) for i, w in zip(dark[k], ((.1, .17, .007, .009), (.098, .186, .007, .01), (.1, .178, .007, .01), (.099, .184, .006, .009), (.1, .16, .007, .008)))]
        isles(s, E_, f"{d}-blades-core", "stack", wells, "blade2", 3.35, curve=False)
        for i, well in enumerate(wells):
            press(p, f"{d}-blade-core-{i}", "stack", "blade2", "xy", well, -.3765, -.372, smooth=False)
        s.glaze(E_, f"{d}-cap", "stack", ring(-.3 + .6 * k, .4675, [.022, .02, .023, .021, .022]), *INK["face3"][1:], 3.4)
        s.pencil(E_, f"{d}-cap-line", "stack", [(-.33 + .6 * k, .5), (-.3 + .6 * k, .51), (-.268 + .6 * k, .498)], 3.45)
    s.glaze(E_, "u2-corner", "stack", [(.5, .186), (.588, .186, K), (.59, .3), (.57, .23)], *INK["face3"][1:], 3.15)
    for k, (d, m, lo, hi, tl, th) in enumerate((("u1", -.3, -.3665, -.3585, -.371, -.366), ("u2", .3, -.3665, -.3585, -.371, -.366), ("u7", -.3, .3585, .3665, .366, .371), ("u8", .3, .3585, .3665, .366, .371))):
        press(p, f"{d}-face", "stack", "face", "xy", faces[k % 2], lo, hi, role="body")
        press(p, f"{d}-face-shade", "stack", "face2", "xy", shades[k % 2], tl, th)
        press(p, f"{d}-blades", "stack", "blade", "xy", suns[k % 2], tl - (.002 if k < 2 else 0), th + (0 if k < 2 else .002), holes=[hubs[k % 2]], smooth=False)
        rise(p, f"{d}-cap", "stack", "face3", (m, .447, .5 * (tl + th), .012, .005), (m, .4675, .5 * (tl + th), .021, .006), (m, .488, .5 * (tl + th), .012, .005), role="texture")

    # 📦 the standing boxes seen from the end and from above
    ends = [[(a, .17, K), (.5 * (a + b), .173), (b, .17, K), (b + .001, .46), (b, .762, K), (.5 * (a + b), .759), (a, .762, K), (a - .001, .46)] for a, b in ((-.352, -.2285), (-.1385, -.013), (.013, .1385), (.2285, .352))]
    plates = [[(a, .17, K), (b, .17, K), (b + .001, .47), (b, .766, K), (a, .766, K), (a - .001, .47)] for a, b in ((-.3675, -.352), (-.012, .012), (.352, .3675))]
    isles(s, F_, "row-spigots", "stack", [[(a, .37, K), (b, .368, K), (b, .566, K), (a, .568, K)] for a, b in ((-.2285, -.1385), (.1385, .2285))], "steel", 2, role="body")
    isles(s, F_, "row-spigot-shades", "stack", [[(a + .004, .376), (b - .004, .374), (b - .004, .42), (.5 * (a + b), .404), (a + .004, .398)] for a, b in ((-.2285, -.1385), (.1385, .2285))], "steel2", 2.05)
    isles(s, F_, "row-boxes", "stack", ends, "steel", 2.1, role="body")
    isles(s, F_, "row-shades", "stack", [[(-.27, .19), (-.24, .188, K), (-.238, .5), (-.244, .64), (-.254, .42)], [(-.062, .186), (-.022, .184, K), (-.021, .42), (-.027, .6), (-.04, .36)], [(.09, .19), (.13, .188, K), (.131, .5), (.125, .7), (.112, .42)], [(.29, .186), (.342, .184, K), (.344, .48), (.338, .72), (.322, .4)]], "steel2", 2.2)
    isles(s, F_, "row-plates", "stack", plates, "face", 2.3, role="body")
    s.pencil(F_, "row-dust-a", "stack", [(-.32, .72), (-.317, .66), (-.322, .6)], 2.4)
    s.pencil(F_, "row-dust-b", "stack", [(.052, .72), (.056, .64), (.05, .58)], 2.4)
    rows = ((-.352, -.2285), (-.1385, -.013), (.013, .1385), (.2285, .352))
    tops = [[(a, z0, K), (.5 * (a + b), z0 + .002), (b, z0, K), (b, z1, K), (.5 * (a + b), z1 - .002), (a, z1, K)] for a, b in ((-.594, -.006), (.006, .594)) for z0, z1 in rows]
    isles(s, P_, "row-boxes", "stack", tops, "steel", 1, role="body")
    isles(s, P_, "row-spigots", "stack", [[(m - .099, a, K), (m + .099, a, K), (m + .099, b, K), (m - .099, b, K)] for m in (-.3, .3) for a, b in ((-.2285, -.1385), (.1385, .2285))], "steel2", .95)
    isles(s, P_, "row-shades", "stack", [[(.3, -.349), (.588, -.35, K), (.589, -.3), (.56, -.33)], [(.32, -.132), (.588, -.134, K), (.589, -.04), (.55, -.1)], [(.34, .02), (.588, .018, K), (.589, .11), (.55, .05)], [(-.24, -.349), (-.012, -.35, K), (-.012, -.31), (-.05, -.334)]], "steel2", 1.05)
    isles(s, P_, "row-plates", "stack", [[(a, z0, K), (b, z0, K), (b, z1, K), (a, z1, K)] for a, b in ((-.596, -.004), (.004, .596)) for z0, z1 in ((-.3675, -.352), (-.012, .012), (.352, .3675))], "face", 1.1, role="body")
    for i, m in enumerate((-.3, .3)):
        for j, (z0, z1) in enumerate(rows):
            rise(p, f"row-box-{i}{j}", "stack", "steel", (m, .17, .5 * (z0 + z1), .294, .5 * (z1 - z0), 24), (m + .001, .46, .5 * (z0 + z1), .295, .5 * (z1 - z0) + .001, 24), (m, .762, .5 * (z0 + z1), .294, .5 * (z1 - z0), 24))
        box(p, f"row-plate-{i}", "stack", "face", (.592, .595, .022), (m, .4675, 0.0), round=.003)
        for j, z in enumerate((-.1835, .1835)):
            p.add(lathe(f"row-spigot-{i}{j}", "stack", GS, "ultramarine-pale", [[-.05, 0], [-.05, .098], [0, .1], [.05, .098], [.05, 0]], [0, 0, 1], p.local("stack", (m, .4675, z)), role="texture", tone=.88))
    for j, touch in enumerate(([(.19, -.27), (.188, -.24, K), (.5, -.238), (.64, -.244), (.42, -.254)], [(.19, .09), (.188, .13, K), (.5, .131), (.7, .125), (.42, .112)], [(.186, .29), (.184, .342, K), (.48, .344), (.72, .338), (.4, .322)])):
        press(p, f"row-shade-{j}", "stack", "steel2", "yz", touch, .592, .599)

    # 🪵 the floor boards
    s.wash(E_, "floor-boards", "crate", [(-.6, .15, K), (.6, .15, K), (.6, .172, K), (-.6, .172, K)], *INK["board"][1:], 4, role="texture")
    s.wash(F_, "floor-boards", "crate", [(-.4, .15, K), (.4, .15, K), (.4, .172, K), (-.4, .172, K)], *INK["board"][1:], 4, role="texture")
    isles(s, P_, "floor-boards", "crate", [[(-.6, z - .077, K), (0.0, z - .079), (.6, z - .077, K), (.6, z + .077, K), (0.0, z + .078), (-.6, z + .077, K)] for z in (-.32, -.16, 0.0, .16, .32)], "board", .5, role="body")
    s.glaze(P_, "floor-touch", "crate", [(.2, -.392), (.585, -.392, K), (.59, -.375), (.4, -.374)], *INK["board2"][1:], .6)
    for k, z in enumerate((-.32, -.16, 0.0, .16, .32)):
        box(p, f"floor-board-{k}", "crate", "board2" if k == 1 else "board", (1.2, .02, .154), (0.0, .16, z), round=.004)

    # 🕸️ the mesh, one wire in two
    along = [(-.6, -.6), (-.5, -.503), (-.402, -.4), (-.298, -.301), (-.2, -.198), (-.101, -.099), (.001, -.002), (.099, .102), (.2, .198), (.302, .3), (.4, .403), (.499, .501), (.6, .6)]
    across = [(-.395, -.395), (-.3, -.303), (-.199, -.2), (-.1, -.098), (.002, 0.0), (.1, .103), (.202, .2), (.3, .298), (.395, .395)]
    levels = [(.15, .15), (.25, .253), (.352, .35), (.45, .448), (.552, .55), (.65, .653), (.752, .75), (.85, .852), (.94, .94)]
    net(s, E_, "mesh-near", along, levels, 5)
    net(s, F_, "mesh-front", across, levels, 5)
    lattice(p, "mesh-near", "xy", along, levels, .008, -.408, -.4)
    lattice(p, "mesh-far", "xy", along, levels, .008, .4, .408)
    lattice(p, "mesh-front", "yz", across, levels, .008, .602, .61)
    lattice(p, "mesh-rear", "yz", across, levels, .008, -.61, -.602)

    # 🧰 the frame of the mesh box
    s.wash(E_, "frame", "crate", [(-.6, 0.0, K), (-.54, .003), (-.48, 0.0, K), (-.462, .1, K), (0.0, .103), (.462, .1, K), (.48, 0.0, K), (.54, .003), (.6, 0.0, K), (.62, .1, K), (.623, .5), (.62, .97, K), (.2, .967), (-.62, .97, K), (-.623, .5), (-.62, .1, K)], *INK["steel"][1:], 6,
           holes=[[(-.58, .15, K), (0.0, .152), (.58, .15, K), (.578, .35), (.58, .549, K), (0.0, .551), (-.58, .549, K), (-.578, .35)], [(-.553, .604, K), (0.0, .602), (.553, .604, K), (.552, .76), (.553, .912, K), (0.0, .91), (-.553, .912, K), (-.552, .76)]])
    foot, foot2 = [(.49, .012), (.592, .01, K), (.61, .09, K), (.56, .082), (.53, .04)], [(-.55, .014), (-.488, .01, K), (-.472, .09, K), (-.5, .076), (-.52, .035)]
    post = [(.594, .16, K), (.614, .158, K), (.616, .5), (.612, .82, K), (.603, .6), (.6, .34)]
    rail = [(.05, .554, K), (.57, .554, K), (.572, .574, K), (.4, .568), (.2, .562)]
    sill = [(-.1, .106, K), (.45, .106), (.612, .112, K), (.61, .142), (.4, .122)]
    isles(s, E_, "frame-shades", "crate", [post, rail, sill, foot], "steel2", 6.1)
    rusts = [[(-.6, .03), (-.57, .012), (-.5, .01), (-.52, .034), (-.555, .06), (-.575, .1), (-.592, .07)], [(.5, .06), (.52, .1), (.56, .095), (.54, .05), (.52, .012), (.5, .02)], [(-.608, .13), (-.585, .145), (-.59, .2), (-.6, .25), (-.612, .19)]]
    isles(s, E_, "frame-rust", "crate", rusts, "rust", 6.2)
    s.pencil(E_, "flap-left", "crate", [(-.578, .585), (-.58, .76), (-.577, .928)], 6.3)
    s.pencil(E_, "flap-right", "crate", [(.578, .586), (.581, .75), (.578, .928)], 6.3)
    s.pencil(E_, "flap-head", "crate", [(-.57, .93), (-.1, .927), (.57, .931)], 6.3)
    s.wash(F_, "frame", "crate", [(-.4175, 0.0, K), (-.3175, .002, K), (-.316, .1, K), (0.0, .103), (.316, .1, K), (.3175, .002, K), (.4175, 0.0, K), (.42, .5), (.4175, .97, K), (0.0, .967), (-.4175, .97, K), (-.42, .5)], *INK["steel"][1:], 6, holes=[[(-.3775, .15, K), (0.0, .152), (.3775, .15, K), (.376, .5), (.3775, .93, K), (0.0, .928), (-.3775, .93, K), (-.376, .5)]])
    post_f, foot_f, sill_f = [(.394, .16, K), (.411, .158, K), (.413, .5), (.409, .8, K), (.4, .58)], [(.34, .012), (.41, .01, K), (.412, .09, K), (.38, .08), (.36, .04)], [(-.05, .106, K), (.3, .106), (.41, .112, K), (.408, .14), (.25, .121)]
    isles(s, F_, "frame-shades", "crate", [post_f, foot_f, sill_f], "steel2", 6.1)
    rusts_f = [[(-.41, .03), (-.38, .01), (-.33, .012), (-.35, .04), (-.38, .09), (-.405, .08)], [(.324, .05), (.336, .095), (.36, .09), (.348, .04), (.33, .014)]]
    isles(s, F_, "frame-rust", "crate", rusts_f, "rust", 6.2)
    s.wash(P_, "frame", "crate", [(-.62, -.4175, K), (0.0, -.42), (.62, -.4175, K), (.623, 0.0), (.62, .4175, K), (0.0, .42), (-.62, .4175, K), (-.623, 0.0)], *INK["steel"][1:], 6, holes=[[(-.594, -.391, K), (-.594, .391, K), (0.0, .39), (.594, .391, K), (.595, 0.0), (.594, -.391, K), (0.0, -.39)]])
    s.glaze(P_, "frame-shades", "crate", [(-.1, -.4155, K), (.616, -.414, K), (.617, .18, K), (.606, .02), (.601, -.398, K), (.3, -.4)], *INK["steel2"][1:], 6.1)
    isles(s, P_, "frame-posts", "crate", [[(x - .017, z - .017, K), (x + .018, z - .016, K), (x + .017, z + .017, K), (x - .018, z + .016, K)] for x in (-.6, .6) for z in (-.3975, .3975)], "steel2", 6.15)
    for k, (x, z) in enumerate(((-.54, -.3675), (.54, -.3675), (-.54, .3675), (.54, .3675))):
        rise(p, f"foot-{k}", "crate", "steel", (x, 0.0, z, .06, .05, 14), (x, .05, z, .071, .05, 14), (x, .102, z, .08, .05, 14))
    round_ = lambda w: ([(-.4175, -.62), (0.0, -.622), (.4175, -.62), (.419, 0.0), (.4175, .62), (0.0, .622), (-.4175, .62), (-.419, 0.0)], [[(-.4175 + w, -.62 + w), (-.4175 + w, .62 - w), (.4175 - w, .62 - w), (.4175 - w, -.62 + w)]])
    for name, w, lo, hi in (("base-frame", .04, .1, .15), ("rim", .026, .93, .97)):
        press(p, name, "crate", "steel", "zx", round_(w)[0], lo, hi, role="body", holes=round_(w)[1], smooth=False)
    for k, (x, z) in enumerate(((-.6, -.3975), (.6, -.3975), (-.6, .3975), (.6, .3975))):
        box(p, f"post-{k}", "crate", "steel", (.04, .79, .04), (x, .54, z), round=.004)
    press(p, "flap-frame", "crate", "steel", "xy", [(-.576, .549), (0.0, .551), (.576, .549), (.577, .93), (0.0, .928), (-.577, .93)], -.417, -.395, role="body", holes=[[(-.552, .604), (-.552, .911), (.552, .912), (.552, .603)]], smooth=False)
    for k, touch in enumerate((post, rail, sill, foot)):
        press(p, f"frame-shade-{k}", "crate", "steel2", "xy", touch, -.422, -.413)
    for k, touch in enumerate((post_f, foot_f, sill_f)):
        press(p, f"frame-side-{k}", "crate", "steel2", "yz", swap(touch), .59 if k == 1 else .616, .612 if k == 1 else .625)
    for k, touch in enumerate(rusts):
        press(p, f"frame-rust-{k}", "crate", "rust", "xy", touch, -.424, -.412)
    press(p, "frame-rust-3", "crate", "rust", "yz", swap(rusts_f[0]), .59, .614)

    # 🏷️ the blank sign plate with the ghost of a label
    plate = [(-.13, .191, K), (0.0, .193), (.13, .191, K), (.132, .27), (.13, .342, K), (0.0, .34), (-.13, .342, K), (-.131, .27)]
    ghost = [(-.1, .224, K), (-.01, .221), (.056, .224, K), (.055, .312, K), (-.03, .315), (-.099, .311, K)]
    hollow = [(-.02, .2), (.12, .199, K), (.121, .27), (.115, .33), (.098, .25), (.07, .214)]
    s.glaze(E_, "sign-under", "crate", plate, "paper", .95, 7)
    s.wash(E_, "sign", "crate", plate, *INK["steel"][1:], 7.1)
    s.glaze(E_, "sign-shade", "crate", hollow, *INK["steel2"][1:], 7.2)
    s.glaze(E_, "sign-ghost", "crate", ghost, *INK["bloom"][1:], 7.3)
    isles(s, E_, "sign-rivets", "crate", [ring(x, y, [.008, .0075, .0085, .008, .0075]) for x in (-.116, .116) for y in (.206, .327)], "steel2", 7.4)
    press(p, "sign", "crate", "steel", "xy", plate, -.419, -.409, role="body")
    press(p, "sign-shade", "crate", "steel2", "xy", hollow, -.422, -.418)
    press(p, "sign-ghost", "crate", "bloom", "xy", ghost, -.424, -.418)
    pool(p, {f"hanger-{a}-{b}" for a in ("rear", "front") for b in ("left", "right")})


def s100(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.7, 0.0), (0.0, .012), (.7, 0.0), (.8, -.03), (.1, -.05), (-.67, -.04)])
    s.ground(F_, "ground", ROOT, [(-.48, 0.0), (0.0, .012), (.48, 0.0), (.55, -.03), (0.0, -.05), (-.46, -.04)])
    s.ground(P_, "ground", ROOT, [(-.2, -.43), (.25, -.445), (.63, -.43), (.64, .1), (.72, -.1), (.73, -.48), (.45, -.55), (0.0, -.52)])

    for d, bone, a, b, k in (("u9", "stack", -.586, -.014, 0), ("d1", D1, .014, .586, .4)):
        m = .5 * (a + b)
        side = [(a, .772, K), (m, .777), (b, .772, K), (b + .003, .84), (b, .905, K), (m, .9), (a, .905, K)]
        front = [(-.286, .772, K), (0.0, .777), (.286, .772, K), (.289, .84), (.286, .905, K), (0.0, .9), (-.286, .905, K)]
        s.glaze(E_, f"{d}-under", bone, side, "paper", .95, 1.0)
        s.wash(E_, f"{d}-spigot", bone, [(m - .1, .9, K), (m + .1, .9, K), (m + .1, .949, K), (m - .1, .949, K)], *INK["steel"][1:], 1.05, role="texture")
        s.wash(E_, f"{d}-box", bone, side, *INK["steel"][1:], 1.1)
        s.glaze(F_, f"{d}-under", bone, front, "paper", .95, 1 + 5 * k)
        s.wash(F_, f"{d}-spigot", bone, [(-.1, .9, K), (.1, .9, K), (.1, .949, K), (-.1, .949, K)], *INK["steel"][1:], 1.02 + 5 * k, role="texture")
        s.wash(F_, f"{d}-box", bone, front, *INK["steel"][1:], 1.1 + 5 * k)
        s.glaze(P_, f"{d}-under", bone, [(a - .012, -.2975, K), (b + .012, -.2975, K), (b + .012, .2975, K), (a - .012, .2975, K)], *INK["face"][1:], 3 + k, curve=False)
        s.glaze(P_, f"{d}-veil", bone, [(a, -.286, K), (b, -.286, K), (b, .286, K), (a, .286, K)], "paper", .95, 3.05 + k, curve=False)
        s.wash(P_, f"{d}-box", bone, [(a, -.286, K), (m, -.281), (b, -.286, K), (b - .004, 0.0), (b, .286, K), (m, .282), (a, .286, K), (a + .004, 0.0)], *INK["steel"][1:], 3.1 + k)
        rise(p, f"{d}-under", bone, "face", (m, .766, 0.0, .2975, .2975, 20), (m, .776, 0.0, .2975, .2975, 20))
        rise(p, f"{d}-box", bone, "steel", (m, .774, 0.0, .286, .286, 18), (m + .002, .845, .001, .288, .288, 18), (m, .905, 0.0, .286, .286, 18))
        pipe(p, f"{d}-spigot", bone, "steel", m, 0.0, .9, .949, .1, .076)
        rise(p, f"{d}-bore", bone, "blade", (m, .9, 0.0, .08, .08), (m, .916, 0.0, .08, .08), role="texture")
    flank = [(.26, .82), (.46, .826), (.572, .85), (.574, .895, K), (.48, .87), (.33, .852)]
    corner = [(.16, -.264), (.4, -.274), (.572, -.272, K), (.574, .03), (.55, .1), (.525, -.1), (.42, -.2), (.28, -.232)]
    s.glaze(E_, "d1-box-shade", D1, flank, *INK["steel2"][1:], 1.2)
    s.glaze(F_, "d1-box-shade", D1, [(.0, .82), (.17, .826), (.272, .85), (.274, .895, K), (.19, .87), (.06, .852)], *INK["steel2"][1:], 3.2)
    s.glaze(P_, "d1-box-shade", D1, corner, *INK["steel2"][1:], 3.6)
    s.glaze(P_, "u9-box-shade", "stack", [(-.16, -.27), (-.028, -.272, K), (-.026, -.05), (-.05, .02), (-.075, -.12)], *INK["steel2"][1:], 3.2)
    s.glaze(P_, "d1-throat", D1, ring(.3, 0.0, [.084, .087, .083, .086, .084, .087]), *INK["blade"][1:], 3.7)
    s.wash(P_, "d1-spigot", D1, ring(.3, 0.0, [.104, .102, .105, .103, .104, .102]), *INK["steel"][1:], 3.75, role="texture", holes=[ring(.3, 0.0, [.074, .073, .075, .074, .073, .075])])
    press(p, "d1-box-shade", D1, "steel2", "zx", swap(corner), .902, .913)
    press(p, "d1-flank-shade", D1, "steel2", "xy", flank, -.297, -.284)
    press(p, "u9-box-shade", "stack", "steel2", "zx", swap([(-.16, -.27), (-.028, -.272, K), (-.026, -.05), (-.05, .02), (-.075, -.12)]), .902, .913)
    press(p, "d1-blades", D1, "blade", "zx", swap(sun(.3, 0.0, 12, .09, .012, .026, (.205, .199, .207), (0, 2, -1))), .763, .767, holes=[swap(ring(.3, 0.0, [.064, .066, .063, .065, .064, .066]))], smooth=False)

    s.wash(E_, "u9-remnant", "stack", [(-.404, .912, K), (-.196, .912, K), (-.2, .966, K), (-.4, .962, K)], *INK["flex"][1:], 1.3, role="texture")
    s.wash(E_, "u9-tail", "stack", [(-.36, .932, K), (-.24, .932, K), (-.232, .85), (-.236, .796, K), (-.28, .824), (-.31, .784, K), (-.356, .806, K), (-.364, .86)], *INK["flex"][1:], 1.6, role="texture")
    s.wash(F_, "u9-remnant", "stack", [(-.104, .912, K), (.104, .912, K), (.1, .966, K), (-.1, .966, K)], *INK["flex"][1:], 1.3, role="texture")
    s.wash(F_, "u9-tail", "stack", [(-.09, .94, K), (-.28, .932), (-.32, .9), (-.33, .79, K), (-.298, .79, K), (-.288, .898), (-.09, .91, K)], *INK["flex"][1:], 1.4, role="texture")
    s.wash(P_, "u9-tail", "stack", [(-.362, -.05, K), (-.238, -.05, K), (-.232, -.2), (-.24, -.322, K), (-.28, -.306), (-.31, -.33, K), (-.358, -.318, K), (-.366, -.18)], *INK["flex"][1:], 3.28, role="texture")
    s.wash(P_, "u9-remnant", "stack", ring(-.3, 0.0, [.106, .103, .107, .104, .106, .103]), *INK["flex"][1:], 3.3, role="texture")
    s.glaze(P_, "u9-throat", "stack", ring(-.3, 0.0, [.074, .076, .073, .075, .074, .076]), *INK["flex2"][1:], 3.32)
    pipe(p, "u9-remnant", "stack", "flex", -.3, 0.0, .91, .967, .106, .08)
    tail(p, "u9-tail", "flex", [(-.3, .934, -.095, .016, .054), (-.299, .92, -.2, .013, .06), (-.298, .916, -.29, .014, .062), (-.297, .87, -.312, .013, .06), (-.299, .79, -.317, .009, .052)])

    for z, n in ((-.262, "right"), (.262, "left")):
        p.branch(f"hanger-rear-{n}", HR, "steel2", (1.7, 3.3, 4.2), (.084, .926, z, .013), (.31, .928, z * 1.01, .013), (.532, .926, z, .013))
        p.branch(f"hanger-front-{n}", HF, "steel2", (1.71, 3.31, 4.21), (.516, .926, z * .82, .013), (.29, .924, z * .83, .013), (.068, .926, z * .82, .013))
    s.wash(E_, "duct-collar", DUCT, [(.196, .778, K), (.404, .778, K), (.402, .884, K), (.198, .884, K)], *INK["flex"][1:], .9, role="texture")
    s.wash(F_, "duct-collar", DUCT, [(-.104, .778, K), (.104, .778, K), (.102, .884, K), (-.102, .884, K)], *INK["flex"][1:], 2.9, role="texture")
    s.wash(P_, "duct-collar", DUCT, ring(.3, 0.0, [.105, .102, .106, .103, .105, .102]), *INK["flex"][1:], 2.9, role="texture", holes=[ring(.3, 0.0, [.073, .075, .072, .074, .073, .075])])
    pipe(p, "duct-collar", DUCT, "flex", .3, 0.0, .778, .884, .104, .08)

    s.wash(E_, "ceiling-grid", GRID, [(-.6, .762, K), (0.0, .766), (.6, .762, K), (.602, .806, K), (0.0, .801), (-.602, .806, K)], *INK["face"][1:], 2)
    s.wash(F_, "ceiling-grid", GRID, [(-.3, .762, K), (0.0, .766), (.3, .762, K), (.302, .806, K), (0.0, .801), (-.302, .806, K)], *INK["face"][1:], 3.5)
    s.wash(P_, "ceiling-grid", GRID, [(-.6, -.315, K), (0.0, -.318), (.6, -.315, K), (.6, .315, K), (0.0, .318), (-.6, .315, K)], *INK["face"][1:], 2, holes=[[(-.572, -.284, K), (-.572, .284, K), (-.016, .284, K), (-.016, -.284, K)], [(.016, -.284, K), (.016, .284, K), (.572, .284, K), (.572, -.284, K)]])
    for k, z in enumerate((-.3, .3)):
        box(p, f"grid-runner-{k}", GRID, "face", (1.2, .042, .032), (0.0, .784, z), round=.006)
    for k, x in enumerate((-.585, 0.0, .585)):
        box(p, f"grid-cross-{k}", GRID, "face", (.03, .04, .57), (x, .783, 0.0), round=.006)

    faces = [[(-.596, .172, K), (-.3, .177), (-.008, .172, K), (-.004, .47), (-.008, .762, K), (-.3, .757), (-.596, .762, K), (-.601, .47)], [(.008, .172, K), (.3, .176), (.596, .172, K), (.601, .45), (.596, .762, K), (.3, .758), (.008, .762, K), (.004, .46)]]
    shades = [[(-.34, .194), (-.16, .188), (-.03, .19, K), (-.028, .4), (-.06, .34), (-.13, .25)], [(.2, .2), (.42, .19), (.578, .192, K), (.582, .46), (.562, .62), (.53, .38), (.46, .27), (.34, .225)]]
    suns = [sun(-.3, .4675, 12, .092, .013, .026, (.207, .2, .204, .198, .206), (0, 2, -1.5, 1), gone=(7,)), sun(.3, .4675, 12, .092, .013, .026, (.2, .206, .199, .205), (1, -1.5, 2, 0))]
    hubs = [ring(-.3, .4675, [.064, .067, .063, .066, .064, .067]), ring(.3, .4675, [.066, .063, .067, .064, .066, .063])]
    for k, d in enumerate(("u1", "u2")):
        s.wash(E_, f"{d}-face", "stack", faces[k], *INK["face"][1:], 3)
        s.glaze(E_, f"{d}-face-shade", "stack", shades[k], *INK["face2"][1:], 3.1)
        isles(s, E_, f"{d}-blades", "stack", [suns[k], hubs[k]], "blade", 3.3, curve=False)
    s.glaze(E_, "u2-corner", "stack", [(.47, .194), (.584, .194, K), (.586, .34), (.555, .25)], *INK["face3"][1:], 3.15)
    for k, (d, lo, hi, tl, th) in enumerate((("u1", -.3665, -.3565, -.376, -.366), ("u2", -.3665, -.3565, -.376, -.366), ("u7", .3565, .3665, .366, .376), ("u8", .3565, .3665, .366, .376))):
        press(p, f"{d}-face", "stack", "face", "xy", faces[k % 2], lo, hi, role="body")
        press(p, f"{d}-face-shade", "stack", "face2", "xy", shades[k % 2], tl, th)
        press(p, f"{d}-blades", "stack", "blade", "xy", suns[k % 2], tl - (.003 if k < 2 else 0), th + (0 if k < 2 else .003), holes=[hubs[k % 2]], smooth=False)

    isles(s, F_, "row-spigots", "stack", [[(-.226, .366, K), (-.141, .368, K), (-.141, .57, K), (-.226, .566, K)], [(.141, .368, K), (.226, .366, K), (.226, .568, K), (.141, .57, K)]], "steel2", 2)
    isles(s, F_, "row-boxes", "stack", [[(-.35, .172, K), (-.29, .176), (-.226, .172, K), (-.223, .47), (-.226, .76, K), (-.35, .76, K), (-.353, .46)], [(-.141, .172, K), (-.08, .176), (-.018, .172, K), (-.018, .76, K), (-.141, .76, K), (-.144, .48)], [(.018, .172, K), (.08, .175), (.141, .172, K), (.144, .46), (.141, .76, K), (.018, .76, K)], [(.226, .172, K), (.29, .176), (.35, .172, K), (.353, .48), (.35, .76, K), (.226, .76, K), (.223, .46)]], "steel", 2.1, role="body")
    isles(s, F_, "row-shades", "stack", [[(-.066, .19), (-.026, .188, K), (-.026, .48), (-.036, .62), (-.05, .38)], [(.272, .19), (.34, .188, K), (.342, .5), (.334, .7), (.314, .42)]], "steel2", 2.2)
    isles(s, P_, "row-boxes", "stack", [[(a, z0, K), (.5 * (a + b), z0 + .003), (b, z0, K), (b, z1, K), (a, z1, K)] for a, b in ((-.592, -.01), (.01, .592)) for z0, z1 in ((-.354, -.226), (-.141, -.016), (.016, .141), (.226, .354))], "steel", 1, role="body")
    isles(s, P_, "row-shades", "stack", [[(.24, -.348), (.584, -.35, K), (.585, -.29), (.52, -.325)], [(.3, -.134), (.584, -.136, K), (.585, -.04), (.52, -.095)], [(.34, .024), (.584, .022, K), (.585, .12), (.54, .06)]], "steel2", 1.05)
    for i, m in enumerate((-.3, .3)):
        for j, (z, h) in enumerate(((-.291, .063), (-.0785, .062), (.0785, .062), (.291, .063))):
            rise(p, f"row-box-{i}{j}", "stack", "steel", (m, .172, z, .292, h, 16), (m + .002, .47, z, .294, h + .002, 16), (m, .76, z, .292, h, 16))
        box(p, f"row-plate-{i}", "stack", "face", (.588, .592, .032), (m, .468, 0.0), round=.004)
        for j, z in enumerate((-.1835, .1835)):
            p.add(lathe(f"row-spigot-{i}{j}", "stack", GS, "neutral-tint", [[-.05, 0], [-.05, .1], [.05, .1], [.05, 0]], [0, 0, 1], p.local("stack", (m, .468, z)), role="texture", tone=.65))
    press(p, "row-shade-0", "stack", "steel2", "yz", [(.19, .272), (.188, .34, K), (.5, .342), (.7, .334), (.42, .314)], .59, .602)
    press(p, "row-shade-1", "stack", "steel2", "yz", [(.19, .08), (.188, .13, K), (.48, .131), (.62, .124), (.38, .108)], .59, .602)

    for view, half in ((E_, .59), (F_, .39)):
        s.wash(view, "floor-boards", "crate", [(-half, .148, K), (half, .148, K), (half, .178, K), (-half, .178, K)], *INK["board"][1:], 4, role="texture")
    s.wash(P_, "floor-boards", "crate", [(-.595, -.392, K), (0.0, -.394), (.595, -.392, K), (.595, .392, K), (0.0, .394), (-.595, .392, K)], *INK["board"][1:], .5, role="texture")
    box(p, "floor-boards", "crate", "board", (1.19, .024, .785), (0.0, .16, 0.0), round=.006)

    along = [(-.6, -.6), (-.402, -.398), (-.2, -.205), (.003, -.002), (.199, .204), (.402, .398), (.6, .6)]
    across = [(-.395, -.395), (-.2, -.196), (.003, -.002), (.198, .203), (.395, .395)]
    levels = [(.14, .14), (.308, .312), (.462, .458), (.672, .668), (.834, .838), (.945, .945)]
    net(s, E_, "mesh-near", along, levels, 5)
    net(s, F_, "mesh-front", across, levels, 5)
    lattice(p, "mesh-near", "xy", along, levels, .013, -.41, -.397)
    lattice(p, "mesh-far", "xy", along, levels, .013, .397, .41)
    lattice(p, "mesh-front", "yz", across, levels, .013, .599, .612)
    lattice(p, "mesh-rear", "yz", across, levels, .013, -.612, -.599)

    s.wash(E_, "frame", "crate", [(-.602, 0.0, K), (-.478, 0.0, K), (-.46, .1, K), (0.0, .105), (.46, .1, K), (.478, 0.0, K), (.602, 0.0, K), (.62, .1, K), (.625, .5), (.62, .97, K), (0.0, .965), (-.62, .97, K), (-.625, .5), (-.62, .1, K)], *INK["steel"][1:], 6,
           holes=[[(-.576, .15, K), (0.0, .154), (.576, .15, K), (.576, .546, K), (0.0, .549), (-.576, .546, K)], [(-.56, .592, K), (0.0, .589), (.56, .592, K), (.56, .918, K), (0.0, .914), (-.56, .918, K)]])
    post, sill, foot = [(.59, .18, K), (.612, .176, K), (.615, .5), (.609, .78, K), (.599, .5)], [(-.05, .108, K), (.4, .106), (.61, .114, K), (.608, .144), (.35, .13)], [(.498, .014), (.592, .012, K), (.608, .092, K), (.55, .08)]
    isles(s, E_, "frame-shades", "crate", [post, sill, foot], "steel2", 6.1)
    rust = [(-.596, .02), (-.52, .01), (-.5, .03), (-.55, .06), (-.565, .13), (-.6, .15), (-.602, .08)]
    s.glaze(E_, "frame-rust", "crate", rust, *INK["rust"][1:], 6.2)
    s.pencil(E_, "flap-line", "crate", [(-.572, .585), (-.575, .75), (-.571, .928)], 6.3)
    s.wash(F_, "frame", "crate", [(-.4175, 0.0, K), (-.317, .002, K), (-.314, .1, K), (0.0, .105), (.314, .1, K), (.317, .002, K), (.4175, 0.0, K), (.422, .5), (.4175, .97, K), (0.0, .965), (-.4175, .97, K), (-.422, .5)], *INK["steel"][1:], 6, holes=[[(-.374, .15, K), (0.0, .154), (.374, .15, K), (.374, .926, K), (0.0, .922), (-.374, .926, K)]])
    post_f, sill_f = [(.388, .02, K), (.41, .018, K), (.413, .42), (.407, .76, K), (.396, .44)], [(-.04, .108, K), (.25, .106), (.38, .114, K), (.378, .144), (.2, .13)]
    isles(s, F_, "frame-shades", "crate", [post_f, sill_f], "steel2", 6.1)
    s.glaze(F_, "frame-rust", "crate", [(-.41, .02), (-.34, .012), (-.33, .04), (-.37, .07), (-.385, .13), (-.411, .12)], *INK["rust"][1:], 6.2)
    s.wash(P_, "frame", "crate", [(-.62, -.4175, K), (0.0, -.422), (.62, -.4175, K), (.625, 0.0), (.62, .4175, K), (0.0, .422), (-.62, .4175, K), (-.625, 0.0)], *INK["steel"][1:], 6, holes=[[(-.588, -.385, K), (-.588, .385, K), (.588, .385, K), (.588, -.385, K)]])
    s.glaze(P_, "frame-shades", "crate", [(-.02, -.415, K), (.615, -.413, K), (.617, .12, K), (.603, -.02), (.596, -.392, K), (.3, -.396)], *INK["steel2"][1:], 6.1)
    for k, (x, z) in enumerate(((-.54, -.3675), (.54, -.3675), (-.54, .3675), (.54, .3675))):
        rise(p, f"foot-{k}", "crate", "steel", (x, 0.0, z, .062, .05, 10), (x, .102, z, .08, .05, 10))
    for name, w, lo, hi in (("base-frame", .044, .1, .15), ("rim", .032, .924, .97)):
        press(p, name, "crate", "steel", "zx", [(-.4175, -.62), (0.0, -.624), (.4175, -.62), (.421, 0.0), (.4175, .62), (0.0, .624), (-.4175, .62), (-.421, 0.0)], lo, hi, role="body", holes=[[(-.4175 + w, -.62 + w), (-.4175 + w, .62 - w), (.4175 - w, .62 - w), (.4175 - w, -.62 + w)]], smooth=False)
    for k, (x, z) in enumerate(((-.598, -.3955), (.598, -.3955), (-.598, .3955), (.598, .3955))):
        box(p, f"post-{k}", "crate", "steel", (.044, .79, .044), (x, .54, z), round=.007)
    press(p, "flap-frame", "crate", "steel", "xy", [(-.578, .546), (0.0, .549), (.578, .546), (.578, .93), (-.578, .93)], -.417, -.391, role="body", holes=[[(-.556, .592), (-.556, .918), (.556, .918), (.556, .592)]], smooth=False)
    for k, touch in enumerate((post, sill, foot)):
        press(p, f"frame-shade-{k}", "crate", "steel2", "xy", touch, -.427, -.412)
    for k, touch in enumerate((post_f, sill_f)):
        press(p, f"frame-side-{k}", "crate", "steel2", "yz", swap(touch), .6 if k == 0 else .614, .63)
    press(p, "frame-rust", "crate", "rust", "xy", rust, -.428, -.412)

    plate = [(-.13, .19, K), (0.0, .194), (.13, .19, K), (.133, .27), (.13, .343, K), (0.0, .339), (-.13, .343, K)]
    ghost, hollow = [(-.1, .226, K), (.03, .222, K), (.032, .314, K), (-.098, .312, K)], [(-.02, .204), (.118, .202, K), (.12, .3), (.1, .29), (.075, .226)]
    s.glaze(E_, "sign-under", "crate", plate, "paper", .95, 7)
    s.wash(E_, "sign", "crate", plate, *INK["steel"][1:], 7.1)
    s.glaze(E_, "sign-shade", "crate", hollow, *INK["steel2"][1:], 7.2)
    s.glaze(E_, "sign-ghost", "crate", ghost, *INK["bloom"][1:], 7.3)
    press(p, "sign", "crate", "steel", "xy", plate, -.422, -.408, role="body")
    press(p, "sign-shade", "crate", "steel2", "xy", hollow, -.43, -.42)
    press(p, "sign-ghost", "crate", "bloom", "xy", ghost, -.427, -.42)
    pool(p, {f"hanger-{a}-{b}" for a in ("rear", "front") for b in ("left", "right")})


def s200(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.74, 0.0), (0.0, .02), (.74, 0.0), (.86, -.05), (.1, -.1), (-.7, -.07)])
    s.ground(F_, "ground", ROOT, [(-.52, 0.0), (0.0, .02), (.52, 0.0), (.64, -.05), (.05, -.1), (-.48, -.07)])
    s.ground(P_, "ground", ROOT, [(-.1, -.43), (.3, -.455), (.63, -.43), (.645, .04), (.77, -.14), (.78, -.52), (.4, -.62), (.05, -.57)])

    s.glaze(E_, "u9-under", "stack", [(-.58, .77, K), (-.02, .77, K), (-.02, .912, K), (-.58, .912, K)], "paper", .95, 1, curve=False)
    s.wash(E_, "u9-box", "stack", [(-.58, .77, K), (-.3, .782), (-.02, .77, K), (-.014, .84), (-.02, .912, K), (-.3, .904), (-.58, .912, K), (-.588, .84)], *INK["steel"][1:], 1.1, role="texture")
    s.wash(E_, "u9-tail", "stack", [(-.38, .93, K), (-.22, .93, K), (-.21, .85), (-.24, .79), (-.3, .774), (-.37, .8), (-.39, .87)], *INK["flex"][1:], 1.6, role="texture")
    s.glaze(E_, "d1-under", D1, [(.02, .77, K), (.58, .77, K), (.58, .912, K), (.02, .912, K)], "paper", .95, 1, curve=False)
    s.wash(E_, "d1-box", D1, [(.02, .766, K), (.3, .774), (.58, .766, K), (.588, .84), (.58, .912, K), (.41, .906, K), (.405, .95, K), (.195, .95, K), (.19, .906, K), (.02, .912, K), (.012, .84)], *INK["steel"][1:], 1.1)
    s.glaze(E_, "d1-touch", D1, [(.24, .8), (.46, .796), (.56, .82), (.566, .89), (.48, .862), (.34, .84)], *INK["steel2"][1:], 1.2)
    s.wash(F_, "u9-box", "stack", [(-.285, .77, K), (.285, .77, K), (.292, .84), (.285, .912, K), (0.0, .904), (-.285, .912, K), (-.292, .84)], *INK["steel"][1:], 1.1, role="texture")
    s.wash(F_, "u9-tail", "stack", [(-.1, .95, K), (-.3, .936), (-.352, .88), (-.35, .79, K), (-.292, .79, K), (-.288, .88), (-.1, .9, K)], *INK["flex"][1:], 1.4, role="texture")
    s.glaze(F_, "d1-under", D1, [(-.285, .77, K), (.285, .77, K), (.285, .912, K), (-.285, .912, K)], "paper", .95, 3, curve=False)
    s.wash(F_, "d1-box", D1, [(-.285, .766, K), (0.0, .774), (.285, .766, K), (.292, .84), (.285, .912, K), (.108, .906, K), (.104, .95, K), (-.104, .95, K), (-.108, .906, K), (-.285, .912, K), (-.292, .84)], *INK["steel"][1:], 3.1)
    s.glaze(F_, "d1-touch", D1, [(-.02, .8), (.16, .796), (.262, .82), (.268, .89), (.19, .862), (.06, .84)], *INK["steel2"][1:], 3.2)
    s.glaze(P_, "u9-under", "stack", [(-.59, -.292, K), (-.02, -.292, K), (-.02, .292, K), (-.59, .292, K)], *INK["face"][1:], 3, curve=False)
    s.glaze(P_, "u9-veil", "stack", [(-.584, -.284, K), (-.03, -.284, K), (-.03, .284, K), (-.584, .284, K)], "paper", .95, 3.05, curve=False)
    s.wash(P_, "u9-box", "stack", [(-.586, -.288, K), (-.3, -.278), (-.024, -.288, K), (-.032, 0.0), (-.024, .288, K), (-.3, .28), (-.586, .288, K), (-.578, 0.0)], *INK["steel"][1:], 3.1)
    s.wash(P_, "u9-tail", "stack", [(-.3, .112), (-.22, .08), (-.19, -.01), (-.215, -.1), (-.205, -.24), (-.23, -.335, K), (-.3, -.31), (-.37, -.34, K), (-.392, -.22), (-.385, -.1), (-.412, 0.0), (-.38, .08)], *INK["flex"][1:], 3.2, role="texture")
    s.glaze(P_, "d1-under", D1, [(.02, -.292, K), (.59, -.292, K), (.59, .292, K), (.02, .292, K)], *INK["face"][1:], 3.4, curve=False)
    s.wash(P_, "d1-box", D1, [(.024, -.288, K), (.3, -.279), (.586, -.288, K), (.577, 0.0), (.586, .288, K), (.3, .278), (.024, .288, K), (.032, 0.0)], *INK["steel"][1:], 3.5)
    lid = [(.2, -.25), (.42, -.264), (.562, -.262, K), (.56, -.02), (.52, .08), (.48, -.09), (.36, -.19)]
    s.glaze(P_, "d1-touch", D1, lid, *INK["steel2"][1:], 3.6)
    s.glaze(P_, "d1-throat", D1, ring(.29, .02, [.098, .102, .096, .1, .098, .103]), *INK["blade"][1:], 3.7)
    rise(p, "u9-box", "stack", "steel", (-.3, .768, 0.0, .284, .287, 12), (-.303, .84, .003, .288, .291, 12), (-.3, .912, 0.0, .282, .285, 12))
    pipe(p, "u9-remnant", "stack", "flex", -.3, 0.0, .9, .966, .11, .072, role="texture")
    tail(p, "u9-tail", "flex", [(-.3, .93, -.095, .022, .07), (-.298, .924, -.22, .02, .08), (-.297, .912, -.305, .022, .084), (-.299, .86, -.322, .02, .08), (-.302, .782, -.324, .014, .06)], role="texture")
    rise(p, "d1-box", D1, "steel", (.3, .768, 0.0, .284, .287, 12), (.303, .84, -.002, .288, .291, 12), (.3, .912, 0.0, .282, .285, 12))
    pipe(p, "d1-spigot", D1, "steel", .3, 0.0, .9, .95, .107, .078)
    rise(p, "d1-throat", D1, "blade", (.3, .9, 0.0, .084, .084), (.3, .926, 0.0, .084, .084), role="texture")
    press(p, "d1-touch", D1, "steel2", "zx", swap(lid), .905, .926)
    press(p, "d1-flank", D1, "steel2", "xy", [(.24, .8), (.46, .796), (.56, .82), (.566, .89), (.48, .862), (.34, .84)], -.308, -.284)
    press(p, "d1-blades", D1, "blade", "zx", swap(ring(.3, 0.0, [.2, .206, .197, .204, .2, .207, .198, .203])), .758, .77, holes=[swap(ring(.3, 0.0, [.08, .084, .078, .082, .08, .084, .079, .083]))])
    for z, n in ((-.25, "right"), (.25, "left")):
        p.branch(f"hanger-rear-{n}", HR, "steel2", (1.7, 3.3, 4.2), (.088, .93, z, .02), (.31, .934, z * 1.02, .02), (.524, .93, z, .02))
        p.branch(f"hanger-front-{n}", HF, "steel2", (1.71, 3.31, 4.21), (.512, .93, z * .8, .02), (.29, .927, z * .82, .02), (.076, .93, z * .8, .02))
    s.wash(E_, "duct-collar", DUCT, [(.19, .78, K), (.41, .78, K), (.404, .884, K), (.196, .884, K)], *INK["flex"][1:], .9, role="texture")
    s.wash(F_, "duct-collar", DUCT, [(-.11, .78, K), (.11, .78, K), (.104, .884, K), (-.104, .884, K)], *INK["flex"][1:], 2.9, role="texture")
    s.wash(P_, "duct-collar", DUCT, ring(.3, 0.0, [.11, .106, .112, .107, .11, .106]), *INK["flex"][1:], 2.9, role="texture")
    pipe(p, "duct-collar", DUCT, "flex", .3, 0.0, .78, .884, .11, .075, role="texture")

    s.wash(E_, "ceiling-grid", GRID, [(-.59, .752, K), (0.0, .76), (.59, .752, K), (.592, .812, K), (0.0, .803), (-.592, .812, K)], *INK["face"][1:], 2, role="texture")
    s.wash(F_, "ceiling-grid", GRID, [(-.3, .752, K), (0.0, .76), (.3, .752, K), (.302, .812, K), (0.0, .803), (-.302, .812, K)], *INK["face"][1:], 3.5, role="texture")
    s.wash(P_, "ceiling-grid", GRID, [(-.59, -.33, K), (.59, -.33, K), (.59, .33, K), (-.59, .33, K)], *INK["face"][1:], 2, holes=[[(-.53, -.27, K), (-.53, .27, K), (-.03, .27, K), (-.03, -.27, K)], [(.03, -.27, K), (.03, .27, K), (.53, .27, K), (.53, -.27, K)]])
    press(p, "ceiling-grid", GRID, "face", "zx", [(-.322, -.59), (0.0, -.594), (.322, -.59), (.325, 0.0), (.322, .59), (0.0, .594), (-.322, .59), (-.325, 0.0)], .754, .81, role="body", holes=[[(-.27, -.54), (-.27, -.03), (.27, -.03), (.27, -.54)], [(-.27, .03), (-.27, .54), (.27, .54), (.27, .03)]], smooth=False)

    faces = [(-.59, .17, K), (0.0, .18), (.59, .17, K), (.597, .45), (.59, .76, K), (0.0, .752), (-.59, .76, K), (-.597, .47)]
    shade = [(-.08, .2), (.3, .19), (.555, .2, K), (.56, .5), (.53, .64), (.5, .38), (.38, .27), (.1, .235)]
    suns = [ring(-.3, .47, [.2, .207, .198, .205, .2, .197, .184, .176, .19, .203, .206, .199]), ring(.3, .468, [.206, .198, .204, .197, .206, .2, .205, .198])]
    hubs = [ring(-.3, .47, [.08, .084, .077, .082, .08, .085]), ring(.3, .468, [.083, .078, .084, .08, .082, .078])]
    s.wash(E_, "faces", "stack", faces, *INK["face"][1:], 3)
    s.glaze(E_, "faces-touch", "stack", shade, *INK["face2"][1:], 3.1)
    isles(s, E_, "blades", "stack", [*suns, *hubs], "blade", 3.3)
    s.pencil(E_, "faces-joint", "stack", [(.002, .19), (-.004, .46), (.003, .745)], 3.2)
    for side, (lo, hi, tl, th) in (("near", (-.3665, -.35, -.392, -.364)), ("far", (.35, .3665, .364, .392))):
        press(p, f"faces-{side}", "stack", "face", "xy", faces, lo, hi, role="body")
        press(p, f"faces-touch-{side}", "stack", "face2", "xy", shade, tl + (.01 if side == "near" else 0), th - (0 if side == "near" else .01))
        for k in (0, 1):
            press(p, f"blades-{side}-{k}", "stack", "blade", "xy", suns[k], tl, th, holes=[hubs[k]])
    isles(s, F_, "rows", "stack", [[(-.35, .172, K), (-.225, .172, K), (-.219, .46), (-.225, .756, K), (-.35, .756, K), (-.356, .46)], [(-.142, .172, K), (0.0, .178), (.142, .172, K), (.149, .47), (.142, .756, K), (0.0, .75), (-.142, .756, K), (-.149, .47)], [(.225, .172, K), (.35, .172, K), (.356, .47), (.35, .756, K), (.225, .756, K), (.219, .47)]], "steel", 2, role="body")
    s.glaze(F_, "rows-touch", "stack", [(.24, .19), (.336, .188, K), (.34, .5), (.326, .68), (.3, .42)], *INK["steel2"][1:], 2.1)
    isles(s, P_, "rows", "stack", [[(-.58, a, K), (0.0, a + .005), (.58, a, K), (.58, b, K), (0.0, b - .005), (-.58, b, K)] for a, b in ((-.352, -.225), (-.142, .142), (.225, .352))], "steel", 1, role="texture")
    s.glaze(P_, "rows-touch", "stack", [(.18, -.128), (.5, -.13), (.57, -.12), (.572, .06), (.5, -.05), (.36, -.09)], *INK["steel2"][1:], 1.1)
    for k, (z, h) in enumerate(((-.289, .062), (0.0, .143), (.289, .062))):
        rise(p, f"row-{k}", "stack", "steel", (0.0, .172, z, .584, h, 12), (.003, .46, z, .588, h + .003, 12), (0.0, .756, z, .582, h, 12))
    press(p, "rows-touch", "stack", "steel2", "yz", [(.19, .24), (.188, .336, K), (.5, .34), (.68, .326), (.42, .3)], .575, .604)

    s.wash(P_, "floor-boards", "crate", [(-.58, -.38, K), (.58, -.38, K), (.58, .38, K), (-.58, .38, K)], *INK["board"][1:], .5, role="texture")
    box(p, "floor-boards", "crate", "board", (1.17, .03, .76), (0.0, .158, 0.0), round=.01)
    along, across, levels = [(-.59, -.59), (-.3, -.293), (.006, -.004), (.3, .307), (.59, .59)], [(-.385, -.385), (.004, -.005), (.385, .385)], [(.14, .14), (.352, .345), (.752, .758), (.94, .94)]
    net(s, E_, "mesh-near", along, levels, 5)
    net(s, F_, "mesh-front", across, levels, 5)
    lattice(p, "mesh-near", "xy", along, levels, .022, -.411, -.392)
    lattice(p, "mesh-far", "xy", along, levels, .022, .392, .411)
    lattice(p, "mesh-front", "yz", across, levels, .022, .594, .613)
    lattice(p, "mesh-rear", "yz", across, levels, .022, -.613, -.594)

    s.wash(E_, "frame", "crate", [(-.604, 0.0, K), (-.47, 0.0, K), (-.452, .094, K), (0.0, .102), (.452, .094, K), (.47, 0.0, K), (.604, 0.0, K), (.62, .1, K), (.627, .5), (.62, .97, K), (0.0, .962), (-.62, .97, K), (-.627, .5), (-.62, .1, K)], *INK["steel"][1:], 6,
           holes=[[(-.562, .16, K), (0.0, .166), (.562, .16, K), (.562, .536, K), (0.0, .54), (-.562, .536, K)], [(-.562, .596, K), (0.0, .592), (.562, .596, K), (.562, .912, K), (0.0, .906), (-.562, .912, K)]])
    drop = [(.1, .112, K), (.46, .106), (.6, .11), (.612, .3), (.606, .56, K), (.584, .36), (.568, .15), (.34, .146)]
    s.glaze(E_, "frame-touch", "crate", drop, *INK["steel2"][1:], 6.1)
    rust = [(-.598, .02), (-.5, .012), (-.485, .06), (-.54, .09), (-.57, .16), (-.606, .13)]
    s.glaze(E_, "frame-rust", "crate", rust, *INK["rust"][1:], 6.2)
    s.wash(F_, "frame", "crate", [(-.4175, 0.0, K), (-.305, 0.0, K), (-.3, .094, K), (0.0, .102), (.3, .094, K), (.305, 0.0, K), (.4175, 0.0, K), (.424, .5), (.4175, .97, K), (0.0, .962), (-.4175, .97, K), (-.424, .5)], *INK["steel"][1:], 6, holes=[[(-.36, .16, K), (0.0, .166), (.36, .16, K), (.36, .912, K), (0.0, .906), (-.36, .912, K)]])
    drop_f = [(.02, .112, K), (.3, .106), (.4, .11), (.411, .34), (.404, .6, K), (.382, .38), (.366, .15), (.18, .146)]
    s.glaze(F_, "frame-touch", "crate", drop_f, *INK["steel2"][1:], 6.1)
    s.glaze(F_, "frame-rust", "crate", [(-.41, .02), (-.32, .012), (-.316, .06), (-.36, .1), (-.41, .12)], *INK["rust"][1:], 6.2)
    s.wash(P_, "frame", "crate", [(-.62, -.4175, K), (0.0, -.424), (.62, -.4175, K), (.627, 0.0), (.62, .4175, K), (0.0, .424), (-.62, .4175, K), (-.627, 0.0)], *INK["steel"][1:], 6, holes=[[(-.566, -.364, K), (-.566, .364, K), (.566, .364, K), (.566, -.364, K)]])
    s.glaze(P_, "frame-touch", "crate", [(.05, -.412, K), (.612, -.408, K), (.614, .06, K), (.592, -.06), (.578, -.374, K), (.32, -.38)], *INK["steel2"][1:], 6.1)
    for k, (x, z) in enumerate(((-.536, -.362), (.536, -.362), (-.536, .362), (.536, .362))):
        rise(p, f"foot-{k}", "crate", "steel", (x, 0.0, z, .068, .055, 8), (x, .102, z, .084, .056, 8))
    for name, w, lo, hi in (("base-frame", .056, .096, .16), ("rim", .054, .912, .97)):
        press(p, name, "crate", "steel", "zx", [(-.4175, -.62), (0.0, -.626), (.4175, -.62), (.423, 0.0), (.4175, .62), (0.0, .626), (-.4175, .62), (-.423, 0.0)], lo, hi, role="body", holes=[[(-.4175 + w, -.62 + w), (-.4175 + w, .62 - w), (.4175 - w, .62 - w), (.4175 - w, -.62 + w)]], smooth=False)
    for k, (x, z) in enumerate(((-.591, -.3885), (.591, -.3885), (-.591, .3885), (.591, .3885))):
        box(p, f"post-{k}", "crate", "steel", (.058, .78, .058), (x, .54, z), round=.012)
    box(p, "rail", "crate", "steel", (1.15, .058, .034), (0.0, .566, -.4), round=.01)
    press(p, "frame-touch", "crate", "steel2", "xy", drop, -.437, -.41)
    press(p, "frame-side", "crate", "steel2", "yz", swap(drop_f), .612, .64)
    press(p, "frame-rust", "crate", "rust", "xy", rust, -.44, -.408)
    s.glaze(E_, "sign", "crate", [(-.135, .186, K), (.13, .19, K), (.134, .345, K), (-.13, .342, K)], *INK["steel"][1:], 7)
    press(p, "sign", "crate", "steel", "xy", [(-.135, .186), (.13, .19), (.134, .345), (-.13, .342)], -.424, -.404, smooth=False)
    pool(p, {f"hanger-{a}-{b}" for a in ("rear", "front") for b in ("left", "right")})


def s500(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.8, .01), (.2, .03), (.98, -.02), (.7, -.17), (-.6, -.15)])
    s.ground(F_, "ground", ROOT, [(-.58, .01), (.1, .03), (.76, -.02), (.5, -.17), (-.42, -.15)])
    s.ground(P_, "ground", ROOT, [(.1, -.4), (.62, -.41), (.64, .02), (.9, -.2), (.82, -.66), (.3, -.68)])
    s.wash(E_, "d1-block", D1, [(.01, .766, K), (.59, .766, K), (.6, .95), (.3, .93), (.0, .95)], *INK["steel"][1:], 1, role="texture")
    s.wash(E_, "ceiling-grid", GRID, [(-.55, .756, K), (.55, .756, K), (.55, .84, K), (-.55, .84, K)], *INK["face2"][1:], .8, role="texture")
    s.wash(E_, "frame", "crate", [(-.62, .1, K), (0.0, .12), (.62, .1, K), (.634, .5), (.62, .97, K), (0.0, .95), (-.62, .97, K), (-.634, .55)], *INK["steel"][1:], 2)
    s.wash(E_, "feet", "crate", [(-.61, .11, K), (-.6, 0.0, K), (-.44, 0.0, K), (-.43, .11, K)], *INK["steel2"][1:], 1.9, role="texture", holes=[[(.43, .11, K), (.44, 0.0, K), (.6, 0.0, K), (.61, .11, K)]])
    field = [(-.53, .2, K), (0.0, .22), (.53, .2, K), (.52, .5), (.53, .78, K), (0.0, .76), (-.53, .78, K), (-.52, .46)]
    suns = [ring(-.28, .48, [.18, .19, .17, .185, .16, .188]), ring(.27, .47, [.19, .175, .188, .17, .186, .18])]
    drop = [(-.1, .13, K), (.35, .115), (.585, .13), (.61, .4), (.58, .62, K), (.53, .3), (.3, .2)]
    s.glaze(E_, "faces", "stack", field, *INK["face"][1:], 2.1)
    isles(s, E_, "blades", "stack", suns, "blade", 2.2)
    s.glaze(E_, "frame-touch", "crate", drop, *INK["steel2"][1:], 2.3)

    s.wash(F_, "d1-block", D1, [(-.29, .766, K), (.29, .766, K), (.3, .95), (0.0, .93), (-.3, .95)], *INK["steel"][1:], 1, role="texture")
    s.wash(F_, "ceiling-grid", GRID, [(-.3, .756, K), (.3, .756, K), (.3, .84, K), (-.3, .84, K)], *INK["face2"][1:], .8, role="texture")
    s.wash(F_, "frame", "crate", [(-.4175, 0.0, K), (0.0, .02), (.4175, 0.0, K), (.43, .5), (.4175, .97, K), (0.0, .95), (-.4175, .97, K), (-.43, .5)], *INK["steel"][1:], 2)
    isles(s, F_, "gaps", "stack", [[(-.27, .24), (-.12, .23), (-.11, .5), (-.13, .72), (-.26, .71), (-.28, .46)], [(.1, .23), (.25, .24), (.26, .48), (.24, .71), (.11, .72), (.09, .5)]], "face", 2.1)
    s.glaze(F_, "frame-touch", "crate", [(-.02, .05, K), (.25, .03), (.39, .05), (.405, .4), (.37, .66, K), (.32, .3), (.17, .15)], *INK["steel2"][1:], 2.3)

    s.wash(P_, "frame", "crate", [(-.62, -.4175, K), (0.0, -.43), (.62, -.4175, K), (.632, 0.0), (.62, .4175, K), (0.0, .43), (-.62, .4175, K), (-.632, 0.0)], *INK["steel"][1:], 1)
    s.glaze(P_, "faces", "stack", [(-.52, -.32, K), (.52, -.32, K), (.51, 0.0), (.52, .32, K), (-.52, .32, K), (-.51, 0.0)], *INK["face"][1:], 1.1)
    s.wash(P_, "ceiling-grid", GRID, [(-.55, -.3, K), (.55, -.3, K), (.55, .3, K), (-.55, .3, K)], *INK["face2"][1:], .9, role="texture")
    s.wash(P_, "u9-block", "stack", [(-.55, -.27, K), (-.06, -.26, K), (-.05, .02), (-.06, .27, K), (-.55, .26, K), (-.56, 0.0)], *INK["steel"][1:], 2, role="texture")
    s.wash(P_, "d1-block", D1, [(.06, -.26, K), (.55, -.27, K), (.56, 0.0), (.55, .26, K), (.06, .27, K), (.05, 0.0)], *INK["steel"][1:], 2.1, role="texture")
    isles(s, P_, "u9-throat", "stack", [ring(-.3, .0, [.12, .11, .125, .112, .12])], "blade", 2.2)
    isles(s, P_, "d1-throat", D1, [ring(.3, .02, [.115, .125, .11, .12, .115])], "blade", 2.2)
    s.glaze(P_, "frame-touch", "crate", [(0.0, -.36, K), (.35, -.4), (.6, -.39), (.605, .1, K), (.56, .02), (.54, -.3), (.25, -.32)], *INK["steel2"][1:], 2.4)

    p.add(cut("frame", "crate", GS, "ultramarine-pale", [(-.4175, -.02), (0.0, -.032), (.4175, -.02), (.43, .6), (.4175, 1.22), (0.0, 1.232), (-.4175, 1.22), (-.43, .6)], "zx", -.06, .81, tone=.88, holes=[[(-.34, .06), (-.34, 1.14), (.34, 1.14), (.34, .06)]]))
    rise(p, "stack", "stack", "face2", (0.0, .11, 0.0, .55, .35, 10), (.004, .4, .003, .555, .355, 10), (0.0, .74, 0.0, .54, .34, 10), role="texture")
    for k, x in enumerate((-.52, .52)):
        rise(p, f"skid-{k}", "crate", "steel2", (x, 0.0, 0.0, .08, .4175, 8), (x, .11, 0.0, .09, .4175, 8), role="texture")
    for side, lo, hi in (("near", -.432, -.41), ("far", .41, .432)):
        press(p, f"faces-{side}", "stack", "face", "xy", field, lo, hi)
        for k in (0, 1):
            press(p, f"blades-{side}-{k}", "stack", "blade", "xy", suns[k], lo - (.02 if side == "near" else 0), hi + (0 if side == "near" else .02))
    press(p, "frame-touch", "crate", "steel2", "xy", drop, -.45, -.41)
    press(p, "frame-side", "crate", "steel2", "yz", swap([(-.02, .13, K), (.25, .12), (.39, .13), (.405, .4), (.37, .66, K), (.32, .34), (.17, .22)]), .615, .655)
    rise(p, "u9-block", "stack", "steel", (-.3, .766, 0.0, .24, .28, 8), (-.302, .86, .003, .245, .285, 8), (-.3, .945, 0.0, .235, .275, 8), role="texture")
    rise(p, "d1-block", D1, "steel", (.3, .766, 0.0, .26, .28, 8), (.303, .86, -.003, .265, .285, 8), (.3, .945, 0.0, .255, .275, 8), role="texture")
    rise(p, "u9-throat", "stack", "flex", (-.3, .93, 0.0, .115, .115), (-.3, .966, 0.0, .11, .11), role="texture")
    rise(p, "d1-throat", D1, "blade", (.3, .93, 0.0, .115, .115), (.3, .96, 0.0, .11, .11), role="texture")
    press(p, "ceiling-grid", GRID, "face2", "zx", [(-.31, -.55), (.31, -.55), (.31, .55), (-.31, .55)], .756, .83, holes=[[(-.235, -.475), (-.235, -.04), (.235, -.04), (.235, -.475)], [(-.235, .04), (-.235, .475), (.235, .475), (.235, .04)]], smooth=False)
    pipe(p, "duct-collar", DUCT, "flex", .3, 0.0, .776, .884, .115, .06, role="texture")
    for z, n in ((-.225, "right"), (.225, "left")):
        p.branch(f"hanger-rear-{n}", HR, "steel2", (.95, .95, 2.05), (.09, .895, z, .05), (.31, .899, z * 1.03, .05), (.52, .895, z, .05))
        p.branch(f"hanger-front-{n}", HF, "steel2", (.94, .94, 2.04), (.51, .895, z * .84, .05), (.29, .892, z * .86, .05), (.08, .895, z * .84, .05))
    pool(p, {f"hanger-{a}-{b}" for a in ("rear", "front") for b in ("left", "right")})


SHEETS = [
    (50, s50,
     [("Two bare-paper faces behind loose pencil mesh, each with a dark sun of 24 blades round a pale hub, one blade missing low on the left; round them the pale ultramarine box with neutral pools in the right post, sill and foot, and a dark torn duct end hanging over the lying box.", "Zwei blanke Papierflächen hinter lockerem Bleistiftgitter, jede mit einer dunklen Sonne aus 24 Lamellen um eine helle Nabe, eine Lamelle fehlt unten links; darum die helle Ultramarin-Box mit neutralen Farbseen in rechtem Pfosten, Schwelle und Fuß, und ein dunkles zerrissenes Rohrende, das über den liegenden Kasten hängt."),
      ("Hanger rods 15 mm (0.3 mm on paper) instead of 8 mm, face plates seen on edge 16 mm instead of 8 mm; blades spread from 16 to 25 mm toward the tip.", "Abhängestäbe 15 mm (0,3 mm auf dem Papier) statt 8 mm, Frontplatten von der Kante 16 mm statt 8 mm; Lamellen verbreitern sich zur Spitze von 16 auf 25 mm."),
      ("Every second wire of the mesh is drawn, as one set of pencil strokes per wall; the blades of a diffuser are one star that runs together at the foot; frame, feet and flap are one wash with two reserved openings.", "Jeder zweite Draht des Gitters ist gezeichnet, als ein Satz Bleistiftstriche je Wand; die Lamellen eines Auslasses sind ein Stern, der am Fuß zusammenläuft; Rahmen, Füße und Klappe sind eine Lavierung mit zwei ausgesparten Öffnungen."),
      ("Latches, folded edges and screws of the faces, the far mesh, the crossbar in the spigot.", "Verschlüsse, Kantungen und Schrauben der Frontplatten, das hintere Gitter, der Quersteg im Stutzen.")],
     [("An open frame of posts, rim and base with four thin mesh walls; inside, eight boxes with paper faces and dark stars, above them two lids with open spigots, neutral shells low on the right and a flattened dark duct end bent over the edge.", "Ein offener Rahmen aus Pfosten, Rand und Grundrahmen mit vier dünnen Gitterwänden; darin acht Kästen mit Papierflächen und dunklen Sternen, darüber zwei Deckel mit offenen Stutzen, neutrale Schalen unten rechts und ein flachgedrücktes dunkles Rohrende, über die Kante gebogen."),
      ("As the 1:50 drawing; mesh wires 8 mm at 100 mm, second-touch bodies 4 to 9 mm proud.", "Wie die Zeichnung 1:50; Gitterdrähte 8 mm im Abstand von 100 mm, Körper des zweiten Auftrags 4 bis 9 mm vor."),
      ("Each mesh wall is one cut sheet with swayed openings; the two inner face plates of a pair are one; the standing spigots are closed because they abut.", "Jede Gitterwand ist ein geschnittenes Blatt mit schwankenden Öffnungen; die zwei inneren Frontplatten eines Paars sind eine; die stehenden Stutzen sind geschlossen, weil sie aneinanderstoßen."),
      ("Blades of the hidden inner faces, rivets, rib strokes, the ground wash.", "Lamellen der verdeckten inneren Flächen, Nieten, Rippenstriche, die Bodenlavierung.")]),
    (100, s100,
     [("Two paper faces with a broad-bladed sun each, a gap where one blade is missing, a few pencil wires, the box as a pale frame with a dark right post; one rust bloom on the left foot, the dark duct end above.", "Zwei Papierflächen mit je einer Sonne aus breiten Lamellen, eine Lücke, wo eine fehlt, wenige Bleistiftdrähte, die Box als heller Rahmen mit dunklem rechtem Pfosten; eine Rostblüte am linken Fuß, darüber das dunkle Rohrende."),
      ("Hanger rods 26 mm and rim 32 mm in plan (0.3 mm on paper); 12 blades of 26 to 52 mm stand for 24.", "Abhängestäbe 26 mm und Rand im Grundriss 32 mm (0,3 mm auf dem Papier); 12 Lamellen von 26 bis 52 mm stehen für 24."),
      ("One wire in four; the floor is one ochre stroke; only two of the four box ends carry a second wash.", "Ein Draht von vieren; der Boden ist ein Ockerstrich; nur zwei der vier Kastenenden tragen einen zweiten Auftrag."),
      ("Lugs, screw caps, rivets, dust on the faces, ribs of the duct.", "Aufhängelaschen, Schraubkappen, Nieten, Staub auf den Flächen, Rippen des Rohrs.")],
     [("The open mesh box with one floor deck, eight standing boxes, two lying ones with open spigots, twelve-bladed stars standing proud of the paper faces and one bent duct strip.", "Die offene Gitterbox mit einem Bodendeck, acht stehenden Kästen, zwei liegenden mit offenen Stutzen, zwölfstrahligen Sternen vor den Papierflächen und einem gebogenen Rohrstreifen."),
      ("As the 1:100 drawing; mesh wires 13 mm at 200 mm, second-touch bodies 8 to 13 mm proud.", "Wie die Zeichnung 1:100; Gitterdrähte 13 mm im Abstand von 200 mm, Körper des zweiten Auftrags 8 bis 13 mm vor."),
      ("The torn duct end is one tapering strip; the flap frame is one cut sheet.", "Das zerrissene Rohrende ist ein sich verjüngender Streifen; der Klappenrahmen ist ein geschnittenes Blatt."),
      ("Lugs, caps, the rust of the end view, the ground wash.", "Laschen, Kappen, der Rost der Vorderansicht, die Bodenlavierung.")]),
    (200, s200,
     [("One pale frame round one paper field with two dark rings, a grey lid with its spigot above, one long neutral drop from sill to right post and one rust touch at the left foot.", "Ein heller Rahmen um ein Papierfeld mit zwei dunklen Ringen, darüber ein grauer Deckel mit Stutzen, ein langer neutraler Tropfen von der Schwelle zum rechten Pfosten und ein Rosttupfer am linken Fuß."),
      ("Posts and rim 58 mm (0.3 mm on paper), grid bars 60 mm, hanger rods 40 mm.", "Pfosten und Rand 58 mm (0,3 mm auf dem Papier), Rasterstäbe 60 mm, Abhängestäbe 40 mm."),
      ("The blades are one ring per face, dented where the blade is missing; the two faces are one wash with a pencil joint; duct remnant and torn end are one dark shape.", "Die Lamellen sind ein Ring je Fläche, eingedellt, wo die Lamelle fehlt; die zwei Flächen sind eine Lavierung mit Bleistiftfuge; Rohrrest und zerrissenes Ende sind eine dunkle Form."),
      ("Single blades, flap frame, floor in the elevations, label, dust.", "Einzelne Lamellen, Klappenrahmen, Boden in den Ansichten, Etikett, Staub.")],
     [("A hollow frame with a few broad wires over three standing masses with paper faces and proud dark rings, two pillow boxes on top, one with an open spigot, one with the duct end.", "Ein hohler Rahmen mit wenigen breiten Drähten über drei stehenden Massen mit Papierflächen und vorstehenden dunklen Ringen, oben zwei Kissenkästen, einer mit offenem Stutzen, einer mit dem Rohrende."),
      ("As the 1:200 drawing; mesh wires 22 mm at about 300 mm, second-touch bodies 18 to 28 mm proud.", "Wie die Zeichnung 1:200; Gitterdrähte 22 mm im Abstand von etwa 300 mm, Körper des zweiten Auftrags 18 bis 28 mm vor."),
      ("The two middle rows are one mass; the grid is one cut frame with two fields.", "Die zwei mittleren Reihen sind eine Masse; das Raster ist ein geschnittener Rahmen mit zwei Feldern."),
      ("Single blades, spigots of the standing diffusers, the ground wash.", "Einzelne Lamellen, Stutzen der stehenden Auslässe, die Bodenlavierung.")]),
    (500, s500,
     [("A pale blue blot with the only pencil line, a paper field in it with two dark drops, one neutral sweep low on the right.", "Ein hellblauer Fleck mit der einzigen Bleistiftlinie, darin ein Papierfeld mit zwei dunklen Tropfen, ein neutraler Schwung unten rechts."),
      ("Feet 160 mm wide, the blade drops 360 mm across, throats 235 mm (0.3 mm on paper and more); hanger rods 100 mm (0.2 mm on paper) instead of 8 mm.", "Füße 160 mm breit, die Lamellentropfen 360 mm weit, Hälse 235 mm (0,3 mm auf dem Papier und mehr); Abhängestäbe 100 mm (0,2 mm auf dem Papier) statt 8 mm."),
      ("The mesh is part of the pale wash; a diffuser is a drop on paper from the side and a square with a dark dot from above; each hanger rod is one neutral brush line without pencil, folded into the lying diffuser when stored and standing over it when reinstalled.", "Das Gitter ist Teil der hellen Lavierung; ein Auslass ist von der Seite ein Tropfen auf Papier, von oben ein Quadrat mit dunklem Punkt; jeder Abhängestab ist ein neutraler Pinselstrich ohne Bleistift, gelagert in den liegenden Auslass gelegt und eingebaut über ihm stehend."),
      ("Mesh, rail, duct piece, rust, every pencil detail.", "Gitter, Riegel, Rohrstück, Rost, jedes Bleistiftdetail.")],
     [("A hollow ring on two dark skids, open at the top with the two lying diffusers in it; paper panels with proud dark lenses on both long sides, neutral bodies low on the right.", "Ein hohler Ring auf zwei dunklen Kufen, oben offen mit den zwei liegenden Auslässen darin; Papierfelder mit vorstehenden dunklen Linsen auf beiden Längsseiten, neutrale Körper unten rechts."),
      ("As the 1:500 drawing; walls 78 mm, second-touch bodies 30 to 40 mm proud, hanger rods 100 mm.", "Wie die Zeichnung 1:500; Wände 78 mm, Körper des zweiten Auftrags 30 bis 40 mm vor, Abhängestäbe 100 mm."),
      ("The mesh walls are closed; the faces lie on them because the mesh is transparent.", "Die Gitterwände sind geschlossen; die Frontplatten liegen darauf, weil das Gitter durchsichtig ist."),
      ("Mesh, posts, rust, the ground dash.", "Gitter, Pfosten, Rost, der Bodenstrich.")]),
]
only = [int(a) for a in sys.argv[1:]]
for scale, artist, drawn, modelled in SHEETS:
    if only and scale not in only: continue
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
