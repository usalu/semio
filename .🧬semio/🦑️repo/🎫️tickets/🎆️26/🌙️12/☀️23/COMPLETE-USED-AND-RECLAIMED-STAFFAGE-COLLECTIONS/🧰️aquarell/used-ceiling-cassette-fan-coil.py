"""❄️ Used four-way ceiling cassette, upside down on a pallet, in aquarell at 1:50, 1:100, 1:200 and 1:500: a pale ultramarine casing under a drain pan of bare paper, the round mouth a wet neutral pool with a sepia pool on the side of the light, crushed copper stubs in sienna, and beside it the wider grille panel whose white plastic has yellowed in ochre clouds. Every number is placed by hand."""
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, n, text, ring, soft, spline, stroke, lathe, cut
from c_kit import IDENT
from garden import Garden

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🧱️components/used-ceiling-cassette-fan-coil", "floor"
GALV, EPS, BLACK, ABS = "galvanised-steel", "eps", "abs-black", "abs-yellowed"
INK = {"pine": ("softwood", "yellow-ochre-pale", .88), "pine2": ("softwood", "yellow-ochre", .66), "knot": ("softwood", "burnt-sienna", .6),
       "foam": ("pe-foam", "paper", .95), "foam2": ("pe-foam", "shadow-blue", .75),
       "zinc": (GALV, "ultramarine-pale", .85), "zinc2": (GALV, "neutral-tint", .6), "bare": (GALV, "paper", .95), "rust": (GALV, "burnt-sienna", .62),
       "pan": (EPS, "paper", .95), "pan2": (EPS, "shadow-blue", .75), "lime": (EPS, "yellow-ochre-pale", .8),
       "wheel": (BLACK, "neutral-tint-pale", .85), "black": (BLACK, "neutral-tint", .6), "pit": (BLACK, "sepia", .5), "gleam": (BLACK, "paper", .9),
       "sleeve": ("elastomer-foam", "neutral-tint", .55), "cu": ("copper", "burnt-sienna-pale", .88), "cu2": ("copper", "burnt-sienna", .64),
       "pvc": ("pvc", "neutral-tint-pale", .85), "bore": ("pvc", "neutral-tint", .6),
       "box": ("painted-steel", "paper", .95), "box2": ("painted-steel", "neutral-tint-pale", .82), "box3": ("painted-steel", "neutral-tint", .6),
       "plate": ("aluminium-label", "shadow-blue", .75),
       "abs": (ABS, "paper", .95), "aged": (ABS, "yellow-ochre-pale", .8), "abs2": (ABS, "shadow-blue", .75), "gap": (ABS, "neutral-tint", .58)}
NOTES = text("Used ceiling cassette stored upside down on a Euro pallet, painted wet: the casing is pale ultramarine with a neutral touch in the lower right, the drain pan stays bare paper round the dark pool of the fan mouth, the crushed copper stubs are sienna, the wider grille panel lies beside it on foam strips and its white plastic has yellowed in ochre clouds.",
             "Gebrauchte Deckenkassette, kopfüber auf einer Europalette gelagert, nass gemalt: das Gehäuse ist helles Ultramarin mit einem neutralen Tupfer unten rechts, die Kondensatwanne bleibt blankes Papier"
             " um die dunkle Lache der Lüfteröffnung, die gequetschten Kupferstutzen sind Siena, die breitere Blende liegt daneben auf Schaumstoffstreifen, ihr weißer Kunststoff ist in Ockerwolken vergilbt.")


def quad(a0, a1, b0, b1, bow=(0, 0, 0, 0), at=.5):
    """▱ A hand-bowed wash with four lifted corners: how far the bottom, right, top and left edges sway, and where along the edge."""
    m, h = a0 + (a1 - a0) * at, b0 + (b1 - b0) * (1 - at)
    return [(a0, b0, K), (m, b0 + bow[0]), (a1, b0, K), (a1 + bow[1], h), (a1, b1, K), (m, b1 + bow[2]), (a0, b1, K), (a0 + bow[3], h)]


def octagon(h, c, bow=(0, 0, 0, 0)):
    """🛑 The plan of the casing: a hand-bowed square of half side h with corners cut by c; the right, left, rear and near edges sway by `bow`."""
    b = h - c
    return [(h, -b, K), (h + bow[0], .04), (h, b, K), (b, h, K), (-.05, h + bow[1]), (-b, h, K), (-h, b, K), (-h + bow[2], -.03), (-h, -b, K), (-b, -h, K), (.06, -h + bow[3]), (b, -h, K)]


def crescent(cx, cz, r0, r1, a0, a1, m=7):
    """🌙 A shade that hugs the inside of a round mouth from a0 to a1 degrees, r1 wide in the middle and running out at both ends."""
    arc = lambda q, a: (cx + q * math.cos(math.radians(a)), cz + q * math.sin(math.radians(a)))
    outer = [arc(r1, a0 + (a1 - a0) * i / (m - 1)) for i in range(m)]
    inner = [arc(r1 - (r1 - r0) * math.sin(math.pi * i / (m - 1)), a1 - (a1 - a0) * i / (m - 1)) for i in range(1, m - 1)]
    return [(*outer[0], K), *outer[1:-1], (*outer[-1], K), *inner]


def smooth(points, steps=4):
    """🌊 The closed brush contour as a polygon for the model; `K` points stay corners."""
    out, count = [], len(points)
    for i in range(count):
        a, b, c, d = (points[(i + k) % count] for k in (-1, 0, 1, 2))
        out.append(b[:2])
        if len(b) > 2 and len(c) > 2: continue
        a, d = b if len(b) > 2 else a, c if len(c) > 2 else d
        for k in range(1, steps):
            t = k / steps
            out.append(tuple(.5 * (2 * b[j] + (c[j] - a[j]) * t + (2 * a[j] - 5 * b[j] + 4 * c[j] - d[j]) * t * t + (3 * b[j] - a[j] - 3 * c[j] + d[j]) * t ** 3) for j in (0, 1)))
    return out


def lifted(points):
    """🖌️ Lifts the brush at every acute tip of a slim touch, so that it runs out in a point."""
    out, count = [], len(points)
    for i, q in enumerate(points):
        a, b = points[i - 1], points[(i + 1) % count]
        bend = abs((math.degrees(math.atan2(a[1] - q[1], a[0] - q[0]) - math.atan2(b[1] - q[1], b[0] - q[0])) + 180) % 360 - 180)
        out.append((q[0], q[1], K) if bend < 75 else q)
    return out


def carry(p, view, bone, lo, hi):
    """🧭 How a paper point of a view (elevation x, y; front z, y; plan x, z) and its depth range (z; x; y) read in the frame of a lying bone or of the upright shaft of the fan: point map, sweep axis, range."""
    ox, oy, _ = p.s.bones[bone]["frame"]["o"]
    if bone != "fan":
        return {E_: (lambda a, b: (a - ox, b - oy), "w", lo, hi), F_: (lambda a, b: (b - oy, a), "u", lo - ox, hi - ox), P_: (lambda a, b: (a - ox, b), "v", lo - oy, hi - oy)}[view]
    return {E_: (lambda a, b: (b - oy, ox - a), "w", lo, hi), F_: (lambda a, b: (b - oy, a), "v", ox - hi, ox - lo), P_: (lambda a, b: (ox - a, b), "u", lo - oy, hi - oy)}[view]


def lay(p, view, id, bone, ink, outline, lo, hi, role="body", up=0.0, model=False, more=(), into=None):
    """🖌️ One wash drawn on the paper of a view and swept through its true depth, so that it turns with the cassette; `more` adds holes or further touches of the same brush load, `model` cuts the same outline as a body, `into` paints it in another view."""
    material, swatch, tone = INK[ink]
    place, sweep, z0, z1 = carry(p, view, bone, lo, hi)
    d = "".join(spline([place(q[0], q[1]) for q in loop], True, {i for i, q in enumerate(loop) if len(q) > 2}) for loop in (outline, *more))
    depth = {E_: -lo, F_: hi, P_: hi}[view]
    p.s._add(into or view, {"id": id, "bone": bone, "role": role, "z": round(5 + depth + up, 4), "filled": True, "tone": tone, "swatch": swatch, "kind": "path", "d": d, "solid": {"kind": "extruded", "sweep": sweep, "z0": n(z0), "z1": n(z1)}})
    if model: body(p, view, id, bone, ink, outline, lo, hi, role, more)


def body(p, view, id, bone, ink, outline, lo, hi, role="body", holes=()):
    """✂️ A body of the model cut from a hand-drawn outline of a view between two world depths."""
    material, swatch, tone = INK[ink]
    place, sweep, z0, z1 = carry(p, view, bone, lo, hi)
    swap = (lambda q: (q[1], q[0])) if sweep == "v" else (lambda q: q)
    if any(solid["id"] == id for solid in p.solids): id = f"{id}-{ {E_: 'side', F_: 'front', P_: 'top'}[view] }".replace(" ", "")
    p.add(cut(id, bone, material, swatch, [swap(place(*q)) for q in smooth(outline)], {"w": "xy", "u": "yz", "v": "zx"}[sweep], z0, z1, role=role, tone=tone, holes=[[[round(c, 5) for c in swap(place(*q))] for q in smooth(hole)] for hole in holes] or None))


def touch(p, view, id, bone, ink, outline, lo, hi, more=(), up=0.0, model=True, into=None):
    """🌘 A second touch: a wash without a line; every separate patch is a thin proud body of its own in the model."""
    outline, more = lifted(outline), tuple(lifted(patch) for patch in more)
    lay(p, view, id, bone, ink, outline, lo, hi, role="texture", up=up, more=more, into=into)
    if model:
        for k, patch in enumerate((outline, *more)):
            body(p, view, id if k == 0 else f"{id}-{k + 1}", bone, ink, patch, lo, hi, role="texture")


def under(p, view, id, bone, ink, outline, ranges, into=None):
    """🫥 Paper underlays of the drawing, so that what lies behind a pale wash stays hidden in every pose."""
    for k, (lo, hi) in enumerate(ranges): lay(p, view, f"{id}-paper-{k}", bone, ink, outline, lo, hi, role="texture", into=into)


def line(p, view, id, bone, points, lo, hi, mm=.14, model=None, material=GALV):
    """✏️ An open pencil stroke at its true depth; `model` gives it a graphite stroke of that radius in the model."""
    place, sweep, z0, z1 = carry(p, view, bone, lo, hi)
    depth = {E_: -lo, F_: hi, P_: hi}[view]
    p.s._add(view, {"id": id, "bone": bone, "role": "detail", "z": round(5.001 + depth, 4), "filled": False, "tone": .35, "swatch": "graphite", "penMm": mm, "kind": "path", "d": spline([place(*q) for q in (*points, *points[-2::-1])], False, {len(points) - 1}), "solid": {"kind": "extruded", "sweep": sweep, "z0": n(z0), "z1": n(z1)}})
    if model:
        at = {E_: lambda q: (q[0], q[1], lo), F_: lambda q: (hi, q[1], q[0]), P_: lambda q: (q[0], hi, q[1])}[view]
        for k, (a, b) in enumerate(zip(points, points[1:])): p.add(stroke(f"{id}-{k}", bone, material, "graphite", p.local(bone, at(a)), p.local(bone, at(b)), model, model, role="detail", tone=.35))


