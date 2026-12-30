"""🎧 Used DJ setup in its coffin case in aquarell at 1:50, 1:100, 1:200 and 1:500: two dark discs on reserved white decks, a dark mixer between them, the laminate as pale neutral tint with a swelling dark touch, blue foam in the cable channel, the flat X of the stand as two loaded brush strokes on the lid. Every number is placed by hand."""
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.realpath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, ALL, LIMB, text, soft
from garden import Garden, orient

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🔌️appliances/used-turntable-dj-setup", "floor"
EF, EP, FP = (E_, F_), (E_, P_), (F_, P_)
LAM, FOAM, DECK, FELT, ARM, MIX, KNOB, ZINC, STAND = "case-laminate", "case-foam", "deck-alu", "felt", "tonearm-alu", "mixer-steel", "knob-plastic", "zinc-steel", "stand-steel"
INK = {"bare": (LAM, "paper", .95), "shell": (LAM, "neutral-tint-pale", .85), "shell2": (LAM, "neutral-tint", .6), "shell3": (LAM, "sepia", .5), "gl": (LAM, "graphite", .35), "alu": ("alu-profile", "paper", .95),
       "zinc": (ZINC, "ultramarine-pale", .85), "zinc2": (ZINC, "neutral-tint", .6), "foam": (FOAM, "ultramarine-pale", .85), "foam2": (FOAM, "ultramarine", .55),
       "deck": (DECK, "paper", .95), "deck2": (DECK, "neutral-tint-pale", .75), "deck3": (DECK, "shadow-blue", .65), "seat": (DECK, "sepia", .5), "gd": (DECK, "graphite", .35), "base": ("deck-rubber", "neutral-tint", .6),
       "plat": ("platter-alu", "neutral-tint-pale", .85), "polish": ("platter-alu", "paper", .95), "gp": ("platter-alu", "graphite", .35), "mat": (FELT, "neutral-tint", .65), "mat2": (FELT, "sepia", .5), "worn": (FELT, "neutral-tint-pale", .85), "print": (FELT, "alizarin", .7),
       "arm": (ARM, "shadow-blue", .85), "arm2": (ARM, "neutral-tint", .6), "mixer": (MIX, "neutral-tint-pale", .85), "mixer2": (MIX, "neutral-tint", .6), "mixer3": (MIX, "sepia", .5), "rubbed": (MIX, "paper", .9), "gm": (MIX, "graphite", .35),
       "black": (KNOB, "sepia", .5), "red": (KNOB, "alizarin", .7), "blue": (KNOB, "ultramarine", .7), "pale": (KNOB, "yellow-ochre-pale", .95), "cap": (KNOB, "paper", .95),
       "cup": ("phones-plastic", "neutral-tint", .65), "cup2": ("phones-plastic", "sepia", .5), "gleam": ("phones-plastic", "paper", .95), "pad": ("leatherette", "sepia", .5), "band": ("leatherette", "neutral-tint", .65), "cable": ("cable-pvc", "neutral-tint", .6),
       "stand": (STAND, "neutral-tint", .65), "stand2": (STAND, "sepia", .5), "light": (STAND, "paper", .95), "rubber": ("rubber", "sepia", .5),
       "tape": ("gaffer-tape", "yellow-ochre-pale", .9), "tape2": ("gaffer-tape", "yellow-ochre", .65)}
NOTES = text("Used DJ setup of two turntables and a mixer in a coffin case, painted wet: the black laminate is a pale neutral wash with neutral tint swelling to the shadow side and a small sepia core, the silver decks are reserved paper, the slipmats dark blots with a sepia crescent. "
             "The asset names no hues for slipmat print, knobs, foam and tape; an alizarin print, red and blue knobs, blue foam and ochre tape are the choice of the painter. All coordinates are placed by hand on the published rig; nothing is converted from the realistic geometry.",
             "Gebrauchtes DJ-Set aus zwei Plattenspielern und einem Mischpult im Coffin-Case, nass gemalt: das schwarze Laminat ist eine helle neutrale Lavierung mit zur Schattenseite anschwellender Neutraltinte und einem kleinen Kern in Sepia, die silbernen Laufwerke sind ausgespartes Papier, die Filzmatten dunkle Flecken mit einer Sichel in Sepia. "
             "Das Asset nennt keine Farbtöne für Mattendruck, Knöpfe, Schaumstoff und Klebeband; ein Druck in Alizarin, rote und blaue Knöpfe, blauer Schaumstoff und ockerfarbenes Klebeband sind die Wahl des Malers. Alle Koordinaten sind von Hand auf dem veröffentlichten Rig gesetzt; nichts ist aus der realistischen Geometrie umgerechnet.")
AXES = {"x": ((0, 1, 0), (0, 0, 1), (1, 0, 0)), "y": ((1, 0, 0), (0, 0, -1), (0, 1, 0)), "z": ((1, 0, 0), (0, 1, 0), (0, 0, 1))}


def sway(rings, k0, steps=5):
    """🌊 Hand-placed rings with `steps` rings laid between each pair on a smooth curve over the way along the stack, so unevenly spaced rings never kink."""
    last = len(rings) - 1

    def lean(i, k):
        a, b = rings[max(0, i - 1)], rings[min(last, i + 1)]
        return (b[k] - a[k]) / (b[k0] - a[k0])

    out = []
    for i in range(last):
        a, b = rings[i], rings[i + 1]
        way = b[k0] - a[k0]
        for t in (step / (steps + 1) for step in range(steps + 1)):
            curve = lambda k: (2 * t ** 3 - 3 * t * t + 1) * a[k] + (t ** 3 - 2 * t * t + t) * way * lean(i, k) + (3 * t * t - 2 * t ** 3) * b[k] + (t ** 3 - t * t) * way * lean(i + 1, k)
            out.append((*(a[k] + way * t if k == k0 else curve(k) for k in range(3)), max(curve(3), .0008), max(curve(4), .0008), *a[5:]))
    return out + [rings[-1]]


def rank(p, boxes, view):
    """🪜 The paint order of a body in one view: its nearest point in the rest pose, later strokes over earlier ones of equal depth."""
    p.count = getattr(p, "count", 0) + 1
    near = {E_: max(-(z - c) for x, y, z, a, b, c in boxes), F_: max(x + a for x, y, z, a, b, c in boxes), P_: max(y + b for x, y, z, a, b, c in boxes)}[view]
    return round(10 + 10 * near + p.count * .00001, 5)


def lay(p, id, bone, ink, sections, q, boxes, views, solid, role, under):
    """🖌️ One soft body for the drawing and the model at once, in the drawing over `under` layers of bare paper."""
    material, swatch, tone = p.palette[ink]
    turned = isinstance(q, list) and isinstance(q[0], list)
    for view in views:
        for i in range(under): p._loft(f"{id}-paper-{i + 1}", bone, sections, None if turned else q, "paper", .95, rank(p, boxes, view), "texture", (view,))
        p._loft(id, bone, sections, None if turned else q, swatch, tone, rank(p, boxes, view), role, (view,))
    if solid: p.add(soft(id, bone, material, swatch, sections, rot=None if turned else q, limb=False, tone=tone, role=role))
    if turned:
        lofts = [shape for view in views for shape in p.s.views[view] if shape["id"] == id or shape["id"].startswith(f"{id}-paper-")] + (p.solids[-1:] if solid else [])
        for loft in lofts:
            for section, turn in zip(loft["sections"], q): section["rotation"] = [round(c, 5) for c in turn]


def body(p, id, bone, ink, axis, *rings, views=ALL, solid=True, role="body", under=0):
    """🧱 A body stacked along a world axis through rings (x, y, z, r, r'[, exponent]): half height and half depth along x, half length and half depth along y, half length and half height along z."""
    frame, k0 = p.s.bones[bone]["frame"], "xyz".index(axis)
    dot = lambda a, b: sum(i * j for i, j in zip(a, b))
    rings = sway(rings, k0) if len(rings) > 2 else rings
    q = orient([[dot(frame[a], row) for row in AXES[axis]] for a in "uvw"])
    spread = {"x": lambda g: (0, g[3], g[4]), "y": lambda g: (g[3], 0, g[4]), "z": lambda g: (g[3], g[4], 0)}[axis]
    lay(p, id, bone, ink, [(*p.local(bone, g[:3]), *g[3:]) for g in rings], q, [(*g[:3], *spread(g)) for g in rings], views, solid, role, under)


def touch(p, id, bone, ink, axis, *rings, views=ALL, solid=True):
    """🌊 A second wash without a line."""
    body(p, id, bone, ink, axis, *[(*g, 2.5) if len(g) == 5 else g for g in rings], views=views, solid=solid, role="texture")


def across(p, bone, points, thin):
    """📐 One rotation per section of a flat stroke: thin along the world axis `thin`, wide across its path."""
    frame, face = p.s.bones[bone]["frame"], [float(axis == thin) for axis in "xyz"]
    out = []
    for i in range(len(points)):
        a, c = points[max(0, i - 1)], points[min(len(points) - 1, i + 1)]
        long = math.dist(a[:3], c[:3])
        t = [(c[k] - a[k]) / long for k in range(3)]
        lean = sum(i * j for i, j in zip(face, t))
        b = [i - lean * j for i, j in zip(face, t)]
        b = [i / math.hypot(*b) for i in b]
        w = [b[1] * t[2] - b[2] * t[1], b[2] * t[0] - b[0] * t[2], b[0] * t[1] - b[1] * t[0]]
        out.append(orient([[sum(i * j for i, j in zip(frame[axis], row)) for row in (w, b, t)] for axis in "uvw"]))
    return out


def bowed(points, steps=5):
    """🎣 Hand-placed points (x, y, z, half width, half thickness) with points laid between them by a spline."""
    at = lambda i: points[max(0, min(len(points) - 1, i))]
    out = []
    for i in range(len(points) - 1):
        a, b, c, d = at(i - 1), at(i), at(i + 1), at(i + 2)
        for t in (step / (steps + 1) for step in range(steps + 1)):
            v = [0.5 * (2 * b[k] + (c[k] - a[k]) * t + (2 * a[k] - 5 * b[k] + 4 * c[k] - d[k]) * t * t + (3 * b[k] - a[k] - 3 * c[k] + d[k]) * t ** 3) for k in range(5)]
            out.append((*v[:3], max(v[3], .0008), max(v[4], .0008)))
    return out + [points[-1]]


def line(p, id, bone, ink, *points, views=ALL, solid=True, role="texture", own=False, under=0, thin=None, smooth=True):
    """🖌️ One brush line through points (x, y, z, half width[, half thickness]), in the world or, with `own`, in the frame of its bone."""
    points = [(*g, g[3]) if len(g) == 4 else g for g in points]
    points = bowed(points) if smooth and len(points) > 2 else points
    world = [(*(p.world(bone, g[:3]) if own else g[:3]), *([max(g[3:])] * 3 if own or abs(g[3] - g[4]) < 1e-9 else tuple(g[4] if axis == thin else g[3] for axis in "xyz"))) for g in points]
    lay(p, id, bone, ink, [(*(g[:3] if own else p.local(bone, g[:3])), *g[3:]) for g in points], across(p, bone, points, thin) if thin else None, world, views, solid, role, under)


