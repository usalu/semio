"""🍂 Used compost bin row in aquarell at 1:50, 1:100, 1:200 and 1:500: greyed larch slats as pale neutral washes with paper air gaps, black rotten foot timber with a ragged fringe, one fresh ochre slat over the gap of the broken one, three heaps as wet green, warm sienna and dark sienna bodies, the fresh one bulging over the posts. Every number is placed by hand."""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, ALL, text, ring, soft, slab, cut
from garden import Garden, orient

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🪑️objects/used-compost-bins", "ground"
LW, LR, LN, GR, GW, CH, CM = "larch-weathered", "larch-rotten", "larch-new", "galv-rusted", "green-waste", "compost-hot", "compost-mature"
NT, NP, BS, BP, YO, YP, UP, SB, SG, SP, SE = "neutral-tint", "neutral-tint-pale", "burnt-sienna", "burnt-sienna-pale", "yellow-ochre", "yellow-ochre-pale", "ultramarine-pale", "shadow-blue", "sap-green", "sap-green-pale", "sepia"
INK = {"green": (GW, SP, .85), "green2": (GW, SG, .65), "hot": (CH, BP, .85), "hot2": (CH, BS, .65), "mature": (CM, BS, .7), "mature2": (CM, SE, .5)}
NOTES = text("Used larch compost bins, painted wet: slats, boards and posts are a pale neutral wash on greyed timber with a neutral touch toward the lower right and a warm sienna remnant, the air gaps stay paper and let the heaps show; rotten foot timber is laid in neutral tint with a ragged fringe and a sepia core, the replaced slat and board are fresh ochre, the sleeves pale ultramarine with a sienna run; the fresh heap is sap green and bulges over the posts, the hot heap warm pale sienna, the mature compost full sienna with sepia.",
             "Gebrauchte Kompostanlage aus Lärche, nass gemalt: Latten, Bretter und Pfosten sind eine helle Neutraltinte auf vergrautem Holz mit einem neutralen Tupfer unten rechts und einem warmen Siena-Rest, die Luftspalten bleiben Papier und lassen die Haufen sehen; faules Fussholz liegt in Neutraltinte mit ausgefranstem Rand und Sepiakern, die ersetzte Latte und das ersetzte Brett sind frisches Ocker, die Hülsen helles Ultramarin mit einem Siena-Lauf;"
             " der frische Haufen ist saftgrün und wölbt sich über die Pfosten, der heisse Haufen warmes helles Siena, der reife Kompost volles Siena mit Sepia.")
AX = {E_: (0, 1, 2), F_: (2, 1, 0), P_: (0, 2, 1)}
POSTS = [(f"post-{row}{n + 1}", x, z) for row, x in (("r", -0.645), ("f", 0.645)) for n, z in enumerate((-1.935, -0.645, 0.645, 1.935))]
LOOSE = (("c", 0.32, 0.48, (0.002, -0.002, 0.0)), ("d", 0.48, 0.64, (-0.002, 0.002, 0.002)), ("e", 0.64, 0.8, (0.0, -0.002, -0.002)), ("f", 0.8, 0.96, (0.002, 0.0, 0.002)))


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


def rect(a0, b0, a1, b1, sway=(0, 0, 0, 0), bow=0.0):
    """▭ A member with four lifted-brush corners, each shifted by hand, and bowed long edges."""
    mid = (a0 + a1) / 2
    return [(a0 + sway[0], b0, K), (a0 + sway[1], b1, K), (mid, b1 + bow), (a1 + sway[2], b1, K), (a1 + sway[3], b0, K), (mid, b0 - bow / 2)]


def box(p, id, bone, material, swatch, x, y, z, role="body", tone=.7, soften=0.005, step=None, count=0):
    """📦 A softened box between world extents, written in the frame of its bone; `step` repeats it."""
    f = p.s.bones[bone]["frame"]
    lo, hi = (x[0], y[0], z[0]), (x[1], y[1], z[1])
    size = [abs(sum(f[a][m] * (hi[m] - lo[m]) for m in range(3))) for a in "uvw"]
    extra = {"repeat": {"count": count, "translation": [round(sum(f[a][m] * step[m] for m in range(3)), 5) for a in "uvw"]}} if count else {}
    p.add(slab(id, bone, material, swatch, size, p.local(bone, [(a + b) / 2 for a, b in zip(lo, hi)]), role=role, tone=tone, round=min(soften, min(size) / 2.5), **extra))


def plate(p, id, bone, material, swatch, view, outline, lo, hi, role="texture", tone=.5, smooth=True):
    """🍂 A hand outline of one view pushed through from `lo` to `hi` along the axis that view looks along (world metres)."""
    i, j, k = AX[view]
    f = p.s.bones[bone]["frame"]
    n = next(m for m in range(3) if abs(f["uvw"[m]][k]) > .5)
    c, d = ((1, 2), (2, 0), (0, 1))[n]
    local = []
    for q in (rounded(outline) if smooth else outline):
        w = [0.0, 0.0, 0.0]
        w[i], w[j] = q[0], q[1]
        local.append(p.local(bone, w))
    ends = []
    for h in (lo, hi):
        w = [0.0, 0.0, 0.0]
        w[k] = h
        ends.append(p.local(bone, w)[n])
    p.add(cut(id, bone, material, swatch, [(q[c], q[d]) for q in local], ("yz", "zx", "xy")[n], min(ends), max(ends), role=role, tone=tone))


def heap(p, name, bone, ink, z, rings, paper=0, line=True, touch=False, views=ALL):
    """⛰️ A heap or its second touch as one soft body for drawing and model: rings (x, y, z, half x, half z[, exponent]) stacked upward, paper laid under it where it must hide what lies behind."""
    material, swatch, tone = INK[ink]
    f = p.s.bones[bone]["frame"]
    q = orient([[f[a][0], -f[a][2], f[a][1]] for a in "uvw"])
    sections = [(*p.local(bone, r[:3]), *r[3:]) for r in rings]
    for n in range(paper): p._loft(f"{name}-paper-{n}", bone, sections, q, "paper", .95, z - 0.02 + 0.01 * n, "texture", views)
    p._loft(name, bone, sections, q, swatch, tone, z, "body" if line and not touch else "texture", views)
    p.add(soft(name, bone, material, swatch, sections, rot=q, tone=tone - .12, role="texture" if touch else "body"))


def touch(p, name, bone, ink, order, rings, crescent):
    """🌒 The second touch of a heap: a soft body proud on its shadow flank for both elevations and the model, a hand-laid crescent hugging the lower right in plan (dx, dz from the heap axis)."""
    heap(p, name, bone, ink, (order, 1.3, 1.3), rings, touch=True, views=(E_, F_))
    cz = p.s.bones[bone]["frame"]["o"][2]
    p.s.glaze(P_, name, bone, [(-0.03 + a, cz + b, *k) for a, b, *k in crescent], INK[ink][1], .65, 1.3)


def loose(p, half, z, line=True):
    """🪵 The four boards that are lifted out of bay 2, each a body on its own swinging bone with paper under it; a board thicker than the true 24 mm grows towards the heap only, because its outer face at 0.657 m is the one it lies on when laid out."""
    x = min(0.645, 0.655 - half)
    for name, y0, y1, sway in LOOSE:
        bone, yc, high = f"board-2{name}", (y0 + y1) / 2, (y1 - y0) / 2
        points = [(*p.local(bone, (x + sway[0], yc, -0.595)), half, high, 6), (*p.local(bone, (x + sway[1], yc + sway[2], 0.0)), half, high - 0.002, 6), (*p.local(bone, (x + sway[2], yc, 0.595)), half, high, 6)]
        for n in range(2): p.tube(f"board-2{name}-paper-{n}", bone, points, "paper", LW, .95, z - 0.02 + 0.01 * n, line=False, solid=False, tips=False)
        p.tube(f"board-2{name}", bone, points, NP, LW, .85, z, line=line, tips=False)


def gaps(rows, gone, jag, x0=-0.69, x1=0.69):
    """🕳️ The air gaps of a slat wall as paper holes; the gap of the broken slat keeps its two stumps with torn ends."""
    out, i = [], 0
    while i < len(rows) - 1:
        a, b = rows[i][1], rows[i + 1][0]
        if i + 1 == gone:
            a1, b1 = rows[gone][1], rows[gone + 1][0]
            l, r = jag
            out.append([(x0 + 0.004, a, K), (x0 + 0.003, b, K), (l, b, K), (l + 0.03, (b + a1) / 2 + 0.01, K), (l - 0.01, a1, K), (x0 + 0.003, a1, K), (x0 + 0.004, b1, K), (x1 - 0.004, b1, K), (x1 - 0.003, a1, K), (r, a1, K), (r - 0.035, (b + a1) / 2 - 0.015, K), (r + 0.012, b, K), (x1 - 0.003, b, K), (x1 - 0.004, a, K)])
            i += 2
        else:
            out.append([(x0 + 0.004, a, K), (x0 + 0.003, b, K), ((x0 + x1) / 2, b + 0.003), (x1 - 0.004, b, K), (x1 - 0.003, a, K), ((x0 + x1) / 2, a + 0.002)])
            i += 1
    return out


