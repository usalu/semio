"""📦 Goofy used rectangular duct stack: every number placed by hand (rest-pose metres: ahead, up, left).

Usage: python3 used-rectangular-duct-stack.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-rectangular-duct-stack.md
"""
import math
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🧱️components/used-rectangular-duct-stack"
ZINC, PLATED, WOOD, PUTTY = "galvanised-steel", "zinc-plated-steel", "softwood", "sealant"
UP = (0, 1, 0)


def ring(k, id, bone, sw, across, at, a0, a1, y0, y1, r, corner, near):
    """⭕ One closed hose with round corners about an opening: `across` "z" faces ahead, "x" faces the side; the numbers are its centre line."""
    place = (lambda a, y: (at, y, a)) if across == "z" else (lambda a, y: (a, y, at))
    middle, path = (a0 + a1) / 2, []
    path.append((middle, y0, 270))
    for ca, cy, turn in ((a1 - corner, y0 + corner, 270), (a1 - corner, y1 - corner, 0), (a0 + corner, y1 - corner, 90), (a0 + corner, y0 + corner, 180)):
        path += [(ca + corner * math.cos(math.radians(turn + t)), cy + corner * math.sin(math.radians(turn + t)), turn + t) for t in (0, 30, 60, 90)]
    path.append((middle, y0, 270))
    normal = (1, 0, 0) if across == "z" else (0, 0, 1)
    out = lambda t: tuple(place(math.cos(math.radians(t)), math.sin(math.radians(t)))[i] - place(0, 0)[i] for i in range(3))
    sections = [{"at": k.point(bone, place(a, y)), "rx": r, "ry": r, "rotation": k.rotation(bone, normal, out(t))} for a, y, t in path]
    k._both(id, bone, sw, ZINC, "body", sections, place(middle, (y0 + y1) / 2), near)


def band(k, id, bone, sw, points, y, half, up, near=None, exponent=7):
    """〰️ A standing or lying strip of sheet along hand-set points (ahead, left) of the plan: half thickness across the path, half height."""
    sections = []
    for i, (x, z) in enumerate(points):
        (ax, az), (bx, bz) = points[max(i - 1, 0)], points[min(i + 1, len(points) - 1)]
        length = math.hypot(bx - ax, bz - az)
        side = ((az - bz) / length, 0, (bx - ax) / length)
        end = 0.97 if i in (0, len(points) - 1) else 1
        sections.append({"at": k.point(bone, (x, y, z)), "rx": round(half * end, 5), "ry": round(up * end, 5), "exponent": exponent, "rotation": k.rotation(bone, side, UP)})
    middle = (sum(p[0] for p in points) / len(points), y, sum(p[1] for p in points) / len(points))
    k._both(id, bone, sw, ZINC, "body", sections, middle, near)


def turn(radius, side, front, *angles):
    """↩️ The path of a quarter bend about its inner corner (1.42 ahead, 0.25 to the right): collar at the side, the hand-set angles in degrees, collar in front."""
    return [(1.42 - radius, side)] + [(1.42 - radius * math.cos(math.radians(t)), radius * math.sin(math.radians(t)) - 0.25) for t in angles] + [(front, radius - 0.25)]


