"""🔇 Goofy used splitter silencer: every number placed by hand (rest-pose metres: ahead, up, left).

Usage: python3 used-splitter-silencer.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-splitter-silencer.md
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🧱️components/used-splitter-silencer"
ZINC, WOOL, FLEECE, WOOD, TAPE, ALU = "galvanised-steel", "mineral-wool", "glass-fleece", "softwood", "sealing-tape", "aluminium"


def character(k):
    k.pen = 0.10
    k.box("bearer-rear", "bearers", "shade", WOOD, 0.300, 0.050, 0.0, 0.050, 0.050, 0.600)
    k.box("bearer-front", "bearers", "shade", WOOD, 0.950, 0.050, 0.0, 0.050, 0.050, 0.600)
    k.box("wall-bottom", "casing", "sky", ZINC, 0.625, 0.120, 0.0, 0.625, 0.020, 0.460)
    k.box("wall-top", "casing", "sky", ZINC, 0.625, 0.880, 0.0, 0.625, 0.020, 0.460)
    k.box("wall-left", "casing", "sky", ZINC, 0.625, 0.500, 0.480, 0.625, 0.400, 0.020)
    k.box("wall-right", "casing", "sky", ZINC, 0.625, 0.500, -0.480, 0.625, 0.400, 0.020)
    k.box("splitter-1-pack", "splitter-1", "sunflower", WOOL, 0.625, 0.500, -0.324, 0.620, 0.355, 0.080)
    k.box("splitter-2-pack", "splitter-2", "sunflower", WOOL, 0.625, 0.500, -0.108, 0.620, 0.355, 0.080)
    k.box("splitter-3-pack", "splitter-3", "sunflower", WOOL, 0.625, 0.500, 0.108, 0.620, 0.355, 0.080)
    k.box("splitter-4-pack", "splitter-4", "sunflower", WOOL, 0.625, 0.500, 0.324, 0.620, 0.355, 0.080)
    k.bead("fleece-tear", "splitter-1", "cream", FLEECE, (1.000, 0.520, -0.407), (0.120, 0.090, 0.004))
    for end, x in (("in", 0.020), ("out", 1.230)):
        for tag, y, z in (("bl", 0.115, 0.485), ("br", 0.115, -0.485), ("tl", 0.885, 0.485), ("tr", 0.885, -0.485)):
            k.bead("corner-%s-%s" % (end, tag), "casing", "cream", ZINC, (x, y, z), (0.020, 0.030, 0.030))
    for tag, x, z in (("rl", 0.200, 0.400), ("rr", 0.200, -0.400), ("fl", 1.050, 0.400), ("fr", 1.050, -0.400)):
        k.bead("lug-" + tag, "casing", "cream", ZINC, (x, 0.915, z), (0.050, 0.035, 0.026))
    k.egg("flow-arrow", "casing", "cherry", ZINC, "x", [(0.360, 0.560, 0.012, 0.004), (0.390, 0.560, 0.034, 0.004), (0.740, 0.560, 0.034, 0.004), (0.746, 0.560, 0.110, 0.004), (0.840, 0.560, 0.066, 0.004), (0.930, 0.560, 0.020, 0.004), (0.952, 0.560, 0.006, 0.004)], cz=-0.503)
    k.box("type-plate", "casing", "cream", ALU, 0.200, 0.740, -0.503, 0.070, 0.045, 0.004)
    k.bead("dust-side", "casing", "shade", ZINC, (0.640, 0.185, -0.503), (0.400, 0.032, 0.004))
    k.bead("dust-top", "casing", "shade", ZINC, (0.560, 0.9035, 0.060), (0.300, 0.004, 0.080))
    k.bead("tape-right", "casing", "shade", TAPE, (1.253, 0.600, -0.472), (0.004, 0.130, 0.026))
    k.bead("tape-top", "casing", "shade", TAPE, (1.253, 0.868, 0.120), (0.004, 0.030, 0.150))
    return (
        text("The character: a sky-blue duct box on two grey timbers whose open end shows four fat sunflower splitters with five slits of daylight between them, cream knobs on its eight flange corners, four cream lugs on top and a cherry flow arrow on the plain side.", "Die Figur: ein himmelblauer Kanalkasten auf zwei grauen Kanthölzern, dessen offenes Ende vier dicke sonnengelbe Kulissen mit fünf Lichtschlitzen dazwischen zeigt, cremeweiße Knöpfe an den acht Flanschecken, vier cremeweiße Ösen obenauf und ein kirschroter Strömungspfeil auf der glatten Seite."),
        text("Casing walls 40 mm thick instead of 1 mm, splitters 160 mm instead of 200 mm so that all five gaps are 56 mm (real 50 and 25 mm), flange corners swollen to knobs of 60 mm, lugs 100 x 70 mm, arrow head 220 mm high. Thin pen of 0.10 (0.25 mm contour) so that the gaps stay paper and never fuse.", "Gehäusewände 40 mm statt 1 mm dick, Kulissen 160 mm statt 200 mm, sodass alle fünf Spalte 56 mm messen (echt 50 und 25 mm), Flanschecken zu Knöpfen von 60 mm geschwollen, Ösen 100 x 70 mm, Pfeilspitze 220 mm hoch. Dünner Stift von 0,10 (0,25 mm Kontur), damit die Spalte Papier bleiben und nie zusammenlaufen."),
        text("The casing is four soap-bar walls, each splitter one sunflower soap bar for frame, wool and perforated faces; the flange frames are only their corner knobs. Traces of use: a cocoa dust streak along the lower side panel and one on the top, two cocoa remnants of sealing tape curling off the outflow end, the blank cream type plate, and the cream tear in the fleece on the right face of the splitter that can be pulled.", "Das Gehäuse besteht aus vier Seifenstück-Wänden, jede Kulisse ist ein sonnengelbes Seifenstück für Rahmen, Wolle und Lochblech; von den Flanschrahmen bleiben nur die Eckknöpfe. Gebrauchsspuren: ein kakaobrauner Staubstreifen unten an der Seitenwand und einer auf dem Deckel, zwei kakaobraune Dichtbandreste am Ausströmende, das blanke cremeweiße Typenschild und der cremeweiße Riss im Vlies auf der rechten Seite der ziehbaren Kulisse."),
        text("Flange profiles between the corners, nose chamfers, splitter frames, perforation, lug holes, lock seams and rivets.", "Flanschprofile zwischen den Ecken, Nasenfasen, Kulissenrahmen, Lochung, Ösenlöcher, Falze und Nieten."),
    )


def toy(k):
    k.pen = 0.075
    k.box("bearer-rear", "bearers", "shade", WOOD, 0.300, 0.050, 0.0, 0.055, 0.050, 0.600)
    k.box("bearer-front", "bearers", "shade", WOOD, 0.950, 0.050, 0.0, 0.055, 0.050, 0.600)
    k.box("wall-bottom", "casing", "sky", ZINC, 0.625, 0.125, 0.0, 0.625, 0.025, 0.450)
    k.box("wall-top", "casing", "sky", ZINC, 0.625, 0.875, 0.0, 0.625, 0.025, 0.450)
    k.box("wall-left", "casing", "sky", ZINC, 0.625, 0.500, 0.475, 0.625, 0.400, 0.025)
    k.box("wall-right", "casing", "sky", ZINC, 0.625, 0.500, -0.475, 0.625, 0.400, 0.025)
    k.box("splitter-1-pack", "splitter-1", "sunflower", WOOL, 0.625, 0.500, -0.315, 0.620, 0.345, 0.075)
    k.box("splitter-2-pack", "splitter-2", "sunflower", WOOL, 0.625, 0.500, -0.105, 0.620, 0.345, 0.075)
    k.box("splitter-3-pack", "splitter-3", "sunflower", WOOL, 0.625, 0.500, 0.105, 0.620, 0.345, 0.075)
    k.box("splitter-4-pack", "splitter-4", "sunflower", WOOL, 0.625, 0.500, 0.315, 0.620, 0.345, 0.075)
    k.bead("fleece-tear", "splitter-1", "cream", FLEECE, (1.000, 0.520, -0.393), (0.140, 0.110, 0.004))
    for tag, y, z in (("bl", 0.120, 0.480), ("br", 0.120, -0.480), ("tl", 0.880, 0.480), ("tr", 0.880, -0.480)):
        k.bead("corner-out-" + tag, "casing", "cream", ZINC, (1.225, y, z), (0.025, 0.035, 0.035))
    k.bead("lug-rr", "casing", "cream", ZINC, (0.200, 0.910, -0.390), (0.060, 0.040, 0.034))
    k.bead("lug-fl", "casing", "cream", ZINC, (1.050, 0.910, 0.390), (0.060, 0.040, 0.034))
    k.egg("flow-arrow", "casing", "cherry", ZINC, "x", [(0.330, 0.540, 0.015, 0.004), (0.365, 0.540, 0.045, 0.004), (0.720, 0.540, 0.045, 0.004), (0.727, 0.540, 0.135, 0.004), (0.840, 0.540, 0.080, 0.004), (0.940, 0.540, 0.025, 0.004), (0.965, 0.540, 0.008, 0.004)], cz=-0.503)
    k.box("type-plate", "casing", "cream", ALU, 0.200, 0.740, -0.503, 0.085, 0.055, 0.004)
    k.bead("dust-side", "casing", "shade", ZINC, (0.640, 0.200, -0.503), (0.420, 0.042, 0.004))
    k.bead("tape-top", "casing", "shade", TAPE, (1.253, 0.864, 0.110), (0.004, 0.034, 0.180))
    return (
        text("The toy: a blue box with four yellow stripes in its open end, four cream corner knobs, two cream lugs and a cherry arrow, on two grey timbers.", "Das Spielzeug: ein blauer Kasten mit vier gelben Streifen im offenen Ende, vier cremeweißen Eckknöpfen, zwei cremeweißen Ösen und einem kirschroten Pfeil, auf zwei grauen Kanthölzern."),
        text("Walls 50 mm, splitters 150 mm with five gaps of 60 mm, corner knobs 70 mm, lugs 120 x 80 mm, arrow shaft 90 mm and head 270 mm. Pen of 0.075 (0.19 mm contour) set by hand so that each gap keeps 0.4 mm of paper.", "Wände 50 mm, Kulissen 150 mm mit fünf Spalten von 60 mm, Eckknöpfe 70 mm, Ösen 120 x 80 mm, Pfeilschaft 90 mm und Spitze 270 mm. Von Hand gesetzter Stift von 0,075 (0,19 mm Kontur), damit jeder Spalt 0,4 mm Papier behält."),
        text("Corner knobs only on the outflow end, two lugs on a diagonal stand for four. Traces of use: the dust streak on the side panel, one remnant of sealing tape, the blank type plate and the fleece tear on the pulled splitter.", "Eckknöpfe nur am Ausströmende, zwei Ösen in der Diagonale stehen für vier. Gebrauchsspuren: der Staubstreifen an der Seitenwand, ein Dichtbandrest, das blanke Typenschild und der Vliesriss an der ziehbaren Kulisse."),
        text("Inflow corner knobs, two lugs, dust on the top, second tape remnant.", "Eckknöpfe am Einströmende, zwei Ösen, Staub auf dem Deckel, zweiter Dichtbandrest."),
    )


def pictogram(k):
    k.pen = 0.050
    k.box("bearer-rear", "bearers", "shade", WOOD, 0.300, 0.050, 0.0, 0.065, 0.050, 0.600)
    k.box("bearer-front", "bearers", "shade", WOOD, 0.950, 0.050, 0.0, 0.065, 0.050, 0.600)
    k.box("wall-bottom", "casing", "sky", ZINC, 0.625, 0.130, 0.0, 0.625, 0.030, 0.440)
    k.box("wall-top", "casing", "sky", ZINC, 0.625, 0.870, 0.0, 0.625, 0.030, 0.440)
    k.box("wall-left", "casing", "sky", ZINC, 0.625, 0.500, 0.470, 0.625, 0.400, 0.030)
    k.box("wall-right", "casing", "sky", ZINC, 0.625, 0.500, -0.470, 0.625, 0.400, 0.030)
    k.box("splitter-1-pack", "splitter-1", "sunflower", WOOL, 0.625, 0.500, -0.265, 0.620, 0.335, 0.090)
    k.box("splitter-2-pack", "splitter-2", "sunflower", WOOL, 0.625, 0.500, 0.000, 0.620, 0.335, 0.090)
    k.box("splitter-4-pack", "splitter-4", "sunflower", WOOL, 0.625, 0.500, 0.265, 0.620, 0.335, 0.090)
    k.bead("fleece-tear", "splitter-1", "cream", FLEECE, (1.000, 0.520, -0.359), (0.160, 0.140, 0.004))
    k.bead("lug-rr", "casing", "cream", ZINC, (0.200, 0.905, -0.370), (0.080, 0.045, 0.045))
    k.bead("lug-fl", "casing", "cream", ZINC, (1.050, 0.905, 0.370), (0.080, 0.045, 0.045))
    k.egg("flow-arrow", "casing", "cherry", ZINC, "x", [(0.280, 0.520, 0.020, 0.005), (0.320, 0.520, 0.060, 0.005), (0.700, 0.520, 0.060, 0.005), (0.708, 0.520, 0.170, 0.005), (0.840, 0.520, 0.100, 0.005), (0.960, 0.520, 0.030, 0.005), (0.985, 0.520, 0.010, 0.005)], cz=-0.504)
    k.bead("dust-side", "casing", "shade", ZINC, (0.640, 0.215, -0.504), (0.440, 0.055, 0.005))
    k.bead("tape-top", "casing", "shade", TAPE, (1.254, 0.860, 0.100), (0.005, 0.038, 0.210))
    return (
        text("The pictogram: a blue frame with three fat yellow stripes, a cherry arrow on its side and two cream lugs, on two grey timbers.", "Das Piktogramm: ein blauer Rahmen mit drei dicken gelben Streifen, ein kirschroter Pfeil auf der Seite und zwei cremeweiße Ösen, auf zwei grauen Kanthölzern."),
        text("Three splitters of 180 mm stand for four of 200 mm, four gaps of 85 mm, walls 60 mm, lugs 160 x 90 mm, arrow shaft 120 mm and head 340 mm. Pen of 0.05 (0.125 mm contour) so that each gap keeps 0.3 mm of paper.", "Drei Kulissen von 180 mm stehen für vier von 200 mm, vier Spalte von 85 mm, Wände 60 mm, Ösen 160 x 90 mm, Pfeilschaft 120 mm und Spitze 340 mm. Stift von 0,05 (0,125 mm Kontur), damit jeder Spalt 0,3 mm Papier behält."),
        text("The third splitter is merged into its neighbours, the corner knobs into the walls. Traces of use: the dust streak on the side panel, the tape remnant on the outflow end and the fleece tear on the pulled splitter.", "Die dritte Kulisse ist mit ihren Nachbarn verschmolzen, die Eckknöpfe mit den Wänden. Gebrauchsspuren: der Staubstreifen an der Seitenwand, der Dichtbandrest am Ausströmende und der Vliesriss an der ziehbaren Kulisse."),
        text("One splitter, corner knobs, type plate and every smaller part.", "Eine Kulisse, Eckknöpfe, Typenschild und alle kleineren Teile."),
    )


def confetti(k):
    k.pen = 0.04
    k.box("bearer-rear", "bearers", "shade", WOOD, 0.300, 0.050, 0.0, 0.075, 0.050, 0.600)
    k.box("bearer-front", "bearers", "shade", WOOD, 0.950, 0.050, 0.0, 0.075, 0.050, 0.600)
    k.box("wall-bottom", "casing", "sky", ZINC, 0.625, 0.140, 0.0, 0.625, 0.040, 0.420)
    k.box("wall-top", "casing", "sky", ZINC, 0.625, 0.895, 0.0, 0.625, 0.040, 0.420)
    k.box("wall-left", "casing", "sky", ZINC, 0.625, 0.5175, 0.460, 0.625, 0.4175, 0.040)
    k.box("wall-right", "casing", "sky", ZINC, 0.625, 0.5175, -0.460, 0.625, 0.4175, 0.040)
    k.box("splitter-1-pack", "splitter-1", "sunflower", WOOL, 0.625, 0.5175, -0.185, 0.620, 0.3325, 0.130)
    k.box("splitter-4-pack", "splitter-4", "sunflower", WOOL, 0.625, 0.5175, 0.185, 0.620, 0.3325, 0.130)
    k.egg("flow-arrow", "casing", "cherry", ZINC, "x", [(0.220, 0.540, 0.030, 0.006), (0.270, 0.540, 0.090, 0.006), (0.660, 0.540, 0.090, 0.006), (0.670, 0.540, 0.230, 0.006), (0.840, 0.540, 0.140, 0.006), (1.000, 0.540, 0.045, 0.006), (1.030, 0.540, 0.015, 0.006)], cz=-0.505)
    k.bead("tape-top", "casing", "shade", TAPE, (1.255, 0.895, 0.080), (0.006, 0.036, 0.260))
    return (
        text("The confetti: a blue frame with two fat yellow stripes, a big cherry arrow on its side and two grey timbers below.", "Das Konfetti: ein blauer Rahmen mit zwei dicken gelben Streifen, ein großer kirschroter Pfeil auf der Seite und zwei graue Kanthölzer darunter."),
        text("Two splitters of 260 mm stand for four of 200 mm, three gaps of about 105 mm, walls 80 mm, the top raised to the lug level of 0.935 m as in the realistic block, arrow shaft 180 mm and head 460 mm, bearers 150 mm. Pen of 0.028 (0.07 mm contour) so that the gaps stay paper.", "Zwei Kulissen von 260 mm stehen für vier von 200 mm, drei Spalte von etwa 105 mm, Wände 80 mm, der Deckel wie im realistischen Block auf die Ösenhöhe von 0,935 m gehoben, Pfeilschaft 180 mm und Spitze 460 mm, Kanthölzer 150 mm. Stift von 0,028 (0,07 mm Kontur), damit die Spalte Papier bleiben."),
        text("The two outer splitters stand for all four; the one that can be pulled stays on its own bone. The one trace of use that survives is the cocoa remnant of sealing tape on the outflow end.", "Die zwei äußeren Kulissen stehen für alle vier; die ziehbare bleibt auf ihrem eigenen Knochen. Als einzige Gebrauchsspur bleibt der kakaobraune Dichtbandrest am Ausströmende."),
        text("Two splitters, lugs, dust, fleece tear and every smaller part.", "Zwei Kulissen, Ösen, Staub, Vliesriss und alle kleineren Teile."),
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
