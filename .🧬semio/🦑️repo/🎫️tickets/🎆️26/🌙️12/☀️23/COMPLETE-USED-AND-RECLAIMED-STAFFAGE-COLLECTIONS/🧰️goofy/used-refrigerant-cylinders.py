"""🧯 Goofy used refrigerant cylinders: every number placed by hand (rest-pose metres: ahead, up, left).

Usage: python3 used-refrigerant-cylinders.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-refrigerant-cylinders.md
"""
import math
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from c_kit import X, Y, Z, n
from objects_board import Board, text

SLUG = "🧱️components/used-refrigerant-cylinders"
GREY, YELLOW, BRASS, WHEEL, ZINC, FORK, RUBBER, PLATE, HOUSING, SCREEN = "grey-enamel", "yellow-enamel", "brass", "handwheel-plastic", "galvanised-steel", "fork-steel", "hose-rubber", "platform-aluminium", "machine-housing", "display-abs"
BIG = (("27-right", -0.310), ("27-mid", 0.0), ("27-left", 0.310))
SMALL = (("12-service", -0.310), ("12-mid", 0.0), ("12-left", 0.310))


def stack(k, tag, part, sw, mat, x, z, rows, **more):
    """🏺 A round part of one bottle, standing on the deck: rows of (height above the deck, radius)."""
    k.egg("cylinder-%s-%s" % (tag, part), "cylinder-" + tag, sw, mat, "y", [(0.140 + y, x, r, r) for y, r in rows], cz=z, **more)


def wrap(k, tag, part, sw, mat, x, z, r, y, face, rows, thick=0.005):
    """🩹 A flat mark bent round a bottle: rows of (degrees from the middle of the face, half height, rise), seen from the front or from the near side."""
    bone = "cylinder-" + tag
    q = k.rotation(bone, X, Y) if face == "front" else k.rotation(bone, Z, Y)
    sections = []
    for a, half, rise in rows:
        s, c = r * math.sin(math.radians(a)), r * math.cos(math.radians(a))
        p = (x + c, 0.140 + y + rise, z + s) if face == "front" else (x + s, 0.140 + y + rise, z - c)
        sections.append({"at": k.point(bone, p), "rx": n(thick), "ry": n(half), "rotation": q})
    k._both("cylinder-%s-%s" % (tag, part), bone, sw, mat, "body", sections, (x + r, y, z) if face == "front" else (x, y, z - r), None)


def cup(k, tag, part, x, z, outer, inner, floor=None):
    """🥚 An open sunflower collar: a turned body with an outer and an inner skin, drawn by its outer rows of (height above the deck, radius); with a `floor` height it is closed below by a bottom."""
    bone, id = "cylinder-" + tag, "cylinder-%s-%s" % (tag, part)
    skin = outer + inner[::-1] + ([] if floor is None else [(floor, 0.0), (outer[0][0], 0.0)])
    k.solid(id, "revolve", bone, "sunflower", YELLOW, "body", {"profile": [[n(y), n(r)] for y, r in skin + outer[:1]], "axis": [0, 1, 0], "origin": k.point(bone, (x, 0.140, z))})
    q = k.rotation(bone, X, Z)
    k._both(id, bone, "sunflower", YELLOW, "body", [{"at": k.point(bone, (x, 0.140 + y, z)), "rx": n(r), "ry": n(r), "rotation": q} for y, r in outer], (x, 0.140 + (outer[0][0] + outer[-1][0]) / 2, z), None, solid=False)


def well(k, tag, sw, x, z, y, r):
    """🕳️ The dark bottom of a collar, seen from above only."""
    stack(k, tag, "well", sw, BRASS, x, z, [(y - 0.008, r * 0.92), (y, r), (y + 0.006, r * 0.95)])
    k.near["cylinder-%s-well" % tag].update(e=-0.004, f=-0.004)


def hoop(k, tag, x, z, y, r, tube):
    """👑 The grab ring of a guard: a front and a rear half ring of hose."""
    for half, start in (("front", -90), ("rear", 90)):
        k.bend("cylinder-%s-hoop-%s" % (tag, half), "cylinder-" + tag, "sunflower", YELLOW, [(x + r * math.cos(math.radians(start + a)), 0.140 + y, z + r * math.sin(math.radians(start + a)), tube) for a in range(0, 181, 20)], sagittal=False)


def knobs(k, tag, x, z, y, off, r, half, sunk=False):
    """👀 The twin handwheels: sky for liquid, cherry for vapour; `sunk` ones look over the rim of a collar that hides their lower half."""
    k.bead("cylinder-%s-wheel-liquid" % tag, "cylinder-" + tag, "sky", WHEEL, (x, 0.140 + y, z - off), (r, half, r))
    k.bead("cylinder-%s-wheel-vapour" % tag, "cylinder-" + tag, "cherry", WHEEL, (x, 0.140 + y, z + off), (r, half, r))
    if sunk:
        k.near["cylinder-%s-wheel-liquid" % tag].update(e=-off - 0.002, f=-0.002)
        k.near["cylinder-%s-wheel-vapour" % tag].update(e=off - 0.003, f=-0.002)


