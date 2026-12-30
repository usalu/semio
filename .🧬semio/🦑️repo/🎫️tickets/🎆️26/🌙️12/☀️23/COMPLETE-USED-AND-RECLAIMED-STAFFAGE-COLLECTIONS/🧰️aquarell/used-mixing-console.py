"""🎚️ Used 24-channel mixing console in its open flight case in aquarell at 1:50, 1:100, 1:200 and 1:500: the black laminate as pale neutral tint with a dark touch low on the shadow side, the foam as an ultramarine field, the desk as reserved paper with rows of coloured knob dabs and the uneven line of the faders. Every number is placed by hand."""
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.realpath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, ALL, LIMB, text, soft, blob, slab, cut, turn
from c_kit import IDENT
from garden import Garden, orient

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🔌️appliances/used-mixing-console", "case"
EF, EP, FP = (E_, F_), (E_, P_), (F_, P_)
LAM, FOAM, DESK, KNOB, ZINC, CHEEK, ARM, PSU, CABLE, TAPE = "case-laminate", "pe-foam", "panel-steel", "knob-abs", "zinc-steel", "cheek-abs", "armrest-vinyl", "psu-steel", "cable-rubber", "tape"
INK = {"shell": (LAM, "neutral-tint-pale", .85), "shell2": (LAM, "neutral-tint", .6), "shell3": (LAM, "sepia", .5), "scratch": (LAM, "paper", .95), "chip": (LAM, "burnt-sienna", .65), "gl": (LAM, "graphite", .35), "alu": ("aluminium", "paper", .95),
       "foam": (FOAM, "ultramarine-pale", .85), "foam2": (FOAM, "ultramarine", .55), "gf": (FOAM, "graphite", .35),
       "desk": (DESK, "paper", .95), "desk2": (DESK, "neutral-tint-pale", .75), "desk3": (DESK, "shadow-blue", .65), "track": (DESK, "paper", .95), "meter": (DESK, "sepia", .5), "gd": (DESK, "graphite", .35),
       "cheek": (CHEEK, "neutral-tint", .6), "cheek2": (CHEEK, "sepia", .5), "arm": (ARM, "burnt-sienna-pale", .85), "arm2": (ARM, "burnt-sienna", .65), "worn": (ARM, "paper", .9),
       "red": (KNOB, "alizarin", .7), "blue": (KNOB, "ultramarine", .7), "green": (KNOB, "sap-green", .7), "ochre": (KNOB, "yellow-ochre", .75), "grey": (KNOB, "neutral-tint", .6), "black": (KNOB, "sepia", .5), "white": (KNOB, "paper", .95),
       "zinc": (ZINC, "ultramarine-pale", .85), "zinc2": (ZINC, "neutral-tint", .6), "new": (ZINC, "paper", .95), "rust": (ZINC, "burnt-sienna", .65), "foot": ("rubber", "sepia", .5),
       "psu": (PSU, "paper", .95), "psu2": (PSU, "neutral-tint-pale", .75), "vent": (PSU, "neutral-tint", .6), "face": ("psu-alu", "shadow-blue", .75), "cable": (CABLE, "neutral-tint", .6), "cable2": (CABLE, "sepia", .5),
       "tape": (TAPE, "yellow-ochre-pale", .9), "tape2": (TAPE, "yellow-ochre", .65), "label": (TAPE, "paper", .95), "scrap": (TAPE, "alizarin", .6), "gt": (TAPE, "graphite", .35)}
NOTES = text("Used analogue mixing console in its open flight case, painted wet: the black laminate is a pale neutral wash with neutral tint low on the shadow side and a small sepia core, the foam an ultramarine field, the desk reserved paper. "
             "The asset names no hues for knobs, foam and armrest; red, blue, green and ochre knob rows, blue foam and a brown armrest are the choice of the painter. All coordinates are placed by hand on the published rig; nothing is converted from the realistic geometry.",
             "Gebrauchtes analoges Mischpult in seinem offenen Flightcase, nass gemalt: das schwarze Laminat ist eine helle neutrale Lavierung mit Neutraltinte unten auf der Schattenseite und einem kleinen Kern in Sepia, der Schaumstoff ein Feld in Ultramarin, das Pult ausgespartes Papier. "
             "Das Asset nennt keine Farbtöne für Knöpfe, Schaumstoff und Handauflage; rote, blaue, grüne und ockerfarbene Knopfreihen, blauer Schaumstoff und eine braune Handauflage sind die Wahl des Malers. Alle Koordinaten sind von Hand auf dem veröffentlichten Rig gesetzt; nichts ist aus der realistischen Geometrie umgerechnet.")
FALL = math.atan2(0.09, 0.57)
DOWN, OUT = (math.cos(FALL), -math.sin(FALL)), (math.sin(FALL), math.cos(FALL))
TILTED = orient([[OUT[0], 0, DOWN[0]], [OUT[1], 0, DOWN[1]], [0, 1, 0]])


def on(s, n=0.0):
    """📐 The point (x, y) `s` metres down the control panel from its rear edge and `n` metres proud of it."""
    return -0.17 + DOWN[0] * s + OUT[0] * n, 0.227 + DOWN[1] * s + OUT[1] * n


def sway(rings, axis, steps=5):
    """🌊 Hand-placed rings with `steps` rings laid between each pair on a smooth curve over the way along the stack, so unevenly spaced rings never kink."""
    last = len(rings) - 1

    def lean(i, k):
        a, b = rings[max(0, i - 1)], rings[min(last, i + 1)]
        return (b[k] - a[k]) / (b[axis] - a[axis])

    out = []
    for i in range(last):
        a, b = rings[i], rings[i + 1]
        way = b[axis] - a[axis]
        for t in (step / (steps + 1) for step in range(steps + 1)):
            curve = lambda k: (2 * t ** 3 - 3 * t * t + 1) * a[k] + (t ** 3 - 2 * t * t + t) * way * lean(i, k) + (3 * t * t - 2 * t ** 3) * b[k] + (t ** 3 - t * t) * way * lean(i + 1, k)
            out.append((*(a[k] + way * t if k == axis else curve(k) for k in range(3)), max(curve(3), .001), max(curve(4), .001), *a[5:]))
    return out + [rings[-1]]


def lay(p, id, bone, ink, z, sections, q, views, solid, role):
    """🖌️ One soft body through placed sections in the frame of its bone, for the drawing and the model at once."""
    material, swatch, tone = p.palette[ink]
    if views: p._loft(id, bone, sections, q, swatch, tone, z, role, views)
    if solid: p.add(soft(id, bone, material, swatch, sections, rot=q, tone=tone, role=role))


def placed(p, bone, rings):
    """📍 Rings in the frame of their bone: those of the lid are placed in it (from the hinge, from the open side, left), all others in the world."""
    return rings if bone == "lid" else [(*p.local(bone, q[:3]), *q[3:]) for q in rings]


def limb(p, id, bone, ink, z, *rings, views=ALL, solid=True, role="body"):
    """➡️ A body stacked ahead (on the lid: from the hinge up) through rings (x, y, z, half y, half z[, exponent])."""
    lay(p, id, bone, ink, z, placed(p, bone, sway(rings, 0) if len(rings) > 2 else rings), LIMB, views, solid, role)


def along(p, id, bone, ink, z, *rings, views=ALL, solid=True, role="body"):
    """↔️ A body stacked along the length of the desk through rings (x, y, z, half x, half y[, exponent])."""
    lay(p, id, bone, ink, z, placed(p, bone, sway(rings, 2) if len(rings) > 2 else rings), IDENT, views, solid, role)


def slope(p, id, ink, z, *rings, views=FP, solid=True, role="texture", bone="console"):
    """🎛️ A body lying on the control panel through rings (way down the panel, height over it, z, half height, half z[, exponent])."""
    lay(p, id, bone, ink, z, placed(p, bone, [(*on(q[0], q[1]), *q[2:]) for q in (sway(rings, 0) if len(rings) > 2 else rings)]), TILTED, views, solid, role)


def under(p, id, bone, views, z, *rings, by=limb):
    """📄 Two layers of bare paper under a wash that must hide what lies behind it."""
    material, swatch, tone = p.palette["scratch"]
    for name in (id, id + "-2"): by(p, name, bone, "scratch", z, *rings, views=views, solid=False, role="texture")


def bowed(points, steps=5):
    """🎣 Hand-placed points (x, y, z, half width) with points laid between them by a spline."""
    at = lambda i: points[max(0, min(len(points) - 1, i))]
    out = []
    for i in range(len(points) - 1):
        a, b, c, d = at(i - 1), at(i), at(i + 1), at(i + 2)
        for t in (step / (steps + 1) for step in range(steps + 1)):
            out.append(tuple(0.5 * (2 * b[k] + (c[k] - a[k]) * t + (2 * a[k] - 5 * b[k] + 4 * c[k] - d[k]) * t * t + (3 * b[k] - a[k] - 3 * c[k] + d[k]) * t ** 3) for k in range(4)))
    return out + [points[-1]]


def line(p, id, bone, ink, z, *points, views=ALL, solid=True, role="texture"):
    """🖌️ One brush line through points (x, y, z, half width), on the lid in its own frame."""
    material, swatch, tone = p.palette[ink]
    points = bowed(points) if len(points) > 2 else points
    p.tube(id, bone, [(*(q[:3] if bone == "lid" else p.local(bone, q[:3])), q[3], q[3]) for q in points], swatch, material, tone, z, views=views, solid=solid, role=role, tips=False)


def dot(p, id, bone, ink, z, at, r, views=ALL):
    """⚫ A touch of the brush tip."""
    material, swatch, tone = p.palette[ink]
    p.dot(id, bone, at if bone == "lid" else tuple(p.local(bone, at)), r, swatch, material, tone, z, views=views)


def loop(cx, y, cz, half, radii, start=0.0):
    """⭕ A freehand ring of cable lying in the case: one hand-chosen radius per point."""
    points = [(cx + q * math.cos(math.radians(start + 360 * i / len(radii))), y, cz + q * math.sin(math.radians(start + 360 * i / len(radii))), half) for i, q in enumerate(radii)]
    return points + [points[0]]


def touches(p, view, id, bone, ink, z, rings):
    """🫧 One line-less wash of many separate brush touches."""
    material, swatch, tone = p.palette[ink]
    p.s.wash(view, id, bone, rings[0], swatch, tone, z, role="texture", holes=rings[1:])


def bead(x, y, r):
    """🔵 A round touch, a little wider than high, never a true circle."""
    return [(x + r, y), (x + r * .28, y + r * .92), (x - r * .85, y + r * .55), (x - r * .8, y - r * .6), (x + r * .34, y - r * .95)]


