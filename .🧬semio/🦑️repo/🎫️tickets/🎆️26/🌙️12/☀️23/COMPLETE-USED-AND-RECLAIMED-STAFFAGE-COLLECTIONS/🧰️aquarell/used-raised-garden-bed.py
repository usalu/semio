"""🥬 Used community raised bed in aquarell at 1:50, 1:100, 1:200 and 1:500: the greyed plank box as one pale neutral wash with open pencil joints, a neutral touch low on the right and a dark splash band at the foot, the one fresh top plank in ochre, a cool line under the cap, the hand-polished stretch of the cap in warm sienna, moist soil in sienna with a sepia pool, and the planting as loose scalloped clouds in pale and full sap green with a cool glaze on the kale, pink chive dots and ochre nasturtium dots. Every number is placed by hand."""
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, ALL, text, ring, blob, stroke, slab, cut, turn, move, rim
from garden import Garden

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🪑️objects/used-raised-garden-bed", "ground"
LW, LF, SM, WF, LG = "larch-weathered", "larch-fresh", "soil-moist", "woody-fill", "leaf-green"
NT, NP, BS, BP, YO, YP, UP, SB, SG, GP, AP, SE = "neutral-tint", "neutral-tint-pale", "burnt-sienna", "burnt-sienna-pale", "yellow-ochre", "yellow-ochre-pale", "ultramarine-pale", "shadow-blue", "sap-green", "sap-green-pale", "alizarin-pale", "sepia"
NOTES = text("Home-built raised bed of greyed larch planks, painted wet: the box is one pale neutral wash with open pencil joints, a neutral touch low on the right and a dark splash band at the foot, the replaced top plank is fresh ochre, a cool line lies under the cap and the stretch polished by hands is warm sienna; the soil is moist sienna with a sepia pool on the side of the light; lettuce, kale, chives, thyme and nasturtium are loose scalloped clouds of pale sap green with full green low on the right, a cool glaze on the kale, pink dots for the chive blossom and ochre dots for the nasturtium.", "Selbstgebautes Hochbeet aus vergrauten Lärchenbohlen, nass gemalt: der Kasten ist eine helle Neutraltinte mit offenen Bleistiftfugen, einem neutralen Tupfer unten rechts und einem dunklen Spritzwasserband am Fuss, die ersetzte oberste Bohle ist frisches Ocker, unter der Abdeckung liegt eine kühle Linie, die von Händen polierte Strecke ist warmes Siena; die Erde ist feuchtes Siena mit einer Sepialache auf der Lichtseite; Salat, Federkohl, Schnittlauch, Thymian und Kapuzinerkresse sind lose gebuchtete Wolken in hellem Saftgrün mit vollem Grün unten rechts, einer kühlen Lasur am Kohl, rosa Punkten für die Schnittlauchblüte und Ockerpunkten für die Kresse.")
TOUCHES = ([(20, 30, .62, .4), (150, -10, .64, .38), (260, 20, .6, .42), (330, -40, .58, .42)], [(70, -20, .64, .38), (190, 35, .6, .42), (300, 0, .63, .4)], [(110, 25, .62, .4), (230, -30, .6, .42), (350, 15, .64, .38), (40, -50, .56, .44)])
MARKS = ([1.0, 0.78, 1.08, 0.7, 0.95, 1.12], [0.88, 1.1, 0.74, 1.02, 0.84, 1.06], [1.06, 0.9, 0.72, 1.0, 1.1, 0.8])
HOLE = [(-0.46, 0.04), (-0.46, 1.96), (0.46, 1.96), (0.46, 0.04)]


def scallops(notches):
    """☁️ The contour of a foliage cloud: counter-clockwise notches (x, y, swell) where the brush is lifted, each lobe swelling outward to the next notch."""
    out = []
    for i, (ax, ay, swell) in enumerate(notches):
        bx, by = notches[(i + 1) % len(notches)][:2]
        dx, dy = bx - ax, by - ay
        length = math.hypot(dx, dy)
        nx, ny = dy / length * swell, -dx / length * swell
        out += [(ax, ay, K), (ax + dx * 0.27 + nx, ay + dy * 0.27 + ny), (ax + dx * 0.71 + nx * 0.92, ay + dy * 0.71 + ny * 0.92)]
    return out


def cloud(s, view, id, notches, z, role="body", under=1):
    """🌿 One pale green wash cloud of the planting over a paper underlay."""
    points = scallops(notches)
    for i in range(under):
        s.glaze(view, f"{id}-paper{i}", "plants", points, "paper", .95, z - 0.03 + 0.01 * i)
    s.wash(view, id, "plants", points, GP, .85, z, role=role)


def touch(s, view, id, bone, notches, swatch, tone, z):
    """🍃 A second touch with a scalloped edge, laid through hand-placed notches."""
    s.glaze(view, id, bone, scallops(notches), swatch, tone, z)


def dabs(s, view, name, swatch, tone, z, marks):
    """🖌️ Brush marks on the planting: one freehand ring per hand-placed mark (x, y, radius, squash)."""
    for i, (x, y, r_, flat) in enumerate(marks):
        s.glaze(view, f"{name}-{i}", "plants", ring(x, y, [r_ * k for k in MARKS[i % 3]], flat, 25 * i), swatch, tone, z)


def dots(s, view, name, swatch, tone, spots, r_):
    """🌼 Blossom dots on reserved paper."""
    for i, (x, y) in enumerate(spots):
        dot = ring(x, y, [r_, r_ * 0.9, r_ * 1.06, r_ * 0.94, r_ * 1.03], 1.0, 20 * i)
        s.glaze(view, f"{name}-paper-{i}", "plants", dot, "paper", .95, 7.9)
        s.glaze(view, f"{name}-{i}", "plants", dot, swatch, tone, 8)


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


def lying(a, b, lo, hi, sag):
    """➖ A lying board with hand-bowed long edges."""
    mid = (a + b) / 2
    return [(a, lo, K), (a, hi, K), (mid, hi + sag), (b, hi, K), (b, lo, K), (mid, lo - sag / 2)]


def upright(x0, x1, lo, hi, lean):
    """🪵 A standing post with both long edges bowed by `lean`."""
    return [(x0, lo, K), (x0 + lean, (lo + hi) / 2), (x0, hi, K), (x1, hi, K), (x1 + lean, (lo + hi) / 2), (x1, lo, K)]


def box3(p, bow, top, skirt, band, cap=None, fresh=None):
    """📦 The plank box in the round: the wall ring cut from its bowed plan, the splash skirt and the cool band under the cap proud of it, the cap ring and the fresh plank as a plate on the south wall."""
    south, north = bow
    grow = lambda d: [(-0.5 - d, -d), (-0.5 - south * 0.73 - d, 0.5), (-0.5 - south - d, 0.9), (-0.5 - south * 0.6 - d, 1.4), (-0.5 - d, 2.0 + d), (0.5 + d, 2.0 + d), (0.5 + north * 0.7 + d, 1.4), (0.5 + north + d, 1.0), (0.5 + north * 0.6 + d, 0.5), (0.5 + d, -d)]
    p.add(cut("wall", "frame", LW, NP, grow(0.0), "zx", 0.0, top, tone=.88, holes=[HOLE]),
          cut("splash", "frame", LW, NT, grow(skirt[0]), "zx", 0.0, skirt[1], role="texture", tone=.62, holes=[HOLE]))
    if band: p.add(cut("cap-cool", "frame", LW, SB, grow(band[0]), "zx", top - band[1], top, role="texture", tone=.6, holes=[HOLE]))
    if cap: p.add(cut("cap", "frame", LW, NP, [(-0.52, -0.02), (-0.523, 1.0), (-0.52, 2.02), (0.0, 2.022), (0.52, 2.02), (0.522, 1.0), (0.52, -0.02), (0.0, -0.021)], "zx", top, top + cap[0], tone=.92, holes=[[(-0.52 + cap[1], -0.02 + cap[1]), (-0.52 + cap[1], 2.02 - cap[1]), (0.52 - cap[1], 2.02 - cap[1]), (0.52 - cap[1], -0.02 + cap[1])]]))
    if fresh:
        lo, hi, d = fresh
        p.add(cut("plank-fresh", "frame", LF, YP, [(-0.5 - d, 0.09), (-0.5 - south * 0.73 - d, 0.5), (-0.5 - south - d, 0.9), (-0.5 - south * 0.6 - d, 1.4), (-0.5 - d, 1.91), (-0.47, 1.91), (-0.47, 0.09)], "zx", lo, hi, tone=.8))


def earth3(p, top, pool):
    """🟤 Woody fill, moist soil and the sepia pool that lies on the soil on the side of the light."""
    p.add(slab("fill", "fill", WF, BS, (1.9, 0.28, 0.9), (1.0, 0.15, 0.0), tone=.5, round=0.03),
          cut("soil", "soil", SM, BP, HOLE, "zx", 0.3, top, tone=.7),
          cut("soil-pool", "soil", SM, SE, [(z, x) for x, z in rounded(pool)], "zx", top, top + 0.006, role="texture", tone=.45))


