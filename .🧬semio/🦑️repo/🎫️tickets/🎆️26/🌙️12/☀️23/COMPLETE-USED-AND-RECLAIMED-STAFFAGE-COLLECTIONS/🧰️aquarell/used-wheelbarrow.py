"""🛒 Aquarell sheet of the used wheelbarrow: a swelling zinc tray over one freehand tyre, tubes as single green brush lines, taped grips in alizarin."""
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, text, ring, lathe, stroke
from garden import Garden
from ra33_joinery import pool

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🪑️objects/used-wheelbarrow", "axle"
TRAY, FRAME, RUBBER, RIM, GRIP = "steel-tray-weathered", "steel-frame-painted", "tyre-rubber", "steel-rim-painted", "grip-pvc-taped"
INK = {"zinc": (TRAY, "ultramarine-pale", .85), "zinc2": (TRAY, "neutral-tint", .62), "film": (TRAY, "neutral-tint", .84), "inside": (TRAY, "neutral-tint-pale", .8), "deep": (TRAY, "neutral-tint", .5),
       "rust": (TRAY, "burnt-sienna", .65), "pit": (TRAY, "sepia", .5), "white": (TRAY, "paper", .95),
       "green": (FRAME, "sap-green", .68), "grip": (GRIP, "alizarin-pale", .85), "tape": (GRIP, "alizarin", .62)}
NOTES = text("Used wheelbarrow painted wet: pale ultramarine zinc tray with a neutral touch that follows the front wall, sienna rust blooms and the dent, green tubes as single brush lines, alizarin tape on the grips, a freehand tyre with a paper hub.",
             "Gebrauchte Schubkarre, nass gemalt: helle Ultramarin-Mulde mit neutralem Tupfer entlang der Vorderwand, Rostblüten in Siena und die Delle,"
             " grüne Rohre als einzelne Pinselstriche, Alizarin-Band an den Griffen, freihändiger Reifen mit Papiernabe.")


def hide(p, view, ids):
    p.s.views[view] = [shape for shape in p.s.views[view] if shape["id"] not in ids]


def drop(p, ids):
    """🧹 Takes the named bodies out of the model; their washes stay in the drawing."""
    p.solids[:] = [solid for solid in p.solids if solid["id"] not in ids]


def shell(p, id, ink, outer, inner, count, role="body"):
    """🥣 The open tray as one closed skin: up the outer rings (x, y, z, half x, half z, exponent) from the bottom to the rim, over the rim and down the inner rings to the floor, `count` points round each ring."""
    material, swatch, tone = INK[ink]

    def loop(x, y, z, half_x, half_z, exponent):
        turns = [(math.cos(2 * math.pi * k / count), math.sin(2 * math.pi * k / count)) for k in range(count)]
        return [p.local("tray", (x + half_x * math.copysign(abs(c) ** (2 / exponent), c), y, z + half_z * math.copysign(abs(s) ** (2 / exponent), s))) for c, s in turns]

    loops = [loop(*ring_) for ring_ in outer] + [loop(*ring_) for ring_ in reversed(inner)]
    vertices = [p.local("tray", outer[0][:3]), *(point for loop_ in loops for point in loop_), p.local("tray", inner[0][:3])]
    last = len(vertices) - 1
    triangles = []
    for k in range(count):
        n = (k + 1) % count
        triangles.append([0, 1 + k, 1 + n])
        for row in range(len(loops) - 1):
            a, b = 1 + row * count, 1 + (row + 1) * count
            triangles += [[a + k, b + k, b + n], [a + k, b + n, a + n]]
        triangles.append([last, last - count + n, last - count + k])
    volume = sum(sum(vertices[i][0] * (vertices[j][1] * vertices[m][2] - vertices[j][2] * vertices[m][1]) for i, j, m in ((a, b, c), (b, c, a), (c, a, b))) for a, b, c in triangles)
    if volume < 0: triangles = [[a, c, b] for a, b, c in triangles]
    p.add({"id": id, "kind": "polyhedron", "bone": "tray", "material": material, "role": role, "tone": tone, "swatch": swatch, "vertices": [[round(c, 5) for c in point] for point in vertices], "triangles": triangles})


def leaf(p, id, ink, rows, proud, count):
    """🍃 A second touch as a curved shell on the tray wall: per row the ring of the wall (x, y, z, half x, half z, exponent) and the arc of it in degrees (0 ahead, 90 left) that the touch covers, standing `proud` of the wall; a row that states its own height after the arc stands that proud instead (0 at the rim, so that the touch runs out on the lip the barrow is stored on)."""
    material, swatch, tone = INK[ink]
    loops = []
    for (x, y, z, half_x, half_z, exponent), start, end, *own in rows:
        turns = [math.radians(start + (end - start) * k / (count - 1)) for k in range(count)]
        arc = lambda grow: [p.local("tray", (x + (half_x + grow) * math.cos(a) ** (2 / exponent), y, z + (half_z + grow) * math.sin(a) ** (2 / exponent))) for a in turns]
        loops.append(arc(own[0] if own else proud) + arc(-0.002)[::-1])
    size = 2 * count
    vertices = [point for loop_ in loops for point in loop_]
    triangles = []
    for row in range(len(loops) - 1):
        a, b = row * size, (row + 1) * size
        for k in range(size):
            n = (k + 1) % size
            triangles += [[a + k, b + k, b + n], [a + k, b + n, a + n]]
    top = (len(loops) - 1) * size
    for k in range(count - 1):
        triangles += [[k, k + 1, size - 2 - k], [k, size - 2 - k, size - 1 - k], [top + k, top + size - 2 - k, top + k + 1], [top + k, top + size - 1 - k, top + size - 2 - k]]
    volume = sum(sum(vertices[i][0] * (vertices[j][1] * vertices[m][2] - vertices[j][2] * vertices[m][1]) for i, j, m in ((a, b, c), (b, c, a), (c, a, b))) for a, b, c in triangles)
    if volume < 0: triangles = [[a, c, b] for a, b, c in triangles]
    p.add({"id": id, "kind": "polyhedron", "bone": "tray", "material": material, "role": "texture", "tone": tone, "swatch": swatch, "vertices": [[round(c, 5) for c in point] for point in vertices], "triangles": triangles})


