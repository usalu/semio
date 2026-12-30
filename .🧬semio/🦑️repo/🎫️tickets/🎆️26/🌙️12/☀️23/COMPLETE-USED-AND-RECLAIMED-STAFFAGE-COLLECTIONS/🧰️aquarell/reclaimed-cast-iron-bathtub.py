"""🛁 Aquarell sheets of the reclaimed cast-iron bathtub (🧱️components/reclaimed-cast-iron-bathtub): four scales, each drawn for itself."""
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, ALL, text, soft, cut
from garden import Garden, orient

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🧱️components/reclaimed-cast-iron-bathtub", "yard"
EN, PAINT, RUST, BRASS, SW = "cast-iron-enamelled", "cast-iron-painted", "cast-iron-rusted", "brass-tarnished", "softwood"
INK = {
    "enamel": (EN, "paper", .95), "blue": (EN, "shadow-blue", .7), "blue2": (EN, "shadow-blue", .6), "flake": (RUST, "burnt-sienna", .65), "run": (RUST, "burnt-sienna-pale", .85), "chip": (RUST, "neutral-tint", .55),
    "iron": (PAINT, "neutral-tint-pale", .85), "iron2": (PAINT, "neutral-tint", .6), "core": (PAINT, "sepia", .5),
    "brass": (BRASS, "yellow-ochre", .7), "brass2": (BRASS, "burnt-sienna", .65), "verdigris": (BRASS, "sap-green", .7),
    "grey": (SW, "neutral-tint-pale", .85), "grey2": (SW, "neutral-tint", .65), "warm": (SW, "burnt-sienna-pale", .85), "moss": (SW, "sap-green", .7),
    "crate": (SW, "yellow-ochre-pale", .88), "crate2": (SW, "yellow-ochre", .68), "pencil": (EN, "graphite", .35), "pencil-wood": (SW, "graphite", .35),
}
NOTES = text(
    "Reclaimed cast-iron roll-top bath stored upside down on two weathered bearers, its four claw feet in a crate beside it, painted wet: the bath is bare paper inside a swaying pencil line with shadow-blue where the wall turns away and under the roll, "
    "the rust under the flaking cream paint shows as sienna blooms with runs, the brass waste stands up as an ochre stroke, the feet are neutral-tint drops shimmering through the ochre slats of the crate, the bearers greyed timber.",
    "Wiederverwendete gusseiserne Wanne mit Wulstrand, kopfüber auf zwei verwitterten Kanthölzern gelagert, ihre vier Klauenfüsse in einer Kiste daneben, nass gemalt: die Wanne ist blankes Papier in einer schwankenden Bleistiftlinie "
    "mit Schattenblau, wo die Wand sich abwendet, und unter dem Wulst, der Rost unter der abblätternden cremefarbenen Farbe zeigt sich als Sienablüten mit Läufen, der Messingablauf steht als Ockerstrich nach oben, "
    "die Füsse sind Tropfen in Neutraltinte, die durch die ockerfarbenen Latten der Kiste schimmern, die Kanthölzer vergrautes Holz.")


def hide(p, view, *ids):
    """🙈 Takes bodies out of the one view in which another part covers them completely."""
    p.s.views[view] = [shape for shape in p.s.views[view] if shape["id"] not in ids]


def along(p, id, bone, ink, z, sections, **more):
    """🫧 A soft body running along u: sections (u, v, w, half v, half w[, exponent]), the same in drawing and model."""
    material, swatch, tone = INK[ink]
    p.soft(id, bone, sections, swatch, material, tone, z, **{"flow": 2, "cap": (0.003, 0.003), **more})


def rise(p, id, bone, ink, z, rings, line=True, views=ALL, solid=True, flow=0):
    """🏺 A soft body through level rings placed in the world (x, y, z, half x, half z[, exponent]), carried into the frame of its bone so that it turns with it."""
    material, swatch, tone = INK[ink]
    role = "body" if line else "texture"
    frame = p.s.bones[bone]["frame"]
    turn = orient([[frame[a][0], -frame[a][2], frame[a][1]] for a in "uvw"])
    sections = [(*p.local(bone, q[:3]), *q[3:]) for q in rings]
    if flow: sections = [(q[1], q[0], *q[2:]) for q in board.flowing([(q[1], q[0], *q[2:]) for q in sections], flow)]
    if views: p._loft(id, bone, sections, turn, swatch, tone, z, role, views)
    if solid: p.add(soft(id, bone, material, swatch, sections, rot=turn, role=role, tone=tone))


def brush(p, id, bone, ink, z, points, line=True, role="body", **more):
    """🖌️ One brush line through bone-frame points (u, v, w, half thickness in the plane of the path, half width across it)."""
    material, swatch, tone = INK[ink]
    p.tube(id, bone, points, swatch, material, tone, z, line=line, role=role, tips=False, **more)


def mark(p, id, bone, z, points, ink="pencil", views=(E_,), thick=0.003):
    """✏️ A pencil stroke through world points (x, y, z)."""
    brush(p, id, bone, ink, z, [(*p.local(bone, q), thick, thick) for q in points], role="detail", views=views)


def smooth(points, steps=3):
    """🌊 The placed points of a brush line with `steps` more laid between each pair by the spline."""
    return board.flowing(list(points), steps)


def oval(centre, head, tap, half, sway, count=72):
    """🥚 A hand-swayed slipper oval in the plane of the rim (u, w): one hand factor per station, blended smoothly between the stations, the head end longer or shorter than the tap end."""
    out = []
    for i in range(count):
        t = i / count * len(sway)
        f = (1 - math.cos(math.pi * (t % 1))) / 2
        k = sway[int(t)] * (1 - f) + sway[(int(t) + 1) % len(sway)] * f
        c, s = math.cos(2 * math.pi * i / count), math.sin(2 * math.pi * i / count)
        out.append((centre + (tap if c > 0 else head) * k * math.copysign(abs(c) ** 0.667, c), half * k * math.copysign(abs(s) ** 0.667, s)))
    return out


def shell(p, rim, shrink, wall, low, high, radius, band=None, line=True):
    """🧊 The hollow bath of the model: bottom plate, a wall ring narrowing from the rim to the bottom, the roll as one closed brush line, the shadow under the roll as a second one."""
    centre, head, tap, half, sway = rim
    outer = oval(centre, head - radius, tap - radius, half - radius, sway)
    inner = oval(centre, head - radius - wall, tap - radius - wall, half - radius - wall, sway)
    p.add(cut("wall", "tub", EN, "paper", [(w, u) for u, w in outer], "zx", low, high, tone=.95, holes=[[(w, u) for u, w in inner]], taperTo=[shrink, 1.0]))
    long, wide = (head + tap) / 2 - radius, half - radius
    rise(p, "bottom", "tub", "enamel", 0, [(0.85 - centre, 0.57 - low - 0.004, 0, long * shrink * 1.01, wide * shrink * 1.01, 3), (0.85 - centre - 0.01, 0.57, 0, long * shrink * 0.83, wide * shrink * 0.74, 3)], views=())
    ring = oval(centre, head - radius, tap - radius, half - radius, sway)
    brush(p, "roll", "tub", "enamel", 2.3, [(u, 0.47 - radius, w, radius, radius) for u, w in ring + ring[:1]], line=line)
    if band:
        ring = oval(centre, head - band[0], tap - band[0], half - band[0], sway)
        brush(p, "roll-shadow", "tub", "blue", 2.1, [(u, band[1], w, band[2], band[2]) for u, w in ring + ring[:1]], line=False)