def character(k):
    k.pen = 0.12
    for side, z in (("right", -0.400), ("left", 0.400)):
        k.box("runner-" + side, "pallet", "sky", ZINC, 0.340, 0.052, z, 0.336, 0.052, 0.042)
    k.box("deck", "pallet", "sky", ZINC, 0.340, 0.117, 0.0, 0.342, 0.018, 0.500)
    k.box("deck-plate", "pallet", "cream", ZINC, 0.340, 0.135, 0.0, 0.300, 0.005, 0.455)
    for end, x in (("rear", 0.022), ("front", 0.658)):
        for side, z in (("right", -0.477), ("left", 0.477)):
            k.bar("post-%s-%s" % (end, side), "pallet", "sky", ZINC, (x, 0.150, z), (x, 0.814, z), 0.025, 0.023)
    for level, y in (("mid", 0.460), ("top", 0.818)):
        k.bar("rail-rear-" + level, "pallet", "sky", ZINC, (0.020, y, -0.460), (0.020, y, 0.460), 0.021)
        for side, z in (("right", -0.480), ("left", 0.480)):
            k.bar("rail-%s-%s" % (side, level), "pallet", "sky", ZINC, (0.040, y, z), (0.640, y, z), 0.021)
    k.bend("chain", "pallet", "ink", ZINC, [(0.660, 0.420 - 0.030 * (1 - (z / 0.460) ** 2), z, (0.008, 0.019, 0.024, 0.019)[j % 4]) for j, z in enumerate(-0.460 + 0.023 * i for i in range(41))], sagittal=False)
    k.bead("runner-rust", "pallet", "cherry", ZINC, (0.555, 0.045, -0.442), (0.085, 0.030, 0.006))
    for tag, z in BIG:
        stack(k, tag, "foot", "cherry" if tag == "27-right" else "shade", GREY, 0.239, z, [(0.000, 0.120), (0.010, 0.128), (0.034, 0.128), (0.046, 0.118)])
        stack(k, tag, "body", "shade", GREY, 0.239, z, [(0.030, 0.095), (0.044, 0.122), (0.070, 0.139), (0.110, 0.147), (0.170, 0.149), (0.240, 0.148), (0.310, 0.145), (0.370, 0.142), (0.425, 0.138)])
        stack(k, tag, "shoulder", "sunflower", YELLOW, 0.239, z, [(0.415, 0.141), (0.432, 0.143), (0.455, 0.134), (0.475, 0.116), (0.490, 0.090)])
        cup(k, tag, "band", 0.239, z, [(0.470, 0.100), (0.480, 0.110), (0.510, 0.111), (0.518, 0.103)], [(0.470, 0.090), (0.510, 0.094)])
        for side, off in (("right", -0.098), ("left", 0.098)):
            k.egg("cylinder-%s-cheek-%s" % (tag, side), "cylinder-" + tag, "sunflower", YELLOW, "y", [(0.632, 0.239, 0.052, 0.012), (0.660, 0.239, 0.062, 0.014), (0.705, 0.239, 0.060, 0.014), (0.738, 0.239, 0.048, 0.012)], exponent=4, cz=z + off)
        hoop(k, tag, 0.239, z, 0.596, 0.096, 0.017)
        k.bead("cylinder-%s-valve" % tag, "cylinder-" + tag, "cream", BRASS, (0.239, 0.661, z), (0.022, 0.032, 0.052))
        knobs(k, tag, 0.239, z, 0.560, 0.033, 0.029, 0.014)
    for tag, z in SMALL:
        stack(k, tag, "foot", "cherry" if tag != "12-mid" else "shade", GREY, 0.509, z, [(0.000, 0.094), (0.009, 0.102), (0.030, 0.102), (0.041, 0.092)])
        stack(k, tag, "body", "shade", GREY, 0.509, z, [(0.026, 0.074), (0.038, 0.096), (0.058, 0.110), (0.090, 0.117), (0.140, 0.119), (0.200, 0.118), (0.260, 0.115), (0.310, 0.111), (0.345, 0.108)])
        stack(k, tag, "shoulder", "sunflower", YELLOW, 0.509, z, [(0.334, 0.111), (0.350, 0.114), (0.370, 0.107), (0.386, 0.092), (0.397, 0.072)])
        cup(k, tag, "band", 0.509, z, [(0.374, 0.088), (0.382, 0.097), (0.402, 0.098), (0.409, 0.090)], [(0.374, 0.078), (0.402, 0.082)])
        for side, off in (("right", -0.085), ("left", 0.085)):
            k.egg("cylinder-%s-cheek-%s" % (tag, side), "cylinder-" + tag, "sunflower", YELLOW, "y", [(0.534, 0.509, 0.044, 0.011), (0.560, 0.509, 0.054, 0.013), (0.604, 0.509, 0.052, 0.013), (0.640, 0.509, 0.042, 0.011)], exponent=4, cz=z + off)
        hoop(k, tag, 0.509, z, 0.499, 0.083, 0.017)
        k.bead("cylinder-%s-valve" % tag, "cylinder-" + tag, "cream", BRASS, (0.509, 0.570, z), (0.020, 0.030, 0.050))
        knobs(k, tag, 0.509, z, 0.462, 0.031, 0.027, 0.014)
    k.bar("cylinder-12-service-port-liquid", "cylinder-12-service", "cream", BRASS, (0.520, 0.585, -0.340), (0.556, 0.585, -0.340), 0.013)
    k.bar("cylinder-12-service-port-vapour", "cylinder-12-service", "cream", BRASS, (0.520, 0.585, -0.280), (0.556, 0.585, -0.280), 0.013)
    wrap(k, "27-right", "label", "cream", GREY, 0.239, -0.310, 0.150, 0.180, "near", [(-38, 0.022, 0.012), (-34, 0.044, 0.006), (-18, 0.050, 0.0), (0, 0.047, 0.002), (12, 0.052, 0.0), (20, 0.036, 0.012), (27, 0.040, 0.008), (31, 0.018, 0.020)])
    wrap(k, "12-service", "label", "cream", GREY, 0.509, -0.310, 0.119, 0.170, "near", [(-34, 0.016, -0.014), (-28, 0.036, -0.004), (-8, 0.042, 0.0), (10, 0.030, 0.010), (24, 0.034, 0.006), (32, 0.014, 0.016)])
    wrap(k, "12-mid", "label", "cream", GREY, 0.509, 0.0, 0.119, 0.150, "front", [(-40, 0.018, 0.010), (-34, 0.040, 0.0), (-12, 0.046, 0.0), (6, 0.040, -0.006), (22, 0.044, 0.0), (36, 0.030, 0.010), (42, 0.012, 0.018)])
    wrap(k, "12-left", "chain-rub", "cream", GREY, 0.509, 0.310, 0.119, 0.205, "front", [(-46, 0.008, 0.006), (-36, 0.017, 0.002), (0, 0.021, 0.0), (30, 0.017, 0.003), (44, 0.008, 0.008)])
    wrap(k, "12-left", "scuff", "cream", GREY, 0.509, 0.310, 0.118, 0.100, "front", [(-8, 0.007, -0.016), (4, 0.017, -0.006), (18, 0.018, 0.006), (30, 0.008, 0.018)])
    for tag, z, face, a in (("27-right", -0.310, "near", 16), ("27-left", 0.310, "front", 0)):
        wrap(k, tag, "drip", "sunflower", YELLOW, 0.239, z, 0.143, 0.396, face, [(a - 13, 0.012, 0.016), (a - 7, 0.028, 0.004), (a, 0.036, -0.004), (a + 7, 0.028, 0.004), (a + 13, 0.012, 0.016)], 0.006)
    for j, a in enumerate((-20, 0, 20)):
        wrap(k, "12-mid", "stamp-%d" % (j + 1), "ink", YELLOW, 0.509, 0.0, 0.111, 0.357, "front", [(a - 4, 0.004, 0.0), (a - 2, 0.009, 0.0), (a + 2, 0.009, 0.0), (a + 4, 0.004, 0.0)], 0.007)
    k.bead("cylinder-27-right-chip", "cylinder-27-right", "shade", YELLOW, (0.268, 0.718, -0.421), (0.019, 0.016, 0.005))
    k.bead("cylinder-12-service-chip", "cylinder-12-service", "shade", YELLOW, (0.486, 0.566, -0.408), (0.018, 0.015, 0.005))
    for strand, w in (("liquid", -0.030), ("vapour", 0.030)):
        k.own_rope("hose-%s-1" % strand, "hose-1", "ink", RUBBER, (0.004, 0.0, w), (0.400, 0.0, w), 0.010)
        k.own_rope("hose-%s-2" % strand, "hose-2", "ink", RUBBER, (0.0, 0.0, w), (0.070, 0.0, w), 0.010)
        k.own_rope("hose-%s-3" % strand, "hose-3", "ink", RUBBER, (0.0, 0.0, w), (0.396, 0.0, w), 0.010)
        k.own_rope("hose-%s-fitting-valve" % strand, "hose-1", "ink", RUBBER, (0.002, 0.0, w), (0.034, 0.0, w), 0.016)
        k.own_rope("hose-%s-fitting-machine" % strand, "hose-3", "ink", RUBBER, (0.364, 0.0, w), (0.396, 0.0, w), 0.016)
    for side, z in (("right", -0.180), ("left", 0.180)):
        k.egg("fork-" + side, "forks", "ink", FORK, "x", [(-0.120, 0.022, 0.019, 0.047), (-0.080, 0.021, 0.021, 0.050), (0.560, 0.021, 0.021, 0.050), (0.660, 0.017, 0.016, 0.046), (0.720, 0.012, 0.009, 0.034)], exponent=5, cz=z)
        k.egg("fork-%s-shank" % side, "forks", "ink", FORK, "y", [(0.008, -0.104, 0.018, 0.046), (0.040, -0.106, 0.021, 0.050), (0.380, -0.108, 0.020, 0.050), (0.440, -0.118, 0.021, 0.050), (0.462, -0.122, 0.018, 0.044)], exponent=5, cz=z)
    k.box("platform", "scale", "cream", PLATE, 0.940, 0.0275, -0.310, 0.122, 0.0175, 0.122)
    for end, x in (("rear", 0.850), ("front", 1.030)):
        for side, z in (("right", -0.400), ("left", -0.220)):
            k.bead("platform-foot-%s-%s" % (end, side), "scale", "ink", RUBBER, (x, 0.012, z), (0.021, 0.012, 0.021))
    k.bar("display-cable", "scale", "ink", RUBBER, (0.940, 0.018, -0.195), (0.940, 0.018, -0.125), 0.008)
    k.box("display", "scale", "ink", SCREEN, 0.940, 0.017, -0.085, 0.086, 0.017, 0.050)
    k.box("display-screen", "scale", "grass", SCREEN, 0.940, 0.034, -0.085, 0.062, 0.004, 0.028)
    k.egg("machine-housing", "machine", "cherry", HOUSING, "y", [(0.022, 1.984, 0.186, 0.104), (0.045, 1.984, 0.202, 0.117), (0.120, 1.984, 0.206, 0.122), (0.230, 1.982, 0.200, 0.120), (0.300, 1.980, 0.190, 0.114), (0.326, 1.980, 0.172, 0.100)], exponent=6, cz=-0.310)
    for end, x in (("rear", 1.820), ("front", 2.145)):
        for side, z in (("right", -0.385), ("left", -0.235)):
            k.bead("machine-foot-%s-%s" % (end, side), "machine", "ink", RUBBER, (x, 0.019, z), (0.028, 0.019, 0.028))
    k.bend("machine-handle", "machine", "ink", HOUSING, [(1.858, 0.305, -0.310, 0.014), (1.862, 0.345, -0.310, 0.014), (1.885, 0.373, -0.310, 0.015), (1.925, 0.381, -0.310, 0.016), (1.985, 0.382, -0.310, 0.017), (2.045, 0.381, -0.310, 0.016), (2.085, 0.373, -0.310, 0.015), (2.108, 0.345, -0.310, 0.014), (2.112, 0.305, -0.310, 0.014)])
    for strand, z, eye in (("liquid", -0.340, -0.392), ("vapour", -0.280, -0.228)):
        k.bar("machine-port-" + strand, "machine", "sunflower", BRASS, (1.772, 0.270, z), (1.800, 0.270, z), 0.014)
        k.bead("machine-gauge-" + strand, "machine", "cream", SCREEN, (1.784, 0.225, eye), (0.014, 0.036, 0.036))
        k.bead("machine-needle-" + strand, "machine", "ink", SCREEN, (1.771, 0.230, eye + 0.004), (0.005, 0.014, 0.014))
    k.bead("machine-grille", "machine", "ink", HOUSING, (2.184, 0.165, -0.310), (0.011, 0.092, 0.084))
    k.bead("machine-grille-hub", "machine", "cream", HOUSING, (2.191, 0.165, -0.310), (0.008, 0.032, 0.032))
    for j, y in enumerate((0.110, 0.150, 0.190)):
        k.bar("machine-vent-%d" % (j + 1), "machine", "ink", HOUSING, (1.995, y, -0.426), (2.100, y, -0.426), 0.009)
    k.egg("machine-scrape", "machine", "cream", HOUSING, "x", [(1.822, 0.244, 0.006, 0.004), (1.845, 0.252, 0.017, 0.005), (1.885, 0.262, 0.019, 0.005), (1.925, 0.268, 0.008, 0.004)], cz=-0.430)
    return (
        text("The character: six cocoa pot-bellied bottles with sunflower caps and a grab ring like a crown, a sky and a cherry knob peeping through each crown, crowded in a sky-blue cage behind an ink pearl chain. The little one in the corner may leave: a cream scale and a cherry machine with two gauge eyes wait for it.", "Die Figur: sechs kakaobraune Flaschen mit Bauch, sonnengelben Kappen und einem Griffring wie eine Krone, durch jede Krone schauen ein himmelblauer und ein kirschroter Knopf, gedrängt in einem himmelblauen Käfig hinter einer tintenschwarzen Perlenkette. Die Kleine in der Ecke darf hinaus: eine cremeweiße Waage und eine kirschrote Maschine mit zwei Manometeraugen warten auf sie."),
        text("Guards 222 and 196 mm wide instead of 190 and 170 mm, grab ring 34 mm thick instead of 16 mm, handwheels 58 and 54 mm instead of 44 mm, hoses 20 mm instead of 12 mm, chain of pearls up to 48 mm thick and sagging 30 mm. The bodies swell low and taper to the cap. The outer box is that of the real lot.", "Schutzkragen 222 und 196 mm breit statt 190 und 170 mm, Griffring 34 mm dick statt 16 mm, Handräder 58 und 54 mm statt 44 mm, Schläuche 20 mm statt 12 mm, Perlenkette bis 48 mm dick und 30 mm durchhängend. Die Körper schwellen unten und laufen zur Kappe hin zu. Der äußere Umriss ist der des echten Postens."),
        text("Each guard is an open cup with two cheeks and a ring of two half hoses, both hand openings stay open. Traces of use: torn cream labels without text, the rub of the chain, a scuff, chipped guards, two yellow paint runs, three stamp dots, rusted cherry foot rings and a rust bloom on the runner, a scrape on the machine.", "Jeder Schutzkragen ist ein offener Becher mit zwei Wangen und einem Ring aus zwei halben Schläuchen, beide Grifföffnungen bleiben offen. Gebrauchsspuren: abgerissene cremeweiße Etiketten ohne Text, der Abrieb der Kette, eine Schramme, abgeplatzte Kragen, zwei gelbe Farbläufer, drei Stempelpunkte, kirschrot verrostete Fußringe und eine Rostblüte an der Kufe, ein Kratzer an der Maschine."),
        text("Weld seams, chain links as separate parts, valve stems, ports of the five standing bottles, chequer pattern of the deck.", "Schweißnähte, Kettenglieder als eigene Teile, Ventilspindeln, Anschlüsse der fünf stehenden Flaschen, Riffelmuster des Bodens."),
    )