def s50(p):
    s = p.s
    p.branch("handle-r", "chassis", "green", 1.0, (-0.6, 0.571, -0.29, .016), (-0.47, 0.553, -0.291, .016), (-0.33, 0.53, -0.29, .016), (0.06, 0.398, -0.186, .016), (0.45, 0.26, -0.085, .016), (0.685, 0.258, -0.085, .016), (0.718, 0.26, -0.052, .016))
    p.branch("leg-r", "chassis", "green", 1.1, (-0.19, 0.453, -0.245, .013), (-0.166, 0.24, -0.246, .013), (-0.137, 0.016, -0.245, .013), (-0.07, 0.013, -0.231, .013), (-0.004, 0.015, -0.215, .013), (0.042, 0.18, -0.196, .013), (0.09, 0.356, -0.175, .013))
    p.branch("strut-r", "chassis", "green", 1.2, (0.51, 0.26, -0.085, .013), (0.543, 0.412, -0.105, .013), (0.587, 0.568, -0.12, .013))
    p.branch("grip-r", "chassis", "grip", 1.3, (-0.712, 0.58, -0.29, .019), (-0.655, 0.574, -0.29, .019), (-0.596, 0.566, -0.29, .019))
    p.dab("tape-r", "chassis", "tape", 1.4, (-0.668, 0.577, -0.29), (0.02, 0.024, 0.024))
    p.branch("axle", "axle", "green", 2.0, (0.45, 0.2, -0.1, .01), (0.451, 0.199, 0.0, .01), (0.45, 0.2, 0.1, .01))
    p.branch("brace", "chassis", "green", 2.1, (-0.152, 0.15, 0.245, .0075), (-0.136, 0.136, 0.03, .0075), (-0.152, 0.15, -0.245, .0075))
    s.wash(E_, "tyre", "wheel", ring(0.45, 0.2, [.2, .197, .199, .196, .2, .198, .196, .199, .2, .197, .199, .2, .2, .198, .197, .199]), "neutral-tint-pale", .82, 3.0,
           holes=[ring(0.45, 0.2, [.1, .096, .102, .098, .1, .103, .097, .101, .099, .102])])
    s.glaze(E_, "tyre-shade", "axle", [(0.619, 0.279), (0.636, 0.2), (0.619, 0.121), (0.57, 0.058), (0.498, 0.02), (0.418, 0.017), (0.357, 0.039), (0.406, 0.091), (0.47, 0.084), (0.526, 0.11), (0.561, 0.16), (0.566, 0.22), (0.585, 0.262)], "neutral-tint", .6, 3.2)
    s.glaze(E_, "tyre-core", "axle", [(0.47, 0.022), (0.54, 0.047), (0.586, 0.092), (0.552, 0.078), (0.5, 0.047)], "sepia", .5, 3.3)
    s.pencil(E_, "hub-nut", "wheel", ring(0.45, 0.2, [.03, .027, .031, .028, .03, .029]), 3.4, closed=True)
    s.pencil(E_, "rim-edge", "wheel", [(0.36, 0.245), (0.41, 0.292), (0.48, 0.296), (0.535, 0.255)], 3.4)
    s.pencil(E_, "valve", "wheel", [(0.45, 0.3), (0.453, 0.248)], 3.4)
    s.wash(F_, "tyre", "wheel", [(-0.045, 0.004), (0.04, 0.0), (0.054, 0.06), (0.057, 0.2), (0.053, 0.34), (0.035, 0.398), (-0.03, 0.4), (-0.052, 0.345), (-0.057, 0.2), (-0.053, 0.07)], "neutral-tint-pale", .82, 3.5)
    s.glaze(F_, "tyre-shade", "axle", [(0.014, 0.02), (0.04, 0.013), (0.049, 0.07), (0.05, 0.2), (0.041, 0.3), (0.024, 0.24), (0.019, 0.1)], "neutral-tint", .6, 3.6)
    s.wash(P_, "tyre", "wheel", [(0.252, -0.03), (0.3, -0.052), (0.45, -0.057), (0.6, -0.053), (0.648, -0.03), (0.65, 0.028), (0.604, 0.052), (0.45, 0.057), (0.3, 0.054), (0.25, 0.03)], "neutral-tint-pale", .82, 3.0)
    p.add(lathe("tyre", "wheel", RUBBER, "neutral-tint-pale", [[-0.042, 0.104], [-0.05, 0.13], [-0.049, 0.17], [-0.03, 0.196], [0, 0.2], [0.03, 0.196], [0.049, 0.17], [0.05, 0.13], [0.042, 0.104], [-0.042, 0.104]], [0, 0, 1], [0, 0, 0], tone=.82),
          lathe("tyre-wall", "wheel", RUBBER, "neutral-tint", [[-0.056, 0.126], [-0.057, 0.166], [0.057, 0.166], [0.056, 0.126], [-0.056, 0.126]], [0, 0, 1], [0, 0, 0], role="texture", tone=.6),
          lathe("hub", "wheel", RIM, "paper", [[-0.059, 0.0], [-0.06, 0.06], [-0.052, 0.098], [0.052, 0.098], [0.06, 0.06], [0.059, 0.0]], [0, 0, 1], [0, 0, 0], tone=.95))
    p.branch("handle-l", "chassis", "green", 4.0, (-0.6, 0.553, 0.298, .016), (-0.47, 0.546, 0.296, .016), (-0.33, 0.531, 0.29, .016), (0.06, 0.392, 0.19, .016), (0.45, 0.26, 0.085, .016), (0.685, 0.262, 0.086, .016), (0.718, 0.26, 0.052, .016))
    p.branch("bow", "chassis", "green", 4.1, (0.716, 0.26, 0.052, .016), (0.718, 0.259, 0.0, .016), (0.716, 0.26, -0.052, .016))
    p.branch("leg-l", "chassis", "green", 4.2, (-0.19, 0.453, 0.245, .013), (-0.168, 0.24, 0.247, .013), (-0.135, 0.016, 0.245, .013), (-0.07, 0.014, 0.23, .013), (-0.005, 0.015, 0.215, .013), (0.04, 0.18, 0.197, .013), (0.09, 0.356, 0.175, .013))
    p.branch("strut-l", "chassis", "green", 4.3, (0.51, 0.26, 0.085, .013), (0.545, 0.41, 0.104, .013), (0.587, 0.568, 0.12, .013))
    p.branch("grip-l", "chassis", "grip", 4.4, (-0.712, 0.562, 0.302, .019), (-0.655, 0.557, 0.3, .019), (-0.596, 0.552, 0.298, .019))
    p.dab("tape-l-0", "chassis", "tape", 4.5, (-0.676, 0.56, 0.301), (0.031, 0.026, 0.026))
    p.dab("tape-l-1", "chassis", "tape", 4.5, (-0.612, 0.554, 0.299), (0.024, 0.025, 0.025))
    s.glaze(P_, "tray-under", "tray", [(-0.19, -0.24), (-0.195, 0.0), (-0.18, 0.25), (-0.09, 0.305), (0.25, 0.31), (0.6, 0.305), (0.69, 0.24), (0.7, 0.0), (0.685, -0.25), (0.58, -0.305), (0.25, -0.31), (-0.1, -0.303)], "paper", .98, 4.8)
    p.cloud("tray", "tray", "zinc", 5.0, (0.245, 0.35, 0.0, 0.055, 0.1, 4), (0.235, 0.37, 0.002, 0.135, 0.16, 4), (0.2175, 0.4, 0.003, 0.2175, 0.2, 4), (0.2125, 0.45, -0.002, 0.2975, 0.245, 4), (0.2275, 0.51, 0.0, 0.3625, 0.283, 4),
            (0.2425, 0.58, 0.002, 0.4225, 0.315, 4.5), (0.2515, 0.64, 0.0, 0.4635, 0.334, 5), (0.2545, 0.67, 0.0, 0.4805, 0.341, 5), (0.255, 0.683, 0.0, 0.467, 0.333, 5))
    p.cloud("tray-shade", "tray", "zinc2", 5.2, (0.385, 0.385, 0.14, 0.015, 0.03), (0.413, 0.41, 0.14, 0.042, 0.075), (0.441, 0.44, 0.135, 0.062, 0.108), (0.478, 0.475, 0.135, 0.075, 0.134), (0.526, 0.515, 0.145, 0.08, 0.148),
            (0.573, 0.555, 0.165, 0.076, 0.147), (0.618, 0.59, 0.195, 0.064, 0.13), (0.657, 0.62, 0.23, 0.043, 0.095), (0.693, 0.642, 0.255, 0.015, 0.035))
    p.dab("rust-run", "tray", "rust", 5.3, (0.16, 0.602, 0.312), (0.1, 0.036, 0.022))
    p.dab("rust-lip", "tray", "rust", 5.3, (0.69, 0.612, -0.09), (0.02, 0.04, 0.075))
    p.dab("white-rust", "tray", "white", 5.3, (-0.06, 0.61, 0.303), (0.07, 0.03, 0.016))
    p.dab("dent", "tray", "pit", 5.4, (-0.02, 0.553, -0.287), (0.05, 0.034, 0.02))
    p.cloud("hollow", "tray", "film", 5.5, (0.13, 0.664, 0.05, 0.3, 0.225, 3), (0.132, 0.676, 0.05, 0.305, 0.23, 3), (0.13, 0.686, 0.05, 0.296, 0.222, 3))
    p.dab("hollow-deep", "tray", "deep", 5.6, (-0.04, 0.684, 0.13), (0.11, 0.008, 0.085))
    p.dab("crust", "tray", "rust", 5.7, (0.3, 0.684, -0.07), (0.1, 0.008, 0.07))
    pool(p, {"handle-r", "leg-r", "strut-r", "tape-r", "axle", "brace", "handle-l", "bow", "leg-l", "strut-l", "tape-l-0", "tape-l-1", "tray-shade", "rust-run", "rust-lip", "white-rust", "dent", "hollow", "hollow-deep", "crust"})
    drop(p, {"tray", "tray-shade", "hollow", "hollow-deep", "crust", "strut-r", "strut-l"})
    p.add(stroke("strut-r", "chassis", FRAME, "sap-green", p.local("chassis", (0.51, 0.26, -0.085)), p.local("chassis", (0.562, 0.48, -0.112)), .013, .013, role="texture", tone=.68),
          stroke("strut-l", "chassis", FRAME, "sap-green", p.local("chassis", (0.51, 0.26, 0.085)), p.local("chassis", (0.563, 0.479, 0.111)), .013, .013, role="texture", tone=.68))
    inside = [(0.2165, 0.412, 0.003, 0.222, 0.198, 4), (0.2125, 0.45, -0.002, 0.2845, 0.232, 4), (0.2275, 0.51, 0.0, 0.3495, 0.27, 4), (0.2425, 0.58, 0.002, 0.4095, 0.302, 4.5), (0.2515, 0.64, 0.0, 0.4505, 0.321, 5), (0.2545, 0.668, 0.0, 0.4665, 0.327, 5)]
    outside = [(0.245, 0.35, 0.0, 0.055, 0.1, 4), (0.235, 0.37, 0.002, 0.135, 0.16, 4), (0.2175, 0.4, 0.003, 0.2175, 0.2, 4), (0.2125, 0.45, -0.002, 0.2975, 0.245, 4), (0.2275, 0.51, 0.0, 0.3625, 0.283, 4),
               (0.2425, 0.58, 0.002, 0.4225, 0.315, 4.5), (0.2515, 0.64, 0.0, 0.4635, 0.334, 5), (0.2545, 0.67, 0.0, 0.4805, 0.341, 5), (0.255, 0.683, 0.0, 0.467, 0.333, 5)]
    shell(p, "tray", "zinc", outside, [*inside, (0.255, 0.683, 0.0, 0.453, 0.319, 5)], 32)
    leaf(p, "tray-shade", "zinc2", [(outside[2], 3, 25), (outside[3], 1, 45), (outside[4], 0.5, 55), (outside[5], 1, 60), (outside[6], 4, 58), (outside[7], 15, 50, 0.0)], 0.012, 10)
    shell(p, "tray-inside", "inside", inside, [(0.2165, 0.417, 0.003, 0.226, 0.1985, 4), (0.2125, 0.45, -0.002, 0.2805, 0.228, 4), (0.2275, 0.51, 0.0, 0.3455, 0.266, 4), (0.2425, 0.58, 0.002, 0.4055, 0.298, 4.5), (0.2515, 0.64, 0.0, 0.4465, 0.317, 5), (0.2545, 0.668, 0.0, 0.4625, 0.323, 5)], 32, role="texture")
    p.add(s.cloud("hollow-deep", "tray", TRAY, "neutral-tint", (0.12, 0.42, 0.08), (0.085, 0.006, 0.07), role="texture", tone=.5),
          s.cloud("crust", "tray", TRAY, "burnt-sienna", (0.3, 0.42, -0.06), (0.075, 0.006, 0.06), role="texture", tone=.65))
    for view in (E_, F_):
        hide(p, view, {"hollow", "hollow-deep", "crust"})
    hide(p, P_, {"tray-shade"})
    s.glaze(E_, "rust-streak", "tray", [(0.3, 0.64), (0.36, 0.642), (0.372, 0.6), (0.35, 0.545), (0.335, 0.59), (0.31, 0.605)], "burnt-sienna", .68, 5.8)
    s.pencil(E_, "rim-bead", "tray", [(-0.2, 0.655), (0.0, 0.648), (0.25, 0.652), (0.5, 0.647), (0.7, 0.655)], 6.0)
    s.pencil(E_, "lip-bend", "tray", [(0.7, 0.68), (0.737, 0.664), (0.728, 0.64)], 6.0)
    s.pencil(E_, "dent-arc", "tray", [(-0.075, 0.6), (-0.035, 0.615), (0.015, 0.585), (0.02, 0.54)], 6.0)
    s.pencil(E_, "dent-crease", "tray", [(-0.03, 0.575), (-0.008, 0.548)], 6.0)
    s.pencil(E_, "floor-crease", "tray", [(-0.07, 0.475), (0.08, 0.42), (0.24, 0.365)], 6.0)
    s.pencil(E_, "tape-tick-0", "chassis", [(-0.69, 0.585), (-0.675, 0.535)], 6.0)
    s.pencil(E_, "tape-tick-1", "chassis", [(-0.622, 0.577), (-0.608, 0.53)], 6.0)
    s.pencil(E_, "foot-wear", "chassis", [(-0.15, 0.004), (-0.07, 0.0), (0.0, 0.005)], 6.0)
    s.pencil(E_, "weld", "chassis", [(-0.205, 0.47), (-0.172, 0.44)], 6.0)
    s.pencil(F_, "rim-bead", "tray", [(-0.33, 0.672), (-0.1, 0.664), (0.15, 0.668), (0.33, 0.674)], 6.0)
    s.pencil(F_, "floor-edge", "tray", [(-0.19, 0.36), (0.0, 0.352), (0.2, 0.362)], 6.0)
    s.pencil(P_, "rim-inner-0", "tray", [(-0.19, -0.2), (-0.2, 0.1), (-0.14, 0.29), (0.2, 0.315)], 6.0)
    s.pencil(P_, "rim-inner-1", "tray", [(0.45, 0.31), (0.68, 0.27), (0.71, 0.0), (0.67, -0.27)], 6.0)
    s.pencil(P_, "dent-nick", "tray", [(-0.08, -0.334), (-0.03, -0.3), (0.03, -0.328)], 6.0)
    p.add(stroke("bead", "tray", TRAY, "graphite", p.local("tray", (-0.05, 0.67, 0.343)), p.local("tray", (0.45, 0.668, 0.341)), .004, .004, role="detail"),
          stroke("dent-arc", "tray", TRAY, "graphite", p.local("tray", (-0.075, 0.6, -0.31)), p.local("tray", (0.01, 0.588, -0.314)), .004, .004, role="detail"))
    s.ground(E_, "ground", ROOT, [(-0.62, 0.0), (-0.2, 0.008), (0.3, 0.0), (0.86, 0.004), (0.9, -0.014), (0.4, -0.03), (-0.3, -0.026), (-0.66, -0.016)])
    s.ground(F_, "ground", ROOT, [(-0.42, 0.0), (0.0, 0.007), (0.48, 0.002), (0.52, -0.016), (0.1, -0.03), (-0.44, -0.02)])
    s.ground(P_, "ground", ROOT, [(0.3, -0.36), (0.62, -0.348), (0.78, -0.2), (0.8, 0.02), (0.88, -0.15), (0.82, -0.36), (0.6, -0.46), (0.36, -0.44)])


