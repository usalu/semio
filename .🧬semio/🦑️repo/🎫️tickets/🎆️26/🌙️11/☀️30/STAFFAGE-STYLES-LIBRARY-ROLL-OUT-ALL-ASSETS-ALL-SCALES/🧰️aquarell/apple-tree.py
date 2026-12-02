"""🍎 Apple tree in aquarell at 1:100, 1:200 and 1:500: scalloped sap-green wash clouds on the foliage bones, deep green and a cool glaze low on the right, ochre sun marks up on the left, alizarin apples, a burnt-sienna trunk, with ever fewer and larger touches. Every number is placed by hand."""
from board import *

PATH = "🌳️vegetation/apple-tree"
LEAF, DEEP, SUN, COOL, BARK, BARK_DEEP, APPLE = "sap-green-pale", "sap-green", "yellow-ochre-pale", "shadow-blue", "burnt-sienna-pale", "burnt-sienna", "alizarin"
WOOD, SUNLEAF, SHADELEAF, FRUIT = "apple-bark", "apple-leaf-sun", "apple-leaf-shade", "apple-fruit"
MARKS = ([1.0, 0.8, 1.06, 0.72, 0.96, 1.1], [0.9, 1.1, 0.76, 1.0, 0.86, 1.05], [1.05, 0.9, 0.74, 1.0, 1.1, 0.8])


def dabs(s, view, name, swatch, tone, z, marks):
    """🖌️ Brush marks: one freehand ring per hand-placed mark (bone, x, y, radius, squash)."""
    for i, (bone, x, y, r_, flat) in enumerate(marks):
        s.glaze(view, f"{name}-{i}", bone, ring(x, y, [r_ * k for k in MARKS[i % 3]], flat, 25 * i), swatch, tone, z)


def apples(s, view, spots, r_):
    for i, (bone, x, y) in enumerate(spots):
        s.glaze(view, f"apple-{i}", bone, ring(x, y, [r_, r_ * 0.93, r_ * 1.05, r_ * 0.96, r_ * 1.03]), APPLE, 0.5, 7)


def crown(s, view, clouds, deep, cool, sun):
    for z, (bone, points) in enumerate(clouds):
        s.wash(view, f"cloud-{bone}", bone, points, LEAF, 0.8, 4 + 0.1 * z)
    dabs(s, view, "sun", SUN, 0.88, 5, sun)
    dabs(s, view, "leafage-deep", DEEP, 0.55, 5.1, deep)
    dabs(s, view, "shadow", COOL, 0.7, 5.2, cool)


