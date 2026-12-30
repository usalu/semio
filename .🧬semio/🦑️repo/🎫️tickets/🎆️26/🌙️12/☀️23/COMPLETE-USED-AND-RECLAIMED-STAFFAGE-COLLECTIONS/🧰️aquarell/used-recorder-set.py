"""🪈 Used recorder consort on its peg rack in aquarell at 1:50, 1:100, 1:200 and 1:500: yellowed pear in pale ochre with a full ochre touch, chestnut-stained maple in sienna, the beaks worn dark, tarnished brass for keys and crook, paper inventory stickers, on an oiled beech board. Every number is placed by hand."""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import math
import board
from board import E_, F_, P_, K, ALL, text, soft
from garden import Garden, orient

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🪑️objects/used-recorder-set", "floor"
EF, EP, FP = (E_, F_), (E_, P_), (F_, P_)
INK = {"pear": ("pear-lacquer", "yellow-ochre-pale", .9), "pear2": ("pear-lacquer", "yellow-ochre", .7), "pearworn": ("pear-worn", "yellow-ochre", .65), "pearworn2": ("pear-worn", "burnt-sienna", .65),
       "maple": ("maple-stained", "burnt-sienna-pale", .85), "maple2": ("maple-stained", "burnt-sienna", .65), "maple3": ("maple-stained", "sepia", .5), "mapleworn": ("maple-worn", "burnt-sienna", .6), "mapleworn2": ("maple-worn", "sepia", .5),
       "window": ("pear-lacquer", "sepia", .5), "windowm": ("maple-stained", "sepia", .5),
       "brass": ("brass-tarnished", "yellow-ochre", .7), "brass2": ("brass-tarnished", "burnt-sienna", .65), "verdigris": ("brass-tarnished", "sap-green", .7),
       "beech": ("beech-oiled", "burnt-sienna-pale", .9), "beech2": ("beech-oiled", "burnt-sienna", .65), "scuff": ("beech-oiled", "paper", .95), "paper": ("beech-oiled", "paper", .95),
       "label": ("paper-label", "paper", .95), "g": ("pear-lacquer", "graphite", .35), "gm": ("maple-stained", "graphite", .35), "gb": ("beech-oiled", "graphite", .35), "gl": ("paper-label", "graphite", .35)}
NOTES = text("Used recorder consort on its peg rack, painted wet: the yellowed pear of soprano and alto is a pale ochre wash with a full ochre touch down the shadow side, the chestnut-stained maple of tenor and bass pale sienna with a full sienna touch and a sepia core at the bell, the beaks worn to darker wood, keys and crook in tarnished ochre with a green dot of verdigris, the inventory stickers bare paper, the oiled beech board pale sienna with a scuffed paper edge.",
             "Gebrauchtes Blockflötenquartett auf seinem Zapfenbrett, nass gemalt: die vergilbte Birne von Sopran und Alt ist eine helle Ockerlavierung mit einem vollen Ockertupfer auf der Schattenseite, der kastanienbraun gebeizte Ahorn von Tenor und Bass helle Siena mit vollem Sienatupfer und einem Sepiakern am Becher, die Schnäbel zu dunklerem Holz abgegriffen, Klappen und S-Bogen in angelaufenem Ocker mit einem grünen Punkt Grünspan, die Inventaraufkleber blankes Papier, das geölte Buchenbrett helle Siena mit einer abgestossenen Papierkante.")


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


def turned(p, id, bone, ink, z, x, profile, under_views=(), steps=2, **more):
    """🏺 A turned body standing at x: hand-chosen (height, radius[, lean x, lean z, squash z]) from the foot up, the edge swayed by the spline."""
    rings = sway([(x + (q[2] if len(q) > 2 else 0.0), q[0], q[3] if len(q) > 3 else 0.0, q[1], q[1] * (q[4] if len(q) > 4 else 1.0)) for q in profile], steps)
    if under_views: under(p, id + "-paper", bone, under_views, z if not isinstance(z, tuple) else tuple(v - 0.05 for v in z), *rings)
    body(p, id, bone, ink, z, *rings, **more)


def flank(p, id, bone, ink, z, x, spans, **more):
    """🌗 The second touch down the shadow side of a turned body: hand-chosen (height, radius of the body there, width 0..1) per span, proud toward +x and the window side."""
    touch(p, id, bone, ink, z, *[(x + r * (1.06 - 0.5 * k), y, -0.35 * r, max(0.5 * r * k, 0.0015), max(0.82 * r * k ** 0.5, 0.0015), 2.5) for y, r, k in spans], **more)


