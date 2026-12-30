"""🗄️ Used building automation control cabinet on its half pallet in aquarell at 1:50, 1:100, 1:200 and 1:500: light grey sheet steel as bare paper under a pale neutral wash on the shadow half with a narrow neutral tint touch and a cool glaze on the turn-away, the dark plinth in neutral tint with a sepia core, the pallet in pale ochre, the lamps and the isolator as the only pure colours. Every number is placed by hand."""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import math
import board
from board import E_, F_, P_, K, ALL, text, soft
from garden import Garden, orient

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🧱️components/used-control-cabinet", "pallet"
EF, EP, FP = (E_, F_), (E_, P_), (F_, P_)
INK = {"wood": ("softwood", "yellow-ochre-pale", .9), "wood2": ("softwood", "yellow-ochre", .7), "wood3": ("softwood", "neutral-tint-pale", .8), "wood4": ("softwood", "sepia", .5),
       "steel": ("painted-steel", "paper", .95), "shade": ("painted-steel", "neutral-tint-pale", .85), "steel2": ("painted-steel", "neutral-tint", .65), "cool": ("painted-steel", "shadow-blue", .75), "ghost": ("painted-steel", "paper", .95), "scuff": ("painted-steel", "burnt-sienna", .65), "paper": ("painted-steel", "paper", .95),
       "plinth": ("plinth-steel", "neutral-tint-pale", .8), "plinth2": ("plinth-steel", "neutral-tint", .6), "plinth3": ("plinth-steel", "sepia", .5),
       "zinc": ("galvanised-steel", "ultramarine-pale", .85), "zinc2": ("galvanised-steel", "neutral-tint", .6), "chip": ("galvanised-steel", "paper", .95), "rust": ("galvanised-steel", "burnt-sienna", .65),
       "duct": ("pvc-duct", "neutral-tint-pale", .8), "duct2": ("pvc-duct", "shadow-blue", .7),
       "device": ("polymer", "paper", .95), "device2": ("polymer", "shadow-blue", .7), "dark": ("polymer", "neutral-tint", .6), "panel": ("polymer", "neutral-tint-pale", .8), "screen": ("polymer", "ultramarine-pale", .85), "glint": ("polymer", "ultramarine", .65),
       "red": ("polymer", "alizarin", .65), "amber": ("polymer", "yellow-ochre", .7), "green": ("polymer", "sap-green", .7), "pocket": ("polymer", "shadow-blue", .75),
       "gland": ("polyamide", "neutral-tint", .6), "cable": ("pvc-cable", "sepia", .5), "core": ("transformer-core", "burnt-sienna-pale", .85), "core2": ("transformer-core", "burnt-sienna", .65),
       "g": ("painted-steel", "graphite", .35), "gw": ("softwood", "graphite", .35), "gd": ("polymer", "graphite", .35)}
NOTES = text("Used control cabinet on its half pallet, painted wet: the light grey sheet steel is bare paper in the light and a pale neutral wash over the shadow half, with a narrow touch of neutral tint low on the shadow side and a cool blue glaze where the door turns from the light, the dark plinth is neutral tint with a sepia core, the pallet pale ochre; the ghosts of the removed labels stay bare paper, the three lamps and the red isolator on its yellow plate are the only pure colours, the cut cables stand as sepia stubs on the roof.",
             "Gebrauchter Schaltschrank auf seiner Halbpalette, nass gemalt: das lichtgraue Stahlblech ist im Licht blankes Papier und über der Schattenhälfte eine helle neutrale Lavierung, mit einem schmalen Tupfer Neutraltinte unten auf der Schattenseite und einer kühlen blauen Lasur, wo sich die Tür vom Licht abwendet, der dunkle Sockel ist Neutraltinte mit Sepiakern, die Palette heller Ocker; die Schatten der entfernten Schilder bleiben blankes Papier, die drei Leuchtmelder und der rote Hauptschalter auf gelber Platte sind die einzigen reinen Farben, die gekappten Kabel stehen als Sepiastummel auf dem Dach.")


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


