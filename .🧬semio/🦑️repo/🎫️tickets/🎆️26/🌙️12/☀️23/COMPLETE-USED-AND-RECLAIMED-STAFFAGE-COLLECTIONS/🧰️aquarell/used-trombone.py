"""🎶️ Used tenor trombone hanging bell down on its tripod stand before the closed coffin case, in aquarell at 1:50, 1:100, 1:200 and 1:500: lacquered brass in pale ochre with a full ochre touch and sienna where the hands wore it bare, the slide in neutral tint, stand and case in pale neutral washes with a dark shadow half, the case lining a red velour. Every number is placed by hand in rest-pose metres."""
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, ALL, n, r, text, soft, lathe, cut, spline
from c_kit import zof
from garden import Garden, orient

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH = "🪑️objects/used-trombone"
E1, F1, P1, EF, EP, FP = (E_,), (F_,), (P_,), (E_, F_), (E_, P_), (F_, P_)
TOLEX, BRASS, WORN, NICKEL, CHROME, STEEL, RUBBER = "case-ply-tolex", "brass-lacquer", "brass-worn", "nickel-silver", "chrome-nickel", "steel-black", "rubber-felt"
INK = {"tolex": (TOLEX, "neutral-tint-pale", .85), "tolex2": (TOLEX, "neutral-tint", .6), "tolex3": (TOLEX, "sepia", .5), "torn": ("tolex-torn", "burnt-sienna-pale", .85), "ghost": ("tolex-torn", "paper", .95),
       "plush": ("foam-plush", "alizarin-pale", .85), "plush2": ("foam-plush", "alizarin", .65), "alu": ("aluminium-dull", "shadow-blue", .8), "latch": ("nickel-steel", "paper", .95), "latch2": ("nickel-steel", "neutral-tint", .6), "grip": ("handle-pvc", "sepia", .5),
       "brass": (BRASS, "yellow-ochre-pale", .9), "brass2": (BRASS, "yellow-ochre", .7), "light": (BRASS, "paper", .95), "worn": (WORN, "burnt-sienna", .65), "pit": (WORN, "sepia", .5),
       "nickel": (NICKEL, "neutral-tint-pale", .85), "nickel2": (NICKEL, "neutral-tint", .6), "chrome": (CHROME, "shadow-blue", .8), "silver": ("silver-plate", "neutral-tint-pale", .9), "silver2": ("silver-plate", "neutral-tint", .6),
       "steel": (STEEL, "neutral-tint-pale", .85), "steel2": (STEEL, "neutral-tint", .6), "steel3": (STEEL, "sepia", .5), "rubber": (RUBBER, "neutral-tint", .6), "rubber2": (RUBBER, "sepia", .5),
       "g": (BRASS, "graphite", .35), "gc": (TOLEX, "graphite", .35)}
NOTES = text("Used tenor trombone hanging bell down on its tripod stand before the closed coffin case, painted wet: the lacquered brass is a pale ochre wash with a full ochre touch on the shadow side and burnt sienna where neck and left hand wore it bare, the slide is neutral tint over shadow blue inner tubes, stand and case are pale neutral washes with a neutral tint shadow half, torn covering shows the warm plywood; the red of the velour lining is the choice of the painter, the asset names no colour.",
             "Gebrauchte Tenorposaune, mit dem Schallstück nach unten auf ihrem Dreibeinständer vor dem geschlossenen Sargkoffer, nass gemalt: das lackierte Messing ist eine helle Ockerlavierung mit vollem Ockertupfer auf der Schattenseite"
             " und gebrannter Siena, wo Hals und linke Hand es blank gerieben haben, der Zug ist Neutraltinte über schattenblauen Innenrohren, Ständer und Koffer sind helle Neutrallavierungen mit einer Schattenhälfte in Neutraltinte,"
             " der gerissene Bezug zeigt das warme Sperrholz; das Rot des Veloursfutters ist frei gewählt, das Asset nennt keine Farbe.")
AXIS = -.22


def up(z, by=.05):
    """🪜 The paint order `by` over `z`."""
    return tuple(v + by for v in z)


def rolled(p, bone, points):
    """🧻 Loft sections across a path of world points (x, y, z, half thickness[, half width]) with one steady width direction."""
    unit = lambda a: (lambda l: tuple(c / l for c in a))(math.sqrt(sum(c * c for c in a)))
    cross = lambda a, b: (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])
    dot = lambda a, b: sum(i * j for i, j in zip(a, b))
    f = p.s.bones[bone]["frame"]
    spread = [max(q[a] for q in points) - min(q[a] for q in points) for a in range(3)]
    flat = min((2, 1, 0), key=lambda a: round(spread[a], 3))
    wide, steps, out = tuple(float(a == flat) for a in range(3)), [unit(tuple(b[a] - q[a] for a in range(3))) for q, b in zip(points, points[1:])], []
    for i, q in enumerate(points):
        ahead = unit(tuple(a + b for a, b in zip(steps[max(i - 1, 0)], steps[min(i, len(steps) - 1)])))
        wide = unit(tuple(w - dot(wide, ahead) * a for w, a in zip(wide, ahead)))
        thick = cross(wide, ahead)
        out.append({"at": [n(c) for c in p.local(bone, q[:3])], "rx": max(n(q[3]), .0005), "ry": max(n(q[4] if len(q) > 4 else q[3]), .0005), "rotation": [r(c) for c in orient([[dot(f[a], thick), dot(f[a], wide), dot(f[a], ahead)] for a in "uvw"])]})
    return out


def line(p, id, bone, ink, z, *points, views=ALL, solid=True, role="body", under=(), sheets=3):
    """🖌️ One brush line through world points, the same in the drawing and in the model; `under` names the views with bare paper beneath."""
    material, swatch, tone = INK[ink]
    placed = rolled(p, bone, points)
    lay = lambda name, view, colour, depth, order, part: p.s._add(view, {"id": name, "bone": bone, "role": part, "z": order, "filled": True, "tone": depth, "swatch": colour, "kind": "loft", "sections": [dict(q) for q in placed]})
    for view in under:
        for k in range(sheets): lay(f"{id}-paper{k}", view, "paper", .95, zof(z, view) - .03 + .002 * k, "texture")
    for view in views: lay(id, view, swatch, tone, zof(z, view), role)
    if solid:
        form = soft(id, bone, material, swatch, [(*q["at"], q["rx"], q["ry"]) for q in placed], role=role, tone=tone, limb=False)
        for section, across in zip(form["sections"], placed): section["rotation"] = across["rotation"]
        p.add(form)


def dash(p, id, bone, ink, z, *points, **more):
    """💧 A brush line without a pencil."""
    line(p, id, bone, ink, z, *points, role="texture", **more)


def pen(p, id, bone, ink, z, *points, half=.0022, **more):
    """✏️ A pencil stroke through world points that follows its bone."""
    line(p, id, bone, ink, z, *[(*q, half) for q in points], role="detail", **more)


def upright(p, id, bone, ink, z, *rings, views=ALL, role="texture", under=(), sheets=3):
    """🎨 A wash of the drawing only, stacked from hand-placed level rings (x, y, z, half x, half z)."""
    material, swatch, tone = INK[ink]
    f = p.s.bones[bone]["frame"]
    q = [r(c) for c in orient([[f[a][0], -f[a][2], f[a][1]] for a in "uvw"])]
    sections = [(*p.local(bone, ring[:3]), *ring[3:]) for ring in rings]
    for view in under:
        for k in range(sheets): p._loft(f"{id}-paper{k}", bone, sections, q, "paper", .95, zof(z, view) - .03 + .002 * k, "texture", (view,))
    for view in views: p._loft(id, bone, sections, q, swatch, tone, zof(z, view), role, (view,))


def solid(p, id, bone, ink, grid, tri, role="texture"):
    """🔺 A closed mesh of the model, its skin turned outward."""
    material, swatch, tone = INK[ink]
    volume = 0
    for a, b, c in tri:
        (ax, ay, az), (bx, by, bz), (cx, cy, cz) = grid[a], grid[b], grid[c]
        volume += ax * (by * cz - bz * cy) + ay * (bz * cx - bx * cz) + az * (bx * cy - by * cx)
    p.add({"id": id, "kind": "polyhedron", "bone": bone, "material": material, "role": role, "tone": tone, "swatch": swatch, "vertices": grid, "triangles": [list(t) if volume > 0 else [t[0], t[2], t[1]] for t in tri]})


def hug(p, id, bone, ink, stations, face, proud):
    """🌊 A thin skin of the model on the tapered near wall: hand-placed (x, low y, high y) along the face `face(x)`."""
    grid = [[r(c) for c in p.local(bone, (x, y, face(x) + d))] for d in (-proud, .002) for x, lo, hi in stations for y in (lo, hi)]
    m, tri = len(stations), []
    quad = lambda a, b, c, d: tri.extend(((a, b, c), (a, c, d)))
    for i in range(m - 1):
        a, b, c, d = 2 * i, 2 * i + 1, 2 * i + 3, 2 * i + 2
        h = 2 * m
        quad(a, b, c, d)
        quad(h + a, h + d, h + c, h + b)
        quad(a, d, h + d, h + a)
        quad(b, h + b, h + c, c)
    h, e = 2 * m, 2 * m - 2
    quad(0, h, h + 1, 1)
    quad(e, e + 1, h + e + 1, h + e)
    solid(p, id, bone, ink, grid, tri)


def shell(p, id, bone, ink, rows, about, role="body", turns=36):
    """🔔 A thin body of the model round an upright axis `about` (x, z): hand-placed rows (y, radius outside, radius inside[, from, to in degrees, 0 ahead and 90 to the left]); a row without angles runs all round; `about` may carry a dent (degrees, y, half width in degrees, half height, depth)."""
    x, z, *dent = about
    ring = len(rows[0]) == 3
    count = turns if ring else 13

    def sunk(a, y):
        if not dent: return 0
        at, level, wide, high, deep = dent[0]
        d = math.hypot(((a - at + 180) % 360 - 180) / wide, (y - level) / high)
        return deep * (1 - d * d) ** 2 if d < 1 else 0
    grid = []
    for side in (1, 2):
        for row in rows:
            a0, a1 = (0, 360) if ring else row[3:5]
            for i in range(count):
                a = a0 + (a1 - a0) * i / (count if ring else count - 1)
                q = row[side] - sunk(a, row[0])
                grid.append([r(c) for c in p.local(bone, (x + q * math.cos(math.radians(a)), row[0], z + q * math.sin(math.radians(a))))])
    m, half, tri = len(rows), len(rows) * count, []
    quad = lambda a, b, c, d: tri.extend(((a, b, c), (a, c, d)))
    for i in range(count if ring else count - 1):
        j = (i + 1) % count
        for k in range(m - 1):
            a, b, c, d = k * count + i, k * count + j, (k + 1) * count + j, (k + 1) * count + i
            quad(a, d, c, b)
            quad(half + a, half + b, half + c, half + d)
        quad(i, j, half + j, half + i)
        a, b = (m - 1) * count + i, (m - 1) * count + j
        quad(a, half + a, half + b, b)
    if not ring:
        for k in range(m - 1):
            a, d = k * count, (k + 1) * count
            quad(a, half + a, half + d, d)
            b, c = a + count - 1, d + count - 1
            quad(b, c, half + c, half + b)
    solid(p, id, bone, ink, grid, tri, role)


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


