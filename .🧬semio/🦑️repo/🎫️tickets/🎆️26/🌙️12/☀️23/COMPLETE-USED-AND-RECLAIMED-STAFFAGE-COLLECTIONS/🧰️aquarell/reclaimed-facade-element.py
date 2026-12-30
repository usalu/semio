"""🏢 Aquarell sheets of the reclaimed aluminium facade element (🧱️components/reclaimed-facade-element): four scales, each drawn for itself."""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, text, cut
from garden import Garden
from ra33_joinery import pool

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-23"
PATH, ROOT, EL = "🧱️components/reclaimed-facade-element", "stillage", "element"
INK = {
    "steel": ("stillage-steel", "alizarin-pale", .85), "steel2": ("stillage-steel", "alizarin", .65), "chip": ("stillage-steel", "burnt-sienna", .65),
    "rubber": ("rubber-strip", "neutral-tint", .5), "pad": ("pad-softwood", "burnt-sienna-pale", .85), "pad2": ("pad-softwood", "burnt-sienna", .65),
    "cap": ("anodised-aluminium", "neutral-tint-pale", .85), "cap2": ("anodised-aluminium", "shadow-blue", .7), "inner": ("inner-aluminium", "neutral-tint-pale", .92),
    "break": ("polyamide", "neutral-tint", .5), "glass": ("float-glass", "ultramarine-pale", .75), "deep": ("float-glass", "ultramarine", .6), "glint": ("float-glass", "paper", .95),
    "seal": ("edge-seal", "yellow-ochre-pale", .85), "sheet": ("coated-aluminium-sheet", "paper", .95), "sheet2": ("coated-aluminium-sheet", "shadow-blue", .7),
    "streak": ("coated-aluminium-sheet", "neutral-tint-pale", .8), "pit": ("coated-aluminium-sheet", "sepia", .5), "pencil": ("coated-aluminium-sheet", "graphite", .35),
    "tray": ("galvanised-steel", "ultramarine-pale", .8), "hook": ("bracket-aluminium", "neutral-tint-pale", .8), "hook2": ("bracket-aluminium", "neutral-tint", .55),
    "gasket": ("epdm", "neutral-tint", .5), "white": ("anodised-aluminium", "paper", .95),
}
NOTES = text(
    "Reclaimed unitised curtain-wall element leaning in a steel stillage, painted wet: the thin anodised frame is a pale neutral line round a pane of ultramarine with a deep reflection and a streak of bare paper, "
    "the chalked spandrel sheet below is paper with shadow-blue on the shadow side, the stillage is alizarin red with sienna where the paint is chipped. "
    "The loose gasket cords, the hook brackets, run-off streaks, scratches and the dent of the spandrel stay as touches of the brush.",
    "Wiederverwendetes Element einer Elementfassade, im Stahlgestell lehnend, nass gemalt: der schmale eloxierte Rahmen ist eine helle neutrale Linie um eine Scheibe in Ultramarin mit einer tiefen Spiegelung und einem Streifen blanken Papiers, "
    "das ausgekreidete Brüstungsblech darunter ist Papier mit Schattenblau auf der Schattenseite, das Gestell ist Alizarinrot mit Siena, wo der Lack abgeplatzt ist. "
    "Die losen Dichtungsschnüre, die Einhängekonsolen, Ablaufspuren, Kratzer und die Delle im Brüstungsblech bleiben als Pinseltupfer.")


def hide(p, view, *ids):
    """🙈 Takes bodies out of the one view in which another part covers them completely."""
    p.s.views[view] = [shape for shape in p.s.views[view] if shape["id"] not in ids]


def bar(p, id, bone, ink, z, points, **more):
    """➖ A member running across the asset: rest points (x, y, z, half y, half z[, exponent]) along x, the same in drawing and model."""
    material, swatch, tone = INK[ink]
    p.soft(id, bone, [(*p.local(bone, q[:3]), *q[3:]) for q in points], swatch, material, tone, z, **{"flow": 2, "cap": (0.003, 0.003), **more})


def beam(p, id, bone, ink, z, points, line=True):
    """🪵 A member running from front to back: rest points (x, y, z, half x, half y[, exponent]) along z."""
    material, swatch, tone = INK[ink]
    p.tube(id, bone, [(*p.local(bone, q[:3]), *q[3:]) for q in points], swatch, material, tone, z, line=line, tips=False)


def pen(p, id, ink, z, points, views=(E_, F_, P_), radius=0.003):
    """✏️ A pencil stroke on the element through rest points (x, y, z); it leans and hangs with the element."""
    material, swatch, tone = INK[ink]
    p.tube(id, EL, [(*p.local(EL, q), radius, radius) for q in points], swatch, material, tone, z, role="detail", tips=False, views=views)


def touch(p, id, ink, z, points, lo, hi):
    """💧 A second wash on the outer face of the element: one swayed glaze in the elevation through rest points (x, y) and the same outline as a thin body between the rest depths `lo` and `hi`."""
    material, swatch, tone = INK[ink]
    p.s.glaze(E_, id, EL, points, swatch, tone, z)
    o = p.s.bones[EL]["frame"]["o"]
    p.add(cut(id, EL, material, swatch, [(q[0] - o[0], q[1] - o[1]) for q in points], "xy", lo - o[2], hi - o[2], role="texture", tone=tone))