def foot(p, name, sections, ball, views):
    """🦶 One claw foot along its own bone: seat, knee, ankle and ball, with a darker touch on the ball."""
    along(p, f"foot-{name}", f"foot-{name}", "iron", (3.1, 3.1, 1.5), sections, views=views, flow=1, cap=(0.004, 0.008))
    if ball:
        p.dot(f"ball-{name}", f"foot-{name}", ball[:3], ball[3], "neutral-tint", PAINT, .6, (3.15, 3.15, 1.55), views=views)


def s50(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-1.05, 0.0), (-0.5, 0.008), (0.2, 0.004), (0.9, 0.009), (1.5, 0.0), (1.56, -0.018), (0.9, -0.03), (0.1, -0.026), (-0.6, -0.031), (-1.0, -0.02)])
    s.ground(F_, "ground", ROOT, [(-0.45, 0.0), (-0.1, 0.008), (0.2, 0.004), (0.45, 0.0), (0.5, -0.018), (0.15, -0.03), (-0.2, -0.026), (-0.41, -0.02)])
    s.ground(P_, "ground", ROOT, [(-0.7, -0.4), (0.0, -0.415), (0.8, -0.395), (1.41, -0.38), (1.43, 0.0), (1.44, 0.36), (1.49, 0.1), (1.51, -0.38), (1.42, -0.47), (0.7, -0.5), (-0.1, -0.49), (-0.65, -0.46)])
    for k, sway in (("l", 0.004), ("r", -0.003)):
        along(p, f"bearer-{k}", f"bearer-{k}", "grey", 1, [(0.0, 0.0, 0.0, 0.049, 0.05, 6), (0.6, sway / 2, 0.003, 0.05 + sway / 2, 0.05, 6), (1.2, -sway / 2, -0.002, 0.05 - sway / 2, 0.05, 6), (1.8, sway / 2, 0.002, 0.05 + sway / 2, 0.05, 6), (2.35, 0.0, 0.0, 0.049, 0.05, 6)])
        rise(p, f"bearer-end-{k}", f"bearer-{k}", "grey2", 1.1, [(1.398, 0.008, 0.31 if k == "l" else -0.31, 0.007, 0.042, 4), (1.4, 0.05, 0.31 if k == "l" else -0.31, 0.008, 0.044, 4), (1.398, 0.092, 0.31 if k == "l" else -0.31, 0.007, 0.042, 4)], line=False)
    along(p, "bearer-warm", "bearer-r", "warm", 1.05, [(0.5, -0.03, 0.0, 0.01, 0.01), (0.9, -0.028, 0.0, 0.018, 0.01), (1.4, -0.03, 0.0, 0.015, 0.01), (1.75, -0.032, 0.0, 0.008, 0.01)], line=False, views=(E_,), solid=False)
    along(p, "bearer-touch", "bearer-r", "grey2", 1.1, [(1.7, -0.022, 0.0, 0.008, 0.01), (1.95, -0.02, 0.0, 0.022, 0.01), (2.2, -0.022, 0.0, 0.024, 0.01), (2.33, -0.02, 0.0, 0.02, 0.01)], line=False, views=(E_,), solid=False)
    rise(p, "moss", "bearer-r", "moss", 1.15, [(-0.83, 0.088, -0.31, 0.03, 0.03), (-0.82, 0.1, -0.31, 0.06, 0.04), (-0.8, 0.108, -0.31, 0.035, 0.03)], line=False)
    hide(p, E_, "bearer-l", "bearer-end-l")
    mark(p, "bearer-grain", "bearer-r", 1.2, [(-0.5, 0.06, -0.36), (-0.3, 0.068, -0.36), (-0.12, 0.058, -0.36)], ink="pencil-wood")
    mark(p, "bearer-check", "bearer-r", 1.2, [(0.55, 0.04, -0.36), (0.72, 0.046, -0.36), (0.86, 0.04, -0.36)], ink="pencil-wood")

    rise(p, "tub", "tub", "enamel", 2, [(0.0, 0.142, 0, 0.822, 0.348, 3), (0.004, 0.2, 0, 0.812, 0.345, 3), (0.006, 0.28, 0, 0.803, 0.341, 3), (-0.012, 0.41, 0, 0.754, 0.326, 3), (-0.045, 0.51, 0, 0.682, 0.3, 3), (-0.062, 0.54, 0, 0.645, 0.283, 3), (-0.075, 0.558, 0, 0.605, 0.26, 3), (-0.09, 0.57, 0, 0.53, 0.205, 3)], solid=False, flow=3)
    shell(p, (0.85, 0.85, 0.85, 0.375, (1.0, 1.004, 1.0, 0.997, 1.0, 1.003, 1.0, 0.996, 1.0, 1.004, 1.0, 0.997, 1.0, 1.003, 1.0, 0.996, 1.0, 1.003, 1.0, 0.997)), 0.79, 0.022, 0.03, 0.428, 0.028, band=(0.035, 0.405, 0.014))
    arris = oval(0.91, 0.64, 0.63, 0.28, (1.0, 1.004, 1.0, 0.996, 1.0, 1.003, 1.0, 0.997, 1.0, 1.004, 1.0, 0.996, 1.0, 1.003, 1.0, 0.997))
    brush(p, "arris", "tub", "pencil", 2.6, [(u, 0.03, w, 0.003, 0.003) for u, w in arris + arris[:1]], role="detail")
    rise(p, "shade", "tub", "blue", 2.2, [(0.62, 0.17, 0, 0.08, 0.04), (0.54, 0.22, 0, 0.24, 0.05), (0.5, 0.3, 0, 0.275, 0.05), (0.44, 0.4, 0, 0.26, 0.05), (0.36, 0.48, 0, 0.2, 0.05), (0.27, 0.535, 0, 0.07, 0.04)], line=False, views=(E_,), solid=False, flow=4)
    rise(p, "shade-core", "tub", "blue2", 2.25, [(0.68, 0.19, 0, 0.03, 0.04), (0.65, 0.26, 0, 0.1, 0.04), (0.6, 0.35, 0, 0.11, 0.04), (0.53, 0.44, 0, 0.07, 0.04), (0.47, 0.5, 0, 0.02, 0.03)], line=False, views=(E_,), solid=False, flow=4)
    rise(p, "shade-front", "tub", "blue", 2.2, [(0.0, 0.18, 0.22, 0.1, 0.04), (0.0, 0.26, 0.18, 0.1, 0.125), (0.0, 0.36, 0.15, 0.1, 0.135), (0.0, 0.45, 0.11, 0.1, 0.11), (0.0, 0.53, 0.08, 0.1, 0.04)], line=False, views=(F_,), solid=False, flow=4)
    brush(p, "shade-plan", "tub", "blue", 2.2, smooth([(0.47, 0.25, -0.285, 0.012, 0.01), (0.3, 0.25, -0.262, 0.04, 0.01), (0.17, 0.25, -0.2, 0.055, 0.01), (0.1, 0.25, -0.1, 0.05, 0.01), (0.085, 0.25, 0.0, 0.03, 0.01), (0.09, 0.25, 0.08, 0.01, 0.01)]), line=False, views=(P_,), solid=False)
    rise(p, "shade-shell", "tub", "blue", 0, [(0.808, 0.17, 0.05, 0.016, 0.2, 3), (0.792, 0.27, 0.06, 0.02, 0.21, 3), (0.752, 0.38, 0.06, 0.02, 0.18, 3), (0.702, 0.47, 0.05, 0.014, 0.1, 3)], line=False, views=(), flow=2)
    for k, (x, y, z, rx, ry, views) in enumerate(((-0.46, 0.37, -0.288, 0.06, 0.045, ALL), (-0.06, 0.29, -0.318, 0.045, 0.03, ALL), (0.27, 0.43, -0.296, 0.07, 0.04, ALL), (-0.2, 0.36, 0.308, 0.06, 0.04, (F_, P_)))):
        rise(p, f"flake-{k}", "tub", "flake", 2.4, [(x - 0.01, y - ry, z, rx * 0.3, 0.008), (x + 0.008, y - ry * 0.4, z, rx, 0.014), (x - 0.006, y + ry * 0.3, z, rx * 0.8, 0.014), (x + 0.01, y + ry, z, rx * 0.25, 0.008)], line=False, views=views, flow=1)
    for k, (x, y0, y1, z) in enumerate(((-0.45, 0.41, 0.52, -0.28), (0.29, 0.46, 0.54, -0.27))):
        rise(p, f"run-{k}", "tub", "run", 2.38, [(x, y0, z, 0.009, 0.006), (x + 0.004, (y0 + y1) / 2, z + 0.008, 0.007, 0.006), (x, y1, z + 0.016, 0.004, 0.005)], line=False)
    rise(p, "chip-rust", "tub", "flake", 2.42, [(0.23, 0.106, -0.362, 0.03, 0.01), (0.232, 0.12, -0.366, 0.05, 0.012), (0.23, 0.136, -0.362, 0.03, 0.01)], line=False)
    rise(p, "chip", "tub", "chip", 2.45, [(0.228, 0.112, -0.37, 0.018, 0.008), (0.23, 0.122, -0.372, 0.032, 0.01), (0.228, 0.132, -0.37, 0.018, 0.008)], line=False)
    rise(p, "waste", "tub", "brass", 2.5, [(-0.35, 0.556, 0, 0.033, 0.033), (-0.35, 0.572, 0, 0.035, 0.035), (-0.351, 0.578, 0, 0.025, 0.025), (-0.349, 0.6, 0, 0.024, 0.024), (-0.35, 0.615, 0, 0.022, 0.022)])
    rise(p, "waste-touch", "tub", "brass2", 2.55, [(-0.336, 0.574, -0.008, 0.008, 0.012), (-0.334, 0.592, -0.008, 0.011, 0.014), (-0.336, 0.61, -0.008, 0.007, 0.01)], line=False)
    p.dot("verdigris", "tub", (1.2, -0.004, -0.03), 0.009, "sap-green", BRASS, .7, 2.56)
    rise(p, "overflow", "tub", "brass", 2.5, [(-0.826, 0.182, 0, 0.012, 0.02), (-0.83, 0.21, 0, 0.014, 0.03), (-0.826, 0.238, 0, 0.012, 0.02)])
    for k, (x, z) in enumerate(((0.41, 0.2), (0.41, -0.2), (-0.48, 0.2), (-0.48, -0.2))):
        rise(p, f"lug-{k}", "tub", "enamel", 2.5, [(x, 0.556, z, 0.052, 0.054, 3), (x + 0.002, 0.572, z, 0.05, 0.05, 3), (x, 0.582, z, 0.042, 0.04, 3)], views=(E_, P_) if z < 0 else (P_,))
        p.dot(f"lug-hole-{k}", "tub", (0.85 - x, -0.013, z), 0.012, "sepia", PAINT, .5, 2.55, views=(P_,))

    rise(p, "crate-bottom", "crate", "crate", (3, 3, 1.3), [(1.14, 0.1, 0, 0.171, 0.321, 7), (1.142, 0.109, 0.002, 0.172, 0.322, 7), (1.14, 0.118, 0, 0.171, 0.321, 7)])
    for k, z in enumerate((-0.198, -0.066, 0.066, 0.198)):
        mark(p, f"board-joint-{k}", "crate", 1.35, [(0.98, 0.12, z), (1.1, 0.12, z + 0.004), (1.3, 0.12, z - 0.002)], ink="pencil-wood", views=(P_,))
    foot(p, "tap-l", [(0.0, 0.0, 0.0, 0.046, 0.048, 4), (0.014, 0.0, 0.0, 0.044, 0.046, 4), (0.042, 0.008, 0.0, 0.034, 0.036), (0.076, -0.004, 0.0, 0.021, 0.024), (0.106, 0.0, 0.0, 0.029, 0.031), (0.127, 0.0, 0.0, 0.022, 0.024)], (0.108, -0.008, 0.0, 0.019), (P_,))
    foot(p, "tap-r", [(0.0, 0.0, 0.0, 0.046, 0.048, 4), (0.014, 0.0, 0.0, 0.044, 0.046, 4), (0.04, 0.009, 0.0, 0.035, 0.036), (0.078, -0.005, 0.0, 0.021, 0.024), (0.106, 0.0, 0.0, 0.03, 0.031), (0.127, 0.0, 0.0, 0.022, 0.024)], (0.108, -0.008, 0.0, 0.019), (E_, P_))
    foot(p, "head-l", [(0.0, 0.0, 0.0, 0.046, 0.048, 4), (0.014, 0.0, 0.0, 0.044, 0.046, 4), (0.042, -0.008, 0.0, 0.034, 0.036), (0.076, 0.004, 0.0, 0.021, 0.024), (0.106, 0.0, 0.0, 0.029, 0.031), (0.127, 0.0, 0.0, 0.022, 0.024)], (0.108, 0.008, 0.0, 0.019), (F_, P_))
    foot(p, "head-r", [(0.0, 0.0, 0.0, 0.046, 0.048, 4), (0.014, 0.0, 0.0, 0.044, 0.046, 4), (0.041, -0.009, 0.0, 0.035, 0.036), (0.077, 0.005, 0.0, 0.021, 0.024), (0.106, 0.0, 0.0, 0.03, 0.031), (0.127, 0.0, 0.0, 0.022, 0.024)], (0.108, 0.008, 0.0, 0.019), ALL)
    brush(p, "claw-tap", "foot-tap-r", "pencil", 3.18, [(0.088, 0.016, -0.03, 0.003, 0.003), (0.108, 0.022, -0.03, 0.003, 0.003), (0.128, 0.012, -0.03, 0.003, 0.003)], role="detail", views=(E_,))
    brush(p, "claw-head", "foot-head-r", "pencil", 3.18, [(0.088, -0.016, -0.03, 0.003, 0.003), (0.108, -0.022, -0.03, 0.003, 0.003), (0.128, -0.012, -0.03, 0.003, 0.003)], role="detail", views=(E_,))
    for k, (x, z) in enumerate(((0.9855, -0.3045), (1.2945, -0.3045), (0.9855, 0.3045), (1.2945, 0.3045))):
        rise(p, f"post-{k}", "crate", "crate", 3.2, [(x, 0.118, z, 0.0175, 0.0175, 5), (x + 0.002, 0.23, z, 0.018, 0.0175, 5), (x, 0.35, z, 0.0175, 0.0175, 5)], views=(ALL if k == 1 else (E_, P_)) if z < 0 else ((F_, P_) if k == 3 else (P_,)))
    for row, v in enumerate((0.035, 0.125, 0.215)):
        for side, w in (("right", -0.331), ("left", 0.331)):
            along(p, f"slat-{side}-{row}", "crate", "crate", 3.3, [(0.018, v, w, 0.034, 0.011, 5), (0.19, v + 0.003 * (row - 1), w, 0.036, 0.011, 5), (0.362, v, w, 0.034, 0.011, 5)], line=row == 2, flow=0, cap=(0, 0), views=((E_, P_) if row == 2 else (E_,)) if w < 0 else ((P_,) if row == 2 else ()))
        for side, u in (("front", 0.371), ("back", 0.009)):
            brush(p, f"slat-{side}-{row}", "crate", "crate", 3.3, [(u, v, -0.34, 0.011, 0.034, 5), (u + 0.002, v + 0.003 * (1 - row), 0.0, 0.011, 0.036, 5), (u, v, 0.34, 0.011, 0.034, 5)], line=row == 2, views=((F_, P_) if row == 2 else (F_,)) if side == "front" else ((P_,) if row == 2 else ()))
    along(p, "slat-touch", "crate", "crate2", 3.4, [(0.16, 0.03, -0.344, 0.01, 0.004), (0.25, 0.032, -0.344, 0.024, 0.005), (0.355, 0.03, -0.344, 0.026, 0.004)], line=False, views=(E_,), flow=0)
    brush(p, "slat-touch-front", "crate", "crate2", 3.4, [(0.384, 0.03, 0.06, 0.004, 0.01), (0.384, 0.032, 0.2, 0.005, 0.024), (0.384, 0.03, 0.33, 0.004, 0.026)], line=False, views=(F_,))
    mark(p, "nail-0", "crate", 3.5, [(0.98, 0.31, -0.345), (0.992, 0.318, -0.345)], ink="pencil-wood")
    mark(p, "nail-1", "crate", 3.5, [(1.288, 0.22, -0.345), (1.3, 0.228, -0.345)], ink="pencil-wood")
    mark(p, "slat-grain", "crate", 3.5, [(1.05, 0.31, -0.345), (1.14, 0.322, -0.345), (1.24, 0.312, -0.345)], ink="pencil-wood")


