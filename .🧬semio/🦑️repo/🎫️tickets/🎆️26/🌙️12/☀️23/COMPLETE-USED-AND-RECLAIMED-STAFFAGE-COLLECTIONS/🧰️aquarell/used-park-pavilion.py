"""🛖 Used eight-sided park pavilion in aquarell at 1:50, 1:100, 1:200 and 1:500: greyed shingles as pale neutral washes facet by facet with the shadow facet in full neutral tint, moss in sap green on the back, one fresh ochre patch, a pale ultramarine zinc cap, greyed posts with flat brace arches and the baluster band as one dark brush band with paper slits. Every number is placed by hand."""
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, ALL, text, ring, soft, blob, stroke, slab, lathe, cut, turn, move
from garden import Garden, orient

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-23"
PATH, ROOT = "🧱️components/used-park-pavilion", "ground"
LW, LS, LO, SH, SF, MO, ZN, ST, CO = "larch-weathered", "larch-sheltered", "larch-worn", "shingle-weathered", "shingle-fresh", "moss", "zinc-weathered", "steel-galvanised", "concrete-weathered"
NT, NP, BS, BP, YO, YP, UP, SB, SG = "neutral-tint", "neutral-tint-pale", "burnt-sienna", "burnt-sienna-pale", "yellow-ochre", "yellow-ochre-pale", "ultramarine-pale", "shadow-blue", "sap-green"
NOTES = text("Used larch park pavilion on its concrete plinth, painted wet: the weathered shingle roof is a pale neutral wash facet by facet, the facet that turns from the light is laid in full neutral tint, moss sits in sap green on the back, the repaired patch is fresh ochre and the zinc cap pale ultramarine; posts and brace arches are greyed timber with a warm sienna remnant at the foot, the baluster band is one dark brush band with paper slits over the sienna seat line.", "Gebrauchter Parkpavillon aus Lärche auf seinem Betonsockel, nass gemalt: das verwitterte Schindeldach ist Fläche für Fläche eine helle Neutraltinte, die vom Licht abgewandte Fläche liegt in voller Neutraltinte, das Moos sitzt saftgrün auf der Rückseite, der geflickte Fleck ist frisches Ocker und die Zinkhaube helles Ultramarin; Pfosten und Kopfbandbögen sind vergrautes Holz mit einem warmen Siena-Rest am Fuss, das Staketenband ist ein dunkles Pinselband mit Papierschlitzen über der Sitzlinie in Siena.")
C8 = [(round(math.cos(math.radians(45 * k)), 6), round(math.sin(math.radians(45 * k)), 6)) for k in range(8)]
CP, SP = math.cos(math.radians(35)), math.sin(math.radians(35))
EAVE, EY = 2.45, 2.377
SEEN = {E_: (5, 6, 7), F_: (7, 0, 1), P_: tuple(range(8))}
BAYS = ((-1.86, -0.87), (-0.73, 0.73), (0.87, 1.86))
SIDES = {E_: dict(posts=("post-4", "post-5", "post-6", "post-7"), rails=("rail-5", "rail-6", "rail-7"), benches=("bench-5", "bench-6", "bench-7"), roof="roof-6"), F_: dict(posts=("post-6", "post-7", "post-0", "post-1"), rails=("rail-7", "rail-4", "rail-1"), benches=("bench-7", "bench-4", "bench-1"), roof="roof-0")}


def side(k, out, along=0.0, y=0.0):
    """🧭 The world point on side k: `out` from the axis along its normal, `along` its eave, at height y."""
    c, s = C8[k]
    return (out * c - along * s, y, out * s + along * c)


def pol(radius, deg):
    """📍 A plan point (x, z) at a hand-chosen radius and bearing."""
    return (radius * math.cos(math.radians(deg)), radius * math.sin(math.radians(deg)))


def faces(k):
    """🚪 The turn that lets a box look outward on side k."""
    return turn("v", -45 * k)


def slope(k):
    """⛰️ The turn that lays a plate on the 35 degree roof facet of side k: u along the eave, v up the slope, w into the roof."""
    c, s = C8[k]
    cols = ((-s, 0, c), (-CP * c, SP, -CP * s), (-SP * c, -CP, -SP * s))
    return orient([[cols[j][i] for j in range(3)] for i in range(3)])


def rounded(outline, steps=3):
    """🪢 The outline of a second wash for its plate: the curve of the brush laid through the placed points, lifted corners kept."""
    out, count = [], len(outline)
    for i in range(count):
        a, b, c, d = (outline[(i + j) % count] for j in (-1, 0, 1, 2))
        for step in range(steps):
            t = step / steps
            hard = len(b) > 2 or len(c) > 2
            out.append(tuple(b[m] + (c[m] - b[m]) * t if hard else 0.5 * (2 * b[m] + (c[m] - a[m]) * t + (2 * a[m] - 5 * b[m] + 4 * c[m] - d[m]) * t * t + (3 * b[m] - a[m] - 3 * c[m] + d[m]) * t ** 3) for m in (0, 1)))
    return out


def facet(p, id, k, outline, material, swatch, tone, z, lo, hi, role="texture", views=ALL, under=False, deep=None, solid=True):
    """🔺 One hand-drawn outline (along the eave, up the slope) on roof facet k: the wash in every view that sees the facet and a thin plate from `lo` to `hi` into the roof."""
    c, s = C8[k]
    bone = f"roof-{k}"
    world = [(EAVE * c - a * s - CP * v * c, EY + SP * v, EAVE * s + a * c - CP * v * s, *rest) for a, v, *rest in outline]
    for view in views:
        if k not in SEEN[view]: continue
        i, j = {E_: (0, 1), F_: (2, 1), P_: (0, 2)}[view]
        points = [(q[i], q[j], *q[3:]) for q in world]
        if under: p.s.glaze(view, id + "-paper", bone, points, "paper", .95, z - 0.01)
        p.s.wash(view, id, bone, points, swatch, tone, z, role=role)
    if solid:
        p.add(cut(id, bone, material, swatch, [q[:2] for q in outline] if role == "body" else rounded(outline), "xy", lo, hi, role=role, tone=deep or tone - .2, transform=move(t=p.local(bone, side(k, EAVE, 0, EY)), q=slope(k))))


def comb(posts, foot, top, spring, crown, flat=0.0):
    """🪮 The outline of posts (left, right, lean) joined under a head by flat brace arches that spring at `spring` and reach `crown`."""
    first, last = posts[0], posts[-1]
    out = [(first[0], foot, K), (first[0] + first[2], (foot + top) / 2), (first[0], top, K), ((first[0] + last[1]) / 2, top + 0.012), (last[1], top, K), (last[1] + last[2], (foot + top) / 2), (last[1], foot, K)]
    for i in range(len(posts) - 1, 0, -1):
        left, right, mid = posts[i][0], posts[i - 1][1], (posts[i][0] + posts[i - 1][1]) / 2 + 2 * posts[i][2]
        out += [(left, foot, K), (left - posts[i][2], spring, K), (mid + flat, crown, K), (mid - flat, crown - 0.006, K), (right + posts[i - 1][2], spring, K), (right, foot, K)]
    return out


def bars(start, count, slit, pale, sway, lo, hi):
    """🎹 Paper slits between the pales of a baluster band, each edge shifted by a hand-chosen sway."""
    out, x = [], start
    for i in range(count):
        a, b = x + sway[i % len(sway)], x + slit - sway[(i + 2) % len(sway)]
        out.append([(a, lo, K), (a + 0.003, hi, K), (b, hi + 0.002, K), (b - 0.002, lo, K)])
        x += slit + pale
    return out


def band(a, b, lo, hi, sag):
    """➖ A member between two posts with hand-bowed long edges."""
    mid = (a + b) / 2
    return [(a, lo, K), (a, hi, K), (mid, hi + sag), (b, hi, K), (b, lo, K), (mid, lo - sag / 2)]


def octagon(corners, mids, turned=22.5):
    """🛑 A hand-placed octagon in plan (x, z): corner and mid-side radii, corners marked as lifted brush."""
    out = []
    for j in range(8):
        out += [(*pol(corners[j], turned + 45 * j), K), pol(mids[j], turned + 45 * j + 22.5)]
    return out


def crown(radii, turned=22.5):
    """👑 An octagon for a solid on the plane zx (w, u) of a bone that stands on the axis."""
    return [pol(radius, turned + 45 * j)[::-1] for j, radius in enumerate(radii)]


