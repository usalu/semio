"""🪟 Aquarell sheets of the reclaimed window shutters (🧱️components/reclaimed-window-shutters): four scales, each drawn for itself."""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, text
from garden import Garden
from ra33_joinery import pool

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🧱️components/reclaimed-window-shutters", "stack"
PINE, BARE, IRON, SOFT = "pine-painted", "pine-bare", "wrought-iron", "softwood"
INK = {
    "green": (PINE, "sap-green-pale", .88), "panel": (PINE, "sap-green-pale", .8), "green2": (PINE, "sap-green", .68), "cool": (PINE, "shadow-blue", .72), "white": (PINE, "paper", .95),
    "flake": (BARE, "paper", .95), "bare": (BARE, "yellow-ochre-pale", .88), "raw": (BARE, "burnt-sienna-pale", .85),
    "iron": (IRON, "burnt-sienna-pale", .82), "rust": (IRON, "burnt-sienna", .65), "pit": (IRON, "sepia", .5),
    "ochre": (SOFT, "yellow-ochre-pale", .88), "ochre2": (SOFT, "yellow-ochre", .68), "core": (SOFT, "sepia", .5), "pencil": (PINE, "graphite", .35),
}
NOTES = text(
    "A pair of reclaimed louvred pine shutters stacked on two bearers, painted wet: the chalked green oil paint is a pale sap-green wash inside a broken pencil line, "
    "the shadows between the slats are loose strokes of full sap green, the wrought-iron strap hinges are sienna brush lines with a rust bloom at the eye, the softwood bearers ochre. "
    "The missing slat stays a true gap, the replaced slat an unpainted ochre stroke, the flaked paint bare paper.",
    "Ein Paar gebrauchte Jalousieläden aus Kiefer, auf zwei Lagerhölzern gestapelt, nass gemalt: die ausgekreidete grüne Ölfarbe ist eine helle saftgrüne Lavierung in gebrochener Bleistiftlinie, "
    "die Schatten zwischen den Lamellen sind lockere Striche in vollem Saftgrün, die geschmiedeten Langbänder Pinsellinien in Siena mit einer Rostblüte am Auge, die Lagerhölzer ockerfarben. "
    "Die fehlende Lamelle bleibt eine echte Lücke, die ersetzte ein ungestrichener ockerfarbener Strich, die abgeblätterte Farbe blankes Papier.")
V = -0.013


def loft(p, id, bone, ink, z, sections, **more):
    """🫧 A soft body along its bone (u, v, w, half depth, half width[, exponent]) in an ink of the palette, the same in drawing and model."""
    material, swatch, tone = INK[ink]
    p.soft(id, bone, sections, swatch, material, tone, z, **{"flow": 2, "cap": (0.003, 0.003), **more})


def bar(p, id, bone, ink, z, points, line=True, role="body", **more):
    """🖌️ One brush line across its bone: bone-frame points (u, v, w, half along u, half along v[, exponent]) in order along w."""
    material, swatch, tone = INK[ink]
    p.tube(id, bone, board.flowing(points, 3), swatch, material, tone, z, line=line, role=role, tips=not line and len(points[0]) == 5, **more)


def beam(p, id, bone, ink, z, points, line=True):
    """🪵 A timber lying across the stack: world points (x, y, z, half x, half y[, exponent]) along z."""
    bar(p, id, bone, ink, z, [(*p.local(bone, q[:3]), *q[3:]) for q in points], line=line)


def under(p, id, bone, sections, z=3.9, views=(P_,)):
    """📄 Two layers of opaque paper below a leaf, in the plan against the leaf under it, in the front view against the straps behind the hung leaf."""
    for layer in ("", "-2"):
        loft(p, id + layer, bone, "white", z, sections, line=False, solid=False, views=views)


