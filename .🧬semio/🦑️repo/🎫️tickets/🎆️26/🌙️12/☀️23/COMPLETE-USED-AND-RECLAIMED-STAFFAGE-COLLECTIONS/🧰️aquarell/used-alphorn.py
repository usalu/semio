"""🏔️ Used three-part alphorn taken apart on two notched bearers, in aquarell at 1:50, 1:100, 1:200 and 1:500: the rattan binding in pale ochre with a full ochre touch, the bare spruce of the bell in pale sienna round a dark throat, brass in ochre and sienna, the rubbed flower band in alizarin, the raw bearers in old-timber sienna. Every number is placed by hand."""
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, ALL, text, cut, flowing, lathe, soft
from garden import Garden, orient
from c_kit import IDENT, zof

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🪑️objects/used-alphorn", "floor"
EP, EF, E1, F1, P1 = (E_, P_), (E_, F_), (E_,), (F_,), (P_,)
INK = {"cane": ("rattan-binding", "yellow-ochre-pale", .9), "cane2": ("rattan-binding", "yellow-ochre", .7), "light": ("rattan-binding", "paper", .95),
       "wood": ("spruce-oiled", "burnt-sienna-pale", .85), "wood2": ("spruce-oiled", "burnt-sienna", .65), "deep": ("spruce-oiled", "sepia", .5), "bare": ("spruce-oiled", "neutral-tint-pale", .9),
       "brass": ("brass-tarnished", "yellow-ochre", .8), "brass2": ("brass-tarnished", "burnt-sienna", .65), "green": ("brass-tarnished", "sap-green", .65), "bore": ("brass-tarnished", "sepia", .5),
       "maple": ("maple-turned", "burnt-sienna-pale", .9), "maple2": ("maple-turned", "burnt-sienna", .65),
       "tape": ("linen-tape", "paper", .95), "tape2": ("linen-tape", "neutral-tint-pale", .8), "paint": ("paint-worn", "alizarin-pale", .85), "paint2": ("paint-worn", "alizarin", .65), "rub": ("paint-worn", "paper", .95),
       "raw": ("softwood-raw", "burnt-sienna-pale", .8), "raw2": ("softwood-raw", "burnt-sienna", .6),
       "g": ("rattan-binding", "graphite", .35), "gw": ("spruce-oiled", "graphite", .35), "gt": ("linen-tape", "graphite", .35), "gs": ("softwood-raw", "graphite", .35)}
NOTES = text("Used alphorn taken apart on two notched bearers, painted wet: the rattan binding is a pale ochre wash with a full ochre touch along the shadow side, the bare spruce of the bell a pale sienna flare round a sienna and sepia throat, the brass of the joints full ochre with sienna tarnish, the rubbed flower band a pale alizarin ring; drawn from the rig and dimensions of the realistic asset.",
             "Gebrauchtes Alphorn, zerlegt auf zwei gekerbten Lagerhölzern, nass gemalt: die Peddigrohrwicklung ist eine helle Ockerlavierung mit vollem Ockerstrich an der Schattenseite, die blanke Fichte des Bechers ein heller Sienakelch um einen Schlund in Siena und Sepia, das Messing der Verbindungen voller Ocker mit angelaufener Siena, das abgeriebene Blumenband ein heller Alizarinring; gezeichnet nach Rig und Maßen des realistischen Modells.")

ZHAND, ZMID, ZBELL, ZFOOT, ZCUP, ZBEAR = (2, 3, 2), (3, 4.3, 3), (5, 6, 5), (4.8, 5.5, 1.6), (8, 9, 7), (6.5, 2, 1)
WHERE = {"low": (-.48, -.48, .46, .46), "side": (.45, -.5, .65, .45), "under": (-.5, .3, .53, .6), "belly": (-.55, 0, .5, .72), "right": (.5, .5, .52, .52)}
PROUD = {50: .08, 100: .14, 200: .3, 500: .34}


def up(z, by=.1):
    """🪜 The paint order `by` over `z`."""
    return tuple(v + by for v in z)


def rear(z, by=.06):
    """🪜 Just over `z` from the side and from above, under it from ahead."""
    return z[0] + by, z[1] - .1, z[2] + by


def axis(bone, s, v, n):
    """🧭 A place on the horn: `s` along the centre line, `v` off it upward, `n` off it to the side; the bell tube bends by 60 degrees at 0.30 m radius behind s = 0.636."""
    if bone != "bell" or s <= .636: return (s, v, n), 0
    a = (s - .636) / .3
    return (.636 + (.3 + n) * math.sin(a), v, -.3 + (.3 + n) * math.cos(a)), a


def run(p, id, bone, ink, z, *rings, views=ALL, solid=True, role="body", under=(), steps=2):
    """🖌️ One stroke along a tube through hand-placed rings (s, v, n, half height, half width), the same in the drawing and in the model."""
    material, swatch, tone = p.palette[ink]
    placed = []
    for s, v, n, rv, rn in flowing(list(rings), steps):
        at, a = axis(bone, s, v, n)
        placed.append((at, max(rv, .0005), max(rn, .0005), [board.r(c) for c in orient([[0, math.sin(a), math.cos(a)], [1, 0, 0], [0, math.cos(a), -math.sin(a)]])]))
    sections = [{"at": [board.n(c) for c in at], "rx": board.n(rv), "ry": board.n(rn), "rotation": q} for at, rv, rn, q in placed]
    lay = lambda name, view, colour, depth, order, part: p.s._add(view, {"id": name, "bone": bone, "role": part, "z": order, "filled": True, "tone": depth, "swatch": colour, "kind": "loft", "sections": [dict(q) for q in sections]})
    for view in under:
        for k in range(2): lay(f"{id}-paper{k}", view, "paper", .95, zof(z, view) - .05, "texture")
    for view in views: lay(id, view, swatch, tone, zof(z, view), role)
    if solid:
        form = soft(id, bone, material, swatch, [(*at, rv, rn) for at, rv, rn, _ in placed], role=role, tone=tone, limb=False)
        for section, (*_, q) in zip(form["sections"], placed): section["rotation"] = q
        p.add(form)


def tube(p, id, bone, ink, z, *rings, **more):
    """🎋 A round stroke through hand-placed (s, radius) pairs."""
    run(p, id, bone, ink, z, *[(s, 0, 0, r, r) for s, r in rings], **more)


def touch(p, id, bone, ink, z, where, *rings, views=ALL, solid=True, **more):
    """💧 A second wash lying on a tube: `where` round it, hand-placed (s, radius of the tube there, breadth of the brush 0 to 1); both ends are round like the tip of the brush; the model carries it a little prouder at the coarser scales."""
    v, n, rv, rn = WHERE[where]
    placed, size = [], rings[-1][0] - rings[0][0]
    for t in (-1, -.97, -.88, -.7, -.45, -.15, .15, .45, .7, .88, .97, 1):
        s = rings[0][0] + size * (t + 1) / 2
        q = next(q for q in range(len(rings) - 1) if s <= rings[q + 1][0] + 1e-9)
        (s0, r0, b0), (s1, r1, b1) = rings[q], rings[q + 1]
        k = (s - s0) / (s1 - s0)
        r, b = r0 + (r1 - r0) * k, (b0 + (b1 - b0) * k * k * (3 - 2 * k)) * (1 - abs(t) ** (2.4 if size < .15 else 5)) ** .5
        placed.append((s, v * r, n * r, rv * r * b, rn * r * b))
    run(p, id, bone, ink, z, *placed, role="texture", steps=0, views=views, solid=False, **more)
    lift = PROUD[p.s.scale] if where in ("low", "side", "under") else 0
    if solid: run(p, id, bone, ink, z, *[(s, a + math.copysign(lift, a) * c / rv * .7, q + math.copysign(lift, q) * d / rn * .7, c, d) for s, a, q, c, d in placed], role="texture", steps=0, views=())