def tree_100():
    s = Sheet(PATH, 100)
    s.ground(E_, "ground-wash", "root-plate", [(-1.4, 0.03), (0.0, 0.07), (2.9, 0.0), (3.1, -0.08), (0.0, -0.16), (-1.6, -0.04)])
    s.wash(E_, "limb-w2", "sc-w2a", [(-0.1, 2.05), (-1.08, 3.98), (-0.98, 4.06), (0.02, 2.2)], BARK, 0.75, 1, curve=False)
    s.wash(E_, "limb-e2", "sc-e2a", [(0.0, 2.2), (0.96, 4.3), (1.06, 4.26), (0.12, 2.2)], BARK, 0.75, 1, curve=False)
    s.wash(E_, "limb-w1", "sc-w1a", [(-0.1, 1.45), (-0.75, 1.98), (-1.42, 2.62), (-1.34, 2.76), (-0.68, 2.2), (0.0, 1.72)], BARK, 0.75, 1.5)
    s.wash(E_, "limb-e1", "sc-e1a", [(0.1, 1.5), (0.8, 2.02), (1.55, 2.66), (1.46, 2.82), (0.7, 2.26), (0.0, 1.76)], BARK, 0.75, 1.5)
    s.glaze(E_, "limb-e1-shade", "sc-e1a", [(0.2, 1.62), (0.82, 2.08), (1.48, 2.66), (1.44, 2.72), (0.76, 2.2), (0.16, 1.76)], BARK_DEEP, 0.5, 1.55)
    s.wash(E_, "leader", "ld", [(-0.16, 1.6), (-0.1, 3.2), (0.08, 3.2), (0.16, 1.6)], BARK, 0.75, 2, curve=False)
    s.wash(E_, "trunk", "trunk", [(-0.21, 0.36), (-0.18, 1.0), (-0.2, 1.55), (-0.1, 1.75), (0.1, 1.76), (0.21, 1.56), (0.18, 1.0), (0.21, 0.36)], BARK, 0.75, 2.5)
    s.glaze(E_, "trunk-shade", "trunk", [(0.0, 0.4), (0.18, 0.4), (0.15, 1.0), (0.17, 1.52), (0.08, 1.7), (-0.02, 1.5), (0.04, 1.0)], BARK_DEEP, 0.5, 2.55)
    s.pencil(E_, "bark", "trunk", [(-0.08, 0.5), (-0.1, 0.8), (-0.06, 1.05)], 2.6)
    s.wash(E_, "root-flare", "root-plate", [(-0.63, 0.0, K), (-0.4, 0.07), (-0.25, 0.2), (-0.2, 0.41), (0.2, 0.41), (0.26, 0.2), (0.42, 0.06), (0.61, 0.0, K)], BARK, 0.75, 2.6)
    s.glaze(E_, "root-cool", "root-plate", [(-0.1, 0.03), (0.5, 0.03, K), (0.36, 0.1), (0.22, 0.22), (0.17, 0.38), (0.02, 0.38), (0.06, 0.2)], COOL, 0.7, 2.65)
    crown(s, E_, [
        ("fol-w2", [(-2.75, 4.6), (-2.6, 5.1), (-2.2, 5.3, K), (-2.0, 5.65), (-1.5, 5.9), (-0.6, 5.5), (-0.25, 5.0), (-0.3, 4.4), (-0.7, 4.0), (-1.3, 3.8), (-1.95, 3.76), (-2.5, 4.05)]),
        ("fol-e1", [(0.5, 3.2), (0.6, 3.8), (1.0, 4.2), (1.6, 4.4), (1.95, 4.24, K), (2.4, 4.32), (3.0, 4.0), (3.36, 3.4), (3.28, 2.9), (2.9, 2.68, K), (2.7, 2.44), (2.2, 2.3), (1.85, 2.44, K), (1.5, 2.34), (0.8, 2.6)]),
        ("fol-core-low", [(-1.7, 3.3), (-1.5, 3.85), (-0.2, 4.25), (1.3, 3.95), (1.7, 3.4), (1.5, 2.95), (0.2, 2.78), (-1.1, 2.75)]),
        ("fol-core-up", [(-1.4, 4.4), (-1.2, 4.95), (0.1, 5.3), (1.3, 4.85), (1.42, 4.4), (1.1, 3.98), (-0.4, 3.85)]),
        ("fol-top", [(-1.7, 5.4), (-1.5, 5.9), (-1.15, 6.0, K), (-0.9, 6.24), (-0.35, 6.37), (0.05, 6.28, K), (0.4, 6.36), (1.0, 6.22), (1.25, 5.98, K), (1.6, 5.86), (1.8, 5.45), (1.6, 5.1), (0.3, 5.02), (-1.1, 5.0)]),
        ("fol-w1", [(-3.4, 3.3), (-3.28, 3.8), (-3.0, 3.92, K), (-2.8, 4.2), (-2.2, 4.4), (-1.85, 4.27, K), (-1.5, 4.36), (-1.0, 4.1), (-0.55, 3.7), (-0.5, 3.1), (-0.8, 2.65), (-1.4, 2.36), (-1.75, 2.44, K), (-2.1, 2.28), (-2.7, 2.36), (-3.0, 2.62, K), (-3.3, 2.78)]),
        ("fol-e2", [(0.15, 4.7), (0.25, 5.3), (0.6, 5.8), (0.9, 5.9, K), (1.2, 6.1), (1.75, 6.15), (2.1, 5.9, K), (2.4, 5.8), (2.7, 5.2), (2.68, 4.6), (2.3, 4.05), (1.7, 3.86), (0.8, 3.95), (0.35, 4.25)]),
    ], [("fol-w1", -1.5, 2.85, 0.7, 0.5), ("fol-w1", -2.5, 2.8, 0.5, 0.45), ("fol-e1", 2.3, 2.8, 0.75, 0.5), ("fol-e1", 1.3, 2.8, 0.5, 0.45), ("fol-w2", -1.0, 4.3, 0.6, 0.5), ("fol-e2", 1.9, 4.4, 0.7, 0.5), ("fol-top", 1.0, 5.3, 0.65, 0.45)],
        [("fol-e1", 2.4, 2.58, 0.5, 0.35), ("fol-core-low", 0.1, 2.95, 0.8, 0.2)],
        [("fol-w1", -2.7, 3.75, 0.55, 0.5), ("fol-w2", -2.0, 5.2, 0.5, 0.5), ("fol-top", -0.8, 5.95, 0.6, 0.4), ("fol-e1", 1.3, 3.95, 0.5, 0.4)])
    apples(s, E_, [("fol-w1", -2.9, 2.75), ("fol-w1", -0.9, 3.0), ("fol-e1", 1.3, 2.6), ("fol-e1", 3.05, 3.3), ("fol-core-up", 0.9, 4.4), ("fol-e2", 1.2, 5.6)], 0.06)
    s.pencil(E_, "leaf-arc", "fol-top", [(-0.6, 5.85), (-0.1, 6.02), (0.5, 5.92)], 7.1)

    s.ground(F_, "ground-wash", "root-plate", [(-1.3, 0.03), (0.0, 0.07), (2.8, 0.0), (3.0, -0.08), (0.0, -0.16), (-1.5, -0.04)])
    s.wash(F_, "limb-w2", "sc-w2a", [(-0.05, 2.1), (0.74, 4.0), (0.86, 3.96), (0.1, 2.1)], BARK, 0.75, 1, curve=False)
    s.wash(F_, "limb-e2", "sc-e2a", [(-0.1, 2.3), (-0.8, 4.34), (-0.7, 4.38), (0.04, 2.3)], BARK, 0.75, 1, curve=False)
    s.wash(F_, "leader", "ld", [(-0.15, 1.6), (-0.09, 3.2), (0.09, 3.2), (0.15, 1.6)], BARK, 0.75, 2, curve=False)
    s.wash(F_, "trunk", "trunk", [(-0.21, 0.36), (-0.19, 1.0), (-0.2, 1.55), (-0.1, 1.76), (0.1, 1.75), (0.2, 1.56), (0.19, 1.0), (0.21, 0.36)], BARK, 0.75, 2.5)
    s.glaze(F_, "trunk-shade", "trunk", [(0.0, 0.4), (0.18, 0.4), (0.16, 1.0), (0.17, 1.52), (0.08, 1.7), (-0.02, 1.5), (0.04, 1.0)], BARK_DEEP, 0.5, 2.55)
    s.wash(F_, "root-flare", "root-plate", [(-0.54, 0.0, K), (-0.36, 0.07), (-0.24, 0.2), (-0.2, 0.41), (0.2, 0.41), (0.25, 0.2), (0.4, 0.06), (0.57, 0.0, K)], BARK, 0.75, 2.6)
    s.glaze(F_, "root-cool", "root-plate", [(-0.1, 0.03), (0.47, 0.03, K), (0.34, 0.1), (0.21, 0.22), (0.17, 0.38), (0.02, 0.38), (0.06, 0.2)], COOL, 0.7, 2.65)
    crown(s, F_, [
        ("fol-w1", [(-3.05, 3.3), (-2.92, 3.75), (-2.4, 4.2), (-1.5, 4.4), (0.4, 4.35), (1.3, 4.2), (2.0, 3.9), (2.4, 3.4), (2.2, 2.9), (1.6, 2.55), (0.8, 2.4), (-0.6, 2.36), (-1.5, 2.42), (-2.3, 2.56), (-2.9, 2.9)]),
        ("fol-w2", [(-1.9, 4.6), (-1.6, 5.2), (-1.0, 5.6), (-0.2, 5.85), (0.7, 5.95), (1.2, 5.8, K), (1.7, 5.84), (2.4, 5.45), (2.93, 4.85), (2.84, 4.3), (2.2, 3.88), (1.4, 3.72), (-0.4, 3.75), (-1.2, 3.9), (-1.7, 4.2)]),
        ("fol-core-low", [(-1.7, 3.3), (-1.4, 3.9), (0.1, 4.25), (1.5, 3.85), (1.75, 3.35), (1.4, 2.9), (0.0, 2.75), (-1.4, 2.9)]),
        ("fol-core-up", [(-1.45, 4.45), (-1.1, 5.0), (0.4, 5.3), (1.4, 4.6), (1.2, 4.05), (-0.3, 3.8), (-1.0, 3.95)]),
        ("fol-top", [(-2.05, 5.4), (-1.84, 5.85), (-1.45, 5.98, K), (-1.2, 6.2), (-0.4, 6.37), (0.0, 6.28, K), (0.4, 6.35), (1.2, 6.22), (1.5, 6.0, K), (1.82, 5.9), (2.05, 5.45), (1.8, 5.1), (0.3, 5.0), (-1.3, 5.0)]),
        ("fol-e1", [(-2.5, 3.3), (-2.2, 3.9), (-1.5, 4.25), (0.3, 4.3), (1.2, 4.4), (1.7, 4.28, K), (2.1, 4.3), (2.82, 3.9), (3.05, 3.35), (2.94, 2.85), (2.6, 2.68, K), (2.35, 2.48), (1.5, 2.3), (1.0, 2.44, K), (0.6, 2.38), (-0.3, 2.32), (-0.8, 2.46, K), (-1.2, 2.42), (-2.0, 2.6), (-2.4, 2.9)]),
        ("fol-e2", [(-2.95, 4.8), (-2.76, 5.35), (-2.35, 5.54, K), (-2.05, 5.86), (-1.2, 6.08), (-0.75, 6.04, K), (-0.3, 6.15), (0.6, 6.0), (1.4, 5.6), (1.9, 5.0), (1.8, 4.4), (1.2, 4.0), (0.4, 3.85), (-1.0, 3.9), (-1.9, 4.04), (-2.6, 4.3)]),
    ], [("fol-e1", 1.6, 2.8, 0.8, 0.45), ("fol-e1", 2.6, 3.15, 0.4, 0.7), ("fol-e1", 0.2, 2.75, 0.6, 0.4), ("fol-e1", -1.2, 2.8, 0.55, 0.4), ("fol-e2", 0.9, 4.35, 0.7, 0.45), ("fol-w2", 2.3, 4.4, 0.5, 0.5), ("fol-top", 1.1, 5.3, 0.65, 0.4)],
        [("fol-e1", 1.8, 2.58, 0.55, 0.3), ("fol-e1", -0.6, 2.56, 0.45, 0.3)],
        [("fol-e1", -1.8, 3.8, 0.55, 0.45), ("fol-e2", -2.2, 5.3, 0.55, 0.5), ("fol-top", -1.0, 5.95, 0.6, 0.4), ("fol-e1", 0.6, 4.0, 0.5, 0.4)])
    apples(s, F_, [("fol-e1", -2.6, 2.95), ("fol-e1", -0.5, 2.55), ("fol-e1", 0.9, 2.6), ("fol-e1", 2.8, 3.4), ("fol-e2", -1.2, 4.2), ("fol-top", 0.3, 5.3)], 0.06)
    s.pencil(F_, "leaf-arc", "fol-top", [(-0.7, 5.85), (-0.1, 6.02), (0.6, 5.9)], 7.1)

    s.ground(P_, "ground-wash", "root-plate", [(-1.5, -3.2), (0.0, -3.5), (1.6, -3.4), (2.8, -2.7), (3.6, -1.5), (3.85, 0.0), (3.6, 1.2), (3.45, 0.0), (3.0, -1.6), (2.2, -2.6), (1.0, -3.05), (-0.4, -3.1)])
    crown(s, P_, [
        ("fol-w1", [(-3.4, -0.3), (-3.3, 0.65), (-3.0, 1.0, K), (-2.92, 1.5), (-2.3, 2.32), (-1.9, 2.42, K), (-1.5, 2.83), (-0.6, 2.7), (0.2, 2.2), (0.5, 1.2), (0.45, 0.0), (0.4, -1.2), (0.0, -2.2), (-0.7, -2.82), (-1.15, -2.74, K), (-1.5, -2.98), (-2.3, -2.62), (-2.6, -2.2, K), (-2.92, -1.9), (-3.3, -1.1)]),
        ("fol-e1", [(-0.6, 0.2), (-0.5, 1.3), (-0.1, 2.3), (0.6, 2.9), (1.1, 2.84, K), (1.5, 3.06), (2.3, 2.72), (2.6, 2.3, K), (2.92, 2.0), (3.3, 1.1), (3.36, 0.2), (3.26, -0.8), (2.95, -1.2, K), (2.8, -1.72), (2.2, -2.42), (1.8, -2.5, K), (1.4, -2.83), (0.5, -2.7), (-0.2, -2.0), (-0.5, -1.0)]),
        ("fol-core-low", [(-2.1, 0.0), (-1.5, 1.4), (0.0, 1.8), (1.6, 1.3), (2.15, -0.1), (1.5, -1.6), (0.0, -2.28), (-1.5, -1.6)]),
        ("fol-core-up", [(-1.9, 0.2), (-1.2, 1.6), (0.3, 2.05), (1.6, 1.2), (1.92, -0.2), (1.2, -1.3), (-0.3, -1.6), (-1.5, -1.0)]),
        ("fol-w2", [(-2.8, 1.2), (-2.3, 2.4), (-0.9, 2.95), (0.3, 2.2), (0.72, 1.0), (0.1, -0.3), (-1.2, -0.9), (-2.4, 0.0)]),
        ("fol-e2", [(-1.0, -1.0), (-0.4, 0.3), (0.9, 0.9), (2.2, 0.3), (2.72, -0.9), (2.2, -2.3), (1.0, -2.98), (-0.3, -2.4)]),
        ("fol-top", [(-1.72, -0.2), (-1.2, 1.0), (-0.1, 1.6), (1.1, 1.1), (1.55, -0.2), (0.9, -1.4), (-0.4, -1.9), (-1.4, -1.2)]),
    ], [("fol-w1", -1.2, -2.4, 0.7, 0.6), ("fol-e1", 2.2, -1.9, 0.7, 0.7), ("fol-e1", 2.95, -0.5, 0.35, 1.5), ("fol-e1", 1.2, -2.4, 0.55, 0.6), ("fol-e2", 2.2, -1.0, 0.4, 1.3), ("fol-top", 0.9, -0.8, 0.55, 0.8), ("fol-w2", -0.4, -0.2, 0.5, 0.7)],
        [("fol-e1", 2.5, -1.6, 0.45, 0.8), ("fol-e2", 1.6, -2.4, 0.5, 0.6)],
        [("fol-w1", -2.8, 0.9, 0.45, 1.4), ("fol-w2", -2.1, 1.9, 0.5, 1.0), ("fol-top", -1.1, 0.5, 0.4, 1.3), ("fol-e1", 0.9, 2.6, 0.6, 0.6)])
    apples(s, P_, [("fol-w1", -3.0, -0.6), ("fol-w1", -1.4, -2.5), ("fol-e1", 2.6, 1.9), ("fol-e1", 2.4, -1.9), ("fol-w2", -0.2, 2.1), ("fol-top", 0.6, 0.9)], 0.06)
    s.wash(P_, "stem", "root-plate", ring(0.0, 0.0, [0.19, 0.185, 0.192, 0.188, 0.19, 0.186]), BARK_DEEP, 0.5, 7.2, role="detail")
    s.pencil(P_, "limb-w1", "sc-w1a", [(-0.2, -0.03), (-0.8, -0.1), (-1.38, -0.2)], 7.3)
    s.pencil(P_, "limb-e1", "sc-e1a", [(0.2, 0.03), (0.85, 0.12), (1.5, 0.22)], 7.3)

    lumps = {
        "w1-a": ("fol-w1", (-2.0, 3.3, -0.4), (1.42, 1.02, 2.6)), "w1-b": ("fol-w1", (-1.6, 3.4, 1.0), (1.3, 0.95, 1.85)),
        "e1-a": ("fol-e1", (1.95, 3.35, 0.4), (1.42, 1.05, 2.65)), "e1-b": ("fol-e1", (1.7, 3.3, -1.0), (1.3, 0.95, 1.85)),
        "w2-a": ("fol-w2", (-1.5, 4.8, 1.2), (1.25, 1.05, 1.75)), "w2-b": ("fol-w2", (-1.2, 4.9, 0.2), (1.0, 0.9, 1.2)),
        "e2-a": ("fol-e2", (1.45, 5.0, -1.1), (1.27, 1.15, 1.85)), "e2-b": ("fol-e2", (1.2, 4.9, 0.0), (1.0, 0.95, 1.0)),
        "core-low": ("fol-core-low", (0.0, 3.5, -0.2), (1.75, 0.78, 2.05)), "core-up": ("fol-core-up", (0.0, 4.55, 0.2), (1.42, 0.75, 1.85)),
        "top-a": ("fol-top", (0.0, 5.65, -0.1), (1.75, 0.73, 1.95)), "top-b": ("fol-top", (-0.3, 5.8, 0.6), (1.2, 0.55, 1.2)),
    }
    body = [s.cloud(f"cloud-{name}", bone, SUNLEAF, LEAF, centre, radii, tone=0.7) for name, (bone, centre, radii) in lumps.items()]
    body += [
        s.cloud("deep-e1", "fol-e1", SHADELEAF, DEEP, (2.4, 2.8, -0.6), (0.8, 0.42, 1.0), role="texture", tone=0.45),
        s.cloud("deep-e1-side", "fol-e1", SHADELEAF, DEEP, (3.0, 3.1, 0.3), (0.38, 0.6, 1.2), role="texture", tone=0.45),
        s.cloud("deep-w1", "fol-w1", SHADELEAF, DEEP, (-1.4, 2.75, -1.2), (0.7, 0.4, 0.9), role="texture", tone=0.45),
        s.cloud("deep-e2", "fol-e2", SHADELEAF, DEEP, (1.9, 4.3, -1.8), (0.7, 0.45, 0.9), role="texture", tone=0.45),
        s.cloud("deep-top", "fol-top", SHADELEAF, DEEP, (1.0, 5.2, -0.9), (0.65, 0.4, 0.9), role="texture", tone=0.45),
        s.cloud("cool-e1", "fol-e1", SHADELEAF, COOL, (2.5, 2.6, -1.4), (0.5, 0.3, 0.7), role="texture", tone=0.4),
        s.cloud("cool-core", "fol-core-low", SHADELEAF, COOL, (0.2, 2.85, -1.0), (0.8, 0.2, 0.8), role="texture", tone=0.4),
        s.cloud("sun-w1", "fol-w1", SUNLEAF, SUN, (-2.7, 3.8, 0.9), (0.55, 0.45, 1.2), role="texture", tone=0.9),
        s.cloud("sun-w2", "fol-w2", SUNLEAF, SUN, (-2.0, 5.3, 1.6), (0.5, 0.45, 1.0), role="texture", tone=0.9),
        s.cloud("sun-top", "fol-top", SUNLEAF, SUN, (-0.8, 6.0, 0.6), (0.6, 0.36, 0.9), role="texture", tone=0.9),
    ]
    for i, (name, direction) in enumerate((("w1-a", (-0.6, -0.7, -0.3)), ("w1-b", (0.3, -0.8, 0.5)), ("e1-a", (0.7, -0.4, 0.5)), ("e1-b", (0.2, -0.7, -0.7)), ("e2-a", (0.5, 0.3, -0.8)), ("top-a", (0.4, -0.2, 0.9)))):
        bone, centre, radii = lumps[name]
        body.append(s.cloud(f"apple-{i}", bone, FRUIT, APPLE, rim(centre, radii, direction, 0.01), (0.06, 0.06, 0.06), role="detail", tone=0.4))
    body += [
        lathe("root-flare", "root-plate", WOOD, BARK, [(0, 0), (0, 0.6), (0.07, 0.4), (0.2, 0.26), (0.42, 0.2), (0.42, 0)], [1, 0, 0], [0, 0, 0], tone=0.6),
        soft("trunk", "trunk", WOOD, BARK, [(0, 0, 0, 0.21, 0.21), (0.45, 0.01, 0, 0.19, 0.185), (0.85, -0.01, 0, 0.18, 0.19), (1.2, 0, 0, 0.2, 0.2), (1.4, 0, 0, 0.12, 0.12)], tone=0.6),
        soft("trunk-shade", "trunk", WOOD, BARK_DEEP, [(0.05, -0.075, -0.03, 0.14, 0.14), (0.5, -0.07, -0.03, 0.13, 0.13), (1.15, -0.07, -0.03, 0.13, 0.13), (1.35, -0.03, 0, 0.07, 0.07)], role="texture", tone=0.45),
        stroke("leader", "ld", WOOD, BARK, (0, 0, 0), (1.6, 0, 0), 0.15, 0.09, tone=0.6),
        stroke("limb-w1", "sc-w1a", WOOD, BARK, (0, 0, 0), (1.8, 0, 0), 0.14, 0.08, tone=0.6),
        stroke("limb-e1", "sc-e1a", WOOD, BARK, (0, 0, 0), (1.9, 0, 0), 0.14, 0.08, tone=0.6),
        stroke("limb-w2", "sc-w2a", WOOD, BARK, (0, 0, 0), (2.2, 0, 0), 0.1, 0.06, tone=0.6),
        stroke("limb-e2", "sc-e2a", WOOD, BARK, (0, 0, 0), (2.3, 0, 0), 0.1, 0.06, tone=0.6),
    ]
    s.body(body)
    s.decisions = {
        "essence": text("The tree at half the size: seven sap-green wash clouds, one per foliage bone, with larger scallops, seven deep-green marks and two cool ultramarine glazes low on the right, four ochre sun marks up on the left, six alizarin apples, burnt-sienna trunk, leader and four limbs under the crown. The ultramarine stroke on the ground stays.", "Der Baum in halber Größe: sieben saftgrüne Lavierungswolken, eine je Laubknochen, mit größeren Bögen, sieben tiefgrüne Tupfer und zwei kühle Ultramarinlasuren unten rechts, vier Ocker-Sonnentupfer oben links, sechs Alizarin-Äpfel, Stamm, Leittrieb und vier Äste in gebrannter Siena unter der Krone. Der Ultramarin-Strich am Boden bleibt."),
        "proportions": text("6.40 m high, crown 6.8 m by 6.2 m, trunk 0.4 m thick and clear to 1.6 m. Cloud contours carry 7 to 20 placed points with lifted-brush notches instead of 11 to 27; apples are painted 0.12 m across so they print.", "6,40 m hoch, Krone 6,8 m mal 6,2 m, Stamm 0,4 m dick und astfrei bis 1,6 m. Die Wolkenumrisse tragen 7 bis 20 gesetzte Punkte mit abgesetzten Kerben statt 11 bis 27; die Äpfel sind 0,12 m gross gemalt, damit sie drucken."),
        "simplified": text("The brush marks lose their pale halo: 13 marks in three steps instead of 42; half the fruit; one bark stroke and one leaf arc are the pencil that is left.", "Die Pinseltupfer verlieren ihren hellen Hof: 13 Tupfer in drei Stufen statt 42; die Hälfte der Früchte; ein Rindenstrich und ein Laubbogen sind der verbleibende Bleistift."),
        "omitted": text("Twigs, spurs, single leaves, second bark stroke, two leaf arcs, the limbs in the front view where the trunk hides them.", "Zweige, Fruchtspiesse, einzelne Blätter, zweiter Rindenstrich, zwei Laubbögen, die Äste in der Vorderansicht, wo der Stamm sie verdeckt."),
    }
    s.volume_decisions = {
        "essence": text("Thirty-six soft bodies: twelve pale sap-green lumps in seven clouds on the foliage bones, five deep-green and two cool lumps proud low on the right, three ochre sun lumps up on the left, six apples on the surface, a lathe-turned root flare, the trunk stroke with its sienna shade, leader and four limbs.", "Sechsunddreissig weiche Körper: zwölf helle saftgrüne Ballen in sieben Wolken auf den Laubknochen, fünf tiefgrüne und zwei kühle Ballen, die unten rechts vorstehen, drei Ocker-Sonnenballen oben links, sechs Äpfel auf der Oberfläche, ein gedrehter Wurzelanlauf, der Stammstrich mit seinem Siena-Schatten, Leittrieb und vier Äste."),
        "proportions": text("As the 1:100 drawing; marks proud by 5 to 20 cm, about 1 to 3 % of the crown.", "Wie die Zeichnung 1:100; Tupfer stehen 5 bis 20 cm vor, etwa 1 bis 3 % der Krone."),
        "simplified": text("Two lumps per outer cloud instead of four; limbs are plain capsules.", "Zwei Ballen je äussere Wolke statt vier; Äste sind schlichte Kapseln."),
        "omitted": text("Limb shades, root glaze, twigs; the ground stroke (paint on the paper).", "Astschatten, Wurzellasur, Zweige; der Bodenstrich (Farbe auf dem Papier)."),
    }
    s.write()