def character(k):
    k.pen = 0.10
    for tag, z, rz in (("a", -0.3275, 0.072), ("b", -0.164, 0.048), ("c", 0.0, 0.072), ("d", 0.164, 0.048), ("e", 0.3275, 0.072)):
        k.box("deck-" + tag, "pallet", "sunflower", WOOD, 0.750, 0.117, z, 0.600, 0.027, rz)
    for row, x in (("rear", 0.2225), ("mid", 0.750), ("front", 1.2775)):
        for tag, z, rz in (("right", -0.345, 0.052), ("centre", 0.0, 0.072), ("left", 0.345, 0.052)):
            k.box("block-%s-%s" % (row, tag), "pallet", "shade", WOOD, x, 0.060, z, 0.074, 0.034, rz)
    for tag, z, rz in (("right", -0.345, 0.055), ("centre", 0.0, 0.074), ("left", 0.345, 0.055)):
        k.box("skid-" + tag, "pallet", "sunflower", WOOD, 0.750, 0.016, z, 0.600, 0.016, rz)
    for name, x in (("a", 0.400), ("b", 1.100)):
        bone = "trapeze-" + name
        k.box(bone + "-rail", bone, "cherry", PLATED, x, 0.146, 0.0, 0.034, 0.021, 0.398)
        for tag, z in (("right", -0.362), ("left", 0.362)):
            k.bar(bone + "-rod-" + tag, bone, "ink", PLATED, (x, 0.160, z), (x, 0.585, z), 0.011)
            k.bead(bone + "-nut-" + tag, bone, "cream", PLATED, (x, 0.185, z), (0.029, 0.018, 0.027))
            k.bead(bone + "-cut-" + tag, bone, "cherry", PLATED, (x, 0.593, z), (0.023, 0.022, 0.023))
    for bone, y in (("duct-1", 0.165), ("duct-2", 0.525), ("duct-3", 0.885)):
        k.box(bone + "-bottom", bone, "sky", ZINC, 0.750, y + 0.0225, 0.0, 0.735, 0.0225, 0.300)
        k.box(bone + "-top", bone, "sky", ZINC, 0.750, y + 0.2775, 0.0, 0.735, 0.0225, 0.300)
        k.box(bone + "-right", bone, "sky", ZINC, 0.750, y + 0.150, -0.2775, 0.735, 0.150, 0.0225)
        k.box(bone + "-left", bone, "sky", ZINC, 0.750, y + 0.150, 0.2775, 0.735, 0.150, 0.0225)
        ring(k, bone + "-flange-rear", bone, "cream", "z", 0.020, -0.310, 0.310, y - 0.010, y + 0.310, 0.020, 0.040, dict(e=0.32, p=0.17))
        ring(k, bone + "-flange-front", bone, "cream", "z", 1.480, -0.310, 0.310, y - 0.010, y + 0.310, 0.020, 0.040, dict(e=0.32, p=0.17))
        k.bar(bone + "-cross-up", bone, "ink", ZINC, (0.075, y + 0.030, -0.301), (1.425, y + 0.270, -0.301), 0.004)
        k.bar(bone + "-cross-down", bone, "ink", ZINC, (0.075, y + 0.270, -0.301), (1.425, y + 0.030, -0.301), 0.004)
    k.box("patch", "duct-2", "sunflower", ZINC, 1.000, 0.675, -0.312, 0.160, 0.108, 0.008)
    for tag, x, y in (("rl", 0.868, 0.592), ("ru", 0.868, 0.758), ("fl", 1.132, 0.592), ("fu", 1.132, 0.758)):
        k.bead("rivet-" + tag, "duct-2", "ink", ZINC, (x, y, -0.321), (0.010, 0.010, 0.005))
    k.box("label-ghost", "duct-1", "cream", ZINC, 0.235, 0.382, -0.309, 0.078, 0.046, 0.005)
    k.bead("dust-side", "duct-1", "shade", ZINC, (0.755, 0.197, -0.304), (0.240, 0.020, 0.010))
    k.bead("putty-1", "duct-1", "shade", PUTTY, (1.497, 0.475, -0.110), (0.005, 0.016, 0.140))
    k.bead("putty-2", "duct-2", "shade", PUTTY, (1.497, 0.515, -0.175), (0.005, 0.016, 0.100))
    k.bead("putty-3", "duct-3", "shade", PUTTY, (1.497, 1.195, 0.100), (0.005, 0.016, 0.165))
    k.egg("reducer-bottom", "reducer", "sky", ZINC, "x", [(0.075, 1.235, 0.020, 0.298), (0.090, 1.235, 0.020, 0.298), (0.530, 1.235, 0.020, 0.206), (0.545, 1.235, 0.020, 0.203)], exponent=7)
    k.egg("reducer-top", "reducer", "sky", ZINC, "x", [(0.075, 1.495, 0.020, 0.298), (0.090, 1.495, 0.020, 0.298), (0.530, 1.495, 0.020, 0.206), (0.545, 1.495, 0.020, 0.203)], exponent=7)
    band(k, "reducer-right", "reducer", "sky", [(0.075, -0.278), (0.090, -0.275), (0.530, -0.185), (0.545, -0.182)], 1.365, 0.020, 0.148)
    band(k, "reducer-left", "reducer", "sky", [(0.075, 0.278), (0.090, 0.275), (0.530, 0.185), (0.545, 0.182)], 1.365, 0.020, 0.148)
    ring(k, "reducer-flange-large", "reducer", "cream", "z", 0.080, -0.310, 0.310, 1.206, 1.525, 0.020, 0.040, dict(e=0.32, p=0.17))
    ring(k, "reducer-flange-small", "reducer", "cream", "z", 0.540, -0.210, 0.210, 1.206, 1.525, 0.020, 0.040, dict(e=0.32, p=0.17))
    k.bar("reducer-cross-up", "reducer", "ink", ZINC, (0.125, 1.255, -0.289), (0.495, 1.475, -0.215), 0.004)
    k.bar("reducer-cross-down", "reducer", "ink", ZINC, (0.125, 1.475, -0.289), (0.495, 1.255, -0.215), 0.004)
    k.bar("reducer-fold-out", "reducer", "ink", ZINC, (0.125, 1.516, -0.245), (0.495, 1.516, 0.175), 0.004)
    k.bar("reducer-fold-in", "reducer", "ink", ZINC, (0.125, 1.516, 0.245), (0.495, 1.516, -0.175), 0.004)
    cheek = turn(0.400, -0.290, 1.455, 9, 18, 27, 36, 45, 54, 63, 72, 81)
    band(k, "bend-cheek-bottom", "bend", "sky", cheek, 1.235, 0.300, 0.020)
    band(k, "bend-cheek-top", "bend", "sky", cheek, 1.495, 0.300, 0.020)
    band(k, "bend-wall-outer", "bend", "sky", turn(0.678, -0.290, 1.455, 9, 18, 27, 36, 45, 54, 63, 72, 81), 1.365, 0.020, 0.115)
    band(k, "bend-wall-inner", "bend", "sky", turn(0.118, -0.290, 1.455, 15, 30, 45, 60, 75), 1.365, 0.020, 0.115)
    band(k, "vane-near", "bend", "sunflower", turn(0.224, -0.262, 1.430, 12, 24, 36, 48, 60, 72, 84), 1.365, 0.013, 0.115, exponent=4)
    band(k, "vane-bent", "bend", "cherry", [(1.040, -0.262), (1.045, -0.190), (1.060, -0.122), (1.086, -0.060), (1.122, -0.004), (1.168, 0.040), (1.222, 0.074), (1.280, 0.096), (1.325, 0.100), (1.352, 0.102), (1.376, 0.118), (1.432, 0.172)], 1.365, 0.017, 0.115, exponent=4)
    band(k, "vane-far", "bend", "sunflower", turn(0.522, -0.262, 1.430, 10, 20, 30, 40, 50, 60, 70, 80), 1.365, 0.013, 0.115, exponent=4)
    ring(k, "bend-flange-side", "bend", "cream", "x", -0.280, 0.710, 1.330, 1.206, 1.525, 0.020, 0.040, dict(p=0.17))
    ring(k, "bend-flange-front", "bend", "cream", "z", 1.450, -0.160, 0.460, 1.206, 1.525, 0.020, 0.040, dict(e=0.45, p=0.17))
    band(k, "seam-near", "bend", "ink", turn(0.224, -0.225, 1.405, 18, 30, 42, 54, 66, 78), 1.517, 0.004, 0.005, exponent=2)
    band(k, "seam-bent", "bend", "ink", [(1.043, -0.225), (1.060, -0.122), (1.086, -0.060), (1.122, -0.004), (1.168, 0.040), (1.222, 0.074), (1.280, 0.096), (1.325, 0.100), (1.352, 0.102), (1.376, 0.118), (1.405, 0.147)], 1.517, 0.004, 0.005, exponent=2)
    band(k, "seam-far", "bend", "ink", turn(0.522, -0.225, 1.405, 12, 22, 32, 42, 52, 62, 72, 80), 1.517, 0.004, 0.005, exponent=2)
    k.bead("putty-bend", "bend", "shade", PUTTY, (1.468, 1.525, 0.240), (0.005, 0.016, 0.150))
    k.bead("putty-side", "bend", "shade", PUTTY, (0.930, 1.525, -0.298), (0.140, 0.016, 0.004))
    return (
        text("The character: three open sky-blue boxes with fat cream lips lie on top of each other on a sunflower pallet, a trapezoid reducer rides behind and a quarter-round bend in front, its mouth striped sunflower, cherry, sunflower by the three guide vanes, and two cherry hanger rails stick up their ink rods beside the pile.", "Die Figur: drei offene himmelblaue Kästen mit dicken cremeweißen Lippen liegen übereinander auf einer sonnengelben Palette, hinten reitet ein trapezförmiges Übergangsstück und vorn ein viertelrunder Bogen, dessen Maul die drei Leitbleche sonnengelb, kirschrot, sonnengelb streifen, und zwei kirschrote Tragschienen strecken neben dem Stapel ihre Tintenstangen hoch."),
        text("Sheet walls 45 mm thick instead of 0.9 mm, flange frames as round hoses of 40 mm with round corners, guide vanes 26 mm and the bent one 34 mm, rods 22 mm instead of 10 mm with cut ends swollen to 46 mm, deck boards 54 mm. Thin pen of 0.10 (0.25 mm contour) so that lips, vanes and gaps keep their colour.", "Blechwände 45 mm statt 0,9 mm dick, Flanschrahmen als runde Schläuche von 40 mm mit runden Ecken, Leitbleche 26 mm und das verbogene 34 mm, Stangen 22 mm statt 10 mm mit auf 46 mm geschwollenen Schnittenden, Deckbretter 54 mm. Dünner Stift von 0,10 (0,25 mm Kontur), damit Lippen, Leitbleche und Spalte ihre Farbe behalten."),
        text("Each duct is four soap-bar walls and two lips, open from end to end. The cross-breaking is a pair of ink hoses on every visible panel. Traces of use: the bent cherry vane, the sunflower patch plate with four rivets, cocoa remnants of sealant on five lips, the cream label ghost, a dust streak and the rusty cherry cut ends of the rods.", "Jeder Kanal besteht aus vier Seifenstück-Wänden und zwei Lippen, durchgehend offen. Die Kreuzkantung ist ein Paar Tintenschläuche auf jeder sichtbaren Fläche. Gebrauchsspuren: das verbogene kirschrote Leitblech, das sonnengelbe Flickblech mit vier Nieten, kakaobraune Dichtmassereste auf fünf Lippen, der cremeweiße Etikettenschatten, ein Staubstreifen und die rostigen kirschroten Schnittenden der Stangen."),
        text("Cross boards of the pallet, corner pieces and screws of the flanges, lock seams, thread of the rods, channel lips of the rails.", "Querbretter der Palette, Eckwinkel und Schrauben der Flansche, Falze, Gewinde der Stangen, Lippen der Schienen."),
    )