def turned(p, id, bone, ink, profile, role="body"):
    """🏺 A turned body of the model, hollow where the profile says so."""
    material, swatch, tone = p.palette[ink]
    p.add(lathe(id, bone, material, swatch, profile, [1, 0, 0], (0, 0, 0), role=role, tone=tone))


def pen(p, id, bone, ink, z, r, *points, views=EP):
    """✏️ A pencil stroke through places (s, v, n) on a tube."""
    material, swatch, tone = p.palette[ink]
    p.tube(id, bone, [(*axis(bone, *q)[0], r, r) for q in points], swatch, material, tone, z, role="detail", tips=False, views=views)


def turn_of_cane(p, id, bone, z, s, r, lean, pen_r=.0013, ink="g"):
    """🧵 One turn of the binding as two leaning pencil arcs: one over the side that faces the viewer, one over the crown."""
    for view, tag, start, stop in ((E1, "", -72, 66), (P1, "-crown", 24, 160)):
        arc = [start + (stop - start) * i / 6 for i in range(7)]
        pen(p, id + tag, bone, ink, z, pen_r, *[(s + lean * i / 6, r * math.sin(math.radians(a)), -r * math.cos(math.radians(a))) for i, a in enumerate(arc)], views=view)


def mouth(p, z, u, r, deep, throat=None):
    """🕳️ The open bell of the drawing: the pale inside, then the hand-placed touches (offset towards the throat, up, half width, half height) as each view looks into it."""
    run(p, "mouth", "bell-cup", "wood", z, (u - .001, 0, 0, r, r), (u + .001, 0, 0, r, r), role="texture", under=ALL, solid=False, steps=0)
    for k, (name, ink, form) in enumerate((("mouth-deep", "wood2", deep), ("mouth-throat", "deep", throat))):
        if form:
            off, v, wide, high = form
            for view, side in ((E_, -1), (F_, 1), (P_, -1)): run(p, name, "bell-cup", ink, up(z, .1 + .1 * k), (u + .001 + .001 * k, v, side * off, high, wide), (u + .002 + .001 * k, v, side * off, high, wide), role="texture", views=(view,), solid=False, steps=0)


def bearer(p, name, x, end, face, top, z=ZBEAR, role="body", views=ALL):
    """🪵 One bearer: its hand-drawn end (x, y), face (z, y) and top (x, z), and the sawn timber of the model with its notches."""
    s = p.s
    for view, outline in zip(ALL, (end, face, top)):
        if view not in views: continue
        if view == E_:
            for k in range(2): s.glaze(view, f"{name}-paper{k}", name, outline, "paper", .95, zof(z, view) - .05)
        s.wash(view, name, name, outline, "burnt-sienna-pale", .8, zof(z, view), role=role)
    half = (max(q[0] for q in end) - min(q[0] for q in end)) / 2
    p.add(cut(name, name, "softwood-raw", "burnt-sienna-pale", [(q[1], q[0]) for q in face], "yz", -half, half, role=role, tone=.8))


def shade(p, id, name, x, end=None, face=None, top=None, half=.025, proud=.003, back=-.01, high=.09, z=ZBEAR):
    """🌊 The second touch on the faces of a bearer, drawn in the view that shows the face flat and laid on the model as a thin swayed skin."""
    for view, tag, outline in ((E_, "end", end), (F_, "face", face), (P_, "top", top)):
        if outline is None: continue
        if tag != "top": outline = [(*q, K) if q[1] < .009 or q[1] == max(o[1] for o in outline) else q for q in outline]
        p.s.glaze(view, f"{id}-{tag}", name, outline, "burnt-sienna", .6, zof(z, view) + .1)
        flat = [q[:2] for q in outline]
        form = {"end": lambda: ([(a - x, b) for a, b in flat], "xy", back - proud, back + .002), "face": lambda: ([(b, a) for a, b in flat], "yz", half - .002, half + proud), "top": lambda: ([(b, a - x) for a, b in flat], "zx", high - .002, high + proud)}[tag]()
        p.add(cut(f"{id}-{tag}", name, "softwood-raw", "burnt-sienna", *form, role="texture", tone=.6))


def foot(p, ink, *slices, role="body", **more):
    """👣 The wedge under the bend through hand-placed slices (away from the tube, along it, half length, half thickness)."""
    material, swatch, tone = p.palette[ink]
    sections = [(u, 0, w, a, b, 6) for w, u, a, b in slices]
    id = more.get("id", "foot")
    p._loft(id, "foot", sections, IDENT, swatch, tone, more.get("z", ZFOOT), role, more.get("views", ALL))
    p.add(soft(id, "foot", material, swatch, sections, rot=IDENT, role=role, tone=tone))


