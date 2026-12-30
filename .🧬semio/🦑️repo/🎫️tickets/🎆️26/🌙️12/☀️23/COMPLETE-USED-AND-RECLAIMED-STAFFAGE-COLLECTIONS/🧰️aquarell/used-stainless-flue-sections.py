"""🏭️ Used stainless flue sections in aquarell at 1:50, 1:100, 1:200 and 1:500: six sooty double rings in two rows between notched sienna yokes, bare-paper tubes with a cool reflection and straw-yellow heat bloom at every joint, the tee branch on top, bend, console and mushroom cap on the free strip of an ochre pallet. Every number is placed by hand in the frame of its bone (u along, v normal, w lateral)."""
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, n, text, ring, spline, stroke, slab, lathe, cut
from c_kit import arc
from garden import Garden

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, VIEW = "🧱️components/used-stainless-flue-sections", {"e": E_, "f": F_, "p": P_}
SHELL, LINER, TINT, BAND, WOOD, ROD, LABEL = "stainless-shell", "stainless-liner", "heat-tint", "stainless-band", "softwood", "galvanised-rod", "label-residue"
INK = {"steel": (SHELL, "paper", .92), "cool": (SHELL, "shadow-blue", .75), "dim": (SHELL, "neutral-tint-pale", .7), "scratch": (SHELL, "ultramarine", .6),
       "soot": (LINER, "neutral-tint", .6), "core": (LINER, "sepia", .5), "straw": (TINT, "yellow-ochre-pale", .9), "amber": (TINT, "yellow-ochre", .62), "blue": (TINT, "ultramarine-pale", .7),
       "band": (BAND, "neutral-tint", .58), "ghost": (LABEL, "neutral-tint-pale", .8), "rod": (ROD, "neutral-tint", .55),
       "yoke": (WOOD, "burnt-sienna-pale", .85), "yoke2": (WOOD, "burnt-sienna", .62), "deck": (WOOD, "yellow-ochre-pale", .85), "deck2": (WOOD, "yellow-ochre", .65), "check": (WOOD, "sepia", .5)}
NOTES = text("A dismantled stainless chimney painted wet: the tubes are reserved paper with one cool reflection and a pale touch pooling low, the heat bloom beside each joint runs from straw to blue, the bores hold a soot crescent; bands are single neutral strokes, the yokes old sienna timber on an ochre pallet.",
             "Ein abgebauter Edelstahlschornstein, nass gemalt: Die Rohre sind ausgespartes Papier mit einem kühlen Reflex und einem hellen Tupfer, der unten zusammenläuft, die Anlauffarben neben jedem Stoß laufen von Strohgelb nach Blau,"
             " in den Öffnungen liegt eine Rußsichel; die Klemmbänder sind einzelne neutrale Striche, die Joche altes sienafarbenes Holz auf einer ockerfarbenen Palette.")
UPPER, LOWER = ("pipe-1", "pipe-2"), ("pipe-3", "pipe-4", "pipe-5")


def quad(a0, a1, b0, b1, bow=(0, 0, 0, 0), at=.5):
    """▱ A hand-bowed wash with four lifted corners: how far the bottom, right, top and left edges sway."""
    m, h = a0 + (a1 - a0) * at, b0 + (b1 - b0) * (1 - at)
    return [(a0, b0, K), (m, b0 + bow[0]), (a1, b0, K), (a1 + bow[1], h), (a1, b1, K), (m, b1 + bow[2]), (a0, b1, K), (a0 + bow[3], h)]


def plank(a0, a1, b0, b1, low, high, ends=(0, 0)):
    """📏 A long member along the first axis: both long edges sway by the hand-chosen offsets."""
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


def near(p, bone, sweep, outline, lo, hi):
    """🪜 How near a swept outline comes to the eye of each view at rest."""
    place = {"u": lambda a, b, c: (c, a, b), "v": lambda a, b, c: (a, c, b), "w": lambda a, b, c: (a, b, c)}[sweep]
    at = [p.world(bone, place(q[0], q[1], c)) for q in outline for c in (lo, hi)]
    return {"e": -min(q[2] for q in at), "f": max(q[0] for q in at), "p": max(q[1] for q in at)}


def lay(p, views, id, bone, ink, sweep, outline, lo, hi, role="body", holes=(), up=0, paper=0, model=False):
    """🖌️ One hand-drawn wash in the frame of its bone, swept from lo to hi along u (v, w), v (u, w) or w (u, v), so that it turns with the element; `up` ranks touches of one bone, `paper` lays opaque sheets under it, `model` cuts the same outline as a body."""
    swatch, tone = INK[ink][1:]
    if role == "texture": outline = lifted(outline)
    d = "".join(spline([q[:2] for q in loop], True, {i for i, q in enumerate(loop) if len(q) > 2}) for loop in (outline, *holes))
    depth, side = near(p, bone, sweep, outline, lo, hi), p.s.bones[bone]["frame"]["o"][2] if sweep == "w" else 0
    for view in views:
        for k in range(paper, -1, -1):
            p.s._add(VIEW[view], {"id": f"{id}-paper-{k}" if k else id, "bone": bone, "role": "texture" if k else role, "z": round(5 + depth[view] + .0008 * up - .0003 * k, 4), "filled": True, "tone": .95 if k else tone, "swatch": "paper" if k else swatch, "kind": "path", "d": d, "solid": {"kind": "extruded", "sweep": sweep, "z0": n(lo + side), "z1": n(hi + side)}})
    if model: carve(p, id, bone, ink, sweep, outline, lo, hi, role, holes)


def carve(p, id, bone, ink, sweep, outline, lo, hi, role="body", holes=(), **extra):
    """✂️ A body of the model cut from a hand-drawn outline."""
    material, swatch, tone = INK[ink]

    def turned(loop, sign):
        loop = [q[:2] if sweep != "v" else q[1::-1] for q in smooth(loop)]
        area = sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(loop, loop[1:] + loop[:1]))
        return [[round(c, 5) for c in q] for q in (loop if area * sign > 0 else loop[::-1])]
    p.add(cut(id, bone, material, swatch, turned(outline, 1), {"w": "xy", "v": "zx", "u": "yz"}[sweep], lo, hi, role=role, tone=tone, holes=[turned(hole, -1) for hole in holes] or None, **extra))


def lines(p, view, id, bone, sweep, strokes, lo, hi, up=8, mm=.13):
    """✏️ Open pencil strokes drawn in one go, every one a list of points."""
    d = "".join(spline([*points, *((a + .0015, b + .0015) for a, b in points[::-1])], False, {len(points) - 1, len(points)}) for points in strokes)
    side = p.s.bones[bone]["frame"]["o"][2] if sweep == "w" else 0
    p.s._add(VIEW[view], {"id": id, "bone": bone, "role": "detail", "z": round(5 + near(p, bone, sweep, [q for points in strokes for q in points], lo, hi)[view] + .0008 * up, 4), "filled": False, "tone": .35, "swatch": "graphite", "penMm": mm, "kind": "path", "d": d, "solid": {"kind": "extruded", "sweep": sweep, "z0": n(lo + side), "z1": n(hi + side)}})


def skin(p, id, bone, ink, loop, inner=None, role="body"):
    """🕸️ A closed skin through rings of bone-frame points; with `inner` rings it is a wall with an open bore, without them a full body sewn across its ends."""
    material, swatch, tone = INK[ink]
    m, c = len(loop), len(loop[0])
    points = [q for hoop_ in loop for q in hoop_] + ([q for hoop_ in inner for q in hoop_] if inner else [])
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
    p.add({"id": id, "kind": "polyhedron", "bone": bone, "material": material, "role": role, "tone": tone, "swatch": swatch, "vertices": [[round(v, 5) for v in q] for q in points], "triangles": [list(t if volume > 0 else t[::-1]) for t in tris]})


def elbow(p, id, ink, wall, sides, stations, role="body"):
    """↪️ The bend in the frame of its bone: stations (u, v, lean, r), open when it has a wall."""
    hoop = lambda u, v, lean, q: [(u - q * math.sin(math.radians(360 * k / sides)) * math.sin(math.radians(lean)), v + q * math.sin(math.radians(360 * k / sides)) * math.cos(math.radians(lean)), q * math.cos(math.radians(360 * k / sides))) for k in range(sides)]
    rings = lambda t: [hoop(u, v, lean, q - t) for u, v, lean, q in stations]
    skin(p, id, "bend", ink, rings(0), rings(wall) if wall else None, role)


def glove(p, id, bone, ink, rows, proud, cu=None, cells=7, role="texture"):
    """🌘 A second touch that hugs a round form: rows (along, from, to, r) in degrees from +w (0) over +v (90); with `cu` the form stands along v at u = cu and 90 is +u."""
    at = (lambda t, a, q: (t, q * math.sin(math.radians(a)), q * math.cos(math.radians(a)))) if cu is None else (lambda t, a, q: (cu + q * math.sin(math.radians(a)), t, q * math.cos(math.radians(a))))
    skin(p, id, bone, ink, [[at(t, a + (b - a) * i / cells, r + proud * (.35 if i in (0, cells) else 1)) for i in range(cells + 1)] + [at(t, a + (b - a) * i / cells, r - .004) for i in range(cells, -1, -1)] for t, a, b, r in rows], role=role)


def spin(p, id, bone, ink, profile, axis="u", at=(0, 0, 0), role="body"):
    """🏺 A turned body or, with a closed profile, a turned wall."""
    material, swatch, tone = INK[ink]
    p.add(lathe(id, bone, material, swatch, profile, {"u": [1, 0, 0], "v": [0, 1, 0]}[axis], at, role=role, tone=tone))


def wall(p, id, bone, ink, inner, stations, axis="u", at=(0, 0, 0), role="body"):
    """🧻 An open turned tube: outer stations (along, r) by hand over a straight inner face."""
    spin(p, id, bone, ink, [(stations[0][0], inner), *stations, (stations[-1][0], inner), (stations[0][0], inner)], axis, at, role)


def brick(p, id, bone, ink, lo, hi, round_=0, role="body", repeat=None):
    """🧱 A softened bar between two corners of the bone frame."""
    material, swatch, tone = INK[ink]
    p.add(slab(id, bone, material, swatch, [b - a for a, b in zip(lo, hi)], [(a + b) / 2 for a, b in zip(lo, hi)], role=role, tone=tone, round=round_, **({"repeat": {"count": repeat[0], "translation": list(repeat[1])}} if repeat else {})))


def upright(p, id, bone, ink, outline, r, role="body", up=0, paper=0, views="ef"):
    """🎩 A turned form on an upright bone, outline (height, to the right on paper): the same hand contour from the side and from the front."""
    for view in views:
        lay(p, view, id, bone, ink, "w" if view == "e" else "v", [(q[0], -q[1] if view == "e" else q[1], *q[2:]) for q in outline], -r, r, role=role, up=up, paper=paper)


def notched(low, high, bottom, top, r, turns, sway):
    """🪚 A yoke timber (up, left) with round notches of radius r about the given centres in its lower and upper edge."""
    def bite(cy, cz, edge, above):
        half = math.degrees(math.asin(min(1, abs(edge - cy) / r)))
        angles = [half + (180 - 2 * half) * i / turns for i in range(turns + 1)]
        path = [(cy + (-1 if above else 1) * (r + (.0015 if i % 2 else 0)) * math.sin(math.radians(a)), cz - r * math.cos(math.radians(a))) for i, a in enumerate(angles)]
        return [(*q, K) if i in (0, turns) else q for i, q in enumerate(path)]
    out = [(low, -.5, K)]
    for cy, cz in bottom: out += bite(cy, cz, low, False)
    out += [(low, .2, K), ((low + high) / 2, .2 + sway[0]), (high, .2, K)]
    for cy, cz in top[::-1]: out += bite(cy, cz, high, True)[::-1]
    return out + [(high, -.5, K), ((low + high) / 2, -.5 + sway[1])]


def round_(radii):
    """🫧 Lets the hand-chosen radii flow into one another, four short steps from each to the next, so that a ring stays round."""
    return [a + (b - a) * (1 - math.cos(math.pi * k / 4)) / 2 for a, b in zip(radii, [*radii[1:], radii[0]]) for k in range(4)]


def hoops(p, id, bone, ink, lo, hi, outer, inner, views="f", sweep="u", c=(0, 0), role="texture", up=0, paper=0):
    """⭕ A freehand ring wash swept along the tube; with `inner` one stroke goes round, steps in at the seam on top and comes back round the bore, so that the ring is open end-on and closed from the side."""
    out = ring(*c, round_(outer))
    if inner:
        back = ring(*c, round_(inner))
        out = [(*out[0], K), *out[1:], (*out[0], K), (*back[0], K), *back[:0:-1], (*back[0], K)]
    lay(p, views, id, bone, ink, sweep, out, lo, hi, role=role, up=up, paper=paper)


def tip(p, b, u0, u1, r, w=.04, branch=False):
    """🕳️ The sooty spigot from the side as the far half of a tube: it lies behind the plane of its bone, so the socket that takes it in covers it; the one of the branch stands along v at u = .25."""
    place = (lambda t, side: [n(.25 + side), n(t), w]) if branch else (lambda t, side: [n(t), n(side), w])
    turned = board.FLAT if branch else board.LIMB
    p.s._add(E_, {"id": "branch-spigot" if branch else f"{b}-spigot", "bone": b, "role": "texture", "z": round(5 - p.s.bones[b]["frame"]["o"][2], 4), "filled": True, "tone": INK["soot"][2], "swatch": INK["soot"][1], "kind": "loft", "sections": [{"at": place(t, side), "rx": q, "ry": w - .003, "exponent": 8, "rotation": turned} for t, side, q in ((u0, .001, r - .002), ((u0 + u1) / 2, -.001, r), (u1, 0, r - .001))]})


