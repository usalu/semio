"""♨️ Goofy used hall unit heater: every number placed by hand (rest-pose metres: ahead, up, left).

Usage: python3 used-hall-unit-heater.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-hall-unit-heater.md
"""
import math
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🧱️components/used-hall-unit-heater"
WOOD, STEEL, CASE, FINS, BLADE, MOTOR, WIRE, PIPE, CAP, PLATE, SOOT, RUST = "pallet-softwood", "bracket-steel", "hammer-finish", "aluminium-fins", "louvre-aluminium", "motor-paint", "guard-wire", "steel-pipe", "pe-cap", "plate-aluminium", "soot", "rust"


def paddles(k, turns, x, inner, outer, r0, r1):
    for j, turn in enumerate(turns):
        k.bar("fan-blade-%d" % (j + 1), "fan", "cherry", MOTOR, (x, 0.504 + inner * math.sin(turn), inner * math.cos(turn)), (x, 0.504 + outer * math.sin(turn + 0.28), outer * math.cos(turn + 0.28)), r0, r1)


def cage(k, turns, rim, knee, hub, r):
    for j, turn in enumerate(turns):
        s, c = math.sin(turn), math.cos(turn)
        a, b, d = ((x, 0.504 + radius * s, radius * c) for x, radius in (rim, knee, hub))
        k.bar("guard-spoke-%d" % (j + 1), "unit", "ink", WIRE, a, b, r)
        k.bar("guard-return-%d" % (j + 1), "unit", "ink", WIRE, b, d, r)