def fringe(a0, a1, y, teeth):
    """🦷 The ragged upper edge of rotten timber: hand-placed teeth (position along the member 0..1, height)."""
    return [(a0 + (a1 - a0) * t, y + h, K) for t, h in teeth]


def side_wall(s, rows, gone, fresh, jag, thick, low, z=5.0):
    """🧱 The right outer wall in the side view: one pale wash with its air gaps as paper, laid on paper so the heap behind shows only through the gaps."""
    holes = gaps(rows, gone, jag)
    outline = [(-0.69, rows[0][0], K), (-0.693, 0.5), (-0.69, rows[-1][1], K), (0.0, rows[-1][1] + 0.004), (0.69, rows[-1][1], K), (0.693, 0.5), (0.69, rows[0][0], K)] + low
    for n in range(2): s.wash(E_, f"wall-1-paper-{n}", "wall-1", outline, "paper", .95, z - 0.02 + 0.01 * n, role="texture", curve=False, holes=holes)
    s.wash(E_, "wall-1", "wall-1", outline, NP, .88, z, curve=False, holes=holes)
    a, b = rows[fresh]
    s.wash(E_, "wall-1-fresh", "wall-1", [(-0.686, a + 0.003, K), (-0.687, b - 0.003, K), (0.0, b - 0.001), (0.686, b - 0.003, K), (0.687, a + 0.003, K), (0.0, a + 0.004)], YP, .9, z + 0.1, role="texture", curve=False)
    for j, (a, b) in enumerate(rows):
        s.wash(E_, f"rear-end-{j}", "wall-rear", rect(-0.69 - thick, a, -0.69, b), NT if j == 0 else NP, .7 if j == 0 else .85, z, role="texture", curve=False)


def ends(s, rows, gone, fresh, thick, z=4.5):
    """🪵 The slat ends of the two outer walls beside the corner posts in the front view."""
    for j, (a, b) in enumerate(rows):
        for name, z0, z1 in (("wall-1", -1.98 - thick, -1.98), ("wall-4", 1.98, 1.98 + thick)):
            if name == "wall-1" and j == gone: continue
            s.wash(F_, f"{name}-end-{j}", name, rect(z0, a, z1, b), NT if j == 0 else YO if name == "wall-1" and j == fresh else NP, .7 if j == 0 else .85, z, role="texture", curve=False)


def post2(s, view, name, c, wide, z, paper=0, slope=0.015, shade=True, line=True):
    """📍 One post in a view: paper under it where it hides something, the pale wash with a sloped head, a neutral touch down its right side."""
    half = wide / 2
    outline = [(c - half, 0.0, K), (c - half - 0.002, 0.55), (c - half, 1.1, K), (c + half, 1.1 - slope, K), (c + half + 0.002, 0.55), (c + half, 0.0, K)]
    for n in range(paper): s.glaze(view, f"{name}-paper-{n}", name, outline, "paper", .95, z - 0.02 + 0.01 * n, curve=False)
    s.wash(view, name, name, outline, NP, .88, z, role="body" if line else "texture", curve=False)
    if shade: s.glaze(view, f"{name}-shade", name, [(c + half * 0.2, 0.2), (c + half - 0.008, 0.19, K), (c + half - 0.008, 1.0, K), (c + half * 0.4, 0.62)], NT, .65, z + 0.05)


def sleeve2(s, view, name, c, wide, high, z, run=True):
    """🔩 The collar of a ground sleeve at a post foot with its rust run."""
    s.wash(view, f"{name}-sleeve", name, rect(c - wide / 2, 0.0, c + wide / 2, high, (0, -0.002, 0.002, 0)), UP, .85, z, role="texture", curve=False)
    if run: s.glaze(view, f"{name}-rust", name, [(c - 0.01, high - 0.01), (c + 0.03, high - 0.015), (c + 0.034, high * 0.5), (c + 0.02, high * 0.16), (c + 0.004, high * 0.5)], BS, .6, z + 0.02)


def panel2(s, bay, z0, z1, top, rot, teeth, shade, z=3.0, line=True, paper=2):
    """🚪 The fixed front boards of one bay: paper, the pale wash, the black rotten bottom board with its fringe, the neutral touch toward the lower right."""
    bone = f"boards-{bay}"
    outline = [(z0, 0.0, K), (z0 - 0.003, top / 2), (z0, top, K), ((z0 + z1) / 2, top + 0.004), (z1, top, K), (z1 + 0.003, top / 2), (z1, 0.0, K), ((z0 + z1) / 2, -0.003)]
    for n in range(paper): s.glaze(F_, f"boards-{bay}-paper-{n}", bone, outline, "paper", .95, z - 0.02 + 0.01 * n, curve=False)
    s.wash(F_, f"boards-{bay}", bone, outline, NP, .88, z, role="body" if line else "texture", curve=False)
    s.wash(F_, f"boards-{bay}-rot", bone, [(z0 + 0.006, 0.006, K)] + fringe(z0 + 0.006, z1 - 0.006, rot, teeth) + [(z1 - 0.006, 0.006, K)], NT, .65, z + 0.05, role="texture", curve=False)
    if shade: s.glaze(F_, f"boards-{bay}-shade", bone, shade, NT, .65, z + 0.06)


def frame3(p, post, sleeve, shade):
    """📍 Eight soft posts, their sleeve collars and the neutral touch on the front face of the four front posts."""
    half, lean = post
    for n, (name, x, z) in enumerate(POSTS):
        d = lean * (1, -1, 0.5, -0.5)[n % 4]
        p.add(soft(name, name, LW, NP, [(0.0, 0, 0, half, half, 5), (0.55, d, -d, half - 0.003, half - 0.002, 5), (1.094, 0, 0, half, half, 5)], tone=.68))
        if sleeve: p.add(slab(f"{name}-sleeve", name, GR, UP, (sleeve[1], sleeve[0], sleeve[0]), (sleeve[1] / 2, 0, 0), tone=.62, round=0.004))
        if x > 0 and shade: box(p, f"{name}-shade", name, LW, NT, (x + half - 0.004, x + half + shade), (0.19, 1.0), (z + half * 0.2, z + half - 0.008), role="texture", tone=.5, soften=shade / 2)


def walls3(p, rows, gone, fresh, thick, jag=None):
    """🧱 Rear wall, two outer walls and two partitions as slats: the black foot slat, the grey ones, on the right outer wall the stumps of the broken slat and the fresh one."""
    places = (("wall-rear", (-0.69 - thick, -0.69), (-1.98 - thick, 1.98 + thick)), ("wall-1", (-0.69, 0.69), (-1.98 - thick, -1.98)), ("wall-2", (-0.69, 0.6), (-0.69 - thick, -0.69)), ("wall-3", (-0.69, 0.6), (0.69, 0.69 + thick)), ("wall-4", (-0.69, 0.69), (1.98, 1.98 + thick)))
    for bone, x, z in places:
        for j, (a, b) in enumerate(rows):
            if bone == "wall-1" and j == gone:
                if jag:
                    box(p, "wall-1-stump-rear", bone, LW, NP, (-0.69, jag[0]), (a, b), z, tone=.68)
                    box(p, "wall-1-stump-front", bone, LW, NP, (jag[1], 0.69), (a, b), z, tone=.68)
                continue
            new = bone == "wall-1" and j == fresh
            box(p, f"{bone}-slat-{j}", bone, LR if j == 0 else LN if new else LW, NT if j == 0 else YP if new else NP, x, (a, b), z, role="texture" if j == 0 else "body", tone=.45 if j == 0 else .7, soften=min(0.008, thick / 3))


def stack2(s, z=6.0, joints=2, line=True, lean=0.006):
    """📚 The three boards laid on the ground in front of bay 3: one wash in every view, its joints in pencil."""
    f = [(0.675, 0.0, K), (0.672, 0.072, K), (1.3, 0.075), (1.915, 0.072, K), (1.912, 0.0, K)]
    e = [(0.765, 0.0, K), (0.765 - lean, 0.072, K), (0.96, 0.072 + lean / 2, K), (0.96 - lean / 2, 0.0, K)]
    pl = [(0.765, 0.675, K), (0.765 - lean, 1.3), (0.765, 1.915, K), (0.96, 1.915 - lean, K), (0.96 + lean, 1.3), (0.96, 0.675, K)]
    for view, outline in ((F_, f), (E_, e), (P_, pl)):
        for n in range(2): s.glaze(view, f"stack-paper-{n}", "stack", outline, "paper", .95, z - 0.02 + 0.01 * n, curve=False)
        s.wash(view, "stack", "stack", outline, NP, .88, z, role="body" if line else "texture", curve=False)
    for j in range(joints):
        s.pencil(F_, f"stack-joint-{j}", "stack", [(0.7, 0.024 * (j + 1)), (1.3, 0.024 * (j + 1) + 0.002), (1.9, 0.024 * (j + 1))], z + 0.1)
        s.pencil(P_, f"stack-edge-{j}", "stack", [(0.8 + 0.12 * j, 0.7), (0.8 + 0.12 * j + 0.004, 1.3), (0.8 + 0.12 * j, 1.9)], z + 0.1)


