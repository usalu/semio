"""🎒️ Used Great Highland bagpipes in aquarell at 1:50, 1:100, 1:200 and 1:500: the pillow bag in its red tartan cover as wet alizarin with a threadbare ochre patch, three dark drones as loaded brush lines of neutral tint with pooled sepia, yellowed mounts as spared ochre lights, the cord as one ultramarine stroke. Every number is placed by hand."""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.realpath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, ALL, LIMB, text, soft, lathe
from garden import Garden

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH = "🪑️objects/used-bagpipes"
COV, WORN, WOOD, IVORY, NICKEL, CORD, BLACK = "tartan-cover", "tartan-worn", "blackwood", "imitation-ivory", "nickel-silver", "cord-wool", "plastic-black"
INK = {"cover": (COV, "alizarin-pale", .9), "cover2": (COV, "alizarin", .65), "fringe": (COV, "alizarin", .5), "sett": (COV, "alizarin", .6), "sett2": (COV, "sap-green", .6), "worn": (WORN, "yellow-ochre-pale", .9), "worn2": (WORN, "yellow-ochre", .6),
       "hide": ("leather", "burnt-sienna", .7), "wood": (WOOD, "neutral-tint", .7), "wood2": (WOOD, "sepia", .5), "rubbed": (WOOD, "burnt-sienna", .6), "ivory": (IVORY, "yellow-ochre-pale", .95), "ivory2": (IVORY, "yellow-ochre", .6),
       "nickel": (NICKEL, "shadow-blue", .8), "cord": (CORD, "ultramarine", .65), "tassel": (CORD, "ultramarine-pale", .9), "black": (BLACK, "sepia", .5), "pencil": (COV, "graphite", .35)}
DEPTH = {"bag": (2.30, 2.85, 3.00), "chanter": (2.00, 2.96, 2.30), "blowpipe": (2.50, 2.80, 2.32), "tassel-a": (2.45, 2.14, 2.05), "tassel-b": (2.44, 2.13, 2.04), "drones": (2.52, 2.42, 2.34), "drones-top": (2.74, 2.48, 2.42),
         "tenor-outer": (2.54, 2.62, 2.34), "tenor-outer-top": (2.76, 2.68, 2.42), "bass": (2.56, 2.22, 2.34), "bass-mid": (2.65, 2.18, 2.42), "bass-top": (2.88, 2.08, 2.44)}
NOTES = text("Used Great Highland bagpipes laid out on a dealer's shelf, painted wet: the tartan, whose hue the asset does not name, is chosen as pale alizarin with full alizarin in the folds and one green line in the sett, its threadbare patch as pale ochre, blackwood as neutral tint with pooled sepia, the yellowed imitation ivory as ochre lights, the nickel silver as a cool blue touch, the cord and the tassels as ultramarine.",
             "Gebrauchter schottischer Dudelsack, im Regal eines Händlers ausgelegt, nass gemalt: der Tartan, dessen Farbton das Asset nicht nennt, ist als helles Alizarin gewählt, mit vollem Alizarin in den Falten und einer grünen Linie im Karo, seine fadenscheinige Stelle als helles Ocker, Grenadill als Neutraltinte mit gesammeltem Sepia, das vergilbte Elfenbeinimitat als ockerfarbene Lichter, das Neusilber als kühler blauer Tupfer, Kordel und Quasten als Ultramarin.")


def rank(bone, step):
    """🪜 The paint order of a part in the three views: the place of its bone and its step over it."""
    return tuple(round(q + step * .01, 3) for q in DEPTH[bone])


def curve(rows, steps=3):
    """🌊 Hand-placed rows with `steps` rows laid between each pair by a spline; the first column runs evenly."""
    at = lambda i: rows[max(0, min(len(rows) - 1, i))]
    out = []
    for i in range(len(rows) - 1):
        a, b, c, d = at(i - 1), at(i), at(i + 1), at(i + 2)
        for t in (step / (steps + 1) for step in range(steps + 1)):
            blend = lambda k: 0.5 * (2 * b[k] + (c[k] - a[k]) * t + (2 * a[k] - 5 * b[k] + 4 * c[k] - d[k]) * t * t + (3 * b[k] - a[k] - 3 * c[k] + d[k]) * t ** 3)
            out.append((b[0] + (c[0] - b[0]) * t, *(blend(k) for k in range(1, len(b)))))
    return out + [tuple(rows[-1])]


def carried(p, id, share, side="outer"):
    """🫁 Lets a body of the bag travel with the air: `share` of the way of the cheek on its side."""
    weights = [{"bone": f"cheek-{side}", "weight": share}] + ([{"bone": "bag", "weight": round(1 - share, 3)}] if share < 1 else [])
    for thing in [q for shapes in p.s.views.values() for q in shapes] + p.solids:
        if thing["id"] == id: thing["weights"] = weights


def turned(p, id, bone, ink, step, *rings, role="texture", views=ALL, solid=True):
    """🪵 A soft body along its bone through rings (u, radius) or (u, v, w, half v, half w[, exponent])."""
    material, swatch, tone = p.palette[ink]
    sections = [r if len(r) > 2 else (r[0], 0, 0, r[1], r[1]) for r in rings]
    if views: p._loft(id, bone, sections, LIMB, swatch, tone, rank(bone, step), role, views)
    if solid: p.add(soft(id, bone, material, swatch, sections, tone=tone, role=role))


def touch(p, id, ink, step, share, *rings, **more):
    """💧 A second wash on the arm side of the bag through rings (u, v, w, half v, half w), carried out by the air."""
    turned(p, id, "bag", ink, step, *curve(rings, 6), **more)
    carried(p, id, share)


def line(p, id, bone, ink, step, *points, share=None):
    """🖌️ One brush line without a contour through points (u, v, w, half height, half width) of a bone."""
    material, swatch, tone = p.palette[ink]
    p.tube(id, bone, [(*q[:3], q[4], q[3]) for q in points], swatch, material, tone, rank(bone, step), role="texture", tips=False)
    if share is not None: carried(p, id, share)