def spout(p, id, ink, z, y, side, views, *sections, line=True):
    """🔶 A pipe end that leaves the casing ahead: sections (x, half height, half width), drawn and modelled as one body."""
    material, swatch, tone = INK[ink]
    p.soft(id, "unit", [(x, y - .319, side, a, b) for x, a, b in sections], swatch, material, tone, z, line=line, views=views, cap=(0, 0), flow=0)


def louvre(p, name, sections, lee):
    """🪶 One outlet slat on its own pivot, in the frame of its bone: sections (across, up, along, half width, half thickness), with its cool half."""
    bone = f"louvre-{name}"
    for id, ink, rows, up, role in ((bone, "abs", sections, 0, "body"), (f"{bone}-lee", "abs2", lee, .001, "texture")):
        material, swatch, tone = INK[ink]
        p._loft(id, bone, rows, IDENT, swatch, tone, (5.28 + up, 6.6 + up, 5.099 + up), role, (E_, F_, P_))
        p.add(soft(id, bone, material, swatch, rows, rot=IDENT, role=role, tone=tone))


def hangers(p, r, nut=None, spread=0.0):
    """🔩 The four hanger rods as single brush lines: lying on the upturned pan, standing in the lugs once the cassette hangs."""
    material, swatch, tone = INK["zinc2"]
    for name, sx, z in (("front-left", 1, .25), ("rear-left", -1, .32), ("front-right", 1, -.25), ("rear-right", -1, -.32)):
        lift, side = -sx * (r - .005), math.copysign(spread, z) * sx
        views = (E_, F_, P_) if name.endswith("right") else (F_, P_)
        depth = (5 - z + r, 5.33 if sx > 0 else 5.07, 5.48)
        p.soft(f"rod-{name}", f"rod-{name}", [(0, lift, side, r, r), (.17, lift + .0008, side - .001, r, r), (.4, lift, side, r, r)], swatch, material, tone, depth, line=False, views=views, cap=(0, 0), flow=0)
        if nut: p.soft(f"nut-{name}", f"rod-{name}", [(.017, lift, side, nut, nut), (.035, lift, side, nut, nut)], "sepia", material, .5, tuple(q + .002 for q in depth), line=False, views=views, cap=(0, 0), flow=0)


def drum(p, id, bone, ink, y0, profile, role="body"):
    """🛢️ A round body of the model about the shaft: profile (up from y0, radius)."""
    material, swatch, tone = INK[ink]
    p.add(lathe(id, bone, material, swatch, profile, [1, 0, 0] if bone == "fan" else [0, 1, 0], p.local(bone, (0, y0, 0)), role=role, tone=tone))


def s50(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.62, 0.0), (.1, .006), (.9, 0.0), (1.53, .004), (1.6, -.017), (.7, -.03), (-.57, -.025)])
    s.ground(F_, "ground", ROOT, [(-.49, 0.0), (-.1, .006), (.3, 0.0), (.5, .004), (.56, -.018), (.05, -.03), (-.47, -.025)])
    s.ground(P_, "ground", ROOT, [(-.57, -.392), (0, -.385), (.585, -.388), (.598, -.1), (.6, .14), (.622, -.08), (.634, -.38), (.6, -.462), (.35, -.476), (.08, -.505), (-.18, -.508), (-.4, -.474), (-.56, -.43)])
    s.ground(P_, "ground-strip-rear", ROOT, [(.932, -.46), (.966, -.462), (.97, -.1), (.972, .3), (.988, -.08), (.999, -.44), (.99, -.505), (.95, -.511)])
    s.ground(P_, "ground-strip-front", ROOT, [(1.482, -.462), (1.516, -.46), (1.521, -.05), (1.522, .24), (1.54, -.12), (1.55, -.45), (1.538, -.509), (1.5, -.506)])
    pallet50(p)
    unit50(p)
    fan50(p)
    panel50(p)
    hangers(p, .0075, .0125)


def pallet50(p):
    lay(p, E_, "skid", "pallet", "pine", quad(-.6, .6, 0, .022, (0, 0, .002, .001), .4), -.4, -.3)
    for tag, z0, z1 in (("near", -.4, -.3), ("mid", -.0725, .0725), ("far", .3, .4)):
        body(p, E_, f"skid-{tag}", "pallet", "pine", quad(-.6, .6, 0, .022, (0, 0, .001, .001), .45), z0, z1)
        lay(p, F_, f"skid-{tag}", "pallet", "pine", quad(z0, z1, 0, .022, (0, .001, -.001, .001)), .5, .6)
        lay(p, F_, f"block-{tag}", "pallet", "pine", quad(z0, z1, .022, .1, (0, .002, 0, -.002)), .455, .599)
        for k, x0, x1, sway in ((0, -.6, -.455, .003), (1, -.0725, .0725, -.002), (2, .455, .6, .002)):
            outline = quad(x0, x1, .022, .1, (0, sway, 0, -sway))
            if tag == "near": lay(p, E_, f"block-{k}", "pallet", "pine", outline, z0, z1)
            body(p, E_, f"block-{tag}-{k}", "pallet", "pine", outline, z0, z1)
    for k, x0, x1 in ((0, -.6, -.456), (1, -.072, .072), (2, .455, .6)):
        lay(p, P_, f"stringer-{k}", "pallet", "pine2", quad(x0, x1, -.4, .4, (0, .002, 0, -.002)), .1, .122, role="texture", model=True)
    for k, z0, z1, bow in ((0, -.4, -.255, (.002, .001, -.003, 0)), (1, -.214, -.114, (-.002, 0, .002, .002)), (2, -.073, .073, (.003, .001, -.002, 0)), (3, .113, .213, (-.002, .001, .003, 0)), (4, .255, .4, (.002, 0, -.003, .001))):
        lay(p, P_, f"deck-{k}", "pallet", "pine", quad(-.6, .6, z0, z1, bow, .4), .122, .144, model=True)
    lay(p, E_, "deck-edge", "pallet", "pine", quad(-.6, .6, .1, .144, (.002, .001, .002, 0), .6), -.401, -.2)
    lay(p, F_, "deck-edge", "pallet", "pine", quad(-.4, .4, .1, .144, (.002, 0, .002, .001), .4), .3, .601)
    touch(p, E_, "deck-edge-shade", "pallet", "pine2", [(-.3, .108), (.1, .104), (.594, .105, K), (.596, .136), (.42, .122), (.1, .118)], -.405, -.4)
    touch(p, F_, "deck-edge-shade", "pallet", "pine2", [(-.2, .106), (.1, .104), (.394, .105, K), (.396, .137), (.25, .121), (0, .116)], .6, .605)
    touch(p, E_, "block-shade", "pallet", "pine2", [(-.54, .027), (-.461, .026, K), (-.46, .093), (-.482, .068), (-.5, .04)], -.405, -.4, more=([(0, .027), (.067, .026, K), (.068, .09), (.045, .07), (.03, .042)], [(.5, .027), (.594, .026, K), (.595, .094), (.565, .064), (.545, .042)]))
    touch(p, F_, "block-shade", "pallet", "pine2", [(-.36, .027), (-.306, .026, K), (-.305, .088), (-.325, .06)], .599, .605, more=([(.01, .027), (.067, .026, K), (.068, .093), (.045, .062)], [(.34, .027), (.394, .026, K), (.395, .09), (.372, .06)]))
    touch(p, P_, "deck-shade", "pallet", "pine2", [(.47, -.39), (.592, -.394, K), (.594, -.29), (.55, -.35)], .143, .149, more=([(.48, -.066), (.592, -.068, K), (.594, .035), (.555, -.022)], [(.47, .262), (.592, .26, K), (.594, .36), (.55, .305)], [(-.592, -.206), (-.5, -.206), (-.47, -.19), (-.54, -.178)], [(-.592, .12), (-.51, .118), (-.48, .135), (-.55, .148)]))
    touch(p, E_, "knot", "pallet", "knot", ring(-.53, .066, [.011, .008, .012, .009, .01]), -.406, -.401)
    line(p, E_, "stamp", "pallet", [(-.04, .058), (-.02, .078), (.018, .077), (.028, .06), (.005, .047), (-.03, .048)], -.406, -.401)
    line(p, F_, "end-grain", "pallet", [(-.385, .05), (-.36, .076), (-.328, .084)], .6, .606)
    for k, a in enumerate(([(-.58, -.33), (-.52, -.324), (-.455, -.33)], [(-.585, .02), (-.53, .026), (-.46, .02)], [(-.58, .33), (-.52, .338), (-.45, .333)], [(.46, .165), (.53, .17), (.585, .163)])):
        line(p, P_, f"grain-{k}", "pallet", a, .144, .15, model=.003, material="softwood")

    lay(p, E_, "foam-sheet", "pallet", "foam", quad(-.44, .44, .144, .174, (0, .002, 0, -.002)), -.4, .4)
    lay(p, F_, "foam-sheet", "pallet", "foam", quad(-.4, .4, .144, .174, (0, .002, 0, -.002)), -.44, .44)
    lay(p, P_, "foam-sheet", "pallet", "foam", quad(-.44, .44, -.4, .4, (.002, .003, -.002, -.003)), .144, .174, model=True)
    touch(p, E_, "foam-shade", "pallet", "foam2", [(-.1, .149), (.2, .147), (.434, .149, K), (.435, .168), (.3, .16), (.1, .157)], -.404, -.4)
    touch(p, F_, "foam-shade", "pallet", "foam2", [(-.05, .149), (.2, .147), (.394, .149, K), (.395, .168), (.26, .16), (.1, .157)], .44, .444)