def posts3(p, half, low, shade, swatch=NP):
    """🪵 The eight posts as soft square bodies and the second touch on the three posts of the shadow side."""
    for j in range(8):
        lean = (0.004, -0.003, 0.002, -0.004)[j % 4]
        p.add(soft(f"post-{j}", f"post-{j}", LW, swatch, [(low, 0, 0, half, half, 5), (1.05, lean, -lean, half - 0.004, half - 0.003, 5), (2.16, 0, 0, half, half, 5)], tone=.65))
    for j in (6, 7, 0):
        p.add(stroke(f"post-shade-{j}", f"post-{j}", LW, NT, (0.12, -shade[0], -shade[0]), (2.02, -shade[0], -shade[0]), shade[1], shade[1] * 0.9, role="texture", tone=.5))


def braces3(p, radius, role="body", swatch=NP):
    """🪜 The sixteen knee braces, each one brush stroke from its post up to the plate."""
    for k in range(8):
        bone = f"beam-{k}"
        for name, sign in (("a", -1), ("b", 1)):
            p.add(stroke(f"brace-{k}-{name}", bone, LW, swatch, p.local(bone, side(k, 1.93, sign * 0.72, 1.7)), p.local(bone, side(k, 1.93, sign * 0.13, 2.27)), radius, radius, role=role, tone=.6))


def railing3(p, top, low, pale, seat, legs):
    """🪑 Bench and balustrade on the seven closed sides: top rail, lower rail, pales as one repeated stroke, seat board, legs."""
    for k in range(1, 8):
        c, s = C8[k]
        rail, bal, bench = f"rail-{k}", f"balusters-{k}", f"bench-{k}"
        if top: p.add(slab(f"rail-top-{k}", rail, LW, NT, (top[0], top[1], 1.5), p.local(rail, side(k, 1.93, 0, top[2])), role="texture", tone=.5, q=faces(k)))
        if low: p.add(slab(f"rail-low-{k}", rail, LW, NT, (low[0], low[1], 1.5), p.local(rail, side(k, 1.93, 0, low[2])), role="texture", tone=.5, q=faces(k)))
        if pale:
            count, width, step, height, mid = pale
            p.add(slab(f"pales-{k}", bal, LW, NT, (width * 0.8, height, width), p.local(bal, side(k, 1.93, -step * (count - 1) / 2, mid)), role="texture", tone=.55, q=faces(k), repeat={"count": count, "translation": [round(-s * step, 5), 0.0, round(c * step, 5)]}))
        if seat: p.add(slab(f"seat-{k}", bench, LO, BP, (seat[0], seat[1], seat[2]), p.local(bench, side(k, 1.86 - seat[0] / 2, 0, seat[3])), tone=.7, round=seat[1] / 3, q=faces(k)))
        if legs:
            wide, high, step = legs
            p.add(slab(f"legs-{k}", bench, LW, NT, (0.3, high, wide), p.local(bench, side(k, 1.66, -step / 2, 0.1 + high / 2)), role="texture", tone=.5, q=faces(k), repeat={"count": 2, "translation": [round(-s * step, 5), 0.0, round(c * step, 5)]}))


def plinth3(p, radii, skirt):
    """🪨 The concrete plinth and its second touch: a skirt along the three faces of the shadow side."""
    p.add(cut("plinth", "slab", CO, NP, crown(radii), "zx", 0.0, 0.1, tone=.7),
          cut("plinth-shade", "slab", CO, NT, [pol(r, a)[::-1] for r, a in ((2.2 + skirt, 270), (2.381 + skirt, 292.5), (2.383 + skirt, 337.5), (2.2 + skirt, 358), (2.12, 358), (2.3, 337.5), (2.3, 292.5), (2.12, 270))], "zx", 0.0, 0.086, role="texture", tone=.5))


def cap3(p, cone, spire, shade):
    """🎩 The zinc cone and the turned finial on the lifting bone, with the second touch on the turn-away of the cone."""
    p.add(lathe("cap", "finial", ZN, UP, cone, [0, 1, 0], (0, 0, 0), tone=.7))
    if spire: p.add(lathe("finial", "finial", LW, NP, spire, [0, 1, 0], (0, 0, 0), tone=.65))
    p.add(blob("cap-shade", "finial", ZN, NT, shade[0], shade[1], role="texture", tone=.5, q=turn("v", 45)))


def pen(p, mm, *ids):
    """✏️ Gives pencil strokes their own pen in paper millimetres (before the outline factor 0.8 of the style) where the pen of their role falls under 0.1 mm on paper."""
    for shapes in p.s.views.values():
        for shape in shapes:
            if shape["id"] in ids: shape["penMm"] = mm