def tuft(p, id, bone, material, swatch, tone, centre, radii, lobes, mesh, role="body", core=0.6):
    """🌿 One loose foliage volume: balls that overlap round a core, fused into one skin that sinks to a soft notch where two of them meet. `lobes` are (turn in degrees from ahead to the left, rise in degrees, reach, size) in the unit of the volume, which is then laid into the box `centre` ± `radii`; returns the point of the skin in a direction."""
    balls = [(0.0, 0.0, 0.0, core)] + [(reach * math.cos(math.radians(rise)) * math.cos(math.radians(turn_)), reach * math.sin(math.radians(rise)), reach * math.cos(math.radians(rise)) * math.sin(math.radians(turn_)), size) for turn_, rise, reach, size in lobes]

    def skin(d):
        far = 0.0
        for x, y, z, size in balls:
            along = d[0] * x + d[1] * y + d[2] * z
            inside = along * along - x * x - y * y - z * z + size * size
            if inside >= 0: far += (along + math.sqrt(inside)) ** 7
        return tuple(far ** (1 / 7) * c for c in d)

    around, up = mesh
    directions = [(0.0, -1.0, 0.0)]
    for j in range(1, up):
        lat = math.radians(-90 + 180 * j / up)
        directions += [(math.cos(lat) * math.cos(lon), math.sin(lat), math.cos(lat) * math.sin(lon)) for lon in (math.radians(360 * (i + 0.5 * (j % 2)) / around) for i in range(around))]
    directions.append((0.0, 1.0, 0.0))
    raw = [skin(d) for d in directions]
    low, high = [min(q[k] for q in raw) for k in range(3)], [max(q[k] for q in raw) for k in range(3)]
    fit = lambda q: tuple(centre[k] + radii[k] * (2 * (q[k] - low[k]) / (high[k] - low[k]) - 1) for k in range(3))
    vertices = [p.s.local(bone, fit(q)) for q in raw]
    last, triangles = len(vertices) - 1, []
    for i in range(around):
        n = (i + 1) % around
        triangles.append([0, 1 + i, 1 + n])
        for j in range(up - 2):
            a, b = 1 + j * around, 1 + (j + 1) * around
            triangles += [[a + i, b + i, b + n], [a + i, b + n, a + n]]
        triangles.append([last, last - around + n, last - around + i])
    volume = sum(sum(vertices[i][0] * (vertices[j][1] * vertices[m][2] - vertices[j][2] * vertices[m][1]) for i, j, m in ((a, b, c), (b, c, a), (c, a, b))) for a, b, c in triangles)
    if volume < 0: triangles = [[a, c, b] for a, b, c in triangles]
    p.add({"id": id, "kind": "polyhedron", "bone": bone, "material": material, "role": role, "tone": tone, "swatch": swatch, "vertices": [[round(c, 5) for c in point] for point in vertices], "triangles": triangles})

    def on(direction, sunk=0.0):
        length = math.sqrt(sum(c * c for c in direction))
        at = fit(skin(tuple(c / length for c in direction)))
        return tuple(centre[k] + (at[k] - centre[k]) * (1 - sunk) for k in range(3))
    return on


def plants3(p, bodies, deep, cool=(), sun=(), spots=(), bead=0.03, mesh=(16, 9)):
    """🥬 The planting in the round: loose pale green foliage volumes with a scalloped skin, full green touches of the same kind proud on the shadow side, cool and sun touches and blossom beads on the skin (volume, direction, swatch)."""
    skins = {name: tuft(p, name, "plants", LG, GP, .7, centre, radii, lobes, mesh) for name, (centre, radii, lobes) in bodies.items()}
    for i, (centre, radii) in enumerate(deep):
        tuft(p, f"touch-{SG}-{i}", "plants", LG, SG, .45, centre, radii, TOUCHES[i % 3], (mesh[0] - 4, mesh[1] - 2), role="texture")
    for group, swatch, tone in ((cool, UP, .5), (sun, YP, .9)):
        for i, (centre, radii) in enumerate(group):
            p.add(p.s.cloud(f"touch-{swatch}-{i}", "plants", LG, swatch, centre, radii, role="texture", tone=tone))
    for i, (name, direction, swatch) in enumerate(spots):
        p.add(p.s.cloud(f"bead-{i}", "plants", LG, swatch, skins[name](direction, 0.05), (bead, bead, bead), role="detail", tone=.7))