def plan_frame(s, thick, post, z=4.0, line=True, corner=True):
    """🗺️ The plan of the timber: rear wall, four walls and the three fronts as dark brush lines, eight posts as pale squares with a dark corner."""
    lines = (("wall-rear", "wall-rear", [(-0.69 - thick, -1.98 - thick, K), (-0.69 - thick - 0.004, 0.0), (-0.69 - thick, 1.98 + thick, K), (-0.69, 1.98 + thick, K), (-0.694, 0.0), (-0.69, -1.98 - thick, K)]),
             ("wall-1", "wall-1", rect(-0.69, -1.98 - thick, 0.69, -1.98, bow=0.004)), ("wall-2", "wall-2", rect(-0.69, -0.69 - thick, 0.6, -0.69, bow=-0.004)), ("wall-3", "wall-3", rect(-0.69, 0.69, 0.6, 0.69 + thick, bow=0.004)), ("wall-4", "wall-4", rect(-0.69, 1.98, 0.69, 1.98 + thick, bow=-0.004)),
             ("boards-1", "boards-1", rect(0.645 - thick / 2, -1.885, 0.645 + thick / 2, -0.695)), ("boards-2", "boards-2", rect(0.645 - thick / 2, -0.595, 0.645 + thick / 2, 0.595)), ("boards-3", "boards-3", rect(0.645 - thick / 2, 0.695, 0.645 + thick / 2, 1.885)))
    for name, bone, outline in lines:
        s.wash(P_, name, bone, outline, NT, .7, z, role="texture", curve=False)
    for n, (name, x, zc) in enumerate(POSTS):
        h = post / 2
        s.wash(P_, name, name, [(x - h, zc - h, K), (x - h - 0.002, zc + h, K), (x + h, zc + h + 0.002, K), (x + h + 0.002, zc - h, K)], NP, .88, z + 0.5, role="body" if line else "texture", curve=False)
        if corner: s.glaze(P_, f"{name}-shade", name, [(x, zc - h + 0.008), (x + h - 0.008, zc - h + 0.008, K), (x + h - 0.008, zc + h * 0.4), (x + h * 0.4, zc - h * 0.2)], NT, .65, z + 0.55)


def grounds(s, thick):
    """🌫️ The ultramarine stroke under the row and the puddle to its lower right in plan."""
    s.ground(E_, "ground", ROOT, [(-0.9, 0.0), (0.1, thick * 0.3), (1.14, 0.0), (1.2, -thick * 0.6), (0.2, -thick), (-0.86, -thick * 0.7)])
    s.ground(F_, "ground", ROOT, [(-2.25, 0.0), (0.0, thick * 0.3), (2.25, 0.0), (2.32, -thick * 0.6), (0.0, -thick), (-2.2, -thick * 0.7)])
    s.ground(P_, "ground", ROOT, [(0.2, -2.06 - thick), (1.0, -2.05 - thick), (1.02 + thick, -1.2), (1.06 + 3 * thick, -1.9), (0.9 + 2 * thick, -2.1 - 3 * thick), (0.4, -2.1 - 3.4 * thick)])


H1 = [(-0.03, 0.0, -1.347, 0.64, 0.615, 6), (-0.035, 0.45, -1.35, 0.652, 0.625, 6), (-0.03, 0.8, -1.345, 0.62, 0.6, 4), (-0.05, 0.9, -1.36, 0.56, 0.54), (-0.06, 0.98, -1.37, 0.46, 0.44), (-0.03, 1.04, -1.34, 0.34, 0.32), (-0.02, 1.08, -1.33, 0.2, 0.19), (-0.03, 1.098, -1.34, 0.07, 0.07)]
H2 = [(-0.03, 0.0, 0.0, 0.64, 0.66, 6), (-0.035, 0.4, 0.004, 0.652, 0.672, 6), (-0.03, 0.74, 0.0, 0.62, 0.64, 4), (-0.04, 0.82, 0.01, 0.54, 0.56), (-0.05, 0.88, 0.02, 0.42, 0.44), (-0.04, 0.92, 0.01, 0.28, 0.3), (-0.03, 0.938, 0.0, 0.1, 0.11)]
H3 = [(-0.03, 0.0, 1.347, 0.64, 0.615, 6), (-0.08, 0.2, 1.35, 0.585, 0.605, 5), (-0.17, 0.4, 1.345, 0.47, 0.58, 4), (-0.3, 0.53, 1.34, 0.33, 0.5), (-0.4, 0.6, 1.35, 0.2, 0.36), (-0.44, 0.618, 1.35, 0.08, 0.16)]