def s50(p):
    s = p.s
    block(p, "board", "rack", "beech", 1, (-0.31, 0.31), (0.0, 0.027), (-0.1, 0.1), (0.002, -0.002), 9)
    touch(p, "board-shade", "rack", "beech2", 1.2, (0.19, 0.002, -0.102, 0.11, 0.003, 2.5), (0.22, 0.01, -0.102, 0.08, 0.003, 2.5), (0.26, 0.018, -0.102, 0.04, 0.003, 2.5), (0.295, 0.025, -0.102, 0.008, 0.003, 2.5), views=(E_,))
    line(p, "board-shade-top", "rack", "beech2", 1.2, (0.296, 0.028, 0.04, 0.003), (0.29, 0.028, -0.02, 0.009), (0.282, 0.028, -0.07, 0.014), (0.262, 0.028, -0.09, 0.006), views=(P_,), role="texture")
    line(p, "rack-scuff", "rack", "scuff", 1.3, (-0.18, 0.02, -0.102, 0.003), (-0.08, 0.022, -0.102, 0.005), (0.04, 0.02, -0.102, 0.003), views=EP, role="texture")
    block(p, "rack-sticker", "rack", "label", 1.4, (-0.3, -0.25), (0.004, 0.023), (-0.104, -0.1), (0.001, 0.0), 6, views=(E_,))
    pen(p, "board-grain", "rack", "gb", 1.5, (-0.15, 0.029, 0.07), (0.0, 0.029, 0.062), (0.14, 0.029, 0.072), views=(P_,), r=.002)
    for name, x, h, r in (("soprano", -0.225, 0.06, 0.0075), ("alto", -0.075, 0.08, 0.0075), ("tenor", 0.075, 0.11, 0.008), ("bass", 0.225, 0.15, 0.01)):
        line(p, f"peg-{name}", f"peg-{name}", "beech2", 2, (x, 0.027, 0.0, r), (x + 0.001, 0.027 + h / 2, 0.0, r), (x, 0.027 + h, 0.0, r), role="texture")

    turned(p, "soprano-foot", "soprano", "pear", 3, -0.225, [(0.032, 0.0175), (0.045, 0.0155), (0.06, 0.012), (0.071, 0.016), (0.087, 0.016), (0.099, 0.012), (0.17, 0.0125, 0.001), (0.237, 0.013)], ALL)
    turned(p, "soprano-head", "soprano", "pear", 3.1, -0.225, [(0.237, 0.017), (0.251, 0.017, 0.0005), (0.26, 0.0145), (0.322, 0.0145)])
    turned(p, "soprano-beak", "soprano", "pearworn", 3.2, -0.225, [(0.322, 0.0145), (0.34, 0.0125, 0.0, -0.003, 0.9), (0.357, 0.011, 0.0, -0.0087, 0.5)], role="texture")
    flank(p, "soprano-shade", "soprano", "pear2", 3.3, -0.225, [(0.036, 0.017, 0.5), (0.06, 0.012, 0.9), (0.08, 0.016, 0.7), (0.11, 0.012, 1.0), (0.16, 0.0125, 0.6), (0.2, 0.0128, 0.2)], views=(E_,))
    drop(p, "soprano-window", "soprano", "window", 3.5, (-0.225, 0.306, -0.0145), (0.005, 0.008, 0.003), views=(E_,))
    pen(p, "soprano-holes", "soprano", "g", 3.6, (-0.225, 0.11, -0.0135), (-0.2245, 0.16, -0.0135), (-0.225, 0.215, -0.0138), views=(E_,), r=.002)
    drop(p, "soprano-sticker", "soprano", "label", 3.4, (-0.225, 0.278, -0.0155), (0.009, 0.013, 0.002), views=(E_,))

    turned(p, "alto-foot", "alto", "pear", 4, -0.075, [(0.032, 0.024), (0.05, 0.0215), (0.072, 0.016), (0.088, 0.0215), (0.112, 0.0215), (0.124, 0.0155), (0.23, 0.0165, -0.001), (0.332, 0.017)], ALL)
    turned(p, "alto-head", "alto", "pear", 4.1, -0.075, [(0.332, 0.0235), (0.352, 0.0235, -0.0005), (0.366, 0.0195), (0.46, 0.0195)])
    turned(p, "alto-beak", "alto", "pearworn", 4.2, -0.075, [(0.46, 0.0195), (0.4835, 0.017, 0.0, -0.004, 0.9), (0.507, 0.015, 0.0, -0.0118, 0.5)], role="texture")
    flank(p, "alto-shade", "alto", "pear2", 4.3, -0.075, [(0.13, 0.0158, 0.15), (0.18, 0.0162, 0.7), (0.25, 0.0166, 1.0), (0.31, 0.017, 0.8), (0.34, 0.0235, 0.9), (0.37, 0.0195, 0.5), (0.43, 0.0195, 0.15)], views=(E_,))
    flank(p, "alto-shade-foot", "alto", "pear2", 4.3, -0.075, [(0.036, 0.0235, 0.4), (0.06, 0.019, 0.9), (0.085, 0.021, 0.5), (0.108, 0.0215, 0.15)], views=(E_,))
    drop(p, "alto-beak-core", "alto", "pearworn2", 4.4, (-0.068, 0.488, -0.012), (0.007, 0.014, 0.006), views=(E_,))
    drop(p, "alto-window", "alto", "window", 4.5, (-0.075, 0.44, -0.0195), (0.007, 0.01, 0.003), views=(E_,))
    pen(p, "alto-holes", "alto", "g", 4.6, (-0.075, 0.15, -0.017), (-0.0745, 0.2, -0.017), (-0.075, 0.25, -0.0172), views=(E_,), r=.002)
    pen(p, "alto-holes-upper", "alto", "g", 4.6, (-0.075, 0.272, -0.0174), (-0.0755, 0.3, -0.0176), views=(E_,), r=.002)
    drop(p, "alto-sticker", "alto", "label", 4.4, (-0.076, 0.398, -0.0205), (0.012, 0.016, 0.002), views=(E_,))

    turned(p, "tenor-foot", "tenor", "maple", 5, 0.075, [(0.032, 0.03), (0.055, 0.027), (0.0895, 0.02), (0.1125, 0.027), (0.147, 0.027), (0.159, 0.0195), (0.3, 0.0205, 0.001), (0.447, 0.0215)], ALL)
    turned(p, "tenor-head", "tenor", "maple", 5.1, 0.075, [(0.447, 0.029), (0.474, 0.029, 0.0005), (0.491, 0.024), (0.617, 0.024)])
    turned(p, "tenor-beak", "tenor", "mapleworn", 5.2, 0.075, [(0.617, 0.024), (0.647, 0.021, 0.0, -0.0048, 0.9), (0.677, 0.0183, 0.0, -0.0146, 0.5)], role="texture")
    flank(p, "tenor-shade", "tenor", "maple2", 5.3, 0.075, [(0.036, 0.03, 0.6), (0.07, 0.024, 1.0), (0.11, 0.027, 0.6), (0.16, 0.0195, 0.9), (0.25, 0.0203, 0.5), (0.33, 0.0208, 0.8), (0.41, 0.0213, 0.4), (0.455, 0.029, 0.7), (0.5, 0.024, 0.35), (0.58, 0.024, 0.1)], views=(E_,))
    drop(p, "tenor-core", "tenor", "maple3", 5.4, (0.094, 0.05, -0.012), (0.009, 0.014, 0.022), views=(E_,))
    drop(p, "tenor-window", "tenor", "windowm", 5.5, (0.075, 0.592, -0.024), (0.009, 0.012, 0.003), views=(E_,))
    pen(p, "tenor-holes", "tenor", "gm", 5.6, (0.075, 0.2, -0.0215), (0.0755, 0.27, -0.0218), (0.075, 0.34, -0.022), views=(E_,), r=.002)
    pen(p, "tenor-holes-upper", "tenor", "gm", 5.6, (0.075, 0.365, -0.0222), (0.0745, 0.41, -0.0225), views=(E_,), r=.002)
    drop(p, "tenor-sticker", "tenor", "label", 5.4, (0.074, 0.54, -0.0255), (0.014, 0.018, 0.002), views=(E_,))
    line(p, "tenor-key", "tenor-key", "brass", (5.7, 5.7, 5.7), (0.075, 0.078, -0.03, 0.007), (0.0745, 0.105, -0.031, 0.005), (0.075, 0.13, -0.03, 0.006), role="texture")
    drop(p, "tenor-key-cup", "tenor-key", "brass2", (5.8, 5.8, 5.8), (0.075, 0.082, -0.033), (0.009, 0.009, 0.004), views=(E_,))

    turned(p, "bass-foot", "bass", "maple", 6, 0.225, [(0.032, 0.04), (0.065, 0.0375), (0.127, 0.027), (0.165, 0.035), (0.222, 0.035), (0.234, 0.026), (0.43, 0.0275, -0.001), (0.632, 0.0285)], ALL)
    turned(p, "bass-head", "bass", "maple", 6.1, 0.225, [(0.632, 0.037), (0.672, 0.037, -0.0005), (0.697, 0.031), (0.882, 0.031)])
    turned(p, "bass-cap", "bass", "mapleworn", 6.2, 0.225, [(0.882, 0.036), (0.92, 0.0365), (0.95, 0.035), (0.962, 0.021)], role="texture")
    flank(p, "bass-shade", "bass", "maple2", 6.3, 0.225, [(0.24, 0.026, 0.2), (0.3, 0.0265, 0.8), (0.4, 0.0272, 1.0), (0.5, 0.0278, 0.6), (0.6, 0.0284, 0.9), (0.65, 0.037, 0.8), (0.7, 0.031, 0.5), (0.8, 0.031, 0.7), (0.87, 0.031, 0.2)], views=(E_,))
    flank(p, "bass-shade-bell", "bass", "maple2", 6.3, 0.225, [(0.036, 0.04, 0.5), (0.08, 0.035, 1.0), (0.13, 0.028, 0.8), (0.18, 0.035, 0.6), (0.218, 0.035, 0.2)], views=(E_,))
    drop(p, "bass-core", "bass", "maple3", 6.4, (0.252, 0.056, -0.014), (0.01, 0.02, 0.03), views=(E_,))
    drop(p, "bass-window", "bass", "windowm", 6.5, (0.225, 0.852, -0.031), (0.011, 0.014, 0.003), views=(E_,))
    for k, y in enumerate((0.29, 0.36, 0.44, 0.53)):
        drop(p, f"bass-hole-{k + 1}", "bass", "windowm", 6.5, (0.225 + 0.001 * (k % 2), y, -0.0275), (0.006, 0.006, 0.003), views=(E_,))
    drop(p, "bass-sticker", "bass", "label", 6.4, (0.224, 0.78, -0.0325), (0.017, 0.022, 0.002), views=(E_,))
    pen(p, "bass-sticker-number", "bass", "gl", 6.6, (0.214, 0.782, -0.035), (0.226, 0.777, -0.035), (0.235, 0.783, -0.035), views=(E_,), r=.002)
    line(p, "bass-key", "bass-key", "brass", (6.7, 6.7, 6.7), (0.225, 0.112, -0.038, 0.008), (0.2245, 0.15, -0.039, 0.006), (0.225, 0.195, -0.038, 0.007), role="texture")
    drop(p, "bass-key-cup", "bass-key", "brass2", (6.8, 6.8, 6.8), (0.225, 0.118, -0.042), (0.012, 0.012, 0.004), views=(E_,))
    drop(p, "bass-key-verdigris", "bass-key", "verdigris", (6.9, 6.9, 6.9), (0.229, 0.19, -0.044), (0.005, 0.006, 0.003), views=(E_,))
    line(p, "bass-bocal", "bass-bocal", "brass", (6.6, 6.6, 6.6), (0.225, 0.95, 0.0, 0.0075), (0.225, 0.984, 0.0, 0.0075), (0.225, 1.003, 0.01, 0.0075), (0.225, 1.0085, 0.03, 0.0075), (0.225, 1.007, 0.054, 0.0075), (0.225, 1.0, 0.074, 0.0075), (0.225, 0.986, 0.088, 0.0075), role="texture")
    drop(p, "bass-strap-eye", "bass", "brass2", (6.5, 6.5, 6.5), (0.225, 0.6, 0.031), (0.006, 0.008, 0.005), views=FP)
    s.ground(E_, "ground", ROOT, [(-0.38, 0.0), (0.0, 0.012), (0.35, 0.0), (0.46, -0.03), (0.1, -0.06), (-0.32, -0.04)])
    s.ground(F_, "ground", ROOT, [(-0.16, 0.0), (0.0, 0.012), (0.14, 0.0), (0.24, -0.03), (0.05, -0.06), (-0.12, -0.04)])
    s.ground(P_, "ground", ROOT, [(0.315, 0.06), (0.32, -0.04), (0.315, -0.105), (0.1, -0.11), (-0.1, -0.106), (0.04, -0.15), (0.32, -0.155), (0.38, -0.12), (0.385, -0.02)])