def s50(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-0.2, 0.0), (0.6, 0.01), (1.5, 0.006), (2.3, 0.0), (2.34, -0.016), (1.2, -0.03), (0.2, -0.026), (-0.18, -0.014)])
    s.wash(E_, "wall", "frame", [(0.09, 0.0, K), (0.088, 0.3), (0.09, 0.6, K), (1.0, 0.604), (1.91, 0.6, K), (1.912, 0.3), (1.91, 0.0, K), (1.0, -0.002)], NP, .85, 2, curve=False)
    s.glaze(E_, "wall-warm", "frame", [(0.11, 0.162, K), (0.6, 0.158), (1.0, 0.165), (1.12, 0.22), (0.85, 0.288), (0.45, 0.296), (0.11, 0.29, K)], BP, .85, 2.1)
    wall_shade = [(1.25, 0.13), (1.6, 0.12), (1.895, 0.12, K), (1.895, 0.57, K), (1.84, 0.4), (1.74, 0.26), (1.5, 0.18)]
    s.glaze(E_, "wall-shade", "frame", wall_shade, NT, .65, 2.2)
    touch(s, E_, "splash", "frame", [(0.1, 0.012, .001), (1.9, 0.012, .001), (1.9, 0.09, .02), (1.55, 0.11, .02), (1.2, 0.07, .02), (0.85, 0.1, .02), (0.5, 0.06, .02), (0.1, 0.08, .001)], NT, .65, 2.3)
    s.glaze(E_, "splash-core", "frame", [(1.55, 0.016), (1.89, 0.016, K), (1.89, 0.07), (1.7, 0.045)], SE, .5, 2.4)
    s.glaze(E_, "moss", "frame", [(0.1, 0.07), (0.3, 0.085), (0.28, 0.14), (0.16, 0.16), (0.1, 0.12)], SG, .7, 2.4)
    fresh = [(0.09, 0.6, K), (0.09, 0.75, K), (0.8, 0.753), (1.91, 0.75, K), (1.91, 0.6, K), (1.0, 0.597)]
    fresh_touch = [(1.1, 0.61), (1.6, 0.608), (1.89, 0.612, K), (1.89, 0.7, K), (1.5, 0.665)]
    s.wash(E_, "plank-fresh", "frame", fresh, YP, .9, 2.05, curve=False)
    s.glaze(E_, "plank-fresh-touch", "frame", fresh_touch, YO, .7, 2.15)
    s.glaze(E_, "cap-cool", "frame", [(0.1, 0.748, K), (1.9, 0.748, K), (1.9, 0.722), (1.0, 0.728), (0.1, 0.724)], SB, .75, 2.3)
    for j, (a, b, lean) in enumerate(((0.0, 0.09, 0.003), (1.91, 2.0, -0.003))):
        s.wash(E_, f"post-{j}", "frame", upright(a, b, 0.0, 0.75, lean), NP, .85, 2.5, curve=False)
        s.glaze(E_, f"post-shade-{j}", "frame", [(b - 0.04, 0.1), (b - 0.012, 0.1, K), (b - 0.012, 0.72, K), (b - 0.03, 0.4)], NT, .65, 2.6)
    for j, pts in enumerate(([(0.12, 0.152), (0.7, 0.148), (1.2, 0.153)], [(0.5, 0.3), (1.2, 0.303), (1.88, 0.298)], [(0.12, 0.452), (0.9, 0.447)], [(1.2, 0.45), (1.88, 0.453)], [(0.3, 0.24), (0.62, 0.236)], [(1.0, 0.39), (1.4, 0.386)], [(0.4, 0.53), (0.75, 0.526)], [(1.2, 0.67), (1.6, 0.668)])):
        s.pencil(E_, f"joint-{j}", "frame", pts, 2.7)
    cloud(s, E_, "lettuce-a", [(0.18, 0.755, .004), (0.5, 0.755, .03), (0.5, 0.82, .03), (0.36, 0.848, .025), (0.2, 0.83, .03)], 3)
    cloud(s, E_, "lettuce-b", [(0.57, 0.755, .004), (0.87, 0.755, .03), (0.87, 0.83, .03), (0.72, 0.855, .025), (0.58, 0.83, .03)], 3.1)
    cloud(s, E_, "kale-2", [(0.95, 0.76, .01), (1.25, 0.76, .035), (1.285, 0.92, .04), (1.2, 1.045, .04), (1.02, 1.04, .04), (0.93, 0.92, .035)], 3.2)
    s.wash(E_, "stake", "plants", [(1.318, 0.76, K), (1.322, 1.138, K), (1.34, 1.138, K), (1.338, 0.76, K)], BP, .8, 3.25, role="texture", curve=False)
    cloud(s, E_, "kale-1", [(1.1, 0.76, .01), (1.42, 0.76, .04), (1.435, 0.92, .04), (1.38, 1.04, .04), (1.27, 1.102, .04), (1.12, 1.07, .04), (1.07, 0.94, .035)], 3.3)
    cloud(s, E_, "chives", [(1.66, 0.76, .004), (1.88, 0.76, .02), (1.885, 0.9, .025), (1.78, 0.985, .025), (1.67, 0.93, .02)], 3.4)
    for j, (a, b) in enumerate(((1.7, 1.69), (1.76, 1.78), (1.83, 1.86))):
        s.pencil(E_, f"blade-{j}", "plants", [(a, 0.8), ((a + b) / 2 + 0.004, 0.88), (b, 0.97)], 3.5)
    dabs(s, E_, "sun", YP, .9, 3.6, [(0.3, 0.82, 0.035, 0.5), (1.18, 1.03, 0.045, 0.7)])
    dabs(s, E_, "deep", SG, .6, 3.7, [(1.36, 0.86, 0.07, 1.1), (1.22, 0.84, 0.05, 1.0), (0.8, 0.79, 0.04, 0.5), (0.44, 0.785, 0.035, 0.5), (1.84, 0.82, 0.035, 1.2)])
    dabs(s, E_, "cool", UP, .7, 3.8, [(1.3, 0.98, 0.05, 0.9), (1.08, 0.95, 0.035, 1.0)])
    cap = [(-0.02, 0.75, K), (-0.021, 0.79, K), (1.0, 0.794), (2.021, 0.79, K), (2.02, 0.75, K), (1.0, 0.748)]
    for i in range(2): s.glaze(E_, f"cap-paper{i}", "frame", cap, "paper", .95, 4.9 + 0.01 * i, curve=False)
    s.wash(E_, "cap", "frame", cap, NP, .85, 5, curve=False)
    s.glaze(E_, "cap-polished", "frame", [(0.7, 0.756), (1.3, 0.757), (1.28, 0.785), (0.72, 0.784)], BP, .85, 5.1)
    cloud(s, E_, "nasturtium", [(1.87, 0.79, .008), (2.0, 0.782, .025), (2.005, 0.835, .025), (1.93, 0.86, .022), (1.86, 0.83, .02)], 6)
    dots(s, E_, "chive-bloom", AP, .9, [(1.71, 0.975), (1.8, 0.99), (1.86, 0.93)], 0.02)
    dots(s, E_, "cress-bloom", YO, .75, [(1.92, 0.835), (1.99, 0.815)], 0.02)

    s.ground(F_, "ground", ROOT, [(-0.7, 0.0), (-0.2, 0.01), (0.3, 0.006), (0.72, 0.0), (0.76, -0.016), (0.2, -0.03), (-0.4, -0.026), (-0.68, -0.014)])
    s.wash(F_, "wall", "frame", [(-0.41, 0.0, K), (-0.412, 0.4), (-0.41, 0.75, K), (0.0, 0.753), (0.41, 0.75, K), (0.412, 0.4), (0.41, 0.0, K), (0.0, -0.002)], NP, .85, 2, curve=False)
    s.glaze(F_, "wall-warm", "frame", [(-0.4, 0.312, K), (-0.1, 0.308), (0.1, 0.32), (0.16, 0.37), (0.0, 0.44), (-0.2, 0.446), (-0.4, 0.44, K)], BP, .85, 2.1)
    end_shade = [(0.08, 0.13), (0.25, 0.12), (0.395, 0.12, K), (0.395, 0.68, K), (0.35, 0.46), (0.28, 0.28), (0.18, 0.18)]
    s.glaze(F_, "wall-shade", "frame", end_shade, NT, .65, 2.2)
    touch(s, F_, "splash", "frame", [(-0.4, 0.012, .001), (0.4, 0.012, .001), (0.4, 0.1, .02), (0.15, 0.07, .02), (-0.12, 0.1, .02), (-0.4, 0.07, .001)], NT, .65, 2.3)
    s.glaze(F_, "cap-cool", "frame", [(-0.4, 0.748, K), (0.4, 0.748, K), (0.4, 0.722), (0.0, 0.728), (-0.4, 0.724)], SB, .75, 2.3)
    for j, (a, b, lean) in enumerate(((-0.5, -0.41, 0.003), (0.41, 0.5, -0.003))):
        s.wash(F_, f"post-{j}", "frame", upright(a, b, 0.0, 0.75, lean), NP, .85, 2.5, curve=False)
        s.glaze(F_, f"post-shade-{j}", "frame", [(b - 0.04, 0.1), (b - 0.012, 0.1, K), (b - 0.012, 0.72, K), (b - 0.03, 0.4)], NT, .65, 2.6)
    s.wash(F_, "plank-fresh", "frame", [(-0.532, 0.6, K), (-0.533, 0.75, K), (-0.5, 0.75, K), (-0.5, 0.6, K)], YP, .9, 2.4, role="texture", curve=False)
    for j, pts in enumerate(([(-0.39, 0.152), (-0.1, 0.148), (0.2, 0.153)], [(-0.2, 0.3), (0.1, 0.303), (0.39, 0.298)], [(-0.39, 0.452), (0.05, 0.447)], [(-0.1, 0.6), (0.39, 0.603)], [(-0.3, 0.22), (-0.1, 0.216)], [(0.05, 0.52), (0.25, 0.516)])):
        s.pencil(F_, f"joint-{j}", "frame", pts, 2.7)
    cloud(s, F_, "kale-2", [(-0.36, 0.76, .01), (-0.05, 0.76, .035), (-0.025, 0.92, .035), (-0.1, 1.045, .04), (-0.28, 1.04, .04), (-0.375, 0.92, .035)], 3.2)
    s.wash(F_, "stake", "plants", [(0.23, 0.76, K), (0.234, 1.138, K), (0.252, 1.138, K), (0.25, 0.76, K)], BP, .8, 3.25, role="texture", curve=False)
    cloud(s, F_, "kale-1", [(0.0, 0.76, .01), (0.34, 0.76, .035), (0.36, 0.92, .035), (0.3, 1.05, .04), (0.18, 1.102, .04), (0.03, 1.06, .04), (-0.01, 0.92, .03)], 3.3)
    cloud(s, F_, "chives", [(-0.02, 0.76, .004), (0.27, 0.76, .02), (0.275, 0.9, .025), (0.16, 0.985, .025), (0.0, 0.93, .02)], 3.4)
    for j, (a, b) in enumerate(((0.04, 0.02), (0.12, 0.14), (0.21, 0.24))):
        s.pencil(F_, f"blade-{j}", "plants", [(a, 0.8), ((a + b) / 2 + 0.004, 0.88), (b, 0.97)], 3.5)
    cloud(s, F_, "thyme", [(-0.36, 0.755, .004), (-0.18, 0.755, .02), (-0.18, 0.79, .02), (-0.27, 0.81, .02), (-0.36, 0.79, .02)], 3.45)
    dabs(s, F_, "sun", YP, .9, 3.6, [(-0.28, 1.0, 0.045, 0.7)])
    dabs(s, F_, "deep", SG, .6, 3.7, [(0.3, 0.86, 0.06, 1.3), (-0.08, 0.86, 0.05, 1.1), (0.22, 0.82, 0.035, 1.2)])
    dabs(s, F_, "cool", UP, .7, 3.8, [(0.24, 1.0, 0.05, 0.9), (-0.14, 0.97, 0.035, 1.0)])
    capf = [(-0.52, 0.75, K), (-0.521, 0.79, K), (0.0, 0.794), (0.521, 0.79, K), (0.52, 0.75, K), (0.0, 0.748)]
    for i in range(2): s.glaze(F_, f"cap-paper{i}", "frame", capf, "paper", .95, 4.9 + 0.01 * i, curve=False)
    s.wash(F_, "cap", "frame", capf, NP, .85, 5, curve=False)
    s.glaze(F_, "cap-shade", "frame", [(0.1, 0.756), (0.5, 0.756, K), (0.5, 0.782, K), (0.3, 0.772)], NT, .65, 5.1)
    cloud(s, F_, "nasturtium", [(-0.27, 0.79, .008), (0.14, 0.785, .022), (0.15, 0.835, .02), (0.0, 0.862, .02), (-0.16, 0.85, .02), (-0.27, 0.83, .02)], 6)
    touch(s, F_, "nasturtium-deep", "plants", [(-0.05, 0.792, .006), (0.13, 0.79, .012), (0.12, 0.82, -.004), (0.02, 0.81, -.004)], SG, .6, 6.1)
    dots(s, F_, "chive-bloom", AP, .9, [(0.03, 0.975), (0.15, 0.99), (0.24, 0.93)], 0.02)
    dots(s, F_, "cress-bloom", YO, .75, [(-0.18, 0.835), (-0.04, 0.845), (0.08, 0.82)], 0.02)

    s.ground(P_, "ground", ROOT, [(1.0, -0.6), (1.8, -0.62), (2.1, -0.5), (2.1, 0.1), (2.2, -0.2), (2.22, -0.64), (1.9, -0.78), (1.2, -0.76)])
    pool = [(0.14, -0.3, K), (0.14, 0.36, K), (1.7, 0.36, K), (1.2, 0.315), (0.6, 0.3), (0.24, 0.25), (0.2, -0.05)]
    s.wash(P_, "soil", "soil", [(0.12, -0.38, K), (0.12, 0.38, K), (1.88, 0.38, K), (1.88, -0.38, K)], BP, .85, 1, role="texture", curve=False, hatch="granulation")
    s.glaze(P_, "soil-pool", "soil", pool, SE, .5, 1.1)
    s.wash(P_, "bow", "frame", [(0.45, -0.515), (1.5, -0.515), (1.3, -0.527), (0.95, -0.533), (0.6, -0.527)], YP, .9, 2.9, role="texture")
    s.wash(P_, "cap", "frame", [(-0.02, -0.52, K), (-0.022, 0.0), (-0.02, 0.52, K), (1.0, 0.523), (2.02, 0.52, K), (2.022, 0.0), (2.02, -0.52, K), (1.0, -0.522)], NP, .85, 3, curve=False, holes=[[(0.13, -0.37, K), (0.13, 0.37, K), (1.87, 0.37, K), (1.87, -0.37, K)]])
    cap_shade = [(1.4, -0.505), (2.005, -0.505, K), (2.005, 0.2), (1.96, 0.0), (1.93, -0.42), (1.7, -0.44)]
    polished = [(0.7, -0.495, K), (1.3, -0.495, K), (1.26, -0.4), (1.0, -0.39), (0.74, -0.41)]
    s.glaze(P_, "cap-shade", "frame", cap_shade, NT, .65, 3.1)
    s.glaze(P_, "cap-polished", "frame", polished, BP, .85, 3.1)
    s.glaze(P_, "mitre-open", "frame", [(1.865, -0.375), (2.015, -0.525), (2.022, -0.5), (1.885, -0.365)], SE, .5, 3.2)
    for j, (a, b) in enumerate((((-0.02, 0.52), (0.13, 0.37)), ((2.02, 0.52), (1.87, 0.37)), ((-0.02, -0.52), (0.13, -0.37)))):
        s.pencil(P_, f"mitre-{j}", "frame", [a, b], 3.3)
    s.pencil(P_, "cap-check-0", "frame", [(0.3, 0.44), (0.7, 0.446), (1.0, 0.44)], 3.3)
    s.pencil(P_, "cap-check-1", "frame", [(1.94, -0.1), (1.946, 0.2)], 3.3)
    s.pencil(P_, "cap-check-2", "frame", [(0.05, -0.3), (0.056, 0.05)], 3.3)
    cloud(s, P_, "lettuce-a", [(0.2, -0.3, .03), (0.4, -0.335, .03), (0.465, -0.2, .03), (0.43, -0.12, .03), (0.465, 0.02, .03), (0.38, 0.11, .03), (0.22, 0.08, .03), (0.2, -0.1, .025)], 4)
    s.wash(P_, "stump", "plants", ring(0.33, 0.24, [0.022, 0.018, 0.024, 0.02, 0.022]), BS, .65, 4, role="texture")
    cloud(s, P_, "lettuce-b", [(0.6, -0.3, .03), (0.8, -0.325, .03), (0.85, -0.18, .03), (0.82, -0.1, .03), (0.85, 0.02, .03), (0.82, 0.1, .03), (0.85, 0.24, .03), (0.74, 0.325, .03), (0.6, 0.28, .03), (0.585, 0.1, .025), (0.6, 0.0, .025), (0.585, -0.12, .025)], 4.1)
    cloud(s, P_, "kale-2", [(0.95, -0.3, .04), (1.12, -0.34, .04), (1.25, -0.26, .04), (1.245, -0.08, .04), (1.1, -0.04, .04), (0.955, -0.12, .04)], 4.2)
    cloud(s, P_, "kale-1", [(1.12, 0.08, .04), (1.3, 0.02, .04), (1.435, 0.1, .04), (1.43, 0.26, .04), (1.28, 0.325, .03), (1.1, 0.25, .04)], 4.3)
    s.wash(P_, "stake", "plants", ring(1.33, 0.24, [0.018, 0.016, 0.02, 0.017, 0.018]), BP, .8, 4.35, role="texture")
    cloud(s, P_, "chives", [(1.66, 0.14, .02), (1.76, 0.08, .02), (1.83, -0.01, .02), (1.885, 0.06, .02), (1.8, 0.25, .02), (1.68, 0.265, .02)], 4.4)
    cloud(s, P_, "thyme", [(1.71, -0.33, .025), (1.86, -0.325, .025), (1.87, -0.2, .025), (1.74, -0.18, .025)], 4.5)
    cloud(s, P_, "nasturtium", [(1.87, -0.24, .02), (2.0, -0.24, .022), (2.008, -0.02, .022), (1.99, 0.13, .02), (1.9, 0.12, .02), (1.87, -0.06, .02)], 6)
    dabs(s, P_, "heart", YP, .9, 6.5, [(0.33, -0.22, 0.04, 1.0), (0.34, 0.0, 0.04, 1.0), (0.72, -0.21, 0.04, 1.0), (0.72, 0.01, 0.035, 1.0), (0.72, 0.22, 0.04, 1.0)])
    dabs(s, P_, "deep", SG, .6, 6.6, [(1.18, -0.26, 0.06, 0.9), (1.36, 0.1, 0.06, 0.9), (0.42, -0.29, 0.035, 0.8), (0.8, -0.28, 0.035, 0.8), (0.8, 0.14, 0.03, 0.8), (1.83, -0.29, 0.03, 0.8), (1.97, -0.16, 0.03, 1.4)])
    dabs(s, P_, "cool", UP, .7, 6.7, [(1.22, 0.2, 0.05, 1.0), (1.04, -0.14, 0.04, 1.0)])
    dots(s, P_, "chive-bloom", AP, .9, [(1.71, 0.2), (1.79, 0.12), (1.85, 0.04)], 0.02)
    dots(s, P_, "cress-bloom", YO, .75, [(1.94, -0.14), (1.97, 0.04), (1.91, 0.08)], 0.02)

    box3(p, (0.03, 0.02), 0.75, (0.008, 0.09), (0.011, 0.028), cap=(0.04, 0.15), fresh=(0.6, 0.722, 0.006))
    for j, (x, z) in enumerate(((0.047, -0.453), (0.047, 0.453), (1.953, -0.453), (1.953, 0.453))):
        p.add(slab(f"post-{j}", "frame", LW, NP, (0.096, 0.75, 0.096), (x, 0.375, z), tone=.82, round=0.012, q=turn("v", (1.2, -1.0, -0.8, 1.1)[j])))
    earth3(p, 0.73, pool)
    p.add(cut("wall-shade", "frame", LW, NT, [(x, y) for x, y in rounded(wall_shade)], "xy", -0.575, -0.563, role="texture", tone=.6, transform=move(q=turn("v", -1.9))),
          cut("plank-fresh-touch", "frame", LF, YO, [(x, y) for x, y in rounded(fresh_touch)], "xy", -0.582, -0.57, role="texture", tone=.55, transform=move(q=turn("v", -1.9))),
          cut("end-shade", "frame", LW, NT, [(y, z) for z, y in rounded(end_shade)], "yz", 2.0, 2.012, role="texture", tone=.6),
          cut("cap-shade", "frame", LW, NT, [(z, x) for x, z in rounded(cap_shade)], "zx", 0.79, 0.796, role="texture", tone=.5),
          cut("cap-polished", "frame", LW, BP, [(z, x) for x, z in rounded(polished)], "zx", 0.79, 0.795, role="texture", tone=.7),
          stroke("stake", "plants", LG, BP, (1.33, 0.74, 0.24), (1.33, 1.132, 0.24), 0.01, 0.009, tone=.6),
          stroke("stump", "plants", LG, BS, (0.33, 0.73, 0.24), (0.33, 0.755, 0.24), 0.02, 0.018, role="texture", tone=.5),
          stroke("joint-0", "frame", LW, "graphite", (0.5, 0.3, -0.532), (1.3, 0.3, -0.534), 0.004, 0.003, role="detail", tone=.35),
          stroke("joint-1", "frame", LW, "graphite", (0.2, 0.45, -0.522), (0.8, 0.45, -0.533), 0.004, 0.003, role="detail", tone=.35),
          stroke("joint-2", "frame", LW, "graphite", (2.002, 0.3, -0.2), (2.002, 0.3, 0.38), 0.004, 0.003, role="detail", tone=.35))
    plants3(p, {"lettuce-a1": ((0.33, 0.78, -0.21), (0.13, 0.068, 0.12), [(15, 8, .64, .36), (85, 12, .62, .38), (160, 6, .65, .35), (230, 10, .62, .38), (300, 8, .64, .36), (120, 62, .42, .44)]), "lettuce-a2": ((0.335, 0.78, 0.0), (0.13, 0.066, 0.11), [(40, 10, .63, .37), (115, 6, .65, .35), (185, 12, .62, .38), (255, 8, .64, .36), (330, 10, .63, .37), (250, 60, .44, .42)]), "lettuce-b1": ((0.72, 0.78, -0.21), (0.13, 0.075, 0.115), [(0, 8, .65, .35), (70, 10, .63, .37), (140, 8, .64, .36), (215, 12, .62, .38), (285, 6, .65, .35), (20, 64, .42, .44)]), "lettuce-b2": ((0.725, 0.78, 0.0), (0.12, 0.068, 0.11), [(30, 12, .62, .38), (100, 8, .64, .36), (175, 10, .63, .37), (245, 6, .65, .35), (320, 10, .63, .37), (160, 58, .44, .42)]), "lettuce-b3": ((0.72, 0.785, 0.215), (0.13, 0.07, 0.11), [(55, 8, .64, .36), (125, 10, .63, .37), (200, 6, .65, .35), (270, 12, .62, .38), (345, 8, .64, .36), (310, 62, .42, .44)]),
                "kale-2": ((1.105, 0.92, -0.19), (0.18, 0.165, 0.175), [(20, 40, .6, .42), (140, 48, .58, .42), (260, 36, .62, .4), (70, -5, .65, .36), (190, 2, .64, .37), (310, -8, .65, .36), (110, -45, .58, .42), (240, -50, .56, .42), (350, 70, .42, .44)]), "kale-1": ((1.27, 0.95, 0.175), (0.195, 0.192, 0.185), [(50, 44, .6, .42), (170, 38, .62, .4), (290, 50, .58, .42), (0, 0, .65, .36), (120, -6, .64, .37), (235, 4, .65, .36), (60, -48, .58, .42), (200, -44, .58, .42), (120, 72, .42, .44)]), "chives-1": ((1.72, 0.87, 0.19), (0.065, 0.14, 0.065), [(30, 62, .6, .38), (150, 55, .62, .36), (270, 66, .58, .4), (90, 10, .6, .4), (210, 0, .62, .38), (330, 14, .6, .4)]), "chives-2": ((1.83, 0.86, 0.04), (0.06, 0.12, 0.06), [(80, 60, .6, .38), (200, 66, .58, .4), (320, 54, .62, .36), (20, 6, .6, .4), (140, 12, .6, .4), (260, 0, .62, .38)]),
                "thyme": ((1.79, 0.765, -0.26), (0.1, 0.045, 0.085), [(25, 10, .64, .34), (95, 14, .62, .36), (165, 8, .65, .33), (240, 12, .62, .36), (310, 10, .64, .34), (60, 60, .44, .4), (220, 56, .46, .4)]), "nasturtium": ((1.94, 0.82, -0.055), (0.09, 0.045, 0.2), [(90, 8, .68, .3), (50, 12, .64, .32), (130, 8, .65, .32), (10, 10, .6, .38), (170, 12, .6, .38), (270, 8, .68, .3), (230, 12, .64, .32), (310, 8, .65, .32), (100, 58, .44, .4), (260, 60, .44, .4)])},
            [((1.4, 0.9, 0.07), (0.09, 0.1, 0.1)), ((1.21, 0.88, -0.29), (0.09, 0.09, 0.09)), ((0.8, 0.775, -0.27), (0.06, 0.04, 0.06)), ((0.4, 0.775, -0.27), (0.06, 0.04, 0.06)), ((0.8, 0.775, 0.16), (0.055, 0.04, 0.055)), ((1.99, 0.8, -0.16), (0.04, 0.03, 0.07))],
            cool=[((1.44, 0.87, 0.22), (0.05, 0.06, 0.07))], sun=[((0.67, 0.85, 0.24), (0.06, 0.012, 0.06))],
            spots=[("chives-1", (0.2, 0.9, -0.3), AP), ("chives-1", (-0.5, 0.7, 0.2), AP), ("chives-2", (0.3, 0.9, 0.2), AP), ("nasturtium", (0.3, 0.8, 0.5), YO), ("nasturtium", (-0.2, 0.9, -0.4), YO), ("nasturtium", (0.4, 0.7, -0.1), YO)], bead=0.02, mesh=(20, 11))


