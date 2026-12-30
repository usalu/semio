"""🌹 Used park pergola in aquarell at 1:50, 1:100, 1:200 and 1:500: greyed larch as pale neutral washes with a neutral touch on the right of every post and under the beam, warm sienna braces, the one fresh rafter in ochre, zinc pins in pale ultramarine, the rotten foot as a dark pooled neck, and the climbing rose as loose scalloped clouds in pale and full sap green with a cool glaze low and alizarin blossom dots. Every number is placed by hand."""
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, ALL, text, ring, soft, blob, stroke, slab, cut, turn, rim
from garden import Garden

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🧱️components/used-pergola", "ground"
LW, LN, LR, GS, RL, RP, RC = "larch-weathered", "larch-new", "larch-rot", "galv-steel", "rose-leaf", "rose-petal", "rose-cane"
NT, NP, BS, BP, YO, YP, UP, SB, SG, GP, AZ, AP, SE = "neutral-tint", "neutral-tint-pale", "burnt-sienna", "burnt-sienna-pale", "yellow-ochre", "yellow-ochre-pale", "ultramarine-pale", "shadow-blue", "sap-green", "sap-green-pale", "alizarin", "alizarin-pale", "sepia"
INK = {"cane": (RC, BS, .6)}
NOTES = text("Used larch pergola on galvanised post shoes with an old climbing rose, painted wet: posts, beams and rafters are pale neutral washes with a neutral touch on the shadow side, the sheltered knee braces keep a warm sienna remnant, the one replaced rafter is fresh ochre, the rotten foot of the front left post is a dark pooled neck; the rose is laid as loose scalloped clouds of pale sap green with full green low on the right, a cool glaze in the deepest corner and alizarin dots for the blossoms.", "Gebrauchte Lärchenpergola auf verzinkten Pfostenschuhen mit einer alten Kletterrose, nass gemalt: Pfosten, Pfetten und Sparren sind helle Neutraltinte mit einem neutralen Tupfer auf der Schattenseite, die geschützten Kopfbänder behalten einen warmen Siena-Rest, der eine ersetzte Sparren ist frisches Ocker, der faule Fuss des Pfostens vorne links ein dunkler, verlaufener Hals; die Rose liegt als lose gebuchtete Wolken in hellem Saftgrün mit vollem Grün unten rechts, einer kühlen Lasur in der tiefsten Ecke und Alizarinpunkten für die Blüten.")
POSTS = (("1", -1.7), ("2", 0.0), ("3", 1.7))
ROWS = (("a", 1.15), ("b", -1.15))
BRACES = (("1", -1.64, 1), ("2l", -0.06, -1), ("2r", 0.06, 1), ("3", 1.64, -1))
TOUCHES = ([(20, 30, .62, .4), (150, -10, .64, .38), (260, 20, .6, .42), (330, -40, .58, .42)], [(70, -20, .64, .38), (190, 35, .6, .42), (300, 0, .63, .4)], [(110, 25, .62, .4), (230, -30, .6, .42), (350, 15, .64, .38), (40, -50, .56, .44)])
MARKS = ([1.0, 0.78, 1.08, 0.7, 0.95, 1.12], [0.88, 1.1, 0.74, 1.02, 0.84, 1.06], [1.06, 0.9, 0.72, 1.0, 1.1, 0.8])


def upright(x, lo, hi, half, lean, neck=None):
    """🪵 A standing member with both long edges bowed by `lean`; `neck` narrows its foot."""
    foot = half if neck is None else neck
    return [(x - foot, lo, K), (x - half + lean, (lo + hi) / 2), (x - half, hi, K), (x + half, hi, K), (x + half + lean, (lo + hi) / 2), (x + foot, lo, K)]


def lying(a, b, lo, hi, sag):
    """➖ A lying member with hand-bowed long edges."""
    mid = (a + b) / 2
    return [(a, lo, K), (a, hi, K), (mid, hi + sag), (b, hi, K), (b, lo, K), (mid, lo - sag / 2)]


def shade(x, lo, hi, near, far, belly):
    """🌒 The slim second touch down the right of an upright, its lit edge swaying in by `belly`."""
    return [(x + near, lo), (x + far, lo - 0.01, K), (x + far, hi, K), (x + near + belly, (lo + hi) / 2)]


def brace(x, sign, y, half, top, sway=0.0):
    """📐 A knee brace from the post face at x, rising at 45 degrees to the underside of the beam."""
    h = half * 1.414
    return [(x, y - h, K), (x, y + h, K), (x + sign * (top - y - h + sway), top, K), (x + sign * (top - y + h + sway), top, K)]


def brace_shade(x, sign, y, half, depth):
    """🌘 The second touch along the lower edge of a knee brace."""
    low = y - half * 1.414
    return [(x + sign * 0.1, low + 0.1 + 0.012), (x + sign * 0.5, low + 0.5 + 0.012, K), (x + sign * 0.47, low + 0.47 + depth), (x + sign * 0.28, low + 0.28 + depth * 0.8)]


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


def cloud(s, view, id, bone, notches, z, role="body", under=2):
    """🌿 One pale green wash cloud over paper underlays that keep the timber from showing through."""
    points = scallops(notches)
    for i in range(under):
        s.glaze(view, f"{id}-paper{i}", bone, points, "paper", .95, z - 0.03 + 0.01 * i)
    s.wash(view, id, bone, points, GP, .85, z, role=role)


def dabs(s, view, name, bone, swatch, tone, z, marks):
    """🖌️ Brush marks: one freehand ring per hand-placed mark (x, y, radius, squash)."""
    for i, (x, y, r_, flat) in enumerate(marks):
        s.glaze(view, f"{name}-{i}", bone, ring(x, y, [r_ * k for k in MARKS[i % 3]], flat, 25 * i), swatch, tone, z)


def touch(s, view, id, bone, notches, swatch, tone, z):
    """🍃 A second touch with a scalloped edge, laid through hand-placed notches."""
    s.glaze(view, id, bone, scallops(notches), swatch, tone, z)


def blooms(s, view, bone, spots, r_, hearts=0, name="bloom"):
    """🌸 Blossom dots on reserved paper, the first `hearts` of them with a full alizarin heart low on the right."""
    for i, (x, y) in enumerate(spots):
        dot = ring(x, y, [r_, r_ * 0.9, r_ * 1.06, r_ * 0.94, r_ * 1.03], 1.0, 20 * i)
        s.glaze(view, f"{name}-paper-{i}", bone, dot, "paper", .95, 7.9)
        s.glaze(view, f"{name}-{i}", bone, dot, AP, .9, 8)
        if i < hearts:
            s.glaze(view, f"{name}-heart-{i}", bone, ring(x + r_ * 0.22, y - r_ * 0.22, [r_ * 0.5, r_ * 0.44, r_ * 0.52, r_ * 0.46]), AZ, .6, 8.1)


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


def lineless(p, names):
    """🫥 Takes the pencil from the named brush lines of the drawing."""
    for shapes in p.s.views.values():
        for shape in shapes:
            if shape["id"] in names: shape["role"] = "texture"


def canes(p, radius, *runs):
    """🪢 The rose canes: one sienna brush line each through world points, in drawing and model."""
    for i, run in enumerate(runs):
        p.branch(f"cane-{i}", "rose-cane", "cane", 5, *[(*q, radius) for q in run])
    lineless(p, {f"cane-{i}" for i in range(len(runs))})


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


def lumps(p, bodies, deep, cool=(), sun=(), spots=(), bloom=0.045, mesh=(20, 11)):
    """🫧 The rose in the round: loose pale green foliage volumes with a scalloped skin, full green and cool touches proud on the shadow side, a sun touch, blossom beads on the skin."""
    skins = {name: tuft(p, f"rose-{name}", bone, RL, GP, .7, centre, radii, lobes, mesh) for name, (bone, centre, radii, lobes) in bodies.items()}
    for i, (bone, centre, radii) in enumerate(deep):
        tuft(p, f"rose-deep-{i}", bone, RL, SG, .45, centre, radii, TOUCHES[i % 3], (mesh[0] - 4, mesh[1] - 2), role="texture")
    for i, (bone, centre, radii) in enumerate(cool):
        p.add(p.s.cloud(f"rose-cool-{i}", bone, RL, SB, centre, radii, role="texture", tone=.4))
    for i, (bone, centre, radii) in enumerate(sun):
        p.add(p.s.cloud(f"rose-sun-{i}", bone, RL, YP, centre, radii, role="texture", tone=.9))
    for i, (name, direction) in enumerate(spots):
        p.add(p.s.cloud(f"bloom-{i}", bodies[name][0], RP, AP, skins[name](direction, 0.02), (bloom, bloom, bloom), role="detail", tone=.8))


def posts3(p, half, low, top, shade_, neck=None, swatch=NP):
    """🪵 The six posts as soft square bodies with a neutral touch standing proud on the side that turns from the light."""
    for row, _ in ROWS:
        for j, (n_, _x) in enumerate(POSTS):
            bone, lean = f"post-{row}{n_}", (0.004, -0.003, 0.003)[j]
            foot = neck if neck and (row, n_) == ("b", "1") else half
            p.add(soft(f"post-{row}{n_}", bone, LW, swatch, [(low, 0, 0, foot, foot, 5), (low + 0.42, 0, 0, half, half, 5), (1.25, lean, -lean, half - 0.002, half - 0.001, 5), (top, 0, 0, half, half, 5)], tone=.65),
                  stroke(f"post-shade-{row}{n_}", bone, LW, NT, (low + 0.25, -shade_[0], 0.012), (top - 0.12, -shade_[0], 0.012), shade_[1], shade_[1] * 0.9, role="texture", tone=.5))


def braces3(p, half, swatch=BP):
    """📐 The eight knee braces, one warm brush stroke each on its own bone."""
    for row, _ in ROWS:
        for n_, _x, _sign in BRACES:
            p.add(soft(f"brace-{row}{n_}", f"brace-{row}{n_}", LW, swatch, [(-0.03, 0, 0, half, half, 5), (0.35, 0.003, 0, half - 0.002, half, 5), (0.74, 0, 0, half, half, 5)], tone=.65))


def beams3(p, outline, half, glaze, proud):
    """➖ Both beams cut from the outline of the side view and the neutral touch under each as a plate on the outer face."""
    for row, _ in ROWS:
        p.add(cut(f"beam-{row}", f"beam-{row}", LW, NP, [(x + 2.0, y - 2.38) for x, y, *_ in outline], "xy", -half, half, tone=.65),
              cut(f"beam-shade-{row}", f"beam-{row}", LW, NT, [(x + 2.0, y - 2.38) for x, y in rounded(glaze)], "xy", -half - proud, -half, role="texture", tone=.5))


def rafters3(p, xs, new, wide, high, long=3.0, ends=0.008):
    """🪜 The old rafters on their row bone, each with its own small yaw, dark end grain toward the viewer, and the fresh rafter with an ochre touch on its own bone."""
    for k, x in enumerate(xs):
        if k == new: continue
        yaw = (0.12, -0.1, 0.08, -0.14, 0.1, -0.08, 0.14, -0.1, 0.09)[k]
        p.add(slab(f"rafter-{k}", "rafters", LW, NP, (wide, high, long), (x + 1.88, 0, 0), tone=.65, round=wide / 5, q=turn("v", yaw)),
              slab(f"rafter-end-{k}", "rafters", LW, NT, (wide * 0.8, high * 0.8, ends * 2), (x + 1.88, 0, -long / 2), role="texture", tone=.5, round=ends / 2))
    p.add(slab("rafter-new", "rafter-new", LN, YP, (wide, high, long), (xs[new], 0, 0), tone=.75, round=wide / 5),
          slab("rafter-new-touch", "rafter-new", LN, YO, (wide * 0.8, high * 0.55, long * 0.42), (xs[new] + wide * 0.2, -high * 0.3, -long * 0.27), role="texture", tone=.55, round=wide / 5))


