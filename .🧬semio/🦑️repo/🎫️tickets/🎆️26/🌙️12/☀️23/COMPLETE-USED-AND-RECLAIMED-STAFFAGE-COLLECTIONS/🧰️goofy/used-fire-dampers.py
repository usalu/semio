"""🧯 Goofy used fire dampers: every number placed by hand (rest-pose metres: ahead, up, left).

Usage: python3 used-fire-dampers.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-fire-dampers.md
"""
import math
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🧱️components/used-fire-dampers"
ZINC, BOARD, DRIVE, MORTAR, BLOCK, WOOD, CABLE, BRASS, TAPE, PLATE = "galvanised-steel", "calcium-silicate", "actuator-housing", "mortar", "aerated-concrete", "softwood", "cable-sheath", "brass", "sealing-tape", "aluminium"
STACK = (("1", 0.080, 0.174), ("2", 0.620, 0.174), ("3", 0.350, 0.574))


def ring(k, id, bone, sw, mat, x, z0, z1, y0, y1, deep, r, corner, near, exponent=2):
    """⭕ One closed hose with round corners about an opening that faces ahead: centre line, half depth ahead, half thickness."""
    middle = (z0 + z1) / 2
    path = [(middle, y0, 270)]
    for cz, cy, turn in ((z1 - corner, y0 + corner, 270), (z1 - corner, y1 - corner, 0), (z0 + corner, y1 - corner, 90), (z0 + corner, y0 + corner, 180)):
        path += [(cz + corner * math.cos(math.radians(turn + t)), cy + corner * math.sin(math.radians(turn + t)), turn + t) for t in (0, 30, 60, 90)]
    path.append((middle, y0, 270))
    shape = {} if exponent == 2 else {"exponent": exponent}
    sections = [{"at": k.point(bone, (x, y, z)), "rx": deep, "ry": r, **shape, "rotation": k.rotation(bone, (1, 0, 0), (0, math.sin(math.radians(t)), math.cos(math.radians(t))))} for z, y, t in path]
    k._both(id, bone, sw, mat, "body", sections, (x, (y0 + y1) / 2, middle), near)