def arc(p, id, bone, ink, centre, radius, *marks, high=.0015, views=(P_,), solid=True, role="texture"):
    """🌙 A lying stroke on an arc round a centre through marks (angle in degrees, half width[, radius])."""
    x, y, z = centre
    path = bowed([(m[0], m[2] if len(m) > 2 else radius, 0, m[1], high) for m in marks])
    line(p, id, bone, ink, *[(x + q * math.cos(math.radians(g)), y, z + q * math.sin(math.radians(g)), half, thick) for g, q, _, half, thick in path], views=views, solid=solid, role=role, thin="y", smooth=False)


def disc(p, id, bone, ink, x, z, *levels, views=ALL, solid=True, role="body", under=0):
    """⚫ A standing round body through levels (y, half length, half depth)."""
    body(p, id, bone, ink, "y", *[(x, y, z, a, b) for y, a, b in levels], views=views, solid=solid, role=role, under=under)


def ball(p, id, bone, ink, x, y, z, r, views=ALL, role="body"):
    """🔵 A round touch."""
    body(p, id, bone, ink, "y", *[(x, y + r * v, z, r * c, r * c) for v, c in ((-1, .08), (-.8, .6), (-.45, .89), (0, 1), (.45, .89), (.8, .6), (1, .08))], views=views, role=role)


