"""🪨 Reclaimed travertine cladding slabs in their timber A-rack in aquarell at 1:50, 1:100, 1:200 and 1:500: the soiled face of the offered slab as a pale ochre wash with granulation, the clean ghost of the removed sign reserved as bare paper, soiling streaks from the top edge, the stock packs as pale washes with neutral joints and the rack as greyed timber with a warm remnant low. Every number is placed by hand."""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, ALL, text, ring, soft, blob, cut
from garden import Garden, orient

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🧱️components/reclaimed-stone-cladding-slabs", "rack"
TW, TS, SW = "travertine-weathered", "travertine-sawn", "rack-softwood"
FP, EP = (F_, P_), (E_, P_)
INK = {"stone": (TW, "yellow-ochre-pale", .88), "stone2": (TW, "yellow-ochre", .68), "soil": (TW, "neutral-tint-pale", .8), "dirt": (TW, "neutral-tint", .62), "sawn": (TS, "paper", .95), "hole": (TS, "sepia", .5),
       "joint": (SW, "neutral-tint", .62), "wood": (SW, "neutral-tint-pale", .85), "wood2": (SW, "neutral-tint", .6), "warm": (SW, "burnt-sienna-pale", .85), "core": (SW, "sepia", .5), "paper": (TW, "paper", .95), "cool": (TW, "shadow-blue", .75)}
NOTES = text("Reclaimed travertine facade slabs on edge in the timber A-rack of a component exchange, painted wet: the soiled face of the offered slab is a pale ochre wash with granulation, the clean ghost of the removed sign stays bare paper under a dark rim of dirt, soiling runs down from the top edge in pale neutral streaks and a full ochre touch pools low on the shadow side; the stock packs are pale washes with neutral joints, the rack is greyed timber with a warm sienna rail.",
             "Gebrauchte Travertin-Fassadenplatten hochkant im hölzernen A-Bock einer Bauteilbörse, nass gemalt: die verschmutzte Sichtfläche der angebotenen Platte ist eine helle Ockerlavierung mit Granulation, der saubere Schatten des entfernten Schilds bleibt blankes Papier unter einem dunklen Schmutzrand, der Schmutz läuft in hellen neutralen Fahnen von der Oberkante, und ein voller Ockertupfer sammelt sich unten auf der Schattenseite; die Lagerpakete sind helle Lavierungen mit neutralen Fugen, der Bock ist vergrautes Holz mit einem warmen Riegel in Siena.")
LEAN = 0.1406
A0, B0, S0 = (0.1109, -0.2334), (0.1138, 0.2542), (0.1255, -0.3374)


def za(y, off=0.0):
    """↗️ The middle of the near pack at height y."""
    return A0[1] + (y - A0[0]) * LEAN + off


def zb(y, off=0.0):
    """↖️ The middle of the far pack at height y."""
    return B0[1] - (y - B0[0]) * LEAN + off


def zs(y, off=0.0):
    """🫳 The middle of the offered slab at height y."""
    return S0[1] + (y - S0[0]) * LEAN + off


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


def under(p, id, bone, views, z, *rings):
    """📄 Two layers of bare paper under a wash that must hide what lies behind it."""
    for name in (id, id + "-2"):
        body(p, name, bone, "paper", z, *rings, views=views, solid=False, role="texture")


def rounded(outline, steps=3):
    """🪢 The outline of a touch for its plate: the curve of the brush laid through the placed points, lifted corners kept."""
    out, count = [], len(outline)
    for i in range(count):
        a, b, c, d = (outline[(i + j) % count] for j in (-1, 0, 1, 2))
        for step in range(steps):
            t = step / steps
            hard = len(b) > 2 or len(c) > 2
            out.append(tuple(b[m] + (c[m] - b[m]) * t if hard else 0.5 * (2 * b[m] + (c[m] - a[m]) * t + (2 * a[m] - 5 * b[m] + 4 * c[m] - d[m]) * t * t + (3 * b[m] - a[m] - 3 * c[m] + d[m]) * t ** 3) for m in (0, 1)))
    return out


def face(p, id, outline, ink, z, proud=None, role="texture", hatch=None, holes=(), paper=False):
    """🧽 A wash on the soiled face of the offered slab, placed along the slab (u) and up its face (v): the flat wash in the elevation and, with `proud`, a thin plate standing that far out of the face."""
    material, swatch, tone = p.palette[ink]
    lift = lambda ring_: [(p.world("slab", (q[0], q[1], -0.015))[0], p.world("slab", (q[0], q[1], -0.015))[1], *q[2:]) for q in ring_]
    if paper:
        for name in (id + "-paper", id + "-paper-2"): p.s.glaze(E_, name, "slab", lift(outline), "paper", .95, z - 0.02)
    p.s.wash(E_, id, "slab", lift(outline), swatch, tone, z, role=role, hatch=hatch, holes=[lift(h) for h in holes])
    if proud: p.add(cut(id, "slab", material, swatch, rounded(outline), "xy", -0.015 - proud, -0.012, role=role, tone=tone - .1))


def top(p, id, bone, outline, ink, z, y, thick):
    """🫓 A touch on a face that looks up, placed in plan (x, z) at height y: the glaze in the plan and a plate of that thickness lying on the face, in the frame of its bone."""
    material, swatch, tone = p.palette[ink]
    p.s.glaze(P_, id, bone, outline, swatch, tone, z)
    placed = [p.local(bone, (q[0], y, q[1])) for q in rounded(outline)]
    level = sum(q[1] for q in placed) / len(placed)
    p.add(cut(id, bone, material, swatch, [(q[2], q[0]) for q in placed], "zx", level - 0.004, level + thick, role="texture", tone=tone - .1))


def lens_e(p, id, bone, ink, z, at, thick, *rows):
    """🌒 A touch on a face that looks at the side view: rows (y, middle x, half width) of a brush shape, a thin shell at depth `at`."""
    touch(p, id, bone, ink, z, *[(x, y, at, half, thick, 2.6) for y, x, half in rows], views=(E_,))


def lens_f(p, id, bone, ink, z, at, thick, *rows):
    """🌘 A touch on an end face that looks at the front view: rows (y, middle z, half width), a thin shell at `at` along the rack."""
    touch(p, id, bone, ink, z, *[(at, y, zc, thick, half, 2.6) for y, zc, half in rows], views=(F_,))


def back(p, id, outline, ink, proud):
    """🌗 The touch on the outer face of the far pack, which no view of the sheet looks at: a plate cut from a brush outline along the pack (u) and up its face (v)."""
    material, swatch, tone = p.palette[ink]
    p.add(cut(id, "stack-b", material, swatch, rounded(outline), "xy", 0.097, 0.099 + proud, role="texture", tone=tone - .1))


