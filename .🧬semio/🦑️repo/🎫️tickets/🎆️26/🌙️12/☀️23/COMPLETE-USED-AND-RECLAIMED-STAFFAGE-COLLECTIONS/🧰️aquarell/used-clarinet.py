"""🎷 Used B flat clarinet in five parts in its open double case in aquarell at 1:50, 1:100, 1:200 and 1:500: grenadilla in neutral tint with a sepia touch, silver keys as reserved paper, bare nickel silver as ochre drops, the worn case in pale neutral tint and the plush as a pale alizarin field with full alizarin in the empty recesses of the missing A clarinet. Every number is placed by hand."""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.realpath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import math
import board
from board import E_, F_, P_, ALL, LIMB, text, soft, lathe
from c_kit import IDENT
from garden import Garden, orient

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🪑️objects/used-clarinet", "floor"
EF, EP, FP = (E_, F_), (E_, P_), (F_, P_)
CASE, LID = "case-ply-leatherette", -0.2125
INK = {"shell": (CASE, "neutral-tint-pale", .85), "shell2": (CASE, "neutral-tint", .6), "shell3": (CASE, "sepia", .5), "paper": (CASE, "paper", .95), "scuff": ("leatherette-scuffed", "burnt-sienna-pale", .85), "ghost": ("leatherette-scuffed", "paper", .95), "scrap": ("paper-label", "burnt-sienna", .6),
       "plush": ("plush-lining", "alizarin-pale", .85), "plush2": ("plush-lining", "alizarin", .65), "label": ("paper-label", "paper", .95),
       "nickel": ("nickel-hardware", "paper", .95), "nickel2": ("nickel-hardware", "shadow-blue", .7), "leather": ("handle-leather", "sepia", .5), "tape": ("cloth-tape", "paper", .95),
       "wood": ("grenadilla", "neutral-tint", .65), "wood2": ("grenadilla", "sepia", .5), "polish": ("grenadilla-polished", "burnt-sienna", .6), "ebonite": ("ebonite", "neutral-tint", .65), "ebonite2": ("ebonite", "sepia", .5), "bite": ("ebonite", "neutral-tint-pale", .85),
       "silver": ("silver-plate-worn", "paper", .95), "silver2": ("silver-plate-worn", "shadow-blue", .75), "bare": ("nickel-silver-bare", "yellow-ochre", .7), "cork": ("cork-greased", "burnt-sienna", .65), "reed": ("cane-reed", "yellow-ochre-pale", .9),
       "tube": ("pp-tube", "paper", .95), "tube2": ("pp-tube", "shadow-blue", .7), "swab": ("cotton-swab", "yellow-ochre-pale", .9), "swab2": ("cotton-swab", "yellow-ochre", .65),
       "gl": ("plush-lining", "graphite", .35), "gc": (CASE, "graphite", .35), "gs": ("cotton-swab", "graphite", .35), "gt": ("paper-label", "graphite", .35)}
NOTES = text("Used B flat clarinet lying in five parts in an open double case, painted wet: grenadilla and ebonite are neutral tint with sepia on the shadow side, the silver keywork is reserved paper with ochre drops where the plating is worn through, the tenon corks are burnt sienna, the leatherette is a pale neutral wash with neutral tint over the shadow half, and the plush, whose hue the asset does not name, is chosen as pale alizarin with full alizarin in the empty recesses of the missing A clarinet.",
             "Gebrauchte B-Klarinette, in fünf Teilen in einem offenen Doppeletui liegend, nass gemalt: Grenadill und Ebonit sind Neutraltinte mit Sepia auf der Schattenseite, die silbernen Klappen sind ausgespartes Papier mit Ockertropfen, wo die Versilberung durchgerieben ist, die Zapfenkorken sind gebrannte Siena, das Kunstleder ist eine helle neutrale Lavierung mit Neutraltinte über der Schattenhälfte, und der Plüsch, dessen Farbton das Asset nicht nennt, ist als helles Alizarin gewählt, mit vollem Alizarin in den leeren Mulden der fehlenden A-Klarinette.")


def lay(p, id, bone, ink, z, sections, q, views, solid, role):
    """🖌️ One soft body through placed sections in the frame of its bone, for the drawing and the model at once."""
    material, swatch, tone = p.palette[ink]
    if views: p._loft(id, bone, sections, q, swatch, tone, z, role, views)
    if solid: p.add(soft(id, bone, material, swatch, sections, rot=q, tone=tone, role=role))


def mass(p, id, bone, ink, z, *rings, views=ALL, solid=True, role="body"):
    """☁️ A body through level world rings (x, y, z, half x, half z[, exponent]) stacked upward."""
    f = p.s.bones[bone]["frame"]
    lay(p, id, bone, ink, z, [(*p.local(bone, r[:3]), *r[3:]) for r in rings], orient([[f[a][0], -f[a][2], f[a][1]] for a in "uvw"]), views, solid, role)


def leaf(p, id, ink, z, *rings, views=ALL, solid=True, role="body"):
    """📖 A body of the lid through rings (x, depth from the open side, way from the hinge, half x, half depth[, exponent]), placed from the free edge down to the hinge."""
    lay(p, id, "lid", ink, z, [(x - LID, v, -w, *rest) for x, v, w, *rest in rings], IDENT, views, solid, role)


def turned(p, id, bone, ink, z, *rings, views=ALL, solid=True, role="body"):
    """🪵 A turned part through rings (u, radius) or (u, v, w, half v, half w) along its bone."""
    lay(p, id, bone, ink, z, [r if len(r) > 2 else (r[0], 0, 0, r[1], r[1]) for r in rings], LIMB, views, solid, role)


def sway(rings, steps=3):
    """🌊 Hand-placed rings with `steps` rings laid between each pair by a spline, so an edge sways instead of breaking at every ring."""
    at = lambda i: rings[max(0, min(len(rings) - 1, i))]
    out = []
    for i in range(len(rings) - 1):
        a, b, c, d = at(i - 1), at(i), at(i + 1), at(i + 2)
        for step in range(steps + 1):
            t = step / (steps + 1)
            blend = lambda k: 0.5 * (2 * b[k] + (c[k] - a[k]) * t + (2 * a[k] - 5 * b[k] + 4 * c[k] - d[k]) * t * t + (3 * b[k] - a[k] - 3 * c[k] + d[k]) * t ** 3)
            out.append((blend(0), b[1] + (c[1] - b[1]) * t, b[2] + (c[2] - b[2]) * t, max(blend(3), .001), max(blend(4), .001), *b[5:]))
    return out + [rings[-1]]


def touch(p, id, bone, ink, z, *rings, **more):
    """💧 A second wash without a line."""
    mass(p, id, bone, ink, z, *sway(rings), role="texture", **more)


def fold(p, id, ink, z, *rings, **more):
    """💧 A second wash of the lid without a line."""
    leaf(p, id, ink, z, *sway(rings), role="texture", **more)


def bowed(points, steps=3):
    """🎣 Hand-placed points (x, y, z, half width) with `steps` points laid between each pair by a spline, so a brush line bends instead of breaking."""
    at = lambda i: points[max(0, min(len(points) - 1, i))]
    out = []
    for i in range(len(points) - 1):
        a, b, c, d = at(i - 1), at(i), at(i + 1), at(i + 2)
        for t in (step / (steps + 1) for step in range(steps + 1)):
            out.append(tuple(0.5 * (2 * b[k] + (c[k] - a[k]) * t + (2 * a[k] - 5 * b[k] + 4 * c[k] - d[k]) * t * t + (3 * b[k] - a[k] - 3 * c[k] + d[k]) * t ** 3) for k in range(4)))
    return out + [points[-1]]


def line(p, id, bone, ink, z, *points, views=ALL, solid=True, role="texture", bow=True):
    """🖌️ One brush line through world points (x, y, z, half width)."""
    material, swatch, tone = p.palette[ink]
    if bow and len(points) > 4: points = bowed(points)
    p.tube(id, bone, [(*p.local(bone, q[:3]), q[3], q[3]) for q in points], swatch, material, tone, z, views=views, solid=solid, role=role, tips=False)


def key(p, id, bone, ink, z, *points, **more):
    """🎚️ One brush line through points (u, v, w, half width) of a clarinet part."""
    line(p, id, bone, ink, z, *[(*p.world(bone, q[:3]), q[3]) for q in points], **more)


def cup(p, id, bone, ink, z, at, r, h, **more):
    """🥄 A round key seen from above: centre (u, v, w), radius and half height."""
    x, y, w = p.world(bone, at)
    mass(p, id, bone, ink, z, (x, y - h, w, r * .9, r * .9), (x + r * .03, y, w, r, r * .96), (x, y + h, w, r * .6, r * .6), role="texture", **more)