def s50(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-0.15, 0.0), (0.4, 0.008), (1.0, 0.004), (1.5, 0.0), (1.56, -0.018), (1.0, -0.03), (0.3, -0.026), (-0.1, -0.02)])
    s.ground(F_, "ground", ROOT, [(-0.38, 0.0), (0.1, 0.008), (0.6, 0.004), (1.08, 0.0), (1.14, -0.018), (0.6, -0.03), (0.0, -0.026), (-0.33, -0.02)])
    s.ground(P_, "ground", ROOT, [(0.2, -0.26), (0.8, -0.275), (1.37, -0.255), (1.38, 0.6), (1.42, 0.9), (1.47, 0.5), (1.5, -0.2), (1.38, -0.36), (0.7, -0.37), (0.25, -0.33)])
    for side, x in (("a", 0.03), ("b", 1.32)):
        beam(p, f"runner-{side}", ROOT, "steel", (1.4, 1, 1), [(x, 0.04, -0.25, 0.039, 0.039, 5), (x + 0.002, 0.041, 0.35, 0.04, 0.04, 5), (x, 0.04, 0.95, 0.039, 0.039, 5)])
        p.cloud(f"brace-{side}", ROOT, "steel2", (1, 2, 2), (x, 0.08, 0.895, 0.029, 0.031, 5), (x + 0.002, 0.7, 0.682, 0.03, 0.032, 5), (x - 0.002, 1.3, 0.475, 0.03, 0.032, 5), (x, 1.9, 0.2685, 0.029, 0.031, 5))
        p.cloud(f"post-{side}", ROOT, "steel", (1.2, 3, 3), (x, 0.08, 0.1095, 0.029, 0.03, 5), (x + 0.002, 0.9, 0.167, 0.03, 0.03, 5), (x - 0.002, 1.8, 0.23, 0.03, 0.03, 5), (x, 2.6, 0.2857, 0.029, 0.03, 5))
        p.cloud(f"strip-{side}", ROOT, "rubber", (1.3, 3.5, 3.5), (x, 0.45, 0.1, 0.024, 0.0075, 4), (x, 1.5, 0.1735, 0.025, 0.0075, 4), (x, 2.55, 0.247, 0.024, 0.0075, 4))
    bar(p, "sole-beam", ROOT, "steel", (1.5, 0.8, 1.2), [(0.07, 0.04, -0.035, 0.039, 0.039, 5), (0.675, 0.042, -0.033, 0.04, 0.04, 5), (1.28, 0.04, -0.035, 0.039, 0.039, 5)])
    bar(p, "rear-beam", ROOT, "steel2", (1, 0.8, 1.2), [(0.07, 0.04, 0.91, 0.039, 0.039, 5), (0.675, 0.042, 0.912, 0.04, 0.04, 5), (1.28, 0.04, 0.91, 0.039, 0.039, 5)], line=False)
    bar(p, "top-rail", ROOT, "steel", (1, 4, 4), [(0.0, 2.63, 0.2857, 0.029, 0.03, 5), (0.5, 2.633, 0.287, 0.03, 0.03, 5), (0.95, 2.628, 0.285, 0.03, 0.03, 5), (1.35, 2.63, 0.2857, 0.029, 0.03, 5)])
    p.dab("chip-post", ROOT, "chip", (1.25, 3.2, 3.2), (1.351, 0.62, 0.148), (0.005, 0.06, 0.022))
    p.dab("chip-runner", ROOT, "chip", (1.45, 1.1, 1.1), (1.34, 0.078, 0.55), (0.022, 0.005, 0.08))
    p.dab("chip-rail", ROOT, "chip", (1.05, 4.1, 4.1), (0.42, 2.632, 0.254), (0.1, 0.02, 0.005))
    p.dab("chip-brace", ROOT, "chip", (1.05, 2.1, 2.1), (1.351, 1.1, 0.545), (0.005, 0.07, 0.024))
    pool(p, {"brace-a", "brace-b", "strip-a", "strip-b", "chip-post", "chip-runner", "chip-rail", "chip-brace"})
    for side, x in (("a", 0.03), ("b", 1.32)):
        beam(p, f"pad-{side}", f"pad-{side}", "pad", (2, 5, 1.5), [(x, 0.12, -0.172, 0.039, 0.039, 5), (x + 0.001, 0.121, -0.05, 0.04, 0.04, 5), (x, 0.12, 0.078, 0.039, 0.039, 5)])
        s.pencil(E_, f"pad-grain-{side}", f"pad-{side}", [(x - 0.022, 0.105), (x - 0.004, 0.125), (x + 0.02, 0.11)], 2.1)
    p.dab("pad-low", "pad-b", "pad2", (2.05, 5.1, 1.6), (1.36, 0.105, -0.05), (0.004, 0.02, 0.1))
    pool(p, {"pad-low"})
    s.pencil(F_, "runner-weld", ROOT, [(0.09, 0.08), (0.12, 0.074), (0.15, 0.082)], 3.6)
    s.pencil(F_, "brace-weld", ROOT, [(0.86, 0.085), (0.895, 0.1), (0.93, 0.088)], 3.6)
    s.glaze(F_, "runner-shade", ROOT, [(0.3, 0.035), (0.9, 0.04), (0.945, 0.03), (0.94, 0.006, K), (0.4, 0.008)], "alizarin", .65, 1.05)
    s.glaze(E_, "beam-shade", ROOT, [(0.6, 0.035), (1.2, 0.04), (1.275, 0.03), (1.27, 0.006, K), (0.7, 0.008)], "alizarin", .65, 1.55)

    for side, x, order in (("a", 0.02, 4), ("b", 1.33, 4)):
        p.cloud(f"inner-{side}", EL, "inner", (4, 6.5, order), (x, 0.16, 0.021, 0.019, 0.053, 8), (x + 0.001, 1.4, 0.022, 0.02, 0.054, 8), (x - 0.001, 2.6, 0.021, 0.02, 0.054, 8), (x, 3.66, 0.021, 0.019, 0.053, 8))
        p.cloud(f"break-{side}", EL, "break", (4, 6.6, order), (x, 0.166, -0.047, 0.014, 0.014, 6), (x, 1.9, -0.047, 0.014, 0.014, 6), (x, 3.654, -0.047, 0.014, 0.014, 6))
        p.cloud(f"cap-{side}", EL, "cap", (4.2, 6.7, order + 0.2), (x, 0.16, -0.0675, 0.019, 0.0075, 6), (x + 0.001, 1.2, -0.068, 0.02, 0.008, 6), (x - 0.001, 2.5, -0.0675, 0.02, 0.0075, 6), (x, 3.66, -0.0675, 0.019, 0.0075, 6))
    for name, y, hy, ink, line in (("sill", 0.18, 0.02, "cap2", False), ("middle", 1.25, 0.03, "cap", True), ("head", 3.64, 0.02, "cap", True)):
        bar(p, f"transom-{name}", EL, ink, (4.1, 3, 4.1), [(0.04, y, 0.0, hy - 0.001, 0.074, 6), (0.6, y + 0.002, 0.0, hy, 0.075, 6), (1.31, y, 0.0, hy - 0.001, 0.074, 6)], line=line)
    p.cloud("interlock", EL, "break", (4.3, 6.4, 4.3), (1.356, 0.16, 0.004, 0.0075, 0.0075, 4), (1.357, 1.9, 0.004, 0.0075, 0.0075, 4), (1.356, 3.66, 0.004, 0.0075, 0.0075, 4))
    pane = [(0.04, 2.45, -0.047, 1.17, 0.014, 10), (0.675, 2.45, -0.047, 1.171, 0.014, 10), (1.31, 2.45, -0.047, 1.17, 0.014, 10)]
    bar(p, "glass", EL, "glass", (3, 2, 3), pane, line=False)
    touch(p, "glass-deep", "deep", 3.2, [(1.1, 1.44, K), (1.125, 1.62), (1.12, 1.85), (1.085, 2.12), (1.02, 2.4), (0.93, 2.66), (0.81, 2.9), (0.67, 3.12), (0.53, 3.3), (0.42, 3.41, K),
                                         (0.5, 3.22), (0.62, 3.02), (0.74, 2.78), (0.84, 2.52), (0.92, 2.24), (0.98, 1.96), (1.03, 1.7), (1.07, 1.53)], -0.066, -0.06)
    p.cloud("glint", EL, "glint", (3.3, 2.1, 3.3), (0.2, 2.1, -0.064, 0.025, 0.003), (0.26, 2.7, -0.064, 0.055, 0.004), (0.33, 3.2, -0.064, 0.05, 0.004), (0.4, 3.5, -0.064, 0.02, 0.003))
    p.cloud("glint-2", EL, "glint", (3.3, 2.1, 3.3), (0.42, 1.5, -0.064, 0.012, 0.003), (0.46, 1.8, -0.064, 0.022, 0.003), (0.52, 2.1, -0.064, 0.012, 0.003))
    for side, x in (("a", 0.056), ("b", 1.294)):
        p.cloud(f"sealant-{side}", EL, "seal", (3.4, 2.1, 3.4), (x, 1.5, -0.064, 0.008, 0.003), (x + 0.003, 2.2, -0.064, 0.011, 0.003), (x - 0.002, 2.9, -0.064, 0.007, 0.003), (x, 3.4, -0.064, 0.009, 0.003))
    p.dab("foil", EL, "seal", (3.4, 2.1, 3.4), (0.13, 1.36, -0.064), (0.07, 0.04, 0.003))
    sheet = [(0.04, 0.71, -0.052, 0.51, 0.009, 10), (0.675, 0.71, -0.052, 0.511, 0.009, 10), (1.31, 0.71, -0.052, 0.51, 0.009, 10)]
    bar(p, "sheet-paper", EL, "sheet", (2.9, 2, 2.9), sheet, line=False, solid=False, views=(E_,))
    bar(p, "sheet", EL, "sheet", (3, 2, 3), sheet, line=False)
    bar(p, "tray", EL, "tray", 2, [(0.04, 0.71, 0.045, 0.51, 0.004, 10), (1.31, 0.71, 0.045, 0.51, 0.004, 10)], views=())
    touch(p, "sheet-shade", "sheet2", 3.2, [(0.66, 0.232, K), (0.85, 0.222), (1.08, 0.226), (1.288, 0.22, K), (1.294, 0.42), (1.29, 0.66), (1.282, 0.88), (1.268, 1.08, K),
                                            (1.235, 0.9), (1.19, 0.7), (1.11, 0.52), (0.99, 0.4), (0.84, 0.33), (0.73, 0.29)], -0.066, -0.06)
    for k, (x, top, low) in enumerate(((0.22, 1.21, 0.7), (0.52, 1.21, 0.52), (0.78, 1.21, 0.85))):
        p.cloud(f"run-off-{k}", EL, "streak", (3.3, 2.1, 3.3), (x + 0.004, low, -0.063, 0.005, 0.003), (x, (top + low) / 2, -0.063, 0.009, 0.003), (x - 0.003, top, -0.063, 0.014, 0.003))
    p.dab("dent-pit", EL, "pit", (3.4, 2.1, 3.4), (0.4, 0.57, -0.063), (0.035, 0.022, 0.004))
    pen(p, "dent", "pencil", (3.5, 2.2, 3.5), [(0.34, 0.63, -0.064), (0.4, 0.66, -0.064), (0.47, 0.625, -0.064)], views=(E_,))
    pen(p, "scratch-a", "pencil", (3.5, 2.2, 3.5), [(0.6, 0.95, -0.064), (0.75, 0.9, -0.064), (0.93, 0.87, -0.064)], views=(E_,))
    pen(p, "scratch-b", "pencil", (3.5, 2.2, 3.5), [(0.15, 0.36, -0.064), (0.3, 0.33, -0.064)], views=(E_,))
    for k, x in enumerate((0.45, 0.9)):
        p.dab(f"blind-hole-{k}", EL, "pit", (4.4, 3.1, 4.4), (x, 1.25, -0.076), (0.012, 0.012, 0.004))
    for k, (x0, x1, y) in enumerate(((0.002, 0.04, 1.22), (1.31, 1.348, 1.28), (0.002, 0.04, 3.62))):
        pen(p, f"cap-joint-{k}", "pencil", (4.5, 3.2, 4.5), [(x0, y, -0.077), (x1, y + 0.002, -0.077)], views=(E_,))
    p.cloud("cap-shade", EL, "cap2", (4.4, 6.8, 4.4), (1.332, 0.2, -0.077, 0.012, 0.003), (1.334, 1.0, -0.077, 0.013, 0.003), (1.333, 2.1, -0.077, 0.006, 0.003))
    bar(p, "gasket-head", EL, "gasket", (4.6, 7, 6), [(0.2, 3.667, 0.01, 0.0075, 0.0075), (0.6, 3.669, 0.018, 0.0075, 0.0075), (0.95, 3.667, 0.008, 0.0075, 0.0075)], line=False)
    p.cloud("gasket-loose", EL, "gasket", (4.6, 7, 6), (0.092, 3.23, -0.082, 0.0075, 0.0075), (0.08, 3.36, -0.083, 0.0075, 0.0075), (0.055, 3.49, -0.082, 0.0075, 0.0075), (0.034, 3.58, -0.082, 0.0075, 0.0075))
    for side, x in (("a", 0.02), ("b", 1.33)):
        p.cloud(f"hook-back-{side}", EL, "hook", (2, 7.2, 5), (x, 3.36, 0.095, 0.008, 0.019, 4), (x, 3.45, 0.096, 0.008, 0.02, 4), (x, 3.54, 0.095, 0.008, 0.019, 4))
        p.cloud(f"hook-arm-{side}", EL, "hook", (2, 7.3, 5.1), (x, 3.48, 0.155, 0.008, 0.039, 4), (x, 3.51, 0.156, 0.008, 0.04, 4), (x, 3.54, 0.155, 0.008, 0.039, 4))
        p.cloud(f"hook-nose-{side}", EL, "hook2", (2, 7.4, 5.2), (x, 3.43, 0.185, 0.008, 0.01, 4), (x, 3.46, 0.185, 0.008, 0.01, 4), (x, 3.485, 0.185, 0.008, 0.01, 4))
        p.cloud(f"jacking-bolt-{side}", EL, "hook2", (2, 7.5, 5.3), (x, 3.538, 0.145, 0.0075, 0.0075), (x, 3.556, 0.145, 0.0075, 0.0075), (x, 3.574, 0.145, 0.0075, 0.0075))
    p.dab("lifting-hole", EL, "pit", (4.5, 7.6, 4.5), (1.351, 3.56, 0.03), (0.004, 0.016, 0.016))
    pool(p, {"break-a", "break-b", "interlock", "glint", "glint-2", "sealant-a", "sealant-b", "foil", "run-off-0", "run-off-1", "run-off-2", "dent-pit", "blind-hole-0", "blind-hole-1", "cap-shade", "gasket-loose",
             "hook-nose-a", "hook-nose-b", "jacking-bolt-a", "jacking-bolt-b", "lifting-hole"})
    edge = [(1.31, 1.91, 0.0, 1.75, 0.075, 8), (1.35, 1.91, 0.0, 1.75, 0.075, 8)]
    for name in ("edge-paper", "edge-paper-2"):
        bar(p, name, EL, "white", 6.3, edge, line=False, solid=False, views=(F_,))
    hide(p, E_, "brace-a", "brace-b", "strip-a", "strip-b", "rear-beam", "chip-brace", "chip-post", "break-a", "break-b", "inner-a", "inner-b", "lifting-hole", *[f"{part}-{side}" for part in ("hook-back", "hook-arm", "hook-nose", "jacking-bolt") for side in "ab"])
    hide(p, F_, "runner-a", "post-a", "brace-a", "strip-a", "pad-a", "inner-a", "break-a", "cap-a", "hook-back-a", "hook-arm-a", "hook-nose-a", "jacking-bolt-a", "transom-sill", "transom-middle", "transom-head", "sole-beam", "rear-beam", "top-rail", "chip-rail")
    s.wash(F_, "top-rail", ROOT, [(0.257, 2.601, K), (0.286, 2.598), (0.316, 2.602, K), (0.317, 2.66, K), (0.287, 2.662), (0.256, 2.659, K)], "alizarin-pale", .85, 4)
    s.wash(F_, "sole-beam", ROOT, [(-0.075, 0.001, K), (-0.035, 0.0), (0.005, 0.002, K), (0.006, 0.08, K), (-0.034, 0.082), (-0.074, 0.079, K)], "alizarin", .65, 0.8, role="texture")
    s.wash(F_, "rear-beam", ROOT, [(0.87, 0.001, K), (0.91, 0.0), (0.95, 0.002, K), (0.951, 0.08, K), (0.911, 0.082), (0.871, 0.079, K)], "alizarin", .65, 0.8, role="texture")