def s50(p):
    s = p.s
    xs = [-1.88 + 0.47 * k for k in range(9)]
    s.ground(E_, "ground", ROOT, [(-2.3, 0.0), (-0.8, 0.012), (1.0, 0.008), (2.45, 0.0), (2.5, -0.018), (0.8, -0.03), (-1.2, -0.026), (-2.26, -0.016)])
    for j, (n_, x) in enumerate(POSTS):
        bone, lean = f"post-b{n_}", (0.005, -0.004, 0.004)[j]
        s.wash(E_, f"pin-{j}", bone, [(x - 0.024, 0.0, K), (x - 0.026, 0.11, K), (x + 0.024, 0.11, K), (x + 0.026, 0.0, K)], UP, .8, 1.8, role="texture", curve=False)
        s.wash(E_, f"post-{j}", bone, upright(x, 0.108, 2.32, 0.06, lean, neck=0.044 if j == 0 else None), NP, .85, 2, curve=False)
        s.glaze(E_, f"post-shade-{j}", bone, shade(x, 0.36, 2.26, 0.012, 0.048, (0.012, 0.016, 0.01)[j]), NT, .65, 2.1)
        if j: s.glaze(E_, f"post-warm-{j}", bone, [(x - 0.048, 0.34), (x + 0.0, 0.33), (x - 0.012, 0.8), (x - 0.046, 0.68)], BP, .85, 2.1)
        s.wash(E_, f"strap-{j}", bone, [(x - 0.03, 0.1, K), (x - 0.031, 0.31, K), (x + 0.03, 0.312, K), (x + 0.031, 0.1, K)], UP, .8, 2.3, role="texture", curve=False)
        s.wash(E_, f"plate-{j}", bone, [(x - 0.07, 0.094, K), (x - 0.071, 0.114, K), (x + 0.07, 0.115, K), (x + 0.071, 0.094, K)], UP, .8, 2.3, role="texture", curve=False)
        s.glaze(E_, f"rust-{j}", bone, [(x - 0.014, 0.262), (x + 0.016, 0.266), (x + 0.02, 0.2), (x + 0.008, 0.14), (x - 0.01, 0.19)], BS, .65, 2.4)
        s.pencil(E_, f"check-{j}", bone, [(x - 0.02 + 0.01 * j, 0.9 + 0.2 * j), (x - 0.012 + 0.01 * j, 1.25 + 0.2 * j), (x - 0.022 + 0.01 * j, 1.6 + 0.2 * j)], 2.5)
    s.glaze(E_, "rot", "post-b1", [(-1.744, 0.116), (-1.656, 0.116), (-1.644, 0.32), (-1.65, 0.54), (-1.7, 0.46), (-1.75, 0.52), (-1.756, 0.3)], NT, .65, 2.15)
    s.glaze(E_, "rot-core", "post-b1", [(-1.71, 0.13), (-1.662, 0.13), (-1.652, 0.3), (-1.69, 0.27)], SE, .5, 2.2)
    for n_, x0, sign in BRACES:
        s.wash(E_, f"brace-{n_}", f"brace-b{n_}", brace(x0, sign, 1.8, 0.04, 2.3, 0.004 * sign), BP, .85, 2.6, curve=False)
        s.glaze(E_, f"brace-shade-{n_}", f"brace-b{n_}", brace_shade(x0, sign, 1.8, 0.04, 0.05), BS, .65, 2.7)
    beam = [(-2.0, 2.362, K), (-2.002, 2.46, K), (-0.7, 2.466), (0.6, 2.456), (2.002, 2.46, K), (2.0, 2.362, K), (1.9, 2.3, K), (0.5, 2.295), (-0.8, 2.304), (-1.9, 2.3, K)]
    beam_shade = [(0.25, 2.312), (1.0, 2.31), (1.885, 2.312, K), (1.985, 2.372, K), (1.5, 2.362), (0.8, 2.336)]
    s.wash(E_, "beam", "beam-b", beam, NP, .85, 3, curve=False)
    s.glaze(E_, "beam-shade", "beam-b", beam_shade, NT, .65, 3.1)
    s.glaze(E_, "beam-moss", "beam-b", [(-1.5, 2.44), (-1.1, 2.445), (-0.9, 2.452), (-1.2, 2.415), (-1.46, 2.42)], SG, .7, 3.1)
    s.pencil(E_, "beam-check", "beam-b", [(-1.6, 2.39), (-0.9, 2.382), (-0.2, 2.392)], 3.2)
    s.pencil(E_, "beam-check-2", "beam-b", [(0.3, 2.41), (0.75, 2.404)], 3.2)
    for k, x in enumerate(xs):
        if k == 4: continue
        s.wash(E_, f"rafter-{k}", "rafters", [(x - 0.03, 2.432, K), (x - 0.031, 2.55, K), (x + 0.03, 2.552, K), (x + 0.031, 2.43, K)], NT, .6, 4, role="texture", curve=False)
    s.wash(E_, "rafter-new", "rafter-new", [(-0.03, 2.43, K), (-0.031, 2.551, K), (0.03, 2.55, K), (0.031, 2.431, K)], YP, .9, 4, curve=False)
    s.glaze(E_, "rafter-new-touch", "rafter-new", [(0.0, 2.44), (0.022, 2.44, K), (0.022, 2.52, K), (0.008, 2.48)], YO, .7, 4.1)
    canes(p, 0.012, [(1.79, 0.015, -1.19), (1.62, 0.5, -1.23), (1.78, 1.0, -1.07), (1.62, 1.5, -1.21), (1.77, 2.0, -1.24), (1.72, 2.5, -1.24)], [(1.81, 0.015, -1.2), (1.84, 0.7, -1.3), (1.8, 1.5, -1.26), (1.98, 2.2, -1.26), (2.03, 2.5, -1.2)], [(1.8, 0.015, -1.17), (1.9, 0.45, -1.1), (1.99, 0.85, -1.02), (2.02, 1.02, -0.98)])
    cloud(s, E_, "rose-low", "rose-cane", [(1.56, 0.44, .035), (1.74, 0.4, .04), (1.85, 0.58, .035), (1.84, 0.86, .04), (1.7, 1.02, .035), (1.55, 0.9, .03), (1.51, 0.66, .03)], 6)
    cloud(s, E_, "rose-mid", "rose-cane", [(1.62, 0.98, .04), (1.84, 0.94, .045), (1.955, 1.2, .04), (1.95, 1.55, .04), (1.82, 1.8, .04), (1.62, 1.72, .035), (1.58, 1.4, .03), (1.6, 1.15, .03)], 6.1)
    cloud(s, E_, "rose-high", "rose-cane", [(1.54, 1.78, .04), (1.78, 1.72, .045), (2.03, 1.86, .045), (2.09, 2.15, .04), (2.05, 2.44, .04), (1.8, 2.47, .03), (1.56, 2.4, .04), (1.5, 2.1, .035)], 6.2)
    cloud(s, E_, "rose-hang", "rose-crown", [(0.9, 2.04, .035), (0.99, 2.1, .03), (0.985, 2.3, .03), (0.93, 2.42, .03), (0.885, 2.25, .03)], 6.3)
    cloud(s, E_, "rose-leader", "rose-crown", [(0.8, 2.55, .035), (1.05, 2.53, .04), (1.28, 2.57, .03), (1.25, 2.68, .035), (1.0, 2.7, .035), (0.8, 2.64, .03)], 6.4)
    cloud(s, E_, "rose-crown", "rose-crown", [(1.18, 2.56, .04), (1.5, 2.54, .045), (1.82, 2.5, .05), (2.1, 2.52, .04), (2.115, 2.74, .04), (2.0, 2.855, .05), (1.68, 2.855, .045), (1.4, 2.81, .04), (1.2, 2.72, .035)], 6.5)
    dabs(s, E_, "sun", "rose-crown", YP, .9, 7, [(1.42, 2.78, 0.08, 0.5), (1.62, 1.58, 0.06, 0.9)])
    dabs(s, E_, "deep", "rose-crown", SG, .6, 7.1, [(1.95, 2.6, 0.13, 0.5), (1.5, 2.58, 0.1, 0.4), (1.1, 2.57, 0.08, 0.4), (0.95, 2.12, 0.05, 1.2)])
    dabs(s, E_, "deep-post", "rose-cane", SG, .6, 7.1, [(1.95, 2.0, 0.1, 1.2), (1.88, 1.28, 0.085, 1.4), (1.78, 0.56, 0.07, 1.2), (1.68, 1.92, 0.07, 0.8)])
    dabs(s, E_, "cool", "rose-cane", SB, .75, 7.2, [(2.0, 1.92, 0.06, 0.9), (1.8, 0.47, 0.045, 0.8)])
    dabs(s, E_, "cool-crown", "rose-crown", SB, .75, 7.2, [(2.02, 2.56, 0.07, 0.5)])
    blooms(s, E_, "rose-crown", [(1.3, 2.7), (1.62, 2.75), (1.9, 2.78), (2.04, 2.66), (0.95, 2.62), (1.75, 2.6), (0.94, 2.3)], 0.045, 3)
    blooms(s, E_, "rose-cane", [(1.62, 2.22), (1.92, 2.3), (1.66, 1.5), (1.84, 1.45), (1.64, 0.7)], 0.045, 2, "bloom-post")

    s.ground(F_, "ground", ROOT, [(-1.95, 0.0), (-0.5, 0.012), (0.8, 0.008), (1.85, 0.0), (1.9, -0.018), (0.5, -0.03), (-0.9, -0.026), (-1.9, -0.016)])
    for j, (row, z0) in enumerate(ROWS):
        bone, lean = f"post-{row}3", (0.004, -0.005)[j]
        s.wash(F_, f"pin-{j}", bone, [(z0 - 0.024, 0.0, K), (z0 - 0.026, 0.11, K), (z0 + 0.024, 0.11, K), (z0 + 0.026, 0.0, K)], UP, .8, 1.8, role="texture", curve=False)
        s.wash(F_, f"post-{j}", bone, upright(z0, 0.108, 2.32, 0.06, lean), NP, .85, 2, curve=False)
        s.glaze(F_, f"post-shade-{j}", bone, shade(z0, 0.3, 2.26, 0.012, 0.048, 0.014 - 0.004 * j), NT, .65, 2.1)
        s.glaze(F_, f"post-warm-{j}", bone, [(z0 - 0.048, 0.28), (z0 + 0.0, 0.27), (z0 - 0.012, 0.74), (z0 - 0.046, 0.62)], BP, .85, 2.1)
        s.wash(F_, f"plate-{j}", bone, [(z0 - 0.07, 0.094, K), (z0 - 0.071, 0.114, K), (z0 + 0.07, 0.115, K), (z0 + 0.071, 0.094, K)], UP, .8, 2.3, role="texture", curve=False)
        s.wash(F_, f"strap-{j}", bone, [(z0 - 0.072, 0.1, K), (z0 - 0.072, 0.31, K), (z0 - 0.056, 0.31, K), (z0 - 0.056, 0.1, K)], UP, .8, 2.3, role="texture", curve=False)
        s.pencil(F_, f"check-{j}", bone, [(z0 - 0.02, 1.0 + 0.3 * j), (z0 - 0.012, 1.4 + 0.3 * j), (z0 - 0.022, 1.75 + 0.3 * j)], 2.5)
        s.wash(F_, f"beam-{row}", f"beam-{row}", [(z0 - 0.04, 2.3, K), (z0 - 0.041, 2.46, K), (z0 + 0.04, 2.462, K), (z0 + 0.041, 2.3, K)], NP, .85, 4, curve=False)
        s.glaze(F_, f"beam-end-{row}", f"beam-{row}", [(z0 + 0.0, 2.312), (z0 + 0.03, 2.312, K), (z0 + 0.03, 2.44, K), (z0 + 0.01, 2.39)], NT, .65, 4.1)
    rafter = [(-1.5, 2.49, K), (-1.502, 2.55, K), (-0.5, 2.556), (0.6, 2.547), (1.502, 2.55, K), (1.5, 2.49, K), (1.44, 2.43, K), (0.3, 2.426), (-0.7, 2.434), (-1.44, 2.43, K)]
    rafter_shade = [(0.2, 2.442), (0.9, 2.44), (1.425, 2.442, K), (1.485, 2.5, K), (1.0, 2.498), (0.5, 2.47)]
    s.wash(F_, "rafter-new", "rafter-new", rafter, YP, .9, 3, curve=False)
    s.glaze(F_, "rafter-new-touch", "rafter-new", rafter_shade, YO, .7, 3.05)
    for i in range(3): s.glaze(F_, f"rafter-paper{i}", "rafters", rafter, "paper", .95, 3.1 + 0.01 * i, curve=False)
    s.wash(F_, "rafter", "rafters", rafter, NP, .85, 3.2, curve=False)
    s.glaze(F_, "rafter-shade", "rafters", rafter_shade, NT, .65, 3.3)
    s.pencil(F_, "rafter-check", "rafters", [(-1.2, 2.5), (-0.5, 2.494), (0.1, 2.503)], 3.4)
    cloud(s, F_, "rose-low", "rose-cane", [(-1.31, 0.44, .035), (-1.12, 0.4, .04), (-1.01, 0.58, .03), (-1.02, 0.86, .03), (-1.14, 1.02, .035), (-1.31, 0.92, .03), (-1.34, 0.66, .03)], 6)
    cloud(s, F_, "rose-mid", "rose-cane", [(-1.36, 0.98, .04), (-1.16, 0.94, .04), (-1.05, 1.2, .035), (-1.04, 1.55, .035), (-1.14, 1.8, .04), (-1.34, 1.74, .035), (-1.4, 1.42, .03), (-1.37, 1.15, .03)], 6.1)
    cloud(s, F_, "rose-high", "rose-cane", [(-1.5, 1.78, .04), (-1.24, 1.72, .045), (-1.02, 1.86, .04), (-1.01, 2.2, .035), (-1.1, 2.45, .035), (-1.3, 2.48, .03), (-1.52, 2.42, .04), (-1.54, 2.1, .04)], 6.2)
    cloud(s, F_, "rose-hang", "rose-crown", [(-0.82, 2.06, .03), (-0.73, 2.1, .03), (-0.735, 2.32, .03), (-0.79, 2.44, .03), (-0.835, 2.26, .025)], 6.3)
    cloud(s, F_, "rose-hang-2", "rose-crown", [(0.05, 2.14, .03), (0.14, 2.18, .03), (0.135, 2.36, .03), (0.09, 2.46, .03), (0.04, 2.3, .025)], 6.3)
    cloud(s, F_, "rose-crown", "rose-crown", [(-1.615, 2.6, .04), (-1.25, 2.56, .04), (-0.85, 2.57, .04), (-0.45, 2.58, .035), (-0.05, 2.57, .035), (0.16, 2.62, .03), (-0.1, 2.7, .035), (-0.5, 2.74, .04), (-1.0, 2.855, .05), (-1.35, 2.855, .04), (-1.615, 2.76, .04)], 6.5)
    dabs(s, F_, "sun", "rose-crown", YP, .9, 7, [(-1.3, 2.79, 0.09, 0.5), (-1.3, 1.6, 0.06, 0.9)])
    dabs(s, F_, "deep", "rose-crown", SG, .6, 7.1, [(-0.9, 2.62, 0.14, 0.4), (-0.25, 2.62, 0.1, 0.4), (-1.4, 2.62, 0.09, 0.4), (-0.77, 2.14, 0.045, 1.2), (0.1, 2.22, 0.04, 1.2)])
    dabs(s, F_, "deep-post", "rose-cane", SG, .6, 7.1, [(-1.12, 2.05, 0.1, 1.2), (-1.1, 1.26, 0.085, 1.3), (-1.08, 0.54, 0.075, 1.2), (-1.36, 2.02, 0.07, 0.8)])
    dabs(s, F_, "cool", "rose-cane", SB, .75, 7.2, [(-1.08, 1.98, 0.06, 0.9), (-1.06, 0.47, 0.05, 0.8)])
    dabs(s, F_, "cool-crown", "rose-crown", SB, .75, 7.2, [(-0.6, 2.6, 0.07, 0.4)])
    blooms(s, F_, "rose-crown", [(-1.45, 2.72), (-1.1, 2.78), (-0.7, 2.72), (-0.3, 2.66), (0.02, 2.63), (-0.78, 2.32), (-1.2, 2.64)], 0.045, 3)
    blooms(s, F_, "rose-cane", [(-1.4, 2.25), (-1.12, 2.32), (-1.3, 1.52), (-1.12, 1.46), (-1.26, 0.72)], 0.045, 2, "bloom-post")

    s.ground(P_, "ground", ROOT, [(0.6, -1.72), (1.5, -1.76), (2.26, -1.5), (2.24, -0.2), (2.34, 0.6), (2.46, -0.4), (2.48, -1.6), (2.1, -1.98), (1.2, -2.0)])
    for row, z0 in ROWS:
        for j, (n_, x) in enumerate(POSTS):
            s.wash(P_, f"plate-{row}{n_}", f"post-{row}{n_}", [(x - 0.07, z0 - 0.07, K), (x - 0.071, z0 + 0.07, K), (x + 0.07, z0 + 0.071, K), (x + 0.071, z0 - 0.07, K)], UP, .8, 0.5, role="texture", curve=False)
        s.wash(P_, f"beam-{row}", f"beam-{row}", lying(-2.0, 2.0, z0 - 0.04, z0 + 0.04, 0.006 if row == "a" else -0.005), NP, .85, 1, curve=False)
        for k, x in enumerate(xs):
            s.glaze(P_, f"blot-{row}{k}", f"beam-{row}", [(x + 0.036, z0 - 0.03), (x + 0.1 + 0.006 * (k % 3), z0 - 0.028), (x + 0.086, z0 + 0.028), (x + 0.036, z0 + 0.03)], NT, .65, 1.1)
    s.glaze(P_, "rot", "post-b1", [(-1.77, -1.22), (-1.7, -1.228), (-1.63, -1.215), (-1.66, -1.195), (-1.74, -1.195)], SE, .5, 1.2)
    for k, x in enumerate(xs):
        bow = (0.006, -0.005, 0.004, -0.006, 0.0, 0.005, -0.004, 0.006, -0.005)[k]
        if k == 4: continue
        s.wash(P_, f"rafter-{k}", "rafters", upright(x, -1.5, 1.5, 0.03, bow), NP, .85, 2, curve=False)
        s.glaze(P_, f"rafter-shade-{k}", "rafters", [(x + 0.004, -1.47), (x + 0.022, -1.475, K), (x + 0.022 + bow / 2, -0.5 + 0.12 * (k % 3), K), (x + 0.008 + bow / 2, -0.95)], NT, .65, 2.1)
    s.wash(P_, "rafter-new", "rafter-new", upright(0.0, -1.5, 1.5, 0.03, 0.003), YP, .9, 2, curve=False)
    s.glaze(P_, "rafter-new-touch", "rafter-new", [(0.004, -1.47), (0.022, -1.475, K), (0.023, -0.2, K), (0.009, -0.8)], YO, .7, 2.1)
    s.pencil(P_, "grain-new", "rafter-new", [(-0.008, 0.2), (-0.004, 0.7), (-0.01, 1.2)], 2.2)
    for j, (k, a) in enumerate(((1, -0.3), (3, 0.4), (6, 0.2))):
        s.pencil(P_, f"check-{j}", "rafters", [(xs[k] - 0.008, a), (xs[k] - 0.002, a + 0.4), (xs[k] - 0.01, a + 0.8)], 2.2)
    cloud(s, P_, "rose-leader", "rose-crown", [(0.84, -1.04, .03), (1.08, -1.12, .03), (1.27, -0.95, .03), (1.26, -0.7, .03), (1.08, -0.58, .03), (0.86, -0.6, .03), (0.83, -0.82, .03)], 6.2)
    cloud(s, P_, "rose-arms", "rose-crown", [(1.3, -0.9, .03), (1.6, -0.86, .03), (1.9, -0.8, .03), (2.09, -0.6, .04), (2.09, -0.2, .04), (2.0, 0.14, .04), (1.8, 0.1, .035), (1.7, -0.18, .03), (1.62, -0.22, .035), (1.45, -0.2, .03), (1.27, -0.4, .035), (1.25, -0.7, .03)], 6.3)
    cloud(s, P_, "rose-crown", "rose-crown", [(1.3, -1.58, .05), (1.62, -1.605, .05), (1.95, -1.6, .05), (2.105, -1.45, .05), (2.105, -1.1, .05), (2.1, -0.8, .04), (1.85, -0.78, .04), (1.55, -0.85, .04), (1.3, -0.95, .04), (1.22, -1.25, .04)], 6.5)
    dabs(s, P_, "sun", "rose-crown", YP, .9, 7, [(1.45, -1.0, 0.1, 1.0), (1.36, -0.3, 0.06, 1.3)])
    dabs(s, P_, "deep", "rose-crown", SG, .6, 7.1, [(1.92, -1.42, 0.16, 0.9), (1.98, -0.5, 0.08, 1.8), (1.5, -0.62, 0.06, 1.6), (1.06, -0.9, 0.07, 1.2), (1.5, -1.45, 0.09, 0.7)])
    dabs(s, P_, "cool", "rose-crown", SB, .75, 7.2, [(2.02, -1.5, 0.08, 0.8), (2.02, -0.66, 0.05, 1.4)])
    blooms(s, P_, "rose-crown", [(1.42, -1.25), (1.72, -1.08), (1.96, -1.2), (1.66, -1.48), (1.9, -0.3), (1.4, -0.45), (0.98, -0.78), (1.88, 0.02), (2.02, -0.85)], 0.045, 4)

    posts3(p, 0.06, 0.108, 2.32, (0.036, 0.034), neck=0.045)
    for row, _ in ROWS:
        for n_, _x in POSTS:
            bone = f"post-{row}{n_}"
            p.add(stroke(f"pin-{row}{n_}", bone, GS, UP, (0.024, 0, 0), (0.108, 0, 0), 0.024, 0.024, tone=.7),
                  slab(f"plate-{row}{n_}", bone, GS, UP, (0.016, 0.14, 0.14), (0.104, 0, 0), tone=.7, round=0.004),
                  slab(f"straps-{row}{n_}", bone, GS, UP, (0.2, 0.06, 0.01), (0.208, 0, -0.066), tone=.7, round=0.003, repeat={"count": 2, "translation": [0.0, 0.0, 0.132]}),
                  blob(f"rust-{row}{n_}", bone, GS, BS, (0.2, -0.004, -0.071), (0.05, 0.018, 0.006), role="texture", tone=.5))
    p.add(soft("rot", "post-b1", LR, NT, [(0.112, -0.008, -0.006, 0.046, 0.046, 4), (0.26, -0.012, -0.008, 0.056, 0.056, 4), (0.42, -0.014, -0.01, 0.058, 0.058, 4), (0.52, -0.02, -0.012, 0.04, 0.045, 4)], role="texture", tone=.5),
          blob("rot-core", "post-b1", LR, SE, (0.2, -0.05, -0.04), (0.08, 0.02, 0.03), role="texture", tone=.4))
    braces3(p, 0.04)
    beams3(p, beam, 0.04, beam_shade, 0.01)
    rafters3(p, xs, 4, 0.06, 0.12)
    p.add(cut("rafter-shade", "rafters", LW, NT, [(y - 2.49, z) for z, y in rounded(rafter_shade)], "yz", 3.79, 3.8, role="texture", tone=.5),
          blob("beam-moss", "beam-b", LW, SG, (0.75, 0.076, -0.01), (0.3, 0.012, 0.03), role="texture", tone=.5),
          stroke("check-0", "post-b2", LW, "graphite", (1.1, 0.02, -0.061), (1.8, 0.012, -0.062), 0.004, 0.003, role="detail", tone=.35),
          stroke("check-1", "post-b3", LW, "graphite", (1.3, -0.062, 0.02), (2.0, -0.061, 0.012), 0.004, 0.003, role="detail", tone=.35),
          stroke("check-2", "beam-b", LW, "graphite", (0.4, 0.01, -0.041), (1.8, 0.0, -0.042), 0.004, 0.003, role="detail", tone=.35),
          stroke("cane-hang", "rose-crown", RC, BS, p.s.local("rose-crown", (0.96, 2.55, -0.78)), p.s.local("rose-crown", (0.94, 2.1, -0.78)), 0.01, 0.008, role="texture", tone=.5))
    lumps(p, {"corner": ("rose-crown", (1.72, 2.7, -1.2), (0.435, 0.205, 0.455), [(10, 8, .66, .36), (58, 14, .62, .4), (112, 6, .67, .35), (165, 12, .63, .39), (222, 5, .66, .37), (275, 14, .62, .4), (328, 8, .66, .36), (40, 62, .46, .44), (200, 55, .5, .4), (300, 70, .42, .42)]), "arm-9": ("rose-crown", (1.9, 2.66, -0.3), (0.22, 0.14, 0.5), [(90, 8, .68, .3), (52, 14, .64, .32), (128, 6, .66, .3), (15, 10, .62, .36), (165, 12, .6, .36), (270, 8, .68, .3), (232, 12, .64, .32), (308, 6, .66, .3), (345, 14, .6, .36), (195, 8, .62, .34), (70, 58, .46, .4), (250, 62, .44, .42)]), "arm-8": ("rose-crown", (1.48, 2.64, -0.55), (0.24, 0.12, 0.38), [(80, 10, .66, .34), (30, 6, .63, .37), (140, 12, .64, .34), (200, 8, .62, .38), (262, 10, .67, .32), (318, 14, .62, .36), (110, 60, .45, .42), (290, 55, .46, .4)]), "leader": ("rose-crown", (1.05, 2.62, -0.85), (0.25, 0.1, 0.3), [(5, 8, .66, .35), (70, 12, .63, .37), (135, 6, .66, .34), (190, 14, .62, .38), (250, 8, .65, .35), (305, 10, .64, .36), (160, 62, .44, .42)]),
              "hang": ("rose-crown", (0.94, 2.24, -0.78), (0.075, 0.2, 0.075), [(40, 50, .6, .4), (200, 35, .58, .42), (120, -10, .62, .38), (300, -30, .6, .4), (20, -60, .56, .42)]), "hang-2": ("rose-crown", (1.9, 2.3, 0.09), (0.07, 0.17, 0.07), [(150, 55, .58, .42), (330, 30, .6, .4), (60, -15, .62, .38), (240, -40, .58, .42)]),
              "high": ("rose-cane", (1.81, 2.1, -1.28), (0.32, 0.4, 0.3), [(25, 52, .6, .42), (150, 44, .62, .4), (265, 56, .56, .44), (80, 4, .66, .36), (200, -4, .65, .37), (320, 8, .64, .38), (10, -48, .6, .4), (130, -55, .58, .42), (245, -44, .62, .4)]), "mid": ("rose-cane", (1.78, 1.37, -1.22), (0.22, 0.45, 0.21), [(60, 58, .58, .42), (210, 48, .6, .42), (330, 30, .64, .36), (120, 12, .66, .35), (250, -6, .65, .36), (20, -18, .64, .38), (160, -42, .6, .4), (300, -52, .58, .42), (75, -62, .54, .44)]), "low": ("rose-cane", (1.69, 0.71, -1.17), (0.2, 0.33, 0.2), [(110, 55, .58, .42), (290, 46, .6, .42), (30, 10, .65, .37), (170, 0, .66, .35), (240, -14, .63, .38), (350, -40, .6, .4), (100, -50, .58, .42)])},
          [("rose-crown", (1.95, 2.6, -1.42), (0.2, 0.1, 0.22)), ("rose-crown", (1.99, 2.6, -0.45), (0.13, 0.08, 0.3)), ("rose-cane", (1.98, 2.02, -1.42), (0.14, 0.16, 0.14)), ("rose-cane", (1.9, 1.28, -1.32), (0.11, 0.18, 0.1)), ("rose-cane", (1.8, 0.58, -1.26), (0.09, 0.14, 0.09)), ("rose-crown", (1.12, 2.58, -0.98), (0.12, 0.06, 0.14))],
          cool=[("rose-crown", (2.0, 2.55, -1.5), (0.13, 0.06, 0.13)), ("rose-cane", (1.84, 0.47, -1.28), (0.06, 0.06, 0.06))],
          sun=[("rose-crown", (1.45, 2.84, -1.0), (0.2, 0.05, 0.22))],
          spots=[("corner", (0.5, 0.6, -0.6)), ("corner", (-0.3, 0.8, -0.5)), ("corner", (0.6, 0.6, 0.4)), ("corner", (-0.5, 0.7, 0.4)), ("arm-9", (0.4, 0.8, 0.5)), ("arm-9", (-0.4, 0.8, -0.3)), ("arm-8", (0.3, 0.9, 0.2)), ("leader", (-0.3, 0.9, -0.3)), ("high", (0.6, 0.3, -0.7)), ("high", (-0.6, 0.4, -0.7)), ("mid", (0.5, 0.3, -0.8)), ("mid", (-0.7, 0.2, -0.6)), ("low", (0.3, 0.2, -0.9)), ("hang", (0.3, 0.3, -0.9))], mesh=(20, 11))