def tube50(p, b, end, low, high, ends, shade, cool, bloom, foot, sheet=0):
    """🧪 A straight double-wall run at 1:50 with its spigot, band, heat bloom and touches; the contour offsets, the touches (along, across) and the bloom edges are the hand of each element."""
    r_, h_ = [.105, .1054, .1055, .1052, .1047, .1044, .1043, .1046], [.0756, .0757, .0755, .075, .0747, .0751]
    for view, sweep, lo in (("e", "w", -.105), ("p", "v", -.08)):
        if view == "p": lay(p, view, f"{b}-spigot", b, "soot", sweep, quad(-.06, .004, -.0745, .0745, (.002, 0, -.002, .003)), lo * .7, .074, role="texture")
        else: tip(p, b, -.06, .004, .0745)
        lay(p, view, f"{b}-shell", b, "steel", sweep, plank(0, end, -.105, .105, low, high, ends), lo, .105, up=1, paper=sheet)
        lay(p, view, f"{b}-bloom", b, "straw", sweep, [(end - .018, -.102, K), (end - .018, .102, K), (bloom[0], .1, K), (bloom[1], .04), (bloom[2], -.03), (bloom[3], -.101, K)], lo, .105, role="texture", up=2)
        lay(p, view, f"{b}-bloom-blue", b, "blue", sweep, [(bloom[0] - .004, .1, K), (bloom[1] - .002, .04), (bloom[2] - .004, -.03), (bloom[3] - .003, -.101, K), (bloom[3] - .02, -.1, K), (bloom[2] - .028, -.035), (bloom[1] - .018, .045), (bloom[0] - .024, .099, K)], lo, .105, role="texture", up=2)
        lay(p, view, f"{b}-foot", b, "straw", sweep, [(.003, -.102, K), (foot[0], -.102, K), (foot[1], -.02), (foot[2], .05), (foot[3], .102, K), (.003, .102, K)], lo, .105, role="texture", up=2)
        lay(p, view, f"{b}-shade", b, "dim", sweep, shade, lo, .105, role="texture", up=3)
        if cool: lay(p, view, f"{b}-cool", b, "cool", sweep, cool, lo, .105, role="texture", up=4)
        lay(p, view, f"{b}-band", b, "band", sweep, quad(end - .015, end + .015, -.113, .113, (0, .002, 0, -.002)), lo, .113, role="texture", up=5)
    hoops(p, f"{b}-spigot", b, "soot", -.06, 0, [.0745, .0747, .0744, .074, .0738, .0741], [.0665, .0672, .0668, .066, .0658])
    hoops(p, f"{b}-shell", b, "steel", 0, end, r_, h_, role="body", up=1)
    hoops(p, f"{b}-foot", b, "straw", .003, foot[1], [.1076, .1079, .1078, .1075, .1073, .1074], [.0772, .0775, .077, .0764, .0766], up=2)
    hoops(p, f"{b}-bloom", b, "straw", bloom[1], end - .015, [.1076, .1079, .1078, .1075, .1073, .1074], [.0772, .0775, .077, .0764, .0766], up=2)
    lay(p, "f", f"{b}-shade", b, "dim", "u", [*arc(0, 0, [(78, .1092), (98, .1096), (122, .1098), (146, .1096), (166, .1092)]), *arc(0, 0, [(150, .088), (122, .081), (96, .083)])], .004, end - .02, role="texture", up=3)
    lay(p, "f", f"{b}-core", b, "soot", "u", [*arc(0, 0, [(238, .073), (266, .0735), (296, .073), (326, .0735), (356, .0735), (384, .073)]), *arc(0, 0, [(360, .061), (330, .05), (300, .048), (266, .06)])], .0, .012, role="texture", up=4)
    hoops(p, f"{b}-band", b, "band", end - .015, end + .015, [.113, .1134, .1135, .1131, .1126, .1125, .1127], [.1026, .103, .1025, .1019, .1021], up=5)
    wall(p, f"{b}-shell", b, "steel", .0745, [(0, .1045), (end * .3, .1055), (end * .65, .1045), (end, .105)])
    spin(p, f"{b}-liner", b, "soot", [(-.06, .0668), (end + .001, .068), (end + .001, .0755), (.004, .0755), (-.004, .0745), (-.06, .0745), (-.06, .0668)], role="detail")
    wall(p, f"{b}-band", b, "band", .1035, [(end - .015, .1125), (end, .1135), (end + .015, .1125)], role="detail")
    wall(p, f"{b}-bloom", b, "straw", .1035, [(bloom[1], .1062), (end - .015, .1068)], role="texture")
    wall(p, f"{b}-bloom-blue", b, "blue", .1035, [(bloom[1] - .022, .106), (bloom[1], .1064)], role="texture")
    wall(p, f"{b}-foot", b, "straw", .1035, [(.002, .1062), (foot[1], .1066)], role="texture")


def s50(p):
    tube50(p, "pipe-1", .94, (.002, -.002, .001, 0), (-.002, .001, -.003, .002), (-.002, .001), [(.1, -.088), (.3, -.098), (.6, -.1), (.8, -.099), (.81, -.03), (.64, -.052), (.42, -.045), (.24, -.068)], [(.14, .036), (.33, .05), (.55, .046), (.77, .058), (.6, .069), (.36, .066)], (.838, .846, .834, .85), (.058, .066, .056, .07), 1)
    tube50(p, "pipe-3", .94, (-.001, .002, -.002, .002), (.002, -.003, 0, .001), (.002, -.001), [(.08, -.09), (.34, -.1), (.7, -.1), (.8, -.098), (.8, -.045), (.66, -.028), (.5, -.055), (.28, -.05)], [(.1, .055), (.26, .062), (.47, .056), (.68, .046), (.5, .038), (.25, .044)], (.844, .834, .842, .83), (.066, .056, .064, .054), 1)
    tube50(p, "pipe-2", .94, (.001, .002, -.002, .001), (.002, -.002, .002, -.001), (.001, .002), [(.2, -.095), (.5, -.1), (.78, -.1), (.8, -.06), (.55, -.05), (.35, -.074)], [(.12, .06), (.4, .07), (.7, .06), (.5, .048), (.28, .052)], (.832, .84, .85, .838), (.054, .062, .07, .06))
    tube50(p, "pipe-4", .94, (.002, 0, -.002, .001), (-.002, .002, .001, -.002), (.002, 0), [(.1, -.096), (.45, -.1), (.8, -.098), (.79, -.05), (.6, -.066), (.3, -.056)], [(.2, .05), (.45, .058), (.74, .05), (.45, .038)], (.848, .838, .83, .842), (.062, .054, .06, .068))
    tube50(p, "pipe-5", .94, (0, .002, .001, -.002), (.001, -.002, -.002, .002), (-.001, .002), [(.15, -.097), (.5, -.1), (.8, -.1), (.8, -.034), (.62, -.058), (.38, -.05)], [(.1, .048), (.36, .06), (.6, .066), (.42, .046)], (.836, .85, .84, .846), (.07, .06, .052, .06))
    tube50(p, "tee", .5, (.001, -.002), (0, .001), (.002, -.001), [(.09, -.094), (.25, -.1), (.39, -.1), (.39, -.05), (.28, -.066)], None, (.41, .402, .414, .406), (.058, .05, .062, .054))
    for b, rows in (("pipe-1", ((.1, 190, 214), (.34, 176, 236), (.62, 182, 240), (.81, 168, 238))), ("pipe-3", ((.09, 184, 226), (.35, 186, 238), (.6, 170, 236), (.8, 180, 240))), ("pipe-2", ((.14, 120, 132), (.45, 112, 138), (.8, 118, 130))),
                    ("pipe-4", ((.2, 196, 226), (.7, 190, 236))), ("pipe-5", ((.12, -40, -8), (.42, -52, 4), (.8, -48, 12))), ("tee", ((.08, -44, -10), (.22, -54, -2), (.4, -50, 8)))):
        glove(p, f"{b}-shade", b, "cool", [(*q, .105) for q in rows], .005)
    for b, u, v0, v1 in (("pipe-1", .37, -.036, .034), ("pipe-3", .35, -.032, .038)):
        lay(p, "e", f"{b}-ghost", b, "ghost", "w", [(u, v0, K), (u + .08, v0 + .003), (u + .14, v0 - .001, K), (u + .142, v1, K), (u + .1, v1 - .006), (u + .06, v1 + .001), (u, v1 - .002, K)], -.105, -.09, role="texture", up=5)
        lines(p, "e", f"{b}-ghost-edge", b, "w", [[(u + .004, v0 + .004), (u, v0 + .03), (u + .003, v1)], [(u + .03, v1 + .002), (u + .09, v1), (u + .138, v1 + .003)]], -.105, -.09)
        glove(p, f"{b}-ghost", b, "ghost", ((u, 162, 197, .105), (u + .07, 160, 199, .105), (u + .14, 163, 196, .105)), .0065, cells=5)
    lay(p, "e", "pipe-1-scratch", "pipe-1", "scratch", "w", [(.56, .012), (.66, .024), (.76, .02), (.66, .031)], -.105, -.09, role="texture", up=6)
    lay(p, "e", "pipe-3-scratch", "pipe-3", "scratch", "w", [(.16, -.012), (.25, -.004), (.31, .006), (.24, .003)], -.105, -.09, role="texture", up=6)
    lay(p, "p", "pipe-2-scratch", "pipe-2", "scratch", "v", [(.36, -.012), (.47, .002), (.56, .001), (.46, .009)], .09, .105, role="texture", up=6)
    for b, seam in (("pipe-1", [[(.09, .004), (.24, .006), (.4, .003)], [(.58, .004), (.7, .002), (.79, .005)]]), ("pipe-2", [[(.1, .012), (.3, .009)], [(.6, .012), (.7, .014), (.8, .011)]])):
        lines(p, "p", f"{b}-seam", b, "v", seam, .09, .105)
    for b, u in (("pipe-1", .94), ("pipe-2", .94), ("pipe-3", .94), ("tee", .5)):
        lay(p, "ef", f"{b}-clasp", b, "band", "w", quad(u - .02, u + .02, .106, .1235, (0, .001, .001, 0)), -.012, .012, role="texture", up=6)
        lay(p, "p", f"{b}-clasp", b, "core", "v", quad(u - .02, u + .02, -.012, .012, (.001, 0, -.001, 0)), .106, .1235, role="texture", up=6)
        brick(p, f"{b}-clasp", b, "band", (u - .02, .106, -.012), (u + .02, .1235, .012), .003, "detail")
    branch50(p)
    bend50(p)
    cap50(p)
    console50(p)
    for b, v in (("clamp-1", 0), ("clamp-2", .001)):
        lay(p, "e", f"{b}-ring", b, "dim", "w", quad(-.113, .113, 0, .04, (.001, .001, -.001 - v, 0)), -.113, .113, paper=1)
        lay(p, "e", f"{b}-dusk", b, "band", "w", [(.02, .005), (.11, .003, K), (.111, .037, K), (.07, .022)], -.113, .1, role="texture", up=1)
        lay(p, "f", f"{b}-ring", b, "dim", "u", quad(0, .04, -.113, .113, (.001, .001, -.001, 0)), -.113, .113, paper=1)
        lay(p, "f", f"{b}-dusk", b, "band", "u", [(.005, .02), (.003, .11, K), (.037, .111, K), (.022, .07)], -.1, .113, role="texture", up=1)
        hoops(p, f"{b}-ring", b, "dim", 0, .04, [.113, .1135, .1133, .1127, .1123, .1125], [.1002, .101, .1005, .0996, .0994], "p", "v", role="body")
        lay(p, "efp", f"{b}-plate", b, "band", "v", quad(-.155, -.143, -.1, .1, (0, .001, 0, -.001)), 0, .04, role="texture")
        for side, w in (("r", -.062), ("l", .054)):
            lay(p, "efp", f"{b}-bar-{side}", b, "band", "v", quad(-.147, -.088, w, w + .009), 0, .04, role="texture")
            brick(p, f"{b}-bar-{side}", b, "band", (-.147, .002, w), (-.09, .038, w + .009), 0, "detail")
        wall(p, f"{b}-ring", b, "dim", .1045, [(0, .1125), (.02, .1135), (.04, .1125)], "v")
        glove(p, f"{b}-dusk", b, "band", ((.004, 30, 118, .113), (.036, 44, 104, .113)), .004, 0)
        brick(p, f"{b}-plate", b, "band", (-.155, 0, -.1), (-.146, .04, .1), .002)
    yokes = notched(.144, .244, [], [(.299, z) for z in (-.385, -.155, .075)], .106, 6, (.002, -.002)), notched(.354, .494, [(.299, z) for z in (-.385, -.155, .075)], [(.559, z) for z in (-.385, -.155, .075)], .106, 6, (-.002, .002))
    for name, outline, lo, hi in (("low", yokes[0], .144, .244), ("top", yokes[1], .354, .494)):
        lay(p, "f", f"yoke-{name}", "frames", "yoke", "u", outline, .95, 1.01)
        for i, (x, a, b) in enumerate(((.28, .002, -.001), (.63, -.002, .002), (.98, .001, .002))):
            lay(p, "e", f"yoke-{name}-{i}", "frames", "yoke", "w", quad(x - .03, x + .03, lo, hi, (0, a, .001, b)), -.5, .2, paper=1)
            carve(p, f"yoke-{name}-{i}", "frames", "yoke", "u", outline, x - .03, x + .03)
            lay(p, "e", f"yoke-{name}-touch-{i}", "frames", "yoke2", "w", [(x + .004 + a, lo + .006), (x + .027, lo + .004, K), (x + .027, hi - .012 - 5 * b, K), (x + .014 - a, lo + .06)], -.504, -.49, role="texture", up=1, model=True)
            if name == "top": lay(p, "p", f"yoke-{i}", "frames", "yoke", "v", plank(x - .03, x + .03, -.5, .2, (.001,), (-.001,), (a, b)), lo, hi)
    for id, outline in (("low", [(.15, -.02), (.147, .19, K), (.23, .196, K), (.2, .17), (.178, .08)]), ("top", [(.362, .12), (.36, .196, K), (.48, .196, K), (.46, .18), (.41, .17)]), ("top-b", [(.405, -.31), (.4, -.24), (.41, -.2), (.42, -.27)])):
        lay(p, "f", f"yoke-{id}-touch", "frames", "yoke2", "u", outline, 1.005, 1.014, role="texture", up=1, model=True)
    lay(p, "f", "yoke-check", "frames", "check", "u", [(.196, -.49), (.192, -.44), (.187, -.4), (.186, -.445)], 1.005, 1.015, role="texture", up=2, model=True)
    lines(p, "f", "yoke-grain", "frames", "u", [[(.17, -.46), (.166, -.3), (.171, -.12)], [(.432, -.49), (.428, -.36)], [(.43, .0), (.426, .06)]], .95, 1.012, up=3)
    for z in (-.27, -.04):
        lay(p, "f", f"rod-{0 if z < -.1 else 1}", "frames", "rod", "u", quad(.144, .51, z - .007, z + .007, (.001, 0, -.001, 0)), .97, .985, role="texture", up=-40)
    for i, x in enumerate((.28, .63, .98)):
        lay(p, "e", f"rod-{i}", "frames", "rod", "w", quad(x - .007, x + .007, .144, .51), -.276, -.03, role="texture")
        for j, z in enumerate((-.27, -.04)):
            p.add(stroke(f"rod-{i}-{j}", "frames", ROD, "neutral-tint", (x, .15, z), (x, .504, z), .006, .006, role="detail", tone=.55))
            lay(p, "p", f"rod-{i}-{j}", "frames", "rod", "v", ring(x, z, [.011, .01, .012, .0105]), .49, .51, role="texture", up=1)
    boards = (((.002, -.001, .001), (0, .002, -.001), (.001, -.002)), ((-.002, .001, .002), (.001, -.002, 0), (-.002, .001)), ((0, .002, -.002), (.002, 0, .001), (.002, .002)), ((.001, 0, .002), (-.002, .002, 0), (-.001, -.002)), ((.002, -.002, 0), (.001, 0, -.002), (.001, .001)), ((-.001, .002, .001), (0, -.002, .002), (-.002, 0)), ((.002, 0, -.002), (-.001, .001, -.002), (0, -.002)))
    for i, (low, high, ends) in enumerate(boards):
        z = -.5 + .15 * i
        lay(p, "p", f"board-{i}", "pallet", "deck", "v", plank(0, 1.2, z, z + .1, low, high, ends), .122, .144, model=True)
        lay(p, "f", f"board-{i}", "pallet", "deck", "u", quad(.122, .144, z, z + .1, (0, .001, 0, -.001)), 0, 1.2, up=1)
    lay(p, "f", "cross", "pallet", "deck", "u", plank(.1, .122, -.5, .5, (0,), (0,), (.001, -.001)), 0, 1.2)
    lay(p, "e", "deck", "pallet", "deck", "w", plank(0, 1.2, .122, .144, (.001, -.001, .001), (-.001, .001, 0), (.001, -.001)), -.5, .5, up=1)
    lay(p, "e", "skid", "pallet", "deck", "w", plank(0, 1.2, 0, .022, (0, .001, 0), (.001, 0, -.001), (.001, 0)), -.5, .5)
    lay(p, "e", "deck-touch", "pallet", "deck2", "w", [(.66, .124), (1.196, .1235, K), (1.196, .139, K), (.95, .131)], -.504, -.49, role="texture", up=2, model=True)
    lay(p, "e", "skid-touch", "pallet", "deck2", "w", [(.2, .003), (.52, .002), (.7, .004), (.5, .012)], -.504, -.49, role="texture", up=2, model=True)
    lay(p, "f", "cross-touch", "pallet", "deck2", "u", [(.103, .05), (.102, .496, K), (.119, .496, K), (.112, .3)], 1.195, 1.204, role="texture", up=2, model=True)
    for i, (x, sway) in enumerate(((0, .002), (.5275, -.002), (1.055, .001))):
        lay(p, "e", f"block-{i}", "pallet", "deck", "w", quad(x, x + .145, .022, .122, (0, sway, 0, -sway)), -.5, .5)
        lay(p, "e", f"block-touch-{i}", "pallet", "deck2", "w", [(x + .05, .026), (x + .141, .026, K), (x + .141, .116, K), (x + .118 + sway, .08), (x + .09, .045)], -.504, -.49, role="texture", up=1, model=True)
        lay(p, "p", f"cross-{i}", "pallet", "deck2", "v", quad(x, x + .145, -.5, .5, (sway, 0, -sway, 0)), .1, .122, role="texture")
        brick(p, f"cross-{i}", "pallet", "deck", (x, .1, -.5), (x + .145, .122, .5))
    for i, z in enumerate((-.5, -.05, .4)):
        lay(p, "f", f"block-{i}", "pallet", "deck", "u", quad(0, .1, z, z + .1, (0, .002, 0, -.001)), 0, 1.2)
        lay(p, "f", f"block-end-touch-{i}", "pallet", "deck2", "u", [(.004, z + .03), (.004, z + .097, K), (.095, z + .097, K), (.06, z + .08), (.025, z + .062)], 1.195, 1.205, role="texture", up=1, model=True)
        brick(p, f"block-{i}", "pallet", "deck", (0, .022, z), (.145, .1, z + .1), .003, repeat=(3, (.5275, 0, 0)))
        brick(p, f"skid-{i}", "pallet", "deck", (0, 0, z), (1.2, .022, z + .1))
    lay(p, "p", "deck-touch-0", "pallet", "deck2", "v", [(1.13, -.49), (1.196, -.496, K), (1.197, -.41, K), (1.16, -.43)], .14, .147, role="texture", up=1, model=True)
    lay(p, "p", "deck-touch-6", "pallet", "deck2", "v", [(.3, .41), (.5, .404), (.8, .406), (.6, .43), (.42, .425)], .14, .147, role="texture", up=1, model=True)
    lay(p, "p", "deck-touch-5", "pallet", "deck2", "v", [(.36, .254), (.5, .253), (.56, .3), (.45, .285)], .14, .147, role="texture", up=1, model=True)
    lay(p, "p", "deck-check", "pallet", "check", "v", [(.012, -.06), (.05, -.064), (.09, -.058), (.05, -.057)], .14, .148, role="texture", up=2, model=True)
    lines(p, "p", "deck-grain", "pallet", "v", [[(.02, -.46), (.07, -.455), (.13, -.462)], [(.24, .47), (.4, .464), (.52, .472)], [(1.12, .14), (1.19, .136)]], .122, .148)
    p.s.ground(E_, "ground", "pallet", [(-.1, 0), (.5, .004), (1.3, .002), (1.42, -.012), (1.0, -.03), (.3, -.026)])
    p.s.ground(F_, "ground", "pallet", [(-.56, 0), (.1, .004), (.6, .002), (.72, -.012), (.3, -.03), (-.3, -.026)])
    p.s.ground(P_, "ground", "pallet", [(1.17, .38), (1.25, .3), (1.29, -.2), (1.24, -.56), (.7, -.59), (.12, -.55), (.6, -.47), (1.15, -.45)])