def s100(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-1.05, 0.0), (-0.3, 0.014), (0.7, 0.006), (1.5, 0.0), (1.58, -0.03), (0.6, -0.055), (-0.4, -0.048), (-1.0, -0.03)])
    s.ground(F_, "ground", ROOT, [(-0.45, 0.0), (0.0, 0.014), (0.45, 0.0), (0.52, -0.03), (0.0, -0.055), (-0.41, -0.035)])
    s.ground(P_, "ground", ROOT, [(-0.7, -0.4), (0.4, -0.42), (1.41, -0.39), (1.44, 0.0), (1.45, 0.36), (1.54, 0.1), (1.56, -0.4), (1.4, -0.5), (0.4, -0.53), (-0.6, -0.48)])
    for k, sway in (("l", 0.006), ("r", -0.005)):
        along(p, f"bearer-{k}", f"bearer-{k}", "grey", 1, [(0.0, 0.0, 0.0, 0.049, 0.05, 5), (0.9, sway / 2, 0.004, 0.05 + sway / 2, 0.05, 5), (1.7, -sway / 2, -0.003, 0.05 - sway / 2, 0.05, 5), (2.35, 0.0, 0.0, 0.049, 0.05, 5)])
        rise(p, f"bearer-end-{k}", f"bearer-{k}", "grey2", 1.1, [(1.396, 0.008, 0.31 if k == "l" else -0.31, 0.012, 0.042, 4), (1.398, 0.092, 0.31 if k == "l" else -0.31, 0.012, 0.042, 4)], line=False)
    along(p, "bearer-touch", "bearer-r", "grey2", 1.1, [(1.6, -0.02, 0.0, 0.01, 0.01), (1.95, -0.018, 0.0, 0.026, 0.01), (2.32, -0.02, 0.0, 0.024, 0.01)], line=False, views=(E_,), solid=False)
    hide(p, E_, "bearer-l", "bearer-end-l")

    rise(p, "tub", "tub", "enamel", 2, [(0.0, 0.14, 0, 0.82, 0.346, 3), (0.006, 0.26, 0, 0.806, 0.342, 3), (-0.014, 0.41, 0, 0.752, 0.326, 3), (-0.05, 0.515, 0, 0.675, 0.298, 3), (-0.072, 0.556, 0, 0.605, 0.26, 3), (-0.09, 0.57, 0, 0.525, 0.202, 3)], solid=False, flow=3)
    shell(p, (0.85, 0.85, 0.85, 0.375, (1.0, 1.005, 1.0, 0.996, 1.0, 1.004, 1.0, 0.995, 1.0, 1.005, 1.0, 0.996, 1.0, 1.004, 1.0, 0.995)), 0.79, 0.03, 0.03, 0.428, 0.03, band=(0.04, 0.4, 0.016))
    arris = oval(0.915, 0.63, 0.625, 0.275, (1.0, 1.005, 1.0, 0.995, 1.0, 1.004, 1.0, 0.996, 1.0, 1.005, 1.0, 0.995))
    brush(p, "arris", "tub", "pencil", 2.6, [(u, 0.03, w, 0.004, 0.004) for u, w in arris + arris[:1]], role="detail")
    rise(p, "shade", "tub", "blue", 2.2, [(0.61, 0.18, 0, 0.09, 0.04), (0.52, 0.25, 0, 0.26, 0.05), (0.46, 0.36, 0, 0.26, 0.05), (0.38, 0.46, 0, 0.2, 0.05), (0.29, 0.53, 0, 0.07, 0.04)], line=False, views=(E_,), solid=False, flow=4)
    rise(p, "shade-front", "tub", "blue", 2.2, [(0.0, 0.19, 0.21, 0.1, 0.05), (0.0, 0.28, 0.17, 0.1, 0.13), (0.0, 0.4, 0.13, 0.1, 0.13), (0.0, 0.52, 0.08, 0.1, 0.04)], line=False, views=(F_,), solid=False, flow=4)
    brush(p, "shade-plan", "tub", "blue", 2.2, smooth([(0.45, 0.25, -0.28, 0.014, 0.01), (0.25, 0.25, -0.25, 0.05, 0.01), (0.12, 0.25, -0.15, 0.06, 0.01), (0.09, 0.25, -0.02, 0.04, 0.01), (0.095, 0.25, 0.07, 0.012, 0.01)]), line=False, views=(P_,), solid=False)
    rise(p, "shade-shell", "tub", "blue", 0, [(0.806, 0.17, 0.05, 0.022, 0.2, 3), (0.788, 0.28, 0.06, 0.026, 0.21, 3), (0.74, 0.4, 0.06, 0.024, 0.17, 3), (0.69, 0.48, 0.05, 0.016, 0.1, 3)], line=False, views=(), flow=2)
    for k, (x, y, z, rx, ry) in enumerate(((-0.44, 0.36, -0.284, 0.07, 0.05), (0.26, 0.42, -0.292, 0.06, 0.04))):
        rise(p, f"flake-{k}", "tub", "flake", 2.4, [(x - 0.01, y - ry, z, rx * 0.3, 0.012), (x + 0.008, y - ry * 0.3, z, rx, 0.018), (x - 0.006, y + ry * 0.4, z, rx * 0.75, 0.018), (x + 0.01, y + ry, z, rx * 0.25, 0.012)], line=False, flow=1)
    rise(p, "run", "tub", "run", 2.38, [(-0.43, 0.41, -0.275, 0.015, 0.01), (-0.425, 0.47, -0.262, 0.015, 0.01), (-0.43, 0.53, -0.25, 0.01, 0.008)], line=False)
    rise(p, "chip", "tub", "chip", 2.45, [(0.228, 0.106, -0.366, 0.02, 0.01), (0.23, 0.122, -0.37, 0.04, 0.014), (0.228, 0.138, -0.366, 0.02, 0.01)], line=False)
    rise(p, "waste", "tub", "brass", 2.5, [(-0.35, 0.556, 0, 0.034, 0.034), (-0.351, 0.585, 0, 0.03, 0.03), (-0.35, 0.615, 0, 0.026, 0.026)])
    rise(p, "waste-touch", "tub", "brass2", 2.55, [(-0.334, 0.572, -0.01, 0.01, 0.014), (-0.332, 0.592, -0.01, 0.014, 0.016), (-0.334, 0.612, -0.01, 0.009, 0.012)], line=False)
    rise(p, "overflow", "tub", "brass", 2.5, [(-0.824, 0.18, 0, 0.015, 0.022), (-0.828, 0.21, 0, 0.017, 0.032), (-0.824, 0.24, 0, 0.015, 0.022)], line=False)
    for k, (x, z) in enumerate(((0.41, 0.2), (0.41, -0.2), (-0.48, 0.2), (-0.48, -0.2))):
        rise(p, f"lug-{k}", "tub", "enamel", 2.5, [(x, 0.556, z, 0.054, 0.055, 3), (x, 0.582, z, 0.046, 0.045, 3)], views=(E_, P_) if z < 0 else (P_,))

    rise(p, "crate-bottom", "crate", "crate", (3, 3, 1.3), [(1.14, 0.1, 0, 0.17, 0.32, 6), (1.143, 0.11, 0.003, 0.172, 0.322, 6), (1.14, 0.12, 0, 0.17, 0.32, 6)])
    foot(p, "tap-l", [(0.0, 0.0, 0.0, 0.046, 0.048, 4), (0.04, 0.008, 0.0, 0.036, 0.038), (0.076, -0.004, 0.0, 0.024, 0.026), (0.106, 0.0, 0.0, 0.031, 0.033), (0.127, 0.0, 0.0, 0.023, 0.025)], None, (P_,))
    foot(p, "tap-r", [(0.0, 0.0, 0.0, 0.046, 0.048, 4), (0.04, 0.009, 0.0, 0.036, 0.038), (0.078, -0.005, 0.0, 0.024, 0.026), (0.106, 0.0, 0.0, 0.031, 0.033), (0.127, 0.0, 0.0, 0.023, 0.025)], (0.108, -0.006, 0.0, 0.022), (E_, P_))
    foot(p, "head-l", [(0.0, 0.0, 0.0, 0.046, 0.048, 4), (0.04, -0.008, 0.0, 0.036, 0.038), (0.076, 0.004, 0.0, 0.024, 0.026), (0.106, 0.0, 0.0, 0.031, 0.033), (0.127, 0.0, 0.0, 0.023, 0.025)], None, (F_, P_))
    foot(p, "head-r", [(0.0, 0.0, 0.0, 0.046, 0.048, 4), (0.04, -0.009, 0.0, 0.036, 0.038), (0.077, 0.005, 0.0, 0.024, 0.026), (0.106, 0.0, 0.0, 0.031, 0.033), (0.127, 0.0, 0.0, 0.023, 0.025)], (0.108, 0.006, 0.0, 0.022), ALL)
    for k, (x, z) in enumerate(((0.9855, -0.3045), (1.2945, -0.3045), (0.9855, 0.3045), (1.2945, 0.3045))):
        rise(p, f"post-{k}", "crate", "crate", 3.2, [(x, 0.12, z, 0.018, 0.018, 4), (x + 0.003, 0.24, z, 0.019, 0.018, 4), (x, 0.35, z, 0.018, 0.018, 4)], views=(ALL if k == 1 else (E_, P_)) if z < 0 else ((F_, P_) if k == 3 else (P_,)))
    for side, w in (("right", -0.328), ("left", 0.328)):
        along(p, f"panel-{side}", "crate", "crate", 3.3, [(0.018, 0.125, w, 0.123, 0.015, 6), (0.19, 0.128, w, 0.126, 0.015, 6), (0.362, 0.125, w, 0.123, 0.015, 6)], line=False, flow=0, cap=(0, 0), views=(E_, P_) if w < 0 else (P_,))
    for side, u in (("front", 0.368), ("back", 0.012)):
        brush(p, f"panel-{side}", "crate", "crate", 3.3, [(u, 0.125, -0.34, 0.015, 0.123, 6), (u + 0.003, 0.128, 0.0, 0.015, 0.126, 6), (u, 0.125, 0.34, 0.015, 0.123, 6)], line=False, views=(F_, P_) if side == "front" else (P_,))
    along(p, "panel-touch", "crate", "crate2", 3.4, [(0.14, 0.035, -0.346, 0.012, 0.005), (0.25, 0.04, -0.346, 0.03, 0.006), (0.356, 0.036, -0.346, 0.034, 0.005)], line=False, views=(E_,), flow=0)
    brush(p, "panel-touch-front", "crate", "crate2", 3.4, [(0.386, 0.035, 0.04, 0.005, 0.012), (0.386, 0.04, 0.2, 0.006, 0.03), (0.386, 0.036, 0.33, 0.005, 0.034)], line=False, views=(F_,))
    mark(p, "slat-gap", "crate", 3.5, [(1.0, 0.272, -0.346), (1.14, 0.268, -0.346), (1.28, 0.273, -0.346)], ink="pencil-wood", thick=0.004)
    mark(p, "slat-gap-low", "crate", 3.5, [(1.0, 0.181, -0.346), (1.15, 0.185, -0.346), (1.28, 0.18, -0.346)], ink="pencil-wood", thick=0.004)


