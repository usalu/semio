"""🎺 Used B flat tuba standing on its bell in the open gig bag, with its playing stand, in aquarell at 1:50, 1:100, 1:200 and 1:500: lacquered brass in pale ochre with a full ochre touch and sienna where the lacquer is gone, nickel silver in neutral tint, the black bag in pale neutral tint with its plush lining as a pale ultramarine field. Every number is placed by hand."""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import math
import board
from board import E_, F_, P_, ALL, text, soft, lathe
from garden import Garden, orient
from c_kit import zof

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH = "🪑️objects/used-tuba"
EF, EP, FP, E1 = (E_, F_), (E_, P_), (F_, P_), (E_,)
UP, ALONG = ((1, 0, 0), (0, 0, 1), (0, 1, 0)), ((1, 0, 0), (0, -1, 0), (0, 0, 1))
INK = {"tolex": ("nylon-padded", "neutral-tint-pale", .85), "tolex2": ("nylon-padded", "neutral-tint", .6), "tolex3": ("nylon-padded", "sepia", .5), "paper": ("nylon-padded", "paper", .95),
       "plush": ("nylon-padded", "ultramarine-pale", .85), "plush2": ("nylon-worn", "ultramarine", .65), "patch": ("nylon-worn", "burnt-sienna-pale", .85),
       "web": ("webbing", "neutral-tint", .6), "buckle": ("buckle-plastic", "sepia", .5),
       "brass": ("brass-lacquer", "yellow-ochre-pale", .9), "brass2": ("brass-lacquer", "yellow-ochre", .7), "worn": ("brass-worn", "burnt-sienna", .65), "pit": ("brass-worn", "sepia", .5), "light": ("brass-lacquer", "paper", .95),
       "nickel": ("nickel-silver", "neutral-tint-pale", .8), "nickel2": ("nickel-silver", "neutral-tint", .6), "silver": ("silver-plate", "neutral-tint-pale", .9), "silver2": ("silver-plate", "yellow-ochre", .7),
       "steel": ("steel-coated", "neutral-tint-pale", .8), "steel2": ("steel-coated", "neutral-tint", .55), "steel3": ("steel-coated", "sepia", .5),
       "g": ("brass-lacquer", "graphite", .35), "gc": ("nylon-padded", "graphite", .35)}
NOTES = text("Used contrabass tuba on its bell in the open gig bag beside its playing stand, painted wet: the lacquered brass is a pale ochre wash with a full ochre touch on the shadow side and burnt sienna on the bell rim, the hand band and the dented bow, the nickel silver valves are neutral tint, the black bag is a pale neutral wash with neutral tint over its shadow half and the plush lining is a pale ultramarine field behind the brass.",
             "Gebrauchte Kontrabasstuba auf dem Schallstück im offenen Gigbag neben ihrem Spielständer, nass gemalt: das lackierte Messing ist eine helle Ockerlavierung mit vollem Ockertupfer auf der Schattenseite und gebrannter Siena am Schallstückrand, am Griffband und am verbeulten Bogen, die Neusilberventile sind Neutraltinte, die schwarze Tasche ist eine helle Neutrallavierung mit Neutraltinte über der Schattenhälfte, und das Plüschfutter ist ein helles Ultramarinfeld hinter dem Messing.")


def below(z, by=.03):
    """⬇️ The paint order just under `z`."""
    return tuple(v - by for v in z) if isinstance(z, tuple) else z - by


def body(p, id, bone, ink, z, *rings, views=ALL, solid=True, role="body", axes=UP, under=()):
    """☁️ A soft body through hand-placed world rings (x, y, z, half x, half z[, exponent]) stacked upward (or, with `ALONG`, slices (x, y, z, half x, half y) standing along z); `role` may name another role per view, `under` the views that get bare paper beneath."""
    material, swatch, tone = p.palette[ink]
    f = p.s.bones[bone]["frame"]
    dot = lambda a, b: sum(i * j for i, j in zip(a, b))
    q = orient([[dot(f[a], axes[0]), -dot(f[a], axes[1]), dot(f[a], axes[2])] for a in "uvw"])
    sections = [(*p.local(bone, r[:3]), *r[3:]) for r in rings]
    roles, base = (role, "body") if isinstance(role, dict) else ({}, role)
    for n in range(2 if under else 0):
        p._loft(f"{id}-paper{n}", bone, sections, q, "paper", .95, below(z), "texture", under)
    for view in views: p._loft(id, bone, sections, q, swatch, tone, z, roles.get(view, base), (view,))
    if solid: p.add(soft(id, bone, material, swatch, sections, rot=q, tone=tone, role=base))


def sway(rings, steps=3):
    """🌊 Hand-placed rings with `steps` rings laid between each pair by a spline, so an edge sways instead of breaking at every ring."""
    at = lambda i: rings[max(0, min(len(rings) - 1, i))]
    out = []
    for i in range(len(rings) - 1):
        a, b, c, d = at(i - 1), at(i), at(i + 1), at(i + 2)
        for step in range(steps + 1):
            t = step / (steps + 1)
            blend = lambda k: 0.5 * (2 * b[k] + (c[k] - a[k]) * t + (2 * a[k] - 5 * b[k] + 4 * c[k] - d[k]) * t * t + (3 * b[k] - a[k] - 3 * c[k] + d[k]) * t ** 3)
            out.append((blend(0), b[1] + (c[1] - b[1]) * t, blend(2), max(blend(3), .001), max(blend(4), .001), *b[5:]))
    return out + [rings[-1]]


def touch(p, id, bone, ink, z, *rings, soft_edge=False, **more):
    """💧 A second wash without a line."""
    if soft_edge:
        rings = sway(rings)
        for i, lift in ((0, .7), (1, .93), (-3, .92), (-2, .7), (-1, .3)): rings[i] = (*rings[i][:3], rings[i][3] * lift, rings[i][4] * lift, *rings[i][5:])
    body(p, id, bone, ink, z, *rings, role="texture", **more)


def drop(p, id, bone, ink, z, at, radii, role="texture", n=7, **more):
    """🫧 A round touch of the brush at a world point."""
    (x, y, h), (rx, ry, rh) = at, radii
    turns = [math.radians(-88 + 176 * i / (n - 1)) for i in range(n)]
    body(p, id, bone, ink, z, *[(x, y + ry * math.sin(a), h, max(.001, rx * math.cos(a)), max(.001, rh * math.cos(a))) for a in turns], role=role, **more)


def rolled(p, bone, points):
    """🧻 Loft sections across a path with one steady width direction (the axis in which the path is flat, carried along where it is not), so a wide band never twists at a corner."""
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
        turned = orient([[dot(f[a], thick), dot(f[a], wide), dot(f[a], ahead)] for a in "uvw"])
        out.append({"at": [board.n(c) for c in p.local(bone, q[:3])], "rx": max(board.n(q[3]), .0005), "ry": max(board.n(q[4] if len(q) > 4 else q[3]), .0005), "rotation": [board.r(c) for c in turned]})
    return out


def line(p, id, bone, ink, z, *points, views=ALL, solid=True, role="body", under=()):
    """🖌️ One brush line through world points (x, y, z, half thickness in the plane of the path[, half width across it])."""
    material, swatch, tone = p.palette[ink]
    placed = rolled(p, bone, points)
    roles, base = (role, "body") if isinstance(role, dict) else ({}, role)
    lay = lambda name, view, colour, depth, order, part: p.s._add(view, {"id": name, "bone": bone, "role": part, "z": zof(order, view), "filled": True, "tone": depth, "swatch": colour, "kind": "loft", "sections": [dict(section) for section in placed]})
    for n in range(3 if under else 0):
        for view in under: lay(f"{id}-paper{n}", view, "paper", .95, below(z), "texture")
    for view in views: lay(id, view, swatch, tone, z, roles.get(view, base))
    if solid:
        form = soft(id, bone, material, swatch, [(*section["at"], section["rx"], section["ry"]) for section in placed], role=base, tone=tone, limb=False)
        for section, across in zip(form["sections"], placed): section["rotation"] = across["rotation"]
        p.add(form)


def pen(p, id, bone, ink, z, *points, r=.0025, **more):
    """✏️ A pencil stroke through world points that follows its bone in every view and in the model."""
    line(p, id, bone, ink, z, *[(*q, r) for q in points], role="detail", **more)


def band(outline, z, thick, wide):
    """➰ A closed band through the corners of a hand-drawn outline (x, y), each corner doubled so it stays a corner."""
    out = []
    for i, (x, y) in enumerate(outline):
        (ax, ay), (bx, by) = outline[i - 1], outline[(i + 1) % len(outline)]
        la, lb = math.hypot(ax - x, ay - y), math.hypot(bx - x, by - y)
        out += [(x + (ax - x) * .03 / la, y + (ay - y) * .03 / la, z, thick, wide), (x + (bx - x) * .03 / lb, y + (by - y) * .03 / lb, z, thick, wide)]
    return out + [out[0]]


def shell(p, id, ink, profile, role="body"):
    """🔔 The hollow bell of the model: a hand-drawn wall (distance from the bottom bow along the axis, radius) turned about the bell axis."""
    material, swatch, tone = p.palette[ink]
    p.add(lathe(id, "bell", material, swatch, profile + [profile[0]], [1, 0, 0], (0, 0, 0), role=role, tone=tone))