def s50(p):
    s = p.s
    rows = ((0.055, 0.145), (0.205, 0.325), (0.37, 0.49), (0.535, 0.655), (0.7, 0.82), (0.865, 0.985))
    grounds(s, 0.03)
    for j, (a, b) in enumerate(rows[3:]):
        for bay, z0, z1 in ((2, -0.6, 0.6), (3, 0.69, 1.89)):
            s.wash(F_, f"rear-{bay}-{j}", "wall-rear", rect(z0, a, z1, b, (0, 0.002, -0.002, 0), 0.003), NP, .9, 0.5, role="texture", curve=False)
    heap(p, "heap-3", "heap-3", "mature", 1.0, H3, paper=1)
    heap(p, "heap-2", "heap-2", "hot", 1.1, H2, paper=2)
    heap(p, "heap-1", "heap-1", "green", 1.2, H1, paper=2)
    touch(p, "heap-1-touch", "heap-1", "green2", 1.3, [(0.3, 0.84, -1.6, 0.22, 0.2), (0.33, 0.93, -1.62, 0.2, 0.19), (0.27, 1.0, -1.58, 0.11, 0.1)], [(0.1, -0.56), (0.5, -0.54, K), (0.6, -0.2), (0.57, 0.22), (0.46, -0.08), (0.32, -0.36)])
    touch(p, "heap-1-leaves", "heap-1", "green2", 1.3, [(-0.38, 0.9, -1.08, 0.13, 0.15), (-0.36, 0.98, -1.1, 0.12, 0.13), (-0.37, 1.03, -1.09, 0.05, 0.05)], [(-0.52, 0.12), (-0.3, 0.16), (-0.2, 0.34), (-0.3, 0.3), (-0.4, 0.42), (-0.46, 0.28), (-0.56, 0.3)])
    touch(p, "heap-2-touch", "heap-2", "hot2", 1.15, [(0.28, 0.72, -0.3, 0.24, 0.26), (0.3, 0.8, -0.32, 0.2, 0.22), (0.24, 0.87, -0.28, 0.1, 0.11)], [(0.16, -0.6), (0.52, -0.58, K), (0.6, -0.16), (0.56, 0.3), (0.47, -0.02), (0.36, -0.4)])
    touch(p, "heap-3-touch", "heap-3", "mature2", 1.05, [(0.18, 0.2, 1.05, 0.3, 0.28), (0.14, 0.31, 1.04, 0.24, 0.24), (0.06, 0.4, 1.06, 0.12, 0.13)], [(0.0, -0.57), (0.5, -0.55, K), (0.6, -0.1), (0.58, 0.36), (0.44, 0.0), (0.26, -0.38)])
    for j, (a, b, c, d) in enumerate(((-1.7, 1.0, -1.82, 1.105), (-1.2, 1.06, -1.05, 1.118), (-0.95, 0.99, -0.86, 1.09))):
        s.pencil(F_, f"twig-{j}", "heap-1", [(a, b), ((a + c) / 2 + 0.01, (b + d) / 2), (c, d)], 1.5)
    for j, (a, b, c, d) in enumerate(((-0.4, 1.0, -0.52, 1.108), (0.2, 1.03, 0.34, 1.116))):
        s.pencil(E_, f"twig-{j}", "heap-1", [(a, b), ((a + c) / 2, (b + d) / 2 + 0.01), (c, d)], 1.5)
    for j, (a, b, c, d) in enumerate(((-0.4, -1.7, -0.1, -1.5), (0.1, -1.1, 0.42, -1.2), (-0.3, -1.0, -0.05, -1.22), (0.2, -1.75, 0.4, -1.5))):
        s.pencil(P_, f"twig-{j}", "heap-1", [(a, b), ((a + c) / 2 + 0.02, (b + d) / 2), (c, d)], 1.5)
    for j, a in enumerate((-0.12, -0.04, 0.04, 0.12)):
        s.pencil(P_, f"fork-{j}", "heap-2", [(0.0 + a * 0.3, a + 0.2), (0.14 + a * 0.3, a + 0.21), (0.26 + a * 0.3, a + 0.19)], 1.5)
    s.pencil(P_, "crown-1", "heap-1", [(-0.3, -1.2), (-0.05, -1.12), (0.2, -1.22), (0.28, -1.42)], 1.5)
    s.pencil(P_, "crown-2", "heap-2", [(-0.28, 0.15), (-0.02, 0.24), (0.22, 0.12)], 1.5)
    s.pencil(P_, "spade-cut", "heap-3", [(0.1, 0.85), (0.13, 1.3), (0.09, 1.8)], 1.5)
    s.glaze(P_, "spade-shade", "heap-3", [(0.0, 0.9), (0.09, 0.88), (0.11, 1.3), (0.08, 1.78), (0.0, 1.7), (0.03, 1.3)], SE, .5, 1.45)
    for bay, z0, z1, top in ((1, -1.885, -0.695, 0.96), (2, -0.595, 0.595, 0.32), (3, 0.695, 1.885, 0.48)):
        teeth = ((0.0, 0.0), (0.08, 0.012), (0.2, -0.006), (0.33, 0.016), (0.47, 0.0), (0.6, 0.02), (0.72, -0.004), (0.86, 0.014), (1.0, 0.002))
        shade = [(z1 - 0.3, 0.2), (z1 - 0.015, 0.19, K), (z1 - 0.015, top - 0.04, K), (z1 - 0.06, top - 0.14), (z1 - 0.12, top * 0.5), (z1 - 0.2, 0.27)] if bay != 2 else [(z1 - 0.4, 0.18), (z1 - 0.015, 0.175, K), (z1 - 0.015, 0.3, K), (z1 - 0.2, 0.27)]
        panel2(s, bay, z0, z1, top, 0.155, teeth, shade)
        s.glaze(F_, f"boards-{bay}-core", f"boards-{bay}", [(z1 - 0.5, 0.012), (z1 - 0.012, 0.012, K), (z1 - 0.012, 0.1), (z1 - 0.2, 0.06)], SE, .5, 3.07)
        s.glaze(F_, f"boards-{bay}-warm", f"boards-{bay}", [(z0 + 0.012, 0.17), (z0 + 0.16, 0.172), (z0 + 0.11, 0.3), (z0 + 0.05, top * 0.5), (z0 + 0.014, top * 0.42)], BP, .85, 3.06)
        for j in range(1, round(top / 0.16)):
            if j == 1: continue
            s.pencil(F_, f"boards-{bay}-joint-{j}", f"boards-{bay}", [(z0 + 0.03 + 0.05 * j, 0.16 * j), ((z0 + z1) / 2, 0.16 * j + 0.003), (z1 - 0.2 + 0.03 * j, 0.16 * j - 0.001)], 3.2)
        plate(p, f"boards-{bay}-shade", f"boards-{bay}", LW, NT, F_, shade, 0.657, 0.663)
    s.wash(F_, "boards-1-fresh", "boards-1", [(-1.88, 0.483, K), (-1.881, 0.637, K), (-1.3, 0.639), (-0.7, 0.637, K), (-0.699, 0.483, K), (-1.3, 0.485)], YP, .9, 3.1, role="texture", curve=False)
    s.glaze(F_, "boards-1-fresh-shade", "boards-1", [(-1.0, 0.492), (-0.71, 0.49, K), (-0.71, 0.63, K), (-0.86, 0.6)], YO, .65, 3.15)
    s.glaze(F_, "chalk-1", "boards-1", [(-1.62, 0.7), (-1.56, 0.86), (-1.5, 0.71), (-1.515, 0.7), (-1.56, 0.82), (-1.605, 0.7)], "paper", .95, 3.2)
    s.glaze(F_, "chalk-3", "boards-3", [(1.0, 0.22), (1.2, 0.235), (1.2, 0.25), (1.0, 0.236)], "paper", .95, 3.2)
    for j, (a, b) in enumerate(((-1.0, 0.4), (-0.9, 0.72), (1.5, 0.39), (0.2, 0.25))):
        s.glaze(F_, f"knot-{j}", "boards-1" if a < -0.7 else "boards-3" if a > 0.7 else "boards-2", ring(a, b, [0.013, 0.011, 0.014, 0.012, 0.013]), SE, .5, 3.2)
    loose(p, 0.012, 3.0)
    for name, x, z in POSTS:
        if x > 0:
            post2(s, F_, name, z, 0.09, 4.0)
            sleeve2(s, F_, name, z, 0.1, 0.15, 4.2)
            s.glaze(F_, f"{name}-warm", name, [(z - 0.036, 0.17), (z + 0.01, 0.17), (z + 0.004, 0.34), (z - 0.034, 0.3)], BP, .85, 4.06)
            s.pencil(F_, f"{name}-check", name, [(z - 0.012, 0.5 + 0.1 * (z > 0)), (z - 0.006, 0.72), (z - 0.014, 0.93)], 4.3)
        if name in ("post-r1", "post-f1"):
            post2(s, E_, name, x, 0.09, 4.0, paper=1, shade=False)
            sleeve2(s, E_, name, x, 0.1, 0.15, 5.6)
    s.glaze(E_, "algae", "post-r1", [(-0.685, 0.16), (-0.64, 0.165), (-0.63, 0.26), (-0.66, 0.34), (-0.686, 0.27)], SG, .7, 5.7)
    ends(s, rows, 3, 4, 0.024)
    low = [(0.5, 0.04, K), (0.36, 0.058, K), (0.2, 0.044, K), (0.02, 0.062, K), (-0.16, 0.046, K), (-0.33, 0.06, K), (-0.5, 0.042, K)]
    side_wall(s, rows, 3, 4, (-0.56, 0.5), 0.024, low)
    s.wash(E_, "wall-1-rot", "wall-1", [(-0.684, 0.062, K)] + fringe(-0.684, 0.684, 0.14, ((0.0, 0.0), (0.1, -0.012), (0.24, 0.002), (0.38, -0.016), (0.52, 0.0), (0.66, -0.01), (0.8, 0.003), (0.92, -0.014), (1.0, 0.0))) + [(0.684, 0.062, K), (0.36, 0.066, K), (0.02, 0.07, K), (-0.33, 0.068, K)], NT, .65, 5.1, role="texture", curve=False)
    s.glaze(E_, "wall-1-core", "wall-1", [(0.2, 0.074), (0.67, 0.072, K), (0.67, 0.12), (0.4, 0.1)], SE, .5, 5.15)
    touches = [[(0.3, 0.212), (0.676, 0.21, K), (0.676, 0.318, K), (0.5, 0.3), (0.38, 0.25)], [(0.42, 0.378), (0.676, 0.376, K), (0.676, 0.483, K), (0.55, 0.46)], [(0.36, 0.872), (0.676, 0.87, K), (0.676, 0.978, K), (0.52, 0.95), (0.42, 0.9)]]
    for j, pts in enumerate(touches):
        s.glaze(E_, f"wall-1-shade-{j}", "wall-1", pts, NT, .65, 5.2)
        plate(p, f"wall-1-shade-{j}", "wall-1", LW, NT, E_, pts, -2.01, -2.004)
    s.glaze(E_, "wall-1-fresh-shade", "wall-1", [(0.4, 0.708), (0.676, 0.706, K), (0.676, 0.812, K), (0.52, 0.79)], YO, .65, 5.2)
    s.glaze(E_, "wall-1-warm", "wall-1", [(-0.6, 0.38), (-0.2, 0.384), (-0.3, 0.44), (-0.58, 0.47)], BP, .85, 5.2)
    for j, (a, b) in enumerate(rows):
        if j == 0: continue
        for i, x in enumerate((-0.645, 0.645)):
            s.glaze(E_, f"screw-{j}-{i}", "wall-1", ring(x + 0.004 * (j % 2), (a + b) / 2 + 0.006 * (i - j % 2), [0.009, 0.008, 0.01, 0.008, 0.009]), SE, .5, 5.3)
    for j, (a, b) in enumerate(((-0.4, 0.255), (0.05, 0.43), (-0.2, 0.92), (0.1, 0.76))):
        s.pencil(E_, f"check-{j}", "wall-1", [(a, b), (a + 0.16, b + 0.005), (a + 0.33, b - 0.002)], 5.3)
    stack2(s)
    s.glaze(F_, "stack-rot", "stack", [(0.7, 0.003), (1.9, 0.004, K), (1.9, 0.022, K), (1.3, 0.026), (0.7, 0.02)], NT, .65, 6.05)
    s.glaze(E_, "stack-shade", "stack", [(0.88, 0.006), (0.952, 0.006, K), (0.952, 0.064, K), (0.9, 0.05)], NT, .65, 6.05)
    s.glaze(P_, "stack-shade", "stack", [(0.9, 0.7), (0.952, 0.7, K), (0.953, 1.6), (0.93, 1.85), (0.915, 1.2)], NT, .65, 6.05)
    plan_frame(s, 0.024, 0.09)
    s.wash(P_, "wall-1-fresh", "wall-1", rect(0.2, -2.004, 0.69, -1.98), YO, .7, 4.1, role="texture", curve=False)
    frame3(p, (0.045, 0.004), (0.1, 0.15), 0.005)
    walls3(p, rows, 3, 4, 0.024, (-0.56, 0.5))
    for bay, z0, z1, fixed in ((1, -1.885, -0.695, ((0.16, 2, LW), (0.48, 1, LN), (0.64, 2, LW))), (2, -0.595, 0.595, ((0.16, 1, LW),)), (3, 0.695, 1.885, ((0.16, 2, LW),))):
        box(p, f"boards-{bay}-rot", f"boards-{bay}", LR, NT, (0.633, 0.657), (0.0, 0.158), (z0, z1), role="texture", tone=.45)
        for y, count, material in fixed:
            box(p, f"boards-{bay}-{round(y * 100)}", f"boards-{bay}", material, YP if material == LN else NP, (0.633, 0.657), (y, y + 0.158), (z0, z1), tone=.7, step=(0, 0.16, 0), count=count if count > 1 else 0)
    box(p, "stack-rot", "stack", LR, NT, (0.78, 0.94), (0.0, 0.024), (0.695, 1.885), role="texture", tone=.45)
    box(p, "stack-mid", "stack", LW, NP, (0.8, 0.96), (0.024, 0.048), (0.725, 1.915), tone=.7)
    box(p, "stack-top", "stack", LW, NP, (0.765, 0.925), (0.048, 0.072), (0.675, 1.865), tone=.68)