def tile(x, y, a, b):
    """▬ A flat brush touch with four lifted corners."""
    return [(x - a, y - b, K), (x + a, y - b * .92, K), (x + a * .94, y + b, K), (x - a * .95, y + b * .95, K)]


def knobs(p, id, ink, s, r, z0, pitch, count, z=4.2):
    """🎛️ A row of knobs across the channels: one wash of beads in plan, one repeated soft body in the model."""
    material, swatch, tone = p.palette[ink]
    x, y = on(s, r * .55)
    touches(p, P_, id, "console", ink, z, [bead(x, z0 + pitch * i, r) for i in range(count)])
    p.add(blob(id, "console", material, swatch, p.local("console", (x, y, z0)), (r, r * .8, r), role="detail", tone=tone - .1, q=turn("w", -math.degrees(FALL)), repeat={"count": count, "translation": [0, 0, pitch]}))


def comb(p, id, ink, y, r, z0, pitch, count, z=4.2):
    """🪮 The same row seen from ahead over the rim of the case."""
    touches(p, F_, id, "console", ink, z, [bead(z0 + pitch * i, y, r) for i in range(count)])


def cap(p, id, ink, s, z, a, b, high, bone="console"):
    """🎚️ The body of one fader cap standing on the panel."""
    material, swatch, tone = p.palette[ink]
    p.add(slab(id, bone, material, swatch, (2 * a, high, 2 * b), p.local(bone, (*on(s, high / 2), z)), role="detail", tone=tone - .1, round=high * .3, q=turn("w", -math.degrees(FALL))))


def wedge(p, id, ink, side, z0, z1):
    """🧇 A body with the hand-drawn side (x, y) of the desk pushed from `z0` to `z1`."""
    material, swatch, tone = p.palette[ink]
    p.add(cut(id, "console", material, swatch, [p.local("console", (x, y, 0))[:2] for x, y in side], "xy", z0, z1, tone=tone))


def flat(p, view, id, ink, z, points, role="body", under=0, bone="console"):
    """💧 A flat hand-drawn wash with `under` layers of paper below it."""
    material, swatch, tone = p.palette[ink]
    for i in range(under): p.s.glaze(view, f"{id}-paper-{i + 1}", bone, points, "paper", .95, z - .05)
    p.s.wash(view, id, bone, points, swatch, tone, z, role=role)