def edge(p, id, ink, z, y, r, thick):
    """⭕ The painted bell rim: from the side and from ahead four quarters that ride on the body, the far ones under the bell, so that the near half shows at rest and upright; from above the whole ring."""
    arc = lambda a, b, n: [(r * math.sin(math.radians(a + (b - a) * i / n)), y, r * math.cos(math.radians(a + (b - a) * i / n)), thick) for i in range(n + 1)]
    for i, a in enumerate((0, 90, 180, 270)):
        for view, near in ((E_, i in (1, 2)), (F_, i in (0, 1))): line(p, f"{id}-{i + 1}", "tuba", ink, z if near else below(z, .4), *arc(a, a + 90, 7), views=(view,), solid=False, role="texture")
    line(p, id, "bell", ink, z, *arc(0, 360, 24), views=(P_,), solid=False, role="texture")


def mouth(p, z, y, r, *throats):
    """🕳️ The open bell seen from above when it is played: pale inside, then the hand-placed touches (ink, x, z, radius x, radius z) down the throat; at rest it lies under the bell."""
    drop(p, "mouth", "bell", "brass", below(z, .5), (0.0, y, 0.0), (r, .003, r), views=(P_,), solid=False, under=(P_,))
    for i, (ink, x, h, rx, rh) in enumerate(throats): drop(p, f"mouth-{i + 1}", "bell", ink, below(z, .6 + .1 * i), (x, y - .002 * (i + 1), h), (rx, .002, rh), views=(P_,), solid=False)


def grounds(s, e, f, pl):
    """🌫️ The ultramarine stroke under bag and stand in the three views; in plan a puddle along the handle side of the bag alone, so it stays under the bag when the flap is shut or the bag is carried."""
    s.ground(E_, "ground", "stand-foot", e)
    s.ground(F_, "ground", "stand-foot", f)
    s.ground(P_, "ground", "stand-foot", pl)


ZP, ZL, ZG, ZH, ZPK, ZMP = (1, 7.5, 7.5), (1.2, 7.4, 7.4), (2, 9, 8), (4, 10, 8.5), (3, 2, 8.6), (2.9, 2.1, 8.7)
ZSB, ZSC, ZSU = (3, 1, 1), (3.1, 1.1, 5), (3.2, 1.2, 5.1)
ZBELL, ZBOW, ZBR, ZX, ZFR, ZRET, ZV, ZCR, ZLV, ZLP = (6, 5, 2), (5, 6, 7), (5.2, 6.2, 6), (7, 6, 6.1), (8, 6.5, 6.2), (8.2, 5.6, 6.3), (9, 5.5, 6.4), (9.2, 5.4, 6.45), (10, 6.6, 6.5), (7.5, 6.4, 5.9)
ZFS, ZFL = (20, 3.5, .5), (19.9, 3.4, .6)


def up(z, by=.1):
    """⬆️ The paint order just over `z`."""
    return tuple(v + by for v in z)