def toy(k):
    k.pen = 0.08
    for side, z in (("right", -0.400), ("left", 0.400)):
        k.box("runner-" + side, "pallet", "sky", ZINC, 0.340, 0.052, z, 0.336, 0.052, 0.046)
    k.box("deck", "pallet", "sky", ZINC, 0.340, 0.119, 0.0, 0.342, 0.021, 0.500)
    for end, x in (("rear", 0.026), ("front", 0.654)):
        for side, z in (("right", -0.473), ("left", 0.473)):
            k.bar("post-%s-%s" % (end, side), "pallet", "sky", ZINC, (x, 0.150, z), (x, 0.808, z), 0.028)
    for level, y in (("mid", 0.462), ("top", 0.814)):
        k.bar("rail-rear-" + level, "pallet", "sky", ZINC, (0.022, y, -0.455), (0.022, y, 0.455), 0.026)
        for side, z in (("right", -0.478), ("left", 0.478)):
            k.bar("rail-%s-%s" % (side, level), "pallet", "sky", ZINC, (0.040, y, z), (0.640, y, z), 0.026)
    k.bend("chain", "pallet", "ink", ZINC, [(0.658, 0.420 - 0.034 * (1 - (z / 0.455) ** 2), z, (0.010, 0.022, 0.029, 0.022)[j % 4]) for j, z in enumerate(-0.455 + 0.0325 * i for i in range(29))], sagittal=False)
    k.bead("runner-rust", "pallet", "cherry", ZINC, (0.540, 0.046, -0.446), (0.100, 0.034, 0.007))
    for tag, z in BIG:
        stack(k, tag, "body", "shade", GREY, 0.239, z, [(0.000, 0.122), (0.040, 0.126), (0.080, 0.143), (0.160, 0.149), (0.280, 0.146), (0.425, 0.137)])
        stack(k, tag, "shoulder", "sunflower", YELLOW, 0.239, z, [(0.408, 0.142), (0.436, 0.145), (0.470, 0.128), (0.494, 0.096)])
        cup(k, tag, "guard", 0.239, z, [(0.480, 0.102), (0.498, 0.113), (0.548, 0.117), (0.564, 0.109)], [(0.480, 0.088), (0.550, 0.096)])
        well(k, tag, "shade", 0.239, z, 0.508, 0.092)
        knobs(k, tag, 0.239, z, 0.580, 0.036, 0.034, 0.033, sunk=True)
    for tag, z in SMALL:
        stack(k, tag, "body", "shade", GREY, 0.509, z, [(0.000, 0.096), (0.034, 0.100), (0.066, 0.114), (0.130, 0.120), (0.230, 0.117), (0.345, 0.107)])
        stack(k, tag, "shoulder", "sunflower", YELLOW, 0.509, z, [(0.328, 0.112), (0.352, 0.116), (0.380, 0.102), (0.400, 0.076)])
        cup(k, tag, "guard", 0.509, z, [(0.384, 0.088), (0.400, 0.098), (0.452, 0.102), (0.468, 0.094)], [(0.384, 0.075), (0.454, 0.083)])
        well(k, tag, "shade", 0.509, z, 0.412, 0.079)
        knobs(k, tag, 0.509, z, 0.483, 0.033, 0.031, 0.033, sunk=True)
    stack(k, "27-right", "foot", "cherry", GREY, 0.239, -0.310, [(0.000, 0.124), (0.012, 0.133), (0.040, 0.133), (0.054, 0.124)])
    stack(k, "12-service", "foot", "cherry", GREY, 0.509, -0.310, [(0.000, 0.098), (0.012, 0.107), (0.036, 0.107), (0.050, 0.098)])
    stack(k, "12-left", "foot", "cherry", GREY, 0.509, 0.310, [(0.000, 0.098), (0.012, 0.107), (0.036, 0.107), (0.050, 0.098)])
    wrap(k, "27-right", "label", "cream", GREY, 0.239, -0.310, 0.150, 0.180, "near", [(-38, 0.024, 0.010), (-32, 0.048, 0.002), (0, 0.054, 0.0), (22, 0.044, 0.008), (30, 0.020, 0.018)])
    wrap(k, "12-service", "label", "cream", GREY, 0.509, -0.310, 0.120, 0.170, "near", [(-36, 0.018, -0.012), (-28, 0.042, -0.002), (4, 0.046, 0.0), (26, 0.036, 0.008), (34, 0.016, 0.016)])
    wrap(k, "12-mid", "label", "cream", GREY, 0.509, 0.0, 0.120, 0.140, "front", [(-42, 0.020, 0.008), (-34, 0.044, 0.0), (0, 0.050, 0.0), (32, 0.036, 0.008), (42, 0.016, 0.016)])
    wrap(k, "12-left", "chain-rub", "cream", GREY, 0.509, 0.310, 0.119, 0.185, "front", [(-48, 0.010, 0.006), (-34, 0.024, 0.002), (0, 0.027, 0.0), (32, 0.022, 0.004), (46, 0.010, 0.008)])
    wrap(k, "27-right", "drip", "sunflower", YELLOW, 0.239, -0.310, 0.143, 0.390, "near", [(-2, 0.014, 0.014), (6, 0.032, 0.002), (15, 0.040, -0.004), (24, 0.032, 0.002), (32, 0.014, 0.014)], 0.006)
    for strand, w in (("liquid", -0.032), ("vapour", 0.032)):
        k.own_rope("hose-%s-1" % strand, "hose-1", "ink", RUBBER, (0.004, 0.0, w), (0.400, 0.0, w), 0.012)
        k.own_rope("hose-%s-3" % strand, "hose-3", "ink", RUBBER, (0.0, 0.0, w), (0.394, 0.0, w), 0.012)
    k.own("hose-saddle", "hose-2", "ink", RUBBER, [(-0.012, 0.0, 0.009, 0.040), (0.0, 0.0, 0.013, 0.045), (0.070, 0.0, 0.013, 0.045), (0.082, 0.0, 0.009, 0.040)], exponent=4)
    for id in ("hose-liquid-1", "hose-liquid-3", "hose-vapour-1", "hose-vapour-3", "hose-saddle"):
        k.near[id].update(e=-0.060)
    for side, z in (("right", -0.180), ("left", 0.180)):
        k.egg("fork-" + side, "forks", "ink", FORK, "x", [(-0.120, 0.022, 0.020, 0.048), (-0.070, 0.022, 0.022, 0.052), (0.600, 0.021, 0.021, 0.052), (0.720, 0.013, 0.011, 0.038)], exponent=5, cz=z)
        k.egg("fork-%s-shank" % side, "forks", "ink", FORK, "y", [(0.008, -0.106, 0.021, 0.048), (0.040, -0.108, 0.024, 0.052), (0.420, -0.112, 0.024, 0.052), (0.464, -0.116, 0.020, 0.046)], exponent=5, cz=z)
    k.box("platform", "scale", "cream", PLATE, 0.940, 0.025, -0.310, 0.124, 0.025, 0.124)
    k.box("display", "scale", "ink", SCREEN, 0.940, 0.018, -0.080, 0.090, 0.018, 0.060)
    k.box("display-screen", "scale", "grass", SCREEN, 0.940, 0.036, -0.080, 0.064, 0.004, 0.034)
    k.egg("machine-housing", "machine", "cherry", HOUSING, "y", [(0.018, 1.984, 0.188, 0.106), (0.050, 1.984, 0.206, 0.122), (0.180, 1.984, 0.206, 0.124), (0.290, 1.980, 0.194, 0.116), (0.324, 1.980, 0.174, 0.100)], exponent=6, cz=-0.310)
    for end, x in (("rear", 1.830), ("front", 2.136)):
        k.bar("machine-foot-" + end, "machine", "ink", RUBBER, (x, 0.022, -0.385), (x, 0.022, -0.235), 0.022)
    k.bend("machine-handle", "machine", "ink", HOUSING, [(1.856, 0.300, -0.310, 0.017), (1.866, 0.348, -0.310, 0.017), (1.905, 0.374, -0.310, 0.018), (1.985, 0.380, -0.310, 0.020), (2.065, 0.374, -0.310, 0.018), (2.104, 0.348, -0.310, 0.017), (2.114, 0.300, -0.310, 0.017)])
    k.bar("machine-ports", "machine", "sunflower", BRASS, (1.783, 0.272, -0.344), (1.783, 0.272, -0.276), 0.021)
    for strand, eye in (("liquid", -0.372), ("vapour", -0.248)):
        k.bead("machine-gauge-" + strand, "machine", "cream", SCREEN, (1.782, 0.190, eye), (0.016, 0.044, 0.044))
    k.bead("machine-grille", "machine", "ink", HOUSING, (2.184, 0.165, -0.310), (0.011, 0.096, 0.086))
    k.bead("machine-grille-hub", "machine", "cream", HOUSING, (2.192, 0.165, -0.310), (0.008, 0.040, 0.040))
    for j, y in enumerate((0.115, 0.175)):
        k.bar("machine-vent-%d" % (j + 1), "machine", "ink", HOUSING, (1.985, y, -0.428), (2.095, y, -0.428), 0.012)
    return (
        text("The toy: six cocoa bottles with sunflower egg-cup caps, a sky and a cherry knob peeping over each rim, in a sky-blue cage with a pearl chain; beside it a cream scale and a cherry machine with an ink handle.", "Das Spielzeug: sechs kakaobraune Flaschen mit sonnengelben Eierbecherkappen, über jeden Rand schauen ein himmelblauer und ein kirschroter Knopf, in einem himmelblauen Käfig mit Perlenkette; daneben eine cremeweiße Waage und eine kirschrote Maschine mit tintenschwarzem Griff."),
        text("Guards 234 and 204 mm wide instead of 190 and 170 mm, knobs 68 and 62 mm instead of 44 mm and raised over the rim, posts and rails 52 to 56 mm instead of 40 mm, hoses 24 mm instead of 12 mm, pearls of the chain up to 58 mm.", "Schutzkragen 234 und 204 mm breit statt 190 und 170 mm, Knöpfe 68 und 62 mm statt 44 mm und über den Rand gehoben, Pfosten und Riegel 52 bis 56 mm statt 40 mm, Schläuche 24 mm statt 12 mm, Perlen der Kette bis 58 mm."),
        text("Band, cheeks and ring are one open cup with a cocoa well, the foot is part of the body unless it is rusted, the top piece of both hoses is one saddle. Traces of use: torn labels, the rub of the chain, one paint run, three rusted foot rings, a rust bloom on the runner.", "Band, Wangen und Ring sind ein offener Becher mit kakaobraunem Grund, der Fuß gehört zum Körper, solange er nicht verrostet ist, das obere Stück beider Schläuche ist ein Sattel. Gebrauchsspuren: abgerissene Etiketten, der Abrieb der Kette, ein Farbläufer, drei verrostete Fußringe, eine Rostblüte an der Kufe."),
        text("Hand openings, valve blocks and ports, hose fittings, stamp dots, chips, scuff, deck plate, cable and feet of the scale, gauge needles.", "Grifföffnungen, Ventilblöcke und Anschlüsse, Schlauchverschraubungen, Stempelpunkte, Abplatzungen, Schramme, Bodenblech, Kabel und Füße der Waage, Manometerzeiger."),
    )


