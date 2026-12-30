"""🎼 Used concert zither in its open case on a plain table in aquarell at 1:50, 1:100, 1:200 and 1:500: the aged spruce top in pale ochre with a full ochre touch, rosewood and lacquered maple in sienna, the worn patches bare paper, the black case in pale neutral tint with a dark touch low on the shadow side and the velvet as a green field. Every number is placed by hand."""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import math
import board
from board import E_, F_, P_, K, ALL, text, soft
from garden import Garden, orient

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🪑️objects/used-zither", "floor"
EF, EP, FP = (E_, F_), (E_, P_), (F_, P_)
INK = {"table": ("spruce-table", "yellow-ochre-pale", .9), "table2": ("spruce-table", "yellow-ochre", .7), "wear": ("spruce-table", "paper", .95),
       "beech": ("beech-frame", "burnt-sienna-pale", .85), "beech2": ("beech-frame", "burnt-sienna", .65),
       "case": ("covered-plywood", "neutral-tint-pale", .85), "case2": ("covered-plywood", "neutral-tint", .6), "case3": ("covered-plywood", "sepia", .5), "paper": ("covered-plywood", "paper", .95), "scuff": ("leathercloth-scuffed", "burnt-sienna-pale", .85),
       "velvet": ("velvet-lining", "sap-green-pale", .85), "velvet2": ("velvet-lining", "sap-green", .7),
       "top": ("spruce-top-aged", "yellow-ochre-pale", .9), "top2": ("spruce-top-aged", "yellow-ochre", .7), "hole": ("spruce-top-aged", "sepia", .5), "bare": ("spruce-bare-worn", "paper", .95),
       "maple": ("maple-lacquered", "burnt-sienna-pale", .85), "maple2": ("maple-lacquered", "burnt-sienna", .65),
       "rosewood": ("rosewood-fretted", "burnt-sienna", .6), "rosewood2": ("rosewood-fretted", "sepia", .5), "fretwear": ("rosewood-fretted", "burnt-sienna-pale", .85),
       "nickel": ("nickel-steel", "neutral-tint-pale", .8), "nickel2": ("nickel-steel", "neutral-tint", .6), "string": ("string-steel", "shadow-blue", .75),
       "label": ("sticker-paper", "paper", .95), "label2": ("sticker-paper", "yellow-ochre-pale", .9),
       "g": ("spruce-top-aged", "graphite", .35), "gs": ("string-steel", "graphite", .35), "gc": ("covered-plywood", "graphite", .35), "gt": ("spruce-table", "graphite", .35), "gr": ("rosewood-fretted", "graphite", .35)}
NOTES = text("Used concert zither in its open case on a plain table, painted wet: the aged spruce top is a pale ochre wash with a full ochre touch along the pin end, fretboard and lacquered maple are burnt sienna, the patch under the wrist and the foot marks on the table stay bare paper, the black leathercloth is pale neutral tint with a dark touch low on the shadow side and scuffed corners in pale sienna, the velvet a green field with a full green fold.",
             "Gebrauchte Konzertzither im offenen Koffer auf einem schlichten Tisch, nass gemalt: die gealterte Fichtendecke ist eine helle Ockerlavierung mit einem vollen Ockertupfer am Stimmstock, Griffbrett und lackierter Ahorn sind gebrannte Siena, die Stelle unter dem Handgelenk und die Fussspuren auf dem Tisch bleiben blankes Papier, das schwarze Kunstleder ist helle Neutraltinte mit einem dunklen Tupfer unten auf der Schattenseite und abgestossenen Ecken in heller Siena, der Samt ein grünes Feld mit einer vollgrünen Falte.")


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


def touch(p, id, bone, ink, z, *rings, **more):
    """💧 A second wash without a line, its edge swayed by the spline."""
    body(p, id, bone, ink, z, *sway(rings), role="texture", **more)


def drop(p, id, bone, ink, z, at, radii, role="texture", n=7, **more):
    """🫧 A round touch of the brush at a world point."""
    (x, y, h), (rx, ry, rh) = at, radii
    turns = [math.radians(-88 + 176 * i / (n - 1)) for i in range(n)]
    body(p, id, bone, ink, z, *[(x, y + ry * math.sin(a), h, max(.001, rx * math.cos(a)), max(.001, rh * math.cos(a))) for a in turns], role=role, **more)


def line(p, id, bone, ink, z, *points, views=ALL, solid=True, role="body"):
    """🖌️ One brush line through world points (x, y, z, half width)."""
    material, swatch, tone = p.palette[ink]
    p.tube(id, bone, [(*p.local(bone, q[:3]), q[3], q[3]) for q in points], swatch, material, tone, z, views=views, solid=solid, role=role, tips=False)


def pen(p, id, bone, ink, z, *points, r=.0025, **more):
    """✏️ A pencil stroke through world points that follows its bone in every view and in the model."""
    line(p, id, bone, ink, z, *[(*q, r) for q in points], role="detail", **more)


def under(p, id, bone, views, z, *rings):
    """📄 Two layers of bare paper under a wash that must hide what lies behind it."""
    for name in (id, id + "-2"):
        body(p, name, bone, "paper", z, *rings, views=views, solid=False, role="texture")


def block(p, id, bone, ink, z, xs, ys, zs, lean=(0.0, 0.0), exp=7, **more):
    """📦 A small pillow between hand-chosen world limits, its middle ring pushed aside by `lean` (x, z)."""
    (x0, x1), (y0, y1), (z0, z1) = xs, ys, zs
    cx, cz, hx, hz = (x0 + x1) / 2, (z0 + z1) / 2, (x1 - x0) / 2, (z1 - z0) / 2
    body(p, id, bone, ink, z, (cx, y0, cz, hx, hz, exp), (cx + lean[0], (y0 + y1) / 2, cz + lean[1], hx + abs(lean[0]) / 2, hz + abs(lean[1]) / 2, exp), (cx, y1, cz, hx, hz, exp), **more)


def plank(p, id, bone, ink, z, *spans, views=ALL, solid=True, role="body"):
    """🪵 A flat body through hand-placed world spans (x, y, z, half height, half width[, exponent]) set one behind the other along x, so its plan outline is drawn span by span."""
    material, swatch, tone = p.palette[ink]
    f = p.s.bones[bone]["frame"]
    q = orient([[f[a][1], f[a][2], f[a][0]] for a in "uvw"])
    sections = [(*p.local(bone, r[:3]), *r[3:]) for r in spans]
    if views: p._loft(id, bone, sections, q, swatch, tone, z, role, views)
    if solid: p.add(soft(id, bone, material, swatch, sections, rot=q, tone=tone, role=role))


def lean(y):
    """📐 The inner face of the standing lid at height y: 8 degrees back from the hinge."""
    return 0.142 + (y - 0.75) * 0.1405


def table50(p, top_y, leg, apron, role="body"):
    """🪑 The plain table: top, four legs and the apron frame, hand-leaned leg by leg."""
    block(p, "table-top", "table", "table", (3, 3, 1), (-0.4, 0.4), (top_y, 0.68), (-0.25, 0.25), (0.002, -0.002), 9)
    for k, (x, zc, dx, dz) in enumerate(((-0.35, -0.2, 0.003, 0.002), (0.35, -0.2, -0.003, 0.002), (0.35, 0.2, 0.002, -0.003), (-0.35, 0.2, -0.002, -0.002))):
        body(p, f"leg-{k + 1}", "table", "beech", 1, (x, 0.0, zc, leg, leg, 6), (x + dx, 0.33, zc + dz, leg + 0.001, leg + 0.001, 6), (x, top_y + 0.001, zc, leg, leg, 6), views=(EF, EF, (F_,), ())[k], role=role)
    block(p, "apron-front", "table", "beech", 2, (-0.36, 0.36), (0.578, top_y + 0.001), (-0.2 - apron, -0.2 + apron), (0.0, 0.002), 7, views=(E_,), role=role)
    block(p, "apron-back", "table", "beech", 2, (-0.36, 0.36), (0.578, top_y + 0.001), (0.2 - apron, 0.2 + apron), (0.0, -0.002), 7, views=(), role=role)
    block(p, "apron-right", "table", "beech", 2, (0.35 - apron, 0.35 + apron), (0.578, top_y + 0.001), (-0.19, 0.19), (0.002, 0.0), 7, views=(F_,), role=role)
    block(p, "apron-left", "table", "beech", 2, (-0.35 - apron, -0.35 + apron), (0.578, top_y + 0.001), (-0.19, 0.19), (-0.002, 0.0), 7, views=(), role=role)