def s50(p):
    s, inside = p.s, dict(views=(F_,))
    for i, (x, dx) in enumerate(((-0.25, 0.002), (0.0, -0.002), (0.25, 0.0015))):
        block(p, f"bottom-board-{i}", "pallet", "wood", 1, (x - 0.05, x + 0.05), (0.0, 0.023), (-0.4, 0.4), (dx, 0.0), 8, views=EF if i == 2 else (E_,))
        for j, (zc, dz) in enumerate(((-0.35, 0.002), (0.0, -0.003), (0.35, 0.002))):
            block(p, f"block-{i}-{j}", "pallet", "wood", 1.2, (x - 0.05, x + 0.05), (0.021, 0.101), (zc - 0.05, zc + 0.05), (dz, dx), 6, views=tuple(v for v, on in ((E_, j == 2), (F_, i == 2)) if on))
    for j, (zc, dy) in enumerate(((-0.35, 0.0), (0.0, 0.001), (0.35, -0.001))):
        block(p, f"cross-board-{j}", "pallet", "wood", 1.4, (-0.3, 0.3), (0.099 + dy, 0.123), (zc - 0.05, zc + 0.05), (0.002, 0.0), 8, views=EF if j == 2 else (F_,))
    block(p, "deck", "pallet", "wood", (1.6, 1.6, 1), (-0.3, 0.3), (0.121, 0.144), (-0.4, 0.4), (0.002, -0.002), 9)
    touch(p, "block-shade", "pallet", "wood2", (1.8, 1.8, 1), (0.262, 0.024, 0.403, 0.036, 0.004, 2.5), (0.268, 0.05, 0.403, 0.03, 0.004, 2.5), (0.278, 0.08, 0.403, 0.02, 0.004, 2.5), (0.286, 0.099, 0.403, 0.01, 0.004, 2.5), views=(E_,))
    touch(p, "block-shade-front", "pallet", "wood2", 1.8, (0.303, 0.024, 0.36, 0.004, 0.036, 2.5), (0.303, 0.045, 0.366, 0.004, 0.03, 2.5), (0.303, 0.07, 0.376, 0.004, 0.018, 2.5), (0.303, 0.098, 0.388, 0.004, 0.006, 2.5), views=(F_,))
    touch(p, "block-shade-mid", "pallet", "wood2", 1.8, (0.303, 0.024, 0.014, 0.004, 0.03, 2.5), (0.303, 0.06, 0.022, 0.004, 0.022, 2.5), (0.303, 0.098, 0.036, 0.004, 0.008, 2.5), views=(F_,))
    line(p, "deck-grey", "pallet", "wood3", (1.9, 1.9, 1.3), (0.215, 0.146, 0.33, 0.012), (0.235, 0.146, 0.15, 0.03), (0.25, 0.146, -0.05, 0.022), (0.245, 0.146, -0.2, 0.034), (0.26, 0.146, -0.36, 0.014), views=(P_,), role="texture")
    line(p, "deck-grey-back", "pallet", "wood3", (1.9, 1.9, 1.3), (-0.26, 0.146, 0.3, 0.01), (-0.245, 0.146, 0.1, 0.026), (-0.25, 0.146, -0.12, 0.018), (-0.235, 0.146, -0.3, 0.012), views=(P_,), role="texture")
    line(p, "deck-shade", "pallet", "wood2", (1.9, 1.9, 1.4), (0.285, 0.147, -0.1, 0.004), (0.275, 0.147, -0.22, 0.014), (0.262, 0.147, -0.32, 0.026), (0.25, 0.147, -0.385, 0.012), views=(P_,), role="texture")
    pen(p, "grain-front", "pallet", "gw", (2, 2, 1.5), (0.225, 0.146, 0.36), (0.232, 0.146, 0.1), (0.226, 0.146, -0.12), views=(P_,))
    pen(p, "grain-back", "pallet", "gw", (2, 2, 1.5), (-0.275, 0.146, 0.2), (-0.268, 0.146, -0.05), (-0.276, 0.146, -0.34), views=(P_,))
    block(p, "chock-back", "pallet", "wood2", 2.4, (-0.19, -0.15), (0.144, 0.184), (-0.38, 0.38), (0.001, 0.003), 6, views=EP)
    block(p, "chock-front", "pallet", "wood2", (2.4, 3.6, 2.4), (0.15, 0.19), (0.144, 0.184), (-0.38, 0.38), (-0.001, -0.003), 6)
    for k, zc in enumerate((-0.27, 0.24)):
        drop(p, f"nail-{k}", "pallet", "wood4", (2.5, 3.7, 2.5), (0.17, 0.184, zc), (0.007, 0.003, 0.007), views=FP)

    block(p, "plinth", "cabinet", "plinth", 3, (-0.15, 0.15), (0.144, 0.244), (-0.4, 0.4), (0.002, -0.002), 8, views=EF)
    touch(p, "plinth-shade", "cabinet", "plinth2", 3.1, (0.153, 0.15, 0.1, 0.004, 0.292, 2.5), (0.153, 0.18, 0.13, 0.004, 0.262, 2.5), (0.153, 0.21, 0.19, 0.004, 0.202, 2.5), (0.153, 0.238, 0.24, 0.004, 0.152, 2.5), views=(F_,))
    touch(p, "plinth-shade-side", "cabinet", "plinth2", 3.1, (0.04, 0.15, 0.403, 0.104, 0.004, 2.5), (0.05, 0.185, 0.403, 0.094, 0.004, 2.5), (0.072, 0.215, 0.403, 0.072, 0.004, 2.5), (0.09, 0.238, 0.403, 0.054, 0.004, 2.5), views=(E_,))
    drop(p, "plinth-core", "cabinet", "plinth3", 3.2, (0.155, 0.166, 0.33), (0.004, 0.015, 0.055), views=(F_,))
    drop(p, "plinth-core-side", "cabinet", "plinth3", 3.2, (0.112, 0.164, 0.405), (0.03, 0.013, 0.004), views=(E_,))
    drop(p, "plinth-chip", "cabinet", "chip", 3.3, (0.153, 0.158, -0.34), (0.004, 0.013, 0.022), views=(F_,))
    touch(p, "chip-rust", "cabinet", "rust", 3.4, (0.154, 0.148, -0.332, 0.004, 0.012, 2.5), (0.154, 0.156, -0.318, 0.004, 0.009, 2.5), (0.154, 0.168, -0.312, 0.004, 0.004, 2.5), views=(F_,))

    wall = [(-0.012, 0.244, 0.3925, 0.136, 0.0075, 8), (-0.01, 0.7, 0.393, 0.138, 0.0075, 8), (-0.013, 1.2, 0.392, 0.135, 0.0075, 8), (-0.01, 1.65, 0.393, 0.138, 0.0075, 8), (-0.0115, 2.044, 0.3925, 0.1365, 0.0075, 8)]
    body(p, "side-hinge", "cabinet", "steel", 4, *sway(wall), views=EF)
    body(p, "side-lock", "cabinet", "steel", 4, *sway([(x, y, -z, a, b, e) for x, y, z, a, b, e in wall]), views=(F_,))
    body(p, "rear", "cabinet", "steel", 3.9, (-0.141, 0.244, 0.0, 0.0075, 0.4, 8), (-0.14, 1.1, 0.002, 0.0075, 0.401, 8), (-0.141, 2.044, 0.0, 0.0075, 0.4, 8), views=(F_,))
    roof = [(-0.0115, 2.029, 0.0, 0.1365, 0.4, 9), (-0.011, 2.037, 0.002, 0.137, 0.401, 9), (-0.0115, 2.044, 0.0, 0.1365, 0.4, 9)]
    under(p, "roof-paper", "cabinet", (P_,), 3.95, *roof)
    body(p, "roof", "cabinet", "steel", 4, *roof, views=FP)
    block(p, "floor", "cabinet", "steel", 4, (-0.148, 0.125), (0.244, 0.259), (-0.4, 0.4), (0.0, 0.002), 9, **inside)
    touch(p, "side-shade", "cabinet", "shade", 4.2, (0.02, 0.26, 0.402, 0.1, 0.004, 2.5), (0.035, 0.6, 0.402, 0.085, 0.004, 2.5), (0.06, 1.0, 0.402, 0.06, 0.004, 2.5), (0.05, 1.3, 0.402, 0.07, 0.004, 2.5), (0.075, 1.6, 0.402, 0.045, 0.004, 2.5), (0.095, 1.85, 0.402, 0.024, 0.004, 2.5), (0.111, 2.0, 0.402, 0.006, 0.004, 2.5), views=(E_,))
    touch(p, "side-dark", "cabinet", "steel2", 4.3, (0.062, 0.256, 0.405, 0.056, 0.004, 2.5), (0.07, 0.3, 0.405, 0.05, 0.004, 2.5), (0.086, 0.4, 0.405, 0.033, 0.004, 2.5), (0.098, 0.55, 0.405, 0.02, 0.004, 2.5), (0.109, 0.72, 0.405, 0.007, 0.004, 2.5), views=(E_,))
    touch(p, "side-cool", "cabinet", "cool", 4.25, (0.106, 1.0, 0.404, 0.004, 0.004, 2.5), (0.098, 1.2, 0.404, 0.014, 0.004, 2.5), (0.094, 1.5, 0.404, 0.02, 0.004, 2.5), (0.102, 1.78, 0.404, 0.012, 0.004, 2.5), (0.11, 1.95, 0.404, 0.004, 0.004, 2.5), views=(E_,))
    line(p, "side-scuff-0", "cabinet", "scuff", 4.4, (-0.09, 0.564, 0.404, 0.003), (-0.04, 0.59, 0.404, 0.007), (0.02, 0.614, 0.404, 0.003), views=(E_,), role="texture")
    pen(p, "side-scuff-1", "cabinet", "g", 4.5, (-0.06, 0.524, 0.403), (0.0, 0.56, 0.403), (0.05, 0.584, 0.403), views=(E_,))
    pen(p, "side-fold-front", "cabinet", "g", 4.5, (0.108, 0.27, 0.403), (0.111, 1.1, 0.403), (0.109, 1.82, 0.403), views=(E_,))
    pen(p, "side-fold-back", "cabinet", "g", 4.5, (-0.134, 0.4, 0.403), (-0.136, 1.2, 0.403), (-0.134, 2.02, 0.403), views=(E_,))
    line(p, "roof-shade", "cabinet", "shade", 4.2, (0.1, 2.046, 0.2, 0.006), (0.092, 2.046, 0.0, 0.02), (0.08, 2.046, -0.18, 0.034), (0.066, 2.046, -0.31, 0.046), (0.07, 2.046, -0.375, 0.022), views=(P_,), role="texture")
    line(p, "roof-dark", "cabinet", "steel2", 4.3, (0.108, 2.048, -0.2, 0.004), (0.1, 2.048, -0.3, 0.012), (0.094, 2.048, -0.372, 0.016), views=(P_,), role="texture")
    pen(p, "roof-fold", "cabinet", "g", 4.5, (-0.12, 2.046, 0.38), (-0.118, 2.046, 0.0), (-0.121, 2.046, -0.3), views=(P_,))
    for k, (zc, lx, lz) in enumerate(((-0.2, 0.004, 0.003), (-0.1, -0.003, -0.004), (0.0, 0.002, 0.005), (0.1, -0.004, 0.002), (0.2, 0.003, -0.003))):
        drop(p, f"gland-{k}", "cabinet", "gland", 5, (-0.07, 2.057, zc), (0.017, 0.013, 0.017), views=ALL if k == 2 else FP)
        line(p, f"cable-stub-{k}", "cabinet", "cable", 5.1, (-0.07, 2.066, zc, 0.008), (-0.07 + lx, 2.104, zc + lz, 0.008), views=ALL if k == 2 else FP, role="texture")
    for k, (x, zc) in enumerate(((0.085, 0.36), (0.085, -0.36), (-0.085, 0.36), (-0.085, -0.36))):
        drop(p, f"eyebolt-{k}", "cabinet", "zinc", 5, (x, 2.064, zc), (0.02, 0.02, 0.007), role="body", views=ALL if k in (0, 2) else FP)

    block(p, "mounting-plate", "cabinet", "zinc", 4.1, (-0.121, -0.115), (0.294, 1.994), (-0.35, 0.35), (0.0, 0.003), 9, **inside)
    for name, zc in (("duct-right", -0.33), ("duct-left", 0.33)):
        body(p, name, "cabinet", "duct", 4.2, (-0.085, 0.344, zc, 0.03, 0.02, 6), (-0.085, 1.15, zc + 0.002, 0.03, 0.021, 6), (-0.085, 1.964, zc, 0.03, 0.02, 6), **inside)
    for k, (y, bow) in enumerate(((0.364, 0.002), (0.624, -0.003), (0.904, 0.002), (1.164, 0.003), (1.424, -0.002), (1.684, 0.002), (1.944, -0.002))):
        line(p, f"duct-{k}", "cabinet", "duct", 4.3, (-0.085, y, -0.31, 0.02), (-0.085, y + bow, 0.0, 0.021), (-0.085, y, 0.31, 0.02), role="texture", **inside)
    line(p, "terminals-lower", "cabinet", "device2", 4.4, (-0.087, 0.493, -0.29, 0.022), (-0.087, 0.496, 0.0, 0.023), (-0.087, 0.493, 0.29, 0.022), role="texture", **inside)
    line(p, "terminals-upper", "cabinet", "device2", 4.4, (-0.087, 0.765, -0.29, 0.022), (-0.087, 0.762, 0.0, 0.023), (-0.087, 0.765, 0.29, 0.022), role="texture", **inside)
    for k, zc in enumerate((-0.2, -0.06, 0.1, 0.22)):
        pen(p, f"terminal-tick-{k}", "cabinet", "gd", 4.8, (-0.064, 0.474 + 0.271 * (k % 2), zc), (-0.064, 0.514 + 0.271 * (k % 2), zc + 0.002), **inside)
    block(p, "io-modules", "cabinet", "device", 4.4, (-0.115, -0.04), (0.984, 1.084), (-0.29, 0.16), (0.0, 0.003), 7, **inside)
    touch(p, "io-shade", "cabinet", "device2", 4.5, (-0.038, 0.99, -0.02, 0.004, 0.17, 2.5), (-0.038, 1.01, 0.02, 0.004, 0.13, 2.5), (-0.038, 1.04, 0.08, 0.004, 0.07, 2.5), (-0.038, 1.07, 0.13, 0.004, 0.02, 2.5), **inside)
    for k, zc in enumerate((-0.2, -0.11, -0.02, 0.07)):
        pen(p, f"io-tick-{k}", "cabinet", "gd", 4.8, (-0.036, 0.992, zc), (-0.036, 1.076, zc + 0.002), **inside)
    block(p, "coupling-relays", "cabinet", "dark", 4.4, (-0.115, -0.05), (0.994, 1.074), (0.18, 0.29), (0.0, 0.002), 6, role="texture", **inside)
    for k, (z0, lean) in enumerate(((-0.29, 0.003), (-0.09, -0.002), (0.11, 0.002))):
        block(p, f"controller-{k}", "cabinet", "device", 4.4, (-0.11, -0.045), (1.239, 1.349), (z0, z0 + 0.18), (0.0, lean), 7, **inside)
        drop(p, f"controller-face-{k}", "cabinet", "dark", 4.6, (-0.043, 1.31 - 0.004 * k, z0 + 0.06 + 0.01 * k), (0.004, 0.02, 0.04), **inside)
    touch(p, "controller-shade", "cabinet", "device2", 4.5, (-0.043, 1.245, 0.2, 0.004, 0.085, 2.5), (-0.043, 1.27, 0.23, 0.004, 0.055, 2.5), (-0.043, 1.31, 0.265, 0.004, 0.02, 2.5), (-0.043, 1.34, 0.28, 0.004, 0.005, 2.5), **inside)
    block(p, "transformer", "cabinet", "core", 4.4, (-0.117, 0.003), (1.489, 1.619), (0.14, 0.29), (0.0, -0.003), 5, **inside)
    touch(p, "transformer-shade", "cabinet", "core2", 4.5, (0.005, 1.495, 0.215, 0.004, 0.07, 2.5), (0.005, 1.52, 0.23, 0.004, 0.056, 2.5), (0.005, 1.56, 0.255, 0.004, 0.03, 2.5), (0.005, 1.6, 0.272, 0.004, 0.01, 2.5), **inside)
    block(p, "power-supply-unit", "cabinet", "device", 4.4, (-0.115, -0.03), (1.492, 1.617), (0.06, 0.12), (0.0, 0.002), 6, **inside)
    line(p, "fuse-terminals", "cabinet", "device2", 4.4, (-0.08, 1.554, -0.28, 0.034), (-0.08, 1.558, -0.14, 0.036), (-0.08, 1.553, 0.0, 0.034), role="texture", **inside)
    block(p, "switch-row", "cabinet", "device", 4.4, (-0.11, -0.04), (1.769, 1.859), (-0.3, 0.024), (0.0, -0.003), 7, **inside)
    line(p, "toggles", "cabinet", "dark", 4.6, (-0.036, 1.816, -0.2, 0.009), (-0.036, 1.812, -0.08, 0.011), (-0.036, 1.815, 0.015, 0.009), role="texture", **inside)
    drop(p, "main-switch", "cabinet", "red", 4.7, (-0.034, 1.814, -0.265), (0.008, 0.022, 0.022), **inside)
    for k, zc in enumerate((-0.224, -0.13, -0.072, -0.024)):
        pen(p, f"breaker-pole-{k}", "cabinet", "gd", 4.8, (-0.037, 1.775, zc), (-0.037, 1.853, zc + 0.002), **inside)
    block(p, "contactors", "cabinet", "device", 4.4, (-0.11, -0.04), (1.774, 1.854), (0.05, 0.14), (0.0, 0.002), 6, **inside)
    block(p, "fuse-holders", "cabinet", "dark", 4.4, (-0.11, -0.04), (1.769, 1.859), (0.16, 0.214), (0.0, 0.002), 6, role="texture", **inside)

    block(p, "document-pocket", "door-inside", "pocket", (5.5, 5.5, 5.5), (0.095, 0.125), (1.064, 1.394), (-0.15, 0.15), (0.0, 0.004), 6, views=(F_,), role="texture")
    door = sway([(0.1375, 0.244, 0.001, 0.0125, 0.398, 9), (0.1375, 0.7, -0.002, 0.0125, 0.401, 9), (0.1375, 1.2, 0.002, 0.0125, 0.398, 9), (0.1375, 1.65, -0.002, 0.0125, 0.4, 9), (0.1375, 2.044, 0.0, 0.0125, 0.399, 9)])
    under(p, "door-paper", "door", (F_,), 5.9, *door)
    body(p, "door", "door", "steel", 6, *door)
    touch(p, "door-shade", "door-face", "shade", 6.1, (0.153, 0.262, 0.03, 0.004, 0.36, 2.5), (0.153, 0.4, 0.06, 0.004, 0.33, 2.5), (0.153, 0.7, 0.13, 0.004, 0.262, 2.5), (0.153, 1.0, 0.19, 0.004, 0.2, 2.5), (0.153, 1.25, 0.2, 0.004, 0.19, 2.5), (0.153, 1.5, 0.27, 0.004, 0.12, 2.5), (0.153, 1.75, 0.32, 0.004, 0.07, 2.5), (0.153, 1.95, 0.36, 0.004, 0.03, 2.5), (0.153, 2.02, 0.375, 0.004, 0.008, 2.5), views=(F_,))
    touch(p, "door-dark", "door-face", "steel2", 6.2, (0.156, 0.27, 0.27, 0.004, 0.11, 2.5), (0.156, 0.33, 0.29, 0.004, 0.095, 2.5), (0.156, 0.45, 0.325, 0.004, 0.06, 2.5), (0.156, 0.62, 0.35, 0.004, 0.036, 2.5), (0.156, 0.85, 0.365, 0.004, 0.02, 2.5), (0.156, 1.1, 0.372, 0.004, 0.012, 2.5), (0.156, 1.3, 0.376, 0.004, 0.004, 2.5), views=(F_,))
    touch(p, "door-cool", "door-face", "cool", 6.15, (0.155, 1.36, 0.372, 0.004, 0.004, 2.5), (0.155, 1.5, 0.366, 0.004, 0.016, 2.5), (0.155, 1.75, 0.36, 0.004, 0.024, 2.5), (0.155, 1.93, 0.366, 0.004, 0.016, 2.5), (0.155, 2.02, 0.374, 0.004, 0.004, 2.5), views=(F_,))
    block(p, "touch-panel", "door-face", "panel", 6.4, (0.15, 0.162), (1.644, 1.784), (-0.1, 0.1), (0.0, 0.003), 6, views=(F_,))
    touch(p, "panel-dark", "door-face", "dark", 6.45, (0.164, 1.65, 0.0, 0.003, 0.094, 3), (0.164, 1.68, 0.012, 0.003, 0.082, 3), (0.164, 1.72, 0.03, 0.003, 0.064, 3), (0.164, 1.755, 0.05, 0.003, 0.044, 3), (0.164, 1.778, 0.066, 0.003, 0.026, 3), views=(F_,))
    block(p, "touch-screen", "door-face", "screen", 6.5, (0.163, 0.167), (1.668, 1.76), (-0.078, 0.078), (0.0, -0.002), 5, views=(F_,), role="texture")
    line(p, "screen-glint", "door-face", "glint", 6.6, (0.169, 1.75, -0.058, 0.002), (0.169, 1.728, -0.036, 0.006), (0.169, 1.704, -0.02, 0.005), (0.169, 1.684, -0.012, 0.002), views=(F_,), role="texture")
    for k, (zc, ink) in enumerate(((-0.085, "red"), (-0.035, "amber"), (0.015, "green"))):
        drop(p, f"lamp-{k}", "door-face", ink, 6.5, (0.156, 1.544, zc), (0.006, 0.016, 0.016 - 0.001 * k), views=(F_,))
    pen(p, "label-ghost-lamps", "door-face", "g", 6.6, (0.152, 1.506, -0.108), (0.152, 1.486, -0.106), (0.152, 1.487, 0.04), (0.152, 1.505, 0.042), views=(F_,))
    line(p, "ghost-dirt-lamps", "door-face", "shade", 6.3, (0.152, 1.478, -0.1, 0.004), (0.152, 1.476, -0.03, 0.007), (0.152, 1.479, 0.045, 0.004), views=(F_,), role="texture")
    pen(p, "label-ghost-plant", "door-face", "g", 6.6, (0.152, 1.924, -0.06), (0.152, 1.925, 0.046), (0.152, 1.884, 0.044), (0.152, 1.883, -0.105), (0.152, 1.912, -0.106), views=(F_,))
    line(p, "ghost-dirt-plant", "door-face", "shade", 6.3, (0.152, 1.874, -0.1, 0.004), (0.152, 1.872, -0.02, 0.008), (0.152, 1.876, 0.05, 0.006), (0.152, 1.9, 0.056, 0.004), views=(F_,), role="texture")
    for k, zc in enumerate((-0.07, 0.01)):
        drop(p, f"rivet-hole-{k}", "door-face", "plinth3", 6.7, (0.152, 1.904, zc), (0.003, 0.008, 0.008), views=(F_,))
    block(p, "isolator-plate", "door-face", "amber", 6.4, (0.15, 0.162), (1.794, 1.864), (-0.3, -0.23), (0.0, 0.002), 5, views=(F_,))
    drop(p, "isolator-knob", "door-face", "red", 6.6, (0.178, 1.829, -0.265), (0.017, 0.022, 0.022))
    block(p, "swing-handle", "door-face", "dark", 6.5, (0.15, 0.17), (1.074, 1.224), (-0.375, -0.345), (0.0, 0.002), 5, role="texture")
    pen(p, "handle-pivot", "door-face", "gd", 6.7, (0.171, 1.2, -0.372), (0.171, 1.204, -0.348), views=(F_,))
    s.ground(E_, "ground", ROOT, [(-0.38, 0.0), (0.0, 0.012), (0.34, 0.0), (0.46, -0.03), (0.1, -0.06), (-0.32, -0.04)])
    s.ground(F_, "ground", ROOT, [(-0.48, 0.0), (0.0, 0.012), (0.44, 0.0), (0.58, -0.03), (0.15, -0.06), (-0.4, -0.04)])
    s.ground(P_, "ground", ROOT, [(0.305, 0.25), (0.31, -0.1), (0.306, -0.405), (0.1, -0.41), (-0.12, -0.406), (0.04, -0.46), (0.32, -0.47), (0.385, -0.42), (0.39, -0.1)])


