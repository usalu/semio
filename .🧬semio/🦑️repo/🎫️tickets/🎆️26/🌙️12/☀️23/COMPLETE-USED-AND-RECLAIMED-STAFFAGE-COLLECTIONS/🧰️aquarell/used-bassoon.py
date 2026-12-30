"""🎼 Used bassoon in four joints with bocal and seat strap in its open plush-lined case in aquarell at 1:50, 1:100, 1:200 and 1:500: stained maple as wet burnt sienna with sepia on the shadow side and spared ochre where hands wore the varnish through, nickel silver as reserved paper with a blue shade, the case in pale neutral tint around a field of alizarin. Every number is placed by hand."""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.realpath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, ALL, LIMB, text, soft, lathe
from c_kit import IDENT
from garden import Garden, orient

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🪑️objects/used-bassoon", "floor"
EF, EP, FP = (E_, F_), (E_, P_), (F_, P_)
CASE, SCUFF, PLUSH, MAPLE, SILVER, STEEL, LEATHER = "leathercloth-plywood", "leathercloth-scuffed", "plush-lining", "maple-varnished", "nickel-silver-tarnished", "nickel-steel", "leather-worn"
INK = {"shell": (CASE, "neutral-tint-pale", .85), "shell2": (CASE, "neutral-tint", .6), "shell3": (CASE, "sepia", .5), "paper": (CASE, "paper", .95), "scuff": (SCUFF, "burnt-sienna-pale", .85), "ghost": (SCUFF, "paper", .95),
       "plush": (PLUSH, "alizarin-pale", .85), "plush2": (PLUSH, "alizarin", .65), "sticker": ("paper-label", "yellow-ochre-pale", .9), "sticker2": ("paper-label", "yellow-ochre", .6),
       "wood": (MAPLE, "burnt-sienna", .7), "wood2": (MAPLE, "sepia", .5), "tenon": (MAPLE, "burnt-sienna-pale", .85), "worn": ("maple-worn", "yellow-ochre-pale", .9),
       "silver": (SILVER, "paper", .95), "silver2": (SILVER, "shadow-blue", .75), "tarnish": (SILVER, "yellow-ochre", .6), "ring": ("plastic-ring-yellowed", "paper", .95), "ring2": ("plastic-ring-yellowed", "yellow-ochre-pale", .85),
       "steel": (STEEL, "paper", .95), "steel2": (STEEL, "shadow-blue", .7), "leather": (LEATHER, "neutral-tint", .65), "leather2": (LEATHER, "sepia", .5), "shine": (LEATHER, "neutral-tint-pale", .85), "tape": ("cloth-tape", "neutral-tint-pale", .9),
       "gl": (PLUSH, "graphite", .35), "gt": ("paper-label", "graphite", .35), "gc": (CASE, "graphite", .35)}
NOTES = text("Used bassoon lying in four joints with its bocal and seat strap in an open plush-lined case, painted wet: the red-brown stained maple is burnt sienna with sepia on the shadow side, bare maple where hands wore the varnish through is pale ochre, the tarnished nickel silver of cap, keys and bocal is reserved paper with a blue shade, the bell ring is yellowed paper, the black leathercloth a pale neutral wash with neutral tint over the shadow side, and the wine-red plush is alizarin.",
             "Gebrauchtes Fagott, in vier Teilen mit S-Bogen und Sitzgurt in einem offenen, plüschgefütterten Koffer liegend, nass gemalt: der rotbraun gebeizte Ahorn ist gebrannte Siena mit Sepia auf der Schattenseite, blanker Ahorn, wo Hände den Lack durchgerieben haben, ist helles Ocker, das angelaufene Neusilber von Kappe, Klappen und S-Bogen ist ausgespartes Papier mit blauem Schatten, der Ring des Schallstücks vergilbtes Papier, das schwarze Kunstleder eine helle neutrale Lavierung mit Neutraltinte über der Schattenseite, und der weinrote Plüsch ist Alizarin.")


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
    """📖 A body of the lid through rings (x, depth from the rim to the outer face, way from the hinge, half x, half depth[, exponent]), placed from the hinge to the free edge."""
    lay(p, id, "lid", ink, z, [(u, v, x, hv, hx, *rest) for x, v, u, hx, hv, *rest in rings], LIMB, views, solid, role)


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


def under(p, id, bone, views, z, *rings, lay_with=mass, layers=2):
    """📄 Layers of bare paper under a wash that must hide what lies behind it: two against the pale case, four where the dark joints lie behind it in a pose."""
    for name in (id, *(f"{id}-{k}" for k in range(2, layers + 1))):
        lay_with(p, name, *(() if lay_with is leaf else (bone,)), "paper", z, *rings, views=views, solid=False, role="texture")


def sole(p, z, *rings):
    """🌫️ The second wash under the case, seen when it is carried: rings (x, y, z, half x, half y[, exponent]) placed from the handle towards the hinge."""
    lay(p, "bottom-touch", "case", "shell2", z, [(*p.local("case", r[:3]), *r[3:]) for r in sway(rings)], IDENT, ALL, True, "texture")


def tray_walls(p, half, y1, power):
    """🧱 The four hollow walls as solids only: half thickness, top, roundness of the corners."""
    for name, x, z, hx, hz in (("wall-far", 0, .1695 - half, .349, half), ("wall-near", 0, half - .1695, .349, half), ("wall-left", half - .3495, 0, half, .1665), ("wall-right", .3495 - half, 0, half, .1665)):
        mass(p, name, "case", "shell", 0, (x, .006, z, hx, hz, power), (x, y1, z, hx + .0008, hz + .0004, power), views=())


def bell(p, z, outer, inner, ring_out, ring_in, plug):
    """🔔 The hollow bell with its pale ring: outer and inner profile (u, radius) of wood and ring hand-placed per scale, a sepia plug (u, radius) deep in the bore and the dark of the mouth."""
    for name, ink, out, into in (("bell", "wood", outer, inner), ("bell-ring", "ring", ring_out, ring_in)):
        material, swatch, tone = p.palette[ink]
        turned(p, name, "bell", ink, z if name == "bell" else tuple(q + .2 for q in z), *out, solid=False, role="body" if name == "bell" else "texture")
        loop = [*out, *into]
        p.add(lathe(name, "bell", material, swatch, [*loop, loop[0]], [1, 0, 0], (0, 0, 0), tone=tone))
    turned(p, "bell-throat", "bell", "wood2", 0, *plug, views=(), role="texture")
    end, r = ring_out[-1][0], ring_in[0][1]
    turned(p, "bell-mouth", "bell", "wood2", (z[0] - .1, z[1] + .3, z[2] - .1), (end - .012, r * .97), (end + .0004, r), solid=False, role="texture")