def bell(p, id, bone, step, outer, bore, role="texture"):
    """🔔 A joint that opens into a hollow bell: its outer profile (u, radius) forward, the bore back to its floor, and the dark of the mouth."""
    material, swatch, tone = p.palette["wood"]
    turned(p, id, bone, "wood", step, *outer, role=role, solid=False)
    p.add(lathe(id, bone, material, swatch, [(outer[0][0], 0), *outer, *bore, (bore[-1][0], 0)], [1, 0, 0], [0, 0, 0], tone=tone, role=role))
    mouth, deep, end = f"{id}-mouth", bore[-1], outer[-1][0]
    turned(p, mouth, bone, "wood2", step + 4, (end - .002, bore[0][1] * .86), (end + .0005, bore[0][1] * .84), solid=False)
    turned(p, mouth, bone, "wood2", 0, (deep[0] - .002, deep[1] * .96), (deep[0] + .004, deep[1] * .96), views=())


def bag(p, rows, neck, root, shares, drawn, least):
    """🎈 The bag as one body: a pillow through rows (u, w, half width, half depth, half depth blown), the neck through points (u, w, radius) with its wet `root` in the drawing, and on either side one layer per share of the air's way, each cut to stay inside the round blown outline; drawn with one contour round the pillow and the layers named by `drawn` as loose washes under it, so that the blown bag swells over its pencil line."""
    material, swatch, tone = p.palette["cover"]
    flow = curve(rows, 5)
    p.add(soft("bag", "bag", material, swatch, [(u, 0, w, d, h, 2.8) for u, w, h, d, _ in flow], tone=tone),
          soft("neck", "bag", material, swatch, [(u, 0, w, q, q) for u, w, q in neck], tone=tone))
    for side in ("outer", "inner"):
        for share in shares:
            at, sections = .055 * share, []
            for u, w, h, d, full in flow:
                b = min(d - .002, full - at)
                if b < least: continue
                fit = min((1 - (abs(at + b * k / 20) / full) ** 2.3) / (1 - abs(k / 20) ** 2.4) for k in range(-19, 20))
                sections.append((u, 0, w, b, .985 * h * max(fit, .0001) ** (1 / 2.3), 2.4))
            name = f"air-{side}-{round(share * 100)}"
            p.add(soft(name, "bag", material, swatch, sections, tone=tone))
            if share in drawn: p._loft(name, "bag", sections, LIMB, swatch, tone, rank("bag", -1), "texture", (F_, P_))
            carried(p, name, share, side)
    whole = [(u, 0, w, d, h, 2.8) for u, w, h, d, _ in flow]
    for k, name in enumerate(("under", "under-2")): p._loft(name, "bag", whole, LIMB, "paper", .95, rank("bag", k * .1 - .5), "texture", ALL)
    p._loft("bag", "bag", whole, LIMB, swatch, tone, rank("bag", 0), "body", ALL)
    throat = [(u, 0, w, q, q) for u, w, q in (*root, *neck[1:])]
    for name in ("throat", "throat-2"): p._loft(name, "bag", throat, LIMB, "paper", .95, rank("bag", .2), "texture", ALL)
    p._loft("neck", "bag", throat, LIMB, swatch, tone, rank("bag", .3), "texture", ALL)


