"""❄️ Two used active chilled beams on two bearers in aquarell at 1:50, 1:100, 1:200 and 1:500: long casings of bare paper with a wet grey touch along the lower right, the big perforated plate standing open as a granulated wash over the cool fin pack in its dark well, sienna copper at the ends, ochre timber and blue foam between. Every number is placed by hand."""
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, n, text, ring, spline, stroke, slab, lathe, cut, turn
from garden import Garden

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT, VIEW = "🧱️components/used-active-chilled-beam", "floor", {"e": E_, "f": F_, "p": P_}
PAINT, PERF, GALV, ZINC, FIN, CU = "painted-steel", "perforated-steel", "galvanised-steel", "zinc-plated-steel", "aluminium-fin", "copper"
INK = {"case": (PAINT, "paper", .95), "case2": (PAINT, "neutral-tint-pale", .85), "case3": (PAINT, "neutral-tint", .58), "cool": (PAINT, "shadow-blue", .72), "dust": (PAINT, "neutral-tint-pale", .8),
       "perf": (PERF, "neutral-tint-pale", .85), "white": (PERF, "paper", .95), "perf2": (PERF, "neutral-tint", .6), "cast": (PERF, "shadow-blue", .7), "soot": (PERF, "neutral-tint", .5),
       "zinc": (GALV, "ultramarine-pale", .85), "zinc2": (GALV, "neutral-tint", .62), "well": (GALV, "neutral-tint", .62), "pit": (GALV, "sepia", .5), "rod": (ZINC, "neutral-tint", .6),
       "fin": (FIN, "neutral-tint-pale", .85), "sheet": (FIN, "paper", .95), "fin2": (FIN, "shadow-blue", .78), "bent": (FIN, "neutral-tint", .6),
       "cu": (CU, "burnt-sienna", .7), "cap": ("cap-plastic", "neutral-tint", .55), "seal": ("epdm", "sepia", .5), "tape": ("aluminium-tape", "paper", .9), "label": ("aluminium", "shadow-blue", .75),
       "pine": ("softwood", "yellow-ochre-pale", .9), "pine2": ("softwood", "yellow-ochre", .68), "foam": ("pe-foam", "shadow-blue", .72), "foam2": ("pe-foam", "ultramarine-pale", .8)}
NOTES = text("Two used active chilled beams stacked face up, painted wet: the coated casings stay bare paper with a grey touch pooling in the lower right, the open front plate is a granulated grey wash with its discharge slots left as light and dust drifting inward from them, the fin pack a cool wash in a dark well with a bruise of bent fins, the copper sienna, the bearers ochre, the foam blue.",
             "Zwei gebrauchte aktive Kühlbalken, mit der Sichtseite nach oben gestapelt, nass gemalt: die beschichteten Gehäuse bleiben blankes Papier mit einem grauen Tupfer, der unten rechts zusammenläuft,"
             " die offene Frontplatte ist eine granulierte graue Lavierung, deren Ausblasschlitze als Licht stehen bleiben und von denen Staub nach innen zieht, das Lamellenpaket eine kühle Lavierung in dunkler Wanne"
             " mit einem Bluterguss verbogener Lamellen, das Kupfer Siena, die Kanthölzer Ocker, der Schaumstoff Blau.")


def quad(a0, a1, b0, b1, bow=(0, 0, 0, 0), at=.5):
    """▱ A hand-bowed wash with four lifted corners: how far the bottom, right, top and left edges sway, and where along the edge."""
    m, h = a0 + (a1 - a0) * at, b0 + (b1 - b0) * (1 - at)
    return [(a0, b0, K), (m, b0 + bow[0]), (a1, b0, K), (a1 + bow[1], h), (a1, b1, K), (m, b1 + bow[2]), (a0, b1, K), (a0 + bow[3], h)]


def plank(a0, a1, b0, b1, low, high, ends=(0, 0)):
    """📏 A long member along the first paper axis: both long edges sway by the hand-chosen offsets, the two ends by `ends`."""
    along = lambda sway, b: [(a0 + (a1 - a0) * (i + 1) / (len(sway) + 1), b + d) for i, d in enumerate(sway)]
    return [(a0, b0, K), *along(low, b0), (a1, b0, K), (a1 + ends[1], (b0 + b1) / 2), (a1, b1, K), *along(high, b1)[::-1], (a0, b1, K), (a0 + ends[0], (b0 + b1) / 2)]


def drift(a0, a1, b, reaches):
    """🌫️ Dust that drifts from a straight edge at `b` and runs out at both ends: the reach at evenly spaced places."""
    m = len(reaches) + 1
    return [(a0, b, K), *((a0 + (a1 - a0) * (i + 1) / m, b + d) for i, d in enumerate(reaches)), (a1, b, K), ((a0 + a1) / 2, b - (.002 if reaches[0] > 0 else -.002))]


def flip(points):
    """🔁 The same outline with its paper axes exchanged, for members that run up the plan."""
    return [(q[1], q[0], *q[2:]) for q in points]


def shift(points, du, dv=0):
    """➡️ The outline moved on the paper."""
    return [(q[0] + du, q[1] + dv, *q[2:]) for q in points]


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


def depths(p, bone, axis, outline, lo, hi):
    """🪜 The paint order of a swept outline at rest in the three views; the leaning plate is ranked by the face it shows."""
    near = {}
    if bone == "plate-b" and axis == "v": near = {"f": -.3 - lo, "p": .9 - lo}
    place = {"w": lambda a, b, s: (a, b, s), "v": lambda a, b, s: (a, s, b), "u": lambda a, b, s: (s, b, a)}[axis]
    spots = [p.world(bone, place(q[0], q[1], s)) for q in outline for s in (lo, hi)]
    return {"e": -min(q[2] for q in spots), "f": max(q[0] for q in spots), "p": max(q[1] for q in spots), **near}


def lay(p, views, id, bone, ink, axis, outline, lo, hi, role="body", holes=(), model=False, hatch=None, up=0.0):
    """🖌️ One hand-drawn wash in the frame of its bone, swept from lo to hi so that it turns with the beam: axis w takes (u, v), axis v takes (u, w), axis u takes (w, v); `model` cuts the same outline as a body."""
    material, swatch, tone = INK[ink]
    place = (lambda q: (q[1], q[0], *q[2:])) if axis == "u" else (lambda q: q)
    depth = depths(p, bone, axis, outline, lo, hi)
    loops = [[place(q) for q in loop] for loop in (outline, *holes)]
    d = "".join(spline(loop, True, {i for i, q in enumerate(loop) if len(q) > 2}) for loop in loops)
    for view in views:
        shape = {"id": id, "bone": bone, "role": role, "z": round(5 + depth[view] + up, 4), "filled": True, "tone": tone, "swatch": swatch, "kind": "path", "d": d, "solid": {"kind": "extruded", "sweep": axis, "z0": n(lo), "z1": n(hi)}}
        if hatch: shape["hatch"] = hatch
        p.s._add(VIEW[view], shape)
    if model: body(p, id, bone, ink, axis, outline, lo, hi, role, holes)


def body(p, id, bone, ink, axis, outline, lo, hi, role="body", holes=()):
    """✂️ A body of the model cut from a hand-drawn outline."""
    material, swatch, tone = INK[ink]
    swap = (lambda q: q) if axis == "w" else (lambda q: (q[1], q[0]))
    taken = {solid["id"] for solid in p.solids}
    if id in taken: id = next(f"{id}-{i}" for i in range(2, 99) if f"{id}-{i}" not in taken)
    p.add(cut(id, bone, material, swatch, [swap(q) for q in smooth(outline)], {"w": "xy", "v": "zx", "u": "yz"}[axis], lo, hi, role=role, tone=tone, holes=[[[round(c, 5) for c in swap(q)] for q in smooth(hole)] for hole in holes] or None))


def touch(p, views, id, bone, ink, axis, outline, lo, hi, model=True, up=0.0, sink=(0, 0)):
    """🌘 A second touch: a wash without a line, in the model a thin proud body; `sink` lets the drawn sweep reach that far into its carrier, so that a touch seen on edge is not too thin to be ordered."""
    outline = lifted(outline)
    lay(p, views, id, bone, ink, axis, outline, lo - sink[0], hi + sink[1], role="texture", up=up)
    if model: body(p, id, bone, ink, axis, outline, lo, hi, role="texture")


def under(p, views, id, bone, ink, axis, outline, ranges, holes=()):
    """🫥 Paper underlays, so that what lies behind a pale wash stays hidden in every pose."""
    for k, (lo, hi) in enumerate(ranges): lay(p, views, f"{id}-paper-{k}", bone, ink, axis, outline, lo, hi, role="texture", holes=holes)


