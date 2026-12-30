"""🪱 Goofy used compost bin row: every number placed by hand (rest-pose metres: ahead to the loose front boards, up, left along the row; bay 1 with the fresh heap is on the right, −left).

Usage: python3 used-compost-bins.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-compost-bins.md
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🪑️objects/used-compost-bins"
GREY, ROT, FRESH, ZINC, GREEN, HOT, MATURE = "larch-weathered", "larch-rotten", "larch-new", "galv-rusted", "green-waste", "compost-hot", "compost-mature"
POSTS = (("r1", -1, -1.935), ("f1", 1, -1.935), ("r2", -1, -0.645), ("f2", 1, -0.645), ("r3", -1, 0.645), ("f3", 1, 0.645), ("r4", -1, 1.935), ("f4", 1, 1.935))
LOOSE = (("2c", 0.40), ("2d", 0.56), ("2e", 0.72), ("2f", 0.88))
FACE = 0.657


def rank(k, id, lo, hi, lift=0.0):
    """🥇 Paints a part by its nearest face in every view: low and high corner (ahead, up, left)."""
    k.centre[id] = tuple((a + b) / 2 for a, b in zip(lo, hi))
    k.near[id] = {"e": (hi[2] - lo[2]) / 2 + lift, "f": (hi[0] - lo[0]) / 2 + lift, "p": (hi[1] - lo[1]) / 2 + lift}


def lath(k, id, bone, sw, mat, x0, x1, y, z, hy, hz):
    """🪵 A soap-bar slat running ahead: both ends, centre height, place along the row, half height, half thickness."""
    k.egg(id, bone, sw, mat, "x", [(x0, y, hy * 0.94, hz * 0.94), (x0 + 0.03, y, hy, hz), (x1 - 0.03, y, hy, hz), (x1, y, hy * 0.94, hz * 0.94)], exponent=7, cz=z)
    rank(k, id, (x0, y - hy, z - hz), (x1, y + hy, z + hz))


def rotten(k, id, bone, x0, x1, top, z, hz, fringe):
    """🦷 A black foot slat running ahead whose lower edge is gnawed: `fringe` lists the half heights from the rear end to the front end."""
    step = (x1 - x0) / (len(fringe) - 1)
    k.egg(id, bone, "ink", ROT, "x", [(x0 + step * i, top - h, h, hz) for i, h in enumerate(fringe)], exponent=5, cz=z)
    rank(k, id, (x0, top - 2 * max(fringe), z - hz), (x1, top, z + hz))


def plank(k, id, bone, sw, mat, z0, z1, x, y, hx, hy):
    """🧈 A soap-bar board running along the row: both ends, place ahead, centre height, half thickness, half height."""
    k.egg(id, bone, sw, mat, "z", [(z0, x, hx * 0.94, hy * 0.94), (z0 + 0.03, x, hx, hy), (z1 - 0.03, x, hx, hy), (z1, x, hx * 0.94, hy * 0.94)], exponent=7, cz=y)
    rank(k, id, (x - hx, y - hy, z0), (x + hx, y + hy, z1))


def post(k, tag, x, z, half, head, neck, boot=None):
    """🍄 One post: a square stick with a swollen round head, standing in a blue ground sleeve."""
    k.egg("post-" + tag, "post-" + tag, "shade", GREY, "y", [(0.02, x, half * 0.85, half * 0.85), (0.06, x, half, half), (neck, x, half, half), (neck + 0.04, x, head, head), (1.06, x, head, head), (1.09, x, head * 0.75, head * 0.75), (1.1, x, head * 0.4, head * 0.4)], exponent=4, cz=z)
    rank(k, "post-" + tag, (x - head, 0.02, z - head), (x + head, 1.1, z + head))
    if boot:
        k.box("sleeve-" + tag, "post-" + tag, "sky", ZINC, x, boot[1], z, boot[0], boot[1], boot[0])
        rank(k, "sleeve-" + tag, (x - boot[0], 0.0, z - boot[0]), (x + boot[0], 2 * boot[1], z + boot[0]))


def heap(k, id, bone, sw, mat, z, rows, exponent=3):
    """🍮 One heap: a pudding of round-cornered sections, rows of (up, centre ahead, half depth, half width)."""
    k.egg(id, bone, sw, mat, "y", rows, exponent=exponent, cz=z)
    rank(k, id, (min(r[1] - r[2] for r in rows), rows[0][0], z - max(r[3] for r in rows)), (max(r[1] + r[2] for r in rows), rows[-1][0], z + max(r[3] for r in rows)))


def wedge(k, z, rows):
    """🧀 The mature compost: a wedge falling to the front, rows of (ahead, height, half width)."""
    k.egg("heap-3", "heap-3", "shade", MATURE, "x", [(x, h / 2, h / 2, w) for x, h, w in rows], exponent=4, cz=z)
    rank(k, "heap-3", (rows[0][0], 0.0, z - max(r[2] for r in rows)), (rows[-1][0], max(r[1] for r in rows), z + max(r[2] for r in rows)))


def lump(k, id, bone, sw, mat, c, r, lift=0.0, top=0.0):
    """🫧 A ball or a flat mark: centre and radii (ahead, up, left); `top` paints it later in the plan."""
    k.bead(id, bone, sw, mat, c, r)
    rank(k, id, tuple(c[i] - r[i] for i in range(3)), tuple(c[i] + r[i] for i in range(3)), lift)
    k.near[id]["p"] += top


def stick(k, id, bone, sw, mat, p, q, r0, r1=None, lift=0.0):
    """🥢 A hose between two points."""
    k.bar(id, bone, sw, mat, p, q, r0, r1)
    r = max(r0, r1 or r0)
    rank(k, id, tuple(min(p[i], q[i]) - r for i in range(3)), tuple(max(p[i], q[i]) + r for i in range(3)), lift)


def character(k):
    k.pen = 0.14
    for tag, side, z in POSTS:
        post(k, tag, 0.645 * side, z, 0.052, 0.066, 0.975, boot=(0.066, 0.08))
    rows = ((0.305, "shade", GREY), (0.505, "shade", GREY), (0.705, "shade", GREY), (0.905, "shade", GREY))
    rotten(k, "wall-1-slat-1", "wall-1", -0.654, 0.690, 0.175, -1.974, 0.030, (0.058, 0.070, 0.050, 0.066, 0.046, 0.068, 0.054, 0.070, 0.048, 0.062))
    lath(k, "wall-1-slat-2", "wall-1", "shade", GREY, -0.654, 0.690, 0.305, -1.974, 0.070, 0.030)
    k.egg("wall-1-stump-rear", "wall-1", "shade", GREY, "x", [(-0.654, 0.505, 0.066, 0.029), (-0.630, 0.505, 0.070, 0.030), (-0.540, 0.500, 0.062, 0.030), (-0.480, 0.492, 0.036, 0.022), (-0.455, 0.488, 0.014, 0.012)], exponent=5, cz=-1.974)
    rank(k, "wall-1-stump-rear", (-0.654, 0.435, -2.004), (-0.455, 0.575, -1.944))
    k.egg("wall-1-stump-front", "wall-1", "shade", GREY, "x", [(0.530, 0.520, 0.012, 0.012), (0.552, 0.516, 0.034, 0.022), (0.600, 0.508, 0.060, 0.030), (0.660, 0.505, 0.070, 0.030), (0.690, 0.505, 0.066, 0.029)], exponent=5, cz=-1.974)
    rank(k, "wall-1-stump-front", (0.530, 0.435, -2.004), (0.690, 0.575, -1.944))
    lump(k, "break-rear", "wall-1", "cream", GREY, (-0.462, 0.489, -1.974), (0.030, 0.036, 0.031), lift=0.01)
    lump(k, "break-front", "wall-1", "cream", GREY, (0.538, 0.519, -1.974), (0.030, 0.034, 0.031), lift=0.01)
    lath(k, "wall-1-slat-5", "wall-1", "sunflower", FRESH, -0.654, 0.690, 0.705, -1.974, 0.070, 0.030)
    lath(k, "wall-1-slat-6", "wall-1", "shade", GREY, -0.654, 0.690, 0.905, -1.974, 0.070, 0.030)
    for wall, z, x1, fringe in (("wall-2", -0.702, 0.600, (0.066, 0.052, 0.070, 0.048, 0.064, 0.056, 0.070, 0.050)), ("wall-3", 0.702, 0.600, (0.054, 0.070, 0.050, 0.066, 0.046, 0.070, 0.058, 0.064)), ("wall-4", 1.974, 0.690, (0.070, 0.050, 0.064, 0.054, 0.070, 0.046, 0.066, 0.052, 0.070, 0.058))):
        rotten(k, wall + "-slat-1", wall, -0.654, x1, 0.175, z, 0.030, fringe)
        for i, (y, sw, mat) in enumerate(rows):
            lath(k, "%s-slat-%d" % (wall, i + 2), wall, sw, mat, -0.654, x1, y, z, 0.070, 0.030)
    k.egg("rear-slat-1", "wall-rear", "ink", ROT, "z", [(-2.003 + 0.4006 * i, -0.684, 0.030, h) for i, h in enumerate((0.060, 0.070, 0.050, 0.066, 0.048, 0.070, 0.054, 0.068, 0.046, 0.070, 0.058))], exponent=5, cz=0.105)
    rank(k, "rear-slat-1", (-0.714, 0.035, -2.003), (-0.654, 0.175, 2.003))
    for i, (y, sw, mat) in enumerate(rows):
        plank(k, "rear-slat-%d" % (i + 2), "wall-rear", sw, mat, -2.003, 2.003, -0.684, y, 0.030, 0.070)
    for bay, z, boards in (("1", -1.29, (("a", 0.08, "ink", ROT), ("b", 0.24, "shade", GREY), ("c", 0.40, "shade", GREY), ("d", 0.56, "sunflower", FRESH), ("e", 0.72, "shade", GREY), ("f", 0.88, "shade", GREY))), ("2", 0.0, (("a", 0.08, "ink", ROT), ("b", 0.24, "shade", GREY))), ("3", 1.29, (("a", 0.08, "ink", ROT), ("b", 0.24, "shade", GREY), ("c", 0.40, "shade", GREY)))):
        for tag, y, sw, mat in boards:
            plank(k, "board-%s%s" % (bay, tag), "boards-" + bay, sw, mat, z - 0.590, z + 0.590, FACE - 0.030 if bay == "2" else 0.645, y, 0.030, 0.062 if tag == "a" else 0.077)
    for tag, y in LOOSE:
        plank(k, "board-" + tag, "board-" + tag, "shade", GREY, -0.590, 0.590, FACE - 0.030, y, 0.030, 0.077)
    heap(k, "heap-1", "heap-1", "grass", GREEN, -1.31, [(0.0, -0.025, 0.56, 0.53), (0.08, -0.025, 0.62, 0.58), (0.70, -0.025, 0.62, 0.58), (0.88, -0.03, 0.56, 0.52), (1.0, -0.03, 0.40, 0.37), (1.05, -0.03, 0.24, 0.22), (1.065, -0.03, 0.10, 0.09)])
    lump(k, "heap-1-clippings", "heap-1", "grass", GREEN, (-0.36, 0.93, -1.64), (0.22, 0.14, 0.20), top=0.2)
    lump(k, "heap-1-leaves", "heap-1", "sunflower", GREEN, (0.30, 0.92, -1.07), (0.20, 0.13, 0.21), top=0.2)
    stick(k, "twig-1", "heap-1", "shade", GREEN, (-0.16, 1.045, -1.50), (0.20, 1.072, -1.24), 0.024, 0.016, lift=0.1)
    stick(k, "twig-2", "heap-1", "shade", GREEN, (-0.02, 1.060, -1.37), (-0.24, 1.074, -1.17), 0.020, 0.014, lift=0.1)
    heap(k, "heap-2", "heap-2", "cherry", HOT, 0.0, [(0.0, -0.025, 0.56, 0.60), (0.08, -0.025, 0.62, 0.66), (0.62, -0.025, 0.62, 0.66), (0.80, -0.025, 0.55, 0.58), (0.90, -0.025, 0.36, 0.38), (0.94, -0.025, 0.14, 0.15)])
    for i, z in enumerate((-0.09, 0.0, 0.09)):
        lump(k, "fork-mark-%d" % (i + 1), "heap-2", "ink", HOT, (-0.17, 0.936, z), (0.030, 0.014, 0.028), lift=0.05)
    wedge(k, 1.31, [(-0.660, 0.56, 0.50), (-0.600, 0.62, 0.56), (-0.200, 0.52, 0.575), (0.300, 0.36, 0.575), (0.560, 0.29, 0.55), (0.612, 0.22, 0.48)])
    stick(k, "spade-cut", "heap-3", "ink", MATURE, (0.06, 0.440, 1.10), (0.10, 0.428, 1.52), 0.020, lift=0.05)
    plank(k, "stack-board-1", "stack", "ink", ROT, 0.695, 1.885, 0.860, 0.022, 0.080, 0.022)
    plank(k, "stack-board-2", "stack", "shade", GREY, 0.725, 1.915, 0.875, 0.066, 0.080, 0.022)
    plank(k, "stack-board-3", "stack", "shade", GREY, 0.675, 1.865, 0.850, 0.110, 0.080, 0.022)
    lump(k, "rust-f2", "post-f2", "cherry", ZINC, (0.714, 0.085, -0.640), (0.004, 0.050, 0.036))
    lump(k, "rust-f3", "post-f3", "cherry", ZINC, (0.714, 0.070, 0.655), (0.004, 0.044, 0.034))
    lump(k, "rust-f4", "post-f4", "cherry", ZINC, (0.714, 0.090, 1.930), (0.004, 0.052, 0.036))
    for i, z in enumerate((-0.20, -0.11, -0.02)):
        stick(k, "chalk-%d" % (i + 1), "board-2e", "cream", GREY, (0.659, 0.672, z), (0.659, 0.768, z + 0.03), 0.020)
    k.bend("check-f1", "post-f1", "ink", GREY, [(0.700, 0.900, -1.940, 0.011), (0.700, 0.760, -1.928, 0.013), (0.700, 0.600, -1.938, 0.011)])
    rank(k, "check-f1", (0.689, 0.60, -1.951), (0.713, 0.90, -1.915))
    return (
        text("The character: a comb of three bins between eight mushroom-headed posts in blue ground sleeves, walls of fat cocoa slats with air between them on a gnawed black foot, a green pudding of fresh waste bulging over the top, a hot cherry heap and a low cocoa wedge, the loose front boards full, full and half high.", "Die Figur: ein Kamm aus drei Kammern zwischen acht pilzköpfigen Pfosten in blauen Bodenhülsen, Wände aus dicken kakaobraunen Latten mit Luft dazwischen auf angenagtem schwarzem Fuß, ein grüner Pudding aus frischem Grünschnitt quillt über den Rand, daneben ein heißer kirschroter Haufen und ein flacher kakaobrauner Keil, die losen Frontbretter voll, voll und halb hoch."),
        text("Five slats of 140 mm with 60 mm of air per wall instead of six of 120 mm with 45 mm, 60 mm thick instead of 24 mm; front boards 60 mm thick; posts 104 mm instead of 90 mm with heads of 132 mm, sleeves 132 mm wide; the fresh heap is one pudding 1.24 m wide with a sunflower lump of leaves, the hot heap is painted cherry because it steams.", "Fünf Latten von 140 mm mit 60 mm Luft je Wand statt sechs von 120 mm mit 45 mm, 60 mm dick statt 24 mm; Frontbretter 60 mm dick; Pfosten 104 mm statt 90 mm mit 132-mm-Köpfen, Hülsen 132 mm breit; der frische Haufen ist ein 1,24 m breiter Pudding mit einem sonnengelben Laubklumpen, der heiße Haufen ist kirschrot gemalt, weil er dampft."),
        text("Channel battens are merged into the posts, each heap is one pudding. Traces of use: the black foot slats and bottom boards with their gnawed lower edge all round, the gap of the broken slat in the right outer wall with two stumps and their cream breaks, the fresh sunflower slat above it and the sunflower board in the front of bay 1, cherry rust blooms on three sleeves, a cream chalk tally on a loose board, an ink drying check, two twigs on the fresh heap, three fork holes in the hot heap, the spade cut in the mature compost and the stack of three boards on the ground.", "Die Führungsleisten sind mit den Pfosten verschmolzen, jeder Haufen ist ein Pudding. Gebrauchsspuren: ringsum die schwarzen Fußlatten und untersten Bretter mit angenagter Unterkante, die Lücke der ausgebrochenen Latte in der rechten Außenwand mit zwei Stummeln und ihren cremeweißen Bruchstellen, darüber die frische sonnengelbe Latte und das sonnengelbe Brett in der Front von Kammer 1, kirschrote Rostblüten an drei Hülsen, eine cremeweiße Kreide-Strichliste auf einem losen Brett, ein Trockenriss in Tusche, zwei Zweige auf dem frischen Haufen, drei Gabellöcher im heißen Haufen, der Spatenstich im reifen Kompost und der Stapel aus drei Brettern am Boden."),
        text("One slat per wall, channel battens, screw heads, crumbs and leaves; the steam over bay 2 is no body.", "Eine Latte je Wand, Führungsleisten, Schraubenköpfe, Krümel und Blätter; der Dampf über Kammer 2 ist kein Körper."),
    )


def toy(k):
    k.pen = 0.12
    for tag, side, z in POSTS:
        post(k, tag, 0.645 * side, z, 0.058, 0.068, 0.970, boot=(0.068, 0.09))
    rows = ((0.365, "shade", GREY), (0.615, "shade", GREY), (0.865, "shade", GREY))
    rotten(k, "wall-1-slat-1", "wall-1", -0.654, 0.690, 0.210, -1.972, 0.030, (0.075, 0.095, 0.066, 0.090, 0.062, 0.095, 0.072))
    k.egg("wall-1-stump-rear", "wall-1", "shade", GREY, "x", [(-0.654, 0.365, 0.090, 0.029), (-0.610, 0.365, 0.095, 0.030), (-0.500, 0.358, 0.080, 0.030), (-0.430, 0.346, 0.045, 0.026), (-0.400, 0.340, 0.018, 0.014)], exponent=5, cz=-1.972)
    rank(k, "wall-1-stump-rear", (-0.654, 0.27, -2.002), (-0.400, 0.46, -1.942))
    k.egg("wall-1-stump-front", "wall-1", "shade", GREY, "x", [(0.470, 0.384, 0.018, 0.014), (0.500, 0.378, 0.045, 0.026), (0.570, 0.368, 0.080, 0.030), (0.650, 0.365, 0.095, 0.030), (0.690, 0.365, 0.090, 0.029)], exponent=5, cz=-1.972)
    rank(k, "wall-1-stump-front", (0.470, 0.27, -2.002), (0.690, 0.46, -1.942))
    lath(k, "wall-1-slat-5", "wall-1", "sunflower", FRESH, -0.654, 0.690, 0.615, -1.972, 0.095, 0.030)
    lath(k, "wall-1-slat-6", "wall-1", "shade", GREY, -0.654, 0.690, 0.865, -1.972, 0.095, 0.030)
    for wall, z, x1, fringe in (("wall-2", -0.702, 0.595, (0.090, 0.066, 0.095, 0.070, 0.092, 0.064)), ("wall-3", 0.702, 0.595, (0.068, 0.095, 0.062, 0.090, 0.072, 0.095)), ("wall-4", 1.972, 0.690, (0.095, 0.066, 0.088, 0.062, 0.095, 0.070, 0.090))):
        rotten(k, wall + "-slat-1", wall, -0.654, x1, 0.210, z, 0.030, fringe)
        for i, (y, sw, mat) in enumerate(rows):
            lath(k, "%s-slat-%d" % (wall, i + 2), wall, sw, mat, -0.654, x1, y, z, 0.095, 0.030)
    k.egg("rear-slat-1", "wall-rear", "ink", ROT, "z", [(-2.002 + 0.572 * i, -0.684, 0.030, h) for i, h in enumerate((0.078, 0.095, 0.066, 0.090, 0.062, 0.095, 0.070, 0.088))], exponent=5, cz=0.115)
    rank(k, "rear-slat-1", (-0.714, 0.02, -2.002), (-0.654, 0.21, 2.002))
    for i, (y, sw, mat) in enumerate(rows):
        plank(k, "rear-slat-%d" % (i + 2), "wall-rear", sw, mat, -2.002, 2.002, -0.684, y, 0.030, 0.095)
    for bay, z, boards in (("1", -1.29, (("a", 0.085, 0.070, "ink", ROT), ("b", 0.32, 0.157, "shade", GREY), ("d", 0.56, 0.077, "sunflower", FRESH), ("e", 0.80, 0.157, "shade", GREY))), ("2", 0.0, (("a", 0.085, 0.070, "ink", ROT), ("b", 0.24, 0.077, "shade", GREY))), ("3", 1.29, (("a", 0.085, 0.070, "ink", ROT), ("b", 0.32, 0.157, "shade", GREY)))):
        for tag, y, hy, sw, mat in boards:
            plank(k, "board-%s%s" % (bay, tag), "boards-" + bay, sw, mat, z - 0.585, z + 0.585, FACE - 0.036 if bay == "2" else 0.645, y, 0.036, hy)
    for tag, y in LOOSE:
        plank(k, "board-" + tag, "board-" + tag, "shade", GREY, -0.585, 0.585, FACE - 0.036, y, 0.036, 0.077)
    heap(k, "heap-1", "heap-1", "grass", GREEN, -1.31, [(0.0, -0.02, 0.55, 0.52), (0.10, -0.02, 0.61, 0.57), (0.72, -0.02, 0.61, 0.57), (0.92, -0.03, 0.52, 0.48), (1.04, -0.03, 0.30, 0.28), (1.075, -0.03, 0.12, 0.11)])
    lump(k, "heap-1-leaves", "heap-1", "sunflower", GREEN, (0.28, 0.93, -1.08), (0.22, 0.14, 0.22), top=0.2)
    heap(k, "heap-2", "heap-2", "cherry", HOT, 0.0, [(0.0, -0.02, 0.55, 0.60), (0.10, -0.02, 0.61, 0.66), (0.62, -0.02, 0.61, 0.66), (0.82, -0.02, 0.52, 0.56), (0.91, -0.02, 0.32, 0.34), (0.94, -0.02, 0.13, 0.14)])
    for i, z in enumerate((-0.07, 0.07)):
        lump(k, "fork-mark-%d" % (i + 1), "heap-2", "ink", HOT, (-0.15, 0.938, z), (0.042, 0.016, 0.040), lift=0.05)
    wedge(k, 1.31, [(-0.650, 0.56, 0.50), (-0.590, 0.62, 0.56), (-0.200, 0.52, 0.575), (0.300, 0.36, 0.575), (0.550, 0.29, 0.55), (0.605, 0.22, 0.48)])
    stick(k, "spade-cut", "heap-3", "ink", MATURE, (0.06, 0.446, 1.12), (0.10, 0.434, 1.50), 0.030, lift=0.05)
    plank(k, "stack-board-1", "stack", "ink", ROT, 0.70, 1.89, 0.860, 0.030, 0.085, 0.030)
    plank(k, "stack-board-2", "stack", "shade", GREY, 0.72, 1.91, 0.865, 0.090, 0.085, 0.030)
    lump(k, "rust-f3", "post-f3", "cherry", ZINC, (0.717, 0.090, 0.650), (0.005, 0.072, 0.052))
    stick(k, "chalk-1", "board-2e", "cream", GREY, (0.651, 0.675, -0.14), (0.651, 0.765, -0.10), 0.030)
    return (
        text("The toy: three bins between eight mushroom posts in blue sleeves, four fat slats per wall on a black gnawed foot, the green pudding over the top, the cherry heap and the cocoa wedge behind fronts full, full and half high.", "Das Spielzeug: drei Kammern zwischen acht Pilzpfosten in blauen Hülsen, vier dicke Latten je Wand auf schwarzem angenagtem Fuß, der grüne Pudding über dem Rand, der kirschrote Haufen und der kakaobraune Keil hinter Fronten voll, voll und halb hoch."),
        text("Four slats of 190 mm with 60 mm of air per wall, 60 mm thick (1.2 times the 1:50 slat); front boards 72 mm thick, posts 116 mm with 136-mm heads, sleeves 136 mm wide and 180 mm high, fork holes, spade cut and chalk stroke 1.5 times as fat, so that every colour survives the 0.3 mm contour.", "Vier Latten von 190 mm mit 60 mm Luft je Wand, 60 mm dick (1,2-mal die Latte von 1:50); Frontbretter 72 mm dick, Pfosten 116 mm mit 136-mm-Köpfen, Hülsen 136 mm breit und 180 mm hoch, Gabellöcher, Spatenstich und Kreidestrich 1,5-mal so dick, damit jede Farbe die 0,3-mm-Kontur übersteht."),
        text("The fixed front boards of bay 1 are four of unequal height, those of bay 3 two; the stack has two boards. Traces of use: the black gnawed foot all round, the gap in the right outer wall with its two stumps under the fresh sunflower slat, the sunflower board in the front of bay 1, one rust bloom, one chalk stroke, two fork holes, the spade cut, the stack.", "Die festen Frontbretter von Kammer 1 sind vier ungleich hohe, die von Kammer 3 zwei; der Stapel hat zwei Bretter. Gebrauchsspuren: ringsum der schwarze angenagte Fuß, die Lücke in der rechten Außenwand mit ihren zwei Stummeln unter der frischen sonnengelben Latte, das sonnengelbe Brett in der Front von Kammer 1, eine Rostblüte, ein Kreidestrich, zwei Gabellöcher, der Spatenstich, der Stapel."),
        text("A fifth slat per wall, cream breaks, clippings lump, twigs, third fork hole, two rust blooms, drying check, third stack board.", "Eine fünfte Latte je Wand, cremeweiße Bruchstellen, Schnittgutklumpen, Zweige, drittes Gabelloch, zwei Rostblüten, Trockenriss, drittes Stapelbrett."),
    )


def pictogram(k):
    k.pen = 0.08
    for tag, side, z in POSTS:
        post(k, tag, 0.640 * side, z * 0.997, 0.068, 0.074, 0.965, boot=(0.086, 0.10) if side == 1 else None)
    rows = ((0.47, "shade", GREY), (0.81, "shade", GREY))
    rotten(k, "wall-1-slat-1", "wall-1", -0.634, 0.690, 0.270, -1.964, 0.040, (0.100, 0.125, 0.086, 0.120, 0.090, 0.125))
    lath(k, "wall-1-slat-5", "wall-1", "sunflower", FRESH, -0.634, 0.690, 0.81, -1.964, 0.130, 0.040)
    for wall, z, x1, fringe in (("wall-2", -0.702, 0.590, (0.120, 0.088, 0.125, 0.092, 0.118)), ("wall-3", 0.702, 0.590, (0.090, 0.125, 0.086, 0.120, 0.096)), ("wall-4", 1.964, 0.690, (0.125, 0.090, 0.118, 0.086, 0.125, 0.094))):
        rotten(k, wall + "-slat-1", wall, -0.634, x1, 0.270, z, 0.040, fringe)
        for i, (y, sw, mat) in enumerate(rows):
            lath(k, "%s-slat-%d" % (wall, i + 2), wall, sw, mat, -0.634, x1, y, z, 0.130, 0.040)
    k.egg("rear-slat-1", "wall-rear", "ink", ROT, "z", [(-2.004 + 0.668 * i, -0.674, 0.040, h) for i, h in enumerate((0.100, 0.125, 0.088, 0.120, 0.090, 0.125, 0.096))], exponent=5, cz=0.145)
    rank(k, "rear-slat-1", (-0.714, 0.02, -2.004), (-0.634, 0.27, 2.004))
    for i, (y, sw, mat) in enumerate(rows):
        plank(k, "rear-slat-%d" % (i + 2), "wall-rear", sw, mat, -2.004, 2.004, -0.674, y, 0.040, 0.130)
    for bay, z, boards in (("1", -1.29, (("a", 0.10, 0.085, "ink", ROT), ("b", 0.33, 0.145, "shade", GREY), ("d", 0.60, 0.120, "sunflower", FRESH), ("e", 0.84, 0.117, "shade", GREY))), ("2", 0.0, (("a", 0.10, 0.085, "ink", ROT), ("b", 0.25, 0.065, "shade", GREY))), ("3", 1.29, (("a", 0.10, 0.085, "ink", ROT), ("b", 0.33, 0.145, "shade", GREY)))):
        for tag, y, hy, sw, mat in boards:
            plank(k, "board-%s%s" % (bay, tag), "boards-" + bay, sw, mat, z - 0.575, z + 0.575, FACE - 0.045 if bay == "2" else 0.640, y, 0.045, hy)
    for tag, y in LOOSE:
        plank(k, "board-" + tag, "board-" + tag, "shade", GREY, -0.575, 0.575, FACE - 0.045, y, 0.045, 0.077)
    heap(k, "heap-1", "heap-1", "grass", GREEN, -1.31, [(0.0, -0.02, 0.54, 0.51), (0.12, -0.02, 0.59, 0.56), (0.76, -0.02, 0.59, 0.56), (1.0, -0.03, 0.42, 0.40), (1.085, -0.03, 0.16, 0.15)])
    lump(k, "heap-1-leaves", "heap-1", "sunflower", GREEN, (0.26, 0.93, -1.10), (0.26, 0.15, 0.25), top=0.2)
    heap(k, "heap-2", "heap-2", "cherry", HOT, 0.0, [(0.0, -0.02, 0.54, 0.59), (0.12, -0.02, 0.59, 0.65), (0.64, -0.02, 0.59, 0.65), (0.86, -0.02, 0.46, 0.50), (0.94, -0.02, 0.18, 0.20)])
    wedge(k, 1.31, [(-0.630, 0.56, 0.50), (-0.560, 0.62, 0.56), (-0.100, 0.50, 0.57), (0.400, 0.33, 0.57), (0.590, 0.24, 0.50)])
    plank(k, "stack-board-1", "stack", "shade", GREY, 0.70, 1.88, 0.850, 0.050, 0.100, 0.050)
    lump(k, "rust-f3", "post-f3", "cherry", ZINC, (0.732, 0.100, 0.643), (0.006, 0.085, 0.066))
    return (
        text("The pictogram: three bins, eight fat posts, three slats per wall with the black foot, the green pudding with its yellow lump, the cherry heap, the cocoa wedge.", "Das Piktogramm: drei Kammern, acht dicke Pfosten, drei Latten je Wand mit schwarzem Fuß, der grüne Pudding mit gelbem Klumpen, der kirschrote Haufen, der kakaobraune Keil."),
        text("Three slats of 260 mm with 80 mm of air per wall, 80 mm thick (1.6 times the 1:50 slat); front boards 90 mm thick, posts 136 mm with 148-mm heads, the four front sleeves 172 mm wide and 200 mm high, the leaf lump 0.5 m, so that every colour survives the 0.2 mm contour.", "Drei Latten von 260 mm mit 80 mm Luft je Wand, 80 mm dick (1,6-mal die Latte von 1:50); Frontbretter 90 mm dick, Pfosten 136 mm mit 148-mm-Köpfen, die vier vorderen Hülsen 172 mm breit und 200 mm hoch, der Laubklumpen 0,5 m, damit jede Farbe die 0,2-mm-Kontur übersteht."),
        text("The right outer wall is the black foot and the fresh sunflower slat with the gap between them, the fixed fronts of bays 2 and 3 are the black foot and one board each, the stack is one board, the rear posts stand without sleeves. Traces of use: the black gnawed foot all round, the gap under the fresh sunflower slat, the sunflower board in the front of bay 1, one rust bloom, the board on the ground.", "Die rechte Außenwand besteht aus dem schwarzen Fuß und der frischen sonnengelben Latte mit der Lücke dazwischen, die festen Fronten der Kammern 2 und 3 sind je der schwarze Fuß und ein Brett, der Stapel ist ein Brett, die hinteren Pfosten stehen ohne Hülsen. Gebrauchsspuren: ringsum der schwarze angenagte Fuß, die Lücke unter der frischen sonnengelben Latte, das sonnengelbe Brett in der Front von Kammer 1, eine Rostblüte, das Brett am Boden."),
        text("Stumps, rear sleeves, twig, fork holes, spade cut, chalk.", "Stummel, hintere Hülsen, Zweig, Gabellöcher, Spatenstich, Kreide."),
    )


def confetti(k):
    k.pen = 0.045
    for tag, side, z in POSTS:
        post(k, tag, 0.625 * side, z * 0.99, 0.085, 0.089, 0.960)
    lath(k, "wall-1-slat-2", "wall-1", "shade", GREY, -0.594, 0.680, 0.280, -1.944, 0.260, 0.060)
    lath(k, "wall-1-slat-5", "wall-1", "sunflower", FRESH, -0.594, 0.680, 0.760, -1.944, 0.200, 0.060)
    for wall, z, x1 in (("wall-2", -0.702, 0.560), ("wall-3", 0.702, 0.560), ("wall-4", 1.944, 0.680)):
        lath(k, wall + "-slat-2", wall, "shade", GREY, -0.594, x1, 0.490, z, 0.470, 0.060)
    plank(k, "rear-slat-2", "wall-rear", "shade", GREY, -2.004, 2.004, -0.654, 0.490, 0.060, 0.470)
    plank(k, "board-1b", "boards-1", "shade", GREY, -1.840, -0.740, 0.625, 0.250, 0.065, 0.235)
    plank(k, "board-1d", "boards-1", "sunflower", FRESH, -1.840, -0.740, 0.625, 0.620, 0.065, 0.135)
    plank(k, "board-1e", "boards-1", "shade", GREY, -1.840, -0.740, 0.625, 0.860, 0.065, 0.100)
    plank(k, "board-2b", "boards-2", "shade", GREY, -0.550, 0.550, FACE - 0.065, 0.165, 0.065, 0.150)
    plank(k, "board-3b", "boards-3", "shade", GREY, 0.740, 1.840, 0.625, 0.245, 0.065, 0.230)
    for tag, y in LOOSE:
        plank(k, "board-" + tag, "board-" + tag, "shade", GREY, -0.550, 0.550, FACE - 0.065, y, 0.065, 0.077)
    heap(k, "heap-1", "heap-1", "grass", GREEN, -1.31, [(0.0, -0.02, 0.50, 0.49), (0.14, -0.02, 0.55, 0.535), (0.78, -0.02, 0.55, 0.535), (1.02, -0.02, 0.38, 0.37), (1.095, -0.02, 0.15, 0.14)])
    heap(k, "heap-2", "heap-2", "cherry", HOT, 0.0, [(0.0, -0.02, 0.50, 0.57), (0.14, -0.02, 0.55, 0.63), (0.66, -0.02, 0.55, 0.63), (0.88, -0.02, 0.42, 0.48), (0.94, -0.02, 0.18, 0.20)])
    wedge(k, 1.31, [(-0.590, 0.56, 0.49), (-0.520, 0.62, 0.535), (0.0, 0.47, 0.535), (0.500, 0.30, 0.535), (0.555, 0.24, 0.48)])
    plank(k, "stack-board-1", "stack", "shade", GREY, 0.72, 1.86, 0.835, 0.060, 0.115, 0.060)
    return (
        text("The confetti: three bins of cocoa slabs between eight fat posts, a green, a cherry and a cocoa heap, one yellow slat and one yellow board.", "Das Konfetti: drei Kammern aus kakaobraunen Platten zwischen acht dicken Pfosten, ein grüner, ein kirschroter und ein kakaobrauner Haufen, eine gelbe Latte und ein gelbes Brett."),
        text("Walls are closed slabs 120 mm thick (five times the slat), fronts 130 mm, posts 170 mm with 178-mm heads set 20 mm inwards, the fresh slat and the fresh board swollen to 0.40 m and 0.27 m, the board on the ground 0.23 m by 0.12 m; drawn with a 0.045 pen (0.11 mm contour) so that the 120 mm walls keep their cocoa in the plan.", "Die Wände sind geschlossene, 120 mm dicke Platten (fünffache Latte), die Fronten 130 mm, die Pfosten 170 mm mit 178-mm-Köpfen und 20 mm nach innen gesetzt, die frische Latte und das frische Brett auf 0,40 m und 0,27 m geschwollen, das Brett am Boden 0,23 m auf 0,12 m; mit einem 0,045er Stift gezeichnet (0,11 mm Kontur), damit die 120 mm dicken Wände im Grundriss ihr Kakaobraun behalten."),
        text("Slats merged into one slab per wall, sleeves into the posts, lumps into the heaps; the four loose boards of bay 2 keep their own bones and still lift out. Traces of use: the fresh sunflower slat in the right outer wall, the sunflower board in the front of bay 1 and the board lying on the ground.", "Die Latten sind zu einer Platte je Wand verschmolzen, die Hülsen mit den Pfosten, die Klumpen mit den Haufen; die vier losen Bretter von Kammer 2 behalten ihre Knochen und lassen sich weiter herausheben. Gebrauchsspuren: die frische sonnengelbe Latte in der rechten Außenwand, das sonnengelbe Brett in der Front von Kammer 1 und das Brett am Boden."),
        text("Air gaps, black foot, gap of the broken slat, sleeves, rust, leaf lump and every smaller trace.", "Luftspalte, schwarzer Fuß, Lücke der ausgebrochenen Latte, Hülsen, Rost, Laubklumpen und alle kleineren Spuren."),
    )


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    k.carried()
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-23")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