def under(p, id, bone, views, z, *rings, lay_with=mass):
    """📄 Two layers of bare paper under a wash that must hide what lies behind it."""
    for name in (id, id + "-2"):
        lay_with(p, name, *(() if lay_with is leaf else (bone,)), "paper", z, *rings, views=views, solid=False, role="texture")


def sole(p, z, *rings):
    """🌫️ The second wash under the case, seen when it is carried: rings (x, y, z, half x, half y[, exponent]) placed from the handle towards the hinge."""
    lay(p, "bottom-touch", "case", "shell2", z, [(*p.local("case", r[:3]), *r[3:]) for r in sway(rings)], IDENT, ALL, True, "texture")


def bell(p, z, outer, inner, dark, swab):
    """🔔 The hollow bell: outer and inner profile (u, radius) hand-placed per scale, the dark of the mouth seen from ahead and the sepia shell in the throat."""
    material, swatch, tone = p.palette["wood"]
    turned(p, "bell", "bell", "wood", z, *outer, solid=False)
    loop = [*outer, *inner]
    p.add(lathe("bell", "bell", material, swatch, [*loop, loop[0]], [1, 0, 0], (0, 0, 0), tone=tone))
    turned(p, "bell-mouth", "bell", "wood2", z[1] + .1, *dark, views=(F_,), solid=False, role="texture")
    turned(p, "bell-throat", "bell", "wood2", 0, *swab, views=(), role="texture")