def s50(p):
    back = [(0.0, .0435, .002, .3485, .0062, 9), (.001, .0435, .17, .3512, .0068, 9), (0.0, .0435, .339, .349, .0062, 9)]
    leaf(p, "lid-top", "shell", (1, 8, 8), *back)
    under(p, "lid-top-paper", "lid", (P_,), 7.9, *back, lay_with=leaf, layers=4)
    lining = [(.001, .0335, .013, .3345, .0045, 9), (-.001, .0335, .16, .337, .005, 9), (0.0, .0335, .326, .3345, .0045, 9)]
    under(p, "lid-paper", "lid", EP, (1.1, 0, 8.1), *lining, lay_with=leaf)
    leaf(p, "lid-lining", "plush", (1.2, 7.8, 8.2), *lining)
    fold(p, "lid-fold", "plush2", (1.3, 7.7, 8.3), (.085, .0262, .02, .225, .004, 3), (.13, .0262, .036, .19, .005, 3), (.215, .0262, .056, .11, .005, 3), (.277, .0262, .09, .049, .005, 3), (.299, .0262, .15, .026, .005, 3), (.311, .0262, .225, .013, .004, 3), (.317, .0262, .285, .005, .003, 3))
    for i, points in enumerate((((-.30, .188, .0012), (-.17, .194, .0014), (-.02, .189, .0012), (.09, .192, .001)), ((-.285, .108, .0012), (-.20, .112, .0013), (-.11, .109, .001)))):
        line(p, f"lid-crease-{i + 1}", "lid", "gl", (1.4, 7.6, 8.4), *[(*p.world("lid", (u, .0275, x)), r) for x, u, r in points], role="detail")
    hinge_rim = [(0.0, .0235, .001, .35, .0225, 8), (0.0, .0235, .0155, .3488, .0215, 8)]
    under(p, "lid-hinge-paper", "lid", (P_,), 8.45, *hinge_rim, lay_with=leaf)
    leaf(p, "lid-rim-hinge", "shell", (1.6, 7.9, 8.5), *hinge_rim)
    for name, x, views in (("lid-rim-left", -.3428, EP), ("lid-rim-right", .3428, ALL)):
        side = sway([(x, .0235, .001, .0072, .0225, 7), (x - .0005, .0235, .08, .0066, .0215, 7), (x, .0235, .17, .0074, .023, 7), (x + .0006, .0235, .26, .0066, .0215, 7), (x, .0235, .339, .0072, .0225, 7)])
        if views == ALL: under(p, "lid-side-paper", "lid", (F_,), 8.5, *side, lay_with=leaf)
        leaf(p, name, "shell", (1.7, 8.6, 8.7), *side, views=views)
    free = [(.001, .0235, .3245, .3488, .0215, 8), (-.001, .0235, .332, .351, .0228, 8), (0.0, .0235, .34, .3492, .0218, 8)]
    under(p, "lid-free-paper", "lid", EP, (1.75, 0, 8.8), *free, lay_with=leaf)
    leaf(p, "lid-rim-free", "shell", (1.8, 7.9, 8.9), *free)
    fold(p, "lid-side-touch", "shell2", (1.9, 8.8, 8.95), (.3508, .027, .006, .003, .017, 2.5), (.3512, .0285, .06, .0035, .0155, 2.5), (.3508, .032, .13, .0035, .0125, 2.5), (.3512, .036, .21, .0035, .0085, 2.5), (.3508, .040, .30, .003, .0035, 2.5))
    fold(p, "lid-edge-touch", "shell2", (1.95, 7.85, 8.95), (.10, .036, .3385, .19, .0065, 2.5), (.13, .034, .342, .205, .0085, 2.5), (.11, .035, .3445, .18, .006, 2.5), views=(P_,))
    fold(p, "lid-back-touch", "shell2", (.9, 7.7, 7.8), (.322, .0502, .055, .008, .002, 2.5), (.305, .0506, .12, .028, .0028, 2.5), (.27, .0506, .19, .064, .0028, 2.5), (.19, .0506, .255, .145, .0028, 2.5), (.10, .0502, .32, .225, .002, 2.5))
    for i, x in enumerate((-.2, .2)):
        leaf(p, f"hasp-{i + 1}", "steel", (2, 7.95, 9), (x, .011, .3385, .0175, .0105, 5), (x + .0005, .011, .3465, .0185, .011, 5), role="texture")
    for i, x in enumerate((-.322, .322)):
        leaf(p, f"lid-scuff-{i + 1}", "scuff", (2, 7.9, 9), (x, .022, .338, .023, .019, 3), (x - .001 * i, .024, .3425, .0265, .021, 3), role="texture")

    floor = [(0.0, .0018, 0.0, .3485, .1685, 9), (.0005, .01, 0.0, .3508, .1695, 9)]
    under(p, "bottom-paper", "case", EF, .4, *floor, layers=4)
    mass(p, "bottom", "case", "shell", (.5, .5, 1), *floor)
    sole(p, (.45, .45, .9), (.322, .0022, -.10, .008, .0014, 2.5), (.300, .0022, -.035, .034, .002, 2.5), (.25, .0022, .03, .083, .002, 2.5), (.165, .0022, .095, .168, .002, 2.5), (.09, .0022, .155, .235, .0014, 2.5))
    mass(p, "wall-far", "case", "shell", (0, 2, 5), (0.0, .008, .163, .3488, .0065, 8), (-.001, .045, .163, .3508, .0069, 8), (.001, .09, .163, .3495, .0065, 8), views=FP)
    mass(p, "wall-left", "case", "shell", (2, 0, 5), (-.343, .008, 0.0, .0065, .155, 8), (-.3432, .045, .001, .0069, .1565, 8), (-.343, .09, 0.0, .0065, .155, 8), views=EP)
    near = sway([(0.0, 0.0, -.163, .3488, .0065, 8), (-.001, .03, -.163, .3512, .0069, 8), (.0015, .062, -.163, .349, .0065, 8), (0.0, .0895, -.163, .3508, .0067, 8)])
    end = sway([(.343, 0.0, 0.0, .0065, .1685, 8), (.3432, .03, .001, .0068, .17, 8), (.343, .062, -.001, .0064, .1685, 8), (.343, .0895, 0.0, .0066, .1698, 8)])
    under(p, "near-paper", "case", EP, (6.8, 0, 5.05), *near, layers=4)
    under(p, "end-paper", "case", (F_,), 6.8, *end, layers=4)
    mass(p, "wall-right", "case", "shell", (6, 7, 5), *end)
    mass(p, "wall-near", "case", "shell", (7, 6, 5.1), *near)
    touch(p, "near-touch", "case", "shell2", (7.2, 6, 5.2), (.095, .004, -.1702, .248, .003, 2.5), (.15, .014, -.1706, .194, .003, 2.5), (.232, .026, -.1702, .112, .003, 2.5), (.288, .041, -.1706, .055, .003, 2.5), (.318, .060, -.1702, .024, .003, 2.5), (.333, .082, -.1706, .007, .003, 2.5))
    touch(p, "near-core", "case", "shell3", (7.3, 6, 5.2), (.20, .003, -.1736, .088, .003, 3), (.232, .010, -.174, .053, .003, 3), (.262, .018, -.1736, .018, .003, 3))
    touch(p, "end-touch", "case", "shell2", (6.1, 7.2, 5.2), (.3506, .004, .045, .003, .118, 2.5), (.351, .016, .075, .003, .089, 2.5), (.3506, .032, .106, .003, .057, 2.5), (.351, .052, .135, .003, .027, 2.5), (.3506, .078, .154, .003, .008, 2.5))
    for i, (x, shift) in enumerate(((-.326, 1), (.327, -1))):
        touch(p, f"scuff-front-{i + 1}", "case", "scuff", (7.4, 6, 5.2), (x, .0015, -.1712 - .003 * i, .022, .003, 3), (x - .004 * shift, .014, -.1716 - .003 * i, .0175, .003, 3), (x - .011 * shift, .03, -.1712 - .003 * i, .0095, .003, 3), (x - .014 * shift, .040, -.1712 - .003 * i, .004, .003, 3))
    touch(p, "scuff-end", "case", "scuff", (6.2, 7.4, 5.2), (.3514, .0015, -.138, .003, .029, 3), (.3518, .015, -.146, .003, .021, 3), (.3514, .032, -.157, .003, .009, 3))
    touch(p, "sticker-ghost", "case", "ghost", (7.5, 6, 5.3), (-.103, .034, -.1712, .028, .002, 5), (-.105, .054, -.1714, .030, .0022, 5), (-.106, .074, -.1712, .028, .002, 5))
    touch(p, "depot-sticker", "case", "sticker", (7.5, 6, 5.3), (.114, .027, -.1762, .037, .002, 6), (.116, .049, -.1765, .040, .0022, 6), (.113, .071, -.1762, .038, .002, 6))
    touch(p, "sticker-stain", "case", "sticker2", (7.6, 6, 5.4), (.133, .029, -.1788, .018, .0015, 3), (.143, .037, -.179, .010, .0015, 3), (.148, .048, -.1788, .004, .0015, 3))
    for i, (y, x0, x1) in enumerate(((.060, .086, .139), (.050, .084, .121))):
        line(p, f"sticker-line-{i + 1}", "case", "gt", (7.7, 5.9, 5.5), (x0, y, -.179, .0011), ((x0 + x1) / 2, y + .001, -.1793, .0011), (x1, y - .0005, -.179, .0011), role="detail")
    for i, x in enumerate((-.2, .2)):
        mass(p, f"latch-{i + 1}", "case", "steel", (7.7, 5.9, 5.5), (x, .058, -.1735, .0165, .0045, 5), (x, .073, -.174, .0185, .005, 5), (x, .0895, -.1735, .017, .0045, 5))
        touch(p, f"latch-shade-{i + 1}", "case", "steel2", (7.8, 5.9, 5.6), (x + .004, .060, -.1788, .0115, .0015, 3), (x + .009, .070, -.179, .0065, .0015, 3), (x + .013, .083, -.1788, .0025, .0015, 3))
        line(p, f"hinge-{i + 1}", "hinge", "steel", (.2, 7.6, 8.6), (x - .031, .09, .170, .0062), (x, .0903, .1702, .0068), (x + .031, .09, .170, .0062))
    line(p, "handle", "handle", "leather", (8, 5, 6), (-.062, .065, -.168, .0072), (-.059, .065, -.184, .0082), (-.046, .065, -.1925, .0085), (0.0, .0655, -.1932, .0088), (.046, .065, -.1925, .0085), (.059, .065, -.184, .0082), (.062, .065, -.168, .0072), role="body", bow=False)
    line(p, "handle-shade", "handle", "leather2", (8.05, 5.05, 6.05), (.012, .0605, -.197, .0035), (.036, .0605, -.1968, .0052), (.052, .0605, -.190, .004))
    line(p, "handle-tape", "handle", "tape", (8.1, 5.1, 6.1), (-.031, .065, -.1928, .0098), (-.010, .0655, -.1932, .0106), (.012, .065, -.1928, .0098), role="body")

    pad = [(0.0, .009, 0.0, .3355, .1555, 14), (.0005, .0175, 0.0, .3365, .156, 14)]
    under(p, "pad-paper", "case", (P_,), 1.9, *pad)
    mass(p, "pad", "case", "plush", 2, *pad, views=(P_,), role="texture")
    line(p, "bocal-hollow", "case", "plush2", 2.2, (.035, .0205, -.146, .004), (.12, .021, -.1465, .0075), (.22, .021, -.144, .0105), (.292, .021, -.131, .0165), (.319, .021, -.093, .0145), (.3275, .021, -.035, .008), (.331, .0205, .022, .003), views=(P_,))
    line(p, "bocal-hollow-corner", "case", "plush2", 2.2, (.026, .0205, -.052, .004), (.032, .021, -.08, .0065), (.0295, .021, -.108, .008), (.026, .0205, -.132, .004), views=(P_,))
    line(p, "wing-hollow", "case", "plush2", 2.2, (.194, .0205, .058, .003), (.245, .021, .0605, .0065), (.305, .021, .064, .010), (.330, .0205, .078, .005), views=(P_,))
    line(p, "long-hollow", "case", "plush2", 2.2, (.292, .0205, .111, .003), (.318, .021, .116, .008), (.330, .021, .134, .0055), (.332, .0205, .148, .0025), views=(P_,))
    for name, *rings in (("rib-long", (0.0, .012, .1012, .334, .0052, 6), (.001, .058, .1008, .3355, .0056, 6)), ("rib-wing", (0.0, .012, .0472, .334, .0052, 6), (-.001, .058, .0476, .3355, .0056, 6)), ("rib-boot", (-.101, .012, -.0362, .235, .0052, 6), (-.1, .058, -.0366, .2365, .0055, 6)),
                         ("rib-bell", (-.162, .012, -.1118, .174, .0045, 6), (-.1615, .058, -.1115, .1755, .0048, 6)), ("rib-bell-end", (.0135, .012, -.0755, .0052, .036, 6), (.014, .058, -.075, .0056, .0365, 6)), ("rib-boot-end", (.1365, .012, .005, .0052, .039, 6), (.137, .058, .0055, .0056, .0395, 6))):
        mass(p, name, "case", "plush", 2.4, *rings, views=(P_,))

    lay(p, "strap", "strap", "leather", (2.5, 2.5, 3), [(0.0, .0012, 0.0, .0014, .0205, 5), (.12, .0012, .001, .0015, .0225, 5), (.25, .0012, 0.0, .0014, .021, 5)], LIMB, ALL, True, "body")
    lay(p, "strap-end", "strap-end", "leather", (2.6, 2.4, 3.2), [(0.0, -.0014, 0.0, .0014, .0212, 5), (.13, -.0014, -.001, .0015, .0226, 5), (.248, -.0014, .001, .0014, .0205, 5)], LIMB, ALL, True, "body")
    lay(p, "strap-shade", "strap-end", "leather2", (2.7, 2.3, 3.3), [(.004, -.0036, -.013, .0012, .006, 3), (.06, -.0038, -.0145, .0013, .0055, 3), (.15, -.0036, -.0175, .0012, .0025, 3)], LIMB, ALL, True, "texture")
    lay(p, "strap-shine", "strap-end", "shine", (2.7, 2.3, 3.4), [(.135, -.0036, .002, .0012, .004, 3), (.165, -.0038, .003, .0013, .0125, 3), (.205, -.0038, .002, .0013, .0115, 3), (.232, -.0036, .001, .0012, .004, 3)], LIMB, ALL, True, "texture")
    key(p, "strap-hook", "strap-end", "steel", (2.8, 2.3, 3.4), (.242, 0, 0.0, .0032), (.262, 0, 0.0, .0034), (.274, 0, .005, .0034), (.272, 0, .0125, .0032), (.261, 0, .0135, .003))

    turned(p, "long-tenon-low", "long", "tenon", (2.8, 2.8, 3.9), (-.035, .0143), (.003, .0147), role="texture")
    turned(p, "long-tenon-top", "long", "tenon", (2.8, 2.8, 3.9), (.553, .0156), (.585, .0154), role="texture")
    turned(p, "long", "long", "wood", (3, 3, 4), (0.0, .0184), (.10, .0193), (.22, .0190), (.34, .0205), (.46, .0202), (.556, .0217))
    turned(p, "long-touch", "long", "wood2", (3.1, 3.1, 4.1), (.03, -.0055, -.0165, .004, .0024), (.10, -.0055, -.0156, .0108, .0064), (.21, -.0055, -.0161, .0112, .0062), (.33, -.0055, -.0163, .0122, .0071), (.46, -.0055, -.0170, .0122, .0066), (.548, -.0055, -.0177, .0105, .0059), role="texture")
    turned(p, "long-palm", "long", "worn", (3.2, 3.2, 3.8), (.148, -.0185, -.003, .002, .003), (.18, -.0188, -.005, .0032, .0092), (.225, -.0190, -.004, .0032, .0085), (.255, -.0185, -.003, .002, .003), role="texture")
    key(p, "long-rod-1", "long", "silver", (3.3, 3.2, 4.2), (.075, .0195, -.0125, .003), (.28, .0212, -.0135, .0026), (.500, .0225, -.0135, .003))
    key(p, "long-rod-2", "long", "silver", (3.2, 3.3, 4.2), (.105, .0195, .0128, .003), (.26, .0205, .0138, .0026), (.400, .0215, .0135, .003))
    for i, (u, w, r, h) in enumerate(((.075, -.007, .0096, .0028), (.107, .0085, .0105, .003), (.400, .001, .0125, .0032), (.500, -.001, .0135, .0032))):
        cup(p, f"long-cup-{i + 1}", "long", "silver", (3.5, 3.4, 4.4), (u, .0215 + .004 * u, w), r, h)
        cup(p, f"long-cup-shade-{i + 1}", "long", "silver2" if i != 1 else "tarnish", (3.6, 3.5, 4.5), (u + .003, .0245 + .004 * u, w - .0035), r * .55, .0018)
    key(p, "low-d-lever", "long-key", "silver", (3.6, 3.5, 4.6), (-.140, .0012, 0.0, .0036), (-.07, .002, .0004, .003), (.005, .0016, 0.0, .0045))
    cup(p, "low-d-cup", "long-key", "silver", (3.6, 3.5, 4.6), (-.050, .0012, 0.0), .0115, .0026)
    cup(p, "low-d-touch", "long-key", "tarnish", (3.7, 3.6, 4.7), (-.140, .0035, 0.0), .0092, .0024)

    turned(p, "wing-tenon", "wing", "tenon", (2.8, 2.8, 3.9), (-.035, .0124), (.003, .0127), role="texture")
    turned(p, "wing", "wing", "wood", (3, 3, 4), (0.0, .0176), (.09, .0171), (.18, .0174), (.30, .0163), (.40, .0152), (.457, .0137))
    turned(p, "wing-flare", "wing", "wood", (2.9, 2.9, 3.95), (.160, -.004, 0.0, .0090, .0120), (.212, -.0112, 0.0, .0145, .0174), (.275, -.0122, 0.0, .0148, .0182), (.338, -.0112, 0.0, .0145, .0172), (.408, -.004, 0.0, .0095, .0120))
    turned(p, "wing-touch", "wing", "wood2", (3.1, 3.1, 4.1), (.022, -.005, -.0146, .0038, .0024), (.08, -.0055, -.0142, .0098, .0056), (.17, -.0055, -.0147, .0102, .0057), (.27, -.0085, -.0150, .0125, .0059), (.36, -.0055, -.0131, .0095, .0055), (.45, -.0045, -.0114, .0078, .0045), role="texture")
    turned(p, "wing-worn", "wing", "worn", (3.2, 3.2, 4.2), (.036, .0155, .001, .0018, .003), (.058, .0162, .001, .003, .0108), (.10, .0160, 0.0, .003, .0095), (.142, .0162, .002, .003, .0112), (.166, .0155, .001, .0018, .003), role="texture")
    turned(p, "wing-ring", "wing", "silver", (3.2, 3.2, 4.2), (.4545, .0158), (.480, .0158), role="texture")
    turned(p, "wing-ring-shade", "wing", "silver2", (3.25, 3.25, 4.25), (.457, -.004, -.0085, .0098, .0084), (.478, -.004, -.0085, .0098, .0084), role="texture")
    key(p, "whisper-rod", "wing", "silver", (3.3, 3.3, 4.3), (.140, .0195, .0065, .003), (.30, .0185, .0072, .0026), (.462, .0178, .0062, .003))
    for i, (u, w, r) in enumerate(((.090, -.0075, .0078), (.116, .0025, .0078), (.141, .0092, .0078), (.463, .006, .0075))):
        cup(p, f"wing-plate-{i + 1}", "wing", "silver" if i != 1 else "tarnish", (3.5, 3.4, 4.4), (u, .0195, w), r, .0026)
    for i, (u, w) in enumerate(((.240, -.003), (.282, 0.0), (.322, .003))):
        cup(p, f"wing-hole-{i + 1}", "wing", "wood2", (3.4, 3.4, 3.7), (u, -.0268, w), .0055, .0016)

    turned(p, "boot-cap", "boot", "silver", (3, 3, 4), (0.0, 0, 0, .0175, .0265), (.006, 0, 0, .0243, .0333), (.024, 0, 0, .0248, .0338), (.0415, 0, 0, .0243, .0333))
    turned(p, "boot-cap-shade", "boot", "silver2", (3.1, 3.1, 4.1), (.004, -.006, -.0185, .013, .0120), (.02, -.006, -.0215, .0165, .0142), (.040, -.006, -.0195, .016, .0155), role="texture")
    turned(p, "boot", "boot", "wood", (3, 3, 4), (.040, 0, 0, .0228, .0318), (.13, 0, 0, .0236, .0328), (.24, 0, 0, .0229, .0317), (.34, 0, 0, .0235, .0326), (.427, 0, 0, .0229, .0319))
    turned(p, "boot-touch", "boot", "wood2", (3.1, 3.1, 4.1), (.052, -.006, -.0276, .006, .0038), (.11, -.0065, -.0262, .0168, .0087), (.21, -.0065, -.0253, .0172, .0090), (.31, -.0065, -.0267, .0168, .0083), (.424, -.0065, -.0252, .0165, .0092), role="texture")
    turned(p, "boot-band", "boot", "silver", (3.2, 3.2, 4.2), (.4245, 0, 0, .0245, .0335), (.445, 0, 0, .0245, .0335), role="texture")
    turned(p, "boot-band-shade", "boot", "silver2", (3.25, 3.25, 4.25), (.427, -.006, -.0205, .0165, .0148), (.443, -.006, -.0205, .0165, .0148), role="texture")
    for name, w, r in (("socket-wing", .0145, .0125), ("socket-long", -.0145, .0145)):
        turned(p, name, "boot", "wood2", (3.3, 3.3, 3.9), (.4435, 0, w, r * .96, r * .96), (.4462, 0, w, r, r), role="texture")
    key(p, "boot-eye", "boot", "silver", (2.9, 2.9, 3.9), (.004, 0, -.0075, .0028), (-.010, 0, -.007, .0028), (-.0155, 0, 0.0, .003), (-.010, 0, .007, .0028), (.004, 0, .0075, .0028))
    turned(p, "boot-worn-thumb", "boot", "worn", (3.2, 3.2, 4.2), (.146, .0212, -.002, .0018, .004), (.160, .0222, -.003, .003, .0145), (.178, .0222, -.001, .003, .0132), (.196, .0212, -.003, .0018, .004), role="texture")
    turned(p, "boot-worn-fingers", "boot", "worn", (3.2, 3.2, 3.8), (.135, -.0208, .001, .002, .005), (.17, -.0222, .002, .0034, .016), (.22, -.0218, 0.0, .0034, .0135), (.262, -.0222, .002, .0034, .0155), (.29, -.0208, 0.0, .002, .004), role="texture")
    key(p, "boot-rod-thumb", "boot", "silver", (3.3, 3.4, 4.3), (.070, .0235, .0205, .0032), (.20, .0242, .0212, .0028), (.330, .0235, .0205, .0032))
    key(p, "boot-rod-finger", "boot", "silver", (3.4, 3.3, 3.7), (.070, -.0232, -.0205, .0032), (.20, -.0238, -.0212, .0028), (.330, -.0232, -.0205, .0032))
    for i, (u, w, r, v) in enumerate(((.195, -.010, .0098, .0248), (.245, .010, .0098, .0248), (.085, .004, .0125, -.0252), (.130, -.013, .0088, -.0246), (.300, .008, .0105, -.0252))):
        cup(p, f"boot-cup-{i + 1}", "boot", "silver", (3.5, 3.4, 4.4 if v > 0 else 3.65), (u, v, w), r, .003)
    cup(p, "boot-cup-tarnish", "boot", "tarnish", (3.6, 3.5, 4.5), (.198, .0278, -.0135), .0052, .0016)
    key(p, "pancake-lever", "boot-key", "silver", (3.5, 3.4, 4.5), (-.035, .0035, 0, .0042), (-.015, .0038, 0, .0036), (.005, .003, 0, .0056))
    cup(p, "pancake-key", "boot-key", "silver", (3.6, 3.5, 4.6), (-.035, .0008, 0.0), .0148, .0032)
    cup(p, "pancake-shade", "boot-key", "silver2", (3.7, 3.6, 4.7), (-.031, .0042, -.0055), .0078, .0018)

    bell(p, (3, 3.5, 4), [(0.0, .0236), (.018, .0247), (.06, .0236), (.11, .0234), (.18, .0247), (.25, .0266), (.317, .0288)], [(.317, .0196), (.16, .0172), (0.0, .0155)],
         [(.3135, .0308), (.324, .0314), (.335, .0311), (.340, .0296)], [(.340, .0202), (.3135, .0197)], [(.20, .0170), (.27, .0184), (.300, .0188)])
    turned(p, "bell-touch", "bell", "wood2", (3.1, 3.6, 4.1), (.014, -.006, -.0219, .004, .0031), (.06, -.0065, -.0195, .0148, .0070), (.12, -.0065, -.0198, .0148, .0066), (.21, -.0068, -.0211, .0162, .0073), (.312, -.0072, -.0234, .0182, .0078), role="texture")
    turned(p, "bell-ring-shade", "bell", "ring2", (3.4, 3.7, 4.4), (.3155, -.0068, -.0175, .0192, .0158), (.336, -.0068, -.0175, .0192, .0158), role="texture")
    key(p, "bell-rod", "bell", "silver", (3.3, 3.3, 4.3), (.004, .0268, 0.0, .0036), (.055, .0275, .0006, .0028), (.105, .0285, 0.0, .0032))
    cup(p, "bell-cup", "bell", "silver", (3.5, 3.4, 4.5), (.105, .0268, 0.0), .0146, .0034)
    cup(p, "bell-cup-shade", "bell", "silver2", (3.6, 3.5, 4.6), (.109, .0302, -.0052), .0078, .0018)

    crook = [(-.020, 0, 0.0, .0066), (.050, 0, .002, .0062), (.090, 0, .012, .0058), (.120, 0, .035, .0055), (.135, 0, .065, .0052), (.135, 0, .095, .005), (.120, 0, .125, .0048), (.095, 0, .150, .0046), (.065, 0, .170, .0043), (.040, 0, .183, .004)]
    key(p, "bocal", "bocal", "silver", (3, 3, 4), *crook, role="body")
    key(p, "bocal-shade", "bocal", "silver2", (3.1, 3.1, 4.1), (.030, .002, -.0022, .0028), (.092, .002, .0092, .0038), (.1235, .002, .033, .0038), (.1385, .002, .065, .0036), (.1382, .002, .098, .0026))
    key(p, "bocal-cork", "bocal", "tenon", (3.2, 3.2, 4.2), (-.021, 0, 0.0, .0075), (0.0, 0, 0.0, .0076))