def character(k):
    k.pen = 0.10
    for j, (x, rx) in enumerate(((-0.350, 0.050), (0.000, 0.0725), (0.350, 0.050))):
        k.box("bottom-board-%d" % (j + 1), "pallet", "sunflower", WOOD, x, 0.013, 0.0, rx, 0.013, 0.600)
        for tag, z in (("right", -0.5275), ("mid", 0.0), ("left", 0.5275)):
            k.box("block-%d-%s" % (j + 1, tag), "pallet", "shade", WOOD, x, 0.060, z, rx, 0.034, 0.0725)
    for tag, z in (("right", -0.5275), ("mid", 0.0), ("left", 0.5275)):
        k.box("stringer-" + tag, "pallet", "shade", WOOD, 0.0, 0.106, z, 0.400, 0.012, 0.0725)
    for j, (x, rx) in enumerate(((-0.3275, 0.0725), (-0.164, 0.050), (0.000, 0.0725), (0.164, 0.050), (0.3275, 0.0725))):
        k.box("top-board-%d" % (j + 1), "pallet", "sunflower", WOOD, x, 0.131, 0.0, rx, 0.013, 0.600)
    k.box("batten-right", "pallet", "cream", WOOD, 0.140, 0.169, -0.230, 0.240, 0.025, 0.040)
    k.box("batten-left", "pallet", "cream", WOOD, 0.140, 0.169, 0.230, 0.240, 0.025, 0.040)
    k.box("column-plate", "bracket", "ink", STEEL, -0.390, 0.504, 0.0, 0.010, 0.360, 0.060)
    k.box("upright", "bracket", "ink", STEEL, -0.358, 0.504, 0.0, 0.022, 0.360, 0.024)
    k.box("arm-lower", "bracket", "ink", STEEL, -0.079, 0.164, 0.0, 0.257, 0.020, 0.024)
    k.box("arm-upper", "bracket", "ink", STEEL, -0.159, 0.844, 0.0, 0.177, 0.020, 0.024)
    k.box("rust-arm-tip", "bracket", "cherry", RUST, 0.098, 0.844, 0.0, 0.080, 0.020, 0.028)
    k.bead("pivot-lower", "bracket", "ink", STEEL, (0.138, 0.189, 0.0), (0.050, 0.012, 0.050))
    k.bead("pivot-upper", "bracket", "ink", STEEL, (0.138, 0.819, 0.0), (0.050, 0.012, 0.050))
    k.bead("rust-upright-foot", "bracket", "cherry", RUST, (-0.358, 0.240, -0.027), (0.020, 0.075, 0.004))
    k.bead("rust-upright-head", "bracket", "cherry", RUST, (-0.358, 0.770, -0.027), (0.020, 0.050, 0.004))
    k.box("wall-bottom", "unit", "grass", CASE, 0.138, 0.214, 0.0, 0.175, 0.020, 0.290)
    k.box("wall-top", "unit", "grass", CASE, 0.138, 0.794, 0.0, 0.175, 0.020, 0.290)
    k.box("wall-left", "unit", "grass", CASE, 0.138, 0.504, 0.290, 0.175, 0.310, 0.020)
    k.box("wall-right", "unit", "grass", CASE, 0.138, 0.504, -0.290, 0.175, 0.310, 0.020)
    k.box("back-panel", "unit", "grass", CASE, -0.024, 0.504, 0.0, 0.013, 0.270, 0.270)
    k.bead("fan-well", "unit", "shade", FINS, (-0.040, 0.504, 0.0), (0.004, 0.235, 0.235))
    k.box("coil", "unit", "shade", FINS, 0.168, 0.504, 0.0, 0.035, 0.268, 0.268)
    for j in range(1, 7):
        k.own("louvre-blade-%d" % j, "louvre-%d" % j, "cream", BLADE, [(-0.045, 0.0, 0.008, 0.255), (-0.038, 0.0, 0.0135, 0.266), (0.052, 0.0, 0.0135, 0.266), (0.062, 0.0, 0.008, 0.255)], exponent=7)
    k.egg("fan-motor", "unit", "ink", MOTOR, "x", [(-0.150, 0.504, 0.040, 0.040), (-0.143, 0.504, 0.068, 0.068), (-0.108, 0.504, 0.072, 0.072), (-0.100, 0.504, 0.050, 0.050)])
    k.bead("fan-hub", "fan", "sunflower", MOTOR, (-0.088, 0.504, 0.0), (0.022, 0.060, 0.060))
    paddles(k, (0.30, 1.557, 2.813, 4.070, 5.327), -0.076, 0.050, 0.165, 0.020, 0.030)
    cage(k, (0.524, 1.571, 2.618, 3.665, 4.712, 5.760), (-0.045, 0.250), (-0.135, 0.212), (-0.150, 0.055), 0.007)
    k.bar("stub-return", "unit", "shade", PIPE, (0.168, 0.314, -0.300), (0.168, 0.314, -0.368), 0.022)
    k.bar("stub-flow", "unit", "shade", PIPE, (0.168, 0.694, -0.300), (0.168, 0.694, -0.368), 0.022)
    k.bead("cap-return", "unit", "sky", CAP, (0.168, 0.314, -0.382), (0.034, 0.034, 0.018))
    k.bead("cap-flow", "unit", "cherry", CAP, (0.168, 0.694, -0.382), (0.034, 0.034, 0.018))
    k.box("terminal-box", "unit", "ink", MOTOR, 0.033, 0.500, -0.335, 0.050, 0.040, 0.025)
    k.bend("cut-cable", "unit", "ink", CAP, [(0.033, 0.462, -0.335, 0.008), (0.020, 0.380, -0.335, 0.008), (0.050, 0.300, -0.335, 0.008), (0.036, 0.236, -0.335, 0.006)])
    k.box("type-plate", "unit", "cream", PLATE, 0.033, 0.660, -0.313, 0.050, 0.032, 0.004)
    k.bead("soot-side", "unit", "shade", SOOT, (0.262, 0.700, -0.313), (0.046, 0.100, 0.004))
    k.bead("soot-top", "unit", "shade", SOOT, (0.263, 0.817, 0.060), (0.046, 0.004, 0.230))
    return (
        text("The character: a grass-green box open to the front with six fat cream louvres before a cocoa coil, the fifth one hanging; behind it a cherry fan with a sunflower hub in a cage of six ink wires around a black motor; all of it held in a black C-shaped yoke whose upper arm ends in a cherry rust tip, on a sunflower pallet far too large for it.", "Die Figur: ein grasgrüner, vorne offener Kasten mit sechs dicken cremeweißen Lamellen vor einem kakaobraunen Register, die fünfte hängt herab; dahinter ein kirschroter Ventilator mit sonnengelber Nabe in einem Korb aus sechs tintenschwarzen Drähten um einen schwarzen Motor; alles in einer schwarzen C-förmigen Konsole, deren oberer Arm in einer kirschroten Rostspitze endet, auf einer viel zu großen sonnengelben Palette."),
        text("Louvres 27 mm thick instead of 8 mm with tips 49 mm proud instead of 30 mm; the fan stands 40 mm further back than the real impeller so that its paddles show between casing and motor, and the guard is a drum of kneed wires 14 mm thick instead of a 4 mm cone; caps 68 mm wide on stubs of 44 mm; pivot bearings swollen to buttons of 100 mm; pallet boards 26 mm thick. Thin pen of 0.10 (0.25 mm contour) so that the gaps between the louvres stay open.", "Lamellen 27 mm statt 8 mm dick, Spitzen 49 mm statt 30 mm vor dem Gehäuse; der Ventilator steht 40 mm weiter hinten als das echte Laufrad, damit seine Flügel zwischen Gehäuse und Motor sichtbar sind, und der Schutzkorb ist eine Trommel aus geknickten 14 mm dicken Drähten statt eines 4-mm-Kegels; Kappen 68 mm breit auf 44 mm dicken Stutzen; Drehlager zu Knöpfen von 100 mm geschwollen; Palettenbretter 26 mm dick. Dünner Stift von 0.10 (0.25 mm Kontur), damit die Spalte zwischen den Lamellen offen bleiben."),
        text("The casing is hollow: four soap-bar walls, a back panel as floor with the fan opening as a cocoa disc, the coil a cocoa slab inside. Each louvre is one blade on its own bone, the fan five paddles and a hub on the fan bone. Traces of use: the hanging fifth louvre, the cherry rust tip of the upper arm and two cherry rust blooms on the upright, cocoa soot on the side panel and along the top, the cut cable curling under the black terminal box, a cherry and a sky cap on the cut stubs, the blank cream type plate.", "Das Gehäuse ist hohl: vier Seifenstück-Wände, eine Rückwand als Boden mit der Ventilatoröffnung als kakaobrauner Scheibe, das Register eine kakaobraune Platte im Inneren. Jede Lamelle ist ein Blatt am eigenen Knochen, der Ventilator fünf Flügel und eine Nabe am Ventilatorknochen. Gebrauchsspuren: die hängende fünfte Lamelle, die kirschrote Rostspitze des oberen Arms und zwei kirschrote Rostblüten am Pfosten, kakaobrauner Ruß auf der Seitenwand und entlang der Oberseite, das abgeschnittene Kabel unter dem schwarzen Klemmenkasten, eine kirschrote und eine himmelblaue Kappe auf den gekürzten Stutzen, das leere cremeweiße Typenschild."),
        text("Guard hoops, anchor holes in the column plate, fins of the coil, the hollow of the yoke sections, rust at the weld of the lower arm and on the cut faces.", "Korbringe, Ankerlöcher der Stützenplatte, Lamellen des Registers, der Hohlraum der Konsolprofile, Rost an der Schweißnaht des unteren Arms und an den Schnittflächen."),
    )