def s50(p):
    s = p.s
    body(p, "panel", "bag", "tolex", ZP, (0.024, 0.0, 0.23, 0.262, 0.005, 9), (0.021, 0.11, 0.23, 0.264, 0.005, 9), (0.023, 0.221, 0.23, 0.262, 0.005, 9), (0.056, 0.36, 0.23, 0.229, 0.005, 9), (0.09, 0.5, 0.23, 0.195, 0.005, 9), (0.092, 0.7, 0.23, 0.197, 0.005, 9), (0.089, 0.9, 0.23, 0.194, 0.005, 9), (0.1, 0.931, 0.23, 0.184, 0.005, 9), (0.09, 0.995, 0.23, 0.13, 0.005, 9), role={F_: "texture", P_: "texture"})
    touch(p, "lining", "bag", "plush", ZL, (0.023, 0.02, 0.22, 0.243, 0.005, 8), (0.02, 0.12, 0.22, 0.246, 0.005, 8), (0.024, 0.224, 0.22, 0.242, 0.005, 8), (0.058, 0.365, 0.22, 0.208, 0.005, 8), (0.09, 0.506, 0.22, 0.176, 0.005, 8), (0.093, 0.7, 0.22, 0.179, 0.005, 8), (0.089, 0.894, 0.22, 0.175, 0.005, 8), (0.099, 0.926, 0.22, 0.165, 0.005, 8), (0.09, 0.975, 0.22, 0.122, 0.005, 8))
    touch(p, "lining-deep", "bag", "plush2", up(ZL), (-0.12, 0.025, 0.211, 0.1, 0.004, 3), (-0.15, 0.09, 0.211, 0.062, 0.004, 3), (-0.17, 0.17, 0.211, 0.036, 0.004, 3), (-0.168, 0.24, 0.211, 0.016, 0.004, 3), soft_edge=True)
    touch(p, "lining-edge", "bag", "plush2", up(ZL), (0.252, 0.03, 0.211, 0.01, 0.004, 3), (0.249, 0.3, 0.211, 0.013, 0.004, 3), (0.251, 0.62, 0.211, 0.009, 0.004, 3), (0.253, 0.86, 0.211, 0.005, 0.004, 3), soft_edge=True)
    rim = band([(0.2745, 0.01), (0.2752, 0.926), (0.2165, 0.985), (-0.034, 0.9855), (-0.095, 0.897), (-0.0942, 0.503), (-0.2298, 0.223), (-0.2295, 0.0102)], 0.0, 0.01, 0.215)
    line(p, "gusset", "bag", "tolex", ZG, *rim, role={E_: "texture"}, under=FP)
    touch(p, "side-shade", "bag", "tolex2", up(ZG), (0.2905, 0.03, 0.0365, 0.006, 0.1665, 3), (0.2905, 0.16, 0.0715, 0.006, 0.1315, 3), (0.2905, 0.32, 0.1015, 0.006, 0.1015, 3), (0.2905, 0.5, 0.1265, 0.006, 0.0765, 3), (0.2905, 0.68, 0.144, 0.006, 0.059, 3), (0.2905, 0.83, 0.1665, 0.006, 0.0365, 3), (0.2905, 0.9, 0.186, 0.006, 0.017, 3), soft_edge=True)
    drop(p, "side-core", "bag", "tolex3", up(ZG, .2), (0.2945, 0.04, 0.12), (0.005, 0.02, 0.07))
    touch(p, "top-shade", "bag", "tolex2", up(ZG), (0.15, 0.999, -0.2, 0.065, 0.004, 3), (0.17, 0.999, -0.12, 0.045, 0.004, 3), (0.19, 0.999, -0.02, 0.025, 0.004, 3), (0.205, 0.999, 0.08, 0.01, 0.004, 3), (0.21, 0.999, 0.15, 0.004, 0.004, 3), axes=ALONG, soft_edge=True)
    drop(p, "patch", "bag", "patch", up(ZG, .3), (0.292, 0.3, -0.09), (0.005, 0.062, 0.048))
    pen(p, "patch-seam", "bag", "gc", up(ZG, .4), (0.296, 0.352, -0.12), (0.296, 0.362, -0.085), (0.296, 0.35, -0.05))
    pen(p, "zip", "bag", "gc", up(ZG, .4), (0.288, 0.05, -0.2), (0.289, 0.45, -0.203), (0.288, 0.9, -0.2))
    line(p, "handle", "bag", "web", ZH, (0.293, 0.428, 0.0, 0.009, 0.014), (0.312, 0.455, 0.002, 0.009, 0.014), (0.318, 0.5, 0.0, 0.009, 0.014), (0.311, 0.546, -0.002, 0.009, 0.014), (0.293, 0.572, 0.0, 0.009, 0.014), role="texture")
    for name, x0, x1 in (("strap-1", 0.03, -0.02), ("strap-2", 0.17, 0.215)):
        line(p, name, "bag", "web", (0, 7.6, 7.6), (x0, 0.94, 0.242, 0.016, 0.007), ((x0 + x1) / 2 + 0.008, 0.6, 0.243, 0.016, 0.007), (x1, 0.22, 0.242, 0.016, 0.007), role="texture", views=FP)
        drop(p, name + "-buckle", "bag", "buckle", (0, 7.7, 7.7), (x1 + 0.002, 0.3, 0.245), (0.02, 0.018, 0.006), views=FP)
    pocket = [(-0.111, 0.607, -0.064, 0.005, 0.043), (-0.111, 0.607, 0.064, 0.005, 0.043), (-0.145, 0.607, 0.066, 0.005, 0.043), (-0.181, 0.607, 0.064, 0.005, 0.043), (-0.181, 0.607, -0.064, 0.005, 0.043), (-0.146, 0.607, -0.066, 0.005, 0.043), (-0.111, 0.607, -0.064, 0.005, 0.043)]
    drop(p, "pocket-bottom", "bag", "tolex2", below(ZPK, .2), (-0.146, 0.565, 0.0), (0.036, 0.004, 0.066))
    line(p, "mouthpiece", "mouthpiece", "silver", ZMP, (-0.145, 0.587, -0.045, 0.007), (-0.145, 0.587, -0.01, 0.008), (-0.145, 0.587, 0.012, 0.012), (-0.145, 0.587, 0.03, 0.021), (-0.145, 0.587, 0.04, 0.024))
    drop(p, "mouthpiece-rim", "mouthpiece", "silver2", up(ZMP, .05), (-0.145, 0.587, 0.039), (0.017, 0.017, 0.004))
    line(p, "pocket", "bag", "tolex", ZPK, *pocket)

    base = [(-0.66, 0.0, 0.077, 0.14, 0.14), (-0.659, 0.012, 0.078, 0.141, 0.139), (-0.66, 0.024, 0.077, 0.138, 0.14), (-0.66, 0.03, 0.077, 0.128, 0.13)]
    body(p, "stand-base", "stand", "steel", ZSB, *base)
    touch(p, "stand-base-shade", "stand", "steel2", up(ZSB), (-0.6, 0.006, 0.03, 0.07, 0.085), (-0.595, 0.02, 0.028, 0.078, 0.092), (-0.6, 0.036, 0.03, 0.068, 0.082))
    line(p, "stand-column", "stand", "steel2", ZSC, (-0.66, 0.03, 0.077, 0.015), (-0.657, 0.2, 0.078, 0.0155), (-0.661, 0.36, 0.076, 0.015), role="texture")
    drop(p, "stand-clamp", "stand", "steel3", up(ZSC), (-0.66, 0.37, 0.077), (0.021, 0.024, 0.021))
    line(p, "stand-screw", "stand", "steel3", up(ZSC, .2), (-0.64, 0.37, 0.077, 0.006), (-0.612, 0.372, 0.077, 0.006), role="texture")
    line(p, "stand-rod", "stand", "steel2", up(ZSC, .05), (-0.66, 0.385, 0.077, 0.01), (-0.662, 0.47, 0.078, 0.0102), (-0.66, 0.556, 0.077, 0.01), role="texture")
    line(p, "stand-cradle", "stand", "steel", ZSU, (-0.733, 0.578, 0.077, 0.01, 0.04), (-0.729, 0.562, 0.077, 0.01, 0.04), (-0.7, 0.553, 0.078, 0.01, 0.04), (-0.66, 0.551, 0.077, 0.01, 0.04), (-0.62, 0.553, 0.076, 0.01, 0.04), (-0.591, 0.562, 0.077, 0.01, 0.04), (-0.587, 0.578, 0.077, 0.01, 0.04))

    wall = [(0.34, 0.056), (0.55, 0.066), (0.7, 0.076), (0.8, 0.097), (0.86, 0.118), (0.9, 0.146), (0.93, 0.178), (0.943, 0.2), (0.95, 0.213)]
    body(p, "bell", "bell", "brass", ZBELL, *[(0.0, 0.969 - u, 0.0, r, r) for u, r in reversed(wall)], solid=False, under=E1)
    shell(p, "bell", "brass", wall + [(u, r - 0.004) for u, r in reversed(wall)])
    edge(p, "bell-rim", "worn", up(ZBELL), 0.028, 0.203, 0.0095)
    mouth(p, ZBELL, 0.016, 0.198, ("brass2", 0.05, -0.04, 0.12, 0.125), ("nickel2", 0.01, -0.008, 0.058, 0.055))
    shell(p, "bell-rim", "worn", [(0.928, 0.179), (0.943, 0.203), (0.95, 0.216), (0.95, 0.213), (0.943, 0.2), (0.928, 0.176)], role="texture")
    touch(p, "bell-shade", "bell", "brass2", up(ZBELL, .2), (0.085, 0.115, -0.07, 0.03, 0.058), (0.062, 0.17, -0.06, 0.03, 0.048), (0.048, 0.27, -0.05, 0.024, 0.036), (0.042, 0.42, -0.046, 0.02, 0.028), (0.036, 0.6, -0.04, 0.016, 0.022), soft_edge=True)
    line(p, "bell-light", "bell", "light", up(ZBELL, .3), (-0.03, 0.2, -0.078, 0.006), (-0.026, 0.33, -0.064, 0.007), (-0.022, 0.48, -0.057, 0.006), role="texture")
    bow = [(0.0, 0.629, 0.0, 0.056), (0.001, 0.72, 0.0, 0.0562), (0.0, 0.812, 0.0, 0.056), (0.008, 0.852, 0.0, 0.0555), (0.031, 0.886, 0.0, 0.055), (0.065, 0.909, 0.0, 0.054), (0.105, 0.917, 0.0, 0.052), (0.145, 0.909, 0.0, 0.051), (0.179, 0.886, 0.0, 0.05), (0.202, 0.852, 0.0, 0.049), (0.21, 0.812, 0.0, 0.048)]
    line(p, "bottom-bow", "tuba", "brass", ZBOW, *bow, under=E1)
    line(p, "bow-guard", "tuba", "nickel", up(ZBOW), (0.0, 0.905, -0.012, 0.018), (0.046, 0.938, -0.014, 0.019), (0.105, 0.951, -0.014, 0.0195), (0.164, 0.938, -0.014, 0.019), (0.21, 0.905, -0.012, 0.018), role="texture")
    drop(p, "dent-wear", "tuba", "worn", up(ZBOW, .2), (0.2, 0.9, -0.035), (0.03, 0.036, 0.02))
    drop(p, "dent-pit", "tuba", "pit", up(ZBOW, .3), (0.207, 0.888, -0.045), (0.008, 0.011, 0.009))
    pen(p, "dent-crease", "tuba", "g", up(ZBOW, .4), (0.176, 0.93, -0.044), (0.198, 0.922, -0.052), (0.216, 0.9, -0.05), (0.222, 0.874, -0.04))
    branch = [(0.21, 0.812, 0.0, 0.048), (0.211, 0.68, 0.0, 0.046), (0.209, 0.54, 0.0, 0.043), (0.21, 0.4, 0.0, 0.04), (0.21, 0.279, 0.0, 0.038), (0.204, 0.255, 0.0, 0.0375), (0.186, 0.238, 0.0, 0.037), (0.1625, 0.231, 0.0, 0.037), (0.139, 0.238, 0.0, 0.037), (0.121, 0.255, 0.0, 0.0365), (0.115, 0.279, 0.0, 0.036), (0.116, 0.45, 0.0, 0.036), (0.115, 0.619, 0.0, 0.036)]
    line(p, "body-branch", "tuba", "brass", ZBR, *branch, under=E1)
    line(p, "branch-shade", "tuba", "brass2", up(ZBR), (0.232, 0.79, -0.03, 0.015), (0.236, 0.62, -0.03, 0.019), (0.233, 0.45, -0.028, 0.018), (0.23, 0.3, -0.026, 0.016), (0.214, 0.25, -0.025, 0.014), (0.186, 0.232, -0.024, 0.01), role="texture")
    line(p, "branch-light", "tuba", "light", up(ZBR, .2), (0.192, 0.77, -0.036, 0.006), (0.193, 0.67, -0.035, 0.007), (0.192, 0.63, -0.034, 0.006), role="texture")
    line(p, "hand-wear", "tuba", "worn", up(ZBR, .3), (0.21, 0.6, -0.004, 0.047), (0.209, 0.555, -0.004, 0.046), (0.21, 0.51, -0.004, 0.045), role="texture")
    for name, at, r in (("ferrule-stack", (0.0, 0.629, 0.0), 0.06), ("ferrule-branch", (0.21, 0.8, 0.0), 0.052), ("ferrule-top", (0.21, 0.29, 0.0), 0.042), ("ferrule-inner", (0.115, 0.6, 0.0), 0.04)):
        line(p, name, "tuba", "nickel", up(ZBR, .4), (at[0], at[1] - 0.011, at[2], r), (at[0], at[1] + 0.011, at[2], r), role="texture")
    pen(p, "bell-brace", "tuba", "g", up(ZBR, .5), (0.05, 0.47, -0.03), (0.085, 0.465, -0.03))
    pen(p, "bell-brace-high", "tuba", "g", up(ZBR, .5), (0.052, 0.7, -0.03), (0.165, 0.705, -0.03))
    line(p, "cross-bow", "tuba", "brass", ZX, (0.115, 0.619, 0.0, 0.03), (0.116, 0.622, -0.05, 0.027), (0.115, 0.619, -0.095, 0.024))
    front = [(0.115, 0.619, -0.095, 0.02), (0.116, 0.54, -0.095, 0.02), (0.115, 0.449, -0.095, 0.0195)]
    line(p, "front-branch", "tuba", "brass", ZFR, *front, under=E1)
    crook = [(0.115, 0.449, -0.095, 0.0195), (0.125, 0.424, -0.095, 0.019), (0.15, 0.414, -0.095, 0.019), (0.175, 0.424, -0.095, 0.019), (0.185, 0.449, -0.095, 0.0185)]
    line(p, "main-crook", "main-slide", "brass", ZFR, *crook, under=E1)
    line(p, "main-crook-shade", "main-slide", "brass2", up(ZFR), (0.152, 0.409, -0.106, 0.008), (0.174, 0.418, -0.106, 0.009), (0.186, 0.44, -0.106, 0.007), role="texture")
    ret = [(0.185, 0.449, -0.095, 0.018), (0.186, 0.58, -0.095, 0.0175), (0.185, 0.694, -0.095, 0.017), (0.172, 0.735, -0.095, 0.017), (0.145, 0.761, -0.095, 0.0165), (0.11, 0.772, -0.095, 0.016), (0.075, 0.76, -0.095, 0.0155), (0.052, 0.732, -0.095, 0.015), (0.045, 0.695, -0.095, 0.0145)]
    line(p, "return-tube", "tuba", "brass", ZRET, *ret, under=E1)
    line(p, "return-shade", "tuba", "brass2", up(ZRET), (0.196, 0.47, -0.105, 0.007), (0.197, 0.6, -0.105, 0.008), (0.194, 0.7, -0.105, 0.007), role="texture")
    line(p, "valve-line", "tuba", "nickel", below(ZV, .2), (0.045, 0.695, -0.095, 0.0125), (0.046, 0.58, -0.095, 0.012), (0.045, 0.474, -0.095, 0.0115), role="texture")
    lead = [(0.162, 0.369, 0.125, 0.008), (0.162, 0.369, 0.02, 0.0085), (0.162, 0.369, -0.06, 0.009), (0.152, 0.369, -0.085, 0.009), (0.128, 0.369, -0.095, 0.009), (0.08, 0.369, -0.095, 0.0095), (0.055, 0.379, -0.095, 0.01), (0.045, 0.404, -0.095, 0.0105), (0.045, 0.474, -0.095, 0.011)]
    line(p, "leadpipe", "tuba", "brass", ZLP, *lead, role="texture", under=E1)
    line(p, "leadpipe-wear", "tuba", "worn", up(ZLP), (0.162, 0.369, 0.12, 0.011), (0.162, 0.369, 0.07, 0.011), role="texture")
    drop(p, "receiver", "tuba", "nickel", up(ZLP, .2), (0.162, 0.369, 0.117), (0.013, 0.013, 0.02))
    pen(p, "leadpipe-brace", "tuba", "g", up(ZLP, .3), (0.162, 0.378, 0.04), (0.16, 0.42, 0.036))
    pen(p, "lever-rod", "tuba", "g", below(ZLV, .2), (0.115, 0.515, -0.137), (0.1155, 0.57, -0.138), (0.115, 0.622, -0.137))
    ends = (-0.05, -0.035, -0.068, -0.066)
    paddles = (0.514, 0.548, 0.586, 0.62)
    for n in range(4):
        y, yl = 0.499 + 0.055 * n, 0.529 + 0.026 * n
        drop(p, f"casing-{n + 1}", f"valve-{n + 1}", "nickel", ZV, (0.045, y, -0.097), (0.025, 0.0245, 0.028), role="body", n=9)
        drop(p, f"bearing-{n + 1}", f"valve-{n + 1}", "nickel2", up(ZV), (0.052, y - 0.008, -0.118), (0.014, 0.012, 0.01))
        line(p, f"stop-arm-{n + 1}", f"rotor-{n + 1}", "nickel2", up(ZV, .2), (0.045, y, -0.131, 0.007), (0.056, y + 0.011, -0.132, 0.005), (0.063, y + 0.019, -0.132, 0.004), role="texture")
        xe = ends[n]
        line(p, f"crook-{n + 1}", f"slide-{n + 1}", "nickel", ZCR, (0.02, y + 0.013, -0.095, 0.0075), (xe + 0.012, y + 0.0135, -0.095, 0.0075), (xe, y + 0.008, -0.095, 0.0075), (xe - 0.004, y, -0.095, 0.0075), (xe, y - 0.008, -0.095, 0.0075), (xe + 0.012, y - 0.0135, -0.095, 0.0075), (0.02, y - 0.013, -0.095, 0.0075), role="texture")
        line(p, f"lever-{n + 1}", f"lever-{n + 1}", "nickel2", ZLV, (0.05, y + 0.006, -0.134, 0.005), (0.09, (y + yl) / 2, -0.136, 0.005), (0.115, yl, -0.137, 0.006), (0.15, (yl + paddles[n]) / 2, -0.138, 0.007), (0.172, paddles[n], -0.139, 0.012), (0.19, paddles[n] - 0.002, -0.139, 0.011), role="texture")

    body(p, "flap", "flap", "tolex", ZFS, (0.09, 0.006, -1.19, 0.13, 0.006, 9), (0.1, 0.006, -1.126, 0.184, 0.006, 9), (0.089, 0.006, -1.095, 0.194, 0.006, 9), (0.092, 0.006, -0.9, 0.197, 0.006, 9), (0.09, 0.006, -0.695, 0.195, 0.006, 9), (0.056, 0.006, -0.555, 0.229, 0.006, 9), (0.023, 0.006, -0.415, 0.262, 0.006, 9), (0.021, 0.006, -0.31, 0.264, 0.006, 9), (0.0225, 0.006, -0.216, 0.262, 0.006, 9), axes=ALONG, role={E_: "texture", F_: "texture"}, under=E1)
    touch(p, "flap-shadow", "flap", "tolex2", below(ZFS, .35), (0.17, -0.0005, -0.25, 0.09, 0.0015, 3), (0.2, -0.0005, -0.42, 0.062, 0.0015, 3), (0.222, -0.0005, -0.62, 0.042, 0.0015, 3), (0.236, -0.0005, -0.84, 0.026, 0.0015, 3), (0.25, -0.0005, -1.02, 0.01, 0.0015, 3), axes=ALONG, soft_edge=True, views=E1, solid=False)
    touch(p, "flap-lining", "flap", "plush", ZFL, (0.09, 0.016, -1.172, 0.116, 0.004, 8), (0.099, 0.016, -1.12, 0.168, 0.004, 8), (0.089, 0.016, -1.09, 0.177, 0.004, 8), (0.093, 0.016, -0.9, 0.18, 0.004, 8), (0.09, 0.016, -0.7, 0.178, 0.004, 8), (0.057, 0.016, -0.56, 0.211, 0.004, 8), (0.023, 0.016, -0.42, 0.245, 0.004, 8), (0.021, 0.016, -0.31, 0.247, 0.004, 8), (0.0225, 0.016, -0.234, 0.245, 0.004, 8), axes=ALONG)
    touch(p, "flap-shade", "flap", "plush2", up(ZFL), (0.2, 0.0215, -1.11, 0.03, 0.003, 3), (0.228, 0.0215, -0.95, 0.034, 0.003, 3), (0.24, 0.0215, -0.75, 0.026, 0.003, 3), (0.248, 0.0215, -0.55, 0.014, 0.003, 3), (0.252, 0.0215, -0.4, 0.006, 0.003, 3), axes=ALONG, soft_edge=True)
    line(p, "plush-mark", "flap", "plush2", up(ZFL, .2), (-0.03, 0.0215, -0.63, 0.005, 0.003), (-0.012, 0.0216, -0.69, 0.012, 0.003), (0.03, 0.0214, -0.745, 0.02, 0.003), (0.085, 0.0216, -0.762, 0.024, 0.003), (0.135, 0.0214, -0.735, 0.018, 0.003), (0.165, 0.0215, -0.685, 0.01, 0.003), (0.176, 0.0216, -0.64, 0.004, 0.003), role="texture")
    pen(p, "flap-seam", "flap", "gc", up(ZFL, .3), (-0.2, 0.023, -0.26), (0.0, 0.023, -0.252), (0.24, 0.023, -0.26))
    grounds(s, [(-0.84, 0.0), (-0.3, 0.008), (0.34, 0.0), (0.4, -0.014), (-0.1, -0.03), (-0.8, -0.022)],
            [(-1.22, 0.0), (-0.5, 0.008), (0.26, 0.0), (0.32, -0.014), (-0.3, -0.03), (-1.16, -0.022)],
            [(0.3, 0.2), (0.306, 0.0), (0.3, -0.19), (0.318, -0.222), (0.345, -0.218), (0.36, -0.15), (0.354, 0.02), (0.34, 0.17)])