def dot(p, id, at, r, z):
    """🕳️ A drill hole on the face: a sepia touch of the brush tip in the elevation and a small dark bead in the model."""
    x, y = p.world("slab", (at[0], at[1], -0.015))[:2]
    p.s.glaze(E_, id, "slab", ring(x, y, [r, r * .9, r * 1.08, r * .92, r * 1.04]), "sepia", .5, z)
    p.add(blob(id, "slab", TS, "sepia", (at[0], at[1], -0.015), (r, r, 0.004), role="detail", tone=.4))


def grounds(s, e, f, pl):
    s.ground(E_, "ground", ROOT, e)
    s.ground(F_, "ground", ROOT, f)
    s.ground(P_, "ground", ROOT, pl)


def s50(p):
    s = p.s
    for k, x in (("a", 0.1), ("b", 0.8)):
        fv = EP if k == "a" else ALL
        body(p, f"sleeper-{k}", "rack", "wood", (7, 1, 1), (x, 0.0, 0.0, 0.05, 0.48, 10), (x + 0.002, 0.042, 0.003, 0.052, 0.481, 10), (x - 0.001, 0.08, 0.0, 0.05, 0.479, 10), views=fv)
        body(p, f"wedge-near-{k}", "rack", "wood", (2.5, 2, 1.5), (x, 0.08, -0.291, 0.05, 0.132, 6), (x, 0.1, -0.292, 0.05, 0.131, 6), (x + 0.001, 0.12, -0.345, 0.049, 0.078, 6), (x, 0.137, -0.4, 0.048, 0.022, 6), views=fv, role="texture")
        body(p, f"wedge-far-{k}", "rack", "wood", (0, 2, 1.5), (x, 0.08, 0.291, 0.05, 0.132, 6), (x, 0.1, 0.292, 0.05, 0.131, 6), (x - 0.001, 0.12, 0.345, 0.049, 0.078, 6), (x, 0.137, 0.4, 0.048, 0.022, 6), views=(P_,) if k == "a" else FP, role="texture")
        body(p, f"post-near-{k}", "rack", "wood", (3, 2.2, 2), (x, 0.08, -0.128, 0.04, 0.031, 6), (x + 0.003, 0.3, -0.099, 0.041, 0.032, 6), (x - 0.002, 0.55, -0.063, 0.039, 0.031, 6), (x, 0.78, -0.03, 0.04, 0.031, 6), views=fv)
        body(p, f"post-far-{k}", "rack", "wood", (0, 2.2, 2), (x, 0.08, 0.128, 0.04, 0.031, 6), (x - 0.003, 0.3, 0.098, 0.041, 0.032, 6), (x + 0.002, 0.55, 0.062, 0.039, 0.031, 6), (x, 0.78, 0.03, 0.04, 0.031, 6), views=(P_,) if k == "a" else FP)
    body(p, "ridge", "rack", "wood", (2, 2.6, 6), (0.45, 0.778, 0.0, 0.4, 0.07, 9), (0.453, 0.81, 0.002, 0.402, 0.071, 9), (0.449, 0.84, 0.0, 0.399, 0.07, 9))
    body(p, "rail-near", "rack", "warm", (7.2, 0, 1.2), (0.45, 0.0, -0.39, 0.3, 0.03, 7), (0.452, 0.04, -0.391, 0.302, 0.031, 7), (0.45, 0.079, -0.39, 0.3, 0.03, 7), views=EP)
    body(p, "rail-far", "rack", "warm", (0, 0, 1.2), (0.45, 0.0, 0.39, 0.3, 0.03, 7), (0.448, 0.04, 0.391, 0.302, 0.031, 7), (0.45, 0.079, 0.39, 0.3, 0.03, 7), views=(P_,))
    pack_a = [(0.45, 0.106, za(0.106), 0.45, 0.079, 14), (0.452, 0.3, za(0.3, 0.001), 0.452, 0.0795, 14), (0.449, 0.52, za(0.52, -0.001), 0.451, 0.079, 14), (0.45, 0.708, za(0.708), 0.45, 0.079, 14)]
    pack_b = [(0.45, 0.108, zb(0.108), 0.45, 0.1, 14), (0.448, 0.32, zb(0.32, -0.001), 0.452, 0.1005, 14), (0.451, 0.54, zb(0.54, 0.001), 0.451, 0.1, 14), (0.45, 0.711, zb(0.711), 0.45, 0.1, 14)]
    under(p, "stock-a-paper", "stack-a", (E_,), (3.9, 0, 0), *pack_a)
    body(p, "stock-a", "stack-a", "stone", (4, 4, 4), *pack_a)
    body(p, "stock-b", "stack-b", "stone", (0, 4, 4), *pack_b, views=FP)
    for i, w in enumerate((-0.042, 0.0, 0.042)):
        touch(p, f"joint-a-{i + 1}", "stack-a", "joint", 4.5, (0.451, 0.112, za(0.112, w), 0.4535, 0.0065, 5), (0.453, 0.4, za(0.4, w + 0.001), 0.4545, 0.007, 5), (0.451, 0.713, za(0.713, w), 0.4535, 0.0065, 5), views=(F_,))
        a, b, bow = ((0.03, 0.88, 0.004), (0.012, 0.74, -0.005), (0.1, 0.892, 0.003))[i]
        s.wash(P_, f"joint-a-{i + 1}", "stack-a", [(a, za(0.708, w)), (a + 0.2, za(0.708, w) - 0.006 + bow), (b - 0.2, za(0.708, w) - 0.007), (b, za(0.708, w) + bow / 2), (b - 0.25, za(0.708, w) + 0.007), (a + 0.15, za(0.708, w) + 0.006 + bow)], "neutral-tint", .7, 4.5, role="texture")
    for i, w in enumerate((-0.063, -0.021, 0.021, 0.063)):
        touch(p, f"joint-b-{i + 1}", "stack-b", "joint", 4.5, (0.451, 0.114, zb(0.114, w), 0.4535, 0.0065, 5), (0.449, 0.42, zb(0.42, w - 0.001), 0.4545, 0.007, 5), (0.451, 0.716, zb(0.716, w), 0.4535, 0.0065, 5), views=(F_,))
        a, b, bow = ((0.02, 0.7, -0.004), (0.14, 0.89, 0.005), (0.01, 0.86, -0.003), (0.22, 0.894, 0.004))[i]
        s.wash(P_, f"joint-b-{i + 1}", "stack-b", [(a, zb(0.711, w)), (a + 0.18, zb(0.711, w) - 0.006 + bow), (b - 0.22, zb(0.711, w) - 0.007), (b, zb(0.711, w) + bow / 2), (b - 0.2, zb(0.711, w) + 0.007), (a + 0.2, zb(0.711, w) + 0.006 + bow)], "neutral-tint", .7, 4.5, role="texture")
    plate = [(0.45, 0.124, zs(0.124), 0.45, 0.0155, 12), (0.451, 0.42, zs(0.42, 0.001), 0.451, 0.016, 12), (0.45, 0.722, zs(0.722), 0.45, 0.0155, 12)]
    under(p, "slab-paper", "slab", (P_,), (0, 0, 4.9), *plate)
    body(p, "slab", "slab", "stone", (0, 5, 5), *plate, views=FP)
    face(p, "slab-face", [(0.003, -0.299, K), (0.31, -0.303), (0.63, -0.298), (0.897, -0.301, K), (0.902, -0.02), (0.899, 0.272, K), (0.866, 0.299, K), (0.52, 0.303), (0.22, 0.298), (0.002, 0.3, K), (-0.002, 0.03)], "stone", 6, role="body", hatch="granulation", paper=True,
         holes=[[(0.303, -0.098, K), (0.45, -0.102), (0.598, -0.099, K), (0.601, 0.097, K), (0.44, 0.101), (0.3, 0.098, K)]])
    face(p, "soiling-1", [(0.092, 0.292), (0.12, 0.293), (0.117, 0.12), (0.111, -0.02), (0.104, -0.022), (0.1, 0.13)], "soil", 6.2, 0.003)
    face(p, "soiling-2", [(0.238, 0.293), (0.258, 0.292), (0.253, 0.2), (0.247, 0.168), (0.243, 0.21)], "soil", 6.2)
    face(p, "soiling-3", [(0.648, 0.293), (0.682, 0.292), (0.674, 0.05), (0.668, -0.21), (0.66, -0.212), (0.657, 0.04)], "soil", 6.2, 0.003)
    face(p, "soiling-4", [(0.788, 0.292), (0.808, 0.293), (0.802, 0.19), (0.797, 0.138), (0.793, 0.2)], "soil", 6.2)
    face(p, "soiling-5", [(0.444, -0.108), (0.462, -0.109), (0.458, -0.2), (0.453, -0.272), (0.449, -0.21)], "soil", 6.2)
    face(p, "face-touch", [(0.4, -0.288), (0.66, -0.291), (0.888, -0.289, K), (0.89, -0.05), (0.884, 0.15), (0.872, 0.03), (0.846, -0.16), (0.76, -0.236), (0.58, -0.262)], "stone2", 6.3, 0.006)
    face(p, "ghost-rim", [(0.296, 0.102), (0.45, 0.106), (0.604, 0.103), (0.606, 0.122), (0.46, 0.129), (0.294, 0.123)], "dirt", 6.4, 0.004)
    face(p, "chip", [(0.846, 0.286), (0.862, 0.29), (0.89, 0.266), (0.888, 0.25), (0.868, 0.268)], "dirt", 6.4)
    p.add(cut("sign-ghost", "slab", TS, "paper", [(0.303, -0.098), (0.598, -0.099), (0.601, 0.097), (0.3, 0.098)], "xy", -0.0165, -0.012, role="texture", tone=.95))
    for i, at in enumerate(((0.33, 0.07), (0.57, 0.071), (0.331, -0.07), (0.569, -0.069))):
        dot(p, f"drill-hole-{i + 1}", at, 0.0085, 6.5)
    for i, stroke_ in enumerate(([(0.04, 0.2), (0.15, 0.205), (0.262, 0.2)], [(0.63, -0.165), (0.75, -0.16), (0.862, -0.166)], [(0.08, -0.226), (0.22, -0.221), (0.37, -0.228)])):
        s.pencil(E_, f"bedding-{i + 1}", "slab", [tuple(p.world("slab", (u, v, -0.015))[:2]) for u, v in stroke_], 6.6)
    lens_e(p, "ridge-shade", "rack", "wood2", 2.2, -0.072, 0.006, (0.783, 0.79, 0.03), (0.79, 0.7, 0.14), (0.8, 0.66, 0.2), (0.812, 0.7, 0.13), (0.822, 0.76, 0.05), (0.829, 0.8, 0.012))
    lens_e(p, "end-grain-b", "rack", "core", 7.4, -0.482, 0.005, (0.01, 0.826, 0.012), (0.02, 0.812, 0.028), (0.036, 0.818, 0.022), (0.052, 0.828, 0.012), (0.064, 0.834, 0.004))
    lens_e(p, "end-grain-a", "rack", "wood2", 7.4, -0.482, 0.005, (0.008, 0.11, 0.012), (0.014, 0.106, 0.034), (0.024, 0.114, 0.026), (0.034, 0.126, 0.012), (0.046, 0.134, 0.004))
    s.glaze(E_, "cool-under", "rack", [(0.17, 0.086), (0.45, 0.083), (0.73, 0.087), (0.735, 0.116), (0.5, 0.119), (0.168, 0.115)], "shadow-blue", .75, 7.1)
    for k, x in (("a", 0.07), ("b", 0.77)):
        s.pencil(E_, f"grain-{k}", "rack", [(x, 0.022), (x + 0.03, 0.058), (x + 0.058, 0.024)], 7.6)
    lens_f(p, "stock-b-shade", "stack-b", "stone2", 4.7, 0.9025, 0.005, (0.128, zb(0.128, 0.07), 0.01), (0.16, zb(0.16, 0.04), 0.048), (0.3, zb(0.3, 0.05), 0.04), (0.44, zb(0.44, 0.064), 0.027), (0.56, zb(0.56, 0.078), 0.014), (0.64, zb(0.64, 0.086), 0.004))
    lens_f(p, "stock-a-shade", "stack-a", "stone2", 4.7, 0.9025, 0.005, (0.12, za(0.12, 0.04), 0.014), (0.14, za(0.14, 0.012), 0.058), (0.19, za(0.19, 0.026), 0.046), (0.27, za(0.27, 0.05), 0.022), (0.35, za(0.35, 0.066), 0.005))
    lens_f(p, "post-shade", "rack", "wood2", 2.4, 0.842, 0.005, (0.1, 0.15, 0.004), (0.18, 0.138, 0.012), (0.34, 0.112, 0.011), (0.5, 0.088, 0.007), (0.6, 0.073, 0.003))
    lens_f(p, "sleeper-shade", "rack", "wood2", 1.2, 0.852, 0.005, (0.006, 0.42, 0.02), (0.016, 0.33, 0.13), (0.03, 0.35, 0.115), (0.046, 0.41, 0.058), (0.06, 0.45, 0.012))
    lens_f(p, "sleeper-warm", "rack", "warm", 1.1, 0.852, 0.005, (0.008, -0.3, 0.03), (0.02, -0.27, 0.15), (0.036, -0.3, 0.11), (0.05, -0.34, 0.06), (0.064, -0.36, 0.012))
    s.pencil(F_, "ridge-check", "rack", [(-0.04, 0.796), (0.0, 0.826), (0.042, 0.798)], 2.8)
    top(p, "ridge-top-shade", "rack", [(0.52, -0.062), (0.7, -0.064), (0.842, -0.061, K), (0.843, 0.02), (0.83, 0.05), (0.812, -0.02), (0.7, -0.042)], "wood2", 6.2, 0.84, 0.006)
    top(p, "stock-b-top", "stack-b", [(0.62, zb(0.711, -0.09)), (0.78, zb(0.711, -0.092)), (0.89, zb(0.711, -0.09), K), (0.891, zb(0.711, 0.03)), (0.874, zb(0.711, 0.07)), (0.86, zb(0.711, -0.04)), (0.76, zb(0.711, -0.068))], "stone2", 4.7, 0.711, 0.008)
    top(p, "stock-a-top", "stack-a", [(0.74, za(0.708, 0.02)), (0.89, za(0.708, 0.018), K), (0.892, za(0.708, 0.07)), (0.84, za(0.708, 0.066)), (0.78, za(0.708, 0.05))], "stone2", 4.7, 0.708, 0.008)
    top(p, "sleeper-b-top", "rack", [(0.812, -0.47), (0.846, -0.468, K), (0.847, -0.3), (0.842, -0.18), (0.83, -0.3), (0.82, -0.4)], "wood2", 1.1, 0.08, 0.006)
    for i, x in enumerate((0.18, 0.72)):
        s.pencil(P_, f"slots-a-{i + 1}", "stack-a", [(x, za(0.708, -0.07)), (x + 0.003, za(0.708, 0.0)), (x, za(0.708, 0.07))], 4.8)
        s.pencil(P_, f"slots-b-{i + 1}", "stack-b", [(x, zb(0.711, -0.09)), (x - 0.003, zb(0.711, 0.0)), (x, zb(0.711, 0.09))], 4.8)
        s.wash(P_, f"anchor-slot-{i + 1}", "slab", [(x - 0.04, zs(0.722) - 0.005), (x + 0.04, zs(0.722) - 0.006), (x + 0.041, zs(0.722) + 0.005), (x - 0.039, zs(0.722) + 0.006)], "neutral-tint", .62, 5.2, role="texture")
    back(p, "stock-b-back", [(0.1, 0.02), (0.5, 0.014), (0.888, 0.018, K), (0.89, 0.3), (0.878, 0.46), (0.85, 0.24), (0.74, 0.1), (0.5, 0.062), (0.26, 0.07)], "stone2", 0.006)
    back(p, "stock-b-streak", [(0.3, 0.59), (0.34, 0.592), (0.335, 0.4), (0.324, 0.2), (0.314, 0.42)], "soil", 0.003)
    grounds(s, [(-0.06, 0.0), (0.3, 0.006), (0.7, 0.003), (0.98, 0.0), (1.04, -0.014), (0.6, -0.03), (0.2, -0.027), (-0.03, -0.02)],
            [(-0.54, 0.0), (-0.1, 0.006), (0.3, 0.003), (0.56, 0.0), (0.62, -0.014), (0.2, -0.03), (-0.2, -0.027), (-0.5, -0.02)],
            [(0.93, 0.3), (0.94, 0.0), (0.932, -0.3), (0.938, -0.5), (0.7, -0.51), (0.3, -0.505), (0.5, -0.55), (0.85, -0.57), (1.0, -0.53), (1.02, -0.2), (1.0, 0.2)])