def s50(p):
    s = p.s
    run(p, "mouthpiece", "mouthpiece", "maple", up(ZHAND, .3), *[(u, 0, 0, r, r) for u, r in ((-.055, .0152), (-.046, .0163), (-.036, .0158), (-.024, .011), (-.012, .0086), (.004, .0076))], solid=False)
    turned(p, "mouthpiece", "mouthpiece", "maple", [(-.042, 0), (-.043, .0092), (-.055, .0096), (-.055, .0148), (-.051, .0162), (-.036, .016), (-.024, .011), (-.012, .0086), (.03, .0074), (.03, 0)])
    tube(p, "mouthpiece-lip", "mouthpiece", "maple2", up(ZHAND, .4), (-.0525, .0163), (-.0445, .0165), steps=0, role="texture")

    tube(p, "hand-cane-a", "hand", "cane", rear(ZHAND, 0), (.03, .0182), (.14, .0191), (.29, .0193), (.42, .0204), under=ALL)
    tube(p, "hand-grip", "hand", "bare", rear(ZHAND, .02), (.408, .0166), (.47, .0177), (.532, .0174), role="texture", under=EP)
    tube(p, "hand-cane-b", "hand", "cane", up(ZHAND, .04), (.52, .0207), (.7, .0212), (.92, .0228), (1.12, .0237), under=ALL)
    tube(p, "hand-mouth-brass", "hand", "brass", rear(ZHAND), (0, .0168), (.031, .0172), role="texture", steps=0, under=EP)
    tube(p, "hand-end-brass", "hand", "brass", up(ZHAND, .3), (1.115, .0238), (1.18, .0228), role="texture", steps=0, under=EP)
    run(p, "hand-tenon", "hand", "brass2", up(ZHAND, .4), (1.18, 0, 0, .0148, .0148), (1.23, 0, 0, .0148, .0148), role="texture", steps=0, solid=False, under=ALL)
    turned(p, "hand-tenon", "hand", "brass2", [(1.19, 0), (1.19, .0125), (1.23, .0125), (1.23, .0149), (1.17, .0149), (1.17, 0)], role="texture")
    tube(p, "hand-bore", "hand", "bore", up(ZHAND, .5), (1.191, .0118), (1.2305, .0118), role="texture", steps=0, views=F1, solid=False)
    turned(p, "hand-bore", "hand", "bore", [(1.189, 0), (1.189, .0126), (1.194, .0126), (1.194, 0)], role="texture")
    touch(p, "hand-low-a", "hand", "cane2", up(ZHAND, .1), "low", (.05, .0185, .35), (.14, .019, .9), (.27, .0193, .75), (.39, .0202, .3), views=E1)
    touch(p, "hand-low-b", "hand", "cane2", up(ZHAND, .1), "low", (.55, .0207, .3), (.72, .0213, .85), (.9, .0227, 1), (1.09, .0236, .6), views=E1)
    touch(p, "hand-side-a", "hand", "cane2", up(ZHAND, .1), "side", (.07, .0186, .3), (.2, .0192, .95), (.38, .0202, .5), views=P1)
    touch(p, "hand-side-b", "hand", "cane2", up(ZHAND, .1), "side", (.6, .0209, .4), (.78, .0216, .9), (1.0, .0232, 1), (1.1, .0237, .45), views=P1)
    touch(p, "grip-rub", "hand", "wood2", up(ZHAND, .12), "low", (.43, .0168, .3), (.475, .0177, .8), (.515, .0174, .3), views=EP)
    for k, (a, b, v, n) in enumerate(((.418, .447, .011, -.0145), (.419, .438, -.004, -.0178), (.523, .492, .0135, -.012), (.522, .503, .002, -.018))): pen(p, f"fray-{k + 1}", "hand", "gw", up(ZHAND, .2), .0011, (a, v, n), ((a + b) / 2, v + .002, n - .0008), (b, v - .001, n + .0006))
    for k, (at, r, lean) in enumerate(((.095, .0189, .007), (.235, .0195, .009), (.34, .0199, .006), (.63, .0212, .009), (.83, .0222, .007), (1.03, .0234, .01))): turn_of_cane(p, f"hand-turn-{k + 1}", "hand", up(ZHAND, .15), at, r, lean)

    tube(p, "middle-cane-a", "middle", "cane", rear(ZMID, 0), (.05, .0254), (.2, .0268), (.42, .0278), (.6, .0296), under=ALL)
    tube(p, "middle-cane-b", "middle", "cane", up(ZMID, .02), (.67, .0301), (.82, .0314), (1.0, .0321), (1.14, .0336), under=ALL)
    tube(p, "middle-tape", "middle", "tape", rear(ZMID), (.6, .031), (.632, .0318), (.672, .0314), under=EP)
    touch(p, "tape-low", "middle", "tape2", up(ZMID, .12), "low", (.608, .031, .5), (.638, .0318, 1), (.665, .0314, .6), views=E1)
    touch(p, "tape-side", "middle", "tape2", up(ZMID, .12), "side", (.606, .031, .6), (.64, .0318, .95), (.664, .0314, .4), views=P1)
    turn_of_cane(p, "tape-turn-1", "middle", up(ZMID, .2), .614, .0318, .008, ink="gt")
    turn_of_cane(p, "tape-turn-2", "middle", up(ZMID, .2), .645, .0319, .009, ink="gt")
    run(p, "middle-socket", "middle", "brass", rear(ZMID), (0, 0, 0, .0238, .0238), (.052, 0, 0, .0256, .0256), role="texture", steps=0, solid=False, under=ALL)
    turned(p, "middle-socket", "middle", "brass", [(.04, 0), (.04, .0162), (0, .0162), (0, .0239), (.052, .0258), (.052, 0)], role="texture")
    turned(p, "middle-socket-bore", "middle", "bore", [(.034, 0), (.034, .0164), (.041, .0164), (.041, 0)], role="texture")
    tube(p, "middle-end-brass", "middle", "brass", up(ZMID, .3), (1.135, .0337), (1.2, .0327), role="texture", steps=0, under=EP)
    run(p, "middle-tenon", "middle", "brass2", up(ZMID, .4), (1.2, 0, 0, .0248, .0248), (1.25, 0, 0, .0248, .0248), role="texture", steps=0, solid=False, under=ALL)
    turned(p, "middle-tenon", "middle", "brass2", [(1.21, 0), (1.21, .0215), (1.25, .0215), (1.25, .0249), (1.19, .0249), (1.19, 0)], role="texture")
    tube(p, "middle-bore", "middle", "bore", up(ZMID, .5), (1.211, .0205), (1.2505, .0205), role="texture", steps=0, views=F1, solid=False)
    turned(p, "middle-bore", "middle", "bore", [(1.209, 0), (1.209, .0216), (1.215, .0216), (1.215, 0)], role="texture")
    touch(p, "middle-low-a", "middle", "cane2", up(ZMID, .1), "low", (.07, .0256, .3), (.2, .0268, .85), (.4, .0277, 1), (.58, .0294, .45), views=E1)
    touch(p, "middle-low-b", "middle", "cane2", up(ZMID, .1), "low", (.7, .0303, .5), (.86, .0316, 1), (1.02, .0323, .85), (1.12, .0334, .35), views=E1)
    touch(p, "middle-side-a", "middle", "cane2", up(ZMID, .1), "side", (.08, .0257, .4), (.27, .027, 1), (.45, .028, .75), (.57, .0293, .3), views=P1)
    touch(p, "middle-side-b", "middle", "cane2", up(ZMID, .1), "side", (.72, .0304, .3), (.9, .0318, .95), (1.1, .0332, .7), views=P1)
    touch(p, "middle-tarnish", "middle", "brass2", up(ZMID, .35), "low", (1.145, .0336, .4), (1.17, .0333, .9), (1.192, .0328, .5), views=EP)
    for k, (at, r, lean) in enumerate(((.13, .0263, .008), (.33, .0275, .011), (.51, .0287, .008), (.77, .0311, .012), (1.05, .0329, .009))): turn_of_cane(p, f"middle-turn-{k + 1}", "middle", up(ZMID, .15), at, r, lean)

    tube(p, "bell-cane", "bell", "cane", ZBELL, (.06, .0363), (.2, .0394), (.36, .0421), (.5, .0456), (.636, .048), (.72, .0487), (.8, .0479), (.88, .0485), (.95, .0478), under=ALL)
    run(p, "bell-socket", "bell", "brass", rear(ZBELL), (0, 0, 0, .034, .034), (.062, 0, 0, .0366, .0366), role="texture", steps=0, solid=False, under=ALL)
    turned(p, "bell-socket", "bell", "brass", [(.045, 0), (.045, .0258), (0, .0258), (0, .0341), (.062, .0368), (.062, 0)], role="texture")
    turned(p, "bell-socket-bore", "bell", "bore", [(.038, 0), (.038, .026), (.046, .026), (.046, 0)], role="texture")
    touch(p, "bell-tarnish", "bell", "brass2", up(ZBELL, .12), "low", (.006, .0342, .5), (.03, .0354, .9), (.055, .0364, .4), views=E1)
    touch(p, "bell-tarnish-top", "bell", "brass2", up(ZBELL, .12), "low", (.008, .0343, .4), (.026, .0352, .85), (.052, .0363, .5), views=P1)
    run(p, "verdigris", "bell", "green", up(ZBELL, .2), (.034, .018, -.026, .002, .003), (.043, .019, -.028, .008, .009), (.056, .019, -.0275, .003, .004), role="texture", views=EP)
    touch(p, "bell-low", "bell", "cane2", up(ZBELL, .1), "under", (.09, .037, .3), (.24, .04, .75), (.42, .0437, .95), (.6, .0476, 1), (.74, .0486, 1), (.86, .0482, .4), views=E1)
    touch(p, "bell-front", "bell", "cane2", up(ZBELL, .1), "low", (.09, .037, .3), (.24, .04, .75), (.42, .0437, .95), (.6, .0474, 1), (.74, .0486, .75), (.86, .0482, .3), views=())
    touch(p, "bell-side", "bell", "cane2", up(ZBELL, .1), "low", (.13, .038, .25), (.3, .0412, .7), (.5, .0456, .95), (.66, .0482, .8), (.8, .048, .95), (.92, .048, .4), views=P1, solid=False)
    run(p, "bell-light", "bell", "light", up(ZBELL, .14), (.15, .021, -.0315, .002, .002), (.25, .0225, -.0338, .0052, .004), (.37, .0235, -.0357, .0058, .004), (.47, .0245, -.0375, .002, .002), role="texture", views=E1)
    run(p, "bell-light-top", "bell", "light", up(ZBELL, .14), (.2, .0352, .0165, .002, .002), (.31, .0375, .0175, .004, .0055), (.45, .0402, .0188, .004, .0058), (.56, .0432, .02, .002, .002), role="texture", views=P1)
    for k, (at, r, lean) in enumerate(((.12, .038, .011), (.29, .0412, .014), (.43, .0442, .01), (.57, .0473, .015), (.7, .049, .012), (.83, .0487, .014))): turn_of_cane(p, f"bell-turn-{k + 1}", "bell", up(ZBELL, .16), at, r, lean)

    foot(p, "maple", (.03, .05, .05, .017), (.06, .051, .051, .018), (.086, .049, .049, .0182), (.106, .029, .029, .0178), (.1265, .0065, .0065, .017))
    foot(p, "maple2", (.108, .036, .012, .0184), (.117, .021, .011, .0184), (.1255, .008, .0066, .0178), id="foot-heel", z=up(ZFOOT), role="texture")

    cup = ((0, .0454), (.045, .0478), (.095, .0521), (.15, .0602), (.2, .0734), (.232, .0884), (.25, .1))
    tube(p, "bell-cup", "bell-cup", "wood", ZCUP, *cup, under=ALL, solid=False)
    turned(p, "bell-cup", "bell-cup", "wood", [*cup, (.25, .0925), (.235, .0825), (.2, .0662), (.15, .0532), (.095, .0445), (.045, .041), (0, .0385), (0, .0454)])
    turned(p, "cup-liner", "bell-cup", "wood2", [(.055, .0423), (.1, .0458), (.15, .0538), (.185, .0626), (.185, .0592), (.15, .0502), (.1, .0418), (.055, .0385), (.055, .0423)], role="texture")
    turned(p, "cup-throat", "bell-cup", "deep", [(.03, 0), (.03, .0412), (.058, .0412), (.058, 0)], role="texture")
    tube(p, "bell-ring", "bell-cup", "maple2", (ZCUP[0] - .02, ZCUP[1] - .02, ZCUP[2] + .1), (-.007, .0482), (-.001, .0522), (.007, .0522), (.013, .0482), steps=0, role="texture")
    touch(p, "cup-low", "bell-cup", "wood2", up(ZCUP, .05), "belly", (.02, .0462, .4), (.07, .0497, .9), (.15, .0602, .7), (.205, .0752, .85), (.237, .0905, .35), views=EF)
    touch(p, "cup-right", "bell-cup", "wood2", up(ZCUP, .05), "right", (.014, .046, .35), (.05, .0484, .6), (.093, .052, .5), views=P1)
    tube(p, "flower-band", "bell-cup", "paint", up(ZCUP, .12), (.095, .0533), (.13, .0578), (.165, .0651), role="texture", under=EF, solid=False)
    turned(p, "flower-band", "bell-cup", "paint", [(.095, .051), (.095, .0535), (.13, .058), (.165, .0653), (.165, .0625), (.13, .0555), (.095, .051)], role="texture")
    tube(p, "band-rubbed", "bell-cup", "rub", up(ZCUP, .16), (.119, .0568), (.128, .0586), (.14, .0601), role="texture", steps=0, solid=False)
    tube(p, "band-front", "bell-cup", "paint", up(ZCUP, .17), (.14, .0601), (.165, .0651), role="texture", steps=0, views=EF, solid=False)
    tube(p, "bell-flare", "bell-cup", "wood", up(ZCUP, .25), (.165, .0648), (.2, .0734), (.232, .0884), (.25, .1), role="texture", solid=False, under=ALL)
    touch(p, "flare-right", "bell-cup", "wood2", up(ZCUP, .28), "right", (.166, .065, .3), (.205, .075, .55), (.246, .095, .45), views=P1)
    touch(p, "flare-low", "bell-cup", "wood2", up(ZCUP, .28), "belly", (.172, .0662, .4), (.205, .0752, .85), (.237, .0905, .35), views=F1, solid=False)
    turned(p, "band-rubbed", "bell-cup", "rub", [(.119, .054), (.119, .0578), (.14, .0612), (.14, .0575), (.119, .054)], role="texture")
    touch(p, "band-low", "bell-cup", "paint2", up(ZCUP, .18), "belly", (.097, .0536, .3), (.108, .0553, .8), (.119, .0568, .4), views=EF)
    touch(p, "band-right", "bell-cup", "paint2", up(ZCUP, .18), "right", (.141, .0602, .4), (.152, .0622, .9), (.164, .0652, .5), views=P1)
    touch(p, "band-left", "bell-cup", "paint2", up(ZCUP, .18), "side", (.097, .0536, .3), (.107, .0552, .6), (.117, .0566, .3), views=P1)
    mouth(p, up(ZCUP, .3), .25, .0905, (.0245, .006, .062, .067), (.046, .008, .036, .042))

    bearer(p, "bearer-a", -.36, [(-.3855, 0, K), (-.384, .046), (-.3855, .0885, K), (-.36, .0905), (-.3345, .089, K), (-.3355, .04), (-.3345, 0, K)],
           [(-.0105, 0, K), (-.009, .05), (-.01, .089, K), (.0375, .0905, K), (.08, .048, K), (.122, .0895, K), (.18, .0885), (.24, .09, K), (.27, .0605, K), (.3, .0895, K), (.322, .09, K), (.34, .072, K), (.358, .09, K), (.389, .0885, K), (.3905, .044), (.39, 0, K)],
           [(-.385, -.01, K), (-.387, .12), (-.3845, .25), (-.3855, .39, K), (-.335, .3895, K), (-.3335, .22), (-.336, .1), (-.335, -.0095, K)], views=EP)
    bearer(p, "bearer-b", .06, [(.035, 0, K), (.036, .05), (.0345, .0895, K), (.058, .0885), (.0855, .09, K), (.0845, .045), (.085, 0, K)],
           [(-.01, 0, K), (-.0112, .04), (-.0095, .0885, K), (.0255, .09, K), (.08, .036, K), (.134, .09, K), (.19, .0912), (.236, .0895, K), (.27, .056, K), (.304, .0898, K), (.319, .09, K), (.34, .069, K), (.361, .09, K), (.388, .0892, K), (.3895, .05), (.3905, 0, K)],
           [(.0345, -.0095, K), (.0365, .1), (.034, .24), (.035, .3905, K), (.0855, .3895, K), (.0835, .27), (.0865, .13), (.085, -.0105, K)])
    shade(p, "bearer-a-shade", "bearer-a", -.36, end=[(-.338, .004), (-.337, .06), (-.345, .034), (-.366, .012), (-.372, .004)], top=[(-.338, .0), (-.337, .035), (-.343, .04), (-.349, .02), (-.352, .002)])
    shade(p, "bearer-b-shade", "bearer-b", .06, end=[(.082, .005), (.081, .052), (.07, .026), (.05, .013), (.046, .005)], face=[(.383, .006), (.385, .066), (.36, .046), (.3, .03), (.22, .024), (.14, .012), (.13, .005), (.26, .004)], top=[(.0825, .14), (.0815, .23), (.073, .22), (.0705, .17), (.074, .145)])
    s.glaze(P_, "bearer-a-top-2", "bearer-a", [(-.338, .302), (-.3375, .318), (-.349, .32), (-.362, .312), (-.352, .303)], "burnt-sienna", .6, 1.1)
    for name, x in (("bearer-a", -.36), ("bearer-b", .06)):
        s.pencil(E_, f"{name}-ring-1", name, [(x - .017, .03), (x - .004, .044), (x + .013, .04)], 6.7)
        s.pencil(E_, f"{name}-ring-2", name, [(x - .019, .05), (x - .002, .066), (x + .016, .061)], 6.7)
        s.pencil(P_, f"{name}-mark", name, [(x - .014, .186 + x * .02), (x + .012, .206)], 1.3)
        s.pencil(P_, f"{name}-mark-2", name, [(x + .013, .188), (x - .01, .208)], 1.3)
    s.pencil(F_, "bearer-b-grain-1", "bearer-b", [(.0, .024), (.09, .019), (.19, .028)], 2.3)
    s.pencil(F_, "bearer-b-grain-2", "bearer-b", [(.14, .062), (.2, .068), (.236, .06)], 2.3)
    p.add(cut("bearer-a-mark", "bearer-a", "softwood-raw", "graphite", [(.186, -.014), (.19, -.0155), (.208, .012), (.204, .0135)], "zx", .088, .0915, role="detail", tone=.35), cut("bearer-b-mark", "bearer-b", "softwood-raw", "graphite", [(.186, .014), (.19, .0155), (.208, -.012), (.204, -.0135)], "zx", .088, .0915, role="detail", tone=.35))
    s.ground(E_, "ground", ROOT, [(-.44, 0), (-.1, .006), (.36, .003), (.68, 0), (.71, -.012), (.3, -.03), (-.1, -.026), (-.4, -.018)])
    s.ground(F_, "ground", ROOT, [(-.36, 0), (-.1, .006), (.41, 0), (.46, -.013), (.2, -.03), (-.2, -.026), (-.33, -.016)])
    s.ground(P_, "ground", ROOT, [(-.33, -.012), (-.1, -.022), (.03, -.018), (.1, -.014), (.15, -.024), (.11, -.044), (-.05, -.05), (-.3, -.04)])
    s.ground(P_, "ground-hand", "hand-shift", [(-.67, .304), (-.32, .31), (.08, .306), (.3, .31), (.32, .294), (.08, .276), (-.32, .28), (-.65, .278)])
    s.ground(P_, "ground-middle", "middle-shift", [(-.7, .23), (-.3, .236), (.1, .23), (.29, .234), (.31, .218), (.05, .2), (-.35, .204), (-.68, .202)])
    s.ground(P_, "ground-bell", "bell-shift", [(-.4, .036), (-.15, .04), (.15, .034), (.37, .03), (.4, .012), (.15, .002), (-.15, .008), (-.38, .006)])