def trunk_200(s, view):
    s.wash(view, "leader", "ld", [(-0.15, 1.6), (-0.1, 3.0), (0.1, 3.0), (0.15, 1.6)], BARK, 0.75, 2, curve=False)
    s.wash(view, "trunk", "trunk", [(-0.55, 0.0, K), (-0.26, 0.25), (-0.2, 0.8), (-0.2, 1.55), (-0.1, 1.78), (0.1, 1.78), (0.21, 1.56), (0.19, 0.8), (0.27, 0.25), (0.55, 0.0, K)], BARK, 0.75, 2.5)
    s.glaze(view, "trunk-shade", "trunk", [(0.02, 0.1), (0.4, 0.03, K), (0.24, 0.3), (0.17, 0.9), (0.18, 1.5), (0.08, 1.7), (0.0, 1.2)], BARK_DEEP, 0.5, 2.55)


def tree_200():
    s = Sheet(PATH, 200)
    s.ground(E_, "ground-wash", "root-plate", [(-1.4, 0.04), (0.0, 0.1), (3.0, 0.0), (0.5, -0.22), (-1.6, -0.06)])
    s.wash(E_, "limb-w1", "sc-w1a", [(-0.1, 1.45), (-1.42, 2.62), (-1.32, 2.78), (0.0, 1.74)], BARK, 0.75, 1.5, curve=False)
    s.wash(E_, "limb-e1", "sc-e1a", [(0.1, 1.5), (1.55, 2.66), (1.44, 2.84), (0.0, 1.78)], BARK, 0.75, 1.5, curve=False)
    trunk_200(s, E_)
    crown(s, E_, [
        ("fol-core-low", [(-1.6, 3.3), (-1.0, 4.2), (0.8, 4.2), (1.6, 3.4), (0.9, 2.75), (-0.9, 2.72)]),
        ("fol-top", [(-2.7, 4.7), (-2.3, 5.5), (-1.5, 5.95), (-1.1, 5.85, K), (-0.3, 6.37), (0.6, 6.3), (1.0, 6.0, K), (1.8, 6.1), (2.5, 5.6), (2.7, 4.9), (2.2, 4.2), (0.8, 3.95), (-0.8, 3.9), (-2.2, 4.1)]),
        ("fol-w1", [(-3.4, 3.3), (-3.0, 4.1), (-2.3, 4.5), (-1.9, 4.3, K), (-1.2, 4.9), (-0.4, 4.5), (-0.35, 3.2), (-0.9, 2.5), (-1.7, 2.4, K), (-2.4, 2.3), (-3.2, 2.7)]),
        ("fol-e1", [(0.35, 3.2), (0.5, 4.2), (1.3, 4.7), (1.9, 4.4, K), (2.7, 4.3), (3.36, 3.5), (3.2, 2.8), (2.5, 2.4), (1.8, 2.5, K), (1.1, 2.36), (0.5, 2.7)]),
    ], [("fol-e1", 2.2, 2.9, 0.9, 0.5), ("fol-w1", -1.5, 2.9, 0.7, 0.5)], [("fol-e1", 2.5, 2.6, 0.6, 0.35)], [("fol-top", -1.3, 5.5, 0.8, 0.5)])
    apples(s, E_, [("fol-w1", -2.8, 2.9), ("fol-e1", 1.2, 2.7), ("fol-e1", 3.0, 3.4), ("fol-top", 0.8, 5.2)], 0.09)

    s.ground(F_, "ground-wash", "root-plate", [(-1.3, 0.04), (0.0, 0.1), (2.9, 0.0), (0.5, -0.22), (-1.5, -0.06)])
    trunk_200(s, F_)
    crown(s, F_, [
        ("fol-core-low", [(-1.6, 3.3), (-1.0, 4.2), (0.8, 4.2), (1.7, 3.4), (0.9, 2.75), (-0.9, 2.72)]),
        ("fol-w1", [(-3.0, 3.3), (-2.6, 4.1), (-1.5, 4.5), (0.5, 4.4), (1.9, 4.0), (2.4, 3.4), (2.0, 2.7), (0.8, 2.4), (-0.8, 2.34), (-2.2, 2.5), (-2.9, 2.9)]),
        ("fol-top", [(-2.95, 4.8), (-2.6, 5.5), (-1.7, 5.95), (-1.2, 5.85, K), (-0.4, 6.37), (0.5, 6.3), (1.0, 6.0, K), (1.8, 5.9), (2.6, 5.4), (2.93, 4.8), (2.3, 4.1), (0.8, 3.9), (-0.8, 3.85), (-2.3, 4.1)]),
        ("fol-e1", [(-2.5, 3.3), (-2.0, 4.1), (-0.8, 4.4), (-0.2, 4.25, K), (0.9, 4.5), (2.3, 4.3), (3.05, 3.4), (2.8, 2.7), (1.9, 2.4), (1.2, 2.5, K), (0.3, 2.32), (-1.0, 2.42), (-2.2, 2.7)]),
    ], [("fol-e1", 1.8, 2.85, 0.9, 0.5), ("fol-e1", -0.6, 2.8, 0.7, 0.45)], [("fol-e1", 1.9, 2.6, 0.6, 0.3)], [("fol-top", -1.6, 5.4, 0.8, 0.5)])
    apples(s, F_, [("fol-e1", -2.2, 3.0), ("fol-e1", 0.6, 2.6), ("fol-e1", 2.7, 3.3), ("fol-top", 0.6, 5.2)], 0.09)

    s.ground(P_, "ground-wash", "root-plate", [(-1.5, -3.2), (0.5, -3.5), (2.8, -2.7), (3.85, 0.0), (3.6, 1.2), (3.3, -0.8), (2.2, -2.6), (0.0, -3.1)])
    crown(s, P_, [
        ("fol-core-low", [(-2.0, 0.0), (-1.0, 1.7), (1.0, 1.7), (2.1, 0.0), (1.0, -2.0), (-1.0, -2.0)]),
        ("fol-top", [(-2.6, 0.5), (-1.6, 2.3), (0.2, 2.7), (1.8, 1.4), (2.6, -0.6), (1.6, -2.6), (-0.2, -2.7), (-1.8, -1.6)]),
        ("fol-w1", [(-3.4, -0.3), (-3.1, 1.2), (-2.2, 2.4), (-1.2, 2.85), (0.0, 2.3), (0.45, 0.5), (0.2, -1.6), (-0.7, -2.8), (-1.6, -2.98), (-2.6, -2.3), (-3.2, -1.2)]),
        ("fol-e1", [(-0.5, 0.2), (-0.2, 2.0), (0.7, 2.9), (1.6, 3.06), (2.6, 2.4), (3.2, 1.2), (3.36, 0.0), (3.1, -1.2), (2.4, -2.3), (1.4, -2.83), (0.3, -2.5), (-0.4, -1.2)]),
    ], [("fol-e1", 2.3, -1.8, 0.8, 0.8), ("fol-w1", -1.0, -2.3, 0.7, 0.6)], [("fol-e1", 2.7, -1.0, 0.45, 1.2)], [("fol-top", -1.5, 1.0, 0.6, 1.3)])
    apples(s, P_, [("fol-w1", -2.9, -0.6), ("fol-e1", 2.6, 1.8), ("fol-e1", 1.6, -2.4), ("fol-top", 0.5, 0.8)], 0.09)
    s.wash(P_, "stem", "root-plate", ring(0.0, 0.0, [0.2, 0.19, 0.21, 0.2, 0.19, 0.2]), BARK_DEEP, 0.5, 7.2, role="detail")

    lumps = {
        "west": ("fol-w1", (-1.9, 3.6, -0.1), (1.5, 1.3, 2.9)), "east": ("fol-e1", (1.85, 3.5, 0.1), (1.5, 1.2, 2.95)),
        "core": ("fol-core-low", (0.0, 3.5, 0.0), (1.7, 0.8, 2.0)), "top": ("fol-top", (0.0, 5.15, 0.0), (2.7, 1.22, 2.95)),
    }
    body = [s.cloud(f"cloud-{name}", bone, SUNLEAF, LEAF, centre, radii, tone=0.7) for name, (bone, centre, radii) in lumps.items()]
    body += [
        s.cloud("deep-east", "fol-e1", SHADELEAF, DEEP, (2.2, 2.75, -0.8), (0.9, 0.5, 1.2), role="texture", tone=0.45),
        s.cloud("deep-west", "fol-w1", SHADELEAF, DEEP, (-1.5, 2.75, -1.4), (0.7, 0.45, 1.0), role="texture", tone=0.45),
        s.cloud("cool", "fol-e1", SHADELEAF, COOL, (2.6, 2.6, -1.6), (0.55, 0.3, 0.8), role="texture", tone=0.4),
        s.cloud("sun", "fol-top", SUNLEAF, SUN, (-1.4, 5.9, 1.0), (0.9, 0.42, 1.3), role="texture", tone=0.9),
    ]
    for i, (name, direction) in enumerate((("west", (-0.6, -0.6, -0.4)), ("east", (0.6, -0.5, 0.5)), ("east", (0.3, -0.6, -0.7)), ("top", (0.3, 0.1, 0.9)))):
        bone, centre, radii = lumps[name]
        body.append(s.cloud(f"apple-{i}", bone, FRUIT, APPLE, rim(centre, radii, direction, 0.01), (0.09, 0.09, 0.09), role="detail", tone=0.4))
    body += [
        soft("trunk", "trunk", WOOD, BARK, [(-0.35, 0, 0, 0.5, 0.5), (-0.1, 0, 0, 0.26, 0.26), (0.45, 0, 0, 0.2, 0.2), (1.2, 0, 0, 0.2, 0.2), (1.42, 0, 0, 0.12, 0.12)], caps=True, tone=0.6),
        soft("trunk-shade", "trunk", WOOD, BARK_DEEP, [(-0.3, -0.1, -0.04, 0.38, 0.38), (0.0, -0.08, -0.04, 0.19, 0.19), (1.1, -0.07, -0.03, 0.14, 0.14), (1.35, -0.03, 0, 0.07, 0.07)], role="texture", tone=0.45),
        stroke("leader", "ld", WOOD, BARK, (0, 0, 0), (1.5, 0, 0), 0.15, 0.1, tone=0.6),
        stroke("limb-w1", "sc-w1a", WOOD, BARK, (0, 0, 0), (1.8, 0, 0), 0.14, 0.09, tone=0.6),
        stroke("limb-e1", "sc-e1a", WOOD, BARK, (0, 0, 0), (1.9, 0, 0), 0.14, 0.09, tone=0.6),
    ]
    s.body(body)
    s.decisions = {
        "essence": text("A quarter of the size, 32 mm tall: four big sap-green wash clouds (west, east, core, top) with a few broad scallops, one large deep-green touch low on each side and a single cool ultramarine touch under the east cloud, one ochre sun touch up on the left, four alizarin dots of fruit, a burnt-sienna trunk with its root flare and one shade, the leader and the two lower limbs as strokes. The ground stroke stays.", "Ein Viertel der Größe, 32 mm hoch: vier grosse saftgrüne Lavierungswolken (West, Ost, Kern, Wipfel) mit wenigen breiten Bögen, ein grosser tiefgrüner Tupfer unten auf jeder Seite und ein einziger kühler Ultramarintupfer unter der Ostwolke, ein Ocker-Sonnentupfer oben links, vier Alizarin-Fruchtpunkte, ein Stamm in gebrannter Siena mit Wurzelanlauf und einem Schatten, der Leittrieb und die zwei unteren Äste als Striche. Der Bodenstrich bleibt."),
        "proportions": text("6.40 m high, crown 6.8 m by 6.2 m; cloud contours of 6 to 14 placed points; the apples are painted 0.18 m across (0.9 mm on paper) so they print.", "6,40 m hoch, Krone 6,8 m mal 6,2 m; Wolkenumrisse aus 6 bis 14 gesetzten Punkten; die Äpfel sind 0,18 m gross gemalt (0,9 mm auf dem Papier), damit sie drucken."),
        "simplified": text("Seven clouds become four on the bones fol-w1, fol-e1, fol-core-low and fol-top (the upper side clouds merge into the top); root flare and trunk are one wash; marks in three steps become four touches.", "Aus sieben Wolken werden vier an den Knochen fol-w1, fol-e1, fol-core-low und fol-top (die oberen Seitenwolken gehen im Wipfel auf); Wurzelanlauf und Stamm sind eine Lavierung; die Tupfer in drei Stufen werden zu vier Tupfern."),
        "omitted": text("Upper limbs, limb shade, root glaze, every pencil line, limbs in front and plan.", "Obere Äste, Astschatten, Wurzellasur, jede Bleistiftlinie, Äste in Vorderansicht und Grundriss."),
    }
    s.volume_decisions = {
        "essence": text("Seventeen soft bodies: four pale sap-green lumps, two deep-green and one cool lump proud low on the right, one ochre sun lump up on the left, four apples, the trunk with flare and its sienna shade, leader and two limbs.", "Siebzehn weiche Körper: vier helle saftgrüne Ballen, zwei tiefgrüne und ein kühler Ballen, die unten rechts vorstehen, ein Ocker-Sonnenballen oben links, vier Äpfel, der Stamm mit Anlauf und seinem Siena-Schatten, Leittrieb und zwei Äste."),
        "proportions": text("As the 1:200 drawing; touches proud by 10 to 25 cm.", "Wie die Zeichnung 1:200; Tupfer stehen 10 bis 25 cm vor."),
        "simplified": text("One ellipsoid per cloud; trunk and root flare are one loft.", "Ein Ellipsoid je Wolke; Stamm und Wurzelanlauf sind ein Loft."),
        "omitted": text("Upper limbs; the ground stroke (paint on the paper).", "Obere Äste; der Bodenstrich (Farbe auf dem Papier)."),
    }
    s.write()


