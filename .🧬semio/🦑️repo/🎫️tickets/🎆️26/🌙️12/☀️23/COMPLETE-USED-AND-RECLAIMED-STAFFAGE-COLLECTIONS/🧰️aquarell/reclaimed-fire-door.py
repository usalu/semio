"""🚪 Aquarell sheets of the reclaimed fire door (🧱️components/reclaimed-fire-door): four scales, each drawn for itself."""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, ALL, text, soft
from garden import Garden, orient

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🧱️components/reclaimed-fire-door", "pallet"
STEEL, ALU, ZN, POLY, MORTAR, PAL, SAWN = "coated-sheet-steel", "closer-aluminium", "zinc-plated-steel", "black-polyamide", "old-mortar", "pallet-softwood", "sawn-softwood"
INK = {
    "leaf": (STEEL, "paper", .95), "blue": (STEEL, "shadow-blue", .7), "blue2": (STEEL, "shadow-blue", .6), "frame": (STEEL, "neutral-tint-pale", .85), "frame2": (STEEL, "neutral-tint", .6),
    "rust": (STEEL, "burnt-sienna", .65), "rust-pale": (STEEL, "burnt-sienna-pale", .85), "hole": (STEEL, "sepia", .5), "pencil": (STEEL, "graphite", .35),
    "alu": (ALU, "neutral-tint-pale", .8), "alu2": (ALU, "shadow-blue", .7), "zinc": (ZN, "ultramarine-pale", .8), "zinc2": (ZN, "neutral-tint", .55),
    "lever": (POLY, "neutral-tint", .5), "lever2": (POLY, "sepia", .5), "plate": (POLY, "neutral-tint-pale", .8), "mortar": (MORTAR, "yellow-ochre-pale", .85),
    "pallet": (PAL, "yellow-ochre-pale", .88), "pallet2": (PAL, "yellow-ochre", .68), "rack": (SAWN, "burnt-sienna-pale", .85), "rack2": (SAWN, "burnt-sienna", .65), "pencil-wood": (PAL, "graphite", .35),
}
NOTES = text(
    "Reclaimed steel fire door standing in its frame in a timber transport rack on a pallet, painted wet: the leaf is bare paper inside a swaying pencil line with shadow-blue down the lock edge and a sienna rust band along the bottom, "
    "the frame a pale neutral wash that turns dark on the lock jamb, the rack warm sienna timber, the pallet ochre. The closer with its scissor arm, the black lever, the scratches, the torn notice plate, "
    "the empty fixing holes and the mortar left in the frame back stay as touches of the brush.",
    "Wiederverwendete Stahl-Feuerschutztür, in ihrer Zarge in einem hölzernen Transportgestell auf einer Palette stehend, nass gemalt: das Blatt ist blankes Papier in einer schwankenden Bleistiftlinie "
    "mit Schattenblau an der Schlosskante und einem Rostband in Siena am unteren Rand, die Zarge eine helle neutrale Lavierung, die am Schlossschenkel dunkel wird, das Gestell warmes Holz in Siena, die Palette ocker. "
    "Der Türschliesser mit seinem Scherenarm, der schwarze Drücker, die Kratzer, das abgerissene Hinweisschild, die leeren Befestigungslöcher und der Mörtel im Zargenrücken bleiben als Pinseltupfer.")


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


def spot(p, id, bone, ink, z, at, radius, **more):
    """⚫ A touch of the brush tip at (u, v, w) of its bone."""
    material, swatch, tone = INK[ink]
    p.dot(id, bone, at, radius, swatch, material, tone, z, **more)


def scratch(p, id, z, points):
    """✏️ A pencil stroke on the pull face of the leaf through (u, v)."""
    brush(p, id, "leaf", "pencil", z, [(u, v, 0.003, 0.003, 0.003) for u, v in points], role="detail", views=(E_,))


LEAF = lambda e: (e, e - 1.5, e - 1.5)