def toy(k):
    k.pen = 0.075
    for tag, z, rz in (("right", -0.290, 0.108), ("centre", 0.0, 0.126), ("left", 0.290, 0.108)):
        k.box("deck-" + tag, "pallet", "sunflower", WOOD, 0.750, 0.112, z, 0.600, 0.032, rz)
    for row, x in (("rear", 0.248), ("mid", 0.750), ("front", 1.252)):
        for tag, z in (("right", -0.315), ("left", 0.315)):
            k.box("block-%s-%s" % (row, tag), "pallet", "shade", WOOD, x, 0.043, z, 0.080, 0.043, 0.068)
    for name, x in (("a", 0.400), ("b", 1.100)):
        bone = "trapeze-" + name
        k.box(bone + "-rail", bone, "cherry", PLATED, x, 0.143, 0.0, 0.042, 0.025, 0.398)
        for tag, z in (("right", -0.364), ("left", 0.364)):
            k.bar(bone + "-rod-" + tag, bone, "ink", PLATED, (x, 0.155, z), (x, 0.602, z), 0.012)
    for bone, y in (("duct-1", 0.165), ("duct-2", 0.525), ("duct-3", 0.885)):
        k.box(bone + "-bottom", bone, "sky", ZINC, 0.750, y + 0.030, 0.0, 0.730, 0.030, 0.300)
        k.box(bone + "-top", bone, "sky", ZINC, 0.750, y + 0.270, 0.0, 0.730, 0.030, 0.300)
        k.box(bone + "-right", bone, "sky", ZINC, 0.750, y + 0.150, -0.270, 0.730, 0.150, 0.030)
        k.box(bone + "-left", bone, "sky", ZINC, 0.750, y + 0.150, 0.270, 0.730, 0.150, 0.030)
        ring(k, bone + "-flange-rear", bone, "cream", "z", 0.024, -0.306, 0.306, y - 0.006, y + 0.306, 0.024, 0.050, dict(e=0.32, p=0.17))
        ring(k, bone + "-flange-front", bone, "cream", "z", 1.476, -0.306, 0.306, y - 0.006, y + 0.306, 0.024, 0.050, dict(e=0.32, p=0.17))
        k.bar(bone + "-cross-up", bone, "ink", ZINC, (0.090, y + 0.040, -0.300), (1.410, y + 0.260, -0.300), 0.006)
        k.bar(bone + "-cross-down", bone, "ink", ZINC, (0.090, y + 0.260, -0.300), (1.410, y + 0.040, -0.300), 0.006)
    k.box("patch", "duct-2", "sunflower", ZINC, 1.000, 0.675, -0.316, 0.180, 0.112, 0.008)
    k.bead("putty-1", "duct-1", "shade", PUTTY, (1.497, 0.474, -0.100), (0.005, 0.022, 0.160))
    k.bead("putty-3", "duct-3", "shade", PUTTY, (1.497, 1.194, 0.090), (0.005, 0.022, 0.180))
    k.egg("reducer-bottom", "reducer", "sky", ZINC, "x", [(0.080, 1.240, 0.025, 0.297), (0.100, 1.240, 0.025, 0.296), (0.520, 1.240, 0.025, 0.210), (0.540, 1.240, 0.025, 0.206)], exponent=7)
    k.egg("reducer-top", "reducer", "sky", ZINC, "x", [(0.080, 1.490, 0.025, 0.297), (0.100, 1.490, 0.025, 0.296), (0.520, 1.490, 0.025, 0.210), (0.540, 1.490, 0.025, 0.206)], exponent=7)
    band(k, "reducer-right", "reducer", "sky", [(0.080, -0.272), (0.100, -0.268), (0.520, -0.182), (0.540, -0.178)], 1.365, 0.025, 0.148)
    band(k, "reducer-left", "reducer", "sky", [(0.080, 0.272), (0.100, 0.268), (0.520, 0.182), (0.540, 0.178)], 1.365, 0.025, 0.148)
    ring(k, "reducer-flange-large", "reducer", "cream", "z", 0.084, -0.306, 0.306, 1.212, 1.521, 0.024, 0.050, dict(e=0.32, p=0.17))
    ring(k, "reducer-flange-small", "reducer", "cream", "z", 0.536, -0.206, 0.206, 1.212, 1.521, 0.024, 0.050, dict(e=0.32, p=0.17))
    k.bar("reducer-fold-out", "reducer", "ink", ZINC, (0.145, 1.515, -0.225), (0.475, 1.515, 0.160), 0.006)
    k.bar("reducer-fold-in", "reducer", "ink", ZINC, (0.145, 1.515, 0.225), (0.475, 1.515, -0.160), 0.006)
    cheek = turn(0.400, -0.285, 1.450, 10, 24, 38, 52, 66, 80)
    band(k, "bend-cheek-bottom", "bend", "sky", cheek, 1.240, 0.300, 0.025)
    band(k, "bend-cheek-top", "bend", "sky", cheek, 1.490, 0.300, 0.025)
    band(k, "bend-wall-outer", "bend", "sky", turn(0.674, -0.285, 1.450, 12, 24, 36, 48, 60, 72), 1.365, 0.025, 0.108)
    band(k, "bend-wall-inner", "bend", "sky", turn(0.124, -0.285, 1.450, 22, 45, 68), 1.365, 0.025, 0.108)
    band(k, "vane-near", "bend", "sunflower", turn(0.228, -0.255, 1.425, 18, 36, 54, 72), 1.365, 0.020, 0.108, exponent=4)
    band(k, "vane-bent", "bend", "cherry", [(1.042, -0.255), (1.060, -0.125), (1.104, -0.030), (1.172, 0.040), (1.260, 0.084), (1.330, 0.092), (1.425, 0.168)], 1.365, 0.022, 0.108, exponent=4)
    band(k, "vane-far", "bend", "sunflower", turn(0.524, -0.255, 1.425, 15, 30, 45, 60, 75), 1.365, 0.020, 0.108, exponent=4)
    ring(k, "bend-flange-side", "bend", "cream", "x", -0.276, 0.714, 1.326, 1.212, 1.521, 0.024, 0.050, dict(p=0.17))
    ring(k, "bend-flange-front", "bend", "cream", "z", 1.446, -0.156, 0.456, 1.212, 1.521, 0.024, 0.050, dict(e=0.45, p=0.17))
    band(k, "seam-bent", "bend", "ink", [(1.047, -0.215), (1.060, -0.125), (1.104, -0.030), (1.172, 0.040), (1.260, 0.084), (1.330, 0.092), (1.395, 0.138)], 1.516, 0.006, 0.006, exponent=2)
    return (
        text("The toy: three open blue boxes with cream lips on a yellow pallet, a blue trapezoid and a quarter-round bend with a yellow, red and yellow striped mouth on top, two red rails with ink rods at the sides.", "Das Spielzeug: drei offene blaue Kästen mit cremeweißen Lippen auf einer gelben Palette, obenauf ein blaues Trapez und ein viertelrunder Bogen mit gelb-rot-gelb gestreiftem Maul, seitlich zwei rote Schienen mit Tintenstangen."),
        text("Walls 60 mm, lips 48 mm, vanes 40 mm and the bent one 44 mm, rods 24 mm, rails 84 mm wide, patch 360 x 224 mm. Pen of 0.075 (0.19 mm contour) set by hand so that the lips stay cream and the mouths stay open.", "Wände 60 mm, Lippen 48 mm, Leitbleche 40 mm und das verbogene 44 mm, Stangen 24 mm, Schienen 84 mm breit, Flickblech 360 x 224 mm. Von Hand gesetzter Stift von 0,075 (0,19 mm Kontur), damit die Lippen cremeweiß und die Mäuler offen bleiben."),
        text("Three deck boards on six blocks stand for the pallet, one ink seam on the bend for three. Traces of use: the bent red vane, the patch plate and two remnants of sealant on the front lips.", "Drei Deckbretter auf sechs Klötzen stehen für die Palette, eine Tintennaht auf dem Bogen für drei. Gebrauchsspuren: das verbogene rote Leitblech, das Flickblech und zwei Dichtmassereste auf den vorderen Lippen."),
        text("Skids and centre blocks of the pallet, nuts and cut ends of the rods, rivets, label ghost, dust, the crosses on the side of the reducer.", "Kufen und mittlere Klötze der Palette, Muttern und Schnittenden der Stangen, Nieten, Etikettenschatten, Staub, das Kreuz an der Seite des Übergangsstücks."),
    )