def fifty():
    """🖼️ 1:50: every joint, mount and ferrule, the sett, the threadbare patch, the torn fringe, the tape."""
    p = Garden(PATH, 50, INK)
    bag(p, [(-.310, .003, .024, .011, .014), (-.299, .001, .062, .023, .036), (-.268, -.003, .094, .033, .059), (-.225, .000, .113, .038, .078), (-.165, .003, .121, .040, .090), (-.095, -.001, .1265, .040, .093), (-.020, .002, .121, .040, .092), (.048, .007, .110, .0395, .086), (.104, .021, .089, .039, .072), (.150, .036, .071, .037, .055), (.186, .054, .054, .036, .041), (.212, .074, .040, .033, .034)],
        [(.165, .050, .036), (.192, .069, .0372), (.214, .090, .0352), (.241, .121, .0345), (.255, .153, .0305)], [(.158, .040, .010), (.168, .050, .025), (.180, .060, .034)], (.25, .5, .75, 1), (.5, 1), .008)
    turned(p, "fringe-tail", "bag", "fringe", -3, (-.243, -.0365, .110, .0035, .036), (-.228, -.0365, .118, .0035, .038), (-.213, -.0365, .118, .0035, .045), (-.198, -.0365, .118, .0035, .033), (-.182, -.0365, .118, .0035, .046), (-.167, -.0365, .118, .0035, .034), (-.152, -.0365, .118, .0035, .044), (-.137, -.0365, .118, .0035, .032), (-.123, -.0365, .118, .0035, .043), (-.111, -.0365, .110, .0035, .030))
    turned(p, "fringe-neck", "bag", "fringe", -3, (-.069, -.0365, .100, .0035, .022), (-.060, -.0365, .115, .0035, .036), (-.045, -.0365, .118, .0035, .045), (-.030, -.0365, .118, .0035, .033), (-.014, -.0365, .118, .0035, .044), (.001, -.0365, .118, .0035, .032), (.016, -.0365, .118, .0035, .045), (.031, -.0365, .117, .0035, .034), (.046, -.0365, .117, .0035, .043), (.061, -.0365, .110, .0035, .035))
    touch(p, "bag-shade", "cover2", 2, .85, (-.150, .029, -.089, .002, .002), (-.095, .030, -.086, .0070, .010), (-.035, .032, -.078, .0095, .019), (.025, .032, -.060, .0105, .027), (.078, .032, -.032, .0105, .030), (.124, .031, .002, .008, .022), (.164, .029, .034, .002, .003))
    touch(p, "bag-fold", "cover2", 2, .6, (-.278, .024, .036, .002, .002), (-.236, .028, .072, .008, .014), (-.180, .028, .087, .009, .013), (-.115, .027, .093, .007, .008), (-.060, .026, .098, .002, .002))
    for name, u, height, share_low, share_high in (("tail", -.212, .035, .55, .6), ("mid", -.022, .038, .6, .65), ("breast", .058, .037, .5, .55)):
        line(p, f"sett-{name}", "bag", "sett", 5, (u - .003, height, -.044, .003, .005), (u + .002, height + .0015, -.004, .004, .0075), (u, height, .042, .003, .006), share=1)
        line(p, f"sett-{name}-low", "bag", "sett", 5, (u + .003, height - .010, -.088 if u > -.2 and u < .05 else -.076, .003, .004), (u - .002, height - .001, -.052, .0035, .006), share=share_low)
        line(p, f"sett-{name}-high", "bag", "sett", 5, (u, height - .001, .050, .0035, .006), (u - .003, height - .009, .084, .003, .004), share=share_high)
    touch(p, "sett-along-low", "sett2", 6, .85, (-.236, .031, -.052, .003, .003), (-.150, .0385, -.056, .0035, .0055), (-.050, .0385, -.057, .0035, .0045), (.052, .034, -.046, .003, .003))
    touch(p, "sett-along-high", "sett2", 6, .85, (-.232, .031, .052, .003, .003), (-.140, .0385, .057, .0035, .005), (-.030, .0385, .055, .0035, .0055), (.080, .034, .058, .003, .003))
    touch(p, "worn-patch", "worn", 7, 1, (-.187, .038, -.008, .002, .009), (-.163, .039, -.006, .0035, .028), (-.120, .039, -.003, .0035, .040), (-.078, .039, -.007, .0035, .036), (-.046, .039, .000, .0035, .026), (-.024, .038, .006, .002, .008))
    touch(p, "worn-threads", "worn2", 8, 1, (-.112, .0400, -.024, .002, .002), (-.088, .0408, -.019, .0025, .010), (-.062, .0408, -.010, .0025, .009), (-.042, .0400, .002, .002, .002))
    turned(p, "neck-shade", "bag", "cover2", 4, *curve([(.186, .026, .040, .003, .005), (.211, .028, .066, .007, .012), (.234, .027, .093, .007, .012), (.250, .024, .118, .003, .005)]))
    line(p, "collar", "bag", "hide", 6, (.2435, 0, .128, .0338, .0338), (.2535, 0, .151, .0322, .0322), (.263, 0, .1735, .0280, .0280))
    turned(p, "chanter-stock", "chanter", "wood", 0, (-.050, .0165), (-.010, .0176), (.031, .0168), role="body")
    turned(p, "chanter-ferrule", "chanter", "nickel", 2, (.029, .0194), (.048, .0197))
    bell(p, "chanter-pipe", "chanter", 1, [(.046, .0118), (.054, .0166), (.070, .0174), (.083, .0138), (.094, .0112), (.220, .0122), (.368, .0142), (.394, .0168), (.413, .0214), (.4195, .0225)], [(.4195, .0150), (.396, .0105), (.372, .0085)], role="body")
    turned(p, "chanter-sole", "chanter", "ivory", 3, (.4095, .0285), (.413, .0302), (.4185, .0298), views=ALL, solid=False, role="body")
    p.add(lathe("chanter-sole", "chanter", IVORY, "yellow-ochre-pale", [(.4095, .0195), (.4095, .0285), (.413, .0302), (.4185, .0298), (.4185, .0195), (.4095, .0195)], [1, 0, 0], [0, 0, 0], tone=.95, role="body"))
    turned(p, "chanter-rubbed", "chanter", "rubbed", 4, *curve([(.140, .0070, -.001, .003, .003), (.172, .0080, .001, .0058, .0082), (.232, .0085, -.001, .0060, .0074), (.290, .0092, .001, .0062, .0088), (.336, .0085, 0, .003, .003)]))
    for k, u in enumerate((.151, .178, .207, .235, .267, .297, .323)):
        turned(p, f"finger-hole-{k + 1}", "chanter", "wood2", 6, (u - .0055, .0128, 0, .002, .0025), (u, .0137, 0, .0026, .0052), (u + .0055, .0128, 0, .002, .0025))
    turned(p, "blowpipe-stock", "blowpipe", "wood", 0, (0, .0160), (.045, .0174), (.091, .0166), role="body")
    turned(p, "blowpipe-ferrule", "blowpipe", "nickel", 2, (.089, .0191), (.108, .0194))
    turned(p, "blowpipe-pipe", "blowpipe", "wood", 1, (.106, .0112), (.220, .0106), (.336, .0112), role="body")
    turned(p, "blowpipe-mount", "blowpipe", "ivory", 3, (.106, .0125), (.112, .0202), (.123, .0208), (.129, .0120), role="body")
    turned(p, "blowpipe-tape", "blowpipe", "black", 4, (.163, .0118), (.170, .0130), (.200, .0126), (.207, .0116))
    turned(p, "mouthpiece", "blowpipe", "black", 3, (.324, .0126), (.336, .0124), (.342, .0096), (.374, .0082), (.390, .0066))
    for bone, foot, top, end, cap in (("drones", .272, "drones-top", .2305, True), ("tenor-outer", .270, "tenor-outer-top", .2220, False)):
        turned(p, f"{bone}-stock", bone, "wood", 0, (-.030, .0160), (.034, .0175), (.091, .0166), role="body")
        turned(p, f"{bone}-ferrule", bone, "nickel", 2, (.089, .0191), (.108, .0195))
        turned(p, f"{bone}-joint", bone, "wood", 1, (.107, .0122), (.186, .0129), (.258, .0121), (.264, .0142), (foot, .0140), (foot + .004, .0098), (.345, .0095), role="body")
        turned(p, f"{bone}-mount", bone, "ivory", 3, (.107, .0130), (.113, .0212), (.125, .0218), (.131, .0128), role="body")
        turned(p, f"{top}-mount", top, "ivory", 3, (.000, .0156), (.014, .0162), (.019, .0212), (.031, .0217), (.038, .0136), role="body")
        turned(p, f"{top}-ferrule", top, "nickel", 4, (.001, .0164), (.014, .0166))
        bell(p, f"{top}-pipe", top, 1, [(.034, .0130), (.095, .0136), (.158, .0140), (.184, .0198), (.206, .0256), (end - (.0005 if cap else 0), .0262)], [(end - (.0005 if cap else 0), .0165 if cap else .0190), (.203, .0142), (.178, .0092)], role="body")
        turned(p, f"{top}-shade", top, "wood2", 3, *curve([(.062, .0050, .0060, .003, .003), (.104, .0056, .0068, .0078, .0058), (.152, .0060, .0074, .0080, .0062), (.186, .0070, .0110, .0080, .0070), (.206, .0070, .0140, .003, .004)]))
    p.add(lathe("tenor-ring", "drones-top", IVORY, "yellow-ochre-pale", [(.219, .0215), (.219, .0278), (.224, .0288), (.232, .0280), (.232, .0168), (.227, .0168), (.219, .0215)], [1, 0, 0], [0, 0, 0], tone=.95, role="body"))
    turned(p, "tenor-ring", "drones-top", "ivory", 4, (.219, .0278), (.224, .0288), (.232, .0280), role="body", solid=False)
    turned(p, "bass-stock", "bass", "wood", 0, (-.030, .0160), (.040, .0176), (.101, .0167), role="body")
    turned(p, "bass-ferrule", "bass", "nickel", 2, (.099, .0192), (.118, .0195))
    turned(p, "bass-joint", "bass", "wood", 1, (.117, .0127), (.205, .0133), (.288, .0126), (.294, .0147), (.304, .0145), (.308, .0098), (.385, .0096), role="body")
    turned(p, "bass-mount", "bass", "ivory", 3, (.117, .0135), (.123, .0222), (.135, .0228), (.141, .0132), role="body")
    turned(p, "bass-mid-mount", "bass-mid", "ivory", 3, (.000, .0160), (.014, .0166), (.019, .0222), (.031, .0227), (.038, .0140), role="body")
    turned(p, "bass-mid-ferrule", "bass-mid", "nickel", 4, (.001, .0168), (.014, .0170))
    turned(p, "bass-mid-joint", "bass-mid", "wood", 1, (.034, .0136), (.130, .0142), (.228, .0136), (.234, .0148), (.244, .0146), (.248, .0098), (.330, .0096), role="body")
    turned(p, "bass-mid-shade", "bass-mid", "wood2", 3, *curve([(.070, .0050, .0060, .003, .003), (.112, .0058, .0070, .0080, .0062), (.170, .0056, .0072, .0082, .0060), (.216, .0050, .0060, .003, .003)]))
    turned(p, "bass-top-mount", "bass-top", "ivory", 3, (.000, .0160), (.014, .0166), (.019, .0222), (.031, .0227), (.038, .0140), role="body")
    turned(p, "bass-top-ferrule", "bass-top", "nickel", 4, (.001, .0168), (.014, .0170))
    bell(p, "bass-top-pipe", "bass-top", 1, [(.034, .0136), (.120, .0145), (.212, .0150), (.242, .0212), (.268, .0272), (.2995, .0280)], [(.2995, .0172), (.268, .0152), (.238, .0096)], role="body")
    turned(p, "bass-top-shade", "bass-top", "wood2", 3, *curve([(.076, .0050, .0060, .003, .003), (.140, .0062, .0074, .0082, .0064), (.208, .0064, .0080, .0084, .0066), (.246, .0070, .0125, .0080, .0076), (.270, .0070, .0150, .003, .004)]))
    p.add(lathe("bass-ring", "bass-top", IVORY, "yellow-ochre-pale", [(.286, .0225), (.286, .0292), (.292, .0300), (.300, .0294), (.300, .0175), (.294, .0175), (.286, .0225)], [1, 0, 0], [0, 0, 0], tone=.95, role="body"))
    turned(p, "bass-ring", "bass-top", "ivory", 4, (.286, .0292), (.292, .0300), (.300, .0294), role="body", solid=False)
    line(p, "cord", "drones", "cord", 16, (.336, .013, .124, .005, .0060), (.341, .017, .108, .005, .0072), (.329, .004, .078, .0055, .0070), (.326, .001, .046, .0055, .0068), (.338, .016, .010, .005, .0076), (.343, .016, -.010, .005, .0074), (.336, .004, -.046, .0055, .0070), (.344, .003, -.084, .0055, .0068), (.366, .017, -.120, .005, .0076), (.369, .012, -.136, .005, .0060))
    turned(p, "tassel-a-cord", "tassel-a", "cord", 1, (0, 0, 0, .0055, .0060), (.070, -.002, .009, .0050, .0066), (.150, -.002, .006, .0050, .0060), (.204, 0, 0, .0055, .0066))
    turned(p, "tassel-a-skirt", "tassel-a", "tassel", 2, (.197, .0050), (.203, .0104), (.213, .0100), (.219, .0078), (.240, 0, .001, .0118, .0128), (.274, 0, -.001, .0122, .0142), (.299, 0, .001, .0122, .0136), role="body")
    turned(p, "tassel-a-shade", "tassel-a", "cord", 3, *curve([(.236, .006, -.004, .003, .003), (.262, .007, -.005, .0062, .0058), (.294, .007, -.004, .0060, .0066)]))
    turned(p, "tassel-b-cord", "tassel-b", "cord", 1, (0, 0, 0, .0055, .0060), (.060, -.002, -.008, .0050, .0064), (.130, -.002, -.005, .0050, .0060), (.184, 0, 0, .0055, .0066))
    turned(p, "tassel-b-skirt", "tassel-b", "tassel", 2, (.177, .0050), (.183, .0102), (.193, .0100), (.198, .0076), (.220, 0, -.001, .0118, .0130), (.250, 0, .001, .0122, .0138), (.270, 0, 0, .0120, .0130), role="body")
    turned(p, "tassel-b-shade", "tassel-b", "cord", 3, *curve([(.214, .006, -.004, .003, .003), (.240, .007, -.005, .0062, .0060), (.265, .007, -.004, .0058, .0062)]))
    p.write({"essence": text("A soft red pillow with a swan neck, and out of it a fan of three dark brush lines set with pale ochre lights; the threadbare patch glows ochre in the middle of the tartan.", "Ein weiches rotes Kissen mit Schwanenhals, daraus ein Fächer aus drei dunklen Pinsellinien mit hellen ockerfarbenen Lichtern; mitten im Tartan leuchtet die fadenscheinige Stelle ocker."),
             "proportions": text("True to the asset; joints swell by up to 1 mm so that no edge is ruled, cord and tassel lines are painted 11 to 15 mm wide.", "Maßtreu zum Asset; die Stücke schwellen um bis zu 1 mm, damit keine Kante gezogen wirkt, Kordel und Quastenschnüre sind 11 bis 15 mm breit gemalt."),
             "simplified": text("The sett is three broken red strokes across and two green ones along the bag; the seven finger holes are sepia dots on the stretch the fingers have rubbed brown; tuning pins run on as part of their joints.", "Das Karo besteht aus drei unterbrochenen roten Strichen quer und zwei grünen längs über den Sack; die sieben Grifflöcher sind Sepiatupfer auf der braun geriebenen Strecke; die Stimmzapfen laufen als Teil ihrer Stücke weiter."),
             "omitted": text("Combing of the joints, cord wraps, the thumb hole and the seams of the cover.", "Rillen der Stücke, Kordelwicklungen, das Daumenloch und die Nähte des Überzugs.")},
            {"essence": text("The bag is one body of a pillow and eight inner layers that the air carries outwards; the shades lie on it as proud lenses of full alizarin and swell with it.", "Der Sack ist ein Körper aus einem Kissen und acht inneren Schichten, die die Luft nach außen trägt; die Schatten liegen als vorstehende Linsen aus vollem Alizarin darauf und schwellen mit."),
             "proportions": text("0.080 m thick at rest, 0.19 m when blown; the washes on the bag stand 3 to 5 mm proud, the sepia pools on the pipes 1 to 2 mm.", "In Ruhe 0,080 m dick, aufgeblasen 0,19 m; die Lavierungen auf dem Sack stehen 3 bis 5 mm vor, das Sepia auf den Pfeifen 1 bis 2 mm."),
             "simplified": text("Bells and chanter foot are turned hollow down to a sepia floor; the other joints are solid; the cord lies as one sagging line over the three drones.", "Schallbecher und Fuß der Spielpfeife sind bis auf einen Sepiaboden hohl gedreht, die übrigen Stücke voll; die Kordel liegt als eine durchhängende Linie über den drei Bordunen."),
             "omitted": text("Bores beyond the bells, reeds, the thumb hole and the ground wash.", "Bohrungen jenseits der Becher, Rohrblätter, das Daumenloch und die Bodenlavierung.")}, NOTES)