def sheet(p, id, bone, ink, z, axis, outline, lo, hi, views=ALL, role="body", holes=(), model=False, under=(), sheets=3):
    """🧳 A hand-drawn outline of the case swept along world x (points z, y), y (points x, z) or z (points x, y), so that it swings with the lid in every view (the drawing counts the depth along z from the floor, not from the bone); `model` cuts the same body."""
    material, swatch, tone = INK[ink]
    o = p.s.bones[bone]["frame"]["o"]
    a, b, w, sweep, plane = {"x": (2, 1, 0, "u", "yz"), "y": (0, 2, 1, "v", "zx"), "z": (0, 1, 2, "w", "xy")}[axis]
    home = lambda loop: [((q[1] - o[b], q[0] - o[a]) if axis == "x" else (q[0] - o[a], q[1] - o[b])) + tuple(q[2:]) for q in loop]
    deep = 0 if axis == "z" else o[w]
    d = "".join(spline([q[:2] for q in home(loop)], True, {i for i, q in enumerate(loop) if len(q) > 2}) for loop in (outline, *holes))
    form = lambda name, colour, depth, order, part: {"id": name, "bone": bone, "role": part, "z": round(order, 4), "filled": True, "tone": depth, "swatch": colour, "kind": "path", "d": d, "solid": {"kind": "extruded", "sweep": sweep, "z0": n(lo - deep), "z1": n(hi - deep)}}
    for view in under:
        for k in range(sheets): p.s._add(view, form(f"{id}-paper{k}", "paper", .95, zof(z, view) - .03 + .002 * k, "texture"))
    for view in views: p.s._add(view, form(id, swatch, tone, zof(z, view), role))
    if model:
        def turned(loop, sign):
            loop = [q if axis != "y" else q[::-1] for q in smooth(home(loop))]
            area = sum(s[0] * t[1] - t[0] * s[1] for s, t in zip(loop, loop[1:] + loop[:1]))
            return loop if area * sign > 0 else loop[::-1]
        p.add(cut(id, bone, material, swatch, turned(outline, 1), plane, lo - o[w], hi - o[w], role=role, tone=tone, holes=[[[r(c) for c in q] for q in turned(hole, -1)] for hole in holes] or None))


def touch(p, id, bone, ink, z, axis, outline, lo, hi, views, **more):
    """💦 A second wash on a face of the case."""
    sheet(p, id, bone, ink, z, axis, outline, lo, hi, views=views, role="texture", **{"model": True, **more})


def spun(p, id, bone, ink, x, z, *profile, role="body"):
    """🏺 A turned body of the model about an upright axis: hand-placed (y, radius)."""
    material, swatch, tone = INK[ink]
    p.add(lathe(id, bone, material, swatch, [(y * 1.0 - p.s.bones[bone]["frame"]["o"][1], q) for y, q in profile], [1, 0, 0], (0, 0, 0), role=role, tone=tone))


ZPAD, ZTRAY, ZLID, ZGRIP = (1.2, 1.2, 1.2), (1, 1, 1), (1.4, 1.4, 3), (2, 1.2, 1.1)
ZFAR, ZSIDE, ZNEAR, ZMAST, ZPEG = (3, 3, 1.5), (3, 8, 1.5), (8, 4.6, 1.5), (5, 5, 2), (5.2, 5.2, 2.2)
ZINA, ZINB, ZOUTA, ZOUTB, ZHEAD = (3.8, 6.9, 2.4), (6.2, 6.9, 2.4), (4, 7, 2.6), (6.4, 7, 2.6), (6.6, 7.2, 4.5)
ZBELL, ZNECK, ZCROOK, ZBRACE, ZMP = (6, 6, 4), (6.8, 7.4, 5), (6.7, 6.6, 6), (5.9, 6.4, 4.8), (4.3, 7.6, 5.5)