def branch50(p):
    tip(p, "tee", .25, .295, .0745, branch=True)
    lay(p, "e", "branch", "tee", "steel", "w", [(.145, .08, K), (.143, .16), (.146, .255, K), (.25, .257), (.355, .255, K), (.357, .17), (.355, .08, K), (.25, .074)], -.105, .105, up=1, paper=1)
    lay(p, "e", "branch-bloom", "tee", "straw", "w", [(.149, .135), (.2, .142), (.27, .132), (.352, .14, K), (.352, .243, K), (.149, .243, K)], -.105, .105, role="texture", up=2)
    lay(p, "e", "branch-bloom-blue", "tee", "blue", "w", [(.149, .132, K), (.2, .138), (.27, .128), (.352, .136, K), (.352, .118, K), (.27, .11), (.2, .122), (.149, .116, K)], -.105, .105, role="texture", up=2)
    lay(p, "e", "branch-shade", "tee", "dim", "w", [(.29, .108), (.352, .11, K), (.352, .24, K), (.325, .22), (.31, .16)], -.105, .105, role="texture", up=3)
    lay(p, "e", "branch-band", "tee", "band", "w", quad(.137, .363, .24, .27, (.001, .001, -.001, 0)), -.113, .113, role="texture", up=5)
    lay(p, "f", "branch-spigot", "tee", "soot", "u", quad(.25, .295, -.0745, .0745, (0, .001, 0, -.001)), .175, .325, role="texture")
    lay(p, "f", "branch", "tee", "steel", "u", [(.0, -.105, K), (.16, -.107), (.255, -.105, K), (.257, 0), (.255, .105, K), (.15, .106), (0, .105, K), (.06, 0)], .145, .355, up=1)
    lay(p, "f", "branch-bloom", "tee", "straw", "u", [(.14, -.101, K), (.134, -.03), (.143, .04), (.138, .101, K), (.243, .101, K), (.243, -.101, K)], .145, .355, role="texture", up=2)
    lay(p, "f", "branch-shade", "tee", "dim", "u", [(.09, .06), (.08, .101, K), (.24, .101, K), (.22, .07), (.16, .052)], .145, .355, role="texture", up=3)
    lay(p, "f", "branch-band", "tee", "band", "u", quad(.24, .27, -.113, .113, (0, .001, 0, -.001)), .137, .363, role="texture", up=5)
    hoops(p, "branch", "tee", "steel", .08, .255, [.105, .1042, .1056, .1046, .1053, .1044], None, "p", "v", (.25, 0), "body", 1, 1)
    hoops(p, "branch-bloom", "tee", "straw", .135, .243, [.1036, .1028, .104, .103], [.08, .079, .081, .0795], "p", "v", (.25, 0), up=2)
    hoops(p, "branch-band", "tee", "band", .24, .27, [.113, .1124, .1136, .1127, .1133], [.1, .101, .0995, .1005], "p", "v", (.25, 0), up=3)
    hoops(p, "branch-spigot", "tee", "soot", .255, .295, [.0745, .0738, .0748, .0741, .0746], None, "p", "v", (.25, 0), up=4)
    lay(p, "p", "branch-core", "tee", "core", "v", [(.2, .045), (.235, .062), (.29, .05), (.27, .03), (.225, .02), (.195, -.02), (.186, .01)], .28, .29, role="texture", up=5)
    wall(p, "branch", "tee", "steel", .0745, [(.077, .1045), (.16, .1055), (.255, .105)], "v", (.25, 0, 0))
    for side in (-1, 1):
        carve(p, f"branch-cheek-{'l' if side > 0 else 'r'}", "tee", "steel", "v", [(.177, side * .076, K), (.19, side * .086), (.22, side * .1), (.25, side * .105), (.28, side * .1), (.31, side * .086), (.323, side * .076, K)], .002, .079)
    spin(p, "branch-liner", "tee", "soot", [(.0765, .0668), (.295, .0668), (.295, .0745), (.255, .0755), (.0765, .0755), (.0765, .0668)], "v", (.25, 0, 0), "detail")
    wall(p, "branch-band", "tee", "band", .1035, [(.24, .1125), (.255, .1135), (.27, .1125)], "v", (.25, 0, 0), "detail")
    wall(p, "branch-bloom", "tee", "straw", .1035, [(.135, .1062), (.24, .1068)], "v", (.25, 0, 0), "texture")
    wall(p, "branch-bloom-blue", "tee", "blue", .1035, [(.114, .106), (.135, .1064)], "v", (.25, 0, 0), "texture")
    glove(p, "branch-shade", "tee", "cool", ((.1, 100, 150, .106), (.17, 82, 160, .106), (.236, 96, 150, .106)), .005, .25)


def bend50(p):
    b = "bend"
    lay(p, "e", "bend-spigot", b, "soot", "w", [(.33, .06, K), (.381, .107, K), (.274, .214, K), (.225, .165, K)], -.0745, .0745, role="texture")
    lay(p, "e", "bend", b, "steel", "w", [(0, -.105, K), (.08, -.104), (.2, -.082), (.303, -.013), (.359, .044, K), (.286, .119), (.211, .192, K), (.155, .136), (.12, .114), (.08, .106), (0, .105, K), (-.001, 0)], -.105, .105, up=1, paper=1)
    lay(p, "e", "bend-foot", b, "straw", "w", [(.003, -.102, K), (.06, -.101, K), (.066, -.03), (.056, .04), (.064, .102, K), (.003, .102, K)], -.105, .105, role="texture", up=2)
    lay(p, "e", "bend-shade", b, "dim", "w", [(.07, -.099), (.19, -.077), (.296, -.01), (.345, .043), (.27, .025), (.18, -.035), (.1, -.062)], -.105, .105, role="texture", up=3)
    lay(p, "e", "bend-cool", b, "cool", "w", [(.09, .06), (.16, .075), (.23, .13), (.2, .135), (.14, .096)], -.105, .105, role="texture", up=3)
    lay(p, "f", "bend-spigot", b, "soot", "v", [(.27, -.074, K), (.33, -.07), (.366, -.045), (.381, 0), (.366, .045), (.33, .07), (.27, .074, K)], .065, .21, role="texture")
    lay(p, "f", "bend", b, "steel", "v", [(0, -.105, K), (.12, -.106), (.25, -.104), (.32, -.075), (.352, -.035), (.359, 0), (.35, .04), (.318, .076), (.25, .104), (.12, .105), (0, .105, K)], -.105, .19, up=1, paper=1)
    lay(p, "f", "bend-foot", b, "straw", "v", [(.003, -.102, K), (.06, -.102, K), (.065, .02), (.058, .102, K), (.003, .102, K)], -.105, .1, role="texture", up=2)
    lay(p, "f", "bend-shade", b, "dim", "v", [(.07, .03), (.07, .101, K), (.24, .1), (.31, .07), (.26, .055), (.16, .04)], -.105, .19, role="texture", up=3)
    lay(p, "p", "bend", b, "steel", "u", [(-.105, 0), (-.088, -.057), (-.045, -.095), (.02, -.106), (.118, -.105), (.17, -.075), (.192, 0), (.17, .075), (.118, .105), (.02, .105), (-.045, .095), (-.088, .057)], 0, .33, up=1, paper=1)
    lay(p, "p", "bend-shade", b, "dim", "u", [(-.1, -.02), (-.08, -.062), (-.04, -.092), (.02, -.101), (.09, -.1), (.03, -.066), (-.04, -.04)], 0, .33, role="texture", up=2)
    lay(p, "p", "bend-cool", b, "cool", "u", [(-.06, .05), (0, .07), (.06, .068), (0, .05)], 0, .33, role="texture", up=2)
    lay(p, "p", "bend-spigot", b, "soot", "u", [(.106, 0), (.122, -.053), (.16, -.075), (.198, -.053), (.214, 0), (.198, .053), (.16, .075), (.122, .053)], .25, .381, role="texture", up=3)
    lay(p, "p", "bend-core", b, "core", "u", [(.2, .03), (.185, .055), (.155, .06), (.165, .02), (.18, -.03), (.2, -.02)], .3, .381, role="texture", up=4)
    path = [(0, 0, 0), (.08, 0, 0), (.1344, .0072, 15), (.185, .0281, 30), (.2285, .0615, 45), (.285, .118, 45)]
    elbow(p, "bend", "steel", .03, 20, [(*q, r) for q, r in zip(path, (.105, .1045, .1055, .105, .1045, .105))])
    elbow(p, "bend-liner", "soot", .0075, 16, [*((*q, .0752) for q in path), (.3275, .1605, 45, .0745)], "detail")
    wall(p, "bend-foot", b, "straw", .1035, [(.002, .1062), (.06, .1068)], role="texture")
    bulge = lambda u, v, lean, a0, a1, r, proud: [(u - q * math.sin(math.radians(a)) * math.sin(math.radians(lean)), v + q * math.sin(math.radians(a)) * math.cos(math.radians(lean)), q * math.cos(math.radians(a))) for a, q in [(a0 + (a1 - a0) * i / 6, r + proud * (.3 if i in (0, 6) else 1)) for i in range(7)] + [(a0 + (a1 - a0) * i / 6, r - .004) for i in range(6, -1, -1)]]
    skin(p, "bend-shade", b, "cool", [bulge(.08, 0, 0, -60, -8, .105, .005), bulge(.1344, .0072, 15, -78, 2, .1055, .005), bulge(.185, .0281, 30, -82, -4, .1055, .005), bulge(.2285, .0615, 45, -70, -14, .105, .005)], role="texture")