def s50(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-0.1, 0.0), (0.2, 0.008), (0.6, 0.004), (1.0, 0.009), (1.3, 0.0), (1.36, -0.018), (0.9, -0.03), (0.4, -0.026), (-0.06, -0.02)])
    s.ground(F_, "ground", ROOT, [(-0.48, 0.0), (-0.1, 0.008), (0.2, 0.004), (0.48, 0.0), (0.54, -0.018), (0.2, -0.03), (-0.2, -0.026), (-0.44, -0.02)])
    s.ground(P_, "ground", ROOT, [(0.15, -0.42), (0.6, -0.435), (1.0, -0.42), (1.22, -0.4), (1.24, 0.0), (1.25, 0.38), (1.3, 0.1), (1.32, -0.4), (1.24, -0.49), (0.7, -0.52), (0.2, -0.48)])
    for j, (z, hz, sway) in enumerate(((-0.35, 0.05, 0.002), (0.0, 0.0725, -0.002), (0.35, 0.05, 0.002)), 1):
        along(p, f"runner-{j}", "pallet", "pallet", 1, [(0.0, 0.011, z, 0.011, hz, 6), (0.4, 0.011 + sway, z, 0.0115, hz, 6), (0.8, 0.011 - sway, z, 0.0105, hz, 6), (1.2, 0.011, z, 0.011, hz, 6)], flow=0, cap=(0, 0))
        for i, x in enumerate((0.0725, 0.6, 1.1275), 1):
            rise(p, f"block-{i}{j}", "pallet", "pallet2" if i == 3 else "pallet", 1.1, [(x, 0.022, z, 0.0705, hz - 0.002, 6), (x + sway, 0.06, z, 0.0725, hz, 6), (x, 0.1, z, 0.0705, hz - 0.002, 6)], line=i != 3)
    for i, x in enumerate((0.0725, 0.6, 1.1275), 1):
        rise(p, f"cross-{i}", "pallet", "pallet2", 1.2, [(x, 0.1, 0, 0.071, 0.398, 8), (x, 0.111, 0, 0.0725, 0.4, 8), (x, 0.122, 0, 0.071, 0.398, 8)], line=False)
    rise(p, "deck", "pallet", "pallet", 1.3, [(0.6, 0.122, 0, 0.598, 0.398, 10), (0.602, 0.133, 0.003, 0.6, 0.4, 10), (0.6, 0.144, 0, 0.598, 0.399, 10)])
    hide(p, E_, "runner-2", "runner-3", *[f"block-{i}{j}" for i in (1, 2, 3) for j in (2, 3)])
    hide(p, F_, *[f"block-{i}{j}" for i in (1, 2) for j in (1, 2, 3)], "cross-1", "cross-2")
    hide(p, P_, "runner-1", "runner-2", "runner-3", "cross-1", "cross-2", "cross-3", *[f"block-{i}{j}" for i in (1, 2, 3) for j in (1, 2, 3)])
    along(p, "deck-shade", "pallet", "pallet2", 1.35, [(0.72, 0.131, -0.4, 0.004, 0.004), (0.95, 0.132, -0.4, 0.008, 0.004), (1.19, 0.131, -0.4, 0.009, 0.004)], line=False, views=(E_,), solid=False, flow=0)
    brush(p, "deck-shade-plan", "pallet", "pallet2", 1.35, [(1.166, 0.144, -0.39, 0.012, 0.003), (1.16, 0.144, -0.1, 0.024, 0.003), (1.168, 0.144, 0.15, 0.016, 0.003), (1.175, 0.144, 0.32, 0.006, 0.003)], line=False, views=(P_,), solid=False)
    for k, z in enumerate((-0.246, -0.082, 0.082, 0.246)):
        mark(p, f"deck-joint-{k}", "pallet", 1.4, [(0.02, 0.145, z), (0.4, 0.145, z + 0.004), (0.8, 0.145, z - 0.003), (1.18, 0.145, z)], ink="pencil-wood", views=(P_,))
    mark(p, "block-grain", "pallet", 1.4, [(0.03, 0.05, -0.4), (0.07, 0.064, -0.4), (0.12, 0.052, -0.4)], ink="pencil-wood")
    mark(p, "block-ring", "pallet", 1.4, [(0.57, 0.045, -0.4), (0.6, 0.07, -0.4), (0.635, 0.048, -0.4)], ink="pencil-wood")

    for k, (x, sway) in enumerate(((0.05, 0.003), (1.15, -0.003)), 1):
        rise(p, f"brace-{k}", "rack", "rack", 1.9, [(x + 0.05 * (3 - 2 * k), 0.144, 0.352, 0.02, 0.03, 5), (x + 0.05 * (3 - 2 * k) + sway, 0.6, 0.238, 0.021, 0.032, 5), (x + 0.05 * (3 - 2 * k) - sway, 1.05, 0.126, 0.02, 0.03, 5), (x + 0.05 * (3 - 2 * k), 1.5, 0.015, 0.02, 0.028, 5)])
        rise(p, f"post-{k}", "rack", "rack", 2, [(x, 0.144, 0.043, 0.03, 0.04, 6), (x + sway, 0.9, 0.044, 0.031, 0.04, 6), (x - sway, 1.6, 0.043, 0.0295, 0.04, 6), (x, 2.25, 0.043, 0.03, 0.04, 6)])
        rise(p, f"cleat-{k}", "rack", "rack2", 3.5, [(x + 0.01 * (3 - 2 * k), 0.144, -0.095, 0.04, 0.03, 5), (x + 0.01 * (3 - 2 * k), 0.19, -0.095, 0.039, 0.029, 5)], line=False)
    rise(p, "post-shade", "rack", "rack2", 2.05, [(1.167, 0.16, 0.04, 0.008, 0.03), (1.165, 0.6, 0.04, 0.012, 0.032), (1.167, 1.1, 0.04, 0.009, 0.03), (1.17, 1.5, 0.04, 0.004, 0.02)], line=False, views=(E_,), flow=1)
    rise(p, "brace-shade", "rack", "rack2", 1.95, [(1.1, 0.16, 0.37, 0.018, 0.012), (1.1, 0.45, 0.298, 0.019, 0.014), (1.1, 0.8, 0.21, 0.018, 0.01), (1.1, 1.05, 0.145, 0.016, 0.004)], line=False, views=(F_,), flow=1)
    along(p, "rail-top", "rack", "rack", 2, [(0.06, 0.0, 0.0, 0.04, 0.02, 6), (0.4, 0.003, 0.0, 0.041, 0.02, 6), (0.8, -0.002, 0.0, 0.039, 0.02, 6), (1.1, 0.0, 0.0, 0.04, 0.02, 6)], flow=0, cap=(0, 0), views=(E_, P_))
    along(p, "rail-mid", "rack", "rack", 2, [(0.06, -1.17, 0.0, 0.04, 0.02, 6), (0.6, -1.167, 0.0, 0.041, 0.02, 6), (1.1, -1.17, 0.0, 0.04, 0.02, 6)], flow=0, cap=(0, 0), views=(E_,))
    hide(p, F_, "post-1", "brace-1", "cleat-1")
    mark(p, "post-grain", "rack", 2.1, [(0.04, 1.2, 0.0), (0.046, 1.5, 0.0), (0.04, 1.8, 0.0)], ink="pencil-wood")
    mark(p, "rail-nails", "rack", 2.1, [(0.045, 2.2, 0.0), (0.058, 2.215, 0.0)], ink="pencil-wood")
    mark(p, "brace-grain", "rack", 2.1, [(1.16, 0.5, 0.25), (1.16, 0.75, 0.19), (1.16, 0.95, 0.135)], ink="pencil-wood", views=(F_,))

    for name, v, sway, views in (("jamb-hinge", -0.004, 0.002, (E_,)), ("jamb-lock", 0.004, -0.002, (E_, F_))):
        sections = [(0.0, v, 0.019, 0.038, 0.034, 6), (0.7, v + sway, 0.019, 0.0385, 0.034, 6), (1.4, v - sway, 0.019, 0.0375, 0.034, 6), (2.0, v, 0.019, 0.038, 0.034, 6)]
        along(p, f"{name}-paper", name, "leaf", 2.9, sections, line=False, solid=False, views=views, flow=0, cap=(0, 0))
        along(p, name, name, "frame", 3, sections, views=views, flow=0, cap=(0, 0))
    along(p, "head", "head", "frame", 3, [(-0.034, 0.004, 0.019, 0.038, 0.034, 6), (0.35, 0.006, 0.019, 0.0385, 0.034, 6), (0.7, 0.003, 0.019, 0.0375, 0.034, 6), (1.034, 0.004, 0.019, 0.038, 0.034, 6)], views=(E_, P_), flow=0, cap=(0, 0))
    along(p, "jamb-shade", "jamb-lock", "frame2", 3.1, [(0.03, -0.012, -0.014, 0.02, 0.004), (0.5, -0.016, -0.014, 0.016, 0.004), (1.0, -0.022, -0.014, 0.01, 0.004), (1.4, -0.028, -0.014, 0.004, 0.003)], line=False, proud=(0, -0.004), views=(E_,))
    for k, (ink, bone, pts, views) in enumerate((("mortar", "jamb-lock", ((1.08, -0.037, 0.02, 0.005, 0.02), (1.18, -0.039, 0.024, 0.007, 0.027), (1.28, -0.037, 0.02, 0.005, 0.018)), (E_, F_)),
                                                 ("mortar", "jamb-hinge", ((1.32, 0.037, 0.02, 0.005, 0.02), (1.42, 0.039, 0.022, 0.007, 0.025), (1.52, 0.037, 0.02, 0.005, 0.018)), (E_,)),
                                                 ("mortar", "head", ((0.3, 0.045, 0.02, 0.005, 0.02), (0.42, 0.047, 0.024, 0.007, 0.027), (0.55, 0.045, 0.02, 0.005, 0.02)), (E_, P_)))):
        along(p, f"mortar-{k}", bone, ink, 3.05, list(pts), line=False, views=views, flow=1)
    spot(p, "shoe", "head", "zinc", 4.4, (0.407, 0.006, -0.03), 0.02, views=(E_, P_))

    slab = [(0.0, -0.5, 0.031, 0.4925, 0.0265, 12), (0.7, -0.503, 0.031, 0.494, 0.0265, 12), (1.4, -0.498, 0.031, 0.4915, 0.0265, 12), (1.985, -0.5, 0.031, 0.4925, 0.0265, 12)]
    along(p, "leaf-paper", "leaf", "leaf", LEAF(3.9), slab, line=False, solid=False, flow=0, cap=(0, 0))
    along(p, "leaf", "leaf", "leaf", LEAF(4), slab, flow=0, cap=(0, 0))
    along(p, "leaf-shade", "leaf", "blue", LEAF(4.1), [(0.03, -0.775, 0.002, 0.2, 0.004), (0.12, -0.79, 0.002, 0.19, 0.004), (0.3, -0.852, 0.002, 0.13, 0.004), (0.6, -0.92, 0.002, 0.062, 0.004), (1.0, -0.953, 0.002, 0.03, 0.004), (1.45, -0.971, 0.002, 0.012, 0.003)], line=False, proud=(0, -0.002), views=(E_,))
    along(p, "leaf-core", "leaf", "blue2", LEAF(4.15), [(0.04, -0.9, -0.001, 0.07, 0.003), (0.15, -0.92, -0.001, 0.055, 0.003), (0.35, -0.95, -0.001, 0.025, 0.003), (0.55, -0.968, -0.001, 0.008, 0.002)], line=False, proud=(0, -0.002), views=(E_,))
    brush(p, "rust-band", "leaf", "rust", LEAF(4.2), [(0.03, -0.05, 0.002, 0.01, 0.004), (0.038, -0.3, 0.002, 0.022, 0.004), (0.03, -0.55, 0.002, 0.015, 0.004), (0.042, -0.78, 0.002, 0.028, 0.004), (0.034, -0.97, 0.002, 0.016, 0.004)], line=False, views=(E_,))
    for k, v in enumerate((-0.31, -0.8)):
        along(p, f"rust-bloom-{k}", "leaf", "rust-pale", LEAF(4.18), [(0.05, v, 0.002, 0.035, 0.003), (0.11, v + 0.008, 0.002, 0.024, 0.003), (0.17, v, 0.002, 0.007, 0.002)], line=False, views=(E_,), flow=1)
    scratch(p, "scratch-0", 4.3, [(0.9, -0.3), (1.0, -0.42), (1.06, -0.6)])
    scratch(p, "scratch-1", 4.3, [(0.5, -0.15), (0.62, -0.2), (0.78, -0.22)])
    scratch(p, "scratch-2", 4.3, [(0.3, -0.5), (0.36, -0.62), (0.4, -0.76)])
    scratch(p, "scratch-3", 4.3, [(1.25, -0.72), (1.3, -0.8), (1.38, -0.86)])
    scratch(p, "scratch-4", 4.3, [(0.72, -0.62), (0.76, -0.7), (0.74, -0.8)])
    along(p, "notice", "leaf", "plate", LEAF(4.3), [(1.42, -0.5, 0.002, 0.075, 0.003, 6), (1.47, -0.5, 0.002, 0.075, 0.003, 6), (1.5, -0.475, 0.002, 0.048, 0.003, 4), (1.53, -0.462, 0.002, 0.03, 0.003, 3)], views=(E_,), flow=0, cap=(0, 0.004))
    for k, (u, v) in enumerate(((1.8, -0.82), (1.802, -0.9), (1.88, -0.822), (1.878, -0.902))):
        spot(p, f"hole-{k}", "leaf", "hole", LEAF(4.3), (u, v, 0.003), 0.008, views=(E_,))
    along(p, "lever-plate", "leaf", "plate", LEAF(4.5), [(0.963, -0.92, 0.0, 0.02, 0.005, 5), (1.043, -0.922, 0.0, 0.021, 0.005, 5), (1.123, -0.92, 0.0, 0.02, 0.005, 5)], views=(E_,), flow=0)
    spot(p, "keyhole", "leaf", "lever2", LEAF(4.55), (0.99, -0.92, -0.004), 0.009, views=(E_,))
    brush(p, "closer", "leaf", "alu", 4.5, [(1.935, -0.075, -0.018, 0.03, 0.0225, 5), (1.937, -0.19, -0.018, 0.031, 0.0225, 5), (1.935, -0.305, -0.018, 0.03, 0.0225, 5)])
    brush(p, "closer-shade", "leaf", "alu2", 4.55, [(1.922, -0.19, -0.042, 0.008, 0.004), (1.92, -0.25, -0.042, 0.014, 0.004), (1.922, -0.3, -0.042, 0.011, 0.004)], line=False, views=(E_,))
    for k, u in enumerate((0.307, 1.742)):
        along(p, f"hinge-{k}", "jamb-hinge", "zinc", 4.4, [(u - 0.05, -0.001, -0.031, 0.011, 0.016, 4), (u, -0.002, -0.031, 0.012, 0.016, 4), (u + 0.05, -0.001, -0.031, 0.011, 0.016, 4)], line=False, views=(E_, P_) if k else (E_,), flow=0)
        spot(p, f"hinge-pin-{k}", "jamb-hinge", "zinc2", 4.45, (u + 0.055, -0.001, -0.031), 0.009, views=(E_,))
    along(p, "closer-arm", "closer-arm", "zinc2", 4.6, [(0.0, 0.0, 0.008, 0.0125, 0.008), (0.15, 0.002, 0.008, 0.013, 0.008), (0.29, 0.0, 0.008, 0.0125, 0.008)], line=False, flow=0)
    along(p, "closer-link", "closer-link", "zinc", 4.6, [(0.0, 0.0, 0.004, 0.011, 0.008), (0.105, 0.002, 0.004, 0.0115, 0.008), (0.21, 0.0, 0.004, 0.011, 0.008)], line=False, flow=0)
    spot(p, "elbow", "closer-arm", "hole", 4.65, (0.29, 0.0, 0.004), 0.011)
    brush(p, "lever-neck", "lever", "lever", 4.6, [(0.0, 0.0, 0.004, 0.011, 0.011), (0.0, 0.001, -0.025, 0.011, 0.011), (0.0, 0.0, -0.054, 0.011, 0.011)], line=False, views=(F_, P_))
    along(p, "lever", "lever", "lever", 4.6, [(0.0, 0.0, -0.054, 0.011, 0.011), (0.06, 0.003, -0.054, 0.012, 0.011), (0.12, 0.0, -0.054, 0.011, 0.011)], line=False, flow=1)
    spot(p, "lever-core", "lever", "lever2", 4.65, (0.108, 0.0, -0.058), 0.008, views=(E_,))
    along(p, "lever-push", "lever", "lever", 2.2, [(0.0, 0.0, 0.116, 0.011, 0.011), (0.06, 0.003, 0.116, 0.012, 0.011), (0.12, 0.0, 0.116, 0.011, 0.011)], line=False, views=(P_,), flow=1)