def s50(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-0.08, 0.0), (0.4, 0.006), (1.0, 0.003), (1.58, 0.0), (1.62, -0.016), (1.0, -0.03), (0.4, -0.027), (-0.05, -0.02)])
    s.ground(F_, "ground", ROOT, [(-0.42, 0.0), (-0.1, 0.006), (0.2, 0.003), (0.4, 0.0), (0.44, -0.016), (0.1, -0.03), (-0.2, -0.027), (-0.4, -0.02)])
    s.ground(P_, "ground", ROOT, [(0.5, -0.362), (1.1, -0.372), (1.512, -0.36), (1.516, 0.1), (1.54, 0.24), (1.6, 0.0), (1.62, -0.33), (1.5, -0.45), (0.9, -0.46), (0.55, -0.42)])
    beam(p, "bearer-front", "stack", "ochre", 1, [(0.28, 0.03, -0.348, 0.029, 0.029, 5), (0.283, 0.031, -0.1, 0.03, 0.03, 5), (0.279, 0.03, 0.15, 0.03, 0.03, 5), (0.28, 0.03, 0.348, 0.029, 0.029, 5)])
    beam(p, "bearer-rear", "stack", "ochre", 1, [(1.22, 0.03, -0.348, 0.029, 0.029, 5), (1.218, 0.03, -0.14, 0.03, 0.03, 5), (1.222, 0.031, 0.1, 0.03, 0.03, 5), (1.22, 0.03, 0.348, 0.029, 0.029, 5)])
    beam(p, "bearer-front-shade", "stack", "ochre2", 1.1, [(0.303, 0.021, -0.33, 0.008, 0.015, 3), (0.305, 0.02, -0.1, 0.009, 0.019, 3), (0.304, 0.022, 0.12, 0.007, 0.012, 3)], line=False)
    beam(p, "bearer-rear-shade", "stack", "ochre2", 1.1, [(1.243, 0.02, -0.34, 0.009, 0.019, 3), (1.245, 0.021, -0.22, 0.009, 0.017, 3), (1.244, 0.022, -0.06, 0.006, 0.011, 3)], line=False)
    p.dot("bearer-front-core", "stack", (0.28, 0.03, -0.349), 0.013, "sepia", SOFT, .5, 1.2)
    p.dot("bearer-rear-core", "stack", (1.223, 0.028, -0.349), 0.011, "sepia", SOFT, .5, 1.2)
    beam(p, "spacer-front", "spacers", "ochre2", 3, [(0.28, 0.108, -0.298, 0.023, 0.0115, 5), (0.282, 0.108, 0.0, 0.024, 0.012, 5), (0.279, 0.108, 0.298, 0.023, 0.0115, 5)], line=False)
    beam(p, "spacer-rear", "spacers", "ochre2", 3, [(1.22, 0.108, -0.298, 0.023, 0.0115, 5), (1.218, 0.108, 0.05, 0.024, 0.012, 5), (1.221, 0.108, 0.298, 0.023, 0.0115, 5)], line=False)
    p.branch("dog-left", "dog-left", "rust", 3.1, (0.478, 0.104, -0.232, 0.007), (0.51, 0.104, -0.249, 0.008), (0.55, 0.104, -0.24, 0.008), (0.59, 0.104, -0.231, 0.008), (0.622, 0.104, -0.248, 0.007))
    p.branch("dog-right", "dog-right", "rust", 3.1, (0.877, 0.104, -0.247, 0.007), (0.91, 0.104, -0.23, 0.008), (0.95, 0.104, -0.241, 0.008), (0.988, 0.104, -0.25, 0.008), (1.023, 0.104, -0.233, 0.007))
    pool(p, {"dog-left", "dog-right"})

    L, S, H = "leaf-left", "louvres-left", "hinge-left"
    loft(p, "stile-hinge-left", L, "green", 2, [(0.0, V, -0.24, 0.0175, 0.034, 6), (0.45, V, -0.242, 0.018, 0.035, 6), (1.05, V, -0.239, 0.018, 0.0355, 6), (1.5, V, -0.24, 0.0175, 0.034, 6)])
    loft(p, "stile-free-left", L, "green", 2, [(0.0, V, 0.2275, 0.017, 0.0215, 6), (0.038, V, 0.229, 0.0175, 0.023, 6), (0.046, V, 0.24, 0.018, 0.035, 6), (0.7, V, 0.242, 0.018, 0.0355, 6), (1.5, V, 0.24, 0.0175, 0.034, 6)])
    loft(p, "rail-bottom-left", L, "green", 2.1, [(0.004, V, 0.0, 0.0165, 0.206, 8), (0.056, V, 0.002, 0.017, 0.207, 8), (0.108, V, 0.0, 0.0165, 0.206, 8)])
    loft(p, "rail-mid-left", L, "green", 2.1, [(0.727, V, 0.0, 0.0165, 0.206, 8), (0.766, V, -0.002, 0.017, 0.207, 8), (0.803, V, 0.0, 0.0165, 0.206, 8)])
    loft(p, "rail-top-left", L, "green", 2.1, [(1.422, V, 0.0, 0.0165, 0.206, 8), (1.46, V, 0.002, 0.017, 0.207, 8), (1.496, V, 0.0, 0.0165, 0.206, 8)])
    loft(p, "panel-left-1", S, "panel", 2.2, [(0.112, V, 0.0, 0.008, 0.204, 8), (0.42, V, 0.002, 0.008, 0.205, 8), (0.723, V, 0.0, 0.008, 0.204, 8)], line=False)
    loft(p, "panel-left-2", S, "panel", 2.2, [(0.807, V, 0.0, 0.008, 0.204, 8), (1.1, V, -0.002, 0.008, 0.205, 8), (1.418, V, 0.0, 0.008, 0.204, 8)], line=False)
    for k, (u, a, b, bow) in enumerate(((0.158, -0.198, 0.196, 0.004), (0.262, -0.2, 0.19, -0.003), (0.362, -0.193, 0.199, 0.005), (0.468, -0.199, 0.2, -0.004), (0.572, -0.196, 0.186, 0.003), (0.672, -0.2, 0.198, -0.003),
                                      (0.848, -0.197, 0.2, 0.004), (0.926, -0.2, 0.192, -0.003), (1.086, -0.194, 0.199, 0.003), (1.182, -0.2, 0.188, -0.005), (1.278, -0.198, 0.2, 0.004), (1.368, -0.2, 0.195, -0.003))):
        bar(p, f"slat-left-{k}", S, "green2", 2.3, [(u, V, a, 0.009, 0.013), (u + bow, V, 0.3 * a, 0.014, 0.0145), (u - bow, V, 0.5 * b, 0.013, 0.0145), (u, V, b, 0.008, 0.013)], line=False)
    bar(p, "slat-bare-left", S, "bare", 2.4, [(1.004, V, -0.2, 0.012, 0.014, 4), (1.006, V, -0.05, 0.013, 0.015, 4), (1.003, V, 0.1, 0.013, 0.015, 4), (1.005, V, 0.2, 0.012, 0.014, 4)])
    loft(p, "shade-stile-left", L, "green2", 2.5, [(0.9, 0.003, -0.26, 0.004, 0.006), (1.15, 0.003, -0.257, 0.004, 0.014), (1.34, 0.003, -0.256, 0.004, 0.015), (1.47, 0.003, -0.255, 0.004, 0.009)], line=False)
    bar(p, "shade-rail-left", L, "green2", 2.5, [(0.09, 0.003, -0.2, 0.01, 0.004), (0.086, 0.003, -0.07, 0.016, 0.004), (0.093, 0.003, 0.06, 0.007, 0.004)], line=False)
    bar(p, "cool-left", S, "cool", 2.35, [(0.822, -0.004, -0.2, 0.008, 0.003), (0.825, -0.004, -0.02, 0.012, 0.003), (0.821, -0.004, 0.13, 0.006, 0.003)], line=False)
    loft(p, "flake-left-1", L, "flake", 2.6, [(0.03, 0.004, 0.1, 0.003, 0.012), (0.058, 0.004, 0.135, 0.003, 0.021), (0.09, 0.004, 0.165, 0.003, 0.01)], line=False)
    loft(p, "flake-left-2", L, "flake", 2.6, [(1.26, 0.004, -0.243, 0.003, 0.01), (1.32, 0.004, -0.238, 0.003, 0.019), (1.39, 0.004, -0.242, 0.003, 0.011)], line=False)
    for k, u in enumerate((0.055, 1.46)):
        bar(p, f"strap-left-{k}", H, "iron", 2.7, [(u, 0.008, 0.0, 0.02, 0.004, 4), (u + 0.001, 0.008, 0.12, 0.017, 0.004, 4), (u - 0.001, 0.008, 0.25, 0.012, 0.0035, 4), (u, 0.008, 0.328, 0.006, 0.003, 4)])
        p.dot(f"eye-left-{k}", H, (u, 0.0, 0.0), 0.011, "burnt-sienna", IRON, .62, 2.8)
        p.dot(f"bolt-left-{k}", H, (u + 0.002, 0.009, 0.092), 0.008, "sepia", IRON, .5, 2.9, squash=(0.5, 1))
    loft(p, "bloom-left", H, "rust", 2.75, [(0.072, 0.006, 0.032, 0.003, 0.012), (0.088, 0.006, 0.036, 0.003, 0.025), (0.112, 0.006, 0.042, 0.003, 0.02), (0.15, 0.006, 0.037, 0.003, 0.006)], line=False, cap=(0.008, 0.012))
    bar(p, "hook-left", H, "rust", 1.9, [(0.05, -0.035, 0.33, 0.006, 0.004), (0.054, -0.035, 0.4, 0.007, 0.004), (0.049, -0.035, 0.455, 0.006, 0.004)], line=False)

    L, S, H = "leaf-right", "louvres-right", "hinge-right"
    under(p, "under-right-a", L, [(0.0, V, 0.0, 0.016, 0.272, 8), (0.25, V, 0.0, 0.016, 0.273, 8), (0.497, V, 0.0, 0.016, 0.272, 8)])
    under(p, "under-right-b", L, [(0.533, V, 0.0, 0.016, 0.272, 8), (1.0, V, 0.0, 0.016, 0.273, 8), (1.5, V, 0.0, 0.016, 0.272, 8)])
    loft(p, "stile-hinge-right", L, "green", 4, [(0.0, V, 0.24, 0.0175, 0.034, 6), (0.55, V, 0.243, 0.018, 0.0355, 6), (1.1, V, 0.239, 0.018, 0.035, 6), (1.5, V, 0.24, 0.0175, 0.034, 6)])
    loft(p, "stile-free-right", L, "green", 4, [(0.0, V, -0.24, 0.0175, 0.034, 6), (0.4, V, -0.238, 0.018, 0.035, 6), (0.95, V, -0.242, 0.018, 0.0355, 6), (1.5, V, -0.24, 0.0175, 0.034, 6)])
    loft(p, "rail-bottom-right", L, "green", 4.1, [(0.004, V, 0.0, 0.0165, 0.206, 8), (0.058, V, -0.002, 0.017, 0.207, 8), (0.108, V, 0.0, 0.0165, 0.206, 8)])
    loft(p, "rail-mid-right", L, "green", 4.1, [(0.727, V, 0.0, 0.0165, 0.206, 8), (0.764, V, 0.002, 0.017, 0.207, 8), (0.803, V, 0.0, 0.0165, 0.206, 8)])
    loft(p, "rail-top-right", L, "green", 4.1, [(1.422, V, 0.0, 0.0165, 0.206, 8), (1.458, V, -0.002, 0.017, 0.207, 8), (1.496, V, 0.0, 0.0165, 0.206, 8)])
    loft(p, "panel-right-1a", S, "panel", 4.2, [(0.112, V, 0.0, 0.008, 0.204, 8), (0.3, V, -0.002, 0.008, 0.205, 8), (0.497, V, 0.0, 0.008, 0.204, 8)], line=False)
    loft(p, "panel-right-1b", S, "panel", 4.2, [(0.533, V, 0.0, 0.008, 0.204, 8), (0.63, V, 0.002, 0.008, 0.205, 8), (0.723, V, 0.0, 0.008, 0.204, 8)], line=False)
    loft(p, "panel-right-2", S, "panel", 4.2, [(0.807, V, 0.0, 0.008, 0.204, 8), (1.12, V, 0.002, 0.008, 0.205, 8), (1.418, V, 0.0, 0.008, 0.204, 8)], line=False)
    for k, (u, a, b, bow) in enumerate(((0.152, -0.2, 0.194, -0.004), (0.246, -0.196, 0.2, 0.003), (0.342, -0.2, 0.188, -0.003), (0.44, -0.198, 0.2, 0.004), (0.59, -0.2, 0.196, 0.003), (0.678, -0.194, 0.2, -0.004),
                                      (0.852, -0.2, 0.198, -0.003), (0.948, -0.197, 0.19, 0.004), (1.044, -0.2, 0.2, -0.004), (1.142, -0.195, 0.199, 0.003), (1.24, -0.2, 0.186, -0.003), (1.34, -0.198, 0.2, 0.004))):
        bar(p, f"slat-right-{k}", S, "green2", 4.3, [(u, V, a, 0.009, 0.013), (u + bow, V, 0.4 * a, 0.014, 0.0145), (u - bow, V, 0.45 * b, 0.013, 0.0145), (u, V, b, 0.008, 0.013)], line=False)
    bar(p, "gap-edge-a", S, "pencil", 4.5, [(0.496, -0.004, -0.2, 0.003, 0.003), (0.494, -0.004, 0.0, 0.003, 0.003), (0.497, -0.004, 0.2, 0.003, 0.003)], role="detail")
    bar(p, "gap-edge-b", S, "pencil", 4.5, [(0.534, -0.004, -0.2, 0.003, 0.003), (0.536, -0.004, 0.02, 0.003, 0.003), (0.533, -0.004, 0.17, 0.003, 0.003)], role="detail")
    loft(p, "shade-stile-right", L, "green2", 4.5, [(0.74, 0.003, -0.262, 0.004, 0.005), (0.98, 0.003, -0.258, 0.004, 0.013), (1.24, 0.003, -0.257, 0.004, 0.015), (1.47, 0.003, -0.255, 0.004, 0.011)], line=False)
    bar(p, "shade-top-right", L, "green2", 4.5, [(1.474, 0.003, -0.2, 0.012, 0.004), (1.47, 0.003, -0.05, 0.017, 0.004), (1.478, 0.003, 0.09, 0.008, 0.004)], line=False)
    bar(p, "shade-mid-right", L, "green2", 4.5, [(0.79, 0.003, -0.19, 0.008, 0.004), (0.787, 0.003, -0.09, 0.011, 0.004), (0.792, 0.003, 0.0, 0.005, 0.004)], line=False)
    bar(p, "cool-right-1", S, "cool", 4.35, [(0.124, -0.004, -0.2, 0.009, 0.003), (0.127, -0.004, 0.0, 0.012, 0.003), (0.123, -0.004, 0.15, 0.006, 0.003)], line=False)
    bar(p, "cool-right-2", S, "cool", 4.35, [(0.82, -0.004, -0.2, 0.008, 0.003), (0.823, -0.004, -0.06, 0.011, 0.003), (0.819, -0.004, 0.08, 0.005, 0.003)], line=False)
    loft(p, "flake-right-1", L, "flake", 4.6, [(0.03, 0.004, -0.19, 0.003, 0.011), (0.06, 0.004, -0.15, 0.003, 0.022), (0.092, 0.004, -0.11, 0.003, 0.012)], line=False)
    loft(p, "flake-right-2", L, "flake", 4.6, [(1.25, 0.004, 0.243, 0.003, 0.01), (1.32, 0.004, 0.238, 0.003, 0.02), (1.395, 0.004, 0.242, 0.003, 0.011)], line=False)
    loft(p, "flake-right-3", L, "flake", 4.6, [(0.44, 0.004, -0.244, 0.003, 0.009), (0.5, 0.004, -0.24, 0.003, 0.018), (0.57, 0.004, -0.243, 0.003, 0.01)], line=False)
    p.dot("flake-raw", L, (0.064, 0.005, -0.148), 0.009, "burnt-sienna-pale", BARE, .85, 4.7, squash=(0.4, 1))
    for k, w in enumerate((-0.13, -0.15, -0.17)):
        loft(p, f"mark-{k}", L, "pencil", 4.8, [(1.442, 0.004, w, 0.003, 0.003), (1.46, 0.004, w + 0.002, 0.003, 0.003), (1.478, 0.004, w, 0.003, 0.003)], role="detail", cap=(0.001, 0.001))
    loft(p, "grain-right", L, "pencil", 4.8, [(0.2, 0.004, 0.25, 0.003, 0.003), (0.5, 0.004, 0.246, 0.003, 0.003), (0.85, 0.004, 0.252, 0.003, 0.003)], role="detail", cap=(0.001, 0.001))
    bar(p, "tenon-right", L, "pencil", 4.8, [(0.727, 0.004, 0.215, 0.003, 0.003), (0.729, 0.004, 0.24, 0.003, 0.003), (0.726, 0.004, 0.268, 0.003, 0.003)], role="detail")
    for k, u in enumerate((0.055, 1.46)):
        bar(p, f"strap-right-{k}", H, "iron", 4.7, [(u, 0.008, -0.328, 0.006, 0.003, 4), (u + 0.001, 0.008, -0.25, 0.012, 0.0035, 4), (u - 0.001, 0.008, -0.12, 0.017, 0.004, 4), (u, 0.008, 0.0, 0.02, 0.004, 4)])
        p.dot(f"eye-right-{k}", H, (u, 0.0, 0.0), 0.011, "burnt-sienna", IRON, .62, 4.8)
        p.dot(f"bolt-right-{k}", H, (u - 0.002, 0.009, -0.095), 0.008, "sepia", IRON, .5, 4.9, squash=(0.5, 1))
    loft(p, "bloom-right", H, "rust", 4.75, [(1.352, 0.006, -0.036, 0.003, 0.006), (1.392, 0.006, -0.043, 0.003, 0.018), (1.42, 0.006, -0.046, 0.003, 0.027), (1.44, 0.006, -0.035, 0.003, 0.013)], line=False, cap=(0.012, 0.008))
    bar(p, "hook-right", H, "rust", 3.8, [(0.05, -0.035, -0.455, 0.006, 0.004), (0.054, -0.035, -0.4, 0.007, 0.004), (0.049, -0.035, -0.33, 0.006, 0.004)], line=False)