def s50(p):
    s = p.s
    for V, cfg in SIDES.items():
        front = V == F_
        posts, rails, benches = cfg["posts"], cfg["rails"], cfg["benches"]
        s.ground(V, "ground", ROOT, [(-2.72, 0.0), (-1.0, 0.01), (0.8, 0.006), (2.86, 0.0), (2.92, -0.02), (1.0, -0.032), (-1.2, -0.028), (-2.68, -0.018)])
        s.wash(V, "plinth", "slab", [(-2.2, 0.0, K), (-2.203, 0.05), (-2.198, 0.1, K), (-1.0, 0.104), (0.4, 0.098), (2.2, 0.101, K), (2.204, 0.05), (2.2, 0.0, K), (0.0, -0.002)], NP, .85, 1, curve=False, hatch="granulation")
        s.glaze(V, "plinth-shade", "slab", [(0.6, 0.014), (2.188, 0.012, K), (2.188, 0.088, K), (1.6, 0.074), (1.0, 0.04)], NT, .65, 1.1)
        s.glaze(V, "plinth-cool", "slab", [(-2.18, 0.012), (-1.5, 0.014), (-1.7, 0.05), (-2.18, 0.06)], SB, .75, 1.1)
        for i, (a, b) in enumerate(BAYS):
            far = front and i == 1
            mid, wide = (a + b) / 2, i == 1
            for j, x in enumerate((mid - 0.45, mid + 0.44) if wide else (mid - 0.25, mid + 0.26)):
                s.wash(V, f"leg-{i}{j}", benches[i], [(x - 0.042, 0.1, K), (x - 0.04, 0.3), (x - 0.043, 0.5, K), (x + 0.042, 0.5, K), (x + 0.044, 0.3), (x + 0.042, 0.1, K)], NP, .85, 2, role="texture", curve=False)
            s.wash(V, f"seat-{i}", benches[i], band(a, b, 0.5, 0.552, 0.004), BP, .9, 2.1, curve=False)
            s.glaze(V, f"seat-worn-{i}", benches[i], [(mid - 0.1, 0.506), (b - 0.02, 0.506, K), (b - 0.02, 0.54, K), (mid + 0.1, 0.535)], BS, .65, 2.2)
            slits = bars(a + 0.03, 10, 0.1, 0.045, (0.0, 0.004, -0.003, 0.002), 0.692, 0.978) if wide else bars(a + 0.012, 10, 0.062, 0.038, (0.0, 0.003, -0.002, 0.002), 0.692, 0.978)
            s.wash(V, f"balustrade-{i}", rails[i], band(a, b, 0.62, 1.04, 0.006), NP if far else NT, .8 if far else .6, 2.3, role="texture", curve=False, holes=slits)
        gaps = []
        for a, b in BAYS:
            run = 0.5 if b - a > 1.2 else 0.33
            gaps += [[(a + 0.01, 1.81, K), (a + 0.012, 2.3, K), (a + run, 2.3, K)], [(b - 0.01, 1.8, K), (b - run, 2.3, K), (b - 0.012, 2.3, K)]]
        for j, x in enumerate((-1.93, -0.8, 0.8, 1.93)):
            s.wash(V, f"shoe-{j}", posts[j], [(x - 0.052, 0.1, K), (x - 0.05, 0.152, K), (x + 0.05, 0.152, K), (x + 0.053, 0.1, K)], UP, .8, 2.9, role="texture", curve=False)
        s.wash(V, "frame", posts[1], comb(((-2.0, -1.86, 0.006), (-0.87, -0.73, -0.005), (0.73, 0.87, 0.004), (1.86, 2.0, -0.006)), 0.15, 2.33, 1.63, 2.27, 0.06), NP, .85, 3, curve=False, holes=gaps)
        for j, (a, b) in enumerate(((-2.0, -1.86), (-0.87, -0.73), (0.73, 0.87), (1.86, 2.0))):
            s.glaze(V, f"post-shade-{j}", posts[j], [(b - 0.05, 0.2), (b - 0.012, 0.19, K), (b - 0.012, 1.62, K), (b - 0.04, 1.0)], NT, .65, 3.1)
            if j in (0, 2): s.glaze(V, f"post-warm-{j}", posts[j], [(a + 0.012, 0.17), (b - 0.06, 0.17), (b - 0.07, 0.52), (a + 0.02, 0.43)], BP, .85, 3.1)
        s.glaze(V, "eave-cool", posts[2], [(0.1, 2.3, K), (2.0, 2.3, K), (1.99, 2.08), (1.4, 2.04), (0.7, 2.1), (0.3, 2.16)], SB, .75, 3.2)
        for j, (x, y) in enumerate(((-1.94, 0.6), (0.84, 0.7), (-0.78, 1.0), (1.9, 1.15))):
            s.pencil(V, f"check-{j}", posts[j % 4], [(x, y), (x + 0.006, y + 0.3), (x - 0.004, y + 0.62)], 3.4)
        for j, x in enumerate((-1.36, 0.0, 1.37)):
            s.pencil(V, f"brace-line-{j}", posts[1], [(x - (0.56 if j == 1 else 0.38), 1.83), (x - 0.1, 2.26)], 3.4)
        if front:
            s.pencil(V, "initial-m", posts[2], [(0.755, 1.3), (0.76, 1.37), (0.78, 1.33), (0.795, 1.37), (0.8, 1.3)], 3.5, curve=False)
            s.pencil(V, "initial-k", posts[2], [(0.815, 1.37), (0.815, 1.3), (0.816, 1.335), (0.845, 1.37), (0.82, 1.335), (0.848, 1.3)], 3.5, curve=False)
            s.pencil(V, "heart", posts[2], [(0.8, 1.19), (0.77, 1.235), (0.785, 1.255), (0.8, 1.238), (0.816, 1.255), (0.83, 1.235), (0.8, 1.19)], 3.5)
        else:
            s.pencil(V, "initial-a", posts[2], [(0.755, 1.3), (0.775, 1.37), (0.795, 1.3), (0.787, 1.328), (0.763, 1.328)], 3.5, curve=False)
            s.pencil(V, "initial-l", posts[2], [(0.812, 1.37), (0.812, 1.3), (0.845, 1.3)], 3.5, curve=False)
            s.glaze(V, "tag", posts[1], [(-0.845, 1.5, K), (-0.847, 1.6, K), (-0.765, 1.602, K), (-0.763, 1.5, K)], "paper", .95, 3.5)
            s.pencil(V, "tag-line", posts[1], [(-0.835, 1.575), (-0.8, 1.57), (-0.775, 1.578)], 3.6)
        for j, x in enumerate((-2.2, -1.78, -1.42, -0.82, -0.41, 0.0, 0.4, 0.81, 1.43, 1.79, 2.2)):
            s.wash(V, f"tail-{j}", cfg["roof"], [(x - 0.04, 2.13, K), (x - 0.042, 2.285, K), (x + 0.04, 2.285, K), (x + 0.042, 2.132, K)], BS, .65, 4, role="texture", curve=False)
        s.wash(V, "fascia", cfg["roof"], [(-2.45, 2.28, K), (-2.452, 2.377, K), (-1.0, 2.372), (1.0, 2.374), (2.452, 2.377, K), (2.45, 2.28, K), (0.0, 2.286)], NT, .6, 4.9, role="texture", curve=False)
        for j, (a, b) in enumerate(((-1.045, -0.03), (1.045, 0.03))):
            s.wash(V, f"hip-{j}", cfg["roof"], [(a - 0.03, 2.385), (a + 0.03, 2.385), (b + 0.025, 3.98), (b - 0.025, 3.98)], NT, .6, 5.6, role="texture", curve=False)
        for j, y in enumerate((2.62, 2.9, 3.2, 3.5, 3.78)):
            reach = (4.09 - y) / 0.7
            s.pencil(V, f"course-{j}", cfg["roof"], [(-reach + 0.12, y + 0.012), (-reach * 0.42, y - 0.006), (0.0, y + 0.004), (reach * 0.4, y - 0.004)], 5.7)
        if front: s.glaze(V, "roof-shade-flat", cfg["roof"], [(1.2, 2.4, K), (2.32, 2.405, K), (1.86, 2.74), (1.3, 3.13), (0.76, 3.51), (0.18, 3.9, K), (0.46, 3.42), (0.84, 2.96), (1.1, 2.62)], NT, .65, 5.45)
        s.wash(V, "cap", "finial", [(-0.32, 3.9, K), (-0.2, 3.985), (-0.08, 4.08), (-0.02, 4.165), (0.02, 4.165), (0.09, 4.08), (0.2, 3.99), (0.32, 3.9, K), (0.1, 3.893), (-0.12, 3.896)], UP, .85, 6)
        s.glaze(V, "cap-shade", "finial", [(0.05, 3.915), (0.27, 3.912), (0.16, 3.99), (0.06, 4.1), (0.03, 4.0)], NT, .65, 6.1)
        s.glaze(V, "cap-white-rust", "finial", ring(-0.13, 3.95, [0.04, 0.03, 0.045, 0.032, 0.04, 0.03]), "paper", .95, 6.1)
        s.wash(V, "finial", "finial", [(-0.06, 4.12, K), (-0.055, 4.2), (-0.04, 4.245), (-0.07, 4.29), (-0.09, 4.335), (-0.065, 4.385), (-0.035, 4.43), (0.0, 4.502, K), (0.035, 4.43), (0.066, 4.385), (0.09, 4.335), (0.07, 4.29), (0.04, 4.245), (0.056, 4.2), (0.06, 4.12, K)], NP, .85, 6.2)
        s.glaze(V, "finial-shade", "finial", [(0.02, 4.27), (0.074, 4.3), (0.076, 4.35), (0.04, 4.4), (0.025, 4.34)], NT, .65, 6.3)
    s.ground(P_, "ground", ROOT, [(1.1, -2.62), (2.2, -2.0), (2.72, -0.6), (2.6, 0.9), (2.86, 0.2), (2.92, -1.3), (2.5, -2.4), (1.6, -2.9)])
    for k in range(8):
        sway = (0.006, -0.005, 0.004, -0.006)[k % 4]
        facet(p, f"roof-{k}", k, [(-1.012, 0.0, K), (-0.4, -0.01 + sway), (0.3, 0.006 - sway), (1.014, 0.0, K), (0.7 + sway, 0.93), (0.36 - sway, 1.93), (0.03, 2.95, K), (-0.03, 2.95, K), (-0.34 + sway, 1.95), (-0.69 - sway, 0.92)], SH, NP, .85, 5, 0.0, 0.09, role="body", deep=.65)
    facet(p, "roof-shade", 7, [(-0.7, 0.06, K), (-0.2, 0.05), (0.4, 0.06), (0.93, 0.06, K), (0.74, 0.6), (0.56, 1.15), (0.36, 1.75), (0.13, 2.55, K), (0.02, 2.1), (-0.06, 1.5), (-0.2, 0.9), (-0.42, 0.42)], SH, NT, .65, 5.2, -0.022, 0.0, views=(E_, P_), deep=.5)
    facet(p, "roof-cool-0", 0, [(-0.92, 0.06, K), (-0.6, 0.06, K), (-0.5, 0.8), (-0.3, 1.6), (-0.1, 2.5, K), (-0.4, 1.6), (-0.66, 0.8)], SH, SB, .75, 5.2, -0.014, 0.0, views=(P_,), deep=.6)
    facet(p, "roof-cool-6", 6, [(0.92, 0.06, K), (0.6, 0.06, K), (0.5, 0.8), (0.3, 1.6), (0.1, 2.5, K), (0.4, 1.6), (0.66, 0.8)], SH, SB, .75, 5.2, -0.014, 0.0, views=(E_, P_), deep=.6)
    for k, outline in ((6, [(-0.85, 0.05), (-0.1, 0.045), (-0.05, 0.3), (-0.5, 0.42), (-0.78, 0.3)]), (0, [(-0.1, 0.05), (0.85, 0.05), (0.7, 0.36), (0.2, 0.4), (-0.05, 0.25)]), (2, [(-0.8, 0.05), (0.5, 0.05), (0.4, 0.32), (-0.3, 0.4), (-0.72, 0.28)])):
        facet(p, f"roof-warm-{k}", k, outline, SH, BP, .85, 5.1, -0.004, 0.0, solid=False)
    for name, k, outline in (("moss-5", 5, [(-0.2, 0.1), (0.5, 0.08), (0.85, 0.12), (0.6, 0.5), (0.42, 0.95), (0.3, 1.3), (0.16, 0.95), (0.0, 0.6), (-0.22, 0.34)]), ("moss-4", 4, [(-0.8, 0.1), (-0.2, 0.07), (0.5, 0.1), (0.3, 0.5), (0.05, 0.8), (-0.12, 1.25), (-0.3, 0.8), (-0.6, 0.45)]), ("moss-4-high", 4, [(-0.12, 1.7), (0.14, 1.66), (0.1, 2.05), (0.0, 2.35), (-0.1, 2.0)]), ("moss-3", 3, [(-0.85, 0.1), (-0.3, 0.08), (0.2, 0.12), (0.05, 0.45), (-0.3, 0.6), (-0.42, 1.0), (-0.6, 0.6)]), ("moss-2", 2, [(-0.9, 0.08), (-0.55, 0.07), (-0.5, 0.3), (-0.72, 0.42), (-0.88, 0.3)])):
        facet(p, name, k, outline, MO, SG, .7, 5.3, -0.03, 0.0, deep=.5)
    facet(p, "moss-deep", 5, [(0.25, 0.14), (0.7, 0.14), (0.5, 0.45), (0.38, 0.7), (0.3, 0.4)], MO, UP, .7, 5.35, -0.045, -0.03, deep=.55)
    facet(p, "patch", 7, [(-0.36, 0.55, K), (0.0, 0.545), (0.33, 0.56, K), (0.34, 1.0), (0.32, 1.38, K), (-0.02, 1.385), (-0.35, 1.37, K), (-0.37, 0.95)], SF, YP, .9, 5.4, -0.032, 0.0, role="body", under=True, deep=.75)
    facet(p, "patch-touch", 7, [(0.02, 0.6), (0.29, 0.6, K), (0.29, 1.2), (0.16, 0.95), (0.1, 0.7)], SF, YO, .7, 5.5, -0.042, -0.032, deep=.55)
    s.pencil(E_, "patch-grain", "roof-7", [(1.2, 2.86), (1.45, 2.84), (1.66, 2.87)], 5.6)
    for j, deg in enumerate((22.5, 67.5, 112.5, 157.5, 202.5, 247.5, 292.5, 337.5)):
        a, b = deg - 0.7, deg + 0.7
        s.wash(P_, f"hip-{j}", f"roof-{j}", [pol(0.34, a - 3), pol(1.5, a - 0.3), pol(2.64, a), pol(2.64, b), pol(1.5, b + 0.3), pol(0.34, b + 3)], NT, .6, 5.6, role="texture", curve=False)
    for j, (v, ks) in enumerate(((0.45, (2, 3, 4)), (1.1, (1, 2, 3)), (1.75, (3, 4, 5)))):
        half = 1.0 * (1 - v / 2.99)
        s.pencil(P_, f"course-{j}", "roof-3", [(EAVE * C8[k][0] - a * C8[k][1] - CP * v * C8[k][0], EAVE * C8[k][1] + a * C8[k][0] - CP * v * C8[k][1], K) for k in ks for a in (-half, half)], 5.7, curve=False)
    s.wash(P_, "cap", "finial", ring(0.0, 0.0, [0.32, 0.31, 0.325, 0.315, 0.32, 0.31, 0.322, 0.316]), UP, .85, 6)
    s.glaze(P_, "cap-shade", "finial", [(0.05, -0.04), (0.27, -0.06), (0.2, -0.2), (0.06, -0.27), (0.08, -0.14)], NT, .65, 6.1)
    s.glaze(P_, "cap-white-rust", "finial", ring(-0.15, 0.12, [0.05, 0.04, 0.055, 0.04, 0.05, 0.038]), "paper", .95, 6.1)
    s.wash(P_, "finial", "finial", ring(0.0, 0.0, [0.09, 0.085, 0.092, 0.086, 0.09, 0.084]), NP, .85, 6.2)
    plinth3(p, [2.381, 2.386, 2.378, 2.383, 2.38, 2.376, 2.385, 2.381], 0.014)
    for j in range(8):
        p.add(slab(f"shoe-{j}", f"post-{j}", ST, UP, (0.056, 0.1, 0.1), (-0.024, 0, 0), tone=.7, round=0.008))
    posts3(p, 0.071, 0.0, (0.052, 0.036))
    for k in range(8):
        p.add(slab(f"plate-{k}", f"beam-{k}", LW, NP, (0.14, 0.18, 1.66), p.local(f"beam-{k}", side(k, 1.93, 0, 2.39)), tone=.65, round=0.012, q=faces(k)),
              slab(f"tails-{k}", f"roof-{k}", LS, BS, (0.34, 0.15, 0.08), p.local(f"roof-{k}", side(k, 2.26, -0.8, 2.2)), role="texture", tone=.5, q=faces(k), repeat={"count": 5, "translation": [round(-C8[k][1] * 0.4, 5), 0.0, round(C8[k][0] * 0.4, 5)]}),
              stroke(f"hip-{k}", f"roof-{k}", SH, NT, p.local(f"roof-{k}", (*pol(2.63, 22.5 + 45 * k)[:1], 2.4, pol(2.63, 22.5 + 45 * k)[1])), p.local(f"roof-{k}", (*pol(0.3, 22.5 + 45 * k)[:1], 3.93, pol(0.3, 22.5 + 45 * k)[1])), 0.034, 0.03, role="texture", tone=.5))
    braces3(p, 0.046)
    railing3(p, (0.1, 0.06, 1.01), (0.06, 0.07, 0.655), (9, 0.045, 0.145, 0.3, 0.835), (0.405, 0.05, 1.3, 0.525), (0.085, 0.4, 0.9))
    for k in (4, 6):
        p.add(cut(f"seat-worn-{k}", f"bench-{k}", LO, BS, [(-0.3, -0.12), (0.34, -0.13), (0.3, 0.1), (0.0, 0.14), (-0.26, 0.08)], "zx", 0.0, 0.006, role="texture", tone=.55, transform=move(t=p.local(f"bench-{k}", side(k, 1.62, 0, 0.55)), q=faces(k))))
    p.add(soft("king", "king", LS, BP, [(-0.1, 0, 0, 0.1, 0.1, 4), (0.3, 0.003, -0.002, 0.105, 0.104, 4), (0.64, 0, 0, 0.1, 0.1, 4)], tone=.7),
          blob("pendant", "king", LS, BS, (-0.16, 0, 0), (0.08, 0.06, 0.06), role="texture", tone=.5),
          slab("tag", "post-5", ST, "paper", (0.1, 0.08, 0.008), (1.4, 0.03, -0.074), tone=.9),
          stroke("check-0", "post-4", LW, "graphite", (0.45, 0.02, -0.074), (1.05, 0.03, -0.075), 0.005, 0.004, role="detail", tone=.35),
          stroke("check-1", "post-6", LW, "graphite", (0.55, -0.04, -0.074), (1.15, -0.03, -0.075), 0.005, 0.004, role="detail", tone=.35),
          stroke("check-2", "post-0", LW, "graphite", (0.5, -0.075, 0.02), (1.2, -0.076, 0.03), 0.005, 0.004, role="detail", tone=.35),
          blob("cap-white-rust", "finial", ZN, "paper", (-0.13, -0.14, 0.09), (0.05, 0.02, 0.05), role="texture", tone=.9, q=turn("w", -35)),
          blob("moss-cushion-4", "roof-4", MO, SG, p.local("roof-4", side(4, 2.2, 0.1, 2.59)), (0.16, 0.05, 0.22), role="texture", tone=.45),
          blob("moss-cushion-3", "roof-3", MO, SG, p.local("roof-3", side(3, 2.15, -0.4, 2.62)), (0.14, 0.05, 0.14), role="texture", tone=.45),
          stroke("finial-shade", "finial", LW, NT, (0.03, 0.22, -0.03), (0.03, 0.3, -0.03), 0.065, 0.04, role="texture", tone=.5))
    cap3(p, [(-0.194, 0.0), (-0.194, 0.318), (-0.11, 0.21), (-0.02, 0.1), (0.07, 0.022), (0.08, 0.0)], [(0.03, 0.0), (0.03, 0.058), (0.11, 0.05), (0.155, 0.04), (0.2, 0.068), (0.243, 0.09), (0.292, 0.066), (0.34, 0.035), (0.41, 0.0)], ((0.13, -0.12, -0.13), (0.13, 0.07, 0.11)))