def line(p, views, id, bone, axis, points, lo, hi, mm=.13, model=None, material=PAINT):
    """✏️ An open pencil stroke on a face; `model` gives it a graphite stroke of that radius in the model."""
    place = (lambda q: (q[1], q[0])) if axis == "u" else (lambda q: q[:2])
    depth = depths(p, bone, axis, points, lo, hi)
    d = spline([place(q) for q in (*points, *((a + .002, b + .002) for a, b in points[::-1]))], False, {len(points) - 1, len(points)})
    for view in views:
        p.s._add(VIEW[view], {"id": id, "bone": bone, "role": "detail", "z": round(5.0005 + depth[view], 4), "filled": False, "tone": .35, "swatch": "graphite", "penMm": mm, "kind": "path", "d": d, "solid": {"kind": "extruded", "sweep": axis, "z0": n(lo), "z1": n(hi)}})
    if model:
        at = {"w": lambda q: (q[0], q[1], lo), "v": lambda q: (q[0], hi, q[1]), "u": lambda q: (hi, q[1], q[0])}[axis]
        for k, (a, b) in enumerate(zip(points, points[1:])): p.add(stroke(f"{id}-{k}", bone, material, "graphite", at(a), at(b), model, model, role="detail", tone=.35))


def shell(p, bone, k, case, back, side, end, wall, floor, mouth):
    """📦 The open casing of the model: back, two swayed side walls and two end caps, the near one pierced by the spigot."""
    body(p, f"{k}-back", bone, case, "v", back, -.105, -.105 + floor)
    body(p, f"{k}-side-left", bone, case, "u", side, .3 - wall, .3)
    body(p, f"{k}-side-right", bone, case, "u", side, -.3, -.3 + wall)
    body(p, f"{k}-end-near", bone, case, "w", end, -1.5, -1.5 + wall, holes=(mouth,))
    body(p, f"{k}-end-far", bone, case, "w", end, 1.5 - wall, 1.5)


def spigot(p, bone, k, tip, radius, bore, deep):
    """⭕ The primary-air spigot: an open tube with its dark bore."""
    p.add(lathe(f"{k}-spigot", bone, GALV, "ultramarine-pale", [[tip, bore], [-1.47, bore], [-1.47, radius], [tip, radius], [tip, bore]], [0, 0, 1], [0, -.0395, 0], tone=.85),
          lathe(f"{k}-bore", bone, GALV, "neutral-tint", [[deep, 0], [deep, radius], [deep + .01, radius], [deep + .01, 0]], [0, 0, 1], [0, -.0395, 0], role="texture", tone=.6))


def beam50(p, k, bone, low, high, shade, core, cool, runs, cap_shade, cap_core):
    s50 = [(-1.44, -.52), (-.46, .46), (.52, 1.44)]
    side = plank(-1.5, 1.5, -.105, .105, low, high, (-.003, .004))
    end = quad(-.3, .3, -.105, .105, (.003, -.004, -.003, .004), .45)
    lay(p, "e", f"{k}-casing", bone, "case", "w", end, -1.5, 1.5)
    touch(p, "e", f"{k}-cap-shade", bone, "case2", "w", cap_shade, -1.504, -1.5)
    touch(p, "e", f"{k}-cap-core", bone, "case3", "w", cap_core, -1.507, -1.5)
    lay(p, "e", f"{k}-spigot", bone, "zinc", "w", ring(0, -.0395, [.0625, .0605, .0632, .061, .0628, .0612, .063]), -1.56, -1.5)
    touch(p, "e", f"{k}-spigot-bore", bone, "well", "w", ring(0, -.0395, [.049, .051, .048, .05, .0515, .049]), -1.561, -1.5, model=False)
    touch(p, "e", f"{k}-spigot-pit", bone, "pit", "w", [(.006, .003), (-.026, -.004), (-.044, -.032), (-.036, -.066), (-.022, -.046), (-.012, -.02)], -1.562, -1.5, model=False)
    for i, u, v in ((0, -.11, .061), (1, .11, .084)):
        touch(p, "e", f"{k}-stub-{i}", bone, "cu", "w", ring(u, v, [.0135, .0125, .014, .013, .0125]), -1.55, -1.5, model=False)
        touch(p, "e", f"{k}-stub-cap-{i}", bone, "cap", "w", ring(u + .001, v - .001, [.0085, .0075, .009, .008, .0085]), -1.565, -1.545, model=False)
        lay(p, "fp" if i else "p", f"{k}-stub-{i}", bone, "cu", "v", quad(u - .0085, u + .0085, -1.548, -1.5, (0, .001, 0, -.001)), v - .0085, v + .0085, role="texture")
        lay(p, "fp" if i else "p", f"{k}-stub-cap-{i}", bone, "cap", "v", quad(u - .011, u + .011, -1.565, -1.545), v - .011, v + .011, role="texture")
        p.add(lathe(f"{k}-stub-{i}", bone, CU, "burnt-sienna", [[-1.55, .0085], [-1.39, .0085]], [0, 0, 1], [u, v, 0], role="texture", tone=.7),
              lathe(f"{k}-stub-cap-{i}", bone, "cap-plastic", "neutral-tint", [[-1.565, .0115], [-1.544, .0115]], [0, 0, 1], [u, v, 0], role="texture", tone=.55))
    line(p, "e", f"{k}-cap-scratch", bone, "w", [(-.255, .046), (-.2, .058), (-.152, .062)], -1.5005, -1.5)
    line(p, "e", f"{k}-cap-dust", bone, "w", [(-.27, .078), (-.21, .082), (-.165, .079)], -1.5005, -1.5)

    under(p, "f", f"{k}-casing", bone, "case", "u", side, ((-.297, .297), (-.298, .298), (-.299, .299)))
    lay(p, "f", f"{k}-casing", bone, "case", "u", side, -.3, .3)
    touch(p, "f", f"{k}-side-shade", bone, "case2", "u", shade, .3, .304)
    touch(p, "f", f"{k}-side-core", bone, "case3", "u", core, .3, .307)
    touch(p, "f", f"{k}-side-cool", bone, "cool", "u", cool, .3, .3035)
    touch(p, "f", f"{k}-far-shade", bone, "case2", "u", [(q[0], -q[1], *q[2:]) for q in shade], -.304, -.3)
    touch(p, "f", f"{k}-far-core", bone, "case3", "u", [(q[0], -q[1], *q[2:]) for q in core], -.307, -.3)
    for i, run in enumerate(runs): touch(p, "f", f"{k}-side-dust-{i}", bone, "dust", "u", run, .3, .3045)
    line(p, "f", f"{k}-seam-0", bone, "u", [(-1.47, .084), (-.9, .087), (-.28, .083)], .3, .3005, model=.0016)
    line(p, "f", f"{k}-seam-1", bone, "u", [(.1, .086), (.8, .083), (1.36, .086)], .3, .3005, model=.0016)
    touch(p, "f", f"{k}-type-plate", bone, "label", "u", quad(-1.305, -1.2, -.026, .026, (.002, 0, -.002, .002)), .3, .3042)
    line(p, "f", f"{k}-type-line", bone, "u", [(-1.285, .006), (-1.25, .008), (-1.22, .005)], .3042, .3044)
    lay(p, "f", f"{k}-spigot", bone, "zinc", "u", quad(-1.56, -1.5, -.102, .023, (.001, 0, -.001, -.002)), -.0625, .0625)
    touch(p, "f", f"{k}-spigot-shade", bone, "zinc2", "u", [(-1.555, -.094), (-1.503, -.096, K), (-1.503, -.052), (-1.53, -.066)], .03, .0635, model=False)
    touch(p, "f", f"{k}-seal", bone, "seal", "u", quad(-1.546, -1.533, -.106, .027), -.066, .066, model=False)
    p.add(lathe(f"{k}-seal", bone, "epdm", "sepia", [[-1.546, .061], [-1.533, .061], [-1.533, .0668], [-1.546, .0668], [-1.546, .061]], [0, 0, 1], [0, -.0395, 0], role="texture", tone=.5))
    lay(p, "p", f"{k}-spigot", bone, "zinc", "v", quad(-.0625, .0625, -1.56, -1.5, (-.001, 0, 0, 0)), -.102, .023)
    touch(p, "p", f"{k}-spigot-shade", bone, "zinc2", "v", [(.008, -1.553), (.055, -1.555, K), (.058, -1.504, K), (.034, -1.52)], .01, .0235, model=False)
    touch(p, "p", f"{k}-seal", bone, "seal", "v", quad(-.066, .066, -1.546, -1.533), -.106, .027, model=False)
    touch(p, "f", f"{k}-tape", bone, "tape", "u", quad(-1.529, -1.508, -.08, .004, (.004, -.002, -.003, 0)), .05, .064, model=False)
    for i, w in enumerate((-1.0, 1.0)):
        for tag, u0, u1 in (("left", .3, .327), ("right", -.327, -.3)):
            touch(p, "efp" if tag == "left" or i == 0 else "fp", f"{k}-bracket-{i}-{tag}", bone, "zinc2", "v", quad(u0, u1, w - .021, w + .021, (.001, 0, -.002, 0)), -.105, -.092)
            mid = (u0 + u1) / 2
            touch(p, "efp" if tag == "left" or i == 0 else "fp", f"{k}-rod-{i}-{tag}", bone, "rod", "w", quad(mid - .006, mid + .006, -.155, -.088, (0, .001, 0, -.001)), w - .006, w + .006, model=False)
            p.add(stroke(f"{k}-rod-{i}-{tag}", bone, ZINC, "neutral-tint", (mid, -.149, w), (mid, -.09, w), .006, .0055, role="texture", tone=.6))
    back = flip(plank(-1.5, 1.5, -.3, .3, (.004, -.003, .005, -.004), (-.004, .004, -.005, .003), (.003, -.004)))
    under(p, "p", f"{k}-back", bone, "case", "v", back, ((-.1045, -.09), (-.104, -.091), (-.1035, -.092)))
    lay(p, "p", f"{k}-back", bone, "case", "v", back, -.105, -.09)
    touch(p, "p", f"{k}-back-shade", bone, "case2", "v", [(.05, -1.484), (-.12, -1.486), (-.288, -1.485, K), (-.287, -.4), (-.286, .7), (-.262, .1), (-.24, -.5), (-.19, -1.0), (-.1, -1.33)], -.109, -.105)
    touch(p, "p", f"{k}-back-core", bone, "case3", "v", [(-.12, -1.478), (-.282, -1.478, K), (-.282, -.75), (-.262, -1.05), (-.215, -1.34)], -.112, -.105)
    shell(p, bone, k, "case", back, side, end, .028, .015, ring(0, -.0395, [.059] * 10))
    spigot(p, bone, k, -1.56, .0625, .055, -1.46)


