"""❄️ Goofy used ceiling cassette fan coil: every number placed by hand (rest-pose metres: ahead, up, left).

Usage: python3 used-ceiling-cassette-fan-coil.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-ceiling-cassette-fan-coil.md
"""
import math
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🧱️components/used-ceiling-cassette-fan-coil"
WOOD, FOAM, ZINC, PAN, BLACK, SLEEVE, COPPER, PVC, BOX, ABS, LABEL, FINS = "softwood", "pe-foam", "galvanised-steel", "eps", "abs-black", "elastomer-foam", "copper", "pvc", "painted-steel", "abs-yellowed", "aluminium-label", "aluminium-fin"
UP = (0, 1, 0)
QUARTERS = (("front-left", 1, 1), ("front-right", 1, -1), ("rear-left", -1, 1), ("rear-right", -1, -1))
RODS = (("front-left", -1, 1), ("front-right", -1, -1), ("rear-left", 1, 1), ("rear-right", 1, -1))


def around(k, id, bone, sw, mat, path, y, up, exponent, near, cx=0.0):
    """⭕ One closed lying ring: `path` holds (ahead, left, direction in degrees, half width) of its centre line."""
    sections = []
    for x, z, turn, half in path:
        out = (math.cos(math.radians(turn)), 0, math.sin(math.radians(turn)))
        sections.append({"at": k.point(bone, (cx + x, y, z)), "rx": round(half, 5), "ry": up, **({"exponent": exponent} if exponent != 2 else {}), "rotation": k.rotation(bone, out, UP)})
    k._both(id, bone, sw, mat, "body", sections, (cx, y, 0.0), near)


def hoop(k, id, bone, sw, mat, reach, corner, half, y, up, near, cx=0.0):
    """🔲 A square ring of a flat soap-bar strip with round corners: reach and corner radius of its centre line."""
    path, flat = [(reach, 0.0, 0, half)], reach - corner
    for sx, sz, start in ((1, 1, 0), (-1, 1, 90), (-1, -1, 180), (1, -1, 270)):
        path += [(sx * flat + corner * math.cos(math.radians(start + t)), sz * flat + corner * math.sin(math.radians(start + t)), start + t, half) for t in (0, 22.5, 45, 67.5, 90)]
    around(k, id, bone, sw, mat, path + [(reach, 0.0, 360, half)], y, up, 7, near, cx)


def doughnut(k, id, bone, sw, mat, radius, half, y, up, near):
    """🍩 A round ring of a fat hose."""
    around(k, id, bone, sw, mat, [(radius * math.cos(math.radians(t)), radius * math.sin(math.radians(t)), t, half) for t in range(0, 361, 15)], y, up, 2, near)


def plate(k, id, bone, sw, mat, mouth, side, tip, y, up, near):
    """🍳 A square plate about a round mouth: mouth radius, reach at the middle of a side, reach at the blunted corner."""
    path = []
    for t in range(0, 361, 15):
        a = math.radians(t)
        outer = min(side / max(abs(math.cos(a)), abs(math.sin(a))), tip)
        path.append(((outer + mouth) / 2 * math.cos(a), (outer + mouth) / 2 * math.sin(a), t, (outer - mouth) / 2))
    around(k, id, bone, sw, mat, path, y, up, 7, near)


def paddles(k, turns, y, inner, outer, r0, r1):
    for j, turn in enumerate(turns, 1):
        a, b = math.radians(turn), math.radians(turn + 24)
        k.bar("fan-blade-%d" % j, "fan", "cherry", BLACK, (inner * math.cos(a), y, inner * math.sin(a)), (outer * math.cos(b), y, outer * math.sin(b)), r0, r1)


def louvres(k, deep, thick, long):
    for side in ("front", "left", "rear", "right"):
        k.own("louvre-" + side, "louvre-" + side, "cream", ABS, [(-deep, 0.0, thick * 0.5, long * 0.96), (-deep * 0.75, 0.0, thick, long), (deep * 0.75, 0.0, thick, long), (deep, 0.0, thick * 0.5, long * 0.96)], exponent=7)


