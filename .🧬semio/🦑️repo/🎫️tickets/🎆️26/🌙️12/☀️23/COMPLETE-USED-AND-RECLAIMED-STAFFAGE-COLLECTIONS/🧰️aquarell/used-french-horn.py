"""📯 Used double horn lying in its open case in aquarell at 1:50, 1:100, 1:200 and 1:500: lacquered brass in pale ochre with a full ochre touch and sienna where the lacquer is worn, dull nickel silver in neutral tint, the black tolex case in neutral tint with a sepia touch and the plush as a pale ultramarine field. Every number is placed by hand."""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import math
import board
from board import E_, F_, P_, K, ALL, text, soft
from garden import Garden, orient

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-23"
PATH, ROOT = "🪑️objects/used-french-horn", "floor"
EF, EP = (E_, F_), (E_, P_)
INK = {"tolex": ("case-ply-tolex", "neutral-tint-pale", .85), "tolex2": ("case-ply-tolex", "neutral-tint", .6), "tolex3": ("case-ply-tolex", "sepia", .5), "steel2": ("nickel-steel", "neutral-tint", .6), "scuff": ("tolex-torn", "burnt-sienna-pale", .85), "paper": ("case-ply-tolex", "paper", .95),
       "plush": ("foam-plush", "ultramarine-pale", .85), "plush2": ("foam-plush", "ultramarine", .65),
       "brass": ("brass-lacquer", "yellow-ochre-pale", .9), "brass2": ("brass-lacquer", "yellow-ochre", .7), "worn": ("brass-worn", "burnt-sienna", .65), "light": ("brass-lacquer", "paper", .95),
       "nickel": ("nickel-silver", "neutral-tint-pale", .8), "nickel2": ("nickel-silver", "neutral-tint", .6), "silver": ("silver-plate", "neutral-tint-pale", .85),
       "pvc": ("handle-pvc", "sepia", .5), "steel": ("nickel-steel", "neutral-tint-pale", .8), "pe": ("pe-bottle", "paper", .95), "pe2": ("pe-bottle", "shadow-blue", .7), "cloth": ("microfibre", "alizarin-pale", .85), "cloth2": ("microfibre", "alizarin", .65),
       "sticker": ("case-ply-tolex", "paper", .95), "bare": ("tolex-torn", "paper", .95), "torn": ("tolex-torn", "burnt-sienna", .65), "throat": ("brass-lacquer", "burnt-sienna", .6),
       "g": ("brass-lacquer", "graphite", .35), "gn": ("nickel-silver", "graphite", .35), "gc": ("case-ply-tolex", "graphite", .35), "gp": ("foam-plush", "graphite", .35)}
NOTES = text("Used double horn in its open fixed-bell case, painted wet: the lacquered brass is a pale ochre wash with a full ochre touch on the shadow side and burnt sienna where hand and thigh have worn the lacquer, the nickel silver valves are neutral tint, the black tolex is neutral tint with a sepia touch low on the shadow side and the plush lining is a pale ultramarine field with full ultramarine in the well of the bell.",
             "Gebrauchtes Doppelhorn im offenen Koffer, nass gemalt: das lackierte Messing ist eine helle Ockerlavierung mit einem vollen Ockertupfer auf der Schattenseite und gebrannter Siena, wo Hand und Schenkel den Lack abgerieben haben, die Neusilberventile sind Neutraltinte, das schwarze Kunstleder ist Neutraltinte mit einem Sepiatupfer unten auf der Schattenseite, und das Plüschfutter ist ein helles Ultramarinfeld mit vollem Ultramarin in der Mulde des Schallstücks.")


def body(p, id, bone, ink, z, *rings, views=ALL, solid=True, role="body"):
    """☁️ A soft body through hand-placed world rings (x, y, z, half x, half z[, exponent]) stacked upward, in chosen views, as first wash or as touch."""
    material, swatch, tone = p.palette[ink]
    f = p.s.bones[bone]["frame"]
    q = orient([[f[a][0], -f[a][2], f[a][1]] for a in "uvw"])
    sections = [(*p.local(bone, r[:3]), *r[3:]) for r in rings]
    if views: p._loft(id, bone, sections, q, swatch, tone, z, role, views)
    if solid: p.add(soft(id, bone, material, swatch, sections, rot=q, tone=tone, role=role))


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
    body(p, id, bone, ink, z, *(sway(rings) if soft_edge else rings), role="texture", **more)


def drop(p, id, bone, ink, z, at, radii, role="texture", n=7, **more):
    """🫧 A round touch of the brush at a world point."""
    (x, y, h), (rx, ry, rh) = at, radii
    turns = [math.radians(-88 + 176 * i / (n - 1)) for i in range(n)]
    body(p, id, bone, ink, z, *[(x, y + ry * math.sin(a), h, max(.001, rx * math.cos(a)), max(.001, rh * math.cos(a))) for a in turns], role=role, **more)


def line(p, id, bone, ink, z, *points, views=ALL, solid=True, role="body"):
    """🖌️ One brush line through world points (x, y, z, half width)."""
    material, swatch, tone = p.palette[ink]
    p.tube(id, bone, [(*p.local(bone, q[:3]), q[3], q[3]) for q in points], swatch, material, tone, z, views=views, solid=solid, role=role, tips=False)


def loop(cx, y, cz, radii, r, start=0.0):
    """⭕ A freehand closed ring lying flat: one hand-chosen radius per point, as `board.ring` does it on the sheet."""
    points = [(cx + q * math.cos(math.radians(start + 360 * i / len(radii))), y + (.001 if i % 2 else -.001), cz + q * math.sin(math.radians(start + 360 * i / len(radii))), r) for i, q in enumerate(radii)]
    return points + [points[0]]


def pen(p, id, bone, ink, z, *points, r=.0025, **more):
    """✏️ A pencil stroke through world points that follows its bone in every view and in the model."""
    line(p, id, bone, ink, z, *[(*q, r) for q in points], role="detail", **more)


def under(p, id, bone, views, z, *rings):
    """📄 Two layers of bare paper under a wash that must hide what lies behind it."""
    for name in (id, id + "-2"):
        body(p, name, bone, "paper", z, *rings, views=views, solid=False, role="texture")