def cap50(p):
    b = "cap"
    upright(p, "cap-spigot", b, "soot", quad(-.06, .003, -.0745, .0745, (0, .001, 0, -.001)), .0745, "texture")
    upright(p, "cap-collar", b, "steel", [(0, -.105, K), (.08, -.106), (.16, -.104, K), (.2, -.08, K), (.202, 0), (.2, .08, K), (.16, .105, K), (.08, .106), (0, .105, K), (.002, 0)], .105, up=1, paper=1)
    upright(p, "cap-foot", b, "straw", [(.045, -.102, K), (.05, -.03), (.043, .04), (.05, .102, K), (.11, .102, K), (.104, .03), (.113, -.04), (.106, -.102, K)], .105, "texture", 2)
    upright(p, "cap-shade", b, "dim", [(.01, .03), (.005, .101, K), (.155, .1, K), (.194, .078, K), (.17, .055), (.09, .05)], .105, "texture", 3)
    for i, s in enumerate((-.074, .066)):
        upright(p, f"cap-strap-{i}", b, "band", quad(.196, .3, s, s + .011, (0, .001, 0, -.001)), .02, "texture", 60)
    upright(p, "cap-mouth", b, "soot", [(.198, -.076, K), (.198, .076, K), (.206, .05), (.21, 0), (.206, -.05)], .076, "texture", 4)
    upright(p, "cap-hood", b, "steel", [(.275, -.15, K), (.297, -.095), (.322, -.045), (.34, 0), (.32, .047), (.296, .096), (.275, .15, K), (.271, .05), (.272, -.06)], .15, up=1, paper=1)
    upright(p, "cap-bloom", b, "straw", [(.283, -.12, K), (.3, -.08), (.325, -.03), (.327, .012), (.305, .05), (.284, .085), (.28, 0)], .12, "texture", 40)
    upright(p, "cap-hood-shade", b, "dim", [(.277, .02), (.277, .142, K), (.294, .095), (.318, .045), (.3, .05)], .15, "texture", 44)
    hoops(p, "cap-hood", b, "steel", .275, .34, [.15, .1508, .151, .1504, .1496, .149, .1488, .1493], None, "p", role="body", up=1, paper=1)
    hoops(p, "cap-bloom", b, "straw", .29, .34, [.12, .123, .121, .116, .112, .115], [.03, .034, .036, .032, .028], "p", up=2)
    lay(p, "p", "cap-hood-shade", b, "dim", "u", [*arc(0, 0, [(150, .144), (172, .145), (200, .145), (228, .144), (258, .145), (285, .143)]), *arc(0, 0, [(262, .1), (225, .07), (185, .085)])], .29, .34, role="texture", up=3)
    lay(p, "p", "cap-hood-blue", b, "blue", "u", arc(0, 0, [(20, .128), (50, .131), (85, .128), (60, .118), (38, .119)]), .29, .34, role="texture", up=3)
    wall(p, "cap-collar", b, "steel", .0745, [(0, .1045), (.08, .1055), (.16, .105), (.2, .08)])
    spin(p, "cap-liner", b, "soot", [(-.06, .0668), (.202, .0668), (.202, .0755), (.004, .0755), (-.004, .0745), (-.06, .0745), (-.06, .0668)], role="detail")
    wall(p, "cap-foot", b, "straw", .1035, [(.045, .1066), (.108, .1062)], role="texture")
    for i, a in enumerate((100, 215, 330)):
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        p.add(stroke(f"cap-strap-{i}", b, BAND, "neutral-tint", (.18, .084 * s, .084 * c), (.297, .08 * s, .08 * c), .007, .006, role="detail", tone=.58))
    spin(p, "cap-hood", b, "steel", [(.275, .15), (.3, .0945), (.326, .034), (.34, .003), (.331, .003), (.318, .033), (.292, .092), (.268, .148), (.275, .15)])
    spin(p, "cap-bloom", b, "straw", [(.2895, .12), (.303, .0905), (.3275, .036), (.326, .034), (.3, .0905), (.287, .12), (.2895, .12)], role="texture")
    skin(p, "cap-hood-shade", b, "cool", [[(u + d, r * math.sin(math.radians(a)), r * math.cos(math.radians(a))) for d, r, u in ((.007, .142, .2785), (.007, q, .2785 + (.142 - q) * .45), (-.003, q, .2785 + (.142 - q) * .45), (-.003, .142, .2785))] for a, q in ((172, .125), (196, .085), (222, .06), (248, .075), (272, .12))], role="texture")


def console50(p):
    b = "console"
    lay(p, "e", "console-arm-r", b, "steel", "w", [(-.155, 0, K), (0, .001), (.13, 0, K), (.13, -.03, K), (.005, -.163), (-.125, -.3, K), (-.155, -.3, K), (-.157, -.14)], -.134, -.122, paper=1)
    lay(p, "fp", "console-arm-r", b, "steel", "w", [(-.155, 0, K), (.13, 0, K), (.13, -.03, K), (-.125, -.3, K), (-.155, -.3, K)], -.134, -.122)
    lay(p, "fp", "console-arm-l", b, "steel", "w", [(-.155, 0, K), (.13, 0, K), (.13, -.03, K), (-.125, -.3, K), (-.155, -.3, K)], .122, .134)
    lay(p, "e", "console-arm-touch", b, "dim", "w", [(-.15, -.02, K), (-.06, -.03), (.02, -.05), (-.05, -.13), (-.128, -.29, K), (-.15, -.294, K), (-.135, -.15)], -.135, -.122, role="texture", up=1)
    lay(p, "ep", "console-plate", b, "dim", "w", quad(-.155, .13, -.012, .002), -.13, .13, up=2)
    lay(p, "f", "console-plate", b, "steel", "v", quad(-.155, .13, -.13, .13, (.002, .001, -.002, 0)), -.012, .002)
    lay(p, "f", "console-plate-touch", b, "dim", "v", [(-.15, -.02), (-.15, .126, K), (.1, .126, K), (.02, .09), (-.08, .06)], -.012, .002, role="texture", up=1)
    lay(p, "ep", "console-stub", b, "steel", "w", quad(-.105, .105, 0, .06, (0, .001, 0, -.001)), -.105, .105, up=1)
    lay(p, "e", "console-stub-shade", b, "dim", "w", [(-.101, .004, K), (-.101, .045, K), (-.03, .045), (-.02, .01)], -.105, .105, role="texture", up=2)
    lay(p, "e", "console-band", b, "band", "w", quad(-.113, .113, .045, .075, (.001, 0, -.001, 0)), -.113, .113, role="texture", up=3)
    hoops(p, "console-stub", b, "steel", 0, .06, [.105, .1042, .1055, .1046, .1052], [.095, .0945, .0955], "f", "v", role="body", up=1)
    hoops(p, "console-band", b, "band", .045, .075, [.113, .1124, .1135, .1126], [.102, .1015, .1025], "fp", "v", up=3)
    lay(p, "efp", "console-drain", b, "soot", "v", ring(0, 0, [.014, .0135, .0145, .0138]), -.05, -.003, role="texture")
    brick(p, "console-plate", b, "steel", (-.155, -.006, -.13), (.13, 0, .13))
    for side, w in (("r", -.134), ("l", .122)):
        carve(p, f"console-arm-{side}", b, "steel", "w", [(-.155, 0, K), (.13, 0, K), (.13, -.03, K), (-.125, -.3, K), (-.155, -.3, K)], w, w + .012)
    carve(p, "console-arm-touch", b, "cool", "w", [(-.15, -.02, K), (-.06, -.03), (.02, -.05), (-.05, -.13), (-.128, -.29, K), (-.15, -.294, K), (-.135, -.15)], .13, .139, "texture")
    carve(p, "console-plate-touch", b, "cool", "v", [(-.15, -.02), (-.15, .118, K), (.1, .118, K), (.02, .09), (-.08, .06)], -.011, -.004, "texture")
    wall(p, "console-stub", b, "steel", .0945, [(0, .1045), (.06, .105)], "v")
    wall(p, "console-band", b, "band", .1035, [(.045, .1125), (.06, .1135), (.075, .1125)], "v", role="detail")
    wall(p, "console-drain", b, "soot", .008, [(-.05, .014), (-.003, .014)], "v", role="detail")


def tube100(p, b, end, low, high, shade, bloom, cool=None, sheet=0):
    """🧪 A run at 1:100: one bloom, one pooled touch, a broad band and a thick ring end-on."""
    for view, sweep, lo in (("e", "w", -.105), ("p", "v", -.08)):
        if view == "p": lay(p, view, f"{b}-spigot", b, "soot", sweep, quad(-.06, .005, -.074, .074, (.003, 0, -.003, .004)), lo * .7, .074, role="texture")
        else: tip(p, b, -.06, .005, .074)
        lay(p, view, f"{b}-shell", b, "steel", sweep, plank(0, end, -.105, .105, low, high), lo, .105, up=1, paper=sheet)
        lay(p, view, f"{b}-bloom", b, "straw", sweep, [(end - .015, -.1, K), (end - .015, .1, K), (bloom[0], .098, K), (bloom[1], .01), (bloom[2], -.099, K)], lo, .105, role="texture", up=2)
        lay(p, view, f"{b}-shade", b, "dim", sweep, shade, lo, .105, role="texture", up=3)
        if cool: lay(p, view, f"{b}-cool", b, "cool", sweep, cool, lo, .105, role="texture", up=4)
        lay(p, view, f"{b}-band", b, "band", sweep, quad(end - .016, end + .015, -.113, .113, (0, .002, 0, -.002)), lo, .113, role="texture", up=5)
    hoops(p, f"{b}-spigot", b, "soot", -.06, 0, [.074, .0745, .074, .073, .0728, .0733], [.06, .0615, .062, .0605, .059, .0592])
    hoops(p, f"{b}-shell", b, "steel", 0, end, [.105, .1056, .1054, .1045, .1036, .104], [.0738, .0745, .0738, .0726, .0724, .073], role="body", up=1)
    hoops(p, f"{b}-bloom", b, "straw", bloom[1], end - .016, [.1066, .107, .1068, .1064, .1062, .1063], [.077, .078, .0772, .076, .075, .0758], up=2)
    lay(p, "f", f"{b}-core", b, "soot", "u", [*arc(0, 0, [(240, .07), (275, .071), (310, .0705), (345, .071), (382, .07)]), *arc(0, 0, [(356, .054), (320, .044), (280, .05)])], .0, .013, role="texture", up=3)
    lay(p, "f", f"{b}-shade", b, "dim", "u", [*arc(0, 0, [(76, .1092), (100, .1097), (134, .1097), (168, .1092)]), *arc(0, 0, [(148, .08), (104, .078)])], .004, end - .03, role="texture", up=3)
    hoops(p, f"{b}-band", b, "band", end - .015, end + .015, [.113, .1138, .1134, .1124, .112, .1122], [.096, .097, .0964, .0952, .0946, .095], up=5)
    wall(p, f"{b}-shell", b, "steel", .0735, [(0, .104), (end * .4, .1058), (end, .105)])
    spin(p, f"{b}-liner", b, "soot", [(-.06, .06), (end + .001, .062), (end + .001, .075), (.004, .075), (-.004, .074), (-.06, .074), (-.06, .06)], role="detail")
    wall(p, f"{b}-band", b, "band", .1035, [(end - .015, .113), (end + .015, .113)], role="detail")
    wall(p, f"{b}-bloom", b, "straw", .103, [(bloom[1], .107), (end - .015, .108)], role="texture")