def s100(p):
    s = p.s
    run(p, "mouthpiece", "mouthpiece", "maple2", up(ZHAND, .3), *[(u, 0, 0, r, r) for u, r in ((-.055, .016), (-.036, .0163), (-.02, .0125), (.006, .0115))], role="texture", steps=1)
    tube(p, "hand-cane", "hand", "cane", ZHAND, (0, .0184), (.34, .0197), (.72, .0216), (1.14, .0238), under=ALL)
    tube(p, "hand-grip", "hand", "bare", rear(ZHAND), (.415, .0204), (.47, .0211), (.527, .0208), role="texture", under=EP)
    run(p, "hand-brass", "hand", "brass", up(ZHAND, .3), (1.13, 0, 0, .0242, .0242), (1.18, 0, 0, .0238, .0238), (1.186, 0, 0, .0158, .0158), (1.23, 0, 0, .0156, .0156), role="texture", steps=0, under=ALL)
    touch(p, "hand-low", "hand", "cane2", up(ZHAND, .1), "low", (.56, .0211, .4), (.8, .0222, 1), (1.1, .0237, .5), views=E1)
    touch(p, "hand-side", "hand", "cane2", up(ZHAND, .1), "side", (.05, .0187, .3), (.2, .0192, 1), (.4, .02, .5), views=P1)
    touch(p, "hand-side-b", "hand", "cane2", up(ZHAND, .1), "side", (.58, .0212, .5), (.86, .0225, 1), (1.1, .0237, .6), views=P1)

    tube(p, "middle-cane", "middle", "cane", ZMID, (.045, .0256), (.35, .0277), (.75, .0309), (1.15, .0337), under=ALL)
    run(p, "middle-socket", "middle", "brass", rear(ZMID), (0, 0, 0, .0252, .0252), (.055, 0, 0, .0268, .0268), role="texture", steps=0, solid=False, under=ALL)
    turned(p, "middle-socket", "middle", "brass", [(.035, 0), (.035, .0165), (0, .0165), (0, .0253), (.055, .027), (.055, 0)], role="texture")
    tube(p, "middle-tape", "middle", "tape", rear(ZMID), (.598, .0305), (.635, .0317), (.676, .0312), role="texture", under=EP)
    run(p, "middle-brass", "middle", "brass", up(ZMID, .3), (1.14, 0, 0, .0342, .0342), (1.2, 0, 0, .0337, .0337), (1.206, 0, 0, .0255, .0255), (1.25, 0, 0, .0252, .0252), role="texture", steps=0, under=ALL)
    tube(p, "middle-bore", "middle", "bore", up(ZMID, .5), (1.24, .017), (1.2512, .017), role="texture", steps=0, views=F1)
    touch(p, "middle-low", "middle", "cane2", up(ZMID, .1), "low", (.08, .0259, .4), (.33, .0276, 1), (.57, .0294, .5), views=E1)
    touch(p, "middle-side", "middle", "cane2", up(ZMID, .1), "side", (.1, .026, .4), (.36, .0278, 1), (.56, .0293, .4), views=P1)
    touch(p, "middle-side-b", "middle", "cane2", up(ZMID, .1), "side", (.72, .0307, .5), (.95, .0322, 1), (1.11, .0333, .5), views=P1)
    turn_of_cane(p, "middle-turn", "middle", up(ZMID, .15), .86, .0318, .016, .002)

    tube(p, "bell-cane", "bell", "cane", ZBELL, (.055, .0365), (.32, .0418), (.636, .0482), (.79, .0477), (.95, .0482), under=ALL)
    run(p, "bell-socket", "bell", "brass", rear(ZBELL), (0, 0, 0, .0355, .0355), (.064, 0, 0, .0382, .0382), role="texture", steps=0, solid=False, under=ALL)
    turned(p, "bell-socket", "bell", "brass", [(.04, 0), (.04, .0262), (0, .0262), (0, .0356), (.064, .0384), (.064, 0)], role="texture")
    touch(p, "bell-tarnish", "bell", "brass2", up(ZBELL, .12), "low", (.004, .0358, .6), (.032, .037, 1), (.06, .038, .5), views=E1)
    touch(p, "bell-low", "bell", "cane2", up(ZBELL, .1), "under", (.12, .0382, .3), (.36, .0427, .9), (.62, .048, 1), (.82, .0482, .4), views=E1)
    touch(p, "bell-front", "bell", "cane2", up(ZBELL, .1), "low", (.12, .0382, .3), (.36, .0427, .9), (.62, .048, 1), (.82, .0482, .4), views=())
    touch(p, "bell-side", "bell", "cane2", up(ZBELL, .1), "low", (.16, .0388, .3), (.42, .044, .85), (.7, .0482, 1), (.91, .0484, .5), views=P1, solid=False)
    turn_of_cane(p, "bell-turn-1", "bell", up(ZBELL, .16), .27, .0412, .018, .002)
    turn_of_cane(p, "bell-turn-2", "bell", up(ZBELL, .16), .73, .0486, .02, .002)

    foot(p, "maple2", (.03, .05, .05, .018), (.085, .049, .049, .0185), (.1265, .0065, .0065, .0175), role="texture")

    cup = ((-.008, .048), (.004, .0525), (.03, .0482), (.14, .0585), (.205, .0755), (.25, .1))
    tube(p, "bell-cup", "bell-cup", "wood", ZCUP, *cup, under=ALL, solid=False, steps=1)
    turned(p, "bell-cup", "bell-cup", "wood", [*cup, (.25, .091), (.205, .067), (.14, .0498), (.03, .04), (-.008, .038), (-.008, .048)])
    turned(p, "cup-liner", "bell-cup", "wood2", [(.06, .0432), (.14, .0505), (.19, .0632), (.19, .0578), (.14, .0455), (.06, .0385), (.06, .0432)], role="texture")
    turned(p, "cup-throat", "bell-cup", "deep", [(.04, 0), (.04, .0415), (.066, .0415), (.066, 0)], role="texture")
    touch(p, "cup-low", "bell-cup", "wood2", up(ZCUP, .05), "belly", (.03, .048, .5), (.12, .0558, 1), (.205, .0752, .9), (.236, .092, .4), views=EF)
    touch(p, "cup-right", "bell-cup", "wood2", up(ZCUP, .05), "right", (.03, .048, .4), (.13, .057, .9), (.2, .0735, 1), (.238, .093, .4), views=P1)
    mouth(p, up(ZCUP, .3), .25, .089, (.024, .005, .06, .066), (.046, .008, .036, .043))

    bearer(p, "bearer-a", -.36, [(-.3855, 0, K), (-.3845, .0895, K), (-.335, .09, K), (-.3345, 0, K)],
           [(-.01, 0, K), (-.011, .0895, K), (.036, .0905, K), (.08, .047, K), (.124, .09, K), (.24, .0895, K), (.27, .06, K), (.301, .09, K), (.34, .0715, K), (.389, .0895, K), (.3905, 0, K)],
           [(-.385, -.01, K), (-.388, .18), (-.3845, .39, K), (-.335, .39, K), (-.333, .2), (-.3355, -.01, K)], views=EP)
    bearer(p, "bearer-b", .06, [(.0345, 0, K), (.0355, .09, K), (.0855, .0895, K), (.085, 0, K)],
           [(-.0105, 0, K), (-.01, .0895, K), (.025, .09, K), (.08, .035, K), (.135, .0905, K), (.236, .09, K), (.27, .055, K), (.305, .09, K), (.34, .068, K), (.39, .09, K), (.3895, 0, K)],
           [(.035, -.01, K), (.0325, .2), (.0355, .39, K), (.085, .39, K), (.0875, .18), (.0845, -.01, K)])
    shade(p, "bearer-a-shade", "bearer-a", -.36, end=[(-.337, .005), (-.336, .066), (-.352, .03), (-.374, .005)], top=[(-.337, .12), (-.336, .232), (-.351, .21), (-.35, .14)], proud=.005)
    shade(p, "bearer-b-shade", "bearer-b", .06, end=[(.082, .005), (.0835, .058), (.07, .026), (.045, .005)], face=[(.384, .006), (.385, .07), (.33, .04), (.22, .028), (.13, .006)], top=[(.0835, .135), (.083, .23), (.069, .222), (.071, .15)], proud=.005)
    s.pencil(F_, "bearer-b-grain", "bearer-b", [(-.0, .022), (.07, .017), (.17, .026)], 2.3)
    s.pencil(P_, "bearer-b-mark", "bearer-b", [(.044, .16), (.05, .2), (.045, .226)], 1.3)
    s.ground(E_, "ground", ROOT, [(-.45, 0), (0, .008), (.69, 0), (.72, -.022), (.2, -.05), (-.4, -.034)])
    s.ground(F_, "ground", ROOT, [(-.37, 0), (.05, .008), (.42, 0), (.47, -.022), (.1, -.05), (-.33, -.032)])
    s.ground(P_, "ground", ROOT, [(-.34, -.012), (-.1, -.03), (.1, -.016), (.16, -.04), (.05, -.064), (-.3, -.06)])
    s.ground(P_, "ground-hand", "hand-shift", [(-.67, .31), (-.17, .316), (.31, .31), (.33, .28), (-.17, .262), (-.65, .266)])
    s.ground(P_, "ground-middle", "middle-shift", [(-.7, .236), (-.2, .242), (.3, .236), (.32, .206), (-.25, .186), (-.68, .19)])
    s.ground(P_, "ground-bell", "bell-shift", [(-.4, .04), (0, .046), (.38, .038), (.41, .006), (0, -.012), (-.38, -.006)])