def s100(p):
    s = p.s
    body(p, "panel", "bag", "tolex", ZP, (0.022, 0.0, 0.23, 0.2625, 0.005, 8), (0.024, 0.222, 0.23, 0.2615, 0.005, 8), (0.091, 0.5, 0.23, 0.195, 0.005, 8), (0.089, 0.9, 0.23, 0.194, 0.005, 8), (0.1, 0.93, 0.23, 0.185, 0.005, 8), (0.09, 0.995, 0.23, 0.13, 0.005, 8), role={F_: "texture", P_: "texture"})
    touch(p, "lining", "bag", "plush", ZL, (0.022, 0.02, 0.22, 0.244, 0.005, 7), (0.024, 0.226, 0.22, 0.242, 0.005, 7), (0.091, 0.508, 0.22, 0.176, 0.005, 7), (0.089, 0.892, 0.22, 0.175, 0.005, 7), (0.099, 0.925, 0.22, 0.166, 0.005, 7), (0.09, 0.975, 0.22, 0.122, 0.005, 7))
    touch(p, "lining-deep", "bag", "plush2", up(ZL), (-0.125, 0.03, 0.208, 0.09, 0.007, 3), (-0.16, 0.12, 0.208, 0.05, 0.007, 3), (-0.168, 0.22, 0.208, 0.02, 0.007, 3), soft_edge=True)
    rim = band([(0.2748, 0.0098), (0.2741, 0.925), (0.217, 0.9853), (-0.035, 0.9846), (-0.0948, 0.898), (-0.0941, 0.502), (-0.2299, 0.222), (-0.2292, 0.0103)], 0.0, 0.01, 0.215)
    line(p, "gusset", "bag", "tolex", ZG, *rim, role={E_: "texture"}, under=FP)
    touch(p, "side-shade", "bag", "tolex2", up(ZG), (0.293, 0.04, 0.04, 0.008, 0.16, 3), (0.293, 0.2, 0.08, 0.008, 0.12, 3), (0.293, 0.42, 0.115, 0.008, 0.085, 3), (0.293, 0.66, 0.14, 0.008, 0.06, 3), (0.293, 0.86, 0.172, 0.008, 0.028, 3), soft_edge=True)
    drop(p, "side-core", "bag", "tolex3", up(ZG, .2), (0.298, 0.045, 0.12), (0.006, 0.024, 0.07))
    touch(p, "top-shade", "bag", "tolex2", up(ZG), (0.152, 1.0, -0.2, 0.062, 0.005, 3), (0.175, 1.0, -0.1, 0.04, 0.005, 3), (0.198, 1.0, 0.02, 0.016, 0.005, 3), (0.209, 1.0, 0.13, 0.004, 0.005, 3), axes=ALONG, soft_edge=True)
    drop(p, "patch", "bag", "patch", up(ZG, .3), (0.293, 0.3, -0.09), (0.007, 0.065, 0.05))
    pen(p, "zip", "bag", "gc", up(ZG, .4), (0.288, 0.06, -0.2), (0.289, 0.5, -0.204), (0.288, 0.88, -0.2), r=.004)
    line(p, "handle", "bag", "web", ZH, (0.294, 0.43, 0.0, 0.011, 0.016), (0.313, 0.458, 0.001, 0.011, 0.016), (0.319, 0.5, 0.0, 0.011, 0.016), (0.313, 0.543, -0.001, 0.011, 0.016), (0.294, 0.57, 0.0, 0.011, 0.016), role="texture")
    drop(p, "pocket-bottom", "bag", "tolex2", below(ZPK, .2), (-0.146, 0.567, 0.0), (0.034, 0.006, 0.064))
    line(p, "mouthpiece", "mouthpiece", "silver", ZMP, (-0.145, 0.587, -0.045, 0.009), (-0.145, 0.587, 0.005, 0.011), (-0.145, 0.587, 0.03, 0.02), (-0.145, 0.587, 0.04, 0.024), role="texture")
    line(p, "pocket", "bag", "tolex", ZPK, (-0.113, 0.607, -0.062, 0.0075, 0.043), (-0.113, 0.607, 0.062, 0.0075, 0.043), (-0.146, 0.607, 0.064, 0.0075, 0.043), (-0.178, 0.607, 0.062, 0.0075, 0.043), (-0.178, 0.607, -0.062, 0.0075, 0.043), (-0.146, 0.607, -0.064, 0.0075, 0.043), (-0.113, 0.607, -0.062, 0.0075, 0.043))

    body(p, "stand-base", "stand", "steel", ZSB, (-0.66, 0.0, 0.077, 0.14, 0.14), (-0.66, 0.02, 0.078, 0.141, 0.139), (-0.66, 0.03, 0.077, 0.13, 0.131))
    touch(p, "stand-base-shade", "stand", "steel2", up(ZSB), (-0.598, 0.008, 0.03, 0.075, 0.09), (-0.596, 0.04, 0.03, 0.07, 0.085))
    line(p, "stand-column", "stand", "steel2", ZSC, (-0.66, 0.03, 0.077, 0.016), (-0.658, 0.3, 0.078, 0.0165), (-0.66, 0.556, 0.077, 0.016), role="texture")
    line(p, "stand-cradle", "stand", "steel2", ZSU, (-0.731, 0.576, 0.077, 0.015, 0.04), (-0.722, 0.556, 0.077, 0.015, 0.04), (-0.66, 0.553, 0.077, 0.015, 0.04), (-0.598, 0.556, 0.077, 0.015, 0.04), (-0.589, 0.576, 0.077, 0.015, 0.04), role="texture")

    wall = [(0.34, 0.056), (0.6, 0.068), (0.76, 0.086), (0.85, 0.114), (0.905, 0.15), (0.935, 0.186), (0.95, 0.213)]
    body(p, "bell", "bell", "brass", ZBELL, *[(0.0, 0.969 - u, 0.0, r, r) for u, r in reversed(wall)], solid=False, under=E1)
    shell(p, "bell", "brass", wall + [(u, r - 0.005) for u, r in reversed(wall)])
    edge(p, "bell-rim", "worn", up(ZBELL), 0.033, 0.2, 0.014)
    mouth(p, ZBELL, 0.016, 0.194, ("brass2", 0.052, -0.045, 0.118, 0.122), ("nickel2", 0.008, -0.006, 0.062, 0.058))
    shell(p, "bell-rim", "worn", [(0.919, 0.167), (0.935, 0.19), (0.95, 0.217), (0.95, 0.213), (0.935, 0.186), (0.919, 0.163)], role="texture")
    touch(p, "bell-shade", "bell", "brass2", up(ZBELL, .2), (0.08, 0.125, -0.074, 0.034, 0.06), (0.052, 0.25, -0.056, 0.028, 0.042), (0.04, 0.44, -0.05, 0.022, 0.032), (0.034, 0.6, -0.045, 0.016, 0.024), soft_edge=True)
    line(p, "bottom-bow", "tuba", "brass", ZBOW, (0.0, 0.629, 0.0, 0.056), (0.0, 0.812, 0.0, 0.056), (0.014, 0.865, 0.0, 0.055), (0.053, 0.903, 0.0, 0.054), (0.105, 0.917, 0.0, 0.052), (0.157, 0.903, 0.0, 0.051), (0.196, 0.865, 0.0, 0.049), (0.21, 0.812, 0.0, 0.048), under=E1)
    line(p, "bow-guard", "tuba", "nickel", up(ZBOW), (0.002, 0.9, -0.014, 0.021), (0.052, 0.94, -0.016, 0.022), (0.105, 0.95, -0.016, 0.022), (0.16, 0.939, -0.016, 0.022), (0.208, 0.9, -0.014, 0.021), role="texture")
    drop(p, "bow-wear", "tuba", "worn", up(ZBOW, .2), (0.2, 0.895, -0.04), (0.03, 0.036, 0.022))
    line(p, "body-branch", "tuba", "brass", ZBR, (0.21, 0.812, 0.0, 0.048), (0.211, 0.55, 0.0, 0.043), (0.21, 0.279, 0.0, 0.038), (0.198, 0.246, 0.0, 0.037), (0.1625, 0.231, 0.0, 0.037), (0.127, 0.246, 0.0, 0.037), (0.115, 0.279, 0.0, 0.036), (0.115, 0.619, 0.0, 0.036), under=E1)
    line(p, "branch-shade", "tuba", "brass2", up(ZBR), (0.233, 0.78, -0.034, 0.016), (0.237, 0.55, -0.032, 0.02), (0.232, 0.3, -0.03, 0.017), (0.205, 0.24, -0.028, 0.012), role="texture")
    line(p, "hand-wear", "tuba", "worn", up(ZBR, .3), (0.21, 0.61, -0.005, 0.047), (0.21, 0.52, -0.005, 0.0455), role="texture")
    line(p, "cross-bow", "tuba", "brass", ZX, (0.115, 0.619, 0.0, 0.03), (0.115, 0.619, -0.095, 0.025), role="texture")
    line(p, "front-branch", "tuba", "brass", ZFR, (0.115, 0.619, -0.095, 0.02), (0.116, 0.53, -0.095, 0.02), (0.115, 0.449, -0.095, 0.02), role="texture", under=E1)
    line(p, "main-crook", "main-slide", "brass", ZFR, (0.115, 0.449, -0.095, 0.02), (0.126, 0.422, -0.095, 0.02), (0.15, 0.413, -0.095, 0.02), (0.174, 0.422, -0.095, 0.02), (0.185, 0.449, -0.095, 0.02), role="texture", under=E1)
    line(p, "return-tube", "tuba", "brass", ZRET, (0.185, 0.449, -0.095, 0.019), (0.185, 0.694, -0.095, 0.018), (0.168, 0.742, -0.095, 0.018), (0.115, 0.771, -0.095, 0.017), (0.064, 0.748, -0.095, 0.016), (0.045, 0.695, -0.095, 0.016), (0.045, 0.474, -0.095, 0.015), role="texture", under=E1)
    line(p, "leadpipe", "tuba", "brass2", ZLP, (0.162, 0.369, 0.125, 0.015), (0.1626, 0.3697, 0.02, 0.015), (0.1618, 0.3688, -0.062, 0.015), (0.153, 0.3693, -0.086, 0.015), (0.128, 0.3688, -0.0953, 0.015), (0.08, 0.3695, -0.0948, 0.015), (0.0555, 0.379, -0.0952, 0.015), (0.0455, 0.404, -0.0949, 0.015), (0.0448, 0.474, -0.0951, 0.015), role="texture")
    ends = (-0.05, -0.034, -0.066, -0.068)
    paddles = (0.512, 0.548, 0.588, 0.622)
    for n in range(4):
        y, yl = 0.499 + 0.055 * n, 0.529 + 0.026 * n
        drop(p, f"casing-{n + 1}", f"valve-{n + 1}", "nickel", ZV, (0.045, y, -0.098), (0.026, 0.025, 0.03), role="body")
        line(p, f"crook-{n + 1}", f"slide-{n + 1}", "nickel", ZCR, (0.018, y, -0.095, 0.017), (ends[n] + 0.017, y + 0.001, -0.095, 0.017), role="texture")
        line(p, f"lever-{n + 1}", f"lever-{n + 1}", "nickel2", ZLV, (0.06, y, -0.135, 0.0075), (0.115, yl, -0.137, 0.0075), (0.165, paddles[n], -0.139, 0.012), (0.19, paddles[n], -0.139, 0.012), role="texture")

    body(p, "flap", "flap", "tolex", ZFS, (0.09, 0.006, -1.19, 0.13, 0.006, 8), (0.1, 0.006, -1.125, 0.185, 0.006, 8), (0.09, 0.006, -1.095, 0.195, 0.006, 8), (0.091, 0.006, -0.695, 0.196, 0.006, 8), (0.022, 0.006, -0.415, 0.2625, 0.006, 8), (0.0225, 0.006, -0.216, 0.2615, 0.006, 8), axes=ALONG, role={E_: "texture", F_: "texture"}, under=E1)
    touch(p, "flap-shadow", "flap", "tolex2", below(ZFS, .35), (0.172, -0.0005, -0.26, 0.086, 0.0015, 3), (0.206, -0.0005, -0.5, 0.056, 0.0015, 3), (0.23, -0.0005, -0.78, 0.032, 0.0015, 3), (0.248, -0.0005, -1.0, 0.012, 0.0015, 3), axes=ALONG, soft_edge=True, views=E1, solid=False)
    touch(p, "flap-lining", "flap", "plush", ZFL, (0.09, 0.016, -1.17, 0.113, 0.004, 7), (0.099, 0.016, -1.118, 0.166, 0.004, 7), (0.09, 0.016, -1.088, 0.176, 0.004, 7), (0.091, 0.016, -0.7, 0.177, 0.004, 7), (0.022, 0.016, -0.42, 0.243, 0.004, 7), (0.0225, 0.016, -0.236, 0.242, 0.004, 7), axes=ALONG)
    touch(p, "flap-shade", "flap", "plush2", up(ZFL), (0.205, 0.0215, -1.1, 0.03, 0.004, 3), (0.232, 0.0215, -0.88, 0.032, 0.004, 3), (0.244, 0.0215, -0.62, 0.02, 0.004, 3), (0.252, 0.0215, -0.42, 0.006, 0.004, 3), axes=ALONG, soft_edge=True)
    line(p, "plush-mark", "flap", "plush2", up(ZFL, .2), (-0.025, 0.0215, -0.64, 0.006, 0.004), (0.02, 0.0216, -0.735, 0.02, 0.004), (0.09, 0.0214, -0.76, 0.026, 0.004), (0.15, 0.0216, -0.71, 0.016, 0.004), (0.174, 0.0215, -0.645, 0.005, 0.004), role="texture")
    pen(p, "flap-seam", "flap", "gc", up(ZFL, .3), (-0.2, 0.024, -0.262), (0.02, 0.024, -0.25), (0.24, 0.024, -0.262), r=.004)
    grounds(s, [(-0.84, 0.0), (-0.25, 0.012), (0.34, 0.0), (0.42, -0.024), (-0.1, -0.05), (-0.8, -0.036)],
            [(-1.22, 0.0), (-0.5, 0.012), (0.26, 0.0), (0.34, -0.024), (-0.3, -0.05), (-1.16, -0.036)],
            [(0.3, 0.2), (0.305, -0.02), (0.3, -0.19), (0.325, -0.222), (0.365, -0.215), (0.385, -0.12), (0.378, 0.04), (0.36, 0.16)])