def s100(p):
    s = p.s
    block(p, "board", "rack", "beech", 1, (-0.31, 0.31), (0.0, 0.03), (-0.1, 0.1), (0.003, -0.003), 8)
    touch(p, "board-shade", "rack", "beech2", 1.2, (0.21, 0.003, -0.102, 0.09, 0.003, 2.5), (0.25, 0.014, -0.102, 0.05, 0.003, 2.5), (0.29, 0.026, -0.102, 0.012, 0.003, 2.5), views=(E_,))
    line(p, "board-shade-top", "rack", "beech2", 1.2, (0.292, 0.032, 0.02, 0.005), (0.284, 0.032, -0.04, 0.014), (0.268, 0.032, -0.085, 0.008), views=(P_,), role="texture")
    block(p, "rack-sticker", "rack", "label", 1.4, (-0.3, -0.24), (0.003, 0.027), (-0.104, -0.1), (0.002, 0.0), 5, views=(E_,), role="texture")
    for name, x, h in (("soprano", -0.225, 0.06), ("alto", -0.075, 0.08), ("tenor", 0.075, 0.11), ("bass", 0.225, 0.15)):
        line(p, f"peg-{name}", f"peg-{name}", "beech2", 2, (x, 0.03, 0.0, 0.012), (x, 0.03 + h, 0.0, 0.012), role="texture")
    turned(p, "soprano-body", "soprano", "pear", 3, -0.225, [(0.032, 0.019), (0.06, 0.015), (0.08, 0.0175), (0.1, 0.015), (0.2, 0.0152, 0.001), (0.24, 0.0185), (0.262, 0.016), (0.322, 0.016)], ALL)
    turned(p, "soprano-beak", "soprano", "pearworn", 3.2, -0.225, [(0.322, 0.016), (0.34, 0.0145, 0.0, -0.003, 0.9), (0.357, 0.0125, 0.0, -0.008, 0.55)], role="texture")
    flank(p, "soprano-shade", "soprano", "pear2", 3.3, -0.225, [(0.04, 0.018, 0.5), (0.09, 0.0165, 1.0), (0.16, 0.015, 0.6), (0.22, 0.0165, 0.2)], views=(E_,))
    turned(p, "alto-body", "alto", "pear", 4, -0.075, [(0.032, 0.025), (0.072, 0.017), (0.092, 0.0225), (0.114, 0.0225), (0.128, 0.0165), (0.3, 0.0175, -0.001), (0.34, 0.0245), (0.366, 0.02), (0.46, 0.02)], ALL)
    turned(p, "alto-beak", "alto", "pearworn", 4.2, -0.075, [(0.46, 0.02), (0.4835, 0.0175, 0.0, -0.004, 0.9), (0.507, 0.0155, 0.0, -0.0118, 0.55)], role="texture")
    flank(p, "alto-shade", "alto", "pear2", 4.3, -0.075, [(0.2, 0.017, 0.2), (0.27, 0.0174, 0.9), (0.34, 0.024, 1.0), (0.39, 0.02, 0.5), (0.44, 0.02, 0.15)], views=(E_,))
    drop(p, "alto-window", "alto", "window", 4.5, (-0.075, 0.44, -0.02), (0.009, 0.012, 0.004), views=(E_,))
    turned(p, "tenor-body", "tenor", "maple", 5, 0.075, [(0.032, 0.031), (0.0895, 0.021), (0.114, 0.028), (0.146, 0.028), (0.16, 0.0205), (0.42, 0.022, 0.001), (0.458, 0.03), (0.491, 0.0245), (0.617, 0.0245)], ALL)
    turned(p, "tenor-beak", "tenor", "mapleworn", 5.2, 0.075, [(0.617, 0.0245), (0.647, 0.0215, 0.0, -0.0048, 0.9), (0.677, 0.0185, 0.0, -0.0146, 0.5)], role="texture")
    flank(p, "tenor-shade", "tenor", "maple2", 5.3, 0.075, [(0.04, 0.03, 0.7), (0.09, 0.022, 1.0), (0.14, 0.028, 0.5), (0.22, 0.021, 0.8), (0.34, 0.0215, 0.4), (0.44, 0.0225, 0.15)], views=(E_,))
    drop(p, "tenor-window", "tenor", "windowm", 5.5, (0.075, 0.592, -0.025), (0.011, 0.013, 0.004), views=(E_,))
    drop(p, "tenor-sticker", "tenor", "label", 5.4, (0.074, 0.535, -0.027), (0.016, 0.022, 0.003), views=(E_,))
    pen(p, "tenor-holes", "tenor", "gm", 5.6, (0.075, 0.2, -0.023), (0.0755, 0.29, -0.0232), (0.075, 0.38, -0.0235), views=(E_,), r=.004)
    line(p, "tenor-key", "tenor-key", "brass", (5.7, 5.7, 5.7), (0.075, 0.078, -0.032, 0.012), (0.075, 0.13, -0.032, 0.011), role="texture")
    turned(p, "bass-body", "bass", "maple", 6, 0.225, [(0.032, 0.041), (0.127, 0.028), (0.166, 0.036), (0.22, 0.036), (0.236, 0.027), (0.61, 0.029, -0.001), (0.65, 0.038), (0.697, 0.032), (0.87, 0.032), (0.9, 0.037), (0.948, 0.036), (0.962, 0.022)], ALL)
    flank(p, "bass-shade", "bass", "maple2", 6.3, 0.225, [(0.25, 0.027, 0.2), (0.36, 0.0276, 1.0), (0.5, 0.0284, 0.6), (0.64, 0.037, 1.0), (0.74, 0.032, 0.6), (0.86, 0.032, 0.2)], views=(E_,))
    flank(p, "bass-shade-bell", "bass", "maple2", 6.3, 0.225, [(0.038, 0.04, 0.6), (0.1, 0.032, 1.0), (0.17, 0.036, 0.5), (0.215, 0.036, 0.15)], views=(E_,))
    drop(p, "bass-core", "bass", "maple3", 6.4, (0.254, 0.06, -0.014), (0.012, 0.022, 0.032), views=(E_,))
    drop(p, "bass-window", "bass", "windowm", 6.5, (0.225, 0.852, -0.032), (0.013, 0.016, 0.004), views=(E_,))
    drop(p, "bass-sticker", "bass", "label", 6.4, (0.224, 0.775, -0.034), (0.019, 0.026, 0.003), views=(E_,))
    pen(p, "bass-holes", "bass", "gm", 6.6, (0.225, 0.29, -0.029), (0.226, 0.41, -0.0295), (0.225, 0.54, -0.03), views=(E_,), r=.004)
    line(p, "bass-key", "bass-key", "brass", (6.7, 6.7, 6.7), (0.225, 0.112, -0.04, 0.014), (0.225, 0.195, -0.04, 0.012), role="texture")
    line(p, "bass-bocal", "bass-bocal", "brass", (6.6, 6.6, 6.6), (0.225, 0.95, 0.0, 0.012), (0.225, 0.99, 0.004, 0.012), (0.225, 1.003, 0.03, 0.012), (0.225, 0.999, 0.062, 0.012), (0.225, 0.986, 0.086, 0.012), role="texture")
    s.ground(E_, "ground", ROOT, [(-0.4, 0.0), (0.0, 0.016), (0.36, 0.0), (0.48, -0.04), (0.1, -0.08), (-0.33, -0.05)])
    s.ground(F_, "ground", ROOT, [(-0.17, 0.0), (0.0, 0.016), (0.15, 0.0), (0.26, -0.04), (0.05, -0.08), (-0.13, -0.05)])
    s.ground(P_, "ground", ROOT, [(0.316, 0.05), (0.322, -0.04), (0.316, -0.106), (0.1, -0.112), (-0.08, -0.108), (0.05, -0.17), (0.33, -0.175), (0.4, -0.12), (0.41, -0.02)])