def character(k):
    k.pen = 0.10
    for tag, z, rz in (("a", -0.3275, 0.072), ("b", -0.1775, 0.048), ("c", 0.0, 0.072), ("d", 0.1775, 0.048), ("e", 0.3275, 0.072)):
        k.box("deck-" + tag, "pallet", "sunflower", WOOD, 0.600, 0.121, z, 0.600, 0.023, rz)
    for row, x in (("rear", 0.0775), ("mid", 0.600), ("front", 1.1225)):
        for tag, z, rz in (("right", -0.348, 0.050), ("centre", 0.0, 0.072), ("left", 0.348, 0.050)):
            if (row, tag) != ("mid", "right"):
                k.box("block-%s-%s" % (row, tag), "pallet", "shade", WOOD, x, 0.063, z, 0.073, 0.037, rz)
    k.egg("block-mid-right", "pallet", "shade", WOOD, "y", [(0.026, 0.572, 0.040, 0.044), (0.044, 0.578, 0.048, 0.048), (0.074, 0.598, 0.071, 0.050), (0.100, 0.600, 0.071, 0.049)], exponent=7, cz=-0.348)
    k.bead("fork-bite", "pallet", "cream", WOOD, (0.634, 0.057, -0.392), (0.020, 0.015, 0.008))
    for tag, z, rz in (("right", -0.348, 0.052), ("centre", 0.0, 0.074), ("left", 0.348, 0.052)):
        k.box("skid-" + tag, "pallet", "sunflower", WOOD, 0.600, 0.014, z, 0.600, 0.014, rz)
    for tag, z in (("right", -0.140), ("left", 0.140)):
        k.box("spacer-" + tag, "spacers", "sunflower", WOOD, 0.600, 0.524, z, 0.530, 0.020, 0.032)
    for tag, y, z, ry, rz in (("0-right", 0.125, 0.800, 0.124, 0.298), ("0-left", 0.125, 1.300, 0.124, 0.198), ("1-right", 0.375, 0.675, 0.123, 0.173), ("1-left", 0.375, 1.175, 0.123, 0.323),
                              ("2-right", 0.625, 0.625, 0.123, 0.123), ("2-left", 0.625, 1.375, 0.123, 0.123), ("3-right", 0.825, 0.625, 0.073, 0.123), ("3-left", 0.825, 1.375, 0.073, 0.123), ("lintel", 1.025, 1.000, 0.124, 0.498)):
        k.box("wall-block-" + tag, "wall", "cream", BLOCK, 1.020, y, z, 0.097, ry, rz)
    ring(k, "wall-infill", "wall", "shade", MORTAR, 1.020, 0.775, 1.225, 0.525, 0.875, 0.100, 0.025, 0.030, dict(f=0.02), exponent=6)
    for n, x, y in STACK:
        bone, blade, d = "damper-" + n, "blade-" + n, "d%s-" % n
        k.box(d + "bottom", bone, "sky", ZINC, x + 0.250, y + 0.015, 0.0, 0.236, 0.015, 0.199)
        k.box(d + "top", bone, "sky", ZINC, x + 0.250, y + 0.285, 0.0, 0.236, 0.015, 0.199)
        k.box(d + "right", bone, "sky", ZINC, x + 0.250, y + 0.150, -0.184, 0.236, 0.150, 0.015)
        k.box(d + "left", bone, "sky", ZINC, x + 0.250, y + 0.150, 0.184, 0.236, 0.150, 0.015)
        ring(k, d + "lip-rear", bone, "cream", ZINC, x + 0.018, -0.212, 0.212, y - 0.012, y + 0.312, 0.018, 0.018, 0.036, dict(e=0.32, p=0.17))
        ring(k, d + "lip-front", bone, "cream", ZINC, x + 0.482, -0.212, 0.212, y - 0.012, y + 0.312, 0.018, 0.018, 0.036, dict(e=0.32, p=0.17))
        k.own(d + "blade", blade, "cherry", BOARD, [(-0.127, 0, 0.021, 0.160), (-0.110, 0, 0.024, 0.165), (0.110, 0, 0.024, 0.165), (0.127, 0, 0.021, 0.160)], exponent=7)
        k.box(d + "stop", bone, "cream", ZINC, x + 0.208, y + 0.041, 0.0, 0.009, 0.011, 0.168)
        k.bead(d + "bearing", bone, "cream", ZINC, (x + 0.170, y + 0.150, -0.201), (0.020, 0.020, 0.010))
        k.box(d + "bracket", bone, "cream", ZINC, x + 0.402, y + 0.150, -0.205, 0.056, 0.134, 0.008)
        k.box(d + "drive", bone, "ink", DRIVE, x + 0.402, y + 0.150, -0.249, 0.043, 0.118, 0.037)
        k.wheel(d + "hub", bone, "cream", DRIVE, (x + 0.402, y + 0.085, -0.289), 0.025, 0.025, 0.006)
        k.box(d + "release", bone, "sunflower", DRIVE, x + 0.314, y + 0.228, -0.222, 0.029, 0.041, 0.022)
        k.bar(d + "probe", bone, "ink", ZINC, (x + 0.314, y + 0.228, -0.190), (x + 0.314, y + 0.228, -0.112), 0.008)
        k.bead(d + "link", bone, "sunflower", BRASS, (x + 0.314, y + 0.228, -0.096), (0.014, 0.025, 0.015))
        k.box(d + "plate", bone, "cream", PLATE, x + 0.306, y + 0.084, -0.201, 0.030, 0.021, 0.005)
    for n, points in (("1", [(0.482, 0.430, -0.249), (0.478, 0.460, -0.249), (0.456, 0.486, -0.249)]), ("2", [(1.022, 0.430, -0.249), (1.024, 0.462, -0.249), (1.040, 0.490, -0.249)]), ("3", [(0.752, 0.830, -0.249), (0.746, 0.858, -0.249), (0.720, 0.882, -0.249)])):
        k.bend("d%s-cable" % n, "damper-" + n, "ink", CABLE, [(*p, 0.009) for p in points])
        k.bead("d%s-cut" % n, "damper-" + n, "cherry", CABLE, points[-1], (0.015, 0.014, 0.015), near=dict(e=0.01, f=0.03, p=0.03))
    for n, tag, c, r in (("1", "top-a", (0.240, 0.475, -0.085), (0.100, 0.012, 0.088)), ("1", "top-b", (0.270, 0.475, 0.125), (0.072, 0.010, 0.056)), ("1", "right", (0.232, 0.232, -0.200), (0.094, 0.043, 0.011)), ("1", "left", (0.252, 0.292, 0.200), (0.092, 0.080, 0.011)),
                         ("2", "top", (0.796, 0.475, 0.015), (0.098, 0.014, 0.135)), ("2", "right", (0.790, 0.411, -0.200), (0.092, 0.047, 0.012)), ("2", "left", (0.780, 0.392, 0.200), (0.090, 0.060, 0.010)),
                         ("3", "top-a", (0.466, 0.875, -0.130), (0.050, 0.011, 0.060)), ("3", "top-b", (0.548, 0.875, 0.070), (0.082, 0.013, 0.112)), ("3", "right-a", (0.458, 0.650, -0.200), (0.050, 0.048, 0.010)), ("3", "right-b", (0.590, 0.812, -0.200), (0.042, 0.047, 0.010)), ("3", "left", (0.520, 0.664, 0.200), (0.090, 0.060, 0.012))):
        k.bead("d%s-mortar-%s" % (n, tag), "damper-" + n, "shade", MORTAR, c, r)
    k.own_rope("d1-soot", "blade-1", "ink", BOARD, (-0.060, -0.026, 0.020), (0.030, -0.026, 0.095), 0.007)
    k.own_rope("d2-soot-a", "blade-2", "ink", BOARD, (-0.035, -0.026, -0.080), (0.050, -0.026, -0.010), 0.007)
    k.own_rope("d2-soot-b", "blade-2", "ink", BOARD, (-0.065, -0.026, 0.005), (0.020, -0.026, 0.075), 0.007)
    k.own_rope("d3-soot-a", "blade-3", "ink", BOARD, (-0.070, -0.026, -0.060), (0.005, -0.026, 0.005), 0.007)
    k.own_rope("d3-soot-b", "blade-3", "ink", BOARD, (-0.020, -0.026, 0.035), (0.062, -0.026, 0.105), 0.007)
    for n, tag, c, half in (("2", "a", (1.117, 0.486, -0.105), 0.085), ("2", "b", (1.117, 0.486, 0.130), 0.060), ("2", "c", (1.117, 0.162, 0.010), 0.110), ("3", "a", (0.847, 0.886, -0.080), 0.115), ("3", "b", (0.847, 0.562, 0.060), 0.110)):
        k.bead("d%s-tape-%s" % (n, tag), "damper-" + n, "grass", TAPE, c, (0.007, 0.015, half), near=dict(p=0.05))
    return (
        text("The character: three sky-blue boxes gape with fat cream lips and stick a cherry-red fire blade between their teeth, two below and one on two sunflower battens across the joint, each with a black drive like an ear on its right side; a cream block wall with a cocoa mortar mouth waits beside the sunflower pallet.", "Die Figur: drei himmelblaue Kästen sperren dicke cremeweiße Lippen auf und zeigen ein kirschrotes Brandschutzblatt im Rachen, zwei unten und einer auf zwei sonnengelben Latten über der Fuge, jeder mit einem schwarzen Antrieb wie ein Ohr an der rechten Seite; neben der sonnengelben Palette wartet eine cremeweiße Blocksteinwand mit kakaobraunem Mörtelmaul."),
        text("Casing walls 30 mm thick instead of 1.25 mm, flanges as round hoses of 36 mm with round corners, probe 16 mm and its fusible link a drop of 28 mm, cable stub 18 mm with a copper-red cut end, drive hub 50 mm. The blade is cherry instead of white, because it is the fire part. Thin pen of 0.10 (0.25 mm contour).", "Gehäusewände 30 mm statt 1,25 mm dick, Flansche als runde Schläuche von 36 mm mit runden Ecken, Fühler 16 mm und sein Schmelzlot ein Tropfen von 28 mm, Kabelstummel 18 mm mit kupferrotem Schnittende, Antriebsnabe 50 mm. Das Klappenblatt ist kirschrot statt weiß, weil es das Feuerteil ist. Dünner Stift von 0,10 (0,25 mm Kontur)."),
        text("Each casing is four soap-bar walls and two lips, open from end to end. Traces of use: cocoa mortar cakes in the wall zone, different on every damper, grass-green rests of sealing tape on two front lips, ink soot strokes on the blades, cut cable stubs and the fork bite in the middle pallet block.", "Jedes Gehäuse besteht aus vier Seifenstück-Wänden und zwei Lippen, durchgehend offen. Gebrauchsspuren: kakaobraune Mörtelfladen in der Wandzone, an jeder Klappe andere, grasgrüne Dichtbandreste auf zwei vorderen Lippen, Rußstriche aus Tinte auf den Blättern, abgeschnittene Kabelstummel und der Gabelbiss im mittleren Palettenklotz."),
        text("Upper blade stop, left bearing, axle, cross boards of the pallet, slot row of the thermal break, dust.", "Oberer Blattanschlag, linkes Lager, Achse, Querbretter der Palette, Schlitzreihe der thermischen Trennung, Staub."),
    )