def s200(p):
    s = p.s
    body(p, "panel", "bag", "tolex", ZP, (0.0225, 0.0, 0.228, 0.262, 0.007, 7), (0.0225, 0.22, 0.228, 0.262, 0.007, 7), (0.09, 0.5, 0.228, 0.195, 0.007, 7), (0.09, 0.915, 0.228, 0.193, 0.007, 7), (0.09, 0.995, 0.228, 0.13, 0.007, 7), role={F_: "texture", P_: "texture"})
    touch(p, "lining", "bag", "plush", ZL, (0.0225, 0.025, 0.215, 0.238, 0.006, 6), (0.0225, 0.228, 0.215, 0.238, 0.006, 6), (0.09, 0.51, 0.215, 0.171, 0.006, 6), (0.09, 0.905, 0.215, 0.168, 0.006, 6), (0.09, 0.97, 0.215, 0.115, 0.006, 6))
    touch(p, "lining-deep", "bag", "plush2", up(ZL), (-0.13, 0.04, 0.199, 0.08, 0.01, 3), (-0.165, 0.14, 0.199, 0.045, 0.01, 3), (-0.17, 0.23, 0.199, 0.018, 0.01, 3), soft_edge=True)
    rim = band([(0.2721, 0.0118), (0.2729, 0.925), (0.215, 0.9826), (-0.033, 0.9833), (-0.0921, 0.895), (-0.0929, 0.505), (-0.2271, 0.225), (-0.2278, 0.0123)], 0.0, 0.012, 0.215)
    line(p, "gusset", "bag", "tolex", ZG, *rim, role={E_: "texture"}, under=FP)
    touch(p, "side-shade", "bag", "tolex2", up(ZG), (0.298, 0.05, 0.045, 0.014, 0.155, 3), (0.298, 0.25, 0.095, 0.014, 0.105, 3), (0.298, 0.55, 0.135, 0.014, 0.065, 3), (0.298, 0.82, 0.17, 0.014, 0.03, 3), soft_edge=True)
    touch(p, "top-shade", "bag", "tolex2", up(ZG), (0.155, 1.004, -0.2, 0.058, 0.009, 3), (0.18, 1.004, -0.08, 0.034, 0.009, 3), (0.205, 1.004, 0.08, 0.008, 0.009, 3), axes=ALONG, soft_edge=True)
    drop(p, "handle", "bag", "web", ZH, (0.303, 0.5, 0.0), (0.02, 0.075, 0.03))
    drop(p, "pocket-bottom", "bag", "tolex2", below(ZPK, .2), (-0.146, 0.57, 0.0), (0.034, 0.008, 0.062))
    drop(p, "mouthpiece", "mouthpiece", "silver", ZMP, (-0.145, 0.604, 0.0), (0.022, 0.03, 0.044))
    line(p, "pocket", "bag", "tolex", ZPK, (-0.118, 0.607, -0.058, 0.012, 0.043), (-0.118, 0.607, 0.058, 0.012, 0.043), (-0.146, 0.607, 0.06, 0.012, 0.043), (-0.174, 0.607, 0.058, 0.012, 0.043), (-0.174, 0.607, -0.058, 0.012, 0.043), (-0.146, 0.607, -0.06, 0.012, 0.043), (-0.118, 0.607, -0.058, 0.012, 0.043), role="texture")

    body(p, "stand-base", "stand", "steel", ZSB, (-0.66, 0.0, 0.077, 0.14, 0.14), (-0.66, 0.03, 0.077, 0.136, 0.137))
    drop(p, "stand-base-shade", "stand", "steel2", up(ZSB), (-0.6, 0.03, 0.035), (0.07, 0.022, 0.085))
    line(p, "stand-column", "stand", "steel2", ZSC, (-0.66, 0.03, 0.077, 0.03), (-0.66, 0.556, 0.077, 0.03), role="texture")
    body(p, "stand-cradle", "stand", "steel2", ZSU, (-0.66, 0.535, 0.077, 0.075, 0.04, 4), (-0.66, 0.588, 0.077, 0.075, 0.04, 4), role="texture")

    wall = [(0.34, 0.056), (0.66, 0.072), (0.82, 0.102), (0.9, 0.152), (0.95, 0.213)]
    body(p, "bell", "bell", "brass", ZBELL, *[(0.0, 0.969 - u, 0.0, r, r) for u, r in reversed(wall)], solid=False, under=E1)
    shell(p, "bell", "brass", wall + [(u, r - 0.008) for u, r in reversed(wall)])
    mouth(p, ZBELL, 0.014, 0.205, ("brass2", 0.05, -0.045, 0.11, 0.115))
    touch(p, "bell-shade", "bell", "brass2", up(ZBELL, .2), (0.078, 0.14, -0.085, 0.045, 0.07), (0.048, 0.33, -0.06, 0.032, 0.05), (0.036, 0.58, -0.055, 0.02, 0.035), soft_edge=True)
    line(p, "bottom-bow", "tuba", "brass", ZBOW, (0.0, 0.629, 0.0, 0.056), (0.0, 0.812, 0.0, 0.056), (0.03, 0.885, 0.0, 0.054), (0.105, 0.917, 0.0, 0.052), (0.18, 0.885, 0.0, 0.05), (0.21, 0.812, 0.0, 0.048), under=E1)
    drop(p, "bow-wear", "tuba", "worn", up(ZBOW, .2), (0.192, 0.9, -0.04), (0.04, 0.045, 0.03))
    line(p, "body-branch", "tuba", "brass", ZBR, (0.21, 0.812, 0.0, 0.048), (0.21, 0.279, 0.0, 0.04), (0.196, 0.243, 0.0, 0.039), (0.1625, 0.231, 0.0, 0.038), (0.129, 0.243, 0.0, 0.038), (0.115, 0.279, 0.0, 0.037), (0.115, 0.619, 0.0, 0.036), under=E1)
    line(p, "branch-shade", "tuba", "brass2", up(ZBR), (0.236, 0.76, -0.04, 0.02), (0.24, 0.52, -0.04, 0.024), (0.232, 0.3, -0.036, 0.018), role="texture")
    line(p, "front-loop", "tuba", "brass", ZFR, (0.115, 0.619, -0.045, 0.026), (0.115, 0.6, -0.095, 0.025), (0.115, 0.449, -0.095, 0.025), (0.15, 0.416, -0.095, 0.025), (0.185, 0.449, -0.095, 0.025), (0.185, 0.69, -0.095, 0.025), (0.15, 0.752, -0.095, 0.025), (0.09, 0.745, -0.095, 0.025), role="texture", under=E1)
    body(p, "valves", "tuba", "nickel", ZV, (0.045, 0.472, -0.098, 0.028, 0.028), (0.046, 0.53, -0.099, 0.035, 0.032), (0.043, 0.59, -0.098, 0.034, 0.032), (0.046, 0.655, -0.099, 0.035, 0.032), (0.044, 0.7, -0.098, 0.027, 0.027))
    line(p, "slides-low", "tuba", "nickel", ZCR, (0.02, 0.528, -0.095, 0.031, 0.018), (-0.038, 0.527, -0.095, 0.031, 0.018), (-0.062, 0.53, -0.095, 0.024, 0.017), role="texture")
    line(p, "slides-high", "tuba", "nickel", ZCR, (0.02, 0.638, -0.095, 0.031, 0.018), (-0.022, 0.639, -0.095, 0.031, 0.018), (-0.044, 0.636, -0.095, 0.024, 0.017), role="texture")
    drop(p, "levers", "tuba", "nickel2", ZLV, (0.118, 0.566, -0.128), (0.066, 0.046, 0.012))
    line(p, "leadpipe", "tuba", "brass2", ZLP, (0.162, 0.369, 0.125, 0.022), (0.1627, 0.3698, 0.02, 0.022), (0.1616, 0.3687, -0.06, 0.022), (0.148, 0.3694, -0.088, 0.022), (0.105, 0.3688, -0.0953, 0.022), (0.066, 0.378, -0.0948, 0.022), (0.0465, 0.41, -0.0952, 0.022), (0.0452, 0.462, -0.0949, 0.022), role="texture")

    body(p, "flap", "flap", "tolex", ZFS, (0.09, 0.006, -1.19, 0.13, 0.006, 7), (0.09, 0.006, -1.11, 0.193, 0.006, 7), (0.09, 0.006, -0.695, 0.195, 0.006, 7), (0.0225, 0.006, -0.415, 0.262, 0.006, 7), (0.0225, 0.006, -0.216, 0.262, 0.006, 7), axes=ALONG, role={E_: "texture", F_: "texture"}, under=E1)
    touch(p, "flap-shadow", "flap", "tolex2", below(ZFS, .35), (0.17, -0.0005, -0.27, 0.08, 0.0015, 3), (0.212, -0.0005, -0.58, 0.046, 0.0015, 3), (0.238, -0.0005, -0.95, 0.016, 0.0015, 3), axes=ALONG, soft_edge=True, views=E1, solid=False)
    touch(p, "flap-lining", "flap", "plush", ZFL, (0.09, 0.016, -1.165, 0.106, 0.004, 6), (0.09, 0.016, -1.1, 0.168, 0.004, 6), (0.09, 0.016, -0.705, 0.17, 0.004, 6), (0.0225, 0.016, -0.425, 0.237, 0.004, 6), (0.0225, 0.016, -0.24, 0.237, 0.004, 6), axes=ALONG)
    touch(p, "flap-shade", "flap", "plush2", up(ZFL), (0.2, 0.024, -1.08, 0.03, 0.006, 3), (0.226, 0.024, -0.8, 0.034, 0.006, 3), (0.244, 0.024, -0.5, 0.012, 0.006, 3), axes=ALONG, soft_edge=True)
    grounds(s, [(-0.84, 0.0), (-0.2, 0.02), (0.35, 0.0), (0.46, -0.05), (-0.1, -0.1), (-0.8, -0.07)],
            [(-1.22, 0.0), (-0.5, 0.02), (0.27, 0.0), (0.37, -0.05), (-0.3, -0.1), (-1.15, -0.07)],
            [(0.3, 0.2), (0.305, -0.18), (0.34, -0.222), (0.4, -0.208), (0.425, -0.08), (0.4, 0.13)])