def s100(p):
    back = [(0.0, .041, .003, .3485, .0085, 8), (-.0015, .041, .19, .3515, .009, 8), (.001, .041, .3385, .349, .0085, 8)]
    leaf(p, "lid-top", "shell", (1, 8, 8), *back)
    under(p, "lid-top-paper", "lid", (P_,), 7.9, *back, lay_with=leaf, layers=4)
    lining = [(-.001, .0285, .019, .327, .005, 7), (.002, .0285, .18, .331, .0055, 7), (0.0, .0285, .319, .327, .005, 7)]
    under(p, "lid-paper", "lid", EP, (1.1, 0, 8.1), *lining, lay_with=leaf)
    fold(p, "lid-lining", "plush", (1.2, 7.8, 8.2), *lining)
    fold(p, "lid-fold", "plush2", (1.3, 7.7, 8.3), (.06, .020, .026, .235, .004, 3), (.045, .020, .040, .262, .0065, 3), (.07, .020, .056, .24, .007, 3), (.15, .020, .071, .158, .007, 3), (.235, .020, .084, .072, .006, 3), (.29, .020, .094, .016, .004, 3))
    line(p, "lid-crease", "lid", "gl", (1.4, 7.6, 8.4), *[(*p.world("lid", (u, .022, x)), r) for x, u, r in ((-.27, .205, .002), (-.12, .213, .0024), (.03, .207, .002))], role="detail")
    hinge_rim = [(0.0, .0235, .001, .3502, .0225, 7), (0.0, .0235, .021, .3488, .0215, 7)]
    under(p, "lid-hinge-paper", "lid", (P_,), 8.45, *hinge_rim, lay_with=leaf)
    leaf(p, "lid-rim-hinge", "shell", (1.6, 7.9, 8.5), *hinge_rim, role="texture")
    for name, x, views in (("lid-rim-left", -.3395, EP), ("lid-rim-right", .3395, ALL)):
        side = sway([(x, .0235, .001, .0102, .0225, 6), (x, .0235, .12, .0096, .0212, 6), (x, .0235, .24, .0104, .0228, 6), (x, .0235, .339, .0098, .0215, 6)])
        if views == ALL: under(p, "lid-side-paper", "lid", (F_,), 8.5, *side, lay_with=leaf)
        leaf(p, name, "shell", (1.7, 8.6, 8.7), *side, views=views)
    free = [(-.001, .0235, .319, .3485, .0212, 7), (.0015, .0235, .33, .3512, .0226, 7), (0.0, .0235, .34, .349, .0215, 7)]
    under(p, "lid-free-paper", "lid", EP, (1.75, 0, 8.8), *free, lay_with=leaf)
    leaf(p, "lid-rim-free", "shell", (1.8, 7.9, 8.9), *free)
    fold(p, "lid-side-touch", "shell2", (1.9, 8.8, 8.95), (.3515, .028, .012, .0045, .0155, 2.5), (.352, .030, .10, .005, .014, 2.5), (.3515, .034, .19, .005, .010, 2.5), (.3515, .039, .27, .0045, .005, 2.5))
    fold(p, "lid-edge-touch", "shell2", (1.95, 7.85, 8.95), (.15, .036, .338, .15, .008, 2.5), (.19, .034, .343, .142, .0105, 2.5), (.17, .035, .347, .12, .007, 2.5), views=(P_,))
    fold(p, "lid-back-touch", "shell2", (.9, 7.7, 7.8), (.315, .0502, .09, .014, .004, 2.5), (.275, .0508, .17, .055, .005, 2.5), (.205, .0508, .25, .125, .005, 2.5), (.13, .0502, .315, .19, .004, 2.5))
    for i, x in enumerate((-.322, .322)):
        leaf(p, f"lid-scuff-{i + 1}", "scuff", (2, 7.9, 9), (x, .022, .337, .022, .018, 3), (x, .024, .344, .0265, .020, 3), role="texture")

    floor = [(0.0, .0025, 0.0, .3485, .168, 8), (.0005, .012, 0.0, .351, .1695, 8)]
    under(p, "bottom-paper", "case", EF, .4, *floor, layers=4)
    mass(p, "bottom", "case", "shell", (.5, .5, 1), *floor)
    sole(p, (.45, .45, .9), (.315, .0028, -.08, .013, .0018, 2.5), (.275, .0028, 0.0, .055, .0026, 2.5), (.19, .0028, .08, .14, .0026, 2.5), (.12, .0028, .152, .20, .0018, 2.5))
    mass(p, "wall-far", "case", "shell", (0, 2, 5), (0.0, .008, .160, .3488, .0092, 7), (-.001, .09, .160, .3508, .0096, 7), views=FP)
    mass(p, "wall-left", "case", "shell", (2, 0, 5), (-.3398, .008, 0.0, .0094, .15, 7), (-.3402, .09, .001, .0098, .1512, 7), views=EP)
    near = sway([(.001, 0.0, -.160, .3482, .0092, 7), (-.0015, .045, -.160, .3518, .0097, 7), (.0005, .09, -.160, .3495, .0092, 7)])
    end = sway([(.3398, 0.0, 0.0, .0094, .168, 7), (.3402, .045, .001, .0098, .1712, 7), (.3398, .09, 0.0, .0094, .169, 7)])
    under(p, "near-paper", "case", EP, (6.8, 0, 5.05), *near, layers=4)
    under(p, "end-paper", "case", (F_,), 6.8, *end, layers=4)
    mass(p, "wall-right", "case", "shell", (6, 7, 5), *end)
    mass(p, "wall-near", "case", "shell", (7, 6, 5.1), *near)
    touch(p, "near-touch", "case", "shell2", (7.2, 6, 5.2), (.15, .004, -.1705, .185, .0045, 2.5), (.22, .021, -.171, .118, .005, 2.5), (.28, .042, -.171, .060, .005, 2.5), (.318, .074, -.1705, .021, .0045, 2.5))
    touch(p, "end-touch", "case", "shell2", (6.1, 7.2, 5.2), (.351, .004, .03, .0045, .125, 2.5), (.3515, .016, .025, .005, .134, 2.5), (.3515, .029, .062, .005, .098, 2.5), (.351, .040, .12, .0045, .036, 2.5))
    touch(p, "scuff-front", "case", "scuff", (7.4, 6, 5.2), (-.318, .002, -.1715, .03, .0045, 3), (-.328, .021, -.172, .0195, .005, 3), (-.341, .042, -.1715, .008, .0045, 3))
    touch(p, "scuff-end", "case", "scuff", (6.2, 7.4, 5.2), (.352, .002, -.137, .0045, .03, 3), (.3525, .02, -.148, .005, .0195, 3), (.352, .040, -.160, .0045, .0075, 3))
    touch(p, "depot-sticker", "case", "sticker", (7.5, 6, 5.3), (.113, .028, -.1735, .037, .0045, 6), (.116, .05, -.174, .041, .005, 6), (.113, .072, -.1735, .038, .0045, 6))
    for i, x in enumerate((-.2, .2)):
        mass(p, f"latch-{i + 1}", "case", "steel", (7.7, 5.9, 5.5), (x, .054, -.1735, .018, .005, 5), (x, .072, -.174, .0215, .0055, 5), (x, .0895, -.1735, .019, .005, 5), role="texture")
    line(p, "handle", "handle", "leather", (8, 5, 6), (-.063, .065, -.168, .0098), (-.054, .065, -.186, .0115), (0.0, .0655, -.1895, .0122), (.054, .065, -.186, .0115), (.063, .065, -.168, .0098), bow=False)
    line(p, "handle-tape", "handle", "tape", (8.1, 5.1, 6.1), (-.036, .065, -.1895, .0128), (-.010, .0655, -.190, .0136), (.018, .065, -.1895, .0128))

    pad = [(0.0, .009, 0.0, .329, .150, 12), (.001, .018, 0.0, .3305, .151, 12)]
    under(p, "pad-paper", "case", (P_,), 1.9, *pad)
    mass(p, "pad", "case", "plush", 2, *pad, views=(P_,), role="texture")
    line(p, "bocal-hollow", "case", "plush2", 2.2, (.05, .023, -.136, .006), (.17, .024, -.136, .0125), (.27, .024, -.124, .021), (.309, .024, -.075, .0165), (.322, .023, -.005, .006), views=(P_,))
    line(p, "wing-hollow", "case", "plush2", 2.2, (.2, .023, .062, .005), (.262, .024, .066, .012), (.315, .023, .072, .007), views=(P_,))
    for name, *rings in (("rib-wing", (0.0, .012, .0468, .328, .0072, 5), (-.001, .054, .0472, .330, .0076, 5)), ("rib-boot", (-.102, .012, -.0362, .226, .006, 5), (-.101, .054, -.0366, .228, .0064, 5)), ("rib-end", (.0185, .012, -.090, .0068, .053, 5), (.019, .054, -.0895, .0072, .054, 5))):
        mass(p, name, "case", "plush", 2.4, *rings, views=(P_,))

    lay(p, "strap", "strap", "leather", (2.5, 2.5, 3), [(0.0, .0016, .002, .002, .017, 4), (.13, .0016, .003, .0022, .0195, 4), (.25, .0016, .002, .002, .0175, 4)], LIMB, ALL, True, "texture")
    lay(p, "strap-end", "strap-end", "leather", (2.6, 2.4, 3.2), [(0.0, -.002, .002, .002, .0175, 4), (.13, -.002, .003, .0022, .0198, 4), (.258, -.002, .003, .002, .0165, 4)], LIMB, ALL, True, "texture")
    lay(p, "strap-shine", "strap-end", "shine", (2.7, 2.3, 3.4), [(.13, -.0052, .003, .0016, .005, 3), (.175, -.0054, .005, .0018, .012, 3), (.225, -.0052, .003, .0016, .005, 3)], LIMB, ALL, True, "texture")

    turned(p, "long-tenon-low", "long", "tenon", (2.8, 2.8, 3.9), (-.035, .0155), (.004, .0158), role="texture")
    turned(p, "long-tenon-top", "long", "tenon", (2.8, 2.8, 3.9), (.55, .0168), (.585, .0165), role="texture")
    turned(p, "long", "long", "wood", (3, 3, 4), (0.0, .0200), (.17, .0212), (.36, .0208), (.556, .0230), role="texture")
    turned(p, "long-touch", "long", "wood2", (3.1, 3.1, 4.1), (.06, -.006, -.0189, .005, .0031), (.19, -.0065, -.0182, .0128, .0074), (.38, -.0065, -.0181, .0132, .0069), (.548, -.0065, -.0197, .0122, .0069), role="texture")
    key(p, "long-keys-low", "long", "silver", (3.5, 3.4, 4.4), (.060, .0218, .002, .005), (.09, .0228, .001, .0092), (.122, .0218, .003, .005))
    key(p, "long-keys-top", "long", "silver", (3.5, 3.4, 4.4), (.35, .0225, .002, .0042), (.40, .0238, .002, .0095), (.45, .0235, .002, .0052), (.50, .0248, .001, .0102), (.52, .0238, .002, .005))
    key(p, "low-d-key", "long-key", "silver", (3.6, 3.5, 4.6), (-.140, .001, .002, .0085), (-.09, .0004, .002, .0052), (-.040, .001, .002, .0088), (.004, .0002, .002, .005))

    turned(p, "wing-tenon", "wing", "tenon", (2.8, 2.8, 3.9), (-.035, .0138), (.004, .014), role="texture")
    turned(p, "wing", "wing", "wood", (3, 3, 4), (0.0, .0190), (.16, .0184), (.32, .0180), (.458, .0155), role="texture")
    turned(p, "wing-flare", "wing", "wood", (2.9, 2.9, 3.95), (.150, -.004, 0.0, .011, .0135), (.225, -.0118, 0.0, .0155, .0196), (.325, -.0118, 0.0, .0155, .0198), (.415, -.004, 0.0, .011, .0135), role="texture")
    turned(p, "wing-touch", "wing", "wood2", (3.1, 3.1, 4.1), (.05, -.006, -.0172, .0045, .0028), (.15, -.006, -.0163, .0114, .0064), (.28, -.0085, -.0170, .0138, .0064), (.445, -.005, -.0134, .0088, .0050), role="texture")
    turned(p, "wing-worn", "wing", "worn", (3.2, 3.2, 4.2), (.040, .0165, .002, .003, .005), (.075, .0178, .002, .0045, .0118), (.12, .0174, .003, .0045, .0105), (.16, .0165, .002, .003, .004), role="texture")
    turned(p, "wing-ring", "wing", "silver", (3.2, 3.2, 4.2), (.452, .0176), (.480, .0176), role="texture")
    key(p, "whisper-rod", "wing", "silver", (3.3, 3.3, 4.3), (.19, .0195, .006, .0046), (.33, .019, .0068, .0042), (.455, .0182, .006, .0046))

    turned(p, "boot-cap", "boot", "silver", (3, 3, 4), (0.0, 0, 0, .0190, .0275), (.009, 0, 0, .0255, .0342), (.045, 0, 0, .0252, .0338), role="texture")
    turned(p, "boot-cap-shade", "boot", "silver2", (3.1, 3.1, 4.1), (.005, -.007, -.0195, .0150, .0130), (.043, -.007, -.0220, .0182, .0150), role="texture")
    turned(p, "boot", "boot", "wood", (3, 3, 4), (.043, 0, 0, .0240, .0325), (.17, 0, 0, .0252, .0342), (.31, 0, 0, .0242, .0328), (.43, 0, 0, .0248, .0336))
    turned(p, "boot-touch", "boot", "wood2", (3.1, 3.1, 4.1), (.075, -.007, -.0295, .007, .0045), (.18, -.0075, -.0276, .0185, .0097), (.31, -.0075, -.0282, .018, .0087), (.426, -.0075, -.0267, .018, .0098), role="texture")
    turned(p, "boot-band", "boot", "silver", (3.2, 3.2, 4.2), (.420, 0, 0, .0258, .0346), (.445, 0, 0, .0258, .0346), role="texture")
    turned(p, "boot-worn-thumb", "boot", "worn", (3.2, 3.2, 4.2), (.150, .0225, -.002, .003, .006), (.18, .0242, -.002, .0045, .016), (.215, .0225, -.001, .003, .006), role="texture")
    turned(p, "boot-worn-fingers", "boot", "worn", (3.2, 3.2, 3.8), (.13, -.0225, .001, .003, .006), (.18, -.0242, .003, .0045, .018), (.25, -.0238, .001, .0045, .016), (.30, -.0225, 0.0, .003, .005), role="texture")
    key(p, "boot-rod", "boot", "silver", (3.3, 3.4, 4.3), (.075, .024, .0195, .0046), (.21, .0252, .0205, .0042), (.335, .024, .0195, .0046))
    cup(p, "boot-cup", "boot", "silver", (3.5, 3.4, 4.4), (.250, .0262, .006), .0125, .0042)
    cup(p, "pancake-key", "boot-key", "silver", (3.6, 3.5, 4.6), (-.035, .001, 0.0), .0172, .0045)

    bell(p, (3, 3.5, 4), [(0.0, .0252), (.03, .0258), (.10, .0245), (.21, .0268), (.315, .0304)], [(.315, .0196), (0.0, .0155)],
         [(.310, .0326), (.327, .0332), (.340, .0318)], [(.340, .0205), (.310, .0197)], [(.18, .0170), (.29, .0186)])
    turned(p, "bell-touch", "bell", "wood2", (3.1, 3.6, 4.1), (.035, -.007, -.0223, .0055, .0042), (.11, -.0075, -.0210, .0162, .0076), (.21, -.0078, -.0232, .0178, .0078), (.308, -.0082, -.0255, .0195, .0085), role="texture")
    turned(p, "bell-ring-shade", "bell", "ring2", (3.4, 3.7, 4.4), (.3125, -.0078, -.0190, .0205, .0172), (.337, -.0078, -.0190, .0205, .0172), role="texture")
    key(p, "bell-key", "bell", "silver", (3.5, 3.4, 4.5), (.006, .0268, .001, .0046), (.06, .0272, .002, .0046), (.092, .0278, .002, .0105), (.118, .0272, .002, .0105), (.13, .0265, .002, .004))
    key(p, "bocal", "bocal", "silver", (3, 3, 4), (-.020, 0, 0.0, .0088), (.050, 0, .003, .0084), (.106, 0, .024, .008), (.134, 0, .070, .0076), (.121, 0, .124, .0072), (.080, 0, .161, .0068), (.040, 0, .183, .0062), role="body")
    key(p, "bocal-shade", "bocal", "silver2", (3.1, 3.1, 4.1), (.055, .004, -.0005, .0045), (.108, .004, .021, .0056), (.1385, .004, .068, .0052), (.130, .004, .115, .003))


