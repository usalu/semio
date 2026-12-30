"""🍄 Goofy used roof exhaust fan: every number placed by hand (rest-pose metres: ahead, up, left).

Usage: python3 used-roof-exhaust-fan.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-roof-exhaust-fan.md
"""
import math
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from c_kit import X, Y, Z, cross, n
from objects_board import Board, text

SLUG = "🧱️components/used-roof-exhaust-fan"
HAT, ZINC, MOTOR, CASE, CABLE, WOOD, BAND, WEB = "aluminium", "galvanised-steel", "motor-housing", "grey-plastic", "cable-sheath", "softwood", "steel-strap", "polyester-webbing"
SIDES = (("left", 1), ("right", -1))
EYE = ((-1.0, 0.0), (-0.90, 0.22), (-0.76, 0.45), (-0.58, 0.66), (-0.38, 0.84), (-0.18, 0.96), (0.0, 1.0), (0.18, 0.96), (0.38, 0.84), (0.58, 0.66), (0.76, 0.45), (0.90, 0.22), (1.0, 0.0))
CORNERS = ((1, 1), (-1, 1), (-1, -1), (1, -1))


def hat(k, rows, inner):
    """🍄 The hollow hat: rows of (up, radius) from the rim to the crown, the inner skin back down."""
    k.lathe("cowl", "unit", "sky", HAT, (0.0, 0.0, 0.0), Y, [*rows, (rows[-1][0], 0.0), (inner[0][0], 0.0), *inner, rows[0]])
    turn = k.rotation("unit", X, Z)
    k._both("cowl", "unit", "sky", HAT, "body", [{"at": k.point("unit", (0.0, y, 0.0)), "rx": n(r), "ry": n(r), "rotation": turn} for y, r in rows], (0.0, 0.48, 0.0), dict(e=0.35, f=0.35), solid=False)


def spot(k, id, sw, azimuth, y, reach, lean, wide, tall, half=0.012):
    """🔘 A flat lens lying on the hat: azimuth and lean of its normal in degrees."""
    a, b = math.radians(azimuth), math.radians(lean)
    out = (math.cos(b) * math.cos(a), math.sin(b), math.cos(b) * math.sin(a))
    side = (-math.sin(a), 0.0, math.cos(a))
    turn, c = k.rotation("unit", side, cross(out, side)), (reach * math.cos(a), y, reach * math.sin(a))
    sections = [{"at": k.point("unit", tuple(c[i] + out[i] * half * t for i in range(3))), "rx": n(wide * math.sqrt(1 - t * t)), "ry": n(tall * math.sqrt(1 - t * t)), "rotation": turn} for t in (-0.95, -0.6, 0.0, 0.6, 0.95)]
    k._both(id, "unit", sw, HAT, "body", sections, c, dict(e=0.45 if c[2] < 0 else 0.0, f=0.45 if c[0] > 0 else 0.0, p=0.2))


def hoop(k, id, bone, sw, mat, y, radius, half, tall, near=None):
    """🍩 A fat closed ring about the height."""
    sections = []
    for d in range(0, 361, 15):
        out = (math.cos(math.radians(d)), 0.0, math.sin(math.radians(d)))
        sections.append({"at": k.point(bone, (radius * out[0], y, radius * out[2])), "rx": n(half), "ry": n(tall), "exponent": 3, "rotation": k.rotation(bone, out, Y)})
    k._both(id, bone, sw, mat, "body", sections, (0.0, y, 0.0), near)


def tray(k, id, bone, sw, mat, x, y0, y1, outer, wide, near=None):
    """🖼️ A square ring with soft corners, open in the middle: half side `outer`, bar width `wide`."""
    soft, sections = 0.012, []
    pivot = outer - wide - soft
    for q, (sx, sz) in enumerate(CORNERS):
        for step in range(9):
            a = math.radians(90 * q + 11.25 * step)
            out = (math.cos(a), 0.0, math.sin(a))
            reach = (soft + wide) / (abs(out[0]) ** 14 + abs(out[2]) ** 14) ** (1 / 14)
            mid = (soft + reach) / 2
            sections.append({"at": k.point(bone, (x + sx * pivot + mid * out[0], (y0 + y1) / 2, sz * pivot + mid * out[2])), "rx": n((reach - soft) / 2), "ry": n((y1 - y0) / 2), "exponent": 6, "rotation": k.rotation(bone, out, Y)})
    k._both(id, bone, sw, mat, "body", [*sections, sections[0]], (x, (y0 + y1) / 2, 0.0), near)