def s100(p):
    s = p.s
    for V, cfg in SIDES.items():
        front = V == F_
        posts, rails, benches = cfg["posts"], cfg["rails"], cfg["benches"]
        s.ground(V, "ground", ROOT, [(-2.74, 0.0), (-0.8, 0.014), (1.0, 0.01), (2.9, 0.0), (2.96, -0.03), (0.8, -0.05), (-1.4, -0.046), (-2.7, -0.03)])
        s.wash(V, "plinth", "slab", [(-2.2, 0.0, K), (-2.204, 0.1, K), (-0.6, 0.106), (1.0, 0.098), (2.2, 0.102, K), (2.205, 0.0, K), (0.0, -0.003)], NP, .85, 1, curve=False, hatch="granulation")
        s.glaze(V, "plinth-shade", "slab", [(0.8, 0.018), (2.17, 0.016, K), (2.17, 0.084, K), (1.5, 0.07)], NT, .65, 1.1)
        for i, (a, b) in enumerate(BAYS):
            far = front and i == 1
            mid, wide = (a + b) / 2, i == 1
            for j, x in enumerate((mid - 0.44, mid + 0.45) if wide else (mid - 0.24, mid + 0.25)):
                s.wash(V, f"leg-{i}{j}", benches[i], [(x - 0.045, 0.1, K), (x - 0.046, 0.5, K), (x + 0.045, 0.5, K), (x + 0.047, 0.1, K)], NP, .85, 2, role="texture", curve=False)
            s.wash(V, f"seat-{i}", benches[i], band(a, b, 0.495, 0.555, 0.006), BP, .9, 2.1, role="texture", curve=False)
            slits = bars(a + 0.045, 6, 0.17, 0.07, (0.0, 0.006, -0.005, 0.004), 0.7, 0.97) if wide else bars(a + 0.02, 6, 0.11, 0.058, (0.0, 0.004, -0.004, 0.003), 0.7, 0.97)
            s.wash(V, f"balustrade-{i}", rails[i], band(a, b, 0.62, 1.04, 0.008), NP if far else NT, .8 if far else .6, 2.3, role="texture", curve=False, holes=slits)
        gaps = []
        for a, b in BAYS:
            run = 0.5 if b - a > 1.2 else 0.33
            gaps += [[(a + 0.012, 1.82, K), (a + 0.014, 2.3, K), (a + run, 2.3, K)], [(b - 0.012, 1.81, K), (b - run, 2.3, K), (b - 0.014, 2.3, K)]]
        s.wash(V, "frame", posts[1], comb(((-2.0, -1.86, 0.008), (-0.87, -0.73, -0.006), (0.73, 0.87, 0.006), (1.86, 2.0, -0.008)), 0.1, 2.33, 1.63, 2.27, 0.07), NP, .85, 3, curve=False, holes=gaps)
        for j, b in ((2, 0.87), (3, 2.0)):
            s.glaze(V, f"post-shade-{j}", posts[j], [(b - 0.065, 0.16), (b - 0.016, 0.15, K), (b - 0.016, 1.62, K), (b - 0.05, 0.9)], NT, .65, 3.1)
        s.glaze(V, "post-warm", posts[0], [(-1.985, 0.13), (-1.92, 0.13), (-1.93, 0.6), (-1.98, 0.5)], BP, .85, 3.1)
        s.glaze(V, "eave-cool", posts[2], [(0.3, 2.3, K), (2.0, 2.3, K), (1.98, 2.08), (1.3, 2.05), (0.7, 2.14)], SB, .75, 3.2)
        s.pencil(V, "check", posts[0], [(-1.94, 0.7), (-1.932, 1.05), (-1.94, 1.4)], 3.4)
        s.pencil(V, "brace-line", posts[1], [(-0.55, 1.84), (-0.1, 2.26)], 3.4)
        if not front: s.glaze(V, "tag", posts[1], [(-0.85, 1.48, K), (-0.852, 1.61, K), (-0.76, 1.612, K), (-0.758, 1.48, K)], "paper", .95, 3.5)
        for j, x in enumerate((-1.9, -0.6, 0.0, 0.62, 1.92)):
            s.wash(V, f"tail-{j}", cfg["roof"], [(x - 0.05, 2.13, K), (x - 0.052, 2.285, K), (x + 0.05, 2.285, K), (x + 0.052, 2.132, K)], BS, .65, 4, role="texture", curve=False)
        s.wash(V, "fascia", cfg["roof"], [(-2.45, 2.28, K), (-2.453, 2.377, K), (0.0, 2.37), (2.453, 2.377, K), (2.45, 2.28, K), (0.0, 2.288)], NT, .6, 4.9, role="texture", curve=False)
        for j, y in enumerate((2.85, 3.4)):
            reach = (4.09 - y) / 0.7
            s.pencil(V, f"course-{j}", cfg["roof"], [(-reach + 0.15, y + 0.015), (-reach * 0.4, y - 0.008), (0.0, y + 0.006), (reach * 0.35, y - 0.005)], 5.7)
        if front: s.glaze(V, "roof-shade-flat", cfg["roof"], [(1.24, 2.41, K), (2.3, 2.41, K), (1.84, 2.74), (1.28, 3.13), (0.74, 3.51), (0.2, 3.88, K), (0.48, 3.42), (0.86, 2.96), (1.14, 2.6)], NT, .65, 5.45)
        s.wash(V, "cap", "finial", [(-0.32, 3.9, K), (-0.18, 4.0), (-0.03, 4.16), (0.03, 4.16), (0.19, 4.0), (0.32, 3.9, K), (0.0, 3.892)], UP, .85, 6)
        s.glaze(V, "cap-shade", "finial", [(0.06, 3.92), (0.26, 3.916), (0.14, 4.0), (0.06, 4.09)], NT, .65, 6.1)
        s.wash(V, "finial", "finial", [(-0.06, 4.12, K), (-0.045, 4.24), (-0.09, 4.335), (-0.04, 4.42), (0.0, 4.502, K), (0.04, 4.42), (0.09, 4.335), (0.046, 4.24), (0.06, 4.12, K)], NP, .85, 6.2)
    s.ground(P_, "ground", ROOT, [(1.1, -2.64), (2.3, -1.9), (2.75, -0.4), (2.62, 0.9), (2.9, 0.0), (2.9, -1.5), (2.4, -2.5), (1.5, -2.95)])
    for k in range(8):
        sway = (0.01, -0.008, 0.007, -0.01)[k % 4]
        facet(p, f"roof-{k}", k, [(-1.012, 0.0, K), (0.0, -0.014 + sway), (1.014, 0.0, K), (0.52 + sway, 1.45), (0.03, 2.95, K), (-0.03, 2.95, K), (-0.5 - sway, 1.47)], SH, NP, .85, 5, 0.0, 0.1, role="body", deep=.65)
    facet(p, "roof-shade", 7, [(-0.62, 0.08, K), (0.2, 0.07), (0.9, 0.08, K), (0.7, 0.7), (0.42, 1.5), (0.12, 2.5, K), (0.0, 1.9), (-0.12, 1.2), (-0.34, 0.55)], SH, NT, .65, 5.2, -0.03, 0.0, views=(E_, P_), deep=.5)
    facet(p, "roof-cool-6", 6, [(0.9, 0.08, K), (0.62, 0.08, K), (0.44, 1.0), (0.12, 2.4, K), (0.6, 1.0)], SH, SB, .75, 5.2, -0.018, 0.0, views=(E_, P_), deep=.6)
    for k, outline in ((6, [(-0.8, 0.06), (-0.1, 0.055), (-0.3, 0.4), (-0.7, 0.34)]), (0, [(-0.1, 0.06), (0.8, 0.06), (0.6, 0.38), (0.1, 0.36)])):
        facet(p, f"roof-warm-{k}", k, outline, SH, BP, .85, 5.1, -0.004, 0.0, solid=False)
    for name, k, outline in (("moss-5", 5, [(-0.1, 0.1), (0.82, 0.1), (0.5, 0.6), (0.3, 1.2), (0.05, 0.6)]), ("moss-4", 4, [(-0.75, 0.1), (0.5, 0.1), (0.1, 0.7), (-0.1, 1.2), (-0.45, 0.6)]), ("moss-3", 3, [(-0.82, 0.1), (0.15, 0.1), (-0.2, 0.55), (-0.45, 0.9), (-0.62, 0.5)])):
        facet(p, name, k, outline, MO, SG, .7, 5.3, -0.04, 0.0, deep=.5)
    facet(p, "patch", 7, [(-0.37, 0.54, K), (0.34, 0.55, K), (0.33, 1.39, K), (-0.36, 1.38, K)], SF, YP, .9, 5.4, -0.04, 0.0, role="body", under=True, deep=.75)
    facet(p, "patch-touch", 7, [(0.04, 0.6), (0.29, 0.6, K), (0.29, 1.15), (0.14, 0.9)], SF, YO, .7, 5.5, -0.055, -0.04, deep=.55)
    s.pencil(P_, "course", "roof-3", [(EAVE * C8[k][0] - a * C8[k][1] - CP * 1.0 * C8[k][0], EAVE * C8[k][1] + a * C8[k][0] - CP * 1.0 * C8[k][1], K) for k in (2, 3, 4) for a in (-0.66, 0.66)], 5.7, curve=False)
    s.wash(P_, "cap", "finial", ring(0.0, 0.0, [0.32, 0.31, 0.326, 0.314, 0.32, 0.31]), UP, .85, 6)
    s.glaze(P_, "cap-shade", "finial", [(0.06, -0.05), (0.26, -0.07), (0.19, -0.2), (0.07, -0.26)], NT, .65, 6.1)
    s.wash(P_, "finial", "finial", ring(0.0, 0.0, [0.09, 0.085, 0.092, 0.086, 0.09]), NP, .85, 6.2)
    plinth3(p, [2.382, 2.39, 2.376, 2.384, 2.38, 2.374, 2.388, 2.38], 0.02)
    posts3(p, 0.072, -0.05, (0.054, 0.042))
    for k in range(8):
        p.add(slab(f"plate-{k}", f"beam-{k}", LW, NP, (0.14, 0.18, 1.66), p.local(f"beam-{k}", side(k, 1.93, 0, 2.39)), tone=.65, round=0.016, q=faces(k)),
              slab(f"tails-{k}", f"roof-{k}", LS, BS, (0.34, 0.15, 0.1), p.local(f"roof-{k}", side(k, 2.26, -0.62, 2.2)), role="texture", tone=.5, q=faces(k), repeat={"count": 3, "translation": [round(-C8[k][1] * 0.62, 5), 0.0, round(C8[k][0] * 0.62, 5)]}))
    braces3(p, 0.05)
    railing3(p, (0.1, 0.06, 1.01), (0.06, 0.07, 0.655), (5, 0.07, 0.24, 0.3, 0.835), (0.405, 0.06, 1.3, 0.525), (0.09, 0.4, 0.9))
    p.add(soft("king", "king", LS, BP, [(-0.1, 0, 0, 0.1, 0.1, 4), (0.3, 0.004, -0.003, 0.106, 0.104, 4), (0.64, 0, 0, 0.1, 0.1, 4)], tone=.7),
          slab("tag", "post-5", ST, "paper", (0.13, 0.09, 0.012), (1.4, 0.03, -0.076), tone=.9),
          stroke("check", "post-4", LW, "graphite", (0.55, 0.02, -0.076), (1.25, 0.03, -0.077), 0.008, 0.006, role="detail", tone=.35))
    cap3(p, [(-0.194, 0.0), (-0.194, 0.318), (-0.1, 0.2), (0.0, 0.09), (0.075, 0.0)], [(0.03, 0.0), (0.03, 0.058), (0.15, 0.042), (0.243, 0.09), (0.33, 0.04), (0.41, 0.0)], ((0.13, -0.12, -0.13), (0.13, 0.07, 0.11)))