def s100(p):
    tube100(p, "pipe-1", .94, (.003, -.003), (-.004, .002), [(.08, -.085), (.4, -.1), (.8, -.099), (.79, -.035), (.52, -.05), (.26, -.06)], (.83, .815, .84), [(.15, .04), (.42, .062), (.74, .048), (.45, .036)], 1)
    tube100(p, "pipe-3", .94, (-.003, .002), (.003, -.004), [(.12, -.09), (.5, -.1), (.79, -.098), (.8, -.05), (.62, -.03), (.32, -.052)], (.82, .84, .826), [(.1, .05), (.32, .066), (.6, .052), (.35, .04)], 1)
    tube100(p, "pipe-2", .94, (.002, .003), (-.002, -.003), [(.2, -.09), (.5, -.1), (.8, -.098), (.78, -.045), (.45, -.06)], (.84, .825, .82), [(.1, .062), (.4, .072), (.7, .055), (.4, .046)])
    tube100(p, "pipe-4", .94, (-.002, .003), (.003, -.002), [(.1, -.092), (.5, -.1), (.8, -.098), (.75, -.055), (.35, -.048)], (.825, .835, .83))
    tube100(p, "pipe-5", .94, (.003, 0), (-.003, .003), [(.15, -.092), (.5, -.1), (.8, -.098), (.8, -.04), (.5, -.062)], (.835, .82, .838))
    tube100(p, "tee", .5, (.002,), (0,), [(.05, -.09), (.24, -.1), (.38, -.098), (.37, -.05), (.2, -.062)], (.4, .39, .405))
    for b, rows in (("pipe-1", ((.1, 184, 214), (.45, 172, 238), (.8, 178, 240))), ("pipe-3", ((.08, 180, 228), (.5, 184, 238), (.8, 166, 238))), ("pipe-2", ((.12, 118, 132), (.5, 108, 138), (.78, 116, 130))), ("pipe-4", ((.2, 190, 226), (.75, 186, 236))), ("pipe-5", ((.1, -42, -6), (.5, -54, 6), (.8, -46, 12))), ("tee", ((.05, -46, -6), (.2, -54, 0), (.38, -50, 10)))):
        glove(p, f"{b}-shade", b, "cool", [(*q, .1055) for q in rows], .009, cells=5)
    lay(p, "e", "pipe-1-ghost", "pipe-1", "ghost", "w", [(.37, -.036, K), (.51, -.034, K), (.515, .034, K), (.44, .03), (.368, .036, K)], -.105, -.09, role="texture", up=5)
    lay(p, "e", "pipe-3-scratch", "pipe-3", "scratch", "w", [(.4, -.012), (.52, .004), (.62, .008), (.5, .014)], -.105, -.09, role="texture", up=6)
    glove(p, "pipe-1-ghost", "pipe-1", "ghost", ((.37, 162, 197, .105), (.51, 161, 198, .105)), .013, cells=4)
    tip(p, "tee", .25, .295, .074, branch=True)
    lay(p, "e", "branch", "tee", "steel", "w", [(.145, .08, K), (.142, .17), (.146, .255, K), (.355, .255, K), (.358, .16), (.355, .08, K)], -.105, .105, up=1, paper=1)
    lay(p, "e", "branch-bloom", "tee", "straw", "w", [(.15, .138, K), (.25, .128), (.351, .142, K), (.351, .24, K), (.15, .24, K)], -.105, .105, role="texture", up=2)
    lay(p, "e", "branch-shade", "tee", "dim", "w", [(.28, .11), (.351, .112, K), (.351, .24, K), (.31, .19)], -.105, .105, role="texture", up=3)
    lay(p, "e", "branch-band", "tee", "band", "w", quad(.137, .363, .24, .27, (.002, 0, -.002, 0)), -.113, .113, role="texture", up=5)
    lay(p, "f", "branch-spigot", "tee", "soot", "u", quad(.25, .295, -.074, .074, (0, .002, 0, -.002)), .176, .324, role="texture")
    lay(p, "f", "branch", "tee", "steel", "u", [(.0, -.105, K), (.15, -.108), (.255, -.105, K), (.255, .105, K), (.14, .107), (0, .105, K), (.06, 0)], .145, .355, up=1)
    lay(p, "f", "branch-bloom", "tee", "straw", "u", [(.138, -.1, K), (.128, 0), (.142, .1, K), (.24, .1, K), (.24, -.1, K)], .145, .355, role="texture", up=2)
    lay(p, "f", "branch-shade", "tee", "dim", "u", [(.08, .05), (.08, .1, K), (.24, .1, K), (.18, .055)], .145, .355, role="texture", up=3)
    lay(p, "f", "branch-band", "tee", "band", "u", quad(.24, .27, -.113, .113, (0, .002, 0, -.002)), .137, .363, role="texture", up=5)
    hoops(p, "branch", "tee", "steel", .08, .255, [.105, .1035, .1056, .104, .1052], None, "p", "v", (.25, 0), "body", 1, 1)
    hoops(p, "branch-band", "tee", "band", .24, .27, [.113, .112, .1138, .1125], [.094, .0955, .093, .095], "p", "v", (.25, 0), up=3)
    hoops(p, "branch-spigot", "tee", "soot", .255, .295, [.074, .0725, .0745, .073], None, "p", "v", (.25, 0), up=4)
    lay(p, "p", "branch-core", "tee", "core", "v", [(.2, .04), (.24, .06), (.28, .045), (.225, .02), (.19, -.015)], .28, .29, role="texture", up=5)
    wall(p, "branch", "tee", "steel", .0735, [(.077, .1045), (.255, .105)], "v", (.25, 0, 0))
    for side in (-1, 1):
        carve(p, f"branch-cheek-{'l' if side > 0 else 'r'}", "tee", "steel", "v", [(.177, side * .075, K), (.205, side * .095), (.25, side * .105), (.295, side * .095), (.323, side * .075, K)], .002, .079)
    spin(p, "branch-liner", "tee", "soot", [(.0765, .06), (.295, .06), (.295, .074), (.0765, .075), (.0765, .06)], "v", (.25, 0, 0), "detail")
    wall(p, "branch-band", "tee", "band", .1035, [(.24, .113), (.27, .113)], "v", (.25, 0, 0), "detail")
    wall(p, "branch-bloom", "tee", "straw", .103, [(.13, .107), (.24, .108)], "v", (.25, 0, 0), "texture")
    glove(p, "branch-shade", "tee", "cool", ((.09, 98, 150, .107), (.17, 80, 162, .107), (.235, 96, 150, .107)), .009, .25, 5)
    b = "bend"
    lay(p, "e", "bend-spigot", b, "soot", "w", [(.33, .06, K), (.381, .107, K), (.274, .214, K), (.225, .165, K)], -.074, .074, role="texture")
    lay(p, "e", "bend", b, "steel", "w", [(0, -.105, K), (.1, -.105), (.21, -.077), (.359, .044, K), (.211, .192, K), (.13, .118), (0, .105, K)], -.105, .105, up=1, paper=1)
    lay(p, "e", "bend-shade", b, "dim", "w", [(.01, -.1), (.12, -.098), (.21, -.07), (.33, .03), (.2, -.02), (.09, -.055)], -.105, .105, role="texture", up=2)
    lay(p, "f", "bend-spigot", b, "soot", "v", [(.27, -.074, K), (.345, -.062), (.381, 0), (.345, .062), (.27, .074, K)], .065, .21, role="texture")
    lay(p, "f", "bend", b, "steel", "v", [(0, -.105, K), (.14, -.107), (.27, -.1), (.34, -.055), (.359, 0), (.338, .058), (.27, .1), (.13, .106), (0, .105, K)], -.105, .19, up=1, paper=1)
    lay(p, "f", "bend-shade", b, "dim", "v", [(.01, .03), (.01, .1, K), (.22, .1), (.31, .065), (.16, .045)], -.105, .19, role="texture", up=2)
    lay(p, "p", "bend", b, "steel", "u", [(-.105, 0), (-.075, -.075), (.01, -.106), (.118, -.105), (.178, -.065), (.192, 0), (.178, .065), (.118, .105), (.01, .105), (-.075, .075)], 0, .33, up=1, paper=1)
    lay(p, "p", "bend-shade", b, "dim", "u", [(-.1, -.02), (-.07, -.072), (.01, -.1), (.08, -.098), (-.02, -.05)], 0, .33, role="texture", up=2)
    lay(p, "p", "bend-spigot", b, "soot", "u", [(.106, 0), (.125, -.057), (.17, -.074), (.21, -.03), (.21, .03), (.17, .074), (.125, .057)], .25, .381, role="texture", up=3)
    path = [(0, 0, 0), (.08, 0, 0), (.16, .016, 22.5), (.2285, .0615, 45), (.285, .118, 45)]
    elbow(p, "bend", "steel", .032, 16, [(*q, .105) for q in path])
    elbow(p, "bend-liner", "soot", .014, 14, [*((*q, .075) for q in path), (.3275, .1605, 45, .074)], "detail")
    glove(p, "bend-shade", b, "cool", ((.01, -62, -10, .105), (.05, -72, 0, .105), (.09, -66, -8, .105)), .009, cells=5)
    b = "cap"
    upright(p, "cap-spigot", b, "soot", quad(-.06, .004, -.074, .074), .074, "texture")
    upright(p, "cap-collar", b, "steel", [(0, -.105, K), (.16, -.105, K), (.2, -.08, K), (.2, .08, K), (.16, .105, K), (0, .105, K), (.002, 0)], .105, up=1, paper=1)
    upright(p, "cap-foot", b, "straw", [(.045, -.101, K), (.052, 0), (.046, .101, K), (.115, .101, K), (.105, 0), (.112, -.101, K)], .105, "texture", 2)
    upright(p, "cap-shade", b, "dim", [(.005, .03), (.005, .1, K), (.155, .1, K), (.19, .075, K), (.1, .05)], .105, "texture", 3)
    for i, s in enumerate((-.08, .065)):
        upright(p, f"cap-strap-{i}", b, "band", quad(.196, .295, s, s + .016), .02, "texture", 60)
    upright(p, "cap-hood", b, "steel", [(.272, -.15, K), (.298, -.092), (.34, 0), (.296, .096), (.272, .15, K), (.268, 0)], .15, up=1, paper=1)
    upright(p, "cap-hood-shade", b, "dim", [(.275, .0), (.276, .14, K), (.32, .045), (.295, .045)], .15, "texture", 44)
    hoops(p, "cap-hood", b, "steel", .275, .34, [.15, .151, .1512, .1504, .1492, .1482, .148, .1488], None, "p", role="body", up=1, paper=1)
    hoops(p, "cap-bloom", b, "straw", .29, .34, [.118, .11, .121, .113], [.035, .042, .032], "p", up=2)
    lay(p, "p", "cap-hood-shade", b, "dim", "u", [*arc(0, 0, [(155, .143), (190, .145), (230, .143), (280, .143)]), *arc(0, 0, [(250, .085), (195, .075)])], .29, .34, role="texture", up=3)
    wall(p, "cap-collar", b, "steel", .0735, [(0, .105), (.16, .105), (.2, .08)])
    spin(p, "cap-liner", b, "soot", [(-.06, .06), (.202, .06), (.202, .0745), (.004, .0745), (-.06, .074), (-.06, .06)], role="detail")
    wall(p, "cap-foot", b, "straw", .103, [(.045, .1075), (.112, .107)], role="texture")
    for i, a in enumerate((100, 215, 330)):
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        p.add(stroke(f"cap-strap-{i}", b, BAND, "neutral-tint", (.18, .083 * s, .083 * c), (.29, .079 * s, .079 * c), .009, .008, role="detail", tone=.58))
    spin(p, "cap-hood", b, "steel", [(.275, .15), (.301, .092), (.34, .004), (.326, .004), (.288, .09), (.264, .147), (.275, .15)])
    skin(p, "cap-hood-shade", b, "cool", [[(u + d, r * math.sin(math.radians(a)), r * math.cos(math.radians(a))) for d, r, u in ((.01, .14, .2795), (.01, q, .2795 + (.14 - q) * .45), (-.003, q, .2795 + (.14 - q) * .45), (-.003, .14, .2795))] for a, q in ((175, .12), (215, .06), (250, .07), (275, .115))], role="texture")
    b = "console"
    arm = [(-.155, 0, K), (.13, 0, K), (.13, -.03, K), (0, -.168), (-.125, -.3, K), (-.155, -.3, K)]
    lay(p, "efp", "console-arm-r", b, "dim", "w", arm, -.137, -.117)
    lay(p, "fp", "console-arm-l", b, "dim", "w", arm, .117, .137)
    for side, w in (("r", -.137), ("l", .117)): carve(p, f"console-arm-{side}", b, "steel", "w", arm, w, w + .02)
    carve(p, "console-arm-touch", b, "cool", "w", [(-.148, -.02, K), (.02, -.05), (-.06, -.15), (-.13, -.285, K), (-.148, -.285, K)], .13, .146, "texture")
    lay(p, "f", "console-plate", b, "steel", "v", quad(-.155, .13, -.13, .13, (.003, .002, -.003, 0)), -.015, .002)
    lay(p, "ep", "console-stub", b, "steel", "w", quad(-.105, .105, 0, .06), -.105, .105, up=1)
    lay(p, "e", "console-band", b, "band", "w", quad(-.113, .113, .044, .075, (.002, 0, -.002, 0)), -.113, .113, role="texture", up=3)
    hoops(p, "console-stub", b, "dim", 0, .06, [.105, .103, .106, .104], None, "f", "v", up=1)
    hoops(p, "console-band", b, "band", .045, .075, [.113, .112, .1138, .1125], [.096, .095, .097], "fp", "v", up=3)
    brick(p, "console-plate", b, "steel", (-.155, -.015, -.13), (.13, 0, .13))
    wall(p, "console-stub", b, "steel", .08, [(0, .105), (.06, .105)], "v")
    wall(p, "console-band", b, "band", .1035, [(.045, .113), (.075, .113)], "v", role="detail")
    for b, sway in (("clamp-1", .002), ("clamp-2", -.002)):
        lay(p, "e", f"{b}-ring", b, "band", "w", quad(-.12, .12, 0, .037, (0, sway, 0, 0)), -.12, .12, role="texture")
        lay(p, "f", f"{b}-ring", b, "band", "u", quad(0, .037, -.12, .12, (0, sway, 0, 0)), -.12, .12, role="texture")
        hoops(p, f"{b}-ring", b, "band", 0, .04, [.12, .121, .1205, .119, .1183, .119], [.1, .1015, .099], "p", "v")
        lay(p, "efp", f"{b}-plate", b, "band", "v", quad(-.155, -.138, -.1, .1, (0, .002, 0, 0)), 0, .037, role="texture")
        lay(p, "efp", f"{b}-bar", b, "band", "v", quad(-.142, -.1, -.066, .066), 0, .037, role="texture", holes=[quad(-.137, -.09, -.048, .048)])
        wall(p, f"{b}-ring", b, "band", .1045, [(0, .1195), (.037, .1195)], "v")
        brick(p, f"{b}-plate", b, "band", (-.155, 0, -.1), (-.14, .037, .1))
        for side, w in (("r", -.0675), ("l", .0525)): brick(p, f"{b}-bar-{side}", b, "band", (-.142, .001, w), (-.09, .036, w + .015), role="detail")
    zs = (-.385, -.155, .075)
    for name, outline, lo, hi in (("low", notched(.144, .244, [], [(.299, z) for z in zs], .1065, 4, (.003, -.003)), .144, .244), ("top", notched(.354, .494, [(.299, z) for z in zs], [(.559, z) for z in zs], .1065, 4, (-.003, .003)), .354, .494)):
        lay(p, "f", f"yoke-{name}", "frames", "yoke", "u", outline, .95, 1.01)
        for i, (x, sway) in enumerate(((.28, .003), (.63, -.003), (.98, .002))):
            lay(p, "e", f"yoke-{name}-{i}", "frames", "yoke", "w", quad(x - .03, x + .03, lo, hi, (0, sway, 0, -sway)), -.5, .2, paper=1)
            carve(p, f"yoke-{name}-{i}", "frames", "yoke", "u", outline, x - .03, x + .03)
            lay(p, "e", f"yoke-{name}-touch-{i}", "frames", "yoke2", "w", [(x + .001, lo + .008), (x + .026, lo + .006, K), (x + .026, hi - .015, K), (x + .01 + sway, lo + .055)], -.508, -.49, role="texture", up=1, model=True)
            if name == "top": lay(p, "p", f"yoke-{i}", "frames", "yoke", "v", quad(x - .03, x + .03, -.5, .2, (0, sway, 0, -sway)), lo, hi)
    lay(p, "f", "yoke-low-touch", "frames", "yoke2", "u", [(.152, -.05), (.15, .192, K), (.23, .194, K), (.178, .1)], 1.005, 1.018, role="texture", up=1, model=True)
    lay(p, "f", "yoke-top-touch", "frames", "yoke2", "u", [(.41, .02), (.365, .16), (.36, .194, K), (.48, .194, K), (.425, .1)], 1.005, 1.018, role="texture", up=1, model=True)
    lay(p, "f", "yoke-check", "frames", "check", "u", [(.196, -.49), (.192, -.44), (.18, -.38), (.182, -.44)], 1.005, 1.019, role="texture", up=2, model=True)
    for j, z in enumerate((-.27, -.04)):
        lay(p, "f", f"rod-{j}", "frames", "rod", "u", quad(.144, .51, z - .01, z + .01), .97, .985, role="texture", up=-40)
        for i, x in enumerate((.28, .63, .98)):
            if not j: lay(p, "e", f"rod-{i}", "frames", "rod", "w", quad(x - .01, x + .01, .144, .51), -.276, -.03, role="texture")
            p.add(stroke(f"rod-{i}-{j}", "frames", ROD, "neutral-tint", (x, .152, z), (x, .502, z), .008, .008, role="detail", tone=.55))
    for i, (low, high) in enumerate((((.003, -.002), (0, .003)), ((-.003, .002), (.002, -.003)), ((0, .003), (.003, 0)), ((.002, 0), (-.003, .002)), ((.003, -.003), (0, -.002)), ((-.002, .003), (-.002, .003)), ((.002, -.002), (-.002, 0)))):
        z = -.5 + .1505 * i
        lay(p, "p", f"board-{i}", "pallet", "deck", "v", plank(0, 1.2, z, z + .097, low, high), .122, .144, model=True)
    lay(p, "f", "deck", "pallet", "deck", "u", plank(.1, .144, -.5, .5, (0,), (0,), (.002, -.002)), 0, 1.2)
    lay(p, "f", "deck-end-touch", "pallet", "deck2", "u", [(.104, 0), (.103, .495, K), (.138, .495, K), (.118, .25)], 1.195, 1.208, role="texture", up=2, model=True)
    lay(p, "e", "deck", "pallet", "deck", "w", plank(0, 1.2, .114, .144, (.002, -.002), (-.002, .002)), -.5, .5, up=1)
    lay(p, "e", "skid", "pallet", "deck", "w", plank(0, 1.2, 0, .028, (0, 0), (.002, -.002)), -.5, .5)
    lay(p, "e", "deck-touch", "pallet", "deck2", "w", [(.6, .117), (1.195, .117, K), (1.195, .138, K), (.9, .127)], -.508, -.49, role="texture", up=2, model=True)
    for i, (x, sway) in enumerate(((0, .003), (.5275, -.003), (1.055, .002))):
        lay(p, "e", f"block-{i}", "pallet", "deck", "w", quad(x, x + .145, .022, .12, (0, sway, 0, -sway)), -.5, .5)
        lay(p, "e", f"block-touch-{i}", "pallet", "deck2", "w", [(x + .04, .028), (x + .14, .028, K), (x + .14, .114, K), (x + .1 + sway, .06)], -.508, -.49, role="texture", up=1, model=True)
        lay(p, "p", f"cross-{i}", "pallet", "deck2", "v", quad(x, x + .145, -.5, .5, (sway, 0, -sway, 0)), .1, .122, role="texture")
        brick(p, f"cross-{i}", "pallet", "deck", (x, .1, -.5), (x + .145, .122, .5))
    for i, z in enumerate((-.5, -.05, .4)):
        lay(p, "f", f"block-{i}", "pallet", "deck", "u", quad(0, .1, z, z + .1, (0, .003, 0, -.002)), 0, 1.2)
        lay(p, "f", f"block-end-touch-{i}", "pallet", "deck2", "u", [(.006, z + .03), (.006, z + .096, K), (.095, z + .096, K), (.045, z + .068)], 1.195, 1.209, role="texture", up=1, model=True)
        brick(p, f"block-{i}", "pallet", "deck", (0, .022, z), (.145, .1, z + .1), .004, repeat=(3, (.5275, 0, 0)))
        brick(p, f"skid-{i}", "pallet", "deck", (0, 0, z), (1.2, .022, z + .1))
    lay(p, "p", "board-touch", "pallet", "deck2", "v", [(.3, .408), (.55, .406), (.82, .408), (.6, .44), (.42, .432)], .14, .151, role="texture", up=1, model=True)
    lay(p, "p", "deck-touch-low", "pallet", "deck2", "v", [(1.12, -.49), (1.195, -.495, K), (1.195, -.41, K), (1.15, -.43)], .14, .151, role="texture", up=1, model=True)
    p.s.ground(E_, "ground", "pallet", [(-.12, 0), (.5, .006), (1.36, .002), (1.5, -.02), (.9, -.05), (.2, -.042)])
    p.s.ground(F_, "ground", "pallet", [(-.58, 0), (.1, .006), (.66, .002), (.8, -.02), (.3, -.05), (-.36, -.042)])
    p.s.ground(P_, "ground", "pallet", [(1.17, .36), (1.29, .26), (1.32, -.25), (1.26, -.6), (.6, -.61), (.12, -.56), (.7, -.46), (1.15, -.44)])


