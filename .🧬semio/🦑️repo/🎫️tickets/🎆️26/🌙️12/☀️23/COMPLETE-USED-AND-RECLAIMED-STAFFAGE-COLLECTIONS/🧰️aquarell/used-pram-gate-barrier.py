"""🚧 Used pram gate barrier in aquarell at 1:50, 1:100, 1:200 and 1:500: two offset hoops of bent tube left as bare paper inside one swaying pencil contour, their red bands as alizarin brush touches, the scuffed free ends in pale ultramarine, rusty feet in sienna, concrete collars in pale neutral tint and the water-bound path as a pale ochre wash with the S-shaped worn line as its second touch. Every number is placed by hand."""
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES", "🧰️aquarell"))
import board
from board import E_, F_, P_, K, ALL, text, ring, cut, lathe
from garden import Garden, orient
from ra33_joinery import pool

board.AUTHOR, board.CREATED = "Semio staffage aquarell modelling artist (Claude)", "2026-12-24"
PATH, ROOT = "🧱️components/used-pram-gate-barrier", "ground"
INK = {
    "white": ("steel-white-coated", "paper", .95), "shade": ("steel-white-coated", "neutral-tint-pale", .8),
    "red": ("steel-red-banded", "alizarin", .68), "blush": ("steel-red-banded", "alizarin-pale", .8),
    "zinc": ("steel-scuffed-zinc", "ultramarine-pale", .8), "rust": ("steel-rusted", "burnt-sienna", .66),
    "spigot": ("steel-galvanised-weathered", "ultramarine-pale", .84),
    "stone": ("concrete-c20", "neutral-tint-pale", .88), "stone2": ("concrete-c20", "neutral-tint", .7),
    "gravel": ("gravel-water-bound", "yellow-ochre-pale", .9), "worn": ("gravel-water-bound", "yellow-ochre", .8),
}
NOTES = text(
    "Used pram gate barrier across a park path, painted wet: the two offset hoops stay bare paper inside one pencil contour with a pale neutral touch on the side away from the light, the red bands are alizarin brush touches, the free ends scuffed to the zinc pale ultramarine, the feet sienna rust; the concrete collars are pale neutral washes and the water-bound path a pale ochre wash whose second touch is the worn line snaking round the two free ends.",
    "Gebrauchte Umlaufsperre quer über einem Parkweg, nass gemalt: die zwei versetzten Bügel bleiben blankes Papier in einer Bleistiftkontur mit einem hellen neutralen Tupfer auf der lichtabgewandten Seite, die roten Bänder sind Pinseltupfer in Alizarin, "
    "die bis aufs Zink gescheuerten freien Enden helles Ultramarin, die Füsse Rost in Siena; die Betonkragen sind helle neutrale Lavierungen und die wassergebundene Wegedecke eine helle Ockerlavierung, deren zweiter Auftrag die Trittspur ist, die sich um die zwei freien Enden schlängelt.")
BOWS = (("a", -0.78, -1.47, 1), ("b", 0.78, 1.47, -1))
FOOTINGS = (("a-outer", -0.78, -1.47), ("a-inner", -0.78, -0.03), ("b-inner", 0.78, 0.03), ("b-outer", 0.78, 1.47))
EDGE_ON = ("spigot-outer", "rust-outer", "red-outer", "shade-outer", "bend-red", "top-red", "rail-shade", "knee-red", "knee-shade", "footing-a-outer", "footing-b-outer")