def character(k):
    k.pen = 0.10
    for tag, z, rz in (("right", -0.345, 0.055), ("centre", 0.0, 0.074), ("left", 0.345, 0.055)):
        k.box("skid-" + tag, "pallet", "shade", WOOD, 0.0, 0.014, z, 0.600, 0.014, rz)
        for row, x in (("rear", -0.5275), ("mid", 0.0), ("front", 0.5275)):
            k.box("block-%s-%s" % (row, tag), "pallet", "cream", WOOD, x, 0.064, z, 0.0725, 0.038, rz)
    for tag, z, rz, sw in (("a", -0.328, 0.072, "sunflower"), ("b", -0.164, 0.048, "shade"), ("c", 0.0, 0.072, "shade"), ("d", 0.164, 0.048, "shade"), ("e", 0.328, 0.072, "shade")):
        k.box("deck-" + tag, "pallet", sw, WOOD, 0.0, 0.123, z, 0.600, 0.022, rz)
    k.box("foam-sheet", "pallet", "cream", FOAM, 0.0, 0.160, 0.0, 0.440, 0.016, 0.400)
    k.box("foam-strip-rear", "strips", "cream", FOAM, 0.950, 0.0275, 0.0, 0.027, 0.0275, 0.468)
    k.box("foam-strip-front", "strips", "cream", FOAM, 1.500, 0.0275, 0.0, 0.027, 0.0275, 0.468)
    k.box("casing-top-plate", "unit", "sky", ZINC, 0.0, 0.189, 0.0, 0.415, 0.014, 0.415)
    hoop(k, "casing-wall", "unit", "sky", ZINC, 0.403, 0.085, 0.017, 0.302, 0.108, dict(e=0.40, f=0.40, p=-0.100))
    hoop(k, "coil", "unit", "shade", FINS, 0.362, 0.060, 0.030, 0.300, 0.085, dict(p=-0.080))
    hoop(k, "pan-rim", "unit", "cream", PAN, 0.410, 0.085, 0.018, 0.431, 0.031, dict(e=0.41, f=0.41, p=-0.221))
    plate(k, "drain-pan", "unit", "cream", PAN, 0.220, 0.335, 0.440, 0.431, 0.029, dict(p=-0.201))
    for tag, sx, sz in QUARTERS:
        k.box("pan-corner-" + tag, "unit", "cream", PAN, 0.335 * sx, 0.431, 0.335 * sz, 0.055, 0.030, 0.055)
        k.near["pan-corner-" + tag] = dict(p=-0.196)
        k.box("lug-" + tag, "unit", "ink", ZINC, 0.330 * sx, 0.2215, 0.445 * sz, 0.042, 0.017, 0.030)
    doughnut(k, "bellmouth", "unit", "ink", BLACK, 0.212, 0.026, 0.436, 0.030, dict(p=-0.196))
    k.bead("fan-backplate", "fan", "ink", BLACK, (0.0, 0.318, 0.0), (0.200, 0.014, 0.200))
    paddles(k, (0, 51.4, 102.8, 154.3, 205.7, 257.1, 308.6), 0.352, 0.055, 0.160, 0.017, 0.027)
    k.bead("fan-hub", "fan", "sunflower", ZINC, (0.0, 0.366, 0.0), (0.062, 0.030, 0.062))
    for tag, y in (("supply", 0.262), ("return", 0.336)):
        k.bar("sleeve-" + tag, "unit", "ink", SLEEVE, (0.425, y, -0.220), (0.442, y, -0.220), 0.027)
        k.egg("stub-" + tag, "unit", "cherry", COPPER, "x", [(0.440, y, 0.018, 0.018), (0.462, y, 0.018, 0.018), (0.474, y, 0.015, 0.022), (0.488, y, 0.011, 0.035), (0.496, y, 0.009, 0.037)], cz=-0.220)
    k.bar("drain-stub", "unit", "shade", PVC, (0.425, 0.235, 0.220), (0.455, 0.235, 0.220), 0.022)
    k.box("control-box", "unit", "cream", BOX, -0.070, 0.290, -0.4455, 0.130, 0.072, 0.0265)
    k.box("type-plate", "unit", "sky", LABEL, -0.105, 0.300, -0.4735, 0.055, 0.030, 0.003)
    k.bead("scuff", "unit", "cream", ZINC, (0.235, 0.345, -0.421), (0.082, 0.019, 0.004))
    k.bead("lime", "unit", "grass", PAN, (-0.288, 0.460, 0.030), (0.027, 0.005, 0.115))
    for tag, lift, side in RODS:
        inward = 0.010 * side if tag.startswith("front") else 0.0
        k.own_rope("rod-" + tag, "rod-" + tag, "ink", ZINC, (0.012, 0.004 * lift, inward), (0.388, 0.004 * lift, inward), 0.0125)
        k.own_bead("nut-" + tag, "rod-" + tag, "sky", ZINC, (0.036, 0.004 * lift, inward), (0.014, 0.022, 0.024))
    hoop(k, "panel-frame", "panel", "sunflower", ABS, 0.4375, 0.060, 0.0375, 0.0775, 0.0225, dict(e=0.42, f=0.42, p=-0.030), 1.225)
    hoop(k, "slot-floor", "panel", "shade", ABS, 0.375, 0.050, 0.030, 0.063, 0.008, dict(p=-0.010), 1.225)
    hoop(k, "panel-inner", "panel", "sunflower", ABS, 0.3225, 0.045, 0.0275, 0.0775, 0.0225, dict(p=-0.020), 1.225)
    for tag, sx, sz in QUARTERS:
        k.box("panel-corner-" + tag, "panel", "sunflower", ABS, 1.225 + 0.350 * sx, 0.0775, 0.350 * sz, 0.068, 0.0215, 0.068)
    k.box("grille-plate", "grille", "shade", ABS, 1.225, 0.072, 0.0, 0.288, 0.013, 0.288)
    for j, x in enumerate((0.976, 1.059, 1.142, 1.225, 1.308, 1.391, 1.474), 1):
        k.box("grille-slat-%d" % j, "grille", "sunflower", ABS, x, 0.088, 0.0, 0.027, 0.011, 0.270)
    louvres(k, 0.024, 0.009, 0.272)
    k.bead("latch", "panel", "ink", ABS, (1.546, 0.100, 0.0), (0.013, 0.005, 0.034))
    k.bead("receiver", "panel", "ink", ABS, (1.578, 0.099, -0.352), (0.024, 0.005, 0.030))
    k.box("pale-patch", "panel", "cream", ABS, 0.874, 0.099, -0.350, 0.036, 0.004, 0.044)
    return (
        text("The character: a sky-blue tin box lies on its back on a cocoa pallet and gapes at the ceiling with a fat black doughnut mouth, a cherry fan in its throat; beside it lies its sunny face, a square with four cream eyelids round a fat striped grille.", "Die Figur: ein himmelblauer Blechkasten liegt auf dem Rücken auf einer kakaobraunen Palette und sperrt den dicken schwarzen Donut-Mund zur Decke auf, im Schlund ein kirschroter Ventilator; daneben liegt sein sonnengelbes Gesicht, ein Quadrat mit vier cremeweißen Lidern um ein dick gestreiftes Gitter."),
        text("Outer box as in reality. Bellmouth a hose of 52 mm instead of a thin ring; seven tapering paddles 34 to 54 mm thick; copper ends fanned out to 74 mm; lugs 34 mm thick instead of 5 mm; hanger rods 25 mm instead of 10 mm; louvres 18 mm thick; seven slats of 54 mm instead of fourteen of 8 mm. Thin pen of 0.10 (0.25 mm contour) so that slots and slats keep their colour.", "Außenmaß wie in Wirklichkeit. Einlaufring als 52 mm dicker Schlauch statt eines dünnen Rings; sieben sich weitende Flügel von 34 bis 54 mm; Kupferenden auf 74 mm aufgefächert; Laschen 34 mm statt 5 mm dick; Gewindestangen 25 mm statt 10 mm; Lamellen 18 mm dick; sieben Gitterstäbe von 54 mm statt vierzehn von 8 mm. Dünner Stift von 0.10 (0.25 mm Kontur), damit Schlitze und Stäbe ihre Farbe behalten."),
        text("The cassette is hollow: wall, pan and mouth are closed rings, the cocoa coil shows through the four slots, the fan turns in the open throat on its own bone. The panel is two rings with four corners, so the grille swings down from a real opening. Traces of use: copper stubs crimped to fishtails, the panel yellowed to sunflower with one pale patch where a label sat, green lime in the pan, a cream scuff on the casing, one fresh pallet board.", "Die Kassette ist hohl: Wand, Wanne und Mund sind geschlossene Ringe, das kakaobraune Register scheint durch die vier Schlitze, der Ventilator dreht am eigenen Knochen im offenen Schlund. Die Blende besteht aus zwei Ringen mit vier Ecken, das Gitter klappt also aus einer echten Öffnung. Gebrauchsspuren: zu Fischschwänzen gequetschte Kupferstutzen, die sonnengelb vergilbte Blende mit einem hellen Fleck, wo ein Etikett saß, grüner Kalk in der Wanne, eine cremeweiße Schramme am Gehäuse, ein frisches Palettenbrett."),
        text("Pallet stringers, shroud and motor body of the fan, pump float, screw heads, nail rows, dust line under the pan.", "Querbretter der Palette, Deckring und Motorkörper des Ventilators, Pumpenschwimmer, Schraubenköpfe, Nagelreihen, Staubrand unter der Wanne."),
    )