def s100(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-0.1, 0.0), (0.4, 0.014), (0.9, 0.006), (1.3, 0.0), (1.38, -0.03), (0.7, -0.055), (0.1, -0.048), (-0.06, -0.03)])
    s.ground(F_, "ground", ROOT, [(-0.48, 0.0), (0.0, 0.014), (0.48, 0.0), (0.56, -0.03), (0.1, -0.055), (-0.44, -0.035)])
    s.ground(P_, "ground", ROOT, [(0.15, -0.42), (0.7, -0.44), (1.22, -0.4), (1.25, 0.0), (1.26, 0.38), (1.34, 0.1), (1.36, -0.42), (1.2, -0.52), (0.6, -0.54), (0.2, -0.49)])
    for j, (z, hz) in enumerate(((-0.35, 0.05), (0.0, 0.0725), (0.35, 0.05)), 1):
        along(p, f"skid-{j}", "pallet", "pallet2", 1, [(0.0, 0.05, z, 0.05, hz, 5), (0.6, 0.054, z, 0.052, hz, 5), (1.2, 0.05, z, 0.05, hz, 5)], line=False, flow=0, cap=(0, 0))
    rise(p, "deck", "pallet", "pallet", 1.3, [(0.6, 0.1, 0, 0.597, 0.397, 9), (0.603, 0.122, 0.004, 0.6, 0.4, 9), (0.6, 0.144, 0, 0.598, 0.398, 9)])
    hide(p, E_, "skid-2", "skid-3"); hide(p, P_, "skid-1", "skid-2", "skid-3")
    brush(p, "deck-shade-plan", "pallet", "pallet2", 1.35, [(1.16, 0.144, -0.38, 0.016, 0.003), (1.15, 0.144, -0.05, 0.03, 0.003), (1.165, 0.144, 0.26, 0.012, 0.003)], line=False, views=(P_,), solid=False)
    for k, z in enumerate((-0.246, 0.082)):
        mark(p, f"deck-joint-{k}", "pallet", 1.4, [(0.03, 0.145, z), (0.6, 0.145, z + 0.006), (1.17, 0.145, z)], ink="pencil-wood", views=(P_,), thick=0.004)

    for k, (x, sway) in enumerate(((0.05, 0.005), (1.15, -0.004)), 1):
        rise(p, f"brace-{k}", "rack", "rack2" if k == 2 else "rack", 1.9, [(x + 0.05 * (3 - 2 * k), 0.144, 0.352, 0.02, 0.03, 4), (x + 0.05 * (3 - 2 * k) + sway, 0.8, 0.19, 0.022, 0.032, 4), (x + 0.05 * (3 - 2 * k), 1.5, 0.015, 0.02, 0.028, 4)], line=k == 1)
        rise(p, f"post-{k}", "rack", "rack", 2, [(x, 0.144, 0.043, 0.03, 0.04, 5), (x + sway, 1.2, 0.044, 0.032, 0.04, 5), (x, 2.25, 0.043, 0.03, 0.04, 5)])
    along(p, "rail-top", "rack", "rack2", 2, [(0.06, 0.0, 0.0, 0.04, 0.02, 5), (0.6, 0.004, 0.0, 0.042, 0.02, 5), (1.1, 0.0, 0.0, 0.04, 0.02, 5)], line=False, flow=0, cap=(0, 0), views=(E_, P_))
    along(p, "rail-mid", "rack", "rack2", 2, [(0.06, -1.17, 0.0, 0.04, 0.02, 5), (0.6, -1.166, 0.0, 0.042, 0.02, 5), (1.1, -1.17, 0.0, 0.04, 0.02, 5)], line=False, flow=0, cap=(0, 0), views=(E_,))
    hide(p, F_, "post-1", "brace-1")

    for name, v, sway, views in (("jamb-hinge", -0.004, 0.003, (E_,)), ("jamb-lock", 0.004, -0.003, (E_, F_))):
        sections = [(0.0, v, 0.019, 0.038, 0.034, 5), (1.0, v + sway, 0.019, 0.039, 0.034, 5), (2.0, v, 0.019, 0.038, 0.034, 5)]
        along(p, f"{name}-paper", name, "leaf", 2.9, sections, line=False, solid=False, views=views, flow=0, cap=(0, 0))
        along(p, name, name, "frame", 3, sections, views=views, flow=0, cap=(0, 0))
    along(p, "head", "head", "frame", 3, [(-0.034, 0.004, 0.019, 0.038, 0.034, 5), (0.5, 0.007, 0.019, 0.039, 0.034, 5), (1.034, 0.004, 0.019, 0.038, 0.034, 5)], views=(E_, P_), flow=0, cap=(0, 0))
    along(p, "jamb-shade", "jamb-lock", "frame2", 3.1, [(0.03, -0.01, -0.016, 0.024, 0.006), (0.6, -0.016, -0.016, 0.018, 0.006), (1.2, -0.026, -0.016, 0.006, 0.004)], line=False, proud=(0, -0.006), views=(E_,))
    along(p, "mortar-lock", "jamb-lock", "mortar", 3.05, [(1.06, -0.04, 0.02, 0.008, 0.022), (1.18, -0.043, 0.024, 0.011, 0.03), (1.3, -0.04, 0.02, 0.008, 0.02)], line=False, views=(E_, F_), flow=1)
    along(p, "mortar-head", "head", "mortar", 3.05, [(0.28, 0.048, 0.02, 0.008, 0.022), (0.42, 0.051, 0.024, 0.011, 0.03), (0.56, 0.048, 0.02, 0.008, 0.022)], line=False, views=(E_, P_), flow=1)

    slab = [(0.0, -0.5, 0.031, 0.4925, 0.0265, 10), (1.0, -0.504, 0.031, 0.495, 0.0265, 10), (1.985, -0.5, 0.031, 0.4925, 0.0265, 10)]
    along(p, "leaf-paper", "leaf", "leaf", LEAF(3.9), slab, line=False, solid=False, flow=0, cap=(0, 0))
    along(p, "leaf", "leaf", "leaf", LEAF(4), slab, flow=0, cap=(0, 0))
    along(p, "leaf-shade", "leaf", "blue", LEAF(4.1), [(0.03, -0.8, 0.0, 0.17, 0.005), (0.2, -0.835, 0.0, 0.14, 0.005), (0.5, -0.91, 0.0, 0.066, 0.005), (0.9, -0.95, 0.0, 0.028, 0.004), (1.25, -0.968, 0.0, 0.01, 0.003)], line=False, proud=(0, -0.004), views=(E_,))
    brush(p, "rust-band", "leaf", "rust", LEAF(4.2), [(0.04, -0.06, 0.0, 0.015, 0.005), (0.05, -0.35, 0.0, 0.03, 0.005), (0.04, -0.65, 0.0, 0.02, 0.005), (0.052, -0.96, 0.0, 0.03, 0.005)], line=False, views=(E_,))
    brush(p, "scratch-0", "leaf", "pencil", LEAF(4.3), [(0.9, -0.3, 0.003, 0.004, 0.004), (1.0, -0.42, 0.003, 0.004, 0.004), (1.06, -0.6, 0.003, 0.004, 0.004)], role="detail", views=(E_,))
    brush(p, "scratch-1", "leaf", "pencil", LEAF(4.3), [(0.34, -0.5, 0.003, 0.004, 0.004), (0.42, -0.64, 0.003, 0.004, 0.004), (0.46, -0.8, 0.003, 0.004, 0.004)], role="detail", views=(E_,))
    along(p, "notice", "leaf", "plate", LEAF(4.3), [(1.42, -0.5, 0.0, 0.075, 0.005, 5), (1.48, -0.495, 0.0, 0.07, 0.005, 5), (1.53, -0.465, 0.0, 0.035, 0.005, 3)], views=(E_,), flow=0, cap=(0, 0.004))
    brush(p, "closer", "leaf", "alu", 4.5, [(1.935, -0.075, -0.018, 0.031, 0.0225, 4), (1.938, -0.19, -0.018, 0.033, 0.0225, 4), (1.935, -0.305, -0.018, 0.031, 0.0225, 4)])
    for k, u in enumerate((0.307, 1.742)):
        along(p, f"hinge-{k}", "jamb-hinge", "zinc2", 4.4, [(u - 0.05, -0.001, -0.031, 0.015, 0.016, 3), (u + 0.05, -0.002, -0.031, 0.015, 0.016, 3)], line=False, views=(E_,), flow=0)
    along(p, "closer-arm", "closer-arm", "zinc2", 4.6, [(0.0, 0.0, 0.008, 0.015, 0.015), (0.29, 0.0, 0.008, 0.015, 0.015)], line=False, flow=0)
    along(p, "closer-link", "closer-link", "zinc2", 4.6, [(0.0, 0.0, 0.004, 0.015, 0.015), (0.21, 0.0, 0.004, 0.015, 0.015)], line=False, flow=0)
    brush(p, "lever-neck", "lever", "lever", 4.6, [(0.0, 0.0, 0.004, 0.015, 0.015), (0.0, 0.001, -0.054, 0.015, 0.015)], line=False, views=(F_, P_))
    along(p, "lever", "lever", "lever", 4.6, [(0.0, 0.0, -0.054, 0.015, 0.015), (0.06, 0.004, -0.054, 0.016, 0.015), (0.12, 0.0, -0.054, 0.015, 0.015)], line=False, flow=1)
    along(p, "lever-push", "lever", "lever", 2.2, [(0.0, 0.0, 0.116, 0.015, 0.015), (0.12, 0.0, 0.116, 0.015, 0.015)], line=False, views=(P_,), flow=0)