def s500(p):
    s = p.s
    body(p, "panel", "bag", "tolex", ZP, (0.0225, 0.0, 0.225, 0.262, 0.01, 6), (0.0225, 0.22, 0.225, 0.262, 0.01, 6), (0.09, 0.5, 0.225, 0.195, 0.01, 6), (0.09, 0.92, 0.225, 0.19, 0.01, 6), (0.09, 0.995, 0.225, 0.13, 0.01, 6), role={F_: "texture", P_: "texture"})
    touch(p, "lining", "bag", "plush", ZL, (0.0225, 0.04, 0.2, 0.225, 0.015, 5), (0.0225, 0.23, 0.2, 0.225, 0.015, 5), (0.09, 0.52, 0.2, 0.158, 0.015, 5), (0.09, 0.955, 0.2, 0.12, 0.015, 5))
    rim = band([(0.2699, 0.0148), (0.2691, 0.922), (0.212, 0.9797), (-0.03, 0.9803), (-0.0891, 0.892), (-0.0899, 0.507), (-0.2249, 0.227), (-0.2241, 0.0153)], 0.0, 0.015, 0.215)
    line(p, "gusset", "bag", "tolex", ZG, *rim, role={E_: "texture", P_: "texture"}, under=FP)
    touch(p, "side-shade", "bag", "tolex2", up(ZG), (0.305, 0.06, 0.08, 0.02, 0.12, 3), (0.305, 0.45, 0.12, 0.02, 0.08, 3), (0.305, 0.75, 0.16, 0.02, 0.035, 3), soft_edge=True)
    body(p, "stand", "stand", "steel2", ZSB, (-0.66, 0.0, 0.077, 0.14, 0.14), (-0.66, 0.07, 0.077, 0.13, 0.13), (-0.66, 0.1, 0.077, 0.045, 0.045), (-0.66, 0.5, 0.077, 0.045, 0.045), (-0.66, 0.53, 0.077, 0.075, 0.06), (-0.66, 0.588, 0.077, 0.075, 0.06), role="texture")
    body(p, "bell", "bell", "brass", ZBELL, (0.0, 0.019, 0.0, 0.213, 0.213), (0.0, 0.07, 0.0, 0.15, 0.15), (0.0, 0.17, 0.0, 0.1, 0.1), (0.0, 0.35, 0.0, 0.075, 0.075), (0.0, 0.629, 0.0, 0.07, 0.07), role="texture", under=E1)
    mouth(p, ZBELL, 0.012, 0.2, ("brass2", 0.045, -0.04, 0.115, 0.12))
    body(p, "body", "tuba", "brass", ZBR, (0.14, 0.2, 0.0, 0.07, 0.06), (0.158, 0.3, 0.0, 0.1, 0.065), (0.15, 0.6, 0.0, 0.108, 0.07), (0.1, 0.82, 0.0, 0.16, 0.075), (0.105, 0.93, 0.0, 0.12, 0.07), (0.105, 0.969, 0.0, 0.05, 0.04), role="texture", under=E1)
    touch(p, "body-shade", "tuba", "brass2", up(ZBR), (0.2, 0.3, -0.05, 0.045, 0.055), (0.215, 0.55, -0.055, 0.045, 0.06), (0.2, 0.82, -0.05, 0.045, 0.055), soft_edge=True)
    drop(p, "valves", "tuba", "nickel2", ZV, (0.03, 0.58, -0.085), (0.08, 0.13, 0.06))
    body(p, "flap", "flap", "tolex", ZFS, (0.09, 0.01, -1.19, 0.13, 0.01, 6), (0.09, 0.01, -1.1, 0.19, 0.01, 6), (0.09, 0.01, -0.695, 0.195, 0.01, 6), (0.0225, 0.01, -0.415, 0.262, 0.01, 6), (0.0225, 0.01, -0.216, 0.262, 0.01, 6), axes=ALONG, role={E_: "texture", F_: "texture"}, under=E1)
    touch(p, "flap-shadow", "flap", "tolex2", below(ZFS, .35), (0.165, -0.0005, -0.3, 0.07, 0.0015, 3), (0.2, -0.0005, -0.6, 0.05, 0.0015, 3), (0.225, -0.0005, -0.92, 0.022, 0.0015, 3), axes=ALONG, soft_edge=True, views=E1, solid=False)
    touch(p, "flap-lining", "flap", "plush", ZFL, (0.09, 0.028, -1.15, 0.1, 0.008, 5), (0.09, 0.028, -1.08, 0.155, 0.008, 5), (0.09, 0.028, -0.71, 0.158, 0.008, 5), (0.0225, 0.028, -0.43, 0.225, 0.008, 5), (0.0225, 0.028, -0.25, 0.225, 0.008, 5), axes=ALONG)
    touch(p, "flap-shade", "flap", "plush2", up(ZFL), (0.19, 0.044, -1.05, 0.04, 0.012, 3), (0.215, 0.044, -0.78, 0.045, 0.012, 3), (0.235, 0.044, -0.5, 0.02, 0.012, 3), axes=ALONG, soft_edge=True)
    grounds(s, [(-0.84, 0.0), (0.38, 0.0), (0.6, -0.12), (0.0, -0.2), (-0.75, -0.16)],
            [(-1.22, 0.0), (0.28, 0.0), (0.5, -0.12), (-0.2, -0.2), (-1.1, -0.16)],
            [(0.31, 0.15), (0.31, -0.19), (0.42, -0.225), (0.53, -0.17), (0.54, 0.0), (0.47, 0.12)])