def toy(k):
    k.pen = 0.075
    for j, (x, rx) in enumerate(((-0.340, 0.060), (0.000, 0.075), (0.340, 0.060))):
        k.box("bottom-board-%d" % (j + 1), "pallet", "sunflower", WOOD, x, 0.019, 0.0, rx, 0.019, 0.600)
        k.box("block-%d-right" % (j + 1), "pallet", "shade", WOOD, x, 0.071, -0.520, rx, 0.033, 0.080)
        k.box("block-%d-left" % (j + 1), "pallet", "shade", WOOD, x, 0.071, 0.520, rx, 0.033, 0.080)
    for j, x in enumerate((-0.272, 0.000, 0.272)):
        k.box("top-board-%d" % (j + 1), "pallet", "sunflower", WOOD, x, 0.124, 0.0, 0.128, 0.020, 0.600)
    k.box("batten-right", "pallet", "cream", WOOD, 0.140, 0.169, -0.230, 0.240, 0.025, 0.045)
    k.box("batten-left", "pallet", "cream", WOOD, 0.140, 0.169, 0.230, 0.240, 0.025, 0.045)
    k.box("upright", "bracket", "ink", STEEL, -0.368, 0.504, 0.0, 0.032, 0.360, 0.050)
    k.box("arm-lower", "bracket", "ink", STEEL, -0.079, 0.164, 0.0, 0.257, 0.020, 0.026)
    k.box("arm-upper", "bracket", "ink", STEEL, -0.168, 0.844, 0.0, 0.168, 0.020, 0.026)
    k.box("rust-arm-tip", "bracket", "cherry", RUST, 0.090, 0.844, 0.0, 0.090, 0.020, 0.032)
    k.bead("rust-upright-foot", "bracket", "cherry", RUST, (-0.368, 0.250, -0.053), (0.026, 0.085, 0.004))
    k.box("wall-bottom", "unit", "grass", CASE, 0.138, 0.2165, 0.0, 0.175, 0.0225, 0.2875)
    k.box("wall-top", "unit", "grass", CASE, 0.138, 0.7915, 0.0, 0.175, 0.0225, 0.2875)
    k.box("wall-left", "unit", "grass", CASE, 0.138, 0.504, 0.2875, 0.175, 0.310, 0.0225)
    k.box("wall-right", "unit", "grass", CASE, 0.138, 0.504, -0.2875, 0.175, 0.310, 0.0225)
    k.box("back-panel", "unit", "grass", CASE, -0.022, 0.504, 0.0, 0.015, 0.265, 0.265)
    k.bead("fan-well", "unit", "shade", FINS, (-0.040, 0.504, 0.0), (0.004, 0.225, 0.225))
    k.box("coil", "unit", "shade", FINS, 0.168, 0.504, 0.0, 0.040, 0.263, 0.263)
    for j in range(1, 7):
        k.own("louvre-blade-%d" % j, "louvre-%d" % j, "cream", BLADE, [(-0.045, 0.0, 0.012, 0.250), (-0.036, 0.0, 0.019, 0.261), (0.058, 0.0, 0.019, 0.261), (0.070, 0.0, 0.012, 0.250)], exponent=7)
    k.egg("fan-motor", "unit", "ink", MOTOR, "x", [(-0.155, 0.504, 0.045, 0.045), (-0.146, 0.504, 0.075, 0.075), (-0.110, 0.504, 0.078, 0.078), (-0.100, 0.504, 0.055, 0.055)])
    k.bead("fan-hub", "fan", "sunflower", MOTOR, (-0.090, 0.504, 0.0), (0.025, 0.065, 0.065))
    paddles(k, (0.30, 1.871, 3.442, 5.012), -0.078, 0.050, 0.160, 0.024, 0.034)
    cage(k, (0.0, 1.571, 3.142, 4.712), (-0.045, 0.245), (-0.138, 0.215), (-0.155, 0.060), 0.0095)
    k.bar("stub-return", "unit", "shade", PIPE, (0.168, 0.314, -0.300), (0.168, 0.314, -0.365), 0.025)
    k.bar("stub-flow", "unit", "shade", PIPE, (0.168, 0.694, -0.300), (0.168, 0.694, -0.365), 0.025)
    k.bead("cap-return", "unit", "sky", CAP, (0.168, 0.314, -0.380), (0.040, 0.040, 0.020))
    k.bead("cap-flow", "unit", "cherry", CAP, (0.168, 0.694, -0.380), (0.040, 0.040, 0.020))
    k.box("terminal-box", "unit", "ink", MOTOR, 0.030, 0.500, -0.340, 0.055, 0.045, 0.030)
    k.bar("cut-cable", "unit", "ink", CAP, (0.030, 0.455, -0.340), (0.048, 0.250, -0.340), 0.010, 0.008)
    k.box("type-plate", "unit", "cream", PLATE, 0.030, 0.670, -0.314, 0.055, 0.035, 0.004)
    k.bead("soot-side", "unit", "shade", SOOT, (0.262, 0.705, -0.314), (0.046, 0.100, 0.004))
    return (
        text("The toy: a green box with six cream louvres, the fifth hanging, a cherry fan with four paddles in a cage of four wires, a black yoke with a cherry tip, a cherry and a blue cap, on a yellow pallet with grey blocks.", "Das Spielzeug: ein grüner Kasten mit sechs cremeweißen Lamellen, die fünfte hängt, ein kirschroter Ventilator mit vier Flügeln in einem Korb aus vier Drähten, eine schwarze Konsole mit kirschroter Spitze, eine kirschrote und eine blaue Kappe, auf einer gelben Palette mit grauen Klötzen."),
        text("Louvres 38 mm thick, casing walls 45 mm, guard wires 19 mm, caps 80 mm, upright and column plate one post of 64 x 100 mm, pallet in three layers of 38, 66 and 40 mm. Pen 0.075 (0.19 mm contour).", "Lamellen 38 mm dick, Gehäusewände 45 mm, Korbdrähte 19 mm, Kappen 80 mm, Pfosten und Stützenplatte ein Pfosten von 64 x 100 mm, Palette in drei Lagen von 38, 66 und 40 mm. Stift 0.075 (0.19 mm Kontur)."),
        text("Hollow casing of four walls with back panel and coil. Three wide top boards stand for five, six blocks for nine with the stringers inside them, four paddles for five, four cage wires for six. Traces: hanging louvre, rust tip and one rust bloom on the post, soot on the side panel, cut cable, two caps, type plate.", "Hohles Gehäuse aus vier Wänden mit Rückwand und Register. Drei breite Deckbretter stehen für fünf, sechs Klötze für neun samt den Längsbrettern, vier Flügel für fünf, vier Korbdrähte für sechs. Spuren: hängende Lamelle, Rostspitze und eine Rostblüte am Pfosten, Ruß auf der Seitenwand, abgeschnittenes Kabel, zwei Kappen, Typenschild."),
        text("Pivot bearings, column plate as a part of its own, stringers, soot on the top, rust at the head of the upright.", "Drehlager, Stützenplatte als eigenes Teil, Längsbretter, Ruß auf der Oberseite, Rost am Kopf des Pfostens."),
    )


