"""🪟 Aquarell sheets of the reclaimed roof window (🧱️components/reclaimed-roof-window): four scales, each drawn for itself."""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, text
from garden import Garden
from ra33_joinery import pool

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-23"
PATH, ROOT = "🧱️components/reclaimed-roof-window", "yard"
PINE, ALU, GLASS, SEAL, ZINC, ANO, WOOD = "pine-lacquered", "aluminium-coated", "glass", "edge-seal", "steel-galvanised", "aluminium-anodised", "softwood-weathered"
INK = {
    "grey": (WOOD, "neutral-tint-pale", .85), "dark": (WOOD, "neutral-tint", .6), "warm": (WOOD, "burnt-sienna-pale", .85), "sienna": (WOOD, "burnt-sienna", .65), "core": (WOOD, "sepia", .5),
    "alu": (ALU, "neutral-tint-pale", .85), "alu2": (ALU, "shadow-blue", .7), "pit": (ALU, "sepia", .5), "pine": (PINE, "yellow-ochre-pale", .88), "pine2": (PINE, "yellow-ochre", .68),
    "glass": (GLASS, "paper", .95), "sky": (GLASS, "ultramarine-pale", .75), "deep": (GLASS, "ultramarine", .6), "dirt": (GLASS, "yellow-ochre-pale", .85),
    "zinc": (ZINC, "ultramarine-pale", .8), "zinc2": (ZINC, "neutral-tint", .55), "rust": (ZINC, "burnt-sienna", .65),
    "bar": (ANO, "neutral-tint-pale", .8), "bar2": (ANO, "neutral-tint", .55), "worn": (ANO, "paper", .95), "collar": (SEAL, "neutral-tint", .5),
    "pencil": (ALU, "graphite", .35), "pencil-wood": (WOOD, "graphite", .35), "white": (ALU, "paper", .95),
}
NOTES = text(
    "Reclaimed centre-pivot roof window leaning in its timber rest on a pallet, painted wet: the chalked aluminium covers are a pale neutral wash with shadow-blue on the shadow side, the pane is bare paper with one ultramarine reflection, "
    "the yellowed pine shows ochre on the jamb side, the weathered rest is warm sienna against the grey pallet. Flashing remnants, bracket lugs, the pressed-in hood end, the control bar worn bright and the dirt runs on the glass stay as touches of the brush.",
    "Wiederverwendetes Schwingfenster für das Dach, im Lehnbock auf einer Palette, nass gemalt: die ausgekreideten Aluminiumbleche sind eine helle neutrale Lavierung mit Schattenblau auf der Schattenseite, "
    "die Scheibe ist blankes Papier mit einer Spiegelung in Ultramarin, die vergilbte Kiefer zeigt sich ockerfarben an der Rahmenseite, der verwitterte Lehnbock steht in warmem Siena gegen die graue Palette. "
    "Eindeckrahmenreste, Montagewinkel, das eingedrückte Haubenende, die blank gegriffene Griffleiste und die Schmutzläufe auf dem Glas bleiben als Pinseltupfer.")


def hide(p, view, *ids):
    """🙈 Takes bodies out of the one view in which another part covers them completely."""
    p.s.views[view] = [shape for shape in p.s.views[view] if shape["id"] not in ids]


def loft(p, id, bone, ink, z, sections, **more):
    """🫧 A soft body along its bone (u, v, w, half depth, half width[, exponent]) in an ink of the palette, the same in drawing and model."""
    material, swatch, tone = INK[ink]
    p.soft(id, bone, sections, swatch, material, tone, z, **{"flow": 2, "cap": (0.003, 0.003), **more})


def line(p, id, bone, ink, z, points, role="body", **more):
    """🖌️ One brush or pencil line through bone-frame points (u, v, w, half thickness, half width)."""
    material, swatch, tone = INK[ink]
    p.tube(id, bone, points, swatch, material, tone, z, role=role, tips=False, **more)


def beam(p, id, bone, ink, z, points, line=True):
    """🪵 A board lying across the asset: world points (x, y, z, half x, half y[, exponent]) along z, so its plan keeps square ends."""
    material, swatch, tone = INK[ink]
    p.tube(id, bone, [(*p.local(bone, q[:3]), *q[3:]) for q in points], swatch, material, tone, z, line=line, tips=False)