def unit50(p):
    shell = octagon(.42, .07, (.003, -.003, -.002, .003))
    slots = (quad(.335, .395, -.28, .28, (0, .002, 0, -.002)), quad(-.28, .28, .335, .395, (.002, 0, -.002, 0)), quad(-.395, -.335, -.28, .28, (0, -.002, 0, .002)), quad(-.28, .28, -.395, -.335, (-.002, 0, .002, 0)))
    mouth = ring(0, 0, [.235, .234, .236, .235, .233, .235, .236, .234, .235, .236, .234, .235])
    under(p, P_, "casing", "unit", "bare", shell, ((.178, .194), (.182, .195), (.186, .196)))
    lay(p, P_, "casing-top-plate", "unit", "zinc", shell, .174, .194, model=True)
    touch(p, P_, "plate-shade", "unit", "zinc2", [(-.05, -.4), (.2, -.408), (.345, -.41, K), (.41, -.345, K), (.408, -.1), (.402, .12), (.375, -.1), (.32, -.27), (.18, -.35)], .169, .174)
    line(p, P_, "plate-crease", "unit", [(-.3, .29), (-.16, .15), (-.03, .035)], .17, .174)
    body(p, P_, "casing-wall", "unit", "zinc", shell, .194, .404, holes=(octagon(.398, .062),))
    body(p, P_, "casing-lining", "unit", "zinc2", octagon(.399, .062), .194, .199, role="texture")
    touch(p, P_, "slot-depth", "unit", "zinc2", slots[0], .197, .2, more=slots[1:], model=False)
    lay(p, P_, "drain-pan", "unit", "pan", shell, .404, .464, more=(mouth, *slots), model=True)
    touch(p, P_, "slot-light", "unit", "bare", [(.372, -.262), (.388, -.264, K), (.389, .04), (.383, .24), (.377, .05)], .2, .203, more=([(-.24, -.35), (0, -.342), (.262, -.342, K), (.262, -.352), (0, -.354)],), model=False)
    touch(p, P_, "pan-shade", "unit", "pan2", [(.292, -.412), (.346, -.409, K), (.409, -.346, K), (.411, -.29), (.375, -.31), (.345, -.345), (.31, -.372)], .464, .469, more=(crescent(0, 0, .252, .304, -84, 24, 8),))
    touch(p, P_, "pan-lime", "unit", "lime", [(-.31, .16), (-.27, .21), (-.21, .27), (-.25, .3), (-.3, .29), (-.325, .23)], .464, .4675, more=([(.21, .25), (.27, .23), (.3, .27), (.25, .31), (.2, .3)], [(-.3, -.25), (-.24, -.29), (-.2, -.25), (-.24, -.22)]))
    line(p, P_, "drain-channel-a", "unit", [(-.27, -.1), (-.286, .05), (-.225, .18), (-.1, .27)], .464, .469, model=.003, material=EPS)
    line(p, P_, "drain-channel-b", "unit", [(.29, .05), (.24, .165), (.13, .262)], .464, .469, model=.003, material=EPS)
    line(p, P_, "pump-float", "unit", [(.3, .3), (.343, .302), (.345, .343), (.302, .345), (.3, .302)], .464, .469, model=.003, material=EPS)

    lay(p, E_, "casing", "unit", "zinc", quad(-.42, .42, .174, .404, (.002, .003, .002, -.004), .45), -.42, .42)
    lay(p, E_, "drain-pan", "unit", "pan", quad(-.42, .42, .404, .464, (.002, .002, -.003, -.002), .4), -.4205, .42)
    touch(p, E_, "casing-shade", "unit", "zinc2", [(.02, .183), (.2, .18), (.349, .181, K), (.348, .36), (.322, .31), (.27, .245), (.15, .205)], -.425, -.42)
    touch(p, E_, "casing-corner", "unit", "zinc2", [(.372, .182), (.414, .181, K), (.415, .397, K), (.4, .33), (.382, .26)], -.421, -.35, model=False)
    body(p, P_, "corner-near", "unit", "zinc2", [(.392, -.38, K), (.42, -.352, K), (.4245, -.356, K), (.3965, -.384, K)], .182, .392, role="texture")
    body(p, P_, "corner-far", "unit", "zinc2", [(.352, .42, K), (.38, .392, K), (.3845, .3965, K), (.356, .4245, K)], .182, .392, role="texture")
    touch(p, E_, "casing-scuff", "unit", "bare", [(.15, .342), (.2, .358), (.27, .354), (.31, .336), (.26, .34), (.2, .345)], -.424, -.42)
    touch(p, E_, "casing-rust", "unit", "rust", [(-.355, .28), (-.335, .283), (-.31, .279), (-.312, .305), (-.322, .335), (-.332, .31), (-.345, .3)], -.4245, -.42, more=([(.305, .278), (.33, .282), (.352, .279), (.345, .296), (.332, .316), (.318, .294)],))
    touch(p, E_, "pan-shade", "unit", "pan2", [(.05, .411), (.25, .408), (.349, .409, K), (.349, .452), (.29, .431), (.18, .42)], -.4245, -.42, more=([(.358, .409), (.414, .409, K), (.415, .458, K), (.385, .44)],), model=False)
    body(p, E_, "pan-side-shade", "unit", "pan2", lifted([(.05, .411), (.25, .408), (.349, .409, K), (.349, .452), (.29, .431), (.18, .42)]), -.4245, -.42, role="texture")
    touch(p, E_, "pan-stain", "unit", "lime", [(-.33, .46), (-.3, .459), (-.302, .43), (-.312, .409), (-.32, .435)], -.4245, -.42, more=([(-.1, .46), (-.066, .459), (-.07, .438), (-.083, .418), (-.094, .44)],))
    line(p, E_, "casing-seam", "unit", [(-.415, .219), (-.3, .2205), (-.21, .219)], -.425, -.42, model=.003)
    line(p, E_, "casing-edge-rear", "unit", [(-.35, .182), (-.352, .29), (-.35, .396)], -.425, -.42, model=.003)
    line(p, E_, "casing-dust", "unit", [(-.345, .394), (-.1, .397), (.2, .394)], -.425, -.42, model=.003)
    line(p, E_, "casing-scratch", "unit", [(.14, .334), (.21, .35), (.3, .328)], -.4255, -.42)

    under(p, F_, "casing", "unit", "bare", quad(-.42, .42, .174, .404), ((-.412, .412), (-.416, .416)))
    lay(p, F_, "casing", "unit", "zinc", quad(-.42, .42, .174, .404, (.002, .003, .002, -.004), .55), -.42, .42)
    lay(p, F_, "drain-pan", "unit", "pan", quad(-.42, .42, .404, .464, (.002, .002, -.003, -.002), .6), -.42, .4205)
    touch(p, F_, "casing-front-shade", "unit", "zinc2", [(-.3, .186), (-.05, .18), (.349, .181, K), (.349, .286), (.3, .262), (.19, .238), (.02, .222), (-.16, .204)], .42, .425)
    touch(p, F_, "casing-front-corner", "unit", "zinc2", [(.372, .182), (.414, .181, K), (.415, .397, K), (.4, .33), (.38, .25)], .35, .421, model=False)
    touch(p, F_, "casing-rear-shade", "unit", "zinc2", [(-.05, .397), (.15, .4), (.349, .398, K), (.348, .22), (.32, .27), (.25, .34), (.1, .378)], -.425, -.42)
    touch(p, F_, "pan-front-shade", "unit", "pan2", [(.02, .411), (.22, .408), (.349, .409, K), (.349, .452), (.28, .43), (.15, .42)], .42, .4245)
    touch(p, F_, "pan-front-stain", "unit", "lime", [(-.14, .46), (-.1, .459), (-.104, .434), (-.118, .41), (-.13, .436)], .42, .4245)
    line(p, F_, "casing-front-seam", "unit", [(-.345, .219), (-.1, .221), (.17, .219)], .42, .425, model=.003)
    line(p, F_, "casing-front-edge", "unit", [(-.35, .182), (-.352, .29), (-.35, .396)], .42, .425, model=.003)

    for tag, sx, sz in (("front-left", 1, 1), ("front-right", 1, -1), ("rear-left", -1, 1), ("rear-right", -1, -1)):
        x0, x1 = (.299, .361) if sx > 0 else (-.361, -.299)
        angle = [(sz * .42, .217, K), (sz * .46, .217, K), (sz * .46, .2265, K), (sz * .4295, .2265, K), (sz * .4285, .274, K), (sz * .42, .274, K)]
        body(p, F_, f"lug-{tag}", "unit", "zinc", angle, x0, x1)
        if sx > 0: lay(p, F_, f"lug-{tag}", "unit", "zinc", angle, x0, x1)
        if sz < 0: lay(p, E_, f"lug-{tag}", "unit", "bare", quad(x0, x1, .217, .274, (0, .001, .002, 0)), -.46, -.42)
        lay(p, P_, f"lug-{tag}", "unit", "zinc", quad(x0, x1, min(sz * .42, sz * .46), max(sz * .42, sz * .46), (0, .001, 0, -.001)), .217, .274)
    touch(p, E_, "lug-shade", "unit", "zinc2", [(-.36, .218, K), (-.3, .218, K), (-.3, .236), (-.33, .23)], -.464, -.42, more=([(.3, .218, K), (.36, .218, K), (.36, .238), (.33, .23)],), model=False)

    lay(p, E_, "control-box", "unit", "box", quad(-.2, .06, .214, .354, (.002, .002, -.002, -.003), .4), -.475, -.42, model=True)
    lay(p, F_, "control-box", "unit", "box", quad(-.475, -.42, .214, .354, (0, .001, .001, -.002)), -.2, .06)
    lay(p, P_, "control-box", "unit", "box", quad(-.2, .06, -.475, -.42, (.002, 0, 0, -.001), .4), .214, .354)
    touch(p, E_, "control-box-shade", "unit", "box2", [(-.17, .22), (-.05, .219), (.054, .22, K), (.055, .345), (.035, .3), (.012, .255), (-.06, .236)], -.4785, -.475)
    touch(p, E_, "control-box-core", "unit", "box3", [(-.02, .222), (.054, .221, K), (.055, .29), (.04, .25)], -.481, -.4785)
    touch(p, F_, "control-box-side", "unit", "box2", [(-.455, .22), (-.424, .22, K), (-.424, .33), (-.44, .27)], .06, .0635)
    touch(p, P_, "control-box-top", "unit", "box2", [(-.05, -.47), (.054, -.47, K), (.055, -.428), (.02, -.45)], .354, .3575)
    touch(p, E_, "type-plate", "unit", "plate", quad(-.172, -.072, .272, .332, (.001, .001, -.001, 0)), -.479, -.475)
    for k, y, x in ((0, .318, -.09), (1, .302, -.104), (2, .287, -.094)):
        line(p, E_, f"type-line-{k}", "unit", [(-.16, y), (-.13, y + .001), (x, y)], -.4815, -.479, mm=.12)

    for tag, y in (("supply", .262), ("return", .332)):
        spout(p, f"sleeve-{tag}", "sleeve", (5.222, 5.45, 5.35), y, -.22, (E_, F_, P_), (.42, .021, .021), (.436, .022, .022), (.45, .02, .02), line=False)
        spout(p, f"stub-{tag}", "cu", (5.22, 5.49, 5.345), y, -.22, (E_, F_, P_), (.448, .012, .012), (.464, .012, .0125), (.479, .0045, .0165), (.492, .0035, .0175))
        spout(p, f"crimp-{tag}", "cu2", (5.223, 5.492, 5.36), y, -.22, (E_, F_, P_), (.4795, .0052, .013), (.4925, .0042, .0145), line=False)
    spout(p, "drain-stub", "pvc", (4.78, 5.47, 5.245), .229, .22, (E_, F_, P_), (.42, .0165, .0165), (.446, .017, .017), (.47, .016, .016))
    spout(p, "drain-bore", "bore", (4.77, 5.471, 5.2), .229, .22, (F_,), (.468, .009, .009), (.4708, .009, .009), line=False)


def fan50(p):
    wheel = ring(0, 0, [.21, .209, .211, .21, .208, .21, .211, .209, .21, .21, .211, .209])
    lay(p, P_, "fan-backplate", "fan", "wheel", wheel, .3, .308, role="texture")
    drum(p, "fan-backplate", "fan", "wheel", .3, [[0, 0], [0, .21], [.008, .21], [.008, 0]])
    for k, a in enumerate((8, 60, 111, 163, 214, 265, 317)):
        at = lambda q, b: (q * math.cos(math.radians(a + b)), q * math.sin(math.radians(a + b)))
        touch(p, P_, f"fan-blade-{k}", "fan", "black", [(*at(.098, 2), K), at(.14, -9), at(.176, -21), (*at(.204, -35), K), (*at(.203, -42), K), at(.17, -30), at(.13, -17), (*at(.098, -8), K)], .308, .398)
    lay(p, P_, "fan-hub", "fan", "wheel", ring(0, 0, [.066, .064, .067, .065, .066, .064, .067, .065]), .308, .366, up=.04)
    drum(p, "fan-hub", "fan", "wheel", .308, [[0, 0], [0, .072], [.04, .064], [.058, .048], [.058, 0]])
    touch(p, P_, "fan-hub-shade", "fan", "black", [(-.03, -.045), (.01, -.058), (.045, -.036), (.058, .01), (.04, .0), (.016, -.03)], .357, .369, up=.04)
    lay(p, P_, "fan-shroud", "fan", "black", wheel, .398, .406, role="texture", more=(ring(0, 0, [.164, .165, .163, .165, .166, .164, .165, .163]),))
    drum(p, "fan-shroud", "fan", "black", .398, [[0, .164], [0, .209], [.008, .209], [.008, .164], [0, .164]])
    lay(p, P_, "bellmouth", "unit", "wheel", ring(0, 0, [.235, .234, .236, .235, .233, .235, .236, .234, .235, .236, .234, .235]), .406, .463, more=(ring(0, 0, [.198, .197, .199, .198, .198, .196, .198, .199, .197, .198]),))
    drum(p, "bellmouth", "unit", "wheel", .404, [[0, .2345], [.061, .2345], [.061, .218], [.045, .206], [.02, .199], [0, .198], [0, .2345]])
    touch(p, P_, "mouth-shade", "unit", "black", crescent(0, 0, .186, .231, 62, 236, 9), .44, .4675)
    touch(p, P_, "mouth-pool", "unit", "pit", crescent(0, 0, .176, .2, 96, 186, 7), .43, .462, up=.006)


