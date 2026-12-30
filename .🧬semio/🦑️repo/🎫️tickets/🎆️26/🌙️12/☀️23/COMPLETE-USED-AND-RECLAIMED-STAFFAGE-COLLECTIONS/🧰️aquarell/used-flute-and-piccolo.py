"""🪈 Used flute and piccolo in their open cases beside a black sheet-steel music stand in aquarell at 1:50, 1:100, 1:200 and 1:500: dulled silver as pale neutral strokes with paper lights and ochre tarnish on pools of ultramarine plush, black leathercloth and black paint as pale neutral washes with a neutral touch low on the right. Every number is placed by hand."""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.realpath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, ALL, LIMB, text, soft, cut
from c_kit import IDENT
from garden import Garden, orient

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🪑️objects/used-flute-and-piccolo", "floor"
EF, EP, FP = (E_, F_), (E_, P_), (F_, P_)
CASE, PLUSH, SILVER, WORN, STEEL, BARE, NICKEL, LABEL = "leatherette", "plush-lining", "silver-plate-tarnished", "plating-worn", "steel-painted", "steel-bare", "steel-nickel", "paper-label"
FC, FL, PC, PL, ST, DE = "flute-case", "flute-lid", "picc-case", "picc-lid", "stand", "stand-desk"
INK = {"shell": (CASE, "neutral-tint-pale", .85), "shell2": (CASE, "neutral-tint", .62), "shell3": (CASE, "sepia", .5), "paper": (CASE, "paper", .95), "scuff": (CASE, "burnt-sienna-pale", .85),
       "plush": (PLUSH, "ultramarine-pale", .85), "plush2": (PLUSH, "ultramarine", .66), "label": (LABEL, "yellow-ochre-pale", .9), "gt": (LABEL, "graphite", .35),
       "silver": (SILVER, "neutral-tint-pale", .9), "silver2": (SILVER, "neutral-tint", .6), "light": (SILVER, "paper", .95), "tarnish": (SILVER, "yellow-ochre", .68), "worn": (WORN, "yellow-ochre-pale", .92), "hole": (WORN, "sepia", .5),
       "nickel": (NICKEL, "paper", .95), "nickel2": (NICKEL, "shadow-blue", .7),
       "steel": (STEEL, "neutral-tint-pale", .85), "steel2": (STEEL, "neutral-tint", .62), "steel3": (STEEL, "sepia", .5), "gs": (STEEL, "graphite", .35), "sheetpaper": (STEEL, "paper", .95), "bare": (BARE, "shadow-blue", .8), "wear": (STEEL, "paper", .95), "rust": (STEEL, "burnt-sienna", .6), "rubber": ("rubber", "sepia", .5)}
NOTES = text("Used silver-plated flute in three joints and piccolo in two, in their open cases beside a black music stand, painted wet: dulled silver is a pale neutral stroke with paper lights on the keys and yellow ochre where it is tarnished, the dark blue plush is pale ultramarine with full ultramarine pooled around the joints, black leathercloth and black paint are pale neutral washes with neutral tint over the shadow side and sepia in the corners.",
             "Gebrauchte versilberte Querflöte in drei Teilen und Piccolo in zweien, in ihren offenen Koffern neben einem schwarzen Notenständer, nass gemalt: das stumpfe Silber ist ein heller neutraler Strich mit Papierlichtern auf den Klappen und lichtem Ocker, wo es angelaufen ist, der dunkelblaue Plüsch ist helles Ultramarin, um die Teile herum steht volles Ultramarin, schwarzes Kunstleder und schwarzer Lack sind helle neutrale Lavierungen mit Neutraltinte auf der Schattenseite und Sepia in den Ecken.")


def lay(p, id, bone, ink, z, sections, q, views, solid, role):
    """🖌️ One soft body through placed sections in the frame of its bone, for the drawing and the model at once."""
    material, swatch, tone = p.palette[ink]
    if views: p._loft(id, bone, sections, q, swatch, tone, z, role, views)
    if solid: p.add(soft(id, bone, material, swatch, sections, rot=q, tone=tone, role=role))


def mass(p, id, bone, ink, z, *rings, views=ALL, solid=True, role="body"):
    """☁️ A body through level world rings (x, y, z, half x, half z[, exponent]) stacked upward."""
    f = p.s.bones[bone]["frame"]
    lay(p, id, bone, ink, z, [(*p.local(bone, r[:3]), *r[3:]) for r in rings], orient([[f[a][0], -f[a][2], f[a][1]] for a in "uvw"]), views, solid, role)


def leaf(p, id, bone, ink, z, *rings, views=ALL, solid=True, role="body"):
    """📖 A body of a lid through rings (along the hinge, depth from the open side, way from the hinge, half length, half depth[, exponent]), placed from the free edge down to the hinge."""
    lay(p, id, bone, ink, z, [(u, v, -w, *rest) for u, v, w, *rest in rings], IDENT, views, solid, role)


def turned(p, id, bone, ink, z, *rings, views=ALL, solid=True, role="texture"):
    """🪈 A stroke or plate along its bone through rings (u, radius) or (u, v, w, half v, half w[, exponent])."""
    lay(p, id, bone, ink, z, [r if len(r) > 2 else (r[0], 0, 0, r[1], r[1]) for r in rings], LIMB, views, solid, role)


def between(points, keep, closed=False, steps=3):
    """🌊 Hand-placed tuples with `steps` tuples laid between each pair by a spline; the entries from `keep` on are taken over as they are."""
    count = len(points)
    at = (lambda i: points[i % count]) if closed else (lambda i: points[max(0, min(count - 1, i))])
    out = []
    for i in range(count if closed else count - 1):
        a, b, c, d = at(i - 1), at(i), at(i + 1), at(i + 2)
        for t in (step / (steps + 1) for step in range(steps + 1)):
            out.append((*(0.5 * (2 * b[k] + (c[k] - a[k]) * t + (2 * a[k] - 5 * b[k] + 4 * c[k] - d[k]) * t * t + (3 * b[k] - a[k] - 3 * c[k] + d[k]) * t ** 3) for k in range(min(keep, len(b)))), *b[keep:]))
    return out if closed else out + [points[-1]]


def sway(rings):
    """🌊 A stack of rings that swells instead of breaking at every ring."""
    return [(*r[:3], max(r[3], .0008), max(r[4], .0008), *r[5:]) for r in between(rings, 5)]


def touch(p, id, bone, ink, z, *rings, **more):
    """💧 A second wash without a line."""
    mass(p, id, bone, ink, z, *sway(rings), role="texture", **more)


def fold(p, id, bone, ink, z, *rings, **more):
    """💧 A second wash of a lid without a line."""
    leaf(p, id, bone, ink, z, *sway(rings), role="texture", **more)


def line(p, id, bone, ink, z, *points, views=ALL, solid=True, role="texture"):
    """🖌️ One brush line through world points (x, y, z, half width)."""
    material, swatch, tone = p.palette[ink]
    if len(points) > 3: points = between(points, 4)
    p.tube(id, bone, [(*p.local(bone, q[:3]), q[3], q[3]) for q in points], swatch, material, tone, z, views=views, solid=solid, role=role, tips=False)


def key(p, id, bone, ink, z, *points, **more):
    """🎚️ One brush line through points (u, v, w, half width) of a joint."""
    line(p, id, bone, ink, z, *[(*p.world(bone, q[:3]), q[3]) for q in points], **more)


def cup(p, id, bone, ink, z, x, y, w, r, h, **more):
    """🥄 A round key cup seen from above: world centre, radius and half height."""
    mass(p, id, bone, ink, z, (x, y - h, w, r * .92, r * .92), (x + .0003, y, w, r, r * .97), (x, y + h, w, r * .7, r * .7), role="texture", **more)


def glazed(p, id, ink, z, v0, v1, view, *outline):
    """🌊 A swayed second wash on one face of the desk: outline (u, w) drawn in one view and pushed through a few millimetres."""
    material, swatch, tone = p.palette[ink]
    points = between(outline, 2, closed=True)
    if sum(a[1] * b[0] - b[1] * a[0] for a, b in zip(points, points[1:] + points[:1])) < 0: points.reverse()
    p.flat(id, DE, [(u, (v0 + v1) / 2, w) for u, w in points], swatch, tone, z, role="texture", filled=True, closed=True, views=(view,), curve=False)
    p.add(cut(id, DE, material, swatch, [(w, u) for u, w in points], "zx", v0, v1, role="texture", tone=tone))


def sole(p, z, *rings):
    """🌫️ The second wash under the flute case, seen when it hangs from its handle: rings (x, y, z, half x, half y[, exponent]) placed from the handle towards the hinge."""
    lay(p, "flute-sole", FC, "shell2", z, [(*p.local(FC, q[:3]), *q[3:]) for q in sway(rings)], IDENT, ALL, True, "texture")


def under(p, id, bone, views, z, *rings, lay_with=mass):
    """📄 Two layers of bare paper under a wash that must hide what lies behind it."""
    for name in (id, id + "-2"):
        lay_with(p, name, bone, "paper", z, *rings, views=views, solid=False, role="texture")