def strap(k, x, r, path):
    """🎀 The cut steel strap in two halves, deck edge to crown: stations of (up, left)."""
    for tag, s in SIDES:
        k.bend("strap-" + tag, "strap-" + tag, "ink", BAND, [(x, y, s * z, r) for y, z in path], sagittal=False, near=dict(e=0.6 if s < 0 else 0.0, f=0.4, p=0.5))


def legs(k, r, path, run):
    """🪢 A lifting strap as run and two legs: stations of (ahead, up)."""
    for tag, s in SIDES:
        k.bar("sling-%s-run" % tag, "sling-" + tag, "grass", WEB, (-run[0], run[1], s * 0.1875), (run[0], run[1], s * 0.1875), r)
        k.near["sling-%s-run" % tag] = dict(e=-0.6, f=-0.6)
        for end, d in (("front", 1), ("rear", -1)):
            k.bend("sling-%s-leg-%s" % (tag, end), "sling-" + tag, "grass", WEB, [(d * x, y, s * 0.1875, r) for x, y in path], sagittal=False, near=dict(e=0.5 if s < 0 else 0.0, f=0.3 if d > 0 else 0.0, p=0.4))


def eyes(k, r, half, apex):
    """👁️ The folding eyes of the lifting straps, typed in the frame of their bones."""
    for tag, s in SIDES:
        k.own_bend("sling-%s-eye" % tag, "sling-%s-eye" % tag, "grass", WEB, [(half * a, apex * b, 0.0, r) for a, b in EYE], near=dict(e=0.6 if s < 0 else 0.0, f=0.45, p=0.45))


def cage(k, turns, radius, y0, y1, r):
    for j, d in enumerate(turns):
        x, z = radius * math.cos(math.radians(d)), radius * math.sin(math.radians(d))
        k.bar("guard-wire-%d" % (j + 1), "guard", "ink", ZINC, (x, y0, z), (x, y1, z), r)


def paddles(k, count, y0, y1, r0, r1, lean, r):
    for j in range(count):
        a = 0.35 + 2 * math.pi * j / count
        k.bar("blade-%d" % (j + 1), "impeller", "cherry", ZINC, (r0 * math.cos(a), y0, r0 * math.sin(a)), (r1 * math.cos(a + lean), y1, r1 * math.sin(a + lean)), r)