def s50(p):
    s = p.s
    table50(p, 0.658, 0.02, 0.01)
    touch(p, "leg-shade", "table", "beech2", 1.2, (0.362, 0.03, -0.223, 0.008, 0.003, 2.5), (0.36, 0.2, -0.223, 0.011, 0.003, 2.5), (0.363, 0.42, -0.223, 0.007, 0.003, 2.5), (0.365, 0.56, -0.223, 0.004, 0.003, 2.5), views=(E_,))
    touch(p, "leg-shade-left", "table", "beech2", 1.2, (-0.34, 0.02, -0.223, 0.007, 0.003, 2.5), (-0.338, 0.15, -0.223, 0.009, 0.003, 2.5), (-0.336, 0.3, -0.223, 0.004, 0.003, 2.5), views=(E_,))
    touch(p, "leg-shade-end", "table", "beech2", 1.2, (0.373, 0.03, 0.212, 0.003, 0.008, 2.5), (0.373, 0.25, 0.21, 0.003, 0.011, 2.5), (0.373, 0.5, 0.213, 0.003, 0.006, 2.5), views=(F_,))
    touch(p, "apron-shade", "table", "beech2", 2.2, (0.2, 0.582, -0.212, 0.15, 0.003, 2.5), (0.24, 0.61, -0.212, 0.11, 0.003, 2.5), (0.3, 0.64, -0.212, 0.05, 0.003, 2.5), (0.335, 0.655, -0.212, 0.012, 0.003, 2.5), views=(E_,))
    touch(p, "apron-shade-end", "table", "beech2", 2.2, (0.362, 0.582, 0.08, 0.003, 0.1, 2.5), (0.362, 0.61, 0.11, 0.003, 0.07, 2.5), (0.362, 0.65, 0.16, 0.003, 0.02, 2.5), views=(F_,))
    line(p, "table-wear", "table", "wear", (3.2, 3.2, 1.2), (-0.3, 0.681, -0.212, 0.012), (-0.12, 0.681, -0.218, 0.024), (0.05, 0.681, -0.21, 0.03), (0.2, 0.681, -0.216, 0.02), (0.3, 0.681, -0.212, 0.01), views=(P_,), role="texture")
    line(p, "table-shade", "table", "table2", (3.2, 3.2, 1.2), (0.384, 0.682, 0.14, 0.004), (0.376, 0.682, 0.02, 0.012), (0.368, 0.682, -0.12, 0.018), (0.362, 0.682, -0.2, 0.022), (0.34, 0.682, -0.238, 0.008), views=(P_,), role="texture")
    pen(p, "table-grain", "table", "gt", (3.3, 3.3, 1.3), (-0.38, 0.682, 0.2), (-0.36, 0.682, 0.05), (-0.378, 0.682, -0.14), views=(P_,))
    pen(p, "foot-mark", "table", "gt", (3.3, 3.3, 1.3), (-0.02, 0.682, -0.238), (0.03, 0.682, -0.228), (0.09, 0.682, -0.24), views=(P_,))

    lid = sway([(0.001, 0.75, lean(0.75) + 0.02, 0.329, 0.02, 9), (-0.002, 0.87, lean(0.87) + 0.0205, 0.331, 0.0205, 9), (0.002, 0.99, lean(0.99) + 0.02, 0.329, 0.02, 9), (0.0, 1.1065, lean(1.1065) + 0.02, 0.33, 0.02, 9)])
    under(p, "lid-paper", "lid", (P_,), 2.9, *lid)
    body(p, "lid", "lid", "case", (4, 4, 3), *lid)
    lining = [(0.0, 0.762, lean(0.762) - 0.003, 0.316, 0.004, 7), (0.003, 0.93, lean(0.93) - 0.003, 0.319, 0.004, 7), (0.0, 1.094, lean(1.094) - 0.003, 0.316, 0.004, 7)]
    under(p, "lid-lining-paper", "lid", (E_,), 4.1, *lining)
    body(p, "lid-lining", "lid", "velvet", (4.2, 3.9, 2.95), *sway(lining), views=(E_,), role="texture")
    touch(p, "lid-fold", "lid", "velvet2", (4.3, 3.9, 2.95), (0.12, 0.768, lean(0.768) - 0.008, 0.19, 0.004, 2.5), (0.17, 0.82, lean(0.82) - 0.008, 0.14, 0.004, 2.5), (0.2, 0.9, lean(0.9) - 0.008, 0.11, 0.004, 2.5), (0.185, 0.96, lean(0.96) - 0.008, 0.125, 0.004, 2.5), (0.25, 1.03, lean(1.03) - 0.008, 0.06, 0.004, 2.5), (0.29, 1.075, lean(1.075) - 0.008, 0.02, 0.004, 2.5), (0.305, 1.09, lean(1.09) - 0.008, 0.004, 0.003, 2.5), views=(E_,))
    touch(p, "lid-fold-left", "lid", "velvet2", (4.3, 3.9, 2.95), (-0.3, 0.9, lean(0.9) - 0.008, 0.004, 0.004, 2.5), (-0.292, 0.96, lean(0.96) - 0.008, 0.014, 0.004, 2.5), (-0.28, 1.03, lean(1.03) - 0.008, 0.03, 0.004, 2.5), (-0.25, 1.088, lean(1.088) - 0.008, 0.06, 0.004, 2.5), views=(E_,))
    block(p, "price-label", "lid", "label", (4.5, 3.9, 2.95), (0.17, 0.25), (0.988, 1.037), (lean(1.01) - 0.012, lean(1.01) - 0.006), (0.002, 0.0), 6, views=(E_,))
    touch(p, "label-yellow", "lid", "label2", (4.6, 3.9, 2.95), (0.225, 0.992, lean(0.992) - 0.014, 0.022, 0.002, 2.5), (0.232, 1.008, lean(1.008) - 0.014, 0.015, 0.002, 2.5), (0.24, 1.03, lean(1.03) - 0.014, 0.006, 0.002, 2.5), views=(E_,))
    pen(p, "label-price", "lid", "gc", (4.7, 3.9, 2.95), (0.185, 1.016, lean(1.016) - 0.016), (0.205, 1.01, lean(1.01) - 0.016), (0.222, 1.018, lean(1.018) - 0.016), views=(E_,), r=.002)
    for k, x in enumerate((-0.2, 0.2)):
        drop(p, f"catch-{k + 1}", "lid", "nickel2", (4.5, 4.5, 3.2), (x, 1.096, lean(1.096) - 0.004), (0.014, 0.009, 0.006), views=EP)
    touch(p, "lid-end-touch", "lid", "case2", 4.4, (0.334, 0.758, lean(0.758) + 0.022, 0.004, 0.017, 2.5), (0.334, 0.84, lean(0.84) + 0.024, 0.004, 0.015, 2.5), (0.334, 0.95, lean(0.95) + 0.029, 0.004, 0.01, 2.5), (0.334, 1.05, lean(1.05) + 0.034, 0.004, 0.004, 2.5), views=(F_,))
    line(p, "lid-top-touch", "lid", "case2", (4.4, 4.4, 3.3), (0.1, 1.108, 0.212, 0.004), (0.2, 1.108, 0.214, 0.01), (0.29, 1.108, 0.212, 0.014), (0.322, 1.108, 0.21, 0.006), views=(P_,), role="texture")

    block(p, "shell-bottom", "case", "case", 2, (-0.33, 0.33), (0.68, 0.686), (-0.218, 0.142), (0.0, 0.0), 9, views=())
    bed = [(0.0, 0.686, -0.038, 0.324, 0.174, 8), (0.0, 0.693, -0.038, 0.324, 0.174, 8)]
    under(p, "bed-paper", "case", (P_,), 2.1, *bed)
    body(p, "lining-bed", "case", "velvet", 2.2, *bed, views=(P_,), role="texture")
    line(p, "bed-fold", "case", "velvet2", 2.3, (0.305, 0.702, 0.1, 0.005), (0.296, 0.702, -0.02, 0.014), (0.29, 0.702, -0.12, 0.02), (0.275, 0.702, -0.19, 0.012), views=(P_,), role="texture")
    line(p, "bed-fold-far", "case", "velvet2", 2.3, (-0.2, 0.694, 0.118, 0.004), (-0.05, 0.694, 0.122, 0.01), (0.12, 0.694, 0.116, 0.012), (0.24, 0.694, 0.12, 0.005), views=(P_,), role="texture")
    block(p, "shell-wall-far", "case", "case", (3.5, 3.5, 2.5), (-0.33, 0.33), (0.68, 0.75), (0.132, 0.142), (0.0, 0.001), 8, views=(P_,))
    block(p, "shell-wall-start", "case", "case", (3.5, 3.5, 2.5), (-0.33, -0.32), (0.68, 0.75), (-0.218, 0.142), (0.001, 0.0), 8, views=(P_,))
    near = sway([(0.002, 0.68, -0.213, 0.328, 0.005, 8), (-0.002, 0.715, -0.2135, 0.331, 0.0055, 8), (0.001, 0.75, -0.213, 0.329, 0.005, 8)])
    under(p, "wall-near-paper", "case", (E_,), 5.9, *near)
    body(p, "shell-wall-near", "case", "case", (6, 6, 2.5), *near, views=EP)
    end = sway([(0.325, 0.68, -0.037, 0.005, 0.179, 8), (0.3255, 0.715, -0.039, 0.0055, 0.181, 8), (0.325, 0.75, -0.038, 0.005, 0.18, 8)])
    under(p, "wall-end-paper", "case", (F_,), 5.9, *end)
    body(p, "shell-wall-end", "case", "case", (6, 6, 2.5), *end, views=FP)
    touch(p, "case-touch", "case", "case2", 6.2, (0.13, 0.683, -0.221, 0.19, 0.003, 2.5), (0.17, 0.7, -0.221, 0.15, 0.003, 2.5), (0.2, 0.715, -0.221, 0.12, 0.003, 2.5), (0.26, 0.732, -0.221, 0.06, 0.003, 2.5), (0.305, 0.746, -0.221, 0.014, 0.003, 2.5), views=(E_,))
    drop(p, "case-core", "case", "case3", 6.3, (0.29, 0.69, -0.223), (0.03, 0.007, 0.003), views=(E_,))
    touch(p, "case-end-touch", "case", "case2", 6.2, (0.333, 0.683, 0.02, 0.003, 0.115, 2.5), (0.333, 0.705, 0.05, 0.003, 0.085, 2.5), (0.333, 0.73, 0.1, 0.003, 0.035, 2.5), (0.333, 0.747, 0.125, 0.003, 0.008, 2.5), views=(F_,))
    for k, (x, r) in enumerate(((-0.305, 0.02), (0.31, 0.016))):
        drop(p, f"scuff-{k + 1}", "case", "scuff", 6.4, (x, 0.692, -0.2225), (r, 0.011, 0.003), views=(E_,))
    drop(p, "scuff-3", "case", "scuff", 6.4, (0.3345, 0.692, -0.19), (0.003, 0.011, 0.022), views=(F_,))
    drop(p, "scuff-4", "case", "scuff", 6.4, (0.3345, 0.693, 0.12), (0.003, 0.01, 0.018), views=(F_,))
    line(p, "handle", "case", "case3", (6.5, 6.5, 2.6), (-0.06, 0.728, -0.221, 0.005), (-0.03, 0.712, -0.228, 0.006), (0.03, 0.712, -0.228, 0.006), (0.06, 0.728, -0.221, 0.005), views=EP, role="texture")
    for k, x in enumerate((-0.2, 0.2)):
        drop(p, f"latch-{k + 1}", "case", "nickel2", (6.5, 6.5, 2.6), (x, 0.736, -0.221), (0.013, 0.012, 0.004), views=(E_,))
        drop(p, f"hinge-{k + 1}", "case", "nickel2", (3.6, 3.6, 3.4), (x * 1.1, 0.748, 0.14), (0.016, 0.006, 0.005), views=(P_,))
    line(p, "divider", "case", "case", (3.5, 3.5, 2.6), (0.286, 0.72, -0.2, 0.004), (0.288, 0.72, -0.14, 0.004), views=(P_,))

    outline = [(-0.3, 0.7185, -0.078, 0.0255, 0.118, 7), (-0.288, 0.7185, -0.078, 0.0255, 0.13, 7), (-0.2, 0.719, -0.0775, 0.0255, 0.1305, 7), (-0.17, 0.7185, -0.076, 0.0255, 0.132, 7), (-0.14, 0.7185, -0.068, 0.0255, 0.14, 7), (-0.1, 0.719, -0.0605, 0.0255, 0.1475, 7), (-0.05, 0.7185, -0.058, 0.0255, 0.15, 7), (0.0, 0.7185, -0.0605, 0.0255, 0.1475, 7), (0.04, 0.719, -0.068, 0.0255, 0.14, 7), (0.07, 0.7185, -0.076, 0.0255, 0.132, 7), (0.1, 0.7185, -0.078, 0.0255, 0.13, 7), (0.19, 0.719, -0.0785, 0.0255, 0.1295, 7), (0.205, 0.7185, -0.084, 0.0255, 0.124, 7), (0.256, 0.7185, -0.164, 0.0255, 0.044, 7), (0.26, 0.7185, -0.168, 0.0255, 0.036, 7)]
    plank(p, "zither-body", "zither", "maple", 5, *outline, views=EF)
    touch(p, "body-shade", "zither", "maple2", 5.05, (0.06, 0.696, -0.211, 0.1, 0.003, 2.5), (0.1, 0.71, -0.211, 0.085, 0.003, 2.5), (0.17, 0.726, -0.211, 0.05, 0.003, 2.5), (0.22, 0.74, -0.211, 0.02, 0.003, 2.5), views=(E_,))
    line(p, "worn-edge", "zither", "bare", 5.1, (0.0, 0.728, -0.21, 0.004), (0.1, 0.73, -0.21, 0.007), (0.24, 0.728, -0.21, 0.004), views=(E_,), role="texture")
    top = [(x, 0.7465, zc, 0.003, hz - 0.002, e) for x, y, zc, hy, hz, e in outline]
    for name in ("top-paper", "top-paper-2"):
        plank(p, name, "zither", "paper", 4.9, *top, views=(P_,), solid=False, role="texture")
    plank(p, "zither-top", "zither", "top", 5, *top, views=(P_,))
    line(p, "top-shade", "zither", "top2", 5.1, (0.168, 0.75, 0.038, 0.004), (0.15, 0.75, 0.0, 0.012), (0.128, 0.75, -0.04, 0.02), (0.1, 0.75, -0.062, 0.024), (0.04, 0.75, -0.08, 0.016), (-0.06, 0.75, -0.1, 0.008), (-0.14, 0.75, -0.108, 0.003), views=(P_,), role="texture")
    line(p, "top-shade-bulge", "zither", "top2", 5.1, (-0.15, 0.75, 0.05, 0.003), (-0.09, 0.75, 0.068, 0.009), (-0.03, 0.75, 0.074, 0.012), (0.03, 0.75, 0.064, 0.006), views=(P_,), role="texture")
    drop(p, "top-core", "zither", "maple2", 5.15, (0.166, 0.751, -0.03), (0.012, 0.003, 0.03), views=(P_,))
    drop(p, "sound-hole", "zither", "hole", 5.4, (-0.03, 0.75, -0.043), (0.034, 0.003, 0.036), views=(P_,))
    pen(p, "rosette", "zither", "g", 5.5, (-0.076, 0.751, -0.03), (-0.064, 0.751, -0.002), (-0.04, 0.751, 0.006), views=(P_,), r=.002)
    drop(p, "worn-top", "zither", "bare", 5.3, (0.13, 0.751, -0.118), (0.042, 0.003, 0.03), views=(P_,))
    pen(p, "worn-rim", "zither", "g", 5.5, (0.09, 0.752, -0.1), (0.118, 0.752, -0.086), (0.156, 0.752, -0.092), views=(P_,), r=.002)
    plank(p, "fretboard", "zither", "rosewood", 5.2, (-0.27, 0.753, -0.178, 0.004, 0.025, 6), (-0.06, 0.753, -0.1775, 0.004, 0.0255, 6), (0.145, 0.753, -0.178, 0.004, 0.025, 6), views=(P_,), role="texture")
    line(p, "fret-wear", "zither", "fretwear", 5.3, (-0.24, 0.757, -0.187, 0.004), (-0.17, 0.757, -0.184, 0.009), (-0.1, 0.757, -0.188, 0.004), views=(P_,), role="texture")
    line(p, "fretboard-core", "zither", "rosewood2", 5.3, (0.02, 0.757, -0.196, 0.003), (0.09, 0.757, -0.194, 0.007), (0.14, 0.757, -0.192, 0.004), views=(P_,), role="texture")
    for k, x in enumerate((-0.215, -0.14, -0.05, 0.03, 0.1)):
        pen(p, f"fret-{k + 1}", "zither", "gr", 5.5, (x, 0.758, -0.2), (x + 0.001, 0.758, -0.156), views=(P_,), r=.002)
    pen(p, "melody-strings", "zither", "gs", 5.6, (-0.29, 0.76, -0.17), (-0.05, 0.76, -0.168), (0.2, 0.76, -0.17), views=(P_,), r=.002)
    for k, (z0, z1, x1) in enumerate(((-0.13, -0.132, 0.218), (-0.09, -0.094, 0.206), (-0.05, -0.052, 0.192), (-0.01, -0.012, 0.18), (0.03, 0.026, 0.168))):
        pen(p, f"free-strings-{k + 1}", "zither", "gs", 5.6, (-0.268, 0.752, z0), (-0.04, 0.752, (z0 + z1) / 2 + 0.002), (x1, 0.752, z1), views=(P_,), r=.002)
    line(p, "hitch-bridge", "zither", "rosewood", 5.45, (-0.272, 0.754, -0.146, 0.004), (-0.274, 0.754, -0.05, 0.005), (-0.272, 0.754, 0.04, 0.004), views=(P_,), role="texture")
    line(p, "pin-bridge", "zither", "rosewood", 5.45, (0.214, 0.754, -0.148, 0.004), (0.196, 0.754, -0.06, 0.005), (0.166, 0.754, 0.034, 0.004), views=(P_,), role="texture")
    for k, (x, zc) in enumerate(((0.24, -0.16), (0.232, -0.12), (0.22, -0.08), (0.208, -0.04), (0.196, 0.0), (0.188, 0.03))):
        drop(p, f"pin-{k + 1}", "zither", "nickel2", 5.5, (x, 0.752, zc), (0.006, 0.004, 0.006), views=(P_,))
    block(p, "tuner-plate", "zither", "nickel", 5.5, (-0.298, -0.274), (0.749, 0.756), (-0.202, -0.152), (0.0, 0.001), 5, views=(P_,))
    pen(p, "tuner-buttons", "zither", "gs", 5.6, (-0.286, 0.758, -0.196), (-0.285, 0.758, -0.158), views=(P_,), r=.003)
    drop(p, "ring-plectrum", "ring", "nickel2", 5.7, (0.26, 0.755, -0.178), (0.014, 0.004, 0.011), views=(P_,))
    drop(p, "ring-eye", "ring", "paper", 5.8, (0.258, 0.756, -0.178), (0.006, 0.004, 0.005), views=(P_,), solid=False)
    s.ground(E_, "ground", ROOT, [(-0.48, 0.0), (0.0, 0.012), (0.44, 0.0), (0.56, -0.03), (0.1, -0.06), (-0.4, -0.04)])
    s.ground(F_, "ground", ROOT, [(-0.33, 0.0), (0.0, 0.012), (0.29, 0.0), (0.4, -0.03), (0.08, -0.06), (-0.27, -0.04)])
    s.ground(P_, "ground", ROOT, [(0.405, 0.12), (0.41, -0.1), (0.405, -0.255), (0.1, -0.26), (-0.18, -0.256), (0.02, -0.31), (0.41, -0.315), (0.47, -0.27), (0.475, -0.05)])