def tube(p, id, bone, ink, z, points, radius, line=True, solid=True, views=ALL, around=18):
    """🖌️ One brush line through world points (x, y, z) on its bone, the same in the drawing and in the model: a round tube mitred at every point, so that it keeps its thickness and never twists. `radius` is one number or one per point."""
    material, swatch, tone = INK[ink]
    role = "body" if line else "texture"
    minus, plus, times = lambda a, b: [i - j for i, j in zip(a, b)], lambda a, b: [i + j for i, j in zip(a, b)], lambda a, k: [i * k for i in a]
    dot, cross = lambda a, b: sum(i * j for i, j in zip(a, b)), lambda a, b: [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
    unit = lambda a: times(a, 1 / math.sqrt(dot(a, a)))
    path = [p.local(bone, q) for q in points]
    radii = [radius] * len(path) if isinstance(radius, (int, float)) else list(radius)
    ways = [unit(minus(b, a)) for a, b in zip(path, path[1:])]
    planes = [ways[0], *(unit(plus(a, b)) for a, b in zip(ways, ways[1:])), ways[-1]]
    turns = [cross(a, b) for a, b in zip(ways, ways[1:])]
    widest = max(turns, key=lambda c: dot(c, c), default=[0, 0, 0])
    side = unit(widest) if dot(widest, widest) > 1e-8 else unit(cross(ways[0], min(([1, 0, 0], [0, 1, 0], [0, 0, 1]), key=lambda axis: abs(dot(axis, ways[0])))))
    sections, rings = [], []
    for i, (at, plane_, r) in enumerate(zip(path, planes, radii)):
        across = unit(minus(side, times(plane_, dot(side, plane_))))
        deep = cross(plane_, across)
        mitre = 1 / dot(plane_, ways[min(i, len(ways) - 1)])
        sections.append({"at": [round(c, 5) for c in at], "rx": round(r, 5), "ry": round(r * mitre, 5), "rotation": [round(c, 7) for c in orient([[across[m], deep[m], plane_[m]] for m in range(3)])]})
        rings.append([plus(at, plus(times(across, r * math.cos(2 * math.pi * k / around)), times(deep, r * mitre * math.sin(2 * math.pi * k / around)))) for k in range(around)])
    for view in views:
        p.s._add(view, {"id": id, "bone": bone, "role": role, "z": z, "filled": True, "tone": tone, "swatch": swatch, "kind": "loft", "sections": sections})
    if solid:
        vertices = [path[0], *(q for ring_ in rings for q in ring_), path[-1]]
        last, triangles = len(vertices) - 1, []
        for k in range(around):
            n = (k + 1) % around
            triangles += [[0, 1 + n, 1 + k], [last, last - around + k, last - around + n]]
            for row in range(len(rings) - 1):
                a, b = 1 + row * around, 1 + (row + 1) * around
                triangles += [[a + k, a + n, b + n], [a + k, b + n, b + k]]
        p.add({"id": id, "kind": "polyhedron", "bone": bone, "material": material, "role": role, "tone": tone, "swatch": swatch, "vertices": [[round(c, 6) for c in q] for q in vertices], "triangles": triangles})


def bow(k, points, dx=0.0):
    """🧭 Points (distance from the outer post along the hoop plane, height[, sideways]) of one bow carried into the world: bow A runs towards +z, bow B towards -z."""
    _, x, z, way = BOWS["ab".index(k)]
    return [(x + dx + (q[2] if len(q) > 2 else 0), q[1], z + way * q[0]) for q in points]


def rounded(outline, steps=3):
    """🪢 The curve of the brush through the placed points of a wash, lifted corners kept, for the plate that carries it."""
    out, count = [], len(outline)
    for i in range(count):
        a, b, c, d = (outline[(i + j) % count] for j in (-1, 0, 1, 2))
        for step in range(steps):
            t = step / steps
            hard = len(b) > 2 or len(c) > 2
            out.append(tuple(b[m] + (c[m] - b[m]) * t if hard else 0.5 * (2 * b[m] + (c[m] - a[m]) * t + (2 * a[m] - 5 * b[m] + 4 * c[m] - d[m]) * t * t + (3 * b[m] - a[m] - 3 * c[m] + d[m]) * t ** 3) for m in (0, 1)))
    return out


def plate(p, id, bone, ink, outline, plane, lo, hi, role="texture"):
    """🍽️ A thin plate of a hand-drawn outline: the model body of a flat wash or of its second touch."""
    material, swatch, tone = INK[ink]
    p.add(cut(id, bone, material, swatch, rounded(outline), plane, lo, hi, role=role, tone=tone))


def footing(p, name, x, z, rings, hatch=None):
    """🧱 One point foundation as a pillow body in the ground: rings (dx, y, dz, half x, half z, exponent)."""
    p.cloud(f"footing-{name}", ROOT, "stone", 1.3, *[(x + q[0], q[1], z + q[2], *q[3:]) for q in rings])
    if hatch:
        for shapes in p.s.views.values():
            for shape in shapes:
                if shape["id"] == f"footing-{name}": shape["hatch"] = hatch


def edge_on(p, extra=()):
    """🙈 The side elevation looks along both hoops: the outer post and what lies on the rail would double every wash behind the free end."""
    hidden = lambda shape: any(shape["id"].endswith(word) or word + "-" in shape["id"] for word in (*EDGE_ON, *extra))
    p.s.views[E_] = [shape for shape in p.s.views[E_] if not hidden(shape)]


def s50(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-1.52, -0.1), (0.0, -0.106), (1.6, -0.1), (1.74, -0.112), (0.5, -0.136), (-1.3, -0.128)])
    s.ground(F_, "ground", ROOT, [(-1.42, -0.1), (0.1, -0.107), (1.5, -0.1), (1.76, -0.114), (0.4, -0.137), (-1.2, -0.127)])
    s.ground(P_, "ground", ROOT, [(1.6, -0.7), (1.72, -0.9), (1.75, -1.52), (1.5, -1.68), (0.2, -1.71), (-0.5, -1.64), (0.3, -1.55), (1.45, -1.53), (1.61, -1.3)])
    path = [(-1.6, -1.5, K), (-0.4, -1.494), (0.7, -1.504), (1.6, -1.5, K), (1.606, -0.5), (1.596, 0.6), (1.6, 1.5, K), (0.5, 1.506), (-0.6, 1.496), (-1.6, 1.5, K), (-1.605, 0.4), (-1.596, -0.6)]
    s.wash(P_, "path", "path", path, "yellow-ochre-pale", .9, 1, hatch="granulation")
    s.wash(E_, "path", "path", [(-1.6, 0.0, K), (-0.5, 0.003), (0.6, -0.002), (1.6, 0.0, K), (1.6, -0.1, K), (0.4, -0.103), (-0.8, -0.098), (-1.6, -0.1, K)], "yellow-ochre-pale", .9, 1, hatch="granulation")
    s.wash(F_, "path", "path", [(-1.5, 0.0, K), (-0.4, -0.002), (0.5, 0.003), (1.5, 0.0, K), (1.5, -0.1, K), (0.3, -0.098), (-0.7, -0.103), (-1.5, -0.1, K)], "yellow-ochre-pale", .9, 1, hatch="granulation")
    plate(p, "path", "path", "gravel", [(q[1], q[0], *q[2:]) for q in path], "zx", -0.1, 0.0, role="body")
    worn = [(-1.52, 0.6), (-1.12, 0.77), (-0.76, 0.81), (-0.36, 0.67), (0.08, 0.31), (0.5, -0.02), (0.84, -0.18), (1.2, -0.11), (1.52, 0.03), (1.53, -0.58), (1.16, -0.75), (0.78, -0.8), (0.4, -0.69), (-0.04, -0.33), (-0.46, 0.0), (-0.83, 0.19), (-1.2, 0.1), (-1.53, -0.03)]
    s.glaze(P_, "worn-line", "path", worn, "yellow-ochre", .8, 1.1)
    plate(p, "worn-line", "path", "worn", [(q[1], q[0]) for q in worn], "zx", -0.004, 0.004)
    s.glaze(E_, "worn-line", "path", [(-1.5, -0.002), (0.0, -0.004), (1.5, -0.002), (1.48, -0.03), (0.2, -0.036), (-1.46, -0.031)], "yellow-ochre", .8, 1.1)
    s.glaze(F_, "worn-line", "path", [(-0.8, -0.002), (-0.2, -0.004), (0.8, -0.002), (0.72, -0.03), (0.1, -0.037), (-0.7, -0.031)], "yellow-ochre", .8, 1.1)
    for name, x, z in FOOTINGS:
        footing(p, name, x, z, [(0.002, -0.5, 0, 0.145, 0.146, 6), (-0.003, -0.3, 0.002, 0.151, 0.15, 6), (0.002, -0.1, -0.002, 0.149, 0.151, 6), (0, 0.004, 0, 0.148, 0.15, 6)], "granulation")
        shade = [(x + 0.03, -0.47), (x + 0.139, -0.474, K), (x + 0.141, -0.14), (x + 0.118, -0.3), (x + 0.085, -0.41)]
        plate(p, f"footing-shade-{name}", ROOT, "stone2", shade, "xy", z - 0.153, z + 0.153)
        if "inner" in name: s.glaze(E_, f"footing-shade-{name}", ROOT, shade, "neutral-tint", .7, 1.4)
        s.glaze(F_, f"footing-shade-{name}", ROOT, [(z + 0.035, -0.468), (z + 0.14, -0.472, K), (z + 0.142, -0.16), (z + 0.12, -0.31), (z + 0.09, -0.4)], "neutral-tint", .7, 1.4)
    for name, x, z in FOOTINGS:
        s.wash(P_, f"sleeve-{name}", ROOT, ring(x, z, [0.043, 0.041, 0.044, 0.042, 0.043, 0.041, 0.044]), "ultramarine-pale", .84, 1.35, holes=[ring(x, z, [0.035, 0.034, 0.036, 0.034, 0.035])])
        p.add(lathe(f"sleeve-{name}", ROOT, "steel-galvanised-weathered", "ultramarine-pale", [(0.0, 0.035), (0.008, 0.035), (0.008, 0.043), (0.0, 0.043), (0.0, 0.035)], [0, 1, 0], (x, 0.004, z), tone=.84))
    s.glaze(F_, "footing-cool", ROOT, [(1.34, -0.12), (1.45, -0.115), (1.44, -0.24), (1.37, -0.2)], "shadow-blue", .75, 1.45)
    for k, x, z, way in BOWS:
        post = {"outer": 0.0, "inner": 1.44}
        tube(p, f"bow-{k}-hoop-veil", f"bow-{k}-rail", "white", 2.9, bow(k, [(0.0, 0.82), (0.045, 0.927), (0.15, 0.97), (1.29, 0.97), (1.395, 0.927), (1.44, 0.82)]), 0.029, line=False, solid=False, views=(P_,))
        tube(p, f"bow-{k}-hoop", f"bow-{k}-rail", "white", 3, bow(k, [(0.0, 0.0), (0.0, 0.42), (0.0, 0.82), (0.007, 0.866), (0.029, 0.908), (0.062, 0.941), (0.104, 0.963), (0.15, 0.97), (0.52, 0.973), (0.93, 0.968), (1.29, 0.97), (1.336, 0.963), (1.378, 0.941), (1.411, 0.908), (1.433, 0.866), (1.44, 0.82), (1.44, 0.4), (1.44, 0.0)]), 0.03)
        for end, at in post.items():
            bone = f"bow-{k}-post-{end}"
            tube(p, f"bow-{k}-spigot-{end}", bone, "spigot", 0.6, bow(k, [(at, -0.4), (at, -0.2), (at, 0.0)]), 0.027, line=False)
            tube(p, f"bow-{k}-rust-{end}", bone, "rust", 3.2, bow(k, [(at, 0.0), (at, 0.045), (at, 0.085)]), 0.033, line=False)
            tube(p, f"bow-{k}-red-{end}", bone, "red", 3.2, bow(k, [(at, 0.32), (at, 0.45), (at, 0.57)]), 0.0315, line=False)
        tube(p, f"bow-{k}-scuff-post", f"bow-{k}-post-inner", "zinc", 3.2, bow(k, [(1.44, 0.085), (1.44, 0.2), (1.44, 0.32)]), 0.0315, line=False)
        tube(p, f"bow-{k}-bend-red", f"bow-{k}-rail", "red", 3.2, bow(k, [(0.0, 0.82), (0.007, 0.866), (0.029, 0.908), (0.062, 0.941), (0.104, 0.963), (0.15, 0.97)]), 0.0315, line=False)
        tube(p, f"bow-{k}-bend-scuff", f"bow-{k}-rail", "zinc", 3.2, bow(k, [(1.29, 0.97), (1.336, 0.963), (1.378, 0.941), (1.411, 0.908), (1.433, 0.866), (1.44, 0.82)]), 0.0315, line=False)
        tube(p, f"bow-{k}-top-red-1", f"bow-{k}-rail", "red", 3.2, bow(k, [(0.38, 0.972), (0.49, 0.973), (0.6, 0.972)]), 0.0315, line=False)
        tube(p, f"bow-{k}-top-red-2", f"bow-{k}-rail", "red", 3.2, bow(k, [(0.83, 0.969), (0.95, 0.968), (1.06, 0.969)]), 0.0315, line=False)
        for n, (low, high) in enumerate(((0.17, 0.36), (0.62, 0.81), (1.08, 1.27)), 1):
            tube(p, f"bow-{k}-rail-shade-{n}", f"bow-{k}-rail", "shade", 3.4, bow(k, [(low, 0.962, 0.008), (low + 0.04, 0.956, 0.014), (high - 0.05, 0.955, 0.015), (high, 0.961, 0.009)]), (0.013, 0.0135, 0.0135, 0.012), line=False)
        for name, at, low, high in (("outer-low", 0.0, 0.1, 0.305), ("outer-high", 0.0, 0.585, 0.8), ("inner-high", 1.44, 0.585, 0.8)):
            tube(p, f"bow-{k}-shade-{name}", f"bow-{k}-post-{name[:5]}", "shade", 3.4, bow(k, [(at + way * 0.007, low, 0.007), (at + way * 0.015, low + 0.05, 0.014), (at + way * 0.014, high - 0.04, 0.015), (at + way * 0.008, high, 0.008)]), (0.013, 0.0135, 0.0135, 0.012), line=False)
        bend = [0, 0.008, 0.025, 0.009, 0] if k == "a" else [0, -0.003, 0.002, -0.002, 0]
        knee = [(s_, 0.5 + lift, side) for s_, lift, side in zip((0.028, 0.45, 0.72, 0.97, 1.412), (0, 0.003, -0.001, 0.002, 0), bend)]
        tube(p, f"bow-{k}-knee-veil", f"bow-{k}-knee", "white", 2.4, bow(k, knee), 0.02, line=False, solid=False, views=(P_,))
        tube(p, f"bow-{k}-knee", f"bow-{k}-knee", "white", 2.5, bow(k, knee), 0.0212)
        tube(p, f"bow-{k}-knee-red", f"bow-{k}-knee", "red", 2.6, bow(k, [knee[1][:2] + (bend[1] + 0.001,), knee[2], (0.96, 0.502, bend[3])]), 0.0225, line=False)
        for n, row in enumerate((((0.06, 0.494, 0.005), (0.12, 0.491, 0.011), (0.36, 0.493, 0.01 + bend[1] * 0.8), (0.42, 0.497, 0.004 + bend[1])), ((0.99, 0.497, 0.004 + bend[3]), (1.05, 0.492, 0.01 + bend[3] * 0.85), (1.3, 0.491, 0.01 + bend[3] * 0.3), (1.37, 0.494, 0.005))), 1):
            tube(p, f"bow-{k}-knee-shade-{n}", f"bow-{k}-knee", "shade", 2.7, bow(k, row), (0.01, 0.0105, 0.0105, 0.01), line=False)
        tube(p, f"bow-{k}-lug", f"bow-{k}-post-outer", "zinc", 3.5, bow(k, [(-0.028, 0.06), (-0.05, 0.061), (-0.072, 0.06)]), 0.017, line=False)
    s.glaze(F_, "rust-run", "bow-b-post-inner", [(0.012, 0.09), (0.04, 0.1), (0.046, 0.16), (0.036, 0.235), (0.022, 0.16)], "burnt-sienna", .68, 5)
    s.glaze(E_, "rust-run", "bow-b-post-inner", [(0.762, 0.09), (0.79, 0.1), (0.798, 0.17), (0.786, 0.24), (0.772, 0.16)], "burnt-sienna", .68, 5)
    s.glaze(F_, "rust-bloom", "bow-b-post-outer", [(1.43, 0.0), (1.47, -0.012), (1.52, 0.0), (1.5, 0.05), (1.48, 0.11), (1.462, 0.05)], "burnt-sienna", .68, 5)
    s.pencil(F_, "pedal-scratch-1", "bow-b-post-inner", [(0.006, 0.17), (0.03, 0.2), (0.056, 0.212)], 5.2)
    s.pencil(F_, "pedal-scratch-2", "bow-b-post-inner", [(0.004, 0.25), (0.032, 0.268), (0.057, 0.3)], 5.2)
    s.pencil(E_, "pedal-scratch-1", "bow-b-post-inner", [(0.752, 0.18), (0.78, 0.2), (0.806, 0.208)], 5.2)
    s.glaze(F_, "sticker", "bow-b-rail", [(0.72, 0.948), (0.8, 0.945), (0.806, 0.99), (0.762, 0.997), (0.716, 0.986)], "neutral-tint-pale", .78, 5)
    s.pencil(F_, "sticker-torn", "bow-b-rail", [(0.716, 0.986), (0.742, 0.966), (0.764, 0.99), (0.79, 0.968), (0.806, 0.99)], 5.2)
    s.glaze(P_, "sticker", "bow-b-rail", [(0.752, 0.72), (0.806, 0.716), (0.808, 0.8), (0.754, 0.806)], "neutral-tint-pale", .78, 5)
    s.pencil(P_, "handlebar-scratch-1", "bow-b-rail", [(0.756, 0.42), (0.78, 0.47), (0.804, 0.5)], 5.2)
    s.pencil(P_, "handlebar-scratch-2", "bow-b-rail", [(0.754, 0.3), (0.782, 0.33), (0.806, 0.385)], 5.2)
    s.pencil(F_, "shackle", "bow-b-post-outer", [(1.53, 0.05), (1.538, 0.02), (1.562, 0.008), (1.584, 0.024), (1.58, 0.062)], 5.2)
    s.pencil(F_, "worn-dip", "path", [(-0.76, -0.004), (-0.5, -0.02), (-0.2, -0.027), (0.0, -0.018)], 1.2)
    s.pencil(P_, "worn-edge-1", "path", [(-1.3, 0.72), (-0.95, 0.84), (-0.6, 0.8), (-0.3, 0.66)], 1.2)
    s.pencil(P_, "worn-edge-2", "path", [(0.3, -0.63), (0.62, -0.8), (0.95, -0.83), (1.3, -0.72)], 1.2)
    s.pencil(P_, "gravel-1", "path", [(-1.3, -1.1), (-1.22, -1.07), (-1.16, -1.1)], 1.2)
    s.pencil(P_, "gravel-2", "path", [(1.0, 1.05), (1.08, 1.1), (1.15, 1.08)], 1.2)
    for n, (x, z) in enumerate(((-0.25, 0.52), (0.36, -0.3), (0.95, -0.56)), 1):
        s.glaze(P_, f"gum-{n}", "path", ring(x, z, [0.023, 0.02, 0.024, 0.021, 0.023, 0.02]), "neutral-tint", .6, 1.25)
    s.glaze(F_, "moss", ROOT, [(-1.616, -0.004), (-1.56, 0.014), (-1.5, -0.002), (-1.55, -0.03)], "sap-green", .72, 1.5)
    s.glaze(P_, "moss", ROOT, [(-0.92, -1.6), (-0.84, -1.614), (-0.79, -1.57), (-0.87, -1.553)], "sap-green", .72, 1.5)
    edge_on(p)


