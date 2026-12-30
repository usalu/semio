"""🌹 Goofy used pergola: every number placed by hand (rest-pose metres: ahead along the beams, up, left; row b with the rose on post b3 is on the right, −left).

Usage: python3 used-pergola.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-pergola.md
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🧱️components/used-pergola"
GREY, FRESH, ROT, STEEL, LEAF, PETAL, CANE = "larch-weathered", "larch-new", "larch-rot", "galv-steel", "rose-leaf", "rose-petal", "rose-cane"
POSTS = (("a1", -1.7, 1.15), ("a2", 0.0, 1.15), ("a3", 1.7, 1.15), ("b1", -1.7, -1.15), ("b2", 0.0, -1.15), ("b3", 1.7, -1.15))
BRACES = (("1", -1.64, -1.16), ("2l", -0.06, -0.54), ("2r", 0.06, 0.54), ("3", 1.64, 1.16))


def rank(k, id, lo, hi, lift=0.0, top=0.0):
    """🥇 Paints a part by its nearest face in every view: low and high corner (ahead, up, left); `top` paints it later in the plan only."""
    k.centre[id] = tuple((a + b) / 2 for a, b in zip(lo, hi))
    k.near[id] = {"e": (hi[2] - lo[2]) / 2 + lift, "f": (hi[0] - lo[0]) / 2 + lift, "p": (hi[1] - lo[1]) / 2 + lift + top}


def post(k, tag, x, z, half, belly, foot=0.14, shoe=None):
    """🥖 One post: a square stick with a slight belly on a blue shoe of pin and cuff, rows of the shoe (up, half width)."""
    k.egg("post-" + tag, "post-" + tag, "shade", GREY, "y", [(foot, x, half * 0.9, half * 0.9), (foot + 0.04, x, half, half), (1.2, x, belly, belly), (2.26, x, half, half), (2.30, x, half * 0.92, half * 0.92)], exponent=5, cz=z)
    rank(k, "post-" + tag, (x - belly, foot, z - belly), (x + belly, 2.30, z + belly))
    if shoe:
        k.egg("shoe-" + tag, "post-" + tag, "sky", STEEL, "y", [(up, x, r, r) for up, r in shoe], exponent=6, cz=z)
        wide = max(r for _, r in shoe)
        rank(k, "shoe-" + tag, (x - wide, 0.0, z - wide), (x + wide, shoe[-1][0], z + wide))


def rotten(k, x, z, rows):
    """🦴 The rotted foot of post b1: a black necked stump, rows of (up, half width)."""
    k.egg("rot-b1", "post-b1", "ink", ROT, "y", [(up, x, r, r) for up, r in rows], exponent=4, cz=z)
    wide = max(r for _, r in rows)
    rank(k, "rot-b1", (x - wide, rows[0][0], z - wide), (x + wide, rows[-1][0], z + wide))


def beam(k, tag, z, hy, hz):
    """🥒 One beam running ahead whose ends turn up like a smile: half height, half thickness."""
    k.egg("beam-" + tag, "beam-" + tag, "shade", GREY, "x", [(-2.0, 2.38 + hy * 0.4, hy * 0.5, hz * 0.85), (-1.94, 2.38 + hy * 0.16, hy * 0.82, hz * 0.97), (-1.84, 2.38, hy, hz), (1.84, 2.38, hy, hz), (1.94, 2.38 + hy * 0.16, hy * 0.82, hz * 0.97), (2.0, 2.38 + hy * 0.4, hy * 0.5, hz * 0.85)], exponent=7, cz=z)
    rank(k, "beam-" + tag, (-2.0, 2.38 - hy, z - hz), (2.0, 2.38 + hy, z + hz))


def braces(k, r0, r1):
    """🦵 The eight knee braces: fat hoses from post to beam."""
    for row, z in (("a", 1.15), ("b", -1.15)):
        for tag, x0, x1 in BRACES:
            stick(k, "brace-" + row + tag, "brace-" + row + tag, "shade", GREY, (x0, 1.80, z), (x1, 2.28, z), r0, r1)


def rafter(k, id, bone, sw, mat, x, bow, hx, hy, up=2.50):
    """🥢 One rafter lying across the beams with cigar ends, bowed its own way: `bow` is the drift ahead at the right end, the middle and the left end."""
    k.egg(id, bone, sw, mat, "z", [(-1.5, x + bow[0], hx * 0.65, hy * 0.5), (-1.43, x + bow[0], hx, hy * 0.88), (-1.30, x + bow[0] * 0.8, hx, hy), (0.0, x + bow[1], hx, hy), (1.30, x + bow[2] * 0.8, hx, hy), (1.43, x + bow[2], hx, hy * 0.88), (1.5, x + bow[2], hx * 0.65, hy * 0.5)], exponent=7, cz=up)
    drift = max(abs(b) for b in bow)
    rank(k, id, (x - hx - drift, up - hy, -1.5), (x + hx + drift, up + hy, 1.5))


def lump(k, id, bone, sw, mat, c, r, lift=0.0, top=0.0):
    """🫧 A ball or a flat mark: centre and radii (ahead, up, left)."""
    k.bead(id, bone, sw, mat, c, r)
    rank(k, id, tuple(c[i] - r[i] for i in range(3)), tuple(c[i] + r[i] for i in range(3)), lift, top)


def bloom(k, id, bone, c, r):
    """🌸 One rose bloom: a cherry ball."""
    lump(k, id, bone, "cherry", PETAL, c, (r, r, r), top=0.1)


def stick(k, id, bone, sw, mat, p, q, r0, r1=None, lift=0.0):
    """🥖 A hose between two points."""
    k.bar(id, bone, sw, mat, p, q, r0, r1)
    r = max(r0, r1 or r0)
    rank(k, id, tuple(min(p[i], q[i]) - r for i in range(3)), tuple(max(p[i], q[i]) + r for i in range(3)), lift)


def snake(k, id, bone, sw, mat, points, lift=0.0):
    """🐍 A bent hose in an upright plane, points of (ahead, up, left, radius)."""
    k.bend(id, bone, sw, mat, points)
    r = max(p[3] for p in points)
    rank(k, id, tuple(min(p[i] for p in points) - r for i in range(3)), tuple(max(p[i] for p in points) + r for i in range(3)), lift)


def character(k):
    k.pen = 0.16
    shoe = [(0.0, 0.040), (0.015, 0.050), (0.10, 0.050), (0.125, 0.098), (0.30, 0.098), (0.32, 0.090)]
    for tag, x, z in POSTS:
        post(k, tag, x, z, 0.080, 0.088, foot=0.58 if tag == "b1" else 0.14, shoe=shoe)
    rotten(k, -1.7, -1.15, [(0.14, 0.060), (0.20, 0.072), (0.30, 0.046), (0.40, 0.040), (0.50, 0.060), (0.58, 0.078), (0.62, 0.080)])
    beam(k, "a", 1.15, 0.100, 0.066)
    beam(k, "b", -1.15, 0.100, 0.066)
    braces(k, 0.056, 0.046)
    for i, (x, bow) in enumerate(((-1.88, (0.010, -0.006, 0.008)), (-1.41, (-0.008, 0.008, -0.010)), (-0.94, (0.006, 0.010, -0.004)), (-0.47, (-0.010, -0.004, 0.008)), (0.0, (0.0, 0.0, 0.0)), (0.47, (0.008, -0.008, -0.006)), (0.94, (-0.006, 0.006, 0.010)), (1.41, (0.010, 0.004, -0.008)), (1.88, (-0.008, -0.010, 0.006)))):
        if i == 4:
            rafter(k, "rafter-new", "rafter-new", "sunflower", FRESH, x, bow, 0.045, 0.070)
        else:
            rafter(k, "rafter-%d" % (i + 1), "rafters", "shade", GREY, x, bow, 0.045, 0.070)
    lump(k, "rose-stool", "rose-cane", "grass", CANE, (1.80, 0.05, -1.29), (0.08, 0.05, 0.07))
    snake(k, "cane-1", "rose-cane", "grass", CANE, [(1.80, 0.06, -1.285, 0.046), (1.74, 0.22, -1.285, 0.045), (1.66, 0.42, -1.285, 0.044), (1.63, 0.62, -1.285, 0.043), (1.68, 0.82, -1.285, 0.042), (1.76, 1.00, -1.285, 0.041), (1.79, 1.20, -1.285, 0.040), (1.74, 1.40, -1.285, 0.039), (1.66, 1.58, -1.285, 0.038), (1.63, 1.78, -1.285, 0.036), (1.68, 1.98, -1.285, 0.034), (1.75, 2.16, -1.285, 0.032), (1.78, 2.36, -1.285, 0.031), (1.77, 2.58, -1.285, 0.030)])
    for i, (c, r) in enumerate((((1.50, 0.66, -1.33), (0.19, 0.17, 0.14)), ((1.93, 1.22, -1.34), (0.20, 0.18, 0.15)), ((1.50, 1.80, -1.33), (0.19, 0.17, 0.14)))):
        lump(k, "spray-%d" % (i + 1), "rose-cane", "grass", LEAF, c, r, lift=0.02)
    bloom(k, "bloom-1", "rose-cane", (1.41, 0.78, -1.45), 0.065)
    bloom(k, "bloom-2", "rose-cane", (2.03, 1.33, -1.47), 0.070)
    bloom(k, "bloom-3", "rose-cane", (1.60, 1.90, -1.46), 0.065)
    snake(k, "cane-2", "rose-cane", "grass", CANE, [(1.80, 2.40, -1.26, 0.026), (1.98, 2.52, -1.26, 0.026), (2.08, 2.40, -1.26, 0.024), (2.09, 2.10, -1.26, 0.022)])
    lump(k, "spray-garland", "rose-cane", "grass", LEAF, (2.06, 1.98, -1.26), (0.09, 0.12, 0.09))
    bloom(k, "bloom-garland", "rose-cane", (2.07, 1.84, -1.30), 0.055)
    stick(k, "leader", "rose-crown", "grass", CANE, (1.76, 2.60, -1.17), (0.52, 2.60, -0.84), 0.030)
    stick(k, "branch-br9", "rose-crown", "grass", CANE, (1.88, 2.60, -1.10), (1.88, 2.60, 0.15), 0.026)
    stick(k, "branch-br8", "rose-crown", "grass", CANE, (1.41, 2.60, -1.05), (1.41, 2.60, 0.10), 0.026)
    stick(k, "branch-br7", "rose-crown", "grass", CANE, (0.94, 2.60, -0.95), (0.94, 2.60, -0.15), 0.026)
    for i, (c, r) in enumerate((((1.80, 2.65, -1.30), (0.30, 0.24, 0.30)), ((1.40, 2.66, -0.95), (0.27, 0.23, 0.28)), ((1.92, 2.65, -0.55), (0.22, 0.22, 0.28)), ((0.92, 2.65, -0.70), (0.25, 0.22, 0.27)), ((1.45, 2.64, -0.20), (0.22, 0.21, 0.26)), ((1.90, 2.64, 0.05), (0.20, 0.20, 0.22)), ((0.52, 2.63, -0.90), (0.18, 0.19, 0.20)))):
        lump(k, "spray-crown-%d" % (i + 1), "rose-crown", "grass", LEAF, c, r)
    for i, (c, r) in enumerate((((1.95, 2.82, -1.42), 0.070), ((1.62, 2.84, -1.20), 0.065), ((1.30, 2.83, -0.80), 0.070), ((2.02, 2.80, -0.50), 0.065), ((0.85, 2.81, -0.58), 0.070), ((1.50, 2.80, -0.10), 0.060), ((0.50, 2.79, -1.00), 0.060), ((1.70, 2.70, -1.585), 0.060), ((2.085, 2.72, -0.45), 0.060))):
        bloom(k, "bloom-crown-%d" % (i + 1), "rose-crown", c, r)
    for i, (p, q, c) in enumerate((((1.17, 2.56, -0.93), (1.18, 2.16, -0.92), (1.18, 2.07, -0.92)), ((1.93, 2.56, 0.25), (1.95, 2.22, 0.27), (1.95, 2.13, 0.27)), ((1.90, 2.56, -1.50), (1.91, 2.20, -1.54), (1.91, 2.11, -1.54)))):
        stick(k, "hang-%d" % (i + 1), "rose-crown", "grass", CANE, p, q, 0.024, 0.018)
        lump(k, "spray-hang-%d" % (i + 1), "rose-crown", "grass", LEAF, c, (0.09, 0.10, 0.09))
    bloom(k, "bloom-hang", "rose-crown", (1.20, 1.96, -0.96), 0.050)
    lump(k, "rust-b2", "post-b2", "cherry", STEEL, (0.02, 0.21, -1.251), (0.030, 0.070, 0.004))
    lump(k, "rust-b1", "post-b1", "cherry", STEEL, (-1.68, 0.22, -1.251), (0.028, 0.060, 0.004))
    lump(k, "rust-a3", "post-a3", "cherry", STEEL, (1.801, 0.21, 1.16), (0.004, 0.070, 0.030))
    snake(k, "check-b2", "post-b2", "ink", GREY, [(0.010, 1.60, -1.242, 0.011), (-0.012, 1.30, -1.242, 0.013), (0.008, 1.00, -1.242, 0.011)])
    snake(k, "check-beam", "beam-b", "ink", GREY, [(-1.20, 2.400, -1.219, 0.011), (-0.90, 2.385, -1.219, 0.013), (-0.60, 2.395, -1.219, 0.011)])
    stick(k, "check-a3", "post-a3", "ink", GREY, (1.790, 1.50, 1.14), (1.790, 1.00, 1.16), 0.012)
    return (
        text("The character: a grid of nine bowed cigar rafters over two smiling beams on six bellied posts in blue shoes, eight fat knee braces, and a green rose snaking up the corner post into a heap of fat leaf balls with cherry blooms round the rafters.", "Die Figur: ein Rost aus neun verzogenen Zigarrensparren über zwei lächelnden Pfetten auf sechs bauchigen Pfosten in blauen Schuhen, acht dicke Kopfbänder und eine grüne Rose, die sich am Eckpfosten hinaufschlängelt in einen Haufen dicker Laubbälle mit kirschroten Blüten um die Sparren."),
        text("Posts 160 mm with a 176-mm belly instead of 120 mm, beams 132 by 200 mm instead of 80 by 160 mm with ends turned up by 40 mm, braces 112 mm round instead of 80 mm square, rafters 90 by 140 mm instead of 60 by 120 mm; the steel pin is 100 mm thick instead of 48 mm under a cuff of 196 mm; the rose cane is a hose of 92 to 60 mm instead of 24 mm, its foliage seven balls of 0.4 to 0.6 m that swallow the rafters and three balls of 0.4 m on the post, the blooms 120 to 140 mm instead of 90 mm.", "Pfosten 160 mm mit 176-mm-Bauch statt 120 mm, Pfetten 132 auf 200 mm statt 80 auf 160 mm mit um 40 mm hochgezogenen Enden, Kopfbänder 112 mm rund statt 80 mm kantig, Sparren 90 auf 140 mm statt 60 auf 120 mm; der Stahlstift ist 100 mm dick statt 48 mm unter einer 196-mm-Manschette; der Rosentrieb ist ein Schlauch von 92 bis 60 mm statt 24 mm, sein Laub sieben Bälle von 0,4 bis 0,6 m, die die Sparren verschlucken und drei Bälle von 0,4 m am Pfosten, die Blüten 120 bis 140 mm statt 90 mm."),
        text("Pin, plate, straps and bolts are one shoe per post; the winding cane is one snake on the outer face of the post, the sprays are round cushions, each hanging shoot a hose with a ball. Traces of use: the one fresh sunflower rafter among the grey ones, the black necked foot of post b1, the rose with thirteen blooms, cherry rust runs on three shoes, three ink drying checks in post and beam, every old rafter bowed its own way.", "Stift, Platte, Laschen und Bolzen sind ein Schuh je Pfosten; der gewundene Trieb ist eine Schlange auf der Außenseite des Pfostens, die Laubbüschel sind runde Kissen, jeder Hängetrieb ein Schlauch mit Ball. Gebrauchsspuren: der eine frische sonnengelbe Sparren zwischen den grauen, der schwarze eingeschnürte Fuß von Pfosten b1, die Rose mit dreizehn Blüten, kirschrote Rostläufer an drei Schuhen, drei Trockenrisse in Tusche in Pfosten und Pfette, jeder alte Sparren auf seine Art verzogen."),
        text("Bolts, single leaflets, twigs, the young arching shoot, thorns, tie wires, the notches of the rafters.", "Bolzen, einzelne Fiederblätter, Zweige, der junge Bogentrieb, Stacheln, Bindedrähte, die Kerven der Sparren."),
    )


def toy(k):
    k.pen = 0.12
    shoe = [(0.0, 0.048), (0.02, 0.058), (0.10, 0.058), (0.13, 0.102), (0.32, 0.102), (0.34, 0.092)]
    for tag, x, z in POSTS:
        post(k, tag, x, z, 0.084, 0.092, foot=0.60 if tag == "b1" else 0.15, shoe=shoe)
    rotten(k, -1.7, -1.15, [(0.15, 0.064), (0.22, 0.076), (0.33, 0.050), (0.44, 0.046), (0.54, 0.066), (0.60, 0.082), (0.64, 0.084)])
    beam(k, "a", 1.15, 0.104, 0.070)
    beam(k, "b", -1.15, 0.104, 0.070)
    braces(k, 0.060, 0.052)
    for i, (x, bow) in enumerate(((-1.88, (0.010, -0.006, 0.008)), (-1.25, (-0.008, 0.010, -0.010)), (-0.63, (0.008, -0.006, 0.006)), (0.0, (0.0, 0.0, 0.0)), (0.63, (-0.008, 0.008, 0.010)), (1.25, (0.010, 0.004, -0.008)), (1.88, (-0.008, -0.010, 0.006)))):
        if i == 3:
            rafter(k, "rafter-new", "rafter-new", "sunflower", FRESH, x, bow, 0.055, 0.075)
        else:
            rafter(k, "rafter-%d" % (i + 1), "rafters", "shade", GREY, x, bow, 0.055, 0.075)
    lump(k, "rose-stool", "rose-cane", "grass", CANE, (1.80, 0.06, -1.29), (0.08, 0.06, 0.07))
    snake(k, "cane-1", "rose-cane", "grass", CANE, [(1.80, 0.07, -1.295, 0.054), (1.72, 0.30, -1.295, 0.053), (1.64, 0.56, -1.295, 0.052), (1.68, 0.84, -1.295, 0.050), (1.77, 1.08, -1.295, 0.048), (1.76, 1.36, -1.295, 0.046), (1.67, 1.60, -1.295, 0.044), (1.64, 1.86, -1.295, 0.042), (1.72, 2.12, -1.295, 0.040), (1.78, 2.34, -1.295, 0.038), (1.77, 2.58, -1.295, 0.036)])
    for i, (c, r) in enumerate((((1.48, 0.72, -1.35), (0.21, 0.19, 0.15)), ((1.93, 1.30, -1.36), (0.21, 0.19, 0.16)), ((1.49, 1.86, -1.35), (0.20, 0.18, 0.15)))):
        lump(k, "spray-%d" % (i + 1), "rose-cane", "grass", LEAF, c, r, lift=0.02)
    bloom(k, "bloom-1", "rose-cane", (1.40, 0.84, -1.47), 0.078)
    bloom(k, "bloom-2", "rose-cane", (2.03, 1.40, -1.48), 0.080)
    snake(k, "cane-2", "rose-cane", "grass", CANE, [(1.80, 2.40, -1.28, 0.034), (1.99, 2.52, -1.28, 0.034), (2.08, 2.38, -1.28, 0.032), (2.08, 2.12, -1.28, 0.030)])
    lump(k, "spray-garland", "rose-cane", "grass", LEAF, (2.05, 1.98, -1.28), (0.10, 0.14, 0.10))
    stick(k, "leader", "rose-crown", "grass", CANE, (1.76, 2.615, -1.17), (0.55, 2.615, -0.84), 0.040)
    stick(k, "branch-br9", "rose-crown", "grass", CANE, (1.88, 2.61, -1.10), (1.88, 2.61, 0.15), 0.036)
    stick(k, "branch-br8", "rose-crown", "grass", CANE, (1.25, 2.61, -1.00), (1.25, 2.61, 0.05), 0.036)
    for i, (c, r) in enumerate((((1.78, 2.65, -1.28), (0.32, 0.24, 0.32)), ((1.32, 2.66, -0.88), (0.30, 0.23, 0.30)), ((1.90, 2.65, -0.45), (0.24, 0.22, 0.32)), ((0.80, 2.65, -0.72), (0.26, 0.22, 0.28)), ((1.50, 2.65, -0.05), (0.26, 0.22, 0.28)))):
        lump(k, "spray-crown-%d" % (i + 1), "rose-crown", "grass", LEAF, c, r)
    for i, (c, r) in enumerate((((1.92, 2.81, -1.40), 0.085), ((1.36, 2.82, -0.80), 0.085), ((0.78, 2.81, -0.60), 0.080), ((1.70, 2.70, -1.57), 0.080), ((2.06, 2.72, -0.40), 0.080))):
        bloom(k, "bloom-crown-%d" % (i + 1), "rose-crown", c, r)
    for i, (p, q, c) in enumerate((((1.57, 2.56, -0.55), (1.58, 2.18, -0.54), (1.58, 2.08, -0.54)), ((1.90, 2.56, -1.50), (1.91, 2.22, -1.53), (1.91, 2.12, -1.53)))):
        stick(k, "hang-%d" % (i + 1), "rose-crown", "grass", CANE, p, q, 0.032, 0.026)
        lump(k, "spray-hang-%d" % (i + 1), "rose-crown", "grass", LEAF, c, (0.11, 0.12, 0.11))
    lump(k, "rust-b2", "post-b2", "cherry", STEEL, (0.02, 0.23, -1.256), (0.040, 0.075, 0.005))
    return (
        text("The toy: seven fat cigar rafters over two smiling beams on six posts in blue shoes with eight knee braces, the green rose snake on the corner post and five leaf cushions with cherry blooms on top.", "Das Spielzeug: sieben dicke Zigarrensparren über zwei lächelnden Pfetten auf sechs Pfosten in blauen Schuhen mit acht Kopfbändern, die grüne Rosenschlange am Eckpfosten und oben fünf Laubkissen mit kirschroten Blüten."),
        text("Seven rafters of 110 by 150 mm stand for nine; posts 168 mm, beams 140 by 208 mm, braces 120 mm, shoes 204 mm on a 116-mm pin; cane 108 to 72 mm (1.2 times the 1:50 cane), blooms 150 to 170 mm, so that every colour survives the 0.3 mm contour.", "Sieben Sparren von 110 auf 150 mm stehen für neun; Pfosten 168 mm, Pfetten 140 auf 208 mm, Kopfbänder 120 mm, Schuhe 204 mm auf 116-mm-Stift; Trieb 108 bis 72 mm (1,2-mal der Trieb von 1:50), Blüten 150 bis 170 mm, damit jede Farbe die 0,3-mm-Kontur übersteht."),
        text("The cane winds as at 1:50, three leaf balls on the post and five cushions on the rafters, two hanging shoots, two branches. Traces of use: the fresh sunflower rafter, the black necked foot of post b1, the rose with seven blooms, one rust run.", "Der Trieb windet sich wie bei 1:50, drei Laubbälle am Pfosten und fünf Kissen auf den Sparren, zwei Hängetriebe, zwei Äste. Gebrauchsspuren: der frische sonnengelbe Sparren, der schwarze eingeschnürte Fuß von Pfosten b1, die Rose mit sieben Blüten, ein Rostläufer."),
        text("Two rafters, stool bloom, third branch and hanging shoot, six blooms, two rust runs, drying checks.", "Zwei Sparren, eine Blüte am Pfosten, dritter Ast und Hängetrieb, sechs Blüten, zwei Rostläufer, Trockenrisse."),
    )


def pictogram(k):
    k.pen = 0.085
    shoe = [(0.0, 0.060), (0.02, 0.070), (0.11, 0.070), (0.14, 0.116), (0.36, 0.116), (0.38, 0.104)]
    for tag, x, z in POSTS:
        post(k, tag, x, z, 0.090, 0.096, foot=0.64 if tag == "b1" else 0.16, shoe=shoe)
    rotten(k, -1.7, -1.15, [(0.16, 0.070), (0.24, 0.084), (0.36, 0.056), (0.48, 0.052), (0.58, 0.074), (0.64, 0.088), (0.68, 0.090)])
    beam(k, "a", 1.15, 0.105, 0.072)
    beam(k, "b", -1.15, 0.105, 0.072)
    braces(k, 0.062, 0.056)
    for i, x in enumerate((-1.87, -1.25, -0.63, 0.0, 0.63, 1.25, 1.87)):
        if i == 3:
            rafter(k, "rafter-new", "rafter-new", "sunflower", FRESH, x, (0.0, 0.0, 0.0), 0.065, 0.080)
        else:
            rafter(k, "rafter-%d" % (i + 1), "rafters", "shade", GREY, x, (0.0, 0.0, 0.0), 0.065, 0.080)
    snake(k, "cane-1", "rose-cane", "grass", CANE, [(1.80, 0.06, -1.31, 0.062), (1.70, 0.36, -1.31, 0.060), (1.63, 0.70, -1.31, 0.058), (1.70, 1.04, -1.31, 0.056), (1.78, 1.36, -1.31, 0.055), (1.72, 1.70, -1.31, 0.053), (1.65, 2.02, -1.31, 0.051), (1.72, 2.32, -1.31, 0.049), (1.77, 2.58, -1.31, 0.048)])
    lump(k, "spray-1", "rose-cane", "grass", LEAF, (1.46, 0.80, -1.37), (0.23, 0.21, 0.16), lift=0.02)
    lump(k, "spray-2", "rose-cane", "grass", LEAF, (1.92, 1.50, -1.38), (0.23, 0.21, 0.17), lift=0.02)
    bloom(k, "bloom-1", "rose-cane", (2.02, 1.62, -1.50), 0.100)
    stick(k, "leader", "rose-crown", "grass", CANE, (1.76, 2.63, -1.17), (0.60, 2.63, -0.84), 0.050)
    for i, (c, r) in enumerate((((1.76, 2.64, -1.26), (0.36, 0.26, 0.36)), ((1.22, 2.64, -0.72), (0.34, 0.26, 0.36)), ((1.84, 2.63, -0.25), (0.30, 0.25, 0.40)))):
        lump(k, "spray-crown-%d" % (i + 1), "rose-crown", "grass", LEAF, c, r)
    for i, (c, r) in enumerate((((1.70, 2.70, -1.545), 0.105), ((1.20, 2.79, -0.66), 0.105), ((2.04, 2.72, -0.20), 0.105))):
        bloom(k, "bloom-crown-%d" % (i + 1), "rose-crown", c, r)
    k.egg("hang-1", "rose-crown", "grass", LEAF, "y", [(2.00, 1.91, 0.05, 0.05), (2.08, 1.91, 0.12, 0.12), (2.20, 1.91, 0.11, 0.11), (2.40, 1.90, 0.05, 0.05), (2.56, 1.90, 0.04, 0.04)], cz=-1.52)
    rank(k, "hang-1", (1.79, 2.00, -1.64), (2.03, 2.56, -1.40))
    return (
        text("The pictogram: seven fat rafters over two beams on six posts in blue shoes with eight knee braces, a green rose snake on the corner post and three leaf cushions with cherry blooms.", "Das Piktogramm: sieben dicke Sparren über zwei Pfetten auf sechs Pfosten in blauen Schuhen mit acht Kopfbändern, eine grüne Rosenschlange am Eckpfosten und drei Laubkissen mit kirschroten Blüten."),
        text("Rafters 130 by 160 mm (1.45 times the 1:50 rafter), posts 180 mm, beams 144 by 210 mm, braces 124 mm, shoes 232 mm on a 140-mm pin, cane 120 to 96 mm (1.5 times), blooms 200 to 210 mm (1.5 times), so that every colour survives the 0.2 mm contour.", "Sparren 130 auf 160 mm (1,45-mal der Sparren von 1:50), Pfosten 180 mm, Pfetten 144 auf 210 mm, Kopfbänder 124 mm, Schuhe 232 mm auf 140-mm-Stift, Trieb 120 bis 96 mm (1,5-mal), Blüten 200 bis 210 mm (1,5-mal), damit jede Farbe die 0,2-mm-Kontur übersteht."),
        text("Rafters are straight, the cane winds twice, two leaf balls on the post and three cushions on the rafters, branches merged into the cushions, one hanging shoot as a drop. Traces of use: the fresh sunflower rafter, the black necked foot of post b1 and the rose with four blooms.", "Die Sparren sind gerade, der Trieb windet sich zweimal, zwei Laubbälle am Pfosten und drei Kissen auf den Sparren, die Äste mit den Kissen verschmolzen, ein Hängetrieb als Tropfen. Gebrauchsspuren: der frische sonnengelbe Sparren, der schwarze eingeschnürte Fuß von Pfosten b1 und die Rose mit vier Blüten."),
        text("Stool, garland at the beam end, branches, second hanging shoot, rust run, drying check.", "Wurzelstock, Girlande am Pfettenende, Äste, zweiter Hängetrieb, Rostläufer, Trockenriss."),
    )


def confetti(k):
    k.pen = 0.05
    for tag, x, z in POSTS:
        post(k, tag, x, z, 0.100, 0.104, foot=0.46 if tag == "b1" else 0.0)
    rotten(k, -1.7, -1.15, [(0.0, 0.090), (0.06, 0.104), (0.24, 0.070), (0.40, 0.096), (0.50, 0.100)])
    beam(k, "a", 1.15, 0.115, 0.085)
    beam(k, "b", -1.15, 0.115, 0.085)
    braces(k, 0.070, 0.066)
    for i, x in enumerate((-1.84, -0.92, 0.0, 0.92, 1.84)):
        if i == 2:
            rafter(k, "rafter-new", "rafter-new", "sunflower", FRESH, x, (0.0, 0.0, 0.0), 0.085, 0.090, up=2.51)
        else:
            rafter(k, "rafter-%d" % (i + 1), "rafters", "shade", GREY, x, (0.0, 0.0, 0.0), 0.085, 0.090, up=2.51)
    snake(k, "cane-1", "rose-cane", "grass", CANE, [(1.82, 0.07, -1.33, 0.075), (1.62, 0.95, -1.33, 0.072), (1.80, 1.85, -1.33, 0.070), (1.74, 2.58, -1.33, 0.066)])
    lump(k, "spray-1", "rose-cane", "grass", LEAF, (1.86, 1.30, -1.38), (0.26, 0.24, 0.18), lift=0.02)
    lump(k, "spray-crown-1", "rose-crown", "grass", LEAF, (1.70, 2.62, -1.20), (0.44, 0.28, 0.44))
    lump(k, "spray-crown-2", "rose-crown", "grass", LEAF, (1.50, 2.62, -0.35), (0.50, 0.28, 0.44))
    bloom(k, "bloom-crown-1", "rose-crown", (1.66, 2.70, -1.52), 0.125)
    bloom(k, "bloom-crown-2", "rose-crown", (1.98, 2.76, -0.30), 0.125)
    return (
        text("The confetti: five fat rafters, one of them yellow, over two beams on six cocoa posts with eight braces, a green hose up the corner post and two green cushions with two cherry balls.", "Das Konfetti: fünf dicke Sparren, einer davon gelb, über zwei Pfetten auf sechs kakaobraunen Pfosten mit acht Kopfbändern, ein grüner Schlauch am Eckpfosten und zwei grüne Kissen mit zwei kirschroten Bällen."),
        text("Five rafters of 170 by 180 mm stand for nine (1.9 times the 1:50 rafter), posts 200 mm, beams 170 by 230 mm, braces 140 mm, cane 150 mm (1.9 times), leaf cushions 0.9 to 1.0 m, blooms 250 mm (1.8 times); drawn with a 0.05 pen (0.125 mm contour) so that rafters and braces keep their colour in every view.", "Fünf Sparren von 170 auf 180 mm stehen für neun (1,9-mal der Sparren von 1:50), Pfosten 200 mm, Pfetten 170 auf 230 mm, Kopfbänder 140 mm, Trieb 150 mm (1,9-mal), Laubkissen 0,9 bis 1,0 m, Blüten 250 mm (1,8-mal); mit einem 0,05er Stift gezeichnet (0,125 mm Kontur), damit Sparren und Kopfbänder in jeder Ansicht ihre Farbe behalten."),
        text("Shoes merged into the posts, which stand on the ground; leader, branches and hanging shoots merged into two cushions on the swaying bone. Traces of use: the fresh sunflower rafter, the black necked foot of post b1 and the rose with two blooms.", "Die Schuhe sind mit den Pfosten verschmolzen, die auf dem Boden stehen; Leittrieb, Äste und Hängetriebe sind zu zwei Kissen am schwingenden Knochen verschmolzen. Gebrauchsspuren: der frische sonnengelbe Sparren, der schwarze eingeschnürte Fuß von Pfosten b1 und die Rose mit zwei Blüten."),
        text("Shoes, four rafters, hanging shoot, second leaf ball on the post, two blooms.", "Schuhe, vier Sparren, Hängetrieb, zweiter Laubball am Pfosten, zwei Blüten."),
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