def s200(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-0.12, 0.0), (0.5, 0.03), (1.3, 0.0), (1.42, -0.06), (0.6, -0.11), (-0.08, -0.07)])
    s.ground(F_, "ground", ROOT, [(-0.5, 0.0), (0.0, 0.03), (0.5, 0.0), (0.6, -0.06), (0.1, -0.11), (-0.44, -0.07)])
    s.ground(P_, "ground", ROOT, [(0.2, -0.43), (0.8, -0.45), (1.23, -0.4), (1.26, 0.38), (1.4, 0.1), (1.42, -0.44), (1.2, -0.56), (0.5, -0.57)])
    for j, z in enumerate((-0.35, 0.0, 0.35), 1):
        along(p, f"skid-{j}", "pallet", "pallet2", 1, [(0.0, 0.048, z, 0.048, 0.05, 4), (0.6, 0.052, z, 0.05, 0.052, 4), (1.2, 0.048, z, 0.048, 0.05, 4)], line=False, flow=0, cap=(0, 0))
    rise(p, "deck", "pallet", "pallet", 1.3, [(0.6, 0.085, 0, 0.596, 0.396, 8), (0.604, 0.115, 0.005, 0.6, 0.4, 8), (0.6, 0.144, 0, 0.597, 0.397, 8)])
    hide(p, E_, "skid-2", "skid-3"); hide(p, P_, "skid-1", "skid-2", "skid-3")
    for k, x in enumerate((0.05, 1.15), 1):
        rise(p, f"brace-{k}", "rack", "rack2", 1.9, [(x + 0.05 * (3 - 2 * k), 0.144, 0.35, 0.03, 0.032), (x + 0.05 * (3 - 2 * k), 0.8, 0.19, 0.032, 0.034), (x + 0.05 * (3 - 2 * k), 1.5, 0.02, 0.03, 0.03)], line=False)
        rise(p, f"post-{k}", "rack", "rack", 2, [(x, 0.144, 0.043, 0.03, 0.04, 4), (x + 0.006 * (3 - 2 * k), 1.2, 0.045, 0.032, 0.04, 4), (x, 2.25, 0.043, 0.03, 0.04, 4)], line=False)
    along(p, "rail-top", "rack", "rack2", 2, [(0.06, 0.0, 0.0, 0.04, 0.03, 4), (0.6, 0.004, 0.0, 0.04, 0.03, 4), (1.1, 0.0, 0.0, 0.04, 0.03, 4)], line=False, flow=0, cap=(0, 0), views=(E_, P_))
    hide(p, F_, "post-1", "brace-1")
    for name, ink, v in (("jamb-hinge", "frame", -0.004), ("jamb-lock", "frame2", 0.004)):
        along(p, name, name, ink, 3, [(0.0, v, 0.019, 0.04, 0.035, 4), (1.0, v * 2, 0.019, 0.042, 0.035, 4), (2.0, v, 0.019, 0.04, 0.035, 4)], line=False, views=(E_,), flow=0, cap=(0, 0))
    along(p, "jamb-lock", "jamb-lock", "frame", 3, [(0.0, 0.004, 0.019, 0.04, 0.035, 4), (1.0, 0.008, 0.019, 0.042, 0.035, 4), (2.0, 0.004, 0.019, 0.04, 0.035, 4)], views=(F_,), solid=False, flow=0, cap=(0, 0))
    along(p, "head", "head", "frame", 3, [(-0.034, 0.004, 0.019, 0.04, 0.035, 4), (0.5, 0.008, 0.019, 0.042, 0.035, 4), (1.034, 0.004, 0.019, 0.04, 0.035, 4)], line=False, views=(E_, P_), flow=0, cap=(0, 0))
    slab = [(0.0, -0.5, 0.031, 0.4925, 0.03, 8), (1.1, -0.506, 0.031, 0.496, 0.03, 8), (1.985, -0.5, 0.031, 0.4925, 0.03, 8)]
    along(p, "leaf-paper", "leaf", "leaf", LEAF(3.9), slab, line=False, solid=False, flow=0, cap=(0, 0))
    along(p, "leaf", "leaf", "leaf", LEAF(4), slab, flow=0, cap=(0, 0))
    along(p, "leaf-shade", "leaf", "blue", LEAF(4.1), [(0.05, -0.83, -0.006, 0.13, 0.008), (0.3, -0.87, -0.006, 0.1, 0.008), (0.7, -0.93, -0.006, 0.045, 0.007), (1.1, -0.957, -0.006, 0.014, 0.005)], line=False, proud=(0, -0.008), views=(E_,))
    brush(p, "rust-band", "leaf", "rust", LEAF(4.2), [(0.06, -0.1, -0.004, 0.025, 0.008), (0.075, -0.45, -0.004, 0.04, 0.008), (0.06, -0.8, -0.004, 0.03, 0.008)], line=False, views=(E_,))
    brush(p, "closer", "leaf", "alu2", 4.5, [(1.93, -0.075, -0.018, 0.034, 0.025, 4), (1.93, -0.305, -0.018, 0.034, 0.025, 4)], line=False)
    along(p, "closer-arm", "closer-arm", "zinc2", 4.6, [(0.0, 0.0, 0.008, 0.03, 0.03), (0.29, 0.0, 0.008, 0.03, 0.03)], line=False, flow=0)
    along(p, "closer-link", "closer-link", "zinc2", 4.6, [(0.0, 0.0, 0.004, 0.03, 0.03), (0.21, 0.0, 0.004, 0.03, 0.03)], line=False, flow=0)
    along(p, "lever", "lever", "lever", 4.6, [(-0.01, 0.0, -0.04, 0.03, 0.03), (0.06, 0.004, -0.04, 0.032, 0.03), (0.125, 0.0, -0.04, 0.03, 0.03)], line=False, flow=1)