def s50(p):
    s = p.s
    back = [(0.0, .0385, .2885, .2095, .0065, 9), (.001, .0385, .15, .2115, .007, 9), (0.0, .0385, .002, .21, .0065, 9)]
    leaf(p, "lid-top", "shell", (1, 8, 8), *back)
    under(p, "lid-top-paper", "lid", (P_,), 7.9, *back, lay_with=leaf)
    lining = [(0.0, .0295, .279, .197, .0045, 8), (-.001, .0295, .15, .199, .005, 8), (.001, .0295, .012, .197, .0045, 8)]
    under(p, "lid-paper", "lid", EP, (1.1, 0, 8.1), *lining, lay_with=leaf)
    leaf(p, "lid-lining", "plush", (1.2, 7.8, 8.2), *lining)
    fold(p, "lid-fold", "plush2", (1.3, 7.7, 8.3), (.184, .0225, .235, .006, .004, 3), (.182, .0225, .16, .011, .005, 3), (.176, .0225, .092, .016, .005, 3), (.158, .0225, .06, .036, .005, 3), (.085, .0225, .038, .108, .005, 3), (.05, .0225, .02, .138, .004, 3))
    leaf(p, "label", "label", (1.4, 7.6, 8.4), (.131, .0225, .206, .036, .003, 7), (.129, .0225, .182, .039, .0035, 7), (.13, .0225, .156, .037, .003, 7))
    line(p, "label-line", "lid", "gt", (1.5, 7.5, 8.5), *[(x, .062 + .259 * -.0185 + .966 * w, .145 + .966 * .0185 + .259 * w, .0012) for x, w in ((.104, .186), (.13, .188), (.153, .185))], role="detail")
    line(p, "lid-crease", "lid", "gl", (1.4, 7.6, 8.4), *[(x, .062 - .259 * .0235 + .966 * w, .145 + .966 * .0235 + .259 * w, .0012) for x, w in ((-.178, .141), (-.06, .1455), (.07, .142))], role="detail")
    under(p, "lid-hinge-paper", "lid", (P_,), 8.45, (0.0, .022, .0145, .2085, .021, 8), (0.0, .022, .001, .21, .022, 8), lay_with=leaf)
    leaf(p, "lid-rim-hinge", "shell", (1.6, 7.9, 8.5), (0.0, .022, .0145, .2085, .021, 8), (0.0, .022, .001, .21, .022, 8))
    for name, x, views in (("lid-rim-left", -.2055, EP), ("lid-rim-right", .2055, ALL)):
        side = sway([(x, .0225, .289, .0065, .021, 7), (x + .0005, .0225, .21, .007, .0225, 7), (x, .0225, .13, .0065, .0215, 7), (x - .0005, .0225, .06, .007, .0225, 7), (x, .0225, .001, .0065, .0215, 7)])
        if views == ALL: under(p, "lid-side-paper", "lid", (F_,), 8.5, *side, lay_with=leaf)
        leaf(p, name, "shell", (1.7, 8.6, 8.7), *side, views=views)
    free = [(0.0, .0225, .29, .2095, .0215, 8), (-.001, .0225, .283, .2115, .0225, 8), (.001, .0225, .2755, .2095, .0215, 8)]
    under(p, "lid-free-paper", "lid", EP, (1.75, 0, 8.8), *free, lay_with=leaf)
    leaf(p, "lid-rim-free", "shell", (1.8, 7.9, 8.9), *free)
    fold(p, "lid-side-touch", "shell2", (1.9, 8.8, 8.95), (.2135, .036, .26, .003, .004, 2.5), (.214, .032, .19, .0035, .010, 2.5), (.2135, .03, .11, .0035, .0125, 2.5), (.214, .026, .04, .0035, .017, 2.5), (.2135, .024, .008, .003, .016, 2.5))
    fold(p, "lid-back-touch", "shell2", (.9, 7.7, 7.8), (.075, .0455, .276, .12, .002, 2.5), (.11, .0458, .225, .085, .0024, 2.5), (.135, .0458, .16, .06, .0024, 2.5), (.165, .0458, .09, .032, .0024, 2.5), (.186, .0455, .03, .012, .002, 2.5))
    for i, x in enumerate((-.125, .125)):
        leaf(p, f"hasp-{i + 1}", "nickel", (2, 7.9, 9), (x, .009, .2945, .0115, .008, 5), (x, .009, .2885, .012, .0085, 5), role="texture")

    floor = [(0.0, .0018, 0.0, .2095, .1435, 9), (.0005, .01, 0.0, .2115, .1445, 9)]
    under(p, "bottom-paper", "case", EF, .4, *floor)
    mass(p, "bottom", "case", "shell", (.5, .5, 1), *floor)
    sole(p, (.45, .45, .9), (.19, .0022, -.09, .006, .0014, 2.5), (.172, .0022, -.03, .024, .002, 2.5), (.145, .0022, .035, .051, .002, 2.5), (.105, .0022, .09, .091, .002, 2.5), (.07, .0022, .133, .125, .0014, 2.5))
    mass(p, "wall-far", "case", "shell", (0, 2, 5), (0.0, .008, .1385, .2095, .0062, 8), (-.001, .03, .1385, .2115, .0066, 8), (.001, .062, .1385, .21, .0062, 8), views=FP)
    mass(p, "wall-left", "case", "shell", (2, 0, 5), (-.2058, .008, 0.0, .0062, .131, 8), (-.206, .03, .001, .0065, .132, 8), (-.2058, .062, 0.0, .0062, .131, 8), views=EP)
    near = sway([(0.0, 0.0, -.1385, .2095, .0062, 8), (-.001, .022, -.1385, .2118, .0066, 8), (.0015, .044, -.1385, .2095, .0062, 8), (0.0, .062, -.1385, .2112, .0064, 8)])
    end = sway([(.2058, 0.0, 0.0, .0062, .1425, 8), (.206, .022, .001, .0065, .1445, 8), (.2058, .044, -.001, .0062, .1425, 8), (.2058, .062, 0.0, .0063, .144, 8)])
    under(p, "near-paper", "case", EP, (6.8, 0, 5.05), *near)
    under(p, "end-paper", "case", (F_,), 6.8, *end)
    mass(p, "wall-right", "case", "shell", (6, 7, 5), *end)
    mass(p, "wall-near", "case", "shell", (7, 6, 5.1), *near)
    touch(p, "near-touch", "case", "shell2", (7.2, 6, 5.2), (.055, .005, -.1455, .148, .003, 2.5), (.095, .017, -.146, .11, .003, 2.5), (.12, .03, -.1455, .085, .003, 2.5), (.165, .043, -.146, .04, .003, 2.5), (.19, .055, -.1455, .014, .003, 2.5))
    touch(p, "near-core", "case", "shell3", (7.3, 6, 5.2), (.168, .004, -.1485, .036, .003, 3), (.187, .012, -.149, .018, .003, 3), (.1965, .024, -.1485, .008, .003, 3))
    touch(p, "end-touch", "case", "shell2", (6.1, 7.2, 5.2), (.2132, .005, .035, .003, .1, 2.5), (.2135, .017, .06, .003, .077, 2.5), (.2132, .03, .078, .003, .058, 2.5), (.2135, .043, .108, .003, .028, 2.5), (.2132, .055, .126, .003, .01, 2.5))
    touch(p, "scuff-edge", "case", "scuff", (7.4, 6, 5.2), (-.13, .0015, -.1465, .072, .003, 3), (-.15, .009, -.147, .05, .003, 3), (-.194, .02, -.1465, .013, .003, 3), (-.2, .028, -.146, .006, .003, 3))
    touch(p, "sticker-ghost", "case", "ghost", (7.5, 6, 5.3), (.167, .0245, -.1505, .017, .002, 5), (.166, .037, -.1505, .0185, .0022, 5), (.164, .0495, -.1505, .017, .002, 5))
    touch(p, "sticker-scrap", "case", "scrap", (7.6, 6, 5.4), (.1545, .04, -.153, .0045, .002, 3), (.156, .0465, -.153, .0075, .002, 3), (.157, .0505, -.1525, .006, .002, 3))
    for i, x in enumerate((-.125, .125)):
        mass(p, f"latch-{i + 1}", "case", "nickel", (7.7, 5.9, 5.5), (x, .036, -.1475, .0135, .004, 5), (x, .048, -.148, .0155, .0045, 5), (x, .0615, -.1475, .014, .004, 5))
        touch(p, f"latch-shade-{i + 1}", "case", "nickel2", (7.8, 5.9, 5.6), (x + .004, .038, -.1525, .009, .0015, 3), (x + .008, .048, -.1528, .005, .0015, 3), (x + .0105, .058, -.1525, .002, .0015, 3))
    line(p, "handle", "case", "leather", (8, 5, 6), (-.057, .034, -.147, .007), (-.054, .034, -.161, .0082), (-.042, .034, -.1665, .0085), (0.0, .0345, -.167, .0088), (.042, .034, -.1665, .0085), (.054, .034, -.161, .0082), (.057, .034, -.147, .007), role="body", bow=False)
    line(p, "handle-tape", "case", "tape", (8.1, 5.1, 6.1), (-.031, .034, -.1668, .0095), (-.004, .0345, -.167, .0102), (.022, .034, -.1668, .0095), role="body")
    line(p, "tape-shade", "case", "nickel2", (8.2, 5.2, 6.2), (-.02, .0275, -.1712, .0025), (.003, .0272, -.1718, .0045), (.02, .0275, -.1712, .0025))

    under(p, "pad-paper", "case", (P_,), 1.9, (0.0, .009, 0.0, .1985, .1315, 14), (.0005, .0155, 0.0, .1995, .132, 14))
    mass(p, "pad", "case", "plush", 2, (0.0, .009, 0.0, .1985, .1315, 14), (.0005, .0155, 0.0, .1995, .132, 14), views=(P_,), role="texture")
    line(p, "empty-lower", "case", "plush2", 2.2, (.194, .019, .125, .003), (.12, .0195, .121, .0075), (.03, .0195, .117, .0095), (-.045, .0195, .1135, .0115), (-.072, .0195, .105, .0125), (-.079, .019, .088, .005), views=(P_,))
    line(p, "empty-upper", "case", "plush2", 2.2, (.192, .019, .041, .003), (.1, .0195, .0375, .0065), (.01, .0195, .0345, .008), (-.026, .0195, .0325, .009), (-.0415, .0195, .0255, .007), (-.0455, .019, .014, .0035), views=(P_,))
    line(p, "empty-barrel", "case", "plush2", 2.2, (-.06, .019, .041, .003), (-.095, .0195, .0375, .0065), (-.113, .0195, .031, .0085), (-.1165, .019, .018, .004), views=(P_,))
    line(p, "occupied-upper", "case", "plush2", 2.2, (.02, .018, -.0095, .003), (-.09, .0185, -.0085, .005), (-.163, .0185, -.0105, .006), (-.182, .0185, -.0168, .0065), (-.1905, .018, -.029, .006), (-.193, .018, -.043, .0035), views=(P_,))
    line(p, "occupied-lower", "case", "plush2", 2.2, (.19, .018, -.0545, .003), (.12, .0185, -.0575, .0075), (.082, .0185, -.073, .0075), (-.05, .0185, -.0835, .004), (-.185, .0185, -.0865, .0065), (-.196, .018, -.105, .005), views=(P_,))
    for name, *rings in (("rib-middle", (-.056, .012, -.064, .141, .0125, 6), (-.055, .033, -.0642, .142, .0133, 6)), ("rib-centre", (0.0, .012, .001, .197, .006, 6), (.001, .033, .0012, .198, .0065, 6)), ("rib-far", (.054, .012, .0635, .144, .0135, 6), (.055, .033, .0638, .145, .0145, 6)), ("rib-cross", (-.093, .012, .09, .0065, .042, 6), (-.0925, .033, .0905, .007, .0425, 6))):
        mass(p, name, "case", "plush", 2.4, *rings, views=(P_,))
    mass(p, "swab", "case", "swab", 3, (-.15, .014, .092, .033, .024, 3), (-.148, .024, .093, .039, .029, 3), (-.151, .033, .09, .031, .022, 2.5), views=(P_,))
    touch(p, "swab-touch", "case", "swab2", 3.1, (-.137, .026, .077, .024, .010, 2.2), (-.134, .032, .078, .022, .009, 2.2), (-.137, .036, .08, .015, .006, 2.2), views=(P_,))
    line(p, "swab-fold", "case", "gs", 3.2, (-.178, .0345, .089, .0012), (-.155, .036, .0965, .0012), (-.128, .0345, .099, .0012), views=(P_,), role="detail")
    turned(p, "grease-tube", "cork-grease", "tube", (2.5, 2.5, 3), (0.0, .0085), (.004, .0096), (.041, .0095))
    turned(p, "grease-cap", "cork-grease", "tube2", (2.6, 2.4, 3.1), (.040, .0102), (.058, .0102), (.062, .0085), role="texture")

    for name, bone, *rings in (("cork-mouthpiece", "mouthpiece", (.070, .0112), (.088, .0112)), ("cork-upper-top", "upper-joint", (-.016, .0112), (.002, .0112)), ("cork-upper-low", "upper-joint", (.183, .0112), (.202, .0112)), ("cork-lower", "lower-joint", (.235, .0112), (.254, .0112))):
        turned(p, name, bone, "cork", (2.8, 2.8, 3.9), *rings, role="texture")
    turned(p, "mouthpiece", "mouthpiece", "ebonite", (3, 3, 4), (0.0, -.0088, 0, .0018, .0062), (.006, -.0072, 0, .0034, .0074), (.016, -.0048, 0, .006, .009), (.03, -.0015, 0, .0096, .0107), (.045, 0, 0, .0125, .0125), (.062, 0, 0, .0141, .0139), (.072, 0, 0, .0138, .0139))
    turned(p, "mouthpiece-touch", "mouthpiece", "ebonite2", (3.1, 3.1, 4.1), (.048, -.0045, -.0062, .0085, .0068), (.058, -.0045, -.0068, .0102, .0084), (.07, -.0045, -.0066, .0088, .0074), role="texture")
    for name, w in (("tooth-mark-left", -.0035), ("tooth-mark-right", .0033)):
        turned(p, name, "mouthpiece", "bite", (3.45, 3.35, 4.35), (.006, -.0046, w, .001, .0017), (.0115, -.002, w, .0017, .0027), (.017, .0004, w, .001, .0017), role="texture")
    turned(p, "reed", "mouthpiece", "reed", (3.2, 2.9, 3.8), (.001, -.0118, 0, .0014, .006), (.03, -.0122, 0, .0022, .0064), (.057, -.0132, 0, .0024, .006), role="texture")
    turned(p, "ligature", "mouthpiece", "silver", (3.3, 3.2, 4.2), (.024, .0128), (.035, .0143), (.046, .0151), role="texture")
    turned(p, "ligature-shade", "mouthpiece", "silver2", (3.4, 3.3, 4.3), (.026, -.004, -.0062, .0088, .0078), (.044, -.004, -.0066, .0108, .0096), role="texture")
    turned(p, "barrel", "barrel", "wood", (3, 3, 4), (0.0, .0158), (.004, .0166), (.011, .0154), (.022, .017), (.033, .018), (.044, .0169), (.054, .0154), (.061, .0166), (.065, .0158))
    turned(p, "barrel-touch", "barrel", "wood2", (3.1, 3.1, 4.1), (.013, -.004, -.0068, .0095, .0085), (.033, -.0045, -.008, .0125, .0112), (.052, -.004, -.0068, .0095, .0085), role="texture")
    for i, u in enumerate((.0015, .0555)):
        turned(p, f"barrel-ring-{i + 1}", "barrel", "silver", (3.2, 3.2, 4.2), (u, .0174), (u + .008, .0174), role="texture")

    turned(p, "upper-joint", "upper-joint", "wood", (3, 3, 4), (0.0, .0142), (.045, .0147), (.1, .0142), (.15, .0147), (.185, .0142))
    turned(p, "upper-touch", "upper-joint", "wood2", (3.1, 3.1, 4.1), (.03, -.004, -.0085, .004, .0035), (.07, -.0048, -.0072, .0088, .0078), (.12, -.005, -.0068, .0098, .0088), (.182, -.0045, -.0068, .009, .0082), role="texture")
    key(p, "trill-lever", "upper-joint", "silver", (3.4, 2.9, 4.2), (.044, .007, -.0158, .0045), (.056, .0065, -.0165, .003), (.12, .0055, -.0168, .0028), (.189, .006, -.0165, .003))
    key(p, "upper-rod", "upper-joint", "silver", (2.9, 3.3, 4.2), (.05, .010, .0118, .0045), (.075, .0085, .0138, .0028), (.132, .0082, .0142, .0028))
    for i, u in enumerate((.096, .120, .168)):
        cup(p, f"upper-ring-{i + 1}", "upper-joint", "silver", (3.5, 3.4, 4.4), (u, .0155, 0.0 if i < 2 else .003), .0076, .0026)
    cup(p, "csharp-wear", "upper-joint", "bare", (2.8, 3.5, 4.5), (.150, .0085, .0172), .0088, .003)
    key(p, "throat-key", "a-key", "silver", (3.6, 3.5, 4.5), (-.021, -.0008, 0, .0062), (-.012, .0002, 0, .0045), (.006, .0004, 0, .0032), (.024, .0004, 0, .0048))
    key(p, "register-key", "register-key", "silver", (3.6, 2.8, 3.8), (-.048, .0005, 0, .0042), (-.036, 0, 0, .003), (.026, 0, 0, .003))
    key(p, "register-wear", "register-key", "bare", (3.7, 2.7, 3.7), (.026, -.0006, 0, .0036), (.034, -.0008, 0, .006), (.042, -.0006, 0, .0044))

    turned(p, "lower-joint", "lower-joint", "wood", (3, 3, 4), (0.0, .0162), (.010, .0162), (.016, .0151), (.08, .0155), (.15, .0149), (.215, .0154), (.232, .0158), (.237, .0152))
    turned(p, "lower-touch", "lower-joint", "wood2", (3.1, 3.1, 4.1), (.026, -.004, -.009, .0045, .0038), (.07, -.005, -.0075, .0098, .0086), (.13, -.0055, -.0072, .0105, .0094), (.19, -.0052, -.0076, .010, .0088), (.234, -.0045, -.0072, .009, .0084), role="texture")
    turned(p, "lower-ring", "lower-joint", "silver", (3.2, 3.2, 4.2), (.0005, .0174), (.0085, .0174), role="texture")
    key(p, "little-finger-lever", "lower-joint", "silver", (2.9, 3.3, 4.2), (.004, .003, .0172, .0032), (.09, .0036, .0168, .0028), (.18, .003, .0172, .0032))
    key(p, "lower-rod", "lower-joint", "silver", (3.4, 2.9, 4.2), (.022, .0085, -.0142, .003), (.066, .008, -.015, .0028), (.112, .0085, -.0142, .003))
    for i, u in enumerate((.050, .076, .102)):
        cup(p, f"lower-ring-{i + 1}", "lower-joint", "silver", (3.5, 3.4, 4.4), (u, .0158, 0.0), .0077, .0026)
    for i, u in enumerate((.166, .191, .216)):
        cup(p, f"large-cup-{i + 1}", "lower-joint", "silver", (3.5, 3.4, 4.4), (u, .0168, .002), .0092, .0034)
    key(p, "left-finger-wear", "lower-joint", "bare", (2.8, 3.5, 4.5), (-.006, .0025, .0195, .0045), (.006, .003, .0205, .0062), (.018, .0025, .0195, .0045))
    key(p, "right-finger-wear", "lower-joint", "bare", (3.6, 2.8, 4.5), (.113, .009, -.0125, .005), (.126, .0095, -.0135, .0072), (.141, .0075, -.0145, .005))
    key(p, "thumb-rest", "lower-joint", "silver", (3.6, 2.8, 3.8), (.062, -.0158, 0, .0036), (.080, -.0168, 0, .0042), (.085, -.0232, 0, .0036))
    turned(p, "thumb-polish", "lower-joint", "polish", (3.3, 2.9, 3.8), (.034, -.012, 0, .002, .005), (.048, -.0118, 0, .0045, .0095), (.06, -.012, 0, .003, .007), role="texture")
    bell(p, (3, 4.5, 4), [(0.0, .0165), (.018, .0166), (.024, .0156), (.04, .0166), (.056, .019), (.07, .0232), (.082, .0288), (.092, .0345), (.099, .039), (.101, .04)],
         [(.1005, .0368), (.09, .0292), (.075, .0205), (.05, .0128), (.02, .011), (0.0, .011)], [(.0985, 0, .003, .03, .03), (.1005, 0, .003, .032, .032)], [(.03, .0085), (.055, .0125), (.072, .0172)])
    turned(p, "bell-touch", "bell", "wood2", (3.1, 4.4, 4.1), (.028, -.0045, -.0072, .0098, .0092), (.052, -.0055, -.0082, .0118, .0108), (.074, -.0075, -.0118, .0165, .0145), (.09, -.0105, -.0175, .0235, .0188), (.098, -.0115, -.0215, .024, .0188), role="texture")
    turned(p, "bell-ring", "bell", "silver", (3.2, 4.3, 4.2), (.0005, .018), (.0085, .018), role="texture")
    s.ground(E_, "ground", ROOT, [(-.262, 0.0), (0.0, .006), (.25, 0.0), (.312, -.012), (.12, -.03), (-.15, -.026), (-.24, -.014)])
    s.ground(F_, "ground", ROOT, [(-.2, 0.0), (.02, .006), (.23, 0.0), (.29, -.012), (.12, -.03), (-.09, -.026), (-.18, -.013)])
    s.ground(P_, "ground", ROOT, [(.2145, .11), (.219, -.02), (.2145, -.135), (.19, -.1505), (.06, -.149), (-.12, -.151), (-.02, -.174), (.15, -.183), (.236, -.166), (.251, -.05), (.24, .07)])