def panel50(p):
    face = [(.79, -.475, K), (1.2, -.473), (1.66, -.475, K), (1.689, -.463), (1.7, -.435, K), (1.702, 0), (1.7, .435, K), (1.689, .463), (1.66, .475, K), (1.25, .473), (.79, .475, K), (.761, .463), (.75, .435, K), (.748, .05), (.75, -.435, K), (.761, -.463)]
    slots = (quad(1.565, 1.635, -.28, .28, (0, .002, 0, -.002)), quad(.945, 1.505, .34, .41, (.002, 0, -.002, 0)), quad(.815, .885, -.28, .28, (0, -.002, 0, .002)), quad(.945, 1.505, -.41, -.34, (-.002, 0, .002, 0)))
    for k, x0, x1 in ((0, .925, .975), (1, 1.475, 1.525)):
        lay(p, E_, f"foam-strip-{k}", "strips", "foam", quad(x0, x1, 0, .055, (0, .002, 0, -.002)), -.475, .475, model=True)
        lay(p, P_, f"foam-strip-{k}", "strips", "foam", quad(x0, x1, -.475, .475, (0, .003, 0, .003)), 0, .055)
    touch(p, E_, "strip-shade", "strips", "foam2", [(.945, .005), (.971, .004, K), (.972, .048), (.96, .028)], -.479, -.475, more=([(1.495, .005), (1.521, .004, K), (1.522, .048), (1.51, .028)],))
    touch(p, P_, "strip-top", "strips", "foam2", [(.955, -.47), (.971, -.47, K), (.973, -.1), (.97, .2), (.964, -.1)], .055, .058, more=([(1.505, -.47), (1.521, -.47, K), (1.523, -.05), (1.52, .25), (1.514, -.1)],), model=False)
    under(p, F_, "foam-strip", "strips", "foam", quad(-.475, .475, 0, .055), ((.93, 1.522), (.93, 1.523)))
    lay(p, F_, "foam-strip", "strips", "foam", quad(-.475, .475, 0, .055, (0, .001, -.001, -.001)), .925, 1.525)
    touch(p, F_, "strip-front-shade", "strips", "foam2", [(.0, .006), (.25, .004), (.469, .005, K), (.47, .046), (.38, .024), (.2, .016)], 1.525, 1.529)

    under(p, E_, "panel", "panel", "abs", quad(.75, 1.7, .055, .1), ((-.473, .47), (-.474, .47)))
    lay(p, E_, "panel", "panel", "abs", quad(.75, 1.7, .055, .1, (.001, .001, .002, -.001), .6), -.475, .475)
    touch(p, E_, "panel-aged", "panel", "aged", [(.756, .06), (.95, .058), (1.22, .06), (1.36, .072), (1.1, .078), (.92, .092), (.757, .094)], -.478, -.475)
    touch(p, E_, "panel-edge-shade", "panel", "abs2", [(1.34, .06), (1.55, .058), (1.694, .059, K), (1.695, .09), (1.62, .074), (1.5, .067)], -.479, -.475)
    line(p, E_, "panel-lip", "panel", [(.76, .088), (1.2, .0895), (1.69, .088)], -.48, -.475)
    under(p, F_, "panel", "panel", "abs", quad(-.475, .475, .055, .1), ((.754, 1.696), (.752, 1.698)))
    lay(p, F_, "panel", "panel", "abs", quad(-.475, .475, .055, .1, (.001, .001, .002, -.001), .4), .75, 1.7)
    touch(p, F_, "panel-front-aged", "panel", "aged", [(-.469, .06), (-.25, .058), (-.02, .062), (.05, .074), (-.2, .08), (-.36, .094), (-.468, .094)], 1.7, 1.703)
    touch(p, F_, "panel-front-shade", "panel", "abs2", [(.1, .06), (.3, .058), (.469, .059, K), (.47, .091), (.38, .072), (.25, .066)], 1.7, 1.704)
    touch(p, F_, "panel-rear-shade", "panel", "abs2", [(.05, .096), (.3, .097), (.469, .096, K), (.47, .064), (.36, .083), (.2, .09)], .746, .75)
    line(p, F_, "panel-front-lip", "panel", [(-.465, .088), (0, .0895), (.465, .088)], 1.7, 1.705)

    under(p, P_, "panel", "panel", "abs", face, ((.059, .062), (.063, .066), (.067, .07)))
    touch(p, P_, "slot-dark", "panel", "gap", slots[0], .055, .058, more=slots[1:], up=.03)
    lay(p, P_, "panel-frame", "panel", "abs", face, .055, .1, more=slots)
    body(p, P_, "panel-frame", "panel", "abs", face, .055, .1, holes=(*slots, quad(.935, 1.515, -.29, .29)))
    touch(p, P_, "panel-aged", "panel", "aged", [(.76, .1), (.8, .02), (.806, .24), (.81, .33), (.93, .43), (1.16, .425), (1.3, .45), (1.1, .468), (.8, .467), (.758, .43)], .1, .1035, more=([(1.655, -.1), (1.69, -.2), (1.69, .15), (1.692, .42), (1.62, .466), (1.5, .45), (1.6, .42), (1.65, .3), (1.66, .1)], [(.77, -.43), (.9, -.467), (1.2, -.468), (1.0, -.445), (.84, -.42), (.79, -.3), (.758, -.25)]))
    touch(p, P_, "panel-shade", "panel", "abs2", [(1.24, -.462), (1.5, -.468), (1.655, -.468, K), (1.692, -.432, K), (1.694, -.24), (1.685, -.12), (1.676, -.3), (1.655, -.405), (1.55, -.44), (1.4, -.452)], .1, .1045)
    touch(p, P_, "receiver-window", "panel", "gap", quad(1.605, 1.663, -.44, -.402, (.001, 0, -.001, 0)), .1, .106, up=.001)
    for name in ("front", "left", "rear", "right"):
        louvre(p, name, ((0, 0, -.278, .0285, .005), (.001, .0005, -.05, .0295, .0065), (0, 0, .278, .0285, .005)), ((.014, .003, -.26, .009, .004), (.013, .0035, .02, .0135, .005), (.015, .003, .27, .008, .004)))

    lay(p, E_, "grille", "grille", "abs", quad(.936, 1.514, .063, .099, (0, .001, .001, 0)), -.29, .29)
    touch(p, E_, "grille-underside", "grille", "aged", [(.95, .066), (1.2, .065), (1.45, .067), (1.3, .076), (1.05, .078)], -.293, -.29, model=False)
    field = quad(.936, 1.514, -.289, .289, (.002, -.002, -.002, .002))
    under(p, P_, "grille", "grille", "abs", field, ((.066, .07), (.071, .075)), into=F_)
    lay(p, P_, "grille-hung", "grille", "abs", field, .063, .0885, into=F_)
    lay(p, P_, "grille", "grille", "abs", field, .063, .0885, up=.013, model=True)
    body(p, P_, "grille-well", "grille", "gap", quad(.956, 1.494, -.268, .268, (.002, 0, -.002, 0)), .0885, .0905, role="texture")
    wells = [[(x - w, z0), (x + w * .7, z0 - .003), (x + w, .02), (x + w * .6, z1), (x - w * .7, z1 + .002), (x - w, -.04)] for x, w, z0, z1 in
             ((.982, .008, -.255, .262), (1.036, .0085, -.262, .256), (1.09, .008, -.258, .262), (1.144, .009, -.262, .258), (1.198, .008, -.256, .262), (1.252, .0085, -.262, .254), (1.306, .009, -.26, .262), (1.36, .0085, -.262, .259), (1.414, .009, -.259, .262), (1.468, .009, -.262, .257))]
    touch(p, P_, "grille-gaps", "grille", "gap", wells[0], .0885, .091, more=wells[1:], up=.012, model=False)
    touch(p, P_, "grille-gaps", "grille", "gap", wells[0], .0885, .091, more=wells[1:], model=False, into=F_)
    for k, (x, sway) in enumerate(((.957, .001), (1.009, -.001), (1.063, .0015), (1.117, 0), (1.171, -.001), (1.225, .001), (1.279, 0), (1.333, -.0015), (1.387, .001), (1.441, 0), (1.493, -.001))):
        body(p, P_, f"grille-slat-{k}", "grille", "abs", quad(x - .0145, x + .0145, -.272, .272, (0, sway, 0, sway)), .0885, .1005)
    touch(p, P_, "grille-aged", "grille", "aged", [(.95, .05), (1.02, .12), (1.05, .22), (1.17, .284), (1.02, .283), (.945, .28)], .0995, .102, up=.004, more=([(1.36, -.284), (1.5, -.284, K), (1.507, -.12), (1.47, -.2)],))
    line(p, P_, "grille-latch", "panel", [(1.512, -.03), (1.5, -.028), (1.499, .028), (1.512, .031)], .1, .106, model=.003, material=ABS)