def s200(p):
    s = p.s
    block(p, "board", "rack", "beech", (7, 7, 1), (-0.31, 0.31), (0.0, 0.05), (-0.1, 0.1), (0.004, -0.004), 7)
    line(p, "board-shade-top", "rack", "beech2", (7.2, 7.2, 1.2), (0.288, 0.054, 0.01, 0.008), (0.278, 0.054, -0.05, 0.022), (0.255, 0.054, -0.082, 0.012), views=(P_,), role="texture")
    touch(p, "board-shade", "rack", "beech2", 7.2, (0.22, 0.004, -0.102, 0.08, 0.004, 2.5), (0.26, 0.026, -0.102, 0.04, 0.004, 2.5), (0.292, 0.046, -0.102, 0.01, 0.004, 2.5), views=(E_,))
    turned(p, "soprano", "soprano", "pear2", 3, -0.225, [(0.032, 0.032), (0.1, 0.029), (0.22, 0.03, 0.002), (0.25, 0.033), (0.322, 0.03)], (F_,), role="texture")
    turned(p, "soprano-beak", "soprano", "pearworn2", 3.2, -0.225, [(0.31, 0.03), (0.335, 0.03, 0.0, -0.003), (0.357, 0.026, 0.0, -0.006, 0.7)], role="texture")
    turned(p, "alto", "alto", "pear2", 4, -0.075, [(0.032, 0.034), (0.09, 0.03), (0.3, 0.03, -0.002), (0.345, 0.034), (0.46, 0.031)], (F_,), role="texture")
    turned(p, "alto-beak", "alto", "pearworn2", 4.2, -0.075, [(0.445, 0.031), (0.48, 0.03, 0.0, -0.004), (0.507, 0.026, 0.0, -0.008, 0.7)], role="texture")
    turned(p, "tenor", "tenor", "maple2", 5, 0.075, [(0.032, 0.036), (0.09, 0.03), (0.13, 0.034), (0.3, 0.03, 0.002), (0.46, 0.036), (0.5, 0.032), (0.617, 0.032)], (F_,), role="texture")
    turned(p, "tenor-beak", "tenor", "maple3", 5.2, 0.075, [(0.6, 0.032), (0.645, 0.03, 0.0, -0.005), (0.677, 0.026, 0.0, -0.01, 0.7)], role="texture")
    turned(p, "bass", "bass", "maple2", 6, 0.225, [(0.032, 0.044), (0.12, 0.033), (0.19, 0.04), (0.25, 0.033), (0.6, 0.034, -0.002), (0.66, 0.042), (0.72, 0.036), (0.87, 0.036), (0.91, 0.041), (0.962, 0.03)], (F_,), role="texture")
    drop(p, "bass-core", "bass", "maple3", 6.4, (0.25, 0.075, -0.02), (0.022, 0.035, 0.03))
    line(p, "bass-bocal", "bass-bocal", "brass", (6.6, 6.6, 6.6), (0.225, 0.95, 0.0, 0.016), (0.225, 0.992, 0.01, 0.016), (0.225, 0.998, 0.05, 0.016), (0.225, 0.985, 0.08, 0.016), role="texture")
    s.ground(E_, "ground", ROOT, [(-0.42, 0.0), (0.0, 0.02), (0.38, 0.0), (0.5, -0.05), (0.1, -0.1), (-0.34, -0.06)])
    s.ground(F_, "ground", ROOT, [(-0.18, 0.0), (0.0, 0.02), (0.16, 0.0), (0.28, -0.05), (0.05, -0.1), (-0.14, -0.06)])
    s.ground(P_, "ground", ROOT, [(0.32, 0.03), (0.325, -0.05), (0.318, -0.11), (0.1, -0.116), (-0.05, -0.112), (0.06, -0.2), (0.34, -0.2), (0.43, -0.13), (0.44, -0.02)])