def character(k):
    k.pen = 0.07
    for j, z in enumerate((-0.250, 0.000, 0.250)):
        k.box("bottom-board-%d" % (j + 1), "pallet", "sunflower", WOOD, 0.0, 0.013, z, 0.400, 0.013, 0.050)
        for i, x in enumerate((-0.350, 0.000, 0.350)):
            k.box("block-%d-%d" % (i + 1, j + 1), "pallet", "shade", WOOD, x, 0.061, z, 0.050, 0.036, 0.048)
    for i, x in enumerate((-0.350, 0.000, 0.350)):
        k.box("stringer-%d" % (i + 1), "pallet", "shade", WOOD, x, 0.108, 0.0, 0.050, 0.012, 0.300)
    for j, z in enumerate((-0.250, -0.125, 0.000, 0.125, 0.250)):
        k.box("deck-board-%d" % (j + 1), "pallet", "sunflower", WOOD, 0.0, 0.132, z, 0.400, 0.012, 0.049)
    k.bend("deck-crack", "pallet", "ink", WOOD, [(-0.397, 0.143, 0.262, 0.005), (-0.355, 0.143, 0.248, 0.006), (-0.310, 0.143, 0.258, 0.004)], sagittal=False)
    k.bend("board-split", "pallet", "ink", WOOD, [(0.150, 0.010, -0.299, 0.002), (0.205, 0.014, -0.299, 0.003), (0.270, 0.011, -0.299, 0.002)], sagittal=False)
    tray(k, "base-plate", "unit", "cream", ZINC, 0.0, 0.144, 0.178, 0.2975, 0.170)
    for j, (sx, sz) in enumerate(CORNERS):
        k.bead("cut-screw-%d" % (j + 1), "unit", "shade", ZINC, (sx * 0.266, 0.180, sz * 0.266), (0.022, 0.014, 0.022))
        k.bar("post-%d" % (j + 1), "unit", "shade", ZINC, (sx * 0.190, 0.176, sz * 0.190), (sx * 0.190, 0.398, sz * 0.190), 0.012)
    hoop(k, "inlet-nozzle", "unit", "shade", ZINC, 0.204, 0.156, 0.030, 0.030)
    k.egg("top-plate", "unit", "shade", ZINC, "y", [(0.396, 0.0, 0.285, 0.285), (0.402, 0.0, 0.294, 0.294), (0.408, 0.0, 0.285, 0.285)])
    k.egg("motor", "unit", "ink", MOTOR, "y", [(0.407, 0.0, 0.070, 0.070), (0.425, 0.0, 0.088, 0.088), (0.540, 0.0, 0.088, 0.088), (0.572, 0.0, 0.055, 0.055)], near=dict(p=-0.4))
    hoop(k, "shroud", "impeller", "sunflower", ZINC, 0.256, 0.170, 0.024, 0.014)
    paddles(k, 7, 0.268, 0.345, 0.150, 0.172, 0.42, 0.022)
    k.egg("back-plate", "impeller", "cherry", ZINC, "y", [(0.345, 0.0, 0.186, 0.186), (0.354, 0.0, 0.200, 0.200), (0.364, 0.0, 0.186, 0.186)])
    k.egg("hub", "impeller", "ink", ZINC, "y", [(0.300, 0.0, 0.026, 0.026), (0.318, 0.0, 0.040, 0.040), (0.350, 0.0, 0.044, 0.044)])
    for j, y in enumerate((0.206, 0.262, 0.318)):
        hoop(k, "guard-hoop-%d" % (j + 1), "guard", "ink", ZINC, y, 0.288, 0.005, 0.005, dict(e=0.3, f=0.3))
    cage(k, range(15, 360, 30), 0.288, 0.180, 0.352, 0.005)
    hat(k, [(0.344, 0.350), (0.350, 0.367), (0.366, 0.375), (0.394, 0.370), (0.434, 0.350), (0.459, 0.328), (0.484, 0.302), (0.509, 0.272), (0.534, 0.245), (0.559, 0.220), (0.584, 0.185), (0.604, 0.135), (0.616, 0.085), (0.624, 0.020)],
        [(0.608, 0.060), (0.594, 0.125), (0.574, 0.176), (0.548, 0.212), (0.500, 0.264), (0.450, 0.318), (0.390, 0.354), (0.352, 0.350)])
    spot(k, "chalk-1", "cream", -118, 0.448, 0.340, 38, 0.058, 0.040)
    spot(k, "chalk-2", "cream", -18, 0.440, 0.347, 34, 0.036, 0.030)
    spot(k, "chalk-3", "cream", 152, 0.500, 0.284, 45, 0.062, 0.046)
    spot(k, "bird-dropping", "cream", -150, 0.592, 0.165, 62, 0.034, 0.040, 0.014)
    spot(k, "bird-dropping-eye", "ink", -150, 0.603, 0.170, 62, 0.012, 0.014, 0.008)
    k.bar("grease-run-1", "unit", "shade", HAT, (-0.040, 0.376, -0.374), (-0.040, 0.318, -0.374), 0.010, 0.014)
    k.bar("grease-run-2", "unit", "shade", HAT, (-0.098, 0.376, -0.362), (-0.098, 0.344, -0.362), 0.010, 0.013)
    k.bar("grease-run-3", "unit", "shade", HAT, (0.352, 0.376, 0.130), (0.352, 0.326, 0.130), 0.010, 0.014)
    for run in (1, 2):
        k.near["grease-run-%d" % run] = dict(e=0.4)
    k.near["grease-run-3"] = dict(f=0.4)
    k.box("switch-bracket", "unit", "shade", ZINC, 0.302, 0.228, 0.0, 0.007, 0.082, 0.050)
    k.box("switch-box", "unit", "sunflower", CASE, 0.335, 0.250, 0.0, 0.032, 0.054, 0.045)
    k.bead("switch-knob", "unit", "cherry", CASE, (0.372, 0.250, 0.0), (0.015, 0.029, 0.029))
    k.bend("cable-tail", "unit", "ink", CABLE, [(0.336, 0.200, 0.018, 0.008), (0.344, 0.182, 0.020, 0.008), (0.332, 0.166, 0.018, 0.008), (0.342, 0.153, 0.020, 0.006)], sagittal=False)
    k.bar("cable-motor", "unit", "ink", CABLE, (0.334, 0.300, -0.020), (0.326, 0.392, -0.020), 0.007)
    strap(k, 0.150, 0.008, [(0.124, 0.302), (0.146, 0.304), (0.344, 0.350), (0.394, 0.352), (0.434, 0.330), (0.459, 0.306), (0.484, 0.276), (0.509, 0.241), (0.534, 0.206), (0.565, 0.168), (0.592, 0.112), (0.605, 0.055), (0.609, 0.002)])
    k.box("strap-seal", "strap-left", "sunflower", BAND, 0.150, 0.613, 0.028, 0.020, 0.010, 0.026)
    k.near["strap-seal"] = dict(e=0.8, f=0.5, p=0.6)
    legs(k, 0.012, [(0.309, 0.146), (0.313, 0.180), (0.335, 0.346), (0.334, 0.394), (0.310, 0.434), (0.283, 0.459), (0.249, 0.484), (0.208, 0.511), (0.168, 0.539), (0.130, 0.563)], (0.300, 0.133))
    eyes(k, 0.012, 0.130, 0.240)
    k.own_bend("sling-link", "sling-left-eye", "cream", ZINC, [(0.030 * math.cos(a), 0.256 + 0.030 * math.sin(a), 0.0, 0.009) for a in (math.radians(d) for d in range(0, 361, 30))], near=dict(f=0.5, p=0.5))
    tray(k, "curb-flange", "curb", "cream", ZINC, -0.960, 0.000, 0.028, 0.420, 0.150, dict(e=-0.7))
    tray(k, "curb-wall", "curb", "sky", ZINC, -0.960, 0.020, 0.394, 0.284, 0.048, dict(e=-0.7))
    tray(k, "curb-frame", "curb", "sunflower", WOOD, -0.960, 0.392, 0.428, 0.288, 0.054, dict(e=-0.7))
    return (
        text("The character: a fat blue toadstool hat with cream chalk spots over a cage of ink wires, in it a cherry squirrel wheel on a yellow ring; a yellow switch with a cherry nose, two green lifting straps and one black strap over the hat; the hollow blue curb with its fresh yellow frame waits behind.", "Der Charakter: ein dicker blauer Pilzhut mit cremeweißen Kreideflecken über einem Käfig aus Tintendrähten, darin ein kirschrotes Hamsterrad auf gelbem Ring; ein gelber Schalter mit kirschroter Nase, zwei grüne Hebebänder und ein schwarzes Band über dem Hut; dahinter wartet der hohle blaue Sockel mit frischem gelbem Rahmen."),
        text("The hat bulges by up to 20 mm more than the spun cowl; blades 44 mm thick instead of 1.5 mm, guard wires 10 mm instead of 4 mm, straps 16 to 24 mm round instead of flat, knob 58 mm instead of 44 mm, curb flange 28 mm high. Pen 0.07 (0.175 mm contour).", "Der Hut wölbt sich um bis zu 20 mm stärker als die gedrückte Haube; Schaufeln 44 mm dick statt 1,5 mm, Korbdrähte 10 mm statt 4 mm, Bänder 16 bis 24 mm rund statt flach, Knebel 58 mm statt 44 mm, Sockelflansch 28 mm hoch. Stift 0,07 (0,175 mm Kontur)."),
        text("Three hoops stand for seven and twelve wires for sixteen; base plate and skirt are one open tray, the curb one hollow wall. Traces of use: three chalk spots and a bird dropping, three grease runs from the rim, four cut screws, the cut cable tail, a cracked and a split board.", "Drei Reifen stehen für sieben und zwölf Drähte für sechzehn; Grundplatte und Schürze sind eine offene Wanne, der Sockel eine hohle Wand. Gebrauchsspuren: drei Kreideflecken und ein Vogelklecks, drei Fettläufer am Rand, vier abgetrennte Schrauben, das abgeschnittene Kabelende, ein gerissenes und ein gespaltenes Brett."),
        text("Cowl brackets, shaft, insulation layers of the curb, strap below the deck, grinder marks and the scratch under the strap.", "Haubenhalter, Welle, Dämmschichten des Sockels, Band unter dem Deck, Schleifspuren und der Kratzer unter dem Band."),
    )