def s50(p):
    s = p.s
    plan = [(-.3345, .1705, K), (-.05, .1685), (.239, .171, K), (.392, .1895), (.5395, .2115, K), (.5415, .31), (.5385, .409, K), (.39, .4315), (.241, .4495, K), (-.05, .4515), (-.334, .449, K), (-.3605, .424, K), (-.3625, .31), (-.3595, .196, K)]
    inner = [(-.329, .178, K), (.238, .1785, K), (.533, .2175, K), (.5335, .403, K), (.239, .4425, K), (-.33, .442, K), (-.3525, .421, K), (-.352, .199, K)]
    sheet(p, "tray", "case", "tolex", ZTRAY, "y", plan, .004, .15, views=EF)
    sheet(p, "tray-wall", "case", "tolex", ZTRAY, "y", plan, .012, .15, views=P1, holes=[inner], model=True)
    sheet(p, "tray-floor", "case", "tolex2", (1, 1, .9), "y", plan, .006, .016, views=(), role="texture", model=True)
    sheet(p, "pad", "case", "plush", (0, 0, .95), "y", inner, .016, .032, views=P1, role="texture", model=True)
    touch(p, "pad-shade", "case", "plush2", (0, 0, 1.0), "y", [(.05, .19), (.24, .186), (.4, .205), (.526, .224, K), (.527, .33), (.523, .394), (.5, .33), (.46, .262), (.36, .226), (.2, .203)], .032, .036, P1)
    for name, x0, x1, z0, z1, top in (("rest-bell", -.122, -.088, .208, .412, .086), ("rest-slide", .298, .331, .224, .397, .075)):
        sheet(p, name, "case", "plush", ZPAD, "y", [(x0, z0, K), (x1, z0 + .002, K), (x1 + .002, z1, K), (x0 + .001, z1 - .002, K)], .032, top, views=P1, model=True)
        touch(p, name + "-shade", "case", "plush2", up(ZPAD), "y", [(x1 - .016, z0 + .008), (x1 - .003, z0 + .006), (x1 - .002, z1 - .07), (x1 - .008, z1 - .12)], top, top + .004, P1)
    for i, (x, z) in enumerate(((-.3, .22), (-.3, .4), (.48, .24), (.48, .38))): sheet(p, f"foot-{i + 1}", "case", "rubber2", (.9, .9, .5), "y", [(x - .015, z - .014, K), (x + .015, z - .014, K), (x + .014, z + .014, K), (x - .014, z + .013, K)], 0, .013, views=EF, role="texture", model=True)
    touch(p, "near-shade", "case", "tolex2", up(ZTRAY), "z", [(-.02, .012), (.12, .01), (.235, .012, K), (.236, .09), (.232, .134), (.2, .118), (.15, .078), (.07, .04)], .1655, .1705, E1)
    touch(p, "near-core", "case", "tolex3", up(ZTRAY, .07), "z", [(.12, .014), (.2, .011), (.232, .015, K), (.231, .052), (.19, .032)], .1635, .1665, E1)
    touch(p, "taper-shade", "case", "tolex2", up(ZTRAY), "z", [(.262, .016), (.4, .01), (.536, .013, K), (.537, .07), (.532, .136), (.5, .118), (.45, .098), (.37, .078), (.3, .042)], .206, .209, E1, model=False)
    slope = lambda x: .171 + (x - .24) * .135
    hug(p, "taper-shade", "case", "tolex2", [(.268, .015, .024), (.33, .012, .056), (.39, .011, .08), (.46, .012, .1), (.527, .014, .132)], slope, .004)
    touch(p, "end-shade", "case", "tolex2", up(ZTRAY), "x", [(.29, .011), (.36, .01), (.405, .013, K), (.407, .08), (.403, .139), (.375, .12), (.345, .07)], .5385, .5445, F1)
    touch(p, "tear", "case", "torn", up(ZTRAY, .09), "z", [(.112, .046), (.138, .04), (.168, .052), (.166, .078), (.142, .087), (.118, .078)], .1625, .166, E1)
    touch(p, "scuff", "case", "torn", up(ZTRAY, .09), "z", [(-.312, .013), (-.22, .01), (-.135, .014), (-.17, .03), (-.23, .026), (-.285, .041)], .166, .1705, E1)
    sheet(p, "band", "case", "alu", (1.35, 1.35, 1.1), "y", [(a * 1.004 - .0004, .31 + (b - .31) * 1.016, *k) for a, b, *k in plan], .142, .156, views=EF, role="texture", holes=[inner], model=True)
    for name, x in (("latch-1", -.25), ("latch-2", .18)):
        sheet(p, name, "case", "latch", ZGRIP, "z", [(x - .021, .125, K), (x + .02, .126, K), (x + .021, .167, K), (x - .02, .166, K)], .163, .171, views=E1, model=True, under=E1)
        sheet(p, name, "case", "latch", ZGRIP, "y", [(x - .02, .163, K), (x + .02, .163, K), (x + .02, .171, K), (x - .02, .171, K)], .125, .167, views=FP)
        touch(p, name + "-shade", "case", "latch2", up(ZGRIP), "z", [(x + .002, .129), (x + .017, .13), (x + .017, .16), (x + .009, .148)], .1605, .1635, E1)
    line(p, "handle", "case", "grip", ZGRIP, (-.034, .1, .17, .007, .009), (-.03, .1, .148, .009, .01), (-.004, .099, .1455, .009, .01), (.03, .1, .144, .0095, .0105), (.064, .099, .1455, .009, .01), (.089, .1, .148, .009, .01), (.093, .1, .17, .007, .009), role="texture")

    sheet(p, "lid", "case-lid", "tolex", ZLID, "y", plan, .152, .25, views=FP, under=P1, sheets=4)
    sheet(p, "lid", "case-lid", "tolex", ZLID, "y", plan, .245, .25, views=E1, under=E1)
    sheet(p, "lid-near", "case-lid", "tolex", up(ZLID, .16), "z", [(-.361, .153, K), (.09, .151), (.541, .153, K), (.5405, .2), (.5395, .249, K), (.1, .2505), (-.36, .249, K), (-.3615, .2)], .1668, .1672, views=E1, under=E1, sheets=5)
    sheet(p, "lid-wall", "case-lid", "tolex", ZLID, "y", plan, .152, .244, views=(), holes=[inner], model=True)
    sheet(p, "lid-top", "case-lid", "tolex", ZLID, "y", plan, .243, .25, views=(), model=True)
    sheet(p, "lining", "case-lid", "plush", up(ZLID, .03), "y", inner, .222, .2435, views=E1, role="texture", model=True, under=E1)
    touch(p, "lining-shade", "case-lid", "plush2", up(ZLID, .06), "y", [(-.05, .19), (.24, .186), (.4, .205), (.526, .224, K), (.527, .31), (.5, .27), (.42, .24), (.2, .21)], .218, .2225, E1)
    touch(p, "lid-near-shade", "case-lid", "tolex2", up(ZLID, .2), "z", [(.06, .16), (.15, .158), (.236, .159, K), (.237, .2), (.234, .238), (.21, .212), (.16, .178)], .1655, .1705, E1)
    touch(p, "lid-taper-shade", "case-lid", "tolex2", up(ZLID, .2), "z", [(.34, .162), (.43, .157), (.535, .16, K), (.536, .2), (.531, .241), (.5, .222), (.45, .204), (.39, .186)], .206, .209, E1, model=False)
    hug(p, "lid-taper-shade", "case-lid", "tolex2", [(.345, .161, .168), (.4, .158, .186), (.46, .158, .206), (.527, .16, .236)], slope, .004)
    touch(p, "lid-end-shade", "case-lid", "tolex2", up(ZLID), "x", [(.33, .158), (.38, .157), (.405, .16, K), (.406, .2), (.403, .242), (.385, .21)], .5385, .5445, F1)
    pen(p, "taper-edge", "case-lid", "gc", up(ZLID, .22), (.2405, .157, .169), (.2425, .2, .1685), (.2405, .247, .169), views=E1)
    pen(p, "taper-edge-low", "case", "gc", up(ZTRAY, .1), (.2405, .012, .169), (.238, .08, .1685), (.2405, .138, .169), views=E1)
    touch(p, "lid-shade", "case-lid", "tolex2", up(ZLID), "y", [(.1, .183), (.24, .181), (.4, .2), (.527, .22, K), (.53, .3), (.526, .392), (.5, .34), (.47, .27), (.38, .232), (.24, .207)], .249, .254, P1)
    touch(p, "sticker", "case-lid", "ghost", up(ZLID, .1), "y", [(-.036, .259, K), (.03, .257), (.086, .261, K), (.084, .338, K), (.02, .341), (-.034, .337, K)], .2495, .2525, P1)
    touch(p, "lid-scuff", "case-lid", "torn", up(ZLID, .1), "y", [(.27, .292), (.31, .268), (.42, .262), (.47, .292), (.44, .318), (.35, .308), (.3, .322)], .2495, .2555, P1)

    for name, z, a, b, at in (("leg-3", ZFAR, (-.014, .176, -.212), (-.23, .0096, -.087), .1), ("leg-2", ZSIDE, (.014, .176, -.212), (.23, .0096, -.087), .1), ("leg-1", ZNEAR, (0, .176, -.236), (0, .0096, -.486), .1)):
        way = lambda t, a=a, b=b: tuple(i + (j - i) * t for i, j in zip(a, b))
        line(p, name, name, "steel", z, (*way(0), .009), (*way(.45), .0095), (*way(.93), .009), under=EF)
        dash(p, name + "-shade", name, "steel2", up(z), (*(c - (.006 if i == 1 else 0) for i, c in enumerate(way(.08))), .004), (*(c - (.005 if i == 1 else 0) for i, c in enumerate(way(.5))), .0065), (*(c - (.004 if i == 1 else 0) for i, c in enumerate(way(.88))), .003))
        dash(p, name.replace("leg", "tip"), name, "rubber2", up(z, .1), (*way(.88), .0105), (*way(1), .0112))
    line(p, "mast", "stand", "steel", ZMAST, (0, .152, AXIS, .021), (0, .192, AXIS, .0215), (.0005, .2, AXIS, .0138), (.001, .34, AXIS, .0142), (0, .484, AXIS, .0138), under=EF)
    upright(p, "mast-shade", "stand", "steel2", up(ZMAST), (.012, .155, AXIS + .009, .009, .012), (.012, .192, AXIS + .009, .009, .012), (.0065, .203, AXIS + .004, .007, .0085), (.006, .34, AXIS + .004, .0075, .009), (.0075, .478, AXIS + .005, .0055, .008), views=EF)
    shell(p, "mast-shade", "stand", "steel2", [(.206, .0175, .012, -32, 78), (.28, .0185, .012, -40, 92), (.4, .0182, .012, -36, 84), (.476, .017, .012, -10, 60)], (0, AXIS), role="texture")
    line(p, "clamp", "stand", "steel2", up(ZMAST, .1), (0, .484, AXIS, .018), (0, .5, AXIS, .0195), (0, .516, AXIS, .018), role="texture", under=EF)
    dash(p, "screw", "stand", "steel3", up(ZMAST, .12), (-.014, .5, AXIS, .006), (-.03, .501, AXIS, .0062), (-.043, .5, AXIS, .0085))
    line(p, "peg", "stand-peg", "steel", ZPEG, (0, .516, AXIS, .0102), (0, .58, AXIS, .0105), (0, .64, AXIS, .0102), under=EF)
    line(p, "cone", "stand-peg", "rubber", up(ZPEG), (0, .638, AXIS, .018), (0, .65, AXIS, .0375), (0, .682, AXIS, .0305), (0, .7, AXIS, .0175), (0, .76, AXIS, .0158), (0, .822, AXIS, .0095), role="texture", under=ALL)
    upright(p, "cone-shade", "stand-peg", "rubber2", up(ZPEG, .1), (.014, .642, AXIS + .009, .009, .012), (.021, .651, AXIS + .011, .0155, .022), (.017, .682, AXIS + .008, .0125, .018), (.0085, .7, AXIS + .005, .0085, .011), (.006, .78, AXIS + .003, .006, .008), views=EF)
    shell(p, "cone-shade", "stand-peg", "rubber2", [(.65, .0388, .032, -40, 90), (.665, .0364, .031, -40, 90), (.682, .032, .026, -30, 80), (.699, .021, .014, -20, 70)], (0, AXIS), role="texture")

    dash(p, "inner-a", "slide", "chrome", ZINA, (.125, .79, -.122, .0066), (.125, .45, -.122, .0068), (.125, .119, -.122, .0066), under=ALL)
    dash(p, "inner-b", "slide", "chrome", ZINB, (.125, .79, AXIS, .0066), (.125, .45, AXIS, .0068), (.125, .119, AXIS, .0066), under=ALL)
    for tag, z, h in (("a", ZOUTA, -.122), ("b", ZOUTB, AXIS)):
        line(p, f"outer-{tag}", "outer-slide", "nickel", z, (.125, .779, h, .0082), (.1255, .6, h + .001, .0085), (.1245, .33, h - .001, .0084), (.125, .118, h, .0082), under=ALL)
        dash(p, f"outer-{tag}-shade", "outer-slide", "nickel2", up(z), (.129, .5, h + .004, .0025), (.1295, .42, h + .0045, .0052), (.1295, .24, h + .0045, .0058), (.129, .16, h + .004, .0025))
        line(p, f"barrel-{tag}", "slide", "nickel2", up(z, .3), (.125, .782, h, .0105), (.125, .81, h, .0112), (.125, .848, h, .0108), role="texture", under=ALL)
        dash(p, f"ferrule-{tag}", "outer-slide", "nickel2", up(z, .1), (.125, .122, h, .0098), (.125, .096, h, .0098))
    bow = [(.125, .104, -.2198, .0088), (.125, .088, -.2168, .009), (.125, .072, -.2055, .0092), (.125, .061, -.189, .0092), (.125, .0578, -.171, .009), (.125, .061, -.153, .0092), (.125, .072, -.1365, .0092), (.125, .088, -.1252, .009), (.125, .104, -.1222, .0088)]
    line(p, "bow", "outer-slide", "brass", up(ZOUTB, .05), *bow, under=ALL)
    dash(p, "bow-shade", "outer-slide", "brass2", up(ZOUTB, .15), (.127, .058, -.18, .003), (.128, .0555, -.165, .0055), (.128, .059, -.15, .0065), (.128, .07, -.1345, .006), (.127, .087, -.1235, .003))
    dash(p, "knob", "outer-slide", "brass2", up(ZOUTB, .2), (.125, .052, -.171, .0068), (.125, .036, -.171, .0072))
    dash(p, "water-key", "water-key", "nickel2", up(ZOUTB, .3), (.125, .093, -.232, .003), (.125, .077, -.2235, .0048), (.125, .06, -.2135, .003))
    line(p, "grip-brace", "outer-slide", "nickel", up(ZOUTB, -.1), (.125, .757, -.214, .0075), (.125, .7565, -.171, .0078), (.125, .757, -.128, .0075), role="texture", under=F1)
    line(p, "inner-brace", "slide", "nickel", up(ZOUTB, -.1), (.125, .807, -.212, .0075), (.125, .8075, -.171, .0078), (.125, .807, -.13, .0075), role="texture", under=F1)
    line(p, "lock-nut", "slide", "nickel", ZHEAD, (.125, .861, AXIS, .0118), (.125, .85, AXIS, .0125), (.125, .836, AXIS, .0118), under=ALL)

    line(p, "mouthpiece", "mouthpiece", "silver", ZMP, (.125, .828, -.122, .009), (.125, .845, -.122, .0085), (.125, .875, -.122, .0088), (.125, .892, -.122, .015), (.125, .909, -.122, .0195), (.125, .917, -.122, .0192), solid=False, under=ALL)
    spun(p, "mouthpiece", "mouthpiece", "silver", .125, -.122, (.828, .003), (.828, .009), (.845, .0085), (.875, .0088), (.892, .015), (.909, .0195), (.917, .0192), (.917, .0135), (.906, .0115), (.892, .0075), (.89, .003), (.828, .003))
    upright(p, "mouthpiece-shade", "mouthpiece", "silver2", up(ZMP), (.129, .85, -.118, .004, .004), (.13, .876, -.1175, .0045, .005), (.134, .894, -.1155, .006, .008), (.1375, .908, -.114, .006, .01), views=EF)
    shell(p, "mouthpiece-shade", "mouthpiece", "silver2", [(.874, .0112, .006, -20, 75), (.89, .0168, .01, -40, 95), (.905, .0214, .013, -36, 90), (.913, .0218, .014, -20, 70)], (.125, -.122), role="texture")
    upright(p, "cup", "mouthpiece", "silver2", up(ZMP), (.125, .9175, -.122, .0125, .0125), (.125, .9178, -.122, .0125, .0125), views=P1)

    line(p, "neck", "bell-section", "brass", ZNECK, (.125, .855, AXIS, .008), (.1255, .95, AXIS, .0082), (.125, 1.05, AXIS, .008), under=ALL)
    dash(p, "neck-shade", "bell-section", "brass2", up(ZNECK), (.128, .862, AXIS + .003, .003), (.129, .89, AXIS + .0035, .0056), (.128, .912, AXIS + .003, .003))
    line(p, "neck-wear", "bell-section", "worn", up(ZNECK, .1), (.125, .918, AXIS, .008), (.125, .935, AXIS, .0094), (.125, .985, AXIS, .0095), (.125, 1.008, AXIS, .008), role="texture")
    line(p, "brace-front", "bell-section", "nickel", ZBRACE, (.012, .887, AXIS, .0075), (.065, .8875, AXIS, .0078), (.12, .887, AXIS, .0075), role="texture", under=EP)
    line(p, "brace-rear", "bell-section", "nickel", ZBRACE, (.008, 1.022, AXIS, .0075), (.065, 1.0215, AXIS, .0078), (.12, 1.022, AXIS, .0075), role="texture", under=EP)
    line(p, "sleeve-neck", "bell-section", "nickel2", up(ZNECK, .1), (.125, 1.042, AXIS, .0092), (.125, 1.075, AXIS, .0098), (.125, 1.112, AXIS, .0092), role="texture", under=ALL)
    line(p, "sleeve-bell", "bell-section", "nickel2", (6.75, 6.7, 5.2), (0, 1.046, AXIS, .0122), (0, 1.075, AXIS, .0126), (0, 1.112, AXIS, .0122), role="texture", under=ALL)
    crook = [(.125, 1.108, AXIS, .0082), (.1235, 1.126, AXIS, .0084), (.1165, 1.144, AXIS, .0086), (.105, 1.1585, AXIS, .0088), (.0895, 1.169, AXIS, .009), (.0705, 1.1735, AXIS, .0092), (.0525, 1.1732, AXIS, .0094), (.0345, 1.168, AXIS, .0096), (.0185, 1.156, AXIS, .0098), (.0065, 1.14, AXIS, .01), (.001, 1.124, AXIS, .0102), (0, 1.108, AXIS, .0104)]
    line(p, "crook", "tuning-slide", "brass", ZCROOK, *crook, under=ALL)
    dash(p, "crook-shade", "tuning-slide", "brass2", up(ZCROOK), (.0915, 1.1645, AXIS + .003, .003), (.106, 1.155, AXIS + .0035, .0058), (.117, 1.1405, AXIS + .0035, .0062), (.1235, 1.125, AXIS + .003, .0035))
    pen(p, "crook-line", "tuning-slide", "g", up(ZCROOK, .1), (.028, 1.158, AXIS - .009), (.045, 1.168, AXIS - .009), (.066, 1.1705, AXIS - .009), views=EP)
    line(p, "tuning-brace", "tuning-slide", "nickel", ZBRACE, (.008, 1.124, AXIS, .0068), (.062, 1.1245, AXIS, .007), (.118, 1.124, AXIS, .0068), role="texture", under=EP)

    flare = [(0, .5815, AXIS, .1025, .1025), (.0003, .5865, AXIS, .096, .096), (0, .593, AXIS, .087, .087), (-.0004, .601, AXIS, .0772, .0772), (0, .611, AXIS, .0672, .0672), (.0003, .623, AXIS, .0578, .0578), (.0004, .638, AXIS, .049, .049), (0, .653, AXIS, .0424, .0424), (-.0004, .678, AXIS, .035, .035), (0, .713, AXIS, .0284, .0284), (.0004, .763, AXIS, .0226, .0226), (0, .833, AXIS, .0178, .0178), (-.0003, .923, AXIS, .0142, .0142), (0, 1.05, AXIS, .0112, .0112)]
    upright(p, "bell", "bell", "brass", ZBELL, *flare, role="body", under=ALL, sheets=4)
    shell(p, "bell", "bell", "brass", [(.5815, .1025, .1), (.5865, .096, .0935), (.593, .087, .0845), (.601, .0772, .0747), (.611, .0672, .0648), (.623, .0578, .0556), (.638, .049, .0468), (.653, .0424, .0403), (.678, .035, .033), (.713, .0284, .0265), (.763, .0226, .0208), (.833, .0178, .016), (.923, .0142, .0126), (1.05, .0112, .0097)], (0, AXIS, (215, .612, 30, .032, .011)), turns=48)
    shell(p, "bell-lining", "bell", "brass2", [(.584, .0958, .0935, -150, 40), (.5915, .0852, .0832, -165, 60), (.603, .0732, .0712, -170, 66), (.62, .0572, .0552, -160, 56), (.634, .0482, .0464, -135, 30)], (0, AXIS), role="texture")
    upright(p, "bell-shade", "bell", "brass2", up(ZBELL), (.057, .588, AXIS + .034, .021, .046), (.053, .5945, AXIS + .032, .021, .042), (.0435, .606, AXIS + .027, .0195, .036), (.0335, .623, AXIS + .02, .0175, .029), (.0235, .65, AXIS + .0145, .0135, .021), (.0145, .69, AXIS + .009, .011, .016), (.009, .75, AXIS + .0055, .0085, .012), (.0055, .82, AXIS + .0035, .0055, .0085), (.004, .862, AXIS + .002, .002, .003), views=EF)
    shell(p, "bell-shade", "bell", "brass2", [(.5865, .099, .092, 0, 64), (.5945, .0885, .082, -22, 88), (.606, .0755, .069, -30, 98), (.623, .061, .055, -32, 102), (.65, .0465, .04, -30, 100), (.69, .0355, .029, -28, 96), (.75, .0272, .021, -24, 90), (.82, .0215, .0155, -14, 78), (.862, .0188, .014, 12, 50)], (0, AXIS), role="texture")
    dash(p, "bell-above", "bell", "brass2", up(ZBELL), *[(math.sin(math.radians(a)) * q, .59, AXIS - math.cos(math.radians(a)) * q, h) for a, q, h in ((-12, .086, .002), (8, .082, .008), (30, .077, .0145), (52, .074, .0185), (74, .076, .016), (94, .082, .009), (112, .087, .002))], views=P1, solid=False)
    line(p, "stem-wear", "bell", "worn", up(ZBELL, .15), (0, .868, AXIS, .0135), (0, .885, AXIS, .0166), (0, .92, AXIS, .0156), (0, .938, AXIS, .0125), role="texture")
    upright(p, "bell-rim", "bell", "brass2", up(ZBELL, .12), (0, .5795, AXIS, .1025, .1025), (0, .5825, AXIS, .1035, .1035), (0, .5855, AXIS, .0985, .0985), views=EF)
    shell(p, "bell-rim", "bell", "brass2", [(.5795, .1025, .0985), (.583, .1042, .0985), (.5865, .1015, .0955)], (0, AXIS), role="texture", turns=48)
    upright(p, "mouth", "bell", "brass", (6.4, 6.4, 3.8), (0, .5795, AXIS, .1, .1), (0, .5798, AXIS, .1, .1), views=EF, under=EF)
    upright(p, "mouth-deep", "bell", "brass2", (6.45, 6.45, 3.7), (-.014, .5788, AXIS - .012, .062, .062), (-.014, .579, AXIS - .012, .062, .062), views=EF)
    upright(p, "mouth-throat", "bell", "pit", (6.5, 6.5, 3.6), (0, .5782, AXIS, .027, .026), (0, .5784, AXIS, .027, .026), views=EF)
    dash(p, "dent", "bell-dent", "pit", (6.3, 5.8, 4.2), (-.0395, .6215, -.249, .004, .007), (-.0455, .6155, -.253, .0065, .013), (-.0515, .609, -.257, .004, .007))
    dash(p, "dent-bruise", "bell-dent", "worn", (6.25, 5.7, 4.15), (-.034, .637, -.243, .006, .009), (-.041, .626, -.248, .011, .019), (-.052, .612, -.2555, .0125, .021), (-.064, .602, -.263, .006, .01))
    pen(p, "dent-line", "bell-dent", "g", (6.32, 5.9, 4.25), (-.072, .609, -.249), (-.058, .631, -.24), (-.04, .643, -.2385), (-.025, .64, -.25), views=EP)

    s.ground(E_, "ground", "floor", [(-.43, -.001), (-.2, .003), (.2, -.002), (.52, .002), (.64, -.012), (.5, -.03), (.1, -.026), (-.3, -.031), (-.45, -.016)])
    s.ground(F_, "ground", "floor", [(-.55, -.001), (-.2, .003), (.2, -.002), (.45, .002), (.55, -.013), (.4, -.03), (0, -.026), (-.4, -.031), (-.58, -.015)])
    s.ground(P_, "ground", "floor", [(-.33, .19), (-.2, .147), (.1, .151), (.27, .143), (.45, .172), (.585, .19), (.592, .3), (.57, .39), (.5, .4), (.2, .22)])
    s.ground(P_, "ground-stand", "floor", [(-.09, -.29), (.03, -.38), (.17, -.35), (.25, -.24), (.27, -.14), (.17, -.12), (.05, -.2)])