SHEETS = [
    (50, s50,
     [("The tuba on its bell in the open bag: the wide flare on the floor, the conical stack, the fat U of bottom bow and branches, the four rotor drums with their paddles and slide crooks in front, all pale ochre and grey before the blue plush; the flap lies in front, the thin stand beside.",
       "Die Tuba auf dem Schallstück in der offenen Tasche: der weite Trichter am Boden, der konische Stock, das dicke U aus Unterbogen und Zweigen, davor die vier Ventiltrommeln mit Drückern und Zugbögen, alles heller Ocker und Grau vor dem blauen Plüsch; die Klappe liegt davor, der dünne Ständer daneben."),
      ("Bag 525 x 995 x 450 mm, flap 975 mm long, bell 426 mm, tubes at true width down to the 15 mm valve slides; pencil strokes 5 mm, gusset 20 mm.",
       "Tasche 525 x 995 x 450 mm, Klappe 975 mm lang, Schallstück 426 mm, Rohre in wahrer Breite bis zu den 15 mm starken Ventilzügen; Bleistiftstriche 5 mm, Steg 20 mm."),
      ("Gusset as one closed band, slide stubs inside their crooks, valve caps as one dark touch each, lever linkage as one stroke, five ferrules as four grey bands.",
       "Steg als ein geschlossenes Band, Zugstutzen in ihren Bögen, Ventildeckel je ein dunkler Tupfer, Hebelgestänge je ein Strich, fünf Zwingen als vier graue Bänder."),
      ("Zip teeth, strap adjusters, base scuff on the back, lever posts, water keys.", "Reissverschlusszähne, Gurtversteller, Scheuerstelle am Boden hinten, Hebelböckchen, Wasserklappen.")],
     [("Hollow bag (panel, lining, closed gusset band), flap in two layers, hollow bell shell with a sienna rim, every tube a soft line, every valve, crook, stop arm and lever a body on its own bone; touches stand 4 to 20 mm proud.",
       "Hohle Tasche (Rückwand, Futter, geschlossenes Stegband), Klappe in zwei Lagen, hohle Schallstückschale mit Sienarand, jedes Rohr eine weiche Linie, jedes Ventil, jeder Bogen, Anschlagflügel und Hebel ein Körper auf eigenem Knochen; Tupfer stehen 4 bis 20 mm vor."),
      ("As the 1:50 drawing; bell wall 4 mm, gusset 20 mm, pocket wall 10 mm.", "Wie die Zeichnung 1:50; Schallstückwand 4 mm, Steg 20 mm, Taschenwand 10 mm."),
      ("The dent is a sienna and a sepia drop with a pencil crease, not a pressed form; the pocket is a band with a floor.", "Die Delle ist ein Siena- und ein Sepiatropfen mit Bleistiftknick, keine eingedrückte Form; die Zubehörtasche ist ein Band mit Boden."),
      ("Ground wash (paint on the paper).", "Bodenlavierung (Farbe auf dem Papier).")]),
    (100, s100,
     [("Bell, stack and the U of the branches in pale ochre with one full touch each before the blue lining, four grey drums with four dark paddles and four pale crooks, the bag a grey rim round it, the flap a blue field on the floor.",
       "Schallstück, Stock und das U der Zweige in hellem Ocker mit je einem vollen Tupfer vor dem blauen Futter, vier graue Trommeln mit vier dunklen Drückern und vier hellen Bögen, die Tasche ein grauer Rand darum, die Klappe ein blaues Feld am Boden."),
      ("Front tubing painted 40 mm wide without a line, leadpipe 30 mm, crooks 34 mm, levers 15 to 24 mm, stand column 32 mm.",
       "Vorderes Rohrwerk 40 mm breit ohne Linie gemalt, Mundrohr 30 mm, Bögen 34 mm, Hebel 15 bis 24 mm, Ständersäule 32 mm."),
      ("Return tube, small bow and valve line are one stroke; each crook one stroke; caps merge into the drums.", "Rücklaufrohr, kleiner Bogen und Ventilstrang sind ein Strich; jeder Zugbogen ein Strich; Deckel gehen in den Trommeln auf."),
      ("Dent crease, ferrules, braces, stop arms, straps, stand clamp, all pencil but zip and seam.", "Dellenknick, Zwingen, Stützen, Anschlagflügel, Gurte, Ständerklemme, aller Bleistift ausser Reissverschluss und Naht.")],
     [("Hollow bag and bell as at 1:50 with fewer sections; valves, crooks and levers each one body on its own bone.", "Hohle Tasche und hohles Schallstück wie 1:50 mit weniger Schnitten; Ventile, Bögen und Hebel je ein Körper auf eigenem Knochen."),
      ("As the 1:100 drawing; bell wall 5 mm, touches 8 to 30 mm proud.", "Wie die Zeichnung 1:100; Schallstückwand 5 mm, Tupfer 8 bis 30 mm vorstehend."),
      ("The worn bow is one sienna drop under the nickel guard.", "Der abgeriebene Bogen ist ein Sienatropfen unter der Neusilberkappe."),
      ("Ground wash (paint on the paper).", "Bodenlavierung (Farbe auf dem Papier).")]),
    (200, s200,
     [("One wash per mass: bell, bow, branch loop, one grey valve column with two slide strokes and a dark lever touch, the front tubing one ochre loop, before a blue field in a grey rim; flap and stand beside.",
       "Eine Lavierung je Masse: Schallstück, Bogen, Zweigschleife, eine graue Ventilsäule mit zwei Zugstrichen und dunklem Hebeltupfer, das vordere Rohrwerk eine Ockerschleife, vor einem blauen Feld im grauen Rand; Klappe und Ständer daneben."),
      ("Front loop and leadpipe painted 50 mm wide, stand column 60 mm, gusset 24 mm.", "Vordere Schleife und Mundrohr 50 mm breit gemalt, Ständersäule 60 mm, Steg 24 mm."),
      ("The valves are one column, the slides two strokes, the levers one touch, cross bow and front tubing one loop, the pocket one ring with the mouthpiece as a pale drop.",
       "Die Ventile sind eine Säule, die Züge zwei Striche, die Hebel ein Tupfer, Querbogen und vorderes Rohrwerk eine Schleife, die Zubehörtasche ein Ring mit dem Mundstück als hellem Tropfen."),
      ("Bow guard, hand band, rim band, patch, pencil details; of the traces only the sienna touch on the bow.", "Bogenkappe, Griffband, Randband, Flicken, Bleistiftdetails; von den Spuren nur der Sienatupfer am Bogen.")],
     [("Hollow bag (panel, lining, gusset band) and hollow bell shell; bow, branch, front loop, valve column, two slide strokes, lever touch, leadpipe, stand in three bodies.",
       "Hohle Tasche (Rückwand, Futter, Stegband) und hohle Schallstückschale; Bogen, Zweig, vordere Schleife, Ventilsäule, zwei Zugstriche, Hebeltupfer, Mundrohr, Ständer in drei Körpern."),
      ("As the 1:200 drawing; bell wall 8 mm, touches 15 to 40 mm proud.", "Wie die Zeichnung 1:200; Schallstückwand 8 mm, Tupfer 15 bis 40 mm vorstehend."),
      ("The pocket is one open ring with a floor; slides and levers ride on the tuba, their travel is below the smallest wash.", "Die Zubehörtasche ist ein offener Ring mit Boden; Züge und Hebel sitzen auf der Tuba, ihr Weg liegt unter der kleinsten Lavierung."),
      ("Ground wash (paint on the paper).", "Bodenlavierung (Farbe auf dem Papier).")]),
    (500, s500,
     [("The sign: a grey-rimmed blue blot with a pale ochre flare and loop in it and one dark valve drop, a blue tongue on the floor, a dark stand beside, on a blue dash.",
       "Das Zeichen: ein grau gerandeter blauer Fleck mit hellem Ockertrichter und Schleife darin und einem dunklen Ventiltropfen, eine blaue Zunge am Boden, ein dunkler Ständer daneben, auf blauem Strich."),
      ("Envelope 1.13 x 1.0 x 1.43 m; the loop of the body is one mass 200 mm wide, the stand column 90 mm, the gusset 30 mm.", "Hülle 1,13 x 1,0 x 1,43 m; die Schleife des Korpus ist eine Masse von 200 mm Breite, die Ständersäule 90 mm, der Steg 30 mm."),
      ("Bow, branches, front tubing and leadpipe are one body; valves, slides and levers one drop; the stand one turned body.", "Bogen, Zweige, vorderes Rohrwerk und Mundrohr sind ein Körper; Ventile, Züge und Hebel ein Tropfen; der Ständer ein gedrehter Körper."),
      ("Handle, pocket, mouthpiece, every trace of use, every pencil line but the contour of the bag.", "Griff, Zubehörtasche, Mundstück, jede Gebrauchsspur, jede Bleistiftlinie ausser der Kontur der Tasche.")],
     [("Eleven bodies: panel, lining, gusset band with a neutral touch, flap in two layers with a blue touch, bell flare, body with a full ochre touch, valve drop, stand.",
       "Elf Körper: Rückwand, Futter, Stegband mit neutralem Tupfer, Klappe in zwei Lagen mit blauem Tupfer, Trichter, Korpus mit vollem Ockertupfer, Ventiltropfen, Ständer."),
      ("As the 1:500 drawing; touches 30 to 60 mm proud.", "Wie die Zeichnung 1:500; Tupfer 30 bis 60 mm vorstehend."),
      ("The bell is solid; the bag stays an open band.", "Das Schallstück ist massiv; die Tasche bleibt ein offenes Band."),
      ("Ground dash (paint on the paper).", "Bodenstrich (Farbe auf dem Papier).")]),
]
only = [int(a) for a in sys.argv[1:]]
for scale, artist, drawn, modelled in SHEETS:
    if only and scale not in only: continue
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