def s50(p):
    s = p.s
    line(p, "leg-ahead", ST, "steel2", (3, 24, 1), (.31, .3, .21, .0075), (.418, .165, .211, .0072), (.543, .01, .21, .0075))
    line(p, "leg-left", ST, "steel2", (2, 3, 1), (.295, .3, .219, .0075), (.236, .16, .321, .0072), (.177, .01, .4215, .0075), views=FP)
    line(p, "leg-right", ST, "steel2", (3, 3, 1), (.295, .3, .201, .0075), (.237, .158, .1, .0072), (.177, .01, -.0015, .0075))
    for name, x, w in (("ahead", .5485, .21), ("left", .176, .425), ("right", .176, -.005)):
        touch(p, f"foot-{name}", ST, "rubber", (4, 25, 1.1), (x, 0.0, w, .0095, .0095, 3), (x, .009, w, .0105, .0105, 3), (x, .02, w, .0085, .0085, 3))
    for name, x, w, views in (("ahead", .431, .211, EF), ("left", .234, .322, (F_,)), ("right", .234, .098, EF)):
        line(p, f"strut-{name}", ST, "gs", (2.5, 2.5, .9), (.3, .14, .21, .003), (x, .148, w, .003), views=views, role="detail")
    turned(p, "tube-lower", ST, "steel2", (5, 22, 1.2), (.1, .0105), (.3, .0005, 0, .0108, .0108), (.52, -.0008, .0004, .0104, .0104), (.722, .0105))
    turned(p, "tube-upper", ST, "steel2", (5, 22, 1.2), (.722, .0078), (.95, .0006, .0004, .008, .008), (1.155, .0076))
    turned(p, "tube-touch", ST, "steel3", (5.2, 22.2, 1.25), (.33, -.006, .006, .004, .004), (.42, -.0072, .0068, .0062, .006), (.515, -.006, .006, .0038, .004))
    turned(p, "tube-touch-high", ST, "steel3", (5.2, 22.2, 1.25), (.76, -.0045, .0045, .003, .003), (.85, -.0052, .005, .0046, .0046), (.98, -.0045, .0045, .003, .003))
    touch(p, "hub", ST, "steel3", (6, 23, 1.4), (.3, .282, .21, .0145, .0145), (.3005, .3, .21, .0185, .0185), (.3, .318, .21, .014, .014))
    touch(p, "collar", ST, "steel3", (6, 23, 1.4), (.3, .128, .21, .012, .012), (.3, .14, .21, .0155, .0155), (.3, .152, .21, .012, .012))
    touch(p, "clamp", ST, "steel3", (6, 23, 1.4), (.3, .698, .21, .012, .012), (.3005, .715, .21, .0162, .0162), (.3, .732, .21, .0115, .0115))
    line(p, "wing-screw", ST, "nickel2", (6.1, 23.2, 1.5), (.314, .715, .21, .0052), (.324, .7155, .21, .0075), (.334, .715, .21, .0062))
    for name, y0, y1, w in (("chip-low", .336, .374, .0082), ("chip-middle", .524, .583, .0092)):
        turned(p, name, ST, "bare", (5.4, 22.4, 1.3), (y0, .0035, -.0035, .006, .006), ((y0 + y1) / 2 + .004, .0045, -.004, w, w), (y1, .003, -.0035, .0055, .0055))
    touch(p, "chip-rust", ST, "rust", (5.5, 22.5, 1.32), (.298, .5135, .2135, .003, .004), (.299, .5215, .214, .0075, .008), (.297, .5295, .213, .0035, .004))

    sheet = [(-.12, .004, .001, .004, .2385, 14), (-.02, .0043, -.0005, .0042, .2405, 14), (.1, .0039, .001, .004, .239, 14), (.2185, .0041, 0, .004, .2405, 14)]
    under(p, "desk-paper", DE, FP, (0, 19.8, 1.8), *sheet, lay_with=turned)
    turned(p, "desk-paper-3", DE, "sheetpaper", (0, 19.9, 1.9), *sheet, views=FP, solid=False)
    turned(p, "desk", DE, "steel", (0, 20, 2), *sheet, views=FP, role="body")
    turned(p, "desk-edge", DE, "steel2", (7, 0, 0), (-.12, .004, 0, .006, .239, 14), (.05, .0045, 0, .0058, .24, 14), (.2185, .0041, 0, .0052, .239, 14), views=(E_,), solid=False)
    glazed(p, "desk-touch", "steel2", 20.2, -.005, .0001, F_, (-.113, -.02), (-.109, .11), (-.112, .222), (-.055, .233), (.03, .2285), (.108, .231), (.075, .2), (.015, .165), (-.03, .105), (-.072, .045))
    glazed(p, "desk-core", "steel3", 20.4, -.0077, -.0047, F_, (-.111, .135), (-.108, .185), (-.109, .2265), (-.066, .2305), (-.025, .2275), (-.058, .204), (-.083, .172))
    glazed(p, "desk-glaze", "steel2", 2.2, .008, .0127, P_, (.208, -.035), (.2105, -.13), (.208, -.2265), (.12, -.2325), (.02, -.2285), (-.085, -.2325), (-.03, -.2), (.055, -.176), (.12, -.13), (.17, -.075))
    glazed(p, "desk-wear", "wear", 20.6, -.0053, .0001, F_, (.147, .15), (.184, .139), (.214, .164), (.206, .212), (.166, .224), (.139, .19))
    glazed(p, "wear-rust", "rust", 20.7, -.0077, -.0051, F_, (.146, .192), (.158, .186), (.171, .201), (.166, .217), (.149, .211))
    for name, u, a, b in (("bead-low", .023, -.219, .176), ("bead-high", .143, -.218, .13)):
        key(p, name, DE, "gs", (0, 20.5, 0), (u, -.0017, a, .0022), (u + .0015, -.0019, (a + b) / 2, .0022), (u - .0005, -.0017, b, .0022), views=(F_,), role="detail")
    turned(p, "ledge", DE, "steel", 0, (-.1215, .0302, 0, .0215, .2395, 12), (-.1085, .0304, .0005, .0215, .2405, 12), views=(), role="body")
    turned(p, "ledge-top", DE, "steel", (0, 0, 10.4), (-.1215, .0302, 0, .0215, .2395, 12), (-.1185, .0304, .0005, .0215, .2405, 12), views=(P_,), solid=False, role="body")
    turned(p, "ledge-edge", DE, "steel2", (7.1, 0, 0), (-.1225, .0302, 0, .021, .239, 9), (-.1085, .0302, 0, .021, .239, 9), views=(E_,), solid=False)
    turned(p, "lip", DE, "steel2", (7.2, 19.1, 10.6), (-.11, .048, 0, .0048, .2385, 9), (-.1, .0482, .0005, .005, .24, 9), (-.0885, .048, 0, .0046, .238, 9), views=(E_,))
    turned(p, "lip-top", DE, "steel2", (0, 0, 10.6), (-.1215, .0535, 0, .0048, .2385, 9), (-.1185, .0537, .0005, .005, .24, 9), views=(P_,), solid=False)
    touch(p, "desk-block", DE, "steel3", (7.3, 21, 1.6), (.302, 1.139, .21, .0125, .0125, 4), (.3075, 1.16, .21, .0145, .0145, 4), (.312, 1.18, .21, .0115, .0125, 4))

    top = [(.2, .0165, .1095, .199, .0038, 9), (.201, .0168, .058, .2005, .0042, 9), (.2, .0165, .001, .199, .0038, 9)]
    whole = [(.2, .01, .1095, .199, .0098, 9), (.201, .0102, .058, .2005, .0104, 9), (.2, .01, .001, .199, .0098, 9)]
    under(p, "flute-lid-paper", FL, ALL, (.9, 7.9, 7.9), *whole, lay_with=leaf)
    leaf(p, "flute-lid", FL, "shell", (1, 8, 8), *whole, solid=False)
    leaf(p, "flute-lid-top", FL, "shell", 0, *top, views=())
    leaf(p, "flute-lid-hinge", FL, "shell", 0, (.2, .0095, .0075, .199, .0092, 9), (.2, .0095, .001, .199, .0092, 9), views=())
    leaf(p, "flute-lid-free", FL, "shell", (1.6, 7.95, 8.4), (.2, .0096, .1096, .1985, .0092, 9), (.201, .0098, .1015, .1995, .0098, 9), role="texture")
    for name, u in (("left", .0045), ("right", .3955)):
        leaf(p, f"flute-lid-{name}", FL, "shell", 0, (u, .0095, .1092, .0042, .0092, 7), (u, .0095, .055, .0045, .0096, 7), (u, .0095, .001, .0042, .0092, 7), views=())
    lining = [(.2, .0112, .1015, .1915, .0024, 9), (.1995, .011, .055, .1925, .0026, 9), (.2, .0112, .0085, .1915, .0024, 9)]
    under(p, "flute-lining-paper", FL, (E_,), 1.1, *lining, lay_with=leaf)
    leaf(p, "flute-lining", FL, "plush", (1.2, 0, 0), *lining, views=(E_,), role="texture")
    fold(p, "flute-lid-fold", FL, "plush2", (1.3, 0, 0), (.3865, .0078, .098, .0045, .0022, 2.5), (.38, .0076, .08, .0098, .0026, 2.5), (.3665, .0076, .056, .022, .0026, 2.5), (.327, .0076, .033, .0585, .0026, 2.5), (.262, .0078, .013, .116, .0022, 2.5), views=(E_,))
    leaf(p, "flute-label", FL, "label", (1.4, 0, 0), (.199, .0075, .087, .0475, .0022, 8), (.2, .0072, .058, .05, .0024, 8), (.2015, .0075, .0315, .0485, .0022, 8), views=(E_,))
    for i, (way, a, b) in enumerate(((.0725, .166, .231), (.056, .165, .212))):
        lay(p, f"label-line-{i + 1}", FL, "gt", (1.5, 0, 0), [(a, .0046, -way, .0012, .0012), ((a + b) / 2, .0045, -way - .0014, .0012, .0012), (b, .0046, -way, .0012, .0012)], LIMB, (E_,), True, "detail")
    fold(p, "flute-lid-back", FL, "shell2", (.8, 7.7, 7.7), (.375, .0215, .1, .018, .0018, 2.5), (.345, .0218, .075, .049, .0022, 2.5), (.295, .0218, .04, .097, .0022, 2.5), (.24, .0215, .012, .145, .0018, 2.5), views=(F_,))
    fold(p, "flute-lid-end", FL, "shell2", (0, 8.6, 8.6), (.401, .015, .098, .0022, .0032, 2.5), (.4015, .0135, .06, .0026, .0058, 2.5), (.401, .0115, .012, .0022, .0078, 2.5), views=FP)

    floor = [(-.35, .0022, -.21, .1985, .0538, 9), (-.3495, .008, -.21, .2, .055, 9)]
    under(p, "flute-floor-paper", FC, ALL, (5.4, .4, .9), *floor)
    mass(p, "flute-floor", FC, "shell", (5.5, .5, 1), *floor)
    sole(p, (5.3, .45, .9), (-.168, .0015, -.247, .005, .0011, 2.5), (-.179, .0015, -.229, .0185, .0014, 2.5), (-.198, .0015, -.208, .039, .0014, 2.5), (-.232, .0015, -.187, .074, .0014, 2.5), (-.275, .0015, -.166, .116, .0011, 2.5))
    mass(p, "flute-far", FC, "shell", 0, (-.35, .004, -.1592, .1985, .0042, 8), (-.35, .03, -.1592, .1995, .0044, 8), views=())
    mass(p, "flute-left", FC, "shell", 0, (-.5458, .004, -.21, .0042, .0535, 8), (-.546, .03, -.21, .0044, .0545, 8), views=())
    near = sway([(-.35, 0.0, -.2608, .1985, .0042, 8), (-.351, .015, -.2608, .2006, .0046, 8), (-.349, .0302, -.2608, .1988, .0043, 8)])
    end = sway([(-.1542, 0.0, -.21, .0042, .0535, 8), (-.154, .015, -.2095, .0045, .0553, 8), (-.1542, .0302, -.2105, .0042, .054, 8)])
    under(p, "flute-near-paper", FC, EP, (6.8, 0, 1.05), *near)
    under(p, "flute-end-paper", FC, (F_,), 6.8, *end)
    mass(p, "flute-near", FC, "shell", (7, 6, 1.1), *near)
    mass(p, "flute-end", FC, "shell", (6, 7, 1.1), *end, role="body", views=(F_,))
    touch(p, "flute-near-touch", FC, "shell2", (7.2, 6, 1.15), (-.268, .0035, -.2662, .11, .0026, 2.5), (-.236, .011, -.2666, .08, .003, 2.5), (-.203, .0185, -.2664, .0475, .0028, 2.5), (-.172, .0265, -.2662, .017, .0024, 2.5))
    touch(p, "flute-near-core", FC, "shell3", (7.3, 6, 1.2), (-.183, .003, -.2694, .0285, .0022, 3), (-.171, .008, -.2698, .017, .0024, 3), (-.161, .0155, -.2694, .0068, .002, 3))
    touch(p, "flute-end-touch", FC, "shell2", (6.1, 7.2, 1.15), (-.1488, .0035, -.189, .0024, .031, 2.5), (-.1485, .0125, -.18, .0027, .0225, 2.5), (-.1488, .024, -.1665, .0024, .0095, 2.5), views=(F_,))
    touch(p, "flute-scuff-left", FC, "scuff", (7.4, 6, 1.2), (-.53, .002, -.266, .0185, .0022, 3), (-.5355, .0085, -.2662, .0135, .0024, 3), (-.5425, .016, -.266, .006, .002, 3))
    touch(p, "flute-scuff-right", FC, "scuff", (7.5, 6, 1.25), (-.166, .0015, -.2722, .014, .0018, 3), (-.161, .0065, -.2724, .0085, .0018, 3), (-.1565, .012, -.2722, .0038, .0016, 3))
    for i, x in enumerate((-.4525, -.2475)):
        touch(p, f"flute-latch-{i + 1}", FC, "nickel", (7.6, 6, 1.3), (x, .0145, -.267, .0115, .003, 5), (x + .0005, .0225, -.2674, .0135, .0034, 5), (x, .031, -.267, .012, .003, 5))
        touch(p, f"flute-latch-shade-{i + 1}", FC, "nickel2", (7.7, 6, 1.35), (x + .003, .016, -.271, .0085, .0014, 3), (x + .0068, .022, -.2714, .005, .0016, 3), (x + .009, .029, -.271, .002, .0012, 3))
    line(p, "flute-handle", FC, "shell3", (8, 6, 1.4), (-.39, .0155, -.264, .0055), (-.384, .0155, -.279, .0062), (-.367, .0155, -.2858, .0066), (-.35, .0158, -.2872, .0068), (-.333, .0155, -.2858, .0066), (-.316, .0155, -.279, .0062), (-.31, .0155, -.264, .0055))
    bed = [(-.35, .006, -.21, .1905, .0462, 9), (-.3495, .0112, -.21, .1915, .047, 9)]
    under(p, "flute-bed-paper", FC, (P_,), 1.4, *bed)
    mass(p, "flute-bed", FC, "plush", (0, 0, 1.5), *bed, views=(P_,), role="texture")
    line(p, "flute-pool-middle", FC, "plush2", 1.6, (-.535, .0085, -.2118, .003), (-.44, .0085, -.2105, .0058), (-.33, .0085, -.2095, .0065), (-.24, .0085, -.2085, .0078), (-.2, .0085, -.2065, .0066), (-.172, .0085, -.199, .0035), views=(P_,))
    line(p, "flute-pool-end", FC, "plush2", 1.6, (-.166, .0085, -.227, .0035), (-.1655, .0085, -.2, .0055), (-.168, .0085, -.183, .0072), (-.176, .0085, -.1705, .0042), views=(P_,))
    line(p, "flute-pool-near", FC, "plush2", 1.6, (-.48, .0085, -.2515, .0025), (-.392, .0085, -.2465, .0062), (-.3, .0085, -.2505, .0045), (-.19, .0085, -.2505, .0042), (-.168, .0085, -.243, .0028), views=(P_,))
    line(p, "flute-pool-far", FC, "plush2", 1.6, (-.37, .0085, -.1685, .002), (-.29, .0085, -.1675, .0035), (-.2, .0085, -.1672, .0038), (-.17, .0085, -.1675, .0022), views=(P_,))

    turned(p, "body-tube", "body", "silver", (3, 3, 3), (-.012, .0092), (0, .0098), (.16, 0, .0004, .0101, .0101), (.304, .0099), (.309, .0118), (.338, .0117))
    turned(p, "body-shade", "body", "silver2", (3.1, 3.1, 3.1), (.012, -.0045, -.0072, .0036, .003), (.12, -.005, -.0078, .0052, .0036), (.24, -.005, -.0078, .005, .0036), (.333, -.0052, -.0082, .0046, .0038))
    key(p, "body-rod", "body", "silver2", (3.2, 3.2, 3.2), (.03, .0088, -.0125, .0022), (.16, .0089, -.0129, .0024), (.285, .0088, -.0125, .0022))
    for i, (x, w, r) in enumerate(((-.256, -.184, .0072), (-.282, -.1838, .0092), (-.3065, -.1842, .0094), (-.331, -.184, .0093), (-.3555, -.1812, .0094), (-.4095, -.184, .0096))):
        cup(p, f"body-cup-{i + 1}", "body", "light", (3.5, 3.5, 3.5), x, .0353, w, r, .0034)
    for i, (x, r) in enumerate(((-.434, .0094), (-.4585, .0096), (-.4835, .0094))):
        cup(p, f"right-hand-cup-{i + 1}", "rh-keys", "light", (3.5, 3.5, 3.5), x, .0378, -.184, r, .0034)
    key(p, "g-sharp-lever", "body", "light", (3.4, 3.4, 3.6), (.15, .0045, .0125, .0036), (.169, .005, .0138, .0044), (.186, .0045, .0125, .0034))
    key(p, "body-tarnish-high", "body", "tarnish", (3.6, 3.6, 3.6), (.284, .0052, .002, .0035), (.2965, .0058, -.0015, .0068), (.307, .0055, .002, .004))
    key(p, "body-tarnish-low", "body", "tarnish", (3.6, 3.6, 3.6), (.002, .005, -.002, .0036), (.0145, .0058, .001, .0066), (.0285, .005, .002, .0034))
    turned(p, "head-tube", "head", "silver", (4, 4, 3), (-.025, .009), (-.001, .0092), (.001, .0101), (.1, 0, -.0004, .01, .01), (.186, .0092), (.188, .0104), (.1935, .01), (.195, .0082))
    turned(p, "head-shade", "head", "silver2", (4.1, 4.1, 3.1), (.004, -.005, -.0074, .0032, .003), (.075, -.0055, -.008, .005, .0036), (.14, -.0052, -.0078, .0044, .0034), (.188, -.0045, -.0072, .0032, .003))
    key(p, "head-light", "head", "light", (4.2, 4.2, 3.2), (.006, .0068, .0042, .0026), (.055, .0076, .0046, .0036), (.112, .0068, .0042, .0026))
    key(p, "head-tarnish", "head", "tarnish", (4.3, 4.3, 3.3), (.022, .006, -.0035, .003), (.048, .0062, -.0048, .0058), (.076, .006, -.002, .0062), (.1, .0058, .001, .0032))
    mass(p, "head-lip-plate", "head", "worn", (4.4, 4.4, 3.4), (-.22, .0302, -.236, .022, .012, 2.2), (-.2195, .0345, -.2358, .0245, .0142, 2.2), (-.22, .0372, -.236, .0205, .0112, 2.2), role="texture")
    cup(p, "head-embouchure", "head", "hole", (4.5, 4.5, 3.5), -.22, .0368, -.2355, .0068, .0016)
    turned(p, "foot-tube", "foot", "silver", (4, 4, 3), (0, .0106), (.004, .01), (.07, 0, .0004, .0101, .0101), (.122, .0099), (.124, .0117), (.137, .0116))
    turned(p, "foot-shade", "foot", "silver2", (4.1, 4.1, 3.1), (.008, -.005, -.0074, .0034, .003), (.075, -.0055, -.008, .0052, .0036), (.133, -.005, -.0078, .0042, .0034))
    for i, (x, w, r) in enumerate(((-.506, -.236, .0098), (-.476, -.2358, .0098), (-.441, -.232, .0094))):
        cup(p, f"foot-cup-{i + 1}", "foot", "light", (4.5, 4.5, 3.5), x, .0353, w, r, .0034)
    key(p, "foot-touches", "foot", "light", (4.4, 4.4, 3.4), (.102, .0082, .0118, .0044), (.113, .0085, .0125, .0058), (.123, .0082, .0118, .0044))
    key(p, "foot-tarnish", "foot", "tarnish", (4.6, 4.6, 3.6), (.0045, .0052, .001, .0036), (.0125, .0058, -.0015, .0062), (.0205, .0052, .002, .0034))

    ptop = [(.1, .0132, .0745, .0992, .0032, 9), (.1005, .0134, .038, .1003, .0035, 9), (.1, .0132, .001, .0992, .0032, 9)]
    pwhole = [(.1, .008, .0745, .0992, .0078, 9), (.1005, .0082, .038, .1003, .0083, 9), (.1, .008, .001, .0992, .0078, 9)]
    under(p, "picc-lid-paper", PL, ALL, (10.9, 7.9, 7.9), *pwhole, lay_with=leaf)
    leaf(p, "picc-lid", PL, "shell", (11, 8, 8), *pwhole, solid=False)
    leaf(p, "picc-lid-top", PL, "shell", 0, *ptop, views=())
    leaf(p, "picc-lid-hinge", PL, "shell", 0, (.1, .0076, .0065, .0992, .0074, 9), (.1, .0076, .001, .0992, .0074, 9), views=())
    leaf(p, "picc-lid-free", PL, "shell", (11.6, 7.95, 8.4), (.1, .0077, .0746, .0988, .0074, 9), (.1004, .0078, .068, .0997, .0078, 9), role="texture")
    for name, u in (("left", .004), ("right", .196)):
        leaf(p, f"picc-lid-{name}", PL, "shell", 0, (u, .0076, .0744, .0037, .0074, 7), (u, .0077, .038, .004, .0077, 7), (u, .0076, .001, .0037, .0074, 7), views=())
    plining = [(.1, .009, .068, .0925, .002, 9), (.1, .0088, .038, .0935, .0022, 9), (.1, .009, .007, .0925, .002, 9)]
    under(p, "picc-lining-paper", PL, (E_,), 11.1, *plining, lay_with=leaf)
    leaf(p, "picc-lining", PL, "plush", (11.2, 0, 0), *plining, views=(E_,), role="texture")
    fold(p, "picc-lid-fold", PL, "plush2", (11.3, 0, 0), (.1885, .006, .063, .0035, .0018, 2.5), (.182, .0058, .046, .0095, .0021, 2.5), (.166, .0058, .028, .0245, .0021, 2.5), (.132, .006, .0105, .0565, .0018, 2.5), views=(E_,))
    fold(p, "picc-lid-end", PL, "shell2", (0, 8.6, 8.6), (.2008, .0118, .066, .002, .0026, 2.5), (.2012, .0105, .04, .0023, .0046, 2.5), (.2008, .0092, .01, .002, .0062, 2.5), views=FP)
    pfloor = [(-.4, 0.0, -.41, .0988, .0362, 9), (-.3997, .007, -.41, .1, .0374, 9)]
    under(p, "picc-floor-paper", PC, ALL, (10.4, .4, .9), *pfloor)
    mass(p, "picc-floor", PC, "shell", (10.5, .5, 1), *pfloor)
    mass(p, "picc-far", PC, "shell", 0, (-.4, .004, -.376, .0988, .0034, 8), (-.4, .024, -.376, .0995, .0036, 8), views=())
    mass(p, "picc-left", PC, "shell", 0, (-.4963, .004, -.41, .0034, .0364, 8), (-.4965, .024, -.41, .0036, .037, 8), views=())
    pnear = sway([(-.4, 0.0, -.444, .0988, .0034, 8), (-.4006, .012, -.444, .1004, .0037, 8), (-.3995, .0242, -.444, .099, .0035, 8)])
    pend = sway([(-.3037, 0.0, -.41, .0034, .0362, 8), (-.3035, .012, -.4097, .0037, .0376, 8), (-.3037, .0242, -.4102, .0034, .0365, 8)])
    under(p, "picc-near-paper", PC, EP, (16.8, 0, 1.05), *pnear)
    under(p, "picc-end-paper", PC, (F_,), 6.8, *pend)
    mass(p, "picc-near", PC, "shell", (17, 6, 1.1), *pnear)
    mass(p, "picc-end", PC, "shell", (6, 7, 1.1), *pend, views=(F_,))
    touch(p, "picc-near-touch", PC, "shell2", (17.2, 6, 1.15), (-.355, .003, -.4486, .05, .0022, 2.5), (-.338, .01, -.449, .034, .0025, 2.5), (-.317, .0195, -.4486, .0128, .002, 2.5))
    touch(p, "picc-end-touch", PC, "shell2", (6.1, 7.2, 1.15), (-.2992, .003, -.395, .002, .0195, 2.5), (-.299, .0105, -.389, .0023, .0135, 2.5), (-.2992, .02, -.3805, .002, .0052, 2.5), views=(F_,))
    touch(p, "picc-scuff", PC, "scuff", (17.4, 6, 1.2), (-.487, .0015, -.4488, .0115, .0018, 3), (-.4905, .007, -.449, .0078, .002, 3), (-.4945, .013, -.4488, .0036, .0016, 3))
    touch(p, "picc-latch", PC, "nickel", (17.6, 6, 1.3), (-.4, .011, -.4492, .0105, .0026, 5), (-.3995, .018, -.4496, .0125, .003, 5), (-.4, .025, -.4492, .011, .0026, 5))
    pbed = [(-.4, .005, -.41, .0922, .0302, 9), (-.3998, .0095, -.41, .093, .031, 9)]
    under(p, "picc-bed-paper", PC, (P_,), 1.4, *pbed)
    mass(p, "picc-bed", PC, "plush", (0, 0, 1.5), *pbed, views=(P_,), role="texture")
    line(p, "picc-pool-middle", PC, "plush2", 1.6, (-.486, .0072, -.411, .0025), (-.42, .0072, -.41, .0046), (-.355, .0072, -.4095, .0055), (-.32, .0072, -.411, .0056), (-.312, .0072, -.424, .004), views=(P_,))
    line(p, "picc-pool-near", PC, "plush2", 1.6, (-.488, .0072, -.4335, .0028), (-.472, .0072, -.4355, .0034), (-.42, .0072, -.4362, .0026), (-.35, .0072, -.436, .003), (-.315, .0072, -.434, .0036), views=(P_,))
    turned(p, "picc-body-tube", "picc-body", "silver", (13, 3, 3), (0, .0066), (.08, 0, .0003, .0072, .0072), (.16, .0076), (.166, .0086), (.185, .0085))
    turned(p, "picc-body-shade", "picc-body", "silver2", (13.1, 3.1, 3.1), (.008, -.0035, -.0042, .0024, .0028), (.095, -.004, -.0046, .0036, .0038), (.18, -.0042, -.005, .0032, .0036))
    key(p, "picc-body-rod", "picc-body", "silver2", (13.2, 3.2, 3.2), (.012, .0064, .0004, .0026), (.09, .0068, .0008, .0036), (.158, .0064, .0004, .0028))
    for i, x in enumerate((-.452, -.434, -.416, -.392, -.374, -.356)):
        cup(p, f"picc-cup-{i + 1}", "picc-body", "light", (13.5, 3.5, 3.5), x, .0246, -.394 + (.0004 if i % 2 else -.0003), .0066, .0028)
    turned(p, "picc-head-tube", "picc-head", "silver", (14, 4, 3), (-.015, .0066), (0, .0076), (.07, 0, -.0003, .0078, .0078), (.126, .0074), (.128, .0084), (.135, .0078))
    turned(p, "picc-head-shade", "picc-head", "silver2", (14.1, 4.1, 3.1), (.003, -.0036, -.0044, .0024, .0028), (.06, -.0042, -.0048, .0036, .0038), (.128, -.0038, -.0046, .0026, .0032))
    key(p, "picc-head-dull", "picc-head", "silver2", (14.2, 4.2, 3.2), (.006, .0066, -.0012, .0024), (.06, .007, -.0018, .0034), (.124, .0066, -.0012, .0026))
    key(p, "picc-head-tarnish", "picc-head", "tarnish", (14.3, 4.3, 3.3), (.012, .0045, -.0015, .0028), (.034, .0048, -.0025, .005), (.058, .0045, .001, .003))
    mass(p, "picc-lip-plate", "picc-head", "worn", (14.4, 4.4, 3.4), (-.36, .0232, -.426, .0155, .0088, 2.2), (-.3597, .0264, -.4259, .0172, .0105, 2.2), (-.36, .0286, -.426, .0142, .0082, 2.2), role="texture")
    cup(p, "picc-embouchure", "picc-head", "hole", (14.5, 4.5, 3.5), -.36, .0284, -.4256, .0052, .0012)

    s.ground(E_, "ground-cases", ROOT, [(-.585, 0.0), (-.36, .008), (-.14, 0.0), (-.04, -.014), (-.2, -.034), (-.49, -.026)])
    s.ground(E_, "ground-stand", ROOT, [(.13, 0.0), (.34, .008), (.55, 0.0), (.68, -.015), (.44, -.036), (.2, -.026)])
    s.ground(F_, "ground-cases", ROOT, [(-.47, 0.0), (-.3, .007), (-.15, 0.0), (-.085, -.012), (-.24, -.031), (-.41, -.022)])
    s.ground(F_, "ground-stand", ROOT, [(-.035, 0.0), (.2, .008), (.44, 0.0), (.56, -.016), (.32, -.037), (.06, -.026)])
    s.ground(P_, "ground-flute-case", ROOT, [(-.15, -.16), (-.147, -.215), (-.15, -.262), (-.17, -.268), (-.3, -.268), (-.46, -.2675), (-.36, -.281), (-.22, -.287), (-.145, -.283), (-.128, -.268), (-.126, -.21)])
    s.ground(P_, "ground-picc-case", ROOT, [(-.299, -.385), (-.296, -.42), (-.299, -.45), (-.32, -.4535), (-.4, -.4535), (-.47, -.453), (-.41, -.464), (-.33, -.469), (-.293, -.466), (-.279, -.452), (-.278, -.41)])
    s.ground(P_, "ground-stand", ROOT, [(.378, .13), (.381, .05), (.375, -.033), (.35, -.038), (.29, -.0385), (.22, -.038), (.27, -.052), (.34, -.058), (.385, -.054), (.401, -.036), (.403, .05), (.396, .11)])