def s100(p):
    s = p.s
    for k, x in (("a", 0.1), ("b", 0.8)):
        fv = EP if k == "a" else ALL
        body(p, f"sleeper-{k}", "rack", "wood", (7, 1, 1), (x, 0.0, 0.0, 0.052, 0.48, 9), (x + 0.003, 0.05, 0.004, 0.055, 0.481, 9), (x, 0.085, 0.0, 0.052, 0.478, 9), (x, 0.11, 0.0, 0.05, 0.42, 9), (x, 0.136, 0.0, 0.048, 0.4, 9), views=fv)
        body(p, f"post-near-{k}", "rack", "wood", (3, 2.2, 2), (x, 0.08, -0.128, 0.045, 0.033, 5), (x + 0.004, 0.43, -0.08, 0.046, 0.034, 5), (x, 0.78, -0.031, 0.045, 0.033, 5), views=fv, role="texture")
        body(p, f"post-far-{k}", "rack", "wood", (0, 2.2, 2), (x, 0.08, 0.128, 0.045, 0.033, 5), (x - 0.004, 0.43, 0.079, 0.046, 0.034, 5), (x, 0.78, 0.031, 0.045, 0.033, 5), views=(P_,) if k == "a" else FP, role="texture")
    body(p, "ridge", "rack", "wood", (2, 2.6, 6), (0.45, 0.776, 0.0, 0.4, 0.07, 8), (0.455, 0.81, 0.003, 0.403, 0.072, 8), (0.448, 0.84, 0.0, 0.398, 0.07, 8))
    body(p, "rail-near", "rack", "warm", (7.2, 0, 1.2), (0.45, 0.0, -0.39, 0.3, 0.032, 6), (0.454, 0.04, -0.392, 0.303, 0.033, 6), (0.45, 0.08, -0.39, 0.3, 0.032, 6), views=EP, role="texture")
    body(p, "rail-far", "rack", "warm", (0, 0, 1.2), (0.45, 0.0, 0.39, 0.3, 0.032, 6), (0.446, 0.04, 0.392, 0.303, 0.033, 6), (0.45, 0.08, 0.39, 0.3, 0.032, 6), views=(P_,), role="texture")
    pack_a = [(0.45, 0.106, za(0.106), 0.45, 0.079, 12), (0.454, 0.4, za(0.4, 0.002), 0.453, 0.08, 12), (0.45, 0.708, za(0.708), 0.45, 0.079, 12)]
    pack_b = [(0.45, 0.108, zb(0.108), 0.45, 0.1, 12), (0.446, 0.42, zb(0.42, -0.002), 0.453, 0.101, 12), (0.45, 0.711, zb(0.711), 0.45, 0.1, 12)]
    under(p, "stock-a-paper", "stack-a", (E_,), (3.9, 0, 0), *pack_a)
    body(p, "stock-a", "stack-a", "stone", (4, 4, 4), *pack_a)
    body(p, "stock-b", "stack-b", "stone", (0, 4, 4), *pack_b, views=FP)
    for name, bone, zc, tops, offs in (("a", "stack-a", za, 0.708, (-0.024, 0.03)), ("b", "stack-b", zb, 0.711, (-0.04, 0.02))):
        for i, w in enumerate(offs):
            touch(p, f"joint-{name}-{i + 1}", bone, "joint", 4.5, (0.452, 0.116, zc(0.116, w), 0.455, 0.011, 3), (0.455, 0.3, zc(0.3, w + 0.004), 0.457, 0.015, 3), (0.453, 0.52, zc(0.52, w - 0.003), 0.456, 0.013, 3), (0.452, 0.716, zc(0.716, w), 0.455, 0.011, 3), views=(F_,))
            a, b = (0.03, 0.8) if i else (0.12, 0.89)
            s.wash(P_, f"joint-{name}-{i + 1}", bone, [(a, zc(tops, w)), (a + 0.2, zc(tops, w) - 0.016), (b - 0.2, zc(tops, w) - 0.012), (b, zc(tops, w) + 0.003), (b - 0.25, zc(tops, w) + 0.015), (a + 0.2, zc(tops, w) + 0.012)], "neutral-tint", .7, 4.5, role="texture")
    plate = [(0.45, 0.124, zs(0.124), 0.45, 0.017, 10), (0.453, 0.42, zs(0.42, 0.002), 0.452, 0.018, 10), (0.45, 0.722, zs(0.722), 0.45, 0.017, 10)]
    under(p, "slab-paper", "slab", (P_,), (0, 0, 4.9), *plate)
    body(p, "slab", "slab", "stone", (0, 5, 5), *plate, views=FP)
    face(p, "slab-face", [(0.004, -0.298, K), (0.45, -0.305), (0.896, -0.3, K), (0.904, 0.0), (0.898, 0.27, K), (0.864, 0.3, K), (0.42, 0.305), (0.003, 0.299, K), (-0.004, 0.02)], "stone", 6, role="body", hatch="granulation", paper=True,
         holes=[[(0.305, -0.096, K), (0.597, -0.1, K), (0.602, 0.096, K), (0.45, 0.103), (0.3, 0.099, K)]])
    face(p, "soiling-1", [(0.086, 0.288), (0.126, 0.287), (0.12, 0.1), (0.11, 0.0), (0.1, 0.11)], "soil", 6.2, 0.006)
    face(p, "soiling-2", [(0.642, 0.288), (0.69, 0.286), (0.678, 0.0), (0.668, -0.2), (0.656, 0.0)], "soil", 6.2, 0.006)
    face(p, "face-touch", [(0.2, -0.282), (0.55, -0.286), (0.882, -0.283, K), (0.885, -0.19), (0.8, -0.2), (0.7, -0.236), (0.6, -0.215), (0.46, -0.25), (0.33, -0.238)], "stone2", 6.3, 0.012)
    face(p, "ghost-rim", [(0.29, 0.106), (0.45, 0.112), (0.61, 0.107), (0.612, 0.138), (0.45, 0.146), (0.288, 0.137)], "dirt", 6.4, 0.008)
    p.add(cut("sign-ghost", "slab", TS, "paper", [(0.305, -0.096), (0.597, -0.1), (0.602, 0.096), (0.3, 0.099)], "xy", -0.019, -0.012, role="texture", tone=.95))
    for i, at in enumerate(((0.33, 0.07), (0.57, 0.07), (0.33, -0.07), (0.57, -0.07))):
        dot(p, f"drill-hole-{i + 1}", at, 0.015, 6.5)
    s.pencil(E_, "bedding", "slab", [tuple(p.world("slab", q)[:2]) for q in ((0.06, -0.2, -0.015), (0.2, -0.192, -0.015), (0.36, -0.2, -0.015))], 6.6)
    s.pencil(E_, "chip", "slab", [tuple(p.world("slab", q)[:2]) for q in ((0.84, 0.29, -0.015), (0.866, 0.268, -0.015), (0.892, 0.25, -0.015))], 6.6)
    lens_e(p, "ridge-shade", "rack", "wood2", 2.2, -0.076, 0.009, (0.784, 0.8, 0.03), (0.794, 0.71, 0.14), (0.806, 0.7, 0.15), (0.818, 0.75, 0.08), (0.828, 0.79, 0.02))
    lens_e(p, "end-grain-b", "rack", "wood2", 7.4, -0.484, 0.007, (0.012, 0.826, 0.014), (0.024, 0.812, 0.032), (0.044, 0.82, 0.024), (0.062, 0.832, 0.01))
    s.glaze(E_, "cool-under", "rack", [(0.18, 0.088), (0.45, 0.084), (0.72, 0.089), (0.722, 0.118), (0.45, 0.121), (0.178, 0.117)], "shadow-blue", .75, 7.1)
    lens_f(p, "stock-b-shade", "stack-b", "stone2", 4.7, 0.905, 0.009, (0.135, zb(0.135, 0.06), 0.016), (0.2, zb(0.2, 0.036), 0.05), (0.34, zb(0.34, 0.05), 0.038), (0.46, zb(0.46, 0.07), 0.02), (0.54, zb(0.54, 0.084), 0.006))
    lens_f(p, "sleeper-shade", "rack", "wood2", 1.2, 0.857, 0.008, (0.008, 0.43, 0.02), (0.022, 0.34, 0.12), (0.045, 0.37, 0.095), (0.064, 0.43, 0.035))
    top(p, "ridge-top-shade", "rack", [(0.6, -0.06), (0.84, -0.058, K), (0.842, 0.03), (0.82, -0.01), (0.72, -0.036)], "wood2", 6.2, 0.84, 0.012)
    top(p, "stock-b-top", "stack-b", [(0.7, zb(0.711, -0.088)), (0.888, zb(0.711, -0.086), K), (0.89, zb(0.711, 0.05)), (0.862, zb(0.711, -0.02)), (0.79, zb(0.711, -0.06))], "stone2", 4.7, 0.711, 0.014)
    for i, x in enumerate((0.18, 0.72)):
        s.pencil(P_, f"slots-{i + 1}", "stack-b", [(x, zb(0.711, -0.09)), (x - 0.004, zb(0.711, 0.0)), (x, zb(0.711, 0.09))], 4.8)
    back(p, "stock-b-back", [(0.3, 0.03), (0.88, 0.024, K), (0.884, 0.22), (0.86, 0.4), (0.82, 0.2), (0.62, 0.09)], "stone2", 0.012)
    grounds(s, [(-0.07, 0.0), (0.4, 0.01), (0.99, 0.0), (1.06, -0.024), (0.5, -0.05), (-0.03, -0.035)],
            [(-0.55, 0.0), (0.0, 0.01), (0.57, 0.0), (0.64, -0.024), (0.1, -0.05), (-0.5, -0.035)],
            [(0.94, 0.3), (0.95, -0.2), (0.945, -0.51), (0.5, -0.52), (0.7, -0.58), (1.02, -0.56), (1.05, -0.2), (1.02, 0.2)])