def tree_500():
    s = Sheet(PATH, 500)
    trunk = [(-0.5, 0.0, K), (-0.22, 0.4), (-0.2, 2.6), (0.2, 2.6), (0.24, 0.4), (0.5, 0.0, K)]
    s.ground(E_, "ground-wash", "root-plate", [(-1.4, 0.06), (0.5, 0.14), (3.2, 0.0), (0.8, -0.34), (-1.5, -0.1)])
    s.wash(E_, "trunk", "trunk", trunk, BARK, 0.75, 2.5)
    s.wash(E_, "crown", "fol-core-up", [(-3.4, 3.3), (-3.0, 4.3), (-2.55, 4.6, K), (-2.2, 5.5), (-1.3, 6.0), (-0.9, 5.95, K), (0.0, 6.34), (1.2, 6.1), (1.6, 5.85, K), (2.5, 5.5), (3.0, 4.4), (3.36, 3.4), (2.8, 2.6), (1.5, 2.36), (0.6, 2.7, K), (-0.6, 2.66), (-1.5, 2.36), (-2.8, 2.55)], LEAF, 0.8, 4)
    s.glaze(E_, "drop", "fol-core-up", [(0.6, 2.8), (1.6, 2.5), (2.8, 2.7), (3.2, 3.4), (2.6, 3.9), (1.6, 3.3)], DEEP, 0.55, 5.1)
    apples(s, E_, [("fol-core-up", -2.2, 3.0), ("fol-core-up", 0.4, 3.6), ("fol-core-up", 2.0, 4.8)], 0.14)

    s.ground(F_, "ground-wash", "root-plate", [(-1.3, 0.06), (0.5, 0.14), (3.0, 0.0), (0.8, -0.34), (-1.4, -0.1)])
    s.wash(F_, "trunk", "trunk", trunk, BARK, 0.75, 2.5)
    s.wash(F_, "crown", "fol-core-up", [(-3.05, 3.3), (-2.7, 4.5), (-2.35, 4.75, K), (-2.0, 5.6), (-1.1, 6.05), (-0.7, 5.95, K), (0.0, 6.34), (1.2, 6.1), (1.6, 5.85, K), (2.3, 5.5), (2.9, 4.5), (3.05, 3.4), (2.6, 2.6), (1.4, 2.36), (0.5, 2.66, K), (-0.8, 2.36), (-2.4, 2.55)], LEAF, 0.8, 4)
    s.glaze(F_, "drop", "fol-core-up", [(0.5, 2.8), (1.5, 2.5), (2.6, 2.7), (2.9, 3.4), (2.4, 3.9), (1.4, 3.3)], DEEP, 0.55, 5.1)
    apples(s, F_, [("fol-core-up", -2.0, 3.1), ("fol-core-up", 0.2, 3.5), ("fol-core-up", 1.8, 4.9)], 0.14)

    s.ground(P_, "ground-wash", "root-plate", [(-1.0, -3.2), (1.6, -3.5), (3.6, -1.6), (3.9, 0.4), (3.3, -1.0), (2.0, -2.8)])
    s.wash(P_, "crown", "fol-core-up", [(-3.4, -0.2), (-3.1, 1.2), (-2.6, 1.7, K), (-2.0, 2.5), (-1.0, 2.95), (0.0, 2.7, K), (1.0, 3.05), (2.3, 2.6), (3.0, 1.6), (3.36, 0.2), (3.2, -1.0), (2.7, -1.6, K), (2.2, -2.4), (1.2, -2.9), (0.0, -2.7, K), (-1.2, -3.0), (-2.4, -2.5), (-3.1, -1.4)], LEAF, 0.8, 4)
    s.glaze(P_, "drop", "fol-core-up", [(1.0, -2.6), (2.2, -2.2), (3.0, -1.0), (3.1, 0.4), (2.4, -0.6), (1.6, -1.8)], DEEP, 0.55, 5.1)
    apples(s, P_, [("fol-core-up", -2.4, -0.8), ("fol-core-up", 0.6, 1.6), ("fol-core-up", 1.8, -1.4)], 0.14)

    main, top = ((0.0, 4.3, 0.0), (3.38, 1.95, 3.03)), ((0.0, 5.3, 0.0), (2.2, 1.05, 2.3))
    body = [
        s.cloud("crown", "fol-core-up", SUNLEAF, LEAF, *main, tone=0.7),
        s.cloud("crown-top", "fol-core-up", SUNLEAF, LEAF, *top, tone=0.7),
        s.cloud("drop", "fol-core-up", SHADELEAF, DEEP, (2.0, 3.0, -1.2), (1.1, 0.6, 1.3), role="texture", tone=0.45),
        soft("trunk", "trunk", WOOD, BARK, [(-0.35, 0, 0, 0.48, 0.48), (0.05, 0, 0, 0.22, 0.22), (2.3, 0, 0, 0.2, 0.2)], tone=0.6),
    ]
    for i, direction in enumerate(((-0.6, -0.6, -0.4), (0.2, -0.5, 0.8), (0.6, 0.2, -0.7))):
        body.append(s.cloud(f"apple-{i}", "fol-core-up", FRUIT, APPLE, rim(*main, direction, 0.01), (0.14, 0.14, 0.14), role="detail", tone=0.4))
    s.body(body)
    s.decisions = {
        "essence": text("The tree as a blot, 13 mm tall: one scalloped sap-green crown wash, one drop of deep green low on the right, three alizarin dots that say it is a fruit tree, and a burnt-sienna trunk stroke that widens at the foot. The ultramarine dash on the ground stays.", "Der Baum als Fleck, 13 mm hoch: eine gebogte saftgrüne Kronenlavierung, ein Tropfen Tiefgrün unten rechts, drei Alizarinpunkte, die sagen, dass es ein Obstbaum ist, und ein Stammstrich in gebrannter Siena, der am Fuss breiter wird. Der Ultramarin-Strich am Boden bleibt."),
        "proportions": text("6.35 m high, crown 6.8 m by 6.1 m from 2.4 m up; the apples are painted 0.28 m across (0.56 mm on paper), a sign rather than a size.", "6,35 m hoch, Krone 6,8 m mal 6,1 m ab 2,4 m; die Äpfel sind 0,28 m gross gemalt (0,56 mm auf dem Papier), ein Zeichen statt einer Größe."),
        "simplified": text("All seven clouds are one wash on the bone fol-core-up, so a gust sways the whole crown; all marks are one drop; trunk, leader and root flare are one stroke.", "Alle sieben Wolken sind eine Lavierung am Knochen fol-core-up, eine Böe bewegt also die ganze Krone; alle Tupfer sind ein Tropfen; Stamm, Leittrieb und Wurzelanlauf sind ein Strich."),
        "omitted": text("Limbs, sun marks, cool glaze, trunk shade, stem in plan, every pencil line.", "Äste, Sonnentupfer, kühle Lasur, Stammschatten, Stamm im Grundriss, jede Bleistiftlinie."),
    }
    s.volume_decisions = {
        "essence": text("Seven soft bodies: the crown as one big pale sap-green lump with a second one for the top, the deep-green drop proud low on the right, three apples on the surface and the trunk stroke with its flare.", "Sieben weiche Körper: die Krone als ein grosser heller saftgrüner Ballen mit einem zweiten für den Wipfel, der tiefgrüne Tropfen, der unten rechts vorsteht, drei Äpfel auf der Oberfläche und der Stammstrich mit seinem Anlauf."),
        "proportions": text("As the 1:500 drawing; the drop stands half a metre proud of the crown.", "Wie die Zeichnung 1:500; der Tropfen steht einen halben Meter vor der Krone."),
        "simplified": text("Two ellipsoids for the whole crown; one loft for trunk and flare.", "Zwei Ellipsoide für die ganze Krone; ein Loft für Stamm und Anlauf."),
        "omitted": text("Limbs, sun and cool lumps; the ground dash (paint on the paper).", "Äste, Sonnen- und kühle Ballen; der Bodenstrich (Farbe auf dem Papier)."),
    }
    s.write()


tree_100()
tree_200()
tree_500()