def s200(p):
    s = p.s
    run(p, "hand", "hand", "cane", ZHAND, (-.055, .013, 0, .0285, .0285), (.2, .0045, 0, .0288, .0288), (.5, 0, 0, .0295, .0295), (1.13, 0, 0, .0302, .0302), role="texture", under=ALL)
    tube(p, "hand-brass", "hand", "brass", up(ZHAND, .3), (1.12, .031), (1.23, .029), role="texture", steps=0)
    touch(p, "hand-side", "hand", "cane2", up(ZHAND, .1), "low", (.42, .0292, .5), (.75, .0298, 1.05), (1.06, .0302, .6), views=EP)
    tube(p, "middle", "middle", "cane", ZMID, (.05, .0315), (.6, .0325), (1.15, .0345), role="texture", under=ALL)
    tube(p, "middle-socket", "middle", "brass", rear(ZMID), (0, .0325), (.075, .0335), role="texture", steps=0)
    tube(p, "middle-brass", "middle", "brass", up(ZMID, .3), (1.14, .0355), (1.25, .0335), role="texture", steps=0)
    touch(p, "middle-side", "middle", "cane2", up(ZMID, .1), "low", (.14, .0316, .5), (.42, .0322, 1.05), (.76, .0332, .5), views=EP)
    tube(p, "bell", "bell", "cane", ZBELL, (.05, .0385), (.36, .0435), (.65, .0485), (.8, .0475), (.95, .0485), under=ALL)
    run(p, "bell-socket", "bell", "brass", rear(ZBELL), (0, 0, 0, .0385, .0385), (.085, 0, 0, .0405, .0405), role="texture", steps=0, solid=False, under=ALL)
    turned(p, "bell-socket", "bell", "brass", [(.04, 0), (.04, .026), (0, .026), (0, .0386), (.085, .0407), (.085, 0)], role="texture")
    touch(p, "bell-low", "bell", "cane2", up(ZBELL, .1), "under", (.18, .0405, .4), (.45, .045, .9), (.68, .0485, 1), (.84, .048, .4), views=E1)
    touch(p, "bell-front", "bell", "cane2", up(ZBELL, .1), "low", (.18, .0405, .4), (.45, .045, 1), (.74, .0485, .6), views=())
    touch(p, "bell-side", "bell", "cane2", up(ZBELL, .1), "low", (.22, .0412, .4), (.55, .0468, 1), (.9, .0485, .7), views=P1, solid=False)
    foot(p, "maple2", (.03, .05, .05, .027), (.085, .049, .049, .028), (.1265, .0065, .0065, .026), role="texture")
    cup = ((0, .049), (.13, .0585), (.205, .076), (.25, .1))
    tube(p, "bell-cup", "bell-cup", "wood", ZCUP, *cup, under=ALL, solid=False, steps=1)
    turned(p, "bell-cup", "bell-cup", "wood", [*cup, (.25, .0895), (.205, .0655), (.13, .0475), (0, .038), (0, .049)])
    turned(p, "cup-liner", "bell-cup", "wood2", [(.07, .0435), (.13, .0485), (.18, .0605), (.18, .053), (.13, .0415), (.07, .0365), (.07, .0435)], role="texture")
    turned(p, "cup-throat", "bell-cup", "deep", [(.05, 0), (.05, .0415), (.08, .0415), (.08, 0)], role="texture")
    touch(p, "cup-low", "bell-cup", "wood2", up(ZCUP, .05), "belly", (.04, .051, .6), (.14, .06, 1.05), (.225, .085, .6), views=EF)
    touch(p, "cup-right", "bell-cup", "wood2", up(ZCUP, .05), "right", (.05, .052, .5), (.15, .062, 1.1), (.228, .086, .6), views=P1)
    mouth(p, up(ZCUP, .3), .25, .088, (.03, .005, .055, .064))
    bearer(p, "bearer-a", -.36, [(-.391, 0, K), (-.388, .0905, K), (-.331, .089, K), (-.33, 0, K)], [(-.01, 0, K), (-.012, .0895, K), (.19, .0915), (.391, .089, K), (.39, 0, K)], [(-.39, -.011, K), (-.393, .19), (-.389, .39, K), (-.331, .389, K), (-.328, .19), (-.33, -.01, K)], role="texture", views=EP)
    bearer(p, "bearer-b", .06, [(.03, 0, K), (.0315, .0895, K), (.09, .0905, K), (.091, 0, K)], [(-.0105, 0, K), (-.0095, .0905, K), (.2, .0885), (.3895, .09, K), (.391, 0, K)], [(.031, -.01, K), (.028, .2), (.03, .3905, K), (.09, .39, K), (.093, .2), (.0905, -.011, K)], role="texture")
    shade(p, "bearer-b-shade", "bearer-b", .06, end=[(.087, .004), (.0885, .07), (.068, .03), (.046, .004)], face=[(.385, .006), (.386, .08), (.32, .05), (.2, .034), (.12, .006)], top=[(.0885, .125), (.0905, .18), (.0885, .238), (.064, .225), (.066, .14)], half=.03, proud=.008)
    shade(p, "bearer-a-shade", "bearer-a", -.36, end=[(-.334, .004), (-.3325, .07), (-.352, .03), (-.375, .004)], half=.03, proud=.008)
    s.ground(E_, "ground", ROOT, [(-.48, 0), (0, .012), (.7, 0), (.76, -.05), (.2, -.1), (-.42, -.07)])
    s.ground(F_, "ground", ROOT, [(-.38, 0), (.05, .012), (.43, 0), (.5, -.05), (.1, -.1), (-.33, -.065)])
    s.ground(P_, "ground", ROOT, [(-.38, -.012), (-.1, -.03), (.12, -.014), (.18, -.07), (0, -.115), (-.32, -.1)])
    s.ground(P_, "ground-hand", "hand-shift", [(-.68, .33), (-.17, .34), (.3, .33), (.33, .27), (-.17, .236), (-.66, .24)])
    s.ground(P_, "ground-middle", "middle-shift", [(-.71, .258), (-.25, .268), (.29, .258), (.32, .196), (-.2, .162), (-.69, .168)])
    s.ground(P_, "ground-bell", "bell-shift", [(-.41, .06), (0, .07), (.39, .058), (.43, 0), (0, -.036), (-.39, -.028)])