def toy(k):
    k.pen = 0.075
    for row, x in (("rear", -0.520), ("mid", 0.0), ("front", 0.520)):
        for tag, z in (("right", -0.320), ("left", 0.320)):
            k.box("block-%s-%s" % (row, tag), "pallet", "cream", WOOD, x, 0.050, z, 0.080, 0.050, 0.080)
    for tag, z, sw in (("a", -0.274, "sunflower"), ("c", 0.0, "shade"), ("e", 0.274, "shade")):
        k.box("deck-" + tag, "pallet", sw, WOOD, 0.0, 0.120, z, 0.600, 0.026, 0.126)
    k.box("foam-sheet", "pallet", "cream", FOAM, 0.0, 0.158, 0.0, 0.440, 0.019, 0.400)
    k.box("foam-strip-rear", "strips", "cream", FOAM, 0.950, 0.028, 0.0, 0.032, 0.028, 0.466)
    k.box("foam-strip-front", "strips", "cream", FOAM, 1.500, 0.028, 0.0, 0.032, 0.028, 0.466)
    k.box("casing-top-plate", "unit", "sky", ZINC, 0.0, 0.192, 0.0, 0.414, 0.017, 0.414)
    hoop(k, "casing-wall", "unit", "sky", ZINC, 0.400, 0.090, 0.020, 0.296, 0.104, dict(e=0.40, f=0.40, p=-0.096))
    hoop(k, "coil", "unit", "shade", FINS, 0.358, 0.060, 0.026, 0.290, 0.080, dict(p=-0.072))
    hoop(k, "pan-rim", "unit", "cream", PAN, 0.4075, 0.090, 0.0215, 0.424, 0.036, dict(e=0.41, f=0.41, p=-0.215))
    plate(k, "drain-pan", "unit", "cream", PAN, 0.215, 0.327, 0.430, 0.426, 0.032, dict(p=-0.200))
    for tag, sx, sz in QUARTERS:
        k.box("pan-corner-" + tag, "unit", "cream", PAN, 0.330 * sx, 0.426, 0.330 * sz, 0.062, 0.033, 0.062)
        k.near["pan-corner-" + tag] = dict(p=-0.196)
        k.box("lug-" + tag, "unit", "ink", ZINC, 0.330 * sx, 0.224, 0.443 * sz, 0.048, 0.022, 0.032)
    doughnut(k, "bellmouth", "unit", "ink", BLACK, 0.210, 0.031, 0.432, 0.034, dict(p=-0.196))
    k.bead("fan-backplate", "fan", "ink", BLACK, (0.0, 0.312, 0.0), (0.195, 0.016, 0.195))
    paddles(k, (0, 72, 144, 216, 288), 0.350, 0.055, 0.150, 0.022, 0.036)
    k.bead("fan-hub", "fan", "sunflower", ZINC, (0.0, 0.366, 0.0), (0.066, 0.034, 0.066))
    for tag, y in (("supply", 0.255), ("return", 0.341)):
        k.egg("stub-" + tag, "unit", "cherry", COPPER, "x", [(0.410, y, 0.024, 0.024), (0.452, y, 0.024, 0.024), (0.476, y, 0.021, 0.036), (0.496, y, 0.017, 0.046)], cz=-0.220)
    k.bar("drain-stub", "unit", "shade", PVC, (0.420, 0.240, 0.220), (0.450, 0.240, 0.220), 0.028)
    k.box("control-box", "unit", "cream", BOX, -0.070, 0.292, -0.4425, 0.135, 0.076, 0.0305)
    k.bead("lime", "unit", "grass", PAN, (-0.284, 0.458, 0.020), (0.032, 0.006, 0.125))
    for tag, lift, side in RODS:
        inward = 0.024 * side if tag.startswith("front") else 0.0
        k.own_rope("rod-" + tag, "rod-" + tag, "ink", ZINC, (0.015, 0.003 * lift, inward), (0.385, 0.003 * lift, inward), 0.0145)
    hoop(k, "panel-frame", "panel", "sunflower", ABS, 0.4375, 0.065, 0.0375, 0.0775, 0.0235, dict(e=0.42, f=0.42, p=-0.030), 1.225)
    hoop(k, "slot-floor", "panel", "shade", ABS, 0.372, 0.050, 0.034, 0.062, 0.008, dict(p=-0.009), 1.225)
    hoop(k, "panel-inner", "panel", "sunflower", ABS, 0.317, 0.045, 0.026, 0.0775, 0.0225, dict(p=-0.020), 1.225)
    for tag, sx, sz in QUARTERS:
        k.box("panel-corner-" + tag, "panel", "sunflower", ABS, 1.225 + 0.346 * sx, 0.0775, 0.346 * sz, 0.072, 0.0220, 0.072)
    k.box("grille-plate", "grille", "shade", ABS, 1.225, 0.072, 0.0, 0.286, 0.014, 0.286)
    for j, x in enumerate((0.989, 1.107, 1.225, 1.343, 1.461), 1):
        k.box("grille-slat-%d" % j, "grille", "sunflower", ABS, x, 0.088, 0.0, 0.037, 0.013, 0.266)
    louvres(k, 0.029, 0.011, 0.268)
    return (
        text("The toy: the sky-blue box with its black doughnut mouth on three fat boards and six blocks, the sunflower panel with four cream eyelids beside it.", "Das Spielzeug: der himmelblaue Kasten mit dem schwarzen Donut-Mund auf drei dicken Brettern und sechs Klötzen, daneben die sonnengelbe Blende mit vier cremeweißen Lidern."),
        text("Mouth hose 62 mm, five paddles up to 72 mm thick, copper ends fanned out to 92 mm, rods 29 mm, lugs 44 mm, louvres 58 mm deep in slots of 57 mm, five slats of 74 mm. Pen 0.075 (0.19 mm contour).", "Mundschlauch 62 mm, fünf Flügel bis 72 mm dick, Kupferenden auf 92 mm aufgefächert, Stangen 29 mm, Laschen 44 mm, Lamellen 58 mm tief in Schlitzen von 57 mm, fünf Gitterstäbe von 74 mm. Stift 0.075 (0,19 mm Kontur)."),
        text("Five deck boards became three, nine blocks and three skids became six blocks, seven paddles and slats became five each; sleeves went into the copper stubs. Still hollow, with the coil behind the slots. Traces of use: fishtail stubs, yellowed panel, lime, the fresh board.", "Aus fünf Deckbrettern wurden drei, aus neun Klötzen und drei Kufen sechs Klötze, aus je sieben Flügeln und Gitterstäben je fünf; die Hülsen gingen in den Kupferstutzen auf. Weiterhin hohl, mit dem Register hinter den Schlitzen. Gebrauchsspuren: Fischschwanz-Stutzen, vergilbte Blende, Kalk, das frische Brett."),
        text("Skids, sleeves, nuts, type plate, scuff, latch, receiver window, pale patch.", "Kufen, Hülsen, Muttern, Typenschild, Schramme, Verriegelung, Empfängerfenster, heller Fleck."),
    )