def pictogram(k):
    k.pen = 0.05
    for side, z in (("right", -0.395), ("left", 0.395)):
        k.box("runner-" + side, "pallet", "sky", ZINC, 0.340, 0.050, z, 0.336, 0.050, 0.055)
    k.box("deck", "pallet", "sky", ZINC, 0.340, 0.112, 0.0, 0.342, 0.030, 0.500)
    for end, x in (("rear", 0.034), ("front", 0.646)):
        for side, z in (("right", -0.465), ("left", 0.465)):
            k.bar("post-%s-%s" % (end, side), "pallet", "sky", ZINC, (x, 0.150, z), (x, 0.800, z), 0.036)
    k.bar("rail-rear-top", "pallet", "sky", ZINC, (0.028, 0.808, -0.450), (0.028, 0.808, 0.450), 0.034)
    for side, z in (("right", -0.468), ("left", 0.468)):
        k.bar("rail-%s-top" % side, "pallet", "sky", ZINC, (0.040, 0.808, z), (0.640, 0.808, z), 0.034)
        k.bar("rail-%s-mid" % side, "pallet", "sky", ZINC, (0.040, 0.466, z), (0.640, 0.466, z), 0.030)
    k.bend("chain", "pallet", "ink", ZINC, [(0.656, 0.420 - 0.040 * (1 - (z / 0.450) ** 2), z, 0.022) for z in (-0.450, -0.360, -0.260, -0.130, 0.0, 0.130, 0.260, 0.360, 0.450)], sagittal=False)
    for tag, z in BIG:
        stack(k, tag, "body", "shade", GREY, 0.239, z, [(0.000, 0.124), (0.070, 0.141), (0.160, 0.149), (0.290, 0.146), (0.425, 0.136)])
        cup(k, tag, "cap", 0.239, z, [(0.398, 0.143), (0.436, 0.146), (0.482, 0.116), (0.536, 0.123), (0.556, 0.112)], [(0.496, 0.088), (0.540, 0.096)], floor=0.496)
        well(k, tag, "ink", 0.239, z, 0.504, 0.086)
        knobs(k, tag, 0.239, z, 0.572, 0.041, 0.040, 0.041, sunk=True)
    for tag, z in SMALL:
        stack(k, tag, "body", "shade", GREY, 0.509, z, [(0.000, 0.098), (0.060, 0.113), (0.130, 0.121), (0.230, 0.118), (0.345, 0.107)])
        cup(k, tag, "cap", 0.509, z, [(0.316, 0.114), (0.350, 0.118), (0.390, 0.098), (0.440, 0.108), (0.458, 0.099)], [(0.402, 0.076), (0.442, 0.083)], floor=0.402)
        well(k, tag, "ink", 0.509, z, 0.410, 0.074)
        knobs(k, tag, 0.509, z, 0.475, 0.038, 0.037, 0.041, sunk=True)
    wrap(k, "27-right", "label", "cream", GREY, 0.239, -0.310, 0.150, 0.170, "near", [(-42, 0.034, 0.008), (-32, 0.058, 0.0), (0, 0.064, 0.0), (28, 0.050, 0.006), (38, 0.026, 0.016)], 0.006)
    wrap(k, "12-mid", "label", "cream", GREY, 0.509, 0.0, 0.121, 0.130, "front", [(-48, 0.030, 0.008), (-36, 0.054, 0.0), (0, 0.060, 0.0), (34, 0.046, 0.008), (46, 0.022, 0.016)], 0.006)
    stack(k, "12-service", "foot", "cherry", GREY, 0.509, -0.310, [(0.000, 0.102), (0.018, 0.114), (0.056, 0.116), (0.074, 0.108)])
    k.own_rope("hose-strand-1", "hose-1", "ink", RUBBER, (0.010, 0.0, 0.0), (0.400, 0.0, 0.0), 0.020)
    k.own_rope("hose-strand-2", "hose-2", "ink", RUBBER, (0.0, 0.0, 0.0), (0.070, 0.0, 0.0), 0.020)
    k.own_rope("hose-strand-3", "hose-3", "ink", RUBBER, (0.0, 0.0, 0.0), (0.390, 0.0, 0.0), 0.020)
    for link in ("1", "2", "3"):
        k.near["hose-strand-" + link].update(e=-0.060)
    for side, z in (("right", -0.180), ("left", 0.180)):
        k.egg("fork-" + side, "forks", "ink", FORK, "x", [(-0.120, 0.024, 0.022, 0.050), (-0.060, 0.024, 0.024, 0.056), (0.620, 0.023, 0.023, 0.056), (0.720, 0.015, 0.013, 0.042)], exponent=5, cz=z)
        k.egg("fork-%s-shank" % side, "forks", "ink", FORK, "y", [(0.008, -0.098, 0.024, 0.050), (0.050, -0.100, 0.028, 0.056), (0.420, -0.100, 0.028, 0.056), (0.466, -0.102, 0.024, 0.050)], exponent=5, cz=z)
    k.box("platform", "scale", "cream", PLATE, 0.940, 0.030, -0.310, 0.130, 0.030, 0.130)
    k.near["platform"].update(e=0.100)
    k.box("display", "scale", "grass", SCREEN, 0.940, 0.026, -0.080, 0.092, 0.026, 0.062)
    k.egg("machine-housing", "machine", "cherry", HOUSING, "y", [(0.000, 1.985, 0.190, 0.110), (0.050, 1.985, 0.208, 0.126), (0.180, 1.985, 0.208, 0.128), (0.285, 1.982, 0.196, 0.120), (0.322, 1.982, 0.174, 0.102)], exponent=6, cz=-0.310)
    k.bend("machine-handle", "machine", "ink", HOUSING, [(1.854, 0.300, -0.310, 0.022), (1.860, 0.336, -0.310, 0.022), (1.886, 0.362, -0.310, 0.023), (1.930, 0.373, -0.310, 0.025), (1.985, 0.375, -0.310, 0.026), (2.040, 0.373, -0.310, 0.025), (2.084, 0.362, -0.310, 0.023), (2.110, 0.336, -0.310, 0.022), (2.116, 0.300, -0.310, 0.022)])
    k.bar("machine-ports", "machine", "sunflower", BRASS, (1.790, 0.262, -0.345), (1.790, 0.262, -0.275), 0.032)
    k.bead("machine-grille", "machine", "ink", HOUSING, (2.186, 0.165, -0.310), (0.012, 0.100, 0.088))
    return (
        text("The pictogram: two rows of cocoa bottles with sunflower egg cups, each with a sky and a cherry ball in it, a sky-blue frame with one ink chain, a cream scale and a cherry machine.", "Das Piktogramm: zwei Reihen kakaobrauner Flaschen mit sonnengelben Eierbechern, in jedem eine himmelblaue und eine kirschrote Kugel, ein himmelblauer Rahmen mit einer tintenschwarzen Kette, eine cremeweiße Waage und eine kirschrote Maschine."),
        text("Guards 246 and 216 mm wide instead of 190 and 170 mm, knobs 80 and 74 mm instead of 44 mm, posts 72 mm and rails 60 to 68 mm instead of 40 mm, both hoses one strand of 40 mm, the platform 60 mm high instead of 45 mm.", "Schutzkragen 246 und 216 mm breit statt 190 und 170 mm, Knöpfe 80 und 74 mm statt 44 mm, Pfosten 72 mm und Riegel 60 bis 68 mm statt 40 mm, beide Schläuche ein Strang von 40 mm, die Plattform 60 mm hoch statt 45 mm."),
        text("Shoulder and guard are one cap with an open cup and an ink well, two hoses are one strand, the machine stands without feet. Traces of use: two torn labels and the rusted foot ring of the bottle that travels.", "Schulter und Schutzkragen sind eine Kappe mit offenem Becher und tintenschwarzem Grund, zwei Schläuche sind ein Strang, die Maschine steht ohne Füße. Gebrauchsspuren: zwei abgerissene Etiketten und der verrostete Fußring der Flasche, die reist."),
        text("Rear middle rail, rub of the chain, paint run, rust on the runner, gauges, vents, screen of the scale.", "Hinterer Mittelriegel, Abrieb der Kette, Farbläufer, Rost an der Kufe, Manometer, Lüftungsschlitze, Bildschirm der Waage."),
    )