def s200(p):
    s = p.s
    for k, x in (("a", 0.1), ("b", 0.8)):
        body(p, f"trestle-{k}", "rack", "wood", (1, 1, 1), (x, 0.0, 0.0, 0.054, 0.48, 8), (x + 0.004, 0.07, 0.005, 0.057, 0.478, 8), (x, 0.11, 0.0, 0.054, 0.2, 8), (x - 0.004, 0.45, 0.004, 0.052, 0.115, 8), (x, 0.775, 0.0, 0.054, 0.066, 8), views=EP if k == "a" else ALL)
    body(p, "ridge", "rack", "wood", (2, 2.6, 6), (0.45, 0.77, 0.0, 0.4, 0.07, 7), (0.457, 0.806, 0.004, 0.405, 0.073, 7), (0.447, 0.84, 0.0, 0.397, 0.07, 7), role="texture")
    body(p, "rail-near", "rack", "warm", (7.2, 0, 1.2), (0.45, 0.0, -0.39, 0.3, 0.036, 5), (0.456, 0.045, -0.393, 0.304, 0.038, 5), (0.45, 0.085, -0.39, 0.3, 0.036, 5), views=EP, role="texture")
    body(p, "rail-far", "rack", "warm", (0, 0, 1.2), (0.45, 0.0, 0.39, 0.3, 0.036, 5), (0.444, 0.045, 0.393, 0.304, 0.038, 5), (0.45, 0.085, 0.39, 0.3, 0.036, 5), views=(P_,), role="texture")
    pack_a = [(0.45, 0.104, za(0.104), 0.45, 0.08, 9), (0.453, 0.4, za(0.4, 0.004), 0.452, 0.083, 9), (0.45, 0.708, za(0.708), 0.45, 0.08, 9)]
    pack_b = [(0.45, 0.106, zb(0.106), 0.45, 0.1, 9), (0.447, 0.42, zb(0.42, -0.004), 0.452, 0.103, 9), (0.45, 0.711, zb(0.711), 0.45, 0.1, 9)]
    under(p, "stock-a-paper", "stack-a", (E_,), (3.9, 0, 0), *pack_a)
    body(p, "stock-a", "stack-a", "stone", (4, 4, 4), *pack_a)
    body(p, "stock-b", "stack-b", "stone", (0, 4, 4), *pack_b, views=FP)
    plate = [(0.45, 0.122, zs(0.122, -0.012), 0.45, 0.03, 8), (0.455, 0.42, zs(0.42, -0.009), 0.453, 0.032, 8), (0.45, 0.722, zs(0.722, -0.012), 0.45, 0.03, 8)]
    under(p, "slab-paper", "slab", (P_,), (0, 0, 4.9), *plate)
    body(p, "slab", "slab", "stone", (0, 5, 5), *plate, views=FP, role="texture")
    face(p, "slab-face", [(0.006, -0.297, K), (0.45, -0.308), (0.894, -0.299, K), (0.906, 0.0), (0.895, 0.298, K), (0.42, 0.308), (0.005, 0.298, K), (-0.006, 0.03)], "stone", 6, role="body", paper=True,
         holes=[[(0.31, -0.092, K), (0.594, -0.1, K), (0.604, 0.094, K), (0.3, 0.1, K)]])
    face(p, "face-touch", [(0.76, -0.265), (0.87, -0.268, K), (0.876, 0.0), (0.866, 0.22), (0.83, 0.1), (0.8, -0.08), (0.74, -0.2)], "stone2", 6.3, 0.02)
    face(p, "soiling", [(0.08, 0.27), (0.2, 0.275), (0.17, 0.1), (0.13, -0.06), (0.1, 0.08)], "soil", 6.2, 0.012)
    p.add(cut("sign-ghost", "slab", TS, "paper", [(0.31, -0.092), (0.594, -0.1), (0.604, 0.094), (0.3, 0.1)], "xy", -0.047, -0.03, role="texture", tone=.95))
    lens_e(p, "ridge-shade", "rack", "wood2", 2.2, -0.084, 0.016, (0.778, 0.79, 0.04), (0.792, 0.72, 0.12), (0.81, 0.74, 0.1), (0.828, 0.79, 0.03))
    lens_f(p, "stock-b-shade", "stack-b", "stone2", 4.7, 0.908, 0.012, (0.14, zb(0.14, 0.05), 0.02), (0.22, zb(0.22, 0.03), 0.058), (0.36, zb(0.36, 0.05), 0.04), (0.5, zb(0.5, 0.076), 0.014))
    lens_f(p, "trestle-shade", "rack", "wood2", 1.2, 0.862, 0.012, (0.012, 0.42, 0.03), (0.03, 0.36, 0.1), (0.055, 0.4, 0.07), (0.076, 0.44, 0.02))
    top(p, "stock-b-top", "stack-b", [(0.66, zb(0.711, -0.08)), (0.88, zb(0.711, -0.078), K), (0.884, zb(0.711, 0.06)), (0.84, zb(0.711, -0.01)), (0.76, zb(0.711, -0.05))], "stone2", 4.7, 0.711, 0.03)
    top(p, "ridge-top-shade", "rack", [(0.66, -0.055), (0.834, -0.05, K), (0.838, 0.04), (0.8, 0.0), (0.74, -0.03)], "wood2", 6.2, 0.84, 0.02)
    back(p, "stock-b-back", [(0.2, 0.04), (0.6, 0.03), (0.872, 0.036, K), (0.876, 0.2), (0.78, 0.14), (0.5, 0.11)], "stone2", 0.02)
    grounds(s, [(-0.09, 0.0), (0.45, 0.02), (1.0, 0.0), (1.1, -0.05), (0.5, -0.1), (-0.04, -0.06)],
            [(-0.57, 0.0), (0.0, 0.02), (0.58, 0.0), (0.68, -0.05), (0.1, -0.1), (-0.52, -0.06)],
            [(0.96, 0.25), (0.97, -0.25), (0.96, -0.53), (0.5, -0.54), (0.75, -0.64), (1.06, -0.6), (1.1, -0.2), (1.05, 0.2)])