def s50(p):
    s = p.s
    body(p, "tray-floor", "case", "shell", "x", (-.645, .013, -.28, .005, .2295, 9), (-.2, .013, -.2792, .0052, .2312, 9), (.25, .013, -.2806, .005, .2296, 9), (.645, .013, -.28, .005, .2305, 9), views=(P_,))
    body(p, "foam", "case", "foam", "x", (-.634, .0235, -.28, .0055, .2185, 9), (0, .0235, -.28, .0055, .2185, 9), (.634, .0235, -.28, .0055, .2185, 9), views=(P_,), role="texture")
    touch(p, "foam-touch", "case", "foam2", "x", (-.1, .0305, -.0665, .001, .001), (.1, .031, -.0705, .0015, .0055), (.3, .031, -.0765, .0015, .012), (.5, .031, -.0855, .0015, .021), (.62, .031, -.098, .0015, .0335), (.631, .0305, -.1, .001, .033), views=(P_,))
    near = [(-.645, .0705, -.5045, .063, .0055, 9), (-.25, .0698, -.5049, .0634, .0056, 9), (.2, .071, -.5042, .0626, .0055, 9), (.645, .0705, -.5045, .063, .0055, 9)]
    body(p, "tray-near", "case", "shell", "x", *near, views=(E_,), under=2)
    body(p, "tray-far", "case", "shell", "x", (-.645, .0705, -.0555, .063, .0055, 9), (.645, .0705, -.0555, .063, .0055, 9), views=())
    body(p, "tray-front", "case", "shell", "z", (.6395, .0705, -.51, .0055, .063, 9), (.6399, .0711, -.35, .0056, .0627, 9), (.6392, .0699, -.18, .0055, .0633, 9), (.6395, .0705, -.05, .0055, .063, 9), views=(F_,), under=2)
    body(p, "tray-rear", "case", "shell", "z", (-.6395, .0705, -.51, .0055, .063, 9), (-.6395, .0705, -.05, .0055, .063, 9), views=())
    body(p, "divider-l", "case", "shell2", "z", (-.169, .075, -.498, .005, .052, 9), (-.169, .075, -.14, .005, .052, 9), views=())
    body(p, "divider-r", "case", "shell2", "z", (.169, .075, -.498, .005, .052, 9), (.169, .075, -.14, .005, .052, 9), views=())
    body(p, "rim-near", "case", "alu", "x", (-.646, .1245, -.5045, .0085, .0075, 8), (-.1, .1252, -.505, .008, .0072, 8), (.3, .1242, -.5042, .0088, .0077, 8), (.646, .1245, -.5045, .0085, .0075, 8), views=EP, role="texture")
    body(p, "rim-far", "case", "alu", "x", (-.646, .1245, -.0555, .0085, .0075, 8), (0, .125, -.0552, .0085, .0078, 8), (.646, .1245, -.0555, .0085, .0075, 8), views=(P_,), role="texture")
    body(p, "rim-front", "case", "alu", "z", (.6395, .1245, -.512, .0075, .0085, 8), (.6398, .125, -.28, .0078, .0082, 8), (.6395, .1245, -.048, .0075, .0085, 8), views=FP, role="texture")
    body(p, "rim-rear", "case", "alu", "z", (-.6395, .1245, -.512, .0075, .0085, 8), (-.6395, .1245, -.048, .0075, .0085, 8), views=(P_,), role="texture")
    touch(p, "tray-near-touch", "case", "shell2", "x", (-.44, .0105, -.5105, .001, .001), (-.2, .015, -.511, .0065, .002), (.05, .021, -.511, .012, .002), (.28, .032, -.511, .023, .002), (.47, .046, -.511, .037, .002), (.6, .059, -.511, .05, .002), (.643, .061, -.5105, .049, .001), views=(E_,))
    touch(p, "tray-near-core", "case", "shell3", "x", (.4, .0115, -.5125, .002, .001), (.5, .018, -.513, .008, .0015), (.59, .029, -.513, .019, .0015), (.641, .036, -.5125, .024, .001), views=(E_,))
    touch(p, "tray-front-touch", "case", "shell2", "z", (.6455, .0105, -.41, .001, .001), (.646, .0155, -.3, .002, .007), (.646, .027, -.2, .002, .018), (.646, .046, -.11, .002, .037), (.6455, .06, -.053, .001, .05), views=(F_,))
    touch(p, "tray-front-core", "case", "shell3", "z", (.6475, .0115, -.15, .001, .002), (.648, .02, -.1, .0015, .01), (.6475, .032, -.0535, .001, .021), views=(F_,))
    line(p, "scratch-long", "case", "bare", (-.6, .06, -.5108, .0015), (-.53, .074, -.511, .003), (-.47, .071, -.5108, .0015), views=(E_,))
    line(p, "scratch-low", "case", "bare", (.02, .067, -.5108, .0015), (.11, .082, -.511, .003), (.21, .078, -.5108, .0015), views=(E_,))
    body(p, "sticker-ghost", "case", "bare", "x", (-.3, .0585, -.5115, .0265, .001, 7), (-.235, .058, -.5118, .0282, .001, 7), (-.17, .0588, -.5115, .0265, .001, 7), views=(E_,), role="texture")
    body(p, "sticker-rest", "case", "tape", "x", (-.298, .072, -.5128, .012, .0008, 4), (-.27, .076, -.513, .0085, .001, 4), (-.245, .081, -.5128, .003, .0008, 4), views=(E_,), role="texture")
    body(p, "inventory-label", "case", "bare", "x", (.215, .066, -.5135, .0155, .001, 8), (.252, .0655, -.5138, .0168, .001, 8), (.29, .066, -.5135, .0155, .001, 8), views=(E_,))
    line(p, "inventory-line", "case", "gl", (.226, .067, -.5152, .0012), (.25, .064, -.5152, .0012), (.279, .0665, -.5152, .0012), views=(E_,), role="detail")
    line(p, "rim-dent", "case", "gl", (.06, .131, -.513, .0014), (.085, .1175, -.5132, .0014), (.112, .1305, -.513, .0014), views=(E_,), role="detail")
    touch(p, "rim-dent-drop", "case", "shell3", "x", (.066, .112, -.5118, .001, .001), (.086, .1085, -.5122, .0065, .001), (.108, .112, -.5118, .001, .001), views=(E_,))
    for name, x in (("l", -.4), ("r", .4)):
        body(p, f"latch-near-{name}", "case", "zinc", "x", (x - .05, .104, -.5135, .0255, .0035, 7), (x + .002, .1035, -.5138, .0268, .0036, 7), (x + .05, .104, -.5135, .0255, .0035, 7), views=EP)
        touch(p, f"latch-wing-{name}", "case", "zinc2", "x", (x - .028, .105, -.517, .004, .001, 3), (x + .002, .1035, -.5174, .0145, .0012, 3), (x + .03, .105, -.517, .004, .001, 3), views=(E_,))
        body(p, f"latch-far-{name}", "case", "zinc", "x", (x - .05, .104, -.0465, .0255, .0035, 7), (x + .05, .104, -.0465, .0255, .0035, 7), views=(P_,))
    for name, x, views in (("front", .6475, FP), ("rear", -.6475, (P_,))):
        body(p, f"handle-{name}", "case", "zinc", "z", (x, .072, -.355, .0042, .049, 7), (x, .0715, -.28, .0045, .0505, 7), (x, .072, -.205, .0042, .049, 7), views=views)
    touch(p, "handle-recess", "case", "zinc2", "z", (.6525, .066, -.337, .0008, .026, 4), (.6528, .065, -.275, .001, .033, 4), (.6525, .067, -.222, .0008, .029, 4), views=(F_,))
    line(p, "handle-grip", "case", "alu", (.6535, .079, -.325, .0055, .0012), (.6536, .081, -.28, .0068, .0012), (.6535, .079, -.235, .0055, .0012), views=(F_,), thin="x")
    for name, x, z, views in (("near-l", -.6335, -.498, EP), ("near-r", .6335, -.498, ALL), ("far-l", -.6335, -.062, (P_,)), ("far-r", .6335, -.062, FP)):
        ball(p, f"corner-{name}", "case", "zinc", x, .0195, z, .0195, views=views)
    line(p, "lead-l", "case", "cable", (-.46, .037, -.096, .0045), (-.3, .038, -.084, .0075), (-.16, .038, -.1, .0075), (-.045, .039, -.088, .005), views=(P_,))
    line(p, "lead-r", "case", "cable", (.46, .037, -.1, .0045), (.33, .038, -.086, .0075), (.17, .038, -.097, .0075), (.045, .039, -.087, .005), views=(P_,))

    for side, x, m in (("l", -.405, -.4455), ("r", .405, .3645)):
        d, t, a = f"deck-{side}", f"platter-{side}", f"arm-{side}"
        body(p, f"{d}-base", d, "base", "x", (x - .224, .0675, -.32, .024, .174, 8), (x + .224, .0675, -.32, .024, .174, 8), views=())
        body(p, f"{d}-cabinet", d, "deck", "x", (x - .2265, .1125, -.32, .0195, .176, 9), (x - .05, .1125, -.3194, .0195, .1772, 9), (x + .1, .1125, -.3205, .0195, .1757, 9), (x + .2265, .1125, -.32, .0195, .1766, 9), views=(P_,), under=2)
        if side == "l":
            touch(p, f"{d}-touch", d, "deck2", "x", (x - .06, .1325, -.4935, .001, .002), (x + .06, .133, -.4875, .001, .008), (x + .13, .133, -.472, .001, .0225), (x + .175, .133, -.437, .001, .057), (x + .205, .133, -.38, .001, .114), (x + .2245, .1325, -.335, .001, .158), views=(P_,))
            touch(p, f"{d}-cool", d, "deck3", "x", (x + .12, .134, -.4925, .001, .0025), (x + .18, .1345, -.482, .001, .0125), (x + .223, .134, -.455, .001, .039), views=(P_,))
        else:
            touch(p, f"{d}-touch", d, "deck2", "x", (x - .14, .1325, -.4925, .001, .0025), (x - .02, .133, -.4855, .001, .0095), (x + .1, .133, -.4785, .001, .0165), (x + .17, .133, -.4545, .001, .0405), (x + .2, .133, -.405, .001, .09), (x + .2245, .1325, -.3525, .001, .1415), views=(P_,))
            touch(p, f"{d}-cool", d, "deck3", "x", (x + .16, .134, -.4915, .001, .0025), (x + .2, .1345, -.473, .001, .021), (x + .223, .134, -.43, .001, .063), views=(P_,))
        disc(p, f"{t}-disc", t, "plat", m, -.3105, (.133, .1615, .163), (.1385, .1668, .1655), (.1465, .1622, .1632), (.149, .1605, .161), under=1)
        disc(p, f"{t}-mat", t, "mat", m, -.3105, (.1488, .1485, .147), (.1519, .1472, .1482), views=(P_,), role="texture")
        line(p, f"{t}-spindle", t, "polish", (m, .15, -.3105, .0072), (m, .167, -.3105, .006))
    here = (-.4455, .1535, -.3105)
    arc(p, "platter-l-polish", "platter-l", "polish", (-.4455, .1492, -.3105), .1555, (105, .0015), (135, .0048), (170, .005), (205, .0015))
    arc(p, "platter-l-worn", "platter-l", "worn", here, .118, (75, .001), (120, .0062), (170, .0068), (215, .005), (250, .001))
    arc(p, "platter-l-print", "platter-l", "print", here, .066, (-52, .004), (-10, .0165), (40, .019), (88, .0155), (128, .003))
    arc(p, "platter-l-print-rest", "platter-l", "print", here, .068, (160, .002), (182, .0095), (207, .002))
    arc(p, "deck-l-shade", "deck-l", "mat2", (-.4455, .156, -.3105), .122, (-112, .001), (-85, .0125), (-52, .0215), (-18, .0165), (14, .001))
    here = (.3645, .1535, -.3105)
    arc(p, "platter-r-polish", "platter-r", "polish", (.3645, .1492, -.3105), .1555, (60, .0015), (88, .005), (122, .0046), (150, .0015))
    arc(p, "platter-r-worn", "platter-r", "worn", here, .112, (105, .001), (140, .0058), (185, .0072), (232, .0062), (268, .001))
    arc(p, "platter-r-print", "platter-r", "print", here, .064, (95, .003), (130, .0175), (178, .0185), (220, .015), (252, .003))
    arc(p, "platter-r-print-rest", "platter-r", "print", here, .066, (-34, .002), (-8, .0105), (22, .002))
    arc(p, "deck-r-shade", "deck-r", "mat2", (.3645, .156, -.3105), .121, (-125, .001), (-96, .0115), (-60, .0225), (-26, .0185), (4, .001))
    for side, m, turns in (("l", -.4455, (-150, -118, -78, -42, -8, 28, 62)), ("r", .3645, (-160, -122, -84, -50, -14, 20, 46))):
        for i, g in enumerate(turns):
            c, w = math.cos(math.radians(g)), math.sin(math.radians(g))
            line(p, f"strobe-{side}-{i + 1}", f"platter-{side}", "gp", (m + .1515 * c, .1496, -.3105 + .1515 * w, .0013), (m + .1625 * c, .1478, -.3105 + .1625 * w, .0013), views=(P_,), role="detail")
    for side, x, sag in (("l", -.2455, .007), ("r", .5645, .0065)):
        d, a = f"deck-{side}", f"arm-{side}"
        disc(p, f"{d}-arm-base", d, "deck2", x, -.2095, (.132, .0365, .0358), (.1405, .0352, .0362), views=(P_,))
        disc(p, f"{d}-tower", d, "arm", x, -.2095, (.133, .0225, .0225), (.165, .0218, .0222), (.177, .0165, .016))
        line(p, f"{d}-rest", d, "arm2", (x, .133, -.3095, .0055), (x, .182, -.3095, .005), views=(F_,))
        disc(p, f"{a}-housing", a, "arm2", x, -.2095, (.177, .0125, .0125), (.199, .0118, .0122))
        line(p, f"{a}-tube", a, "arm", (x, .188, -.1355, .0062), (x, .188, -.21, .0072), (x - sag, .188, -.29, .0074), (x + sag * .7, .188, -.37, .0072), (x, .188, -.424, .0068), role="body", under=1)
        line(p, f"{a}-weight", a, "arm2", (x, .188, -.181, .0162), (x, .188, -.137, .0158), role="body")
        body(p, f"{a}-headshell", a, "deck3" if side == "l" else "arm2", "z", (x, .187, -.47, .0085, .006, 5), (x, .187, -.414, .0095, .006, 5))
        body(p, f"{a}-cartridge", a, "black", "z", (x, .1695, -.46, .008, .0125, 6), (x, .1695, -.44, .008, .0125, 6), views=EF, role="texture")
    for side, x, z in (("l", -.5935, -.4345), ("r", .2165, -.436)):
        disc(p, f"dial-{side}", f"deck-{side}", "deck", x, z, (.132, .0205, .02), (.145, .02, .0205), (.149, .0165, .0168))
        arc(p, f"dial-touch-{side}", f"deck-{side}", "deck3", (x, .1505, z), .0115, (-110, .001), (-50, .0055), (15, .001))
        body(p, f"start-{side}", f"deck-{side}", "deck3", "x", (x + .035, .134, z - .043, .0018, .0095, 6), (x + .067, .134, z - .0425, .0018, .01, 6), views=(P_,), role="texture")
    line(p, "target-l", "deck-l", "arm2", (-.2665, .132, -.4615, .0078), (-.2665, .163, -.4615, .0075))
    line(p, "target-r", "deck-r", "arm2", (.5435, .132, -.4615, .0078), (.5435, .163, -.4615, .0075))
    line(p, "pitch-slot-l", "deck-l", "gd", (-.2075, .1355, -.47, .0014), (-.2068, .1355, -.33, .0014), views=(P_,), role="detail")
    line(p, "pitch-slot-r", "deck-r", "gd", (.6025, .1355, -.468, .0014), (.6032, .1355, -.328, .0014), views=(P_,), role="detail")
    body(p, "pitch-cap-l", "deck-l", "black", "x", (-.22, .138, -.3905, .005, .0078, 6), (-.195, .138, -.3905, .005, .0078, 6), views=(P_,), role="texture")
    body(p, "pitch-cap-r", "deck-r", "black", "x", (.59, .138, -.3545, .005, .0078, 6), (.615, .138, -.3545, .005, .0078, 6), views=(P_,), role="texture")
    disc(p, "adapter", "deck-l", "plat", -.5955, -.1785, (.132, .0195, .019), (.141, .0188, .0194), views=(P_,))
    disc(p, "adapter-seat", "deck-r", "seat", .2145, -.179, (.1322, .0188, .0194), (.134, .0192, .0186), views=(P_,), role="texture")
    line(p, "scuff-r", "deck-r", "gd", (.505, .1336, -.158, .0013), (.55, .1336, -.163, .0013), (.605, .1336, -.154, .0013), views=(P_,), role="detail")

    body(p, "mixer", "mixer", "mixer", "x", (-.16, .0795, -.3115, .052, .1848, 9), (-.05, .0795, -.3122, .052, .1856, 9), (.07, .0795, -.311, .052, .1843, 9), (.16, .0795, -.3115, .052, .1852, 9), views=(P_,), under=2)
    touch(p, "mixer-touch", "mixer", "mixer2", "x", (-.15, .132, -.489, .001, .004), (-.1, .1325, -.462, .0015, .031), (-.03, .1325, -.423, .0015, .07), (.05, .1325, -.375, .0015, .118), (.12, .1325, -.327, .0015, .166), (.158, .132, -.314, .001, .179), views=(P_,))
    touch(p, "mixer-core", "mixer", "mixer3", "x", (.055, .133, -.4905, .001, .002), (.1, .1335, -.477, .0015, .0155), (.135, .1335, -.445, .0015, .0475), (.157, .133, -.405, .001, .087), views=(P_,))
    touch(p, "crossfader-rub", "mixer", "rubbed", "x", (-.055, .133, -.468, .001, .003), (-.02, .1335, -.471, .0015, .0125), (.025, .1335, -.469, .0015, .014), (.062, .133, -.471, .001, .003), views=(P_,))
    line(p, "crossfader-slot", "mixer", "gm", (-.04, .1355, -.47, .0014), (.05, .1355, -.47, .0014), views=(P_,), role="detail")
    for i, (x, z0) in enumerate(((-.095, -.44), (-.035, -.441), (.025, -.439))):
        line(p, f"fader-slot-{i + 1}", "mixer", "gm", (x, .1345, z0, .0014), (x + .001, .1345, z0 + .058, .0014), views=(P_,), role="detail")
    body(p, "fader-labels", "mixer", "rubbed", "x", (-.122, .1335, -.374, .0012, .0068, 7), (-.04, .1338, -.3728, .0012, .0076, 7), (.052, .1335, -.3742, .0012, .0066, 7), views=(P_,), role="texture")
    for row, z, ink, xs in (("gain", -.249, "red", (-.095, -.035, .025)), ("high", -.283, "black", (-.0955, -.0345, .0255)), ("mid", -.317, "black", (-.0945, -.0352)), ("low", -.351, "black", (-.095, -.0348, .0248))):
        for i, x in enumerate(xs): disc(p, f"knob-{row}-{i + 1}", "mixer", ink, x, z, (.132, .0102, .0098), (.144, .0096, .0101), (.1485, .0078, .0076), views=(P_,) if row != "low" else EP, role="texture")
    for i, z in enumerate((-.25, -.285, -.32)): disc(p, f"knob-master-{i + 1}", "mixer", "blue", .11, z, (.132, .0112, .0108), (.145, .0108, .0113), (.1495, .0085, .0083), views=FP, role="texture")
    line(p, "bare-shaft", "mixer", "cap", (.025, .132, -.317, .0062), (.025, .142, -.317, .0055), views=(P_,))
    for i, (x, z) in enumerate(((-.095, -.398), (-.035, -.422), (.025, -.406))):
        body(p, f"fader-{i + 1}", "mixer", "cap", "x", (x - .0095, .138, z, .006, .0125, 6), (x + .0095, .138, z, .006, .012, 6), views=(P_,))
    disc(p, "crossfader-knob", "mixer", "pale", .012, -.47, (.133, .0118, .0115), (.147, .0112, .0118), (.1505, .009, .009))

    for name, x in (("l", -.075), ("r", .075)):
        disc(p, f"pad-{name}", "phones", "pad", x, -.175, (.132, .0385, .038), (.137, .0432, .0428), (.147, .0428, .0434), (.151, .039, .0385), role="texture")
        disc(p, f"cup-{name}", "phones", "cup", x, -.175, (.15, .0408, .0402), (.16, .0412, .0416), (.1685, .035, .0342), (.172, .0265, .027), under=1)
        arc(p, f"cup-touch-{name}", "phones", "cup2", (x, .1705, -.175), .0265, (-125, .001), (-80, .0062), (-35, .0082), (15, .001), high=.0025)
        arc(p, f"cup-gleam-{name}", "phones", "gleam", (x, .1712, -.175), .0235, (105, .001), (140, .0038), (178, .001), high=.0018)
    line(p, "headband", "phones", "band", (-.0755, .166, -.164, .0068), (-.072, .162, -.122, .0082), (-.042, .16, -.084, .0088), (.002, .16, -.0705, .0085), (.044, .16, -.0855, .0088), (.0715, .162, -.123, .0082), (.0755, .166, -.166, .0068), views=FP, under=1)
    line(p, "phones-lead", "phones", "cable", (-.112, .137, -.2, .0045), (-.139, .137, -.27, .0055), (-.128, .137, -.36, .0055), (-.146, .137, -.468, .004), views=(P_,))

    body(p, "lid-top", "lid", "shell", "x", (-.645, .1095, .28, .0055, .2295, 9), (-.25, .1095, .2808, .0055, .2312, 9), (.2, .1095, .2794, .0055, .2296, 9), (.645, .1095, .28, .0055, .2305, 9), views=(P_,), under=2)
    body(p, "lid-near", "lid", "shell", "x", (-.645, .057, .0555, .057, .0055, 9), (-.2, .0576, .0552, .0573, .0055, 9), (.3, .0566, .0558, .0566, .0055, 9), (.645, .057, .0555, .057, .0055, 9), views=(E_,), under=2)
    body(p, "lid-far", "lid", "shell", "x", (-.645, .057, .5045, .057, .0055, 9), (.645, .057, .5045, .057, .0055, 9), views=())
    body(p, "lid-front", "lid", "shell", "z", (.6395, .057, .05, .0055, .057, 9), (.6399, .0576, .22, .0055, .0573, 9), (.6392, .0565, .4, .0055, .0566, 9), (.6395, .057, .51, .0055, .057, 9), views=(F_,), under=2)
    body(p, "lid-rear", "lid", "shell", "z", (-.6395, .057, .05, .0055, .057, 9), (-.6395, .057, .51, .0055, .057, 9), views=())
    body(p, "lid-lining", "lid", "foam", "x", (-.633, .094, .28, .01, .2185, 9), (.633, .094, .28, .01, .2185, 9), views=())
    body(p, "lid-rim-near", "lid", "alu", "x", (-.646, .0085, .0555, .0083, .0075, 8), (0, .009, .0552, .0083, .0073, 8), (.646, .0085, .0555, .0083, .0075, 8), views=(E_,), role="texture")
    body(p, "lid-rim-far", "lid", "alu", "x", (-.646, .0085, .5045, .0083, .0075, 8), (.646, .0085, .5045, .0083, .0075, 8), views=())
    body(p, "lid-rim-front", "lid", "alu", "z", (.6395, .0085, .048, .0075, .0083, 8), (.6398, .009, .3, .0073, .0083, 8), (.6395, .0085, .512, .0075, .0083, 8), views=(F_,), role="texture")
    body(p, "lid-rim-rear", "lid", "alu", "z", (-.6395, .0085, .048, .0075, .0083, 8), (-.6395, .0085, .512, .0075, .0083, 8), views=())
    touch(p, "lid-top-touch", "lid", "shell2", "x", (-.36, .1155, .055, .001, .002), (-.1, .116, .063, .0012, .0095), (.12, .116, .08, .0012, .0265), (.33, .116, .11, .0012, .056), (.49, .116, .158, .0012, .104), (.59, .116, .226, .0012, .172), (.638, .1155, .268, .001, .212), views=(P_,))
    touch(p, "lid-top-core", "lid", "shell3", "x", (.44, .117, .0565, .001, .002), (.53, .1175, .0665, .0012, .0125), (.6, .1175, .088, .0012, .034), (.636, .117, .118, .001, .062), views=(P_,))
    touch(p, "lid-near-touch", "lid", "shell2", "x", (-.3, .0215, .0495, .001, .001), (0, .027, .049, .0065, .002), (.3, .037, .049, .017, .002), (.52, .053, .049, .033, .002), (.643, .063, .0495, .042, .001), views=(E_,))
    touch(p, "lid-front-touch", "lid", "shell2", "z", (.6455, .0195, .12, .001, .001), (.646, .0245, .24, .002, .006), (.646, .036, .36, .002, .0175), (.646, .054, .46, .002, .0355), (.6455, .063, .507, .001, .043), views=(F_,))
    body(p, "lid-end-label", "lid", "bare", "z", (.6472, .062, .17, .001, .0195, 8), (.6475, .0612, .222, .001, .0208, 8), (.6472, .062, .272, .001, .0195, 8), views=(F_,))
    line(p, "lid-end-line", "lid", "gl", (.6488, .063, .185, .0012), (.6488, .0595, .22, .0012), (.6488, .0628, .258, .0012), views=(F_,), role="detail")
    body(p, "lid-tape", "lid", "tape", "x", (.298, .1184, .1225, .0009, .0232, 8), (.4, .1186, .1248, .0009, .025, 8), (.522, .1184, .1235, .0009, .0236, 8), views=(P_,))
    touch(p, "lid-tape-touch", "lid", "tape2", "x", (.36, .1198, .1015, .0006, .001), (.44, .12, .1055, .0008, .0055), (.519, .1198, .1165, .0006, .0165), views=(P_,))
    body(p, "torn-sticker", "lid", "bare", "x", (.012, .1162, .41, .0008, .022, 3), (.045, .1165, .418, .001, .042, 5), (.085, .1165, .409, .001, .038, 5), (.118, .1162, .4, .0008, .024, 3), views=(P_,))
    touch(p, "torn-sticker-print", "lid", "tape2", "x", (.05, .1177, .404, .0006, .008), (.078, .1179, .4, .0008, .021), (.108, .1177, .398, .0006, .009), views=(P_,))
    arc(p, "sticker-ring", "lid", "gl", (-.12, .1163, .165), .05, (-150, .0013), (-105, .0013, .051), (-60, .0013, .052), (-15, .0013, .05), (30, .0013, .049), (75, .0013, .0505), (120, .0013, .051), (165, .0013, .05), (188, .0013, .05), high=.0013, role="detail")
    line(p, "lid-scratch-1", "lid", "gl", (-.59, .1163, .095, .0013), (-.47, .1163, .125, .0013), (-.35, .1163, .112, .0013), views=(P_,), role="detail")
    line(p, "lid-scratch-2", "lid", "bare", (-.09, .1165, .458, .0014), (.0, .1168, .474, .0034), (.14, .1165, .47, .0014), views=(P_,))
    line(p, "lid-scratch-3", "lid", "bare", (-.58, .1165, .4, .0014), (-.53, .1168, .428, .0032), (-.5, .1165, .47, .0014), views=(P_,))
    for name, x in (("l", -.4), ("r", .4)):
        body(p, f"lid-latch-near-{name}", "lid", "zinc", "x", (x - .05, .0265, .0465, .0232, .0035, 7), (x + .05, .0265, .0465, .0232, .0035, 7), views=EP)
        body(p, f"lid-latch-far-{name}", "lid", "zinc", "x", (x - .05, .0265, .5135, .0232, .0035, 7), (x + .05, .0265, .5135, .0232, .0035, 7), views=(P_,))
    for name, x, z, views in (("near-l", -.6335, .062, EP), ("near-r", .6335, .062, ALL), ("far-l", -.6335, .498, (P_,)), ("far-r", .6335, .498, FP)):
        ball(p, f"lid-corner-{name}", "lid", "zinc", x, .1025, z, .0195, views=views)

    for arm, w0, side in (("x-a", 0, 1), ("x-b", 0, -1)):
        lay_arm(p, f"{arm}-tube", arm, "stand", (-.48, 0, 0, .0125, .0125, 6), (-.15, .001, 0, .0133, .0128, 6), (.2, -.001, 0, .0128, .0131, 6), (.48, 0, 0, .0125, .0125, 6))
        lay_arm(p, f"{arm}-light", arm, "light", (.05, side * .0068, -.0132, .001, .0008, 2.5), (.2, side * .0072, -.0136, .0034, .001, 2.5), (.4, side * .0068, -.0132, .001, .0008, 2.5), views=(E_,), role="texture")
        lay_arm(p, f"{arm}-shade", arm, "stand2", (-.46, side * -.006, -.0135, .0055, .001, 2.5), (-.3, side * -.0065, -.0138, .0052, .001, 2.5), (-.08, side * -.0068, -.0135, .001, .0008, 2.5), views=(E_,), role="texture")
        shift = -.0175 if arm == "x-b" else .0175
        for name, u in (("foot", -.48), ("rest", .48)):
            line(p, f"{arm}-bar-{name}", arm, "stand", (u, 0, shift - .176, .0125), (u, 0, shift + .176, .0128), own=True, role="body")
        for i, w in enumerate((-.1675, .1675)):
            line(p, f"{arm}-cap-{i + 1}", arm, "rubber", (-.48, 0, shift + w - .0175, .0165), (-.48, 0, shift + w + .0175, .0165), own=True)
        for i, w in enumerate((-.11, .11)):
            line(p, f"{arm}-sleeve-{i + 1}", arm, "rubber", (.48, 0, shift + w - .051, .0155), (.48, 0, shift + w, .0162), (.48, 0, shift + w + .051, .0155), own=True)
    body(p, "stand-disc", "stand", "stand", "z", (0, .1822, .31, .0495, .049, 2), (0, .1822, .322, .049, .0498, 2), under=1)
    touch(p, "stand-disc-touch", "stand", "stand2", "z", (.012, .171, .3085, .027, .024), (.012, .171, .3105, .029, .026), views=(E_,))
    line(p, "stand-axle", "stand", "stand", (0, .1822, .236, .007), (0, .1822, .325, .007), views=FP)
    body(p, "stand-knob", "stand", "red", "z", (0, .1822, .224, .0105, .0105, 2), (0, .1822, .2315, .0148, .0145, 2), (0, .1822, .25, .014, .0146, 2))
    s.ground(E_, "ground", ROOT, [(-.7, 0.0), (-.1, .003), (.5, 0.0), (.8, -.012), (.45, -.034), (-.2, -.03), (-.6, -.018)])
    s.ground(F_, "ground", ROOT, [(-.56, 0.0), (-.3, .003), (-.06, 0.0), (0.0, -.01), (-.1, -.03), (-.3, -.032), (-.5, -.018)])
    s.ground(F_, "ground-lid", "lid", [(.05, 0.0), (.28, .003), (.5, 0.0), (.51, -.014), (.4, -.03), (.2, -.032), (.07, -.018)])
    s.ground(P_, "ground", ROOT, [(.3, -.518), (-.35, -.52), (.1, -.566), (.55, -.585), (.7, -.56), (.72, -.52), (.66, -.505)])
    s.ground(P_, "ground-lid", "lid", [(.656, .44), (.66, .28), (.656, .14), (.68, .12), (.715, .18), (.722, .3), (.7, .42)], z=30)
    s.ground(P_, "ground-stand", "stand", [(.5, .42), (.505, .28), (.5, .12), (.53, .1), (.565, .16), (.57, .3), (.55, .4)])