def s100(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-0.1, 0.0), (0.5, 0.01), (1.1, 0.004), (1.6, 0.0), (1.66, -0.03), (0.9, -0.05), (0.2, -0.044), (-0.06, -0.03)])
    s.ground(F_, "ground", ROOT, [(-0.44, 0.0), (-0.05, 0.01), (0.25, 0.004), (0.42, 0.0), (0.47, -0.03), (0.1, -0.05), (-0.25, -0.044), (-0.41, -0.03)])
    s.ground(P_, "ground", ROOT, [(0.6, -0.365), (1.2, -0.375), (1.515, -0.36), (1.52, 0.16), (1.6, 0.05), (1.66, -0.32), (1.5, -0.48), (0.8, -0.47)])
    beam(p, "bearer-front", "stack", "ochre", 1, [(0.28, 0.03, -0.347, 0.029, 0.029, 5), (0.284, 0.031, 0.02, 0.03, 0.03, 5), (0.28, 0.03, 0.347, 0.029, 0.029, 5)])
    beam(p, "bearer-rear", "stack", "ochre", 1, [(1.22, 0.03, -0.347, 0.029, 0.029, 5), (1.217, 0.031, -0.04, 0.03, 0.03, 5), (1.22, 0.03, 0.347, 0.029, 0.029, 5)])
    beam(p, "bearer-rear-shade", "stack", "ochre2", 1.1, [(1.24, 0.022, -0.34, 0.015, 0.02, 3), (1.243, 0.021, -0.2, 0.016, 0.02, 3), (1.241, 0.023, -0.02, 0.015, 0.016, 3)], line=False)
    beam(p, "bearer-front-shade", "stack", "ochre2", 1.1, [(0.3, 0.022, -0.34, 0.015, 0.02, 3), (0.302, 0.021, -0.25, 0.016, 0.02, 3), (0.301, 0.023, -0.14, 0.015, 0.015, 3)], line=False)
    beam(p, "spacer-front", "spacers", "ochre2", 3, [(0.28, 0.108, -0.297, 0.024, 0.012, 4), (0.283, 0.108, 0.03, 0.025, 0.012, 4), (0.28, 0.108, 0.297, 0.024, 0.012, 4)], line=False)
    beam(p, "spacer-rear", "spacers", "ochre2", 3, [(1.22, 0.108, -0.297, 0.024, 0.012, 4), (1.217, 0.108, -0.03, 0.025, 0.012, 4), (1.22, 0.108, 0.297, 0.024, 0.012, 4)], line=False)
    p.branch("dog-left", "dog-left", "rust", 3.1, (0.48, 0.108, -0.23, 0.011), (0.55, 0.108, -0.247, 0.012), (0.62, 0.108, -0.232, 0.011))
    p.branch("dog-right", "dog-right", "rust", 3.1, (0.88, 0.108, -0.248, 0.011), (0.95, 0.108, -0.233, 0.012), (1.02, 0.108, -0.246, 0.011))
    pool(p, {"dog-left", "dog-right"})

    L, S, H = "leaf-left", "louvres-left", "hinge-left"
    loft(p, "stile-hinge-left", L, "green", 2, [(0.0, V, -0.24, 0.0175, 0.034, 5), (0.8, V, -0.243, 0.018, 0.0355, 5), (1.5, V, -0.24, 0.0175, 0.034, 5)])
    loft(p, "stile-free-left", L, "green", 2, [(0.0, V, 0.226, 0.017, 0.02, 5), (0.045, V, 0.24, 0.018, 0.035, 5), (0.6, V, 0.243, 0.018, 0.0355, 5), (1.5, V, 0.24, 0.0175, 0.034, 5)])
    loft(p, "rail-bottom-left", L, "green", 2.1, [(0.005, V, 0.0, 0.0165, 0.206, 7), (0.107, V, 0.003, 0.0165, 0.207, 7)])
    loft(p, "rail-mid-left", L, "green", 2.1, [(0.728, V, 0.003, 0.0165, 0.207, 7), (0.802, V, 0.0, 0.0165, 0.206, 7)])
    loft(p, "rail-top-left", L, "green", 2.1, [(1.423, V, 0.0, 0.0165, 0.206, 7), (1.495, V, -0.003, 0.0165, 0.207, 7)])
    loft(p, "panel-left-1", S, "panel", 2.2, [(0.113, V, 0.0, 0.008, 0.204, 7), (0.722, V, 0.003, 0.008, 0.205, 7)], line=False)
    loft(p, "panel-left-2", S, "panel", 2.2, [(0.808, V, 0.003, 0.008, 0.205, 7), (1.417, V, 0.0, 0.008, 0.204, 7)], line=False)
    for k, (u, a, b) in enumerate(((0.19, -0.198, 0.19), (0.335, -0.2, 0.2), (0.478, -0.19, 0.196), (0.625, -0.2, 0.184), (0.882, -0.2, 0.198), (1.152, -0.194, 0.2), (1.305, -0.2, 0.19))):
        bar(p, f"slat-left-{k}", S, "green2", 2.3, [(u, V, a, 0.016, 0.013), (u + 0.005, V, 0.1 * b, 0.023, 0.0145), (u - 0.002, V, b, 0.015, 0.013)], line=False)
    bar(p, "slat-bare-left", S, "bare", 2.4, [(1.008, V, -0.2, 0.019, 0.014, 4), (1.012, V, 0.02, 0.021, 0.015, 4), (1.008, V, 0.2, 0.019, 0.014, 4)])
    loft(p, "shade-stile-left", L, "green2", 2.5, [(0.55, 0.003, -0.256, 0.005, 0.016), (0.95, 0.003, -0.253, 0.005, 0.019), (1.4, 0.003, -0.256, 0.005, 0.015)], line=False)
    for k, u in enumerate((0.055, 1.46)):
        bar(p, f"strap-left-{k}", H, "rust", 2.7, [(u, 0.008, -0.012, 0.022, 0.005, 3), (u + 0.003, 0.008, 0.15, 0.019, 0.005, 3), (u, 0.008, 0.325, 0.015, 0.004, 3)], line=False)

    L, S, H = "leaf-right", "louvres-right", "hinge-right"
    under(p, "under-right-a", L, [(0.0, V, 0.0, 0.016, 0.272, 7), (0.468, V, 0.0, 0.016, 0.273, 7)])
    under(p, "under-right-b", L, [(0.517, V, 0.0, 0.016, 0.273, 7), (1.5, V, 0.0, 0.016, 0.272, 7)])
    loft(p, "stile-hinge-right", L, "green", 4, [(0.0, V, 0.24, 0.0175, 0.034, 5), (0.65, V, 0.243, 0.018, 0.0355, 5), (1.5, V, 0.24, 0.0175, 0.034, 5)])
    loft(p, "stile-free-right", L, "green", 4, [(0.0, V, -0.24, 0.0175, 0.034, 5), (0.9, V, -0.243, 0.018, 0.0355, 5), (1.5, V, -0.24, 0.0175, 0.034, 5)])
    loft(p, "rail-bottom-right", L, "green", 4.1, [(0.005, V, 0.003, 0.0165, 0.207, 7), (0.107, V, 0.0, 0.0165, 0.206, 7)])
    loft(p, "rail-mid-right", L, "green", 4.1, [(0.728, V, 0.0, 0.0165, 0.206, 7), (0.802, V, -0.003, 0.0165, 0.207, 7)])
    loft(p, "rail-top-right", L, "green", 4.1, [(1.423, V, -0.003, 0.0165, 0.207, 7), (1.495, V, 0.0, 0.0165, 0.206, 7)])
    loft(p, "panel-right-1a", S, "panel", 4.2, [(0.113, V, 0.0, 0.008, 0.204, 7), (0.468, V, 0.003, 0.008, 0.205, 7)], line=False)
    loft(p, "panel-right-1b", S, "panel", 4.2, [(0.517, V, 0.003, 0.008, 0.205, 7), (0.722, V, 0.0, 0.008, 0.204, 7)], line=False)
    loft(p, "panel-right-2", S, "panel", 4.2, [(0.808, V, 0.0, 0.008, 0.204, 7), (1.417, V, 0.003, 0.008, 0.205, 7)], line=False)
    for k, (u, a, b) in enumerate(((0.182, -0.2, 0.196), (0.325, -0.196, 0.2), (0.592, -0.2, 0.19), (0.684, -0.19, 0.2), (0.878, -0.2, 0.2), (1.022, -0.197, 0.186), (1.172, -0.2, 0.198), (1.322, -0.192, 0.2))):
        bar(p, f"slat-right-{k}", S, "green2", 4.3, [(u, V, a, 0.016, 0.013), (u - 0.005, V, 0.15 * a, 0.023, 0.0145), (u + 0.002, V, b, 0.015, 0.013)], line=False)
    bar(p, "gap-edge", S, "pencil", 4.5, [(0.469, -0.004, -0.2, 0.005, 0.003), (0.466, -0.004, 0.0, 0.005, 0.003), (0.469, -0.004, 0.19, 0.005, 0.003)], role="detail")
    loft(p, "shade-stile-right", L, "green2", 4.5, [(0.85, 0.003, -0.257, 0.005, 0.015), (1.2, 0.003, -0.253, 0.005, 0.02), (1.46, 0.003, -0.255, 0.005, 0.016)], line=False)
    bar(p, "shade-top-right", L, "green2", 4.5, [(1.472, 0.003, -0.2, 0.016, 0.005), (1.468, 0.003, -0.08, 0.02, 0.005), (1.474, 0.003, 0.05, 0.015, 0.005)], line=False)
    bar(p, "cool-right", S, "cool", 4.35, [(0.13, -0.004, -0.2, 0.015, 0.003), (0.134, -0.004, -0.06, 0.018, 0.003), (0.13, -0.004, 0.08, 0.015, 0.003)], line=False)
    loft(p, "flake-right", L, "flake", 4.6, [(0.02, 0.004, -0.16, 0.003, 0.016), (0.058, 0.004, -0.15, 0.003, 0.026), (0.096, 0.004, -0.13, 0.003, 0.016)], line=False)
    loft(p, "grain-right", L, "pencil", 4.8, [(0.25, 0.004, 0.25, 0.003, 0.005), (0.6, 0.004, 0.245, 0.003, 0.005), (0.95, 0.004, 0.251, 0.003, 0.005)], role="detail", cap=(0.001, 0.001))
    for k, u in enumerate((0.055, 1.46)):
        bar(p, f"strap-right-{k}", H, "rust", 4.7, [(u, 0.008, -0.325, 0.015, 0.004, 3), (u - 0.003, 0.008, -0.15, 0.019, 0.005, 3), (u, 0.008, 0.012, 0.022, 0.005, 3)], line=False)