def s100(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-0.15, 0.0), (0.6, 0.014), (1.5, 0.0), (1.57, -0.03), (0.7, -0.055), (-0.1, -0.035)])
    s.ground(F_, "ground", ROOT, [(-0.38, 0.0), (0.3, 0.014), (1.08, 0.0), (1.15, -0.03), (0.4, -0.055), (-0.33, -0.035)])
    s.ground(P_, "ground", ROOT, [(0.2, -0.26), (0.8, -0.28), (1.37, -0.255), (1.39, 0.7), (1.47, 0.5), (1.51, -0.2), (1.37, -0.37), (0.5, -0.36)])
    for side, x in (("a", 0.03), ("b", 1.32)):
        beam(p, f"runner-{side}", ROOT, "steel", (1.4, 1, 1), [(x, 0.04, -0.25, 0.039, 0.039, 4), (x + 0.004, 0.042, 0.4, 0.04, 0.04, 4), (x, 0.04, 0.95, 0.039, 0.039, 4)])
        p.cloud(f"brace-{side}", ROOT, "steel2", (1, 2, 2), (x, 0.08, 0.895, 0.029, 0.031, 4), (x + 0.004, 1.0, 0.578, 0.03, 0.033, 4), (x, 1.9, 0.2685, 0.029, 0.031, 4))
        p.cloud(f"post-{side}", ROOT, "steel", (1.2, 3, 3), (x, 0.08, 0.1095, 0.029, 0.03, 4), (x - 0.004, 1.35, 0.198, 0.03, 0.031, 4), (x, 2.6, 0.2857, 0.029, 0.03, 4))
    bar(p, "sole-beam", ROOT, "steel", (1.5, 0.8, 1.2), [(0.07, 0.04, -0.035, 0.039, 0.039, 4), (0.675, 0.043, -0.032, 0.04, 0.04, 4), (1.28, 0.04, -0.035, 0.039, 0.039, 4)])
    bar(p, "rear-beam", ROOT, "steel2", (1, 0.8, 1.2), [(0.07, 0.04, 0.91, 0.039, 0.039, 4), (1.28, 0.04, 0.91, 0.039, 0.039, 4)], line=False)
    bar(p, "top-rail", ROOT, "steel", (1, 4, 4), [(0.0, 2.63, 0.2857, 0.029, 0.03, 4), (0.7, 2.635, 0.288, 0.03, 0.03, 4), (1.35, 2.63, 0.2857, 0.029, 0.03, 4)])
    p.dab("chip-rail", ROOT, "chip", (1.05, 4.1, 4.1), (0.45, 2.632, 0.25), (0.13, 0.024, 0.008))
    p.dab("chip-post", ROOT, "chip", (1.25, 3.2, 3.2), (1.352, 0.7, 0.154), (0.008, 0.09, 0.024))
    pool(p, {"brace-a", "brace-b", "chip-rail", "chip-post"})
    for side, x in (("a", 0.03), ("b", 1.32)):
        beam(p, f"pad-{side}", f"pad-{side}", "pad", (2, 5, 1.5), [(x, 0.12, -0.172, 0.039, 0.039, 4), (x, 0.121, 0.078, 0.04, 0.04, 4)])

    for side, x in (("a", 0.02), ("b", 1.33)):
        p.cloud(f"mullion-{side}", EL, "cap", (4.2, 6.7, 4.2), (x, 0.16, 0.0, 0.019, 0.074, 6), (x + 0.002, 1.5, 0.002, 0.02, 0.075, 6), (x - 0.001, 2.7, 0.0, 0.02, 0.075, 6), (x, 3.66, 0.0, 0.019, 0.074, 6))
    p.cloud("break", EL, "break", (4, 6.8, 4), (1.353, 0.2, -0.047, 0.004, 0.015, 4), (1.353, 1.9, -0.047, 0.004, 0.015, 4), (1.353, 3.62, -0.047, 0.004, 0.015, 4))
    for name, y, hy, ink, line in (("sill", 0.18, 0.02, "cap2", False), ("middle", 1.25, 0.03, "cap", True), ("head", 3.64, 0.02, "cap", True)):
        bar(p, f"transom-{name}", EL, ink, (4.1, 3, 4.1), [(0.04, y, 0.0, hy, 0.074, 6), (0.7, y + 0.003, 0.0, hy, 0.075, 6), (1.31, y, 0.0, hy, 0.074, 6)], line=line)
    bar(p, "glass", EL, "glass", (3, 2, 3), [(0.04, 2.45, -0.045, 1.17, 0.016, 10), (1.31, 2.45, -0.045, 1.17, 0.016, 10)], line=False)
    touch(p, "glass-deep", "deep", 3.2, [(1.09, 1.46, K), (1.12, 1.8), (1.07, 2.2), (0.96, 2.6), (0.8, 2.95), (0.6, 3.24), (0.44, 3.4, K), (0.55, 3.14), (0.72, 2.84), (0.86, 2.5), (0.95, 2.14), (1.02, 1.78)], -0.071, -0.06)
    p.cloud("glint", EL, "glint", (3.3, 2.1, 3.3), (0.2, 2.2, -0.065, 0.03, 0.005), (0.28, 2.85, -0.065, 0.06, 0.005), (0.38, 3.45, -0.065, 0.025, 0.005))
    sheet = [(0.04, 0.71, -0.052, 0.51, 0.009, 10), (1.31, 0.71, -0.052, 0.51, 0.009, 10)]
    bar(p, "sheet-paper", EL, "sheet", (2.9, 2, 2.9), sheet, line=False, solid=False, views=(E_,))
    bar(p, "sheet", EL, "sheet", (3, 2, 3), sheet, line=False)
    bar(p, "tray", EL, "tray", 2, [(0.04, 0.71, 0.045, 0.51, 0.006, 10), (1.31, 0.71, 0.045, 0.51, 0.006, 10)], views=())
    touch(p, "sheet-shade", "sheet2", 3.2, [(0.7, 0.24, K), (1.0, 0.228), (1.284, 0.232, K), (1.288, 0.56), (1.276, 0.88), (1.255, 1.06, K), (1.2, 0.76), (1.07, 0.5), (0.88, 0.36)], -0.071, -0.06)
    p.cloud("run-off", EL, "streak", (3.3, 2.1, 3.3), (0.5, 0.55, -0.064, 0.012, 0.005), (0.495, 0.9, -0.064, 0.016, 0.005), (0.49, 1.21, -0.064, 0.026, 0.005))
    p.dab("dent-pit", EL, "pit", (3.4, 2.1, 3.4), (0.4, 0.58, -0.064), (0.04, 0.03, 0.006))
    pen(p, "scratch", "pencil", (3.5, 2.2, 3.5), [(0.6, 0.95, -0.067), (0.76, 0.9, -0.067), (0.93, 0.87, -0.067)], views=(E_,), radius=0.005)
    bar(p, "gasket-head", EL, "gasket", (4.6, 7, 6), [(0.2, 3.673, 0.01, 0.014, 0.015), (0.6, 3.675, 0.02, 0.014, 0.015), (0.95, 3.673, 0.008, 0.014, 0.015)], line=False)
    p.cloud("gasket-loose", EL, "gasket", (4.6, 7, 6), (0.095, 3.2, -0.088, 0.015, 0.013), (0.075, 3.4, -0.089, 0.015, 0.013), (0.036, 3.58, -0.088, 0.015, 0.013))
    for side, x in (("a", 0.02), ("b", 1.33)):
        p.cloud(f"hook-{side}", EL, "hook", (2, 7.2, 5), (x, 3.36, 0.095, 0.015, 0.02, 3), (x, 3.47, 0.1, 0.015, 0.024, 3), (x, 3.485, 0.135, 0.015, 0.06, 3), (x, 3.54, 0.135, 0.015, 0.06, 3))
    pool(p, {"break", "glint", "run-off", "dent-pit", "gasket-loose"})
    edge = [(1.31, 1.91, 0.0, 1.75, 0.075, 8), (1.35, 1.91, 0.0, 1.75, 0.075, 8)]
    for name in ("edge-paper", "edge-paper-2"):
        bar(p, name, EL, "white", 6.3, edge, line=False, solid=False, views=(F_,))
    hide(p, E_, "brace-a", "brace-b", "rear-beam", "chip-post", "break", "hook-a", "hook-b")
    hide(p, F_, "runner-a", "post-a", "brace-a", "pad-a", "mullion-a", "hook-a", "transom-sill", "transom-middle", "transom-head", "sole-beam", "rear-beam", "top-rail", "chip-rail")
    s.wash(F_, "top-rail", ROOT, [(0.256, 2.6, K), (0.287, 2.597), (0.317, 2.602, K), (0.316, 2.66, K), (0.285, 2.663), (0.255, 2.659, K)], "alizarin-pale", .85, 4)
    s.wash(F_, "sole-beam", ROOT, [(-0.075, 0.0, K), (0.005, 0.002, K), (0.006, 0.08, K), (-0.074, 0.079, K)], "alizarin", .65, 0.8, role="texture")
    s.wash(F_, "rear-beam", ROOT, [(0.87, 0.0, K), (0.95, 0.002, K), (0.951, 0.08, K), (0.871, 0.079, K)], "alizarin", .65, 0.8, role="texture")
    s.pencil(E_, "pad-grain", "pad-b", [(1.3, 0.105), (1.32, 0.125), (1.345, 0.11)], 2.1)