def s500(p):
    s = p.s
    block(p, "board", "rack", "beech", (7, 7, 1), (-0.31, 0.31), (0.0, 0.09), (-0.1, 0.1), (0.005, -0.005), 6)
    drop(p, "board-shade", "rack", "beech2", (7.2, 7.2, 1.2), (0.24, 0.045, -0.082), (0.055, 0.034, 0.02))
    turned(p, "soprano", "soprano", "pear2", 3, -0.225, [(0.032, 0.04), (0.2, 0.038, 0.003), (0.357, 0.036)], (F_,), role="texture")
    turned(p, "alto", "alto", "pear2", 4, -0.075, [(0.032, 0.042), (0.25, 0.039, -0.003), (0.507, 0.036)], (F_,), role="texture")
    turned(p, "tenor", "tenor", "maple2", 5, 0.075, [(0.032, 0.043), (0.3, 0.04, 0.003), (0.677, 0.036)], (F_,), role="texture")
    turned(p, "bass", "bass", "maple2", 6, 0.225, [(0.032, 0.05), (0.3, 0.043), (0.65, 0.047, -0.003), (0.962, 0.04)], (F_,), role="texture")
    drop(p, "bass-core", "bass", "maple3", 6.4, (0.25, 0.19, -0.028), (0.026, 0.065, 0.032))
    line(p, "bass-bocal", "bass-bocal", "brass", (6.6, 6.6, 6.6), (0.225, 0.95, 0.0, 0.022), (0.225, 0.99, 0.02, 0.022), (0.225, 0.98, 0.07, 0.022), role="texture")
    s.ground(E_, "ground", ROOT, [(-0.45, 0.0), (0.0, 0.03), (0.42, 0.0), (0.56, -0.12), (0.05, -0.2), (-0.4, -0.13)])
    s.ground(F_, "ground", ROOT, [(-0.2, 0.0), (0.0, 0.03), (0.18, 0.0), (0.32, -0.12), (0.03, -0.2), (-0.16, -0.13)])
    s.ground(P_, "ground", ROOT, [(0.33, 0.0), (0.33, -0.08), (0.31, -0.115), (0.0, -0.12), (0.1, -0.3), (0.4, -0.3), (0.52, -0.18), (0.53, -0.02)])