def tray50(p, k, bone, du, dv, views, edge, inner):
    """🚪 The perforated plate with its six slots; the dust drifts inward from every slot, on both faces of the open one."""
    rim = shift(flip(plank(-1.496, 1.496, 0, .54, (.004, -.003, .003, -.004), (-.004, .003, -.005, .003), edge)), du)
    slots = [shift(flip(plank(a, b, u0, u1, (.0015,), (-.0015,), (.002, -.002))), du) for u0, u1 in ((.013, .033), (.507, .527)) for a, b in ((-1.44, -.53), (-.45, .455), (.53, 1.435))]
    for j, (lo, hi) in enumerate(((dv - .017, dv - .001), (dv - .0165, dv - .0015), (dv - .016, dv - .002)) if views else ()): lay(p, "fp", f"{k}-plate-paper-{j}", bone, "white", "v", rim, lo, hi, role="texture", holes=slots)
    lay(p, "fp" if views else "", f"{k}-plate", bone, "perf", "v", rim, dv - .018, dv, holes=slots, model=True, hatch="granulation")
    if views: lay(p, "e", f"{k}-plate", bone, "perf", "w", quad(0, .54, -.019, 0, (.002, 0, -.002, 0)), -1.496, 1.496)
    hinge, latch = (((-1.42, -.62, (.026, .04, .024, .034)), (-.4, .33, (.03, .046, .03)), (.56, 1.4, (.022, .036, .044, .03))), ((-1.38, -.56, (.034, .048, .028)), (-.42, .43, (.024, .036, .044, .03)), (.6, 1.35, (.04, .028, .034))))
    for face, lo, hi in (("room", dv, dv + .003), ("coil", dv - .021, dv - .018)):
        if face == "coil" and not inner: continue
        for name, base, sign, group in (("hinge", .036, 1, hinge), ("latch", .504, -1, latch)):
            for j, (a, b, reach) in enumerate(group):
                reach = [sign * r * (.62 if face == "room" else (.75, .55, .68)[j]) for r in reach]
                touch(p, "fp" if views else "", f"{k}-dust-{face}-{name}-{j}", bone, "soot", "v", shift(flip(drift(a, b, base, reach)), du), lo, hi, sink=(.012, 0) if face == "room" else (0, .012))