def s50(p):
    s, w = p.s, p.world
    body(p, "lid-top", "lid", "tolex", (1, 8, 9), (0.001, 0.178, 0.351, 0.313, 0.0105, 9), (-0.002, 0.38, 0.4055, 0.316, 0.011, 9), (0.001, 0.582, 0.4595, 0.313, 0.0105, 9))
    under(p, "lid-top-paper", "lid", (P_,), 8.9, (0.001, 0.178, 0.351, 0.313, 0.0105, 9), (-0.002, 0.38, 0.4055, 0.316, 0.011, 9), (0.001, 0.582, 0.4595, 0.313, 0.0105, 9))
    body(p, "lid-rim-far", "lid", "tolex", (0.9, 8, 9.1), (0.0, 0.174, 0.352, 0.313, 0.007, 8), (0.001, 0.19, 0.29, 0.315, 0.021, 8), (0.0, 0.208, 0.223, 0.313, 0.007, 8))
    edge = sway([(0.004, 0.576, 0.462, 0.309, 0.007, 7), (-0.003, 0.6, 0.398, 0.318, 0.022, 7), (0.003, 0.622, 0.334, 0.311, 0.007, 7)])
    under(p, "lid-edge-paper", "lid", EP, (0.8, 0, 9.45), *edge)
    body(p, "lid-rim-near", "lid", "tolex", (0.9, 8, 9.5), *edge)
    for name, x, views in (("lid-rim-mouthpiece-end", -0.308, EP), ("lid-rim-bell-end", 0.308, ALL)):
        side = sway([(x, 0.176, 0.352, 0.007, 0.01, 7), (x + 0.001, 0.212, 0.293, 0.0075, 0.077, 7), (x, 0.3, 0.3135, 0.007, 0.0735, 7), (x, 0.4, 0.346, 0.007, 0.08, 7), (x, 0.5, 0.366, 0.007, 0.074, 7), (x - 0.001, 0.584, 0.392, 0.0075, 0.077, 7), (x, 0.622, 0.334, 0.007, 0.01, 7)])
        if views == ALL: under(p, "lid-end-paper", "lid", (F_,), 8.5, *side)
        body(p, name, "lid", "tolex", (1.5, 8.6, 9.4), *side, views=views)
    foam = [(0.001, 0.2, 0.335, 0.298, 0.012, 7), (-0.002, 0.39, 0.3856, 0.3, 0.0125, 7), (0.001, 0.575, 0.435, 0.298, 0.012, 7)]
    under(p, "lid-paper", "lid", (E_,), 1.1, *foam)
    body(p, "lid-foam", "lid", "plush", (1.2, 8.2, 8.8), *foam)
    lining = [(0.0, 0.186, 0.34, 0.296, 0.006, 6), (0.001, 0.2, 0.29, 0.298, 0.02, 6), (0.0, 0.215, 0.236, 0.296, 0.006, 6)]
    under(p, "lid-lining-paper", "lid", (P_,), 9.12, *lining)
    touch(p, "lid-lining", "lid", "plush", (0.95, 8.1, 9.15), *lining)
    touch(p, "lid-fold", "lid", "plush2", (1.3, 8.3, 8.85), (0.15, 0.214, 0.3245, 0.14, 0.012, 3), (0.17, 0.24, 0.3315, 0.122, 0.012, 3), (0.266, 0.268, 0.339, 0.027, 0.012, 3), (0.272, 0.4, 0.3743, 0.022, 0.012, 3), (0.276, 0.52, 0.4064, 0.016, 0.011, 3))
    pen(p, "quilt-high", "lid", "gp", (1.4, 8.4, 9.35), (-0.25, 0.48, 0.3927), (0.0, 0.486, 0.394), (0.2, 0.48, 0.3927))
    drop(p, "sticker", "lid", "sticker", (0.5, 8.5, 0.5), (-0.105, 0.456, 0.4395), (0.046, 0.031, 0.008), views=(F_,))
    drop(p, "lid-scuff", "lid", "scuff", (0.5, 8.5, 0.5), (0.17, 0.287, 0.394), (0.08, 0.052, 0.008), views=(F_,))

    bottom = [(0.0, 0.0, 0.0, 0.313, 0.213, 9), (0.001, 0.022, 0.0, 0.315, 0.214, 9)]
    under(p, "bottom-paper", "case", EF, 0.9, *bottom)
    body(p, "bottom", "case", "tolex", 1, *bottom, views=EF)
    body(p, "wall-far", "case", "tolex", (0, 2, 5), (0.001, 0.0, 0.208, 0.313, 0.007, 8), (-0.002, 0.07, 0.209, 0.316, 0.0075, 8), (0.002, 0.14, 0.208, 0.314, 0.007, 8), (0.0, 0.21, 0.209, 0.315, 0.007, 8), views=(F_, P_))
    body(p, "wall-mouthpiece-end", "case", "tolex", (2, 0, 5), (-0.308, 0.0, 0.0, 0.007, 0.2, 8), (-0.309, 0.1, 0.002, 0.0075, 0.202, 8), (-0.308, 0.21, 0.0, 0.007, 0.201, 8), views=EP)
    near = sway([(0.004, 0.0, -0.208, 0.309, 0.007, 7), (-0.004, 0.05, -0.209, 0.318, 0.0075, 7), (0.003, 0.11, -0.2085, 0.311, 0.007, 7), (-0.003, 0.16, -0.209, 0.317, 0.0075, 7), (0.002, 0.21, -0.2085, 0.312, 0.007, 7)])
    end = sway([(0.308, 0.0, 0.003, 0.007, 0.197, 7), (0.309, 0.06, -0.003, 0.0075, 0.204, 7), (0.308, 0.12, 0.003, 0.007, 0.198, 7), (0.309, 0.17, -0.002, 0.0075, 0.203, 7), (0.308, 0.21, 0.001, 0.007, 0.199, 7)])
    under(p, "near-paper", "case", (E_,), 6.8, *near)
    under(p, "end-paper", "case", (F_,), 6.8, *end)
    body(p, "wall-bell-end", "case", "tolex", (6, 7, 5), *end)
    body(p, "wall-near", "case", "tolex", (7, 6, 5), *near)
    touch(p, "pad", "case", "plush2", 2, (0.04, 0.02, -0.01, 0.262, 0.115, 6), (0.042, 0.031, -0.01, 0.2635, 0.116, 6))
    touch(p, "pad-far", "case", "plush2", 2, (0.158, 0.02, 0.154, 0.147, 0.051, 6), (0.157, 0.031, 0.155, 0.148, 0.052, 6))
    body(p, "bed-end", "case", "plush", 2.2, (-0.266, 0.022, 0.0, 0.043, 0.2, 6), (-0.265, 0.12, 0.002, 0.044, 0.201, 6), (-0.266, 0.209, 0.0, 0.043, 0.2, 6))
    body(p, "bed-near", "case", "plush", 2.2, (-0.076, 0.022, -0.1625, 0.146, 0.0375, 6), (-0.075, 0.12, -0.163, 0.147, 0.038, 6), (-0.076, 0.209, -0.1625, 0.146, 0.0375, 6))
    body(p, "bed-far", "case", "plush", 2.2, (-0.106, 0.022, 0.1525, 0.116, 0.0475, 6), (-0.105, 0.12, 0.153, 0.117, 0.048, 6), (-0.106, 0.209, 0.1525, 0.116, 0.0475, 6))
    body(p, "compartment", "case", "plush", 2.2, (0.1875, 0.022, -0.1625, 0.1175, 0.0375, 6), (0.188, 0.08, -0.163, 0.118, 0.038, 6), (0.1875, 0.14, -0.1625, 0.1175, 0.0375, 6))
    touch(p, "partition", "case", "plush2", 2.4, (0.19, 0.14, -0.121, 0.115, 0.0075, 6), (0.191, 0.175, -0.122, 0.116, 0.0075, 6), (0.19, 0.209, -0.121, 0.115, 0.0075, 6))
    body(p, "cloth", "case", "cloth", 3, (0.274, 0.141, -0.167, 0.028, 0.035, 4), (0.275, 0.15, -0.166, 0.03, 0.037, 4), (0.273, 0.156, -0.168, 0.026, 0.033, 4))
    line(p, "oil-bottle", "oil-bottle", "pe", 3, (0.15, 0.155, -0.168, 0.012), (0.156, 0.155, -0.168, 0.015), (0.208, 0.156, -0.167, 0.015), (0.217, 0.155, -0.168, 0.009))
    line(p, "oil-bottle-cap", "oil-bottle", "pe2", 3.1, (0.217, 0.155, -0.168, 0.0075), (0.238, 0.155, -0.168, 0.0075), role="texture")
    line(p, "mouthpiece", "mouthpiece", "silver", 3, (*w("mouthpiece", (0, 0, 0)), 0.0075), (*w("mouthpiece", (0.04, 0, 0)), 0.008), (*w("mouthpiece", (0.058, 0, 0)), 0.0125), (*w("mouthpiece", (0.066, 0, 0)), 0.012))
    line(p, "handle", "case", "pvc", (8, 5, 6), (-0.066, 0.15, -0.222, 0.008), (-0.056, 0.15, -0.241, 0.011), (0.0, 0.151, -0.2445, 0.0115), (0.056, 0.15, -0.241, 0.011), (0.066, 0.15, -0.222, 0.008), role="texture")
    for i, x in enumerate((-0.2, 0.2)):
        body(p, f"latch-{i + 1}", "case", "steel", (8, 5, 6), (x, 0.177, -0.219, 0.02, 0.005, 5), (x + 0.001, 0.2, -0.22, 0.022, 0.006, 5), (x, 0.222, -0.219, 0.02, 0.005, 5))
    drop(p, "tear-bare", "case", "bare", (8, 5, 6), (0.25, 0.055, -0.2175), (0.036, 0.026, 0.004))
    drop(p, "tolex-tear", "case", "torn", (8.1, 5, 6), (0.256, 0.05, -0.218), (0.02, 0.014, 0.005))
    line(p, "scuffed-edge", "case", "bare", (8, 5, 6), (-0.26, 0.009, -0.217, 0.0075), (-0.1, 0.008, -0.2175, 0.0075), (0.05, 0.009, -0.217, 0.0075), (0.18, 0.008, -0.217, 0.0075), role="texture")
    touch(p, "case-touch", "case", "tolex2", (7.5, 6, 6), (0.09, 0.012, -0.2185, 0.21, 0.0065, 2.5), (0.135, 0.05, -0.2188, 0.165, 0.0065, 2.5), (0.15, 0.09, -0.2185, 0.152, 0.0065, 2.5), (0.2, 0.13, -0.2188, 0.1, 0.0065, 2.5), (0.228, 0.17, -0.2185, 0.074, 0.0065, 2.5), (0.276, 0.198, -0.2185, 0.026, 0.006, 2.5), soft_edge=True)
    touch(p, "case-core", "case", "tolex3", (7.6, 6.1, 6), (0.232, 0.012, -0.2255, 0.062, 0.004, 3), (0.262, 0.03, -0.2255, 0.034, 0.004, 3), (0.284, 0.056, -0.2255, 0.012, 0.004, 3), soft_edge=True)
    touch(p, "end-touch", "case", "tolex2", (6, 7.5, 6), (0.3185, 0.012, 0.046, 0.0065, 0.146, 2.5), (0.3188, 0.05, 0.081, 0.0065, 0.111, 2.5), (0.3185, 0.09, 0.106, 0.0065, 0.086, 2.5), (0.3188, 0.13, 0.141, 0.0065, 0.051, 2.5), (0.3185, 0.17, 0.161, 0.0065, 0.031, 2.5), (0.3185, 0.198, 0.181, 0.006, 0.011, 2.5), soft_edge=True)
    touch(p, "lid-end-touch", "lid", "tolex2", (1.6, 8.7, 9.45), (0.3185, 0.185, 0.335, 0.0065, 0.026, 2.5), (0.3188, 0.24, 0.338, 0.0065, 0.036, 2.5), (0.3185, 0.3, 0.351, 0.0065, 0.037, 2.5), (0.3188, 0.37, 0.383, 0.0065, 0.024, 2.5), (0.3185, 0.44, 0.412, 0.0065, 0.014, 2.5), (0.3185, 0.5, 0.437, 0.006, 0.006, 2.5), soft_edge=True)
    touch(p, "lid-top-touch", "lid", "tolex2", (0.5, 8.5, 0.5), (0.25, 0.26, 0.388, 0.05, 0.006, 2.5), (0.21, 0.33, 0.4065, 0.09, 0.006, 2.5), (0.18, 0.4, 0.4253, 0.12, 0.006, 2.5), (0.14, 0.47, 0.444, 0.16, 0.006, 2.5), (0.11, 0.55, 0.4654, 0.19, 0.006, 2.5), views=(F_,), soft_edge=True)
    pen(p, "valance-near", "case", "gc", (8.2, 5, 6), (-0.3, 0.197, -0.2185), (0.0, 0.199, -0.2185), (0.3, 0.197, -0.2185))

    line(p, "bell", "bell", "brass", (4, 4, 3.2), (-0.1625, 0.18, -0.134, 0.0075), (-0.198, 0.18, -0.075, 0.009), (-0.2, 0.18, -0.01, 0.011), (-0.165, 0.18, 0.04, 0.013), (-0.1, 0.179, 0.062, 0.015), (-0.03, 0.178, 0.052, 0.0175), (0.023, 0.178, 0.043, 0.019), (0.07, 0.178, 0.043, 0.0235), (0.11, 0.178, 0.043, 0.028), (0.15, 0.178, 0.043, 0.036), (0.185, 0.178, 0.043, 0.047), (0.212, 0.178, 0.043, 0.06), (0.236, 0.178, 0.043, 0.078), (0.256, 0.178, 0.043, 0.1), (0.272, 0.178, 0.043, 0.122), (0.284, 0.178, 0.043, 0.142), (0.29, 0.178, 0.043, 0.155), views=EP)
    drop(p, "bell", "bell", "brass", 4, (0.289, 0.178, 0.043), (0.006, 0.156, 0.155), role="body", n=21, views=(F_,), solid=False)
    drop(p, "bell-mouth", "bell", "brass2", (4.1, 4.1, 3.3), (0.289, 0.176, 0.047), (0.006, 0.125, 0.122), n=19)
    drop(p, "bell-throat", "bell", "throat", (4.2, 4.2, 3.4), (0.2895, 0.172, 0.05), (0.0065, 0.05, 0.048), n=19)
    line(p, "bell-wear", "bell", "worn", (4.3, 4.3, 3.5), (0.236, 0.178, 0.043, 0.081), (0.246, 0.178, 0.043, 0.0915), (0.256, 0.178, 0.043, 0.103), role="texture", views=EP)
    pen(p, "bell-bead", "bell", "g", (4.4, 4.4, 3.6), *[(0.2915, 0.178 + q * math.cos(math.radians(36 * i)), 0.043 + q * math.sin(math.radians(36 * i))) for i, q in enumerate((0.155, 0.156, 0.154, 0.156, 0.155, 0.154, 0.156, 0.155, 0.154, 0.156, 0.155))], views=EP)
    line(p, "coil-outer", "horn", "brass", (5, 3.5, 4), *loop(-0.095, 0.227, -0.012, (0.145, 0.146, 0.144, 0.146, 0.145, 0.143, 0.145, 0.146, 0.144, 0.145, 0.146, 0.144, 0.145, 0.146, 0.144, 0.146, 0.145, 0.144, 0.146, 0.145, 0.143, 0.145, 0.146, 0.144), 0.0075, 170))
    line(p, "coil-inner", "horn", "brass2", (5.1, 3.6, 4.05), *loop(-0.095, 0.222, -0.012, (0.129, 0.128, 0.13, 0.128, 0.129, 0.127, 0.129, 0.13, 0.128, 0.129, 0.13, 0.128, 0.129, 0.127, 0.129, 0.13, 0.128, 0.129, 0.13, 0.128, 0.127, 0.129), 0.0075, 180), role="texture")
    line(p, "leadpipe", "horn", "brass", (5.8, 3, 4.1), (-0.291, 0.227, -0.182, 0.0085), (-0.285, 0.227, -0.16, 0.0085), (-0.281, 0.227, -0.145, 0.0075), (-0.266, 0.228, -0.09, 0.0075), (-0.25, 0.227, -0.035, 0.0075), (-0.238, 0.227, 0.014, 0.0075))
    line(p, "leadpipe-wear", "horn", "worn", (5.9, 3.1, 4.15), (-0.274, 0.229, -0.119, 0.0085), (-0.262, 0.23, -0.075, 0.0088), (-0.248, 0.229, -0.025, 0.0085), role="texture")
    for k, z in zip(("thumb", "1", "2", "3"), (-0.078, -0.036, 0.006, 0.048)):
        body(p, f"casing-{k}", f"valve-{k}", "nickel", (5.4, 3.2, 4.4), (-0.13, 0.2, z, 0.018, 0.018), (-0.131, 0.226, z, 0.02, 0.02), (-0.13, 0.252, z, 0.018, 0.018))
        drop(p, f"hub-{k}", f"rotor-{k}", "nickel2", (5.5, 3.3, 4.5), tuple(w(f"rotor-{k}", (0.003, 0, 0))), (0.009, 0.004, 0.009))
    touch(p, "valves-shade", "horn", "nickel2", (5.45, 3.25, 4.45), (-0.113, 0.205, -0.015, 0.008, 0.075), (-0.111, 0.226, -0.015, 0.009, 0.08), (-0.113, 0.248, -0.015, 0.008, 0.075))
    for k, z, fan in zip(("thumb", "1", "2", "3"), (-0.084, -0.052, -0.028, -0.004), (-0.006, -0.002, 0.002, 0.006)):
        line(p, f"lever-{k}", f"lever-{k}", "nickel2", (5.6, 3.4, 4.6), (-0.147, 0.262, z + 0.016, 0.005), (-0.193, 0.262, z, 0.005), (-0.215, 0.263, z + fan * 0.4, 0.0075), (-0.262, 0.264, z + fan, 0.0078), role="texture")
    pen(p, "lever-rod", "horn", "gn", (5.65, 3.45, 4.65), (-0.193, 0.257, -0.1), (-0.194, 0.257, -0.01), (-0.193, 0.257, 0.076))
    for k, tip, z in (("f1", -0.029, -0.036), ("f2", -0.064, 0.006), ("f3", 0.001, 0.048)):
        line(p, f"crook-{k}", f"slide-{k}", "brass", (5.3, 3.7, 4.3), (-0.108, 0.24, z, 0.011), (tip - 0.014, 0.241, z + 0.001, 0.012), (tip, 0.24, z, 0.006))
    for k, tip, z in (("b1", -0.059, -0.036), ("b2", -0.08, 0.006), ("b3", -0.042, 0.048)):
        line(p, f"crook-{k}", f"slide-{k}", "brass2", (5.2, 3.65, 4.2), (-0.108, 0.212, z, 0.011), (tip - 0.012, 0.212, z + 0.001, 0.012), (tip, 0.212, z, 0.006), role="texture")
    line(p, "main-crook", "main-slide", "brass", (5.3, 3.7, 4.3), (-0.078, 0.227, -0.101, 0.011), (-0.045, 0.228, -0.1, 0.0115), (-0.03, 0.227, -0.101, 0.011), (-0.021, 0.227, -0.101, 0.006))
    s.ground(E_, "ground", ROOT, [(-0.36, 0.0), (-0.1, 0.006), (0.2, 0.003), (0.36, 0.0), (0.42, -0.016), (0.2, -0.03), (-0.1, -0.027), (-0.33, -0.02)])
    s.ground(F_, "ground", ROOT, [(-0.28, 0.0), (0.0, 0.006), (0.3, 0.003), (0.5, 0.0), (0.56, -0.016), (0.3, -0.03), (0.0, -0.027), (-0.25, -0.02)])
    s.ground(P_, "ground", ROOT, [(0.336, 0.17), (0.342, 0.03), (0.337, -0.12), (0.343, -0.235), (0.325, -0.266), (0.2, -0.262), (0.08, -0.268), (-0.09, -0.264), (-0.02, -0.287), (0.15, -0.296), (0.3, -0.302), (0.372, -0.28), (0.384, -0.12), (0.372, 0.06)])