def lay_arm(p, id, bone, ink, *sections, views=ALL, solid=True, role="body", under=0):
    """🦴 A body along a bone of the stand through sections (u, v, w, half height, half depth[, exponent]) in its own frame."""
    sections = sway(sections, 0) if len(sections) > 2 else sections
    boxes = [(*p.world(bone, g[:3]), g[3], g[3], g[4]) for g in sections]
    lay(p, id, bone, ink, sections, LIMB, boxes, views, solid, role, under)


def s100(p):
    s = p.s
    body(p, "tray-floor", "case", "shell", "x", (-.643, .0165, -.28, .0085, .229, 7), (-.1, .0165, -.278, .0085, .2325, 7), (.3, .0165, -.2815, .0085, .2285, 7), (.644, .0165, -.28, .0085, .231, 7), views=(P_,))
    body(p, "foam", "case", "foam", "x", (-.626, .031, -.28, .0085, .212, 7), (0, .031, -.28, .0085, .212, 7), (.626, .031, -.28, .0085, .212, 7), views=(P_,), role="texture")
    touch(p, "foam-touch", "case", "foam2", "x", (-.02, .041, -.0745, .002, .002), (.25, .043, -.082, .004, .012), (.48, .043, -.0935, .004, .0245), (.62, .041, -.108, .002, .038), views=(P_,))
    body(p, "tray-near", "case", "shell", "x", (-.644, .0705, -.4985, .0625, .0105, 7), (-.2, .069, -.4995, .0635, .011, 7), (.25, .0715, -.498, .0618, .0105, 7), (.645, .0705, -.4985, .0625, .0105, 7), views=(E_,), under=2)
    body(p, "tray-far", "case", "shell", "x", (-.644, .0705, -.0615, .0625, .0105, 7), (.644, .0705, -.0615, .0625, .0105, 7), views=())
    body(p, "tray-front", "case", "shell", "z", (.6335, .0705, -.509, .0105, .0625, 7), (.6345, .072, -.3, .011, .0615, 7), (.6335, .0705, -.051, .0105, .0625, 7), views=(F_,), under=2)
    body(p, "tray-rear", "case", "shell", "z", (-.6335, .0705, -.509, .0105, .0625, 7), (-.6335, .0705, -.051, .0105, .0625, 7), views=())
    body(p, "rim-near", "case", "alu", "x", (-.642, .1225, -.5, .0108, .011, 5), (.1, .124, -.501, .0108, .0125, 5), (.642, .1225, -.5, .0108, .011, 5), views=EP, role="texture")
    body(p, "rim-far", "case", "alu", "x", (-.642, .1225, -.061, .0108, .011, 5), (-.1, .123, -.06, .0108, .012, 5), (.642, .1225, -.061, .0108, .011, 5), views=(P_,), role="texture")
    body(p, "rim-front", "case", "alu", "z", (.635, .1225, -.507, .011, .0108, 5), (.636, .124, -.26, .012, .0108, 5), (.635, .1225, -.053, .011, .0108, 5), views=FP, role="texture")
    body(p, "rim-rear", "case", "alu", "z", (-.635, .1225, -.507, .011, .0108, 5), (-.635, .1225, -.053, .011, .0108, 5), views=(P_,), role="texture")
    touch(p, "tray-near-touch", "case", "shell2", "x", (-.3, .012, -.5095, .002, .003), (0, .021, -.5125, .0105, .006), (.27, .0345, -.5125, .0235, .006), (.5, .0515, -.5125, .04, .006), (.638, .0595, -.5095, .046, .003), views=(E_,))
    touch(p, "tray-front-touch", "case", "shell2", "z", (.644, .012, -.38, .003, .002), (.646, .0235, -.24, .006, .0135), (.646, .046, -.12, .006, .0355), (.644, .059, -.058, .003, .046), views=(F_,))
    for name, x in (("l", -.4), ("r", .4)):
        touch(p, f"latch-near-{name}", "case", "zinc", "x", (x - .048, .103, -.514, .02, .004, 4), (x + .003, .101, -.517, .027, .005, 4), (x + .05, .104, -.514, .021, .004, 4), views=(E_,))
    touch(p, "handle", "case", "zinc", "z", (.647, .073, -.35, .003, .036, 5), (.649, .071, -.28, .0045, .044, 5), (.647, .073, -.212, .003, .037, 5), views=(F_,))
    line(p, "handle-grip", "case", "zinc2", (.653, .072, -.33, .005, .002), (.654, .076, -.28, .015, .0025), (.653, .073, -.232, .005, .002), views=(F_,), thin="x")
    line(p, "leads", "case", "cable", (-.44, .05, -.098, .006), (-.24, .052, -.088, .015), (-.02, .052, -.105, .0155), (.22, .052, -.09, .015), (.42, .05, -.1, .006), views=(P_,))

    for side, x, m in (("l", -.405, -.4455), ("r", .405, .3645)):
        d, t, a = f"deck-{side}", f"platter-{side}", f"arm-{side}"
        body(p, f"{d}-block", d, "deck", "x", (x - .224, .085, -.32, .0465, .173, 7), (x, .085, -.3185, .0465, .1775, 7), (x + .224, .085, -.32, .0465, .175, 7), views=(P_,), under=2)
        disc(p, f"{t}-disc", t, "plat", m, -.3105, (.132, .16, .163), (.14, .1685, .1645), (.151, .161, .163), under=1)
        disc(p, f"{t}-mat", t, "mat", m, -.3105, (.15, .143, .1405), (.1555, .1395, .142), views=(P_,), role="texture")
    touch(p, "deck-l-touch", "deck-l", "deck2", "x", (-.42, .1315, -.4895, .002, .003), (-.28, .1335, -.4775, .003, .015), (-.225, .1335, -.434, .003, .058), (-.185, .1315, -.375, .002, .115), views=(P_,))
    touch(p, "deck-r-touch", "deck-r", "deck2", "x", (.3, .1315, -.4895, .002, .003), (.5, .1335, -.481, .003, .012), (.585, .1335, -.448, .003, .044), (.626, .1315, -.4, .002, .09), views=(P_,))
    arc(p, "platter-l-print", "platter-l", "print", (-.4455, .1575, -.3105), .062, (-45, .004), (5, .024), (55, .026), (110, .004), high=.003)
    arc(p, "platter-l-worn", "platter-l", "worn", (-.4455, .1575, -.3105), .106, (100, .002), (150, .0125), (200, .0115), (240, .002), high=.0025)
    arc(p, "deck-l-shade", "deck-l", "mat2", (-.4455, .16, -.3105), .112, (-110, .003), (-65, .023), (-25, .021), (14, .003), high=.003)
    arc(p, "platter-r-print", "platter-r", "print", (.3645, .1575, -.3105), .06, (105, .004), (150, .026), (200, .024), (245, .004), high=.003)
    arc(p, "platter-r-worn", "platter-r", "worn", (.3645, .1575, -.3105), .104, (62, .002), (92, .011), (135, .0125), (172, .002), high=.0025)
    arc(p, "deck-r-shade", "deck-r", "mat2", (.3645, .16, -.3105), .112, (-122, .003), (-75, .022), (-34, .0235), (6, .003), high=.003)
    for side, x in (("l", -.2455), ("r", .5645)):
        d, a = f"deck-{side}", f"arm-{side}"
        disc(p, f"{d}-tower", d, "deck3", x, -.2095, (.131, .037, .0355), (.15, .0355, .0365), (.176, .024, .0235))
        line(p, f"{a}-tube", a, "arm", (x, .188, -.14, .0105), (x - .002, .188, -.24, .0118), (x + .003, .188, -.36, .0122), (x, .1865, -.468, .0112), role="body", under=1)
        line(p, f"{a}-weight", a, "arm2", (x, .188, -.186, .018), (x, .188, -.136, .0175))
        touch(p, f"{a}-head", a, "black", "z", (x, .176, -.472, .011, .012, 4), (x, .176, -.428, .0125, .014, 4))
    disc(p, "dial-l", "deck-l", "deck3", -.592, -.436, (.13, .022, .0225), (.148, .0195, .019), views=EP, role="texture")
    disc(p, "dial-r", "deck-r", "deck3", .218, -.437, (.13, .0225, .022), (.148, .019, .0195), views=EP, role="texture")
    disc(p, "adapter", "deck-l", "plat", -.592, -.18, (.13, .0195, .0195), (.143, .0185, .0185), views=(P_,), role="texture")

    body(p, "mixer", "mixer", "mixer", "x", (-.158, .08, -.312, .052, .182, 7), (.01, .08, -.3105, .052, .187, 7), (.159, .08, -.312, .052, .183, 7), views=(P_,), under=2)
    touch(p, "mixer-touch", "mixer", "mixer2", "x", (-.14, .132, -.482, .002, .006), (-.05, .1345, -.437, .004, .052), (.05, .1345, -.382, .004, .107), (.153, .132, -.33, .002, .158), views=(P_,))
    touch(p, "mixer-core", "mixer", "mixer3", "x", (.06, .1355, -.485, .002, .004), (.11, .138, -.464, .003, .026), (.152, .1355, -.423, .002, .066), views=(P_,))
    for name, x, z, ink in (("gain-1", -.095, -.258, "red"), ("gain-2", -.033, -.256, "red"), ("gain-3", .027, -.259, "red"), ("tone-1", -.093, -.313, "black"), ("tone-2", -.034, -.315, "black")):
        disc(p, f"knob-{name}", "mixer", ink, x, z, (.132, .0165, .0155), (.15, .0155, .0165), views=(P_,), role="texture")
    line(p, "knob-master", "mixer", "blue", (.109, .144, -.252, .012), (.112, .144, -.284, .0155), (.109, .144, -.322, .012), views=(P_,))
    for i, (x, z) in enumerate(((-.095, -.392), (-.034, -.414), (.027, -.398))):
        body(p, f"fader-{i + 1}", "mixer", "cap", "x", (x - .015, .142, z, .008, .0165, 5), (x + .015, .142, z, .008, .016, 5), views=(P_,), role="texture")
    disc(p, "crossfader-knob", "mixer", "pale", .012, -.464, (.133, .0175, .0165), (.151, .0155, .0165), views=EP, role="texture")

    for name, x in (("l", -.0755), ("r", .0755)):
        disc(p, f"cup-{name}", "phones", "cup", x, -.176, (.131, .041, .0405), (.15, .0445, .0435), (.172, .029, .0285), under=1)
        arc(p, f"cup-touch-{name}", "phones", "cup2", (x, .171, -.176), .0235, (-115, .002), (-60, .0125), (0, .002), high=.004)
    line(p, "headband", "phones", "band", (-.0755, .164, -.155, .01), (-.064, .162, -.104, .0135), (0, .162, -.0735, .0145), (.065, .162, -.106, .0135), (.0755, .164, -.155, .01), views=FP, under=1)

    body(p, "lid-top", "lid", "shell", "x", (-.643, .104, .28, .011, .229, 7), (-.2, .104, .2815, .011, .2322, 7), (.25, .104, .2788, .011, .2288, 7), (.644, .104, .28, .011, .231, 7), views=(P_,), under=2)
    body(p, "lid-near", "lid", "shell", "x", (-.644, .057, .0615, .057, .0105, 7), (.1, .0578, .061, .0565, .011, 7), (.645, .057, .0615, .057, .0105, 7), views=(E_,), under=2)
    body(p, "lid-far", "lid", "shell", "x", (-.644, .057, .4985, .057, .0105, 7), (.644, .057, .4985, .057, .0105, 7), views=())
    body(p, "lid-front", "lid", "shell", "z", (.6335, .057, .051, .0105, .057, 7), (.6345, .0578, .3, .011, .0565, 7), (.6335, .057, .509, .0105, .057, 7), views=(F_,), under=2)
    body(p, "lid-rear", "lid", "shell", "z", (-.6335, .057, .051, .0105, .057, 7), (-.6335, .057, .509, .0105, .057, 7), views=())
    body(p, "lid-lining", "lid", "foam", "x", (-.624, .086, .28, .011, .21, 7), (.624, .086, .28, .011, .21, 7), views=())
    body(p, "lid-rim-front", "lid", "alu", "z", (.635, .0112, .053, .011, .011, 5), (.636, .0115, .28, .012, .0112, 5), (.635, .0112, .507, .011, .011, 5), views=(F_,), role="texture")
    body(p, "lid-rim-near", "lid", "alu", "x", (-.642, .0112, .06, .011, .011, 5), (0, .0115, .059, .0112, .012, 5), (.642, .0112, .06, .011, .011, 5), views=(E_,), role="texture")
    touch(p, "lid-top-touch", "lid", "shell2", "x", (-.26, .1145, .06, .002, .003), (.05, .1165, .077, .003, .0225), (.32, .1165, .116, .003, .063), (.52, .1165, .184, .003, .13), (.632, .1145, .25, .002, .19), views=(P_,))
    touch(p, "lid-top-core", "lid", "shell3", "x", (.48, .117, .0615, .002, .003), (.57, .1195, .078, .003, .021), (.629, .117, .112, .002, .051), views=(P_,))
    touch(p, "lid-near-touch", "lid", "shell2", "x", (-.15, .026, .0505, .003, .003), (.2, .038, .0475, .015, .006), (.48, .0535, .0475, .0305, .006), (.638, .064, .0505, .0385, .003), views=(E_,))
    touch(p, "lid-front-touch", "lid", "shell2", "z", (.644, .026, .19, .003, .003), (.646, .0375, .34, .006, .0145), (.646, .056, .45, .006, .033), (.644, .064, .503, .003, .0385), views=(F_,))
    touch(p, "lid-tape", "lid", "tape", "x", (.3, .1205, .1235, .0015, .024, 6), (.41, .121, .1255, .002, .0275, 6), (.52, .1205, .123, .0015, .0245, 6), views=(P_,))
    touch(p, "torn-sticker", "lid", "bare", "x", (.005, .116, .405, .0015, .022, 3), (.055, .117, .414, .002, .044, 4), (.12, .116, .402, .0015, .026, 3), views=(P_,))
    line(p, "lid-scratch", "lid", "gl", (-.57, .1168, .115, .0026), (-.44, .1168, .15, .0026), (-.31, .1168, .135, .0026), views=(P_,), role="detail")

    for arm, side in (("x-a", 1), ("x-b", -1)):
        lay_arm(p, f"{arm}-tube", arm, "stand", (-.478, 0, 0, .0145, .0145, 4), (0, side * .001, 0, .0162, .0155, 4), (.478, 0, 0, .0145, .0145, 4))
        shift = -.0175 if arm == "x-b" else .0175
        line(p, f"{arm}-foot", arm, "stand", (-.478, 0, shift - .178, .0158), (-.4775, 0, shift, .0165), (-.478, 0, shift + .178, .0158), own=True, role="body")
        line(p, f"{arm}-rest", arm, "rubber", (.478, 0, shift - .176, .0145), (.4785, 0, shift, .0162), (.478, 0, shift + .176, .0145), own=True, role="body")
    lay_arm(p, "x-a-shade", "x-a", "stand2", (-.45, -.005, -.016, .008, .002, 2.5), (-.28, -.006, -.017, .0085, .0025, 2.5), (-.06, -.007, -.016, .002, .002, 2.5), views=(E_,), role="texture")
    body(p, "stand-disc", "stand", "stand", "z", (0, .1822, .308, .0495, .048, 2), (0, .1822, .324, .048, .0495, 2), views=(E_,), under=1)
    body(p, "stand-knob", "stand", "red", "z", (0, .1822, .222, .015, .0145, 2), (0, .1822, .25, .0165, .017, 2), role="texture")
    line(p, "stand-axle", "stand", "stand", (0, .1822, .24, .014), (0, .1822, .322, .014), views=FP)
    s.ground(E_, "ground", ROOT, [(-.72, 0.0), (-.1, .005), (.5, 0.0), (.86, -.02), (.4, -.055), (-.25, -.05), (-.62, -.03)])
    s.ground(F_, "ground", ROOT, [(-.58, 0.0), (-.3, .005), (-.06, 0.0), (0.0, -.018), (-.12, -.05), (-.32, -.052), (-.52, -.03)])
    s.ground(F_, "ground-lid", "lid", [(.05, 0.0), (.28, .005), (.5, 0.0), (.51, -.022), (.4, -.05), (.2, -.052), (.07, -.03)])
    s.ground(P_, "ground", ROOT, [(.2, -.52), (-.3, -.525), (.15, -.592), (.6, -.61), (.74, -.58), (.765, -.535), (.66, -.512)])
    s.ground(P_, "ground-lid", "lid", [(.656, .44), (.662, .28), (.656, .15), (.69, .12), (.75, .18), (.765, .3), (.73, .42)], z=30)
    s.ground(P_, "ground-stand", "stand", [(.51, .42), (.515, .28), (.51, .13), (.55, .11), (.595, .17), (.6, .3), (.575, .4)])