def s100(p):
    s = p.s
    xs = [-1.88 + 0.47 * k for k in range(9)]
    s.ground(E_, "ground", ROOT, [(-2.32, 0.0), (-0.6, 0.018), (1.2, 0.012), (2.48, 0.0), (2.54, -0.03), (0.8, -0.05), (-1.4, -0.044), (-2.28, -0.028)])
    for j, (n_, x) in enumerate(POSTS):
        bone, lean = f"post-b{n_}", (0.007, -0.006, 0.005)[j]
        s.wash(E_, f"pin-{j}", bone, [(x - 0.03, 0.0, K), (x - 0.032, 0.12, K), (x + 0.03, 0.12, K), (x + 0.032, 0.0, K)], UP, .8, 1.8, role="texture", curve=False)
        s.wash(E_, f"post-{j}", bone, upright(x, 0.11, 2.32, 0.062, lean, neck=0.04 if j == 0 else None), NP, .85, 2, curve=False)
        s.glaze(E_, f"post-shade-{j}", bone, shade(x, 0.4, 2.24, 0.008, 0.046, 0.016), NT, .65, 2.1)
    s.glaze(E_, "post-warm", "post-b2", [(-0.046, 0.2), (0.004, 0.19), (-0.01, 0.75), (-0.044, 0.6)], BP, .85, 2.1)
    s.glaze(E_, "rot", "post-b1", [(-1.74, 0.125), (-1.66, 0.125), (-1.645, 0.34), (-1.66, 0.58), (-1.7, 0.47), (-1.752, 0.55), (-1.757, 0.32)], NT, .65, 2.15)
    for n_, x0, sign in BRACES:
        s.wash(E_, f"brace-{n_}", f"brace-b{n_}", brace(x0, sign, 1.8, 0.042, 2.3, 0.006 * sign), BP, .85, 2.6, curve=False)
    s.glaze(E_, "brace-shade", "brace-b2r", brace_shade(0.06, 1, 1.8, 0.042, 0.055), BS, .65, 2.7)
    s.glaze(E_, "brace-shade-1", "brace-b1", brace_shade(-1.64, 1, 1.8, 0.042, 0.055), BS, .65, 2.7)
    beam = [(-2.0, 2.365, K), (-2.003, 2.46, K), (-0.4, 2.468), (2.003, 2.46, K), (2.0, 2.365, K), (1.9, 2.3, K), (0.2, 2.293), (-1.9, 2.3, K)]
    beam_shade = [(0.4, 2.316), (1.88, 2.316, K), (1.98, 2.374, K), (1.3, 2.362), (0.8, 2.34)]
    s.wash(E_, "beam", "beam-b", beam, NP, .85, 3, curve=False)
    s.glaze(E_, "beam-shade", "beam-b", beam_shade, NT, .65, 3.1)
    s.pencil(E_, "beam-check", "beam-b", [(-1.5, 2.39), (-0.8, 2.38), (-0.1, 2.392)], 3.2)
    s.pencil(E_, "post-check", "post-b2", [(-0.02, 1.0), (-0.01, 1.4), (-0.022, 1.75)], 2.5)
    for k, x in enumerate(xs):
        if k == 4: continue
        s.wash(E_, f"rafter-{k}", "rafters", [(x - 0.034, 2.43, K), (x - 0.035, 2.552, K), (x + 0.034, 2.554, K), (x + 0.035, 2.43, K)], NT, .6, 4, role="texture", curve=False)
    s.wash(E_, "rafter-new", "rafter-new", [(-0.036, 2.43, K), (-0.037, 2.553, K), (0.036, 2.552, K), (0.037, 2.43, K)], YP, .9, 4, curve=False)
    canes(p, 0.016, [(1.8, 0.02, -1.19), (1.6, 0.55, -1.24), (1.79, 1.1, -1.06), (1.63, 1.7, -1.24), (1.74, 2.48, -1.24)], [(1.82, 0.02, -1.2), (1.86, 0.8, -1.3), (1.98, 2.1, -1.26), (2.03, 2.48, -1.2)])
    cloud(s, E_, "rose-low", "rose-cane", [(1.56, 0.5, .045), (1.82, 0.44, .05), (1.92, 0.8, .045), (1.9, 1.25, .045), (1.72, 1.5, .04), (1.54, 1.3, .04), (1.52, 0.9, .04)], 6)
    cloud(s, E_, "rose-high", "rose-cane", [(1.55, 1.8, .05), (1.82, 1.74, .05), (2.06, 1.92, .045), (2.085, 2.3, .045), (1.8, 2.47, .04), (1.54, 2.38, .045), (1.5, 2.1, .04)], 6.2)
    cloud(s, E_, "rose-hang", "rose-crown", [(0.9, 2.06, .04), (1.0, 2.14, .035), (0.98, 2.42, .035), (0.88, 2.28, .035)], 6.3)
    cloud(s, E_, "rose-crown", "rose-crown", [(0.8, 2.57, .04), (1.15, 2.54, .05), (1.55, 2.52, .055), (2.1, 2.52, .045), (2.11, 2.75, .045), (1.95, 2.85, .055), (1.55, 2.85, .05), (1.2, 2.74, .045), (0.82, 2.66, .035)], 6.5)
    dabs(s, E_, "sun", "rose-crown", YP, .9, 7, [(1.4, 2.76, 0.1, 0.5)])
    dabs(s, E_, "deep", "rose-crown", SG, .6, 7.1, [(1.9, 2.6, 0.16, 0.5), (1.25, 2.58, 0.1, 0.45)])
    touch(s, E_, "deep-post-0", "rose-cane", [(1.84, 1.8, .04), (2.04, 1.92, .05), (2.1, 2.2, .04), (1.98, 2.3, -.03), (1.9, 2.05, -.03)], SG, .6, 7.1)
    touch(s, E_, "deep-post-1", "rose-cane", [(1.78, 0.5, .04), (1.92, 0.72, .05), (1.94, 1.1, .04), (1.86, 1.34, -.03), (1.82, 0.9, -.03)], SG, .6, 7.1)
    dabs(s, E_, "cool", "rose-cane", SB, .75, 7.2, [(1.98, 1.96, 0.07, 0.9)])
    blooms(s, E_, "rose-crown", [(1.3, 2.7), (1.7, 2.76), (2.0, 2.68), (0.95, 2.62)], 0.055, 2)
    blooms(s, E_, "rose-cane", [(1.64, 2.2), (1.7, 1.2)], 0.055, 1, "bloom-post")

    s.ground(F_, "ground", ROOT, [(-1.98, 0.0), (-0.4, 0.018), (0.9, 0.012), (1.88, 0.0), (1.94, -0.03), (0.5, -0.05), (-1.0, -0.044), (-1.92, -0.028)])
    for j, (row, z0) in enumerate(ROWS):
        bone, lean = f"post-{row}3", (0.006, -0.007)[j]
        s.wash(F_, f"pin-{j}", bone, [(z0 - 0.03, 0.0, K), (z0 - 0.032, 0.12, K), (z0 + 0.03, 0.12, K), (z0 + 0.032, 0.0, K)], UP, .8, 1.8, role="texture", curve=False)
        s.wash(F_, f"post-{j}", bone, upright(z0, 0.11, 2.32, 0.062, lean), NP, .85, 2, curve=False)
        s.glaze(F_, f"post-shade-{j}", bone, shade(z0, 0.34, 2.24, 0.008, 0.046, 0.016), NT, .65, 2.1)
        s.wash(F_, f"beam-{row}", f"beam-{row}", [(z0 - 0.042, 2.3, K), (z0 - 0.043, 2.46, K), (z0 + 0.042, 2.462, K), (z0 + 0.043, 2.3, K)], NT, .6, 4, role="texture", curve=False)
    s.glaze(F_, "post-warm", "post-a3", [(1.104, 0.2), (1.154, 0.19), (1.14, 0.75), (1.106, 0.6)], BP, .85, 2.1)
    rafter = [(-1.5, 2.49, K), (-1.503, 2.552, K), (0.2, 2.56), (1.503, 2.552, K), (1.5, 2.49, K), (1.44, 2.43, K), (-0.2, 2.424), (-1.44, 2.43, K)]
    rafter_shade = [(0.3, 2.444), (1.42, 2.444, K), (1.48, 2.5, K), (0.9, 2.498), (0.55, 2.474)]
    s.wash(F_, "rafter-new", "rafter-new", rafter, YP, .9, 3, curve=False)
    for i in range(3): s.glaze(F_, f"rafter-paper{i}", "rafters", rafter, "paper", .95, 3.1 + 0.01 * i, curve=False)
    s.wash(F_, "rafter", "rafters", rafter, NP, .85, 3.2, curve=False)
    s.glaze(F_, "rafter-shade", "rafters", rafter_shade, NT, .65, 3.3)
    s.pencil(F_, "rafter-check", "rafters", [(-1.1, 2.5), (-0.4, 2.492), (0.2, 2.504)], 3.4)
    cloud(s, F_, "rose-low", "rose-cane", [(-1.36, 0.5, .045), (-1.1, 0.44, .045), (-1.0, 0.8, .04), (-1.02, 1.25, .04), (-1.2, 1.5, .04), (-1.38, 1.3, .04), (-1.39, 0.9, .04)], 6)
    cloud(s, F_, "rose-high", "rose-cane", [(-1.5, 1.8, .05), (-1.22, 1.74, .05), (-1.02, 1.94, .04), (-1.03, 2.3, .04), (-1.3, 2.47, .04), (-1.53, 2.38, .045), (-1.55, 2.1, .045)], 6.2)
    cloud(s, F_, "rose-hang", "rose-crown", [(-0.83, 2.08, .035), (-0.72, 2.14, .035), (-0.74, 2.44, .035), (-0.84, 2.28, .03)], 6.3)
    cloud(s, F_, "rose-crown", "rose-crown", [(-1.61, 2.6, .045), (-1.1, 2.56, .05), (-0.55, 2.57, .045), (-0.02, 2.57, .04), (0.15, 2.63, .035), (-0.3, 2.72, .045), (-0.95, 2.85, .055), (-1.38, 2.85, .045), (-1.61, 2.76, .045)], 6.5)
    dabs(s, F_, "sun", "rose-crown", YP, .9, 7, [(-1.3, 2.78, 0.1, 0.5)])
    dabs(s, F_, "deep", "rose-crown", SG, .6, 7.1, [(-0.8, 2.63, 0.17, 0.4), (-0.1, 2.62, 0.09, 0.45)])
    touch(s, F_, "deep-post-0", "rose-cane", [(-1.24, 1.8, .04), (-1.04, 1.94, .04), (-1.0, 2.22, .04), (-1.12, 2.3, -.03), (-1.18, 2.05, -.03)], SG, .6, 7.1)
    touch(s, F_, "deep-post-1", "rose-cane", [(-1.14, 0.5, .04), (-1.0, 0.74, .04), (-0.99, 1.1, .04), (-1.08, 1.34, -.03), (-1.1, 0.9, -.03)], SG, .6, 7.1)
    dabs(s, F_, "cool", "rose-cane", SB, .75, 7.2, [(-1.08, 1.96, 0.07, 0.9)])
    blooms(s, F_, "rose-crown", [(-1.4, 2.72), (-0.95, 2.76), (-0.45, 2.68), (0.02, 2.63)], 0.055, 2)
    blooms(s, F_, "rose-cane", [(-1.38, 2.2), (-1.26, 1.15)], 0.055, 1, "bloom-post")

    s.ground(P_, "ground", ROOT, [(0.7, -1.74), (1.6, -1.78), (2.28, -1.45), (2.26, 0.0), (2.4, 0.5), (2.52, -0.6), (2.5, -1.7), (2.0, -2.04), (1.2, -2.02)])
    for row, z0 in ROWS:
        s.wash(P_, f"beam-{row}", f"beam-{row}", lying(-2.0, 2.0, z0 - 0.042, z0 + 0.042, 0.008 if row == "a" else -0.007), NP, .85, 1, curve=False)
    for k, x in enumerate(xs):
        s.glaze(P_, f"blot-{k}", "beam-b", [(x + 0.04, -1.182), (x + 0.13 + 0.008 * (k % 3), -1.18), (x + 0.11, -1.12), (x + 0.04, -1.118)], NT, .65, 1.1)
        if k % 2 == 0: s.glaze(P_, f"blot-a{k}", "beam-a", [(x + 0.04, 1.118), (x + 0.12, 1.12), (x + 0.1, 1.18), (x + 0.04, 1.182)], NT, .65, 1.1)
    for k, x in enumerate(xs):
        bow = (0.008, -0.007, 0.006, -0.008, 0.0, 0.007, -0.006, 0.008, -0.007)[k]
        if k != 4: s.wash(P_, f"rafter-{k}", "rafters", upright(x, -1.5, 1.5, 0.033, bow), NP, .7, 2, role="texture", curve=False)
    s.wash(P_, "rafter-new", "rafter-new", upright(0.0, -1.5, 1.5, 0.036, 0.004), YP, .9, 2, curve=False)
    s.pencil(P_, "rafter-line-0", "rafters", [(-1.846, -1.48), (-1.84, -0.4), (-1.846, 0.7)], 2.2)
    s.pencil(P_, "rafter-line-1", "rafters", [(-0.436, -0.9), (-0.43, 0.2), (-0.437, 1.46)], 2.2)
    s.pencil(P_, "rafter-line-2", "rafters", [(0.505, -1.48), (0.51, -0.5), (0.504, 0.4)], 2.2)
    cloud(s, P_, "rose-leader", "rose-crown", [(0.83, -1.02, .035), (1.12, -1.12, .035), (1.27, -0.85, .035), (1.1, -0.58, .035), (0.84, -0.62, .03)], 6.2)
    cloud(s, P_, "rose-arms", "rose-crown", [(1.28, -0.9, .035), (1.7, -0.84, .035), (2.06, -0.78, .04), (2.075, -0.3, .045), (1.97, 0.12, .04), (1.76, 0.04, .04), (1.68, -0.2, .035), (1.45, -0.18, .035), (1.26, -0.45, .035)], 6.3)
    cloud(s, P_, "rose-crown", "rose-crown", [(1.3, -1.57, .055), (1.75, -1.6, .055), (2.1, -1.45, .055), (2.1, -0.95, .05), (1.75, -0.78, .045), (1.3, -0.92, .045), (1.22, -1.25, .045)], 6.5)
    dabs(s, P_, "sun", "rose-crown", YP, .9, 7, [(1.45, -1.0, 0.11, 1.0)])
    dabs(s, P_, "deep", "rose-crown", SG, .6, 7.1, [(1.9, -1.4, 0.18, 0.9), (1.97, -0.45, 0.09, 1.8), (1.5, -0.6, 0.07, 1.5)])
    dabs(s, P_, "cool", "rose-crown", SB, .75, 7.2, [(2.0, -1.5, 0.09, 0.8)])
    blooms(s, P_, "rose-crown", [(1.42, -1.25), (1.75, -1.1), (1.9, -0.25), (1.4, -0.45), (0.98, -0.8)], 0.055, 2)

    posts3(p, 0.062, 0.11, 2.32, (0.036, 0.038), neck=0.042)
    for row, _ in ROWS:
        for n_, _x in POSTS:
            p.add(stroke(f"pin-{row}{n_}", f"post-{row}{n_}", GS, UP, (0.03, 0, 0), (0.1, 0, 0), 0.03, 0.03, tone=.7),
                  slab(f"plate-{row}{n_}", f"post-{row}{n_}", GS, UP, (0.024, 0.15, 0.15), (0.104, 0, 0), tone=.7, round=0.006))
    p.add(soft("rot", "post-b1", LR, NT, [(0.118, -0.01, -0.008, 0.044, 0.044, 4), (0.3, -0.014, -0.01, 0.058, 0.058, 4), (0.56, -0.02, -0.012, 0.042, 0.046, 4)], role="texture", tone=.5))
    braces3(p, 0.042)
    beams3(p, beam, 0.042, beam_shade, 0.016)
    rafters3(p, xs, 4, 0.068, 0.122, ends=0.012)
    p.add(cut("rafter-shade", "rafters", LW, NT, [(y - 2.49, z) for z, y in rounded(rafter_shade)], "yz", 3.794, 3.81, role="texture", tone=.5),
          stroke("check", "beam-b", LW, "graphite", (0.5, 0.01, -0.043), (1.9, 0.0, -0.044), 0.007, 0.005, role="detail", tone=.35))
    lumps(p, {"corner": ("rose-crown", (1.72, 2.7, -1.2), (0.435, 0.205, 0.455), [(20, 10, .66, .38), (85, 14, .62, .42), (150, 6, .66, .38), (215, 12, .63, .4), (280, 8, .66, .38), (340, 14, .62, .42), (120, 60, .46, .46), (300, 62, .44, .46)]), "arm-9": ("rose-crown", (1.9, 2.66, -0.32), (0.22, 0.14, 0.48), [(90, 8, .67, .32), (45, 12, .63, .36), (135, 6, .64, .34), (0, 10, .6, .4), (180, 12, .6, .4), (270, 8, .67, .32), (225, 12, .63, .36), (315, 6, .64, .34), (80, 60, .44, .44)]), "arm-8": ("rose-crown", (1.48, 2.64, -0.55), (0.24, 0.12, 0.38), [(75, 10, .65, .37), (150, 8, .63, .38), (215, 12, .62, .4), (275, 8, .66, .36), (335, 12, .62, .4), (20, 58, .45, .44)]), "leader": ("rose-crown", (1.05, 2.62, -0.85), (0.25, 0.1, 0.3), [(15, 10, .65, .38), (95, 8, .64, .38), (170, 12, .63, .4), (245, 8, .65, .38), (315, 12, .63, .4)]),
              "hang": ("rose-crown", (0.94, 2.26, -0.78), (0.085, 0.2, 0.085), [(60, 45, .6, .42), (220, 20, .6, .42), (130, -30, .6, .42), (320, -50, .58, .42)]), "high": ("rose-cane", (1.82, 2.12, -1.28), (0.31, 0.38, 0.31), [(40, 50, .6, .44), (170, 44, .6, .44), (290, 52, .58, .44), (100, 0, .65, .38), (230, 6, .64, .4), (350, -4, .65, .38), (60, -50, .58, .44), (200, -48, .6, .42)]), "mid": ("rose-cane", (1.76, 1.26, -1.22), (0.2, 0.3, 0.2), [(90, 50, .58, .44), (250, 40, .6, .44), (10, 0, .65, .38), (150, -8, .64, .4), (280, -20, .63, .4), (60, -55, .56, .44)]), "low": ("rose-cane", (1.72, 0.76, -1.18), (0.21, 0.34, 0.2), [(140, 52, .58, .44), (320, 44, .6, .44), (50, 6, .65, .38), (200, -4, .64, .4), (300, -30, .62, .4), (110, -52, .58, .44)])},
          [("rose-crown", (1.94, 2.6, -1.42), (0.21, 0.11, 0.23)), ("rose-crown", (1.98, 2.6, -0.45), (0.14, 0.09, 0.3)), ("rose-cane", (1.97, 2.0, -1.42), (0.15, 0.18, 0.16)), ("rose-cane", (1.84, 0.78, -1.28), (0.12, 0.22, 0.11))],
          cool=[("rose-crown", (2.0, 2.55, -1.5), (0.14, 0.07, 0.14))], sun=[("rose-crown", (1.45, 2.84, -1.0), (0.2, 0.05, 0.22))],
          spots=[("corner", (0.5, 0.6, -0.6)), ("corner", (-0.4, 0.8, -0.4)), ("corner", (0.5, 0.7, 0.4)), ("arm-9", (0.4, 0.8, 0.4)), ("arm-8", (0.3, 0.9, 0.2)), ("leader", (-0.3, 0.9, -0.3)), ("high", (0.6, 0.3, -0.7)), ("low", (0.4, 0.3, -0.8))], bloom=0.055, mesh=(18, 10))