def s100(p):
    s = p.s
    line(p, "leg-ahead", ST, "steel2", (3, 24, 1), (.31, .3, .21, .0115), (.42, .163, .212, .011), (.541, .012, .21, .012))
    line(p, "leg-left", ST, "steel2", (2, 3, 1), (.295, .3, .22, .0115), (.234, .16, .323, .011), (.18, .012, .417, .012), views=FP)
    line(p, "leg-right", ST, "steel2", (3, 3, 1), (.295, .3, .2, .0115), (.236, .158, .098, .011), (.18, .012, .003, .012))
    turned(p, "tube-lower", ST, "steel2", (5, 22, 1.2), (.1, .0135), (.42, .0014, -.0008, .0142, .0142), (.722, .0136))
    turned(p, "tube-upper", ST, "steel2", (5, 22, 1.2), (.722, .0108), (.94, -.001, .0008, .0112, .0112), (1.155, .0108))
    turned(p, "tube-touch", ST, "steel3", (5.2, 22.2, 1.25), (.35, -.008, .0075, .005, .005), (.5, -.0095, .009, .0082, .008), (.68, -.008, .0075, .005, .005))
    touch(p, "hub", ST, "steel3", (6, 23, 1.4), (.3, .276, .21, .0175, .0175), (.301, .3, .21, .0225, .0225), (.3, .325, .21, .0165, .0165))
    sheet = [(-.12, .0015, .002, .0065, .2375, 12), (.05, .0019, -.002, .0068, .241, 12), (.2175, .0015, .001, .0062, .239, 12)]
    under(p, "desk-paper", DE, FP, (0, 19.8, 1.8), *sheet, lay_with=turned)
    turned(p, "desk-paper-3", DE, "sheetpaper", (0, 19.9, 1.9), *sheet, views=FP, solid=False)
    turned(p, "desk", DE, "steel", (0, 20, 2), *sheet, views=FP, role="body")
    turned(p, "desk-edge", DE, "steel2", (7, 0, 0), (-.12, .0015, 0, .0105, .239, 12), (.06, .0021, 0, .0102, .24, 12), (.217, .0015, 0, .0088, .239, 12), views=(E_,), solid=False)
    glazed(p, "desk-touch", "steel2", 20.2, -.012, -.004, F_, (-.107, -.205), (-.103, -.03), (-.107, .13), (-.101, .221), (-.01, .2275), (.048, .206), (.004, .135), (-.043, .035), (-.072, -.085))
    glazed(p, "desk-core", "steel3", 20.4, -.015, -.0115, F_, (-.105, .125), (-.102, .2215), (-.03, .224), (-.066, .18))
    glazed(p, "desk-glaze", "steel2", 2.2, .007, .014, P_, (.203, -.03), (.206, -.14), (.202, -.222), (.075, -.2275), (-.06, -.2235), (.02, -.175), (.115, -.115))
    glazed(p, "desk-wear", "wear", 20.6, -.0123, -.004, F_, (.138, .152), (.183, .136), (.209, .176), (.176, .22), (.134, .2))
    turned(p, "ledge", DE, "steel2", (7.1, 19, 10.4), (-.1215, .0295, 0, .0215, .237, 10), (-.0985, .03, .001, .0215, .24, 10), views=(E_,))
    turned(p, "ledge-top", DE, "steel2", (0, 0, 10.4), (-.1265, .0295, 0, .0215, .237, 10), (-.1135, .03, .001, .0215, .24, 10), views=(P_,), solid=False)

    whole = [(.2, .01, .1095, .1985, .0105, 8), (.2015, .0104, .055, .2015, .0115, 8), (.2, .01, .001, .1985, .0105, 8)]
    under(p, "flute-lid-paper", FL, ALL, (.9, 7.9, 7.9), *whole, lay_with=leaf)
    leaf(p, "flute-lid", FL, "shell", (1, 8, 8), *whole, solid=False)
    leaf(p, "flute-lid-top", FL, "shell", 0, (.2, .0165, .1095, .1985, .0045, 8), (.2015, .017, .055, .201, .005, 8), (.2, .0165, .001, .1985, .0045, 8), views=())
    leaf(p, "flute-lid-hinge", FL, "shell", 0, (.2, .01, .0125, .1985, .0102, 8), (.2, .01, .001, .1985, .0102, 8), views=())
    leaf(p, "flute-lid-free", FL, "shell", (1.6, 7.95, 8.4), (.2, .01, .1096, .198, .0102, 8), (.201, .0102, .097, .2, .0108, 8), role="texture")
    for name, u in (("left", .0068), ("right", .3932)):
        leaf(p, f"flute-lid-{name}", FL, "shell", 0, (u, .01, .1092, .0065, .0102, 6), (u, .0102, .055, .007, .0106, 6), (u, .01, .001, .0065, .0102, 6), views=())
    lining = [(.2, .0105, .096, .1865, .0028, 8), (.199, .0103, .055, .1885, .003, 8), (.2, .0105, .013, .1865, .0028, 8)]
    under(p, "flute-lining-paper", FL, (E_,), 1.1, *lining, lay_with=leaf)
    leaf(p, "flute-lining", FL, "plush", (1.2, 0, 0), *lining, views=(E_,), role="texture")
    fold(p, "flute-lid-fold", FL, "plush2", (1.3, 0, 0), (.381, .006, .092, .0055, .0032, 2.5), (.368, .0056, .067, .0185, .004, 2.5), (.327, .0056, .04, .058, .004, 2.5), (.252, .006, .0175, .123, .0032, 2.5), views=(E_,))
    fold(p, "flute-lid-end", FL, "shell2", (0, 8.6, 8.6), (.4015, .0155, .095, .004, .0042, 2.5), (.402, .0135, .052, .0046, .0075, 2.5), (.4015, .012, .012, .004, .0088, 2.5), views=FP)
    floor = [(-.35, .0024, -.21, .198, .0535, 8), (-.349, .011, -.21, .2, .055, 8)]
    under(p, "flute-floor-paper", FC, ALL, (5.4, .4, .9), *floor)
    mass(p, "flute-floor", FC, "shell", (5.5, .5, 1), *floor)
    sole(p, (5.3, .45, .9), (-.176, .0016, -.232, .009, .0012, 2.5), (-.21, .0016, -.198, .044, .0015, 2.5), (-.285, .0016, -.17, .117, .0012, 2.5))
    mass(p, "flute-far", FC, "shell", 0, (-.35, .004, -.1612, .198, .006, 7), (-.35, .03, -.1612, .1995, .0063, 7), views=())
    mass(p, "flute-left", FC, "shell", 0, (-.5438, .004, -.21, .006, .053, 7), (-.544, .03, -.21, .0063, .0545, 7), views=())
    near = sway([(-.35, 0.0, -.2588, .198, .006, 7), (-.352, .015, -.2588, .2015, .0066, 7), (-.3485, .0305, -.2588, .1985, .0061, 7)])
    end = sway([(-.1562, 0.0, -.21, .006, .0532, 7), (-.156, .015, -.209, .0065, .0558, 7), (-.1562, .0305, -.2108, .006, .0538, 7)])
    under(p, "flute-near-paper", FC, EP, (6.8, 0, 1.05), *near)
    under(p, "flute-end-paper", FC, (F_,), 6.8, *end)
    mass(p, "flute-near", FC, "shell", (7, 6, 1.1), *near)
    mass(p, "flute-end", FC, "shell", (6, 7, 1.1), *end, views=(F_,))
    touch(p, "flute-near-touch", FC, "shell2", (7.2, 6, 1.15), (-.275, .0045, -.2668, .117, .0042, 2.5), (-.228, .014, -.2674, .071, .0048, 2.5), (-.177, .0245, -.2668, .0205, .004, 2.5))
    touch(p, "flute-end-touch", FC, "shell2", (6.1, 7.2, 1.15), (-.1486, .0045, -.187, .0038, .0325, 2.5), (-.148, .014, -.178, .0044, .0232, 2.5), (-.1486, .0245, -.1655, .0038, .0095, 2.5), views=(F_,))
    touch(p, "flute-scuff", FC, "scuff", (7.4, 6, 1.2), (-.523, .0035, -.2668, .024, .0036, 3), (-.531, .0115, -.267, .0165, .004, 3), (-.5405, .02, -.2668, .007, .0032, 3))
    bed = [(-.35, .008, -.21, .1865, .0432, 8), (-.349, .0142, -.21, .1885, .0445, 8)]
    under(p, "flute-bed-paper", FC, (P_,), 1.4, *bed)
    mass(p, "flute-bed", FC, "plush", (0, 0, 1.5), *bed, views=(P_,), role="texture")
    line(p, "flute-pool-middle", FC, "plush2", 1.6, (-.53, .0085, -.2105, .0055), (-.4, .0085, -.2095, .0088), (-.27, .0085, -.2085, .0098), (-.195, .0085, -.2035, .0098), (-.172, .0085, -.188, .0088), (-.171, .0085, -.1755, .005), views=(P_,))
    line(p, "flute-pool-gap", FC, "plush2", 1.6, (-.404, .0085, -.222, .005), (-.3935, .0085, -.237, .0078), (-.395, .0085, -.249, .0045), views=(P_,))
    turned(p, "body-tube", "body", "silver", (3, 3, 3), (-.012, .0122), (.16, 0, .0006, .013, .013), (.306, .0126), (.31, .0145), (.338, .0143))
    turned(p, "body-shade", "body", "silver2", (3.1, 3.1, 3.1), (.01, -.006, -.0092, .0042, .004), (.17, -.0068, -.0102, .0066, .005), (.33, -.0065, -.0102, .0056, .005))
    key(p, "body-keys", "body", "light", (3.5, 3.5, 3.5), (.162, .0122, .0015, .0062), (.196, .0128, .0008, .0086), (.243, .0128, .0002, .0084), (.281, .0122, .001, .006))
    key(p, "body-key-high", "body", "light", (3.5, 3.5, 3.5), (.113, .0124, .0005, .0074), (.121, .0126, 0, .0082), (.129, .0124, .0005, .0074))
    line(p, "right-hand-keys", "rh-keys", "light", (3.5, 3.5, 3.5), (-.491, .0355, -.184, .0066), (-.459, .0362, -.1836, .0086), (-.427, .0355, -.184, .0066))
    key(p, "body-tarnish", "body", "tarnish", (3.6, 3.6, 3.6), (.292, .0072, .002, .0062), (.307, .0078, -.002, .0104), (.322, .0072, .002, .006))
    turned(p, "head-tube", "head", "silver", (4, 4, 3), (-.025, .0118), (0, .0126), (.095, 0, -.0006, .013, .013), (.184, .0122), (.195, .0114))
    turned(p, "head-shade", "head", "silver2", (4.1, 4.1, 3.1), (0, -.006, -.0092, .0042, .004), (.085, -.007, -.0104, .0064, .0048), (.186, -.006, -.0092, .0046, .0044))
    key(p, "head-tarnish", "head", "tarnish", (4.3, 4.3, 3.3), (.012, .0072, -.001, .0045), (.044, .0078, -.0028, .0084), (.084, .0072, .0015, .0046))
    mass(p, "head-lip-plate", "head", "worn", (4.4, 4.4, 3.4), (-.22, .0295, -.236, .0235, .0145, 2.2), (-.2195, .036, -.2358, .0275, .0175, 2.2), (-.22, .0405, -.236, .0215, .0132, 2.2), role="texture")
    turned(p, "foot-tube", "foot", "silver", (4, 4, 3), (0, .0126), (.07, 0, .0006, .013, .013), (.121, .0126), (.125, .0145), (.137, .0143))
    turned(p, "foot-shade", "foot", "silver2", (4.1, 4.1, 3.1), (.006, -.006, -.0092, .0044, .004), (.07, -.007, -.0104, .0064, .0048), (.132, -.0065, -.0098, .005, .0046))
    key(p, "foot-keys", "foot", "light", (4.5, 4.5, 3.5), (.024, .0122, 0, .0068), (.064, .0128, .0006, .0088), (.106, .0122, .0035, .0066))

    pwhole = [(.1, .008, .0745, .099, .0084, 8), (.101, .0083, .037, .101, .0092, 8), (.1, .008, .001, .099, .0084, 8)]
    under(p, "picc-lid-paper", PL, ALL, (10.9, 7.9, 7.9), *pwhole, lay_with=leaf)
    leaf(p, "picc-lid", PL, "shell", (11, 8, 8), *pwhole, solid=False)
    leaf(p, "picc-lid-top", PL, "shell", 0, (.1, .0132, .0745, .099, .0038, 8), (.101, .0136, .037, .1005, .0042, 8), (.1, .0132, .001, .099, .0038, 8), views=())
    leaf(p, "picc-lid-hinge", PL, "shell", 0, (.1, .008, .0105, .099, .0082, 8), (.1, .008, .001, .099, .0082, 8), views=())
    leaf(p, "picc-lid-free", PL, "shell", (11.6, 7.95, 8.4), (.1, .008, .0746, .0985, .0082, 8), (.1008, .0082, .0635, .1, .0086, 8), role="texture")
    for name, u in (("left", .0058), ("right", .1942)):
        leaf(p, f"picc-lid-{name}", PL, "shell", 0, (u, .008, .0744, .0055, .0082, 6), (u, .0082, .037, .0058, .0085, 6), (u, .008, .001, .0055, .0082, 6), views=())
    plining = [(.1, .0085, .063, .088, .0024, 8), (.0995, .0083, .037, .0895, .0026, 8), (.1, .0085, .011, .088, .0024, 8)]
    under(p, "picc-lining-paper", PL, (E_,), 11.1, *plining, lay_with=leaf)
    leaf(p, "picc-lining", PL, "plush", (11.2, 0, 0), *plining, views=(E_,), role="texture")
    fold(p, "picc-lid-fold", PL, "plush2", (11.3, 0, 0), (.182, .0045, .059, .0052, .0026, 2.5), (.172, .0042, .04, .0145, .0032, 2.5), (.14, .0045, .0165, .0445, .0026, 2.5), views=(E_,))
    fold(p, "picc-lid-end", PL, "shell2", (0, 8.6, 8.6), (.2015, .0125, .062, .0036, .0034, 2.5), (.202, .0108, .035, .004, .006, 2.5), (.2015, .0095, .01, .0036, .007, 2.5), views=FP)
    pfloor = [(-.4, 0.0, -.41, .0985, .036, 8), (-.3993, .0095, -.41, .1, .0374, 8)]
    under(p, "picc-floor-paper", PC, ALL, (10.4, .4, .9), *pfloor)
    mass(p, "picc-floor", PC, "shell", (10.5, .5, 1), *pfloor)
    mass(p, "picc-far", PC, "shell", 0, (-.4, .004, -.3775, .0985, .0048, 7), (-.4, .024, -.3775, .0995, .005, 7), views=())
    mass(p, "picc-left", PC, "shell", 0, (-.495, .004, -.41, .0048, .036, 7), (-.495, .024, -.41, .005, .037, 7), views=())
    pnear = sway([(-.4, 0.0, -.4425, .0985, .0048, 7), (-.4012, .012, -.4425, .101, .0053, 7), (-.399, .0245, -.4425, .099, .0049, 7)])
    pend = sway([(-.305, 0.0, -.41, .0048, .036, 7), (-.3048, .012, -.4094, .0053, .038, 7), (-.305, .0245, -.4105, .0048, .0365, 7)])
    under(p, "picc-near-paper", PC, EP, (16.8, 0, 1.05), *pnear)
    under(p, "picc-end-paper", PC, (F_,), 6.8, *pend)
    mass(p, "picc-near", PC, "shell", (17, 6, 1.1), *pnear)
    mass(p, "picc-end", PC, "shell", (6, 7, 1.1), *pend, views=(F_,))
    touch(p, "picc-near-touch", PC, "shell2", (17.2, 6, 1.15), (-.36, .004, -.4488, .054, .0034, 2.5), (-.337, .012, -.4494, .031, .004, 2.5), (-.3135, .0195, -.4488, .009, .0032, 2.5))
    touch(p, "picc-end-touch", PC, "shell2", (6.1, 7.2, 1.15), (-.2988, .004, -.394, .0032, .0205, 2.5), (-.2982, .012, -.3875, .0037, .0135, 2.5), (-.2988, .0195, -.3795, .0032, .005, 2.5), views=(F_,))
    pbed = [(-.4, .007, -.41, .0885, .0272, 8), (-.3994, .012, -.41, .0898, .0284, 8)]
    under(p, "picc-bed-paper", PC, (P_,), 1.4, *pbed)
    mass(p, "picc-bed", PC, "plush", (0, 0, 1.5), *pbed, views=(P_,), role="texture")
    line(p, "picc-pool", PC, "plush2", 1.6, (-.482, .007, -.4095, .0048), (-.4, .007, -.409, .0062), (-.33, .007, -.4095, .0066), (-.3155, .007, -.4195, .0058), (-.316, .007, -.43, .0036), views=(P_,))
    turned(p, "picc-body-tube", "picc-body", "silver", (13, 3, 3), (0, .0092), (.09, 0, .0004, .0098, .0098), (.16, .0098), (.166, .0108), (.185, .0106))
    turned(p, "picc-body-shade", "picc-body", "silver2", (13.1, 3.1, 3.1), (.006, -.0046, -.0068, .0032, .003), (.09, -.0054, -.0078, .0046, .0037), (.18, -.005, -.0076, .0042, .0036))
    key(p, "picc-keys", "picc-body", "light", (13.5, 3.5, 3.5), (.036, .0088, 0, .005), (.085, .0094, .0004, .0068), (.14, .0088, 0, .005))
    turned(p, "picc-head-tube", "picc-head", "silver", (14, 4, 3), (-.015, .009), (.06, 0, -.0004, .0098, .0098), (.135, .0092))
    turned(p, "picc-head-shade", "picc-head", "silver2", (14.1, 4.1, 3.1), (-.008, -.0046, -.0068, .0032, .003), (.055, -.0054, -.0078, .0046, .0037), (.13, -.0046, -.007, .0034, .0032))
    mass(p, "picc-lip-plate", "picc-head", "worn", (14.4, 4.4, 3.4), (-.36, .0222, -.426, .0165, .0108, 2.2), (-.3595, .0268, -.4258, .0195, .0128, 2.2), (-.36, .0302, -.426, .0152, .0098, 2.2), role="texture")
    s.ground(E_, "ground-cases", ROOT, [(-.6, 0.0), (-.36, .012), (-.13, 0.0), (-.01, -.024), (-.19, -.054), (-.5, -.04)])
    s.ground(E_, "ground-stand", ROOT, [(.115, 0.0), (.33, .012), (.56, 0.0), (.7, -.025), (.45, -.056), (.19, -.04)])
    s.ground(F_, "ground-cases", ROOT, [(-.485, 0.0), (-.3, .011), (-.15, 0.0), (-.075, -.02), (-.24, -.05), (-.42, -.036)])
    s.ground(F_, "ground-stand", ROOT, [(-.05, 0.0), (.2, .012), (.45, 0.0), (.59, -.025), (.33, -.057), (.05, -.04)])
    s.ground(P_, "ground-flute-case", ROOT, [(-.147, -.17), (-.144, -.22), (-.147, -.268), (-.18, -.274), (-.31, -.274), (-.45, -.273), (-.35, -.292), (-.21, -.3), (-.138, -.295), (-.115, -.272), (-.113, -.215)])
    s.ground(P_, "ground-picc-case", ROOT, [(-.297, -.39), (-.294, -.425), (-.298, -.455), (-.33, -.458), (-.4, -.4585), (-.465, -.458), (-.4, -.474), (-.33, -.481), (-.288, -.477), (-.268, -.456), (-.267, -.415)])
    s.ground(P_, "ground-stand", ROOT, [(.38, .12), (.384, .04), (.377, -.04), (.34, -.046), (.28, -.0465), (.21, -.046), (.27, -.066), (.35, -.074), (.392, -.068), (.413, -.044), (.415, .04), (.404, .1)])