def tube200(p, b, end, low, high, touch, bloom, sheet=0):
    """🧪 A run at 1:200: one wash, one loose touch, the bloom of the joint, the dark spigot."""
    for view, sweep, lo in (("e", "w", -.105), ("p", "v", -.08)):
        if view == "p": lay(p, view, f"{b}-spigot", b, "soot", sweep, quad(-.06, .008, -.073, .073), lo * .7, .074, role="texture")
        else: tip(p, b, -.06, .008, .073)
        lay(p, view, f"{b}-shell", b, "steel", sweep, plank(0, end, -.105, .105, low, high), lo, .105, up=1, paper=sheet)
        lay(p, view, f"{b}-bloom", b, "straw", sweep, [(end - .004, -.1, K), (end - .004, .1, K), (bloom[0], .098, K), (bloom[1], -.099, K)], lo, .105, role="texture", up=2)
        lay(p, view, f"{b}-shade", b, "cool", sweep, touch, lo, .105, role="texture", up=3)
    hoops(p, f"{b}-shell", b, "steel", 0, end, [.105, .1064, .1062, .1048, .1032, .1026, .1034], [.066, .068, .067, .0645, .063, .0642], role="body", up=1)
    hoops(p, f"{b}-bloom", b, "straw", bloom[0], end - .004, [.107, .1074, .1072, .1068, .1066, .1067], [.07, .072, .071, .0685, .067, .068], up=2)
    lay(p, "f", f"{b}-shade", b, "cool", "u", [*arc(0, 0, [(80, .108), (108, .1095), (140, .1095), (166, .108)]), *arc(0, 0, [(146, .084), (106, .082)])], .01, end - .04, role="texture", up=3)
    lay(p, "f", f"{b}-core", b, "soot", "u", [*arc(0, 0, [(230, .063), (270, .064), (310, .063), (355, .064), (396, .063)]), *arc(0, 0, [(356, .035), (315, .022), (270, .035)])], .0, .016, role="texture", up=3)
    wall(p, f"{b}-shell", b, "steel", .062, [(0, .103), (end * .5, .106), (end, .105)])
    spin(p, f"{b}-liner", b, "soot", [(-.06, .046), (end + .002, .046), (end + .002, .07), (-.06, .073), (-.06, .046)], role="detail")
    wall(p, f"{b}-bloom", b, "straw", .1, [(bloom[0], .108), (end - .002, .11)], role="texture")