def comb(posts, foot, half, top, low, braces, hi):
    """🪮 Posts, beam and filled knee braces as one outline: `posts` (x, lean), braces (reach, half) spring from the post faces."""
    reach, h = braces
    first, last = posts[0][0], posts[-1][0]
    out = [(-2.0, low + 0.06, K), (-2.0, hi, K), ((first + last) / 2, hi + 0.008), (2.0, hi, K), (2.0, low + 0.06, K), (1.9, low, K)]
    for i in range(len(posts) - 1, -1, -1):
        x, lean = posts[i]
        right = [(x + half, low, K)] if i == len(posts) - 1 else [(x + half + reach + h, low, K), (x + half, low - reach - h, K)]
        left = [(x - half, low, K)] if i == 0 else [(x - half, low - reach - h, K), (x - half - reach - h, low, K)]
        out += right + [(x + half + lean, (foot + low) / 2 - 0.3), (x + half, foot, K), (x - half, foot, K), (x - half + lean, (foot + low) / 2 - 0.3)] + left
    return out + [(-1.9, low, K)]


def gaps(posts, half, low, braces, inset):
    """🔺 The paper triangles between post, beam and knee brace."""
    reach, h = braces
    out = []
    for i, (x, _) in enumerate(posts):
        for sign in ((1,) if i == 0 else (-1,) if i == len(posts) - 1 else (-1, 1)):
            face = x + sign * (half + inset)
            out.append([(face, low - reach + h + inset * 2, K), (face, low - inset, K), (x + sign * (half + reach - h - inset * 2), low - inset, K)])
    return out