def toy(k):
    k.pen = 0.055
    for j, z in enumerate((-0.248, 0.248)):
        k.box("bottom-board-%d" % (j + 1), "pallet", "sunflower", WOOD, 0.0, 0.019, z, 0.400, 0.019, 0.052)
        for i, x in enumerate((-0.342, 0.000, 0.342)):
            k.box("block-%d-%d" % (i + 1, j + 1), "pallet", "shade", WOOD, x, 0.059, z, 0.058, 0.024, 0.050)
    for i, x in enumerate((-0.342, 0.000, 0.342)):
        k.box("stringer-%d" % (i + 1), "pallet", "shade", WOOD, x, 0.093, 0.0, 0.058, 0.012, 0.300)
    for j, (z, rz) in enumerate(((-0.255, 0.045), (0.000, 0.165), (0.255, 0.045))):
        k.box("deck-board-%d" % (j + 1), "pallet", "sunflower", WOOD, 0.0, 0.123, z, 0.400, 0.021, rz)
    tray(k, "base-plate", "unit", "cream", ZINC, 0.0, 0.144, 0.184, 0.2975, 0.168)
    for j, (sx, sz) in enumerate(CORNERS):
        k.bead("cut-screw-%d" % (j + 1), "unit", "shade", ZINC, (sx * 0.264, 0.186, sz * 0.264), (0.027, 0.018, 0.027))
    hoop(k, "inlet-nozzle", "unit", "shade", ZINC, 0.208, 0.152, 0.032, 0.028)
    k.egg("top-plate", "unit", "shade", ZINC, "y", [(0.392, 0.0, 0.280, 0.280), (0.400, 0.0, 0.292, 0.292), (0.408, 0.0, 0.280, 0.280)])
    k.egg("motor", "unit", "ink", MOTOR, "y", [(0.406, 0.0, 0.075, 0.075), (0.430, 0.0, 0.092, 0.092), (0.535, 0.0, 0.090, 0.090), (0.568, 0.0, 0.055, 0.055)], near=dict(p=-0.4))
    paddles(k, 5, 0.262, 0.340, 0.145, 0.168, 0.42, 0.030)
    k.egg("back-plate", "impeller", "cherry", ZINC, "y", [(0.336, 0.0, 0.188, 0.188), (0.350, 0.0, 0.205, 0.205), (0.364, 0.0, 0.188, 0.188)])
    hoop(k, "shroud", "impeller", "sunflower", ZINC, 0.254, 0.168, 0.028, 0.020)
    for j, y in enumerate((0.222, 0.300)):
        hoop(k, "guard-hoop-%d" % (j + 1), "guard", "ink", ZINC, y, 0.284, 0.006, 0.006, dict(e=0.3, f=0.3))
    cage(k, (22.5, 67.5, 112.5, 157.5, 202.5, 247.5, 292.5, 337.5), 0.284, 0.186, 0.354, 0.006)
    hat(k, [(0.344, 0.350), (0.362, 0.375), (0.398, 0.369), (0.434, 0.350), (0.468, 0.319), (0.502, 0.281), (0.545, 0.234), (0.582, 0.184), (0.604, 0.132), (0.618, 0.074), (0.624, 0.022)],
        [(0.602, 0.050), (0.580, 0.152), (0.538, 0.214), (0.488, 0.268), (0.438, 0.320), (0.392, 0.348), (0.354, 0.345)])
    spot(k, "chalk-1", "cream", -118, 0.448, 0.340, 38, 0.066, 0.048, 0.014)
    spot(k, "chalk-2", "cream", 152, 0.500, 0.284, 45, 0.070, 0.054, 0.014)
    spot(k, "bird-dropping", "cream", -150, 0.592, 0.168, 60, 0.042, 0.048, 0.016)
    k.bar("grease-run-1", "unit", "shade", HAT, (-0.050, 0.378, -0.371), (-0.050, 0.314, -0.371), 0.014, 0.019)
    k.near["grease-run-1"] = dict(e=0.4)
    k.bar("grease-run-2", "unit", "shade", HAT, (0.350, 0.378, 0.132), (0.350, 0.322, 0.132), 0.014, 0.019)
    k.near["grease-run-2"] = dict(f=0.4)
    k.box("switch-box", "unit", "sunflower", CASE, 0.330, 0.250, 0.0, 0.034, 0.058, 0.050)
    k.bead("switch-knob", "unit", "cherry", CASE, (0.370, 0.250, 0.0), (0.020, 0.035, 0.035))
    k.bend("cable-tail", "unit", "ink", CABLE, [(0.334, 0.200, 0.018, 0.011), (0.346, 0.180, 0.020, 0.011), (0.334, 0.158, 0.018, 0.009)], sagittal=False)
    strap(k, 0.150, 0.009, [(0.112, 0.304), (0.146, 0.306), (0.344, 0.350), (0.398, 0.351), (0.446, 0.318), (0.496, 0.258), (0.545, 0.192), (0.590, 0.112), (0.607, 0.050), (0.610, 0.002)])
    legs(k, 0.016, [(0.313, 0.150), (0.316, 0.184), (0.334, 0.350), (0.333, 0.398), (0.300, 0.446), (0.232, 0.498), (0.166, 0.541), (0.130, 0.564)], (0.300, 0.128))
    eyes(k, 0.016, 0.130, 0.240)
    tray(k, "curb-flange", "curb", "cream", ZINC, -0.960, 0.000, 0.040, 0.420, 0.150, dict(e=-0.7))
    tray(k, "curb-wall", "curb", "sky", ZINC, -0.960, 0.026, 0.386, 0.281, 0.056, dict(e=-0.7))
    tray(k, "curb-frame", "curb", "sunflower", WOOD, -0.960, 0.382, 0.428, 0.288, 0.066, dict(e=-0.7))
    return (
        text("The toy: a blue toadstool hat with cream spots on a small ink cage, a cherry wheel of five fat paddles inside, yellow switch with a cherry nose, green and black straps over the hat, a hollow blue curb with a yellow rim beside it.", "Das Spielzeug: ein blauer Pilzhut mit cremeweißen Flecken auf kleinem Tintenkäfig, darin ein kirschrotes Rad mit fünf dicken Paddeln, gelber Schalter mit kirschroter Nase, grüne und schwarze Bänder über dem Hut, daneben ein hohler blauer Sockel mit gelbem Rand."),
        text("Blades 60 mm, guard wires 12 mm, strap 18 mm, lifting straps 32 mm, screws 54 mm, knob 70 mm, plate and flange 40 mm high. Pen 0.055 (0.14 mm contour).", "Schaufeln 60 mm, Korbdrähte 12 mm, Stahlband 18 mm, Hebebänder 32 mm, Schrauben 54 mm, Knebel 70 mm, Platte und Flansch 40 mm hoch. Stift 0,055 (0,14 mm Kontur)."),
        text("Two hoops and eight wires, five blades for seven, three deck boards with the two gaps of the lifting straps, six blocks for nine. Traces: two chalk spots, the bird dropping, two grease runs, four cut screws, the cut cable tail.", "Zwei Reifen und acht Drähte, fünf Schaufeln für sieben, drei Deckbretter mit den zwei Fugen der Hebebänder, sechs Klötze für neun. Spuren: zwei Kreideflecken, der Vogelklecks, zwei Fettläufer, vier abgetrennte Schrauben, das abgeschnittene Kabelende."),
        text("Posts, hub, switch bracket, motor cable, seal, steel link, cracks in the boards.", "Stützen, Nabe, Schalterblech, Motorkabel, Plombe, Stahlring, Risse in den Brettern."),
    )