def pictogram(k):
    k.pen = 0.05
    k.box("deck", "pallet", "sunflower", WOOD, 0.0, 0.117, 0.0, 0.400, 0.027, 0.600)
    for j, x in enumerate((-0.330, 0.000, 0.330)):
        k.box("block-%d-right" % (j + 1), "pallet", "shade", WOOD, x, 0.045, -0.520, 0.070, 0.045, 0.080)
        k.box("block-%d-left" % (j + 1), "pallet", "shade", WOOD, x, 0.045, 0.520, 0.070, 0.045, 0.080)
    k.box("batten-right", "pallet", "cream", WOOD, 0.140, 0.169, -0.230, 0.240, 0.025, 0.050)
    k.box("batten-left", "pallet", "cream", WOOD, 0.140, 0.169, 0.230, 0.240, 0.025, 0.050)
    k.box("upright", "bracket", "ink", STEEL, -0.365, 0.504, 0.0, 0.035, 0.360, 0.055)
    k.box("arm-lower", "bracket", "ink", STEEL, -0.076, 0.169, 0.0, 0.254, 0.025, 0.030)
    k.box("arm-upper", "bracket", "ink", STEEL, -0.190, 0.839, 0.0, 0.140, 0.025, 0.030)
    k.box("rust-arm-tip", "bracket", "cherry", RUST, 0.065, 0.839, 0.0, 0.115, 0.025, 0.036)
    k.box("wall-bottom", "unit", "grass", CASE, 0.138, 0.219, 0.0, 0.175, 0.025, 0.285)
    k.box("wall-top", "unit", "grass", CASE, 0.138, 0.789, 0.0, 0.175, 0.025, 0.285)
    k.box("wall-left", "unit", "grass", CASE, 0.138, 0.504, 0.285, 0.175, 0.310, 0.025)
    k.box("wall-right", "unit", "grass", CASE, 0.138, 0.504, -0.285, 0.175, 0.310, 0.025)
    k.box("back-panel", "unit", "grass", CASE, -0.012, 0.504, 0.0, 0.025, 0.260, 0.260)
    k.box("coil", "unit", "shade", FINS, 0.168, 0.504, 0.0, 0.045, 0.258, 0.258)
    for j in (1, 3, 5):
        k.own("louvre-blade-%d" % j, "louvre-%d" % j, "cream", BLADE, [(-0.050, 0.0, 0.016, 0.240), (-0.038, 0.0, 0.025, 0.254), (0.066, 0.0, 0.025, 0.254), (0.080, 0.0, 0.016, 0.240)], exponent=7)
    k.egg("fan-motor", "unit", "ink", MOTOR, "x", [(-0.160, 0.504, 0.050, 0.050), (-0.150, 0.504, 0.080, 0.080), (-0.112, 0.504, 0.082, 0.082), (-0.100, 0.504, 0.058, 0.058)])
    k.bead("fan-hub", "fan", "sunflower", MOTOR, (-0.086, 0.504, 0.0), (0.030, 0.070, 0.070))
    paddles(k, (0.30, 2.394, 4.489), -0.080, 0.050, 0.150, 0.028, 0.036)
    cage(k, (1.571, 4.712), (-0.045, 0.245), (-0.145, 0.218), (-0.160, 0.065), 0.0125)
    k.bead("cap-return", "unit", "sky", CAP, (0.168, 0.314, -0.340), (0.050, 0.050, 0.030))
    k.bead("cap-flow", "unit", "cherry", CAP, (0.168, 0.694, -0.340), (0.050, 0.050, 0.030))
    k.box("terminal-box", "unit", "ink", MOTOR, 0.015, 0.500, -0.340, 0.060, 0.050, 0.030)
    k.bar("cut-cable", "unit", "ink", CAP, (0.015, 0.450, -0.340), (0.032, 0.265, -0.340), 0.0125)
    k.bead("soot-side", "unit", "shade", SOOT, (0.264, 0.720, -0.314), (0.042, 0.085, 0.004))
    return (
        text("The pictogram: a hollow green box with three cream louvres, the upper one hanging, a cherry three-paddle fan behind it, a black C around it with a cherry tip, on a yellow deck with grey blocks.", "Das Piktogramm: ein hohler grüner Kasten mit drei cremeweißen Lamellen, die obere hängt, dahinter ein kirschroter Ventilator mit drei Flügeln, darum ein schwarzes C mit kirschroter Spitze, auf einem gelben Deck mit grauen Klötzen."),
        text("Louvres 50 mm thick, walls 50 mm, yoke 50 to 70 mm, caps 100 mm, guard wires 25 mm. Pen 0.05 (0.125 mm contour).", "Lamellen 50 mm dick, Wände 50 mm, Konsole 50 bis 70 mm, Kappen 100 mm, Korbdrähte 25 mm. Stift 0.05 (0.125 mm Kontur)."),
        text("Louvres 1, 3 and 5 stand for six, as in the realistic model; the pallet is one deck on six blocks; three paddles, two cage wires; the caps stand for the stubs. Traces: hanging louvre, rust tip, soot on the side panel, cut cable, two caps.", "Die Lamellen 1, 3 und 5 stehen für sechs, wie im realistischen Modell; die Palette ist ein Deck auf sechs Klötzen; drei Flügel, zwei Korbdrähte; die Kappen stehen für die Stutzen. Spuren: hängende Lamelle, Rostspitze, Ruß auf der Seitenwand, abgeschnittenes Kabel, zwei Kappen."),
        text("Bottom boards, stubs, type plate, fan opening disc, rust blooms on the upright, louvres 2, 4 and 6.", "Bodenbretter, Stutzen, Typenschild, Scheibe der Ventilatoröffnung, Rostblüten am Pfosten, Lamellen 2, 4 und 6."),
    )