def s200(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-0.18, 0.0), (0.6, 0.03), (1.52, 0.0), (1.62, -0.06), (0.7, -0.12), (-0.12, -0.07)])
    s.ground(F_, "ground", ROOT, [(-0.4, 0.0), (0.3, 0.03), (1.1, 0.0), (1.2, -0.06), (0.4, -0.12), (-0.34, -0.07)])
    s.ground(P_, "ground", ROOT, [(0.25, -0.26), (0.9, -0.28), (1.38, -0.25), (1.4, 0.7), (1.52, 0.45), (1.55, -0.25), (1.36, -0.4), (0.5, -0.39)])
    for side, x in (("a", 0.03), ("b", 1.32)):
        beam(p, f"runner-{side}", ROOT, "steel", (1.4, 1, 1), [(x, 0.04, -0.25, 0.039, 0.04, 4), (x + 0.006, 0.043, 0.4, 0.04, 0.042, 4), (x, 0.04, 0.95, 0.039, 0.04, 4)], line=False)
        p.cloud(f"brace-{side}", ROOT, "steel2", (1, 2, 2), (x, 0.08, 0.895, 0.03, 0.033), (x + 0.006, 1.0, 0.575, 0.031, 0.035), (x, 1.9, 0.2685, 0.03, 0.033))
        p.cloud(f"post-{side}", ROOT, "steel", (1.2, 3, 3), (x, 0.08, 0.1095, 0.03, 0.03), (x - 0.006, 1.4, 0.2, 0.031, 0.032), (x, 2.6, 0.2857, 0.03, 0.03))
    bar(p, "sole-beam", ROOT, "steel2", (1.5, 0.8, 1.2), [(0.07, 0.04, -0.035, 0.039, 0.04, 4), (0.675, 0.044, -0.03, 0.04, 0.042, 4), (1.28, 0.04, -0.035, 0.039, 0.04, 4)], line=False)
    bar(p, "rear-beam", ROOT, "steel2", (1, 0.8, 1.2), [(0.07, 0.04, 0.91, 0.039, 0.04, 4), (1.28, 0.04, 0.91, 0.039, 0.04, 4)], line=False)
    bar(p, "top-rail", ROOT, "steel", (1, 4, 4), [(0.0, 2.63, 0.2857, 0.03, 0.03), (0.7, 2.637, 0.29, 0.031, 0.031), (1.35, 2.63, 0.2857, 0.03, 0.03)], line=False)
    pool(p, {"brace-a", "brace-b", "post-a", "post-b"})
    for side, x in (("a", 0.03), ("b", 1.32)):
        beam(p, f"pad-{side}", f"pad-{side}", "pad2", (2, 5, 1.5), [(x, 0.12, -0.172, 0.039, 0.039, 4), (x, 0.121, 0.078, 0.04, 0.04, 4)], line=False)
    for side, x in (("a", 0.028), ("b", 1.322)):
        p.cloud(f"mullion-{side}", EL, "cap", (4.2, 6.7, 4.2), (x, 0.16, 0.0, 0.028, 0.074, 5), (x + 0.003, 1.9, 0.003, 0.03, 0.075, 5), (x, 3.66, 0.0, 0.028, 0.074, 5))
    for name, y, ink, line in (("sill", 0.19, "cap2", False), ("middle", 1.25, "cap", True), ("head", 3.63, "cap", False)):
        bar(p, f"transom-{name}", EL, ink, (4.1, 3, 4.1), [(0.05, y, 0.0, 0.03, 0.074, 5), (0.7, y + 0.005, 0.0, 0.031, 0.075, 5), (1.3, y, 0.0, 0.03, 0.074, 5)], line=line)
    bar(p, "glass", EL, "glass", (3, 2, 3), [(0.05, 2.44, -0.045, 1.16, 0.016, 8), (1.3, 2.44, -0.045, 1.16, 0.016, 8)], line=False)
    touch(p, "glass-deep", "deep", 3.2, [(1.08, 1.5, K), (1.11, 1.95), (1.0, 2.5), (0.78, 2.98), (0.5, 3.34, K), (0.68, 2.9), (0.87, 2.45), (0.98, 1.95)], -0.081, -0.06)
    sheet = [(0.05, 0.72, -0.05, 0.5, 0.012, 8), (1.3, 0.72, -0.05, 0.5, 0.012, 8)]
    bar(p, "sheet-paper", EL, "sheet", (2.9, 2, 2.9), sheet, line=False, solid=False, views=(E_,))
    bar(p, "sheet", EL, "sheet", (3, 2, 3), sheet, line=False)
    touch(p, "sheet-shade", "sheet2", 3.2, [(0.72, 0.26, K), (1.26, 0.25, K), (1.266, 0.62), (1.24, 1.0, K), (1.16, 0.62), (0.96, 0.4)], -0.081, -0.06)
    bar(p, "gasket-head", EL, "gasket", (4.6, 7, 6), [(0.2, 3.683, 0.01, 0.028, 0.03), (0.6, 3.687, 0.02, 0.03, 0.03), (0.95, 3.683, 0.008, 0.028, 0.03)], line=False)
    for side, x in (("a", 0.03), ("b", 1.32)):
        p.cloud(f"hook-{side}", EL, "hook2", (2, 7.2, 5), (x, 3.36, 0.12, 0.03, 0.045, 3), (x, 3.46, 0.135, 0.03, 0.06, 3), (x, 3.54, 0.135, 0.03, 0.06, 3))
    pool(p, {"hook-a", "hook-b"})
    edge = [(1.29, 1.91, 0.0, 1.75, 0.075, 8), (1.35, 1.91, 0.0, 1.75, 0.075, 8)]
    for name in ("edge-paper", "edge-paper-2"):
        bar(p, name, EL, "white", 6.3, edge, line=False, solid=False, views=(F_,))
    hide(p, E_, "brace-a", "brace-b", "rear-beam", "hook-a", "hook-b")
    hide(p, F_, "runner-a", "post-a", "brace-a", "pad-a", "mullion-a", "hook-a", "transom-sill", "transom-middle", "transom-head", "sole-beam", "rear-beam", "top-rail")
    s.wash(F_, "top-rail", ROOT, [(0.25, 2.596, K), (0.322, 2.6, K), (0.32, 2.664, K), (0.252, 2.662, K)], "alizarin", .65, 4, role="texture")