def s100(p):
    s, inside = p.s, dict(views=(F_,))
    for i, (x, dx) in enumerate(((-0.25, 0.003), (0.0, -0.003), (0.25, 0.002))):
        body(p, f"runner-{i}", "pallet", "wood", 1, (x, 0.0, 0.0, 0.05, 0.398, 7), (x + dx, 0.05, 0.0, 0.052, 0.4, 7), (x, 0.102, 0.0, 0.05, 0.398, 7), views=EF if i == 2 else (E_,))
    block(p, "deck", "pallet", "wood", (1.6, 1.6, 1), (-0.3, 0.3), (0.098, 0.144), (-0.4, 0.4), (0.003, -0.003), 9)
    touch(p, "runner-shade", "pallet", "wood2", 1.8, (0.303, 0.006, 0.2, 0.006, 0.19, 2.5), (0.303, 0.035, 0.25, 0.006, 0.14, 2.5), (0.303, 0.07, 0.31, 0.006, 0.08, 2.5), (0.303, 0.096, 0.36, 0.006, 0.03, 2.5), views=(F_,))
    touch(p, "runner-shade-side", "pallet", "wood2", 1.8, (0.265, 0.006, 0.403, 0.034, 0.006, 2.5), (0.272, 0.04, 0.403, 0.027, 0.006, 2.5), (0.284, 0.08, 0.403, 0.014, 0.006, 2.5), views=(E_,))
    line(p, "deck-shade", "pallet", "wood2", (1.9, 1.9, 1.4), (0.28, 0.148, 0.0, 0.006), (0.268, 0.148, -0.18, 0.022), (0.255, 0.148, -0.33, 0.034), (0.25, 0.148, -0.385, 0.014), views=(P_,), role="texture")
    line(p, "deck-grey", "pallet", "wood3", (1.9, 1.9, 1.3), (-0.262, 0.148, 0.32, 0.014), (-0.24, 0.148, 0.1, 0.034), (-0.25, 0.148, -0.2, 0.022), views=(P_,), role="texture")
    block(p, "chock-back", "pallet", "wood2", 2.4, (-0.192, -0.15), (0.144, 0.186), (-0.38, 0.38), (0.001, 0.004), 5, views=EP, role="texture")
    block(p, "chock-front", "pallet", "wood2", (2.4, 3.6, 2.4), (0.15, 0.192), (0.144, 0.186), (-0.38, 0.38), (-0.001, -0.004), 5, role="texture")
    block(p, "plinth", "cabinet", "plinth", 3, (-0.15, 0.15), (0.144, 0.244), (-0.4, 0.4), (0.003, -0.003), 8, views=EF)
    touch(p, "plinth-shade", "cabinet", "plinth2", 3.1, (0.154, 0.152, 0.06, 0.006, 0.33, 2.5), (0.154, 0.19, 0.11, 0.006, 0.28, 2.5), (0.154, 0.236, 0.2, 0.006, 0.19, 2.5), views=(F_,))
    touch(p, "plinth-shade-side", "cabinet", "plinth2", 3.1, (0.03, 0.152, 0.404, 0.114, 0.006, 2.5), (0.05, 0.195, 0.404, 0.094, 0.006, 2.5), (0.08, 0.236, 0.404, 0.064, 0.006, 2.5), views=(E_,))
    drop(p, "plinth-chip", "cabinet", "chip", 3.3, (0.155, 0.166, -0.34), (0.006, 0.02, 0.03), views=(F_,))
    wall = [(-0.012, 0.244, 0.385, 0.136, 0.015, 8), (-0.009, 0.85, 0.386, 0.139, 0.015, 8), (-0.014, 1.5, 0.384, 0.134, 0.015, 8), (-0.0115, 2.044, 0.385, 0.1365, 0.015, 8)]
    body(p, "side-hinge", "cabinet", "steel", 4, *sway(wall), views=EF)
    body(p, "side-lock", "cabinet", "steel", 4, *sway([(x, y, -z, a, b, e) for x, y, z, a, b, e in wall]), views=(F_,))
    body(p, "rear", "cabinet", "steel", 3.9, (-0.135, 0.244, 0.0, 0.013, 0.4, 8), (-0.135, 2.044, 0.0, 0.013, 0.4, 8), views=(F_,), role="texture")
    roof = [(-0.0115, 2.016, 0.0, 0.1365, 0.4, 9), (-0.011, 2.03, 0.003, 0.137, 0.401, 9), (-0.0115, 2.044, 0.0, 0.1365, 0.4, 9)]
    under(p, "roof-paper", "cabinet", (P_,), 3.95, *roof)
    body(p, "roof", "cabinet", "steel", 4, *roof, views=FP)
    block(p, "floor", "cabinet", "steel", 4, (-0.148, 0.125), (0.244, 0.272), (-0.4, 0.4), (0.0, 0.003), 9, role="texture", **inside)
    touch(p, "side-shade", "cabinet", "shade", 4.2, (0.03, 0.262, 0.403, 0.088, 0.006, 2.5), (0.05, 0.55, 0.403, 0.068, 0.006, 2.5), (0.04, 0.9, 0.403, 0.078, 0.006, 2.5), (0.072, 1.3, 0.403, 0.046, 0.006, 2.5), (0.09, 1.7, 0.403, 0.028, 0.006, 2.5), (0.108, 1.98, 0.403, 0.008, 0.006, 2.5), views=(E_,))
    touch(p, "side-dark", "cabinet", "steel2", 4.3, (0.082, 0.258, 0.407, 0.036, 0.006, 2.5), (0.088, 0.4, 0.407, 0.03, 0.006, 2.5), (0.1, 0.62, 0.407, 0.017, 0.006, 2.5), (0.11, 0.86, 0.407, 0.006, 0.005, 2.5), views=(E_,))
    line(p, "side-scuff", "cabinet", "scuff", 4.4, (-0.09, 0.56, 0.406, 0.005), (-0.03, 0.592, 0.406, 0.011), (0.03, 0.616, 0.406, 0.005), views=(E_,), role="texture")
    pen(p, "side-fold-front", "cabinet", "g", 4.5, (0.106, 0.3, 0.404), (0.11, 1.1, 0.404), (0.107, 1.7, 0.404), views=(E_,), r=.004)
    line(p, "roof-shade", "cabinet", "shade", 4.2, (0.098, 2.048, 0.1, 0.008), (0.085, 2.048, -0.1, 0.026), (0.07, 2.048, -0.28, 0.042), (0.068, 2.048, -0.37, 0.022), views=(P_,), role="texture")
    line(p, "glands", "cabinet", "gland", 5, (-0.07, 2.061, -0.218, 0.017), (-0.07, 2.062, 0.0, 0.018), (-0.07, 2.061, 0.218, 0.017), role="texture")
    for k, (zc, lx) in enumerate(((-0.2, 0.004), (-0.1, -0.004), (0.0, 0.003), (0.1, -0.003), (0.2, 0.004))):
        line(p, f"cable-stub-{k}", "cabinet", "cable", 5.1, (-0.07, 2.07, zc, 0.013), (-0.07 + lx, 2.104, zc, 0.013), views=ALL if k == 2 else FP, role="texture")
    for k, (x, zc) in enumerate(((0.085, 0.36), (0.085, -0.36), (-0.085, 0.36), (-0.085, -0.36))):
        drop(p, f"eyebolt-{k}", "cabinet", "zinc2", 5, (x, 2.064, zc), (0.02, 0.02, 0.015), views=ALL if k in (0, 2) else FP)
    block(p, "mounting-plate", "cabinet", "zinc", 4.1, (-0.122, -0.112), (0.294, 1.994), (-0.35, 0.35), (0.0, 0.004), 9, **inside)
    for name, zc in (("duct-right", -0.33), ("duct-left", 0.33)):
        body(p, name, "cabinet", "duct", 4.2, (-0.085, 0.344, zc, 0.027, 0.02, 5), (-0.085, 1.15, zc + 0.003, 0.027, 0.022, 5), (-0.085, 1.964, zc, 0.027, 0.02, 5), role="texture", **inside)
    for k, (y, bow) in enumerate(((0.364, 0.003), (0.904, -0.004), (1.424, 0.003), (1.944, -0.003))):
        line(p, f"duct-{k}", "cabinet", "duct", 4.3, (-0.085, y, -0.31, 0.022), (-0.085, y + bow, 0.0, 0.024), (-0.085, y, 0.31, 0.022), role="texture", **inside)
    line(p, "terminals-lower", "cabinet", "device2", 4.4, (-0.087, 0.494, -0.29, 0.024), (-0.087, 0.498, 0.0, 0.026), (-0.087, 0.493, 0.29, 0.024), role="texture", **inside)
    line(p, "terminals-upper", "cabinet", "device2", 4.4, (-0.087, 0.765, -0.29, 0.024), (-0.087, 0.76, 0.0, 0.026), (-0.087, 0.766, 0.29, 0.024), role="texture", **inside)
    block(p, "io-row", "cabinet", "device", 4.4, (-0.115, -0.04), (0.984, 1.084), (-0.29, 0.16), (0.0, 0.004), 6, **inside)
    block(p, "coupling-relays", "cabinet", "dark", 4.4, (-0.115, -0.05), (0.99, 1.078), (0.18, 0.29), (0.0, 0.003), 5, role="texture", **inside)
    block(p, "controllers", "cabinet", "device", 4.4, (-0.11, -0.045), (1.239, 1.349), (-0.29, 0.29), (0.0, -0.004), 6, **inside)
    touch(p, "controller-shade", "cabinet", "device2", 4.5, (-0.042, 1.245, 0.1, 0.006, 0.185, 2.5), (-0.042, 1.275, 0.16, 0.006, 0.125, 2.5), (-0.042, 1.31, 0.22, 0.006, 0.065, 2.5), (-0.042, 1.34, 0.268, 0.006, 0.016, 2.5), **inside)
    block(p, "transformer", "cabinet", "core2", 4.4, (-0.117, 0.003), (1.489, 1.619), (0.14, 0.29), (0.0, -0.004), 4, role="texture", **inside)
    line(p, "fuse-terminals", "cabinet", "device2", 4.4, (-0.08, 1.554, -0.28, 0.034), (-0.08, 1.56, -0.1, 0.037), (-0.08, 1.553, 0.11, 0.034), role="texture", **inside)
    block(p, "switch-row", "cabinet", "device", 4.4, (-0.11, -0.04), (1.769, 1.859), (-0.3, 0.024), (0.0, -0.004), 6, **inside)
    pen(p, "breaker-poles", "cabinet", "gd", 4.8, (-0.036, 1.776, -0.13), (-0.036, 1.852, -0.127), r=.004, **inside)
    block(p, "contactor-row", "cabinet", "dark", 4.4, (-0.11, -0.04), (1.772, 1.856), (0.05, 0.214), (0.0, 0.003), 5, role="texture", **inside)
    block(p, "document-pocket", "door-inside", "pocket", 5.5, (0.092, 0.122), (1.064, 1.394), (-0.15, 0.15), (0.0, 0.005), 5, views=(F_,), role="texture")
    door = sway([(0.136, 0.244, 0.002, 0.015, 0.398, 9), (0.136, 0.85, -0.003, 0.015, 0.401, 9), (0.136, 1.5, 0.003, 0.015, 0.398, 9), (0.136, 2.044, 0.0, 0.015, 0.399, 9)])
    under(p, "door-paper", "door", (F_,), 5.9, *door)
    body(p, "door", "door", "steel", 6, *door)
    touch(p, "door-shade", "door-face", "shade", 6.1, (0.155, 0.264, 0.08, 0.006, 0.31, 2.5), (0.155, 0.5, 0.15, 0.006, 0.24, 2.5), (0.155, 0.8, 0.17, 0.006, 0.22, 2.5), (0.155, 1.1, 0.25, 0.006, 0.14, 2.5), (0.155, 1.45, 0.3, 0.006, 0.09, 2.5), (0.155, 1.8, 0.35, 0.006, 0.04, 2.5), (0.155, 2.01, 0.378, 0.006, 0.01, 2.5), views=(F_,))
    touch(p, "door-dark", "door-face", "steel2", 6.2, (0.159, 0.27, 0.3, 0.006, 0.085, 2.5), (0.159, 0.38, 0.33, 0.006, 0.056, 2.5), (0.159, 0.56, 0.355, 0.006, 0.03, 2.5), (0.159, 0.8, 0.37, 0.006, 0.015, 2.5), (0.159, 1.0, 0.376, 0.005, 0.006, 2.5), views=(F_,))
    touch(p, "door-cool", "door-face", "cool", 6.15, (0.158, 1.25, 0.372, 0.005, 0.006, 2.5), (0.158, 1.5, 0.36, 0.006, 0.024, 2.5), (0.158, 1.8, 0.364, 0.006, 0.02, 2.5), (0.158, 2.0, 0.374, 0.005, 0.006, 2.5), views=(F_,))
    block(p, "touch-panel", "door-face", "dark", 6.4, (0.15, 0.164), (1.644, 1.784), (-0.1, 0.1), (0.0, 0.004), 5, views=(F_,), role="texture")
    block(p, "touch-screen", "door-face", "screen", 6.5, (0.164, 0.17), (1.67, 1.76), (-0.076, 0.07), (0.0, -0.003), 4, views=(F_,), role="texture")
    for k, (zc, ink) in enumerate(((-0.085, "red"), (-0.035, "amber"), (0.015, "green"))):
        drop(p, f"lamp-{k}", "door-face", ink, 6.5, (0.157, 1.544, zc), (0.007, 0.018, 0.018), views=(F_,))
    pen(p, "label-ghost-plant", "door-face", "g", 6.6, (0.153, 1.928, -0.05), (0.153, 1.928, 0.05), (0.153, 1.88, 0.048), (0.153, 1.879, -0.105), (0.153, 1.91, -0.106), views=(F_,), r=.004)
    block(p, "isolator-plate", "door-face", "amber", 6.4, (0.15, 0.164), (1.794, 1.864), (-0.3, -0.23), (0.0, 0.003), 4, views=(F_,), role="texture")
    drop(p, "isolator-knob", "door-face", "red", 6.6, (0.178, 1.829, -0.265), (0.017, 0.024, 0.024))
    block(p, "swing-handle", "door-face", "dark", 6.5, (0.15, 0.18), (1.074, 1.224), (-0.376, -0.344), (0.0, 0.003), 4, role="texture")
    s.ground(E_, "ground", ROOT, [(-0.4, 0.0), (0.0, 0.016), (0.35, 0.0), (0.48, -0.04), (0.1, -0.08), (-0.33, -0.05)])
    s.ground(F_, "ground", ROOT, [(-0.5, 0.0), (0.0, 0.016), (0.45, 0.0), (0.6, -0.04), (0.15, -0.08), (-0.42, -0.05)])
    s.ground(P_, "ground", ROOT, [(0.306, 0.22), (0.312, -0.1), (0.307, -0.406), (0.1, -0.412), (-0.1, -0.408), (0.05, -0.48), (0.33, -0.485), (0.4, -0.42), (0.41, -0.1)])