def s200(p):
    tube200(p, "pipe-1", .94, (.005,), (-.005,), [(.06, -.07), (.4, -.095), (.76, -.092), (.7, -.035), (.35, -.03)], (.78, .81), 1)
    tube200(p, "pipe-3", .94, (-.004,), (.005,), [(.12, -.08), (.5, -.096), (.78, -.09), (.75, -.02), (.45, -.045)], (.81, .785), 1)
    tube200(p, "pipe-2", .94, (.004,), (.004,), [(.2, -.085), (.55, -.095), (.77, -.09), (.6, -.03)], (.8, .775))
    tube200(p, "pipe-4", .94, (-.005,), (-.003,), [(.1, -.085), (.45, -.095), (.76, -.09), (.5, -.035)], (.785, .8))
    tube200(p, "pipe-5", .94, (.003,), (-.005,), [(.15, -.08), (.5, -.095), (.77, -.09), (.65, -.025)], (.79, .81))
    tube200(p, "tee", .5, (.003,), (0,), [(.05, -.08), (.2, -.095), (.36, -.09), (.3, -.03)], (.39, .37))
    for b, rows in (("pipe-1", ((.08, 184, 222), (.45, 166, 240), (.76, 174, 236))), ("pipe-3", ((.1, 180, 230), (.45, 182, 240), (.77, 160, 236))), ("pipe-2", ((.15, 114, 134), (.5, 100, 140), (.76, 112, 130))), ("pipe-4", ((.2, 190, 230), (.7, 186, 236))), ("pipe-5", ((.1, -44, -4), (.45, -58, 8), (.76, -46, 14))), ("tee", ((.04, -48, -4), (.2, -58, 4), (.36, -50, 12)))):
        glove(p, f"{b}-shade", b, "cool", [(*q, .106) for q in rows], .014, cells=4)
    lay(p, "e", "branch", "tee", "steel", "w", [(.146, .08, K), (.14, .19), (.146, .294, K), (.354, .294, K), (.36, .18), (.354, .08, K)], -.105, .105, up=1, paper=1)
    lay(p, "e", "branch-rim", "tee", "soot", "w", quad(.15, .35, .262, .295), -.1, .1, role="texture", up=2)
    lay(p, "e", "branch-shade", "tee", "cool", "w", [(.27, .115), (.35, .12, K), (.35, .25, K), (.3, .22)], -.105, .105, role="texture", up=2)
    lay(p, "f", "branch", "tee", "steel", "u", [(0, -.105, K), (.18, -.11), (.294, -.105, K), (.294, .105, K), (.17, .109), (0, .105, K), (.05, 0)], .145, .355, up=1)
    lay(p, "f", "branch-rim", "tee", "soot", "u", quad(.262, .295, -.1, .1), .15, .35, role="texture", up=2)
    lay(p, "f", "branch-shade", "tee", "cool", "u", [(.09, .03), (.1, .1, K), (.25, .1, K), (.2, .05)], .145, .355, role="texture", up=2)
    hoops(p, "branch", "tee", "steel", .08, .295, [.105, .102, .106, .103], None, "p", "v", (.25, 0), "body", 1, 1)
    hoops(p, "branch-rim", "tee", "soot", .262, .295, [.07, .066, .072, .068], None, "p", "v", (.25, 0), up=3)
    wall(p, "branch", "tee", "steel", .062, [(.07, .104), (.295, .105)], "v", (.25, 0, 0))
    for side in (-1, 1):
        carve(p, f"branch-cheek-{'l' if side > 0 else 'r'}", "tee", "steel", "v", [(.177, side * .07, K), (.205, side * .094), (.25, side * .104), (.295, side * .094), (.323, side * .07, K)], .002, .079)
    spin(p, "branch-rim", "tee", "soot", [(.0765, .046), (.297, .046), (.297, .074), (.0765, .07), (.0765, .046)], "v", (.25, 0, 0), "detail")
    glove(p, "branch-shade", "tee", "cool", ((.1, 96, 150, .105), (.18, 76, 166, .105), (.26, 94, 150, .105)), .014, .25, 4)
    b = "bend"
    lay(p, "e", "bend", b, "steel", "w", [(0, -.105, K), (.12, -.1), (.24, -.06), (.4, .086, K), (.253, .232, K), (.13, .118), (0, .105, K)], -.105, .105, up=1, paper=1)
    lay(p, "e", "bend-shade", b, "cool", "w", [(.02, -.09), (.15, -.085), (.34, .05), (.2, 0), (.08, -.04)], -.105, .105, role="texture", up=2)
    lay(p, "e", "bend-rim", b, "soot", "w", [(.37, .057, K), (.4, .086, K), (.253, .232, K), (.224, .203, K)], -.1, .1, role="texture", up=3)
    lay(p, "f", "bend", b, "steel", "v", [(0, -.105, K), (.2, -.108), (.36, -.07), (.398, 0), (.36, .07), (.2, .107), (0, .105, K)], -.105, .23, up=1, paper=1)
    lay(p, "f", "bend-shade", b, "cool", "v", [(.02, .02), (.02, .098, K), (.24, .096), (.33, .05), (.16, .04)], -.105, .1, role="texture", up=2)
    lay(p, "p", "bend", b, "steel", "u", [(-.105, 0), (-.06, -.09), (.05, -.107), (.17, -.1), (.23, 0), (.17, .1), (.05, .106), (-.06, .09)], 0, .33, up=1, paper=1)
    lay(p, "p", "bend-rim", b, "soot", "u", ring(.16, 0, [.052, .066, .072, .06, .05, .062, .07, .064]), .25, .398, role="texture", up=3)
    path = [(0, 0, 0), (.08, 0, 0), (.16, .016, 22.5), (.2285, .0615, 45), (.327, .16, 45)]
    elbow(p, "bend", "steel", .043, 12, [(*q, .105) for q in path])
    elbow(p, "bend-rim", "soot", .024, 12, [(.09, .001, 2, .066), (.16, .016, 22.5, .066), (.2285, .0615, 45, .066), (.329, .162, 45, .07)], "detail")
    glove(p, "bend-shade", b, "cool", ((.01, -64, -10, .105), (.06, -78, 4, .105), (.1, -66, -6, .104)), .014, cells=4)
    b = "cap"
    upright(p, "cap-collar", b, "steel", [(-.06, -.076, K), (0, -.105, K), (.16, -.105, K), (.24, -.08, K), (.24, .08, K), (.16, .105, K), (0, .105, K), (-.06, .076, K)], .105, up=1, paper=1)
    upright(p, "cap-shade", b, "cool", [(.02, .02), (0, .1, K), (.15, .098, K), (.23, .074, K), (.12, .04)], .105, "texture", 3)
    upright(p, "cap-hood", b, "steel", [(.24, -.15, K), (.29, -.085), (.338, 0), (.29, .085), (.24, .15, K)], .15, up=1, paper=1)
    upright(p, "cap-hood-shade", b, "straw", [(.247, .13, K), (.29, .075), (.32, .01), (.27, .01), (.247, -.06)], .15, "texture", 44)
    hoops(p, "cap-hood", b, "steel", .24, .34, [.15, .1518, .152, .1505, .1485, .1472, .1475, .1488], None, "p", role="body", up=1, paper=1)
    lay(p, "p", "cap-hood-shade", b, "straw", "u", [*arc(0, 0, [(150, .135), (190, .138), (235, .135), (285, .136)]), *arc(0, 0, [(250, .05), (190, .04)])], .28, .34, role="texture", up=3)
    wall(p, "cap-collar", b, "steel", .062, [(0, .104), (.16, .105), (.17, .08), (.245, .078)])
    spin(p, "cap-spigot", b, "soot", [(-.06, .046), (.01, .046), (.01, .075), (-.06, .075), (-.06, .046)], role="detail")
    glove(p, "cap-shade", b, "cool", ((.01, 186, 262, .105), (.08, 172, 276, .105), (.15, 190, 258, .105)), .014, cells=5)
    spin(p, "cap-hood", b, "steel", [(.24, 0), (.24, .15), (.292, .083), (.34, 0)])
    skin(p, "cap-hood-shade", b, "straw", [[(u + d, r * math.sin(math.radians(a)), r * math.cos(math.radians(a))) for d, r, u in ((.016, .132, .254), (.016, q, .254 + (.132 - q) * .7), (-.003, q, .254 + (.132 - q) * .7), (-.003, .132, .254))] for a, q in ((165, .11), (205, .05), (250, .05), (285, .1))], role="texture")
    b = "console"
    arm = [(-.155, .0, K), (.13, 0, K), (.13, -.04, K), (0, -.175), (-.115, -.3, K), (-.155, -.3, K)]
    lay(p, "efp", "console-arm-r", b, "dim", "w", arm, -.13, -.09)
    lay(p, "fp", "console-arm-l", b, "dim", "w", arm, .09, .13)
    lay(p, "f", "console-plate", b, "steel", "v", quad(-.155, .13, -.13, .13, (.005, 0, -.004, 0)), -.03, 0)
    lay(p, "ep", "console-stub", b, "steel", "w", quad(-.105, .105, 0, .06), -.105, .105)
    hoops(p, "console-stub", b, "dim", 0, .06, [.105, .102, .106], None, "f", "v", up=1)
    for side, w in (("r", -.13), ("l", .1)): carve(p, f"console-arm-{side}", b, "steel", "w", arm, w, w + .03)
    carve(p, "console-arm-touch", b, "cool", "w", [(-.145, -.04, K), (.01, -.06), (-.06, -.16), (-.125, -.275, K), (-.145, -.275, K)], .12, .145, "texture")
    brick(p, "console-plate", b, "steel", (-.155, -.03, -.13), (.13, 0, .13))
    wall(p, "console-stub", b, "steel", .062, [(0, .105), (.06, .105)], "v")
    for b in ("clamp-1", "clamp-2"):
        lay(p, "e", f"{b}-ring", b, "band", "w", quad(-.135, .135, 0, .035), -.135, .135, role="texture")
        lay(p, "f", f"{b}-ring", b, "band", "u", quad(0, .035, -.135, .135), -.135, .135, role="texture")
        hoops(p, f"{b}-ring", b, "band", 0, .035, [.135, .137, .136, .133, .131, .1325], [.103, .105, .104, .101, .1, .1012], "p", "v")
        lay(p, "efp", f"{b}-plate", b, "band", "v", quad(-.155, -.115, -.1, .1), 0, .035, role="texture")
        wall(p, f"{b}-ring", b, "band", .106, [(0, .134), (.036, .134)], "v")
        brick(p, f"{b}-plate", b, "band", (-.155, 0, -.1), (-.115, .036, .1))
    zs = (-.385, -.155, .075)
    for name, outline, lo, hi in (("low", notched(.144, .244, [], [(.299, z) for z in zs], .107, 4, (.005, -.004)), .144, .244), ("top", notched(.354, .494, [(.299, z) for z in zs], [(.559, z) for z in zs], .107, 4, (-.004, .005)), .354, .494)):
        lay(p, "f", f"yoke-{name}", "frames", "yoke", "u", outline, .95, 1.01)
        for i, x in enumerate((.28, .63, .98)):
            lay(p, "e", f"yoke-{name}-{i}", "frames", "yoke2", "w", quad(x - .032, x + .032, lo, hi, (0, .004 - .003 * i, 0, .003)), -.5, .2, role="texture")
            carve(p, f"yoke-{name}-{i}", "frames", "yoke", "u", outline, x - .03, x + .03)
            if name == "top": lay(p, "p", f"yoke-{i}", "frames", "yoke2", "v", quad(x - .032, x + .032, -.5, .2, (0, .004, 0, -.003)), lo, hi, role="texture")
    lay(p, "f", "yoke-touch", "frames", "yoke2", "u", [(.43, -.02), (.385, .12), (.364, .192, K), (.475, .192, K), (.45, .1)], 1.005, 1.026, role="texture", up=1, model=True)
    lay(p, "f", "yoke-touch-low", "frames", "yoke2", "u", [(.155, -.1), (.152, .19, K), (.225, .192, K), (.185, .1)], 1.005, 1.026, role="texture", up=1, model=True)
    for j, z in enumerate((-.27, -.04)):
        lay(p, "f", f"rod-{j}", "frames", "rod", "u", quad(.144, .506, z - .012, z + .012, (0, .002, 0, -.002)), .97, .985, role="texture", up=-40)
        for i, x in enumerate((.28, .63, .98)):
            if not j: lay(p, "e", f"rod-{i}", "frames", "rod", "w", quad(x - .012, x + .012, .144, .506, (0, .002 - .002 * i, 0, .002)), -.282, -.028, role="texture")
            p.add(stroke(f"rod-{i}-{j}", "frames", ROD, "neutral-tint", (x, .155, z), (x, .5, z), .012, .012, role="detail", tone=.55))
    lay(p, "e", "pallet", "pallet", "deck", "w", [(0, 0, K), (1.2, 0, K), (1.2, .144, K), (.6, .147), (0, .144, K)], -.5, .5, holes=[quad(.15, .52, .05, .105, (0, .004, 0, -.003)), quad(.68, 1.05, .05, .105, (0, -.003, 0, .004))])
    lay(p, "e", "pallet-touch", "pallet", "deck2", "w", [(.55, .115), (1.06, .115), (1.06, .03), (1.19, .015, K), (1.19, .13, K), (.9, .135)], -.515, -.49, role="texture", up=1, model=True)
    lay(p, "f", "pallet", "pallet", "deck", "u", [(0, -.5, K), (.144, -.5, K), (.147, 0), (.144, .5, K), (0, .5, K), (0, .4, K), (.08, .39, K), (.08, .06, K), (0, .05, K), (0, -.05, K), (.08, -.06, K), (.08, -.39, K), (0, -.4, K)], 0, 1.2)
    lay(p, "f", "pallet-end-touch", "pallet", "deck2", "u", [(.095, .05), (.09, .41), (.015, .43), (.012, .49, K), (.13, .49, K), (.12, .28)], 1.19, 1.215, role="texture", up=1, model=True)
    for name, z0, z1, sway in (("r", -.5, -.25, .005), ("c", -.2, .2, -.005), ("l", .25, .5, .004)):
        lay(p, "p", f"deck-{name}", "pallet", "deck", "v", quad(0, 1.2, z0, z1, (sway, 0, -sway, 0)), .114, .144, model=True)
    lay(p, "p", "deck-gap", "pallet", "deck2", "v", quad(0, 1.2, -.26, .26), .084, .114, role="texture")
    lay(p, "p", "board-touch", "pallet", "deck2", "v", [(.3, .27), (.6, .26), (.85, .3), (.6, .35), (.42, .33)], .14, .16, role="texture", up=1, model=True)
    for i, x in enumerate((0, .5275, 1.055)): brick(p, f"cross-{i}", "pallet", "deck", (x, .084, -.5), (x + .145, .114, .5))
    for i, z in enumerate((-.5, -.05, .4)): brick(p, f"runner-{i}", "pallet", "deck", (0, 0, z), (1.2, .084, z + .1))
    p.s.ground(E_, "ground", "pallet", [(-.16, 0), (.5, .01), (1.45, 0), (1.6, -.04), (.8, -.1), (.1, -.08)])
    p.s.ground(F_, "ground", "pallet", [(-.62, 0), (.1, .01), (.75, 0), (.95, -.04), (.2, -.1), (-.4, -.08)])
    p.s.ground(P_, "ground", "pallet", [(1.16, .3), (1.33, .2), (1.36, -.4), (1.2, -.66), (.5, -.64), (.8, -.45), (1.15, -.42)])