def s200(p):
    s = p.s
    xs = [-1.88 + 0.6267 * k for k in range(7)]
    posts = ((-1.7, 0.01), (0.0, -0.008), (1.7, 0.008))
    s.ground(E_, "ground", ROOT, [(-2.35, 0.0), (-0.4, 0.03), (1.4, 0.024), (2.5, 0.0), (2.62, -0.06), (0.8, -0.1), (-1.6, -0.09), (-2.3, -0.05)])
    for j, (x, _) in enumerate(posts):
        s.wash(E_, f"pin-{j}", f"post-b{j + 1}", [(x - 0.03, 0.0, K), (x - 0.03, 0.13, K), (x + 0.03, 0.13, K), (x + 0.03, 0.0, K)], UP, .8, 1.8, role="texture", curve=False)
    s.wash(E_, "frame", "beam-b", comb(posts, 0.11, 0.065, 2.3, 2.3, (0.5, 0.07), 2.46), NP, .85, 2, curve=False, holes=gaps(posts, 0.065, 2.3, (0.5, 0.07), 0.012))
    s.glaze(E_, "frame-shade", "beam-b", [(1.71, 0.2, K), (1.752, 0.2, K), (1.752, 2.3, K), (1.9, 2.312, K), (1.98, 2.375, K), (1.2, 2.365), (0.5, 2.34), (1.0, 2.318), (1.6, 2.31), (1.7, 1.3)], NT, .65, 2.1)
    s.glaze(E_, "frame-shade-mid", "post-b2", [(0.012, 0.2), (0.05, 0.19, K), (0.05, 1.7, K), (0.026, 1.0)], NT, .65, 2.1)
    s.glaze(E_, "braces-warm", "brace-b2l", [(-0.58, 2.27, K), (-0.3, 1.99), (-0.08, 1.78, K), (0.08, 1.78, K), (0.3, 2.0), (0.58, 2.27, K), (0.46, 2.285, K), (0.0, 1.9, K), (-0.46, 2.285, K)], BP, .8, 2.05)
    s.glaze(E_, "rot", "post-b1", [(-1.76, 0.13), (-1.64, 0.13), (-1.642, 0.6), (-1.7, 0.5), (-1.762, 0.62)], NT, .65, 2.15)
    for k, x in enumerate(xs):
        if k != 3: s.wash(E_, f"rafter-{k}", "rafters", [(x - 0.04, 2.43, K), (x - 0.041, 2.552, K), (x + 0.04, 2.554, K), (x + 0.041, 2.43, K)], NT, .6, 4, role="texture", curve=False)
    s.wash(E_, "rafter-new", "rafter-new", [(-0.045, 2.43, K), (-0.046, 2.555, K), (0.045, 2.554, K), (0.046, 2.43, K)], YO, .75, 4, role="texture", curve=False)
    canes(p, 0.03, [(1.8, 0.035, -1.19), (1.6, 0.6, -1.25), (1.8, 1.2, -1.05), (1.64, 1.8, -1.25), (1.76, 2.46, -1.24)])
    cloud(s, E_, "rose-post", "rose-cane", [(1.6, 0.62, .07), (1.86, 0.66, .08), (1.9, 1.08, .1), (1.98, 1.5, .08), (2.03, 1.9, .09), (2.02, 2.36, .06), (1.76, 2.44, .07), (1.56, 2.2, .08), (1.62, 1.72, .07), (1.58, 1.3, .08), (1.6, 0.95, .06)], 6)
    cloud(s, E_, "rose-crown", "rose-crown", [(0.84, 2.57, .05), (1.2, 2.56, .07), (1.62, 2.58, .08), (2.07, 2.56, .085), (2.06, 2.8, .07), (1.8, 2.835, .07), (1.45, 2.75, .06), (1.15, 2.7, .05), (0.84, 2.66, .04)], 6.5)
    cloud(s, E_, "rose-hang", "rose-crown", [(0.87, 2.1, .04), (1.02, 2.14, .04), (1.0, 2.46, .04), (0.88, 2.4, .035)], 6.3, role="texture")
    touch(s, E_, "deep", "rose-crown", [(1.62, 2.56, .05), (1.95, 2.54, .06), (2.1, 2.66, .04), (1.86, 2.68, -.03), (1.7, 2.63, -.02)], SG, .6, 7.1)
    touch(s, E_, "deep-post", "rose-cane", [(1.86, 0.72, .05), (1.94, 1.1, .06), (2.02, 1.52, .05), (2.06, 1.95, .05), (1.96, 2.2, -.04), (1.9, 1.7, -.04), (1.86, 1.25, -.03)], SG, .6, 7.1)
    blooms(s, E_, "rose-crown", [(1.3, 2.7), (1.75, 2.74)], 0.07)
    blooms(s, E_, "rose-cane", [(1.66, 1.9)], 0.07, 0, "bloom-post")

    s.ground(F_, "ground", ROOT, [(-2.0, 0.0), (-0.3, 0.03), (1.0, 0.024), (1.9, 0.0), (2.0, -0.06), (0.4, -0.1), (-1.2, -0.09), (-1.94, -0.05)])
    for j, (row, z0) in enumerate(ROWS):
        s.wash(F_, f"pin-{j}", f"post-{row}3", [(z0 - 0.03, 0.0, K), (z0 - 0.03, 0.13, K), (z0 + 0.03, 0.13, K), (z0 + 0.03, 0.0, K)], UP, .8, 1.8, role="texture", curve=False)
    portal = [(-1.5, 2.44, K), (-1.5, 2.552, K), (0.0, 2.562), (1.5, 2.552, K), (1.5, 2.44, K), (1.215, 2.43, K), (1.222, 1.2), (1.215, 0.11, K), (1.085, 0.11, K), (1.08, 1.2), (1.085, 2.43, K), (0.0, 2.424), (-1.085, 2.43, K), (-1.078, 1.2), (-1.085, 0.11, K), (-1.215, 0.11, K), (-1.208, 1.2), (-1.215, 2.43, K)]
    s.wash(F_, "rafter-new", "rafter-new", [(-1.5, 2.44, K), (-1.5, 2.552, K), (1.5, 2.552, K), (1.5, 2.44, K)], YO, .75, 1.5, role="texture", curve=False)
    for i in range(3): s.glaze(F_, f"frame-paper{i}", "rafters", portal[:5], "paper", .95, 1.6 + 0.01 * i, curve=False)
    s.wash(F_, "frame", "rafters", portal, NP, .85, 2, curve=False)
    s.glaze(F_, "frame-shade", "rafters", [(1.16, 0.2, K), (1.205, 0.2, K), (1.205, 2.43, K), (1.44, 2.445, K), (1.485, 2.5, K), (0.9, 2.5), (0.3, 2.47), (0.8, 2.44), (1.15, 2.42), (1.168, 1.3)], NT, .65, 2.1)
    s.glaze(F_, "frame-shade-far", "post-b3", [(-1.14, 0.2), (-1.096, 0.19, K), (-1.096, 1.9, K), (-1.125, 1.0)], NT, .65, 2.1)
    for row, z0 in ROWS:
        s.wash(F_, f"beam-{row}", f"beam-{row}", [(z0 - 0.05, 2.3, K), (z0 - 0.05, 2.46, K), (z0 + 0.05, 2.46, K), (z0 + 0.05, 2.3, K)], NT, .6, 4, role="texture", curve=False)
    cloud(s, F_, "rose-post", "rose-cane", [(-1.34, 0.62, .07), (-1.08, 0.68, .08), (-1.02, 1.1, .08), (-1.12, 1.5, .09), (-1.06, 1.9, .08), (-1.04, 2.36, .06), (-1.32, 2.44, .07), (-1.5, 2.2, .08), (-1.46, 1.72, .07), (-1.4, 1.3, .08), (-1.36, 0.95, .06)], 6)
    cloud(s, F_, "rose-crown", "rose-crown", [(-1.585, 2.6, .07), (-1.2, 2.56, .07), (-0.75, 2.58, .07), (-0.3, 2.57, .06), (0.1, 2.6, .05), (-0.2, 2.7, .05), (-0.7, 2.74, .06), (-1.1, 2.835, .07), (-1.45, 2.82, .07)], 6.5)
    cloud(s, F_, "rose-hang", "rose-crown", [(-0.85, 2.1, .04), (-0.7, 2.14, .04), (-0.72, 2.46, .04), (-0.84, 2.4, .035)], 6.3, role="texture")
    touch(s, F_, "deep", "rose-crown", [(-1.0, 2.58, .05), (-0.6, 2.59, .05), (-0.2, 2.59, .04), (-0.5, 2.68, -.03), (-0.85, 2.66, -.02)], SG, .6, 7.1)
    touch(s, F_, "deep-post", "rose-cane", [(-1.14, 0.74, .05), (-1.06, 1.1, .05), (-1.14, 1.5, .05), (-1.08, 1.95, .05), (-1.14, 2.2, -.04), (-1.2, 1.7, -.04), (-1.16, 1.25, -.03)], SG, .6, 7.1)
    blooms(s, F_, "rose-crown", [(-1.3, 2.72), (-0.4, 2.67)], 0.07)
    blooms(s, F_, "rose-cane", [(-1.36, 1.9)], 0.07, 0, "bloom-post")

    s.ground(P_, "ground", ROOT, [(0.8, -1.76), (1.7, -1.8), (2.3, -1.4), (2.28, 0.1), (2.5, 0.5), (2.6, -0.8), (2.5, -1.8), (1.9, -2.1)])
    for row, z0 in ROWS:
        s.wash(P_, f"beam-{row}", f"beam-{row}", lying(-2.0, 2.0, z0 - 0.05, z0 + 0.05, 0.012 if row == "a" else -0.01), NP, .85, 1, curve=False)
    s.glaze(P_, "beam-shade", "beam-b", [(0.2, -1.19), (1.97, -1.192, K), (1.97, -1.13, K), (1.2, -1.14), (0.6, -1.165)], NT, .65, 1.1)
    for k, x in enumerate(xs):
        bow = (0.012, -0.01, 0.008, 0.0, -0.012, 0.01, -0.008)[k]
        if k != 3: s.wash(P_, f"rafter-{k}", "rafters", upright(x, -1.5, 1.5, 0.04, bow), NP, .7, 2, role="texture", curve=False)
    s.wash(P_, "rafter-new", "rafter-new", upright(0.0, -1.5, 1.5, 0.045, 0.006), YO, .75, 2, role="texture", curve=False)
    s.pencil(P_, "rafter-line", "rafters", [(-1.838, -1.48), (-1.83, -0.2), (-1.84, 1.0)], 2.2)
    cloud(s, P_, "rose-leader", "rose-crown", [(0.85, -0.72, .05), (1.2, -0.86, .05), (1.56, -0.74, .05), (1.5, -0.42, .05), (1.1, -0.38, .05), (0.85, -0.5, .04)], 6.3)
    cloud(s, P_, "rose-arm", "rose-crown", [(1.73, -0.8, .05), (2.06, -0.8, .05), (2.06, -0.3, .05), (1.98, 0.1, .04), (1.76, 0.0, .05), (1.72, -0.4, .04)], 6.4)
    cloud(s, P_, "rose-crown", "rose-crown", [(1.3, -1.56, .06), (1.8, -1.595, .06), (2.095, -1.4, .06), (2.09, -0.95, .05), (1.7, -0.8, .05), (1.28, -0.95, .05)], 6.5)
    touch(s, P_, "deep", "rose-crown", [(1.55, -1.56, .05), (1.9, -1.58, .06), (2.1, -1.36, .05), (2.08, -1.0, .04), (1.9, -1.2, -.04), (1.7, -1.38, -.03)], SG, .6, 7.1)
    touch(s, P_, "deep-arm", "rose-crown", [(1.96, -0.74, .04), (2.07, -0.45, .04), (2.03, -0.1, .03), (1.95, -0.4, -.03)], SG, .6, 7.1)
    blooms(s, P_, "rose-crown", [(1.45, -1.2), (1.85, -0.2), (1.1, -0.8)], 0.07)

    posts3(p, 0.065, 0.11, 2.32, (0.036, 0.046))
    for row, _ in ROWS:
        for n_, _x in POSTS:
            p.add(stroke(f"pin-{row}{n_}", f"post-{row}{n_}", GS, UP, (0.03, 0, 0), (0.13, 0, 0), 0.03, 0.03, tone=.7))
    p.add(soft("rot", "post-b1", LR, NT, [(0.12, -0.012, -0.01, 0.06, 0.06, 4), (0.35, -0.016, -0.012, 0.068, 0.068, 4), (0.6, -0.02, -0.014, 0.05, 0.054, 4)], role="texture", tone=.5))
    braces3(p, 0.05)
    beam = [(-2.0, 2.36, K), (-2.0, 2.46, K), (0.0, 2.468), (2.0, 2.46, K), (2.0, 2.36, K), (1.9, 2.3, K), (-1.9, 2.3, K)]
    beams3(p, beam, 0.05, [(0.5, 2.318), (1.88, 2.318, K), (1.975, 2.375, K), (1.2, 2.365), (0.8, 2.345)], 0.025)
    rafters3(p, xs, 3, 0.08, 0.122, ends=0.02)
    for shapes in s.views.values():
        for shape in shapes:
            if shape["role"] == "detail": shape["penMm"] = 0.13
    lumps(p, {"corner": ("rose-crown", (1.78, 2.72, -1.28), (0.375, 0.185, 0.375), [(30, 12, .65, .42), (120, 8, .64, .42), (210, 14, .62, .44), (300, 8, .65, .42), (160, 62, .42, .48)]), "inner": ("rose-crown", (1.42, 2.67, -0.95), (0.3, 0.14, 0.32), [(70, 10, .64, .42), (160, 12, .62, .44), (250, 8, .64, .42), (340, 12, .62, .44)]), "arm": ("rose-crown", (1.9, 2.65, -0.36), (0.21, 0.12, 0.5), [(90, 8, .66, .36), (40, 12, .62, .4), (140, 8, .62, .4), (270, 8, .66, .36), (220, 12, .62, .4), (320, 8, .62, .4)]), "leader": ("rose-crown", (1.2, 2.63, -0.62), (0.4, 0.1, 0.28), [(0, 8, .66, .36), (50, 12, .62, .4), (130, 8, .62, .4), (180, 10, .66, .36), (230, 12, .62, .4), (310, 8, .62, .4)]),
              "hang": ("rose-crown", (0.95, 2.3, -0.78), (0.1, 0.2, 0.1), [(80, 40, .6, .44), (250, -10, .6, .44), (20, -50, .58, .44)]), "high": ("rose-cane", (1.8, 2.14, -1.27), (0.3, 0.33, 0.3), [(50, 46, .6, .46), (200, 40, .6, .46), (320, 10, .64, .42), (120, -8, .64, .42), (240, -46, .58, .46)]), "mid": ("rose-cane", (1.84, 1.55, -1.3), (0.22, 0.38, 0.22), [(120, 50, .58, .46), (300, 36, .6, .46), (30, -4, .64, .42), (190, -14, .64, .42), (330, -50, .58, .46)]), "low": ("rose-cane", (1.74, 0.97, -1.2), (0.2, 0.42, 0.2), [(20, 52, .58, .46), (200, 40, .6, .46), (100, 0, .64, .42), (280, -12, .64, .42), (150, -52, .58, .46)])},
          [("rose-crown", (1.96, 2.63, -1.44), (0.19, 0.1, 0.21)), ("rose-cane", (1.97, 1.95, -1.42), (0.15, 0.22, 0.16)), ("rose-cane", (1.95, 1.4, -1.4), (0.13, 0.26, 0.14)), ("rose-crown", (2.0, 2.6, -0.5), (0.12, 0.08, 0.28))],
          spots=[("corner", (0.5, 0.4, -0.6)), ("corner", (-0.6, 0.5, 0.3)), ("arm", (0.4, 0.6, 0.5)), ("mid", (0.5, 0.4, -0.75))], bloom=0.07, mesh=(16, 9))