def s200(p):
    s, inside = p.s, dict(views=(F_,))
    for i, (x, dx) in enumerate(((-0.25, -0.002), (0.0, 0.003), (0.25, -0.002))):
        body(p, f"runner-{i}", "pallet", "wood2", 1, (x, 0.0, 0.0, 0.05, 0.396, 6), (x + dx, 0.05, 0.0, 0.052, 0.4, 6), (x, 0.102, 0.0, 0.05, 0.397, 6), views=EF if i == 2 else (E_,), role="texture")
    block(p, "deck", "pallet", "wood", (2, 2, 1), (-0.3, 0.3), (0.098, 0.144), (-0.4, 0.4), (-0.003, 0.003), 8)
    line(p, "deck-shade", "pallet", "wood2", (2.2, 2.2, 1.2), (0.275, 0.15, -0.05, 0.012), (0.262, 0.15, -0.24, 0.032), (0.25, 0.15, -0.37, 0.02), views=(P_,), role="texture")
    block(p, "plinth", "cabinet", "plinth2", 3, (-0.15, 0.15), (0.144, 0.246), (-0.4, 0.4), (0.003, 0.0), 8, views=EF, role="texture")
    shell = sway([(-0.03, 0.244, 0.002, 0.118, 0.397, 8), (-0.026, 0.7, -0.003, 0.121, 0.401, 8), (-0.03, 1.2, 0.003, 0.118, 0.397, 8), (-0.027, 1.65, -0.002, 0.121, 0.4, 8), (-0.029, 2.044, 0.0, 0.119, 0.398, 8)])
    under(p, "shell-paper", "cabinet", (P_,), 3.9, *shell)
    body(p, "shell", "cabinet", "steel", 4, *shell, views=EP)
    body(p, "shell", "cabinet", "steel", 4, (-0.03, 0.25, 0.0, 0.118, 0.396, 8), (-0.03, 2.04, 0.0, 0.118, 0.396, 8), views=(F_,), solid=False, role="texture")
    block(p, "mounting-plate", "cabinet", "zinc", 4.2, (0.084, 0.093), (0.294, 1.994), (-0.35, 0.35), (0.0, 0.004), 8, role="texture", **inside)
    block(p, "terminal-band", "cabinet", "device2", 4.3, (0.09, 0.094), (0.6, 0.662), (-0.29, 0.29), (0.0, 0.004), 4, role="texture", **inside)
    block(p, "io-band", "cabinet", "paper", 4.3, (0.09, 0.094), (0.984, 1.084), (-0.29, 0.29), (0.0, -0.004), 4, role="texture", **inside)
    block(p, "controller-band", "cabinet", "paper", 4.3, (0.09, 0.094), (1.239, 1.349), (-0.29, 0.29), (0.0, 0.004), 4, role="texture", **inside)
    drop(p, "power-block", "cabinet", "core2", 4.3, (0.092, 1.554, 0.175), (0.003, 0.065, 0.115), **inside)
    block(p, "switchgear-band", "cabinet", "dark", 4.3, (0.09, 0.094), (1.764, 1.864), (-0.3, 0.214), (0.0, -0.004), 4, role="texture", **inside)
    door = sway([(0.123, 0.244, 0.002, 0.027, 0.397, 8), (0.122, 0.7, -0.003, 0.028, 0.401, 8), (0.123, 1.2, 0.003, 0.027, 0.397, 8), (0.122, 1.65, -0.002, 0.028, 0.4, 8), (0.123, 2.044, 0.0, 0.027, 0.398, 8)])
    under(p, "door-paper", "door", (F_,), 5.9, *door)
    body(p, "door", "door", "steel", 6, *door)
    touch(p, "door-shade", "door-face", "shade", 6.1, (0.156, 0.27, 0.14, 0.008, 0.245, 2.5), (0.156, 0.6, 0.2, 0.008, 0.185, 2.5), (0.156, 0.95, 0.19, 0.008, 0.195, 2.5), (0.156, 1.35, 0.29, 0.008, 0.095, 2.5), (0.156, 1.75, 0.35, 0.008, 0.035, 2.5), (0.156, 1.98, 0.375, 0.007, 0.008, 2.5), views=(F_,))
    touch(p, "door-dark", "door-face", "steel2", 6.2, (0.162, 0.28, 0.315, 0.01, 0.065, 2.5), (0.162, 0.42, 0.34, 0.01, 0.042, 2.5), (0.162, 0.62, 0.36, 0.01, 0.022, 2.5), (0.162, 0.82, 0.372, 0.008, 0.008, 2.5), views=(F_,))
    touch(p, "side-shade", "cabinet", "shade", 6.1, (0.04, 0.27, 0.404, 0.07, 0.008, 2.5), (0.03, 0.6, 0.404, 0.08, 0.008, 2.5), (0.06, 1.0, 0.404, 0.05, 0.008, 2.5), (0.072, 1.45, 0.404, 0.036, 0.008, 2.5), (0.095, 1.9, 0.404, 0.012, 0.007, 2.5), views=(E_,))
    touch(p, "side-dark", "cabinet", "steel2", 6.2, (0.066, 0.262, 0.41, 0.03, 0.008, 2.5), (0.072, 0.38, 0.41, 0.024, 0.008, 2.5), (0.084, 0.52, 0.41, 0.012, 0.007, 2.5), views=(E_,))
    line(p, "roof-shade", "cabinet", "shade", 4.4, (0.075, 2.05, 0.02, 0.012), (0.06, 2.05, -0.16, 0.03), (0.045, 2.05, -0.3, 0.044), (0.05, 2.05, -0.365, 0.024), views=(P_,), role="texture")
    drop(p, "panel", "door-face", "dark", 6.4, (0.156, 1.714, 0.0), (0.008, 0.075, 0.1), views=(F_,))
    drop(p, "isolator", "door-face", "red", 6.5, (0.168, 1.829, -0.265), (0.026, 0.034, 0.034))
    line(p, "glands", "cabinet", "gland", 5, (-0.07, 2.074, -0.23, 0.03), (-0.07, 2.075, 0.0, 0.03), (-0.07, 2.074, 0.23, 0.03), role="texture")
    line(p, "side-scuff", "cabinet", "scuff", 6.3, (-0.09, 0.565, 0.406, 0.008), (-0.03, 0.596, 0.406, 0.02), (0.02, 0.618, 0.406, 0.008), views=(E_,), role="texture")
    s.ground(E_, "ground", ROOT, [(-0.4, 0.0), (0.0, 0.02), (0.36, 0.0), (0.5, -0.05), (0.1, -0.1), (-0.34, -0.06)])
    s.ground(F_, "ground", ROOT, [(-0.5, 0.0), (0.0, 0.02), (0.46, 0.0), (0.62, -0.05), (0.15, -0.1), (-0.42, -0.06)])
    s.ground(P_, "ground", ROOT, [(0.31, 0.2), (0.32, -0.1), (0.31, -0.41), (0.1, -0.42), (-0.1, -0.415), (0.05, -0.5), (0.34, -0.5), (0.42, -0.42), (0.43, -0.1)])