def s100(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-1.5, -0.1), (0.1, -0.11), (1.6, -0.1), (1.78, -0.12), (0.4, -0.155), (-1.2, -0.146)])
    s.ground(F_, "ground", ROOT, [(-1.4, -0.1), (0.0, -0.11), (1.5, -0.1), (1.8, -0.123), (0.5, -0.156), (-1.1, -0.144)])
    s.ground(P_, "ground", ROOT, [(1.6, -0.6), (1.76, -0.9), (1.78, -1.54), (1.5, -1.71), (0.1, -1.73), (0.4, -1.57), (1.47, -1.54), (1.62, -1.2)])
    path = [(-1.6, -1.5, K), (0.2, -1.508), (1.6, -1.5, K), (1.61, 0.1), (1.6, 1.5, K), (-0.1, 1.51), (-1.6, 1.5, K), (-1.608, -0.2)]
    s.wash(P_, "path", "path", path, "yellow-ochre-pale", .9, 1, hatch="granulation")
    s.wash(E_, "path", "path", [(-1.6, 0.0, K), (0.1, 0.004), (1.6, 0.0, K), (1.6, -0.1, K), (-0.2, -0.105), (-1.6, -0.1, K)], "yellow-ochre-pale", .9, 1, hatch="granulation")
    s.wash(F_, "path", "path", [(-1.5, 0.0, K), (-0.1, -0.003), (1.5, 0.0, K), (1.5, -0.1, K), (0.2, -0.096), (-1.5, -0.1, K)], "yellow-ochre-pale", .9, 1, hatch="granulation")
    plate(p, "path", "path", "gravel", [(q[1], q[0], *q[2:]) for q in path], "zx", -0.1, 0.0, role="body")
    worn = [(-1.5, 0.64), (-0.8, 0.82), (-0.2, 0.55), (0.45, 0.0), (0.9, -0.17), (1.5, 0.0), (1.5, -0.62), (0.8, -0.81), (0.2, -0.54), (-0.45, 0.02), (-0.9, 0.18), (-1.5, 0.0)]
    s.glaze(P_, "worn-line", "path", worn, "yellow-ochre", .8, 1.1)
    plate(p, "worn-line", "path", "worn", [(q[1], q[0]) for q in worn], "zx", -0.004, 0.005)
    s.glaze(E_, "worn-line", "path", [(-1.46, -0.004), (0.1, -0.006), (1.47, -0.004), (1.4, -0.04), (-1.4, -0.042)], "yellow-ochre", .8, 1.1)
    for name, x, z in FOOTINGS:
        footing(p, name, x, z, [(0.003, -0.5, 0, 0.144, 0.146, 5), (-0.004, -0.24, 0, 0.152, 0.151, 5), (0, 0.005, 0, 0.148, 0.149, 5)], "granulation")
        shade = [(x + 0.02, -0.465), (x + 0.136, -0.47, K), (x + 0.138, -0.15), (x + 0.09, -0.36)]
        plate(p, f"footing-shade-{name}", ROOT, "stone2", shade, "xy", z - 0.156, z + 0.156)
        if "inner" in name: s.glaze(E_, f"footing-shade-{name}", ROOT, shade, "neutral-tint", .7, 1.4)
        s.glaze(F_, f"footing-shade-{name}", ROOT, [(z + 0.025, -0.462), (z + 0.137, -0.468, K), (z + 0.139, -0.17), (z + 0.095, -0.35)], "neutral-tint", .7, 1.4)
    for k, x, z, way in BOWS:
        tube(p, f"bow-{k}-hoop-veil", f"bow-{k}-rail", "white", 2.9, bow(k, [(0.0, 0.82), (0.075, 0.953), (0.72, 0.967), (1.37, 0.95), (1.44, 0.82)]), 0.029, line=False, solid=False, views=(P_,))
        tube(p, f"bow-{k}-hoop", f"bow-{k}-rail", "white", 3, bow(k, [(0.0, 0.0), (0.0, 0.82), (0.011, 0.878), (0.044, 0.926), (0.093, 0.959), (0.15, 0.971), (0.72, 0.968), (1.29, 0.97), (1.347, 0.959), (1.396, 0.926), (1.429, 0.878), (1.44, 0.82), (1.44, 0.0)]), 0.03)
        for end, at in (("outer", 0.0), ("inner", 1.44)):
            bone = f"bow-{k}-post-{end}"
            tube(p, f"bow-{k}-spigot-{end}", bone, "spigot", 0.6, bow(k, [(at, -0.4), (at, 0.0)]), 0.028, line=False)
            tube(p, f"bow-{k}-rust-{end}", bone, "rust", 3.2, bow(k, [(at, 0.0), (at, 0.09)]), 0.034, line=False)
            tube(p, f"bow-{k}-red-{end}", bone, "red", 3.2, bow(k, [(at, 0.33), (at, 0.58)]), 0.032, line=False)
        tube(p, f"bow-{k}-scuff-post", f"bow-{k}-post-inner", "zinc", 3.2, bow(k, [(1.44, 0.09), (1.44, 0.32)]), 0.032, line=False)
        tube(p, f"bow-{k}-bend-red", f"bow-{k}-rail", "red", 3.2, bow(k, [(0.0, 0.82), (0.011, 0.878), (0.044, 0.926), (0.093, 0.959), (0.15, 0.971)]), 0.032, line=False)
        tube(p, f"bow-{k}-bend-scuff", f"bow-{k}-rail", "zinc", 3.2, bow(k, [(1.29, 0.97), (1.347, 0.959), (1.396, 0.926), (1.429, 0.878), (1.44, 0.82)]), 0.032, line=False)
        tube(p, f"bow-{k}-top-red", f"bow-{k}-rail", "red", 3.2, bow(k, [(0.53, 0.969), (0.72, 0.967), (0.91, 0.968)]), 0.032, line=False)
        for n, (low, high) in enumerate(((0.18, 0.5), (0.94, 1.26)), 1):
            tube(p, f"bow-{k}-rail-shade-{n}", f"bow-{k}-rail", "shade", 3.4, bow(k, [(low, 0.96, 0.009), (low + 0.07, 0.954, 0.015), (high - 0.08, 0.953, 0.016), (high, 0.959, 0.01)]), (0.015, 0.016, 0.016, 0.014), line=False)
        side = 0.025 if k == "a" else -0.002
        knee = [(0.03, 0.5, 0), (0.7, 0.503, side), (1.41, 0.5, 0)]
        tube(p, f"bow-{k}-knee-veil", f"bow-{k}-knee", "white", 2.4, bow(k, knee), 0.02, line=False, solid=False, views=(P_,))
        tube(p, f"bow-{k}-knee", f"bow-{k}-knee", "white", 2.5, bow(k, knee), 0.022)
        tube(p, f"bow-{k}-knee-red", f"bow-{k}-knee", "red", 2.6, bow(k, [(0.49, 0.502, side * 0.75), (0.7, 0.503, side), (0.95, 0.502, side * 0.7)]), 0.024, line=False)
        tube(p, f"bow-{k}-lug", f"bow-{k}-post-outer", "zinc", 3.5, bow(k, [(-0.028, 0.06), (-0.078, 0.06)]), 0.02, line=False)
    s.glaze(F_, "rust-run", "bow-b-post-inner", [(0.008, 0.09), (0.05, 0.1), (0.044, 0.26), (0.02, 0.18)], "burnt-sienna", .68, 5)
    s.pencil(F_, "pedal-scratch", "bow-b-post-inner", [(0.0, 0.16), (0.03, 0.22), (0.06, 0.29)], 5.2)
    s.pencil(P_, "worn-edge", "path", [(-1.2, 0.76), (-0.8, 0.85), (-0.4, 0.7)], 1.2)
    s.pencil(P_, "handlebar-scratch", "bow-b-rail", [(0.75, 0.4), (0.78, 0.47), (0.81, 0.52)], 5.2)
    s.glaze(F_, "moss", ROOT, [(-1.62, -0.006), (-1.55, 0.02), (-1.48, -0.004), (-1.55, -0.04)], "sap-green", .72, 1.5)
    edge_on(p)