def s100(p):
    s = p.s
    table50(p, 0.65, 0.021, 0.012)
    touch(p, "leg-shade", "table", "beech2", 1.2, (0.364, 0.03, -0.225, 0.008, 0.005, 2.5), (0.36, 0.28, -0.225, 0.012, 0.005, 2.5), (0.366, 0.55, -0.225, 0.005, 0.004, 2.5), views=(E_,))
    touch(p, "leg-shade-end", "table", "beech2", 1.2, (0.375, 0.03, 0.214, 0.005, 0.007, 2.5), (0.375, 0.3, 0.21, 0.005, 0.012, 2.5), (0.375, 0.52, 0.214, 0.004, 0.005, 2.5), views=(F_,))
    touch(p, "apron-shade", "table", "beech2", 2.2, (0.22, 0.582, -0.216, 0.13, 0.005, 2.5), (0.27, 0.615, -0.216, 0.08, 0.005, 2.5), (0.33, 0.645, -0.216, 0.02, 0.004, 2.5), views=(E_,))
    line(p, "table-wear", "table", "wear", (3.2, 3.2, 1.2), (-0.28, 0.682, -0.21, 0.014), (-0.05, 0.682, -0.216, 0.03), (0.16, 0.682, -0.21, 0.024), (0.29, 0.682, -0.214, 0.012), views=(P_,), role="texture")
    line(p, "table-shade", "table", "table2", (3.2, 3.2, 1.2), (0.38, 0.683, 0.1, 0.006), (0.37, 0.683, -0.06, 0.018), (0.362, 0.683, -0.19, 0.026), (0.33, 0.683, -0.236, 0.01), views=(P_,), role="texture")
    lid = sway([(0.002, 0.75, lean(0.75) + 0.02, 0.328, 0.02, 8), (-0.003, 0.87, lean(0.87) + 0.021, 0.332, 0.021, 8), (0.002, 0.99, lean(0.99) + 0.02, 0.328, 0.02, 8), (0.0, 1.1065, lean(1.1065) + 0.02, 0.33, 0.02, 8)])
    under(p, "lid-paper", "lid", (P_,), 2.9, *lid)
    body(p, "lid", "lid", "case", (4, 4, 3), *lid)
    lining = [(0.0, 0.768, lean(0.768) - 0.004, 0.31, 0.005, 6), (0.004, 0.93, lean(0.93) - 0.004, 0.314, 0.005, 6), (0.0, 1.088, lean(1.088) - 0.004, 0.31, 0.005, 6)]
    under(p, "lid-lining-paper", "lid", (E_,), 4.1, *lining)
    body(p, "lid-lining", "lid", "velvet", (4.2, 3.9, 2.95), *lining, views=(E_,), role="texture")
    touch(p, "lid-fold", "lid", "velvet2", (4.3, 3.9, 2.95), (0.2, 0.774, lean(0.774) - 0.01, 0.1, 0.005, 2.5), (0.16, 0.84, lean(0.84) - 0.01, 0.14, 0.005, 2.5), (0.22, 0.92, lean(0.92) - 0.01, 0.08, 0.005, 2.5), (0.25, 1.0, lean(1.0) - 0.01, 0.05, 0.005, 2.5), (0.292, 1.07, lean(1.07) - 0.01, 0.01, 0.004, 2.5), views=(E_,))
    block(p, "price-label", "lid", "label", (4.5, 3.9, 2.95), (0.165, 0.255), (0.984, 1.04), (lean(1.01) - 0.016, lean(1.01) - 0.008), (0.003, 0.0), 5, views=(E_,))
    touch(p, "lid-end-touch", "lid", "case2", 4.4, (0.335, 0.76, lean(0.76) + 0.022, 0.006, 0.016, 2.5), (0.335, 0.9, lean(0.9) + 0.027, 0.006, 0.012, 2.5), (0.335, 1.03, lean(1.03) + 0.033, 0.005, 0.005, 2.5), views=(F_,))
    block(p, "shell-bottom", "case", "case", 2, (-0.33, 0.33), (0.68, 0.688), (-0.218, 0.142), (0.0, 0.0), 9, views=())
    bed = [(0.0, 0.688, -0.038, 0.318, 0.168, 8), (0.0, 0.696, -0.038, 0.318, 0.168, 8)]
    under(p, "bed-paper", "case", (P_,), 2.1, *bed)
    body(p, "lining-bed", "case", "velvet", 2.2, *bed, views=(P_,), role="texture")
    line(p, "bed-fold", "case", "velvet2", 2.3, (0.298, 0.697, 0.08, 0.006), (0.288, 0.697, -0.05, 0.018), (0.278, 0.697, -0.17, 0.014), views=(P_,), role="texture")
    block(p, "shell-wall-far", "case", "case", (3.5, 3.5, 2.5), (-0.33, 0.33), (0.68, 0.75), (0.124, 0.142), (0.0, 0.002), 7, views=(P_,), role="texture")
    block(p, "shell-wall-start", "case", "case", (3.5, 3.5, 2.5), (-0.33, -0.312), (0.68, 0.75), (-0.218, 0.142), (0.002, 0.0), 7, views=(P_,), role="texture")
    near = sway([(0.002, 0.68, -0.209, 0.328, 0.009, 7), (-0.003, 0.715, -0.21, 0.332, 0.01, 7), (0.001, 0.75, -0.209, 0.329, 0.009, 7)])
    under(p, "wall-near-paper", "case", (E_,), 5.9, *near)
    body(p, "shell-wall-near", "case", "case", (6, 6, 2.5), *near, views=EP)
    end = sway([(0.321, 0.68, -0.037, 0.009, 0.179, 7), (0.322, 0.715, -0.04, 0.01, 0.182, 7), (0.321, 0.75, -0.038, 0.009, 0.18, 7)])
    under(p, "wall-end-paper", "case", (F_,), 5.9, *end)
    body(p, "shell-wall-end", "case", "case", (6, 6, 2.5), *end, views=FP)
    touch(p, "case-touch", "case", "case2", 6.2, (0.16, 0.684, -0.222, 0.16, 0.005, 2.5), (0.21, 0.705, -0.222, 0.11, 0.005, 2.5), (0.26, 0.728, -0.222, 0.06, 0.005, 2.5), (0.308, 0.746, -0.222, 0.012, 0.004, 2.5), views=(E_,))
    touch(p, "case-end-touch", "case", "case2", 6.2, (0.334, 0.684, 0.05, 0.005, 0.085, 2.5), (0.334, 0.71, 0.08, 0.005, 0.055, 2.5), (0.334, 0.745, 0.122, 0.004, 0.012, 2.5), views=(F_,))
    drop(p, "scuff-1", "case", "scuff", 6.4, (-0.3, 0.694, -0.2235), (0.026, 0.013, 0.004), views=(E_,))
    drop(p, "scuff-3", "case", "scuff", 6.4, (0.3355, 0.694, -0.185), (0.004, 0.013, 0.026), views=(F_,))
    line(p, "handle", "case", "case3", (6.5, 6.5, 2.6), (-0.06, 0.73, -0.223, 0.008), (0.0, 0.708, -0.232, 0.009), (0.06, 0.73, -0.223, 0.008), views=EP, role="texture")
    for k, x in enumerate((-0.2, 0.2)):
        drop(p, f"latch-{k + 1}", "case", "nickel2", (6.5, 6.5, 2.6), (x, 0.734, -0.222), (0.016, 0.015, 0.005), views=(E_,))
    outline = [(-0.3, 0.7185, -0.078, 0.0255, 0.12, 6), (-0.286, 0.7185, -0.078, 0.0255, 0.13, 6), (-0.18, 0.719, -0.077, 0.0255, 0.131, 6), (-0.13, 0.7185, -0.066, 0.0255, 0.142, 6), (-0.05, 0.7185, -0.058, 0.0255, 0.15, 6), (0.03, 0.719, -0.066, 0.0255, 0.142, 6), (0.08, 0.7185, -0.077, 0.0255, 0.131, 6), (0.19, 0.7185, -0.079, 0.0255, 0.129, 6), (0.205, 0.7185, -0.086, 0.0255, 0.122, 6), (0.26, 0.7185, -0.166, 0.0255, 0.042, 6)]
    plank(p, "zither-body", "zither", "maple", 5, *outline, views=EF)
    top = [(x, 0.7465, zc, 0.004, hz - 0.002, e) for x, y, zc, hy, hz, e in outline]
    for name in ("top-paper", "top-paper-2"):
        plank(p, name, "zither", "paper", 4.9, *top, views=(P_,), solid=False, role="texture")
    plank(p, "zither-top", "zither", "top", 5, *top, views=(P_,))
    line(p, "top-shade", "zither", "top2", 5.1, (0.166, 0.752, 0.034, 0.005), (0.14, 0.752, -0.01, 0.016), (0.11, 0.752, -0.06, 0.026), (0.03, 0.752, -0.092, 0.016), (-0.08, 0.752, -0.11, 0.005), views=(P_,), role="texture")
    drop(p, "sound-hole", "zither", "hole", 5.4, (-0.03, 0.752, -0.043), (0.035, 0.004, 0.035), views=(P_,))
    drop(p, "worn-top", "zither", "bare", 5.3, (0.13, 0.753, -0.118), (0.044, 0.004, 0.03), views=(P_,))
    plank(p, "fretboard", "zither", "rosewood", 5.2, (-0.27, 0.755, -0.178, 0.005, 0.026, 5), (-0.06, 0.755, -0.177, 0.005, 0.027, 5), (0.145, 0.755, -0.178, 0.005, 0.026, 5), views=(P_,), role="texture")
    line(p, "fret-wear", "zither", "fretwear", 5.3, (-0.24, 0.761, -0.186, 0.006), (-0.17, 0.761, -0.182, 0.012), (-0.1, 0.761, -0.187, 0.006), views=(P_,), role="texture")
    pen(p, "fret", "zither", "gr", 5.5, (-0.02, 0.762, -0.202), (-0.019, 0.762, -0.154), views=(P_,), r=.004)
    for k, (z0, z1, x1) in enumerate(((-0.1, -0.104, 0.2), (-0.01, -0.016, 0.176))):
        pen(p, f"free-strings-{k + 1}", "zither", "gs", 5.6, (-0.266, 0.754, z0), (-0.04, 0.754, (z0 + z1) / 2 + 0.003), (x1, 0.754, z1), views=(P_,), r=.004)
    line(p, "pin-block", "zither", "nickel2", 5.45, (0.236, 0.755, -0.16, 0.008), (0.216, 0.755, -0.08, 0.012), (0.19, 0.755, 0.01, 0.009), views=(P_,), role="texture")
    drop(p, "ring-plectrum", "ring", "nickel2", 5.7, (0.262, 0.757, -0.178), (0.016, 0.005, 0.015), views=(P_,))
    s.ground(E_, "ground", ROOT, [(-0.5, 0.0), (0.0, 0.016), (0.45, 0.0), (0.58, -0.04), (0.1, -0.08), (-0.41, -0.05)])
    s.ground(F_, "ground", ROOT, [(-0.34, 0.0), (0.0, 0.016), (0.3, 0.0), (0.42, -0.04), (0.08, -0.08), (-0.28, -0.05)])
    s.ground(P_, "ground", ROOT, [(0.407, 0.1), (0.412, -0.1), (0.406, -0.258), (0.1, -0.264), (-0.16, -0.26), (0.04, -0.33), (0.41, -0.335), (0.49, -0.27), (0.5, -0.05)])