def s100(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.63, 0.0), (.2, .01), (1.0, 0.0), (1.53, .006), (1.63, -.028), (.6, -.05), (-.57, -.04)])
    s.ground(F_, "ground", ROOT, [(-.5, 0.0), (0, .01), (.5, .006), (.6, -.03), (.05, -.05), (-.47, -.04)])
    s.ground(P_, "ground", ROOT, [(-.55, -.39), (0, -.38), (.58, -.385), (.597, .05), (.602, .16), (.638, -.12), (.652, -.4), (.6, -.488), (.3, -.505), (-.1, -.524), (-.42, -.495), (-.56, -.435)])
    s.ground(P_, "ground-strip-rear", ROOT, [(.932, -.455), (.965, -.455), (.97, .2), (1.0, -.1), (1.012, -.45), (.995, -.527), (.945, -.53)])
    s.ground(P_, "ground-strip-front", ROOT, [(1.482, -.455), (1.515, -.455), (1.521, .15), (1.552, -.15), (1.563, -.46), (1.543, -.531), (1.495, -.525)])
    gaps = (quad(-.45, -.08, .028, .096, (0, .003, 0, -.003)), quad(.08, .45, .026, .097, (.002, -.003, 0, .003)))
    lay(p, E_, "pallet", "pallet", "pine", quad(-.6, .6, 0, .144, (0, .003, .002, -.003), .4), -.4, -.3, more=gaps)
    for tag, z0, z1 in (("near", -.4, -.296), ("mid", -.074, .076), ("far", .298, .4)):
        body(p, E_, f"runner-{tag}", "pallet", "pine", quad(-.6, .6, 0, .1, (0, .003, 0, -.003), .4), z0, z1, holes=gaps)
        lay(p, F_, f"runner-{tag}", "pallet", "pine", quad(z0, z1, 0, .1, (0, .003, 0, -.003)), .45, .6)
    lay(p, F_, "deck", "pallet", "pine", quad(-.4, .4, .1, .144, (.002, 0, .002, .001), .4), -.6, .601)
    lay(p, P_, "deck", "pallet", "pine", quad(-.6, .6, -.4, .4, (.004, -.004, -.004, .004), .42), .1, .144, model=True)
    touch(p, P_, "deck-gaps", "pallet", "pine2", [(-.594, -.25), (-.52, -.253), (-.45, -.249), (-.45, -.221), (-.52, -.219), (-.594, -.222)], .144, .15, more=([(-.594, .218), (-.52, .22), (-.45, .217), (-.45, .247), (-.52, .25), (-.594, .246)], [(.45, -.254), (.594, -.25), (.594, -.216), (.45, -.22)], [(.45, .22), (.594, .216), (.594, .25), (.45, .252)]))
    touch(p, P_, "deck-shade", "pallet", "pine2", [(.51, -.11), (.588, -.13), (.59, .1), (.56, .02), (.54, -.06)], .144, .152)
    touch(p, E_, "pallet-shade", "pallet", "pine2", [(-.2, .11), (.2, .105), (.588, .106, K), (.59, .136), (.4, .126), (.1, .125)], -.408, -.4, more=([(.49, .01), (.588, .01, K), (.589, .09), (.55, .05)], [(0, .012), (.066, .01, K), (.068, .088), (.04, .05)]))
    touch(p, F_, "pallet-shade", "pallet", "pine2", [(-.1, .108), (.15, .105), (.39, .106, K), (.39, .137), (.2, .124)], .6, .608, more=([(.33, .01), (.39, .01, K), (.39, .09), (.36, .05)],))
    lay(p, E_, "foam-sheet", "pallet", "foam", quad(-.44, .44, .144, .174), -.4, .4)
    lay(p, F_, "foam-sheet", "pallet", "foam", quad(-.4, .4, .144, .174), -.44, .44)
    lay(p, P_, "foam-sheet", "pallet", "foam", quad(-.44, .44, -.4, .4, (.004, .004, -.004, -.004)), .144, .174, model=True)
    touch(p, E_, "foam-shade", "pallet", "foam2", [(.0, .148), (.25, .147), (.43, .148, K), (.431, .172), (.2, .167)], -.408, -.4)
    touch(p, F_, "foam-shade", "pallet", "foam2", [(.0, .148), (.22, .147), (.39, .148, K), (.391, .172), (.18, .167)], .44, .448)

    shell = octagon(.42, .075, (.005, -.005, -.004, .005))
    slots = (quad(.331, .397, -.275, .28, (0, .003, 0, -.003)), quad(-.28, .276, .332, .397, (.003, 0, -.003, 0)), quad(-.397, -.332, -.28, .274, (0, -.003, 0, .003)), quad(-.275, .28, -.397, -.331, (-.003, 0, .003, 0)))
    under(p, P_, "casing", "unit", "bare", shell, ((.18, .19), (.186, .195), (.192, .2)))
    lay(p, P_, "casing-top-plate", "unit", "zinc", shell, .174, .196, model=True)
    touch(p, P_, "plate-shade", "unit", "zinc2", [(-.02, -.395), (.22, -.405), (.34, -.406, K), (.406, -.34, K), (.404, .08), (.36, -.15), (.29, -.29), (.15, -.36)], .166, .174)
    body(p, P_, "casing-wall", "unit", "zinc", shell, .196, .404, holes=(octagon(.396, .066),))
    body(p, P_, "casing-lining", "unit", "zinc2", octagon(.397, .066), .196, .204, role="texture")
    touch(p, P_, "slot-depth", "unit", "zinc2", slots[0], .2, .206, more=slots[1:], model=False)
    lay(p, P_, "fan-wheel", "fan", "wheel", ring(0, 0, [.21, .207, .212, .209, .211, .208, .21, .212]), .3, .404, role="texture")
    drum(p, "fan-wheel", "fan", "wheel", .3, [[0, 0], [0, .208], [.09, .208], [.09, .16], [.02, .155], [.02, 0]])
    touch(p, P_, "fan-hub", "fan", "black", ring(.004, -.004, [.07, .064, .072, .066, .07, .065]), .32, .372, up=.05)
    lay(p, P_, "drain-pan", "unit", "pan", shell, .404, .464, more=(ring(0, 0, [.214, .211, .216, .213, .21, .215, .212, .214]), *slots), model=True)
    touch(p, P_, "mouth-shade", "unit", "black", crescent(0, 0, .12, .206, 58, 240, 9), .41, .455, up=.012)
    touch(p, P_, "mouth-pool", "unit", "pit", crescent(0, 0, .15, .203, 92, 196, 7), .42, .46, up=.012)
    touch(p, P_, "pan-shade", "unit", "pan2", [(.285, -.408), (.34, -.408, K), (.408, -.34, K), (.41, -.285), (.36, -.31), (.315, -.36)], .464, .473, more=(crescent(0, 0, .24, .308, -72, 12, 7),))
    touch(p, P_, "pan-lime", "unit", "lime", [(-.31, .17), (-.24, .24), (-.17, .3), (-.27, .31), (-.32, .26)], .464, .471)

    lay(p, E_, "casing", "unit", "zinc", quad(-.42, .42, .174, .404, (.003, .005, .003, -.006), .45), -.42, .42)
    lay(p, E_, "drain-pan", "unit", "pan", quad(-.42, .42, .404, .464, (.003, .003, -.004, -.003), .4), -.4205, .42)
    touch(p, E_, "casing-shade", "unit", "zinc2", [(.08, .19), (.24, .184), (.342, .186, K), (.341, .35), (.3, .29), (.2, .22)], -.43, -.42)
    touch(p, E_, "casing-corner", "unit", "zinc2", [(.372, .188), (.408, .186, K), (.409, .39, K), (.386, .29)], -.421, -.35, model=False)
    body(p, P_, "corner-near", "unit", "zinc2", [(.386, -.382, K), (.418, -.35, K), (.426, -.358, K), (.394, -.39, K)], .186, .385, role="texture")
    body(p, P_, "corner-far", "unit", "zinc2", [(.35, .418, K), (.384, .384, K), (.392, .392, K), (.358, .426, K)], .186, .385, role="texture")
    touch(p, E_, "pan-side-shade", "unit", "pan2", [(.12, .414), (.3, .411), (.408, .412, K), (.409, .454), (.33, .436)], -.428, -.41, model=False)
    body(p, E_, "pan-side-shade", "unit", "pan2", [(.12, .414, K), (.25, .411), (.342, .412, K), (.342, .446, K), (.25, .43)], -.428, -.42, role="texture")
    touch(p, E_, "casing-rust", "unit", "rust", [(-.355, .28), (-.305, .279), (-.312, .32), (-.33, .345), (-.345, .31)], -.428, -.42)
    line(p, E_, "casing-seam", "unit", [(-.41, .226), (-.32, .229), (-.225, .226)], -.43, -.42, mm=.13)
    under(p, F_, "casing", "unit", "bare", quad(-.42, .42, .174, .404), ((-.408, .408), (-.414, .414)))
    lay(p, F_, "casing", "unit", "zinc", quad(-.42, .42, .174, .404, (.003, .005, .003, -.006), .55), -.42, .42)
    lay(p, F_, "drain-pan", "unit", "pan", quad(-.42, .42, .404, .464, (.003, .003, -.004, -.003), .6), -.42, .4205)
    touch(p, F_, "casing-front-shade", "unit", "zinc2", [(-.24, .194), (.05, .184), (.342, .186, K), (.342, .3), (.24, .264), (.04, .236), (-.12, .216)], .42, .43)
    touch(p, F_, "casing-front-corner", "unit", "zinc2", [(.372, .188), (.408, .186, K), (.409, .39, K), (.386, .29)], .35, .421, model=False)
    touch(p, F_, "casing-rear-shade", "unit", "zinc2", [(.02, .39), (.2, .396), (.342, .394, K), (.341, .23), (.29, .31), (.18, .36)], -.43, -.42)
    touch(p, F_, "pan-front-shade", "unit", "pan2", [(.08, .414), (.25, .411), (.342, .412, K), (.342, .446), (.22, .43)], .42, .428)
    line(p, F_, "casing-front-seam", "unit", [(-.34, .226), (-.12, .229), (.06, .226)], .42, .43, mm=.13)
    for tag, sx, sz in (("front-left", 1, 1), ("front-right", 1, -1), ("rear-left", -1, 1), ("rear-right", -1, -1)):
        x0, x1 = (.296, .364) if sx > 0 else (-.364, -.296)
        z0, z1 = (.418, .461) if sz > 0 else (-.461, -.418)
        lay(p, P_, f"lug-{tag}", "unit", "zinc2", quad(x0, x1, z0, z1, (0, .002, 0, -.002)), .211, .234, role="texture", model=True)
        if sx > 0: lay(p, F_, f"lug-{tag}", "unit", "zinc2", quad(z0, z1, .208, .238), x0, x1, role="texture")
        if sz < 0: lay(p, E_, f"lug-{tag}", "unit", "zinc2", quad(x0, x1, .208, .238, (0, 0, .003, 0)), z0, z1, role="texture")
    lay(p, E_, "control-box", "unit", "box", quad(-.2, .06, .214, .354, (.004, .003, -.003, -.004), .4), -.475, -.42, model=True)
    lay(p, F_, "control-box", "unit", "box", quad(-.475, -.42, .214, .354, (0, .002, .002, -.003)), -.2, .06)
    lay(p, P_, "control-box", "unit", "box", quad(-.2, .06, -.475, -.42, (.003, 0, 0, -.002), .4), .214, .354)
    touch(p, E_, "control-box-shade", "unit", "box2", [(-.14, .222), (-.02, .22), (.05, .222, K), (.051, .335), (.02, .285), (-.05, .24)], -.482, -.475)
    touch(p, F_, "control-box-side", "unit", "box2", [(-.455, .222), (-.427, .222, K), (-.427, .32), (-.445, .27)], .06, .067)
    touch(p, E_, "type-plate", "unit", "plate", quad(-.172, -.078, .272, .328, (.002, .001, -.002, 0)), -.482, -.475)
    for tag, y in (("supply", .26), ("return", .334)):
        spout(p, f"stub-{tag}", "cu2", (5.22, 5.49, 5.35), y, -.22, (E_, F_, P_), (.42, .0155, .0155), (.46, .016, .0165), (.477, .009, .02), (.493, .0075, .021), line=False)
    spout(p, "drain-stub", "pvc", (4.78, 5.47, 5.245), .229, .22, (E_, F_, P_), (.42, .017, .017), (.45, .018, .018), (.471, .017, .017))
    hangers(p, .0115)

    face = [(.795, -.475, K), (1.2, -.471), (1.655, -.475, K), (1.7, -.43, K), (1.704, 0), (1.7, .43, K), (1.655, .475, K), (1.25, .471), (.795, .475, K), (.75, .43, K), (.746, .05), (.75, -.43, K)]
    slots = (quad(1.563, 1.637, -.275, .28, (0, .003, 0, -.003)), quad(.945, 1.5, .338, .412, (.003, 0, -.003, 0)), quad(.813, .887, -.28, .276, (0, -.003, 0, .003)), quad(.95, 1.505, -.412, -.338, (-.003, 0, .003, 0)))
    for k, x0, x1 in ((0, .925, .975), (1, 1.475, 1.525)):
        lay(p, E_, f"foam-strip-{k}", "strips", "foam", quad(x0, x1, 0, .055, (0, .003, 0, -.003)), -.475, .475, model=True)
        lay(p, P_, f"foam-strip-{k}", "strips", "foam", quad(x0, x1, -.475, .475, (0, .005, 0, .005)), 0, .055)
    touch(p, E_, "strip-shade", "strips", "foam2", [(.94, .006), (.97, .005, K), (.971, .05)], -.482, -.475, more=([(1.49, .006), (1.52, .005, K), (1.521, .05)],))
    under(p, F_, "foam-strip", "strips", "foam", quad(-.475, .475, 0, .055), ((.93, 1.519), (.93, 1.522)))
    lay(p, F_, "foam-strip", "strips", "foam", quad(-.475, .475, 0, .055), .925, 1.525)
    touch(p, F_, "strip-front-shade", "strips", "foam2", [(.05, .008), (.3, .005), (.465, .006, K), (.466, .048), (.3, .025)], 1.525, 1.532)
    under(p, E_, "panel", "panel", "abs", quad(.75, 1.7, .055, .1), ((-.472, .47), (-.474, .47)))
    lay(p, E_, "panel", "panel", "abs", quad(.75, 1.7, .055, .1, (.002, .002, .002, -.002), .6), -.475, .475)
    touch(p, E_, "panel-edge-aged", "panel", "aged", [(.758, .062), (1.0, .059), (1.28, .064), (1.05, .078), (.86, .093), (.759, .092)], -.481, -.475)
    touch(p, E_, "panel-edge-shade", "panel", "abs2", [(1.36, .062), (1.55, .059), (1.69, .061, K), (1.691, .093), (1.58, .075)], -.482, -.475)
    under(p, F_, "panel", "panel", "abs", quad(-.475, .475, .055, .1), ((.758, 1.692), (.754, 1.696)))
    lay(p, F_, "panel", "panel", "abs", quad(-.475, .475, .055, .1, (.002, .002, .002, -.002), .4), .75, 1.7)
    touch(p, F_, "panel-front-aged", "panel", "aged", [(-.467, .062), (-.2, .059), (.02, .065), (-.2, .08), (-.36, .093), (-.466, .092)], 1.7, 1.706)
    touch(p, F_, "panel-front-shade", "panel", "abs2", [(.12, .062), (.3, .059), (.465, .061, K), (.466, .093), (.35, .075)], 1.7, 1.707)
    touch(p, F_, "panel-rear-shade", "panel", "abs2", [(.1, .093), (.3, .096), (.465, .094, K), (.466, .064), (.32, .082)], .743, .75)
    under(p, P_, "panel", "panel", "abs", face, ((.061, .066), (.067, .072)))
    touch(p, P_, "slot-dark", "panel", "gap", slots[0], .055, .06, more=slots[1:], up=.03)
    lay(p, P_, "panel-frame", "panel", "abs", face, .055, .1, more=slots)
    body(p, P_, "panel-frame", "panel", "abs", face, .055, .1, holes=(*slots, quad(.935, 1.515, -.29, .29)))
    touch(p, P_, "panel-aged", "panel", "aged", [(.76, .05), (.8, .2), (.82, .34), (.95, .435), (1.25, .45), (1.0, .465), (.8, .464), (.76, .42)], .1, .107, more=([(1.65, .05), (1.688, .1), (1.69, .42), (1.64, .463), (1.55, .44), (1.65, .33)],))
    touch(p, P_, "panel-shade", "panel", "abs2", [(1.2, -.455), (1.5, -.465), (1.65, -.465, K), (1.69, -.425, K), (1.691, -.1), (1.665, -.33), (1.58, -.43), (1.4, -.442)], .1, .109)
    for name in ("front", "left", "rear", "right"):
        louvre(p, name, ((0, 0, -.274, .027, .0075), (.0015, .001, -.04, .0285, .0085), (0, 0, .274, .027, .0075)), ((.013, .005, -.25, .01, .005), (.0125, .006, .03, .0145, .006), (.014, .005, .262, .009, .005)))
    lay(p, E_, "grille", "grille", "abs", quad(.936, 1.514, .062, .099, (0, .002, .002, 0)), -.29, .29)
    field = quad(.936, 1.514, -.289, .289, (.003, -.003, -.003, .003))
    under(p, P_, "grille", "grille", "abs", field, ((.066, .071), (.073, .078)), into=F_)
    lay(p, P_, "grille-hung", "grille", "abs", field, .062, .085, into=F_)
    lay(p, P_, "grille", "grille", "abs", field, .062, .085, up=.017, model=True)
    body(p, P_, "grille-well", "grille", "gap", quad(.958, 1.492, -.266, .266, (.003, 0, -.003, 0)), .085, .0885, role="texture")
    wells = [[(x - w, z0), (x + w * .7, z0 - .004), (x + w, .03), (x + w * .6, z1), (x - w * .7, z1 + .003), (x - w, -.05)] for x, w, z0, z1 in ((1.005, .0155, -.25, .258), (1.115, .016, -.258, .25), (1.225, .015, -.252, .258), (1.335, .016, -.258, .252), (1.445, .0165, -.255, .258))]
    touch(p, P_, "grille-gaps", "grille", "gap", wells[0], .085, .0895, more=wells[1:], up=.014, model=False)
    touch(p, P_, "grille-gaps", "grille", "gap", wells[0], .085, .0895, more=wells[1:], model=False, into=F_)
    for k, (x, sway) in enumerate(((.962, .002), (1.06, -.002), (1.17, .002), (1.28, -.001), (1.39, .002), (1.488, -.002))):
        w = .024 if k in (0, 5) else .034
        body(p, P_, f"grille-slat-{k}", "grille", "abs", quad(x - w, x + w, -.27, .27, (0, sway, 0, sway)), .085, .101)
    touch(p, P_, "grille-aged", "grille", "aged", [(.95, .04), (1.03, .14), (1.08, .24), (1.2, .28), (.99, .279), (.946, .26)], .1, .105, up=.004)