def toy(k):
    k.pen = 0.075
    for tag, z, rz in (("right", -0.290, 0.108), ("centre", 0.0, 0.126), ("left", 0.290, 0.108)):
        k.box("deck-" + tag, "pallet", "sunflower", WOOD, 0.600, 0.116, z, 0.600, 0.028, rz)
    for row, x in (("rear", 0.082), ("front", 1.118)):
        for tag, z in (("right", -0.330), ("centre", 0.0), ("left", 0.330)):
            k.box("block-%s-%s" % (row, tag), "pallet", "shade", WOOD, x, 0.045, z, 0.078, 0.045, 0.066)
    k.egg("block-mid-right", "pallet", "shade", WOOD, "y", [(0.000, 0.568, 0.040, 0.060), (0.022, 0.574, 0.048, 0.065), (0.058, 0.598, 0.076, 0.066), (0.090, 0.600, 0.076, 0.064)], exponent=7, cz=-0.330)
    k.box("block-mid-left", "pallet", "shade", WOOD, 0.600, 0.045, 0.330, 0.078, 0.045, 0.066)
    for tag, z in (("right", -0.140), ("left", 0.140)):
        k.box("spacer-" + tag, "spacers", "sunflower", WOOD, 0.600, 0.524, z, 0.530, 0.022, 0.040)
    for tag, y, z, ry, rz in (("0", 0.125, 1.000, 0.124, 0.498), ("1", 0.375, 1.000, 0.123, 0.496), ("right", 0.700, 0.625, 0.198, 0.123), ("left", 0.700, 1.375, 0.198, 0.123), ("lintel", 1.025, 1.000, 0.124, 0.498)):
        k.box("wall-block-" + tag, "wall", "cream", BLOCK, 1.020, y, z, 0.096, ry, rz)
    ring(k, "wall-infill", "wall", "shade", MORTAR, 1.020, 0.774, 1.226, 0.524, 0.876, 0.100, 0.027, 0.034, dict(f=0.02), exponent=6)
    for n, x, y in STACK:
        bone, blade, d = "damper-" + n, "blade-" + n, "d%s-" % n
        k.box(d + "bottom", bone, "sky", ZINC, x + 0.250, y + 0.018, 0.0, 0.230, 0.018, 0.199)
        k.box(d + "top", bone, "sky", ZINC, x + 0.250, y + 0.282, 0.0, 0.230, 0.018, 0.199)
        k.box(d + "right", bone, "sky", ZINC, x + 0.250, y + 0.150, -0.181, 0.230, 0.150, 0.018)
        k.box(d + "left", bone, "sky", ZINC, x + 0.250, y + 0.150, 0.181, 0.230, 0.150, 0.018)
        ring(k, d + "lip-rear", bone, "cream", ZINC, x + 0.023, -0.207, 0.207, y - 0.007, y + 0.307, 0.023, 0.023, 0.046, dict(e=0.32, p=0.17))
        ring(k, d + "lip-front", bone, "cream", ZINC, x + 0.477, -0.207, 0.207, y - 0.007, y + 0.307, 0.023, 0.023, 0.046, dict(e=0.32, p=0.17))
        k.own(d + "blade", blade, "cherry", BOARD, [(-0.125, 0, 0.026, 0.156), (-0.105, 0, 0.030, 0.162), (0.105, 0, 0.030, 0.162), (0.125, 0, 0.026, 0.156)], exponent=7)
        k.box(d + "drive", bone, "ink", DRIVE, x + 0.396, y + 0.150, -0.242, 0.048, 0.128, 0.045)
        k.wheel(d + "hub", bone, "cream", DRIVE, (x + 0.396, y + 0.085, -0.289), 0.031, 0.031, 0.007)
        k.box(d + "release", bone, "sunflower", DRIVE, x + 0.306, y + 0.226, -0.222, 0.033, 0.045, 0.024)
        k.bar(d + "probe", bone, "ink", ZINC, (x + 0.306, y + 0.226, -0.185), (x + 0.306, y + 0.226, -0.095), 0.011)
    for n, points in (("1", [(0.476, 0.435, -0.246), (0.470, 0.464, -0.246), (0.446, 0.490, -0.246)]), ("2", [(1.016, 0.435, -0.246), (1.018, 0.464, -0.246), (1.036, 0.492, -0.246)]), ("3", [(0.746, 0.835, -0.246), (0.740, 0.862, -0.246), (0.712, 0.888, -0.246)])):
        k.bend("d%s-cable" % n, "damper-" + n, "ink", CABLE, [(*p, 0.011) for p in points])
    for n, tag, c, r in (("1", "top", (0.250, 0.475, -0.050), (0.110, 0.014, 0.115)), ("1", "right", (0.236, 0.244, -0.200), (0.104, 0.052, 0.012)), ("2", "top", (0.796, 0.475, 0.015), (0.108, 0.015, 0.140)), ("2", "right", (0.784, 0.404, -0.200), (0.096, 0.052, 0.013)),
                         ("3", "top", (0.540, 0.875, 0.055), (0.095, 0.014, 0.125)), ("3", "right", (0.470, 0.660, -0.200), (0.064, 0.058, 0.012))):
        k.bead("d%s-mortar-%s" % (n, tag), "damper-" + n, "shade", MORTAR, c, r)
    k.own_rope("d2-soot", "blade-2", "ink", BOARD, (-0.055, -0.033, -0.020), (0.045, -0.033, 0.065), 0.010)
    k.own_rope("d3-soot", "blade-3", "ink", BOARD, (-0.060, -0.033, -0.030), (0.040, -0.033, 0.060), 0.010)
    for n, tag, c, half in (("2", "a", (1.117, 0.163, 0.010), 0.120), ("3", "a", (0.847, 0.881, -0.070), 0.120)):
        k.bead("d%s-tape-%s" % (n, tag), "damper-" + n, "grass", TAPE, c, (0.008, 0.020, half), near=dict(p=0.05))
    return (
        text("The toy: three open blue boxes with cream lips and a red blade in the throat, stacked two and one on a yellow pallet, a black drive with a cream knob on each right side, and a cream block wall with a brown-rimmed hole beside them.", "Das Spielzeug: drei offene blaue Kästen mit cremeweißen Lippen und rotem Blatt im Rachen, zwei und eins auf einer gelben Palette gestapelt, an jeder rechten Seite ein schwarzer Antrieb mit cremeweißem Knopf, daneben eine cremeweiße Blockwand mit braun gerahmtem Loch."),
        text("Walls 36 mm, lips 46 mm, blade 60 mm, probe 22 mm, cable stub 22 mm, hub 62 mm, infill 54 mm. Pen of 0.075 (0.19 mm contour) set by hand so that the lips stay cream and the mouths stay red.", "Wände 36 mm, Lippen 46 mm, Blatt 60 mm, Fühler 22 mm, Kabelstummel 22 mm, Nabe 62 mm, Mörtelring 54 mm. Von Hand gesetzter Stift von 0,075 (0,19 mm Kontur), damit die Lippen cremeweiß und die Mäuler rot bleiben."),
        text("Drive and bracket are one box, three deck boards on eight blocks stand for the pallet, five blocks for the wall. Traces of use: one mortar cake on top and one at the right of each damper, one strip of tape on two lips, two soot strokes, the cable stubs and the bitten pallet block.", "Antrieb und Konsole sind ein Kasten, drei Deckbretter auf acht Klötzen stehen für die Palette, fünf Blöcke für die Wand. Gebrauchsspuren: je ein Mörtelfladen oben und rechts an jeder Klappe, ein Bandrest auf zwei Lippen, zwei Rußstriche, die Kabelstummel und der angebissene Palettenklotz."),
        text("Skids and hidden centre block of the pallet, blade stops, bearings, fusible links, type plates, cut ends, mortar on the left side.", "Kufen und verdeckter Mittelklotz der Palette, Blattanschläge, Lager, Schmelzlote, Typenschilder, Schnittenden, Mörtel an der linken Seite."),
    )