SHEETS = [
    (50, s50,
     [("The organ-pipe row of four recorders on their pegs, painted wet: each a turned body with bell, socket ring and head bulge, soprano and alto in pale ochre with a full ochre touch down the shadow side, tenor and bass in pale sienna with a full sienna touch and a sepia core at the bell, the beaks and the cap of the bass in darker worn wood, windows as sepia drops, a paper sticker on every head, brass keys low on tenor and bass and the crook bending back from the cap.",
       "Die Orgelpfeifenreihe der vier Blockflöten auf ihren Zapfen, nass gemalt: jede ein gedrechselter Körper mit Becher, Zapfenring und Kopfwulst, Sopran und Alt in hellem Ocker mit vollem Ockertupfer auf der Schattenseite, Tenor und Bass in heller Siena mit vollem Sienatupfer und Sepiakern am Becher, die Schnäbel und die Kappe des Basses in dunklerem, abgegriffenem Holz, die Fenster als Sepiatropfen, ein Papieraufkleber auf jedem Kopf, Messingklappen unten an Tenor und Bass und der S-Bogen, der von der Kappe zurückbiegt."),
      ("Envelope 0.62 x 0.20 x 1.016 m. The crook is painted 15 mm thick instead of 6 mm, the pegs 15 to 20 mm, key levers 10 to 14 mm; bulges are a millimetre or two fuller than turned.",
       "Hülle 0,62 x 0,20 x 1,016 m. Der S-Bogen ist 15 mm dick gemalt statt 6 mm, die Zapfen 15 bis 20 mm, Klappenhebel 10 bis 14 mm; die Wülste sind ein bis zwei Millimeter voller als gedrechselt."),
      ("Foot and middle joint are one body; the finger holes of soprano, alto and tenor are pencil strokes down the front, those of the bass four dots; each key is one stroke with a cup.",
       "Fuss und Mittelstück sind ein Körper; die Grifflöcher von Sopran, Alt und Tenor sind Bleistiftstriche auf der Vorderseite, die des Basses vier Punkte; jede Klappe ist ein Strich mit Deckel."),
      ("Labia, thumb holes, key saddles and touches, peg collars, the numbers on the small stickers.", "Labien, Daumenlöcher, Klappenböckchen und Drücker, Zapfenkragen, die Nummern der kleinen Aufkleber.")],
     [("Turned bodies stacked from hand-chosen rings on the recorder bones, beaks slanting to the window side, keys and crook on their own bones, pegs on the rack; the touches are lenses of their own on the shadow side.",
       "Gedrechselte Körper aus handgesetzten Ringen an den Flötenknochen, die Schnäbel zur Fensterseite geschrägt, Klappen und S-Bogen an eigenen Knochen, die Zapfen am Brett; die Tupfer sind eigene Linsen auf der Schattenseite."),
      ("As the 1:50 drawing; touches stand 1 to 4 mm proud, pencil lines are graphite strokes of 4 mm.", "Wie die Zeichnung 1:50; die Tupfer stehen 1 bis 4 mm vor, Bleistiftlinien sind Graphitstriche von 4 mm."),
      ("The recorders are solid; windows and holes are dark drops on the surface.", "Die Flöten sind massiv; Fenster und Löcher sind dunkle Tropfen auf der Oberfläche."),
      ("The ground wash (paint on the paper).", "Die Bodenlavierung (Farbe auf dem Papier).")]),
    (100, s100,
     [("Half the size, a bigger brush: each recorder one turned wash with its bulges, a full touch on the shadow side, the beak a darker tip; windows on alto, tenor and bass, stickers on tenor and bass, the two keys as ochre strokes, the crook, one hole stroke on tenor and bass.",
       "Halb so gross, ein grösserer Pinsel: jede Flöte eine gedrechselte Lavierung mit ihren Wülsten, ein voller Tupfer auf der Schattenseite, der Schnabel eine dunklere Spitze; Fenster an Alt, Tenor und Bass, Aufkleber an Tenor und Bass, die zwei Klappen als Ockerstriche, der S-Bogen, je ein Lochstrich an Tenor und Bass."),
      ("Envelope 0.62 x 0.20 x 1.015 m. The soprano is painted 30 to 37 mm wide instead of 24 to 33 mm, the crook and pegs 24 mm, the keys 22 to 28 mm, the board 30 mm high.",
       "Hülle 0,62 x 0,20 x 1,015 m. Der Sopran ist 30 bis 37 mm breit gemalt statt 24 bis 33 mm, S-Bogen und Zapfen 24 mm, die Klappen 22 bis 28 mm, das Brett 30 mm hoch."),
      ("Foot, middle and head are one body per recorder; the cap of the bass is part of it.", "Fuss, Mittelstück und Kopf sind je Flöte ein Körper; die Kappe des Basses gehört dazu."),
      ("Soprano window, small stickers, key cups, verdigris, strap eye, scuff and grain of the board.", "Sopranfenster, kleine Aufkleber, Klappendeckel, Grünspan, Gurtöse, Schramme und Maserung des Bretts.")],
     [("One turned body per recorder with its beak, keys and crook on their bones, pegs on the rack; touches as lenses of their own.", "Ein gedrechselter Körper je Flöte mit Schnabel, Klappen und S-Bogen an ihren Knochen, Zapfen am Brett; Tupfer als eigene Linsen."),
      ("As the 1:100 drawing; touches stand 2 to 5 mm proud, graphite strokes are 8 mm.", "Wie die Zeichnung 1:100; die Tupfer stehen 2 bis 5 mm vor, Graphitstriche sind 8 mm."),
      ("Each key is one rod.", "Jede Klappe ist ein Stab."),
      ("The ground wash (paint on the paper).", "Die Bodenlavierung (Farbe auf dem Papier).")]),
    (200, s200,
     [("Four brush strokes of rising height without a line, two in full ochre with sienna tips, two in full sienna, the tenor with a sepia tip, the bass with a sepia core at the bell and the ochre crook; the board is the one pencilled wash.",
       "Vier Pinselstriche steigender Höhe ohne Linie, zwei in vollem Ocker mit Sienaspitzen, zwei in voller Siena, der Tenor mit Sepiaspitze, der Bass mit Sepiakern am Becher und dem ockerfarbenen S-Bogen; das Brett ist die eine Lavierung im Bleistift."),
      ("Envelope 0.62 x 0.20 x 1.015 m. The recorders are painted 60 to 84 mm wide (0.3 to 0.4 mm on paper), the board 50 mm high, the crook 32 mm.",
       "Hülle 0,62 x 0,20 x 1,015 m. Die Flöten sind 60 bis 84 mm breit gemalt (0,3 bis 0,4 mm auf dem Papier), das Brett 50 mm hoch, der S-Bogen 32 mm."),
      ("Each recorder is one stroke with a hint of bell and head.", "Jede Flöte ist ein Strich mit einer Andeutung von Becher und Kopf."),
      ("Pegs, keys, windows, holes, stickers, every pencil detail.", "Zapfen, Klappen, Fenster, Löcher, Aufkleber, jedes Bleistiftdetail.")],
     [("Board, four turned strokes, three beak tips, crook, and the sepia core and board touches as bodies of their own.", "Brett, vier gedrechselte Striche, drei Schnabelspitzen, S-Bogen sowie Sepiakern und Bretttupfer als eigene Körper."),
      ("As the 1:200 drawing; the core stands 20 mm proud.", "Wie die Zeichnung 1:200; der Kern steht 20 mm vor."),
      ("Everything is solid.", "Alles ist massiv."),
      ("The ground wash (paint on the paper).", "Die Bodenlavierung (Farbe auf dem Papier).")]),
    (500, s500,
     [("The sign of the object, two millimetres high: four rising strokes, two ochre and two sienna, on a pale pencilled board with one sienna drop, a sepia touch low on the bass and the ochre hook of the crook.",
       "Das Zeichen des Gegenstands, zwei Millimeter hoch: vier steigende Striche, zwei in Ocker und zwei in Siena, auf einem hellen Brett im Bleistift mit einem Sienatropfen, ein Sepiatupfer unten am Bass und der Ockerhaken des S-Bogens."),
      ("Envelope 0.62 x 0.20 x 1.014 m. The recorders are painted 72 to 100 mm wide, the board 90 mm high, the crook 44 mm.",
       "Hülle 0,62 x 0,20 x 1,014 m. Die Flöten sind 72 bis 100 mm breit gemalt, das Brett 90 mm hoch, der S-Bogen 44 mm."),
      ("Body and beak of each recorder are one stroke.", "Körper und Schnabel jeder Flöte sind ein Strich."),
      ("Everything else; every pencil line but the contour of the board.", "Alles Übrige; jede Bleistiftlinie ausser der Kontur des Bretts.")],
     [("Eight bodies: board with its sienna touch, four strokes, the sepia touch on the bass and the crook.", "Acht Körper: Brett mit Sienatupfer, vier Striche, der Sepiatupfer am Bass und der S-Bogen."),
      ("As the 1:500 drawing; the touches stand 15 to 30 mm proud.", "Wie die Zeichnung 1:500; die Tupfer stehen 15 bis 30 mm vor."),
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