def s500(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-0.2, 0.0), (0.6, 0.05), (1.35, 0.0), (1.5, -0.13), (0.6, -0.2), (-0.12, -0.15)])
    s.ground(F_, "ground", ROOT, [(-0.55, 0.0), (0.0, 0.05), (0.52, 0.0), (0.7, -0.13), (0.0, -0.2), (-0.46, -0.14)])
    s.ground(P_, "ground", ROOT, [(0.3, -0.45), (1.24, -0.42), (1.28, 0.35), (1.5, 0.0), (1.46, -0.55), (0.6, -0.66)])
    rise(p, "pallet", "pallet", "pallet", 1, [(0.6, 0.0, 0, 0.594, 0.394, 5), (0.606, 0.07, 0.006, 0.6, 0.4, 5), (0.6, 0.144, 0, 0.595, 0.395, 5)], line=False)
    rise(p, "pallet-touch", "pallet", "pallet2", 1.1, [(1.03, 0.01, -0.03, 0.03, 0.36, 4), (1.07, 0.05, -0.04, 0.115, 0.365, 4), (1.1, 0.09, -0.04, 0.09, 0.36, 4), (1.13, 0.135, -0.03, 0.03, 0.34, 4)], line=False, views=(E_,), flow=1)
    for k, x in enumerate((0.042, 1.157), 1):
        rise(p, f"brace-{k}", "rack", "rack2", 1.9, [(x + 0.075 * (3 - 2 * k), 0.144, 0.34, 0.0375, 0.04), (x + 0.075 * (3 - 2 * k), 0.8, 0.19, 0.04, 0.042), (x + 0.075 * (3 - 2 * k), 1.5, 0.03, 0.0375, 0.04)], line=False, views=(F_, P_))
        rise(p, f"post-{k}", "rack", "rack", 2, [(x, 0.144, 0.043, 0.0375, 0.04, 3), (x, 1.2, 0.045, 0.04, 0.04, 3), (x, 2.25, 0.043, 0.0375, 0.04, 3)], line=False)
    along(p, "rail-top", "rack", "rack2", 2, [(0.06, 0.0, 0.018, 0.04, 0.0375, 3), (0.6, 0.0, 0.018, 0.04, 0.0375, 3), (1.1, 0.0, 0.018, 0.04, 0.0375, 3)], line=False, flow=0, cap=(0, 0), views=(E_, P_))
    hide(p, F_, "post-1", "brace-1")
    along(p, "jamb-hinge", "jamb-hinge", "frame", 3, [(0.0, -0.004, 0.015, 0.038, 0.0375, 3), (1.0, -0.004, 0.015, 0.04, 0.0375, 3), (1.96, -0.004, 0.015, 0.038, 0.0375, 3)], line=False, views=(E_,), flow=0, cap=(0, 0))
    lock = [(0.0, 0.004, 0.015, 0.038, 0.0375, 3), (1.0, 0.004, 0.015, 0.04, 0.0375, 3), (1.96, 0.004, 0.015, 0.038, 0.0375, 3)]
    along(p, "jamb-lock", "jamb-lock", "frame2", 3, lock, line=False, views=(E_,), flow=0, cap=(0, 0))
    along(p, "jamb-lock", "jamb-lock", "frame", 3, lock, views=(F_,), solid=False, flow=0, cap=(0, 0))
    top = [(-0.034, -0.004, 0.015, 0.038, 0.0375, 3), (0.5, 0.0, 0.015, 0.04, 0.0375, 3), (1.034, -0.004, 0.015, 0.038, 0.0375, 3)]
    along(p, "head", "head", "frame", 3, top, line=False, views=(E_,), flow=0, cap=(0, 0))
    along(p, "head", "head", "frame", 3, top, views=(P_,), solid=False, flow=0, cap=(0, 0))
    slab = [(0.0, -0.5, 0.051, 0.458, 0.0375, 6), (1.1, -0.508, 0.051, 0.464, 0.0375, 6), (1.958, -0.5, 0.051, 0.458, 0.0375, 6)]
    along(p, "leaf-paper", "leaf", "leaf", LEAF(3.9), slab, line=False, solid=False, views=(E_,), flow=0, cap=(0, 0))
    along(p, "leaf", "leaf", "leaf", 4, slab, views=(E_,), flow=0, cap=(0, 0))
    along(p, "leaf", "leaf", "leaf", 2.5, slab, line=False, views=(F_, P_), solid=False, flow=0, cap=(0, 0))
    along(p, "drop", "leaf", "blue", 4.1, [(0.1, -0.8, -0.0, 0.1, 0.02), (0.3, -0.82, -0.0, 0.12, 0.024), (0.6, -0.88, -0.0, 0.06, 0.02), (0.85, -0.915, -0.0, 0.015, 0.012)], line=False, proud=(0, -0.03), views=(E_,))
    brush(p, "closer", "leaf", "alu2", 4.5, [(1.93, -0.08, -0.081, 0.055, 0.095, 3), (1.93, -0.43, -0.081, 0.055, 0.095, 3)], line=False)
    along(p, "lever", "lever", "lever", 4.6, [(-0.02, 0.0, -0.04, 0.05, 0.04), (0.06, 0.0, -0.04, 0.055, 0.04), (0.13, 0.0, -0.04, 0.05, 0.04)], line=False, flow=1, cap=(0.01, 0.01))


