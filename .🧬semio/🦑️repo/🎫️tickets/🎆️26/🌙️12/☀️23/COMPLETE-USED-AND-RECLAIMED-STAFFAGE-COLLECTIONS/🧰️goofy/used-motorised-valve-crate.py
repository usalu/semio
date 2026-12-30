"""🎛️ Goofy used motorised valve crate: every number placed by hand (rest-pose metres: ahead, up, left).

Usage: python3 used-motorised-valve-crate.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-motorised-valve-crate.md
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🧱️components/used-motorised-valve-crate"
PALLET, CRATE, WOOL, BRONZE, IRON, STEEL, ABS, CABLE, PIPE, SHELL = "pallet-timber", "crate-timber", "wood-wool", "valve-bronze", "grey-cast-iron", "plated-steel", "actuator-abs", "pvc-cable", "pipe-steel", "mineral-wool-shell"
THREADED, FLANGED = "valves-threaded", "valves-flanged"


def character(k):
    k.pen = 0.10
    for tag, z, rz in (("right", -0.35, 0.05), ("centre", 0.0, 0.0725), ("left", 0.35, 0.05)):
        k.box("bottom-board-" + tag, "pallet", "sunflower", PALLET, 0.6, 0.015, z, 0.6, 0.015, rz)
        for row, x in (("rear", 0.0725), ("mid", 0.6), ("front", 1.1275)):
            k.box("block-%s-%s" % (row, tag), "pallet", "cream", PALLET, x, 0.066, z, 0.0725, 0.038, rz)
    for i, z, rz in ((1, -0.3275, 0.0725), (2, -0.164, 0.05), (3, 0.0, 0.0725), (4, 0.164, 0.05), (5, 0.3275, 0.0725)):
        k.box("deck-board-%d" % i, "pallet", "sunflower", PALLET, 0.6, 0.124, z, 0.6, 0.020, rz)
    k.box("crate-floor", "crate", "shade", CRATE, 0.6, 0.154, 0.0, 0.58, 0.010, 0.38)
    k.box("wood-wool", "crate", "sunflower", WOOL, 0.6, 0.189, 0.0, 0.565, 0.025, 0.365)
    for tag, x, z in (("rear-right", 0.057, -0.343), ("rear-left", 0.057, 0.343), ("front-right", 1.143, -0.343), ("front-left", 1.143, 0.343)):
        k.box("post-" + tag, "crate", "cream", CRATE, x, 0.304, z, 0.025, 0.140, 0.025)
    for i, y in ((1, 0.179), (2, 0.294), (3, 0.409)):
        k.box("slat-right-%d" % i, "crate", "shade", CRATE, 0.6, y, -0.384, 0.6, 0.035, 0.016)
        k.box("slat-left-%d" % i, "crate", "shade", CRATE, 0.6, y, 0.384, 0.6, 0.035, 0.016)
        k.box("slat-rear-%d" % i, "crate", "shade", CRATE, 0.016, y, 0.0, 0.016, 0.035, 0.366)
        k.box("slat-front-%d" % i, "crate", "shade", CRATE, 1.184, y, 0.0, 0.016, 0.035, 0.366)
    for tag, bone, x, ay, half, rr, fr, drop, ct, hy in (
        ("a1", THREADED, 0.14, 0.241, 0.0525, 0.025, 0.033, 0.045, 0.313, 0.425),
        ("a2", THREADED, 0.34, 0.241, 0.0525, 0.025, 0.033, 0.045, 0.313, 0.425),
        ("a3", THREADED, 0.54, 0.244, 0.060, 0.029, 0.038, 0.045, 0.322, 0.432),
        ("hero", "hero", 0.74, 0.244, 0.060, 0.029, 0.038, 0.060, 0.322, 0.432),
    ):
        k.egg(tag + "-run", bone, "cherry", BRONZE, "x", [(x - half, ay, fr * 0.9, fr * 0.9), (x - half + 0.006, ay, fr, fr), (x - half + 0.020, ay, fr, fr), (x - half + 0.028, ay, rr, rr), (x + half - 0.028, ay, rr, rr), (x + half - 0.020, ay, fr, fr), (x + half - 0.006, ay, fr, fr), (x + half, ay, fr * 0.9, fr * 0.9)], cz=0.24)
        k.egg(tag + "-chest", bone, "cherry", BRONZE, "y", [(ay - drop, x, rr, rr), (ay + 0.012, x, rr + 0.004, rr + 0.004), (ct - 0.040, x, fr + 0.008, fr + 0.008), (ct - 0.016, x, fr + 0.004, fr + 0.004), (ct, x, 0.018, 0.018)], cz=0.24)
        if tag == "hero":
            k.bar("hero-post-rear", "hero", "shade", STEEL, (x - 0.034, ct - 0.004, 0.24), (x - 0.034, hy - 0.072, 0.24), 0.0125)
            k.bar("hero-post-front", "hero", "shade", STEEL, (x + 0.034, ct - 0.004, 0.24), (x + 0.034, hy - 0.072, 0.24), 0.0125)
            k.bar("hero-stem", "hero-stem", "cream", STEEL, (x, ct + 0.006, 0.24), (x, hy - 0.070, 0.24), 0.013)
        else:
            k.bar(tag + "-yoke", bone, "shade", STEEL, (x, ct + 0.004, 0.24), (x, hy - 0.069, 0.24), 0.018)
        k.box(tag + "-housing", bone, "cream", ABS, x, hy, 0.24, 0.058, 0.065, 0.048)
        k.bar(tag + "-lever", bone, "ink", STEEL, (x - 0.012, hy + 0.076, 0.26), (x + 0.052, hy + 0.076, 0.26), 0.013, 0.009)
        k.bar(tag + "-cable", bone, "ink", CABLE, (x + 0.020, hy - 0.020, 0.282), (x + 0.030, hy - 0.070, 0.352), 0.010, 0.006)
    for tag, x, ay, half, rr, fr, ct, hy in (
        ("c1", 0.15, 0.249, 0.065, 0.033, 0.042, 0.335, 0.445),
        ("c2", 0.38, 0.249, 0.065, 0.033, 0.042, 0.335, 0.445),
        ("c3", 0.62, 0.259, 0.075, 0.039, 0.050, 0.355, 0.465),
        ("c4", 0.87, 0.259, 0.075, 0.039, 0.050, 0.355, 0.465),
    ):
        k.egg(tag + "-run", THREADED, "sky", IRON, "x", [(x - half, ay, fr * 0.9, fr * 0.9), (x - half + 0.006, ay, fr, fr), (x - half + 0.022, ay, fr, fr), (x - half + 0.030, ay, rr, rr), (x + half - 0.030, ay, rr, rr), (x + half - 0.022, ay, fr, fr), (x + half - 0.006, ay, fr, fr), (x + half, ay, fr * 0.9, fr * 0.9)], cz=-0.24)
        k.egg(tag + "-chest", THREADED, "sky", IRON, "y", [(ay - 0.045, x, rr, rr), (ay + 0.012, x, rr + 0.004, rr + 0.004), (ct - 0.040, x, fr + 0.008, fr + 0.008), (ct - 0.016, x, fr + 0.004, fr + 0.004), (ct, x, 0.020, 0.020)], cz=-0.24)
        k.bar(tag + "-yoke", THREADED, "shade", STEEL, (x, ct + 0.004, -0.24), (x, hy - 0.079, -0.24), 0.020)
        k.box(tag + "-housing", THREADED, "cream", ABS, x, hy, -0.24, 0.070, 0.075, 0.058)
        k.bead(tag + "-indicator", THREADED, "grass", ABS, (x - 0.028, hy + 0.036, -0.2995), (0.020, 0.020, 0.003))
        k.bar(tag + "-lever", THREADED, "ink", STEEL, (x - 0.012, hy + 0.086, -0.22), (x + 0.052, hy + 0.086, -0.22), 0.013, 0.009)
        k.bar(tag + "-cable", THREADED, "ink", CABLE, (x + 0.020, hy - 0.020, -0.292), (x + 0.030, hy - 0.075, -0.354), 0.010, 0.006)
    for id, bone, metal, points in (
        ("a1-hemp-rear", THREADED, BRONZE, ((0.102, 0.267, 0.262, 0.011), (0.102, 0.275, 0.240, 0.014), (0.101, 0.244, 0.205, 0.015), (0.098, 0.234, 0.182, 0.015), (0.091, 0.231, 0.160, 0.014), (0.076, 0.231, 0.148, 0.013), (0.060, 0.231, 0.154, 0.007))),
        ("a1-hemp-front", THREADED, BRONZE, ((0.178, 0.267, 0.218, 0.011), (0.178, 0.275, 0.240, 0.014), (0.179, 0.243, 0.275, 0.015), (0.182, 0.234, 0.298, 0.015), (0.191, 0.231, 0.320, 0.014), (0.207, 0.231, 0.330, 0.013), (0.222, 0.231, 0.322, 0.007))),
        ("a2-hemp-rear", THREADED, BRONZE, ((0.301, 0.266, 0.218, 0.011), (0.301, 0.275, 0.240, 0.014), (0.300, 0.244, 0.275, 0.015), (0.294, 0.234, 0.296, 0.015), (0.281, 0.231, 0.314, 0.014), (0.264, 0.231, 0.317, 0.013), (0.252, 0.231, 0.304, 0.007))),
        ("a2-hemp-front", THREADED, BRONZE, ((0.379, 0.267, 0.263, 0.011), (0.379, 0.275, 0.240, 0.014), (0.380, 0.243, 0.205, 0.015), (0.384, 0.234, 0.181, 0.015), (0.394, 0.231, 0.161, 0.014), (0.411, 0.231, 0.154, 0.013), (0.424, 0.231, 0.165, 0.007))),
        ("a3-hemp-rear", THREADED, BRONZE, ((0.494, 0.272, 0.263, 0.011), (0.494, 0.281, 0.240, 0.014), (0.493, 0.246, 0.203, 0.015), (0.489, 0.235, 0.180, 0.015), (0.479, 0.231, 0.158, 0.014), (0.463, 0.231, 0.147, 0.013), (0.448, 0.231, 0.155, 0.007))),
        ("a3-hemp-front", THREADED, BRONZE, ((0.586, 0.272, 0.217, 0.011), (0.586, 0.281, 0.240, 0.014), (0.587, 0.247, 0.277, 0.015), (0.592, 0.235, 0.300, 0.015), (0.604, 0.231, 0.320, 0.014), (0.621, 0.231, 0.326, 0.013), (0.635, 0.231, 0.314, 0.007))),
        ("hero-hemp-rear", "hero", BRONZE, ((0.694, 0.272, 0.263, 0.011), (0.694, 0.281, 0.240, 0.014), (0.694, 0.246, 0.203, 0.015), (0.692, 0.235, 0.179, 0.015), (0.695, 0.231, 0.156, 0.014), (0.709, 0.231, 0.143, 0.013), (0.726, 0.231, 0.149, 0.007))),
        ("hero-hemp-front", "hero", BRONZE, ((0.786, 0.272, 0.217, 0.011), (0.786, 0.281, 0.240, 0.014), (0.786, 0.247, 0.277, 0.015), (0.789, 0.235, 0.301, 0.015), (0.799, 0.231, 0.322, 0.014), (0.815, 0.231, 0.331, 0.013), (0.830, 0.231, 0.322, 0.007))),
        ("c1-hemp-rear", THREADED, IRON, ((0.099, 0.284, -0.268, 0.011), (0.099, 0.293, -0.240, 0.014), (0.098, 0.254, -0.195, 0.015), (0.094, 0.238, -0.171, 0.015), (0.084, 0.232, -0.151, 0.014), (0.067, 0.231, -0.146, 0.013), (0.054, 0.231, -0.158, 0.007))),
        ("c1-hemp-front", THREADED, IRON, ((0.201, 0.284, -0.212, 0.011), (0.201, 0.293, -0.240, 0.014), (0.203, 0.255, -0.285, 0.015), (0.210, 0.240, -0.308, 0.015), (0.223, 0.234, -0.326, 0.014), (0.240, 0.233, -0.330, 0.013), (0.254, 0.236, -0.318, 0.007))),
        ("c2-hemp-rear", THREADED, IRON, ((0.329, 0.284, -0.212, 0.011), (0.329, 0.293, -0.240, 0.014), (0.327, 0.255, -0.285, 0.015), (0.320, 0.241, -0.309, 0.015), (0.308, 0.235, -0.328, 0.014), (0.291, 0.234, -0.334, 0.013), (0.277, 0.238, -0.324, 0.007))),
        ("c2-hemp-front", THREADED, IRON, ((0.431, 0.284, -0.268, 0.011), (0.431, 0.293, -0.240, 0.014), (0.433, 0.254, -0.195, 0.015), (0.439, 0.238, -0.170, 0.015), (0.451, 0.232, -0.151, 0.014), (0.468, 0.231, -0.147, 0.013), (0.481, 0.231, -0.160, 0.007))),
        ("c3-hemp-rear", THREADED, IRON, ((0.559, 0.300, -0.210, 0.011), (0.559, 0.311, -0.240, 0.014), (0.557, 0.264, -0.292, 0.015), (0.550, 0.244, -0.315, 0.015), (0.537, 0.236, -0.331, 0.014), (0.520, 0.234, -0.334, 0.013), (0.507, 0.238, -0.322, 0.007))),
        ("c3-hemp-front", THREADED, IRON, ((0.681, 0.300, -0.210, 0.011), (0.681, 0.311, -0.240, 0.014), (0.683, 0.265, -0.292, 0.015), (0.691, 0.245, -0.314, 0.015), (0.704, 0.236, -0.330, 0.014), (0.721, 0.235, -0.331, 0.013), (0.734, 0.239, -0.319, 0.007))),
        ("c4-hemp-rear", THREADED, IRON, ((0.809, 0.300, -0.270, 0.011), (0.809, 0.311, -0.240, 0.014), (0.807, 0.264, -0.188, 0.015), (0.800, 0.243, -0.165, 0.015), (0.787, 0.233, -0.148, 0.014), (0.770, 0.231, -0.147, 0.013), (0.758, 0.231, -0.161, 0.007))),
        ("c4-hemp-front", THREADED, IRON, ((0.931, 0.300, -0.210, 0.011), (0.931, 0.311, -0.240, 0.014), (0.933, 0.264, -0.292, 0.015), (0.941, 0.244, -0.316, 0.015), (0.954, 0.236, -0.333, 0.014), (0.971, 0.234, -0.336, 0.013), (0.985, 0.238, -0.325, 0.007))),
    ):
        k.bend(id, bone, "sunflower", metal, points, sagittal=False)
    for tag, x0, x in (("f1", 0.045, 0.16), ("f2", 0.345, 0.46)):
        k.egg(tag + "-run", FLANGED, "sky", IRON, "x", [(x0 + 0.015, 0.2865, 0.046, 0.046), (x0 + 0.115, 0.2865, 0.040, 0.040), (x0 + 0.215, 0.2865, 0.046, 0.046)])
        k.egg(tag + "-flange-rear", FLANGED, "cherry", IRON, "x", [(x0, 0.2865, 0.072, 0.072), (x0 + 0.006, 0.2865, 0.082, 0.082), (x0 + 0.020, 0.2865, 0.082, 0.082), (x0 + 0.026, 0.2865, 0.072, 0.072)])
        k.egg(tag + "-flange-front", FLANGED, "cherry", IRON, "x", [(x0 + 0.204, 0.2865, 0.072, 0.072), (x0 + 0.210, 0.2865, 0.082, 0.082), (x0 + 0.224, 0.2865, 0.082, 0.082), (x0 + 0.230, 0.2865, 0.072, 0.072)])
        k.egg(tag + "-chest", FLANGED, "sky", IRON, "y", [(0.300, x, 0.048, 0.048), (0.335, x, 0.060, 0.060), (0.372, x, 0.058, 0.058), (0.398, x, 0.028, 0.028)])
        k.bar(tag + "-yoke", FLANGED, "shade", STEEL, (x, 0.400, 0.0), (x, 0.414, 0.0), 0.020)
        k.box(tag + "-housing", FLANGED, "cream", ABS, x, 0.486, 0.0, 0.072, 0.068, 0.058)
        k.bar(tag + "-lever", FLANGED, "ink", STEEL, (x - 0.012, 0.565, 0.02), (x + 0.052, 0.565, 0.02), 0.013, 0.009)
        k.bar(tag + "-cable", FLANGED, "ink", CABLE, (x + 0.066, 0.470, -0.02), (x + 0.136, 0.425, -0.03), 0.010, 0.006)
    k.bead("f2-bore", FLANGED, "ink", IRON, (0.5765, 0.2865, 0.0), (0.003, 0.030, 0.030))
    k.egg("stub-hot-pipe", "stub-hot", "cherry", PIPE, "x", [(0.66, 0.2652, 0.024, 0.024), (0.96, 0.2652, 0.024, 0.024)], cz=0.06)
    k.egg("stub-hot-shell", "stub-hot", "sky", SHELL, "x", [(0.695, 0.2652, 0.044, 0.044), (0.705, 0.2652, 0.050, 0.050), (0.780, 0.2652, 0.050, 0.050), (0.800, 0.2652, 0.043, 0.043), (0.820, 0.2652, 0.050, 0.050), (0.915, 0.2652, 0.050, 0.050), (0.925, 0.2652, 0.044, 0.044)], cz=0.06)
    k.egg("stub-mixed-pipe", "stub-mixed", "cherry", PIPE, "x", [(0.66, 0.2652, 0.024, 0.024), (0.96, 0.2652, 0.024, 0.024)], cz=-0.06)
    k.egg("stub-mixed-shell", "stub-mixed", "sky", SHELL, "x", [(0.695, 0.2652, 0.044, 0.044), (0.705, 0.2652, 0.050, 0.050), (0.840, 0.2652, 0.050, 0.050), (0.860, 0.2652, 0.043, 0.043), (0.880, 0.2652, 0.050, 0.050), (0.915, 0.2652, 0.050, 0.050), (0.925, 0.2652, 0.044, 0.044)], cz=-0.06)
    k.egg("stub-cool-pipe", "stub-cool", "cherry", PIPE, "y", [(0.194, 1.06, 0.024, 0.024), (0.494, 1.06, 0.024, 0.024)])
    k.egg("stub-cool-shell", "stub-cool", "sky", SHELL, "y", [(0.228, 1.06, 0.044, 0.044), (0.238, 1.06, 0.050, 0.050), (0.330, 1.06, 0.050, 0.050), (0.350, 1.06, 0.043, 0.043), (0.370, 1.06, 0.050, 0.050), (0.450, 1.06, 0.050, 0.050), (0.460, 1.06, 0.044, 0.044)])
    k.bead("chalk-1", "crate", "cream", CRATE, (0.440, 0.409, -0.401), (0.014, 0.027, 0.003))
    k.bead("chalk-2", "crate", "cream", CRATE, (0.520, 0.409, -0.401), (0.045, 0.016, 0.003))
    k.bead("chalk-3", "crate", "cream", CRATE, (0.610, 0.409, -0.401), (0.018, 0.024, 0.003))
    k.bead("split-end", "crate", "ink", CRATE, (1.110, 0.409, -0.401), (0.075, 0.007, 0.003))
    for i, x, y in ((1, 0.057, 0.409), (2, 1.143, 0.294), (3, 0.057, 0.179), (4, 1.143, 0.179)):
        k.bead("nail-%d" % i, "crate", "ink", CRATE, (x, y, -0.401), (0.009, 0.009, 0.003))
    k.bead("stain-c2", THREADED, "sunflower", ABS, (0.355, 0.521, -0.262), (0.030, 0.003, 0.024))
    k.bead("stain-f1", FLANGED, "sunflower", ABS, (0.135, 0.555, -0.022), (0.030, 0.003, 0.024))
    return (
        text("The character: a low cocoa slat crate on a yellow pallet, overtopped by a crowd of ten cream actuator soap bars in three rows, each with a black lever on top and a cut black cable tail; below the rim cherry bronze and sky-blue iron T-bodies with flared ends lie on yellow wood wool, a blond hemp wisp hung over every thread end, the two flanged ones carry cherry rust flanges, and three foil pipe offcuts with rusty ends fill the corner.", "Die Figur: eine niedrige kakaobraune Lattenkiste auf gelber Palette, überragt von einer Schar aus zehn cremeweißen Antriebs-Seifenstücken in drei Reihen, jedes mit schwarzem Hebel obenauf und einem abgeschnittenen schwarzen Kabelschwanz; unter dem Rand liegen kirschrote Rotguss- und himmelblaue Grauguss-T-Stücke mit aufgeweiteten Enden auf gelber Holzwolle, über jedes Gewindeende eine blonde Hanfsträhne gehängt, die zwei geflanschten tragen kirschrote Rostflansche, und drei Folienrohr-Abschnitte mit rostigen Enden füllen die Ecke."),
        text("Housings of the small row 116 x 130 x 96 mm instead of 100 x 95 x 80 mm so that they too overtop the rim, large ones 140 x 150 x 116 mm; levers 22 to 26 mm thick, cables tapered tails of 20 to 12 mm, thread ends flared to 1.3 times the run, hemp wisps 22 to 30 mm thick with a loose end curling out beside the housing, yokes one hose of 36 to 40 mm, flanges 26 mm thick, slats 32 mm, posts 50 mm, pallet boards 30 to 40 mm. Pen 0.10 (0.25 mm contour) so that the small housings keep their colour.", "Gehäuse der kleinen Reihe 116 x 130 x 96 mm statt 100 x 95 x 80 mm, damit auch sie den Rand überragen, die großen 140 x 150 x 116 mm; Hebel 22 bis 26 mm dick, Kabel als verjüngte Schwänze von 20 auf 12 mm, Gewindeenden auf das 1,3-Fache des Durchgangs aufgeweitet, Hanfsträhnen 22 bis 30 mm dick mit einem losen Ende, das sich neben dem Gehäuse hervorringelt, Joche ein Schlauch von 36 bis 40 mm, Flansche 26 mm dick, Latten 32 mm, Pfosten 50 mm, Palettenbretter 30 bis 40 mm. Stift 0,10 (0,25 mm Kontur), damit die kleinen Gehäuse ihre Farbe behalten."),
        text("The two yoke posts and the stem are one cocoa hose per valve; only the tenth valve, which is lifted out, has two posts and its cream stem on its own bone. Each shell has one dent drawn in by hand. Traces of use: one hemp wisp per thread end instead of many fibres, cut cables, rust flanges with one black bore, rusty pipe ends, the chalk lot number of three cream strokes and the black split end on the right top slat, four nail heads, two yellowed housing tops, green position windows on the large row.", "Die zwei Jochsäulen und die Spindel sind je Ventil ein kakaobrauner Schlauch; nur das zehnte Ventil, das herausgehoben wird, hat zwei Säulen und seine cremeweiße Spindel am eigenen Knochen. Jede Schale hat eine von Hand eingezogene Delle. Gebrauchsspuren: eine Hanfsträhne je Gewindeende statt vieler Fasern, abgeschnittene Kabel, Rostflansche mit einer schwarzen Bohrung, rostige Rohrenden, die Kreide-Losnummer aus drei cremeweißen Strichen und das schwarze gespaltene Ende an der rechten oberen Latte, vier Nagelköpfe, zwei vergilbte Gehäusedeckel, grüne Stellungsfenster an der großen Reihe."),
        text("Pallet cross boards (merged into the deck boards), grain, housing seams, cover screws, type plates, lever pivots, the other bores.", "Palettenquerbretter (in den Deckbrettern aufgegangen), Maserung, Gehäusefugen, Deckelschrauben, Typenschilder, Hebellager, die übrigen Bohrungen."),
    )


def toy(k):
    k.pen = 0.07
    for tag, z, rz in (("right", -0.345, 0.055), ("centre", 0.0, 0.075), ("left", 0.345, 0.055)):
        k.box("bottom-board-" + tag, "pallet", "sunflower", PALLET, 0.6, 0.018, z, 0.6, 0.018, rz)
        for row, x in (("rear", 0.08), ("mid", 0.6), ("front", 1.12)):
            k.box("block-%s-%s" % (row, tag), "pallet", "cream", PALLET, x, 0.068, z, 0.08, 0.034, rz)
    k.box("deck-board-3", "pallet", "sunflower", PALLET, 0.6, 0.122, 0.0, 0.6, 0.022, 0.4)
    k.box("wood-wool", "crate", "sunflower", WOOL, 0.6, 0.181, 0.0, 0.56, 0.037, 0.36)
    for tag, x, z in (("rear-right", 0.07, -0.33), ("rear-left", 0.07, 0.33), ("front-right", 1.13, -0.33), ("front-left", 1.13, 0.33)):
        k.box("post-" + tag, "crate", "cream", CRATE, x, 0.300, z, 0.030, 0.144, 0.030)
    for i, y in ((1, 0.205), (3, 0.387)):
        k.box("slat-right-%d" % i, "crate", "shade", CRATE, 0.6, y, -0.38, 0.6, 0.057, 0.020)
        k.box("slat-left-%d" % i, "crate", "shade", CRATE, 0.6, y, 0.38, 0.6, 0.057, 0.020)
        k.box("slat-rear-%d" % i, "crate", "shade", CRATE, 0.02, y, 0.0, 0.020, 0.057, 0.36)
        k.box("slat-front-%d" % i, "crate", "shade", CRATE, 1.18, y, 0.0, 0.020, 0.057, 0.36)
    for tag, bone, x, drop, ct in (("a1", THREADED, 0.14, 0.040, 0.362), ("a2", THREADED, 0.34, 0.040, 0.362), ("a3", THREADED, 0.54, 0.040, 0.362), ("hero", "hero", 0.74, 0.060, 0.318)):
        k.egg(tag + "-run", bone, "cherry", BRONZE, "x", [(x - 0.060, 0.244, 0.040, 0.040), (x - 0.038, 0.244, 0.040, 0.040), (x - 0.026, 0.244, 0.030, 0.030), (x + 0.026, 0.244, 0.030, 0.030), (x + 0.038, 0.244, 0.040, 0.040), (x + 0.060, 0.244, 0.040, 0.040)], cz=0.24)
        k.egg(tag + "-chest", bone, "cherry", BRONZE, "y", [(0.244 - drop, x, 0.030, 0.030), (0.282, x, 0.046, 0.046), (ct, x, 0.030, 0.030)], cz=0.24)
        k.box(tag + "-housing", bone, "cream", ABS, x, 0.430, 0.24, 0.062, 0.070, 0.052)
        k.bar(tag + "-lever", bone, "ink", STEEL, (x - 0.010, 0.513, 0.255), (x + 0.050, 0.513, 0.255), 0.014, 0.011)
    k.bar("hero-stem", "hero-stem", "shade", STEEL, (0.74, 0.330, 0.24), (0.74, 0.356, 0.24), 0.020)
    k.bar("hero-cable", "hero", "ink", CABLE, (0.76, 0.410, 0.29), (0.77, 0.360, 0.345), 0.012, 0.009)
    for tag, x, ay, half, rr, fr, hy in (("c1", 0.15, 0.262, 0.068, 0.036, 0.046, 0.450), ("c2", 0.38, 0.262, 0.068, 0.036, 0.046, 0.450), ("c3", 0.62, 0.270, 0.078, 0.042, 0.054, 0.468), ("c4", 0.87, 0.270, 0.078, 0.042, 0.054, 0.468)):
        k.egg(tag + "-run", THREADED, "sky", IRON, "x", [(x - half, ay, fr, fr), (x - half + 0.024, ay, fr, fr), (x - half + 0.036, ay, rr, rr), (x + half - 0.036, ay, rr, rr), (x + half - 0.024, ay, fr, fr), (x + half, ay, fr, fr)], cz=-0.24)
        k.egg(tag + "-chest", THREADED, "sky", IRON, "y", [(ay - 0.040, x, rr, rr), (ay + 0.050, x, fr + 0.008, fr + 0.008), (hy - 0.076, x, 0.032, 0.032)], cz=-0.24)
        k.box(tag + "-housing", THREADED, "cream", ABS, x, hy, -0.24, 0.072, 0.078, 0.060)
        k.bar(tag + "-lever", THREADED, "ink", STEEL, (x - 0.010, hy + 0.091, -0.225), (x + 0.050, hy + 0.091, -0.225), 0.014, 0.011)
        k.bar(tag + "-cable", THREADED, "ink", CABLE, (x + 0.020, hy - 0.020, -0.300), (x + 0.030, hy - 0.075, -0.348), 0.012, 0.009)
    for tag, x0, x in (("f1", 0.045, 0.16), ("f2", 0.345, 0.46)):
        k.egg(tag + "-run", FLANGED, "sky", IRON, "x", [(x0 + 0.020, 0.290, 0.048, 0.048), (x0 + 0.210, 0.290, 0.048, 0.048)])
        k.egg(tag + "-flange-rear", FLANGED, "cherry", IRON, "x", [(x0, 0.290, 0.076, 0.076), (x0 + 0.008, 0.290, 0.086, 0.086), (x0 + 0.030, 0.290, 0.086, 0.086), (x0 + 0.038, 0.290, 0.076, 0.076)])
        k.egg(tag + "-flange-front", FLANGED, "cherry", IRON, "x", [(x0 + 0.192, 0.290, 0.076, 0.076), (x0 + 0.200, 0.290, 0.086, 0.086), (x0 + 0.222, 0.290, 0.086, 0.086), (x0 + 0.230, 0.290, 0.076, 0.076)])
        k.egg(tag + "-chest", FLANGED, "sky", IRON, "y", [(0.300, x, 0.050, 0.050), (0.345, x, 0.064, 0.064), (0.385, x, 0.060, 0.060), (0.421, x, 0.030, 0.030)])
        k.box(tag + "-housing", FLANGED, "cream", ABS, x, 0.489, 0.0, 0.074, 0.070, 0.060)
        k.bar(tag + "-lever", FLANGED, "ink", STEEL, (x - 0.010, 0.5695, 0.015), (x + 0.050, 0.5695, 0.015), 0.011, 0.009)
        k.bar(tag + "-cable", FLANGED, "ink", CABLE, (x + 0.068, 0.470, -0.02), (x + 0.130, 0.430, -0.03), 0.012, 0.009)
    k.bead("f2-bore", FLANGED, "ink", IRON, (0.5765, 0.290, 0.0), (0.003, 0.034, 0.034))
    k.egg("stub-hot-pipe", "stub-hot", "cherry", PIPE, "x", [(0.66, 0.2652, 0.027, 0.027), (0.96, 0.2652, 0.027, 0.027)], cz=0.06)
    k.egg("stub-hot-shell", "stub-hot", "sky", SHELL, "x", [(0.700, 0.2652, 0.046, 0.046), (0.712, 0.2652, 0.052, 0.052), (0.790, 0.2652, 0.052, 0.052), (0.812, 0.2652, 0.044, 0.044), (0.834, 0.2652, 0.052, 0.052), (0.908, 0.2652, 0.052, 0.052), (0.920, 0.2652, 0.046, 0.046)], cz=0.06)
    k.egg("stub-mixed-pipe", "stub-mixed", "cherry", PIPE, "x", [(0.66, 0.2652, 0.027, 0.027), (0.96, 0.2652, 0.027, 0.027)], cz=-0.06)
    k.egg("stub-mixed-shell", "stub-mixed", "sky", SHELL, "x", [(0.700, 0.2652, 0.046, 0.046), (0.712, 0.2652, 0.052, 0.052), (0.908, 0.2652, 0.052, 0.052), (0.920, 0.2652, 0.046, 0.046)], cz=-0.06)
    k.egg("stub-cool-pipe", "stub-cool", "cherry", PIPE, "y", [(0.194, 1.06, 0.027, 0.027), (0.494, 1.06, 0.027, 0.027)])
    k.egg("stub-cool-shell", "stub-cool", "sky", SHELL, "y", [(0.226, 1.06, 0.046, 0.046), (0.238, 1.06, 0.052, 0.052), (0.450, 1.06, 0.052, 0.052), (0.462, 1.06, 0.046, 0.046)])
    k.bead("chalk-1", "crate", "cream", CRATE, (0.450, 0.387, -0.401), (0.020, 0.036, 0.003))
    k.bead("chalk-2", "crate", "cream", CRATE, (0.560, 0.387, -0.401), (0.055, 0.022, 0.003))
    k.bead("split-end", "crate", "ink", CRATE, (1.100, 0.390, -0.401), (0.080, 0.010, 0.003))
    return (
        text("The toy: the cocoa crate with two fat slats per side on its yellow pallet, ten cream actuators with black levers above the rim, cherry and sky-blue T-bodies on yellow wool, four cherry flanges, three foil offcuts with rusty ends.", "Das Spielzeug: die kakaobraune Kiste mit zwei dicken Latten je Seite auf ihrer gelben Palette, zehn cremeweiße Antriebe mit schwarzen Hebeln über dem Rand, kirschrote und himmelblaue T-Stücke auf gelber Wolle, vier kirschrote Flansche, drei Folienrohr-Abschnitte mit rostigen Enden."),
        text("Two slats of 114 mm per side instead of three of 70 mm, 40 mm thick; housings 124 x 140 x 104 mm and 144 x 156 x 120 mm; levers 22 to 28 mm, cables 24 to 18 mm, flanges 38 mm thick, pipe ends 54 mm, posts 60 mm. Pen 0.07 (0.175 mm contour).", "Zwei Latten von 114 mm je Seite statt drei von 70 mm, 40 mm dick; Gehäuse 124 x 140 x 104 mm und 144 x 156 x 120 mm; Hebel 22 bis 28 mm, Kabel 24 auf 18 mm, Flansche 38 mm dick, Rohrenden 54 mm, Pfosten 60 mm. Stift 0,07 (0,175 mm Kontur)."),
        text("The chest of each valve runs up into its housing, the deck is one slab; the tenth valve keeps a cocoa stem on its own bone. Traces of use: seven cut cables (the large rows and the tenth valve), rust flanges with one bore, rusty pipe ends, one dent on the hot shell, two chalk strokes and the split end on the right top slat.", "Der Ventilkörper läuft bei jedem Ventil bis ins Gehäuse, das Deck ist eine Platte; das zehnte Ventil behält eine kakaobraune Spindel am eigenen Knochen. Gebrauchsspuren: sieben abgeschnittene Kabel (die großen Reihen und das zehnte Ventil), Rostflansche mit einer Bohrung, rostige Rohrenden, eine Delle an der heißen Schale, zwei Kreidestriche und das gespaltene Ende an der rechten oberen Latte."),
        text("Crate floor, middle slats, yokes, hemp wisps, three cables of the small row, nail heads, position windows, yellowed tops and every smaller part.", "Kistenboden, mittlere Latten, Joche, Hanfsträhnen, drei Kabel der kleinen Reihe, Nagelköpfe, Stellungsfenster, vergilbte Deckel und alle kleineren Teile."),
    )


def pictogram(k):
    k.pen = 0.05
    k.box("bottom-board-centre", "pallet", "sunflower", PALLET, 0.6, 0.020, 0.0, 0.6, 0.020, 0.4)
    for row, x in (("rear", 0.09), ("mid", 0.6), ("front", 1.11)):
        k.box("block-%s-centre" % row, "pallet", "cream", PALLET, x, 0.067, 0.0, 0.09, 0.027, 0.4)
    k.box("deck-board-3", "pallet", "sunflower", PALLET, 0.6, 0.119, 0.0, 0.6, 0.025, 0.4)
    k.box("wood-wool", "crate", "sunflower", WOOL, 0.6, 0.184, 0.0, 0.55, 0.040, 0.35)
    for tag, x, z in (("rear-right", 0.09, -0.312), ("rear-left", 0.09, 0.312), ("front-right", 1.11, -0.312), ("front-left", 1.11, 0.312)):
        k.box("post-" + tag, "crate", "cream", CRATE, x, 0.300, z, 0.032, 0.144, 0.032)
    for i, y in ((1, 0.208), (3, 0.384)):
        k.box("slat-right-%d" % i, "crate", "shade", CRATE, 0.6, y, -0.372, 0.6, 0.060, 0.028)
        k.box("slat-left-%d" % i, "crate", "shade", CRATE, 0.6, y, 0.372, 0.6, 0.060, 0.028)
        k.box("slat-rear-%d" % i, "crate", "shade", CRATE, 0.028, y, 0.0, 0.028, 0.060, 0.344)
        k.box("slat-front-%d" % i, "crate", "shade", CRATE, 1.172, y, 0.0, 0.028, 0.060, 0.344)
    for tag, bone, x, low, ct in (("a1", THREADED, 0.14, 0.204, 0.362), ("a2", THREADED, 0.34, 0.204, 0.362), ("a3", THREADED, 0.54, 0.204, 0.362), ("hero", "hero", 0.74, 0.184, 0.322)):
        k.egg(tag + "-chest", bone, "cherry", BRONZE, "y", [(low, x, 0.060, 0.040), (0.244, x, 0.060, 0.045), (0.282, x, 0.058, 0.042), (0.306, x, 0.036, 0.036), (ct, x, 0.030, 0.030)], cz=0.24)
        k.box(tag + "-housing", bone, "cream", ABS, x, 0.430, 0.24, 0.066, 0.070, 0.056)
        k.bead(tag + "-lever", bone, "ink", STEEL, (x + 0.012, 0.514, 0.25), (0.026, 0.015, 0.016))
    k.bar("hero-stem", "hero-stem", "shade", STEEL, (0.74, 0.334, 0.24), (0.74, 0.352, 0.24), 0.025)
    for tag, x, rx, hy in (("c1", 0.15, 0.072, 0.450), ("c2", 0.38, 0.072, 0.450), ("c3", 0.62, 0.080, 0.461), ("c4", 0.87, 0.080, 0.461)):
        k.egg(tag + "-chest", THREADED, "sky", IRON, "y", [(0.216, x, rx, 0.046), (0.262, x, rx, 0.052), (0.306, x, rx - 0.006, 0.048), (0.336, x, 0.040, 0.040), (hy - 0.073, x, 0.032, 0.032)], cz=-0.24)
        k.box(tag + "-housing", THREADED, "cream", ABS, x, hy, -0.24, 0.075, 0.075, 0.062)
        k.bead(tag + "-lever", THREADED, "ink", STEEL, (x + 0.012, hy + 0.089, -0.23), (0.026, 0.015, 0.016))
    k.bar("c2-cable", THREADED, "ink", CABLE, (0.405, 0.430, -0.300), (0.415, 0.380, -0.328), 0.016, 0.012)
    for tag, x0, x in (("f1", 0.045, 0.16), ("f2", 0.345, 0.46)):
        k.egg(tag + "-flange-rear", FLANGED, "cherry", IRON, "x", [(x0, 0.290, 0.080, 0.080), (x0 + 0.010, 0.290, 0.088, 0.088), (x0 + 0.040, 0.290, 0.088, 0.088), (x0 + 0.050, 0.290, 0.080, 0.080)])
        k.egg(tag + "-flange-front", FLANGED, "cherry", IRON, "x", [(x0 + 0.180, 0.290, 0.080, 0.080), (x0 + 0.190, 0.290, 0.088, 0.088), (x0 + 0.220, 0.290, 0.088, 0.088), (x0 + 0.230, 0.290, 0.080, 0.080)])
        k.egg(tag + "-chest", FLANGED, "sky", IRON, "y", [(0.240, x, 0.080, 0.050), (0.290, x, 0.090, 0.055), (0.340, x, 0.078, 0.060), (0.385, x, 0.050, 0.050), (0.416, x, 0.035, 0.035)])
        k.box(tag + "-housing", FLANGED, "cream", ABS, x, 0.476, 0.0, 0.076, 0.062, 0.062)
        k.bead(tag + "-lever", FLANGED, "ink", STEEL, (x + 0.012, 0.552, 0.012), (0.026, 0.014, 0.016))
    k.bar("f2-cable", FLANGED, "ink", CABLE, (0.540, 0.462, -0.02), (0.600, 0.420, -0.03), 0.016, 0.012)
    k.egg("stub-hot-pipe", "stub-hot", "cherry", PIPE, "x", [(0.66, 0.2652, 0.030, 0.030), (0.96, 0.2652, 0.030, 0.030)], cz=0.06)
    k.egg("stub-hot-shell", "stub-hot", "sky", SHELL, "x", [(0.705, 0.2652, 0.048, 0.048), (0.720, 0.2652, 0.055, 0.055), (0.900, 0.2652, 0.055, 0.055), (0.915, 0.2652, 0.048, 0.048)], cz=0.06)
    k.egg("stub-mixed-pipe", "stub-mixed", "cherry", PIPE, "x", [(0.66, 0.2652, 0.030, 0.030), (0.96, 0.2652, 0.030, 0.030)], cz=-0.06)
    k.egg("stub-mixed-shell", "stub-mixed", "sky", SHELL, "x", [(0.705, 0.2652, 0.048, 0.048), (0.720, 0.2652, 0.055, 0.055), (0.900, 0.2652, 0.055, 0.055), (0.915, 0.2652, 0.048, 0.048)], cz=-0.06)
    k.egg("stub-cool-pipe", "stub-cool", "cherry", PIPE, "y", [(0.194, 1.06, 0.030, 0.030), (0.494, 1.06, 0.030, 0.030)])
    k.egg("stub-cool-shell", "stub-cool", "sky", SHELL, "y", [(0.240, 1.06, 0.046, 0.046), (0.255, 1.06, 0.052, 0.052), (0.435, 1.06, 0.052, 0.052), (0.450, 1.06, 0.046, 0.046)])
    k.bead("chalk-2", "crate", "cream", CRATE, (0.500, 0.384, -0.401), (0.075, 0.036, 0.003))
    return (
        text("The pictogram: a cocoa crate of two slat bands on a yellow pallet, ten cream blocks with black lever dots above the rim, a cherry or sky-blue pear under each, four cherry flange discs, three blue rolls with cherry ends.", "Das Piktogramm: eine kakaobraune Kiste aus zwei Lattenbändern auf gelber Palette, zehn cremeweiße Klötze mit schwarzen Hebelpunkten über dem Rand, darunter je eine kirschrote oder himmelblaue Birne, vier kirschrote Flanschscheiben, drei blaue Rollen mit kirschroten Enden."),
        text("Slats 120 mm high and 56 mm thick, housings 132 x 140 x 112 mm and 150 x 150 x 124 mm, levers dots of 52 x 30 mm, flanges 50 mm thick, pipe ends 60 mm, posts 64 mm, the two remaining cables 32 to 24 mm. Pen 0.05 (0.125 mm contour).", "Latten 120 mm hoch und 56 mm dick, Gehäuse 132 x 140 x 112 mm und 150 x 150 x 124 mm, Hebel als Punkte von 52 x 30 mm, Flansche 50 mm dick, Rohrenden 60 mm, Pfosten 64 mm, die zwei verbliebenen Kabel 32 auf 24 mm. Stift 0,05 (0,125 mm Kontur)."),
        text("Run and chest of each valve are one pear, wide below and drawn in to a neck; the pallet is bottom slab, three cream bearers and deck. One cable per large row stands for all. Traces of use: the two cut cables, the rust flanges, the rusty pipe ends and one fat chalk mark on the right top slat.", "Durchgang und Körper jedes Ventils sind eine Birne, unten breit und zum Hals eingezogen; die Palette ist Bodenplatte, drei cremeweiße Klotzreihen und Deck. Ein Kabel je großer Reihe steht für alle. Gebrauchsspuren: die zwei abgeschnittenen Kabel, die Rostflansche, die rostigen Rohrenden und ein dicker Kreidefleck an der rechten oberen Latte."),
        text("Eight cables, bore, dents, split end and every smaller part.", "Acht Kabel, Bohrung, Dellen, gespaltenes Ende und alle kleineren Teile."),
    )


def confetti(k):
    k.pen = 0.04
    k.box("deck-board-3", "pallet", "sunflower", PALLET, 0.6, 0.072, 0.0, 0.6, 0.072, 0.4)
    k.box("slat-right-3", "crate", "shade", CRATE, 0.6, 0.294, -0.350, 0.6, 0.150, 0.050)
    k.box("slat-left-3", "crate", "shade", CRATE, 0.6, 0.294, 0.350, 0.6, 0.150, 0.050)
    k.box("slat-rear-3", "crate", "shade", CRATE, 0.050, 0.294, 0.0, 0.050, 0.150, 0.300)
    k.box("slat-front-3", "crate", "shade", CRATE, 1.150, 0.294, 0.0, 0.050, 0.150, 0.300)
    k.box("wood-wool", "crate", "sunflower", WOOL, 0.6, 0.184, 0.0, 0.50, 0.040, 0.30)
    k.box("a2-chest", THREADED, "cherry", BRONZE, 0.350, 0.287, 0.24, 0.245, 0.073, 0.050)
    k.box("a2-housing", THREADED, "cream", ABS, 0.350, 0.440, 0.24, 0.245, 0.080, 0.060)
    k.box("c2-chest", THREADED, "sky", IRON, 0.525, 0.300, -0.24, 0.420, 0.085, 0.050)
    k.box("c2-housing", THREADED, "cream", ABS, 0.525, 0.470, -0.24, 0.420, 0.085, 0.060)
    k.box("f1-chest", FLANGED, "sky", IRON, 0.305, 0.315, 0.0, 0.195, 0.100, 0.070)
    k.egg("f2-flange-front", FLANGED, "cherry", IRON, "x", [(0.500, 0.300, 0.080, 0.080), (0.515, 0.300, 0.090, 0.090), (0.585, 0.300, 0.090, 0.090), (0.600, 0.300, 0.080, 0.080)])
    k.box("f1-housing", FLANGED, "cream", ABS, 0.315, 0.490, 0.0, 0.205, 0.0765, 0.065)
    k.box("hero-chest", "hero", "cherry", BRONZE, 0.74, 0.272, 0.24, 0.060, 0.088, 0.050)
    k.bar("hero-stem", "hero-stem", "shade", STEEL, (0.74, 0.345, 0.24), (0.74, 0.370, 0.24), 0.030)
    k.box("hero-housing", "hero", "cream", ABS, 0.74, 0.440, 0.24, 0.060, 0.080, 0.060)
    k.egg("stub-hot-shell", "stub-hot", "sky", SHELL, "x", [(0.66, 0.2652, 0.048, 0.048), (0.68, 0.2652, 0.054, 0.054), (0.94, 0.2652, 0.054, 0.054), (0.96, 0.2652, 0.048, 0.048)], cz=0.06)
    k.egg("stub-mixed-shell", "stub-mixed", "sky", SHELL, "x", [(0.66, 0.2652, 0.048, 0.048), (0.68, 0.2652, 0.054, 0.054), (0.94, 0.2652, 0.054, 0.054), (0.96, 0.2652, 0.048, 0.048)], cz=-0.06)
    k.egg("stub-cool-shell", "stub-cool", "sky", SHELL, "y", [(0.194, 1.05, 0.044, 0.044), (0.215, 1.05, 0.050, 0.050), (0.470, 1.05, 0.050, 0.050), (0.494, 1.05, 0.044, 0.044)])
    return (
        text("The confetti: a cocoa ring of four walls on a yellow block, three cream bars and one cream cube above the rim with cherry and sky-blue bars under them, one cherry rust flange, three blue rolls on yellow wool.", "Das Konfetti: ein kakaobrauner Ring aus vier Wänden auf gelbem Block, drei cremeweiße Riegel und ein cremeweißer Würfel über dem Rand, darunter kirschrote und himmelblaue Riegel, ein kirschroter Rostflansch, drei blaue Rollen auf gelber Wolle."),
        text("Walls 100 mm thick instead of 20 mm so that the cocoa survives the 0.1 mm contour, each row of actuators one bar 120 to 130 mm wide, flange a disc of 180 x 100 mm, shells 100 to 108 mm. Pen 0.04 (0.1 mm contour).", "Wände 100 mm dick statt 20 mm, damit das Kakaobraun die 0,1-mm-Kontur übersteht, jede Antriebsreihe ein Riegel von 120 bis 130 mm Breite, Flansch eine Scheibe von 180 x 100 mm, Schalen 100 bis 108 mm. Stift 0,04 (0,1 mm Kontur)."),
        text("Each row is one bar of bodies and one bar of actuators; the crate is four separate walls with the wool as floor, so it stays open. The tenth valve keeps body, stem and housing of its own because it is lifted out alone. The one trace of use that survives is the rust flange of the front flanged valve.", "Jede Reihe ist ein Riegel aus Körpern und ein Riegel aus Antrieben; die Kiste besteht aus vier getrennten Wänden mit der Wolle als Boden und bleibt so offen. Das zehnte Ventil behält eigenen Körper, eigene Spindel und eigenes Gehäuse, weil es allein herausgehoben wird. Als einzige Gebrauchsspur bleibt der Rostflansch des vorderen Flanschventils."),
        text("Levers, cables, posts, slat gaps, pipe ends, chalk and every smaller part.", "Hebel, Kabel, Pfosten, Lattenfugen, Rohrenden, Kreide und alle kleineren Teile."),
    )


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    k.carried()
    if int(scale) < 200:
        k.near["stub-cool-pipe"].update(p=0.03)
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-24")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
