"""🐞 Goofy used insect hotel: every number placed by hand (rest-pose metres: ahead to the open face, up, left; the front view shows −left on its left hand: logs, block and the emptied compartment there, bricks and reeds on the right hand).

Usage: python3 used-insect-hotel.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-insect-hotel.md
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from board import X, Y
from objects_board import Board, text

SLUG = "🪑️objects/used-insect-hotel"
GREY, FRESH, HARD, CLAY, REED, CONE, FELT, ZINC, STONE = "larch-weathered", "larch-new", "hardwood-drilled", "clay-brick", "reed", "pine-cone", "bitumen-felt", "galv-rusted", "concrete-weathered"


def rank(k, id, lo, hi, e=0.0, f=0.0, p=0.0):
    """🥇 Paints a part by its nearest face in every view: low and high corner (ahead, up, left), with lifts per view."""
    k.centre[id] = tuple((a + b) / 2 for a, b in zip(lo, hi))
    k.near[id] = {"e": (hi[2] - lo[2]) / 2 + e, "f": (hi[0] - lo[0]) / 2 + f, "p": (hi[1] - lo[1]) / 2 + p}


def block(k, id, bone, sw, mat, x, y, z, **lift):
    """🧼 A soap-bar block between two places ahead, up and left."""
    k.box(id, bone, sw, mat, (x[0] + x[1]) / 2, (y[0] + y[1]) / 2, (z[0] + z[1]) / 2, (x[1] - x[0]) / 2, (y[1] - y[0]) / 2, (z[1] - z[0]) / 2)
    rank(k, id, (x[0], y[0], z[0]), (x[1], y[1], z[1]), **lift)


def post(k, tag, z, rows):
    """🦵 One leg: rows of (up, centre ahead, half depth, half width)."""
    k.egg("post-" + tag, "post-" + tag, "shade", GREY, "y", rows, exponent=4, cz=z)
    rank(k, "post-" + tag, (-max(r[2] for r in rows), rows[0][0], z - max(r[3] for r in rows)), (max(r[2] for r in rows), rows[-1][0], z + max(r[3] for r in rows)))


def slope(k, id, sw, mat, rows, exponent=5, bone="roof", **lift):
    """🎩 A piece of roof: upright sections along the row, rows of (left, centre up, rear end, front end, half thickness)."""
    q = k.rotation(bone, X, Y)
    sections = [{"at": k.point(bone, ((a + b) / 2, y, z)), "rx": round((b - a) / 2, 4), "ry": h, "exponent": exponent, "rotation": q} for z, y, a, b, h in rows]
    k._both(id, bone, sw, mat, "body", sections, (0.0, 0.0, 0.0), None)
    rank(k, id, (min(r[2] for r in rows), min(r[1] - r[4] for r in rows), min(r[0] for r in rows)), (max(r[3] for r in rows), max(r[1] + r[4] for r in rows), max(r[0] for r in rows)), **lift)


def roll(k, id, bone, sw, mat, z, y, rows, **lift):
    """🪵 A round billet lying ahead: rows of (ahead, radius)."""
    k.egg(id, bone, sw, mat, "x", [(x, y, r, r) for x, r in rows], cz=z)
    r = max(row[1] for row in rows)
    rank(k, id, (rows[0][0], y - r, z - r), (rows[-1][0], y + r, z + r), **lift)


def dot(k, id, bone, sw, mat, x, y, z, r, ry=None, **lift):
    """⚫ A flat round mark on the open face: place ahead, up, left, radius (and a radius up where it is not round)."""
    k.bead(id, bone, sw, mat, (x, y, z), (0.004, ry or r, r))
    rank(k, id, (x - 0.004, y - (ry or r), z - r), (x + 0.004, y + (ry or r), z + r), **lift)


def ball(k, id, bone, sw, mat, c, r, **lift):
    """🫧 A ball: centre and radii (ahead, up, left)."""
    k.bead(id, bone, sw, mat, c, r)
    rank(k, id, tuple(c[i] - r[i] for i in range(3)), tuple(c[i] + r[i] for i in range(3)), **lift)


def hose(k, id, bone, sw, mat, points, **lift):
    """🪢 A straight or bent hose of (ahead, up, left, radius)."""
    if len(points) == 2:
        k.bar(id, bone, sw, mat, points[0][:3], points[1][:3], points[0][3], points[1][3])
    else:
        k.bend(id, bone, sw, mat, points, sagittal=False)
    rank(k, id, tuple(min(p[i] - p[3] for p in points) for i in range(3)), tuple(max(p[i] + p[3] for p in points) for i in range(3)), **lift)


def character(k):
    k.pen = 0.10
    for tag, z in (("l", 0.405), ("r", -0.405)):
        block(k, "pad-" + tag, "footing-" + tag, "shade", STONE, (-0.15, 0.15), (0.0, 0.044), (z - 0.15, z + 0.15))
        post(k, tag, z, [(0.045, 0.0, 0.050, 0.050), (0.12, 0.0, 0.054, 0.054), (0.40, 0.0, 0.047, 0.047), (0.80, 0.0, 0.045, 0.045), (1.20, 0.0, 0.049, 0.049), (1.29, 0.0, 0.049, 0.049)])
        block(k, "shoe-" + tag, "post-" + tag, "sky", ZINC, (-0.068, 0.068), (0.040, 0.205), (z - 0.062, z + 0.062))
    dot(k, "rust-r", "post-r", "cherry", ZINC, 0.069, 0.105, -0.418, 0.034, 0.046)
    dot(k, "rust-l", "post-l", "cherry", ZINC, 0.069, 0.160, 0.420, 0.026, 0.026)
    ball(k, "algae", "post-r", "grass", GREY, (0.012, 0.240, -0.440), (0.046, 0.050, 0.022))
    block(k, "back", "cabinet", "shade", GREY, (-0.100, -0.080), (0.515, 1.255), (-0.350, 0.350))
    block(k, "gloom", "cabinet", "ink", GREY, (-0.081, -0.069), (0.530, 1.225), (-0.338, 0.338))
    block(k, "bottom", "cabinet", "sunflower", FRESH, (-0.104, 0.108), (0.468, 0.528), (-0.366, 0.366))
    block(k, "top", "cabinet", "shade", GREY, (-0.085, 0.100), (1.216, 1.250), (-0.352, 0.352))
    block(k, "side-l", "cabinet", "shade", GREY, (-0.100, 0.100), (0.520, 1.250), (0.336, 0.362))
    block(k, "side-r", "cabinet", "shade", GREY, (-0.100, 0.100), (0.520, 1.250), (-0.362, -0.336))
    block(k, "divider", "cabinet", "shade", GREY, (-0.080, 0.096), (0.525, 1.222), (0.060, 0.090))
    block(k, "shelf-a", "cabinet", "shade", GREY, (-0.080, 0.095), (0.862, 0.890), (0.084, 0.340))
    block(k, "shelf-b", "cabinet", "shade", GREY, (-0.080, 0.095), (0.754, 0.782), (-0.340, 0.066))
    block(k, "shelf-c", "cabinet", "shade", GREY, (-0.080, 0.095), (1.006, 1.034), (-0.340, 0.066))
    for tag, x in (("rear", -0.090), ("front", 0.092)):
        k.egg("gable-" + tag, "cabinet", "shade", GREY, "y", [(1.246, x, 0.011, 0.345), (1.310, x, 0.012, 0.350), (1.390, x, 0.012, 0.240), (1.470, x, 0.012, 0.110), (1.525, x, 0.011, 0.024)], exponent=6)
        rank(k, "gable-" + tag, (x - 0.012, 1.246, -0.35), (x + 0.012, 1.525, 0.35))
    for i, (z, y0, y1) in enumerate(((-0.105, 1.315, 1.375), (0.0, 1.325, 1.430), (0.105, 1.315, 1.375))):
        hose(k, "slot-%d" % (i + 1), "cabinet", "ink", GREY, [(0.102, y0, z, 0.012), (0.102, y1, z, 0.012)])
    slope(k, "roof-board-r", "shade", GREY, [(-0.530, 1.240, -0.125, 0.174, 0.018), (-0.470, 1.262, -0.125, 0.174, 0.020), (-0.400, 1.302, -0.125, 0.174, 0.020), (-0.200, 1.421, -0.125, 0.174, 0.020), (-0.040, 1.516, -0.125, 0.174, 0.020), (0.004, 1.530, -0.125, 0.174, 0.018)])
    slope(k, "roof-board-l", "shade", GREY, [(-0.004, 1.530, -0.125, 0.174, 0.018), (0.040, 1.516, -0.125, 0.174, 0.020), (0.200, 1.421, -0.125, 0.174, 0.020), (0.400, 1.302, -0.125, 0.174, 0.020), (0.470, 1.262, -0.125, 0.174, 0.020), (0.530, 1.240, -0.125, 0.174, 0.018)])
    slope(k, "bare-board", "sunflower", GREY, [(-0.527, 1.264, 0.010, 0.179, 0.013), (-0.470, 1.285, 0.010, 0.179, 0.014), (-0.360, 1.347, 0.010, 0.179, 0.014), (-0.225, 1.427, 0.010, 0.179, 0.013)], e=0.004, f=0.004, p=0.14)
    slope(k, "felt", "grass", FELT, [(-0.246, 1.434, -0.130, 0.176, 0.022), (-0.200, 1.461, -0.130, 0.180, 0.024), (-0.120, 1.508, -0.130, 0.180, 0.025), (-0.036, 1.558, -0.130, 0.180, 0.026), (0.0, 1.573, -0.130, 0.180, 0.026), (0.036, 1.558, -0.130, 0.180, 0.026), (0.200, 1.461, -0.130, 0.180, 0.024), (0.400, 1.343, -0.130, 0.180, 0.024), (0.470, 1.303, -0.130, 0.180, 0.024), (0.532, 1.281, -0.130, 0.180, 0.020)], e=0.2845, p=0.01)
    slope(k, "felt-torn", "grass", FELT, [(-0.532, 1.281, -0.130, 0.042, 0.020), (-0.470, 1.303, -0.130, 0.018, 0.024), (-0.400, 1.343, -0.130, 0.064, 0.024), (-0.330, 1.384, -0.130, 0.030, 0.024), (-0.240, 1.437, -0.130, 0.060, 0.022)], e=0.004, p=0.13)
    hose(k, "felt-lip", "roof", "grass", FELT, [(0.070, 1.462, -0.246, 0.022), (0.115, 1.472, -0.256, 0.028), (0.166, 1.466, -0.250, 0.024)], e=0.30, f=0.02, p=0.20)
    for i, (x, z, y) in enumerate(((0.120, -0.440, 1.318), (0.125, -0.330, 1.381))):
        slope(k, "nail-%d" % (i + 1), "ink", ZINC, [(z - 0.014, y - 0.008, x - 0.006, x + 0.006, 0.004), (z - 0.006, y - 0.004, x - 0.013, x + 0.013, 0.006), (z + 0.006, y + 0.004, x - 0.013, x + 0.013, 0.006), (z + 0.014, y + 0.008, x - 0.006, x + 0.006, 0.004)], exponent=2, e=0.24, p=0.28)
    for i, (x, z, y, r, tilt) in enumerate(((-0.040, 0.300, 1.427, 0.048, -0.59), (0.075, 0.390, 1.374, 0.034, -0.59), (-0.055, -0.170, 1.503, 0.036, 0.59))):
        slope(k, "lichen-%d" % (i + 1), "cream", FELT, [(z + r * a, y + tilt * r * a, x - r * b, x + r * b, 0.007) for a, b in ((-0.98, 0.22), (-0.85, 0.53), (-0.5, 0.87), (0.0, 1.0), (0.5, 0.87), (0.85, 0.53), (0.98, 0.22))], exponent=2, e=0.35 if z < 0 else 0.0, p=0.25)
    for i, (y, h) in enumerate(((0.583, 0.054), (0.692, 0.054), (0.802, 0.054))):
        block(k, "brick-%d" % (i + 1), "fill-bricks", "cherry", CLAY, (-0.035, 0.085), (y - h, y + h), (0.096, 0.332))
        for j, z in enumerate((0.143, 0.214, 0.285)):
            dot(k, "brick-%d-hole-%d" % (i + 1, j + 1), "fill-bricks", "ink", CLAY, 0.086, y, z, 0.022, 0.024)
    ball(k, "brick-chip", "fill-bricks", "cream", CLAY, (0.070, 0.842, 0.316), (0.022, 0.022, 0.024), f=0.002)
    roll(k, "log-a", "fill-logs", "shade", HARD, -0.236, 0.633, [(-0.068, 0.094), (-0.050, 0.100), (0.060, 0.102), (0.078, 0.098)])
    roll(k, "log-a-face", "fill-logs", "cream", HARD, -0.236, 0.633, [(0.070, 0.080), (0.080, 0.082), (0.086, 0.078)])
    roll(k, "log-b", "fill-logs", "shade", HARD, -0.040, 0.627, [(-0.068, 0.088), (-0.050, 0.094), (0.056, 0.096), (0.074, 0.092)])
    roll(k, "log-b-face", "fill-logs", "cream", HARD, -0.040, 0.627, [(0.066, 0.074), (0.076, 0.076), (0.082, 0.072)])
    for i, (z, y, r, sw) in enumerate(((-0.272, 0.668, 0.013, "ink"), (-0.206, 0.676, 0.017, "shade"), (-0.268, 0.602, 0.017, "ink"), (-0.205, 0.606, 0.012, "ink"), (-0.236, 0.640, 0.010, "ink"))):
        dot(k, "log-a-hole-%d" % (i + 1), "fill-logs", sw, HARD, 0.088, y, z, r)
    for i, (z, y, r, sw) in enumerate(((-0.066, 0.655, 0.016, "ink"), (-0.014, 0.600, 0.017, "shade"), (-0.068, 0.598, 0.012, "ink"))):
        dot(k, "log-b-hole-%d" % (i + 1), "fill-logs", sw, HARD, 0.084, y, z, r)
    hose(k, "log-b-check", "fill-logs", "ink", HARD, [(0.083, 0.630, -0.036, 0.004), (0.083, 0.690, 0.004, 0.010)])
    block(k, "block", "fill-block", "sunflower", HARD, (-0.070, 0.085), (0.786, 0.998), (-0.332, 0.056))
    for i, (z, y, r, sw) in enumerate(((-0.288, 0.948, 0.018, "ink"), (-0.206, 0.952, 0.013, "ink"), (-0.118, 0.946, 0.020, "shade"), (-0.030, 0.950, 0.014, "ink"), (-0.244, 0.888, 0.014, "ink"), (-0.066, 0.884, 0.018, "ink"), (0.012, 0.888, 0.012, "ink"), (-0.290, 0.830, 0.020, "shade"), (-0.198, 0.828, 0.017, "ink"), (-0.112, 0.832, 0.012, "ink"), (-0.024, 0.826, 0.017, "ink"))):
        dot(k, "block-hole-%d" % (i + 1), "fill-block", sw, HARD, 0.086, y, z, r)
    hose(k, "block-check", "fill-block", "ink", HARD, [(0.086, 0.988, -0.168, 0.009), (0.086, 0.930, -0.160, 0.007), (0.086, 0.868, -0.174, 0.004)])
    for i, (x, z, rx, ry, rz) in enumerate(((0.030, -0.262, 0.038, 0.034, 0.034), (0.046, -0.128, 0.028, 0.030, 0.044), (-0.005, -0.010, 0.034, 0.036, 0.032))):
        ball(k, "cone-%d" % (i + 1), "fill-cones", "shade", CONE, (x, 1.034 + ry, z), (rx, ry, rz))
    block(k, "case-bottom", "reed-box", "shade", GREY, (-0.080, 0.086), (0.891, 0.913), (0.094, 0.334))
    block(k, "case-top", "reed-box", "shade", GREY, (-0.080, 0.086), (1.190, 1.212), (0.094, 0.334))
    block(k, "case-l", "reed-box", "shade", GREY, (-0.080, 0.086), (0.905, 1.200), (0.314, 0.336))
    block(k, "case-r", "reed-box", "shade", GREY, (-0.080, 0.086), (0.905, 1.200), (0.092, 0.114))
    block(k, "case-back", "reed-box", "ink", GREY, (-0.080, -0.064), (0.905, 1.200), (0.108, 0.320))
    for i, (z, y, x1) in enumerate(((0.148, 0.950, 0.086), (0.214, 0.948, 0.078), (0.280, 0.950, 0.090), (0.181, 1.010, 0.080), (0.248, 1.010, 0.088))):
        roll(k, "stem-%d" % (i + 1), "reed-box", "cream", REED, z, y, [(-0.062, 0.031), (-0.044, 0.034), (x1 - 0.010, 0.034), (x1, 0.032)])
        dot(k, "stem-%d-bore" % (i + 1), "reed-box", "ink", REED, x1 + 0.001, y, z, 0.007)
    hose(k, "stem-loose", "reed-box", "cream", REED, [(-0.040, 1.070, 0.272, 0.020), (0.078, 1.066, 0.158, 0.023)])
    block(k, "guard-top", "guard", "shade", GREY, (0.106, 0.138), (1.198, 1.238), (-0.346, 0.346))
    block(k, "guard-bottom", "guard", "shade", GREY, (0.106, 0.138), (0.526, 0.566), (-0.346, 0.346))
    block(k, "guard-stile-l", "guard", "shade", GREY, (0.106, 0.138), (0.556, 1.208), (0.308, 0.348))
    block(k, "guard-stile-r", "guard", "shade", GREY, (0.106, 0.138), (0.556, 1.208), (-0.348, -0.308))
    for i, (z, y0, y1) in enumerate(((-0.170, 0.560, 1.020), (0.0, 0.560, 1.204), (0.160, 0.560, 1.204))):
        hose(k, "mesh-up-%d" % (i + 1), "guard", "ink", ZINC, [(0.120, y0, z, 0.004), (0.120, y1, z, 0.004)])
    for i, (y, z0) in enumerate(((0.720, -0.315), (0.875, -0.315), (1.060, -0.030))):
        hose(k, "mesh-cross-%d" % (i + 1), "guard", "ink", ZINC, [(0.120, y, z0, 0.004), (0.120, y, 0.315, 0.004)])
    hose(k, "mesh-curl-1", "guard", "ink", ZINC, [(0.120, 1.010, -0.170, 0.004), (0.126, 1.060, -0.176, 0.005), (0.134, 1.090, -0.205, 0.005), (0.138, 1.078, -0.236, 0.006), (0.136, 1.052, -0.236, 0.007)])
    hose(k, "mesh-curl-2", "guard", "ink", ZINC, [(0.120, 1.060, -0.020, 0.004), (0.126, 1.066, -0.060, 0.005), (0.134, 1.092, -0.084, 0.005), (0.138, 1.118, -0.070, 0.006), (0.136, 1.122, -0.046, 0.007)])
    ball(k, "hinge-l", "guard", "sky", ZINC, (0.132, 1.226, 0.220), (0.020, 0.022, 0.036))
    ball(k, "hinge-r", "guard", "sky", ZINC, (0.132, 1.226, -0.220), (0.020, 0.022, 0.036))
    ball(k, "hook", "guard", "sky", ZINC, (0.142, 0.540, 0.074), (0.018, 0.030, 0.020))
    return (
        text("The character: a little house on two brown legs in blue boots under a fat green felt hat, its open face a patchwork of five guest rooms: two cream log faces, a sunflower cheese block full of holes, cherry bricks, a stack of cream reed tubes and one black empty room with three cones behind a torn wire net.", "Die Figur: ein Häuschen auf zwei braunen Beinen in blauen Stiefeln unter einem dicken grünen Hut aus Dachpappe, sein offenes Gesicht ein Flickwerk aus fünf Gästezimmern: zwei cremeweiße Stammscheiben, ein sonnengelber Käseblock voller Löcher, kirschrote Ziegel, ein Stapel cremeweißer Schilfröhren und ein schwarzes leeres Zimmer mit drei Zapfen hinter einem zerrissenen Drahtnetz."),
        text("Roof 90 mm thick instead of 27 mm with a soft ridge and flicked-up eaves; boards 26 to 34 mm instead of 20 to 28 mm, bottom board 60 mm; six reed tubes of 46 to 68 mm instead of a bundle of 10 mm stems; three round holes per brick instead of eight; drill holes 20 to 40 mm instead of 2 to 9 mm; shoes swollen to 136 mm; the net has three uprights and three cross wires instead of 25 mm mesh.", "Dach 90 mm dick statt 27 mm mit weichem First und hochgebogenen Traufen; Bretter 26 bis 34 mm statt 20 bis 28 mm, Bodenbrett 60 mm; sechs Schilfröhren von 46 bis 68 mm statt eines Bündels aus 10-mm-Halmen; drei runde Löcher je Ziegel statt acht; Bohrlöcher 20 bis 40 mm statt 2 bis 9 mm; Schuhe auf 136 mm geschwollen; das Netz hat drei senkrechte und drei waagrechte Drähte statt 25-mm-Maschen."),
        text("Traces of use: the felt torn off the front right corner with a rolled-up lip, sunflower bare board and two nail holes below it, three cream lichen rings; the hole in the net with two curled wire ends in front of the emptied room, which keeps three cones; the half-empty reed cassette with one loose tube; drill holes open in ink or sealed with cocoa loam, drying checks in block and log; the chipped top brick, the fresh sunflower bottom board, cherry rust on both shoes and green algae on the right post.", "Gebrauchsspuren: vorn rechts abgerissene Dachpappe mit aufgerollter Lippe, darunter das sonnengelbe blanke Brett und zwei Nagellöcher, drei cremeweiße Flechtenringe; das Loch im Netz mit zwei eingerollten Drahtenden vor dem geleerten Zimmer, in dem drei Zapfen geblieben sind; die halb leere Schilfkassette mit einer losen Röhre; Bohrlöcher offen in Tusche oder mit kakaobraunem Lehm verschlossen, Trockenrisse in Block und Stamm; der angeschlagene oberste Ziegel, das frische sonnengelbe Bodenbrett, kirschroter Rost an beiden Schuhen und grüne Algen am rechten Pfosten."),
        text("Ridge strip, straw, cobweb, screws, water stains and the rear straps of the shoes; the bricks and drilled wood carry marks, not bored holes.", "Firststreifen, Stroh, Spinnwebe, Schrauben, Wasserflecken und die hinteren Laschen der Schuhe; Ziegel und Bohrholz tragen Marken, keine gebohrten Löcher."),
    )


def toy(k):
    k.pen = 0.075
    for tag, z in (("l", 0.405), ("r", -0.405)):
        block(k, "pad-" + tag, "footing-" + tag, "shade", STONE, (-0.15, 0.15), (0.0, 0.056), (z - 0.15, z + 0.15))
        post(k, tag, z, [(0.055, 0.0, 0.052, 0.052), (0.14, 0.0, 0.056, 0.056), (0.50, 0.0, 0.050, 0.050), (1.18, 0.0, 0.051, 0.051), (1.28, 0.0, 0.051, 0.051)])
        block(k, "shoe-" + tag, "post-" + tag, "sky", ZINC, (-0.072, 0.072), (0.050, 0.225), (z - 0.068, z + 0.068))
    dot(k, "rust-r", "post-r", "cherry", ZINC, 0.073, 0.130, -0.412, 0.040, 0.052)
    block(k, "back", "cabinet", "shade", GREY, (-0.100, -0.078), (0.515, 1.255), (-0.350, 0.350))
    block(k, "gloom", "cabinet", "ink", GREY, (-0.079, -0.064), (0.530, 1.225), (-0.338, 0.338))
    block(k, "bottom", "cabinet", "sunflower", FRESH, (-0.106, 0.110), (0.452, 0.524), (-0.368, 0.368))
    block(k, "top", "cabinet", "shade", GREY, (-0.085, 0.100), (1.208, 1.250), (-0.350, 0.350))
    block(k, "side-l", "cabinet", "shade", GREY, (-0.100, 0.100), (0.518, 1.250), (0.330, 0.364))
    block(k, "side-r", "cabinet", "shade", GREY, (-0.100, 0.100), (0.518, 1.250), (-0.364, -0.330))
    block(k, "divider", "cabinet", "shade", GREY, (-0.078, 0.092), (0.524, 1.215), (0.058, 0.092))
    block(k, "shelf-c", "cabinet", "shade", GREY, (-0.078, 0.092), (0.998, 1.032), (-0.336, 0.066))
    k.egg("gable-rear", "cabinet", "shade", GREY, "y", [(1.244, -0.088, 0.013, 0.345), (1.305, -0.088, 0.014, 0.350), (1.400, -0.088, 0.014, 0.222), (1.515, -0.088, 0.013, 0.036)], exponent=6)
    rank(k, "gable-rear", (-0.102, 1.244, -0.35), (-0.074, 1.515, 0.35))
    k.egg("gable-front", "cabinet", "shade", GREY, "y", [(1.244, 0.090, 0.013, 0.345), (1.305, 0.090, 0.014, 0.350), (1.400, 0.090, 0.014, 0.222), (1.515, 0.090, 0.013, 0.036)], exponent=6)
    rank(k, "gable-front", (0.076, 1.244, -0.35), (0.104, 1.515, 0.35))
    hose(k, "slot-1", "cabinet", "ink", GREY, [(0.103, 1.318, -0.080, 0.015), (0.103, 1.385, -0.080, 0.015)])
    hose(k, "slot-2", "cabinet", "ink", GREY, [(0.103, 1.318, 0.080, 0.015), (0.103, 1.385, 0.080, 0.015)])
    slope(k, "roof-board", "shade", GREY, [(-0.530, 1.236, -0.124, 0.174, 0.022), (-0.455, 1.262, -0.124, 0.174, 0.024), (-0.300, 1.352, -0.124, 0.174, 0.024), (-0.046, 1.503, -0.124, 0.174, 0.024), (0.0, 1.520, -0.124, 0.174, 0.024), (0.046, 1.503, -0.124, 0.174, 0.024), (0.300, 1.352, -0.124, 0.174, 0.024), (0.455, 1.262, -0.124, 0.174, 0.024), (0.530, 1.236, -0.124, 0.174, 0.022)])
    slope(k, "bare-board", "sunflower", GREY, [(-0.527, 1.264, 0.000, 0.179, 0.016), (-0.455, 1.290, 0.000, 0.179, 0.018), (-0.340, 1.357, 0.000, 0.179, 0.018), (-0.215, 1.430, 0.000, 0.179, 0.016)], e=0.004, f=0.004, p=0.12)
    slope(k, "felt", "grass", FELT, [(-0.240, 1.432, -0.130, 0.176, 0.026), (-0.180, 1.468, -0.130, 0.180, 0.028), (-0.046, 1.549, -0.130, 0.180, 0.030), (0.0, 1.569, -0.130, 0.180, 0.030), (0.046, 1.549, -0.130, 0.180, 0.030), (0.300, 1.397, -0.130, 0.180, 0.028), (0.455, 1.306, -0.130, 0.180, 0.028), (0.532, 1.279, -0.130, 0.180, 0.024)], e=0.2905, p=0.01)
    slope(k, "felt-torn", "grass", FELT, [(-0.532, 1.279, -0.130, 0.020, 0.024), (-0.430, 1.320, -0.130, 0.056, 0.028), (-0.320, 1.385, -0.130, 0.010, 0.028), (-0.232, 1.437, -0.130, 0.040, 0.026)], e=0.004, p=0.13)
    slope(k, "lichen", "cream", FELT, [(0.265, 1.446, -0.033, -0.007, 0.010), (0.271, 1.442, -0.049, 0.009, 0.010), (0.290, 1.431, -0.068, 0.028, 0.010), (0.320, 1.413, -0.076, 0.036, 0.010), (0.350, 1.395, -0.068, 0.028, 0.010), (0.369, 1.384, -0.049, 0.009, 0.010), (0.375, 1.380, -0.033, -0.007, 0.010)], exponent=2, p=0.25)
    for i, (y, h) in enumerate(((0.578, 0.055), (0.690, 0.055), (0.802, 0.055))):
        block(k, "brick-%d" % (i + 1), "fill-bricks", "cherry", CLAY, (-0.035, 0.085), (y - h, y + h), (0.094, 0.330))
        dot(k, "brick-%d-hole-1" % (i + 1), "fill-bricks", "ink", CLAY, 0.086, y, 0.158, 0.026, 0.022)
        dot(k, "brick-%d-hole-2" % (i + 1), "fill-bricks", "ink", CLAY, 0.086, y, 0.264, 0.026, 0.022)
    roll(k, "log-a", "fill-logs", "shade", HARD, -0.232, 0.636, [(-0.066, 0.096), (-0.040, 0.104), (0.060, 0.104), (0.078, 0.100)])
    roll(k, "log-a-face", "fill-logs", "cream", HARD, -0.232, 0.636, [(0.068, 0.080), (0.080, 0.082), (0.087, 0.078)])
    roll(k, "log-b", "fill-logs", "shade", HARD, -0.036, 0.630, [(-0.066, 0.090), (-0.040, 0.098), (0.056, 0.098), (0.074, 0.094)])
    roll(k, "log-b-face", "fill-logs", "cream", HARD, -0.036, 0.630, [(0.064, 0.074), (0.076, 0.076), (0.083, 0.072)])
    for id, z, y, r in (("log-a-hole-1", -0.262, 0.664, 0.018), ("log-a-hole-2", -0.206, 0.612, 0.020), ("log-b-hole-1", -0.056, 0.608, 0.018), ("log-b-hole-2", -0.008, 0.654, 0.016)):
        dot(k, id, "fill-logs", "ink", HARD, 0.089 if "a-hole" in id else 0.085, y, z, r)
    block(k, "block", "fill-block", "sunflower", HARD, (-0.070, 0.085), (0.752, 0.990), (-0.330, 0.054))
    for i, (z, y, r, sw) in enumerate(((-0.270, 0.930, 0.022, "ink"), (-0.150, 0.934, 0.026, "shade"), (-0.020, 0.926, 0.020, "ink"), (-0.212, 0.866, 0.018, "ink"), (-0.080, 0.864, 0.022, "ink"), (-0.276, 0.804, 0.024, "shade"), (-0.146, 0.800, 0.020, "ink"), (-0.014, 0.806, 0.018, "ink"))):
        dot(k, "block-hole-%d" % (i + 1), "fill-block", sw, HARD, 0.086, y, z, r)
    ball(k, "cone-1", "fill-cones", "shade", CONE, (0.030, 1.074, -0.236), (0.044, 0.042, 0.046))
    ball(k, "cone-2", "fill-cones", "shade", CONE, (0.030, 1.070, -0.070), (0.038, 0.038, 0.050))
    block(k, "case-bottom", "reed-box", "shade", GREY, (-0.080, 0.086), (0.872, 0.902), (0.094, 0.330))
    block(k, "case-top", "reed-box", "shade", GREY, (-0.080, 0.086), (1.180, 1.210), (0.094, 0.330))
    block(k, "case-l", "reed-box", "shade", GREY, (-0.080, 0.086), (0.890, 1.195), (0.304, 0.334))
    block(k, "case-r", "reed-box", "shade", GREY, (-0.080, 0.086), (0.890, 1.195), (0.090, 0.120))
    block(k, "case-back", "reed-box", "ink", GREY, (-0.080, -0.060), (0.890, 1.195), (0.110, 0.314))
    for i, (z, y, x1) in enumerate(((0.165, 0.944, 0.086), (0.259, 0.944, 0.080), (0.212, 1.024, 0.090))):
        roll(k, "stem-%d" % (i + 1), "reed-box", "cream", REED, z, y, [(-0.058, 0.042), (-0.036, 0.046), (x1 - 0.012, 0.046), (x1, 0.043)])
        dot(k, "stem-%d-bore" % (i + 1), "reed-box", "ink", REED, x1 + 0.001, y, z, 0.010)
    block(k, "guard-top", "guard", "shade", GREY, (0.108, 0.144), (1.190, 1.236), (-0.346, 0.346))
    block(k, "guard-bottom", "guard", "shade", GREY, (0.108, 0.144), (0.524, 0.570), (-0.346, 0.346))
    block(k, "guard-stile-l", "guard", "shade", GREY, (0.108, 0.144), (0.558, 1.202), (0.302, 0.350))
    block(k, "guard-stile-r", "guard", "shade", GREY, (0.108, 0.144), (0.558, 1.202), (-0.350, -0.302))
    hose(k, "mesh-up-1", "guard", "ink", ZINC, [(0.122, 0.566, -0.115, 0.005), (0.122, 1.000, -0.115, 0.005)])
    hose(k, "mesh-up-2", "guard", "ink", ZINC, [(0.122, 0.566, 0.110, 0.005), (0.122, 1.196, 0.110, 0.005)])
    hose(k, "mesh-cross-1", "guard", "ink", ZINC, [(0.122, 0.745, -0.306, 0.005), (0.122, 0.745, 0.306, 0.005)])
    hose(k, "mesh-cross-2", "guard", "ink", ZINC, [(0.122, 1.062, 0.020, 0.005), (0.122, 1.062, 0.306, 0.005)])
    hose(k, "mesh-curl", "guard", "ink", ZINC, [(0.122, 0.990, -0.115, 0.005), (0.128, 1.052, -0.122, 0.006), (0.137, 1.090, -0.158, 0.007), (0.140, 1.070, -0.192, 0.009)])
    return (
        text("The toy: a brown house on two legs in blue boots under a thick green hat with a torn corner; in its face two cream logs, a sunflower cheese block, three cherry bricks, a crate of three cream tubes and a black empty room.", "Das Spielzeug: ein braunes Haus auf zwei Beinen in blauen Stiefeln unter dickem grünem Hut mit abgerissener Ecke; im Gesicht zwei cremeweiße Stammscheiben, ein sonnengelber Käseblock, drei kirschrote Ziegel, eine Kiste mit drei cremeweißen Röhren und ein schwarzes leeres Zimmer."),
        text("Roof 105 mm thick, posts 104 mm with shoes of 144 mm, pads 56 mm high, boards 34 to 48 mm; three reed tubes of 92 mm; two holes per brick; drill holes 36 to 52 mm; bottom board 72 mm.", "Dach 105 mm dick, Pfosten 104 mm mit Schuhen von 144 mm, Fundamentplatten 56 mm hoch, Bretter 34 bis 48 mm; drei Schilfröhren von 92 mm; zwei Löcher je Ziegel; Bohrlöcher 36 bis 52 mm; Bodenbrett 72 mm."),
        text("The two roof planes are one arch of boards and one sheet of felt with its torn half; the drilled block stands on the logs and the cassette on the bricks without shelves. Traces of use: torn felt over the bare sunflower board, one lichen ring, the hole in the net with one curled wire before the emptied room, the half-empty cassette, two holes sealed with loam, cherry rust on the right shoe.", "Die zwei Dachflächen sind ein Bretterbogen und eine Bahn Dachpappe mit ihrer abgerissenen Hälfte; der Bohrblock steht ohne Fachboden auf den Stämmen, die Kassette auf den Ziegeln. Gebrauchsspuren: abgerissene Dachpappe über dem blanken sonnengelben Brett, ein Flechtenring, das Loch im Netz mit einem eingerollten Draht vor dem geleerten Zimmer, die halb leere Kassette, zwei mit Lehm verschlossene Löcher, kirschroter Rost am rechten Schuh."),
        text("Two shelves, hinges, hook, nail holes, rolled lip of the felt, drying checks, loose stem, straw, third cone, brick chip and algae.", "Zwei Fachböden, Scharniere, Haken, Nagellöcher, aufgerollte Lippe der Dachpappe, Trockenrisse, lose Röhre, Halm, dritter Zapfen, Ziegelbruch und Algen."),
    )


def pictogram(k):
    k.pen = 0.055
    for tag, z in (("l", 0.405), ("r", -0.405)):
        block(k, "pad-" + tag, "footing-" + tag, "shade", STONE, (-0.15, 0.15), (0.0, 0.075), (z - 0.15, z + 0.15))
        post(k, tag, z, [(0.080, 0.0, 0.054, 0.054), (0.30, 0.0, 0.056, 0.056), (0.90, 0.0, 0.054, 0.054), (1.26, 0.0, 0.056, 0.056)])
        block(k, "shoe-" + tag, "post-" + tag, "sky", ZINC, (-0.080, 0.080), (0.066, 0.255), (z - 0.076, z + 0.076))
    block(k, "back", "cabinet", "shade", GREY, (-0.100, -0.066), (0.520, 1.250), (-0.352, 0.352))
    block(k, "gloom", "cabinet", "ink", GREY, (-0.068, -0.048), (0.535, 1.215), (-0.336, 0.336))
    block(k, "bottom", "cabinet", "sunflower", FRESH, (-0.110, 0.112), (0.425, 0.522), (-0.370, 0.370))
    block(k, "top", "cabinet", "shade", GREY, (-0.085, 0.100), (1.196, 1.250), (-0.350, 0.350))
    block(k, "side-l", "cabinet", "shade", GREY, (-0.100, 0.100), (0.516, 1.250), (0.322, 0.366))
    block(k, "side-r", "cabinet", "shade", GREY, (-0.100, 0.100), (0.516, 1.250), (-0.366, -0.322))
    k.egg("gable", "cabinet", "shade", GREY, "y", [(1.240, 0.0, 0.102, 0.345), (1.298, 0.0, 0.104, 0.345), (1.390, 0.0, 0.104, 0.215), (1.495, 0.0, 0.100, 0.050)], exponent=6)
    rank(k, "gable", (-0.104, 1.240, -0.345), (0.104, 1.495, 0.345))
    ball(k, "slot", "cabinet", "ink", GREY, (0.104, 1.342, 0.0), (0.008, 0.050, 0.024))
    slope(k, "roof-board", "shade", GREY, [(-0.530, 1.182, -0.122, 0.172, 0.024), (-0.060, 1.462, -0.122, 0.172, 0.026), (0.0, 1.486, -0.122, 0.172, 0.026), (0.060, 1.462, -0.122, 0.172, 0.026), (0.530, 1.182, -0.122, 0.172, 0.024)])
    slope(k, "bare-board", "sunflower", GREY, [(-0.528, 1.230, -0.020, 0.179, 0.030), (-0.490, 1.253, -0.020, 0.179, 0.034), (-0.290, 1.372, -0.020, 0.179, 0.034), (-0.190, 1.432, -0.020, 0.179, 0.030)], e=0.004, f=0.004, p=0.14)
    slope(k, "felt", "grass", FELT, [(-0.204, 1.440, -0.130, 0.176, 0.040), (-0.060, 1.526, -0.130, 0.180, 0.045), (0.0, 1.554, -0.130, 0.180, 0.045), (0.060, 1.526, -0.130, 0.180, 0.045), (0.480, 1.275, -0.130, 0.180, 0.044), (0.532, 1.242, -0.130, 0.180, 0.040)], e=0.3265, p=0.01)
    slope(k, "felt-torn", "grass", FELT, [(-0.532, 1.242, -0.130, 0.010, 0.040), (-0.370, 1.340, -0.130, 0.036, 0.044), (-0.196, 1.444, -0.130, 0.000, 0.040)], e=0.004, p=0.13)
    block(k, "brick-stack", "fill-bricks", "cherry", CLAY, (-0.035, 0.085), (0.522, 0.862), (0.074, 0.326))
    for i, (z, y) in enumerate(((0.140, 0.640), (0.250, 0.640), (0.140, 0.760), (0.250, 0.760))):
        dot(k, "brick-hole-%d" % (i + 1), "fill-bricks", "ink", CLAY, 0.087, y, z, 0.028, 0.026)
    for tag, z in (("a", -0.226), ("b", -0.028)):
        roll(k, "log-" + tag, "fill-logs", "cream", HARD, z, 0.628, [(-0.050, 0.090), (0.0, 0.100), (0.060, 0.100), (0.085, 0.092)])
        dot(k, "log-%s-hole" % tag, "fill-logs", "ink", HARD, 0.087, 0.634, z - 0.008, 0.030)
    block(k, "block", "fill-block", "sunflower", HARD, (-0.050, 0.085), (0.730, 0.985), (-0.326, 0.070))
    for i, (z, y, r) in enumerate(((-0.250, 0.905, 0.028), (-0.120, 0.880, 0.032), (0.006, 0.912, 0.026), (-0.196, 0.808, 0.026), (-0.030, 0.806, 0.028))):
        dot(k, "block-hole-%d" % (i + 1), "fill-block", "ink", HARD, 0.087, y, z, r)
    ball(k, "cone", "fill-cones", "shade", CONE, (0.030, 1.040, -0.130), (0.054, 0.058, 0.080))
    block(k, "case-top", "reed-box", "shade", GREY, (-0.072, 0.086), (1.150, 1.198), (0.080, 0.324))
    block(k, "case-l", "reed-box", "shade", GREY, (-0.072, 0.086), (0.866, 1.170), (0.284, 0.328))
    block(k, "case-r", "reed-box", "shade", GREY, (-0.072, 0.086), (0.866, 1.170), (0.074, 0.118))
    block(k, "case-back", "reed-box", "ink", GREY, (-0.076, -0.046), (0.866, 1.180), (0.090, 0.312))
    for i, (z, y) in enumerate(((0.158, 0.914), (0.244, 0.914), (0.201, 0.988))):
        roll(k, "stem-%d" % (i + 1), "reed-box", "cream", REED, z, y, [(-0.046, 0.040), (-0.020, 0.044), (0.072, 0.044), (0.090, 0.040)])
    block(k, "guard-top", "guard", "shade", GREY, (0.108, 0.156), (1.176, 1.236), (-0.348, 0.348))
    block(k, "guard-bottom", "guard", "shade", GREY, (0.108, 0.156), (0.522, 0.582), (-0.348, 0.348))
    block(k, "guard-stile-l", "guard", "shade", GREY, (0.108, 0.156), (0.562, 1.196), (0.292, 0.352))
    block(k, "guard-stile-r", "guard", "shade", GREY, (0.108, 0.156), (0.562, 1.196), (-0.352, -0.292))
    hose(k, "mesh-up", "guard", "ink", ZINC, [(0.128, 0.576, 0.072, 0.007), (0.128, 1.180, 0.072, 0.007)])
    hose(k, "mesh-cross", "guard", "ink", ZINC, [(0.128, 0.728, -0.296, 0.007), (0.128, 0.728, 0.296, 0.007)])
    return (
        text("The pictogram: green hat with a sunflower tear, brown frame on two legs in blue boots, and five coloured rooms: two cream discs, a sunflower block with dots, a cherry block, a crate of three cream tubes and a black hole.", "Das Piktogramm: grüner Hut mit sonnengelbem Riss, brauner Rahmen auf zwei Beinen in blauen Stiefeln und fünf farbige Zimmer: zwei cremeweiße Scheiben, ein sonnengelber Block mit Punkten, ein kirschroter Block, eine Kiste mit drei cremeweißen Röhren und ein schwarzes Loch."),
        text("Roof 135 mm thick, bottom board 97 mm, shoes 160 mm wide and 190 mm high, pads 75 mm high, guard battens 60 mm, reed tubes 88 mm, holes 50 to 64 mm, the tubes without a bore.", "Dach 135 mm dick, Bodenbrett 97 mm, Schuhe 160 mm breit und 190 mm hoch, Platten 75 mm hoch, Latten des Vogelschutzes 60 mm, Schilfröhren 88 mm, Löcher 50 bis 64 mm, die Röhren ohne Bohrung."),
        text("The three bricks are one block with four holes, bark and end grain one cream disc, both gable boards one block with one slot, the net one upright and one cross wire. Traces of use: the torn felt over the bare sunflower board, the emptied room with one lump of cones, the half-empty cassette and the fresh bottom board.", "Die drei Ziegel sind ein Block mit vier Löchern, Rinde und Hirnholz eine cremeweiße Scheibe, beide Giebelbretter ein Block mit einem Schlitz, das Netz ein senkrechter und ein waagrechter Draht. Gebrauchsspuren: die abgerissene Dachpappe über dem blanken sonnengelben Brett, das geleerte Zimmer mit einem Zapfenklumpen, die halb leere Kassette und das frische Bodenbrett."),
        text("Divider, all shelves, cassette floor, rust, lichen, sealed holes and the curled wire.", "Mittelwand, alle Fachböden, Kassettenboden, Rost, Flechten, verschlossene Löcher und der eingerollte Draht."),
    )


def confetti(k):
    k.pen = 0.04
    for tag, z in (("l", 0.405), ("r", -0.405)):
        block(k, "pad-" + tag, "footing-" + tag, "shade", STONE, (-0.15, 0.15), (0.0, 0.120), (z - 0.15, z + 0.15))
        post(k, tag, z, [(0.140, 0.0, 0.062, 0.062), (0.60, 0.0, 0.062, 0.062), (1.22, 0.0, 0.062, 0.062)])
        block(k, "shoe-" + tag, "post-" + tag, "sky", ZINC, (-0.095, 0.095), (0.100, 0.310), (z - 0.092, z + 0.092))
    block(k, "back", "cabinet", "shade", GREY, (-0.104, -0.050), (0.500, 1.240), (-0.360, 0.360))
    block(k, "gloom", "cabinet", "ink", GREY, (-0.052, -0.026), (0.510, 1.225), (-0.330, 0.330))
    block(k, "side-l", "cabinet", "shade", GREY, (-0.100, 0.096), (0.500, 1.240), (0.300, 0.368))
    block(k, "side-r", "cabinet", "shade", GREY, (-0.100, 0.096), (0.500, 1.240), (-0.368, -0.300))
    block(k, "top", "cabinet", "shade", GREY, (-0.100, 0.096), (1.140, 1.245), (-0.366, 0.366))
    k.egg("gable", "cabinet", "shade", GREY, "y", [(1.200, 0.0, 0.100, 0.345), (1.265, 0.0, 0.102, 0.345), (1.360, 0.0, 0.102, 0.190), (1.450, 0.0, 0.098, 0.050)], exponent=6)
    rank(k, "gable", (-0.102, 1.200, -0.345), (0.102, 1.450, 0.345))
    block(k, "bottom", "cabinet", "sunflower", FRESH, (-0.112, 0.114), (0.385, 0.520), (-0.372, 0.372))
    slope(k, "roof-board", "shade", GREY, [(-0.528, 1.160, -0.120, 0.170, 0.030), (0.0, 1.462, -0.120, 0.170, 0.030), (0.528, 1.160, -0.120, 0.170, 0.030)])
    slope(k, "bare-board", "sunflower", GREY, [(-0.529, 1.216, -0.040, 0.179, 0.046), (-0.440, 1.267, -0.040, 0.179, 0.050), (-0.140, 1.441, -0.040, 0.179, 0.046)], e=0.004, f=0.004, p=0.16)
    slope(k, "felt", "grass", FELT, [(-0.150, 1.446, -0.130, 0.178, 0.060), (0.0, 1.534, -0.130, 0.180, 0.065), (0.532, 1.226, -0.130, 0.180, 0.056)], e=0.3805, p=0.01)
    slope(k, "felt-torn", "grass", FELT, [(-0.532, 1.226, -0.130, -0.004, 0.056), (-0.140, 1.452, -0.130, -0.004, 0.060)], e=0.004, p=0.16)
    block(k, "brick-stack", "fill-bricks", "cherry", CLAY, (-0.030, 0.090), (0.520, 0.850), (0.060, 0.330))
    block(k, "logs", "fill-logs", "cream", HARD, (-0.030, 0.090), (0.520, 0.740), (-0.330, 0.050))
    block(k, "block", "fill-block", "sunflower", HARD, (-0.030, 0.090), (0.750, 0.980), (-0.330, 0.050))
    block(k, "reed-block", "reed-box", "cream", REED, (-0.030, 0.092), (0.860, 1.130), (0.060, 0.330))
    ball(k, "cone", "fill-cones", "shade", CONE, (0.030, 1.050, -0.140), (0.060, 0.066, 0.100))
    return (
        text("The confetti: a fat green hat with a sunflower tear on two brown legs in blue boots, between them a black box with cherry, sunflower and cream lumps and one empty corner.", "Das Konfetti: ein dicker grüner Hut mit sonnengelbem Riss auf zwei braunen Beinen in blauen Stiefeln, dazwischen ein schwarzer Kasten mit kirschroten, sonnengelben und cremeweißen Klötzen und einer leeren Ecke."),
        text("Roof 190 mm thick, legs 124 mm, boots 190 mm, pads 120 mm high, bottom board 135 mm, cabinet sides 68 mm, top 105 mm; everything stays inside the outline of the real hotel.", "Dach 190 mm dick, Beine 124 mm, Stiefel 190 mm, Platten 120 mm hoch, Bodenbrett 135 mm, Kastenseiten 68 mm, Deckel 105 mm; alles bleibt im Umriss des echten Hotels."),
        text("Every filling is one lump on its own bone, the reed cassette one cream block, the logs one cream loaf, the cabinet one black-lined box with a bottom board. Traces of use: the torn felt over the bare board and the emptied corner with its lump of cones.", "Jede Füllung ist ein Klumpen am eigenen Knochen, die Schilfkassette ein cremeweißer Block, die Stämme ein cremeweißer Laib, der Kasten eine schwarz ausgekleidete Kiste mit Bodenbrett. Gebrauchsspuren: die abgerissene Dachpappe über dem blanken Brett und die geleerte Ecke mit ihrem Zapfenklumpen."),
        text("The bird guard with its net, which has no body at this scale in the realistic model either, divider and shelves of the cabinet, all holes, rust and lichen.", "Der Vogelschutz mit seinem Netz, der in diesem Maßstab auch im realistischen Modell keinen Körper hat, Mittelwand und Fachböden des Kastens, alle Löcher, Rost und Flechten."),
    )


def build(scale):
    """🏗️ Draws one scale with its own numbers and writes it."""
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    k.carried()
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-24")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
