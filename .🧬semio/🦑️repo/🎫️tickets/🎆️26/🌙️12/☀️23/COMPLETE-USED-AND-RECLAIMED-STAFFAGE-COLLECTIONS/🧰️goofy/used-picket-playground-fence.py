"""🚧 Goofy used picket playground fence: every number placed by hand (rest-pose metres: ahead along the fence, up, left).

Usage: python3 used-picket-playground-fence.py [50 100 200 500]
See ../style-notes-goofy.md and ../reports/used-picket-playground-fence.md
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[4] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES/🧰️goofy"))
from objects_board import Board, text

SLUG = "🧱️components/used-picket-playground-fence"
GREY, FRESH, ZINC, CONCRETE = "pine-weathered", "pine-fresh", "zinc-weathered", "concrete-weathered"
POSTS = ((1, -3.135), (2, -0.545), (3, 0.545), (4, 3.135))


def lolly(k, id, bone, sw, mat, x, lean, top, half, head, thick, z, foot=0.05):
    """🍭 One picket: a flat stick with a swollen round head, leaning by `lean` at its top."""
    k.egg(id, bone, sw, mat, "y", [(foot, x, half * 0.8, thick * 0.8), (foot + 0.03, x + lean * 0.03, half, thick), (top - head * 2.4, x + lean * 0.86, half, thick), (top - head * 1.5, x + lean * 0.91, head, thick * 1.15), (top - head * 0.7, x + lean * 0.96, head * 0.93, thick * 1.1), (top - head * 0.25, x + lean, head * 0.62, thick * 0.9), (top, x + lean, head * 0.2, thick * 0.5)], exponent=3, cz=z)


def acorn(k, id, bone, x, lean, half, head, neck):
    """🌰 One post: a square stick standing clear of the ground under a fat pointed head."""
    k.egg(id, bone, "shade", GREY, "y", [(0.05, x, half * 0.85, half * 0.85), (0.08, x, half, half), (neck, x + lean * 0.85, half, half), (neck + 0.035, x + lean * 0.9, head, head), (1.0, x + lean, head * 0.96, head * 0.96), (1.032, x + lean, head * 0.6, head * 0.6), (1.05, x + lean, head * 0.2, head * 0.2)], exponent=4)


def character(k):
    for i, x in POSTS:
        k.box("footing-%d" % i, "footing-%d" % i, "shade", CONCRETE, x, -0.4, 0.0, 0.15, 0.4, 0.15)
        acorn(k, "post-%d" % i, "post-%d" % i, x, (0.010, 0.0, 0.0, -0.012)[i - 1], 0.046, 0.070, 0.905)
        k.box("boot-%d" % i, "footing-%d" % i, "sky", ZINC, x, 0.12, 0.0, 0.060, 0.12, 0.062)
    for tag, x in (("a", -1.84), ("b", 1.84)):
        k.box("rail-%s-lower" % tag, "field-" + tag, "shade", GREY, x, 0.30, 0.020, 1.25, 0.040, 0.025)
        k.box("rail-%s-upper" % tag, "field-" + tag, "shade", GREY, x, 0.80, 0.020, 1.25, 0.040, 0.025)
    k.box("gate-rail-lower", "gate", "shade", GREY, -0.004, 0.30, 0.020, 0.485, 0.040, 0.025)
    k.box("gate-rail-upper", "gate", "shade", GREY, -0.004, 0.80, 0.020, 0.485, 0.040, 0.025)
    k.bar("gate-brace", "gate", "shade", GREY, (-0.40, 0.365, 0.022), (0.40, 0.735, 0.022), 0.032)
    row_a = [(-3.022, 0.004, 0.995), (-2.853, -0.006, 0.985), (-2.684, 0.0, 1.0), (-2.515, 0.007, 0.990), (-2.346, -0.004, 0.998), (-2.178, 0.0, 0.985), (-2.009, 0.006, 0.994), (-1.840, -0.007, 1.0), (-1.671, 0.003, 0.996), (-1.502, 0.0, 0.988), (-1.334, -0.005, 0.998), (-1.165, 0.006, 0.990), (-0.996, 0.0, 1.0), (-0.827, -0.006, 0.992), (-0.658, 0.004, 0.986)]
    for i, (x, lean, top) in enumerate(row_a):
        fresh = i == 8
        lolly(k, "picket-fresh" if fresh else "picket-a%d" % (i + 1), "pickets-a", "sunflower" if fresh else "shade", FRESH if fresh else GREY, x, lean, top, 0.036, 0.056, 0.020, -0.025)
    row_b = [(0.659, -0.004, 0.990), (0.827, 0.006, 1.0), (0.996, 0.0, 0.986), (1.165, -0.006, 0.996), (1.334, 0.005, 0.990), (1.503, 0.0, 0.930), (1.671, 0.006, 1.0), (1.840, -0.005, 0.988), (2.009, 0.0, 0.996), (2.178, 0.007, 0.990), (2.347, -0.004, 1.0), (2.497, 0.046, 0.985), (2.684, 0.0, 0.992), (2.853, -0.006, 1.0), (3.022, 0.004, 0.988)]
    for i, (x, lean, top) in enumerate(row_b):
        if i == 5:
            k.egg("picket-chipped", "pickets-b", "shade", GREY, "y", [(0.05, x, 0.029, 0.016), (0.08, x, 0.036, 0.020), (0.840, x, 0.036, 0.020), (0.880, x - 0.006, 0.034, 0.020), (0.910, x - 0.014, 0.024, 0.018), (0.930, x - 0.022, 0.009, 0.010)], exponent=3, cz=-0.025)
        else:
            lolly(k, "picket-leaning" if i == 11 else "picket-b%d" % (i + 1), "pickets-b", "shade", GREY, x, lean, top, 0.036, 0.056, 0.020, -0.025)
    for i, (x, lean, top) in enumerate([(-0.418, 0.0, 0.996), (-0.250, 0.005, 0.988), (-0.083, -0.004, 1.0), (0.084, 0.0, 0.990), (0.251, 0.005, 0.998), (0.418, -0.004, 0.986)]):
        lolly(k, "gate-picket-%d" % (i + 1), "gate-pickets", "shade", GREY, x, lean, top, 0.036, 0.056, 0.020, -0.025)
    k.bar("strap-lower", "gate", "sky", ZINC, (-0.465, 0.30, -0.052), (-0.190, 0.30, -0.052), 0.024, 0.016)
    k.bar("strap-upper", "gate", "sky", ZINC, (-0.465, 0.80, -0.052), (-0.190, 0.80, -0.052), 0.024, 0.016)
    k.bar("hinge-barrel-lower", "post-2", "sky", ZINC, (-0.489, 0.255, -0.050), (-0.489, 0.345, -0.050), 0.022)
    k.bar("hinge-barrel-upper", "post-2", "sky", ZINC, (-0.489, 0.755, -0.050), (-0.489, 0.845, -0.050), 0.022)
    k.bar("latch", "gate", "sky", ZINC, (0.385, 0.795, -0.052), (0.475, 0.795, -0.052), 0.024)
    k.bead("latch-keeper", "post-3", "sky", ZINC, (0.532, 0.795, -0.052), (0.030, 0.042, 0.012))
    k.bead("chip-scar", "pickets-b", "cream", GREY, (1.495, 0.885, -0.046), (0.030, 0.040, 0.005))
    k.bead("algae-1", "pickets-a", "grass", GREY, (-2.853, 0.150, -0.046), (0.042, 0.100, 0.005))
    k.bead("algae-2", "pickets-a", "grass", GREY, (-2.684, 0.120, -0.046), (0.042, 0.070, 0.005))
    k.bead("algae-3", "pickets-b", "grass", GREY, (2.009, 0.140, -0.046), (0.042, 0.090, 0.005))
    k.bead("rust-hinge", "post-2", "cherry", ZINC, (-0.535, 0.640, -0.049), (0.028, 0.100, 0.005))
    k.bead("rust-keeper", "post-3", "cherry", ZINC, (0.540, 0.670, -0.049), (0.028, 0.080, 0.005))
    k.bead("sticker", "post-3", "cream", GREY, (0.545, 0.440, -0.049), (0.036, 0.055, 0.005))
    k.bead("scuff-1", "gate-pickets", "cream", GREY, (-0.083, 0.160, -0.046), (0.034, 0.048, 0.005))
    k.bead("scuff-2", "gate-pickets", "cream", GREY, (0.084, 0.200, -0.046), (0.032, 0.038, 0.005))
    k.bend("check-1", "post-1", "ink", GREY, [(-3.128, 0.860, -0.050, 0.012), (-3.140, 0.720, -0.050, 0.013), (-3.131, 0.560, -0.050, 0.012)])
    return (
        text("The character: a comb of grey lollipop pickets before two rails between four fat-headed posts in blue zinc boots, a braced gate on two long strap hinges in the middle, the footings buried below.", "Die Figur: ein Kamm grauer Lutscherlatten vor zwei Riegeln zwischen vier dickköpfigen Pfosten in blauen Zinkstiefeln, in der Mitte ein verstrebtes Tor an zwei langen Bändern, die Fundamente im Boden."),
        text("Fifteen pickets per field instead of eighteen and six instead of seven on the gate, each 72 mm wide with a head swollen to 112 mm and 40 mm thick instead of 20 mm; post heads 140 mm instead of 90 mm; strap hinges, barrels and latch 1.8 times as thick; the post anchors are boots 120 mm wide.", "Fünfzehn Latten je Feld statt achtzehn und sechs statt sieben am Tor, je 72 mm breit mit auf 112 mm geschwollenem Kopf und 40 mm statt 20 mm dick; Pfostenköpfe 140 mm statt 90 mm; Bänder, Kloben und Riegel 1,8-mal so dick; die Pfostenträger sind 120 mm breite Stiefel."),
        text("Every picket is one stick with a round head that leans a few millimetres its own way; anchors are one boot per post, pintle plates merged into the barrels. Traces of use: the one fresh sunflower picket in field A, the bitten-off head with its cream scar and the picket hanging askew in field B, green algae socks on three picket feet, cherry rust runs under the upper hinge and the keeper, cream sticker rest on the latch post, two cream kick scuffs on the gate foot, an ink drying check in the end post.", "Jede Latte ist ein Stab mit rundem Kopf, der sich um wenige Millimeter eigen neigt; die Träger sind ein Stiefel je Pfosten, die Klobenplatten mit den Kloben verschmolzen. Gebrauchsspuren: die eine frische sonnengelbe Latte in Feld A, der abgebissene Kopf mit cremeweißer Narbe und die schief hängende Latte in Feld B, grüne Algensocken an drei Lattenfüßen, kirschrote Rostläufer unter dem oberen Band und der Falle, cremeweißer Aufkleberrest am Schlosspfosten, zwei cremeweiße Trittspuren am Torfuß, ein Trockenriss in Tusche im Endpfosten."),
        text("Screws, field connectors, latch lever, single anchor straps and three pickets per field.", "Schrauben, Feldverbinder, Riegelhebel, einzelne Trägerlaschen und drei Latten je Feld."),
    )


def toy(k):
    for i, x in POSTS:
        k.box("footing-%d" % i, "footing-%d" % i, "shade", CONCRETE, x, -0.4, 0.0, 0.15, 0.4, 0.15)
        acorn(k, "post-%d" % i, "post-%d" % i, x, (0.010, 0.0, 0.0, -0.012)[i - 1], 0.052, 0.070, 0.905)
        k.box("boot-%d" % i, "footing-%d" % i, "sky", ZINC, x, 0.125, 0.0, 0.070, 0.125, 0.072)
    for tag, x in (("a", -1.84), ("b", 1.84)):
        k.box("rail-%s-lower" % tag, "field-" + tag, "shade", GREY, x, 0.30, 0.030, 1.25, 0.045, 0.030)
        k.box("rail-%s-upper" % tag, "field-" + tag, "shade", GREY, x, 0.80, 0.030, 1.25, 0.045, 0.030)
    k.box("gate-rail-lower", "gate", "shade", GREY, 0.0, 0.30, 0.030, 0.480, 0.045, 0.030)
    k.box("gate-rail-upper", "gate", "shade", GREY, 0.0, 0.80, 0.030, 0.480, 0.045, 0.030)
    k.bar("gate-brace", "gate", "shade", GREY, (-0.39, 0.375, 0.030), (0.39, 0.725, 0.030), 0.040)
    row_a = [(-3.005, 0.005, 0.995), (-2.745, -0.007, 0.985), (-2.485, 0.0, 1.0), (-2.225, 0.008, 0.990), (-1.965, -0.005, 0.998), (-1.705, 0.0, 0.992), (-1.445, 0.007, 0.986), (-1.185, -0.006, 1.0), (-0.925, 0.0, 0.990), (-0.675, 0.005, 0.996)]
    for i, (x, lean, top) in enumerate(row_a):
        fresh = i == 5
        lolly(k, "picket-fresh" if fresh else "picket-a%d" % (i + 1), "pickets-a", "sunflower" if fresh else "shade", FRESH if fresh else GREY, x, lean, top, 0.055, 0.068, 0.028, -0.030)
    row_b = [(0.675, -0.005, 0.990), (0.935, 0.007, 1.0), (1.195, 0.0, 0.986), (1.715, 0.006, 0.996), (1.975, 0.0, 0.990), (2.235, -0.006, 1.0), (2.475, 0.055, 0.985), (2.745, 0.0, 0.994), (3.005, -0.005, 0.988)]
    for i, (x, lean, top) in enumerate(row_b):
        lolly(k, "picket-leaning" if i == 6 else "picket-b%d" % (i + 1), "pickets-b", "shade", GREY, x, lean, top, 0.055, 0.068, 0.028, -0.030)
    k.egg("picket-chipped", "pickets-b", "shade", GREY, "y", [(0.05, 1.455, 0.044, 0.022), (0.09, 1.455, 0.055, 0.028), (0.840, 1.455, 0.055, 0.028), (0.890, 1.444, 0.044, 0.027), (0.925, 1.430, 0.022, 0.018)], exponent=3, cz=-0.030)
    for i, (x, lean, top) in enumerate([(-0.405, 0.0, 0.996), (-0.135, 0.006, 0.988), (0.135, -0.005, 1.0), (0.405, 0.0, 0.990)]):
        lolly(k, "gate-picket-%d" % (i + 1), "gate-pickets", "shade", GREY, x, lean, top, 0.055, 0.068, 0.028, -0.030)
    k.bar("strap-lower", "gate", "sky", ZINC, (-0.445, 0.30, -0.066), (-0.170, 0.30, -0.066), 0.040, 0.030)
    k.bar("strap-upper", "gate", "sky", ZINC, (-0.445, 0.80, -0.066), (-0.170, 0.80, -0.066), 0.040, 0.030)
    k.bar("latch", "gate", "sky", ZINC, (0.380, 0.795, -0.066), (0.470, 0.795, -0.066), 0.040)
    k.bead("chip-scar", "pickets-b", "cream", GREY, (1.447, 0.880, -0.059), (0.040, 0.042, 0.006))
    k.bead("algae-1", "pickets-a", "grass", GREY, (-2.745, 0.135, -0.059), (0.050, 0.080, 0.006))
    k.bead("algae-3", "pickets-b", "grass", GREY, (1.975, 0.125, -0.059), (0.050, 0.070, 0.006))
    k.bead("rust-hinge", "post-2", "cherry", ZINC, (-0.545, 0.640, -0.055), (0.042, 0.090, 0.006))
    return (
        text("The toy: two combs of fat lollipop pickets, four big-headed posts in blue boots and the braced gate between them.", "Das Spielzeug: zwei Kämme dicker Lutscherlatten, vier dickköpfige Pfosten in blauen Stiefeln und dazwischen das verstrebte Tor."),
        text("Ten pickets per field and four on the gate, 110 mm wide with 136 mm heads (1.4 times the 1:50 picket) and 56 mm thick; rails 90 mm, posts 104 mm with 140 mm heads, strap hinges and latch 80 mm thick so that their blue survives the 0.4 mm contour.", "Zehn Latten je Feld und vier am Tor, 110 mm breit mit 136-mm-Köpfen (1,4-mal die Latte von 1:50) und 56 mm dick; Riegel 90 mm, Pfosten 104 mm mit 140-mm-Köpfen, Bänder und Riegel 80 mm dick, damit ihr Blau die 0,4-mm-Kontur übersteht."),
        text("Hinge barrels merged into the strap hinges, keeper into the latch. Traces of use: the fresh sunflower picket, the bitten-off head with its cream scar, the picket hanging askew, algae at two picket feet, the rust run under the upper hinge.", "Kloben mit den Bändern verschmolzen, Falle mit dem Riegel. Gebrauchsspuren: die frische sonnengelbe Latte, der abgebissene Kopf mit cremeweißer Narbe, die schief hängende Latte, Algen an zwei Lattenfüßen, der Rostläufer unter dem oberen Band."),
        text("A third of the pickets, sticker rest, kick scuffs, drying check, second rust run, third algae patch.", "Ein Drittel der Latten, Aufkleberrest, Trittspuren, Trockenriss, zweiter Rostläufer, dritter Algenfleck."),
    )


def pictogram(k):
    for i, x in POSTS:
        k.box("footing-%d" % i, "footing-%d" % i, "shade", CONCRETE, x, -0.4, 0.0, 0.15, 0.4, 0.15)
        acorn(k, "post-%d" % i, "post-%d" % i, x, 0.0, 0.065, 0.082, 0.890)
        k.box("boot-%d" % i, "footing-%d" % i, "sky", ZINC, x, 0.13, 0.0, 0.090, 0.13, 0.090)
    for tag, x in (("a", -1.84), ("b", 1.84)):
        k.box("rail-%s-lower" % tag, "field-" + tag, "shade", GREY, x, 0.30, 0.040, 1.24, 0.060, 0.040)
        k.box("rail-%s-upper" % tag, "field-" + tag, "shade", GREY, x, 0.80, 0.040, 1.24, 0.060, 0.040)
    k.box("gate-rail-lower", "gate", "shade", GREY, 0.0, 0.30, 0.040, 0.470, 0.060, 0.040)
    k.box("gate-rail-upper", "gate", "shade", GREY, 0.0, 0.80, 0.040, 0.470, 0.060, 0.040)
    for i, (x, lean, top) in enumerate([(-2.98, 0.006, 0.995), (-2.60, -0.008, 0.985), (-2.22, 0.0, 1.0), (-1.84, 0.008, 0.990), (-1.46, 0.0, 0.998), (-1.08, -0.006, 0.988), (-0.70, 0.005, 0.996)]):
        fresh = i == 4
        lolly(k, "picket-fresh" if fresh else "picket-a%d" % (i + 1), "pickets-a", "sunflower" if fresh else "shade", FRESH if fresh else GREY, x, lean, top, 0.060, 0.076, 0.035, -0.035)
    for i, (x, lean, top) in enumerate([(0.70, -0.006, 0.990), (1.08, 0.008, 1.0), (1.46, 0.0, 0.986), (1.84, -0.007, 0.996), (2.22, 0.006, 0.990), (2.60, 0.0, 1.0), (2.98, -0.006, 0.988)]):
        lolly(k, "picket-b%d" % (i + 1), "pickets-b", "shade", GREY, x, lean, top, 0.060, 0.076, 0.035, -0.035)
    for i, (x, lean, top) in enumerate([(-0.345, 0.0, 0.996), (0.0, 0.006, 0.988), (0.345, -0.005, 1.0)]):
        lolly(k, "gate-picket-%d" % (i + 1), "gate-pickets", "shade", GREY, x, lean, top, 0.060, 0.076, 0.035, -0.035)
    k.bar("strap-lower", "gate", "sky", ZINC, (-0.400, 0.30, -0.085), (-0.130, 0.30, -0.085), 0.060, 0.048)
    k.bar("strap-upper", "gate", "sky", ZINC, (-0.400, 0.80, -0.085), (-0.130, 0.80, -0.085), 0.060, 0.048)
    k.bead("algae-1", "pickets-a", "grass", GREY, (-2.60, 0.160, -0.073), (0.062, 0.105, 0.007))
    k.bead("rust-hinge", "post-2", "cherry", ZINC, (-0.545, 0.600, -0.068), (0.060, 0.110, 0.007))
    return (
        text("The pictogram: seven fat pickets per field, three on the gate, four posts in blue boots and one yellow picket.", "Das Piktogramm: sieben dicke Latten je Feld, drei am Tor, vier Pfosten in blauen Stiefeln und eine gelbe Latte."),
        text("Pickets 120 mm wide with 152 mm heads (1.5 times) and 70 mm thick, rails 120 mm (1.5 times), posts 130 mm with 164 mm heads, boots 180 mm, strap hinges 120 mm thick (twice the swollen 1:50 strap) so that every colour survives the 0.3 mm contour.", "Latten 120 mm breit mit 152-mm-Köpfen (1,5-mal) und 70 mm dick, Riegel 120 mm (1,5-mal), Pfosten 130 mm mit 164-mm-Köpfen, Stiefel 180 mm, Bänder 120 mm dick (doppeltes geschwollenes Band von 1:50), damit jede Farbe die 0,3-mm-Kontur übersteht."),
        text("One picket stands for two and a half; the latch is merged into the upper strap hinge. Traces of use: the fresh sunflower picket, one algae patch at a picket foot, the rust run on the hinge post.", "Eine Latte steht für zweieinhalb; der Riegel ist mit dem oberen Band verschmolzen. Gebrauchsspuren: die frische sonnengelbe Latte, ein Algenfleck an einem Lattenfuß, der Rostläufer am Bandpfosten."),
        text("Gate brace, latch, chipped and leaning picket, scar, second algae patch and every smaller trace.", "Torstrebe, Riegel, abgebrochene und schiefe Latte, Narbe, zweiter Algenfleck und alle kleineren Spuren."),
    )


def confetti(k):
    k.pen = 0.04
    for i, x in POSTS:
        k.box("footing-%d" % i, "footing-%d" % i, "shade", CONCRETE, x, -0.4, 0.0, 0.15, 0.4, 0.15)
        acorn(k, "post-%d" % i, "post-%d" % i, x, 0.0, 0.090, 0.108, 0.860)
        k.box("boot-%d" % i, "footing-%d" % i, "sky", ZINC, x, 0.12, 0.0, 0.125, 0.12, 0.120)
    for tag, x in (("a", -1.84), ("b", 1.84)):
        k.box("rail-%s-lower" % tag, "field-" + tag, "shade", GREY, x, 0.30, 0.072, 1.20, 0.075, 0.066)
        k.box("rail-%s-upper" % tag, "field-" + tag, "shade", GREY, x, 0.80, 0.072, 1.20, 0.075, 0.066)
    k.box("gate-rail-lower", "gate", "shade", GREY, 0.0, 0.30, 0.072, 0.440, 0.075, 0.066)
    k.box("gate-rail-upper", "gate", "shade", GREY, 0.0, 0.80, 0.072, 0.440, 0.075, 0.066)
    for i, x in enumerate((-2.90, -2.37, -1.84, -1.31, -0.78)):
        fresh = i == 2
        lolly(k, "picket-fresh" if fresh else "picket-a%d" % (i + 1), "pickets-a", "sunflower" if fresh else "shade", FRESH if fresh else GREY, x, 0.0, (0.99, 1.0, 1.0, 0.985, 0.995)[i], 0.100, 0.116, 0.064, -0.072)
    for i, x in enumerate((0.78, 1.31, 1.84, 2.37, 2.90)):
        lolly(k, "picket-b%d" % (i + 1), "pickets-b", "shade", GREY, x, 0.0, (1.0, 0.99, 0.985, 1.0, 0.992)[i], 0.100, 0.116, 0.064, -0.072)
    lolly(k, "gate-picket-1", "gate-pickets", "shade", GREY, -0.215, 0.0, 0.995, 0.100, 0.116, 0.064, -0.072)
    lolly(k, "gate-picket-2", "gate-pickets", "shade", GREY, 0.215, 0.0, 0.988, 0.100, 0.116, 0.064, -0.072)
    return (
        text("The confetti: five fat pickets per field and two on the gate, four posts in blue boots, one yellow picket.", "Das Konfetti: fünf dicke Latten je Feld und zwei am Tor, vier Pfosten in blauen Stiefeln, eine gelbe Latte."),
        text("Pickets 200 mm wide with 232 mm heads (2.5 times, one stands for three and a half), rails 150 mm (twice), posts 180 mm with 216 mm heads (twice), boots 250 mm (twice) and rails and pickets are 130 mm deep each (the rails 3.3 times, the pickets 6.5 times) so that cocoa and the yellow picket keep a printed colour in the plan too; drawn with the thin pen (0.1 mm contour), because the full 0.2 mm contour turned the 0.6 mm deep plan into one ink bar.", "Latten 200 mm breit mit 232-mm-Köpfen (2,5-mal, eine steht für dreieinhalb), Riegel 150 mm (doppelt), Pfosten 180 mm mit 216-mm-Köpfen (doppelt), Stiefel 250 mm (doppelt), und Riegel und Latten sind je 130 mm tief (die Riegel 3,3-mal, die Latten 6,5-mal), damit Kakao und die gelbe Latte auch im Grundriss eine gedruckte Farbe behalten; mit dem dünnen Stift (0,1 mm Kontur) gezeichnet, weil die volle 0,2-mm-Kontur den 0,6 mm tiefen Grundriss zu einem Tuschebalken machte."),
        text("Gate is two rails and two pickets on their own bones so that it still swings. The one trace of use that survives is the fresh sunflower picket in the middle of field A.", "Das Tor besteht aus zwei Riegeln und zwei Latten an eigenen Knochen, damit es weiter schwingt. Als einzige Gebrauchsspur bleibt die frische sonnengelbe Latte in der Mitte von Feld A."),
        text("Strap hinges, latch, brace, algae, rust and every smaller part.", "Bänder, Riegel, Strebe, Algen, Rost und alle kleineren Teile."),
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