def s100(p):
    s, w = p.s, p.world
    top = [(0.0, 0.18, 0.349, 0.313, 0.013, 8), (-0.003, 0.38, 0.403, 0.316, 0.0135, 8), (0.001, 0.58, 0.4565, 0.313, 0.013, 8)]
    body(p, "lid-top", "lid", "tolex", (1, 8, 9), *top)
    under(p, "lid-top-paper", "lid", (P_,), 8.9, *top)
    touch(p, "lid-rim-far", "lid", "tolex", (0.9, 8, 9.1), (0.0, 0.175, 0.35, 0.313, 0.009, 7), (0.0, 0.191, 0.288, 0.315, 0.024, 7), (0.0, 0.208, 0.224, 0.313, 0.009, 7))
    edge = sway([(0.0, 0.575, 0.46, 0.313, 0.009, 7), (0.0, 0.6, 0.397, 0.315, 0.024, 7), (0.0, 0.621, 0.335, 0.313, 0.009, 7)])
    under(p, "lid-edge-paper", "lid", EP, (0.8, 0, 9.45), *edge)
    body(p, "lid-rim-near", "lid", "tolex", (0.9, 8, 9.5), *edge)
    for name, x, views in (("lid-rim-mouthpiece-end", -0.305, EP), ("lid-rim-bell-end", 0.305, ALL)):
        side = sway([(x, 0.177, 0.352, 0.01, 0.011, 6), (x, 0.213, 0.293, 0.0105, 0.077, 6), (x, 0.31, 0.316, 0.01, 0.0735, 6), (x, 0.42, 0.352, 0.01, 0.081, 6), (x, 0.584, 0.392, 0.0105, 0.077, 6), (x, 0.621, 0.334, 0.01, 0.011, 6)])
        if views == ALL: under(p, "lid-end-paper", "lid", (F_,), 8.5, *side)
        body(p, name, "lid", "tolex", (1.5, 8.6, 9.4), *side, views=views)
    foam = [(0.002, 0.205, 0.329, 0.292, 0.014, 6), (-0.003, 0.39, 0.3786, 0.296, 0.0145, 6), (0.002, 0.57, 0.4267, 0.291, 0.014, 6)]
    under(p, "lid-paper", "lid", (E_,), 1.1, *foam)
    touch(p, "lid-foam", "lid", "plush", (1.2, 8.2, 8.8), *foam)
    lining = [(0.0, 0.188, 0.338, 0.29, 0.008, 6), (0.0, 0.202, 0.289, 0.292, 0.022, 6), (0.0, 0.216, 0.238, 0.29, 0.008, 6)]
    under(p, "lid-lining-paper", "lid", (P_,), 9.12, *lining)
    touch(p, "lid-lining", "lid", "plush", (0.95, 8.1, 9.15), *lining)
    touch(p, "lid-fold", "lid", "plush2", (1.3, 8.3, 8.85), (0.165, 0.22, 0.317, 0.12, 0.014, 3), (0.19, 0.25, 0.325, 0.095, 0.014, 3), (0.262, 0.28, 0.333, 0.028, 0.014, 3), (0.268, 0.44, 0.376, 0.022, 0.013, 3))
    drop(p, "sticker", "lid", "sticker", (0.5, 8.5, 0.5), (-0.105, 0.456, 0.443), (0.05, 0.035, 0.012), views=(F_,))
    bottom = [(0.0, 0.0, 0.0, 0.312, 0.212, 8), (0.001, 0.03, 0.0, 0.315, 0.214, 8)]
    under(p, "bottom-paper", "case", EF, 0.9, *bottom)
    body(p, "bottom", "case", "tolex", 1, *bottom, views=EF)
    body(p, "wall-far", "case", "tolex", (0, 2, 5), (0.0, 0.0, 0.205, 0.313, 0.01, 7), (-0.003, 0.1, 0.206, 0.316, 0.0105, 7), (0.001, 0.21, 0.205, 0.314, 0.01, 7), views=(F_, P_))
    body(p, "wall-mouthpiece-end", "case", "tolex", (2, 0, 5), (-0.305, 0.0, 0.0, 0.01, 0.196, 7), (-0.306, 0.1, 0.002, 0.0105, 0.197, 7), (-0.305, 0.21, 0.0, 0.01, 0.196, 7), views=EP)
    near = sway([(0.004, 0.0, -0.205, 0.309, 0.01, 6), (-0.004, 0.07, -0.206, 0.318, 0.0105, 6), (0.004, 0.14, -0.2055, 0.311, 0.01, 6), (-0.001, 0.21, -0.205, 0.316, 0.01, 6)])
    end = sway([(0.305, 0.0, 0.003, 0.01, 0.193, 6), (0.306, 0.07, -0.003, 0.0105, 0.2, 6), (0.305, 0.14, 0.003, 0.01, 0.194, 6), (0.305, 0.21, 0.0, 0.01, 0.198, 6)])
    under(p, "near-paper", "case", (E_,), 6.8, *near)
    under(p, "end-paper", "case", (F_,), 6.8, *end)
    body(p, "wall-bell-end", "case", "tolex", (6, 7, 5), *end)
    body(p, "wall-near", "case", "tolex", (7, 6, 5), *near)
    touch(p, "pad", "case", "plush2", 2, (0.04, 0.025, -0.012, 0.258, 0.113, 5), (0.042, 0.04, -0.012, 0.26, 0.114, 5))
    touch(p, "pad-far", "case", "plush2", 2, (0.155, 0.025, 0.148, 0.143, 0.049, 5), (0.154, 0.04, 0.149, 0.144, 0.05, 5))
    touch(p, "bed-end", "case", "plush", 2.2, (-0.257, 0.03, 0.0, 0.039, 0.195, 5), (-0.256, 0.209, 0.0, 0.04, 0.196, 5))
    touch(p, "bed-near", "case", "plush", 2.2, (-0.074, 0.03, -0.16, 0.144, 0.036, 5), (-0.073, 0.209, -0.16, 0.145, 0.0365, 5))
    touch(p, "bed-far", "case", "plush", 2.2, (-0.104, 0.03, 0.148, 0.114, 0.048, 5), (-0.103, 0.209, 0.148, 0.115, 0.0485, 5))
    touch(p, "compartment", "case", "plush", 2.2, (0.184, 0.03, -0.16, 0.113, 0.036, 5), (0.185, 0.14, -0.16, 0.114, 0.0365, 5))
    drop(p, "cloth", "case", "cloth", 3, (0.262, 0.152, -0.162), (0.032, 0.014, 0.034))
    line(p, "oil-bottle", "oil-bottle", "pe", 3, (0.152, 0.156, -0.165, 0.015), (0.2, 0.157, -0.164, 0.016), (0.228, 0.156, -0.165, 0.015), role="texture")
    line(p, "mouthpiece", "mouthpiece", "silver", 3, (*w("mouthpiece", (0.002, 0, 0)), 0.015), (*w("mouthpiece", (0.064, 0, 0)), 0.016), role="texture")
    line(p, "handle", "case", "pvc", (8, 5, 6), (-0.062, 0.15, -0.222, 0.012), (-0.045, 0.15, -0.239, 0.015), (0.045, 0.151, -0.239, 0.015), (0.062, 0.15, -0.222, 0.012), role="texture")
    for i, x in enumerate((-0.2, 0.2)):
        drop(p, f"latch-{i + 1}", "case", "steel2", (8, 5, 6), (x, 0.198, -0.217), (0.022, 0.024, 0.008))
    touch(p, "case-touch", "case", "tolex2", (7.5, 6, 6), (0.1, 0.018, -0.2195, 0.2, 0.01, 2.5), (0.14, 0.06, -0.22, 0.158, 0.01, 2.5), (0.165, 0.1, -0.2195, 0.134, 0.01, 2.5), (0.212, 0.145, -0.22, 0.086, 0.01, 2.5), (0.262, 0.192, -0.2195, 0.036, 0.009, 2.5), soft_edge=True)
    touch(p, "case-core", "case", "tolex3", (7.6, 6.1, 6), (0.235, 0.016, -0.2305, 0.058, 0.006, 3), (0.266, 0.04, -0.2305, 0.03, 0.006, 3), (0.283, 0.066, -0.2305, 0.014, 0.006, 3), soft_edge=True)
    touch(p, "end-touch", "case", "tolex2", (6, 7.5, 6), (0.3195, 0.018, 0.05, 0.01, 0.138, 2.5), (0.32, 0.06, 0.086, 0.01, 0.102, 2.5), (0.3195, 0.1, 0.108, 0.01, 0.08, 2.5), (0.32, 0.145, 0.144, 0.01, 0.044, 2.5), (0.3195, 0.192, 0.172, 0.009, 0.016, 2.5), soft_edge=True)
    touch(p, "lid-end-touch", "lid", "tolex2", (1.6, 8.7, 9.45), (0.3195, 0.19, 0.336, 0.01, 0.026, 2.5), (0.32, 0.26, 0.342, 0.01, 0.038, 2.5), (0.3195, 0.34, 0.37, 0.01, 0.03, 2.5), (0.32, 0.42, 0.404, 0.01, 0.018, 2.5), (0.3195, 0.49, 0.434, 0.009, 0.007, 2.5), soft_edge=True)
    touch(p, "lid-top-touch", "lid", "tolex2", (0.5, 8.5, 0.5), (0.24, 0.28, 0.396, 0.055, 0.008, 2.5), (0.2, 0.37, 0.42, 0.095, 0.008, 2.5), (0.15, 0.46, 0.444, 0.145, 0.008, 2.5), (0.115, 0.545, 0.467, 0.18, 0.008, 2.5), views=(F_,), soft_edge=True)
    pen(p, "valance-near", "case", "gc", (8.2, 5, 6), (-0.29, 0.194, -0.221), (0.0, 0.197, -0.221), (0.29, 0.194, -0.221), r=0.004)

    line(p, "bell", "bell", "brass", (4, 4, 3.2), (-0.17, 0.18, -0.12, 0.015), (-0.2, 0.18, -0.03, 0.015), (-0.14, 0.18, 0.055, 0.016), (-0.03, 0.179, 0.05, 0.018), (0.07, 0.178, 0.044, 0.024), (0.15, 0.178, 0.043, 0.037), (0.21, 0.178, 0.043, 0.06), (0.252, 0.178, 0.043, 0.097), (0.278, 0.178, 0.043, 0.133), (0.291, 0.178, 0.043, 0.156), views=EP)
    drop(p, "bell", "bell", "brass", 4, (0.289, 0.178, 0.043), (0.008, 0.157, 0.156), role="body", n=21, views=(F_,), solid=False)
    drop(p, "bell-mouth", "bell", "brass2", (4.1, 4.1, 3.3), (0.2885, 0.174, 0.049), (0.011, 0.118, 0.114), n=19)
    line(p, "bell-wear", "bell", "worn", (4.3, 4.3, 3.5), (0.228, 0.178, 0.043, 0.079), (0.243, 0.178, 0.043, 0.093), (0.258, 0.178, 0.043, 0.11), role="texture", views=EP)
    pen(p, "bell-bead", "bell", "g", (4.4, 4.4, 3.6), *[(0.293, 0.178 + q * math.cos(math.radians(45 * i)), 0.043 + q * math.sin(math.radians(45 * i))) for i, q in enumerate((0.156, 0.157, 0.155, 0.157, 0.156, 0.155, 0.157, 0.156, 0.156))], r=0.004, views=EP)
    line(p, "coil-outer", "horn", "brass", (5, 3.5, 4), *loop(-0.095, 0.228, -0.012, (0.14, 0.142, 0.139, 0.141, 0.14, 0.138, 0.141, 0.14, 0.139, 0.141, 0.14, 0.139, 0.141, 0.14, 0.138, 0.141, 0.14, 0.139), 0.012, 170))
    line(p, "coil-inner", "horn", "brass2", (5.1, 3.6, 4.05), *loop(-0.095, 0.222, -0.012, (0.119, 0.118, 0.12, 0.118, 0.119, 0.117, 0.12, 0.118, 0.119, 0.12, 0.118, 0.119, 0.117, 0.12, 0.119, 0.118), 0.012, 185), role="texture")
    line(p, "leadpipe", "horn", "brass", (5.8, 3, 4.1), (-0.289, 0.229, -0.18, 0.015), (-0.27, 0.23, -0.1, 0.015), (-0.25, 0.229, -0.03, 0.015), (-0.236, 0.229, 0.018, 0.014))
    line(p, "leadpipe-wear", "horn", "worn", (5.9, 3.1, 4.15), (-0.272, 0.232, -0.112, 0.016), (-0.255, 0.232, -0.05, 0.016), role="texture")
    for k, z in zip(("thumb", "1", "2", "3"), (-0.079, -0.036, 0.007, 0.049)):
        drop(p, f"casing-{k}", f"valve-{k}", "nickel2", (5.4, 3.2, 4.4), (-0.13, 0.227, z), (0.021, 0.028, 0.021))
    for k, z, fan in zip(("thumb", "1", "2", "3"), (-0.084, -0.052, -0.028, -0.004), (-0.016, -0.008, 0.002, 0.012)):
        line(p, f"lever-{k}", f"lever-{k}", "nickel", (5.6, 3.4, 4.6), (-0.15, 0.262, z + 0.014, 0.009), (-0.2, 0.263, z + fan * 0.3, 0.009), (-0.26, 0.264, z + fan, 0.0105), role="texture")
    for k, tip, z in (("f1", -0.027, -0.036), ("f2", -0.062, 0.006), ("f3", 0.003, 0.048)):
        line(p, f"crook-{k}", f"slide-{k}", "brass2", (5.3, 3.7, 4.3), (-0.106, 0.241, z, 0.013), (tip - 0.014, 0.241, z, 0.014), (tip, 0.241, z, 0.008), role="texture")
    for k, tip, z in (("b1", -0.057, -0.036), ("b2", -0.078, 0.006), ("b3", -0.04, 0.048)):
        line(p, f"crook-{k}", f"slide-{k}", "brass", (5.2, 3.65, 4.2), (-0.106, 0.213, z, 0.012), (tip - 0.012, 0.213, z, 0.012), (tip, 0.213, z, 0.008), role="texture")
    line(p, "main-crook", "main-slide", "brass2", (5.3, 3.7, 4.3), (-0.08, 0.228, -0.101, 0.012), (-0.034, 0.228, -0.1, 0.013), (-0.02, 0.228, -0.101, 0.008), role="texture")
    s.ground(E_, "ground", ROOT, [(-0.37, 0.0), (0.0, 0.01), (0.37, 0.0), (0.44, -0.026), (0.1, -0.05), (-0.33, -0.035)])
    s.ground(F_, "ground", ROOT, [(-0.29, 0.0), (0.1, 0.01), (0.5, 0.0), (0.57, -0.026), (0.2, -0.05), (-0.25, -0.035)])
    s.ground(P_, "ground", ROOT, [(0.337, 0.16), (0.344, -0.04), (0.34, -0.24), (0.32, -0.268), (0.14, -0.264), (-0.08, -0.268), (0.05, -0.302), (0.3, -0.312), (0.385, -0.285), (0.398, -0.1), (0.378, 0.07)])