def s500(p):
    s = p.s
    body(p, "pallet", "pallet", "wood2", 1, (0.0, 0.0, 0.0, 0.296, 0.396, 6), (0.004, 0.07, 0.0, 0.3, 0.4, 6), (0.0, 0.144, 0.0, 0.298, 0.398, 6), role="texture")
    block(p, "plinth", "cabinet", "plinth2", 3, (-0.15, 0.15), (0.144, 0.264), (-0.4, 0.4), (0.004, 0.0), 7, views=EF, role="texture")
    blk = sway([(-0.026, 0.264, 0.003, 0.122, 0.396, 7), (-0.022, 0.85, -0.004, 0.126, 0.401, 7), (-0.027, 1.5, 0.003, 0.121, 0.396, 7), (-0.024, 2.044, 0.0, 0.124, 0.399, 7)], 2)
    under(p, "block-paper", "cabinet", (P_,), 3.9, *blk)
    body(p, "block", "cabinet", "steel", 4, *blk, views=EP)
    body(p, "block", "cabinet", "steel", 4, (-0.025, 0.27, 0.0, 0.12, 0.395, 7), (-0.025, 2.04, 0.0, 0.12, 0.395, 7), views=(F_,), solid=False, role="texture")
    door = sway([(0.125, 0.264, 0.003, 0.025, 0.396, 7), (0.124, 0.85, -0.004, 0.026, 0.401, 7), (0.125, 1.5, 0.003, 0.025, 0.396, 7), (0.124, 2.044, 0.0, 0.026, 0.399, 7)], 2)
    under(p, "door-paper", "door", (F_,), 5.9, *door)
    body(p, "door", "door", "steel", 6, *door, views=(F_,))
    body(p, "door", "door", "steel", 6, *door, views=EP, solid=False, role="texture")
    touch(p, "door-shade", "door-face", "steel2", 6.2, (0.165, 0.3, 0.27, 0.016, 0.1, 2.5), (0.165, 0.5, 0.25, 0.016, 0.125, 2.5), (0.165, 0.8, 0.31, 0.016, 0.07, 2.5), (0.165, 1.15, 0.355, 0.014, 0.025, 2.5), views=(F_,))
    touch(p, "side-shade", "cabinet", "steel2", 6.2, (0.06, 0.3, 0.412, 0.06, 0.014, 2.5), (0.05, 0.55, 0.412, 0.075, 0.014, 2.5), (0.085, 0.9, 0.412, 0.04, 0.014, 2.5), (0.105, 1.3, 0.412, 0.015, 0.012, 2.5), views=(E_,))
    line(p, "roof-shade", "cabinet", "steel2", 4.4, (0.07, 2.02, -0.08, 0.02), (0.05, 2.02, -0.24, 0.05), (0.04, 2.02, -0.33, 0.035), views=(P_,), role="texture")
    drop(p, "panel", "door-face", "dark", 6.4, (0.157, 1.704, 0.0), (0.014, 0.085, 0.105), views=(F_,))
    line(p, "glands", "cabinet", "gland", 5, (-0.07, 2.066, -0.23, 0.038), (-0.07, 2.066, 0.0, 0.038), (-0.07, 2.066, 0.23, 0.038), role="texture")
    s.ground(E_, "ground", ROOT, [(-0.45, 0.0), (0.0, 0.03), (0.42, 0.0), (0.56, -0.12), (0.05, -0.2), (-0.4, -0.13)])
    s.ground(F_, "ground", ROOT, [(-0.55, 0.0), (0.0, 0.03), (0.5, 0.0), (0.68, -0.12), (0.1, -0.2), (-0.5, -0.13)])
    s.ground(P_, "ground", ROOT, [(0.32, 0.1), (0.33, -0.2), (0.31, -0.42), (0.0, -0.43), (0.1, -0.6), (0.4, -0.6), (0.52, -0.45), (0.53, -0.1)])