def hundred():
    """🖼️ 1:100: each pipe a line of two strokes with two lights, the sett as three strokes, the patch, the torn fringe in two pieces."""
    p = Garden(PATH, 100, INK)
    bag(p, [(-.310, .002, .026, .013, .016), (-.300, .000, .052, .021, .030), (-.284, -.002, .078, .028, .045), (-.236, .001, .109, .038, .074), (-.150, .003, .124, .040, .092), (-.040, -.001, .1235, .040, .092), (.066, .010, .105, .040, .081), (.142, .032, .075, .038, .058), (.208, .072, .043, .034, .035)],
        [(.165, .050, .036), (.212, .089, .0368), (.255, .156, .031)], [(.150, .036, .010), (.166, .049, .026), (.184, .063, .035)], (.34, .68, 1), (.68, 1), .010)
    turned(p, "fringe-tail", "bag", "fringe", -3, (-.242, -.036, .110, .004, .034), (-.212, -.036, .118, .004, .045), (-.178, -.036, .117, .004, .037), (-.142, -.036, .118, .004, .045), (-.112, -.036, .110, .004, .033))
    turned(p, "fringe-neck", "bag", "fringe", -3, (-.064, -.036, .108, .004, .032), (-.034, -.036, .118, .004, .045), (.000, -.036, .117, .004, .037), (.034, -.036, .118, .004, .044), (.061, -.036, .110, .004, .033))
    touch(p, "bag-shade", "cover2", 2, .75, (-.150, .028, -.086, .002, .003), (-.085, .030, -.082, .0085, .015), (-.015, .031, -.069, .0110, .028), (.052, .031, -.042, .0115, .035), (.112, .031, -.004, .0095, .026), (.166, .029, .036, .002, .003))
    touch(p, "bag-fold", "cover2", 2, .6, (-.274, .024, .040, .002, .003), (-.210, .029, .079, .0095, .017), (-.130, .028, .090, .0095, .013), (-.066, .026, .098, .002, .003))
    for name, u in (("tail", -.205), ("mid", .012)):
        line(p, f"sett-{name}", "bag", "sett", 4, (u - .004, .034, -.062, .003, .007), (u + .003, .0385, -.010, .0045, .0145), (u - .002, .036, .058, .003, .009), share=.9)
    touch(p, "sett-along", "sett2", 5, .85, (-.225, .032, .046, .003, .006), (-.120, .0385, .056, .0045, .0125), (.020, .0365, .053, .003, .007))
    touch(p, "worn-patch", "worn", 7, 1, (-.186, .038, -.010, .002, .012), (-.140, .039, -.004, .0040, .038), (-.080, .039, -.008, .0040, .040), (-.028, .038, .002, .002, .013))
    line(p, "collar", "bag", "hide", 6, (.240, 0, .125, .0340, .0340), (.263, 0, .1735, .0290, .0290))
    bell(p, "chanter-pipe", "chanter", 1, [(-.050, .0170), (.028, .0182), (.048, .0200), (.074, .0184), (.096, .0142), (.230, .0146), (.366, .0156), (.392, .0186), (.4195, .0245)], [(.4195, .0170), (.396, .0120), (.372, .0100)])
    p.add(lathe("chanter-sole", "chanter", IVORY, "yellow-ochre-pale", [(.402, .0200), (.402, .0290), (.4185, .0303), (.4185, .0200), (.402, .0200)], [1, 0, 0], [0, 0, 0], tone=.95, role="texture"))
    turned(p, "chanter-sole", "chanter", "ivory", 3, (.402, .0290), (.4185, .0303), solid=False)
    turned(p, "chanter-rubbed", "chanter", "rubbed", 4, *curve([(.140, .008, 0, .003, .004), (.215, .010, .001, .0068, .0100), (.290, .010, -.001, .0072, .0108), (.345, .009, 0, .003, .004)]))
    turned(p, "blowpipe-pipe", "blowpipe", "wood", 0, (0, .0168), (.060, .0186), (.106, .0190), (.124, .0148), (.230, .0144), (.310, .0030, 0, .0142, .0146), (.352, .0045, 0, .0128, .0132), (.389, .0062, 0, .0112, .0118))
    turned(p, "blowpipe-mount", "blowpipe", "ivory", 2, (.100, .0170), (.109, .0222), (.126, .0226), (.134, .0162))
    turned(p, "blowpipe-tape", "blowpipe", "black", 3, (.168, .0152), (.180, .0164), (.198, .0162), (.210, .0150))
    for bone, top, end in (("drones", "drones-top", .2300), ("tenor-outer", "tenor-outer-top", .2220)):
        turned(p, f"{bone}-joint", bone, "wood", 0, (-.030, .0164), (.040, .0184), (.102, .0186), (.128, .0146), (.200, .0152), (.310, .0144))
        turned(p, f"{bone}-mount", bone, "ivory", 2, (.094, .0186), (.103, .0232), (.121, .0237), (.130, .0160))
        turned(p, f"{top}-mount", top, "ivory", 3, (-.002, .0172), (.010, .0228), (.030, .0236), (.039, .0162))
        bell(p, f"{top}-pipe", top, 1, [(.020, .0146), (.090, .0152), (.152, .0154), (.186, .0218), (.210, .0264), (end, .0274)], [(end, .0190), (.200, .0150), (.176, .0110)])
        turned(p, f"{top}-shade", top, "wood2", 3, *curve([(.072, .006, .007, .003, .004), (.128, .008, .009, .0088, .0088), (.182, .009, .013, .0095, .0096), (.207, .009, .015, .003, .004)]))
    p.add(lathe("tenor-ring", "drones-top", IVORY, "yellow-ochre-pale", [(.210, .0230), (.210, .0284), (.2315, .0290), (.2315, .0192), (.223, .0192), (.210, .0230)], [1, 0, 0], [0, 0, 0], tone=.95, role="texture"))
    turned(p, "tenor-ring", "drones-top", "ivory", 4, (.210, .0284), (.2315, .0290), solid=False)
    turned(p, "bass-joint", "bass", "wood", 0, (-.030, .0164), (.044, .0185), (.112, .0188), (.138, .0148), (.230, .0154), (.340, .0146))
    turned(p, "bass-mount", "bass", "ivory", 2, (.104, .0188), (.113, .0236), (.131, .0241), (.140, .0162))
    turned(p, "bass-mid-mount", "bass-mid", "ivory", 3, (-.002, .0174), (.010, .0234), (.030, .0241), (.039, .0164))
    turned(p, "bass-mid-joint", "bass-mid", "wood", 1, (.020, .0147), (.130, .0154), (.285, .0147))
    turned(p, "bass-mid-shade", "bass-mid", "wood2", 2, *curve([(.080, .006, .007, .003, .004), (.140, .008, .009, .0090, .0088), (.205, .007, .008, .003, .004)]))
    turned(p, "bass-top-mount", "bass-top", "ivory", 3, (-.002, .0174), (.010, .0234), (.030, .0241), (.039, .0164))
    bell(p, "bass-top-pipe", "bass-top", 1, [(.020, .0147), (.120, .0157), (.208, .0160), (.244, .0228), (.276, .0282), (.2992, .0286)], [(.2992, .0200), (.266, .0158), (.236, .0112)])
    turned(p, "bass-top-shade", "bass-top", "wood2", 3, *curve([(.096, .006, .007, .003, .004), (.168, .008, .009, .0092, .0092), (.238, .009, .014, .0098, .0104), (.268, .009, .016, .003, .004)]))
    p.add(lathe("bass-ring", "bass-top", IVORY, "yellow-ochre-pale", [(.278, .0240), (.278, .0294), (.300, .0300), (.300, .0202), (.291, .0202), (.278, .0240)], [1, 0, 0], [0, 0, 0], tone=.95, role="texture"))
    turned(p, "bass-ring", "bass-top", "ivory", 4, (.278, .0294), (.300, .0300), solid=False)
    line(p, "cord", "drones", "cord", 16, (.338, .014, .122, .006, .0110), (.330, .010, .062, .007, .0130), (.341, .017, .002, .006, .0140), (.342, .010, -.062, .007, .0128), (.368, .014, -.134, .006, .0110))
    for name, sway, knot, tip in (("a", .008, .198, .299), ("b", -.008, .178, .270)):
        turned(p, f"tassel-{name}-cord", f"tassel-{name}", "cord", 1, (0, .001, 0, .0080, .0100), (knot * .5, .001, sway, .0075, .0092), (knot + .012, .001, 0, .0080, .0100))
        turned(p, f"tassel-{name}-skirt", f"tassel-{name}", "tassel", 2, (knot, .002, 0, .0110, .0118), (knot + .040, .002, sway * .15, .0136, .0160), (tip, .002, 0, .0138, .0168))
    p.write({"essence": text("One pencilled red pillow; every pipe is a dark brush line without contour, broken by ochre lights where the mounts sit, tied together by one blue stroke.", "Ein rotes Kissen mit Bleistiftkontur; jede Pfeife ist eine dunkle Pinsellinie ohne Kontur, an den Fassungen von ockerfarbenen Lichtern unterbrochen und von einem blauen Strich zusammengebunden."),
             "proportions": text("Pipes painted 29 to 31 mm wide instead of 24 to 27 mm, mounts 47 mm, the cord 22 to 28 mm; all lengths true.", "Pfeifen 29 bis 31 mm breit gemalt statt 24 bis 27 mm, Fassungen 47 mm, die Kordel 22 bis 28 mm; alle Längen maßtreu."),
             "simplified": text("Stock and lower joint are one stroke, ferrule and mount one light; two red strokes and one green one stand for the sett; the fringe is two scalloped pieces with the torn gap between them.", "Stock und Unterstück sind ein Strich, Zwinge und Fassung ein Licht; zwei rote Striche und ein grüner stehen für das Karo; die Fransen sind zwei gewellte Stücke mit der Lücke dazwischen."),
             "omitted": text("Finger holes, nickel ferrules, tassel knots, tuning pins and the loose threads of the patch.", "Grifflöcher, Neusilberzwingen, Quastenknoten, Stimmzapfen und die losen Fäden der abgewetzten Stelle.")},
            {"essence": text("A pillow with three hidden layers on either side for the air, and smooth turned pipes whose sepia pools face away from the light.", "Ein Kissen mit drei verborgenen Schichten auf jeder Seite für die Luft und glatt gedrehte Pfeifen, deren Sepia vom Licht abgewandt liegt."),
             "proportions": text("Washes on the bag stand 3 to 6 mm proud, on the pipes 2 mm; the thickened blowpipe is lifted by up to 6 mm at its tip so that it rests on the shelf.", "Die Lavierungen stehen auf dem Sack 3 bis 6 mm vor, auf den Pfeifen 2 mm; das verbreiterte Anblasrohr ist an der Spitze bis zu 6 mm angehoben, damit es auf dem Regal aufliegt."),
             "simplified": text("The three bells and the chanter foot are hollow with a dark floor; each tassel is a cord and one skirt.", "Die drei Schallbecher und der Fuß der Spielpfeife sind hohl mit dunklem Boden; jede Quaste ist eine Schnur mit einem Rock."),
             "omitted": text("Ferrules as separate rings, finger holes, bores beyond the bells and the ground wash.", "Zwingen als eigene Ringe, Grifflöcher, Bohrungen jenseits der Becher und die Bodenlavierung.")}, NOTES)