def s200(p):
    s = p.s
    block(p, "table-top", "table", "table", (3, 3, 1), (-0.4, 0.4), (0.64, 0.68), (-0.25, 0.25), (0.003, -0.003), 9)
    block(p, "table-frame", "table", "beech", 2, (-0.36, 0.36), (0.57, 0.645), (-0.21, 0.21), (0.003, 0.003), 8, views=EF, role="texture")
    for k, (x, zc, dx) in enumerate(((-0.35, -0.2, 0.004), (0.35, -0.2, -0.004), (0.35, 0.2, 0.003), (-0.35, 0.2, -0.003))):
        body(p, f"leg-{k + 1}", "table", "beech2", 1, (x, 0.0, zc, 0.03, 0.03, 5), (x + dx, 0.3, zc, 0.031, 0.031, 5), (x, 0.645, zc, 0.03, 0.03, 5), views=(EF, EF, (F_,), ())[k], role="texture")
    line(p, "table-shade", "table", "table2", (3.2, 3.2, 1.2), (0.372, 0.683, 0.1, 0.008), (0.368, 0.683, -0.05, 0.02), (0.362, 0.683, -0.19, 0.026), (0.3, 0.683, -0.232, 0.012), views=(P_,), role="texture")
    case = sway([(0.002, 0.68, -0.038, 0.328, 0.178, 8), (-0.003, 0.715, -0.036, 0.332, 0.181, 8), (0.001, 0.75, -0.038, 0.329, 0.179, 8)])
    under(p, "case-paper", "case", EF, (5.9, 5.9, 0), *case)
    body(p, "case", "case", "case", (6, 6, 2), *case)
    bed = [(0.0, 0.742, -0.038, 0.31, 0.16, 7), (0.0, 0.752, -0.038, 0.31, 0.16, 7)]
    under(p, "bed-paper", "case", (P_,), 2.1, *bed)
    body(p, "lining-bed", "case", "velvet", 2.2, *bed, views=(P_,), role="texture")
    touch(p, "case-touch", "case", "case2", 6.2, (0.2, 0.684, -0.224, 0.12, 0.008, 2.5), (0.23, 0.705, -0.224, 0.09, 0.008, 2.5), (0.275, 0.728, -0.224, 0.045, 0.008, 2.5), (0.305, 0.746, -0.224, 0.012, 0.007, 2.5), views=(E_,))
    touch(p, "case-end-touch", "case", "case2", 6.2, (0.336, 0.684, 0.04, 0.008, 0.095, 2.5), (0.336, 0.71, 0.07, 0.008, 0.065, 2.5), (0.336, 0.745, 0.115, 0.007, 0.02, 2.5), views=(F_,))
    lid = sway([(0.002, 0.75, lean(0.75) + 0.02, 0.328, 0.02, 8), (-0.003, 0.87, lean(0.87) + 0.021, 0.332, 0.021, 8), (0.002, 0.99, lean(0.99) + 0.02, 0.328, 0.02, 8), (0.0, 1.1065, lean(1.1065) + 0.02, 0.33, 0.02, 8)])
    under(p, "lid-paper", "lid", (P_,), 2.9, *lid)
    body(p, "lid", "lid", "case", (4, 4, 3), *lid)
    lining = [(0.0, 0.77, lean(0.77) - 0.004, 0.305, 0.006, 6), (0.004, 0.93, lean(0.93) - 0.004, 0.309, 0.006, 6), (0.0, 1.085, lean(1.085) - 0.004, 0.305, 0.006, 6)]
    under(p, "lid-lining-paper", "lid", (E_,), 4.1, *lining)
    body(p, "lid-lining", "lid", "velvet", (4.2, 3.9, 2.95), *lining, views=(E_,), role="texture")
    touch(p, "lid-fold", "lid", "velvet2", (4.3, 3.9, 2.95), (0.16, 0.775, lean(0.775) - 0.01, 0.14, 0.006, 2.5), (0.2, 0.85, lean(0.85) - 0.01, 0.1, 0.006, 2.5), (0.19, 0.93, lean(0.93) - 0.01, 0.11, 0.006, 2.5), (0.26, 1.02, lean(1.02) - 0.01, 0.04, 0.006, 2.5), (0.288, 1.075, lean(1.075) - 0.01, 0.01, 0.005, 2.5), views=(E_,))
    touch(p, "lid-end-touch", "lid", "case2", 4.4, (0.336, 0.76, lean(0.76) + 0.022, 0.008, 0.016, 2.5), (0.336, 0.88, lean(0.88) + 0.026, 0.008, 0.012, 2.5), (0.336, 1.0, lean(1.0) + 0.03, 0.007, 0.006, 2.5), views=(F_,))
    outline = [(-0.3, 0.728, -0.078, 0.0275, 0.128, 6), (-0.19, 0.729, -0.078, 0.0275, 0.13, 6), (-0.155, 0.728, -0.07, 0.0275, 0.138, 6), (-0.1, 0.729, -0.06, 0.0275, 0.148, 6), (-0.05, 0.728, -0.058, 0.0275, 0.15, 6), (0.0, 0.729, -0.061, 0.0275, 0.147, 6), (0.05, 0.728, -0.07, 0.0275, 0.138, 6), (0.09, 0.729, -0.078, 0.0275, 0.13, 6), (0.195, 0.728, -0.08, 0.0275, 0.128, 6), (0.26, 0.728, -0.165, 0.0275, 0.043, 6)]
    plank(p, "zither", "zither", "top", (5, 5, 5), *outline)
    plank(p, "fretboard", "zither", "rosewood", (5.2, 5.2, 5.2), (-0.27, 0.76, -0.178, 0.008, 0.03, 4), (-0.06, 0.761, -0.176, 0.008, 0.032, 4), (0.145, 0.76, -0.178, 0.008, 0.03, 4), role="texture")
    line(p, "pins", "zither", "nickel2", (5.3, 5.3, 5.3), (0.238, 0.76, -0.17, 0.012), (0.218, 0.76, -0.1, 0.02), (0.196, 0.76, -0.03, 0.018), (0.18, 0.76, 0.02, 0.008), views=(P_,), role="texture")
    line(p, "top-shade", "zither", "top2", (5.1, 5.1, 5.1), (0.17, 0.758, 0.036, 0.006), (0.14, 0.758, 0.0, 0.016), (0.12, 0.758, -0.05, 0.022), (0.06, 0.758, -0.1, 0.02), (-0.04, 0.758, -0.128, 0.008), views=(P_,), role="texture")
    drop(p, "sound-hole", "zither", "hole", (5.4, 5.4, 5.4), (-0.03, 0.758, -0.043), (0.035, 0.004, 0.035), views=(P_,))
    drop(p, "worn-top", "zither", "bare", (5.5, 5.5, 5.5), (0.13, 0.759, -0.118), (0.045, 0.004, 0.032), views=(P_,))
    s.ground(E_, "ground", ROOT, [(-0.5, 0.0), (0.0, 0.02), (0.46, 0.0), (0.6, -0.05), (0.1, -0.1), (-0.42, -0.06)])
    s.ground(F_, "ground", ROOT, [(-0.34, 0.0), (0.0, 0.02), (0.3, 0.0), (0.44, -0.05), (0.08, -0.1), (-0.28, -0.06)])
    s.ground(P_, "ground", ROOT, [(0.41, 0.1), (0.42, -0.1), (0.41, -0.26), (0.1, -0.27), (-0.15, -0.265), (0.05, -0.35), (0.42, -0.35), (0.52, -0.27), (0.53, -0.05)])