def s200(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.64, 0.0), (.2, .02), (1.0, 0.0), (1.54, .012), (1.67, -.045), (.6, -.1), (-.55, -.075)])
    s.ground(F_, "ground", ROOT, [(-.5, 0.0), (0, .02), (.52, .01), (.68, -.05), (.05, -.1), (-.46, -.075)])
    s.ground(P_, "ground", ROOT, [(-.52, -.38), (.2, -.37), (.575, -.38), (.598, .12), (.66, -.12), (.688, -.42), (.6, -.53), (.15, -.565), (-.3, -.55), (-.53, -.45)])
    s.ground(P_, "ground-strip-rear", ROOT, [(.93, -.44), (.965, -.44), (.975, .12), (1.022, -.15), (1.04, -.47), (1.01, -.565), (.945, -.56)])
    s.ground(P_, "ground-strip-front", ROOT, [(1.48, -.44), (1.515, -.44), (1.525, .06), (1.572, -.2), (1.588, -.48), (1.555, -.56), (1.492, -.568)])
    comb = [(-.6, 0, K), (-.45, .002, K), (-.448, .098, K), (-.085, .1, K), (-.08, 0, K), (.08, .002, K), (.084, .1, K), (.45, .098, K), (.452, 0, K), (.6, .002, K), (.603, .144, K), (0, .148), (-.603, .144, K)]
    lay(p, E_, "pallet", "pallet", "pine", comb, -.4, -.2)
    for tag, z0, z1 in (("near", -.4, -.296), ("mid", -.075, .077), ("far", .298, .4)):
        for k, x0, x1 in ((0, -.6, -.448), (1, -.083, .084), (2, .45, .6)): body(p, E_, f"foot-{tag}-{k}", "pallet", "pine", quad(x0, x1, 0, .1, (0, .004, 0, -.004)), z0, z1)
    lay(p, F_, "pallet", "pallet", "pine", [(-.4, 0, K), (-.296, .002, K), (-.294, .098, K), (-.08, .1, K), (-.075, 0, K), (.077, .002, K), (.08, .1, K), (.296, .098, K), (.298, 0, K), (.4, .002, K), (.403, .144, K), (0, .148), (-.402, .144, K)], -.6, .6)
    lay(p, P_, "deck", "pallet", "pine", quad(-.6, .6, -.4, .4, (.008, -.007, -.006, .008), .42), .1, .144, model=True)
    touch(p, P_, "deck-shade", "pallet", "pine2", [(.46, -.385), (.585, -.385, K), (.588, .2), (.545, 0), (.52, -.24)], .144, .16)
    touch(p, E_, "pallet-shade", "pallet", "pine2", [(.3, .105), (.588, .1, K), (.587, .01, K), (.53, .012), (.52, .075)], -.415, -.4)
    touch(p, F_, "pallet-shade", "pallet", "pine2", [(.1, .105), (.388, .1, K), (.387, .01, K), (.335, .012), (.33, .075)], .6, .615)
    lay(p, E_, "foam-sheet", "pallet", "foam2", quad(-.44, .44, .144, .178), -.4, .4, role="texture")
    lay(p, F_, "foam-sheet", "pallet", "foam2", quad(-.4, .4, .144, .178), -.44, .44, role="texture")
    lay(p, P_, "foam-sheet", "pallet", "foam", quad(-.44, .44, -.4, .4, (.006, .006, -.006, -.006)), .144, .174, role="texture", model=True)

    shell = octagon(.42, .085, (.008, -.008, -.006, .008))
    under(p, P_, "casing", "unit", "bare", shell, ((.185, .195), (.192, .202), (.199, .206)))
    lay(p, P_, "casing-top-plate", "unit", "zinc", shell, .174, .204, model=True)
    touch(p, P_, "plate-shade", "unit", "zinc2", [(.0, -.38), (.32, -.395, K), (.395, -.32, K), (.39, .05), (.33, -.18), (.2, -.31)], .159, .174)
    body(p, P_, "casing-wall", "unit", "zinc", shell, .204, .404, holes=(octagon(.385, .074),))
    lay(p, P_, "fan-wheel", "fan", "black", ring(0, 0, [.195, .188, .198, .191, .196, .189, .197]), .21, .33, role="texture")
    drum(p, "fan-wheel", "fan", "black", .204, [[0, 0], [0, .192], [.126, .192], [.126, .13], [.09, .12], [.09, 0]], role="texture")
    lay(p, P_, "drain-pan", "unit", "pan", shell, .404, .464, more=(ring(0, 0, [.205, .199, .208, .202, .2, .207, .203]),), model=True)
    touch(p, P_, "mouth-pool", "unit", "pit", crescent(0, 0, .09, .196, 66, 226, 7), .37, .44)
    touch(p, P_, "pan-shade", "unit", "pan2", [(.1, -.33), (.22, -.395), (.32, -.4, K), (.4, -.32, K), (.392, -.17), (.335, -.09), (.29, -.18), (.2, -.27)], .464, .482)
    lay(p, E_, "casing", "unit", "zinc", quad(-.42, .42, .174, .464, (.006, .008, -.005, -.01), .45), -.42, .42)
    touch(p, E_, "drain-pan", "unit", "pan", quad(-.408, .404, .404, .458, (.006, 0, 0, 0), .4), -.421, .42, model=False)
    touch(p, E_, "casing-shade", "unit", "zinc2", [(.06, .2), (.28, .19), (.405, .194, K), (.404, .4, K), (.35, .32), (.24, .245)], -.422, -.34, model=False)
    body(p, E_, "casing-shade", "unit", "zinc2", [(.06, .2, K), (.2, .19), (.336, .19, K), (.336, .33, K), (.24, .245)], -.436, -.42, role="texture")
    body(p, P_, "corner-near", "unit", "zinc2", [(.374, -.382, K), (.418, -.338, K), (.43, -.35, K), (.386, -.394, K)], .19, .385, role="texture")
    body(p, P_, "corner-far", "unit", "zinc2", [(.338, .418, K), (.38, .376, K), (.392, .388, K), (.35, .43, K)], .19, .385, role="texture")
    under(p, F_, "casing", "unit", "bare", quad(-.42, .42, .174, .464), ((-.4, .4), (-.41, .41)))
    lay(p, F_, "casing", "unit", "zinc", quad(-.42, .42, .174, .464, (.006, .008, -.005, -.01), .55), -.42, .42)
    touch(p, F_, "drain-pan", "unit", "pan", quad(-.408, .404, .404, .458, (.006, 0, 0, 0), .6), -.421, .421, model=False)
    touch(p, F_, "casing-front-shade", "unit", "zinc2", [(-.14, .205), (.12, .19), (.405, .194, K), (.404, .33), (.3, .29), (.1, .262)], .34, .423, model=False)
    body(p, F_, "casing-front-shade", "unit", "zinc2", [(-.14, .205, K), (.12, .19), (.336, .19, K), (.336, .3, K), (.1, .262)], .42, .436, role="texture")
    touch(p, F_, "casing-rear-shade", "unit", "zinc2", [(.04, .39), (.2, .396), (.336, .392, K), (.336, .24, K), (.24, .33)], -.436, -.42)
    for tag, sx, sz in (("front-left", 1, 1), ("front-right", 1, -1), ("rear-left", -1, 1), ("rear-right", -1, -1)):
        x0, x1 = (.295, .365) if sx > 0 else (-.365, -.295)
        z0, z1 = (.415, .465) if sz > 0 else (-.465, -.415)
        lay(p, P_, f"lug-{tag}", "unit", "zinc2", quad(x0, x1, z0, z1), .202, .242, role="texture", model=True)
        if sx > 0: lay(p, F_, f"lug-{tag}", "unit", "zinc2", quad(z0, z1, .2, .245), x0, x1, role="texture")
        if sz < 0 and sx < 0: lay(p, E_, f"lug-{tag}", "unit", "zinc2", quad(x0, x1, .2, .245), z0, z1, role="texture")
    lay(p, E_, "control-box", "unit", "box", quad(-.2, .06, .214, .354, (.007, .005, -.006, -.007), .4), -.475, -.42, role="texture", model=True)
    lay(p, F_, "control-box", "unit", "box2", quad(-.475, -.42, .214, .354, (0, 0, .003, -.004)), -.2, .06, role="texture")
    lay(p, P_, "control-box", "unit", "box2", quad(-.2, .06, -.475, -.415, (.004, 0, 0, 0), .4), .214, .354, role="texture")
    touch(p, E_, "control-box-shade", "unit", "box2", [(-.12, .226), (.045, .224, K), (.046, .33), (-.01, .27)], -.489, -.475)
    lay(p, E_, "stub-pair", "unit", "cu2", quad(.42, .49, .242, .352, (0, .005, 0, 0)), -.25, -.19, role="texture", model=True)
    lay(p, F_, "stub-pair", "unit", "cu2", quad(-.25, -.19, .242, .352, (0, .004, 0, -.004)), .42, .49, role="texture")
    lay(p, P_, "stub-pair", "unit", "cu2", quad(.42, .49, -.25, -.19, (0, .005, 0, 0)), .242, .352, role="texture")
    spout(p, "drain-stub", "pvc", (4.78, 5.47, 5.245), .229, .22, (F_, P_), (.42, .024, .024), (.47, .024, .024), line=False)
    hangers(p, .015, spread=.021)

    face = [(.8, -.475, K), (1.2, -.468), (1.65, -.475, K), (1.7, -.425, K), (1.706, 0), (1.7, .425, K), (1.65, .475, K), (1.25, .468), (.8, .475, K), (.75, .425, K), (.744, .05), (.75, -.425, K)]
    for k, x0, x1 in ((0, .922, .98), (1, 1.47, 1.528)):
        lay(p, E_, f"foam-strip-{k}", "strips", "foam2", quad(x0, x1, 0, .055), -.475, .475, role="texture")
        body(p, E_, f"foam-strip-{k}", "strips", "foam", quad(x0, x1, 0, .055), -.475, .475)
        lay(p, P_, f"foam-strip-{k}", "strips", "foam2", quad(x0, x1, -.475, .475, (0, .008, 0, .008)), 0, .055, role="texture")
    under(p, F_, "foam-strip", "strips", "foam", quad(-.475, .475, 0, .055), ((.93, 1.51), (.93, 1.52)))
    lay(p, F_, "foam-strip", "strips", "foam2", quad(-.47, .47, 0, .055), .922, 1.528, role="texture")
    under(p, E_, "panel", "panel", "abs", quad(.75, 1.7, .055, .1), ((-.472, .47),))
    lay(p, E_, "panel", "panel", "abs", quad(.75, 1.7, .052, .102, (.003, .002, .003, -.002), .6), -.475, .475)
    touch(p, E_, "panel-edge-aged", "panel", "aged", [(.765, .066), (1.1, .06), (1.5, .063), (1.3, .083), (.95, .092), (.766, .09)], -.485, -.475, model=False)
    body(p, E_, "panel-edge-aged", "panel", "aged", [(.765, .062, K), (1.2, .06), (1.685, .062, K), (1.685, .08), (1.2, .092), (.766, .094, K)], -.482, -.475, role="texture")
    under(p, F_, "panel", "panel", "abs", quad(-.475, .475, .055, .1), ((.765, 1.685), (.758, 1.692)))
    lay(p, F_, "panel", "panel", "abs", quad(-.475, .475, .052, .102, (.003, .002, .003, -.002), .4), .75, 1.7)
    touch(p, F_, "panel-front-aged", "panel", "aged", [(-.46, .066), (-.1, .06), (.28, .063), (.05, .083), (-.25, .092), (-.459, .09)], 1.7, 1.712)
    under(p, P_, "panel", "panel", "abs", face, ((.064, .072), (.074, .082)))
    lay(p, P_, "panel-frame", "panel", "abs", face, .055, .1)
    body(p, P_, "panel-frame", "panel", "abs", face, .055, .1, holes=(quad(.935, 1.515, -.29, .29),))
    touch(p, P_, "panel-aged", "panel", "aged", [(.77, .0), (.83, .2), (.86, .35), (1.05, .42), (1.4, .455), (.82, .455, K), (.768, .41, K)], .1, .114)
    touch(p, P_, "panel-shade", "panel", "abs2", [(1.2, -.43), (1.64, -.458, K), (1.683, -.415, K), (1.684, .05), (1.63, -.2), (1.56, -.36)], .1, .116)
    lay(p, E_, "grille", "grille", "aged", quad(.936, 1.514, .058, .097), -.29, .29, role="texture")
    field = quad(.936, 1.514, -.289, .289, (.006, -.006, -.006, .006))
    under(p, P_, "grille", "grille", "abs", field, ((.066, .074),), into=F_)
    lay(p, P_, "grille-hung", "grille", "aged", field, .058, .096, into=F_)
    lay(p, P_, "grille", "grille", "aged", field, .058, .096, up=.02, role="texture", model=True)
    touch(p, P_, "grille-shade", "grille", "gap", [(1.12, -.215), (1.27, -.262), (1.43, -.255), (1.488, -.18), (1.49, -.01), (1.455, .1), (1.43, -.05), (1.36, -.16), (1.24, -.2)], .096, .114, up=.01)
    touch(p, P_, "grille-shade", "grille", "gap", [(1.12, -.215), (1.27, -.262), (1.43, -.255), (1.488, -.18), (1.49, -.01), (1.455, .1), (1.43, -.05), (1.36, -.16), (1.24, -.2)], .096, .114, model=False, into=F_)