def two_hundred():
    """🖼️ 1:200: the bag as one mass with a loose touch and its pale patch, five brush lines, one light on each drone."""
    p = Garden(PATH, 200, INK)
    bag(p, [(-.310, .003, .024, .015, .018), (-.299, .001, .055, .024, .034), (-.262, -.003, .097, .035, .060), (-.150, .003, .1255, .040, .092), (.004, .000, .119, .040, .091), (.112, .023, .088, .039, .070), (.186, .052, .055, .036, .038)],
        [(.165, .050, .036), (.222, .097, .0375), (.262, .170, .032)], [(.130, .026, .010), (.152, .040, .028), (.178, .059, .036)], (.5, 1), (.5, 1), .015)
    turned(p, "fringe-tail", "bag", "fringe", -3, (-.246, -.035, .108, .005, .036), (-.180, -.035, .117, .005, .046), (-.120, -.035, .108, .005, .034))
    turned(p, "fringe-neck", "bag", "fringe", -3, (-.056, -.035, .107, .005, .035), (.004, -.035, .117, .005, .046), (.064, -.035, .108, .005, .036))
    touch(p, "bag-shade", "cover2", 2, .7, (-.160, .027, -.088, .002, .004), (-.080, .0285, -.080, .0100, .021), (.005, .0290, -.062, .0125, .036), (.088, .0290, -.022, .0125, .042), (.182, .0285, .044, .002, .005))
    touch(p, "worn-patch", "worn", 4, 1, (-.196, .037, .012, .002, .014), (-.140, .0385, .018, .0045, .042), (-.070, .0385, .012, .0045, .040), (-.018, .037, .016, .002, .014))
    turned(p, "chanter", "chanter", "wood", 0, (-.030, .0210), (.060, .0225), (.110, .0200), (.250, .0195), (.372, .0205), (.400, .0265), (.419, .0300))
    turned(p, "chanter-rubbed", "chanter", "rubbed", 2, *curve([(.140, .012, .001, .004, .005), (.230, .014, .002, .0100, .0150), (.330, .012, 0, .004, .005)]))
    turned(p, "blowpipe", "blowpipe", "wood", 0, (0, .0205), (.100, .0225), (.180, 0, 0, .0190, .0205), (.290, .006, 0, .0185, .0200), (.389, .0125, 0, .0175, .0185))
    for bone, start, mid, end, mouth, ring in (("drones", "drones", .300, .527, .0190, True), ("tenor-outer", "tenor-outer", .296, .517, .0205, False), ("bass", "bass", .335, .895, .0195, True)):
        long = bone == "bass"
        bell(p, f"{bone}-pipe", start, 0, [(-.030, .0205), (.070, .0225), (.150, .0200), (mid, .0208), (end - .180, .0203), (end - .080, .0212), (end - .035, .0275), (end - (.0008 if ring else 0), .0290 if long else .0280)], [(end - (.0008 if ring else 0), mouth), (end - .030, .0165), (end - .050, .0125)])
        turned(p, f"{bone}-light", start, "ivory", 1, (mid - .010, .0215), (mid + .006, .0252), (mid + .040, .0258), (mid + .056, .0218))
        if ring:
            p.add(lathe(f"{bone}-ring", start, IVORY, "yellow-ochre-pale", [(end - .038, .0250), (end - .034, .0290), (end, .0300), (end, .0196), (end - .012, .0196), (end - .038, .0250)], [1, 0, 0], [0, 0, 0], tone=.95, role="texture"))
            turned(p, f"{bone}-ring", start, "ivory", 2, (end - .038, .0275), (end - .034, .0290), (end, .0300), solid=False)
    turned(p, "bass-light-top", "bass", "ivory", 1, (.585, .0215), (.601, .0252), (.635, .0258), (.651, .0218))
    p.write({"essence": text("A red blot with a neck and an ochre worn patch, three dark strokes fanning out of it; each drone carries its pale lights, and the outer tenor ends dark because its ring cap is lost.", "Ein roter Fleck mit Hals und ockerfarbener abgewetzter Stelle, aus dem drei dunkle Striche fächern; jeder Bordun trägt seine hellen Lichter, und der äußere Tenor endet dunkel, weil ihm der Ring fehlt."),
             "proportions": text("Pipes painted 40 to 45 mm wide, 0.2 mm on paper, bells 56 to 60 mm; lengths and the spread of the fan are true.", "Pfeifen 40 bis 45 mm breit gemalt, 0,2 mm auf dem Papier, Schallbecher 56 bis 60 mm; Längen und Fächerung sind maßtreu."),
             "simplified": text("Every pipe is one stroke; all mounts of a tenor gather in one light, those of the bass in two; the collar melts into the neck; the fringe is two strokes with the gap.", "Jede Pfeife ist ein Strich; alle Fassungen eines Tenors sammeln sich in einem Licht, die des Basses in zweien; der Lederkragen geht im Hals auf; die Fransen sind zwei Striche mit der Lücke."),
             "omitted": text("Sett, cord, tassels, tape, stocks and every pencil stroke but the contour of the bag.", "Karo, Kordel, Quasten, Klebeband, Stöcke und jeder Bleistiftstrich außer der Kontur des Sacks.")},
            {"essence": text("A rounded pillow with two layers a side that swell with the breath, and five smooth rods, the three drones opening into hollow bells.", "Ein gerundetes Kissen mit zwei Schichten je Seite, die mit dem Atem schwellen, und fünf glatte Stäbe, von denen sich die drei Bordune zu hohlen Bechern öffnen."),
             "proportions": text("The touch on the bag stands 3 to 5 mm proud, the lights ring the drones by 5 mm; the blowpipe tip is lifted 12 mm onto the shelf.", "Der Tupfer auf dem Sack steht 3 bis 5 mm vor, die Lichter umringen die Bordune um 5 mm; die Spitze des Anblasrohrs ist 12 mm auf das Regal angehoben."),
             "simplified": text("The joints of a drone are one turned body on its lowest bone, since its slides never move in a pose or clip.", "Die Stücke eines Borduns sind ein gedrehter Körper am untersten Knochen, da seine Züge sich in keiner Pose und keinem Clip bewegen."),
             "omitted": text("The bore of the chanter, sepia pools on the pipes and the ground wash.", "Die Bohrung der Spielpfeife, Sepia auf den Pfeifen und die Bodenlavierung.")}, NOTES)