def pictogram(k):
    k.pen = 0.05
    k.box("deck", "pallet", "sunflower", WOOD, 0.600, 0.110, 0.0, 0.600, 0.034, 0.400)
    for row, x in (("rear", 0.094), ("mid", 0.600), ("front", 1.106)):
        for tag, z in (("right", -0.300), ("left", 0.300)):
            k.box("block-%s-%s" % (row, tag), "pallet", "shade", WOOD, x, 0.042, z, 0.090, 0.042, 0.090)
    for tag, z in (("right", -0.130), ("left", 0.130)):
        k.box("spacer-" + tag, "spacers", "sunflower", WOOD, 0.600, 0.524, z, 0.530, 0.026, 0.055)
    for tag, y, z, ry, rz in (("sill", 0.250, 1.000, 0.249, 0.498), ("right", 0.700, 0.625, 0.197, 0.123), ("left", 0.700, 1.375, 0.197, 0.123), ("lintel", 1.025, 1.000, 0.124, 0.498)):
        k.box("wall-block-" + tag, "wall", "cream", BLOCK, 1.020, y, z, 0.095, ry, rz)
    ring(k, "wall-infill", "wall", "shade", MORTAR, 1.020, 0.770, 1.230, 0.520, 0.880, 0.100, 0.032, 0.040, dict(f=0.02), exponent=6)
    for n, x, y in STACK:
        bone, blade, d = "damper-" + n, "blade-" + n, "d%s-" % n
        k.box(d + "bottom", bone, "sky", ZINC, x + 0.250, y + 0.017, 0.0, 0.225, 0.017, 0.198)
        k.box(d + "top", bone, "sky", ZINC, x + 0.250, y + 0.283, 0.0, 0.225, 0.017, 0.198)
        k.box(d + "right", bone, "sky", ZINC, x + 0.250, y + 0.150, -0.181, 0.225, 0.150, 0.017)
        k.box(d + "left", bone, "sky", ZINC, x + 0.250, y + 0.150, 0.181, 0.225, 0.150, 0.017)
        ring(k, d + "lip-rear", bone, "cream", ZINC, x + 0.030, -0.200, 0.200, y, y + 0.300, 0.030, 0.030, 0.056, dict(e=0.32, p=0.17))
        ring(k, d + "lip-front", bone, "cream", ZINC, x + 0.470, -0.200, 0.200, y, y + 0.300, 0.030, 0.030, 0.056, dict(e=0.32, p=0.17))
        k.own(d + "blade", blade, "cherry", BOARD, [(-0.126, 0, 0.032, 0.158), (-0.100, 0, 0.036, 0.163), (0.100, 0, 0.036, 0.163), (0.126, 0, 0.032, 0.158)], exponent=7)
        k.box(d + "drive", bone, "ink", DRIVE, x + 0.380, y + 0.150, -0.242, 0.058, 0.128, 0.046)
        k.wheel(d + "hub", bone, "cream", DRIVE, (x + 0.380, y + 0.090, -0.290), 0.038, 0.038, 0.008)
    for n, tag, c, r in (("1", "right", (0.230, 0.250, -0.200), (0.098, 0.064, 0.014)), ("2", "top", (0.800, 0.475, 0.010), (0.110, 0.018, 0.140)), ("3", "top", (0.540, 0.876, 0.040), (0.110, 0.018, 0.135)), ("3", "right", (0.500, 0.700, -0.200), (0.070, 0.074, 0.014))):
        k.bead("d%s-mortar-%s" % (n, tag), "damper-" + n, "shade", MORTAR, c, r)
    return (
        text("The pictogram: three open blue boxes with fat cream lips and a red blade, two below and one above on a yellow pallet, a black drive with one cream knob each, and a cream wall with a brown-rimmed hole.", "Das Piktogramm: drei offene blaue Kästen mit dicken cremeweißen Lippen und rotem Blatt, zwei unten und einer oben auf einer gelben Palette, je ein schwarzer Antrieb mit einem cremeweißen Knopf, dazu eine cremeweiße Wand mit braun gerahmtem Loch."),
        text("Lips 60 mm, blade 72 mm, drive 116 mm wide with a hub of 76 mm, battens 52 x 110 mm, mortar ring 64 mm. Pen of 0.05 (0.125 mm contour) so that every mouth keeps 1 mm of red.", "Lippen 60 mm, Blatt 72 mm, Antrieb 116 mm breit mit einer Nabe von 76 mm, Latten 52 x 110 mm, Mörtelring 64 mm. Stift von 0,05 (0,125 mm Kontur), damit jedes Maul 1 mm Rot behält."),
        text("The pallet is one slab on six blocks, the wall a sill, two jambs and a lintel. Trace of use: four swollen mortar cakes in the wall zone.", "Die Palette ist eine Platte auf sechs Klötzen, die Wand eine Brüstung, zwei Leibungen und ein Sturz. Gebrauchsspur: vier geschwollene Mörtelfladen in der Wandzone."),
        text("Release boxes with their probes, cable stubs, tape, soot, the bitten pallet block and every smaller part.", "Auslöser mit ihren Fühlern, Kabelstummel, Dichtband, Ruß, der angebissene Palettenklotz und alle kleineren Teile."),
    )