def s500(p):
    s = p.s
    block(p, "table-top", "table", "table2", (3, 3, 1), (-0.4, 0.4), (0.6, 0.68), (-0.25, 0.25), (0.004, -0.004), 8, views=EF, role="texture")
    block(p, "table-top", "table", "table", 1, (-0.4, 0.4), (0.6, 0.68), (-0.25, 0.25), (0.004, -0.004), 8, views=(P_,), solid=False)
    for k, (x, zc, dx) in enumerate(((-0.345, -0.195, 0.005), (0.345, -0.195, -0.005), (0.345, 0.195, 0.004), (-0.345, 0.195, -0.004))):
        body(p, f"leg-{k + 1}", "table", "beech2", 1, (x, 0.0, zc, 0.037, 0.037, 4), (x + dx, 0.3, zc, 0.038, 0.038, 4), (x, 0.605, zc, 0.037, 0.037, 4), views=(EF, EF, (F_,), ())[k], role="texture")
    case = sway([(0.003, 0.68, -0.038, 0.327, 0.178, 7), (-0.003, 0.715, -0.035, 0.332, 0.181, 7), (0.001, 0.75, -0.038, 0.329, 0.179, 7)], 2)
    under(p, "case-paper", "case", (P_,), 1.9, *case)
    body(p, "case", "case", "case2", (6, 6, 2), *case, role="texture")
    bed = [(0.0, 0.74, -0.038, 0.3, 0.15, 6), (0.0, 0.752, -0.038, 0.3, 0.15, 6)]
    under(p, "bed-paper", "case", (P_,), 2.1, *bed)
    body(p, "lining-bed", "case", "velvet", 2.2, *bed, views=(P_,), role="texture")
    lid = sway([(0.003, 0.75, lean(0.75) + 0.025, 0.327, 0.025, 7), (-0.003, 0.93, lean(0.93) + 0.026, 0.332, 0.026, 7), (0.0, 1.106, lean(1.106) + 0.024, 0.33, 0.024, 7)], 2)
    under(p, "lid-paper", "lid", (P_,), 2.9, *lid)
    body(p, "lid", "lid", "case", (4, 4, 3), *lid, views=(E_,))
    body(p, "lid", "lid", "case2", (4, 4, 3), *lid, views=FP, solid=False, role="texture")
    lining = [(0.0, 0.79, lean(0.79) - 0.006, 0.28, 0.01, 5), (0.006, 0.93, lean(0.93) - 0.006, 0.286, 0.01, 5), (0.0, 1.065, lean(1.065) - 0.006, 0.28, 0.01, 5)]
    under(p, "lid-lining-paper", "lid", (E_,), 4.1, *lining)
    body(p, "lid-lining", "lid", "velvet", (4.2, 3.9, 2.95), *lining, views=(E_,), role="texture")
    touch(p, "lid-fold", "lid", "velvet2", (4.3, 3.9, 2.95), (0.15, 0.8, lean(0.8) - 0.02, 0.12, 0.012, 2.5), (0.2, 0.88, lean(0.88) - 0.02, 0.07, 0.012, 2.5), (0.19, 0.96, lean(0.96) - 0.02, 0.08, 0.012, 2.5), (0.25, 1.04, lean(1.04) - 0.02, 0.02, 0.01, 2.5), views=(E_,))
    outline = [(-0.3, 0.73, -0.078, 0.03, 0.126, 5), (-0.17, 0.731, -0.076, 0.03, 0.132, 5), (-0.05, 0.73, -0.058, 0.03, 0.15, 5), (0.08, 0.731, -0.076, 0.03, 0.132, 5), (0.2, 0.73, -0.082, 0.03, 0.126, 5), (0.26, 0.73, -0.162, 0.03, 0.046, 5)]
    for name in ("zither-paper", "zither-paper-2"):
        plank(p, name, "zither", "paper", 4.9, *outline, views=(P_,), solid=False, role="texture")
    plank(p, "zither", "zither", "top", (5, 5, 5), *outline, views=(P_,), role="texture")
    plank(p, "fretboard", "zither", "rosewood", (5.2, 5.2, 5.2), (-0.27, 0.764, -0.172, 0.008, 0.035, 3), (-0.06, 0.765, -0.168, 0.008, 0.04, 3), (0.15, 0.764, -0.172, 0.008, 0.035, 3), views=(P_,), role="texture")
    s.ground(E_, "ground", ROOT, [(-0.52, 0.0), (0.0, 0.03), (0.5, 0.0), (0.64, -0.12), (0.05, -0.2), (-0.46, -0.13)])
    s.ground(F_, "ground", ROOT, [(-0.36, 0.0), (0.0, 0.03), (0.33, 0.0), (0.46, -0.12), (0.05, -0.2), (-0.3, -0.13)])
    s.ground(P_, "ground", ROOT, [(0.42, 0.05), (0.43, -0.15), (0.41, -0.27), (0.1, -0.28), (0.15, -0.42), (0.5, -0.42), (0.62, -0.3), (0.63, -0.05)])