def s500(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-0.2, 0.0), (0.6, 0.04), (1.55, 0.0), (1.66, -0.12), (0.7, -0.2), (-0.14, -0.13)])
    s.ground(F_, "ground", ROOT, [(-0.42, 0.0), (0.3, 0.04), (1.12, 0.0), (1.22, -0.12), (0.4, -0.2), (-0.36, -0.13)])
    s.ground(P_, "ground", ROOT, [(0.3, -0.27), (1.38, -0.25), (1.4, 0.6), (1.58, 0.3), (1.55, -0.4), (0.6, -0.45)])
    for side, x in (("a", 0.04), ("b", 1.31)):
        beam(p, f"runner-{side}", ROOT, "steel", (1.4, 1, 1), [(x, 0.05, -0.25, 0.05, 0.05), (x, 0.055, 0.4, 0.055, 0.055), (x, 0.05, 0.95, 0.05, 0.05)], line=False)
        p.cloud(f"brace-{side}", ROOT, "steel2", (1, 2, 2), (x, 0.08, 0.89, 0.05, 0.055), (x, 1.0, 0.575, 0.054, 0.058), (x, 1.9, 0.27, 0.05, 0.055))
        p.cloud(f"post-{side}", ROOT, "steel", (1.2, 3, 3), (x, 0.08, 0.14, 0.05, 0.05), (x, 1.4, 0.22, 0.054, 0.054), (x, 2.62, 0.29, 0.05, 0.05))
    bar(p, "sole-beam", ROOT, "steel2", (1.5, 0.8, 1.2), [(0.06, 0.06, -0.02, 0.06, 0.055), (0.675, 0.066, -0.015, 0.064, 0.058), (1.29, 0.06, -0.02, 0.06, 0.055)], line=False)
    bar(p, "top-rail", ROOT, "steel", (1, 4, 4), [(0.0, 2.63, 0.29, 0.05, 0.05), (0.7, 2.64, 0.295, 0.054, 0.052), (1.35, 2.63, 0.29, 0.05, 0.05)], line=False)
    pool(p, {"brace-a", "brace-b", "post-a", "post-b"})
    slab = [(0.0, 1.91, 0.0, 1.745, 0.073, 5), (0.675, 1.915, 0.003, 1.75, 0.075, 5), (1.35, 1.91, 0.0, 1.745, 0.073, 5)]
    bar(p, "frame", EL, "cap", 4, slab, cap=(0.004, 0.004), views=(P_,))
    bar(p, "frame", EL, "white", (4, 6, 4), slab, cap=(0.004, 0.004), views=(E_, F_), solid=False)
    bar(p, "glass", EL, "glass", (4.2, 5, 4.2), [(0.08, 2.47, -0.066, 1.11, 0.014, 6), (1.27, 2.47, -0.066, 1.11, 0.014, 6)], line=False)
    sheet = [(0.08, 0.72, -0.066, 0.47, 0.014, 6), (1.27, 0.72, -0.066, 0.47, 0.014, 6)]
    bar(p, "sheet", EL, "sheet", 4.2, sheet, line=False, views=())
    touch(p, "glass-deep", "deep", 4.4, [(1.06, 1.6, K), (1.1, 2.1), (0.92, 2.75), (0.58, 3.25, K), (0.8, 2.7), (0.95, 2.1)], -0.115, -0.08)
    for side, x in (("a", 0.04), ("b", 1.31)):
        p.cloud(f"hook-{side}", EL, "hook2", (2, 7, 5), (x, 3.34, 0.13, 0.04, 0.05), (x, 3.45, 0.14, 0.045, 0.065), (x, 3.55, 0.13, 0.04, 0.05))
    pool(p, {"hook-a", "hook-b"})
    hide(p, E_, "brace-a", "brace-b", "post-a", "post-b", "top-rail", "hook-a", "hook-b")
    hide(p, F_, "runner-a", "post-a", "brace-a", "hook-a", "glass", "sole-beam", "top-rail")
    hide(p, P_, "glass", "brace-a", "brace-b")


