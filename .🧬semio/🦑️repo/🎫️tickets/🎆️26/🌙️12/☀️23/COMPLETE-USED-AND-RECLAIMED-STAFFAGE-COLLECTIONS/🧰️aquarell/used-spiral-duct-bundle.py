"""🌀 Used spiral duct bundle in aquarell at 1:50, 1:100, 1:200 and 1:500: six wet blue rings stacked 3-2-1 in a black strap with daylight in every bore, pencil seams winding along pale tubes, a red winch truck behind, grey and warm hanger frames lying in front. Every number is placed by hand in rest-pose metres."""
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, n, text, ring, spline, stroke, cut
from c_kit import arc
from garden import Garden

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, YARD, VIEW = "🧱️components/used-spiral-duct-bundle", "yard", {"e": E_, "f": F_, "p": P_}
ZN, PET, TAPE, WOOD, STEEL = "galvanised-steel-white-rust", "pet-strap", "sealing-tape", "yard-softwood", "painted-truck-steel"
INK = {"zinc": (ZN, "ultramarine-pale", .85), "zinc2": (ZN, "neutral-tint", .6), "cool": (ZN, "shadow-blue", .75), "light": (ZN, "paper", .9), "core": (ZN, "sepia", .5), "rust": (ZN, "burnt-sienna", .65), "seam": (ZN, "graphite", .35),
       "strap": (PET, "sepia", .55), "tape": (TAPE, "neutral-tint-pale", .9), "tape2": (TAPE, "neutral-tint", .6),
       "warm": (WOOD, "burnt-sienna-pale", .85), "warm2": (WOOD, "burnt-sienna", .62), "grey": (WOOD, "neutral-tint-pale", .85), "grey2": (WOOD, "neutral-tint", .55), "check": (WOOD, "sepia", .5),
       "red": (STEEL, "alizarin-pale", .85), "red2": (STEEL, "alizarin", .68), "tyre": (STEEL, "neutral-tint", .5), "bare": (STEEL, "paper", .9)}
PIPE = {"l3": ("bundle", .516, .238, .158), "m3": ("bundle", .2, .238, .158), "r3": ("bundle", -.116, .238, .158), "l2": ("bundle", .358, .4735, .1255), "r2": ("bundle", .042, .4735, .1255), "top": ("bundle", .2, .6055, .0805), "run": ("run", -.464, .1605, .0805)}
NOTES = text("Six used spiral ducts strapped as a pyramid, painted wet: pale ultramarine tubes with a neutral touch pooling low, the lock seam a slanting pencil stroke that comes and goes, white rust left as bare paper, the bores full of daylight; the strap is one sepia line, the timber grey with a warm remnant, the winch truck alizarin (its paint is not named by the asset, the painter chose it).",
             "Sechs gebrauchte Wickelfalzrohre, als Pyramide umreift, nass gemalt: helle Ultramarinrohre mit einem Neutraltupfer, der unten zusammenläuft, der Falz ein schräger Bleistiftstrich, der kommt und geht,"
             " Weißrost als blankes Papier, die Öffnungen voller Tageslicht; das Band ist eine Sepialinie, das Holz grau mit warmem Rest, der Windenstapler Alizarin (das Asset nennt seine Farbe nicht, sie ist gewählt).")


def quad(a0, a1, b0, b1, bow=(0, 0, 0, 0), at=.5):
    """▱ A hand-bowed wash with four lifted corners: how far the bottom, right, top and left edges sway, and where along the edge."""
    m, h = a0 + (a1 - a0) * at, b0 + (b1 - b0) * (1 - at)
    return [(a0, b0, K), (m, b0 + bow[0]), (a1, b0, K), (a1 + bow[1], h), (a1, b1, K), (m, b1 + bow[2]), (a0, b1, K), (a0 + bow[3], h)]


def plank(a0, a1, b0, b1, low, high, ends=(0, 0)):
    """📏 A long member along the first paper axis: both long edges sway by the hand-chosen offsets, the two ends by `ends`."""
    along = lambda sway, b: [(a0 + (a1 - a0) * (i + 1) / (len(sway) + 1), b + d) for i, d in enumerate(sway)]
    return [(a0, b0, K), *along(low, b0), (a1, b0, K), (a1 + ends[1], (b0 + b1) / 2), (a1, b1, K), *along(high, b1)[::-1], (a0, b1, K), (a0 + ends[0], (b0 + b1) / 2)]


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


def homed(p, bone, axis):
    """🏠 Carries a rest-pose outline swept along world x (z, y), y (x, z) or z (x, y) into the frame of its bone; frame-b lies turned over, its u and v point backwards."""
    o, side = p.s.bones[bone]["frame"]["o"], -1 if bone == "frame-b" else 1
    if axis == "z": return (lambda q: (side * (q[0] - o[0]), side * (q[1] - o[1]), *q[2:])), (lambda lo, hi: (lo - o[2], hi - o[2])), "w"
    if axis == "y": return (lambda q: (side * (q[0] - o[0]), q[1] - o[2], *q[2:])), (lambda lo, hi: tuple(sorted((side * (lo - o[1]), side * (hi - o[1]))))), "v"
    return (lambda q: (side * (q[1] - o[1]), q[0] - o[2], *q[2:])), (lambda lo, hi: tuple(sorted((side * (lo - o[0]), side * (hi - o[0]))))), "u"


def depths(axis, outline, lo, hi):
    """🪜 The paint order of a swept outline at rest: how near it comes to the eye of each view."""
    first, second = [q[0] for q in outline], [q[1] for q in outline]
    return {"z": {"e": -lo, "f": max(first), "p": max(second)}, "y": {"e": -min(second), "f": max(first), "p": hi}, "x": {"e": -min(first), "f": hi, "p": max(second)}}[axis]


def lay(p, views, id, bone, ink, axis, outline, lo, hi, role="body", holes=(), model=False, hatch=None, paper=0):
    """🖌️ One hand-drawn wash swept from lo to hi in the world, so that it travels and turns with its bone; `model` cuts the same outline as a body, `paper` lays that many opaque sheets under it."""
    material, swatch, tone = INK[ink]
    if role == "texture": outline = lifted(outline)
    place, span, sweep = homed(p, bone, axis)
    d = "".join(spline([place(q) for q in loop], True, {i for i, q in enumerate(loop) if len(q) > 2}) for loop in (outline, *holes))
    for view in views:
        for k in range(paper, -1, -1):
            a, b = (lo + .001 * k, hi) if axis == "z" and view == "e" else (lo, hi - .001 * k)
            z0, z1 = span(a, b)
            shape = {"id": f"{id}-paper-{k}" if k else id, "bone": bone, "role": "texture" if k else role, "z": round(5 + depths(axis, outline, lo, hi)[view] - .001 * k, 4), "filled": True, "tone": .95 if k else tone, "swatch": "paper" if k else swatch, "kind": "path", "d": d, "solid": {"kind": "extruded", "sweep": sweep, "z0": n(z0), "z1": n(z1)}}
            if hatch and not k: shape["hatch"] = hatch
            p.s._add(VIEW[view], shape)
    if model: carve(p, id, bone, ink, axis, outline, lo, hi, role, holes)


def carve(p, id, bone, ink, axis, outline, lo, hi, role="body", holes=()):
    """✂️ A body of the model cut from a hand-drawn outline."""
    material, swatch, tone = INK[ink]
    place, span, sweep = homed(p, bone, axis)

    def turned(loop, sign):
        loop = [place(q)[:2] if axis != "y" else place(q)[1::-1] for q in smooth(loop)]
        area = sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(loop, loop[1:] + loop[:1]))
        return [[round(c, 5) for c in q] for q in (loop if area * sign > 0 else loop[::-1])]
    p.add(cut(id, bone, material, swatch, turned(outline, 1), {"z": "xy", "y": "zx", "x": "yz"}[axis], *span(lo, hi), role=role, tone=tone, holes=[turned(hole, -1) for hole in holes] or None))


def wet(p, view, id, pipe, ink, outline, coat=1, end=3.0, role="texture"):
    """💧 A wash on the near side of a duct in one view; `coat` counts the layers over its first wash."""
    bone, z, y, r = PIPE[pipe]
    axis, lo, hi = {"e": ("z", z - r - .001 * coat, z), "p": ("y", y, y + r + .001 * coat), "f": ("x", end - .1, end + .001 * coat)}[view]
    lay(p, view, id, bone, ink, axis, outline, lo, hi, role=role)


def lines(p, view, id, bone, axis, strokes, lo, hi, mm=.13):
    """✏️ Open pencil strokes drawn in one go, every one a list of points."""
    place, span, sweep = homed(p, bone, axis)
    d = "".join(spline([place(q[:2]) for q in (*points, *((a + .0015, b + .0015) for a, b in points[::-1]))], False, {len(points) - 1, len(points)}) for points in strokes)
    z0, z1 = span(lo, hi)
    p.s._add(VIEW[view], {"id": id, "bone": bone, "role": "detail", "z": round(5 + depths(axis, [q for points in strokes for q in points], lo, hi)[view], 4), "filled": False, "tone": .35, "swatch": "graphite", "penMm": mm, "kind": "path", "d": d, "solid": {"kind": "extruded", "sweep": sweep, "z0": n(z0), "z1": n(z1)}})


def winds(p, view, id, pipe, lead, starts, mm=.13, coat=4):
    """🌀 The lock seam on one side of a duct: strokes (x, from, to), from and to between 1 (upper edge) and -1 (lower edge), so that the pencil may lift in the light."""
    bone, z, y, r = PIPE[pipe]
    mid = y if view == "e" else z
    strokes = [[(x + lead / 360 * math.degrees(math.acos(t)), mid + .97 * r * t) for t in (a + (b - a) * i / 5 for i in range(6))] for x, a, b in starts]
    axis, lo, hi = ("z", z - r - .001 * coat, z) if view == "e" else ("y", y, y + r + .001 * coat)
    lines(p, view, id, bone, axis, strokes, lo, hi, mm)