def five_hundred():
    """🖼️ 1:500: a red blot with its dark drop and five strokes."""
    p = Garden(PATH, 500, INK)
    bag(p, [(-.310, .002, .028, .030, .032), (-.296, .000, .062, .037, .046), (-.255, -.003, .100, .040, .066), (-.205, -.003, .117, .040, .080), (-.050, .003, .1255, .040, .093), (.100, .019, .096, .040, .080), (.186, .052, .056, .038, .040)], [(.165, .050, .037), (.220, .096, .0385), (.262, .170, .0375)], [(.125, .024, .012), (.150, .040, .030), (.178, .060, .037)], (.5, 1), (.5, 1), .020)
    touch(p, "bag-shade", "cover2", 2, .7, (-.140, .024, -.080, .003, .006), (-.060, .0265, -.070, .0125, .036), (.030, .0275, -.046, .0150, .057), (.115, .0275, .000, .0140, .050), (.195, .026, .058, .003, .008))
    turned(p, "chanter", "chanter", "wood", 0, (-.010, .007, 0, .0330, .0260), (.200, .007, .002, .0330, .0250), (.350, .008, 0, .0350, .0320), (.420, .009, 0, .0385, .0400))
    turned(p, "blowpipe", "blowpipe", "wood", 0, (0, .0, 0, .0320, .0250), (.200, .011, .002, .0310, .0240), (.389, .0255, 0, .0310, .0265))
    turned(p, "drones-pipe", "drones", "wood", 0, (-.010, .007, 0, .0320, .0230), (.250, .007, .001, .0320, .0230), (.440, .007, 0, .0345, .0290), (.527, .009, 0, .0385, .0360))
    turned(p, "tenor-outer-pipe", "tenor-outer", "wood", 0, (-.010, .007, 0, .0320, .0230), (.250, .007, -.001, .0320, .0230), (.430, .007, 0, .0340, .0285), (.517, .009, 0, .0380, .0350))
    turned(p, "bass-pipe", "bass", "wood", 0, (-.010, .007, 0, .0320, .0230), (.300, .007, -.002, .0325, .0240), (.620, .007, .002, .0330, .0250), (.800, .008, 0, .0350, .0300), (.895, .009, 0, .0390, .0400))
    p.write({"essence": text("A pencilled red blot with one dark red drop, a stroke up to the chanter and three strokes fanning down: the pipes at a glance.", "Ein roter Fleck mit Bleistiftkontur und einem dunkelroten Tropfen, ein Strich hinauf zur Spielpfeife und drei, die nach unten fächern: der Dudelsack auf einen Blick."),
             "proportions": text("Pipes painted 46 to 80 mm wide, widening towards the bells so that the fan stays open; outer dimensions are true.", "Pfeifen 46 bis 80 mm breit gemalt, zu den Bechern hin breiter, damit der Fächer offen bleibt; die Außenmaße sind maßtreu."),
             "simplified": text("Bag, neck and collar are one wash; each pipe is a single stroke without contour, kept apart because it moves alone.", "Sack, Hals und Kragen sind eine Lavierung; jede Pfeife ist ein einzelner Strich ohne Kontur, getrennt gehalten, weil sie sich allein bewegt."),
             "omitted": text("Mounts, bells, fringe, worn patch, cord and tassels.", "Fassungen, Schallbecher, Fransen, abgewetzte Stelle, Kordel und Quasten.")},
            {"essence": text("A soft pillow that still fills with air, a dark red lens on its shadow side and five rounded rods.", "Ein weiches Kissen, das sich noch mit Luft füllt, eine dunkelrote Linse auf seiner Schattenseite und fünf gerundete Stäbe."),
             "proportions": text("Rods are lifted 7 to 26 mm on their bones so that their widened bodies lie on the shelf; the lens stands 4 mm proud.", "Die Stäbe sind auf ihren Knochen um 7 bis 26 mm angehoben, damit ihre verbreiterten Körper auf dem Regal liegen; die Linse steht 4 mm vor."),
             "simplified": text("Two layers a side carry the breath; bells are closed ends.", "Zwei Schichten je Seite tragen den Atem; die Schallbecher sind geschlossene Enden."),
             "omitted": text("Hollow bells, every accent and the ground wash.", "Hohle Becher, jeder Akzent und die Bodenlavierung.")}, NOTES)


for page in (two_hundred, five_hundred, hundred, fifty):
    page()