def s100(p):
    s = p.s
    back = [(0.0, .037, .288, .2095, .008, 8), (-.001, .037, .14, .212, .0085, 8), (0.0, .037, .003, .21, .008, 8)]
    leaf(p, "lid-top", "shell", (1, 8, 8), *back)
    under(p, "lid-top-paper", "lid", (P_,), 7.9, *back, lay_with=leaf)
    lining = [(.001, .0255, .272, .19, .005, 7), (-.002, .0255, .15, .194, .0055, 7), (.001, .0255, .018, .19, .005, 7)]
    under(p, "lid-paper", "lid", EP, (1.1, 0, 8.1), *lining, lay_with=leaf)
    fold(p, "lid-lining", "plush", (1.2, 7.8, 8.2), *lining)
    fold(p, "lid-fold", "plush2", (1.3, 7.7, 8.3), (.176, .017, .23, .007, .006, 3), (.17, .017, .15, .015, .007, 3), (.158, .017, .09, .028, .007, 3), (.11, .017, .055, .076, .007, 3), (.075, .017, .028, .11, .006, 3))
    under(p, "lid-hinge-paper", "lid", (P_,), 8.45, (0.0, .022, .02, .2085, .021, 7), (0.0, .022, .001, .21, .022, 7), lay_with=leaf)
    leaf(p, "lid-rim-hinge", "shell", (1.6, 7.9, 8.5), (0.0, .022, .02, .2085, .021, 7), (0.0, .022, .001, .21, .022, 7), role="texture")
    for name, x, views in (("lid-rim-left", -.2025, EP), ("lid-rim-right", .2025, ALL)):
        side = sway([(x, .0225, .289, .0095, .021, 6), (x, .0225, .2, .0102, .0228, 6), (x, .0225, .1, .0095, .021, 6), (x, .0225, .001, .01, .0225, 6)])
        if views == ALL: under(p, "lid-side-paper", "lid", (F_,), 8.5, *side, lay_with=leaf)
        leaf(p, name, "shell", (1.7, 8.6, 8.7), *side, views=views)
    free = [(0.0, .0225, .29, .209, .021, 7), (-.0015, .0225, .28, .212, .0225, 7), (.001, .0225, .27, .2095, .021, 7)]
    under(p, "lid-free-paper", "lid", EP, (1.75, 0, 8.8), *free, lay_with=leaf)
    leaf(p, "lid-rim-free", "shell", (1.8, 7.9, 8.9), *free)
    fold(p, "lid-side-touch", "shell2", (1.9, 8.8, 8.95), (.214, .034, .24, .0045, .006, 2.5), (.2145, .031, .14, .005, .012, 2.5), (.2145, .027, .05, .005, .0165, 2.5), (.214, .024, .01, .0045, .014, 2.5))
    fold(p, "lid-back-touch", "shell2", (.9, 7.7, 7.8), (.09, .0475, .268, .108, .005, 2.5), (.13, .048, .19, .068, .0055, 2.5), (.16, .048, .11, .038, .0055, 2.5), (.183, .0475, .04, .014, .005, 2.5))

    floor = [(0.0, .0025, 0.0, .209, .143, 8), (.0005, .01, 0.0, .2115, .1445, 8)]
    under(p, "bottom-paper", "case", EF, .4, *floor)
    mass(p, "bottom", "case", "shell", (.5, .5, 1), *floor)
    sole(p, (.45, .45, .9), (.186, .0028, -.07, .009, .0018, 2.5), (.16, .0028, .02, .035, .0026, 2.5), (.11, .0028, .09, .085, .0026, 2.5), (.08, .0028, .132, .114, .0018, 2.5))
    mass(p, "wall-far", "case", "shell", (0, 2, 5), (0.0, .008, .1355, .2095, .0092, 7), (-.001, .062, .1355, .211, .0095, 7), views=FP)
    mass(p, "wall-left", "case", "shell", (2, 0, 5), (-.2028, .008, 0.0, .0092, .125, 7), (-.203, .062, .001, .0095, .126, 7), views=EP)
    near = sway([(.001, 0.0, -.1355, .2085, .0092, 7), (-.001, .032, -.1355, .2122, .0096, 7), (.0005, .062, -.1355, .2105, .0092, 7)])
    end = sway([(.2028, 0.0, 0.0, .0092, .142, 7), (.203, .032, .001, .0096, .145, 7), (.2028, .062, 0.0, .0092, .1435, 7)])
    under(p, "near-paper", "case", EP, (6.8, 0, 5.05), *near)
    under(p, "end-paper", "case", (F_,), 6.8, *end)
    mass(p, "wall-right", "case", "shell", (6, 7, 5), *end)
    mass(p, "wall-near", "case", "shell", (7, 6, 5.1), *near)
    touch(p, "near-touch", "case", "shell2", (7.2, 6, 5.2), (.07, .004, -.1465, .13, .0045, 2.5), (.11, .02, -.147, .092, .005, 2.5), (.15, .036, -.147, .053, .005, 2.5), (.185, .052, -.1465, .017, .0045, 2.5))
    touch(p, "end-touch", "case", "shell2", (6.1, 7.2, 5.2), (.214, .004, .045, .0045, .088, 2.5), (.2145, .02, .07, .005, .064, 2.5), (.2145, .036, .098, .005, .037, 2.5), (.214, .052, .124, .0045, .011, 2.5))
    line(p, "handle", "case", "leather", (8, 5, 6), (-.058, .034, -.145, .0105), (-.05, .034, -.161, .012), (0.0, .0345, -.1635, .0128), (.05, .034, -.161, .012), (.058, .034, -.145, .0105), bow=False)
    line(p, "handle-tape", "case", "tape", (8.1, 5.1, 6.1), (-.03, .034, -.1632, .0128), (-.004, .0345, -.1637, .0138), (.022, .034, -.1632, .0128))

    under(p, "pad-paper", "case", (P_,), 1.9, (0.0, .009, 0.0, .193, .126, 12), (.001, .016, 0.0, .195, .127, 12))
    mass(p, "pad", "case", "plush", 2, (0.0, .009, 0.0, .193, .126, 12), (.001, .016, 0.0, .195, .127, 12), views=(P_,), role="texture")
    line(p, "empty-lower", "case", "plush2", 2.2, (.185, .021, .112, .005), (.09, .022, .107, .0115), (-.02, .022, .1025, .0145), (-.068, .022, .094, .0155), (-.082, .021, .073, .007), views=(P_,))
    line(p, "empty-upper", "case", "plush2", 2.2, (.18, .021, .036, .005), (.08, .022, .033, .01), (-.01, .022, .0305, .0125), (-.05, .021, .024, .007), views=(P_,))
    touch(p, "bed-shade", "case", "plush2", 2.2, (-.05, .017, -.0655, .137, .0085, 3), (-.052, .028, -.0655, .14, .009, 3), views=(P_,))
    mass(p, "rib-centre", "case", "plush", 2.4, (0.0, .012, .003, .19, .0085, 5), (.001, .034, .0035, .192, .009, 5), views=(P_,))
    mass(p, "swab", "case", "swab", 3, (-.15, .014, .09, .035, .026, 3), (-.148, .026, .091, .041, .031, 3), (-.151, .037, .088, .03, .022, 2.5), views=(P_,))
    touch(p, "swab-touch", "case", "swab2", 3.1, (-.134, .028, .076, .026, .013, 2.2), (-.13, .036, .078, .023, .012, 2.2), (-.134, .041, .08, .015, .008, 2.2), views=(P_,))
    turned(p, "grease-tube", "cork-grease", "tube", (2.5, 2.5, 3), (0.0, .0115), (.03, .0125), (.062, .0115), role="texture")

    turned(p, "mouthpiece", "mouthpiece", "ebonite", (3, 3, 4), (0.0, -.0075, 0, .003, .0075), (.016, -.0045, 0, .008, .0105), (.036, 0, 0, .013, .0132), (.06, 0, 0, .0158, .0158), (.072, 0, 0, .0155, .0155), role="texture")
    turned(p, "ligature", "mouthpiece", "silver", (3.3, 3.2, 4.2), (.026, .0148), (.047, .0168), role="texture")
    turned(p, "cork-mouthpiece", "mouthpiece", "cork", (2.8, 2.8, 3.9), (.07, .0122), (.088, .0122), role="texture")
    turned(p, "barrel", "barrel", "wood", (3, 3, 4), (0.0, .0175), (.014, .0172), (.033, .0196), (.051, .0172), (.065, .0175), role="texture")
    turned(p, "barrel-ring", "barrel", "silver", (3.2, 3.2, 4.2), (.052, .0186), (.066, .0186), role="texture")
    turned(p, "upper-joint", "upper-joint", "wood", (3, 3, 4), (0.0, .0165), (.06, .0174), (.13, .0166), (.185, .0172), role="texture")
    turned(p, "cork-upper", "upper-joint", "cork", (2.8, 2.8, 3.9), (.183, .0122), (.202, .0122), role="texture")
    turned(p, "upper-touch", "upper-joint", "wood2", (3.1, 3.1, 4.1), (.05, -.005, -.0125, .005, .0045), (.11, -.0065, -.0092, .0112, .0112), (.182, -.006, -.0095, .0108, .01), role="texture")
    key(p, "upper-keys", "upper-joint", "silver", (3.5, 3.4, 4.4), (.088, .0165, .002, .0055), (.12, .0172, .001, .0068), (.15, .0168, .002, .0055), (.174, .0165, .003, .0066))
    key(p, "throat-key", "a-key", "silver", (3.6, 3.5, 4.5), (-.02, 0, .002, .0068), (.002, .0008, .002, .0052), (.02, .0004, .002, .0062))
    key(p, "register-key", "register-key", "bare", (3.6, 2.8, 3.8), (-.044, -.001, 0, .0048), (.01, -.0016, 0, .0052), (.04, -.001, 0, .0066))
    turned(p, "lower-joint", "lower-joint", "wood", (3, 3, 4), (0.0, .018), (.014, .0178), (.026, .0168), (.1, .0176), (.17, .0168), (.237, .0176), role="texture")
    turned(p, "cork-lower", "lower-joint", "cork", (2.8, 2.8, 3.9), (.235, .0122), (.254, .0122), role="texture")
    turned(p, "lower-touch", "lower-joint", "wood2", (3.1, 3.1, 4.1), (.045, -.005, -.013, .005, .0045), (.11, -.0068, -.0098, .0115, .0112), (.18, -.0065, -.0102, .0112, .0106), (.234, -.006, -.0098, .0104, .01), role="texture")
    key(p, "lower-keys", "lower-joint", "silver", (3.5, 3.4, 4.4), (.044, .0168, .002, .0055), (.076, .0176, .001, .0068), (.108, .0168, .002, .0052), (.134, .0168, .002, .0048))
    key(p, "large-cups", "lower-joint", "silver", (3.5, 3.4, 4.4), (.158, .017, .002, .0066), (.19, .0184, .002, .009), (.22, .0172, .002, .0072))
    key(p, "finger-wear", "lower-joint", "bare", (3.6, 2.8, 4.5), (.113, .010, -.0135, .0055), (.128, .0105, -.0145, .0082), (.144, .009, -.0142, .0055))
    bell(p, (3, 4.5, 4), [(0.0, .0178), (.02, .0172), (.045, .0188), (.066, .0232), (.083, .0302), (.095, .037), (.101, .04)],
         [(.1005, .035), (.085, .0255), (.055, .014), (0.0, .011)], [(.098, 0, .005, .026, .027), (.1005, 0, .005, .029, .03)], [(.03, .009), (.06, .0138), (.072, .0175)])
    turned(p, "bell-touch", "bell", "wood2", (3.1, 4.4, 4.1), (.035, -.0065, -.0098, .0112, .0112), (.064, -.0075, -.013, .0155, .0145), (.084, -.0105, -.018, .0225, .0175), (.097, -.0115, -.0245, .0235, .0195), role="texture")
    s.ground(E_, "ground", ROOT, [(-.28, 0.0), (0.0, .01), (.27, 0.0), (.35, -.02), (.12, -.05), (-.15, -.042), (-.26, -.022)])
    s.ground(F_, "ground", ROOT, [(-.21, 0.0), (.03, .01), (.25, 0.0), (.33, -.02), (.13, -.05), (-.08, -.042), (-.19, -.022)])
    s.ground(P_, "ground", ROOT, [(.2165, .09), (.222, -.03), (.216, -.135), (.18, -.152), (.05, -.15), (-.09, -.153), (.02, -.186), (.18, -.196), (.257, -.17), (.272, -.05), (.25, .055)])