def s200(p):
    s = p.s
    lid = sway([(0.002, 0.176, 0.352, 0.312, 0.012, 7), (-0.004, 0.212, 0.293, 0.317, 0.077, 7), (0.004, 0.31, 0.316, 0.31, 0.074, 7), (-0.003, 0.42, 0.352, 0.318, 0.081, 7), (0.004, 0.52, 0.372, 0.311, 0.075, 7), (-0.002, 0.584, 0.392, 0.316, 0.077, 7), (0.002, 0.622, 0.333, 0.313, 0.012, 7)])
    under(p, "lid-block-paper", "lid", (F_, P_), (0, 7.9, 8.9), *lid)
    body(p, "lid", "lid", "tolex", (1, 8, 9), *lid)
    edge = sway([(0.0, 0.574, 0.46, 0.313, 0.012, 8), (0.0, 0.6, 0.397, 0.315, 0.03, 8), (0.0, 0.621, 0.335, 0.313, 0.012, 8)])
    under(p, "lid-edge-paper", "lid", (E_,), 0.8, *edge)
    touch(p, "lid-edge", "lid", "tolex", (0.9, 7.95, 9.5), *edge)
    lining = [(0.0, 0.21, 0.275, 0.288, 0.05, 6), (0.0, 0.22, 0.272, 0.29, 0.052, 6)]
    under(p, "lid-lining-paper", "lid", (P_,), 9.1, *lining)
    touch(p, "lid-lining", "lid", "plush", 9.15, *lining, views=(P_,), solid=False)
    foam = [(0.002, 0.245, 0.228, 0.288, 0.02, 6), (-0.004, 0.42, 0.276, 0.293, 0.022, 6), (0.002, 0.598, 0.322, 0.287, 0.02, 6)]
    under(p, "lid-paper", "lid", (E_,), 1.1, *foam)
    touch(p, "lid-foam", "lid", "plush", (1.2, 7.8, 8.8), *foam)
    body(p, "case", "case", "tolex", (5, 5, 1), *sway([(0.004, 0.0, 0.003, 0.309, 0.209, 7), (-0.004, 0.06, -0.003, 0.318, 0.217, 7), (0.004, 0.12, 0.003, 0.31, 0.21, 7), (-0.003, 0.17, -0.002, 0.317, 0.216, 7), (0.001, 0.21, 0.0, 0.313, 0.212, 7)]))
    bed = [(0.0, 0.17, 0.0, 0.296, 0.196, 7), (0.002, 0.2, 0.0, 0.3, 0.199, 7), (0.0, 0.216, 0.0, 0.297, 0.197, 7)]
    under(p, "bed-paper", "case", (P_,), 1.1, *bed)
    touch(p, "bed", "case", "plush", 1.2, *bed, views=(P_,))
    touch(p, "well", "case", "plush2", 1.3, (0.165, 0.19, 0.03, 0.12, 0.15, 3), (0.17, 0.2, 0.035, 0.128, 0.158, 3), (0.166, 0.219, 0.03, 0.122, 0.152, 3), views=(P_,))
    touch(p, "case-touch", "case", "tolex2", 6, (0.1, 0.02, -0.217, 0.195, 0.015, 2.5), (0.15, 0.07, -0.219, 0.148, 0.015, 2.5), (0.17, 0.115, -0.217, 0.125, 0.015, 2.5), (0.225, 0.16, -0.219, 0.07, 0.015, 2.5), (0.268, 0.192, -0.217, 0.028, 0.014, 2.5), soft_edge=True)
    touch(p, "end-touch", "case", "tolex2", 6, (0.316, 0.02, 0.05, 0.015, 0.135, 2.5), (0.318, 0.07, 0.09, 0.015, 0.098, 2.5), (0.316, 0.115, 0.108, 0.015, 0.078, 2.5), (0.318, 0.16, 0.148, 0.015, 0.04, 2.5), (0.316, 0.192, 0.172, 0.014, 0.014, 2.5), soft_edge=True)
    touch(p, "lid-end-touch", "lid", "tolex2", (1.6, 8.7, 9.45), (0.316, 0.19, 0.338, 0.015, 0.026, 2.5), (0.318, 0.27, 0.346, 0.015, 0.038, 2.5), (0.316, 0.36, 0.378, 0.015, 0.026, 2.5), (0.316, 0.46, 0.42, 0.014, 0.01, 2.5), soft_edge=True)
    drop(p, "handle", "case", "pvc", 7, (0.004, 0.15, -0.232), (0.085, 0.03, 0.024))
    line(p, "bell", "bell", "brass", (4, 3, 3), (-0.03, 0.186, 0.03, 0.03), (0.07, 0.18, 0.043, 0.03), (0.165, 0.178, 0.044, 0.042), (0.232, 0.178, 0.043, 0.08), (0.274, 0.178, 0.043, 0.128), (0.292, 0.178, 0.043, 0.156), views=EP)
    drop(p, "bell", "bell", "brass", 3, (0.288, 0.178, 0.043), (0.012, 0.157, 0.156), role="body", n=21, views=(F_,), solid=False)
    drop(p, "bell-mouth", "bell", "brass2", (4.1, 3.1, 3.1), (0.288, 0.172, 0.05), (0.016, 0.112, 0.106), n=19)
    line(p, "bell-wear", "bell", "worn", (4.2, 3.2, 3.2), (0.222, 0.178, 0.043, 0.078), (0.252, 0.178, 0.043, 0.107), role="texture", views=EP)
    line(p, "coil-bell-side", "horn", "brass", (3, 1, 4), (-0.095, 0.234, 0.119, 0.03), (-0.04, 0.236, 0.106, 0.03), (0.002, 0.234, 0.072, 0.03), (0.03, 0.236, 0.03, 0.03), (0.037, 0.234, -0.014, 0.03), (0.026, 0.236, -0.062, 0.03), (-0.004, 0.234, -0.106, 0.03), (-0.046, 0.236, -0.136, 0.03), (-0.095, 0.234, -0.145, 0.03))
    line(p, "coil-lever-side", "horn", "brass", (3, 1, 4), (-0.095, 0.234, -0.145, 0.03), (-0.146, 0.236, -0.134, 0.03), (-0.19, 0.234, -0.103, 0.03), (-0.219, 0.236, -0.06, 0.03), (-0.228, 0.234, -0.012, 0.03), (-0.217, 0.236, 0.04, 0.03), (-0.186, 0.234, 0.082, 0.03), (-0.143, 0.236, 0.11, 0.03), (-0.095, 0.234, 0.119, 0.03))
    line(p, "leadpipe", "horn", "brass", (3, 1, 4), (-0.288, 0.234, -0.18, 0.026), (-0.272, 0.236, -0.12, 0.028), (-0.25, 0.234, -0.05, 0.03), (-0.232, 0.236, 0.0, 0.03))
    touch(p, "slides", "horn", "brass2", (3.2, 1.2, 4.2), (-0.06, 0.212, 0.03, 0.04, 0.05), (-0.055, 0.236, 0.034, 0.052, 0.062), (-0.06, 0.258, 0.03, 0.04, 0.05))
    touch(p, "valves", "horn", "nickel2", (3.3, 1.3, 4.3), (-0.132, 0.208, -0.02, 0.026, 0.075), (-0.136, 0.24, -0.03, 0.034, 0.092), (-0.14, 0.276, -0.05, 0.03, 0.085))
    x, y, z = p.world("mouthpiece", (0.03, 0, 0))
    drop(p, "mouthpiece", "mouthpiece", "silver", (3.4, 1.4, 4.4), (x, y + 0.05, z), (0.03, 0.032, 0.04))
    s.ground(E_, "ground", ROOT, [(-0.4, 0.0), (0.0, 0.02), (0.4, 0.0), (0.5, -0.05), (0.05, -0.1), (-0.36, -0.06)])
    s.ground(F_, "ground", ROOT, [(-0.3, 0.0), (0.1, 0.02), (0.5, 0.0), (0.6, -0.05), (0.15, -0.1), (-0.26, -0.06)])
    s.ground(P_, "ground", ROOT, [(0.34, 0.15), (0.348, -0.06), (0.343, -0.245), (0.31, -0.274), (0.12, -0.268), (-0.06, -0.272), (0.1, -0.34), (0.34, -0.35), (0.43, -0.3), (0.445, -0.08)])