def s50(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.4, 0), (-.05, .008), (.38, 0), (.47, -.014), (.1, -.03), (-.36, -.024)])
    s.ground(F_, "ground", ROOT, [(-1.42, 0), (-.5, .007), (.6, 0), (1.5, .005), (1.62, -.014), (.4, -.03), (-1.36, -.024)])
    s.ground(P_, "ground", ROOT, [(-.16, -1.52), (.2, -1.54), (.34, -1.5), (.355, -.5), (.35, .9), (.385, .5), (.405, -.6), (.39, -1.53), (.15, -1.6), (-.12, -1.57)])
    for i, w, bow in ((0, -.9, (.002, .003, -.003, -.003)), (1, .9, (.003, .002, -.002, .003))):
        lay(p, "e" if i == 0 else "", f"bearer-{i}", "bearers", "pine", "w", quad(-.35, .35, 0, .08, bow, .4), w - .04, w + .04, model=True)
        lay(p, "f", f"bearer-{i}", "bearers", "pine", "u", quad(w - .04, w + .04, 0, .08, (0, .002, -.001, -.002)), -.35, .35)
        lay(p, "p", f"bearer-{i}", "bearers", "pine", "v", quad(-.35, .35, w - .04, w + .04, (.002, .002, -.002, -.002)), 0, .08)
        touch(p, "f", f"bearer-shade-{i}", "bearers", "pine2", "u", [(w - .02, .01), (w + .033, .008, K), (w + .032, .068), (w + .014, .034)], .35, .355)
        touch(p, "p", f"bearer-top-{i}", "bearers", "pine2", "v", [(.31, w - .032), (.344, w - .033, K), (.343, w + .025), (.328, w - .008)], .08, .083)
        lay(p, "e" if i == 0 else "", f"foam-{i}", "foam", "foam", "w", quad(-.3, .3, .001, .079, (.003, -.005, -.003, .005), .55), w - .05, w + .05, model=True)
        lay(p, "f", f"foam-{i}", "foam", "foam", "u", quad(w - .05, w + .05, .001, .079, (.001, -.004, 0, .004)), -.3, .3)
        lay(p, "p", f"foam-{i}", "foam", "foam", "v", quad(-.3, .3, w - .05, w + .05, (.002, 0, -.002, 0)), 0, .08)
        touch(p, "f", f"foam-shade-{i}", "foam", "foam2", "u", [(w - .025, .01), (w + .04, .008, K), (w + .038, .066), (w + .018, .034)], .3, .305)
    touch(p, "e", "bearer-side", "bearers", "pine2", "w", [(-.08, .012), (.15, .008), (.342, .008, K), (.341, .066), (.27, .038), (.1, .024)], -.945, -.94)
    touch(p, "e", "foam-side", "foam", "foam2", "w", [(-.02, .012), (.14, .008), (.288, .01, K), (.284, .068), (.22, .04), (.1, .024)], -.956, -.95)
    line(p, "e", "grain-0", "bearers", "w", [(-.31, .03), (-.2, .034), (-.1, .029)], -.9405, -.94)
    line(p, "e", "grain-1", "bearers", "w", [(-.24, .054), (-.08, .058), (.05, .053)], -.9405, -.94)

    beam50(p, "a", "beam-a", (.004, -.003, .005, .002), (-.004, .003, -.005, .002),
           [(-.62, -.09), (.2, -.096), (1.0, -.097), (1.486, -.096, K), (1.485, .066), (1.34, .03), (1.0, -.004), (.52, -.034), (-.05, -.066)],
           [(.72, -.092), (1.2, -.094), (1.48, -.093, K), (1.479, .012), (1.4, -.034), (1.14, -.066)],
           [(-1.28, -.082), (-.95, -.092), (-.58, -.086), (-.8, -.07), (-1.08, -.066)],
           (drift(-.95, -.4, .068, (-.026, -.044, -.022, -.03)), drift(.2, .74, .068, (-.036, -.022, -.03))),
           [(-.04, -.094), (.13, -.097), (.292, -.097, K), (.291, .088), (.262, .05), (.214, -.012), (.1, -.066)], [(.17, -.093), (.287, -.093, K), (.286, .014), (.262, -.034), (.226, -.07)])
    beam50(p, "b", "beam-b", (-.003, .005, -.002, .004), (.003, -.005, .002, -.004),
           [(-.36, -.092), (.5, -.097), (1.1, -.096), (1.486, -.097, K), (1.484, .05), (1.4, .034), (1.1, -.016), (.7, -.03), (.12, -.07)],
           [(.9, -.093), (1.3, -.095), (1.48, -.094, K), (1.478, -.004), (1.42, -.044), (1.2, -.07)],
           [(-1.12, -.084), (-.8, -.093), (-.3, -.088), (-.55, -.072), (-.9, -.07)],
           (drift(-.8, -.18, .068, (-.024, -.034, -.05, -.03)), drift(.34, .82, .068, (-.028, -.046, -.022)), drift(1.02, 1.42, .068, (-.025, -.036))),
           [(-.1, -.093), (.1, -.097), (.292, -.097, K), (.29, .074), (.248, .034), (.2, -.03), (.08, -.072)], [(.14, -.094), (.287, -.093, K), (.286, -.004), (.256, -.05), (.21, -.076)])

    tray50(p, "a", "beam-a", -.27, .105, False, (.003, -.003), False)
    body(p, "a-well", "beam-a", "well", "v", flip(plank(-1.47, 1.47, -.27, .27, (0,), (0,))), -.09, .05, role="texture")
    b = "beam-b"
    hole = flip(plank(-1.472, 1.472, -.272, .272, (-.003, .003, -.003), (.003, -.002, .004), (.003, -.003)))
    lay(p, "p", "b-rim", b, "case", "v", flip(plank(-1.5, 1.5, -.3, .3, (.004, -.003, .005, -.004), (-.004, .004, -.005, .003), (.003, -.004))), .095, .105, holes=(hole,))
    touch(p, "p", "b-rim-shade", b, "case2", "v", [(.279, -1.47), (.294, -1.488, K), (.294, .2), (.292, 1.1), (.284, .5), (.28, -.4)], .105, .107)
    lay(p, "p", "b-well", b, "well", "v", hole, -.09, -.084, role="texture", model=True)
    touch(p, "p", "b-well-pit", b, "pit", "v", [(-.264, -1.4), (-.236, -1.36), (-.228, -.3), (-.238, .8), (-.262, 1.42), (-.266, .2)], -.084, -.08)
    for side, u0, u1 in (("left", .15, .226), ("right", -.226, -.15)):
        lay(p, "p", f"b-guide-{side}", b, "zinc", "v", flip(plank(-1.462, 1.462, u0, u1, (.003, -.002), (-.003, .002), (.002, -.002))), .03, .062, role="texture")
        p.add(slab(f"b-guide-{side}", b, GALV, "ultramarine-pale", (.096, .008, 2.92), ((u0 + u1) / 2, .034, 0), tone=.85, q=turn("w", 24 if u0 > 0 else -24)))
    touch(p, "p", "b-guide-shade", b, "zinc2", "v", [(.206, -1.44), (.222, -1.44, K), (.222, -.2), (.22, .6), (.213, -.4)], .062, .064, model=False)
    lay(p, "p", "b-plenum", b, "zinc", "v", flip(plank(-1.468, 1.468, -.112, .112, (.002,), (-.002,))), -.084, .025, role="texture", model=True)
    pack = flip(plank(-1.36, 1.36, -.142, .142, (-.003, .004, -.002, .003), (.003, -.004, .003, -.002), (.003, -.003)))
    under(p, "p", "b-coil", b, "sheet", "v", pack, ((.05, .078), (.05, .079)))
    lay(p, "p", "b-coil", b, "fin", "v", pack, .045, .08, model=True)
    touch(p, "p", "b-coil-shade", b, "fin2", "v", [(-.06, -1.346), (.05, -1.348), (.133, -1.346, K), (.134, -.4), (.131, .95), (.112, .5), (.092, -.1), (.07, -.62), (.025, -1.08)], .08, .083)
    touch(p, "p", "b-coil-sheen", b, "fin2", "v", [(-.1, .78), (-.085, 1.02), (-.092, 1.29), (-.115, 1.24), (-.12, .95)], .08, .083)
    touch(p, "p", "b-bent-0", b, "bent", "v", [(.018, .35), (.055, .335), (.093, .37), (.086, .46), (.096, .57), (.06, .63), (.022, .6), (.03, .48)], .083, .087)
    touch(p, "p", "b-bent-1", b, "bent", "v", [(-.034, .5), (-.008, .47), (.014, .5), (.01, .66), (-.01, .72), (-.036, .68), (-.028, .59)], .083, .087)
    for i, (w, u0, u1, d) in enumerate(((-1.27, -.128, .1, .004), (-1.14, -.125, .02, -.004), (-.97, -.13, .118, .003), (-.78, -.12, -.01, .005), (-.6, -.128, .11, -.004), (-.41, -.124, .06, .004), (-.2, -.13, .12, .003), (.03, -.122, .0, -.005), (.2, -.128, .115, .004), (.83, -.05, .118, .004), (1.02, -.07, .124, -.004), (1.2, -.06, .11, .003))):
        line(p, "p", f"b-fin-{i}", b, "v", [(u0, w), ((u0 + u1) / 2, w + d), (u1, w - d / 2)], .083, .0835, mm=.1, model=.0016 if i % 2 == 0 else None, material=FIN)
    for i, (w, u0, u1) in enumerate(((.4, .025, .085), (.55, .03, .088), (.64, -.03, .005))):
        line(p, "p", f"b-bent-line-{i}", b, "v", [(u0, w), ((u0 + u1) / 2, w + .018), (u1, w - .006)], .087, .0875, model=.0018, material=FIN)
    lay(p, "p", "b-header", b, "cu", "v", quad(-.122, .122, -1.4, -1.382, (-.002, 0, .002, 0), .4), .053, .071, role="texture")
    p.add(stroke("b-header", b, CU, "burnt-sienna", (-.114, .062, -1.391), (.114, .062, -1.391), .0088, .0088, role="texture", tone=.7))
    for i, u in ((0, -.11), (1, .11)): lay(p, "p", f"b-pipe-{i}", b, "cu", "v", quad(u - .0085, u + .0085, -1.5, -1.39, (0, .001, 0, -.001)), .061, .078, role="texture")
    for i, (u, w) in enumerate(((-.112, 1.373), (-.054, 1.376), (.002, 1.372), (.056, 1.377), (.108, 1.374))):
        touch(p, "p", f"b-bend-{i}", b, "cu", "v", ring(u, w, [.01, .0085, .0105, .009, .0095]), .05, .079, model=False)
        p.add(stroke(f"b-bend-{i}", b, CU, "burnt-sienna", (u, .055, w), (u, .07, w), .0085, .0085, role="texture", tone=.7))

    tray50(p, "b", "plate-b", 0, 0, True, (.004, -.003), True)
    touch(p, "fp", "b-plate-cast", "plate-b", "cast", "v", [(.044, -.2), (.042, .6), (.044, 1.478, K), (.49, 1.48, K), (.34, 1.38), (.21, 1.12), (.13, .72), (.075, .25)], -.0205, -.018, sink=(0, .012))
    touch(p, "fp", "b-plate-shade", "plate-b", "perf2", "v", [(.046, .78), (.044, 1.2), (.046, 1.474, K), (.4, 1.476, K), (.25, 1.43), (.12, 1.3), (.075, 1.08)], -.0225, -.018, sink=(0, .012))
    touch(p, "fp", "b-plate-room-cast", "plate-b", "cast", "v", [(.498, -1.47, K), (.5, -.3), (.498, 1.47, K), (.455, 1.16), (.36, .72), (.315, .1), (.335, -.5), (.41, -1.06)], 0, .0025, sink=(.012, 0))
    touch(p, "fp", "b-plate-room-shade", "plate-b", "perf2", "v", [(.496, -1.05, K), (.497, 0), (.496, 1.1, K), (.462, .66), (.42, .12), (.44, -.52)], 0, .0045, sink=(.012, 0))
    line(p, "fp", "b-plate-dent", "plate-b", "v", [(.34, -.82), (.27, -.76), (.22, -.64)], -.0184, -.018, model=.0018, material=PERF)