SHEETS = [
    (50, s50,
     [("The facade element as it stands at the component exchange, painted wet: a thin frame of pale neutral aluminium in pencil round a tall pane of pale ultramarine with one slim deep brush stroke of reflection and two streaks of bare paper, "
       "below the 60 mm transom the chalked spandrel sheet as paper with a shadow-blue touch hugging the lower right corner; the stillage is alizarin red, its braces in the full pigment, sienna where the paint is chipped.",
       "Das Fassadenelement, wie es in der Bauteilbörse steht, nass gemalt: ein schmaler Rahmen aus hellem neutralem Aluminium in Bleistift um eine hohe Scheibe in hellem Ultramarin mit einem schmalen tiefen Pinselstrich als Spiegelung und zwei Streifen blanken Papiers, "
       "unter dem 60-mm-Riegel das ausgekreidete Brüstungsblech als Papier mit einem Tupfer Schattenblau in der unteren rechten Ecke; "
       "das Gestell ist Alizarinrot, seine Streben im vollen Pigment, Siena, wo der Lack abgeplatzt ist."),
      ("Element 1.35 x 3.50 x 0.15 m leaning 4 degrees, stillage 1.35 x 1.20 x 2.66 m. Caps, rubber strips, gasket cords, interlock rib and jacking bolts are painted 15 mm thick, the hook brackets 16 mm.",
       "Element 1,35 x 3,50 x 0,15 m, 4 Grad geneigt, Gestell 1,35 x 1,20 x 2,66 m. Deckschalen, Gummistreifen, Dichtungsschnüre, Koppelsteg und Stellschrauben sind 15 mm dick gemalt, die Einhängekonsolen 16 mm."),
      ("Each mullion is cap, dark thermal break and inner profile side by side in the side view and one cap stroke from the front; the insulating unit is one pane; transoms are single members; the sealant residue is an ochre line along each glass edge.",
       "Jeder Pfosten ist in der Seitenansicht Deckschale, dunkler Wärmedämmsteg und Innenprofil nebeneinander und von vorn ein Strich Deckschale; das Isolierglas ist eine Scheibe; die Riegel sind einzelne Stäbe; "
       "die Dichtstoffreste sind eine Ockerlinie an jeder Glaskante."),
      ("Glazing gaskets, spacer bar, mineral wool, bracket screws, shackle wear, the tape residue; one of the three cap joints per side.",
       "Verglasungsdichtungen, Abstandhalter, Mineralwolle, Konsolenschrauben, Schäkelspuren, die Klebebandreste; von den drei Deckschalenstössen je Seite einer.")],
     [("About sixty soft bodies: the stillage as runners, beams, leaning posts with rubber strips, braces and top rail, two pads, the element as mullions of cap, break and inner profile, three transoms, pane, spandrel sheet and tray, hook brackets in three pieces; "
       "second washes are bodies of their own in ultramarine, shadow-blue, sienna and paper.",
       "Rund sechzig weiche Körper: das Gestell als Kufen, Träger, schräge Pfosten mit Gummistreifen, Streben und oberer Holm, zwei Unterlagen, das Element als Pfosten aus Deckschale, Steg und Innenprofil, drei Riegel, Scheibe, Brüstungsblech und Wanne, "
       "Einhängekonsolen in drei Stücken; die zweiten Lavierungen sind eigene Körper in Ultramarin, Schattenblau, Siena und Papier."),
      ("As the 1:50 drawing; reflection and spandrel shade are cut from the outline of their glaze and stand 5 mm proud of glass and sheet, the paper streaks are lenses, pencil lines graphite strokes of 6 mm.",
       "Wie die Zeichnung 1:50; Spiegelung und Brüstungsschatten sind aus dem Umriss ihrer Lasur geschnitten und stehen 5 mm vor Glas und Blech, die Papierstreifen sind Linsen, Bleistiftlinien Graphitstriche von 6 mm."),
      ("Profiles are solid, the hooks are back plate, arm and nose; the dent is a sepia lens under a graphite arc.", "Die Profile sind massiv, die Haken sind Rückenplatte, Arm und Nase; die Delle ist eine Sepialinse unter einem Graphitbogen."),
      ("Weld strokes and pad grain (pencil on the paper), the shade on runner and sole beam and the ground wash.", "Schweissnähte und Maserung der Unterlagen (Bleistift auf dem Papier), der Schatten auf Kufe und Fussträger und die Bodenlavierung.")]),
    (100, s100,
     [("Half the size, a bigger brush: the frame is five pale strokes in pencil, the pane one ultramarine wash with one deep reflection and one streak of paper, the spandrel paper with a blue corner, one run-off streak, one scratch and the dark touch of the dent; "
       "both gasket cords stay as dark lines; the stillage is red posts and runners in pencil with the braces as full-pigment strokes.",
       "Halbe Grösse, grösserer Pinsel: der Rahmen sind fünf helle Striche in Bleistift, die Scheibe eine Lavierung in Ultramarin mit einer tiefen Spiegelung und einem Streifen Papier, die Brüstung Papier mit einer blauen Ecke, "
       "einer Ablaufspur, einem Kratzer und dem dunklen Tupfer der Delle; beide Dichtungsschnüre bleiben als dunkle Linien; das Gestell sind rote Pfosten und Kufen in Bleistift mit den Streben als Striche im vollen Pigment."),
      ("Envelope 1.37 x 1.20 x 3.67 m. Gasket cords and hook brackets are painted 30 mm thick, the thermal break 30 mm wide on the mullion side.",
       "Hülle 1,37 x 1,20 x 3,67 m. Dichtungsschnüre und Einhängekonsolen sind 30 mm dick gemalt, der Dämmsteg 30 mm breit an der Pfostenseite."),
      ("Each mullion is one member with the break as a dark line on its side; each hook is one body with a wider head.", "Jeder Pfosten ist ein Stab mit dem Steg als dunkler Linie an der Seite; jeder Haken ist ein Körper mit breiterem Kopf."),
      ("Rubber strips, interlock rib, jacking bolts, lifting hole, blind fixing holes, sealant residue, foil, cap joints, two run-off streaks, the second scratch, the second paper streak.",
       "Gummistreifen, Koppelsteg, Stellschrauben, Hebebohrung, Blindlöcher, Dichtstoffreste, Folie, Deckschalenstösse, zwei Ablaufspuren, der zweite Kratzer, der zweite Papierstreifen.")],
     [("Thirty-odd soft bodies: runners, two beams, posts, braces and top rail, two pads, two mullions, three transoms, pane, sheet and tray, two hooks, the cords.",
       "Gut dreissig weiche Körper: Kufen, zwei Träger, Pfosten, Streben und oberer Holm, zwei Unterlagen, zwei Pfosten, drei Riegel, Scheibe, Blech und Wanne, zwei Haken, die Schnüre."),
      ("As the 1:100 drawing; the reflection and the spandrel shade stand 10 to 12 mm proud.", "Wie die Zeichnung 1:100; die Spiegelung und der Brüstungsschatten stehen 10 bis 12 mm vor."),
      ("The mullions are solid, the dent is only its dark lens.", "Die Pfosten sind massiv, die Delle ist nur ihre dunkle Linse."),
      ("Pad grain and ground wash (paint on the paper).", "Maserung der Unterlage und Bodenlavierung (Farbe auf dem Papier).")]),
    (200, s200,
     [("One wash per mass: two mullions and the middle transom in pencil, the pane an ultramarine wash with one deep touch, the spandrel paper with one blue touch, sill in the blue of the shadow side; "
       "the stillage is red strokes without a line, braces and beams in the full pigment; the gasket cord on the head is one dark dash, the hooks two dark touches on the room side.",
       "Eine Lavierung je Masse: zwei Pfosten und der mittlere Riegel in Bleistift, die Scheibe eine Lavierung in Ultramarin mit einem tiefen Tupfer, die Brüstung Papier mit einem blauen Tupfer, der Fussriegel im Blau der Schattenseite; "
       "das Gestell sind rote Striche ohne Linie, Streben und Träger im vollen Pigment; die Dichtungsschnur auf dem Kopf ist ein dunkler Strich, die Haken sind zwei dunkle Tupfer auf der Raumseite."),
      ("Envelope 1.37 x 1.20 x 3.69 m. Mullions, transoms, posts and braces are painted 60 mm wide (0.3 mm on paper), the gasket cord 60 mm, the hooks 60 mm.",
       "Hülle 1,37 x 1,20 x 3,69 m. Pfosten, Riegel, Gestellpfosten und Streben sind 60 mm breit gemalt (0,3 mm auf dem Papier), die Dichtungsschnur 60 mm, die Haken 60 mm."),
      ("Head and sill transom carry no line; the hook is one drop.", "Kopf- und Fussriegel tragen keine Linie; der Haken ist ein Tropfen."),
      ("Thermal break, loose cord, every trace on the spandrel, the paper streak in the glass, chips, every pencil detail.", "Dämmsteg, lose Schnur, jede Spur auf der Brüstung, der Papierstreifen im Glas, Lackschäden, jedes Bleistiftdetail.")],
     [("Twenty-two soft bodies: runners, beams, posts, braces, top rail, pads, two mullions, three transoms, pane and sheet with one proud touch each, the cord, two hook drops.",
       "Zweiundzwanzig weiche Körper: Kufen, Träger, Pfosten, Streben, oberer Holm, Unterlagen, zwei Pfosten, drei Riegel, Scheibe und Blech mit je einem vorstehenden Tupfer, die Schnur, zwei Hakentropfen."),
      ("As the 1:200 drawing; the ultramarine and the blue touch stand 20 mm proud of glass and sheet.", "Wie die Zeichnung 1:200; der Tupfer in Ultramarin und der blaue stehen 20 mm vor Glas und Blech."),
      ("Posts and braces are round strokes.", "Pfosten und Streben sind runde Striche."),
      ("The ground wash (paint on the paper).", "Die Bodenlavierung (Farbe auf dem Papier).")]),
    (500, s500,
     [("The sign of the object, seven millimetres tall on the paper: one upright slab in pencil, its upper two thirds washed pale ultramarine with one deep stroke, frame and lower third left as paper, on a red foot; "
       "from the side a thin paper stroke in pencil leaning against a red triangle, on a blue dash.",
       "Das Zeichen des Gegenstands, sieben Millimeter hoch auf dem Papier: eine aufrechte Tafel in Bleistift, ihre oberen zwei Drittel in hellem Ultramarin laviert mit einem tiefen Strich, Rahmen und unteres Drittel als Papier belassen, auf einem roten Fuss; "
       "von der Seite ein dünner Papierstrich in Bleistift, an ein rotes Dreieck gelehnt, auf einem blauen Strich."),
      ("Envelope 1.35 x 1.20 x 3.66 m. Posts, braces, runners and top rail are painted 100 to 110 mm wide instead of 60 to 80 mm, the frame 80 mm instead of 40 mm, the hooks 90 mm.",
       "Hülle 1,35 x 1,20 x 3,66 m. Pfosten, Streben, Kufen und oberer Holm sind 100 bis 110 mm breit gemalt statt 60 bis 80 mm, der Rahmen 80 mm statt 40 mm, die Haken 90 mm."),
      ("The element is one contour: the pane is its only wash, frame and spandrel sheet are the paper inside the line; the slab is grey only in plan.", "Das Element ist eine Kontur: die Scheibe ist seine einzige Lavierung, Rahmen und Brüstungsblech sind das Papier innerhalb der Linie; grau ist die Tafel nur im Grundriss."),
      ("Pads, rear beam, gasket cords, every trace of use, every pencil line but the contour of the slab.", "Unterlagen, hinterer Träger, Dichtungsschnüre, jede Gebrauchsspur, jede Bleistiftlinie ausser der Kontur der Tafel.")],
     [("Fourteen bodies: two runners, two posts, two braces, sole beam and top rail, the slab with pane, sheet and an ultramarine drop proud on the pane, two hook drops.",
       "Vierzehn Körper: zwei Kufen, zwei Pfosten, zwei Streben, Fussträger und oberer Holm, die Tafel mit Scheibe, Blech und einem Tropfen in Ultramarin, der auf der Scheibe vorsteht, zwei Hakentropfen."),
      ("As the 1:500 drawing; the drop stands 35 mm proud of the pane.", "Wie die Zeichnung 1:500; der Tropfen steht 35 mm vor der Scheibe."),
      ("The slab is solid: nothing shows through the glass.", "Die Tafel ist massiv: durch das Glas scheint nichts."),
      ("The ground dash (paint on the paper).", "Der Bodenstrich (Farbe auf dem Papier).")]),
]
only = [int(a) for a in sys.argv[1:]]
for scale, artist, drawn, modelled in SHEETS:
    if only and scale not in only: continue
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