def s100(p):
    s = p.s
    p.branch("handle-r", "chassis", "green", 1.0, (-0.59, 0.57, -0.29, .016), (-0.33, 0.532, -0.29, .016), (0.1, 0.385, -0.18, .016), (0.45, 0.262, -0.085, .016), (0.7, 0.26, -0.07, .016))
    p.branch("leg-r", "chassis", "green", 1.1, (-0.188, 0.45, -0.245, .015), (-0.14, 0.018, -0.245, .015), (-0.01, 0.016, -0.215, .015), (0.088, 0.35, -0.176, .015))
    p.branch("strut-r", "chassis", "green", 1.2, (0.51, 0.262, -0.085, .015), (0.585, 0.56, -0.12, .015))
    p.branch("grip-r", "chassis", "tape", 1.3, (-0.708, 0.58, -0.29, .021), (-0.6, 0.568, -0.29, .021))
    s.wash(E_, "tyre", "wheel", ring(0.45, 0.2, [.2, .196, .199, .197, .2, .198, .196, .2, .199, .197]), "neutral-tint-pale", .82, 3.0, holes=[ring(0.45, 0.2, [.098, .104, .097, .102, .1, .096, .103])])
    s.glaze(E_, "tyre-shade", "axle", [(0.615, 0.27), (0.632, 0.19), (0.6, 0.095), (0.52, 0.03), (0.41, 0.025), (0.44, 0.085), (0.53, 0.115), (0.565, 0.2)], "neutral-tint", .6, 3.2)
    s.glaze(E_, "tyre-core", "axle", [(0.48, 0.03), (0.56, 0.07), (0.585, 0.11), (0.52, 0.07)], "sepia", .5, 3.3)
    s.pencil(E_, "hub-nut", "wheel", ring(0.45, 0.2, [.05, .046, .052, .048, .051]), 3.4, closed=True)
    s.wash(F_, "tyre", "wheel", [(-0.04, 0.003), (0.045, 0.0), (0.057, 0.1), (0.054, 0.32), (0.03, 0.4), (-0.035, 0.397), (-0.056, 0.31), (-0.055, 0.09)], "neutral-tint-pale", .82, 3.5)
    s.glaze(F_, "tyre-shade", "axle", [(0.012, 0.03), (0.045, 0.02), (0.05, 0.2), (0.038, 0.31), (0.02, 0.2)], "neutral-tint", .6, 3.6)
    s.wash(P_, "tyre", "wheel", [(0.25, -0.035), (0.33, -0.056), (0.58, -0.054), (0.65, -0.03), (0.648, 0.034), (0.57, 0.056), (0.32, 0.055), (0.252, 0.03)], "neutral-tint-pale", .82, 3.0)
    p.add(lathe("tyre", "wheel", RUBBER, "neutral-tint-pale", [[-0.045, 0.1], [-0.051, 0.15], [-0.034, 0.194], [0, 0.2], [0.034, 0.194], [0.051, 0.15], [0.045, 0.1], [-0.045, 0.1]], [0, 0, 1], [0, 0, 0], tone=.82),
          lathe("tyre-wall", "wheel", RUBBER, "neutral-tint", [[-0.06, 0.12], [-0.061, 0.168], [0.061, 0.168], [0.06, 0.12], [-0.06, 0.12]], [0, 0, 1], [0, 0, 0], role="texture", tone=.6),
          lathe("hub", "wheel", RIM, "paper", [[-0.062, 0.0], [-0.062, 0.07], [-0.05, 0.1], [0.05, 0.1], [0.062, 0.07], [0.062, 0.0]], [0, 0, 1], [0, 0, 0], tone=.95))
    p.branch("handle-l", "chassis", "green", 4.0, (-0.59, 0.552, 0.298, .016), (-0.33, 0.53, 0.29, .016), (0.1, 0.38, 0.182, .016), (0.45, 0.26, 0.085, .016), (0.7, 0.261, 0.07, .016))
    p.branch("bow", "chassis", "green", 4.1, (0.716, 0.26, 0.06, .016), (0.72, 0.259, -0.06, .016))
    p.branch("leg-l", "chassis", "green", 4.2, (-0.19, 0.45, 0.245, .015), (-0.138, 0.017, 0.246, .015), (-0.008, 0.016, 0.215, .015), (0.09, 0.352, 0.175, .015))
    p.branch("strut-l", "chassis", "green", 4.3, (0.51, 0.26, 0.085, .015), (0.587, 0.562, 0.12, .015))
    p.branch("grip-l", "chassis", "tape", 4.4, (-0.706, 0.562, 0.302, .021), (-0.6, 0.553, 0.298, .021))
    p.dab("tape-l", "chassis", "tape", 4.5, (-0.67, 0.559, 0.3), (0.036, 0.03, 0.03))
    s.glaze(P_, "tray-under", "tray", [(-0.185, -0.23), (-0.18, 0.23), (-0.08, 0.3), (0.3, 0.305), (0.62, 0.29), (0.695, 0.1), (0.68, -0.25), (0.5, -0.303), (-0.05, -0.3)], "paper", .98, 4.8)
    p.cloud("tray", "tray", "zinc", 5.0, (0.245, 0.352, 0.0, 0.065, 0.11, 4), (0.23, 0.385, 0.002, 0.19, 0.19, 4), (0.2175, 0.44, -0.002, 0.2875, 0.245, 4), (0.23, 0.52, 0.0, 0.37, 0.29, 4), (0.2475, 0.6, 0.0, 0.4375, 0.322, 5), (0.255, 0.664, 0.0, 0.479, 0.341, 5), (0.256, 0.683, 0.0, 0.468, 0.333, 5))
    p.cloud("tray-shade", "tray", "zinc2", 5.2, (0.42, 0.4, 0.15, 0.02, 0.04), (0.455, 0.44, 0.14, 0.06, 0.115), (0.495, 0.49, 0.14, 0.085, 0.15), (0.56, 0.545, 0.16, 0.085, 0.155), (0.635, 0.6, 0.21, 0.06, 0.12), (0.685, 0.64, 0.25, 0.02, 0.04))
    p.dab("rust-run", "tray", "rust", 5.3, (0.14, 0.59, 0.305), (0.12, 0.045, 0.03))
    p.dab("dent", "tray", "pit", 5.4, (-0.02, 0.55, -0.283), (0.06, 0.04, 0.028))
    p.cloud("hollow", "tray", "film", 5.5, (0.12, 0.662, 0.05, 0.29, 0.22, 3), (0.125, 0.675, 0.05, 0.3, 0.226, 3), (0.12, 0.688, 0.05, 0.285, 0.215, 3))
    p.dab("crust", "tray", "rust", 5.7, (0.29, 0.686, -0.07), (0.11, 0.01, 0.075))
    pool(p, {"handle-r", "leg-r", "strut-r", "grip-r", "handle-l", "bow", "leg-l", "strut-l", "grip-l", "tape-l", "tray-shade", "rust-run", "dent", "hollow", "crust"})
    drop(p, {"tray", "tray-shade", "hollow", "crust", "strut-r", "strut-l"})
    p.add(stroke("strut-r", "chassis", FRAME, "sap-green", p.local("chassis", (0.51, 0.262, -0.085)), p.local("chassis", (0.565, 0.48, -0.111)), .015, .015, role="texture", tone=.68),
          stroke("strut-l", "chassis", FRAME, "sap-green", p.local("chassis", (0.51, 0.26, 0.085)), p.local("chassis", (0.566, 0.478, 0.11)), .015, .015, role="texture", tone=.68))
    inside = [(0.221, 0.415, 0.0, 0.225, 0.2, 4), (0.2175, 0.44, -0.002, 0.2695, 0.227, 4), (0.23, 0.52, 0.0, 0.352, 0.272, 4), (0.2475, 0.6, 0.0, 0.4195, 0.304, 5), (0.255, 0.664, 0.0, 0.461, 0.323, 5)]
    outside = [(0.245, 0.352, 0.0, 0.065, 0.11, 4), (0.23, 0.385, 0.002, 0.19, 0.19, 4), (0.2175, 0.44, -0.002, 0.2875, 0.245, 4), (0.23, 0.52, 0.0, 0.37, 0.29, 4), (0.2475, 0.6, 0.0, 0.4375, 0.322, 5), (0.255, 0.664, 0.0, 0.479, 0.341, 5), (0.256, 0.683, 0.0, 0.468, 0.333, 5)]
    shell(p, "tray", "zinc", outside, [*inside, (0.256, 0.683, 0.0, 0.45, 0.315, 5)], 24)
    leaf(p, "tray-shade", "zinc2", [(outside[2], 2, 35), (outside[3], 0.6, 55), (outside[4], 1.5, 60), (outside[5], 10, 52, 0.0)], 0.018, 8)
    shell(p, "tray-inside", "inside", inside, [(0.221, 0.422, 0.0, 0.2315, 0.2016, 4), (0.2175, 0.44, -0.002, 0.2635, 0.221, 4), (0.23, 0.52, 0.0, 0.346, 0.266, 4), (0.2475, 0.6, 0.0, 0.4135, 0.298, 5), (0.255, 0.664, 0.0, 0.455, 0.317, 5)], 24, role="texture")
    p.add(s.cloud("hollow-deep", "tray", TRAY, "neutral-tint", (0.13, 0.427, 0.085), (0.1, 0.008, 0.075), role="texture", tone=.5),
          s.cloud("crust", "tray", TRAY, "burnt-sienna", (0.29, 0.427, -0.06), (0.085, 0.008, 0.065), role="texture", tone=.65))
    for view in (E_, F_):
        hide(p, view, {"hollow", "crust"})
    hide(p, E_, {"leg-r", "strut-r"})
    hide(p, P_, {"tray-shade"})
    s.pencil(E_, "rim-bead", "tray", [(-0.19, 0.652), (0.25, 0.646), (0.7, 0.654)], 6.0)
    s.pencil(E_, "dent-arc", "tray", [(-0.09, 0.6), (-0.03, 0.62), (0.03, 0.57)], 6.0)
    s.pencil(P_, "rim-inner", "tray", [(0.4, 0.31), (0.69, 0.25), (0.7, -0.2)], 6.0)
    p.add(stroke("bead", "tray", TRAY, "graphite", p.local("tray", (0.0, 0.668, 0.344)), p.local("tray", (0.42, 0.667, 0.342)), .006, .006, role="detail"))
    s.ground(E_, "ground", ROOT, [(-0.6, 0.0), (0.1, 0.01), (0.84, 0.0), (0.9, -0.03), (0.2, -0.05), (-0.64, -0.03)])
    s.ground(F_, "ground", ROOT, [(-0.42, 0.0), (0.05, 0.01), (0.48, 0.0), (0.52, -0.03), (0.0, -0.05), (-0.45, -0.03)])
    s.ground(P_, "ground", ROOT, [(0.32, -0.36), (0.66, -0.35), (0.8, -0.1), (0.9, -0.3), (0.7, -0.48), (0.4, -0.45)])