def s200(p):
    block = sway([(.001, .0235, .001, .3485, .0225, 7), (-.0015, .0235, .11, .352, .0238, 7), (.0015, .0235, .23, .3488, .0225, 7), (0.0, .0235, .339, .3508, .0232, 7)])
    under(p, "lid-block-paper", "lid", ALL, (.9, 7.9, 7.9), *block, lay_with=leaf, layers=4)
    leaf(p, "lid", "shell", (1, 8, 8), *block, solid=False)
    leaf(p, "lid-top", "shell", 0, (0.0, .038, .001, .3488, .0092, 7), (-.0015, .038, .17, .352, .0096, 7), (0.0, .038, .339, .3505, .0092, 7), views=())
    edge = [(0.0, .0235, .312, .3500, .0225, 7), (0.0, .0235, .3398, .3508, .0232, 7)]
    under(p, "lid-edge-paper", "lid", (P_,), 8.85, *edge, lay_with=leaf)
    leaf(p, "lid-edge", "shell", (1.05, 7.9, 8.9), *edge, role="texture", views=(P_,))
    leaf(p, "lid-rim-hinge", "shell", 0, (0.0, .021, .001, .3495, .0205, 7), (0.0, .021, .025, .3485, .020, 7), views=())
    for name, x in (("lid-rim-left", -.3368), ("lid-rim-right", .3368)):
        leaf(p, name, "shell", 0, (x, .021, .001, .0126, .0205, 6), (x, .021, .17, .013, .021, 6), (x, .021, .339, .0126, .0205, 6), views=())
    lining = sway([(0.0, .0215, .025, .322, .007, 6), (.002, .0215, .12, .327, .0075, 6), (-.001, .0215, .22, .322, .007, 6), (.001, .0215, .313, .325, .007, 6)])
    under(p, "lid-paper", "lid", EP, (1.1, 0, 8.1), *lining, lay_with=leaf)
    leaf(p, "lid-lining", "plush", (1.2, 7.8, 8.2), *lining, role="texture")
    fold(p, "lid-fold", "plush2", (1.3, 7.7, 8.3), (.250, .0095, .034, .030, .005, 2.8), (.252, .0095, .065, .058, .008, 2.8), (.266, .0095, .13, .047, .008, 2.8), (.285, .0095, .20, .028, .008, 2.8), (.297, .0095, .275, .010, .005, 2.8))
    fold(p, "lid-side-touch", "shell2", (1.9, 8.8, 8.95), (.3518, .027, .02, .005, .017, 2.5), (.3525, .030, .14, .006, .0145, 2.5), (.3518, .036, .26, .005, .0075, 2.5))
    fold(p, "lid-back-touch", "shell2", (.9, 7.7, 7.8), (.31, .0485, .10, .02, .005, 2.5), (.24, .049, .20, .092, .006, 2.5), (.16, .0485, .31, .165, .005, 2.5))

    tray = sway([(.0015, .004, 0.0, .3482, .1675, 7), (-.0015, .045, .001, .3522, .1712, 7), (.0005, .0895, 0.0, .3500, .1688, 7)])
    under(p, "case-paper", "case", ALL, (6.8, 6.8, .9), *tray, layers=4)
    mass(p, "case", "case", "shell", (7, 7, 1), *tray, solid=False)
    mass(p, "bottom", "case", "shell", 0, (0.0, .004, 0.0, .3482, .1675, 7), (0.0, .013, 0.0, .3505, .1695, 7), views=())
    tray_walls(p, .0126, .0895, 6)
    sole(p, (6.5, 6.5, .9), (.30, .0032, -.06, .025, .0026, 2.5), (.24, .0032, .04, .088, .0032, 2.5), (.15, .0032, .145, .175, .0026, 2.5))
    bed = [(0.0, .012, 0.0, .320, .140, 6), (.002, .023, 0.0, .3245, .1435, 6)]
    under(p, "bed-paper", "case", (P_,), 1.1, *bed)
    mass(p, "bed", "case", "plush", 1.2, *bed, views=(P_,), role="texture")
    line(p, "bocal-hollow", "case", "plush2", 1.3, (.06, .03, -.122, .010), (.17, .031, -.118, .021), (.262, .031, -.098, .030), (.297, .031, -.04, .020), (.306, .03, .025, .008), views=(P_,))
    touch(p, "near-touch", "case", "shell2", (7.2, 7.1, 1.05), (.165, .004, -.1725, .165, .0068, 2.5), (.24, .032, -.1735, .093, .0075, 2.5), (.302, .068, -.1725, .033, .0068, 2.5))
    touch(p, "end-touch", "case", "shell2", (7.1, 7.2, 1.05), (.3515, .004, .07, .0055, .086, 2.5), (.352, .032, .11, .0065, .047, 2.5), (.3515, .068, .139, .0055, .017, 2.5))
    touch(p, "scuff-front", "case", "scuff", (7.4, 7.1, 1.05), (-.312, .003, -.1698, .035, .0052, 3), (-.33, .034, -.1706, .018, .0058, 3), (-.340, .056, -.1698, .008, .0052, 3), views=(E_,))
    line(p, "handle", "handle", "leather", (8, 5, 6), (-.062, .065, -.178, .017), (0.0, .0655, -.182, .0205), (.062, .065, -.178, .017))
    lay(p, "strap", "strap", "leather", (2.5, 2.5, 3), [(-.004, .002, .004, .0025, .0165, 4), (.12, .002, .005, .003, .0185, 4), (.25, .002, .004, .0025, .0165, 4)], LIMB, ALL, True, "texture")
    lay(p, "strap-end", "strap-end", "leather", (2.6, 2.4, 3.2), [(0.0, -.003, .004, .0025, .0168, 4), (.13, -.003, .005, .003, .019, 4), (.255, -.003, .004, .0025, .0162, 4)], LIMB, ALL, True, "texture")

    turned(p, "long", "long", "wood", (3, 3, 4), (-.03, .0185), (.02, .0228), (.30, .0240), (.55, .0252), (.585, .0195), role="texture")
    turned(p, "long-touch", "long", "wood2", (3.1, 3.1, 4.1), (.10, -.008, -.0201, .008, .0049), (.33, -.0085, -.0210, .0158, .0090), (.55, -.008, -.0215, .015, .0083), role="texture")
    key(p, "long-light", "long", "silver", (3.5, 3.4, 4.4), (.05, .0215, .004, .005), (.15, .0232, .003, .0078), (.23, .0222, .005, .0052))
    key(p, "low-d-key", "long-key", "silver", (3.5, 3.4, 4.4), (.040, -.001, .004, .005), (.12, .001, .003, .0088), (.19, .0008, .004, .006))
    turned(p, "wing", "wing", "wood", (3, 3, 4), (-.03, .0165), (.02, .0205), (.17, .0208), (.27, .0242), (.37, .0212), (.478, .0180), role="texture")
    turned(p, "wing-touch", "wing", "wood2", (3.1, 3.1, 4.1), (.13, -.007, -.0175, .007, .0045), (.28, -.0085, -.0209, .0155, .0087), (.46, -.0062, -.0146, .0108, .0064), role="texture")
    turned(p, "wing-worn", "wing", "worn", (3.2, 3.2, 4.2), (.035, .0165, .003, .005, .006), (.095, .0188, .004, .007, .0128), (.16, .0165, .003, .005, .005), role="texture")
    turned(p, "boot-cap", "boot", "silver", (3, 3, 4), (-.004, 0, 0, .0205, .0290), (.012, 0, 0, .0272, .0362), (.058, 0, 0, .0268, .0356), role="texture")
    turned(p, "boot", "boot", "wood", (3, 3, 4), (.055, 0, 0, .0262, .0348), (.24, 0, 0, .0275, .0366), (.445, 0, 0, .0265, .0352), role="texture")
    turned(p, "boot-touch", "boot", "wood2", (3.1, 3.1, 4.1), (.10, -.009, -.0311, .009, .0060), (.26, -.0095, -.0294, .0205, .0113), (.438, -.009, -.0284, .0195, .0104), role="texture")
    turned(p, "boot-worn-fingers", "boot", "worn", (3.2, 3.2, 3.8), (.12, -.0245, .002, .0045, .008), (.21, -.0262, .004, .0065, .0195), (.30, -.0245, .002, .0045, .008), role="texture")
    cup(p, "pancake-key", "boot-key", "silver", (3.6, 3.5, 4.6), (-.030, .002, .004), .0215, .0065)
    bell(p, (3, 3.5, 4), [(0.0, .0268), (.09, .0262), (.20, .0286), (.304, .0322)], [(.304, .0196), (0.0, .0155)],
         [(.298, .0345), (.322, .0352), (.340, .0342)], [(.340, .0215), (.298, .0205)], [(.16, .0170), (.275, .0190)])
    turned(p, "bell-touch", "bell", "wood2", (3.1, 3.6, 4.1), (.06, -.0095, -.0229, .008, .0056), (.17, -.0098, -.0246, .0192, .0097), (.295, -.010, -.0280, .0215, .0105), role="texture")
    key(p, "bocal", "bocal", "silver", (3, 3, 4), (-.020, 0, 0.0, .0142), (.065, 0, .006, .014), (.128, 0, .058, .0135), (.114, 0, .130, .0128), (.040, 0, .183, .0112), role="texture")