def s200(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-0.12, 0.0), (0.7, 0.02), (1.62, 0.0), (1.72, -0.06), (0.8, -0.1), (-0.06, -0.06)])
    s.ground(F_, "ground", ROOT, [(-0.46, 0.0), (0.0, 0.02), (0.44, 0.0), (0.52, -0.06), (0.05, -0.1), (-0.42, -0.06)])
    s.ground(P_, "ground", ROOT, [(0.7, -0.37), (1.52, -0.365), (1.53, 0.12), (1.7, -0.05), (1.68, -0.44), (1.2, -0.52)])
    beam(p, "bearer-front", "stack", "ochre", 1, [(0.28, 0.03, -0.346, 0.03, 0.029, 4), (0.286, 0.031, 0.04, 0.031, 0.03, 4), (0.28, 0.03, 0.346, 0.03, 0.029, 4)])
    beam(p, "bearer-rear", "stack", "ochre2", 1, [(1.22, 0.03, -0.346, 0.03, 0.029, 4), (1.214, 0.031, -0.05, 0.031, 0.03, 4), (1.22, 0.03, 0.346, 0.03, 0.029, 4)], line=False)
    beam(p, "spacer-front", "spacers", "ochre2", 3, [(0.28, 0.108, -0.296, 0.03, 0.012, 3), (0.28, 0.108, 0.296, 0.03, 0.012, 3)], line=False)
    beam(p, "spacer-rear", "spacers", "ochre2", 3, [(1.22, 0.108, -0.296, 0.03, 0.012, 3), (1.22, 0.108, 0.296, 0.03, 0.012, 3)], line=False)
    p.dab("dog-left", "dog-left", "rust", 3.1, (0.55, 0.104, -0.24), (0.075, 0.008, 0.03))
    p.dab("dog-right", "dog-right", "rust", 3.1, (0.95, 0.104, -0.24), (0.075, 0.008, 0.03))
    pool(p, {"dog-left", "dog-right"})
    L, S = "leaf-left", "louvres-left"
    under(p, "under-strap-left-1", L, [(0.002, V, 0.0, 0.016, 0.268, 6), (0.114, V, 0.0, 0.016, 0.268, 6)], 1.9, (F_,))
    under(p, "under-strap-left-2", L, [(1.412, V, 0.0, 0.016, 0.268, 6), (1.498, V, 0.0, 0.016, 0.268, 6)], 1.9, (F_,))
    loft(p, "stile-hinge-left", L, "green", 2, [(0.0, V, -0.238, 0.0175, 0.034, 5), (0.7, V, -0.241, 0.018, 0.036, 5), (1.5, V, -0.238, 0.0175, 0.034, 5)])
    loft(p, "stile-free-left", L, "green", 2, [(0.0, V, 0.238, 0.0175, 0.034, 5), (0.9, V, 0.241, 0.018, 0.036, 5), (1.5, V, 0.238, 0.0175, 0.034, 5)])
    loft(p, "rail-bottom-left", L, "green", 2.1, [(0.004, V, 0.0, 0.0165, 0.205, 6), (0.112, V, 0.003, 0.0165, 0.206, 6)])
    loft(p, "rail-mid-left", L, "green", 2.1, [(0.722, V, 0.003, 0.0165, 0.206, 6), (0.808, V, 0.0, 0.0165, 0.205, 6)])
    loft(p, "rail-top-left", L, "green", 2.1, [(1.414, V, 0.0, 0.0165, 0.205, 6), (1.496, V, -0.003, 0.0165, 0.206, 6)])
    loft(p, "panel-left-1", S, "panel", 2.2, [(0.118, V, 0.0, 0.007, 0.203, 6), (0.716, V, 0.0, 0.007, 0.203, 6)], line=False)
    loft(p, "panel-left-2", S, "panel", 2.2, [(0.814, V, 0.0, 0.007, 0.203, 6), (1.408, V, 0.0, 0.007, 0.203, 6)], line=False)
    for k, (u, a, b, bow) in enumerate(((0.212, -0.196, 0.19, 0.007), (0.416, -0.19, 0.197, -0.006), (0.624, -0.197, 0.192, 0.005), (0.906, -0.193, 0.196, -0.006), (1.112, -0.197, 0.191, 0.006), (1.314, -0.191, 0.197, -0.005))):
        bar(p, f"slats-left-{k}", S, "green2", 2.3, [(u, V, a, 0.049, 0.009), (u + bow, V, 0.0, 0.055, 0.01), (u, V, b, 0.048, 0.009)], line=False)
    bar(p, "slat-bare-left", S, "bare", 2.4, [(1.01, V, -0.198, 0.045, 0.009, 4), (1.01, V, 0.0, 0.043, 0.01, 4), (1.01, V, 0.198, 0.045, 0.009, 4)], line=False)
    L, S = "leaf-right", "louvres-right"
    under(p, "under-right", L, [(0.0, V, 0.0, 0.016, 0.271, 6), (0.7, V, 0.003, 0.016, 0.274, 6), (1.5, V, 0.0, 0.016, 0.271, 6)])
    under(p, "under-strap-right-1", L, [(0.002, V, 0.0, 0.016, 0.268, 6), (0.114, V, 0.0, 0.016, 0.268, 6)], 3.9, (F_,))
    under(p, "under-strap-right-2", L, [(1.412, V, 0.0, 0.016, 0.268, 6), (1.498, V, 0.0, 0.016, 0.268, 6)], 3.9, (F_,))
    loft(p, "stile-hinge-right", L, "green", 4, [(0.0, V, 0.238, 0.0175, 0.034, 5), (0.8, V, 0.241, 0.018, 0.036, 5), (1.5, V, 0.238, 0.0175, 0.034, 5)])
    loft(p, "stile-free-right", L, "green", 4, [(0.0, V, -0.238, 0.0175, 0.034, 5), (0.6, V, -0.241, 0.018, 0.036, 5), (1.5, V, -0.238, 0.0175, 0.034, 5)])
    loft(p, "rail-bottom-right", L, "green", 4.1, [(0.004, V, 0.003, 0.0165, 0.206, 6), (0.112, V, 0.0, 0.0165, 0.205, 6)])
    loft(p, "rail-mid-right", L, "green", 4.1, [(0.722, V, 0.0, 0.0165, 0.205, 6), (0.808, V, -0.003, 0.0165, 0.206, 6)])
    loft(p, "rail-top-right", L, "green", 4.1, [(1.414, V, -0.003, 0.0165, 0.206, 6), (1.496, V, 0.0, 0.0165, 0.205, 6)])
    loft(p, "panel-right-1", S, "panel", 4.2, [(0.118, V, 0.0, 0.007, 0.203, 6), (0.716, V, 0.0, 0.007, 0.203, 6)], line=False)
    loft(p, "panel-right-2", S, "panel", 4.2, [(0.814, V, 0.0, 0.007, 0.203, 6), (1.408, V, 0.0, 0.007, 0.203, 6)], line=False)
    for k, (u, a, b, bow) in enumerate(((0.208, -0.191, 0.197, -0.005), (0.418, -0.197, 0.192, 0.007), (0.621, -0.192, 0.196, -0.006), (0.904, -0.196, 0.19, 0.005), (1.108, -0.19, 0.197, -0.006), (1.318, -0.196, 0.193, 0.005))):
        bar(p, f"slats-right-{k}", S, "green2", 4.3, [(u, V, a, 0.048, 0.009), (u + bow, V, 0.0, 0.055, 0.01), (u, V, b, 0.049, 0.009)], line=False)
    for k, u in enumerate((0.058, 1.455)):
        bar(p, f"strap-left-{k}", "hinge-left", "rust", 2.7, [(u, 0.007, -0.012, 0.03, 0.005, 3), (u + 0.004, 0.007, 0.16, 0.031, 0.005, 3), (u, 0.007, 0.32, 0.028, 0.004, 3)], line=False)
        bar(p, f"strap-right-{k}", "hinge-right", "rust", 4.7, [(u, 0.007, -0.32, 0.028, 0.004, 3), (u - 0.004, 0.007, -0.16, 0.031, 0.005, 3), (u, 0.007, 0.012, 0.03, 0.005, 3)], line=False)