def pictogram(k):
    k.pen = 0.05
    k.box("deck", "pallet", "sunflower", WOOD, 0.750, 0.108, 0.0, 0.600, 0.036, 0.400)
    for row, x in (("rear", 0.275), ("mid", 0.750), ("front", 1.225)):
        for tag, z in (("right", -0.290), ("left", 0.290)):
            k.box("block-%s-%s" % (row, tag), "pallet", "shade", WOOD, x, 0.042, z, 0.090, 0.042, 0.085)
    for name, x in (("a", 0.400), ("b", 1.100)):
        bone = "trapeze-" + name
        k.box(bone + "-rail", bone, "cherry", PLATED, x, 0.138, 0.0, 0.055, 0.030, 0.398)
        for tag, z in (("right", -0.366), ("left", 0.366)):
            k.bar(bone + "-rod-" + tag, bone, "ink", PLATED, (x, 0.150, z), (x, 0.600, z), 0.0145)
    for bone, y in (("duct-1", 0.165), ("duct-2", 0.525), ("duct-3", 0.885)):
        k.box(bone + "-bottom", bone, "sky", ZINC, 0.750, y + 0.012, 0.0, 0.725, 0.017, 0.305)
        k.box(bone + "-top", bone, "sky", ZINC, 0.750, y + 0.288, 0.0, 0.725, 0.017, 0.305)
        k.box(bone + "-right", bone, "sky", ZINC, 0.750, y + 0.150, -0.288, 0.725, 0.155, 0.017)
        k.box(bone + "-left", bone, "sky", ZINC, 0.750, y + 0.150, 0.288, 0.725, 0.155, 0.017)
        ring(k, bone + "-flange-rear", bone, "cream", "z", 0.032, -0.298, 0.298, y + 0.002, y + 0.298, 0.032, 0.060, dict(e=0.32, p=0.17))
        ring(k, bone + "-flange-front", bone, "cream", "z", 1.468, -0.298, 0.298, y + 0.002, y + 0.298, 0.032, 0.060, dict(e=0.32, p=0.17))
    k.bar("duct-3-cross-up", "duct-3", "ink", ZINC, (0.120, 0.930, -0.302), (1.380, 1.140, -0.302), 0.008)
    k.bar("duct-3-cross-down", "duct-3", "ink", ZINC, (0.120, 1.140, -0.302), (1.380, 0.930, -0.302), 0.008)
    k.box("patch", "duct-2", "sunflower", ZINC, 1.000, 0.675, -0.316, 0.200, 0.115, 0.010)
    k.bead("putty-3", "duct-3", "shade", PUTTY, (1.496, 1.184, 0.080), (0.006, 0.030, 0.200))
    k.egg("reducer-bottom", "reducer", "sky", ZINC, "x", [(0.085, 1.243, 0.033, 0.300), (0.110, 1.243, 0.033, 0.298), (0.510, 1.243, 0.033, 0.215), (0.535, 1.243, 0.033, 0.210)], exponent=7)
    k.egg("reducer-top", "reducer", "sky", ZINC, "x", [(0.085, 1.487, 0.033, 0.300), (0.110, 1.487, 0.033, 0.298), (0.510, 1.487, 0.033, 0.215), (0.535, 1.487, 0.033, 0.210)], exponent=7)
    band(k, "reducer-right", "reducer", "sky", [(0.085, -0.266), (0.110, -0.262), (0.510, -0.180), (0.535, -0.176)], 1.365, 0.033, 0.150)
    band(k, "reducer-left", "reducer", "sky", [(0.085, 0.266), (0.110, 0.262), (0.510, 0.180), (0.535, 0.176)], 1.365, 0.033, 0.150)
    ring(k, "reducer-flange-large", "reducer", "cream", "z", 0.092, -0.298, 0.298, 1.217, 1.513, 0.032, 0.060, dict(e=0.32, p=0.17))
    ring(k, "reducer-flange-small", "reducer", "cream", "z", 0.528, -0.198, 0.198, 1.217, 1.513, 0.032, 0.060, dict(e=0.32, p=0.17))
    cheek = turn(0.400, -0.280, 1.445, 14, 30, 46, 62, 77)
    band(k, "bend-cheek-bottom", "bend", "sky", cheek, 1.243, 0.300, 0.033)
    band(k, "bend-cheek-top", "bend", "sky", cheek, 1.487, 0.300, 0.033)
    band(k, "bend-wall-outer", "bend", "sky", turn(0.667, -0.280, 1.445, 14, 28, 42, 56, 70), 1.365, 0.033, 0.100)
    band(k, "bend-wall-inner", "bend", "sky", turn(0.133, -0.280, 1.445, 25, 50, 75), 1.365, 0.033, 0.100)
    band(k, "vane-bent", "bend", "cherry", [(1.020, -0.250), (1.066, -0.070), (1.165, 0.040), (1.300, 0.100), (1.420, 0.170)], 1.365, 0.036, 0.100, exponent=4)
    ring(k, "bend-flange-side", "bend", "cream", "x", -0.268, 0.722, 1.318, 1.217, 1.513, 0.032, 0.060, dict(p=0.17))
    ring(k, "bend-flange-front", "bend", "cream", "z", 1.438, -0.148, 0.448, 1.217, 1.513, 0.032, 0.060, dict(e=0.45, p=0.17))
    return (
        text("The pictogram: three open blue boxes with fat cream lips on a yellow pallet, a trapezoid and a quarter bend with one red vane on top, two red rails with ink rods.", "Das Piktogramm: drei offene blaue Kästen mit dicken cremeweißen Lippen auf einer gelben Palette, obenauf ein Trapez und ein Viertelbogen mit einem roten Leitblech, dazu zwei rote Schienen mit Tintenstangen."),
        text("Walls 34 mm hidden behind the lips, lips 64 mm, the one vane 72 mm, rods 29 mm, rails 110 mm wide, patch 400 x 230 mm. Pen of 0.05 (0.125 mm contour) so that every mouth keeps 1 mm of daylight.", "Wände 34 mm hinter den Lippen verborgen, Lippen 64 mm, das eine Leitblech 72 mm, Stangen 29 mm, Schienen 110 mm breit, Flickblech 400 x 230 mm. Stift von 0,05 (0,125 mm Kontur), damit jedes Maul 1 mm Licht behält."),
        text("The pallet is one slab on six blocks, the bent vane stands for all three, the cross of the top duct for all crosses. Traces of use: the bent vane, the patch plate and one remnant of sealant.", "Die Palette ist eine Platte auf sechs Klötzen, das verbogene Leitblech steht für alle drei, das Kreuz des obersten Kanals für alle Kreuze. Gebrauchsspuren: das verbogene Leitblech, das Flickblech und ein Dichtmasserest."),
        text("Two vanes, the other crosses and seams, second sealant remnant and every smaller part.", "Zwei Leitbleche, die übrigen Kreuze und Nähte, der zweite Dichtmasserest und alle kleineren Teile."),
    )