def shell(p, id, bone, ink, loop, inner=None, role="body", repeat=None):
    """🕸️ A closed skin through rings of world points; with `inner` rings it is a wall with an open bore, without them a full body whose ends are sewn across from side to side."""
    material, swatch, tone = INK[ink]
    m, c = len(loop), len(loop[0])
    points = [q for hoop in loop for q in hoop] + ([q for hoop in inner for q in hoop] if inner else [])
    at, tris = (lambda layer, s, k: (layer * m + s) * c + k % c), []
    four = lambda a, b, e, f: tris.extend(((a, b, e), (a, e, f)))
    for k in range(c):
        for s in range(m - 1):
            four(at(0, s, k), at(0, s, k + 1), at(0, s + 1, k + 1), at(0, s + 1, k))
            if inner: four(at(1, s, k), at(1, s + 1, k), at(1, s + 1, k + 1), at(1, s, k + 1))
        if inner:
            four(at(0, 0, k), at(1, 0, k), at(1, 0, k + 1), at(0, 0, k + 1))
            four(at(0, m - 1, k), at(0, m - 1, k + 1), at(1, m - 1, k + 1), at(1, m - 1, k))
    if not inner:
        for s, turned in ((0, True), (m - 1, False)):
            for k in range(c // 2 - 1):
                ids = [at(0, s, i) for i in (k, k + 1, c - 2 - k, c - 1 - k)]
                four(*(ids[::-1] if turned else ids))
        tris = [t for t in tris if len(set(t)) == 3]
    volume = sum(a[0] * (b[1] * e[2] - b[2] * e[1]) - a[1] * (b[0] * e[2] - b[2] * e[0]) + a[2] * (b[0] * e[1] - b[1] * e[0]) for a, b, e in ((points[i] for i in tri) for tri in tris))
    extra = {"repeat": repeat} if repeat else {}
    p.add({"id": id, "kind": "polyhedron", "bone": bone, "material": material, "role": role, "tone": tone, "swatch": swatch, "vertices": [[round(v, 5) for v in p.local(bone, q)] for q in points], "triangles": [list(t if volume > 0 else t[::-1]) for t in tris], **extra})


def hoop(x, y, z, r, sides, lean=0, sway=(0,), dent=None):
    """⭕ One ring of a tube: its axis leans by `lean` degrees up from ahead; `sway` are hand offsets of the radius round it, `dent` = (angle, half width, depth) pushes the wall in. Angles run from the left over the top."""
    out, c, s = [], math.cos(math.radians(lean)), math.sin(math.radians(lean))
    for k in range(sides):
        a = 360 * k / sides
        i = a / 360 * len(sway)
        q = r + sway[int(i) % len(sway)] * (1 - i % 1) + sway[(int(i) + 1) % len(sway)] * (i % 1)
        if dent: q -= dent[2] * math.exp(-.5 * (((a - dent[0] + 180) % 360 - 180) / dent[1]) ** 2)
        up, side = q * math.sin(math.radians(a)), q * math.cos(math.radians(a))
        out.append((x - up * s, y + up * c, z + side))
    return out


def tube(p, id, pipe, ink, wall, sides, stations, role="body", r=None, sway=(0,)):
    """🧻 An open duct with a real wall: stations (x[, dent])."""
    bone, z, y, radius = PIPE[pipe]
    r = r or radius
    rings = lambda q: [hoop(s[0], y, z, q, sides, 0, sway, s[1] if len(s) > 1 else None) for s in stations]
    shell(p, id, bone, ink, rings(r), rings(r - wall), role)


def pipe_along(p, id, bone, ink, sides, stations, wall=0, role="body"):
    """↪️ A tube along stations (x, y, z, lean, r), open when it has a wall."""
    rings = lambda t: [hoop(*q[:3], q[4] - t, sides, q[3]) for q in stations]
    shell(p, id, bone, ink, rings(0), rings(wall) if wall else None, role)


def glove(p, id, pipe, ink, rows, proud, r=None, cells=8, role="texture", hollow=None):
    """🌘 A second touch that hugs a duct: rows (x, from, to[, depth]) in degrees round it, thin and proud; `hollow` = (angle, half width) lets it sink into a dent by the depth of the row."""
    bone, z, y, radius = PIPE[pipe]
    r = r or radius
    at = lambda x, a, q: (x, y + q * math.sin(math.radians(a)), z + q * math.cos(math.radians(a)))
    sunk = lambda a, depth: r - (depth[0] * math.exp(-.5 * ((a - hollow[0]) / hollow[1]) ** 2) if depth else 0)
    arcs = [(x, [a + (b - a) * i / cells for i in range(cells + 1)], depth) for x, a, b, *depth in rows]
    shell(p, id, bone, ink, [[at(x, a, sunk(a, depth) + proud * (.35 if i in (0, cells) else 1)) for i, a in enumerate(turns)] + [at(x, a, sunk(a, depth) - .004) for a in turns[::-1]] for x, turns, depth in arcs], role=role)


def threads(p, id, pipe, lead, width, proud, starts):
    """🧵 The lock seam in the model: graphite strokes (x at 0 degrees, from, to) winding round the duct."""
    bone, z, y, r = PIPE[pipe]
    at = lambda x, a, q: (x, y + q * math.sin(math.radians(a)), z + q * math.cos(math.radians(a)))
    groups = []
    for x, a, b in starts:
        last = groups[-1] if groups else None
        if last and len(last[0]) == 1 or last and abs(x - last[0][-1] - last[0][1] + last[0][0]) < 1e-6: last[0].append(x)
        else: groups.append(([x], a, b))
    for i, (xs, a, b) in enumerate(groups):
        steps = max(4, round(abs(b - a) / 18))
        turns = [a + (b - a) * k / steps for k in range(steps + 1)]
        shell(p, f"{id}-{i}", bone, "seam", [[at(xs[0] + lead * t / 360 + e * width / 2, t, r + q) for e, q in ((-1, -.003), (1, -.003), (1, proud), (-1, proud))] for t in turns], role="detail", repeat={"count": len(xs), "translation": [round(xs[1] - xs[0], 5), 0, 0]} if len(xs) > 1 else None)


def belt(grow, sway=(0, 0, 0, 0, 0)):
    """🎗️ The taut line round the pyramid (z, y): two big arcs below, two shoulders, the crown."""
    a, b, c, d, e = (grow + q for q in sway)
    return [(-.116, .08 - grow, K), *arc(-.116, .238, [(250, .158 + a), (225, .158 + a), (200, .158 + a), (180, .158 + a), (160, .158 + a), (140, .158 + b)]), *arc(.042, .4735, [(138, .1255 + b), (118, .1255 + b)]), *arc(.2, .6055, [(116, .0805 + c), (90, .0805 + c), (64, .0805 + c)]),
            *arc(.358, .4735, [(62, .1255 + d), (42, .1255 + d)]), *arc(.516, .238, [(40, .158 + d), (20, .158 + e), (0, .158 + e), (-20, .158 + e), (-45, .158 + e), (-70, .158 + e)]), (.516, .08 - grow, K)]


def s50(p):
    q, f = quad, lambda i, pipe, radii, wall, end, turn=0: lay(p, "f", i, PIPE[pipe][0], "zinc", "x", ring(PIPE[pipe][1], PIPE[pipe][2], radii, turn=turn), end - .1, end, holes=[ring(PIPE[pipe][1], PIPE[pipe][2], [r - wall for r in radii], turn=turn)])
    for i, bone, x, low, high in ((0, "bearer-a", .5, (.002, -.002), (-.003, .002)), (1, "bearer-b", 2.5, (.001, .003), (.002, -.003))):
        lay(p, "e", "bearer", bone, "warm", "z", q(x - .04, x + .04, 0, .08, (.001, .002, -.002, -.001)), -.675, .775) if not i else lay(p, "e", "bearer-far", bone, "warm", "z", q(x - .04, x + .04, 0, .08, (.001, -.002, .002, .002)), -.675, .775)
        lay(p, "f", f"bearer-{i}", bone, "warm", "x", plank(-.675, .775, 0, .08, low, high, (.002, -.002)), x - .04, x + .04, model=True, paper=1 if i else 0)
        lay(p, "p", f"bearer-{i}", bone, "warm", "y", q(x - .04, x + .04, -.675, .775, (.002, .003, -.002, -.003), .4), 0, .08)
        for k, (a, b, h) in enumerate(((.548, .728, .155), (-.148, -.328, .155), (-.448, -.33, .13), (-.48, -.6, .13))):
            lay(p, "f" if i else "", f"wedge-{i}-{k}", bone, "grey", "x", [(a, .08, K), ((a + b) / 2, .08), (b, .08, K), (b + .002, h - .03), (b, h, K), ((a + b) / 2, (h + .08) / 2 + .003)], x - .038, x + .038, model=True)
            lay(p, "e", f"wedge-{i}-{k}", bone, "grey", "z", q(x - .038, x + .038, .08, h, (0, .001, .002, -.001)), min(a, b), max(a, b))
            lay(p, "p", f"wedge-{i}-{k}", bone, "grey", "y", q(x - .038, x + .038, min(a, b), max(a, b), (.001, .002, -.002, .001)), .08, h)
    lay(p, "f", "bearer-touch", "bearer-b", "warm2", "x", [(.1, .008), (.45, .006), (.768, .006, K), (.769, .07, K), (.7, .05), (.5, .032), (.28, .022)], 2.538, 2.546, role="texture", model=True)
    lay(p, "f", "bearer-check", "bearer-b", "check", "x", [(-.62, .052), (-.4, .046), (-.2, .05), (-.36, .055)], 2.538, 2.547, role="texture", model=True)
    lay(p, "p", "bearer-touch-a", "bearer-a", "warm2", "y", [(.505, -.668), (.535, -.669, K), (.536, -.58), (.522, -.61)], .076, .082, role="texture", model=True)
    lay(p, "p", "bearer-touch-b", "bearer-b", "warm2", "y", [(2.5, .685), (2.536, .682, K), (2.535, .768, K), (2.514, .74)], .076, .082, role="texture", model=True)
    s_ = {"frame-a": ((.62, .7), (.7, 3.133), (3.133, 3.213), 0, .04, "warm", "warm2"), "frame-b": ((2.26, 2.34), (-.173, 2.26), (-.253, -.173), .04, .08, "grey", "grey2")}
    for k, (bone, (sill, post, head, y0, y1, ink, dark)) in enumerate(s_.items()):
        sheet = k + (1 if k else 0)
        lay(p, "efp", f"{bone}-sill", bone, ink, "y", q(*sill, -1.28, -.76, (0, .002, 0, -.002)), y0, y1, model=True, paper=sheet)
        lay(p, "efp", f"{bone}-right", bone, ink, "y", plank(*post, -1.28, -1.2, (.003, 0, -.002), (-.002, .003, .002)), y0, y1, model=True, paper=sheet)
        lay(p, "fp", f"{bone}-left", bone, ink, "y", plank(*post, -.84, -.76, (-.002, .003, 0), (.002, -.003, .003)), y0, y1, model=True, paper=sheet)
        lay(p, "efp", f"{bone}-head", bone, ink, "y", q(*head, -1.28, -.76, (0, -.002, 0, .002)), y0, y1, model=True, paper=max(1, sheet))
    lay(p, "ep", "a-post-touch", "frame-a", "warm2", "y", [(2.4, -1.272), (2.8, -1.275), (3.12, -1.272, K), (3.125, -1.215), (3.0, -1.235), (2.7, -1.255)], .036, .045, role="texture", model=True)
    lay(p, "p", "a-post-touch-left", "frame-a", "warm2", "y", [(2.5, -.832), (2.9, -.835), (3.12, -.83, K), (3.1, -.79), (2.85, -.812)], .036, .045, role="texture", model=True)
    lay(p, "fp", "a-head-touch", "frame-a", "warm2", "y", [(3.17, -1.27), (3.207, -1.27, K), (3.208, -.9), (3.19, -1.05)], .036, .045, role="texture", model=True)
    lay(p, "fp", "b-sill-touch", "frame-b", "grey2", "y", [(2.3, -1.27), (2.334, -1.27, K), (2.335, -.95), (2.315, -1.1)], .076, .085, role="texture", model=True)
    lay(p, "ep", "b-post-touch", "frame-b", "grey2", "y", [(1.3, -1.272), (1.8, -1.275), (2.25, -1.272, K), (2.25, -1.22), (2.05, -1.245), (1.7, -1.258)], .076, .085, role="texture", model=True)
    lay(p, "fp", "b-post-warm", "frame-b", "warm", "y", [(.0, -.83), (.5, -.835), (.95, -.828), (.8, -.795), (.4, -.785), (.12, -.8)], .076, .084, role="texture", model=True)
    lay(p, "fp", "b-post-dark", "frame-b", "grey2", "y", [(1.35, -.834), (1.8, -.836), (2.2, -.832), (2.0, -.81), (1.6, -.818)], .076, .085, role="texture", model=True)
    lay(p, "fp", "b-head-warm", "frame-b", "warm", "y", [(-.245, -1.2), (-.18, -1.24), (-.178, -1.0), (-.2, -.9), (-.24, -1.0)], .076, .084, role="texture", model=True)
    lines(p, "p", "frame-grain", "frame-b", "y", [[(.1, -1.235), (.6, -1.24), (1.1, -1.236)], [(1.0, -.79), (1.5, -.785), (2.1, -.792)]], .07, .087)
    lay(p, "e", "portal", "truck", "red", "z", plank(1.17, 1.83, 0, 1.0, (0,), (-.003, .002), (.002, -.002)), .8, .86, holes=[q(1.23, 1.77, .09, .94, (.002, -.002, .003, .002))], model=True)
    lay(p, "e", "portal-touch", "truck", "red2", "z", [(1.79, .1), (1.826, .1, K), (1.827, .992, K), (1.5, .994), (1.44, .965), (1.7, .955), (1.785, .93), (1.8, .5)], .792, .802, role="texture", model=True)
    lay(p, "e", "portal-rub", "truck", "bare", "z", [(1.18, .72), (1.2, .7), (1.215, .78), (1.205, .88), (1.185, .86)], .794, .802, role="texture", model=True)
    lay(p, "f", "mast", "truck", "red", "x", q(.8, .86, 0, 1.0, (0, .002, 0, -.002), .4), 1.77, 1.83, paper=1)
    lay(p, "f", "mast-touch", "truck", "red2", "x", [(.832, .02, K), (.856, .02, K), (.857, .97, K), (.842, .8), (.846, .4)], 1.826, 1.836, role="texture", model=True)
    lay(p, "p", "mast-top", "truck", "red", "y", plank(1.17, 1.83, .8, .86, (.002, -.001), (-.002, .002)), .94, 1.0, paper=1)
    lay(p, "p", "mast-top-touch", "truck", "red2", "y", [(1.5, .806), (1.7, .804), (1.825, .805, K), (1.826, .845, K), (1.75, .826)], .996, 1.006, role="texture", model=True)
    lay(p, "efp", "winch", "truck", "tyre", "x", ring(.915, .94, [.055, .057, .054, .058, .054, .056]), 1.42, 1.58, model=True)
    lay(p, "f", "winch-core", "truck", "check", "x", ring(.918, .936, [.02, .022, .019, .023]), 1.57, 1.59, role="texture")
    for i, x in enumerate((1.13, 1.83)):
        lay(p, "ef", f"wheel-{i}", "truck", "tyre", "x", ring(.83, .075, [.075, .074, .075, .076, .075, .073, .075, .074]), x, x + .04, model=True, paper=1)
        lay(p, "f", f"wheel-hub-{i}", "truck", "bare", "x", ring(.829, .076, [.03, .032, .029, .031, .03]), x + .035, x + .044, role="texture", model=True)
        x = (1.17, 1.77)[i]
        lay(p, "efp", f"leg-{i}", "truck", "red", "y", q(x, x + .06, -.24, .8, (0, .002, 0, -.002)), 0, .03, model=True)
        lay(p, "efp", f"tine-{i}", "fork", "red", "y", [(x - .02, -.2), (x + .03, -.24), (x + .08, -.2), (x + .081, .3), (x + .08, .76, K), (x + .03, .76), (x - .02, .76, K), (x - .018, .3)], .032, .08, model=True, paper=1)
        lay(p, "p", f"tine-touch-{i}", "fork", "red2", "y", [(x + .05, -.18), (x + .076, -.17), (x + .077, .5), (x + .062, .2)], .076, .084, role="texture", model=True)
    lay(p, "e", "plate", "fork", "red", "z", q(1.14, 1.86, .03, .23, (.003, -.002, -.003, .002)), .76, .8, model=True, paper=1)
    lay(p, "fp", "plate", "fork", "red", "y", quad(1.14, 1.86, .76, .8), .03, .23, paper=1)
    lay(p, "e", "plate-touch", "fork", "red2", "z", [(1.45, .038), (1.853, .037, K), (1.854, .2), (1.78, .12), (1.6, .07)], .752, .762, role="texture", model=True)
    for i, x in enumerate((.9, 2.1)):
        lay(p, "f", f"strap-{i}", "bundle", "strap", "x", belt(.013, (0, .001, 0, -.001, .001)), x - .008, x + .008, role="texture", holes=[belt(-.002)], model=True) if i else carve(p, "strap-0", "bundle", "strap", "x", belt(.013, (.001, 0, .001, 0, 0)), x - .008, x + .008, "texture", [belt(-.002)])
        lay(p, "e", f"strap-{i}", "bundle", "strap", "z", [(x - .008, .07, K), (x + .008, .07, K), (x + .012, .3), (x + .007, .5), (x + .009, .699, K), (x - .007, .699, K), (x - .008, .5), (x - .004, .3)], -.286, .5, role="texture")
        lay(p, "p", f"strap-{i}", "bundle", "strap", "y", [(x - .008, -.286, K), (x + .008, -.286, K), (x + .006, 0), (x + .01, .3), (x + .008, .686, K), (x - .008, .686, K), (x - .006, .3), (x - .01, 0)], .3, .699, role="texture")
    lay(p, "e", "r3", "bundle", "zinc", "z", plank(0, 3.0, .08, .396, (.002, -.003, .003, 0), (-.003, -.008, -.002, .003), (-.003, .003)), -.274, .04, paper=2)
    lay(p, "e", "r2", "bundle", "zinc", "z", plank(0, 3.0, .348, .599, (.002, 0, -.002), (.002, -.003, .003, -.002), (.002, -.003)), -.0835, .16, paper=2)
    lay(p, "e", "top", "bundle", "zinc", "z", plank(0, 3.0, .525, .686, (0, .002, 0), (-.002, .003, -.003), (-.002, .002)), .1195, .28, paper=1)
    wet(p, "e", "r3-touch", "r3", "zinc2", [(.25, .1), (.9, .092), (1.9, .094), (2.99, .092, K), (2.992, .315), (2.93, .335), (2.6, .283), (2.1, .272), (1.6, .262), (.95, .268), (.5, .22)])
    wet(p, "e", "r3-cool", "r3", "cool", [(.12, .25), (.5, .262), (.92, .29), (1.0, .32), (.6, .315), (.2, .29)])
    wet(p, "e", "r3-dent", "r3", "zinc2", [(1.06, .33), (1.18, .288), (1.36, .275), (1.52, .3), (1.56, .335), (1.44, .322), (1.3, .312), (1.16, .322)], 2)
    wet(p, "e", "r3-dent-core", "r3", "core", [(1.24, .3), (1.37, .286), (1.48, .305), (1.36, .303)], 3)
    lines(p, "e", "r3-dent-line", "bundle", "z", [[(1.05, .345), (1.18, .37), (1.36, .374), (1.52, .358), (1.57, .335)], [(1.2, .335), (1.32, .327), (1.45, .334)]], -.28, 0)
    for i, (x, y, k) in enumerate(((.55, .362, 1), (1.82, .352, 1.2), (2.42, .366, .8), (.27, .345, .7))):
        wet(p, "e", f"r3-bloom-{i}", "r3", "light", [(x - .06 * k, y), (x - .02 * k, y - .016 * k), (x + .03 * k, y - .01 * k), (x + .07 * k, y - .014 * k), (x + .05 * k, y + .012 * k), (x + .01 * k, y + .008 * k), (x - .03 * k, y + .016 * k)], 2)
    wet(p, "e", "r3-tape", "r3", "tape", [(.03, .084, K), (.078, .085, K), (.083, .16), (.077, .24), (.082, .32), (.076, .385, K), (.05, .378), (.032, .391, K), (.029, .24)], 3, role="body")
    wet(p, "e", "r3-tape-fold", "r3", "tape2", [(.06, .1), (.076, .1, K), (.075, .3), (.066, .22)], 3.5)
    wet(p, "e", "r2-touch", "r2", "zinc2", [(.5, .36), (1.3, .355), (2.99, .355, K), (2.99, .47), (2.8, .452), (2.45, .43), (1.95, .438), (1.5, .418), (1.0, .424)])
    wet(p, "e", "r2-cool", "r2", "cool", [(1.6, .45), (2.05, .455), (2.55, .45), (2.5, .474), (2.1, .486), (1.75, .47)])
    wet(p, "e", "r2-knock", "r2", "zinc2", [(2.74, .575), (2.86, .545), (2.992, .515, K), (2.993, .588, K), (2.9, .584)], 2)
    lines(p, "e", "r2-knock-line", "bundle", "z", [[(2.72, .578), (2.85, .54), (2.99, .528)], [(2.79, .55), (2.9, .562), (2.98, .556)]], -.092, .1)
    for i, (x, y, k) in enumerate(((.4, .555, 1), (1.35, .565, 1.2), (2.3, .553, .9))):
        wet(p, "e", f"r2-bloom-{i}", "r2", "light", [(x - .07 * k, y), (x - .02 * k, y - .02 * k), (x + .04 * k, y - .008 * k), (x + .08 * k, y - .012 * k), (x + .04 * k, y + .018 * k), (x - .02 * k, y + .012 * k)], 2)
    wet(p, "e", "top-touch", "top", "zinc2", [(.9, .53), (2.0, .528), (2.992, .53, K), (2.992, .655), (2.88, .628), (2.5, .617), (1.8, .615), (1.3, .61)])
    winds(p, "e", "r3-seam", "r3", .125, [(.13, 1, -.9), (.255, 1, -.9), (.38, .9, -.2), (.63, 1, -.9), (.755, 1, .1), (.88, 1, -.9), (1.63, 1, -.9), (1.755, 1, -.9), (1.88, .5, -.9), (2.13, 1, -.9), (2.255, 1, -.9), (2.505, 1, .2), (2.63, 1, -.9), (2.755, 1, -.9), (2.88, 1, -.9)])
    winds(p, "e", "r2-seam", "r2", .125, [(.06, 1, -.9), (.185, 1, -.9), (.31, .5, -.9), (.56, 1, -.9), (.685, 1, -.9), (.81, 1, -.9), (1.06, 1, -.9), (1.185, .9, -.9), (1.56, 1, -.9), (1.685, 1, -.9), (1.81, 1, -.4), (1.935, 1, -.9), (2.185, .3, -.9), (2.435, 1, -.9), (2.56, 1, -.9), (2.685, .6, -.9)])
    winds(p, "e", "top-seam", "top", .125, [(.1, 1, -.9), (.35, 1, -.9), (.475, 1, -.9), (.725, 1, -.9), (1.1, 1, -.9), (1.225, 1, -.9), (1.475, 1, -.9), (1.85, 1, -.9), (1.975, 1, -.9), (2.225, 1, -.9), (2.6, 1, -.9), (2.725, 1, -.9)])
    lay(p, "e", "tee", "bundle", "zinc", "z", plank(3.0, 3.3, .3485, .5985, (.001,), (-.001,), (0, .002)), .233, .483)
    lay(p, "e", "tee-neck", "bundle", "zinc", "z", q(3.05, 3.21, .575, .6885, (0, .002, .001, -.002)), .278, .438)
    lay(p, "e", "tee-touch", "bundle", "zinc2", "z", [(3.03, .356), (3.29, .355, K), (3.292, .52), (3.25, .47), (3.15, .42)], .23, .4, role="texture")
    lay(p, "e", "tee-neck-touch", "bundle", "zinc2", "z", [(3.17, .59), (3.205, .592, K), (3.206, .682, K), (3.186, .65)], .275, .4, role="texture")
    for i, (a, b, c, d) in enumerate(((3.0, 3.014, .342, .605), (3.25, 3.264, .342, .605), (3.043, 3.217, .638, .652))):
        lay(p, "e", f"tee-bead-{i}", "bundle", "zinc2", "z", q(a, b, c, d), .226, .4, role="texture")
    lay(p, "e", "sleeve-a", "bundle", "zinc", "z", plank(2.99, 3.054, .08, .396, (0,), (0,), (0, .002)), .042, .358, paper=1)
    lay(p, "e", "sleeve-a-touch", "bundle", "zinc2", "z", [(3.02, .088), (3.05, .088, K), (3.051, .34), (3.035, .25)], .04, .3, role="texture")
    lay(p, "e", "sleeve-b", "bundle", "zinc", "z", plank(-.054, .01, .08, .396, (0,), (0,), (-.002, 0)), .358, .674)
    lay(p, "e", "run", "run", "zinc", "z", plank(0, 3.0, .08, .241, (.002, -.001, .002), (-.002, .003, 0, .002), (0, .002)), -.5445, -.38, paper=2)
    wet(p, "e", "run-touch", "run", "zinc2", [(.35, .088), (1.2, .085), (2.99, .087, K), (2.991, .175), (2.88, .16), (2.3, .128), (1.7, .134), (1.0, .116)])
    wet(p, "e", "run-light", "run", "light", [(.95, .205), (1.25, .196), (1.6, .204), (1.9, .2), (1.7, .222), (1.3, .218)])
    wet(p, "e", "run-tape", "run", "tape", [(2.93, .087, K), (2.978, .085, K), (2.982, .16), (2.978, .235, K), (2.955, .24), (2.932, .234, K), (2.928, .16)], 5, role="body")
    winds(p, "e", "run-seam", "run", .125, [(.12, 1, -.9), (.245, 1, -.9), (.37, 1, -.5), (.745, 1, -.9), (.87, 1, -.9), (1.12, .2, -.9), (1.37, 1, -.9), (1.495, .1, -.9), (1.87, 1, -.9), (1.995, 1, -.9), (2.12, 1, -.9), (2.5, 1, -.9), (2.625, 1, -.9), (2.75, 1, -.9)])
    elbow = [(.012, .0805, K), (-.02, .081), (-.105, .101), (-.183, .15), (-.234, .222), (-.253, .32), (-.253, .3735, K), (-.173, .3735), (-.093, .3735, K), (-.093, .32), (-.083, .285), (-.058, .253), (-.013, .2405), (.012, .2405, K)]
    lay(p, "e", "bend", "run", "zinc", "z", elbow, -.5445, -.38, paper=1)
    lay(p, "e", "bend-touch", "run", "zinc2", "z", [(.004, .088, K), (-.1, .11), (-.175, .165), (-.225, .24), (-.18, .245), (-.12, .19), (-.06, .15), (.004, .14, K)], -.5455, -.38, role="texture")
    for i, (a, b, c, d) in enumerate(((-.259, -.087, .326, .34), (-.002, .012, .0745, .2465))):
        lay(p, "e", f"bend-bead-{i}", "run", "zinc2", "z", q(a, b, c, d), -.55, -.378, role="texture")
    for i, x in enumerate((.6, 2.4)):
        lay(p, "e", f"rod-{i}", "run", "zinc2", "z", [(x - .008, .24, K), (x + .008, .24, K), (x + .006, .33), (x + .008, .413, K), (x - .008, .413, K), (x - .01, .33)], -.472, -.456, role="texture")
        lay(p, "e", f"rod-cut-{i}", "run", "rust", "z", [(x - .01, .413), (x + .01, .412), (x + .009, .36), (x, .335), (x - .009, .365)], -.474, -.456, role="texture")
        lay(p, "e", f"clamp-{i}", "run", "zinc2", "z", q(x - .0125, x + .0125, .068, .2545, (0, .001, 0, -.001)), -.558, -.37, role="texture")
    lay(p, "f", "tower", "run", "zinc", "x", q(-.544, -.384, .16, .3735, (0, .001, .001, -.001)), -.25, -.1)
    lay(p, "f", "tower-touch", "run", "zinc2", "x", [(-.45, .235), (-.39, .23, K), (-.389, .368, K), (-.42, .35), (-.435, .28)], -.25, -.09, role="texture")
    lay(p, "f", "tower-bead", "run", "zinc2", "x", q(-.55, -.378, .326, .34), -.25, -.08, role="texture")
    lay(p, "f", "run-dark", "run", "zinc2", "x", ring(-.464, .1605, [.07, .069, .071, .07, .069, .071]), -.1, 0, role="texture")
    lay(p, "f", "run-glow", "run", "cool", "x", [(-.53, .165), (-.5, .118), (-.455, .096), (-.41, .12), (-.4, .16), (-.43, .14), (-.475, .13)], -.1, .1, role="texture")
    f("run", "run", [.0805, .08, .081, .0805, .08, .081, .0805, .08], .014, 3.0)
    for i in (1,):
        lay(p, "f", "clamp", "run", "zinc2", "x", ring(-.464, .1605, [.096, .095, .097, .096, .095, .097, .095, .096]), 2.3875, 2.4125, role="texture", holes=[ring(-.464, .1605, [.078, .079, .078, .079, .078, .079, .078, .079])])
        lay(p, "f", "lugs", "run", "zinc2", "x", [(-.58, .15, K), (-.555, .15, K), (-.555, .172, K), (-.58, .172, K)], 2.39, 2.41, role="texture")
        lay(p, "f", "lugs-left", "run", "zinc2", "x", [(-.373, .15, K), (-.348, .15, K), (-.348, .172, K), (-.373, .172, K)], 2.39, 2.41, role="texture")
        lay(p, "f", "rod", "run", "zinc2", "x", [(-.472, .24, K), (-.456, .24, K), (-.458, .33), (-.456, .413, K), (-.472, .413, K), (-.473, .33)], 2.392, 2.408, role="texture")
        lay(p, "f", "rod-cut", "run", "rust", "x", [(-.474, .413), (-.454, .412), (-.455, .365), (-.464, .34), (-.473, .36)], 2.392, 2.41, role="texture")
    lay(p, "f", "run-tape", "run", "tape2", "x", arc(-.464, .1605, [(-28, .087), (20, .088), (90, .087), (150, .088), (205, .087), (205, .078), (150, .079), (90, .078), (20, .079), (-28, .078)]), 2.93, 2.98, role="texture")
    wet(p, "f", "run-ring-touch", "run", "zinc2", arc(-.464, .1605, [(-100, .079), (-60, .0795), (-20, .079), (15, .0785), (-20, .069), (-60, .069)]), 2)
    f("l3", "l3", [.158, .157, .159, .158, .157, .158, .159, .158, .157, .158], .018, 3.0)
    f("r3", "r3", [.158, .158, .157, .158, .155, .15, .157, .158, .159, .158], .018, 3.0)
    f("r2", "r2", [.1255, .125, .126, .121, .1, .101, .12, .126, .1255, .125, .126, .1255], .017, 3.0)
    f("top", "top", [.0805, .08, .081, .0805, .08, .081, .0805, .08], .015, 3.0)
    f("m3", "m3", [.158, .1575, .158, .159, .158, .157, .158, .158, .159], .02, 3.054)
    f("l2", "l2", [.125, .126, .125, .124, .1255, .125, .124, .125, .126], .018, 3.3)
    for i, pipe, end, ink, bow in (("l3-sky", "l3", 2.9, "cool", [(200, .135), (165, .136), (130, .135), (95, .136), (55, .134), (100, .112), (135, .098), (170, .108)]), ("m3-sky", "m3", 2.95, "cool", [(215, .13), (180, .134), (140, .133), (105, .134), (75, .132), (110, .108), (150, .092), (190, .106)]),
                                 ("r3-sky", "r3", 2.9, "cool", [(190, .132), (155, .122), (120, .134), (80, .135), (40, .134), (85, .114), (125, .1), (160, .104)]), ("l2-sky", "l2", 3.2, "zinc2", [(210, .103), (170, .104), (130, .103), (90, .104), (60, .102), (95, .082), (135, .07), (175, .08)]),
                                 ("r2-sky", "r2", 2.9, "cool", [(230, .103), (200, .103), (175, .1), (200, .074), (225, .084)]), ("top-sky", "top", 2.9, "cool", [(195, .062), (150, .063), (105, .062), (60, .062), (105, .046), (150, .04)])):
        wet(p, "f", i, pipe, ink, arc(PIPE[pipe][1], PIPE[pipe][2], bow), end=end)
    for i, pipe, end, bow in (("l3-low", "l3", 3.0, [(-110, .1565), (-70, .157), (-30, .1565), (15, .157), (45, .1565), (15, .142), (-30, .141), (-70, .142)]), ("m3-low", "m3", 3.054, [(-95, .1565), (-60, .157), (-20, .1565), (10, .156), (-20, .14), (-60, .14)]), ("r3-low", "r3", 3.0, [(-130, .1565), (-85, .157), (-40, .157), (0, .1565), (-40, .142), (-85, .141)]),
                              ("l2-low", "l2", 3.3, [(-90, .1235), (-50, .124), (-10, .1235), (30, .124), (55, .1235), (25, .11), (-10, .109), (-50, .11)]), ("r2-low", "r2", 3.0, [(-100, .1245), (-60, .1245), (-15, .124), (20, .1245), (-15, .11), (-60, .11)])):
        wet(p, "f", i, pipe, "zinc2", arc(PIPE[pipe][1], PIPE[pipe][2], bow), 2, end)
    lines(p, "f", "r2-crease", "bundle", "x", [[(-.05, .565), (-.028, .54), (-.045, .515)]], 2.9, 3.004)
    lay(p, "f", "tee-neck", "bundle", "zinc", "x", q(.278, .438, .585, .6885, (0, .001, .001, -.001)), 3.05, 3.21, paper=1)
    lay(p, "f", "tee-neck-touch", "bundle", "zinc2", "x", [(.39, .6), (.432, .597, K), (.434, .683, K), (.408, .66)], 3.05, 3.211, role="texture")
    lay(p, "f", "tee-neck-bead", "bundle", "zinc2", "x", q(.271, .445, .638, .652), 3.05, 3.217, role="texture")
    lay(p, "p", "l3", "bundle", "zinc", "y", plank(0, 3.0, .358, .674, (0, .002, 0), (.003, -.002, .002), (-.002, .002)), .238, .396, paper=2)
    lay(p, "p", "r3", "bundle", "zinc", "y", plank(0, 3.0, -.274, .042, (-.002, .009, -.002, .002, 0), (0, .002, 0), (.002, -.002)), .238, .396, paper=2)
    lay(p, "p", "l2", "bundle", "zinc", "y", plank(0, 3.0, .2325, .4835, (.002, 0, -.002), (-.002, .003, -.002), (-.002, 0)), .4735, .599, paper=2)
    lay(p, "p", "r2", "bundle", "zinc", "y", plank(0, 3.0, -.0835, .1675, (.002, -.002, .003, .012), (0, .002, 0), (.002, .003)), .4735, .599, paper=2)
    lay(p, "p", "top", "bundle", "zinc", "y", plank(0, 3.0, .1195, .2805, (0, -.002, .002), (.002, 0, -.002), (-.002, .002)), .6055, .686, paper=2)
    wet(p, "p", "l3-touch", "l3", "zinc2", [(.25, .492), (1.0, .487), (2.25, .492), (1.95, .528), (1.45, .566), (1.0, .55), (.55, .555)])
    wet(p, "p", "l3-pool", "l3", "zinc2", [(2.72, .49), (2.99, .49, K), (2.99, .665, K), (2.9, .62), (2.84, .55)])
    wet(p, "p", "l2-touch", "l2", "zinc2", [(1.5, .284), (2.3, .28), (2.99, .282, K), (2.99, .455), (2.88, .4), (2.6, .345), (2.1, .32)])
    wet(p, "p", "top-touch", "top", "zinc2", [(1.1, .126), (2.1, .124), (2.992, .126, K), (2.992, .205), (2.8, .18), (2.3, .162), (1.7, .16)])
    wet(p, "p", "r2-touch", "r2", "zinc2", [(.3, -.076), (1.2, -.078), (2.4, -.076), (2.99, -.055, K), (2.992, .06), (2.8, .035), (2.3, .0), (1.6, .012), (.9, -.022)])
    wet(p, "p", "r3-touch", "r3", "zinc2", [(.4, -.262), (1.05, -.266), (1.8, -.264), (2.99, -.266, K), (2.992, -.16), (2.75, -.185), (2.3, -.208), (1.75, -.2), (1.3, -.185), (.9, -.222)])
    wet(p, "p", "r3-cool", "r3", "cool", [(1.7, -.17), (2.2, -.172), (2.6, -.155), (2.4, -.13), (2.0, -.138)])
    wet(p, "p", "r3-dent-core", "r3", "core", [(1.12, -.25), (1.3, -.238), (1.48, -.25), (1.3, -.226)], 2)
    for i, (pipe, x, z, k) in enumerate((("l3", .45, .61, 1), ("l3", 1.6, .625, 1.2), ("l2", 1.25, .42, 1.1), ("l2", 2.45, .43, .9), ("top", .65, .23, .7), ("r2", .55, .06, 1), ("r2", 1.95, .08, 1.1), ("r3", .7, -.13, .9), ("r3", 2.0, -.112, 1))):
        wet(p, "p", f"bloom-{i}", pipe, "light", [(x - .07 * k, z), (x - .02 * k, z - .02 * k), (x + .04 * k, z - .01 * k), (x + .08 * k, z - .014 * k), (x + .05 * k, z + .016 * k), (x, z + .01 * k), (x - .04 * k, z + .018 * k)], 2)
    wet(p, "p", "r3-tape", "r3", "tape", [(.03, -.27, K), (.078, -.27, K), (.082, -.22), (.077, -.16, K), (.055, -.166), (.031, -.155, K)], 3, role="body")
    wet(p, "p", "l2-tape", "l2", "tape", [(2.95, .3, K), (2.998, .3, K), (2.998, .475, K), (2.952, .478, K), (2.947, .39)], 5, role="body")
    lines(p, "p", "r2-crease", "bundle", "y", [[(2.72, -.05), (2.85, -.02), (2.99, -.03)], [(2.8, .0), (2.9, .012), (2.98, .002)]], .5, .606)
    winds(p, "p", "l3-seam", "l3", .125, [(.05, 1, .05), (.175, 1, .05), (.3, 1, .05), (.6, 1, .05), (.725, 1, .05), (1.05, 1, .05), (1.175, 1, .05), (1.3, 1, .05), (1.8, 1, .05), (1.925, 1, .05), (2.2, 1, .05), (2.45, 1, .05), (2.575, 1, .05), (2.7, 1, .05), (2.85, 1, .05)])
    winds(p, "p", "l2-seam", "l2", .125, [(.12, 1, -.5), (.245, 1, -.5), (.495, 1, -.5), (.62, 1, -.5), (.745, 1, -.5), (1.0, 1, -.5), (1.375, 1, -.5), (1.5, 1, -.5), (1.75, 1, -.5), (1.875, 1, -.5), (2.2, 1, -.5), (2.325, 1, -.5), (2.575, 1, -.5), (2.7, 1, -.5)])
    winds(p, "p", "top-seam", "top", .125, [(.08, 1, -.95), (.205, 1, -.95), (.455, 1, -.95), (.78, 1, -.95), (1.08, 1, -.95), (1.205, 1, -.95), (1.33, 1, -.95), (1.7, 1, -.95), (1.825, 1, -.95), (2.2, 1, -.95), (2.45, 1, -.95), (2.575, 1, -.95), (2.825, 1, -.95)])
    winds(p, "p", "r2-seam", "r2", .125, [(.05, .6, -.95), (.3, .6, -.95), (.425, .6, -.95), (.675, .6, -.95), (.8, .6, -.95), (1.05, .6, -.95), (1.175, .6, -.95), (1.5, .6, -.95), (1.625, .6, -.95), (1.75, .6, -.95), (2.125, .6, -.95), (2.25, .6, -.95), (2.5, .6, -.95), (2.625, .6, -.95)])
    winds(p, "p", "r3-seam", "r3", .125, [(.13, .15, -.95), (.255, .15, -.95), (.505, .15, -.95), (.63, .15, -.95), (.98, .15, -.6), (1.6, .15, -.95), (1.725, .15, -.95), (1.85, .15, -.95), (2.15, .15, -.95), (2.4, .15, -.95), (2.525, .15, -.95), (2.775, .15, -.95), (2.9, .15, -.95)])
    lay(p, "p", "sleeve-a", "bundle", "zinc", "y", q(3.0, 3.054, .042, .358, (0, .001, 0, 0)), .238, .39)
    lay(p, "p", "sleeve-b", "bundle", "zinc", "y", q(-.054, 0, .358, .674, (0, 0, 0, -.001)), .238, .39)
    lay(p, "p", "sleeve-b-touch", "bundle", "zinc2", "y", [(-.048, .364, K), (-.006, .364, K), (-.008, .5), (-.03, .44)], .238, .392, role="texture")
    lay(p, "p", "tee", "bundle", "zinc", "y", plank(2.998, 3.3, .233, .483, (0,), (0,), (0, .001)), .4735, .5985, paper=1)
    lay(p, "p", "tee-touch", "bundle", "zinc2", "y", [(3.02, .24), (3.293, .24, K), (3.295, .37), (3.25, .31), (3.13, .27)], .4735, .5995, role="texture")
    for i, x in enumerate((3.0, 3.25)):
        lay(p, "p", f"tee-bead-{i}", "bundle", "zinc2", "y", q(x, x + .014, .2265, .4895), .4735, .602, role="texture")
    lay(p, "p", "tee-mouth", "bundle", "zinc", "y", ring(3.13, .358, [.086, .085, .086, .087, .085, .086]), .6, .6885, holes=[ring(3.13, .358, [.066, .067, .066, .067, .066, .067])], paper=1)
    lay(p, "p", "tee-bore", "bundle", "zinc2", "y", ring(3.13, .358, [.066, .067, .066, .067, .066, .067]), .5, .66, role="texture")
    lay(p, "p", "tee-core", "bundle", "core", "y", [(3.075, .37), (3.09, .405), (3.13, .42), (3.165, .4), (3.13, .39), (3.1, .36)], .5, .67, role="texture")
    lay(p, "p", "run", "run", "zinc", "y", plank(0, 3.0, -.5445, -.3835, (.002, -.002, 0), (0, .002, -.002), (0, .002)), .1605, .241, paper=2)
    wet(p, "p", "run-touch", "run", "zinc2", [(.7, -.538), (1.6, -.54), (2.99, -.538, K), (2.992, -.44), (2.8, -.468), (2.2, -.494), (1.4, -.5)])
    wet(p, "p", "run-tape", "run", "tape", [(2.93, -.54, K), (2.979, -.541, K), (2.976, -.46), (2.98, -.388, K), (2.931, -.387, K), (2.934, -.46)], 5, role="body")
    winds(p, "p", "run-seam", "run", .125, [(.1, 1, -.95), (.225, 1, -.95), (.475, 1, -.95), (.725, 1, -.95), (.85, 1, -.95), (1.1, 1, -.95), (1.475, 1, -.95), (1.6, 1, -.95), (1.85, 1, -.95), (1.975, 1, -.95), (2.225, 1, -.95), (2.55, 1, -.95), (2.675, 1, -.95)])
    lay(p, "p", "bend", "run", "zinc", "y", [(.012, -.5445, K), (-.09, -.543), (-.173, -.5445), (-.23, -.52), (-.253, -.464), (-.23, -.408), (-.173, -.3835), (-.09, -.385), (.012, -.3835, K)], .16, .3, paper=1)
    lay(p, "p", "bend-mouth", "run", "zinc", "y", ring(-.173, -.464, [.086, .085, .086, .087, .085, .086]), .3, .3735, holes=[ring(-.173, -.464, [.066, .067, .066, .067, .066, .067])])
    lay(p, "p", "bend-bore", "run", "zinc2", "y", ring(-.173, -.464, [.066, .067, .066, .067, .066, .067]), .2, .36, role="texture")
    lay(p, "p", "bend-core", "run", "core", "y", [(-.228, -.455), (-.21, -.418), (-.173, -.402), (-.138, -.42), (-.172, -.43), (-.205, -.465)], .2, .37, role="texture")
    lay(p, "p", "bend-bead", "run", "zinc2", "y", q(-.002, .012, -.55, -.378), .16, .3, role="texture")
    for i, x in enumerate((.6, 2.4)):
        lay(p, "p", f"clamp-{i}", "run", "zinc2", "y", q(x - .0125, x + .0125, -.58, -.348, (0, .001, 0, -.001)), .1605, .2545, role="texture")
        lay(p, "p", f"rod-{i}", "run", "rust", "y", ring(x, -.464, [.011, .012, .011, .012]), .25, .413, role="texture")
    p.s.ground(E_, "ground", YARD, [(-.36, 0), (.8, .006), (2.3, 0), (3.4, .004), (3.62, -.012), (3.0, -.03), (1.4, -.026), (.1, -.03)])
    p.s.ground(F_, "ground", YARD, [(-1.38, 0), (-.3, .006), (.7, 0), (1.18, -.01), (.6, -.03), (-.6, -.026)])
    p.s.ground(P_, "ground", YARD, [(2.7, -.7), (3.1, -.66), (3.12, .1), (3.4, .2), (3.42, -.5), (3.36, -1.2), (3.05, -1.36), (1.6, -1.35), (.9, -1.32), (2.2, -1.3), (3.2, -1.24), (3.24, -.8)])
    bump = lambda f_: (155, 26, .034 * f_)
    knock = lambda f_: (130, 32, .036 * f_)
    tube(p, "l3", "l3", "zinc", .009, 36, [(0,), (1.4,), (3.0,)], sway=(0, .001, 0, -.001, .001))
    tube(p, "m3", "m3", "zinc", .009, 36, [(0,), (1.6,), (3.0,)], sway=(0, 0, .001, 0))
    tube(p, "r3", "r3", "zinc", .009, 36, [(0,), (1.02,), (1.1, bump(.4)), (1.2, bump(.85)), (1.31, bump(1)), (1.42, bump(.8)), (1.52, bump(.3)), (1.6,), (3.0,)], sway=(0, -.001, 0, .0005))
    tube(p, "l2", "l2", "zinc", .009, 32, [(0,), (3.0,)], sway=(0, .001, 0))
    tube(p, "r2", "r2", "zinc", .009, 32, [(0,), (2.7,), (2.8, knock(.35)), (2.9, knock(.75)), (3.0, knock(1))])
    tube(p, "top", "top", "zinc", .008, 28, [(0,), (3.0,)])
    tube(p, "run", "run", "zinc", .008, 28, [(0,), (3.0,)])
    threads(p, "l3-threads", "l3", .125, .006, .004, [(x, -40, 82) for x in (.05, .175, .3, .6, .725, 1.05, 1.175, 1.3, 1.8, 1.925, 2.2, 2.45, 2.575, 2.7, 2.85)])
    threads(p, "r3-threads", "r3", .125, .006, .004, [(x - .03, 96, 215) for x in (.255, .38, .63, .755, .88, 1.75, 1.88, 2.13, 2.255, 2.505, 2.63, 2.755, 2.88)])
    threads(p, "l2-threads", "l2", .125, .006, .004, [(x, 12, 120) for x in (.12, .245, .495, .62, 1.0, 1.375, 1.5, 1.75, 1.875, 2.2, 2.325, 2.575, 2.7)])
    threads(p, "r2-threads", "r2", .125, .006, .004, [(x, 55, 190) for x in (.05, .3, .425, .675, 1.05, 1.175, 1.5, 1.625, 1.75, 2.125, 2.25, 2.5)])
    threads(p, "top-threads", "top", .125, .006, .004, [(x, 5, 175) for x in (.08, .205, .455, .78, 1.08, 1.205, 1.33, 1.7, 1.825, 2.2, 2.45, 2.575, 2.825)])
    threads(p, "run-threads", "run", .125, .006, .004, [(x, -30, 215) for x in (.1, .225, .475, .725, .85, 1.1, 1.475, 1.6, 1.85, 1.975, 2.225, 2.55, 2.675)])
    glove(p, "r3-shade", "r3", "zinc2", [(.25, 212, 216), (.6, 198, 226), (1.1, 194, 230), (1.6, 192, 236), (2.2, 190, 240), (2.7, 184, 244), (2.95, 168, 246)], .006)
    glove(p, "r3-hollow", "r3", "zinc2", [(1.1, 158, 164, .0136), (1.2, 163, 186, .0289), (1.31, 166, 196, .034), (1.42, 162, 188, .0272), (1.52, 153, 162, .0102)], .006, cells=8, hollow=(155, 26))
    glove(p, "l3-shade", "l3", "zinc2", [(.6, -30, -26), (1.2, -40, -8), (2.0, -46, 0), (2.6, -50, 8), (2.95, -52, 22)], .006)
    glove(p, "l2-shade", "l2", "zinc2", [(.4, 6, 10), (1.0, -4, 18), (1.9, -6, 24), (2.6, -6, 30), (2.9, -6, 42)], .006)
    glove(p, "r2-shade", "r2", "zinc2", [(.5, 170, 174), (1.1, 164, 186), (1.7, 160, 188), (2.2, 160, 188), (2.7, 158, 188)], .006)
    glove(p, "r2-knock", "r2", "zinc2", [(2.8, 134, 140, .0126), (2.9, 128, 156, .027), (2.995, 118, 160, .0355)], .005, cells=8, hollow=(130, 32))
    glove(p, "top-shade", "top", "zinc2", [(1.1, 160, 165), (1.8, 152, 188), (2.5, 146, 192), (2.96, 132, 194)], .005)
    glove(p, "run-shade", "run", "zinc2", [(.4, 214, 220), (1.0, 200, 236), (1.8, 192, 244), (2.5, 192, 250), (2.9, 176, 252)], .005)
    for i, (pipe, rows) in enumerate((("r3", [(1.72, 158, 162), (1.76, 150, 166), (1.82, 146, 163), (1.88, 150, 168), (1.92, 157, 161)]), ("r3", [(.5, 150, 154), (.54, 141, 157), (.6, 145, 160), (.64, 151, 155)]), ("r2", [(.46, 118, 124), (.52, 104, 130), (.6, 110, 126), (.68, 116, 121)]), ("r2", [(1.86, 112, 116), (1.92, 102, 124), (1.99, 108, 128), (2.05, 113, 118)]),
                                       ("l2", [(1.17, 58, 64), (1.23, 48, 72), (1.31, 54, 70), (1.37, 58, 64)]), ("l3", [(1.5, 38, 44), (1.57, 28, 52), (1.66, 34, 50), (1.72, 40, 45)]), ("top", [(.6, 74, 82), (.65, 62, 104), (.7, 70, 96), (.74, 78, 86)]))):
        glove(p, f"bloom-{i}", pipe, "light", rows, .005, cells=5)
    glove(p, "r3-tape", "r3", "tape", [(.03, 107, 253), (.078, 103, 256)], .007, cells=14, role="body")
    glove(p, "run-tape", "run", "tape", [(2.93, -28, 208), (2.98, -32, 212)], .006, cells=18, role="body")
    glove(p, "l2-tape", "l2", "tape", [(2.947, -28, 119), (2.998, -31, 122)], .006, cells=14, role="body")
    tube(p, "sleeve-a", "m3", "zinc", .009, 32, [(2.97,), (3.054,)], r=.155)
    tube(p, "sleeve-a-bead", "m3", "zinc2", .012, 32, [(3.0,), (3.014,)], r=.164, role="texture")
    tube(p, "sleeve-b", "l3", "zinc", .009, 32, [(-.054,), (.03,)], r=.155)
    tube(p, "sleeve-b-bead", "l3", "zinc2", .012, 32, [(-.014,), (0,)], r=.164, role="texture")
    tube(p, "tee", "l2", "zinc", .009, 32, [(2.98,), (3.3,)], r=.125)
    for i, x in enumerate((3.0, 3.25)): tube(p, f"tee-bead-{i}", "l2", "zinc2", .012, 32, [(x,), (x + .014,)], r=.1315, role="texture")
    glove(p, "tee-shade", "l2", "zinc2", [(3.03, -30, -24), (3.12, -40, 0), (3.24, -46, 16)], .005, r=.125)
    pipe_along(p, "tee-neck", "bundle", "zinc", 24, [(3.13, .567, .358, 90, .08), (3.13, .6885, .358, 90, .08)], .009)
    pipe_along(p, "tee-neck-bead", "bundle", "zinc2", 24, [(3.13, .638, .358, 90, .086), (3.13, .652, .358, 90, .086)], .012, role="texture")
    way = [(.01, .1605, 180), (-.013, .1605, 180), (-.054, .166, 165), (-.093, .182, 150), (-.126, .2074, 135), (-.1516, .2405, 120), (-.1675, .279, 105), (-.173, .3205, 90), (-.173, .3735, 90)]
    pipe_along(p, "bend", "run", "zinc", 24, [(x, y, -.464, a, .08) for x, y, a in way], .008)
    pipe_along(p, "bend-shade", "run", "zinc2", 12, [(-.03, .1, -.464, 178, .018), (-.1, .117, -.466, 152, .036), (-.165, .16, -.466, 134, .042), (-.21, .222, -.464, 114, .034), (-.232, .28, -.464, 100, .015)], role="texture")
    pipe_along(p, "bend-bead-0", "run", "zinc2", 24, [(-.173, .326, -.464, 90, .086), (-.173, .34, -.464, 90, .086)], .012, role="texture")
    tube(p, "bend-bead-1", "run", "zinc2", .012, 24, [(-.002,), (.012,)], r=.086, role="texture")
    for i, x in enumerate((.6, 2.4)):
        tube(p, f"clamp-{i}", "run", "zinc2", .016, 28, [(x - .0125,), (x + .0125,)], r=.0945, role="texture")
        for k, z in enumerate((-.5675, -.3605)): carve(p, f"lug-{i}-{k}", "run", "zinc2", "x", q(z - .0125, z + .0125, .15, .172), x - .01, x + .01, "texture")
        p.add(stroke(f"rod-{i}", "run", ZN, "neutral-tint", p.local("run", (x, .25, -.464)), p.local("run", (x, .36, -.464)), .008, .008, role="texture", tone=.6), stroke(f"rod-cut-{i}", "run", ZN, "burnt-sienna", p.local("run", (x, .355, -.464)), p.local("run", (x, .404, -.464)), .009, .009, role="texture", tone=.65))


def s100(p):
    def o(id, pipe, radii, hole, end, turn=0):
        bone, z, y, _ = PIPE[pipe]
        lay(p, "f", id, bone, "zinc", "x", ring(z, y, radii, turn=turn), end - .1, end, holes=[ring(z, y, hole, turn=turn)])
    for i, bone, x, low, high in ((0, "bearer-a", .5, (.003, -.003), (-.004, .003)), (1, "bearer-b", 2.5, (.002,), (-.004,))):
        lay(p, "e", bone, bone, "warm", "z", quad(x - .042, x + .042, 0, .08, (0, .003, 0, -.002)), -.675, .775)
        lay(p, "f", bone, bone, "warm", "x", plank(-.675, .775, 0, .08, low, high), x - .042, x + .042, model=True, paper=i)
        lay(p, "p", bone, bone, "warm", "y", quad(x - .042, x + .042, -.675, .775, (.003, -.004, -.003, .004), .55), 0, .08)
        for k, wedge in enumerate(([(.56, .08, K), (.73, .08, K), (.728, .157, K), (.66, .118)], [(-.17, .08, K), (-.33, .08, K), (-.328, .157, K), (-.25, .118)], [(-.49, .08, K), (-.604, .08, K), (-.602, .137, K), (-.55, .108)])):
            lay(p, "f" if i else "", f"wedge-{i}-{k}", bone, "grey", "x", wedge, x - .04, x + .04, model=True)
            lay(p, "p", f"wedge-{i}-{k}", bone, "grey", "y", quad(x - .04, x + .04, min(q[0] for q in wedge), max(q[0] for q in wedge), (0, .003, 0, -.003)), .08, wedge[2][1])
        lay(p, "e", f"wedge-{i}", bone, "grey", "z", quad(x - .04, x + .04, .08, .137, (0, .002, .002, 0)), -.604, -.49)
    lay(p, "f", "bearer-touch", "bearer-b", "warm2", "x", [(.2, .012), (.766, .012, K), (.768, .066, K), (.62, .046), (.4, .038)], 2.538, 2.551, role="texture", model=True)
    lay(p, "p", "bearer-touch-end", "bearer-a", "warm2", "y", [(.5, -.665), (.538, -.667, K), (.539, -.56), (.516, -.6)], .076, .088, role="texture", model=True)
    for bone, outer, inner, y0, y1, ink, sheets in (("frame-a", plank(.62, 3.213, -1.28, -.76, (.004, -.003, .002), (-.003, .004, -.002), (.003, -.003)), plank(.703, 3.13, -1.198, -.842, (-.004, .003), (.003, -.004), (.004, 0)), 0, .04, "warm", 0),
                                                    ("frame-b", plank(-.253, 2.34, -1.28, -.76, (-.003, .003, .002), (.004, -.002, .002), (0, .003)), plank(-.17, 2.257, -1.198, -.842, (.003, -.004), (-.004, .003), (0, -.004)), .04, .08, "grey", 2)):
        lay(p, "p", bone, bone, ink, "y", outer, y0, y1, holes=[inner], model=True, paper=sheets)
        lay(p, "ef", bone, bone, ink, "y", outer, y0, y1, holes=[inner], paper=1)
    lay(p, "ep", "a-touch", "frame-a", "warm2", "y", [(2.42, -1.268), (2.9, -1.27), (3.2, -1.268, K), (3.203, -.95), (3.165, -1.12), (3.05, -1.215), (2.75, -1.245)], .036, .05, role="texture", model=True)
    lay(p, "efp", "b-touch", "frame-b", "grey2", "y", [(1.2, -1.268), (1.8, -1.27), (2.328, -1.268, K), (2.33, -.92), (2.295, -1.1), (2.2, -1.21), (1.8, -1.238)], .076, .09, role="texture", model=True)
    lay(p, "fp", "b-warm", "frame-b", "warm", "y", [(-.1, -.83), (.5, -.832), (1.05, -.825), (.7, -.785), (.2, -.79)], .076, .088, role="texture", model=True)
    lay(p, "e", "portal", "truck", "red", "z", [(1.165, 0, K), (1.23, 0, K), (1.232, .03, K), (1.5, .034), (1.77, .03, K), (1.768, 0, K), (1.835, 0, K), (1.832, .5), (1.835, 1.0, K), (1.5, .997), (1.165, 1.0, K), (1.169, .5)], .8, .86, holes=[quad(1.232, 1.768, .095, .93, (.004, -.003, .003, .002))], model=True)
    lay(p, "e", "portal-touch", "truck", "red2", "z", [(1.795, .1), (1.827, .1, K), (1.827, .99, K), (1.55, .988), (1.65, .955), (1.775, .925), (1.802, .6)], .788, .802, role="texture", model=True)
    lay(p, "f", "mast", "truck", "red", "x", quad(.798, .862, 0, 1.0, (0, .003, 0, -.003), .6), 1.77, 1.835, paper=1)
    lay(p, "f", "mast-touch", "truck", "red2", "x", [(.826, .015, K), (.856, .015, K), (.857, .82, K), (.84, .5)], 1.826, 1.848, role="texture", model=True)
    lay(p, "p", "mast-top", "truck", "red", "y", plank(1.165, 1.835, .798, .862, (.003,), (-.003,)), .93, 1.0, paper=1)
    lay(p, "p", "mast-top-touch", "truck", "red2", "y", [(1.52, .808), (1.828, .806, K), (1.829, .85, K), (1.72, .83)], .99, 1.012, role="texture", model=True)
    lay(p, "efp", "winch", "truck", "tyre", "x", ring(.915, .94, [.056, .054, .058, .055, .057]), 1.42, 1.58, model=True, role="texture")
    for i, x in enumerate((1.125, 1.835)):
        lay(p, "ef", f"wheel-{i}", "truck", "tyre", "x", ring(.83, .076, [.076, .074, .077, .075, .076, .074]), x, x + .042, model=True, role="texture")
        lay(p, "f", f"hub-{i}", "truck", "bare", "x", ring(.828, .078, [.028, .03, .027, .031, .029]), x + .035, x + .052, role="texture", model=True)
        x = (1.168, 1.772)[i]
        lay(p, "efp", f"leg-{i}", "truck", "red", "y", quad(x, x + .06, -.24, .8, (0, -.003, 0, .002), .6), 0, .03, model=True)
        lay(p, "efp", f"tine-{i}", "fork", "red", "y", [(x - .02, -.18), (x + .03, -.24), (x + .08, -.18), (x + .078, .76, K), (x - .018, .76, K)], .032, .08, model=True, paper=1)
    lay(p, "e", "plate", "fork", "red", "z", quad(1.14, 1.86, .032, .23, (.004, -.003, -.004, .003), .4), .76, .8, model=True, paper=1)
    lay(p, "fp", "plate", "fork", "red", "y", quad(1.14, 1.86, .76, .8), .032, .23, paper=1)
    lay(p, "e", "plate-touch", "fork", "red2", "z", [(1.5, .045), (1.848, .042, K), (1.85, .19), (1.72, .1)], .748, .762, role="texture", model=True)
    lay(p, "f", "strap", "bundle", "strap", "x", belt(.02, (0, .002, -.001, 0, .001)), 2.087, 2.113, role="texture", holes=[belt(-.003)], model=True)
    carve(p, "strap-near", "bundle", "strap", "x", belt(.02, (.001, 0, .001, .001, 0)), .887, .913, "texture", [belt(-.003)])
    for i, (x, a, b) in enumerate(((.9, .004, -.003), (2.1, -.004, .003))):
        lay(p, "e", f"strap-{i}", "bundle", "strap", "z", [(x - .013, .062, K), (x + .013, .062, K), (x + .013 + a, .35), (x + .013, .704, K), (x - .013, .704, K), (x - .013 + b, .35)], -.292, .5, role="texture")
        lay(p, "p", f"strap-{i}", "bundle", "strap", "y", [(x - .013, -.292, K), (x + .013, -.292, K), (x + .013 + b, .2), (x + .013, .692, K), (x - .013, .692, K), (x - .013 + a, .2)], .3, .705, role="texture")
    lay(p, "e", "r3", "bundle", "zinc", "z", plank(0, 3.0, .08, .396, (.004, -.004), (-.008, .003), (-.004, .004)), -.274, .04, paper=2)
    lay(p, "e", "r2", "bundle", "zinc", "z", plank(0, 3.0, .348, .599, (.003, -.002), (-.004, .003), (.003, -.005)), -.0835, .16, paper=2)
    lay(p, "e", "top", "bundle", "zinc", "z", plank(0, 3.0, .525, .686, (.003,), (-.004,), (-.003, .003)), .1195, .28, paper=1)
    wet(p, "e", "r3-touch", "r3", "zinc2", [(.6, .1), (2.985, .096, K), (2.988, .33), (2.8, .3), (2.2, .285), (1.62, .29), (1.3, .325), (1.1, .285), (.85, .22)])
    wet(p, "e", "r3-dent", "r3", "core", [(1.12, .3), (1.32, .278), (1.52, .305), (1.33, .318)], 2)
    lines(p, "e", "r3-dent-line", "bundle", "z", [[(1.02, .34), (1.18, .37), (1.42, .37), (1.6, .335)]], -.28, 0)
    wet(p, "e", "r3-bloom", "r3", "light", [(.34, .345), (.46, .315), (.6, .33), (.74, .325), (.66, .366), (.52, .358), (.42, .374)], 2)
    wet(p, "e", "r3-tape", "r3", "tape", [(.03, .086, K), (.1, .086, K), (.108, .24), (.098, .386, K), (.06, .37), (.028, .39, K)], 3, role="body")
    wet(p, "e", "r2-touch", "r2", "zinc2", [(1.0, .36), (2.985, .358, K), (2.988, .5), (2.7, .46), (2.2, .455), (1.6, .43)])
    wet(p, "e", "r2-knock", "r2", "zinc2", [(2.72, .57), (2.985, .515, K), (2.988, .59, K), (2.86, .588)], 2)
    wet(p, "e", "r2-bloom", "r2", "light", [(1.32, .555), (1.46, .53), (1.62, .543), (1.78, .54), (1.68, .575), (1.5, .57)], 2)
    wet(p, "e", "top-touch", "top", "zinc2", [(1.5, .535), (2.985, .535, K), (2.985, .645), (2.6, .62), (2.0, .612)])
    winds(p, "e", "r3-seam", "r3", .25, [(.2, 1, -.85), (.45, 1, .2), (1.7, 1, -.85), (1.95, 1, -.85), (2.2, 1, 0), (2.65, 1, -.85)], .13)
    winds(p, "e", "r2-seam", "r2", .25, [(.1, 1, -.85), (.35, 1, -.85), (.6, 1, -.3), (1.1, 1, -.85), (1.9, 1, -.85), (2.4, 1, -.85)], .13)
    winds(p, "e", "top-seam", "top", .25, [(.3, 1, -.8), (.55, 1, -.8), (1.3, 1, -.8), (2.3, 1, -.8), (2.55, 1, -.8)], .13)
    lay(p, "e", "tee", "bundle", "zinc", "z", [(3.0, .348, K), (3.3, .348, K), (3.302, .47), (3.3, .599, K), (3.216, .602, K), (3.214, .689, K), (3.13, .687), (3.044, .689, K), (3.046, .602, K), (3.0, .599, K)], .233, .483)
    lay(p, "e", "tee-touch", "bundle", "zinc2", "z", [(3.08, .36), (3.29, .358, K), (3.29, .58), (3.215, .59, K), (3.208, .675), (3.17, .64), (3.2, .5)], .229, .4, role="texture")
    lay(p, "e", "sleeve", "bundle", "zinc2", "z", quad(3.0, 3.054, .08, .396, (0, .002, 0, 0)), .042, .358, role="texture")
    lay(p, "e", "sleeve-b", "bundle", "zinc2", "z", quad(-.054, .01, .08, .396, (0, 0, 0, -.002)), .358, .674, role="texture")
    lay(p, "e", "run", "run", "zinc", "z", [(-.05, .084), (.4, .082), (1.5, .078), (3.0, .08, K), (3.004, .16), (3.0, .241, K), (1.6, .244), (.0, .241, K), (-.06, .256), (-.09, .3), (-.093, .3735, K), (-.173, .371), (-.253, .3735, K), (-.25, .26), (-.2, .165), (-.13, .108)], -.5445, -.3835, paper=2)
    wet(p, "e", "run-touch", "run", "zinc2", [(.7, .09), (2.99, .088, K), (2.99, .185), (2.7, .15), (1.9, .14), (1.2, .125)])
    wet(p, "e", "bend-touch", "run", "zinc2", [(.0, .09), (-.12, .115), (-.2, .18), (-.235, .25), (-.17, .225), (-.09, .16)])
    wet(p, "e", "run-tape", "run", "tape2", [(2.925, .085, K), (2.978, .085, K), (2.975, .24, K), (2.93, .238, K)], 3)
    winds(p, "e", "run-seam", "run", .25, [(.2, 1, -.8), (.9, 1, -.8), (1.15, 1, -.8), (1.9, 1, -.8), (2.6, 1, -.8)], .13)
    for i, x in enumerate((.6, 2.4)):
        lay(p, "e", f"rod-{i}", "run", "zinc2", "z", quad(x - .012, x + .012, .24, .413, (0, .002, 0, -.002)), -.476, -.452, role="texture")
        lay(p, "e", f"rod-cut-{i}", "run", "rust", "z", quad(x - .014, x + .014, .36, .413), -.478, -.45, role="texture")
        lay(p, "e", f"clamp-{i}", "run", "zinc2", "z", quad(x - .016, x + .016, .0625, .2585), -.562, -.366, role="texture")
    lay(p, "f", "tower", "run", "zinc", "x", quad(-.544, -.384, .16, .3735, (0, .002, .002, -.002)), -.25, -.1)
    lay(p, "f", "tower-touch", "run", "zinc2", "x", [(-.44, .24), (-.39, .235, K), (-.389, .366, K), (-.425, .34)], -.25, -.09, role="texture")
    lay(p, "f", "run-dark", "run", "zinc2", "x", ring(-.464, .1605, [.062, .06, .063, .061, .06]), -.1, 0, role="texture")
    lay(p, "f", "clamp", "run", "zinc2", "x", ring(-.464, .1605, [.098, .096, .099, .097, .098, .096]), 2.384, 2.416, role="texture", holes=[ring(-.464, .1605, [.076, .077, .076, .077, .076, .077])])
    lay(p, "f", "rod", "run", "zinc2", "x", quad(-.476, -.452, .24, .413, (0, .002, 0, -.002)), 2.388, 2.412, role="texture")
    lay(p, "f", "rod-cut", "run", "rust", "x", quad(-.478, -.45, .36, .413), 2.388, 2.414, role="texture")
    o("run", "run", [.0805, .0795, .081, .08, .0805, .08], [.054, .055, .053, .054, .055, .054], 3.0)
    wet(p, "f", "run-ring-touch", "run", "zinc2", arc(-.464, .1605, [(-100, .078), (-50, .079), (0, .078), (30, .077), (-10, .058), (-60, .057)]), 2)
    o("l3", "l3", [.158, .156, .16, .158, .157, .159, .157, .158], [.13, .131, .129, .131, .13, .128, .131, .13], 3.0)
    o("r3", "r3", [.158, .157, .159, .154, .152, .158, .157, .158], [.13, .129, .131, .122, .124, .131, .13, .129], 3.0)
    o("r2", "r2", [.1255, .127, .122, .099, .118, .126, .1255, .126], [.1, .099, .094, .073, .09, .1, .101, .099], 3.0)
    o("top", "top", [.0805, .08, .081, .0805, .079, .081], [.054, .055, .054, .053, .055, .054], 3.0)
    o("m3", "m3", [.158, .159, .157, .158, .1585, .157, .158], [.128, .129, .127, .128, .129, .128, .127], 3.054)
    o("l2", "l2", [.1255, .125, .127, .125, .1255, .126, .125], [.098, .097, .099, .098, .097, .098, .099], 3.3)
    for i, pipe, end, ink, bow in (("l3-sky", "l3", 2.9, "cool", [(205, .126), (160, .127), (110, .126), (60, .125), (110, .096), (155, .084)]), ("m3-sky", "m3", 2.95, "cool", [(220, .123), (175, .124), (130, .123), (90, .124), (135, .082), (180, .09)]), ("r3-sky", "r3", 2.9, "cool", [(195, .12), (150, .116), (100, .126), (50, .125), (105, .1), (150, .086)]),
                                   ("l2-sky", "l2", 3.2, "zinc2", [(205, .094), (160, .095), (110, .094), (65, .093), (110, .068), (160, .062)])):
        wet(p, "f", i, pipe, ink, arc(PIPE[pipe][1], PIPE[pipe][2], bow), end=end)
    for i, pipe, end, bow in (("l3-low", "l3", 3.0, [(-110, .155), (-60, .156), (-10, .155), (40, .155), (0, .134), (-60, .133)]), ("m3-low", "m3", 3.054, [(-90, .156), (-45, .155), (5, .155), (-40, .132)]), ("r3-low", "r3", 3.0, [(-125, .155), (-75, .156), (-20, .155), (-70, .133)]), ("l2-low", "l2", 3.3, [(-90, .123), (-40, .122), (10, .123), (55, .122), (10, .102), (-45, .101)])):
        wet(p, "f", i, pipe, "zinc2", arc(PIPE[pipe][1], PIPE[pipe][2], bow), 2, end)
    lay(p, "f", "tee-neck", "bundle", "zinc", "x", quad(.272, .444, .588, .6885, (0, .002, .001, -.002)), 3.05, 3.21, paper=1)
    lay(p, "f", "tee-neck-touch", "bundle", "zinc2", "x", [(.38, .602), (.437, .598, K), (.438, .682, K), (.4, .655)], 3.05, 3.212, role="texture")
    lay(p, "p", "l3", "bundle", "zinc", "y", plank(0, 3.0, .358, .674, (0,), (.004, -.003), (-.004, .003)), .238, .396, paper=2)
    lay(p, "p", "r3", "bundle", "zinc", "y", plank(0, 3.0, -.274, .042, (-.003, .012, -.003), (0,), (.004, -.003)), .238, .396, paper=2)
    lay(p, "p", "l2", "bundle", "zinc", "y", plank(0, 3.0, .2325, .4835, (.003, -.003), (-.004, .003), (-.003, 0)), .4735, .599, paper=2)
    lay(p, "p", "r2", "bundle", "zinc", "y", plank(0, 3.0, -.0835, .1675, (.004, -.003, .014), (0,), (.003, .004)), .4735, .599, paper=2)
    lay(p, "p", "top", "bundle", "zinc", "y", plank(0, 3.0, .1195, .2805, (-.003, .003), (.004, -.002), (-.004, .003)), .6055, .686, paper=2)
    wet(p, "p", "l3-touch", "l3", "zinc2", [(.35, .495), (1.3, .488), (2.5, .495), (2.0, .55), (1.5, .585), (.9, .555)])
    wet(p, "p", "l3-pool", "l3", "zinc2", [(2.78, .49), (2.985, .49, K), (2.985, .66, K), (2.88, .58)])
    wet(p, "p", "l2-touch", "l2", "zinc2", [(1.7, .287), (2.985, .285, K), (2.985, .46), (2.82, .39), (2.4, .33)])
    wet(p, "p", "top-touch", "top", "zinc2", [(1.7, .13), (2.985, .13, K), (2.985, .22), (2.5, .185)])
    wet(p, "p", "r2-touch", "r2", "zinc2", [(.6, -.074), (2.3, -.072), (2.985, -.05, K), (2.985, .08), (2.6, .02), (1.8, .015), (1.2, -.02)])
    wet(p, "p", "r3-touch", "r3", "zinc2", [(.9, -.262), (1.3, -.25), (2.0, -.264), (2.985, -.263, K), (2.985, -.14), (2.6, -.19), (1.9, -.2), (1.32, -.17)])
    for i, (pipe, x, z) in enumerate((("l3", .5, .61), ("l2", 1.2, .43), ("r2", .42, .07), ("r3", 2.1, -.13))):
        wet(p, "p", f"bloom-{i}", pipe, "light", [(x - .13, z), (x - .02, z - .026), (x + .12, z - .012), (x + .16, z + .012), (x + .04, z + .026)], 2)
    wet(p, "p", "l2-tape", "l2", "tape", [(2.94, .3, K), (2.996, .3, K), (2.996, .478, K), (2.942, .476, K)], 3, role="body")
    winds(p, "p", "l3-seam", "l3", .25, [(.1, 1, .05), (.6, 1, .05), (1.4, 1, .05), (1.9, 1, .05), (2.4, 1, .05)], .13)
    winds(p, "p", "l2-seam", "l2", .25, [(.3, 1, -.45), (.55, 1, -.45), (1.5, 1, -.45), (2.0, 1, -.45), (2.5, 1, -.45)], .13)
    winds(p, "p", "top-seam", "top", .25, [(.15, 1, -.9), (.65, 1, -.9), (1.15, 1, -.9), (1.65, 1, -.9), (2.4, 1, -.9)], .13)
    winds(p, "p", "r2-seam", "r2", .25, [(.2, .55, -.9), (.7, .55, -.9), (1.2, .55, -.9), (1.7, .55, -.9), (2.2, .55, -.9)], .13)
    winds(p, "p", "r3-seam", "r3", .25, [(.05, .1, -.9), (.55, .1, -.9), (1.6, .1, -.9), (2.3, .1, -.9)], .13)
    lay(p, "p", "sleeve-a", "bundle", "zinc2", "y", quad(3.0, 3.054, .042, .358, (0, .002, 0, 0)), .238, .39, role="texture")
    lay(p, "p", "sleeve-b", "bundle", "zinc2", "y", quad(-.054, 0, .358, .674, (0, 0, 0, -.002)), .238, .39, role="texture")
    lay(p, "p", "tee", "bundle", "zinc", "y", quad(2.998, 3.3, .233, .483, (.002, .002, -.002, 0)), .4735, .5985, paper=1)
    lay(p, "p", "tee-touch", "bundle", "zinc2", "y", [(3.05, .243), (3.29, .243, K), (3.292, .4), (3.23, .3)], .4735, .5995, role="texture")
    lay(p, "p", "tee-bore", "bundle", "core", "y", ring(3.13, .358, [.054, .056, .053, .055, .054]), .5, .66, role="texture")
    lay(p, "p", "tee-mouth", "bundle", "zinc", "y", ring(3.13, .358, [.087, .085, .088, .086, .085, .087]), .6, .6885, holes=[ring(3.13, .358, [.055, .056, .054, .056, .055, .054])])
    lay(p, "p", "run", "run", "zinc", "y", [(3.0, -.5445, K), (3.003, -.46), (3.0, -.3835, K), (1.5, -.386), (-.173, -.3835), (-.23, -.408), (-.253, -.464), (-.23, -.52), (-.173, -.5445), (1.5, -.542)], .1605, .241, paper=2)
    wet(p, "p", "run-touch", "run", "zinc2", [(1.0, -.536), (2.985, -.536, K), (2.985, -.43), (2.6, -.475), (1.7, -.49)])
    wet(p, "p", "run-tape", "run", "tape2", [(2.925, -.542, K), (2.978, -.541, K), (2.976, -.387, K), (2.928, -.387, K)], 3)
    winds(p, "p", "run-seam", "run", .25, [(.15, 1, -.9), (.9, 1, -.9), (1.4, 1, -.9), (1.9, 1, -.9), (2.5, 1, -.9)], .13)
    lay(p, "p", "bend-bore", "run", "core", "y", ring(-.173, -.464, [.054, .056, .053, .055, .054]), .2, .36, role="texture")
    lay(p, "p", "bend-mouth", "run", "zinc", "y", ring(-.173, -.464, [.081, .08, .0805, .08, .081, .0795]), .3, .3735, holes=[ring(-.173, -.464, [.055, .056, .054, .056, .055, .054])])
    for i, x in enumerate((.6, 2.4)):
        lay(p, "p", f"clamp-{i}", "run", "zinc2", "y", quad(x - .016, x + .016, -.562, -.366, (0, .002, 0, 0)), .1605, .2585, role="texture")
        lay(p, "p", f"rod-{i}", "run", "rust", "y", ring(x, -.464, [.018, .019, .018, .019]), .25, .413, role="texture")
    p.s.ground(E_, "ground", YARD, [(-.4, 0), (1.2, .008), (3.4, 0), (3.7, -.02), (2.4, -.05), (.4, -.046)])
    p.s.ground(F_, "ground", YARD, [(-1.42, 0), (-.2, .008), (.95, 0), (1.25, -.02), (.3, -.05), (-.9, -.044)])
    p.s.ground(P_, "ground", YARD, [(3.08, -.68), (3.12, .05), (3.42, .18), (3.48, -.6), (3.38, -1.38), (2.2, -1.42), (1.2, -1.36), (2.4, -1.32), (3.24, -1.26)])
    tube(p, "l3", "l3", "zinc", .015, 28, [(0,), (3.0,)], sway=(0, .002, 0, -.001))
    tube(p, "m3", "m3", "zinc", .015, 28, [(0,), (3.0,)])
    tube(p, "r3", "r3", "zinc", .015, 28, [(0,), (1.0,), (1.15, (155, 28, .022)), (1.32, (155, 28, .04)), (1.48, (155, 28, .022)), (1.64,), (3.0,)])
    tube(p, "l2", "l2", "zinc", .014, 24, [(0,), (3.0,)], sway=(0, .001, 0))
    tube(p, "r2", "r2", "zinc", .014, 24, [(0,), (2.66,), (2.85, (130, 33, .02)), (3.0, (130, 33, .04))])
    tube(p, "top", "top", "zinc", .013, 20, [(0,), (3.0,)])
    tube(p, "run", "run", "zinc", .013, 20, [(0,), (3.0,)])
    threads(p, "l3-threads", "l3", .25, .012, .007, [(x, -40, 82) for x in (.1, .6, 1.4, 1.9, 2.4)])
    threads(p, "r3-threads", "r3", .25, .012, .007, [(x, 96, 215) for x in (.12, .38, 1.62, 1.88, 2.3)])
    threads(p, "l2-threads", "l2", .25, .012, .007, [(x, 12, 118) for x in (.3, .55, 1.5, 2.0, 2.5)])
    threads(p, "r2-threads", "r2", .25, .012, .007, [(x, 58, 190) for x in (.2, .7, 1.2, 1.7, 2.2)])
    threads(p, "top-threads", "top", .25, .012, .007, [(x, 5, 175) for x in (.15, .65, 1.15, 1.65, 2.4)])
    threads(p, "run-threads", "run", .25, .012, .007, [(x, -30, 215) for x in (.15, .9, 1.4, 1.9, 2.5)])
    glove(p, "r3-shade", "r3", "zinc2", [(.6, 208, 214), (1.3, 192, 232), (2.1, 186, 240), (2.94, 164, 244)], .011)
    glove(p, "r3-hollow", "r3", "zinc2", [(1.15, 160, 167, .022), (1.32, 164, 196, .04), (1.48, 160, 184, .022), (1.56, 156, 163, .011)], .01, cells=8, hollow=(155, 28))
    glove(p, "l3-shade", "l3", "zinc2", [(1.0, -30, -24), (1.9, -42, 0), (2.94, -50, 26)], .011)
    glove(p, "l2-shade", "l2", "zinc2", [(.8, 6, 12), (1.8, -4, 26), (2.9, -4, 44)], .01)
    glove(p, "r2-shade", "r2", "zinc2", [(.9, 168, 174), (1.8, 158, 187), (2.6, 158, 187)], .01)
    glove(p, "r2-knock", "r2", "zinc2", [(2.85, 134, 142, .02), (2.99, 118, 160, .0395)], .009, cells=8, hollow=(130, 33))
    glove(p, "top-shade", "top", "zinc2", [(1.6, 160, 168), (2.3, 146, 190), (2.94, 134, 192)], .009)
    glove(p, "run-shade", "run", "zinc2", [(.9, 214, 222), (1.8, 192, 244), (2.9, 176, 252)], .009)
    for i, (pipe, rows) in enumerate((("r3", [(1.98, 156, 163), (2.06, 140, 164), (2.18, 146, 160)]), ("r2", [(.3, 114, 122), (.4, 98, 130), (.54, 108, 124)]), ("l2", [(1.08, 56, 66), (1.18, 44, 74), (1.34, 54, 68)]), ("l3", [(.38, 40, 48), (.48, 26, 56), (.64, 36, 50)]))):
        glove(p, f"bloom-{i}", pipe, "light", rows, .009, cells=5)
    glove(p, "r3-tape", "r3", "tape", [(.03, 107, 253), (.1, 102, 257)], .012, cells=14, role="body")
    glove(p, "run-tape", "run", "tape2", [(2.927, -28, 208), (2.978, -31, 211)], .009, cells=16)
    glove(p, "l2-tape", "l2", "tape", [(2.942, -28, 119), (2.996, -30, 122)], .009, cells=12, role="body")
    tube(p, "sleeve-a", "m3", "zinc2", .015, 28, [(2.97,), (3.054,)], r=.157, role="texture")
    tube(p, "sleeve-b", "l3", "zinc2", .015, 28, [(-.054,), (.03,)], r=.157, role="texture")
    tube(p, "tee", "l2", "zinc", .015, 24, [(2.98,), (3.3,)], r=.1265)
    tube(p, "tee-bead", "l2", "zinc2", .012, 24, [(3.0,), (3.022,)], r=.132, role="texture")
    glove(p, "tee-shade", "l2", "zinc2", [(3.05, -30, -20), (3.28, -44, 18)], .009, r=.1265)
    pipe_along(p, "tee-neck", "bundle", "zinc", 20, [(3.13, .567, .358, 90, .085), (3.13, .6885, .358, 90, .085)], .016)
    way = [(.02, .1605, 180), (-.03, .1615, 175), (-.093, .182, 150), (-.146, .23, 124), (-.173, .3205, 90), (-.173, .3735, 90)]
    pipe_along(p, "bend", "run", "zinc", 20, [(x, y, -.464, a, .08) for x, y, a in way], .014)
    pipe_along(p, "bend-shade", "run", "zinc2", 10, [(-.04, .1, -.464, 172, .02), (-.15, .148, -.466, 138, .045), (-.226, .27, -.464, 102, .02)], role="texture")
    tube(p, "bend-bead", "run", "zinc2", .012, 20, [(-.012,), (.012,)], r=.087, role="texture")
    for i, x in enumerate((.6, 2.4)):
        tube(p, f"clamp-{i}", "run", "zinc2", .02, 20, [(x - .016,), (x + .016,)], r=.098, role="texture")
        p.add(stroke(f"rod-{i}", "run", ZN, "neutral-tint", p.local("run", (x, .25, -.464)), p.local("run", (x, .36, -.464)), .012, .012, role="texture", tone=.6), stroke(f"rod-cut-{i}", "run", ZN, "burnt-sienna", p.local("run", (x, .355, -.464)), p.local("run", (x, .399, -.464)), .014, .014, role="texture", tone=.65))


def s200(p):
    for bone, x, sway in (("bearer-a", .5, .005), ("bearer-b", 2.5, -.005)):
        lay(p, "e", bone, bone, "warm", "z", quad(x - .045, x + .045, 0, .08), -.675, .775, role="texture")
        lay(p, "f", bone, bone, "warm", "x", [(-.675, 0, K), (.05, sway), (.775, 0, K), (.773, .08, K), (.728, .14, K), (.6, .082), (.05, .08), (-.15, .084), (-.32, .14, K), (-.42, .09), (-.59, .13, K), (-.673, .08, K)], x - .045, x + .045, model=True, paper=1 if sway < 0 else 0)
        lay(p, "p", bone, bone, "warm", "y", quad(x - .045, x + .045, -.675, .775, (0, sway, 0, -sway)), 0, .08)
    lay(p, "f", "bearer-touch", "bearer-b", "warm2", "x", [(.3, .014), (.766, .012, K), (.768, .07, K), (.55, .052)], 2.54, 2.565, role="texture", model=True)
    for bone, outer, inner, y0, y1, ink, sheets in (("frame-a", plank(.62, 3.213, -1.28, -.76, (.007,), (-.006,), (.005, -.005)), plank(.71, 3.123, -1.19, -.85, (-.006,), (.007,)), 0, .04, "warm", 0), ("frame-b", plank(-.253, 2.34, -1.28, -.76, (-.006,), (.007,), (.005, 0)), plank(-.163, 2.25, -1.19, -.85, (.007,), (-.006,)), .04, .08, "grey", 2)):
        lay(p, "p", bone, bone, ink, "y", outer, y0, y1, holes=[inner], model=True, paper=sheets)
        lay(p, "ef", bone, bone, ink, "y", outer, y0, y1, holes=[inner], paper=1)
    lay(p, "ep", "a-touch", "frame-a", "warm2", "y", [(2.5, -1.262), (3.195, -1.264, K), (3.198, -.88), (3.14, -1.14), (2.95, -1.215)], .035, .06, role="texture", model=True)
    lay(p, "efp", "b-touch", "frame-b", "grey2", "y", [(1.1, -1.262), (2.32, -1.264, K), (2.323, -.9), (2.27, -1.12), (2.0, -1.215)], .075, .1, role="texture", model=True)
    lay(p, "e", "portal", "truck", "red", "z", [(1.165, 0, K), (1.235, 0, K), (1.24, .5), (1.238, .925, K), (1.5, .93), (1.762, .925, K), (1.76, .4), (1.765, 0, K), (1.835, 0, K), (1.83, .5), (1.835, 1.0, K), (1.5, .995), (1.165, 1.0, K), (1.172, .5)], .795, .865, model=True)
    lay(p, "e", "portal-touch", "truck", "red2", "z", [(1.79, .06), (1.826, .05, K), (1.826, .985, K), (1.6, .982), (1.74, .945), (1.795, .8)], .77, .797, role="texture", model=True)
    lay(p, "f", "mast", "truck", "red", "x", quad(.795, .865, 0, 1.0, (0, -.005, 0, .005)), 1.765, 1.835, paper=1)
    lay(p, "f", "mast-touch", "truck", "red2", "x", [(.82, .03, K), (.856, .03, K), (.857, .7, K), (.838, .45)], 1.826, 1.85, role="texture", model=True)
    lay(p, "p", "mast-top", "truck", "red", "y", quad(1.165, 1.835, .795, .865, (.005, 0, -.005, 0)), .93, 1.0, paper=1)
    lay(p, "efp", "winch", "truck", "tyre", "x", ring(.91, .94, [.06, .056, .06, .058, .06]), 1.41, 1.59, role="texture", model=True)
    for i, x in enumerate((1.11, 1.83)):
        lay(p, "ef", f"wheel-{i}", "truck", "tyre", "x", ring(.83, .077, [.077, .075, .078, .076, .077]), x, x + .06, role="texture", model=True)
        x = (1.16, 1.76)[i]
        lay(p, "efp", f"leg-{i}", "truck", "red", "y", quad(x, x + .08, -.24, .8, (0, .005, 0, -.005)), 0, .03, role="texture", model=True)
        lay(p, "efp", f"tine-{i}", "fork", "red", "y", quad(x - .01, x + .09, -.24, .76, (-.004, .004, 0, -.004)), .034, .08, model=True, paper=1)
    lay(p, "e", "plate", "fork", "red", "z", quad(1.14, 1.86, .034, .23, (.005, -.004, -.005, .004)), .74, .795, model=True, paper=1)
    lay(p, "fp", "plate", "fork", "red", "y", quad(1.14, 1.86, .74, .795), .034, .23, paper=1)
    lay(p, "e", "plate-touch", "fork", "red2", "z", [(1.5, .05), (1.845, .048, K), (1.848, .17), (1.7, .1)], .72, .742, role="texture", model=True)
    lay(p, "f", "strap", "bundle", "strap", "x", belt(.032, (0, .003, 0, -.002, .002)), 2.075, 2.125, role="texture", holes=[belt(-.006)], model=True)
    carve(p, "strap-near", "bundle", "strap", "x", belt(.032, (.002, 0, .002, 0, 0)), .875, .925, "texture", [belt(-.006)])
    for i, (x, bow) in enumerate(((.9, .008), (2.1, -.007))):
        lay(p, "e", f"strap-{i}", "bundle", "strap", "z", quad(x - .024, x + .024, .05, .712, (0, bow, 0, bow)), -.304, .5, role="texture")
        lay(p, "p", f"strap-{i}", "bundle", "strap", "y", quad(x - .024, x + .024, -.304, .704, (0, -bow, 0, -bow)), .3, .712, role="texture")
    lay(p, "e", "low", "bundle", "zinc", "z", plank(0, 3.0, .08, .396, (.006, -.005), (-.012, .004), (-.006, .005)), -.274, .04, paper=2)
    lay(p, "e", "high", "bundle", "zinc", "z", [(0, .35, K), (1.5, .35), (3.0, .35, K), (3.3, .348, K), (3.303, .47), (3.3, .599, K), (3.216, .604, K), (3.216, .6885, K), (3.044, .6885, K), (3.044, .604, K), (3.0, .604, K), (3.0, .686, K), (1.5, .679), (0, .686, K), (.006, .52)], -.0835, .48, paper=2)
    lay(p, "e", "low-touch", "bundle", "zinc2", "z", [(.9, .11), (2.98, .11, K), (2.98, .36), (2.6, .32), (1.8, .29), (1.3, .335), (1.1, .25)], -.276, 0, role="texture")
    lay(p, "e", "high-touch", "bundle", "zinc2", "z", [(1.4, .38), (3.28, .37, K), (3.27, .56), (3.0, .57), (2.7, .5), (2.0, .45)], -.0855, .2, role="texture")
    lay(p, "e", "bloom", "bundle", "light", "z", [(.3, .5), (.48, .455), (.68, .48), (.8, .47), (.7, .54), (.48, .53)], -.0865, .2, role="texture")
    lines(p, "e", "crown", "bundle", "z", [[(.08, .592), (.8, .586), (1.55, .592)]], -.087, .2, .1)
    lay(p, "e", "sleeve-b", "bundle", "zinc2", "z", quad(-.054, .02, .08, .396), .358, .674, role="texture")
    lay(p, "e", "run", "run", "zinc", "z", [(-.05, .084), (1.5, .078), (3.0, .08, K), (3.0, .241, K), (1.4, .246), (.0, .243), (-.075, .28), (-.09, .3735, K), (-.255, .3735, K), (-.235, .22), (-.16, .12)], -.5445, -.3835, paper=2)
    lay(p, "e", "run-touch", "run", "zinc2", "z", [(1.1, .1), (2.98, .1, K), (2.98, .21), (2.5, .165), (1.8, .145)], -.547, -.4, role="texture")
    lay(p, "e", "bend-touch", "run", "zinc2", "z", [(-.03, .105), (-.15, .15), (-.225, .25), (-.13, .22)], -.547, -.4, role="texture")
    for i, x in enumerate((.6, 2.4)):
        lay(p, "e", f"hanger-{i}", "run", "zinc2", "z", quad(x - .024, x + .024, .06, .413, (0, .004, 0, -.004)), -.566, -.36, role="texture")
        lay(p, "p", f"hanger-{i}", "run", "zinc2", "y", quad(x - .024, x + .024, -.566, -.362), .16, .413, role="texture")
    lay(p, "f", "tower", "run", "zinc2", "x", quad(-.544, -.384, .16, .3735, (0, .003, .003, -.003)), -.25, -.1, role="texture")
    lay(p, "f", "hanger", "run", "zinc2", "x", [(-.566, .16), (-.55, .215), (-.5, .252), (-.488, .26, K), (-.488, .413, K), (-.44, .413, K), (-.44, .26, K), (-.42, .25), (-.38, .215), (-.362, .16), (-.38, .1), (-.42, .068), (-.464, .06), (-.51, .068), (-.55, .1)], 2.376, 2.424, role="texture")
    for i, pipe, radii, hole, end in (("run", "run", [.081, .079, .082, .08, .081], [.043, .045, .042, .044, .043], 3.0), ("l3", "l3", [.158, .16, .156, .159, .157, .158], [.115, .117, .113, .116, .115, .114], 3.0), ("r3", "r3", [.158, .157, .154, .152, .159, .157, .158], [.115, .114, .11, .108, .116, .115, .113], 3.0),
                                      ("r2", "r2", [.126, .127, .104, .116, .126, .125, .126], [.084, .085, .062, .074, .085, .084, .083], 3.0), ("top", "top", [.0805, .082, .08, .081, .0805], [.044, .045, .043, .045, .044], 3.0), ("m3", "m3", [.158, .157, .16, .158, .156, .158], [.114, .116, .113, .115, .114, .115], 3.054), ("l2", "l2", [.1255, .127, .125, .126, .124, .1255], [.083, .084, .082, .084, .083, .082], 3.3)):
        bone, z, y, _ = PIPE[pipe]
        lay(p, "f", i, bone, "zinc", "x", ring(z, y, radii), end - .1, end, holes=[ring(z, y, hole)], paper=1 if i in ("run", "l2") else 0)
    for i, pipe, end, bow in (("l3-low", "l3", 3.0, [(-110, .15), (-60, .152), (-10, .151), (45, .15), (0, .122), (-60, .121)]), ("m3-low", "m3", 3.054, [(-85, .151), (-40, .152), (5, .15), (-40, .12)]), ("l2-low", "l2", 3.3, [(-85, .12), (-35, .12), (30, .12), (0, .091), (-45, .09)]), ("run-low", "run", 3.0, [(-100, .076), (-40, .076), (15, .076), (-20, .05), (-60, .05)])):
        wet(p, "f", i, pipe, "zinc2", arc(PIPE[pipe][1], PIPE[pipe][2], bow), 2, end)
    lay(p, "f", "neck", "bundle", "zinc", "x", quad(.272, .444, .59, .6885, (0, .003, 0, -.003)), 3.05, 3.21, paper=1)
    lay(p, "p", "low", "bundle", "zinc", "y", [(0, -.274, K), (.9, -.277), (1.32, -.262), (1.7, -.276), (3.0, -.274, K), (3.0, .042, K), (3.054, .042, K), (3.054, .358, K), (3.0, .358, K), (3.0, .674, K), (1.4, .668), (-.054, .674, K), (-.054, .358, K), (0, .358, K), (.005, .1)], .238, .396, paper=2)
    lay(p, "p", "high", "bundle", "zinc", "y", [(0, -.0835, K), (1.5, -.079), (2.7, -.083), (3.0, -.066, K), (3.0, .233, K), (3.3, .233, K), (3.303, .36), (3.3, .483, K), (1.5, .478), (0, .4835, K), (-.004, .2)], .4735, .599, paper=2)
    lay(p, "p", "top", "bundle", "zinc", "y", plank(0, 3.0, .1195, .2805, (.005, -.004), (-.005, .005), (-.005, .004)), .6055, .686, paper=1)
    lay(p, "p", "low-touch", "bundle", "zinc2", "y", [(.9, -.255), (1.3, -.24), (2.98, -.255, K), (2.98, -.12), (2.4, -.17), (1.5, -.16)], .24, .398, role="texture")
    lay(p, "p", "far-touch", "bundle", "zinc2", "y", [(1.1, .505), (2.2, .5), (2.75, .51), (2.3, .575), (1.7, .6)], .24, .398, role="texture")
    lay(p, "p", "high-touch", "bundle", "zinc2", "y", [(1.3, -.05), (2.96, -.035, K), (2.96, .1), (2.4, .05), (1.8, .03)], .48, .601, role="texture")
    lay(p, "p", "bloom", "bundle", "light", "y", [(.4, .38), (.55, .335), (.75, .35), (.82, .39), (.66, .43), (.5, .42)], .48, .601, role="texture")
    lay(p, "p", "tee-bore", "bundle", "core", "y", ring(3.13, .358, [.06, .064, .058, .062, .06]), .6, .6885, role="texture")
    lay(p, "p", "run", "run", "zinc", "y", [(3.0, -.5445, K), (3.0, -.3835, K), (1.4, -.388), (-.173, -.3835), (-.253, -.464), (-.173, -.5445), (1.4, -.54)], .1605, .241, paper=2)
    lay(p, "p", "run-touch", "run", "zinc2", "y", [(1.3, -.53), (2.98, -.53, K), (2.98, -.42), (2.3, -.475)], .17, .243, role="texture")
    lay(p, "p", "bend-bore", "run", "core", "y", ring(-.173, -.464, [.054, .057, .052, .056, .054]), .3, .3735, role="texture")
    p.s.ground(E_, "ground", YARD, [(-.45, 0), (1.5, .014), (3.5, 0), (3.85, -.045), (2.0, -.1), (.1, -.09)])
    p.s.ground(F_, "ground", YARD, [(-1.45, 0), (0, .014), (1.0, 0), (1.35, -.045), (.1, -.1), (-1.1, -.085)])
    p.s.ground(P_, "ground", YARD, [(3.1, -.7), (3.15, .1), (3.45, .15), (3.6, -.6), (3.45, -1.45), (1.6, -1.5), (.8, -1.38), (3.24, -1.3)])
    tube(p, "l3", "l3", "zinc", .026, 22, [(0,), (3.0,)], sway=(0, .002, 0))
    tube(p, "m3", "m3", "zinc", .026, 22, [(0,), (3.0,)])
    tube(p, "r3", "r3", "zinc", .026, 22, [(0,), (.95,), (1.32, (155, 32, .034)), (1.7,), (3.0,)])
    tube(p, "l2", "l2", "zinc", .024, 20, [(0,), (3.0,)])
    tube(p, "r2", "r2", "zinc", .024, 20, [(0,), (2.55,), (3.0, (130, 34, .036))])
    tube(p, "top", "top", "zinc", .022, 18, [(0,), (3.0,)])
    tube(p, "run", "run", "zinc", .022, 18, [(0,), (3.0,)])
    glove(p, "r3-shade", "r3", "zinc2", [(.9, 200, 212), (1.8, 184, 238), (2.9, 160, 242)], .02)
    glove(p, "l3-shade", "l3", "zinc2", [(1.2, -34, -20), (2.9, -48, 32)], .02)
    glove(p, "l2-shade", "l2", "zinc2", [(1.2, 4, 14), (2.7, -2, 46)], .018)
    glove(p, "r2-shade", "r2", "zinc2", [(1.2, 160, 170), (2.5, 142, 186)], .018)
    glove(p, "top-shade", "top", "zinc2", [(1.6, 152, 164), (2.9, 122, 184)], .014)
    glove(p, "run-shade", "run", "zinc2", [(1.1, 206, 220), (2.9, 162, 248)], .014)
    for i, (pipe, rows) in enumerate((("r2", [(.32, 108, 120), (.52, 94, 134), (.78, 106, 122)]), ("l2", [(.4, 56, 68), (.58, 42, 78), (.8, 54, 68)]))): glove(p, f"bloom-{i}", pipe, "light", rows, .015, cells=5)
    tube(p, "sleeve-a", "m3", "zinc2", .026, 22, [(2.95,), (3.054,)], r=.156, role="texture")
    tube(p, "sleeve-b", "l3", "zinc2", .026, 22, [(-.054,), (.04,)], r=.156, role="texture")
    tube(p, "tee", "l2", "zinc", .024, 20, [(2.97,), (3.3,)], r=.127)
    glove(p, "tee-shade", "l2", "zinc2", [(3.05, -34, -14), (3.27, -46, 24)], .015, r=.127)
    pipe_along(p, "tee-neck", "bundle", "zinc", 16, [(3.13, .565, .358, 90, .086), (3.13, .6885, .358, 90, .086)], .024)
    pipe_along(p, "bend", "run", "zinc", 16, [(x, y, -.464, a, .081) for x, y, a in ((.03, .1605, 180), (-.03, .162, 172), (-.105, .19, 142), (-.16, .26, 110), (-.173, .3735, 90))], .022)
    pipe_along(p, "bend-shade", "run", "zinc2", 8, [(-.05, .112, -.464, 165, .024), (-.15, .16, -.466, 136, .05), (-.218, .27, -.464, 105, .026)], role="texture")
    for i, x in enumerate((.6, 2.4)):
        tube(p, f"clamp-{i}", "run", "zinc2", .024, 18, [(x - .024,), (x + .024,)], r=.101, role="texture")
        p.add(stroke(f"rod-{i}", "run", ZN, "neutral-tint", p.local("run", (x, .26, -.464)), p.local("run", (x, .39, -.464)), .023, .023, role="texture", tone=.6))


def s500(p):
    for bone, x in (("bearer-a", .5), ("bearer-b", 2.5)):
        lay(p, "e", bone, bone, "warm2", "z", quad(x - .075, x + .075, 0, .1), -.675, .775, role="texture")
        lay(p, "f", bone, bone, "warm2", "x", quad(-.675, .775, 0, .1, (0, 0, .01, 0)), x - .075, x + .075, role="texture", model=True)
        lay(p, "p", bone, bone, "warm2", "y", quad(x - .075, x + .075, -.675, .775), 0, .1, role="texture")
    lay(p, "p", "frame-a", "frame-a", "warm", "y", plank(.62, 3.213, -1.28, -.76, (.012,), (-.01,)), 0, .06, role="texture", holes=[quad(.77, 3.06, -1.13, -.91, (-.012, 0, .01, 0))], model=True)
    lay(p, "ef", "frame-a", "frame-a", "warm", "y", quad(.62, 3.213, -1.28, -.76), 0, .06, role="texture", holes=[quad(.77, 3.06, -1.13, -.91)])
    lay(p, "p", "frame-b", "frame-b", "grey", "y", plank(-.253, 2.34, -1.28, -.76, (-.01,), (.012,)), .06, .12, role="texture", holes=[quad(-.1, 2.19, -1.13, -.91, (.01, 0, -.012, 0))], model=True, paper=2)
    lay(p, "ef", "frame-b", "frame-b", "grey", "y", quad(-.253, 2.34, -1.28, -.76), .06, .12, role="texture", holes=[quad(-.1, 2.19, -1.13, -.91)])
    lay(p, "efp", "frame-drop", "frame-b", "grey2", "y", [(1.3, -1.25), (2.3, -1.25, K), (2.31, -.88), (2.22, -1.08), (1.9, -1.16)], .11, .15, role="texture", model=True)
    lay(p, "e", "portal", "truck", "red2", "z", [(1.14, 0, K), (1.25, 0, K), (1.26, .88, K), (1.5, .885), (1.74, .88, K), (1.75, 0, K), (1.86, 0, K), (1.85, .5), (1.86, 1.0, K), (1.5, .99), (1.14, 1.0, K), (1.15, .5)], .79, .9, role="texture", model=True)
    lay(p, "f", "mast", "truck", "red2", "x", quad(.79, .9, 0, 1.0, (0, .01, 0, -.01)), 1.75, 1.86, role="texture")
    lay(p, "p", "mast", "truck", "red2", "y", quad(1.14, 1.86, .79, .9, (.01, 0, -.01, 0)), .88, 1.0, role="texture")
    lay(p, "efp", "winch", "truck", "tyre", "x", ring(.9, .92, [.075, .07, .076, .07, .074]), 1.4, 1.6, role="texture", model=True)
    lay(p, "efp", "fork", "fork", "red", "y", [(1.12, -.24, K), (1.28, -.24, K), (1.285, .3), (1.28, .62, K), (1.5, .625), (1.72, .62, K), (1.715, .3), (1.72, -.24, K), (1.88, -.24, K), (1.88, .78, K), (1.12, .78, K)], .01, .08, role="texture", model=True)
    lay(p, "e", "block", "bundle", "zinc", "z", [(0, .08, K), (1.5, .09), (3.0, .08, K), (3.0, .35, K), (3.3, .35, K), (3.305, .5), (3.29, .686, K), (1.6, .676), (0, .686, K), (.01, .4)], -.274, .674, paper=2)
    lay(p, "e", "block-drop", "bundle", "zinc2", "z", [(1.3, .13), (2.96, .12, K), (3.0, .38, K), (3.26, .4), (3.2, .6), (2.8, .46), (2.1, .33)], -.3, .3, role="texture")
    pyramid = [(-.116, .08, K), (.516, .08, K), (.635, .135), (.674, .25), (.62, .36), (.46, .565), (.27, .67), (.2, .686), (.12, .665), (-.05, .57), (-.22, .355), (-.274, .24), (-.235, .135)]
    lay(p, "f", "block", "bundle", "zinc", "x", pyramid, 0, 3.0, model=True, paper=2)
    lay(p, "f", "block-drop", "bundle", "zinc2", "x", [(.1, .12), (.5, .115), (.63, .2), (.6, .34), (.47, .5), (.4, .34), (.25, .22)], 2.98, 3.03, role="texture", model=True)
    lay(p, "p", "block", "bundle", "zinc", "y", [(0, -.274, K), (1.5, -.262), (3.0, -.274, K), (3.0, .2, K), (3.3, .2, K), (3.305, .36), (3.3, .5, K), (3.0, .5, K), (3.0, .674, K), (1.5, .664), (0, .674, K), (-.012, .2)], .1, .686, paper=2)
    lay(p, "p", "block-drop", "bundle", "zinc2", "y", [(1.2, -.23), (2.96, -.24, K), (2.97, .15), (2.6, -.02), (1.9, -.08)], .3, .70, role="texture")
    lay(p, "f", "stub", "bundle", "cool", "x", ring(.358, .5, [.15, .148, .152, .149, .15]), 2.9, 3.28, role="texture")
    lay(p, "e", "run", "run", "zinc", "z", [(-.03, .085), (1.5, .075), (3.0, .08, K), (3.0, .241, K), (1.4, .25), (.0, .245), (-.085, .3), (-.09, .3735, K), (-.255, .3735, K), (-.23, .2)], -.5445, -.3835, role="texture", paper=2)
    lay(p, "e", "run-drop", "run", "zinc2", "z", [(1.0, .11), (2.97, .1, K), (2.97, .21), (2.2, .165)], -.56, -.4, role="texture")
    lay(p, "p", "run", "run", "zinc", "y", [(3.0, -.5445, K), (3.0, -.3835, K), (1.4, -.376), (-.17, -.385), (-.253, -.464), (-.17, -.543), (1.4, -.55)], .1605, .241, role="texture", paper=2)
    lay(p, "p", "run-drop", "run", "zinc2", "y", [(1.3, -.525), (2.97, -.53, K), (2.97, -.42), (2.3, -.46)], .17, .26, role="texture")
    lay(p, "f", "run-drop", "run", "zinc2", "x", [(-.46, .1), (-.4, .11), (-.392, .3), (-.43, .24)], 2.9, 3.03, role="texture")
    lay(p, "f", "run", "run", "zinc", "x", [(-.5445, .16), (-.51, .095), (-.464, .08), (-.41, .095), (-.3835, .16), (-.385, .3735, K), (-.543, .3735, K)], -.25, 3.0, role="texture")
    for i, x in enumerate((.6, 2.4)):
        lay(p, "e", f"hanger-{i}", "run", "zinc2", "z", quad(x - .045, x + .045, .2, .413), -.51, -.42, role="texture")
        carve(p, f"hanger-{i}", "run", "zinc2", "x", quad(-.51, -.418, .2, .413), x - .045, x + .045, "texture")
    lay(p, "f", "hanger", "run", "zinc2", "x", quad(-.51, -.418, .35, .413), 2.355, 2.445, role="texture")
    p.s.ground(E_, "ground", YARD, [(-.6, 0), (3.6, .02), (4.1, -.09), (1.6, -.2), (-.2, -.17)])
    p.s.ground(F_, "ground", YARD, [(-1.6, 0), (1.1, .02), (1.6, -.09), (0, -.2), (-1.3, -.17)])
    p.s.ground(P_, "ground", YARD, [(3.25, .1), (3.6, 0), (3.75, -.9), (3.45, -1.5), (1.4, -1.52), (3.25, -1.32)])
    pipe_along(p, "stub", "bundle", "cool", 14, [(2.9, .5, .35, 0, .149), (3.3, .5, .35, 0, .149)], role="texture")
    pipe_along(p, "neck", "bundle", "zinc", 10, [(3.17, .55, .35, 90, .11), (3.17, .686, .35, 90, .11)])
    pipe_along(p, "run", "run", "zinc", 12, [(3.0, .1605, -.464, 180, .0805), (1.5, .1625, -.464, 180, .0805), (-.03, .163, -.464, 172, .081), (-.13, .215, -.464, 135, .083), (-.173, .3735, -.464, 90, .0805)])
    glove(p, "run-drop", "run", "zinc2", [(1.2, 170, 216), (2.95, 120, 250)], .03)
    shell(p, "block-lee", "bundle", "zinc2", [[(x, y, z) for z, y in outline] for x, outline in ((1.2, [(-.27, .17), (-.262, .2), (-.24, .19), (-.24, .165)]), (2.2, [(-.305, .15), (-.29, .33), (-.23, .32), (-.23, .15)]), (2.95, [(-.305, .14), (-.17, .47), (-.13, .43), (-.23, .14)]))], role="texture")
    shell(p, "block-left", "bundle", "zinc2", [[(x, y, z) for z, y in outline] for x, outline in ((1.7, [(.69, .2), (.675, .3), (.62, .28), (.63, .2)]), (2.95, [(.705, .16), (.58, .48), (.52, .44), (.62, .16)]))], role="texture")


SHEETS = [
    (50, s50,
     [("Six rings stacked 3-2-1 with a cool crescent in every bore, the lock seam winding along the tubes in loose pencil strokes that lift in the light, a dent pooled dark in the lowest flank, a knocked-in rim, torn tape and white rust as bare paper.", "Sechs Ringe 3-2-1 gestapelt mit kühler Sichel in jeder Öffnung, der Falz als lose Bleistiftstriche, die im Licht absetzen, eine Beule als dunkle Lache in der untersten Flanke, ein eingeschlagener Rand, abgerissenes Klebeband und Weißrost als blankes Papier."),
      ("Duct walls painted 14 to 20 mm, clamp rings 16 mm, rods 16 mm, strap 15 mm wide; dent and knocked-in end about twice as deep as real.", "Rohrwände 14 bis 20 mm breit gemalt, Schellen 16 mm, Stangen 16 mm, Band 15 mm breit; Beule und eingeschlagenes Ende etwa doppelt so tief wie wirklich."),
      ("About half of the seam turns are drawn, in groups; the ducts hidden behind others show only in front.", "Etwa die Hälfte der Falzwindungen ist gezeichnet, in Gruppen; verdeckte Rohre erscheinen nur in der Vorderansicht."),
      ("Rope and crank of the winch, buckles of the straps, screws of the frames.", "Seil und Kurbel der Winde, Verschlüsse der Bänder, Schrauben der Rahmen.")],
     [("Open tubes with a real wall, seams as thin graphite threads, neutral second touches that hug the lower flanks, white-rust skins on the crowns.", "Offene Rohre mit echter Wand, Falze als dünne Grafitfäden, neutrale zweite Tupfer an den unteren Flanken, Weißrosthäute auf den Scheiteln."),
      ("Walls 9 mm, touches 5 to 6 mm proud, threads 6 mm wide and 4 mm proud.", "Wände 9 mm, Tupfer 5 bis 6 mm vorstehend, Fäden 6 mm breit und 4 mm hoch."),
      ("The seams of one duct are one body; the dents are smooth hollows.", "Die Falze eines Rohrs sind ein Körper; die Beulen sind weiche Mulden."),
      ("Ground wash, pencil creases, grain, rope and crank.", "Bodenlavierung, Bleistiftknicke, Maserung, Seil und Kurbel.")]),
    (100, s100,
     [("The strapped rings and the stepped bands stay, each with one neutral touch that swells toward the lower right; every second seam turn, few of them drawn.", "Die umreiften Ringe und die gestuften Bänder bleiben, je mit einem Neutraltupfer, der nach unten rechts anschwillt; jede zweite Falzwindung, nur wenige gezeichnet."),
      ("Duct walls painted 26 to 30 mm, strap 26 mm, clamp rings 32 mm, rods 24 mm.", "Rohrwände 26 bis 30 mm gemalt, Band 26 mm, Schellen 32 mm, Stangen 24 mm."),
      ("Run and bend are one wash, tee and branch one, each hanger frame one contour with its opening.", "Strang und Bogen sind eine Lavierung, T-Stück und Abzweig eine, jeder Hängerahmen eine Kontur mit Öffnung."),
      ("Beads, lugs, wood grain, half of the blooms.", "Sicken, Laschen, Holzmaserung, die Hälfte der Blüten.")],
     [("Open tubes with thicker walls, a few broad seam threads, one shade per flank, dent and knocked-in end as hollows.", "Offene Rohre mit dickeren Wänden, wenige breite Falzfäden, ein Schatten je Flanke, Beule und eingeschlagenes Ende als Mulden."),
      ("Walls 13 to 15 mm, shades 9 to 11 mm proud, threads 12 mm wide.", "Wände 13 bis 15 mm, Schatten 9 bis 11 mm vorstehend, Fäden 12 mm breit."),
      ("Three wedges per bearer, one bead on the tee and one on the bend.", "Drei Keile je Unterleger, eine Sicke am T-Stück und eine am Bogen."),
      ("Ground wash, lugs, pencil creases.", "Bodenlavierung, Laschen, Bleistiftknicke.")]),
    (200, s200,
     [("Two pale bands under each other with a loose dark touch, six thick rings in a dark strap, one white-rust light, the red portal behind.", "Zwei helle Bänder untereinander mit losem dunklen Tupfer, sechs dicke Ringe in dunklem Band, ein Weißrostlicht, das rote Portal dahinter."),
      ("Rings painted 40 to 44 mm wide, strap 48 mm, hangers 48 mm, planks 90 mm.", "Ringe 40 bis 44 mm breit gemalt, Band 48 mm, Schellen und Stangen 48 mm, Bretter 90 mm."),
      ("Upper ducts and tee are one wash from the side, the lower row one wash from above; a single pencil line stands for the crown.", "Obere Rohre und T-Stück sind von der Seite eine Lavierung, die untere Reihe von oben eine; eine Bleistiftlinie steht für den Scheitel."),
      ("Seams, tape, crease lines, grain.", "Falze, Klebeband, Knicklinien, Maserung.")],
     [("Six open tubes with thick walls, one shade per visible flank, strap, tee, bend and hangers as single bodies.", "Sechs offene Rohre mit dicken Wänden, ein Schatten je sichtbarer Flanke, Band, T-Stück, Bogen und Schellen als einzelne Körper."),
      ("Walls 22 to 26 mm, shades 14 to 20 mm proud.", "Wände 22 bis 26 mm, Schatten 14 bis 20 mm vorstehend."),
      ("The wedges are part of the bearer; the dent is one shallow hollow.", "Die Keile gehören zum Unterleger; die Beule ist eine flache Mulde."),
      ("Ground wash, seams, tape, beads.", "Bodenlavierung, Falze, Klebeband, Sicken.")]),
    (500, s500,
     [("A pale rounded triangle with a dark drop, one blue stroke with its hook and a dark underside beside it, a red gate behind on a blue dash.", "Ein helles gerundetes Dreieck mit dunklem Tropfen, daneben ein blauer Strich mit Haken und dunkler Unterseite, dahinter ein rotes Tor auf blauem Strich."),
      ("Masts 110 mm, frame planks 150 mm, bearers 150 mm, hangers 90 mm wide.", "Masten 110 mm, Rahmenbretter 150 mm, Unterleger 150 mm, Schellen 90 mm breit."),
      ("The pyramid is one wash and alone carries the pencil; tee and branch are a stub.", "Die Pyramide ist eine Lavierung und trägt allein den Bleistift; T-Stück und Abzweig sind ein Stumpf."),
      ("Bores, straps, seams, dents, wedges, wheels.", "Öffnungen, Bänder, Falze, Beulen, Keile, Räder.")],
     [("One rounded prism with dark touches low on both flanks, a stub, a hooked bar, a portal with its fork, two frames, two bearers.", "Ein gerundetes Prisma mit dunklen Tupfern unten an beiden Flanken, ein Stumpf, ein Stab mit Haken, ein Portal mit Gabel, zwei Rahmen, zwei Unterleger."),
      ("Touches 30 mm proud, frames 60 mm thick.", "Tupfer 30 mm vorstehend, Rahmen 60 mm dick."),
      ("Ducts are closed; every part that moves alone keeps its own body.", "Die Rohre sind geschlossen; jedes einzeln bewegte Teil behält seinen Körper."),
      ("Ground wash, bores, straps, wheels.", "Bodenlavierung, Öffnungen, Bänder, Räder.")])]
for scale, artist, drawn, modelled in SHEETS:
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