def s100(p):
    s = p.s
    plan = [(-.333, .172, K), (.05, .1675), (.238, .172, K), (.54, .213, K), (.543, .312), (.538, .408, K), (.24, .448, K), (-.06, .4525), (-.335, .448, K), (-.359, .422, K), (-.363, .31), (-.358, .198, K)]
    inner = [(-.325, .184, K), (.237, .184, K), (.527, .223, K), (.527, .398, K), (.238, .436, K), (-.327, .436, K), (-.347, .416, K), (-.346, .204, K)]
    slope = lambda x: .172 + (x - .24) * .136
    sheet(p, "tray", "case", "tolex", ZTRAY, "y", plan, 0, .15, views=EF)
    sheet(p, "tray-wall", "case", "tolex", ZTRAY, "y", plan, .01, .15, views=P1, holes=[inner], model=True)
    sheet(p, "tray-floor", "case", "tolex2", ZTRAY, "y", plan, 0, .014, views=(), role="texture", model=True)
    sheet(p, "pad", "case", "plush", (0, 0, .95), "y", inner, .014, .034, views=P1, role="texture", model=True)
    touch(p, "pad-shade", "case", "plush2", (0, 0, 1.0), "y", [(-.08, .196), (.22, .194), (.38, .213), (.518, .234, K), (.518, .37), (.46, .3), (.34, .25), (.12, .226)], .034, .042, P1)
    touch(p, "near-shade", "case", "tolex2", up(ZTRAY), "z", [(-.1, .015), (.08, .01), (.234, .014, K), (.236, .08), (.23, .13), (.18, .098), (.06, .05)], .161, .17, E1)
    touch(p, "near-core", "case", "tolex3", up(ZTRAY, .07), "z", [(.13, .017), (.228, .016, K), (.229, .06), (.19, .037)], .158, .163, E1)
    touch(p, "taper-shade", "case", "tolex2", up(ZTRAY), "z", [(.262, .016, K), (.4, .011), (.533, .016, K), (.535, .13), (.46, .118), (.34, .1), (.268, .062)], .205, .209, E1, model=False)
    hug(p, "taper-shade", "case", "tolex2", [(.27, .016, .06), (.34, .013, .1), (.44, .012, .115), (.528, .016, .13)], slope, .008)
    touch(p, "end-shade", "case", "tolex2", up(ZTRAY), "x", [(.27, .013), (.35, .01), (.402, .015, K), (.405, .08), (.4, .134), (.355, .09)], .535, .55, F1)
    sheet(p, "band", "case", "alu", (1.35, 1.35, 1.1), "y", [(a * 1.006 - .0005, .31 + (b - .31) * 1.022, *k) for a, b, *k in plan], .138, .162, views=EF, role="texture", holes=[inner], model=True)
    line(p, "handle", "case", "grip", ZGRIP, (-.038, .1, .166, .011, .012), (-.026, .1, .143, .013, .013), (.03, .099, .139, .014, .013), (.086, .1, .143, .013, .013), (.098, .1, .166, .011, .012), role="texture")

    sheet(p, "lid", "case-lid", "tolex", ZLID, "y", plan, .152, .25, views=FP, under=P1, sheets=4)
    sheet(p, "lid", "case-lid", "tolex", ZLID, "y", plan, .239, .25, views=E1, under=E1)
    sheet(p, "lid-near", "case-lid", "tolex", up(ZLID, .16), "z", [(-.359, .154, K), (.1, .151), (.54, .154, K), (.542, .2), (.538, .248, K), (.1, .251), (-.358, .248, K), (-.362, .2)], .1668, .1672, views=E1, under=E1, sheets=5)
    sheet(p, "lid-wall", "case-lid", "tolex", ZLID, "y", plan, .152, .238, views=(), holes=[inner], model=True)
    sheet(p, "lid-top", "case-lid", "tolex", ZLID, "y", plan, .237, .25, views=(), model=True)
    sheet(p, "lining", "case-lid", "plush", up(ZLID, .03), "y", inner, .216, .2375, views=E1, role="texture", model=True, under=E1)
    touch(p, "lining-shade", "case-lid", "plush2", up(ZLID, .06), "y", [(-.04, .196), (.22, .194), (.38, .213), (.518, .234, K), (.516, .33), (.43, .262), (.2, .222)], .208, .217, E1)
    touch(p, "lid-near-shade", "case-lid", "tolex2", up(ZLID, .2), "z", [(.09, .17), (.234, .166, K), (.235, .236), (.19, .205)], .161, .17, E1)
    touch(p, "lid-taper-shade", "case-lid", "tolex2", up(ZLID, .2), "z", [(.27, .167, K), (.4, .164), (.533, .167, K), (.533, .232), (.44, .222), (.33, .212)], .205, .209, E1, model=False)
    hug(p, "lid-taper-shade", "case-lid", "tolex2", [(.275, .167, .186), (.36, .165, .21), (.45, .165, .22), (.528, .167, .23)], slope, .008)
    touch(p, "lid-end-shade", "case-lid", "tolex2", up(ZLID), "x", [(.32, .168), (.402, .167, K), (.402, .236), (.37, .2)], .535, .55, F1)
    pen(p, "taper-edge", "case-lid", "gc", up(ZLID, .22), (.2405, .158, .168), (.244, .2, .167), (.24, .246, .168), views=E1, half=.004)
    touch(p, "lid-shade", "case-lid", "tolex2", up(ZLID), "y", [(.06, .187), (.24, .184), (.4, .206), (.524, .224, K), (.528, .31), (.522, .388), (.48, .3), (.38, .245), (.22, .216)], .248, .26, P1)

    for name, z, a, b in (("leg-3", ZFAR, (-.012, .176, -.213), (-.228, .0125, -.088)), ("leg-2", ZSIDE, (.012, .176, -.213), (.228, .0125, -.088)), ("leg-1", ZNEAR, (0, .176, -.234), (0, .0125, -.482))):
        way = lambda t, a=a, b=b: tuple(i + (j - i) * t for i, j in zip(a, b))
        line(p, name, name, "steel", z, (*way(0), .0125), (*way(.5), .0138), (*way(1), .013), under=EF)
        dash(p, name + "-tip", name, "rubber2", up(z), (*way(.8), .0145), (*way(1), .0145))
    line(p, "mast", "stand", "steel", ZMAST, (0, .15, AXIS, .024), (0, .195, AXIS, .0235), (.001, .21, AXIS, .0165), (.0015, .36, AXIS, .017), (0, .484, AXIS, .0165), under=EF)
    upright(p, "mast-shade", "stand", "steel2", up(ZMAST), (.01, .17, AXIS + .008, .012, .014), (.0085, .21, AXIS + .006, .0085, .0105), (.0075, .36, AXIS + .005, .0095, .012), (.009, .47, AXIS + .006, .006, .009), views=EF)
    shell(p, "mast-shade", "stand", "steel2", [(.215, .024, .013, -36, 84), (.3, .0255, .013, -44, 96), (.42, .025, .013, -36, 84), (.474, .023, .013, -8, 58)], (0, AXIS), role="texture")
    line(p, "clamp", "stand", "steel3", up(ZMAST, .1), (0, .482, AXIS, .021), (0, .5, AXIS, .0235), (0, .518, AXIS, .021), role="texture", under=EF)
    line(p, "peg", "stand-peg", "steel2", ZPEG, (0, .518, AXIS, .013), (0, .58, AXIS, .0135), (0, .64, AXIS, .013), role="texture", under=EF)
    line(p, "cone", "stand-peg", "rubber", up(ZPEG), (0, .638, AXIS, .018), (0, .652, AXIS, .0365), (0, .682, AXIS, .029), (0, .704, AXIS, .016), (0, .82, AXIS, .013), role="texture", under=ALL)
    upright(p, "cone-shade", "stand-peg", "rubber2", up(ZPEG, .1), (.014, .643, AXIS + .009, .011, .014), (.018, .654, AXIS + .01, .0175, .022), (.013, .684, AXIS + .007, .0145, .018), (.005, .72, AXIS + .003, .008, .01), views=EF)
    shell(p, "cone-shade", "stand-peg", "rubber2", [(.652, .0378, .028, -40, 95), (.67, .0338, .024, -40, 95), (.696, .024, .014, -20, 75)], (0, AXIS), role="texture")

    dash(p, "inner-a", "slide", "chrome", ZINA, (.125, .79, -.122, .0105), (.125, .45, -.122, .011), (.125, .119, -.122, .0105), under=ALL)
    dash(p, "inner-b", "slide", "chrome", ZINB, (.125, .79, AXIS, .0105), (.125, .45, AXIS, .011), (.125, .119, AXIS, .0105), under=ALL)
    for tag, z, h in (("a", ZOUTA, -.122), ("b", ZOUTB, AXIS)):
        line(p, f"outer-{tag}", "outer-slide", "nickel", z, (.125, .779, h, .0135), (.1258, .55, h + .001, .014), (.1245, .3, h - .001, .0138), (.125, .106, h, .0135), under=ALL)
        dash(p, f"outer-{tag}-shade", "outer-slide", "nickel2", up(z), (.1325, .48, h + .008, .004), (.133, .4, h + .008, .0085), (.133, .24, h + .008, .009), (.1325, .15, h + .008, .004))
        line(p, f"sleeve-{tag}", "slide", "nickel2", up(z, .3), (.125, .782, h, .0165), (.1255, .82, h, .0175), (.125, .862, h, .0165), role="texture", under=ALL)
    line(p, "bow", "outer-slide", "brass", up(ZOUTB, .05), (.125, .106, -.2195, .014), (.125, .084, -.2145, .0145), (.125, .067, -.1985, .0148), (.125, .06, -.171, .0148), (.125, .067, -.1435, .0148), (.125, .084, -.1275, .0145), (.125, .106, -.1225, .014), under=ALL)
    dash(p, "bow-shade", "outer-slide", "brass2", up(ZOUTB, .15), (.131, .056, -.176, .005), (.1325, .059, -.156, .0095), (.1325, .074, -.133, .01), (.131, .096, -.118, .005))
    line(p, "grip-brace", "outer-slide", "nickel2", up(ZOUTB, -.1), (.125, .752, -.21, .011), (.125, .7515, -.171, .0115), (.125, .752, -.132, .011), role="texture", under=F1)
    line(p, "inner-brace", "slide", "nickel2", up(ZOUTB, -.1), (.125, .812, -.21, .011), (.125, .8125, -.171, .0115), (.125, .812, -.132, .011), role="texture", under=F1)

    line(p, "mouthpiece", "mouthpiece", "silver", ZMP, (.125, .853, -.122, .0125), (.125, .878, -.122, .0125), (.125, .896, -.122, .019), (.125, .918, -.122, .0225), solid=False, under=ALL)
    spun(p, "mouthpiece", "mouthpiece", "silver", .125, -.122, (.853, .003), (.853, .0125), (.878, .0125), (.896, .019), (.918, .0225), (.918, .015), (.904, .0105), (.898, .003), (.853, .003))
    upright(p, "mouthpiece-shade", "mouthpiece", "silver2", up(ZMP), (.131, .872, -.1175, .006, .0065), (.134, .893, -.116, .009, .011), (.137, .913, -.114, .0095, .012), views=EF)
    shell(p, "mouthpiece-shade", "mouthpiece", "silver2", [(.874, .019, .008, -20, 80), (.893, .0255, .012, -45, 100), (.914, .0295, .017, -25, 80)], (.125, -.122), role="texture")

    line(p, "neck", "bell-section", "brass", ZNECK, (.125, .858, AXIS, .0135), (.1257, .96, AXIS, .014), (.125, 1.108, AXIS, .0135), under=ALL)
    dash(p, "neck-shade", "bell-section", "brass2", up(ZNECK), (.132, 1.016, AXIS + .007, .004), (.133, 1.05, AXIS + .0075, .0085), (.132, 1.1, AXIS + .007, .005))
    line(p, "neck-wear", "bell-section", "worn", up(ZNECK, .1), (.125, .915, AXIS, .0135), (.125, .935, AXIS, .016), (.1255, .99, AXIS, .016), (.125, 1.01, AXIS, .0135), role="texture")
    line(p, "brace-front", "bell-section", "nickel2", ZBRACE, (.014, .887, AXIS, .011), (.065, .8878, AXIS, .0115), (.114, .887, AXIS, .011), role="texture", under=EP)
    line(p, "brace-rear", "bell-section", "nickel2", ZBRACE, (.01, 1.022, AXIS, .011), (.065, 1.0212, AXIS, .0115), (.114, 1.022, AXIS, .011), role="texture", under=EP)
    line(p, "crook", "tuning-slide", "brass", ZCROOK, (.125, 1.1, AXIS, .0135), (.1225, 1.126, AXIS, .0138), (.11, 1.1505, AXIS, .014), (.0885, 1.1655, AXIS, .0142), (.0625, 1.17, AXIS, .0145), (.0365, 1.1645, AXIS, .0148), (.016, 1.149, AXIS, .015), (.003, 1.126, AXIS, .015), (0, 1.1, AXIS, .015), under=ALL)
    dash(p, "crook-shade", "tuning-slide", "brass2", up(ZCROOK), (.0885, 1.158, AXIS + .006, .004), (.108, 1.144, AXIS + .0075, .0095), (.122, 1.124, AXIS + .0075, .0095), (.13, 1.104, AXIS + .006, .0045))

    upright(p, "bell", "bell", "brass", ZBELL, (0, .581, AXIS, .1035, .1035), (0, .588, AXIS, .096, .096), (0, .599, AXIS, .081, .081), (0, .616, AXIS, .0645, .0645), (.0007, .637, AXIS, .0505, .0505), (0, .67, AXIS, .0385, .0385), (-.0005, .72, AXIS, .03, .03), (0, .8, AXIS, .0225, .0225), (.0004, .93, AXIS, .0178, .0178), (0, 1.108, AXIS, .015, .015), role="body", under=ALL, sheets=4)
    shell(p, "bell", "bell", "brass", [(.581, .1035, .0995), (.588, .096, .092), (.599, .081, .077), (.616, .0645, .0605), (.637, .0505, .0465), (.67, .0385, .035), (.72, .03, .027), (.8, .0225, .02), (.93, .0178, .0153), (1.108, .015, .0125)], (0, AXIS, (215, .612, 34, .036, .015)), turns=40)
    shell(p, "bell-lining", "bell", "brass2", [(.585, .0962, .092, -145, 35), (.599, .0775, .0735, -168, 62), (.617, .06, .0565, -150, 45)], (0, AXIS), role="texture")
    upright(p, "bell-shade", "bell", "brass2", up(ZBELL), (.052, .59, AXIS + .032, .026, .046), (.044, .601, AXIS + .027, .0265, .042), (.0335, .62, AXIS + .02, .022, .034), (.0225, .648, AXIS + .014, .0185, .026), (.014, .69, AXIS + .009, .0155, .02), (.009, .76, AXIS + .006, .0115, .0145), (.007, .83, AXIS + .005, .006, .008), views=EF)
    shell(p, "bell-shade", "bell", "brass2", [(.588, .104, .09, 4, 60), (.6, .0885, .076, -28, 94), (.62, .07, .058, -34, 104), (.65, .053, .042, -32, 100), (.7, .0405, .031, -28, 94), (.77, .0325, .023, -20, 82), (.83, .0285, .02, 8, 52)], (0, AXIS), role="texture")
    dash(p, "bell-above", "bell", "brass2", up(ZBELL), *[(math.sin(math.radians(a)) * q, .59, AXIS - math.cos(math.radians(a)) * q, h) for a, q, h in ((2, .083, .004), (26, .077, .015), (50, .072, .022), (76, .075, .018), (100, .083, .004))], views=P1, solid=False)
    line(p, "stem-wear", "bell", "worn", up(ZBELL, .15), (0, .862, AXIS, .02), (0, .88, AXIS, .0225), (0, .92, AXIS, .0215), (0, .94, AXIS, .018), role="texture")
    upright(p, "mouth", "bell", "brass", (6.4, 6.4, 3.8), (0, .579, AXIS, .1, .1), (0, .5794, AXIS, .1, .1), views=EF, under=EF)
    upright(p, "mouth-deep", "bell", "brass2", (6.45, 6.45, 3.7), (-.012, .5784, AXIS - .01, .064, .062), (-.012, .5787, AXIS - .01, .064, .062), views=EF)
    upright(p, "mouth-throat", "bell", "pit", (6.5, 6.5, 3.6), (0, .5776, AXIS, .032, .031), (0, .578, AXIS, .032, .031), views=EF)
    dash(p, "dent", "bell-dent", "worn", (6.3, 5.8, 4.2), (-.036, .633, -.244, .007, .01), (-.045, .619, -.2505, .0145, .022), (-.056, .607, -.258, .015, .022), (-.066, .598, -.264, .007, .01))
    pen(p, "dent-line", "bell-dent", "g", (6.32, 5.9, 4.25), (-.078, .61, -.25), (-.058, .637, -.237), (-.03, .646, -.24), views=EP, half=.004)

    s.ground(E_, "ground", "floor", [(-.44, -.002), (-.1, .004), (.3, -.003), (.64, -.012), (.5, -.05), (.05, -.043), (-.35, -.052), (-.47, -.025)])
    s.ground(F_, "ground", "floor", [(-.56, -.002), (-.1, .004), (.3, -.003), (.55, -.014), (.4, -.05), (0, -.043), (-.4, -.052), (-.59, -.024)])
    s.ground(P_, "ground", "floor", [(-.33, .19), (-.1, .13), (.2, .135), (.42, .148), (.6, .19), (.602, .33), (.56, .39), (.4, .32)])
    s.ground(P_, "ground-stand", "floor", [(-.09, -.3), (.04, -.4), (.2, -.36), (.29, -.22), (.25, -.12), (.08, -.2)])