def s500(p):
    s = p.s
    for k, x in (("a", 0.1), ("b", 0.8)):
        rings = [(x, 0.0, 0.0, 0.075, 0.48, 6), (x + 0.006, 0.08, 0.006, 0.078, 0.47, 6), (x, 0.16, 0.0, 0.075, 0.2, 6), (x, 0.78, 0.0, 0.075, 0.075, 6)]
        if k == "b": body(p, f"trestle-{k}", "rack", "wood", 1, *rings, views=(F_,), solid=False)
        body(p, f"trestle-{k}", "rack", "wood", 1, *rings, views=EP, role="texture")
    body(p, "ridge", "rack", "wood", (2, 2.6, 6), (0.45, 0.7, 0.0, 0.4, 0.075, 6), (0.46, 0.77, 0.006, 0.405, 0.08, 6), (0.445, 0.84, 0.0, 0.395, 0.075, 6), role="texture")
    pack_a = [(0.45, 0.1, za(0.1), 0.45, 0.085, 7), (0.455, 0.4, za(0.4, 0.006), 0.453, 0.09, 7), (0.45, 0.708, za(0.708), 0.45, 0.085, 7)]
    pack_b = [(0.45, 0.1, zb(0.1), 0.45, 0.1, 7), (0.446, 0.42, zb(0.42, -0.006), 0.453, 0.106, 7), (0.45, 0.711, zb(0.711), 0.45, 0.1, 7)]
    under(p, "stock-a-paper", "stack-a", (E_,), (3.9, 0, 0), *pack_a)
    body(p, "stock-a", "stack-a", "stone", (4, 4, 4), *pack_a, role="texture")
    body(p, "stock-b", "stack-b", "stone", (0, 4, 4), *pack_b, views=(P_,))
    body(p, "stock-b", "stack-b", "stone", (0, 4, 4), *pack_b, views=(F_,), solid=False, role="texture")
    plate = [(0.45, 0.12, zs(0.12, -0.03), 0.45, 0.04, 6), (0.46, 0.42, zs(0.42, -0.026), 0.454, 0.043, 6), (0.45, 0.722, zs(0.722, -0.03), 0.45, 0.04, 6)]
    under(p, "slab-paper", "slab", (P_,), (0, 0, 4.9), *plate)
    body(p, "slab", "slab", "stone", (0, 5, 5), *plate, views=FP, role="texture")
    face(p, "slab-face", [(0.008, -0.296, K), (0.45, -0.312), (0.892, -0.298, K), (0.908, 0.0), (0.894, 0.297, K), (0.42, 0.312), (0.006, 0.296, K), (-0.008, 0.03)], "stone", 6, role="body", paper=True)
    face(p, "face-drop", [(0.5, -0.24), (0.84, -0.236, K), (0.85, 0.06), (0.79, -0.04), (0.68, -0.16)], "stone2", 6.3, 0.05)
    top(p, "stock-b-drop", "stack-b", [(0.56, zb(0.711, -0.07)), (0.86, zb(0.711, -0.066), K), (0.87, zb(0.711, 0.07)), (0.8, zb(0.711, 0.0)), (0.7, zb(0.711, -0.04))], "stone2", 4.7, 0.711, 0.07)
    lens_f(p, "trestle-drop", "rack", "wood2", 1.2, 0.89, 0.02, (0.02, 0.4, 0.04), (0.06, 0.34, 0.12), (0.12, 0.33, 0.08), (0.16, 0.3, 0.03))
    back(p, "stock-b-back", [(0.4, 0.06), (0.85, 0.05, K), (0.86, 0.34), (0.76, 0.2)], "stone2", 0.04)
    grounds(s, [(-0.12, 0.0), (0.45, 0.04), (1.02, 0.0), (1.2, -0.1), (0.5, -0.2), (-0.05, -0.12)],
            [(-0.6, 0.0), (0.0, 0.04), (0.6, 0.0), (0.76, -0.1), (0.1, -0.2), (-0.54, -0.12)],
            [(1.0, 0.2), (1.02, -0.56), (0.5, -0.58), (0.8, -0.76), (1.2, -0.66), (1.16, 0.1)])