def s200(p):
    s = p.s
    body(p, "tray-floor", "case", "shell", "x", (-.64, .02, -.28, .019, .227, 5), (-.15, .02, -.277, .019, .235, 5), (.3, .02, -.282, .019, .2285, 5), (.642, .02, -.28, .019, .232, 5), views=(P_,))
    body(p, "tray-near", "case", "shell", "x", (-.64, .067, -.492, .066, .0175, 5), (.05, .066, -.494, .0655, .018, 5), (.643, .067, -.492, .066, .0175, 5), views=(E_,), under=2)
    body(p, "tray-far", "case", "shell", "x", (-.64, .067, -.068, .066, .0175, 5), (.642, .067, -.068, .066, .0175, 5), views=())
    body(p, "tray-front", "case", "shell", "z", (.6265, .067, -.508, .0175, .066, 5), (.6275, .066, -.28, .018, .0655, 5), (.6265, .067, -.052, .0175, .066, 5), views=(F_,), under=2)
    body(p, "tray-rear", "case", "shell", "z", (-.6235, .067, -.508, .0175, .066, 5), (-.6235, .067, -.052, .0175, .066, 5), views=())
    touch(p, "tray-near-touch", "case", "shell2", "x", (-.12, .022, -.506, .009, .006), (.2, .04, -.512, .028, .011), (.47, .058, -.512, .046, .011), (.632, .062, -.506, .046, .006), views=(E_,))
    touch(p, "tray-front-touch", "case", "shell2", "z", (.64, .022, -.31, .006, .009), (.646, .044, -.18, .011, .032), (.64, .062, -.065, .006, .046), views=(F_,))
    touch(p, "foam", "case", "foam", "x", (-.6, .043, -.106, .005, .028, 5), (0, .046, -.103, .007, .033, 5), (.6, .043, -.106, .005, .029, 5), views=(P_,))
    line(p, "leads", "case", "cable", (-.42, .062, -.106, .013), (-.16, .064, -.094, .0175), (.16, .064, -.107, .018), (.44, .062, -.095, .013), views=(P_,))
    for side, x, m in (("l", -.4, -.4455), ("r", .4, .3645)):
        d, t, a = f"deck-{side}", f"platter-{side}", f"arm-{side}"
        body(p, f"{d}-block", d, "deck", "x", (x - .215, .08, -.317, .05, .162, 5), (x, .08, -.315, .05, .17, 5), (x + .218, .08, -.317, .05, .165, 5), views=(P_,), role="texture", under=2)
        disc(p, f"{t}-disc", t, "mat", m, -.3105, (.13, .148, .15), (.146, .159, .154), (.162, .148, .15), under=1)
    touch(p, "deck-l-touch", "deck-l", "deck2", "x", (-.3, .128, -.468, .005, .009), (-.23, .136, -.43, .009, .044), (-.187, .128, -.365, .005, .1), views=(P_,))
    touch(p, "deck-r-touch", "deck-r", "deck2", "x", (.5, .128, -.465, .005, .009), (.575, .136, -.445, .009, .03), (.614, .128, -.395, .005, .075), views=(P_,))
    arc(p, "platter-l-print", "platter-l", "print", (-.4455, .163, -.3105), .052, (-35, .008), (35, .035), (105, .008), high=.006)
    arc(p, "platter-r-print", "platter-r", "print", (.3645, .163, -.3105), .052, (110, .008), (175, .035), (240, .008), high=.006)
    arc(p, "deck-l-shade", "deck-l", "mat2", (-.4455, .164, -.3105), .102, (-105, .006), (-45, .034), (12, .006), high=.008)
    arc(p, "deck-r-shade", "deck-r", "mat2", (.3645, .164, -.3105), .102, (-125, .006), (-62, .034), (-4, .006), high=.008)
    for side, x in (("l", -.2455), ("r", .5645)):
        a = f"arm-{side}"
        line(p, f"{a}-stroke", a, "arm", (x, .186, -.142, .027), (x, .186, -.23, .022), (x + .003, .186, -.36, .0195), (x, .186, -.462, .021), under=1)
        ball(p, f"deck-{side}-tower", f"deck-{side}", "arm2", x, .15, -.2095, .031, views=EF, role="texture")
    body(p, "mixer", "mixer", "mixer", "x", (-.152, .08, -.314, .051, .168, 5), (.0, .08, -.312, .051, .176, 5), (.153, .08, -.314, .051, .17, 5), views=(P_,), role="texture", under=2)
    touch(p, "mixer-touch", "mixer", "mixer2", "x", (-.12, .13, -.46, .006, .015), (.0, .139, -.405, .01, .073), (.142, .13, -.34, .006, .135), views=(P_,))
    line(p, "knobs", "mixer", "red", (-.098, .148, -.262, .012), (-.102, .148, -.325, .026), (-.097, .148, -.395, .012), views=(P_,))
    line(p, "faders", "mixer", "cap", (-.055, .148, -.432, .013), (.005, .148, -.441, .024), (.07, .148, -.436, .013), views=(P_,))
    for name, x in (("l", -.076), ("r", .076)):
        disc(p, f"cup-{name}", "phones", "cup2", x, -.184, (.131, .042, .042), (.152, .048, .047), (.174, .034, .034), role="texture")
    line(p, "headband", "phones", "cup", (-.074, .16, -.158, .014), (-.052, .16, -.108, .0225), (.052, .16, -.108, .0225), (.074, .16, -.158, .014), views=(P_,))
    body(p, "lid-top", "lid", "shell", "x", (-.64, .0955, .28, .0195, .227, 5), (-.2, .0955, .2825, .0195, .2345, 5), (.25, .0955, .278, .0195, .2285, 5), (.642, .0955, .28, .0195, .232, 5), views=(P_,), under=2)
    body(p, "lid-near", "lid", "shell", "x", (-.64, .057, .068, .057, .0175, 5), (.0, .058, .066, .056, .018, 5), (.643, .057, .068, .057, .0175, 5), views=(E_,), under=2)
    body(p, "lid-far", "lid", "shell", "x", (-.64, .057, .492, .057, .0175, 5), (.642, .057, .492, .057, .0175, 5), views=())
    body(p, "lid-front", "lid", "shell", "z", (.6265, .057, .052, .0175, .057, 5), (.6275, .058, .28, .018, .056, 5), (.6265, .057, .508, .0175, .057, 5), views=(F_,), under=2)
    body(p, "lid-rear", "lid", "shell", "z", (-.6235, .057, .052, .0175, .057, 5), (-.6235, .057, .508, .0175, .057, 5), views=())
    touch(p, "lid-top-touch", "lid", "shell2", "x", (-.1, .114, .068, .005, .01), (.22, .119, .102, .007, .046), (.48, .119, .163, .007, .107), (.624, .114, .215, .005, .152), views=(P_,))
    touch(p, "lid-near-touch", "lid", "shell2", "x", (-.05, .018, .054, .009, .006), (.35, .037, .048, .027, .011), (.632, .054, .054, .042, .006), views=(E_,))
    touch(p, "lid-front-touch", "lid", "shell2", "z", (.64, .018, .25, .006, .009), (.646, .037, .39, .011, .027), (.64, .054, .496, .006, .042), views=(F_,))
    touch(p, "lid-tape", "lid", "tape", "x", (.285, .124, .13, .004, .03, 4), (.36, .126, .135, .006, .036, 4), (.43, .124, .13, .004, .03, 4), views=(P_,))
    for arm in ("x-a", "x-b"):
        lay_arm(p, f"{arm}-tube", arm, "stand", (-.47, 0, 0, .0165, .024, 3), (0, 0, 0, .0195, .028, 3), (.47, 0, 0, .0165, .024, 3), role="texture")
        shift = -.0175 if arm == "x-b" else .0175
        line(p, f"{arm}-foot", arm, "stand", (-.472, 0, shift - .176, .0175), (-.472, 0, shift, .0205), (-.472, 0, shift + .176, .0175), own=True)
        line(p, f"{arm}-rest", arm, "rubber", (.478, 0, shift - .174, .0155), (.478, 0, shift, .0175), (.478, 0, shift + .174, .0155), own=True)
    body(p, "stand-hub", "stand", "stand2", "z", (0, .1822, .234, .036, .035, 2), (0, .1822, .28, .045, .044, 2), (0, .1822, .326, .036, .035, 2), role="texture")
    s.ground(E_, "ground", ROOT, [(-.78, 0.0), (0.0, .008), (.55, 0.0), (.95, -.035), (.3, -.105), (-.4, -.09), (-.68, -.05)])
    s.ground(F_, "ground", ROOT, [(-.62, 0.0), (-.3, .008), (-.06, 0.0), (.02, -.03), (-.12, -.095), (-.34, -.1), (-.55, -.05)])
    s.ground(F_, "ground-lid", "lid", [(.05, 0.0), (.28, .008), (.5, 0.0), (.52, -.04), (.4, -.095), (.2, -.1), (.06, -.05)])
    s.ground(P_, "ground", ROOT, [(.1, -.522), (-.2, -.53), (.25, -.64), (.68, -.65), (.82, -.61), (.85, -.55), (.66, -.515)])
    s.ground(P_, "ground-lid", "lid", [(.656, .44), (.664, .3), (.656, .18), (.72, .15), (.82, .2), (.835, .31), (.77, .42)], z=30)
    s.ground(P_, "ground-stand", "stand", [(.52, .42), (.526, .28), (.52, .14), (.57, .12), (.615, .18), (.62, .3), (.59, .4)])


