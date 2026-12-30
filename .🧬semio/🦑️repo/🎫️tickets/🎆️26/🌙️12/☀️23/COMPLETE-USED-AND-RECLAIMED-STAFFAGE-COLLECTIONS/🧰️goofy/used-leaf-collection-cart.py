"""🍂 Goofy used leaf collection cart: every number placed by hand (rest-pose metres: ahead, up, left; the gate is ahead, the bent mesh and the rake on the right, −left).

Usage: python3 used-leaf-collection-cart.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-leaf-collection-cart.md
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🪑️objects/used-leaf-collection-cart"
ZINC, MESH, DECK, RUBBER, RED, LEAF, ASH, SPRING = "steel-galvanised", "mesh-galvanised", "plywood-film-faced", "rubber", "steel-red-paint", "leaf-litter", "ash-wood", "spring-steel"


def tubes(k, r, rows):
    for id, p, q in rows:
        k.bar(id, "chassis", "sky", ZINC, p, q, r)
        k.near[id].update(e=0.006, f=0.004, p=0.004)


def uprights(k, tag, bone, r, places, low, high):
    for j, (x, z) in enumerate(places):
        k.bar("wire-%s-v-%d" % (tag, j + 1), bone, "ink", MESH, (x, low, z), (x, high, z), r)


def levels(k, tag, bone, r, heights, a, b):
    for j, y in enumerate(heights):
        k.bar("wire-%s-h-%d" % (tag, j + 1), bone, "ink", MESH, (a[0], y, a[1]), (b[0], y, b[1]), r)


def tines(k, r, foot, tips):
    for j, (x, y) in enumerate(tips):
        k.bar("rake-tine-%d" % (j + 1), "rake", "cherry", SPRING, (-0.635 + x * 0.08, foot, -0.400), (-0.635 + x, y, -0.400), r)


def leaves(k, rows):
    for j, (sw, c, r) in enumerate(rows):
        k.bead("leaf-%d" % (j + 1), "leaves", sw, LEAF, c, r)


def character(k):
    k.pen = 0.10
    k.bar("axle-rod", "axle", "sky", ZINC, (0.0, 0.2, -0.465), (0.0, 0.2, 0.465), 0.018)
    k.wheel("tyre-r", "wheel-r", "ink", RUBBER, (0.0, 0.2, -0.43), 0.2, 0.2, 0.052)
    k.wheel("rim-r", "wheel-r", "cherry", RED, (0.0, 0.2, -0.43), 0.118, 0.118, 0.057)
    k.bead("rim-chip-1", "wheel-r", "cream", RED, (0.052, 0.246, -0.487), (0.026, 0.017, 0.004))
    k.bead("rim-chip-2", "wheel-r", "cream", RED, (-0.062, 0.166, -0.487), (0.015, 0.022, 0.004))
    k.bead("mud", "wheel-r", "shade", RUBBER, (0.108, 0.082, -0.476), (0.036, 0.023, 0.010))
    k.wheel("tyre-l", "wheel-l", "ink", RUBBER, (0.0, 0.2, 0.43), 0.2, 0.2, 0.052)
    k.wheel("rim-l", "wheel-l", "sky", ZINC, (0.0, 0.2, 0.43), 0.118, 0.118, 0.057)
    k.bead("nut-r", "axle", "sunflower", ZINC, (0.0, 0.2, -0.486), (0.030, 0.030, 0.008))
    k.bead("nut-l", "axle", "sunflower", ZINC, (0.0, 0.2, 0.486), (0.030, 0.030, 0.008))
    k.box("deck", "chassis", "shade", DECK, -0.075, 0.292, 0.0, 0.545, 0.010, 0.318)
    tubes(k, 0.022, (
        ("post-rear-r", (-0.635, 0.040, -0.335), (-0.635, 0.978, -0.335)),
        ("post-rear-l", (-0.635, 0.040, 0.335), (-0.635, 0.978, 0.335)),
        ("post-front-r", (0.485, 0.275, -0.335), (0.485, 0.978, -0.335)),
        ("post-front-l", (0.485, 0.275, 0.335), (0.485, 0.978, 0.335)),
        ("rail-top-r", (-0.635, 0.978, -0.335), (0.485, 0.978, -0.335)),
        ("rail-top-l", (-0.635, 0.978, 0.335), (0.485, 0.978, 0.335)),
        ("rail-bottom-r", (-0.635, 0.275, -0.335), (0.485, 0.275, -0.335)),
        ("rail-bottom-l", (-0.635, 0.275, 0.335), (0.485, 0.275, 0.335)),
        ("cross-top-rear", (-0.635, 0.978, -0.335), (-0.635, 0.978, 0.335)),
        ("cross-top-front", (0.485, 0.978, -0.335), (0.485, 0.978, 0.335)),
        ("cross-bottom-rear", (-0.635, 0.275, -0.335), (-0.635, 0.275, 0.335)),
        ("cross-bottom-front", (0.485, 0.275, -0.335), (0.485, 0.275, 0.335)),
        ("handle-arm-r", (-0.635, 0.978, -0.335), (-0.780, 1.020, -0.335)),
        ("handle-arm-l", (-0.635, 0.978, 0.335), (-0.780, 1.020, 0.335)),
        ("handle-bar", (-0.780, 1.020, -0.335), (-0.780, 1.020, 0.335)),
    ))
    k.box("axle-bracket-r", "chassis", "cream", ZINC, 0.0, 0.222, -0.335, 0.034, 0.036, 0.018)
    k.box("axle-bracket-l", "chassis", "cream", ZINC, 0.0, 0.222, 0.335, 0.034, 0.036, 0.018)
    k.bar("skid-r", "chassis", "cream", ZINC, (0.405, 0.246, -0.335), (0.508, 0.245, -0.335), 0.020, 0.022)
    k.bar("skid-l", "chassis", "cream", ZINC, (0.405, 0.246, 0.335), (0.508, 0.245, 0.335), 0.020, 0.022)
    k.box("foot-r", "chassis", "ink", RUBBER, -0.635, 0.018, -0.335, 0.032, 0.018, 0.032)
    k.box("foot-l", "chassis", "ink", RUBBER, -0.635, 0.018, 0.335, 0.032, 0.018, 0.032)
    k.bar("grip-r", "chassis", "ink", RUBBER, (-0.780, 1.020, -0.285), (-0.780, 1.020, -0.080), 0.032, 0.029)
    k.bar("grip-l", "chassis", "ink", RUBBER, (-0.780, 1.020, 0.150), (-0.780, 1.020, 0.285), 0.027, 0.032)
    k.bead("grip-tear", "chassis", "cream", RUBBER, (-0.780, 1.050, -0.160), (0.014, 0.006, 0.040))
    k.bead("rust-leg", "chassis", "cherry", ZINC, (-0.635, 0.110, -0.335), (0.028, 0.050, 0.028))
    k.bead("rust-post", "chassis", "cherry", ZINC, (0.485, 0.895, -0.335), (0.028, 0.055, 0.028))
    k.bead("rust-front", "chassis", "cherry", ZINC, (0.485, 0.340, 0.335), (0.028, 0.045, 0.028))
    uprights(k, "l", "chassis", 0.005, ((-0.48, 0.335), (-0.345, 0.335), (-0.21, 0.335), (-0.075, 0.335), (0.06, 0.335), (0.195, 0.335), (0.33, 0.335)), 0.297, 0.955)
    levels(k, "l", "chassis", 0.005, (0.4275, 0.5625, 0.6975, 0.8325), (-0.615, 0.335), (0.465, 0.335))
    uprights(k, "r", "chassis", 0.005, ((-0.48, -0.335), (-0.345, -0.335), (0.06, -0.335), (0.195, -0.335), (0.33, -0.335)), 0.297, 0.955)
    k.bend("wire-r-torn-1", "chassis", "ink", MESH, [(-0.210, 0.297, -0.330, 0.005), (-0.207, 0.560, -0.312, 0.005), (-0.200, 0.780, -0.308, 0.005), (-0.212, 0.850, -0.330, 0.005), (-0.246, 0.884, -0.352, 0.005), (-0.280, 0.880, -0.362, 0.005)])
    k.bend("wire-r-torn-2", "chassis", "ink", MESH, [(-0.075, 0.297, -0.330, 0.005), (-0.082, 0.540, -0.306, 0.005), (-0.092, 0.745, -0.302, 0.005), (-0.080, 0.830, -0.325, 0.005), (-0.042, 0.872, -0.350, 0.005), (-0.005, 0.866, -0.362, 0.005)])
    k.bend("wire-r-h-1", "chassis", "ink", MESH, [(-0.615, 0.4275, -0.335, 0.005), (-0.280, 0.4275, -0.335, 0.005), (-0.130, 0.4175, -0.310, 0.005), (0.020, 0.4275, -0.335, 0.005), (0.465, 0.4275, -0.335, 0.005)])
    k.bend("wire-r-h-2", "chassis", "ink", MESH, [(-0.615, 0.5625, -0.335, 0.005), (-0.280, 0.5600, -0.335, 0.005), (-0.130, 0.5350, -0.302, 0.005), (0.020, 0.5600, -0.335, 0.005), (0.465, 0.5625, -0.335, 0.005)])
    k.bend("wire-r-h-3", "chassis", "ink", MESH, [(-0.615, 0.6975, -0.335, 0.005), (-0.280, 0.6900, -0.335, 0.005), (-0.130, 0.6450, -0.297, 0.005), (0.020, 0.6900, -0.335, 0.005), (0.465, 0.6975, -0.335, 0.005)])
    k.bend("wire-r-h-4", "chassis", "ink", MESH, [(-0.615, 0.8325, -0.335, 0.005), (-0.320, 0.8250, -0.335, 0.005), (-0.210, 0.7750, -0.312, 0.005), (-0.130, 0.7450, -0.295, 0.005), (-0.050, 0.7750, -0.312, 0.005), (0.050, 0.8250, -0.335, 0.005), (0.465, 0.8325, -0.335, 0.005)])
    uprights(k, "rear", "chassis", 0.005, ((-0.635, -0.2025), (-0.635, -0.0675), (-0.635, 0.0675), (-0.635, 0.2025)), 0.297, 0.955)
    levels(k, "rear", "chassis", 0.005, (0.4275, 0.5625, 0.6975, 0.8325), (-0.635, -0.315), (-0.635, 0.315))
    k.bar("gate-stile-r", "gate", "cream", ZINC, (0.485, 0.322, -0.286), (0.485, 0.932, -0.286), 0.016)
    k.bar("gate-stile-l", "gate", "cream", ZINC, (0.485, 0.322, 0.286), (0.485, 0.932, 0.286), 0.016)
    k.bar("gate-top", "gate", "cream", ZINC, (0.485, 0.932, -0.286), (0.485, 0.932, 0.286), 0.016)
    k.bar("gate-bottom", "gate", "cream", ZINC, (0.485, 0.322, -0.286), (0.485, 0.322, 0.286), 0.016)
    uprights(k, "gate", "gate", 0.005, ((0.485, -0.2025), (0.485, -0.0675), (0.485, 0.0675), (0.485, 0.2025)), 0.335, 0.920)
    levels(k, "gate", "gate", 0.005, (0.4275, 0.5625, 0.6975, 0.8325), (0.485, -0.272), (0.485, 0.272))
    k.box("gate-bolt", "gate", "sky", ZINC, 0.504, 0.335, 0.0, 0.008, 0.044, 0.020)
    k.box("gate-patch", "gate", "cream", MESH, 0.499, 0.500, 0.135, 0.006, 0.078, 0.078)
    k.bar("patch-tie-1", "gate", "ink", MESH, (0.508, 0.452, 0.087), (0.508, 0.548, 0.183), 0.005)
    k.bar("patch-tie-2", "gate", "ink", MESH, (0.508, 0.548, 0.087), (0.508, 0.452, 0.183), 0.005)
    k.egg("heap-rear", "leaves", "sunflower", LEAF, "y", [(0.303, -0.275, 0.285, 0.262), (0.340, -0.275, 0.305, 0.278), (0.450, -0.270, 0.290, 0.268), (0.560, -0.255, 0.240, 0.225), (0.650, -0.245, 0.165, 0.160), (0.700, -0.240, 0.085, 0.085), (0.716, -0.238, 0.014, 0.014)])
    k.egg("heap-front", "leaves", "cherry", LEAF, "y", [(0.303, 0.190, 0.235, 0.255), (0.335, 0.190, 0.252, 0.270), (0.420, 0.185, 0.238, 0.255), (0.510, 0.180, 0.190, 0.205), (0.575, 0.175, 0.120, 0.130), (0.612, 0.172, 0.014, 0.014)], cz=0.010)
    k.egg("heap-lump", "leaves", "sunflower", LEAF, "y", [(0.303, 0.330, 0.100, 0.115), (0.330, 0.330, 0.112, 0.128), (0.390, 0.328, 0.095, 0.110), (0.435, 0.326, 0.045, 0.055), (0.442, 0.326, 0.012, 0.012)], cz=-0.150)
    k.egg("heap-cocoa", "leaves", "shade", LEAF, "y", [(0.303, -0.050, 0.110, 0.100), (0.350, -0.050, 0.128, 0.115), (0.430, -0.052, 0.112, 0.100), (0.490, -0.055, 0.052, 0.050), (0.500, -0.055, 0.012, 0.012)], cz=-0.185)
    k.egg("heap-corner", "leaves", "cherry", LEAF, "y", [(0.303, -0.470, 0.100, 0.130), (0.350, -0.470, 0.118, 0.148), (0.450, -0.462, 0.105, 0.128), (0.530, -0.452, 0.058, 0.070), (0.552, -0.450, 0.014, 0.016)], cz=0.140)
    k.egg("heap-shoulder", "leaves", "sunflower", LEAF, "y", [(0.303, 0.060, 0.125, 0.105), (0.370, 0.060, 0.140, 0.120), (0.480, 0.055, 0.118, 0.098), (0.565, 0.050, 0.060, 0.052), (0.590, 0.048, 0.014, 0.014)], cz=0.180)
    leaves(k, (
        ("cherry", (-0.420, 0.480, -0.222), (0.066, 0.030, 0.030)),
        ("grass", (-0.235, 0.560, -0.215), (0.034, 0.056, 0.030)),
        ("cherry", (-0.340, 0.665, -0.090), (0.058, 0.030, 0.058)),
        ("shade", (-0.170, 0.700, 0.010), (0.050, 0.024, 0.068)),
        ("grass", (-0.360, 0.665, 0.085), (0.062, 0.030, 0.036)),
        ("cherry", (-0.225, 0.600, 0.180), (0.066, 0.036, 0.034)),
        ("sunflower", (0.130, 0.470, -0.212), (0.062, 0.030, 0.030)),
        ("sunflower", (0.200, 0.612, -0.020), (0.064, 0.022, 0.042)),
        ("grass", (0.310, 0.535, 0.050), (0.042, 0.036, 0.060)),
        ("shade", (0.390, 0.440, 0.140), (0.034, 0.040, 0.054)),
        ("grass", (0.310, 0.445, -0.180), (0.046, 0.034, 0.040)),
    ))
    k.bead("caught-leaf", "chassis", "grass", LEAF, (0.262, 0.765, -0.343), (0.044, 0.026, 0.008))
    k.box("rack-cup", "chassis", "cream", ZINC, -0.635, 0.204, -0.396, 0.036, 0.034, 0.036)
    k.bar("rack-clip", "chassis", "cream", ZINC, (-0.635, 0.905, -0.350), (-0.635, 0.905, -0.408), 0.026)
    k.bend("rake-handle", "rake", "shade", ASH, [(-0.635, 0.215, -0.400, 0.019), (-0.640, 0.500, -0.400, 0.019), (-0.650, 0.800, -0.400, 0.019), (-0.650, 1.080, -0.400, 0.019), (-0.638, 1.330, -0.400, 0.019), (-0.635, 1.390, -0.400, 0.019)])
    k.bar("rake-split", "rake", "ink", ASH, (-0.651, 1.080, -0.418), (-0.646, 1.200, -0.418), 0.004)
    tines(k, 0.020, 1.450, ((-0.174, 1.690), (-0.090, 1.732), (0.0, 1.750), (0.090, 1.732), (0.174, 1.690)))
    k.bar("rake-brace", "rake", "sunflower", SPRING, (-0.738, 1.600, -0.421), (-0.532, 1.600, -0.421), 0.015)
    k.bar("rake-ferrule", "rake", "sunflower", SPRING, (-0.635, 1.375, -0.400), (-0.635, 1.470, -0.400), 0.027, 0.033)
    for part in ("rust-leg", "rust-post", "rust-front", "grip-r", "grip-l"):
        k.near[part].update(e=0.02, f=0.02, p=0.02)
    for part in ("rim-r", "rim-l"):
        k.near[part].update(e=0.002, f=-0.01)
    k.near["rack-clip"]["e"] = 0.03
    k.near["grip-tear"]["p"] = 0.03
    k.near["rake-ferrule"].update(e=0.02, f=0.01)
    return (
        text("The character: an open sky-blue cage of fat tubes with a wide ink mesh, and through it a lumpy heap of leaves in yellow, red, cocoa and green; two fat black tyres, a pale gate, a push bar with two black sleeves, and a red rake splaying its five tines high above the corner like a hand.", "Die Figur: ein offener himmelblauer Käfig aus dicken Rohren mit weitem tintenschwarzem Gitter, dahinter ein buckliger Laubhaufen in Gelb, Rot, Kakaobraun und Grün; zwei dicke schwarze Reifen, eine helle Klappe, ein Schiebebügel mit zwei schwarzen Hülsen und ein roter Rechen, der seine fünf Zinken wie eine Hand hoch über der Ecke spreizt."),
        text("Frame tubes 44 mm thick instead of 30 mm, gate tubes 32 mm instead of 20 mm, mesh wires 10 mm at 135 mm instead of 4 mm at 50 mm; rake handle 38 mm instead of 28 mm and bowed by 15 mm, tines 40 mm; the heap 0.41 m high instead of 0.30 m; rims 236 mm across and proud of the tyre. The outer box is the realistic one. The thin pen (0.25 mm contour) is set by hand so that the tubes keep their blue.", "Rahmenrohre 44 mm dick statt 30 mm, Klappenrohre 32 mm statt 20 mm, Gitterdrähte 10 mm im Raster 135 mm statt 4 mm im Raster 50 mm; Rechenstiel 38 mm statt 28 mm und um 15 mm gebogen, Zinken 40 mm; der Haufen 0,41 m hoch statt 0,30 m; Felgen 236 mm gross und über den Reifen vorstehend. Die Hülle ist die realistische. Der dünne Stift (0,25 mm Kontur) ist von Hand gesetzt, damit die Rohre ihr Blau behalten."),
        text("The cage is truly open: only tubes and wires, a cocoa deck as floor, no panel. The heap is six mounds with eleven swollen leaves on its own bone. Traces of use: the bent field on the right with sagging wires and two torn ones curling out, the odd pair of rims (red with chips, plain blue), the pale patch with crossed ties on the gate, three rust collars, the shorter torn sleeve, mud on the tyre, the split bowed rake handle, a leaf caught in the mesh.", "Der Käfig ist wirklich offen: nur Rohre und Drähte, ein kakaobrauner Boden, keine Fläche. Der Haufen besteht aus sechs Hügeln mit elf geschwollenen Blättern auf eigenem Knochen. Gebrauchsspuren: das verbogene Feld rechts mit durchhängenden und zwei abgerissenen, nach aussen gekringelten Drähten, das ungleiche Felgenpaar (rot mit Abplatzern, schlicht blau), der helle Flicken mit gekreuzten Bindedrähten an der Klappe, drei Rostmanschetten, die kürzere zerrissene Hülse, Schlamm am Reifen, der gespaltene krumme Rechenstiel, ein im Gitter hängendes Blatt."),
        text("Two thirds of the mesh wires, half of the tines, the middle cross members under the deck, hinge eyes, valves, wheel bolts, worn film on the deck.", "Zwei Drittel der Gitterdrähte, die Hälfte der Zinken, die mittleren Querträger unter dem Boden, Scharnieraugen, Ventile, Radbolzen, abgenutzter Film des Bodens."),
    )


def toy(k):
    k.pen = 0.075
    k.bar("axle-rod", "axle", "sky", ZINC, (0.0, 0.2, -0.462), (0.0, 0.2, 0.462), 0.022)
    k.wheel("tyre-r", "wheel-r", "ink", RUBBER, (0.0, 0.2, -0.43), 0.2, 0.2, 0.053)
    k.wheel("rim-r", "wheel-r", "cherry", RED, (0.0, 0.2, -0.43), 0.120, 0.120, 0.058)
    k.bead("rim-chip-1", "wheel-r", "cream", RED, (0.058, 0.250, -0.488), (0.034, 0.025, 0.004))
    k.wheel("tyre-l", "wheel-l", "ink", RUBBER, (0.0, 0.2, 0.43), 0.2, 0.2, 0.053)
    k.wheel("rim-l", "wheel-l", "sky", ZINC, (0.0, 0.2, 0.43), 0.120, 0.120, 0.058)
    k.bead("nut-r", "axle", "sunflower", ZINC, (0.0, 0.2, -0.487), (0.036, 0.036, 0.008))
    k.bead("nut-l", "axle", "sunflower", ZINC, (0.0, 0.2, 0.487), (0.036, 0.036, 0.008))
    k.box("deck", "chassis", "shade", DECK, -0.075, 0.290, 0.0, 0.545, 0.012, 0.315)
    tubes(k, 0.026, (
        ("post-rear-r", (-0.635, 0.044, -0.332), (-0.635, 0.974, -0.332)),
        ("post-rear-l", (-0.635, 0.044, 0.332), (-0.635, 0.974, 0.332)),
        ("post-front-r", (0.485, 0.275, -0.332), (0.485, 0.974, -0.332)),
        ("post-front-l", (0.485, 0.275, 0.332), (0.485, 0.974, 0.332)),
        ("rail-top-r", (-0.635, 0.974, -0.332), (0.485, 0.974, -0.332)),
        ("rail-top-l", (-0.635, 0.974, 0.332), (0.485, 0.974, 0.332)),
        ("rail-bottom-r", (-0.635, 0.275, -0.332), (0.485, 0.275, -0.332)),
        ("rail-bottom-l", (-0.635, 0.275, 0.332), (0.485, 0.275, 0.332)),
        ("cross-top-rear", (-0.635, 0.974, -0.332), (-0.635, 0.974, 0.332)),
        ("cross-top-front", (0.485, 0.974, -0.332), (0.485, 0.974, 0.332)),
        ("cross-bottom-front", (0.485, 0.275, -0.332), (0.485, 0.275, 0.332)),
        ("handle-arm-r", (-0.635, 0.974, -0.332), (-0.780, 1.020, -0.332)),
        ("handle-arm-l", (-0.635, 0.974, 0.332), (-0.780, 1.020, 0.332)),
        ("handle-bar", (-0.780, 1.020, -0.332), (-0.780, 1.020, 0.332)),
    ))
    k.bar("skid-r", "chassis", "cream", ZINC, (0.410, 0.244, -0.332), (0.505, 0.248, -0.332), 0.023, 0.025)
    k.bar("skid-l", "chassis", "cream", ZINC, (0.410, 0.244, 0.332), (0.505, 0.248, 0.332), 0.023, 0.025)
    k.box("foot-r", "chassis", "ink", RUBBER, -0.635, 0.020, -0.332, 0.036, 0.020, 0.036)
    k.box("foot-l", "chassis", "ink", RUBBER, -0.635, 0.020, 0.332, 0.036, 0.020, 0.036)
    k.bar("grip-r", "chassis", "ink", RUBBER, (-0.780, 1.020, -0.270), (-0.780, 1.020, -0.090), 0.036)
    k.bar("grip-l", "chassis", "ink", RUBBER, (-0.780, 1.020, 0.165), (-0.780, 1.020, 0.270), 0.032, 0.036)
    k.bead("rust-leg", "chassis", "cherry", ZINC, (-0.635, 0.115, -0.332), (0.033, 0.058, 0.033))
    k.bead("rust-post", "chassis", "cherry", ZINC, (0.485, 0.880, -0.332), (0.033, 0.062, 0.033))
    uprights(k, "l", "chassis", 0.007, ((-0.435, 0.332), (-0.255, 0.332), (-0.075, 0.332), (0.105, 0.332), (0.285, 0.332)), 0.301, 0.948)
    levels(k, "l", "chassis", 0.007, (0.455, 0.625, 0.795), (-0.610, 0.332), (0.460, 0.332))
    uprights(k, "r", "chassis", 0.007, ((-0.435, -0.332), (-0.255, -0.332), (0.105, -0.332), (0.285, -0.332)), 0.301, 0.948)
    k.bend("wire-r-torn-1", "chassis", "ink", MESH, [(-0.075, 0.301, -0.328, 0.007), (-0.082, 0.540, -0.305, 0.007), (-0.092, 0.730, -0.300, 0.007), (-0.076, 0.825, -0.325, 0.007), (-0.030, 0.868, -0.350, 0.007), (0.014, 0.856, -0.362, 0.007)])
    k.bend("wire-r-h-1", "chassis", "ink", MESH, [(-0.610, 0.455, -0.332, 0.007), (-0.255, 0.455, -0.332, 0.007), (-0.090, 0.438, -0.306, 0.007), (0.105, 0.455, -0.332, 0.007), (0.460, 0.455, -0.332, 0.007)])
    k.bend("wire-r-h-2", "chassis", "ink", MESH, [(-0.610, 0.625, -0.332, 0.007), (-0.255, 0.620, -0.332, 0.007), (-0.090, 0.580, -0.300, 0.007), (0.105, 0.620, -0.332, 0.007), (0.460, 0.625, -0.332, 0.007)])
    k.bend("wire-r-h-3", "chassis", "ink", MESH, [(-0.610, 0.795, -0.332, 0.007), (-0.255, 0.785, -0.332, 0.007), (-0.170, 0.735, -0.310, 0.007), (-0.090, 0.710, -0.296, 0.007), (-0.010, 0.735, -0.310, 0.007), (0.105, 0.785, -0.332, 0.007), (0.460, 0.795, -0.332, 0.007)])
    uprights(k, "rear", "chassis", 0.007, ((-0.635, -0.160), (-0.635, 0.000), (-0.635, 0.160)), 0.301, 0.948)
    levels(k, "rear", "chassis", 0.007, (0.455, 0.625, 0.795), (-0.635, -0.308), (-0.635, 0.308))
    k.bar("gate-stile-r", "gate", "cream", ZINC, (0.485, 0.328, -0.278), (0.485, 0.922, -0.278), 0.020)
    k.bar("gate-stile-l", "gate", "cream", ZINC, (0.485, 0.328, 0.278), (0.485, 0.922, 0.278), 0.020)
    k.bar("gate-top", "gate", "cream", ZINC, (0.485, 0.922, -0.278), (0.485, 0.922, 0.278), 0.020)
    k.bar("gate-bottom", "gate", "cream", ZINC, (0.485, 0.328, -0.278), (0.485, 0.328, 0.278), 0.020)
    uprights(k, "gate", "gate", 0.007, ((0.485, -0.160), (0.485, 0.000), (0.485, 0.160)), 0.345, 0.905)
    levels(k, "gate", "gate", 0.007, (0.455, 0.625, 0.795), (0.485, -0.260), (0.485, 0.260))
    k.box("gate-patch", "gate", "cream", MESH, 0.500, 0.535, 0.080, 0.006, 0.088, 0.088)
    k.bar("patch-tie-1", "gate", "ink", MESH, (0.509, 0.485, 0.030), (0.509, 0.585, 0.130), 0.007)
    k.bar("patch-tie-2", "gate", "ink", MESH, (0.509, 0.585, 0.030), (0.509, 0.485, 0.130), 0.007)
    k.egg("heap-rear", "leaves", "sunflower", LEAF, "y", [(0.303, -0.275, 0.285, 0.260), (0.345, -0.275, 0.305, 0.275), (0.460, -0.268, 0.285, 0.262), (0.580, -0.252, 0.225, 0.212), (0.675, -0.242, 0.130, 0.128), (0.718, -0.238, 0.014, 0.014)])
    k.egg("heap-front", "leaves", "cherry", LEAF, "y", [(0.303, 0.190, 0.235, 0.255), (0.340, 0.190, 0.252, 0.268), (0.430, 0.185, 0.232, 0.248), (0.530, 0.178, 0.170, 0.182), (0.598, 0.172, 0.072, 0.080), (0.610, 0.172, 0.014, 0.014)], cz=0.010)
    k.egg("heap-cocoa", "leaves", "shade", LEAF, "y", [(0.303, -0.040, 0.115, 0.100), (0.355, -0.040, 0.135, 0.115), (0.445, -0.042, 0.112, 0.098), (0.505, -0.045, 0.045, 0.045), (0.512, -0.045, 0.012, 0.012)], cz=-0.185)
    k.egg("heap-corner", "leaves", "cherry", LEAF, "y", [(0.303, -0.468, 0.100, 0.130), (0.355, -0.468, 0.120, 0.150), (0.460, -0.460, 0.100, 0.124), (0.540, -0.450, 0.048, 0.060), (0.560, -0.448, 0.014, 0.016)], cz=0.140)
    leaves(k, (
        ("cherry", (-0.390, 0.520, -0.205), (0.076, 0.040, 0.036)),
        ("grass", (-0.225, 0.650, -0.140), (0.048, 0.056, 0.044)),
        ("cherry", (-0.340, 0.690, 0.010), (0.070, 0.032, 0.060)),
        ("shade", (-0.165, 0.660, 0.130), (0.060, 0.040, 0.050)),
        ("sunflower", (0.215, 0.480, -0.200), (0.070, 0.040, 0.036)),
        ("sunflower", (0.175, 0.606, 0.030), (0.074, 0.026, 0.056)),
        ("grass", (0.350, 0.475, 0.110), (0.042, 0.046, 0.066)),
    ))
    k.box("rack-cup", "chassis", "cream", ZINC, -0.635, 0.206, -0.396, 0.040, 0.036, 0.040)
    k.bar("rack-clip", "chassis", "cream", ZINC, (-0.635, 0.890, -0.350), (-0.635, 0.890, -0.408), 0.031)
    k.bend("rake-handle", "rake", "shade", ASH, [(-0.635, 0.220, -0.402, 0.023), (-0.642, 0.560, -0.402, 0.023), (-0.652, 0.900, -0.402, 0.023), (-0.645, 1.220, -0.402, 0.023), (-0.635, 1.380, -0.402, 0.023)])
    k.egg("rake-fan", "rake", "cherry", SPRING, "y", [(1.430, -0.635, 0.040, 0.026), (1.510, -0.635, 0.086, 0.026), (1.610, -0.635, 0.146, 0.026), (1.695, -0.635, 0.194, 0.026), (1.732, -0.635, 0.168, 0.026), (1.758, -0.635, 0.100, 0.024), (1.770, -0.635, 0.030, 0.014)], cz=-0.402)
    k.bar("rake-gap-1", "rake", "ink", SPRING, (-0.672, 1.560, -0.429), (-0.732, 1.722, -0.429), 0.007)
    k.bar("rake-gap-2", "rake", "ink", SPRING, (-0.635, 1.560, -0.429), (-0.635, 1.755, -0.429), 0.007)
    k.bar("rake-gap-3", "rake", "ink", SPRING, (-0.598, 1.560, -0.429), (-0.538, 1.722, -0.429), 0.007)
    k.bar("rake-ferrule", "rake", "sunflower", SPRING, (-0.635, 1.365, -0.402), (-0.635, 1.455, -0.402), 0.031, 0.038)
    for part in ("rust-leg", "rust-post", "grip-r", "grip-l"):
        k.near[part].update(e=0.02, f=0.02, p=0.02)
    for part in ("rim-r", "rim-l"):
        k.near[part].update(e=0.002, f=-0.01)
    k.near["rack-clip"]["e"] = 0.03
    k.near["rake-ferrule"].update(e=0.02, f=0.01)
    return (
        text("The toy: the open blue cage with a coarse ink mesh around a yellow, a red and a cocoa mound of leaves, two fat tyres with one red and one blue rim, the pale gate with its patch, the push bar with two black sleeves, the red fan rake with three ink gaps above the corner.", "Das Spielzeug: der offene blaue Käfig mit grobem Tintengitter um einen gelben, einen roten und einen kakaobraunen Laubhügel, zwei dicke Reifen mit einer roten und einer blauen Felge, die helle Klappe mit Flicken, der Schiebebügel mit zwei schwarzen Hülsen, der rote Fächerrechen mit drei Tintenlücken über der Ecke."),
        text("Frame tubes 52 mm thick, gate tubes 40 mm, mesh wires 14 mm at about 170 mm, rake handle 46 mm, rake fan 52 mm deep, sleeves 72 mm, the patch 176 mm across. The hand-set thin pen draws a 0.19 mm contour.", "Rahmenrohre 52 mm dick, Klappenrohre 40 mm, Gitterdrähte 14 mm im Raster von etwa 170 mm, Rechenstiel 46 mm, Rechenfächer 52 mm tief, Hülsen 72 mm, der Flicken 176 mm gross. Der von Hand gesetzte dünne Stift zeichnet 0,19 mm Kontur."),
        text("Five upright and three level wires per side, three and three at the rear and on the gate; the tines are one fan of four fields; four mounds with seven leaves. Traces of use: the bent field with one torn curling wire, the odd rims with one chip, the patch, two rust collars, the shorter sleeve.", "Fünf stehende und drei liegende Drähte je Seite, drei und drei hinten und an der Klappe; die Zinken sind ein Fächer aus vier Feldern; vier Hügel mit sieben Blättern. Gebrauchsspuren: das verbogene Feld mit einem abgerissenen gekringelten Draht, die ungleichen Felgen mit einem Abplatzer, der Flicken, zwei Rostmanschetten, die kürzere Hülse."),
        text("Axle brackets, drop bolt, rear bottom cross tube, second chip, mud, tear in the sleeve, split in the rake handle, caught leaf, front leaf lump, yellow shoulder, rake brace.", "Achslaschen, Fallriegel, hinteres unteres Querrohr, zweiter Abplatzer, Schlamm, Riss in der Hülse, Spalt im Rechenstiel, hängendes Blatt, vorderer Laubbuckel, gelbe Schulter, Zinkenstrebe."),
    )


def pictogram(k):
    k.pen = 0.055
    k.bar("axle-rod", "axle", "sky", ZINC, (0.0, 0.2, -0.455), (0.0, 0.2, 0.455), 0.030)
    k.wheel("tyre-r", "wheel-r", "ink", RUBBER, (0.0, 0.2, -0.43), 0.2, 0.2, 0.054)
    k.wheel("rim-r", "wheel-r", "cherry", RED, (0.0, 0.2, -0.43), 0.122, 0.122, 0.060)
    k.wheel("tyre-l", "wheel-l", "ink", RUBBER, (0.0, 0.2, 0.43), 0.2, 0.2, 0.054)
    k.wheel("rim-l", "wheel-l", "sky", ZINC, (0.0, 0.2, 0.43), 0.122, 0.122, 0.060)
    k.box("deck", "chassis", "shade", DECK, -0.075, 0.287, 0.0, 0.540, 0.015, 0.305)
    tubes(k, 0.033, (
        ("post-rear-r", (-0.635, 0.033, -0.325), (-0.635, 0.967, -0.325)),
        ("post-rear-l", (-0.635, 0.033, 0.325), (-0.635, 0.967, 0.325)),
        ("post-front-r", (0.485, 0.270, -0.325), (0.485, 0.967, -0.325)),
        ("post-front-l", (0.485, 0.270, 0.325), (0.485, 0.967, 0.325)),
        ("rail-top-r", (-0.635, 0.967, -0.325), (0.485, 0.967, -0.325)),
        ("rail-top-l", (-0.635, 0.967, 0.325), (0.485, 0.967, 0.325)),
        ("rail-bottom-r", (-0.635, 0.270, -0.325), (0.485, 0.270, -0.325)),
        ("rail-bottom-l", (-0.635, 0.270, 0.325), (0.485, 0.270, 0.325)),
        ("cross-top-rear", (-0.635, 0.967, -0.325), (-0.635, 0.967, 0.325)),
        ("cross-top-front", (0.485, 0.967, -0.325), (0.485, 0.967, 0.325)),
        ("cross-bottom-front", (0.485, 0.270, -0.325), (0.485, 0.270, 0.325)),
        ("handle-arm-r", (-0.635, 0.967, -0.325), (-0.780, 1.030, -0.325)),
        ("handle-arm-l", (-0.635, 0.967, 0.325), (-0.780, 1.030, 0.325)),
        ("handle-bar", (-0.780, 1.030, -0.325), (-0.780, 1.030, 0.325)),
    ))
    k.bar("grip-r", "chassis", "ink", RUBBER, (-0.780, 1.030, -0.240), (-0.780, 1.030, -0.110), 0.043)
    k.bar("grip-l", "chassis", "ink", RUBBER, (-0.780, 1.030, 0.180), (-0.780, 1.030, 0.240), 0.043)
    k.bead("rust-leg", "chassis", "cherry", ZINC, (-0.635, 0.115, -0.325), (0.042, 0.075, 0.042))
    uprights(k, "l", "chassis", 0.006, ((-0.355, 0.325), (-0.075, 0.325), (0.205, 0.325)), 0.303, 0.935)
    levels(k, "l", "chassis", 0.006, (0.510, 0.735), (-0.605, 0.325), (0.455, 0.325))
    uprights(k, "r", "chassis", 0.006, ((-0.355, -0.325), (0.205, -0.325)), 0.303, 0.935)
    k.bend("wire-r-torn-1", "chassis", "ink", MESH, [(-0.075, 0.303, -0.322, 0.006), (-0.085, 0.520, -0.302, 0.006), (-0.092, 0.690, -0.298, 0.006), (-0.070, 0.800, -0.325, 0.006), (-0.010, 0.848, -0.350, 0.006), (0.045, 0.826, -0.360, 0.006)])
    k.bend("wire-r-h-1", "chassis", "ink", MESH, [(-0.605, 0.510, -0.325, 0.006), (-0.355, 0.510, -0.325, 0.006), (-0.090, 0.475, -0.300, 0.006), (0.205, 0.510, -0.325, 0.006), (0.455, 0.510, -0.325, 0.006)])
    k.bend("wire-r-h-2", "chassis", "ink", MESH, [(-0.605, 0.735, -0.325, 0.006), (-0.355, 0.735, -0.325, 0.006), (-0.210, 0.675, -0.305, 0.006), (-0.090, 0.645, -0.292, 0.006), (0.030, 0.675, -0.305, 0.006), (0.205, 0.735, -0.325, 0.006), (0.455, 0.735, -0.325, 0.006)])
    uprights(k, "rear", "chassis", 0.006, ((-0.635, 0.000),), 0.303, 0.935)
    levels(k, "rear", "chassis", 0.006, (0.510, 0.735), (-0.635, -0.292), (-0.635, 0.292))
    k.bar("gate-stile-r", "gate", "cream", ZINC, (0.485, 0.340, -0.256), (0.485, 0.900, -0.256), 0.030)
    k.bar("gate-stile-l", "gate", "cream", ZINC, (0.485, 0.340, 0.256), (0.485, 0.900, 0.256), 0.030)
    k.bar("gate-top", "gate", "cream", ZINC, (0.485, 0.900, -0.256), (0.485, 0.900, 0.256), 0.030)
    k.bar("gate-bottom", "gate", "cream", ZINC, (0.485, 0.340, -0.256), (0.485, 0.340, 0.256), 0.030)
    uprights(k, "gate", "gate", 0.006, ((0.485, 0.000),), 0.365, 0.875)
    levels(k, "gate", "gate", 0.006, (0.510, 0.735), (0.485, -0.230), (0.485, 0.230))
    k.box("gate-patch", "gate", "cream", MESH, 0.500, 0.510, 0.110, 0.008, 0.080, 0.080)
    k.egg("heap-rear", "leaves", "sunflower", LEAF, "y", [(0.303, -0.270, 0.280, 0.255), (0.350, -0.270, 0.300, 0.268), (0.490, -0.262, 0.270, 0.248), (0.630, -0.248, 0.175, 0.168), (0.705, -0.240, 0.060, 0.060), (0.718, -0.240, 0.014, 0.014)])
    k.egg("heap-front", "leaves", "cherry", LEAF, "y", [(0.303, 0.190, 0.230, 0.250), (0.345, 0.190, 0.248, 0.262), (0.450, 0.184, 0.220, 0.235), (0.550, 0.176, 0.145, 0.155), (0.600, 0.170, 0.060, 0.065), (0.612, 0.170, 0.014, 0.014)], cz=0.010)
    k.egg("heap-cocoa", "leaves", "shade", LEAF, "y", [(0.303, -0.035, 0.125, 0.105), (0.360, -0.035, 0.148, 0.120), (0.450, -0.038, 0.118, 0.100), (0.520, -0.040, 0.046, 0.044), (0.530, -0.040, 0.012, 0.012)], cz=-0.170)
    leaves(k, (
        ("cherry", (-0.350, 0.590, -0.165), (0.088, 0.054, 0.052)),
        ("grass", (-0.330, 0.655, 0.085), (0.086, 0.052, 0.066)),
        ("sunflower", (0.275, 0.530, 0.070), (0.070, 0.052, 0.084)),
    ))
    k.box("rack-cup", "chassis", "cream", ZINC, -0.635, 0.215, -0.396, 0.048, 0.045, 0.048)
    k.bar("rake-handle", "rake", "shade", ASH, (-0.635, 0.250, -0.405), (-0.635, 1.400, -0.405), 0.032)
    k.egg("rake-fan", "rake", "cherry", SPRING, "y", [(1.430, -0.635, 0.042, 0.036), (1.500, -0.635, 0.080, 0.036), (1.600, -0.635, 0.142, 0.036), (1.690, -0.635, 0.194, 0.036), (1.728, -0.635, 0.170, 0.036), (1.756, -0.635, 0.105, 0.032), (1.770, -0.635, 0.040, 0.014)], cz=-0.405)
    k.bar("rake-gap-1", "rake", "ink", SPRING, (-0.662, 1.560, -0.443), (-0.708, 1.720, -0.443), 0.008)
    k.bar("rake-gap-2", "rake", "ink", SPRING, (-0.608, 1.560, -0.443), (-0.562, 1.720, -0.443), 0.008)
    k.bar("rake-ferrule", "rake", "sunflower", SPRING, (-0.635, 1.350, -0.405), (-0.635, 1.440, -0.405), 0.042, 0.048)
    for part in ("rust-leg", "grip-r", "grip-l"):
        k.near[part].update(e=0.02, f=0.02, p=0.02)
    for part in ("rim-r", "rim-l"):
        k.near[part].update(e=0.002, f=-0.01)
    k.near["rake-ferrule"].update(e=0.02, f=0.01)
    return (
        text("The pictogram: an open blue cage with a few ink wires around a yellow and a red mound, two black tyres with a red and a blue rim, a pale gate, a push bar, a red fan rake on a cocoa stick.", "Das Piktogramm: ein offener blauer Käfig mit wenigen Tintendrähten um einen gelben und einen roten Hügel, zwei schwarze Reifen mit roter und blauer Felge, eine helle Klappe, ein Schiebebügel, ein roter Fächerrechen am kakaobraunen Stiel."),
        text("Frame tubes 66 mm thick (1.5 times the 1:50 tube), gate tubes 60 mm, mesh wires 12 mm at about 0.25 m, rake handle 64 mm, sleeves 86 mm, leaves 0.17 m across. The hand-set thin pen draws a 0.14 mm contour.", "Rahmenrohre 66 mm dick (1,5-mal das Rohr von 1:50), Klappenrohre 60 mm, Gitterdrähte 12 mm im Raster von etwa 0,25 m, Rechenstiel 64 mm, Hülsen 86 mm, Blätter 0,17 m gross. Der von Hand gesetzte dünne Stift zeichnet 0,14 mm Kontur."),
        text("Three upright and two level wires per side, one and two at the rear and on the gate; three mounds with three leaves; the tines are one red fan with two ink gaps. Traces of use: the bent field with its torn curling wire, the odd rims, the patch, one rust collar.", "Drei stehende und zwei liegende Drähte je Seite, einer und zwei hinten und an der Klappe; drei Hügel mit drei Blättern; die Zinken sind ein roter Fächer mit zwei Tintenlücken. Gebrauchsspuren: das verbogene Feld mit dem abgerissenen gekringelten Draht, die ungleichen Felgen, der Flicken, eine Rostmanschette."),
        text("Hub nuts, chips, skids, rubber feet, patch ties, corner mound, rack clip, rake brace.", "Nabenmuttern, Abplatzer, Kufen, Gummifüsse, Bindedrähte des Flickens, Eckhügel, Halteklammer, Zinkenstrebe."),
    )


def confetti(k):
    k.pen = 0.04
    k.bar("axle-rod", "axle", "sky", ZINC, (0.0, 0.2, -0.430), (0.0, 0.2, 0.430), 0.045)
    k.wheel("tyre-r", "wheel-r", "ink", RUBBER, (0.0, 0.2, -0.425), 0.2, 0.2, 0.055)
    k.wheel("rim-r", "wheel-r", "cherry", RED, (0.0, 0.2, -0.425), 0.128, 0.128, 0.063)
    k.wheel("tyre-l", "wheel-l", "ink", RUBBER, (0.0, 0.2, 0.425), 0.2, 0.2, 0.055)
    k.wheel("rim-l", "wheel-l", "sky", ZINC, (0.0, 0.2, 0.425), 0.128, 0.128, 0.063)
    k.box("deck", "chassis", "shade", DECK, -0.075, 0.280, 0.0, 0.530, 0.022, 0.290)
    tubes(k, 0.050, (
        ("post-rear-r", (-0.635, 0.050, -0.310), (-0.635, 0.950, -0.310)),
        ("post-rear-l", (-0.635, 0.050, 0.310), (-0.635, 0.950, 0.310)),
        ("post-front-r", (0.480, 0.270, -0.310), (0.480, 0.950, -0.310)),
        ("post-front-l", (0.480, 0.270, 0.310), (0.480, 0.950, 0.310)),
        ("rail-top-r", (-0.635, 0.950, -0.310), (0.480, 0.950, -0.310)),
        ("rail-top-l", (-0.635, 0.950, 0.310), (0.480, 0.950, 0.310)),
        ("rail-bottom-r", (-0.635, 0.270, -0.310), (0.480, 0.270, -0.310)),
        ("rail-bottom-l", (-0.635, 0.270, 0.310), (0.480, 0.270, 0.310)),
        ("cross-top-rear", (-0.635, 0.950, -0.310), (-0.635, 0.950, 0.310)),
        ("cross-top-front", (0.480, 0.950, -0.310), (0.480, 0.950, 0.310)),
        ("handle-arm-r", (-0.635, 0.950, -0.310), (-0.778, 1.040, -0.310)),
        ("handle-arm-l", (-0.635, 0.950, 0.310), (-0.778, 1.040, 0.310)),
        ("handle-bar", (-0.778, 1.040, -0.310), (-0.778, 1.040, 0.310)),
    ))
    uprights(k, "l", "chassis", 0.012, ((-0.075, 0.310),), 0.320, 0.900)
    k.bend("wire-r-torn-1", "chassis", "ink", MESH, [(-0.075, 0.320, -0.310, 0.012), (-0.085, 0.520, -0.296, 0.012), (-0.080, 0.680, -0.300, 0.012), (-0.030, 0.780, -0.325, 0.012), (0.060, 0.790, -0.345, 0.012)])
    k.bar("gate-stile-r", "gate", "cream", ZINC, (0.480, 0.330, -0.200), (0.480, 0.850, -0.200), 0.050)
    k.bar("gate-stile-l", "gate", "cream", ZINC, (0.480, 0.330, 0.200), (0.480, 0.850, 0.200), 0.050)
    k.bar("gate-bottom", "gate", "cream", ZINC, (0.480, 0.330, -0.200), (0.480, 0.330, 0.200), 0.050)
    k.egg("heap-rear", "leaves", "sunflower", LEAF, "y", [(0.303, -0.260, 0.270, 0.240), (0.360, -0.260, 0.290, 0.255), (0.540, -0.250, 0.245, 0.225), (0.650, -0.244, 0.155, 0.150), (0.705, -0.240, 0.070, 0.070), (0.720, -0.240, 0.014, 0.014)])
    k.egg("heap-front", "leaves", "cherry", LEAF, "y", [(0.303, 0.185, 0.225, 0.240), (0.355, 0.185, 0.240, 0.250), (0.490, 0.178, 0.190, 0.205), (0.575, 0.172, 0.115, 0.125), (0.612, 0.170, 0.050, 0.050), (0.620, 0.170, 0.014, 0.014)], cz=0.010)
    k.bar("rake-handle", "rake", "shade", ASH, (-0.635, 0.225, -0.415), (-0.635, 1.420, -0.415), 0.050)
    k.egg("rake-fan", "rake", "cherry", SPRING, "y", [(1.370, -0.635, 0.062, 0.052), (1.480, -0.635, 0.118, 0.056), (1.600, -0.635, 0.182, 0.056), (1.670, -0.635, 0.194, 0.056), (1.725, -0.635, 0.160, 0.056), (1.760, -0.635, 0.090, 0.050), (1.770, -0.635, 0.030, 0.030)], cz=-0.415)
    k.bar("rake-gap", "rake", "ink", SPRING, (-0.635, 1.580, -0.472), (-0.635, 1.740, -0.472), 0.010)
    for part in ("rim-r", "rim-l"):
        k.near[part].update(e=0.002, f=-0.01)
    return (
        text("The confetti: a blue cage ring holding a yellow and a red leaf mound, two black tyres with a red and a blue rim, a pale gate, a red fan on a cocoa stick sticking up at the corner.", "Das Konfetti: ein blauer Käfigring mit einem gelben und einem roten Laubhügel, zwei schwarze Reifen mit roter und blauer Felge, eine helle Klappe, ein roter Fächer am kakaobraunen Stiel über der Ecke."),
        text("Frame tubes and rake handle 100 mm thick (2.3 times the 1:50 tube), gate tubes 100 mm, the one wire per side 24 mm, rims 256 mm across, the rake fan 112 mm deep: every colour is close to twice the 0.1 mm contour of the thin pen.", "Rahmenrohre und Rechenstiel 100 mm dick (2,3-mal das Rohr von 1:50), Klappenrohre 100 mm, der eine Draht je Seite 24 mm, Felgen 256 mm gross, der Rechenfächer 112 mm tief: jede Farbe misst knapp das Doppelte der 0,1-mm-Kontur des dünnen Stifts."),
        text("The mesh is one upright wire per side, the gate a pale U on its own bone, the rake a stick with a fan split by one ink gap. Traces of use: the torn curling wire on the right and the odd pair of rims.", "Das Gitter ist ein stehender Draht je Seite, die Klappe ein helles U auf eigenem Knochen, der Rechen ein Stiel mit einem Fächer, den eine Tintenlücke teilt. Gebrauchsspuren: der abgerissene gekringelte Draht rechts und das ungleiche Felgenpaar."),
        text("Level wires, rear and gate mesh, patch, single leaves, sleeves, rust, rack cup, ferrule, lower cross tubes.", "Liegende Drähte, Gitter hinten und an der Klappe, Flicken, einzelne Blätter, Hülsen, Rost, Köcher, Zwinge, untere Querrohre."),
    )


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    k.carried()
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-24")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