def confetti(k):
    k.pen = 0.04
    k.box("deck", "pallet", "sunflower", WOOD, 0.600, 0.072, 0.0, 0.600, 0.072, 0.400)
    k.box("spacer", "spacers", "sunflower", WOOD, 0.600, 0.524, 0.0, 0.530, 0.034, 0.105)
    for tag, y, z, ry, rz in (("sill", 0.250, 1.000, 0.249, 0.498), ("right", 0.700, 0.625, 0.196, 0.123), ("left", 0.700, 1.375, 0.196, 0.123), ("lintel", 1.025, 1.000, 0.124, 0.498)):
        k.box("wall-block-" + tag, "wall", "cream", BLOCK, 1.020, y, z, 0.093, ry, rz)
    ring(k, "wall-infill", "wall", "shade", MORTAR, 1.020, 0.756, 1.244, 0.506, 0.894, 0.100, 0.046, 0.050, dict(f=0.02), exponent=6)
    for n, x, y in STACK:
        bone, blade, d = "damper-" + n, "blade-" + n, "d%s-" % n
        ring(k, d + "casing", bone, "sky", ZINC, x + 0.250, -0.200, 0.200, y, y + 0.300, 0.245, 0.030, 0.045, dict(e=0.20, f=-0.26, p=0.17), exponent=6)
        k.own(d + "blade", blade, "cherry", BOARD, [(-0.130, 0, 0.046, 0.164), (-0.100, 0, 0.052, 0.172), (0.100, 0, 0.052, 0.172), (0.130, 0, 0.046, 0.164)], exponent=7)
        k.box(d + "drive", bone, "ink", DRIVE, x + 0.350, y + 0.150, -0.262, 0.050, 0.090, 0.035)
    k.bead("d3-mortar-top", "damper-3", "shade", MORTAR, (0.560, 0.914, 0.030), (0.090, 0.016, 0.095))
    return (
        text("The confetti: a pyramid of three fat blue tubes with a red tongue in each mouth on a yellow slab, a black spot on each right cheek, beside a cream wall with a brown-rimmed hole.", "Das Konfetti: eine Pyramide aus drei dicken blauen Röhren mit einer roten Zunge in jedem Maul auf einer gelben Platte, je ein schwarzer Fleck auf der rechten Wange, daneben eine cremeweiße Wand mit braun gerahmtem Loch."),
        text("Casing wall 60 mm instead of 1.25 mm, as wide and high as the flanges, blade 104 mm thick and 260 mm long, drive 100 mm wide and 180 mm high, mortar ring 92 mm. Pen of 0.04 (0.1 mm contour), the thinnest that prints.", "Gehäusewand 60 mm statt 1,25 mm, so breit und hoch wie die Flansche, Blatt 104 mm dick und 260 mm lang, Antrieb 100 mm breit und 180 mm hoch, Mörtelring 92 mm. Stift von 0,04 (0,1 mm Kontur), dem dünnsten, der druckt."),
        text("The pallet is one slab, the two battens one plank. Each casing is one hollow tube with round corners, open from end to end, so that a single contour runs round the blue; its blade stays a part of its own. Trace of use: one mortar cake on the upper damper.", "Die Palette ist eine Platte, die beiden Latten sind eine Bohle. Jedes Gehäuse ist eine einzige hohle Röhre mit runden Ecken, durchgehend offen, damit nur eine Kontur um das Blau läuft; sein Blatt bleibt ein eigenes Teil. Gebrauchsspur: ein Mörtelfladen auf der oberen Klappe."),
        text("The cream lips of the flanges (a band of 80 mm drowned between two contours), pallet blocks, drive hubs, the other mortar cakes and every smaller part.", "Die cremeweißen Lippen der Flansche (ein Band von 80 mm ertrank zwischen zwei Konturen), Palettenklötze, Antriebsnaben, die übrigen Mörtelfladen und alle kleineren Teile."),
    )


def build(scale):
    k = Board(SLUG, scale)
    essence, proportions, simplified, omitted = {50: character, 100: toy, 200: pictogram, 500: confetti}[scale](k)
    k.carried()
    for solid in k.solids:
        if solid["bone"] in ("damper-3", "blade-3"):
            k.near[solid["id"]] = {**k.near[solid["id"]], "e": k.near[solid["id"]].get("e", 0.0) - 1.0}
    k.finish()
    decisions = dict(essence=essence, proportions=proportions, simplified=simplified, omitted=omitted)
    k.write(decisions, decisions, essence, created="2026-12-24")
    print(scale, len(k.solids), "solids")


for scale in sys.argv[1:] or (50, 100, 200, 500):
    build(int(scale))