def s50(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-0.1, 0.0), (0.2, 0.008), (0.6, 0.004), (0.93, 0.0), (0.97, -0.018), (0.6, -0.03), (0.2, -0.026), (-0.06, -0.02)])
    s.ground(F_, "ground", ROOT, [(-0.7, 0.0), (-0.2, 0.008), (0.3, 0.004), (0.73, 0.0), (0.78, -0.018), (0.3, -0.03), (-0.3, -0.026), (-0.66, -0.02)])
    s.ground(P_, "ground", ROOT, [(0.1, -0.6), (0.5, -0.612), (0.8, -0.59), (0.81, 0.3), (0.84, 0.5), (0.9, 0.2), (0.93, -0.55), (0.82, -0.7), (0.4, -0.71), (0.14, -0.67)])
    for i, x, hx in ((1, 0.05, 0.05), (2, 0.4, 0.0725), (3, 0.75, 0.05)):
        p.cloud(f"bottom-{i}", "pallet", "dark" if i == 3 else "grey", 1, (x, 0.0, 0, hx - 0.002, 0.597, 8), (x + 0.002, 0.012, 0.003, hx, 0.6, 8), (x, 0.023, 0, hx - 0.001, 0.598, 8))
        for j, z, hz in ((1, -0.5275, 0.0725), (2, 0.0, 0.0725), (3, 0.5275, 0.0725)):
            p.cloud(f"block-{i}{j}", "pallet", "dark" if i == 3 else "warm", 1.2, (x, 0.022, z, hx - 0.003, hz - 0.002, 6), (x - 0.002, 0.06, z + 0.002, hx, hz, 6), (x + 0.001, 0.1, z, hx - 0.002, hz - 0.003, 6))
    for j, z in ((1, -0.5275), (2, 0.0), (3, 0.5275)):
        p.cloud(f"stringer-{j}", "pallet", "grey", 1.4, (0.4, 0.1, z, 0.398, 0.071, 8), (0.401, 0.111, z, 0.4, 0.0725, 8), (0.4, 0.122, z, 0.398, 0.071, 8))
    p.cloud("deck", "pallet", "grey", 1.6, (0.307, 0.122, 0, 0.305, 0.597, 9), (0.309, 0.134, 0.002, 0.307, 0.6, 9), (0.307, 0.145, 0, 0.305, 0.598, 9))
    beam(p, "front-board", "pallet", "grey", 1.7, [(0.7275, 0.1335, -0.6, 0.071, 0.0115, 6), (0.729, 0.134, -0.2, 0.0725, 0.0115, 6), (0.727, 0.1335, 0.2, 0.072, 0.0115, 6), (0.7275, 0.1335, 0.52, 0.071, 0.0115, 6)])
    p.cloud("front-board-stub", "pallet", "grey", 1.7, (0.697, 0.122, 0.56, 0.04, 0.039, 5), (0.698, 0.134, 0.561, 0.042, 0.04, 5), (0.697, 0.145, 0.56, 0.04, 0.038, 5))
    pool(p, {"bottom-1", "bottom-2", "bottom-3", "block-31", "block-32", "block-33", "stringer-1", "stringer-2", "stringer-3", "front-board-stub"})
    hide(p, E_, "block-12", "block-13", "block-22", "block-23", "block-32", "block-33", "stringer-2", "stringer-3")
    hide(p, F_, "block-11", "block-12", "block-13", "block-21", "block-22", "block-23", "bottom-1", "bottom-2")
    hide(p, P_, *[f"block-{i}{j}" for i in (1, 2, 3) for j in (1, 2, 3)], "bottom-1", "bottom-2", "bottom-3", "stringer-1", "stringer-2", "stringer-3")
    s.glaze(E_, "deck-shade", "pallet", [(0.5, 0.128), (0.66, 0.136), (0.795, 0.132), (0.796, 0.104, K), (0.6, 0.106)], "neutral-tint", .65, 1.8)
    s.glaze(F_, "deck-shade", "pallet", [(0.05, 0.128), (0.36, 0.137), (0.515, 0.133), (0.516, 0.105, K), (0.2, 0.107)], "neutral-tint", .65, 1.8)
    s.glaze(P_, "deck-shade", "pallet", [(0.69, -0.58), (0.785, -0.585, K), (0.788, 0.3), (0.765, 0.44), (0.752, 0.1), (0.745, -0.3)], "neutral-tint", .65, 1.8)
    s.glaze(P_, "deck-cool", "pallet", [(0.63, -0.37), (0.66, -0.4), (0.668, 0.0), (0.66, 0.36), (0.636, 0.38), (0.642, 0.0)], "shadow-blue", .7, 1.85)
    s.glaze(P_, "break", "pallet", [(0.738, 0.522), (0.762, 0.53), (0.79, 0.523), (0.775, 0.548), (0.745, 0.556)], "sepia", .5, 1.9)
    for k, x in enumerate((0.166, 0.307, 0.493)):
        s.pencil(P_, f"deck-joint-{k}", "pallet", [(x, -0.58), (x + 0.004, -0.1), (x - 0.003, 0.3), (x + 0.002, 0.585)], 1.9)
    s.pencil(P_, "deck-nails", "pallet", [(0.05, -0.53), (0.06, -0.528)], 1.9)
    s.pencil(E_, "block-grain", "pallet", [(0.02, 0.04), (0.05, 0.05), (0.08, 0.043)], 1.9)
    s.pencil(F_, "block-grain", "pallet", [(-0.57, 0.05), (-0.53, 0.06), (-0.48, 0.052)], 1.9)

    for side, z in (("left", 0.25), ("right", -0.25)):
        p.cloud(f"base-{side}", "rest", "warm", 2, (0.24, 0.144, z, 0.218, 0.021, 6), (0.242, 0.167, z, 0.22, 0.0225, 6), (0.24, 0.19, z, 0.218, 0.021, 6))
        p.cloud(f"brace-{side}", "rest", "warm", 2.2, (0.06, 0.146, z, 0.0235, 0.0215, 5), (0.128, 0.42, z + 0.003, 0.025, 0.0225, 5), (0.2, 0.73, z - 0.002, 0.0235, 0.0225, 5), (0.2725, 1.014, z, 0.023, 0.0215, 5))
        p.cloud(f"post-{side}", "rest", "warm", 2.4, (0.484, 0.146, z, 0.036, 0.0215, 5), (0.403, 0.53, z - 0.003, 0.0375, 0.0225, 5), (0.318, 0.93, z + 0.002, 0.036, 0.0225, 5), (0.2377, 1.304, z, 0.0355, 0.0215, 5))
        p.cloud(f"post-low-{side}", "rest", "sienna", 2.5, (0.49, 0.16, z - 0.004, 0.026, 0.0205, 4), (0.452, 0.33, z - 0.005, 0.03, 0.021, 4), (0.418, 0.5, z - 0.004, 0.017, 0.0195, 4))
    p.cloud("rail-lower", "rest", "warm", 2.1, (0.3886, 0.228, 0, 0.0115, 0.27, 4), (0.378, 0.278, 0.003, 0.0125, 0.2725, 4), (0.368, 0.326, 0, 0.0115, 0.27, 4))
    p.cloud("rail-upper", "rest", "warm", 2.1, (0.243, 0.913, 0, 0.0115, 0.27, 4), (0.2325, 0.962, -0.003, 0.0125, 0.2725, 4), (0.2225, 1.01, 0, 0.0115, 0.27, 4))
    beam(p, "cleat", "rest", "grey", 2.6, [(0.6625, 0.1645, -0.45, 0.0215, 0.02, 5), (0.664, 0.165, -0.1, 0.0225, 0.0205, 5), (0.662, 0.1645, 0.2, 0.022, 0.02, 5), (0.6625, 0.1645, 0.45, 0.0215, 0.02, 5)])
    beam(p, "cleat-shade", "rest", "dark", 2.7, [(0.672, 0.16, -0.2, 0.0135, 0.012, 4), (0.674, 0.161, 0.1, 0.014, 0.014, 4), (0.672, 0.16, 0.44, 0.0135, 0.013, 4)])
    pool(p, {"post-low-left", "post-low-right", "cleat-shade", "rail-lower", "rail-upper"})
    hide(p, E_, "base-left", "brace-left", "post-left", "post-low-left")
    s.pencil(E_, "post-grain", "rest", [(0.455, 0.27), (0.4, 0.55), (0.352, 0.76)], 2.8)
    s.pencil(E_, "brace-grain", "rest", [(0.1, 0.3), (0.15, 0.52), (0.19, 0.69)], 2.8)
    s.pencil(E_, "post-nails", "rest", [(0.25, 0.95), (0.243, 0.975)], 2.8)
    s.glaze(E_, "brace-foot", "rest", [(0.045, 0.15), (0.08, 0.15), (0.108, 0.27), (0.085, 0.3)], "burnt-sienna", .65, 2.3)
    s.glaze(P_, "base-shade", "rest", [(0.03, -0.268), (0.21, -0.27), (0.215, -0.252), (0.04, -0.25)], "burnt-sienna", .65, 2.3)

    loft(p, "jamb-left", "frame", "pine", 3, [(0.0, -0.0525, 0.374, 0.0525, 0.016, 6), (0.6, -0.0535, 0.375, 0.0525, 0.016, 6), (1.18, -0.0525, 0.374, 0.0525, 0.016, 6)], views=())
    loft(p, "head", "frame", "pine", 3, [(1.148, -0.0525, 0.0, 0.0525, 0.358, 6), (1.18, -0.0525, 0.0, 0.0525, 0.358, 6)], views=())
    loft(p, "frame-sill", "frame", "pine", 3, [(0.0, -0.043, 0.0, 0.043, 0.358, 6), (0.032, -0.043, 0.0, 0.043, 0.358, 6)], views=())
    jamb = [(0.0, -0.0525, -0.374, 0.0525, 0.016, 6), (0.4, -0.0545, -0.375, 0.053, 0.016, 6), (0.8, -0.0515, -0.374, 0.0525, 0.016, 6), (1.18, -0.0525, -0.374, 0.0525, 0.016, 6)]
    for name in ("jamb-paper", "jamb-paper-2"):
        loft(p, name, "frame", "white", 7.8, jamb, line=False, solid=False, views=(E_,))
    loft(p, "jamb-right", "frame", "pine", (8, 3, 3), jamb, views=(E_,))
    loft(p, "jamb-low", "frame", "pine2", (8.1, 3, 3), [(0.02, -0.07, -0.3895, 0.03, 0.003), (0.22, -0.074, -0.3895, 0.026, 0.003), (0.5, -0.082, -0.3895, 0.012, 0.003)], line=False, views=(E_,), proud=(0, -0.002))
    for side, w, z in (("left", 0.368, 4), ("right", -0.368, (8.2, 4, 4))):
        loft(p, f"cover-{side}", "frame", "alu", z, [(0.0, -0.1115, w, 0.008, 0.021, 5), (0.5, -0.1125, w + 0.001, 0.0085, 0.022, 5), (1.075, -0.1115, w, 0.008, 0.021, 5)])
    loft(p, "sill-cover", "frame", "alu2", 4.1, [(0.0, -0.09, 0.0, 0.008, 0.357, 5), (0.036, -0.091, 0.004, 0.0085, 0.358, 5)], line=False)
    loft(p, "hood", "frame", "alu", (8.4, 6, 6), [(1.07, -0.115, -0.06, 0.0105, 0.329, 5), (1.125, -0.119, -0.058, 0.0125, 0.33, 5), (1.181, -0.119, -0.06, 0.0135, 0.329, 5)])
    loft(p, "hood-dent", "frame", "alu", (2.9, 6.1, 6.1), [(1.07, -0.111, 0.331, 0.0075, 0.058, 4), (1.125, -0.112, 0.33, 0.0075, 0.06, 4), (1.181, -0.113, 0.331, 0.008, 0.058, 4)])
    loft(p, "hood-shade", "frame", "alu2", (8.5, 6.2, 6.2), [(1.074, -0.117, 0.05, 0.009, 0.2), (1.09, -0.119, 0.07, 0.01, 0.26), (1.104, -0.117, 0.1, 0.009, 0.19)], line=False, proud=(-0.006, 0))
    loft(p, "dent-pit", "frame", "pit", (2.95, 6.3, 6.3), [(1.1, -0.114, 0.3, 0.006, 0.012), (1.12, -0.115, 0.31, 0.007, 0.02), (1.142, -0.114, 0.305, 0.006, 0.011)], line=False, proud=(-0.004, 0))
    line(p, "dent-crease", "frame", "pencil", (2.96, 6.4, 6.4), [(1.085, -0.121, 0.275, 0.003, 0.003), (1.12, -0.121, 0.262, 0.003, 0.003), (1.165, -0.121, 0.272, 0.003, 0.003)], role="detail")
    for side, w in (("left", 0.372), ("right", -0.372)):
        p.dot(f"hinge-{side}", "frame", (0.59, -0.066, w), 0.029, "neutral-tint", ZINC, .55, (8.6, 5.9, 5.9) if w < 0 else (2.8, 5.9, 5.9), squash=(1, 0.62))
        for level, u in (("bottom", 0.08), ("top", 1.01)):
            sign = 1 if w > 0 else -1
            loft(p, f"lug-{level}-{side}", "frame", "zinc", (8.7, 3.6, 3.6) if w < 0 else (2.7, 3.6, 3.6), [(u, -0.046, sign * 0.4225, 0.0075, 0.031, 4), (u + 0.046, -0.047, sign * 0.4235, 0.0075, 0.0325, 4), (u + 0.09, -0.046, sign * 0.4225, 0.0075, 0.031, 4)])
            loft(p, f"lug-leg-{level}-{side}", "frame", "zinc", (8.7, 3.5, 3.5) if w < 0 else (2.7, 3.5, 3.5), [(u, -0.074, sign * 0.3965, 0.0295, 0.007, 4), (u + 0.09, -0.075, sign * 0.3965, 0.0305, 0.007, 4)])
    hide(p, E_, "lug-bottom-left", "lug-top-left", "lug-leg-bottom-left", "lug-leg-top-left", "hinge-left", "cover-left")
    loft(p, "lug-rust", "frame", "rust", (8.75, 3.7, 3.7), [(0.05, -0.05, 0.43, 0.006, 0.012), (0.066, -0.051, 0.432, 0.007, 0.02), (0.082, -0.05, 0.43, 0.006, 0.013)], line=False, proud=(-0.003, 0), views=(F_, P_))
    loft(p, "flashing-right", "frame", "alu", (8.3, 3.8, 3.8), [(0.25, -0.0555, -0.428, 0.0075, 0.037, 4), (0.6, -0.057, -0.431, 0.0075, 0.04, 4), (0.95, -0.0555, -0.428, 0.0075, 0.037, 4)])
    loft(p, "flashing-right-leg", "frame", "alu2", (8.3, 3.7, 3.7), [(0.25, -0.08, -0.3965, 0.024, 0.007, 4), (0.6, -0.081, -0.3965, 0.025, 0.007, 4), (0.95, -0.08, -0.3965, 0.024, 0.007, 4)], line=False)
    loft(p, "flashing-left", "frame", "alu", (2.6, 3.8, 3.8), [(0.722, -0.0555, 0.396, 0.0075, 0.005, 4), (0.782, -0.056, 0.43, 0.0075, 0.039, 4), (0.88, -0.057, 0.431, 0.0075, 0.04, 4), (0.98, -0.0555, 0.429, 0.0075, 0.038, 4)], flow=0)
    loft(p, "flashing-left-shade", "frame", "alu2", (2.65, 3.9, 3.9), [(0.79, -0.058, 0.44, 0.006, 0.02), (0.87, -0.059, 0.444, 0.007, 0.024), (0.96, -0.058, 0.44, 0.006, 0.019)], line=False, proud=(-0.004, 0))
    loft(p, "collar-shred", "frame", "collar", (8.8, 3.4, 3.4), [(0.42, -0.03, -0.3935, 0.012, 0.0035), (0.47, -0.034, -0.3935, 0.022, 0.0035), (0.53, -0.026, -0.3935, 0.016, 0.0035), (0.565, -0.022, -0.3935, 0.006, 0.0035)], line=False, views=(E_,))
    for k, (u, v) in enumerate(((0.3, -0.02), (0.63, -0.024), (0.82, -0.018))):
        line(p, f"staple-{k}", "frame", "pencil", (8.9, 3.4, 3.4), [(u, v, -0.392, 0.003, 0.003), (u + 0.028, v + 0.004, -0.392, 0.003, 0.003)], role="detail", views=(E_,))
    line(p, "jamb-arris", "frame", "pencil", (8.9, 3.4, 3.4), [(0.2, -0.094, -0.392, 0.003, 0.003), (0.6, -0.096, -0.392, 0.003, 0.003), (1.0, -0.094, -0.392, 0.003, 0.003)], role="detail", views=(E_,))

    for side, w in (("left", 0.325), ("right", -0.325)):
        loft(p, f"stile-{side}", "sash", "pine", (2.5, 5, 5), [(-0.55, 0.0, w, 0.028, 0.025, 6), (0.0, 0.001, w, 0.028, 0.025, 6), (0.55, 0.0, w, 0.028, 0.025, 6)], views=(E_,) if w < 0 else ())
        loft(p, f"sash-cover-{side}", "sash", "alu", (2.52, 5.2, 5.2), [(-0.55, -0.034, w * 0.9877, 0.008, 0.0245, 5), (0.0, -0.035, w * 0.9877 + 0.001, 0.0085, 0.025, 5), (0.55, -0.034, w * 0.9877, 0.008, 0.0245, 5)], views=(E_, F_, P_) if w < 0 else (F_, P_))
    loft(p, "rail-top", "sash", "pine", 5, [(0.49, 0.0, 0.0, 0.028, 0.3, 6), (0.55, 0.0, 0.0, 0.028, 0.3, 6)], views=())
    loft(p, "rail-bottom", "sash", "pine", 5, [(-0.55, 0.0, 0.0, 0.028, 0.3, 6), (-0.49, 0.0, 0.0, 0.028, 0.3, 6)], views=())
    loft(p, "sash-cover-top", "sash", "alu", 5.3, [(0.49, -0.034, 0.0, 0.008, 0.297, 5), (0.52, -0.035, 0.003, 0.0085, 0.298, 5), (0.55, -0.034, 0.0, 0.008, 0.297, 5)], views=(F_, P_))
    loft(p, "sash-cover-bottom", "sash", "alu", 5.3, [(-0.575, -0.034, 0.0, 0.008, 0.297, 5), (-0.53, -0.035, -0.003, 0.0085, 0.298, 5), (-0.49, -0.034, 0.0, 0.008, 0.297, 5)], views=(F_, P_))
    loft(p, "glass", "sash", "glass", 5.1, [(-0.492, -0.014, 0.0, 0.012, 0.299, 8), (0.0, -0.014, 0.0, 0.012, 0.3, 8), (0.492, -0.014, 0.0, 0.012, 0.299, 8)], line=False, views=(F_, P_))
    loft(p, "reflection", "sash", "sky", 5.4, [(-0.3, -0.027, 0.15, 0.003, 0.03), (-0.14, -0.028, 0.09, 0.004, 0.07), (0.06, -0.028, 0.0, 0.004, 0.085), (0.25, -0.028, -0.09, 0.004, 0.06), (0.4, -0.027, -0.15, 0.003, 0.028)], line=False, views=(F_, P_))
    loft(p, "reflection-deep", "sash", "deep", 5.5, [(0.02, -0.03, -0.03, 0.003, 0.018), (0.13, -0.031, -0.07, 0.004, 0.032), (0.25, -0.03, -0.12, 0.003, 0.016)], line=False, views=(F_, P_))
    loft(p, "dirt-run-1", "sash", "dirt", 5.45, [(-0.3, -0.027, 0.2, 0.003, 0.008), (0.0, -0.028, 0.205, 0.003, 0.014), (0.3, -0.028, 0.2, 0.003, 0.02), (0.47, -0.027, 0.2, 0.003, 0.03)], line=False, views=(F_, P_))
    loft(p, "dirt-run-2", "sash", "dirt", 5.45, [(0.1, -0.027, -0.22, 0.003, 0.007), (0.3, -0.028, -0.225, 0.003, 0.012), (0.47, -0.027, -0.22, 0.003, 0.022)], line=False, views=(F_, P_))
    loft(p, "stile-shade", "sash", "alu2", 5.6, [(-0.56, -0.037, 0.318, 0.007, 0.018), (-0.3, -0.038, 0.32, 0.007, 0.021), (0.0, -0.038, 0.322, 0.007, 0.019), (0.2, -0.037, 0.324, 0.006, 0.009)], line=False, proud=(-0.006, 0), views=(F_, P_))
    loft(p, "bottom-shade", "sash", "alu2", 5.6, [(-0.568, -0.037, 0.12, 0.007, 0.15), (-0.545, -0.038, 0.1, 0.007, 0.19), (-0.515, -0.037, 0.14, 0.007, 0.13)], line=False, proud=(-0.006, 0), views=(F_, P_))
    for k, (u0, w0, u1, w1) in enumerate(((0.49, -0.297, 0.548, -0.344), (-0.49, 0.297, -0.572, 0.344))):
        line(p, f"mitre-{k}", "sash", "pencil", 5.7, [(u0, -0.044, w0, 0.003, 0.003), (u1, -0.044, w1, 0.003, 0.003)], role="detail", views=(F_, P_))
    loft(p, "bar-flap", "sash", "bar", (2.4, 4.5, 4.5), [(0.495, 0.035, 0.0, 0.0075, 0.288, 4), (0.54, 0.035, 0.0, 0.0075, 0.29, 4)])
    line(p, "control-bar", "sash", "bar2", (2.45, 4.6, 4.6), [(0.512, 0.054, -0.29, 0.0125, 0.0125), (0.5135, 0.0555, 0.0, 0.013, 0.013), (0.512, 0.054, 0.29, 0.0125, 0.0125)], line=False)
    line(p, "bar-worn", "sash", "worn", (2.47, 4.7, 4.7), [(0.5125, 0.0555, -0.1, 0.0145, 0.0145), (0.5135, 0.057, 0.0, 0.015, 0.015), (0.5125, 0.0555, 0.09, 0.0145, 0.0145)], line=False)
    hide(p, F_, "bar-flap", "control-bar", "bar-worn")