def confetti(k):
    k.pen = 0.04
    k.box("deck", "pallet", "sky", ZINC, 0.340, 0.070, 0.0, 0.342, 0.070, 0.500)
    k.near["deck"].update(e=0.400)
    for end, x in (("rear", 0.046), ("front", 0.636)):
        for side, z in (("right", -0.452), ("left", 0.452)):
            k.bar("post-%s-%s" % (end, side), "pallet", "sky", ZINC, (x, 0.140, z), (x, 0.792, z), 0.048)
    k.bar("rail-rear-top", "pallet", "sky", ZINC, (0.046, 0.794, -0.440), (0.046, 0.794, 0.440), 0.048)
    for side, z in (("right", -0.452), ("left", 0.452)):
        k.bar("rail-%s-top" % side, "pallet", "sky", ZINC, (0.060, 0.794, z), (0.620, 0.794, z), 0.048)
    k.bend("chain", "pallet", "ink", ZINC, [(0.650, 0.420, -0.440, 0.020), (0.650, 0.392, -0.220, 0.020), (0.650, 0.382, 0.0, 0.020), (0.650, 0.392, 0.220, 0.020), (0.650, 0.420, 0.440, 0.020)], sagittal=False)
    for tag, z in BIG:
        stack(k, tag, "body", "shade", GREY, 0.239, z, [(-0.010, 0.126), (0.080, 0.146), (0.200, 0.150), (0.400, 0.138)])
        stack(k, tag, "cap", "sunflower", YELLOW, 0.239, z, [(0.370, 0.140), (0.420, 0.150), (0.500, 0.140), (0.580, 0.128), (0.614, 0.092)])
    for tag, z in SMALL:
        stack(k, tag, "body", "shade", GREY, 0.509, z, [(-0.010, 0.104), (0.070, 0.120), (0.170, 0.124), (0.320, 0.114)])
        stack(k, tag, "cap", "sunflower", YELLOW, 0.509, z, [(0.290, 0.116), (0.335, 0.126), (0.410, 0.120), (0.484, 0.110), (0.516, 0.080)])
    wrap(k, "27-right", "label", "cream", GREY, 0.239, -0.310, 0.152, 0.190, "near", [(-72, 0.074, 0.0), (-40, 0.076, 0.0), (0, 0.076, 0.0), (26, 0.070, -0.004), (44, 0.050, -0.022), (58, 0.030, -0.042), (66, 0.012, -0.058)], 0.006)
    k.own_rope("hose-strand-1", "hose-1", "ink", RUBBER, (0.030, 0.0, 0.0), (0.400, 0.0, 0.0), 0.024)
    k.own_rope("hose-strand-2", "hose-2", "ink", RUBBER, (0.0, 0.0, 0.0), (0.070, 0.0, 0.0), 0.024)
    k.own_rope("hose-strand-3", "hose-3", "ink", RUBBER, (0.0, 0.0, 0.0), (0.380, 0.0, 0.0), 0.024)
    for link in ("1", "2", "3"):
        k.near["hose-strand-" + link].update(e=-0.060)
    for side, z in (("right", -0.180), ("left", 0.180)):
        k.egg("fork-" + side, "forks", "ink", FORK, "x", [(-0.110, 0.030, 0.028, 0.056), (-0.040, 0.030, 0.030, 0.062), (0.640, 0.030, 0.030, 0.062), (0.720, 0.024, 0.022, 0.050)], exponent=4, cz=z)
        k.egg("fork-%s-shank" % side, "forks", "ink", FORK, "y", [(0.010, -0.098, 0.034, 0.056), (0.060, -0.098, 0.040, 0.062), (0.410, -0.098, 0.040, 0.062), (0.470, -0.098, 0.034, 0.054)], exponent=4, cz=z)
    k.box("platform", "scale", "cream", PLATE, 0.940, 0.045, -0.270, 0.140, 0.045, 0.180)
    k.near["platform"].update(e=0.100)
    k.egg("machine-housing", "machine", "cherry", HOUSING, "y", [(0.000, 1.985, 0.190, 0.116), (0.060, 1.985, 0.210, 0.134), (0.200, 1.985, 0.210, 0.134), (0.320, 1.985, 0.180, 0.112)], exponent=5, cz=-0.310)
    k.bend("machine-handle", "machine", "ink", HOUSING, [(1.866, 0.300, -0.310, 0.028), (1.878, 0.334, -0.310, 0.028), (1.915, 0.356, -0.310, 0.030), (1.985, 0.362, -0.310, 0.032), (2.055, 0.356, -0.310, 0.030), (2.092, 0.334, -0.310, 0.028), (2.104, 0.300, -0.310, 0.028)])
    return (
        text("The confetti: six cocoa beans with sunflower caps in a sky-blue frame, a cream cushion and a cherry block beside it.", "Das Konfetti: sechs Kakaobohnen mit sonnengelben Kappen in einem himmelblauen Rahmen, daneben ein cremeweißes Kissen und ein kirschroter Block."),
        text("Posts and rails 96 mm instead of 40 mm, chain 40 mm, both hoses one strand of 48 mm, caps 300 and 252 mm wide, the platform 90 mm high instead of 45 mm, the label a band 150 mm high round half the bottle, torn off slanting at one end.", "Pfosten und Riegel 96 mm statt 40 mm, Kette 40 mm, beide Schläuche ein Strang von 48 mm, Kappen 300 und 252 mm breit, die Plattform 90 mm hoch statt 45 mm, das Etikett ein 150 mm hohes Band um die halbe Flasche, an einem Ende schräg abgerissen."),
        text("Runners and deck are one cushion, shoulder and guard one closed cap, platform and display one cushion. The travelling bottle, the three hose links, forks, scale and machine stay figures of their own. One trace of use remains: the torn label.", "Kufen und Boden sind ein Kissen, Schulter und Schutzkragen eine geschlossene Kappe, Plattform und Anzeige ein Kissen. Die reisende Flasche, die drei Schlauchglieder, Gabeln, Waage und Maschine bleiben eigene Figuren. Eine Gebrauchsspur bleibt: das abgerissene Etikett."),
        text("Knobs, middle rails, rust, ports, grille, display.", "Knöpfe, Mittelriegel, Rost, Anschlüsse, Lüftergitter, Anzeige."),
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