def s200(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-1.05, 0.0), (-0.2, 0.03), (0.8, 0.01), (1.5, 0.0), (1.62, -0.06), (0.6, -0.11), (-0.5, -0.09), (-1.0, -0.06)])
    s.ground(F_, "ground", ROOT, [(-0.45, 0.0), (0.0, 0.03), (0.45, 0.0), (0.54, -0.06), (0.0, -0.11), (-0.4, -0.07)])
    s.ground(P_, "ground", ROOT, [(-0.6, -0.42), (0.6, -0.45), (1.42, -0.4), (1.45, 0.1), (1.47, 0.36), (1.58, 0.1), (1.6, -0.42), (1.35, -0.55), (0.3, -0.58), (-0.5, -0.52)])
    for k in "lr":
        along(p, f"bearer-{k}", f"bearer-{k}", "grey", 1, [(0.0, 0.0, 0.0, 0.048, 0.05, 5), (0.8, 0.004, 0.004, 0.051, 0.05, 5), (1.6, -0.002, -0.003, 0.049, 0.05, 5), (2.35, 0.0, 0.0, 0.048, 0.05, 5)])
        rise(p, f"bearer-end-{k}", f"bearer-{k}", "grey2", 1.1, [(1.39, 0.01, 0.31 if k == "l" else -0.31, 0.02, 0.04, 3), (1.392, 0.09, 0.31 if k == "l" else -0.31, 0.02, 0.04, 3)], line=False)
    along(p, "bearer-touch", "bearer-r", "grey2", 1.1, [(1.5, -0.02, 0.0, 0.012, 0.01), (1.95, -0.018, 0.0, 0.028, 0.01), (2.3, -0.02, 0.0, 0.026, 0.01)], line=False, views=(E_,), solid=False)
    hide(p, E_, "bearer-l", "bearer-end-l")
    rise(p, "tub", "tub", "enamel", 2, [(0.0, 0.1, 0, 0.835, 0.36, 3), (0.0, 0.135, 0, 0.85, 0.375, 3), (0.002, 0.18, 0, 0.815, 0.35, 3), (0.004, 0.28, 0, 0.8, 0.342, 3), (-0.014, 0.42, 0, 0.75, 0.325, 3), (-0.05, 0.52, 0, 0.67, 0.295, 3), (-0.075, 0.558, 0, 0.6, 0.258, 3), (-0.09, 0.57, 0, 0.52, 0.2, 3)], solid=False, flow=3)
    shell(p, (0.85, 0.85, 0.85, 0.375, (1.0, 1.006, 1.0, 0.994, 1.0, 1.006, 1.0, 0.995, 1.0, 1.005, 1.0, 0.994)), 0.79, 0.05, 0.035, 0.425, 0.032, band=(0.045, 0.385, 0.03))
    hide(p, E_, "roll"); hide(p, F_, "roll"); hide(p, P_, "roll", "roll-shadow")
    rise(p, "shade", "tub", "blue", 2.2, [(0.6, 0.2, 0, 0.1, 0.05), (0.52, 0.27, 0, 0.26, 0.06), (0.47, 0.36, 0, 0.25, 0.06), (0.4, 0.45, 0, 0.19, 0.05), (0.33, 0.52, 0, 0.07, 0.04)], line=False, views=(E_,), solid=False, flow=4)
    rise(p, "shade-front", "tub", "blue", 2.2, [(0.0, 0.2, 0.2, 0.1, 0.06), (0.0, 0.28, 0.17, 0.1, 0.13), (0.0, 0.38, 0.14, 0.1, 0.13), (0.0, 0.47, 0.1, 0.1, 0.09), (0.0, 0.53, 0.07, 0.1, 0.03)], line=False, views=(F_,), solid=False, flow=4)
    brush(p, "shade-plan", "tub", "blue", 2.2, smooth([(0.42, 0.25, -0.27, 0.02, 0.01), (0.24, 0.25, -0.24, 0.06, 0.01), (0.13, 0.25, -0.12, 0.07, 0.01), (0.11, 0.25, 0.03, 0.03, 0.01)]), line=False, views=(P_,), solid=False)
    rise(p, "shade-shell", "tub", "blue", 0, [(0.8, 0.17, 0.05, 0.03, 0.2, 3), (0.782, 0.28, 0.06, 0.034, 0.21, 3), (0.735, 0.4, 0.06, 0.03, 0.17, 3), (0.675, 0.49, 0.05, 0.022, 0.1, 3)], line=False, views=(), flow=2)
    rise(p, "flake", "tub", "flake", 2.4, [(-0.32, 0.29, -0.295, 0.03, 0.02), (-0.3, 0.34, -0.29, 0.075, 0.026), (-0.31, 0.4, -0.28, 0.05, 0.024), (-0.33, 0.44, -0.272, 0.02, 0.018)], line=False, flow=1)
    rise(p, "waste", "tub", "brass", 2.5, [(-0.35, 0.556, 0, 0.032, 0.032), (-0.352, 0.585, 0, 0.034, 0.034), (-0.35, 0.615, 0, 0.03, 0.03)], line=False)
    rise(p, "crate", "crate", "crate", (3, 3, 1.3), [(1.14, 0.1, 0, 0.186, 0.336, 6), (1.143, 0.2, 0.004, 0.19, 0.34, 6), (1.14, 0.35, 0, 0.187, 0.337, 6)], solid=False)
    p.add(cut("crate", "crate", SW, "yellow-ochre-pale", [(-0.34, 0.0), (0.0, -0.004), (0.34, 0.0), (0.343, 0.19), (0.34, 0.38), (0.0, 0.384), (-0.34, 0.38), (-0.343, 0.19)], "zx", 0.0, 0.25, tone=.88, holes=[[(-0.3, 0.04), (0.3, 0.04), (0.3, 0.34), (-0.3, 0.34)]]))
    rise(p, "crate-bottom", "crate", "crate2", 0, [(1.14, 0.1, 0, 0.16, 0.31, 6), (1.14, 0.125, 0, 0.16, 0.31, 6)], line=False, views=())
    rise(p, "crate-touch", "crate", "crate2", 3.2, [(1.2, 0.112, 0, 0.02, 0.02), (1.235, 0.13, 0, 0.07, 0.022), (1.25, 0.16, 0, 0.065, 0.02), (1.268, 0.2, 0, 0.04, 0.018), (1.282, 0.235, 0, 0.012, 0.012)], line=False, views=(E_,), solid=False, flow=4)
    rise(p, "crate-touch-front", "crate", "crate2", 3.2, [(1.33, 0.112, 0.2, 0.012, 0.12, 3), (1.332, 0.16, 0.22, 0.014, 0.1, 3), (1.33, 0.22, 0.25, 0.012, 0.06, 3)], line=False, views=(F_,), flow=2)
    for name in ("tap-l", "tap-r", "head-l", "head-r"):
        along(p, f"foot-{name}", f"foot-{name}", "iron2", (2.9, 2.9, 1.5), [(0.0, 0.0, 0.0, 0.04, 0.042), (0.06, 0.004, 0.0, 0.03, 0.032), (0.126, 0.0, 0.0, 0.038, 0.04)], line=False, views=(E_, P_) if name.endswith("r") else (P_,), flow=1, cap=(0.01, 0.01))