def s200(p):
    s = p.s
    plan = [(-.33, .174, K), (.24, .168, K), (.538, .212, K), (.545, .32), (.537, .41, K), (.24, .449, K), (-.05, .455), (-.334, .446, K), (-.36, .418, K), (-.357, .2, K)]
    inner = [(-.318, .194, K), (.238, .192, K), (.515, .233, K), (.516, .39, K), (.238, .426, K), (-.322, .425, K), (-.337, .406, K), (-.335, .213, K)]
    sheet(p, "tray", "case", "tolex", ZTRAY, "y", plan, 0, .15, views=EF)
    sheet(p, "tray-wall", "case", "tolex", ZTRAY, "y", plan, .02, .15, views=P1, holes=[inner], model=True)
    sheet(p, "tray-floor", "case", "tolex2", ZTRAY, "y", plan, 0, .024, views=(), role="texture", model=True)
    sheet(p, "pad", "case", "plush", (0, 0, .95), "y", inner, .024, .05, views=P1, role="texture", model=True)
    touch(p, "pad-shade", "case", "plush2", (0, 0, 1.0), "y", [(.02, .206), (.24, .206), (.505, .247, K), (.504, .36), (.4, .275), (.2, .245)], .05, .066, P1)
    touch(p, "near-shade", "case", "tolex2", up(ZTRAY), "z", [(-.02, .03), (.12, .017), (.235, .02, K), (.236, .128), (.16, .11), (.05, .062)], .15, .17, E1)
    touch(p, "taper-shade", "case", "tolex2", up(ZTRAY), "z", [(.3, .024), (.42, .018), (.528, .022, K), (.53, .124), (.44, .112), (.33, .078)], .205, .209, E1, model=False)
    hug(p, "taper-shade", "case", "tolex2", [(.31, .024, .066), (.4, .019, .102), (.522, .022, .122)], lambda x: .17 + (x - .24) * .14, .016)
    touch(p, "end-shade", "case", "tolex2", up(ZTRAY), "x", [(.27, .024), (.4, .02, K), (.402, .13), (.34, .09)], .53, .558, F1)
    dash(p, "handle", "case", "grip", ZGRIP, (-.045, .1, .152, .018, .02), (.03, .098, .144, .021, .022), (.105, .1, .152, .018, .02))
    sheet(p, "lid", "case-lid", "tolex", ZLID, "y", plan, .152, .25, views=FP, under=P1, sheets=4)
    sheet(p, "lid", "case-lid", "tolex", ZLID, "y", plan, .23, .25, views=E1, under=E1)
    sheet(p, "lid-near", "case-lid", "tolex", up(ZLID, .16), "z", [(-.357, .154, K), (.1, .15), (.539, .154, K), (.538, .247, K), (.1, .252), (-.357, .247, K)], .1668, .1672, views=E1, under=E1, sheets=5)
    sheet(p, "lid-wall", "case-lid", "tolex", ZLID, "y", plan, .152, .23, views=(), holes=[inner], model=True)
    sheet(p, "lid-top", "case-lid", "tolex", ZLID, "y", plan, .228, .25, views=(), model=True)
    sheet(p, "lining", "case-lid", "plush", up(ZLID, .03), "y", inner, .205, .2285, views=E1, role="texture", model=True, under=E1)
    touch(p, "lid-near-shade", "case-lid", "tolex2", up(ZLID, .2), "z", [(.13, .172), (.232, .168, K), (.23, .234), (.18, .212)], .15, .17, E1)
    touch(p, "lid-shade", "case-lid", "tolex2", up(ZLID), "y", [(.08, .194), (.24, .19), (.52, .23, K), (.527, .31), (.518, .38), (.42, .272), (.24, .236)], .248, .268, P1)

    for name, z, a, b in (("leg-3", ZFAR, (-.01, .172, -.215), (-.222, .0175, -.092)), ("leg-2", ZSIDE, (.01, .172, -.215), (.222, .0175, -.092)), ("leg-1", ZNEAR, (0, .172, -.23), (0, .0175, -.476))):
        line(p, name, name, "steel2", z, (*a, .017), (*((i + j) / 2 for i, j in zip(a, b)), .0195), (*b, .018), role="texture", under=EF)
    line(p, "post", "stand", "steel", ZMAST, (0, .15, AXIS, .03), (0, .2, AXIS, .025), (.002, .38, AXIS, .0245), (0, .64, AXIS, .023), under=EF)
    upright(p, "post-shade", "stand", "steel2", up(ZMAST), (.012, .16, AXIS + .01, .014, .018), (.011, .24, AXIS + .009, .0135, .016), (.0115, .42, AXIS + .009, .013, .0155), (.012, .54, AXIS + .009, .008, .011), views=EF)
    shell(p, "post-shade", "stand", "steel2", [(.17, .047, .02, -20, 70), (.28, .0435, .018, -46, 98), (.42, .0425, .018, -46, 98), (.54, .039, .018, -10, 60)], (0, AXIS), role="texture")
    line(p, "cone", "stand-peg", "rubber2", ZPEG, (0, .64, AXIS, .024), (0, .654, AXIS, .035), (0, .69, AXIS, .027), (0, .82, AXIS, .0165), role="texture", under=ALL)

    loop = [(.125, .775, AXIS, .019), (.127, .5, -.2195, .0205), (.1245, .25, -.2205, .0195), (.125, .11, AXIS, .0195), (.125, .084, -.2105, .02), (.125, .067, -.193, .0202), (.125, .061, -.171, .0202), (.125, .067, -.149, .0202), (.125, .084, -.1315, .02), (.125, .11, -.122, .0195), (.1245, .25, -.1215, .0195), (.127, .5, -.1225, .0205), (.125, .775, -.122, .019)]
    dash(p, "inner-a", "slide", "chrome", ZINA, (.125, .82, -.122, .0165), (.125, .45, -.122, .017), (.125, .12, -.122, .0165), under=ALL)
    dash(p, "inner-b", "slide", "chrome", ZINB, (.125, .82, AXIS, .0165), (.125, .45, AXIS, .017), (.125, .12, AXIS, .0165), under=ALL)
    line(p, "outer-slide", "outer-slide", "nickel", ZOUTB, *loop, under=ALL)
    dash(p, "slide-shade", "outer-slide", "nickel2", up(ZOUTB), (.14, .46, -.108, .007), (.142, .34, -.107, .013), (.142, .16, -.107, .014), (.142, .09, -.12, .014), (.142, .062, -.145, .013), (.14, .052, -.17, .007))
    for tag, z, h in (("a", ZOUTA, -.122), ("b", ZOUTB, AXIS)): line(p, f"sleeve-{tag}", "slide", "nickel2", up(z, .3), (.125, .785, h, .022), (.126, .822, h, .024), (.125, .862, h, .022), role="texture", under=ALL)
    line(p, "inner-brace", "slide", "nickel2", up(ZOUTB, -.1), (.125, .82, -.205, .017), (.125, .82, -.171, .0175), (.125, .82, -.137, .017), role="texture", under=F1)
    line(p, "mouthpiece", "mouthpiece", "silver", ZMP, (.125, .855, -.122, .018), (.125, .88, -.122, .019), (.125, .902, -.122, .0285), (.125, .921, -.122, .0285), role="texture", under=ALL)

    line(p, "neck-and-bow", "bell-section", "brass", ZNECK, (.125, .862, AXIS, .018), (.127, 1.0, AXIS, .019), (.1245, 1.1, AXIS, .0185), (.12, 1.128, AXIS, .0188), (.105, 1.15, AXIS, .019), (.085, 1.1625, AXIS, .0192), (.0625, 1.166, AXIS, .0194), (.04, 1.1615, AXIS, .0194), (.02, 1.149, AXIS, .0194), (.006, 1.128, AXIS, .0192), (0, 1.1, AXIS, .019), (0, 1.045, AXIS, .019), under=ALL)
    dash(p, "bow-shade", "bell-section", "brass2", up(ZNECK), (.092, 1.153, AXIS + .012, .006), (.117, 1.139, AXIS + .014, .013), (.134, 1.112, AXIS + .014, .0135), (.139, 1.06, AXIS + .014, .013), (.138, .99, AXIS + .012, .006))
    dash(p, "neck-wear", "bell-section", "worn", up(ZNECK, .1), (.125, .9, AXIS, .018), (.126, .925, AXIS, .0225), (.126, .955, AXIS, .0225), (.125, .98, AXIS, .018))
    upright(p, "bell", "bell", "brass", ZBELL, (0, .58, AXIS, .1045, .1045), (0, .592, AXIS, .094, .094), (0, .615, AXIS, .069, .069), (.001, .655, AXIS, .046, .046), (0, .73, AXIS, .033, .033), (.001, .86, AXIS, .0245, .0245), (0, 1.06, AXIS, .019, .019), role="body", under=ALL, sheets=4)
    shell(p, "bell", "bell", "brass", [(.58, .1045, .0975), (.592, .094, .087), (.615, .069, .062), (.655, .046, .0395), (.73, .033, .027), (.86, .0245, .0195), (1.06, .019, .0145)], (0, AXIS), turns=32)
    shell(p, "bell-lining", "bell", "brass2", [(.586, .0935, .0865, -140, 30), (.602, .0775, .07, -168, 62), (.622, .0605, .0545, -145, 40)], (0, AXIS), role="texture")
    upright(p, "bell-shade", "bell", "brass2", up(ZBELL), (.045, .592, AXIS + .03, .036, .05), (.034, .617, AXIS + .023, .032, .04), (.022, .66, AXIS + .015, .024, .029), (.015, .73, AXIS + .011, .0175, .021), (.012, .84, AXIS + .009, .0085, .011), views=EF)
    shell(p, "bell-shade", "bell", "brass2", [(.594, .1075, .085, -8, 74), (.617, .087, .06, -36, 106), (.66, .063, .038, -38, 106), (.74, .05, .027, -30, 94), (.84, .042, .02, 6, 56)], (0, AXIS), role="texture")
    dash(p, "bell-above", "bell", "brass2", up(ZBELL), *[(math.sin(math.radians(a)) * q, .59, AXIS - math.cos(math.radians(a)) * q, h) for a, q, h in ((0, .078, .008), (30, .07, .022), (62, .066, .029), (98, .076, .01))], views=P1, solid=False)
    upright(p, "mouth", "bell", "brass2", (6.4, 6.4, 3.8), (0, .578, AXIS, .094, .094), (0, .5788, AXIS, .094, .094), views=EF)
    upright(p, "mouth-throat", "bell", "pit", (6.5, 6.5, 3.6), (0, .576, AXIS, .042, .04), (0, .577, AXIS, .042, .04), views=EF)

    s.ground(E_, "ground", "floor", [(-.45, -.003), (.1, .005), (.62, -.02), (.48, -.1), (0, -.085), (-.4, -.1), (-.5, -.04)])
    s.ground(F_, "ground", "floor", [(-.57, -.003), (0, .005), (.54, -.02), (.38, -.1), (-.05, -.085), (-.45, -.1), (-.61, -.04)])
    s.ground(P_, "ground", "floor", [(-.3, .2), (0, .105), (.42, .11), (.64, .18), (.63, .36), (.4, .3)])
    s.ground(P_, "ground-stand", "floor", [(-.08, -.32), (.08, -.43), (.27, -.33), (.31, -.17), (.1, -.2)])