def s500(p):
    slab = sway([(0.0, .0225, .001, .3475, .0235, 6), (.002, .0225, .12, .3535, .0252, 6), (-.002, .0225, .23, .3470, .0238, 6), (.002, .0225, .339, .3515, .0246, 6)])
    under(p, "lid-paper", "lid", ALL, (.9, 7.9, 7.9), *slab, lay_with=leaf, layers=4)
    leaf(p, "lid", "shell", (1, 8, 8), *slab, role="texture")
    lining = [(0.0, .001, .034, .302, .012, 5), (.003, .001, .17, .309, .0125, 5), (-.002, .001, .30, .302, .012, 5)]
    under(p, "lining-paper", "lid", (E_,), 1.1, *lining, lay_with=leaf)
    fold(p, "lid-lining", "plush", (1.2, 6.5, 8.2), *lining)
    fold(p, "lid-fold", "plush2", (1.3, 6.4, 0), (.14, -.0095, .06, .145, .010, 2.4), (.19, -.010, .115, .098, .011, 2.4), (.235, -.0095, .195, .044, .010, 2.4), views=EF)
    tray = sway([(.002, 0.0, 0.0, .3465, .1665, 6), (-.002, .045, .001, .3535, .1722, 6), (.001, .0895, 0.0, .3495, .1682, 6)])
    under(p, "case-paper", "case", ALL, (6.8, 6.8, .9), *tray, layers=4)
    mass(p, "case", "case", "shell", (7, 7, 1), *tray)
    bed = [(0.0, .078, 0.0, .312, .138, 5), (.002, .0935, 0.0, .319, .1425, 5)]
    under(p, "bed-paper", "case", (P_,), 1.1, *bed)
    mass(p, "bed", "case", "plush", 1.2, *bed, views=(P_,), role="texture")
    touch(p, "case-touch", "case", "shell2", (7.2, 7.1, 1.05), (.175, .003, -.168, .152, .016, 2.5), (.245, .034, -.170, .084, .0185, 2.5), (.302, .070, -.168, .031, .016, 2.5))
    touch(p, "end-touch", "case", "shell2", (7.1, 7.2, 1.05), (.348, .003, .075, .011, .080, 2.5), (.3495, .034, .112, .0125, .045, 2.5), (.348, .070, .138, .011, .018, 2.5))
    line(p, "handle", "handle", "leather", (8, 5, 6), (-.062, .062, -.176, .023), (0.0, .0625, -.179, .026), (.062, .062, -.176, .023))
    turned(p, "long", "long", "wood", (3, 3, 4), (-.03, .040, -.022, .024, .024), (.25, .040, -.020, .027, .028), (.582, .040, -.022, .026, .026), role="texture")
    turned(p, "wing", "wing", "wood", (3, 3, 4), (-.03, .036, -.032, .023, .023), (.27, .036, -.031, .026, .027), (.476, .036, -.033, .022, .022), role="texture")
    turned(p, "boot", "boot", "wood", (3, 3, 4), (.075, .036, -.034, .027, .030), (.25, .036, -.033, .030, .033), (.443, .036, -.034, .028, .031), role="texture")
    turned(p, "boot-cap", "boot", "silver", (3.1, 3.1, 4.1), (-.008, .036, -.034, .024, .028), (.030, .036, -.033, .032, .035), (.080, .036, -.034, .030, .033), role="texture")
    turned(p, "bell", "bell", "wood", (3, 3, 4), (0.0, .031, -.031, .026, .027), (.14, .031, -.030, .027, .028), (.285, .031, -.031, .031, .032), role="texture")
    turned(p, "bell-ring", "bell", "ring", (3.1, 3.1, 4.1), (.275, .031, -.031, .034, .035), (.340, .031, -.031, .034, .035), role="texture")
    key(p, "bocal", "bocal", "silver", (3, 3, 4), (-.020, .060, .012, .0205), (.065, .060, .018, .0225), (.120, .060, .062, .0225), (.105, .060, .128, .021), (.040, .060, .175, .018))