def s500(p):
    s = p.s
    lid = sway([(0.003, 0.176, 0.352, 0.31, 0.014, 6), (-0.004, 0.214, 0.293, 0.317, 0.077, 6), (0.004, 0.4, 0.346, 0.31, 0.081, 6), (-0.003, 0.582, 0.392, 0.317, 0.077, 6), (0.002, 0.62, 0.334, 0.311, 0.014, 6)])
    under(p, "lid-block-paper", "lid", (F_, P_), (0, 7.9, 8.9), *lid)
    touch(p, "lid", "lid", "tolex", (1, 8, 9), *lid)
    edge = sway([(0.0, 0.572, 0.458, 0.312, 0.014, 7), (0.0, 0.598, 0.396, 0.314, 0.034, 7), (0.0, 0.619, 0.336, 0.312, 0.014, 7)])
    under(p, "lid-edge-paper", "lid", (E_,), 0.8, *edge)
    touch(p, "lid-edge", "lid", "tolex2", (0.9, 7.95, 9.5), *edge)
    lining = [(0.0, 0.21, 0.275, 0.28, 0.05, 5), (0.0, 0.225, 0.272, 0.282, 0.052, 5)]
    under(p, "lid-lining-paper", "lid", (P_,), 9.1, *lining)
    touch(p, "lid-lining", "lid", "plush", 9.15, *lining, views=(P_,), solid=False)
    foam = [(0.0, 0.26, 0.228, 0.275, 0.03, 5), (0.0, 0.42, 0.272, 0.28, 0.032, 5), (0.0, 0.585, 0.316, 0.275, 0.03, 5)]
    under(p, "lid-paper", "lid", (E_,), 6.8, *foam)
    touch(p, "lid-foam", "lid", "plush", (7, 7.8, 8.8), *foam)
    body(p, "case", "case", "tolex", (8, 5, 1), *sway([(0.004, 0.0, 0.0, 0.309, 0.21, 7), (-0.004, 0.07, 0.003, 0.317, 0.216, 7), (0.004, 0.14, -0.003, 0.311, 0.211, 7), (0.0, 0.21, 0.0, 0.315, 0.214, 7)]))
    touch(p, "case-touch", "case", "tolex2", (8.1, 5.1, 1.05), (0.11, 0.02, -0.236, 0.19, 0.022, 2.5), (0.17, 0.08, -0.236, 0.13, 0.022, 2.5), (0.2, 0.13, -0.236, 0.1, 0.022, 2.5), (0.26, 0.18, -0.236, 0.04, 0.021, 2.5), soft_edge=True)
    bed = [(0.0, 0.16, 0.0, 0.29, 0.19, 6), (0.0, 0.24, 0.0, 0.292, 0.192, 6)]
    under(p, "bed-paper", "case", (P_,), 1.1, *bed)
    touch(p, "bed", "case", "plush", 1.2, *bed, views=(P_,))
    touch(p, "horn", "horn", "brass2", (7.5, 1, 4), (-0.115, 0.215, -0.025, 0.12, 0.12), (-0.11, 0.26, -0.022, 0.172, 0.168), (-0.115, 0.305, -0.025, 0.12, 0.12))
    line(p, "bell", "bell", "brass2", (7.6, 3, 3), (0.02, 0.185, 0.043, 0.05), (0.14, 0.18, 0.043, 0.06), (0.235, 0.178, 0.043, 0.1), (0.292, 0.178, 0.043, 0.156), views=EP, role="texture")
    drop(p, "bell", "bell", "brass2", 3, (0.286, 0.178, 0.043), (0.02, 0.157, 0.156), role="texture", n=21, views=(F_,), solid=False)
    drop(p, "bell-mouth", "bell", "worn", (7.7, 3.1, 3.1), (0.296, 0.172, 0.05), (0.034, 0.105, 0.1), n=19)
    s.ground(E_, "ground", ROOT, [(-0.45, 0.0), (0.0, 0.03), (0.45, 0.0), (0.55, -0.12), (0.05, -0.2), (-0.4, -0.13)])
    s.ground(F_, "ground", ROOT, [(-0.35, 0.0), (0.1, 0.03), (0.55, 0.0), (0.65, -0.12), (0.15, -0.2), (-0.3, -0.13)])
    s.ground(P_, "ground", ROOT, [(0.345, 0.13), (0.352, -0.05), (0.34, -0.21), (0.2, -0.236), (0.0, -0.232), (0.18, -0.4), (0.44, -0.4), (0.53, -0.3), (0.535, -0.05)])