def s200(p):
    s = p.s
    block = sway([(.001, .0225, .29, .2095, .021, 7), (-.0015, .0225, .2, .2125, .0228, 7), (.0015, .0225, .1, .2095, .021, 7), (0.0, .0225, .001, .2115, .0225, 7)])
    under(p, "lid-block-paper", "lid", ALL, (.9, 7.9, 7.9), *block, lay_with=leaf)
    leaf(p, "lid", "shell", (1, 8, 8), *block, solid=False)
    leaf(p, "lid-top", "shell", 0, (0.0, .036, .29, .2095, .009, 7), (-.001, .036, .15, .2125, .0095, 7), (0.0, .036, .001, .2105, .009, 7), views=())
    leaf(p, "lid-edge", "shell", (1.05, 7.9, 8.9), (0.0, .0225, .29, .2095, .021, 7), (0.0, .0225, .266, .211, .0225, 7), role="texture", solid=True, views=(P_,))
    leaf(p, "lid-rim-hinge", "shell", 0, (0.0, .02, .024, .2095, .02, 7), (0.0, .02, .001, .211, .0205, 7), views=())
    for name, x in (("lid-rim-left", -.1995), ("lid-rim-right", .1995)):
        leaf(p, name, "shell", 0, (x, .021, .289, .0125, .0205, 6), (x, .021, .15, .013, .021, 6), (x, .021, .001, .0125, .0205, 6), views=())
    lining = sway([(.001, .021, .268, .183, .007, 6), (-.0005, .021, .2, .187, .0075, 6), (.001, .021, .1, .185, .007, 6), (0.0, .021, .022, .186, .007, 6)])
    under(p, "lid-paper", "lid", EP, (1.1, 0, 8.1), *lining, lay_with=leaf)
    leaf(p, "lid-lining", "plush", (1.2, 7.8, 8.2), *lining, role="texture")
    fold(p, "lid-fold", "plush2", (1.3, 7.7, 8.3), (.166, .009, .215, .008, .006, 2.8), (.159, .009, .16, .017, .008, 2.8), (.146, .009, .11, .031, .008, 2.8), (.114, .009, .068, .063, .008, 2.8), (.079, .009, .036, .098, .0065, 2.8))
    fold(p, "lid-side-touch", "shell2", (1.9, 8.8, 8.95), (.2125, .032, .23, .005, .008, 2.5), (.213, .029, .13, .006, .0145, 2.5), (.2125, .026, .03, .005, .017, 2.5))
    fold(p, "lid-back-touch", "shell2", (.9, 7.7, 7.8), (.09, .0455, .26, .105, .005, 2.5), (.135, .046, .17, .062, .006, 2.5), (.175, .0455, .06, .02, .005, 2.5))

    tray = sway([(.0015, 0.0, 0.0, .209, .1425, 7), (-.0015, .03, .001, .2125, .1455, 7), (.0005, .062, 0.0, .2105, .1435, 7)])
    under(p, "case-paper", "case", EF, 6.8, *tray)
    mass(p, "case", "case", "shell", (7, 7, 1), *tray, solid=False)
    mass(p, "bottom", "case", "shell", 0, (0.0, 0.0, 0.0, .209, .1425, 7), (0.0, .012, 0.0, .211, .1445, 7), views=())
    for name, *rings in (("wall-far", (0.0, .006, .1325, .209, .0118, 6), (0.0, .062, .1325, .211, .0122, 6)), ("wall-near", (0.0, .006, -.1325, .209, .0118, 6), (0.0, .062, -.1325, .211, .0122, 6)), ("wall-left", (-.1995, .006, 0.0, .0122, .131, 6), (-.2, .062, 0.0, .0126, .132, 6)), ("wall-right", (.1995, .006, 0.0, .0122, .131, 6), (.2, .062, 0.0, .0126, .132, 6))):
        mass(p, name, "case", "shell", 0, *rings, views=())
    bed = [(0.0, .012, 0.0, .184, .117, 6), (.002, .022, 0.0, .189, .1205, 6)]
    under(p, "bed-paper", "case", (P_,), 1.1, *bed)
    mass(p, "bed", "case", "plush", 1.2, *bed, views=(P_,), role="texture")
    line(p, "empty-recesses", "case", "plush2", 1.3, (.165, .03, .083, .008), (.07, .031, .08, .018), (-.05, .031, .075, .025), (-.13, .031, .064, .026), (-.158, .03, .038, .01), views=(P_,))
    touch(p, "near-touch", "case", "shell2", (7.2, 7.1, 1.05), (.08, .004, -.149, .118, .0068, 2.5), (.125, .024, -.15, .075, .0075, 2.5), (.17, .046, -.149, .03, .0068, 2.5))
    touch(p, "end-touch", "case", "shell2", (7.1, 7.2, 1.05), (.213, .004, .05, .0055, .08, 2.5), (.2135, .024, .085, .0065, .049, 2.5), (.213, .046, .115, .0055, .02, 2.5))
    line(p, "handle", "case", "leather", (8, 5, 6), (-.055, .034, -.1545, .017), (0.0, .0345, -.157, .02), (.055, .034, -.1545, .017))

    turned(p, "mouthpiece", "mouthpiece", "ebonite", (3, 3, 4), (0.0, -.004, 0, .006, .0095), (.03, 0, 0, .0148, .0155), (.055, 0, 0, .0185, .0185), (.074, 0, 0, .018, .018), role="texture")
    turned(p, "barrel", "barrel", "wood", (3, 3, 4), (-.002, .0185), (.033, .0218), (.066, .0185), role="texture")
    turned(p, "upper-joint", "upper-joint", "wood", (3, 3, 4), (0.0, .0185), (.09, .0205), (.186, .0188), role="texture")
    turned(p, "lower-joint", "lower-joint", "wood", (3, 3, 4), (0.0, .0205), (.11, .0192), (.238, .0205), role="texture")
    turned(p, "lower-touch", "lower-joint", "wood2", (3.1, 3.1, 4.1), (.07, -.007, -.013, .008, .008), (.15, -.0075, -.0115, .014, .0145), (.235, -.007, -.012, .0125, .012), role="texture")
    key(p, "upper-light", "upper-joint", "silver", (3.5, 3.4, 4.4), (.06, .0158, .003, .005), (.11, .0168, .002, .0068), (.16, .0158, .003, .005))
    key(p, "lower-light", "lower-joint", "silver", (3.5, 3.4, 4.4), (.06, .0162, .003, .005), (.14, .016, .002, .006), (.208, .0168, .003, .0078))
    bell(p, (3, 4.5, 4), [(0.0, .019), (.03, .0198), (.06, .0262), (.082, .034), (.101, .0415)],
         [(.1005, .0335), (.075, .0195), (.045, .012), (0.0, .011)], [(.097, 0, .006, .026, .024), (.1005, 0, .006, .029, .027)], [(.03, .011), (.062, .0148), (.074, .018)])
    turned(p, "bell-touch", "bell", "wood2", (3.1, 4.4, 4.1), (.045, -.009, -.014, .0145, .0135), (.075, -.0095, -.02, .0205, .0175), (.096, -.0115, -.0275, .0225, .0195), role="texture")
    s.ground(E_, "ground", ROOT, [(-.32, 0.0), (0.0, .015), (.3, 0.0), (.42, -.04), (.08, -.1), (-.27, -.06)])
    s.ground(F_, "ground", ROOT, [(-.24, 0.0), (.04, .015), (.28, 0.0), (.4, -.04), (.1, -.1), (-.2, -.06)])
    s.ground(P_, "ground", ROOT, [(.219, .08), (.226, -.04), (.218, -.14), (.17, -.156), (.03, -.153), (-.06, -.158), (.06, -.215), (.22, -.222), (.3, -.18), (.312, -.03), (.265, .045)])