def s500(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-0.15, 0.0), (0.75, 0.03), (1.65, 0.0), (1.75, -0.13), (0.7, -0.2), (-0.1, -0.12)])
    s.ground(F_, "ground", ROOT, [(-0.5, 0.0), (0.0, 0.03), (0.48, 0.0), (0.56, -0.13), (0.0, -0.2), (-0.45, -0.12)])
    s.ground(P_, "ground", ROOT, [(0.9, -0.38), (1.53, -0.37), (1.55, 0.05), (1.78, -0.15), (1.7, -0.52)])
    beam(p, "bearer-front", "stack", "ochre2", 1, [(0.28, 0.03, -0.345, 0.07, 0.03, 3), (0.29, 0.031, 0.0, 0.075, 0.03, 3), (0.28, 0.03, 0.345, 0.07, 0.03, 3)], line=False)
    beam(p, "bearer-rear", "stack", "ochre2", 1, [(1.22, 0.03, -0.345, 0.07, 0.03, 3), (1.21, 0.031, 0.0, 0.075, 0.03, 3), (1.22, 0.03, 0.345, 0.07, 0.03, 3)], line=False)
    loft(p, "leaf-left", "leaf-left", "green2", 2, [(0.0, -0.007, 0.0, 0.024, 0.27, 5), (0.8, -0.007, -0.004, 0.024, 0.275, 5), (1.5, -0.007, 0.0, 0.024, 0.27, 5)], line=False)
    under(p, "under-right", "leaf-right", [(0.0, V, 0.0, 0.02, 0.27, 5), (0.75, V, 0.004, 0.02, 0.274, 5), (1.5, V, 0.0, 0.02, 0.27, 5)])
    loft(p, "leaf-right", "leaf-right", "green", 4, [(0.0, -0.016, 0.0, 0.021, 0.27, 5), (0.75, -0.016, 0.004, 0.021, 0.275, 5), (1.5, -0.016, 0.0, 0.021, 0.27, 5)])
    loft(p, "drop-right", "leaf-right", "green2", 4.5, [(0.86, 0.004, -0.205, 0.006, 0.03), (1.02, 0.004, -0.19, 0.007, 0.055), (1.26, 0.004, -0.17, 0.007, 0.085), (1.41, 0.004, -0.165, 0.006, 0.06)], line=False, cap=(0.03, 0.04))