SHEETS = [
    (50, s50,
     [("The tall shallow cabinet on its half pallet, painted wet: the sheet steel stays bare paper in the light, a pale neutral wash runs up the shadow half of door and side with a narrow dark touch at the foot and a blue glaze at the hinge edge; the dark panel with its pale blue screen, three lamps in red, ochre and green and the red isolator on its yellow plate sit on the door, five glands with sepia cable stubs and four eyes on the roof.",
       "Der hohe, flache Schrank auf seiner Halbpalette, nass gemalt: das Stahlblech bleibt im Licht blankes Papier, eine helle neutrale Lavierung steigt über die Schattenhälfte von Tür und Seite mit einem schmalen dunklen Tupfer am Fuss und einer blauen Lasur an der Bandkante; das dunkle Panel mit hellblauem Bildschirm, drei Leuchtmelder in Rot, Ocker und Grün und der rote Hauptschalter auf gelber Platte sitzen auf der Tür, fünf Verschraubungen mit Kabelstummeln in Sepia und vier Ösen auf dem Dach."),
      ("Envelope 0.60 x 0.80 x 2.104 m. Shell walls are painted 15 mm thick instead of 1.5 mm, cable stubs 16 mm instead of 14 mm, rivet holes 16 mm instead of 8 mm.",
       "Hülle 0,60 x 0,80 x 2,104 m. Die Schrankwände sind 15 mm dick gemalt statt 1,5 mm, die Kabelstummel 16 mm statt 14 mm, die Nietlöcher 16 mm statt 8 mm."),
      ("The five deck boards are one wash with two grain strokes; the ten I/O modules one pale block with four ticks; main switch, residual current device and breakers one pale row with a toggle line; the three small label ghosts are one pencil bracket under the lamps.",
       "Die fünf Deckbretter sind eine Lavierung mit zwei Maserstrichen; die zehn E/A-Module ein heller Block mit vier Strichen; Hauptschalter, FI und Automaten eine helle Reihe mit einer Kipphebellinie; die drei kleinen Schilderschatten sind eine Bleistiftklammer unter den Leuchtmeldern."),
      ("DIN rails, plate rails, hinges, wiring, the lettering of every device.", "Hutschienen, Plattenschienen, Scharniere, Verdrahtung, die Beschriftung aller Geräte.")],
     [("A hollow cabinet of five paper-white walls with the mounting plate, ducts and devices inside, the door on its hinge bone with every fitting on the face bone, the pallet of boards and nine blocks; pale, dark and blue touches are thin lenses of their own on the shadow sides.",
       "Ein hohler Schrank aus fünf papierweissen Wänden mit Montageplatte, Kanälen und Geräten darin, die Tür an ihrem Bandknochen mit allen Anbauten am Aussenknochen, die Palette aus Brettern und neun Klötzen; helle, dunkle und blaue Tupfer sind eigene dünne Linsen auf den Schattenseiten."),
      ("As the 1:50 drawing; touches stand 4 to 10 mm proud, pencil lines are graphite strokes of 5 mm.", "Wie die Zeichnung 1:50; die Tupfer stehen 4 bis 10 mm vor, Bleistiftlinien sind Graphitstriche von 5 mm."),
      ("Each device is one pillow; the screen is a pale blue plate with one slim deep stroke.", "Jedes Gerät ist ein Kissen; der Bildschirm ist eine hellblaue Platte mit einem schmalen tiefen Strich."),
      ("The ground wash (paint on the paper).", "Die Bodenlavierung (Farbe auf dem Papier).")]),
    (100, s100,
     [("Half the size, a bigger brush: paper-white cabinet with one pale wash over the shadow half and a short dark touch at the foot, the panel a dark blot round a blue one, three lamp dots, the isolator, the handle, the ghost of the plant label as one pencil bracket, the glands one dark line with five stubs.",
       "Halb so gross, ein grösserer Pinsel: papierweisser Schrank mit einer hellen Lavierung über der Schattenhälfte und einem kurzen dunklen Tupfer am Fuss, das Panel ein dunkler Fleck um einen blauen, drei Leuchtpunkte, der Hauptschalter, der Griff, der Schatten des Anlagenschilds als eine Bleistiftklammer, die Verschraubungen eine dunkle Linie mit fünf Stummeln."),
      ("Envelope 0.60 x 0.80 x 2.104 m. Walls and door are painted 30 mm thick, cable stubs 26 mm, lamps 36 mm, the handle 32 mm wide.",
       "Hülle 0,60 x 0,80 x 2,104 m. Wände und Tür sind 30 mm dick gemalt, Kabelstummel 26 mm, Leuchtmelder 36 mm, der Griff 32 mm breit."),
      ("Bottom boards and blocks are three runners, cross and deck boards one deck; four of seven ducts; the three controllers one pale band; contactors and fuse holders one dark block.",
       "Bodenbretter und Klötze sind drei Kufen, Quer- und Deckbretter ein Deck; vier von sieben Kanälen; die drei Regler ein helles Band; Schütze und Sicherungshalter ein dunkler Block."),
      ("Small label ghosts, rivet holes, second scuff, rust at the chip, nails, power supply unit, grain, rear fold.", "Kleine Schilderschatten, Nietlöcher, zweite Schramme, Rost am Abplatzer, Nägel, Netzteil, Maserung, hintere Kantung.")],
     [("The hollow cabinet with plate, ducts and device bands, door and fittings on their bones, pallet of deck and three runners; the touches are lenses of their own.",
       "Der hohle Schrank mit Platte, Kanälen und Gerätebändern, Tür und Anbauten an ihren Knochen, Palette aus Deck und drei Kufen; die Tupfer sind eigene Linsen."),
      ("As the 1:100 drawing; touches stand 6 to 12 mm proud, graphite strokes are 8 mm.", "Wie die Zeichnung 1:100; die Tupfer stehen 6 bis 12 mm vor, Graphitstriche sind 8 mm."),
      ("The gland row is one rod, each stub a short peg.", "Die Verschraubungsreihe ist ein Stab, jeder Stummel ein kurzer Zapfen."),
      ("The ground wash (paint on the paper).", "Die Bodenlavierung (Farbe auf dem Papier).")]),
    (200, s200,
     [("One wash per mass: the cabinet a paper-white slab in pencil with a pale wash climbing its shadow side and one dark touch at the foot, a dark plinth band, an ochre pallet, the panel one dark blot, the isolator one red dot, the glands one dark stroke, one sienna scuff on the side.",
       "Eine Lavierung je Masse: der Schrank eine papierweisse Scheibe im Bleistift mit einer hellen Lavierung an der Schattenseite und einem dunklen Tupfer am Fuss, ein dunkles Sockelband, eine ockerfarbene Palette, das Panel ein dunkler Fleck, der Hauptschalter ein roter Punkt, die Verschraubungen ein dunkler Strich, eine Schramme in Siena an der Seite."),
      ("Envelope 0.60 x 0.80 x 2.104 m. The door is painted 55 mm thick, the gland row 60 mm (0.3 mm on paper), the isolator 70 mm.",
       "Hülle 0,60 x 0,80 x 2,104 m. Die Tür ist 55 mm dick gemalt, die Verschraubungsreihe 60 mm (0,3 mm auf dem Papier), der Hauptschalter 70 mm."),
      ("The interior is a pale blue plate with five bands behind the door; both terminal strips are one band; the pallet is a deck on three runners.",
       "Das Innere ist eine hellblaue Platte mit fünf Bändern hinter der Tür; beide Klemmenleisten sind ein Band; die Palette ist ein Deck auf drei Kufen."),
      ("Chocks, lamps, handle, label ghosts, cable stubs, eyes, ducts, every pencil detail.", "Keile, Leuchtmelder, Griff, Schilderschatten, Kabelstummel, Ösen, Kanäle, jedes Bleistiftdetail.")],
     [("A solid cabinet block with the plate and bands on its front, the door slab on its bone, plinth, deck and runners; pale and dark touches are lenses of their own.",
       "Ein massiver Schrankblock mit Platte und Bändern an der Front, die Türscheibe an ihrem Knochen, Sockel, Deck und Kufen; helle und dunkle Tupfer sind eigene Linsen."),
      ("As the 1:200 drawing; touches stand 8 to 20 mm proud.", "Wie die Zeichnung 1:200; die Tupfer stehen 8 bis 20 mm vor."),
      ("The cabinet is solid behind the plate.", "Der Schrank ist hinter der Platte massiv."),
      ("The ground wash (paint on the paper).", "Die Bodenlavierung (Farbe auf dem Papier).")]),
    (500, s500,
     [("The sign of the object, four millimetres high: a paper-white slab in pencil with one dark drop low on the shadow side and the dark blot of the panel, on a dark plinth band and an ochre pallet, a dark dash of glands on top.",
       "Das Zeichen des Gegenstands, vier Millimeter hoch: eine papierweisse Scheibe im Bleistift mit einem dunklen Tropfen unten auf der Schattenseite und dem dunklen Fleck des Panels, auf dunklem Sockelband und ockerfarbener Palette, oben ein dunkler Strich der Verschraubungen."),
      ("Envelope 0.60 x 0.80 x 2.104 m. Plinth 120 mm high, door 50 mm thick, gland row 76 mm wide, as the realistic drawing of this scale.",
       "Hülle 0,60 x 0,80 x 2,104 m. Sockel 120 mm hoch, Tür 50 mm dick, Verschraubungsreihe 76 mm breit, wie die realistische Zeichnung dieses Massstabs."),
      ("Pallet one block; cabinet one block; panel and screen one blot.", "Palette ein Block; Schrank ein Block; Panel und Bildschirm ein Fleck."),
      ("Interior, isolator, handle, chocks, every trace of use, every pencil line but the contour of the slab.", "Inneres, Hauptschalter, Griff, Keile, jede Gebrauchsspur, jede Bleistiftlinie ausser der Kontur der Scheibe.")],
     [("Nine bodies: pallet, plinth, cabinet block, door slab on its bone, panel, gland rod and three dark touches of their own.",
       "Neun Körper: Palette, Sockel, Schrankblock, Türscheibe an ihrem Knochen, Panel, Verschraubungsstab und drei eigene dunkle Tupfer."),
      ("As the 1:500 drawing; the touches stand 25 to 50 mm proud.", "Wie die Zeichnung 1:500; die Tupfer stehen 25 bis 50 mm vor."),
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