def s500(p):
    s = p.s
    run(p, "hand", "hand", "cane", ZHAND, (-.055, .0215, 0, .036, .036), (.6, 0, 0, .0385, .0385), (1.23, 0, 0, .037, .037), role="texture", steps=1, under=ALL)
    touch(p, "hand-drop", "hand", "cane2", up(ZHAND, .1), "low", (.5, .038, .5), (.82, .0385, 1.1), (1.16, .037, .6), views=EP)
    tube(p, "middle", "middle", "cane", ZMID, (0, .038), (.6, .0365), (1.25, .039), role="texture", steps=1, under=ALL)
    tube(p, "middle-socket", "middle", "brass", rear(ZMID), (0, .04), (.1, .0395), role="texture", steps=0)
    touch(p, "middle-drop", "middle", "cane2", up(ZMID, .1), "low", (.2, .0375, .5), (.5, .037, 1.1), (.85, .038, .6), views=EP)
    tube(p, "bell", "bell", "cane", ZBELL, (0, .041), (.34, .0445), (.66, .049), (.95, .048), under=ALL)
    touch(p, "bell-low", "bell", "cane2", up(ZBELL, .1), "under", (.2, .043, .5), (.5, .047, 1.05), (.8, .0485, .7), views=E1)
    touch(p, "bell-front", "bell", "cane2", up(ZBELL, .1), "low", (.2, .043, .5), (.5, .047, 1.05), (.8, .0485, .7), views=())
    touch(p, "bell-side", "bell", "cane2", up(ZBELL, .1), "low", (.24, .0435, .5), (.6, .048, 1.1), (.92, .048, .8), views=P1, solid=False)
    cup = ((0, .05), (.16, .064), (.25, .1))
    tube(p, "bell-cup", "bell-cup", "wood", ZCUP, *cup, role="texture", under=ALL, solid=False, steps=1)
    turned(p, "bell-cup", "bell-cup", "wood", [*cup, (.25, .088), (.16, .05), (0, .036), (0, .05)], role="texture")
    turned(p, "cup-throat", "bell-cup", "deep", [(.09, 0), (.09, .046), (.15, .051), (.15, 0)], role="texture")
    touch(p, "cup-drop", "bell-cup", "wood2", up(ZCUP, .05), "right", (.05, .054, .6), (.16, .064, 1.15), (.23, .088, .6), views=P1)
    for view, side in ((E_, -1), (F_, 1)): run(p, "mouth", "bell-cup", "wood2", up(ZCUP, .3), (.2495, 0, side * .012, .076, .072), (.251, 0, side * .012, .076, .072), role="texture", views=(view,), solid=False, steps=0)
    bearer(p, "bearer-a", -.36, [(-.4, 0, K), (-.395, .091, K), (-.323, .089, K), (-.32, 0, K)], [(-.01, 0, K), (-.012, .09, K), (.391, .09, K), (.39, 0, K)], [(-.4, -.01, K), (-.396, .19), (-.399, .39, K), (-.322, .39, K), (-.319, .19), (-.32, -.01, K)], role="texture", views=EP)
    bearer(p, "bearer-b", .06, [(.02, 0, K), (.0235, .0895, K), (.0975, .091, K), (.1, 0, K)], [(-.01, 0, K), (-.009, .0905, K), (.39, .0895, K), (.391, 0, K)], [(.021, -.01, K), (.018, .19), (.0205, .39, K), (.0985, .39, K), (.102, .19), (.1, -.01, K)], role="texture")
    s.glaze(F_, "bearer-drop", "bearer-b", [(.38, .006, K), (.382, .078, K), (.28, .05), (.13, .008, K)], "burnt-sienna", .6, 2.1)
    p.add(cut("bearer-drop", "bearer-b", "softwood-raw", "burnt-sienna", [(.006, .38), (.078, .382), (.05, .28), (.008, .13)], "yz", .038, .05, role="texture", tone=.6))
    s.ground(E_, "ground", ROOT, [(-.5, 0), (.1, .02), (.74, 0), (.6, -.17), (-.36, -.19)])
    s.ground(F_, "ground", ROOT, [(-.4, 0), (.05, .02), (.48, 0), (.36, -.17), (-.28, -.18)])
    s.ground(P_, "ground", ROOT, [(-.42, -.02), (-.1, -.04), (.16, -.02), (.2, -.18), (-.36, -.19)])
    s.ground(P_, "ground-hand", "hand-shift", [(-.7, .34), (.3, .33), (.33, .15), (-.22, .13), (-.68, .15)])
    s.ground(P_, "ground-middle", "middle-shift", [(-.73, .266), (.28, .26), (.31, .08), (-.2, .058), (-.71, .075)])
    s.ground(P_, "ground-bell", "bell-shift", [(-.43, .07), (.41, .06), (.45, -.12), (0, -.14), (-.41, -.12)])