def pictogram(k):
    k.pen = 0.045
    for i, x in enumerate((-0.335, 0.000, 0.335)):
        k.box("foot-%d" % (i + 1), "pallet", "shade", WOOD, x, 0.046, 0.0, 0.065, 0.046, 0.300)
    k.box("deck", "pallet", "sunflower", WOOD, 0.0, 0.117, 0.0, 0.400, 0.027, 0.300)
    tray(k, "base-plate", "unit", "cream", ZINC, 0.0, 0.144, 0.196, 0.2975, 0.160)
    k.egg("top-plate", "unit", "shade", ZINC, "y", [(0.384, 0.0, 0.270, 0.270), (0.397, 0.0, 0.288, 0.288), (0.410, 0.0, 0.270, 0.270)])
    paddles(k, 3, 0.246, 0.330, 0.120, 0.150, 0.50, 0.044)
    k.egg("back-plate", "impeller", "cherry", ZINC, "y", [(0.318, 0.0, 0.180, 0.180), (0.340, 0.0, 0.208, 0.208), (0.362, 0.0, 0.180, 0.180)])
    hoop(k, "guard-hoop", "guard", "ink", ZINC, 0.262, 0.280, 0.007, 0.007, dict(e=0.3, f=0.3))
    cage(k, (30, 90, 150, 210, 270, 330), 0.280, 0.196, 0.356, 0.007)
    hat(k, [(0.344, 0.352), (0.370, 0.375), (0.406, 0.366), (0.446, 0.340), (0.490, 0.296), (0.540, 0.240), (0.582, 0.182), (0.608, 0.116), (0.624, 0.030)],
        [(0.596, 0.040), (0.568, 0.140), (0.512, 0.228), (0.436, 0.314), (0.376, 0.345), (0.358, 0.340)])
    spot(k, "chalk-1", "cream", -122, 0.452, 0.334, 40, 0.086, 0.064, 0.018)
    spot(k, "chalk-2", "cream", 150, 0.512, 0.268, 48, 0.090, 0.070, 0.018)
    k.bar("grease-run-1", "unit", "shade", HAT, (-0.020, 0.380, -0.370), (-0.020, 0.312, -0.370), 0.022, 0.028)
    k.near["grease-run-1"] = dict(e=0.4)
    k.box("switch-box", "unit", "sunflower", CASE, 0.324, 0.256, 0.0, 0.040, 0.066, 0.060)
    k.bead("switch-knob", "unit", "cherry", CASE, (0.368, 0.256, 0.0), (0.026, 0.044, 0.044))
    strap(k, 0.150, 0.009, [(0.092, 0.306), (0.146, 0.308), (0.350, 0.352), (0.392, 0.352), (0.452, 0.312), (0.536, 0.202), (0.598, 0.080), (0.610, 0.004)])
    legs(k, 0.021, [(0.316, 0.166), (0.338, 0.360), (0.334, 0.402), (0.300, 0.450), (0.240, 0.500), (0.178, 0.543), (0.130, 0.570)], (0.300, 0.122))
    eyes(k, 0.021, 0.130, 0.236)
    tray(k, "curb-flange", "curb", "cream", ZINC, -0.960, 0.000, 0.056, 0.420, 0.150, dict(e=-0.7))
    tray(k, "curb-wall", "curb", "sky", ZINC, -0.960, 0.036, 0.374, 0.278, 0.070, dict(e=-0.7))
    tray(k, "curb-frame", "curb", "sunflower", WOOD, -0.960, 0.366, 0.428, 0.288, 0.086, dict(e=-0.7))
    return (
        text("The pictogram: a blue hat with two cream spots, a cherry wheel behind a few ink bars, a yellow nose box, green and black stripes over the hat, and a square blue well with a yellow rim.", "Das Piktogramm: ein blauer Hut mit zwei cremeweißen Flecken, ein kirschrotes Rad hinter wenigen Tintenstäben, ein gelber Nasenkasten, grüne und schwarze Streifen über dem Hut und ein eckiger blauer Brunnen mit gelbem Rand."),
        text("Wheel 104 mm high under the rim, guard wires 14 mm, strap 18 mm, lifting straps 42 mm, chalk spots 180 mm, knob 88 mm, plate 52 mm, flange 56 mm high. Pen 0.045 (0.11 mm contour).", "Rad unter dem Rand 104 mm hoch, Korbdrähte 14 mm, Stahlband 18 mm, Hebebänder 42 mm, Kreideflecken 180 mm, Knebel 88 mm, Platte 52 mm, Flansch 56 mm hoch. Stift 0,045 (0,11 mm Kontur)."),
        text("One hoop and six wires, three blades, the pallet a slab on three feet; hat, plate and curb stay hollow. Traces: two chalk spots and one grease run.", "Ein Reifen und sechs Drähte, drei Schaufeln, die Palette eine Platte auf drei Füßen; Hut, Platte und Sockel bleiben hohl. Spuren: zwei Kreideflecken und ein Fettläufer."),
        text("Nozzle, shroud, motor, cut screws, cable tail, bird dropping, single boards and blocks.", "Einströmdüse, Deckscheibe, Motor, abgetrennte Schrauben, Kabelende, Vogelklecks, einzelne Bretter und Klötze."),
    )