def s50(p):
    s = p.s
    back = [(.0015, .1415, 0, .0085, .528, 9), (.3, .141, .001, .0088, .5315, 9), (.65, .1415, -.001, .0085, .529, 9), (.9385, .141, 0, .0088, .531, 9)]
    under(p, "lid-back-paper", "lid", (P_,), 7.9, *back)
    limb(p, "lid-back", "lid", "shell", (8, 1, 8), *back)
    bed = [(.016, .1175, 0, .0145, .514, 9), (.32, .117, .001, .015, .516, 9), (.68, .1178, 0, .0145, .5145, 9), (.924, .1175, 0, .0145, .515, 9)]
    under(p, "foam-paper", "lid", (F_,), 1.1, *bed)
    limb(p, "lid-foam", "lid", "foam", (7.8, 1.2, 7.8), *bed, role="texture")
    limb(p, "lid-foam-touch", "lid", "foam2", (7.7, 1.3, 7.85), (.03, .1015, .1, .003, .4, 2.5), (.11, .1015, .22, .0035, .285, 2.5), (.19, .1015, .33, .0035, .172, 2.5), (.32, .1015, .428, .0035, .076, 2.5), (.5, .1015, .474, .003, .034, 2.5), (.68, .1015, .497, .002, .012, 2.5), (.78, .1015, .506, .0015, .002, 2.5), role="texture")
    line(p, "foam-joint", "lid", "gf", (7.7, 1.35, 7.86), (.515, .102, -.49, .0016), (.522, .102, -.2, .0016), (.517, .102, .12, .0016), views=FP, role="detail")
    limb(p, "pocket", "lid", "tape", (7.7, 1.4, 7.87), (.6, .0995, -.05, .004, .148, 8), (.7, .099, -.053, .0045, .153, 8), (.8, .0995, -.049, .004, .147, 8), views=FP)
    limb(p, "pocket-touch", "lid", "tape2", (7.7, 1.45, 7.88), (.606, .0945, .0, .002, .09, 2.5), (.635, .0945, .045, .002, .046, 2.5), (.7, .0945, .078, .002, .017, 2.5), (.77, .0945, .088, .0015, .004, 2.5), views=FP, role="texture")
    line(p, "pocket-edge", "lid", "gt", (7.7, 1.46, 7.89), (.762, .0945, -.185, .0015), (.757, .0945, -.06, .0015), (.763, .0945, .07, .0015), views=FP, role="detail")
    near = [(.001, .075, -.5238, .0745, .0062, 9), (.3, .0757, -.5242, .0752, .0064, 9), (.65, .0745, -.5235, .0742, .0062, 9), (.939, .075, -.524, .0748, .0063, 9)]
    under(p, "lid-near-paper", "lid", (E_,), 8.5, *near)
    limb(p, "lid-side-near", "lid", "shell", 8.6, *near, views=(E_,))
    limb(p, "lid-side-near", "lid", "shell", (0, 1.7, 8.6), *near, views=FP, solid=False, role="texture")
    limb(p, "lid-side-far", "lid", "shell", (0, 1.7, 8.6), (.001, .075, .5238, .0745, .0062, 9), (.34, .0745, .5242, .0742, .0064, 9), (.939, .075, .524, .0748, .0063, 9), views=FP, role="texture")
    limb(p, "lid-rim-hinge", "lid", "shell", (0, 1.6, 7.95), (.001, .075, 0, .0745, .528, 9), (.0145, .075, 0, .0745, .529, 9), views=FP, role="texture")
    free = [(.9255, .075, 0, .0745, .529, 9), (.932, .0752, .001, .0748, .5315, 9), (.939, .075, 0, .0745, .5295, 9)]
    under(p, "lid-free-paper", "lid", FP, (0, 1.75, 8.85), *free)
    under(p, "lid-free-paper-b", "lid", (F_,), 1.76, *free)
    limb(p, "lid-rim-free", "lid", "shell", (0, 1.8, 8.9), *free, views=FP)
    line(p, "lid-free-touch", "lid", "shell2", (0, 1.85, 8.95), (.9395, .022, -.52, .013), (.9395, .02, -.36, .011), (.9395, .016, -.12, .0065), (.9395, .013, .06, .002), views=FP)
    limb(p, "lid-near-touch", "lid", "shell2", (8.7, 1.65, 8.65), (.012, .058, -.5312, .05, .0025, 2.5), (.12, .046, -.5315, .039, .003, 2.5), (.3, .036, -.5315, .028, .003, 2.5), (.52, .028, -.5315, .02, .003, 2.5), (.74, .021, -.5315, .011, .003, 2.5), (.87, .018, -.5312, .003, .002, 2.5), role="texture")
    limb(p, "lid-near-core", "lid", "shell3", (8.75, 1.64, 8.64), (.01, .043, -.5335, .034, .002, 2.5), (.05, .034, -.534, .025, .0022, 2.5), (.1, .026, -.534, .015, .0022, 2.5), (.17, .02, -.5335, .004, .0015, 2.5), views=EP, role="texture")
    limb(p, "lid-back-touch", "lid", "shell2", (8.55, .9, 8.1), (.03, .151, -.16, .0025, .34, 2.5), (.15, .1512, -.275, .0032, .225, 2.5), (.35, .1512, -.385, .0032, .12, 2.5), (.6, .1512, -.455, .0032, .05, 2.5), (.82, .151, -.492, .002, .012, 2.5), role="texture")
    limb(p, "lid-label", "lid", "label", 8.8, (.5, .0735, -.5345, .0215, .0018, 8), (.565, .0725, -.5345, .0228, .002, 8), (.63, .0735, -.5345, .0215, .0018, 8), views=(E_,))
    line(p, "lid-label-line", "lid", "gt", 8.85, (.518, .074, -.537, .0014), (.565, .071, -.537, .0014), (.612, .0745, -.537, .0014), views=(E_,), role="detail")
    line(p, "lid-profile", "lid", "alu", 8.72, (.05, .012, -.5325, .003), (.46, .0125, -.5328, .0038), (.7, .012, -.5325, .003), views=(E_,))
    line(p, "lid-scratch-high", "lid", "scratch", 8.74, (.67, .098, -.531, .002), (.76, .118, -.5312, .0035), (.86, .111, -.531, .0018), views=(E_,))
    line(p, "lid-scratch-low", "lid", "scratch", 8.74, (.14, .108, -.531, .0018), (.24, .122, -.5312, .0033), (.33, .117, -.531, .002), views=(E_,))
    limb(p, "bare-corner", "lid", "chip", (8.78, 1.62, 8.97), (.893, .1455, -.5312, .003, .0025, 2.5), (.915, .1335, -.5318, .015, .003, 2.5), (.9365, .1275, -.532, .0215, .0032, 2.5), role="texture")
    limb(p, "bare-corner-top", "lid", "chip", 8.97, (.896, .1512, -.5265, .002, .003, 2.5), (.917, .1514, -.5205, .0022, .0105, 2.5), (.9365, .1512, -.513, .002, .0195, 2.5), views=(P_,), role="texture")
    for name, w, ink, views in (("near", -.3, "new", ALL), ("far", .3, "zinc", FP)):
        limb(p, f"catch-front-{name}", "lid", ink, (8.3, 1.9, 9), (.9385, .0148, w, .0132, .049, 7), (.947, .0148, w, .0132, .051, 7), views=views)
    for name, w, views in (("near", -.5338, EP), ("far", .5338, FP)):
        limb(p, f"catch-end-{name}", "lid", "zinc", (8.9, 1.72, 8.7), (.72, .0148, w, .0132, .0034, 7), (.77, .0152, w, .0138, .0036, 7), (.82, .0148, w, .0132, .0034, 7), views=views)
        dot(p, f"lid-ball-hinge-{name}", "lid", "zinc", (8.95, 1.5, 7.7), (.013, .137, w * .974), .0185, views=EP if name == "near" else (P_,))
    dot(p, "lid-ball-free-far", "lid", "zinc", (8.45, 1.95, 8.98), (.927, .137, .5195), .0185, views=FP)

    limb(p, "tray-floor", "case", "shell", 1, (-.469, .017, 0, .005, .528, 9), (-.15, .017, .001, .0052, .5315, 9), (.18, .017, -.001, .005, .5285, 9), (.469, .017, 0, .0052, .5305, 9), views=(P_,))
    along(p, "floor-touch", "case", "shell2", 1.2, (-.225, .0235, -.17, .004, .002, 2.5), (-.23, .024, -.04, .036, .0025, 2.5), (-.222, .024, .12, .045, .0025, 2.5), (-.226, .024, .3, .049, .0025, 2.5), (-.255, .024, .43, .073, .0025, 2.5), (-.29, .0235, .51, .105, .002, 2.5), views=(P_,), role="texture")
    along(p, "plinth", "case", "foam", 0, (.145, .042, -.48, .312, .02, 9), (.145, .042, .48, .312, .02, 9), views=())
    for name, z in (("near", -.4985), ("far", .4985)):
        limb(p, f"foam-end-{name}", "case", "foam", 1.5, (-.178, .077, z, .0545, .0165, 8), (.12, .0772, z, .0552, .0175, 8), (.456, .077, z, .0545, .0165, 8), views=(P_,), role="texture")
    line(p, "foam-end-touch", "case", "foam2", 1.6, (.06, .13, -.5, .003), (.24, .131, -.502, .008), (.42, .13, -.503, .0095), (.452, .13, -.503, .006), views=(P_,))
    near = [(-.469, .077, -.524, .065, .0062, 9), (-.2, .0764, -.5244, .0656, .0064, 9), (.15, .0774, -.5236, .0648, .0062, 9), (.469, .077, -.524, .065, .0062, 9)]
    limb(p, "tray-near", "case", "shell", (7, 0, 5), *near, views=(E_,))
    limb(p, "tray-near", "case", "shell", (7, 0, 5), *near, views=(P_,), solid=False, role="texture")
    limb(p, "tray-far", "case", "shell", 5, (-.469, .077, .524, .065, .0062, 9), (0, .0772, .5244, .0652, .0064, 9), (.469, .077, .524, .065, .0062, 9), views=(P_,), role="texture")
    ahead = [(.464, .077, -.5295, .006, .065, 9), (.4644, .0775, -.2, .0062, .0647, 9), (.4637, .0764, .22, .006, .0656, 9), (.464, .077, .5295, .006, .065, 9)]
    along(p, "tray-front", "case", "shell", 7, *ahead, views=(F_,))
    along(p, "tray-front", "case", "shell", 5, *ahead, views=(P_,), solid=False, role="texture")
    along(p, "tray-rear", "case", "shell", 5, (-.464, .077, -.5295, .006, .065, 9), (-.4637, .0772, .05, .0062, .0652, 9), (-.464, .077, .5295, .006, .065, 9), views=(P_,), role="texture")
    limb(p, "tray-near-touch", "case", "shell2", (7.2, 0, 5.1), (-.35, .017, -.5312, .003, .002, 2.5), (-.14, .0245, -.5315, .0105, .003, 2.5), (.1, .0345, -.5315, .0205, .003, 2.5), (.29, .05, -.5315, .036, .003, 2.5), (.41, .0635, -.5315, .049, .003, 2.5), (.464, .069, -.5312, .054, .0025, 2.5), views=EP, role="texture")
    limb(p, "tray-near-core", "case", "shell3", (7.25, 0, 5.1), (.29, .0165, -.5335, .003, .0018, 2.5), (.38, .0235, -.534, .01, .0022, 2.5), (.44, .036, -.534, .0225, .0022, 2.5), (.463, .044, -.5335, .03, .0018, 2.5), views=EP, role="texture")
    along(p, "tray-front-touch", "case", "shell2", (0, 7.2, 5.1), (.4708, .017, -.31, .002, .003, 2.5), (.4712, .024, -.1, .0025, .01, 2.5), (.4712, .033, .13, .0025, .019, 2.5), (.4712, .049, .33, .0025, .035, 2.5), (.4712, .064, .47, .0025, .0495, 2.5), (.4708, .07, .5245, .002, .055, 2.5), views=FP, role="texture")
    along(p, "tray-front-core", "case", "shell3", (0, 7.25, 5.1), (.473, .0165, .35, .0015, .003, 2.5), (.4735, .025, .44, .002, .0115, 2.5), (.4735, .038, .505, .002, .0245, 2.5), (.473, .044, .5245, .0015, .03, 2.5), views=FP, role="texture")
    along(p, "tray-front-profile", "case", "alu", (0, 7.3, 5.2), (.4705, .1355, -.51, .0025, .003, 3), (.471, .136, -.1, .003, .0042, 3), (.4705, .1355, .24, .0025, .003, 3), views=(F_,), role="texture")
    limb(p, "tray-near-profile", "case", "alu", 7.3, (-.455, .1355, -.531, .003, .0025, 3), (-.12, .136, -.5315, .0042, .003, 3), (.2, .1355, -.531, .003, .0025, 3), views=(E_,), role="texture")
    line(p, "tray-near-scratch", "case", "scratch", 7.35, (-.4, .044, -.5312, .0018), (-.32, .064, -.5315, .0034), (-.2, .062, -.5312, .002), views=(E_,))
    line(p, "tray-front-scratch", "case", "scratch", 7.35, (.4712, .044, -.26, .0018), (.4714, .054, -.18, .0032), (.4712, .051, -.09, .0018), views=(F_,))
    limb(p, "sticker-ghost", "case", "label", 7.4, (-.3, .106, -.5325, .0205, .0018, 7), (-.24, .1055, -.5328, .0215, .002, 7), (-.18, .106, -.5325, .0205, .0018, 7), views=(E_,), role="texture")
    limb(p, "sticker-rest", "case", "scrap", 7.45, (-.299, .115, -.535, .0115, .0012, 4), (-.275, .1185, -.535, .008, .0014, 4), (-.257, .1225, -.535, .003, .0012, 4), views=(E_,), role="texture")
    along(p, "front-tape", "case", "tape", (0, 7.4, 5.2), (.4722, .085, -.12, .0018, .0155, 7), (.4725, .0855, .0, .002, .0165, 7), (.4722, .085, .078, .0018, .015, 7), (.472, .0895, .1, .0015, .007, 4), views=(F_,))
    along(p, "front-tape-touch", "case", "tape2", (0, 7.45, 5.2), (.4745, .0735, -.05, .001, .0025, 2.5), (.4748, .076, .03, .0012, .0052, 2.5), (.4745, .078, .078, .001, .0075, 2.5), views=(F_,), role="texture")
    along(p, "front-dent-drop", "case", "shell3", (0, 7.4, 5.1), (.4742, .02, .165, .0015, .003, 2.5), (.4748, .0235, .2, .002, .009, 2.5), (.4742, .0205, .236, .0015, .003, 2.5), views=(F_,), role="texture")
    line(p, "front-dent", "case", "gl", (0, 7.45, 5.1), (.4755, .043, .15, .0015), (.4755, .035, .2, .0015), (.4755, .0445, .248, .0015), views=(F_,), role="detail")
    for name, z, views in (("near", -.5338, EP), ("far", .5338, (P_,))):
        limb(p, f"handle-{name}", "case", "zinc", (7.5, 0, 5.3), (-.08, .082, z, .0495, .0034, 7), (0, .0815, z, .0508, .0036, 7), (.08, .082, z, .0495, .0034, 7), views=views)
        limb(p, f"latch-end-{name}", "case", "zinc", (7.5, 0, 5.3), (.25, .102, z, .0395, .0034, 7), (.3, .1025, z, .0405, .0036, 7), (.35, .102, z, .0395, .0034, 7), views=views)
    limb(p, "handle-recess", "case", "zinc2", 7.55, (-.061, .078, -.537, .026, .0015, 4), (.005, .0775, -.5375, .0325, .002, 4), (.063, .08, -.537, .029, .0015, 4), views=(E_,), role="texture")
    line(p, "handle-bar", "case", "new", 7.6, (-.05, .087, -.5385, .0062), (.0, .0885, -.539, .0072), (.05, .087, -.5385, .0062), views=(E_,))
    limb(p, "latch-end-wing", "case", "zinc2", 7.55, (.275, .105, -.537, .007, .0015, 3), (.3, .1035, -.5375, .0205, .002, 3), (.325, .105, -.537, .0065, .0015, 3), views=(E_,), role="texture")
    for name, z, ink in (("near", -.3, "new"), ("far", .3, "zinc")):
        along(p, f"latch-front-{name}", "case", ink, (0, 7.5, 5.3), (.4735, .102, z - .05, .0034, .0395, 7), (.4736, .1025, z, .0036, .0405, 7), (.4735, .102, z + .05, .0034, .0395, 7), views=FP)
        along(p, f"latch-front-wing-{name}", "case", "zinc2", (0, 7.6, 5.3), (.4768, .105, z - .024, .0012, .007, 3), (.477, .1035, z, .0014, .02, 3), (.4768, .105, z + .025, .0012, .0065, 3), views=(F_,), role="texture")
    along(p, "latch-rust", "case", "rust", (0, 7.55, 5.35), (.4766, .072, .253, .001, .008, 2.5), (.477, .0755, .295, .0014, .0125, 2.5), (.477, .083, .33, .0014, .021, 2.5), (.4766, .09, .348, .001, .027, 2.5), views=(F_,), role="texture")
    along(p, "latch-rust-run", "case", "rust", (0, 7.35, 5.1), (.4728, .054, .318, .001, .009, 2.5), (.473, .047, .33, .0014, .0165, 2.5), (.4728, .053, .343, .001, .01, 2.5), views=(F_,), role="texture")
    for name, x, z, views in (("rear-near", -.459, -.519, (E_,)), ("front-near", .459, -.519, EF), ("front-far", .459, .519, (F_,)), ("rear-far", -.459, .519, ())):
        dot(p, f"tray-ball-{name}", "case", "zinc", (7.8, 7.8, 0), (x, .0235, z), .0187, views=views)
    for name, x, z, views in (("rear-near", -.38, -.44, (E_,)), ("front-near", .38, -.44, EF), ("front-far", .38, .44, (F_,)), ("rear-far", -.38, .44, ())):
        limb(p, f"foot-{name}", "case", "foot", (6, 6, 0), (x - .02, .0065, z, .0063, .012, 3), (x, .0068, z, .0066, .02, 3), (x + .02, .0065, z, .0063, .012, 3), views=views, role="texture")
    for name, z in (("near", -.3), ("far", .3)):
        line(p, f"hinge-{name}", "case", "zinc", 5.5, (-.468, .142, z - .06, .0085), (-.468, .142, z + .06, .0085), views=(P_,))

    limb(p, "psu", "psu", "psu", 2.5, (-.44, .066, -.341, .0435, .157, 8), (-.33, .0665, -.34, .0442, .16, 8), (-.22, .066, -.3405, .0435, .158, 8), views=(P_,))
    along(p, "psu-touch", "psu", "psu2", 2.6, (-.325, .1105, -.494, .095, .002, 2.5), (-.29, .111, -.455, .064, .003, 2.5), (-.258, .111, -.38, .033, .003, 2.5), (-.241, .111, -.29, .0175, .003, 2.5), (-.232, .1105, -.2, .006, .002, 2.5), views=(P_,), role="texture")
    along(p, "psu-face", "psu", "face", 2.7, (-.33, .066, -.187, .1095, .0425, 8), (-.33, .066, -.177, .1095, .0425, 8), views=(P_,), role="texture")
    for i, (x, a, b) in enumerate(((-.408, -.46, -.31), (-.377, -.452, -.292), (-.346, -.448, -.3), (-.315, -.43, -.306))):
        line(p, f"psu-vent-{i + 1}", "psu", "vent", 2.8, (x, .1125, a, .0032), (x + .002, .1128, (a + b) / 2, .005), (x, .1125, b, .0032), views=(P_,))
    line(p, "link-coil", "case", "cable", 2, *loop(-.332, .0345, .1, .0118, (.085, .088, .083, .087, .084, .088, .083, .086), 10), views=(P_,))
    line(p, "link-coil-core", "case", "cable2", 2.1, (-.375, .042, .03, .002), (-.325, .044, .014, .006), (-.272, .044, .038, .0068), (-.248, .043, .095, .003), views=(P_,))
    line(p, "mains-coil", "case", "cable", 2, *loop(-.332, .0325, .335, .0102, (.07, .067, .071, .068, .072, .068, .07, .066), 40), views=(P_,))
    line(p, "link-run", "case", "cable", 2.2, (-.24, .03, -.178, .0075), (-.226, .031, .04, .0078), (-.216, .03, .25, .0075), (-.2, .034, .385, .0078), (-.176, .1, .4, .0075), views=(P_,))
    along(p, "mains-plug", "case", "cable2", 2.3, (-.4, .04, .43, .017, .015, 4), (-.4, .04, .455, .0215, .0185, 4), (-.4, .04, .48, .018, .016, 4), views=(P_,), role="texture")

    wedge(p, "desk", "desk", [(-.17, .062), (.449, .062), (.449, .125), (.4, .127), (.4, .137), (.12, .1815), (-.17, .227)], -.45, .45)
    flat(p, F_, "desk", "desk", 3.5, [(-.45, .131, K), (-.1, .1305), (.45, .131, K), (.4505, .18), (.4495, .2265, K), (.1, .2285), (-.2, .2262), (-.45, .2275, K)], under=2)
    flat(p, P_, "desk", "desk", 3, [(-.169, -.45, K), (.12, -.4515), (.402, -.45, K), (.4035, -.1), (.4015, .45, K), (.1, .4485), (-.1695, .45, K), (-.1715, .05)], under=2)
    for name, side in (("near", -1), ("far", 1)):
        a, b = sorted((side * .4795, side * .4505))
        wedge(p, f"cheek-{name}", "cheek", [(-.177, .062), (.456, .062), (.457, .1415), (.4, .1492), (.12, .1965), (-.177, .2405)], a, b)
        flat(p, F_, f"cheek-{name}", "cheek", 4, [(a, .13, K), (b, .13, K), (b + .0005, .19), (b, .2395, K), ((a + b) / 2, .241), (a, .2395, K), (a - .0005, .18)])
        flat(p, P_, f"cheek-{name}", "cheek", 3.6, [(-.177, a, K), (.14, a - .001), (.457, a, K), (.458, (a + b) / 2), (.457, b, K), (.1, b + .0008), (-.177, b, K)])
        line(p, f"cheek-touch-{name}", "console", "cheek2", 4.1, (.08, .2045, side * .467, .002), (.24, .1775, side * .468, .0075), (.38, .1535, side * .4685, .0095), (.448, .143, side * .468, .006), views=(P_,))
    flat(p, E_, "cheek-near", "cheek", 3, [(-.177, .131, K), (.44, .131, K), (.4, .1492), (.12, .1965), (-.177, .2405, K), (-.179, .18)])
    flat(p, E_, "cheek-shade", "cheek2", 3.1, [(-.05, .134, K), (.36, .134, K), (.3, .16), (.19, .178), (.13, .176), (.04, .156)], role="texture")
    flat(p, E_, "desk", "desk", 2, [(-.17, .137, K), (.4, .134, K), (.12, .18), (-.17, .226, K)], role="texture")
    wedge(p, "cheek-shade", "cheek2", [(-.03, .1445), (.36, .1445), (.3, .16), (.19, .178), (.13, .176), (.04, .16)], -.4835, -.479)
    p.solids[-1]["role"] = "texture"
    slope(p, "master-tint", "desk3", (0, 3.6, 3.1), (.012, .0008, .36, .0016, .083, 7), (.2, .001, .361, .0018, .086, 7), (.4, .0008, .36, .0016, .084, 7))
    slope(p, "desk-touch", "desk2", (0, 3.7, 3.2), (.29, .001, -.435, .0015, .008, 2.5), (.35, .002, -.36, .002, .085, 2.5), (.405, .002, -.17, .0022, .275, 2.5), (.45, .002, -.02, .0022, .426, 3), (.51, .002, -.002, .0022, .444, 4), (.548, .0015, 0, .0018, .446, 5))
    for name, z, half in (("few", -.418, .024), ("many", -.17, .05)):
        slope(p, f"worn-track-{name}", "track", (0, 3.75, 3.3), (.424, .0035, z + half * .2, .0008, half * .12, 2.5), (.45, .004, z, .0014, half * .8, 2.5), (.485, .004, z + .003, .0014, half, 2.5), (.525, .004, z - .002, .0014, half * .6, 2.5), (.54, .0035, z - half * .2, .0008, half * .1, 2.5), views=(P_,))
    for i, z in enumerate((-.21, .03, .27)):
        line(p, f"channel-line-{i + 1}", "console", "gd", 3.8, (*on(.012, .0035), z, .0014), (*on(.21, .0035), z + .002, .0014), (*on(.405, .0045), z, .0014), views=(P_,), role="detail")
    slope(p, "meters", "meter", (0, 3.9, 3.9), (.012, .004, .315, .002, .034, 5), (.044, .004, .315, .002, .037, 5), views=(P_,))
    knobs(p, "gain-knobs", "red", .032, .0095, -.435, .03, 24)
    knobs(p, "treble-knobs", "blue", .088, .0092, -.435, .03, 24)
    knobs(p, "middle-knobs", "blue", .138, .0092, -.434, .03, 24)
    knobs(p, "bass-knobs", "green", .194, .0092, -.436, .03, 24)
    knobs(p, "send-knobs", "ochre", .25, .0095, -.435, .03, 24)
    knobs(p, "pan-knobs-low", "grey", .312, .0098, -.435, .03, 18)
    knobs(p, "pan-knobs-high", "grey", .312, .0098, .135, .03, 5)
    dot(p, "bare-shaft", "console", "zinc", (0, 4.3, 4.3), (*on(.312, .004), .105), .0055, views=(P_,))
    knobs(p, "group-knobs", "grey", .1, .011, .292, .034, 5)
    knobs(p, "monitor-knobs", "grey", .165, .011, .292, .034, 5)
    knobs(p, "phones-knobs", "red", .27, .0165, .322, .076, 2)
    comb(p, "gain-knobs", "red", .2235, .0094, -.435, .03, 24)
    comb(p, "treble-knobs", "blue", .203, .009, -.435, .03, 24)
    comb(p, "send-knobs", "ochre", .1845, .009, -.435, .03, 24)
    comb(p, "monitor-knobs", "grey", .206, .0115, .292, .034, 5)
    rest = {1: .462, 2: .47, 3: .453, 4: .489, 5: .474, 6: .502, 8: .468, 9: .45, 10: .461, 11: .48, 12: .466, 13: .534, 14: .492, 16: .535, 17: .458, 18: .484, 19: .533, 20: .535, 21: .477, 22: .468, 23: .534, 24: .535}
    group = {1: (.468, .285), 2: (.471, .313), 3: (.483, .341), 4: (.534, .369)}
    for i, at in rest.items(): cap(p, f"fader-{i}", "black", at, -.465 + .03 * i, .0125, .0078, .013)
    for i, (at, z) in group.items(): cap(p, f"group-fader-{i}", "black", at, z, .0125, .0078, .013)
    cap(p, "fader-white", "white", .535, -.015, .0125, .0082, .013)
    dot(p, "fader-stem", "console", "zinc", (0, 4.6, 4.6), (*on(.535, .005), -.255), .0058, views=FP)
    spots = [(at, -.465 + .03 * i) for i, at in rest.items()] + list(group.values())
    touches(p, P_, "faders", "console", "black", 4.4, [tile(on(at)[0], z, .0125, .0078) for at, z in spots])
    touches(p, F_, "faders", "console", "black", 4.4, [tile(z, on(at, .007)[1], .0078, .0066) for at, z in spots])
    flat(p, P_, "fader-white", "white", 4.5, tile(on(.535)[0], -.015, .0125, .0082), under=1)
    flat(p, F_, "fader-white", "white", 4.5, tile(-.015, on(.535, .008)[1], .0082, .0068), role="texture", under=1)
    for i, z in enumerate((.397, .425)):
        cap(p, f"master-fader-{i + 1}", "red", .535, z, .014, .0095, .015, bone="master-faders")
        flat(p, P_, f"master-fader-{i + 1}", "red", 4.6, tile(on(.535)[0], z, .014, .0095), role="texture", under=1, bone="master-faders")
        flat(p, F_, f"master-fader-{i + 1}", "red", 4.6, tile(z, on(.535, .009)[1], .0095, .0078), role="texture", under=1, bone="master-faders")
    slope(p, "scribble-strip", "tape", (0, 3.9, 3.9), (.553, .003, -.15, .0016, .2955, 8), (.564, .003, -.152, .0018, .294, 8), (.576, .003, -.157, .0016, .288, 8), views=(P_,))
    for i, (z, w) in enumerate(((-.41, .03), (-.3, .022), (-.2, .034), (-.07, .026), (.04, .02))):
        line(p, f"scribble-{i + 1}", "console", "gt", 4, (*on(.569, .005), z - w, .0014), (*on(.561, .005), z, .0014), (*on(.567, .005), z + w, .0014), views=(P_,), role="detail")
    along(p, "armrest", "console", "arm", 3.7, (.426, .1335, -.449, .0215, .0085, 5), (.4265, .134, -.1, .0232, .0092, 5), (.4255, .1335, .2, .0222, .0088, 5), (.426, .1335, .449, .0215, .0085, 5), views=(P_,))
    along(p, "armrest-touch", "console", "arm2", 3.8, (.434, .1415, -.444, .012, .002, 2.5), (.4365, .142, -.3, .0095, .0025, 2.5), (.439, .142, -.14, .0065, .0025, 2.5), (.441, .1415, .0, .002, .002, 2.5), views=(P_,), role="texture")
    along(p, "armrest-worn", "console", "worn", 3.85, (.424, .1425, -.02, .004, .001, 2.5), (.4245, .143, .07, .0125, .0014, 2.5), (.4255, .143, .15, .011, .0014, 2.5), (.425, .1425, .205, .003, .001, 2.5), views=(P_,), role="texture")
    s.ground(E_, "ground", ROOT, [(-.56, 0.0), (-.1, .006), (.46, 0.0), (.67, -.008), (.38, -.026), (-.2, -.03), (-.5, -.016)])
    s.ground(F_, "ground", ROOT, [(-.6, 0.0), (-.1, .006), (.53, 0.0), (.74, -.008), (.42, -.026), (-.2, -.03), (-.54, -.016)])
    s.ground(P_, "ground", ROOT, [(.482, .3), (.49, -.1), (.482, -.5), (.44, -.541), (.1, -.538), (-.3, -.545), (-.05, -.575), (.3, -.6), (.55, -.585), (.585, -.42), (.56, -.05), (.525, .22)])