def s500(p):
    s = p.s
    body(p, "tray", "case", "shell", "x", (-.64, .0635, -.28, .063, .222, 4), (-.2, .0645, -.276, .0645, .2385, 4), (.25, .0635, -.283, .0635, .2275, 4), (.648, .0635, -.28, .063, .2335, 4), under=2)
    touch(p, "tray-near-touch", "case", "shell2", "x", (.02, .036, -.496, .018, .016), (.34, .055, -.505, .042, .022), (.63, .064, -.494, .048, .012), views=(E_,))
    touch(p, "tray-front-touch", "case", "shell2", "z", (.632, .036, -.25, .012, .018), (.644, .058, -.15, .018, .044), (.63, .064, -.07, .01, .046), views=(F_,))
    for side, m, x in (("l", -.4455, -.41), ("r", .3645, .4)):
        d, t, a = f"deck-{side}", f"platter-{side}", f"arm-{side}"
        body(p, f"{d}-block", d, "deck", "x", (x - .2, .1, -.29, .031, .17, 4), (x, .1, -.286, .0325, .19, 4), (x + .2, .1, -.29, .031, .172, 4), views=(P_,), role="texture", under=2)
        disc(p, f"{t}-disc", t, "mat", m, -.3105, (.124, .142, .146), (.138, .154, .148), (.152, .143, .14), role="texture")
        line(p, f"{a}-stroke", a, "arm", (m + .2, .172, -.17, .031), (m + .2, .172, -.31, .03), (m + .2, .172, -.44, .027), under=1)
    touch(p, "platter-l-drop", "platter-l", "mat2", "x", (-.455, .152, -.385, .004, .02), (-.4, .156, -.37, .004, .05), (-.345, .152, -.335, .004, .035), views=(P_,), solid=False)
    touch(p, "platter-r-drop", "platter-r", "mat2", "x", (.33, .152, -.39, .004, .018), (.39, .156, -.378, .004, .046), (.455, .152, -.34, .004, .04), views=(P_,), solid=False)
    body(p, "mixer", "mixer", "mixer2", "x", (-.125, .1, -.3, .036, .145, 3), (.0, .101, -.292, .038, .185, 3), (.13, .1, -.3, .036, .15, 3), views=(P_,), role="texture", under=1)
    body(p, "lid", "lid", "shell", "x", (-.64, .0575, .28, .057, .222, 4), (-.25, .0585, .284, .058, .238, 4), (.2, .0575, .277, .0575, .2275, 4), (.648, .0575, .28, .057, .2335, 4), role="texture", under=2)
    touch(p, "lid-top-touch", "lid", "shell2", "x", (.05, .108, .1, .012, .032), (.36, .118, .15, .018, .09), (.62, .106, .205, .01, .125), views=(P_,))
    touch(p, "lid-front-touch", "lid", "shell2", "z", (.632, .034, .3, .012, .018), (.644, .052, .41, .018, .04), (.63, .058, .49, .01, .042), views=(F_,))
    for arm, w in (("x-a", .0175), ("x-b", -.0175)):
        lay_arm(p, f"{arm}-stroke", arm, "stand", (-.482, 0, w, .017, .16, 4), (-.448, 0, w, .021, .168, 4), (-.415, 0, w * .4, .021, .05, 4), (-.1, 0, 0, .023, .04, 4), (.415, 0, w * .4, .019, .05, 4), (.45, 0, w, .0175, .168, 4), (.484, 0, w, .0155, .16, 4), role="texture")
    s.ground(E_, "ground", ROOT, [(-.85, 0.0), (0.0, .015), (.6, 0.0), (1.1, -.08), (.2, -.2), (-.65, -.12)])
    s.ground(F_, "ground", ROOT, [(-.7, 0.0), (-.3, .015), (-.05, 0.0), (.02, -.08), (-.25, -.19), (-.58, -.12)])
    s.ground(F_, "ground-lid", "lid", [(.05, 0.0), (.28, .015), (.5, 0.0), (.52, -.06), (.3, -.125), (.08, -.07)])
    s.ground(P_, "ground", ROOT, [(.0, -.53), (.3, -.73), (.8, -.72), (.95, -.6), (.66, -.52)])
    s.ground(P_, "ground-lid", "lid", [(.66, .46), (.668, .2), (.8, .16), (.95, .25), (.9, .42)], z=30)
    s.ground(P_, "ground-stand", "stand", [(.52, .4), (.525, .16), (.58, .14), (.625, .28), (.6, .38)])