def confetti(k):
    k.pen = 0.04
    k.box("deck", "pallet", "sunflower", WOOD, 0.0, 0.072, 0.0, 0.400, 0.072, 0.300)
    k.box("base-plate", "unit", "cream", ZINC, 0.0, 0.180, 0.0, 0.2975, 0.036, 0.2975)
    k.egg("wheel", "impeller", "cherry", ZINC, "y", [(0.212, 0.0, 0.200, 0.200), (0.236, 0.0, 0.225, 0.225), (0.330, 0.0, 0.225, 0.225), (0.350, 0.0, 0.200, 0.200)])
    cage(k, (45, 135, 225, 315), 0.262, 0.214, 0.350, 0.008)
    k.egg("cowl", "unit", "sky", HAT, "y", [(0.336, 0.0, 0.350, 0.350), (0.366, 0.0, 0.375, 0.375), (0.420, 0.0, 0.363, 0.363), (0.474, 0.0, 0.322, 0.322), (0.526, 0.0, 0.265, 0.265), (0.576, 0.0, 0.196, 0.196), (0.608, 0.0, 0.124, 0.124), (0.624, 0.0, 0.040, 0.040)])
    k.near["cowl"] = dict(e=0.35, f=0.35)
    spot(k, "chalk-1", "cream", -140, 0.470, 0.318, 42, 0.110, 0.086, 0.024)
    k.box("switch-box", "unit", "sunflower", CASE, 0.330, 0.250, 0.0, 0.060, 0.070, 0.070)
    strap(k, 0.150, 0.012, [(0.150, 0.300), (0.360, 0.350), (0.410, 0.340), (0.474, 0.292), (0.532, 0.222), (0.580, 0.140), (0.600, 0.068), (0.608, 0.006)])
    for tag, s in SIDES:
        k.own_bead("sling-%s-eye" % tag, "sling-%s-eye" % tag, "grass", WEB, (0.0, 0.130, 0.0), (0.085, 0.085, 0.045), near=dict(e=0.6 if s < 0 else 0.0, f=0.45, p=0.45))
    tray(k, "curb-flange", "curb", "cream", ZINC, -0.960, 0.000, 0.100, 0.420, 0.200, dict(e=-0.7))
    tray(k, "curb-wall", "curb", "sky", ZINC, -0.960, 0.060, 0.340, 0.272, 0.100, dict(e=-0.7))
    tray(k, "curb-frame", "curb", "sunflower", WOOD, -0.960, 0.320, 0.428, 0.284, 0.112, dict(e=-0.7))
    return (
        text("Confetti: a blue hat with one cream spot on a cherry drum, one black stripe and a green ear on either side, on a yellow slab; beside it a square blue ring with a yellow rim.", "Konfetti: ein blauer Hut mit einem cremeweißen Fleck auf kirschroter Trommel, mit einem schwarzen Streifen und einem grünen Ohr auf jeder Seite, auf gelber Platte; daneben ein eckiger blauer Ring mit gelbem Rand."),
        text("Strap 24 mm thick, green eyes 170 mm, chalk spot 220 mm, plate 72 mm, flange 100 mm and frame 108 mm high; pen 0.04, the thinnest that prints.", "Stahlband 24 mm dick, grüne Schlaufen 170 mm, Kreidefleck 220 mm, Platte 72 mm, Flansch 100 mm und Rahmen 108 mm hoch; Stift 0,04, der dünnste druckbare."),
        text("Hat, wheel and plate are full masses, the pallet one slab, the guard four ink pegs; the curb stays an open ring. Of each lifting strap the eye stays as one ball on its own bone, so that it still rises over the hat. One trace of use: the chalk spot.", "Hut, Rad und Platte sind volle Massen, die Palette eine Platte, der Korb vier Tintenstifte; der Sockel bleibt ein offener Ring. Von jedem Hebeband bleibt die Schlaufe als eine Kugel auf ihrem eigenen Knochen, die weiterhin über den Hut steigt. Eine Gebrauchsspur: der Kreidefleck."),
        text("Hoops, blades, knob, grease run, legs of the lifting straps, pallet feet.", "Reifen, Schaufeln, Knebel, Fettläufer, Stränge der Hebebänder, Palettenfüße."),
    )


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    k.carried()
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-24")
    print(scale, len(k.solids))


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