def s100(p):
    s = p.s
    back = [(.002, .1365, 0, .013, .527, 8), (.34, .1358, .002, .0138, .5315, 8), (.7, .1368, -.002, .0128, .5275, 8), (.9385, .1365, 0, .013, .53, 8)]
    under(p, "lid-back-paper", "lid", (P_,), 7.9, *back)
    limb(p, "lid-back", "lid", "shell", (8, 1, 8), *back)
    bed = [(.024, .11, 0, .0165, .505, 7), (.4, .1095, .002, .0172, .508, 7), (.916, .11, 0, .0165, .505, 7)]
    under(p, "foam-paper", "lid", (F_,), 1.1, *bed)
    limb(p, "lid-foam", "lid", "foam", (7.8, 1.2, 7.8), *bed, role="texture")
    limb(p, "lid-foam-touch", "lid", "foam2", (7.7, 1.3, 7.85), (.04, .0925, .05, .005, .43, 2.5), (.12, .0915, .1, .0062, .37, 2.5), (.17, .0915, .21, .0062, .25, 2.5), (.21, .0915, .32, .0062, .13, 2.5), (.25, .0925, .4, .004, .03, 2.5), (.265, .0925, .41, .002, .004, 2.5), role="texture")
    limb(p, "pocket", "lid", "tape", (7.7, 1.4, 7.86), (.59, .0915, -.05, .005, .15, 7), (.7, .0905, -.055, .0058, .158, 7), (.81, .0915, -.047, .005, .149, 7), views=FP, role="texture")
    near = [(.001, .075, -.5185, .0742, .0112, 8), (.33, .0762, -.519, .0752, .0116, 8), (.68, .074, -.518, .0738, .0112, 8), (.939, .075, -.5185, .0745, .0114, 8)]
    under(p, "lid-near-paper", "lid", (E_,), 8.5, *near)
    limb(p, "lid-side-near", "lid", "shell", 8.6, *near, views=(E_,))
    limb(p, "lid-side-near", "lid", "shell", (0, 1.7, 8.6), *near, views=FP, solid=False, role="texture")
    limb(p, "lid-side-far", "lid", "shell", (0, 1.7, 8.6), (.001, .075, .5185, .0742, .0112, 8), (.42, .074, .519, .0735, .0116, 8), (.939, .075, .5185, .0745, .0114, 8), views=FP, role="texture")
    limb(p, "lid-rim-hinge", "lid", "shell", (0, 1.6, 7.95), (.001, .075, 0, .0745, .527, 8), (.022, .075, 0, .0745, .528, 8), views=FP, role="texture")
    free = [(.917, .075, 0, .0742, .528, 8), (.928, .0755, .001, .075, .531, 8), (.939, .075, 0, .0742, .5285, 8)]
    under(p, "lid-free-paper", "lid", FP, (0, 1.75, 8.85), *free)
    limb(p, "lid-rim-free", "lid", "shell", (0, 1.8, 8.9), *free, views=FP)
    limb(p, "lid-near-touch", "lid", "shell2", (8.7, 1.65, 8.65), (.012, .05, -.531, .038, .004, 2.5), (.1, .054, -.5325, .045, .0062, 2.5), (.24, .05, -.5325, .04, .0062, 2.5), (.42, .032, -.5325, .021, .0062, 2.5), (.58, .021, -.531, .004, .004, 2.5), role="texture")
    limb(p, "lid-back-touch", "lid", "shell2", (8.55, .9, 8.1), (.03, .1515, -.24, .004, .24, 2.5), (.2, .1525, -.31, .0055, .185, 2.5), (.45, .1525, -.36, .0055, .14, 2.5), (.7, .1525, -.42, .005, .08, 2.5), (.88, .1515, -.485, .003, .012, 2.5), role="texture")
    limb(p, "lid-label", "lid", "label", 8.8, (.49, .078, -.5345, .024, .003, 6), (.57, .0765, -.535, .0262, .0035, 6), (.65, .078, -.5345, .024, .003, 6), views=(E_,), role="texture")
    limb(p, "bare-corner", "lid", "chip", (8.78, 1.62, 8.97), (.868, .144, -.531, .005, .004, 2.5), (.9, .131, -.5325, .018, .005, 2.5), (.935, .121, -.5325, .028, .005, 2.5), role="texture")

    limb(p, "tray-floor", "case", "shell", 1, (-.469, .011, 0, .011, .527, 8), (-.1, .011, .002, .011, .5315, 8), (.469, .011, 0, .011, .5285, 8), views=(P_,))
    along(p, "floor-touch", "case", "shell2", 1.2, (-.22, .025, -.16, .006, .004, 2.5), (-.226, .026, .02, .044, .005, 2.5), (-.222, .026, .25, .05, .005, 2.5), (-.27, .025, .49, .1, .004, 2.5), views=(P_,), role="texture")
    along(p, "plinth", "case", "foam", 0, (.14, .042, -.48, .3, .021, 8), (.14, .042, .48, .3, .021, 8), views=())
    for name, z in (("near", -.4955), ("far", .4955)):
        limb(p, f"foam-end-{name}", "case", "foam", 1.5, (-.176, .077, z, .0545, .015, 6), (.14, .0778, z, .056, .0165, 6), (.45, .077, z, .0545, .015, 6), views=(P_,), role="texture")
    near = [(-.469, .071, -.5185, .0705, .0112, 8), (-.16, .0702, -.519, .0702, .0116, 8), (.2, .0718, -.518, .07, .0112, 8), (.469, .071, -.5185, .0705, .0114, 8)]
    limb(p, "tray-near", "case", "shell", 7, *near, views=(E_,))
    limb(p, "tray-near", "case", "shell", 5, *near, views=(P_,), solid=False, role="texture")
    limb(p, "tray-far", "case", "shell", 5, (-.469, .071, .5185, .0705, .0112, 8), (.05, .0713, .519, .0705, .0116, 8), (.469, .071, .5185, .0705, .0114, 8), views=(P_,), role="texture")
    ahead = [(.4585, .071, -.5285, .0112, .0705, 8), (.459, .0718, -.15, .0114, .07, 8), (.4582, .0703, .26, .0112, .0702, 8), (.4585, .071, .5285, .0112, .0705, 8)]
    along(p, "tray-front", "case", "shell", 7, *ahead, views=(F_,))
    along(p, "tray-front", "case", "shell", 5, *ahead, views=(P_,), solid=False, role="texture")
    along(p, "tray-rear", "case", "shell", 5, (-.4585, .071, -.5285, .0112, .0705, 8), (-.458, .0713, .06, .0114, .0705, 8), (-.4585, .071, .5285, .0112, .0705, 8), views=(P_,), role="texture")
    limb(p, "tray-near-touch", "case", "shell2", 7.2, (-.36, .011, -.531, .003, .003, 2.5), (-.18, .024, -.5325, .018, .0055, 2.5), (.06, .036, -.5325, .031, .0055, 2.5), (.3, .035, -.5325, .029, .0055, 2.5), (.462, .023, -.531, .013, .004, 2.5), views=(E_,), role="texture")
    along(p, "tray-front-touch", "case", "shell2", 7.2, (.471, .009, -.24, .004, .004, 2.5), (.4725, .018, .02, .0055, .014, 2.5), (.4725, .034, .28, .0055, .03, 2.5), (.4725, .053, .45, .0055, .048, 2.5), (.471, .06, .522, .004, .053, 2.5), views=(F_,), role="texture")
    along(p, "tray-front-core", "case", "shell3", 7.25, (.477, .008, .33, .003, .004, 2.5), (.478, .02, .44, .0035, .015, 2.5), (.477, .034, .52, .003, .028, 2.5), views=(F_,), role="texture")
    along(p, "front-tape", "case", "tape", 7.4, (.473, .085, -.125, .003, .017, 6), (.4735, .0865, .02, .0035, .0185, 6), (.473, .086, .1, .003, .013, 4), views=(F_,), role="texture")
    limb(p, "handle", "case", "zinc", 7.5, (-.08, .082, -.533, .046, .0042, 6), (.0, .0812, -.533, .049, .0045, 6), (.08, .082, -.533, .046, .0042, 6), views=(E_,), role="texture")
    limb(p, "handle-recess", "case", "zinc2", 7.55, (-.056, .073, -.5375, .021, .0025, 3), (.006, .0725, -.538, .029, .003, 3), (.06, .075, -.5375, .024, .0025, 3), views=(E_,), role="texture")
    limb(p, "latch-end", "case", "zinc", 7.5, (.262, .102, -.533, .026, .004, 4), (.3, .1015, -.5335, .034, .0045, 4), (.34, .102, -.533, .026, .004, 4), views=(E_,), role="texture")
    for name, z, ink in (("near", -.3, "new"), ("far", .3, "rust")):
        along(p, f"latch-front-{name}", "case", ink, 7.5, (.473, .103, z - .044, .003, .026, 4), (.4738, .102, z, .0038, .036, 4), (.473, .1, z + .045, .003, .028, 4), views=(F_,), role="texture")

    limb(p, "psu", "psu", "psu", 2.5, (-.44, .066, -.341, .0435, .156, 7), (-.33, .067, -.34, .0445, .161, 7), (-.22, .066, -.3405, .0435, .157, 7), views=(P_,))
    along(p, "psu-touch", "psu", "psu2", 2.6, (-.32, .1115, -.49, .094, .004, 2.5), (-.27, .1125, -.42, .048, .005, 2.5), (-.245, .1125, -.31, .023, .005, 2.5), (-.236, .1115, -.2, .008, .004, 2.5), views=(P_,), role="texture")
    for i, x in enumerate((-.4, -.348)):
        line(p, f"psu-vent-{i + 1}", "psu", "vent", 2.8, (x, .114, -.45, .006), (x + .003, .115, -.37, .0095), (x, .114, -.29, .006), views=(P_,))
    line(p, "link-coil", "case", "cable", 2, *loop(-.332, .038, .1, .0155, (.083, .087, .081, .086, .082, .087), 15), views=(P_,))
    line(p, "mains-coil", "case", "cable", 2, *loop(-.332, .0375, .335, .015, (.069, .065, .071, .066, .07), 50), views=(P_,))
    line(p, "link-run", "case", "cable", 2.2, (-.238, .034, -.176, .0108), (-.222, .036, .1, .0116), (-.202, .06, .36, .011), views=(P_,))

    wedge(p, "desk", "desk", [(-.17, .062), (.446, .062), (.446, .131), (.4, .137), (.12, .182), (-.17, .227)], -.447, .447)
    flat(p, F_, "desk", "desk", 3.5, [(-.447, .13, K), (.447, .13, K), (.446, .2262, K), (.05, .229), (-.447, .2275, K)], under=2)
    flat(p, P_, "desk", "desk", 3, [(-.168, -.447, K), (.13, -.45), (.446, -.447, K), (.444, .446, K), (.1, .449), (-.17, .447, K), (-.172, .02)], under=2)
    flat(p, E_, "desk", "desk", 2, [(-.17, .137, K), (.4, .134, K), (.12, .18), (-.17, .226, K)], role="texture")
    for name, side in (("near", -1), ("far", 1)):
        a, b = sorted((side * .48, side * .447))
        wedge(p, f"cheek-{name}", "cheek", [(-.176, .062), (.448, .062), (.448, .143), (.4, .1505), (.12, .198), (-.176, .2405)], a, b)
        flat(p, F_, f"cheek-{name}", "cheek", 4, [(a, .13, K), (b, .13, K), (b, .2392, K), ((a + b) / 2, .2412), (a, .2392, K)], role="texture")
        flat(p, P_, f"cheek-{name}", "cheek", 3.6, [(-.176, a, K), (.15, a - .002), (.448, a, K), (.448, b, K), (.1, b + .0015), (-.176, b, K)], role="texture")
    flat(p, E_, "cheek-near", "cheek", 3, [(-.176, .13, K), (.43, .13, K), (.4, .1505), (.12, .198), (-.176, .2405, K)])
    slope(p, "master-tint", "desk3", (0, 3.6, 3.1), (.015, .0015, .358, .003, .08, 6), (.2, .002, .36, .0034, .085, 6), (.4, .0015, .357, .003, .081, 6))
    slope(p, "desk-touch", "desk2", (0, 3.7, 3.2), (.33, .002, -.42, .0025, .02, 2.5), (.4, .0035, -.2, .0036, .235, 2.5), (.46, .0035, -.01, .0036, .428, 3), (.545, .002, 0, .0028, .44, 4))
    knobs(p, "gain-knobs", "red", .045, .0165, -.42, .06, 12)
    knobs(p, "tone-knobs", "blue", .125, .0162, -.421, .06, 12)
    knobs(p, "send-knobs", "ochre", .21, .0165, -.419, .06, 12)
    knobs(p, "pan-knobs", "grey", .3, .0165, -.42, .06, 12)
    knobs(p, "group-knobs", "grey", .13, .019, .31, .05, 3)
    comb(p, "gain-knobs", "red", .22, .0162, -.42, .06, 12)
    comb(p, "send-knobs", "ochre", .186, .0155, -.42, .06, 12)
    comb(p, "group-knobs", "grey", .207, .018, .31, .05, 3)
    spots = [(.462, -.42), (.487, -.36), (.458, -.3), (.505, -.24), (.468, -.18), (.45, -.12), (.52, -.06), (.476, .06), (.515, .12), (.47, .18), (.522, .24), (.472, .305), (.5, .352)]
    touches(p, P_, "faders", "console", "black", 4.4, [tile(on(at)[0], z, .0185, .013) for at, z in spots])
    touches(p, F_, "faders", "console", "black", 4.4, [tile(z, on(at, .01)[1], .013, .009) for at, z in spots])
    for i, (at, z) in enumerate(spots): cap(p, f"fader-{i + 1}", "black", at, z, .0185, .013, .019)
    cap(p, "fader-white", "white", .52, .0, .0185, .0145, .019)
    flat(p, P_, "fader-white", "white", 4.5, tile(on(.52)[0], .0, .0185, .0145), role="texture", under=2)
    cap(p, "master-fader", "red", .535, .411, .02, .025, .021, bone="master-faders")
    flat(p, P_, "master-fader", "red", 4.6, tile(on(.535)[0], .411, .02, .025), role="texture", under=1, bone="master-faders")
    flat(p, F_, "master-fader", "red", 4.6, tile(.411, on(.535, .012)[1], .025, .0112), role="texture", under=1, bone="master-faders")
    slope(p, "scribble-strip", "tape", (0, 3.9, 3.9), (.553, .005, -.15, .0025, .292, 7), (.578, .005, -.156, .0025, .284, 7), views=(P_,))
    along(p, "armrest", "console", "arm2", 3.7, (.426, .134, -.44, .018, .0095, 4), (.4275, .1348, .0, .0205, .0105, 4), (.425, .134, .44, .0175, .0095, 4), views=(P_,), role="texture")
    s.ground(E_, "ground", ROOT, [(-.6, 0.0), (0.0, .01), (.47, 0.0), (.76, -.014), (.35, -.045), (-.3, -.05), (-.54, -.026)])
    s.ground(F_, "ground", ROOT, [(-.62, 0.0), (0.0, .01), (.54, 0.0), (.82, -.014), (.4, -.045), (-.28, -.05), (-.56, -.026)])
    s.ground(P_, "ground", ROOT, [(.476, .24), (.484, -.2), (.474, -.5), (.42, -.537), (0.0, -.534), (-.24, -.542), (.05, -.595), (.42, -.63), (.6, -.58), (.625, -.3), (.56, .08)])


