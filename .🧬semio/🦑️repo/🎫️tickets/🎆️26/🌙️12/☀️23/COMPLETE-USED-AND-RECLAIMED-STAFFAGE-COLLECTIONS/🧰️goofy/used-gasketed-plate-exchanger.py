"""♨️ Goofy used gasketed plate heat exchanger: every number placed by hand (rest-pose metres: ahead, up, left).

Usage: python3 used-gasketed-plate-exchanger.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-gasketed-plate-exchanger.md
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🧱️components/used-gasketed-plate-exchanger"
PAINT, PLATES, ZINC, PRIMER, SPRUCE = "painted-steel", "stainless-plates", "zinc-plated-steel", "primed-steel", "spruce-weathered"


def character(k):
    k.pen = 0.12
    k.box("bearer-rear-timber", "bearer-rear", "shade", SPRUCE, 0.050, 0.050, 0.0, 0.050, 0.050, 0.240)
    k.box("bearer-front-timber", "bearer-front", "shade", SPRUCE, 0.850, 0.050, 0.0, 0.050, 0.050, 0.240)
    k.box("column-foot", "frame", "sky", PAINT, 0.050, 0.125, 0.0, 0.050, 0.025, 0.085)
    k.egg("column", "frame", "sky", PAINT, "y", [(0.112, 0.030, 0.030, 0.040), (0.140, 0.030, 0.028, 0.036), (0.600, 0.027, 0.024, 0.032), (1.020, 0.030, 0.028, 0.036), (1.085, 0.032, 0.032, 0.040), (1.100, 0.032, 0.028, 0.036)], exponent=4)
    k.bar("guide-bar", "frame", "sky", PAINT, (0.060, 0.152, 0.0), (0.840, 0.152, 0.0), 0.026)
    k.bar("carrying-bar", "frame", "sky", PAINT, (0.050, 1.065, 0.0), (0.845, 1.065, 0.0), 0.035)
    for tag, z in (("l", 0.210), ("r", -0.210)):
        for i, y in ((1, 0.300), (2, 0.600), (3, 0.900)):
            k.bar("tie-bolt-%s%d" % (tag, i), "frame", "sunflower", ZINC, (0.090, y, z), (0.850, y, z), 0.025)
            k.bead("tie-head-%s%d" % (tag, i), "frame", "sunflower", ZINC, (0.886, y, z), (0.013, 0.030, 0.030))
            k.bead("tie-nut-%s%d" % (tag, i), "pressure-plate", "sunflower", ZINC, (0.640, y, z), (0.014, 0.030, 0.030))
    k.box("pressure-plate", "pressure-plate", "sky", PAINT, 0.672, 0.605, 0.0, 0.019, 0.435, 0.240)
    k.box("pack-rear", "pack-rear", "cream", PLATES, 0.7155, 0.605, 0.0, 0.0245, 0.430, 0.200)
    k.box("pack-mid", "pack-mid", "cream", PLATES, 0.7645, 0.605, 0.0, 0.0245, 0.430, 0.200)
    k.box("pack-front", "pack-front", "cream", PLATES, 0.8135, 0.605, 0.0, 0.0245, 0.430, 0.200)
    k.box("frame-plate", "frame", "sky", PAINT, 0.857, 0.600, 0.0, 0.019, 0.500, 0.240)
    for tag, y, z in (("primary-in", 0.960, 0.135), ("primary-out", 0.240, 0.135), ("secondary-in", 0.240, -0.135), ("secondary-out", 0.960, -0.135)):
        k.bead("blank-" + tag, "frame", "cherry", PRIMER, (0.885, y, z), (0.011, 0.098, 0.098))
        k.bead("blank-%s-bolt" % tag, "frame", "sunflower", ZINC, (0.894, y, z), (0.006, 0.030, 0.030))
    k.bead("rust-run-l", "frame", "cherry", PRIMER, (0.8785, 0.790, 0.150), (0.004, 0.090, 0.030))
    k.bead("rust-run-r", "frame", "cherry", PRIMER, (0.8785, 0.815, -0.115), (0.004, 0.065, 0.026))
    k.bead("lime-run-l", "frame", "cream", PRIMER, (0.8965, 0.168, 0.140), (0.003, 0.040, 0.055))
    k.bead("lime-run-r", "frame", "cream", PRIMER, (0.8965, 0.175, -0.125), (0.003, 0.034, 0.045))
    k.box("type-plate", "frame", "sunflower", PAINT, 0.878, 0.640, 0.0, 0.004, 0.042, 0.070)
    k.bead("chalk-1", "frame", "cream", PAINT, (0.880, 0.505, -0.005), (0.004, 0.022, 0.062))
    k.bead("chalk-2", "frame", "cream", PAINT, (0.880, 0.425, 0.030), (0.004, 0.068, 0.020))
    k.bead("chip-1", "frame", "shade", PAINT, (0.300, 1.067, -0.034), (0.055, 0.024, 0.004))
    k.bead("chip-2", "frame", "shade", PAINT, (0.540, 1.060, -0.034), (0.034, 0.020, 0.004))
    return (
        text("The character: a tall sky-blue frame plate with four cherry blanks, a very short cream plate pack squeezed behind it, and the long empty frame of six yellow bolts and a fat carrying bar running back to a thin column, all on two grey timbers.", "Die Figur: eine hohe himmelblaue Gestellplatte mit vier kirschroten Blindflanschen, dahinter ein sehr kurzes cremeweißes Plattenpaket, und das lange leere Gestell aus sechs gelben Spannbolzen und einem dicken Tragholm, das zu einer dünnen Stütze zurückläuft, alles auf zwei grauen Kanthölzern."),
        text("Blanks 196 mm instead of 185 mm, tie bolts 50 mm instead of 24 mm thick with heads and nuts of 60 mm, carrying bar a hose of 70 mm, guide bar 52 mm, column waisted from 80 to 64 mm, plates 38 mm thick, bundles 49 mm instead of 39 mm so that the pack reaches 50 mm further back; the bolts stand 10 mm further in so that their heads stay inside the plate. Thin pen of 0.12 (0.3 mm contour) so that the cream plates are not swallowed.", "Blindflansche 196 mm statt 185 mm, Spannbolzen 50 mm statt 24 mm dick mit Köpfen und Muttern von 60 mm, Tragholm ein Schlauch von 70 mm, Führungsholm 52 mm, Stütze von 80 auf 64 mm tailliert, Platten 38 mm dick, Bündel 49 mm statt 39 mm, sodass das Paket 50 mm weiter zurückreicht; die Bolzen stehen 10 mm weiter innen, damit ihre Köpfe in der Platte bleiben. Dünner Stift von 0,12 (0,3 mm Kontur), damit die cremeweißen Platten nicht verschluckt werden."),
        text("Each bundle is one cream soap bar, the contour between them stands for gaskets and plate edges; each blank carries one yellow nut for its four bolt heads. Traces of use: cherry rust runs hanging from the two upper blanks, cream lime crusts on the lips of the two lower ones, the brass-yellow type plate, a chalk number of two cream strokes, two cocoa chips in the paint of the carrying bar, grey bearers.", "Jedes Bündel ist ein cremeweißes Seifenstück, die Kontur dazwischen steht für Dichtungen und Plattenkanten; jeder Blindflansch trägt eine gelbe Mutter für seine vier Schraubenköpfe. Gebrauchsspuren: kirschrote Rostläufer unter den beiden oberen Blindflanschen, cremeweiße Kalkkrusten an den Lippen der beiden unteren, das messinggelbe Typenschild, eine Kreidenummer aus zwei cremeweißen Strichen, zwei kakaobraune Lackabplatzer am Tragholm, graue Kanthölzer."),
        text("Frame feet, hanger lugs, twelve of sixteen blank bolt heads, gasket layer and the plate pressing.", "Gestellfüße, Aufhängelaschen, zwölf von sechzehn Flanschschrauben, Dichtungslage und die Plattenprägung."),
    )


def toy(k):
    k.pen = 0.09
    k.box("bearer-rear-timber", "bearer-rear", "shade", SPRUCE, 0.050, 0.050, 0.0, 0.050, 0.050, 0.240)
    k.box("bearer-front-timber", "bearer-front", "shade", SPRUCE, 0.850, 0.050, 0.0, 0.050, 0.050, 0.240)
    k.egg("column", "frame", "sky", PAINT, "y", [(0.100, 0.045, 0.045, 0.060), (0.180, 0.042, 0.040, 0.045), (0.600, 0.040, 0.036, 0.040), (1.030, 0.042, 0.040, 0.045), (1.100, 0.044, 0.042, 0.048)], exponent=4)
    k.bar("guide-bar", "frame", "sky", PAINT, (0.080, 0.160, 0.0), (0.830, 0.160, 0.0), 0.040)
    k.bar("carrying-bar", "frame", "sky", PAINT, (0.060, 1.055, 0.0), (0.840, 1.055, 0.0), 0.045)
    for tag, z in (("l", 0.200), ("r", -0.200)):
        for i, y in ((1, 0.320), (2, 0.600), (3, 0.880)):
            k.bar("tie-bolt-%s%d" % (tag, i), "frame", "sunflower", ZINC, (0.100, y, z), (0.840, y, z), 0.034)
            k.bead("tie-head-%s%d" % (tag, i), "frame", "sunflower", ZINC, (0.884, y, z), (0.015, 0.040, 0.040))
    k.box("pressure-plate", "pressure-plate", "sky", PAINT, 0.627, 0.605, 0.0, 0.026, 0.435, 0.240)
    k.box("pack-rear", "pack-rear", "cream", PLATES, 0.683, 0.605, 0.0, 0.030, 0.430, 0.200)
    k.box("pack-mid", "pack-mid", "cream", PLATES, 0.743, 0.605, 0.0, 0.030, 0.430, 0.200)
    k.box("pack-front", "pack-front", "cream", PLATES, 0.803, 0.605, 0.0, 0.030, 0.430, 0.200)
    k.box("frame-plate", "frame", "sky", PAINT, 0.855, 0.600, 0.0, 0.022, 0.500, 0.240)
    for tag, y, z in (("primary-in", 0.960, 0.130), ("primary-out", 0.240, 0.130), ("secondary-in", 0.240, -0.130), ("secondary-out", 0.960, -0.130)):
        k.bead("blank-" + tag, "frame", "cherry", PRIMER, (0.887, y, z), (0.012, 0.100, 0.100))
    k.bead("rust-run-l", "frame", "cherry", PRIMER, (0.879, 0.775, 0.145), (0.004, 0.110, 0.042))
    k.bead("lime-run-r", "frame", "cream", PRIMER, (0.8965, 0.170, -0.125), (0.003, 0.045, 0.062))
    k.box("type-plate", "frame", "sunflower", PAINT, 0.880, 0.640, -0.010, 0.004, 0.050, 0.080)
    k.bead("chalk-1", "frame", "cream", PAINT, (0.881, 0.460, -0.005), (0.004, 0.032, 0.075))
    return (
        text("The toy: blue plate with four cherry discs, three cream plate bundles, six yellow bolts and a fat blue bar back to the column.", "Das Spielzeug: blaue Platte mit vier kirschroten Scheiben, drei cremeweiße Plattenbündel, sechs gelbe Bolzen und ein dicker blauer Holm zurück zur Stütze."),
        text("Bundles 60 mm thick instead of 39 mm, so the pack reaches 90 mm further back; drawn with a pen of 0.09 (0.225 mm contour) set by hand between 1:50 and 1:200, because the full 0.4 mm contour swallowed the cream plates; tie bolts 68 mm, heads 80 mm, bars 90 and 80 mm, column 80 mm, blanks 200 mm so that each colour stands clear of the contour.", "Bündel 60 mm statt 39 mm dick, das Paket reicht dadurch 90 mm weiter zurück; mit einem von Hand zwischen 1:50 und 1:200 gesetzten Stift von 0,09 (0,225 mm Kontur) gezeichnet, weil die volle 0,4-mm-Kontur die cremeweißen Platten verschluckte; Spannbolzen 68 mm, Köpfe 80 mm, Holme 90 und 80 mm, Stütze 80 mm, Blindflansche 200 mm, damit jede Farbe frei neben der Kontur steht."),
        text("Column foot merged into the column, nuts into the pressure plate, blank nuts into the blanks, the chalk number into one stroke. Traces of use: one rust run under an upper blank, one lime crust on a lower one, type plate, chalk stroke.", "Stützenfuß mit der Stütze verschmolzen, Muttern mit der Druckplatte, Flanschmuttern mit den Blindflanschen, die Kreidenummer zu einem Strich. Gebrauchsspuren: ein Rostläufer unter einem oberen Blindflansch, eine Kalkkruste an einem unteren, Typenschild, Kreidestrich."),
        text("Paint chips, second rust run and lime crust, frame feet, hanger lugs.", "Lackabplatzer, zweiter Rostläufer und zweite Kalkkruste, Gestellfüße, Aufhängelaschen."),
    )


def pictogram(k):
    k.box("bearer-rear-timber", "bearer-rear", "shade", SPRUCE, 0.060, 0.055, 0.0, 0.060, 0.055, 0.240)
    k.box("bearer-front-timber", "bearer-front", "shade", SPRUCE, 0.840, 0.055, 0.0, 0.060, 0.055, 0.240)
    k.bar("column", "frame", "sky", PAINT, (0.062, 0.180, 0.0), (0.062, 1.040, 0.0), 0.060)
    k.bar("guide-bar", "frame", "sky", PAINT, (0.090, 0.175, 0.0), (0.800, 0.175, 0.0), 0.050)
    k.bar("carrying-bar", "frame", "sky", PAINT, (0.080, 1.040, 0.0), (0.800, 1.040, 0.0), 0.060)
    for tag, z in (("l", 0.185), ("r", -0.185)):
        k.bar("tie-bolt-%s2" % tag, "frame", "sunflower", ZINC, (0.130, 0.600, z), (0.810, 0.600, z), 0.050)
        k.bead("tie-head-%s2" % tag, "frame", "sunflower", ZINC, (0.882, 0.600, z), (0.018, 0.055, 0.055))
    k.box("pressure-plate", "pressure-plate", "sky", PAINT, 0.585, 0.605, 0.0, 0.035, 0.435, 0.240)
    k.box("pack-rear", "pack-rear", "cream", PLATES, 0.655, 0.605, 0.0, 0.035, 0.425, 0.200)
    k.box("pack-mid", "pack-mid", "cream", PLATES, 0.725, 0.605, 0.0, 0.035, 0.425, 0.200)
    k.box("pack-front", "pack-front", "cream", PLATES, 0.793, 0.605, 0.0, 0.033, 0.425, 0.200)
    k.box("frame-plate", "frame", "sky", PAINT, 0.850, 0.600, 0.0, 0.026, 0.500, 0.240)
    for tag, y, z in (("primary-in", 0.940, 0.125), ("primary-out", 0.260, 0.125), ("secondary-in", 0.260, -0.125), ("secondary-out", 0.940, -0.125)):
        k.bead("blank-" + tag, "frame", "cherry", PRIMER, (0.887, y, z), (0.013, 0.105, 0.105))
    k.bead("rust-run-l", "frame", "cherry", PRIMER, (0.880, 0.740, 0.135), (0.005, 0.130, 0.060))
    k.bead("lime-run-r", "frame", "cream", PRIMER, (0.8970, 0.200, -0.125), (0.0025, 0.060, 0.075))
    return (
        text("The pictogram: a blue slab with four cherry dots, a cream pack of three slices and a blue hoop of bar, column and guide with one yellow bolt per side.", "Das Piktogramm: eine blaue Platte mit vier kirschroten Punkten, ein cremeweißes Paket aus drei Scheiben und ein blauer Bügel aus Holm, Stütze und Führung mit einem gelben Bolzen je Seite."),
        text("Bundles 70 mm thick (1.8 times) so that the pack reaches 0.2 m behind the frame plate, bolts 100 mm (twice the 1:50 bolt), bars and column 100 to 120 mm, blanks 210 mm, rust run 120 mm wide so that every colour survives the 0.3 mm contour.", "Bündel 70 mm dick (1,8-mal), sodass das Paket 0,2 m hinter die Gestellplatte reicht, Bolzen 100 mm (doppelter Bolzen von 1:50), Holme und Stütze 100 bis 120 mm, Blindflansche 210 mm, Rostläufer 120 mm breit, damit jede Farbe die 0,3-mm-Kontur übersteht."),
        text("One tie bolt per side stands for three; column, bars and bolts are plain hoses. Traces of use: the rust run under an upper blank and the lime crust on a lower one.", "Ein Spannbolzen je Seite steht für drei; Stütze, Holme und Bolzen sind einfache Schläuche. Gebrauchsspuren: der Rostläufer unter einem oberen Blindflansch und die Kalkkruste an einem unteren."),
        text("Four tie bolts, type plate, chalk number, chips and every smaller part.", "Vier Spannbolzen, Typenschild, Kreidenummer, Abplatzer und alle kleineren Teile."),
    )


def confetti(k):
    k.box("bearer-rear-timber", "bearer-rear", "shade", SPRUCE, 0.075, 0.060, 0.0, 0.075, 0.060, 0.240)
    k.box("bearer-front-timber", "bearer-front", "shade", SPRUCE, 0.825, 0.060, 0.0, 0.075, 0.060, 0.240)
    k.bar("column", "frame", "sky", PAINT, (0.075, 0.200, 0.0), (0.075, 1.025, 0.0), 0.075)
    k.bar("carrying-bar", "frame", "sky", PAINT, (0.110, 1.025, 0.0), (0.760, 1.025, 0.0), 0.075)
    k.bar("guide-bar", "frame", "sky", PAINT, (0.110, 0.190, 0.0), (0.760, 0.190, 0.0), 0.065)
    k.bar("tie-bolt-l2", "frame", "sunflower", ZINC, (0.200, 0.600, 0.165), (0.760, 0.600, 0.165), 0.075)
    k.bar("tie-bolt-r2", "frame", "sunflower", ZINC, (0.200, 0.600, -0.165), (0.760, 0.600, -0.165), 0.075)
    k.box("pressure-plate", "pressure-plate", "sky", PAINT, 0.520, 0.605, 0.0, 0.050, 0.435, 0.240)
    k.box("pack-rear", "pack-rear", "cream", PLATES, 0.675, 0.605, 0.0, 0.105, 0.420, 0.200)
    k.box("frame-plate", "frame", "sky", PAINT, 0.830, 0.600, 0.0, 0.050, 0.500, 0.240)
    for tag, y, z in (("primary-in", 0.920, 0.120), ("primary-out", 0.280, 0.120), ("secondary-in", 0.280, -0.120), ("secondary-out", 0.920, -0.120)):
        k.bead("blank-" + tag, "frame", "cherry", PRIMER, (0.888, y, z), (0.012, 0.110, 0.110))
    k.bead("rust-run-l", "frame", "cherry", PRIMER, (0.882, 0.690, 0.125), (0.006, 0.170, 0.075))
    return (
        text("The confetti: a blue slab with four cherry dots, one cream block behind it and a blue hoop with two yellow hoses.", "Das Konfetti: eine blaue Platte mit vier kirschroten Punkten, dahinter ein cremeweißer Block und ein blauer Bügel mit zwei gelben Schläuchen."),
        text("Pack one block 0.21 m thick (1.8 times the real pack), plates 100 mm, bar, column and bolts 130 to 150 mm, blanks 220 mm; the upper blank drips a rust run 150 mm wide, so that every colour survives the 0.2 mm contour.", "Paket ein Block von 0,21 m (1,8-mal das echte Paket), Platten 100 mm, Holm, Stütze und Bolzen 130 bis 150 mm, Blindflansche 220 mm; der obere Blindflansch tropft einen 150 mm breiten Rostläufer, damit jede Farbe die 0,2-mm-Kontur übersteht."),
        text("The three bundles are one block on the pressure-plate side, as in the realistic 1:500; one bolt per side. The one trace of use that survives is the cherry rust run dripping from an upper blank.", "Die drei Bündel sind ein Block auf der Druckplattenseite wie im realistischen 1:500; ein Bolzen je Seite. Als einzige Gebrauchsspur bleibt der kirschrote Rostläufer, der von einem oberen Blindflansch tropft."),
        text("Bolt heads, lime crust and every smaller part.", "Bolzenköpfe, Kalkkruste und alle kleineren Teile."),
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