def s100(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-0.1, 0.0), (0.3, 0.014), (0.92, 0.0), (0.98, -0.03), (0.4, -0.055), (-0.07, -0.035)])
    s.ground(F_, "ground", ROOT, [(-0.7, 0.0), (0.0, 0.014), (0.72, 0.0), (0.79, -0.03), (0.1, -0.055), (-0.66, -0.035)])
    s.ground(P_, "ground", ROOT, [(0.1, -0.6), (0.5, -0.615), (0.8, -0.59), (0.815, 0.4), (0.9, 0.25), (0.94, -0.56), (0.8, -0.72), (0.3, -0.7)])
    for i, x, hx in ((1, 0.05, 0.05), (2, 0.4, 0.0725), (3, 0.75, 0.05)):
        p.cloud(f"skid-{i}", "pallet", "dark" if i == 3 else "warm", 1, (x, 0.0, 0, hx - 0.002, 0.596, 7), (x + 0.003, 0.05, 0.004, hx, 0.6, 7), (x, 0.1, 0, hx - 0.002, 0.597, 7))
    p.cloud("deck", "pallet", "grey", 1.6, (0.308, 0.1, 0, 0.306, 0.596, 8), (0.31, 0.123, 0.003, 0.308, 0.6, 8), (0.308, 0.145, 0, 0.306, 0.597, 8))
    beam(p, "front-board", "pallet", "grey", 1.7, [(0.727, 0.1225, -0.6, 0.071, 0.0225, 5), (0.7295, 0.123, -0.1, 0.0725, 0.0225, 5), (0.727, 0.1225, 0.53, 0.071, 0.0225, 5)])
    pool(p, {"skid-1", "skid-2", "skid-3"})
    hide(p, F_, "skid-1", "skid-2")
    hide(p, P_, "skid-1", "skid-2", "skid-3")
    s.glaze(E_, "deck-shade", "pallet", [(0.45, 0.126), (0.66, 0.136), (0.792, 0.13), (0.794, 0.106, K), (0.56, 0.108)], "neutral-tint", .65, 1.8)
    s.glaze(P_, "deck-shade", "pallet", [(0.68, -0.575), (0.785, -0.58, K), (0.788, 0.25), (0.76, 0.4), (0.745, -0.1)], "neutral-tint", .65, 1.8)
    for k, x in enumerate((0.2, 0.45)):
        s.pencil(P_, f"deck-joint-{k}", "pallet", [(x, -0.57), (x + 0.006, 0.0), (x - 0.004, 0.575)], 1.9)

    for side, z in (("left", 0.25), ("right", -0.25)):
        p.cloud(f"base-{side}", "rest", "sienna", 2, (0.24, 0.144, z, 0.216, 0.021, 5), (0.243, 0.168, z, 0.22, 0.0225, 5), (0.24, 0.192, z, 0.216, 0.021, 5))
        p.cloud(f"brace-{side}", "rest", "warm", 2.2, (0.06, 0.146, z, 0.024, 0.0225, 4), (0.162, 0.56, z + 0.004, 0.026, 0.0235, 4), (0.2725, 1.014, z, 0.0235, 0.0225, 4))
        p.cloud(f"post-{side}", "rest", "warm", 2.4, (0.484, 0.146, z, 0.036, 0.0225, 4), (0.366, 0.7, z - 0.004, 0.038, 0.0235, 4), (0.2377, 1.304, z, 0.0355, 0.0225, 4))
    p.cloud("rail-upper", "rest", "sienna", 2.1, (0.243, 0.913, 0, 0.015, 0.27, 4), (0.2325, 0.962, 0.004, 0.016, 0.2725, 4), (0.2225, 1.01, 0, 0.015, 0.27, 4))
    beam(p, "cleat", "rest", "dark", 2.6, [(0.6625, 0.166, -0.45, 0.0215, 0.022, 4), (0.665, 0.1665, 0.05, 0.0225, 0.0225, 4), (0.6625, 0.166, 0.45, 0.0215, 0.022, 4)])
    pool(p, {"base-left", "base-right", "rail-upper", "cleat"})
    hide(p, E_, "base-left", "brace-left", "post-left")
    s.pencil(E_, "post-grain", "rest", [(0.44, 0.33), (0.38, 0.62), (0.33, 0.85)], 2.8)

    loft(p, "jamb-left", "frame", "pine", 3, [(0.0, -0.0525, 0.374, 0.0525, 0.016, 6), (1.18, -0.0525, 0.374, 0.0525, 0.016, 6)], views=())
    jamb = [(0.0, -0.0525, -0.374, 0.0525, 0.016, 6), (0.6, -0.055, -0.375, 0.053, 0.016, 6), (1.18, -0.0525, -0.374, 0.0525, 0.016, 6)]
    for name in ("jamb-paper", "jamb-paper-2"):
        loft(p, name, "frame", "white", 7.8, jamb, line=False, solid=False, views=(E_,))
    loft(p, "jamb-right", "frame", "pine", (8, 3, 3), jamb, views=(E_,))
    for side, w, z in (("left", 0.366, 4), ("right", -0.366, (8.2, 4, 4))):
        loft(p, f"cover-{side}", "frame", "alu2" if w > 0 else "alu", z, [(0.0, -0.11, w, 0.015, 0.023, 5), (0.55, -0.112, w + 0.002, 0.015, 0.024, 5), (1.075, -0.11, w, 0.015, 0.023, 5)], line=w < 0)
    loft(p, "sill-cover", "frame", "alu2", 4.1, [(0.0, -0.07, 0.0, 0.03, 0.356, 5), (0.04, -0.071, 0.004, 0.03, 0.358, 5)], line=False)
    loft(p, "hood", "frame", "alu", (8.4, 6, 6), [(1.07, -0.066, 0.0, 0.064, 0.388, 5), (1.125, -0.068, 0.004, 0.066, 0.39, 5), (1.181, -0.066, 0.0, 0.065, 0.388, 5)])
    loft(p, "hood-shade", "frame", "alu2", (8.5, 6.2, 6.2), [(1.076, -0.12, 0.1, 0.01, 0.2), (1.094, -0.122, 0.13, 0.011, 0.25), (1.11, -0.12, 0.17, 0.01, 0.17)], line=False, proud=(-0.012, 0), views=(F_, P_))
    line(p, "dent-crease", "frame", "pencil", (2.96, 6.4, 6.4), [(1.085, -0.137, 0.28, 0.005, 0.005), (1.125, -0.137, 0.265, 0.005, 0.005), (1.168, -0.137, 0.278, 0.005, 0.005)], role="detail", views=(F_, P_))
    for side, w in (("left", 0.372), ("right", -0.372)):
        p.dot(f"hinge-{side}", "frame", (0.59, -0.066, w), 0.031, "neutral-tint", ZINC, .55, (8.6, 5.9, 5.9) if w < 0 else (2.8, 5.9, 5.9), squash=(1, 0.65))
        for level, u in (("bottom", 0.08), ("top", 1.01)):
            sign = 1 if w > 0 else -1
            loft(p, f"lug-{level}-{side}", "frame", "zinc", (8.7, 3.6, 3.6) if w < 0 else (2.7, 3.6, 3.6), [(u, -0.05, sign * 0.4215, 0.015, 0.032, 3), (u + 0.09, -0.051, sign * 0.4225, 0.015, 0.0335, 3)], line=False)
    hide(p, E_, "lug-bottom-left", "lug-top-left", "hinge-left")
    loft(p, "flashing-right", "frame", "alu", (8.3, 3.8, 3.8), [(0.25, -0.058, -0.428, 0.015, 0.038, 4), (0.6, -0.06, -0.432, 0.015, 0.041, 4), (0.95, -0.058, -0.428, 0.015, 0.038, 4)])
    loft(p, "flashing-left", "frame", "alu2", (2.6, 3.8, 3.8), [(0.72, -0.058, 0.397, 0.015, 0.006, 4), (0.79, -0.059, 0.43, 0.015, 0.039, 4), (0.98, -0.058, 0.429, 0.015, 0.038, 4)], flow=0, line=False)

    panel = [(-0.55, -0.006, 0.0, 0.034, 0.3, 8), (0.0, -0.006, 0.0, 0.034, 0.3, 8), (0.55, -0.006, 0.0, 0.034, 0.3, 8)]
    for side, w in (("left", 0.322), ("right", -0.322)):
        loft(p, f"sash-stile-{side}", "sash", "alu", (2.5, 5.2, 5.2), [(-0.55, -0.006, w, 0.034, 0.0265, 5), (0.0, -0.007, w + 0.002, 0.035, 0.0275, 5), (0.55, -0.006, w, 0.034, 0.0265, 5)], views=(E_, F_, P_) if w < 0 else (F_, P_))
    loft(p, "sash-rail-top", "sash", "alu", 5.3, [(0.488, -0.006, 0.0, 0.034, 0.296, 5), (0.52, -0.007, 0.004, 0.035, 0.298, 5), (0.551, -0.006, 0.0, 0.034, 0.296, 5)], views=(F_, P_))
    loft(p, "sash-rail-bottom", "sash", "alu", 5.3, [(-0.575, -0.006, 0.0, 0.034, 0.296, 5), (-0.53, -0.007, -0.004, 0.035, 0.298, 5), (-0.488, -0.006, 0.0, 0.034, 0.296, 5)], views=(F_, P_))
    loft(p, "glass", "sash", "glass", 5.1, [(-0.49, -0.014, 0.0, 0.012, 0.297, 8), (0.0, -0.014, 0.0, 0.012, 0.298, 8), (0.49, -0.014, 0.0, 0.012, 0.297, 8)], line=False, views=(F_, P_))
    loft(p, "reflection", "sash", "sky", 5.4, [(-0.28, -0.028, 0.14, 0.004, 0.035), (-0.08, -0.029, 0.06, 0.005, 0.085), (0.16, -0.029, -0.05, 0.005, 0.08), (0.38, -0.028, -0.14, 0.004, 0.035)], line=False, views=(F_, P_))
    loft(p, "dirt-run", "sash", "dirt", 5.45, [(-0.2, -0.028, 0.2, 0.004, 0.012), (0.15, -0.029, 0.205, 0.004, 0.02), (0.46, -0.028, 0.2, 0.004, 0.036)], line=False, views=(F_, P_))
    loft(p, "stile-shade", "sash", "alu2", 5.6, [(-0.565, -0.036, 0.2, 0.008, 0.14), (-0.535, -0.037, 0.24, 0.008, 0.1), (-0.48, -0.037, 0.322, 0.008, 0.024), (-0.1, -0.037, 0.324, 0.008, 0.021), (0.15, -0.036, 0.326, 0.007, 0.01)], line=False, proud=(-0.012, 0), views=(F_, P_), flow=0)
    line(p, "control-bar", "sash", "bar2", (2.45, 4.6, 4.6), [(0.512, 0.043, -0.29, 0.015, 0.015), (0.514, 0.045, 0.0, 0.016, 0.016), (0.512, 0.043, 0.29, 0.015, 0.015)], line=False)
    hide(p, F_, "control-bar")