def s100(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.42, 0), (0, .012), (.4, 0), (.52, -.022), (.1, -.05), (-.36, -.04)])
    s.ground(F_, "ground", ROOT, [(-1.42, 0), (-.4, .011), (.7, 0), (1.52, .008), (1.68, -.022), (.4, -.05), (-1.34, -.04)])
    s.ground(P_, "ground", ROOT, [(-.1, -1.53), (.3, -1.53), (.345, -.6), (.34, .8), (.4, .3), (.43, -1.52), (.2, -1.63), (-.08, -1.6)])
    for i, w in ((0, -.9), (1, .9)):
        lay(p, "e" if i == 0 else "", f"bearer-{i}", "bearers", "pine", "w", quad(-.35, .35, 0, .08, (.003, .003, -.004, -.004), .6), w - .042, w + .042, model=True)
        lay(p, "f", f"bearer-{i}", "bearers", "pine", "u", quad(w - .042, w + .042, 0, .08, (0, .004, 0, -.003)), -.35, .35)
        lay(p, "p", f"bearer-{i}", "bearers", "pine", "v", quad(-.35, .35, w - .042, w + .042), 0, .08)
        touch(p, "f", f"bearer-shade-{i}", "bearers", "pine2", "u", [(w - .015, .014), (w + .032, .012, K), (w + .03, .066), (w + .012, .04)], .35, .36)
        lay(p, "e" if i == 0 else "", f"foam-{i}", "foam", "foam", "w", quad(-.3, .3, .001, .079, (.004, -.007, -.004, .006), .4), w - .052, w + .052, model=True)
        lay(p, "f", f"foam-{i}", "foam", "foam", "u", quad(w - .052, w + .052, .001, .079, (0, -.005, 0, .005)), -.3, .3)
        lay(p, "p", f"foam-{i}", "foam", "foam", "v", quad(-.3, .3, w - .052, w + .052), 0, .08)
        body(p, f"foam-shade-{i}", "foam", "foam2", "u", [(w - .02, .012), (w + .04, .01, K), (w + .038, .066), (w + .014, .036)], .3, .309, role="texture")
    touch(p, "e", "bearer-side", "bearers", "pine2", "w", [(0, .014), (.336, .012, K), (.334, .064), (.24, .036)], -.953, -.942)
    touch(p, "e", "foam-side", "foam", "foam2", "w", [(.02, .014), (.284, .012, K), (.28, .066), (.18, .036)], -.962, -.952)
    side_a, side_b = plank(-1.5, 1.5, -.105, .105, (.006, -.005, .004), (-.006, .005, -.004), (-.004, .005)), plank(-1.5, 1.5, -.105, .105, (-.005, .006, -.004), (.005, -.006, .006), (.004, -.004))
    end = quad(-.3, .3, -.105, .105, (.005, -.006, -.005, .006), .58)
    back = flip(plank(-1.5, 1.5, -.3, .3, (.006, -.005, .006), (-.006, .005, -.006), (.004, -.005)))
    shade_a, shade_b = [(-.3, -.09), (.7, -.094), (1.478, -.092, K), (1.476, .062), (1.2, .012), (.6, -.04)], [(-.02, -.09), (.9, -.094), (1.478, -.093, K), (1.474, .036), (1.3, .018), (.8, -.03)]
    for k, bone, side, shade, cap in (("a", "beam-a", side_a, shade_a, [(-.02, -.09), (.286, -.092, K), (.283, .082), (.22, .014), (.12, -.06)]), ("b", "beam-b", side_b, shade_b, [(.04, -.091), (.286, -.092, K), (.282, .056), (.236, .02), (.16, -.056)])):
        lay(p, "e", f"{k}-casing", bone, "case", "w", end, -1.5, 1.5)
        touch(p, "e", f"{k}-cap-shade", bone, "case2", "w", cap, -1.509, -1.5)
        lay(p, "e", f"{k}-spigot", bone, "zinc", "w", ring(0, -.0395, [.064, .061, .065, .062, .064, .061]), -1.56, -1.5)
        touch(p, "e", f"{k}-spigot-bore", bone, "well", "w", ring(0, -.0395, [.047, .05, .046, .049, .048]), -1.561, -1.5, model=False)
        touch(p, "e", f"{k}-stubs", bone, "cu", "w", ring(-.11, .061, [.018, .016, .019, .017]), -1.565, -1.5, model=False)
        touch(p, "e", f"{k}-stub-high", bone, "cu", "w", ring(.11, .078, [.017, .019, .016, .018]), -1.565, -1.5, model=False)
        under(p, "f", f"{k}-casing", bone, "case", "u", side, ((-.297, .297), (-.298, .298), (-.299, .299)))
        lay(p, "f", f"{k}-casing", bone, "case", "u", side, -.3, .3)
        touch(p, "f", f"{k}-side-shade", bone, "case2", "u", shade, .3, .309)
        touch(p, "f", f"{k}-far-shade", bone, "case2", "u", [(q[0], -q[1], *q[2:]) for q in shade], -.309, -.3)
        lay(p, "f", f"{k}-spigot", bone, "zinc", "u", quad(-1.56, -1.5, -.102, .024, (0, 0, 0, -.003)), -.064, .064)
        lay(p, "p", f"{k}-spigot", bone, "zinc", "v", quad(-.064, .064, -1.56, -1.5, (-.002, 0, 0, 0)), -.102, .024)
        lay(p, "f", f"{k}-stub-high", bone, "cu", "u", quad(-1.565, -1.5, .062, .092, (0, .001, 0, 0)), .095, .125, role="texture")
        for i, u in ((0, -.11), (1, .11)):
            lay(p, "p", f"{k}-stub-{i}", bone, "cu", "v", quad(u - .015, u + .015, -1.565, -1.5), .05, .08, role="texture")
            p.add(stroke(f"{k}-stub-{i}", bone, CU, "burnt-sienna", (u, .061 + .016 * i, -1.55), (u, .061 + .016 * i, -1.4), .015, .014, role="texture", tone=.7))
        for i, w in ((0, -1.0), (1, 1.0)):
            for tag, u0, u1 in (("left", .3, .326), ("right", -.326, -.3)):
                touch(p, "efp" if tag == "left" or i == 0 else "fp", f"{k}-rod-{i}-{tag}", bone, "rod", "w", quad(u0, u1, -.155, -.09, (.002, 0, -.003, 0)), w - .013, w + .013)
        under(p, "p", f"{k}-back", bone, "case", "v", back, ((-.1045, -.09), (-.104, -.091), (-.1035, -.092)))
        lay(p, "p", f"{k}-back", bone, "case", "v", back, -.105, -.088)
        touch(p, "p", f"{k}-back-shade", bone, "case2", "v", [(0, -1.478), (-.284, -1.478, K), (-.282, .55), (-.24, -.3), (-.16, -1.1)], -.113, -.105)
        shell(p, bone, k, "case", back, side, end, .03, .017, ring(0, -.0395, [.06] * 8))
        spigot(p, bone, k, -1.56, .064, .05, -1.46)
    touch(p, "f", "a-side-core", "beam-a", "case3", "u", [(.95, -.09), (1.468, -.09, K), (1.466, .002), (1.32, -.05)], .3, .314)
    touch(p, "f", "b-side-core", "beam-b", "case3", "u", [(1.08, -.09), (1.468, -.09, K), (1.464, -.018), (1.36, -.056)], .3, .314)
    touch(p, "f", "a-side-dust", "beam-a", "dust", "u", drift(-.95, -.38, .066, (-.034, -.05, -.03)), .3, .3095)
    touch(p, "f", "b-side-dust", "beam-b", "dust", "u", drift(-.82, -.12, .066, (-.03, -.044, -.056, -.03)), .3, .3095)
    line(p, "f", "a-seam", "beam-a", "u", [(-1.44, .082), (-.6, .086), (.35, .081)], .3, .3005, model=.0025)
    line(p, "f", "b-seam", "beam-b", "u", [(-1.44, .085), (-.4, .081), (.62, .085)], .3, .3005, model=.0025)

    slot = lambda du: tuple(shift(flip(plank(-1.43, 1.43, a, c, (.002, -.002), (-.002, .002))), du) for a, c in ((.016, .042), (.498, .524)))
    tray = lambda du: shift(flip(plank(-1.495, 1.495, 0, .54, (.006, -.004, .005), (-.006, .004, -.005), (.005, -.005))), du)
    body(p, "a-plate", "beam-a", "perf", "v", tray(-.27), .079, .105, holes=slot(-.27))
    body(p, "a-well", "beam-a", "well", "v", flip(plank(-1.468, 1.468, -.268, .268, (0,), (0,))), -.088, .04, role="texture")
    for i, (a, b, base, reach) in enumerate(((-1.36, -.3, .046, (.04, .055, .034)), (.3, 1.3, .046, (.036, .052, .04)), (-.8, .4, .494, (-.044, -.058, -.036)))):
        body(p, f"a-dust-{i}", "beam-a", "soot", "v", shift(flip(drift(a, b, base, reach)), -.27), .105, .112, role="texture")
    b = "beam-b"
    hole = flip(plank(-1.47, 1.47, -.27, .27, (-.004, .004), (.004, -.004), (.004, -.004)))
    lay(p, "p", "b-rim", b, "case", "v", back, .095, .105, holes=(hole,))
    lay(p, "p", "b-well", b, "well", "v", hole, -.088, -.078, role="texture", model=True)
    for side, u0, u1 in (("left", .165, .222), ("right", -.215, -.16)):
        lay(p, "p", f"b-guide-{side}", b, "zinc", "v", flip(plank(-1.45, 1.45, u0, u1, (.005, -.004), (-.005, .004))), .02, .036, role="texture", model=True)
    lay(p, "p", "b-plenum", b, "zinc", "v", flip(plank(-1.465, 1.465, -.112, .112, (.003,), (-.003,))), -.078, .02, role="texture", model=True)
    pack = flip(plank(-1.38, 1.38, -.145, .145, (-.005, .005, -.004), (.005, -.005, .004), (.004, -.005)))
    under(p, "p", "b-coil", b, "sheet", "v", pack, ((.04, .068), (.04, .069)))
    lay(p, "p", "b-coil", b, "fin", "v", pack, .036, .07, model=True)
    touch(p, "p", "b-coil-shade", b, "fin2", "v", [(-.03, -1.355), (.128, -1.355, K), (.129, .75), (.1, .1), (.06, -.7)], .07, .0755)
    touch(p, "p", "b-bent", b, "bent", "v", [(-.03, .5), (.03, .35), (.09, .4), (.092, .58), (.03, .66), (-.02, .72)], .0755, .0785)
    for i, (w, u0, u1) in enumerate(((-1.16, -.125, .09), (-.78, -.12, .02), (-.36, -.125, .1), (.06, -.115, .05), (1.0, -.12, .11))):
        line(p, "p", f"b-fin-{i}", b, "v", [(u0, w), ((u0 + u1) / 2, w + (.007 if i % 2 else -.007)), (u1, w)], .0755, .076, model=.0025, material=FIN)
    tray_b, slots_b = tray(0), slot(0)
    for j, (lo, hi) in enumerate(((-.025, -.001), (-.0245, -.0015), (-.024, -.002))): lay(p, "fp", f"b-plate-paper-{j}", "plate-b", "white", "v", tray_b, lo, hi, role="texture", holes=slots_b)
    lay(p, "fp", "b-plate", "plate-b", "perf", "v", tray_b, -.026, 0, holes=slots_b, model=True, hatch="granulation")
    lay(p, "e", "b-plate", "plate-b", "perf", "w", quad(0, .54, -.026, 0, (.003, 0, -.003, 0)), -1.495, 1.495)
    touch(p, "fp", "b-plate-shade", "plate-b", "perf2", "v", [(.058, .8), (.056, 1.464, K), (.38, 1.466, K), (.21, 1.4), (.11, 1.2)], -.036, -.026, sink=(0, .012))
    touch(p, "fp", "b-plate-cast", "plate-b", "cast", "v", [(.053, -.1), (.054, 1.47, K), (.486, 1.472, K), (.32, 1.33), (.19, .95), (.1, .4)], -.032, -.026, sink=(0, .012))
    touch(p, "fp", "b-plate-room-shade", "plate-b", "perf2", "v", [(.483, -.95, K), (.484, .1), (.483, 1.02, K), (.44, .5), (.405, -.1), (.435, -.55)], 0, .01, sink=(.012, 0))
    touch(p, "fp", "b-plate-room-cast", "plate-b", "cast", "v", [(.487, -1.44, K), (.488, .2), (.487, 1.45, K), (.41, .95), (.32, .3), (.3, -.35), (.4, -1.0)], 0, .006, sink=(.012, 0))
    for i, (a, c, base, reach) in enumerate(((-1.36, -.45, .046, (.024, .038, .026)), (-.95, .1, .494, (-.022, -.034, -.04, -.024)), (.45, 1.25, .494, (-.036, -.024, -.03)))):
        touch(p, "fp", f"b-dust-coil-{i}", "plate-b", "soot", "v", flip(drift(a, c, base, reach)), -.033, -.026, sink=(0, .012))
        touch(p, "fp", f"b-dust-room-{i}", "plate-b", "soot", "v", flip(drift(-c, -a, .54 - base, [-r for r in reach])), 0, .007, sink=(.012, 0))