def confetti(k):
    k.pen = 0.04
    k.box("deck", "pallet", "sunflower", WOOD, 0.0, 0.072, 0.0, 0.400, 0.072, 0.600)
    k.box("upright", "bracket", "ink", STEEL, -0.350, 0.504, 0.0, 0.050, 0.360, 0.070)
    k.box("arm-lower", "bracket", "ink", STEEL, -0.060, 0.194, 0.0, 0.240, 0.050, 0.060)
    k.box("arm-upper", "bracket", "ink", STEEL, -0.200, 0.814, 0.0, 0.100, 0.050, 0.060)
    k.box("rust-arm-tip", "bracket", "cherry", RUST, 0.040, 0.814, 0.0, 0.140, 0.050, 0.066)
    k.box("casing", "unit", "grass", CASE, 0.138, 0.504, 0.0, 0.175, 0.260, 0.310)
    k.bead("coil", "unit", "shade", FINS, (0.316, 0.504, 0.0), (0.004, 0.210, 0.250))
    k.own("louvre-blade-5", "louvre-5", "cream", BLADE, [(-0.020, 0.0, 0.032, 0.220), (0.000, 0.0, 0.050, 0.240), (0.070, 0.0, 0.050, 0.240), (0.092, 0.0, 0.032, 0.220)], exponent=7)
    k.bead("fan-wheel", "fan", "cherry", MOTOR, (-0.100, 0.504, 0.0), (0.063, 0.200, 0.200))
    k.bead("cap-flow", "unit", "cherry", CAP, (0.168, 0.610, -0.335), (0.055, 0.055, 0.045))
    k.box("terminal-box", "unit", "ink", MOTOR, 0.000, 0.400, -0.335, 0.060, 0.050, 0.030)
    return (
        text("The confetti: a green block with one hanging cream louvre on a cocoa mouth, a cherry fan disc behind it, a black C with a cherry tip around it, on a yellow slab.", "Das Konfetti: ein grüner Klotz mit einer hängenden cremeweißen Lamelle auf einem kakaobraunen Maul, dahinter eine kirschrote Ventilatorscheibe, darum ein schwarzes C mit kirschroter Spitze, auf einer gelben Platte."),
        text("The casing is 520 mm high instead of 620 mm so that both arms of the yoke, swollen to 100 mm, fit below and above it within the real height; louvre 100 mm thick, cap 110 mm. Pen 0.04 (0.1 mm contour).", "Das Gehäuse ist 520 mm statt 620 mm hoch, damit beide auf 100 mm geschwollenen Konsolarme darunter und darüber in die echte Höhe passen; Lamelle 100 mm dick, Kappe 110 mm. Stift 0.04 (0.1 mm Kontur)."),
        text("Five masses (slab, block, fan disc, post with two arms) and four marks; the casing is closed, its outlet a cocoa disc. The fifth louvre stands for all six and is the trace of use that survives, together with the rust tip of the upper arm.", "Fünf Massen (Platte, Klotz, Ventilatorscheibe, Pfosten mit zwei Armen) und vier Marken; das Gehäuse ist geschlossen, sein Auslass eine kakaobraune Scheibe. Die fünfte Lamelle steht für alle sechs und ist die Gebrauchsspur, die bleibt, zusammen mit der Rostspitze des oberen Arms."),
        text("Battens, pallet blocks, motor, guard, return cap, cable, soot, louvres 1 to 4 and 6.", "Kanthölzer, Palettenklötze, Motor, Schutzkorb, Rücklaufkappe, Kabel, Ruß, Lamellen 1 bis 4 und 6."),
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