def s500(p):
    s = p.s
    plan = [(-.335, .172, K), (.24, .165, K), (.54, .212, K), (.538, .408, K), (.24, .454, K), (-.334, .448, K), (-.361, .31)]
    sheet(p, "case", "case", "tolex", ZTRAY, "y", plan, 0, .15, role="texture", model=True)
    touch(p, "case-shade", "case", "tolex2", up(ZTRAY), "z", [(.04, .04), (.2, .028), (.234, .032, K), (.23, .14), (.14, .118)], .12, .172, E1)
    touch(p, "case-end", "case", "tolex2", up(ZTRAY), "x", [(.29, .034), (.395, .032, K), (.395, .142), (.34, .11)], .53, .575, F1)
    sheet(p, "lid", "case-lid", "tolex", ZLID, "y", plan, .15, .25, model=True, under=P1, sheets=3)
    touch(p, "lid-shade", "case-lid", "tolex2", up(ZLID), "y", [(.1, .205), (.25, .195), (.51, .238, K), (.51, .372), (.36, .29)], .245, .3, P1)

    for name, z, a, b in (("leg-3", ZFAR, (-.01, .165, -.215), (-.215, .025, -.096)), ("leg-2", ZSIDE, (.01, .165, -.215), (.215, .025, -.096)), ("leg-1", ZNEAR, (0, .165, -.23), (0, .025, -.468))):
        dash(p, name, name, "steel2", z, (*a, .025), (*((i + j) / 2 for i, j in zip(a, b)), .028), (*b, .026), under=EF, sheets=2)
    dash(p, "post", "stand", "steel2", ZMAST, (0, .15, AXIS, .036), (.002, .4, AXIS, .034), (0, .62, AXIS, .032), (0, .65, AXIS, .037), (0, .72, AXIS, .026), (0, .8, AXIS, .02), under=EF, sheets=2)

    dash(p, "inner-a", "slide", "chrome", ZINA, (.125, .858, -.122, .023), (.125, .45, -.122, .023), (.125, .13, -.122, .022), under=ALL, sheets=2)
    dash(p, "inner-b", "slide", "chrome", ZINB, (.125, .858, AXIS, .023), (.125, .45, AXIS, .023), (.125, .13, AXIS, .022), under=ALL, sheets=2)
    dash(p, "outer-slide", "outer-slide", "nickel", ZOUTB, (.125, .775, -.221, .026), (.127, .45, -.222, .027), (.125, .12, -.221, .0265), (.125, .088, -.206, .0265), (.125, .073, -.171, .0265), (.125, .088, -.136, .0265), (.125, .12, -.121, .0265), (.127, .45, -.12, .027), (.125, .775, -.121, .026), under=ALL, sheets=2)
    dash(p, "slide-shade", "outer-slide", "nickel2", up(ZOUTB), (.148, .42, -.099, .012), (.152, .28, -.096, .02), (.152, .14, -.098, .021), (.148, .09, -.122, .012))
    dash(p, "mouthpiece", "mouthpiece", "silver2", ZMP, (.125, .85, -.122, .026), (.125, .885, -.122, .029), (.125, .925, -.122, .035), under=ALL, sheets=2)

    dash(p, "neck-and-bow", "bell-section", "brass", ZNECK, (.125, .855, AXIS, .025), (.127, 1.0, AXIS, .026), (.124, 1.095, AXIS, .026), (.108, 1.138, AXIS, .026), (.0625, 1.158, AXIS, .0265), (.017, 1.138, AXIS, .0265), (.001, 1.095, AXIS, .0265), (0, 1.03, AXIS, .026), under=ALL, sheets=2)
    dash(p, "bow-shade", "bell-section", "brass2", up(ZNECK), (.12, 1.142, AXIS + .02, .012), (.142, 1.1, AXIS + .024, .02), (.147, 1.0, AXIS + .024, .021), (.142, .92, AXIS + .02, .012))
    upright(p, "bell", "bell", "brass", ZBELL, (0, .578, AXIS, .106, .106), (0, .596, AXIS, .094, .094), (0, .64, AXIS, .06, .06), (.001, .74, AXIS, .038, .038), (0, 1.05, AXIS, .0265, .0265), role="body", under=ALL, sheets=3)
    shell(p, "bell", "bell", "brass", [(.578, .106, .09), (.596, .094, .078), (.64, .06, .044), (.74, .038, .022), (1.05, .0265, .014)], (0, AXIS), turns=28)
    upright(p, "bell-shade", "bell", "brass2", up(ZBELL), (.036, .596, AXIS + .026, .046, .056), (.022, .642, AXIS + .016, .034, .04), (.015, .74, AXIS + .012, .021, .024), (.013, .82, AXIS + .01, .011, .013), views=EF)
    shell(p, "bell-shade", "bell", "brass2", [(.598, .128, .07, -26, 92), (.645, .096, .04, -46, 114), (.74, .074, .024, -40, 104), (.83, .06, .02, 0, 62)], (0, AXIS), role="texture")
    upright(p, "bell-above", "bell", "brass2", up(ZBELL), (.04, .59, AXIS - .038, .05, .04), (.04, .592, AXIS - .038, .05, .04), views=P1)
    upright(p, "mouth", "bell", "worn", (6.4, 6.4, 3.8), (0, .575, AXIS, .066, .064), (0, .577, AXIS, .066, .064), views=EF)

    s.ground(E_, "ground", "floor", [(-.48, -.03), (.05, .004), (.62, -.05), (.4, -.2), (-.35, -.19)])
    s.ground(F_, "ground", "floor", [(-.6, -.03), (0, .004), (.54, -.05), (.32, -.2), (-.45, -.19)])
    s.ground(P_, "ground", "floor", [(-.2, .19), (.2, .05), (.62, .1), (.68, .3), (.4, .28)])