SHEETS = [
    (50, s50,
     [("The bassoon in four joints side by side in its open case, painted wet: red-brown maple as long strokes of burnt sienna with sepia low on the shadow side, spared ochre where thumbs and fingers wore the varnish through, cap, bands, cups and rods as reserved paper with a blue shade, the bocal a pale question mark over a pooled alizarin corner, the strap folded in front; behind it the lid as a wide pale red field with one deep fold and two pressed creases.",
       "Das Fagott in vier Teilen nebeneinander in seinem offenen Koffer, nass gemalt: rotbrauner Ahorn als lange Striche in gebrannter Siena mit Sepia unten auf der Schattenseite, ausgespartes Ocker, wo Daumen und Finger den Lack durchgerieben haben, Kappe, Ringe, Deckel und Achsen als ausgespartes Papier mit blauem Schatten, der S-Bogen ein helles Fragezeichen über einer Ecke mit stehendem Alizarin, vorn der gefaltete Gurt; dahinter der Deckel als weites hellrotes Feld mit einer tiefen Falte und zwei Druckstellen."),
      ("Envelope 0.70 x 0.49 x 0.43 m. The joints keep their thickness; rods and levers are painted 6 mm wide instead of 4 mm, the bocal 8 to 13 mm instead of 6 to 11 mm, case walls 13 mm instead of 8 mm.",
       "Hülle 0,70 x 0,49 x 0,43 m. Die Teile behalten ihre Dicke; Achsen und Hebel sind 6 mm breit gemalt statt 4 mm, der S-Bogen 8 bis 13 mm statt 6 bis 11 mm, die Kofferwände 13 mm statt 8 mm."),
      ("The scuffed leathercloth is one warm dry stroke per corner; four key cups are tarnished ochre, the others paper; the bed is a floor with six partitions and the colour pooled where nothing lies.",
       "Das abgescheuerte Kunstleder ist ein warmer, trockener Strich je Ecke; vier Klappendeckel sind angelaufenes Ocker, die anderen Papier; das Bett ist ein Boden mit sechs Stegen, und die Farbe steht dort, wo nichts liegt."),
      ("Posts and saddles of the keys, scuffs on the back wall, writing on the sticker beyond two pencil strokes.",
       "Böckchen und Sättel der Klappen, Schrammen an der Rückwand, Schrift auf dem Aufkleber über zwei Bleistiftstriche hinaus.")],
     [("A hollow case of bottom and four walls with floor, partitions and pooled strokes, a lid tray with its lining, four soft joints on their own bones with cups and rods standing on them, a hollow bell with a pale ring and a sepia throat, the bocal as one bent tube, the strap as two thin leaves; every second wash is a body of its own.",
       "Ein hohler Koffer aus Boden und vier Wänden mit Grund, Stegen und getönten Strichen, eine Deckelschale mit Futter, vier weiche Teile an eigenen Knochen mit aufgesetzten Deckeln und Achsen, ein hohles Schallstück mit hellem Ring und Sepia im Schlund, der S-Bogen als ein gebogenes Rohr, der Gurt als zwei dünne Blätter; jede zweite Lavierung ist ein eigener Körper."),
      ("As the 1:50 drawing; second-wash bodies stand 2 to 5 mm proud, because a joint is only 35 to 65 mm thick.",
       "Wie die Zeichnung 1:50; die Körper der zweiten Lavierung stehen 2 bis 5 mm vor, weil ein Teil nur 35 bis 65 mm dick ist."),
      ("Boot, wing and long joint are solid, only the bell is bored; the low E plate and the low D key are bodies of their own and move.",
       "Stiefel, Flügel und Bassröhre sind massiv, nur das Schallstück ist ausgehöhlt; Tief-E-Deckel und Tief-D-Klappe sind eigene Körper und bewegen sich."),
      ("The paper underlays of the drawing.", "Die Papierunterlagen der Zeichnung.")]),
    (100, s100,
     [("Half the size, a bigger brush: a grey frame round a pale red field, four brown strokes with a dark lower side, only the fat boot with a pencil line, on each a short broken light for its keys, two ochre rubs, the bocal a pale hook over one full red stroke, sticker, tape and scuffed corner on the wall.",
       "Halb so gross, ein grösserer Pinsel: ein grauer Rahmen um ein hellrotes Feld, vier braune Striche mit dunkler Unterseite, nur der dicke Stiefel mit Bleistiftlinie, auf jedem ein kurzes, unterbrochenes Licht für die Klappen, zwei Ockerstellen, der S-Bogen ein heller Haken über einem vollen roten Strich, Aufkleber, Klebeband und abgescheuerte Ecke an der Wand."),
      ("Envelope 0.70 x 0.48 x 0.43 m. The joints are painted 2 to 3 mm wider than they are, key lines 9 to 20 mm, the bocal 12 to 18 mm, case walls 19 mm, the handle 24 mm.",
       "Hülle 0,70 x 0,48 x 0,43 m. Die Teile sind 2 bis 3 mm breiter gemalt, als sie sind, Klappenlinien 9 bis 20 mm, der S-Bogen 12 bis 18 mm, Kofferwände 19 mm, der Griff 24 mm."),
      ("Cups and rods of a joint are one or two pale strokes; three partitions stand for six; the strap is one dark leaf with one worn light.",
       "Deckel und Achsen eines Teils sind ein oder zwei helle Striche; drei Stege stehen für sechs; der Gurt ist ein dunkles Blatt mit einem blanken Licht."),
      ("Finger holes, hasps, hinges, strap hook, eye of the cap, sticker ghost, tarnish, all pencil lines inside the contours but one crease.",
       "Fingerlöcher, Überfallen, Scharniere, Gurthaken, Öse der Kappe, Aufkleberspur, Anlaufflecken, alle Bleistiftlinien innerhalb der Konturen ausser einer Falte.")],
     [("Hollow case and lid tray, a floor with three partitions and two pooled strokes, four joints with key strokes standing on them, the bell bored open.",
       "Hohler Koffer und Deckelschale, ein Grund mit drei Stegen und zwei getönten Strichen, vier Teile mit aufgesetzten Klappenstrichen, das Schallstück ausgehöhlt."),
      ("As the 1:100 drawing; second-wash bodies stand 3 to 8 mm proud.", "Wie die Zeichnung 1:100; die Körper der zweiten Lavierung stehen 3 bis 8 mm vor."),
      ("The keys of a joint are soft ridges; low E plate and low D key are one body each on their bones.",
       "Die Klappen eines Teils sind weiche Grate; Tief-E-Deckel und Tief-D-Klappe sind je ein Körper an ihrem Knochen."),
      ("The paper underlays of the drawing.", "Die Papierunterlagen der Zeichnung.")]),
    (200, s200,
     [("One wash per mass: tray and lid each a pale grey block with a pale red field, four brown strokes lying side by side with one dark lower edge, a pale drop at the cap of the boot and at the bell, the bocal a pale hook in the red corner.",
       "Eine Lavierung je Masse: Schale und Deckel je ein hellgrauer Block mit hellrotem Feld, vier braune Striche nebeneinander mit einer dunklen Unterkante, ein heller Tropfen an der Kappe des Stiefels und am Schallstück, der S-Bogen ein heller Haken in der roten Ecke."),
      ("Envelope 0.70 x 0.48 x 0.43 m. The joints are painted 40 to 73 mm wide, the lights on them 10 to 18 mm, the bocal 22 to 28 mm instead of 6 to 11 mm, the rims 25 mm, the handle 124 x 40 mm.",
       "Hülle 0,70 x 0,48 x 0,43 m. Die Teile sind 40 bis 73 mm breit gemalt, die Lichter darauf 10 bis 18 mm, der S-Bogen 22 bis 28 mm statt 6 bis 11 mm, die Ränder 25 mm, der Griff 124 x 40 mm."),
      ("All keys of the long joint are two lights, the low E plate one; the worn varnish is one ochre touch on wing and boot, the scuffs one warm corner.",
       "Alle Klappen der Bassröhre sind zwei Lichter, der Tief-E-Deckel eines; der durchgeriebene Lack ist je ein Ockertupfer auf Flügel und Stiefel, die Schrammen eine warme Ecke."),
      ("Partitions, tenons, latches, sticker, tape, rods, every pencil line but the contours of tray and lid.",
       "Stege, Zapfen, Schlösser, Aufkleber, Klebeband, Achsen, jede Bleistiftlinie ausser den Konturen von Schale und Deckel.")],
     [("A hollow tray of bottom and four walls, a hollow lid, the red floor with its stroke, four joints, the bell bored open, the second touches as bodies of their own.",
       "Eine hohle Schale aus Boden und vier Wänden, ein hohler Deckel, der rote Grund mit seinem Strich, vier Teile, das Schallstück ausgehöhlt, die zweiten Tupfer als eigene Körper."),
      ("As the 1:200 drawing; second-wash bodies on the case stand 6 to 12 mm proud.", "Wie die Zeichnung 1:200; die Körper der zweiten Lavierung am Koffer stehen 6 bis 12 mm vor."),
      ("Walls are 25 mm thick instead of 8 mm; the swelling of the wing is one bulge of the stroke.", "Die Wände sind 25 mm dick statt 8 mm; die Verdickung des Flügels ist ein Bauch des Strichs."),
      ("The paper underlays of the drawing.", "Die Papierunterlagen der Zeichnung.")]),
    (500, s500,
     [("The sign of the object, hardly more than a millimetre on the paper: a pale grey tray in pencil, on its red field brown strokes with a pale drop at boot and bell, the bocal a pale hook, behind it the lid as a red blot in a grey one.",
       "Das Zeichen des Gegenstands, kaum mehr als ein Millimeter auf dem Papier: eine hellgraue Schale im Bleistift, auf ihrem roten Feld braune Striche mit einem hellen Tropfen an Stiefel und Schallstück, der S-Bogen ein heller Haken, dahinter der Deckel als roter Fleck in einem grauen."),
      ("Envelope 0.70 x 0.48 x 0.43 m. The joints keep their length and are painted 44 to 70 mm wide, spread evenly over the tray, the bocal 36 to 45 mm; all lie 30 to 60 mm higher than in the case so that they show over the bed.",
       "Hülle 0,70 x 0,48 x 0,43 m. Die Teile behalten ihre Länge und sind 44 bis 70 mm breit gemalt, gleichmässig über die Schale verteilt, der S-Bogen 36 bis 45 mm; alle liegen 30 bis 60 mm höher als im Koffer, damit sie über dem Bett sichtbar sind."),
      ("Walls, floor and bed are one block with a red top; each joint is one stroke of its own because the poses take it out.",
       "Wände, Boden und Bett sind ein Block mit roter Oberseite; jedes Teil ist ein eigener Strich, weil die Posen es herausnehmen."),
      ("Strap, keys, partitions, the shade on the joints, every trace of use, every pencil line but the contour of the tray.",
       "Gurt, Klappen, Stege, der Schatten auf den Teilen, jede Gebrauchsspur, jede Bleistiftlinie ausser der Kontur der Schale.")],
     [("Tray block with red top, lid slab with red lining and a full alizarin touch, neutral touches on two sides, four brown strokes with their pale ends and the bocal on their bones.",
       "Schalenblock mit roter Oberseite, Deckelplatte mit rotem Futter und einem Tupfer in vollem Alizarin, neutrale Tupfer auf zwei Seiten, vier braune Striche mit ihren hellen Enden und der S-Bogen an ihren Knochen."),
      ("As the 1:500 drawing; the touches on the case stand 7 to 17 mm proud, the one in the lid 10 mm.", "Wie die Zeichnung 1:500; die Tupfer am Koffer stehen 7 bis 17 mm vor, der im Deckel 10 mm."),
      ("Everything is solid.", "Alles ist massiv."),
      ("The paper underlays of the drawing.", "Die Papierunterlagen der Zeichnung.")]),
]
only = [int(a) for a in sys.argv[1:]]
for scale, artist, drawn, modelled in SHEETS:
    if only and scale not in only: continue
    page = Garden(PATH, scale, INK)
    artist(page)
    for shape in (one for view in ALL for one in page.s.views[view] if scale == 200 and one["role"] in ("body", "detail")): shape["penMm"] = 0.13
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