def s500(p):
    s = p.s
    slab = sway([(.002, .0225, .291, .208, .021, 6), (-.002, .0225, .19, .214, .0235, 6), (.002, .0225, .09, .2085, .0215, 6), (0.0, .0225, .001, .2125, .0225, 6)])
    under(p, "lid-paper", "lid", ALL, (.9, 7.9, 7.9), *slab, lay_with=leaf)
    leaf(p, "lid", "shell", (1, 8, 8), *slab, role="texture")
    lining = [(.002, .004, .262, .174, .012, 5), (-.002, .004, .15, .178, .0125, 5), (.001, .004, .03, .175, .012, 5)]
    under(p, "lining-paper", "lid", (E_,), 1.1, *lining, lay_with=leaf)
    fold(p, "lid-lining", "plush", (1.2, 7.8, 8.2), *lining)
    fold(p, "lid-fold", "plush2", (1.3, 7.7, 0), (.142, -.006, .19, .018, .01, 2.4), (.128, -.0065, .14, .036, .011, 2.4), (.1, -.0065, .09, .064, .011, 2.4), (.078, -.006, .05, .082, .01, 2.4), views=EF)
    tray = sway([(.002, 0.0, 0.0, .208, .142, 6), (-.002, .03, .001, .214, .146, 6), (.001, .062, 0.0, .211, .1435, 6)])
    under(p, "case-paper", "case", EF, 6.8, *tray)
    mass(p, "case", "case", "shell", (7, 7, 1), *tray)
    bed = [(0.0, .052, 0.0, .183, .117, 5), (.002, .066, 0.0, .189, .121, 5)]
    under(p, "bed-paper", "case", (P_,), 1.1, *bed)
    mass(p, "bed", "case", "plush", 1.2, *bed, views=(P_,), role="texture")
    touch(p, "case-touch", "case", "shell2", (7.2, 7.1, 1.05), (.085, .003, -.156, .112, .016, 2.5), (.135, .024, -.158, .066, .0185, 2.5), (.175, .046, -.156, .025, .016, 2.5))
    touch(p, "end-touch", "case", "shell2", (7.1, 7.2, 1.05), (.21, .003, .05, .011, .078, 2.5), (.211, .024, .085, .0125, .048, 2.5), (.21, .046, .115, .011, .019, 2.5))
    turned(p, "mouthpiece", "mouthpiece", "ebonite", (3, 3, 4), (0.0, .024, 0, .012, .014), (.035, .024, 0, .023, .023), (.074, .024, 0, .026, .026), role="texture")
    turned(p, "barrel", "barrel", "wood", (3, 3, 4), (-.002, .021, 0, .025, .025), (.033, .021, 0, .028, .028), (.064, .021, 0, .025, .025), role="texture")
    turned(p, "upper-joint", "upper-joint", "wood", (3, 3, 4), (0.0, .025, 0, .025, .025), (.09, .025, 0, .027, .027), (.186, .025, 0, .026, .026), role="texture")
    turned(p, "lower-joint", "lower-joint", "wood", (3, 3, 4), (0.0, .022, 0, .026, .026), (.12, .022, 0, .027, .027), (.238, .022, 0, .026, .026), role="texture")
    turned(p, "bell", "bell", "wood2", (3.1, 7.3, 4.1), (0.0, .004, 0, .026, .026), (.045, .004, 0, .03, .03), (.08, .004, 0, .038, .038), (.103, .004, 0, .044, .044), role="texture")
    s.ground(E_, "ground", ROOT, [(-.4, 0.0), (0.0, .02), (.38, 0.0), (.5, -.1), (.05, -.2), (-.35, -.12)])
    s.ground(F_, "ground", ROOT, [(-.31, 0.0), (.05, .02), (.36, 0.0), (.48, -.1), (.1, -.2), (-.26, -.12)])
    s.ground(P_, "ground", ROOT, [(.222, .07), (.23, -.05), (.215, -.145), (.13, -.162), (0.0, -.158), (.09, -.33), (.31, -.34), (.41, -.24), (.415, -.02)])