def s500(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.7, 0.0), (0, .04), (.62, .01), (.86, -.1), (.1, -.2)])
    s.ground(F_, "ground", ROOT, [(-.52, 0.0), (.1, .04), (.6, 0.0), (.85, -.11), (0, -.2)])
    s.ground(P_, "ground", ROOT, [(-.42, -.36), (.4, -.34), (.57, -.02), (.65, -.2), (.68, -.5), (.35, -.61), (-.36, -.57)])
    lay(p, E_, "pallet-block", "pallet", "pine", quad(-.6, .6, 0, .176, (0, 0, .008, 0)), -.42, .42, role="texture")
    lay(p, F_, "pallet-block", "pallet", "pine", quad(-.42, .42, 0, .176, (0, 0, .008, 0)), -.6, .6, role="texture")
    lay(p, P_, "pallet-block", "pallet", "pine", quad(-.6, .6, -.42, .42, (.012, 0, -.01, .012)), 0, .174, role="texture", model=True)
    touch(p, E_, "pallet-drop", "pallet", "pine2", [(.12, .055), (.36, .03), (.56, .04), (.57, .11), (.45, .125), (.27, .1)], -.45, -.42, model=False)
    body(p, E_, "pallet-drop", "pallet", "pine2", [(.05, .03, K), (.57, .03, K), (.565, .14, K), (.3, .09)], -.45, -.42, role="texture")
    shell = [(.42, -.37, K), (.427, 0), (.42, .37, K), (.37, .42, K), (0, .41), (-.37, .42, K), (-.42, .37, K), (-.411, 0), (-.42, -.37, K), (-.37, -.42, K), (0, -.426), (.37, -.42, K)]
    under(p, P_, "casing", "unit", "bare", shell, ((.2, .22), (.22, .24)))
    lay(p, P_, "casing-top-plate", "unit", "zinc", shell, .174, .249, role="texture", model=True)
    lay(p, P_, "casing", "unit", "pan", shell, .404, .464)
    mouth = ring(0, 0, [.235, .222, .24, .226, .232, .236, .224])
    body(p, P_, "casing", "unit", "zinc", shell, .249, .404, holes=(mouth,))
    body(p, P_, "drain-pan", "unit", "pan", shell, .404, .464, holes=(mouth,))
    touch(p, P_, "mouth", "unit", "black", mouth, .249, .33, up=.2)
    lay(p, E_, "casing", "unit", "zinc", quad(-.42, .42, .174, .464, (0, .012, -.012, -.012), .45), -.42, .42)
    touch(p, E_, "casing-drop", "unit", "zinc2", [(-.02, .245), (.16, .205), (.36, .21), (.39, .3), (.36, .36), (.22, .3)], -.422, -.35, model=False)
    body(p, E_, "casing-drop", "unit", "zinc2", [(-.02, .225, K), (.2, .2), (.365, .205, K), (.365, .37, K), (.2, .29)], -.455, -.42, role="texture")
    under(p, F_, "casing", "unit", "bare", quad(-.42, .42, .174, .464), ((-.39, .39), (-.405, .405)))
    lay(p, F_, "casing", "unit", "zinc", quad(-.42, .42, .174, .464, (0, .012, -.012, -.012), .55), -.42, .42)
    touch(p, F_, "casing-front-drop", "unit", "zinc2", [(-.2, .24), (.08, .205), (.34, .21), (.385, .28), (.3, .315), (.05, .29)], .35, .422, model=False)
    body(p, F_, "casing-front-drop", "unit", "zinc2", [(-.2, .24, K), (.08, .205), (.36, .21, K), (.365, .31, K), (.05, .29)], .42, .455, role="texture")
    lay(p, E_, "stub-block", "unit", "cu2", quad(.42, .495, .25, .36), -.2575, -.1825, role="texture", model=True)
    lay(p, P_, "stub-block", "unit", "cu2", quad(.42, .495, -.2575, -.1825), .25, .36, role="texture")
    under(p, F_, "panel", "panel", "abs", quad(-.475, .475, 0, .1), ((.78, 1.67), (.765, 1.685)))
    lay(p, E_, "panel", "panel", "aged", quad(.75, 1.7, 0, .1, (0, 0, .008, 0), .6), -.475, .475, role="texture")
    lay(p, F_, "panel", "panel", "aged", quad(-.475, .475, 0, .1, (0, 0, .008, 0), .4), .75, 1.7, role="texture")
    face = [(.8, -.475, K), (1.25, -.465), (1.65, -.475, K), (1.7, -.425, K), (1.71, .05), (1.7, .425, K), (1.65, .475, K), (1.2, .465), (.8, .475, K), (.75, .425, K), (.742, 0), (.75, -.425, K)]
    lay(p, P_, "panel", "panel", "aged", face, 0, .1, role="texture", model=True)
    touch(p, P_, "panel-drop", "panel", "gap", [(1.03, -.2), (1.2, -.3), (1.42, -.28), (1.52, -.13), (1.5, .14), (1.42, .02), (1.33, -.12), (1.19, -.17)], .1, .135)