def pictogram(k):
    k.pen = 0.05
    for row, x in (("rear", -0.510), ("mid", 0.0), ("front", 0.510)):
        k.box("block-" + row, "pallet", "cream", WOOD, x, 0.046, 0.0, 0.090, 0.046, 0.385)
    k.box("deck-a", "pallet", "sunflower", WOOD, 0.0, 0.117, -0.290, 0.600, 0.032, 0.110)
    k.box("deck-c", "pallet", "shade", WOOD, 0.0, 0.117, 0.110, 0.600, 0.032, 0.290)
    k.box("foam-strip-rear", "strips", "cream", FOAM, 0.950, 0.028, 0.0, 0.042, 0.028, 0.462)
    k.box("foam-strip-front", "strips", "cream", FOAM, 1.500, 0.028, 0.0, 0.042, 0.028, 0.462)
    k.box("foam-sheet", "pallet", "cream", FOAM, 0.0, 0.162, 0.0, 0.445, 0.025, 0.400)
    k.box("casing-top-plate", "unit", "sky", ZINC, 0.0, 0.205, 0.0, 0.412, 0.021, 0.412)
    hoop(k, "casing-wall", "unit", "sky", ZINC, 0.394, 0.095, 0.026, 0.296, 0.104, dict(e=0.40, f=0.40, p=-0.090))
    hoop(k, "coil", "unit", "shade", FINS, 0.348, 0.060, 0.034, 0.300, 0.070, dict(p=-0.080))
    hoop(k, "pan-rim", "unit", "cream", PAN, 0.400, 0.095, 0.027, 0.425, 0.039, dict(e=0.41, f=0.41, p=-0.216))
    plate(k, "drain-pan", "unit", "cream", PAN, 0.205, 0.310, 0.410, 0.428, 0.034, dict(p=-0.200))
    for tag, sx, sz in QUARTERS:
        k.box("pan-corner-" + tag, "unit", "cream", PAN, 0.318 * sx, 0.428, 0.318 * sz, 0.075, 0.035, 0.075)
        k.near["pan-corner-" + tag] = dict(p=-0.196)
        k.box("lug-" + tag, "unit", "ink", ZINC, 0.330 * sx, 0.230, 0.438 * sz, 0.056, 0.030, 0.037)
    doughnut(k, "bellmouth", "unit", "ink", BLACK, 0.200, 0.038, 0.434, 0.038, dict(p=-0.196))
    k.bead("fan-backplate", "fan", "ink", BLACK, (0.0, 0.312, 0.0), (0.190, 0.018, 0.190))
    paddles(k, (0, 120, 240), 0.352, 0.050, 0.126, 0.036, 0.050)
    k.bead("fan-hub", "fan", "sunflower", ZINC, (0.0, 0.376, 0.0), (0.062, 0.036, 0.062))
    k.egg("stub-pair", "unit", "cherry", COPPER, "x", [(0.400, 0.300, 0.042, 0.036), (0.448, 0.300, 0.044, 0.036), (0.474, 0.300, 0.038, 0.052), (0.498, 0.300, 0.030, 0.062)], cz=-0.215)
    k.box("control-box", "unit", "cream", BOX, -0.060, 0.296, -0.436, 0.145, 0.078, 0.037)
    for tag, lift, side in RODS:
        inward = 0.036 * side if tag.startswith("front") else 0.0
        k.own_rope("rod-" + tag, "rod-" + tag, "ink", ZINC, (0.020, 0.004 * -lift, inward), (0.380, 0.004 * -lift, inward), 0.0190)
    hoop(k, "panel-frame", "panel", "sunflower", ABS, 0.4350, 0.070, 0.0400, 0.0775, 0.0280, dict(e=0.42, f=0.42, p=-0.030), 1.225)
    hoop(k, "slot-floor", "panel", "shade", ABS, 0.358, 0.055, 0.042, 0.060, 0.010, dict(p=-0.007), 1.225)
    hoop(k, "panel-inner", "panel", "sunflower", ABS, 0.293, 0.045, 0.029, 0.0775, 0.0260, dict(p=-0.020), 1.225)
    for tag, sx, sz in QUARTERS:
        k.box("panel-corner-" + tag, "panel", "sunflower", ABS, 1.225 + 0.335 * sx, 0.0775, 0.335 * sz, 0.085, 0.0265, 0.085)
    k.box("grille-plate", "grille", "shade", ABS, 1.225, 0.074, 0.0, 0.268, 0.018, 0.268)
    for j, x in enumerate((1.043, 1.225, 1.407), 1):
        k.box("grille-slat-%d" % j, "grille", "sunflower", ABS, x, 0.092, 0.0, 0.056, 0.016, 0.245)
    louvres(k, 0.038, 0.015, 0.255)
    return (
        text("The pictogram: a sky-blue box with a black ring mouth and three cherry paddles, beside a sunflower square with four cream lids and three stripes.", "Das Piktogramm: ein himmelblauer Kasten mit schwarzem Ringmund und drei kirschroten Flügeln, daneben ein sonnengelbes Quadrat mit vier cremeweißen Lidern und drei Streifen."),
        text("Mouth hose 76 mm, paddles 100 mm, rods 38 mm thick, the front pair moved 36 mm outwards clear of the mouth, lugs 60 mm, louvres 76 mm deep, slats 112 mm, foam 50 mm. Pen 0.05 (0.125 mm contour).", "Mundschlauch 76 mm, Flügel 100 mm, Stangen 38 mm dick, das vordere Paar um 36 mm nach außen vom Mund weg versetzt, Laschen 60 mm, Lamellen 76 mm tief, Gitterstäbe 112 mm, Schaumstoff 50 mm. Stift 0.05 (0,125 mm Kontur)."),
        text("One fresh and one old board on three runners; both copper stubs are one fishtail; three paddles, three slats. The cassette stays an open tub of rings with the coil in its slots, every louvre and rod keeps its own body. Traces of use: fishtail, yellowed panel, fresh board.", "Ein frisches und ein altes Brett auf drei Querklötzen; beide Kupferstutzen sind ein Fischschwanz; drei Flügel, drei Gitterstäbe. Die Kassette bleibt eine offene Wanne aus Ringen mit dem Register in den Schlitzen, jede Lamelle und jede Stange behält ihren eigenen Körper. Gebrauchsspuren: Fischschwanz, vergilbte Blende, frisches Brett."),
        text("Drain stub, lime stain, and everything already dropped at 1:100.", "Kondensatstutzen, Kalkfleck und alles, was schon bei 1:100 entfiel."),
    )