def s200(p):
    s = p.s
    p.branch("handle-r", "chassis", "green", 1.0, (-0.6, 0.57, -0.28, .03), (-0.3, 0.52, -0.28, .03), (0.45, 0.265, -0.09, .03), (0.7, 0.262, -0.07, .03))
    p.branch("leg-r", "chassis", "green", 1.1, (-0.18, 0.43, -0.24, .03), (-0.1, 0.032, -0.235, .03), (0.07, 0.34, -0.19, .03))
    p.dab("grip-r", "chassis", "tape", 1.3, (-0.662, 0.575, -0.28), (0.062, 0.034, 0.034))
    s.wash(E_, "tyre", "wheel", ring(0.45, 0.2, [.2, .196, .2, .197, .2, .198, .2, .196]), "neutral-tint-pale", .82, 3.0, holes=[ring(0.45, 0.2, [.09, .095, .088, .093, .091])])
    s.glaze(E_, "tyre-shade", "axle", [(0.6, 0.25), (0.62, 0.15), (0.54, 0.045), (0.42, 0.04), (0.5, 0.1), (0.56, 0.18)], "neutral-tint", .6, 3.2)
    s.wash(F_, "tyre", "wheel", [(-0.045, 0.008, K), (0.047, 0.006, K), (0.06, 0.2), (0.04, 0.385), (0.0, 0.397), (-0.042, 0.383), (-0.06, 0.2)], "neutral-tint-pale", .82, 3.5)
    s.glaze(F_, "tyre-shade", "axle", [(0.0, 0.04), (0.05, 0.03), (0.052, 0.22), (0.02, 0.15)], "neutral-tint", .6, 3.6)
    s.wash(P_, "tyre", "wheel", [(0.25, -0.04), (0.45, -0.062), (0.648, -0.04), (0.65, 0.04), (0.45, 0.062), (0.252, 0.042)], "neutral-tint-pale", .82, 3.0)
    p.add(lathe("tyre", "wheel", RUBBER, "neutral-tint-pale", [[-0.05, 0.09], [-0.056, 0.16], [-0.03, 0.198], [0.03, 0.198], [0.056, 0.16], [0.05, 0.09], [-0.05, 0.09]], [0, 0, 1], [0, 0, 0], tone=.82),
          lathe("tyre-wall", "wheel", RUBBER, "neutral-tint", [[-0.072, 0.115], [-0.072, 0.165], [0.072, 0.165], [0.072, 0.115], [-0.072, 0.115]], [0, 0, 1], [0, 0, 0], role="texture", tone=.6),
          lathe("hub", "wheel", RIM, "paper", [[-0.068, 0.0], [-0.068, 0.09], [0.068, 0.09], [0.068, 0.0]], [0, 0, 1], [0, 0, 0], tone=.95))
    p.branch("handle-l", "chassis", "green", 4.0, (-0.6, 0.553, 0.285, .03), (-0.3, 0.52, 0.28, .03), (0.45, 0.262, 0.09, .03), (0.7, 0.262, 0.07, .03))
    p.branch("leg-l", "chassis", "green", 4.2, (-0.18, 0.43, 0.24, .03), (-0.1, 0.032, 0.236, .03), (0.07, 0.34, 0.19, .03))
    p.dab("grip-l", "chassis", "tape", 4.4, (-0.662, 0.558, 0.287), (0.066, 0.036, 0.036))
    s.glaze(P_, "tray-under", "tray", [(-0.17, -0.2), (-0.16, 0.22), (-0.05, 0.29), (0.25, 0.295), (0.6, 0.27), (0.68, 0.0), (0.6, -0.27), (0.2, -0.295), (-0.08, -0.28)], "paper", .98, 4.8)
    p.cloud("tray", "tray", "zinc", 5.0, (0.235, 0.355, 0.0, 0.095, 0.12, 4), (0.22, 0.41, 0.0, 0.25, 0.22, 4), (0.235, 0.52, 0.0, 0.375, 0.29, 4), (0.26, 0.64, 0.0, 0.47, 0.33, 4), (0.257, 0.683, 0.0, 0.477, 0.338, 5))
    p.cloud("tray-shade", "tray", "zinc2", 5.2, (0.44, 0.42, 0.15, 0.03, 0.05), (0.495, 0.49, 0.15, 0.1, 0.15), (0.585, 0.57, 0.18, 0.09, 0.15), (0.67, 0.63, 0.25, 0.03, 0.05))
    p.dab("rust-run", "tray", "rust", 5.3, (0.1, 0.58, 0.29), (0.13, 0.06, 0.05))
    p.cloud("hollow", "tray", "film", 5.5, (0.12, 0.66, 0.05, 0.28, 0.21, 3), (0.12, 0.69, 0.05, 0.29, 0.215, 3))
    pool(p, {"handle-r", "leg-r", "grip-r", "handle-l", "leg-l", "grip-l", "tray-shade", "rust-run", "hollow"})
    drop(p, {"tray", "tray-shade", "hollow"})
    inside = [(0.222, 0.435, 0.0, 0.25, 0.208, 4), (0.235, 0.52, 0.0, 0.347, 0.262, 4), (0.26, 0.64, 0.0, 0.442, 0.302, 4)]
    shell(p, "tray", "zinc", [(0.235, 0.355, 0.0, 0.095, 0.12, 4), (0.22, 0.41, 0.0, 0.25, 0.22, 4), (0.235, 0.52, 0.0, 0.375, 0.29, 4), (0.26, 0.64, 0.0, 0.47, 0.33, 4), (0.257, 0.683, 0.0, 0.477, 0.338, 5)], [*inside, (0.257, 0.683, 0.0, 0.449, 0.31, 5)], 20)
    leaf(p, "tray-shade", "zinc2", [((0.2255, 0.45, 0.0, 0.2955, 0.2455, 4), 3, 32), ((0.235, 0.52, 0.0, 0.375, 0.29, 4), 1, 52), ((0.2475, 0.58, 0.0, 0.4225, 0.31, 4), 1.5, 58), ((0.26, 0.64, 0.0, 0.47, 0.33, 4), 8, 50, 0.0)], 0.028, 7)
    shell(p, "tray-inside", "inside", [*inside, (0.259, 0.655, 0.0, 0.4445, 0.305, 4.3)], [(0.222, 0.446, 0.0, 0.2535, 0.206, 4), (0.235, 0.52, 0.0, 0.338, 0.253, 4), (0.26, 0.64, 0.0, 0.433, 0.293, 4), (0.259, 0.655, 0.0, 0.4355, 0.296, 4.3)], 20, role="texture")
    p.add(s.cloud("hollow-deep", "tray", TRAY, "neutral-tint", (0.16, 0.452, 0.07), (0.13, 0.012, 0.1), role="texture", tone=.5))
    for view in (E_, F_):
        hide(p, view, {"hollow"})
    hide(p, E_, {"leg-r"})
    hide(p, P_, {"tray-shade"})
    s.pencil(E_, "dent-arc", "tray", [(-0.12, 0.6), (-0.02, 0.63), (0.08, 0.56)], 6.0)
    s.views[E_][-1]["penMm"] = 0.13
    s.ground(E_, "ground", ROOT, [(-0.6, 0.0), (0.2, 0.012), (0.86, 0.0), (0.94, -0.06), (0.1, -0.1), (-0.66, -0.06)])
    s.ground(F_, "ground", ROOT, [(-0.44, 0.0), (0.05, 0.012), (0.5, 0.0), (0.56, -0.06), (0.0, -0.1), (-0.48, -0.06)])
    s.ground(P_, "ground", ROOT, [(0.36, -0.37), (0.7, -0.36), (0.82, -0.1), (0.94, -0.34), (0.66, -0.52)])