SHEETS = [
    (50, s50,
     [("Two louvred leaves lying on each other: every frame member one pale sap-green wash in pencil, the louvre fields a paler wash without a line with six loose strokes of full green per field for the shadows between the slats.",
       "Zwei Jalousieläden aufeinander: jedes Rahmenholz eine helle saftgrüne Lavierung in Bleistift, die Lamellenfelder heller und ohne Linie,\nmit sechs lockeren Strichen in vollem Grün je Feld für die Schatten zwischen den Lamellen."),
      ("Leaves 550 x 1500 x 36 mm, stiles 70 mm, bottom rail 110 mm against 80 mm; the 20 slats per field are typified to six strokes 28 mm wide; strap hinges painted 40 mm tapering to 12 mm.",
       "Läden 550 x 1500 x 36 mm, Längsfriese 70 mm, unteres Querfries 110 gegen 80 mm; die 20 Lamellen je Feld sind zu sechs Strichen von 28 mm typisiert;\nLangbänder 40 mm breit, auf 12 mm verjüngt."),
      ("Slats are strokes, not boards; three bolt heads per strap are one sepia pit; the pair mark is three pencil strokes; flaked paint is three paper patches on the upper and two on the lower leaf.",
       "Lamellen sind Striche, keine Brettchen; drei Schraubenköpfe je Band sind ein Sepiapunkt; das Paarzeichen sind drei Bleistiftstriche;\ndie abgeblätterte Farbe sind drei Papierflecken am oberen und zwei am unteren Laden."),
      ("Slat housings, pivot holes of the dogs, pintle pins, individual tenon pegs.", "Lamellennuten, Drehlöcher der Ladenhalter, Klobenstifte, einzelne Zapfennägel.")],
     [("Frame members as soft lofts, the louvre field a thinner recessed skin with the shadow strokes as bodies of their own in full green, standing 6 mm out of both faces; the missing slat is a through gap in the field of the upper leaf.",
       "Rahmenhölzer als weiche Lofts, das Lamellenfeld eine dünnere, zurückliegende Haut mit den Schattenstrichen als eigenen Körpern in vollem Grün, 6 mm über beide Seiten vorstehend;\ndie fehlende Lamelle ist eine durchgehende Lücke im Feld des oberen Ladens."),
      ("Second-touch lenses stand 2 mm proud of the outer face along the lower right stile and rails; straps 8 mm thick on the hinge bones.",
       "Die Linsen der zweiten Lavierung stehen 2 mm über die Außenseite vor, am Längsfries und an den Querfriesen unten rechts;\nBänder 8 mm stark auf den Bandknochen."),
      ("The broken horn is a narrowed first section of the meeting stile of the lower leaf; the dogs are S-shaped brush lines 16 mm thick.",
       "Das abgebrochene Horn ist ein verjüngter erster Schnitt des Schlagfrieses am unteren Laden;\ndie Ladenhalter sind S-förmige Pinsellinien von 16 mm."),
      ("Ground wash and paper underlays (paint on the paper only).", "Bodenlavierung und Papierunterlagen (nur Farbe auf dem Papier).")]),
    (100, s100,
     [("The frame stays in members with pencil, the fields carry four wide strokes each; the straps become sienna brush lines without pencil.",
       "Der Rahmen bleibt in Hölzern mit Bleistift, die Felder tragen je vier breite Striche;\ndie Bänder werden Pinsellinien in Siena ohne Bleistift."),
      ("Slat strokes 40 mm wide (0.4 mm on paper), straps 40 to 30 mm, dogs 24 mm.", "Lamellenstriche 40 mm breit (0,4 mm auf dem Papier), Bänder 40 bis 30 mm, Ladenhalter 24 mm."),
      ("Eyes merge into the straps, one flake of paint on the bottom rail, one shade per leaf and one cool strip in the deepest corner; the missing slat keeps its gap, the replaced one its ochre stroke.",
       "Die Augen gehen in den Bändern auf, ein Farbabplatzer am unteren Querfries, ein Schatten je Laden und ein kühler Streifen in der tiefsten Ecke;\ndie fehlende Lamelle behält ihre Lücke, die ersetzte ihren Ockerstrich."),
      ("Storm hooks, bolt heads, pair mark, tenon marks, rust blooms.", "Sturmhaken, Schraubenköpfe, Paarzeichen, Zapfenzeichen, Rostblüten.")],
     [("Frame lofts with fewer sections, fields with four stroke bodies each, the gap of the missing slat kept open.",
       "Rahmenlofts mit weniger Schnitten, Felder mit je vier Strichkörpern, die Lücke der fehlenden Lamelle bleibt offen."),
      ("Stroke bodies 46 mm wide, standing 6 mm out of both faces of the field; shade lenses 3 mm proud.", "Strichkörper 46 mm breit, 6 mm über beide Seiten des Feldes vorstehend; Schattenlinsen 3 mm vorstehend."),
      ("Dogs are straight tapered lines; the horn is one narrowed section.", "Die Ladenhalter sind gerade, verjüngte Linien; das Horn ist ein verjüngter Schnitt."),
      ("Hooks, eyes, bolts, ground wash.", "Haken, Augen, Schrauben, Bodenlavierung.")]),
    (200, s200,
     [("Each leaf keeps its frame in pencil, two stiles and three rails round two louvre fields; a field is a paler wash without a line under three broad dark green strokes, the same rhythm on both leaves; the straps are four sienna lines.",
       "Jeder Laden behält seinen Rahmen in Bleistift, zwei Längsfriese und drei Querfriese um zwei Lamellenfelder; ein Feld ist eine hellere Lavierung ohne Linie\nunter drei breiten dunkelgrünen Strichen, im gleichen Takt auf beiden Läden; die Bänder sind vier Linien in Siena."),
      ("Strokes 96 to 110 mm wide at a pitch of about 205 mm, stiles 70 mm, straps and spacers painted 60 mm wide (0.3 mm on paper).",
       "Striche 96 bis 110 mm breit im Abstand von rund 205 mm, Längsfriese 70 mm, Bänder und Stapelleisten 60 mm breit gemalt (0,3 mm auf dem Papier)."),
      ("Twenty slats per field become three shadows with broad pale slats between them; the replaced slat is the one ochre slat of the lower leaf.",
       "Zwanzig Lamellen je Feld werden drei Schatten mit breiten hellen Lamellen dazwischen; die ersetzte Lamelle ist die eine ockerfarbene des unteren Ladens."),
      ("Missing slat, broken horn, flaked paint, eyes, hooks, shade on the stiles, pencil details.", "Fehlende Lamelle, abgebrochenes Horn, Farbabplatzer, Augen, Haken, Schatten auf den Friesen, Bleistiftdetails.")],
     [("Stiles and rails as soft lofts round two thin fields that lie 11 mm back from both faces, with the slat shadows as bodies of their own in full green.",
       "Längs- und Querfriese als weiche Lofts um zwei dünne Felder, die beidseitig 11 mm zurückliegen, mit den Lamellenschatten als eigenen Körpern in vollem Grün."),
      ("Shadow strokes stand 3 mm out of the field and stay 8 mm behind the frame on both faces; dogs are flat dabs 150 x 60 mm.",
       "Die Schattenstriche stehen 3 mm aus dem Feld vor und bleiben beidseitig 8 mm hinter dem Rahmen; Ladenhalter sind flache Tupfer von 150 x 60 mm."),
      ("The fields are closed skins, not pierced between the slats.", "Die Felder sind geschlossene Häute, zwischen den Lamellen nicht durchbrochen."),
      ("Gap of the missing slat, horn, ground wash.", "Lücke der fehlenden Lamelle, Horn, Bodenlavierung.")]),
    (500, s500,
     [("A pale green blot in pencil for the upper leaf with one green drop in its lower right third, the lower leaf and the bearers below as washes without a line.",
       "Ein heller grüner Fleck in Bleistift für den oberen Laden mit einem grünen Tropfen im unteren rechten Drittel,\nder untere Laden und die Lagerhölzer darunter als Lavierungen ohne Linie."),
      ("Leaves 42 to 48 mm thick, bearers painted 150 mm wide (0.3 mm on paper).", "Läden 42 bis 48 mm stark, Lagerhölzer 150 mm breit gemalt (0,3 mm auf dem Papier)."),
      ("Each leaf is one mass.", "Jeder Laden ist eine Masse."),
      ("Louvre fields, straps, dogs, spacers, every trace of use.", "Lamellenfelder, Bänder, Ladenhalter, Stapelleisten, alle Gebrauchsspuren.")],
     [("Two slabs, the lower one in full green, with the drop as a lens of its own on the upper leaf, on two ochre bearers.",
       "Zwei Platten, die untere in vollem Grün, mit dem Tropfen als eigener Linse auf dem oberen Laden, auf zwei ockerfarbenen Lagerhölzern."),
      ("The drop stands 6 mm above the face.", "Der Tropfen steht 6 mm über der Fläche."),
      ("No fields, no fittings.", "Keine Felder, keine Beschläge."),
      ("Ground wash.", "Bodenlavierung.")]),
]
for scale, artist, drawn, modelled in SHEETS:
    page = Garden(PATH, scale, INK)
    artist(page)
    print(scale, page.s.ruler[str(scale)])
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