def s100(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-0.22, 0.0), (0.7, 0.016), (1.6, 0.01), (2.34, 0.0), (2.4, -0.03), (1.2, -0.05), (0.1, -0.044), (-0.2, -0.026)])
    s.wash(E_, "wall", "frame", [(0.0, 0.0, K), (0.004, 0.35), (0.0, 0.75, K), (2.0, 0.75, K), (1.996, 0.35), (2.0, 0.0, K), (1.0, -0.004)], NP, .85, 2, curve=False)
    wall_shade = [(1.25, 0.15), (1.6, 0.14), (1.975, 0.14, K), (1.975, 0.58, K), (1.9, 0.38), (1.72, 0.24)]
    s.glaze(E_, "wall-shade", "frame", wall_shade, NT, .65, 2.2)
    touch(s, E_, "splash", "frame", [(0.02, 0.015, .001), (1.98, 0.015, .001), (1.98, 0.11, .025), (1.4, 0.09, .025), (0.8, 0.12, .025), (0.02, 0.09, .001)], NT, .65, 2.3)
    s.glaze(E_, "wall-warm", "frame", [(0.11, 0.165, K), (0.7, 0.16), (1.1, 0.2), (0.8, 0.29), (0.11, 0.295, K)], BP, .85, 2.1)
    fresh = [(0.09, 0.6, K), (0.09, 0.75, K), (1.91, 0.75, K), (1.91, 0.6, K), (1.0, 0.595)]
    s.wash(E_, "plank-fresh", "frame", fresh, YP, .9, 2.05, curve=False)
    s.glaze(E_, "plank-fresh-touch", "frame", [(1.2, 0.615), (1.88, 0.615, K), (1.88, 0.7, K), (1.55, 0.67)], YO, .7, 2.15)
    s.pencil(E_, "post-0", "frame", [(0.09, 0.02), (0.094, 0.4), (0.09, 0.74)], 2.7)
    s.pencil(E_, "post-1", "frame", [(1.91, 0.02), (1.906, 0.4), (1.91, 0.74)], 2.7)
    s.pencil(E_, "joint-0", "frame", [(0.12, 0.3), (0.9, 0.296), (1.4, 0.304)], 2.7)
    s.pencil(E_, "joint-1", "frame", [(0.7, 0.45), (1.3, 0.446), (1.88, 0.452)], 2.7)
    cloud(s, E_, "lettuce", [(0.18, 0.755, .004), (0.87, 0.755, .03), (0.88, 0.83, .035), (0.7, 0.85, .03), (0.52, 0.82, .03), (0.36, 0.845, .03), (0.19, 0.82, .03)], 3)
    cloud(s, E_, "kale", [(0.95, 0.76, .01), (1.42, 0.76, .045), (1.43, 0.94, .045), (1.36, 1.06, .045), (1.24, 1.097, .045), (1.1, 1.0, .04), (0.94, 0.96, .04)], 3.3)
    cloud(s, E_, "chives", [(1.66, 0.76, .004), (1.88, 0.76, .025), (1.885, 0.9, .03), (1.78, 0.98, .03), (1.67, 0.92, .025)], 3.4)
    dabs(s, E_, "deep", SG, .6, 3.7, [(1.34, 0.87, 0.08, 1.2), (0.78, 0.79, 0.05, 0.5)])
    dabs(s, E_, "cool", UP, .7, 3.8, [(1.22, 0.99, 0.055, 0.9)])
    cap = [(-0.02, 0.746, K), (-0.022, 0.79, K), (1.0, 0.796), (2.022, 0.79, K), (2.02, 0.746, K), (1.0, 0.744)]
    for i in range(2): s.glaze(E_, f"cap-paper{i}", "frame", cap, "paper", .95, 4.9 + 0.01 * i, curve=False)
    s.wash(E_, "cap", "frame", cap, NP, .85, 5, curve=False)
    s.glaze(E_, "cap-polished", "frame", [(0.7, 0.752), (1.3, 0.753), (1.28, 0.786), (0.72, 0.785)], BP, .85, 5.1)
    s.glaze(E_, "cap-cool", "frame", [(0.1, 0.744, K), (1.9, 0.744, K), (1.9, 0.71), (1.0, 0.716), (0.1, 0.712)], SB, .75, 2.3)
    cloud(s, E_, "nasturtium", [(1.86, 0.79, .008), (2.0, 0.785, .025), (2.0, 0.835, .03), (1.87, 0.83, .025)], 6)
    dots(s, E_, "chive-bloom", AP, .9, [(1.76, 0.97)], 0.028)
    dots(s, E_, "cress-bloom", YO, .75, [(1.95, 0.83)], 0.028)

    s.ground(F_, "ground", ROOT, [(-0.72, 0.0), (-0.1, 0.016), (0.4, 0.01), (0.76, 0.0), (0.82, -0.03), (0.2, -0.05), (-0.4, -0.044), (-0.7, -0.026)])
    s.wash(F_, "wall", "frame", [(-0.5, 0.0, K), (-0.496, 0.35), (-0.5, 0.75, K), (0.5, 0.75, K), (0.496, 0.35), (0.5, 0.0, K), (0.0, -0.004)], NP, .85, 2, curve=False)
    end_shade = [(0.1, 0.15), (0.3, 0.14), (0.475, 0.14, K), (0.475, 0.68, K), (0.42, 0.44), (0.3, 0.26)]
    s.glaze(F_, "wall-shade", "frame", end_shade, NT, .65, 2.2)
    touch(s, F_, "splash", "frame", [(-0.48, 0.015, .001), (0.48, 0.015, .001), (0.48, 0.11, .025), (0.0, 0.09, .025), (-0.48, 0.1, .001)], NT, .65, 2.3)
    s.pencil(F_, "post-0", "frame", [(-0.41, 0.02), (-0.406, 0.4), (-0.41, 0.74)], 2.7)
    s.pencil(F_, "post-1", "frame", [(0.41, 0.02), (0.406, 0.4), (0.41, 0.74)], 2.7)
    s.pencil(F_, "joint-0", "frame", [(-0.38, 0.3), (0.0, 0.296), (0.2, 0.304)], 2.7)
    s.pencil(F_, "joint-1", "frame", [(-0.1, 0.52), (0.38, 0.516)], 2.7)
    cloud(s, F_, "kale", [(-0.36, 0.76, .01), (0.34, 0.76, .04), (0.355, 0.94, .04), (0.28, 1.06, .045), (0.14, 1.097, .045), (-0.04, 0.98, .04), (-0.2, 1.02, .04), (-0.365, 0.92, .04)], 3.3)
    cloud(s, F_, "chives", [(-0.02, 0.76, .004), (0.27, 0.76, .025), (0.27, 0.9, .03), (0.14, 0.975, .03), (0.0, 0.92, .025)], 3.4)
    dabs(s, F_, "deep", SG, .6, 3.7, [(0.29, 0.86, 0.065, 1.3), (-0.1, 0.86, 0.05, 1.1)])
    dabs(s, F_, "cool", UP, .7, 3.8, [(0.2, 1.0, 0.055, 0.9)])
    capf = [(-0.52, 0.746, K), (-0.522, 0.79, K), (0.0, 0.796), (0.522, 0.79, K), (0.52, 0.746, K), (0.0, 0.744)]
    for i in range(2): s.glaze(F_, f"cap-paper{i}", "frame", capf, "paper", .95, 4.9 + 0.01 * i, curve=False)
    s.wash(F_, "cap", "frame", capf, NP, .85, 5, curve=False)
    s.glaze(F_, "cap-cool", "frame", [(-0.48, 0.744, K), (0.48, 0.744, K), (0.48, 0.71), (0.0, 0.716), (-0.48, 0.712)], SB, .75, 2.3)
    cloud(s, F_, "nasturtium", [(-0.26, 0.79, .008), (0.14, 0.785, .025), (0.14, 0.835, .03), (-0.06, 0.845, .03), (-0.26, 0.83, .025)], 6)
    dots(s, F_, "chive-bloom", AP, .9, [(0.12, 0.965)], 0.028)
    dots(s, F_, "cress-bloom", YO, .75, [(-0.14, 0.835), (0.06, 0.825)], 0.028)

    s.ground(P_, "ground", ROOT, [(1.0, -0.62), (1.8, -0.64), (2.12, -0.5), (2.12, 0.1), (2.26, -0.2), (2.28, -0.66), (1.9, -0.82), (1.2, -0.8)])
    pool = [(0.15, -0.28, K), (0.15, 0.35, K), (1.6, 0.35, K), (0.9, 0.3), (0.26, 0.24), (0.22, -0.05)]
    s.wash(P_, "soil", "soil", [(0.12, -0.38, K), (0.12, 0.38, K), (1.88, 0.38, K), (1.88, -0.38, K)], BP, .85, 1, role="texture", curve=False, hatch="granulation")
    s.glaze(P_, "soil-pool", "soil", pool, SE, .5, 1.1)
    s.wash(P_, "cap", "frame", [(-0.02, -0.52, K), (-0.024, 0.0), (-0.02, 0.52, K), (1.0, 0.525), (2.02, 0.52, K), (2.024, 0.0), (2.02, -0.52, K), (1.0, -0.526)], NP, .85, 3, curve=False, holes=[[(0.13, -0.37, K), (0.13, 0.37, K), (1.87, 0.37, K), (1.87, -0.37, K)]])
    cap_shade = [(1.4, -0.5), (2.0, -0.5, K), (2.0, 0.2), (1.95, 0.0), (1.92, -0.41), (1.7, -0.43)]
    polished = [(0.7, -0.49, K), (1.3, -0.49, K), (1.26, -0.4), (1.0, -0.39), (0.74, -0.41)]
    s.glaze(P_, "cap-shade", "frame", cap_shade, NT, .65, 3.1)
    s.glaze(P_, "cap-polished", "frame", polished, BP, .85, 3.1)
    s.glaze(P_, "mitre-open", "frame", [(1.86, -0.375), (2.012, -0.528), (2.024, -0.495), (1.89, -0.36)], SE, .5, 3.2)
    s.pencil(P_, "mitre", "frame", [(-0.02, 0.52), (0.13, 0.37)], 3.3)
    cloud(s, P_, "lettuce-a", [(0.2, -0.3, .035), (0.42, -0.33, .035), (0.46, -0.1, .035), (0.4, 0.1, .035), (0.21, 0.07, .035), (0.2, -0.1, .03)], 4)
    cloud(s, P_, "lettuce-b", [(0.6, -0.3, .035), (0.82, -0.32, .035), (0.845, -0.1, .035), (0.845, 0.14, .035), (0.75, 0.32, .035), (0.6, 0.27, .035), (0.59, 0.0, .03)], 4.1)
    cloud(s, P_, "kale", [(0.95, -0.3, .04), (1.14, -0.335, .04), (1.25, -0.2, .04), (1.3, 0.0, .04), (1.43, 0.1, .04), (1.42, 0.27, .04), (1.26, 0.32, .035), (1.1, 0.24, .04), (1.08, 0.02, .035), (0.955, -0.1, .04)], 4.2)
    cloud(s, P_, "herbs", [(1.7, -0.32, .03), (1.86, -0.32, .03), (1.865, -0.1, .025), (1.86, 0.1, .025), (1.78, 0.25, .025), (1.67, 0.22, .025), (1.72, 0.0, .02), (1.7, -0.16, .025)], 4.4)
    cloud(s, P_, "nasturtium", [(1.88, -0.24, .022), (2.0, -0.24, .025), (2.005, 0.12, .022), (1.9, 0.12, .022)], 6)
    dabs(s, P_, "heart", YP, .9, 6.5, [(0.33, -0.12, 0.05, 1.6), (0.72, 0.0, 0.05, 2.2)])
    dabs(s, P_, "deep", SG, .6, 6.6, [(1.18, -0.25, 0.07, 0.9), (1.36, 0.1, 0.06, 0.9), (0.8, -0.26, 0.04, 0.8), (1.82, -0.27, 0.035, 0.8)])
    dabs(s, P_, "cool", UP, .7, 6.7, [(1.22, 0.2, 0.055, 1.0)])
    dots(s, P_, "chive-bloom", AP, .9, [(1.75, 0.16)], 0.028)
    dots(s, P_, "cress-bloom", YO, .75, [(1.95, -0.12), (1.94, 0.06)], 0.028)

    box3(p, (0.03, 0.02), 0.75, (0.012, 0.11), (0.014, 0.036), cap=(0.04, 0.15), fresh=(0.6, 0.714, 0.008))
    for j, (x, z) in enumerate(((0.047, -0.453), (0.047, 0.453), (1.953, -0.453), (1.953, 0.453))):
        p.add(slab(f"post-{j}", "frame", LW, NP, (0.098, 0.75, 0.098), (x, 0.375, z), tone=.82, round=0.016))
    earth3(p, 0.73, pool)
    p.add(cut("wall-shade", "frame", LW, NT, [(x, y) for x, y in rounded(wall_shade)], "xy", -0.58, -0.563, role="texture", tone=.6, transform=move(q=turn("v", -1.9))),
          cut("end-shade", "frame", LW, NT, [(y, z) for z, y in rounded(end_shade)], "yz", 2.0, 2.016, role="texture", tone=.6),
          cut("cap-shade", "frame", LW, NT, [(z, x) for x, z in rounded(cap_shade)], "zx", 0.79, 0.8, role="texture", tone=.5),
          cut("cap-polished", "frame", LW, BP, [(z, x) for x, z in rounded(polished)], "zx", 0.79, 0.798, role="texture", tone=.7),
          stroke("joint", "frame", LW, "graphite", (0.4, 0.3, -0.534), (1.4, 0.3, -0.532), 0.006, 0.005, role="detail", tone=.35))
    plants3(p, {"lettuce-a": ((0.33, 0.78, -0.11), (0.135, 0.068, 0.22), [(90, 8, .66, .34), (35, 10, .62, .38), (145, 10, .62, .38), (270, 8, .66, .34), (215, 10, .62, .38), (325, 10, .62, .38), (90, 55, .5, .36), (270, 55, .5, .36)]), "lettuce-b": ((0.72, 0.78, 0.0), (0.13, 0.072, 0.33), [(90, 8, .68, .3), (270, 8, .68, .3), (30, 10, .62, .36), (150, 10, .62, .36), (210, 10, .62, .36), (330, 10, .62, .36), (0, 14, .6, .38), (180, 14, .6, .38), (90, 50, .52, .32), (270, 50, .52, .32), (40, 62, .42, .42)]), "kale-2": ((1.105, 0.9, -0.19), (0.18, 0.145, 0.175), [(30, 42, .6, .44), (160, 40, .6, .44), (280, 46, .58, .44), (90, -4, .64, .4), (220, 2, .64, .4), (340, -6, .64, .4), (150, -50, .56, .44)]), "kale-1": ((1.27, 0.95, 0.175), (0.195, 0.192, 0.185), [(70, 44, .6, .44), (200, 38, .6, .44), (320, 48, .58, .44), (10, 0, .64, .4), (130, -6, .64, .4), (255, 4, .64, .4), (40, -50, .56, .44)]),
                "chives": ((1.77, 0.87, 0.13), (0.1, 0.135, 0.13), [(40, 60, .6, .4), (160, 56, .6, .4), (280, 64, .58, .42), (100, 6, .62, .4), (220, 0, .62, .4), (340, 10, .62, .4)]), "thyme": ((1.79, 0.765, -0.24), (0.1, 0.05, 0.1), [(30, 10, .64, .38), (120, 12, .62, .4), (210, 8, .64, .38), (300, 12, .62, .4), (160, 58, .44, .44)]), "nasturtium": ((1.94, 0.82, -0.06), (0.09, 0.045, 0.2), [(90, 8, .67, .32), (40, 12, .62, .38), (140, 10, .62, .38), (270, 8, .67, .32), (220, 12, .62, .38), (320, 10, .62, .38), (90, 56, .46, .4)])},
            [((1.4, 0.9, 0.07), (0.1, 0.11, 0.11)), ((1.21, 0.88, -0.29), (0.09, 0.09, 0.09)), ((0.8, 0.775, -0.24), (0.07, 0.045, 0.1))],
            cool=[((1.44, 0.87, 0.22), (0.055, 0.065, 0.075))],
            spots=[("chives", (0.2, 0.9, -0.3), AP), ("nasturtium", (0.3, 0.8, 0.5), YO), ("nasturtium", (0.2, 0.9, -0.4), YO)], bead=0.028, mesh=(18, 10))