def s200(p):
    s = p.s
    block = [(.002, .075, 0, .0735, .526, 6), (.3, .0762, .003, .0752, .532, 6), (.66, .0738, -.003, .0735, .5265, 6), (.9385, .075, 0, .0742, .53, 6)]
    under(p, "lid-paper", "lid", ALL, (8.5, .9, 7.9), *block)
    limb(p, "lid", "lid", "shell", (8.6, 1, 8), *block, solid=False)
    limb(p, "lid-back", "lid", "shell", 0, (.002, .134, 0, .0155, .526, 6), (.45, .1335, .002, .0165, .531, 6), (.9385, .134, 0, .0155, .5285, 6), views=())
    limb(p, "lid-rim-hinge", "lid", "shell", 0, (.002, .073, 0, .0715, .526, 6), (.032, .073, 0, .0715, .528, 6), views=())
    limb(p, "lid-rim-free", "lid", "shell", 8.7, (.907, .075, 0, .0738, .5275, 6), (.9385, .075, 0, .0742, .529, 6), views=(P_,), role="texture")
    for name, w in (("near", -.512), ("far", .512)):
        limb(p, f"lid-side-{name}", "lid", "shell", 0, (.004, .074, w, .0725, .0165, 6), (.5, .0745, w, .0735, .018, 6), (.936, .074, w, .0725, .0165, 6), views=())
    bed = [(.045, .104, 0, .018, .478, 6), (.42, .103, .003, .019, .486, 6), (.895, .104, 0, .018, .48, 6)]
    under(p, "foam-paper", "lid", (F_,), 1.1, *bed)
    limb(p, "lid-foam", "lid", "foam", (0, 1.2, 7.8), *bed, views=FP, role="texture")
    limb(p, "lid-foam-touch", "lid", "foam2", (0, 1.3, 7.85), (.07, .084, .31, .008, .12, 2.5), (.2, .082, .318, .011, .132, 2.5), (.35, .082, .342, .011, .116, 2.5), (.48, .083, .382, .009, .076, 2.5), (.56, .084, .425, .005, .03, 2.5), (.585, .084, .44, .002, .005, 2.5), views=FP, role="texture")
    limb(p, "lid-near-touch", "lid", "shell2", (8.7, .95, 8.1), (.02, .06, -.534, .05, .01, 2.5), (.18, .057, -.538, .048, .014, 2.5), (.42, .043, -.538, .034, .014, 2.5), (.68, .03, -.536, .02, .012, 2.5), (.86, .018, -.533, .004, .006, 2.5), role="texture")
    limb(p, "lid-back-touch", "lid", "shell2", (8.55, .9, 8.1), (.05, .152, .02, .008, .46, 2.5), (.16, .154, -.06, .011, .4, 2.5), (.27, .153, -.2, .01, .25, 2.5), (.36, .152, -.38, .006, .05, 2.5), role="texture", views=FP)

    limb(p, "tray-floor", "case", "shell", 1, (-.469, .013, 0, .013, .526, 6), (-.05, .013, .003, .013, .532, 6), (.469, .013, 0, .013, .5275, 6), views=(P_,))
    near = [(-.469, .071, -.512, .0702, .0165, 6), (-.1, .0698, -.5125, .0698, .018, 6), (.24, .0722, -.5115, .0698, .017, 6), (.469, .071, -.512, .0702, .0165, 6)]
    limb(p, "tray-near", "case", "shell", 7, *near, views=(E_,))
    ahead = [(.452, .071, -.527, .0165, .0702, 6), (.4525, .0722, -.1, .0175, .0698, 6), (.4515, .0698, .3, .0165, .0698, 6), (.452, .071, .527, .0165, .0702, 6)]
    along(p, "tray-front", "case", "shell", 7, *ahead, views=(F_,))
    limb(p, "tray-far", "case", "shell", 0, (-.469, .071, .512, .0702, .0165, 6), (.469, .071, .512, .0702, .0165, 6), views=())
    along(p, "tray-rear", "case", "shell", 0, (-.452, .071, -.527, .0165, .0702, 6), (-.452, .071, .527, .0165, .0702, 6), views=())
    along(p, "floor-touch", "case", "shell2", 1.2, (-.215, .031, -.12, .012, .008, 2.5), (-.27, .034, .06, .07, .01, 2.5), (-.29, .034, .28, .105, .01, 2.5), (-.31, .031, .47, .11, .008, 2.5), views=(P_,), role="texture")
    limb(p, "tray-near-touch", "case", "shell2", 7.2, (.02, .034, -.531, .006, .006, 2.5), (.14, .046, -.537, .034, .011, 2.5), (.3, .058, -.537, .049, .011, 2.5), (.44, .066, -.535, .056, .009, 2.5), (.462, .068, -.532, .05, .006, 2.5), views=(E_,), role="texture")
    along(p, "tray-front-touch", "case", "shell2", 7.2, (.473, .012, -.34, .007, .006, 2.5), (.477, .026, -.12, .011, .021, 2.5), (.477, .033, .14, .011, .028, 2.5), (.477, .045, .38, .011, .04, 2.5), (.473, .053, .518, .008, .046, 2.5), views=(F_,), role="texture")
    limb(p, "handle", "case", "zinc2", 7.4, (-.075, .084, -.53, .026, .005, 3), (0, .083, -.532, .036, .007, 3), (.078, .084, -.53, .026, .005, 3), views=(E_,), role="texture")
    for name, z, ink in (("near", -.3, "new"), ("far", .3, "rust")):
        along(p, f"latch-front-{name}", "case", ink, 7.5, (.472, .103, z - .055, .008, .025, 3), (.477, .102, z, .0115, .037, 3), (.472, .1, z + .055, .008, .026, 3), views=(F_,), role="texture")

    limb(p, "psu", "psu", "psu", 2.5, (-.436, .067, -.34, .042, .145, 5), (-.33, .069, -.338, .044, .152, 5), (-.222, .067, -.34, .042, .147, 5), views=(P_,), role="texture")
    line(p, "link-run", "case", "cable", 2.2, (-.236, .045, -.18, .017), (-.222, .05, .1, .02), (-.2, .05, .38, .017), views=(P_,))
    wedge(p, "desk", "desk", [(-.17, .026), (.434, .026), (.434, .136), (.12, .184), (-.17, .231)], -.478, .478)
    flat(p, F_, "desk", "desk", 3.5, [(-.478, .128, K), (.478, .128, K), (.476, .2295, K), (.05, .2335), (-.478, .231, K)], under=2)
    flat(p, P_, "desk", "desk", 3, [(-.168, -.478, K), (.14, -.482), (.434, -.478, K), (.431, .477, K), (.1, .481), (-.17, .478, K), (-.174, .02)], under=2)
    flat(p, E_, "desk", "desk", 3, [(-.17, .13, K), (.434, .13, K), (.12, .184), (-.17, .231, K)])
    flat(p, E_, "desk-shade", "desk2", 3.1, [(-.02, .14, K), (.36, .138, K), (.22, .158), (.08, .172), (.0, .162)], role="texture")
    wedge(p, "desk-shade", "desk2", [(-.03, .15), (.31, .15), (.22, .162), (.1, .178), (0.0, .176)], -.49, -.478)
    p.solids[-1]["role"] = "texture"
    slope(p, "desk-touch", "desk2", (0, 3.6, 3.2), (.34, .003, -.4, .006, .05, 2.5), (.43, .006, -.12, .008, .33, 2.5), (.52, .006, .0, .008, .455, 3), (.585, .003, .0, .006, .46, 4))
    line(p, "gain-row", "console", "red", (0, 4.2, 4.2), (*on(.062, .008), -.45, .005), (*on(.056, .008), -.2, .023), (*on(.066, .008), .03, .02), (*on(.06, .008), .27, .005), views=FP)
    line(p, "tone-row", "console", "blue", (0, 4.1, 4.2), (*on(.15, .008), -.445, .005), (*on(.158, .008), -.12, .023), (*on(.148, .008), .08, .021), (*on(.154, .008), .265, .005), views=(P_,))
    line(p, "send-row", "console", "ochre", (0, 4.15, 4.2), (*on(.25, .008), -.45, .005), (*on(.243, .008), -.24, .02), (*on(.254, .008), -.02, .023), (*on(.248, .008), .262, .005), views=FP)
    slope(p, "master-field", "desk3", (0, 3.7, 3.4), (.045, .004, .368, .008, .07, 4), (.16, .006, .37, .009, .08, 4), (.29, .004, .366, .008, .072, 4))
    spots = [(.45, -.4), (.49, -.285), (.44, -.17), (.505, -.055), (.462, .06), (.51, .175), (.47, .29)]
    touches(p, P_, "faders", "console", "black", 4.4, [tile(on(at)[0], z, .034, .0265) for at, z in spots])
    for i, (at, z) in enumerate(spots): cap(p, f"fader-{i + 1}", "black", at, z, .034, .0265, .026)
    touches(p, F_, "faders", "console", "black", 4.4, [tile(z, on(at, .012)[1], .0265, .013) for at, z in spots])
    cap(p, "master-fader", "red", .53, .405, .036, .036, .03, bone="master-faders")
    flat(p, P_, "master-fader", "red", 4.6, tile(on(.53)[0], .405, .036, .036), role="texture", under=1, bone="master-faders")
    flat(p, F_, "master-fader", "red", 4.6, tile(.405, on(.53, .014)[1], .036, .0155), role="texture", under=1, bone="master-faders")
    s.ground(E_, "ground", ROOT, [(-.66, 0.0), (0.0, .016), (.48, 0.0), (.9, -.03), (.3, -.095), (-.4, -.1), (-.6, -.05)])
    s.ground(F_, "ground", ROOT, [(-.65, 0.0), (0.0, .016), (.55, 0.0), (.95, -.03), (.35, -.095), (-.35, -.1), (-.6, -.05)])
    s.ground(P_, "ground", ROOT, [(.476, .15), (.482, -.3), (.46, -.535), (0.0, -.54), (-.18, -.546), (.1, -.65), (.5, -.69), (.69, -.58), (.7, -.2), (.58, .05)])