def s200(p):
    s = p.s
    for V, cfg in SIDES.items():
        front = V == F_
        posts, rails, benches = cfg["posts"], cfg["rails"], cfg["benches"]
        s.ground(V, "ground", ROOT, [(-2.75, 0.0), (-0.6, 0.03), (1.5, 0.025), (2.95, 0.0), (3.05, -0.06), (0.8, -0.1), (-1.9, -0.09), (-2.7, -0.05)])
        s.wash(V, "plinth", "slab", [(-2.2, 0.0, K), (-2.21, 0.1, K), (-0.3, 0.108), (2.2, 0.1, K), (2.21, 0.0, K)], NP, .85, 1, curve=False)
        s.glaze(V, "plinth-shade", "slab", [(0.9, 0.02), (2.17, 0.02, K), (2.17, 0.082, K), (1.4, 0.07)], NT, .65, 1.1)
        s.wash(V, "seat", benches[1], [(-1.86, 0.485, K), (-1.86, 0.56, K), (0.0, 0.568), (1.86, 0.56, K), (1.86, 0.485, K), (0.0, 0.48)], BP, .9, 2.1, role="texture", curve=False)
        for i, (a, b) in enumerate(BAYS):
            far = front and i == 1
            slits = bars(a + 0.03, 4, 0.26, 0.12, (0.0, 0.01, -0.008, 0.006), 0.71, 0.96) if i == 1 else bars(a + 0.02, 4, 0.15, 0.1, (0.0, 0.006, -0.006, 0.004), 0.71, 0.96)
            s.wash(V, f"balustrade-{i}", rails[i], band(a, b, 0.62, 1.04, 0.01), NP if far else NT, .8 if far else .6, 2.3, role="texture", curve=False, holes=slits)
        s.wash(V, "frame", posts[1], comb(((-2.0, -1.86, 0.01), (-0.87, -0.73, -0.008), (0.73, 0.87, 0.008), (1.86, 2.0, -0.01)), 0.1, 2.32, 1.62, 2.26, 0.05), NP, .85, 3, curve=False)
        s.glaze(V, "frame-shade", posts[3], [(1.925, 0.16, K), (1.985, 0.16, K), (1.985, 2.27, K), (1.0, 2.27, K), (1.3, 2.25), (1.5, 2.2), (1.88, 1.72, K)], NT, .65, 3.1)
        s.wash(V, "roof", cfg["roof"], [(-2.45, 2.28, K), (-2.46, 2.39, K), (-1.25, 3.2), (-0.12, 4.0, K), (0.12, 4.0, K), (1.25, 3.2), (2.46, 2.39, K), (2.45, 2.28, K), (1.0, 2.27), (-1.0, 2.29)], NP, .85, 5)
        s.glaze(V, "roof-warm", cfg["roof"], [(-0.85, 2.33), (0.1, 2.32), (0.8, 2.34), (0.5, 2.5), (-0.3, 2.54), (-0.7, 2.47)], BP, .85, 5.1)
        if front: s.glaze(V, "roof-shade-flat", cfg["roof"], [(1.3, 2.42, K), (2.26, 2.42, K), (1.8, 2.74), (1.25, 3.12), (0.7, 3.5), (0.22, 3.84, K), (0.5, 3.4), (0.9, 2.95), (1.2, 2.6)], NT, .65, 5.2)
        s.pencil(V, "hip", cfg["roof"], [(-1.0, 2.42), (-0.52, 3.2), (-0.1, 3.94)], 5.6)
        s.wash(V, "cap", "finial", [(-0.31, 3.9, K), (-0.16, 4.01), (-0.03, 4.15), (0.03, 4.15), (0.17, 4.01), (0.31, 3.9, K), (0.0, 3.89)], UP, .85, 6)
        s.glaze(V, "cap-shade", "finial", [(0.06, 3.925), (0.25, 3.92), (0.12, 4.02), (0.06, 4.08)], NT, .65, 6.1)
        s.wash(V, "finial", "finial", [(-0.045, 4.12, K), (-0.04, 4.25), (-0.09, 4.335), (-0.04, 4.41), (0.0, 4.502, K), (0.04, 4.41), (0.09, 4.335), (0.04, 4.25), (0.045, 4.12, K)], NP, .85, 6.2, role="texture")
    s.ground(P_, "ground", ROOT, [(1.2, -2.66), (2.4, -1.8), (2.8, -0.2), (2.62, 1.0), (3.0, -0.4), (2.8, -2.0), (1.7, -3.0)])
    s.wash(P_, "roof", "roof-0", octagon([2.652, 2.66, 2.645, 2.655, 2.65, 2.642, 2.658, 2.652], [2.44, 2.455, 2.445, 2.44, 2.452, 2.446, 2.44, 2.45]), NP, .85, 5, curve=False)
    for j, deg in enumerate((22.5, 67.5, 112.5, 157.5)):
        s.pencil(P_, f"hip-{j}", "roof-0", [pol(2.56, deg), pol(0.02, deg + 40), pol(2.56, deg + 180)], 5.6)
    pen(p, 0.13, "hip", "hip-0", "hip-1", "hip-2", "hip-3")
    facet(p, "roof-shade", 7, [(-0.55, 0.1, K), (0.3, 0.09), (0.86, 0.1, K), (0.62, 0.75), (0.34, 1.6), (0.1, 2.35, K), (0.02, 1.7), (-0.1, 1.0), (-0.3, 0.5)], SH, NT, .65, 5.2, -0.045, 0.0, views=(E_, P_), deep=.5)
    facet(p, "moss", 4, [(-0.7, 0.12), (-0.1, 0.1), (0.6, 0.13), (0.42, 0.5), (0.16, 0.8), (0.05, 1.15), (-0.12, 1.2), (-0.2, 0.85), (-0.45, 0.6), (-0.68, 0.36)], MO, SG, .7, 5.3, -0.05, 0.0, deep=.5)
    facet(p, "moss-5", 5, [(0.0, 0.12), (0.45, 0.1), (0.82, 0.13), (0.66, 0.45), (0.44, 0.72), (0.3, 1.08), (0.16, 0.8), (0.1, 0.45)], MO, SG, .7, 5.3, -0.05, 0.0, deep=.5)
    facet(p, "patch", 7, [(-0.38, 0.52, K), (0.36, 0.53, K), (0.35, 1.4, K), (-0.37, 1.4, K)], SF, YP, .9, 5.4, -0.07, 0.0, under=True, deep=.75)
    s.wash(P_, "cap", "finial", ring(0.0, 0.0, [0.31, 0.3, 0.32, 0.305, 0.31, 0.3]), UP, .85, 6)
    s.glaze(P_, "cap-shade", "finial", [(0.06, -0.05), (0.25, -0.08), (0.17, -0.2), (0.07, -0.25)], NT, .65, 6.1)
    s.wash(P_, "finial", "finial", ring(0.0, 0.0, [0.09, 0.084, 0.092, 0.086, 0.088]), NP, .85, 6.2, role="texture")
    plinth3(p, [2.383, 2.392, 2.374, 2.386, 2.38, 2.372, 2.39, 2.38], 0.03)
    posts3(p, 0.073, -0.05, (0.06, 0.05))
    p.add(cut("plates", "beam-0", LW, NP, [(w, u - 1.93) for w, u in crown([2.165, 2.17, 2.16, 2.166, 2.165, 2.16, 2.17, 2.164])], "zx", -0.09, 0.09, tone=.65, holes=[[(w, u - 1.93) for w, u in crown([2.01, 2.012, 2.008, 2.01, 2.012, 2.01, 2.008, 2.01])]]),
          cut("roof", "roof-0", SH, NP, [(w, u - 1.6) for w, u in crown([2.652, 2.66, 2.645, 2.655, 2.65, 2.642, 2.658, 2.652])], "zx", -0.692, 1.12, tone=.65, taperTo=[1.0, 0.03]))
    braces3(p, 0.055)
    railing3(p, (0.1, 0.07, 1.005), None, (3, 0.12, 0.38, 0.36, 0.8), (0.405, 0.075, 1.3, 0.52), (0.12, 0.4, 0.86))
    cap3(p, [(-0.194, 0.0), (-0.194, 0.31), (-0.09, 0.19), (0.02, 0.08), (0.075, 0.0)], [(0.03, 0.0), (0.03, 0.05), (0.15, 0.045), (0.243, 0.09), (0.33, 0.045), (0.41, 0.0)], ((0.13, -0.12, -0.13), (0.14, 0.08, 0.12)))