def s200(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-0.58, -0.108, K), (0.1, -0.114), (0.6, -0.108, K), (0.54, -0.165, K), (0.0, -0.176), (-0.46, -0.164, K)])
    s.ground(F_, "ground", ROOT, [(0.22, -0.108, K), (0.75, -0.114), (1.29, -0.108, K), (1.23, -0.165, K), (0.7, -0.176), (0.33, -0.164, K)])
    s.ground(P_, "ground", ROOT, [(1.61, -0.6), (1.72, -0.95), (1.73, -1.55), (1.45, -1.66), (0.5, -1.65), (0.8, -1.56), (1.55, -1.53)])
    path = [(-1.6, -1.5, K), (0.1, -1.512), (1.6, -1.5, K), (1.612, 0.0), (1.6, 1.5, K), (0.0, 1.514), (-1.6, 1.5, K), (-1.61, 0.1)]
    s.wash(P_, "path", "path", path, "yellow-ochre-pale", .9, 1)
    s.wash(E_, "path", "path", [(-1.6, 0.0, K), (0.0, 0.006), (1.6, 0.0, K), (1.6, -0.1, K), (0.1, -0.108), (-1.6, -0.1, K)], "yellow-ochre-pale", .9, 1)
    s.wash(F_, "path", "path", [(-1.5, 0.0, K), (0.1, 0.005), (1.5, 0.0, K), (1.5, -0.1, K), (-0.1, -0.107), (-1.5, -0.1, K)], "yellow-ochre-pale", .9, 1)
    plate(p, "path", "path", "gravel", [(q[1], q[0], *q[2:]) for q in path], "zx", -0.1, 0.0, role="body")
    worn = [(-1.45, 0.62), (-0.75, 0.84), (0.0, 0.3), (0.8, -0.2), (1.45, 0.0), (1.45, -0.6), (0.75, -0.84), (0.0, -0.3), (-0.8, 0.2), (-1.45, 0.02)]
    s.glaze(P_, "worn-line", "path", worn, "yellow-ochre", .8, 1.1)
    plate(p, "worn-line", "path", "worn", [(q[1], q[0]) for q in worn], "zx", -0.004, 0.008)
    for name, x, z in FOOTINGS:
        footing(p, name, x, z, [(0.004, -0.5, 0, 0.142, 0.145, 5), (-0.005, -0.2, 0, 0.154, 0.152, 5), (0, 0.006, 0, 0.147, 0.149, 5)])
    for name, x, z in (FOOTINGS[1], FOOTINGS[3]):
        shade = [(x + 0.0, -0.45), (x + 0.132, -0.462, K), (x + 0.134, -0.16), (x + 0.07, -0.33)]
        plate(p, f"footing-shade-{name}", ROOT, "stone2", shade, "xy", z - 0.17, z + 0.17)
        if "inner" in name: s.glaze(E_, f"footing-shade-{name}", ROOT, shade, "neutral-tint", .7, 1.4)
        s.glaze(F_, f"footing-shade-{name}", ROOT, [(z + 0.0, -0.45), (z + 0.134, -0.46, K), (z + 0.136, -0.17), (z + 0.07, -0.32)], "neutral-tint", .7, 1.4)
    for k, x, z, way in BOWS:
        tube(p, f"bow-{k}-hoop-veil", f"bow-{k}-rail", "white", 2.9, bow(k, [(0.0, 0.8), (0.16, 0.97), (1.28, 0.97), (1.44, 0.8)]), 0.029, line=False, solid=False, views=(P_,))
        tube(p, f"bow-{k}-hoop", f"bow-{k}-rail", "white", 3, bow(k, [(0.0, 0.0), (0.0, 0.8), (0.013, 0.865), (0.05, 0.92), (0.105, 0.957), (0.17, 0.97), (0.72, 0.972), (1.27, 0.97), (1.335, 0.957), (1.39, 0.92), (1.427, 0.865), (1.44, 0.8), (1.44, 0.0)]), 0.03)
        tube(p, f"bow-{k}-bend-red", f"bow-{k}-rail", "red", 3.2, bow(k, [(0.0, 0.8), (0.013, 0.865), (0.05, 0.92), (0.105, 0.957), (0.17, 0.97), (0.24, 0.97)]), 0.034, line=False)
        tube(p, f"bow-{k}-top-red", f"bow-{k}-rail", "red", 3.2, bow(k, [(0.5, 0.971), (0.72, 0.972), (0.96, 0.971)]), 0.034, line=False)
        for end, at in (("outer", 0.0), ("inner", 1.44)):
            tube(p, f"bow-{k}-spigot-{end}", f"bow-{k}-post-{end}", "spigot", 0.6, bow(k, [(at, -0.4), (at, 0.0)]), 0.03, line=False)
            tube(p, f"bow-{k}-rust-{end}", f"bow-{k}-post-{end}", "rust", 3.2, bow(k, [(at, 0.0), (at, 0.1)]), 0.036, line=False)
        tube(p, f"bow-{k}-scuff-post", f"bow-{k}-post-inner", "zinc", 3.2, bow(k, [(1.44, 0.1), (1.44, 0.34)]), 0.034, line=False)
        tube(p, f"bow-{k}-knee-veil", f"bow-{k}-knee", "white", 2.4, bow(k, [(0.03, 0.5), (1.41, 0.5)]), 0.028, line=False, solid=False, views=(P_,))
        tube(p, f"bow-{k}-knee", f"bow-{k}-knee", "white", 2.5, bow(k, [(0.03, 0.5), (0.7, 0.506), (1.41, 0.5)]), 0.03)
    s.pencil(P_, "worn-edge", "path", [(-1.2, 0.8), (-0.75, 0.9), (-0.3, 0.6)], 1.2)
    edge_on(p)