def s200(p):
    s = p.s
    line(p, "leg-ahead", ST, "steel2", (3, 24, 1), (.31, .3, .21, .017), (.424, .164, .213, .016), (.537, .018, .21, .018))
    line(p, "leg-left", ST, "steel2", (2, 3, 1), (.293, .3, .222, .017), (.236, .164, .326, .016), (.184, .018, .41, .018), views=FP)
    line(p, "leg-right", ST, "steel2", (3, 3, 1), (.293, .3, .198, .017), (.238, .162, .095, .016), (.184, .018, .01, .018))
    turned(p, "mast", ST, "steel2", (5, 22, 1.2), (.12, .019), (.42, .002, -.0015, .0205, .0205), (.76, .0185), (1.155, -.001, .001, .0175, .0175))
    turned(p, "mast-touch", ST, "steel3", (5.2, 22.2, 1.25), (.3, -.011, .0105, .007, .007), (.47, -.014, .0135, .0125, .012), (.7, -.011, .0105, .007, .007))
    sheet = [(-.12, -.005, .003, .0125, .236, 9), (.05, -.0044, -.003, .0135, .2425, 9), (.213, -.005, .002, .012, .238, 9)]
    under(p, "desk-paper", DE, FP, (0, 19.8, 1.8), *sheet, lay_with=turned)
    turned(p, "desk-paper-3", DE, "sheetpaper", (0, 19.9, 1.9), *sheet, views=FP, solid=False)
    turned(p, "desk", DE, "steel", (0, 20, 2), *sheet, views=FP, role="body")
    turned(p, "desk-edge", DE, "steel2", (7, 0, 0), (-.12, -.004, 0, .0185, .238, 9), (.05, -.0045, 0, .018, .24, 9), (.211, -.006, 0, .0155, .238, 9), views=(E_,), solid=False)
    glazed(p, "desk-touch", "steel2", 20.2, -.029, -.0165, F_, (-.098, .035), (-.094, .135), (-.096, .207), (.03, .215), (.155, .208), (.178, .172), (.1, .147), (.01, .134), (-.055, .09))
    glazed(p, "desk-glaze", "steel2", 2.2, .0065, .0175, P_, (.19, -.02), (.194, -.13), (.189, -.207), (.05, -.2145), (-.065, -.2085), (.03, -.15), (.12, -.09))
    turned(p, "ledge", DE, "steel2", (7.1, 19, 10.4), (-.1205, .03, 0, .022, .234, 8), (-.0855, .0305, .002, .022, .239, 8), views=(E_,))
    turned(p, "ledge-top", DE, "steel2", (0, 0, 10.4), (-.1275, .03, 0, .022, .234, 8), (-.1125, .0305, .002, .022, .239, 8), views=(P_,), solid=False)

    whole = [(.2, .011, .1095, .1965, .013, 7), (.2025, .0115, .055, .203, .0148, 7), (.2, .011, .001, .197, .013, 7)]
    under(p, "flute-lid-paper", FL, ALL, (.9, 7.9, 7.9), *whole, lay_with=leaf)
    leaf(p, "flute-lid", FL, "shell", (1, 8, 8), *whole, solid=False)
    leaf(p, "flute-lid-top", FL, "shell", 0, (.2, .0185, .1095, .1965, .0062, 7), (.2025, .0192, .055, .2025, .007, 7), (.2, .0185, .001, .197, .0062, 7), views=())
    leaf(p, "flute-lid-hinge", FL, "shell", 0, (.2, .011, .0175, .1965, .0128, 7), (.2, .011, .001, .197, .0128, 7), views=())
    leaf(p, "flute-lid-free", FL, "shell", 0, (.2, .011, .1096, .196, .0128, 7), (.201, .0112, .0925, .1995, .0136, 7), views=())
    for name, u in (("left", .0115), ("right", .3885)):
        leaf(p, f"flute-lid-{name}", FL, "shell", 0, (u, .011, .1092, .0102, .0128, 6), (u, .0112, .055, .011, .0134, 6), (u, .011, .001, .0102, .0128, 6), views=())
    lining = [(.2, .0085, .0905, .177, .0042, 7), (.1985, .0082, .055, .181, .0045, 7), (.2, .0085, .0185, .1775, .0042, 7)]
    under(p, "flute-lining-paper", FL, (E_,), 1.1, *lining, lay_with=leaf)
    leaf(p, "flute-lining", FL, "plush", (1.2, 0, 0), *lining, views=(E_,), role="texture")
    fold(p, "flute-lid-fold", FL, "plush2", (1.3, 0, 0), (.366, .002, .086, .009, .0042, 2.5), (.345, .0014, .06, .029, .0056, 2.5), (.268, .002, .029, .1, .0042, 2.5), views=(E_,))
    fold(p, "flute-lid-end", FL, "shell2", (0, 8.6, 8.6), (.4005, .0175, .09, .0065, .0055, 2.5), (.4015, .0145, .05, .0078, .0098, 2.5), (.4005, .013, .014, .0065, .011, 2.5), views=FP)
    floor = [(-.35, 0.0, -.21, .196, .0525, 7), (-.3485, .015, -.21, .201, .0555, 7)]
    under(p, "flute-floor-paper", FC, ALL, (5.4, .4, .9), *floor)
    mass(p, "flute-floor", FC, "shell", (5.5, .5, 1), *floor)
    mass(p, "flute-far", FC, "shell", 0, (-.35, .004, -.1642, .196, .0086, 6), (-.349, .032, -.1642, .1995, .0092, 6), views=())
    mass(p, "flute-left", FC, "shell", 0, (-.5405, .004, -.21, .0088, .0522, 6), (-.541, .032, -.21, .0095, .0545, 6), views=())
    near = sway([(-.35, 0.0, -.2558, .196, .0086, 6), (-.3525, .016, -.2558, .2025, .0096, 6), (-.348, .0325, -.2558, .1985, .0088, 6)])
    end = sway([(-.1592, 0.0, -.21, .0086, .0522, 6), (-.1588, .016, -.2085, .0094, .0565, 6), (-.1592, .0325, -.2112, .0086, .0535, 6)])
    under(p, "flute-near-paper", FC, EP, (6.8, 0, 1.05), *near)
    under(p, "flute-end-paper", FC, (F_,), 6.8, *end)
    mass(p, "flute-near", FC, "shell", (7, 6, 1.1), *near, views=EP)
    mass(p, "flute-end", FC, "shell", (6, 7, 1.1), *end, views=(F_,))
    touch(p, "flute-near-touch", FC, "shell2", (7.2, 6, 1.15), (-.272, .006, -.2682, .112, .0068, 2.5), (-.215, .017, -.269, .056, .008, 2.5), (-.176, .027, -.2682, .017, .0062, 2.5), views=EP)
    touch(p, "flute-end-touch", FC, "shell2", (6.1, 7.2, 1.15), (-.1472, .006, -.186, .0062, .0315, 2.5), (-.1462, .017, -.1755, .0074, .0205, 2.5), (-.1472, .027, -.166, .0062, .009, 2.5), views=(F_,))
    bed = [(-.35, .012, -.21, .1785, .0375, 7), (-.3485, .0195, -.21, .1815, .0392, 7)]
    under(p, "flute-bed-paper", FC, (P_,), 1.4, *bed)
    mass(p, "flute-bed", FC, "plush2", (0, 0, 1.5), *bed, views=(P_,), role="texture")
    under(p, "body-tube-paper", "body", (P_,), 2.9, (-.012, .003, .001, .0132, .0132), (.17, .003, .0016, .0146, .0146), (.338, .003, .001, .0138, .0138), lay_with=turned)
    turned(p, "body-tube", "body", "silver", (3, 3, 3), (-.012, .003, .001, .0132, .0132), (.17, .003, .0016, .0146, .0146), (.338, .003, .001, .0138, .0138))
    turned(p, "body-shade", "body", "silver2", (3.1, 3.1, 3.1), (.03, -.0055, -.0092, .0044, .0036), (.18, -.0066, -.0106, .0062, .0044), (.32, -.0055, -.0095, .0046, .0038))
    key(p, "body-light", "body", "light", (3.5, 3.5, 3.5), (.036, .0118, .004, .006), (.16, .0132, .0045, .008), (.284, .0118, .004, .006))
    under(p, "head-tube-paper", "head", (P_,), 2.9, (-.025, .003, -.001, .013, .013), (.09, .003, -.0016, .0144, .0144), (.195, .003, -.001, .0132, .0132), lay_with=turned)
    turned(p, "head-tube", "head", "silver", (4, 4, 3), (-.025, .003, -.001, .013, .013), (.09, .003, -.0016, .0144, .0144), (.195, .003, -.001, .0132, .0132))
    turned(p, "head-shade", "head", "silver2", (4.1, 4.1, 3.1), (0, -.0055, -.0108, .0044, .0036), (.085, -.0066, -.0124, .006, .0042), (.175, -.0055, -.0108, .0044, .0036), views=EF)
    key(p, "head-tarnish", "head", "tarnish", (4.3, 4.3, 3.3), (.112, .0105, 0, .0068), (.144, .0118, .0006, .0112), (.17, .0105, 0, .0066))
    under(p, "foot-tube-paper", "foot", (P_,), 2.9, (0, .003, -.001, .0132, .0132), (.07, .003, -.0016, .0146, .0146), (.137, .003, -.001, .0136, .0136), lay_with=turned)
    turned(p, "foot-tube", "foot", "silver", (4, 4, 3), (0, .003, -.001, .0132, .0132), (.07, .003, -.0016, .0146, .0146), (.137, .003, -.001, .0136, .0136))
    turned(p, "foot-shade", "foot", "silver2", (4.1, 4.1, 3.1), (.015, -.0055, -.0108, .0044, .0036), (.07, -.0066, -.0124, .006, .0042), (.125, -.0055, -.011, .0044, .0036), views=EF)

    pwhole = [(.1, .009, .0745, .0975, .0108, 7), (.1015, .0094, .037, .102, .012, 7), (.1, .009, .001, .098, .0108, 7)]
    under(p, "picc-lid-paper", PL, ALL, (10.9, 7.9, 7.9), *pwhole, lay_with=leaf)
    leaf(p, "picc-lid", PL, "shell", (11, 8, 8), *pwhole, solid=False)
    leaf(p, "picc-lid-top", PL, "shell", 0, (.1, .0152, .0745, .0975, .0052, 7), (.1015, .0158, .037, .1015, .0058, 7), (.1, .0152, .001, .098, .0052, 7), views=())
    leaf(p, "picc-lid-hinge", PL, "shell", 0, (.1, .009, .0142, .0975, .0106, 7), (.1, .009, .001, .098, .0106, 7), views=())
    leaf(p, "picc-lid-free", PL, "shell", 0, (.1, .009, .0746, .097, .0106, 7), (.101, .0092, .0605, .0995, .0112, 7), views=())
    for name, u in (("left", .0098), ("right", .1902)):
        leaf(p, f"picc-lid-{name}", PL, "shell", 0, (u, .009, .0744, .0088, .0106, 6), (u, .0092, .037, .0095, .011, 6), (u, .009, .001, .0088, .0106, 6), views=())
    fold(p, "picc-lining", PL, "plush2", (11.2, 0, 0), (.1, .0078, .059, .079, .0038, 5), (.101, .0074, .037, .0815, .0042, 5), (.1, .0078, .0155, .0795, .0038, 5), views=(E_,))
    pfloor = [(-.4, 0.0, -.41, .0975, .035, 7), (-.399, .013, -.41, .101, .038, 7)]
    under(p, "picc-floor-paper", PC, ALL, (10.4, .4, .9), *pfloor)
    mass(p, "picc-floor", PC, "shell", (10.5, .5, 1), *pfloor)
    mass(p, "picc-far", PC, "shell", 0, (-.4, .004, -.38, .0975, .0068, 6), (-.4, .026, -.38, .0995, .0073, 6), views=())
    mass(p, "picc-left", PC, "shell", 0, (-.4925, .004, -.41, .0068, .035, 6), (-.4925, .026, -.41, .0073, .037, 6), views=())
    pnear = sway([(-.4, 0.0, -.44, .0975, .0068, 6), (-.4018, .013, -.44, .1022, .0076, 6), (-.3985, .0265, -.44, .0988, .007, 6)])
    pend = sway([(-.3075, 0.0, -.41, .0068, .035, 6), (-.307, .013, -.409, .0075, .0387, 6), (-.3075, .0265, -.411, .0068, .036, 6)])
    under(p, "picc-near-paper", PC, EP, (16.8, 0, 1.05), *pnear)
    under(p, "picc-end-paper", PC, (F_,), 6.8, *pend)
    mass(p, "picc-near", PC, "shell", (17, 6, 1.1), *pnear, views=EP)
    mass(p, "picc-end", PC, "shell", (6, 7, 1.1), *pend, views=(F_,))
    touch(p, "picc-near-touch", PC, "shell2", (17.2, 6, 1.15), (-.358, .005, -.4495, .051, .0052, 2.5), (-.332, .014, -.4502, .0255, .006, 2.5), (-.3135, .0215, -.4495, .008, .0046, 2.5), views=EP)
    mass(p, "picc-bed", PC, "plush2", (0, 0, 1.5), (-.4, .01, -.41, .0825, .0225, 7), (-.399, .017, -.41, .0845, .0238, 7), views=(P_,), role="texture")
    under(p, "picc-body-tube-paper", "picc-body", (P_,), 2.9, (0, .003, .001, .0096, .0092), (.09, .003, .0014, .0106, .0102), (.185, .003, .001, .0102, .0098), lay_with=turned)
    turned(p, "picc-body-tube", "picc-body", "silver", (13, 3, 3), (0, .003, .001, .0096, .0092), (.09, .003, .0014, .0106, .0102), (.185, .003, .001, .0102, .0098))
    turned(p, "picc-body-shade", "picc-body", "silver2", (13.1, 3.1, 3.1), (.02, -.0036, -.006, .0036, .003), (.1, -.0044, -.0068, .0048, .0034), (.17, -.0038, -.0062, .0038, .003), views=EF)
    under(p, "picc-head-tube-paper", "picc-head", (P_,), 2.9, (-.015, .003, -.001, .0094, .009), (.06, .003, -.0014, .0104, .01), (.135, .003, -.001, .0096, .0092), lay_with=turned)
    turned(p, "picc-head-tube", "picc-head", "silver", (14, 4, 3), (-.015, .003, -.001, .0094, .009), (.06, .003, -.0014, .0104, .01), (.135, .003, -.001, .0096, .0092))
    turned(p, "picc-head-shade", "picc-head", "silver2", (14.1, 4.1, 3.1), (.005, -.0036, -.0076, .0036, .003), (.06, -.0044, -.0084, .0046, .0034), (.12, -.0036, -.0076, .0036, .003), views=EF)
    s.ground(E_, "ground-cases", ROOT, [(-.62, 0.0), (-.36, .02), (-.11, 0.0), (.03, -.045), (-.18, -.104), (-.52, -.075)])
    s.ground(E_, "ground-stand", ROOT, [(.1, 0.0), (.33, .02), (.57, 0.0), (.74, -.045), (.47, -.106), (.18, -.075)])
    s.ground(F_, "ground-cases", ROOT, [(-.5, 0.0), (-.31, .018), (-.14, 0.0), (-.07, -.035), (-.24, -.095), (-.43, -.065)])
    s.ground(F_, "ground-stand", ROOT, [(-.05, 0.0), (.2, .02), (.47, 0.0), (.63, -.045), (.35, -.107), (.05, -.075)])
    s.ground(P_, "ground-flute-case", ROOT, [(-.142, -.18), (-.139, -.23), (-.142, -.275), (-.19, -.283), (-.32, -.2835), (-.44, -.282), (-.34, -.312), (-.2, -.326), (-.125, -.317), (-.093, -.28), (-.092, -.22)])
    s.ground(P_, "ground-picc-case", ROOT, [(-.292, -.4), (-.29, -.435), (-.295, -.462), (-.34, -.466), (-.41, -.4665), (-.47, -.466), (-.4, -.492), (-.32, -.504), (-.272, -.497), (-.245, -.464), (-.246, -.425)])
    s.ground(P_, "ground-stand", ROOT, [(.385, .11), (.389, .03), (.382, -.045), (.33, -.053), (.26, -.0545), (.19, -.054), (.26, -.088), (.36, -.1), (.41, -.09), (.44, -.05), (.441, .03), (.425, .095)])