def said(*pairs):
    """📝 The four decisions of a sheet in both languages."""
    return {k: text(*w) for k, w in zip(("essence", "proportions", "simplified", "omitted"), pairs)}


SHEETS = [
    (50, s50,
     said(("Every tube one wet stroke, the bell a pale ochre flare with a full ochre lens on its shadow side, bare brass in sienna on neck and stem, the dent a sienna bloom with a sepia core under one pencil arc; behind it the pale coffin case with its dark right half.",
           "Jedes Rohr ein nasser Strich, das Schallstück ein heller Ockertrichter mit vollem Ockertupfer auf der Schattenseite, blankes Messing in Siena an Hals und Schaft, die Delle eine Sienablüte mit Sepiakern unter einem Bleistiftbogen; dahinter der helle Sargkoffer mit dunkler rechter Hälfte."),
          ("Slide tubes 17 mm, neck 16 mm, braces 15 mm wide, legs 19 mm; contours sway by 1 to 5 mm.", "Zugrohre 17 mm, Hals 16 mm, Stege 15 mm breit, Beine 19 mm; Konturen schwingen um 1 bis 5 mm."),
          ("Water key one short stroke, latches a paper touch with a grey one, hinges behind the case left to the paper.", "Wasserklappe ein kurzer Strich, Schlösser ein Papiertupfer mit einem grauen, die Scharniere hinter dem Koffer bleiben Papier."),
          ("Handle posts, saddle of the water key.", "Griffhalter, Sattel der Wasserklappe.")),
     said(("Bell as an open spun skin with the dent pressed in and an ochre lining, touches as thin skins that hug tube, cone and flare; case and lid as hollow boxes with red velour.",
           "Schallstück als offene gedrückte Haut mit eingedrückter Delle und ockerfarbenem Futter, Tupfer als dünne Häute an Rohr, Kegel und Trichter; Koffer und Deckel als hohle Kästen mit rotem Velours."),
          ("As the 1:50 drawing; bell wall 2 mm, touches 3 to 5 mm proud, dent 11 mm deep.", "Wie die Zeichnung 1:50; Schallstückwand 2 mm, Tupfer 3 bis 5 mm vorstehend, Delle 11 mm tief."),
          ("The cup of the mouthpiece is open, the slide tubes are solid strokes.", "Der Kessel des Mundstücks ist offen, die Zugrohre sind massive Striche."),
          ("Ground wash (paint on the paper).", "Bodenlavierung (Farbe auf dem Papier)."))),
    (100, s100,
     said(("Fewer, wider strokes: slide, bow and neck one touch each, the bell with one lens, two sienna bands and the dent as one sienna touch; the case two pale masses with a light band between.",
           "Weniger, breitere Striche: Zug, Bogen und Hals mit je einem Tupfer, das Schallstück mit einer Linse, zwei Sienabändern und der Delle als einem Sienatupfer; der Koffer zwei helle Massen mit hellem Band dazwischen."),
          ("Slide tubes and neck painted 28 mm, sleeves 35 mm, braces 23 mm, legs 28 mm, closure band 24 mm.", "Zugrohre und Hals 28 mm breit gemalt, Hülsen 35 mm, Stege 23 mm, Beine 28 mm, Verschlussband 24 mm."),
          ("Barrels, nut and receiver are one sleeve per tube, hub and mast one stroke, the tuning sleeves lie in the bow.", "Griffhülsen, Mutter und Aufnahme sind eine Hülse je Rohr, Nabe und Mast ein Strich, die Stimmzughülsen liegen im Bogen."),
          ("Latches, feet, foam rests, water key, knob, clamp screw, torn covering, sticker ghost.", "Schlösser, Füße, Schaumauflagen, Wasserklappe, Knopf, Klemmschraube, gerissener Bezug, Aufkleberrest.")),
     said(("Hollow bell with a pressed dent, hollow case and lid with red velour, one body per tube, touches as skins on the shadow side.",
           "Hohles Schallstück mit eingedrückter Delle, hohler Koffer und Deckel mit rotem Velours, ein Körper je Rohr, Tupfer als Häute auf der Schattenseite."),
          ("As the 1:100 drawing; bell wall 4 mm, case wall 12 mm, touches 8 to 12 mm proud, dent 15 mm deep.", "Wie die Zeichnung 1:100; Schallstückwand 4 mm, Kofferwand 12 mm, Tupfer 8 bis 12 mm vorstehend, Delle 15 mm tief."),
          ("The mouthpiece keeps a shallow cup.", "Das Mundstück behält einen flachen Kessel."),
          ("Ground wash (paint on the paper).", "Bodenlavierung (Farbe auf dem Papier)."))),
    (200, s200,
     said(("One wash per mass: ochre bell, ochre hook of neck and bow, grey loop of the slide, grey post on three dark legs before the pale case; one sienna touch where the neck lay.",
           "Eine Lavierung je Masse: Schallstück in Ocker, Haken aus Hals und Bogen in Ocker, graue Schleife des Zugs, grauer Pfosten auf drei dunklen Beinen vor dem hellen Koffer; ein Sienatupfer, wo der Hals lag."),
          ("Slide loop 40 mm, neck 38 mm, sleeves 47 mm, legs 38 mm, post 49 mm wide.", "Zugschleife 40 mm, Hals 38 mm, Hülsen 47 mm, Beine 38 mm, Pfosten 49 mm breit."),
          ("Outer slide one loop, neck and tuning bow one stroke, peg and mast one post.", "Außenzug eine Schleife, Hals und Stimmbogen ein Strich, Zapfen und Mast ein Pfosten."),
          ("Braces of the bell, grip brace, closure band, dent, stem wear, every pencil detail.", "Stege des Schallstücks, Griffsteg, Verschlussband, Delle, Schaftabrieb, jedes Bleistiftdetail.")),
     said(("Hollow bell, hollow case and lid with red velour, slide as an open loop over two inner tubes, touches in full pigment on the shadow side.",
           "Hohles Schallstück, hohler Koffer und Deckel mit rotem Velours, Zug als offene Schleife über zwei Innenrohren, Tupfer in vollem Pigment auf der Schattenseite."),
          ("As the 1:200 drawing; bell wall 7 mm, case wall 20 mm, touches 15 to 20 mm proud.", "Wie die Zeichnung 1:200; Schallstückwand 7 mm, Kofferwand 20 mm, Tupfer 15 bis 20 mm vorstehend."),
          ("The mouthpiece is one solid drop.", "Das Mundstück ist ein massiver Tropfen."),
          ("Ground wash (paint on the paper).", "Bodenlavierung (Farbe auf dem Papier)."))),
    (500, s500,
     said(("The sign: an ochre flare under a hook with a grey loop beside it, on a dark tripod before a pale long blot, on a blue dash.", "Das Zeichen: ein Ockertrichter unter einem Haken, daneben eine graue Schleife, auf dunklem Dreibein vor einem hellen langen Fleck, auf blauem Strich."),
          ("Slide loop and neck 53 mm, legs 56 mm, post 68 mm wide; only bell and lid carry the pencil.", "Zugschleife und Hals 53 mm, Beine 56 mm, Pfosten 68 mm breit; nur Schallstück und Deckel tragen den Bleistift."),
          ("Stand head and cone one stroke with the post, the case two blots of one swatch.", "Ständerkopf und Kegel ein Strich mit dem Pfosten, der Koffer zwei Flecken eines Farbtons."),
          ("Handle, brace of the slide, every trace of use, every pencil detail.", "Griff, Steg des Zugs, jede Gebrauchsspur, jedes Bleistiftdetail.")),
     said(("Bell as a thick open flare, slide as an open loop, post, three legs, case and lid as two soft blocks, each main form with one touch in full pigment.", "Schallstück als dicker offener Trichter, Zug als offene Schleife, Pfosten, drei Beine, Koffer und Deckel als zwei weiche Blöcke, jede Hauptform mit einem Tupfer in vollem Pigment."),
          ("As the 1:500 drawing; bell wall 16 mm, touches 25 to 50 mm proud.", "Wie die Zeichnung 1:500; Schallstückwand 16 mm, Tupfer 25 bis 50 mm vorstehend."),
          ("Case and lid are filled.", "Koffer und Deckel sind gefüllt."),
          ("Ground dash (paint on the paper).", "Bodenstrich (Farbe auf dem Papier)."))),
]
only = [int(a) for a in sys.argv[1:]]
for scale, artist, drawn, modelled in SHEETS:
    if only and scale not in only: continue
    page = Garden(PATH, scale, INK)
    artist(page)
    page.write(drawn, modelled, NOTES)