SHEETS = [
    (50, s50,
     [("The horn in its open case, painted wet: black tolex walls as a pale neutral wash with neutral tint over the shadow half and a small sepia core in the lower right corner, the plush as pale ultramarine blocks round a deep ultramarine well, the coil as a pale ochre ring with a full ochre ring inside it, four neutral valve drums under a fan of four levers, the bell a pale flare with a sienna band where the thigh has worn it.",
       "Das Horn im offenen Koffer, nass gemalt: schwarze Kunstlederwände als helle neutrale Lavierung mit Neutraltinte über der Schattenhälfte und einem kleinen Sepiakern in der rechten unteren Ecke, der Plüsch als helle Ultramarinblöcke um eine tiefe Ultramarinmulde, die Windung als heller Ockerring mit einem vollen Ockerring darin, vier neutrale Ventiltrommeln unter einem Fächer aus vier Hebeln, das Schallstück ein heller Trichter mit einem Sienaband, wo der Schenkel es abgerieben hat."),
      ("Envelope 0.63 x 0.73 x 0.625 m. Tubes are painted 15 mm wide instead of 11 to 13 mm, each slide crook as one stroke of 24 mm, levers 10 to 15 mm, case walls 14 mm instead of 6 mm.",
       "Hülle 0,63 x 0,73 x 0,625 m. Rohre sind 15 mm breit gemalt statt 11 bis 13 mm, jeder Zugbogen als ein Strich von 24 mm, Hebel 10 bis 15 mm, Kofferwände 14 mm statt 6 mm."),
      ("The three coil rings are two strokes, each crook with its stubs one stroke, the bell tail and flare one tapering stroke; the lid is a tray of five washes with the plush on its panel; near strip of the bed and compartment lie in one line.",
       "Die drei Windungsringe sind zwei Striche, jeder Zugbogen samt Stutzen ein Strich, Anstoss und Trichter ein sich weitender Strich; der Deckel ist eine Schale aus fünf Lavierungen mit dem Plüsch auf der Platte; vorderer Bettstreifen und Zubehörfach liegen in einer Flucht."),
      ("Corner protectors, hinges, valve ports and outlet, valve caps, braces, finger hook, short partition, one of two quilting lines, the lettering of the sticker.",
       "Eckenschoner, Scharniere, Ventilanschlüsse und Abgang, Ventildeckel, Stützen, Fingerhaken, kurze Trennwand, eine von zwei Stepplinien, die Schrift des Aufklebers.")],
     [("Sixty-nine soft bodies: a hollow case of four walls and a bottom with the plush blocks in it, a lid tray with its foam, the horn as tubes on its bones with every slide, lever and rotor on its own; second washes are bodies of their own in sepia, ultramarine, full ochre, sienna and neutral tint.",
       "Neunundsechzig weiche Körper: ein hohler Koffer aus vier Wänden und Boden mit den Plüschblöcken darin, eine Deckelschale mit ihrem Schaum, das Horn als Rohre an seinen Knochen, jeder Zug, Hebel und Rotor für sich; die zweiten Lavierungen sind eigene Körper in Sepia, Ultramarin, vollem Ocker, Siena und Neutraltinte."),
      ("As the 1:50 drawing; second-wash bodies stand 4 to 14 mm proud, pencil lines are graphite strokes of 5 mm.",
       "Wie die Zeichnung 1:50; die Körper der zweiten Lavierung stehen 4 bis 14 mm vor, Bleistiftlinien sind Graphitstriche von 5 mm."),
      ("The bell is a solid flare with a full ochre disc and a sienna core in its mouth; the well is a dark floor, not a moulded bed.",
       "Das Schallstück ist ein massiver Trichter mit einer vollen Ockerscheibe und einem Sienakern in der Mündung; die Mulde ist ein dunkler Boden, kein geformtes Bett."),
      ("The ground wash (paint on the paper).", "Die Bodenlavierung (Farbe auf dem Papier).")]),
    (100, s100,
     [("Half the size, a bigger brush: the case walls stay as a pale grey frame with neutral tint on the shadow half, the plush blocks lose their pencil, the coil is one pale ring round a full ochre one, the valves four dark dots under four pale lever strokes, three full ochre crooks, the bell with its sienna band.",
       "Halb so gross, ein grösserer Pinsel: die Kofferwände bleiben ein hellgrauer Rahmen mit Neutraltinte auf der Schattenhälfte, die Plüschblöcke verlieren den Bleistift, die Windung ist ein heller Ring um einen vollen Ockerring, die Ventile vier dunkle Punkte unter vier hellen Hebelstrichen, drei volle Ockerbögen, das Schallstück mit seinem Sienaband."),
      ("Envelope 0.63 x 0.73 x 0.625 m. Tubes are painted 24 to 30 mm wide, levers 18 to 21 mm, case walls 20 mm, the mouthpiece 30 mm.",
       "Hülle 0,63 x 0,73 x 0,625 m. Rohre sind 24 bis 30 mm breit gemalt, Hebel 18 bis 21 mm, Kofferwände 20 mm, das Mundstück 30 mm."),
      ("Cloth, bottle and mouthpiece are single touches; latches are pale drops; the two wear bands and the sticker are the traces that stay.",
       "Tuch, Flasche und Mundstück sind einzelne Tupfer; die Schlösser sind helle Tropfen; die zwei Abriebbänder und der Aufkleber sind die Spuren, die bleiben."),
      ("Tolex tear, lid scuff, partition, rotor hubs, finger hook, braces, the throat of the bell, the quilting lines, lever rod, scuffed edge.",
       "Riss im Kunstleder, Schramme am Deckel, Trennwand, Rotornaben, Fingerhaken, Stützen, der Schlund des Schallstücks, die Stepplinien, Hebelachse, abgestossene Kante.")],
     [("Fifty-five soft bodies: hollow case and lid tray, plush blocks, the horn as thicker tubes with every slide and lever on its bone.",
       "Fünfundfünfzig weiche Körper: hohler Koffer und Deckelschale, Plüschblöcke, das Horn als dickere Rohre, jeder Zug und Hebel an seinem Knochen."),
      ("As the 1:100 drawing; second-wash bodies stand 8 to 16 mm proud, graphite strokes are 8 mm.",
       "Wie die Zeichnung 1:100; die Körper der zweiten Lavierung stehen 8 bis 16 mm vor, Graphitstriche sind 8 mm."),
      ("Each valve is one drop, the bottle one capsule, the bell mouth one ochre disc.",
       "Jedes Ventil ist ein Tropfen, die Flasche eine Kapsel, die Mündung des Schallstücks eine Ockerscheibe."),
      ("The ground wash (paint on the paper).", "Die Bodenlavierung (Farbe auf dem Papier).")]),
    (200, s200,
     [("One wash per mass: the case a pale grey block with neutral tint over its shadow half, the lid a grey frame round a pale blue field, the bed a blue field with a deep blue well, the coil one pale ochre ring with the leadpipe to the corner, a dark touch for valves and levers, a full ochre touch for the slides, the bell with one sienna band.",
       "Eine Lavierung je Masse: der Koffer ein hellgrauer Block mit Neutraltinte über der Schattenhälfte, der Deckel ein grauer Rahmen um ein hellblaues Feld, das Bett ein blaues Feld mit tiefblauer Mulde, die Windung ein heller Ockerring mit dem Mundrohr zur Ecke, ein dunkler Tupfer für Ventile und Hebel, ein voller Ockertupfer für die Züge, das Schallstück mit einem Sienaband."),
      ("Envelope 0.63 x 0.73 x 0.625 m. Coil and leadpipe are painted 60 mm wide (0.3 mm on paper), the handle 170 x 60 mm, the mouthpiece as a drop of 60 mm lifted 50 mm so that it shows above the bed.",
       "Hülle 0,63 x 0,73 x 0,625 m. Windung und Mundrohr sind 60 mm breit gemalt (0,3 mm auf dem Papier), der Griff 170 x 60 mm, das Mundstück als Tropfen von 60 mm, um 50 mm angehoben, damit es über dem Bett sichtbar ist."),
      ("Walls, floor and bed are one block with a blue top; valve block and lever plate one touch; slide deck and main slide one touch; tail and bell one stroke.",
       "Wände, Boden und Bett sind ein Block mit blauer Oberseite; Ventilblock und Hebelplatte ein Tupfer; Zugdeck und Hauptzug ein Tupfer; Anstoss und Schallstück ein Strich."),
      ("Hinge line, tail knuckle, every pencil detail, all traces but the worn band on the bell.",
       "Scharnierlinie, Stutzen, jedes Bleistiftdetail, alle Spuren ausser dem Abriebband am Schallstück.")],
     [("Nineteen soft bodies: case block with blue bed slab and well, lid block with foam and edge, coil in two halves, leadpipe, bell, and the touches as bodies of their own.",
       "Neunzehn weiche Körper: Kofferblock mit blauer Bettplatte und Mulde, Deckelblock mit Schaum und Kante, Windung in zwei Hälften, Mundrohr, Schallstück und die Tupfer als eigene Körper."),
      ("As the 1:200 drawing; second-wash bodies stand 15 to 30 mm proud.", "Wie die Zeichnung 1:200; die Körper der zweiten Lavierung stehen 15 bis 30 mm vor."),
      ("Case and lid are solid; the plush of the lid stands on its open face.", "Koffer und Deckel sind massiv; der Plüsch des Deckels steht auf seiner offenen Seite."),
      ("The blue strip of lining seen from above and the ground wash (paint on the paper).", "Der blaue Futterstreifen in der Aufsicht und die Bodenlavierung (Farbe auf dem Papier).")]),
    (500, s500,
     [("The sign of the object, little more than a millimetre on the paper: a pale grey tray in pencil with a neutral touch, its lid a grey blot round a blue one under a dark edge, and on the blue a full ochre disc with the flare of the bell and a sienna drop in its mouth, on a blue dash.",
       "Das Zeichen des Gegenstands, wenig mehr als ein Millimeter auf dem Papier: eine hellgraue Schale im Bleistift mit neutralem Tupfer, ihr Deckel ein grauer Fleck um einen blauen unter dunkler Kante, und auf dem Blau eine volle Ockerscheibe mit dem Trichter des Schallstücks und einem Sienatropfen in der Mündung, auf einem blauen Strich."),
      ("Envelope 0.63 x 0.69 x 0.62 m. The coil is a disc of 0.34 m and 90 mm high, the bell stem 100 to 120 mm wide.",
       "Hülle 0,63 x 0,69 x 0,62 m. Die Windung ist eine Scheibe von 0,34 m und 90 mm Höhe, der Schallstückhals 100 bis 120 mm breit."),
      ("Coil, leadpipe, valves and slides are one disc; tail and bell one flare; tray, bed and walls one block.",
       "Windung, Mundrohr, Ventile und Züge sind eine Scheibe; Anstoss und Schallstück ein Trichter; Schale, Bett und Wände ein Block."),
      ("Handle, valve mass as a separate touch, every trace of use, every pencil line but the contour of the tray.",
       "Griff, Ventilmasse als eigener Tupfer, jede Gebrauchsspur, jede Bleistiftlinie ausser der Kontur der Schale.")],
     [("Nine bodies: tray block with blue top and a neutral touch 20 mm proud, lid block with foam and edge, horn disc, bell flare and the sienna drop in its mouth.",
       "Neun Körper: Schalenblock mit blauer Oberseite und neutralem Tupfer, 20 mm vorstehend, Deckelblock mit Schaum und Kante, Hornscheibe, Trichter und der Sienatropfen in der Mündung."),
      ("As the 1:500 drawing; the blue bodies and the sienna drop stand 30 to 40 mm proud.", "Wie die Zeichnung 1:500; die blauen Körper und der Sienatropfen stehen 30 bis 40 mm vor."),
      ("Everything is solid.", "Alles ist massiv."),
      ("The blue strip of lining seen from above and the ground dash (paint on the paper).", "Der blaue Futterstreifen in der Aufsicht und der Bodenstrich (Farbe auf dem Papier).")]),
]
only = [int(a) for a in sys.argv[1:]]
for scale, artist, drawn, modelled in SHEETS:
    if only and scale not in only: continue
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