def s500(p):
    s = p.s
    line(p, "leg-ahead", ST, "steel2", (3, 24, 1), (.305, .3, .21, .028), (.42, .165, .214, .027), (.527, .03, .21, .03))
    line(p, "leg-left", ST, "steel2", (2, 3, 1), (.29, .3, .225, .028), (.236, .165, .326, .027), (.194, .03, .4, .03), views=FP)
    line(p, "leg-right", ST, "steel2", (3, 3, 1), (.29, .3, .195, .028), (.236, .165, .094, .027), (.194, .03, .02, .03))
    turned(p, "mast", ST, "steel2", (5, 22, 1.2), (.2, .032), (.55, .003, -.002, .035, .035), (1.15, -.001, .001, .031, .031))
    sheet = [(-.12, -.018, .004, .026, .232, 6), (.05, -.017, -.004, .029, .246, 6), (.208, -.018, .002, .025, .236, 6)]
    under(p, "desk-paper", DE, FP, (0, 19.8, 1.8), *sheet, lay_with=turned)
    turned(p, "desk-paper-3", DE, "sheetpaper", (0, 19.9, 1.9), *sheet, views=FP, solid=False)
    turned(p, "desk", DE, "steel", (0, 20, 2), *sheet, views=FP, role="body")
    turned(p, "desk-edge", DE, "steel2", (7, 0, 0), *sheet, views=(E_,), solid=False)
    turned(p, "ledge", DE, "steel2", (7.1, 19, 10.4), (-.128, .029, .002, .024, .228, 6), (-.104, .03, -.003, .025, .236, 6), views=EP)
    glazed(p, "desk-touch", "steel2", 20.2, -.071, -.043, F_, (-.079, -.02), (-.077, .13), (-.03, .198), (.075, .194), (.098, .125), (.03, .065), (-.035, -.01))
    glazed(p, "desk-glaze", "steel2", 2.2, .007, .027, P_, (.16, -.01), (.163, -.19), (.03, -.2), (-.075, -.185), (.04, -.1))
    slab = sway([(.2, .012, .109, .195, .021, 5), (.203, .0125, .055, .205, .024, 5), (.2, .012, .004, .197, .021, 5)])
    under(p, "flute-lid-paper", FL, ALL, (.9, 7.9, 7.9), *slab, lay_with=leaf)
    leaf(p, "flute-lid", FL, "shell", (1, 8, 8), *slab, role="texture")
    fold(p, "flute-lining", FL, "plush2", (1.2, 0, 0), (.2, -.009, .092, .162, .008, 4), (.206, -.01, .058, .167, .009, 4), (.2, -.009, .03, .163, .008, 4), views=(E_,))
    tray = sway([(-.35, 0.0, -.21, .194, .053, 5), (-.353, .017, -.209, .204, .058, 5), (-.349, .036, -.21, .198, .0545, 5)])
    under(p, "flute-tray-paper", FC, EF, 6.8, *tray)
    mass(p, "flute-tray", FC, "shell", (7, 7, 1), *tray, role="texture")
    touch(p, "flute-tray-touch", FC, "shell2", (7.2, 7.1, 1.05), (-.255, .006, -.269, .095, .012, 2.5), (-.215, .018, -.271, .058, .0145, 2.5), (-.18, .029, -.269, .024, .011, 2.5), views=EP)
    mass(p, "flute-bed", FC, "plush2", 0, (-.35, .029, -.21, .17, .0365, 5), (-.348, .0395, -.21, .176, .039, 5), views=(), role="texture")
    mass(p, "flute-pool", FC, "plush2", (0, 0, 5), (-.35, .045, -.21, .17, .0365, 5), (-.348, .056, -.21, .176, .039, 5), views=(P_,), solid=False, role="texture")
    turned(p, "body-tube", "body", "silver", (3, 3, 3), (-.012, .012, .003, .0135, .0125), (.17, .012, .0045, .0155, .0142), (.338, .012, .003, .0142, .013))
    turned(p, "head-tube", "head", "silver", (4, 4, 3), (-.02, .012, -.002, .0132, .0122), (.09, .012, -.0035, .015, .0138), (.195, .012, -.002, .0135, .0125))
    turned(p, "foot-tube", "foot", "silver", (4, 4, 3), (0, .012, -.002, .0132, .0122), (.07, .012, -.0035, .015, .0138), (.137, .012, -.002, .0135, .0125))
    pslab = sway([(.1, .01, .074, .095, .0175, 5), (.102, .0105, .038, .103, .0198, 5), (.1, .01, .004, .097, .0175, 5)])
    under(p, "picc-lid-paper", PL, ALL, (10.9, 7.9, 7.9), *pslab, lay_with=leaf)
    leaf(p, "picc-lid", PL, "shell", (11, 8, 8), *pslab, role="texture")
    ptray = sway([(-.4, 0.0, -.41, .095, .0355, 5), (-.402, .015, -.41, .1035, .0395, 5), (-.399, .031, -.41, .098, .0365, 5)])
    under(p, "picc-tray-paper", PC, EF, (16.8, 6.8, 0), *ptray)
    mass(p, "picc-tray", PC, "plush2", (17, 7, 0), *ptray, views=EF, role="texture")
    mass(p, "picc-pool", PC, "plush2", (0, 0, 5), (-.402, .036, -.41, .1005, .0385, 5), (-.399, .05, -.41, .102, .0375, 5), views=(P_,), solid=False, role="texture")
    turned(p, "picc-body-tube", "picc-body", "silver", (13, 3, 3), (0, .013, .002, .0105, .0092), (.09, .013, .003, .0118, .0104), (.185, .013, .002, .0108, .0096))
    turned(p, "picc-head-tube", "picc-head", "silver", (14, 4, 3), (-.012, .013, -.002, .0102, .009), (.06, .013, -.003, .0115, .0102), (.135, .013, -.002, .0105, .0092))
    s.ground(E_, "ground", ROOT, [(-.66, 0.0), (-.05, .03), (.57, 0.0), (.74, -.1), (.1, -.2), (-.58, -.12)])
    s.ground(F_, "ground", ROOT, [(-.55, 0.0), (0.0, .03), (.49, 0.0), (.65, -.1), (.08, -.2), (-.47, -.12)])
    s.ground(P_, "ground", ROOT, [(-.13, -.19), (-.12, -.3), (-.27, -.31), (-.28, -.48), (-.42, -.49), (-.31, -.555), (-.17, -.545), (-.1, -.43), (-.05, -.31), (-.06, -.21)])