def s200(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.44, 0), (0, .02), (.44, 0), (.6, -.045), (.1, -.1), (-.36, -.08)])
    s.ground(F_, "ground", ROOT, [(-1.44, 0), (.1, .018), (1.54, 0), (1.76, -.045), (.4, -.1), (-1.3, -.08)])
    s.ground(P_, "ground", ROOT, [(-.05, -1.54), (.3, -1.5), (.34, -.3), (.4, .4), (.48, -1.5), (.25, -1.68), (-.05, -1.64)])
    for i, w in ((0, -.9), (1, .9)):
        for views, axis, outline, lo, hi in (("e" if i == 0 else "", "w", quad(-.35, .335, 0, .08, (0, .005, -.007, -.005), .4), w - .05, w + .05), ("f", "u", quad(w - .05, w + .05, 0, .08), -.35, .35), ("p", "v", quad(-.35, .352, w - .05, w + .05), 0, .08)):
            lay(p, views, f"bearer-{i}", "bearers", "pine", axis, outline, lo, hi, role="texture", model=axis == "w")
        for views, axis, outline, lo, hi in (("e" if i == 0 else "", "w", quad(-.295, .295, .001, .079, (0, -.008, 0, .008), .6), w - .055, w + .055), ("f", "u", quad(w - .055, w + .055, .001, .079, (0, -.006, 0, .006)), -.295, .295), ("p", "v", quad(-.295, .295, w - .055, w + .055), 0, .08)):
            lay(p, views, f"foam-{i}", "foam", "foam", axis, outline, lo, hi, role="texture", model=axis == "w")
        body(p, f"bearer-shade-{i}", "bearers", "pine2", "u", [(w - .03, .012, K), (w + .042, .012, K), (w + .04, .07), (w + .012, .046)], .334, .352, role="texture")
    touch(p, "e", "bearer-side", "bearers", "pine2", "w", [(.02, .014), (.335, .012, K), (.33, .068), (.2, .045)], -.97, -.95)
    end = quad(-.3, .3, -.105, .105, (.008, -.01, -.008, .01), .42)
    back = flip(plank(-1.5, 1.5, -.3, .3, (.01, -.008), (-.01, .009), (.006, -.007)))
    for k, bone, side, shade, cap in (("a", "beam-a", plank(-1.5, 1.5, -.105, .105, (.01, -.006), (-.008, .008), (-.006, .008)), [(-.1, -.088), (1.46, -.088, K), (1.455, .055), (.85, -.02)], [(.09, -.088), (.278, -.088, K), (.272, .07), (.19, -.02)]),
                                      ("b", "beam-b", plank(-1.5, 1.5, -.105, .105, (-.008, .009), (.009, -.008), (.006, -.006)), [(.2, -.088), (1.46, -.088, K), (1.45, .02), (1.0, -.034)], [(.12, -.088), (.278, -.088, K), (.27, .04), (.21, -.034)])):
        lay(p, "e", f"{k}-casing", bone, "case", "w", end, -1.5, 1.5)
        touch(p, "e", f"{k}-cap-shade", bone, "case2", "w", cap, -1.518, -1.5)
        touch(p, "e", f"{k}-spigot", bone, "well", "w", ring(0, -.04, [.066, .06, .064, .068, .061]), -1.56, -1.5, model=False)
        under(p, "f", f"{k}-casing", bone, "case", "u", side, ((-.297, .297), (-.298, .298), (-.299, .299)))
        lay(p, "f", f"{k}-casing", bone, "case", "u", side, -.3, .3)
        touch(p, "f", f"{k}-side-shade", bone, "case2", "u", shade, .3, .318)
        touch(p, "f", f"{k}-far-shade", bone, "case2", "u", [(q[0], -q[1], *q[2:]) for q in shade], -.318, -.3)
        lay(p, "f", f"{k}-spigot", bone, "zinc", "u", quad(-1.56, -1.495, -.102, .024), -.064, .064, role="texture")
        lay(p, "p", f"{k}-spigot", bone, "zinc", "v", quad(-.064, .064, -1.56, -1.495), -.102, .024, role="texture")
        for i, w in ((0, -1.0), (1, 1.0)):
            for tag, u0, u1 in (("left", .295, .332), ("right", -.332, -.295)):
                touch(p, "efp" if tag == "left" or i == 0 else "fp", f"{k}-bracket-{i}-{tag}", bone, "rod", "w", quad(u0, u1, -.135, -.08), w - .026, w + .026)
        under(p, "p", f"{k}-back", bone, "case", "v", back, ((-.1045, -.085), (-.104, -.086), (-.1035, -.087)))
        lay(p, "p", f"{k}-back", bone, "case", "v", back, -.105, -.084)
        touch(p, "p", f"{k}-back-shade", bone, "case2", "v", [(.04, -1.46), (-.27, -1.46, K), (-.266, .3), (-.17, -.95)], -.121, -.105)
        shell(p, bone, k, "case", back, side, end, .03, .021, ring(0, -.04, [.05] * 8))
        spigot(p, bone, k, -1.56, .064, .044, -1.46)
    tray = lambda du: shift(flip(plank(-1.49, 1.49, 0, .54, (.009, -.007), (-.01, .008), (.008, -.008))), du)
    slot = lambda du: tuple(shift(flip(plank(-1.41, 1.41, a, c, (.004,), (-.004,))), du) for a, c in ((.03, .068), (.472, .51)))
    body(p, "a-plate", "beam-a", "perf", "v", tray(-.27), .065, .105, holes=slot(-.27))
    body(p, "a-well", "beam-a", "well", "v", flip(plank(-1.465, 1.465, -.268, .268, (0,), (0,))), -.084, .02, role="texture")
    body(p, "a-dust", "beam-a", "soot", "v", shift(flip(drift(-.9, .7, .074, (.05, .085, .06))), -.27), .105, .12, role="texture")
    b, hole = "beam-b", flip(plank(-1.47, 1.47, -.262, .262, (-.006,), (.006,), (.005, -.005)))
    lay(p, "p", "b-rim", b, "case", "v", back, .09, .105, holes=(hole,))
    lay(p, "p", "b-well", b, "well", "v", hole, -.084, -.066, role="texture", model=True)
    pack = flip(plank(-1.4, 1.4, -.15, .15, (-.009, .008), (.009, -.008), (.007, -.008)))
    under(p, "p", "b-coil", b, "sheet", "v", pack, ((0, .038), (0, .039)))
    lay(p, "p", "b-coil", b, "fin", "v", pack, -.066, .04, role="texture", model=True)
    touch(p, "p", "b-coil-shade", b, "fin2", "v", [(-.02, -1.35), (.122, -1.35, K), (.122, .55), (.05, -.45)], .04, .052)
    touch(p, "p", "b-bent", b, "bent", "v", [(-.03, .52), (.05, .34), (.1, .48), (.03, .72)], .052, .06)
    tray_b, slots_b = tray(0), slot(0)
    for j, (lo, hi) in enumerate(((-.039, -.001), (-.0385, -.0015), (-.038, -.002))): lay(p, "fp", f"b-plate-paper-{j}", "plate-b", "white", "v", tray_b, lo, hi, role="texture", holes=slots_b)
    lay(p, "fp", "b-plate", "plate-b", "perf", "v", tray_b, -.04, 0, holes=slots_b, model=True)
    lay(p, "e", "b-plate", "plate-b", "perf", "w", quad(0, .54, -.04, 0, (.004, 0, -.004, 0)), -1.49, 1.49)
    touch(p, "fp", "b-plate-shade", "plate-b", "perf2", "v", [(.092, .7), (.092, 1.43, K), (.33, 1.43, K), (.19, 1.22)], -.058, -.04)
    touch(p, "fp", "b-plate-cast", "plate-b", "cast", "v", [(.084, -.15), (.086, 1.44, K), (.456, 1.44, K), (.26, 1.05)], -.052, -.04)
    touch(p, "fp", "b-plate-room-shade", "plate-b", "perf2", "v", [(.45, -.9, K), (.45, .95, K), (.39, .3), (.4, -.35)], 0, .016)
    touch(p, "fp", "b-plate-room-cast", "plate-b", "cast", "v", [(.457, -1.42, K), (.457, 1.42, K), (.36, .85), (.29, .1), (.34, -.8)], 0, .011)
    touch(p, "fp", "b-dust-coil", "plate-b", "soot", "v", flip(drift(-1.1, .1, .466, (-.04, -.062, -.044))), -.054, -.04)