def s200(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-0.12, 0.0), (0.35, 0.03), (0.92, 0.0), (1.02, -0.06), (0.4, -0.12), (-0.08, -0.07)])
    s.ground(F_, "ground", ROOT, [(-0.72, 0.0), (0.0, 0.03), (0.72, 0.0), (0.82, -0.06), (0.1, -0.12), (-0.66, -0.07)])
    s.ground(P_, "ground", ROOT, [(0.12, -0.6), (0.5, -0.61), (0.8, -0.58), (0.82, 0.45), (0.94, 0.2), (0.96, -0.6), (0.76, -0.74), (0.3, -0.72)])
    for name, x, ink in (("skid-back", 0.052, "grey"), ("skid-mid", 0.4, "grey"), ("skid-front", 0.748, "dark")):
        p.cloud(name, "pallet", ink, 1, (x, 0.0, 0, 0.05, 0.594, 6), (x + 0.004, 0.05, 0.005, 0.052, 0.6, 6), (x, 0.1, 0, 0.05, 0.595, 6))
    p.cloud("deck", "pallet", "grey", 2, (0.4, 0.092, 0, 0.394, 0.594, 7), (0.403, 0.12, 0.004, 0.4, 0.6, 7), (0.399, 0.145, 0, 0.396, 0.596, 7))
    pool(p, {"skid-back", "skid-mid", "skid-front"})
    hide(p, F_, "skid-back", "skid-mid")
    hide(p, P_, "skid-back", "skid-mid", "skid-front")
    s.glaze(P_, "deck-shade", "pallet", [(0.66, -0.56), (0.78, -0.57, K), (0.785, 0.2), (0.75, 0.38), (0.735, -0.1)], "neutral-tint", .65, 2.1)
    for side, z in (("left", 0.25), ("right", -0.25)):
        p.cloud(f"brace-{side}", "rest", "sienna", 3, (0.06, 0.146, z, 0.03, 0.03), (0.175, 0.58, z + 0.006, 0.033, 0.031), (0.272, 1.014, z, 0.03, 0.03))
        p.cloud(f"post-{side}", "rest", "warm", 3.2, (0.484, 0.146, z, 0.037, 0.03), (0.352, 0.72, z - 0.006, 0.04, 0.032), (0.236, 1.3, z, 0.036, 0.03))
    beam(p, "cleat", "rest", "dark", 3.4, [(0.667, 0.172, -0.45, 0.03, 0.028, 4), (0.67, 0.173, 0.0, 0.031, 0.029, 4), (0.667, 0.172, 0.45, 0.03, 0.028, 4)])
    pool(p, {"brace-left", "brace-right", "cleat"})
    hide(p, E_, "brace-left", "post-left")
    loft(p, "jamb-left", "frame", "alu2", 4, [(0.0, -0.058, 0.361, 0.058, 0.03, 5), (0.55, -0.062, 0.364, 0.06, 0.031, 5), (1.18, -0.058, 0.36, 0.058, 0.03, 5)], line=False)
    loft(p, "jamb-right", "frame", "alu", (8, 4, 4), [(0.0, -0.058, -0.361, 0.058, 0.03, 5), (0.65, -0.062, -0.364, 0.06, 0.031, 5), (1.18, -0.058, -0.36, 0.058, 0.03, 5)])
    loft(p, "sill", "frame", "alu2", 4.2, [(0.003, -0.047, 0.0, 0.046, 0.334, 5), (0.064, -0.048, 0.005, 0.047, 0.336, 5)], line=False)
    loft(p, "hood", "frame", "alu", (8.2, 7, 7), [(1.07, -0.066, 0.0, 0.066, 0.386, 4), (1.125, -0.07, 0.005, 0.068, 0.39, 4), (1.178, -0.066, 0.0, 0.064, 0.385, 4)], cap=(0.004, 0.004))
    for side, w in (("left", 0.37), ("right", -0.37)):
        p.dot(f"hinge-{side}", "frame", (0.59, -0.066, w), 0.034, "neutral-tint", ZINC, .5, (8.4, 7.2, 7.2), squash=(1, 0.9))
    hide(p, E_, "hinge-left")
    panel = [(-0.548, -0.006, 0.0, 0.034, 0.329, 5), (-0.1, -0.004, 0.004, 0.035, 0.333, 5), (0.488, -0.006, 0.0, 0.034, 0.329, 5)]
    for name in ("sash-paper", "sash-paper-2"):
        loft(p, name, "sash", "white", 5, panel, line=False, solid=False, views=(F_, P_))
    loft(p, "sash", "sash", "alu", (5.2, 5.2, 5.2), panel)
    glass = [(-0.47, -0.03, 0.0, 0.016, 0.266, 5), (0.05, -0.031, -0.004, 0.016, 0.272, 5), (0.43, -0.03, 0.0, 0.016, 0.266, 5)]
    loft(p, "glass-paper", "sash", "glass", 5.4, glass, line=False, solid=False, views=(F_, P_))
    loft(p, "glass", "sash", "glass", 5.5, glass, line=False, views=(F_, P_))
    loft(p, "reflection", "sash", "sky", 5.6, [(-0.25, -0.04, 0.12, 0.012, 0.05), (0.0, -0.042, 0.02, 0.012, 0.1), (0.3, -0.04, -0.11, 0.012, 0.05)], line=False, views=(F_, P_))
    loft(p, "pane-drop", "sash", "alu2", 5.7, [(-0.52, -0.035, 0.16, 0.01, 0.1), (-0.44, -0.036, 0.2, 0.01, 0.11), (-0.3, -0.035, 0.27, 0.01, 0.05)], line=False, proud=(-0.012, 0), views=(F_, P_))
    loft(p, "control-bar", "sash", "bar2", (1.5, 3.6, 3.6), [(0.487, 0.036, 0.0, 0.03, 0.286, 4), (0.547, 0.036, 0.0, 0.03, 0.288, 4)], line=False)
    hide(p, F_, "control-bar")