def s500(p):
    s = p.s
    slab_ = [(.003, .075, 0, .073, .52, 5), (.35, .077, .006, .0762, .533, 5), (.7, .073, -.005, .0728, .523, 5), (.938, .075, 0, .0742, .529, 5)]
    under(p, "lid-paper", "lid", ALL, (8.5, .9, 7.9), *slab_)
    limb(p, "lid", "lid", "shell", (8.6, 1, 8), *slab_, role="texture")
    bed = [(.09, .012, .0, .012, .42, 4), (.45, .008, .006, .016, .442, 4), (.86, .012, .0, .012, .425, 4)]
    under(p, "foam-paper", "lid", (F_,), 1.1, *bed)
    limb(p, "lid-foam", "lid", "foam", (0, 1.2, 0), *bed, views=(F_,), role="texture")
    limb(p, "lid-foam-touch", "lid", "foam2", (0, 1.3, 0), (.13, -.004, .06, .012, .33, 2.4), (.2, -.008, .19, .018, .205, 2.4), (.31, -.008, .295, .016, .1, 2.4), (.43, -.006, .345, .012, .045, 2.4), (.56, -.004, .37, .006, .008, 2.4), views=(F_,), role="texture")
    limb(p, "lid-near-touch", "lid", "shell2", (8.7, .95, 7.95), (.03, .072, -.53, .056, .022, 2.4), (.3, .055, -.536, .044, .032, 2.4), (.7, .034, -.53, .016, .02, 2.4), role="texture")
    limb(p, "lid-back-touch", "lid", "shell2", (8.55, .9, 7.95), (.08, .148, -.06, .018, .38, 2.4), (.34, .152, -.27, .026, .21, 2.4), (.72, .148, -.4, .016, .07, 2.4), views=(F_,), role="texture")
    tray = [(-.469, .071, 0, .0695, .522, 5), (-.1, .0715, .005, .071, .533, 5), (.2, .0705, -.004, .07, .525, 5), (.469, .071, 0, .0702, .529, 5)]
    limb(p, "case", "case", "shell", (7, 7, 1), *tray)
    limb(p, "case-near-touch", "case", "shell2", (7.2, 0, 1.1), (-.06, .024, -.524, .018, .02, 2.4), (.2, .042, -.535, .036, .03, 2.4), (.45, .058, -.524, .05, .02, 2.4), views=EP, role="texture")
    along(p, "case-front-touch", "case", "shell2", (0, 7.2, 1.1), (.466, .022, .04, .02, .017, 2.4), (.476, .042, .28, .03, .036, 2.4), (.466, .056, .51, .02, .049, 2.4), views=FP, role="texture")
    limb(p, "psu", "psu", "psu", 2.5, (-.44, .1, -.34, .06, .14, 3.5), (-.325, .1, -.335, .066, .155, 3.5), (-.21, .1, -.34, .06, .142, 3.5), views=(P_,), role="texture")
    line(p, "link-run", "case", "cable", 2.2, (-.3, .13, -.16, .03), (-.29, .132, .12, .042), (-.27, .13, .4, .03), views=(P_,))
    wedge(p, "desk", "desk", [(-.165, .09), (.436, .09), (.438, .158), (.12, .198), (-.165, .238)], -.47, .47)
    flat(p, F_, "desk", "desk", 6, [(-.47, .13), (0.0, .126), (.47, .13), (.472, .215), (.44, .236), (0.0, .24), (-.44, .236), (-.472, .215)], role="texture", under=2)
    flat(p, P_, "desk", "desk", 3, [(-.165, -.44), (-.13, -.47), (.14, -.476), (.41, -.47), (.438, -.44), (.442, 0.0), (.438, .44), (.41, .47), (.12, .474), (-.13, .47), (-.165, .44), (-.17, 0.0)], role="texture", under=2)
    flat(p, E_, "desk", "desk", 6, [(-.165, .12, K), (.438, .13, K), (.436, .158), (.12, .198), (-.165, .238, K)], role="texture", under=1)
    slope(p, "knob-field", "grey", (0, 6.2, 4.2), (.13, .006, -.4, .01, .03, 2.5), (.22, .012, -.33, .018, .1, 2.5), (.32, .016, -.22, .022, .21, 2.5), (.43, .016, -.12, .022, .31, 2.5), (.51, .012, -.09, .016, .33, 3), (.545, .008, -.09, .01, .31, 3))
    cap(p, "master-fader", "red", .47, .375, .06, .058, .055, bone="master-faders")
    flat(p, P_, "master-fader", "red", 4.6, bead(on(.47)[0], .375, .062), role="texture", bone="master-faders")
    flat(p, F_, "master-fader", "red", 6.6, tile(.375, on(.47, .024)[1], .058, .03), role="texture", bone="master-faders")
    s.ground(E_, "ground", ROOT, [(-.75, 0.0), (0.0, .025), (.55, 0.0), (1.0, -.09), (.1, -.2), (-.62, -.12)])
    s.ground(F_, "ground", ROOT, [(-.7, 0.0), (0.0, .025), (.6, 0.0), (1.05, -.09), (.15, -.2), (-.58, -.12)])
    s.ground(P_, "ground", ROOT, [(.485, .1), (.49, -.35), (.4, -.545), (-.05, -.55), (.2, -.75), (.62, -.77), (.83, -.55), (.82, -.12)])