def s500(p):
    s = p.s
    xs = [-1.88 + 0.94 * k for k in range(5)]
    posts = ((-1.7, 0.012), (0.0, -0.01), (1.7, 0.01))
    s.ground(E_, "ground", ROOT, [(-2.4, 0.0), (0.2, 0.05), (2.55, 0.0), (2.75, -0.14), (0.5, -0.22), (-2.3, -0.13)])
    s.wash(E_, "frame", "beam-b", comb(posts, 0.0, 0.075, 2.3, 2.28, (0.45, 0.1), 2.5), NP, .85, 2, curve=False)
    s.glaze(E_, "frame-drop", "beam-b", [(0.5, 2.3), (1.3, 2.29), (1.96, 2.31, K), (1.96, 2.44, K), (1.0, 2.42)], NT, .65, 2.1)
    s.glaze(E_, "post-drop", "post-b2", [(0.0, 0.1), (0.06, 0.1, K), (0.06, 1.7, K), (0.02, 0.9)], NT, .65, 2.1)
    s.wash(E_, "rafter-new", "rafter-new", [(-0.085, 2.4, K), (-0.09, 2.6, K), (0.085, 2.6, K), (0.09, 2.4, K)], YO, .75, 4, role="texture", curve=False)
    cloud(s, E_, "rose-post", "rose-cane", [(1.58, 0.5, .1), (1.9, 0.56, .12), (1.9, 1.4, .14), (2.0, 2.3, .08), (1.6, 2.36, .1), (1.6, 1.45, .1)], 6, role="texture")
    cloud(s, E_, "rose-crown", "rose-crown", [(0.9, 2.56, .08), (1.5, 2.52, .1), (2.06, 2.56, .095), (1.95, 2.81, .095), (1.3, 2.74, .08)], 6.5, role="texture")
    touch(s, E_, "deep", "rose-cane", [(1.86, 0.7, .08), (1.95, 1.4, .09), (2.02, 2.2, .06), (1.9, 1.9, -.05), (1.84, 1.2, -.05)], SG, .6, 7.1)
    blooms(s, E_, "rose-crown", [(1.5, 2.66)], 0.1)

    s.ground(F_, "ground", ROOT, [(-2.05, 0.0), (0.0, 0.05), (1.95, 0.0), (2.15, -0.14), (0.3, -0.22), (-1.95, -0.13)])
    portal = [(-1.5, 2.3, K), (-1.5, 2.55, K), (0.0, 2.565), (1.5, 2.55, K), (1.5, 2.3, K), (1.225, 2.28, K), (1.235, 1.1), (1.225, 0.0, K), (1.075, 0.0, K), (1.07, 1.1), (1.075, 2.28, K), (0.0, 2.27), (-1.075, 2.28, K), (-1.066, 1.1), (-1.075, 0.0, K), (-1.225, 0.0, K), (-1.216, 1.1), (-1.225, 2.28, K)]
    s.wash(F_, "rafter-new", "rafter-new", [(-1.5, 2.36, K), (-1.5, 2.55, K), (1.5, 2.55, K), (1.5, 2.36, K)], YO, .75, 1.5, role="texture", curve=False)
    for i in range(3): s.glaze(F_, f"frame-paper{i}", "rafters", portal[:5], "paper", .95, 1.6 + 0.01 * i, curve=False)
    s.wash(F_, "frame", "rafters", portal, NP, .85, 2, curve=False)
    s.glaze(F_, "frame-drop", "rafters", [(1.15, 0.1), (1.21, 0.1, K), (1.21, 2.3, K), (1.47, 2.32, K), (1.47, 2.5, K), (0.6, 2.46), (1.1, 2.3), (1.16, 1.2)], NT, .65, 2.1)
    cloud(s, F_, "rose-post", "rose-cane", [(-1.36, 0.5, .1), (-1.06, 0.56, .12), (-1.08, 1.4, .12), (-1.02, 2.3, .08), (-1.46, 2.36, .1), (-1.42, 1.45, .12)], 6, role="texture")
    cloud(s, F_, "rose-crown", "rose-crown", [(-1.56, 2.6, .09), (-0.8, 2.54, .1), (0.02, 2.6, .07), (-0.7, 2.76, .09), (-1.4, 2.81, .095)], 6.5, role="texture")
    touch(s, F_, "deep", "rose-cane", [(-1.14, 0.7, .08), (-1.06, 1.4, .08), (-1.02, 2.2, .06), (-1.14, 1.9, -.05), (-1.18, 1.2, -.05)], SG, .6, 7.1)
    blooms(s, F_, "rose-crown", [(-1.0, 2.66)], 0.1)

    s.ground(P_, "ground", ROOT, [(1.0, -1.8), (2.3, -1.3), (2.3, 0.3), (2.75, -0.6), (2.6, -1.9), (1.8, -2.25)])
    for row, z0 in ROWS:
        s.wash(P_, f"beam-{row}", f"beam-{row}", lying(-2.0, 2.0, z0 - 0.075, z0 + 0.075, 0.02 if row == "a" else -0.016), NP, .85, 1, curve=False)
    s.glaze(P_, "beam-drop", "beam-b", [(0.4, -1.21), (1.95, -1.215, K), (1.95, -1.1, K), (1.0, -1.13)], NT, .65, 1.1)
    for k, x in enumerate(xs):
        if k != 2: s.wash(P_, f"rafter-{k}", "rafters", upright(x, -1.5, 1.5, 0.07, (0.02, -0.016, 0.0, 0.018, -0.02)[k]), NP, .7, 2, role="texture", curve=False)
    s.wash(P_, "rafter-new", "rafter-new", upright(0.0, -1.5, 1.5, 0.08, 0.01), YO, .75, 2, role="texture", curve=False)
    cloud(s, P_, "rose-crown", "rose-crown", [(1.02, -0.6, .08), (1.3, -1.1, .08), (1.5, -1.53, .1), (2.05, -1.55, .1), (2.05, -0.6, .1), (1.9, 0.0, .07), (1.4, 0.0, .08), (1.05, -0.3, .07)], 6.5, role="texture")
    touch(s, P_, "deep", "rose-crown", [(1.5, -1.54, .07), (2.02, -1.5, .09), (2.08, -0.8, .06), (1.9, -1.1, -.05), (1.7, -1.34, -.05)], SG, .6, 7.1)
    blooms(s, P_, "rose-crown", [(1.5, -0.9)], 0.1)

    posts3(p, 0.075, 0.0, 2.3, (0.04, 0.06))
    braces3(p, 0.055)
    for row, _ in ROWS:
        p.add(slab(f"beam-{row}", f"beam-{row}", LW, NP, (4.0, 0.2, 0.15), (2.0, 0.0, 0), tone=.65, round=0.03),
              slab(f"beam-drop-{row}", f"beam-{row}", LW, NT, (1.5, 0.12, 0.06), (3.2, -0.03, -0.085), role="texture", tone=.5, round=0.03))
    for k, x in enumerate(xs):
        if k != 2: p.add(slab(f"rafter-{k}", "rafters", LW, NP, (0.14, 0.13, 3.0), (x + 1.88, 0.0, 0), tone=.65, round=0.03, q=turn("v", (0.2, -0.16, 0.0, 0.18, -0.2)[k])))
    p.add(slab("rafter-new", "rafter-new", LN, YO, (0.16, 0.2, 3.0), (0.0, 0.01, 0), tone=.6, round=0.03))
    lumps(p, {"corner": ("rose-crown", (1.7, 2.7, -1.15), (0.455, 0.205, 0.505), [(40, 12, .64, .46), (150, 10, .64, .46), (260, 14, .62, .46), (330, 50, .5, .48)]), "arm": ("rose-crown", (1.55, 2.66, -0.45), (0.55, 0.15, 0.5), [(20, 10, .64, .44), (110, 12, .64, .44), (200, 10, .64, .44), (290, 12, .64, .44)]), "high": ("rose-cane", (1.84, 1.95, -1.3), (0.3, 0.5, 0.3), [(60, 50, .58, .48), (240, 30, .62, .46), (150, -10, .64, .44), (330, -40, .6, .46)]), "low": ("rose-cane", (1.76, 1.0, -1.22), (0.27, 0.6, 0.27), [(200, 48, .58, .48), (40, 16, .63, .45), (280, -14, .64, .44), (120, -46, .6, .46)])},
          [("rose-cane", (1.97, 1.85, -1.44), (0.18, 0.36, 0.18)), ("rose-crown", (1.93, 2.62, -1.38), (0.22, 0.12, 0.26))], spots=[("corner", (0.3, 0.5, -0.6)), ("arm", (-0.3, 0.8, 0.5))], bloom=0.1, mesh=(14, 8))