def s500(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-0.15, 0.0), (0.4, 0.04), (1.0, 0.0), (1.06, -0.12), (0.4, -0.2), (-0.1, -0.13)])
    s.ground(F_, "ground", ROOT, [(-0.75, 0.0), (0.0, 0.04), (0.75, 0.0), (0.82, -0.12), (0.1, -0.2), (-0.68, -0.13)])
    s.ground(P_, "ground", ROOT, [(0.2, -0.62), (0.8, -0.6), (0.83, 0.3), (1.0, 0.0), (0.95, -0.72), (0.4, -0.78)])
    p.cloud("pallet", "pallet", "grey", 1, (0.4, 0.0, 0, 0.392, 0.592, 5), (0.405, 0.07, 0.006, 0.4, 0.6, 5), (0.398, 0.145, 0, 0.394, 0.594, 5))
    for side, z in (("left", 0.25), ("right", -0.25)):
        p.cloud(f"brace-{side}", "rest", "warm", 2, (0.075, 0.146, z, 0.05, 0.05), (0.19, 0.6, z, 0.055, 0.052), (0.272, 1.014, z, 0.05, 0.05))
        p.cloud(f"post-{side}", "rest", "warm", 2.1, (0.47, 0.146, z, 0.05, 0.05), (0.35, 0.72, z, 0.054, 0.052), (0.24, 1.3, z, 0.05, 0.05))
    pool(p, {"pallet", "brace-left", "brace-right", "post-left", "post-right"})
    hide(p, E_, "brace-left", "post-left")
    hide(p, F_, "brace-left", "brace-right")
    hide(p, P_, "post-left", "post-right")
    slab = [(0.0, -0.06, -0.345, 0.06, 0.045, 4), (0.6, -0.066, -0.347, 0.064, 0.046, 4), (1.18, -0.06, -0.344, 0.06, 0.045, 4)]
    loft(p, "jamb-right", "frame", "alu", 8, slab, views=(E_,))
    loft(p, "jamb-right", "frame", "alu", 4, slab, line=False, views=(F_, P_), solid=False)
    loft(p, "jamb-left", "frame", "alu2", 4, [(0.0, -0.06, 0.345, 0.06, 0.045, 4), (0.5, -0.066, 0.347, 0.064, 0.046, 4), (1.18, -0.06, 0.344, 0.06, 0.045, 4)], line=False, views=(F_, P_))
    loft(p, "hood", "frame", "alu", 6, [(1.06, -0.066, 0.0, 0.066, 0.385, 4), (1.12, -0.07, 0.006, 0.068, 0.39, 4), (1.178, -0.066, 0.0, 0.064, 0.384, 4)], line=False, cap=(0.004, 0.004), views=(F_, P_))
    panel = [(-0.55, -0.004, 0.0, 0.04, 0.318, 4), (0.0, -0.002, 0.005, 0.042, 0.322, 4), (0.488, -0.004, 0.0, 0.04, 0.318, 4)]
    for name in ("sash-paper", "sash-paper-2"):
        loft(p, name, "sash", "white", 5, panel, line=False, solid=False, views=(F_, P_))
    loft(p, "sash", "sash", "glass", 5.2, panel, views=(F_, P_))
    loft(p, "sash", "sash", "glass", 2.5, panel, line=False, views=(E_,), solid=False)
    loft(p, "pane-drop", "sash", "alu2", 5.4, [(-0.48, -0.03, 0.12, 0.014, 0.11), (-0.33, -0.032, 0.16, 0.016, 0.13), (-0.12, -0.03, 0.2, 0.014, 0.07)], line=False, proud=(-0.03, 0), views=(F_, P_))