def s500(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-.5, 0), (.5, 0), (.76, -.09), (.1, -.2), (-.42, -.15)])
    s.ground(F_, "ground", ROOT, [(-1.46, 0), (1.56, 0), (1.95, -.09), (.4, -.2), (-1.3, -.15)])
    s.ground(P_, "ground", ROOT, [(.1, -1.52), (.33, -1.3), (.4, .2), (.62, -1.5), (.3, -1.78)])
    for i, w in ((0, -.9), (1, .9)):
        for bone, ink, id, r in (("bearers", "pine2", f"bearer-{i}", .35), ("foam", "foam", f"foam-{i}", .285)):
            for views, axis, outline, lo, hi in (("e" if i == 0 else "", "w", quad(-r, r, 0, .08), w - .075, w + .075), ("f", "u", quad(w - .075, w + .075, 0, .08), -r, r), ("p", "v", quad(-r, r, w - .075, w + .075), 0, .08)):
                lay(p, views, id, bone, ink, axis, outline, lo, hi, role="texture", model=axis == "w")
    for k, bone, role, side, shade in (("a", "beam-a", "texture", plank(-1.5, 1.5, -.105, .105, (.014,), (-.012,), (-.01, .01)), [(-1.1, -.09), (1.42, -.085, K), (1.4, .075), (.2, .02)]),
                                       ("b", "beam-b", "body", plank(-1.5, 1.5, -.105, .105, (-.012,), (-.012,), (.01, -.01)), [(.1, -.08), (1.42, -.08, K), (1.4, .06), (.8, -.01)])):
        lay(p, "e", f"{k}-casing", bone, "case", "w", quad(-.3, .3, -.105, .105, (.012, -.014, -.012, .014)), -1.5, 1.5, role=role)
        touch(p, "e", f"{k}-cap-shade", bone, "case2", "w", [(-.06 if k == "b" else -.24, -.08), (.25, -.08, K), (.24, .07), (.1, .02)], -1.535, -1.5)
        touch(p, "e", f"{k}-spigot", bone, "zinc2", "w", ring(0, -.03, [.078, .07, .076, .072, .079]), -1.575, -1.5, model=False)
        under(p, "f", f"{k}-casing", bone, "case", "u", side, ((-.298, .298), (-.299, .299)))
        lay(p, "f", f"{k}-casing", bone, "case", "u", side, -.3, .3, role=role)
        touch(p, "f", f"{k}-side-shade", bone, "case2", "u", shade, .3, .335)
        touch(p, "f", f"{k}-far-shade", bone, "case2", "u", [(q[0], -q[1], *q[2:]) for q in shade], -.335, -.3)
        lay(p, "f", f"{k}-spigot", bone, "zinc2", "u", quad(-1.575, -1.49, -.1, .042), -.07, .07, role="texture")
        lay(p, "p", f"{k}-spigot", bone, "zinc2", "v", quad(-.072, .072, -1.575, -1.49), -.1, .042, role="texture")
        p.add(lathe(f"{k}-spigot", bone, GALV, "neutral-tint", [[-1.575, .072], [-1.49, .072]], [0, 0, 1], [0, -.03, 0], role="texture", tone=.62))
        back = flip(plank(-1.5, 1.5, -.3, .3, (.014,), (-.014,), (.01, -.01)))
        under(p, "p", f"{k}-back", bone, "case", "v", back, ((-.104, .104), (-.103, .103)))
        lay(p, "p", f"{k}-back", bone, "case", "v", back, -.105, .105, role=role)
        touch(p, "p", f"{k}-back-shade", bone, "case2", "v", [(.02, -1.4), (-.23, -1.4, K), (-.22, .1), (-.12, -.8)], -.135, -.105)
        body(p, f"{k}-block", bone, "case", "u", side, -.3, .3)
    body(p, "a-plate", "beam-a", "perf", "v", flip(plank(-1.45, 1.45, -.24, .24, (.01,), (-.01,))), .105, .112, role="texture")
    touch(p, "p", "b-coil", "beam-b", "fin2", "v", flip(plank(-1.36, 1.36, -.1, .15, (.02,), (-.015,), (.02, -.02))), .088, .113)
    leaf = flip(plank(-1.485, 1.485, 0, .54, (.014,), (-.016,), (.012, -.012)))
    for j, (lo, hi) in enumerate(((-.064, .009), (-.063, .008))): lay(p, "fp", f"b-plate-paper-{j}", "plate-b", "white", "v", leaf, lo, hi, role="texture")
    lay(p, "fp", "b-plate", "plate-b", "perf", "v", leaf, -.065, .01, role="texture", model=True)
    lay(p, "e", "b-plate", "plate-b", "perf", "w", quad(0, .54, -.065, .01), -1.485, 1.485, role="texture")
    touch(p, "fp", "b-plate-shade", "plate-b", "perf2", "v", [(.075, .55), (.075, 1.37, K), (.34, 1.37, K), (.18, 1.08)], -.095, -.065)
    touch(p, "fp", "b-plate-cast", "plate-b", "cast", "v", [(.07, -.3), (.07, 1.38, K), (.45, 1.38, K), (.24, .85)], -.08, -.065)
    touch(p, "fp", "b-plate-room-shade", "plate-b", "perf2", "v", [(.465, -1.3, K), (.465, 1.3, K), (.33, .5), (.31, -.4)], .01, .024)