def s500(p):
    for b, end, low, high, ink in (("pipe-1", .94, .012, -.012, "texture"), ("pipe-2", .94, -.01, .01, "texture"), ("pipe-3", .94, .01, .012, "texture"), ("pipe-4", .94, -.012, .01, "texture"), ("pipe-5", .94, .012, .012, "texture"), ("tee", .5, .01, 0, "texture")):
        for view, sweep in (("e", "w"), ("p", "v")):
            lay(p, view, f"{b}-shell", b, "cool", sweep, plank(-.06, end, -.105, .105, (low,), (high,)), -.105, .105, role=ink, up=1, paper=1 if b in ("pipe-1", "pipe-3") else 0)
        lay(p, "f", f"{b}-shell", b, "cool", "u", ring(0, 0, [.105, .1075, .107, .104, .1005, .1, .1025]), 0, end, role="texture", up=1)
        lay(p, "f", f"{b}-drop", b, "soot", "u", ring(.004, -.004, [.06, .052, .064, .056]), end - .1, end, role="texture", up=2)
        spin(p, f"{b}-shell", b, "cool", [(-.06, 0), (-.06, .074), (0, .076), (.002, .104), (end * .5, .108), (end, .105), (end, 0)])
        spin(p, f"{b}-drop", b, "soot", [(end - .01, 0), (end - .01, .066), (end + .012, .06), (end + .012, 0)], role="texture")
    lay(p, "e", "pipe-1-drop", "pipe-1", "band", "w", [(.42, -.085), (.75, -.095), (.93, -.09, K), (.93, -.01), (.7, -.03)], -.105, .1, role="texture", up=3)
    lay(p, "e", "pipe-3-drop", "pipe-3", "band", "w", [(.3, -.08), (.7, -.095), (.93, -.09, K), (.93, .0), (.6, -.03)], -.105, .1, role="texture", up=3)
    lay(p, "p", "pipe-1-drop", "pipe-1", "band", "v", [(.42, -.085), (.75, -.095), (.93, -.09, K), (.93, -.02), (.7, -.03)], .0, .105, role="texture", up=3)
    lay(p, "e", "pipe-1-light", "pipe-1", "steel", "w", [(.02, .03), (.3, .07), (.72, .062), (.86, .03), (.5, .005)], -.105, .1, role="texture", up=2)
    lay(p, "e", "pipe-3-light", "pipe-3", "steel", "w", [(.0, .01), (.26, .045), (.6, .055), (.8, .025), (.4, -.01)], -.105, .1, role="texture", up=2)
    lay(p, "p", "pipe-1-light", "pipe-1", "steel", "v", [(.05, .02), (.35, .07), (.75, .06), (.88, .02), (.5, .0)], 0, .105, role="texture", up=2)
    lay(p, "p", "pipe-2-light", "pipe-2", "steel", "v", [(.0, .0), (.3, .06), (.65, .066), (.85, .01), (.45, -.03)], 0, .105, role="texture", up=2)
    for b, rows in (("pipe-1", ((.1, 170, 214), (.5, 150, 236), (.9, 160, 240))), ("pipe-3", ((.05, 176, 220), (.5, 160, 240), (.9, 150, 236))), ("pipe-5", ((.1, -40, 0), (.5, -58, 16), (.9, -50, 20)))):
        glove(p, f"{b}-shade", b, "band", [(*q, .104) for q in rows], .03, cells=4)
    lay(p, "e", "branch", "tee", "cool", "w", [(.146, .08, K), (.14, .2), (.146, .295, K), (.354, .295, K), (.36, .2), (.354, .08, K)], -.105, .105, role="texture", up=1)
    lay(p, "f", "branch", "tee", "cool", "u", [(.07, -.1, K), (.2, -.112), (.295, -.105, K), (.295, .105, K), (.2, .11), (.07, .1, K)], .145, .355, role="texture", up=1)
    hoops(p, "branch", "tee", "cool", 0, .295, [.105, .1, .107, .102], None, "p", "v", (.25, 0), up=2, paper=1)
    hoops(p, "branch-drop", "tee", "soot", .2, .295, [.066, .06, .07, .062], None, "p", "v", (.25, 0), up=3)
    spin(p, "branch", "tee", "cool", [(.02, 0), (.02, .1), (.18, .107), (.293, .105), (.293, 0)], "v", (.25, 0, 0))
    spin(p, "branch-drop", "tee", "soot", [(.28, 0), (.28, .07), (.3, .064), (.3, 0)], "v", (.25, 0, 0), "texture")
    glove(p, "branch-shade", "tee", "band", ((.11, 80, 160, .104), (.27, 60, 180, .105)), .03, .25, 4)
    b = "bend"
    lay(p, "e", "bend", b, "cool", "w", [(0, -.105, K), (.14, -.1), (.4, .086, K), (.253, .232, K), (.12, .115), (0, .105, K)], -.105, .105, role="texture")
    lay(p, "f", "bend", b, "cool", "v", [(0, -.105, K), (.2, -.112), (.37, -.06), (.37, .06), (.2, .11), (0, .105, K)], -.105, .23, role="texture")
    lay(p, "p", "bend", b, "cool", "u", [(-.105, 0), (-.03, -.105), (.15, -.102), (.232, 0), (.15, .103), (-.03, .105)], 0, .33, role="texture")
    lay(p, "p", "bend-drop", b, "soot", "u", ring(.16, 0, [.055, .064, .05, .068]), .2, .398, role="texture", up=2)
    elbow(p, "bend", "cool", 0, 10, [(0, 0, 0, .105), (.08, 0, 0, .105), (.1862, .0288, 30, .106), (.327, .16, 45, .105)])
    elbow(p, "bend-drop", "soot", 0, 10, [(.31, .143, 45, .07), (.336, .169, 45, .064)], "texture")
    b = "cap"
    upright(p, "cap-collar", b, "cool", [(-.06, -.08, K), (0, -.105, K), (.22, -.1, K), (.22, .1, K), (0, .105, K), (-.06, .08, K)], .105, "texture")
    upright(p, "cap-hood", b, "straw", [(.2, -.15, K), (.25, -.15), (.3, -.075), (.338, 0), (.3, .075), (.25, .15), (.2, .15, K)], .15, "texture", up=1)
    hoops(p, "cap-hood", b, "straw", .2, .34, [.15, .153, .1525, .149, .1455, .145, .147], None, "p", up=1)
    lay(p, "p", "cap-drop", b, "amber", "u", [*arc(0, 0, [(165, .125), (215, .13), (275, .125)]), *arc(0, 0, [(245, .03)])], .3, .34, role="texture", up=2)
    spin(p, "cap-collar", b, "cool", [(-.06, 0), (-.06, .076), (0, .104), (.23, .104), (.23, 0)])
    spin(p, "cap-hood", b, "straw", [(.2, 0), (.2, .148), (.25, .15), (.3, .076), (.34, 0)])
    glove(p, "cap-shade", b, "band", ((.02, 180, 260, .104), (.1, 160, 280, .104), (.18, 180, 260, .104)), .03, cells=4)
    lay(p, "ep", "console", "console", "cool", "w", [(-.155, .06, K), (.13, .06, K), (.13, -.075, K), (0, -.2), (-.08, -.3, K), (-.155, -.3, K)], -.13, .13, role="texture", model=True)
    lay(p, "f", "console", "console", "cool", "v", quad(-.155, .13, -.13, .13), -.2, .06, role="texture")
    carve(p, "console-shade", "console", "band", "w", [(-.14, .04, K), (0, .03), (.05, -.05), (-.08, -.2), (-.14, -.27, K)], .11, .16, "texture")
    for b in ("clamp-1", "clamp-2"):
        lay(p, "efp", f"{b}-plate", b, "band", "v", quad(-.175, -.08, -.1, .1), 0, .075, role="texture", model=True)
    for name, lo, hi in (("low", .144, .244), ("top", .354, .494)):
        lay(p, "f", f"yoke-{name}", "frames", "yoke2", "u", quad(lo, hi, -.5, .2, (.004, 0, -.004, 0)), .94, 1.02, role="texture")
        for i, x in enumerate((.28, .63, .98)):
            lay(p, "e", f"yoke-{name}-{i}", "frames", "yoke2", "w", quad(x - .04, x + .04, lo, hi), -.5, .2, role="texture")
            brick(p, f"yoke-{name}-{i}", "frames", "yoke", (x - .04, lo, -.5), (x + .04, hi, .2), .008)
            if name == "top": lay(p, "p", f"yoke-{i}", "frames", "yoke2", "v", quad(x - .04, x + .04, -.5, .2), lo, hi, role="texture")
    for j, z in enumerate((-.27, -.04)):
        lay(p, "f", f"rod-{j}", "frames", "rod", "u", quad(.144, .5, z - .025, z + .025), .97, .985, role="texture", up=-40)
        for i, x in enumerate((.28, .63, .98)):
            if not j: lay(p, "e", f"rod-{i}", "frames", "rod", "w", quad(x - .025, x + .025, .144, .5), -.295, -.015, role="texture")
            p.add(stroke(f"rod-{i}-{j}", "frames", ROD, "neutral-tint", (x, .17, z), (x, .475, z), .025, .025, role="detail", tone=.55))
    lay(p, "e", "pallet", "pallet", "deck", "w", [(0, 0, K), (.6, -.0), (1.2, 0, K), (1.2, .144, K), (.6, .155), (0, .144, K)], -.5, .5)
    lay(p, "e", "pallet-drop", "pallet", "deck2", "w", [(.5, .02), (1.18, .02, K), (1.18, .13, K), (.85, .08)], -.53, -.49, role="texture", up=1, model=True)
    lay(p, "f", "pallet", "pallet", "deck", "u", [(0, -.5, K), (.144, -.5, K), (.152, 0), (.144, .5, K), (0, .5, K)], 0, 1.2)
    lay(p, "f", "pallet-end-drop", "pallet", "deck2", "u", [(.02, -.05), (.02, .48, K), (.13, .48, K), (.08, .2)], 1.19, 1.23, role="texture", up=1, model=True)
    lay(p, "p", "pallet", "pallet", "deck", "v", [(0, -.5, K), (.6, -.49), (1.2, -.5, K), (1.19, 0), (1.2, .5, K), (.6, .49), (0, .5, K), (.01, 0)], 0, .144, model=True)
    p.s.ground(E_, "ground", "pallet", [(-.3, 0), (.6, .02), (1.75, -.05), (.9, -.2), (0, -.17)])
    p.s.ground(F_, "ground", "pallet", [(-.75, 0), (.1, .02), (1.1, -.05), (.3, -.2), (-.45, -.17)])
    p.s.ground(P_, "ground", "pallet", [(1.15, .25), (1.45, .05), (1.42, -.6), (.7, -.72), (.9, -.45)])


SHEETS = [
    (50, s50,
     [("Two rows of sooty double rings between notched sienna yokes; from the side bare-paper tubes with one cool reflection, a pale touch pooling low and a heat bloom from straw to blue at every joint; branch, bend, console and mushroom cap behind.", "Zwei Reihen rußiger Doppelringe zwischen ausgeklinkten sienafarbenen Jochen; von der Seite Rohre aus blankem Papier mit einem kühlen Reflex, einem hellen Tupfer unten und Anlauffarben von Strohgelb nach Blau an jedem Stoß; dahinter Abzweig, Bogen, Konsole und Pilzhaube."),
      ("Bands painted 30 mm long and 11 mm thick, console sheets 12 mm, rods 14 mm wide.", "Klemmbänder 30 mm lang und 11 mm dick gemalt, Konsolenbleche 12 mm, Stangen 14 mm breit."),
      ("The yokes behind the front one are not drawn from ahead, the far console arm not from the side; bend and its spigot leg are one contour.", "Die Joche hinter dem vordersten sind von vorn nicht gezeichnet, der hintere Konsolenarm nicht von der Seite; Bogen und Einsteckschenkel sind eine Kontur."),
      ("Clasps of the hidden elements, nails, nuts, rivets, the third strap of the cap.", "Verschlüsse der verdeckten Elemente, Nägel, Muttern, Nieten, der dritte Steg der Haube.")],
     [("Open tubes with a pale wall round a dark liner that stands out as the spigot, straw and blue skins at the joints, cool touches that hug the shadow flank, a hood as a thin cone on three straps.", "Offene Rohre mit heller Wand um ein dunkles Innenrohr, das als Einsteckende vorsteht, strohgelbe und blaue Häute an den Stößen, kühle Tupfer an der Schattenflanke, die Haube als dünner Kegel auf drei Stegen."),
      ("Touches 5 to 7 mm proud, heat skins 2 mm, hood 7 mm thick.", "Tupfer 5 bis 7 mm vorstehend, Anlaufhäute 2 mm, Haube 7 mm dick."),
      ("Shell and wool are one wall; the branch meets the run through two cheeks.", "Mantel und Wolle sind eine Wand; der Abzweig trifft den Durchgang mit zwei Wangen."),
      ("Ground wash, reflections, scratches, pencil seams, grain, nuts.", "Bodenlavierung, Reflexe, Kratzer, Bleistiftnähte, Maserung, Muttern.")]),
    (100, s100,
     [("The two rows of rings and the pale tubes stay, each with one straw bloom at the socket, one pooled touch and one soot crescent.", "Die zwei Ringreihen und die hellen Rohre bleiben, je mit einer strohgelben Blüte an der Muffe, einem Tupfer und einer Rußsichel."),
      ("Band rings painted 17 mm thick, clamps 20 mm, console sheets 20 mm, rods 20 mm wide.", "Bandringe 17 mm dick gemalt, Wandhalter 20 mm, Konsolenbleche 20 mm, Stangen 20 mm breit."),
      ("Cross boards and deck are one wash from the front; clamp bars are one bracket.", "Querbretter und Deck sind von vorn eine Lavierung; die Haltestege sind ein Bügel."),
      ("Clasps, seams, blue edge of the heat bloom, foot bloom, one label ghost, drain.", "Verschlüsse, Nähte, blauer Rand der Anlauffarben, Blüte am Fuß, ein Etikettenschatten, Ablauf.")],
     [("Open tubes with dark liners, one straw skin and one cool touch each, notched yokes, boarded deck.", "Offene Rohre mit dunklen Innenrohren, je eine strohgelbe Haut und ein kühler Tupfer, ausgeklinkte Joche, Bretterdeck."),
      ("Touches 9 to 13 mm proud, liners 13 mm, rods 16 mm.", "Tupfer 9 bis 13 mm vorstehend, Innenrohre 13 mm, Stangen 16 mm."),
      ("The knee has five stations; the hood is one thin cone.", "Das Knie hat fünf Stationen; die Haube ist ein dünner Kegel."),
      ("Ground wash, clasps, drain, scratches.", "Bodenlavierung, Verschlüsse, Ablauf, Kratzer.")]),
    (200, s200,
     [("Pale bars with a loose blue touch and a straw end, dark spigots, six thick rings with a soot drop, the branch as a chimney on top.", "Helle Balken mit losem blauem Tupfer und strohgelbem Ende, dunkle Einsteckenden, sechs dicke Ringe mit Rußtropfen, der Abzweig als Kamin obenauf."),
      ("Ring walls painted 40 mm, yokes 64 mm, rods 24 mm, clamp rings 32 mm, console arms 40 mm.", "Ringwände 40 mm gemalt, Joche 64 mm, Stangen 24 mm, Schellenringe 32 mm, Konsolenarme 40 mm."),
      ("Branch, bend and cap carry their spigots inside one contour; the pallet is one wash with two openings.", "Abzweig, Bogen und Haube tragen ihre Einsteckenden in einer Kontur; die Palette ist eine Lavierung mit zwei Öffnungen."),
      ("Locking bands, label ghosts, boards.", "Klemmbänder, Etikettenschatten, Bretter.")],
     [("Six open tubes with thick walls, straw collars at the sockets, one cool touch each, a solid cone for the hood.", "Sechs offene Rohre mit dicken Wänden, strohgelbe Kragen an den Muffen, je ein kühler Tupfer, ein voller Kegel als Haube."),
      ("Walls 43 mm, touches 14 to 16 mm proud, rods 24 mm.", "Wände 43 mm, Tupfer 14 bis 16 mm vorstehend, Stangen 24 mm."),
      ("Three planks on three cross boards and three runners.", "Drei Bretter auf drei Querbrettern und drei Kufen."),
      ("Ground wash, bands, straps of the hood, drain.", "Bodenlavierung, Bänder, Stege der Haube, Ablauf.")]),
    (500, s500,
     [("Two blue bars with a dark underside, sienna ticks and an ochre slab on a blue dash; six blue dots with dark drops from the front.", "Zwei blaue Balken mit dunkler Unterseite, Sienastriche und eine ockerfarbene Platte auf blauem Strich; von vorn sechs blaue Punkte mit dunklen Tropfen."),
      ("Yokes 80 mm wide, rods 50 mm, clamps 95 mm deep, bores 120 mm.", "Joche 80 mm breit, Stangen 50 mm, Wandhalter 95 mm tief, Öffnungen 120 mm."),
      ("Only the pallet carries the pencil; every element keeps a wash of its own because it travels alone; the cool reflection fills the tube but for one light.", "Nur die Palette trägt den Bleistift; jedes Element behält eine eigene Lavierung, weil es allein wandert; der kühle Reflex füllt das Rohr bis auf ein Licht."),
      ("Bands, heat bloom of the tubes, straps, boards.", "Bänder, Anlauffarben der Rohre, Stege, Bretter.")],
     [("Closed bars with dark drops for the bores and one broad shade each on the outer flanks, a stub, a hook, a straw mushroom, a wedge.", "Geschlossene Balken mit dunklen Tropfen für die Öffnungen und je einem breiten Schatten an den Außenflanken, ein Stumpf, ein Haken, ein strohgelber Pilz, ein Keil."),
      ("Shades 30 mm proud, yokes 80 mm wide, rods 50 mm.", "Schatten 30 mm vorstehend, Joche 80 mm breit, Stangen 50 mm."),
      ("Notches, bores and deck gaps are closed.", "Ausklinkungen, Öffnungen und Deckfugen sind geschlossen."),
      ("Ground wash, bands, straps.", "Bodenlavierung, Bänder, Stege.")])]
if __name__ == "__main__":
    for scale, artist, drawn, modelled in SHEETS:
        page = Garden(PATH, scale, INK)
        artist(page)
        keys = ("essence", "proportions", "simplified", "omitted")
        page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