SHEETS = [
    (50, s50,
     [("The clarinet in five parts in its open double case, painted wet: black grenadilla as strokes of neutral tint with sepia low on the shadow side, on them the silver rings, cups and levers as spared paper, ochre drops where fingers have worn the plating through, sienna tenon corks; below them a pale alizarin bed with the brush pooled in the empty recesses of the missing A clarinet, and behind it the lid with its label.",
       "Die Klarinette in fünf Teilen in ihrem offenen Doppeletui, nass gemalt: schwarzes Grenadill als Striche in Neutraltinte mit Sepia unten auf der Schattenseite, darauf die silbernen Brillen, Deckel und Hebel als ausgespartes Papier, Ockertropfen, wo Finger die Versilberung durchgerieben haben, Zapfenkorken in Siena; darunter ein helles Alizarinbett, in dessen leeren Mulden der fehlenden A-Klarinette die Farbe steht, und dahinter der Deckel mit seinem Etikett."),
      ("Envelope 0.43 x 0.35 x 0.44 m. The joints keep 28 to 32 mm; levers and rods are painted 6 mm wide instead of 3 mm, rings 15 mm, the large cups 18 mm, case walls 13 mm instead of 7 mm.",
       "Hülle 0,43 x 0,35 x 0,44 m. Die Rohre behalten 28 bis 32 mm; Hebel und Achsen sind 6 mm breit gemalt statt 3 mm, Brillen 15 mm, die grossen Deckel 18 mm, Etuiwände 13 mm statt 7 mm."),
      ("The bed with its ten recesses is a floor with four ribs; two trill keys are one lever, the two left little-finger levers one, each touch cluster one ochre drop; the tooth marks are two pale dabs lifted out of the dark beak, 11 mm long instead of 3 mm; the scuffed front edge and corner are one sienna stroke.",
       "Das Bett mit seinen zehn Mulden ist ein Boden mit vier Stegen; zwei Trillerklappen sind ein Hebel, die zwei Hebel des linken kleinen Fingers einer, jede Drückergruppe ein Ockertropfen; die Zahnspuren sind zwei helle, aus dem dunklen Schnabel gehobene Tupfer, 11 mm lang statt 3 mm; abgestossene Vorderkante und Ecke sind ein Strich in Siena."),
      ("Tone holes, G sharp key, thumb ring, ligature screws, hinges, glue strokes of the sticker, the scuffed end.",
       "Tonlöcher, Gis-Klappe, Daumenring, Blattschrauben, Scharniere, Klebstriche des Aufklebers, die abgestossene Stirnseite.")],
     [("A hollow case of bottom and four walls with floor, ribs and pooled recesses, a lid tray with its lining, five turned parts on their own bones with cups and levers standing on them, a hollow bell with a sepia throat; every second wash is a body of its own.",
       "Ein hohles Etui aus Boden und vier Wänden mit Grund, Stegen und getönten Mulden, eine Deckelschale mit Futter, fünf gedrehte Teile an eigenen Knochen mit aufgesetzten Deckeln und Hebeln, ein hohler Becher mit Sepia im Schlund; jede zweite Lavierung ist ein eigener Körper."),
      ("As the 1:50 drawing; second-wash bodies stand 1 to 6 mm proud, less than usual, because a joint is only 30 mm thick.",
       "Wie die Zeichnung 1:50; die Körper der zweiten Lavierung stehen 1 bis 6 mm vor, weniger als üblich, weil ein Rohr nur 30 mm dick ist."),
      ("Joints and barrel are solid, only the bell is bored; register key and throat A key are bodies of their own and move.",
       "Rohre und Birne sind massiv, nur der Becher ist ausgehöhlt; Überblasklappe und A-Klappe sind eigene Körper und bewegen sich."),
      ("The ground wash (paint on the paper).", "Die Bodenlavierung (Farbe auf dem Papier).")]),
    (100, s100,
     [("Half the size, a bigger brush: a pale grey frame, a pale red field with two full red strokes for the empty recesses, five dark strokes without a pencil line, on each joint a broken pale line for its keys, one ochre drop at the little finger, the swab a yellow blot.",
       "Halb so gross, ein grösserer Pinsel: ein hellgrauer Rahmen, ein hellrotes Feld mit zwei vollen roten Strichen für die leeren Mulden, fünf dunkle Striche ohne Bleistift, auf jedem Rohr eine unterbrochene helle Linie für die Klappen, ein Ockertropfen am kleinen Finger, das Wischtuch ein gelber Fleck."),
      ("Envelope 0.43 x 0.34 x 0.44 m. The joints are painted 33 to 36 mm wide instead of 30 mm, key lines 10 to 18 mm, case walls 19 mm, the handle 26 mm.",
       "Hülle 0,43 x 0,34 x 0,44 m. Die Rohre sind 33 bis 36 mm breit gemalt statt 30 mm, Klappenlinien 10 bis 18 mm, Etuiwände 19 mm, der Griff 26 mm."),
      ("Rings and rods of a joint are one pale stroke, the three large cups another; one rib parts the two halves of the bed; tape and worn touches are the traces that stay.",
       "Brillen und Achsen eines Rohrs sind ein heller Strich, die drei grossen Deckel ein zweiter; ein Steg trennt die zwei Hälften des Betts; Klebeband und abgegriffene Drücker sind die Spuren, die bleiben."),
      ("Latches, hasps, label, sticker ghost, scuffs, tooth marks, side levers, reed, thumb rest, every pencil line inside the contours.",
       "Schlösser, Überfallen, Etikett, Aufkleberspur, Schrammen, Zahnspuren, seitliche Hebel, Blatt, Daumenhalter, jede Bleistiftlinie innerhalb der Konturen.")],
     [("Hollow case and lid tray, a floor with one rib and pooled strokes, five turned parts with key strokes standing on them, the bell bored open.",
       "Hohles Etui und Deckelschale, ein Grund mit einem Steg und getönten Strichen, fünf gedrehte Teile mit aufgesetzten Klappenstrichen, der Becher ausgehöhlt."),
      ("As the 1:100 drawing; second-wash bodies stand 2 to 8 mm proud.", "Wie die Zeichnung 1:100; die Körper der zweiten Lavierung stehen 2 bis 8 mm vor."),
      ("The keys of a joint are two soft ridges, the throat A key and the register key one each on their bones.",
       "Die Klappen eines Rohrs sind zwei weiche Grate, A-Klappe und Überblasklappe je einer an ihrem Knochen."),
      ("The ground wash (paint on the paper).", "Die Bodenlavierung (Farbe auf dem Papier).")]),
    (200, s200,
     [("One wash per mass: the tray and the lid each a pale grey block with a pale red field, one full red stroke for the half that is empty, two dark rows of clarinet with a pale light along the joints, the bell standing over the rim, neutral tint low on the shadow side.",
       "Eine Lavierung je Masse: Schale und Deckel je ein hellgrauer Block mit hellrotem Feld, ein voller roter Strich für die leere Hälfte, zwei dunkle Reihen Klarinette mit einem hellen Licht entlang der Rohre, der Becher über dem Rand, Neutraltinte unten auf der Schattenseite."),
      ("Envelope 0.43 x 0.34 x 0.44 m. The joints are painted 37 to 43 mm wide (0.2 mm on paper), the light on them 10 to 16 mm, the rims 25 mm, the handle 110 x 40 mm.",
       "Hülle 0,43 x 0,34 x 0,44 m. Die Rohre sind 37 bis 43 mm breit gemalt (0,2 mm auf dem Papier), das Licht darauf 10 bis 16 mm, die Ränder 25 mm, der Griff 110 x 40 mm."),
      ("All keys of a joint are one light; all empty recesses one stroke; lid rims and panel one wash.",
       "Alle Klappen eines Rohrs sind ein Licht; alle leeren Mulden ein Strich; Deckelränder und Platte eine Lavierung."),
      ("Swab, grease tube, corks, tape, ribs, every trace of use, every pencil line but the contours of tray and lid.",
       "Wischtuch, Fetthülse, Korken, Klebeband, Stege, jede Gebrauchsspur, jede Bleistiftlinie ausser den Konturen von Schale und Deckel.")],
     [("A hollow tray of bottom and four walls, a hollow lid, the red floor with its stroke, five turned parts, the bell bored open, the second touches as bodies of their own.",
       "Eine hohle Schale aus Boden und vier Wänden, ein hohler Deckel, der rote Grund mit seinem Strich, fünf gedrehte Teile, der Becher ausgehöhlt, die zweiten Tupfer als eigene Körper."),
      ("As the 1:200 drawing; second-wash bodies on the case stand 6 to 12 mm proud.", "Wie die Zeichnung 1:200; die Körper der zweiten Lavierung am Etui stehen 6 bis 12 mm vor."),
      ("Walls are 25 mm thick instead of 7 mm; the joints are plain strokes.", "Die Wände sind 25 mm dick statt 7 mm; die Rohre sind einfache Striche."),
      ("The ground wash (paint on the paper).", "Die Bodenlavierung (Farbe auf dem Papier).")]),
    (500, s500,
     [("The sign of the object, less than a millimetre on the paper: a pale grey tray in pencil, on its red field two dark strokes that end in a darker bell, behind it the lid as a red blot in a grey one, on a blue dash.",
       "Das Zeichen des Gegenstands, weniger als ein Millimeter auf dem Papier: eine hellgraue Schale im Bleistift, auf ihrem roten Feld zwei dunkle Striche, die in einem dunkleren Becher enden, dahinter der Deckel als roter Fleck in einem grauen, auf einem blauen Strich."),
      ("Envelope 0.43 x 0.35 x 0.44 m. The five parts keep their length and are painted 50 to 56 mm wide, the bell 88 mm; they lie 20 to 25 mm higher than in the case so that they show over the bed.",
       "Hülle 0,43 x 0,35 x 0,44 m. Die fünf Teile behalten ihre Länge und sind 50 bis 56 mm breit gemalt, der Becher 88 mm; sie liegen 20 bis 25 mm höher als im Etui, damit sie über dem Bett sichtbar sind."),
      ("Walls, floor and bed are one block with a red top; each part is one stroke of its own because the poses take it out.",
       "Wände, Boden und Bett sind ein Block mit roter Oberseite; jedes Teil ist ein eigener Strich, weil die Posen es herausnehmen."),
      ("Handle, light on the joints, empty recesses, every trace of use, every pencil line but the contour of the tray.",
       "Griff, Licht auf den Rohren, leere Mulden, jede Gebrauchsspur, jede Bleistiftlinie ausser der Kontur der Schale.")],
     [("Tray block with red top, lid slab with red lining and a full alizarin touch, neutral touches on two sides, five dark strokes on their bones.",
       "Schalenblock mit roter Oberseite, Deckelplatte mit rotem Futter und einem Tupfer in vollem Alizarin, neutrale Tupfer auf zwei Seiten, fünf dunkle Striche an ihren Knochen."),
      ("As the 1:500 drawing; the touches on the case stand 10 to 30 mm proud, the one in the lid 10 mm.", "Wie die Zeichnung 1:500; die Tupfer am Etui stehen 10 bis 30 mm vor, der im Deckel 10 mm."),
      ("Everything is solid.", "Alles ist massiv."),
      ("The ground dash (paint on the paper).", "Der Bodenstrich (Farbe auf dem Papier).")]),
]
only = [int(a) for a in sys.argv[1:]]
for scale, artist, drawn, modelled in SHEETS:
    if only and scale not in only: continue
    page = Garden(PATH, scale, INK)
    artist(page)
    for shape in (one for view in ALL for one in page.s.views[view] if scale == 200 and one["role"] in ("body", "detail")): shape["penMm"] = 0.13
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