def s500(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-1.15, 0.0), (0.2, 0.05), (1.55, 0.0), (1.75, -0.13), (0.3, -0.2), (-1.05, -0.15)])
    s.ground(F_, "ground", ROOT, [(-0.55, 0.0), (0.0, 0.05), (0.5, 0.0), (0.68, -0.13), (0.0, -0.2), (-0.45, -0.14)])
    s.ground(P_, "ground", ROOT, [(-0.5, -0.45), (1.45, -0.42), (1.5, 0.35), (1.75, 0.0), (1.7, -0.55), (0.4, -0.68)])
    for k in "lr":
        along(p, f"bearer-{k}", f"bearer-{k}", "grey2", 1, [(0.0, 0.012, 0.0, 0.06, 0.06, 3), (1.2, 0.016, 0.004, 0.064, 0.062, 3), (2.35, 0.012, 0.0, 0.06, 0.06, 3)], line=False, flow=0, cap=(0, 0))
    hide(p, E_, "bearer-l")
    rise(p, "tub", "tub", "enamel", 2, [(0.0, 0.1, 0, 0.84, 0.365, 3), (0.0, 0.16, 0, 0.85, 0.375, 3), (-0.01, 0.34, 0, 0.78, 0.335, 3), (-0.05, 0.5, 0, 0.69, 0.3, 3), (-0.085, 0.57, 0, 0.54, 0.21, 3)], solid=False, flow=3)
    shell(p, (0.85, 0.85, 0.85, 0.375, (1.0, 1.008, 1.0, 0.993, 1.0, 1.007, 1.0, 0.992, 1.0, 1.008, 1.0, 0.993)), 0.79, 0.08, 0.05, 0.41, 0.045, line=False)
    hide(p, E_, "roll"); hide(p, F_, "roll"); hide(p, P_, "roll")
    rise(p, "drop", "tub", "blue", 2.2, [(0.62, 0.2, 0, 0.07, 0.05), (0.54, 0.27, 0, 0.2, 0.06), (0.48, 0.37, 0, 0.19, 0.06), (0.42, 0.46, 0, 0.07, 0.05)], line=False, views=(E_,), solid=False, flow=4)
    rise(p, "drop-front", "tub", "blue", 2.2, [(0.0, 0.2, 0.2, 0.1, 0.05), (0.0, 0.3, 0.17, 0.1, 0.12), (0.0, 0.4, 0.13, 0.1, 0.1), (0.0, 0.48, 0.1, 0.1, 0.03)], line=False, views=(F_,), solid=False, flow=4)
    brush(p, "drop-plan", "tub", "blue", 2.2, smooth([(0.4, 0.25, -0.25, 0.03, 0.01), (0.22, 0.25, -0.2, 0.09, 0.01), (0.14, 0.25, -0.05, 0.06, 0.01)]), line=False, views=(P_,), solid=False)
    rise(p, "drop-shell", "tub", "blue", 0, [(0.79, 0.18, 0.05, 0.06, 0.2, 3), (0.765, 0.3, 0.06, 0.07, 0.2, 3), (0.71, 0.42, 0.05, 0.05, 0.13, 3)], line=False, views=(), flow=2)
    rise(p, "waste", "tub", "brass", 2.5, [(-0.35, 0.55, 0, 0.05, 0.05), (-0.352, 0.585, 0, 0.052, 0.052), (-0.35, 0.615, 0, 0.046, 0.046)], line=False)
    for name in ("tap-l", "tap-r", "head-l", "head-r"):
        along(p, f"foot-{name}", f"foot-{name}", "iron2", 1.5, [(0.0, 0.0, 0.0, 0.045, 0.05), (0.126, 0.0, 0.0, 0.045, 0.05)], line=False, views=(P_,), flow=0, cap=(0.01, 0.01))
    rise(p, "crate", "crate", "crate", (3, 3, 1.7), [(1.14, 0.1, 0, 0.184, 0.334, 5), (1.146, 0.22, 0.006, 0.19, 0.34, 5), (1.14, 0.35, 0, 0.185, 0.335, 5)], line=False)
    rise(p, "crate-touch", "crate", "crate2", 3.2, [(1.25, 0.11, -0.05, 0.03, 0.29, 4), (1.262, 0.15, -0.06, 0.072, 0.3, 4), (1.275, 0.2, -0.06, 0.06, 0.29, 4), (1.292, 0.25, -0.05, 0.024, 0.25, 4)], line=False, views=(E_,), flow=1)