def s500(p):
    s = p.s
    p.branch("handle-r", "chassis", "green", 1.0, (-0.6, 0.565, -0.27, .055), (-0.3, 0.52, -0.265, .055), (0.3, 0.315, -0.13, .055))
    p.branch("leg-r", "chassis", "green", 1.1, (-0.17, 0.42, -0.25, .055), (-0.12, 0.2, -0.252, .055), (-0.09, 0.056, -0.25, .055))
    s.wash(E_, "tyre", "wheel", ring(0.45, 0.2, [.2, .198, .2, .197, .2, .199]), "neutral-tint-pale", .82, 3.0, role="texture")
    s.glaze(E_, "tyre-drop", "axle", [(0.6, 0.2), (0.57, 0.07), (0.45, 0.03), (0.5, 0.13)], "neutral-tint", .6, 3.2)
    s.wash(F_, "tyre", "wheel", [(-0.06, 0.01, K), (0.06, 0.012, K), (0.074, 0.2), (0.04, 0.37), (0.0, 0.395), (-0.04, 0.37), (-0.074, 0.2)], "neutral-tint-pale", .82, 3.5, role="texture")
    s.glaze(F_, "tyre-drop", "axle", [(0.0, 0.03), (0.06, 0.04), (0.065, 0.24), (0.02, 0.15)], "neutral-tint", .6, 3.6)
    s.wash(P_, "tyre", "wheel", [(0.25, 0.0), (0.35, -0.075), (0.56, -0.075), (0.65, 0.0), (0.55, 0.078), (0.34, 0.075)], "neutral-tint-pale", .82, 3.0, role="texture")
    p.add(lathe("tyre", "wheel", RUBBER, "neutral-tint-pale", [[-0.074, 0.0], [-0.078, 0.14], [-0.04, 0.198], [0.04, 0.198], [0.078, 0.14], [0.074, 0.0]], [0, 0, 1], [0, 0, 0], tone=.82))
    p.branch("handle-l", "chassis", "green", 4.0, (-0.58, 0.553, 0.275, .055), (-0.3, 0.52, 0.265, .055), (0.3, 0.31, 0.13, .055))
    p.branch("leg-l", "chassis", "green", 4.2, (-0.17, 0.42, 0.25, .055), (-0.12, 0.2, 0.253, .055), (-0.09, 0.056, 0.25, .055))
    p.dab("grip-l", "chassis", "tape", 4.4, (-0.64, 0.558, 0.272), (0.072, 0.066, 0.064))
    s.glaze(P_, "tray-under", "tray", [(-0.15, -0.18), (-0.12, 0.24), (0.2, 0.28), (0.55, 0.25), (0.66, 0.0), (0.52, -0.26), (0.15, -0.28)], "paper", .98, 4.8)
    p.cloud("tray", "tray", "zinc", 5.0, (0.235, 0.36, 0.0, 0.11, 0.13, 4), (0.21, 0.44, 0.0, 0.27, 0.24, 4), (0.235, 0.58, 0.0, 0.42, 0.32, 4), (0.248, 0.683, 0.0, 0.48, 0.338, 4))
    p.cloud("tray-drop", "tray", "zinc2", 5.2, (0.44, 0.46, 0.15, 0.03, 0.04), (0.535, 0.54, 0.17, 0.11, 0.17), (0.63, 0.62, 0.22, 0.05, 0.08))
    p.dab("hollow", "tray", "film", 5.5, (0.14, 0.676, 0.05), (0.26, 0.014, 0.19))
    pool(p, {"handle-r", "leg-r", "handle-l", "leg-l", "grip-l", "tray-drop", "hollow"})
    for view in (E_, F_):
        hide(p, view, {"hollow"})
    hide(p, E_, {"handle-r", "leg-r"})
    hide(p, F_, {"handle-r"})
    hide(p, P_, {"tray-drop", "leg-l", "leg-r"})
    s.ground(E_, "ground", ROOT, [(-0.6, 0.0), (0.2, 0.02), (0.9, 0.0), (0.98, -0.14), (0.1, -0.2), (-0.7, -0.12)])
    s.ground(F_, "ground", ROOT, [(-0.46, 0.0), (0.1, 0.02), (0.54, 0.0), (0.6, -0.14), (0.0, -0.2), (-0.52, -0.12)])
    s.ground(P_, "ground", ROOT, [(0.4, -0.38), (0.74, -0.36), (0.9, -0.1), (1.0, -0.4), (0.66, -0.58)])