def s200(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-0.26, 0.0), (0.8, 0.03), (1.8, 0.02), (2.4, 0.0), (2.5, -0.06), (1.2, -0.1), (0.0, -0.09), (-0.22, -0.05)])
    s.wash(E_, "box", "frame", [(0.0, 0.0, K), (0.008, 0.4), (-0.02, 0.76, K), (-0.02, 0.8, K), (1.0, 0.808), (2.02, 0.8, K), (2.02, 0.76, K), (1.992, 0.4), (2.0, 0.0, K), (1.0, -0.006)], NP, .85, 2, curve=False)
    s.wash(E_, "plank-fresh", "frame", [(0.1, 0.6, K), (0.1, 0.74, K), (1.0, 0.746), (1.9, 0.74, K), (1.9, 0.6, K), (1.0, 0.592)], YP, .9, 2.05, role="texture", curve=False)
    s.glaze(E_, "box-shade", "frame", [(0.7, 0.03), (1.96, 0.03, K), (1.96, 0.5, K), (1.86, 0.28), (1.5, 0.16), (1.0, 0.12)], NT, .65, 2.2)
    cloud(s, E_, "lettuce", [(0.16, 0.79, .008), (0.9, 0.79, .04), (0.88, 0.88, .045), (0.52, 0.89, .045), (0.17, 0.87, .04)], 3)
    cloud(s, E_, "kale", [(0.94, 0.79, .01), (1.46, 0.79, .05), (1.46, 0.98, .055), (1.3, 1.095, .055), (1.08, 1.06, .05), (0.93, 0.94, .05)], 3.3)
    cloud(s, E_, "herbs", [(1.6, 0.79, .01), (2.0, 0.79, .02), (1.98, 0.9, .04), (1.8, 0.97, .035), (1.62, 0.9, .035)], 3.4)
    touch(s, E_, "deep", "plants", [(1.2, 0.8, .01), (1.48, 0.8, .03), (1.46, 0.98, -.02), (1.34, 0.9, -.02)], SG, .6, 3.7)
    dots(s, E_, "chive-bloom", AP, .9, [(1.74, 0.94)], 0.04)
    dots(s, E_, "cress-bloom", YO, .75, [(1.94, 0.86)], 0.04)

    s.ground(F_, "ground", ROOT, [(-0.76, 0.0), (0.0, 0.03), (0.5, 0.02), (0.8, 0.0), (0.9, -0.06), (0.2, -0.1), (-0.5, -0.09), (-0.72, -0.05)])
    s.wash(F_, "box", "frame", [(-0.5, 0.0, K), (-0.492, 0.4), (-0.52, 0.76, K), (-0.52, 0.8, K), (0.0, 0.808), (0.52, 0.8, K), (0.52, 0.76, K), (0.492, 0.4), (0.5, 0.0, K), (0.0, -0.006)], NP, .85, 2, curve=False)
    s.glaze(F_, "box-shade", "frame", [(0.0, 0.03), (0.47, 0.03, K), (0.47, 0.6, K), (0.4, 0.34), (0.22, 0.16)], NT, .65, 2.2)
    cloud(s, F_, "kale", [(-0.36, 0.79, .01), (0.36, 0.79, .04), (0.35, 0.98, .05), (0.16, 1.095, .055), (-0.1, 1.0, .05), (-0.345, 0.96, .045)], 3.3)
    cloud(s, F_, "herbs", [(-0.3, 0.79, .01), (0.3, 0.79, .03), (0.28, 0.9, .04), (0.0, 0.96, .04), (-0.3, 0.88, .035)], 3.4)
    touch(s, F_, "deep", "plants", [(0.0, 0.8, .01), (0.32, 0.8, .03), (0.3, 0.94, -.02), (0.14, 0.88, -.02)], SG, .6, 3.7)
    dots(s, F_, "chive-bloom", AP, .9, [(0.16, 0.93)], 0.04)
    dots(s, F_, "cress-bloom", YO, .75, [(-0.14, 0.87)], 0.04)

    s.ground(P_, "ground", ROOT, [(1.0, -0.64), (1.9, -0.66), (2.16, -0.5), (2.16, 0.2), (2.36, -0.2), (2.36, -0.7), (1.9, -0.9), (1.2, -0.86)])
    pool = [(0.17, -0.26, K), (0.17, 0.34, K), (1.5, 0.34, K), (0.8, 0.28), (0.3, 0.22), (0.26, 0.0)]
    s.wash(P_, "soil", "soil", [(0.12, -0.38, K), (0.12, 0.38, K), (1.88, 0.38, K), (1.88, -0.38, K)], BP, .85, 1, role="texture", curve=False)
    s.glaze(P_, "soil-pool", "soil", pool, SE, .5, 1.1)
    s.wash(P_, "cap", "frame", [(-0.02, -0.52, K), (-0.028, 0.0), (-0.02, 0.52, K), (1.0, 0.528), (2.02, 0.52, K), (2.028, 0.0), (2.02, -0.52, K), (1.0, -0.53)], NP, .85, 3, curve=False, holes=[[(0.14, -0.36, K), (0.14, 0.36, K), (1.86, 0.36, K), (1.86, -0.36, K)]])
    cap_shade = [(1.3, -0.495), (1.995, -0.495, K), (1.995, 0.25), (1.93, 0.0), (1.9, -0.4), (1.6, -0.42)]
    s.glaze(P_, "cap-shade", "frame", cap_shade, NT, .65, 3.1)
    cloud(s, P_, "lettuce", [(0.2, -0.3, .045), (0.6, -0.33, .045), (0.84, -0.2, .04), (0.84, 0.2, .045), (0.6, 0.3, .04), (0.4, 0.1, .04), (0.2, 0.05, .04)], 4)
    cloud(s, P_, "kale", [(0.96, -0.3, .045), (1.24, -0.3, .045), (1.32, 0.0, .045), (1.44, 0.14, .04), (1.36, 0.3, .04), (1.12, 0.26, .045), (0.96, -0.05, .04)], 4.2)
    cloud(s, P_, "herbs", [(1.68, -0.3, .035), (1.98, -0.26, .035), (1.985, 0.12, .035), (1.76, 0.26, .035), (1.66, 0.0, .03)], 4.4)
    touch(s, P_, "deep", "plants", [(1.1, -0.32, .03), (1.3, -0.26, .03), (1.36, 0.0, .02), (1.24, -0.1, -.02), (1.14, -0.2, -.02)], SG, .6, 6.6)
    dots(s, P_, "chive-bloom", AP, .9, [(1.76, 0.14)], 0.04)
    dots(s, P_, "cress-bloom", YO, .75, [(1.93, -0.1)], 0.04)

    box3(p, (0.02, 0.014), 0.76, (0.016, 0.14), None, cap=(0.04, 0.16), fresh=(0.6, 0.74, 0.012))
    earth3(p, 0.74, pool)
    p.add(cut("cap-shade", "frame", LW, NT, [(z, x) for x, z in rounded(cap_shade)], "zx", 0.8, 0.816, role="texture", tone=.5))
    plants3(p, {"lettuce": ((0.52, 0.8, -0.01), (0.37, 0.09, 0.33), [(20, 8, .64, .4), (95, 12, .62, .42), (170, 8, .64, .4), (245, 12, .62, .42), (315, 8, .64, .4), (60, 60, .44, .46)]), "kale": ((1.2, 0.945, 0.0), (0.27, 0.185, 0.34), [(90, 4, .62, .4), (270, -2, .62, .4), (10, 6, .62, .42), (180, 2, .63, .42), (80, 52, .56, .42), (285, 26, .52, .38), (150, 30, .5, .42)]), "herbs": ((1.8, 0.86, -0.02), (0.2, 0.115, 0.3), [(90, 12, .64, .4), (270, 8, .64, .4), (0, 20, .6, .44), (180, 14, .6, .44), (60, 58, .44, .46)])},
            [((1.36, 0.9, -0.2), (0.13, 0.12, 0.17))], spots=[("herbs", (-0.2, 0.9, 0.4), AP), ("herbs", (0.5, 0.7, -0.3), YO)], bead=0.04, mesh=(16, 9))