SHEETS = [
    (50, s50,
     [("Two pale instruments on dark blue plush and a tall thin stand, painted wet: the silver joints as pale neutral strokes with a dark line low on the shadow side, the round key cups in a row as spared paper, ochre where the plating is tarnished and the lip plates worn through; full ultramarine stands between the joints; behind them the lids with the yellowed school label, beside them the big desk as one pale neutral sheet with a neutral touch and a sepia corner.",
       "Zwei helle Instrumente auf dunkelblauem Plüsch und ein hoher dünner Ständer, nass gemalt: die silbernen Teile als helle neutrale Striche mit einer dunklen Linie unten auf der Schattenseite, die runden Klappendeckel in einer Reihe als ausgespartes Papier, Ocker, wo die Versilberung angelaufen ist und die Mundlochplatten durchgerieben sind; zwischen den Teilen steht volles Ultramarin; dahinter die Deckel mit dem vergilbten Schuletikett, daneben das grosse Pult als ein helles neutrales Blatt mit einem neutralen Tupfer und einer Ecke in Sepia."),
      ("Envelope 1.11 x 0.90 x 1.37 m. The flute tube keeps 20 mm, the piccolo is 15 mm; the stand tubes are painted 21 and 16 mm wide instead of 19 and 13 mm, the legs 15 mm, the desk sheet 8 mm thick, case walls 8 to 9 mm instead of 3 to 4 mm.",
       "Hülle 1,11 x 0,90 x 1,37 m. Das Flötenrohr behält 20 mm, das Piccolo hat 15 mm; die Ständerrohre sind 21 und 16 mm breit gemalt statt 19 und 13 mm, die Beine 15 mm, das Pultblech 8 mm dick, Kofferwände 8 bis 9 mm statt 3 bis 4 mm."),
      ("Every key cup is one paper dot, arms, posts and rod one dark line; the plush is one pale field with four pools; scuffs are one sienna touch per corner, the worn patch on the desk is spared paper with a sienna drop.",
       "Jeder Klappendeckel ist ein Papierpunkt, Arme, Säulchen und Achse sind eine dunkle Linie; der Plüsch ist ein helles Feld mit vier Lachen; Schrammen sind ein Tupfer Siena je Ecke, die abgeriebene Stelle am Pult ist ausgespartes Papier mit einem Tropfen Siena."),
      ("Trill keys, thumb key, chimneys, piccolo rod and touch, hinges, the third paint chip.",
       "Trillerklappen, Daumenklappe, Tonlochkamine, Achse und Drücker des Piccolos, Scharniere, die dritte Lackabplatzung.")],
     [("Two hollow cases of floor and four walls with hollow lids, plush floors with pooled strokes, the flute in three and the piccolo in two turned strokes on their own bones with standing key cups, the right-hand cups on theirs; a stand of round strokes under a thin desk sheet with ledge and lip; every second wash is a body of its own.",
       "Zwei hohle Koffer aus Boden und vier Wänden mit hohlen Deckeln, Plüschböden mit getönten Strichen, die Flöte in drei und das Piccolo in zwei gedrehten Strichen an ihren eigenen Knochen mit aufgesetzten Klappendeckeln, die der rechten Hand an ihrem; ein Ständer aus runden Strichen unter einem dünnen Pultblech mit Ablage und Kante; jede zweite Lavierung ist ein eigener Körper."),
      ("As the 1:50 drawing; second-wash bodies stand 1 to 6 mm proud, less than usual, because the joints are only 15 to 20 mm thick.",
       "Wie die Zeichnung 1:50; die Körper der zweiten Lavierung stehen 1 bis 6 mm vor, weniger als üblich, weil die Rohre nur 15 bis 20 mm dick sind."),
      ("The tubes are solid; the embouchure holes are sepia drops.", "Die Rohre sind massiv; die Mundlöcher sind Tropfen in Sepia."),
      ("The ground washes (paint on the paper).", "Die Bodenlavierungen (Farbe auf dem Papier).")]),
    (100, s100,
     [("Half the size, a bigger brush: pale strokes on blue in two small grey cases, on each joint one paper light for its keys, an ochre lip plate on each head joint, one long dark stroke for the stand and the desk as a pale sheet with its shadow in the lower right.",
       "Halb so gross, ein grösserer Pinsel: helle Striche auf Blau in zwei kleinen grauen Koffern, auf jedem Teil ein Papierlicht für die Klappen, auf jedem Kopfstück eine Mundlochplatte in Ocker, ein langer dunkler Strich für den Ständer und das Pult als helles Blatt mit seinem Schatten unten rechts."),
      ("Envelope 1.11 x 0.90 x 1.37 m. The flute is painted 26 mm wide instead of 20 mm, the piccolo 20 mm instead of 13 mm, the stand tubes 28 and 22 mm, the legs 23 mm, the desk 13 mm thick, case walls 12 mm.",
       "Hülle 1,11 x 0,90 x 1,37 m. Die Flöte ist 26 mm breit gemalt statt 20 mm, das Piccolo 20 mm statt 13 mm, die Ständerrohre 28 und 22 mm, die Beine 23 mm, das Pult 13 mm dick, Kofferwände 12 mm."),
      ("The cups of a joint are one or two paper strokes; ledge and lip are one dark bar; tarnish, one scuffed corner and the worn patch on the desk are the traces that stay.",
       "Die Deckel eines Teils sind ein oder zwei Papierstriche; Ablage und Kante sind ein dunkler Balken; Anlauf, eine abgestossene Ecke und die abgeriebene Stelle am Pult sind die Spuren, die bleiben."),
      ("Struts, clamp, wing screw, feet, latches, handle, label, rods, embouchure holes, every pencil line inside the contours.",
       "Streben, Klemme, Flügelschraube, Füsse, Schlösser, Griff, Etikett, Achsen, Mundlöcher, jede Bleistiftlinie innerhalb der Konturen.")],
     [("Two hollow cases with hollow lids, blue floors with a pooled stroke, five round strokes with key lights standing on them, the right-hand light on its own bone, the stand of five strokes and a hub under the desk sheet.",
       "Zwei hohle Koffer mit hohlen Deckeln, blaue Böden mit einem getönten Strich, fünf runde Striche mit aufgesetzten Klappenlichtern, das der rechten Hand an eigenem Knochen, der Ständer aus fünf Strichen und einer Nabe unter dem Pultblech."),
      ("As the 1:100 drawing; second-wash bodies stand 2 to 8 mm proud.", "Wie die Zeichnung 1:100; die Körper der zweiten Lavierung stehen 2 bis 8 mm vor."),
      ("The key rows are soft ridges, the lip plates soft lenses.", "Die Klappenreihen sind weiche Grate, die Mundlochplatten weiche Linsen."),
      ("The ground washes (paint on the paper).", "Die Bodenlavierungen (Farbe auf dem Papier).")]),
    (200, s200,
     [("One wash per mass: the desk a pale sheet with one neutral touch on a long dark stroke with three legs, two small grey cases with a full blue field, on it two pale rows for the flute and two for the piccolo, one ochre drop on the lip plate.",
       "Eine Lavierung je Masse: das Pult ein helles Blatt mit einem neutralen Tupfer auf einem langen dunklen Strich mit drei Beinen, zwei kleine graue Koffer mit einem vollen blauen Feld, darauf zwei helle Reihen für die Flöte und zwei für das Piccolo, ein Tropfen Ocker auf der Mundlochplatte."),
      ("Envelope 1.10 x 0.90 x 1.37 m. The flute is painted 29 mm wide (0.14 mm on paper) instead of 20 mm, the piccolo 21 mm, mast 40 and legs 34 mm, the desk 25 mm thick, case rims 18 mm.",
       "Hülle 1,10 x 0,90 x 1,37 m. Die Flöte ist 29 mm breit gemalt (0,14 mm auf dem Papier) statt 20 mm, das Piccolo 21 mm, Mast 40 und Beine 34 mm, das Pult 25 mm dick, Kofferränder 18 mm."),
      ("All keys of the flute are one paper light on the middle joint; both stand tubes are one stroke; the plush is one field in full ultramarine.",
       "Alle Klappen der Flöte sind ein Papierlicht auf dem Mittelstück; beide Ständerrohre sind ein Strich; der Plüsch ist ein Feld in vollem Ultramarin."),
      ("Key cups, hub, scuffs, the worn patch, every trace of use but the ochre drop, every pencil line but the contours of cases and desk.",
       "Klappendeckel, Nabe, Schrammen, die abgeriebene Stelle, jede Gebrauchsspur ausser dem Ockertropfen, jede Bleistiftlinie ausser den Konturen von Koffern und Pult.")],
     [("Two hollow trays with walls and hollow lids, blue floors, five round strokes each with its dark side, the desk sheet with ledge on a mast with three legs.",
       "Zwei hohle Schalen mit Wänden und hohlen Deckeln, blaue Böden, fünf runde Striche mit ihrer dunklen Seite, das Pultblech mit Ablage auf einem Mast mit drei Beinen."),
      ("As the 1:200 drawing; second-wash bodies stand 4 to 14 mm proud on cases and desk.", "Wie die Zeichnung 1:200; die Körper der zweiten Lavierung stehen an Koffern und Pult 4 bis 14 mm vor."),
      ("Walls are 17 to 19 mm thick; the joints are plain strokes that lie 3 mm higher than in the cases.", "Die Wände sind 17 bis 19 mm dick; die Teile sind einfache Striche, die 3 mm höher liegen als in den Koffern."),
      ("The ground washes (paint on the paper).", "Die Bodenlavierungen (Farbe auf dem Papier).")]),
    (500, s500,
     [("The sign of the object, less than three millimetres on the paper: a pale sheet in pencil on a dark stroke with three legs, beside it two drops of blue in grey, the instruments a paler trace under the blue, all on one blue dash.",
       "Das Zeichen des Gegenstands, weniger als drei Millimeter auf dem Papier: ein helles Blatt im Bleistift auf einem dunklen Strich mit drei Beinen, daneben zwei Tropfen Blau in Grau, die Instrumente eine hellere Spur unter dem Blau, alles auf einem blauen Strich."),
      ("Envelope 1.12 x 0.91 x 1.37 m. The mast is painted 70 mm wide (0.14 mm on paper) instead of 19 mm, the legs 55 mm, the desk 55 mm thick, the flute 28 mm, the piccolo 20 mm, the lids 45 and 38 mm thick; the joints lie 12 mm higher than in the cases so that they show over the plush in the model.",
       "Hülle 1,12 x 0,91 x 1,37 m. Der Mast ist 70 mm breit gemalt (0,14 mm auf dem Papier) statt 19 mm, die Beine 55 mm, das Pult 55 mm dick, die Flöte 28 mm, das Piccolo 20 mm, die Deckel 45 und 38 mm dick; die Teile liegen 12 mm höher als in den Koffern, damit sie im Modell über dem Plüsch sichtbar sind."),
      ("Walls, floor and plush of a case are one block; the ledge is one dark bar; each joint is one stroke of its own because the poses take it out.",
       "Wände, Boden und Plüsch eines Koffers sind ein Block; die Ablage ist ein dunkler Balken; jedes Teil ist ein eigener Strich, weil die Posen es herausnehmen."),
      ("Keys, lip plates, every trace of use, every pencil line but the contour of the desk.",
       "Klappen, Mundlochplatten, jede Gebrauchsspur, jede Bleistiftlinie ausser der Kontur des Pults.")],
     [("Desk slab with ledge and a neutral touch on each face, mast and three legs, two tray blocks with blue tops, two lid slabs, five pale strokes on their bones.",
       "Pultplatte mit Ablage und einem neutralen Tupfer auf jeder Seite, Mast und drei Beine, zwei Schalenblöcke mit blauer Oberseite, zwei Deckelplatten, fünf helle Striche an ihren Knochen."),
      ("As the 1:500 drawing; the touches stand 10 to 27 mm proud.", "Wie die Zeichnung 1:500; die Tupfer stehen 10 bis 27 mm vor."),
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