def s100(p):
    s = p.s
    rows = ((0.05, 0.165), (0.2525, 0.3775), (0.465, 0.59), (0.6775, 0.8025), (0.86, 0.985))
    grounds(s, 0.05)
    for j, (a, b) in enumerate(rows[3:]):
        for bay, z0, z1 in ((2, -0.6, 0.6), (3, 0.69, 1.89)):
            s.wash(F_, f"rear-{bay}-{j}", "wall-rear", rect(z0, a, z1, b, (0, 0.003, -0.003, 0), 0.004), NP, .9, 0.5, role="texture", curve=False)
    heap(p, "heap-3", "heap-3", "mature", 1.0, [(-0.03, 0.0, 1.347, 0.64, 0.615, 6), (-0.1, 0.24, 1.35, 0.57, 0.6, 5), (-0.2, 0.44, 1.345, 0.43, 0.56, 4), (-0.34, 0.57, 1.34, 0.26, 0.44), (-0.42, 0.615, 1.35, 0.1, 0.2)], paper=1)
    heap(p, "heap-2", "heap-2", "hot", 1.1, [(-0.03, 0.0, 0.0, 0.64, 0.66, 6), (-0.04, 0.5, 0.006, 0.655, 0.675, 6), (-0.03, 0.76, 0.0, 0.6, 0.62, 4), (-0.04, 0.85, 0.01, 0.48, 0.5), (-0.04, 0.91, 0.01, 0.32, 0.34), (-0.03, 0.936, 0.0, 0.12, 0.13)], paper=2)
    heap(p, "heap-1", "heap-1", "green", 1.2, [(-0.03, 0.0, -1.347, 0.64, 0.615, 6), (-0.04, 0.6, -1.35, 0.655, 0.625, 6), (-0.05, 0.84, -1.36, 0.6, 0.57, 4), (-0.04, 0.96, -1.35, 0.5, 0.47), (-0.02, 1.04, -1.33, 0.34, 0.32), (-0.03, 1.084, -1.34, 0.19, 0.18), (-0.03, 1.097, -1.34, 0.07, 0.07)], paper=2)
    touch(p, "heap-1-touch", "heap-1", "green2", 1.3, [(0.3, 0.84, -1.6, 0.24, 0.22), (0.31, 0.95, -1.6, 0.2, 0.19), (0.26, 1.01, -1.58, 0.1, 0.1)], [(0.1, -0.56), (0.5, -0.54, K), (0.6, -0.2), (0.57, 0.22), (0.46, -0.08), (0.32, -0.36)])
    touch(p, "heap-2-touch", "heap-2", "hot2", 1.15, [(0.28, 0.72, -0.3, 0.26, 0.28), (0.27, 0.86, -0.29, 0.14, 0.15)], [(0.16, -0.6), (0.52, -0.58, K), (0.6, -0.16), (0.56, 0.3), (0.47, -0.02), (0.36, -0.4)])
    touch(p, "heap-3-touch", "heap-3", "mature2", 1.05, [(0.2, 0.2, 1.04, 0.32, 0.3), (0.12, 0.36, 1.05, 0.2, 0.2)], [(0.0, -0.57), (0.5, -0.55, K), (0.6, -0.1), (0.58, 0.36), (0.44, 0.0), (0.26, -0.38)])
    s.pencil(F_, "twig-0", "heap-1", [(-1.68, 1.0), (-1.76, 1.06), (-1.82, 1.115)], 1.5)
    s.pencil(F_, "twig-1", "heap-1", [(-1.0, 1.0), (-0.92, 1.06), (-0.86, 1.108)], 1.5)
    s.pencil(P_, "twig-0", "heap-1", [(-0.4, -1.7), (-0.2, -1.58), (0.0, -1.5)], 1.5)
    s.pencil(P_, "spade-cut", "heap-3", [(0.1, 0.85), (0.14, 1.3), (0.09, 1.8)], 1.5)
    for bay, z0, z1, top in ((1, -1.885, -0.695, 0.96), (2, -0.595, 0.595, 0.32), (3, 0.695, 1.885, 0.48)):
        teeth = ((0.0, 0.0), (0.15, 0.018), (0.34, -0.008), (0.55, 0.022), (0.76, 0.0), (1.0, 0.012))
        shade = [(z1 - 0.28, 0.22), (z1 - 0.02, 0.2, K), (z1 - 0.02, top - 0.06, K), (z1 - 0.09, top * 0.6), (z1 - 0.18, 0.29)] if bay != 2 else None
        panel2(s, bay, z0, z1, top, 0.16, teeth, shade)
        if shade: plate(p, f"boards-{bay}-shade", f"boards-{bay}", LW, NT, F_, shade, 0.66, 0.672)
        if bay != 2: s.pencil(F_, f"boards-{bay}-joint", f"boards-{bay}", [(z0 + 0.06, 0.32), ((z0 + z1) / 2, 0.325), (z1 - 0.3, 0.318)], 3.2)
    s.wash(F_, "boards-1-fresh", "boards-1", [(-1.878, 0.485, K), (-1.88, 0.636, K), (-1.3, 0.64), (-0.702, 0.636, K), (-0.7, 0.485, K)], YP, .9, 3.1, role="texture", curve=False)
    s.glaze(F_, "chalk-1", "boards-1", [(-1.64, 0.7), (-1.56, 0.88), (-1.48, 0.71), (-1.51, 0.7), (-1.56, 0.81), (-1.61, 0.7)], "paper", .95, 3.2)
    loose(p, 0.015, 3.0)
    for name, x, z in POSTS:
        if x > 0:
            post2(s, F_, name, z, 0.09, 4.0)
            sleeve2(s, F_, name, z, 0.1, 0.15, 4.2, run=name == "post-f3")
        if name in ("post-r1", "post-f1"):
            post2(s, E_, name, x, 0.09, 4.0, paper=1, shade=False)
            sleeve2(s, E_, name, x, 0.1, 0.15, 5.6, run=False)
    ends(s, rows, 2, 3, 0.03)
    low = [(0.4, 0.034, K), (0.1, 0.06, K), (-0.2, 0.04, K), (-0.48, 0.058, K)]
    side_wall(s, rows, 2, 3, (-0.54, 0.48), 0.03, low)
    s.wash(E_, "wall-1-rot", "wall-1", [(-0.682, 0.07, K)] + fringe(-0.682, 0.682, 0.158, ((0.0, 0.0), (0.18, -0.018), (0.4, 0.002), (0.6, -0.02), (0.82, 0.0), (1.0, -0.01))) + [(0.682, 0.07, K), (0.1, 0.074, K), (-0.2, 0.066, K)], NT, .65, 5.1, role="texture", curve=False)
    touches = [[(0.3, 0.262), (0.672, 0.26, K), (0.672, 0.368, K), (0.48, 0.34)], [(0.38, 0.87), (0.672, 0.868, K), (0.672, 0.976, K), (0.5, 0.95)]]
    for j, pts in enumerate(touches):
        s.glaze(E_, f"wall-1-shade-{j}", "wall-1", pts, NT, .65, 5.2)
        plate(p, f"wall-1-shade-{j}", "wall-1", LW, NT, E_, pts, -2.02, -2.01)
    s.pencil(E_, "check", "wall-1", [(-0.4, 0.52), (-0.2, 0.528), (0.05, 0.522)], 5.3)
    stack2(s, joints=1, lean=0.008)
    s.glaze(E_, "stack-shade", "stack", [(0.88, 0.008), (0.95, 0.008, K), (0.95, 0.062, K), (0.9, 0.046)], NT, .65, 6.05)
    plan_frame(s, 0.03, 0.09)
    s.wash(P_, "wall-1-fresh", "wall-1", rect(0.2, -2.01, 0.69, -1.98), YO, .7, 4.1, role="texture", curve=False)
    frame3(p, (0.045, 0.005), (0.1, 0.15), 0.01)
    walls3(p, rows, 2, 3, 0.03, (-0.54, 0.48))
    for bay, z0, z1, top in ((1, -1.885, -0.695, 0.96), (2, -0.595, 0.595, 0.32), (3, 0.695, 1.885, 0.48)):
        box(p, f"boards-{bay}-rot", f"boards-{bay}", LR, NT, (0.63, 0.66), (0.0, 0.158), (z0, z1), role="texture", tone=.45, soften=0.008)
        if bay == 1:
            box(p, "boards-1-low", "boards-1", LW, NP, (0.63, 0.66), (0.16, 0.478), (z0, z1), tone=.7, soften=0.008)
            box(p, "boards-1-fresh", "boards-1", LN, YP, (0.63, 0.66), (0.48, 0.638), (z0, z1), tone=.7, soften=0.008)
            box(p, "boards-1-high", "boards-1", LW, NP, (0.63, 0.66), (0.64, 0.96), (z0, z1), tone=.7, soften=0.008)
        else: box(p, f"boards-{bay}-panel", f"boards-{bay}", LW, NP, (0.63, 0.66), (0.16, top), (z0, z1), tone=.7, soften=0.008)
    box(p, "stack", "stack", LW, NP, (0.765, 0.96), (0.0, 0.072), (0.675, 1.915), tone=.7, soften=0.01)