def s500(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-0.3, 0.0), (1.0, 0.05), (2.45, 0.0), (2.65, -0.14), (1.0, -0.22), (-0.24, -0.13)])
    s.wash(E_, "box", "frame", [(-0.02, 0.0, K), (-0.005, 0.4), (-0.02, 0.79, K), (1.0, 0.805), (2.02, 0.79, K), (2.005, 0.4), (2.02, 0.0, K), (1.0, -0.01)], NP, .85, 2, curve=False)
    s.wash(E_, "plank-fresh", "frame", [(0.1, 0.59, K), (0.1, 0.77, K), (1.0, 0.78), (1.9, 0.77, K), (1.9, 0.59, K), (1.0, 0.58)], YO, .75, 2.05, role="texture", curve=False)
    s.glaze(E_, "box-drop", "frame", [(1.0, 0.05), (1.95, 0.05, K), (1.95, 0.42, K), (1.6, 0.2)], NT, .65, 2.2)
    cloud(s, E_, "planting", [(0.14, 0.8, .02), (1.98, 0.8, .06), (1.9, 0.94, .07), (1.5, 1.0, .08), (1.2, 1.07, .08), (0.9, 0.96, .07), (0.16, 0.9, .06)], 3, role="texture")
    touch(s, E_, "deep", "plants", [(1.2, 0.82, .01), (1.6, 0.82, .04), (1.52, 1.0, -.03), (1.36, 0.92, -.03)], SG, .6, 3.7)
    dots(s, E_, "chive-bloom", AP, .9, [(1.8, 0.93)], 0.08)

    s.ground(F_, "ground", ROOT, [(-0.82, 0.0), (0.0, 0.05), (0.85, 0.0), (1.05, -0.14), (0.2, -0.22), (-0.76, -0.13)])
    s.wash(F_, "box", "frame", [(-0.54, 0.0, K), (-0.525, 0.4), (-0.54, 0.79, K), (0.0, 0.805), (0.54, 0.79, K), (0.525, 0.4), (0.54, 0.0, K), (0.0, -0.01)], NP, .85, 2, curve=False)
    s.glaze(F_, "box-drop", "frame", [(0.1, 0.05), (0.49, 0.05, K), (0.49, 0.45, K), (0.3, 0.2)], NT, .65, 2.2)
    cloud(s, F_, "planting", [(-0.36, 0.8, .02), (0.36, 0.8, .05), (0.34, 0.98, .07), (0.1, 1.07, .08), (-0.3, 0.97, .06)], 3, role="texture")
    touch(s, F_, "deep", "plants", [(0.0, 0.82, .01), (0.36, 0.82, .04), (0.3, 1.0, -.03), (0.14, 0.92, -.03)], SG, .6, 3.7)
    dots(s, F_, "chive-bloom", AP, .9, [(-0.1, 0.95)], 0.08)

    s.ground(P_, "ground", ROOT, [(1.1, -0.68), (2.2, -0.5), (2.2, 0.3), (2.65, -0.3), (2.5, -0.9), (1.7, -1.05)])
    s.wash(P_, "soil", "soil", [(0.1, -0.4, K), (0.1, 0.4, K), (1.9, 0.4, K), (1.9, -0.4, K)], BP, .85, 1, role="texture", curve=False)
    s.wash(P_, "cap", "frame", [(-0.02, -0.54, K), (-0.035, 0.0), (-0.02, 0.54, K), (1.0, 0.55), (2.02, 0.54, K), (2.035, 0.0), (2.02, -0.54, K), (1.0, -0.552)], NP, .85, 3, curve=False, holes=[[(0.15, -0.37, K), (0.15, 0.37, K), (1.85, 0.37, K), (1.85, -0.37, K)]])
    cap_drop = [(1.2, -0.52), (1.99, -0.52, K), (1.99, 0.2), (1.88, -0.39), (1.5, -0.4)]
    s.glaze(P_, "cap-drop", "frame", cap_drop, NT, .65, 3.1)
    cloud(s, P_, "planting", [(0.22, -0.26, .06), (0.9, -0.3, .06), (1.6, -0.28, .06), (1.9, -0.1, .06), (1.7, 0.28, .06), (1.0, 0.3, .06), (0.4, 0.26, .06)], 4, role="texture")
    touch(s, P_, "deep", "plants", [(1.0, -0.32, .03), (1.6, -0.3, .04), (1.9, -0.1, .03), (1.5, -0.12, -.03), (1.2, -0.18, -.03)], SG, .6, 6.6)
    dots(s, P_, "chive-bloom", AP, .9, [(1.7, 0.1)], 0.08)

    grow = lambda d: [(-0.52 - d, -0.02 - d), (-0.53 - d, 1.0), (-0.52 - d, 2.02 + d), (0.52 + d, 2.02 + d), (0.53 + d, 1.0), (0.52 + d, -0.02 - d)]
    inner = [(-0.37, 0.13), (-0.37, 1.87), (0.37, 1.87), (0.37, 0.13)]
    p.add(cut("box", "frame", LW, NP, grow(0.0), "zx", 0.0, 0.79, tone=.88, holes=[inner]),
          cut("splash", "frame", LW, NT, grow(0.02), "zx", 0.0, 0.2, role="texture", tone=.62, holes=[inner]),
          cut("plank-fresh", "frame", LF, YO, [(-0.55, 0.1), (-0.56, 1.0), (-0.55, 1.9), (-0.5, 1.9), (-0.5, 0.1)], "zx", 0.59, 0.77, tone=.6),
          cut("cap-drop", "frame", LW, NT, [(z, x) for x, z in rounded(cap_drop)], "zx", 0.79, 0.82, role="texture", tone=.5),
          slab("fill", "fill", WF, BS, (1.7, 0.26, 0.7), (1.0, 0.14, 0.0), tone=.5, round=0.03),
          cut("soil", "soil", SM, BP, inner, "zx", 0.3, 0.73, tone=.7))
    plants3(p, {"salad": ((0.6, 0.86, 0.0), (0.4, 0.14, 0.33), [(30, 10, .63, .44), (150, 12, .62, .46), (270, 10, .63, .44), (90, 58, .44, .48)]), "kale": ((1.25, 0.95, 0.0), (0.33, 0.2, 0.34), [(80, 30, .6, .46), (220, 24, .62, .46), (330, 40, .58, .48)]), "herbs": ((1.78, 0.86, 0.0), (0.2, 0.13, 0.3), [(90, 14, .63, .44), (270, 10, .63, .44), (180, 50, .5, .46)])},
            [((1.44, 0.9, -0.2), (0.16, 0.13, 0.18))], spots=[("herbs", (0.1, 0.9, 0.4), AP)], bead=0.08, mesh=(14, 8))