SHEETS = [
    (50, s50,
     [("A cassette upside down: pale ultramarine casing under a drain pan of bare paper, the round mouth a wet neutral pool with seven curved blades and a sepia pool on the side of the light; beside it the wider grille panel, white plastic yellowed in ochre clouds.", "Eine Kassette kopfüber: helles ultramarines Gehäuse unter einer Kondensatwanne aus blankem Papier, die runde Öffnung eine nasse neutrale Lache mit sieben geschwungenen Schaufeln und einer Sepialache auf der Lichtseite; daneben die breitere Blende, weißer Kunststoff, in Ockerwolken vergilbt."),
      ("Main measures at true size, edges bowed by 1 to 4 mm. Hanger rods painted 15 mm wide instead of 10 mm, nuts 25 mm, lugs 9 mm thick, stubs 24 mm.", "Hauptmaße in wahrer Größe, Kanten um 1 bis 4 mm geschwungen. Aufhängestangen 15 mm breit gemalt statt 10 mm, Muttern 25 mm, Laschen 9 mm dick, Stutzen 24 mm."),
      ("Ten line-less brush strokes stand for the gaps of the fourteen grille slats; the bellmouth is one ring with a shade; nail rows and hatches of the pallet became four grain strokes.", "Zehn Pinselstriche ohne Linie stehen für die Lücken der vierzehn Gitterstäbe; der Ansaugtrichter ist ein Ring mit einem Schatten; Nagelreihen und Schraffuren der Palette wurden zu vier Maserungsstrichen."),
      ("Lug slots, cable gland, cover seam of the control box, crimp folds.", "Schlitze der Laschen, Kabelverschraubung, Deckelfuge des Schaltkastens, Quetschfalten.")],
     [("The casing is a hollow octagonal shell on a plate with a dark lining, closed by a drain pan that is cut through by the mouth and four slots; in the mouth sits a wheel of seven blades between backplate and shroud. The neutral touches wrap the near face, the cut corners and the front.", "Das Gehäuse ist eine hohle achteckige Schale auf einer Platte mit dunkler Auskleidung, geschlossen von einer Kondensatwanne, die Öffnung und vier Schlitze durchbrechen; in der Öffnung sitzt ein Rad aus sieben Schaufeln zwischen Rückplatte und Deckring. Die neutralen Tupfer umgreifen die nahe Seite, die abgeschnittenen Ecken und die Front."),
      ("True measures; second touches stand 3 to 5 mm proud, rods 15 mm thick, blades 90 mm high.", "Wahre Maße; zweite Tupfer stehen 3 bis 5 mm vor, Stangen 15 mm dick, Schaufeln 90 mm hoch."),
      ("Eleven raised slats over a dark well form the grille; the slots of the panel have a dark floor behind the slats; the pallet is built board by board.", "Elf erhabene Stäbe über einem dunklen Grund bilden das Gitter; die Schlitze der Blende haben einen dunklen Boden hinter den Lamellen; die Palette ist Brett für Brett gebaut."),
      ("Fan motor behind the backplate, coil, condensate pump, ground wash.", "Lüftermotor hinter der Rückplatte, Register, Kondensatpumpe, Bodenlavierung.")]),
    (100, s100,
     [("One wash per form: comb of the pallet, foam, blue casing, paper pan, dark mouth with four dark slots, yellowed panel with five broad grille strokes.", "Eine Lavierung je Form: Kamm der Palette, Schaumstoff, blaues Gehäuse, Papierwanne, dunkle Öffnung mit vier dunklen Schlitzen, vergilbte Blende mit fünf breiten Gitterstrichen."),
      ("Rods painted 23 mm wide, copper stubs 32 mm, grille strokes 32 mm; edges bow by 2 to 6 mm.", "Stangen 23 mm breit gemalt, Kupferstutzen 32 mm, Gitterstriche 32 mm; Kanten schwingen um 2 bis 6 mm."),
      ("The pallet side is one wash with two reserved openings, its deck one wash with four short gap touches; the fan is a pale disc with a dark hub under a crescent shade.", "Die Palettenseite ist eine Lavierung mit zwei ausgesparten Öffnungen, ihr Deck eine Lavierung mit vier kurzen Fugentupfern; der Lüfter ist eine helle Scheibe mit dunkler Nabe unter einem Sichelschatten."),
      ("Fan blades, pipe sleeves, nuts, drain channel, receiver window, text of the type plate, wood grain.", "Lüfterschaufeln, Rohrhüllen, Muttern, Ablaufrinne, Empfängerfenster, Schrift des Typenschilds, Holzmaserung.")],
     [("A hollow casing with a pierced pan and a dished fan wheel, a pallet of three runners under one deck, a panel with six raised bars over a dark well and four slats on their own pivots.", "Ein hohles Gehäuse mit durchbrochener Wanne und einem vertieften Lüfterrad, eine Palette aus drei Kufen unter einem Deck, eine Blende mit sechs erhabenen Stäben über dunklem Grund und vier Lamellen auf eigenen Achsen."),
      ("Second touches 6 to 10 mm proud; lugs are bars of 23 mm, slats 16 mm thick.", "Zweite Tupfer 6 bis 10 mm vorstehend; Laschen sind Stäbe von 23 mm, Lamellen 16 mm dick."),
      ("Skids and blocks merge to three runners with two openings each; the crushed stubs are one tapering body each.", "Kufen und Klötze verschmelzen zu drei Läufern mit je zwei Öffnungen; die gequetschten Stutzen sind je ein sich verjüngender Körper."),
      ("Sleeves, nuts, blades, bellmouth ring, ground wash.", "Hüllen, Muttern, Schaufeln, Trichterring, Bodenlavierung.")]),
    (200, s200,
     [("One wash per mass and one loose touch each: ochre comb, blue casing with a paper crown, white octagon round a black pool, yellowed square beside it.", "Eine Lavierung je Masse und je ein lockerer Tupfer: Ockerkamm, blaues Gehäuse mit Papierkrone, weißes Achteck um eine schwarze Lache, daneben das vergilbte Quadrat."),
      ("Rods 30 mm wide and 21 mm apart sideways, lugs 50 by 70 mm, the stub pair one block of 60 mm, strips 58 mm.", "Stangen 30 mm breit und seitlich 21 mm versetzt, Laschen 50 mal 70 mm, das Stutzenpaar ein Klotz von 60 mm, Streifen 58 mm."),
      ("Casing and pan share one contour in both side views; the grille is one ochre field with one neutral touch; foam and strips are cool strokes without a line.", "Gehäuse und Wanne teilen in beiden Seitenansichten eine Kontur; das Gitter ist ein Ockerfeld mit einem neutralen Tupfer; Schaumstoff und Streifen sind kühle Striche ohne Linie."),
      ("Outlet slots and slats, grille strokes, type plate, rust, seams and every pencil detail.", "Ausblasschlitze und Lamellen, Gitterstriche, Typenschild, Rost, Nähte und alle Bleistiftdetails.")],
     [("An open box: plate, eight-sided wall, pan with a round hole and a black dished wheel inside; the panel is a frame round a grille that still swings on its own hinge.", "Ein offener Kasten: Platte, achteckige Wand, Wanne mit rundem Loch und einem schwarzen vertieften Rad darin; die Blende ist ein Rahmen um ein Gitter, das weiter an seinem eigenen Scharnier schwingt."),
      ("Walls 35 mm thick, second touches 12 to 18 mm proud.", "Wände 35 mm dick, zweite Tupfer 12 bis 18 mm vorstehend."),
      ("Pallet as one deck on nine feet; the two copper stubs one block.", "Palette als ein Deck auf neun Füßen; die zwei Kupferstutzen ein Klotz."),
      ("Slots, slats, sleeves, marks of use except the yellowing, ground wash.", "Schlitze, Lamellen, Hüllen, Gebrauchsspuren außer der Vergilbung, Bodenlavierung.")]),
    (500, s500,
     [("A blue blot with a dark drop on an ochre dash, a yellowed dash beside it; from above a white square with a black round mouth next to a yellowed square.", "Ein blauer Fleck mit dunklem Tropfen auf einem Ockerstrich, daneben ein vergilbter Strich; von oben ein weißes Quadrat mit schwarzer runder Öffnung neben einem vergilbten Quadrat."),
      ("The pallet is widened to the depth of the casing, the stubs are one touch of 75 mm, the panel reaches the ground.", "Die Palette ist auf die Tiefe des Gehäuses verbreitert, die Stutzen sind ein Tupfer von 75 mm, die Blende reicht bis zum Boden."),
      ("Only the casing carries the pencil; foam, strips and pan merge into their neighbours.", "Nur das Gehäuse trägt den Bleistift; Schaumstoff, Streifen und Wanne gehen in ihren Nachbarn auf."),
      ("Lugs, rods, control box, grille, slats, louvres, all marks but the yellowing.", "Laschen, Stangen, Schaltkasten, Gitter, Stäbe, Lamellen, alle Spuren außer der Vergilbung.")],
     [("Pallet block, casing with a round black pit and a white rim, stub block, yellowed slab, each mass with its darker touch.", "Palettenklotz, Gehäuse mit runder schwarzer Grube und weißem Rand, Stutzenklotz, vergilbte Platte, jede Masse mit ihrem dunkleren Tupfer."),
      ("Second touches 30 to 35 mm proud; the pit is 135 mm deep.", "Zweite Tupfer 30 bis 35 mm vorstehend; die Grube ist 135 mm tief."),
      ("The fan is the dark floor of the pit; the panel slab includes its foam strips.", "Der Lüfter ist der dunkle Boden der Grube; die Platte der Blende schließt ihre Schaumstoffstreifen ein."),
      ("Everything thinner than 75 mm, ground wash.", "Alles, was dünner als 75 mm ist, Bodenlavierung.")])]
wanted = {int(a) for a in sys.argv[1:]} or {50, 100, 200, 500}
for scale, artist, drawn, modelled in SHEETS:
    if scale not in wanted: continue
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