def s500(p):
    s = p.s
    s.ground(E_, "ground", ROOT, [(-0.5, -0.125, K), (0.1, -0.13), (0.58, -0.125, K), (0.5, -0.215, K), (0.0, -0.222), (-0.38, -0.21, K)])
    s.ground(F_, "ground", ROOT, [(0.26, -0.125, K), (0.8, -0.13), (1.27, -0.125, K), (1.2, -0.215, K), (0.75, -0.222), (0.36, -0.21, K)])
    s.ground(P_, "ground", ROOT, [(1.62, -0.9), (1.72, -1.15), (1.72, -1.62), (1.2, -1.63), (1.6, -1.52)])
    path = [(-1.6, -1.5, K), (1.6, -1.5, K), (1.625, 0.1), (1.6, 1.5, K), (-1.6, 1.5, K), (-1.62, -0.1)]
    s.wash(P_, "path", "path", path, "yellow-ochre-pale", .9, 1)
    s.wash(E_, "path", "path", [(-1.6, 0.0, K), (0.1, 0.012), (1.6, 0.0, K), (1.6, -0.1, K), (-0.1, -0.115), (-1.6, -0.1, K)], "yellow-ochre-pale", .9, 1)
    s.wash(F_, "path", "path", [(-1.5, 0.0, K), (-0.1, 0.012), (1.5, 0.0, K), (1.5, -0.1, K), (0.1, -0.114), (-1.5, -0.1, K)], "yellow-ochre-pale", .9, 1)
    plate(p, "path", "path", "gravel", [(q[1], q[0], *q[2:]) for q in path], "zx", -0.1, 0.0, role="body")
    worn = [(-1.4, 0.75), (-0.5, 0.75), (0.75, -0.2), (1.4, -0.15), (1.4, -0.75), (0.5, -0.75), (-0.75, 0.2), (-1.4, 0.15)]
    s.glaze(P_, "worn-line", "path", worn, "yellow-ochre", .8, 1.1)
    plate(p, "worn-line", "path", "worn", [(q[1], q[0]) for q in worn], "zx", -0.004, 0.012)
    for name, x, z in FOOTINGS:
        footing(p, name, x, z, [(0.006, -0.5, 0, 0.135, 0.14, 4), (-0.006, -0.2, 0, 0.158, 0.154, 4), (0, 0.01, 0, 0.146, 0.148, 4)])
    pool(p, {f"footing-{name}" for name, _, _ in FOOTINGS})
    for k, x, z, way in BOWS:
        tube(p, f"bow-{k}-hoop-veil", f"bow-{k}-rail", "white", 2.9, bow(k, [(0.0, 0.7), (0.22, 0.925), (1.22, 0.925), (1.44, 0.7)]), 0.072, line=False, solid=False, views=(P_,))
        tube(p, f"bow-{k}-hoop", f"bow-{k}-rail", "blush", 3, bow(k, [(0.0, 0.0), (0.0, 0.7), (0.017, 0.786), (0.066, 0.859), (0.139, 0.908), (0.225, 0.925), (1.215, 0.925), (1.301, 0.908), (1.374, 0.859), (1.423, 0.786), (1.44, 0.7), (1.44, 0.0)]), 0.075, line=False)
        for end, at in (("outer", 0.0), ("inner", 1.44)):
            tube(p, f"bow-{k}-spigot-{end}", f"bow-{k}-post-{end}", "spigot", 0.6, bow(k, [(at, -0.4), (at, 0.0)]), 0.06, line=False)
        tube(p, f"bow-{k}-top-red", f"bow-{k}-rail", "red", 3.2, bow(k, [(0.42, 0.925), (1.02, 0.925)]), 0.081, line=False)
        tube(p, f"bow-{k}-scuff-post", f"bow-{k}-post-inner", "zinc", 3.2, bow(k, [(1.44, 0.04), (1.44, 0.4)]), 0.083, line=False)
        tube(p, f"bow-{k}-knee", f"bow-{k}-knee", "red", 2.5, bow(k, [(0.08, 0.5), (0.72, 0.51), (1.36, 0.5)]), 0.07, line=False)
    edge_on(p)