SHEETS = [
    (50, s50,
     [("The rack as built, form by form: two sleepers with seat wedges, four leaning posts, ridge and two sienna base rails; each pack one pale ochre wash with its joints as neutral brush lines; the offered slab with granulation, the sign ghost as bare paper under a dirt rim, four drill holes, five soiling streaks, the chipped corner, an ochre touch low right and three bedding strokes in pencil.", "Der Bock wie gebaut, Form für Form: zwei Schwellen mit Sitzkeilen, vier geneigte Pfosten, First und zwei Fussriegel in Siena; jedes Paket eine helle Ockerlavierung mit seinen Fugen als neutrale Pinsellinien; die angebotene Platte mit Granulation, der Schildschatten als blankes Papier unter einem Schmutzrand, vier Bohrlöcher, fünf Schmutzfahnen, die abgeplatzte Ecke, ein Ockertupfer unten rechts und drei Lagerstriche in Bleistift."),
      ("True sizes; joints painted 14 mm wide instead of 12 mm, drill holes 17 mm instead of 14 mm.", "Wahre Masse; Fugen 14 mm breit gemalt statt 12 mm, Bohrlöcher 17 mm statt 14 mm."),
      ("Slabs and laths of a pack are one wash, the laths are the joints; the anchor slots of the stock are two pencil strokes across each pack, those of the offered slab two neutral dashes; the far pack is left out of the side view, which the near pack covers.", "Platten und Leisten eines Pakets sind eine Lavierung, die Leisten sind die Fugen; die Ankerschlitze des Lagers sind zwei Bleistiftstriche über jedes Paket, die der angebotenen Platte zwei neutrale Striche; das hintere Paket fehlt in der Seitenansicht, die das vordere verdeckt."),
      ("Sawn back of the offered slab as a body of its own, slots in the bottom edges, pores.", "Gesägte Rückseite der angebotenen Platte als eigener Körper, Schlitze in den Unterkanten, Poren.")],
     [("Soft timber bodies for sleepers, wedges, posts, ridge and rails; each pack one leaning body with its joints as thin dark sheets standing 4 mm out of the ends and the top; the offered slab with the ochre touch as a 6 mm proud plate cut from the outline of the glaze, the paper ghost, the dirt rim, two streaks and four hole beads.", "Weiche Holzkörper für Schwellen, Keile, Pfosten, First und Riegel; jedes Paket ein geneigter Körper mit seinen Fugen als dünne dunkle Scheiben, die 4 mm aus den Enden und der Oberseite stehen; die angebotene Platte mit dem Ockertupfer als 6 mm vorstehende Platte nach dem Umriss der Lasur, dem Papierschatten, dem Schmutzrand, zwei Fahnen und vier Lochperlen."),
      ("Slab 31 mm, joints 14 mm, touches 3 to 6 mm proud.", "Platte 31 mm, Fugen 14 mm, Tupfer 3 bis 6 mm vorstehend."),
      ("The chipped corner is only painted; the packs have level instead of tilted ends.", "Die abgeplatzte Ecke ist nur gemalt; die Pakete haben waagrechte statt geneigte Enden."),
      ("Ground wash, bedding strokes, slot strokes (paint and pencil on the paper).", "Bodenlavierung, Lagerstriche, Schlitzstriche (Farbe und Bleistift auf dem Papier).")]),
    (100, s100,
     [("Wedges merge into the sleepers, posts and rails lose their line; each pack one wash with two wide joints; the face keeps the ghost, the dirt rim, the four holes, two streaks and a narrower touch; one bedding stroke and the chip as a pencil arc.", "Die Keile gehen in den Schwellen auf, Pfosten und Riegel verlieren ihre Linie; jedes Paket eine Lavierung mit zwei breiten Fugen; die Fläche behält den Schatten, den Schmutzrand, die vier Löcher, zwei Fahnen und einen schmaleren Tupfer; ein Lagerstrich und die Abplatzung als Bleistiftbogen."),
      ("Joints painted 30 mm wide, two per pack instead of three and four; holes 30 mm; posts 90 mm.", "Fugen 30 mm breit gemalt, zwei je Paket statt drei und vier; Löcher 30 mm; Pfosten 90 mm."),
      ("Sleeper and wedges are one stepped body; slot strokes only on the far pack.", "Schwelle und Keile sind ein gestufter Körper; Schlitzstriche nur am hinteren Paket."),
      ("Three streaks, end grain of the left sleeper, slots of the offered slab, warm remnant on the sleeper.", "Drei Fahnen, Hirnholz der linken Schwelle, Schlitze der angebotenen Platte, warmer Rest an der Schwelle.")],
     [("Stepped sleepers, four posts, ridge, rails; two leaning packs with two joint sheets each; the slab with a 12 mm proud ochre plate, ghost, rim, two streaks and four beads.", "Gestufte Schwellen, vier Pfosten, First, Riegel; zwei geneigte Pakete mit je zwei Fugenscheiben; die Platte mit einer 12 mm vorstehenden Ockerplatte, Schatten, Rand, zwei Fahnen und vier Perlen."),
      ("Slab 35 mm, joints 30 mm, touches 6 to 12 mm proud.", "Platte 35 mm, Fugen 30 mm, Tupfer 6 bis 12 mm vorstehend."),
      ("The chip is left to the pencil of the drawing.", "Die Abplatzung bleibt dem Bleistift der Zeichnung."),
      ("Ground wash, pencil strokes.", "Bodenlavierung, Bleistiftstriche.")]),
    (200, s200,
     [("One wash per mass: each trestle one solid A, the ridge and the rails without a line, two packs, the slab face with the ghost as the one paper light, one loose ochre touch and one soiling streak.", "Eine Lavierung je Masse: jeder Bock ein volles A, First und Riegel ohne Linie, zwei Pakete, die Plattenfläche mit dem Schatten als einzigem Papierlicht, ein lockerer Ockertupfer und eine Schmutzfahne."),
      ("Slab painted 60 mm thick (0.3 mm on paper), trestles 108 mm.", "Platte 60 mm dick gemalt (0,3 mm auf dem Papier), Böcke 108 mm."),
      ("Sleeper, wedges and both posts of a trestle are one body; the joints are gone.", "Schwelle, Keile und beide Pfosten eines Bocks sind ein Körper; die Fugen entfallen."),
      ("Drill holes, dirt rim, chip, slots, pencil.", "Bohrlöcher, Schmutzrand, Abplatzung, Schlitze, Bleistift.")],
     [("Two A trestles, ridge, rails, two leaning packs, the slab with a 20 mm proud ochre plate, the paper ghost and one streak; shade plates on the far pack and the ridge.", "Zwei A-Böcke, First, Riegel, zwei geneigte Pakete, die Platte mit einer 20 mm vorstehenden Ockerplatte, dem Papierschatten und einer Fahne; Schattenplatten auf dem hinteren Paket und dem First."),
      ("Slab 62 mm, touches 12 to 40 mm proud.", "Platte 62 mm, Tupfer 12 bis 40 mm vorstehend."),
      ("Each trestle is one loft that narrows from the sleeper to the ridge.", "Jeder Bock ist ein Loft, der sich von der Schwelle zum First verjüngt."),
      ("Ground wash.", "Bodenlavierung.")]),
    (500, s500,
     [("The sign of the rack: the pale slab face as the one shape in pencil with an ochre drop low right, trestles and ridge as grey blots behind it; in front the A of the trestle in pencil with the packs as two ochre blots, in plan the far pack.", "Das Zeichen des Bocks: die helle Plattenfläche als einzige Form in Bleistift mit einem Ockertropfen unten rechts, Böcke und First als graue Flecken dahinter; von vorn das A des Bocks in Bleistift mit den Paketen als zwei Ockerflecken, im Grundriss das hintere Paket."),
      ("Trestles and ridge 150 mm, slab 80 mm.", "Böcke und First 150 mm, Platte 80 mm."),
      ("Rails merge into the trestles; the offered slab is one stroke before the near pack.", "Die Riegel gehen in den Böcken auf; die angebotene Platte ist ein Strich vor dem vorderen Paket."),
      ("Ghost, streaks, joints, every pencil detail.", "Schatten, Fahnen, Fugen, jedes Bleistiftdetail.")],
     [("Two trestles, the ridge, two packs and the slab as a body on its own bone with the ochre drop as a 50 mm proud plate; a 90 mm ochre plate on the far pack and a neutral drop on the trestle end.", "Zwei Böcke, der First, zwei Pakete und die Platte als Körper an ihrem eigenen Knochen mit dem Ockertropfen als 50 mm vorstehende Platte; eine 90 mm starke Ockerplatte auf dem hinteren Paket und ein neutraler Tropfen am Bockende."),
      ("Slab 83 mm, ridge 140 mm high.", "Platte 83 mm, First 140 mm hoch."),
      ("Slab and near pack share the pale ochre; only the drop plate tells them apart.", "Platte und vorderes Paket teilen das helle Ocker; nur die Tropfenplatte trennt sie."),
      ("Rails, ground wash.", "Riegel, Bodenlavierung.")]),
]
only = [int(a) for a in sys.argv[1:]]
for scale, artist, drawn, modelled in SHEETS:
    if only and scale not in only: continue
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