def confetti(k):
    k.pen = 0.04
    k.box("deck", "pallet", "sunflower", WOOD, 0.750, 0.072, 0.0, 0.600, 0.072, 0.400)
    for name, x in (("a", 0.400), ("b", 1.100)):
        bone = "trapeze-" + name
        k.box(bone + "-rail", bone, "cherry", PLATED, x, 0.116, 0.0, 0.070, 0.050, 0.398)
        for tag, z in (("right", -0.372), ("left", 0.372)):
            k.bar(bone + "-rod-" + tag, bone, "ink", PLATED, (x, 0.140, z), (x, 0.595, z), 0.020)
    for bone, y in (("duct-1", 0.165), ("duct-2", 0.525), ("duct-3", 0.885)):
        k.box(bone + "-bottom", bone, "sky", ZINC, 0.750, y + 0.010, 0.0, 0.715, 0.038, 0.325)
        k.box(bone + "-top", bone, "sky", ZINC, 0.750, y + 0.290, 0.0, 0.715, 0.038, 0.325)
        k.box(bone + "-right", bone, "sky", ZINC, 0.750, y + 0.150, -0.285, 0.715, 0.178, 0.040)
        k.box(bone + "-left", bone, "sky", ZINC, 0.750, y + 0.150, 0.285, 0.715, 0.178, 0.040)
        ring(k, bone + "-flange-rear", bone, "cream", "z", 0.048, -0.282, 0.282, y + 0.018, y + 0.282, 0.048, 0.080, dict(e=0.32, p=0.17))
        ring(k, bone + "-flange-front", bone, "cream", "z", 1.452, -0.282, 0.282, y + 0.018, y + 0.282, 0.048, 0.080, dict(e=0.32, p=0.17))
    k.box("patch", "duct-2", "sunflower", ZINC, 0.960, 0.675, -0.329, 0.240, 0.125, 0.008)
    k.egg("reducer-body", "reducer", "sky", ZINC, "x", [(0.090, 1.365, 0.172, 0.318), (0.120, 1.365, 0.178, 0.314), (0.520, 1.365, 0.178, 0.232), (0.555, 1.365, 0.172, 0.222)], exponent=7)
    ring(k, "reducer-flange-large", "reducer", "cream", "z", 0.108, -0.282, 0.282, 1.234, 1.497, 0.048, 0.080, dict(e=0.32, p=0.17))
    cheek = turn(0.400, -0.270, 1.440, 14, 30, 46, 62, 76)
    band(k, "bend-cheek-bottom", "bend", "sky", cheek, 1.232, 0.315, 0.045)
    band(k, "bend-cheek-top", "bend", "sky", cheek, 1.498, 0.315, 0.045)
    band(k, "bend-wall-outer", "bend", "sky", turn(0.670, -0.270, 1.440, 14, 30, 46, 62, 76), 1.365, 0.045, 0.100)
    band(k, "bend-wall-inner", "bend", "sky", turn(0.140, -0.270, 1.440, 25, 50, 75), 1.365, 0.045, 0.100)
    band(k, "vane-bent", "bend", "cherry", [(1.010, -0.250), (1.066, -0.070), (1.165, 0.040), (1.300, 0.100), (1.420, 0.170)], 1.365, 0.060, 0.100, exponent=4)
    ring(k, "bend-flange-side", "bend", "cream", "x", -0.252, 0.738, 1.302, 1.234, 1.497, 0.048, 0.080, dict(p=0.17))
    ring(k, "bend-flange-front", "bend", "cream", "z", 1.422, -0.132, 0.432, 1.234, 1.497, 0.048, 0.080, dict(e=0.45, p=0.17))
    return (
        text("The confetti: a ladder of three open blue boxes with cream lips on a yellow slab, a trapezoid and a quarter bend with one red vane on top.", "Das Konfetti: eine Leiter aus drei offenen blauen Kästen mit cremeweißen Lippen auf einer gelben Platte, obenauf ein Trapez und ein Viertelbogen mit einem roten Leitblech."),
        text("Lips 96 mm, walls 80 mm, the boxes touch each other without a gap, the vane 120 mm, rods 40 mm, rails 140 mm wide, patch 480 x 250 mm. Pen of 0.04 (0.1 mm contour), the thinnest that prints.", "Lippen 96 mm, Wände 80 mm, die Kästen berühren sich ohne Spalt, das Leitblech 120 mm, Stangen 40 mm, Schienen 140 mm breit, Flickblech 480 x 250 mm. Stift von 0,04 (0,1 mm Kontur), der dünnste druckbare."),
        text("The pallet is one slab, the reducer one solid trapezoid with its large lip, the bend a floor, a roof, two walls and the bent vane. Traces of use: the bent red vane and the patch plate.", "Die Palette ist eine Platte, das Übergangsstück ein volles Trapez mit seiner großen Lippe, der Bogen ein Boden, ein Dach, zwei Wände und das verbogene Leitblech. Gebrauchsspuren: das verbogene rote Leitblech und das Flickblech."),
        text("Pallet blocks, crosses, sealant, small lip of the reducer and every smaller part.", "Palettenklötze, Kreuze, Dichtmasse, kleine Lippe des Übergangsstücks und alle kleineren Teile."),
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