def words(*pairs):
    return [tuple(pair) for pair in pairs]


SHEETS = [
    (50, s50,
     words(("The door as it stands in the yard, pull face to the viewer, painted wet: the leaf a tall sheet of bare paper in pencil, shadow-blue with a deeper core climbing the lock edge from the bottom, a sienna rust band with two pale blooms along the bottom edge, "
            "five pencil scratches, the torn notice plate, four dark fixing holes; the frame is a pale neutral wash that turns dark on the lock jamb, with ochre mortar on its back; closer, scissor arm, hinges and the black lever are small strokes; "
            "the rack is warm sienna timber, the pallet ochre with darker blocks on the shadow side.",
            "Die Tür, wie sie im Hof steht, die Ziehseite zum Betrachter, nass gemalt: das Blatt ein hohes Blatt blankes Papier in Bleistift, Schattenblau mit tieferem Kern, das von unten die Schlosskante hinaufsteigt, "
            "ein Rostband in Siena mit zwei hellen Blüten am unteren Rand, fünf Bleistiftkratzer, das abgerissene Hinweisschild, vier dunkle Befestigungslöcher; die Zarge ist eine helle neutrale Lavierung, "
            "die am Schlossschenkel dunkel wird, mit ockerfarbenem Mörtel im Rücken; Türschliesser, Scherenarm, Bänder und der schwarze Drücker sind kleine Striche; "
            "das Gestell ist warmes Holz in Siena, die Palette ocker mit dunkleren Klötzen auf der Schattenseite."),
           ("Leaf 0.985 x 1.985 m in a frame 1.07 x 2.04 m, on a pallet 1.20 x 0.80 x 0.144 m, 2.25 m high with the rack. Hinges are painted 24 mm wide, the lever 22 mm, closer arms 25 and 22 mm, mortar remnants 14 mm thick, pencil 6 mm.",
            "Blatt 0,985 x 1,985 m in einer Zarge 1,07 x 2,04 m, auf einer Palette 1,20 x 0,80 x 0,144 m, mit Gestell 2,25 m hoch. Bänder sind 24 mm breit gemalt, der Drücker 22 mm, Schliesserarme 25 und 22 mm, Mörtelreste 14 mm dick, Bleistift 6 mm."),
           ("Lip and core of the leaf are one slab; the frame section is a plain bar; the five deck boards are one wash with four pencil joints in plan; three mortar remnants stand for nine; lever plate and keyhole are one small plate with a dot.",
            "Überschlag und Kern des Blatts sind eine Tafel; das Zargenprofil ist ein schlichter Stab; die fünf Deckbretter sind eine Lavierung mit vier Bleistiftfugen im Grundriss; drei Mörtelreste stehen für neun; "
            "Drückerschild und Schlüsselloch sind ein kleines Schild mit Punkt."),
           ("Approval plate (hidden in the rebate), the lever plate of the push side, leaf halves of the hinges, closer spindle, face corners of the frame.",
            "Zulassungsschild (im Falz verborgen), das Drückerschild der Drückseite, Blatthälften der Bänder, Schliesserachse, Stirnecken der Zarge.")),
     words(("About seventy-five soft bodies: pallet board by board on nine blocks, the rack with posts, rails, raking braces and toe cleats, the frame of three bars, the leaf slab with a blue fin and core proud on its pull face, "
            "rust band and blooms, plate, holes, closer with arm, link and shoe, two hinges, both levers.",
            "Rund fünfundsiebzig weiche Körper: die Palette Brett für Brett auf neun Klötzen, das Gestell mit Pfosten, Riegeln, Schrägstreben und Fussleisten, die Zarge aus drei Stäben, die Blatttafel mit einer blauen Fahne und ihrem Kern "
            "auf der Ziehseite, Rostband und Blüten, Schild, Löcher, Türschliesser mit Arm, Lenker und Gleitstück, zwei Bänder, beide Drücker."),
           ("As the 1:50 drawing; the blue fin stands 4 mm proud of the leaf, its core 6 mm, the rust band 4 mm, the dark fin of the lock jamb 6 mm.",
            "Wie die Zeichnung 1:50; die blaue Fahne steht 4 mm vor dem Blatt, ihr Kern 6 mm, das Rostband 4 mm, die dunkle Fahne des Schlossschenkels 6 mm."),
           ("The leaf is one slab 53 mm thick; scratches are graphite strokes on it.", "Das Blatt ist eine Tafel von 53 mm; Kratzer sind Graphitstriche darauf."),
           ("Deck joints, grain and nails (pencil on the paper), deck shade, ground wash.", "Deckfugen, Maserung und Nägel (Bleistift auf dem Papier), Deckschatten, Bodenlavierung."))),
    (100, s100,
     words(("Half the size, a bigger brush: the paper leaf with one blue fin up the lock edge and the rust band, two scratches and the torn plate; the frame keeps the pencil, hinges, closer arm and lever are dark strokes; "
            "posts in pencil, rails and the far brace dark sienna without a line; the pallet is a deck on three darker skids.",
            "Halbe Grösse, grösserer Pinsel: das Papierblatt mit einer blauen Fahne an der Schlosskante und dem Rostband, zwei Kratzer und das abgerissene Schild; die Zarge behält den Bleistift, Bänder, Schliesserarm und Drücker sind dunkle Striche; "
            "Pfosten in Bleistift, Riegel und die hintere Strebe dunkles Siena ohne Linie; die Palette ist ein Deck auf drei dunkleren Kufen."),
           ("Envelope 1.20 x 0.80 x 2.25 m. Hinges, lever and closer arms are painted 30 mm wide, mortar remnants 22 mm thick, pencil 8 mm.", "Hülle 1,20 x 0,80 x 2,25 m. Bänder, Drücker und Schliesserarme sind 30 mm breit gemalt, Mörtelreste 22 mm dick, Bleistift 8 mm."),
           ("Blocks, runners and cross boards are three skids; the deck is one wash with two pencil joints; two mortar remnants.", "Klötze, Kufenbretter und Querbretter sind drei Kufen; das Deck ist eine Lavierung mit zwei Bleistiftfugen; zwei Mörtelreste."),
           ("Toe cleats, the core of the shade, rust blooms, three scratches, fixing holes, lever plate and keyhole, closer shoe and elbow, hinge pins.",
            "Fussleisten, der Kern des Schattens, Rostblüten, drei Kratzer, Befestigungslöcher, Drückerschild und Schlüsselloch, Gleitstück und Gelenk des Schliessers, Bandstifte.")),
     words(("Thirty-two soft bodies: deck on three skids, two posts, two rails, two braces, three frame bars with a dark fin, the leaf with blue fin and rust band, plate, closer, arm and link, two hinges, both levers, two mortar remnants.",
            "Zweiunddreissig weiche Körper: Deck auf drei Kufen, zwei Pfosten, zwei Riegel, zwei Streben, drei Zargenstäbe mit dunkler Fahne, das Blatt mit blauer Fahne und Rostband, Schild, Türschliesser, Arm und Lenker, zwei Bänder, beide Drücker, zwei Mörtelreste."),
           ("As the 1:100 drawing; the blue fin stands 9 mm proud of the leaf, the rust band 5 mm, the dark fin of the jamb 12 mm.", "Wie die Zeichnung 1:100; die blaue Fahne steht 9 mm vor dem Blatt, das Rostband 5 mm, die dunkle Fahne des Schenkels 12 mm."),
           ("Each skid is one bar; hinges are single blocks.", "Jede Kufe ist ein Stab; die Bänder sind einzelne Klötze."),
           ("Deck joints (pencil), deck shade, ground wash.", "Deckfugen (Bleistift), Deckschatten, Bodenlavierung."))),
    (200, s200,
     words(("One wash per mass: the leaf is the one paper sheet in pencil with a blue fin and the rust band as a single sienna touch; frame, posts and rail are strokes without a line, the lock jamb dark; "
            "closer and lever are two dark marks, the scissor arm a hook in plan; the pallet one ochre deck in pencil on darker skids.",
            "Eine Lavierung je Masse: das Blatt ist das eine Papierblatt in Bleistift mit blauer Fahne und dem Rostband als einzelnem Sienatupfer; Zarge, Pfosten und Riegel sind Striche ohne Linie, der Schlossschenkel dunkel; "
            "Türschliesser und Drücker sind zwei dunkle Marken, der Scherenarm ein Haken im Grundriss; die Palette ein ockerfarbenes Deck in Bleistift auf dunkleren Kufen."),
           ("Envelope 1.20 x 0.80 x 2.25 m. Frame bars are painted 80 mm wide, closer arms and lever 60 mm (0.3 mm on paper), braces 60 mm, the rust band 60 mm.",
            "Hülle 1,20 x 0,80 x 2,25 m. Zargenstäbe sind 80 mm breit gemalt, Schliesserarme und Drücker 60 mm (0,3 mm auf dem Papier), Streben 60 mm, das Rostband 60 mm."),
           ("The pallet is deck and three skids; the closer is one block; the lever pair is one stroke.", "Die Palette ist Deck und drei Kufen; der Türschliesser ist ein Klotz; das Drückerpaar ist ein Strich."),
           ("Mid rail, hinges, plate, scratches, holes, mortar, every pencil detail.", "Mittlerer Riegel, Bänder, Schild, Kratzer, Löcher, Mörtel, jedes Bleistiftdetail.")),
     words(("Nineteen soft bodies: deck and three skids, two posts, top rail, two braces, three frame bars, the leaf with blue fin and rust touch, closer, arm, link and lever.",
            "Neunzehn weiche Körper: Deck und drei Kufen, zwei Pfosten, oberer Riegel, zwei Streben, drei Zargenstäbe, das Blatt mit blauer Fahne und Rosttupfer, Türschliesser, Arm, Lenker und Drücker."),
           ("As the 1:200 drawing; the blue fin stands 20 mm proud of the leaf, the rust touch 16 mm.", "Wie die Zeichnung 1:200; die blaue Fahne steht 20 mm vor dem Blatt, der Rosttupfer 16 mm."),
           ("The leaf is a slab of 60 mm; braces are round strokes.", "Das Blatt ist eine Tafel von 60 mm; die Streben sind runde Striche."),
           ("The ground wash (paint on the paper).", "Die Bodenlavierung (Farbe auf dem Papier)."))),
    (500, s500,
     words(("The sign of the object, under five millimetres on the paper: a tall paper sheet in pencil with a blue drop at the lower lock edge and one dark point for the lever, a grey edge of frame, dark on the right, "
            "between two warm post strokes under a sienna rail, on a pale ochre blot of pallet over a blue dash; from the side an upright stroke with a raking sienna brace.",
            "Das Zeichen des Gegenstands, unter fünf Millimetern auf dem Papier: ein hohes Papierblatt in Bleistift mit einem blauen Tropfen an der unteren Schlosskante und einem dunklen Punkt für den Drücker, ein grauer Zargenrand, rechts dunkel, "
            "zwischen zwei warmen Pfostenstrichen unter einem Riegel in Siena, auf einem hellen Ockerfleck Palette über einem blauen Strich; von der Seite ein stehender Strich mit schräger Strebe in Siena."),
           ("Envelope 1.20 x 0.80 x 2.25 m. Posts and braces are painted 75 mm wide, the lever 100 mm, the closer 110 mm high with its folded arm, leaf and frame 75 mm thick.",
            "Hülle 1,20 x 0,80 x 2,25 m. Pfosten und Streben sind 75 mm breit gemalt, der Drücker 100 mm, der Türschliesser mit eingeklapptem Arm 110 mm hoch, Blatt und Zarge 75 mm dick."),
           ("The pallet is one blot; closer and folded arm are one block on the leaf; the lever pair is one point.", "Die Palette ist ein Fleck; Türschliesser und eingeklappter Arm sind ein Klotz am Blatt; das Drückerpaar ist ein Punkt."),
           ("Mid rail, the separate closer arms, rust, every trace of use and every pencil line but the contour of the leaf.", "Mittlerer Riegel, die einzelnen Schliesserarme, Rost, jede Gebrauchsspur und jede Bleistiftlinie ausser der Kontur des Blatts.")),
     words(("Fourteen bodies: the pallet block with an ochre touch, two posts, rail, two braces, three frame bars, the leaf with a blue drop proud on its lower lock corner, the closer block and the lever.",
            "Vierzehn Körper: der Palettenblock mit Ockertupfer, zwei Pfosten, Riegel, zwei Streben, drei Zargenstäbe, das Blatt mit einem blauen Tropfen, der an der unteren Schlossecke vorsteht, der Schliesserklotz und der Drücker."),
           ("As the 1:500 drawing; the blue drop stands 50 mm proud of the leaf.", "Wie die Zeichnung 1:500; der blaue Tropfen steht 50 mm vor dem Blatt."),
           ("The leaf is a slab of 75 mm; braces are round strokes.", "Das Blatt ist eine Tafel von 75 mm; die Streben sind runde Striche."),
           ("The ground dash (paint on the paper).", "Der Bodenstrich (Farbe auf dem Papier)."))),
]
only = [int(a) for a in sys.argv[1:]]
for scale, artist, drawn, modelled in SHEETS:
    if only and scale not in only: continue
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