def s500(p):
    s = p.s
    for V, cfg in SIDES.items():
        s.ground(V, "ground", ROOT, [(-2.8, 0.0), (0.2, 0.05), (3.05, 0.0), (3.2, -0.14), (0.5, -0.22), (-2.7, -0.13)])
        holes = [[(a, 0.17, K), (a + 0.01, 1.85, K), ((a + b) / 2, 2.14, K), (b - 0.01, 1.85, K), (b, 0.17, K)] for a, b in ((-1.85, -0.88), (-0.72, 0.72), (0.88, 1.85))]
        s.wash(V, "frame", "slab", [(-2.2, 0.0, K), (-2.21, 0.16, K), (-2.01, 0.16, K), (-2.0, 2.31, K), (2.0, 2.31, K), (2.01, 0.16, K), (2.21, 0.16, K), (2.2, 0.0, K)], NP, .85, 1, role="texture", curve=False, holes=holes)
        s.wash(V, "balustrade", cfg["rails"][1], [(-1.86, 0.56, K), (-1.87, 1.04, K), (-0.5, 1.07), (0.8, 1.03), (1.86, 1.05, K), (1.87, 0.56, K), (0.6, 0.54), (-0.7, 0.58)], NT, .6, 2, role="texture", curve=False)
        s.wash(V, "roof", cfg["roof"], [(-2.45, 2.28, K), (-2.46, 2.4, K), (-0.1, 4.02, K), (0.1, 4.02, K), (2.46, 2.4, K), (2.45, 2.28, K), (0.0, 2.26)], NP, .85, 5)
        s.glaze(V, "roof-drop", cfg["roof"], [(1.0, 2.4, K), (2.2, 2.42, K), (1.3, 3.05), (0.3, 3.72, K), (0.8, 3.0)], NT, .65, 5.2)
        s.wash(V, "cap", "finial", [(-0.31, 3.9, K), (-0.08, 4.16), (0.0, 4.502, K), (0.08, 4.16), (0.31, 3.9, K)], UP, .85, 6, role="texture")
    s.ground(P_, "ground", ROOT, [(1.3, -2.7), (2.6, -1.6), (2.75, 0.6), (3.2, -0.6), (2.9, -2.3), (1.8, -3.2)])
    s.wash(P_, "roof", "roof-0", [(*pol(r, 22.5 + 45 * j), K) for j, r in enumerate([2.652, 2.665, 2.64, 2.655, 2.65, 2.64, 2.66, 2.652])], NP, .85, 5, curve=False)
    facet(p, "roof-drop", 7, [(-0.4, 0.15, K), (0.3, 0.14), (0.8, 0.16, K), (0.5, 1.0), (0.2, 1.9, K), (0.0, 1.2)], SH, NT, .65, 5.2, -0.09, 0.0, views=(P_,), deep=.5)
    facet(p, "moss", 4, [(-0.75, 0.15), (0.0, 0.13), (0.7, 0.16), (0.3, 0.8), (0.05, 1.3), (-0.2, 1.15), (-0.5, 0.6)], MO, SG, .7, 5.3, -0.09, 0.0, views=(P_,), deep=.5)
    s.wash(P_, "cap", "finial", ring(0.0, 0.0, [0.31, 0.3, 0.32, 0.3, 0.31]), UP, .85, 6, role="texture")
    p.add(cut("plinth", "slab", CO, NP, crown([2.383, 2.395, 2.372, 2.386, 2.38, 2.37, 2.392, 2.38]), "zx", 0.0, 0.1, tone=.7),
          cut("roof", "roof-0", SH, NP, [(w, u - 1.6) for w, u in crown([2.652, 2.665, 2.64, 2.655, 2.65, 2.64, 2.66, 2.652])], "zx", -0.692, 1.12, tone=.65, taperTo=[1.0, 0.03]),
          lathe("cap", "finial", ZN, UP, [(-0.194, 0.0), (-0.194, 0.31), (-0.05, 0.14), (0.07, 0.08), (0.25, 0.075), (0.41, 0.0)], [0, 1, 0], (0, 0, 0), tone=.7),
          blob("cap-shade", "finial", ZN, NT, (0.14, -0.11, -0.14), (0.15, 0.09, 0.13), role="texture", tone=.5, q=turn("v", 45)))
    for j in range(8):
        p.add(soft(f"post-{j}", f"post-{j}", LW, NP, [(-0.05, 0, 0, 0.078, 0.078, 5), (1.1, 0.004, -0.004, 0.074, 0.075, 5), (2.2, 0, 0, 0.078, 0.078, 5)], tone=.65))
    for k in range(1, 8):
        p.add(slab(f"balustrade-{k}", f"rail-{k}", LW, NT, (0.09, 0.6, 1.5), p.local(f"rail-{k}", side(k, 1.93, 0, 0.74)), role="texture", tone=.5, round=0.03, q=faces(k)),
              slab(f"seat-{k}", f"bench-{k}", LO, BP, (0.4, 0.15, 1.3), p.local(f"bench-{k}", side(k, 1.65, 0, 0.5)), tone=.7, round=0.04, q=faces(k)))