SHEETS = [
    (50, s50,
     [("Paper-white casings with a grey touch widening to the lower right, the open plate granulated and pierced by six light slots, the cool fin pack in its dark well with a bruise of bent fins, sienna copper at both ends.", "Papierweiße Gehäuse mit einem grauen Tupfer, der nach unten rechts breiter wird, die offene Platte granuliert und von sechs hellen Schlitzen durchbrochen, das kühle Lamellenpaket in dunkler Wanne mit einem Bluterguss verbogener Lamellen, Siena-Kupfer an beiden Enden."),
      ("Outer sizes true; rods painted 12 instead of 8 mm, copper stubs 17 instead of 15 mm, slots 20 instead of 18 mm wide, face flanges as a rim of 28 mm.", "Außenmaße wahr; Stangen 12 statt 8 mm, Kupferstutzen 17 statt 15 mm, Schlitze 20 statt 18 mm breit gemalt, Kantflansche als Rand von 28 mm."),
      ("Perforation is the granulation of the wash, about nine hundred fins are twelve pencil strokes, two rows of tubes are one header and five sienna drops.", "Die Lochung ist die Granulation der Lavierung, rund neunhundert Lamellen sind zwölf Bleistiftstriche, zwei Rohrreihen sind ein Sammler und fünf Sienatropfen."),
      ("Nozzles, nuts, hinge barrels, cap rivets, tube sheets.", "Düsen, Muttern, Scharnierrollen, Kappennieten, Rohrböden.")],
     [("Open casings with swayed walls, an end cap pierced by the hollow spigot, the well with plenum, guides and fin pack, the plate with six real slots; every touch is a thin proud body.", "Offene Gehäuse mit geschwungenen Wänden, eine vom hohlen Stutzen durchbrochene Stirnkappe, die Wanne mit Luftkasten, Leitblechen und Lamellenpaket, die Platte mit sechs echten Schlitzen; jeder Tupfer ist ein dünner vorstehender Körper."),
      ("Walls 28 mm, plate 18 mm thick; touches stand 3 to 7 mm proud.", "Wände 28 mm, Platte 18 mm dick; die Tupfer stehen 3 bis 7 mm vor."),
      ("The lower beam holds one dark filling under its closed plate; the fin pack is one body with six graphite strokes.", "Der untere Balken hat unter der geschlossenen Platte eine dunkle Füllung; das Lamellenpaket ist ein Körper mit sechs Graphitstrichen."),
      ("Ground wash, tape remnant, grain, perforation (paint on the paper).", "Bodenlavierung, Klebebandrest, Maserung, Lochung (Farbe auf dem Papier).")]),
    (100, s100,
     [("Two long white casings with one wide grey touch each, the granulated plate with one long slot of light per side, three drifts of dust, the cool coil with five pencil strokes.", "Zwei lange weiße Gehäuse mit je einem breiten grauen Tupfer, die granulierte Platte mit einem langen Lichtschlitz je Seite, drei Staubfahnen, das kühle Register mit fünf Bleistiftstrichen."),
      ("Plate edge 26 mm, slots 26 mm, rods with bracket 26 mm, copper stubs 30 mm wide.", "Plattenkante 26 mm, Schlitze 26 mm, Stangen mit Halter 26 mm, Kupferstutzen 30 mm breit."),
      ("Bracket and rod are one stroke, the three slots of a row one, the bent fins one patch.", "Halter und Stange sind ein Strich, die drei Schlitze einer Reihe einer, die verbogenen Lamellen ein Fleck."),
      ("Type plate, lip seal, tape, header and bends, scratches on the cap.", "Typenschild, Lippendichtung, Klebeband, Sammler und Bögen, Kratzer auf der Kappe.")],
     [("Open shells with an inside: dark floor, plenum, two guide strips, the coil as one swayed body, the plate a tray with two real slots.", "Offene Schalen mit Innenraum: dunkler Boden, Luftkasten, zwei Leitstreifen, das Register als ein geschwungener Körper, die Platte eine Wanne mit zwei echten Schlitzen."),
      ("Walls 30 mm, plate 26 mm; touches 6 to 14 mm proud.", "Wände 30 mm, Platte 26 mm; Tupfer 6 bis 14 mm vorstehend."),
      ("Guides lie flat, stubs and pipes are one stroke each.", "Leitbleche liegen flach, Stutzen und Rohre sind je ein Strich."),
      ("Ground wash, perforation, type plate, seal.", "Bodenlavierung, Lochung, Typenschild, Dichtung.")]),
    (200, s200,
     [("Two white strokes on ochre and blue blocks under a tall grey plate with two slits of light; dark spigots, one dust drift, one bruise on the coil.", "Zwei weiße Striche auf ockerfarbenen und blauen Klötzen unter einer hohen grauen Platte mit zwei Lichtspalten; dunkle Stutzen, eine Staubfahne, ein Bluterguss auf dem Register."),
      ("Plate edge 40 mm, slots 38 mm, brackets 37 x 55 mm, bearers and foam 100 and 110 mm along the beam.", "Plattenkante 40 mm, Schlitze 38 mm, Halter 37 x 55 mm, Kanthölzer und Schaumstoff 100 und 110 mm entlang des Balkens."),
      ("Only casings, plate and rim carry the pencil; every other part is a wash without a line.", "Nur Gehäuse, Platte und Rand tragen den Bleistift; alles andere ist eine Lavierung ohne Linie."),
      ("Copper, guides, plenum, rods, fin strokes, seams.", "Kupfer, Leitbleche, Luftkasten, Stangen, Lamellenstriche, Fugen.")],
     [("Two open troughs with a dark floor and a coil, a slotted plate, hollow spigots, one touch per form.", "Zwei offene Tröge mit dunklem Boden und Register, eine geschlitzte Platte, hohle Stutzen, ein Tupfer je Form."),
      ("Plate 40 mm, walls 30 mm; touches 12 to 20 mm proud.", "Platte 40 mm, Wände 30 mm; Tupfer 12 bis 20 mm vorstehend."),
      ("Coil and plenum are one body, bracket and rod one block.", "Register und Luftkasten sind ein Körper, Halter und Stange ein Klotz."),
      ("Ground wash, copper, guides.", "Bodenlavierung, Kupfer, Leitbleche.")]),
    (500, s500,
     [("A pale blot of two bars with a grey sail above, a dark drop at the lower right, two ochre feet on a blue dash.", "Ein heller Fleck aus zwei Balken mit grauem Segel darüber, ein dunkler Tropfen unten rechts, zwei ockerfarbene Füße auf einem blauen Strich."),
      ("Plate edge 75 mm, bearers and foam 150 mm along the beam, spigot 144 mm wide and 75 mm long.", "Plattenkante 75 mm, Kanthölzer und Schaumstoff 150 mm entlang des Balkens, Stutzen 144 mm breit und 75 mm lang."),
      ("Only the upper beam carries the pencil; the coil is one cool stroke.", "Nur der obere Balken trägt den Bleistift; das Register ist ein kühler Strich."),
      ("Slots, brackets, dust, copper.", "Schlitze, Halter, Staub, Kupfer.")],
     [("Two bowed blocks, a leaning slab, four feet, two spigot stubs; one shade body per form.", "Zwei gebogene Blöcke, eine lehnende Tafel, vier Klötze, zwei Stutzen; ein Schattenkörper je Form."),
      ("Plate 75 mm thick, 10 mm proud of the face when shut; shades 14 to 35 mm proud.", "Platte 75 mm dick, geschlossen 10 mm vor der Sichtfläche; Schatten 14 bis 35 mm vorstehend."),
      ("Beams are closed blocks, the coil a thin cool plate on the upper one.", "Die Balken sind geschlossene Blöcke, das Register eine dünne kühle Platte auf dem oberen."),
      ("Ground wash, inside of the casing.", "Bodenlavierung, Innenraum des Gehäuses.")])]
for scale, artist, drawn, modelled in SHEETS:
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