SHEETS = [
    (50, s50,
     [("The pergola member by member: three posts off the ground on zinc pins with strap and plate, a rust run under each bolt, the dark necked foot of the left post, warm sienna knee braces, the beam with its cut ends and a neutral touch along its underside, nine rafter ends as dark dots with the fresh one in ochre; the rose in six scalloped clouds on post and rafters with full green, a cool glaze, a sun touch and twelve blossom dots.", "Die Pergola Glied für Glied: drei Pfosten auf Zinkdornen mit Lasche und Platte über dem Boden, eine Rostspur unter jedem Bolzen, der dunkle eingeschnürte Fuss des linken Pfostens, warme Kopfbänder in Siena, die Pfette mit ihren Schnittenden und einem neutralen Tupfer an der Unterseite, neun Sparrenköpfe als dunkle Punkte, der frische in Ocker; die Rose in sechs gebuchteten Wolken an Pfosten und Sparren mit vollem Grün, einer kühlen Lasur, einem Sonnentupfer und zwölf Blütenpunkten."),
      ("True sizes; canes painted 24 mm, blossoms 90 mm, the plate 20 mm thick instead of 8 mm.", "Wahre Masse; Triebe 24 mm breit gemalt, Blüten 90 mm, die Platte 20 mm dick statt 8 mm."),
      ("The far row of posts and braces lies behind the near one and is left out of the side view; leaves are never single: each spray group is one cloud with paper under it.", "Die hintere Reihe von Pfosten und Kopfbändern liegt hinter der vorderen und entfällt in der Seitenansicht; Blätter sind nie einzeln: jede Triebgruppe ist eine Wolke auf Papiergrund."),
      ("Bolts, pegs, tie wires, initials, single leaflets and thorns, the cog of the rafters.", "Bolzen, Holznägel, Bindedrähte, Initialen, einzelne Fiederblätter und Stacheln, die Verkämmung der Sparren.")],
     [("Six soft posts with a neutral stroke proud on the side away from the light, pins, plates, straps and rust beads, the rotten foot as a dark sleeve, eight warm braces, two beams cut from the drawn outline with a neutral plate under each, eight greyed rafters with dark end grain and the ochre one, nine loose rose foliage volumes with six full green touches of the same kind, two cool ones, one sun touch and fourteen blossom beads, three canes.", "Sechs weiche Pfosten mit einem neutralen Strich, der auf der lichtabgewandten Seite vorsteht, Dorne, Platten, Laschen und Rostperlen, der faule Fuss als dunkle Hülse, acht warme Kopfbänder, zwei Pfetten aus dem gezeichneten Umriss mit je einer neutralen Platte darunter, acht vergraute Sparren mit dunklem Hirnholz und der ockerfarbene, neun lockere Rosenlaubkörper mit sechs vollgrünen Tupfern derselben Art, zwei kühlen, einem Sonnentupfer und vierzehn Blütenperlen, drei Triebe."),
      ("Posts 120 mm, braces 80 mm, rafters 60 by 120 mm; second touches 10 to 14 mm proud; blossom beads 90 mm.", "Pfosten 120 mm, Kopfbänder 80 mm, Sparren 60 auf 120 mm; zweite Lavierungen 10 bis 14 mm vorstehend; Blütenperlen 90 mm."),
      ("The rose is nine loose foliage volumes, each a skin over seven to twelve overlapping balls with soft notches between them, that wrap post and rafters, not sprays; the full green touches are small volumes of the same kind; rafters are softened boards with a slight yaw each.", "Die Rose besteht aus neun lockeren Laubkörpern, jeder eine Haut über sieben bis zwölf sich überlappende Ballen mit weichen Kerben dazwischen, um Pfosten und Sparren, nicht aus Zweigen; die vollgrünen Tupfer sind kleine Körper derselben Art; die Sparren sind weiche Bretter mit je einer leichten Drehung."),
      ("Ground wash, bolts, the cut corners of the rafter ends, pencil checks but three.", "Bodenlavierung, Bolzen, die Schnittecken der Sparrenenden, Bleistiftrisse bis auf drei.")]),
    (100, s100,
     [("Forms merged: shoe as one zinc stub, posts with one shade each, braces warm with two touches, beam with one touch and one check, rafter ends as dots; the rose in four clouds per view with two full green touches each, one cool glaze and six blossom dots; in plan the old rafters are line-less strokes with three open pencil lines.", "Formen vereint: der Schuh als ein Zinkstummel, Pfosten mit je einem Schatten, warme Kopfbänder mit zwei Tupfern, die Pfette mit einem Tupfer und einem Riss, Sparrenköpfe als Punkte; die Rose in vier Wolken je Ansicht mit je zwei vollgrünen Tupfern, einer kühlen Lasur und sechs Blütenpunkten; im Grundriss sind die alten Sparren linienlose Striche mit drei offenen Bleistiftlinien."),
      ("Pins painted 60 mm, rafters 68 mm, canes 32 mm, blossoms 110 mm.", "Dorne 60 mm breit gemalt, Sparren 68 mm, Triebe 32 mm, Blüten 110 mm."),
      ("Low and middle rose cloud on the post are one; leader and crown are one cloud in the elevations.", "Untere und mittlere Rosenwolke am Pfosten sind eine; Leittrieb und Krone sind in den Ansichten eine Wolke."),
      ("Straps, plates as lines, rust runs, moss, the third cane, checks but two.", "Laschen, Platten als Linien, Rostspuren, Moos, der dritte Trieb, Risse bis auf zwei.")],
     [("Posts with neutral strokes, pin and plate, the rot sleeve, eight braces, two beams with their plates 16 mm proud, nine rafters, eight loose rose foliage volumes of five to nine lobes with four full green touches of the same kind, one cool and one sun touch and eight blossom beads, two canes.", "Pfosten mit neutralen Strichen, Dorn und Platte, die Fäulnishülse, acht Kopfbänder, zwei Pfetten mit 16 mm vorstehenden Platten, neun Sparren, acht lockere Rosenlaubkörper aus fünf bis neun Buchten mit vier vollgrünen Tupfern derselben Art, einem kühlen und einem Sonnentupfer und acht Blütenperlen, zwei Triebe."),
      ("Posts 124 mm, braces 84 mm, rafters 68 mm, plate 24 mm, blossom beads 110 mm.", "Pfosten 124 mm, Kopfbänder 84 mm, Sparren 68 mm, Platte 24 mm, Blütenperlen 110 mm."),
      ("The two lower foliage volumes on the post are lobed like the high one and overlap it.", "Die zwei unteren Laubkörper am Pfosten sind gebuchtet wie der obere und überlappen ihn."),
      ("Straps, rust, moss, second hanging shoot, ground wash.", "Laschen, Rost, Moos, zweiter Hängetrieb, Bodenlavierung.")]),
    (200, s200,
     [("One wash per mass: posts, beam and braces are one comb with the four triangles left as paper, one loose neutral touch down the right post and under the beam, a warm glaze over the middle braces, seven rafter dots with the ochre one, the rot as one touch; the rose as a post cloud and a crown cloud with one full green touch each and three blossom dots.", "Eine Lavierung je Masse: Pfosten, Pfette und Kopfbänder sind ein Kamm, die vier Dreiecke bleiben Papier, ein loser neutraler Tupfer den rechten Pfosten hinab und unter der Pfette, eine warme Lasur über den mittleren Kopfbändern, sieben Sparrenpunkte mit dem ockerfarbenen, die Fäulnis als ein Tupfer; die Rose als Pfostenwolke und Kronenwolke mit je einem vollgrünen Tupfer und drei Blütenpunkten."),
      ("Seven rafters instead of nine, painted 80 mm (0.4 mm on paper); posts 130 mm, braces 100 mm, cane 60 mm, blossoms 140 mm.", "Sieben Sparren statt neun, 80 mm breit gemalt (0,4 mm auf dem Papier); Pfosten 130 mm, Kopfbänder 100 mm, Trieb 60 mm, Blüten 140 mm."),
      ("The fresh rafter is one ochre stroke without a line; the front is one portal of two posts under the rafter.", "Der frische Sparren ist ein Ockerstrich ohne Linie; die Vorderansicht ist ein Portal aus zwei Pfosten unter dem Sparren."),
      ("Plates, pencil but one line in plan, sun and cool touches, second and third cane.", "Platten, Bleistift bis auf eine Linie im Grundriss, Sonnen- und Kühltupfer, zweiter und dritter Trieb.")],
     [("Posts with neutral strokes on 60 mm pins, braces, two beams with a 25 mm proud plate, seven rafters, eight rose foliage volumes of three to six broad lobes with four full green touches and four blossom beads, one cane.", "Pfosten mit neutralen Strichen auf 60-mm-Dornen, Kopfbänder, zwei Pfetten mit 25 mm vorstehender Platte, sieben Sparren, acht Rosenlaubkörper aus drei bis sechs breiten Buchten mit vier vollgrünen Tupfern und vier Blütenperlen, ein Trieb."),
      ("Posts 130 mm, braces 100 mm, beams 100 mm, rafters 80 mm, beads 140 mm.", "Pfosten 130 mm, Kopfbänder 100 mm, Pfetten 100 mm, Sparren 80 mm, Perlen 140 mm."),
      ("The rose on the rafters is a lobed corner volume with an inner one, one flat volume over three rafters and the leader.", "Die Rose auf den Sparren ist ein gebuchteter Eckkörper mit einem inneren, ein flacher Körper über drei Sparren und der Leittrieb."),
      ("Plates, cool and sun touches, pencil, ground wash.", "Platten, Kühl- und Sonnentupfer, Bleistift, Bodenlavierung.")]),
    (500, s500,
     [("The sign of the pergola: one pale comb of posts under a head with filled haunches as the only pencil shape, a neutral drop on the right, an ochre dot for the fresh rafter, the rose as a green blot up the right post and over the corner with one full green drop and one blossom dot, on a blue dash.", "Das Zeichen der Pergola: ein heller Kamm aus Pfosten unter einem Kopf mit gefüllten Zwickeln als einzige Bleistiftform, ein neutraler Tropfen rechts, ein Ockerpunkt für den frischen Sparren, die Rose als grüner Fleck am rechten Pfosten und über der Ecke mit einem vollgrünen Tropfen und einem Blütenpunkt, auf einem blauen Strich."),
      ("Posts 150 mm down to the ground, head 220 mm, five rafters of 140 mm in plan, blossom 200 mm.", "Pfosten 150 mm bis zum Boden, Kopf 220 mm, fünf Sparren von 140 mm im Grundriss, Blüte 200 mm."),
      ("Beam and rafters are one head; braces are haunches; the shoes are gone.", "Pfette und Sparren sind ein Kopf; die Kopfbänder sind Zwickel; die Schuhe entfallen."),
      ("Pins, rot, canes, all pencil details.", "Dorne, Fäulnis, Triebe, alle Bleistiftdetails.")],
     [("Six posts to the ground with a neutral stroke each, eight brace strokes, two beams with a neutral drop, four greyed rafters and the ochre one, four rose foliage volumes of three to four broad lobes with two full green touches and two blossom beads.", "Sechs Pfosten bis zum Boden mit je einem neutralen Strich, acht Kopfbandstriche, zwei Pfetten mit einem neutralen Tropfen, vier vergraute Sparren und der ockerfarbene, vier Rosenlaubkörper aus drei bis vier breiten Buchten mit zwei vollgrünen Tupfern und zwei Blütenperlen."),
      ("Posts 150 mm, braces 110 mm, beams 150 by 200 mm, rafters 140 mm, the fresh one 160 by 200 mm, beads 200 mm.", "Pfosten 150 mm, Kopfbänder 110 mm, Pfetten 150 auf 200 mm, Sparren 140 mm, der frische 160 auf 200 mm, Perlen 200 mm."),
      ("Five rafters stand for nine.", "Fünf Sparren stehen für neun."),
      ("Shoes, rot, canes, ground wash.", "Schuhe, Fäulnis, Triebe, Bodenlavierung.")]),
]
only = [int(a) for a in sys.argv[1:]]
for scale, artist, drawn, modelled in SHEETS:
    if only and scale not in only: continue
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