SHEETS = [
    (50, s50,
     [("Three wrapped tubes lie side by side on two notched bearers and the bell hooks out towards the viewer: pale ochre cane with a full ochre stroke low along each tube, a pale sienna flare round a sienna and sepia throat, brass bands in ochre and tarnish.", "Drei umwickelte Rohre liegen nebeneinander auf zwei gekerbten Lagerhölzern, und der Becher hakt zum Betrachter hin aus: helles Ockerrohr mit vollem Ockerstrich unten an jedem Rohr, ein heller Sienakelch um einen Schlund in Siena und Sepia, Messingbänder in Ocker und Anlauffarbe."),
      ("True lengths and diameters; the tubes swell by up to 1 mm with the brush, pencil turns of the cane are one line of 0.13 mm on paper.", "Wahre Längen und Durchmesser; die Rohre schwellen mit dem Pinsel um bis zu 1 mm, die Bleistiftwindungen des Peddigrohrs sind eine Linie von 0,13 mm auf dem Papier."),
      ("The binding is a wash with five to six leaning pencil turns per tube; the flowers of the band are one alizarin ring with the rubbed strip left as paper; growth rings, grain and carpenter's crosses are a few strokes on the bearers.", "Die Wicklung ist eine Lavierung mit fünf bis sechs schrägen Bleistiftwindungen je Rohr; die Blumen des Bands sind ein Alizarinring, der abgeriebene Streifen bleibt Papier; Jahrringe, Maserung und Zimmermannskreuze sind wenige Striche auf den Lagerhölzern."),
      ("Glue seams, chamfers, single cane turns, the rear bearer in the front view, which stands exactly behind the front one.", "Leimfugen, Fasen, einzelne Windungen, das hintere Lagerholz in der Vorderansicht, das genau hinter dem vorderen steht.")],
     [("Soft cane tubes, a hollow spruce bell with a sienna lining and a sepia throat, open brass sockets and tenons, and on every tube the second touch as its own ochre lens towards the viewer.", "Weiche Rohrkörper, ein hohler Fichtenbecher mit Sienafutter und Sepiaschlund, offene Messingbuchsen und -zapfen, und auf jedem Rohr der zweite Pinselstrich als eigene Ockerlinse zum Betrachter hin."),
      ("True size; the touches stand 2 to 10 mm proud, the skins on the bearers 3 mm.", "Wahre Größe; die Tupfer stehen 2 bis 10 mm vor, die Häute auf den Lagerhölzern 3 mm."),
      ("The bores of the tubes are recesses of 40 to 50 mm at the open ends; the turns of the cane are thin graphite arcs.", "Die Bohrungen der Rohre sind 40 bis 50 mm tiefe Aussparungen an den offenen Enden; die Windungen sind dünne Graphitbögen."),
      ("The through bore, grain and growth rings, the ground wash.", "Die durchgehende Bohrung, Maserung und Jahrringe, die Bodenlavierung.")]),
    (100, s100,
     [("Three ochre strokes on two notched timbers and the hooked bell with its dark mouth; one long full ochre touch per tube.", "Drei Ockerstriche auf zwei gekerbten Hölzern und der ausgehakte Becher mit dunkler Mündung; ein langer voller Ockerstrich je Rohr."),
      ("True lengths; the tenons 31 and 50 mm wide, pencil turns one line.", "Wahre Längen; die Zapfen 31 und 50 mm breit, Bleistiftwindungen eine Linie."),
      ("One wash per tube; end ferrule and tenon are one stepped brass stroke, the bell ring a swelling of the flare; the worn grip and the tape stay as one grey and one paper patch.", "Eine Lavierung je Rohr; Endzwinge und Zapfen sind ein abgesetzter Messingstrich, der Becherring eine Schwellung des Kelchs; der abgegriffene Griff und das Band bleiben als ein grauer und ein Papierfleck."),
      ("Flower band, frayed ends, verdigris, lights on the cane, mouth ferrule, growth rings.", "Blumenband, ausgefranste Enden, Grünspan, Lichter auf dem Rohr, Mundzwinge, Jahrringe.")],
     [("One soft body per tube with its ochre lens, stepped brass ends and a hollow bell with lining and throat.", "Ein weicher Körper je Rohr mit seiner Ockerlinse, abgesetzte Messingenden und ein hohler Becher mit Futter und Schlund."),
      ("As the drawing of this scale; bell wall 9 mm, skins on the bearers 5 mm proud.", "Wie die Zeichnung dieses Maßstabs; Becherwand 9 mm, Häute auf den Lagerhölzern 5 mm vorstehend."),
      ("Sockets are cups 35 to 40 mm deep, the foot is one wedge.", "Buchsen sind 35 bis 40 mm tiefe Näpfe, der Fuß ist ein Keil."),
      ("Flower band, bore of the hand tube, pencil strokes on the bearers, the ground wash.", "Blumenband, Bohrung des Handrohrs, Bleistiftstriche auf den Lagerhölzern, die Bodenlavierung.")]),
    (200, s200,
     [("Pencil only round the bell tube and its flare; hand and middle tube are two bare brush strokes behind it, brass a dab at each joint.", "Bleistift nur um das Becherrohr und seinen Kelch; Hand- und Mittelrohr sind zwei bloße Pinselstriche dahinter, Messing ein Tupfer an jeder Verbindung."),
      ("Hand tube painted 57 to 60 mm and middle tube 63 to 69 mm thick (0.3 mm on paper), bearers 60 mm, foot 56 mm.", "Handrohr 57 bis 60 mm und Mittelrohr 63 bis 69 mm dick gemalt (0,3 mm auf dem Papier), Lagerhölzer 60 mm, Fuß 56 mm."),
      ("Mouthpiece in the hand stroke, tenons in the brass dabs, notches closed to plain battens, the mouth one sienna touch.", "Mundstück im Handrohrstrich, Zapfen in den Messingtupfern, Kerben zu schlichten Latten geschlossen, die Mündung ein Sienatupfer."),
      ("Grip, tape, tarnish, cane turns, all pencil details.", "Griff, Band, Anlauffarbe, Windungen, alle Bleistiftdetails.")],
     [("Three tapering strokes on two battens and a hollow flare, each mass with one lens of the full pigment.", "Drei sich weitende Striche auf zwei Latten und ein hohler Kelch, jede Masse mit einer Linse im vollen Pigment."),
      ("Widened like the drawing; bell wall 10 mm, touches up to 20 mm proud.", "Verbreitert wie die Zeichnung; Becherwand 10 mm, Tupfer bis 20 mm vorstehend."),
      ("The tubes are full bodies sunk into the battens; only the bell and its socket are open.", "Die Rohre sind volle Körper, in die Latten eingesenkt; nur Becher und Buchse sind offen."),
      ("Bores of the tenons, notches, all strokes, the ground wash.", "Bohrungen der Zapfen, Kerben, alle Striche, die Bodenlavierung.")]),
    (500, s500,
     [("One hook of ochre with a sienna bell on a blue dash; only this hook carries the pencil.", "Ein Ockerhaken mit Sienabecher auf einem blauen Strich; nur dieser Haken trägt den Bleistift."),
      ("Hand and middle tube 72 to 78 mm thick, bearers 80 mm, so that no stroke is thinner than 0.14 mm on paper; the bell keeps its 200 mm.", "Hand- und Mittelrohr 72 bis 78 mm dick, Lagerhölzer 80 mm, damit kein Strich dünner als 0,14 mm auf dem Papier ist; der Becher behält seine 200 mm."),
      ("Each tube is one stroke with one drop because it moves alone; one brass dab stands for all joints.", "Jedes Rohr ist ein Strich mit einem Tropfen, weil es sich allein bewegt; ein Messingtupfer steht für alle Verbindungen."),
      ("Foot, mouthpiece, tenons, notches, throat, all lights and strokes.", "Fuß, Mundstück, Zapfen, Kerben, Schlund, alle Lichter und Striche.")],
     [("Three bars on two blocks and a short open flare with a dark core; one lens of full ochre per bar.", "Drei Stäbe auf zwei Klötzen und ein kurzer offener Kelch mit dunklem Kern; eine Linse in vollem Ocker je Stab."),
      ("Widened like the drawing; bell wall 12 to 14 mm, touches up to 22 mm proud.", "Verbreitert wie die Zeichnung; Becherwand 12 bis 14 mm, Tupfer bis 22 mm vorstehend."),
      ("The bell is open for 100 mm and closed by the dark core.", "Der Becher ist 100 mm tief offen und mit dem dunklen Kern geschlossen."),
      ("Foot, mouthpiece, tenons, sockets of the bell, the ground wash.", "Fuß, Mundstück, Zapfen, Buchse des Becherrohrs, die Bodenlavierung.")])]
only = set(map(int, sys.argv[1:]))
for scale, artist, drawn, modelled in SHEETS:
    if only and scale not in only: continue
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