def block(k, id, bone, sw, mat, x0, x1, y0, y1, z0, z1):
    """🍬 A cut candy bar: from and to ahead, up and left, upright walls, round corners in plan."""
    x, z = (x0 + x1) / 2, (z0 + z1) / 2
    k.egg(id, bone, sw, mat, "y", [(y0, x, x1 - x, z1 - z), (y1, x, x1 - x, z1 - z)], exponent=7, cz=z)


def confetti(k):
    k.pen = 0.04
    for row, x in (("rear", -0.480), ("mid", 0.0), ("front", 0.480)):
        block(k, "block-" + row, "pallet", "cream", WOOD, x - 0.120, x + 0.120, 0.0, 0.100, -0.405, 0.405)
    block(k, "deck", "pallet", "shade", WOOD, -0.600, 0.600, 0.100, 0.205, -0.405, 0.405)
    block(k, "foam-strip-rear", "strips", "cream", FOAM, 0.870, 0.990, 0.0, 0.100, -0.405, 0.405)
    block(k, "foam-strip-front", "strips", "cream", FOAM, 1.460, 1.580, 0.0, 0.100, -0.405, 0.405)
    for tag in ("rear", "front"):
        k.near["foam-strip-" + tag] = dict(p=-0.05)
    block(k, "casing", "unit", "sky", ZINC, -0.420, 0.420, 0.205, 0.352, -0.420, 0.420)
    plate(k, "drain-pan", "unit", "cream", PAN, 0.190, 0.420, 0.520, 0.405, 0.055, dict(e=0.01, f=0.01))
    doughnut(k, "bellmouth", "unit", "ink", BLACK, 0.215, 0.030, 0.452, 0.016, dict(e=-1.0, f=-1.0, p=0.01))
    k.bead("fan-wheel", "fan", "cherry", BLACK, (0.0, 0.430, 0.0), (0.200, 0.034, 0.200))
    k.near["fan-wheel"] = dict(e=-1.0, f=-1.0, p=0.05)
    k.egg("stub-pair", "unit", "cherry", COPPER, "x", [(0.390, 0.2785, 0.0715, 0.085), (0.505, 0.2785, 0.0715, 0.085)], cz=-0.200)
    block(k, "control-box", "unit", "cream", BOX, -0.250, 0.120, 0.207, 0.350, -0.450, -0.300)
    for tag, lift, _ in RODS:
        k.own_rope("rod-" + tag, "rod-" + tag, "ink", ZINC, (0.024, 0.060 * -lift, 0.0), (0.376, 0.060 * -lift, 0.0), 0.024)
        k.near["rod-" + tag] = dict(e=-1.0, f=-1.0, p=-0.10)
    hoop(k, "panel-frame", "panel", "sunflower", ABS, 0.3775, 0.110, 0.0975, 0.0550, 0.0550, dict(e=0.42, f=0.42, p=-0.020), 1.225)
    block(k, "grille-plate", "grille", "shade", ABS, 0.955, 1.495, 0.050, 0.116, -0.270, 0.270)
    k.near["grille-plate"] = dict(e=-1.0, f=-1.0)
    for side in ("front", "left", "rear", "right"):
        k.own("louvre-" + side, "louvre-" + side, "cream", ABS, [(-0.100, 0.0, 0.024, 0.235), (0.070, 0.0, 0.024, 0.235)], exponent=7)
        k.near["louvre-" + side] = dict(e=-1.0, f=-1.0)
    return (
        text("The confetti: a layer cake of cream blocks, cocoa slab, sky-blue casing and cream pan with a black ring and a cherry dot, beside a sunflower cushion with four cream dashes round a cocoa square.", "Das Konfetti: eine Schichttorte aus cremeweißen Klötzen, kakaobrauner Platte, himmelblauem Gehäuse und cremeweißer Wanne mit schwarzem Ring und kirschrotem Punkt, daneben ein sonnengelbes Kissen mit vier cremeweißen Strichen um ein kakaobraunes Quadrat."),
        text("Four layers of 100, 105, 147 and 110 mm that touch and share one contour, so that every layer keeps a core of colour in the low 3D views; pallet 31 mm higher, casing lower than in reality. Panel a cushion of 110 mm lying on the floor, louvres 170 mm deep and 48 mm thick, touching the grille; foam strips 100 mm high; copper stub 143 mm high; the fan rises into the mouth so that the cherry shows from the side. Pen 0.04, the thinnest contour that prints (0.1 mm).", "Vier Schichten von 100, 105, 147 und 110 mm, die sich berühren und eine Kontur teilen, sodass jede Schicht in den flachen 3D-Ansichten einen farbigen Kern behält; Palette 31 mm höher, Gehäuse niedriger als in Wirklichkeit. Blende ein Kissen von 110 mm, das auf dem Boden liegt, Lamellen 170 mm tief und 48 mm dick, am Gitter anliegend; Schaumstoffstreifen 100 mm hoch; Kupferstutzen 143 mm hoch; der Ventilator steigt in den Mund auf, damit das Kirschrot von der Seite sichtbar ist. Stift 0.04, die dünnste druckbare Kontur (0,1 mm)."),
        text("Foam sheet and boards are one cocoa slab on three blocks; pan rim and corners went into the pan, the fan is one cherry disc, the grille one plate. Everything that moves alone keeps its body: the four rods lie sunk in the pan and the two foam strips inside the panel cushion, they appear when the cassette hangs. Trace of use: the yellowed panel.", "Schaumstoffplatte und Bretter sind eine kakaobraune Platte auf drei Klötzen; Wannenrand und Ecken gingen in der Wanne auf, der Ventilator ist eine kirschrote Scheibe, das Gitter eine Platte. Alles, was sich allein bewegt, behält seinen Körper: die vier Stangen liegen in der Wanne versenkt und die zwei Schaumstoffstreifen im Kissen der Blende, sie erscheinen, wenn die Kassette hängt. Gebrauchsspur: die vergilbte Blende."),
        text("Lugs, slots, coil, fan hub, grille slats, fresh pallet board.", "Laschen, Schlitze, Register, Ventilatornabe, Gitterstäbe, frisches Palettenbrett."),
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