SHEETS = [
    (50, s50,
     [("The pavilion as built, form by form: plinth with granulation, shoes, four posts and their brace arches as one greyed wash with the open triangles over the braces left as paper, seat lines in sienna, the baluster band as one dark band with ten paper slits per bay, rafter tails in sienna under a dark fascia, three roof facets in pencil with hip bands, moss, the fresh patch, zinc cap and turned finial.", "Der Pavillon wie gebaut, Form für Form: Sockel mit Granulation, Pfostenschuhe, vier Pfosten mit ihren Kopfbandbögen als eine vergraute Lavierung, die offenen Dreiecke über den Kopfbändern als Papier, Sitzlinien in Siena, das Staketenband als ein dunkles Band mit zehn Papierschlitzen je Feld, Sparrenköpfe in Siena unter einer dunklen Traufkante, drei Dachflächen in Bleistift mit Gratbändern, Moos, der frische Flicken, Zinkhaube und gedrechselte Spitze."),
      ("True sizes; pales painted 45 mm wide (38 mm in the oblique bays) instead of 35 mm, nine per bay instead of eleven.", "Wahre Masse; Staketen 45 mm breit gemalt (38 mm in den schrägen Feldern) statt 35 mm, neun je Feld statt elf."),
      ("Rails and pales are one band; plates hide behind the fascia; shingles are five open pencil courses; the far side shows only through the entrance bay of the front view, cooled with shadow blue.", "Riegel und Staketen sind ein Band; die Pfetten liegen hinter der Traufkante; die Schindeln sind fünf offene Bleistiftreihen; die Rückseite zeigt sich nur durch das Eingangsfeld der Vorderansicht, mit Schattenblau gekühlt."),
      ("Common rafters, boarding, ledgers and bearers of the bench, king post and pendant (hidden by the roof), the worn hollow in the ground (outside the envelope).", "Sparren, Schalung, Streichbalken und Träger der Bank, Kaiserstiel und Zapfen (vom Dach verdeckt), die ausgetretene Mulde im Boden (ausserhalb der Hülle).")],
     [("Eight roof plates lying on the 35 degree facets with the shadow facet as a 22 mm proud plate in full neutral tint, two cool touches beside it, moss plates and two cushions, the ochre patch, hip bands as brush strokes, rafter tails, soft posts on zinc-blue shoes, plates, sixteen brace strokes, king post with pendant, seats, legs, rails and nine pales per side.", "Acht Dachplatten auf den 35-Grad-Flächen, die Schattenfläche als 22 mm vorstehende Platte in voller Neutraltinte, zwei kühle Tupfer daneben, Moosplatten und zwei Polster, der ockerfarbene Flicken, Gratbänder als Pinselstriche, Sparrenköpfe, weiche Pfosten auf zinkblauen Schuhen, Pfetten, sechzehn Kopfbandstriche, Kaiserstiel mit Zapfen, Sitze, Beine, Riegel und neun Staketen je Seite."),
      ("Roof plates 90 mm thick, braces as 92 mm round strokes, pales 45 mm.", "Dachplatten 90 mm dick, Kopfbänder als runde Striche von 92 mm, Staketen 45 mm."),
      ("Each roof side is one plate (boarding, shingles and rafters merged); rafter tails are level stubs.", "Jede Dachseite ist eine Platte (Schalung, Schindeln und Sparren vereint); die Sparrenköpfe sind waagrechte Stummel."),
      ("Ground wash, carved initials, shingle courses (paint and pencil on the paper).", "Bodenlavierung, eingeritzte Initialen, Schindelreihen (Farbe und Bleistift auf dem Papier).")]),
    (100, s100,
     [("Small forms merged: frame with brace arches and paper triangles, seat and legs without a line, the baluster band with six slits per bay, five rafter tails, three roof facets with two shingle courses, moss, patch, cap and finial.", "Kleine Formen vereint: Gerüst mit Kopfbandbögen und Papierdreiecken, Sitz und Beine ohne Linie, das Staketenband mit sechs Schlitzen je Feld, fünf Sparrenköpfe, drei Dachflächen mit zwei Schindelreihen, Moos, Flicken, Haube und Spitze."),
      ("Pales painted 70 mm wide (58 mm oblique), five per bay; rafter tails 100 mm.", "Staketen 70 mm breit gemalt (58 mm schräg), fünf je Feld; Sparrenköpfe 100 mm."),
      ("Posts run down to the plinth, shoes are gone; one shade on the two right posts, one cool glaze under the eave.", "Die Pfosten laufen bis zum Sockel, die Schuhe entfallen; ein Schatten an den zwei rechten Pfosten, eine kühle Lasur unter der Traufe."),
      ("Initials, drying checks but one, hip bands, white rust, pendant.", "Initialen, Trockenrisse bis auf einen, Gratbänder, Weissrost, Zapfen.")],
     [("Eight roof plates with the shadow plate 30 mm proud and one cool touch, three moss plates, the patch, posts, plates, braces, king post, seats, legs, rails and five pales per side.", "Acht Dachplatten mit der 30 mm vorstehenden Schattenplatte und einem kühlen Tupfer, drei Moosplatten, der Flicken, Pfosten, Pfetten, Kopfbänder, Kaiserstiel, Sitze, Beine, Riegel und fünf Staketen je Seite."),
      ("Roof plates 100 mm, braces 100 mm round, pales 70 mm.", "Dachplatten 100 mm, Kopfbänder 100 mm rund, Staketen 70 mm."),
      ("Three rafter tails per side as stubs; the finial is one turned body of four rings.", "Drei Sparrenköpfe je Seite als Stummel; die Spitze ist ein Drehkörper aus vier Ringen."),
      ("Shoes, hip bands, moss cushions, pendant, ground wash.", "Schuhe, Gratbänder, Moospolster, Zapfen, Bodenlavierung.")]),
    (200, s200,
     [("One wash per mass: plinth, the frame of four posts with filled brace haunches, the roof as one triangle, the cap; the seat as one sienna line, the baluster band dark with four slits per bay, one shade on the right post, the shadow facet, a warm remnant at the eave, moss and patch as touches, one pencil hip (four hip lines in plan).", "Eine Lavierung je Masse: Sockel, das Gerüst aus vier Pfosten mit gefüllten Kopfbandzwickeln, das Dach als ein Dreieck, die Haube; der Sitz als eine Siena-Linie, das Staketenband dunkel mit vier Schlitzen je Feld, ein Schatten am rechten Pfosten, die Schattenfläche, ein warmer Rest an der Traufe, Moos und Flicken als Tupfer, ein Grat in Bleistift (vier Gratlinien im Grundriss)."),
      ("Pales 120 mm (100 mm oblique), three per bay; seat line 75 mm; finial 90 mm.", "Staketen 120 mm (100 mm schräg), drei je Feld; Sitzlinie 75 mm; Spitze 90 mm."),
      ("Braces and posts are one comb, the triangles over the braces are filled; fascia and rafter tails merge into the roof wash.", "Kopfbänder und Pfosten sind ein Kamm, die Dreiecke über den Kopfbändern sind gefüllt; Traufkante und Sparrenköpfe gehen in der Dachlavierung auf."),
      ("Bench legs, lower rail as its own line, shingle courses, hip bands, tag, checks.", "Bankbeine, unterer Riegel als eigene Linie, Schindelreihen, Gratbänder, Marke, Risse.")],
     [("The roof is one eight-sided pyramid with the shadow facet as a 45 mm proud plate, two moss plates and the patch; plinth with a dark skirt, posts, one plate ring, braces, top rail with three pales and a seat on two legs per side.", "Das Dach ist eine achtseitige Pyramide mit der Schattenfläche als 45 mm vorstehende Platte, zwei Moosplatten und dem Flicken; Sockel mit dunklem Saum, Pfosten, ein Pfettenring, Kopfbänder, oberer Riegel mit drei Staketen und ein Sitz auf zwei Beinen je Seite."),
      ("Pales 120 mm, braces 110 mm round, seat 75 mm.", "Staketen 120 mm, Kopfbänder 110 mm rund, Sitz 75 mm."),
      ("The pyramid is solid; the bench legs are two 120 mm blocks per side.", "Die Pyramide ist massiv; die Bankbeine sind zwei Blöcke von 120 mm je Seite."),
      ("Lower rail, rafter tails, king post, ground wash.", "Unterer Riegel, Sparrenköpfe, Kaiserstiel, Bodenlavierung.")]),
    (500, s500,
     [("The sign of the pavilion: the roof triangle as the one shape in pencil with a neutral drop on the right, plinth and posts as one pale blot with three paper bays, a dark band for bench and balustrade, the cap and finial as one ultramarine spire.", "Das Zeichen des Pavillons: das Dachdreieck als einzige Form in Bleistift mit einem neutralen Tropfen rechts, Sockel und Pfosten als ein heller Fleck mit drei Papierfeldern, ein dunkles Band für Bank und Brüstung, Haube und Spitze als eine Spitze in Ultramarin."),
      ("Posts 150 mm, plinth 160 mm high, band 480 mm, spire 160 mm at half height.", "Pfosten 150 mm, Sockel 160 mm hoch, Band 480 mm, Spitze 160 mm auf halber Höhe."),
      ("Bench and balustrade are one band; cap and finial are one spire; braces are the pointed heads of the bays.", "Bank und Brüstung sind ein Band; Haube und Spitze sind eine Spitze; die Kopfbänder sind die spitzen Köpfe der Felder."),
      ("Pales, moss in the elevations, patch, pencil details.", "Staketen, Moos in den Ansichten, Flicken, Bleistiftdetails.")],
     [("A plinth, eight posts, the roof pyramid with the shadow facet as a 90 mm proud plate and one moss plate, a dark balustrade slab and a sienna seat block per side, the spire with a neutral touch.", "Ein Sockel, acht Pfosten, die Dachpyramide mit der Schattenfläche als 90 mm vorstehende Platte und einer Moosplatte, je Seite eine dunkle Brüstungsplatte und ein Sitzblock in Siena, die Spitze mit einem neutralen Tupfer."),
      ("Posts 156 mm, balustrade slab 90 by 600 mm, seat block 150 mm.", "Pfosten 156 mm, Brüstungsplatte 90 auf 600 mm, Sitzblock 150 mm."),
      ("Cap and finial are one turned body on the lifting bone.", "Haube und Spitze sind ein Drehkörper am hebenden Knochen."),
      ("Plates, braces, pales, patch, ground wash.", "Pfetten, Kopfbänder, Staketen, Flicken, Bodenlavierung.")]),
]
only = [int(a) for a in sys.argv[1:]]
for scale, artist, drawn, modelled in SHEETS:
    if only and scale not in only: continue
    page = Garden(PATH, scale, {})
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