def s200(p):
    s = p.s
    rows = ((0.04, 0.18), (0.3, 0.45), (0.57, 0.72), (0.84, 0.99))
    grounds(s, 0.1)
    s.wash(F_, "rear-3", "wall-rear", rect(0.69, 0.84, 1.89, 0.99, (0, 0.004, -0.004, 0), 0.006), NP, .9, 0.5, role="texture", curve=False)
    s.wash(F_, "rear-2", "wall-rear", rect(-0.6, 0.84, 0.6, 0.99, (0, -0.004, 0.004, 0), 0.006), NP, .9, 0.5, role="texture", curve=False)
    heap(p, "heap-3", "heap-3", "mature", 1.0, [(-0.03, 0.0, 1.347, 0.64, 0.615, 5), (-0.12, 0.28, 1.35, 0.54, 0.59, 4), (-0.26, 0.5, 1.345, 0.36, 0.5), (-0.4, 0.61, 1.34, 0.14, 0.26)], paper=1)
    heap(p, "heap-2", "heap-2", "hot", 1.1, [(-0.03, 0.0, 0.0, 0.64, 0.66, 5), (-0.04, 0.6, 0.008, 0.65, 0.67, 5), (-0.03, 0.8, 0.0, 0.56, 0.58), (-0.04, 0.9, 0.01, 0.36, 0.38), (-0.03, 0.936, 0.0, 0.13, 0.14)], paper=2)
    heap(p, "heap-1", "heap-1", "green", 1.2, [(-0.03, 0.0, -1.347, 0.64, 0.615, 5), (-0.045, 0.7, -1.355, 0.655, 0.625, 5), (-0.04, 0.9, -1.35, 0.56, 0.54), (-0.03, 1.02, -1.34, 0.38, 0.36), (-0.03, 1.08, -1.34, 0.2, 0.19), (-0.03, 1.096, -1.34, 0.07, 0.07)], paper=2)
    touch(p, "heap-1-touch", "heap-1", "green2", 1.3, [(0.3, 0.84, -1.6, 0.26, 0.24), (0.27, 1.0, -1.59, 0.12, 0.12)], [(0.1, -0.56), (0.5, -0.54, K), (0.6, -0.2), (0.57, 0.22), (0.46, -0.08), (0.32, -0.36)])
    touch(p, "heap-3-touch", "heap-3", "mature2", 1.05, [(0.2, 0.18, 1.04, 0.34, 0.32), (0.13, 0.36, 1.05, 0.2, 0.2)], [(0.0, -0.57), (0.5, -0.55, K), (0.6, -0.1), (0.58, 0.36), (0.44, 0.0), (0.26, -0.38)])
    for bay, z0, z1, top in ((1, -1.885, -0.695, 0.96), (2, -0.595, 0.595, 0.32), (3, 0.695, 1.885, 0.48)):
        teeth = ((0.0, 0.0), (0.3, 0.03), (0.62, -0.01), (1.0, 0.02))
        shade = [(z1 - 0.26, 0.24), (z1 - 0.03, 0.22, K), (z1 - 0.03, top - 0.08, K), (z1 - 0.12, top * 0.6)] if bay != 2 else None
        panel2(s, bay, z0, z1, top, 0.17, teeth, shade)
        if shade: plate(p, f"boards-{bay}-shade", f"boards-{bay}", LW, NT, F_, shade, 0.665, 0.69)
    s.wash(F_, "boards-1-fresh", "boards-1", [(-1.87, 0.49, K), (-1.875, 0.634, K), (-1.3, 0.642), (-0.705, 0.634, K), (-0.71, 0.49, K)], YP, .9, 3.1, role="texture", curve=False)
    loose(p, 0.02, 3.0, line=False)
    for name, x, z in POSTS:
        if x > 0: post2(s, F_, name, z, 0.09, 4.0, shade=False)
        if name in ("post-r1", "post-f1"): post2(s, E_, name, x, 0.09, 4.0, paper=1, shade=False)
    for name, z0 in (("wall-1", -2.02), ("wall-4", 1.98)):
        s.wash(F_, f"{name}-end", name, rect(z0, 0.04, z0 + 0.04, 0.99, (0, 0.003, -0.003, 0)), NP, .85, 4.5, role="texture", curve=False)
    low = [(0.3, 0.03, K), (-0.1, 0.052, K), (-0.45, 0.036, K)]
    side_wall(s, rows, 2, 3, (-0.5, 0.45), 0.04, low)
    s.wash(E_, "wall-1-rot", "wall-1", [(-0.68, 0.056, K)] + fringe(-0.68, 0.68, 0.17, ((0.0, 0.0), (0.3, -0.024), (0.64, 0.004), (1.0, -0.014))) + [(0.68, 0.056, K), (-0.1, 0.066, K)], NT, .65, 5.1, role="texture", curve=False)
    daub = [(0.34, 0.31), (0.668, 0.308, K), (0.668, 0.44, K), (0.5, 0.41)]
    s.glaze(E_, "wall-1-shade", "wall-1", daub, NT, .65, 5.2)
    plate(p, "wall-1-shade", "wall-1", LW, NT, E_, daub, -2.04, -2.02)
    stack2(s, joints=0, lean=0.012)
    plan_frame(s, 0.04, 0.09, corner=False)
    frame3(p, (0.045, 0.006), None, 0.02)
    walls3(p, rows, 2, 3, 0.04, (-0.5, 0.45))
    for bay, z0, z1, top in ((1, -1.885, -0.695, 0.96), (2, -0.595, 0.595, 0.32), (3, 0.695, 1.885, 0.48)):
        box(p, f"boards-{bay}-rot", f"boards-{bay}", LR, NT, (0.625, 0.665), (0.0, 0.168), (z0, z1), role="texture", tone=.45, soften=0.012)
        if bay == 1:
            box(p, "boards-1-low", "boards-1", LW, NP, (0.625, 0.665), (0.17, 0.488), (z0, z1), tone=.7, soften=0.012)
            box(p, "boards-1-fresh", "boards-1", LN, YP, (0.625, 0.665), (0.49, 0.634), (z0, z1), tone=.7, soften=0.012)
            box(p, "boards-1-high", "boards-1", LW, NP, (0.625, 0.665), (0.636, 0.96), (z0, z1), tone=.7, soften=0.012)
        else: box(p, f"boards-{bay}-panel", f"boards-{bay}", LW, NP, (0.625, 0.665), (0.17, top), (z0, z1), tone=.7, soften=0.012)
    box(p, "stack", "stack", LW, NP, (0.765, 0.96), (0.0, 0.072), (0.675, 1.915), tone=.7, soften=0.02)