SHEETS = [
    (50, s50,
     [("The deep tray swells in nine sections over the single tyre; a neutral touch follows its front wall, sienna blooms run under the rim and at the lip, the dent is a pencil arc over a sepia drop; the tyre is a freehand ring round a reserved paper hub.",
       "Die tiefe Mulde schwillt in neun Schnitten über dem einen Reifen; ein neutraler Tupfer folgt ihrer Vorderwand, Rostblüten in Siena laufen unter dem Rand und an der Lippe,"
       " die Delle ist ein Bleistiftbogen über einem Sepiatropfen; der Reifen ist ein freihändiger Ring um eine ausgesparte Papiernabe."),
      ("Tubes painted 32 mm and 26 mm wide as single green brush lines without a line, brace rod 15 mm; left grip lower and further out, with two tape wads against one on the right.",
       "Rohre 32 und 26 mm breit als einzelne grüne Pinselstriche ohne Linie, Spannstab 15 mm; linker Griff tiefer und weiter außen, mit zwei Bandwülsten gegen einen rechts."),
      ("Rim roll, floor crease and bent lip are open pencil strokes; brackets and bolts merge into the tube strokes; the inside is one grey film wash on the side of the light.",
       "Randwulst, Bodenkante und verbogene Lippe sind offene Bleistiftstriche; Laschen und Schrauben gehen in den Rohrstrichen auf; das Innere ist eine graue Lavierung auf der Lichtseite."),
      ("Tread, axle nuts, bolt heads, cement stipple.", "Profil, Achsmuttern, Schraubenköpfe, Zementstippen.")],
     [("The tray is an open shell: one skin up nine swelling rings to the rolled rim and down the inside to the floor, a pale grey inner skin 4 mm proud, a dark pool and the rust crust on the floor; a curved neutral shell 12 mm proud on the front wall,"
       " rust, white-rust and dent as small lenses on the walls; turned tyre with darker wall ring and paper hub; tubes as green capsules.",
       "Die Mulde ist eine offene Schale: eine Haut über neun schwellende Ringe hinauf zum gerollten Rand und innen hinab zum Boden, eine hellgraue Innenhaut 4 mm vorstehend, eine dunkle Lache und die Rostkruste auf dem Boden;"
       " eine gebogene neutrale Schale 12 mm vor der Vorderwand, Rost, Weißrost und Delle als kleine Linsen an den Wänden; gedrehter Reifen mit dunklerem Flankenring und Papiernabe; Rohre als grüne Kapseln."),
      ("Tray 0.96 x 0.68 x 0.33 m with a 12 mm wall and a hollow 0.27 m deep, tyre 0.4 m, tubes 32 and 26 mm.", "Mulde 0,96 x 0,68 x 0,33 m mit 12 mm Wand und 0,27 m tiefer Höhlung, Reifen 0,4 m, Rohre 32 und 26 mm."),
      ("The wall is 12 mm thick instead of sheet metal, 32 points round each ring; two graphite strokes for rim roll and dent.", "Die Wand ist 12 mm dick statt aus Blech, 32 Punkte je Ring; zwei Graphitstriche für Randwulst und Delle."),
      ("Ground wash, tread, bolts, brackets.", "Bodenlavierung, Profil, Schrauben, Laschen.")]),
    (100, s100,
     [("Tray in seven sections with one neutral touch on the front wall, one rust bloom under the rim and the dent as arc and drop; tyre ring with paper hub.",
       "Mulde in sieben Schnitten mit einem neutralen Tupfer an der Vorderwand, einer Rostblüte unter dem Rand und der Delle als Bogen und Tropfen; Reifenring mit Papiernabe."),
      ("Tubes and legs painted 32 and 30 mm wide (0.3 mm on paper); each grip one alizarin stroke, the left with a wad.",
       "Rohre und Stützen 32 und 30 mm breit gemalt (0,3 mm auf dem Papier); jeder Griff ein Alizarinstrich, der linke mit Wulst."),
      ("Nose bow is one short stroke; the right leg and strut are left out of the side view, where they would double the left ones.",
       "Der Kippbügel ist ein kurzer Strich; rechte Stütze und Strebe entfallen in der Seitenansicht, wo sie die linken verdoppeln würden."),
      ("Brace rod, axle, valve, white rust, lip bend, tape ticks.", "Spannstab, Achse, Ventil, Weißrost, Lippenknick, Bandstriche.")],
     [("Open tray shell of seven rings with rim, pale grey inner skin and floor, a dark pool and a rust crust on the floor, a neutral shell 18 mm proud on the front wall, one rust lens, one dent lens; tyre with wall ring and paper hub.",
       "Offene Muldenschale aus sieben Ringen mit Rand, hellgrauer Innenhaut und Boden, dunkler Lache und Rostkruste auf dem Boden, neutraler Schale 18 mm vor der Vorderwand, einer Rostlinse, einer Dellenlinse; Reifen mit Flankenring und Papiernabe."),
      ("Wall 18 mm, hollow 0.27 m deep, tubes 32 mm, legs 30 mm, grips 42 mm.", "Wand 18 mm, Höhlung 0,27 m tief, Rohre 32 mm, Stützen 30 mm, Griffe 42 mm."),
      ("Each tube run is one capsule chain of four to five points; one graphite stroke for the rim roll.", "Jeder Rohrzug ist eine Kapselkette aus vier bis fünf Punkten; ein Graphitstrich für den Randwulst."),
      ("Ground wash, brace rod, axle, bolts.", "Bodenlavierung, Spannstab, Achse, Schrauben.")]),
    (200, s200,
     [("One wash per mass: tray, tyre; one loose neutral touch on the front wall, one rust touch under the rim, the dent as a single pencil arc.",
       "Eine Lavierung je Masse: Mulde, Reifen; ein lockerer neutraler Tupfer an der Vorderwand, ein Rosttupfer unter dem Rand, die Delle als einzelner Bleistiftbogen."),
      ("Handles and legs painted 60 mm wide (0.3 mm on paper); each grip one alizarin dot.", "Holme und Stützen 60 mm breit gemalt (0,3 mm auf dem Papier); jeder Griff ein Alizarinpunkt."),
      ("Each leg bow is one V stroke; nose bow and struts merge into the handle stroke.", "Jeder Stützbügel ist ein V-Strich; Kippbügel und Streben gehen im Holmstrich auf."),
      ("Struts, brace, axle, hub nut, rim roll, tape wads.", "Streben, Spannstab, Achse, Nabenmutter, Randwulst, Bandwülste.")],
     [("Open tray shell of five rings with a bold rim, a pale grey inner skin and one dark pool on the floor, a neutral shell 28 mm proud on the front wall and one rust lens; tyre with wall ring and paper hub; four green strokes, two alizarin dots.",
       "Offene Muldenschale aus fünf Ringen mit kräftigem Rand, hellgrauer Innenhaut und einer dunklen Lache auf dem Boden, neutraler Schale 28 mm vor der Vorderwand und einer Rostlinse; Reifen mit Flankenring und Papiernabe; vier grüne Striche, zwei Alizarinpunkte."),
      ("Wall 28 mm (0.14 mm on paper), hollow 0.25 m deep, tubes 60 mm, grips 70 mm.", "Wand 28 mm (0,14 mm auf dem Papier), Höhlung 0,25 m tief, Rohre 60 mm, Griffe 70 mm."),
      ("Twenty points round each ring; the crust on the floor is left out.", "Zwanzig Punkte je Ring; die Kruste auf dem Boden entfällt."),
      ("Ground wash, struts, brace, axle.", "Bodenlavierung, Streben, Spannstab, Achse.")]),
    (500, s500,
     [("A pale blot with a dark drop: only the tray carries the pencil; tyre, one handle, one leg and the alizarin grip are washes without a line.",
       "Ein heller Fleck mit dunklem Tropfen: nur die Mulde trägt den Bleistift; Reifen, ein Holm, eine Stütze und der Alizaringriff sind Lavierungen ohne Linie."),
      ("Handle and leg painted 110 mm wide (0.22 mm on paper), so that they stay brush lines beside the tray.", "Holm und Stütze 110 mm breit gemalt (0,22 mm auf dem Papier), damit sie neben der Mulde Pinselstriche bleiben."),
      ("The handle ends where it dives under the tray; the left grip alone is the sign.", "Der Holm endet, wo er unter die Mulde taucht; allein der linke Griff ist das Zeichen."),
      ("Hub, nose bow, rust, dent, all pencil details.", "Nabe, Kippbügel, Rost, Delle, alle Bleistiftdetails.")],
     [("Four-section tray loft with one neutral leaf 40 mm proud on the front wall and a grey lens on top; tyre disc, four green strokes, one alizarin drop.",
       "Muldenloft aus vier Schnitten mit einem neutralen Blatt 40 mm vor der Vorderwand und grauer Linse obenauf; Reifenscheibe, vier grüne Striche, ein Alizarintropfen."),
      ("Tubes 110 mm, tyre 0.4 m by 0.15 m.", "Rohre 110 mm, Reifen 0,4 m mal 0,15 m."),
      ("The tyre is one turned disc without hub.", "Der Reifen ist eine gedrehte Scheibe ohne Nabe."),
      ("Ground wash, hub, nose bow, rust.", "Bodenlavierung, Nabe, Kippbügel, Rost.")]),
]
for scale, artist, drawn, modelled in SHEETS:
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