SHEETS = [
    (50, s50,
     [("The roof window as it waits at the component exchange, painted wet: grey aluminium covers and hood around a pane of bare paper with a pale and a deep ultramarine reflection and two ochre dirt runs, "
       "shadow-blue down the stile and along the bottom cover on the shadow side; the jamb shows its yellowed pine in ochre from the side, the timber rest is warm sienna, the pallet grey with dark blocks on the shadow side.",
       "Das Dachfenster, wie es in der Bauteilbörse wartet, nass gemalt: graue Aluminiumbleche und Haube um eine Scheibe aus blankem Papier mit einer hellen und einer tiefen Spiegelung in Ultramarin "
       "und zwei ockerfarbenen Schmutzläufen, Schattenblau am Flügelschenkel und am unteren Blech auf der Schattenseite; "
       "der Rahmenschenkel zeigt von der Seite seine vergilbte Kiefer in Ocker, der Lehnbock ist warmes Siena, die Palette grau mit dunklen Klötzen auf der Schattenseite."),
      ("Window 0.78 x 1.18 m leaning 12 degrees, pallet 0.80 x 1.20 x 0.144 m. Cover sheets are painted 16 mm thick instead of 12 mm, bracket lugs and flashing sheets 15 mm instead of 3 mm and 1 mm, the control bar 25 to 30 mm.",
       "Fenster 0,78 x 1,18 m, 12 Grad geneigt, Palette 0,80 x 1,20 x 0,144 m. Die Abdeckbleche sind 16 mm dick gemalt statt 12 mm, Montagewinkel und Eindeckbleche 15 mm statt 3 mm und 1 mm, die Griffleiste 25 bis 30 mm."),
      ("The four inner deck boards are one wash with three pencil joints in plan; the broken corner of the front board is a short stub beside a sepia touch; the two panes and the edge seal are one sheet of paper; the hood is two bodies, the pressed-in end lower.",
       "Die vier inneren Deckbretter sind eine Lavierung mit drei Bleistiftfugen im Grundriss; die abgebrochene Ecke des vorderen Bretts ist ein kurzer Stumpf neben einem Sepiatupfer; "
       "die zwei Scheiben und der Randverbund sind ein Blatt Papier; die Haube besteht aus zwei Körpern, das eingedrückte Ende liegt tiefer."),
      ("Gaskets, catch, screws, nails but one pair, the scratch on the cover, two of the five staples.", "Dichtungen, Schnäpper, Schrauben, Nägel bis auf ein Paar, der Kratzer im Blech, zwei der fünf Klammern.")],
     [("About ninety soft bodies: pallet board by board on nine blocks, the rest with posts, braces, base battens, rails and cleat, the frame as pine members under grey covers and a two-part hood, "
       "the sash as pine members under covers around a recessed paper pane; second washes are bodies of their own in shadow-blue, ochre, sienna and neutral tint.",
       "Rund neunzig weiche Körper: die Palette Brett für Brett auf neun Klötzen, der Lehnbock mit Pfosten, Streben, Grundlatten, Riegeln und Leiste, der Blendrahmen als Kiefernhölzer unter grauen Blechen und einer zweiteiligen Haube, "
       "der Flügel als Kiefernhölzer unter Blechen um eine zurückgesetzte Scheibe aus Papier; die zweiten Lavierungen sind eigene Körper in Schattenblau, Ocker, Siena und Neutraltinte."),
      ("As the 1:50 drawing; second-wash bodies stand 4 to 6 mm proud, reflections and dirt runs are lenses of 6 to 8 mm on the glass, pencil lines graphite strokes of 6 mm.",
       "Wie die Zeichnung 1:50; die Körper der zweiten Lavierung stehen 4 bis 6 mm vor, Spiegelungen und Schmutzläufe sind Linsen von 6 bis 8 mm auf dem Glas, Bleistiftlinien Graphitstriche von 6 mm."),
      ("The inner deck is one slab, the glass unit one pane, covers are closed strips without gutters; the worn middle of the control bar is a paper sleeve.",
       "Das innere Deck ist eine Platte, das Isolierglas eine Scheibe, die Bleche sind geschlossene Streifen ohne Rinnen; die blanke Mitte der Griffleiste ist eine Papierhülse."),
      ("Deck joints, grain and nails (pencil on the paper), the cool shade on the deck and the ground wash.", "Deckfugen, Maserung und Nägel (Bleistift auf dem Papier), der kühle Schatten auf dem Deck und die Bodenlavierung.")]),
    (100, s100,
     [("Half the size, a bigger brush: the sash is four grey strokes round the paper pane with one reflection and one dirt run, the shadow-blue turns round the lower right corner; hood and right cover keep the pencil, "
       "the left cover is the blue of the shadow side; the jamb is one ochre stroke from the side; posts and braces warm, base battens, rail and cleat darker touches without a line.",
       "Halbe Grösse, grösserer Pinsel: der Flügel sind vier graue Striche um die Scheibe aus Papier mit einer Spiegelung und einem Schmutzlauf, das Schattenblau biegt um die untere rechte Ecke; "
       "Haube und rechtes Blech behalten den Bleistift, das linke Blech ist das Blau der Schattenseite; der Rahmenschenkel ist von der Seite ein Ockerstrich; "
       "Pfosten und Streben warm, Grundlatten, Riegel und Leiste dunklere Tupfer ohne Linie."),
      ("Envelope 0.80 x 1.20 x 1.325 m. Covers are painted 30 mm thick, lugs and flashing sheets 30 mm, the control bar 30 mm, the upper rail 30 mm instead of 22 mm.",
       "Hülle 0,80 x 1,20 x 1,325 m. Die Bleche sind 30 mm dick gemalt, Winkel und Eindeckbleche 30 mm, die Griffleiste 30 mm, der obere Riegel 30 mm statt 22 mm."),
      ("Blocks, bottom boards and stringers are three skids, the inner deck one wash with two pencil joints; sash timber and covers are one member each; the hood is one body with a pencil crease for the dent; the front board is simply shorter at its broken end.",
       "Klötze, Bodenbretter und Querbretter sind drei Kufen, das innere Deck eine Lavierung mit zwei Bleistiftfugen; Flügelholz und Bleche sind je ein Stab; "
       "die Haube ist ein Körper mit einem Bleistiftknick für die Delle; das vordere Brett ist an seinem gebrochenen Ende einfach kürzer."),
      ("Lower rail, bracket legs, flashing legs, collar shred, staples, the deep reflection, the second dirt run, mitres, the worn spot of the control bar.",
       "Unterer Riegel, Winkelschenkel, Schenkel der Eindeckbleche, Manschettenrest, Klammern, die tiefe Spiegelung, der zweite Schmutzlauf, Gehrungen, die blanke Stelle der Griffleiste.")],
     [("Forty-odd soft bodies: deck and front board on three skids, the rest as posts, braces, base battens, one rail and the cleat, pine jambs under covers and a hood, four sash members round the paper pane.",
       "Gut vierzig weiche Körper: Deck und vorderes Brett auf drei Kufen, der Lehnbock als Pfosten, Streben, Grundlatten, ein Riegel und die Leiste, Kiefernschenkel unter Blechen und einer Haube, vier Flügelstäbe um die Scheibe aus Papier."),
      ("As the 1:100 drawing; the blue bodies on hood and sash stand 12 mm proud, reflection and dirt run are lenses of 8 to 10 mm.",
       "Wie die Zeichnung 1:100; die blauen Körper auf Haube und Flügel stehen 12 mm vor, Spiegelung und Schmutzlauf sind Linsen von 8 bis 10 mm."),
      ("Each skid is one block, each lug one tab; the frame has no head and sill timber of its own, the hood and the sill cover stand for them.",
       "Jede Kufe ist ein Block, jeder Winkel eine Lasche; der Rahmen hat kein eigenes Kopf- und Brüstungsholz, Haube und unteres Blech stehen dafür."),
      ("Deck joints and grain (pencil on the paper), deck shade and ground wash.", "Deckfugen und Maserung (Bleistift auf dem Papier), Deckschatten und Bodenlavierung.")]),
    (200, s200,
     [("One wash per mass: the pallet as a grey deck on three skids, the dark one on the shadow side; the rest as two warm posts in pencil and two sienna brace strokes; the window as a grey sash in pencil round a paper pane with one reflection, "
       "a blue drop in its lower right corner, the hood across the top, the left jamb and the sill in the blue of the shadow side; the pivot hinges are two dark dots.",
       "Eine Lavierung je Masse: die Palette als graues Deck auf drei Kufen, die dunkle auf der Schattenseite; der Lehnbock als zwei warme Pfosten in Bleistift und zwei Strebenstriche in Siena; "
       "das Fenster als grauer Flügel in Bleistift um eine Scheibe aus Papier mit einer Spiegelung, ein blauer Tropfen in der unteren rechten Ecke, die Haube quer darüber, "
       "linker Schenkel und Brüstung im Blau der Schattenseite; die Schwingbeschläge sind zwei dunkle Punkte."),
      ("Envelope 0.80 x 1.20 x 1.325 m. Posts, braces, jambs, cleat and control bar are painted 60 mm wide (0.3 mm on paper), the hinges 68 mm.",
       "Hülle 0,80 x 1,20 x 1,325 m. Pfosten, Streben, Schenkel, Leiste und Griffleiste sind 60 mm breit gemalt (0,3 mm auf dem Papier), die Beschläge 68 mm."),
      ("Sash members and covers are one panel under the pane; jamb and cover are one stroke; the dirt on the glass and the shade of the frame merge into the one blue drop.",
       "Flügelstäbe und Bleche sind eine Tafel unter der Scheibe; Schenkel und Blech sind ein Strich; der Schmutz auf dem Glas und der Schatten des Rahmens gehen im einen blauen Tropfen auf."),
      ("Base battens, rails, lugs, flashing remnants, the dent of the hood, deck joints, the broken corner, every pencil detail.",
       "Grundlatten, Riegel, Winkel, Eindeckrahmenreste, die Delle der Haube, Deckfugen, die abgebrochene Ecke, jedes Bleistiftdetail.")],
     [("Nineteen soft bodies: deck on three skids, two posts, two braces, the cleat, two jambs, sill and hood, the sash panel with a paper pane, a blue reflection lens and a blue drop, the control bar and two hinge drops.",
       "Neunzehn weiche Körper: Deck auf drei Kufen, zwei Pfosten, zwei Streben, die Leiste, zwei Schenkel, Brüstung und Haube, die Flügeltafel mit einer Scheibe aus Papier, einer blauen Spiegelungslinse und einem blauen Tropfen, die Griffleiste und zwei Beschlagtropfen."),
      ("As the 1:200 drawing; the pane stands 6 mm proud of the sash panel, the reflection 12 mm, the blue drop 17 mm.",
       "Wie die Zeichnung 1:200; die Scheibe steht 6 mm vor der Flügeltafel, die Spiegelung 12 mm, der blaue Tropfen 17 mm."),
      ("The sash is a closed panel, posts and braces are round strokes.", "Der Flügel ist eine geschlossene Tafel, Pfosten und Streben sind runde Striche."),
      ("Deck shade and ground wash (paint on the paper).", "Deckschatten und Bodenlavierung (Farbe auf dem Papier).")]),
    (500, s500,
     [("The sign of the object, under three millimetres on the paper: from the side a grey leaning stroke in pencil against a warm one, an A on a pale blot of pallet; from the front the pane as the one paper shape in pencil "
       "between two frame strokes under the hood, with a blue drop lower right, on a blue dash.",
       "Das Zeichen des Gegenstands, unter drei Millimetern auf dem Papier: von der Seite ein grauer schräger Strich in Bleistift gegen einen warmen, ein A auf einem blassen Fleck Palette; "
       "von vorn die Scheibe als die eine Papierform in Bleistift zwischen zwei Rahmenstrichen unter der Haube, mit einem blauen Tropfen unten rechts, auf einem blauen Strich."),
      ("Envelope 0.80 x 1.20 x 1.325 m. Posts and braces are painted 100 mm wide instead of 72 and 46 mm, the jambs 90 mm instead of 32 mm, the window 125 mm thick.",
       "Hülle 0,80 x 1,20 x 1,325 m. Pfosten und Streben sind 100 mm breit gemalt statt 72 und 46 mm, die Schenkel 90 mm statt 32 mm, das Fenster 125 mm dick."),
      ("The pallet is one blot without a line; sash and glass are one paper panel; the frame is two jamb strokes and the hood.", "Die Palette ist ein Fleck ohne Linie; Flügel und Glas sind eine Papiertafel; der Rahmen sind zwei Schenkelstriche und die Haube."),
      ("Sill, hinges, control bar, cleat, every trace of use and every pencil line but the contour of pane and jamb.", "Brüstung, Beschläge, Griffleiste, Leiste, jede Gebrauchsspur und jede Bleistiftlinie ausser der Kontur von Scheibe und Schenkel.")],
     [("Ten bodies: the pallet block, two posts and two braces, two jambs and the hood, the sash as a paper panel with a blue drop proud on its lower shadow corner.",
       "Zehn Körper: der Palettenblock, zwei Pfosten und zwei Streben, zwei Schenkel und die Haube, der Flügel als Papiertafel mit einem blauen Tropfen, der an der unteren Schattenecke vorsteht."),
      ("As the 1:500 drawing; the blue drop stands 30 mm proud of the pane.", "Wie die Zeichnung 1:500; der blaue Tropfen steht 30 mm vor der Scheibe."),
      ("The sash is a closed panel, the frame open at the sill.", "Der Flügel ist eine geschlossene Tafel, der Rahmen an der Brüstung offen."),
      ("The ground dash (paint on the paper).", "Der Bodenstrich (Farbe auf dem Papier).")]),
]
only = [int(a) for a in sys.argv[1:]]
for scale, artist, drawn, modelled in SHEETS:
    if only and scale not in only: continue
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