def s500(p):
    s = p.s
    grounds(s, 0.2)
    heap(p, "heap-3", "heap-3", "mature", 1.0, [(-0.03, 0.0, 1.347, 0.62, 0.6, 4), (-0.14, 0.3, 1.35, 0.52, 0.57, 4), (-0.28, 0.5, 1.345, 0.34, 0.48), (-0.4, 0.605, 1.34, 0.14, 0.24)], paper=1, line=False)
    heap(p, "heap-2", "heap-2", "hot", 1.1, [(-0.03, 0.0, 0.0, 0.62, 0.64, 4), (-0.04, 0.6, 0.01, 0.64, 0.66, 4), (-0.03, 0.8, 0.0, 0.54, 0.56), (-0.04, 0.9, 0.01, 0.34, 0.36), (-0.03, 0.932, 0.0, 0.14, 0.15)], paper=2, line=False)
    heap(p, "heap-1", "heap-1", "green", 1.2, [(-0.03, 0.0, -1.347, 0.62, 0.6, 4), (-0.05, 0.7, -1.36, 0.64, 0.61, 4), (-0.04, 0.9, -1.35, 0.55, 0.53), (-0.03, 1.02, -1.34, 0.38, 0.36), (-0.03, 1.08, -1.34, 0.2, 0.2), (-0.03, 1.094, -1.34, 0.08, 0.08)], paper=2, line=False)
    touch(p, "heap-1-touch", "heap-1", "green2", 1.3, [(0.28, 0.82, -1.6, 0.3, 0.28), (0.26, 1.0, -1.58, 0.14, 0.14)], [(0.1, -0.56), (0.5, -0.54, K), (0.6, -0.2), (0.57, 0.22), (0.46, -0.08), (0.32, -0.36)])
    comb = [(-2.055, 0.0, K), (-2.06, 1.1, K), (-1.86, 1.09, K), (-1.86, 0.96, K), (-1.3, 0.97), (-0.72, 0.96, K), (-0.72, 1.1, K), (-0.57, 1.09, K), (-0.57, 0.33, K), (0.57, 0.33, K), (0.57, 1.1, K), (0.72, 1.09, K), (0.72, 0.48, K), (1.3, 0.49), (1.86, 0.48, K), (1.86, 1.1, K), (2.06, 1.09, K), (2.055, 0.0, K), (0.0, -0.01)]
    for n in range(2): s.glaze(F_, f"comb-paper-{n}", "boards-2", comb, "paper", .95, 2.9 + 0.01 * n, curve=False)
    s.wash(F_, "comb", "boards-2", comb, NP, .88, 3, curve=False)
    drop = [(0.4, 0.03), (2.0, 0.03, K), (2.0, 0.4), (1.86, 0.22), (1.2, 0.2), (0.7, 0.16)]
    s.glaze(F_, "comb-drop", "boards-3", drop, NT, .65, 3.2)
    plate(p, "boards-3-drop", "boards-3", LR, NT, F_, [(0.74, 0.03), (1.84, 0.03, K), (1.84, 0.3), (1.3, 0.2), (0.8, 0.16)], 0.68, 0.74)
    loose(p, 0.0375, 3.0, line=False)
    side = [(-0.765, 0.0, K), (-0.77, 1.0, K), (-0.72, 1.0, K), (-0.72, 1.1, K), (-0.57, 1.09, K), (-0.57, 0.99, K), (0.0, 1.0), (0.57, 0.99, K), (0.57, 1.1, K), (0.72, 1.09, K), (0.725, 0.0, K), (0.0, -0.01)]
    for n in range(2): s.glaze(E_, f"wall-1-paper-{n}", "wall-1", side, "paper", .95, 4.9 + 0.01 * n, curve=False)
    s.wash(E_, "wall-1", "wall-1", side, NP, .88, 5, curve=False)
    sidedrop = [(0.0, 0.03), (0.68, 0.03, K), (0.68, 0.42), (0.5, 0.24), (0.2, 0.18)]
    s.glaze(E_, "wall-1-drop", "wall-1", sidedrop, NT, .65, 5.2)
    plate(p, "wall-1-drop", "wall-1", LR, NT, E_, sidedrop, -2.11, -2.055)
    s.wash(E_, "stack", "stack", [(0.765, 0.0, K), (0.755, 0.075, K), (0.95, 0.08, K), (0.95, 0.0, K)], NT, .7, 6, role="texture", curve=False)
    s.wash(F_, "stack", "stack", [(0.69, 0.0, K), (0.68, 0.075, K), (1.3, 0.082), (1.9, 0.075, K), (1.89, 0.0, K)], NT, .7, 6, role="texture", curve=False)
    s.wash(P_, "stack", "stack", [(0.765, 0.69, K), (0.755, 1.9, K), (0.95, 1.89, K), (0.95, 0.69, K)], NT, .7, 6, role="texture", curve=False)
    frame = [(-0.765, -2.055, K), (-0.77, 2.055, K), (0.72, 2.055, K), (0.72, 1.86, K), (-0.615, 1.86, K), (-0.615, 0.72, K), (0.72, 0.72, K), (0.72, 0.57, K), (-0.615, 0.57, K), (-0.615, -0.57, K), (0.72, -0.57, K), (0.72, -0.72, K), (-0.615, -0.72, K), (-0.615, -1.86, K), (0.72, -1.86, K), (0.725, -2.055, K)]
    s.wash(P_, "frame", "wall-rear", frame, NP, .88, 4, curve=False)
    for bay, z0, z1 in ((1, -1.86, -0.72), (2, -0.57, 0.57), (3, 0.72, 1.86)):
        s.wash(P_, f"boards-{bay}", f"boards-{bay}", rect(0.6075, z0, 0.6825, z1), NT, .7, 4.1, role="texture", curve=False)
    frame3(p, (0.075, 0.0), None, 0)
    for bone, x, z in (("wall-rear", (-0.765, -0.69), (-2.055, 2.055)), ("wall-1", (-0.69, 0.69), (-2.055, -1.98)), ("wall-2", (-0.69, 0.6), (-0.72, -0.645)), ("wall-3", (-0.69, 0.6), (0.645, 0.72)), ("wall-4", (-0.69, 0.69), (1.98, 2.055))):
        box(p, bone, bone, LW, NP, x, (0.03, 0.99), z, tone=.7, soften=0.03)
    for bay, z0, z1, top in ((1, -1.86, -0.72, 0.96), (2, -0.57, 0.57, 0.32), (3, 0.72, 1.86, 0.48)):
        box(p, f"boards-{bay}", f"boards-{bay}", LW, NP, (0.6075, 0.6825), (0.0, top), (z0, z1), tone=.7, soften=0.03)
    box(p, "stack", "stack", LW, NT, (0.765, 0.95), (0.0, 0.075), (0.69, 1.89), role="texture", tone=.5, soften=0.03)