SHEETS = [
    (50, s50,
     [("Two dark discs on white decks with a dark mixer between them, sunk in a pale grey tray with a bright edge; the slipmats carry a rubbed red print and a sepia crescent, the long S-shaped arms lie in blue-grey on the right of each deck. Behind them the lid as a pale wash whose dark touch swells to the lower right, on it the flat X of the stand.",
       "Zwei dunkle Scheiben auf weißen Laufwerken, dazwischen ein dunkles Mischpult, versenkt in einer hellgrauen Wanne mit heller Kante; die Filzmatten tragen einen abgeriebenen roten Druck und eine Sichel in Sepia, die langen, s-förmigen Tonarme liegen blaugrau rechts auf jedem Laufwerk. Dahinter der Deckel als helle Lavierung, deren dunkler Tupfer nach rechts unten anschwillt, darauf das flache X des Ständers."),
      ("Envelope 1.31 x 1.03 x 0.25 m. Tonearms are painted 14 mm wide instead of 10 mm, knobs 20 mm instead of 16 mm, leads 15 mm instead of 8 mm, the edge profile 17 mm high instead of 12 mm.",
       "Hülle 1,31 x 1,03 x 0,25 m. Tonarme sind 14 mm breit gemalt statt 10 mm, Knöpfe 20 mm statt 16 mm, Leitungen 15 mm statt 8 mm, das Kantenprofil 17 mm hoch statt 12 mm."),
      ("Strobe dots are seven pencil ticks per rim; the start buttons are one cool touch; the bays read through one blue foam field. Traces: missing knob with bare shaft, pale odd crossfader knob, empty adapter seat, polished rims, worn rings, dented profile, sticker ghosts, tape strip, scratches.",
       "Stroboskoppunkte sind sieben Bleistiftstriche je Rand; die Starttasten sind ein kühler Tupfer; die Fächer lesen sich als ein blaues Schaumstofffeld. Spuren: fehlender Knopf mit nackter Achse, heller fremder Crossfader-Knopf, leerer Adaptersitz, polierte Ränder, abgenutzte Ringe, verbeultes Profil, Aufkleberschatten, Klebeband, Kratzer."),
      ("Feet and rubber base of the turntables, armrest, meters, hinge sockets, rivets.", "Füße und Gummisockel der Plattenspieler, Armablage, Pegelanzeigen, Scharnierbuchsen, Nieten.")],
     [("A hollow tray and a hollow lid of soft plates, blue foam on the floor and an open cable channel; decks, discs, mats, arms and every knob are bodies of their own, every second wash is a thin body on the shadow side.",
       "Eine hohle Wanne und ein hohler Deckel aus weichen Platten, blauer Schaumstoff auf dem Boden und ein offener Kabelkanal; Laufwerke, Scheiben, Matten, Arme und jeder Knopf sind eigene Körper, jede zweite Lavierung ist ein dünner Körper auf der Schattenseite."),
      ("As the 1:50 drawing; second-wash bodies stand 1 to 4 mm proud, so that the shut lid clears the arms.", "Wie die Zeichnung 1:50; die Körper der zweiten Lavierung stehen 1 bis 4 mm vor, damit der geschlossene Deckel über den Armen frei bleibt."),
      ("The sepia crescent belongs to the deck and stays while the print, the worn ring and the strobe ticks turn with the platter.", "Die Sichel in Sepia gehört zum Laufwerk und bleibt stehen, während Druck, abgenutzter Ring und Stroboskopstriche sich mit dem Teller drehen."),
      ("The ground wash (paint on the paper).", "Die Bodenlavierung (Farbe auf dem Papier).")]),
    (100, s100,
     [("A bigger brush: the disc with one red crescent and one sepia crescent, the arm as a single stroke with a dark weight, five knob beads and three white faders on the dark mixer, two round headphone blots with their bow.",
       "Ein größerer Pinsel: die Scheibe mit einer roten Sichel und einer Sichel in Sepia, der Arm als ein Strich mit dunklem Gewicht, fünf Knopfperlen und drei weiße Fader auf dem dunklen Mischpult, zwei runde Flecken der Kopfhörer mit ihrem Bügel."),
      ("Envelope 1.31 x 1.03 x 0.25 m. Tonearms are 24 mm wide, knob beads 33 mm, leads 31 mm, the edge profile 22 mm, stand tubes 30 to 33 mm.", "Hülle 1,31 x 1,03 x 0,25 m. Tonarme sind 24 mm breit, Knopfperlen 33 mm, Leitungen 31 mm, das Kantenprofil 22 mm, die Rohre des Ständers 30 bis 33 mm."),
      ("Four knob rows are two, the row with the missing knob ends early; three master knobs are one blue stroke; two leads are one; latches and handle are single touches without a line; sleeves run over the whole bar.", "Vier Knopfreihen sind zwei, die Reihe mit dem fehlenden Knopf endet früher; drei Summenknöpfe sind ein blauer Strich; zwei Leitungen sind eine; Verschlüsse und Griff sind einzelne Tupfer ohne Linie; die Gummihüllen laufen über den ganzen Holm."),
      ("Ball corners, target lights, pitch faders, start buttons, strobe ticks, inventory label, dent, headphone lead.", "Kugelecken, Nadellichter, Tonhöhenregler, Starttasten, Stroboskopstriche, Inventaretikett, Delle, Kopfhörerkabel.")],
     [("The hollow tray keeps its rim, foam floor and cable channel; discs are swelling round bodies, arms single tapering strokes.", "Die hohle Wanne behält Rand, Schaumstoffboden und Kabelkanal; die Scheiben sind schwellende runde Körper, die Arme einzelne, sich verjüngende Striche."),
      ("As the 1:100 drawing; case walls 21 mm thick, second washes 3 to 8 mm proud.", "Wie die Zeichnung 1:100; Wände des Case 21 mm dick, zweite Lavierungen 3 bis 8 mm vorstehend."),
      ("Cabinet, base and feet of a turntable are one block; pad and shell of a headphone cup are one body.", "Gehäuse, Sockel und Füße eines Plattenspielers sind ein Block; Polster und Schale einer Kopfhörermuschel sind ein Körper."),
      ("Dividers between the bays, the ground wash.", "Trennwände zwischen den Fächern, die Bodenlavierung.")]),
    (200, s200,
     [("One wash per mass: tray, two dark discs on bare paper, the mixer with one red and one white dash, two headphone blots, the lid with one dark swell, the X as two brush lines.", "Eine Lavierung je Masse: Wanne, zwei dunkle Scheiben auf leerem Papier, das Mischpult mit einem roten und einem weißen Strich, zwei Flecken der Kopfhörer, der Deckel mit einer dunklen Schwellung, das X als zwei Pinselstriche."),
      ("Envelope 1.31 x 1.03 x 0.25 m. Tonearms are 40 to 54 mm wide, stand tubes 33 to 56 mm, case walls 35 mm, the lead 36 mm.", "Hülle 1,31 x 1,03 x 0,25 m. Tonarme sind 40 bis 54 mm breit, Rohre des Ständers 33 bis 56 mm, Wände des Case 35 mm, die Leitung 36 mm."),
      ("Disc and slipmat are one dark wash with a red touch that still shows the turning; weight, tube and head of the arm are one stroke; knobs are one red dash, faders one white dash.", "Teller und Filzmatte sind eine dunkle Lavierung mit einem roten Tupfer, der die Drehung noch zeigt; Gewicht, Rohr und Kopf des Arms sind ein Strich; die Knöpfe sind ein roter, die Fader ein weißer Strich."),
      ("Edge profile, latches, handles, adapter, dials, stickers, scratches, every pencil detail.", "Kantenprofil, Verschlüsse, Griffe, Adapter, Drehregler, Aufkleber, Kratzer, jedes Bleistiftdetail.")],
     [("Tray still open with blue foam and one lead in the channel, blocks and discs as pillows, the stand as two flat strokes round a dark hub.", "Die Wanne bleibt offen mit blauem Schaumstoff und einer Leitung im Kanal, Blöcke und Scheiben als Kissen, der Ständer als zwei flache Striche um eine dunkle Nabe."),
      ("As the 1:200 drawing; second washes 8 to 20 mm proud.", "Wie die Zeichnung 1:200; zweite Lavierungen 8 bis 20 mm vorstehend."),
      ("Each turntable is one block with one disc and one arm.", "Jeder Plattenspieler ist ein Block mit einer Scheibe und einem Arm."),
      ("Lining of the lid, the ground wash.", "Auskleidung des Deckels, die Bodenlavierung.")]),
    (500, s500,
     [("Two pale blots side by side: one with two dark discs on bare paper and a dark drop between them, one with a flat X; a dark drop on each shadow side and a blue dash on the ground.", "Zwei helle Flecken nebeneinander: einer mit zwei dunklen Scheiben auf leerem Papier und einem dunklen Tropfen dazwischen, einer mit einem flachen X; je ein dunkler Tropfen auf der Schattenseite und ein blauer Strich am Boden."),
      ("Envelope 1.31 x 1.03 x 0.25 m. Tonearms are 54 to 62 mm wide, stand strokes 35 to 80 mm.", "Hülle 1,31 x 1,03 x 0,25 m. Tonarme sind 54 bis 62 mm breit, Striche des Ständers 35 bis 80 mm."),
      ("Only the tray keeps the pencil; each disc keeps one sepia drop that turns with it; tube and bars of a stand arm one stroke that spreads at both ends.", "Nur die Wanne behält den Bleistift; jede Scheibe behält einen Tropfen in Sepia, der sich mit ihr dreht; Rohr und Holme eines Ständerarms ein Strich, der sich an beiden Enden verbreitert."),
      ("Headphones, cable channel, leads, knobs, faders, hub, tape, every trace of use.", "Kopfhörer, Kabelkanal, Leitungen, Knöpfe, Fader, Nabe, Klebeband, jede Gebrauchsspur.")],
     [("Two flat pillows with discs, arms and strokes on top; the dark drops are bodies of their own.", "Zwei flache Kissen mit Scheiben, Armen und Strichen darauf; die dunklen Tropfen sind eigene Körper."),
      ("As the 1:500 drawing; second washes 15 to 30 mm proud.", "Wie die Zeichnung 1:500; zweite Lavierungen 15 bis 30 mm vorstehend."),
      ("The tray is closed, as the bays are smaller than a drop of the brush.", "Die Wanne ist geschlossen, denn die Fächer sind kleiner als ein Tropfen des Pinsels."),
      ("The drops on the discs, the hollow of the lid, the ground wash.", "Die Tropfen auf den Scheiben, der Hohlraum des Deckels, die Bodenlavierung.")])]
if __name__ == "__main__":
    for scale, artist, drawn, modelled in SHEETS:
        page = Garden(PATH, scale, INK)
        artist(page)
        keys = ("essence", "proportions", "simplified", "omitted")
        page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