SHEETS = [
    (50, s50,
     [("The bed as built: corner posts, the planked wall as one wash with eight open pencil joints and checks, the fresh top plank in ochre, a cool line under the mitred cap, the polished stretch in sienna, a scalloped splash band with a sepia pool, moss low on the left; lettuces as two low clouds, two kale clouds with a cool glaze and the stake, a chive tuft with three pencil blades and pink dots, thyme, the nasturtium creeping over the east cap with ochre dots; in plan the soil with granulation and its sepia pool, the open south-east mitre and the stump in the lettuce row.", "Das Beet wie gebaut: Eckpfosten, die Bohlenwand als eine Lavierung mit acht offenen Bleistiftfugen und Rissen, die frische oberste Bohle in Ocker, eine kühle Linie unter der Abdeckung auf Gehrung, die polierte Strecke in Siena, ein gebuchtetes Spritzwasserband mit Sepialache, Moos unten links; Salate als zwei niedrige Wolken, zwei Kohlwolken mit kühler Lasur und dem Stab, ein Schnittlauchbüschel mit drei Bleistifthalmen und rosa Punkten, Thymian, die Kapuzinerkresse über der östlichen Abdeckung mit Ockerpunkten; im Grundriss die Erde mit Granulation und Sepialache, die offene Gehrung im Südosten und der Strunk in der Salatreihe."),
      ("True sizes; stake painted 20 mm, blossom dots 40 mm, the bow of the south wall shown as a 13 mm ochre sliver in plan.", "Wahre Masse; Stab 20 mm breit gemalt, Blütenpunkte 40 mm, der Bauch der Südwand im Grundriss als ockerfarbener Streifen von 13 mm."),
      ("Planks are one wash, never five boxes; each row of lettuces is one cloud with a notch between the heads; no single leaves.", "Die Bohlen sind eine Lavierung, nie fünf Kästen; jede Salatreihe ist eine Wolke mit einer Kerbe zwischen den Köpfen; keine einzelnen Blätter."),
      ("Screws, the membrane, leaf midribs, vines of the nasturtium, the bulge in the front view.", "Schrauben, die Folie, Blattrippen, Ranken der Kresse, der Bauch in der Vorderansicht.")],
     [("The wall ring cut from its bowed plan, four posts, the cap ring, a cool band under the cap, the splash skirt, the fresh plank with its ochre touch, neutral plates on the south and east wall and on the cap, the polished plate, soil with its sepia pool over the woody fill, eleven loose plant volumes, each a skin over six to ten overlapping balls with soft notches, with six full green touches of the same kind, one cool and one sun touch, six blossom beads, stake and stump.", "Der Wandring aus seinem bauchigen Grundriss geschnitten, vier Pfosten, der Abdeckungsring, ein kühles Band unter der Abdeckung, der Spritzwassersaum, die frische Bohle mit ihrem Ockertupfer, neutrale Platten an Süd- und Ostwand und auf der Abdeckung, die polierte Platte, Erde mit Sepialache über der Holzfüllung, elf lockere Pflanzenkörper, jeder eine Haut über sechs bis zehn sich überlappende Ballen mit weichen Kerben, mit sechs vollgrünen Tupfern derselben Art, einem kühlen und einem Sonnentupfer, sechs Blütenperlen, Stab und Strunk."),
      ("Walls 40 mm, bow 30 mm south and 20 mm north, second touches 6 to 12 mm proud, beads 40 mm.", "Wände 40 mm, Bauch 30 mm im Süden und 20 mm im Norden, zweite Lavierungen 6 bis 12 mm vorstehend, Perlen 40 mm."),
      ("The four walls are one ring without plank joints; lettuces are flat rosettes of five lobes round a heart, kale is two bushy volumes, chives are tufts with their lobes upward.", "Die vier Wände sind ein Ring ohne Bohlenfugen; Salate sind flache Rosetten aus fünf Buchten um ein Herz, der Kohl zwei buschige Körper, der Schnittlauch Büschel mit Buchten nach oben."),
      ("Ground wash, joints but three, moss, chive blades.", "Bodenlavierung, Fugen bis auf drei, Moos, Schnittlauchhalme.")]),
    (100, s100,
     [("Box and posts are one wash with two pencil joints and the post edges as open lines, the fresh plank, the cap, one neutral touch, splash band, cool line and polished stretch; one lettuce cloud, one kale cloud with a cool glaze, a chive tuft, the nasturtium, one pink and one ochre dot per view; in plan two lettuce clouds, kale, herbs, the open mitre.", "Kasten und Pfosten sind eine Lavierung mit zwei Bleistiftfugen und den Pfostenkanten als offenen Linien, die frische Bohle, die Abdeckung, ein neutraler Tupfer, Spritzwasserband, kühle Linie und polierte Strecke; eine Salatwolke, eine Kohlwolke mit kühler Lasur, ein Schnittlauchbüschel, die Kresse, je Ansicht ein rosa und ein ockerfarbener Punkt; im Grundriss zwei Salatwolken, Kohl, Kräuter, die offene Gehrung."),
      ("Cap painted 44 mm high, blossom dots 56 mm.", "Abdeckung 44 mm hoch gemalt, Blütenpunkte 56 mm."),
      ("Both kale plants are one cloud; chives and thyme are one herb cloud in plan.", "Beide Kohlpflanzen sind eine Wolke; Schnittlauch und Thymian sind im Grundriss eine Kräuterwolke."),
      ("Moss, stake, stump, checks, the bow sliver, blades.", "Moos, Stab, Strunk, Risse, der Bauchstreifen, Halme.")],
     [("Wall ring, posts, cap ring, cool band, splash skirt, fresh plank, three neutral plates and the polished plate, soil with pool and fill, seven loose plant volumes of five to eleven lobes with three full green touches of the same kind and one cool touch, three beads.", "Wandring, Pfosten, Abdeckungsring, kühles Band, Spritzwassersaum, frische Bohle, drei neutrale Platten und die polierte Platte, Erde mit Lache und Füllung, sieben lockere Pflanzenkörper aus fünf bis elf Buchten mit drei vollgrünen Tupfern derselben Art und einem kühlen, drei Perlen."),
      ("Second touches 8 to 17 mm proud, beads 56 mm.", "Zweite Lavierungen 8 bis 17 mm vorstehend, Perlen 56 mm."),
      ("Each lettuce row is one long volume with a lobe per head; the chives are one tuft.", "Jede Salatreihe ist ein langer Körper mit einer Bucht je Kopf; der Schnittlauch ist ein Büschel."),
      ("Stake, stump, ochre touch on the fresh plank, ground wash.", "Stab, Strunk, Ockertupfer auf der frischen Bohle, Bodenlavierung.")]),
    (200, s200,
     [("One wash for the box with its cap lip, the fresh plank as an ochre band without a line, one neutral touch low on the right; lettuce, kale and herbs as three clouds with one full green touch, one pink and one ochre dot; in plan the cap ring over sienna soil with a sepia pool.", "Eine Lavierung für den Kasten mit seiner Abdeckungslippe, die frische Bohle als Ockerband ohne Linie, ein neutraler Tupfer unten rechts; Salat, Kohl und Kräuter als drei Wolken mit einem vollgrünen Tupfer, einem rosa und einem ockerfarbenen Punkt; im Grundriss der Abdeckungsring über Siena-Erde mit Sepialache."),
      ("Lettuce cloud raised to 0.93 m so it shows above the rim (0.5 mm on paper); dots 80 mm.", "Salatwolke auf 0,93 m angehoben, damit sie über dem Rand sichtbar ist (0,5 mm auf dem Papier); Punkte 80 mm."),
      ("Posts, planks and cap are one outline; chives, thyme and nasturtium are one cloud.", "Pfosten, Bohlen und Abdeckung sind ein Umriss; Schnittlauch, Thymian und Kresse sind eine Wolke."),
      ("Joints, splash band, polished stretch, mitres, cool glazes.", "Fugen, Spritzwasserband, polierte Strecke, Gehrungen, kühle Lasuren.")],
     [("Wall ring, cap ring, a 16 mm proud splash skirt, the fresh plank, a neutral plate on the cap, soil with pool and fill, three plant volumes of five to six broad lobes with one full green touch and two beads.", "Wandring, Abdeckungsring, ein 16 mm vorstehender Spritzwassersaum, die frische Bohle, eine neutrale Platte auf der Abdeckung, Erde mit Lache und Füllung, drei Pflanzenkörper aus fünf bis sechs breiten Buchten mit einem vollgrünen Tupfer und zwei Perlen."),
      ("Skirt 140 mm high, cap 160 mm wide, beads 80 mm.", "Saum 140 mm hoch, Abdeckung 160 mm breit, Perlen 80 mm."),
      ("No posts: the ring carries the corners.", "Keine Pfosten: der Ring trägt die Ecken."),
      ("Posts, cool band, wall plates, ground wash.", "Pfosten, kühles Band, Wandplatten, Bodenlavierung.")]),
    (500, s500,
     [("The sign of the bed: one pale box in pencil with an ochre band for the fresh plank and a neutral drop on the right, the planting as one green blot above the rim with a full green drop and one pink dot, on a blue dash; in plan the rim round sienna soil.", "Das Zeichen des Beets: ein heller Kasten in Bleistift mit einem Ockerband für die frische Bohle und einem neutralen Tropfen rechts, die Bepflanzung als ein grüner Fleck über dem Rand mit einem vollgrünen Tropfen und einem rosa Punkt, auf einem blauen Strich; im Grundriss der Rand um Siena-Erde."),
      ("Rim painted 170 mm wide in plan, fresh band 180 mm high, the planting raised to 1.15 m over its whole length, dot 160 mm.", "Rand im Grundriss 170 mm breit gemalt, frisches Band 180 mm hoch, die Bepflanzung über die ganze Länge auf 1,15 m angehoben, Punkt 160 mm."),
      ("Box, posts and cap are one shape; all plants are one cloud.", "Kasten, Pfosten und Abdeckung sind eine Form; alle Pflanzen sind eine Wolke."),
      ("Joints, cap lip, soil pool, nasturtium dots, all pencil details.", "Fugen, Abdeckungslippe, Erdlache, Kressepunkte, alle Bleistiftdetails.")],
     [("One box ring of the cap size, a 20 mm proud splash skirt, the fresh plank as an ochre plate, a neutral drop on the rim, soil and fill, three plant volumes of three to four broad lobes with one full green touch and one bead.", "Ein Kastenring in der Grösse der Abdeckung, ein 20 mm vorstehender Spritzwassersaum, die frische Bohle als Ockerplatte, ein neutraler Tropfen auf dem Rand, Erde und Füllung, drei Pflanzenkörper aus drei bis vier breiten Buchten mit einem vollgrünen Tupfer und einer Perle."),
      ("Rim 150 mm, skirt 200 mm high, fresh plate 180 mm high and 40 mm proud, bead 160 mm.", "Rand 150 mm, Saum 200 mm hoch, frische Platte 180 mm hoch und 40 mm vorstehend, Perle 160 mm."),
      ("Wall and cap are one ring.", "Wand und Abdeckung sind ein Ring."),
      ("Soil pool, posts, ground wash.", "Erdlache, Pfosten, Bodenlavierung.")]),
]
only = [int(a) for a in sys.argv[1:]]
for scale, artist, drawn, modelled in SHEETS:
    if only and scale not in only: continue
    page = Garden(PATH, scale, {})
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