SHEETS = [
    (50, s50,
     [("The row as it stands: three bays with full, full and half fronts, the fixed boards as pale washes with pencil joints, the black bottom boards with their ragged fringe and sepia core, the fresh board in ochre, chalk marks as paper, four loose boards of bay 2 as their own bodies, posts with sloped heads, zinc-blue sleeves with a sienna run; the side wall as one wash with paper air gaps, the stumps of the broken slat, the fresh slat, screws and checks; three heaps as soft bodies, the green one bulging over the posts with twigs, fork marks and the spade cut in plan, the stack of three boards.",
       "Die Reihe, wie sie steht: drei Kammern mit voller, voller und halber Front, die festen Bretter als helle Lavierungen mit Bleistiftfugen, die schwarzen Bodenbretter mit ausgefranstem Rand und Sepiakern, das frische Brett in Ocker, Kreidezeichen als Papier, vier lose Bretter der Kammer 2 als eigene Körper, Pfosten mit schrägem Kopf, zinkblaue Hülsen mit Siena-Lauf; die Seitenwand als eine Lavierung mit Luftspalten aus Papier, den Stümpfen der gebrochenen Latte, der frischen Latte,"
       " Schrauben und Rissen; drei Haufen als weiche Körper, der grüne wölbt sich mit Zweigen über die Pfosten, Gabelspuren und Spatenstich im Grundriss, der Stapel aus drei Brettern."),
      ("True sizes; in plan the slat walls are 24 mm brush lines; the foot slats are drawn 90 mm high, rotted away below.", "Wahre Masse; im Grundriss sind die Lattenwände Pinsellinien von 24 mm; die Fusslatten sind 90 mm hoch gezeichnet, unten weggefault."),
      ("The six slats of the side wall are one wash; the rear wall shows only its slat ends and, behind bays 2 and 3, its upper slats; partitions and the left outer wall hide behind the posts.",
       "Die sechs Latten der Seitenwand sind eine Lavierung; die Rückwand zeigt nur ihre Lattenenden und hinter den Kammern 2 und 3 ihre oberen Latten; Trennwände und linke Aussenwand liegen hinter den Pfosten."),
      ("Channel battens, sleeve bolts, steam (it belongs to the poses), the rear posts in the front view.", "Führungsleisten, Hülsenschrauben, Dampf (er gehört zu den Posen), die hinteren Pfosten in der Vorderansicht.")],
     [("Eight soft posts on sleeve collars with a neutral touch on the front face, five walls of six slats each with a black foot slat, on the right outer wall two stumps and the fresh ochre slat with three neutral touches 6 mm proud, fronts board by board with the black bottom board and the fresh board, a neutral plate on each front, four loose boards, three heaps as lofts with a second body on the shadow flank, three stacked boards.",
       "Acht weiche Pfosten auf Hülsen mit einem neutralen Tupfer an der Stirn, fünf Wände aus je sechs Latten mit schwarzer Fusslatte, an der rechten Aussenwand zwei Stümpfe und die frische Ockerlatte mit drei neutralen Tupfern, 6 mm vorstehend, Fronten Brett für Brett mit dem schwarzen Bodenbrett und dem frischen Brett, eine neutrale Platte je Front, vier lose Bretter, drei Haufen als Lofts mit einem zweiten Körper auf der Schattenflanke, drei gestapelte Bretter."),
      ("Slats and boards 24 mm, touches 5 to 6 mm proud, heap touches up to 60 mm proud.", "Latten und Bretter 24 mm, Tupfer 5 bis 6 mm vorstehend, Haufentupfer bis 60 mm vorstehend."),
      ("Each heap is one loft from the ground to its crown.", "Jeder Haufen ist ein Loft vom Boden bis zur Krone."),
      ("Channel battens, twigs, fork marks, spade cut, chalk, screws, ground wash.", "Führungsleisten, Zweige, Gabelspuren, Spatenstich, Kreide, Schrauben, Bodenlavierung.")]),
    (100, s100,
     [("Typified: five slats per wall with four paper gaps, the broken one in the middle, fronts as one panel per bay with one pencil joint, the black foot band with a coarser fringe, the fresh board and slat in ochre, one chalk mark, sleeves as blue feet, heaps with one touch each, two twigs, the stack as one wash with one joint.",
       "Typisiert: fünf Latten je Wand mit vier Papierspalten, die gebrochene in der Mitte, Fronten als eine Tafel je Kammer mit einer Bleistiftfuge, das schwarze Fussband mit gröberem Rand, frisches Brett und frische Latte in Ocker, ein Kreidezeichen, Hülsen als blaue Füsse, Haufen mit je einem Tupfer, zwei Zweige, der Stapel als eine Lavierung mit einer Fuge."),
      ("Slats 125 mm with 87 mm gaps, walls and boards painted 30 mm thick.", "Latten 125 mm mit 87 mm Spalten, Wände und Bretter 30 mm dick gemalt."),
      ("The fixed boards of a bay are one panel; two neutral touches on the side wall.", "Die festen Bretter einer Kammer sind eine Tafel; zwei neutrale Tupfer an der Seitenwand."),
      ("Screws, knots, checks but one, fork marks, algae, warm remnants.", "Schrauben, Äste, Risse bis auf einen, Gabelspuren, Algen, warme Reste.")],
     [("Posts on sleeves, five walls of five slats, fronts as a black foot board and a panel (bay 1 in three parts round the fresh board), two neutral plates on the fronts and two on the side wall, four loose boards, three heaps with a touch each, the stack as one block.",
       "Pfosten auf Hülsen, fünf Wände aus fünf Latten, Fronten als schwarzes Fussbrett und Tafel (Kammer 1 in drei Teilen um das frische Brett), zwei neutrale Platten an den Fronten und zwei an der Seitenwand, vier lose Bretter, drei Haufen mit je einem Tupfer, der Stapel als ein Block."),
      ("Slats 125 by 30 mm, boards 30 mm, touches 10 to 12 mm proud.", "Latten 125 auf 30 mm, Bretter 30 mm, Tupfer 10 bis 12 mm vorstehend."),
      ("The stack is one block of 72 mm.", "Der Stapel ist ein Block von 72 mm."),
      ("Battens, twigs, chalk, ground wash.", "Leisten, Zweige, Kreide, Bodenlavierung.")]),
    (200, s200,
     [("One wash per mass: three fronts with a black foot band, the fresh board as one ochre stripe, four posts in pencil, the side wall as four slats with three paper gaps and the gap of the broken one, one neutral touch, three heaps with the green bulge above the posts, loose boards without a line, the stack as a low bar.",
       "Eine Lavierung je Masse: drei Fronten mit schwarzem Fussband, das frische Brett als ein Ockerstreifen, vier Pfosten in Bleistift, die Seitenwand als vier Latten mit drei Papierspalten und der Lücke der gebrochenen, ein neutraler Tupfer, drei Haufen mit der grünen Wölbung über den Pfosten, lose Bretter ohne Linie, der Stapel als niedriger Balken."),
      ("Slats 150 mm with 120 mm gaps, walls and boards 40 mm thick.", "Latten 150 mm mit 120 mm Spalten, Wände und Bretter 40 mm dick."),
      ("Slat ends of the outer walls are one strip beside the corner posts; the hot heap has no touch of its own.", "Die Lattenenden der Aussenwände sind ein Streifen neben den Eckpfosten; der heisse Haufen hat keinen eigenen Tupfer."),
      ("Sleeves, joints, chalk, twigs, post shades, every pencil detail but the contours.", "Hülsen, Fugen, Kreide, Zweige, Pfostenschatten, jedes Bleistiftdetail ausser den Umrissen.")],
     [("Posts with a neutral touch 20 mm proud, five walls of four slats, fronts of foot board and panel, two neutral plates 25 mm proud, one on the side wall, loose boards, heaps with two touches, the stack block.",
       "Pfosten mit einem neutralen Tupfer, 20 mm vorstehend, fünf Wände aus vier Latten, Fronten aus Fussbrett und Tafel, zwei neutrale Platten, 25 mm vorstehend, eine an der Seitenwand, lose Bretter, Haufen mit zwei Tupfern, der Stapelblock."),
      ("Slats 150 by 40 mm, boards 40 mm.", "Latten 150 auf 40 mm, Bretter 40 mm."),
      ("Sleeves merge into the posts.", "Die Hülsen gehen in den Pfosten auf."),
      ("Battens, ground wash.", "Leisten, Bodenlavierung.")]),
    (500, s500,
     [("The sign of the row: one pale comb in pencil, four post teeth and three fronts of full, full and half height, a neutral drop low on the right, behind it the green bulge, the warm heap and the dark one as blots without a line; from the side one pale wall with two post teeth; in plan the E of the walls.",
       "Das Zeichen der Reihe: ein heller Kamm in Bleistift, vier Pfostenzähne und drei Fronten von voller, voller und halber Höhe, ein neutraler Tropfen unten rechts, dahinter die grüne Wölbung, der warme und der dunkle Haufen als Flecken ohne Linie; von der Seite eine helle Wand mit zwei Pfostenzähnen; im Grundriss das E der Wände."),
      ("Posts 150 mm, walls and boards 75 mm, the stack 75 mm high.", "Pfosten 150 mm, Wände und Bretter 75 mm, der Stapel 75 mm hoch."),
      ("Walls are closed (the gap of the broken slat is closed); posts and fronts are one comb.", "Die Wände sind geschlossen (die Lücke der gebrochenen Latte ist zu); Pfosten und Fronten sind ein Kamm."),
      ("Slat gaps, fresh timber, sleeves, every pencil detail.", "Lattenspalten, frisches Holz, Hülsen, jedes Bleistiftdetail.")],
     [("Eight posts, five closed walls, three fronts, two neutral drops 55 to 60 mm proud, four loose boards, three heaps with one green touch, the stack block in neutral tint.",
       "Acht Pfosten, fünf geschlossene Wände, drei Fronten, zwei neutrale Tropfen, 55 bis 60 mm vorstehend, vier lose Bretter, drei Haufen mit einem grünen Tupfer, der Stapelblock in Neutraltinte."),
      ("Posts 150 mm, walls and boards 75 mm.", "Pfosten 150 mm, Wände und Bretter 75 mm."),
      ("Walls are slabs from 30 to 990 mm.", "Die Wände sind Platten von 30 bis 990 mm."),
      ("Sleeves, ground wash.", "Hülsen, Bodenlavierung.")]),
]
only = [int(a) for a in sys.argv[1:]]
for scale, artist, drawn, modelled in SHEETS:
    if only and scale not in only: continue
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