SHEETS = [
    (50, s50,
     [("The zither in its open case on the table, painted wet: in plan the Salzburg outline with its bulge as a pale ochre wash on a green velvet bed, a full ochre touch sweeping from the pin end, the sienna fretboard along the front with a pale worn streak, the sound hole a sepia drop, the bare patch under the wrist as paper; in the side view the standing lid with its green lining, a full green fold and the yellowed price label above the pale grey case.",
       "Die Zither im offenen Koffer auf dem Tisch, nass gemalt: im Grundriss der Salzburger Umriss mit seiner Ausbuchtung als helle Ockerlavierung auf grünem Samtbett, ein voller Ockertupfer vom Stimmstock her, das Griffbrett in Siena an der Vorderkante mit hellem Abriebstreifen, das Schallloch ein Sepiatropfen, die blanke Stelle unter dem Handgelenk als Papier; in der Seitenansicht der stehende Deckel mit grünem Futter, einer vollgrünen Falte und dem vergilbten Preisschild über dem hellgrauen Koffer."),
      ("Envelope 0.80 x 0.50 x 1.11 m. Case walls are painted 10 mm thick instead of 5 mm, strings as five pencil strokes of 4 mm, pins 12 mm, the ring plectrum 28 mm.",
       "Hülle 0,80 x 0,50 x 1,11 m. Die Kofferwände sind 10 mm dick gemalt statt 5 mm, die Saiten als fünf Bleistiftstriche von 4 mm, die Wirbel 12 mm, der Zitherring 28 mm."),
      ("Twenty-nine free strings are five strokes, the five melody strings one; the frets five ticks; the wirbel field six dots behind one bridge stroke; tuner plate and buttons one grey block with a stroke.",
       "Neunundzwanzig Freisaiten sind fünf Striche, die fünf Melodiesaiten einer; die Bünde fünf Striche; das Wirbelfeld sechs Punkte hinter einem Stegstrich; Mechanikplatte und Knöpfe ein grauer Block mit einem Strich."),
      ("Feet of the zither, melody bridge, far scuffs seen only from behind, the lettering of the label.", "Füsse der Zither, Melodiesteg, die hinteren Scheuerstellen, die Schrift des Schilds.")],
     [("A hollow case of four walls and a bottom with the green bed, the zither as a maple body under a spruce top drawn span by span along its length, the leaning lid with lining and label on its bone, the table of top, four legs and four aprons; every touch is a thin body of its own.",
       "Ein hohler Koffer aus vier Wänden und Boden mit dem grünen Bett, die Zither als Ahornkörper unter einer Fichtendecke, Spanne für Spanne entlang ihrer Länge gezeichnet, der geneigte Deckel mit Futter und Schild an seinem Knochen, der Tisch aus Platte, vier Beinen und vier Zargen; jeder Tupfer ist ein eigener dünner Körper."),
      ("As the 1:50 drawing; touches stand 3 to 8 mm proud, pencil lines are graphite strokes of 4 to 6 mm.", "Wie die Zeichnung 1:50; die Tupfer stehen 3 bis 8 mm vor, Bleistiftlinien sind Graphitstriche von 4 bis 6 mm."),
      ("The lid is a solid slab with the lining on its face.", "Der Deckel ist eine massive Scheibe mit dem Futter auf der Fläche."),
      ("The ground wash and the paper eye of the ring (paint on the paper).", "Die Bodenlavierung und das Papierauge des Rings (Farbe auf dem Papier).")]),
    (100, s100,
     [("Half the size, a bigger brush: the ochre outline with its bulge on the green bed, one full ochre sweep, the sienna fretboard with its worn streak, sound hole and bare patch as two dots, two string strokes and the dark stroke of the pins; the lid a green field with one fold and the label.",
       "Halb so gross, ein grösserer Pinsel: der Ockerumriss mit Ausbuchtung auf dem grünen Bett, ein voller Ockerschwung, das Griffbrett in Siena mit seinem Abriebstreifen, Schallloch und blanke Stelle als zwei Punkte, zwei Saitenstriche und der dunkle Strich der Wirbel; der Deckel ein grünes Feld mit einer Falte und dem Schild."),
      ("Envelope 0.80 x 0.50 x 1.11 m. Case walls are painted 18 mm thick, the table top 30 mm, strings 8 mm, the ring 32 mm.",
       "Hülle 0,80 x 0,50 x 1,11 m. Die Kofferwände sind 18 mm dick gemalt, die Tischplatte 30 mm, Saiten 8 mm, der Ring 32 mm."),
      ("All strings are two strokes, the frets one tick, pins and bridge one stroke.", "Alle Saiten sind zwei Striche, die Bünde ein Strich, Wirbel und Steg ein Strich."),
      ("Catches, hinges, divider, hitch bridge, tuner plate, rosette, foot marks as pencil, two of four scuffs.", "Deckelschlösser, Scharniere, Trennwand, Anhängesteg, Mechanikplatte, Rosette, Fussspuren als Bleistift, zwei von vier Scheuerstellen.")],
     [("Hollow case with bed, zither body and top, lid slab with lining, table with aprons; the touches are bodies of their own.", "Hohler Koffer mit Bett, Zitherkörper und Decke, Deckelscheibe mit Futter, Tisch mit Zargen; die Tupfer sind eigene Körper."),
      ("As the 1:100 drawing; touches stand 5 to 12 mm proud, graphite strokes are 8 mm.", "Wie die Zeichnung 1:100; die Tupfer stehen 5 bis 12 mm vor, Graphitstriche sind 8 mm."),
      ("The pins are one rod, the label one pillow.", "Die Wirbel sind ein Stab, das Schild ein Kissen."),
      ("The ground wash (paint on the paper).", "Die Bodenlavierung (Farbe auf dem Papier).")]),
    (200, s200,
     [("One wash per mass: the table an ochre top on sienna legs, the case a pale grey block with a dark touch, the lid a grey frame round a green field with a full green fold, the zither one ochre shape with its bulge, a sienna stroke for the fretboard, a dark one for the pins, the sound hole a dot and the worn patch a paper dot.",
       "Eine Lavierung je Masse: der Tisch eine Ockerplatte auf Sienabeinen, der Koffer ein hellgrauer Block mit dunklem Tupfer, der Deckel ein grauer Rahmen um ein grünes Feld mit vollgrüner Falte, die Zither eine Ockerform mit Ausbuchtung, ein Sienastrich für das Griffbrett, ein dunkler für die Wirbel, das Schallloch ein Punkt und die blanke Stelle ein Papierpunkt."),
      ("Envelope 0.80 x 0.50 x 1.11 m. Legs are painted 60 mm wide (0.3 mm on paper), the top 40 mm, the fretboard 60 mm; the zither lies 8 mm higher so that it shows above the bed.",
       "Hülle 0,80 x 0,50 x 1,11 m. Die Beine sind 60 mm breit gemalt (0,3 mm auf dem Papier), die Platte 40 mm, das Griffbrett 60 mm; die Zither liegt 8 mm höher, damit sie über dem Bett sichtbar ist."),
      ("Walls, bottom and bed are one block with a green top; the four aprons one frame; body and top of the zither one shape.", "Wände, Boden und Bett sind ein Block mit grüner Oberseite; die vier Zargen ein Rahmen; Körper und Decke der Zither eine Form."),
      ("Strings, frets, handle, latches, label, scuffs, table wear, every pencil detail.", "Saiten, Bünde, Griff, Schlösser, Schild, Scheuerstellen, Tischspuren, jedes Bleistiftdetail.")],
     [("Soft bodies: table top, frame and four legs, case block with bed, lid slab with lining, zither with fretboard, and the touches as bodies of their own.", "Weiche Körper: Tischplatte, Rahmen und vier Beine, Kofferblock mit Bett, Deckelscheibe mit Futter, Zither mit Griffbrett und die Tupfer als eigene Körper."),
      ("As the 1:200 drawing; touches stand 8 to 20 mm proud.", "Wie die Zeichnung 1:200; die Tupfer stehen 8 bis 20 mm vor."),
      ("Case and lid are solid.", "Koffer und Deckel sind massiv."),
      ("The ground wash (paint on the paper).", "Die Bodenlavierung (Farbe auf dem Papier).")]),
    (500, s500,
     [("The sign of the object, two millimetres high: a dark ochre top on two sienna legs, a dark case, and above it the lid in pencil round a green blot with a full green drop; from above a pale ochre shape with a sienna stroke on green.",
       "Das Zeichen des Gegenstands, zwei Millimeter hoch: eine dunkle Ockerplatte auf zwei Sienabeinen, ein dunkler Koffer und darüber der Deckel im Bleistift um einen grünen Fleck mit vollgrünem Tropfen; von oben eine helle Ockerform mit Sienastrich auf Grün."),
      ("Envelope 0.80 x 0.50 x 1.11 m. Legs 75 mm wide as in the realistic drawing of this scale, the table top with apron 80 mm, the fretboard 75 mm, the lid 50 mm thick.",
       "Hülle 0,80 x 0,50 x 1,11 m. Beine 75 mm breit wie in der realistischen Zeichnung dieses Massstabs, die Tischplatte samt Zarge 80 mm, das Griffbrett 75 mm, der Deckel 50 mm dick."),
      ("Top and aprons one bar; case one block; zither one shape.", "Platte und Zargen ein Balken; Koffer ein Block; Zither eine Form."),
      ("Strings, pins, worn patch, sound hole, hardware, every trace of use, every pencil line but lid and table top.", "Saiten, Wirbel, blanke Stelle, Schallloch, Beschläge, jede Gebrauchsspur, jede Bleistiftlinie ausser Deckel und Tischplatte.")],
     [("Twelve bodies: table bar and four legs, case block with green bed, lid slab with lining and a full green touch, zither and fretboard.", "Zwölf Körper: Tischbalken und vier Beine, Kofferblock mit grünem Bett, Deckelscheibe mit Futter und vollgrünem Tupfer, Zither und Griffbrett."),
      ("As the 1:500 drawing; the green touch stands 30 mm proud.", "Wie die Zeichnung 1:500; der grüne Tupfer steht 30 mm vor."),
      ("Everything is solid.", "Alles ist massiv."),
      ("The ground dash (paint on the paper).", "Der Bodenstrich (Farbe auf dem Papier).")]),
]
only = [int(a) for a in sys.argv[1:]]
for scale, artist, drawn, modelled in SHEETS:
    if only and scale not in only: continue
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