SHEETS = [
    (50, s50,
     [("The desk lies as bare paper in its black flight case, painted wet: twenty-four channels as rows of red, blue, green, ochre and grey beads, below them the uneven line of sepia fader caps, two red master faders, a torn ochre scribble strip and the brown armrest. The laminate is a pale grey wash with neutral tint swelling low on the shadow side and a small sepia pool, the foam of the lid an ultramarine field.",
       "Das Pult liegt als leeres Papier in seinem schwarzen Flightcase, nass gemalt: vierundzwanzig Kanäle als Reihen roter, blauer, grüner, ockerfarbener und grauer Perlen, darunter die unruhige Linie der Faderkappen in Sepia, zwei rote Summenfader, ein abgerissener ockerfarbener Beschriftungsstreifen und die braune Handauflage. Das Laminat ist eine hellgraue Lavierung mit Neutraltinte, die unten auf der Schattenseite anschwillt, und einer kleinen Pfütze in Sepia, der Schaumstoff im Deckel ein Feld in Ultramarin."),
      ("Envelope 1.26 x 1.08 x 1.07 m. Knobs are painted 18 to 20 mm wide instead of 13 mm, fader caps 25 x 16 mm instead of 22 x 12 mm, case walls 12 mm instead of 10 mm, brush lines 6 to 10 mm.",
       "Hülle 1,26 x 1,08 x 1,07 m. Knöpfe sind 18 bis 20 mm breit gemalt statt 13 mm, Faderkappen 25 x 16 mm statt 22 x 12 mm, Wände des Case 12 mm statt 10 mm, Pinsellinien 6 bis 10 mm."),
      ("Ten knob rows are six, one colour per row; the channel strips are three pencil lines; mute buttons merge into the shade of the fader field; traces: new and rusty latch, bare corner, tape, dent, sticker rest, white cap, bare fader stem, bare knob shaft, rubbed tracks, polished armrest.",
       "Zehn Knopfreihen sind sechs, eine Farbe je Reihe; die Kanalzüge sind drei Bleistiftlinien; Stummschalter gehen im Schatten des Faderfelds auf; Spuren: neuer und rostiger Verschluss, nackte Ecke, Klebeband, Delle, Aufkleberrest, weiße Kappe, nackter Faderstift, nackte Knopfachse, blanke Bahnen, polierte Handauflage."),
      ("Single channel lines, fader slots, rivets, screws, cheek seam, supply switch.", "Einzelne Kanallinien, Faderschlitze, Nieten, Schrauben, Fuge der Seitenwangen, Schalter des Netzteils.")],
     [("A hollow tray and a hollow lid of soft plates with foam, a wedge between two cheeks, repeated soft knobs, a cap of its own for every fader, coiled cables and the supply in the rear compartment; every second wash is a body of its own.",
       "Eine hohle Wanne und ein hohler Deckel aus weichen Platten mit Schaumstoff, ein Keil zwischen zwei Wangen, wiederholte weiche Knöpfe, eine eigene Kappe für jeden Fader, Kabelringe und Netzteil im hinteren Fach; jede zweite Lavierung ist ein eigener Körper."),
      ("As the 1:50 drawing; second-wash bodies stand 2 to 5 mm proud so that the shut lid still clears the knobs.", "Wie die Zeichnung 1:50; die Körper der zweiten Lavierung stehen 2 bis 5 mm vor, damit der geschlossene Deckel über den Knöpfen frei bleibt."),
      ("Knob rows are repeats, only the row with the missing knob is broken in two.", "Knopfreihen sind Wiederholungen, nur die Reihe mit dem fehlenden Knopf ist zweigeteilt."),
      ("The ground wash (paint on the paper).", "Die Bodenlavierung (Farbe auf dem Papier).")]),
    (100, s100,
     [("Half the size, a bigger brush: one bead for two channels in four coloured rows, thirteen dark fader strokes at uneven heights, one white among them, one red master stroke; the case a pale frame with a swelling dark touch.",
       "Halb so groß, ein größerer Pinsel: eine Perle für zwei Kanäle in vier farbigen Reihen, dreizehn dunkle Faderstriche in unruhiger Höhe, einer davon weiß, ein roter Summenstrich; das Case ein heller Rahmen mit anschwellendem dunklem Tupfer."),
      ("Envelope 1.26 x 1.07 x 1.07 m. Beads are 33 mm wide, fader strokes 37 x 26 mm, case walls 23 mm, cables 23 to 31 mm.", "Hülle 1,26 x 1,07 x 1,07 m. Perlen sind 33 mm breit, Faderstriche 37 x 26 mm, Wände des Case 23 mm, Kabel 23 bis 31 mm."),
      ("Latches, handle and tape are single strokes without a line; both master faders are one stroke; knob rows of the master section are one row of three beads.", "Verschlüsse, Griff und Klebeband sind einzelne Striche ohne Linie; beide Summenfader sind ein Strich; die Knopfreihen der Summensektion sind eine Reihe von drei Perlen."),
      ("Feet, ball corners, hinges, scratches, stickers, dent, bare stem and shaft, scribbles, every pencil line inside the contours.", "Füße, Kugelecken, Scharniere, Kratzer, Aufkleber, Delle, nackter Stift und Achse, Beschriftung, jede Bleistiftlinie innerhalb der Konturen.")],
     [("Hollow tray and lid of thicker plates, the wedge with its cheeks, four repeated rows of soft knobs, fourteen fader caps, two rings of cable, the supply; the second touches lie on the plates as curved lenses.",
       "Hohle Wanne und hohler Deckel aus dickeren Platten, der Keil mit seinen Wangen, vier wiederholte Reihen weicher Knöpfe, vierzehn Faderkappen, zwei Kabelringe, das Netzteil; die zweiten Tupfer liegen als gewölbte Linsen auf den Platten."),
      ("As the 1:100 drawing; second-wash bodies stand 4 to 8 mm proud.", "Wie die Zeichnung 1:100; die Körper der zweiten Lavierung stehen 4 bis 8 mm vor."),
      ("The tray stands on its floor without feet.", "Die Wanne steht ohne Füße auf ihrem Boden."),
      ("The ground wash (paint on the paper).", "Die Bodenlavierung (Farbe auf dem Papier).")]),
    (200, s200,
     [("One wash per mass: lid, tray and desk. On the paper of the desk three loose strokes in red, blue and ochre stand for all knobs, seven dark touches for the faders, one red touch for the masters; one blue sweep in the foam, one dark swell on each side of the case.",
       "Eine Lavierung je Masse: Deckel, Wanne und Pult. Auf dem Papier des Pults stehen drei lose Striche in Rot, Blau und Ocker für alle Knöpfe, sieben dunkle Tupfer für die Fader, ein roter für die Summe; ein blauer Schwung im Schaumstoff, ein dunkler Schwall auf jeder Seite des Case."),
      ("Envelope 1.26 x 1.07 x 1.07 m. Knob strokes are 45 mm wide, fader touches 68 x 53 mm, case walls 34 mm, the cable 40 mm.", "Hülle 1,26 x 1,07 x 1,07 m. Knopfstriche sind 45 mm breit, Fadertupfer 68 x 53 mm, Wände des Case 34 mm, das Kabel 40 mm."),
      ("Cheeks and armrest merge into the desk, the rims of the lid into one wash; the rusty and the new latch stay as two touches.", "Wangen und Handauflage gehen im Pult auf, die Ränder des Deckels in einer Lavierung; der rostige und der neue Verschluss bleiben als zwei Tupfer."),
      ("Cable coils, pocket, tape, labels, strip, all pencil inside the contours.", "Kabelringe, Tasche, Klebeband, Etiketten, Streifen, jeder Bleistift innerhalb der Konturen.")],
     [("A hollow tray and a hollow lid of soft plates, the foam slab, the wedge of the desk with three knob strokes, seven caps and the master cap, the supply and one cable.", "Eine hohle Wanne und ein hohler Deckel aus weichen Platten, die Schaumstoffplatte, der Keil des Pults mit drei Knopfstrichen, sieben Kappen und der Summenkappe, das Netzteil und ein Kabel."),
      ("As the 1:200 drawing; second-wash bodies stand 6 to 20 mm proud.", "Wie die Zeichnung 1:200; die Körper der zweiten Lavierung stehen 6 bis 20 mm vor."),
      ("Walls are 34 mm thick instead of 10 mm; the desk stands on the tray floor without its foam plinth.", "Die Wände sind 34 mm dick statt 10 mm; das Pult steht ohne Schaumstoffsockel auf dem Wannenboden."),
      ("The ground wash (paint on the paper).", "Die Bodenlavierung (Farbe auf dem Papier).")]),
    (500, s500,
     [("The sign of the object, two millimetres on the paper: a pale grey L of tray and lid, a blue blot in the lid, the bare paper of the desk with one grey swell for all its controls and a red drop, on a blue dash.", "Das Zeichen des Gegenstands, zwei Millimeter auf dem Papier: ein hellgraues L aus Wanne und Deckel, ein blauer Fleck im Deckel, das leere Papier des Pults mit einem grauen Schwall für alle Bedienelemente und einem roten Tropfen, auf einem blauen Strich."),
      ("Envelope 1.26 x 1.07 x 1.07 m. The swell of the controls is 410 x 660 mm, the master drop 120 mm; the desk stands 10 to 20 mm higher than in the case so that it shows over the rim.", "Hülle 1,26 x 1,07 x 1,07 m. Der Schwall der Bedienelemente misst 410 x 660 mm, der Summentropfen 120 mm; das Pult steht 10 bis 20 mm höher als im Case, damit es über dem Rand sichtbar ist."),
      ("Only the tray carries the pencil; walls, floor and foam are one block; the masters keep their own drop because they move alone.", "Nur die Wanne trägt den Bleistift; Wände, Boden und Schaumstoff sind ein Block; die Summenfader behalten ihren eigenen Tropfen, weil sie sich allein bewegen."),
      ("Latches, handles, every trace of use, every pencil line but the contour of the tray.", "Verschlüsse, Griffe, jede Gebrauchsspur, jede Bleistiftlinie außer der Kontur der Wanne.")],
     [("Tray block, lid slab with its foam blot, desk wedge with one grey swell and the red master cap, supply and cable on the block, neutral touches on the shadow sides.", "Wannenblock, Deckelplatte mit ihrem Schaumstofffleck, Pultkeil mit einer grauen Wölbung und der roten Summenkappe, Netzteil und Kabel auf dem Block, neutrale Tupfer auf den Schattenseiten."),
      ("As the 1:500 drawing; the touches stand 20 to 35 mm proud.", "Wie die Zeichnung 1:500; die Tupfer stehen 20 bis 35 mm vor."),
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