SHEETS = [
    (50, s50,
     [("Two hoops offset along the path, each one unbroken pencil contour round bare paper; red bands, scuffed zinc and rusty feet are brush touches without a line, short pale neutral strokes lie on the bare paper between the bands, on the side away from the light; the worn line is the second touch of the ochre path.",
       "Zwei entlang des Wegs versetzte Bügel, jeder eine durchgehende Bleistiftkontur um blankes Papier; rote Bänder, gescheuertes Zink und Rostfüsse sind Pinseltupfer ohne Linie, kurze helle neutrale Striche liegen auf dem blanken Papier zwischen den Bändern, auf der lichtabgewandten Seite; "
       "die Trittspur ist der zweite Auftrag der ockerfarbenen Wegedecke."),
      ("Tube 60 mm, knee rail 42 mm, bend radius 150 mm, hoops 1.56 m apart; the shade strokes are 27 mm wide; the knee rail of bow A bows 25 mm sideways.", "Rohr 60 mm, Knieholm 42 mm, Bogenradius 150 mm, Bügel 1,56 m auseinander; die Schattenstriche sind 27 mm breit; der Knieholm von Bügel A ist 25 mm seitlich verbogen."),
      ("The hoop is one tube from foot to foot, the bands lie on it; the side elevation shows the free-end post only; the sleeves are zinc rings on the collars in plan.", "Der Bügel ist ein Rohr von Fuss zu Fuss, die Bänder liegen darauf; die Seitenansicht zeigt nur den Pfosten am freien Ende; die Hülsen sind Zinkringe auf den Kragen im Grundriss."),
      ("Weld seams, padlock body, tube bore, footing bases; the small marks sit on bow B only.", "Schweissnähte, Schlosskörper, Rohrbohrung, Fundamentsohlen; die kleinen Spuren sitzen nur an Bügel B.")],
     [("Each hoop a round white tube bent in one piece, the bands slightly thicker sleeves in alizarin, ultramarine and sienna, short neutral lenses let into the white between the bands, collars as pillows with a neutral plate low on the shadow side, the worn line a thin ochre plate on the path.",
       "Jeder Bügel ein rundes weisses Rohr aus einem Stück gebogen, die Bänder leicht dickere Hülsen in Alizarin, Ultramarin und Siena, kurze neutrale Linsen im Weiss zwischen den Bändern, Kragen als Kissen mit neutraler Platte unten auf der Schattenseite, "
       "die Trittspur eine dünne Ockerplatte auf dem Weg."),
      ("Tubes are true round skins of 18 facets, bands stand 1.5 mm proud, shade strokes 4 mm with ends sunk into the tube, the worn line 4 mm, the collars 4 mm above the path.", "Rohre sind echte runde Häute mit 18 Facetten, Bänder stehen 1,5 mm vor, Schattenstriche 4 mm mit im Rohr versenkten Enden, die Trittspur 4 mm, die Kragen 4 mm über dem Weg."),
      ("The worn line is a raised plate instead of a 25 mm hollow; spigots are plain rods, each sleeve an open zinc ring 8 mm above its collar.", "Die Trittspur ist eine erhabene Platte statt einer 25 mm tiefen Mulde; die Einsteckenden sind glatte Stäbe, jede Hülse ein offener Zinkring 8 mm über ihrem Kragen."),
      ("Scratches, rust runs, sticker, shackle, gum and moss (paint on the paper only).", "Kratzer, Rostläufe, Aufkleber, Bügelschloss, Kaugummi und Moos (nur Farbe auf dem Papier).")]),
    (100, s100,
     [("Both hoops as bare paper in one contour, one red touch on the top rail instead of two, the red bend and the scuffed bend, post bands and rusty feet; two short shade strokes on the white of each top rail only.",
       "Beide Bügel als blankes Papier in einer Kontur, ein roter Tupfer auf dem Holm statt zwei, der rote und der gescheuerte Bogen, Pfostenbänder und Rostfüsse; zwei kurze Schattenstriche nur im Weiss jedes Holms."),
      ("Tube 60 mm (0.6 mm on paper), knee rail 44 mm, shade strokes 32 mm, rusty feet 90 mm high.", "Rohr 60 mm (0,6 mm auf dem Papier), Knieholm 44 mm, Schattenstriche 32 mm, Rostfüsse 90 mm hoch."),
      ("Five bands of the top rail merge to three, the shade of posts and knee rail is left out, the worn line has twelve points.", "Fünf Bänder des Holms werden zu drei, der Schatten an Pfosten und Knieholm entfällt, die Trittspur hat zwölf Punkte."),
      ("Sticker, shackle, gum, second scratches, sleeves.", "Aufkleber, Bügelschloss, Kaugummi, zweite Kratzer, Hülsen.")],
     [("Each hoop one bent white tube with coloured sleeves and two neutral lenses in the white of the top rail; collars with a neutral plate, the path with its ochre worn plate.", "Jeder Bügel ein gebogenes weisses Rohr mit farbigen Hülsen und zwei neutralen Linsen im Weiss des Holms; Kragen mit neutraler Platte, der Weg mit seiner ockerfarbenen Trittplatte."),
      ("Sleeves 2 mm proud, shade lens 5 mm, worn plate 5 mm, collars 5 mm above the path.", "Hülsen 2 mm vorstehend, Schattenlinse 5 mm, Trittplatte 5 mm, Kragen 5 mm über dem Weg."),
      ("The knee rail of bow A is bent through three points only.", "Der Knieholm von Bügel A ist nur über drei Punkte gebogen."),
      ("Rust run, scratches and moss (paint on the paper only).", "Rostlauf, Kratzer und Moos (nur Farbe auf dem Papier).")]),
    (200, s200,
     [("One paper tube per hoop with two alizarin touches, the outer bend and the middle of the top rail, the scuffed free-end post as one pale ultramarine touch, rust as a sienna dot at each foot; one neutral touch on two collars, the worn line across the path.",
       "Ein Papierrohr je Bügel mit zwei Tupfern in Alizarin, dem äusseren Bogen und der Mitte des Holms, der gescheuerte Pfosten am freien Ende als ein Tupfer in hellem Ultramarin, Rost als Sienapunkt an jedem Fuss; ein neutraler Tupfer an zwei Kragen, die Trittspur quer über den Weg."),
      ("Tube and knee rail both painted 60 mm (0.3 mm on paper), the red touches 68 mm, rust dots 100 mm high.", "Rohr und Knieholm beide 60 mm breit gemalt (0,3 mm auf dem Papier), die roten Tupfer 68 mm, Rostpunkte 100 mm hoch."),
      ("Five bands of the rail become red, white, red, white; post bands, the scuffed bend and the bend of the knee rail go; no second wash on the tubes.", "Fünf Bänder des Holms werden zu Rot, Weiss, Rot, Weiss; Pfostenbänder, der gescheuerte Bogen und die Verbiegung des Knieholms entfallen; keine zweite Lavierung auf den Rohren."),
      ("Lock lug, all small marks, moss, granulation.", "Schlosslasche, alle kleinen Spuren, Moos, Granulation.")],
     [("Each hoop a white tube with a red sleeve on the outer bend and one on the middle of the rail, a pale ultramarine sleeve on the free-end post and sienna feet; four collars, two with a neutral plate; path with worn plate.", "Jeder Bügel ein weisses Rohr mit einer roten Hülse am äusseren Bogen und einer in der Mitte des Holms, einer Hülse in hellem Ultramarin am Pfosten des freien Endes und Füssen in Siena; vier Kragen, zwei mit neutraler Platte; Weg mit Trittplatte."),
      ("Red sleeves 4 mm proud, worn plate 8 mm, collars 6 mm above the path, shade plates 20 mm proud.", "Rote Hülsen 4 mm vorstehend, Trittplatte 8 mm, Kragen 6 mm über dem Weg, Schattenplatten 20 mm vorstehend."),
      ("Knee rail as thick as the hoop.", "Knieholm so dick wie der Bügel."),
      ("Ground wash (paint on the paper only).", "Bodenlavierung (nur Farbe auf dem Papier).")]),
    (500, s500,
     [("Only the path carries the pencil; each hoop is one pale alizarin brush line with one full red band on the top rail, the knee rail as the full red drop and the scuffed free end in pale ultramarine; collars are four pale blots, the worn line one ochre S.",
       "Nur der Weg trägt den Bleistift; jeder Bügel ist eine Pinsellinie in hellem Alizarin mit einem vollroten Band auf dem Holm, dem Knieholm als vollem roten Tropfen und dem gescheuerten freien Ende in hellem Ultramarin; die Kragen sind vier helle Flecken, die Trittspur ein ockerfarbenes S."),
      ("Hoops painted 150 mm thick, the smallest wash of this scale (0.3 mm on paper; realistic 120 mm), knee rail 140 mm, scuff 166 mm.", "Bügel 150 mm dick gemalt, die kleinste Lavierung dieses Massstabs (0,3 mm auf dem Papier; realistisch 120 mm), Knieholm 140 mm, Scheuerstelle 166 mm."),
      ("Red and white bands blend into pale red with one full red band per rail; the knee rail is nearly as thick as the hoop.", "Rote und weisse Bänder verfliessen zu hellem Rot mit einem vollroten Band je Holm; der Knieholm ist fast so dick wie der Bügel."),
      ("Rusty feet, lug, bend of the knee rail, every pencil detail.", "Rostfüsse, Lasche, Verbiegung des Knieholms, jedes Bleistiftdetail.")],
     [("Two pale red hoops with a full red band on the rail, a full red knee rail and a pale ultramarine sleeve at the free end, four collar pillows, the path with a raised ochre S.", "Zwei hellrote Bügel mit einem vollroten Band auf dem Holm, vollrotem Knieholm und einer Hülse in hellem Ultramarin am freien Ende, vier Kragenkissen, der Weg mit erhabenem ockerfarbenem S."),
      ("Scuff sleeve 8 mm and red band 6 mm proud, worn plate 12 mm, collars 10 mm above the path.", "Scheuerhülse 8 mm und rotes Band 6 mm vorstehend, Trittplatte 12 mm, Kragen 10 mm über dem Weg."),
      ("Each hoop one round skin from foot to foot; spigots as rods below.", "Jeder Bügel eine runde Haut von Fuss zu Fuss; Einsteckenden als Stäbe darunter."),
      ("Ground wash (paint on the paper only).", "Bodenlavierung (nur Farbe auf dem Papier).")]),
]
for scale, artist, drawn, modelled in SHEETS:
    page = Garden(PATH, scale, INK)
    artist(page)
    keys = ("essence", "proportions", "simplified", "omitted")
    page.write({k: text(*w) for k, w in zip(keys, drawn)}, {k: text(*w) for k, w in zip(keys, modelled)}, NOTES)