def words(*pairs):
    return [tuple(pair) for pair in pairs]


SHEETS = [
    (50, s50,
     words(("The bath as it waits in the yard, upside down, painted wet: a loaf of bare paper inside a swaying pencil line, the fat roll a paper band at its base with a blue line of shadow above it, shadow-blue with a deeper core where the head end turns away; "
            "three sienna rust blooms with two pale runs, the chip in the roll as a dark dot on a rust ring, the brass waste standing up with a sienna side and a green dot; the bearers are greyed timber with a warm remnant, a dark end and moss; "
            "the claw feet lie as neutral-tint forms behind the ochre slats of the crate.",
            "Die Wanne, wie sie im Hof wartet, kopfüber, nass gemalt: ein Laib aus blankem Papier in einer schwankenden Bleistiftlinie, der dicke Wulst ein Papierband an seinem Fuss mit einer blauen Schattenlinie darüber, "
            "Schattenblau mit tieferem Kern, wo das Kopfende sich abwendet; drei Rostblüten in Siena mit zwei hellen Läufen, die Abplatzung im Wulst als dunkler Punkt auf einem Rostring, "
            "der Messingablauf steht nach oben mit einer Sienaseite und einem grünen Punkt; die Kanthölzer sind vergrautes Holz mit warmem Rest, dunklem Hirnholz und Moos; "
            "die Klauenfüsse liegen als Formen in Neutraltinte hinter den ockerfarbenen Latten der Kiste."),
           ("Bath 1.70 x 0.75 x 0.47 m on bearers of 0.10 m, with the waste 0.615 m high; crate 0.38 x 0.68 x 0.25 m. The roll is painted 56 mm thick, crate slats 22 mm instead of 18 mm, rust runs 14 to 18 mm, pencil 6 mm.",
            "Wanne 1,70 x 0,75 x 0,47 m auf Kanthölzern von 0,10 m, mit Ablauf 0,615 m hoch; Kiste 0,38 x 0,68 x 0,25 m. Der Wulst ist 56 mm dick gemalt, Kistenlatten 22 mm statt 18 mm, Rostläufe 14 bis 18 mm, Bleistift 6 mm."),
           ("Wall and bottom are one wash with a pencil arris; the flaking paint is three blooms; the five bottom boards of the crate are one wash with four pencil joints; each foot is one form with a darker ball and, on two of them, a pencil claw.",
            "Wand und Boden sind eine Lavierung mit einer Bleistiftkante; die abblätternde Farbe sind drei Blüten; die fünf Bodenbretter der Kiste sind eine Lavierung mit vier Bleistiftfugen; "
            "jeder Fuss ist eine Form mit dunklerer Kugel und, an zweien, einer Bleistiftklaue."),
           ("The limescale line and the enamel inside (they face the ground), bolt threads, the chamfer of the bearers.", "Der Kalkrand und das Email innen (sie liegen zum Boden), Schraubengewinde, die Fase der Kanthölzer.")),
     words(("About seventy bodies: the bath hollow, a bottom plate on a wall ring that widens to the rim and the roll as one closed round stroke, a blue stroke of shadow above the roll and a blue shell on the head end, "
            "rust blooms and runs, chip, brass waste and overflow, four lug bosses; four claw feet, two bearers with dark ends, the crate board by board.",
            "Rund siebzig Körper: die Wanne hohl, eine Bodenplatte auf einem Wandring, der sich zum Rand weitet, und der Wulst als ein geschlossener runder Strich, ein blauer Schattenstrich über dem Wulst und eine blaue Schale am Kopfende, "
            "Rostblüten und Läufe, Abplatzung, Messingablauf und Überlauf, vier Laschenwarzen; vier Klauenfüsse, zwei Kanthölzer mit dunklem Hirnholz, die Kiste Brett für Brett."),
           ("As the 1:50 drawing; the wall is 22 mm thick, the blue shell stands 15 mm proud of the head end, the shadow stroke 12 mm, rust blooms 8 to 14 mm.",
            "Wie die Zeichnung 1:50; die Wand ist 22 mm dick, die blaue Schale steht 15 mm vor dem Kopfende, der Schattenstrich 12 mm, Rostblüten 8 bis 14 mm."),
           ("The wall is a straight taper without the bulge and with equal ends; the roll is a round bar.", "Die Wand ist ein gerader Anzug ohne Bauch und mit gleichen Enden; der Wulst ist ein Rundstab."),
           ("The blue washes of elevation, front and plan (paint on the paper, the model carries the shell instead), bearer washes, ground wash.",
            "Die blauen Lavierungen von Ansicht, Front und Grundriss (Farbe auf dem Papier, das Modell trägt dafür die Schale), Lavierungen der Kanthölzer, Bodenlavierung."))),
    (100, s100,
     words(("Half the size, a bigger brush: the paper loaf with its roll and the blue line above it, one blue wash on the head end, two rust blooms and one run, the chip as a dark dot, waste and overflow in ochre; "
            "the crate is four ochre panels without a line between pencilled posts, two pencil lines for the gaps, the feet shimmer through; the bearers keep the pencil and a dark end.",
            "Halbe Grösse, grösserer Pinsel: der Papierlaib mit seinem Wulst und der blauen Linie darüber, eine blaue Lavierung am Kopfende, zwei Rostblüten und ein Lauf, die Abplatzung als dunkler Punkt, Ablauf und Überlauf in Ocker; "
            "die Kiste sind vier ockerfarbene Felder ohne Linie zwischen Pfosten in Bleistift, zwei Bleistiftlinien für die Fugen, die Füsse schimmern durch; die Kanthölzer behalten den Bleistift und ein dunkles Hirnholz."),
           ("Envelope 2.35 x 0.75 x 0.615 m. The roll is painted 60 mm thick, crate panels 30 mm instead of 18 mm, the rust run 30 mm, the shadow line 32 mm, pencil 8 mm.",
            "Hülle 2,35 x 0,75 x 0,615 m. Der Wulst ist 60 mm dick gemalt, Kistenfelder 30 mm statt 18 mm, der Rostlauf 30 mm, die Schattenlinie 32 mm, Bleistift 8 mm."),
           ("Three slats per side are one panel; the waste is one tapering stroke; the feet are single forms, two with a darker ball.", "Drei Latten je Seite sind ein Feld; der Ablauf ist ein sich verjüngender Strich; die Füsse sind einzelne Formen, zwei mit dunklerer Kugel."),
           ("The deeper core of the shade, the third bloom, the rust ring of the chip, verdigris, bolt holes, moss, warm remnant, board joints, nails, grain, claws.",
            "Der tiefere Kern des Schattens, die dritte Blüte, der Rostring der Abplatzung, Grünspan, Schraubenlöcher, Moos, warmer Rest, Brettfugen, Nägel, Maserung, Klauen.")),
     words(("Forty bodies: the hollow bath of bottom plate, wall ring and roll, shadow stroke and blue shell, two blooms and a run, chip, waste, overflow, four bosses, four feet, two bearers with dark ends, the crate as bottom, four posts and four panels.",
            "Vierzig Körper: die hohle Wanne aus Bodenplatte, Wandring und Wulst, Schattenstrich und blaue Schale, zwei Blüten und ein Lauf, Abplatzung, Ablauf, Überlauf, vier Warzen, vier Füsse, zwei Kanthölzer mit dunklem Hirnholz, "
            "die Kiste als Boden, vier Pfosten und vier Felder."),
           ("As the 1:100 drawing; the wall is 30 mm thick, the blue shell stands 20 mm proud, rust blooms 12 to 18 mm.", "Wie die Zeichnung 1:100; die Wand ist 30 mm dick, die blaue Schale steht 20 mm vor, Rostblüten 12 bis 18 mm."),
           ("The wall is a straight taper with equal ends; crate panels are closed.", "Die Wand ist ein gerader Anzug mit gleichen Enden; die Kistenfelder sind geschlossen."),
           ("The blue washes of the three views, the bearer wash, the ground wash.", "Die blauen Lavierungen der drei Ansichten, die Lavierung des Kantholzes, die Bodenlavierung."))),
    (200, s200,
     words(("One wash per mass: the bath is one paper loaf in pencil that flares into the roll, a blue band above the roll and a blue wash on the head end, one rust bloom, the waste an ochre dot; "
            "the crate is one ochre block in pencil with an ochre drop, two feet as dark strokes shimmering through; the bearers one grey stroke with a dark end.",
            "Eine Lavierung je Masse: die Wanne ist ein Papierlaib in Bleistift, der in den Wulst ausschwingt, ein blaues Band über dem Wulst und eine blaue Lavierung am Kopfende, eine Rostblüte, der Ablauf ein Ockerpunkt; "
            "die Kiste ist ein Ockerblock in Bleistift mit einem Ockertropfen, zwei Füsse als dunkle Striche, die durchschimmern; die Kanthölzer ein grauer Strich mit dunklem Ende."),
           ("Envelope 2.35 x 0.75 x 0.615 m. The shadow band is painted 60 mm wide, the waste 66 mm instead of 48 mm, the bloom 150 mm, feet 80 mm thick.",
            "Hülle 2,35 x 0,75 x 0,615 m. Das Schattenband ist 60 mm breit gemalt, der Ablauf 66 mm statt 48 mm, die Blüte 150 mm, Füsse 80 mm dick."),
           ("Roll, wall and bottom are one form; the crate is one block; each foot is one stroke.", "Wulst, Wand und Boden sind eine Form; die Kiste ist ein Block; jeder Fuss ist ein Strich."),
           ("Chip, overflow, lug bosses, runs, every pencil detail.", "Abplatzung, Überlauf, Warzen, Läufe, jedes Bleistiftdetail.")),
     words(("Eighteen bodies: bottom plate, wall ring and roll, the blue band and the blue shell, one bloom, the waste, four feet, two bearers with dark ends, the crate as a hollow box with a darker bottom and an ochre touch on its front.",
            "Achtzehn Körper: Bodenplatte, Wandring und Wulst, das blaue Band und die blaue Schale, eine Blüte, der Ablauf, vier Füsse, zwei Kanthölzer mit dunklem Ende, die Kiste als hohler Kasten mit dunklerem Boden und einem Ockertupfer an der Front."),
           ("As the 1:200 drawing; the wall is 50 mm thick, the blue shell stands 30 mm proud, the bloom 20 mm.", "Wie die Zeichnung 1:200; die Wand ist 50 mm dick, die blaue Schale steht 30 mm vor, die Blüte 20 mm."),
           ("The crate walls are 40 mm thick; the roll is a round bar of 64 mm.", "Die Kistenwände sind 40 mm dick; der Wulst ist ein Rundstab von 64 mm."),
           ("The blue washes of the three views, the ochre drop of the elevation, the ground wash.", "Die blauen Lavierungen der drei Ansichten, der Ockertropfen der Ansicht, die Bodenlavierung."))),
    (500, s500,
     words(("The sign of the object, under five millimetres on the paper: a pale blot in pencil with a flat top and a flaring foot, a blue drop on its right, the brass waste as one ochre point on top, on a dark stroke of bearer beside an ochre blot of crate, over a blue dash.",
            "Das Zeichen des Gegenstands, unter fünf Millimetern auf dem Papier: ein heller Fleck in Bleistift mit flachem Rücken und ausschwingendem Fuss, ein blauer Tropfen rechts, der Messingablauf als ein Ockerpunkt obenauf, "
            "auf einem dunklen Strich Kantholz neben einem Ockerfleck Kiste, über einem blauen Strich."),
           ("Envelope 2.35 x 0.75 x 0.615 m. The waste is painted 100 mm wide instead of 48 mm, the bearers 124 mm high instead of 100 mm, feet 90 mm thick.",
            "Hülle 2,35 x 0,75 x 0,615 m. Der Ablauf ist 100 mm breit gemalt statt 48 mm, die Kanthölzer 124 mm hoch statt 100 mm, Füsse 90 mm dick."),
           ("The bath is one form; the crate is a closed blot through which the four feet shimmer in plan only.", "Die Wanne ist eine Form; die Kiste ist ein geschlossener Fleck, durch den die vier Füsse nur im Grundriss schimmern."),
           ("The shadow band, rust, chip, overflow, bosses, every pencil line but the contour of the bath.", "Das Schattenband, Rost, Abplatzung, Überlauf, Warzen, jede Bleistiftlinie ausser der Kontur der Wanne.")),
     words(("Thirteen bodies: bottom plate, wall ring and roll, a blue shell proud on the head end, the waste, four feet inside the crate block with its ochre touch, two bearers.",
            "Dreizehn Körper: Bodenplatte, Wandring und Wulst, eine blaue Schale, die am Kopfende vorsteht, der Ablauf, vier Füsse im Kistenblock mit seinem Ockertupfer, zwei Kanthölzer."),
           ("As the 1:500 drawing; the wall is 80 mm thick, the blue shell stands 60 mm proud of the head end.", "Wie die Zeichnung 1:500; die Wand ist 80 mm dick, die blaue Schale steht 60 mm vor dem Kopfende."),
           ("The crate is a solid block; the roll is a round bar of 90 mm.", "Die Kiste ist ein voller Block; der Wulst ist ein Rundstab von 90 mm."),
           ("The blue drops of the three views and the ground dash (paint on the paper).", "Die blauen Tropfen der drei Ansichten und der Bodenstrich (Farbe auf dem Papier)."))),
]
only = [int(a) for a in sys.argv[1:]]
for scale, artist, drawn, modelled in SHEETS:
    if only and scale not in only: continue
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
